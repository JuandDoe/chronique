//! Les bêtes vues de près. Ce sont les meutes de la chronique : ce qu'on tue ici manque là-bas.

use super::*;

/// Une bête, vivante ou couchée. Elle n'a ni nom ni rancune, juste faim.
#[derive(Clone, Debug)]
pub struct Bete {
    pub id: usize,
    pub espece: Espece,
    /// Son numéro de meute dans la chronique.
    pub meute: usize,
    pub x: i32,
    pub y: i32,
    pub cap: (i32, i32),
    vie: i32,
    pub morte: bool,
    /// Le tic du dernier coup reçu, et celui où ses crocs se referment.
    pub touche: u64,
    pub elan: Option<u64>,
    contre: Option<Pid>,
    /// Celui dont la flèche est restée dedans : un cerf touché perd son sang en courant.
    par: Option<Pid>,
    chemin: Vec<Case>,
    prochain: u64,
    fuit: bool,
}

struct Nature { vie: i32, crocs: (i32, i32), pas: i32, cadence: u64, flair: i32 }

fn nature(e: Espece) -> Nature {
    match e {
        // Un loup court plus vite que nous. Fuir à découvert ne sert à rien.
        Espece::Loup => Nature { vie: 55, crocs: (7, 15), pas: 17, cadence: 26, flair: 20 },
        Espece::Ours => Nature { vie: 190, crocs: (18, 34), pas: 15, cadence: 36, flair: 8 },
        Espece::Cerf => Nature { vie: 34, crocs: (0, 0), pas: 23, cadence: 0, flair: 10 },
        // Moins pressée que nous. Mais elle ne se lasse pas.
        Espece::Bleme => Nature { vie: 80, crocs: (10, 20), pas: 11, cadence: 30, flair: 24 },
    }
}
const ALLONGE: i32 = 150;
/// Dépecer prend six secondes.
const DEPECER: u64 = 6 * TICS_PAR_SECONDE;

impl Bete { pub(super) fn oublier(&mut self, p: Pid) { if self.contre == Some(p) { (self.contre, self.elan) = (None, None); } }
    pub(super) fn court(&self) -> bool { !self.chemin.is_empty() } }

impl Bulle {
    pub(super) fn bete(&self, id: usize) -> Option<usize> { self.betes.iter().position(|b| b.id == id) }
    /// La bête debout la plus proche, si elle est assez près pour compter.
    pub fn bete_proche(&self) -> Option<usize> {
        let i = self.indice(self.mene)?;
        self.betes.iter().filter(|b| !b.fuit || b.morte || b.espece == Espece::Cerf && b.vie < nature(b.espece).vie).map(|b| (b.morte, self.ecart(i, (b.x, b.y)), b.id)).filter(|x| x.1 < if x.0 { 6 } else { 25 } * CASE).min().map(|x| x.2)
    }
    /// Quelque chose nous regarde comme un repas.
    pub(super) fn bete_aux_trousses(&self) -> bool { self.betes.iter().any(|b| !b.morte && b.contre.is_some_and(|q| self.guide(q))) }

    // ---------- Les croiser ----------

    /// Sur la route : la meute d'un des deux villages rôde-t-elle par ici ?
    pub(super) fn croiser_des_betes(&mut self, de: Lid, vers: Lid, c: Case) -> bool {
        let Some(m) = self.w.meutes.iter().find(|m| m.lieu == de || m.lieu == vers).cloned() else { return false };
        let hiver = self.w.hiver();
        let chance = match (m.espece, hiver) { (Espece::Loup, true) => 45, (Espece::Loup, false) => 20, (Espece::Ours, true) => 4, (Espece::Ours, false) => 25, _ => 0 };
        if !self.alea.pct(chance) { return false; }
        let (dx, dy) = (self.alea.i32(9, 14), self.alea.i32(9, 14));
        let (dx, dy) = (if self.alea.pct(50) { dx } else { -dx }, if self.alea.pct(50) { dy } else { -dy });
        self.lacher(&m, (c.0 + dx, c.1 + dy));
        let t = match (&m.nom, m.espece) { (Some(n), _) => format!("Un silence d'un coup. On t'avait parlé de {n}."), (_, Espece::Loup) => "Des hurlements, tout près.".into(), _ => "Quelque chose de lourd bouge dans les fourrés.".into() };
        self.noter(t);
        true
    }

