//! Ce qu'on trouve hors des routes : la source, la grotte, les pierres debout, une charrette couchée, un mort. Et ce qui prend la place des hommes : les ronces, les souches, le verre.

use super::{batiments::{jute, sac}, decor::lieu, flore::{self, fleur, roche, touffe}, glaise::*, passages::{caisse, roue}, terre::bruit};
use bevy::prelude::*;
use chronique::bulle::plan::{Plan, Sol};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Le pied, le milieu et la pointe d'un brin d'herbe : la même toute l'année, la neige la couvre.
const HERBE: [Teinte; 3] = [rvb(0x345431), rvb(0x56713b), rvb(0x7f924c)];
const OS: Teinte = rvb(0xe2dacb);

/// Chacune au milieu de sa place, vue comme elle se montre : le sud vers nous. Dans l'ordre de `lointain::rang` ; le chêne est un arbre, il vient de `flore.rs`.
pub fn endroit(n: usize) -> Glaise {
    let mut g = Glaise::default();
    match n { 0 => source(&mut g), 1 => grotte(&mut g), 2 => pierres(&mut g), 4 => epave(&mut g), 5 => mort(&mut g), _ => return flore::grand_chene() }
    g
}

/// De l'eau sort de la pierre, si claire qu'on ne voit que les cailloux.
fn source(g: &mut Glaise) {
    let eau = |k: f32| [k, 0.0, 0.0, 1.0];
    let bord = |k: i32, r: f32| { let a = k as f32 / 24.0 * TAU; let r = r * (1.0 + 0.09 * (a * 3.0 + 1.0).sin()); Vec3::new(a.sin() * r * 1.30, 0.05, a.cos() * r + 0.15) };
    g.en(Peau::Onde);
    for k in 0..24 {
        g.feuille(Vec3::new(0.0, 0.05, 0.15), bord(k, 0.7), bord(k + 1, 0.7), Vec3::Y, [eau(0.30), eau(0.46), eau(0.46)]);
        for (r, s, a, b) in [(0.7, 1.15, 0.46, 0.70), (1.15, 1.52, 0.70, 1.0)] {
            g.feuille(bord(k, r), bord(k, s), bord(k + 1, s), Vec3::Y, [eau(a), eau(b), eau(b)]);
            g.feuille(bord(k, r), bord(k + 1, s), bord(k + 1, r), Vec3::Y, [eau(a), eau(b), eau(a)]);
        }
    }
    // Le trop-plein s'en va vers nous, et se perd dans l'herbe.
    let fil = |t: f32, s: f32| Vec3::new(1.05 + 0.75 * t + 0.16 * (t * 7.0).sin() + s * (0.26 - 0.15 * t), 0.045, 1.35 + 1.9 * t);
    for k in 0..7 { let (a, b) = (k as f32 / 7.0, (k + 1) as f32 / 7.0); for t in [[(a, -1.0), (b, -1.0), (b, 1.0)], [(a, -1.0), (b, 1.0), (a, 1.0)]] { let v = t.map(|(t, s)| fil(t, s)); g.feuille(v[0], v[1], v[2], Vec3::Y, [eau(0.72); 3]); } }
    g.en(Peau::Unie);
    // Les cailloux du fond, qu'on voit au travers.
    for k in 0..22 {
        let (a, d) = (k as f32 * 2.4, 0.25 + 0.85 * sort(k, 1, 151).sqrt());
        let p = Vec3::new(a.sin() * d * 1.30, 0.055, a.cos() * d * 0.92 + 0.15);
        let c = [rvb(0x437f86), rvb(0x5d989a), rvb(0x316a74), rvb(0x758e77)][(sort(k, 2, 151) * 3.99) as usize];
        let forme: &[&str] = [&["cc", "oo"][..], &[".c.", "cco", ".o."], &["cco"], &["c"]][(sort(k, 3, 151) * 3.99) as usize];
        g.nappe(p, (forme[0].len() as i32, forme.len() as i32), |i, j| match forme[j as usize].as_bytes()[i as usize] { b'c' => Some(c), b'o' => Some(eclairer(c, 0.72)), _ => None });
    }
    // La margelle que personne n'a posée ; elle s'ouvre là où l'eau s'en va.
    for k in 0..15 {
        let a = (k as f32 + 0.4 * sort(k, 1, 152)) / 15.0 * TAU;
        if (0.25..0.95).contains(&a) { continue; }
        let fond = (-a.cos()).max(0.0);
        roche(g, Vec3::new(a.sin() * 2.02, -0.03, a.cos() * 1.62 + 0.15), 0.23 + 0.15 * sort(k, 2, 152) + 0.36 * fond * fond, k * 17 + 5, true, None);
    }
    for (x, z, r, n) in [(-0.55, -2.35, 1.20, 91), (0.85, -2.45, 0.98, 57), (-1.65, -1.95, 0.72, 19), (1.95, -1.75, 0.62, 33)] { roche(g, Vec3::new(x, 0.0, z), r, n, true, None); }
    // Le filet tombe d'une lèvre de pierre, et bouillonne à son pied.
    g.boite(Vec3::new(0.20, 0.98, -1.35), Vec3::new(0.62, 0.14, 0.60), rvb(0x5d595e));
    g.dessin(Vec3::new(0.20, 0.05, -1.03), (6, 12), |i, j| match (i, j) {
        (0, 10..) | (5, 9..) => Some(rvb(0xc8d7e1)), (0 | 5, _) => None,
        (_, 11) => Some(rvb(0xe3edf3)), (1, 0..3) => None,
        _ => Some([rvb(0x5d989a), rvb(0xc8d7e1), rvb(0x7fb3b0), rvb(0xe3edf3)][((i * 5 + j / 3 * 3 + i * j / 5) % 4) as usize]),
    });
    for (x, z, h) in [(-2.45, 0.6, 0.42), (-2.2, 1.3, 0.34), (2.5, 0.2, 0.44), (0.1, 1.95, 0.24), (-1.0, 1.85, 0.30), (2.25, 2.1, 0.36), (0.75, 2.5, 0.26), (-2.6, -0.6, 0.5)] { touffe(g, Vec3::new(x, 0.0, z), h, HERBE, (x * 90.0) as i32); }
    for k in 0..9 { let a = 2.1 + k as f32 * 0.42; fleur(g, Vec3::new(a.sin() * (2.35 + 0.3 * sort(k, 4, 152)), 0.0, a.cos() * -2.0 + 0.2), 0.20 + 0.12 * sort(k, 5, 152), if k % 3 == 0 { rvb(0xe2dacb) } else { rvb(0x61799c) }, HERBE[0]); }
}

