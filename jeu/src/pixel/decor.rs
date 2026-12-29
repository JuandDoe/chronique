//! Un lieu en volume : la terre, l'eau, les maisons, les arbres. Tout vient du plan, rien n'y ajoute d'obstacle.

use super::{glaise::*, lueurs::Lampe, ouvrages, passages, terre::{toile, AILLEURS, Eaux, DEMI}};
use crate::mer;
use bevy::{asset::RenderAssetUsages, prelude::*};
use chronique::bulle::plan::*;
use std::f32::consts::TAU;

/// Le niveau de l'eau. `ecran.wesl` s'en sert aussi.
pub const EAU: f32 = -0.35;

const BOIS: Teinte = rvb(0x4d3122);
const BOIS_CLAIR: Teinte = rvb(0x8a6038);
const POUTRE: Teinte = rvb(0x3a251a);
const PIERRE: Teinte = rvb(0x837f85);
const FER: Teinte = rvb(0x474456);
pub const VITRE: Teinte = [0.98, 0.66, 0.26, 3.4];
pub const FLAMME: Teinte = [1.0, 0.62, 0.22, 3.9];

/// Du plan au monde : le milieu de la place est à l'origine, le sud vers nous.
pub fn lieu(x: f32, y: f32) -> Vec3 { Vec3::new(x - COTE as f32 / 2.0, 0.0, y - COTE as f32 / 2.0) }

/// Le relief : plat, sauf où l'eau a creusé. Et l'eau elle-même.
pub fn relief(plan: &Plan, eaux: &Eaux) -> (Mesh, Option<Mesh>) {
    let (mut p, mut n, mut uv, mut rangs) = (vec![], vec![], vec![], vec![]);
    let fond = |i: i32, j: i32| eaux.lit.a(i, j);
    // Le pays continue un peu au-delà du plan : arrivé au bord, on ne voit pas le vide.
    const LOIN: i32 = 2 * AILLEURS;
    const COTES: i32 = DEMI + 2 * LOIN;
    for j in -LOIN..=DEMI + LOIN { for i in -LOIN..=DEMI + LOIN {
        let v = lieu(i as f32 / 2.0, j as f32 / 2.0);
        p.push([v.x, fond(i, j), v.z]);
        n.push(Vec3::new(fond(i - 1, j) - fond(i + 1, j), 1.0, fond(i, j - 1) - fond(i, j + 1)).normalize().to_array());
        uv.push(toile(i as f32 / 2.0, j as f32 / 2.0));
    } }
    for j in 0..COTES as u32 { for i in 0..COTES as u32 { let l = COTES as u32 + 1; let k = j * l + i; rangs.extend([k, k + l, k + 1, k + 1, k + l, k + l + 1]); } }
    // Le tablier d'un pont est peint avec le reste, mais passe au-dessus de l'eau. Il mord sur la berge.
    for y in 1..COTE - 1 { for x in 1..COTE - 1 {
        if plan.sol((x, y)) != Sol::Pont && (matches!(plan.sol((x, y)), Sol::Eau | Sol::Ponton) || !(0..9).any(|k| plan.sol((x + k % 3 - 1, y + k / 3 - 1)) == Sol::Pont)) { continue; }
        let k = p.len() as u32;
        for (a, b) in [(0, 0), (0, 1), (1, 1), (1, 0)] { let v = lieu((x + a) as f32, (y + b) as f32); p.push([v.x, 0.02, v.z]); n.push([0.0, 1.0, 0.0]); uv.push(toile((x + a) as f32, (y + b) as f32)); }
        rangs.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
    } }
    let sol = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(bevy::mesh::Indices::U32(rangs));
    let mut g = Glaise::default();
    for j in -LOIN..DEMI + LOIN { for i in -LOIN..DEMI + LOIN {
        if fond(i, j).min(fond(i + 1, j + 1)).min(fond(i + 1, j)).min(fond(i, j + 1)) >= eaux.niveau { continue; }
        // Le rouge dit la rive, le vert ce que l'eau charrie. À gué, plus il y a d'eau, plus elle est sombre ; et rien n'y fait d'écume.
        let v = |a: i32, b: i32| {
            let creux = eaux.niveau - fond(i + a, j + b);
            let bord = if eaux.gue { 0.90 - 0.18 * (creux / 0.22).clamp(0.0, 1.0) - 0.70 * ((creux - 0.22) / 0.7).clamp(0.0, 1.0) } else { (1.0 - (eaux.fleuve.a(i + a, j + b) - 0.5) * 2.0).clamp(0.0, 1.0) };
            (lieu((i + a) as f32 / 2.0, (j + b) as f32 / 2.0).with_y(eaux.niveau), [bord, if !eaux.gue { 0.0 } else if plan.marais { 0.5 } else { 1.0 }, 0.0, 1.0])
        };
        let q = [v(0, 0), v(0, 1), v(1, 1), v(1, 0)];
        for t in [[0, 1, 2], [0, 2, 3]] { g.feuille(q[t[0]].0, q[t[1]].0, q[t[2]].0, Vec3::Y, t.map(|k| q[k].1)); }
    } }
    (sol, (!g.vide()).then(|| g.maille()))
}

