//! Ce qui tombe du ciel, et ce qui cache l'horizon.

use super::*;
use bevy::{asset::RenderAssetUsages, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};

const GOUTTES: usize = 420;
/// La fenêtre du ciel, en unités de la vue : les gouttes y tournent en rond.
const PAN: Vec2 = Vec2::new(1700.0, 1100.0);

/// Une goutte ou un flocon : sa place dans la fenêtre, et son caractère.
#[derive(Component)]
pub struct Goutte { ou: Vec2, k: f32 }
#[derive(Component)]
pub struct Brume;

/// D'une ruine, d'un village déserté, d'une maison brûlée, il ne reste que les murs : le ciel y entre.
pub fn a_ciel_ouvert(b: &Bulle, n: usize) -> bool { b.desert() || b.plan.batiments[n].usage == Usage::Ruine || b.brule(n) }
/// Voit-on une pièce, à l'abri du ciel ?
pub fn sous_un_toit(b: &Bulle) -> bool { b.pieces.iter().any(|&n| !a_ciel_ouvert(b, n)) }

pub fn preparer(mut c: Commands, mut images: ResMut<Assets<Image>>) {
    for n in 0..GOUTTES {
        // Un vrai brassage : sinon les flocons tombent en file indienne.
        let h = |s: u32| {
            let mut x = (n as u32 + 1).wrapping_mul(0x9E37_79B9) ^ s.wrapping_mul(0x85EB_CA6B);
            for _ in 0..2 { x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D); }
            ((x ^ (x >> 16)) % 10_000) as f32 / 10_000.0
        };
        c.spawn((Goutte { ou: Vec2::new(h(1), h(2)) * PAN, k: h(3) }, Sprite::from_color(Color::WHITE, Vec2::ONE), Transform::from_xyz(0.0, 0.0, 48.0), Visibility::Hidden));
    }
    // Un trou clair autour de soi, puis plus rien.
    const N: i32 = 128;
    let data = (0..N * N).flat_map(|i| {
        let (x, y) = ((i % N) as f32 / N as f32 * 2.0 - 1.0, (i / N) as f32 / N as f32 * 2.0 - 1.0);
        let d = ((x * x + y * y).sqrt() * 3.2 - 0.35).clamp(0.0, 1.0);
        [255, 255, 255, (d * d * (3.0 - 2.0 * d) * 235.0) as u8]
    }).collect();
    let image = images.add(Image::new(Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD));
    c.spawn((Brume, Sprite { image, color: Color::NONE, custom_size: Some(Vec2::splat(COTE as f32 * METRE * 2.4)), ..default() }, Transform::from_xyz(0.0, 0.0, 47.0)));
}

/// Le vent, la vitesse, l'allongement : la pluie raye, la neige danse, la tempête fouette.
pub fn tomber(p: Res<Partie>, temps: Res<Time>, cam: Single<(&Transform, &Projection), With<Vue>>, mut gouttes: Query<(&mut Goutte, &mut Transform, &mut Sprite, &mut Visibility), Without<Vue>>) {
    let ciel = p.b.ciel();
    // Sous un toit, on voit la pièce, pas l'averse.
    let part = if !sous_un_toit(&p.b) { match ciel { Ciel::Pluie => 1.0, Ciel::Neige => 0.55, Ciel::Tempete => 1.0, _ => 0.0 } } else { 0.0 };
    let Projection::Orthographic(o) = cam.1 else { return };
    let dt = if p.pause { 0.0 } else { temps.delta_secs() };
    for (n, (mut g, mut t, mut s, mut v)) in gouttes.iter_mut().enumerate() {
        let vu = if (n as f32) < part * GOUTTES as f32 { Visibility::Inherited } else { Visibility::Hidden };
        if *v != vu { *v = vu; }
        if vu == Visibility::Hidden { continue; }
        let (vitesse, taille, couleur) = match ciel {
            Ciel::Pluie => (Vec2::new(-130.0, -950.0 - 250.0 * g.k), Vec2::new(1.3, 20.0 + 10.0 * g.k), Color::srgba(0.72, 0.80, 0.92, 0.32)),
            Ciel::Neige => (Vec2::new((temps.elapsed_secs() * 1.3 + g.k * 20.0).sin() * 28.0 - 18.0, -70.0 - 60.0 * g.k), Vec2::splat(3.0 + 3.0 * g.k), Color::srgba(1.0, 1.0, 1.0, 0.80)),
            _ => (Vec2::new(-620.0 - 260.0 * g.k, -260.0 - 120.0 * g.k), Vec2::new(4.0 + 9.0 * g.k, 3.0), Color::srgba(1.0, 1.0, 1.0, 0.75)),
        };
        g.ou = (g.ou + vitesse * dt).rem_euclid(PAN);
        (t.translation.x, t.translation.y) = ((g.ou.x - PAN.x / 2.0) * o.scale + cam.0.translation.x, (g.ou.y - PAN.y / 2.0) * o.scale + cam.0.translation.y);
        t.scale = Vec3::splat(o.scale);
        t.rotation = Quat::from_rotation_z(match ciel { Ciel::Pluie => -0.13, Ciel::Tempete => 0.4, _ => 0.0 });
        (s.custom_size, s.color) = (Some(taille), couleur);
    }
}

/// Le brouillard se referme à quelques pas de celui qu'on dirige.
pub fn voiler(p: Res<Partie>, temps: Res<Time>, gens: Query<&Silhouette>, mut brume: Single<(&mut Transform, &mut Sprite), (With<Brume>, Without<Silhouette>)>) {
    let voile = if !sous_un_toit(&p.b) { match p.b.ciel() { Ciel::Brouillard => 0.96, Ciel::Tempete => 0.88, Ciel::Neige => 0.25, _ => 0.0 } } else { 0.0 };
    let a = brume.1.color.alpha();
    // Il monte et se lève sans à-coup.
    let a = a + (voile - a) * (temps.delta_secs() * 1.5).min(1.0);
    brume.1.color = Color::srgba(0.80, 0.82, 0.84, a);
    if let Some(s) = gens.iter().find(|s| s.qui == p.b.au_centre()) { (brume.0.translation.x, brume.0.translation.y) = (s.apres.x, s.apres.y); }
}
