//! La main : ce qui décide d'un coup, en plus du hasard. Le souffle qui manque, l'endroit qu'on vise, le côté d'où l'on
//! vient, la garde levée à temps, le coup qu'on appuie, l'homme qu'on pousse à l'eau et celui qu'on porte hors de là.
//! Les habitants se battent avec les mêmes règles ; le joueur n'a en plus que ses yeux.
//!
//! Repères : Ce qui décide d'un coup en plus du hasard (`Main`) : souffle, côté, parade, coup appuyé, membre visé (`ou_frapper()`, commun avec la chronique), bousculer, porter.

use super::combat::{Membre, Tache, ELAN};
use super::*;

pub(super) const SOUFFLE: i32 = 1000;
/// En dessous, on frappe moins juste, moins fort, moins souvent.
const COURT: i32 = 300;
/// Une garde levée depuis moins longtemps que cela arrête le coup tout entier.
const PARADE: u64 = 12;
/// L'élan d'un coup appuyé se voit venir.
const ELAN_LOURD: u64 = 18;
/// Le temps d'un pas en arrière.
const RECUL: u64 = 8;
/// Le temps de retrouver son équilibre.
const OUVERT: u64 = 24;
/// Jusqu'où l'on se déplace sans quitter son adversaire, en centimètres.
const PLACEMENT: i32 = 400;

/// D'où vient le coup, pour celui qui le reçoit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Cote { Face, Flanc, Dos }

#[derive(Clone, Debug)]
pub(super) struct Main {
    pub souffle: i32,
    /// Ce qu'on a choisi de viser. Rien : où cela tombe.
    pub mire: Option<Membre>,
    /// Le prochain coup sera appuyé ; celui qui est parti l'est.
    pub appuie: bool,
    pub lourd: bool,
    pub garde_depuis: u64,
    /// Il s'est mis en garde de lui-même, et en sortira de même.
    abrite: bool,
    /// Déséquilibré, reculant : jusqu'à ce tic.
    pub ouvert: u64,
    pub recul: u64,
    /// Il change de place sans quitter son adversaire.
    pub pas: bool,
    pub pousse: Option<Pid>,
    pub porte: Option<Pid>,
}

impl Main { pub(super) fn neuve() -> Main { Main { souffle: SOUFFLE, mire: None, appuie: false, lourd: false, garde_depuis: 0, abrite: false, ouvert: 0, recul: 0, pas: false, pousse: None, porte: None } } }

impl Corps {
    /// Ce qu'il lui reste de souffle, sur mille.
    pub fn souffle(&self) -> i32 { self.main.souffle }
    pub fn mire(&self) -> Option<Membre> { self.main.mire }
    pub fn appuie(&self) -> bool { self.main.appuie || self.main.lourd }
    pub fn porte(&self) -> Option<Pid> { self.main.porte }
    pub fn adversaire(&self) -> Option<Pid> { self.combat.contre }
    pub(super) fn a_court(&self) -> bool { self.main.souffle < COURT }
}

impl Bulle {
    /// Il a perdu l'équilibre.
    pub fn titube(&self, p: Pid) -> bool { self.corps_de(p).is_some_and(|c| c.main.ouvert > self.tic) }
    /// Celui qui le porte sur son dos.
    pub fn porteur(&self, p: Pid) -> Option<Pid> { self.corps.iter().find(|c| c.main.porte == Some(p)).map(|c| c.qui) }

    // ---------- Ce que demande le joueur ----------

    /// Vrai si l'ordre se suit sans quitter le combat.
    pub(super) fn jouer_de_la_main(&mut self, i: usize, o: Ordre) -> bool {
        match o {
            Ordre::Garde(g) => { self.lever_la_garde(i, g); self.corps[i].main.abrite = false; }
            Ordre::Viser(m) => self.corps[i].main.mire = m,
            Ordre::Appuyer => self.corps[i].main.appuie = !self.corps[i].main.appuie,
            Ordre::Esquiver => self.esquiver(i),
            Ordre::Aller(x, y) if self.corps[i].combat.contre.is_some() && self.ecart(i, (x, y)) <= PLACEMENT => {
                let Some(c) = self.plan.praticable((x.div_euclid(CASE), y.div_euclid(CASE))) else { return true };
                self.diriger(i, c);
                let c = &mut self.corps[i];
                (c.main.pas, c.combat.frappe, c.main.lourd) = (!c.chemin.is_empty(), None, false);
            }
            _ => return false,
        }
        true
    }

