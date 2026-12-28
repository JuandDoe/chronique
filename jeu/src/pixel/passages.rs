//! Ce qui s'installe pour un temps : un bateau, une charrette arrêtée, un siège, une foire, des draps peints. Tout suit le rendu simple.

use super::{batiments::{jute, sac}, glaise::{avec, eclairer, sort, Peau, Teinte, PX, PY}, *};
use chronique::bulle::plan::{Batiment, Plan};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

const BOIS: Teinte = rvb(0x674738);
const CLAIR: Teinte = rvb(0x9a6f56);
const SOMBRE: Teinte = rvb(0x432b24);
const FER: Teinte = rvb(0x4b494f);
const LIN: Teinte = rvb(0xe2dacb);
const ROUILLE: Teinte = rvb(0x8d2611);
const DORE: Teinte = rvb(0xdd8d26);
const CORDE: Teinte = rvb(0xcbaf8c);
const LANTERNE: Teinte = [1.0, 0.62, 0.22, 3.9];

/// Une roue debout, qui roule vers z : ses deux faces sont dessinées au pixel, le cercle de fer court entre les deux.
pub fn roue(g: &mut Glaise, ou: Vec3, r: f32) {
    let (l, h) = ((2.0 * r / PX).round() as i32, (2.0 * r / PY).round() as i32);
    for s in [-1.0f32, 1.0] { g.sous(ou + Vec3::X * s * 0.06, Quat::from_rotation_y(s * FRAC_PI_2), |g| g.dessin(Vec3::NEG_Y * r, (l, h), |i, j| {
        let p = Vec2::new((i as f32 + 0.5) / l as f32 - 0.5, 0.5 - (j as f32 + 0.5) / h as f32) * 2.0 * r;
        let (d, jour) = (p.length(), 0.86 + 0.30 * p.normalize_or_zero().dot(Vec2::new(-0.55, 0.83)));
        let rai = (0..4).any(|k| { let a = k as f32 * FRAC_PI_4 + 0.3; (p.x * a.sin() - p.y * a.cos()).abs() < 0.036 });
        if d > r { None } else if d > r - 0.065 { Some(eclairer(FER, jour)) } else if d > r - 0.17 { Some(eclairer(CLAIR, jour)) } else if d < 0.11 { Some(eclairer(FER, if p.y > 0.0 { 1.6 } else { 1.0 })) } else { rai.then(|| eclairer(CLAIR, 0.90)) }
    })); }
    for k in 0..16 { let v = |k: i32| { let a = k as f32 / 16.0 * TAU; ou + Vec3::new(0.0, a.cos(), a.sin()) * (r - 0.01) }; let (a, b, e) = (v(k), v(k + 1), Vec3::X * 0.06); g.quad(a + e, a - e, b - e, b + e, eclairer(FER, 1.15)); }
}
/// Une corde tendue d'un point à l'autre.
pub fn corde(g: &mut Glaise, a: Vec3, b: Vec3, r: f32, c: Teinte) { let d = b - a; g.sous(a, Quat::from_rotation_arc(Vec3::Z, d.normalize()), |g| g.boite(Vec3::Z * d.length() / 2.0, Vec3::new(r, r, d.length()), c)); }

/// Le corps d'une charrette, sans ses roues : le plancher, les ridelles, l'essieu, et les brancards vers x, longs de `bras`.
pub fn caisse(g: &mut Glaise, l: f32, w: f32, bras: f32, graine: i32) {
    g.en(Peau::BoisCouche);
    for k in 0..5 { g.boite(Vec3::new(0.0, 0.0, w * ((k as f32 + 0.5) / 5.0 - 0.5)), Vec3::new(l, 0.11, w / 5.0 - 0.025), eclairer(rvb(0x8d6850), 0.86 + 0.28 * sort(k, graine, 62))); }
    g.boite(Vec3::new(-l * 0.13, -0.16, 0.0), Vec3::new(0.15, 0.13, w + 0.42), SOMBRE);
    for s in [-1.0, 1.0] {
        let z = s * (w / 2.0 - 0.02);
        g.boite(Vec3::new(0.0, 0.17, z), Vec3::new(l - 0.06, 0.17, 0.06), eclairer(BOIS, 1.05));
        g.boite(Vec3::new(0.0, 0.50, z), Vec3::new(l + 0.10, 0.10, 0.09), CLAIR);
        g.boite(Vec3::new(l / 2.0 + bras / 2.0 - 0.1, -0.02, s * w * 0.32), Vec3::new(bras, 0.10, 0.10), CLAIR);
    }
    g.en(Peau::Unie);
    for s in [-1.0, 1.0] { for k in 0..6 { g.boite(Vec3::new(-l / 2.0 + 0.10 + (l - 0.2) * k as f32 / 5.0, 0.24, s * (w / 2.0 + 0.02)), Vec3::new(0.09, 0.56, 0.07), SOMBRE); } }
}
/// Celle qu'on met en travers de la route quand un village se ferme : des ballots, des sacs, et de quoi caler les roues.
pub fn charrette() -> Glaise {
    let mut g = Glaise::default();
    g.sous(Vec3::Y * 0.86, Quat::IDENTITY, |g| caisse(g, 3.3, 1.5, 1.75, 3));
    for s in [-1.0, 1.0] { g.sous(Vec3::new(-0.43, 0.66, s * 0.94), Quat::from_rotation_y(FRAC_PI_2), |g| roue(g, Vec3::ZERO, 0.66)); }
    g.en(Peau::Paille);
    for (x, z, y) in [(-1.05, -0.05, 1.26), (0.0, 0.05, 1.28), (1.05, -0.05, 1.25), (-0.5, 0.0, 1.88), (0.55, 0.0, 1.86)] { g.boite(Vec3::new(x, y, z), Vec3::new(0.98, 0.62, 1.10), eclairer(rvb(0xc2a45f), 0.88 + 0.2 * sort((x * 10.0) as i32, 1, 62))); }
    g.en(Peau::Unie);
    for (x, y) in [(-1.05, 1.26), (0.0, 1.28), (1.05, 1.25), (-0.5, 1.88), (0.55, 1.86)] { for d in [-0.22, 0.22] { g.boite(Vec3::new(x + d, y, 0.0), Vec3::new(0.06, 0.645, 1.22), rvb(0x724c21)); } }
    // Une fourche plantée là, et deux pierres sous les roues.
    corde(&mut g, Vec3::new(1.35, 1.5, 0.3), Vec3::new(1.95, 2.95, 0.1), 0.07, CLAIR);
    for d in [-0.10, 0.0, 0.10] { corde(&mut g, Vec3::new(1.95 + d * 0.4, 2.93, 0.1), Vec3::new(2.08 + d * 1.4, 3.32, 0.1), 0.05, FER); }
    for (x, n) in [(0.28, 7), (-1.18, 8)] { flore::roche(&mut g, Vec3::new(x, 0.0, 1.0), 0.22, n, false, None); }
    g
}

