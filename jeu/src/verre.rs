//! Ce qui brille sur une terre morte.

use super::*;

#[derive(Component)]
pub struct Eclat(usize);

pub fn preparer(mut c: Commands, mut formes: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>) {
    let (rond, lueur) = (formes.add(Circle::new(0.5)), [0.10, 0.20].map(|a| teintes.add(Color::srgba(0.62, 0.95, 0.96, a))));
    for n in 0..8 {
        c.spawn((Eclat(n), Transform::from_xyz(0.0, 0.0, 5.5), Visibility::Hidden)).with_children(|c| {
            for (t, l) in [1.3, 0.8].into_iter().zip(&lueur) { c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(l.clone()), Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::splat(t * METRE)))); }
            c.spawn((Sprite::from_color(Color::srgb(0.10, 0.16, 0.20), Vec2::new(0.24, 0.46) * METRE), Transform::from_xyz(0.03 * METRE, -0.04 * METRE, 0.2)));
            c.spawn((Sprite::from_color(Color::srgb(0.70, 0.96, 0.96), Vec2::new(0.16, 0.40) * METRE), Transform::from_xyz(0.0, 0.0, 0.3)));
        });
    }
}

pub fn briller(p: Res<Partie>, temps: Res<Time>, mut la: Query<(&Eclat, &mut Transform, &mut Visibility)>) {
    for (e, mut ou, mut vu) in &mut la {
        let Some(&(x, y)) = p.b.plan.eclats.get(e.0) else { vu.set_if_neq(Visibility::Hidden); continue };
        vu.set_if_neq(Visibility::Inherited);
        ou.translation = ecran(x * CASE + CASE / 2, y * CASE + CASE / 2).extend(5.5);
        ou.rotation = Quat::from_rotation_z(0.6 + (x * 7 + y * 3) as f32);
        // Un battement lent, chacun le sien.
        ou.scale = Vec3::splat(1.0 + 0.18 * (temps.elapsed_secs() * 1.7 + x as f32).sin());
    }
}