    fn lever_la_garde(&mut self, i: usize, g: bool) {
        let c = &mut self.corps[i];
        if g && !c.garde { c.main.garde_depuis = self.tic; c.main.souffle = (c.main.souffle - 50).max(0); }
        c.garde = g;
    }

    /// Un pas en arrière, sans tourner le dos. Le coup qu'on préparait est perdu.
    fn esquiver(&mut self, i: usize) {
        if self.corps[i].main.souffle < 150 || self.corps[i].main.ouvert > self.tic || self.corps[i].main.recul > self.tic { return; }
        if self.corps[i].combat.contre.is_none() && self.corps[i].combat.bete.is_none() { return; }
        let c = &mut self.corps[i];
        (c.main.recul, c.combat.frappe, c.main.lourd) = (self.tic + RECUL, None, false);
        c.main.souffle -= 150;
        c.chemin.clear();
    }

    pub(super) fn bousculer(&mut self, i: usize, q: Pid) {
        if self.guide(q) || self.indice(q).is_none() { return; }
        if !self.w.adulte(q) { return self.noter("Tu ne lèveras pas la main sur un enfant.".into()); }
        if self.corps[i].sante.bras_perdus() == 2 { return self.noter("Tes deux bras ne répondent plus.".into()); }
        // On ne pousse pas quelqu'un avec un homme sur le dos.
        (self.corps[i].main.pousse, self.corps[i].main.porte) = (Some(q), None);
    }

    pub(super) fn porter_quelqu_un(&mut self, i: usize, q: Pid) {
        if self.corps[i].main.porte.is_some() { self.corps[i].main.porte = None; return; }
        if self.corps[i].sante.bras_perdus() > 0 { return self.noter("Il faut deux bras pour porter quelqu'un.".into()); }
        if self.a_terre(q) && self.porteur(q).is_none() { self.entreprendre(i, Tache::Soulever(q)); }
    }

    // ---------- À chaque tic ----------

    /// Le souffle revient, le pied recule, l'épaule pousse, le dos porte.
    pub(super) fn reprendre_souffle(&mut self, i: usize) {
        // Affamé ou blessé, on ne reprend haleine qu'un tic sur deux.
        let reprend = self.corps[i].main.souffle < SOUFFLE && (self.tic.is_multiple_of(2) || self.faim(self.corps[i].qui) < 2 && !self.corps[i].sante.mal_en_point());
        let c = &mut self.corps[i];
        let rend = if c.en_combat() { if c.garde { 4 } else { 2 } } else if c.main.porte.is_some() { 1 } else { 6 };
        if reprend { c.main.souffle = (c.main.souffle + rend).min(SOUFFLE); }
        if c.main.abrite && (c.main.souffle > 2 * COURT && self.tic > c.main.garde_depuis + PARADE || !c.en_combat()) { (c.garde, c.main.abrite) = (false, false); }
        if !c.en_combat() { (c.main.pas, c.main.appuie, c.main.lourd) = (false, false, false); }
        self.reculer(i);
        self.aller_pousser(i);
        self.tenir_sur_le_dos(i);
    }

    fn reculer(&mut self, i: usize) {
        if self.corps[i].main.recul <= self.tic { return; }
        let but = match (self.corps[i].combat.contre, self.corps[i].combat.bete) { (Some(q), _) => self.indice(q).map(|j| self.ou(j)), (_, Some(id)) => self.bete(id).map(|k| (self.betes[k].x, self.betes[k].y)), _ => None };
        let Some(ici) = but else { return };
        let (x, y) = self.ou(i);
        self.glisser_de(i, (x - ici.0, y - ici.1), 20);
        self.tourner(i, ici);
    }

