//! Ce qui s'installe pour un temps : un bateau, une charrette arrêtée, un siège, une foire, des draps peints, du verre. Tout suit le rendu simple.

use super::{glaise::{avec, eclairer, sort, Teinte}, *};
use bevy::math::Affine3A;
use chronique::bulle::plan::{Batiment, Plan, Sol};
use std::f32::consts::{FRAC_PI_2, TAU};

const BOIS: Teinte = rvb(0x573826);
const CLAIR: Teinte = rvb(0x8f643d);
const SOMBRE: Teinte = rvb(0x3f281d);
const FER: Teinte = rvb(0x4a4657);
const LIN: Teinte = rvb(0xdad3c4);
const ROUILLE: Teinte = rvb(0x7d2b24);
const LANTERNE: Teinte = [1.0, 0.62, 0.22, 3.9];

/// Ce qui suit, tourné et déplacé, sans perdre l'endroit où l'on était.
fn sous(g: &mut Glaise, ou: Vec3, tour: Quat, f: impl FnOnce(&mut Glaise)) { let avant = g.ou; g.ou = avant * Affine3A::from_rotation_translation(tour, ou); f(g); g.ou = avant; }

/// Une roue debout, qui roule vers z.
fn roue(g: &mut Glaise, ou: Vec3, r: f32) {
    for k in 0..12 { sous(g, ou, Quat::from_rotation_x(k as f32 / 12.0 * TAU), |g| {
        g.boite(Vec3::Y * r * 0.88, Vec3::new(0.14, r * 0.22, r * 0.56), SOMBRE);
        if k % 2 == 0 { g.boite(Vec3::Y * r * 0.42, Vec3::new(0.08, r * 0.84, 0.08), CLAIR); }
    }); }
    g.boite(ou, Vec3::new(0.24, 0.22, 0.22), FER);
}

/// Le long bateau, la proue vers z, posé sur l'eau.
pub fn bateau() -> Glaise {
    let mut g = Glaise::default();
    const N: i32 = 16;
    let large = |u: f32| 2.0 * (1.0 - u.abs().powf(2.6)).max(0.004).sqrt();
    let leve = |u: f32| 0.75 + 1.9 * u.abs().powi(5);
    let u = |k: i32| k as f32 / (N / 2) as f32 - 1.0;
    for k in 0..N {
        let (a, b) = (u(k), u(k + 1));
        for s in [-1.0f32, 1.0] {
            // Trois virures qui se recouvrent, puis le plat-bord.
            for v in 0..3 {
                let bord = |u: f32, t: f32| Vec3::new(s * large(u) * (0.62 + 0.38 * t), -0.35 + (leve(u) + 0.35) * t, u * 8.2);
                let (t0, t1) = (v as f32 / 3.0, (v + 1) as f32 / 3.0);
                let c = eclairer(BOIS, 0.62 + 0.20 * v as f32 + 0.16 * sort(k, v, 61));
                let q = [bord(a, t0), bord(b, t0), bord(b, t1), bord(a, t1)];
                if s < 0.0 { g.quad(q[0], q[1], q[2], q[3], c); } else { g.quad(q[1], q[0], q[3], q[2], c); }
            }
            let (p, q) = (Vec3::new(s * large(a), leve(a), a * 8.2), Vec3::new(s * large(b), leve(b), b * 8.2));
            let w = Vec3::X * s * 0.22;
            for (y, c) in [(0.06, CLAIR), (-0.04, SOMBRE)] { let h = Vec3::Y * y; if s > 0.0 { g.quad(p - w + h, q - w + h, q + h, p + h, c); } else { g.quad(p + h, q + h, q - w + h, p - w + h, c); } }
        }
        let (la, lb) = (large(a) * 0.86, large(b) * 0.86);
        g.quad(Vec3::new(-la, 0.18, a * 8.2), Vec3::new(-lb, 0.18, b * 8.2), Vec3::new(lb, 0.18, b * 8.2), Vec3::new(la, 0.18, a * 8.2), eclairer(CLAIR, 0.78 + 0.22 * sort(k, 4, 61)));
    }
    // L'étrave et sa bête, l'étambot qui s'enroule.
    for (s, bete) in [(1.0f32, true), (-1.0, false)] {
        for k in 0..5 { let t = k as f32 / 4.0; g.boite(Vec3::new(0.0, 2.2 + 1.5 * t, s * (8.1 + 0.55 * (t * 2.4).sin())), Vec3::new(0.30, 0.55, 0.42), eclairer(BOIS, 1.0 + 0.1 * (k % 2) as f32)); }
        if bete {
            g.boite(Vec3::new(0.0, 4.1, 8.75), Vec3::new(0.46, 0.46, 0.95), BOIS);
            g.boite(Vec3::new(0.0, 3.86, 9.1), Vec3::new(0.34, 0.12, 0.60), ROUILLE);
            for x in [-0.2, 0.2] { g.boite(Vec3::new(x, 4.42, 8.45), Vec3::new(0.12, 0.42, 0.16), LIN); g.boite(Vec3::new(x * 1.2, 4.18, 8.95), Vec3::splat(0.13), rvb(0xf7b14f)); }
        } else { g.boite(Vec3::new(0.0, 4.0, -8.2), Vec3::new(0.26, 0.40, 0.70), BOIS); }
    }
    for k in -4..=4i32 {
        let z = k as f32 * 1.35;
        let w = large(z / 8.2);
        g.boite(Vec3::new(0.0, 0.46, z), Vec3::new(w * 1.7, 0.10, 0.34), CLAIR);
        // Un bouclier par rame, une couleur sur deux.
        for s in [-1.0f32, 1.0] {
            let rouge = (k + (s > 0.0) as i32).rem_euclid(2) == 0;
            sous(&mut g, Vec3::new(s * (w + 0.02), 0.66, z), Quat::from_rotation_z(-s * FRAC_PI_2), |g| { g.fut(Vec3::ZERO, 0.50, 0.46, 0.12, 9, if rouge { ROUILLE } else { rvb(0xc9a168) }); g.fut(Vec3::Y * 0.12, 0.15, 0.10, 0.10, 6, rvb(0x7f7b82)); });
            sous(&mut g, Vec3::new(s * w, 0.62, z - 0.55), Quat::from_rotation_y(s * 0.18) * Quat::from_rotation_z(-s * 0.36), |g| { g.boite(Vec3::X * s * 1.3, Vec3::new(2.7, 0.09, 0.09), CLAIR); g.boite(Vec3::X * s * 2.8, Vec3::new(0.7, 0.06, 0.22), CLAIR); });
        }
    }
    // Le mât, la vergue, la voile à demi carguée qui se gonfle vers l'avant.
    g.fut(Vec3::Y * 0.2, 0.17, 0.10, 7.4, 7, CLAIR);
    g.boite(Vec3::new(0.0, 6.6, 0.18), Vec3::new(7.4, 0.18, 0.18), SOMBRE);
    for k in -3..=3 {
        let c = if k % 2 == 0 { LIN } else { rvb(0x8a3428) };
        let x = |s: f32| (k as f32 + s) * 0.98;
        let creux = |x: f32, t: f32| Vec3::new(x * (1.0 - 0.06 * t), 6.5 - 2.9 * t, 0.25 + 0.95 * (t * 2.6).sin() * (1.0 - (x / 4.4).powi(2)));
        for j in 0..4 {
            let (t0, t1) = (j as f32 / 4.0, (j + 1) as f32 / 4.0);
            let ton = |t: f32| avec(eclairer(c, 0.88 + 0.05 * j as f32), 1.0 - 0.10 * t);
            let (a, b, d, e) = (creux(x(-0.5), t1), creux(x(0.5), t1), creux(x(0.5), t0), creux(x(-0.5), t0));
            let n = (b - a).cross(e - a).normalize();
            g.feuille(a, b, d, n, [ton(t1), ton(t1), ton(t0)]);
            g.feuille(a, d, e, n, [ton(t1), ton(t0), ton(t0)]);
        }
    }
    g
}

