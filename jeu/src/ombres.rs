//! Ceux qui vivraient encore si tu n'étais jamais venu. Ils se tiennent en cercle, et ne disent rien.

use super::*;

#[derive(Component)]
pub struct Ombre(usize);

pub fn venir(mut c: Commands, p: Res<Partie>, f: Res<Formes>, mut teintes: ResMut<Assets<ColorMaterial>>, la: Query<Entity, With<Ombre>>) {
    let n = p.ailleurs.as_ref().map_or(0, |a| a.1.ombres.len());
    if la.iter().count() == n { return; }
    for e in &la { c.entity(e).despawn(); }
    let (robe, tete) = (teintes.add(Color::srgba(0.36, 0.50, 0.68, 0.55)), teintes.add(Color::srgba(0.74, 0.84, 0.95, 0.85)));
    for k in 0..n {
        c.spawn((Ombre(k), Transform::default(), Visibility::Hidden)).with_children(|c| {
            c.spawn((Mesh2d(f.corps.clone()), MeshMaterial2d(robe.clone()), Transform::from_xyz(0.0, 0.0, 0.0)));
            c.spawn((Mesh2d(f.tete.clone()), MeshMaterial2d(tete.clone()), Transform::from_xyz(0.0, 0.03 * METRE, 0.1)));
        });
    }
}

/// Autour de nous, ou de ce qui reste de nous, tournés vers le milieu.
pub fn attendre(p: Res<Partie>, temps: Res<Time>, mut la: Query<(&Ombre, &mut Transform, &mut Visibility)>) {
    let moi = p.b.moi;
    let ou = p.b.corps_de(moi).map(|c| (c.x, c.y)).or_else(|| p.b.depouilles.iter().find(|d| d.qui == moi).map(|d| (d.x, d.y)));
    let n = p.ailleurs.as_ref().map_or(1, |a| a.1.ombres.len().max(1));
    for (o, mut t, mut v) in &mut la {
        let Some((x, y)) = ou else { v.set_if_neq(Visibility::Hidden); continue };
        v.set_if_neq(Visibility::Inherited);
        let a = o.0 as f32 / n as f32 * std::f32::consts::TAU + 0.4;
        let loin = METRE * (2.6 + 0.15 * (temps.elapsed_secs() * 0.7 + o.0 as f32 * 2.1).sin());
        t.translation = (ecran(x, y) + Vec2::from_angle(a) * loin).extend(9.0);
        t.rotation = Quat::from_rotation_z(a + std::f32::consts::FRAC_PI_2);
    }
}