    /// Se déplace de `pas` centimètres dans cette direction, si rien ne l'arrête.
    pub(super) fn glisser_de(&mut self, i: usize, (dx, dy): (i32, i32), pas: i32) -> bool {
        let d = ((dx * dx + dy * dy) as u32).isqrt().max(1) as i32;
        let (nx, ny) = (self.corps[i].x + dx * pas / d, self.corps[i].y + dy * pas / d);
        let c = (nx.div_euclid(CASE), ny.div_euclid(CASE));
        // Un coup reçu sur le seuil n'ouvre pas la porte.
        let close = self.guide(self.corps[i].qui) && self.plan.dans(c).is_some_and(|b| self.plan.dans(self.case(i)) != Some(b) && !self.acces(b));
        let libre = self.plan.sol(c).passe() && !close;
        if libre { (self.corps[i].x, self.corps[i].y) = (nx, ny); }
        libre
    }

    // ---------- Le coup ----------

    /// De quel côté i se trouve, pour j.
    pub(super) fn cote(&self, i: usize, j: usize) -> Cote {
        let ((x, y), (u, v), cap) = (self.ou(i), self.ou(j), self.corps[j].cap);
        let (dx, dy) = (x - u, y - v);
        let (long, large) = (dx * cap.0 + dy * cap.1, (dx * cap.1 - dy * cap.0).abs());
        // Un quart de tour de chaque côté du regard, c'est de face ; un quart de tour derrière, c'est de dos.
        if long < 0 && -long >= large { Cote::Dos } else if long < large { Cote::Flanc } else { Cote::Face }
    }

    /// Ce que coûte un coup : le poids de l'arme, celui des mailles, et les ans.
    fn effort(&self, i: usize, arme: Arme, lourd: bool) -> i32 {
        let c = &self.corps[i];
        let n = arme.coup().3 as i32 * 9 / 2 + c.harnois.poids();
        n * (100 + self.w.declin(c.qui)) / 100 * if lourd { 2 } else { 1 }
    }

    /// Prend son élan. Rend le nombre de tics avant le coup, ou rien si le corps ne suit pas.
    pub(super) fn armer(&mut self, i: usize, arme: Arme, contre: Option<usize>) -> Option<u64> {
        let p = self.corps[i].qui;
        if self.corps[i].main.ouvert > self.tic || self.corps[i].main.recul > self.tic { return None; }
        let dirige = p == self.moi || self.corps[i].main.appuie;
        let lourd = if dirige { self.corps[i].main.appuie } else if let Some(j) = contre.filter(|_| self.corps[i].main.souffle > 2 * COURT && self.w.personnes[p].traits.armes > 35) {
            let offert = self.corps[j].garde || self.corps[j].main.ouvert > self.tic;
            self.alea.pct(if offert { 50 } else { 6 })
        } else { false };
        // Plus de souffle pour l'appuyer : le coup part quand même, plus court.
        let lourd = lourd && self.corps[i].main.souffle >= self.effort(i, arme, true);
        let cout = self.effort(i, arme, lourd);
        if self.corps[i].main.souffle < cout {
            // À bout, chacun se couvre le temps de souffler. Le joueur, lui, s'en charge.
            if p != self.moi && !self.corps[i].garde { self.lever_la_garde(i, true); self.corps[i].main.abrite = true; }
            return None;
        }
        let m = &mut self.corps[i].main;
        (m.souffle, m.lourd, m.appuie) = (m.souffle - cout, lourd, false);
        if let Some(j) = contre { self.voir_venir(j, lourd); }
        Some(if lourd { ELAN_LOURD } else { ELAN })
    }

