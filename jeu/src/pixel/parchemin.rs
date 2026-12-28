//! La carte du royaume, peinte d'un seul tenant comme sur un vrai parchemin. Elle ne montre que ce que montre celle du rendu simple.
//!
//! On pose d'abord les villages, puis chaque nom là où il gêne le moins, puis les arbres et les monts dans la place qui reste.

use super::{glaise::sort, interface::PIXEL, police, terre::bruit};
use crate::{carte::Carte, *};
use bevy::{image::ImageSampler, render::render_resource::{Extent3d, TextureDimension, TextureFormat}, ui::{widget::NodeImageMode, VisualBox}};
use chronique::sim::sauvage::centre;

const ENCRE: u32 = 0x32200f;
const PASSEE: u32 = 0x7d5c3a;
const CRAYON: u32 = 0x9c7e56;
const SANGUINE: u32 = 0xb02c22;
const PAPIER: [u32; 5] = [0xecdbaf, 0xe6d3a4, 0xdfca98, 0xd0b57f, 0xba9760];

/// Les dessins de la carte. `k` cerne ; les autres lettres prennent la couleur qu'on leur donne.
const ARBRE: &[&str] = &["..kkk..", ".kaabk.", "kaabbbk", "kabbbck", ".kbbck.", "..kkk..", "...k...", "..kkk.."];
const SAPIN: &[&str] = &["..k..", ".kak.", ".kbk.", "kabck", ".kbk.", "kabck", "kkkkk", "..k.."];
const MONT: &[&str] = &["......k......", ".....kwk.....", "....kwwdk....", "....kwdddk...", "...kaaddddk..", "..kabaaddddk.", "..kaaabddcdk.", ".kaabaaddddck", "kaaaaabdddcdk"];
const PIC: &[&str] = &["...k...", "..kwk..", "..kwdk.", ".kaaddk", "kaabddk"];
const COLLINE: &[&str] = &["...kkkkk...", "..kaaabbk..", ".kaaabbbck.", "kaaabbbccck"];
const EPIS: &[&str] = &["a.a.a.a", "bababab", ".b.b.b.", "c.c.c.c"];
const VAGUE: &[&str] = &[".kk..kk..", "k..kk..kk"];
const ROSEAU: &[&str] = &["a...a..", "a.a.a..", "b.b.b.a", "b.b.b.b", "kk.kkk."];
const TOUFFE: &[&str] = &["a.b.a", ".bbb."];
const MAISON: &[&str] = &["....k....", "...krk...", "..krrsk..", ".krrrssk.", "krrrrsssk", ".kppppqk.", ".kpkppqk.", ".kpkppqk.", ".kkkkkkk."];
const EGLISE: &[&str] = &["...k.....", "..kkk....", "...k.....", "..kok....", ".koook...", ".kpkpk...", ".kpppkkk.", ".kpppoook", ".kpppoook", ".kpkppppk", ".kpkpkppk", ".kkkkkkkk"];
const REMPART: &[&str] = &["kkk.k.k.k.k.k.k.k.k.k.kkk", "kpkpkpkpkpkpkpkpkpkpkpkpk", "kpppppppppppkppppppppppqk", "kqqqqqqqqqqkkkqqqqqqqqqqk", "kpkpppqpppkkkkkpppqpppkqk", "kqqqqqqqqqkkkkkqqqqqqqqqk", "kkkkkkkkkkkkkkkkkkkkkkkkk"];
const VESTIGE: &[&str] = &["..kk.....", ".kpk..k..", ".kppk.kk.", ".kpqkkpk.", ".kpqkpqk.", "kkkkkkkkk"];
const VERRE: &[&str] = &["....k....", "...kak...", ".k.kbk.k.", "kakabckak", "kbkbbckbk", "kkkkkkkkk"];
const SOURCE: &[&str] = &["..kkkkk..", ".kaabbbk.", "kaabbbbck", ".kbbbbck.", "..kkkkk.."];
const PIERRES: &[&str] = &[".kk...kk.", "kpqk.kpqk", "kpqkkkpqk", "kpqkpqkqk", "kpqkpqkqk", "kkkkkkkkk"];
const CROIX: &[&str] = &["r...r", ".r.r.", "..r..", ".r.r.", "r...r"];
/// Le ruban du titre : son bout gauche, sa bande qui se répète, son bout droit.
const RUBAN: [&[&str]; 3] = [
    &["..........kkk", "kkkkkkkkkkkaa", "kcbbbbbbbkaab", ".kcbbbbbbkabb", "..kcbbbbbkabb", "...kcbbbbkabb", "..kcbbbbbkabb", ".kcbbbbbbkabb", "kcbbbbbbckabb", "kccccccckdabb", "kkkkkkkkkdkbb", "..........kkk"],
    &["k", "a", "b", "b", "b", "b", "b", "b", "b", "b", "c", "k"],
    &["kkk..........", "aakkkkkkkkkkk", "bcckbbbbbbbck", "bbckbbbbbbck.", "bbckbbbbbck..", "bbckbbbbck...", "bbckbbbbbck..", "bbckbbbbbbck.", "bbckcbbbbbbck", "bbcdkccccccck", "bckdkkkkkkkkk", "kkk.........."],
];
const EPINGLE: &[&str] = &["..kkkkk..", ".kaarrrk.", "kaarrrrsk", "karrrrrsk", "krrrrrssk", "krrrrrssk", ".krrrssk.", "..krrsk..", "..krrsk..", "...krk...", "...krk...", "....k...."];