fn boeuf(g: &mut Glaise, x: f32, robe: Teinte) {
    g.boule(Vec3::new(x, 1.05, 3.4), Vec3::new(0.46, 0.50, 1.05), robe);
    g.boule(Vec3::new(x, 1.28, 4.0), Vec3::new(0.38, 0.40, 0.50), robe);
    g.boule(Vec3::new(x, 1.12, 4.75), Vec3::new(0.24, 0.27, 0.40), robe);
    g.boite(Vec3::new(x, 1.0, 5.08), Vec3::new(0.30, 0.22, 0.20), eclairer(robe, 1.35));
    for s in [-1.0, 1.0] {
        sous(g, Vec3::new(x + s * 0.22, 1.36, 4.72), Quat::from_rotation_z(-s * 0.85), |g| g.boite(Vec3::Y * 0.22, Vec3::new(0.10, 0.46, 0.10), LIN));
        g.boite(Vec3::new(x + s * 0.23, 1.18, 4.95), Vec3::splat(0.09), rvb(0x110f18));
        for z in [2.7, 4.05] { g.fut(Vec3::new(x + s * 0.25, 0.0, z), 0.10, 0.15, 0.75, 6, eclairer(robe, 0.8)); }
    }
    g.boite(Vec3::new(x, 0.95, 2.33), Vec3::new(0.09, 0.75, 0.09), eclairer(robe, 0.7));
}

