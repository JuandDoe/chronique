//! Tirer de loin. On s'arrête, on vise, la corde claque ; un mur protège, les arbres gênent, et l'on manque souvent.

use super::*;

/// Plus près que cela, on lâche l'arc et l'on se bat.
const TROP_PRES: i32 = 260;
/// Ce que contient un carquois.
pub(super) const CARQUOIS: i32 = 20;
/// Ce que coûte de le remplir.
pub(super) const PLEIN: i64 = 2;
/// Le chemin d'une flèche en un tic.
const VOL: i32 = 130;

/// Portée en cases, tics pour viser, tics entre deux tirs, dégâts au moins et au plus.
fn trait_de(j: Jet) -> (i32, u64, u64, i32, i32) { match j { Jet::Rien => (0, 0, 0, 0, 0), Jet::Arc => (17, 16, 34, 14, 25), Jet::Arbalete => (21, 24, 110, 28, 46) } }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Proie { Homme(Pid), Bete(usize) }

/// Une flèche en l'air. Elle ne sait pas encore si elle touchera.
#[derive(Clone, Copy, Debug)]
pub struct Fleche { pub depart: u64, pub arrivee: u64, pub de: (i32, i32), pub vers: (i32, i32), par: Pid, sur: Proie, jet: Jet }

impl Bulle {
    pub(super) fn jet_de(&self, p: Pid) -> Jet { self.w.personnes[p].jet }
    pub fn fleches_de(&self, p: Pid) -> i32 { if self.jet_de(p) == Jet::Rien { 0 } else { self.carquois.get(&p).copied().unwrap_or(CARQUOIS) } }
    pub fn vise(&self, p: Pid) -> bool { self.corps_de(p).is_some_and(|c| c.combat.vise.is_some()) }