    pub(super) fn lacher(&mut self, m: &Meute, c: Case) {
        let base = self.betes.iter().map(|b| b.id + 1).max().unwrap_or(0);
        for k in 0..m.nombre.min(5) {
            let c = self.plan.praticable((c.0 + k % 3 * 2, c.1 + k / 3 * 2)).unwrap_or(CENTRE);
            self.betes.push(Bete { id: base + k as usize, espece: m.espece, meute: m.id, x: c.0 * CASE + 50, y: c.1 * CASE + 50, cap: (0, 1), vie: nature(m.espece).vie, morte: false, touche: 0, elan: None, contre: None, par: None, chemin: vec![], prochain: 0, fuit: false });
        }
        if m.espece != Espece::Cerf { self.alerte = self.tic; }
    }

    /// Les nuits d'hiver, elles viennent jusqu'aux portes. Une palissade les arrête.
    pub(super) fn roder(&mut self) {
        let h = self.heure().0;
        if h == 6 { for b in &mut self.betes { b.fuit |= !b.morte; } }
        if !!(3..21).contains(&h) || self.route.is_some() || !self.betes.is_empty() || !self.w.hiver() || self.captif.is_some() || self.assiege() { return; }
        let Some(m) = self.w.meutes.iter().find(|m| m.lieu == self.lieu && m.espece == Espece::Loup).cloned() else { return };
        if self.w.lieux[self.lieu].hameau.as_ref().is_some_and(|h| h.compte(Edifice::Palissade) > 0) || !self.alea.pct(12) { return; }
        let s = self.alea.entre(0, self.plan.sorties.len() as i64 - 1) as usize;
        self.lacher(&m, self.plan.sorties[s].1);
        self.noter("On entend gratter aux portes. Les loups sont dans le village.".into());
    }

    // ---------- Ce qu'elles font ----------

    pub(super) fn vivre_en_betes(&mut self) {
        if self.betes.is_empty() { return; }
        if self.tic.is_multiple_of(TICS_PAR_SECONDE) { self.flairer(); self.s_alarmer(); self.se_vider(); }
        for k in 0..self.betes.len() { if !self.betes[k].morte { self.courir(k); self.encercler(k); } }
        let au_bord = |b: &Bete| { let (x, y) = (b.x / CASE, b.y / CASE); x <= 1 || y <= 1 || x >= COTE - 2 || y >= COTE - 2 };
        self.betes.retain(|b| b.morte || !(b.fuit && (b.chemin.is_empty() || au_bord(b))));
    }

    /// Une fois par seconde : qui est la proie la plus proche ?
    fn flairer(&mut self) {
        for k in 0..self.betes.len() {
            let (ici, n) = ((self.betes[k].x, self.betes[k].y), nature(self.betes[k].espece));
            if self.betes[k].morte || self.betes[k].fuit { continue; }
            if self.betes[k].espece == Espece::Cerf { self.brouter(k); continue; }
            let blessee = self.betes[k].vie < n.vie;
            let portee = if blessee { 2 * n.flair } else { n.flair } * CASE * (100 + self.visibilite()) / 200;
            // Une meute ne se jette pas toute sur le même.
            let proie = (0..self.corps.len()).filter(|&i| self.debout(i) && self.w.adulte(self.corps[i].qui) && self.plan.dans(self.case(i)).is_none())
                .map(|i| (self.ecart(i, ici), i)).filter(|x| x.0 < portee).map(|(d, i)| { let p = self.corps[i].qui; (d + 200 * self.betes.iter().filter(|b| b.contre == Some(p)).count() as i32, p) }).min();
            let avait = self.betes[k].contre.is_some();
            self.betes[k].contre = proie.map(|x| x.1);
            // Plus personne debout : elles ont ce qu'elles voulaient.
            if avait && proie.is_none() { self.detaler(k); }
        }
    }

