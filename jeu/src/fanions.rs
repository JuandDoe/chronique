//! Là où quelqu'un a crié de tenir : un bâton planté dans la terre, et un chiffon au bout. Le nôtre est jaune, celui d'en face est rouge.

use super::*;

/// Son rang, et s'il est à nous.
#[derive(Component)]
pub struct Fanion(usize, pub bool);

pub fn preparer(mut c: Commands) {
    for (n, notre) in [(0, true), (1, true), (2, true), (3, true), (4, true), (0, false), (1, false)] {
        c.spawn((Fanion(n, notre), Transform::from_xyz(0.0, 0.0, 6.0), Visibility::Hidden)).with_children(|c| {
            let (clair, passe) = if notre { (Color::srgb(0.88, 0.66, 0.22), Color::srgb(0.68, 0.48, 0.15)) } else { (Color::srgb(0.66, 0.22, 0.17), Color::srgb(0.46, 0.14, 0.12)) };
            let mut poser = |x: f32, y: f32, z: f32, taille: Vec2, t: Color| { c.spawn((Sprite::from_color(t, taille * METRE), Transform::from_xyz(x * METRE, y * METRE, z))); };
            // La terre retournée au pied, l'ombre couchée, le bâton, puis trois lés de chiffon, de plus en plus courts.
            poser(0.0, 0.0, 0.0, Vec2::splat(0.42), Color::srgb(0.27, 0.19, 0.12));
            poser(0.55, -0.22, 0.05, Vec2::new(1.2, 0.12), Color::srgba(0.0, 0.0, 0.0, 0.30));
            poser(0.0, 0.62, 0.1, Vec2::new(0.13, 1.35), Color::srgb(0.36, 0.25, 0.15));
            for (k, h) in [0.62, 0.44, 0.24].into_iter().enumerate() { poser(0.24 + 0.34 * k as f32, 1.0 - 0.04 * k as f32, 0.2, Vec2::new(0.35, h), if k == 1 { passe } else { clair }); }
        });
    }
}

pub fn planter(p: Res<Partie>, mut f: Query<(&Fanion, &mut Transform, &mut Visibility)>) {
    let v = p.b.fanions();
    for (n, mut ou, mut vu) in &mut f {
        let Some(&((x, y), _)) = v.iter().filter(|x| x.1 == n.1).nth(n.0) else { vu.set_if_neq(Visibility::Hidden); continue };
        vu.set_if_neq(Visibility::Inherited);
        // Au bord de la case : on doit pouvoir s'y tenir.
        ou.translation = ecran(x * CASE + 85, y * CASE + 20).extend(6.0);
    }
}
