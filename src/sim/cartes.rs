//! Personne ne connaît tout le pays. On sait où l'on est né, on croit savoir le reste ; quelques-uns en font des cartes, avec leurs erreurs, et des armées les suivent.
//! Celle du joueur se remplit de ce qu'il voit et de ce qu'on lui raconte : `bulle/cartes.rs`.

use super::*;
use std::collections::BTreeMap;

/// Au-delà, on se perd en suivant la carte.
const FAUX: i32 = 45;
const PRIX: i64 = 24;

impl Monde {
    fn bruit(a: usize, b: usize, n: u64) -> i32 { ((((a as u64 + 1) * 0x9E37_79B1) ^ ((b as u64 + 1) * 0x85EB_CA6B)).wrapping_mul(0xC2B2_AE35 + 2 * n) >> 13) as i32 & 0xFFFF }

    /// Où q croit que se trouve l, et à qui il croit que c'est. Il se trompe toujours de la même façon.
    pub fn de_memoire(&self, q: Pid, l: Lid) -> Repere {
        let (x, chez) = (&self.lieux[l], self.personnes[q].lieu);
        let connu = chez == l || self.personnes[q].venu.is_some_and(|v| v.0 == l) || self.personnes[q].metier == Metier::Marchand || self.lieux[chez].voisins.contains(&l) || self.compagnie_de(q).is_some() || self.jure_de(q).is_some_and(|j| j.vus.contains(&l));
        if connu { return Repere { x: x.x, y: x.y, maitre: x.proprietaire, date: self.date, vu: false }; }
        let loin = (x.x - self.lieux[chez].x).abs().max((x.y - self.lieux[chez].y).abs());
        // Plus c'est loin, plus on se trompe.
        let ecart = |n: u64| (Self::bruit(q, l, n) % 201 - 100) * (20 + loin / 4) / 100;
        // Les nouvelles vieillissent en route : l'ancien maître règne encore, vu d'ici.
        let maitre = match x.ancien { Some((m, _)) if Self::bruit(q, l, 3) % 100 < 55 => m, _ => x.proprietaire };
        Repere { x: x.x + ecart(1), y: x.y + ecart(2), maitre, date: self.date - Self::bruit(q, l, 4) % 60, vu: false }
    }
    /// De combien un repère se trompe.
    pub fn erreur(&self, l: Lid, r: &Repere) -> i32 { (r.x - self.lieux[l].x).abs().max((r.y - self.lieux[l].y).abs()) }

    pub(super) fn vie_des_cartes(&mut self) {
        // Une maison éteinte ne lit plus rien.
        let mut v = std::mem::take(&mut self.cartes);
        v.retain(|c| match c.main { Some(m) => self.active(m), None => self.vivant(c.auteur) });
        self.cartes = v;
        if self.cartes.iter().filter(|c| c.main.is_none()).count() < 2 && self.alea.sur10k(70) { self.dresser_une_carte(); }
        for i in 0..self.cartes.len() {
            self.des_de("vie_des_cartes", self.cartes[i].auteur);
            let c = &self.cartes[i];
            if c.main.is_some() || self.joue(c.auteur) || !self.disponible(c.auteur) || self.evts[c.evt].date + 6 > self.date || !self.alea.pct(12) { continue; }
            let (p, l) = (c.auteur, self.personnes[c.auteur].lieu);
            let riches: Vec<Mid> = (0..self.maisons.len()).filter(|&m| self.active(m) && self.maisons[m].or() >= 80 && self.decideur(m).is_some_and(|d| d != p && !self.joue(d)) && self.cartes.iter().all(|c| c.main != Some(m))).collect();
            // Celle dont on est le sujet, sinon n'importe laquelle.
            let m = self.lieux[l].proprietaire;
            let Some(m) = (if riches.contains(&m) { Some(m) } else { self.elire(&riches) }) else { continue };
            self.vendre_la_carte(i, m, PRIX);
        }
    }