    /// Celui d'en face voit partir le bras. Le joueur a ses yeux ; les autres ont leur métier.
    fn voir_venir(&mut self, j: usize, lourd: bool) {
        let c = &self.corps[j];
        if c.qui == self.moi || self.sonne(j) || c.garde || c.main.ouvert > self.tic || c.combat.contre.is_none() || c.main.souffle < 200 { return; }
        let chance = self.adresse(j).max(0) / if lourd { 2 } else { 4 };
        if !self.alea.pct(chance) { return; }
        if lourd { self.esquiver(j); } else { self.lever_la_garde(j, true); self.corps[j].main.abrite = true; }
    }

    /// Le côté, l'équilibre, le souffle et ce qu'on vise : ce que la main ajoute aux chances de toucher.
    pub(super) fn justesse(&self, i: usize, j: usize, cote: Cote) -> i32 {
        let (a, b) = (&self.corps[i].main, &self.corps[j].main);
        let sol = self.plan.sol(self.case(i));
        (match cote { Cote::Face => 0, Cote::Flanc => 10, Cote::Dos => 25 }) + if b.ouvert > self.tic { 25 } else { 0 } - if b.recul > self.tic { 45 } else { 0 } - if self.corps[i].a_court() { 15 } else { 0 }
            - if sol == Sol::Gue { 10 } else { 0 } - match a.mire { None => 0, Some(Membre::Tete) => 28, Some(Membre::Torse) => 12, _ => 15 }
    }

    /// La garde s'est levée juste à temps : rien ne passe, et l'autre est emporté par son élan.
    pub(super) fn parer(&mut self, i: usize, j: usize, cote: Cote) -> bool {
        let c = &self.corps[j];
        if !c.garde || cote == Cote::Dos || self.tic > c.main.garde_depuis + PARADE { return false; }
        let (qui, (x, y)) = (c.qui, self.ou(j));
        self.coups.push(Coup { tic: self.tic, x, y, sur: qui, degats: PARE, sanglant: false, par: self.d_ou(i) });
        self.corps[i].main.ouvert = self.tic + OUVERT;
        self.corps[j].combat.prochain = self.tic + 1;
        true
    }

    /// Le coup appuyé écrase une garde tenue trop longtemps ; manqué, il entraîne celui qui le porte.
    pub(super) fn enfoncer_la_garde(&mut self, j: usize) {
        let m = &mut self.corps[j].main;
        (m.souffle, m.ouvert) = ((m.souffle - 250).max(0), self.tic + OUVERT / 2);
    }
    pub(super) fn s_emporter(&mut self, i: usize) { self.corps[i].main.ouvert = self.tic + OUVERT; }

    /// Le membre touché. Viser ne suffit pas toujours, et un bras mort n'apprend plus rien : on passe à l'autre.
    pub(super) fn ou_le_coup_tombe(&mut self, i: usize, j: usize) -> Membre {
        let m = self.membre_au_hasard();
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        let voulu = match self.corps[i].main.mire {
            Some(m) => Some(m),
            None if self.guide(a) || self.en_ligne(a).is_some() => None,
            None => self.w.ou_frapper(a, b).map(|v| match v { Vise::Tete => Membre::Tete, Vise::Bras => Membre::BrasD, Vise::Jambes => Membre::JambeG }),
        };
        let Some(v) = voulu.filter(|_| self.alea.pct(70)) else { return m };
        let autre = match v { Membre::BrasD => Membre::BrasG, Membre::BrasG => Membre::BrasD, Membre::JambeG => Membre::JambeD, Membre::JambeD => Membre::JambeG, m => m };
        if self.corps[j].sante.hors_d_usage(v) { autre } else { v }
    }

    /// À plusieurs contre un, on ne reste pas tous du même côté.
    pub(super) fn contourner(&mut self, i: usize, j: usize) {
        let (p, q) = (self.corps[i].qui, self.corps[j].qui);
        if p == self.moi || self.en_ligne(p).is_some() || self.corps[i].sante.jambes_perdues() == 2 || self.w.personnes[p].traits.armes <= 30 || self.cote(i, j) != Cote::Face { return; }
        let Some(k) = (0..self.corps.len()).find(|&k| k != i && self.corps[k].combat.contre == Some(q) && self.ecart(k, self.ou(j)) < 300) else { return };
        let ((x, y), (u, v), (s, t)) = (self.ou(i), self.ou(j), self.ou(k));
        let (dx, dy) = (x - u, y - v);
        // Du côté où l'autre n'est pas.
        let sens = if dx * (t - v) - dy * (s - u) > 0 { 1 } else { -1 };
        self.glisser_de(i, (dy * sens, -dx * sens), 6);
    }

