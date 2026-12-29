//! Le fleuve : des montagnes à la mer, de village en village. Des passeurs, des chaînes tendues par les seigneurs, des crues, des pirates et des noyés. Le joueur le prend dans `bulle/fleuve.rs`.

use super::*;
use crate::alea::Alea;

/// Ce que coûte une barque, et ce que le passeur demande par village.
pub(crate) const BARQUE: i64 = 45;
const APPORT: i64 = 6;
pub(crate) const PASSAGE: i64 = 2;
/// Les mois où l'eau monte : la fonte, et les pluies d'automne.
const HAUTES_EAUX: [i32; 4] = [2, 3, 8, 9];

impl Monde {
    /// Le lit, d'amont en aval. Un hasard à part : creuser un fleuve ne change pas le reste de la carte.
    pub(super) fn creuser_le_fleuve(&mut self, cols: usize, rangs: usize) {
        let mut a = Alea::new(self.cfg.graine ^ 0x00F1_E07E_5EA0);
        let (mut x, mut y) = (cols - 1 - a.entre(0, 1) as usize, 0);
        self.fleuve = vec![x];
        while x > 0 {
            // Il descend quand il peut, et va toujours vers la mer.
            if y + 1 < rangs && a.pct(45) { y += 1; } else { x -= 1; }
            self.fleuve.push(y * cols + x);
        }
    }

    pub fn port(&self, l: Lid) -> Option<usize> { self.fleuve.iter().position(|&x| x == l) }
    /// a et b se suivent-ils au bord de l'eau ?
    pub fn au_fil_de_l_eau(&self, a: Lid, b: Lid) -> bool { self.port(a).zip(self.port(b)).is_some_and(|(i, j)| i.abs_diff(j) == 1) }
    /// Les villages que touche une barque de a jusqu'à b, sans compter a.
    pub fn descente(&self, a: Lid, b: Lid) -> Vec<Lid> {
        let (Some(i), Some(j)) = (self.port(a), self.port(b)) else { return vec![] };
        if i < j { self.fleuve[i + 1..=j].to_vec() } else { self.fleuve[j..i].iter().rev().copied().collect() }
    }
    /// Le tracé, pour les cartes : il passe à côté des villages et finit dans la mer.
    pub fn trace_du_fleuve(&self) -> Vec<(i32, i32)> {
        let p: Vec<(i32, i32)> = self.fleuve.iter().map(|&l| (self.lieux[l].x + 16, self.lieux[l].y + 24)).collect();
        let Some((&(sx, sy), &(mx, my))) = p.first().zip(p.last()) else { return vec![] };
        let bouts: Vec<(i32, i32)> = std::iter::once((sx + 30, sy - 70)).chain(p).chain([(mx - 130, my + 20)]).collect();
        let mut v = vec![];
        for (k, d) in bouts.windows(2).enumerate() {
            let ((ax, ay), (bx, by)) = (d[0], d[1]);
            // Entre deux villages, un méandre, d'un côté puis de l'autre.
            let s = if k % 2 == 0 { 1 } else { -1 };
            v.extend([(ax, ay), ((3 * ax + bx) / 4 - s * (by - ay) / 12, (3 * ay + by) / 4 + s * (bx - ax) / 12), ((ax + 3 * bx) / 4 + s * (by - ay) / 12, (ay + 3 * by) / 4 - s * (bx - ax) / 12)]);
        }
        v.push(bouts[bouts.len() - 1]);
        v
    }

    pub fn passeur_de(&self, l: Lid) -> Option<Pid> { self.passeurs.iter().copied().find(|&p| self.personnes[p].lieu == l && self.disponible(p)) }
    pub fn peage_de(&self, l: Lid) -> Option<&Peage> { self.peages.iter().find(|k| k.lieu == l) }
    /// L'eau est-elle dans les rues ? Rend l'événement.
    pub fn crue_ici(&self, l: Lid) -> Option<Eid> { self.crues.iter().find(|c| c.lieu == l && c.jusque > self.date).map(|c| c.evt) }
    /// Celui à qui va l'argent des chaînes de l.
    pub(crate) fn caisse_du_port(&self, l: Lid) -> Bourse { self.lieux[l].fief().map_or(Bourse::Maison(self.lieux[l].proprietaire), |t| Bourse::Personne(t.maitre)) }
    fn maitre_du_port(&self, l: Lid) -> Option<Pid> { self.lieux[l].maitre().filter(|&p| self.vivant(p)).or(self.decideur(self.lieux[l].proprietaire)) }

