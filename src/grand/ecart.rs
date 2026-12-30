//! L'écart entre deux mondes nés de la même graine, dont l'un a perdu un jour : qui existe dans les deux, qui n'est né que dans l'un, et quand chaque village a cessé d'être le même.
//!
//! Repères : `Ecart::faire()` relit les deux registres en entier, quelques années à la fois. Deux personnes sont la même quand elles ont la même étoile, le même mois de naissance et le même nom (`retrouver()`). « Ici » est le monde d'où l'on part, « là » celui où ce jour n'a pas eu lieu. `premiers` dit, lieu par lieu, la première chose qui diffère ; `descendre()` compte tous ceux qui viennent de quelqu'un.

use super::ames::{an, Aid, Date, DEBARQUEMENT, HORS_DU_TEMPS};
use super::des::ensemble;
use super::evts::{Eid, NULLE_PART, RIEN};
use super::loupe::Loupe;
use super::registre::{Vie, SEAU};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// Ce qui diffère, vu d'ici. Quand deux choses arrivent le même mois, la première de la liste se raconte mieux.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Quoi {
    /// Quelqu'un meurt ici, et pas là-bas.
    Vit,
    /// Quelqu'un meurt là-bas, et pas ici.
    Meurt,
    /// Un enfant naît là-bas, qui n'existe pas ici.
    Nait,
    /// Un enfant naît ici, qui n'existe pas là-bas.
    Manque,
}
/// La première chose qui diffère quelque part : quand, quoi, et qui, avec son numéro dans chaque monde. Zéro : il n'y existe pas.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Premier { pub date: Date, pub quoi: Quoi, pub ici: Aid, pub la: Aid }

/// Quelqu'un qui existe dans les deux mondes et n'y finit pas pareil. `mois` : ce qu'il vit de plus là-bas ; `petits` : les enfants qu'il y a de plus.
#[derive(Clone, Copy, Debug)]
pub struct Double { pub ici: Aid, pub la: Aid, pub mois: i32, pub petits: i32, /// C'est ce jour-là qui l'a tué, et non ce qui a suivi.
    pub direct: bool }
impl Double { fn poids(&self) -> i32 { self.mois.abs() + 90 * self.petits.abs() } }

/// Ceux qui viennent de quelqu'un, jusqu'à aujourd'hui : combien sont nés, combien vivent, et ceux qui tiennent une terre.
#[derive(Clone, Debug, Default)]
pub struct Descendance { pub nes: u64, pub vivants: u64, pub maitres: Vec<Aid> }

pub struct Ecart {
    pub e: Eid,
    pub date: Date,
    /// Pour chaque lieu d'ici, le même endroit là-bas, et l'inverse. `NULLE_PART` : personne ne s'y est arrêté.
    pub lieux: Vec<u16>,
    pub retour: Vec<u16>,
    /// Pour chaque événement d'ici, le même là-bas, et l'inverse. `RIEN` : il n'y arrive pas.
    pub evts: Vec<Eid>,
    pub evts_retour: Vec<Eid>,
    /// Pour chaque lieu d'ici, la première chose qui y diffère.
    pub premiers: Vec<Option<Premier>>,
    /// Les naissances de chaque année : ici, là-bas, et dans les deux mondes.
    pub nes: Vec<[u32; 3]>,
    /// Combien vivent plus longtemps là-bas, et combien moins longtemps.
    pub plus: u64,
    pub moins: u64,
    /// De quoi l'on est mort depuis ce jour-là : ici, là-bas.
    pub fins: [[u32; 32]; 2],
    /// Combien de ceux qui vivent aujourd'hui existent aussi là-bas.
    pub encore: u64,
    /// Ceux que ce jour ou ses suites ont tués ici, et qui vivent là-bas ; ceux que l'autre monde tue plus tôt.
    pub sauves: Vec<Double>,
    pub perdus: Vec<Double>,
    /// Ceux que ce jour a tués jeunes, et que l'autre monde tue presque aussitôt.
    pub sursis: Vec<Double>,
    /// Les derniers nés dans les deux mondes.
    pub derniers: Vec<Double>,
    /// Ce qui vient des premiers de `sauves`, là-bas.
    pub lignees: Vec<Descendance>,
}

/// Combien on garde de monde dans chaque liste.
const LISTE: usize = 160;

