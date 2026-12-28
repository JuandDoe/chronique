//! Les étals d'une foire, sur la place : des tréteaux, des toiles rayées, des fanions, et une fosse de sciure.

use super::*;
use chronique::bulle::plan::Zone;

/// Un tirage fixe : la même foire tout le jour.
pub fn hasard(n: u32) -> f32 { let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5F35_6495; for _ in 0..2 { x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D); } ((x ^ (x >> 16)) % 1000) as f32 / 1000.0 }

pub const TOILES: [(f32, f32, f32); 5] = [(0.70, 0.20, 0.17), (0.20, 0.36, 0.58), (0.78, 0.60, 0.20), (0.24, 0.47, 0.28), (0.48, 0.26, 0.52)];

/// Le long des bords, sans boucher les routes : où, et si l'étal est tourné d'un quart.
pub fn etals(z: Zone) -> Vec<(f32, f32, f32)> {
    let (x0, y0, l, h) = (z.x as f32, z.y as f32, z.l as f32, z.h as f32);
    let mut v = vec![];
    for k in 0..3 { let d = 1.6 + k as f32 * 2.3; v.extend([(x0 + d, y0 + 0.8, 0.0), (x0 + d, y0 + h - 0.8, 0.0), (x0 + l - d, y0 + h - 0.8, 0.0)]); }
    for k in 0..2 { let d = 3.4 + k as f32 * 2.3; v.extend([(x0 + 0.8, y0 + d, 1.0), (x0 + 0.8, y0 + h - d, 1.0), (x0 + l - 0.8, y0 + h - d, 1.0)]); }
    v
}
/// Le milieu de la fosse, dans le coin qui reste.
pub fn fosse(z: Zone) -> (f32, f32) { (z.x as f32 + 4.2, z.y as f32 + 4.4) }
/// Les cordes à fanions, d'un bord à l'autre.
pub fn cordes(z: Zone) -> [((f32, f32), (f32, f32)); 2] { let (x, y, l) = (z.x as f32, z.y as f32, z.l as f32); [((x, y + 5.0), (x + l, y + 11.0)), ((x, y + 13.0), (x + l, y + 6.5))] }

/// Un étal, vu d'aplomb.
pub fn etaler(c: &mut Commands, n: usize, (x, y, debout): (f32, f32, f32), marquer: impl Fn(&mut EntityCommands)) {
    let coin = |x: f32, y: f32| ecran((x * CASE as f32) as i32, (y * CASE as f32) as i32);
    let tour = Quat::from_rotation_z(debout * std::f32::consts::FRAC_PI_2);
    let ou = coin(x, y);
    let (r, v, bl) = TOILES[(hasard(n as u32 + 7) * 4.99) as usize];
    let mut poser = |d: Vec2, haut: f32, taille: Vec2, teinte: Color| { let mut e = c.spawn((Decor, Sprite::from_color(teinte, taille * METRE), Transform::from_translation((ou + (tour * (d * METRE).extend(0.0)).truncate()).extend(haut)).with_rotation(tour))); marquer(&mut e); };
    poser(Vec2::new(0.18, -0.22), 2.0, Vec2::new(2.0, 1.3), Color::srgba(0.0, 0.0, 0.0, 0.32));
    poser(Vec2::ZERO, 2.1, Vec2::new(1.9, 1.15), Color::srgb(0.42, 0.30, 0.18));
    // Ce qu'on y vend : des tas de couleurs.
    for k in 0..8u32 { let (a, q) = (hasard(n as u32 * 31 + k), hasard(n as u32 * 17 + k * 5)); poser(Vec2::new(-0.78 + 0.22 * k as f32, -0.28 + 0.25 * a), 2.2, Vec2::splat(0.14 + 0.09 * q), Color::hsl(360.0 * a, 0.55, 0.35 + 0.3 * q)); }
    // La toile, rayée, tirée sur une moitié.
    for k in 0..6 { let clair = k % 2 == 0; poser(Vec2::new(-0.83 + 0.332 * k as f32, 0.36), 2.3, Vec2::new(0.332, 0.62), if clair { Color::srgb(0.93, 0.89, 0.79) } else { Color::srgb(r, v, bl) }); }
}

pub fn dresser(c: &mut Commands, b: &Bulle) {
    let z = b.plan.place;
    for (n, e) in etals(z).into_iter().enumerate() { etaler(c, n, e, |_| {}); }
    let coin = |x: f32, y: f32| ecran((x * CASE as f32) as i32, (y * CASE as f32) as i32);
    let ou = coin(fosse(z).0, fosse(z).1);
    for (k, (t, clair)) in [(4.0, 0.42), (3.7, 0.66), (2.6, 0.72)].into_iter().enumerate() { c.spawn((Decor, Sprite::from_color(Color::srgb(clair, clair * 0.80, clair * 0.52), Vec2::splat(t * METRE)), Transform::from_translation(ou.extend(1.8 + k as f32 * 0.02)))); }
    for s in [Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0), Vec2::new(1.0, -1.0), Vec2::new(-1.0, -1.0)] { c.spawn((Decor, Sprite::from_color(Color::srgb(0.30, 0.20, 0.12), Vec2::splat(0.3 * METRE)), Transform::from_translation((ou + s * 2.0 * METRE).extend(2.0)))); }
    for (a, d) in cordes(z) {
        for k in 0..34 {
            let t = k as f32 / 33.0;
            let (r, v, bl) = TOILES[k % 5];
            let creux = (t * 6.0).sin() * 0.25;
            c.spawn((Decor, Sprite::from_color(Color::srgba(r, v, bl, 0.92), Vec2::splat(0.26 * METRE)), Transform::from_translation(coin(a.0 + (d.0 - a.0) * t, a.1 + (d.1 - a.1) * t + creux).extend(45.0)).with_rotation(Quat::from_rotation_z(0.78))));
        }
    }
}
