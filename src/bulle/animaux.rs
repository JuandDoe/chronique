//! Les chevaux et les chiens vus de près. Ce sont ceux de la chronique : celui qui meurt ici manque là-bas.
//!
//! Repères : Chevaux et chiens (`Animal`, `Bestiau`) : acheter, monter, charger, voler, veiller, suivre une piste. Aussi : `src/sim/animaux.rs`, `jeu/src/animaux.rs`.

use super::*;

const AU_GALOP: i32 = 30;
const AU_PIED: i32 = 20;
/// Tant de tics de galop, et le cavalier frappe avec tout le poids de la bête.
const LANCE: u32 = 14;
/// À portée de main.
const PRES: i32 = 260;
/// En dessous, la bête n'obéit plus : elle a peur.
const EPUISE: i32 = 15;

/// Un cheval ou un chien, là où il se tient. `animal` : son numéro dans la chronique.
#[derive(Clone, Debug)]
pub struct Bestiau {
    pub animal: usize,
    pub espece: Betail,
    pub maitre: Pid,
    pub x: i32,
    pub y: i32,
    pub cap: (i32, i32),
    pub vie: i32,
    /// Son maître est en selle.
    pub monte: bool,
    /// Le tic du dernier coup reçu, et celui où ses crocs se referment.
    pub touche: u64,
    pub elan: Option<u64>,
    galop: u32,
    appele: bool,
    proie: Option<Gibier>,
    chemin: Vec<Case>,
    prochain: u64,
    scene: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Gibier { Bete(usize), Homme(Pid) }

fn pleine(e: Betail) -> i32 { match e { Betail::Cheval => 150, Betail::Chien => 45 } }

impl Bulle {
    fn bestiau(&self, p: Pid, e: Betail) -> Option<usize> { self.troupeau.iter().position(|b| b.maitre == p && b.espece == e) }
    /// p est-il en selle ?
    pub fn a_cheval(&self, p: Pid) -> bool { self.troupeau.iter().any(|b| b.monte && b.maitre == p) }
    pub(super) fn pas_en_selle(&self, p: Pid) -> Option<i32> { self.a_cheval(p).then_some(if self.guide(p) { AU_GALOP } else { AU_GALOP - 3 }) }
    /// Le chien des nôtres qui tend l'oreille en ce moment.
    pub(super) fn chien_de_garde(&self) -> Option<String> { self.troupeau.iter().find(|b| b.espece == Betail::Chien && b.vie > EPUISE && self.guide(b.maitre)).map(|b| self.w.animaux[b.animal].nom.clone()) }

    // ---------- Être là ----------

    /// Chaque bête suit son maître dans ce qu'on voit : on ajoute celles qui manquent, on retire les autres.
    pub(super) fn rassembler(&mut self) {
        let w = &self.w;
        let mut v = std::mem::take(&mut self.troupeau);
        v.retain(|b| w.animaux[b.animal].mort.is_none() && w.animaux[b.animal].maitre == Some(b.maitre) && (self.indice(b.maitre).is_some() || self.depouilles.iter().any(|d| d.qui == b.maitre)));
        for (a, q) in w.animaux.iter().enumerate() {
            let (Some(p), None) = (q.maitre, q.mort) else { continue };
            let Some(i) = self.indice(p) else { continue };
            if v.iter().any(|b| b.animal == a) { continue; }
            // Au village, le cheval est attaché devant la maison.
            let c = if q.espece == Betail::Cheval && self.habite_ici(p) && !self.guide(p) { self.plan.batiments[self.logis(p)].porte } else { self.case(i) };
            let c = self.plus_loin(c, a);
            v.push(Bestiau { animal: a, espece: q.espece, maitre: p, x: c.0 * CASE + 50, y: c.1 * CASE + 50, cap: (0, 1), vie: pleine(q.espece), monte: false, touche: 0, elan: None, galop: 0, appele: false, proie: None, chemin: vec![], prochain: 0, scene: self.scene });
        }
        // Changer d'endroit, c'est y arriver ensemble.
        for b in v.iter_mut().filter(|b| b.scene != self.scene) {
            b.scene = self.scene;
            (b.proie, b.elan, b.galop) = (None, None, 0);
            b.chemin.clear();
            let Some(i) = self.indice(b.maitre) else { continue };
            let c = self.plus_loin(self.case(i), b.animal);
            (b.x, b.y) = if b.monte { self.ou(i) } else { (c.0 * CASE + 50, c.1 * CASE + 50) };
        }
        self.troupeau = v;
    }