/// Un bâtiment entier, puis ce qui en reste une fois le toit levé, et la lumière qui y tombe des vitraux.
#[derive(Default)]
pub struct Bati { pub haut: Glaise, pub bas: Glaise, pub rais: Glaise, pub cheminee: Option<Vec3>, pub lampes: Vec<Lampe>, pub croix: Option<Transform> }

/// En crue comme au marais, l'eau affleure.
const CRUE: f32 = -0.06;
pub fn a_gue(plan: &Plan) -> bool { (0..COTE * COTE).any(|k| plan.sol((k % COTE, k / COTE)) == Sol::Gue) }
pub fn niveau(plan: &Plan) -> f32 { if a_gue(plan) { CRUE } else { EAU } }

/// Un mât de la place : deux marches de pierre, un poteau à jambes de force, et la corbeille de fer où l'on brûle du bois le soir.
fn mat(g: &mut Glaise) {
    g.fut(Vec3::ZERO, 0.34, 0.31, 0.10, 8, eclairer(PIERRE, 0.82));
    g.fut(Vec3::Y * 0.10, 0.23, 0.20, 0.14, 8, eclairer(PIERRE, 1.06));
    g.fut(Vec3::Y * 0.24, 0.085, 0.075, 1.72, 6, BOIS);
    for s in [-1.0, 1.0] { g.sous(Vec3::new(s * 0.09, 0.24, 0.0), Quat::from_rotation_z(-s * 0.30), |g| g.boite(Vec3::Y * 0.26, Vec3::new(0.07, 0.56, 0.08), POUTRE)); }
    g.boite(Vec3::Y * 1.62, Vec3::new(0.22, 0.10, 0.22), FER);
    g.motif(Vec3::new(0.0, 1.93, 0.12), &["f.f.f.f", "fFFFFFf", ".fnfnf.", ".fFFFf.", "..fff.."], |c| match c { 'F' => rvb(0x6b6f82), 'n' => rvb(0x1b1824), _ => rvb(0x3a3b4c) });
    g.boite(Vec3::Y * 2.05, Vec3::new(0.34, 0.16, 0.20), rvb(0x2a2530));
    g.flamme(Vec3::new(0.0, 2.20, 0.10), (9, 14), true);
}