/// Une fente dans la roche, assez large pour un homme et son feu.
fn grotte(g: &mut Glaise) {
    for (x, y, z, r, n) in [(0.0, 0.0, -2.7, 2.45, 11), (-2.25, 0.0, -1.35, 1.62, 23), (2.35, 0.0, -1.45, 1.74, 37), (-1.0, 1.35, -1.75, 1.25, 41), (1.15, 1.45, -1.8, 1.20, 53), (0.05, 1.66, -0.75, 0.92, 47), (-3.35, 0.0, 0.05, 0.66, 67), (3.45, 0.0, 0.1, 0.58, 71), (-2.45, 0.0, 0.85, 0.36, 73),
        (2.65, 0.0, 1.05, 0.30, 79), (3.05, 0.0, 0.85, 0.20, 83)] { roche(g, Vec3::new(x, y, z), r, n, true, None); }
    // La bouche : noire en haut, et par terre un peu de jour qui entre.
    const L: i32 = 30;
    g.dessin(Vec3::new(0.0, 0.0, 0.12), (L, 25), |i, j| {
        let (x, haut) = ((i as f32 + 0.5 - L as f32 / 2.0) / (L as f32 / 2.0), 24 - j);
        let voute = 24.0 * (1.0 - x.abs().powf(2.6)).max(0.0).sqrt() - 3.0 * sort(i / 3, 1, 153) - if x > 0.0 { 2.0 } else { 0.0 };
        let sous = voute - haut as f32;
        if sous < 0.0 { return None; }
        if sous < 1.5 { return Some(if x < 0.2 { rvb(0x3b3941) } else { rvb(0x1e1d26) }); }
        let seuil = haut as f32 + 1.6 * sort(i / 2, haut, 154);
        Some(if seuil < 1.4 { rvb(0x3b3941) } else if seuil < 2.8 { rvb(0x2b2a33) } else if seuil < 4.6 { rvb(0x1e1d26) } else { rvb(0x111019) })
    });
    // Ce qui pend de la lèvre.
    let lianes = [rvb(0x26462c), rvb(0x446235), rvb(0x6a8143)];
    g.dessin(Vec3::new(-0.35, 1.12, 0.62), (24, 13), |i, j| { let l = 3 + (sort(i / 2, 2, 153) * 9.0) as i32; (sort(i / 2, 3, 153) > 0.42 && j < l && (j < 3 || (i + j / 2) % 3 != 0)).then(|| lianes[((sort(i, j / 2, 155) * 2.2) as usize + (j < 2) as usize).min(2)]) });
    // Un feu mort devant l'entrée : quelqu'un a dormi là.
    g.nappe(Vec3::new(0.95, 0.02, 1.05), (15, 9), |i, j| { let (x, y) = (i as f32 - 7.0, (j as f32 - 4.0) * 1.7); let d = x.hypot(y) + 2.0 * sort(i, j, 156); (d < 7.6).then(|| if d < 3.2 { rvb(0x111019) } else if d < 5.4 { rvb(0x2b2a33) } else { rvb(0x5d595e) }) });
    for k in 0..7 { let a = k as f32 / 7.0 * TAU + 0.3; roche(g, Vec3::new(0.95 + a.sin() * 0.55, 0.0, 1.52 + a.cos() * 0.42), 0.13, k * 7 + 301, false, None); }
    for (x, a) in [(0.85, 0.5f32), (1.05, -0.7), (0.95, 1.6)] { g.sous(Vec3::new(x, 0.08, 1.50), Quat::from_rotation_y(a), |g| g.boite(Vec3::ZERO, Vec3::new(0.62, 0.08, 0.08), rvb(0x231413))); }
    for (x, z, h) in [(-1.75, 1.05, 0.34), (-3.0, 0.95, 0.42), (2.05, 0.75, 0.30), (3.75, 0.75, 0.40), (-0.55, 1.75, 0.22), (2.2, 1.7, 0.28)] { touffe(g, Vec3::new(x, 0.0, z), h, HERBE, (x * 70.0) as i32); }
    for (x, y, z) in [(-1.3, 2.52, -1.55), (0.4, 2.55, -1.15), (1.6, 2.55, -1.6), (-0.3, 2.35, -2.2)] { touffe(g, Vec3::new(x, y, z), 0.34, HERBE, (x * 50.0) as i32); }
}