    // ---------- Bousculer ----------

    fn aller_pousser(&mut self, i: usize) {
        let Some(q) = self.corps[i].main.pousse else { return };
        let Some(j) = self.indice(q).filter(|&j| !self.sonne(i) && self.debout(j) && !self.dans_l_eau(q)) else { self.corps[i].main.pousse = None; return };
        let ici = self.ou(j);
        if self.ecart(i, ici) > 140 {
            if self.corps[i].chemin.is_empty() || self.tic.is_multiple_of(8) {
                let c = self.case(j);
                self.diriger(i, c);
                if self.corps[i].chemin.is_empty() { self.corps[i].main.pousse = None; }
            }
            return;
        }
        self.corps[i].main.pousse = None;
        self.corps[i].chemin.clear();
        self.tourner(i, ici);
        self.renverser(i, j);
    }

    /// L'épaule en avant. Un mur, de l'eau, ou seulement trois pas en arrière.
    fn renverser(&mut self, i: usize, j: usize) {
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        let cote = self.cote(i, j);
        self.declarer(i, j);
        let force = 55 + (self.adresse(i) - self.adresse(j)) / 3 + (self.corps[i].main.souffle - self.corps[j].main.souffle) / 40 + match cote { Cote::Face => 0, Cote::Flanc => 12, Cote::Dos => 25 };
        self.corps[i].main.souffle = (self.corps[i].main.souffle - 150).max(0);
        if !self.alea.pct(force.clamp(10, 95)) {
            self.corps[i].main.ouvert = self.tic + OUVERT / 2;
            if a == self.moi { let t = format!("{} ne bouge pas d'un pouce.", self.w.nom(b)); self.noter(t); }
            return self.apres_la_bousculade(i, j);
        }
        let ((x, y), (u, v)) = (self.ou(i), self.ou(j));
        let vers = if (u - x, v - y) == (0, 0) { self.corps[i].cap } else { (u - x, v - y) };
        let c = &mut self.corps[j];
        (c.combat.frappe, c.main.lourd, c.main.recul, c.main.ouvert) = (None, false, 0, self.tic + OUVERT);
        for _ in 0..5 {
            if self.eau_derriere(self.ou(j), vers, 60) { return self.jeter_a_l_eau(i, j); }
            if !self.glisser_de(j, vers, 40) {
                // Le mur rend le coup.
                self.corps[j].main.ouvert = self.tic + 2 * OUVERT;
                self.corps[j].sante.meurtrir(5);
                break;
            }
        }
        self.apres_la_bousculade(i, j);
    }

    fn apres_la_bousculade(&mut self, i: usize, j: usize) {
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        // Qui pousse est prêt à la suite.
        if self.corps[i].combat.contre.is_none() && a != self.moi { self.engager(i, b, false); }
        self.reagir(j, a);
    }

    fn eau_derriere(&self, (x, y): (i32, i32), (dx, dy): (i32, i32), loin: i32) -> bool {
        let d = ((dx * dx + dy * dy) as u32).isqrt().max(1) as i32;
        self.plan.sol(((x + dx * loin / d).div_euclid(CASE), (y + dy * loin / d).div_euclid(CASE))) == Sol::Eau
    }

    /// Une bourrade vaut mieux qu'un coup, quand il y a de l'eau derrière.
    pub(super) fn tenter_l_epaule(&mut self, i: usize, j: usize) -> bool {
        let ((x, y), (u, v)) = (self.ou(i), self.ou(j));
        if self.corps[i].qui == self.moi || self.duellistes(self.corps[i].qui, self.corps[j].qui) || !self.eau_derriere((u, v), (u - x, v - y), 180) || !self.alea.pct(35) { return false; }
        self.renverser(i, j);
        true
    }