    fn se_vider(&mut self) {
        for k in (0..self.betes.len()).rev() { if let (false, Some(p)) = (self.betes[k].morte, self.betes[k].par) { self.atteindre_une_bete(p, k, 2); } }
    }

    /// Un cerf lève la tête, écoute, et s'en va avant qu'on arrive. Un pas léger l'approche de plus près.
    fn brouter(&mut self, k: usize) {
        let ici = (self.betes[k].x, self.betes[k].y);
        let flair = nature(Espece::Cerf).flair * CASE * (100 + self.visibilite()) / 200;
        let peur = (0..self.corps.len()).any(|i| { let c = &self.corps[i]; c.dedans.is_none() && self.ecart(i, ici) < flair * (100 - self.w.savoir(c.qui, Savoir::Discretion) / 2) / if c.chemin.is_empty() { 130 } else { 100 } });
        if peur { for o in 0..self.betes.len() { if self.betes[o].espece == Espece::Cerf && !self.betes[o].morte && !self.betes[o].fuit { self.detaler(o); } } return; }
        if !self.betes[k].chemin.is_empty() || !self.alea.pct(12) { return; }
        let c = (ici.0.div_euclid(CASE) + self.alea.i32(-3, 3), ici.1.div_euclid(CASE) + self.alea.i32(-3, 3));
        let mut v = self.plan.praticable(c).and_then(|c| self.plan.chemin((ici.0.div_euclid(CASE), ici.1.div_euclid(CASE)), c)).unwrap_or_default();
        v.reverse();
        self.betes[k].chemin = v;
    }

    /// Ceux qui voient venir la bête font front, ou détalent.
    fn s_alarmer(&mut self) {
        for i in 0..self.corps.len() {
            let p = self.corps[i].qui;
            if p == self.moi || !self.debout(i) || !self.tranquille(i) || self.captif.is_some() || self.plan.dans(self.case(i)).is_some() { continue; }
            let ici = self.ou(i);
            let Some((_, id)) = self.betes.iter().filter(|b| !b.morte && !b.fuit && b.contre.is_some()).map(|b| ((b.x - ici.0).abs().max((b.y - ici.1).abs()), b.id)).filter(|x| x.0 < 12 * CASE).min() else { continue };
            let t = self.w.personnes[p].traits;
            let siens = self.bande.contains(&p);
            let coeur = t.courage + t.armes / 3 + if siens { 25 } else { 0 } - if self.corps[i].sante.mal_en_point() { 30 } else { 0 };
            if self.w.adulte(p) && coeur > 52 { self.traquer(i, id); } else if !siens { self.fuir(i); }
        }
    }

    fn detaler(&mut self, k: usize) {
        let (x, y) = (self.betes[k].x / CASE, self.betes[k].y / CASE);
        let moi = self.indice(self.moi).map_or(CENTRE, |i| self.case(i));
        // Du côté où l'on n'est pas.
        let but = if (x - moi.0).abs() > (y - moi.1).abs() { (if x > moi.0 { COTE - 2 } else { 1 }, y) } else { (x, if y > moi.1 { COTE - 2 } else { 1 }) };
        let v = self.plan.praticable(but).and_then(|c| self.plan.chemin((x, y), c)).unwrap_or_default();
        let b = &mut self.betes[k];
        (b.fuit, b.contre, b.elan, b.chemin) = (true, None, None, v);
        b.chemin.reverse();
    }