struct Toile { l: i32, h: i32, points: Vec<u32>, pris: Vec<bool>, lettres: HashMap<char, police::Lettre> }

/// Une ligne de texte, là où on l'écrira.
struct Ligne { ou: (i32, i32), mots: String, encre: u32 }
/// Où poser un nom autour de ce qu'il nomme.
#[derive(Clone, Copy)]
enum Cote { Bas, Haut, Droite, Gauche }

impl Toile {
    fn mettre(&mut self, x: i32, y: i32, k: u32) { if x >= 0 && y >= 0 && x < self.l && y < self.h && self.points[(y * self.l + x) as usize] != 0 { self.points[(y * self.l + x) as usize] = 0xff00_0000 | k; } }
    fn teinter(&mut self, x: i32, y: i32, k: u32, a: f32) { if x >= 0 && y >= 0 && x < self.l && y < self.h { let p = self.points[(y * self.l + x) as usize]; if p != 0 { self.mettre(x, y, meler(p, k, a)); } } }
    /// Un dessin, posé par le milieu de son pied.
    fn tampon(&mut self, dessin: &[&str], (x, y): (i32, i32), encre: impl Fn(char) -> u32) {
        let (l, h) = (dessin[0].len() as i32, dessin.len() as i32);
        for (j, ligne) in dessin.iter().enumerate() { for (i, c) in ligne.chars().enumerate().filter(|x| x.1 != '.') { self.mettre(x - l / 2 + i as i32, y - h + 1 + j as i32, encre(c)); } }
    }
    fn prendre(&mut self, (x, y, l, h): (i32, i32, i32, i32)) { for j in y.max(0)..(y + h).min(self.h) { for i in x.max(0)..(x + l).min(self.l) { self.pris[(j * self.l + i) as usize] = true; } } }
    /// La part de ce rectangle déjà occupée, ou hors du parchemin.
    fn gene(&self, (x, y, l, h): (i32, i32, i32, i32)) -> i32 {
        let bord = |x: i32, y: i32| x < 17 || y < 17 || x >= self.l - 17 || y >= self.h - 17;
        (y..y + h).flat_map(|j| (x..x + l).map(move |i| (i, j))).filter(|&(i, j)| bord(i, j) || self.pris[(j * self.l + i) as usize]).count() as i32
    }
    fn long(&self, mots: &str) -> i32 { mots.chars().map(|c| self.lettres.get(&c).map_or(3, |l| l.large + 1)).sum::<i32>() - 1 }
    /// Une ligne de texte : son coin en haut à gauche. Un liseré de papier la détache de ce qu'elle couvre.
    fn ecrire(&mut self, mots: &str, (x, y): (i32, i32), encre: u32, lisere: bool) {
        let (mut ici, mut la) = (x, vec![]);
        for c in mots.chars() { if let Some(l) = self.lettres.get(&c) { la.extend(l.points.iter().map(|p| (ici + p.0, y + p.1))); ici += l.large + 1; } else { ici += 4; } }
        if lisere { for &(x, y) in &la { for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (1, -1), (-1, 1)] { self.mettre(x + dx, y + dy, PAPIER[1]); } } }
        for (x, y) in la { self.mettre(x, y, encre); }
    }
    /// Cherche où des mots gênent le moins autour d'un point qui prend cette place, et la leur garde : on les écrira à la fin, par-dessus les dessins.
    fn placer(&mut self, lignes: Vec<(String, u32)>, (x, y): (i32, i32), (rx, haut, bas): (i32, i32, i32), cotes: [Cote; 4]) -> Vec<Ligne> {
        let (l, h) = (lignes.iter().map(|m| self.long(&m.0)).max().unwrap_or(0), lignes.len() as i32 * LIGNE);
        let essais = cotes.iter().enumerate().flat_map(|(n, c)| (0..15).map(move |k| {
            // Le côté, le glissement le long de ce côté, l'écart : tout ce qui éloigne le nom de sa chose se paie.
            let (d, loin) = (k % 5 - 2, k / 5 * 6);
            let coin = match c { Cote::Bas => (x - l / 2 + d * l / 5, y + bas + loin), Cote::Haut => (x - l / 2 + d * l / 5, y - haut - h - loin), Cote::Droite => (x + rx + 2 + loin, y - haut / 2 - h / 2 + d * 4), Cote::Gauche => (x - rx - 2 - l - loin, y - haut / 2 - h / 2 + d * 4) };
            (coin, *c, n as i32 * 6 + d.abs() * 5 + loin * 3)
        }));
        let Some(((x, y), cote, _)) = essais.min_by_key(|e| self.gene((e.0.0, e.0.1, l, h)) + e.2) else { return vec![] };
        self.prendre((x - 1, y, l + 2, h));
        lignes.into_iter().enumerate().map(|(n, (mots, encre))| {
            let ecart = match cote { Cote::Droite => 0, Cote::Gauche => l - self.long(&mots), _ => (l - self.long(&mots)) / 2 };
            Ligne { ou: (x + ecart, y + n as i32 * LIGNE - 1), mots, encre }
        }).collect()
    }
    /// Une route au pinceau, un peu tremblée.
    fn route(&mut self, a: Vec2, z: Vec2, graine: i32, suivie: bool) {
        let (long, vers) = (a.distance(z), (z - a).normalize_or_zero());
        for k in 0..long as i32 {
            let v = a + vers * k as f32 + vers.perp() * ((bruit(k as f32, graine as f32 * 7.0, 14.0) - 0.5) * 5.0 * (k as f32 / long * std::f32::consts::PI).sin());
            let (x, y) = (v.x.round() as i32, v.y.round() as i32);
            self.pris_autour(x, y, 1);
            if suivie { for d in 0..2 { self.mettre(x, y + d, SANGUINE); } } else if k % 7 < 5 { self.mettre(x, y, PASSEE); self.teinter(x, y + 1, 0x8a6a44, 0.35); }
        }
    }
    fn pris_autour(&mut self, x: i32, y: i32, r: i32) { self.prendre((x - r, y - r, 2 * r + 1, 2 * r + 1)); }
    /// Un dessin de paysage, s'il ne couvre rien.
    fn semer(&mut self, dessin: &[&str], (x, y): (i32, i32), encre: impl Fn(char) -> u32) -> bool {
        let (l, h) = (dessin[0].len() as i32, dessin.len() as i32);
        let place = (x - l / 2, y - h + 1, l, h);
        let libre = self.gene(place) == 0;
        if libre { self.tampon(dessin, (x, y), encre); self.prendre(place); }
        libre
    }
    /// Le parchemin et son ombre sur ce qui est derrière.
    fn image(&self) -> Image {
        let (l, h) = (self.l + OMBRE, self.h + OMBRE);
        let point = |x: i32, y: i32| if x >= 0 && y >= 0 && x < self.l && y < self.h { self.points[(y * self.l + x) as usize] } else { 0 };
        let octets = (0..h).flat_map(|y| (0..l).map(move |x| (x, y))).flat_map(|(x, y)| match point(x, y) { 0 => [8, 5, 10, if point(x - OMBRE, y - OMBRE) != 0 { 130 } else { 0 }], k => [(k >> 16) as u8, (k >> 8) as u8, k as u8, 255] }).collect();
        let mut i = Image::new(Extent3d { width: l as u32, height: h as u32, depth_or_array_layers: 1 }, TextureDimension::D2, octets, TextureFormat::Rgba8UnormSrgb, default());
        i.sampler = ImageSampler::nearest();
        i
    }
}
const OMBRE: i32 = 5;
/// D'une ligne à l'autre, sur le parchemin.
const LIGNE: i32 = 9;

