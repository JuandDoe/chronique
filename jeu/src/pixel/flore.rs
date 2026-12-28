//! Ce qui pousse, et les pierres au milieu : chaque arbre a son essence, chaque mois sa couleur.
//!
//! On ne modèle que les masses, boule par boule et rang par rang. Les feuilles, les aiguilles et les épis sont peints par `matiere.wesl`, pixel par pixel.

use super::{decor::lieu, glaise::*, merveilles, ouvrages, partager, saison::Saison, terre::{self, bruit}};
use crate::mer;
use bevy::prelude::*;
use chronique::{bulle::plan::*, modele::Terrain};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq)]
enum Essence { Chene, Bouleau, Fruitier, Saule, Sapin, Mort }

/// Les essences vont par bosquets : le sapin monte avec la montagne, le saule suit l'eau, le fruitier reste près des maisons.
fn essence(plan: &Plan, terrain: Terrain, x: i32, y: i32, desert: bool) -> Essence {
    let (s, bosquet) = (sort(x, y, 40), bruit(x as f32, y as f32, 13.0) * 0.72 + sort(x, y, 41) * 0.28);
    if desert && s > 0.45 { return Essence::Mort; }
    let pres = |r: i32, f: &dyn Fn(Case) -> bool| (-r..=r).any(|j| (-r..=r).any(|i| f((x + i, y + j))));
    if s > 0.35 && pres(3, &|c| plan.sol(c) == Sol::Eau) { return Essence::Saule; }
    let sapins = match terrain { Terrain::Montagne => 0.72, Terrain::Foret => 0.47, Terrain::Vallee => 0.34, _ => 0.26 };
    if bosquet < sapins { return Essence::Sapin; }
    if s > 0.30 && terrain != Terrain::Montagne && pres(5, &|c| plan.dans(c).is_some()) { return Essence::Fruitier; }
    if bosquet > 0.66 { Essence::Bouleau } else { Essence::Chene }
}

/// Cet arbre n'a pas de feuilles à perdre : un sapin, un mort, ou l'hiver est passé.
pub fn nu(plan: &Plan, terrain: Terrain, (x, y): Case, saison: Saison, desert: bool) -> bool {
    let e = essence(plan, terrain, x, y, desert);
    saison.neige || matches!(e, Essence::Sapin | Essence::Mort) || feuillage(e, saison.mois, 0.5).is_none()
}

/// La couleur des feuilles ce mois-ci, et si l'arbre en est plein. Rien : il est nu.
fn feuillage(e: Essence, m: i32, s: f32) -> Option<(Teinte, bool)> {
    let v = |c: [u32; 3], plein: bool| Some((rvb(c[((s * 3.0) as usize).min(2)]), plein));
    match (e, m) {
        (Essence::Sapin, _) => v([0x35604a, 0x2f5645, 0x3d6849], true),
        (Essence::Mort, _) => None,
        (Essence::Fruitier, 3) => v([0xf0d3da, 0xf3e6e2, 0xe9bccb], true),
        (Essence::Fruitier, 4..=8) => v([0x6d9440, 0x628a3c, 0x7a9d47], true),
        (Essence::Fruitier, 9) => v([0xc09a3e, 0xb57a34, 0xa8953e], true),
        (Essence::Bouleau, 3) => v([0xa3bd60, 0x99b658, 0xadc46a], true), (Essence::Bouleau, 4..=7) => v([0x7fa24a, 0x769a46, 0x8aab52], true),
        (Essence::Bouleau, 8) => v([0xa9a448, 0x8fa04a, 0xbba94c], true), (Essence::Bouleau, 9) => v([0xe0b440, 0xd9a43a, 0xe6c257], true),
        (Essence::Saule, 2 | 3) => v([0xadc268, 0xa5bb60, 0xb4c672], true), (Essence::Saule, 4..=8) => v([0x8ba85a, 0x819e54, 0x94b060], true), (Essence::Saule, 9 | 10) => v([0xc9b450, 0xbda24a, 0xd2bd5c], true),
        (Essence::Chene, 3) => v([0x96ab50, 0x8aa24a, 0xa0b258], false), (Essence::Chene, 4) => v([0x6f9540, 0x668c3c, 0x7a9e46], true), (Essence::Chene, 5..=7) => v([0x54803a, 0x4b7636, 0x5e8a3e], true),
        (Essence::Chene, 8) => v([0x7d8a3c, 0x5e823a, 0x97893c], true), (Essence::Chene, 9) => v([0xc8802e, 0xb0592a, 0xd09a38], true), (Essence::Chene, 10) => v([0x96592c, 0x86502c, 0xa36a32], false),
        _ => None,
    }
}