    pub(super) fn vie_du_fleuve(&mut self) {
        let mut v = std::mem::take(&mut self.passeurs);
        v.retain(|&p| self.vivant(p) && (self.joue(p) || self.port(self.personnes[p].lieu).is_some() && self.personnes[p].maison.is_none() && self.age(p) < 68));
        self.passeurs = v;
        self.crues.retain(|c| c.jusque > self.date);
        if HAUTES_EAUX.contains(&self.date.rem_euclid(12)) { self.monter(); }
        for k in 0..self.fleuve.len() {
            self.des("vie_du_fleuve_2", k as u64);
            let l = self.fleuve[k];
            if self.passeur_de(l).is_none() { self.acheter_une_barque(l); }
            self.compter_les_chaines(l);
            if self.alea.sur10k(if self.lieux[l].visage.pont.is_some() { 4 } else { 8 }) { self.tomber_a_l_eau(l, None); }
        }
        for p in self.passeurs.clone() { self.des_de("vie_du_fleuve", p); if self.disponible(p) && self.alea.pct(35) { self.descendre_le_fleuve(p); } }
    }

    // ---------- Les barques ----------

    fn acheter_une_barque(&mut self, l: Lid) {
        if !self.alea.pct(9) { return; }
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| { let q = &self.personnes[p]; self.disponible(p) && self.age(p) < 50 && q.maison.is_none() && matches!(q.metier, Metier::Paysan | Metier::Marchand) && q.or() >= APPORT && q.traits.courage > 40 }).collect();
        let Some(p) = self.tirer(&v) else { return };
        // Le reste, le village l'avance : tout le monde a besoin d'un passeur.
        self.payer(Bourse::Personne(p), Bourse::Lieu(l), APPORT);
        self.devenir_passeur(p, l);
    }
    pub(crate) fn devenir_passeur(&mut self, p: Pid, l: Lid) -> Eid {
        self.passeurs.push(p);
        let t = self.dire("passeur", Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evt(Genre::Fleuve, l, 8, format!("{} achète une barque", tp(p)), t, &[(Role::Acteur, p)], &[])
    }

    /// Un voyage d'un village à l'autre, avec du sel, des tonneaux ou des gens.
    fn descendre_le_fleuve(&mut self, p: Pid) {
        let l = self.personnes[p].lieu;
        let Some(k) = self.port(l) else { return };
        let bouts: Vec<Lid> = [k.checked_sub(1), Some(k + 1)].into_iter().flatten().filter_map(|k| self.fleuve.get(k).copied()).collect();
        let Some(v) = self.elire(&bouts) else { return };
        if self.isole(l) || self.isole(v) { return; }
        if let Some(evt) = self.bande_sur(l, v).map(|b| b.evt) { if self.alea.pct(50) { return self.aborder_une_barque(evt, p, l, v); } }
        if (self.crue_ici(l).or(self.crue_ici(v)).is_some() || self.date.rem_euclid(12) == 0) && self.alea.pct(5) { return self.tomber_a_l_eau(l, Some(p)); }
        self.payer(Bourse::Lieu(v), Bourse::Personne(p), 2);
        let Some(du) = self.peage_de(v).copied() else { return };
        // De nuit, sous la chaîne, à plat ventre.
        if self.personnes[p].traits.ruse > 55 && self.alea.pct(30) {
            if self.alea.pct(12) { let e = self.surprendre_un_fraudeur(p, v, du); if !self.joue(p) { self.arreter(p, self.lieux[v].proprietaire, Some(e)); } }
        } else { self.payer(Bourse::Personne(p), self.caisse_du_port(v), du.somme); }
    }

    /// Ceux de la bande sortent des roseaux.
    fn aborder_une_barque(&mut self, evt: Eid, p: Pid, l: Lid, v: Lid) {
        let Some(chef) = self.bandes.iter().find(|b| b.evt == evt).and_then(|b| b.gens.iter().copied().find(|&q| self.vivant(q) && self.captif(q).is_none() && self.proche(q, p) < 2)) else { return };
        let t = self.dire("pirates", Scene { a: Some(chef), b: Some(p), l: Some(v), ..Default::default() });
        let e = self.evt(Genre::Fleuve, l, 18, format!("{} aborde la barque {}", tp(chef), dp(p)), t, &[(Role::Acteur, chef), (Role::Victime, p)], &[evt]);
        let or = self.personnes[p].or();
        self.payer(Bourse::Personne(p), Bourse::Personne(chef), or);
        self.retenir(p, chef, -45, e, "une barque vidée".into());
        self.mettre_a_prix(chef, e, 7);
        if self.alea.pct(20) { self.jeter_a_l_eau(chef, p, l, e); }
    }

    fn jeter_a_l_eau(&mut self, a: Pid, b: Pid, l: Lid, cause: Eid) {
        let t = self.dire("jete_a_l_eau", Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Meurtre, l, 34 + self.rang(b) * 11, format!("Meurtre {}", dp(b)), t, &[(Role::Acteur, a), (Role::Victime, b)], &[cause]);
        let c = self.rumeur(Sujet::Meurtre { tueur: a, victime: b }, true, e, None, "le fleuve l'a rendu trois villages plus bas".into());
        self.apprendre(a, c, None);
        let mort = self.accorder(b, "jeté dans le fleuve");
        self.mourir(b, mort, e);
    }

    // ---------- L'eau ----------

    /// Quelqu'un glisse, ou sa barque se retourne. On plonge pour lui, ou l'on regarde.
    fn tomber_a_l_eau(&mut self, l: Lid, qui: Option<Pid>) {
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p)).collect();
        let Some(p) = qui.or_else(|| self.tirer(&v)) else { return };
        let causes: Vec<Eid> = self.crue_ici(l).into_iter().collect();
        let sauveur = v.into_iter().filter(|&q| q != p && self.age(q) < 60 && (self.personnes[q].traits.courage > 58 || self.proche(q, p) >= 2)).max_by_key(|&q| (self.proche(q, p) * 20 + self.personnes[q].traits.courage + self.opinion(q, p), q));
        if let Some(q) = sauveur.filter(|_| self.alea.pct(62)) {
            if self.alea.pct(12) { self.se_noyer(p, l, &causes); self.se_noyer(q, l, &causes); } else { self.repecher(q, p, l, &causes); }
        } else { self.se_noyer(p, l, &causes); }
    }
    pub(crate) fn repecher(&mut self, q: Pid, p: Pid, l: Lid, causes: &[Eid]) {
        let t = self.dire("repeche", Scene { a: Some(q), b: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Fleuve, l, 14 + self.rang(p) * 5, format!("{} tire {} du fleuve", tp(q), tp(p)), t, &[(Role::Acteur, q), (Role::Victime, p)], causes);
        self.retenir(p, q, 55, e, "une main tendue dans l'eau".into());
        for x in self.parente(p) { if x != q && self.proche(x, p) >= 2 { self.retenir(x, q, 25, e, format!("la vie {}", dp(p))); } }
    }
    pub(crate) fn se_noyer(&mut self, p: Pid, l: Lid, causes: &[Eid]) {
        let t = self.dire("noyade", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Fleuve, l, [12, 14, 28, 44, 50][self.rang(p) as usize], format!("{} se noie", tp(p)), t, &[(Role::Victime, p)], causes);
        let mort = self.accorder(p, "noyé dans le fleuve");
        self.mourir(p, mort, e);
    }

    /// Ce qu'on a coupé en amont, là où l'eau ne s'arrête plus, et la coupe dont on se souvient. Un arbre met dix ans à manquer.
    pub(crate) fn bois_perdus(&self, k: usize) -> (i32, Option<Eid>) {
        let mut v: Vec<Lid> = (k.saturating_sub(4)..=k).flat_map(|j| { let l = self.fleuve[j]; self.lieux[l].voisins.iter().copied().chain([l]) }).collect();
        v.sort_unstable();
        v.dedup();
        let coupes: Vec<Eid> = v.iter().flat_map(|&l| self.lieux[l].visage.defriches.iter().copied()).filter(|&e| self.date - self.evts[e].date > 120).collect();
        let ronces = v.iter().map(|&l| self.lieux[l].visage.ronces.len() as i32).sum::<i32>();
        ((coupes.len() as i32 - ronces).max(0), coupes.into_iter().max())
    }

    /// La fonte ou les pluies : l'eau que plus un arbre ne retient passe les berges, et suit la pente.
    fn monter(&mut self) {
        let neige = self.fleuve.iter().any(|&l| self.isole(l));
        if !self.crues.is_empty() || !(neige || matches!(self.date.rem_euclid(12), 2..=4 | 9 | 10)) { return; }
        let n = self.fleuve.len();
        // Elle passe là où il manque le plus de bois.
        let nus: Vec<(i32, Option<Eid>)> = (0..n - 1).map(|k| self.bois_perdus(k)).collect();
        let pire = nus.iter().map(|x| x.0).max().unwrap_or(0);
        if !self.alea.sur10k((if neige { 90 } else { 20 }) + 36 * pire.min(16)) { return; }
        let v: Vec<Lid> = (0..n - 1).filter(|&k| nus[k].0 == pire).map(|k| self.fleuve[k]).collect();
        let ici = *self.alea.elire(&v);
        let debut = self.port(ici).unwrap();
        let fin = (debut + self.alea.entre(1, 3) as usize).min(n - 1);
        let mut cause: Vec<Eid> = self.fleuve[debut..=fin].iter().find_map(|&l| self.lieux[l].neige.map(|x| x.1)).into_iter().chain(nus[debut].1.filter(|_| pire > 2)).collect();
        for k in debut..=fin {
            let l = self.fleuve[k];
            let perdu = self.lieux[l].grenier / 5;
            let t = self.dire(if k == debut { "crue" } else { "crue_suite" }, Scene { l: Some(l), mots: &[("n", perdu.to_string())], ..Default::default() });
            let e = self.evt(Genre::Fleuve, l, if k == debut { 32 } else { 20 }, format!("Le fleuve en crue {}", al(l)), t, &[], &cause);
            cause = vec![e];
            self.crues.push(Crue { lieu: l, evt: e, jusque: self.date + 2 });
            let x = &mut self.lieux[l];
            x.grenier -= perdu;
            x.colere = (x.colere + 6).min(150);
            x.malheur = Some(e);
            // La boue que l'eau laisse guérit une terre malade.
            x.fertilite = x.fertilite.max(x.fertilite_base);
            for _ in 0..2 { if self.alea.pct(30) { self.tomber_a_l_eau(l, None); } }
        }
    }

    // ---------- Les chaînes ----------

    /// Une chaîne en travers de l'eau, et quelqu'un pour la lever contre de l'or.
    pub(crate) fn tendre_la_chaine(&mut self, a: Pid, l: Lid) -> Eid {
        let t = self.dire("chaine", Scene { a: Some(a), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Fleuve, l, 22, format!("Une chaîne sur le fleuve {}", al(l)), t, &[(Role::Acteur, a)], &[]);
        self.peages.push(Peage { lieu: l, somme: PASSAGE, evt: e });
        let (k, m) = (self.port(l).unwrap(), self.lieux[l].proprietaire);
        for j in [k.checked_sub(1), Some(k + 1)].into_iter().flatten() {
            let Some(&v) = self.fleuve.get(j) else { continue };
            self.lieux[v].colere = (self.lieux[v].colere + 6).min(150);
            if self.lieux[v].proprietaire == m { continue; }
            if let Some(d) = self.decideur(self.lieux[v].proprietaire) { self.retenir(d, a, -14, e, "une chaîne en travers du fleuve".into()); }
        }
        e
    }
    pub(crate) fn lever_la_chaine(&mut self, l: Lid, cle: &'static str, a: Option<Pid>) {
        let Some(k) = self.peages.iter().position(|k| k.lieu == l) else { return };
        let evt = self.peages.remove(k).evt;
        let t = self.dire(cle, Scene { a, l: Some(l), ..Default::default() });
        let acteurs: Vec<(Role, Pid)> = a.into_iter().map(|a| (Role::Acteur, a)).collect();
        self.evt(Genre::Fleuve, l, 16, format!("La chaîne tombe {}", al(l)), t, &acteurs, &[evt]);
    }

    /// Un mois de péage : ce qu'il rapporte, et ce que l'on en pense.
    fn compter_les_chaines(&mut self, l: Lid) {
        let Some(d) = self.maitre_du_port(l).filter(|&d| self.vivant(d)) else { return };
        if self.peage_de(l).is_some() {
            let k = self.port(l).unwrap();
            let caisse = self.caisse_du_port(l);
            for j in [k.checked_sub(1), Some(k + 1)].into_iter().flatten() { if let Some(&v) = self.fleuve.get(j) { if self.alea.pct(40) { self.payer(Bourse::Lieu(v), caisse, 1); } } }
            if self.alea.pct(6) { self.lieux[l].colere = (self.lieux[l].colere + 3).min(150); }
            if self.lieux[l].colere > 70 && self.alea.pct(7) {
                let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].maison.is_none() && self.personnes[p].traits.courage > 58).collect();
                if let Some(p) = self.tirer(&v) { self.lever_la_chaine(l, "chaine_coupee", Some(p)); let e = self.evts.len() - 1; self.retenir(d, p, -30, e, "une chaîne jetée à l'eau".into()); self.reputer(p, Renom::Brave, 25, e); }
            } else if !self.joue(d) && self.personnes[d].traits.avidite < 45 && self.alea.sur10k(120) { self.lever_la_chaine(l, "chaine_levee", Some(d)); }
        } else if !self.joue(d) && self.disponible(d) && self.personnes[d].traits.avidite > 56 && self.solde(self.caisse_du_port(l)) < 220 && self.alea.sur10k(45) { self.tendre_la_chaine(d, l); }
    }

    /// p passait sans payer. On l'attendait.
    pub(crate) fn surprendre_un_fraudeur(&mut self, p: Pid, l: Lid, du: Peage) -> Eid {
        let t = self.dire("fraude", Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evt(Genre::Fleuve, l, 12, format!("{} passe sous la chaîne {}", tp(p), al(l)), t, &[(Role::Acteur, p)], &[du.evt])
    }

    /// Les mauvaises années, des bateaux remontent de la mer avec du grain. Les chaînes se paient en route.
    pub(super) fn grain_par_le_fleuve(&mut self, l: Lid, besoin: i64) {
        if self.port(l).is_none() || self.evt_meteo.is_none() { return; }
        // On remplit pour deux ans : les voisins viendront acheter ici.
        let manque = besoin * 3 / 2 - self.lieux[l].grenier;
        if manque <= besoin / 9 || !self.alea.pct(45) { return; }
        let mer = self.fleuve[self.fleuve.len() - 1];
        let Some(p) = self.passeur_de(l).or(self.passeur_de(mer)) else { return };
        let q = manque.min(self.lieux[l].or() * 8).min(besoin / 3);
        if q * 14 < besoin { return; }
        self.payer(Bourse::Lieu(l), Bourse::Personne(p), 3);
        self.payer(Bourse::Lieu(l), Bourse::Lieu(mer), q / 10);
        for x in self.descente(mer, l) { if let Some(k) = self.peage_de(x).copied() { self.payer(Bourse::Lieu(l), self.caisse_du_port(x), k.somme); } }
        self.lieux[l].grenier += q;
        let t = self.dire("grain_du_fleuve", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = self.evt_meteo.into_iter().collect();
        let e = self.evt(Genre::Fleuve, l, 15, format!("Du grain par le fleuve {}", al(l)), t, &[(Role::Acteur, p)], &causes);
        self.reputer(p, Renom::Juste, 15, e);
    }
}