fn voies(k: u32) -> [f32; 3] { [(k >> 16 & 255) as f32, (k >> 8 & 255) as f32, (k & 255) as f32] }
fn meler(a: u32, b: u32, t: f32) -> u32 { let (a, b) = (voies(a), voies(b)); (0..3).fold(0, |s, n| s << 8 | (a[n] + (b[n] - a[n]) * t).round() as u32) }

/// Le papier : des taches pleines, un bord rongé, trois plis.
fn papier(l: i32, h: i32) -> Vec<u32> {
    (0..h).flat_map(|y| (0..l).map(move |x| (x, y))).map(|(x, y)| {
        let (u, v) = (x as f32, y as f32);
        let bord = x.min(y).min(l - 1 - x).min(h - 1 - y) as f32 + (bruit(u, v, 11.0) - 0.5) * 7.0 + (bruit(u + 90.0, v, 3.5) - 0.5) * 4.0;
        if bord < 1.0 { return 0; }
        if bord < 2.2 { return 0xff00_0000 | 0x4a2c18; }
        if bord < 4.0 { return 0xff00_0000 | 0x80552e; }
        let tache = bruit(u, v, 46.0) * 0.6 + bruit(u + 200.0, v + 50.0, 15.0) * 0.4 - (1.0 - bord / 26.0).max(0.0) * 0.42;
        let mut n = if tache > 0.56 { 0 } else if tache > 0.33 { 1 } else if tache > 0.17 { 2 } else if tache > 0.02 { 3 } else { 4 };
        // Les plis, et les fibres.
        let pli = |x: i32, a: i32, suite: f32| if bruit(suite, a as f32, 9.0) > 0.30 { match x - a { 0 => 1, 1 => -1, _ => 0 } } else { 0 };
        n += pli(x, l / 3, v) + pli(x, 2 * l / 3, v) + pli(y, h / 2, u);
        if sort(x / 3, y, 61) > 0.985 { n += 1; }
        0xff00_0000 | PAPIER[n.clamp(0, 4) as usize]
    }).collect()
}