/// Une branche, puis celles qui en partent.
fn branche(g: &mut Glaise, p: Vec3, vers: Vec3, l: f32, r: f32, reste: i32, c: Teinte, graine: i32) {
    g.sous(p, Quat::from_rotation_arc(Vec3::Y, vers), |g| g.fut(Vec3::ZERO, r, r * 0.62, l, 5, c));
    if reste == 0 { return; }
    let bout = p + vers * l;
    let n = if reste > 1 { 3 } else { 2 };
    for k in 0..n {
        let s = |i: i32| sort(graine, k * 7 + i, reste + 50);
        let a = (k as f32 + s(1)) / n as f32 * TAU + graine as f32;
        let d = (vers * 1.15 + Vec3::new(a.sin(), 0.30 + 0.35 * s(2), a.cos()) * 0.85).normalize();
        let part = 0.62 + 0.38 * s(3);
        branche(g, p + vers * l * part, d, l * (0.62 + 0.22 * s(4)), r * 0.58, reste - 1, c, graine * 3 + k + 1);
    }
    branche(g, bout, (vers + Vec3::Y * 0.2).normalize(), l * 0.6, r * 0.55, reste - 1, c, graine * 5 + 2);
}

fn arbre(g: &mut Glaise, e: Essence, base: Vec3, saison: Saison, graine: i32, grandeur: f32) {
    let s = |k: i32| sort(graine, k, 42);
    let k = (0.88 + 0.30 * s(3)) * grandeur;
    if e == Essence::Sapin { return sapin(g, base, k, graine); }
    let ecorce = match e { Essence::Bouleau => rvb(0xcac3b6), Essence::Saule => rvb(0x6a5a44), Essence::Mort => rvb(0x5a4f4c), Essence::Fruitier => rvb(0x6d5243), _ => rvb(0x5f4634) };
    let h = match e { Essence::Bouleau => 2.9, Essence::Fruitier => 1.35, Essence::Saule => 1.9, _ => 2.0 } * k;
    let r = match e { Essence::Bouleau => 0.15, Essence::Fruitier => 0.17, _ => 0.27 } * k;
    let feuilles = feuillage(e, saison.mois, s(5)).filter(|_| !(saison.neige && e != Essence::Sapin));
    g.sous(base, Quat::from_rotation_y(s(4) * TAU), |g| {
        // Le tronc, et trois racines qui s'écartent.
        g.en(Peau::Ecorce).fut(Vec3::ZERO, r * 1.25, r * 0.80, h, 7, ecorce);
        if e == Essence::Bouleau { for j in 0..6 { let a = j as f32 * 2.4; g.boite(Vec3::new(a.sin() * r, 0.3 + 0.42 * j as f32 * k, a.cos() * r), Vec3::new(0.14, 0.07, 0.14), rvb(0x3a3436)); } }
        else { for j in 0..3 { let a = j as f32 * 2.1 + s(6); g.sous(Vec3::new(a.sin() * r, 0.02, a.cos() * r), Quat::from_rotation_y(a) * Quat::from_rotation_x(1.05), |g| g.fut(Vec3::ZERO, r * 0.5, r * 0.15, r * 1.9, 5, eclairer(ecorce, 0.84))); } }
        let plein = feuilles.is_some_and(|f| f.1);
        if !plein {
            // Nu, ou presque : on voit toute la charpente. Entre des feuilles, elle est au jour : noire, elle ferait des taches.
            let ecorce = if feuilles.is_some() { eclairer(ecorce, 1.45) } else { ecorce };
            let n = if e == Essence::Bouleau { 5 } else { 4 };
            for j in 0..n { let a = (j as f32 + s(10 + j)) / n as f32 * TAU; let d = Vec3::new(a.sin(), 0.80 + 0.5 * s(20 + j), a.cos()).normalize(); branche(g, Vec3::Y * h * (0.72 + 0.28 * s(30 + j)), d, 0.86 * k, r * 0.52, 2, ecorce, graine + j * 11); }
            branche(g, Vec3::Y * h * 0.95, Vec3::Y, 0.9 * k, r * 0.6, 2, ecorce, graine + 77);
        } else {
            // Sous les feuilles, quatre grosses branches : on ne les voit que par une trouée.
            for j in 0..4 { let a = (j as f32 + s(10 + j)) / 4.0 * TAU; branche(g, Vec3::Y * h * 0.94, Vec3::new(a.sin(), 0.85 + 0.6 * s(20 + j), a.cos()).normalize(), 0.95 * k, r * 0.50, 0, ecorce, graine + j); }
        }
        let Some((c, _)) = feuilles else { return };
        g.en(if plein { Peau::Feuillage } else { Peau::Clairseme });
        // Le haut de l'arbre est au soleil, le bas dans l'ombre du haut.
        let mut touffes = vec![];
        let mut touffe = |m: Vec3, r: f32, y: f32| { touffes.push((m, Vec3::new(r, r * y, r))); g.boule(m, Vec3::new(r, r * y, r), avec(eclairer(c, 0.70 + 0.36 * ((m.y - h) / (1.45 * k)).clamp(0.0, 1.0)), 0.95)); };
        match e {
            // Un fuseau : étroit au pied, plein au milieu, léger à la cime.
            Essence::Bouleau => for j in 0..11 { let (a, t) = (j as f32 * 2.4 + s(7), j as f32 / 10.0); let p = (PI * (0.16 + 0.78 * t)).sin(); touffe(Vec3::new(a.sin() * 0.56 * p * k, h * 0.62 + 2.9 * t * k, a.cos() * 0.56 * p * k), (0.30 + 0.44 * p) * k, 0.90); },
            Essence::Saule => { touffe(Vec3::Y * (h + 0.9 * k), 1.25 * k, 0.72); for j in 0..8 { let a = j as f32 / 8.0 * TAU + s(7); touffe(Vec3::new(a.sin() * 1.15 * k, h + (0.10 - 0.35 * s(50 + j)) * k, a.cos() * 1.15 * k), 0.58 * k, 1.75); } }
            _ => {
                let large = if e == Essence::Fruitier { 0.72 } else { 1.0 };
                for j in 0..6 {
                    let a = j as f32 / 6.0 * TAU + s(7);
                    let r = (0.92 + 0.26 * s(60 + j)) * k * large;
                    touffe(Vec3::new(a.sin() * 0.95 * k * large, h + (0.55 + 0.55 * s(70 + j)) * k * large, a.cos() * 0.95 * k * large), r, 0.86);
                }
                touffe(Vec3::Y * (h + 1.45 * k * large), 1.22 * k * large, 0.88);
                // Quelques branches dépassent : une couronne n'est jamais ronde.
                for j in 0..5 { let a = j as f32 * 2.4 + 9.0 * s(8); let d = (1.36 + 0.26 * s(80 + j)) * k * large; touffe(Vec3::new(a.sin() * d, h + (0.30 + 1.4 * s(85 + j)) * k * large, a.cos() * d), (0.60 + 0.20 * s(90 + j)) * k * large, 0.80); }
            }
        }
        g.en(Peau::Unie);
        // Les pommes de la fin de l'été : à fleur de feuilles, et quelques-unes déjà dans l'herbe.
        if e == Essence::Fruitier && matches!(saison.mois, 7 | 8) {
            let pomme = |j: i32| if s(110 + j) > 0.3 { rvb(0xc23a2a) } else { rvb(0xe0a83c) };
            for j in 0..30 {
                let (m, r) = touffes[j as usize % touffes.len()];
                let (a, t) = (j as f32 * 2.4 + s(7), 0.72 * s(90 + j) - 0.18);
                let v = m + Vec3::new(a.sin() * (1.0 - t * t).sqrt(), t, a.cos() * (1.0 - t * t).sqrt()) * r * 0.98;
                // Pas celles que la touffe d'à côté cache.
                if touffes.iter().all(|(m, r)| ((v - *m) / *r).length() > 0.95) { g.boule(v, Vec3::splat(0.095), avec(pomme(j), 0.95)); }
            }
            if saison.mois == 8 { for j in 0..5 { let (a, d) = (j as f32 * 2.4 + s(8), 0.5 + 1.1 * s(140 + j)); g.boule(Vec3::new(a.sin() * d, 0.07, a.cos() * d), Vec3::splat(0.085), pomme(j + 30)); } }
        }
    });
}

