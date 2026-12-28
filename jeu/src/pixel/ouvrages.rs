//! Ce qu'on a bâti autour du village et par-dessus l'eau : les murs et leurs tours, les pieux, le pont.

use super::{batiments, decor::lieu, glaise::*, saison::Saison};
use bevy::prelude::*;
use chronique::bulle::plan::*;

const PIERRE: Teinte = rvb(0x938d8c);
const COTES: [Case; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
/// La demi-épaisseur d'un mur, et ce qu'il monte.
const DEMI: f32 = 0.44;
const MUR: f32 = 2.45;

/// Un pan de mur par case, du milieu d'un côté au milieu de l'autre : en biais, il coupe les coins au lieu de monter des marches.
struct Pan { bouts: [Vec2; 2], dehors: Vec2,
    /// Vers où l'on coupe chaque bout, pour que deux pans qui se suivent partagent leur arête.
    coupes: [Vec2; 2] }
fn mure(plan: &Plan, (x, y): Case, d: &Case) -> bool { plan.sol((x + d.0, y + d.1)) == Sol::Rempart }
/// Par où le mur continue depuis cette case. Il manque parfois une case dans un angle : les deux bouts se rejoignent alors en biais.
fn suite(plan: &Plan, c: Case) -> Vec<Case> {
    let droit = |c: Case| COTES.iter().filter(|d| mure(plan, c, d)).copied().collect::<Vec<_>>();
    let mut v = droit(c);
    if v.len() < 2 { v.extend([(1, 1), (1, -1), (-1, 1), (-1, -1)].iter().find(|d| mure(plan, c, d) && !mure(plan, c, &(d.0, 0)) && !mure(plan, c, &(0, d.1)) && droit((c.0 + d.0, c.1 + d.1)).len() < 2)); }
    v
}
/// Les deux joints d'une case, et la case qui vient après chacun.
fn joints(plan: &Plan, c: Case) -> Option<[(Vec2, Option<Case>); 2]> {
    let m = Vec2::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5);
    let vers = |d: Case, s: f32| m + Vec2::new(d.0 as f32, d.1 as f32) * s / 2.0;
    match suite(plan, c)[..] { [a, b] => Some([a, b].map(|d| (vers(d, 1.0), Some((c.0 + d.0, c.1 + d.1))))), [a] => Some([(vers(a, 1.0), Some((c.0 + a.0, c.1 + a.1))), (vers(a, -1.0), None)]), _ => None }
}
/// Chaque joint se rapproche de ses voisins : la suite des pans fait une ligne, et non une scie.
fn pan(plan: &Plan, c: Case) -> Option<Pan> {
    const LOIN: usize = 4;
    let ici = joints(plan, c)?;
    let suivre = |(mut p, mut v): (Vec2, Option<Case>)| { let mut f = vec![p]; while f.len() < LOIN && let Some(q) = v.and_then(|c| joints(plan, c)) { let k = (q[0].0.distance_squared(p) < 0.01) as usize; (p, v) = q[k]; f.push(p); } f };
    let mut fil: Vec<Vec2> = suivre(ici[0]).into_iter().rev().collect();
    let i = fil.len() as i32 - 1;
    fil.extend(suivre(ici[1]));
    let lisse = |k: i32| [1.0, 4.0, 6.0, 4.0, 1.0].iter().zip(-2..).map(|(p, d)| fil[(k + d).clamp(0, fil.len() as i32 - 1) as usize] * *p).sum::<Vec2>() / 16.0;
    let loin = Vec2::new((c.0 - CENTRE.0) as f32, (c.1 - CENTRE.1) as f32);
    let normale = |k: i32| { let n = (lisse(k + 1) - lisse(k)).normalize_or(Vec2::X).perp(); if n.dot(loin) < 0.0 { -n } else { n } };
    let dehors = normale(i);
    let coupes = [i - 1, i + 1].map(|k| if k < 0 || k + 1 >= fil.len() as i32 { dehors } else { let n = (dehors + normale(k)).normalize_or(dehors); n / n.dot(dehors).max(0.5) });
    Some(Pan { bouts: [lisse(i), lisse(i + 1)], dehors, coupes })
}
/// Le mur s'arrête là : c'est qu'un chemin passe, ou qu'on n'a pas fini de bâtir.
fn bout(plan: &Plan, c: Case) -> bool { suite(plan, c).len() < 2 }
fn passage(plan: &Plan, (x, y): Case) -> bool { COTES.iter().any(|d| (1..3).any(|k| matches!(plan.sol((x + d.0 * k, y + d.1 * k)), Sol::Chemin | Sol::Place))) }