/// Un double trait qui court au bord, noir et blanc par morceaux, comme sur les cartes de marine.
fn encadrer(t: &mut Toile) {
    let (l, h) = (t.l, t.h);
    let mut trait_ = |a: i32, long: i32, poser: &dyn Fn(i32, i32) -> (i32, i32)| for k in a..long - a { for d in 0..5 {
        let (x, y) = poser(k, 9 + d);
        let plein = d == 0 || d == 4 || (k - a) / 12 % 2 == 0;
        if plein { t.mettre(x, y, if d == 0 || d == 4 { ENCRE } else { PASSEE }); } else { t.mettre(x, y, PAPIER[0]); }
    } };
    trait_(9, l, &|k, d| (k, d));
    trait_(9, l, &|k, d| (k, h - 1 - d));
    trait_(9, h, &|k, d| (d, k));
    trait_(9, h, &|k, d| (l - 1 - d, k));
    for (x, y) in [(9, 9), (l - 14, 9), (9, h - 14), (l - 14, h - 14)] { for j in 0..5 { for i in 0..5 { let c: i32 = (i - 2i32).abs() + (j - 2i32).abs(); t.mettre(x + i, y + j, if i % 4 == 0 || j % 4 == 0 { ENCRE } else if c < 2 { SANGUINE } else { PAPIER[0] }); } } }
}

/// La rose des vents, dans le coin où il y a le moins à lire.
fn rose(t: &mut Toile) {
    const R: i32 = 21;
    let coins = [(t.l - 46, t.h - 46), (46, t.h - 46), (t.l - 46, 52), (46, 52)];
    let Some((x, y)) = coins.into_iter().min_by_key(|&(x, y)| t.gene((x - R, y - R - 10, 2 * R, 2 * R + 10))) else { return };
    if t.gene((x - R, y - R - 10, 2 * R, 2 * R + 10)) > 60 { return; }
    for j in -R..=R { for i in -R..=R {
        let (u, v) = (i as f32, j as f32);
        let r = u.hypot(v);
        if (r - 13.0).abs() < 0.5 || (r - 15.5).abs() < 0.5 { t.mettre(x + i, y + j, PASSEE); }
        // Quatre grandes branches, quatre petites derrière ; une moitié claire, une moitié sombre.
        let branche = |a: f32, b: f32, long: f32, large: f32| { let (p, q) = (a.abs().max(b.abs()), a.abs().min(b.abs())); q < (1.0 - p / long) * large && p < long };
        let (a, b) = ((u + v) * std::f32::consts::FRAC_1_SQRT_2, (v - u) * std::f32::consts::FRAC_1_SQRT_2);
        let sombre = |a: f32, b: f32| if a.abs() > b.abs() { (b > 0.0) == (a > 0.0) } else { (a < 0.0) == (b > 0.0) };
        if branche(u, v, R as f32, 4.6) { t.mettre(x + i, y + j, if sombre(u, v) { SANGUINE } else { 0xe9c987 }); } else if branche(a, b, 12.0, 3.6) { t.mettre(x + i, y + j, if sombre(a, b) { PASSEE } else { PAPIER[0] }); }
    } }
    let large = t.long("N");
    t.ecrire("N", (x - large / 2, y - R - 11), ENCRE, true);
    t.prendre((x - R - 2, y - R - 12, 2 * R + 4, 2 * R + 14));
}