    // ---------- Porter ----------

    /// Celui qu'on porte va où l'on va. Se battre, tomber, ou qu'il ouvre les yeux : on le pose.
    fn tenir_sur_le_dos(&mut self, i: usize) {
        let Some(q) = self.corps[i].main.porte else { return };
        let j = self.indice(q).filter(|&j| self.sonne(j) && !self.sonne(i) && !self.corps[i].en_combat() && self.corps[i].combat.fuit <= self.tic);
        let Some(j) = j else { self.corps[i].main.porte = None; return };
        let (ou, dedans, cap) = (self.ou(i), self.corps[i].dedans, self.corps[i].cap);
        let c = &mut self.corps[j];
        ((c.x, c.y), c.dedans, c.cap) = (ou, dedans, cap);
        // Ceux d'ici le posent en arrivant chez lui.
        if !self.guide(self.corps[i].qui) && (dedans.is_some() || self.corps[i].chemin.is_empty()) { self.corps[i].main.porte = None; }
    }

    pub(super) fn soulever(&mut self, i: usize, j: usize) {
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        if self.porteur(b).is_some() { return; }
        self.corps[i].main.porte = Some(b);
        if !self.guide(a) { let toit = self.logis(b); return self.viser(i, Cible::Batiment(toit)); }
        if a == self.moi { let t = format!("Tu charges {} sur ton dos.", self.w.nom(b)); self.noter(t); }
    }