/// La charrette de l'impôt, ses deux bœufs, et l'arbre scié devant eux.
pub fn attelage() -> Glaise {
    let mut g = Glaise::default();
    for s in [-1.0, 1.0] { for z in [-0.9, 0.9] { roue(&mut g, Vec3::new(s * 1.12, 0.58, z), 0.58); } }
    for k in 0..5 { g.boite(Vec3::new(-0.8 + 0.4 * k as f32, 0.88, 0.0), Vec3::new(0.38, 0.14, 3.6), eclairer(BOIS, 0.85 + 0.3 * sort(k, 1, 62))); }
    for s in [-1.0, 1.0] { g.boite(Vec3::new(s * 0.98, 1.15, 0.0), Vec3::new(0.10, 0.45, 3.6), BOIS); }
    // La bâche, sur ses arceaux.
    let arc = |k: i32, r: f32| { let a = (k as f32 / 6.0 - 0.5) * std::f32::consts::PI; Vec3::new(a.sin() * r, 1.35 + a.cos() * r * 1.05, 0.0) };
    for j in 0..4 { for k in 0..6 {
        let (z0, z1) = (-1.6 + 0.8 * j as f32, -0.8 + 0.8 * j as f32);
        let c = eclairer(rvb(0xb59c7e), 0.86 + 0.20 * sort(j, k, 62));
        g.quad(arc(k, 0.98).with_z(z1), arc(k + 1, 0.98).with_z(z1), arc(k + 1, 0.98).with_z(z0), arc(k, 0.98).with_z(z0), c);
    } }
    for z in [-1.6, 0.0, 1.6] { for k in 0..6 { let (a, b) = (arc(k, 1.02).with_z(z), arc(k + 1, 1.02).with_z(z)); let w = Vec3::Z * 0.07; g.quad(a + w, b + w, b - w, a - w, SOMBRE); } }
    for z in [-1.58, 1.58] { for k in 0..6 { let (a, b, m) = (arc(k, 0.9).with_z(z), arc(k + 1, 0.9).with_z(z), Vec3::new(0.0, 1.35, z)); g.tri(m, a, b, rvb(0x2b1b16)); g.tri(m, b, a, rvb(0x2b1b16)); } }
    g.boite(Vec3::new(0.0, 0.85, 3.2), Vec3::new(0.14, 0.14, 3.2), BOIS);
    boeuf(&mut g, -0.62, rvb(0x724b30));
    boeuf(&mut g, 0.62, rvb(0x978168));
    g.boite(Vec3::new(0.0, 1.62, 4.2), Vec3::new(1.9, 0.18, 0.20), CLAIR);
    for s in [-1.0, 1.0] { g.boite(Vec3::new(s * 1.08, 1.75, 1.75), Vec3::new(0.08, 0.9, 0.08), SOMBRE); g.boite(Vec3::new(s * 1.08, 1.75, 1.95), Vec3::new(0.26, 0.34, 0.26), LANTERNE); }
    // L'arbre : la souche claire du côté du chemin, la tête dans le fossé.
    sous(&mut g, Vec3::new(0.6, 0.34, 7.0), Quat::from_rotation_y(0.08) * Quat::from_rotation_z(FRAC_PI_2), |g| {
        g.fut(Vec3::Y * -4.4, 0.34, 0.20, 8.8, 7, rvb(0x47301f));
        g.fut(Vec3::Y * -4.46, 0.30, 0.30, 0.08, 7, rvb(0xc9a168));
        for k in 0..34 {
            let (a, t) = (k as f32 * 2.4, k as f32 / 34.0);
            let d = Vec3::new(a.sin().max(-0.2) * 0.85, 0.9 + 3.4 * t, a.cos() * 0.95) * Vec3::new(1.0 - 0.4 * t, 1.0, 1.0 - 0.4 * t);
            sous(g, d, Quat::from_rotation_y(a) * Quat::from_rotation_x(1.1), |g| g.fut(Vec3::ZERO, 0.42, 0.02, 0.55, 4, avec([rvb(0x31482a), rvb(0x435d31), rvb(0x5a743a)][(sort(k, 4, 62) * 2.99) as usize], 0.94)));
        }
    });
    g
}

/// Le chariot du bélier et son toit de peaux mouillées. Le tronc pend dessous, à part.
pub fn belier() -> Glaise {
    let mut g = Glaise::default();
    for s in [-1.0f32, 1.0] {
        for z in [-1.8, -0.6, 0.6, 1.8] { roue(&mut g, Vec3::new(s * 1.05, 0.42, z), 0.42); }
        g.boite(Vec3::new(s * 0.88, 0.55, 0.0), Vec3::new(0.18, 0.22, 4.4), BOIS);
        for z in [-1.8, 0.0, 1.8] { g.boite(Vec3::new(s * 0.88, 1.35, z), Vec3::new(0.16, 1.6, 0.16), BOIS); g.boite(Vec3::new(s * 0.30, 1.75, z), Vec3::new(0.06, 1.1, 0.06), rvb(0xc9a168)); }
        // Chaque peau a sa couleur et déborde sur la suivante.
        for j in 0..4 { for r in 0..3 {
            let p = |t: f32, z: f32| Vec3::new(s * 1.25 * (1.0 - t), 2.05 + 0.75 * t + 0.03 * (j % 2) as f32, z);
            let (t0, t1, z0, z1) = (r as f32 / 3.0, (r + 1) as f32 / 3.0, -2.1 + 1.05 * j as f32, -1.0 + 1.05 * j as f32);
            let c = eclairer(rvb(0x5f4a3a), 0.72 + 0.45 * sort(j * 3 + r, s as i32, 63));
            let q = [p(t0, z0), p(t0, z1), p(t1, z1), p(t1, z0)];
            if s < 0.0 { g.quad(q[0], q[1], q[2], q[3], c); } else { g.quad(q[1], q[0], q[3], q[2], c); }
        } }
    }
    g.boite(Vec3::Y * 2.82, Vec3::new(0.20, 0.18, 4.3), SOMBRE);
    g
}

