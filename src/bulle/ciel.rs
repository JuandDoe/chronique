//! La pluie, la neige et le froid vus de près. Le temps vient de la chronique ; ici, il entre sous les vêtements.
//!
//! Repères : Pluie, neige, brouillard, froid : le même ciel partout, calculé sans tirage (`Monde::ciel()`). Aussi : `src/sim/hiver.rs`, `jeu/src/ciel.rs`.

use super::*;
use crate::sim::rescapes::Peril;

/// À ce point, les doigts ne répondent plus, puis on s'écroule, puis on ne se relève pas.
const TRANSI: i32 = 5;
const GELE: i32 = 12;
const PERDU: i32 = 20;

impl Bulle {
    /// Le temps qu'il fait ici. Sur la route, c'est celui du plus rude des deux bouts.
    pub fn ciel(&self) -> Ciel {
        let quart = self.tic / (JOUR / 4) % 4;
        match self.route { None => self.w.ciel(self.lieu, quart), Some((a, b)) => { let (x, y) = (self.w.ciel(a, quart), self.w.ciel(b, quart)); if x as u8 > y as u8 { x } else { y } } }
    }
    pub fn enneige(&self) -> bool { match self.route { None => self.w.enneige(self.lieu), Some((a, b)) => self.w.enneige(a) || self.w.enneige(b) } }
    /// Ce qu'on voit, sur cent.
    pub(super) fn visibilite(&self) -> i32 { match self.ciel() { Ciel::Brouillard | Ciel::Tempete => 45, Ciel::Neige => 75, _ => 100 } }
    /// L'allure dans la neige, sur cent. Les chemins restent à peu près tassés.
    pub(super) fn dans_la_neige(&self, c: Case) -> i32 {
        if !self.enneige() || self.plan.dans(c).is_some() { return 100; }
        let sol = if matches!(self.plan.sol(c), Sol::Chemin | Sol::Place) { 100 } else { 80 };
        if self.ciel() == Ciel::Tempete { sol * 85 / 100 } else { sol }
    }

    fn a_l_abri(&self, i: usize) -> bool { self.corps[i].dedans.is_some() || self.a_couvert(i) || self.plan.dans(self.case(i)).is_some() }

    /// Ce qu'une heure dehors enlève de chaleur à p. Marcher ou travailler réchauffe.
    fn morsure(&self, p: Pid, bouge: bool) -> i32 {
        if !self.w.hiver() { return 0; }
        let nuit = (!(7..19).contains(&self.heure().0) && self.enneige()) as i32;
        let n = nuit + match self.ciel() { Ciel::Tempete => 3, Ciel::Neige | Ciel::Pluie => 1, _ => 0 };
        (n - if self.w.personnes[p].manteau { 2 } else { 0 } - bouge as i32).max(0)
    }

    /// Les heures de marche qu'on ne voit pas : elles comptent quand même.
    pub(super) fn grelotter(&mut self) { for p in self.les_miens() { let n = self.morsure(p, true); if n > 0 { *self.froid.entry(p).or_insert(0) += n; } } }

    /// À chaque heure : le froid gagne, ou s'en va près d'un feu.
    pub(super) fn avoir_froid(&mut self) {
        let miens = self.les_miens();
        self.froid.retain(|p, _| miens.contains(p));
        if self.captif.is_some() { self.froid.clear(); return; }
        for p in miens {
            let Some(i) = self.indice(p) else { continue };
            let avant = self.froid.get(&p).copied().unwrap_or(0);
            let bouge = !self.sonne(i) && (!self.corps[i].chemin.is_empty() || self.corps[i].en_combat() || p == self.moi && self.labeur.is_some());
            let n = self.morsure(p, bouge);
            // Au village, ou près des siens, on jette une couverture sur celui qui est tombé.
            let veille = self.sonne(i) && (self.route.is_none() || self.proches(i, 4 * CASE).iter().any(|&k| !self.sonne(k)));
            let apres = if self.a_l_abri(i) || self.pres_du_feu(i) { avant - 5 } else if n == 0 { avant - 1 } else if veille { avant - 3 } else { avant + n }.max(0);
            self.froid.insert(p, apres);
            let (moi, nom) = (p == self.moi, self.w.personnes[p].prenom.clone());
            if avant < TRANSI && apres >= TRANSI { self.noter(if moi { "Tu ne sens plus tes doigts. Il te faut un toit, ou un feu.".into() } else { format!("{nom} claque des dents.") }); }
            if apres >= PERDU && self.sonne(i) { if moi && self.en_rechapper(Peril::Froid) { return; } self.geler(p); continue; }
            if apres >= GELE && !self.sonne(i) && self.tranquille(i) {
                self.corps[i].sante.meurtrir(8);
                self.s_evanouir(i, &if moi { "Tu t'assieds une minute dans la neige. Juste une minute.".into() } else { format!("{nom} s'écroule de froid.") });
            }
        }
    }

    fn geler(&mut self, p: Pid) {
        let Some(i) = self.indice(p) else { return };
        let c = self.corps.remove(i);
        self.depouilles.push(Depouille { qui: p, x: c.x, y: c.y, cap: c.cap, arme: c.arme });
        self.froid.remove(&p);
        let causes: Vec<Eid> = self.w.lieux[self.lieu].neige.map(|n| n.1).into_iter().collect();
        self.w.mourir_de_froid(p, self.lieu, &causes);
        let t = if p == self.moi { format!("Tu ne te réveilles pas. Le froid t'a pris{}.", self.w.e(p)) } else { format!("{} est mort{} de froid.", self.w.nom(p), self.w.e(p)) };
        self.noter(t);
    }

    pub fn transi(&self, p: Pid) -> u8 { match self.froid.get(&p).copied().unwrap_or(0) { n if n >= GELE => 2, n if n >= TRANSI => 1, _ => 0 } }
}
