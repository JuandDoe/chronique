//! Le drap peint qui pend à la porte d'un manoir, quand une maison y siège : un champ, un meuble, un métal.

use super::*;
use chronique::modele::Blason;

/// Les meubles, dans l'ordre de `sim/maisons.rs`. Sept lignes de sept points : de loin, cela suffit.
#[rustfmt::skip]
const MEUBLES: [[&str; 7]; 12] = [
    ["#.#.#.#", "#######", ".#####.", ".##.##.", ".#####.", ".##.##.", "###.###"],
    ["#.....#", "##...##", "#######", "#.###.#", "#######", ".##.##.", "..###.."],
    ["...#...", "..###..", "...#...", ".#...#.", "###.###", ".#...#.", "......."],
    ["..##...", ".####..", "##.###.", "..#####", "..####.", "...##..", "..#.#.."],
    ["..###..", ".#####.", "#######", ".#####.", "...#...", "...#...", "..###.."],
    ["..###..", "..#.#..", "..###..", "...#...", "...##..", "...#...", "...##.."],
    ["#.#.#.#", "###.###", ".#...#.", "..###..", "..###..", "...#...", "...#..."],
    [".#.#.#.", ".#.#.#.", ".#.#.#.", ".#####.", "######.", ".#####.", "..###.."],
    ["#..#..#", ".#.#.#.", "..###..", "#######", "..###..", ".#.#.#.", "#..#..#"],
    ["...#...", "...#...", "...#...", "...#...", ".#####.", "...#...", "...#..."],
    [".......", "#######", "#######", "##...##", "#.....#", "#.....#", "#.....#"],
    ["##...##", "#######", "##.#.##", "#######", "##...##", ".##.##.", ".#####."],
];

/// Le champ et le meuble, un peu passés : ces draps restent dehors.
pub fn teintes(b: Blason) -> (Color, Color) {
    let (r, v, bl) = [(0.18, 0.30, 0.52), (0.60, 0.17, 0.14), (0.13, 0.12, 0.16), (0.20, 0.38, 0.22), (0.36, 0.18, 0.40)][b.champ as usize % 5];
    (Color::srgb(r, v, bl), if b.or { Color::srgb(0.90, 0.69, 0.29) } else { Color::srgb(0.84, 0.82, 0.76) })
}

/// Les points peints, du haut à gauche au bas à droite.
pub fn points(b: Blason) -> impl Iterator<Item = (usize, usize)> { MEUBLES[b.meuble as usize % 12].iter().enumerate().flat_map(|(y, l)| l.bytes().enumerate().filter(|x| x.1 == b'#').map(move |(x, _)| (x, y))) }

/// Où pend le drap : la porte, vers où elle donne, et ce qu'on y a peint.
pub fn drap(b: &Bulle) -> Option<((i32, i32), (i32, i32), Blason)> {
    if b.route.is_some() { return None; }
    let m = b.w.lieux[b.lieu].proprietaire;
    let t = b.plan.batiments.iter().find(|t| t.usage == Usage::Manoir && b.w.maisons[m].siege == b.lieu)?;
    let (z, p) = (t.zone, t.porte);
    let vers = if p.1 < z.y { (0, -1) } else if p.1 >= z.y + z.h { (0, 1) } else if p.0 < z.x { (-1, 0) } else { (1, 0) };
    Some((p, vers, b.w.maisons[m].blason))
}

pub fn pendre(c: &mut Commands, b: &Bulle) {
    let Some((p, vers, blason)) = drap(b) else { return };
    let porte = ecran(p.0 * CASE + CASE / 2, p.1 * CASE + CASE / 2);
    // De part et d'autre de la porte, contre le mur.
    let (devant, cote) = (Vec2::new(vers.0 as f32, -vers.1 as f32), Vec2::new(vers.1 as f32, vers.0 as f32).abs());
    let (champ, meuble) = teintes(blason);
    for s in [-1.0, 1.0] {
        let ou = porte + (cote * s * 2.2 - devant * 0.6) * METRE;
        let mut poser = |d: Vec2, z: f32, taille: Vec2, t: Color| { c.spawn((Decor, Sprite::from_color(t, taille * METRE), Transform::from_translation((ou + d * METRE).extend(z)))); };
        poser(Vec2::new(0.12, -0.14), 22.0, Vec2::new(1.70, 2.10), Color::srgba(0.0, 0.0, 0.0, 0.35));
        poser(Vec2::ZERO, 22.1, Vec2::new(1.70, 2.10), champ);
        poser(Vec2::new(0.0, 1.05), 22.2, Vec2::new(1.95, 0.14), Color::srgb(0.30, 0.20, 0.12));
        for (x, y) in points(blason) { poser(Vec2::new((x as f32 - 3.0) * 0.20, (3.0 - y as f32) * 0.20 + 0.05), 22.2, Vec2::splat(0.205), meuble); }
    }
}

/// Une maison est née depuis le lancement : il lui faut sa couleur.
pub fn teindre(p: Res<Partie>, mut f: ResMut<Formes>) { if f.maisons.len() != p.b.w.maisons.len() { f.maisons = nuancier(&p.b.w); } }
pub fn nuancier(w: &Monde) -> Vec<Color> { couleurs(w).iter().map(|h| Srgba::hex(h).map_or(Color::WHITE, Color::from)).collect() }
