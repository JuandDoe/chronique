//! La rue : le plan de chaque village et de chaque ville, maison par maison.
//!
//! Repères : `Loupe::plan()` prolonge les routes qui arrivent, puis bâtit du centre vers les champs. La maison numéro `k` est debout quand il y a plus de `k` foyers : un seul plan sert pour toutes les dates. `Chantier` tient ce qui est déjà bâti ; `Boite` est une maison, `percer()` ouvre une rue, `remparts()` entoure ce qui existait l'année où l'on a eu peur. Les distances sont en mètres, depuis le milieu du lieu.

use super::ames::Date;
use super::des::{Cle, Des};
use super::evts::Genre;
use super::loupe::Loupe;
use super::traces::{adoucir, Traces};
use super::vue::Paquet;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

type P = [f32; 2];
fn plus(a: P, b: P, k: f32) -> P { [a[0] + b[0] * k, a[1] + b[1] * k] }
fn moins(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
fn fois(a: P, b: P) -> f32 { a[0] * b[0] + a[1] * b[1] }
fn long(a: P) -> f32 { fois(a, a).sqrt() }
fn unite(a: P) -> P { let l = long(a).max(1e-6); [a[0] / l, a[1] / l] }
fn quart(a: P) -> P { [-a[1], a[0]] }

/// Combien de gens sous un toit.
const PAR_MAISON: f32 = 4.6;
/// Combien de maisons sont debout quand on est tant à vivre là.
pub fn maisons(gens: u32) -> usize { (gens as f32 / PAR_MAISON).ceil() as usize }

/// Ce qu'on reconnaît d'en haut. L'ordre est celui de `terre.js`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
#[repr(u8)]
pub enum Toit { Chaume, Tuile, Pierre, Grange, Chapelle, Eglise, Cathedrale, Chateau, Halle, Moulin, Vent, Puits, Porte, Livres, Phare, Tombeau, Tour, Place, Arbre }
impl Toit { /// Tous les toits, par rang : pour écrire et relire (`Garde`).
    pub const TOUS: [Toit; 19] = [Toit::Chaume, Toit::Tuile, Toit::Pierre, Toit::Grange, Toit::Chapelle, Toit::Eglise, Toit::Cathedrale, Toit::Chateau, Toit::Halle, Toit::Moulin, Toit::Vent, Toit::Puits, Toit::Porte, Toit::Livres, Toit::Phare, Toit::Tombeau, Toit::Tour, Toit::Place, Toit::Arbre]; }

/// Une maison, vue d'en haut : son milieu, la direction de sa façade, la moitié de sa largeur et de sa profondeur.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Boite { pub c: P, pub u: P, pub a: f32, pub b: f32 }
impl Boite {
    fn coins(&self) -> [P; 4] { let v = quart(self.u); [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)].map(|(i, j)| plus(plus(self.c, self.u, i * self.a), v, j * self.b)) }
    fn rayon(&self) -> f32 { (self.a * self.a + self.b * self.b).sqrt() }
    /// À combien de mètres du mur est ce point. Zéro : dedans.
    fn loin(&self, p: P) -> f32 { let d = moins(p, self.c); let (x, y) = ((fois(d, self.u).abs() - self.a).max(0.0), (fois(d, quart(self.u)).abs() - self.b).max(0.0)); (x * x + y * y).sqrt() }
    /// Deux maisons se touchent s'il n'y a pas de ligne droite entre elles.
    fn touche(&self, o: &Boite) -> bool {
        let (p, q) = (self.coins(), o.coins());
        [self.u, quart(self.u), o.u, quart(o.u)].iter().all(|&n| {
            let borne = |v: &[P; 4]| v.iter().map(|&x| fois(x, n)).fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
            let ((a, b), (c, d)) = (borne(&p), borne(&q));
            a < d - 0.05 && c < b - 0.05
        })
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Maison { pub boite: Boite, pub toit: Toit, /// Debout à partir de tant de foyers, et jusqu'à tant.
    pub de: u32, pub a: u32, /// Et à partir de cette date. Zéro : depuis toujours.
    pub date: Date, /// Sur quelle rue donne la porte, et à combien de mètres de son début. `EAU` : sur aucune.
    pub rue: u32, pub ou: f32 }
#[derive(Clone, PartialEq, Debug)]
pub struct Rue { pub points: Vec<P>, pub large: f32, pub rang: u32, /// Les ruelles à venir : à quelle distance, et de quel côté. On n'y bâtit pas.
    pub bouches: Vec<(f32, f32)>, /// La rue d'où elle part, et où. `EAU` : du milieu.
    pub pere: u32, pub ou: f32 }
#[derive(Clone, PartialEq, Debug)]
pub struct Enceinte { pub points: Vec<P>, pub date: Date }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Plan { pub maisons: Vec<Maison>, pub rues: Vec<Rue>, pub murs: Vec<Enceinte>, /// Combien de maisons, au plus, y ont été debout en même temps.
    pub plein: usize }

const CASE: f32 = 24.0;
/// Ce qui est déjà bâti, et ce qu'il faut contourner.
#[derive(Default)]
struct Bati { boites: Vec<Boite>, ici: BTreeMap<(i32, i32), Vec<u32>>, /// Les rues et l'eau : des ronds. Le dernier nombre dit quelle rue ; l'eau vaut `EAU`.
    ronds: BTreeMap<(i32, i32), Vec<(P, f32, u32)>> }
const EAU: u32 = u32::MAX;
fn cases(c: P, r: f32) -> impl Iterator<Item = (i32, i32)> {
    let f = |x: f32| (x / CASE).floor() as i32;
    let (a, b, u, v) = (f(c[0] - r), f(c[0] + r), f(c[1] - r), f(c[1] + r));
    (u..=v).flat_map(move |y| (a..=b).map(move |x| (x, y)))
}
impl Bati {
    fn poser(&mut self, b: Boite) { let k = self.boites.len() as u32; for q in cases(b.c, b.rayon()) { self.ici.entry(q).or_default().push(k); } self.boites.push(b); }
    fn rond(&mut self, p: P, r: f32, qui: u32) { for q in cases(p, r) { self.ronds.entry(q).or_default().push((p, r, qui)); } }
    fn libre(&self, b: &Boite) -> bool {
        cases(b.c, b.rayon()).all(|q| self.ici.get(&q).is_none_or(|v| v.iter().all(|&k| !self.boites[k as usize].touche(b))) && self.ronds.get(&q).is_none_or(|v| v.iter().all(|&(p, r, _)| b.loin(p) >= r)))
    }
    /// La maison qu'on heurterait en passant là.
    fn mur(&self, p: P, r: f32) -> bool { cases(p, r).any(|q| self.ici.get(&q).is_some_and(|v| v.iter().any(|&k| self.boites[k as usize].loin(p) < r))) }
    /// Une autre rue, ou l'eau, à moins de `r`.
    fn passage(&self, p: P, r: f32, soi: u32) -> Option<(P, u32)> { cases(p, r).filter_map(|q| self.ronds.get(&q)).flatten().filter(|x| x.2 != soi && long(moins(x.0, p)) < r + if x.2 == EAU { x.1 } else { 0.0 }).map(|x| (x.0, x.2)).next() }
}

/// Le chemin le long d'une rue, en mètres.
struct Fil<'a> { v: &'a [P], cumul: Vec<f32> }
impl<'a> Fil<'a> {
    fn new(v: &'a [P]) -> Fil<'a> { let mut s = 0.0; let mut cumul = vec![0.0]; for w in v.windows(2) { s += long(moins(w[1], w[0])); cumul.push(s); } Fil { v, cumul } }
    fn long(&self) -> f32 { *self.cumul.last().unwrap() }
    fn a(&self, s: f32) -> (P, P) {
        let k = self.cumul.partition_point(|&x| x <= s).clamp(1, self.v.len() - 1);
        let u = unite(moins(self.v[k], self.v[k - 1]));
        (plus(self.v[k - 1], u, s - self.cumul[k - 1]), u)
    }
}

enum Suite { Cote { rue: u32, cote: f32, s: f32 }, Depart { rue: u32, cote: f32, s: f32 } }

struct Chantier<'a> { b: Bati, rues: Vec<Rue>, file: BinaryHeap<(Reverse<u32>, Reverse<u32>)>, suites: Vec<Suite>, d: Des, mer: &'a dyn Fn(P) -> bool }
impl Chantier<'_> {
    fn attendre(&mut self, cout: f32, s: Suite) { self.file.push((Reverse((cout.max(0.0) * 10.0) as u32), Reverse(self.suites.len() as u32))); self.suites.push(s); }
    /// Ce qu'il en coûte de bâtir là : la distance au marché. Une grande route rapproche.
    fn cout(&self, rue: u32, s: f32) -> f32 { let r = &self.rues[rue as usize]; let f = Fil::new(&r.points); long(f.a(s).0) * if r.large > 5.5 { 0.74 } else { 1.0 } + rue as f32 * 0.4 }
    fn ouvrir(&mut self, points: Vec<P>, large: f32, rang: u32, debut: f32, (pere, ou): (u32, f32)) {
        let k = self.rues.len() as u32;
        let (n, pts) = { let f = Fil::new(&points); let n = f.long(); ((n / 5.0) as usize, (0..=(n / 5.0) as usize).map(|i| f.a(i as f32 * 5.0).0).collect::<Vec<P>>()) };
        for p in pts { self.b.rond(p, large / 2.0, k); }
        self.rues.push(Rue { points, large, rang, bouches: vec![], pere, ou });
        for cote in [1.0, -1.0] {
            let c = self.cout(k, debut);
            self.attendre(c, Suite::Cote { rue: k, cote, s: debut });
            // Une ruelle tous les soixante pas : plus près au centre, où la place manque.
            let mut s = debut + 14.0 + 34.0 * self.d.f();
            while s < n as f32 * 5.0 - 10.0 { let c = self.cout(k, s); self.rues[k as usize].bouches.push((s, cote)); self.attendre(c * 1.04 + 34.0, Suite::Depart { rue: k, cote, s }); s += 34.0 + 26.0 * self.d.f() + c * 0.05; }
        }
    }
    /// Une rue neuve part de là, et s'arrête où elle peut : contre un mur, au bord de l'eau, ou dans une autre rue.
    fn percer(&mut self, rue: u32, s: f32, cote: f32, voulu: f32) -> Option<Vec<P>> {
        let r = &self.rues[rue as usize];
        let (de, u) = Fil::new(&r.points).a(s);
        let n = quart(u);
        let mut dir = unite(plus([n[0] * cote, n[1] * cote], u, (self.d.f() - 0.5) * 0.5));
        let (mut v, mut courbe, mut fait) = (vec![de], (self.d.f() - 0.5) * 0.05, 0.0);
        while fait < voulu {
            let p = plus(v[v.len() - 1], dir, 7.0);
            if (self.mer)(p) || self.b.mur(p, 2.6) { break; }
            if fait > 20.0 { if let Some((q, qui)) = self.b.passage(p, 17.0, rue) { if qui != EAU { v.push(q); } break; } } else if self.b.passage(p, 3.0, rue).is_some() { break; }
            v.push(p);
            fait += 7.0;
            courbe = (courbe + (self.d.f() - 0.5) * 0.03).clamp(-0.045, 0.045);
            dir = unite(plus(dir, quart(dir), courbe));
        }
        (fait > 26.0).then_some(v)
    }
}

