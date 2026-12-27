//! Ce qui se cache hors des routes : une source, une grotte, des pierres debout, un chêne, une charrette couchée. Et ceux qui n'en sont pas revenus.

use super::*;
use chronique::bulle::sauvage::Reste;

#[derive(Component)]
pub struct Endroit(pub Reste);
/// Le numéro de son double en volume.
pub fn rang(r: Reste) -> usize { match r { Reste::Endroit(m) => m as usize, Reste::Mort(_) => 5 } }

pub fn semer(mut c: Commands, p: Res<Partie>, mut formes: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>, la: Query<(Entity, &Endroit)>, mut scene: Local<u32>) {
    let neuf = *scene != p.b.scene;
    *scene = p.b.scene;
    for (e, t) in &la { if neuf || !p.b.curiosites.iter().any(|x| x.quoi == t.0) { c.entity(e).despawn(); } }
    let rond = formes.add(Circle::new(1.0));
    for t in &p.b.curiosites {
        if !neuf && la.iter().any(|x| x.1.0 == t.quoi) { continue; }
        let mut dessin: Vec<(bool, f32, f32, f32, f32, f32, Color)> = vec![];
        // Rond ou carré, où, quelle taille, quel angle, quelle couleur : du sol vers le ciel.
        let mut trait_ = |r: bool, x: f32, y: f32, l: f32, h: f32, a: f32, c: Color| dessin.push((r, x, y, l, h, a, c));
        let gris = |k: f32| Color::srgb(0.46 * k, 0.45 * k, 0.43 * k);
        let nuit = Color::srgba(0.0, 0.0, 0.0, 0.32);
        match t.quoi {
            Reste::Endroit(Merveille::Source) => {
                for k in 0..11 { let a = k as f32 * 0.571; let r = 1.55 + 0.18 * (k % 3) as f32; trait_(true, a.cos() * r, a.sin() * r * 0.8, 0.42, 0.36, a, gris(0.85 + 0.12 * (k % 4) as f32)); }
                trait_(true, 0.0, 0.0, 1.45, 1.10, 0.0, Color::srgb(0.20, 0.38, 0.44));
                trait_(true, 0.15, 0.10, 0.95, 0.66, 0.3, Color::srgb(0.34, 0.58, 0.62));
                trait_(true, 0.35, 0.25, 0.30, 0.16, 0.3, Color::srgb(0.78, 0.90, 0.90));
            }
            Reste::Endroit(Merveille::Grotte) => {
                for (x, y, l, h, k) in [(-1.5, 0.7, 1.5, 1.2, 0.80), (1.4, 0.8, 1.6, 1.3, 0.90), (0.0, 1.5, 2.2, 1.1, 1.05), (-0.6, 1.9, 1.0, 0.6, 1.25), (1.0, 1.7, 0.8, 0.5, 1.30)] { trait_(true, x, y, l, h, 0.0, gris(k)); }
                trait_(true, 0.0, 0.25, 0.85, 1.05, 0.0, Color::srgb(0.05, 0.04, 0.05));
                trait_(false, 0.5, -0.9, 0.7, 0.14, 0.5, Color::srgb(0.30, 0.20, 0.12));
                trait_(false, 0.5, -0.9, 0.7, 0.14, -0.6, Color::srgb(0.25, 0.16, 0.10));
            }
            Reste::Endroit(Merveille::Pierres) => for k in 0..9 {
                let a = k as f32 * std::f32::consts::TAU / 9.0;
                let (x, y) = (a.cos() * 2.5, a.sin() * 2.5);
                if k == 4 { trait_(false, x, y, 1.3, 0.55, a + 0.9, gris(0.95)); continue; }
                trait_(false, x + 0.28, y - 0.32, 0.80, 0.50, a + 1.57, nuit);
                trait_(false, x, y, 0.80, 0.46, a + 1.57, gris(0.80));
                trait_(false, x - 0.05, y + 0.06, 0.62, 0.28, a + 1.57, gris(1.30));
            },
            Reste::Endroit(Merveille::Arbre) => {
                trait_(true, 0.8, -0.9, 4.4, 4.0, 0.0, nuit);
                for k in 0..9 { let a = k as f32 * 0.70; trait_(true, a.cos() * 2.5, a.sin() * 2.4, 1.75, 1.65, 0.0, Color::srgb(0.17, 0.27, 0.11)); }
                for k in 0..7 { let a = k as f32 * 0.90 + 0.4; trait_(true, a.cos() * 1.7 - 0.2, a.sin() * 1.7 + 0.2, 1.25, 1.15, 0.0, Color::srgb(0.25 + 0.02 * (k % 3) as f32, 0.37, 0.15)); }
                for k in 0..5 { let a = k as f32 * 1.26; trait_(true, a.cos() * 0.8 - 0.3, a.sin() * 0.8 + 0.3, 0.80, 0.70, 0.0, Color::srgb(0.36, 0.48, 0.20)); }
            }
            Reste::Endroit(Merveille::Epave) => {
                trait_(false, 0.2, -0.25, 2.7, 1.5, 0.25, nuit);
                trait_(false, 0.0, 0.0, 2.6, 1.3, 0.25, Color::srgb(0.33, 0.22, 0.13));
                for k in 0..4 { trait_(false, -0.15 + 0.08 * k as f32, -0.42 + 0.28 * k as f32, 2.45, 0.05, 0.25, Color::srgb(0.20, 0.13, 0.08)); }
                trait_(false, 0.45, 0.15, 1.25, 1.05, 0.45, Color::srgb(0.68, 0.63, 0.52));
                trait_(false, 0.40, 0.25, 0.85, 0.60, 0.45, Color::srgb(0.78, 0.74, 0.63));
                for (x, y) in [(-1.5, 0.9), (1.7, -0.9)] {
                    trait_(true, x, y, 0.55, 0.55, 0.0, Color::srgb(0.24, 0.15, 0.09)); trait_(true, x, y, 0.38, 0.38, 0.0, Color::srgb(0.40, 0.42, 0.24));
                    trait_(false, x, y, 1.0, 0.09, 0.6, Color::srgb(0.24, 0.15, 0.09)); trait_(false, x, y, 1.0, 0.09, 2.17, Color::srgb(0.24, 0.15, 0.09)); }
            }
            Reste::Mort(_) => {
                let os = Color::srgb(0.86, 0.82, 0.72);
                trait_(true, 0.0, 0.0, 1.25, 0.70, 0.2, Color::srgba(0.20, 0.17, 0.10, 0.55));
                trait_(false, 0.05, 0.0, 0.85, 0.46, 0.2, Color::srgb(0.36, 0.23, 0.20));
                for k in 0..4 { trait_(false, -0.25 + 0.15 * k as f32, -0.04 + 0.03 * k as f32, 0.06, 0.42, 0.2, os); }
                trait_(true, -0.68, -0.14, 0.17, 0.15, 0.0, os);
                trait_(false, 0.72, 0.28, 0.60, 0.08, 0.5, os);
                trait_(false, 0.76, -0.02, 0.60, 0.08, -0.1, os);
                trait_(true, 0.15, -0.55, 0.16, 0.14, 0.0, Color::srgb(0.62, 0.42, 0.18));
            }
        }
        c.spawn((Endroit(t.quoi), Transform::from_translation(ecran(t.x, t.y).extend(2.3)), Visibility::Inherited)).with_children(|c| {
            for (n, (r, x, y, l, h, a, teinte)) in dessin.into_iter().enumerate() {
                let t = Transform::from_xyz(x * METRE, y * METRE, 0.01 * n as f32).with_rotation(Quat::from_rotation_z(a));
                if r { c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(teintes.add(teinte)), t.with_scale(Vec3::new(l * METRE, h * METRE, 1.0)))); } else { c.spawn((Sprite::from_color(teinte, Vec2::new(l, h) * METRE), t)); }
            }
        });
    }
}