    /// Quelqu'un ferme sa porte, et revient un an plus tard avec un rouleau sous le bras.
    fn dresser_une_carte(&mut self) {
        let v: Vec<Pid> = self.vivants.iter().copied().filter(|&p| self.disponible(p) && self.age(p) < 60 && self.personnes[p].maison.is_none() && self.personnes[p].traits.ruse > 55 && self.cartes.iter().all(|c| c.auteur != p)).collect();
        let Some(p) = self.tirer(&v) else { return };
        let (l, t) = (self.personnes[p].lieu, self.personnes[p].traits);
        let soin = 45 + t.ruse / 3 + if self.personnes[p].metier == Metier::Marchand { 15 } else { 0 };
        let mut reperes = BTreeMap::new();
        for x in 0..self.lieux.len() {
            // On n'a pas marché jusque-là : on a demandé à quelqu'un.
            let r = if x == l || self.alea.pct(soin) { let y = &self.lieux[x]; Repere { x: y.x, y: y.y, maitre: y.proprietaire, date: self.date, vu: true } } else { let gens = self.par_lieu[l].clone(); let q = self.tirer(&gens).unwrap_or(p); self.de_memoire(q, x) };
            reperes.insert(x, r);
        }
        let n = reperes.iter().filter(|(&x, r)| self.erreur(x, r) > FAUX).count();
        let causes: Vec<Eid> = self.dernier_evt(p, Genre::Voyage).into_iter().chain(self.personnes[p].venu.map(|v| v.1)).collect();
        let t = self.dire(if n == 0 { "carte_juste" } else { "carte_dressee" }, Scene { a: Some(p), l: Some(l), mots: &[("n", if n == 1 { "un village".into() } else { format!("{n} villages") })], ..Default::default() });
        let evt = self.evt(Genre::Voyage, l, 14, format!("{} dresse la carte du royaume", tp(p)), t, &[(Role::Acteur, p)], &causes);
        self.cartes.push(Carte { auteur: p, evt, main: None, reperes, expres: false });
    }

    /// La carte i change de mains.
    pub(crate) fn vendre_la_carte(&mut self, i: usize, m: Mid, prix: i64) -> Eid {
        let (p, evt) = (self.cartes[i].auteur, self.cartes[i].evt);
        let n = self.payer(Bourse::Maison(m), Bourse::Personne(p), prix);
        let d = self.decideur(m).unwrap_or(p);
        let l = self.maisons[m].siege;
        let t = self.dire("carte_vendue", Scene { a: Some(p), b: Some(d), l: Some(l), mots: &[("m", tm(m)), ("n", if n == 1 { "une pièce".into() } else { format!("{n} pièces") })] });
        let e = self.evt(Genre::Voyage, l, 16, format!("{} vend sa carte aux {}", tp(p), tm(m)), t, &[(Role::Acteur, p), (Role::Evoque, d)], &[evt]);
        (self.cartes[i].main, self.cartes[i].evt) = (Some(m), e);
        e
    }

    /// Une armée part se battre à l, chez les autres. Rend ce que sa carte lui vaut, ce qu'on en dit, et la carte.
    pub(super) fn suivre_la_carte(&mut self, m: Mid, l: Lid) -> Option<(i32, String, Eid)> {
        if self.lieux[l].proprietaire == m { return None; }
        let i = self.cartes.iter().rposition(|c| c.main == Some(m))?;
        let r = *self.cartes[i].reperes.get(&l)?;
        let (p, evt, expres) = (self.cartes[i].auteur, self.cartes[i].evt, self.cartes[i].expres);
        let d = self.decideur(m)?;
        if self.erreur(l, &r) <= FAUX {
            if !self.alea.pct(35) { return None; }
            return Some((6, self.dire("carte_sert", Scene { a: Some(p), b: Some(d), l: Some(l), mots: &[("m", tm(m))] }), evt));
        }
        if !self.alea.pct(60) { return None; }
        let t = self.dire("carte_perd", Scene { a: Some(p), b: Some(d), l: Some(l), mots: &[("m", tm(m))] });
        // On n'oublie pas qui l'a dessinée, et l'on ne s'y fie plus.
        self.cartes.remove(i);
        if self.vivant(p) { self.retenir(d, p, if expres { -75 } else { -45 }, evt, "une carte fausse".into()); }
        Some((-16, t, evt))
    }

    /// Le joueur vend la sienne. `expres` : il a déplacé quelques villages.
    pub(crate) fn acheter_la_carte_du_joueur(&mut self, j: Pid, m: Mid, mut reperes: BTreeMap<Lid, Repere>, expres: bool, prix: i64) -> Eid {
        if expres { for (&l, r) in reperes.iter_mut().filter(|(&l, _)| l % 2 == 0) { r.x += if l % 4 == 0 { 90 } else { -90 }; } }
        let l = self.personnes[j].lieu;
        let n = reperes.len();
        let t = self.dire("carte_joueur", Scene { a: Some(j), l: Some(l), mots: &[("n", n.to_string())], ..Default::default() });
        let evt = self.evt(Genre::Voyage, l, 12, format!("{} dresse la carte du royaume", tp(j)), t, &[(Role::Acteur, j)], &[]);
        self.cartes.push(Carte { auteur: j, evt, main: None, reperes, expres });
        self.vendre_la_carte(self.cartes.len() - 1, m, prix)
    }
}