/// Des jupes d'aiguilles, l'une sur l'autre ; `matiere.wesl` en déchire le bord.
pub fn sapin(g: &mut Glaise, base: Vec3, k: f32, graine: i32) {
    let s = |i: i32| sort(graine, i, 43);
    let c = feuillage(Essence::Sapin, 0, s(1)).map_or(Teinte::default(), |f| f.0);
    let (h, large) = ((4.6 + 2.2 * s(2)) * k, (1.35 + 0.35 * s(3)) * k);
    g.en(Peau::Ecorce).fut(base, 0.22 * k, 0.14 * k, 1.3 * k, 6, rvb(0x553c2e));
    let n = 6;
    for j in 0..n {
        let t = j as f32 / n as f32;
        let (bas, r) = (0.62 * k + (h - 0.9 * k) * t, large * (1.0 - t).powf(0.86) + 0.10);
        let haut = (h - 0.9 * k) / n as f32 * 1.95;
        let pied = base + Vec3::new((s(10 + j) - 0.5) * 0.10, bas, (s(20 + j) - 0.5) * 0.10);
        g.en(Peau::Sapin).pente = (pied, Vec3::Y);
        g.fut(pied, r, r * 0.12, haut, 9, avec(eclairer(c, 0.90 + 0.05 * j as f32), 0.97));
    }
    g.en(Peau::Unie);
}