    fn courir(&mut self, k: usize) {
        let n = nature(self.betes[k].espece);
        let (b, tic) = (&self.betes[k], self.tic);
        let ici = (b.x, b.y);
        if let Some(j) = b.contre.filter(|_| !b.fuit).and_then(|q| self.indice(q)).filter(|&j| self.debout(j)) {
            let (la, d) = (self.ou(j), self.ecart(j, ici));
            if let Some(t) = b.elan {
                if tic < t { return; }
                self.betes[k].elan = None;
                if d <= ALLONGE + 80 { self.refermer_les_crocs(k, j, n.crocs); }
                return;
            }
            if d <= ALLONGE {
                let repos = n.cadence + self.alea.entre(0, 8) as u64;
                let b = &mut self.betes[k];
                b.cap = (la.0 - ici.0, la.1 - ici.1);
                b.chemin.clear();
                if tic >= b.prochain { (b.elan, b.prochain) = (Some(tic + ELAN), tic + repos); }
                return;
            }
            if self.betes[k].chemin.is_empty() || (tic + k as u64).is_multiple_of(8) {
                let mut v = self.plan.chemin((ici.0.div_euclid(CASE), ici.1.div_euclid(CASE)), self.case(j)).unwrap_or_default();
                v.reverse();
                self.betes[k].chemin = v;
            }
        }
        let b = &self.betes[k];
        // Touché, un cerf court encore, mais plus assez vite.
        let pas = match (b.espece == Espece::Cerf, b.fuit) { (true, false) => 5, (true, true) if b.vie < n.vie => 12, _ => n.pas };
        let b = &mut self.betes[k];
        let Some(&but) = b.chemin.last() else { return };
        // Chacune dans son couloir : elles ne se marchent pas dessus.
        let (bx, by) = (but.0 * CASE + 20 + (b.id * 31 % 60) as i32, but.1 * CASE + 20 + (b.id * 17 % 60) as i32);
        let (dx, dy) = (bx - b.x, by - b.y);
        let d = ((dx * dx + dy * dy) as u32).isqrt() as i32;
        if d <= pas { (b.x, b.y) = (bx, by); b.chemin.pop(); } else {
            b.cap = (dx * pas / d, dy * pas / d);
            (b.x, b.y) = self.plan.glisser((b.x, b.y), b.cap, pas);
        }
    }

    /// Deux bêtes ne tiennent pas au même endroit : à force de se pousser, elles font le tour de leur proie.
    fn encercler(&mut self, k: usize) {
        let (x, y) = (self.betes[k].x, self.betes[k].y);
        let Some(o) = (0..self.betes.len()).find(|&o| o != k && !self.betes[o].morte && (self.betes[o].x - x).pow(2) + (self.betes[o].y - y).pow(2) < 130 * 130) else { return };
        let (dx, dy) = (x - self.betes[o].x, y - self.betes[o].y);
        let (dx, dy) = if (dx, dy) == (0, 0) { if k < o { (1, 0) } else { (0, 1) } } else { (dx, dy) };
        let d = ((dx * dx + dy * dy) as u32).isqrt().max(1) as i32;
        let (nx, ny) = (x + dx * 9 / d, y + dy * 9 / d);
        if self.plan.sol((nx.div_euclid(CASE), ny.div_euclid(CASE))).passe() { (self.betes[k].x, self.betes[k].y) = (nx, ny); }
    }