/// Un chêne entier, ferré au bout. Quelqu'un lui a peint des yeux.
pub fn tronc() -> Glaise {
    let mut g = Glaise::default();
    sous(&mut g, Vec3::new(0.0, 1.15, -2.9), Quat::from_rotation_x(FRAC_PI_2), |g| {
        g.fut(Vec3::ZERO, 0.36, 0.42, 6.0, 8, CLAIR);
        g.fut(Vec3::Y * 5.7, 0.50, 0.54, 0.5, 8, rvb(0x7f7b82));
        g.fut(Vec3::Y * 6.2, 0.54, 0.22, 0.45, 8, rvb(0x625f6c));
        for y in [1.1, 2.9, 4.7] { g.fut(Vec3::Y * y, 0.43, 0.45, 0.14, 8, FER); }
    });
    for x in [-0.32, 0.32] { g.boite(Vec3::new(x, 1.55, 3.35), Vec3::new(0.30, 0.30, 0.30), LIN); g.boite(Vec3::new(x * 1.05, 1.60, 3.48), Vec3::new(0.15, 0.16, 0.12), rvb(0x110f18)); }
    g
}

/// Appuyée contre les pieux, le pied en arrière.
pub fn echelle() -> Glaise {
    let mut g = Glaise::default();
    sous(&mut g, Vec3::new(0.0, 0.0, -1.7), Quat::from_rotation_x(0.42), |g| {
        for x in [-0.36, 0.36] { g.boite(Vec3::new(x, 2.1, 0.0), Vec3::new(0.13, 4.2, 0.13), BOIS); }
        for k in 0..8 { g.boite(Vec3::new(0.0, 0.35 + 0.50 * k as f32, 0.02), Vec3::new(0.86, 0.11, 0.11), rvb(0xad814e)); }
    });
    g
}

/// Un bâton planté, un chiffon qui tire vers la droite, plus passé au milieu.
pub fn fanion(notre: bool) -> Glaise {
    let mut g = Glaise::default();
    let c = if notre { rvb(0xe0a83c) } else { ROUILLE };
    for k in 0..5 { let a = k as f32 / 5.0 * TAU; g.boite(Vec3::new(a.cos() * 0.17, 0.05, a.sin() * 0.17), Vec3::new(0.16, 0.12, 0.16), SOMBRE); }
    g.fut(Vec3::ZERO, 0.07, 0.055, 2.5, 5, CLAIR);
    let bord = |t: f32| (Vec3::new(0.05 + 1.15 * t, 2.42 - 0.18 * t, 0.10 * (t * 5.0).sin()), Vec3::new(0.05 + 1.15 * t, 1.62 + 0.42 * t, 0.10 * (t * 5.0).sin()));
    for k in 0..4 {
        let ((a, b), (d, e), t) = (bord(k as f32 / 4.0), bord((k + 1) as f32 / 4.0), eclairer(c, [1.0, 0.82, 0.94, 0.76][k]));
        g.quad(b, e, d, a, t);
        g.quad(a, d, e, b, eclairer(t, 0.8));
    }
    g
}

/// Un éclat tombé là : froid, et jamais éteint.
pub fn eclat() -> Glaise {
    let mut g = Glaise::default();
    for (k, (x, z, h, r)) in [(0.0, 0.0, 0.62, 0.15), (0.20, 0.08, 0.34, 0.10), (-0.16, 0.12, 0.28, 0.09)].into_iter().enumerate() {
        sous(&mut g, Vec3::new(x, 0.0, z), Quat::from_rotation_z(-x * 1.6) * Quat::from_rotation_x(0.12), |g| { g.fut(Vec3::ZERO, r * 0.7, r, h * 0.4, 5, avec(rvb(0x4d8377), 4.1 + 0.2 * k as f32)); g.fut(Vec3::Y * h * 0.4, r, 0.01, h * 0.6, 5, avec(rvb(0xa9c3ac), 4.3)); });
    }
    g
}