#[derive(Default)]
struct Part { premiers: BTreeMap<u16, Premier>, nes: BTreeMap<usize, [u32; 3]>, fins: [[u32; 32]; 2], plus: u64, moins: u64, encore: u64, sauves: Vec<Double>, perdus: Vec<Double>, sursis: Vec<Double>, derniers: Vec<Double> }

fn garder(v: &mut Vec<Double>) { v.sort_by_key(|d| (!d.direct, Reverse(d.poids()), d.ici)); v.truncate(LISTE); }
fn meme(a: &Vie, b: &Vie) -> bool { a.etoile == b.etoile && a.ne == b.ne && a.famille == b.famille && a.femme() == b.femme() }

/// Les gens inscrits de `a` à `b`, rangés par étoile.
fn inscrits(w: &Loupe, a: Aid, b: Aid) -> Vec<(u32, u16, Aid, Vie)> {
    let mut v = Vec::with_capacity((b - a) as usize);
    for k in a as usize / SEAU..(b as usize).div_ceil(SEAU) {
        let Some(s) = w.registre.seau(k) else { continue };
        for p in (a as usize).max(k * SEAU + 1)..(b as usize).min(k * SEAU + s.len()) { let x = s[p - k * SEAU]; v.push((x.etoile.0, x.ne, p as Aid, x)); }
    }
    v.sort_unstable_by_key(|x| (x.0, x.1, x.2));
    v
}

impl Loupe {
    /// Le premier numéro donné l'année `y`, comptée depuis zéro. Avant le débarquement, le premier de tous.
    fn premier_de(&self, y: usize) -> Aid { if y == 0 { 1 } else { self.annees.get(y).copied().unwrap_or(self.registre.suivant()) } }
    /// Quelqu'un d'un autre monde existe-t-il dans celui-ci ? On ne rouvre que l'année de sa naissance.
    pub fn retrouver(&self, v: &Vie) -> Option<Aid> {
        let y = (v.ne as Date - DEBARQUEMENT).div_euclid(12);
        let (a, b) = if y < 0 { (1, self.premier_de(1)) } else { (self.premier_de(y as usize), self.premier_de(y as usize + 2)) };
        for k in a as usize / SEAU..(b as usize).div_ceil(SEAU) {
            let s = self.registre.seau(k)?;
            for p in (a as usize).max(k * SEAU + 1)..(b as usize).min(k * SEAU + s.len()) { if meme(&s[p - k * SEAU], v) { return Some(p as Aid); } }
        }
        None
    }

    /// Tous ceux qui viennent de ces gens-là, chacun son compte. Un enfant a toujours un plus grand numéro que ses parents : on lit le registre une fois, dans l'ordre. Huit personnes au plus.
    pub fn descendre(&self, de: &[Aid]) -> Vec<Descendance> {
        assert!(de.len() <= 8);
        let mut r = vec![Descendance::default(); de.len()];
        let Some(&premier) = de.iter().min() else { return r };
        let mut sang = vec![0u8; self.registre.suivant() as usize];
        let mut k = premier as usize / SEAU;
        while k < self.registre.seaux() {
            let mut lot: Vec<usize> = (k..(k + 24).min(self.registre.seaux())).collect();
            for (j, s) in ensemble(1 << 30, &mut lot, |_, &mut j| self.registre.seau(j)).into_iter().enumerate() {
                let Some(s) = s else { continue };
                for (i, v) in s.iter().enumerate() {
                    let p = (k + j) * SEAU + i;
                    let q = if p == 0 { 0 } else { sang[v.mere as usize] | sang[v.pere as usize] };
                    if q > 0 { for (n, d) in r.iter_mut().enumerate() { if q >> n & 1 == 1 { d.nes += 1; d.vivants += v.vit() as u64; } } }
                    sang[p] = q | de.iter().position(|&x| x as usize == p).map_or(0, |n| 1 << n);
                }
            }
            k += 24;
        }
        for f in self.souverains() { let q = sang[self.fiefs[f].seigneur as usize]; for (n, d) in r.iter_mut().enumerate() { if q >> n & 1 == 1 && self.fiefs[f].seigneur != de[n] { d.maitres.push(self.fiefs[f].seigneur); } } }
        for d in &mut r { d.maitres.sort_by_key(|p| (Reverse(self.figures.get(p).map(|x| x.titre)), *p)); }
        r
    }
}