/// Un chêne de plusieurs siècles : un fût noueux et creux, des branches grosses comme des arbres, et des masses de feuilles entre lesquelles passe le jour.
pub fn grand_chene() -> Glaise {
    let (mut g, ecorce, s) = (Glaise::default(), rvb(0x674738), |k: i32| sort(7, k, 168));
    g.en(Peau::Ecorce);
    for (x, y, r0, r1, h) in [(0.0, 0.0, 1.12, 0.74, 0.62), (0.0, 0.62, 0.74, 0.60, 1.30), (0.05, 1.92, 0.60, 0.78, 0.95)] { g.fut(Vec3::new(x, y, 0.0), r0, r1, h, 12, ecorce); }
    for k in 0..9 { let a = k as f32 / 9.0 * TAU + 0.5 * s(k); g.sous(Vec3::new(a.sin() * 0.80, 0.14, a.cos() * 0.80), Quat::from_rotation_y(a) * Quat::from_rotation_x(1.32), |g| g.fut(Vec3::ZERO, 0.28, 0.05, 1.0 + 0.9 * s(k + 10), 6, eclairer(ecorce, 0.88 + 0.16 * s(k + 20)))); }
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU + 0.6 * s(k + 30);
        g.sous(Vec3::new(a.sin() * 0.3, 2.25 + 0.4 * s(k + 40), a.cos() * 0.3), Quat::from_rotation_y(a) * Quat::from_rotation_x(0.95 + 0.25 * s(k + 50)), |g| {
            g.fut(Vec3::ZERO, 0.34, 0.20, 1.9, 7, ecorce); g.sous(Vec3::Y * 1.85, Quat::from_rotation_x(-0.45), |g| g.fut(Vec3::ZERO, 0.20, 0.09, 1.5, 6, ecorce));
        });
    }
    g.en(Peau::Unie);
    // Le creux, de la mousse au pied, des champignons sur le flanc.
    g.dessin(Vec3::new(0.10, 0.95, 0.73), (7, 12), |i, j| { let d = ((i as f32 - 3.0) / 3.6).hypot((j as f32 - 5.5) / 6.2) + 0.15 * sort(i, j, 169); if d < 0.74 { Some(rvb(0x111019)) } else if d < 1.02 { Some(rvb(0x321e1b)) } else { None } });
    g.dessin(Vec3::new(-0.05, 0.0, 1.13), (30, 13), |i, j| (sort(i / 2, j, 170) * 0.5 + bruit(i as f32, j as f32, 5.0) * 0.8 > 0.40 + 0.045 * (12 - j) as f32 + ((i - 15).abs() as f32 / 40.0)).then(|| [rvb(0x446235), rvb(0x6a8143)][(sort(i, j, 171) > 0.6) as usize]));
    for (x, y, l) in [(-0.62, 0.86, 0.34), (-0.56, 1.06, 0.26), (0.64, 0.72, 0.30)] { g.boite(Vec3::new(x, y, 0.42), Vec3::new(l, 0.07, 0.30), rvb(0xcbaf8c)); g.boite(Vec3::new(x, y - 0.06, 0.40), Vec3::new(l * 0.8, 0.06, 0.24), rvb(0x8d6850)); }
    // Trois étages de feuillage, du plus sombre au plus clair.
    let mut touffe = |m: Vec3, r: f32, k: f32, n: i32| g.en(Peau::Feuillage).boule(m, Vec3::new(r, r * 0.80, r), avec(eclairer([rvb(0x4f7a36), rvb(0x5a8a3c), rvb(0x47703a)][(s(n) * 2.99) as usize], k), 0.96));
    // Devant, elles s'écartent : on doit voir le fût.
    for k in 0..13 { let a = k as f32 / 13.0 * TAU + 0.5 * s(k + 60); let (d, devant) = (3.0 + 0.8 * s(k + 70), a.cos().max(0.0)); touffe(Vec3::new(a.sin() * d, 3.7 + 0.8 * s(k + 80) + 1.35 * devant, a.cos() * d * (0.94 - 0.36 * devant)), 0.78 + 0.62 * s(k + 90), 0.76, k + 100); }
    for k in 0..11 { let a = k as f32 / 11.0 * TAU + 0.3 + 0.5 * s(k + 110); let d = 1.9 + 0.75 * s(k + 120); touffe(Vec3::new(a.sin() * d, 5.3 + 0.7 * s(k + 130), a.cos() * d * 0.80), 0.80 + 0.56 * s(k + 140), 0.96, k + 150); }
    for (k, (x, y, z, r)) in [(-1.05, 6.5, 0.05, 1.10), (0.95, 6.65, 0.25, 0.98), (0.0, 7.0, -0.70, 1.15), (0.15, 6.35, 0.9, 0.88), (-0.35, 7.35, 0.0, 0.70)].into_iter().enumerate() { touffe(Vec3::new(x, y, z), r, 1.14, k as i32 + 170); }
    g
}

/// Un bloc tombé là : des faces franches, de la mousse au dos.
pub fn roche(g: &mut Glaise, m: Vec3, r: f32, graine: i32, mousse: bool, teinte: Option<Teinte>) {
    const L: i32 = 7;
    let v = |i: i32, j: i32| {
        let (i, s) = (i.rem_euclid(L), sort(graine + i.rem_euclid(L), j, 44));
        let (large, haut) = [(1.10, -0.12), (1.02, 0.42), (0.62, 0.84), (0.0, 0.98)][j as usize];
        let a = (i as f32 + 0.5 * (j % 2) as f32 + 0.35 * s) / L as f32 * TAU;
        m + Vec3::new(a.sin() * large * (0.82 + 0.30 * s), haut * (0.90 + 0.22 * s), a.cos() * large * (0.82 + 0.30 * s)) * r
    };
    let gris = teinte.unwrap_or(rvb([0x8a857f, 0x7f7c80, 0x928878][(sort(graine, 9, 44) * 2.99) as usize]));
    // Sans mousse, la pente ne monte pas : `matiere.wesl` n'y peint que la pierre.
    g.en(Peau::Roc).pente = (m, if mousse { Vec3::Y / r } else { Vec3::ZERO });
    for j in 0..3 { for i in 0..L {
        for t in [[v(i, j), v(i + 1, j), v(i + 1, j + 1)], [v(i, j), v(i + 1, j + 1), v(i, j + 1)]] {
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            if n.length_squared() < 1e-6 { continue; }
            g.tri(t[0], t[1], t[2], eclairer(gris, 0.90 + 0.18 * sort(graine + i, j, 46)));
        }
    } }
    g.en(Peau::Unie);
}