/// Quelqu'un qui n'est pas là : un drap qui tient debout, et pas de pieds.
pub fn ombre() -> Glaise {
    let mut g = Glaise::default();
    let pale = |k: f32| avec(eclairer(rvb(0x8eadc4), k), 1.5);
    for k in 0..5 { let h = 0.22 + 0.26 * k as f32; g.fut(Vec3::new(0.0, h, 0.0), 0.34 - 0.035 * k as f32, 0.31 - 0.035 * k as f32, 0.27, 7, pale(0.62 + 0.09 * k as f32)); }
    g.boule(Vec3::new(0.0, 1.70, 0.02), Vec3::new(0.17, 0.21, 0.18), pale(1.05));
    for x in [-0.06, 0.06] { g.boite(Vec3::new(x, 1.72, 0.18), Vec3::new(0.05, 0.07, 0.04), rvb(0x1b1824)); }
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
    g.boule(Vec3::new(0.74, 0.38, 0.32), Vec3::new(0.05, 0.10, 0.05), [1.0, 0.66, 0.24, 6.0]);
    g
}

pub fn au_verre(plan: &Plan, x: i32, y: i32) -> bool { [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| plan.sol((x + d.0, y + d.1)) == Sol::Verre) }

/// Là où la terre a coulé, elle s'est dressée en aiguilles.
pub fn aiguilles(g: &mut Glaise, x: i32, y: i32) {
    for k in 0..5 {
        let (s, t) = (sort(x, y, k + 64), sort(y, x, k + 64));
        let a = k as f32 * 1.7 + s;
        let d = if k == 0 { 0.0 } else { 0.30 };
        g.aller(decor::lieu(x as f32 + 0.5 + a.sin() * d, y as f32 + 0.5 + a.cos() * d), Quat::from_rotation_y(a) * Quat::from_rotation_x(d * (0.5 + t)));
        let h = if k == 0 { 2.0 + 0.8 * s } else { 0.7 + 0.8 * s };
        g.fut(Vec3::ZERO, 0.15, 0.22, h * 0.35, 5, rvb(0x15323a));
        g.fut(Vec3::Y * h * 0.35, 0.22, 0.01, h * 0.65, 5, [rvb(0x20494d), rvb(0x326460), rvb(0x2d4472)][k as usize % 3]);
    }
    g.aller(Vec3::ZERO, Quat::IDENTITY);
}

/// La colline où l'on a creusé : des blocs de roche, de l'herbe rase dessus, et des bois autour du trou.
pub fn colline(g: &mut Glaise, b: &Batiment, (mur, monte): (f32, f32)) -> Option<Vec3> {
    let z = b.zone;
    // Un dos rond, coins compris : ce qui reste de l'emprise est de l'herbe.
    let haut = |i: i32, j: i32| {
        let (u, w) = (i as f32 * 2.0 / z.l as f32 - 1.0, j as f32 * 2.0 / z.h as f32 - 1.0);
        let d = (u.powi(4) + w.powi(4)).powf(0.25);
        ((mur + monte) * (1.0 - d.powi(3)).max(0.0).sqrt() * (0.86 + 0.24 * sort(z.x + i, z.y + j, 65))).max(0.02)
    };
    g.aller(decor::lieu(z.x as f32, z.y as f32), Quat::IDENTITY);
    let v = |i: i32, j: i32| { let d = |k: i32, n: i32, t: i32| if k == 0 { 0.08 } else if k == t { t as f32 - 0.08 } else { k as f32 + 0.5 * (sort(z.x + i, z.y + j, n) - 0.5) }; Vec3::new(d(i, 66, z.l), haut(i, j), d(j, 67, z.h)) };
    for j in 0..z.h { for i in 0..z.l {
        let (a, b, c, d) = (v(i, j + 1), v(i + 1, j + 1), v(i + 1, j), v(i, j));
        for (k, t) in [[a, b, c], [a, c, d]].into_iter().enumerate() {
            let plat = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y).y;
            let s = sort(z.x + i * 2 + k as i32, z.y + j, 68);
            // L'herbe tient par plaques là où ce n'est pas trop raide ; le reste est une même roche, à peine changeante.
            let plaque = sort((z.x + i) / 3, (z.y + j) / 3, 71) * 0.6 + s * 0.4;
            g.tri(t[0], t[1], t[2], if plat > 0.93 || plat > 0.62 && plaque > 0.42 { eclairer([rvb(0x435d31), rvb(0x5a743a)][(plaque > 0.62) as usize], 0.92 + 0.12 * s) } else { eclairer(rvb(0x625f6c), 0.78 + 0.34 * s) });
        }
    } }
    let seuil = (b.porte.0.clamp(z.x, z.x + z.l - 1), b.porte.1.clamp(z.y, z.y + z.h - 1));
    let sens = ((b.porte.0 - seuil.0) as f32, (b.porte.1 - seuil.1) as f32);
    let ou = decor::lieu(seuil.0 as f32 + 0.5 + sens.0 * 0.5, seuil.1 as f32 + 0.5 + sens.1 * 0.5);
    let tour = Quat::from_rotation_y(sens.0.atan2(sens.1));
    g.aller(ou, tour);
    g.boite(Vec3::new(0.0, 1.15, -0.72), Vec3::new(1.7, 2.3, 1.5), rvb(0x110f18));
    g.boite(Vec3::new(0.0, 2.72, -0.60), Vec3::new(3.0, 0.42, 1.4), rvb(0x4a3d18));
    for x in [-1.0, 1.0] { g.boite(Vec3::new(x, 1.2, -0.05), Vec3::new(0.34, 2.4, 0.34), CLAIR); g.boite(Vec3::new(x * 1.45, 0.65, -0.35), Vec3::new(0.75, 1.3, 0.8), rvb(0x625f6c)); }
    g.boite(Vec3::new(0.0, 2.45, -0.03), Vec3::new(2.8, 0.36, 0.40), rvb(0xad814e));
    g.boite(Vec3::new(0.62, 1.95, 0.08), Vec3::new(0.28, 0.36, 0.28), LANTERNE);
    Some(ou + tour * Vec3::new(0.4, 1.9, 0.9))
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
    for k in 0..3 { g.boite(cime + Vec3::new(0.18 + 0.28 * k as f32, 0.68, 0.0), Vec3::new(0.29, 0.40 - 0.11 * k as f32, 0.06), avec(rvb(0xe58a3c), 0.95 - 0.05 * k as f32)); }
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
    for k in 0..4 { sous(&mut g, Vec3::ZERO, Quat::from_rotation_y(k as f32 * FRAC_PI_2), |g| { g.boite(Vec3::new(0.0, 0.16, 1.95), Vec3::new(3.9, 0.30, 0.12), BOIS); g.fut(Vec3::new(1.95, 0.0, 1.95), 0.14, 0.12, 0.95, 6, SOMBRE); }); }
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
    let milieu = if b.porte.1 >= z.y + z.h { b.porte.0 as f32 + 0.5 } else { z.x as f32 + z.l as f32 / 2.0 };
    for s in [-1.0, 1.0] {
        g.aller(decor::lieu(milieu + s * 2.0, (z.y + z.h) as f32) + Vec3::new(0.0, 2.75, 0.14), Quat::IDENTITY);
        g.boite(Vec3::Y * 1.12, Vec3::new(1.95, 0.12, 0.14), SOMBRE);
        for x in [-0.98, 0.98] { g.boite(Vec3::new(x, 1.12, 0.0), Vec3::splat(0.2), rvb(0xad814e)); }
        g.boite(Vec3::Y * 0.02, Vec3::new(1.70, 2.10, 0.06), champ);
        // Le bas, en trois pointes.
        for k in 0..3 { let x = -0.85 + 0.567 * k as f32; g.tri(Vec3::new(x, -1.03, 0.03), Vec3::new(x + 0.283, -1.45, 0.03), Vec3::new(x + 0.567, -1.03, 0.03), champ); }
        for (x, y) in bannieres::points(blason) { g.boite(Vec3::new((x as f32 - 3.0) * 0.20, (3.0 - y as f32) * 0.24 + 0.02, 0.04), Vec3::new(0.205, 0.245, 0.05), meuble); }
    }
}