    fn refermer_les_crocs(&mut self, k: usize, j: usize, (min, max): (i32, i32)) {
        let garde = self.corps[j].garde;
        let chance = 74 - self.adresse(j) / 2 - if garde { 25 } else { 0 } - if self.corps[j].main.recul > self.tic { 45 } else { 0 };
        self.apprendre_a_se_battre(j);
        if !self.alea.pct(chance.clamp(20, 90)) {
            let (x, y) = self.ou(j);
            self.coups.push(Coup { tic: self.tic, x, y, sur: self.corps[j].qui, degats: 0, sanglant: false, par: None });
            return;
        }
        let m = self.membre_au_hasard();
        let n = self.alea.i32(min, max); let n = self.encaisser(j, m, n, false);
        let (espece, meute, id) = (self.betes[k].espece, self.betes[k].meute, self.betes[k].id);
        self.mordre(j, m, n.max(1), (espece, meute));
        // Mordu, on se retourne, sauf si l'on a mieux à faire.
        if self.sonne(j) || !self.tranquille(j) || !self.corps[j].chemin.is_empty() && self.corps[j].qui == self.moi { return; }
        if self.corps[j].sante.bras_perdus() < 2 { self.traquer(j, id); }
    }

    // ---------- Leur répondre ----------

    /// Aller sur une bête : la frapper, ou la dépecer si elle est couchée.
    pub(super) fn traquer(&mut self, i: usize, id: usize) {
        let Some(k) = self.bete(id) else { return };
        self.cesser(i);
        self.corps[i].pause = 0;
        if !self.betes[k].morte { self.corps[i].fait = Fait::SeBat; self.corps[i].degaine = true; }
        self.corps[i].combat.bete = Some(id);
    }

    pub(super) fn lutter_contre_une_bete(&mut self, i: usize, id: usize) {
        if self.sonne(i) { return; }
        let Some(k) = self.bete(id).filter(|&k| !self.betes[k].fuit || self.betes[k].morte || self.betes[k].espece == Espece::Cerf) else { return self.cesser(i) };
        let (la, morte) = ((self.betes[k].x, self.betes[k].y), self.betes[k].morte);
        let (d, (_, _, allonge, cadence), (min, max)) = (self.ecart(i, la), self.corps[i].arme.coup(), self.mordant(self.corps[i].qui, self.corps[i].arme));
        if !morte && self.corps[i].combat.frappe.is_none() && self.tirer(i, la, Proie::Bete(id)) { return; }
        if let Some(t) = self.corps[i].combat.frappe {
            if self.tic < t { return; }
            self.corps[i].combat.frappe = None;
            if d <= allonge + 120 && !morte { self.frapper_une_bete(i, k, min, max); }
            return;
        }
        if d > allonge {
            self.corps[i].combat.geste = 0;
            if self.corps[i].chemin.is_empty() || self.tic.is_multiple_of(8) {
                self.diriger(i, (la.0.div_euclid(CASE), la.1.div_euclid(CASE)));
                if self.corps[i].chemin.is_empty() && d > allonge + CASE { self.cesser(i); }
            }
            return;
        }
        self.corps[i].chemin.clear();
        self.tourner(i, la);
        if morte {
            // Seuls les nôtres s'arrêtent pour la peau.
            if !self.guide(self.corps[i].qui) { return self.cesser(i); }
            self.corps[i].combat.geste += 1;
            if self.corps[i].combat.geste >= DEPECER { self.cesser(i); self.depecer(k); }
        } else if self.tic >= self.corps[i].combat.prochain && self.corps[i].sante.bras_perdus() < 2 {
            let Some(elan) = self.armer(i, self.corps[i].arme, None) else { return };
            let repos = cadence * if self.corps[i].garde { 2 } else { 1 } + elan - ELAN + self.alea.entre(0, 8) as u64;
            let c = &mut self.corps[i].combat;
            (c.frappe, c.prochain) = (Some(self.tic + elan), self.tic + repos);
        }
    }

    fn frapper_une_bete(&mut self, i: usize, k: usize, min: i32, max: i32) {
        let p = self.corps[i].qui;
        self.apprendre_a_se_battre(i);
        let lourd = std::mem::take(&mut self.corps[i].main.lourd);
        let (chance, force) = (66 + self.adresse(i) / 3 - if self.corps[i].a_court() { 15 } else { 0 }, (70 + self.adresse(i).max(0) * 6 / 10) * if lourd { 17 } else { 10 } / 10);
        let n = if self.alea.pct(chance.clamp(20, 95)) { (self.alea.i32(min, max) * force / 100).max(1) } else { 0 };
        self.atteindre_une_bete(p, k, n);
    }