/// Une pierre dressée : une dalle plus large au pied, aux arêtes abattues. Sur sa face, de la mousse, du lichen, et parfois ce qu'on y a gravé.
fn dressee(g: &mut Glaise, (l, e, h): (f32, f32, f32), graine: i32, gravee: bool) {
    const CONTOUR: [(f32, f32); 9] = [(-0.50, 0.0), (-0.54, 0.30), (-0.46, 0.66), (-0.33, 0.90), (-0.08, 1.0), (0.20, 0.94), (0.40, 0.74), (0.52, 0.36), (0.50, 0.0)];
    let s = |k: usize| sort(graine, k as i32, 157) - 0.5;
    let bord: Vec<Vec2> = CONTOUR.iter().enumerate().map(|(k, (x, y))| Vec2::new((x + 0.13 * s(k)) * l, (y + if (3..7).contains(&k) { 0.12 * s(k + 20) } else { 0.0 }) * h)).collect();
    let v = |k: usize, gros: f32, z: f32| { let m = Vec2::new(0.0, 0.45 * h); let p = if bord[k].y > 0.0 { m + (bord[k] - m) * gros } else { bord[k] * gros }; Vec3::new(p.x, p.y, z) };
    let gris = [rvb(0x7d7a80), rvb(0x8a857f), rvb(0x74727a)][graine.unsigned_abs() as usize % 3];
    g.en(Peau::Taillee);
    for k in 0..8 {
        g.tri(Vec3::new(0.0, 0.45 * h, e), v(k + 1, 0.84, e), v(k, 0.84, e), gris);
        g.quad(v(k + 1, 0.84, e), v(k + 1, 1.0, e * 0.3), v(k, 1.0, e * 0.3), v(k, 0.84, e), eclairer(gris, 1.0 + 0.16 * s(k + 40)));
        g.quad(v(k + 1, 1.0, e * 0.3), v(k + 1, 0.92, -e), v(k, 0.92, -e), v(k, 1.0, e * 0.3), eclairer(gris, 0.94));
    }
    g.en(Peau::Unie);
    let dedans = |p: Vec2| (0..9).filter(|&k| { let (a, b) = (v(k, 0.84, 0.0), v((k + 1) % 9, 0.84, 0.0)); (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) }).count() % 2 == 1;
    let (n, m) = ((l / PX) as i32, (h / PY) as i32);
    g.dessin(Vec3::new(0.0, 0.0, e + 0.012), (n, m), |i, j| {
        let p = Vec2::new((i as f32 + 0.5) * PX - n as f32 * PX / 2.0, (m - j) as f32 * PY - PY / 2.0);
        if !dedans(p) { return None; }
        let (grand, fin) = (bruit(p.x + 40.0, p.y + graine as f32, 0.32), sort(i + graine, j, 158));
        if p.y < h * (0.04 + 0.34 * grand) + 0.10 * fin { return Some(if fin > 0.62 { rvb(0x7f924c) } else if fin > 0.25 { rvb(0x56713b) } else { rvb(0x345431) }); }
        // Trois tours d'un doigt de large, creusés il y a si longtemps que personne ne sait plus pourquoi.
        let q = p - Vec2::new(-0.02 * l, 0.64 * h);
        let (r, a) = (q.length(), q.y.atan2(q.x) / TAU);
        if gravee && r < 0.30 && (r / (3.4 * PX) - a).rem_euclid(1.0) < 0.38 { return Some(eclairer(gris, 0.50)); }
        (grand > 0.68 && fin > 0.35).then(|| if fin > 0.8 { rvb(0xcbaf8c) } else { rvb(0xaca456) })
    });
}