    /// Une case à côté, dehors, jamais tout à fait la même.
    fn plus_loin(&self, c: Case, k: usize) -> Case {
        let (dx, dy) = [(2, 1), (-2, 1), (1, 2), (-1, 2), (2, -1), (-2, -1)][k % 6];
        let v = (c.0 + dx, c.1 + dy);
        if self.plan.dans(v).is_none() && self.plan.sol(v).passe() { return v; }
        (1..9).flat_map(|r: i32| (-r..=r).flat_map(move |y| (-r..=r).map(move |x| (c.0 + x, c.1 + y)))).find(|&k| self.plan.dans(k).is_none() && self.plan.sol(k).passe()).unwrap_or(c)
    }

    /// À chaque tic : porter, suivre, mordre.
    pub(super) fn vivre_avec_les_betes(&mut self) {
        if self.tic.is_multiple_of(TICS_PAR_SECONDE) || self.troupeau.iter().any(|b| b.scene != self.scene) { self.rassembler(); self.se_mettre_en_selle(); self.lancer_les_chiens(); }
        if self.tic.is_multiple_of(HEURE) { for b in &mut self.troupeau { b.vie = (b.vie + 4).min(pleine(b.espece)); } }
        for k in 0..self.troupeau.len() {
            if self.troupeau[k].monte { self.porter(k); } else if self.troupeau[k].espece == Betail::Chien { self.suivre_au_pied(k); } else { self.rejoindre(k); }
        }
        self.achever_les_betes();
    }

    // ---------- Le cheval ----------

    /// Peut-on tenir en selle, là, maintenant ?
    fn peut_monter(&self, i: usize) -> bool {
        let p = self.corps[i].qui;
        self.debout(i) && self.w.adulte(p) && self.plan.dans(self.case(i)).is_none() && !self.en_duel(p) && (p != self.moi || self.captif.is_none())
    }

    /// Les habitants montent pour la route et pour la guerre. Les nôtres montent quand on monte.
    fn se_mettre_en_selle(&mut self) {
        let moi = self.a_cheval(self.moi);
        for k in 0..self.troupeau.len() {
            let b = &self.troupeau[k];
            if b.espece != Betail::Cheval || b.monte || b.maitre == self.moi || b.vie <= EPUISE { continue; }
            let Some(i) = self.indice(b.maitre) else { continue };
            let veut = if self.guide(b.maitre) { moi } else { self.route.is_some() || self.en_ligne(b.maitre).is_some() };
            if veut && self.peut_monter(i) && (!self.guide(b.maitre) || self.ecart(i, (b.x, b.y)) < 6 * CASE) { self.troupeau[k].monte = true; }
        }
    }

    /// Le cheval et son cavalier ne font qu'un, jusqu'à la porte.
    fn porter(&mut self, k: usize) {
        let p = self.troupeau[k].maitre;
        let Some(i) = self.indice(p) else { self.troupeau[k].monte = false; return };
        let suit = self.guide(p) && p != self.moi && !self.a_cheval(self.moi);
        if !self.peut_monter(i) || suit { self.troupeau[k].monte = false; self.troupeau[k].galop = 0; return; }
        let (la, cap) = (self.ou(i), self.corps[i].cap);
        let b = &mut self.troupeau[k];
        b.galop = if (b.x - la.0).abs() + (b.y - la.1).abs() > AU_GALOP / 2 { b.galop + 1 } else { b.galop.saturating_sub(2) };
        (b.x, b.y, b.cap) = (la.0, la.1, cap);
    }