/// Ce que nous croyons du pays, peint sur un parchemin de cette taille ; et l'endroit où nous sommes, si nous le savons.
fn peindre(b: &Bulle, f: &Formes, (l, h): (i32, i32), manette: bool) -> (Image, Option<(i32, i32)>) {
    let mut t = Toile { l, h, points: papier(l, h), pris: vec![false; (l * h) as usize], lettres: police::lettres().into_iter().collect() };
    let bornes = |v: fn(&Lieu) -> i32| (b.w.lieux.iter().map(v).min().unwrap_or(0) as f32, b.w.lieux.iter().map(v).max().unwrap_or(1) as f32);
    let ((x0, x1), (y0, y1)) = (bornes(|l| l.x), bornes(|l| l.y));
    let (mx, haut, bas) = (54.0, 58.0, 56.0);
    let pas = (l as f32 - 2.0 * mx) / (x1 - x0).max(1.0);
    let point = |(x, y): (i32, i32)| Vec2::new(mx + (x as f32 - x0) * pas, haut + (y as f32 - y0) / (y1 - y0).max(1.0) * (h as f32 - haut - bas));
    // Une erreur peut sortir du parchemin : on la ramène au bord.
    let dedans = |v: Vec2| v.clamp(Vec2::new(30.0, 46.0), Vec2::new(l as f32 - 30.0, h as f32 - 40.0));
    let ou = |l: usize| dedans(point(b.carte.get(&l).map_or((b.w.lieux[l].x, b.w.lieux[l].y), |r| (r.x, r.y))));
    let a = |v: Vec2| (v.x.round() as i32, v.y.round() as i32);
    encadrer(&mut t);

    // Le fleuve, plus large vers la mer, là où on l'a vu couler.
    let trace: Vec<Vec2> = b.w.trace_du_fleuve().into_iter().map(point).collect();
    let berges: Vec<Vec2> = b.carte.iter().filter(|x| x.1.vu).map(|x| ou(*x.0)).collect();
    let mut eaux = vec![];
    for (n, d) in trace.windows(3).enumerate() {
        // D'un milieu à l'autre, en coupant l'angle : un méandre n'a pas de coude.
        let (p, q, r) = (d[0].midpoint(d[1]), d[1], d[1].midpoint(d[2]));
        if !berges.iter().any(|x| x.distance(q) < l as f32 * 0.095) { continue; }
        let long = (p.distance(q) + q.distance(r)) * 1.5;
        for k in 0..long as i32 {
            let x = k as f32 / long;
            let v = p.lerp(q, x).lerp(q.lerp(r, x), x);
            if v.x > 15.0 && v.y > 15.0 && v.x < l as f32 - 16.0 && v.y < h as f32 - 16.0 { eaux.push((v, 1.6 + 2.6 * (n as f32 + x) / trace.len() as f32)); }
        }
    }
    let mut couler = |plus: f32, encre: &dyn Fn(i32, i32) -> u32| for &(v, r) in &eaux {
        let r = r + plus; for j in -(r.ceil() as i32)..=r.ceil() as i32 { for i in -(r.ceil() as i32)..=r.ceil() as i32 { let (x, y) = (v.x.round() as i32 + i, v.y.round() as i32 + j); if (i * i + j * j) as f32 <= r * r { t.mettre(x, y, encre(x, y)); if plus > 0.5 { t.pris_autour(x, y, 0); } } } }
    };
    couler(1.0, &|_, _| 0x4a6470);
    couler(0.0, &|x, y| if sort(x / 4, y, 71) > 0.90 { 0xb9d3c8 } else { 0x7fa9ad });

    // Les routes qu'on connaît, celle qu'on suit à la sanguine.
    for (n, &(x, y)) in b.chemins.iter().filter(|x| b.carte.contains_key(&x.0) && b.carte.contains_key(&x.1)).enumerate() {
        let suivie = b.hors.is_none() && b.route.is_some_and(|(p, q)| [(p, q), (b.w.au_dela(q, p), b.w.au_dela(p, q))].iter().any(|&r| r == (x, y) || r == (y, x)));
        t.route(ou(x), ou(y), n as i32, suivie);
    }

    // Les villages prennent leur place d'abord, puis leurs noms : ceux qu'on a vus, puis ceux dont on nous a parlé.
    let alors = |r: &Repere, e: Option<usize>| r.vu && e.is_some_and(|e| b.w.evts[e].date <= r.date);
    let mut villages: Vec<_> = b.carte.iter().map(|(&l, r)| (&b.w.lieux[l], l, *r, a(ou(l)))).collect();
    for (x, _, _, (u, v)) in &villages { t.prendre(if x.hameau.is_some() { (u - 5, v - 8, 11, 11) } else { (u - 13, v - 13, 27, 19) }); }
    let moi = if b.hors.is_some_and(|h| h.perdu) { None } else { Some(a(match (b.hors, b.route) { (Some(h), _) => dedans(point(centre(h.ou))), (_, Some((x, y))) => ou(x).midpoint(ou(y)), _ => ou(b.lieu) })) };
    if let Some((x, y)) = moi { t.prendre((x - 5, y - 24, 11, 14)); }
    let titre = moi.map_or("Tu ne sais plus où tu es".into(), |_| format!("Tu es ici : {}", b.endroit()));
    let mut mots = ruban(&mut t, titre, format!("La couleur dit à quelle maison était le village, la dernière fois.   {} : fermer", if manette { "B" } else { "M" }));
    villages.sort_by_key(|(x, _, r, _)| (!r.vu, x.hameau.is_some()));
    for (x, _, r, v) in &villages {
        let terrain = if alors(r, x.visage.bourg) { "bourg" } else { match x.terrain { Terrain::Plaine => "plaine", Terrain::Vallee => "vallée", Terrain::Cote => "côte", Terrain::Montagne => "montagne", Terrain::Foret => "forêt" } };
        let sous = if !r.vu { "on m'a dit".into() } else if (b.w.date - r.date) / 12 >= 2 { format!("vu en {}", an(r.date)) } else if x.hameau.is_some() { String::new() } else { terrain.into() };
        let mut lignes = vec![(if r.vu { x.nom.clone() } else { format!("{} ?", x.nom) }, if r.vu { ENCRE } else { CRAYON })];
        if !sous.is_empty() { lignes.push((sous, if r.vu { PASSEE } else { CRAYON })); }
        mots.append(&mut t.placer(lignes, *v, if x.hameau.is_some() { (6, 9, 3) } else { (14, 15, 6) }, [Cote::Bas, Cote::Haut, Cote::Droite, Cote::Gauche]));
    }

    // Les terres mortes, les ruines, les endroits qui ont un nom.
    let plume = chronique::export::Plume::new(&b.w);
    let mut perdus: Vec<(&[&str], (i32, i32), String, u32, [u32; 3])> = vec![];
    for (n, x) in b.w.friches.iter().enumerate().filter(|(_, x)| b.friches_vues.contains(&x.evt)) { perdus.push((VERRE, a(ou(x.entre.0).midpoint(ou(x.entre.1))), plume.texte(&b.w.nom_de_friche(n), false), ENCRE, [0x8fb8c8, 0x41607a, 0x1f2c44])); }
    for (n, r) in b.w.ruines.iter().enumerate().filter(|(_, r)| b.ruines_vues.contains(&r.evt)) {
        let (p, q) = (ou(r.entre.0), ou(r.entre.1));
        perdus.push((VESTIGE, a(dedans(p.midpoint(q) + (q - p).perp().normalize_or_zero() * 11.0)), plume.texte(&b.w.nom_de_ruine(n), false), if r.vide.is_some() { CRAYON } else { PASSEE }, [0; 3]));
    }
    for &o in &b.explores { if let Some(m) = b.w.trouvaille(o) {
        let (dessin, encres): (&[&str], _) = match m.quoi { Merveille::Source => (SOURCE, [0xb9d8d6, 0x6fa2ad, 0x477482]), Merveille::Arbre => (ARBRE, VERTS), _ => (PIERRES, [0; 3]) };
        perdus.push((dessin, a(dedans(point(centre(o)))), m.nom.clone(), PASSEE, encres));
    } }
    for p in &perdus { t.prendre((p.1.0 - 5, p.1.1 - 7, 11, 9)); }
    for p in &perdus { let lignes = couper(&t, &p.2).into_iter().map(|m| (m, p.3)).collect(); mots.append(&mut t.placer(lignes, p.1, (6, 8, 2), [Cote::Droite, Cote::Gauche, Cote::Bas, Cote::Haut])); }
    rose(&mut t);

    // La place des mots est gardée : on peint le pays autour, puis ce qu'on y a bâti, et l'on écrit en dernier.
    for &o in &b.explores { traverser(&mut t, a(dedans(point(centre(o)))), b.w.nature(o), o); }
    for (x, l, r, v) in &villages { if r.vu { entourer(&mut t, *v, x.terrain, *l as i32); } }
    for (dessin, v, _, _, encres) in &perdus { t.tampon(dessin, *v, |c| teinte(c, encres)); }
    villages.sort_by_key(|x| x.3.1);
    for (x, l, r, v) in &villages { batir(&mut t, *v, f.maisons[r.maitre].to_srgba(), r.vu, x.hameau.is_some(), alors(r, x.visage.bourg), alors(r, b.w.emmure(*l))); }
    for &o in b.pistes.iter().filter(|o| b.w.perdus.iter().any(|x| x.ou == **o && x.trouve.is_none())) { t.tampon(CROIX, a(dedans(point(centre(o)))), |_| SANGUINE); }
    // Un trait de sanguine, autour de l'endroit où l'on est.
    if let Some((x, y)) = moi { for k in 6..146 {
        let (w, r) = (k as f32 / 150.0 * std::f32::consts::TAU - 1.2, 1.0 + k as f32 * 0.0006);
        let (i, j) = ((w.cos() * 20.0 * r).round() as i32, (w.sin() * 14.0 * r).round() as i32 - 3);
        for d in 0..1 + (k % 5 != 0) as i32 { t.mettre(x + i, y + j + d, SANGUINE); }
    } }
    for m in &mots { t.ecrire(&m.mots, m.ou, m.encre, m.encre != CREME); }
    (t.image(), moi)
}
const VERTS: [u32; 3] = [0xaab56c, 0x85954e, 0x60713a];
const CREME: u32 = 0xfaeecb;

