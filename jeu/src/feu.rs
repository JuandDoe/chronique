//! Les flammes sur les toits, la fumée au-dessus, et ce qui reste après.

use super::*;

const LANGUES: usize = 360;

/// Une flamme, puis sa fumée : trois nombres qui lui font un caractère.
#[derive(Component)]
pub struct Langue(f32, f32, f32);
/// La clarté d'un toit qui brûle, sur toute la place.
#[derive(Component)]
pub struct Clarte(usize);
/// La suie d'une maison brûlée.
#[derive(Component)]
pub struct Suie(usize);

pub fn preparer(mut c: Commands, mut images: ResMut<Assets<Image>>) {
    let (souffle, halo) = (images.add(peinture::souffle()), images.add(peinture::halo()));
    for n in 0..LANGUES {
        let h = |s: u32| { let mut x = (n as u32 + 1).wrapping_mul(0x9E37_79B9) ^ s.wrapping_mul(0x85EB_CA6B); for _ in 0..2 { x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D); } ((x ^ (x >> 16)) % 10_000) as f32 / 10_000.0 };
        c.spawn((Langue(h(1), h(2), h(3)), Sprite { image: souffle.clone(), custom_size: Some(Vec2::ONE), ..default() }, Transform::from_xyz(0.0, 0.0, 52.0), Visibility::Hidden));
    }
    for n in 0..6 { c.spawn((Clarte(n), Sprite { image: halo.clone(), custom_size: Some(Vec2::ONE), ..default() }, Transform::from_xyz(0.0, 0.0, 51.5), Visibility::Hidden)); }
}

/// Des murs noirs, et des poutres tombées en travers.
pub fn noircir(c: &mut Commands, n: usize, milieu: Vec2, taille: Vec2) {
    c.spawn((Decor, Suie(n), Sprite::from_color(Color::srgba(0.05, 0.04, 0.04, 0.80), taille), Transform::from_translation(milieu.extend(4.0)), Visibility::Hidden));
    for (x, y, tour, l) in [(-0.22, 0.10, 0.5, 0.75), (0.15, -0.18, -0.9, 0.60), (0.24, 0.20, 1.9, 0.55), (-0.10, -0.28, 0.1, 0.70)] {
        c.spawn((Decor, Suie(n), Sprite::from_color(Color::srgb(0.13, 0.10, 0.09), Vec2::new(taille.min_element() * l, 0.28 * METRE)), Transform::from_translation((milieu + taille * Vec2::new(x, y)).extend(4.1)).with_rotation(Quat::from_rotation_z(tour)), Visibility::Hidden));
    }
}

/// Le chaume brunit avant de tomber ; ensuite, on voit le ciel.
pub fn consumer(p: Res<Partie>, mut toits: Query<(&Toit, &mut Sprite)>, mut suies: Query<(&Suie, &mut Visibility)>) {
    for (t, mut s) in &mut toits {
        let f = p.b.brasiers.iter().find(|f| f.toit == t.0).map_or(0.0, |f| (f.force as f32 / 700.0).clamp(0.0, 1.0));
        let teinte = Color::srgb(1.0 - 0.72 * f, 1.0 - 0.80 * f, 1.0 - 0.84 * f);
        if s.color != teinte { s.color = teinte; }
    }
    for (s, mut v) in &mut suies { v.set_if_neq(if p.b.brule(s.0) { Visibility::Inherited } else { Visibility::Hidden }); }
}

pub fn flamber(
    p: Res<Partie>, temps: Res<Time>,
    mut langues: Query<(&Langue, &mut Transform, &mut Sprite, &mut Visibility), Without<Clarte>>,
    mut clartes: Query<(&Clarte, &mut Transform, &mut Sprite, &mut Visibility), Without<Langue>>,
) {
    let feux = &p.b.brasiers;
    let place = |toit: usize| p.b.plan.batiments.get(toit).map(|b| (ecran(b.zone.x * CASE + b.zone.l * CASE / 2, b.zone.y * CASE + b.zone.h * CASE / 2), Vec2::new(b.zone.l as f32, b.zone.h as f32) * METRE));
    let t = temps.elapsed_secs();
    let vent = if p.b.ciel() == Ciel::Tempete { Vec2::new(-5.0, 1.0) } else { Vec2::new(1.2, 2.6) } * METRE;
    for (n, (l, mut ou, mut s, mut v)) in langues.iter_mut().enumerate() {
        let feu = if feux.is_empty() { None } else { feux.get(n % feux.len()) };
        let Some((f, (milieu, taille))) = feu.filter(|f| l.2 * 850.0 < f.force as f32 + 60.0).and_then(|f| place(f.toit).map(|z| (f, z))) else { v.set_if_neq(Visibility::Hidden); continue };
        v.set_if_neq(Visibility::Inherited);
        let force = (f.force as f32 / 1000.0).clamp(0.12, 1.0);
        // Une vie d'une à deux secondes : elle naît sur le chaume, monte, et finit en fumée.
        let vie = (t * (0.55 + 0.5 * l.2) + l.0 * 7.0 + l.1 * 3.0).fract();
        let etendue = 0.35 + 0.60 * force;
        let naissance = milieu + Vec2::new(l.0 - 0.5, l.1 - 0.5) * taille * etendue;
        let fume = n % 4 == 0;
        let danse = Vec2::new((t * 7.0 + l.0 * 40.0).sin(), (t * 6.0 + l.1 * 40.0).cos()) * 1.6;
        ou.translation = (naissance + danse + vent * vie * if fume { 2.6 } else { 0.7 }).extend(if fume { 52.0 } else { 52.1 });
        // Dans la pièce, on y voit encore un peu.
        let voile = if p.b.pieces.contains(&f.toit) { 0.35 } else { 1.0 };
        let (cote, couleur) = if fume {
            (METRE * (1.6 + 4.0 * vie) * (0.6 + force), Color::srgba(0.16, 0.14, 0.14, 0.42 * (1.0 - vie) * vie.min(0.2) * 5.0 * voile))
        } else {
            (METRE * (2.3 - 1.7 * vie) * (0.5 + 0.8 * force), Color::srgba(1.0, 0.86 - 0.70 * vie, 0.40 * (1.0 - vie).powi(3), 0.85 * (1.0 - vie).sqrt() * voile))
        };
        (s.custom_size, s.color) = (Some(Vec2::splat(cote)), couleur);
    }
    for (c, mut ou, mut s, mut v) in &mut clartes {
        let Some((f, (milieu, _))) = feux.get(c.0).and_then(|f| place(f.toit).map(|z| (f, z))) else { v.set_if_neq(Visibility::Hidden); continue };
        v.set_if_neq(Visibility::Inherited);
        let force = (f.force as f32 / 1000.0).clamp(0.1, 1.0);
        ou.translation = milieu.extend(51.5);
        s.custom_size = Some(Vec2::splat(METRE * (16.0 + 34.0 * force) * (1.0 + 0.04 * (t * 11.0).sin() + 0.03 * (t * 17.0).cos())));
        s.color = Color::srgba(1.0, 0.80, 0.62, 0.55 + 0.35 * force);
    }
}