/// Le long bateau, la proue vers z, posé sur l'eau.
pub fn bateau() -> Glaise {
    let mut g = Glaise::default();
    const N: i32 = 18;
    let large = |u: f32| 2.0 * (1.0 - u.abs().powf(2.6)).max(0.004).sqrt();
    let leve = |u: f32| 0.75 + 1.9 * u.abs().powi(5);
    let u = |k: i32| k as f32 / (N / 2) as f32 - 1.0;
    for k in 0..N {
        let (a, b) = (u(k), u(k + 1));
        for s in [-1.0f32, 1.0] {
            let pan = |g: &mut Glaise, q: [Vec3; 4], c: Teinte| if s < 0.0 { g.quad(q[0], q[1], q[2], q[3], c) } else { g.quad(q[1], q[0], q[3], q[2], c) };
            // Quatre virures à clins : chacune mord sur celle du dessous, et y fait son trait d'ombre.
            let bord = |u: f32, t: f32, d: f32| Vec3::new(s * (large(u) * (0.60 + 0.40 * t) + d), -0.35 + (leve(u) + 0.35) * t, u * 8.2);
            for v in 0..4 {
                let (t0, t1) = (v as f32 / 4.0, (v + 1) as f32 / 4.0);
                let c = if v == 3 { eclairer(rvb(0x8d2611), 0.92 + 0.12 * sort(k, v, 61)) } else { eclairer(BOIS, 0.66 + 0.18 * v as f32 + 0.16 * sort(k, v, 61)) };
                g.en(Peau::BoisCouche);
                pan(&mut g, [bord(a, t0, 0.05), bord(b, t0, 0.05), bord(b, t1, 0.0), bord(a, t1, 0.0)], c);
                g.en(Peau::Unie);
                if v > 0 { let e = Vec3::Y * 0.055; pan(&mut g, [bord(a, t0, 0.06) - e, bord(b, t0, 0.06) - e, bord(b, t0, 0.055) + e * 0.3, bord(a, t0, 0.055) + e * 0.3], if v == 3 { DORE } else { rvb(0x231413) }); }
            }
            let (p, q) = (Vec3::new(s * large(a), leve(a), a * 8.2), Vec3::new(s * large(b), leve(b), b * 8.2));
            let w = Vec3::X * s * 0.22;
            for (y, c) in [(0.07, CLAIR), (-0.04, SOMBRE)] { let h = Vec3::Y * y; if s > 0.0 { g.quad(p - w + h, q - w + h, q + h, p + h, c); } else { g.quad(p + h, q + h, q - w + h, p - w + h, c); } }
        }
        let (la, lb) = (large(a) * 0.86, large(b) * 0.86);
        g.en(Peau::BoisCouche).quad(Vec3::new(-la, 0.18, a * 8.2), Vec3::new(-lb, 0.18, b * 8.2), Vec3::new(lb, 0.18, b * 8.2), Vec3::new(la, 0.18, a * 8.2), eclairer(rvb(0x8d6850), 0.78 + 0.26 * sort(k, 4, 61)));
        g.en(Peau::Unie);
    }
    gueule(&mut g);
    // La poupe s'enroule sur elle-même.
    for k in 0..13 {
        let t = k as f32 / 12.0; let (a, r) = (t * 5.2 - 0.5, 0.72 * (1.0 - 0.72 * t));
        g.sous(Vec3::new(0.0, 3.55 + a.sin() * r - 0.1 * t, -7.85 - a.cos() * r), Quat::from_rotation_x(a), |g| g.boite(Vec3::ZERO, Vec3::new(0.30 - 0.10 * t, 0.34, 0.30 - 0.10 * t), if k % 3 == 2 { DORE } else { BOIS }));
    }
    for k in 0..4 { g.boite(Vec3::new(0.0, 1.9 + 0.40 * k as f32, -8.15 - 0.03 * k as f32), Vec3::new(0.32, 0.46, 0.44), eclairer(BOIS, 0.92 + 0.10 * (k % 2) as f32)); }
    for k in -4..=4i32 {
        let z = k as f32 * 1.35;
        let w = large(z / 8.2);
        g.en(Peau::BoisCouche).boite(Vec3::new(0.0, 0.46, z), Vec3::new(w * 1.7, 0.10, 0.34), CLAIR); g.en(Peau::Unie);
        // Un bouclier par rame, une couleur sur deux.
        for s in [-1.0f32, 1.0] {
            let n = k + (s > 0.0) as i32;
            g.sous(Vec3::new(s * (w + 0.08), 0.70, z), Quat::from_rotation_z(-s * FRAC_PI_2), |g| bouclier(g, 0.50, if n.rem_euclid(2) == 0 { ROUILLE } else { rvb(0xe8aa4d) }, n.rem_euclid(3)));
        }
    }
    // Ce qu'on a pris, au pied du mât : des tonneaux, un coffre, des sacs.
    for (x, z) in [(-0.62, -1.0), (-0.05, -1.15), (0.55, -0.95)] { g.fut(Vec3::new(x, 0.18, z), 0.25, 0.30, 0.34, 9, BOIS); g.fut(Vec3::new(x, 0.52, z), 0.30, 0.25, 0.34, 9, eclairer(BOIS, 1.08)); for y in [0.30, 0.70] { g.fut(Vec3::new(x, y, z), 0.31, 0.31, 0.06, 9, FER); } }
    g.boite(Vec3::new(0.62, 0.40, 1.95), Vec3::new(0.80, 0.42, 0.50), rvb(0x724c21)); g.boite(Vec3::new(0.62, 0.66, 1.95), Vec3::new(0.86, 0.12, 0.56), DORE);
    for (k, (x, z)) in [(-0.35, 1.72), (-0.78, 1.86), (-0.42, 2.10)].into_iter().enumerate() { sac(&mut g, Vec3::new(x, 0.20, z), jute(k as i32), k == 2); }
    // Le mât et ses cordages, la vergue, la voile à demi carguée qui se gonfle vers l'avant.
    g.en(Peau::BoisDebout).fut(Vec3::Y * 0.2, 0.17, 0.10, 7.6, 8, rvb(0xa37d60)); g.en(Peau::Unie);
    for (a, b) in [(Vec3::new(0.0, 7.5, 0.0), Vec3::new(0.0, 2.9, 7.9)), (Vec3::new(0.0, 7.5, 0.0), Vec3::new(0.0, 2.9, -7.9)), (Vec3::new(0.0, 7.0, 0.0), Vec3::new(1.95, 0.8, -1.8)), (Vec3::new(0.0, 7.0, 0.0), Vec3::new(-1.95, 0.8, -1.8)), (Vec3::new(3.6, 6.6, 0.2), Vec3::new(1.7, 0.9, -3.6)),
        (Vec3::new(-3.6, 6.6, 0.2), Vec3::new(-1.7, 0.9, -3.6))] { corde(&mut g, a, b, 0.05, rvb(0x9b763a)); }
    g.boite(Vec3::new(0.0, 6.6, 0.18), Vec3::new(7.5, 0.18, 0.18), SOMBRE);
    for k in -3..=3 {
        let c = if k % 2 == 0 { LIN } else { rvb(0x8d2611) };
        let x = |s: f32| (k as f32 + s) * 0.98;
        // Le bas remonte entre les ris qu'on a pris.
        let creux = |x: f32, t: f32| Vec3::new(x * (1.0 - 0.06 * t), 6.5 - (3.1 - 0.30 * (x * 3.2).cos()) * t, 0.25 + 1.05 * (t * 2.6).sin() * (1.0 - (x / 4.4).powi(2)));
        for j in 0..5 { for (sa, sb, pli) in [(-0.5, 0.0, 1.04), (0.0, 0.5, 0.92)] {
            let (t0, t1) = (j as f32 / 5.0, (j + 1) as f32 / 5.0);
            let ton = |t: f32| avec(eclairer(c, pli * (0.90 + 0.04 * j as f32) * if j == 0 { 0.80 } else { 1.0 }), 1.0 - 0.10 * t);
            let (a, b, d, e) = (creux(x(sa), t1), creux(x(sb), t1), creux(x(sb), t0), creux(x(sa), t0));
            let n = (b - a).cross(e - a).normalize();
            for (a, b, d, n) in [(a, b, d, n), (b, a, e, -n)] { g.feuille(a, b, d, n, [ton(t1), ton(t1), ton(t0)]); }
            for (a, d, e, n) in [(a, d, e, n), (d, b, e, -n)] { g.feuille(a, d, e, n, [ton(t1), ton(t0), ton(t0)]); }
        } }
    }
    g.sous(Vec3::new(0.0, 7.9, 0.0), Quat::from_rotation_y(-0.5), |g| oriflamme(g, Vec3::X * 0.05, 1.8, 0.42, rvb(0xa63c03)));
    g
}
/// Une de ses rames, qui sort de la coque vers l'ouest : le manche à l'origine, la pale au bout.
pub fn rame() -> Glaise {
    let mut g = Glaise::default();
    g.boite(Vec3::X * -1.3, Vec3::new(2.7, 0.09, 0.09), CLAIR);
    g.boite(Vec3::X * -2.8, Vec3::new(0.8, 0.06, 0.24), eclairer(CLAIR, 1.18));
    g
}
/// L'eau qu'il ouvre, l'étrave à l'origine. C'est l'eau du fleuve : on lui dit seulement qu'une rive passe là, et `matiere.wesl` y met l'écume.
pub fn sillage() -> Glaise {
    let mut g = Glaise::default();
    g.en(Peau::Onde);
    // Une crête, de part et d'autre de laquelle l'eau se calme.
    let mut crete = |v: &dyn Fn(f32) -> (Vec2, f32, f32)| for k in 0..12 {
        let ((p, l, f), (q, m, h)) = (v(k as f32 / 12.0), v((k + 1) as f32 / 12.0));
        let (p, q, eau) = (Vec3::new(p.x, 0.0, p.y), Vec3::new(q.x, 0.0, q.y), |k: f32| [k, 0.0, 0.0, 1.0]);
        for s in [-1.0, 1.0] {
            let (a, b) = (p + Vec3::X * s * l, q + Vec3::X * s * m);
            g.feuille(p, q, b, Vec3::Y, [eau(f), eau(h), eau(0.0)]);
            g.feuille(p, b, a, Vec3::Y, [eau(f), eau(0.0), eau(0.0)]);
        }
    };
    for s in [-1.0, 1.0] { crete(&|t| (Vec2::new(s * (0.25 + 5.0 * t), 0.5 - 17.0 * t), 0.70 + 0.95 * t, 1.0 - 0.9 * (t - 0.62).max(0.0))); }
    // Et ce que la poupe laisse derrière elle.
    crete(&|t| (Vec2::new(0.3 * (t * 9.0).sin(), -15.0 - 10.0 * t), 1.5 - 0.7 * t, 1.0 - 0.45 * t * t));
    g
}
/// L'étrave et sa bête : le cou qui se cambre, la gueule ouverte, la crête et les cornes.
fn gueule(g: &mut Glaise) {
    let cou = |t: f32| Vec3::new(0.0, 1.9 + 2.75 * t, 8.05 + 0.62 * (t * 2.9).sin() + 0.30 * t);
    for k in 0..9 {
        let (t, t1) = (k as f32 / 9.0, (k + 1) as f32 / 9.0);
        let (a, b) = (cou(t), cou(t1));
        let r = 0.42 - 0.12 * t;
        g.sous((a + b) / 2.0, Quat::from_rotation_arc(Vec3::Y, (b - a).normalize()), |g| {
            g.boite(Vec3::ZERO, Vec3::new(r, 0.36, r * 1.25), if k % 2 == 0 { BOIS } else { eclairer(BOIS, 1.18) });
            // Le poitrail doré, la crête rouge.
            g.boite(Vec3::Z * r * 0.62, Vec3::new(r * 0.62, 0.30, 0.10), if k % 2 == 0 { DORE } else { eclairer(DORE, 0.78) });
            g.boite(Vec3::new(0.0, 0.06, -r * 0.72), Vec3::new(0.09, 0.22, 0.24), ROUILLE);
        });
    }
    let tete = cou(1.0) + Vec3::new(0.0, 0.12, 0.10);
    g.sous(tete, Quat::from_rotation_x(0.10), |g| {
        g.boule(Vec3::ZERO, Vec3::new(0.29, 0.30, 0.38), eclairer(BOIS, 1.12));
        g.boite(Vec3::new(0.0, 0.03, 0.56), Vec3::new(0.34, 0.24, 0.74), eclairer(BOIS, 1.12));
        g.boite(Vec3::new(0.0, 0.18, 0.84), Vec3::new(0.30, 0.12, 0.18), eclairer(BOIS, 1.3));
        g.sous(Vec3::new(0.0, -0.16, 0.22), Quat::from_rotation_x(0.42), |g| { g.boite(Vec3::Z * 0.30, Vec3::new(0.28, 0.10, 0.62), BOIS); g.boite(Vec3::new(0.0, 0.08, 0.34), Vec3::new(0.12, 0.05, 0.62), rvb(0xa63c03)); });
        for s in [-1.0f32, 1.0] {
            for k in 0..4 { g.boite(Vec3::new(s * 0.13, -0.13, 0.36 + 0.16 * k as f32), Vec3::new(0.07, 0.13, 0.07), LIN); }
            g.boite(Vec3::new(s * 0.22, 0.13, 0.24), Vec3::new(0.10, 0.11, 0.14), rvb(0xf0c87a)); g.boite(Vec3::new(s * 0.265, 0.12, 0.27), Vec3::new(0.03, 0.09, 0.05), rvb(0x111019));
            g.boite(Vec3::new(s * 0.21, 0.24, 0.20), Vec3::new(0.14, 0.07, 0.30), DORE);
            for (k, (y, z, a)) in [(0.34, -0.14, -0.75f32), (0.55, -0.40, -0.35), (0.80, -0.52, 0.10)].into_iter().enumerate() {
                g.sous(Vec3::new(s * (0.17 + 0.05 * k as f32), y, z), Quat::from_rotation_x(a), |g| g.boite(Vec3::ZERO, Vec3::new(0.13 - 0.03 * k as f32, 0.32, 0.13 - 0.03 * k as f32), eclairer(LIN, 0.86 + 0.08 * k as f32)));
            }
        }
    });
}
/// Une pointe d'étoffe au bout d'une hampe, qui claque vers la droite. `ou` est le haut de son guindant.
fn oriflamme(g: &mut Glaise, ou: Vec3, l: f32, h: f32, c: Teinte) {
    let n = Vec3::new(0.0, 0.5, 1.0).normalize();
    for k in 0..5 {
        let (a, b) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
        let v = |t: f32, haut: bool| ou + Vec3::new(l * t, if haut { -0.32 * h * t } else { -h + 0.36 * h * t } + 0.10 * h * (t * 7.0).sin(), 0.0);
        let ton = |t: f32| avec(eclairer(c, [1.0, 0.80, 1.06, 0.84, 1.0][k]), 1.0 - 0.12 * t);
        g.feuille(v(a, false), v(b, false), v(b, true), n, [ton(a), ton(b), ton(b)]);
        g.feuille(v(a, false), v(b, true), v(a, true), n, [ton(a), ton(b), ton(a)]);
    }
}
/// Un écu rond, le bossage vers le haut : un cercle peint, en deux moitiés ou en quartiers.
fn bouclier(g: &mut Glaise, r: f32, c: Teinte, genre: i32) {
    g.fut(Vec3::NEG_Y * 0.04, r + 0.03, r + 0.03, 0.07, 12, FER);
    let v = |k: i32, r: f32| { let a = k as f32 / 12.0 * TAU; Vec3::new(a.sin() * r, 0.035 + 0.10 * (1.0 - r / 0.5), a.cos() * r) };
    for k in 0..12 {
        let peint = match genre { 0 => k < 6, 1 => k / 3 % 2 == 0, _ => true };
        let (dehors, dedans) = if peint { (c, if genre == 2 { LIN } else { c }) } else { (LIN, LIN) };
        g.quad(v(k, r * 0.55), v(k, r), v(k + 1, r), v(k + 1, r * 0.55), dehors);
        g.tri(v(0, 0.0), v(k, r * 0.55), v(k + 1, r * 0.55), dedans);
    }
    g.fut(Vec3::Y * 0.10, 0.15, 0.08, 0.10, 8, rvb(0x9d9792));
}