/// Le même endroit dans l'autre monde. Un village mort peut renaître sur sa case : on prend le même rang.
fn memes_lieux(de: &Loupe, vers: &Loupe) -> Vec<u16> {
    let mut la: BTreeMap<u32, Vec<u16>> = BTreeMap::new();
    for (l, x) in vers.lieux.iter().enumerate() { la.entry(x.case).or_default().push(l as u16); }
    let mut vus: BTreeMap<u32, usize> = BTreeMap::new();
    de.lieux.iter().map(|x| { let k = vus.entry(x.case).or_default(); *k += 1; la.get(&x.case).and_then(|v| v.get(*k - 1)).copied().unwrap_or(NULLE_PART) }).collect()
}
/// La même chose, le même mois, au même endroit.
fn memes_evts(de: &Loupe, vers: &Loupe, e: Eid) -> Vec<Eid> {
    let mut la: BTreeMap<(Date, u8, u64, u64), Vec<Eid>> = BTreeMap::new();
    let cle = |w: &Loupe, k: usize| { let x = &w.evts[k]; (x.date, x.genre as u8, w.cle_lieu(x.lieu as usize), w.cle_lieu(x.autre as usize)) };
    for k in (e as usize..vers.evts.len()).rev() { la.entry(cle(vers, k)).or_default().push(k as Eid); }
    (0..de.evts.len()).map(|k| if k < e as usize { k as Eid } else { la.get_mut(&cle(de, k)).and_then(|v| v.pop()).unwrap_or(RIEN) }).collect()
}