    /// On l'a sifflé : il vient.
    fn rejoindre(&mut self, k: usize) {
        if !self.troupeau[k].appele { return; }
        let Some(i) = self.indice(self.troupeau[k].maitre) else { return };
        if self.ecart(i, (self.troupeau[k].x, self.troupeau[k].y)) < PRES - 60 || self.plan.dans(self.case(i)).is_some() { self.troupeau[k].appele = false; self.troupeau[k].chemin.clear(); return; }
        let but = self.case(i);
        self.trotter(k, but, AU_GALOP - 4);
    }

    /// Descendre, monter, siffler le sien, ou partir avec celui d'un autre.
    pub(super) fn monter(&mut self) {
        let moi = self.moi;
        if self.a_cheval(moi) { for b in &mut self.troupeau { if b.maitre == moi { (b.monte, b.galop) = (false, 0); } } return; }
        let Some(i) = self.indice(moi).filter(|&i| !self.sonne(i)) else { return };
        if !self.peut_monter(i) { return self.noter("Pas ici.".into()); }
        if let Some(k) = self.bestiau(moi, Betail::Cheval) {
            let (b, nom) = (&self.troupeau[k], self.w.animaux[self.troupeau[k].animal].nom.clone());
            if b.vie <= EPUISE { return self.noter(format!("{nom} tremble sur ses jambes. Il ne te portera pas.")); }
            if self.ecart(i, (b.x, b.y)) <= PRES { self.troupeau[k].monte = true; self.corps[i].combat.geste = 0; return; }
            self.troupeau[k].appele = true;
            return self.noter(format!("Tu siffles {nom}."));
        }
        // Celui d'un autre, s'il est là et que personne n'est dessus.
        let ici = self.ou(i);
        let Some(k) = (0..self.troupeau.len()).filter(|&k| { let b = &self.troupeau[k]; b.espece == Betail::Cheval && !b.monte && b.vie > EPUISE && !self.guide(b.maitre) && self.ecart(i, (b.x, b.y)) <= PRES })
            .min_by_key(|&k| (self.troupeau[k].x - ici.0).abs() + (self.troupeau[k].y - ici.1).abs()) else { return self.noter("Tu n'as pas de cheval.".into()) };
        self.voler_un_cheval(k);
    }

    fn voler_un_cheval(&mut self, k: usize) {
        let (a, q, moi) = (self.troupeau[k].animal, self.troupeau[k].maitre, self.moi);
        let nom = self.w.animaux[a].nom.clone();
        let j = self.indice(q);
        // Un mort, ou quelqu'un à terre, ne crie pas.
        let vu = j.is_some_and(|j| self.debout(j) && self.ecart(j, (self.troupeau[k].x, self.troupeau[k].y)) < 14 * CASE && self.tranquille(j));
        let chien = self.bestiau(q, Betail::Chien).filter(|&c| self.troupeau[c].vie > EPUISE && self.w.vivant(q)).map(|c| self.w.animaux[self.troupeau[c].animal].nom.clone());
        self.w.prendre_le_cheval(moi, a, self.lieu, &[]);
        (self.troupeau[k].maitre, self.troupeau[k].monte) = (moi, true);
        self.noter(format!("{nom} est à toi, maintenant. {}", if self.w.vivant(q) { format!("{} ne sera pas de cet avis.", self.w.nom(q)) } else { "Il se laisse faire.".into() }));
        if let Some(c) = &chien { self.noter(format!("{c} aboie à s'étrangler.")); }
        let Some(j) = j.filter(|&j| (vu || chien.is_some()) && self.debout(j) && self.w.adulte(q)) else { return };
        if self.w.personnes[q].traits.courage > 40 { self.engager(j, moi, false); }
        self.parole = Some((q, format!("« {nom} ! Au voleur ! »"), self.tic));
    }

    /// Ce que l'élan d'un cheval ajoute à un coup, en centièmes. Il ne sert qu'une fois.
    pub(super) fn charger_au_galop(&mut self, p: Pid) -> i32 {
        let Some(b) = self.troupeau.iter_mut().find(|b| b.monte && b.maitre == p) else { return 100 };
        if std::mem::take(&mut b.galop) >= LANCE { 190 } else { 115 }
    }