fn teinte(c: char, encres: &[u32; 3]) -> u32 { match c { 'a' => encres[0], 'b' => encres[1], 'c' => encres[2], 'd' => 0x9a7a58, 'w' => 0xf6f1e4, 'p' => 0xcfc3ae, 'q' => 0x9f917d, _ => ENCRE } }

/// Des mots trop longs pour une ligne en font deux ou trois.
fn couper(t: &Toile, mots: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for m in mots.split(' ') { match v.last_mut() { Some(l) if t.long(l) + 4 + t.long(m) < 76 => { l.push(' '); l.push_str(m); } _ => v.push(m.into()) } }
    v
}

/// Le titre sur son ruban, et la légende au pied de la carte.
fn ruban(t: &mut Toile, titre: String, legende: String) -> Vec<Ligne> {
    let encre = |c: char| match c { 'a' => 0xd2684e, 'b' => 0xb23a2d, 'c' => 0x8a2620, 'd' => 0x5e1714, _ => 0x3a0f0e };
    let (large, y) = (t.long(&titre) + 12, 20);
    let x = (t.l - large) / 2;
    let h = RUBAN[1].len() as i32;
    for k in 0..large { t.tampon(RUBAN[1], (x + k, y + h - 1), encre); }
    t.tampon(RUBAN[0], (x - 7, y + h - 1), encre);
    t.tampon(RUBAN[2], (x + large + 6, y + h - 1), encre);
    t.prendre((x - 15, y - 1, large + 30, h + 3));
    let bas = ((t.l - t.long(&legende)) / 2, t.h - 28);
    t.prendre((bas.0 - 2, bas.1, t.long(&legende) + 4, 11));
    vec![Ligne { ou: (x + 6, y), mots: titre, encre: CREME }, Ligne { ou: bas, mots: legende, encre: PASSEE }]
}

