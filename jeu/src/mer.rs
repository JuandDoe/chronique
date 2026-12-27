//! Le bateau des gens de la mer : il remonte le fleuve, accoste, et repart.

use super::*;

/// La coque, et tout ce qu'elle porte.
#[derive(Component)]
pub struct Bateau;

const BOIS: Color = Color::srgb(0.30, 0.19, 0.11);

pub fn preparer(mut c: Commands, mut formes: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>) {
    let rond = formes.add(Circle::new(0.5));
    let mut teinte = |r: f32, v: f32, b: f32| teintes.add(Color::srgb(r, v, b));
    let (coque, pont, rouge, clair) = (teinte(0.22, 0.14, 0.08), teinte(0.42, 0.29, 0.17), teinte(0.56, 0.17, 0.13), teinte(0.80, 0.74, 0.58));
    c.spawn((Bateau, Transform::from_xyz(0.0, 0.0, 8.0), Visibility::Hidden)).with_children(|c| {
        // Longue et fine, la proue haute : dessinée vers le haut de l'écran.
        c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(coque), Transform::from_scale(Vec3::new(4.0 * METRE, 17.0 * METRE, 1.0))));
        c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(pont), Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::new(3.0 * METRE, 14.8 * METRE, 1.0))));
        for k in -4..=4 { c.spawn((Sprite::from_color(BOIS, Vec2::new(2.7, 0.28) * METRE), Transform::from_xyz(0.0, k as f32 * 1.35 * METRE, 0.2))); }
        // Un bouclier par rame, une couleur sur deux.
        for k in -4..=4 {
            for s in [-1.0, 1.0] {
                let large = 1.95 * (1.0 - (k as f32 / 7.4).powi(2)).sqrt();
                c.spawn((Sprite::from_color(BOIS, Vec2::new(2.5, 0.12) * METRE), Transform::from_xyz(s * (large + 1.2) * METRE, (k as f32 * 1.35 - 0.3) * METRE, 0.05).with_rotation(Quat::from_rotation_z(-s * 0.18))));
                c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(if (k + (s > 0.0) as i32).rem_euclid(2) == 0 { rouge.clone() } else { clair.clone() }), Transform::from_xyz(s * large * METRE, k as f32 * 1.35 * METRE, 0.3).with_scale(Vec3::splat(0.95 * METRE))));
            }
        }
        // La voile, à demi carguée, et sa vergue.
        for k in -3..=3 { c.spawn((Sprite::from_color(if k % 2 == 0 { Color::srgb(0.84, 0.78, 0.62) } else { Color::srgb(0.60, 0.19, 0.15) }, Vec2::new(0.98, 1.7) * METRE), Transform::from_xyz(k as f32 * 0.96 * METRE, 0.6 * METRE, 0.4))); }
        c.spawn((Sprite::from_color(BOIS, Vec2::new(7.4, 0.26) * METRE), Transform::from_xyz(0.0, -0.25 * METRE, 0.5)));
    });
}

/// Il vient de l'aval, le long de la berge, et ralentit en touchant les planches.
pub fn voguer(p: Res<Partie>, temps: Res<Time>, mut bateau: Single<(&mut Transform, &mut Visibility), With<Bateau>>) {
    let (ou, vu) = &mut *bateau;
    let Some((c, d, reste)) = p.b.bateau() else { vu.set_if_neq(Visibility::Hidden); return };
    vu.set_if_neq(Visibility::Inherited);
    let eau = Vec2::new(d.0 as f32, -d.1 as f32).normalize_or_zero();
    let long = Vec2::new(-eau.y, eau.x);
    let but = ecran(c.0 * CASE + CASE / 2, c.1 * CASE + CASE / 2) + eau * 4.6 * METRE;
    let houle = (temps.elapsed_secs() * 1.3).sin();
    ou.translation = (but - long * reste * reste * 60.0 * METRE + eau * houle * 0.12 * METRE).extend(8.0);
    ou.rotation = Quat::from_rotation_z(long.y.atan2(long.x) - std::f32::consts::FRAC_PI_2 + houle * 0.012);
}
