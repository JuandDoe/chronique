//! Là où l'on a trouvé un mort : l'herbe brune, le drap resté là, et une chandelle que quelqu'un rallume.

use super::*;

/// La trace du mort que voici.
#[derive(Component)]
pub struct Trace(pub Pid);
#[derive(Component)]
pub struct Meche(f32);

pub fn poser(mut c: Commands, p: Res<Partie>, f: Res<Formes>, mut formes: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>, la: Query<(Entity, &Trace)>, mut scene: Local<u32>) {
    let neuf = *scene != p.b.scene;
    *scene = p.b.scene;
    for (e, t) in &la { if neuf || !p.b.traces.iter().any(|x| x.victime == t.0) { c.entity(e).despawn(); } }
    for t in &p.b.traces {
        if !neuf && la.iter().any(|x| x.1.0 == t.victime) { continue; }
        let tour = Quat::from_rotation_z(t.victime as f32 * 1.3);
        c.spawn((Trace(t.victime), Transform::from_translation(ecran(t.x, t.y).extend(2.2)).with_rotation(tour), Visibility::Inherited)).with_children(|c| {
            for (x, y, l, h) in [(0.0, 0.0, 2.7, 2.1), (0.75, 0.40, 1.1, 1.0), (-0.85, -0.35, 0.9, 0.8)] { c.spawn((Mesh2d(f.ombre.clone()), MeshMaterial2d(teintes.add(Color::srgba(0.26, 0.13, 0.08, 0.62))), Transform::from_xyz(x * METRE, y * METRE, 0.0).with_scale(Vec3::new(l, h, 1.0)))); }
            let mut plaque = |x: f32, y: f32, l: f32, h: f32, z: f32, teinte: Color| { c.spawn((Sprite::from_color(teinte, Vec2::new(l, h) * METRE), Transform::from_xyz(x * METRE, y * METRE, z))); };
            // Un coin de drap, plié sur lui-même.
            plaque(-0.12, 0.06, 0.82, 0.50, 0.1, Color::srgb(0.72, 0.68, 0.60));
            plaque(-0.20, 0.10, 0.60, 0.36, 0.2, Color::srgb(0.88, 0.85, 0.77));
            plaque(0.72, -0.30, 0.15, 0.15, 0.3, Color::srgb(0.94, 0.90, 0.76));
            c.spawn((Meche(t.victime as f32), Mesh2d(formes.add(Circle::new(0.5))), MeshMaterial2d(teintes.add(Color::srgba(1.0, 0.72, 0.30, 0.35))), Transform::from_xyz(0.72 * METRE, -0.30 * METRE, 0.4).with_scale(Vec3::splat(0.9 * METRE))));
        });
    }
}

pub fn vaciller(temps: Res<Time>, mut la: Query<(&Meche, &mut Transform)>) {
    for (m, mut t) in &mut la { let s = temps.elapsed_secs() * 5.0 + m.0; t.scale = Vec3::splat(METRE * (0.85 + 0.12 * s.sin() + 0.08 * (s * 2.3).sin())); }
}