/// Une touffe d'herbe haute : cinq brins qui s'ouvrent et que le vent couche.
pub fn touffe(g: &mut Glaise, p: Vec3, h: f32, [pied, milieu, bout]: [Teinte; 3], graine: i32) {
    for k in 0..5 {
        let s = sort(graine, k, 47);
        let (x, penche) = ((k as f32 - 2.0) * 0.085, (k as f32 - 2.0) * 0.10 + (s - 0.5) * 0.10);
        let (a, b) = (p + Vec3::new(x - 0.05, 0.0, 0.02 * k as f32), p + Vec3::new(x + 0.05, 0.0, 0.02 * k as f32));
        g.feuille(a, b, p + Vec3::new(x + penche, h * (0.70 + 0.45 * s), 0.0), Vec3::Y, [pied, pied, avec(if s > 0.5 { bout } else { milieu }, 0.90)]);
    }
}
/// Une jupe de chaume, d'un rayon en bas à l'autre en haut, `taille` fois plus large et profonde : des mèches de deux pixels côte à côte, chacune son ton. Le haut est à l'ombre de la jupe du dessus ; le bout pend d'un à trois pixels, tout droit : le jour s'y prend, la neige non.
pub fn jupe(g: &mut Glaise, ou: Vec3, taille: Vec2, (y0, r0): (f32, f32), (y1, r1): (f32, f32), c: Teinte, n: i32) {
    let moyen = (taille.x + taille.y) / 2.0;
    let nb = (TAU * r0 * moyen / (2.0 * PX)).round();
    let v = |k: i32, r: f32, y: f32| { let a = k as f32 / nb * TAU; ou + Vec3::new(a.sin() * r * taille.x, y, a.cos() * r * taille.y) };
    for k in 0..nb as i32 {
        let ton = eclairer(c, [0.80, 0.92, 1.0, 1.0, 1.14][(sort(k, n, 92) * 4.99) as usize]);
        let (haut, bas, bout) = (eclairer(ton, 0.46), eclairer(ton, 1.06), eclairer(ton, 1.20));
        let (a, b, d, e) = (v(k, r0, y0), v(k + 1, r0, y0), v(k + 1, r1, y1), v(k, r1, y1));
        let face = ((a + b) / 2.0 - ou - Vec3::Y * y0).normalize();
        let (pan, pend) = (face + Vec3::Y * (r0 - r1) * moyen / (y1 - y0), Vec3::Y * PY * (1.0 + 2.99 * sort(k, n, 91)).floor());
        g.feuille(a, b, d, pan, [bas, bas, haut]);
        g.feuille(a, d, e, pan, [bas, haut, haut]);
        g.feuille(a - pend, b - pend, b, face, [bout; 3]);
        g.feuille(a - pend, b, a, face, [bout; 3]);
    }
}
/// Un tas de foin, long, large et haut comme on veut : trois jupes posées un peu de travers.
pub fn foin(g: &mut Glaise, ou: Vec3, taille: Vec3, n: i32) {
    let c = eclairer(rvb(0xc2a45f), 0.94 + 0.14 * sort(n, 3, 87));
    for (k, (bas, dessus)) in [((0.0, 1.0), (0.52, 0.80)), ((0.34, 0.84), (0.80, 0.52)), ((0.64, 0.58), (1.0, 0.06))].into_iter().enumerate() {
        let k = k as i32;
        let d = Vec3::new(sort(n, k, 94) - 0.5, 0.0, sort(n, k, 95) - 0.5) * 0.16;
        jupe(g, ou + d, taille.xz() / 2.0, (bas.0 * taille.y, bas.1), (dessus.0 * taille.y, dessus.1), c, n + 7 * k);
    }
}
/// Une fleur des champs : deux pixels de tige, une tête de deux pixels.
pub fn fleur(g: &mut Glaise, p: Vec3, h: f32, c: Teinte, tige: Teinte) {
    g.quad(p, p + Vec3::X * PX, p + Vec3::new(PX, h, 0.0), p + Vec3::Y * h, tige);
    let v = |x: f32, y: f32| p + Vec3::new(x * PX, h + y * PY, 0.01);
    for (x, y, l, t) in [(-0.5, 0.0, 2.0, eclairer(c, 0.80)), (-0.5, 1.0, 2.0, c)] { let t = avec(t, 0.93); g.quad(v(x, y), v(x + l, y), v(x + l, y + 1.0), v(x, y + 1.0), t); }
}
/// Un rang d'épis ou de roseaux, vu de face : `matiere.wesl` y découpe les tiges.
fn rang(g: &mut Glaise, a: Vec3, l: f32, h: f32, pied: Teinte, epi: Teinte, souple: f32) {
    g.pente = (a, Vec3::Y / h);
    let (b, y) = (a + Vec3::X * l, Vec3::Y * h);
    let (p, e) = (pied, avec(epi, 1.0 - souple));
    g.feuille(a, b, b + y, Vec3::new(0.0, 0.8, 0.6), [p, p, e]);
    g.feuille(a, b + y, a + y, Vec3::new(0.0, 0.8, 0.6), [p, e, e]);
}

