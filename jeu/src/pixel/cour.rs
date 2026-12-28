//! La vie d'une cour, en volume : ce que `basse_cour.rs` pose et fait courir, modelé.

use super::{decor::lieu, glaise::{avec, eclairer, rvb, sort, Glaise, Teinte}, *};
use basse_cour::{objets, Plume, Quoi, Volaille};
use chronique::bulle::plan::Plan;

const BOIS: Teinte = rvb(0x573826);
const CLAIR: Teinte = rvb(0x8f643d);
const PAILLE: Teinte = rvb(0xc9a168);
const LIN: Teinte = rvb(0xdad3c4);

/// Tout ce qui est posé dans le village, en un seul maillage.
pub fn garnir(plan: &Plan, neige: bool) -> Glaise {
    let mut g = Glaise::default();
    let blanchi = |c: Teinte| if neige { glaise::meler(c, rvb(0xc0d3da), 0.55) } else { c };
    for o in objets(plan) {
        let base = lieu(o.ou.x, o.ou.y);
        g.aller(base, Quat::from_rotation_y(if o.tour { std::f32::consts::FRAC_PI_2 } else { 0.0 }));
        let n = o.n as i32;
        match o.quoi {
            Quoi::Potager => {
                for r in 0..4 { g.boite(Vec3::new(0.0, 0.05, -0.93 + 0.62 * r as f32), Vec3::new(3.4, 0.14, 0.40), eclairer(blanchi(rvb(0x3f281d)), 0.9 + 0.3 * sort(n, r, 80))); }
                for r in 0..4 { for k in 0..7 {
                    let a = sort(n + k, r, 81);
                    if a < 0.12 { continue; }
                    let ou = Vec3::new(-1.5 + 0.5 * k as f32, 0.20, -0.93 + 0.62 * r as f32);
                    // Un rang de choux, un rang de raves.
                    if (r + n) % 2 == 0 { g.boule(ou, Vec3::new(0.17 + 0.06 * a, 0.14, 0.17 + 0.06 * a), blanchi(rvb(if a > 0.6 { 0x768c47 } else { 0x5a743a }))); }
                    else { for d in [-0.10, 0.10] { let c = blanchi(rvb(0x9aa75a)); g.feuille(ou - Vec3::new(0.08, 0.12, 0.0), ou + Vec3::new(d * 2.0, 0.34, d), ou + Vec3::new(0.08, -0.12, 0.0), Vec3::Y, [c, avec(c, 0.9), c]); } }
                } }
                // Une palissade basse, des piquets et deux lattes.
                for (x, z, l, tour) in [(0.0, 1.42, 3.8, false), (0.0, -1.42, 3.8, false), (1.90, 0.0, 2.8, true), (-1.90, 0.0, 2.8, true)] {
                    for h in [0.24, 0.46] { g.boite(Vec3::new(x, h, z), if tour { Vec3::new(0.06, 0.07, l) } else { Vec3::new(l, 0.07, 0.06) }, CLAIR); }
                    for k in 0..5 { let t = (k as f32 / 4.0 - 0.5) * l; g.boite(Vec3::new(if tour { x } else { x + t }, 0.30, if tour { z + t } else { z }), Vec3::new(0.10, 0.62 + 0.1 * sort(n, k, 82), 0.10), BOIS); }
                }
            }
            Quoi::Bois => {
                for r in 0..3 { for k in 0..6 - r { let t = sort(n + k, r, 83); g.boite(Vec3::new(-0.78 + 0.31 * k as f32 + 0.15 * r as f32, 0.14 + 0.25 * r as f32, 0.0), Vec3::new(0.27, 0.23, 0.62 + 0.16 * t), eclairer(if t > 0.5 { CLAIR } else { rvb(0x724b30) }, 0.85 + 0.35 * t)); } }
                if neige { g.boite(Vec3::Y * 0.80, Vec3::new(1.2, 0.08, 0.7), rvb(0xc0d3da)); }
            }
            Quoi::Banc => { g.boite(Vec3::Y * 0.44, Vec3::new(1.7, 0.10, 0.42), blanchi(CLAIR)); for x in [-0.65, 0.65] { g.boite(Vec3::new(x, 0.20, 0.0), Vec3::new(0.14, 0.42, 0.36), BOIS); } }
            Quoi::Linge => {
                for x in [-1.85, 1.85] { g.fut(Vec3::X * x, 0.08, 0.06, 1.75, 5, BOIS); }
                g.boite(Vec3::Y * 1.66, Vec3::new(3.7, 0.05, 0.05), rvb(0xc7a166));
                for k in 0..4 {
                    let (t, x) = (sort(n, k, 84), -1.25 + 0.85 * k as f32);
                    let (l, h) = (0.28 + 0.14 * t, 0.65 + 0.35 * t);
                    let c = avec([LIN, rvb(0x8c5a4a), rvb(0xe0c9a0), rvb(0x5f7488)][(sort(n, k, 85) * 3.99) as usize], 0.93);
                    g.quad(Vec3::new(x - l, 1.66 - h, 0.04), Vec3::new(x + l, 1.66 - h, 0.04), Vec3::new(x + l, 1.66, 0.0), Vec3::new(x - l, 1.66, 0.0), c);
                }
            }
            Quoi::Charrette => {
                for z in [-0.68, 0.68] {
                    // Une roue : huit jantes et quatre rayons.
                    for k in 0..8 { let a = k as f32 / 8.0 * std::f32::consts::TAU; g.boite(Vec3::new(-0.2 + a.cos() * 0.44, 0.52 + a.sin() * 0.44, z), Vec3::new(0.32, 0.32, 0.12), if k % 2 == 0 { rvb(0x3f281d) } else { rvb(0x4d3122) }); }
                    g.boite(Vec3::new(-0.2, 0.52, z), Vec3::new(0.76, 0.09, 0.09), CLAIR);
                    g.boite(Vec3::new(-0.2, 0.52, z), Vec3::new(0.09, 0.76, 0.09), CLAIR);
                }
                for k in 0..4 { g.boite(Vec3::new(-0.2, 0.78, -0.42 + 0.28 * k as f32), Vec3::new(1.9, 0.09, 0.26), eclairer(CLAIR, 0.8 + 0.3 * sort(n, k, 86))); }
                for z in [-0.56, 0.56] { g.boite(Vec3::new(-0.2, 1.0, z), Vec3::new(1.9, 0.36, 0.07), BOIS); g.boite(Vec3::new(1.25, 0.62, z * 0.65), Vec3::new(1.1, 0.10, 0.10), CLAIR); }
                if o.n.is_multiple_of(2) { g.boule(Vec3::new(-0.3, 1.05, 0.0), Vec3::new(0.80, 0.42, 0.48), blanchi(PAILLE)); g.boule(Vec3::new(0.15, 1.16, 0.05), Vec3::new(0.42, 0.32, 0.38), blanchi(rvb(0xe2c48c))); }
            }
            Quoi::Tonneaux => for (k, x) in [-0.45, 0.42].into_iter().enumerate() {
                g.fut(Vec3::X * x, 0.29, 0.38, 0.42, 8, CLAIR);
                g.fut(Vec3::new(x, 0.42, 0.0), 0.38, 0.29, 0.42, 8, eclairer(CLAIR, 0.92));
                for y in [0.22, 0.58] { g.fut(Vec3::new(x, y, 0.0), 0.385, 0.385, 0.07, 8, rvb(0x373344)); }
                if k == 1 { g.fut(Vec3::new(x, 0.80, 0.0), 0.26, 0.26, 0.05, 8, if neige { rvb(0xc0d3da) } else { rvb(0x20494d) }); }
            },
            Quoi::Meule => {
                g.fut(Vec3::ZERO, 1.10, 1.24, 0.95, 9, blanchi(rvb(0x7a5a2e)));
                g.fut(Vec3::Y * 0.95, 1.32, 0.12, 1.25, 9, blanchi(rvb(0x96713a)));
                g.fut(Vec3::Y * 1.9, 0.06, 0.05, 0.65, 4, BOIS);
            }
        }
    }
    g
}