/// Des pierres debout, en cercle. L'herbe ne pousse pas au milieu.
fn pierres(g: &mut Glaise) {
    let (l, h) = (80, 48);
    g.nappe(Vec3::new(0.0, 0.02, -2.5), (l, h), |i, j| {
        let (x, z) = ((i as f32 + 0.5) * PX - 2.5, (j as f32 + 0.5) * PZ - 2.5);
        let n = bruit(x + 40.0, z + 40.0, 0.8);
        let d = x.hypot(z) / 2.2 + 0.36 * (n - 0.5) + 0.16 * (sort(i, j, 159) - 0.5);
        (d < 0.92).then(|| if sort(i / 2, j, 160) > 0.965 { rvb(0x9d9792) } else if d > 0.80 { rvb(0x54382d) } else if n > 0.58 { rvb(0x8d6850) } else { rvb(0x7b5743) })
    });
    for k in 0..9 {
        let (a, s) = (k as f32 / 9.0 * TAU, sort(k, 3, 3));
        let ou = Vec3::new(a.cos() * 2.75, 0.0, -a.sin() * 2.6);
        // La plus haute est au fond ; une autre est tombée.
        let (h, l) = if k == 2 { (3.35, 1.20) } else { (1.55 + 0.95 * s, 0.86 + 0.26 * sort(k, 4, 3)) };
        if k == 4 { g.sous(ou + Vec3::new(-0.2, 0.22, -0.2), Quat::from_rotation_y(0.9) * Quat::from_rotation_x(-1.44), |g| dressee(g, (0.95, 0.26, 2.0), 61, false)); }
        else { g.sous(ou, Quat::from_rotation_y(-0.16 * ou.x) * Quat::from_rotation_z(0.16 * (sort(k, 5, 3) - 0.5)) * Quat::from_rotation_x(0.10 * (s - 0.5)), |g| dressee(g, (l, 0.30, h), k * 13 + 7, matches!(k, 2 | 6 | 8))); }
        for t in 0..3 { touffe(g, ou + Vec3::new(0.36 * (t as f32 - 1.0), 0.0, 0.34 + 0.12 * sort(k, t, 6)), 0.16 + 0.18 * sort(k, t, 7), HERBE, k * 5 + t); }
    }
}

