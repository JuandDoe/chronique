//! La charrette de l'impôt, arrêtée devant un arbre qu'on a scié du matin.

use super::*;

#[derive(Component)]
pub struct Charrette;

const BOIS: Color = Color::srgb(0.33, 0.22, 0.13);
const SOMBRE: Color = Color::srgb(0.19, 0.13, 0.08);

pub fn preparer(mut c: Commands, mut formes: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>) {
    let rond = formes.add(Circle::new(0.5));
    let mut teinte = |r: f32, v: f32, b: f32, a: f32| teintes.add(Color::srgba(r, v, b, a));
    let (boeuf, robe, corne, lueur, feuille) = (teinte(0.44, 0.30, 0.19, 1.0), teinte(0.62, 0.50, 0.37, 1.0), teinte(0.86, 0.82, 0.70, 1.0), teinte(1.0, 0.78, 0.36, 0.28), teinte(0.17, 0.30, 0.14, 1.0));
    // Dessinée vers le haut de l'écran, les bœufs devant.
    c.spawn((Charrette, Transform::from_xyz(0.0, 0.0, 3.0), Visibility::Hidden)).with_children(|c| {
        for s in [-1.0, 1.0] { for y in [-0.9, 0.9] { c.spawn((Sprite::from_color(SOMBRE, Vec2::new(0.28, 1.15) * METRE), Transform::from_xyz(s * 1.12 * METRE, y * METRE, 0.0))); } }
        c.spawn((Sprite::from_color(BOIS, Vec2::new(2.0, 3.6) * METRE), Transform::from_xyz(0.0, 0.0, 0.1)));
        // La bâche, plus claire au milieu, là où elle est bombée.
        for (large, clair) in [(1.8, 0.52), (1.25, 0.62), (0.6, 0.70)] { c.spawn((Sprite::from_color(Color::srgb(clair, clair * 0.92, clair * 0.74), Vec2::new(large, 3.2) * METRE), Transform::from_xyz(0.0, -0.05 * METRE, 0.2 + large * -0.01 + 0.05))); }
        for y in [-1.2, -0.4, 0.4, 1.2] { c.spawn((Sprite::from_color(Color::srgb(0.40, 0.35, 0.26), Vec2::new(1.85, 0.08) * METRE), Transform::from_xyz(0.0, y * METRE, 0.3))); }
        c.spawn((Sprite::from_color(BOIS, Vec2::new(0.16, 3.4) * METRE), Transform::from_xyz(0.0, 3.0 * METRE, 0.1)));
        for s in [-1.0, 1.0] {
            let robe = if s < 0.0 { &boeuf } else { &robe };
            c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(robe.clone()), Transform::from_xyz(s * 0.62 * METRE, 3.5 * METRE, 0.2).with_scale(Vec3::new(0.95 * METRE, 2.2 * METRE, 1.0))));
            c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(robe.clone()), Transform::from_xyz(s * 0.62 * METRE, 4.75 * METRE, 0.21).with_scale(Vec3::new(0.55 * METRE, 0.8 * METRE, 1.0))));
            for k in [-1.0, 1.0] { c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(corne.clone()), Transform::from_xyz((s * 0.62 + k * 0.33) * METRE, 4.85 * METRE, 0.22).with_rotation(Quat::from_rotation_z(k * 0.9)).with_scale(Vec3::new(0.12 * METRE, 0.42 * METRE, 1.0)))); }
            // Deux lanternes, comme on l'avait dit.
            c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(lueur.clone()), Transform::from_xyz(s * 1.05 * METRE, 1.75 * METRE, 0.4).with_scale(Vec3::splat(3.0 * METRE))));
            c.spawn((Sprite::from_color(Color::srgb(1.0, 0.86, 0.5), Vec2::splat(0.24 * METRE)), Transform::from_xyz(s * 1.05 * METRE, 1.75 * METRE, 0.41)));
        }
        c.spawn((Sprite::from_color(BOIS, Vec2::new(1.7, 0.18) * METRE), Transform::from_xyz(0.0, 4.25 * METRE, 0.3)));
        // L'arbre, en travers.
        c.spawn((Sprite::from_color(SOMBRE, Vec2::new(9.0, 0.55) * METRE), Transform::from_xyz(-0.6 * METRE, 7.0 * METRE, 0.1).with_rotation(Quat::from_rotation_z(0.08))));
        for k in 0..9 { let x = -6.4 + k as f32 * 0.55; c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(feuille.clone()), Transform::from_xyz(x * METRE, (6.55 + (k * 7 % 5) as f32 * 0.32 - 0.5) * METRE, 0.2 + k as f32 * 0.001).with_scale(Vec3::splat((1.3 + (k % 3) as f32 * 0.35) * METRE)))); }
    });
}

pub fn arreter(p: Res<Partie>, mut c: Single<(&mut Transform, &mut Visibility), With<Charrette>>) {
    let (ou, vu) = &mut *c;
    let Some((k, d)) = p.b.charrette() else { vu.set_if_neq(Visibility::Hidden); return };
    vu.set_if_neq(Visibility::Inherited);
    let cap = Vec2::new(d.0 as f32, -d.1 as f32).normalize_or_zero();
    ou.translation = ecran(k.0 * CASE + CASE / 2, k.1 * CASE + CASE / 2).extend(3.0);
    ou.rotation = Quat::from_rotation_z(cap.y.atan2(cap.x) - std::f32::consts::FRAC_PI_2);
}