impl Loupe {
    /// Le plan d'un lieu, à toutes les dates.
    pub fn plan(&self, traces: &Traces, l: usize) -> Plan {
        let t = &self.t;
        let ici = t.point(l);
        let plein = t.annales.cliches.iter().filter_map(|c| c.gens.get(l)).map(|&g| maisons(g)).max().unwrap_or(0).clamp(2, 14_000);
        let cle = Cle::new(t.graine, "rue", 0);
        let mut d = cle.pour(t.cle_lieu(l));
        let r = &t.carte.relief;
        let mer = |p: P| { let (x, y) = (ici.0 as f32 + p[0] / 1000.0 - 0.5, ici.1 as f32 + p[1] / 1000.0 - 0.5); let (x, y) = (x.clamp(0.0, r.l as f32 - 1.001), y.clamp(0.0, r.h as f32 - 1.001)); let (a, b) = (x as usize, y as usize); let (u, w) = (x - a as f32, y - b as f32); (r.a(a, b) * (1.0 - u) + r.a(a + 1, b) * u) * (1.0 - w) + (r.a(a, b + 1) * (1.0 - u) + r.a(a + 1, b + 1) * u) * w <= 0.0 };
        let grand = 8.6 * (plein as f32).sqrt() + 26.0;
        let place = if plein > 1200 { 42.0 } else if plein > 260 { 30.0 } else if plein > 70 { 17.0 } else { 7.0 };
        let mut c = Chantier { b: Bati::default(), rues: vec![], file: BinaryHeap::new(), suites: vec![], d: cle.pour2(t.cle_lieu(l), 1u64), mer: &mer };
        for v in traces.eau_autour(ici) { for w in v.windows(2) { let n = (long(moins([w[1][0], w[1][1]], [w[0][0], w[0][1]])) / 9.0).ceil().max(1.0); for k in 0..n as usize { let q = k as f32 / n; let p = [w[0][0] + (w[1][0] - w[0][0]) * q, w[0][1] + (w[1][1] - w[0][1]) * q]; if long(p) < grand * 2.2 + 400.0 { c.b.rond(p, w[0][2] + 5.0, EAU); } } } }
        // Les grandes routes entrent, et deviennent des rues.
        let mut entrees: Vec<Vec<P>> = vec![];
        for &k in &traces.de[l] {
            let x = &traces.routes[k as usize];
            let mut v: Vec<P> = adoucir(&x.points, 1).into_iter().map(|q| [(q[0] - ici.0 as f32) * 1000.0, (q[1] - ici.1 as f32) * 1000.0]).collect();
            if x.a as usize != l { v.reverse(); }
            if v.len() < 3 { continue; }
            let bout = v.iter().position(|&p| long(p) > (grand * 2.0 + 120.0).min(2900.0)).unwrap_or(v.len() - 1).max(1);
            v.truncate(bout + 1);
            entrees.push(v);
        }
        // Et là où il n'en vient aucune, on en ouvre une vers les champs : une ville a des rues de tous les côtés.
        let voulues = if plein > 900 { 7 } else if plein > 150 { 5 } else { 2 };
        while entrees.len() < voulues {
            let sens: Vec<P> = entrees.iter().map(|w| unite(w[1])).collect();
            let u = (0..40).map(|_| unite([d.f() - 0.5, d.f() - 0.5])).min_by(|&a, &b| { let g = |u: P| sens.iter().map(|&s| fois(s, u)).fold(-1.0f32, f32::max); g(a).total_cmp(&g(b)) }).unwrap();
            if sens.iter().any(|&s| fois(s, u) > 0.62) { break; }
            let (mut v, mut dir) = (vec![[0.0, 0.0]], u);
            while long(v[v.len() - 1]) < grand * 1.2 + 60.0 { let p = plus(v[v.len() - 1], dir, 24.0); if mer(p) { break; } v.push(p); dir = unite(plus(dir, quart(dir), (d.f() - 0.5) * 0.22)); }
            if v.len() > 2 { entrees.push(v); } else { break; }
        }

        let mut o = Plan { plein, ..Plan::default() };
        let bati = |c: &mut Chantier, o: &mut Plan, boite: Boite, toit: Toit, de: u32, a: u32, date: Date| { c.b.poser(boite); o.maisons.push(Maison { boite, toit, de, a, date, rue: EAU, ou: 0.0 }); };
        // L'église regarde vers l'est, partout. On garde la place de la plus grande que ce lieu ait bâtie.
        let sens: Vec<P> = entrees.iter().map(|w| unite(w[1])).collect();
        let creux = |k: f32, d: &mut Des| -> P { (0..24).map(|_| unite([d.f() - 0.5, d.f() - 0.5])).min_by(|&a, &b| { let g = |u: P| sens.iter().map(|&s| fois(s, u)).fold(-1.0f32, f32::max) + k * u[1]; g(a).total_cmp(&g(b)) }).unwrap() };
        let (toit, a, b) = if plein > 1500 { (Toit::Cathedrale, 38.0, 17.0) } else if plein > 170 { (Toit::Eglise, 17.0, 8.5) } else { (Toit::Chapelle, 7.0, 4.0) };
        if plein > 70 { o.maisons.push(Maison { boite: Boite { c: [0.0, 0.0], u: [1.0, 0.0], a: place, b: place }, toit: Toit::Place, de: 60, a: u32::MAX, date: 0, rue: EAU, ou: 0.0 }); }
        if plein > 14 {
            let u = creux(0.0, &mut d);
            let p = [u[0] * (place + a * 0.8), u[1] * (place + b)];
            let boite = |a: f32, b: f32| Boite { c: p, u: [1.0, 0.0], a, b };
            // La chapelle d'abord ; la grande quand on est assez nombreux pour la payer.
            if toit == Toit::Cathedrale { o.maisons.push(Maison { boite: boite(17.0, 8.5), toit: Toit::Eglise, de: 130, a: 1200, date: 0, rue: EAU, ou: 0.0 }); }
            if toit != Toit::Chapelle { o.maisons.push(Maison { boite: boite(7.0, 4.0), toit: Toit::Chapelle, de: 14, a: 130, date: 0, rue: EAU, ou: 0.0 }); }
            bati(&mut c, &mut o, boite(a, b), toit, match toit { Toit::Cathedrale => 1200, Toit::Eglise => 130, _ => 14 }, u32::MAX, 0);
        }
        if plein > 260 { let u = creux(0.0, &mut d); let boite = Boite { c: [u[0] * place * 0.35, u[1] * place * 0.35], u: quart(u), a: 11.0, b: 6.0 }; if c.b.libre(&boite) { bati(&mut c, &mut o, boite, Toit::Halle, 240, u32::MAX, 0); } }
        if plein > 20 { let boite = Boite { c: [place * 0.3 * (d.f() - 0.5), place * 0.3 * (d.f() - 0.5)], u: [1.0, 0.0], a: 1.3, b: 1.3 }; if c.b.libre(&boite) { bati(&mut c, &mut o, boite, Toit::Puits, 20, u32::MAX, 0); } }
        // Le château, là où il y a un maître : un peu à l'écart, et plutôt en haut.
        let sieges: Vec<Date> = (0..t.fiefs.len()).filter(|&f| t.fiefs[f].siege as usize == l).filter_map(|f| t.annales.par_terre.get(f).and_then(|v| v.first()).map(|&k| t.annales.pays[k as usize].date)).collect();
        if let Some(&date) = sieges.iter().min() {
            let a = if plein > 900 { 44.0 } else if plein > 200 { 31.0 } else { 19.0 };
            for k in 0..12 { let u = creux(0.5, &mut d); let p = [u[0] * (grand * 0.42 + a + 14.0 + k as f32 * 18.0), u[1] * (grand * 0.42 + a + 14.0 + k as f32 * 18.0)]; let boite = Boite { c: p, u: unite([d.f() + 0.4, d.f() - 0.5]), a, b: a * 0.86 }; if !mer(p) && c.b.libre(&boite) { bati(&mut c, &mut o, boite, Toit::Chateau, 0, u32::MAX, date); break; } }
        }
        // Ce que des gens ont commencé en sachant qu'ils n'en verraient pas la fin.
        for x in t.chantiers.iter().filter(|x| x.lieu as usize == l) {
            let (toit, a, b) = match x.quoi { 0 => (Toit::Cathedrale, 36.0, 16.0), 2 => (Toit::Livres, 15.0, 11.0), 3 => (Toit::Phare, 6.0, 6.0), 5 => (Toit::Tombeau, 12.0, 12.0), _ => continue };
            for k in 0..14 { let u = creux(0.0, &mut d); let q = place + a + 6.0 + grand * 0.05 * k as f32; let boite = Boite { c: [u[0] * q, u[1] * q], u: if toit == Toit::Cathedrale { [1.0, 0.0] } else { quart(u) }, a, b }; if c.b.libre(&boite) && !mer(boite.c) { bati(&mut c, &mut o, boite, toit, 0, u32::MAX, t.evts[x.evt as usize].date); break; } }
        }

        for v in entrees { c.ouvrir(v, if plein > 260 { 8.0 } else { 6.0 }, 0, place + 1.0, (EAU, 0.0)); }
        let mut n = 0usize;
        let mut essais = 0;
        while n < plein && essais < plein * 60 + 4000 {
            essais += 1;
            let Some((_, Reverse(k))) = c.file.pop() else { break };
            match c.suites[k as usize] {
                Suite::Depart { rue, cote, s } => {
                    if n < 16 { let x = c.cout(rue, s) + 40.0 + n as f32; if essais < 4000 { c.attendre(x, Suite::Depart { rue, cote, s }); } continue; }
                    let voulu = 70.0 + 190.0 * c.d.f() + grand * 0.10;
                    if let Some(v) = c.percer(rue, s, cote, voulu) { let large = if c.d.sur(1, 4) { 5.0 } else { 3.4 }; c.ouvrir(v, large, n as u32, 3.0, (rue, s)); }
                }
                Suite::Cote { rue, cote, s } => {
                    let (points, large) = { let r = &c.rues[rue as usize]; (Fil::new(&r.points), r.large) };
                    if s + 4.0 > points.long() { continue; }
                    let loin = long(points.a(s).0) / grand;
                    let (serre, d) = (plein > 150 && loin < 0.62, &mut c.d);
                    // Au centre, pignon contre pignon ; plus loin, un jardin ; au bout, une ferme et sa cour.
                    let (a, b, recul, vide) = if serre { (2.5 + 1.5 * d.f(), 4.0 + 2.6 * d.f(), 0.1 + 0.4 * d.f(), if d.sur(1, 7) { 2.6 } else { 0.05 }) } else if plein > 150 && loin < 0.95 { (3.0 + 1.6 * d.f(), 4.0 + 2.2 * d.f(), 0.3 + 1.8 * d.f(), 1.0 + 5.0 * d.f()) } else if d.sur(3, 5) { (5.0 + 3.6 * d.f(), 3.0 + 0.8 * d.f(), 1.5 + 5.0 * d.f(), 5.0 + 15.0 * d.f()) } else { (3.0 + 0.8 * d.f(), 5.0 + 3.6 * d.f(), 1.0 + 4.0 * d.f(), 5.0 + 13.0 * d.f()) };
                    let grange = !serre && loin > 0.5 && d.sur(2, 5) || plein < 150 && d.sur(2, 5);
                    let riche = d.sur(1, 4);
                    // Une ruelle doit passer là.
                    if let Some(b) = c.rues[rue as usize].bouches.iter().find(|b| b.1 == cote && b.0 > s - 2.6 && b.0 < s + 2.0 * a + 2.6).map(|b| b.0) { let x = c.cout(rue, b); c.attendre(x, Suite::Cote { rue, cote, s: b + 2.7 }); continue; }
                    let (m, u) = points.a(s + a);
                    let v = quart(u);
                    let tourne = unite(plus(u, v, (c.d.f() - 0.5) * if serre { 0.03 } else { 0.16 }));
                    let boite = Boite { c: plus(m, v, cote * (large / 2.0 + recul + b)), u: tourne, a, b };
                    let suite = if c.b.libre(&boite) && !mer(boite.c) {
                        let toit = if plein > 400 && loin < 0.34 && riche { Toit::Pierre } else if plein > 260 && loin < 0.75 || plein > 60 && loin < 0.3 { Toit::Tuile } else { Toit::Chaume };
                        bati(&mut c, &mut o, boite, toit, n as u32, u32::MAX, 0);
                        if let Some(m) = o.maisons.last_mut() { (m.rue, m.ou) = (rue, s + a); }
                        if grange { let (ga, gb) = (2.4 + 2.2 * c.d.f(), 2.2 + 1.2 * c.d.f()); let g = Boite { c: plus(plus(boite.c, v, cote * (b + gb + 3.0 + 6.0 * c.d.f())), u, (c.d.f() - 0.5) * 8.0), u: if c.d.sur(1, 2) { tourne } else { quart(tourne) }, a: ga, b: gb }; if c.b.libre(&g) { bati(&mut c, &mut o, g, Toit::Grange, n as u32, u32::MAX, 0); } }
                        n += 1;
                        s + 2.0 * a + vide
                    } else { s + 4.0 };
                    let x = c.cout(rue, suite); c.attendre(x, Suite::Cote { rue, cote, s: suite });
                }
            }
        }
        o.rues = std::mem::take(&mut c.rues);
        // Les moulins : au bord de l'eau s'il y en a, sinon dans le vent.
        for k in 0..(plein / 180 + 1).min(7) {
            let mut eau: Vec<(u32, P)> = c.b.ronds.values().flatten().filter(|x| x.2 == EAU && long(x.0) > place + 20.0 && long(x.0) < grand * 1.5 + 250.0).map(|x| (((long(x.0) - grand * 0.4 * (k + 1) as f32).abs() * 10.0) as u32, x.0)).collect();
            eau.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1[0].total_cmp(&b.1[0])));
            let au_bord = eau.iter().step_by(7).take(60).find_map(|&(_, p)| { let w = unite([p[0] - 1.0, p[1] + 0.5]); [w, [-w[0], -w[1]], quart(w)].into_iter().flat_map(|w| (6..40).map(move |q| (w, q as f32 * 2.0))).find_map(|(w, q)| { let b = Boite { c: plus(p, w, q), u: w, a: 4.6, b: 3.4 }; (c.b.libre(&b) && !mer(b.c)).then_some(b) }) });
            let (toit, b) = match au_bord { Some(b) => (Toit::Moulin, Some(b)), None => (Toit::Vent, (0..20).find_map(|_| { let u = unite([c.d.f() - 0.5, c.d.f() - 0.5]); let b = Boite { c: [u[0] * grand * 1.25, u[1] * grand * 1.25], u, a: 3.4, b: 3.4 }; (c.b.libre(&b) && !mer(b.c)).then_some(b) })) };
            if let Some(b) = b { bati(&mut c, &mut o, b, toit, 12 + k as u32 * 170, u32::MAX, 0); }
        }
        // Les jardins, une fois tout le monde logé : un arbre au fond, deux ou trois à la campagne.
        for k in 0..o.maisons.len() {
            let (m, rue) = (o.maisons[k].boite, o.maisons[k].rue);
            if rue == EAU { continue; }
            let f = Fil::new(&o.rues[rue as usize].points);
            let v = unite(moins(m.c, f.a(o.maisons[k].ou).0));
            for _ in 0..if o.maisons[k].toit == Toit::Chaume { 3 } else { 1 } {
                if !c.d.sur(2, 5) { continue; }
                let q = 1.6 + 2.0 * c.d.f();
                let g = Boite { c: plus(plus(m.c, v, m.b + q + 0.8 + 11.0 * c.d.f()), quart(v), (c.d.f() - 0.5) * 14.0), u: [1.0, 0.0], a: q, b: q };
                if c.b.libre(&g) && !mer(g.c) { let de = o.maisons[k].de; bati(&mut c, &mut o, g, Toit::Arbre, de, u32::MAX, 0); }
            }
        }
        self.remparts(l, &mut o);
        o
    }

    /// Une enceinte par grande peur : elle fait le tour de ce qui était bâti ce jour-là, et un peu plus.
    fn remparts(&self, l: usize, o: &mut Plan) {
        let mut avant = 0.0;
        for &e in self.ici(l) {
            let x = &self.t.evts[e as usize];
            if x.genre != Genre::Rempart || x.lieu as usize != l { continue; }
            let dedans = maisons(self.t.gens_en(l, x.date)) as f32 * 1.12 + 12.0;
            if dedans < avant * 1.6 { continue; }
            avant = dedans;
            let mut v: Vec<(f32, P)> = o.maisons.iter().filter(|m| (m.de as f32) < dedans && m.toit < Toit::Moulin).map(|m| (long(m.boite.c), m.boite.c)).collect();
            if v.len() < 8 { continue; }
            v.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            // Les fermes au bout des routes restent dehors.
            let loin = v[v.len() * 9 / 10].0 * 1.06;
            let bords: Vec<P> = v.iter().filter(|x| x.0 <= loin).flat_map(|x| [[17.0, 0.0], [12.0, 12.0], [0.0, 17.0], [-12.0, 12.0], [-17.0, 0.0], [-12.0, -12.0], [0.0, -17.0], [12.0, -12.0]].map(|q| plus(x.1, q, 1.0))).collect();
            let tour = enveloppe(bords);
            // Une tour tous les cinquante pas.
            let mut points = vec![];
            for k in 0..tour.len() { let (a, b) = (tour[k], tour[(k + 1) % tour.len()]); let n = (long(moins(b, a)) / 46.0).ceil().max(1.0); for i in 0..n as usize { points.push(plus(a, moins(b, a), i as f32 / n)); } }
            // Une porte là où passe une grande rue.
            for r in o.rues.iter().filter(|r| r.large > 5.5) {
                for w in r.points.windows(2) { for k in 0..points.len() { if let Some((p, u)) = croiser(w[0], w[1], points[k], points[(k + 1) % points.len()]) { o.maisons.push(Maison { boite: Boite { c: p, u, a: 7.5, b: 4.2 }, toit: Toit::Porte, de: 0, a: u32::MAX, date: x.date, rue: EAU, ou: 0.0 }); } } }
            }
            o.murs.push(Enceinte { points, date: x.date });
        }
    }

    /// Le plan, en colonnes, pour la page : les places en décimètres, les tailles en cinquièmes de mètre.
    pub fn plan_en_colonnes(&self, traces: &Traces, l: usize) -> Vec<u8> {
        let o = self.plan(traces, l);
        let dm = |x: f32| (x * 10.0).round().clamp(-32_000.0, 32_000.0) as i16;
        let c = |x: f32| (x * 127.0).round() as i8 as u8;
        let mut p = Paquet::default();
        p.dire("lieu", l.to_string());
        p.dire("plein", o.plein.to_string());
        let m = &o.maisons;
        p.signes("mx", m.iter().map(|m| dm(m.boite.c[0])).collect());
        p.signes("my", m.iter().map(|m| dm(m.boite.c[1])).collect());
        p.octets("mu", m.iter().map(|m| c(m.boite.u[0])).collect());
        p.octets("mv", m.iter().map(|m| c(m.boite.u[1])).collect());
        p.octets("ma", m.iter().map(|m| (m.boite.a * 5.0).round().clamp(1.0, 255.0) as u8).collect());
        p.octets("mb", m.iter().map(|m| (m.boite.b * 5.0).round().clamp(1.0, 255.0) as u8).collect());
        p.octets("toit", m.iter().map(|m| m.toit as u8).collect());
        p.courts("de", m.iter().map(|m| m.de.min(65_535) as u16).collect());
        p.courts("a", m.iter().map(|m| m.a.min(65_535) as u16).collect());
        p.courts("quand", m.iter().map(|m| m.date as u16).collect());
        p.courts("m_rue", m.iter().map(|m| m.rue.min(65_535) as u16).collect());
        p.courts("m_ou", m.iter().map(|m| (m.ou * 10.0).min(65_535.0) as u16).collect());
        p.courts("s_pere", o.rues.iter().map(|r| r.pere.min(65_535) as u16).collect());
        p.courts("s_ou", o.rues.iter().map(|r| (r.ou * 10.0).min(65_535.0) as u16).collect());
        p.courts("s_n", o.rues.iter().map(|r| r.points.len() as u16).collect());
        p.octets("s_large", o.rues.iter().map(|r| (r.large * 10.0) as u8).collect());
        p.courts("s_rang", o.rues.iter().map(|r| r.rang.min(65_535) as u16).collect());
        p.signes("s_x", o.rues.iter().flat_map(|r| &r.points).map(|q| dm(q[0])).collect());
        p.signes("s_y", o.rues.iter().flat_map(|r| &r.points).map(|q| dm(q[1])).collect());
        p.courts("w_n", o.murs.iter().map(|w| w.points.len() as u16).collect());
        p.courts("w_date", o.murs.iter().map(|w| w.date as u16).collect());
        p.signes("w_x", o.murs.iter().flat_map(|w| &w.points).map(|q| dm(q[0])).collect());
        p.signes("w_y", o.murs.iter().flat_map(|w| &w.points).map(|q| dm(q[1])).collect());
        p.finir()
    }
}