    /// Un coup sur trois, contre un cavalier, tombe sur le cheval. Vrai si c'est lui qui l'a pris.
    pub(super) fn couvrir(&mut self, a: Pid, b: Pid, n: i32) -> bool {
        if !self.a_cheval(b) || self.duellistes(a, b) || !self.alea.pct(35) { return false; }
        let k = self.bestiau(b, Betail::Cheval).unwrap();
        self.toucher_la_bete(k, Some(a), n);
        true
    }

    // ---------- Le chien ----------

    /// Une fois par seconde : qui menace son maître ?
    fn lancer_les_chiens(&mut self) {
        for k in 0..self.troupeau.len() {
            let b = &self.troupeau[k];
            if b.espece != Betail::Chien { continue; }
            let (p, ici) = (b.maitre, (b.x, b.y));
            let proie = self.indice(p).filter(|&i| b.vie > EPUISE && self.corps[i].dedans.is_none() && !self.en_duel(p)).and_then(|i| {
                let loin = |x: i32, y: i32| (((x - ici.0).pow(2) + (y - ici.1).pow(2)) as u32).isqrt() as i32;
                let loup = self.betes.iter().filter(|b| !b.morte && b.espece != Espece::Cerf && b.elan.is_some() | b.court()).map(|b| (loin(b.x, b.y), b.id)).filter(|x| x.0 < 10 * CASE).min();
                if let Some((_, id)) = loup { return Some(Gibier::Bete(id)); }
                // Ceux qui le frappent, celui qu'il frappe, et celui qui l'a mis à terre.
                let c = &self.corps[i].combat;
                self.corps.iter().enumerate().filter(|(j, x)| x.qui != p && self.debout(*j) && self.w.adulte(x.qui) && self.camp_ennemi(p, x.qui)
                    && (x.combat.contre == Some(p) || c.contre == Some(x.qui) || self.sonne(i) && c.dernier == Some(x.qui)))
                    .map(|(_, x)| (loin(x.x, x.y), x.qui)).filter(|x| x.0 < 9 * CASE).min().map(|x| Gibier::Homme(x.1))
            });
            if self.troupeau[k].proie != proie { (self.troupeau[k].proie, self.troupeau[k].elan) = (proie, None); self.troupeau[k].chemin.clear(); }
        }
    }
    /// Un chien ne mord pas ceux de sa maison.
    fn camp_ennemi(&self, p: Pid, q: Pid) -> bool { !(self.guide(p) && self.guide(q)) && self.w.proche(p, q) < 3 }

    fn suivre_au_pied(&mut self, k: usize) {
        let b = &self.troupeau[k];
        let ici = (b.x, b.y);
        let ou = b.proie.and_then(|g| match g {
            Gibier::Bete(id) => self.betes.iter().find(|b| b.id == id && !b.morte).map(|b| (b.x, b.y)),
            Gibier::Homme(q) => self.indice(q).filter(|&j| self.debout(j)).map(|j| self.ou(j)),
        });
        let Some(la) = ou else {
            let Some(i) = self.indice(b.maitre) else { return };
            // Il attend à la porte, et devant ceux qui dorment.
            if self.corps[i].dedans.is_some() || self.plan.dans(self.case(i)).is_some() { return; }
            let d = self.ecart(i, ici);
            if d < 190 || d < 320 && b.chemin.is_empty() { self.troupeau[k].chemin.clear(); return; }
            let but = self.case(i);
            let pas = if self.a_cheval(b.maitre) { AU_GALOP - 1 } else { AU_PIED };
            return self.trotter(k, but, pas);
        };
        let d = (((la.0 - ici.0).pow(2) + (la.1 - ici.1).pow(2)) as u32).isqrt() as i32;
        if let Some(t) = b.elan {
            if self.tic < t { return; }
            self.troupeau[k].elan = None;
            if d <= 230 { self.planter_les_crocs(k); }
            return;
        }
        if d > 150 { return self.trotter(k, (la.0.div_euclid(CASE), la.1.div_euclid(CASE)), AU_PIED); }
        let (tic, b) = (self.tic, &mut self.troupeau[k]);
        b.cap = (la.0 - ici.0, la.1 - ici.1);
        b.chemin.clear();
        if tic >= b.prochain { let repos = 30 + self.alea.entre(0, 10) as u64; let b = &mut self.troupeau[k]; (b.elan, b.prochain) = (Some(tic + ELAN), tic + repos); }
    }