/// Une barque, la proue vers z : trois virures à clins, un plat-bord clair, des membrures au fond, deux bancs et ses avirons. Une amarre la tient au quai, du côté que dit `quai`.
fn barque(g: &mut Glaise, quai: f32) {
    const N: i32 = 12;
    let u = |k: i32| k as f32 / (N / 2) as f32 - 1.0;
    let large = |u: f32| 0.80 * (1.0 - u.abs().powf(2.5)).max(0.002).powf(0.62);
    let bord = |u: f32| 0.46 + 0.32 * u.abs().powi(3);
    let v = |s: f32, u: f32, t: f32, d: f32| Vec3::new(s * (large(u) * (0.56 + 0.44 * t) + d), bord(u) * t - 0.08, u * 2.35);
    for k in 0..N {
        let (a, b) = (u(k), u(k + 1));
        for s in [-1.0f32, 1.0] {
            for (n, c) in [0x432b24, 0x5b2c27, 0x7b5743].into_iter().enumerate() {
                let (t0, t1, d) = (n as f32 / 3.0, (n + 1) as f32 / 3.0, 0.03 * n as f32);
                g.quad(v(s, a, t0, d), v(s, b, t0, d), v(s, b, t1, d), v(s, a, t1, d), eclairer(rvb(c), 0.92 + 0.16 * sort(k / 3, n as i32, 180)));
            }
            g.quad(v(s, a, 0.1, -0.07), v(s, b, 0.1, -0.07), v(s, b, 1.0, -0.07), v(s, a, 1.0, -0.07), rvb(if k % 3 == 1 { 0x7b5743 } else { 0x54382d }));
            g.quad(v(s, a, 1.0, 0.10), v(s, b, 1.0, 0.10), v(s, b, 1.0, -0.09), v(s, a, 1.0, -0.09), rvb(0xa37d60));
        }
        g.quad(v(-1.0, a, 0.1, 0.0), v(-1.0, b, 0.1, 0.0), v(1.0, b, 0.1, 0.0), v(1.0, a, 0.1, 0.0), rvb(if k % 3 == 1 { 0x7b5743 } else { 0x432b24 }));
    }
    for z in [-0.95, 0.75] { g.boite(Vec3::new(0.0, 0.30, z), Vec3::new(1.42, 0.07, 0.34), rvb(0xb69472)); }
    for s in [-1.0f32, 1.0] { g.sous(Vec3::new(s * 0.30, 0.44, 0.0), Quat::from_rotation_y(s * 0.10), |g| { g.boite(Vec3::ZERO, Vec3::new(0.07, 0.06, 2.9), rvb(0xcbaf8c)); g.boite(Vec3::Z * 1.55, Vec3::new(0.20, 0.04, 0.55), rvb(0xa37d60)); }); }
    // Un filet en tas à la poupe, et l'anneau de proue.
    g.boule(Vec3::new(0.0, 0.26, -1.50), Vec3::new(0.34, 0.18, 0.30), rvb(0x758e77));
    g.boite(Vec3::new(0.0, 0.74, 2.26), Vec3::new(0.10, 0.22, 0.10), rvb(0x3b3941));
    let mou = Vec3::new(quai * 0.62, 0.46, 1.98);
    for (a, b) in [(Vec3::new(0.0, 0.80, 2.24), mou), (mou, Vec3::new(quai * 1.12, 0.70, 1.62))] { passages::corde(g, a, b, 0.06, rvb(0xcbaf8c)); }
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
        // Son petit toit de bardeaux, et la planche qui le borde.
        for s in [1.0f32, -1.0] {
            let v = |x: f32, t: f32| Vec3::new(x * s * 1.22, 2.15 + 0.72 * t, s * 0.92 * (1.0 - t));
            g.en(Peau::Bardeau).pente = (v(0.0, 0.0), (v(0.0, 1.0) - v(0.0, 0.0)).normalize());
            g.quad(v(-1.0, 0.0), v(1.0, 0.0), v(1.0, 1.0), v(-1.0, 1.0), rvb(0x7d5a44));
            g.en(Peau::Unie).quad(v(-1.0, 0.0) - Vec3::Y * 0.10, v(1.0, 0.0) - Vec3::Y * 0.10, v(1.0, 0.0), v(-1.0, 0.0), rvb(0x3a251a));
        }
        g.boite(Vec3::Y * 2.90, Vec3::new(2.5, 0.12, 0.18), rvb(0x946a4a));
    }
    if habite { for (x, y) in [(-6.5, -6.5), (6.5, -6.5), (-6.5, 6.5), (6.5, 6.5)] {
        let ou = (CENTRE.0 as f32 + 0.5 + x, CENTRE.1 as f32 + 0.5 + y);
        if !matches!(plan.sol((ou.0 as i32, ou.1 as i32)), Sol::Place) { continue; }
        g.aller(lieu(ou.0, ou.1), Quat::IDENTITY);
        mat(&mut g);
        torches.push(lieu(ou.0, ou.1) + Vec3::Y * 2.5);
    } }
    for (n, (_, z)) in plan.chantiers.iter().enumerate() { ouvrages::chantier(&mut g, *z, n as i32); }
    if let Some((ou, cap, cote)) = mer::amarre(plan) { g.aller(lieu(ou.x, ou.y).with_y(EAU + 0.06), Quat::from_rotation_y(cap.x.atan2(cap.y))); barque(&mut g, cote); }
    (g, torches)
}
