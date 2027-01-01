//! Les catastrophes : la terre, le feu, l'eau, la glace. Aucune ne tombe du ciel sans raison ; quelqu'un l'a vue venir et l'a dit, et on lui a offert à boire.
//!
//! Repères : `Malheurs` garde ce qui couve ; `malheurs()` passe chaque mois. Une `Menace` a son signe (`Genre::Signe`), son témoin et sa date ; `eclater_()` la fait tomber. Une faille amasse, un volcan dort, une digue a un maçon. Les maladies sont dans `pestes.rs`.

use super::ames::*;
use super::des::Des;
use super::etoiles::tirer;
use super::evts::{Eid, Evt, Genre, RIEN};
use super::fiefs::{Fid, Titre};
use super::pestes::Epidemie;
use super::registre::Fin;
use super::{carte::{Sous, SERRE}, Terre, PAS};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// Ce qui va arriver. Les numéros servent aux phrases des signes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quoi { Volcan(u16), Faille(u16), Digue, Lac, Mine, Feu }
impl Quoi { pub fn code(self) -> i32 { match self { Quoi::Volcan(_) => 0, Quoi::Faille(_) => 1, Quoi::Digue => 2, Quoi::Lac => 3, Quoi::Mine => 4, Quoi::Feu => 5 } } }

pub struct Menace { pub quoi: Quoi, pub lieu: u16, pub quand: Date, pub force: i32, pub signe: Eid, /// On a écouté, pour une fois.
    pub ecoute: bool }

/// Une mine d'or : quand on l'a trouvée, qui vit dessus, ce qu'elle donne, et l'année où elle ne donnera plus rien.
#[derive(Clone, Copy, Debug)]
pub struct Filon { pub evt: Eid, pub lieu: u16, pub par_an: i32, pub fin: Date }

#[derive(Default)]
pub struct Malheurs {
    pub menaces: Vec<Menace>,
    /// Ce que chaque faille a amassé, et depuis quand chaque volcan dort.
    pub failles: Vec<f32>,
    pub volcans: Vec<Date>,
    /// Ce que le ciel nous a fait : la cause des famines de ces années-là.
    pub ciel: Option<(Eid, Date)>,
    /// Il fait si froid que la mer porte.
    pub gel: Option<Eid>,
    /// Région par région, la sécheresse en cours et ses années.
    pub secheresses: BTreeMap<u32, (Eid, i32)>,
    pub epidemies: Vec<Epidemie>,
    pub derniere_peste: Date,
    /// Les mines qui brûlent sous une ville.
    pub feux: Vec<(u16, Date, Eid)>,
    /// Là où la montagne a de l'or, et ce qu'on en a trouvé.
    pub gisements: Vec<u32>,
    pub filons: BTreeMap<u32, Filon>,
    /// Ce qui s'est passé de pire, coin par coin : on en fera des noms.
    pub memoires: BTreeMap<u32, Eid>,
    /// Une île sortie de la mer : à qui, et jusqu'à quand.
    pub ile: Option<(Eid, u16, u16, Date)>,
    pub cours: Vec<i64>,
    pub eclipse: Date,
}

impl Terre {
    pub(super) fn malheurs(&mut self, mois: i32) {
        if mois == 0 { self.couver(); }
        let d = self.date;
        let (prets, reste): (Vec<Menace>, Vec<Menace>) = std::mem::take(&mut self.malheurs.menaces).into_iter().partition(|m| m.quand <= d);
        self.malheurs.menaces = reste;
        for m in prets { self.eclater_(m); }
        self.contagion();
        if mois == 6 { self.villes_de_bois(); self.sauterelles(); self.danser(); }
        if mois == 9 { self.compter_les_secheresses(); self.betes(); self.crues(); }
        if mois == 5 { self.eclipser(); self.iles(); self.fleuves_qui_bougent(); }
        self.traite_de_l_ile();
    }

    /// Un signe, et quelqu'un pour le voir. Presque toujours, on ne l'écoute pas.
    fn annoncer(&mut self, quoi: Quoi, l: usize, dans: i32, force: i32, cause: Option<Eid>, d: &mut Des) {
        let date = self.date;
        let v = &self.lieux[l].ames;
        if v.is_empty() { return; }
        let temoin = (0..30).map(|_| v[d.n(v.len() as u32) as usize]).filter(|a| a.age(date) > 11 && a.rang < 2).max_by_key(|a| (a.trait_(Trait::Ruse), a.id)).unwrap_or(v[0]);
        let maitre = self.tete_de(l).map_or(0, |t| self.fiefs[t].seigneur);
        let ecoute = d.pct(3 + (temoin.trait_(Trait::Parole) - 50).max(0) / 4 + if maitre != 0 { (self.trait_de(maitre, Trait::Compassion) - 60).max(0) / 4 } else { 0 });
        let signe = self.arrive(Evt::new(Genre::Signe).a(l).qui(temoin.id).n(quoi.code(), ecoute as i32).car(cause));
        self.malheurs.menaces.push(Menace { quoi, lieu: l as u16, quand: date + dans, force, signe, ecoute });
    }