    /// Il mord, et l'on se défend.
    fn planter_les_crocs(&mut self, k: usize) {
        let (Some(g), p) = (self.troupeau[k].proie, self.troupeau[k].maitre) else { return };
        let n = self.alea.i32(5, 11);
        let rendu = self.alea.pct(24);
        match g {
            Gibier::Bete(id) => {
                let Some(o) = self.betes.iter().position(|b| b.id == id) else { return };
                self.atteindre_une_bete(p, o, n);
                if rendu { let n = self.alea.i32(7, 16); self.toucher_la_bete(k, None, n); }
            }
            Gibier::Homme(q) => {
                let (Some(i), Some(j)) = (self.indice(p), self.indice(q)) else { return };
                if !self.alea.pct(70 - self.adresse(j) / 3) { return; }
                let m = [Membre::JambeG, Membre::JambeD, Membre::BrasG, Membre::BrasD][self.alea.i32(0, 3) as usize];
                let n = self.encaisser(j, m, n, false);
                self.blesser(i, j, m, n, true, false);
                if rendu && self.indice(q).is_some_and(|j| !self.sonne(j)) { let (min, max, _, _) = self.corps[j].arme.coup(); let n = self.alea.i32(min, max); self.toucher_la_bete(k, Some(q), n); }
            }
        }
    }

    // ---------- Les deux ----------

    fn trotter(&mut self, k: usize, but: Case, pas: i32) {
        let ici = (self.troupeau[k].x, self.troupeau[k].y);
        if self.troupeau[k].chemin.is_empty() || (self.tic + k as u64).is_multiple_of(12) {
            let mut v = self.plan.chemin((ici.0.div_euclid(CASE), ici.1.div_euclid(CASE)), but).unwrap_or_default();
            v.reverse();
            self.troupeau[k].chemin = v;
        }
        let b = &mut self.troupeau[k];
        let Some(&c) = b.chemin.last() else { return };
        let (bx, by) = (c.0 * CASE + 20 + (b.animal * 31 % 60) as i32, c.1 * CASE + 20 + (b.animal * 17 % 60) as i32);
        let (dx, dy) = (bx - b.x, by - b.y);
        let d = ((dx * dx + dy * dy) as u32).isqrt() as i32;
        if d <= pas { (b.x, b.y) = (bx, by); b.chemin.pop(); } else { b.cap = (dx * pas / d, dy * pas / d); (b.x, b.y) = self.plan.glisser((b.x, b.y), b.cap, pas); }
    }

    fn toucher_la_bete(&mut self, k: usize, par: Option<Pid>, n: i32) {
        let b = &mut self.troupeau[k];
        (b.vie, b.touche) = (b.vie - n, self.tic);
        self.coups.push(Coup { tic: self.tic, x: b.x, y: b.y, sur: usize::MAX, degats: n, sanglant: true, par: None });
        if b.vie <= 0 { self.abattues.push((b.animal, par)); }
    }

    /// Celles qui ne se relèveront pas. Le cavalier roule à terre.
    fn achever_les_betes(&mut self) {
        for (a, par) in std::mem::take(&mut self.abattues) {
            let Some(k) = self.troupeau.iter().position(|b| b.animal == a) else { continue };
            let b = self.troupeau.remove(k);
            if self.w.animaux[a].mort.is_some() { continue; }
            let cle = match (b.espece, par) { (Betail::Cheval, Some(_)) => "cheval_tue", (Betail::Cheval, None) => "cheval_bataille", (_, Some(_)) => "chien_tue", _ => "chien_loups" };
            let cause = par.and_then(|q| self.querelle(q, b.maitre)).map(|q| self.querelles[q].evt).filter(|&e| e > 0);
            let e = self.w.perdre_la_bete(a, par, self.lieu, cle, &cause.into_iter().collect::<Vec<_>>());
            if self.guide(b.maitre) || par.is_some_and(|q| self.guide(q)) { let t = format!("{}. {}", Plume::new(&self.w).titre(e), Plume::new(&self.w).texte(&self.w.evts[e].texte, false)); self.noter(t); }
            if let Some(i) = self.indice(b.maitre).filter(|_| b.monte) { self.corps[i].pause = self.tic + 2 * TICS_PAR_SECONDE; self.corps[i].combat.prochain = self.tic + 2 * TICS_PAR_SECONDE; }
        }
    }

