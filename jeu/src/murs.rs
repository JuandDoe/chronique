//! Devant les pieux : un chêne sur des roues, et des échelles.

use super::*;

/// Le chariot, et le tronc qui balance dessous.
#[derive(Component)]
pub struct Belier;
#[derive(Component)]
pub struct Tronc;
#[derive(Component)]
pub struct Echelle(usize);

const BOIS: Color = Color::srgb(0.36, 0.25, 0.15);
const SOMBRE: Color = Color::srgb(0.20, 0.14, 0.09);

pub fn preparer(mut c: Commands, mut formes: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>) {
    let rond = formes.add(Circle::new(0.5));
    let mut teinte = |r: f32, v: f32, b: f32| teintes.add(Color::srgb(r, v, b));
    let (fer, oeil, noir) = (teinte(0.42, 0.43, 0.46), teinte(0.93, 0.90, 0.80), teinte(0.06, 0.05, 0.05));
    // Dessiné vers le haut de l'écran, la tête devant.
    c.spawn((Belier, Transform::from_xyz(0.0, 0.0, 6.0), Visibility::Hidden)).with_children(|c| {
        for s in [-1.0, 1.0] { for y in [-1.8, -0.6, 0.6, 1.8] { c.spawn((Sprite::from_color(SOMBRE, Vec2::new(0.26, 0.85) * METRE), Transform::from_xyz(s * 1.05 * METRE, y * METRE, 0.0))); } }
        c.spawn((Tronc, Transform::default(), Visibility::Inherited)).with_children(|c| {
            for (large, clair) in [(0.80, 0.30), (0.50, 0.40), (0.20, 0.48)] { c.spawn((Sprite::from_color(Color::srgb(clair, clair * 0.70, clair * 0.44), Vec2::new(large, 6.4) * METRE), Transform::from_xyz(0.0, 0.3 * METRE, 0.2 - large * 0.05))); }
            c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(fer.clone()), Transform::from_xyz(0.0, 3.5 * METRE, 0.22).with_scale(Vec3::new(1.05 * METRE, 1.2 * METRE, 1.0))));
            // Quelqu'un lui a peint des yeux.
            for s in [-1.0, 1.0] {
                c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(oeil.clone()), Transform::from_xyz(s * 0.26 * METRE, 3.55 * METRE, 0.23).with_scale(Vec3::splat(0.30 * METRE))));
                c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(noir.clone()), Transform::from_xyz(s * 0.26 * METRE, 3.62 * METRE, 0.24).with_scale(Vec3::splat(0.13 * METRE))));
            }
        });
        // La peau de bœuf, mouillée, bombée au milieu.
        for (large, clair) in [(2.0, 0.27), (1.4, 0.33), (0.6, 0.39)] { c.spawn((Sprite::from_color(Color::srgb(clair, clair * 0.74, clair * 0.56), Vec2::new(large, 3.9) * METRE), Transform::from_xyz(0.0, 0.0, 0.5 - large * 0.05))); }
        for y in [-1.9, 0.0, 1.9] { c.spawn((Sprite::from_color(SOMBRE, Vec2::new(2.1, 0.10) * METRE), Transform::from_xyz(0.0, y * METRE, 0.52))); }
    });
    for n in 0..4 {
        c.spawn((Echelle(n), Transform::from_xyz(0.0, 0.0, 6.0), Visibility::Hidden)).with_children(|c| {
            for s in [-1.0, 1.0] { c.spawn((Sprite::from_color(BOIS, Vec2::new(0.13, 4.2) * METRE), Transform::from_xyz(s * 0.36 * METRE, -0.9 * METRE, 0.1))); }
            for k in 0..9 { c.spawn((Sprite::from_color(Color::srgb(0.52, 0.39, 0.25), Vec2::new(0.78, 0.10) * METRE), Transform::from_xyz(0.0, (-2.8 + k as f32 * 0.47) * METRE, 0.11))); }
        });
    }
}

fn poser(ou: &mut Transform, c: (i32, i32), d: (i32, i32)) {
    let cap = Vec2::new(d.0 as f32, -d.1 as f32).normalize_or_zero();
    ou.translation = ecran(c.0 * CASE + CASE / 2, c.1 * CASE + CASE / 2).extend(6.0);
    ou.rotation = Quat::from_rotation_z(cap.y.atan2(cap.x) - std::f32::consts::FRAC_PI_2);
}

pub fn dresser(p: Res<Partie>, temps: Res<Time>, mut b: Single<(&mut Transform, &mut Visibility), (With<Belier>, Without<Tronc>, Without<Echelle>)>, mut t: Single<&mut Transform, (With<Tronc>, Without<Echelle>)>, mut e: Query<(&Echelle, &mut Transform, &mut Visibility), Without<Tronc>>) {
    let (ou, vu) = &mut *b;
    match p.b.belier() {
        Some((c, d, frappe)) => {
            vu.set_if_neq(Visibility::Inherited);
            poser(ou, c, d);
            // On le tire lentement, il repart d'un coup.
            let x = (temps.elapsed_secs() * 0.45).fract();
            t.translation.y = if frappe { if x < 0.75 { -1.3 * x / 0.75 } else { -1.3 + 1.9 * ((x - 0.75) / 0.12).min(1.0) } } else { 0.0 } * METRE;
        }
        None => { vu.set_if_neq(Visibility::Hidden); }
    }
    let v = p.b.echelles();
    for (n, mut ou, mut vu) in &mut e {
        let Some(&(c, d)) = v.get(n.0) else { vu.set_if_neq(Visibility::Hidden); continue };
        vu.set_if_neq(Visibility::Inherited);
        poser(&mut ou, c, d);
    }
}