/// La moisson entame un champ par un bout, et avance d'un front un peu irrégulier.
fn coupe(plan: &Plan, saison: Saison, x: f32, y: f32) -> bool {
    let k = saison.moisson();
    k > 0.0 && plan.champs.iter().find(|z| z.contient((x as i32, y as i32))).is_none_or(|z| (x - z.x as f32 + 1.6 * (bruit(x, y, 2.4) - 0.5)) < z.l as f32 * k * 1.02)
}
/// Trois gerbes appuyées l'une à l'autre, qui sèchent dans les chaumes.
fn gerbes(g: &mut Glaise, p: Vec3, graine: i32) {
    g.en(Peau::Paille);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + sort(graine, 1, 53) * 2.0;
        let (q, c) = (p + Vec3::new(a.sin() * 0.20, 0.0, a.cos() * 0.16), eclairer(rvb(0xdcb056), 0.90 + 0.16 * sort(graine, k, 54)));
        g.fut(q, 0.20, 0.10, 0.42, 7, eclairer(c, 0.86));
        g.fut(q + Vec3::Y * 0.42, 0.10, 0.23, 0.30, 7, c);
        g.fut(q + Vec3::Y * 0.39, 0.115, 0.115, 0.07, 7, rvb(0x8a6428));
    }
    g.en(Peau::Unie);
}