    /// Ce qui s'amasse sans qu'on le voie.
    fn couver(&mut self) {
        let date = self.date;
        let cle = self.cle("couver");
        if self.malheurs.volcans.is_empty() && !self.carte.relief.volcans.is_empty() { let mut d = cle.pour(1u64 << 60); self.malheurs.volcans = self.carte.relief.volcans.iter().map(|_| date - d.entre(0, 600) * 12).collect(); }
        if self.malheurs.failles.is_empty() { let mut d = cle.pour(1u64 << 61); self.malheurs.failles = self.carte.relief.failles.iter().map(|_| d.f() * 60.0).collect(); }
        for v in 0..self.malheurs.volcans.len() {
            let mut d = cle.pour(v as u64);
            let dort = (date - self.malheurs.volcans[v]) / 12;
            // Plus il a dormi, plus il se réveille fort.
            if dort < 90 || !d.sur(1 + (dort / 260) as u32, 900) { continue; }
            let force = (dort / 9 + d.entre(-12, 25)).clamp(12, 100);
            let q = &self.carte.relief.volcans[v];
            let (x, y) = (q.x as usize / PAS, q.y as usize / PAS);
            let case = (y.min(self.carte.h - 1)) * self.carte.l + x.min(self.carte.l - 1);
            let Some(l) = self.plus_proche(case, 180) else { self.malheurs.volcans[v] = date; continue };
            self.malheurs.volcans[v] = date;
            let dans = d.entre(2, 26);
            self.annoncer(Quoi::Volcan(v as u16), l, dans, force, None, &mut d);
        }
        for f in 0..self.malheurs.failles.len() {
            let mut d = cle.pour(1u64 << 32 | f as u64);
            self.malheurs.failles[f] += self.carte.relief.failles[f].vitesse.abs().max(0.05) * 0.14;
            let t = self.malheurs.failles[f];
            if t < 25.0 || d.f() > (t / 400.0) * (t / 400.0) / 40.0 { continue; }
            self.malheurs.failles[f] = t * d.f() * 0.2;
            let pts = &self.carte.relief.failles[f].points;
            let (x, y) = pts[d.n(pts.len() as u32) as usize];
            let case = (y as usize / PAS).min(self.carte.h - 1) * self.carte.l + (x as usize / PAS).min(self.carte.l - 1);
            let force = (t as i32 / 2 + d.entre(20, 50)).min(100);
            let Some(l) = self.plus_proche(case, 220) else { continue };
            let dans = d.entre(0, 7);
            self.annoncer(Quoi::Faille(f as u16), l, dans, force, None, &mut d);
        }
        self.gels();
        self.mines();
        self.crise_de_l_or();
        for (l, depuis, e) in self.malheurs.feux.clone() {
            let l = l as usize;
            let mut d = cle.pour2(7u64, self.cle_lieu(l));
            if !self.lieux[l].vivant() || date - depuis > 200 * 12 { self.malheurs.feux.retain(|f| f.0 as usize != l); continue; }
            // Une rue s'enfonce. On la refait un peu plus loin.
            if d.pct(3) { let n = d.entre(3, 40) as usize; let c = self.evts.len() as Eid; let morts = self.faucher(l, n, &mut d, |a, _| a.rang < 3, Fin::Mine, Some(c)); self.arrive(Evt::new(Genre::Effondrement).a(l).n(morts as i32, (date - depuis) / 12).car(e)); }
            self.lieux[l].ravage = self.lieux[l].ravage.max(16);
        }
    }

    pub(super) fn plus_proche(&self, case: usize, km: i32) -> Option<usize> { (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant()).map(|l| (self.carte.distance(case, self.lieux[l].case as usize), l)).filter(|x| x.0 <= km).min().map(|x| x.1) }
    /// Les lieux à moins de tant de kilomètres d'un endroit.
    pub(super) fn autour_de(&self, case: usize, km: i32) -> Vec<(i32, usize)> { (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant()).map(|l| (self.carte.distance(case, self.lieux[l].case as usize), l)).filter(|x| x.0 <= km).collect() }
    /// Une part des gens d'un lieu, sur mille.
    pub(super) fn emporter(&mut self, l: usize, part: i32, fin: Fin, e: Eid, d: &mut Des) -> i32 {
        let n = self.lieux[l].ames.len() * part.clamp(0, 1000) as usize / 1000;
        if n == 0 { return 0; }
        self.lieux[l].plaie = e;
        if part > 250 && fin != Fin::Feu { self.oublier(l, part / 10, e); }
        self.faucher(l, n, d, |a, _| a.id != 0, fin, Some(e)) as i32
    }
    /// Met à jour ce qu'un malheur a coûté, et ce qu'il pèse.
    pub(super) fn peser_le_malheur(&mut self, e: Eid, morts: i32, autre: i32) {
        let x = &mut self.evts[e as usize];
        x.n = [morts, autre];
        x.poids = (10 + (morts as u32 / 8).max(1).ilog2() * 6).min(100) as u8;
        if morts > 150 { let l = x.lieu as usize; self.se_souvenir(l, e); }
    }
    /// À chaque malheur, son coupable : une famine, la peste, une crue, et quelqu'un montre quelqu'un du doigt.
    /// L'étranger, le mage, celui qu'on n'aimait déjà pas ; et de temps en temps, c'est le bon.
    pub(super) fn pendre_un_coupable(&mut self, l: usize, cause: Eid) {
        let genre = self.evts[cause as usize].genre;
        let chance = match genre { Genre::Famine => 60, Genre::Peste => 60, Genre::Crue => 45, _ => return };
        let mut d = self.cle("coupable").pour2(self.cle_lieu(l), cause as u64);
        if !d.pct(chance) { return; }
        let date = self.date;
        let seigneur = self.fiefs.get(self.lieux[l].fief as usize).map_or(0, |f| f.seigneur);
        let mut choisi: Option<(i32, Aid)> = None;
        for a in &self.lieux[l].ames {
            if a.id == 0 || a.age(date) < 16 || a.metier == Metier::Captif { continue; }
            // Celui qu'on n'aimait déjà pas : le mage, l'artisan, l'orgueilleux, le riche.
            let mut s = -a.trait_(Trait::Compassion) / 2 + (a.trait_(Trait::Folie) - 50) / 2
                + if a.a(MAGE) { 24 } else { 0 }
                + if matches!(a.metier, Metier::Artisan | Metier::Marchand) { 12 } else { 0 }
                + if a.rang >= 2 { 10 } else { 0 } + d.entre(0, 30);
            // Parfois c'est le bon : le seigneur qui a laissé les greniers vides.
            if genre == Genre::Famine && a.id == seigneur { s += 30; }
            if choisi.is_none_or(|(b, _)| s > b) { choisi = Some((s, a.id)); }
        }
        let Some((_, id)) = choisi else { return };
        let e = self.arrive(Evt::new(Genre::Coupable).a(l).qui(id).car(cause));
        self.retirer_les_morts(l, &[id], Fin::Supplice, Some(e));
        self.mettre_en_legende(id, l, e);
    }