    /// Rien que des arbres entre les deux ? Rend leur nombre ; un mur arrête tout.
    fn ligne(&self, a: (i32, i32), b: (i32, i32)) -> Option<i32> {
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) / 50).max(1);
        let (mut arbres, mut avant) = (0, None);
        for k in 1..n {
            let c = ((a.0 + (b.0 - a.0) * k / n).div_euclid(CASE), (a.1 + (b.1 - a.1) * k / n).div_euclid(CASE));
            if avant == Some(c) { continue; }
            avant = Some(c);
            match self.plan.sol(c) { Sol::Mur | Sol::Porte => return None, Sol::Arbre => arbres += 1, _ => {} }
        }
        Some(arbres)
    }

    /// i peut-il tirer sur ce qui se tient là ?
    pub(super) fn a_portee(&self, i: usize, la: (i32, i32)) -> bool {
        let c = &self.corps[i];
        let jet = self.jet_de(c.qui);
        if jet == Jet::Rien || c.garde || c.sante.bras_perdus() > 0 || self.fleches_de(c.qui) <= 0 || self.au_dos.contains(&c.qui) || self.plan.dans(self.case(i)).is_some() { return false; }
        let d = self.ecart(i, la);
        d >= TROP_PRES && d <= trait_de(jet).0 * CASE * (100 + self.visibilite()) / 200 && self.ligne(self.ou(i), la).is_some_and(|n| n < 4)
    }

    /// Vise, tire, recommence. Vrai tant que i n'a pas à s'approcher.
    pub(super) fn tirer(&mut self, i: usize, la: (i32, i32), sur: Proie) -> bool {
        if !self.a_portee(i, la) { self.corps[i].combat.vise = None; return false; }
        let (p, tic) = (self.corps[i].qui, self.tic);
        let jet = self.jet_de(p);
        let (_, visee, repos, ..) = trait_de(jet);
        self.corps[i].chemin.clear();
        self.corps[i].degaine = true;
        self.tourner(i, la);
        self.corps[i].combat.contact = tic;
        match self.corps[i].combat.vise {
            Some(t) if tic < t => {}
            Some(_) => {
                let hate = self.alea.entre(0, 10) as u64;
                let c = &mut self.corps[i].combat;
                (c.vise, c.prochain) = (None, tic + repos + hate);
                *self.carquois.entry(p).or_insert(CARQUOIS) -= 1;
                if p == self.mene && self.fleches_de(p) == 0 { self.noter("Le carquois est vide.".into()); }
                let de = self.ou(i);
                let vol = (self.ecart(i, la) / VOL).max(1) as u64;
                self.fleches.push(Fleche { depart: tic, arrivee: tic + vol, de, vers: la, par: p, sur, jet });
                self.pratiquer(p, Savoir::Tir, 22);
                // La corde a claqué : tout le monde sait qui s'en prend à qui.
                if let Proie::Homme(q) = sur { if let Some(j) = self.indice(q) { self.declarer(i, j); } }
            }
            None if tic >= self.corps[i].combat.prochain => self.corps[i].combat.vise = Some(tic + visee),
            None => {}
        }
        true
    }

    /// Les flèches arrivent, ou se perdent dans l'herbe.
    pub(super) fn voler_droit(&mut self) {
        let tic = self.tic;
        for f in self.fleches.clone() {
            if f.arrivee > tic { continue; }
            if f.arrivee == tic { self.toucher_au_but(f); }
        }
        // Celles qui sont tombées restent plantées un moment.
        self.fleches.retain(|f| tic < f.arrivee + 20 * TICS_PAR_SECONDE);
    }

    fn toucher_au_but(&mut self, f: Fleche) {
        let Some(i) = self.indice(f.par) else { return };
        let (la, vite) = match f.sur {
            Proie::Homme(q) => match self.indice(q) { Some(j) if self.debout(j) => (self.ou(j), !self.corps[j].chemin.is_empty()), _ => return },
            Proie::Bete(id) => match self.betes.iter().find(|b| b.id == id && !b.morte) { Some(b) => ((b.x, b.y), b.court()), None => return },
        };
        // On s'est abrité pendant qu'elle volait.
        let Some(arbres) = self.ligne(f.de, la) else { return };
        let adresse = self.w.savoir(f.par, Savoir::Tir);
        let nuit = !(6..20).contains(&self.heure().0);
        let d = (((la.0 - f.de.0).pow(2) + (la.1 - f.de.1).pow(2)) as u32).isqrt() as i32 / CASE;
        let garde = matches!(f.sur, Proie::Homme(q) if self.corps_de(q).is_some_and(|c| c.garde));
        let chance = 58 + adresse / 2 - 2 * d - 9 * arbres - if vite { 14 } else { 0 } - if nuit { 15 } else { 0 } - if garde { 18 } else { 0 } - (100 - self.visibilite()) / 4;
        if !self.alea.pct(chance.clamp(8, 95)) { return; }
        if let Some(x) = self.fleches.iter_mut().find(|x| x.depart == f.depart && x.par == f.par) { x.vers = la; x.arrivee = 0; }
        let (_, _, _, min, max) = trait_de(f.jet);
        let n = self.alea.i32(min, max) * (80 + adresse * 4 / 10) / 100;
        match f.sur {
            Proie::Bete(id) => if let Some(k) = self.betes.iter().position(|b| b.id == id) { self.atteindre_une_bete(f.par, k, n); },
            Proie::Homme(q) => {
                let j = self.indice(q).unwrap();
                let cuir = self.corps[j].armure.reste();
                // Un carreau passe la maille à moitié comme si elle n'était pas là.
                let cuir = if f.jet == Jet::Arbalete { (100 + cuir) / 2 } else { cuir };
                let mut m = self.membre_au_hasard();
                // Une flèche ne tranche rien.
                if self.corps[j].sante.hors_d_usage(m) { m = Membre::Torse; }
                self.blesser(i, j, m, (n * cuir / 100).max(1), true, false);
            }
        }
    }

    /// Un carquois plein pour chacun des nôtres qui tire.
    pub(super) fn remplir_les_carquois(&mut self) { for q in self.les_miens() { self.carquois.remove(&q); } }
    pub(super) fn carquois_entames(&self) -> i64 { self.les_miens().into_iter().filter(|&q| self.jet_de(q) != Jet::Rien && self.fleches_de(q) < CARQUOIS).count() as i64 }

    /// p prend ce jet, et rend l'ancien.
    pub(super) fn prendre_un_jet(&mut self, p: Pid, j: Jet) -> Jet {
        let vieux = std::mem::replace(&mut self.w.personnes[p].jet, j);
        if self.guide(p) { self.carquois.insert(p, if vieux == Jet::Rien { CARQUOIS } else { self.fleches_de(p) }); }
        vieux
    }

    // ---------- Les cerfs ----------

    /// Une harde au loin. Elle nous sentira avant qu'on la touche.
    pub(super) fn croiser_des_cerfs(&mut self, l: Lid, c: Case) {
        let g = self.w.lieux[l].gibier;
        if !self.betes.is_empty() || !self.alea.pct(g / 2) { return; }
        let (dx, dy) = (self.alea.i32(11, 17), self.alea.i32(11, 17));
        let ici = (c.0 + if self.alea.pct(50) { dx } else { -dx }, c.1 + if self.alea.pct(50) { dy } else { -dy });
        let n = self.alea.i32(2, 4);
        self.lacher(&Meute { id: usize::MAX, espece: Espece::Cerf, nombre: n, lieu: l, tues: 0, evt: None, nom: None, depuis: self.w.date }, ici);
    }

    /// À l'aube, ils viennent manger au bord des champs.
    pub(super) fn cerfs_a_l_aube(&mut self) {
        if self.heure().0 != 6 || self.route.is_some() || self.captif.is_some() || !self.betes.is_empty() || self.bataille.is_some() || !self.alea.pct(self.w.lieux[self.lieu].gibier / 4) { return; }
        let s = self.alea.entre(0, self.plan.sorties.len() as i64 - 1) as usize;
        let b = self.plan.sorties[s].1;
        self.croiser_des_cerfs(self.lieu, ((b.0 + CENTRE.0) / 2, (b.1 + CENTRE.1) / 2));
    }

    /// Un cerf de moins dans les bois du seigneur, et peut-être quelqu'un pour l'avoir vu.
    pub(super) fn abattre_un_cerf(&mut self, p: Pid, (x, y): (i32, i32)) {
        let l = self.lieu;
        self.w.lieux[l].gibier = (self.w.lieux[l].gibier - 5).max(0);
        if !self.guide(p) { return; }
        self.noter("Le cerf fait trois bonds, et se couche.".into());
        if self.w.peut_chasser(self.moi, l) { return; }
        let m = self.w.lieux[l].proprietaire;
        let oeil = 22 * CASE * self.visibilite() / 100;
        let vu = (0..self.corps.len()).any(|k| { let q = self.corps[k].qui; !self.guide(q) && self.debout(k) && self.w.adulte(q) && (self.w.personnes[q].metier == Metier::Chevalier || self.w.personnes[q].maison == Some(m)) && self.ecart(k, (x, y)) < oeil });
        let rode = self.alea.pct((12 - self.w.savoir(self.moi, Savoir::Discretion) / 10).max(2));
        if !vu && !rode { return; }
        self.w.prendre_un_braconnier(self.moi, l);
        self.noter("Un cor, tout près. Les cerfs sont au seigneur, et quelqu'un t'a vu.".into());
    }
}