/// Tout ce qui pousse, par carrés de vingt mètres : la caméra n'en dessine que quelques-uns.
pub fn pousser(plan: &Plan, terrain: Terrain, eaux: &terre::Eaux, saison: Saison, maison: Teinte, desert: bool) -> Vec<Glaise> {
    const CARRE: i32 = 20;
    let neige = saison.neige;
    let v = saison.herbe(terrain);
    let cotes = -1..=COTE / CARRE;
    let mut carres = partager(cotes.clone().flat_map(|cy| cotes.clone().map(move |cx| (cx, cy))), |(cx, cy)| {
        let mut g = Glaise::default();
        if !(0..COTE / CARRE).contains(&cx) || !(0..COTE / CARRE).contains(&cy) {
            au_dela(&mut g, plan, terrain, saison, desert, (cx * CARRE, cy * CARRE, CARRE));
            return g;
        }
        for y in cy * CARRE..(cy + 1) * CARRE { for x in cx * CARRE..(cx + 1) * CARRE {
            let s = |k: i32| sort(x, y, k + 40);
            let (fx, fy) = (x as f32, y as f32);
            let graine = x * 131 + y;
            match plan.sol((x, y)) {
                Sol::Arbre => {
                    // Autour de ce qu'on cherche dans les bois, rien n'a poussé bien haut : on le voit d'où l'on vient.
                    let jeune = plan.curieux.is_some_and(|c| { let (dx, dy) = (x - c.0, y - c.1); dx * dx + dy * dy < 34 || (0..10).contains(&dy) && dx.abs() < 6 });
                    arbre(&mut g, essence(plan, terrain, x, y, desert), lieu(fx + 0.35 + 0.3 * s(1), fy + 0.35 + 0.3 * s(2)), saison, graine, if jeune { 0.34 + 0.12 * s(3) } else { 1.0 });
                }
                Sol::Rocher if merveilles::au_verre(plan, x, y) => merveilles::aiguilles(&mut g, x, y),
                Sol::Rocher => {
                    let r = 0.52 + 0.22 * s(1);
                    roche(&mut g, lieu(fx + 0.46, fy + 0.45), r, graine, !neige, None);
                    if s(2) > 0.3 { roche(&mut g, lieu(fx + 0.46 + r * 0.95, fy + 0.72), r * 0.50, graine + 1, !neige, None); }
                    if s(3) > 0.6 { roche(&mut g, lieu(fx + 0.05, fy + 0.80), r * 0.34, graine + 2, false, None); }
                }
                Sol::Pieux => ouvrages::pieux(&mut g, plan, (x, y)),
                Sol::Rempart => ouvrages::rempart(&mut g, plan, (x, y), saison, maison),
                Sol::Pont => ouvrages::arche(&mut g, plan, (x, y)),
                Sol::Eau if !neige && (plan.marais || !eaux.gue) => nenuphars(&mut g, eaux, fx, fy, saison, graine),
                Sol::Ronces => merveilles::ronces(&mut g, x, y, neige),
                Sol::Herbe if plan.souches.contains(&(x, y)) => merveilles::souche(&mut g, x, y, neige),
                // Au marais, les roseaux vont par massifs, et de hautes herbes tiennent les mottes.
                Sol::Gue if plan.marais => {
                    let (px, py) = (fx + 0.1 + 0.5 * s(1), fy + 0.2 + 0.6 * s(2));
                    if bruit(fx + 60.0, fy, 4.5) + 0.35 * s(0) > 0.76 { roseaux(&mut g, lieu(px, py), saison, graine); }
                    else if !neige && eaux.fond(px, py) < 0.02 && s(9) > 0.35 { touffe(&mut g, lieu(px, py), 0.34 + 0.26 * s(3), [v[1], v[2], v[3]], graine); }
                }
                // Des coquelicots et des bleuets, au milieu du blé.
                Sol::Champ if matches!(saison.mois, 5 | 6) && !desert && bruit(fx + 12.0, fy + 40.0, 4.0) > 0.60 => for k in 0..3 {
                    let e = |i: i32| sort(graine, k * 3 + i, 51); if e(0) > 0.45 { fleur(&mut g, lieu(fx + e(1), fy + e(2)), 0.86 + 0.12 * e(0), if sort(x / 5, y / 5, 52) > 0.35 { rvb(0xc8402c) } else { rvb(0x6f86c4) }, v[1]); }
                },
                Sol::Champ if !desert && !neige && x % 3 == 1 && y % 3 == 1 && s(12) > 0.25 && coupe(plan, saison, fx + 0.5, fy + 0.5) && terre::au_champ(plan, fx + 0.5, fy + 0.5) => gerbes(&mut g, lieu(fx + 0.3 + 0.4 * s(1), fy + 0.3 + 0.4 * s(2)), graine),
                Sol::Ponton => ouvrages::ponton(&mut g, plan, (x, y)),
                // Dans une ruine, l'herbe monte entre les pierres.
                Sol::Plancher if !neige && s(9) > 0.55 && plan.dans((x, y)).is_some_and(|n| desert || plan.batiments[n].usage == Usage::Ruine) => touffe(&mut g, lieu(fx + s(1), fy + s(2)), 0.22 + 0.24 * s(3), [v[1], v[2], v[3]], graine),
                Sol::Herbe if mer::mouillage(plan, Vec2::new(fx + 0.5, fy + 0.5)) => {}
                Sol::Herbe => {
                    let (r, bord) = (eaux.fleuve.pres(fx + 0.5, fy + 0.5), bruit(fx + 60.0, fy, 3.0));
                    if r > 0.06 && r < 0.46 && bord > 0.42 { for k in 0..2 { roseaux(&mut g, lieu(fx + 0.5 * k as f32 + 0.2 * s(4 + k), fy + 0.2 + 0.7 * s(6 + k)), saison, graine + k); } continue; }
                    let dru = bruit(fx, fy, 4.0) + 0.25 * bruit(fx + 9.0, fy, 9.0);
                    if neige { if dru > 0.95 && s(9) > 0.5 { touffe(&mut g, lieu(fx + s(1), fy + s(2)), 0.30, [rvb(0x7a6245), rvb(0x9c8058), rvb(0xb79a6c)], graine); } continue; }
                    if dru > 0.62 && s(9) > 0.42 { touffe(&mut g, lieu(fx + s(1), fy + s(2)), 0.26 + 0.22 * s(3), [v[1], v[2], v[3]], graine); }
                    // Les fleurs vont par taches d'une même couleur, comme celles qu'on a peintes au sol.
                    let Some(c) = saison.fleurs().filter(|_| bruit(fx + 31.0, fy + 17.0, 5.0) > 0.70 && s(11) > 0.35 && !desert) else { continue };
                    let c = c[(sort(x / 6, y / 6, 60) * 3.99) as usize];
                    for k in 0..3 { let e = |i: i32| sort(graine, k * 3 + i, 48); fleur(&mut g, lieu(fx + e(0), fy + e(1)), 0.16 + 0.16 * e(2), c, v[1]); }
                }
                _ => {}
            }
        } }
        // Le blé, en rangs comme les sillons : la bordure suit celle qu'on a peinte.
        if let Some((h, pied, epi)) = saison.ble().filter(|_| !desert) {
            const PAS: f32 = 0.25;
            const RANG: f32 = 0.625;
            g.en(Peau::Epis);
            for j in 0..(CARRE as f32 / RANG) as i32 {
                let z = (cy * CARRE) as f32 + (j as f32 + 0.6) * RANG;
                let mut debut = None;
                for i in 0..=(CARRE as f32 / PAS) as i32 {
                    let x = (cx * CARRE) as f32 + i as f32 * PAS;
                    let la = i < (CARRE as f32 / PAS) as i32 && terre::au_champ(plan, x + PAS / 2.0, z) && !coupe(plan, saison, x, z);
                    if let Some(d) = debut && (!la || x - d >= 1.0) { rang(&mut g, lieu(d, z), x - d, h * (0.90 + 0.20 * bruit(x, z, 3.0)), pied, epi, 0.16); debut = None; }
                    if la && debut.is_none() { debut = Some(x); }
                }
            }
            g.en(Peau::Unie);
        }
        g
    });
    carres.retain(|g| !g.vide());
    carres
}