    fn eclater_(&mut self, m: Menace) {
        let l = m.lieu as usize;
        let cle = self.cle("malheur");
        let mut d = cle.pour2(self.cle_lieu(l), m.quoi.code() as u64);
        // Chaque lieu touché a ses propres dés : ce qui arrive à l'un ne dépend pas de ce qu'il reste de l'autre.
        let chez = |t: &Terre, k: usize| cle.pour2(t.cle_lieu(k), 1000 + m.quoi.code() as u64);
        let moins = |p: i32| if m.ecoute { p / 7 } else { p };
        match m.quoi {
            Quoi::Volcan(v) => {
                let q = &self.carte.relief.volcans[v as usize];
                let case = (q.y as usize / PAS).min(self.carte.h - 1) * self.carte.l + (q.x as usize / PAS).min(self.carte.l - 1);
                if self.interdit(Genre::Eruption, l, 0) { return; }
                let e = self.arrive(Evt::new(Genre::Eruption).a(l).n(0, m.force).car(m.signe));
                let rayon = 8 + m.force * 2 / 5;
                let mut morts = 0;
                for (km, k) in self.autour_de(case, 260) {
                    if km <= rayon { morts += self.emporter(k, moins(980 - km * 700 / rayon), Fin::Cendre, e, &mut chez(self, k)); self.lieux[k].ravage = 95; self.lieux[k].murs /= 3; }
                    // La cendre va où va le vent.
                    else if km < 60 + m.force * 2 { let r = &mut self.lieux[k]; r.ravage = r.ravage.max((90 - km / 3).max(10)); r.plaie = e; }
                }
                self.peser_le_malheur(e, morts, m.force);
                if m.force > 34 {
                    // Le soleil est rouge pendant deux ans.
                    self.cendres += m.force * 5 / 10;
                    self.malheurs.ciel = Some((e, self.date + 40));
                    let x = &mut self.evts[e as usize]; x.poids = x.poids.max(40 + m.force as u8 / 2);
                }
            }
            Quoi::Faille(f) => {
                let pts = self.carte.relief.failles[f as usize].points.clone();
                if self.interdit(Genre::Tremblement, l, 0) { return; }
                let e = self.arrive(Evt::new(Genre::Tremblement).a(l).n(0, m.force).car(m.signe));
                let (mut morts, mut touches) = (0, 0);
                let portee = 20 + m.force * 9 / 10;
                let (mut mer, mut proches) = (0, vec![]);
                for (x, y) in &pts { if self.carte.relief.a((*x as usize).min(self.carte.relief.l - 1), (*y as usize).min(self.carte.relief.h - 1)) <= 0.0 { mer += 1; } }
                for k in 0..self.lieux.len() {
                    if !self.lieux[k].vivant() { continue; }
                    let (x, y) = self.carte.ou(self.lieux[k].case as usize);
                    let km = pts.iter().map(|p| { let (a, b) = (p.0 as i32 - x * PAS as i32, p.1 as i32 - y * PAS as i32); a * a + b * b }).min().unwrap_or(i32::MAX);
                    if km <= portee * portee { proches.push(((km as f32).sqrt() as i32, k)); }
                }
                for (km, k) in proches {
                    // Une cabane tombe et l'on en sort ; une ville de pierre tombe sur ses gens.
                    let ville = (self.lieux[k].ames.len() / 220).min(130) as i32 + self.lieux[k].murs;
                    let part = (m.force - 20) * (portee - km) / portee * (30 + ville) / 60;
                    if part < 4 { continue; }
                    morts += self.emporter(k, moins(part), Fin::Terre, e, &mut chez(self, k));
                    touches += 1;
                    self.lieux[k].murs = self.lieux[k].murs * (100 - m.force / 2) / 100;
                    self.lieux[k].ravage = self.lieux[k].ravage.max(m.force / 2);
                }
                self.peser_le_malheur(e, morts, m.force);
                let _ = touches;
                // La nuit d'après, les braises.
                if self.lieux[l].ames.len() > 2500 && d.pct(m.force / 2) { self.bruler(l, e, d.entre(10, 40), &mut d); }
                if mer * 3 >= pts.len() && m.force > 55 && d.pct(m.force / 3) { let (x, y) = pts[pts.len() / 2]; self.vague((y as usize / PAS).min(self.carte.h - 1) * self.carte.l + (x as usize / PAS).min(self.carte.l - 1), m.force, e); }
            }
            Quoi::Digue => {
                let digue = self.lieux[l].digue;
                let macon = if digue == RIEN { 0 } else { self.evts[digue as usize].qui[0] };
                if self.interdit(Genre::DigueRompue, l, macon) { return; }
                let e = self.arrive(Evt::new(Genre::DigueRompue).a(l).qui(macon).n(0, 0).car(m.signe).car(Some(digue).filter(|&x| x != RIEN)));
                let part = d.entre(90, 480);
                let mut morts = self.emporter(l, moins(part), Fin::Eau, e, &mut d);
                for j in self.lieux[l].voisins.iter().map(|v| v.0 as usize).take(4).collect::<Vec<_>>() { if self.carte.cases[self.lieux[j].case as usize].z < 12 { morts += self.emporter(j, moins(part / 3), Fin::Eau, e, &mut chez(self, j)); self.lieux[j].ravage = 80; } }
                self.lieux[l].ravage = 90; self.lieux[l].digue = RIEN;
                self.peser_le_malheur(e, morts, self.lieux[l].ames.len() as i32);
            }
            Quoi::Lac => {
                // Une nuit sans vent, le lac a respiré.
                let e = self.arrive(Evt::new(Genre::LacSouffle).a(l).n(0, 0).car(m.signe));
                let reste = self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Berger).map(|a| a.id).next().or(self.lieux[l].ames.first().map(|a| a.id)).unwrap_or(0);
                let n = self.lieux[l].ames.len();
                let mut morts = self.faucher(l, if m.ecoute { n / 8 } else { n }, &mut d, |a, _| a.id != reste, Fin::Souffle, Some(e)) as i32;
                for j in self.lieux[l].voisins.iter().filter(|v| v.1 < 9).map(|v| v.0 as usize).collect::<Vec<_>>() { morts += self.emporter(j, moins(620), Fin::Souffle, e, &mut chez(self, j)); }
                self.evts[e as usize].qui[0] = reste;
                self.peser_le_malheur(e, morts, 0);
                self.evts[e as usize].poids = self.evts[e as usize].poids.max(48);
            }
            Quoi::Mine => {
                if self.malheurs.feux.iter().any(|f| f.0 == m.lieu) { return; }
                let date = self.date;
                let q = self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Mineur || a.metier == Metier::Forgeron).min_by_key(|a| (a.trait_(Trait::Ruse), a.id)).map_or(0, |a| a.id);
                let n = d.entre(8, 60) as usize;
                let c = self.evts.len() as Eid;
                let morts = self.faucher(l, n, &mut d, |a, t| !a.femme() && a.age(t) > 13 && a.rang < 2, Fin::Mine, Some(c));
                let e = self.arrive(Evt::new(Genre::MineBrule).a(l).qui(q).n(morts as i32, 0).car(m.signe));
                self.malheurs.feux.push((m.lieu, date, e));
            }
            Quoi::Feu => { let part = d.entre(14, 72); self.bruler(l, m.signe, if m.ecoute { part / 4 } else { part }, &mut d); }
        }
    }

    /// La mer s'en va d'abord. On envoie les enfants ramasser les poissons.
    fn vague(&mut self, case: usize, force: i32, cause: Eid) {
        let cle = self.cle("vague");
        let Some(l) = self.autour_de(case, 340).into_iter().filter(|&(_, l)| self.lieux[l].port && self.carte.cases[self.lieux[l].case as usize].z < 40).map(|x| x.1).max_by_key(|&l| (self.lieux[l].ames.len(), Reverse(l))) else { return };
        if self.interdit(Genre::Vague, l, 0) { return; }
        let e = self.arrive(Evt::new(Genre::Vague).a(l).n(0, 0).car(cause));
        let (mut morts, mut ports) = (0, 0);
        for (km, k) in self.autour_de(case, 340) {
            let c = &self.carte.cases[self.lieux[k].case as usize];
            if !self.lieux[k].port || !(c.cote || self.alentour(self.lieux[k].case as usize, 1).any(|i| self.carte.cases[i].cote)) { continue; }
            let part = (force * 6 * (360 - km) / 360 / (1 + (c.z.max(0) as i32) / 14)).min(760);
            if part < 20 { continue; }
            morts += self.emporter(k, part, Fin::Eau, e, &mut cle.pour(self.cle_lieu(k)));
            self.lieux[k].ravage = self.lieux[k].ravage.max(70);
            self.lieux[k].biens /= 2;
            ports += 1;
        }
        self.peser_le_malheur(e, morts, ports);
    }

    /// Une ville de bois, un été sec, et un four.
    fn villes_de_bois(&mut self) {
        let cle = self.cle("feu");
        for l in 0..self.lieux.len() {
            let n = self.lieux[l].ames.len();
            if n < 2400 || !self.lieux[l].vivant() { continue; }
            let mut d = cle.pour(self.cle_lieu(l));
            let sec = if self.lieux[l].assiette < 92 { 2 } else { 1 };
            if d.sur((n as u32 / 900).min(30) * sec, if self.lieux[l].pierre { 6_000 } else { 1_100 }) { self.annoncer(Quoi::Feu, l, d.entre(0, 2), 0, None, &mut d); }
        }
    }
    fn bruler(&mut self, l: usize, cause: Eid, part: i32, d: &mut Des) {
        let date = self.date;
        // Il fallait quelqu'un. On a pris celui dont le four était chaud.
        let v: Vec<Ame> = self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Artisan && a.age(date) > 18 && a.rang < 2).step_by(7).copied().collect();
        let boulanger = if v.is_empty() { None } else { Some(*d.choix(&v)) };
        if self.interdit(Genre::Incendie, l, boulanger.map_or(0, |b| b.id)) { return; }
        let e = self.arrive(Evt::new(Genre::Incendie).a(l).qui(boulanger.map_or(0, |b| b.id)).n(0, part).car(cause));
        let morts = self.emporter(l, part * d.entre(3, 13) / 10, Fin::Feu, e, d);
        self.peser_le_malheur(e, morts, part);
        let x = &mut self.evts[e as usize]; x.poids = x.poids.max((12 + part / 2) as u8);
        let li = &mut self.lieux[l];
        li.murs = li.murs * (130 - part) / 130;
        li.biens = li.biens * (100 - part) / 100;
        li.grain = li.grain * (100 - part) as i64 / 100;
        // On rebâtit en pierre, quand il reste de quoi payer. Puis on oublie pourquoi.
        if part > 40 { li.pierre = true; }
        self.oublier(l, part, e);
        self.fuir_le_pays(l, part / 5, d);
        if let Some(b) = boulanger { if d.pct(55) && self.registre.vit(b.id) && self.lieux[l].trouver(b.id).is_some() { let x = self.arrive(Evt::new(Genre::Coupable).a(l).qui(b.id).n(0, 0).car(e)); self.retirer_les_morts(l, &[b.id], Fin::Supplice, Some(x)); self.mettre_en_legende(b.id, l, x); } }
    }

    // ---------- Le froid, la soif, l'eau ----------

    fn gels(&mut self) {
        let s = super::saisons::Saison::new(self.graine, self.an(), self.cendres);
        self.malheurs.gel = None;
        if s.partout > -1.75 || self.lieux.len() < 20 { return; }
        let Some(l) = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && self.lieux[l].port).max_by_key(|&l| (self.lieux[l].ames.len(), Reverse(l))) else { return };
        let ciel = self.malheurs.ciel.filter(|c| c.1 > self.date).map(|c| c.0);
        let e = self.arrive(Evt::new(Genre::GrandHiver).a(l).n((-s.partout * 10.0) as i32, 0).car(ciel));
        self.malheurs.gel = Some(e);
        if ciel.is_none() { self.malheurs.ciel = Some((e, self.date + 20)); }
    }

    /// Un coin de deux cents kilomètres : il pleut dessus, ou il n'y pleut pas.
    fn region(&self, l: usize) -> u32 { let (x, y) = self.carte.ou(self.lieux[l].case as usize); (y / 50 * 1000 + x / 50) as u32 }
    fn compter_les_secheresses(&mut self) {
        let mut n: BTreeMap<u32, (i32, i32, usize)> = BTreeMap::new();
        for (l, x) in self.lieux.iter().enumerate() {
            if !x.vivant() { continue; }
            let y = n.entry(self.region(l)).or_insert((0, 0, l));
            y.0 += x.soif as i32; y.1 += 1;
            if x.ames.len() > self.lieux[y.2].ames.len() { y.2 = l; }
        }
        let avant = std::mem::take(&mut self.malheurs.secheresses);
        for (r, (soif, lieux, l)) in n {
            if lieux < 20 { continue; }
            let deja = avant.get(&r).copied();
            if soif < lieux * if deja.is_some() { 2 } else { 4 } { continue; }
            let (e, ans) = match deja { Some((e, a)) => (e, a + 1), None => { let mut e = Evt::new(Genre::Secheresse).a(l).n(0, lieux); if let Some(t) = self.tete_de(l) { e = e.trone(t); } (self.arrive(e), 4) } };
            let x = &mut self.evts[e as usize]; x.n = [ans, lieux]; x.poids = (18 + ans * 3).min(74) as u8;
            self.malheurs.secheresses.insert(r, (e, ans));
            // Le lac a tellement baissé qu'on voit un clocher.
            if ans != 7 { continue; }
            let noyee = |v: &usize| self.lieux[*v].mort.is_some_and(|m| self.date - m > 60 * 12) && self.region(*v) == r && self.lieux[*v].plaie != RIEN && matches!(self.evts[self.lieux[*v].plaie as usize].genre, Genre::DigueRompue | Genre::Vague | Genre::Crue);
            if let Some(v) = (0..self.lieux.len()).find(noyee) {
                let p = std::mem::replace(&mut self.lieux[v].plaie, RIEN);
                self.arrive(Evt::new(Genre::VilleNoyee).a(v).n((self.date - self.lieux[v].mort.unwrap()) / 12, 0).car(e).car(p));
            }
        }
    }
    /// La sécheresse qui dure ici, s'il y en a une.
    pub(super) fn secheresse(&self, l: usize) -> Option<Eid> { self.malheurs.secheresses.get(&self.region(l)).map(|x| x.0) }

    /// Une digue, un maçon. Et les années où l'eau monte.
    fn crues(&mut self) {
        let cle = self.cle("crue");
        for l in 0..self.lieux.len() {
            let li = &self.lieux[l];
            if !li.vivant() || !li.port { continue; }
            let c = &self.carte.cases[li.case as usize];
            let n = li.ames.len();
            let bas = c.cote && c.z < 25 || c.navigable() && c.pente < 12;
            if !bas { continue; }
            let mut d = cle.pour(self.cle_lieu(l));
            if li.digue == RIEN {
                if n > 1100 && d.pct(4) {
                    let date = self.date;
                    let Some(q) = li.ames.iter().filter(|a| a.metier == Metier::Macon && a.age(date) > 25).max_by_key(|a| (a.trait_(Trait::Parole) / 9 + a.trait_(Trait::Ambition), a.id)).copied() else { continue };
                    let e = self.arrive(Evt::new(Genre::Digue).a(l).qui(q.id).n(q.trait_(Trait::Parole) + q.trait_(Trait::Ruse) / 3 - 20, n as i32).car(self.lieux[l].evt));
                    self.lieux[l].digue = e;
                } else if n > 160 && d.sur(1, 500) {
                    let e = self.arrive(Evt::new(Genre::Crue).a(l).n(0, n as i32));
                    let part = d.entre(20, 190);
                    let morts = self.emporter(l, part, Fin::Eau, e, &mut d);
                    self.lieux[l].ravage = 70;
                    self.peser_le_malheur(e, morts, n as i32);
                    self.pendre_un_coupable(l, e);
                }
                continue;
            }
            // Un maçon honnête tient cinq cents ans.
            let solide = self.evts[li.digue as usize].n[0].max(4) as u32;
            let age = ((self.date - self.evts[li.digue as usize].date) / 12) as u32;
            if age > 18 && d.n(100_000) < (60 + age) * 60 / solide { self.annoncer(Quoi::Digue, l, d.entre(1, 14), 0, None, &mut d); }
        }
    }

    /// Un fleuve change de lit. La ville au bord n'est plus au bord de rien.
    fn fleuves_qui_bougent(&mut self) {
        let mut d = self.cle("lit").des();
        let k = self.taille.rares();
        if !d.sur(k, 420) || self.carte.eaux.fleuves.is_empty() { return; }
        let (l, h) = (self.carte.l, self.carte.h);
        let v: Vec<usize> = (0..self.lieux.len()).filter(|&i| self.lieux[i].vivant() && self.lieux[i].ames.len() > 700 && { let c = &self.carte.cases[self.lieux[i].case as usize]; c.navigable() && !c.cote && !c.lac && c.z < 160 }).collect();
        if v.is_empty() { return; }
        let cle = self.cle("quel lit");
        let ville = *v.iter().max_by_key(|&&i| (self.lieux[i].ames.len() as u32 / 400 + cle.pour(self.cle_lieu(i)).n(8), i)).unwrap();
        let ici = self.lieux[ville].case as usize;
        let debit = self.carte.cases[ici].fleuve;
        // En amont, l'eau trouve un autre chemin vers la mer.
        let amont = self.alentour(ici, 6).filter(|&i| self.carte.cases[i].fleuve >= debit / 2 && self.carte.cases[i].z >= self.carte.cases[ici].z && self.carte.distance(i, ici) > 9).max_by_key(|&i| (self.carte.cases[i].z, i));
        let Some(amont) = amont else { return };
        let vieux: Vec<usize> = self.alentour(ici, 7).filter(|&i| self.carte.cases[i].fleuve >= debit / 2 && self.carte.cases[i].z <= self.carte.cases[amont].z && i != amont && !self.carte.cases[i].lac).collect();
        let mut vus = BTreeMap::from([(amont, (0u32, amont))]);
        let mut file = BinaryHeap::from([Reverse((0u32, amont))]);
        let mut bout = None;
        while let Some(Reverse((c, i))) = file.pop() {
            if vus[&i].0 < c || vus.len() > 3000 { continue; }
            if self.carte.cases[i].mer() || i != amont && self.carte.cases[i].navigable() && !vieux.contains(&i) { bout = Some(i); break; }
            let (x, y) = self.carte.ou(i);
            for (a, b) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                let (u, w) = (x + a, y + b);
                if u < 0 || w < 0 || u as usize >= l || w as usize >= h { continue; }
                let j = w as usize * l + u as usize;
                if vieux.contains(&j) { continue; }
                let monte = (self.carte.cases[j].z as i32 - self.carte.cases[i].z as i32).max(0) as u32;
                let e = c + 10 + monte * 12 + d.n(9);
                if vus.get(&j).is_none_or(|v| e < v.0) { vus.insert(j, (e, i)); file.push(Reverse((e, j))); }
            }
        }
        let Some(mut i) = bout else { return };
        for &j in &vieux { self.carte.cases[j].fleuve = 6; }
        while i != amont { if !self.carte.cases[i].mer() { let c = &mut self.carte.cases[i]; c.fleuve = c.fleuve.max(debit); c.nourrit = (c.nourrit + (40.0 * SERRE) as u16).min((420.0 * SERRE) as u16); } i = vus[&i].1; }
        let (mut perdu, mut gagne) = (0, 0);
        for k in 0..self.lieux.len() { if !self.lieux[k].vivant() || self.carte.distance(self.lieux[k].case as usize, ici) > 90 { continue; } let port = self.alentour(self.lieux[k].case as usize, 1).any(|i| self.carte.cases[i].cote || self.carte.cases[i].navigable()); if port != self.lieux[k].port { if port { gagne += 1; } else { perdu += 1; } self.lieux[k].port = port; } }
        let e = self.arrive(Evt::new(Genre::Fleuve).a(ville).n(perdu, gagne).pese(34 + (self.lieux[ville].ames.len() as i32 / 900).min(30)));
        self.lieux[ville].plaie = e;
        self.tracer_les_routes();
        self.voies.vieux = true;
    }

    // ---------- Le ciel, la mer, l'or ----------

    /// La nuit en plein jour. Quelqu'un avait dit quelque chose, la veille, sans y penser.
    fn eclipser(&mut self) {
        let mut d = self.cle("éclipse").des();
        if self.malheurs.eclipse == 0 { self.malheurs.eclipse = self.date + d.entre(1, 40) * 12; }
        if self.date < self.malheurs.eclipse || self.gens < 20_000 { return; }
        // Le ciel a ses comptes : dix-huit ans, plus ou moins une poignée.
        self.malheurs.eclipse = self.date + d.entre(3, 7) * 18 * 12;
        let v: Vec<usize> = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && self.lieux[l].ames.len() > 1500).collect();
        let Some(l) = self.au_sort(&v, &mut d) else { return };
        let e = self.arrive(Evt::new(Genre::Eclipse).a(l).n(0, 0));
        let date = self.date;
        let Some(q) = (0..40).map(|_| self.lieux[l].ames[d.n(self.lieux[l].ames.len() as u32) as usize]).filter(|a| a.age(date) > 15 && a.rang < 2).max_by_key(|a| (a.trait_(Trait::Folie) + a.trait_(Trait::Foi) / 2, a.id)) else { return };
        if !d.pct(62) { return; }
        let x = self.arrive(Evt::new(Genre::Prophete).a(l).qui(q.id).n(q.metier as i32, 0).car(e));
        self.connaitre(l, q.id, x);
        self.croire(l, q.id, x);
    }
    /// Quelqu'un entre dans l'histoire, là où il vit.
    pub(super) fn connaitre(&mut self, l: usize, p: Aid, e: Eid) { if let Some(k) = self.lieux[l].trouver(p) { self.lieux[l].ames[k].etat |= CONNU; let a = self.lieux[l].ames[k]; self.retenir(&a, e); } }

    /// Une île sort de l'eau. Deux rois la veulent.
    fn iles(&mut self) {
        let mut d = self.cle("île").des();
        if self.malheurs.ile.is_some() || !d.sur(match self.taille { super::Taille::Royaume => 1, _ => 3 }, 700) { return; }
        let rois: Vec<Fid> = self.souverains().filter(|&f| self.fiefs[f].titre >= Titre::Duc && self.fiefs[f].lieux.iter().any(|&l| self.lieux[l as usize].port)).collect();
        if rois.len() < 2 { return; }
        let Some(a) = tirer(&rois, &mut d, |f| self.cle_fief(f)) else { return };
        let ici = self.lieux[self.fiefs[a].siege as usize].case as usize;
        let Some(&b) = rois.iter().filter(|&&b| b != a).min_by_key(|&&b| (self.carte.distance(ici, self.lieux[self.fiefs[b].siege as usize].case as usize), b)) else { return };
        let l = self.arbre(a).into_iter().flat_map(|f| self.fiefs[f].lieux.clone()).find(|&l| self.lieux[l as usize].port && self.carte.cases[self.lieux[l as usize].case as usize].cote);
        let Some(l) = l else { return };
        let e = self.arrive(Evt::new(Genre::Ile).a(l as usize).trone(a).trone(b).n(d.entre(2, 9) * 100, 0));
        self.attiser(a, b, 60, e);
        self.malheurs.ile = Some((e, a as u16, b as u16, self.date + d.entre(4, 40)));
    }
    fn traite_de_l_ile(&mut self) {
        let Some((e, a, b, quand)) = self.malheurs.ile else { return };
        if self.date < quand { return; }
        self.malheurs.ile = None;
        let l = self.evts[e as usize].lieu as usize;
        self.arrive(Evt::new(Genre::IleCoule).a(l).trone(a as Fid).trone(b as Fid).n(self.en_guerre(a as Fid, b as Fid) as i32, quand - self.evts[e as usize].date).car(e));
    }

    /// Ce qu'il y a sous la terre, et ce que cela fait à ceux d'au-dessus.
    fn mines(&mut self) {
        let (date, cle) = (self.date, self.cle("mines"));
        for k in 0..self.lieux.len() {
            if self.lieux[k].ames.len() < 1300 || !self.lieux[k].cases.iter().any(|&i| self.carte.cases[i as usize].mine == Sous::Houille) { continue; }
            let mut d = cle.pour(self.cle_lieu(k));
            if d.sur(1, 700) { let dans = d.entre(1, 20); self.annoncer(Quoi::Mine, k, dans, 0, None, &mut d); }
        }
        // L'argent de tous les jours : de petites mines dans les collines, que personne ne raconte.
        for k in 0..self.lieux.len() {
            let veines = self.lieux[k].cases.iter().filter(|&&i| self.carte.cases[i as usize].mine == Sous::Cuivre).count() as i64;
            if veines > 0 { let n = self.lieux[k].ames.len().min(700) as i64 * veines.min(3) * 4 / 3; self.frapper(k, n); }
        }
        if self.malheurs.gisements.is_empty() { self.malheurs.gisements = (0..self.carte.cases.len()).filter(|&i| self.carte.cases[i].mine == Sous::Or).map(|i| i as u32).collect(); }
        for i in self.malheurs.gisements.clone() { self.chercher_l_or(i as usize, &mut cle.pour2(i as u64, 1u64)); }
        for (i, f) in self.malheurs.filons.clone() {
            let k = f.lieu as usize;
            if !self.lieux[k].vivant() { continue; }
            if f.fin > date { let bras = self.lieux[k].ames.len().min(900) as i64; self.frapper(k, f.par_an as i64 * (60 + cle.pour2(i as u64, 2u64).n(80) as i64) / 100 * bras / 400); }
            // Il n'y a plus rien. Ceux qui vivent autour ne le savent pas encore.
            else if f.fin > date - 12 { let e = self.arrive(Evt::new(Genre::FilonEpuise).a(k).n((date - self.evts[f.evt as usize].date) / 12, self.lieux[k].ames.len() as i32).car(f.evt)); self.lieux[k].plaie = e; }
        }
        // Un lac au pied d'un volcan, et des gens au bord.
        let (nv, mut d) = (self.carte.relief.volcans.len(), cle.des());
        if nv > 0 && d.sur(1, 260) {
            let v = &self.carte.relief.volcans[d.n(nv as u32) as usize];
            let case = (v.y as usize / PAS).min(self.carte.h - 1) * self.carte.l + (v.x as usize / PAS).min(self.carte.l - 1);
            let l = self.autour_de(case, 90).into_iter().filter(|&(_, l)| self.lieux[l].ames.len() > 60 && self.alentour(self.lieux[l].case as usize, 2).any(|i| self.carte.cases[i].lac || self.carte.eaux.lac[self.au_point(i)] > 0)).min();
            if let Some((_, l)) = l { let dans = d.entre(0, 9); self.annoncer(Quoi::Lac, l, dans, 0, None, &mut d); }
        }
    }
    /// Quelqu'un ramasse un caillou jaune, et le montre à trop de monde. Au printemps, ils sont deux cents à creuser.
    fn chercher_l_or(&mut self, i: usize, d: &mut Des) {
        if !d.sur(1, 130) || self.malheurs.filons.keys().any(|&j| self.carte.distance(i, j as usize) < 45) { return; }
        let Some(k) = self.alentour(i, 7).find_map(|j| (self.tenu[j] > 0).then(|| self.tenu[j] as usize - 1)).filter(|&k| self.lieux[k].vivant()) else { return };
        let date = self.date;
        let v = &self.lieux[k].ames;
        let q = (0..20).map(|_| v[d.n(v.len() as u32) as usize]).find(|a| (8..60).contains(&a.age(date)) && a.rang < 2).unwrap_or(v[0]).id;
        let par_an = d.entre(4000, 16000) * if d.pct(16) { 12 } else { 1 };
        let mut gens = vec![];
        for (km, l) in self.autour_de(i, 150) {
            let (mut des, part) = (self.cle("ruée").pour(self.cle_lieu(l)), 60 - km / 4);
            let v: Vec<Ame> = self.lieux[l].ames.iter().filter(|a| a.conjoint == 0 && a.rang < 2 && !a.a(ATTEND) && (16..38).contains(&a.age(date)) && des.pct(if a.femme() { part / 3 } else { part })).take(9).copied().collect();
            if gens.len() > 260 { break; }
            self.lieux[l].ames.retain(|a| !v.iter().any(|b| b.id == a.id));
            gens.extend(v.into_iter().map(|a| Ame { metier: Metier::Mineur, ..a }));
        }
        let ici = (self.tenu[i] > 0).then(|| self.tenu[i] as usize - 1);
        let e = self.arrive(Evt::new(Genre::Filon).a(ici.unwrap_or(if gens.len() > 30 { self.lieux.len() } else { k })).vers(k).qui(q).n(par_an, gens.len() as i32).car(self.lieux[k].evt).pese(14 + par_an / 1400));
        let lieu = match ici {
            None if gens.len() > 30 && self.lieux.len() < super::evts::NULLE_PART as usize - 1 => { let (peuple, accent) = (self.lieux[k].peuple, self.lieux[k].accent); self.fonder(gens, i, k, peuple, accent, super::lieux::Pourquoi::Souvenir(e), e) }
            l => { let l = l.unwrap_or(k); for a in gens { self.lieux[l].accueillir(a); } self.lieux[l].ranger(); l }
        };
        self.malheurs.filons.insert(i as u32, Filon { evt: e, lieu: lieu as u16, par_an, fin: date + d.entre(40, 170) * 12 });
    }

    /// Ce coin de terre se souvient de quelque chose.
    fn coin(&self, case: usize) -> u32 { let (x, y) = self.carte.ou(case); (y / 4 * 10_000 + x / 4) as u32 }
    pub(super) fn se_souvenir(&mut self, l: usize, e: Eid) {
        let c = self.coin(self.lieux[l].case as usize);
        let poids = self.evts[e as usize].poids;
        let x = self.malheurs.memoires.entry(c).or_insert(e);
        if self.evts[*x as usize].poids < poids { *x = e; }
    }
    pub(super) fn souvenir_ici(&self, case: usize) -> Option<Eid> { self.malheurs.memoires.get(&self.coin(case)).copied().filter(|&e| self.date - self.evts[e as usize].date > 60) }

    /// Le milieu d'une case, sur la carte au kilomètre.
    pub fn au_point(&self, case: usize) -> usize { let (x, y) = self.carte.ou(case); (y as usize * PAS + PAS / 2).min(self.carte.relief.h - 1) * self.carte.relief.l + (x as usize * PAS + PAS / 2).min(self.carte.relief.l - 1) }

    fn crise_de_l_or(&mut self) {
        let c = self.cours;
        self.malheurs.cours.push(c);
        if self.malheurs.cours.len() < 14 { return; }
        let avant = self.malheurs.cours.remove(0);
        if avant < 40 || c < avant * 19 / 10 { return; }
        // Un trésor ouvert d'un coup fait pareil qu'une montagne qui en donne.
        let dragon = self.folie.dragon.as_ref().and_then(|g| g.mort).filter(|&e| self.date - self.evts[e as usize].date < 20 * 12);
        let Some(evt) = dragon.or(self.malheurs.filons.values().filter(|f| f.fin > self.date).max_by_key(|f| (f.par_an, f.evt)).map(|f| f.evt)) else { return };
        let l = self.souverains().max_by_key(|&f| (self.fiefs[f].gens, f)).map_or(0, |f| self.fiefs[f].siege as usize);
        self.arrive(Evt::new(Genre::CriseOr).a(l).n((c * 10 / avant.max(1)) as i32, 0).car(evt));
        // Un soldat payé trois pièces achète un pain. Les serments aussi ont un prix.
        for x in &mut self.fiefs { if x.vit() { x.loyal = (x.loyal - 14).max(0); x.prestige -= 6; } }
        self.malheurs.cours.clear();
    }
}