impl Ecart {
    pub fn faire(ici: &Loupe, la: &Loupe, e: Eid) -> Ecart {
        let date = ici.evts[e as usize].date;
        let (lieux, retour) = (memes_lieux(ici, la), memes_lieux(la, ici));
        let suites: BTreeSet<Eid> = ici.suites(e).0.into_iter().collect();
        // Des années entières, par paquets d'environ un seau. On remonte assez loin pour avoir tous ceux qui vivaient ce jour-là.
        let fin = ici.annees.len().max(la.annees.len());
        let mut paquets: Vec<(usize, usize)> = vec![];
        let mut y = ((date - DEBARQUEMENT) / 12 - 100).max(0) as usize;
        while y < fin { let mut z = y + 1; while z < fin && ici.premier_de(z + 1) - ici.premier_de(y) < SEAU as u32 && la.premier_de(z + 1) - la.premier_de(y) < SEAU as u32 { z += 1; } paquets.push((y, z)); y = z; }

        let parts = ensemble(1 << 30, &mut paquets, |_, &mut (y, z)| {
            let mut r = Part::default();
            let (a, b) = (inscrits(ici, ici.premier_de(y), ici.premier_de(z)), inscrits(la, la.premier_de(y), la.premier_de(z)));
            let noter = |r: &mut Part, l: u16, x: Premier| if l != NULLE_PART && x.date >= date { let q = r.premiers.entry(l).or_insert(x); *q = (*q).min(x); };
            let chez = |l: u16| retour.get(l as usize).copied().unwrap_or(NULLE_PART);
            let naissance = |r: &mut Part, ne: u16, k: usize| r.nes.entry((an(ne as Date)).max(0) as usize).or_default()[k] += 1;
            for (k, v) in [&a, &b].iter().enumerate() { for x in v.iter() { if !x.3.vit() && x.3.mort as Date >= date { r.fins[k][x.3.fin as usize] += 1; } } }
            let (mut i, mut j) = (0, 0);
            while i < a.len() || j < b.len() {
                let ordre = match (a.get(i), b.get(j)) { (Some(x), Some(y)) => (x.0, x.1).cmp(&(y.0, y.1)), (Some(_), None) => std::cmp::Ordering::Less, _ => std::cmp::Ordering::Greater };
                if ordre.is_eq() && meme(&a[i].3, &b[j].3) {
                    let ((p, v), (q, w)) = ((a[i].2, a[i].3), (b[j].2, b[j].3));
                    (i, j) = (i + 1, j + 1);
                    for k in 0..3 { naissance(&mut r, v.ne, k); }
                    if v.vit() { r.encore += 1; }
                    // Un siècle dans le brouillard n'est pas un siècle de vie.
                    let brume = |m: &Loupe, p: Aid, v: &Vie| if v.etat & HORS_DU_TEMPS == 0 { 0 } else { m.brume(p, v).map_or(0, |c| c.retour - c.depuis) };
                    let d = Double { ici: p, la: q, mois: (if w.vit() { la.date } else { w.mort as Date }) - brume(la, q, &w) - if v.vit() { ici.date } else { v.mort as Date } + brume(ici, p, &v), petits: w.enfants as i32 - v.enfants as i32, direct: v.evt == e + 1 };
                    r.derniers.push(d);
                    if v.fin == w.fin && v.mort == w.mort && (v.vit() || chez(w.lieu_mort) == v.lieu_mort) { continue; }
                    if !v.vit() { noter(&mut r, v.lieu_mort, Premier { date: v.mort as Date, quoi: Quoi::Vit, ici: p, la: q }); }
                    if !w.vit() { noter(&mut r, chez(w.lieu_mort), Premier { date: w.mort as Date, quoi: Quoi::Meurt, ici: p, la: q }); }
                    if d.mois > 0 { r.plus += 1; if v.evt > 0 && suites.contains(&(v.evt - 1)) { r.sauves.push(d); if d.direct && d.mois <= 30 && !w.vit() && (5..45).contains(&v.age(0)) { r.sursis.push(d); } } } else if d.mois < 0 { r.moins += 1; if w.evt > 0 { r.perdus.push(d); } }
                } else if ordre.is_le() {
                    let (p, v) = (a[i].2, a[i].3); i += 1;
                    naissance(&mut r, v.ne, 0);
                    noter(&mut r, v.lieu_ne, Premier { date: v.ne as Date, quoi: Quoi::Manque, ici: p, la: 0 });
                } else {
                    let (q, w) = (b[j].2, b[j].3); j += 1;
                    naissance(&mut r, w.ne, 1);
                    noter(&mut r, chez(w.lieu_ne), Premier { date: w.ne as Date, quoi: Quoi::Nait, ici: 0, la: q });
                }
            }
            garder(&mut r.sauves); garder(&mut r.perdus);
            r.sursis.sort_by_key(|d| (d.mois, d.ici)); r.sursis.truncate(LISTE);
            r.derniers.sort_by_key(|d| Reverse(d.ici)); r.derniers.truncate(12);
            r
        });

        let mut x = Ecart { e, date, evts: memes_evts(ici, la, e), evts_retour: memes_evts(la, ici, e), premiers: vec![None; ici.lieux.len()], nes: vec![[0; 3]; ici.an().max(la.an()) as usize + 1], plus: 0, moins: 0, fins: [[0; 32]; 2], encore: 0, sauves: vec![], perdus: vec![], sursis: vec![], derniers: vec![], lignees: vec![], lieux, retour };
        for p in parts {
            for (l, q) in p.premiers { let y = &mut x.premiers[l as usize]; *y = Some(y.map_or(q, |y| y.min(q))); }
            for (y, n) in p.nes { if let Some(m) = x.nes.get_mut(y) { for k in 0..3 { m[k] += n[k]; } } }
            for k in 0..2 { for f in 0..32 { x.fins[k][f] += p.fins[k][f]; } }
            x.plus += p.plus; x.moins += p.moins; x.encore += p.encore;
            x.sauves.extend(p.sauves); x.perdus.extend(p.perdus); x.sursis.extend(p.sursis); x.derniers.extend(p.derniers);
        }
        garder(&mut x.sauves); garder(&mut x.perdus);
        x.sursis.sort_by_key(|d| (d.mois, d.ici)); x.sursis.truncate(LISTE);
        x.derniers.sort_by_key(|d| Reverse(d.ici)); x.derniers.truncate(12);
        x.lignees = la.descendre(&x.sauves.iter().take(6).map(|d| d.la).collect::<Vec<_>>());
        x
    }
    /// Les lieux dans l'ordre où le changement les a pris : quand, et lequel.
    pub fn marche(&self) -> Vec<(Date, u16)> { let mut v: Vec<(Date, u16)> = self.premiers.iter().enumerate().filter_map(|(l, p)| p.map(|p| (p.date, l as u16))).collect(); v.sort_unstable(); v }
}