    // ---------- Acheter, chercher ----------

    pub(super) fn acheter_une_bete(&self) -> Choses {
        [(Betail::Cheval, "acheter un cheval, qui te portera"), (Betail::Chien, "prendre un chien, qui dormira d'un œil")].into_iter()
            .filter(|x| self.w.bete_de(self.moi, x.0).is_none()).map(|(e, t)| (t.to_string(), e.prix(), Offre::Betail(e))).collect()
    }
    pub(super) fn recevoir_une_bete(&mut self, e: Betail) {
        let a = self.w.adopter(self.moi, e);
        let t = Plume::new(&self.w).texte(&self.w.evts[self.w.animaux[a].acquis].texte, false);
        self.noter(t);
        self.rassembler();
    }

    /// Notre chien, et un mort que q pleure : l'odeur est encore là.
    fn piste(&self, q: Pid) -> Option<(usize, Mystere)> {
        let c = self.bestiau(self.moi, Betail::Chien).filter(|&k| self.troupeau[k].vie > EPUISE)?;
        self.w.mysteres.iter().find(|m| !m.accident && m.tueur != self.moi && m.tueur != q && self.w.proche(q, m.victime) >= 2 && self.w.personnes[m.victime].lieu == self.lieu).map(|m| (self.troupeau[c].animal, *m))
    }
    pub(super) fn faire_sentir(&self, q: Pid) -> Option<Choses> {
        if self.route.is_some() || !self.w.adulte(q) { return None; }
        let (a, m) = self.piste(q)?;
        Some(vec![(format!("faire sentir à {} une affaire {}", self.w.animaux[a].nom, de(&self.w.nom(m.victime))), 0, Offre::Sentir(q))])
    }
    pub(super) fn suivre_la_piste(&mut self, q: Pid) {
        let Some((a, m)) = self.piste(q) else { return };
        let nom = self.w.animaux[a].nom.clone();
        if self.w.chien_sur_la_piste(self.moi, &m).is_none() { return self.noter(format!("{nom} tourne, revient, et s'assoit. La piste sort du village, ou quelqu'un l'a brouillée.")); }
        let e = self.w.remonter_la_piste(self.moi, a, &m);
        self.w.retenir(q, self.moi, 22, e, format!("la piste {}", crate::sim::dp(m.victime)));
        let t = Plume::new(&self.w).texte(&self.w.evts[e].texte, false);
        self.noter(t);
        if let (Some(k), Some(j)) = (self.troupeau.iter().position(|b| b.animal == a), self.indice(m.tueur)) {
            let c = self.plus_loin(self.corps[j].dedans.map_or(self.case(j), |b| self.plan.batiments[b].porte), a);
            // Il y est déjà : il nous attend, assis devant.
            (self.troupeau[k].x, self.troupeau[k].y) = (c.0 * CASE + 50, c.1 * CASE + 50);
        }
    }

    /// Ce qu'on lit sur la fiche de p.
    pub(super) fn ses_betes(&self, p: Pid) -> Vec<String> {
        [Betail::Cheval, Betail::Chien].into_iter().filter_map(|e| self.w.bete_de(p, e)).map(|a| {
            let etat = self.troupeau.iter().find(|b| b.animal == a).map_or("", |b| if b.vie <= EPUISE { ", à bout" } else if b.vie < pleine(b.espece) / 2 { ", blessé" } else if b.monte { ", en selle" } else { "" });
            format!("{}{etat}", self.w.histoire_d_animal(a))
        }).collect()
    }
}