fn boeuf(g: &mut Glaise, x: f32, robe: Teinte, tache: bool) {
    let sombre = eclairer(robe, 0.62);
    g.boule(Vec3::new(x, 1.04, 3.35), Vec3::new(0.44, 0.48, 1.02), robe);
    g.boule(Vec3::new(x, 1.28, 3.98), Vec3::new(0.38, 0.42, 0.52), eclairer(robe, 1.06));
    g.boule(Vec3::new(x, 1.14, 4.68), Vec3::new(0.24, 0.27, 0.40), robe);
    g.boule(Vec3::new(x, 1.02, 5.00), Vec3::new(0.18, 0.17, 0.17), rvb(0xcbaf8c));
    if tache { for (y, z, r) in [(1.32, 3.05, 0.30), (1.12, 3.62, 0.24), (1.36, 4.72, 0.13)] { for s in [-1.0, 1.0] { g.boule(Vec3::new(x + s * 0.24, y, z), Vec3::new(0.22, r * 0.72, r), LIN); } } }
    for s in [-1.0f32, 1.0] {
        g.sous(Vec3::new(x + s * 0.20, 1.34, 4.62), Quat::from_rotation_z(-s * 1.15), |g| g.boite(Vec3::Y * 0.16, Vec3::new(0.11, 0.32, 0.11), LIN));
        g.sous(Vec3::new(x + s * 0.48, 1.46, 4.64), Quat::from_rotation_z(-s * 0.15), |g| g.boite(Vec3::Y * 0.12, Vec3::new(0.08, 0.26, 0.08), rvb(0x3b3941)));
        g.boule(Vec3::new(x + s * 0.30, 1.20, 4.52), Vec3::new(0.14, 0.07, 0.09), sombre);
        g.boite(Vec3::new(x + s * 0.21, 1.20, 4.88), Vec3::splat(0.08), rvb(0x111019));
        for z in [2.65, 4.02] { g.fut(Vec3::new(x + s * 0.24, 0.14, z), 0.09, 0.15, 0.64, 7, eclairer(robe, 0.82)); g.fut(Vec3::new(x + s * 0.24, 0.0, z), 0.12, 0.10, 0.15, 7, rvb(0x2b2a33)); }
    }
    corde(g, Vec3::new(x, 1.30, 2.36), Vec3::new(x + 0.06, 0.62, 2.22), 0.07, sombre);
    g.boule(Vec3::new(x + 0.07, 0.52, 2.21), Vec3::new(0.08, 0.16, 0.08), rvb(0x231413));
}