/// Le plus petit tour sans creux qui contient tous ces points.
fn enveloppe(mut v: Vec<P>) -> Vec<P> {
    v.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let tourne = |a: P, b: P, c: P| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let demi = |v: &mut dyn Iterator<Item = P>| { let mut o: Vec<P> = vec![]; for p in v { while o.len() > 1 && tourne(o[o.len() - 2], o[o.len() - 1], p) <= 0.0 { o.pop(); } o.push(p); } o.pop(); o };
    let mut o = demi(&mut v.iter().copied());
    o.extend(demi(&mut v.iter().rev().copied()));
    o
}
/// Où deux bouts de ligne se croisent, et la direction du second.
fn croiser(a: P, b: P, c: P, d: P) -> Option<(P, P)> {
    let (r, s, q) = (moins(b, a), moins(d, c), moins(c, a));
    let k = r[0] * s[1] - r[1] * s[0];
    if k.abs() < 1e-6 { return None; }
    let (t, u) = ((q[0] * s[1] - q[1] * s[0]) / k, (q[0] * r[1] - q[1] * r[0]) / k);
    ((0.0..1.0).contains(&t) && (0.0..1.0).contains(&u)).then(|| (plus(a, r, t), unite(s)))
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    #[test]
    fn aucune_maison_n_est_dans_une_autre() {
        let mut t = Terre::creer(5, Taille::Royaume, None).unwrap();
        for _ in 0..340 { t.passer_un_an(); }
        let traces = Traces::faire(&t);
        let w = Loupe::new(t);
        let mut lieux: Vec<usize> = (0..w.lieux.len()).filter(|&l| w.lieux[l].vivant()).collect();
        lieux.sort_by_key(|&l| Reverse(w.lieux[l].ames.len()));
        for &l in lieux.iter().step_by(lieux.len() / 12 + 1) {
            let o = w.plan(&traces, l);
            let v: Vec<&Maison> = o.maisons.iter().filter(|m| m.toit < Toit::Chapelle).collect();
            assert!(v.iter().filter(|m| m.toit != Toit::Grange).count() * 10 >= o.plein * 9, "{} : {} maisons pour {} foyers", w.lieux[l].nom, v.len(), o.plein);
            for (i, a) in v.iter().enumerate() { for b in &v[..i] { assert!(!a.boite.touche(&b.boite), "{} : deux maisons l'une dans l'autre", w.lieux[l].nom); } }
            // Le même plan, chaque fois qu'on le demande.
            assert_eq!(w.plan_en_colonnes(&traces, l), w.plan_en_colonnes(&traces, l));
        }
    }
}