/// Une charrette couchée, une roue en l'air. Ce qu'elle portait a roulé sous la bâche.
fn epave(g: &mut Glaise) {
    g.nappe(Vec3::new(0.0, 0.015, -0.9), (62, 24), |i, j| { let (x, y) = ((i as f32 - 31.0) / 31.0, (j as f32 - 12.0) / 12.0); (x.hypot(y) + 0.5 * (bruit(i as f32, j as f32, 7.0) - 0.5) + 0.2 * sort(i, j, 161) < 0.86).then(|| if sort(i / 2, j, 162) > 0.7 { rvb(0x432b24) } else { rvb(0x54382d) }) });
    g.sous(Vec3::new(0.0, 0.72, -0.35), Quat::from_rotation_y(0.10) * Quat::from_rotation_z(0.05) * Quat::from_rotation_x(1.32), |g| {
        caisse(g, 2.7, 1.35, 1.75, 5);
        g.sous(Vec3::new(-0.35, -0.16, -0.84), Quat::from_rotation_y(FRAC_PI_2), |g| roue(g, Vec3::ZERO, 0.62));
    });
    // L'autre roue s'est brisée : il en reste la moitié, contre une pierre.
    g.sous(Vec3::new(-2.0, 0.16, 0.75), Quat::from_rotation_y(0.4) * Quat::from_rotation_z(1.30), |g| roue(g, Vec3::ZERO, 0.62));
    roche(g, Vec3::new(-2.55, 0.0, 0.55), 0.34, 12, true, None);
    // La bâche, tombée en plis sur les ballots.
    let toile = |u: f32, w: f32| Vec3::new(-0.55 + 2.3 * u + 0.12 * (w * 5.0).sin(), (0.62 * (u * 3.0).sin().abs().sqrt() * (1.0 - w).powf(0.7) + 0.07 * (u * 19.0 + w * 3.0).sin() * (1.0 - w * 0.4) + 0.05).max(0.03), 0.05 + 1.15 * w + 0.12 * (u * 9.0).sin() * w);
    for a in 0..14 { for b in 0..5 {
        let p = |i: i32, j: i32| toile(i as f32 / 14.0, j as f32 / 5.0);
        let c = eclairer(if a % 5 == 4 { rvb(0xa37d60) } else { rvb(0xcbaf8c) }, 0.90 + 0.16 * sort(a, b, 163));
        g.tri(p(a, b + 1), p(a + 1, b + 1), p(a + 1, b), c);
        g.tri(p(a, b + 1), p(a + 1, b), p(a, b), c);
    } }
    // Un sac crevé, son grain par terre, et ce que les oiseaux en ont laissé.
    g.sous(Vec3::new(1.72, 0.22, 0.75), Quat::from_rotation_y(-0.25) * Quat::from_rotation_z(-1.45), |g| sac(g, Vec3::ZERO, jute(2), true));
    sac(g, Vec3::new(1.40, 0.0, 0.45), jute(1), false);
    g.nappe(Vec3::new(2.35, 0.03, 0.70), (18, 9), |i, j| { let d = ((i - 5) as f32).hypot((j - 4) as f32 * 1.7) / 9.0; (sort(i, j, 164) > 0.25 + 0.75 * d).then(|| if sort(j, i, 165) > 0.5 { rvb(0xe8aa4d) } else { rvb(0xaf8d4a) }) });
    g.en(Peau::BoisDebout).fut(Vec3::new(-1.25, 0.0, 0.95), 0.27, 0.31, 0.36, 9, rvb(0x7b5743));
    g.fut(Vec3::new(-1.25, 0.36, 0.95), 0.31, 0.26, 0.36, 9, rvb(0x7b5743)); g.en(Peau::Unie);
    for y in [0.14, 0.56] { g.fut(Vec3::new(-1.25, y, 0.95), 0.325, 0.325, 0.07, 9, rvb(0x4b494f)); }
    for (x, z, h) in [(-0.7, 1.35, 0.40), (0.6, 1.5, 0.34), (1.5, 1.35, 0.46), (-1.7, 1.45, 0.38), (2.9, 0.2, 0.44), (-2.9, 0.2, 0.40), (0.1, -0.75, 0.62), (1.2, -0.8, 0.55), (-1.1, -0.7, 0.60)] { touffe(g, Vec3::new(x, 0.0, z), h, HERBE, (x * 110.0) as i32); }
}

