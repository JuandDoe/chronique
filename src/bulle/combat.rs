//! Les coups. On ne meurt pas d'une jauge vide : on perd un bras, on boite, on rampe, on perd son sang,
//! et l'on se réveille parfois. Tout est en nombres entiers, comme le reste de la bulle.

use super::*;
use crate::sim::rescapes::Peril;

/// Une minute à terre, à peu près.
const MINUTE: u64 = 60 * TICS_PAR_SECONDE;
/// Le temps entre l'élan et le coup.
pub const ELAN: u64 = 7;
/// Ce que dit un coup que la garde a arrêté net ; à zéro, il s'est perdu dans le vide.
pub const PARE: i32 = -1;
/// Panser ou fouiller prend quatre secondes.
const GESTE: u64 = 4 * TICS_PAR_SECONDE;
pub(super) const SANG: i32 = 1000;
/// Ce que vaut une jambe de bois, ou un bras de fer.
const GREFFE: i32 = 25;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Membre { Tete, Torse, BrasG, BrasD, JambeG, JambeD }

pub const MEMBRES: [Membre; 6] = [Membre::Tete, Membre::Torse, Membre::BrasG, Membre::BrasD, Membre::JambeG, Membre::JambeD];

impl Membre {
    pub fn plein(self) -> i32 { match self { Membre::Tete => 50, Membre::Torse => 90, _ => 45 } }
    pub fn nom(self) -> &'static str {
        match self { Membre::Tete => "tête", Membre::Torse => "torse", Membre::BrasG => "bras gauche", Membre::BrasD => "bras droit", Membre::JambeG => "jambe gauche", Membre::JambeD => "jambe droite" }
    }
    pub(super) fn jambe(self) -> bool { matches!(self, Membre::JambeG | Membre::JambeD) }
    fn vital(self) -> bool { matches!(self, Membre::Tete | Membre::Torse) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arme { Poings, Gourdin, Couteau, Marteau, Fourche, Epee }

impl Arme {
    pub fn nom(self) -> &'static str { match self { Arme::Poings => "mains nues", Arme::Gourdin => "gourdin", Arme::Couteau => "couteau", Arme::Marteau => "marteau", Arme::Fourche => "fourche", Arme::Epee => "épée" } }
    /// Dégâts au moins, dégâts au plus, allonge en centimètres, tics entre deux coups.
    pub(super) fn coup(self) -> (i32, i32, i32, u64) {
        match self { Arme::Poings => (8, 15, 150, 22), Arme::Gourdin => (11, 19, 165, 27), Arme::Couteau => (12, 22, 150, 22), Arme::Marteau => (17, 30, 165, 32), Arme::Fourche => (15, 26, 210, 32), Arme::Epee => (24, 40, 190, 28) }
    }
    pub(super) fn vaut(self) -> i32 { self.coup().1 }
    /// Une lame fait saigner, le reste assomme.
    pub(super) fn tranche(self) -> bool { matches!(self, Arme::Couteau | Arme::Fourche | Arme::Epee) }
    pub(super) fn de(m: Metier) -> Arme { match m { Metier::Chevalier | Metier::Noble => Arme::Epee, Metier::Artisan => Arme::Marteau, Metier::Paysan => Arme::Fourche, Metier::Marchand => Arme::Couteau, Metier::Pretre => Arme::Poings } }
}

/// Ce qui prend les coups à notre place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Armure { Rien, Cuir, Mailles }

impl Armure {
    /// Ce que cela arrête d'un coup, sur cent, quand c'est neuf.
    pub(super) fn vaut(self) -> i32 { match self { Armure::Rien => 0, Armure::Cuir => 20, Armure::Mailles => 40 } }
}

/// L'état d'un corps. Un membre à zéro ne sert plus ; la tête ou le torse à zéro, on s'effondre.
#[derive(Clone, Debug)]
pub struct Sante {
    vie: [i32; 6],
    /// Ce que chaque membre peut retrouver : zéro s'il est perdu, un peu avec du bois ou du fer à la place.
    max: [i32; 6],
    /// Les balafres : à la tête, au torse.
    balafres: [bool; 2],
    pub sang: i32,
    /// Le sang perdu, en demi-unités par seconde.
    pub saigne: i32,
    /// Sans connaissance jusqu'à ce tic.
    pub sonne: u64,
}

impl Sante {
    pub(super) fn neuve() -> Sante { Sante { vie: MEMBRES.map(Membre::plein), max: MEMBRES.map(Membre::plein), balafres: [false; 2], sang: SANG, saigne: 0, sonne: 0 } }
    /// Ce que la chronique sait de ce corps : un bras laissé à la guerre, une jambe de bois, une balafre.
    pub(super) fn selon(mut self, membres: &[Moignon; 4], balafres: [bool; 2]) -> Sante {
        self.balafres = balafres;
        for (m, x) in [Membre::BrasG, Membre::BrasD, Membre::JambeG, Membre::JambeD].into_iter().zip(membres) {
            match x { Moignon::Perdu => (self.max[m as usize], self.vie[m as usize]) = (0, 0), Moignon::Remplace if !self.greffe(m) => self.greffer(m), Moignon::Entier if self.max[m as usize] < m.plein() => self.ranimer(Some(m)), _ => {} }
        }
        self
    }
    /// Guérie, mais ce qui est perdu reste perdu.
    pub(super) fn refaite(&self) -> Sante { Sante { vie: self.max, max: self.max, balafres: self.balafres, ..Sante::neuve() } }
    pub fn perdu(&self, m: Membre) -> bool { self.max[m as usize] == 0 }
    pub fn greffe(&self, m: Membre) -> bool { self.max[m as usize] == GREFFE }
    pub(super) fn greffer(&mut self, m: Membre) { (self.max[m as usize], self.vie[m as usize]) = (GREFFE, GREFFE); }
    pub(super) fn marquee(&self) -> bool { self.balafres != [false; 2] || MEMBRES.iter().any(|&m| self.max[m as usize] < m.plein()) }
    pub(super) fn meurtrir(&mut self, n: i32) { for m in MEMBRES { let v = &mut self.vie[m as usize]; *v = (*v - n).max(8.min(*v)); } }
    /// Ce qui ne partira plus.
    pub(super) fn marques(&self) -> String {
        let mut v = vec![];
        for m in MEMBRES { if self.perdu(m) { v.push(format!("{} perdu{}", m.nom(), if m.jambe() { "e" } else { "" })); } else if self.greffe(m) { v.push(format!("{} de {}", m.nom(), if m.jambe() { "bois" } else { "fer" })); } }
        if self.balafres[0] { v.push("balafre au visage".into()); }
        if self.balafres[1] { v.push("cicatrice en travers du torse".into()); }
        v.join(", ")
    }
    fn faible(&self, m: Membre) -> bool { !self.perdu(m) && self.vie(m) * 5 < self.max[m as usize] * 2 }
    pub fn vie(&self, m: Membre) -> i32 { self.vie[m as usize] }
    pub fn hors_d_usage(&self, m: Membre) -> bool { self.vie(m) <= 0 }
    fn perdus(&self, m: [Membre; 2]) -> usize { m.into_iter().filter(|&m| self.hors_d_usage(m)).count() }
    pub fn jambes_perdues(&self) -> usize { self.perdus([Membre::JambeG, Membre::JambeD]) }
    pub fn bras_perdus(&self) -> usize { self.perdus([Membre::BrasG, Membre::BrasD]) }
    /// Trop abîmé pour travailler ou chercher les ennuis.
    pub fn mal_en_point(&self) -> bool { self.sang < SANG * 3 / 5 || MEMBRES.iter().any(|&m| self.faible(m)) }
    /// Ce qu'il reste d'allure, sur cent.
    pub(super) fn allure(&self) -> i32 {
        match self.jambes_perdues() { 0 if [Membre::JambeG, Membre::JambeD].iter().any(|&m| self.faible(m)) => 75, 0 => 100, 1 => 45, _ => 18 }
    }
    pub(super) fn intacte(&self) -> bool { self.saigne == 0 && self.sang == SANG && self.vie == self.max }
    /// Ce qui se voit de loin.
    pub(super) fn plaies(&self) -> Option<String> {
        let mut v: Vec<&str> = MEMBRES.iter().filter(|&&m| !m.vital() && self.hors_d_usage(m) && !self.perdu(m)).map(|m| m.nom()).collect();
        if v.is_empty() && self.mal_en_point() { v.push("mal en point"); }
        if self.saigne > 0 { v.push("perd son sang"); }
        (!v.is_empty()).then(|| format!("Blessures : {}", v.join(", ")))
    }
    /// Comme si rien ne s'était passé, ou presque. Un membre rendu l'est pour de bon.
    pub(super) fn ranimer(&mut self, m: Option<Membre>) {
        if let Some(m) = m { (self.max[m as usize], self.vie[m as usize]) = (m.plein(), m.plein()); }
        for m in MEMBRES { let v = &mut self.vie[m as usize]; *v = (*v).max(self.max[m as usize] * 2 / 3); }
        (self.sang, self.saigne, self.sonne) = (self.sang.max(SANG * 4 / 5), 0, 0);
    }
    /// Debout, mais tout juste.
    pub(super) fn affaiblie(mut self) -> Sante { for m in MEMBRES { self.vie[m as usize] = self.max[m as usize] / 3; } self.sang = SANG * 3 / 5; self }
    pub(super) fn guerir(&mut self, n: i32) {
        for m in MEMBRES { self.vie[m as usize] = (self.vie[m as usize] + n).min(self.max[m as usize]); }
        if self.saigne == 0 { self.sang = (self.sang + 8 * n).min(SANG); }
    }
    /// Sans soins, la plaie se fermera-t-elle trop tard ? Elle perd la moitié de `saigne` par seconde, et se ferme d'un cran toutes les trois.
    pub(super) fn mourra(&self) -> bool { self.sang <= 3 * self.saigne * (self.saigne + 2) / 4 }
    fn condamne(&self) -> bool { self.sang <= 0 || [Membre::Tete, Membre::Torse].iter().any(|&m| self.vie(m) <= -m.plein()) }
}

/// Un coup porté, pour le montrer.
#[derive(Clone, Copy, Debug)]
pub struct Coup { pub tic: u64, pub x: i32, pub y: i32, pub sur: Pid, pub degats: i32, pub sanglant: bool,
    /// Qui frappait, et d'où.
    pub par: Option<(Pid, i32, i32)> }

/// Un mort reste là où il est tombé, jusqu'à la nuit.
#[derive(Clone, Debug)]
pub struct Depouille { pub qui: Pid, pub x: i32, pub y: i32, pub cap: (i32, i32), pub arme: Arme }

/// Deux camps : ceux qui ont commencé, et les autres.
#[derive(Clone, Debug)]
pub(super) struct Querelle {
    pub a: Vec<Pid>,
    pub b: Vec<Pid>,
    pub evt: Eid,
    /// Le premier coup est parti, et les gens autour ont choisi.
    pub vue: bool,
    secours: usize,
}

impl Querelle { pub(super) fn new(a: Vec<Pid>, b: Vec<Pid>, evt: Eid) -> Querelle { Querelle { a, b, evt, vue: false, secours: 0 } } }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tache { Panser(Pid), Fouiller(Pid), Soulever(Pid) }

/// Ce que quelqu'un est en train de vivre de violent.
#[derive(Clone, Debug)]
pub(super) struct Combat {
    pub contre: Option<Pid>,
    /// La bête sur laquelle il marche, et la dernière à l'avoir mordu.
    pub bete: Option<usize>,
    mordu: Option<(Espece, usize)>,
    /// Continue de frapper même à terre.
    pub(super) acharne: bool,
    /// Le dernier tic où l'adversaire était à portée.
    pub contact: u64,
    pub fuit: u64,
    pub prochain: u64,
    pub frappe: Option<u64>,
    /// Le tic où la flèche partira.
    pub vise: Option<u64>,
    pub tache: Option<Tache>,
    pub geste: u64,
    /// Le dernier à l'avoir blessé, et s'il a frappé quelqu'un à terre.
    pub(super) dernier: Option<Pid>,
    pub(super) acheve: bool,
    lecons: i32,
}

impl Combat {
    pub(super) fn paix() -> Combat { Combat { contre: None, bete: None, mordu: None, acharne: false, contact: 0, fuit: 0, prochain: 0, frappe: None, vise: None, tache: None, geste: 0, dernier: None, acheve: false, lecons: 0 } }
    /// Le calme revient, mais on sait encore de qui viennent les plaies.
    pub(super) fn apaise(&self) -> Combat { Combat { mordu: self.mordu, dernier: self.dernier, acheve: self.acheve, lecons: self.lecons, ..Combat::paix() } }
}

impl Corps {
    pub fn en_combat(&self) -> bool { self.combat.contre.is_some() || self.combat.bete.is_some() }
    /// Le tic où son prochain coup portera, s'il a pris son élan.
    pub fn elan(&self) -> Option<u64> { self.combat.frappe }
    pub fn occupe(&self) -> bool { self.combat.geste > 0 }
    /// Il ne va nulle part.
    pub fn chemin_vide(&self) -> bool { self.chemin.is_empty() }
}

impl Bulle {
    pub fn a_terre(&self, p: Pid) -> bool { self.corps_de(p).is_some_and(|c| c.sante.sonne != 0) }
    pub(super) fn d_ou(&self, i: usize) -> Option<(Pid, i32, i32)> { let c = &self.corps[i]; Some((c.qui, c.x, c.y)) }
    pub(super) fn sonne(&self, i: usize) -> bool { self.corps[i].sante.sonne != 0 }
    pub(super) fn debout(&self, i: usize) -> bool { !self.sonne(i) && self.corps[i].dedans.is_none() }
    /// Ni combat, ni fuite, ni soins : libre de suivre sa journée.
    pub(super) fn tranquille(&self, i: usize) -> bool { let c = &self.corps[i].combat; !self.sonne(i) && c.contre.is_none() && c.bete.is_none() && c.tache.is_none() && c.fuit <= self.tic && self.corps[i].main.porte.is_none() && !self.dans_l_eau(self.corps[i].qui) }
    pub(super) fn ecart(&self, i: usize, (x, y): (i32, i32)) -> i32 { let c = &self.corps[i]; (((c.x - x).pow(2) + (c.y - y).pow(2)) as u32).isqrt() as i32 }
    pub(super) fn ou(&self, i: usize) -> (i32, i32) { (self.corps[i].x, self.corps[i].y) }
    pub(super) fn proches(&self, i: usize, rayon: i32) -> Vec<usize> {
        let ici = self.ou(i);
        (0..self.corps.len()).filter(|&k| k != i && self.corps[k].dedans.is_none() && self.ecart(k, ici) <= rayon).collect()
    }
    pub(super) fn tourner(&mut self, i: usize, (x, y): (i32, i32)) {
        let (dx, dy) = (x - self.corps[i].x, y - self.corps[i].y);
        if (dx, dy) != (0, 0) { self.corps[i].cap = (dx, dy); }
    }
    pub(super) fn querelle(&self, x: Pid, y: Pid) -> Option<usize> {
        self.querelles.iter().position(|q| q.a.contains(&x) && q.b.contains(&y) || q.a.contains(&y) && q.b.contains(&x))
    }

    // ---------- Ce que demande le joueur ----------

    pub(super) fn attaquer(&mut self, i: usize, q: Pid) {
        let Some(j) = self.indice(q) else { return };
        if i == j || self.guide(q) { return; }
        if !self.w.adulte(q) { return self.noter("Tu ne lèveras pas la main sur un enfant.".into()); }
        if self.corps[i].sante.bras_perdus() == 2 { return self.noter("Tes deux bras ne répondent plus.".into()); }
        let acharne = self.sonne(j);
        self.engager(i, q, acharne);
    }

    pub(super) fn entreprendre(&mut self, i: usize, t: Tache) { let c = &mut self.corps[i].combat; c.tache = Some(t); c.geste = 0; }

    /// Un ordre du joueur interrompt tout ce qu'il faisait.
    pub(super) fn cesser(&mut self, i: usize) {
        let c = &mut self.corps[i].combat;
        (c.contre, c.bete, c.tache, c.frappe, c.vise, c.geste) = (None, None, None, None, None, 0);
        (self.corps[i].main.pousse, self.corps[i].main.pas) = (None, false);
        self.corps[i].cible = None;
        self.corps[i].chemin.clear();
    }

    pub(super) fn engager(&mut self, i: usize, q: Pid, acharne: bool) {
        self.cesser(i);
        self.corps[i].pause = 0;
        self.corps[i].fait = Fait::SeBat;
        let c = &mut self.corps[i].combat;
        (c.contre, c.acharne, c.contact, c.fuit) = (Some(q), acharne, self.tic, 0);
        c.prochain = c.prochain.max(self.tic + 6);
    }

    pub(super) fn fuir(&mut self, i: usize) {
        self.cesser(i);
        self.corps[i].pause = 0;
        self.corps[i].fait = Fait::Fuit;
        if !self.habite_ici(self.corps[i].qui) { self.partir(i); self.corps[i].fait = Fait::Fuit; self.corps[i].combat.fuit = self.tic + MINUTE; return; }
        self.corps[i].combat.fuit = self.tic + 45 * TICS_PAR_SECONDE;
        let mut b = self.logis(self.corps[i].qui);
        // Chez soi, si ce n'est pas là qu'est le danger.
        if self.pieces.contains(&b) { if let Some(k) = (0..self.plan.batiments.len()).find(|k| !self.pieces.contains(k) && self.plan.batiments[*k].usage != Usage::Camp) { b = k; } }
        self.viser(i, Cible::Batiment(b));
    }

    // ---------- À chaque tic ----------

    pub(super) fn violence(&mut self) {
        for i in 0..self.corps.len() { self.reprendre_souffle(i); self.lutter(i); self.s_ecarter(i); self.s_affairer(i); }
        if self.tic.is_multiple_of(TICS_PAR_SECONDE) {
            for i in 0..self.corps.len() { self.saigner(i); }
            for i in 0..self.corps.len() { self.tenter_le_don(i); }
            for i in 0..self.corps.len() { if self.corps[i].qui != self.moi { self.s_emouvoir(i); } }
            self.mener_bataille();
            self.recevoir();
            self.etre_sollicite();
        }
        if self.tic.is_multiple_of(HEURE) { for i in 0..self.corps.len() { self.guerir(i); } }
        let morts: Vec<Pid> = self.corps.iter().filter(|c| c.sante.condamne()).map(|c| c.qui).collect();
        for v in morts {
            if v == self.moi && self.en_rechapper(if self.indice(v).is_some_and(|i| self.corps[i].combat.mordu.is_some()) { Peril::Crocs } else { Peril::Coups }) { continue; }
            self.trepasser(v);
        }
        let t = self.tic;
        self.feux.retain(|f| t - f.0 < 2 * TICS_PAR_SECONDE);
        self.coups.retain(|c| t - c.tic < 2 * TICS_PAR_SECONDE);
    }

    fn lutter(&mut self, i: usize) {
        if let Some(b) = self.corps[i].combat.bete { return self.lutter_contre_une_bete(i, b); }
        let Some(q) = self.corps[i].combat.contre else { return };
        if self.sonne(i) || self.dans_l_eau(self.corps[i].qui) { return; }
        if self.corps[i].main.pas { if self.corps[i].chemin.is_empty() { self.corps[i].main.pas = false; } else { return; } }
        let but = self.indice(q).filter(|&j| self.corps[j].dedans.is_none() && !self.dans_l_eau(q) && (!self.sonne(j) || self.corps[i].combat.acharne));
        let Some(j) = but else {
            let vaincu = self.indice(q).filter(|&j| self.sonne(j));
            self.cesser(i);
            if let Some(j) = vaincu { self.triompher(i, j); }
            return;
        };
        let moi = self.corps[i].qui == self.moi;
        let ici = self.ou(j);
        let arme = self.arme_en_main(i, j);
        let (_, _, allonge, cadence) = arme.coup();
        let d = self.ecart(i, ici);
        // Déséquilibré, on ne peut ni frapper ni même se tourner.
        if self.corps[i].main.ouvert > self.tic || self.corps[i].main.recul > self.tic { return; }
        if self.corps[i].combat.frappe.is_none() && self.serieux(i, j) && self.tirer(i, ici, Proie::Homme(q)) { return; }
        if let Some(t) = self.corps[i].combat.frappe {
            if self.tic < t { return; }
            self.corps[i].combat.frappe = None;
            // Tourner le dos ne met pas hors d'atteinte : le bras part, le corps suit.
            if d <= allonge + 120 { self.frapper(i, j); } else if std::mem::take(&mut self.corps[i].main.lourd) { self.s_emporter(i); }
            return;
        }
        if d > allonge {
            let patience = 10 * TICS_PAR_SECONDE + self.w.personnes[self.corps[i].qui].traits.courage as u64 * 4;
            if !moi && self.tic - self.corps[i].combat.contact > patience { return self.cesser(i); }
            if self.corps[i].chemin.is_empty() || self.tic.is_multiple_of(8) {
                let c = self.case(j);
                self.diriger(i, c);
                if self.corps[i].chemin.is_empty() && d > allonge + CASE { self.cesser(i); }
            }
            return;
        }
        self.corps[i].chemin.clear();
        self.corps[i].combat.contact = self.tic;
        self.tourner(i, ici);
        if self.tic >= self.corps[i].combat.prochain && self.corps[i].sante.bras_perdus() < 2 {
            if self.tenter_l_epaule(i, j) { return; }
            let Some(elan) = self.armer(i, arme, Some(j)) else { return };
            let lent = if self.corps[i].garde { 2 } else { 1 };
            let repos = cadence * lent * if self.corps[i].a_court() { 3 } else { 2 } / 2 + elan - ELAN + self.alea.entre(0, 8) as u64;
            let c = &mut self.corps[i].combat;
            (c.frappe, c.prochain) = (Some(self.tic + elan), self.tic + repos);
        } else { self.contourner(i, j); }
    }

    /// Deux combattants ne tiennent pas au même endroit : celui-ci fait un pas de côté.
    fn s_ecarter(&mut self, i: usize) {
        if !(self.corps[i].en_combat() || self.en_visite(self.corps[i].qui)) || !self.debout(i) { return; }
        let (x, y) = self.ou(i);
        let Some(k) = self.proches(i, 110).into_iter().find(|&k| !self.sonne(k)) else { return };
        let (dx, dy) = (x - self.corps[k].x, y - self.corps[k].y);
        // Exactement au même endroit, chacun part d'un côté selon son rang.
        let (dx, dy) = if (dx, dy) == (0, 0) { (if i < k { 1 } else { -1 }, 0) } else { (dx, dy) };
        let pas = (5 * self.corps[i].sante.allure() / 100).max(1);
        self.glisser_de(i, (dx, dy), pas);
    }

    /// On ne sort une arme que contre une arme, ou par haine. Le joueur se sert de ce qu'il a.
    fn arme_en_main(&self, i: usize, j: usize) -> Arme { if self.serieux(i, j) { self.corps[i].arme } else { Arme::Poings } }
    fn serieux(&self, i: usize, j: usize) -> bool {
        let (a, b) = (&self.corps[i], &self.corps[j]);
        self.guide(a.qui) || self.en_ligne(a.qui).is_some() || a.arme == Arme::Gourdin || b.arme != Arme::Poings && (b.qui == self.moi || b.degaine) || self.w.opinion(a.qui, b.qui) < -85
    }

    /// L'adresse aux armes, une fois comptés les blessures et l'âge.
    pub(super) fn adresse(&self, i: usize) -> i32 {
        let c = &self.corps[i];
        let a = self.w.personnes[c.qui].traits.armes * (100 - 30 * c.sante.bras_perdus() as i32 - 20 * (c.sante.jambes_perdues() > 0) as i32) / 100;
        a * if self.faim(c.qui) >= 2 { 70 } else { 100 } / 100 - self.w.declin(c.qui)
    }

    fn frapper(&mut self, i: usize, j: usize) {
        let b = self.corps[j].qui;
        let arme = self.arme_en_main(i, j);
        self.corps[i].degaine = arme != Arme::Poings;
        let surprise = self.par_surprise(i, j);
        self.declarer(i, j);
        // Déclarer peut décider l'autre à fuir ou à se battre ; le coup est déjà parti.
        let inerte = self.sonne(j);
        // Dans une porte, il n'en vient qu'un à la fois.
        let foule = if self.a_l_etroit(self.case(j)) { 1 } else { self.corps.iter().filter(|c| c.combat.contre == Some(b)).count() as i32 };
        let cote = self.abrite(j, self.cote(i, j));
        let lourd = std::mem::take(&mut self.corps[i].main.lourd);
        if !inerte && !surprise && self.parer(i, j, cote) { return; }
        let couvert = self.corps[j].garde && !inerte && cote == mains::Cote::Face;
        // Une garde tenue depuis longtemps cède sous un coup appuyé.
        let garde = couvert && !lourd;
        let chance = 65 + self.adresse(i) / 2 - self.adresse(j) / 2 + 5 * (foule - 1).clamp(0, 3) - if garde { 25 } else { 0 } + self.justesse(i, j, cote) - if !inerte && self.serre_les_rangs(j) { 10 } else { 0 };
        self.apprendre_a_se_battre(i);
        self.apprendre_a_se_battre(j);
        let (x, y) = self.ou(j);
        let coup = Coup { tic: self.tic, x, y, sur: b, degats: 0, sanglant: false, par: self.d_ou(i) };
        if !inerte && !surprise && !self.alea.pct(chance.clamp(8, 95)) { self.coups.push(coup); if lourd { self.s_emporter(i); } return; }
        if couvert && lourd { self.enfoncer_la_garde(j); }
        let m = if inerte || surprise { Membre::Torse } else { self.ou_le_coup_tombe(i, j) };
        let (min, max) = self.mordant(self.corps[i].qui, arme);
        let mut n = self.alea.i32(min, max) * (70 + self.adresse(i).max(0) * 6 / 10) / 100 * self.mord(i, arme) / 100;
        if garde { n = n * 2 / 3; }
        if lourd { n = n * 17 / 10; }
        if self.corps[i].a_court() { n = n * 3 / 4; }
        if surprise { n *= if arme.tranche() { 3 } else { 2 }; self.noter(format!("{} n'a rien vu venir.", self.w.nom(b))); }
        let lice = self.en_lice();
        let n = if lice { n } else { n * self.charger_au_galop(self.corps[i].qui) / 100 };
        self.emousser(i, j, m, arme);
        let n = self.encaisser(j, m, if lice { n / 2 } else { n }, false);
        self.blesser(i, j, m, n, arme.tranche() && !lice, inerte);
    }

    pub(super) fn membre_au_hasard(&mut self) -> Membre { match self.alea.i32(0, 99) { 0..10 => Membre::Tete, 10..40 => Membre::Torse, 40..54 => Membre::BrasG, 54..68 => Membre::BrasD, 68..84 => Membre::JambeG, _ => Membre::JambeD } }

    /// Ce que n dégâts font à un membre, et ce qui s'ensuit.
    pub(super) fn blesser(&mut self, i: usize, j: usize, m: Membre, n: i32, tranche: bool, inerte: bool) {
        let (a, b, (x, y)) = (self.corps[i].qui, self.corps[j].qui, self.ou(j));
        if !inerte && self.couvrir(a, b, n) { return self.reagir(j, a); }
        self.coups.push(Coup { tic: self.tic, x, y, sur: b, degats: n, sanglant: tranche, par: self.d_ou(i) });
        let c = &mut self.corps[j];
        let avant = c.sante.vie[m as usize];
        c.sante.vie[m as usize] = (avant - n).max(if c.sante.perdu(m) { 0 } else { -m.plein() });
        // Une lame sur un membre déjà mort l'emporte.
        let coupe = !m.vital() && tranche && avant <= 0 && n >= 14 && !c.sante.perdu(m);
        let bois = c.sante.greffe(m);
        if coupe { (c.sante.max[m as usize], c.sante.vie[m as usize]) = (0, 0); }
        let marque = m.vital() && tranche && avant > 0 && avant <= n;
        if marque { c.sante.balafres[m as usize] = true; }
        c.sante.saigne += if tranche { n / 5 } else { n / 15 };
        (c.touche, c.combat.dernier, c.combat.mordu, c.combat.geste) = (self.tic, Some(a), None, 0);
        c.combat.acheve |= inerte;
        if avant > 0 && avant <= n {
            if m.vital() { if !inerte { self.tomber(j, Some(a)); } } else if b == self.moi {
                self.noter(match m { Membre::JambeG | Membre::JambeD if self.corps[j].sante.jambes_perdues() == 2 => "Tes jambes ne te portent plus. Tu rampes.".into(), Membre::JambeG | Membre::JambeD => format!("Ta {} cède. Tu boites.", m.nom()), _ => format!("Ton {} ne répond plus.", m.nom()) });
            } else if a == self.moi { let t = format!("{} n'a plus l'usage de {} {}.", self.w.nom(b), if matches!(m, Membre::JambeG | Membre::JambeD) { "sa" } else { "son" }, m.nom()); self.noter(t); }
        }
        if marque { match self.querelle(a, b).map(|q| self.querelles[q].evt) { Some(e) => self.w.marquer(b, m as usize, e), None => self.w.personnes[b].balafres[m as usize] = true } }
        if coupe {
            let (e, nom) = (self.querelle(a, b).map(|q| self.querelles[q].evt), m.nom());
            if bois { if let Some(k) = MEMBRES_PERDABLES.iter().position(|&x| x == nom) { self.w.personnes[b].membres[k] = Moignon::Perdu; } self.noter(format!("La {nom} {} vole en morceaux.", de(&self.w.nom(b))).replace("La bras", "Le bras")); }
            else {
                if let Some(e) = e { self.w.mutiler(a, b, e, nom); }
                let t = if b == self.moi { format!("Tu perds {} {nom}.", if m.jambe() { "la" } else { "le" }) } else { format!("{} perd {} {nom}.", self.w.nom(b), if m.jambe() { "la" } else { "le" }) };
                self.noter(t);
            }
        }
        // Qui vient de perdre un bras ne reste pas debout à attendre qu'on lui prenne l'autre.
        let fini = coupe && !bois && !inerte && !self.sonne(j);
        if fini { self.tomber(j, Some(a)); }
        if self.duellistes(a, b) { return self.compter_les_touches(a, b, n); }
        if fini { return; }
        self.reagir(j, a);
    }

    /// Des crocs, ou des griffes. Cela saigne, et il n'y a personne à haïr.
    pub(super) fn mordre(&mut self, j: usize, m: Membre, n: i32, par: (Espece, usize)) {
        let (b, (x, y)) = (self.corps[j].qui, self.ou(j));
        self.coups.push(Coup { tic: self.tic, x, y, sur: b, degats: n, sanglant: true, par: None });
        let c = &mut self.corps[j];
        let avant = c.sante.vie[m as usize];
        c.sante.vie[m as usize] = (avant - n).max(-m.plein());
        c.sante.saigne += n / 5;
        (c.touche, c.combat.dernier, c.combat.mordu, c.combat.geste) = (self.tic, None, Some(par), 0);
        if avant <= 0 || avant > n { return; }
        if m.vital() { if b == self.moi { self.noter("Tu tombes. Des souffles chauds, puis tout devient noir.".into()); } return self.tomber(j, None); }
        if b == self.moi { self.noter(if m.jambe() { format!("Les crocs lâchent ta {}. Tu boites.", m.nom()) } else { format!("Ton {} ne répond plus.", m.nom()) }); }
    }

    /// On apprend en frappant, et plus encore en prenant des coups.
    pub(super) fn apprendre_a_se_battre(&mut self, i: usize) {
        let p = self.corps[i].qui;
        let niveau = self.w.personnes[p].traits.armes;
        let c = &mut self.corps[i].combat;
        c.lecons += 1;
        if niveau < 100 && c.lecons > niveau / 4 {
            c.lecons = 0;
            self.w.personnes[p].traits.armes += 1;
        }
    }

    /// Le premier coup entre deux personnes : la chronique l'apprend, et les gens autour choisissent.
    pub(super) fn declarer(&mut self, i: usize, j: usize) {
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        let connue = self.querelle(a, b);
        if connue.is_some_and(|n| self.querelles[n].vue) { return; }
        let n = connue.unwrap_or_else(|| {
            let evt = self.w.agresser(a, b);
            self.querelles.push(Querelle::new(self.camp(a), self.camp(b), evt));
            self.querelles.len() - 1
        });
        self.querelles[n].vue = true;
        // Les renforts vont à ceux qui n'ont pas commencé.
        let (a, b) = if self.querelles[n].a.contains(&a) { (a, b) } else { (b, a) };
        if connue.is_some() {} else if a != self.moi && b != self.moi { let t = format!("{} s'en prend à {}.", self.w.nom(a), self.w.nom(b)); self.noter(t); }
        else if b == self.moi { let t = format!("{} t'attaque !", self.w.nom(a)); self.noter(t); }
        for k in self.proches(j, 18 * CASE) {
            let q = self.corps[k].qui;
            if k == i || self.guide(q) || self.en_visite(q) || !self.debout(k) || self.corps[k].en_combat() { continue; }
            let w = &self.w;
            let t = w.personnes[q].traits;
            // Les siens et les gardes s'en mêlent, sauf contre leur propre sang.
            let devoir = w.proche(q, b) >= 2 || w.lien_avec(q, b).is_some_and(|k| k.ami) || (w.personnes[q].metier == Metier::Chevalier || w.est_garde(q)) && w.opinion(q, b) > -40;
            if self.querelles[n].secours < 2 && w.adulte(q) && devoir && w.proche(q, a) < 2 && t.courage + t.armes > 90 && !self.corps[k].sante.mal_en_point() {
                self.querelles[n].b.push(q);
                self.querelles[n].secours += 1;
                self.engager(k, a, false);
            } else if !w.adulte(q) || t.courage < 40 { self.fuir(k); } else {
                let ici = self.ou(j);
                self.corps[k].chemin.clear();
                self.corps[k].pause = self.tic + 4 * TICS_PAR_SECONDE;
                self.tourner(k, ici);
            }
        }
    }

    /// Celui qui prend un coup rend les coups, ou s'enfuit.
    pub(super) fn reagir(&mut self, j: usize, a: Pid) {
        if self.sonne(j) || self.en_duel(self.corps[j].qui) { return; }
        let c = &self.corps[j];
        if c.qui == self.moi {
            // Sans autre ordre, on se défend.
            if self.tranquille(j) && c.chemin.is_empty() && c.sante.bras_perdus() < 2 { self.engager(j, a, false); }
            return;
        }
        if c.combat.fuit > self.tic { return; }
        let t = self.w.personnes[c.qui].traits;
        let mal = c.sante.mal_en_point() || c.sante.bras_perdus() == 2;
        let coeur = t.courage + t.armes / 3 + self.alea.i32(-15, 15) - if mal { 25 } else { 0 } + if self.en_ligne(c.qui).is_some() { 30 } else if self.bande.contains(&c.qui) { 20 } else { 0 };
        if c.sante.bras_perdus() == 2 || coeur < 28 { if a == self.moi { let t = format!("{} s'enfuit.", self.w.nom(self.corps[j].qui)); self.noter(t); } self.fuir(j); }
        else if c.combat.contre.is_none() { self.engager(j, a, false); }
    }

    fn tomber(&mut self, j: usize, par: Option<Pid>) {
        let b = self.corps[j].qui;
        self.cesser(j);
        let secondes = self.alea.entre(50, 100) as u64;
        self.corps[j].sante.sonne = self.tic + secondes * TICS_PAR_SECONDE;
        (self.corps[j].combat.fuit, self.corps[j].combat.acheve) = (0, false);
        if b == self.moi { self.retenir_la_defaite(par); }
        let Some(a) = par else { return };
        // D'une bataille, on ne raconte pas chaque chute.
        if self.en_ligne(b).is_some() && !self.guide(a) && !self.guide(b) { return; }
        if self.bataille.is_some() {} else if let Some(q) = self.querelle(a, b) { let e = self.querelles[q].evt; self.w.completer_rixe(e, "rixe_chute", a, b); }
        self.retenir_la_chute(b, a);
        if self.guide(a) && !self.guide(b) { self.regler_les_comptes(b); }
        let t = if b == self.moi { format!("{} te met à terre. Tout devient noir.", self.w.nom(a)) } else { format!("{} s'effondre.", self.w.nom(b)) };
        self.noter(t);
    }

    /// Tombe sans que personne l'ait touché.
    pub(super) fn s_evanouir(&mut self, i: usize, mots: &str) { self.tomber(i, None); self.noter(mots.into()); }

    /// L'autre est à terre. La plupart en restent là ; la haine achève, l'avidité fouille.
    fn triompher(&mut self, i: usize, j: usize) {
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        if self.guide(a) || self.duellistes(a, b) { return; }
        // On l'a payé pour un coup, pas pour deux.
        if self.affaire_de(a) == Some(Affaire::Besogne) { return; }
        if self.vient_se_servir(a, b) { return self.entreprendre(i, Tache::Fouiller(b)); }
        let w = &self.w;
        let t = w.personnes[a].traits;
        if w.opinion(a, b) < -95 && t.compassion < 60 && w.proche(a, b) < 2 { self.engager(i, b, true); }
        else if t.avidite > 62 && t.honneur < 50 || w.personnes[a].metier == Metier::Chevalier && self.corps[j].arme != Arme::Poings && b == self.moi { self.entreprendre(i, Tache::Fouiller(b)); }
    }

    // ---------- Le sang, le temps, la mort ----------

    fn saigner(&mut self, i: usize) {
        let caille = self.tic.is_multiple_of(3 * TICS_PAR_SECONDE);
        let s = &mut self.corps[i].sante;
        if s.saigne > 0 { s.sang -= (s.saigne + 1) / 2; if caille { s.saigne -= 1; } }
        if s.sang < SANG * 2 / 5 {
            let deja = s.sonne != 0;
            s.sonne = s.sonne.max(self.tic + MINUTE / 3);
            if !deja { let par = self.corps[i].combat.dernier; self.tomber(i, par); }
            // Le corps refait un peu de sang, une fois la plaie fermée.
            let s = &mut self.corps[i].sante;
            if s.saigne == 0 { s.sang += 4; }
        } else if s.sonne != 0 && s.sonne <= self.tic {
            s.sonne = 0;
            for m in [Membre::Tete, Membre::Torse] { s.vie[m as usize] = s.vie[m as usize].max(8); }
            if self.corps[i].qui == self.moi { self.reveil = true; }
        }
    }

    fn guerir(&mut self, i: usize) {
        // Rien ne se referme tant qu'on se bat.
        if self.corps[i].touche + MINUTE / 2 > self.tic && self.corps[i].touche > 0 { return; }
        if self.faim(self.corps[i].qui) >= 2 { return; }
        let n = if self.corps[i].chemin.is_empty() && !self.corps[i].en_combat() { 5 } else { 2 };
        let n = n + if self.guide(self.corps[i].qui) { self.w.savoir(self.le_plus_habile(Savoir::Soins), Savoir::Soins) / 25 } else { 0 };
        self.corps[i].sante.guerir(n);
    }

    /// Met quelqu'un à terre avant même qu'on arrive, blessé par x.
    pub(super) fn coucher(&mut self, i: usize, x: Pid) {
        self.cesser(i);
        let c = &mut self.corps[i];
        (c.fait, c.combat.dernier, c.arme) = (Fait::Attend, Some(x), Arme::Poings);
        (c.sante.sang, c.sante.saigne, c.sante.sonne) = (800, 34, self.tic + 3 * MINUTE);
        for (v, n) in c.sante.vie.iter_mut().zip([20, -10, 30, 25, 15, 40]) { *v = n.min(*v); }
    }

    pub(super) fn trepasser(&mut self, v: Pid) {
        let Some(j) = self.indice(v) else { return };
        let temoins: Vec<Pid> = self.proches(j, 18 * self.visibilite()).into_iter().filter(|&k| !self.sonne(k) && self.w.age(self.corps[k].qui) >= 12).map(|k| self.corps[k].qui).collect();
        let c = self.corps.remove(j);
        self.depouilles.push(Depouille { qui: v, x: c.x, y: c.y, cap: c.cap, arme: c.arme });
        // Il y a presque toujours quelqu'un au bout : un homme, une bête, ou une vieille plaie.
        let Some(x) = c.combat.dernier.filter(|&x| self.w.vivant(x)) else {
            let Some((espece, meute)) = c.combat.mordu else {
                self.w.succomber(v, self.lieu);
                let t = if v == self.moi { "Tu t'éteins doucement. Les plaies étaient trop profondes.".into() } else { format!("{} meurt de ses blessures.", self.w.nom(v)) };
                return self.noter(t);
            };
            self.w.tuer_par_une_bete(v, espece, Some(meute), self.lieu);
            let mort = match espece { Espece::Loup => "Les loups", Espece::Bleme => "La bête blême", _ => "L'ours" };
            let t = if v == self.moi { format!("Tu meurs. {mort} t'{} eu{}.", if espece == Espece::Loup { "ont" } else { "a" }, self.w.e(v)) } else { format!("{} meurt de ses morsures.", self.w.nom(v)) };
            return self.noter(t);
        };
        if self.mourir_en_duel(v, x) { return; }
        if self.tomber_au_champ(v, x) { return; }
        let n = self.querelle(x, v).unwrap_or_else(|| { let evt = self.w.agresser(x, v); self.querelles.push(Querelle::new(self.camp(x), self.camp(v), evt)); self.querelles.len() - 1 });
        let (evt, meurtre) = (self.querelles[n].evt, self.querelles[n].a.contains(&x) || c.combat.acheve);
        let temoins: Vec<Pid> = temoins.into_iter().filter(|&q| q != x).collect();
        self.w.tuer_en_rixe(x, v, evt, meurtre, &temoins);
        let t = if v == self.moi { format!("Tu meurs. {} t'a tué{}.", self.w.nom(x), self.w.e(v)) } else if x == self.moi { format!("{} est mort{}. C'est toi qui as fait cela.", self.w.nom(v), self.w.e(v)) } else { format!("{} meurt de ses blessures.", self.w.nom(v)) };
        self.noter(t);
    }

    /// La nuit, on enterre les morts et l'on oublie qui a commencé, sauf si l'on se bat encore.
    pub(super) fn enterrer(&mut self) {
        self.depouilles.clear();
        let corps = &self.corps;
        self.querelles.retain(|q| corps.iter().any(|c| (c.en_combat() || c.sante.saigne > 0) && (q.a.contains(&c.qui) || q.b.contains(&c.qui))));
    }

    // ---------- Panser, fouiller ----------

    fn s_affairer(&mut self, i: usize) {
        let Some(t) = self.corps[i].combat.tache else { return };
        if self.sonne(i) { return; }
        let a = self.corps[i].qui;
        let (Tache::Panser(q) | Tache::Fouiller(q) | Tache::Soulever(q)) = t;
        let j = self.indice(q);
        let ici = match (j, t) {
            (Some(j), Tache::Panser(_)) if self.corps[j].dedans.is_none() && self.corps[j].sante.saigne > 0 => self.ou(j),
            (Some(j), Tache::Fouiller(_) | Tache::Soulever(_)) if self.sonne(j) => self.ou(j),
            (None, Tache::Fouiller(_)) => match self.depouilles.iter().find(|d| d.qui == q) { Some(d) => (d.x, d.y), None => return self.cesser(i) },
            _ => return self.cesser(i),
        };
        if self.ecart(i, ici) > 150 {
            self.corps[i].combat.geste = 0;
            if self.corps[i].chemin.is_empty() || self.tic.is_multiple_of(10) {
                self.diriger(i, (ici.0.div_euclid(CASE), ici.1.div_euclid(CASE)));
                if self.corps[i].chemin.is_empty() { self.cesser(i); }
            }
            return;
        }
        self.corps[i].chemin.clear();
        self.tourner(i, ici);
        self.corps[i].combat.geste += 1;
        let vite = if matches!(t, Tache::Panser(_)) { self.w.savoir(a, Savoir::Soins) as u64 } else { 0 };
        if self.corps[i].combat.geste < GESTE * (150 - vite) / 150 { return; }
        self.cesser(i);
        match t { Tache::Panser(_) => self.panser(i, j.unwrap()), Tache::Fouiller(_) => self.fouiller(a, q), Tache::Soulever(_) => self.soulever(i, j.unwrap()) }
    }

    fn panser(&mut self, i: usize, j: usize) {
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        let grave = self.sonne(j);
        // Un mage qui tient à quelqu'un a mieux qu'un linge.
        if grave && self.w.personnes[a].don != Don::Aucun && a != self.moi && self.w.personnes[a].raison > 40 && self.w.opinion(a, b) >= 30 { return self.soigner_par_le_don(i, j, None); }
        self.corps[j].sante.saigne = 0;
        // Un bandage bien fait, c'est déjà une moitié de guérison.
        let n = self.w.savoir(a, Savoir::Soins);
        self.corps[j].sante.guerir(n / 5);
        self.pratiquer(a, Savoir::Soins, if grave { 220 } else { 90 });
        if a == b { if a == self.moi { self.noter("Tu serres un linge sur tes plaies. Le sang s'arrête.".into()); } return; }
        if grave {
            let e = self.corps[j].combat.dernier.and_then(|x| self.querelle(x, b)).map(|q| self.querelles[q].evt);
            self.w.secourir(a, b, e);
        }
        let (na, nb) = (self.w.nom(a), self.w.nom(b));
        if a == self.moi { self.noter(format!("Tu panses {nb}.")); } else if b == self.moi { self.noter(format!("{na} panse tes plaies.")); }
    }

    fn fouiller(&mut self, a: Pid, q: Pid) {
        let or = if self.w.vivant(q) { let n = self.w.personnes[q].or(); self.w.payer(Bourse::Personne(q), Bourse::Personne(a), n) } else { 0 };
        if self.guide(a) { self.depouiller(q, or); self.prendre_ses_couleurs(q); }
        let Some(i) = self.indice(a) else { return };
        let mienne = self.corps[i].arme;
        let prise = match self.indice(q) { Some(j) => &mut self.corps[j].arme, None => match self.depouilles.iter_mut().find(|d| d.qui == q) { Some(d) => &mut d.arme, None => return } };
        let trouvee = *prise;
        let nommee = if trouvee == Arme::Epee { self.w.lame_au_cote(q).filter(|_| self.w.relique_de(a, Chose::Lame).is_none()) } else { None };
        // On garde la meilleure des deux, et l'on ne porte qu'une arme.
        let prend = trouvee != Arme::Poings && (trouvee.coup().1 > mienne.coup().1 || q == self.moi || nommee.is_some());
        if prend { *prise = Arme::Poings; if trouvee.coup().1 > mienne.coup().1 { self.corps[i].arme = trouvee; } }
        let nom = nommee.map(|r| Plume::new(&self.w).texte(&self.w.nom_de_relique(r), false));
        if let Some(r) = nommee.filter(|_| prend) { self.w.arracher_la_lame(a, q, self.lieu, r, "lame_prise"); }
        // Une cotte de mailles, cela se prend aussi.
        let mut butin = self.defaire_son_armure(a, q);
        // Ce qu'on ne porte pas se revend.
        if a == self.moi {
            if prend && trouvee.vaut() > mienne.vaut() { self.ranger(Objet::Arme(mienne)); }
            else if !prend && trouvee != Arme::Poings && self.ranger(Objet::Arme(trouvee)) {
                match self.indice(q) { Some(j) => self.corps[j].arme = Arme::Poings, None => if let Some(d) = self.depouilles.iter_mut().find(|d| d.qui == q) { d.arme = Arme::Poings; } }
                butin.push(format!("{} {}", if matches!(trouvee, Arme::Epee | Arme::Fourche) { "une" } else { "un" }, trouvee.nom()));
            }
        }
        // L'arc d'un autre se décroche aussi, avec ce qui reste de flèches.
        let jet = self.jet_de(q);
        if jet != Jet::Rien {
            let mieux = jet > self.jet_de(a);
            if mieux { let vieux = self.prendre_un_jet(a, jet); if a == self.moi { self.ranger(Objet::Jet(vieux)); } }
            if mieux || a == self.moi && self.ranger(Objet::Jet(jet)) { self.w.personnes[q].jet = Jet::Rien; butin.push(format!("{} {}", if jet == Jet::Arc { "un" } else { "une" }, jet.nom())); }
            if self.guide(a) && self.jet_de(a) != Jet::Rien { let n = self.fleches_de(a); self.carquois.insert(a, (n + 8).min(CARQUOIS)); }
        }
        if q == self.moi && !self.sac.is_empty() { self.sac.clear(); butin.push("ton sac".into()); }
        if q == self.moi { butin.extend(self.piller_la_cargaison()); }
        let pieces = match or { 0 => String::new(), 1 => "une pièce d'or".into(), n => format!("{n} pièces d'or") };
        let butin = [pieces, if let Some(n) = nom.filter(|_| prend) { n } else if prend { format!("{} {}", match trouvee { Arme::Epee | Arme::Fourche => "une", _ => "un" }, trouvee.nom()) } else { String::new() }].into_iter().chain(butin).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        if a == self.moi { self.noter(if butin.is_empty() { "Rien à prendre.".into() } else { format!("Tu prends {butin}.") });  self.devant_le_corps(q); }
        else if q == self.moi && !butin.is_empty() { let t = format!("{} te prend {butin}.", self.w.nom(a)); self.noter(t); }
    }

    // ---------- Ceux d'ici ----------

    /// Une fois par seconde : panser quelqu'un qui saigne, ou régler un vieux compte.
    fn s_emouvoir(&mut self, i: usize) {
        if !self.debout(i) || !self.tranquille(i) || matches!(self.corps[i].cible, Some(Cible::Sortie(_))) && self.corps[i].fait != Fait::Garde { return; }
        let p = self.corps[i].qui;
        if !self.w.adulte(p) { return; }
        let t = self.w.personnes[p].traits;
        if self.corps[i].sante.saigne > 1 { return self.entreprendre(i, Tache::Panser(p)); }
        if self.en_visite(p) || self.guide(p) { return; }
        let autour = self.proches(i, 22 * CASE);
        let calme = !autour.iter().any(|&k| self.corps[k].en_combat());
        if calme {
            let blesse = autour.iter().copied().find(|&k| {
                let q = self.corps[k].qui;
                self.sonne(k) && self.corps[k].sante.saigne > 0 && self.w.opinion(p, q) > -25 && (t.compassion > 52 || self.w.proche(p, q) >= 2)
                    && !self.corps.iter().any(|c| c.combat.tache == Some(Tache::Panser(q)))
            });
            if let Some(k) = blesse { let q = self.corps[k].qui; return self.entreprendre(i, Tache::Panser(q)); }
            if let Some(q) = self.a_ramener(i, &autour) { return self.entreprendre(i, Tache::Soulever(q)); }
        }
        if self.corps[i].sante.mal_en_point() || t.courage < 45 { return; }
        let rival = autour.into_iter().find(|&k| {
            let q = self.corps[k].qui;
            self.ecart(k, self.ou(i)) < 9 * CASE && self.debout(k) && self.w.adulte(q) && self.w.proche(p, q) < 2 && self.querelle(p, q).is_none() && { let o = self.w.opinion(p, q); o <= -55 && (o < -110 || !self.corps[k].sante.mal_en_point()) }
        });
        let Some(q) = rival.map(|k| self.corps[k].qui) else { return };
        // On hésite moins devant un inconnu que devant un voisin.
        if self.alea.sur10k(if q == self.moi { 500 } else { 40 }) { self.engager(i, q, false); }
    }
}