/// Un carré de pays qu'on a traversé hors des routes : ses arbres, ses joncs, ses dents.
fn traverser(t: &mut Toile, (x, y): (i32, i32), n: Nature, o: (i32, i32)) {
    let mut faits = 0;
    for k in 0..18 {
        let v = (x + ((sort(o.0, o.1, k) - 0.5) * 34.0) as i32, y + ((sort(o.0, o.1, k + 40) - 0.5) * 26.0) as i32);
        faits += match n {
            Nature::Bois => if k % 3 == 0 { t.semer(SAPIN, v, |c| teinte(c, &[0x8fa068, 0x6a7f4c, 0x4b5f3a])) } else { t.semer(ARBRE, v, |c| teinte(c, &VERTS)) },
            Nature::Marais => if k % 3 == 0 { t.semer(VAGUE, v, |_| 0x6a98a2) } else { t.semer(ROSEAU, v, |c| if c == 'k' { 0x6a98a2 } else { teinte(c, &[0xa08a48, 0x7d8247, 0]) }) },
            Nature::Col => t.semer(PIC, v, |c| teinte(c, &[0xdfcda8, 0xc3a87e, 0])),
            Nature::Lande => t.semer(TOUFFE, v, |c| teinte(c, &[0xb79a4c, 0x94803e, 0])),
        } as i32;
        if faits > 6 { return; }
    }
}

/// Le pays d'un village qu'on a vu : ses monts, ses bois, ses blés, là où il reste de la place.
fn entourer(t: &mut Toile, (x, y): (i32, i32), terrain: Terrain, l: i32) {
    let mut faits = 0;
    for k in 0..60 {
        let (a, r) = (sort(l, k, 1) * std::f32::consts::TAU, 0.75 + sort(l, k, 2) * 0.75);
        let v = (x + (a.cos() * 31.0 * r) as i32, y + (a.sin() * 24.0 * r) as i32);
        let blond = [0xe0b84e, 0xbf9236, 0x8f6d2c];
        faits += match terrain {
            Terrain::Montagne => if k % 3 < 2 { t.semer(MONT, v, |c| teinte(c, &[0xe2d2ae, 0xc6ac82, 0x6f553d])) } else { t.semer(PIC, v, |c| teinte(c, &[0xdfcda8, 0xc3a87e, 0])) },
            Terrain::Foret => if k % 2 == 0 { t.semer(SAPIN, v, |c| teinte(c, &[0x8fa068, 0x6a7f4c, 0x4b5f3a])) } else { t.semer(ARBRE, v, |c| teinte(c, &VERTS)) },
            Terrain::Cote => t.semer(VAGUE, v, |_| 0x6a98a2),
            Terrain::Vallee => if k % 4 < 3 { t.semer(COLLINE, v, |c| teinte(c, &[0xc3c587, 0xa3aa67, 0x828c50])) } else { t.semer(ARBRE, v, |c| teinte(c, &VERTS)) },
            Terrain::Plaine => if k % 5 < 4 { t.semer(EPIS, v, |c| teinte(c, &blond)) } else { t.semer(ARBRE, v, |c| teinte(c, &VERTS)) },
        } as i32;
        if faits > match terrain { Terrain::Foret => 12, Terrain::Montagne | Terrain::Vallee => 6, _ => 8 } { return; }
    }
}