/// La charrette de l'impôt, ses deux bœufs, et l'arbre scié devant eux.
pub fn attelage() -> Glaise {
    let mut g = Glaise::default();
    for s in [-1.0, 1.0] { for z in [-0.98, 0.95] { roue(&mut g, Vec3::new(s * 1.14, 0.60, z), 0.60); } }
    for z in [-0.98, 0.95] { g.boite(Vec3::new(0.0, 0.60, z), Vec3::new(2.3, 0.14, 0.14), SOMBRE); }
    // La caisse est faite pour porter de l'or : du chêne, des ferrures, des clous.
    g.en(Peau::BoisCouche);
    for k in 0..5 { g.boite(Vec3::new(-0.8 + 0.4 * k as f32, 0.88, 0.0), Vec3::new(0.38, 0.14, 3.7), eclairer(BOIS, 0.95 + 0.3 * sort(k, 1, 62))); }
    for s in [-1.0, 1.0] { for (y, c) in [(1.02, 0.96), (1.24, 1.14)] { g.boite(Vec3::new(s * 0.99, y, 0.0), Vec3::new(0.09, 0.21, 3.7), eclairer(rvb(0x7b5743), c)); } g.boite(Vec3::new(s * 1.01, 1.39, 0.0), Vec3::new(0.15, 0.09, 3.8), CLAIR); }
    g.en(Peau::Unie);
    for s in [-1.0, 1.0] { for k in 0..5 { let z = -1.68 + 0.84 * k as f32; g.boite(Vec3::new(s * 1.05, 1.12, z), Vec3::new(0.05, 0.54, 0.13), FER); for y in [0.95, 1.28] { g.boite(Vec3::new(s * 1.08, y, z), Vec3::new(0.04, 0.07, 0.06), rvb(0x9d9792)); } } }
    // La bâche, creusée entre ses arceaux.
    let arc = |k: i32, z: f32| { let a = (k as f32 / 8.0 - 0.5) * PI; let r = 1.0 - 0.075 * ((z + 1.6) / 0.8 * PI).sin().abs(); Vec3::new(a.sin() * r, 1.40 + a.cos() * r * 1.05, z) };
    for j in 0..16 { for k in 0..8 {
        let (z0, z1) = (-1.6 + 0.2 * j as f32, -1.4 + 0.2 * j as f32);
        let c = eclairer(if j / 4 % 2 == 0 { rvb(0xcbaf8c) } else { rvb(0xb69472) }, 0.96 + 0.10 * sort(j / 2, k, 62));
        g.quad(arc(k, z1), arc(k + 1, z1), arc(k + 1, z0), arc(k, z0), c);
    } }
    for j in 0..5 { let z = -1.6 + 0.8 * j as f32; for k in 0..8 { let (a, b) = (arc(k, z), arc(k + 1, z)); corde(&mut g, a, b, 0.09, rvb(0x8d6850)); } for s in [-1.0, 1.0] { corde(&mut g, Vec3::new(s * 1.0, 1.55, z), Vec3::new(s * 1.10, 1.16, z), 0.05, CORDE); } }
    for z in [-1.52, 1.52] { for k in 0..8 { let (a, b, m) = (arc(k, z) * Vec3::new(0.92, 1.0, 1.0), arc(k + 1, z) * Vec3::new(0.92, 1.0, 1.0), Vec3::new(0.0, 1.40, z)); g.tri(m, a, b, rvb(0x231413)); g.tri(m, b, a, rvb(0x231413)); } }
    // Le coffre, qu'on devine au fond, et le fanion du seigneur.
    g.boite(Vec3::new(0.0, 1.22, -1.60), Vec3::new(0.95, 0.50, 0.40), rvb(0x5c391a)); g.boite(Vec3::new(0.0, 1.50, -1.62), Vec3::new(1.0, 0.12, 0.46), DORE); g.boite(Vec3::new(0.0, 1.30, -1.82), Vec3::new(0.16, 0.18, 0.06), rvb(0xf0c87a));
    g.fut(Vec3::new(-0.92, 1.4, -1.72), 0.05, 0.04, 1.75, 5, CLAIR);
    let n = Vec3::new(0.7, 0.4, 0.6).normalize();
    for k in 0..4 {
        let v = |t: f32, h: bool| Vec3::new(-0.92, if h { 3.12 - 0.10 * t } else { 2.46 + 0.26 * t }, -1.74 - 0.95 * t);
        let (a, b) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
        let c = avec(eclairer(rvb(0xa63c03), [1.0, 0.80, 1.05, 0.86][k]), 1.0 - 0.10 * b);
        for q in [[v(a, false), v(b, false), v(b, true)], [v(a, false), v(b, true), v(a, true)], [v(b, false), v(a, false), v(b, true)], [v(b, true), v(a, false), v(a, true)]] { g.feuille(q[0], q[1], q[2], n, [c; 3]); }
    }
    g.en(Peau::BoisCouche).boite(Vec3::new(0.0, 0.85, 3.2), Vec3::new(0.14, 0.14, 3.2), BOIS); g.en(Peau::Unie);
    boeuf(&mut g, -0.62, rvb(0x7b5743), false);
    boeuf(&mut g, 0.62, rvb(0xa37d60), true);
    g.boite(Vec3::new(0.0, 1.70, 4.2), Vec3::new(1.95, 0.17, 0.20), CLAIR);
    for x in [-0.62, 0.62] { for s in [-0.30, 0.30] { g.boite(Vec3::new(x + s, 1.48, 4.2), Vec3::new(0.06, 0.42, 0.08), CORDE); } }
    for s in [-1.0, 1.0] {
        g.boite(Vec3::new(s * 1.12, 1.95, 1.75), Vec3::new(0.08, 1.2, 0.08), SOMBRE); g.boite(Vec3::new(s * 1.12, 2.50, 1.88), Vec3::new(0.07, 0.07, 0.36), SOMBRE); g.boite(Vec3::new(s * 1.12, 2.42, 1.98), Vec3::new(0.26, 0.07, 0.26), FER);
        g.boite(Vec3::new(s * 1.12, 2.24, 1.98), Vec3::new(0.20, 0.30, 0.20), LANTERNE); g.boite(Vec3::new(s * 1.12, 2.06, 1.98), Vec3::new(0.26, 0.07, 0.26), FER);
    }
    // L'arbre : la souche claire du côté du chemin, la tête dans le fossé.
    g.sous(Vec3::new(0.6, 0.36, 7.0), Quat::from_rotation_y(0.08) * Quat::from_rotation_z(FRAC_PI_2), |g| {
        g.en(Peau::BoisCouche).fut(Vec3::Y * -4.4, 0.36, 0.20, 6.4, 9, rvb(0x674738)); g.en(Peau::Unie);
        for (r, c) in [(0.33, 0xc2a45f), (0.21, 0x9b763a), (0.12, 0xd5bb75)] { g.fut(Vec3::Y * (-4.44 - 0.02 * (0.33 - r) * 10.0), r, r, 0.05, 9, rvb(c)); }
        for k in 0..5 { let a = k as f32 * 2.4; g.sous(Vec3::new(a.sin() * 0.2, -2.6 + 0.75 * k as f32, a.cos() * 0.2), Quat::from_rotation_y(a) * Quat::from_rotation_x(0.9), |g| g.fut(Vec3::ZERO, 0.09, 0.05, 0.5, 5, rvb(0x54382d))); }
        g.en(Peau::Feuillage);
        for k in 0..9 { let (a, t) = (k as f32 * 2.4, k as f32 / 8.0); g.boule(Vec3::new((a.sin() * 0.7).max(-0.15), 0.9 + 3.2 * t, a.cos() * 0.75 * (1.0 - 0.4 * t)), Vec3::new(0.62, 0.78, 0.66) * (1.0 - 0.28 * t), avec(eclairer(rvb(0x56713b), 0.86 + 0.24 * sort(k, 4, 62)), 0.95)); }
        g.en(Peau::Unie);
    });
    g
}

/// Le chariot du bélier et son toit de peaux mouillées. Le tronc pend dessous, à part.
pub fn belier() -> Glaise {
    let mut g = Glaise::default();
    for s in [-1.0f32, 1.0] {
        for z in [-1.7, -0.57, 0.57, 1.7] { roue(&mut g, Vec3::new(s * 1.08, 0.46, z), 0.46); }
        g.en(Peau::BoisCouche).boite(Vec3::new(s * 0.88, 0.58, 0.0), Vec3::new(0.18, 0.24, 4.5), eclairer(BOIS, 1.1));
        g.en(Peau::Unie);
        for z in [-1.8, 0.0, 1.8] {
            g.boite(Vec3::new(s * 0.88, 1.35, z), Vec3::new(0.16, 1.6, 0.16), BOIS);
            corde(&mut g, Vec3::new(s * 0.88, 1.35, z), Vec3::new(s * 0.88, 2.0, z + 0.45), 0.10, SOMBRE);
            corde(&mut g, Vec3::new(0.0, 2.72, z), Vec3::new(s * 0.40, 1.20, z), 0.07, CORDE);
        }
        // Chaque peau a sa couleur, déborde sur la suivante, et pend en lambeaux.
        for j in 0..4 { for r in 0..3 {
            let p = |t: f32, z: f32| Vec3::new(s * 1.30 * (1.0 - t), 2.02 + 0.80 * t + 0.04 * (j % 2) as f32 - 0.07 * (t * PI).sin(), z);
            let (t0, t1, z0, z1) = (r as f32 / 3.0, (r + 1) as f32 / 3.0, -2.15 + 1.05 * j as f32, -1.02 + 1.05 * j as f32);
            let robe = [rvb(0x7b5743), rvb(0x54382d), rvb(0x8d6850), rvb(0x5d595e)][(sort(j * 3 + r / 2, s as i32, 63) * 3.99) as usize];
            let m = (z0 + z1) / 2.0;
            for (za, zb, k) in [(z0, m, 0.96), (m, z1, 1.08)] {
                let (q, c) = ([p(t0, za), p(t0, zb), p(t1, zb), p(t1, za)], eclairer(robe, k * (1.04 - 0.08 * r as f32)));
                if s < 0.0 { g.quad(q[0], q[1], q[2], q[3], c); } else { g.quad(q[1], q[0], q[3], q[2], c); }
            }
            if r == 0 {
                for k in 0..4 {
                    let (a, b) = (z0 + (z1 - z0) * k as f32 / 4.0, z0 + (z1 - z0) * (k + 1) as f32 / 4.0); let bout = p(0.0, (a + b) / 2.0) - Vec3::new(-s * 0.03, 0.18 + 0.22 * sort(j * 4 + k, s as i32, 64), 0.0); let n = Vec3::new(s, 0.4, 0.3).normalize();
                    for (a, b) in [(a, b), (b, a)] { g.feuille(p(0.0, a), bout, p(0.0, b), n, [eclairer(robe, 0.84); 3]); }
                }
            }
        } }
    }
    g.en(Peau::BoisCouche).boite(Vec3::Y * 2.88, Vec3::new(0.20, 0.18, 4.5), SOMBRE); g.en(Peau::Unie);
    // Deux flèches que les assiégés y ont laissées.
    for (x, y, z, a) in [(0.62, 2.52, 0.9, 0.5f32), (-0.80, 2.42, -0.4, -0.4)] { g.sous(Vec3::new(x, y, z), Quat::from_rotation_z(a) * Quat::from_rotation_x(0.4), |g| { g.boite(Vec3::Y * 0.30, Vec3::new(0.05, 0.62, 0.05), CLAIR); g.boite(Vec3::Y * 0.56, Vec3::new(0.15, 0.18, 0.05), LIN); }); }
    g
}