/// Ce qu'on trouve hors des routes, dans l'ordre de `lointain::rang` : la source, la grotte, les pierres, rien (le chêne est un arbre), la charrette, un mort.
pub fn endroit(n: usize) -> Glaise {
    let mut g = Glaise::default();
    let roche = [rvb(0x625f6c), rvb(0x7f7b82), rvb(0x9d989a), rvb(0x4a4657)];
    let caillou = |g: &mut Glaise, x: f32, z: f32, r: f32, h: f32, k: i32|
        sous(g, Vec3::new(x, 0.0, z), Quat::from_rotation_y(sort(k, n as i32, 5) * TAU), |g| { let c = roche[k as usize % 4]; g.fut(Vec3::ZERO, r, r * 0.72, h * 0.7, 6, c); g.fut(Vec3::Y * h * 0.7, r * 0.72, r * 0.30, h * 0.3, 6, eclairer(c, 1.2)); });
    match n {
        0 => {
            for k in 0..11 { let a = k as f32 / 11.0 * TAU; let r = 1.60 + 0.20 * sort(k, 1, 3); caillou(&mut g, a.cos() * r, a.sin() * r * 0.8, 0.40, 0.35 + 0.9 * (a.sin() < -0.5) as i32 as f32 * sort(k, 2, 3), k); }
            for (r, h, c) in [(1.42, 0.06, rvb(0x20494d)), (1.0, 0.075, rvb(0x4d8377)), (0.45, 0.09, rvb(0xa9c3ac))] { for k in 0..14 {
                let v = |k: i32| { let a = k as f32 / 14.0 * TAU; Vec3::new(a.sin() * r, h, a.cos() * r * 0.8) }; g.feuille(Vec3::Y * h, v(k), v(k + 1), Vec3::Y, [avec(c, 1.3); 3]); } }
        }
        1 => {
            // La bouche regarde vers nous : une grotte vue de dos n'est qu'un rocher.
            g.aller(Vec3::ZERO, Quat::from_rotation_y(std::f32::consts::PI));
            for (k, (x, z, r, h)) in [(-1.7, -0.5, 1.15, 2.3), (1.7, -0.6, 1.25, 2.6), (0.0, -1.7, 1.9, 3.1), (-0.9, -1.3, 1.1, 2.9), (1.0, -1.4, 1.1, 2.8), (-2.4, 0.5, 0.6, 0.9), (2.5, 0.4, 0.55, 0.7)].into_iter().enumerate() { caillou(&mut g, x, z, r, h, k as i32); }
            g.boite(Vec3::new(0.0, 0.85, 0.05), Vec3::new(1.55, 1.7, 0.5), rvb(0x08070c));
            g.boite(Vec3::new(0.0, 1.95, 0.0), Vec3::new(2.3, 0.6, 1.0), roche[1]);
            for a in [0.5, -0.6, 1.7] { sous(&mut g, Vec3::new(0.7, 0.10, 1.25), Quat::from_rotation_y(a), |g| { g.boite(Vec3::ZERO, Vec3::new(0.8, 0.13, 0.13), rvb(0x3f281d)); }); }
        }
        2 => for k in 0..9 {
            let a = k as f32 / 9.0 * TAU;
            let (h, c) = (1.7 + 0.9 * sort(k, 3, 3), roche[(k as usize + 1) % 4]);
            let couchee = k == 4;
            sous(&mut g, Vec3::new(a.cos() * 2.5, if couchee { 0.25 } else { 0.0 }, -a.sin() * 2.5), Quat::from_rotation_y(a + FRAC_PI_2) * if couchee { Quat::from_rotation_x(1.5) } else { Quat::from_rotation_z(0.10 * (sort(k, 4, 3) - 0.5)) }, |g| {
                g.fut_ovale(Vec3::ZERO, Vec2::new(0.46, 0.27), Vec2::new(0.36, 0.20), h, 6, c);
                g.fut_ovale(Vec3::Y * h, Vec2::new(0.36, 0.20), Vec2::new(0.16, 0.10), 0.22, 6, eclairer(c, 1.25));
                g.boite(Vec3::new(0.0, 0.12, 0.26), Vec3::new(0.5, 0.24, 0.14), rvb(0x435d31));
            });
        },
        4 => sous(&mut g, Vec3::Y * 0.55, Quat::from_rotation_y(0.25) * Quat::from_rotation_x(0.42), |g| {
            g.boite(Vec3::ZERO, Vec3::new(2.6, 0.14, 1.3), BOIS);
            for z in [-0.65, 0.65] { g.boite(Vec3::new(0.0, 0.30, z), Vec3::new(2.6, 0.45, 0.08), CLAIR); }
            g.boite(Vec3::new(2.0, 0.0, 0.0), Vec3::new(1.5, 0.10, 0.10), SOMBRE);
            for (x, l) in [(-0.6, 0.9), (0.35, 0.8)] { g.boule(Vec3::new(x, 0.42, 0.0), Vec3::new(l * 0.5, 0.34, 0.5), LIN); }
            roue(g, Vec3::new(-0.8, -0.05, -0.85), 0.55);
            sous(g, Vec3::new(-1.7, -0.75, 1.2), Quat::from_rotation_x(1.2), |g| roue(g, Vec3::ZERO, 0.55));
        }),
        5 => {
            let os = rvb(0xf4ecd8);
            for k in 0..12 { let v = |k: i32| { let a = k as f32 / 12.0 * TAU; let r = 1.0 + 0.3 * sort(k % 12, 7, 3); Vec3::new(a.sin() * r, 0.03, a.cos() * r * 0.6) }; g.feuille(Vec3::Y * 0.03, v(k), v(k + 1), Vec3::Y, [rvb(0x3f281d); 3]); }
            g.boite(Vec3::new(0.05, 0.10, 0.0), Vec3::new(0.80, 0.12, 0.44), ROUILLE);
            for k in 0..4 { g.boite(Vec3::new(-0.24 + 0.15 * k as f32, 0.19, 0.0), Vec3::new(0.06, 0.09, 0.46), os); }
            g.boule(Vec3::new(-0.66, 0.16, 0.06), Vec3::new(0.17, 0.16, 0.16), os);
            for (x, z, a) in [(0.72, -0.20, 0.4), (0.76, 0.16, -0.1)] { sous(&mut g, Vec3::new(x, 0.08, z), Quat::from_rotation_y(a), |g| g.boite(Vec3::ZERO, Vec3::new(0.58, 0.08, 0.08), os)); }
            g.fut(Vec3::new(0.15, 0.03, 0.55), 0.15, 0.09, 0.16, 6, rvb(0xad814e));
        }
        _ => {}
    }
    g
}