/// Un village, aux couleurs de qui le tenait la dernière fois. Au crayon, celui qu'on n'a pas vu.
fn batir(t: &mut Toile, (x, y): (i32, i32), toit: Srgba, vu: bool, hameau: bool, bourg: bool, mure: bool) {
    let k = toit.to_u8_array().iter().take(3).fold(0u32, |s, v| s << 8 | *v as u32);
    let encre = move |c: char| match (c, vu) {
        ('r', true) => meler(k, 0xfff2d0, 0.22), ('s', true) => meler(k, 0x2a1420, 0.30), ('p', true) => 0xf4e8ca, ('q', true) => 0xc9ae84, ('o', true) => 0x74879c, ('k', true) => ENCRE,
        ('r', _) => meler(k, PAPIER[1], 0.55), ('s', _) => meler(k, PAPIER[2], 0.62), ('p', _) => PAPIER[0], ('q', _) => PAPIER[2], ('o', _) => PAPIER[3], _ => CRAYON,
    };
    let places: &[(i32, i32)] = if hameau { &[(0, 2)] } else if bourg { &[(-10, 0), (10, 0), (-5, 4), (6, 5)] } else { &[(1, -3), (-7, 2), (7, 3)] };
    if bourg { t.tampon(EGLISE, (x + 1, y - 3), encre); }
    for (i, j) in places { t.tampon(MAISON, (x + i, y + j), encre); }
    if mure { t.tampon(REMPART, (x, y + 9), |c| if c == 'k' { ENCRE } else if c == 'p' { 0xc6bdb0 } else { 0x9b9186 }); }
}

/// L'épingle qui montre où l'on est, et à quelle hauteur elle se plante.
#[derive(Component)]
pub struct Epingle(i32);

/// La carte s'ouvre : à la place de ses ronds, le parchemin.
pub fn etaler(mut c: Commands, p: Res<Partie>, f: Res<Formes>, manette: Res<Manette>, fenetre: Single<&Window, With<PrimaryWindow>>, mut images: ResMut<Assets<Image>>, neuves: Query<Entity, Added<Carte>>) {
    for e in &neuves {
        let vue = (fenetre.physical_size().as_vec2() / super::gros(&fenetre)).as_ivec2();
        let taille = ((vue.x - 30).clamp(300, 660), (vue.y - 24).clamp(220, 420));
        let (carte, moi) = peindre(&p.b, &f, taille, manette.active);
        let poser = |i: Handle<Image>, l: i32, h: i32| (ImageNode { image: i, image_mode: NodeImageMode::Stretch, visual_box: VisualBox::BorderBox, ..default() }, Node { width: px(l as f32 * PIXEL), height: px(h as f32 * PIXEL), flex_shrink: 0.0, ..default() });
        let (carte, epingle) = (images.add(carte), images.add(super::interface::tirer(EPINGLE, 1)));
        c.entity(e).despawn_related::<Children>().insert(BackgroundColor(Color::srgba(0.02, 0.01, 0.03, 0.55))).with_children(|c| {
            c.spawn(poser(carte, taille.0 + OMBRE, taille.1 + OMBRE)).with_children(|c| if let Some((x, y)) = moi {
                let (i, n) = poser(epingle, 9, 12);
                c.spawn((Epingle(y - 22), i, Node { position_type: PositionType::Absolute, left: px((x - 4) as f32 * PIXEL), ..n }));
            });
        });
    }
}
/// Elle sautille, d'un pixel à la fois.
pub fn sautiller(temps: Res<Time>, mut epingles: Query<(&Epingle, &mut Node)>) { for (e, mut n) in &mut epingles { let y = px((e.0 - ((temps.elapsed_secs() * 4.0).sin().abs() * 4.0).round() as i32) as f32 * PIXEL); if n.top != y { n.top = y; } } }

#[cfg(test)]
mod tests {
    use super::*;
    use chronique::bulle::partie::Depart;

    #[test]
    fn les_dessins_sont_droits() {
        for d in [ARBRE, SAPIN, MONT, PIC, COLLINE, EPIS, VAGUE, ROSEAU, TOUFFE, MAISON, EGLISE, REMPART, VESTIGE, VERRE, SOURCE, PIERRES, CROIX, EPINGLE].into_iter().chain(RUBAN) { assert!(d.iter().all(|l| l.len() == d[0].len()), "{d:?}"); }
    }

    /// Deux noms de village ne se couvrent pas, même quand on connaît tout le pays.
    #[test]
    fn les_noms_s_evitent() {
        let b = Bulle::new(Depart::monde(1, 1), 0);
        let mut t = Toile { l: 640, h: 400, points: papier(640, 400), pris: vec![false; 640 * 400], lettres: police::lettres().into_iter().collect() };
        let mut places: Vec<Ligne> = vec![];
        for l in &b.w.lieux { places.append(&mut t.placer(vec![(l.nom.clone(), ENCRE)], (60 + l.x * 520 / 1000, 60 + l.y * 280 / 700), (14, 15, 6), [Cote::Bas, Cote::Haut, Cote::Droite, Cote::Gauche])); }
        let cadre = |m: &Ligne| (m.ou.0, m.ou.1, m.ou.0 + t.long(&m.mots), m.ou.1 + LIGNE);
        for (n, a) in places.iter().enumerate() { for b in &places[..n] { let (p, q) = (cadre(a), cadre(b)); assert!(p.2 <= q.0 || q.2 <= p.0 || p.3 <= q.1 || q.3 <= p.1, "{} couvre {}", a.mots, b.mots); } }
    }
}