/// Un chêne entier, ferré au bout d'une tête de bélier. Quelqu'un lui a peint des yeux.
pub fn tronc() -> Glaise {
    let mut g = Glaise::default();
    g.sous(Vec3::new(0.0, 1.15, -2.9), Quat::from_rotation_x(FRAC_PI_2), |g| {
        g.en(Peau::BoisCouche).fut(Vec3::ZERO, 0.36, 0.42, 6.0, 10, CLAIR); g.en(Peau::Unie);
        for y in [1.1, 2.9, 4.7] { g.fut(Vec3::Y * y, 0.44, 0.45, 0.14, 10, FER); }
        g.fut(Vec3::Y * 5.6, 0.50, 0.55, 0.60, 10, rvb(0x716d70));
        g.fut(Vec3::Y * 6.2, 0.55, 0.34, 0.40, 10, rvb(0x888182));
        g.fut(Vec3::Y * 6.6, 0.34, 0.24, 0.16, 10, rvb(0xb3ada5));
    });
    for s in [-1.0f32, 1.0] {
        // Les cornes s'enroulent de chaque côté.
        for k in 0..9 {
            let (a, r) = (k as f32 * 0.62 + 0.6, 0.40 - 0.026 * k as f32);
            g.sous(Vec3::new(s * (0.50 + 0.022 * k as f32), 1.42 + a.cos() * r - 0.1, 3.0 - a.sin() * r), Quat::from_rotation_x(a), |g| g.boite(Vec3::ZERO, Vec3::new(0.17 - 0.008 * k as f32, 0.17 - 0.010 * k as f32, 0.30), rvb(if k % 2 == 0 { 0x5d595e } else { 0x888182 })));
        }
        g.boite(Vec3::new(s * 0.30, 1.56, 3.30), Vec3::new(0.24, 0.24, 0.22), LIN);
        g.boite(Vec3::new(s * 0.32, 1.58, 3.40), Vec3::new(0.12, 0.13, 0.12), rvb(0x111019));
    }
    g
}

/// Appuyée contre les pieux, le pied en arrière.
pub fn echelle() -> Glaise {
    let mut g = Glaise::default();
    g.sous(Vec3::new(0.0, 0.0, -1.7), Quat::from_rotation_x(0.42), |g| {
        g.en(Peau::BoisDebout);
        for x in [-0.38, 0.38] { g.fut(Vec3::new(x, 0.0, 0.0), 0.085, 0.065, 4.3, 6, rvb(0x8d6850)); }
        g.en(Peau::Unie);
        for k in 0..8 { let y = 0.35 + 0.50 * k as f32; g.boite(Vec3::new(0.0, y, 0.03), Vec3::new(0.90, 0.10, 0.10), eclairer(rvb(0xb69472), 0.88 + 0.2 * sort(k, 1, 63))); for x in [-0.38, 0.38] { g.boite(Vec3::new(x, y, 0.02), Vec3::new(0.21, 0.13, 0.21), CORDE); } }
        for x in [-0.38, 0.38] { g.sous(Vec3::new(x, 4.26, 0.0), Quat::from_rotation_x(0.9), |g| g.boite(Vec3::Y * 0.14, Vec3::new(0.08, 0.32, 0.08), FER)); }
    });
    g
}

/// Un bâton planté, un chiffon qui tire vers la droite, plus passé au milieu.
pub fn fanion(notre: bool) -> Glaise {
    let mut g = Glaise::default();
    let c = if notre { DORE } else { ROUILLE };
    for k in 0..5 { let a = k as f32 / 5.0 * TAU; g.boite(Vec3::new(a.cos() * 0.17, 0.05, a.sin() * 0.17), Vec3::new(0.16, 0.12, 0.16), rvb(0x5d595e)); }
    g.fut(Vec3::ZERO, 0.07, 0.055, 2.5, 6, CLAIR);
    g.boite(Vec3::Y * 2.54, Vec3::splat(0.14), FER);
    let bord = |t: f32| (Vec3::new(0.05 + 1.25 * t, 2.44 - 0.18 * t, 0.10 * (t * 5.0).sin()), Vec3::new(0.05 + 1.25 * t, 1.58 + 0.30 * t, 0.10 * (t * 5.0).sin()));
    for k in 0..6 {
        let ((a, b), (d, e)) = (bord(k as f32 / 6.0), bord((k + 1) as f32 / 6.0));
        let ton = |t: f32| avec(eclairer(c, [1.0, 0.82, 0.94, 1.10, 0.84, 0.98][k]), 1.0 - 0.12 * t);
        let (n, p, q) = (Vec3::new(0.0, 0.5, 1.0).normalize(), ton(k as f32 / 6.0), ton((k + 1) as f32 / 6.0));
        // Le bout est fendu en deux pointes.
        if k == 5 { let m = (a + b) / 2.0; let creux = m.lerp((d + e) / 2.0, 0.15); g.feuille(m, creux, a, n, [p; 3]); g.feuille(creux, d, a, n, [p, q, p]); g.feuille(b, creux, m, n, [p; 3]); g.feuille(b, e, creux, n, [p, q, p]); continue; }
        g.feuille(b, e, d, n, [p, q, q]);
        g.feuille(b, d, a, n, [p, q, p]);
    }
    g
}

/// Ceux qui n'ont pas vécu : un homme, une femme, un enfant. On voit le jour au travers, et ils n'ont pas de pieds.
pub fn ombre(qui: usize) -> Glaise {
    let mut g = Glaise::default();
    const TETE: [&str; 9] = [".....cccccc.....", "....cbaaaabc....", "...cbaabbaabc...", "...cbaccccabc...", "...cbeecceebc...", "...cbecccceb....", "....cbccccbc....", ".....cbeebc.....", ".....ccbbcc....."];
    const LONGS: [&str; 9] = [".....cccccc.....", "....cbaaaabc....", "...cbaabbaabc...", "...cabccccbac...", "...cabeecceebc..", "...cabeccceac...", "...cabccccbac...", "...cabbeebbac...", "...cbabccbabc..."];
    const CORPS: [&str; 18] = ["...ccbbccbbcc...", "..cbaabbbbaabc..", ".cbaabbccbbaabc.", ".cbabbcccccbabc.", ".cbabcbbbbcbabc.", ".cbabcbaabcbabc.", ".cbbacbaabcabbc.", "..cbbacbbcabbc..", "..ccbbaaaabbcc..", "...ccbbaabbcc...", "...cbccbbccbc...", "...cbaccccabc...",
        "...cbabccbabc...", "...cbabccbabc...", "..cbaabccbaabc..", "..cbabbccbbabc..", "..cbabccccbabc..", "..cbabccccbabc.."];
    let (tete, enfant) = (if qui == 1 { LONGS } else { TETE }, qui == 2);
    let lignes: Vec<&str> = tete.iter().copied().chain(CORPS.iter().copied().take(if enfant { 9 } else { 18 })).collect();
    let n = lignes.len() as i32;
    g.en(Peau::Peinte);
    g.dessin(Vec3::Y * 0.10, (16, n), |i, j| {
        // Un pixel sur deux s'en va vers le bas : c'est ainsi qu'un dessin dit la transparence.
        let bas = j - (n - 9);
        if bas >= 0 && (bas > 6 && sort(i / 2, qui as i32, 172) > 0.45 || (i + j) % 2 == 0 && bas > 1 || bas > 4 && sort(i, j, 173) > 0.60) { return None; }
        Some(avec(rvb(match lignes[j as usize].as_bytes()[i as usize] { b'a' => 0x61799c, b'b' => 0x405179, b'c' => 0x293156, b'e' => 0x070517, _ => return None }), 4.1))
    });
    g
}

/// Là où l'on a trouvé un mort : l'herbe brune, un drap plié, une chandelle dans son bol.
pub fn trace() -> Glaise {
    let mut g = Glaise::default();
    let brun = [rvb(0x3f281d), rvb(0x573826)];
    for (n, (x, z, r)) in [(0.0, 0.0, 0.80), (0.60, -0.28, 0.34), (-0.62, 0.30, 0.30)].into_iter().enumerate() {
        let v = |k: i32| { let a = k as f32 / 12.0 * std::f32::consts::TAU; let r = r * (0.75 + 0.35 * sort(k % 12, n as i32, 71)); Vec3::new(x + a.sin() * r, 0.03 + 0.006 * n as f32, z + a.cos() * r * 0.7) };
        for k in 0..12 { g.feuille(Vec3::new(x, 0.03 + 0.006 * n as f32, z), v(k), v(k + 1), Vec3::Y, [brun[n % 2]; 3]); }
    }
    g.boite(Vec3::new(-0.14, 0.09, -0.04), Vec3::new(0.84, 0.10, 0.52), rvb(0xbdb7b0));
    g.boite(Vec3::new(-0.22, 0.17, -0.07), Vec3::new(0.60, 0.08, 0.36), rvb(0xf4ecd8));
    g.fut(Vec3::new(0.74, 0.0, 0.32), 0.17, 0.12, 0.10, 6, rvb(0x8f643d));
    g.fut(Vec3::new(0.74, 0.10, 0.32), 0.06, 0.06, 0.20, 5, rvb(0xf4ecd8));
    g.flamme(Vec3::new(0.74, 0.28, 0.34), (4, 6), false);
    g
}