/// Le double en volume d'une volaille du rendu simple.
#[derive(Component)]
pub struct Double(Entity);

pub fn elever(mut c: Commands, a: Res<Atelier>, neuves: Query<(Entity, &Volaille), Added<Volaille>>, doubles: Query<(Entity, &Double)>, la: Query<(), With<Volaille>>, mut mailles: ResMut<Assets<Mesh>>, mut formes: Local<Vec<Handle<Mesh>>>) {
    for (e, d) in &doubles { if !la.contains(d.0) { c.entity(e).despawn(); } }
    if formes.is_empty() {
        for (corps, tete) in [(rvb(0x8f4a24), rvb(0xa6622b)), (rvb(0xdad3c4), rvb(0xf4ecd8)), (rvb(0x282433), rvb(0x373344))] {
            let mut g = Glaise::default();
            g.boule(Vec3::new(0.0, 0.30, 0.0), Vec3::new(0.17, 0.17, 0.25), corps);
            g.boite(Vec3::new(0.0, 0.46, -0.24), Vec3::new(0.09, 0.26, 0.16), tete);
            g.boule(Vec3::new(0.0, 0.50, 0.20), Vec3::splat(0.11), tete);
            g.boite(Vec3::new(0.0, 0.63, 0.20), Vec3::new(0.05, 0.10, 0.14), rvb(0xa6422b));
            g.boite(Vec3::new(0.0, 0.49, 0.34), Vec3::new(0.06, 0.06, 0.10), rvb(0xe58a3c));
            for x in [-0.07, 0.07] { g.boite(Vec3::new(x, 0.08, 0.0), Vec3::new(0.05, 0.18, 0.05), rvb(0xc9632f)); }
            formes.push(mailles.add(g.maille()));
        }
        let (mut g, rose) = (Glaise::default(), rvb(0xb98478));
        g.boule(Vec3::new(0.0, 0.46, 0.0), Vec3::new(0.30, 0.30, 0.52), rose);
        g.boule(Vec3::new(0.0, 0.50, 0.48), Vec3::splat(0.23), rose);
        g.boite(Vec3::new(0.0, 0.46, 0.72), Vec3::new(0.18, 0.16, 0.12), rvb(0x9a6257));
        for x in [-0.13, 0.13] { g.boite(Vec3::new(x, 0.74, 0.46), Vec3::new(0.12, 0.16, 0.06), rvb(0x9a6257)); g.boite(Vec3::new(x * 1.1, 0.56, 0.68), Vec3::splat(0.06), rvb(0x110f18)); for z in [-0.28, 0.28] { g.boite(Vec3::new(x, 0.12, z), Vec3::new(0.11, 0.26, 0.11), rvb(0x9a6257)); } }
        formes.push(mailles.add(g.maille()));
    }
    for (e, v) in &neuves {
        let n = match v.sorte { Plume::Rousse => 0, Plume::Blanche => 1, Plume::Noire => 2, Plume::Cochon => 3 };
        c.spawn((Double(e), Mesh3d(formes[n].clone()), MeshMaterial3d(a.gens.clone()), Transform::default(), Visibility::Hidden));
    }
}

pub fn picorer(la: Query<(&Volaille, &Visibility), Without<Double>>, mut doubles: Query<(&Double, &mut Transform, &mut Visibility)>) {
    for (d, mut t, mut v) in &mut doubles {
        let Ok((k, vu)) = la.get(d.0) else { continue };
        v.set_if_neq(*vu);
        // Par à-coups, comme les gens : seize directions, et un sautillement.
        let cran = std::f32::consts::TAU / 16.0;
        let saut = if ((k.pas * 9.0) as i32) % 2 == 1 && k.sorte != Plume::Cochon { 0.05 } else { 0.0 };
        *t = Transform::from_translation(lieu(k.ou.x, k.ou.y) + Vec3::Y * saut).with_scale(Vec3::splat(if k.sorte == Plume::Cochon { 1.15 } else { 1.35 }))
            .with_rotation(Quat::from_rotation_y((k.vers / cran).round() * cran + std::f32::consts::PI) * Quat::from_rotation_x(if k.picore { 0.55 } else { 0.0 }));
    }
}