/// Quelqu'un qui n'est pas revenu. L'herbe a poussé au travers.
fn mort(g: &mut Glaise) {
    g.nappe(Vec3::new(0.0, 0.02, -0.85), (44, 17), |i, j| { let (x, y) = ((i as f32 - 22.0) / 22.0, (j as f32 - 8.5) / 8.5); (x.hypot(y) + 0.6 * (bruit(i as f32, j as f32, 6.0) - 0.5) + 0.25 * sort(i, j, 166) < 0.92).then(|| if sort(i / 2, j, 167) > 0.72 { rvb(0x40401a) } else { rvb(0x432b24) }) });
    let os = |k: f32| eclairer(OS, k);
    g.nappe(Vec3::new(0.0, 0.05, -0.62), (33, 12), |i, j| {
        let l = ["....kkkkk........................", "...kBBBBBk....rrrr...kkkkk.......", "..kBBBBBBBk.rrRRRRr.kbBBBBkkkkkk.", "..kBnnBnnBkrRbRbRbRrkbkkkbBBBBBbk", "..kBnnBnnBbRRBRBRBRRrRRk.kkkkkkk.", "..kbBBnBBBkRbRbRbRbRRRRk.........", "...kBbBbBk.rRBRBRBRRrRRkkkk......",
            "...kbBbBbk.rRRRRRRRr.kbBBBBkkkkk.",
            "....kkkkk.kbkrrrrr...kkkkbBBBBBbk", ".........kBBk............kkkkkkk.", "........kBbk.....................", ".........kk......................"][j as usize].as_bytes().get(i as usize).copied().unwrap_or(b'.');
        Some(match l { b'k' => rvb(0x231413), b'B' => os(1.0), b'b' => os(0.74), b'n' => rvb(0x1e1d26), b'R' => rvb(0x763e31), b'r' => rvb(0x5b2c27), _ => return None })
    });
    // Son épée, et le bol dont il n'a plus eu besoin.
    g.nappe(Vec3::new(0.30, 0.04, 0.62), (22, 5), |i, j| match (i, j) { (5, _) => Some(rvb(0x4b494f)), (0..5, 2) => Some(rvb(0x5c391a)), (6..21, 2) => Some(if i % 5 == 3 { rvb(0x8f523e) } else { rvb(0x9d9792) }), (6..19, 3) => Some(rvb(0x5d595e)), _ => None });
    g.fut(Vec3::new(-1.15, 0.03, 0.55), 0.12, 0.16, 0.10, 8, rvb(0x86612c));
    g.fut(Vec3::new(-1.15, 0.13, 0.55), 0.13, 0.12, 0.01, 8, rvb(0x321e1b));
    for (x, z, h) in [(-0.35, 0.05, 0.30), (0.45, 0.10, 0.24), (1.25, 0.35, 0.36), (-1.5, 0.0, 0.34), (0.1, 0.75, 0.28), (-0.7, -0.8, 0.40), (0.8, -0.8, 0.44)] { touffe(g, Vec3::new(x, 0.03, z), h, HERBE, (x * 130.0) as i32); }
}

/// Un éclat tombé là : froid, et jamais éteint.
pub fn eclat() -> Glaise {
    let mut g = Glaise::default();
    for (k, (x, z, h, r)) in [(0.0, 0.0, 0.62, 0.15), (0.20, 0.08, 0.34, 0.10), (-0.16, 0.12, 0.28, 0.09)].into_iter().enumerate() {
        g.sous(Vec3::new(x, 0.0, z), Quat::from_rotation_z(-x * 1.6) * Quat::from_rotation_x(0.12), |g| { g.fut(Vec3::ZERO, r * 0.7, r, h * 0.4, 5, avec(rvb(0x1f6f74), 4.1 + 0.2 * k as f32)); g.fut(Vec3::Y * h * 0.4, r, 0.01, h * 0.6, 5, avec(rvb(0x6fc4bd), 4.3)); });
    }
    g
}

pub fn au_verre(plan: &Plan, x: i32, y: i32) -> bool { [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| plan.sol((x + d.0, y + d.1)) == Sol::Verre) }