/// La colline où l'on a creusé : des ressauts de roche, de l'herbe sur le replat, deux sapins ; et le trou, qu'on a étayé, avec ses rails et ce qu'on en sort.
pub fn colline(g: &mut Glaise, b: &Batiment, (mur, monte): (f32, f32)) -> Option<Vec3> {
    let z = b.zone;
    let (l, h, sommet) = (z.l as f32, z.h as f32, mur + monte);
    // Une bosse, jamais une boîte : son bord avance et recule, et rien n'en suit l'emprise. La pente casse en marches, où la terre tient.
    let (ici, la) = (|x: f32, y: f32, k: f32| terre::bruit(x + z.x as f32, y + z.y as f32, k), z.x as f32 * 3.1);
    let haut = |x: f32, y: f32| {
        let (u, w) = (x * 2.0 / l - 1.0, y * 2.0 / h - 1.0);
        let (a, large) = (w.atan2(u), 0.76 + 0.36 * terre::bruit(la + 2.2 * w.atan2(u).cos(), la + 2.2 * w.atan2(u).sin(), 1.0));
        let d = (u.abs().powf(2.7) + w.abs().powf(2.7)).powf(0.37) / (large + 0.05 * (a * 9.0 + la).sin()) + 0.16 * (ici(x, y, 1.6) - 0.5);
        let dos = sommet * (1.0 - d.min(1.0).powf(2.8)).max(0.0).powf(0.58) * (0.74 + 0.52 * ici(x, y, 3.4));
        (dos * 0.45 + (dos / 0.95).floor() * 0.95 * 0.55).max(0.02)
    };
    let seuil = (b.porte.0.clamp(z.x, z.x + z.l - 1), b.porte.1.clamp(z.y, z.y + z.h - 1));
    let sens = ((b.porte.0 - seuil.0) as f32, (b.porte.1 - seuil.1) as f32);
    // Devant la bouche, on a tout dégagé.
    let entree = Vec2::new((seuil.0 - z.x) as f32 + 0.5, (seuil.1 - z.y) as f32 + 0.5);
    let degage = |x: f32, y: f32| { let d = Vec2::new(x, y) - entree; d.dot(Vec2::new(sens.0, sens.1)) > -0.85 && d.dot(Vec2::new(sens.1, sens.0)).abs() < 0.98 };
    // Le talus d'herbe, qui déborde un peu de l'emprise : d'un mètre au plus.
    let talus = |x: f32, y: f32| { let e = x.min(l - x).min(y).min(h - y) + 0.45 + 0.9 * (ici(x, y, 1.3) - 0.5); let e = (e / 1.3).clamp(0.0, 1.0); if degage(x, y) { 0.0 } else { 0.40 * e * e * (3.0 - 2.0 * e) } };
    let haut = |x: f32, y: f32| if degage(x, y) { 0.02 } else { haut(x, y) };
    g.aller(decor::lieu(z.x as f32, z.y as f32), Quat::IDENTITY);
    let n = 2;
    let v = |i: i32, j: i32| {
        let d = |k: i32, axe: i32| k as f32 / n as f32 + 0.30 * (sort(z.x * n + i, z.y * n + j, axe) - 0.5);
        let (x, y) = (d(i, 66), d(j, 67));
        Vec3::new(x, haut(x, y).max(talus(x, y)), y)
    };
    for j in -n..(z.h + 1) * n { for i in -n..(z.l + 1) * n {
        let (a, b, c, d) = (v(i, j + 1), v(i + 1, j + 1), v(i + 1, j), v(i, j));
        for (k, t) in [[a, b, c], [a, c, d]].into_iter().enumerate() {
            if t.iter().all(|v| v.y < 0.03) { continue; }
            // Sur le talus, tout est vert ; sur la roche, la mousse ne prend que le dos.
            let vert = t.iter().all(|v| v.y < 0.46);
            g.en(Peau::Roc).pente = if vert { (Vec3::NEG_Y * 9.0, Vec3::Y / 8.0) } else { (Vec3::ZERO, Vec3::Y / sommet) };
            g.tri(t[0], t[1], t[2], eclairer(rvb(0x7d7a80), 0.88 + 0.22 * sort(z.x + i * 2 + k as i32, z.y + j, 68)));
        }
    } }
    g.en(Peau::Unie);
    for (x, y, k) in [(0.24, 0.34, 0.52), (0.36, 0.22, 0.40), (0.80, 0.40, 0.46)] { let (x, y) = (x * l, y * h); flore::sapin(g, Vec3::new(x, haut(x, y) - 0.15, y), k, (x * 7.0) as i32); }
    // Des éboulis et des buissons en noient le pied, et prennent les coins, où l'on ne passe pas.
    for k in 0..26 {
        let a = (k as f32 + 0.6 * sort(k, 4, 174)) / 26.0 * TAU;
        let bord = 0.90 + 0.10 * sort(k, 5, 174);
        let (x, y) = (l * (0.5 + 0.5 * a.cos().signum() * a.cos().abs().powf(0.62) * bord), h * (0.5 + 0.5 * a.sin().signum() * a.sin().abs().powf(0.62) * bord));
        if (Vec2::new(x, y) - entree).length() < 3.4 || haut(x, y) > 0.6 { continue; }
        let pied = talus(x, y) - 0.06;
        let r = 0.34 + 0.62 * sort(k, 6, 174).powi(2);
        if k % 3 == 0 {
            g.en(Peau::Feuillage);
            for n in 0..3 { let d = Vec3::new(0.42 * (n as f32 - 1.0), 0.0, 0.16 * sort(k, n, 178)); g.boule(Vec3::new(x, pied + 0.28 + 0.12 * (n % 2) as f32, y) + d, Vec3::new(0.46, 0.40, 0.40), avec(eclairer(rvb(0x4f7a36), 0.80 + 0.3 * sort(k, n, 179)), 0.97)); }
            g.en(Peau::Unie);
        }
        else { flore::roche(g, Vec3::new(x, pied, y), r, k + 90, true, None); }
        if k % 4 == 1 { flore::sapin(g, Vec3::new(x + 0.4, pied, y - 0.5), 0.34 + 0.24 * sort(k, 7, 174), k + 30); }
    }
    for k in 0..12 { let (x, y) = (l * (0.15 + 0.7 * sort(k, 1, 174)), h * (0.12 + 0.6 * sort(k, 2, 174))); flore::touffe(g, Vec3::new(x, haut(x, y) - 0.04, y), 0.30, [rvb(0x345431), rvb(0x56713b), rvb(0x7f924c)], k); }
    let ou = decor::lieu(seuil.0 as f32 + 0.5 + sens.0 * 0.5, seuil.1 as f32 + 0.5 + sens.1 * 0.5);
    let tour = Quat::from_rotation_y(sens.0.atan2(sens.1));
    g.aller(ou, tour);
    // Des blocs encadrent l'entrée ; dedans, trois cadres qui s'enfoncent dans le noir.
    for (x, y, d, r, n) in [(-2.35, 0.0, -1.10, 1.05, 3), (2.45, 0.0, -1.20, 1.10, 5), (-0.85, 2.42, -0.95, 0.72, 9), (0.90, 2.45, -0.95, 0.76, 12), (0.05, 2.55, -1.25, 1.0, 15), (-3.0, 0.0, -0.05, 0.42, 21), (3.35, 0.0, -0.05, 0.38, 27)] { flore::roche(g, Vec3::new(x, y, d), r, n, true, None); }
    g.boite(Vec3::new(0.0, 1.15, -0.90), Vec3::new(1.8, 2.3, 1.5), rvb(0x111019));
    g.dessin(Vec3::new(0.0, 0.0, -0.14), (28, 29), |i, j| {
        let (d, sol) = ((i - 14).abs().min((i - 13).abs()), 28 - j);
        Some(if (d == 9 || d < 10 && j == 8) && j > 7 { rvb(0x432b24) } else if (d == 5 || d < 6 && j == 13) && j > 12 && sol > 4 { rvb(0x231413) } else if sol < 5 && d < 12 { [rvb(0x3b3941), rvb(0x2b2a33), rvb(0x2b2a33), rvb(0x1e1d26), rvb(0x1e1d26)][sol as usize] } else { rvb(0x111019) })
    });
    g.en(Peau::BoisDebout);
    for x in [-1.02, 1.02] { g.boite(Vec3::new(x, 1.2, 0.0), Vec3::new(0.32, 2.4, 0.32), CLAIR); }
    g.en(Peau::BoisCouche).boite(Vec3::new(0.0, 2.52, 0.02), Vec3::new(3.0, 0.38, 0.40), rvb(0xa37d60));
    g.en(Peau::Unie);
    for s in [-1.0f32, 1.0] { g.sous(Vec3::new(s * 0.86, 1.85, 0.10), Quat::from_rotation_z(s * 0.72), |g| g.boite(Vec3::Y * 0.20, Vec3::new(0.15, 0.78, 0.15), BOIS)); g.boite(Vec3::new(s * 1.02, 2.52, 0.24), Vec3::splat(0.13), FER); }
    // La lampe, au bout de sa chaîne.
    g.boite(Vec3::new(0.52, 2.22, 0.14), Vec3::new(0.04, 0.26, 0.04), FER); g.boite(Vec3::new(0.52, 2.08, 0.14), Vec3::new(0.26, 0.06, 0.24), FER); g.boite(Vec3::new(0.52, 1.92, 0.14), Vec3::new(0.20, 0.26, 0.18), LANTERNE);
    // Les rails sortent sur leurs traverses, et s'arrêtent dans la terre remuée.
    g.nappe(Vec3::new(0.0, 0.015, 0.0), (22, 15), |i, j| ((i as f32 - 10.5).abs() / 11.0 + 0.25 * sort(i, j, 175) + 0.45 * (j as f32 / 15.0).powi(3) < 0.98).then(|| if sort(i, j, 176) > 0.9 { rvb(0x716d70) } else if j % 4 == 1 && (3..19).contains(&i) { rvb(0x7b5743) } else if j % 4 == 2
        && (3..19).contains(&i) { rvb(0x432b24) } else { rvb(0x4b494f) }));
    for x in [-0.40, 0.40] { g.boite(Vec3::new(x, 0.05, 0.60), Vec3::new(0.07, 0.07, 1.5), rvb(0x9d9792)); }
    // Le wagonnet, plein, et un pic contre la roche.
    g.sous(Vec3::new(2.05, 0.0, 0.62), Quat::from_rotation_y(-0.18), |g| {
        for (x, z) in [(-0.34, 0.30), (0.34, 0.30), (-0.34, -0.20), (0.34, -0.20)] { g.sous(Vec3::new(x, 0.19, z), Quat::from_rotation_x(FRAC_PI_2), |g| g.fut(Vec3::NEG_Y * 0.04, 0.19, 0.19, 0.08, 9, FER)); }
        g.en(Peau::BoisCouche).boite(Vec3::new(0.0, 0.58, 0.05), Vec3::new(1.12, 0.56, 0.66), BOIS); g.en(Peau::Unie);
        for x in [-0.50, 0.0, 0.50] { g.boite(Vec3::new(x, 0.58, 0.05), Vec3::new(0.09, 0.60, 0.70), FER); }
        for k in 0..9 { flore::roche(g, Vec3::new(-0.40 + 0.20 * (k % 5) as f32, 0.80, -0.12 + 0.30 * (k / 5) as f32), 0.17 + 0.05 * sort(k, 3, 177), k + 60, false, Some(if k % 4 == 2 { rvb(0xce7006) } else { rvb(0x5d595e) })); }
    });
    g.motif(Vec3::new(-1.75, 0.0, 0.52), &["..ffFFFff...", ".f...b...f..", "f....bb...f.", ".....bb.....", "....bb......", "....bb......", "...bb.......", "...bb.......", "..bb........", "..bb........", ".bb.........", ".bb........."],
        |c| match c { 'F' => rvb(0xb3ada5), 'f' => rvb(0x716d70), _ => rvb(0x8d6850) });
    Some(ou + tour * Vec3::new(0.4, 1.9, 0.9))
}