/// Une face debout entre deux points du sol, tournée vers `vers`.
fn face(g: &mut Glaise, a: Vec2, b: Vec2, (bas, haut): (f32, f32), vers: Vec2, c: Teinte) {
    let (a, b) = if (b - a).perp().dot(vers) > 0.0 { (a, b) } else { (b, a) };
    let v = |p: Vec2, y: f32| lieu(p.x, p.y).with_y(y);
    g.quad(v(a, bas), v(b, bas), v(b, haut), v(a, haut), c);
}
/// Une bande de mur : ses deux faces et son dessus. Les coins viennent par paires, dehors puis dedans.
fn bande(g: &mut Glaise, [a, b]: [[Vec2; 2]; 2], y: (f32, f32), dehors: Vec2, c: Teinte, dessus: Teinte) {
    face(g, a[0], b[0], y, dehors, c);
    face(g, a[1], b[1], y, -dehors, c);
    let v = |p: Vec2| lieu(p.x, p.y).with_y(y.1);
    g.feuille(v(a[0]), v(b[0]), v(b[1]), Vec3::Y, [dessus; 3]);
    g.feuille(v(a[0]), v(b[1]), v(a[1]), Vec3::Y, [dessus; 3]);
}

pub fn rempart(g: &mut Glaise, plan: &Plan, c: Case, saison: Saison, maison: Teinte) {
    let (x, y) = c;
    let Some(p) = pan(plan, c) else { return g.en(Peau::Moellons).boite(lieu(x as f32 + 0.5, y as f32 + 0.5) + Vec3::Y * MUR / 2.0, Vec3::new(1.0, MUR, 1.0), PIERRE) };
    let bord = |large: f32| [0, 1].map(|k| [p.bouts[k] + p.coupes[k] * large, p.bouts[k] - p.coupes[k] * large]);
    let fini = !bout(plan, c) || passage(plan, c);
    // Là où l'on bâtit encore, il n'y a que les premières assises.
    let h = if fini { MUR } else { 1.15 };
    let (droit, m) = (p.dehors.abs().max_element() > 0.99, (p.bouts[0] + p.bouts[1]) / 2.0);
    g.en(Peau::Moellons);
    bande(g, bord(DEMI + 0.09), (0.0, 0.42), p.dehors, eclairer(PIERRE, 0.84), eclairer(PIERRE, 1.05));
    bande(g, bord(DEMI), (0.42, h), p.dehors, PIERRE, eclairer(PIERRE, 0.92));
    g.en(Peau::Taillee);
    if fini {
        bande(g, bord(DEMI + 0.07), (h - 0.14, h + 0.02), p.dehors, eclairer(PIERRE, 1.16), eclairer(PIERRE, 0.98));
        // Les créneaux, du côté du dehors ; de l'autre, une simple bordure.
        let long = p.bouts[0].distance(p.bouts[1]);
        let tour = Quat::from_rotation_y(p.dehors.x.atan2(p.dehors.y));
        let ou = |d: f32| { let q = m + p.dehors * d; lieu(q.x, q.y).with_y(h) };
        g.sous(ou(DEMI - 0.08), tour, |g| {
            g.boite(Vec3::Y * 0.10, Vec3::new(long + 0.04, 0.20, 0.30), eclairer(PIERRE, 1.02)); g.boite(Vec3::Y * 0.31, Vec3::new(0.54 * long, 0.34, 0.30), eclairer(PIERRE, 1.06)); g.boite(Vec3::Y * 0.51, Vec3::new(0.54 * long + 0.06, 0.09, 0.36), eclairer(PIERRE, 1.26));
        });
        g.sous(ou(-DEMI + 0.02), tour, |g| g.boite(Vec3::Y * 0.07, Vec3::new(long + 0.02, 0.14, 0.12), eclairer(PIERRE, 1.14)));
    }
    g.en(Peau::Unie);
    // Ce qu'on voit d'ici, c'est la face du sud : une archère, du lierre au pied.
    if droit && p.dehors.y.abs() > 0.9 && fini {
        let s = |n: i32| sort(x, y, n);
        let mur = lieu(m.x, m.y + DEMI + 0.01);
        if x.rem_euclid(5) == 2 { g.plaque(mur + Vec3::Y * 1.45, Vec3::new(4.0 * PX, 11.0 * PY, 0.02), eclairer(PIERRE, 1.12)); g.plaque(mur + Vec3::new(0.0, 1.45, 0.02), Vec3::new(2.0 * PX, 9.0 * PY, 0.02), rvb(0x18131d)); }
        else if s(130) < 0.22 { batiments::lierre(g, mur + Vec3::Z * 0.10, (16 + (s(131) * 10.0) as i32, 12 + (s(132) * 14.0) as i32), saison, x * 7 + y); }
    }
    if bout(plan, c) && fini { tour(g, m - (p.bouts[1] - p.bouts[0]).normalize() * 0.36, maison); }
}