/// Ce qui pousse au-delà du bord : les mêmes arbres et les mêmes pierres que de ce côté-ci.
fn au_dela(g: &mut Glaise, plan: &Plan, terrain: Terrain, saison: Saison, desert: bool, (x0, y0, cote): (i32, i32, i32)) {
    let vu = |k: i32| (-terre::AILLEURS..COTE + terre::AILLEURS).contains(&k);
    let v = saison.herbe(terrain);
    for y in (y0..y0 + cote).filter(|&y| vu(y)) { for x in (x0..x0 + cote).filter(|&x| vu(x)) {
        let (a, b) = terre::reflet(x as f32 + 0.5, y as f32 + 0.5);
        let (a, b) = ((a as i32).min(COTE - 1), (b as i32).min(COTE - 1));
        let s = |k: i32| sort(x, y, k + 40);
        let (fx, fy, graine) = (x as f32, y as f32, x * 131 + y);
        match plan.sol((a, b)) {
            Sol::Arbre if s(3) > 0.30 => arbre(g, essence(plan, terrain, a, b, desert), lieu(fx + 1.8 * s(1) - 0.4, fy + 1.8 * s(2) - 0.4), saison, graine, 1.0),
            Sol::Rocher if !merveilles::au_verre(plan, a, b) => roche(g, lieu(fx + 0.46, fy + 0.45), 0.52 + 0.22 * s(1), graine, !saison.neige, None),
            Sol::Herbe if !saison.neige && bruit(a as f32, b as f32, 4.0) > 0.62 && s(9) > 0.42 => touffe(g, lieu(fx + s(1), fy + s(2)), 0.26 + 0.22 * s(3), [v[1], v[2], v[3]], graine),
            _ => {}
        }
    } }
}

/// Une touffe de roseaux au bord de l'eau, avec leurs massettes brunes.
fn roseaux(g: &mut Glaise, p: Vec3, saison: Saison, graine: i32) {
    let s = |k: i32| sort(graine, k, 49);
    let (pied, bout) = if matches!(saison.mois, 3..=8) { (rvb(0x3f5a34), rvb(0x8ba354)) } else { (rvb(0x6b5638), rvb(0xb59a62)) };
    g.en(Peau::Epis);
    for k in 0..2 { rang(g, p + Vec3::new(-0.1 * k as f32, -0.10, 0.12 * k as f32), 0.55 + 0.2 * s(k), 0.85 + 0.35 * s(3 + k), pied, bout, 0.22); }
    g.en(Peau::Unie);
    if saison.mois > 4 || saison.mois < 2 {
        for k in 0..2 {
            let (x, h) = (0.12 + 0.28 * k as f32, 0.98 + 0.25 * s(6 + k)); g.quad(p + Vec3::new(x, 0.3, 0.14), p + Vec3::new(x + PX, 0.3, 0.14), p + Vec3::new(x + PX, h, 0.14), p + Vec3::new(x, h, 0.14), pied);
            g.plaque(p + Vec3::new(x + PX / 2.0, h, 0.15), Vec3::new(2.0 * PX, 0.30, 0.05), avec(rvb(0x5c4022), 0.90));
        }
    }
}

/// Dans les eaux calmes près du bord, des feuilles rondes posées à plat, et leurs fleurs l'été.
fn nenuphars(g: &mut Glaise, eaux: &terre::Eaux, x: f32, y: f32, saison: Saison, graine: i32) {
    let r = eaux.fleuve.pres(x + 0.5, y + 0.5);
    if !matches!(saison.mois, 3..=9) || !(0.62..0.93).contains(&r) || bruit(x + 80.0, y + 20.0, 4.5) < 0.60 { return; }
    let s = |k: i32| sort(graine, k, 140);
    for k in 0..3 { if s(k) > 0.62 { continue; }
        let p = lieu(x + s(k + 3), y + s(k + 6)).with_y(eaux.niveau + 0.02 + 0.004 * k as f32);
        let c = [rvb(0x3f6b34), rvb(0x4f7d3a), rvb(0x5f8f40)][(s(k + 9) * 2.99) as usize];
        let feuille: &[&str] = [&[".vVVv.", "vVVV..", "vvVVVv", ".vvvv."][..], &[".VVv", "vV..", ".vv."], &[".vVVVv.", "vVVVVVv", "vvVV...", ".vvvvv."]][(s(k + 12) * 2.99) as usize];
        g.nappe(p, (feuille[0].len() as i32, feuille.len() as i32), |i, j| match feuille[j as usize].as_bytes()[i as usize] { b'V' => Some(eclairer(c, 1.18)), b'v' => Some(eclairer(c, 0.84)), _ => None });
        if matches!(saison.mois, 5..=7) && s(k + 15) > 0.60 { let t = [rvb(0xf0d9e2), rvb(0xf6efe4)][(s(k + 18) > 0.5) as usize]; g.motif(p + Vec3::new(0.0, 0.0, 0.16), &[".f.", "fof", "FfF"], |q| match q { 'o' => rvb(0xe9b84a), 'F' => eclairer(t, 0.80), _ => t }); }
    }
}