    /// n dégâts, d'où qu'ils viennent.
    pub(super) fn atteindre_une_bete(&mut self, p: Pid, k: usize, n: i32) {
        let b = &mut self.betes[k];
        self.coups.push(Coup { tic: self.tic, x: b.x, y: b.y, sur: usize::MAX, degats: n, sanglant: n > 0, par: None });
        if n == 0 { return; }
        (b.vie, b.touche) = (b.vie - n, self.tic);
        let cerf = b.espece == Espece::Cerf;
        if b.contre.is_none() && !b.fuit && !cerf { b.contre = Some(p); }
        if cerf { b.par = Some(p); }
        if b.vie > 0 { if cerf && !b.fuit { self.detaler(k); } return; }
        (b.morte, b.elan, b.contre) = (true, None, None);
        b.chemin.clear();
        let ou = (b.x, b.y);
        let (meute, espece) = (b.meute, b.espece);
        if cerf { for o in 0..self.betes.len() { if !self.betes[o].morte && !self.betes[o].fuit { self.detaler(o); } } return self.abattre_un_cerf(p, ou); }
        // Elles ne savent pas avoir peur : personne ne se sauve.
        if espece == Espece::Bleme { if self.guide(p) { self.noter("La bête blême tombe sans un bruit. Dessous, il n'y a pas de sang, juste du verre pilé.".into()); } return; }
        let nom = self.w.meute(meute).and_then(|m| m.nom.clone());
        let fin = self.w.abattre(p, meute, self.lieu);
        if let (Some(_), Some(n)) = (fin, nom) {
            let t = format!("{} est mort{}. On en parlera longtemps.", majuscule(&n), if espece == Espece::Loup { "e" } else { "" });
            self.noter(t);
            self.hure = true;
        } else if self.guide(p) { self.noter(match espece { Espece::Loup => "Un loup roule dans la poussière.", _ => "L'ours s'abat d'un bloc. Le sol a tremblé." }.into()); }
        // La moitié par terre, les autres ont compris.
        let (debout, tous) = (self.betes.iter().filter(|b| !b.morte && !b.fuit).count(), self.betes.len());
        if debout > 0 && debout * 2 <= tous { for k in 0..self.betes.len() { if !self.betes[k].morte && !self.betes[k].fuit { self.detaler(k); } } self.noter("Les autres se fondent dans les arbres.".into()); }
    }

    /// De la viande pour tous les nôtres, et une peau si l'on peut la porter.
    fn depecer(&mut self, k: usize) {
        let b = self.betes.remove(k);
        if b.espece == Espece::Bleme { self.w.donner_des_eclats(self.moi, 1); return self.noter("Là où devait être le cœur, un éclat. Le reste ne se mange pas.".into()); }
        self.rassasier();
        let n = if b.espece == Espece::Ours { 2 } else { 1 }.min(self.portage() - self.commerce.charge()).max(0);
        if n > 0 { *self.commerce.cargaison.entry(Denree::Fourrures).or_insert(0) += n; }
        self.noter(match n { 0 => "Vous mangez à votre faim. La peau reste là : tu ne peux plus rien porter.", _ => "De la viande sur le feu, et une peau sur l'épaule." }.into());
    }

    /// Au premier village, le seigneur paie la bête dont tout le monde parlait.
    pub(super) fn montrer_la_hure(&mut self) {
        if !self.hure || self.route.is_some() { return; }
        self.hure = false;
        let n = self.w.payer(Bourse::Maison(self.w.lieux[self.lieu].proprietaire), Bourse::Personne(self.moi), crate::sim::betes::HURE);
        self.noter(format!("On se presse pour voir la tête. L'intendant te compte {}.", pieces(n)));
    }
}