/// Une tour ronde de chaque côté du passage, couronnée de créneaux, un fanion dessus.
fn tour(g: &mut Glaise, m: Vec2, maison: Teinte) {
    const H: f32 = 3.65;
    let pied = lieu(m.x, m.y);
    g.en(Peau::Moellons);
    g.pans(pied, 1.02, 0.95, 0.5, 12, eclairer(PIERRE, 0.84));
    g.pans(pied + Vec3::Y * 0.5, 0.88, 0.86, H - 0.5, 12, PIERRE);
    g.en(Peau::Taillee);
    // La couronne déborde sur des corbeaux.
    g.pans(pied + Vec3::Y * (H - 0.34), 0.86, 1.04, 0.34, 12, eclairer(PIERRE, 0.80));
    g.pans(pied + Vec3::Y * H, 1.04, 1.04, 0.20, 12, eclairer(PIERRE, 1.08));
    for k in 0..8 {
        g.sous(pied + Vec3::Y * (H + 0.20), Quat::from_rotation_y((k as f32 + 0.5) / 8.0 * std::f32::consts::TAU), |g| {
            g.boite(Vec3::new(0.0, 0.18, 0.90), Vec3::new(0.42, 0.36, 0.26), eclairer(PIERRE, 1.05)); g.boite(Vec3::new(0.0, 0.40, 0.90), Vec3::new(0.47, 0.09, 0.31), eclairer(PIERRE, 1.26));
        });
    }
    g.en(Peau::Unie);
    g.plaque(pied + Vec3::new(0.0, 2.25, 0.875), Vec3::new(4.0 * PX, 13.0 * PY, 0.03), eclairer(PIERRE, 1.14));
    g.plaque(pied + Vec3::new(0.0, 2.25, 0.90), Vec3::new(2.0 * PX, 11.0 * PY, 0.03), rvb(0x18131d));
    // La hampe, et ce qui claque au bout, aux couleurs de la maison.
    g.fut(pied + Vec3::Y * H, 0.05, 0.04, 1.75, 5, rvb(0x573826));
    g.boite(pied + Vec3::Y * (H + 1.78), Vec3::splat(0.12), rvb(0xd9a441));
    let vif = eclairer(maison, 1.05);
    for k in 0..4 {
        let (a, b) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
        let v = |t: f32, haut: bool| pied + Vec3::new(0.05 + 0.92 * t, H + 1.68 - if haut { 0.14 * t } else { 0.58 - 0.30 * t }, 0.05);
        let ton = |t: f32| avec(eclairer(vif, [1.0, 0.82, 1.06, 0.86][k]), 1.0 - 0.10 * t);
        g.feuille(v(a, false), v(b, false), v(b, true), Vec3::new(0.0, 0.5, 1.0).normalize(), [ton(a), ton(b), ton(b)]);
        g.feuille(v(a, false), v(b, true), v(a, true), Vec3::new(0.0, 0.5, 1.0).normalize(), [ton(a), ton(b), ton(a)]);
    }
}