/// Une case de mur : de la pierre en assises, un chemin de ronde, des créneaux. Près d'une ouverture, une tour.
pub fn rempart(g: &mut Glaise, plan: &Plan, x: i32, y: i32, neige: bool) {
    let tour = crate::peinture::tour(plan, x, y);
    let (h, large) = if tour { (3.7, 1.16) } else { (2.3, 1.0) };
    let m = decor::lieu(x as f32 + 0.5, y as f32 + 0.5);
    let gris = [rvb(0x5a565d), rvb(0x6b676d), rvb(0x7d797e)];
    // Le pied est plus large, et chaque assise a son gris.
    g.boite(m + Vec3::Y * 0.2, Vec3::new(large + 0.14, 0.4, large + 0.14), eclairer(gris[0], 0.8));
    let n = if tour { 6 } else { 4 };
    let pas = (h - 0.4) / n as f32;
    for k in 0..n { g.boite(m + Vec3::Y * (0.4 + pas * (k as f32 + 0.5)), Vec3::new(large - 0.02 * (k % 2) as f32, pas, large - 0.02 * (k % 2) as f32), eclairer(gris[(sort(x, y, k + 80) * 2.99) as usize], 0.9 + 0.2 * sort(y, x, k + 80))); }
    let haut = if neige { rvb(0xdfe6ef) } else { rvb(0x8f8a8c) };
    for (a, b) in [(-0.33, -0.33), (0.33, 0.33), (-0.33, 0.33), (0.33, -0.33)] { if tour || (a > 0.0) == (b > 0.0) { g.boite(m + Vec3::new(a * large, h + 0.2, b * large), Vec3::new(0.34, 0.4, 0.34), haut); } }
}