/// Là où la terre a coulé, elle s'est dressée en aiguilles.
pub fn aiguilles(g: &mut Glaise, x: i32, y: i32) {
    for k in 0..5 {
        let (s, t) = (sort(x, y, k + 64), sort(y, x, k + 64));
        let a = k as f32 * 1.7 + s;
        let d = if k == 0 { 0.0 } else { 0.30 };
        g.aller(lieu(x as f32 + 0.5 + a.sin() * d, y as f32 + 0.5 + a.cos() * d), Quat::from_rotation_y(a) * Quat::from_rotation_x(d * (0.5 + t)));
        let h = if k == 0 { 2.0 + 0.8 * s } else { 0.7 + 0.8 * s };
        g.fut(Vec3::ZERO, 0.15, 0.22, h * 0.35, 5, rvb(0x171835));
        g.fut(Vec3::Y * h * 0.35, 0.22, 0.01, h * 0.65, 5, [rvb(0x293156), rvb(0x215561), rvb(0x344068)][k as usize % 3]);
    }
    g.aller(Vec3::ZERO, Quat::IDENTITY);
}

/// Un champ rendu : des arceaux épineux, des feuilles sombres, quelques mûres.
pub fn ronces(g: &mut Glaise, x: i32, y: i32, neige: bool) {
    if sort(x, y, 97) < 0.22 { return; }
    for k in 0..3 {
        let s = |n: i32| sort(x * 3 + k, y, n + 100);
        let p = lieu(x as f32 + s(0), y as f32 + s(1));
        let (r, h) = (0.28 + 0.26 * s(2), 0.30 + 0.42 * s(3));
        g.en(Peau::Feuillage).boule(p + Vec3::Y * h * 0.5, Vec3::new(r * 1.2, h * 0.75, r * 1.2), [rvb(0x4a5a34), rvb(0x56683a), rvb(0x647443)][(s(4) * 2.99) as usize]); g.en(Peau::Unie);
        if !neige && s(5) > 0.72 { g.boite(p + Vec3::new(r * 0.5, h * 0.9, r * 0.5), Vec3::splat(0.12), rvb(0x7a2440)); }
        // Une tige qui passe par-dessus les autres.
        let a = s(6) * TAU;
        g.sous(p, Quat::from_rotation_y(a), |g| for n in 0..4 {
            let t = n as f32 / 4.0;
            g.boite(Vec3::new(0.0, h * (0.7 + 1.1 * t * (1.0 - t) * 2.0), t * 1.1), Vec3::new(0.05, 0.05, 0.32), rvb(0x5b3f30));
        });
    }
}

/// Ce qui reste d'un arbre : le pied, ses racines, les cernes du bois clair, un copeau.
pub fn souche(g: &mut Glaise, x: i32, y: i32, neige: bool) {
    let p = lieu(x as f32 + 0.5, y as f32 + 0.5);
    let h = 0.28 + 0.16 * sort(x, y, 120);
    g.en(Peau::BoisDebout).fut(p, 0.40, 0.31, h, 9, rvb(0x674738)); g.en(Peau::Unie);
    for k in 0..4 { let a = k as f32 * 1.57 + sort(x, y, 121 + k) * 1.2; g.sous(p + Vec3::new(a.sin() * 0.30, 0.03, a.cos() * 0.30), Quat::from_rotation_y(a) * Quat::from_rotation_x(1.12), |g| g.fut(Vec3::ZERO, 0.12, 0.04, 0.34, 5, rvb(0x54382d))); }
    if neige { g.fut(p + Vec3::Y * h, 0.30, 0.27, 0.06, 9, rvb(0xdfe6ef)); return; }
    g.nappe(p + Vec3::new(0.0, h + 0.012, -3.5 * PZ), (10, 7), |i, j| { let d = ((i as f32 - 4.5) / 5.0).hypot((j as f32 - 3.0) / 3.5); if d > 1.04 { None } else if d > 0.80 || (0.34..0.52).contains(&d) { Some(rvb(0x9b763a)) } else if d < 0.16 { Some(rvb(0x86612c)) } else { Some(rvb(0xc2a45f)) } });
    g.boite(p + Vec3::new(0.52, 0.04, 0.3), Vec3::new(0.20, 0.06, 0.12), rvb(0xc2a45f));
}