/// Une case de pont. Le tablier est peint avec le sol ; ici, les parapets, et du côté qui nous fait face, les arches jusqu'à l'eau.
pub fn arche(g: &mut Glaise, plan: &Plan, (x, y): Case) {
    let m = lieu(x as f32 + 0.5, y as f32 + 0.5);
    let sol = |dx: i32, dy: i32| plan.sol((x + dx, y + dy));
    let claire = eclairer(PIERRE, 1.24);
    for (dx, dy) in COTES {
        if sol(dx, dy) != Sol::Eau { continue; }
        let vers = Vec3::new(dx as f32, 0.0, dy as f32);
        let (t, dessus) = if dx != 0 { (Vec3::new(0.24, 0.52, 1.0), Vec3::new(0.34, 0.10, 1.0)) } else { (Vec3::new(1.0, 0.52, 0.24), Vec3::new(1.0, 0.10, 0.34)) };
        g.en(Peau::Taillee);
        g.boite(m + vers * 0.38 + Vec3::Y * 0.26, t, eclairer(PIERRE, 0.94 + 0.12 * sort(x, y, 95)));
        g.boite(m + vers * 0.38 + Vec3::Y * 0.56, dessus, claire);
        g.en(Peau::Unie);
        // Un pilastre où le parapet commence, et un sur chaque pile.
        for s in [-1, 1] {
            let (lx, ly) = if dx != 0 { (0, s) } else { (s, 0) };
            if sol(lx, ly) == Sol::Pont { continue; }
            let ou = m + vers * 0.38 + Vec3::new(lx as f32, 0.0, ly as f32) * 0.40;
            g.boite(ou + Vec3::Y * 0.40, Vec3::new(0.40, 0.80, 0.40), eclairer(PIERRE, 1.04));
            g.boite(ou + Vec3::Y * 0.84, Vec3::new(0.50, 0.12, 0.50), claire);
            g.fut(ou + Vec3::Y * 0.90, 0.16, 0.02, 0.18, 6, PIERRE);
        }
        if dy != 1 { continue; }
        // La face du sud, pixel par pixel : la corniche, les claveaux, et le vide sous l'arche.
        let k = x.rem_euclid(3);
        g.dessin(m + Vec3::new(0.0, -0.75, 0.505), (16, 11), |i, j| {
            let d = (((k * 16 + i) - 24) as f32 + 0.5).abs();
            let voute = |r: f32, monte: f32| if d < r { (1.0 - (d / r).powi(2)).sqrt() * monte } else { -1.0 };
            let haut = 10.5 - j as f32;
            if haut < voute(19.0, 7.6) { return None; }
            if j == 0 { return Some(claire); }
            if j == 1 { return Some(rvb(0x4c474c)); }
            if haut < voute(21.5, 9.6) { return Some(if ((k * 16 + i) / 3) % 2 == 0 { eclairer(PIERRE, 1.14) } else { eclairer(PIERRE, 0.90) }); }
            let (rang, joint) = (j / 3, (k * 16 + i + if (j / 3) % 2 == 0 { 0 } else { 4 }) % 8 == 0 || j % 3 == 1);
            Some(eclairer(PIERRE, if joint { 0.58 } else { 0.76 + 0.20 * sort((x * 16 + i) / 8, rang, 96) }))
        });
        // L'avant-bec, qui fend le courant.
        if k == 0 { g.sous(m + Vec3::new(-0.5, 0.0, 0.50), Quat::IDENTITY, |g| { g.en(Peau::Taillee); g.pans(Vec3::Y * -1.3, 0.46, 0.44, 1.24, 6, eclairer(PIERRE, 0.88)); g.pans(Vec3::Y * -0.06, 0.48, 0.10, 0.24, 6, claire); g.en(Peau::Unie); }); }
    }
}

/// Deux pieux par case, l'un devant l'autre, taillés en pointe et liés d'une perche.
pub fn pieux(g: &mut Glaise, x: i32, y: i32) {
    g.en(Peau::BoisDebout);
    for (n, d) in [0.25, 0.75].into_iter().enumerate() {
        let h = 2.6 + 0.4 * sort(x, y, n as i32 * 2 + 1);
        let b = lieu(x as f32 + d, y as f32 + d);
        g.fut(b, 0.27, 0.25, h, 7, eclairer(rvb(0x8f6844), 0.80 + 0.3 * sort(x, y, 44 + n as i32 * 2)));
        g.fut(b + Vec3::Y * h, 0.25, 0.01, 0.55, 7, rvb(0xb8905e));
    }
    g.en(Peau::Unie);
}

/// De la planche en travers de l'eau, sur des pilots.
pub fn ponton(g: &mut Glaise, x: i32, y: i32) {
    let (fx, fy) = (x as f32, y as f32);
    g.en(Peau::BoisCouche);
    for k in 0..3 { let e = lieu(fx + 0.5, fy + k as f32 / 3.0 + 0.16); g.boite(e - Vec3::Y * 0.03, Vec3::new(1.04, 0.10, 0.28), eclairer(rvb(0x94704e), 0.80 + 0.35 * sort(x, y * 3 + k, 2))); }
    g.en(Peau::Unie);
    if (x + y) % 2 == 0 { g.fut(lieu(fx + 0.1, fy + 0.1) - Vec3::Y, 0.11, 0.11, 1.35, 6, rvb(0x4a3527)); }
}
