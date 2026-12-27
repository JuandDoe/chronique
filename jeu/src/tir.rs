//! Les flèches en vol, puis plantées dans l'herbe.

use super::*;

const TRAITS: usize = 48;

#[derive(Component)]
pub struct Trait(pub usize);

pub fn preparer(mut c: Commands) {
    for n in 0..TRAITS {
        c.spawn((Trait(n), Sprite::from_color(Color::srgb(0.30, 0.22, 0.14), Vec2::new(0.07, 0.75) * METRE), Transform::from_xyz(0.0, 0.0, 12.0), Visibility::Hidden)).with_children(|c| {
            c.spawn((Sprite::from_color(Color::srgb(0.92, 0.90, 0.84), Vec2::new(0.16, 0.18) * METRE), Transform::from_xyz(0.0, -0.32 * METRE, 0.1)));
            c.spawn((Sprite::from_color(Color::srgb(0.80, 0.82, 0.85), Vec2::new(0.10, 0.12) * METRE), Transform::from_xyz(0.0, 0.38 * METRE, 0.1)));
        });
    }
}

pub fn voler(p: Res<Partie>, temps: Res<Time<Fixed>>, mut traits: Query<(&Trait, &mut Transform, &mut Visibility)>) {
    let v: Vec<_> = p.b.fleches.iter().rev().take(TRAITS).collect();
    for (n, mut t, mut vu) in &mut traits {
        let Some(f) = v.get(n.0) else { if *vu != Visibility::Hidden { *vu = Visibility::Hidden; } continue };
        let (de, vers) = (ecran(f.de.0, f.de.1), ecran(f.vers.0, f.vers.1));
        let part = ((p.b.tic - f.depart) as f32 + temps.overstep_fraction()) / (f.arrivee - f.depart).max(1) as f32;
        let sens = (vers - de).normalize_or(Vec2::Y);
        // Manquée, elle va se ficher un peu plus loin, chacune à sa place.
        let k = (f.depart * 37 % 11) as f32 / 11.0;
        let fin = vers + (sens * (0.6 + 1.6 * k) + sens.perp() * (k - 0.5) * 1.6) * METRE;
        let plantee = part >= 1.0;
        t.translation = de.lerp(fin, part.min(1.0)).extend(if plantee { 6.0 } else { 12.0 });
        t.rotation = Quat::from_rotation_z(sens.y.atan2(sens.x) - std::f32::consts::FRAC_PI_2);
        t.scale = Vec3::new(1.0, if plantee { 0.6 } else { 1.0 }, 1.0);
        *vu = Visibility::Inherited;
    }
}