    /// Un voisin qui ne saigne plus ne reste pas par terre dans la rue : qui i ramènerait-il chez lui ?
    pub(super) fn a_ramener(&self, i: usize, autour: &[usize]) -> Option<Pid> {
        let a = self.corps[i].qui;
        if self.route.is_some() || self.bataille.is_some() || self.w.personnes[a].lieu != self.lieu || self.corps[i].sante.bras_perdus() > 0 { return None; }
        let pitie = self.w.personnes[a].traits.compassion > 52;
        autour.iter().copied().filter(|&k| self.sonne(k) && self.corps[k].sante.saigne == 0 && self.plan.dans(self.case(k)).is_none()).map(|k| self.corps[k].qui).find(|&q| {
            !self.guide(q) && !self.en_visite(q) && self.w.personnes[q].lieu == self.lieu && self.w.captif(q).is_none() && !self.dans_l_eau(q) && self.porteur(q).is_none()
                && self.w.opinion(a, q) > -25 && (pitie || self.w.proche(a, q) >= 2) && !self.corps.iter().any(|c| c.combat.tache == Some(Tache::Soulever(q)))
        })
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::sim;

    fn monde(g: u64) -> Monde { let mut w = sim::creer(Config { graine: g, annees: 200, population: 500 }); w.avancer(40 * 12); w }
    /// Le joueur et un habitant seuls sur la place, face à face.
    fn face_a_face(w: Monde, l: Lid) -> (Bulle, usize, usize) {
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        // Sans chien : le sien le défendrait.
        let q = b.corps.iter().map(|c| c.qui).find(|&q| q != moi && b.w.adulte(q) && b.w.bete_de(q, Betail::Chien).is_none() && !b.guide(q) && !b.en_visite(q) && b.w.personnes[q].lieu == l && b.w.captif(q).is_none()).unwrap();
        b.corps.retain(|c| c.qui == moi || c.qui == q);
        for p in [moi, q] {
            b.w.personnes[p].traits.armes = 50;
            let i = b.indice(p).unwrap();
            b.cesser(i);
            let c = &mut b.corps[i];
            (c.dedans, c.sante, c.arme, c.harnois, c.main) = (None, Sante::neuve(), Arme::Gourdin, Harnois::plein(Armure::Rien), Main::neuve());
        }
        let (i, j) = (b.indice(moi).unwrap(), b.indice(q).unwrap());
        let c = b.plan.praticable(CENTRE).unwrap();
        (b.corps[i].x, b.corps[i].y) = (c.0 * CASE + CASE / 2, c.1 * CASE + CASE / 2);
        (b.corps[j].x, b.corps[j].y) = (b.corps[i].x + 120, b.corps[i].y);
        (b, i, j)
    }

    #[test]
    fn on_sait_d_ou_vient_le_coup() {
        let w = monde(3);
        let (mut b, i, j) = face_a_face(w, 0);
        for (cap, cote) in [((-9, 0), Cote::Face), ((-9, 5), Cote::Face), ((0, 9), Cote::Flanc), ((0, -9), Cote::Flanc), ((9, 0), Cote::Dos), ((9, 4), Cote::Dos)] {
            b.corps[j].cap = cap;
            assert_eq!(b.cote(i, j), cote, "regard {cap:?}");
        }
    }

    /// Lever la garde au bon moment vaut mieux que la tenir, et la tenir vaut mieux que rien. Taper sans arrêt met à bout.
    #[test]
    fn la_garde_se_leve_a_temps() {
        let subir = |facon: usize| -> (i32, i32) {
            let (mut perdu, mut court) = (0, 0);
            for g in 1..=6 {
                let (mut b, i, j) = face_a_face(monde(g), 0);
                let (moi, q) = (b.moi, b.corps[j].qui);
                b.w.personnes[q].traits.courage = 100;
                b.engager(j, moi, false);
                for _ in 0..60 * TICS_PAR_SECONDE {
                    if b.indice(q).is_none() || b.indice(moi).is_none() || b.sonne(i) || b.sonne(j) { break; }
                    match facon { 1 if !b.corps[i].garde => b.ordonner(Ordre::Garde(true)), 2 => { let part = b.corps[j].elan().is_some_and(|t| t <= b.tic + 5); if part != b.corps[i].garde { b.ordonner(Ordre::Garde(part)); } } _ => {} }
                    // On encaisse sans rendre, pour ne mesurer que la garde.
                    b.corps[i].combat.contre = None;
                    b.violence();
                    b.tic += 1;
                    court += b.corps[j].a_court() as i32;
                }
                if let Some(c) = b.corps_de(moi) { perdu += MEMBRES.iter().map(|&m| m.plein() - c.sante.vie(m)).sum::<i32>(); }
            }
            (perdu, court)
        };
        let v: Vec<_> = [0, 1, 2].map(|f| std::thread::spawn(move || subir(f))).into_iter().map(|h| h.join().unwrap()).collect();
        println!("sans garde, garde tenue, garde à temps : {v:?}");
        assert!(v[2].0 < v[1].0 && v[1].0 < v[0].0, "{v:?}");
        assert!(v[1].1 > 0, "personne ne s'essouffle : {v:?}");
    }

    /// Poussé du bord, on s'accroche ; et si l'on se noie, la chronique sait qui a poussé.
    #[test]
    fn on_pousse_a_l_eau() {
        let (mut eau, mut noyes, mut sauves) = (0, 0, 0);
        for g in 1..=24 {
            let w = monde(g);
            let l = w.fleuve[0];
            let (mut b, i, j) = face_a_face(w, l);
            let (moi, q) = (b.moi, b.corps[j].qui);
            let Some((c, d)) = b.plan.quai else { continue };
            let Some(bord) = (0..40).map(|n| (c.0 - n * d.0, c.1 - n * d.1)).chain((0..40).map(|n| (c.0 + n * d.0, c.1 + n * d.1))).find(|&(x, y)| b.plan.sol((x, y)).passe() && b.plan.sol((x + d.0, y + d.1)) == Sol::Eau) else { continue };
            (b.corps[j].x, b.corps[j].y) = (bord.0 * CASE + 50, bord.1 * CASE + 50);
            (b.corps[i].x, b.corps[i].y) = (b.corps[j].x - d.0 * 100, b.corps[j].y - d.1 * 100);
            b.w.personnes[moi].traits.armes = 100;
            let n = b.w.evts.len();
            for _ in 0..8 { if !b.dans_l_eau(q) && b.debout(i) { (b.corps[i].main.ouvert, b.corps[i].main.souffle) = (0, SOUFFLE); b.renverser(i, j); } }
            if !b.dans_l_eau(q) { continue; }
            eau += 1;
            for _ in 0..4 * HEURE { b.tic(); if !b.dans_l_eau(q) { break; } }
            assert!(!b.dans_l_eau(q));
            if b.w.vivant(q) { sauves += 1; } else {
                noyes += 1;
                assert!(b.w.evts[n..].iter().any(|e| e.genre == Genre::Meurtre && e.acteurs.contains(&(Role::Victime, q)) && e.acteurs.iter().any(|a| a.1 == moi)), "graine {g} : noyé par personne");
            }
        }
        println!("à l'eau {eau}, noyés {noyes}, sauvés {sauves}");
        assert!(eau >= 12 && noyes > 0 && sauves > 0, "à l'eau {eau}, noyés {noyes}, sauvés {sauves}");
    }

    #[test]
    fn on_porte_un_blesse() {
        let (mut b, i, j) = face_a_face(monde(3), 0);
        let (moi, q) = (b.moi, b.corps[j].qui);
        b.coucher(j, moi);
        b.corps[j].sante.saigne = 0;
        b.ordonner(Ordre::Porter(q));
        for _ in 0..8 * TICS_PAR_SECONDE { b.tic(); }
        assert_eq!(b.porteur(q), Some(moi));
        let (x, y) = b.ou(b.indice(moi).unwrap());
        b.ordonner(Ordre::Aller(x + 9 * CASE, y));
        for _ in 0..6 * TICS_PAR_SECONDE { b.tic(); }
        let (i, j) = (b.indice(moi).unwrap_or(i), b.indice(q).unwrap());
        assert!(b.ou(i) == b.ou(j) && b.ecart(i, (x, y)) > 2 * CASE, "il n'a pas suivi");
        b.ordonner(Ordre::Porter(q));
        assert_eq!(b.porteur(q), None);
    }

    /// Les habitants parent, reculent, appuient leurs coups et ramènent leurs blessés sans que le joueur y soit pour rien.
    #[test]
    fn les_habitants_ont_la_main() {
        let v: Vec<[usize; 4]> = (1..=16u64).map(|g| std::thread::spawn(move || {
            let w = monde(g);
            let l = (0..w.lieux.len()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap();
            let mut b = Bulle::new(w, l);
            let mut n = [0; 4];
            for t in 0..JOUR {
                if t % (JOUR / 12) == 0 {
                    let v: Vec<Pid> = b.corps.iter().filter(|c| c.qui != b.moi && c.dedans.is_none() && b.w.adulte(c.qui)).map(|c| c.qui).collect();
                    if v.len() >= 2 {
                        for p in [v[0], v[1]] { b.w.personnes[p].traits.armes = 80; b.w.personnes[p].traits.courage = 90; }
                        let (i, j) = (b.indice(v[0]).unwrap(), b.indice(v[1]).unwrap());
                        let (x, y) = b.ou(j);
                        (b.corps[i].x, b.corps[i].y) = (x, y);
                        b.engager(i, v[1], false);
                    }
                }
                b.tic();
                n[0] += b.coups.iter().filter(|k| k.tic == b.tic && k.degats == PARE).count();
                n[1] += b.corps.iter().filter(|c| c.qui != b.moi && c.main.lourd).count();
                n[2] += b.corps.iter().filter(|c| c.qui != b.moi && c.main.recul > b.tic).count();
                n[3] += b.corps.iter().filter(|c| c.qui != b.moi && c.main.porte.is_some()).count();
            }
            n
        })).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect();
        println!("parades, coups appuyés, reculs, blessés portés : {v:?}");
        for k in 0..4 { assert!(v.iter().map(|n| n[k]).sum::<usize>() > 0, "{v:?}"); }
    }
}