/// Une tente de toile, ouverte vers nous, et le feu devant : `l` cases sur `h`.
pub fn tente(g: &mut Glaise, l: f32, h: f32) {
    let (m, fond, face, haut) = (l / 2.0, 0.2, h - 0.35, 2.4);
    let (toile, bande) = (rvb(0xcbaf8c), rvb(0x9b5a45));
    // `t` descend du faîte au sol, `v` va du fond à l'entrée. La toile creuse, et le faîte ploie entre ses deux mâts.
    let pan = |s: f32, t: f32, v: f32| Vec3::new(m + s * (m - 0.12) * t, (haut - 0.22 * (v * PI).sin()) * (1.0 - t).powf(1.3), fond + (face - fond) * v);
    for k in 0..5 { for r in 0..6 { for s in [-1.0, 1.0] {
        let ((v0, v1), (t0, t1)) = ((k as f32 / 5.0, (k + 1) as f32 / 5.0), (r as f32 / 6.0, (r + 1) as f32 / 6.0));
        let c = eclairer(if r == 4 { bande } else { toile }, [1.0, 0.90, 1.05, 0.94, 1.02][k] * (1.07 - 0.05 * r as f32));
        let (a, b, d, e) = (pan(s, t1, v1), pan(s, t1, v0), pan(s, t0, v0), pan(s, t0, v1));
        if s > 0.0 { g.quad(a, b, d, e, c); } else { g.quad(b, a, e, d, c); }
    } } }
    g.tri(pan(1.0, 1.0, 0.0), pan(-1.0, 1.0, 0.0), pan(0.0, 0.0, 0.0), toile);
    // L'entrée : deux rideaux noués, et ce qu'on devine derrière.
    let (w, y) = (((l - 0.24) / PX).round() as i32, (haut / PY).round() as i32);
    g.dessin(Vec3::new(m, 0.0, face), (w, y), |i, j| {
        let (u, v) = ((i as f32 + 0.5) / w as f32 * 2.0 - 1.0, 1.0 - (j as f32 + 0.5) / y as f32);
        let (a, bord) = (u.abs(), 1.0 - v.powf(1.0 / 1.3));
        let jour = if v < 0.34 { 0.40 + 0.10 * v / 0.34 } else { 0.50 * (0.90 - v) / 0.56 };
        if a > bord { return None; }
        if a < jour {
            let lit = v < 0.15 && (-0.36..0.20).contains(&u);
            return Some(if lit && u < -0.24 { rvb(0xe2dacb) } else if lit { eclairer(rvb(0x54678c), if v > 0.09 { 1.1 } else { 0.8 }) } else if jour - a < 0.05 { rvb(0x432b24) } else if v < 0.30 { rvb(0x2b1b16) } else { rvb(0x1c1719) });
        }
        if (v - 0.34).abs() < 0.03 && bord - a < 0.14 { return Some(ROUILLE); }
        let pli = [1.10, 0.92, 1.02, 0.80][((a - jour) / (bord - jour).max(0.02) * 3.99) as usize % 4];
        Some(eclairer(if (0.10..0.24).contains(&v) { bande } else { toile }, if bord - a < 0.035 { 1.14 } else { pli }))
    });
    for s in [-1.0, 1.0] {
        corde(g, Vec3::new(m - s * 0.10, haut - 0.22, face + 0.03), Vec3::new(m + s * 0.24, haut + 0.36, face + 0.03), 0.075, BOIS);
        for v in [0.08, 0.5, 0.92] {
            let (haut, bas) = (pan(s, 0.62, v), pan(s, 1.0, v) + Vec3::new(s * 0.42, 0.10, 0.0));
            corde(g, haut, bas, 0.04, CORDE);
            corde(g, bas - Vec3::Y * 0.12, bas + Vec3::new(s * 0.05, 0.16, 0.0), 0.08, SOMBRE);
        }
    }
    corde(g, Vec3::new(m, haut - 0.1, fond), Vec3::new(m, haut + 0.28, fond), 0.075, BOIS);
    // Le feu, une bûche où s'asseoir, un sac et la couverture roulée dessus.
    let feu = Vec3::new(m, 0.06, h + 1.2);
    for k in 0..9 { let a = k as f32 / 9.0 * TAU; g.boule(feu + Vec3::new(a.sin() * 0.52, 0.0, a.cos() * 0.52), Vec3::new(0.15, 0.13, 0.13), eclairer(rvb(0x8d8781), 0.72 + 0.35 * sort(k, 3, 91))); }
    for a in [0.4, -0.6] { g.sous(feu + Vec3::Y * 0.10, Quat::from_rotation_y(a), |g| g.boite(Vec3::ZERO, Vec3::new(0.78, 0.13, 0.13), SOMBRE)); }
    g.flamme(feu + Vec3::new(0.0, 0.10, 0.10), (12, 15), false);
    g.sous(Vec3::new(m - 1.45, 0.19, h + 1.25), Quat::from_rotation_y(0.5) * Quat::from_rotation_z(-FRAC_PI_2), |g| { g.fut(Vec3::NEG_Y * 0.55, 0.19, 0.19, 1.1, 8, BOIS); });
    g.sous(Vec3::new(m + 1.55, 0.0, h + 0.55), Quat::from_rotation_y(-0.3), |g| {
        g.boule(Vec3::Y * 0.22, Vec3::new(0.30, 0.27, 0.22), rvb(0x8d6850));
        g.boite(Vec3::new(0.0, 0.30, 0.20), Vec3::new(0.26, 0.16, 0.06), rvb(0x674738));
        g.sous(Vec3::Y * 0.53, Quat::from_rotation_z(-FRAC_PI_2), |g| g.fut(Vec3::NEG_Y * 0.32, 0.12, 0.12, 0.64, 7, rvb(0x54678c)));
    });
}

