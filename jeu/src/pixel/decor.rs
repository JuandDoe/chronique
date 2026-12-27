//! Un lieu en volume : la terre, l'eau, les maisons, les arbres. Tout vient du plan, rien n'y ajoute d'obstacle.

use super::{glaise::*, passages};
use bevy::{asset::RenderAssetUsages, image::{ImageSampler, TextureFormatPixelInfo}, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use chronique::{bulle::{pieces::Meuble, plan::*}, modele::Terrain};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Pixels par mètre au sol : à peu près ceux de l'écran.
const FIN: i32 = 10;
/// Le niveau de l'eau. `ecran.wesl` s'en sert aussi.
pub const EAU: f32 = -0.35;

const BOIS: Teinte = rvb(0x4d3122);
const BOIS_CLAIR: Teinte = rvb(0x8a6038);
const POUTRE: Teinte = rvb(0x3a251a);
const PIERRE: Teinte = rvb(0x837f85);
const FER: Teinte = rvb(0x474456);
const VITRE: Teinte = [0.98, 0.66, 0.26, 3.4];
const FLAMME: Teinte = [1.0, 0.62, 0.22, 3.9];

/// Du plan au monde : le milieu de la place est à l'origine, le sud vers nous.
pub fn lieu(x: f32, y: f32) -> Vec3 { Vec3::new(x - COTE as f32 / 2.0, 0.0, y - COTE as f32 / 2.0) }

fn bruit(x: f32, y: f32, pas: f32) -> f32 {
    let (x, y) = (x / pas, y / pas);
    let (i, j) = (x.floor(), y.floor());
    let doux = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (doux(x - i), doux(y - j));
    let h = |a, b| sort(i as i32 + a, j as i32 + b, 0);
    let (haut, bas) = (h(0, 0) + (h(1, 0) - h(0, 0)) * u, h(0, 1) + (h(1, 1) - h(0, 1)) * u);
    haut + (bas - haut) * v
}

/// Quatre verts, du creux à la pointe.
fn prairie(t: Terrain) -> [Teinte; 4] {
    match t {
        Terrain::Plaine => [rvb(0x3b4a26), rvb(0x4c5e2c), rvb(0x627433), rvb(0x8a9446)],
        Terrain::Vallee => [rvb(0x2f4527), rvb(0x3e5a2e), rvb(0x527036), rvb(0x7d9447)],
        Terrain::Cote => [rvb(0x46512f), rvb(0x5a6638), rvb(0x737c45), rvb(0x9a9a5a)],
        Terrain::Montagne => [rvb(0x36422f), rvb(0x46543a), rvb(0x5b6947), rvb(0x848c62)],
        Terrain::Foret => [rvb(0x263820), rvb(0x334a27), rvb(0x456030), rvb(0x6b8040)],
    }
}
fn herbe(v: &[Teinte; 4], x: f32, y: f32) -> Teinte {
    let k = bruit(x, y, 6.0) * 0.55 + bruit(x + 50.0, y, 1.5) * 0.30 + bruit(x, y + 9.0, 0.35) * 0.15;
    if k < 0.36 { v[0] } else if k < 0.58 { v[1] } else { v[2] }
}

/// Combien il y a d'eau autour de chaque demi-mètre : 0 à sec, 1 au large.
pub struct Rive(Vec<f32>);
const DEMI: i32 = COTE * 2;
impl Rive {
    pub fn new(p: &Plan) -> Rive {
        let mouille = |x: i32, y: i32| matches!(p.sol((x.clamp(0, COTE - 1), y.clamp(0, COTE - 1))), Sol::Eau | Sol::Ponton | Sol::Pont);
        Rive((0..(DEMI + 1) * (DEMI + 1)).map(|k| {
            let (x, y) = ((k % (DEMI + 1)) as f32 / 2.0, (k / (DEMI + 1)) as f32 / 2.0);
            let n = (0..25).filter(|i| mouille((x + (i % 5 - 2) as f32 * 0.6).floor() as i32, (y + (i / 5 - 2) as f32 * 0.6).floor() as i32)).count();
            n as f32 / 25.0
        }).collect())
    }
    fn a(&self, i: i32, j: i32) -> f32 { self.0[(j.clamp(0, DEMI) * (DEMI + 1) + i.clamp(0, DEMI)) as usize] }
    fn pres(&self, x: f32, y: f32) -> f32 {
        let (x, y) = (x * 2.0, y * 2.0);
        let (i, j, u, v) = (x as i32, y as i32, x.fract(), y.fract());
        (self.a(i, j) * (1.0 - u) + self.a(i + 1, j) * u) * (1.0 - v) + (self.a(i, j + 1) * (1.0 - u) + self.a(i + 1, j + 1) * u) * v
    }
}

/// La terre, peinte par taches franches : on ne mélange pas les tons, on les pose.
pub fn terre(plan: &Plan, terrain: Terrain, rive: &Rive, desert: bool) -> Image {
    const T: i32 = COTE * FIN;
    let v = prairie(terrain);
    let mut d = vec![0u8; (T * T * 4) as usize];
    let coeurs = std::thread::available_parallelism().map_or(4, |n| n.get()) as i32;
    let par = (T + coeurs - 1) / coeurs;
    std::thread::scope(|s| for (b, lignes) in d.chunks_mut((par * T * 4) as usize).enumerate() { let v = &v; s.spawn(move || for (k, p) in lignes.chunks_mut(4).enumerate() {
        let (i, j) = (k as i32 % T, b as i32 * par + k as i32 / T);
        let c = pixel(plan, v, rive, desert, i, j);
        for n in 0..3 { p[n] = (c[n].clamp(0.0, 1.0) * 255.0) as u8; }
        p[3] = if c[3] < 0.5 { 0 } else { 255 };
    }); });
    let mut image = Image::new(Extent3d { width: T as u32, height: T as u32, depth_or_array_layers: 1 }, TextureDimension::D2, d, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    debug_assert_eq!(image.texture_descriptor.format.pixel_size().unwrap_or(4), 4);
    image.sampler = ImageSampler::nearest();
    image
}

fn pixel(plan: &Plan, v: &[Teinte; 4], rive: &Rive, desert: bool, i: i32, j: i32) -> Teinte {
    let (x, y) = ((i as f32 + 0.5) / FIN as f32, (j as f32 + 0.5) / FIN as f32);
    let droit = plan.sol((x as i32, y as i32));
    let borne = |k: f32| k.clamp(0.0, COTE as f32 - 1.0) as i32;
    let (dx, dy) = (bruit(x, y, 0.8) - 0.5 + (bruit(x, y, 0.25) - 0.5) * 0.4, bruit(x + 77.0, y, 0.8) - 0.5 + (bruit(x + 33.0, y, 0.25) - 0.5) * 0.4);
    let flou = plan.sol((borne(x + dx * 1.3), borne(y + dy * 1.3)));
    // Au pied d'une aiguille, c'est encore du verre.
    let flou = if flou == Sol::Rocher && passages::au_verre(plan, borne(x + dx * 1.3), borne(y + dy * 1.3)) { Sol::Verre } else { flou };
    let sol = if matches!(droit, Sol::Mur | Sol::Plancher | Sol::Porte | Sol::Meuble | Sol::Grille) || matches!(flou, Sol::Mur | Sol::Plancher | Sol::Porte | Sol::Meuble | Sol::Grille) { droit } else { flou };
    let vert = herbe(v, x, y);
    let choix = |c: [Teinte; 3], k: f32| if k < 0.40 { c[0] } else if k < 0.68 { c[1] } else { c[2] };
    let mut c = match sol {
        Sol::Chemin => {
            let caillou = sort(i / 2, j / 2, 5);
            if caillou > 0.975 { rvb(0x9a8a70) } else if caillou > 0.955 { rvb(0x45331f) } else { choix([rvb(0x5c4530), rvb(0x6f553a), rvb(0x836747)], bruit(x, y, 1.1) * 0.6 + bruit(x, y, 0.3) * 0.4) }
        }
        Sol::Place | Sol::Puits => pave(x, y, vert),
        Sol::Champ => { let s = (y * TAU / 0.9).sin(); if s < -0.3 { rvb(0x3a281a) } else if s < 0.5 { rvb(0x4d3624) } else { rvb(0x614630) } }
        Sol::Ronces => if (y * TAU / 0.9).sin() > 0.55 && bruit(x, y, 2.0) > 0.45 { rvb(0x57452c) } else { vert },
        // Du verre noir, des veines claires, et par endroits un morceau de ciel. Opacité nulle : la neige n'y tient pas.
        Sol::Verre => {
            let veine = (bruit(x, y, 2.4) - 0.5).abs() + (bruit(x + 40.0, y + 9.0, 0.9) - 0.5).abs() * 0.35;
            avec(if veine < 0.020 { rvb(0x77a391) } else if veine < 0.045 { rvb(0x326460) } else { choix([rvb(0x0b1026), rvb(0x131c3b), rvb(0x15323a)], bruit(x * 0.6, y * 1.7, 3.0)) }, 0.0)
        }
        Sol::Gue => if bruit(x, y, 1.4) > 0.55 { rvb(0x3a4c48) } else { rvb(0x4a4130) },
        Sol::Chantier => if (x * 0.55).fract() < 0.16 && (y * 0.4).fract() < 0.6 { rvb(0x9a7748) } else { choix([rvb(0x4a3826), rvb(0x5b4630), rvb(0x6d553b)], bruit(x, y, 0.7)) },
        Sol::Mur | Sol::Plancher | Sol::Porte | Sol::Meuble | Sol::Grille => {
            let pierre = plan.dans((x as i32, y as i32)).is_none_or(|b| matches!(plan.batiments[b].usage, Usage::Manoir | Usage::Chapelle | Usage::Forge | Usage::Ruine | Usage::Mine));
            // Au fond de la mine, de la terre battue et des gravats, noirs hors des chandelles.
            let fond = plan.dans((x as i32, y as i32)).is_some_and(|b| plan.batiments[b].usage == Usage::Mine);
            let dalle = if fond { choix([rvb(0x1b1824), rvb(0x282433), rvb(0x33302a)], bruit(x, y, 0.5) * 0.6 + bruit(x, y, 2.1) * 0.4) } else if pierre {
                let (a, b) = ((x * 1.25).floor(), (y * 1.25).floor());
                if (x * 1.25).fract() < 0.10 || (y * 1.25).fract() < 0.10 { rvb(0x3b3840) } else { choix([rvb(0x55515a), rvb(0x625e66), rvb(0x6f6b72)], sort(a as i32, b as i32, 2)) }
            } else {
                let rang = (y * 3.0).floor() as i32;
                let u = x + sort(rang, 3, 1) * 3.0;
                if (y * 3.0).fract() < 0.26 { rvb(0x4a301e) } else { choix([rvb(0x6b482c), rvb(0x7a5434), rvb(0x89613d)], sort(rang, (u * 0.45) as i32, 4)) }
            };
            let nu = desert || plan.dans((x as i32, y as i32)).is_some_and(|b| plan.batiments[b].usage == Usage::Ruine);
            if nu && bruit(x, y, 1.7) < 0.52 { vert } else { dalle }
        }
        _ => {
            // Un peu de terre nue, des feuilles mortes, une fleur de loin en loin.
            if bruit(x + 13.0, y + 5.0, 3.0) > 0.80 { choix([rvb(0x4e4329), rvb(0x5b4c2f), vert], bruit(x, y, 0.5)) } else { vert }
        }
    };
    // La vase au bord de l'eau.
    let r = rive.pres(x, y);
    if r > 0.16 && !matches!(sol, Sol::Ponton | Sol::Pont) { let k = r + (bruit(x, y, 0.5) - 0.5) * 0.2; if k > 0.42 { c = rvb(0x33302a) } else if k > 0.24 { c = rvb(0x57492f) } }
    // L'ombre qui dort au pied des murs et des arbres.
    let mut creux = 0.0f32;
    if !matches!(droit, Sol::Mur) { for b in -1..=1 { for a in -1..=1 {
        let q = (x as i32 + a, y as i32 + b);
        let (cx, cy) = (q.0 as f32 + 0.5, q.1 as f32 + 0.5);
        match plan.sol(q) {
            Sol::Mur => { let e = ((x - cx).abs() - 0.5).max(0.0).hypot(((y - cy).abs() - 0.5).max(0.0)); creux = creux.max(1.0 - e / 0.55); }
            Sol::Arbre | Sol::Rocher | Sol::Pieux | Sol::Rempart => creux = creux.max(1.0 - (x - cx).hypot(y - cy) / 0.9),
            _ => {}
        }
    } } }
    if creux > 0.55 { eclairer(c, 0.62) } else if creux > 0.15 { eclairer(c, 0.80) } else { c }
}

/// Des pavés ronds, chacun à sa place et de son gris, de l'herbe entre eux par endroits.
fn pave(x: f32, y: f32, vert: Teinte) -> Teinte {
    let (gx, gy) = (x * 2.1, y * 2.5);
    let (i, j) = (gx.floor() as i32, gy.floor() as i32);
    let (mut d1, mut d2, mut qui) = (9.0f32, 9.0f32, (0, 0));
    for b in -1..=1 { for a in -1..=1 {
        let q = (i + a, j + b);
        let d = (gx - q.0 as f32 - 0.2 - 0.6 * sort(q.0, q.1, 1)).hypot(gy - q.1 as f32 - 0.2 - 0.6 * sort(q.0, q.1, 2));
        if d < d1 { (d2, d1, qui) = (d1, d, q); } else if d < d2 { d2 = d; }
    } }
    if d2 - d1 < 0.16 { return if bruit(x, y, 2.2) > 0.62 { vert } else { rvb(0x37302c) }; }
    let ton = [rvb(0x5f5852), rvb(0x6d655c), rvb(0x7b7267), rvb(0x8a8073)][(sort(qui.0, qui.1, 3) * 3.99) as usize];
    if d2 - d1 > 0.55 { eclairer(ton, 1.12) } else { ton }
}

/// Le relief : plat, sauf où l'eau a creusé. Et l'eau elle-même.
pub fn relief(rive: &Rive, eau: f32) -> (Mesh, Option<Mesh>) {
    let (mut p, mut n, mut uv, mut rangs) = (vec![], vec![], vec![], vec![]);
    let fond = |i: i32, j: i32| { let t = ((rive.a(i, j) - 0.30) / 0.45).clamp(0.0, 1.0); -1.1 * t * t * (3.0 - 2.0 * t) };
    for j in 0..=DEMI { for i in 0..=DEMI {
        let v = lieu(i as f32 / 2.0, j as f32 / 2.0);
        p.push([v.x, fond(i, j), v.z]);
        n.push(Vec3::new(fond(i - 1, j) - fond(i + 1, j), 1.0, fond(i, j - 1) - fond(i, j + 1)).normalize().to_array());
        uv.push([i as f32 / DEMI as f32, j as f32 / DEMI as f32]);
    } }
    for j in 0..DEMI as u32 { for i in 0..DEMI as u32 { let l = DEMI as u32 + 1; let k = j * l + i; rangs.extend([k, k + l, k + 1, k + 1, k + l, k + l + 1]); } }
    let sol = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(bevy::mesh::Indices::U32(rangs));
    let mut g = Glaise::default();
    for j in 0..DEMI { for i in 0..DEMI {
        if rive.a(i, j).max(rive.a(i + 1, j + 1)).max(rive.a(i + 1, j)).max(rive.a(i, j + 1)) < 0.2 { continue; }
        let v = |a: i32, b: i32| (lieu((i + a) as f32 / 2.0, (j + b) as f32 / 2.0).with_y(eau), { let k = if eau == CRUE { 0.35 } else { (1.0 - (rive.a(i + a, j + b) - 0.5) * 2.0).clamp(0.0, 1.0) }; [k, k, k, 1.0] });
        let q = [v(0, 0), v(0, 1), v(1, 1), v(1, 0)];
        for t in [[0, 1, 2], [0, 2, 3]] { g.feuille(q[t[0]].0, q[t[1]].0, q[t[2]].0, Vec3::Y, t.map(|k| q[k].1)); }
    } }
    (sol, (!g.vide()).then(|| g.maille()))
}

/// Une clarté : où, combien, et le bâtiment dont elle éclaire la pièce.
pub struct Lampe { pub ou: Vec3, pub force: f32, pub piece: Option<usize> }

/// Un bâtiment entier, puis ce qui en reste une fois le toit levé.
pub struct Bati { pub haut: Glaise, pub bas: Glaise, pub cheminee: Option<Vec3>, pub lampes: Vec<Lampe>, pub croix: Option<Transform> }

/// La hauteur des murs, et ce que le toit y ajoute.
pub fn dimensions(b: &Batiment) -> (f32, f32) {
    let mur = match b.usage { Usage::Manoir => 4.6, Usage::Chapelle => 4.2, Usage::Taverne => 3.7, Usage::Grenier => 3.0, Usage::Mine => 2.4, Usage::Foire => 2.5, Usage::Camp => 0.0, _ => 2.9 };
    let pente = match b.usage { Usage::Chapelle => 1.45, Usage::Manoir => 0.95, Usage::Logis | Usage::Grenier => 0.92, Usage::Mine => 0.45, _ => 0.82 };
    // Une toile monte à la même hauteur, quelle que soit son emprise.
    (mur, match b.usage { Usage::Camp => 2.0, Usage::Foire => 2.1, _ => b.zone.l.min(b.zone.h) as f32 / 2.0 * pente })
}

/// Ce qui est bâti sur cette case. Le plan ne compte pas les toiles, qu'on traverse : on les cherche à part.
pub fn bati(plan: &Plan, c: Case) -> Option<usize> { plan.dans(c).or_else(|| plan.batiments.iter().position(|b| b.piece.is_none() && b.zone.contient(c))) }

/// Le bâtiment qu'on voit sous le curseur, et un point de son sol. On descend le long du regard, du plus près de nous au plus loin.
pub fn viser(b: &chronique::bulle::Bulle, v: Vec2) -> Option<Vec2> {
    use crate::METRE;
    let biais = super::PENTE.cos() / super::PENTE.sin();
    let demi = COTE as f32 / 2.0;
    (0..=60).rev().find_map(|k| {
        let haut = k as f32 * 0.2;
        let ici = v - Vec2::Y * haut * biais * METRE;
        let (x, y) = (ici.x / METRE + demi, demi - ici.y / METRE);
        let n = bati(&b.plan, (x.floor() as i32, y.floor() as i32)).filter(|n| !b.pieces.contains(n) && !b.brule(*n) && !b.desert())?;
        let q = &b.plan.batiments[n];
        let (mur, monte) = dimensions(q);
        let z = q.zone;
        // Un toit a un faîte, la toile de la foire n'a qu'une pointe.
        let (ex, ey) = ((x - z.x as f32 - z.l as f32 / 2.0).abs() / (z.l as f32 / 2.0), (y - z.y as f32 - z.h as f32 / 2.0).abs() / (z.h as f32 / 2.0));
        let e = if q.usage == Usage::Foire { ex.max(ey) } else if z.l >= z.h { ey } else { ex };
        (q.usage != Usage::Ruine && haut <= mur + monte * (1.0 - e)).then_some(ici)
    })
}

/// Des poutres tombées en travers, dans une maison brûlée.
pub fn ecrouler(z: Zone) -> Glaise {
    let mut g = Glaise::default();
    let m = lieu(z.x as f32 + z.l as f32 / 2.0, z.y as f32 + z.h as f32 / 2.0);
    for (k, (x, y, tour, l)) in [(-0.22, 0.10, 0.5, 0.80), (0.15, -0.18, -0.9, 0.65), (0.24, 0.20, 1.9, 0.60), (-0.10, -0.28, 0.1, 0.75)].into_iter().enumerate() {
        g.aller(m + Vec3::new(x * z.l as f32, 0.65, y * z.h as f32), Quat::from_rotation_y(tour) * Quat::from_rotation_z(0.18 - 0.1 * k as f32));
        g.boite(Vec3::ZERO, Vec3::new(z.l.min(z.h) as f32 * l, 0.26, 0.26), rvb(0x8f643d));
    }
    g
}

/// En crue, le fleuve monte au ras des planches.
const CRUE: f32 = 0.0;
pub fn niveau(plan: &Plan) -> f32 { if (0..COTE * COTE).any(|k| plan.sol((k % COTE, k / COTE)) == Sol::Gue) { CRUE } else { EAU } }

/// L'eau de la crue, à ras du sol, dans l'herbe et dans les rues.
pub fn inonder(plan: &Plan) -> Option<Mesh> {
    let mut g = Glaise::default();
    for y in 0..COTE { for x in 0..COTE { if plan.sol((x, y)) == Sol::Gue {
        let v = |a: f32, b: f32| lieu(x as f32 + a, y as f32 + b).with_y(CRUE);
        let c = [0.35, 0.35, 0.35, 1.0];
        for t in [[v(0.0, 0.0), v(0.0, 1.0), v(1.0, 1.0)], [v(0.0, 0.0), v(1.0, 1.0), v(1.0, 0.0)]] { g.feuille(t[0], t[1], t[2], Vec3::Y, [c; 3]); }
    } } }
    (!g.vide()).then(|| g.maille())
}

pub fn batir(plan: &Plan, n: usize, maison: Teinte, desert: bool) -> Bati {
    let b = &plan.batiments[n];
    let z = b.zone;
    let (l, h) = (z.l as f32, z.h as f32);
    let o = lieu(z.x as f32, z.y as f32);
    let mut s = Bati { haut: Glaise::default(), bas: Glaise::default(), cheminee: None, lampes: vec![], croix: None };
    let nu = desert || b.usage == Usage::Ruine;
    foyer(&mut s, plan, n, nu);
    if nu { return s; }
    if b.usage == Usage::Camp { tente(&mut s.haut, o, l, h); s.lampes.push(Lampe { ou: o + Vec3::new(l / 2.0, 0.8, h + 1.2), force: 1.0, piece: None }); return s; }
    if b.usage == Usage::Foire { s.haut.aller(o, Quat::IDENTITY); passages::pavillon(&mut s.haut, l, h); s.lampes.push(Lampe { ou: o + Vec3::new(l / 2.0, 2.0, h / 2.0), force: 1.2, piece: None }); return s; }
    if b.usage == Usage::Mine { if let Some(ou) = passages::colline(&mut s.haut, b, dimensions(b)) { s.lampes.push(Lampe { ou, force: 1.0, piece: None }); } return s; }
    let alea = |k: i32| sort(z.x, z.y, k);
    let pierre = matches!(b.usage, Usage::Manoir | Usage::Chapelle);
    let (mur, monte) = dimensions(b);
    let crepi = match b.usage {
        Usage::Manoir => rvb(0x77727a), Usage::Chapelle => rvb(0x98928c), Usage::Grenier | Usage::Atelier => rvb(0x6b452c), Usage::Forge => rvb(0x6a6468), Usage::Port => rvb(0x6f7a72),
        _ => [rvb(0xb49a72), rvb(0xa98d68), rvb(0xbfa882), rvb(0x9c8466)][(alea(1) * 3.99) as usize],
    };
    let g = &mut s.haut;
    g.boite(o + Vec3::new(l / 2.0, mur / 2.0, h / 2.0), Vec3::new(l - 0.3, mur, h - 0.3), crepi);
    let seuil = (b.porte.0.clamp(z.x, z.x + z.l - 1), b.porte.1.clamp(z.y, z.y + z.h - 1));
    let sens = (b.porte.0 - seuil.0, b.porte.1 - seuil.1);
    // Une croix à la chaux doit se voir : sur la porte si elle est de notre côté, sinon au milieu du mur qui nous fait face.
    let face = if sens == (0, 1) { (seuil.0 - z.x) as f32 + 0.5 } else { l / 2.0 };
    s.croix = Some(Transform::from_translation(o + Vec3::new(face, 0.0, h)));
    let couche = z.l >= z.h;
    let toit = match b.usage {
        Usage::Logis => [rvb(0x9a7a45), rvb(0x876a3b), rvb(0xa88a55)][(alea(2) * 2.99) as usize], Usage::Taverne => rvb(0x8f3f2a), Usage::Forge => rvb(0x4b4a58), Usage::Atelier => rvb(0x74492f),
        Usage::Chapelle => rvb(0x46566c), Usage::Manoir => rvb(0x4a4c5e), Usage::Grenier => rvb(0x94742f), _ => rvb(0x566a62),
    };
    let chaume = matches!(b.usage, Usage::Logis | Usage::Grenier);
    let (long, large) = if couche { (l, h) } else { (h, l) };
    // Les quatre façades, chacune vue de face : x le long du mur, y vers le haut, z vers dehors.
    let faces = [((0, 1), o + Vec3::new(0.0, 0.0, h), 0.0, l), ((1, 0), o + Vec3::new(l, 0.0, h), FRAC_PI_2, h), ((0, -1), o + Vec3::new(l, 0.0, 0.0), PI, l), ((-1, 0), o, -FRAC_PI_2, h)];
    for (f, (dir, coin, tour, large_f)) in faces.into_iter().enumerate() {
        g.aller(coin, Quat::from_rotation_y(tour));
        let porte = (dir == sens).then(|| match f { 0 => seuil.0 - z.x, 1 => z.y + z.h - 1 - seuil.1, 2 => z.x + z.l - 1 - seuil.0, _ => seuil.1 - z.y } as f32 + 0.5);
        facade(g, b.usage, large_f, mur, porte, z.x * 7 + z.y * 13 + f as i32, pierre);
        // Le pignon, sous le bout du toit.
        if (dir.0 != 0) == couche {
            let m = large_f / 2.0;
            g.tri(Vec3::new(0.1, mur, -0.15), Vec3::new(large_f - 0.1, mur, -0.15), Vec3::new(m, mur + monte, -0.15), crepi);
            if !pierre {
                g.boite(Vec3::new(m, mur + monte / 2.0, -0.12), Vec3::new(0.18, monte, 0.12), POUTRE);
                g.boite(Vec3::new(m, mur + monte * 0.42, -0.12), Vec3::new(large_f * 0.56, 0.16, 0.12), POUTRE);
            } else { g.boite(Vec3::new(m, mur + monte * 0.4, -0.12), Vec3::new(0.6, 0.6, 0.1), avec(rvb(0xd0763a), 3.0)); }
        }
        if let Some(u) = porte {
            // La lanterne, à droite de la porte.
            g.boite(Vec3::new(u + 0.85, 2.05, 0.15), Vec3::new(0.08, 0.08, 0.5), FER);
            g.boite(Vec3::new(u + 0.85, 1.85, 0.34), Vec3::new(0.24, 0.30, 0.24), if matches!(b.usage, Usage::Atelier | Usage::Grenier) { FER } else { FLAMME });
            if !matches!(b.usage, Usage::Atelier | Usage::Grenier) { s.lampes.push(Lampe { ou: coin + Quat::from_rotation_y(tour) * Vec3::new(u + 0.6, 1.9, 0.9), force: 1.0, piece: None }); }
            if b.usage == Usage::Taverne {
                // L'enseigne, au bout de sa potence.
                g.boite(Vec3::new(u - 1.1, 2.75, 0.5), Vec3::new(0.09, 0.09, 1.0), POUTRE);
                g.boite(Vec3::new(u - 1.1, 2.35, 0.65), Vec3::new(0.10, 0.60, 0.62), BOIS_CLAIR);
                g.boite(Vec3::new(u - 1.1, 2.35, 0.65), Vec3::new(0.14, 0.30, 0.26), rvb(0xf9c25c));
            }
        }
    }
    let centre = o + Vec3::new(l / 2.0, mur, h / 2.0);
    let tour = Quat::from_rotation_y(if couche { 0.0 } else { FRAC_PI_2 });
    g.aller(centre, tour);
    couvrir(g, long, large, monte, toit, chaume, z.x * 31 + z.y);
    match b.usage {
        Usage::Manoir => for (x, y) in [(0.0, 0.0), (l, 0.0), (0.0, h), (l, h)] {
            g.aller(o + Vec3::new(x, 0.0, y), Quat::IDENTITY);
            tourelle(g, maison, z.x + x as i32, z.y + y as i32);
        },
        Usage::Chapelle => {
            // Le clocher, au bout de la nef opposé à la porte.
            let c = if couche { if sens.0 >= 0 { -1.0 } else { 1.0 } } else if sens.1 >= 0 { 1.0 } else { -1.0 };
            g.aller(centre, tour);
            let m = Vec3::new(c * (long / 2.0 - 1.5), -mur, 0.0);
            g.boite(m + Vec3::Y * 4.4, Vec3::new(2.7, 8.8, 2.7), crepi);
            for k in 0..2 { g.boite(m + Vec3::Y * (6.2 + 2.6 * k as f32), Vec3::new(3.0, 0.25, 3.0), eclairer(crepi, 0.8)); }
            for (dx, dz) in [(1.36, 0.0), (-1.36, 0.0), (0.0, 1.36), (0.0, -1.36)] { g.boite(m + Vec3::new(dx, 7.5, dz), if dx == 0.0 { Vec3::new(0.9, 1.5, 0.06) } else { Vec3::new(0.06, 1.5, 0.9) }, rvb(0x17141f)); }
            g.aller(centre + tour * m + Vec3::Y * 8.9, Quat::from_rotation_y(PI / 4.0));
            for k in 0..5 { let (a, b) = (1.0 - k as f32 / 5.0, 0.86 - k as f32 / 5.0); g.fut(Vec3::Y * k as f32 * 0.85, 2.15 * a + 0.05, 2.15 * b.max(0.02), 0.85, 4, eclairer(toit, 0.92 + 0.10 * (k % 2) as f32)); }
            g.aller(centre + tour * m + Vec3::Y * 13.1, Quat::IDENTITY);
            g.boite(Vec3::Y * 0.6, Vec3::new(0.12, 1.3, 0.12), rvb(0xe0c58a));
            g.boite(Vec3::Y * 0.8, Vec3::new(0.7, 0.12, 0.12), rvb(0xe0c58a));
        }
        Usage::Logis | Usage::Taverne | Usage::Forge | Usage::Port => {
            // La cheminée, sur le pan du fond : la fumée passe derrière le faîte.
            let c = Vec3::new(long * if alea(4) > 0.5 { 0.26 } else { -0.26 }, monte * 0.62, -large * 0.19);
            let grosse = if b.usage == Usage::Forge { 1.3 } else { 0.85 };
            g.boite(c + Vec3::Y * 0.4, Vec3::new(grosse, 2.2, grosse), rvb(0x625c60));
            g.boite(c + Vec3::Y * 1.5, Vec3::new(grosse + 0.2, 0.22, grosse + 0.2), rvb(0x474046));
            g.boite(c + Vec3::Y * 1.62, Vec3::new(grosse - 0.35, 0.05, grosse - 0.35), rvb(0x0d0b12));
            s.cheminee = Some(centre + tour * (c + Vec3::Y * 1.8));
        }
        _ => {}
    }
    s
}

fn facade(g: &mut Glaise, usage: Usage, l: f32, h: f32, porte: Option<f32>, graine: i32, pierre: bool) {
    let libre = |u: f32, d: f32| porte.is_none_or(|p| (p - u).abs() > d);
    // Le soubassement, pierre par pierre ; et tout le mur, au manoir et à la chapelle.
    let rangs = if pierre { (h / 0.42) as i32 } else { 1 };
    for r in 0..rangs {
        let mut u = 0.05 + 0.3 * sort(graine, r, 1);
        while u < l - 0.2 {
            let t = (0.45 + 0.45 * sort(graine, r * 50 + (u * 4.0) as i32, 2)).min(l - u);
            if (r == 0 || sort(graine, r * 9, (u * 10.0) as i32) > 0.55) && libre(u + t / 2.0, 0.8) {
                let c = eclairer(if usage == Usage::Chapelle { rvb(0x9b958c) } else { PIERRE }, 0.72 + 0.32 * sort(graine, (u * 10.0) as i32, r));
                g.boite(Vec3::new(u + t / 2.0, 0.22 + r as f32 * 0.42, -0.11), Vec3::new(t - 0.06, 0.38, 0.14), c);
            }
            u += t;
        }
    }
    let n = (l / 2.1).round().max(2.0) as i32;
    let pas = l / n as f32;
    if pierre {
        for k in [0.12, l - 0.12] { g.boite(Vec3::new(k, h / 2.0, -0.05), Vec3::new(0.5, h, 0.22), eclairer(PIERRE, 0.86)); }
        g.boite(Vec3::new(l / 2.0, h - 0.12, -0.02), Vec3::new(l, 0.24, 0.26), eclairer(PIERRE, 0.75));
    } else {
        // Les colombages.
        for k in 0..=n { let u = (k as f32 * pas).clamp(0.1, l - 0.1); if libre(u, 0.6) { g.boite(Vec3::new(u, h / 2.0 + 0.2, -0.10), Vec3::new(0.20, h - 0.4, 0.16), POUTRE); } }
        g.boite(Vec3::new(l / 2.0, h - 0.1, -0.09), Vec3::new(l, 0.20, 0.18), POUTRE);
        g.boite(Vec3::new(l / 2.0, 0.50, -0.08), Vec3::new(l, 0.14, 0.18), POUTRE);
        if matches!(usage, Usage::Grenier | Usage::Atelier) { let mut u = 0.3; while u < l { g.boite(Vec3::new(u, h / 2.0 + 0.2, -0.13), Vec3::new(0.05, h - 0.7, 0.10), eclairer(BOIS, 0.75)); u += 0.34; } }
    }
    for k in 0..n {
        let u = (k as f32 + 0.5) * pas;
        if !libre(u, 1.0) { continue; }
        let tirage = sort(graine, k, 9);
        match usage {
            Usage::Chapelle => { g.boite(Vec3::new(u, 2.1, -0.07), Vec3::new(0.80, 2.2, 0.14), eclairer(PIERRE, 0.6)); let c = [rvb(0xc4563a), rvb(0x4e78a6), rvb(0xd89a3e)];
                for j in 0..5 { g.boite(Vec3::new(u, 1.25 + 0.42 * j as f32, -0.02), Vec3::new(0.52, 0.36, 0.10), avec(c[(j + k as usize) % 3], 2.6)); } }
            Usage::Manoir => for y in [1.5, 3.4] { g.boite(Vec3::new(u, y, -0.07), Vec3::new(0.66, 1.15, 0.14), eclairer(PIERRE, 0.55)); g.boite(Vec3::new(u, y, -0.02), Vec3::new(0.40, 0.90, 0.10), if sort(graine, k, y as i32) > 0.35 { VITRE } else { rvb(0x232030) }); },
            Usage::Grenier | Usage::Atelier => {}
            _ if tirage > 0.30 => {
                let y = if usage == Usage::Taverne { 1.75 } else { 1.45 };
                g.boite(Vec3::new(u, y, -0.10), Vec3::new(0.98, 0.94, 0.16), POUTRE);
                g.boite(Vec3::new(u, y, -0.05), Vec3::new(0.76, 0.72, 0.12), if tirage > 0.45 { VITRE } else { rvb(0x232030) });
                g.boite(Vec3::new(u, y, 0.00), Vec3::new(0.09, 0.74, 0.08), POUTRE);
                g.boite(Vec3::new(u, y, 0.00), Vec3::new(0.78, 0.09, 0.08), POUTRE);
                // Les volets, ouverts contre le mur.
                let volet = [rvb(0x5e3a2a), rvb(0x3e5a52), rvb(0x6b452c), rvb(0x4a4f6b)][(sort(graine / 7, 1, 1) * 3.99) as usize];
                for c in [-1.0, 1.0] { g.boite(Vec3::new(u + c * 0.68, y, -0.03), Vec3::new(0.36, 0.86, 0.08), volet); }
                if tirage > 0.72 { g.boite(Vec3::new(u, y - 0.56, 0.10), Vec3::new(0.90, 0.18, 0.26), BOIS);
                    for j in 0..5 { g.boite(Vec3::new(u - 0.36 + 0.18 * j as f32, y - 0.40, 0.12), Vec3::splat(0.15), [rvb(0xb04a2d), rvb(0x566d31), rvb(0xe0c58a)][(sort(graine, j, k) * 2.99) as usize]); } }
            }
            // Une écharpe de bois en travers du panneau.
            _ => { let ou = g.ou; g.ou = ou * bevy::math::Affine3A::from_rotation_translation(Quat::from_rotation_z(if k % 2 == 0 { 0.8 } else { -0.8 }), Vec3::new(u, h / 2.0 + 0.2, -0.11)); g.boite(Vec3::ZERO, Vec3::new(2.0, 0.17, 0.12), POUTRE); g.ou = ou; }
        }
    }
    if let Some(u) = porte {
        let (lp, hp) = if pierre { (1.3, 2.4) } else { (0.98, 1.95) };
        g.boite(Vec3::new(u, hp / 2.0 + 0.05, -0.06), Vec3::new(lp + 0.34, hp + 0.25, 0.20), if pierre { eclairer(PIERRE, 0.6) } else { POUTRE });
        for k in 0..4 { g.boite(Vec3::new(u + (k as f32 - 1.5) * lp / 4.0, hp / 2.0, 0.02), Vec3::new(lp / 4.0 - 0.03, hp, 0.14), eclairer(BOIS_CLAIR, 0.78 + 0.10 * (k % 2) as f32)); }
        for y in [0.45, 1.5] { g.boite(Vec3::new(u, y, 0.08), Vec3::new(lp, 0.10, 0.08), FER); }
        g.boite(Vec3::new(u, 0.06, 0.38), Vec3::new(lp + 0.5, 0.14, 0.7), eclairer(PIERRE, 0.85));
    }
}

/// Deux pans, rang par rang, du bord au faîte. Le chaume s'effiloche, les tuiles s'alignent.
fn couvrir(g: &mut Glaise, long: f32, large: f32, monte: f32, c: Teinte, chaume: bool, graine: i32) {
    let (deb, bout) = (0.42, if chaume { 0.40 } else { 0.30 });
    let demi = large / 2.0 + deb;
    let bas = -deb * monte / (large / 2.0);
    let pas = if chaume { 0.52 } else { 0.36 };
    let rangs = (demi.hypot(monte - bas) / pas).round() as i32;
    let ep = if chaume { 0.17 } else { 0.07 };
    let lt = if chaume { 0.30 } else { 0.34 };
    let colonnes = ((long + 2.0 * bout) / lt).round() as i32;
    let lt = (long + 2.0 * bout) / colonnes as f32;
    for cote in [1.0f32, -1.0] {
        let normale = Vec3::new(0.0, demi, cote * (monte - bas)).normalize();
        let point = |t: f32, x: f32| Vec3::new(x, bas + (monte - bas) * t, cote * demi * (1.0 - t));
        for r in 0..rangs { for k in 0..colonnes {
            let (s, u) = (sort(graine + k, r, if cote > 0.0 { 1 } else { 2 }), sort(graine + k * 3, r, 5));
            let t0 = (r as f32 - if chaume { 0.35 * s } else { 0.12 }) / rangs as f32;
            let t1 = (r as f32 + 1.0) / rangs as f32;
            let decale = if chaume || r % 2 == 0 { 0.0 } else { lt / 2.0 };
            let x0 = -long / 2.0 - bout + k as f32 * lt + decale;
            let x1 = (x0 + lt).min(long / 2.0 + bout);
            let ton = eclairer(c, (0.80 + 0.30 * u) * if u > 0.93 && !chaume { 0.7 } else { 1.0 });
            let (a, b, d, e) = (point(t0, x0) + normale * ep, point(t0, x1) + normale * ep, point(t1, x1), point(t1, x0));
            if cote > 0.0 { g.quad(a, b, d, e, ton); } else { g.quad(b, a, e, d, ton); }
            // L'épaisseur du rang : c'est elle qui dessine les lignes du toit.
            let (f, h) = (point(t0, x0) - normale * 0.02, point(t0, x1) - normale * 0.02);
            if cote > 0.0 { g.quad(f, h, b, a, eclairer(c, 0.55)); } else { g.quad(h, f, a, b, eclairer(c, 0.55)); }
        } }
        // Le dessous, et la planche de rive.
        let q = [point(0.0, -long / 2.0 - bout), point(0.0, long / 2.0 + bout), point(1.0, long / 2.0 + bout), point(1.0, -long / 2.0 - bout)].map(|v| v - normale * 0.06);
        g.quad(q[1], q[0], q[3], q[2], eclairer(BOIS, 0.6));
    }
    // Le faîte.
    let n = ((long + 2.0 * bout) / 0.5) as i32;
    for k in 0..n { let x = -long / 2.0 - bout + (k as f32 + 0.5) * (long + 2.0 * bout) / n as f32; g.boite(Vec3::new(x, monte + 0.03, 0.0), Vec3::new(0.46, 0.20, 0.34), eclairer(c, 1.05 + 0.18 * sort(graine, k, 8))); }
}

fn tourelle(g: &mut Glaise, maison: Teinte, x: i32, y: i32) {
    g.fut(Vec3::ZERO, 1.95, 1.7, 7.2, 12, rvb(0x7d7880));
    for r in 0..16 { for k in 0..12 { let s = sort(x + k, y + r, 3); if s > 0.62 {
        let a = (k as f32 + 0.5 * (r % 2) as f32) / 12.0 * TAU;
        let ou = g.ou;
        g.ou = ou * bevy::math::Affine3A::from_rotation_y(a);
        g.boite(Vec3::new(0.0, 0.25 + r as f32 * 0.43, 1.86 - r as f32 * 0.0152), Vec3::new(0.7, 0.36, 0.10), eclairer(PIERRE, 0.70 + 0.4 * sort(k, r, x)));
        g.ou = ou;
    } } }
    g.fut(Vec3::Y * 7.0, 2.05, 2.05, 0.5, 12, rvb(0x625e66));
    for k in 0..3 { let a = [0.0f32, 1.6, -1.6][k]; g.boite(Vec3::new(a.sin() * 1.74, 5.2, a.cos() * 1.74), Vec3::new(0.42, 0.9, 0.42), VITRE); }
    for k in 0..6 { let t = 1.0 - k as f32 / 6.0; g.fut(Vec3::Y * (7.5 + 0.62 * k as f32), 2.35 * t + 0.06, (2.35 * (t - 0.20)).max(0.02), 0.62, 12, eclairer(maison, if k % 2 == 0 { 0.80 } else { 0.95 })); }
    g.boite(Vec3::Y * 11.7, Vec3::new(0.08, 1.3, 0.08), FER);
    for k in 0..4 { let a = 1.0 - 0.22 * k as f32 * 0.8; g.boite(Vec3::new(0.15 + 0.26 * k as f32, 12.05, 0.0), Vec3::new(0.27, 0.55 * a, 0.05), avec(maison, 0.95 - 0.05 * k as f32)); }
}

fn tente(g: &mut Glaise, o: Vec3, l: f32, h: f32) {
    // Des laizes cousues l'une à l'autre, qui creusent un peu entre le faîte et le sol.
    let n = (l * 1.6).round() as i32;
    let pan = |x: f32, t: f32, s: f32| { let bas = 0.12 + 0.05 * (x * 4.0).sin(); o + Vec3::new(x, 2.0 + (bas - 2.0) * t - 0.14 * (t * PI).sin(), h / 2.0 + s * (h / 2.0) * t) };
    for k in 0..n {
        let (a, b) = (l * k as f32 / n as f32, l * (k + 1) as f32 / n as f32);
        let c = eclairer(if k % 2 == 0 { rvb(0x978168) } else { rvb(0x7b6650) }, 0.90 + 0.18 * sort(k, 1, 85));
        for r in 0..3 {
            let (t0, t1, c) = (r as f32 / 3.0, (r + 1) as f32 / 3.0, eclairer(c, 1.06 - 0.09 * r as f32));
            g.quad(pan(a, t1, 1.0), pan(b, t1, 1.0), pan(b, t0, 1.0), pan(a, t0, 1.0), c);
            g.quad(pan(b, t1, -1.0), pan(a, t1, -1.0), pan(a, t0, -1.0), pan(b, t0, -1.0), eclairer(c, 0.9));
        }
        // Une corde par laize, et son piquet.
        if k % 2 == 1 { for s in [-1.0, 1.0] {
            let (haut, bas) = (pan(a, 0.80, s), pan(a, 1.0, s).with_y(0.05) + Vec3::Z * s * 0.55);
            for q in 0..5 { g.boite(haut.lerp(bas, q as f32 / 4.0), Vec3::new(0.05, 0.10, 0.16), rvb(0xc9a168)); }
            g.boite(bas + Vec3::Y * 0.08, Vec3::new(0.10, 0.30, 0.10), POUTRE);
        } }
    }
    // Les deux bouts : la toile, et l'entrée entrouverte.
    for (x, s) in [(0.0, -1.0f32), (l, 1.0)] {
        let (d, c, f) = (pan(x, 1.0, s), pan(x, 1.0, -s), pan(x, 0.0, 1.0));
        g.tri(d, c, f, eclairer(rvb(0x7b6650), 0.8));
        let e = Vec3::X * s * 0.04;
        g.tri(d.lerp(c, 0.32) + e, d.lerp(c, 0.68) + e, f - Vec3::Y * 0.35 + e, rvb(0x2b1b16));
        g.fut(o + Vec3::new(x, 0.0, h / 2.0), 0.07, 0.06, 2.35, 5, BOIS);
    }
    g.boite(o + Vec3::new(l / 2.0, 2.02, h / 2.0), Vec3::new(l + 0.3, 0.09, 0.09), BOIS);
    let feu = o + Vec3::new(l / 2.0, 0.1, h + 1.2);
    for k in 0..7 { let a = k as f32 / 7.0 * TAU; g.boite(feu + Vec3::new(a.sin(), 0.0, a.cos()) * 0.5, Vec3::splat(0.26), eclairer(PIERRE, 0.7)); }
    g.boite(feu, Vec3::new(0.7, 0.14, 0.14), POUTRE);
    g.boite(feu + Vec3::Y * 0.12, Vec3::splat(0.3), [1.0, 0.5, 0.15, 6.0]);
}

/// L'intérieur : des murs à mi-hauteur, et les meubles.
fn foyer(s: &mut Bati, plan: &Plan, n: usize, nu: bool) {
    let b = &plan.batiments[n];
    let g = &mut s.bas;
    let pierre = matches!(b.usage, Usage::Manoir | Usage::Chapelle | Usage::Forge | Usage::Ruine | Usage::Mine);
    for y in b.zone.y..b.zone.y + b.zone.h { for x in b.zone.x..b.zone.x + b.zone.l {
        let m = lieu(x as f32 + 0.5, y as f32 + 0.5);
        match plan.sol((x, y)) {
            Sol::Mur if b.piece.is_some() || nu => {
                let h = if nu { 0.5 + 2.0 * sort(x, y, 6).powi(2) } else { 1.05 };
                let c = eclairer(if b.usage == Usage::Mine { rvb(0x373344) } else if pierre { rvb(0x6f6b72) } else { rvb(0xa58a64) }, 0.85 + 0.2 * sort(x, y, 7));
                g.boite(m + Vec3::Y * h / 2.0, Vec3::new(1.0, h, 1.0), c);
                g.boite(m + Vec3::Y * (h + 0.04), Vec3::new(1.0, 0.10, 1.0), if b.usage == Usage::Mine { rvb(0x4a4657) } else if pierre { rvb(0x8f8a90) } else { POUTRE });
                if nu { for k in 0..2 { g.boite(m + Vec3::new(sort(x, y, k) - 0.5, 0.12, 0.7 * (sort(y, x, k) - 0.2)) * 1.6, Vec3::splat(0.32), eclairer(PIERRE, 0.7)); } }
            }
            Sol::Grille => for k in 0..4 { let e = k as f32 * 0.25 - 0.375; let couche = matches!(plan.sol((x - 1, y)), Sol::Grille | Sol::Mur) || matches!(plan.sol((x + 1, y)), Sol::Grille | Sol::Mur);
                g.boite(m + if couche { Vec3::new(e, 0.9, 0.0) } else { Vec3::new(0.0, 0.9, e) }, Vec3::new(0.09, 1.8, 0.09), rvb(0x625f6c)); },
            _ => {}
        }
    } }
    let Some(p) = &b.piece else { return };
    // De la paille dans la cage, poussée vers le fond.
    if let Some(c) = &p.cellule { for k in 0..46 {
        let (a, e) = (sort(k, c.fond.0, 81), sort(k, c.fond.1, 82));
        g.aller(lieu(c.fond.0 as f32 - 0.8 + a * 2.4, c.fond.1 as f32 - 0.6 + e * 2.0), Quat::from_rotation_y(TAU * sort(k, 3, 83)));
        g.boite(Vec3::Y * (0.05 + 0.10 * sort(k, 4, 84)), Vec3::new(0.50, 0.06, 0.09), [rvb(0xc9a168), rvb(0xad814e), rvb(0xe2c48c)][k as usize % 3]);
    } g.aller(Vec3::ZERO, Quat::IDENTITY); }
    for &((x, y), m) in &p.meubles {
        let o = lieu(x as f32 + 0.5, y as f32 + 0.5);
        g.aller(o, Quat::from_rotation_y((-p.vers.0 as f32).atan2(-p.vers.1 as f32)));
        let mut bt = |x: f32, y: f32, z: f32, l: f32, h: f32, p: f32, c: Teinte| g.boite(Vec3::new(x, y, z), Vec3::new(l, h, p), c);
        match m {
            Meuble::Table => { bt(0.0, 0.72, 0.0, 1.0, 0.10, 0.96, BOIS_CLAIR); for (a, b) in [(-0.4, -0.38), (0.4, -0.38), (-0.4, 0.38), (0.4, 0.38)] { bt(a, 0.35, b, 0.12, 0.7, 0.12, BOIS); } bt(0.2, 0.86, 0.1, 0.18, 0.2, 0.18, rvb(0xa8a29e));
                bt(-0.2, 0.80, -0.15, 0.34, 0.08, 0.28, rvb(0xc7a166)); }
            Meuble::Banc => { bt(0.0, 0.42, 0.0, 0.8, 0.09, 0.4, BOIS_CLAIR); for a in [-0.3, 0.3] { bt(a, 0.2, 0.0, 0.1, 0.4, 0.34, BOIS); } }
            Meuble::Lit => { bt(0.0, 0.28, 0.35, 0.95, 0.42, 1.9, BOIS); bt(0.0, 0.52, 0.35, 0.86, 0.14, 1.78, rvb(0xcbc4b4)); bt(0.0, 0.57, 0.65, 0.92, 0.16, 1.22, if sort(x, y, 1) > 0.5 { rvb(0x872f24) } else { rvb(0x365489) });
                bt(0.0, 0.66, -0.32, 0.6, 0.14, 0.34, rvb(0xebe3cc)); bt(0.0, 0.6, -0.62, 0.98, 0.9, 0.1, BOIS); }
            Meuble::Coffre => { bt(0.0, 0.28, 0.0, 0.86, 0.5, 0.6, BOIS); bt(0.0, 0.58, 0.0, 0.88, 0.14, 0.62, BOIS_CLAIR); for a in [-0.28, 0.28] { bt(a, 0.35, 0.0, 0.10, 0.64, 0.66, FER); } bt(0.0, 0.46, 0.31, 0.14, 0.16, 0.08, rvb(0xf9c25c)); }
            Meuble::Comptoir => { bt(0.0, 0.5, 0.0, 1.0, 1.0, 0.7, BOIS); bt(0.0, 1.03, 0.0, 1.02, 0.09, 0.86, BOIS_CLAIR); if sort(x, y, 2) > 0.5 { bt(0.1, 1.18, 0.0, 0.18, 0.22, 0.18, rvb(0xa8a29e)); } }
            Meuble::Tonneau => { g.fut(Vec3::ZERO, 0.36, 0.44, 0.45, 10, BOIS_CLAIR); g.fut(Vec3::Y * 0.45, 0.44, 0.36, 0.45, 10, BOIS_CLAIR); for y in [0.2, 0.66] { g.fut(Vec3::Y * y, 0.44, 0.44, 0.07, 10, FER); } }
            Meuble::Foyer => { bt(0.0, 0.2, 0.0, 0.98, 0.4, 0.98, eclairer(PIERRE, 0.7)); bt(0.0, 1.0, -0.4, 0.98, 1.4, 0.2, eclairer(PIERRE, 0.6)); bt(0.0, 0.46, 0.0, 0.62, 0.14, 0.2, POUTRE); bt(0.0, 0.62, 0.0, 0.36, 0.34, 0.3, [1.0, 0.45, 0.12, 6.0]);
                s.lampes.push(Lampe { ou: o + Vec3::Y * 1.4, force: 1.5, piece: Some(n) }); }
            Meuble::Enclume => { g.fut(Vec3::ZERO, 0.34, 0.32, 0.5, 8, BOIS); g.boite(Vec3::Y * 0.62, Vec3::new(0.34, 0.24, 0.26), FER); g.boite(Vec3::Y * 0.80, Vec3::new(0.86, 0.16, 0.32), rvb(0x837f85)); }
            Meuble::Etabli => { bt(0.0, 0.8, 0.0, 1.0, 0.12, 0.84, BOIS_CLAIR); for a in [-0.4, 0.4] { bt(a, 0.4, 0.0, 0.14, 0.8, 0.7, BOIS); } bt(-0.1, 0.9, 0.0, 0.5, 0.07, 0.1, rvb(0xa8a29e)); }
            Meuble::Autel => { bt(0.0, 0.5, 0.0, 1.6, 1.0, 0.8, rvb(0xa8a29e)); bt(0.0, 0.52, 0.02, 0.45, 1.02, 0.82, rvb(0x872f24)); for a in [-0.6, 0.6] { bt(a, 1.12, 0.0, 0.10, 0.24, 0.10, rvb(0xebe3cc)); bt(a, 1.3, 0.0, 0.09, 0.12, 0.09, [1.0, 0.7, 0.3, 8.0]);
                } s.lampes.push(Lampe { ou: o + Vec3::Y * 1.7, force: 1.2, piece: Some(n) }); }
            Meuble::Trone => { bt(0.0, 0.3, 0.0, 0.84, 0.6, 0.8, BOIS); bt(0.0, 0.66, 0.05, 0.62, 0.12, 0.6, rvb(0x872f24)); bt(0.0, 1.1, -0.36, 0.84, 1.7, 0.14, BOIS); bt(0.0, 1.1, -0.28, 0.6, 1.2, 0.06, rvb(0x872f24)); bt(0.0, 2.02, -0.36, 0.3, 0.2, 0.16, rvb(0xf9c25c)); }
            Meuble::Filon => { for k in 0..5 { let (a, b) = (sort(x * 7 + k, y, 3), sort(x, y * 5 + k, 3)); bt((a - 0.5) * 0.55, 0.45 + 0.12 * k as f32, (b - 0.5) * 0.55, 0.62, 0.55 + 0.4 * a, 0.62, eclairer(rvb(0x4a4657), 0.75 + 0.5 * b)); }
                for k in 0..3 { let (a, b) = (sort(x * 3 + k, y, 4), sort(x, y * 3 + k, 4)); bt((a - 0.5) * 0.8, 1.05 + 0.25 * b, (b - 0.5) * 0.8, 0.16, 0.14, 0.16, rvb(0xf7b14f)); } }
            // Le bois qui tient le plafond, et la chandelle qu'on y plante.
            Meuble::Etai => { bt(0.0, 1.0, 0.0, 0.34, 2.0, 0.34, BOIS_CLAIR); bt(0.0, 2.08, 0.0, 2.0, 0.24, 0.30, BOIS); bt(0.0, 1.35, 0.24, 0.14, 0.10, 0.14, FER); bt(0.0, 1.50, 0.24, 0.12, 0.20, 0.12, [1.0, 0.7, 0.3, 8.0]);
                s.lampes.push(Lampe { ou: o + Vec3::Y * 1.7, force: 0.55, piece: Some(n) }); }
            Meuble::Tombe => { bt(0.0, 0.14, 0.3, 1.5, 0.28, 2.0, eclairer(PIERRE, 0.75)); bt(0.0, 0.32, 0.3, 1.3, 0.12, 1.8, PIERRE); bt(0.0, 0.40, 0.3, 0.14, 0.06, 1.3, eclairer(PIERRE, 0.6)); bt(0.0, 0.40, -0.05, 0.7, 0.06, 0.14, eclairer(PIERRE, 0.6)); }
        }
    }
}

/// Le même arbre, avec quelques siècles de plus.
pub fn grand_chene() -> Mesh { let mut g = Glaise::default(); feuillu(&mut g, COTE / 2, COTE / 2, [rvb(0x223522), rvb(0x435d31), rvb(0x768c47)]); g.maille().scaled_by(Vec3::splat(2.3)) }

fn feuillu(g: &mut Glaise, x: i32, y: i32, v: [Teinte; 3]) {
    let s = |k: i32| sort(x, y, k);
    let base = lieu(x as f32 + 0.3 + 0.4 * s(1), y as f32 + 0.3 + 0.4 * s(2));
    let h = 2.0 + 1.2 * s(3);
    g.aller(base, Quat::from_rotation_y(s(4) * TAU));
    g.fut(Vec3::ZERO, 0.30, 0.17, h, 6, rvb(0x47301f));
    for k in 0..3 { let a = k as f32 * 2.1; g.boite(Vec3::new(a.sin() * 0.28, 0.08, a.cos() * 0.28), Vec3::new(0.24, 0.2, 0.24), rvb(0x3a271a)); }
    let boules = 3 + (s(5) * 3.0) as i32;
    for b in 0..boules {
        let a = b as f32 / boules as f32 * TAU + s(6);
        let (m, r) = if b == 0 { (Vec3::Y * (h + 1.15), 1.25 + 0.25 * s(7)) } else { (Vec3::new(a.sin() * 0.85, h + 0.35 + 0.5 * s(8 + b), a.cos() * 0.85), 0.85 + 0.35 * s(20 + b)) };
        g.boule(m, Vec3::splat(r * 0.80), avec(eclairer(v[0], 0.62), 0.95));
        let n = (120.0 * r * r) as i32;
        for k in 0..n {
            // Des feuilles semées en spirale sur la boule, chacune éclairée comme la boule elle-même.
            let (t, a) = (1.0 - (k as f32 + 0.5) / n as f32 * 1.75, k as f32 * 2.399_963 + sort(k, b, x + 900) * 1.6);
            let c = (1.0 - t * t).max(0.0).sqrt();
            let d = Vec3::new(a.sin() * c, t, a.cos() * c);
            let (e, f) = (sort(k, b, x), sort(k, b, y + 500));
            let p = m + d * r * (0.90 + 0.22 * e);
            let cote = d.cross(Vec3::Y).normalize_or(Vec3::X);
            let haut = cote.cross(d);
            let tour = Quat::from_axis_angle(d, f * TAU);
            let (u, w) = (tour * cote * (0.17 + 0.09 * e), tour * haut * (0.13 + 0.07 * f) + d * 0.06);
            let ton = v[if t + (e - 0.5) * 0.9 > 0.52 { 2 } else if t + (f - 0.5) * 0.7 > -0.10 { 1 } else { 0 }];
            let ton = avec(ton, 0.93);
            let normale = (d + Vec3::Y * 0.35).normalize();
            g.feuille(p - u, p - w, p + u, normale, [ton; 3]);
            g.feuille(p - u, p + u, p + w, normale, [ton; 3]);
        }
    }
}

fn sapin(g: &mut Glaise, x: i32, y: i32, v: [Teinte; 3]) {
    let s = |k: i32| sort(x, y, k);
    g.aller(lieu(x as f32 + 0.3 + 0.4 * s(1), y as f32 + 0.3 + 0.4 * s(2)), Quat::from_rotation_y(s(4) * TAU));
    let h = 5.0 + 2.4 * s(3);
    g.fut(Vec3::ZERO, 0.24, 0.12, h * 0.5, 6, rvb(0x3d2a1e));
    let etages = 6;
    for e in 0..etages {
        let t = e as f32 / etages as f32;
        let (r, bas, haut) = ((1.0 - t) * 1.55 + 0.18, 0.9 + (h - 0.9) * t, 0.9 + (h - 0.9) * (t + 1.35 / etages as f32));
        let n = 11 - e;
        for k in 0..n {
            // Chaque branche retombe en pointe.
            let a = (k as f32 + 0.5 * (e % 2) as f32 + 0.3 * sort(k, e, x)) / n as f32 * TAU;
            let l = r * (0.86 + 0.28 * sort(k, e, y));
            let (d, w) = (Vec3::new(a.sin(), 0.0, a.cos()), TAU / n as f32 * 0.62);
            let c = |b: f32, r: f32, y: f32| Vec3::new((a + b).sin() * r, y, (a + b).cos() * r);
            let n = (d + Vec3::Y * 0.7).normalize();
            let ton = avec(v[if sort(k, e, 77) > 0.66 { 2 } else { 1 }], 0.94);
            let (p, q, s1, s2) = (c(0.0, l, bas - 0.18), Vec3::Y * haut, c(-w, l * 0.70, bas + 0.10), c(w, l * 0.70, bas + 0.10));
            g.feuille(s1, p, q, n, [avec(v[0], 0.94), ton, eclairer(ton, 0.85)]);
            g.feuille(p, s2, q, n, [ton, avec(v[0], 0.94), eclairer(ton, 0.85)]);
        }
        g.fut(Vec3::Y * bas, r * 0.62, 0.05, haut - bas, 7, avec(eclairer(v[0], 0.6), 0.96));
    }
}

fn brin(g: &mut Glaise, p: Vec3, a: f32, l: f32, h: f32, pied: Teinte, bout: Teinte, souple: f32) {
    let (u, penche) = (Vec3::new(a.cos(), 0.0, a.sin() * 0.4) * l, Vec3::new((a * 3.0).sin() * 0.3, 1.0, 0.0) * h);
    g.feuille(p - u, p + u, p + penche, Vec3::Y, [pied, pied, avec(bout, 1.0 - souple)]);
}

/// Tout ce qui pousse, par carrés de vingt mètres : la caméra n'en dessine que quelques-uns.
pub fn pousser(plan: &Plan, terrain: Terrain, neige: bool, desert: bool) -> Vec<Glaise> {
    const CARRE: i32 = 20;
    let v = prairie(terrain);
    let feuilles = match terrain {
        Terrain::Montagne => [rvb(0x1d3328), rvb(0x2b4a36), rvb(0x426447)], Terrain::Foret => [rvb(0x22351d), rvb(0x345027), rvb(0x567234)],
        Terrain::Cote => [rvb(0x35462a), rvb(0x4e6236), rvb(0x788449)], _ => [rvb(0x2a4020), rvb(0x40592a), rvb(0x6a8038)],
    };
    let roux = [rvb(0x5a3a1c), rvb(0x8a5626), rvb(0xb98038)];
    let ble = [rvb(0x7a5c2a), rvb(0xd0a850), rvb(0xb58a3c)];
    let mut carres = vec![];
    for cy in 0..COTE / CARRE { for cx in 0..COTE / CARRE {
        let mut g = Glaise::default();
        for y in cy * CARRE..(cy + 1) * CARRE { for x in cx * CARRE..(cx + 1) * CARRE {
            let s = |k: i32| sort(x, y, k + 40);
            let (fx, fy) = (x as f32, y as f32);
            match plan.sol((x, y)) {
                Sol::Arbre => {
                    let sapins = match terrain { Terrain::Montagne => 0.85, Terrain::Foret => 0.40, _ => 0.08 };
                    if s(0) < sapins { sapin(&mut g, x, y, [rvb(0x16291f), rvb(0x24402f), rvb(0x3d5c3e)]); } else { feuillu(&mut g, x, y, if s(1) > 0.93 { roux } else { feuilles }); }
                    g.aller(Vec3::ZERO, Quat::IDENTITY);
                }
                Sol::Rocher if passages::au_verre(plan, x, y) => passages::aiguilles(&mut g, x, y),
                Sol::Rocher => { let r = 0.42 + 0.25 * s(1); g.aller(lieu(fx + 0.5, fy + 0.5), Quat::from_rotation_y(s(2) * TAU)); g.fut(Vec3::ZERO, r * 1.2, r * 0.7, r * 1.1, 6, rvb(0x6a666c)); g.fut(Vec3::new(r * 0.8, 0.0, 0.3), r * 0.6, r * 0.3, r * 0.6, 5, rvb(0x7d7980));
                    g.aller(Vec3::ZERO, Quat::IDENTITY); }
                Sol::Pieux => for d in [0.25, 0.75] { let h = 2.6 + 0.4 * sort(x, y, (d * 4.0) as i32); let b = lieu(fx + d, fy + d); g.fut(b, 0.27, 0.25, h, 6, eclairer(BOIS_CLAIR, 0.7 + 0.3 * s(3))); g.fut(b + Vec3::Y * h, 0.25, 0.01, 0.5, 6, rvb(0xa97f4b)); },
                Sol::Rempart => passages::rempart(&mut g, plan, x, y, neige),
                Sol::Pont => passages::arche(&mut g, plan, x, y),
                Sol::Ronces => passages::ronces(&mut g, x, y, neige),
                Sol::Herbe if plan.souches.contains(&(x, y)) => passages::souche(&mut g, x, y, neige),
                Sol::Gue if plan.marais && s(0) > 0.70 => for k in 0..7 {
                    let e = sort(x * 7 + k, y, 9);
                    let p = lieu(fx + sort(x, y, k * 3), fy + sort(x, y, k * 3 + 1));
                    brin(&mut g, p, e * TAU, 0.05, 0.95 + 0.7 * e, rvb(0x435d31), rvb(0x9aa75a), 0.35);
                    if k < 2 { g.fut(p + Vec3::Y * (0.85 + 0.3 * e), 0.06, 0.06, 0.26, 5, rvb(0x573826)); }
                },
                Sol::Ponton => {
                    for k in 0..3 { let e = lieu(fx + 0.5, fy + k as f32 / 3.0 + 0.16); g.boite(e - Vec3::Y * 0.03, Vec3::new(1.04, 0.10, 0.28), eclairer(BOIS_CLAIR, 0.75 + 0.35 * sort(x, y * 3 + k, 2))); }
                    if (x + y) % 2 == 0 { g.fut(lieu(fx + 0.1, fy + 0.1) - Vec3::Y * 1.0, 0.10, 0.10, 1.25, 5, POUTRE); }
                }
                Sol::Herbe => for k in 0..if neige { 1 } else { 5 } {
                    let (px, py) = (fx + sort(x, y, k * 3), fy + sort(x, y, k * 3 + 1));
                    let dru = bruit(px, py, 3.2);
                    if dru < 0.34 { continue; }
                    let pied = herbe(&v, px, py);
                    let haute = 0.14 + 0.30 * (dru - 0.34) + 0.12 * sort(x, y, k * 3 + 2);
                    for b in 0..3 { let e = sort(x * 3 + b, y, k); brin(&mut g, lieu(px + (e - 0.5) * 0.35, py + b as f32 * 0.06), e * TAU, 0.055, haute * (0.7 + 0.6 * e), pied, meler(pied, v[3], 0.35 + 0.65 * e), 0.10); }
                    if k == 0 && s(9) > 0.955 { let c = [rvb(0xebe3cc), rvb(0xb04a2d), rvb(0xf9c25c), rvb(0x9a5a92)][(s(10) * 3.99) as usize]; for b in 0..3 { g.boite(lieu(px + sort(b, x, 1) * 0.6, py + sort(b, y, 2) * 0.6).with_y(0.34), Vec3::splat(0.13), avec(c, 0.9)); } }
                },
                // Le blé, en rangs comme les sillons.
                Sol::Champ if !neige && !desert => for k in 0..14 {
                    let (px, rang) = (fx + (k as f32 + sort(x, y, k)) / 14.0, ((fy + k as f32 / 14.0) / 0.45).floor() * 0.45 + 0.2);
                    let e = sort(x * 5 + k, y, 8);
                    brin(&mut g, lieu(px, rang + 0.12 * e), e * TAU, 0.05, 0.50 + 0.28 * e, ble[0], ble[1 + (e > 0.7) as usize], 0.16);
                },
                _ => {}
            }
        } }
        if !g.vide() { carres.push(g); }
    } }
    carres
}

/// Le puits, la barque, et les torches de la place.
pub fn garnir(plan: &Plan, habite: bool) -> (Glaise, Vec<Vec3>) {
    let mut g = Glaise::default();
    let mut torches = vec![];
    if plan.sol(CENTRE) == Sol::Puits {
        g.aller(lieu(CENTRE.0 as f32 + 0.5, CENTRE.1 as f32 + 0.5), Quat::IDENTITY);
        for r in 0..2 { for k in 0..10 { let a = (k as f32 + 0.5 * r as f32) / 10.0 * TAU; let ou = g.ou; g.ou = ou * bevy::math::Affine3A::from_rotation_y(a);
            g.boite(Vec3::new(0.0, 0.2 + 0.36 * r as f32, 0.84), Vec3::new(0.52, 0.34, 0.26), eclairer(PIERRE, 0.75 + 0.35 * sort(k, r, 3))); g.ou = ou; } }
        g.fut(Vec3::Y * 0.1, 0.74, 0.74, 0.25, 10, rvb(0x102428));
        for c in [-1.0, 1.0] { g.boite(Vec3::new(c * 0.92, 1.15, 0.0), Vec3::new(0.16, 2.3, 0.16), BOIS); }
        g.boite(Vec3::Y * 1.75, Vec3::new(1.8, 0.16, 0.16), BOIS_CLAIR);
        g.boite(Vec3::Y * 1.35, Vec3::new(0.05, 0.75, 0.05), rvb(0xc7a166));
        g.fut(Vec3::Y * 0.85, 0.15, 0.20, 0.28, 8, BOIS_CLAIR);
        let base = g.ou;
        g.ou = base * bevy::math::Affine3A::from_translation(Vec3::Y * 2.2);
        couvrir(&mut g, 1.9, 1.3, 0.65, rvb(0x74492f), false, 5);
    }
    if habite { for (x, y) in [(-6.5, -6.5), (6.5, -6.5), (-6.5, 6.5), (6.5, 6.5)] {
        let ou = (CENTRE.0 as f32 + 0.5 + x, CENTRE.1 as f32 + 0.5 + y);
        if !matches!(plan.sol((ou.0 as i32, ou.1 as i32)), Sol::Place) { continue; }
        g.aller(lieu(ou.0, ou.1), Quat::IDENTITY);
        g.fut(Vec3::ZERO, 0.10, 0.08, 2.1, 5, POUTRE);
        g.fut(Vec3::Y * 2.05, 0.10, 0.24, 0.28, 6, FER);
        torches.push(lieu(ou.0, ou.1) + Vec3::Y * 2.4);
    } }
    // Un chantier : les poteaux d'angle, deux sablières déjà posées, et le bois qui attend.
    for (n, (_, z)) in plan.chantiers.iter().enumerate() {
        let (l, h) = (z.l as f32, z.h as f32);
        g.aller(lieu(z.x as f32, z.y as f32), Quat::IDENTITY);
        for (k, (x, y)) in [(0.2, 0.2), (l / 2.0, 0.2), (l - 0.2, 0.2), (0.2, h - 0.2), (l - 0.2, h - 0.2)].into_iter().enumerate() { let e = if k < 3 { 2.6 } else { 1.3 + sort(n as i32, k as i32, 7) }; g.boite(Vec3::new(x, e / 2.0, y), Vec3::new(0.20, e, 0.20), BOIS_CLAIR); }
        g.boite(Vec3::new(l / 2.0, 2.6, 0.2), Vec3::new(l, 0.18, 0.22), BOIS_CLAIR);
        for k in 0..5 { g.boite(Vec3::new(l * 0.62, 0.12 + 0.17 * (k / 3) as f32, h * 0.45 + 0.34 * (k % 3) as f32), Vec3::new(l * 0.42, 0.15, 0.28), eclairer(BOIS_CLAIR, 0.8 + 0.3 * sort(k, n as i32, 4))); }
        g.fut(Vec3::new(l * 0.22, 0.0, h * 0.6), 0.55, 0.12, 0.45, 8, rvb(0x7d7980));
    }
    if let Some((c, d)) = plan.quai {
        let n = (d.0 as f32).hypot(d.1 as f32);
        let m = lieu(c.0 as f32 + 0.5 + d.0 as f32 / n * 1.8, c.1 as f32 + 0.5 + d.1 as f32 / n * 1.8).with_y(EAU - 0.08);
        g.aller(m, Quat::from_rotation_y((d.0 as f32).atan2(d.1 as f32) + FRAC_PI_2));
        // La coque : des planches cintrées, plus fines aux deux bouts.
        for k in 0..14 {
            let (u, w) = ((k as f32 - 6.5) / 6.5, 0.36);
            let l = 0.82 * (1.0 - u * u * 0.80);
            let leve = 0.22 * u * u;
            g.boite(Vec3::new(0.0, leve, u * 2.3), Vec3::new(l * 1.7, 0.10, w), rvb(0x6b452c));
            for c in [-1.0, 1.0] { g.boite(Vec3::new(c * l * 0.92, 0.24 + leve, u * 2.3), Vec3::new(0.10, 0.50, w), if k % 2 == 0 { rvb(0x5a3a26) } else { rvb(0x63412a) }); }
        }
        for z in [-0.9, 0.7] { g.boite(Vec3::new(0.0, 0.34, z), Vec3::new(1.4, 0.08, 0.30), rvb(0xa97f4b)); }
        g.boite(Vec3::new(0.2, 0.46, 0.0), Vec3::new(0.08, 0.06, 2.6), rvb(0xa97f4b));
    }
    (g, torches)
}