/// Une case de pont : le tablier, sa pile dans l'eau, et un parapet du côté du vide.
pub fn arche(g: &mut Glaise, plan: &Plan, x: i32, y: i32) {
    let m = decor::lieu(x as f32 + 0.5, y as f32 + 0.5);
    for k in 0..2 { for a in 0..2 {
        let e = Vec3::new(a as f32 * 0.5 - 0.25, 0.02, k as f32 * 0.5 - 0.25);
        g.boite(m + e, Vec3::new(0.49, 0.16, 0.49), eclairer(rvb(0x79757a), 0.85 + 0.3 * sort(x * 2 + a, y * 2 + k, 90)));
    } }
    if (x + y) % 4 == 0 { g.fut(m - Vec3::Y * 1.2, 0.55, 0.50, 1.2, 8, rvb(0x55515a)); }
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        if plan.sol((x + dx, y + dy)) != Sol::Eau { continue; }
        let t = if dx != 0 { Vec3::new(0.22, 0.62, 1.02) } else { Vec3::new(1.02, 0.62, 0.22) };
        g.boite(m + Vec3::new(dx as f32 * 0.42, 0.36, dy as f32 * 0.42), t, eclairer(rvb(0x8a868a), 0.9 + 0.2 * sort(x, y, 95)));
    }
}

/// Un champ rendu : des arceaux épineux, des feuilles sombres, quelques mûres.
pub fn ronces(g: &mut Glaise, x: i32, y: i32, neige: bool) {
    if sort(x, y, 97) < 0.22 { return; }
    for k in 0..3 {
        let s = |n: i32| sort(x * 3 + k, y, n + 100);
        let p = decor::lieu(x as f32 + s(0), y as f32 + s(1));
        let (r, h) = (0.28 + 0.26 * s(2), 0.30 + 0.42 * s(3));
        g.boule(p + Vec3::Y * h * 0.5, Vec3::new(r, h * 0.62, r), eclairer([rvb(0x2b3420), rvb(0x3a4527), rvb(0x4c5530)][(s(4) * 2.99) as usize], 0.9));
        if neige { g.boite(p + Vec3::Y * h * 1.08, Vec3::new(r, 0.06, r), rvb(0xdfe6ef)); } else if s(5) > 0.72 { g.boite(p + Vec3::new(r * 0.5, h * 0.9, r * 0.5), Vec3::splat(0.12), rvb(0x7a2440)); }
        // Une tige qui passe par-dessus les autres.
        let a = s(6) * TAU;
        sous(g, p, Quat::from_rotation_y(a), |g| for n in 0..4 {
            let t = n as f32 / 4.0;
            g.boite(Vec3::new(0.0, h * (0.7 + 1.1 * t * (1.0 - t) * 2.0), t * 1.1), Vec3::new(0.05, 0.05, 0.32), rvb(0x5b3f30));
        });
    }
}

/// Ce qui reste d'un arbre : le pied, le bois clair, un copeau.
pub fn souche(g: &mut Glaise, x: i32, y: i32, neige: bool) {
    let p = decor::lieu(x as f32 + 0.5, y as f32 + 0.5);
    let h = 0.28 + 0.16 * sort(x, y, 120);
    g.fut(p, 0.40, 0.30, h, 7, rvb(0x4d3122));
    g.fut(p + Vec3::Y * h, 0.29, 0.27, 0.04, 7, if neige { rvb(0xdfe6ef) } else { rvb(0xb98d5a) });
    g.boite(p + Vec3::new(0.45, 0.06, 0.3), Vec3::new(0.22, 0.08, 0.12), rvb(0xa97f4b));
}