/// Le grand pavillon de la foire : quatre mâts, une toile rayée en pointe, la caisse dessous.
pub fn pavillon(g: &mut Glaise, l: f32, h: f32) {
    let (bas, cime) = (2.5, Vec3::new(l / 2.0, 4.6, h / 2.0));
    for (x, y) in [(0.15, 0.15), (l - 0.15, 0.15), (0.15, h - 0.15), (l - 0.15, h - 0.15)] { g.fut(Vec3::new(x, 0.0, y), 0.09, 0.08, bas, 6, CLAIR); }
    let coins = [Vec3::new(0.0, bas, h), Vec3::new(l, bas, h), Vec3::new(l, bas, 0.0), Vec3::new(0.0, bas, 0.0)];
    for k in 0..4 {
        let (a, b) = (coins[k], coins[(k + 1) % 4]);
        let n = (a.distance(b) * 1.6).round() as i32;
        for j in 0..n {
            let (p, q) = (a.lerp(b, j as f32 / n as f32), a.lerp(b, (j + 1) as f32 / n as f32));
            let c = if (j + k as i32) % 2 == 0 { LIN } else { rvb(0x8a3428) };
            g.tri(p, q, cime, c);
            // Le lambrequin, qui bat.
            g.feuille(p, (p + q) / 2.0 - Vec3::Y * 0.55, q, (p + q) / 2.0 - cime.with_y(bas), [c, avec(c, 0.92), c]);
        }
    }
    g.fut(cime - Vec3::Y * 0.1, 0.07, 0.05, 1.0, 5, SOMBRE);
    oriflamme(g, cime + Vec3::new(0.04, 0.88, 0.03), 1.05, 0.46, DORE);
    g.boite(cime - Vec3::Y * 1.75, Vec3::new(0.05, 0.9, 0.05), SOMBRE);
    g.boite(cime - Vec3::Y * 2.3, Vec3::new(0.26, 0.32, 0.26), LANTERNE);
    g.boite(Vec3::new(l / 2.0, 0.42, h / 2.0), Vec3::new(1.1, 0.8, 0.7), BOIS);
    g.boite(Vec3::new(l / 2.0, 0.88, h / 2.0), Vec3::new(1.2, 0.12, 0.8), CLAIR);
    g.boite(Vec3::new(l / 2.0, 1.0, h / 2.0), Vec3::new(0.34, 0.14, 0.30), rvb(0xf7b14f));
}

/// Un étal, au même endroit que dans `foire.rs`.
pub fn etal(g: &mut Glaise, n: usize, (x, y, debout): (f32, f32, f32)) {
    let toiles = toiles();
    let n = n as u32;
    g.aller(decor::lieu(x, y), Quat::from_rotation_y(debout * FRAC_PI_2));
    for k in 0..3 { g.boite(Vec3::new(0.0, 0.84, -0.38 + 0.38 * k as f32), Vec3::new(1.9, 0.10, 0.36), eclairer(CLAIR, 0.85 + 0.3 * sort(n as i32, k, 69))); }
    for x in [-0.75, 0.75] { g.boite(Vec3::new(x, 0.40, 0.0), Vec3::new(0.12, 0.8, 0.95), SOMBRE); }
    // Ce qu'on y vend : des miches, des pots, des pommes, des étoffes roulées.
    for k in 0..8u32 {
        let (a, q) = (foire::hasard(n * 31 + k), foire::hasard(n * 17 + k * 5));
        let c = [rvb(0xad814e), rvb(0xa6422b), rvb(0x768c47), rvb(0xe2c48c), rvb(0x42618f), rvb(0x3a2145)][(a * 5.99) as usize];
        let (ou, r) = (Vec3::new(-0.78 + 0.22 * k as f32, 0.98, 0.34 - 0.40 * a), 0.12 + 0.07 * q);
        if k % 3 == 0 { g.fut(ou - Vec3::Y * 0.1, r * 0.8, r, 0.30, 6, c); } else if k % 3 == 1 { g.boule(ou, Vec3::new(r * 1.2, r, r), c); } else { g.boite(ou, Vec3::new(r * 1.5, r * 1.4, r * 2.2), c); }
    }
    // La toile, rayée, tirée sur une moitié.
    for x in [-0.95, 0.95] { g.boite(Vec3::new(x, 1.15, -0.62), Vec3::new(0.10, 2.3, 0.10), BOIS); g.boite(Vec3::new(x, 1.0, 0.0), Vec3::new(0.09, 2.0, 0.09), BOIS); }
    let c = toiles[(foire::hasard(n + 7) * 4.99) as usize];
    for k in 0..6 {
        let (x0, x1, c) = (-1.02 + 0.34 * k as f32, -0.68 + 0.34 * k as f32, if k % 2 == 0 { LIN } else { c });
        let q = [Vec3::new(x0, 2.0, 0.10), Vec3::new(x1, 2.0, 0.10), Vec3::new(x1, 2.4, -0.72), Vec3::new(x0, 2.4, -0.72)];
        g.quad(q[0], q[1], q[2], q[3], c);
        g.quad(q[1] - Vec3::Y * 0.04, q[0] - Vec3::Y * 0.04, q[3] - Vec3::Y * 0.04, q[2] - Vec3::Y * 0.04, eclairer(c, 0.5));
        g.feuille(q[0], (q[0] + q[1]) / 2.0 - Vec3::Y * 0.26, q[1], Vec3::Z, [c, avec(c, 0.94), c]);
    }
}
fn toiles() -> [Teinte; 5] { foire::TOILES.map(|t| gens::teinte(Color::srgb(t.0, t.1, t.2))) }

/// La foire sur la place, aux mêmes endroits que dans `foire.rs`.
pub fn foire(plan: &Plan) -> Glaise {
    let mut g = Glaise::default();
    let (toiles, place) = (toiles(), plan.place);
    for (n, e) in foire::etals(place).into_iter().enumerate() { etal(&mut g, n, e); }
    // La fosse, son bord de planches et sa sciure.
    let f = foire::fosse(place);
    g.aller(decor::lieu(f.0, f.1), Quat::IDENTITY);
    g.boite(Vec3::Y * 0.02, Vec3::new(3.8, 0.05, 3.8), rvb(0xc9a168));
    for k in 0..26 { let (x, z) = (sort(k, 1, 70) - 0.5, sort(k, 2, 70) - 0.5); g.boite(Vec3::new(x * 3.5, 0.045, z * 3.5), Vec3::new(0.35, 0.03, 0.22), if k % 2 == 0 { rvb(0xe2c48c) } else { rvb(0xad814e) }); }
    for k in 0..4 { g.sous(Vec3::ZERO, Quat::from_rotation_y(k as f32 * FRAC_PI_2), |g| { g.boite(Vec3::new(0.0, 0.16, 1.95), Vec3::new(3.9, 0.30, 0.12), BOIS); g.fut(Vec3::new(1.95, 0.0, 1.95), 0.14, 0.12, 0.95, 6, SOMBRE); }); }
    // Des fanions, d'un mât à l'autre.
    g.aller(Vec3::ZERO, Quat::IDENTITY);
    for (a, b) in foire::cordes(place) {
        let (a, b) = (decor::lieu(a.0, a.1), decor::lieu(b.0, b.1));
        for p in [a, b] { g.fut(p, 0.09, 0.07, 4.4, 5, BOIS); }
        let p = |t: f32| a.lerp(b, t) + Vec3::Y * (4.3 - 1.0 * (t * std::f32::consts::PI).sin());
        for k in 0..34 {
            let (u, v) = (p(k as f32 / 34.0), p((k + 1) as f32 / 34.0));
            let (h, c) = (Vec3::Y * 0.05, toiles[k % 5]);
            g.quad(u - h, v - h, v + h, u + h, SOMBRE);
            g.feuille(u.lerp(v, 0.1), (u + v) / 2.0 - Vec3::Y * 0.55, u.lerp(v, 0.9), Vec3::new(0.0, 0.5, 1.0).normalize(), [c, avec(c, 0.88), c]);
        }
    }
    g
}

/// Les deux draps peints, sur le mur du manoir qui nous fait face : ceux d'une porte au nord ne se verraient pas.
pub fn draps(g: &mut Glaise, b: &Batiment, blason: chronique::modele::Blason) {
    let z = b.zone;
    let (champ, meuble) = bannieres::teintes(blason);
    let (champ, meuble) = (gens::teinte(champ), gens::teinte(meuble));
    let points: Vec<_> = bannieres::points(blason).map(|(x, y)| (x as i32, y as i32)).collect();
    let milieu = if b.porte.1 >= z.y + z.h { b.porte.0 as f32 + 0.5 } else { z.x as f32 + z.l as f32 / 2.0 };
    const L: i32 = 25;
    for s in [-1.0, 1.0] {
        g.aller(decor::lieu(milieu + s * 2.0, (z.y + z.h) as f32 - batiments::RETRAIT) + Vec3::new(0.0, 1.55, 0.0), Quat::IDENTITY);
        g.boite(Vec3::new(0.0, 2.42, 0.16), Vec3::new(1.95, 0.10, 0.10), SOMBRE);
        for x in [-1.0, 1.0] { g.boite(Vec3::new(x, 2.42, 0.16), Vec3::new(0.14, 0.18, 0.14), rvb(0xd9a441)); }
        // Des plis, un galon d'or, trois pointes ; le bas remue au vent.
        g.dessin(Vec3::new(0.0, 0.0, 0.17), (L, 31), |i, j| {
            let pointe = 24 + 6 - ((i % 9 - 4).abs() * 6 / 4);
            if j > pointe || j > 24 && i % 9 == 8 { return None; }
            let pli = [1.0, 1.08, 1.08, 1.0, 0.90, 0.80, 0.90][(i as usize + 2) % 7] * if j < 2 { 0.72 } else { 1.0 };
            let (cx, cy) = ((i - 2).div_euclid(3), (j - 2).div_euclid(3));
            let c = if i == 0 || i == L - 1 || j >= pointe - 1 && j > 22 { rvb(0xd9a441) } else if points.contains(&(cx, cy)) { meuble } else { champ };
            Some(avec(eclairer(c, pli), 1.0 - 0.06 * (j as f32 / 31.0).powi(2)))
        });
    }
}
