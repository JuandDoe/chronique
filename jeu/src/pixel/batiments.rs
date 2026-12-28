//! Les bâtiments vus du dehors : les murs, les toits, et ce qui s'entasse contre les façades.
//!
//! On n'en voit jamais que le côté du sud et ce qui regarde le ciel : c'est là que va le détail, dessiné pixel par pixel. Les autres murs ne servent qu'aux ombres.

use super::{decor::{lieu, Bati, FLAMME, VITRE}, flore, glaise::*, lueurs::{Lampe, Sorte}, passages, saison::Saison};
use bevy::prelude::*;
use chronique::{bulle::plan::*, modele::Terrain};
use std::f32::consts::{FRAC_PI_2, PI};

const FER: Teinte = rvb(0x3f4456);
const PIERRE: Teinte = rvb(0x8d8781);
/// Ce dont le mur est en retrait de l'emprise : la place des toits qui débordent, et de ce qu'on pose contre.
pub const RETRAIT: f32 = 0.25;
/// L'opacité d'un vitrail vu de dehors : `matiere.wesl` y reconnaît du verre de couleur.
const VITRAIL: f32 = 2.6;

/// Comment un toit finit : un mur qui monte au faîte, un petit pan rabattu en haut du pignon, ou un pan de chaque côté.
#[derive(Clone, Copy, PartialEq)]
enum Bout { Pignon, Rabattu, Croupe }

/// Un toit vu du milieu du bâtiment, en haut des murs : x suit le faîte, z va vers l'égout. Une hauteur `t` va de 0, au mur, à 1, au faîte.
struct Toit { long: f32, demi: f32, monte: f32, deb: f32, rive: f32, bout: Bout, peau: Peau, teinte: Teinte, ep: f32, graine: i32 }

/// La hauteur des murs, et le toit qu'ils portent.
fn forme(b: &Batiment) -> (f32, Toit) {
    let z = b.zone;
    let graine = z.x * 31 + z.y;
    let (long, large) = if couche(z) { (z.l as f32, z.h as f32) } else { (z.h as f32, z.l as f32) };
    let (long, large) = (long - 2.0 * RETRAIT, large - 2.0 * RETRAIT);
    let (mur, pente, bout, peau) = match b.usage {
        Usage::Manoir => (5.2, 0.86, Bout::Croupe, Peau::Ardoise), Usage::Chapelle => (4.6, 1.22, Bout::Pignon, Peau::Ardoise), Usage::Taverne => (4.4, 0.84, Bout::Rabattu, Peau::Tuile), Usage::Grenier => (3.5, 0.86, Bout::Rabattu, Peau::Chaume),
        Usage::Forge => (3.1, 0.72, Bout::Pignon, Peau::Ardoise), Usage::Atelier => (3.2, 0.76, Bout::Pignon, Peau::Bardeau), Usage::Port => (3.1, 0.76, Bout::Rabattu, Peau::Bardeau),
        Usage::Mine => (2.4, 0.45, Bout::Pignon, Peau::Unie), Usage::Foire => (2.5, 0.0, Bout::Pignon, Peau::Unie), Usage::Camp => (0.0, 0.0, Bout::Pignon, Peau::Unie),
        _ => (3.2, 0.82, [Bout::Rabattu, Bout::Pignon, Bout::Croupe][(sort(z.x, z.y, 12) * 2.7) as usize], Peau::Chaume),
    };
    // Une toile monte à la même hauteur, quelle que soit son emprise.
    let monte = match b.usage { Usage::Camp => 2.0, Usage::Foire => 2.1, _ => large / 2.0 * pente };
    let (deb, rive, ep) = if peau == Peau::Chaume { (0.44, 0.34, 0.32) } else { (0.40, 0.30, 0.10) };
    (mur, Toit { long, demi: large / 2.0, monte, deb, rive, bout, peau, teinte: rvb(0x808080), ep, graine })
}
fn couche(z: Zone) -> bool { z.l >= z.h }
/// Le bâtiment dont le mur entoure ce point du sol : au ras de l'emprise, on est encore dehors, sous l'égout.
pub fn sous_toit(plan: &Plan, x: f32, y: f32) -> Option<usize> {
    let n = plan.dans((x.floor() as i32, y.floor() as i32))?;
    let (z, r) = (plan.batiments[n].zone, if plan.batiments[n].usage == Usage::Ruine { 0.0 } else { RETRAIT });
    (x >= z.x as f32 + r && x < (z.x + z.l) as f32 - r && y >= z.y as f32 + r && y < (z.y + z.h) as f32 - r).then_some(n)
}
/// La hauteur des murs, et ce que le toit y ajoute.
pub fn dimensions(b: &Batiment) -> (f32, f32) { let (mur, t) = forme(b); (mur, t.monte) }
/// Le milieu du faîte, et vers où il court.
pub fn faite(b: &Batiment) -> (Vec3, Vec3) {
    let ((mur, t), z) = (forme(b), b.zone);
    (lieu(z.x as f32 + z.l as f32 / 2.0, z.y as f32 + z.h as f32 / 2.0) + Vec3::Y * (mur + t.monte + t.ep), if couche(z) { Vec3::X } else { Vec3::Z })
}

/// Ce qui est bâti sur cette case. Le plan ne compte pas les toiles, qu'on traverse : on les cherche à part.
pub fn bati(plan: &Plan, c: Case) -> Option<usize> { plan.dans(c).or_else(|| plan.batiments.iter().position(|b| b.piece.is_none() && b.zone.contient(c))) }

/// Le bâtiment qu'on voit sous le curseur, et un point de son sol. On descend le long du regard, du plus près de nous au plus loin.
pub fn viser(b: &chronique::bulle::Bulle, v: Vec2) -> Option<Vec2> {
    use crate::METRE;
    let biais = super::HAUT / super::SOL;
    let demi = COTE as f32 / 2.0;
    (0..=60).rev().find_map(|k| {
        let haut = k as f32 * 0.2;
        let ici = v - Vec2::Y * haut * biais * METRE;
        let (x, y) = (ici.x / METRE + demi, demi - ici.y / METRE);
        let n = bati(&b.plan, (x.floor() as i32, y.floor() as i32)).filter(|n| !b.pieces.contains(n) && !b.brule(*n) && !b.desert())?;
        let q = &b.plan.batiments[n];
        let (mur, t) = forme(q);
        let z = q.zone;
        let (dx, dy) = ((x - z.x as f32 - z.l as f32 / 2.0).abs(), (y - z.y as f32 - z.h as f32 / 2.0).abs());
        // Un toit a un faîte et des bouts, la toile de la foire n'a qu'une pointe.
        let monte = if q.usage == Usage::Foire { 1.0 - (dx * 2.0 / z.l as f32).max(dy * 2.0 / z.h as f32) } else { let (long, large) = if couche(z) { (dx, dy) } else { (dy, dx) }; (1.0 - large / (t.demi + RETRAIT)).min(t.cime(long)) };
        (q.usage != Usage::Ruine && haut <= mur + t.monte * monte.max(0.0)).then_some(ici)
    })
}

impl Toit {
    fn egout(&self) -> f32 { -self.deb / self.demi }
    fn l(&self) -> f32 { self.long / 2.0 + if self.bout == Bout::Croupe { self.deb } else { self.rive } }
    /// D'où part le pan du bout, et de combien il rentre jusqu'au faîte.
    fn coupe(&self) -> (f32, f32) { match self.bout { Bout::Pignon => (1.0, 0.0), Bout::Rabattu => (0.50, 0.50 * self.demi), Bout::Croupe => (self.egout(), self.demi + self.deb) } }
    /// Jusqu'où monte le toit, à cette distance du milieu.
    fn cime(&self, x: f32) -> f32 { let (q, r) = self.coupe(); if r == 0.0 { 1.0 } else { (q + (1.0 - q) * (self.l() - x.abs()) / r).min(1.0) } }
    /// Un vieux faîte se creuse au milieu.
    fn point(&self, x: f32, t: f32, s: f32) -> Vec3 {
        let creux = if self.peau == Peau::Chaume { 0.16 } else { 0.06 } * (1.0 - (2.0 * x / self.long).powi(2)).max(0.0) * t.max(0.0);
        Vec3::new(x, self.monte * t - creux, s * self.demi * (1.0 - t))
    }
    fn normale(&self, s: f32) -> Vec3 { Vec3::new(0.0, self.demi, s * self.monte).normalize() }

    fn couvrir(&self, g: &mut Glaise) {
        let (l, bas) = (self.l(), self.egout());
        let (q, r) = self.coupe();
        let ombre = eclairer(self.teinte, 0.40);
        // Les longs pans.
        let mut xs: Vec<f32> = (0..=8).map(|k| -l + 2.0 * l * k as f32 / 8.0).chain([-(l - r), l - r]).collect();
        xs.sort_by(f32::total_cmp);
        for s in [1.0f32, -1.0] {
            g.en(self.peau).pente = (self.point(0.0, bas, s), (self.point(0.0, 1.0, s) - self.point(0.0, bas, s)).normalize());
            for w in xs.windows(2) {
                let (a, b) = if s > 0.0 { (w[0], w[1]) } else { (w[1], w[0]) };
                if (a - b).abs() < 0.01 { continue; }
                g.quad(self.point(a, bas, s), self.point(b, bas, s), self.point(b, self.cime(b), s), self.point(a, self.cime(a), s), self.teinte);
            }
            // L'épaisseur, au-dessus de la gouttière.
            let (a, b, h) = (self.point(-l * s, bas, s), self.point(l * s, bas, s), Vec3::Y * self.ep);
            let rentre = Vec3::Z * s * 0.05;
            g.en(if self.peau == Peau::Chaume { Peau::Paille } else { Peau::BoisCouche }).quad(a - h - rentre, b - h - rentre, b, a, if self.peau == Peau::Chaume { eclairer(self.teinte, 0.62) } else { ombre });
        }
        // Les deux bouts : le pan rabattu, et la tranche du toit au-dessus du pignon.
        for e in [-1.0f32, 1.0] {
            let v = |t: f32, s: f32| self.point(e * l, t, s);
            let tourne = |a: Vec3, b: Vec3| if e < 0.0 { (a, b) } else { (b, a) };
            if r > 0.0 {
                let (a, b) = tourne(v(q, -1.0), v(q, 1.0));
                let cime = self.point(e * (l - r), 1.0, 1.0);
                let pied = (a + b) / 2.0;
                g.en(self.peau).pente = (pied, (cime - pied).normalize());
                // Rang par rang, aux mêmes points que les longs pans : sinon l'arêtier se fendrait.
                for w in xs.windows(2).map(|w| if e > 0.0 { (w[1], w[0]) } else { (w[0], w[1]) }).filter(|w| w.0 * e > l - r - 0.01 && w.1 * e > l - r - 0.01) {
                    let v = |x: f32, s: f32| self.point(x, self.cime(x), s);
                    let ((a, b), (d, c)) = (tourne(v(w.0, -1.0), v(w.0, 1.0)), tourne(v(w.1, -1.0), v(w.1, 1.0)));
                    if a.distance_squared(d) > 1e-4 { g.quad(a, b, c, d, self.teinte); }
                }
                g.en(if self.peau == Peau::Chaume { Peau::Paille } else { Peau::BoisCouche });
                g.quad(a - Vec3::Y * self.ep, b - Vec3::Y * self.ep, b, a, if self.peau == Peau::Chaume { eclairer(self.teinte, 0.62) } else { ombre });
            }
            if self.bout == Bout::Croupe { continue; }
            for s in [-1.0f32, 1.0] {
                let (a, b) = (v(bas, s), v(q, s));
                let h = Vec3::Y * if self.peau == Peau::Chaume { self.ep * 1.15 } else { 0.24 };
                // Le chaume montre ses tiges coupées, la tuile une planche de rive avec un filet de jour.
                let c = if self.peau == Peau::Chaume { eclairer(self.teinte, 0.70) } else { rvb(0x5a3a28) };
                let q = if (s > 0.0) == (e < 0.0) { [a - h, a, b, b - h] } else { [a, a - h, b - h, b] };
                g.en(if self.peau == Peau::Chaume { Peau::Paille } else { Peau::Unie }).quad(q[0], q[1], q[2], q[3], c);
                if self.peau != Peau::Chaume {
                    let (h, d) = (Vec3::Y * 0.08, Vec3::X * e * 0.01); let q = [a + d, b + d].map(|v| (v - h, v)); let q = if (s > 0.0) == (e < 0.0) { [q[0].0, q[0].1, q[1].1, q[1].0] } else { [q[0].1, q[0].0, q[1].0, q[1].1] }; g.quad(q[0], q[1], q[2], q[3], rvb(0x8a6040));
                }
            }
        }
        self.faiter(g);
        g.en(Peau::Unie);
    }

    /// Ce qui ferme le toit en haut : des tuiles creuses, ou un bourrelet de paille cousu, à bord dentelé.
    fn faiter(&self, g: &mut Glaise) {
        let r = self.coupe().1;
        let l = self.l() - r + if r > 0.0 { 0.12 } else { 0.0 };
        if l < 0.3 { return; }
        let pente = self.monte.hypot(self.demi);
        if self.peau != Peau::Chaume {
            let n = (2.0 * l / 0.44).round().max(1.0) as i32;
            for k in 0..n {
                let x = -l + (k as f32 + 0.5) * 2.0 * l / n as f32; let c = eclairer(self.teinte, 1.05 + 0.24 * sort(self.graine, k, 8)); g.en(Peau::Unie).boite(self.point(x, 1.0, 1.0) + Vec3::Y * 0.05, Vec3::new(2.0 * l / n as f32 - 0.06, 0.20, 0.32), c);
                g.boite(self.point(x + 0.19, 1.0, 1.0) + Vec3::Y * 0.07, Vec3::new(0.08, 0.22, 0.36), eclairer(c, 0.72));
            }
            return;
        }
        let n = (2.0 * l / 0.50).round().max(1.0) as i32;
        let w = l / n as f32;
        for s in [1.0f32, -1.0] {
            let sur = self.normale(s) * 0.09;
            let v = |x: f32, d: f32| self.point(x, 1.0 - d / pente, s) + sur;
            let lien = self.normale(s) * 0.03;
            for k in 0..n {
                let x = -l + (2 * k + 1) as f32 * w;
                let c = eclairer(self.teinte, 0.90 + 0.12 * sort(self.graine, k, 8));
                let pose = |g: &mut Glaise, x0: f32, x1: f32, d0: f32, d1: f32, c: Teinte| if s > 0.0 { g.quad(v(x0, d1) + lien, v(x1, d1) + lien, v(x1, d0) + lien, v(x0, d0) + lien, c) } else { g.quad(v(x1, d1) + lien, v(x0, d1) + lien, v(x0, d0) + lien, v(x1, d0) + lien, c) };
                g.en(Peau::Paille);
                if s > 0.0 { g.quad(v(x - w, 0.40), v(x + w, 0.40), v(x + w, -0.02), v(x - w, -0.02), c) } else { g.quad(v(x + w, 0.40), v(x - w, 0.40), v(x - w, -0.02), v(x + w, -0.02), c) }
                // La dent, l'ombre qu'elle fait dessous, et les liens de noisetier.
                for (d, k) in [(0.0, 0.92), (0.07, 0.42)] { let (a, b, p) = (v(x - w * 0.86, 0.40 + d) - sur * (d * 6.0), v(x + w * 0.86, 0.40 + d) - sur * (d * 6.0), v(x, 0.62 + d) - sur * (d * 6.0)); if s > 0.0 { g.tri(p, b, a, eclairer(c, k)) } else { g.tri(p, a, b, eclairer(c, k)) } }
                g.en(Peau::Unie);
                for d in [0.08, 0.33] { pose(g, x - w, x + w, d, d + 0.055, eclairer(self.teinte, 0.42)); }
                for m in 0..4 { let u = x - w + (m as f32 + 0.5) * w / 2.0; let h = if m % 2 == 0 { 0.165 } else { 0.245 }; pose(g, u - w / 4.0, u + w / 4.0, h, h + 0.055, eclairer(self.teinte, 0.50)); }
            }
        }
    }

    /// Une petite fenêtre qui sort du pan du sud, sous son propre toit.
    fn lucarne(&self, g: &mut Glaise, x: f32, mur: Teinte, bois: Teinte, allumee: bool) {
        let (demi, haut) = (0.62, 0.95);
        let t = 0.20;
        let (z, y) = (self.demi * (1.0 - t), self.monte * t);
        let (egout, faite) = (y + haut - 0.08, y + haut + 0.50);
        let recule = |h: f32| self.demi * (1.0 - h / self.monte);
        let (e, avant) = (demi + 0.24, z + 0.24);
        g.en(Peau::Crepi).quad(Vec3::new(x - demi, y - 0.05, z), Vec3::new(x + demi, y - 0.05, z), Vec3::new(x + demi, egout, z), Vec3::new(x - demi, egout, z), mur);
        g.tri(Vec3::new(x - demi, egout, z), Vec3::new(x + demi, egout, z), Vec3::new(x, faite, z), mur);
        g.en(Peau::Unie);
        for s in [-1.0, 1.0] { g.plaque(Vec3::new(x + s * (demi - 0.06), y + haut / 2.0 - 0.02, z + 0.02), Vec3::new(0.13, haut, 0.06), bois); }
        carreaux(g, Vec3::new(x, y + 0.10, z + 0.03), (10, 9), bois, allumee);
        for s in [-1.0f32, 1.0] {
            let (a, b, c, d) = (Vec3::new(x + s * e, egout - 0.14, avant), Vec3::new(x + s * e, egout - 0.14, recule(egout - 0.14)), Vec3::new(x, faite, recule(faite)), Vec3::new(x, faite, avant));
            g.en(self.peau).pente = (a, (d - a).normalize());
            if s > 0.0 { g.quad(a, b, c, d, self.teinte); } else { g.quad(b, a, d, c, self.teinte); }
            let h = Vec3::Y * if self.peau == Peau::Chaume { 0.24 } else { 0.15 };
            g.en(if self.peau == Peau::Chaume { Peau::Paille } else { Peau::Unie });
            let c = if self.peau == Peau::Chaume { eclairer(self.teinte, 0.72) } else { rvb(0x6b4630) };
            if s > 0.0 { g.quad(d - h, a - h, a, d, c); } else { g.quad(a - h, d - h, d, a, c); }
        }
        g.en(Peau::Unie).boite(Vec3::new(x, faite + 0.03, (avant + recule(faite)) / 2.0), Vec3::new(0.20, 0.12, avant - recule(faite)), eclairer(self.teinte, 1.15));
    }
}

/// Des vitres et leur cadre, `l` pixels sur `h`, posées par leur pied.
fn carreaux(g: &mut Glaise, ou: Vec3, (l, h): (i32, i32), bois: Teinte, allumee: bool) {
    let eteinte = [rvb(0x141c30), rvb(0x1d2a44), rvb(0x31486a)];
    let chaude = [[0.72, 0.36, 0.10, 3.4], [0.98, 0.62, 0.22, 3.4], [1.0, 0.82, 0.46, 3.4]];
    let v = if allumee { chaude } else { eteinte };
    g.dessin(ou, (l, h), |i, j| {
        let (mi, mj) = ((l - 1) / 2, (h - 1) / 2);
        Some(if j == 0 || i == 0 { eclairer(bois, 1.45) } else if i == l - 1 || j == h - 1 { eclairer(bois, 0.80) } else if i == mi || l % 2 == 0 && i == mi + 1 && l > 12 || j == mj { bois } else {
            // Le haut du carreau est dans l'ombre du linteau, un reflet le raye en travers.
            let a = if i > mi { i - mi } else { i };
            if j == 1 || j == mj + 1 { v[0] } else if (a + j) % 5 == 0 { v[2] } else { v[1] }
        })
    });
}

/// De quoi un mur est fait.
#[derive(Clone, Copy, PartialEq)]
enum Pans { Colombage, Moellons, Planches, Enduit, Taille }
struct Etoffe { pans: Pans, mur: Teinte, bois: Teinte, volet: Teinte, toit: Teinte }

/// Chaque pays a ses murs, chaque métier son toit, et pas deux maisons la même couleur.
fn etoffe(b: &Batiment, terrain: Terrain) -> Etoffe {
    let z = b.zone;
    let s = |k: i32| sort(z.x, z.y, k);
    let parmi = |c: &[u32], k: i32| rvb(c[((s(k) * c.len() as f32) as usize).min(c.len() - 1)]);
    let (bois, enduits, volets, chaumes): (u32, &[u32], &[u32], &[u32]) = match terrain {
        Terrain::Plaine => (0x4a2e20, &[0xc9ab7e, 0xbd9870, 0xd2bb92, 0xb88f68], &[0x7a3b2c, 0x4f6b4a, 0x3f5f78, 0x8a6a34], &[0xa08550, 0x957a48, 0xa88f5c]),
        Terrain::Vallee => (0x42281d, &[0xcdb68f, 0xc09c78, 0xb7a48a, 0xc9a98a], &[0x45684e, 0x7a3b2c, 0x86643a, 0x5b4a72], &[0x957c4a, 0x8a7044, 0x9c8456]),
        Terrain::Cote => (0x4d3a30, &[0xd3cbbb, 0xc7bcab, 0xd8cdb4], &[0x2f6272, 0x3f5f8a, 0x44786e, 0x8a4a3a], &[0x9c8a68, 0x8f7e5e, 0xa4926e]),
        Terrain::Montagne => (0x3f2a20, &[0xb5a48c, 0xa99680, 0xbfb09a], &[0x7a3228, 0x5d4a34, 0x46586e], &[0x887552, 0x7d6b4c, 0x91805c]),
        Terrain::Foret => (0x3b261b, &[0xb59a72, 0xa88a64, 0xbca884], &[0x3f5a3a, 0x6b4a2c, 0x7a3b2c], &[0x8a7444, 0x7e6a40, 0x927e4e]),
    };
    let maison = match terrain {
        Terrain::Plaine | Terrain::Vallee => if s(5) < 0.66 { Pans::Colombage } else if s(5) < 0.84 { Pans::Enduit } else { Pans::Moellons },
        Terrain::Cote => if s(5) < 0.55 { Pans::Enduit } else if s(5) < 0.80 { Pans::Moellons } else { Pans::Colombage },
        Terrain::Montagne => if s(5) < 0.55 { Pans::Moellons } else if s(5) < 0.80 { Pans::Planches } else { Pans::Colombage },
        Terrain::Foret => if s(5) < 0.45 { Pans::Planches } else if s(5) < 0.85 { Pans::Colombage } else { Pans::Moellons },
    };
    let planches = [rvb(0x7a5238), rvb(0x6d4832), rvb(0x84603f)][(s(6) * 2.99) as usize];
    let pierre = [rvb(0x9a8f84), rvb(0x8f8a88), rvb(0xa3937e)][(s(6) * 2.99) as usize];
    let (pans, mur, toit) = match b.usage {
        Usage::Manoir => (Pans::Taille, rvb(0x8f8a90), rvb(0x4c5a78)), Usage::Chapelle => (Pans::Taille, rvb(0xa79c8c), rvb(0x5a6c88)),
        Usage::Taverne => (Pans::Colombage, parmi(enduits, 1), rvb(0x8c5646)), Usage::Forge => (Pans::Moellons, rvb(0x7f7a7c), rvb(0x565766)),
        Usage::Atelier => (Pans::Planches, rvb(0x80563a), rvb(0x7d5a44)), Usage::Grenier => (Pans::Planches, rvb(0x8a6240), parmi(chaumes, 2)), Usage::Port => (Pans::Planches, rvb(0x747a72), rvb(0x5b7a74)),
        _ => (maison, match maison { Pans::Planches => planches, Pans::Moellons => pierre, _ => parmi(enduits, 1) }, parmi(chaumes, 2)),
    };
    Etoffe { pans, mur, bois: rvb(bois), volet: parmi(volets, 3), toit }
}

pub fn batir(plan: &Plan, n: usize, maison: Teinte, terrain: Terrain, saison: Saison, desert: bool) -> Bati {
    let b = &plan.batiments[n];
    let z = b.zone;
    let (l, h) = (z.l as f32, z.h as f32);
    let o = lieu(z.x as f32, z.y as f32);
    let mut s = Bati::default();
    let nu = desert || b.usage == Usage::Ruine;
    super::interieurs::meubler(&mut s, plan, n, maison, saison, nu);
    if nu { return s; }
    match b.usage {
        Usage::Camp => { s.haut.aller(o, Quat::IDENTITY); passages::tente(&mut s.haut, l, h); s.lampes.push(Lampe { ou: o + Vec3::new(l / 2.0, 0.8, h + 1.2), force: 1.0, sorte: Sorte::Flamme }); return s; }
        Usage::Foire => { s.haut.aller(o, Quat::IDENTITY); passages::pavillon(&mut s.haut, l, h); s.lampes.push(Lampe { ou: o + Vec3::new(l / 2.0, 2.0, h / 2.0), force: 1.2, sorte: Sorte::Flamme }); return s; }
        Usage::Mine => { if let Some(ou) = passages::colline(&mut s.haut, b, dimensions(b)) { s.lampes.push(Lampe { ou, force: 1.0, sorte: Sorte::Flamme }); } return s; }
        _ => {}
    }
    let (mur, mut toit) = forme(b);
    let e = etoffe(b, terrain);
    toit.teinte = e.toit;
    let seuil = (b.porte.0.clamp(z.x, z.x + z.l - 1), b.porte.1.clamp(z.y, z.y + z.h - 1));
    let sens = (b.porte.0 - seuil.0, b.porte.1 - seuil.1);
    // Une croix à la chaux doit se voir : sur la porte si elle est de notre côté, sinon au milieu du mur qui nous fait face.
    let face = if sens == (0, 1) { (seuil.0 - z.x) as f32 + 0.5 } else { l / 2.0 };
    s.croix = Some(Transform::from_translation(o + Vec3::new(face, 0.0, h - RETRAIT)));
    let g = &mut s.haut;
    let centre = o + Vec3::new(l / 2.0, mur, h / 2.0);
    let tour = Quat::from_rotation_y(if couche(z) { 0.0 } else { FRAC_PI_2 });

    // Les murs. Celui du sud porte tout le détail ; les autres, une porte et ce qu'elle éclaire.
    let (lm, hm) = (l - 2.0 * RETRAIT, h - 2.0 * RETRAIT);
    let peau = match e.pans { Pans::Moellons => Peau::Moellons, Pans::Planches => Peau::BoisDebout, Pans::Taille => Peau::Taillee, _ => Peau::Crepi };
    for (dir, coin, tour, large) in [((0, 1), Vec3::new(RETRAIT, 0.0, h - RETRAIT), 0.0, lm), ((1, 0), Vec3::new(l - RETRAIT, 0.0, h - RETRAIT), FRAC_PI_2, hm), ((0, -1), Vec3::new(l - RETRAIT, 0.0, RETRAIT), PI, lm), ((-1, 0), Vec3::new(RETRAIT, 0.0, RETRAIT), -FRAC_PI_2, hm)] {
        let tour = Quat::from_rotation_y(tour);
        g.aller(o + coin, tour).en(peau).quad(Vec3::ZERO, Vec3::X * large, Vec3::new(large, mur, 0.0), Vec3::Y * mur, e.mur);
        // Le pignon, sous le bout du toit.
        if (dir.0 != 0) == couche(z) && toit.bout != Bout::Croupe {
            let q = toit.coupe().0;
            let (m, w) = (large / 2.0, toit.demi * (1.0 - q));
            g.quad(Vec3::Y * mur, Vec3::new(large, mur, 0.0), Vec3::new(m + w, mur + toit.monte * q, 0.0), Vec3::new(m - w, mur + toit.monte * q, 0.0), e.mur);
        }
        g.en(Peau::Unie);
        let dehors = Vec2::new(dir.0 as f32, dir.1 as f32);
        if dir != sens && dir != (0, 1) { continue; }
        let ici = |x: f32, y: f32, z: f32| o + coin + tour * Vec3::new(x, y, z);
        if dir == sens {
            let u = match dir { (0, 1) => seuil.0 - z.x, (1, 0) => z.y + z.h - 1 - seuil.1, (0, -1) => z.x + z.l - 1 - seuil.0, _ => seuil.1 - z.y } as f32 + 0.5 - RETRAIT;
            if !matches!(b.usage, Usage::Atelier | Usage::Grenier) { s.lampes.push(Lampe { ou: ici(u + 0.75, 1.9, 0.7), force: 1.0, sorte: Sorte::Flamme }); }
            // D'une porte de côté, on ne voit que l'auvent et le pas de pierre.
            if dir.0 != 0 { auvent(g, u, toit.peau, e.toit, e.bois); }
            for (k, (x, w)) in [(-0.46, 0.44), (0.0, 0.46), (0.45, 0.42)].into_iter().enumerate() { let t = 0.92 + 0.16 * sort(n as i32, k as i32, 18); g.boite(Vec3::new(u + x, 0.04, 0.36 + 0.06 * (k % 2) as f32), Vec3::new(w, 0.10, 0.56), eclairer(rvb(0x7d746c), t)); }
        }
        if dir == (0, 1) {
            let porte = (sens == dir).then(|| (seuil.0 - z.x) as f32 + 0.5 - RETRAIT);
            let pignon = (!couche(z) && toit.bout != Bout::Croupe).then_some(&toit);
            let mut vues = vec![];
            Facade { usage: b.usage, l: lm, h: mur, porte, pignon, e: &e, saison, graine: z.x * 7 + z.y * 13 }.dresser(g, &mut vues);
            for (v, force) in vues { s.lampes.push(Lampe { ou: ici(v.x, v.y, 0.0), force, sorte: Sorte::Fenetre(dehors) }); }
        }
    }

    g.aller(centre, tour);
    toit.couvrir(g);
    if saison.neige { enneiger(g, &toit); }
    // Les lucarnes, quand un long pan nous fait face.
    let place = toit.long / 2.0 - toit.coupe().1.max(0.6);
    if couche(z) && toit.monte > 2.1 {
        let au = match b.usage { Usage::Manoir => vec![-0.56, 0.0, 0.56], Usage::Taverne => vec![-0.52, 0.52], Usage::Logis if sort(z.x, z.y, 14) > 0.45 => vec![if sort(z.x, z.y, 15) > 0.5 { 0.45 } else { -0.45 }], _ => vec![] };
        for (k, x) in au.into_iter().enumerate() { toit.lucarne(g, x * place * 1.15, if e.pans == Pans::Planches { rvb(0xa98d68) } else { e.mur }, e.bois, sort(z.x + k as i32, z.y, 16) > 0.35); }
    }
    match b.usage {
        Usage::Manoir => for (x, y) in [(0.0, 0.0), (l, 0.0), (0.0, h), (l, h)] {
            let dedans = |v: f32, m: f32| if v == 0.0 { 1.15 } else { m - 1.15 };
            g.aller(o + Vec3::new(dedans(x, l), 0.0, dedans(y, h)), Quat::IDENTITY);
            tourelle(g, maison, e.toit, y > 0.0);
        },
        Usage::Chapelle => {
            // Le clocher, au bout de la nef opposé à la porte ; sinon au fond, pour ne rien cacher.
            let c = if couche(z) { if sens.0 >= 0 { -1.0 } else { 1.0 } } else { 1.0 };
            g.aller((centre + tour * Vec3::new(c * (toit.long / 2.0 - 1.35), 0.0, 0.0)).with_y(0.0), Quat::IDENTITY);
            clocher(g, mur + toit.monte, &e);
        }
        Usage::Logis | Usage::Taverne | Usage::Forge | Usage::Port => {
            let gros = if b.usage == Usage::Forge { 1.15 } else { 0.78 };
            let x = (toit.long / 2.0 - toit.coupe().1 - 0.75).max(0.0) * if couche(z) && sort(z.x, z.y, 4) > 0.5 { -1.0 } else { 1.0 };
            g.aller(centre, tour);
            let pied = toit.point(x, 1.0, 1.0) + Vec3::Z * if couche(z) { -0.35 } else { 0.0 };
            cheminee(g, pied, gros, saison.neige, z.x + z.y);
            s.cheminee = Some(centre + tour * (pied + Vec3::Y * 1.45));
        }
        _ => {}
    }
    s
}

/// Une souche de moellons, son couronnement, et un pot de terre.
fn cheminee(g: &mut Glaise, pied: Vec3, gros: f32, neige: bool, graine: i32) {
    g.en(Peau::Moellons).boite(pied - Vec3::Y * 0.2, Vec3::new(gros, 2.2, gros), [rvb(0x8a7f78), rvb(0x93776a), rvb(0x7d7880)][(sort(graine, 1, 17) * 2.99) as usize]);
    let chape = if neige { rvb(0xd8e2ee) } else { rvb(0x9d9289) };
    g.en(Peau::Unie).boite(pied + Vec3::Y * 0.80, Vec3::new(gros + 0.10, 0.12, gros + 0.10), eclairer(rvb(0x7a716c), 0.9));
    g.boite(pied + Vec3::Y * 0.94, Vec3::new(gros + 0.20, 0.16, gros + 0.20), chape);
    // La forge n'a qu'un trou noir ; ailleurs, un ou deux pots de terre.
    if gros > 1.0 { g.boite(pied + Vec3::Y * 1.02, Vec3::new(gros - 0.36, 0.04, gros - 0.36), rvb(0x1a1418)); return; }
    let pots = 1 + (sort(graine, 2, 17) * 1.99) as i32;
    for k in 0..pots { let p = pied + Vec3::new((k as f32 - (pots - 1) as f32 / 2.0) * 0.36, 1.0, 0.0); g.fut(p, 0.16, 0.13, 0.40, 8, rvb(0x9a6650)); g.fut(p + Vec3::Y * 0.30, 0.165, 0.165, 0.08, 8, rvb(0xab7660)); g.fut(p + Vec3::Y * 0.385, 0.095, 0.095, 0.02, 8, rvb(0x1a1418)); }
}

/// Un petit toit au-dessus d'une porte de côté, et ses joues de planches : c'est tout ce qu'on en voit.
fn auvent(g: &mut Glaise, u: f32, peau: Peau, toit: Teinte, bois: Teinte) {
    let (a, b, h) = (Vec3::new(u - 0.80, 2.25, 0.72), Vec3::new(u + 0.80, 2.25, 0.72), Vec3::new(0.0, 0.70, -0.72));
    g.en(peau).pente = (a, h.normalize());
    g.quad(a, b, b + h, a + h, toit);
    for (v, s) in [(a, -1.0f32), (b, 1.0)] {
        let (d, mur) = (Vec3::X * s * 0.02, v.with_z(0.0));
        let (p, q, r) = (v + d, mur + d - Vec3::Y * 0.18, v + h + d);
        g.en(Peau::BoisCouche); if s < 0.0 { g.tri(q, p, r, eclairer(bois, 1.15)); } else { g.tri(p, q, r, eclairer(bois, 1.15)); }
        g.en(Peau::Unie); let e = Vec3::Y * 0.12 + d * 0.5; let t = eclairer(bois, 1.75);
        if s < 0.0 { g.quad(p + d - e, p + d, r + d, r + d - e, t); g.quad(r + d - e, r + d, p + d, p + d - e, t); } else { g.quad(r + d - e, r + d, p + d, p + d - e, t); g.quad(p + d - e, p + d, r + d, r + d - e, t); }
    }
    g.en(Peau::Unie);
}

/// Un bourrelet de neige au bord du toit, qui pend et qui goutte.
fn enneiger(g: &mut Glaise, t: &Toit) {
    let (l, bas) = (t.l(), t.egout());
    let (blanc, bleu, glace) = (rvb(0xe3ebf3), rvb(0xb7c6dc), rvb(0x9fc3d8));
    let frange = |g: &mut Glaise, large: f32, graine: i32| {
        let n = (large / PX) as i32;
        g.dessin(Vec3::new(0.0, -13.0 * PY, 0.0), (n, 15), |i, j| {
            // Le bas ondule ; des glaçons y pendent, de loin en loin.
            let pend = 3 + (sort(i / 5, graine, 21) * 2.6 + sort(i / 2, graine, 22) * 1.4) as i32;
            let glacon = if sort(i, graine, 23) > 0.86 { pend + 2 + (sort(i, graine, 24) * 6.0) as i32 } else { 0 };
            if j < pend - 1 { Some(blanc) } else if j < pend { Some(bleu) } else if j < glacon { Some(glace) } else { None }
        });
    };
    let devant = t.point(0.0, bas, 1.0) + Vec3::new(0.0, 0.0, 0.05);
    g.sous(devant, Quat::IDENTITY, |g| frange(g, 2.0 * l, t.graine));
    if t.bout == Bout::Croupe { g.sous(Vec3::new(-l - 0.05, t.monte * bas, 0.0), Quat::from_rotation_y(-FRAC_PI_2), |g| frange(g, 2.0 * (t.demi + t.deb), t.graine + 1)); }
}

/// Ce qu'il faut savoir d'un mur du sud pour le dessiner.
struct Facade<'a> { usage: Usage, l: f32, h: f32, porte: Option<f32>, pignon: Option<&'a Toit>, e: &'a Etoffe, saison: Saison, graine: i32 }

impl Facade<'_> {
    fn s(&self, k: i32) -> f32 { sort(self.graine, k, 31) }
    /// Une poutre : le jour sur une arête, l'ombre sur l'autre.
    fn poutre(&self, g: &mut Glaise, (x0, x1): (f32, f32), (y0, y1): (f32, f32), z: f32) {
        let (c, debout) = (self.e.bois, y1 - y0 > x1 - x0);
        g.en(if debout { Peau::BoisDebout } else { Peau::BoisCouche }).plaque(Vec3::new((x0 + x1) / 2.0, (y0 + y1) / 2.0, z / 2.0), Vec3::new(x1 - x0, y1 - y0, z), c);
        g.en(Peau::Unie);
        let v = |x: f32, y: f32| Vec3::new(x, y, z + 0.004);
        if debout { g.quad(v(x0, y0), v(x0 + PX, y0), v(x0 + PX, y1), v(x0, y1), eclairer(c, 1.42)); g.quad(v(x1 - PX, y0), v(x1, y0), v(x1, y1), v(x1 - PX, y1), eclairer(c, 0.72)); }
        else { g.quad(v(x0, y1 - PY), v(x1, y1 - PY), v(x1, y1), v(x0, y1), eclairer(c, 1.42)); g.quad(v(x0, y0), v(x1, y0), v(x1, y0 + PY), v(x0, y0 + PY), eclairer(c, 0.70)); }
    }
    fn echarpe(&self, g: &mut Glaise, a: Vec2, b: Vec2, large: f32) {
        let (d, m) = (b - a, (a + b) / 2.0);
        g.sous(m.extend(0.02), Quat::from_rotation_z(d.y.atan2(d.x)), |g| {
            let v = |x: f32, y: f32| Vec3::new(x * d.length() / 2.0, y * large / 2.0, 0.01); g.quad(v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0), self.e.bois); g.quad(v(-1.0, 0.45), v(1.0, 0.45), v(1.0, 1.0), v(-1.0, 1.0), eclairer(self.e.bois, 1.35));
        });
    }

    fn dresser(&self, g: &mut Glaise, vues: &mut Vec<(Vec2, f32)>) {
        let l = self.l;
        let pierre = self.e.pans == Pans::Taille;
        // Le soubassement.
        let pied = if pierre { 0.70 } else { 0.47 };
        if self.e.pans != Pans::Moellons { g.en(Peau::Moellons).plaque(Vec3::new(l / 2.0, pied / 2.0, 0.03), Vec3::new(l + 0.08, pied, 0.08), if pierre { rvb(0x77727a) } else { rvb(0x8a817a) }); g.en(Peau::Unie); }
        // Les travées, de part et d'autre de la porte.
        let demi_porte = match self.usage { Usage::Manoir => 1.6, Usage::Chapelle => 1.4, Usage::Atelier | Usage::Forge => 1.25, _ => 0.85 };
        let pas = match self.usage { Usage::Manoir => 2.7, Usage::Chapelle => 2.0, Usage::Taverne => 2.1, _ => 1.95 };
        let mut baies = vec![];
        let mut travees = |a: f32, b: f32| { let n = ((b - a) / pas).floor() as i32; if n > 0 { let w = (b - a) / n as f32; baies.extend((0..n).map(|k| (a + (k as f32 + 0.5) * w, w))); } };
        match self.porte { Some(p) => { travees(0.2, p - demi_porte); travees(p + demi_porte, l - 0.2); } None => travees(0.2, l - 0.2) }
        match self.usage {
            Usage::Manoir => self.noble(g, &baies, vues),
            Usage::Chapelle => self.sacre(g, &baies, vues),
            _ => self.commun(g, &baies, vues),
        }
        if let Some(t) = self.pignon { self.pignon(g, t, vues); }
        if let Some(p) = self.porte { self.porte(g, p); }
    }

    /// Une maison de village : ses poutres, ses fenêtres, et ce qu'on y a laissé dehors.
    fn commun(&self, g: &mut Glaise, baies: &[(f32, f32)], vues: &mut Vec<(Vec2, f32)>) {
        let (l, h) = (self.l, self.h);
        let etage = self.usage == Usage::Taverne;
        let bas = if etage { 2.35 } else { h };
        let b = 0.19;
        match self.e.pans {
            Pans::Colombage => {
                // Au rez-de-chaussée d'une taverne, de la pierre ; l'étage avance dessus, sur ses solives.
                if etage {
                    g.en(Peau::Moellons).plaque(Vec3::new(l / 2.0, bas / 2.0, 0.0), Vec3::new(l, bas, 0.04), rvb(0x958a80)); g.en(Peau::Unie);
                    g.en(Peau::Crepi).plaque(Vec3::new(l / 2.0, (bas + h) / 2.0, 0.08), Vec3::new(l + 0.16, h - bas, 0.18), self.e.mur); g.en(Peau::Unie);
                    let mut x = 0.15; while x < l { g.plaque(Vec3::new(x, bas - 0.09, 0.10), Vec3::new(0.15, 0.16, 0.26), eclairer(self.e.bois, 1.1)); x += 0.62; }
                }
                g.sous(Vec3::Z * if etage { 0.17 } else { 0.0 }, Quat::IDENTITY, |g| {
                    let y0 = if etage { bas } else { 0.45 };
                    self.poutre(g, (0.0, l), (y0, y0 + b), 0.07);
                    self.poutre(g, (0.0, l), (h - 0.62, h - 0.62 + b), 0.07);
                    let mut xs = vec![(0.0, b), (l - b, l)];
                    for &(u, w) in baies { for x in [u - w / 2.0, u + w / 2.0] { if x > 0.5 && x < l - 0.5 && xs.iter().all(|p| (p.0 + b / 2.0 - x).abs() > 0.5) && self.porte.is_none_or(|p| etage || (p - x).abs() > 0.6) { xs.push((x - b / 2.0, x + b / 2.0)); } } }
                    for &p in &xs { self.poutre(g, p, (y0, h), 0.06); }
                    // Une décharge à chaque angle, et sous les fenêtres des croix ou rien, selon la maison.
                    let haut = h - 0.62;
                    for (a, d) in [(b, 1.0), (l - b, -1.0)] { if baies.iter().all(|k| (k.0 - a).abs() > 0.75) || etage { self.echarpe(g, Vec2::new(a, y0 + b), Vec2::new(a + d * 0.62, haut), 0.17); } }
                });
            }
            Pans::Planches => {
                for x in [0.0, l - b] { self.poutre(g, (x, x + b), (0.2, h), 0.07); }
                self.poutre(g, (0.0, l), (h - 0.60, h - 0.42), 0.06);
                let mut x = 0.40; while x < l - 0.3 { g.quad(Vec3::new(x, 0.45, 0.012), Vec3::new(x + PX, 0.45, 0.012), Vec3::new(x + PX, h, 0.012), Vec3::new(x, h, 0.012), eclairer(self.e.mur, 0.58)); x += 0.25 + 0.0625 * (self.s((x * 9.0) as i32) * 2.0).floor(); }
            }
            Pans::Enduit | Pans::Moellons => {
                // Des chaînes d'angle, une pierre longue, une courte.
                for k in 0..(h / 0.36) as i32 {
                    let w = if k % 2 == 0 { 0.44 } else { 0.28 };
                    for x in [w / 2.0 - 0.03, l - w / 2.0 + 0.03] { let c = eclairer(rvb(0xa39888), 0.86 + 0.22 * self.s(k * 2 + (x > 1.0) as i32)); g.en(Peau::Taillee).plaque(Vec3::new(x, 0.18 + 0.36 * k as f32, 0.02), Vec3::new(w, 0.33, 0.06), c); g.en(Peau::Unie); }
                }
            }
            Pans::Taille => {}
        }
        if matches!(self.usage, Usage::Grenier | Usage::Atelier | Usage::Forge | Usage::Port) { self.metier(g, baies); }
        for (k, &(u, _)) in baies.iter().enumerate() {
            let n = k as i32;
            if matches!(self.usage, Usage::Grenier | Usage::Atelier) || self.usage == Usage::Forge && k % 2 == 1 { continue; }
            let allumee = self.s(40 + n) > 0.22;
            if etage {
                fenetre(g, Vec3::new(u, 0.95, 0.03), (19, 13), self.e.bois, None, allumee);
                fenetre(g, Vec3::new(u, 3.02, 0.18), (13, 11), self.e.bois, Some(self.e.volet), self.s(60 + n) > 0.45);
            } else { fenetre(g, Vec3::new(u, 1.02, 0.03), (13, 13), self.e.bois, Some(self.e.volet), allumee); }
            if allumee { vues.push((Vec2::new(u, 1.5), 0.85)); }
            if self.s(80 + n) > 0.40 && !self.saison.neige { jardiniere(g, Vec3::new(u, if etage { 2.66 } else { 0.70 }, if etage { 0.30 } else { 0.16 }), self.saison, self.graine + n); }
        }
        // Contre le mur, entre deux ouvertures, ou sous les fenêtres.
        for (k, &(u, w)) in baies.iter().enumerate() {
            let n = k as i32;
            let t = self.s(100 + n);
            let (g, z) = (&mut *g, 0.20);
            match self.usage {
                Usage::Taverne => match k { 0 => tonneaux(g, Vec3::new(u - 0.45, 0.0, z + 0.05), 3, self.saison.neige), _ => banc(g, Vec3::new(u, 0.0, z), 1.5) },
                Usage::Port | Usage::Atelier | Usage::Forge | Usage::Grenier => {}
                _ if t < 0.24 => buches(g, Vec3::new(u, 0.0, z), (w * 0.8).min(1.5), self.graine + n, self.saison.neige),
                _ if t < 0.40 => banc(g, Vec3::new(u, 0.0, z), 1.2),
                _ if t < 0.54 => tonneaux(g, Vec3::new(u + 0.3, 0.0, z + 0.05), 1, self.saison.neige),
                _ if t < 0.66 => sacs(g, Vec3::new(u - 0.2, 0.0, z), self.graine + n),
                _ if !self.saison.neige => massif(g, Vec3::new(u, 0.0, z), 20 + (t * 9.0) as i32, self.saison, self.graine + n),
                _ => {}
            }
        }
        // Un lierre monte à l'angle d'une maison sur trois.
        if self.usage == Usage::Logis && self.s(3) > 0.66 { lierre(g, Vec3::new(if self.s(4) > 0.5 { 0.55 } else { l - 0.55 }, 0.0, 0.09), (18, (h / PY) as i32 - 4), self.saison, self.graine); }
    }

    /// Ce qui dit le métier : l'enseigne, les outils, ce qu'on y fait.
    fn metier(&self, g: &mut Glaise, baies: &[(f32, f32)]) {
        let neige = self.saison.neige;
        for (k, &(u, w)) in baies.iter().enumerate() {
            match (self.usage, k) {
                (Usage::Atelier, 0) => { planches(g, Vec3::new(u, 0.0, 0.18), (w * 0.85).min(1.7), self.graine); }
                (Usage::Atelier, 1) => { roue_de_face(g, Vec3::new(u - 0.2, 0.0, 0.14), 0.62); outils(g, Vec3::new(u + 0.62, 0.0, 0.10)); }
                (Usage::Forge, 1) => { outils(g, Vec3::new(u, 0.0, 0.10)); }
                (Usage::Forge, 0) => { tonneaux(g, Vec3::new(u + 0.1, 0.0, 0.26), 1, neige); }
                (Usage::Grenier, _) => { if k % 2 == 0 { sacs(g, Vec3::new(u, 0.0, 0.2), self.graine + k as i32); } else { flore::foin(g, Vec3::new(u, 0.04, 0.2), Vec3::new(1.5, 0.78, 0.86), self.graine + k as i32); } }
                (Usage::Port, 0) => { filet(g, Vec3::new(u, 0.0, 0.07), self.graine); }
                (Usage::Port, 1) => { tonneaux(g, Vec3::new(u, 0.0, 0.26), 2, neige); }
                _ => {}
            }
        }
    }

    fn pignon(&self, g: &mut Glaise, t: &Toit, vues: &mut Vec<(Vec2, f32)>) {
        let (m, h) = (self.l / 2.0, self.h);
        let q = t.coupe().0;
        let haut = h + t.monte * q;
        // Où le mur s'arrête, à cette hauteur.
        let large = |y: f32| t.demi * (1.0 - (y - h) / t.monte);
        match self.e.pans {
            Pans::Colombage => {
                self.poutre(g, (0.0, self.l), (h - 0.10, h + 0.09), 0.08);
                let y = h + t.monte * 0.42;
                self.poutre(g, (m - large(y) + 0.1, m + large(y) - 0.1), (y, y + 0.17), 0.06);
                for s in [-1.0, 1.0] { let x = m + s * 0.62; self.poutre(g, (x - 0.09, x + 0.09), (h, y), 0.05); self.echarpe(g, Vec2::new(m + s * 0.75, h + 0.1), Vec2::new(m + s * (large(y) - 0.05).max(0.8), y - 0.02), 0.15); }
                if haut - y > 0.7 { self.poutre(g, (m - 0.09, m + 0.09), (y + 0.17, haut), 0.05); }
            }
            Pans::Planches => {
                self.poutre(g, (0.0, self.l), (h - 0.05, h + 0.13), 0.08); let mut x = 0.25;
                while x < self.l { let y = (h + t.monte * (1.0 - (x - m).abs() / t.demi)).min(haut); if y > h + 0.2 { g.quad(Vec3::new(x, h, 0.012), Vec3::new(x + PX, h, 0.012), Vec3::new(x + PX, y, 0.012), Vec3::new(x, y, 0.012), eclairer(self.e.mur, 0.58)); } x += 0.3125; }
            }
            _ => {}
        }
        match self.usage {
            // La rosace.
            Usage::Chapelle => { rosace(g, Vec3::new(m, h + t.monte * 0.16, 0.04), 27, VITRAIL); vues.push((Vec2::new(m, 2.2), 0.6)); }
            // La porte du foin, sa poulie et son crochet.
            Usage::Grenier | Usage::Atelier => {
                carre(g, Vec3::new(m, h + 0.18, 0.05), (17, 15), rvb(0x5d3d2a), self.e.bois);
                g.plaque(Vec3::new(m, h + 1.62, 0.32), Vec3::new(0.16, 0.16, 0.70), self.e.bois);
                g.plaque(Vec3::new(m, h + 1.36, 0.58), Vec3::new(0.05, 0.40, 0.04), rvb(0xc7a166));
            }
            _ if t.monte > 1.7 => { let a = self.s(5) > 0.4; carreaux(g, Vec3::new(m, h + 0.16, 0.05), (11, 11), self.e.bois, a); }
            _ => {}
        }
    }

    /// Le mur d'un manoir : deux rangs de fenêtres à meneaux, des contreforts, un cordon entre les étages.
    fn noble(&self, g: &mut Glaise, baies: &[(f32, f32)], vues: &mut Vec<(Vec2, f32)>) {
        let (l, h) = (self.l, self.h);
        let c = self.e.mur;
        g.en(Peau::Taillee).plaque(Vec3::new(l / 2.0, 2.72, 0.04), Vec3::new(l, 0.18, 0.12), eclairer(c, 1.16));
        g.plaque(Vec3::new(l / 2.0, h - 0.62, 0.05), Vec3::new(l, 0.24, 0.16), eclairer(c, 1.10)); g.en(Peau::Unie);
        let mut x = 0.3; while x < l { g.plaque(Vec3::new(x, h - 0.82, 0.05), Vec3::new(0.18, 0.18, 0.14), eclairer(c, 0.80)); x += 0.5; }
        for (k, &(u, w)) in baies.iter().enumerate() {
            let n = k as i32;
            // Les draps peints pendent de part et d'autre de la porte, ou du milieu.
            if ((u - self.porte.unwrap_or(l / 2.0)).abs() - 2.0).abs() < 1.35 { continue; }
            for (e, y) in [(0, 0.98), (1, 3.02)] {
                let allumee = self.s(40 + n * 2 + e) > 0.28;
                croisee(g, Vec3::new(u, y, 0.05), (15, 18), eclairer(c, 0.92), allumee);
                if allumee && e == 0 { vues.push((Vec2::new(u, 1.6), 1.0)); }
            }
            let x = u + w / 2.0;
            if self.porte.is_none_or(|p| (p - x).abs() > 1.7) && x < l - 1.0 { contrefort(g, x, h - 1.4, c); }
        }
    }

    fn sacre(&self, g: &mut Glaise, baies: &[(f32, f32)], vues: &mut Vec<(Vec2, f32)>) {
        let (l, h) = (self.l, self.h);
        let c = self.e.mur;
        g.en(Peau::Taillee).plaque(Vec3::new(l / 2.0, h - 0.62, 0.04), Vec3::new(l, 0.20, 0.12), eclairer(c, 1.12)); g.en(Peau::Unie);
        for (k, &(u, w)) in baies.iter().enumerate() {
            vitrail(g, Vec3::new(u, 1.05, 0.05), (13, 30), eclairer(c, 0.86), self.graine + k as i32, VITRAIL);
            vues.push((Vec2::new(u, 1.8), 0.8));
            let x = u + w / 2.0;
            if x < l - 0.6 && self.porte.is_none_or(|p| (p - x).abs() > 1.2) { contrefort(g, x, h - 1.2, c); }
        }
        for x in [0.22, l - 0.22] { contrefort(g, x, h - 0.9, c); }
        if !self.saison.neige { for k in 0..(l / 2.2) as i32 { if self.s(70 + k) > 0.4 { let x = 0.8 + 2.2 * k as f32; if self.porte.is_none_or(|p| (p - x).abs() > 1.5) { massif(g, Vec3::new(x, 0.0, 0.24), 16, self.saison, self.graine + k); } } } }
    }

    fn porte(&self, g: &mut Glaise, u: f32) {
        let (bois, pierre) = (self.e.bois, matches!(self.e.pans, Pans::Taille | Pans::Moellons));
        let ouvrage = [rvb(0x7f5a3a), self.e.volet, rvb(0x6f4a30)][(self.s(6) * 2.99) as usize];
        match self.usage {
            Usage::Manoir => {
                battant(g, Vec3::new(u, 0.10, 0.06), (34, 40), rvb(0x6f4a30), eclairer(self.e.mur, 0.95), true);
                for k in 0..3 { g.en(Peau::Taillee).boite(Vec3::new(u, 0.09 - 0.05 * k as f32, 0.35 + 0.22 * k as f32), Vec3::new(2.6 + 0.4 * k as f32, 0.10, 0.5), eclairer(PIERRE, 1.05 - 0.08 * k as f32)); g.en(Peau::Unie); }
            }
            Usage::Chapelle => { battant(g, Vec3::new(u, 0.05, 0.06), (28, 35), rvb(0x7a5236), eclairer(self.e.mur, 0.90), true); }
            Usage::Atelier => battant(g, Vec3::new(u, 0.02, 0.05), (32, 30), rvb(0x8a6440), bois, false),
            Usage::Forge => {
                // La gueule de la forge, ouverte sur son feu.
                g.dessin(Vec3::new(u, 0.0, 0.05), (34, 32), |i, j| {
                    let (x, w) = (i as f32 + 0.5 - 17.0, 17.0f32);
                    let r = if j < 13 { x.hypot((13 - j) as f32 * 1.25) } else { x.abs() };
                    if r > w { None } else if r > w - 3.0 { Some(eclairer(rvb(0xa0968c), if (x.atan2(13.0 - j as f32) * 5.0) as i32 % 2 == 0 { 0.95 } else { 0.78 })) }
                    else { let feu = (x + 3.0).hypot((j - 25) as f32 * 1.3); Some(if feu < 2.6 { [1.0, 0.86, 0.50, 6.0] } else if feu < 4.4 { [1.0, 0.52, 0.16, 5.0] } else if feu < 7.0 { [0.72, 0.24, 0.10, 4.5] } else if feu < 10.5 { [0.34, 0.12, 0.09, 4.2] } else { rvb(0x1d1418) }) }
                });
                // L'enclume, devant le feu.
                g.boite(Vec3::new(u + 0.42, 0.22, 0.22), Vec3::new(0.30, 0.44, 0.30), rvb(0x5a3d2a)); g.boite(Vec3::new(u + 0.42, 0.50, 0.22), Vec3::new(0.30, 0.14, 0.22), FER); g.boite(Vec3::new(u + 0.40, 0.62, 0.22), Vec3::new(0.66, 0.14, 0.26), rvb(0x6f7688));
            }
            _ => battant(g, Vec3::new(u, 0.02, 0.05), if self.usage == Usage::Taverne { (18, 28) } else { (15, 26) }, ouvrage, if pierre { rvb(0x9a9084) } else { bois }, pierre || self.usage == Usage::Taverne),
        }
        // La lanterne, à droite de la porte ; à la taverne, une de chaque côté.
        let loin = match self.usage { Usage::Manoir => 1.45, Usage::Chapelle => 1.15, Usage::Forge => 1.30, _ => 0.72 };
        if !matches!(self.usage, Usage::Atelier | Usage::Grenier) { for s in [1.0, -1.0] { if s > 0.0 || matches!(self.usage, Usage::Taverne | Usage::Manoir) { lanterne(g, Vec3::new(u + s * loin, 1.55, 0.16)); } } }
        let enseigne: Option<(&[&str], u32)> = match self.usage {
            Usage::Taverne => Some((CHOPE, 0xe0b050)), Usage::Forge => Some((FER_A_CHEVAL, 0xb9c2cc)), Usage::Atelier => Some((MARTEAU, 0xd8c49a)), Usage::Port => Some((POISSON, 0xbfd6dc)), Usage::Grenier => Some((GERBE, 0xe2b95a)), _ => None,
        };
        if let Some((dessin, c)) = enseigne {
            let x = (u + if self.usage == Usage::Atelier { 1.55 } else { -1.45 }).clamp(0.7, self.l - 0.7);
            let y = if self.usage == Usage::Taverne { 1.62 } else { 1.70 };
            g.plaque(Vec3::new(x, y + 0.98, 0.26), Vec3::new(0.10, 0.10, 0.52), FER);
            for d in [-0.28, 0.28] { g.plaque(Vec3::new(x + d, y + 0.87, 0.50), Vec3::new(PX, 0.16, 0.02), FER); }
            g.dessin(Vec3::new(x, y, 0.50), (13, 11), |i, j| Some(if i == 0 || j == 0 { rvb(0xa37a4c) } else if i == 12 || j == 10 { rvb(0x4a2f20) } else { rvb(0x6f4a30) }));
            g.motif(Vec3::new(x, y + PY, 0.51), dessin, |k| if k == 'o' { eclairer(rvb(c), 0.70) } else { rvb(c) });
        }
    }
}

const CHOPE: &[&str] = &["..ww.w...", ".wwwwww..", ".oxxxxoo.", ".xxxxx..o", ".xoxox..o", ".xoxoxoo.", ".xoxox...", ".ooooo..."];
const FER_A_CHEVAL: &[&str] = &["..xxxxx..", ".xxooxxx.", ".xo...ox.", ".xx...xx.", ".xo...ox.", ".xx...xx.", ".oxx.xxo."];
const MARTEAU: &[&str] = &[".xxxxxx..", ".xxxxxxx.", ".oooxoo..", "....o....", "....x....", "....x....", "....x....", "....o...."];
const POISSON: &[&str] = &["...xxx...", "x.xxxxxx.", "xxxxxxoxx", ".xxxxxxxx", "xxoxoxxo.", "x..ooo..."];
const GERBE: &[&str] = &[".x.x.x.x.", "x.xxxxx.x", ".xxoxoxx.", "..xxxxx..", "...ooo...", "..xxxxx..", ".xx.x.xx."];

/// Une fenêtre à petits carreaux : linteau, appui, et ses volets ouverts contre le mur.
fn fenetre(g: &mut Glaise, ou: Vec3, (l, h): (i32, i32), bois: Teinte, volet: Option<Teinte>, allumee: bool) {
    let d = l as f32 * PX / 2.0;
    carreaux(g, ou, (l, h), bois, allumee);
    if l > 15 { for s in [-1.0, 1.0] { g.plaque(ou + Vec3::new(s * d / 3.2, h as f32 * PY / 2.0, 0.01), Vec3::new(PX * 1.5, h as f32 * PY, 0.02), bois); } }
    g.plaque(ou + Vec3::new(0.0, -PY / 2.0, 0.05), Vec3::new(2.0 * d + 0.18, PY * 1.4, 0.16), eclairer(bois, 1.7));
    let Some(v) = volet else { return };
    for s in [-1.0, 1.0] {
        g.dessin(ou + Vec3::new(s * (d + 3.0 * PX), 0.0, 0.02), (6, h), |i, j|
            Some(if j == 0 { eclairer(v, 1.35) } else if j == h - 1 || i == 5 { eclairer(v, 0.60) } else if i == 2 || i == 4 { eclairer(v, 0.78) } else if j == 2 || j == h - 4 { eclairer(v, 1.25) } else if i == 0 { eclairer(v, 1.18) } else { v }));
    }
}

/// Une croisée de pierre, avec ses losanges de plomb.
fn croisee(g: &mut Glaise, ou: Vec3, (l, h): (i32, i32), pierre: Teinte, allumee: bool) {
    let v = if allumee { [[0.62, 0.30, 0.09, 3.4], [0.98, 0.62, 0.22, 3.4], [1.0, 0.84, 0.50, 3.4]] } else { [rvb(0x141c30), rvb(0x1d2a44), rvb(0x31486a)] };
    let (mi, mj) = (l / 2, h * 2 / 5);
    g.dessin(ou, (l, h), |i, j| Some(if i < 2 || j < 2 { eclairer(pierre, 1.22) } else if i >= l - 2 || j >= h - 1 { eclairer(pierre, 0.74) } else if i == mi || j == mj { eclairer(pierre, 0.98) } else if (i + j) % 4 == 0 || (i - j).rem_euclid(4) == 0 { v[0] } else if (i * 3 + j) % 7 == 0 { v[2] }
        else { v[1] }));
    g.plaque(ou + Vec3::new(0.0, -PY / 2.0, 0.05), Vec3::new(l as f32 * PX + 0.2, PY * 1.5, 0.16), eclairer(pierre, 1.25));
}

/// Un vitrail en lancette : des bandes de couleur que le plomb sépare.
/// Vu de dehors il s'allume le soir, vu de dedans il a la clarté du jour : `eclat` dit lequel.
pub fn vitrail(g: &mut Glaise, ou: Vec3, (l, h): (i32, i32), pierre: Teinte, graine: i32, eclat: f32) {
    let verres = [[0.78, 0.20, 0.16], [0.22, 0.42, 0.78], [0.92, 0.66, 0.24], [0.20, 0.56, 0.42], [0.52, 0.28, 0.62]].map(|[r, v, b]: [f32; 3]| [r, v, b, eclat]);
    let w = l as f32 / 2.0;
    g.dessin(ou, (l, h), |i, j| {
        let x = i as f32 + 0.5 - w;
        // L'arc brisé : deux cercles qui se croisent.
        let r = if j < l { (x.abs() + w * 0.6).hypot((l - j) as f32 * 1.02) - w * 0.6 } else { x.abs() };
        if r > w { return None; }
        Some(if r > w - 2.0 { eclairer(pierre, if x < 0.0 || j < 5 { 1.18 } else { 0.72 }) } else if j >= h - 1 { eclairer(pierre, 0.7) } else if i == l / 2 || j % 6 == 5 { rvb(0x17141f) }
            else { let c = verres[(sort(graine + (i > l / 2) as i32 * 7, j / 6, 33) * 4.99) as usize]; if (i + j) % 6 == 0 { eclairer(c, 1.3) } else if (i * 2 + j) % 5 == 0 { eclairer(c, 0.76) } else { c } })
    });
}

/// La rose, au-dessus du portail.
pub fn rosace(g: &mut Glaise, ou: Vec3, l: i32, eclat: f32) {
    let verres = [[0.80, 0.22, 0.16], [0.24, 0.44, 0.80], [0.94, 0.70, 0.26]].map(|[r, v, b]: [f32; 3]| [r, v, b, eclat]);
    let w = l as f32 / 2.0;
    g.dessin(ou, (l, l), |i, j| {
        let (x, y) = (i as f32 + 0.5 - w, j as f32 + 0.5 - w);
        let (r, a) = (x.hypot(y), (y.atan2(x) / PI * 6.0 + 12.0) % 1.0);
        if r > w { None } else if r > w - 2.2 { Some(if x + y < 0.0 { rvb(0xb8ab98) } else { rvb(0x746a62) }) } else if r < 2.0 { Some(verres[2]) } else if !(0.16..0.84).contains(&a) || (r - w * 0.52).abs() < 0.7 { Some(rvb(0x17141f)) }
            else { Some(verres[((y.atan2(x) / PI * 6.0 + 12.0) as usize + (r > w * 0.52) as usize) % 3]) }
    });
}

/// Une porte de planches dans son cadre, ferrée ; en arc si le mur est de pierre.
pub fn battant(g: &mut Glaise, ou: Vec3, (l, h): (i32, i32), bois: Teinte, cadre: Teinte, arc: bool) {
    let w = l as f32 / 2.0;
    g.dessin(ou, (l, h), |i, j| {
        let x = i as f32 + 0.5 - w;
        let r = if arc && (j as f32) < w { x.hypot(w - j as f32 - 0.5) } else if j < 2 { w - 1.0 } else { x.abs() };
        if r > w { return None; }
        if r > w - 2.0 { let rang = if arc && (j as f32) < w { (x.atan2(w - j as f32) * w / 4.0).floor() as i32 } else { j / 4 }; return Some(eclairer(cadre, if arc && rang % 2 == 0 { 1.12 } else if x < 0.0 || j == 0 { 1.30 } else { 0.84 })); }
        // Sous le linteau, l'ombre ; puis des planches, deux pentures et un anneau.
        if r > w - 3.0 && (x < 0.0 || j < l / 2) { return Some(eclairer(bois, 0.46)); }
        let double = l > 24;
        let k = if double && x > 0.0 { l - 1 - i } else { i } - 2;
        if (j == h * 3 / 10 || j == h * 3 / 4) && k < l * 3 / if double { 10 } else { 5 } { return Some(rvb(0x767d8e)); }
        if (j == h * 3 / 10 + 1 || j == h * 3 / 4 + 1) && k < l * 3 / if double { 10 } else { 5 } { return Some(rvb(0x2b2a36)); }
        if double && (i == l / 2 || i == l / 2 - 1) { return Some(eclairer(bois, 0.42)); }
        let anneau = if double { l / 2 + 3 } else { l - 5 };
        if i == anneau && (j - h * 11 / 20).abs() <= 1 { return Some(rvb(0xc9a65a)); }
        Some(match k % 4 { 3 => eclairer(bois, 0.62), 0 => eclairer(bois, 1.20), _ => if sort(i / 4, j / 5, 41) > 0.72 { eclairer(bois, 0.88) } else { bois } })
    });
}
/// Un volet plein, à deux battants : la porte du foin.
fn carre(g: &mut Glaise, ou: Vec3, (l, h): (i32, i32), fond: Teinte, cadre: Teinte) {
    g.dessin(ou, (l, h), |i, j| Some(if i < 2 || j < 2 { eclairer(cadre, 1.4) } else if i >= l - 2 || j >= h - 1 { eclairer(cadre, 0.8) } else if i == l / 2 { rvb(0x1d1418) } else if (i - j).rem_euclid(l) == 0 || i + j == l { eclairer(cadre, 1.2) } else if i % 4 == 0 { eclairer(fond, 0.7) }
        else { fond }));
}

/// Une lanterne de fer au bout de sa potence.
fn lanterne(g: &mut Glaise, ou: Vec3) {
    g.plaque(ou + Vec3::new(0.0, 0.52, -0.08), Vec3::new(0.06, 0.06, 0.16), FER);
    g.motif(ou, &[".ff.", "ffff", "fvvf", "vuuv", "vuuv", "ffff"], |c| match c { 'f' => FER, 'u' => [1.0, 0.86, 0.52, 3.95], _ => FLAMME });
}

fn contrefort(g: &mut Glaise, x: f32, h: f32, c: Teinte) {
    g.en(Peau::Taillee).plaque(Vec3::new(x, h / 2.0, 0.12), Vec3::new(0.44, h, 0.24), eclairer(c, 1.06));
    g.plaque(Vec3::new(x, h * 0.28, 0.18), Vec3::new(0.50, h * 0.56, 0.36), eclairer(c, 0.98));
    // Le glacis, qui rejette l'eau.
    g.en(Peau::Unie).quad(Vec3::new(x - 0.24, h, 0.26), Vec3::new(x + 0.24, h, 0.26), Vec3::new(x + 0.24, h + 0.28, 0.0), Vec3::new(x - 0.24, h + 0.28, 0.0), eclairer(c, 1.18));
}

/// Des fleurs à la fenêtre, dans leur caisse. Celles du mois ; l'automne, il n'en reste que le vert.
fn jardiniere(g: &mut Glaise, ou: Vec3, saison: Saison, graine: i32) {
    let (verts, fleurs) = ([rvb(0x3e6a36), rvb(0x5c853f)], saison.fleurs());
    let c = [rvb(0xc4442e), rvb(0xe3a0b4), rvb(0xefe6d0), rvb(0xe9b23f)][(sort(graine, 1, 34) * 3.99) as usize];
    g.boite(ou + Vec3::new(0.0, 0.06, 0.0), Vec3::new(0.86, 0.17, 0.22), rvb(0x7a5236));
    g.dessin(ou + Vec3::new(0.0, 0.10, 0.12), (14, 5), |i, j| {
        let s = sort(graine + i, j, 35);
        if j == 0 && s < 0.55 || j == 1 && s < 0.2 { None } else if fleurs.is_some() && j < 4 && s > 0.62 { Some(if s > 0.80 { c } else { eclairer(c, 0.78) }) } else { Some(verts[(s * 7.0) as usize % 2]) }
    });
}

/// Des simples et des roses trémières au pied du mur.
fn massif(g: &mut Glaise, ou: Vec3, l: i32, saison: Saison, graine: i32) {
    let c = saison.fleurs().map(|f| f[(sort(graine, 2, 36) * 3.99) as usize]);
    let verts = [rvb(0x2b4a2c), rvb(0x41662f), rvb(0x5f8838)];
    g.dessin(ou, (l, 14), |i, j| {
        let haut = 4.0 + 3.0 * sort(graine, i / 4, 37) + if sort(graine, i / 3, 38) > 0.70 { 6.0 * sort(graine, i / 3, 39) } else { 0.0 };
        let y = 13 - j;
        let s = sort(graine + i, j, 40);
        if y as f32 > haut || (y as f32) > haut - 2.0 && s < 0.35 { return None; }
        if let Some(c) = c && y > 2 && s > 0.74 { return Some(if s > 0.87 { c } else { eclairer(c, 0.8) }); }
        Some(avec(verts[if (y as f32) < haut * 0.35 { 0 } else if s > 0.5 { 2 } else { 1 }], 0.97))
    });
}

/// Le lierre : dense au pied, qui s'éclaircit en montant. Rouge à l'automne, nu l'hiver.
pub fn lierre(g: &mut Glaise, ou: Vec3, (l, h): (i32, i32), saison: Saison, graine: i32) {
    let feuilles = match saison.mois { 9 | 10 => [rvb(0x56282a), rvb(0x7e3a30), rvb(0xa35f3c)], _ => [rvb(0x20402c), rvb(0x35602f), rvb(0x578038)] };
    let nu = saison.neige || matches!(saison.mois, 11 | 0 | 1);
    g.dessin(ou, (l, h), |i, j| {
        let y = (h - j) as f32 / h as f32;
        let axe = (l as f32 / 2.0 + 4.0 * (y * 5.0 + sort(graine, 1, 42) * 6.0).sin() - i as f32 - 0.5).abs() / (l as f32 * (0.62 - 0.42 * y));
        let s = super::terre::bruit(i as f32 + graine as f32, j as f32, 3.0) * 0.65 + sort(graine + i, j, 43) * 0.35;
        if axe + s * 0.9 > 1.12 { return None; }
        if nu { return (s > 0.62 || axe < 0.14).then(|| rvb(0x5b4638)); }
        Some(feuilles[if s > 0.60 { 0 } else if s > 0.34 { 1 } else { 2 }])
    });
}

pub fn tonneaux(g: &mut Glaise, ou: Vec3, n: i32, neige: bool) {
    for k in 0..n {
        let p = ou + match k { 0 => Vec3::ZERO, 1 => Vec3::X * 0.62, _ => Vec3::new(0.31, 0.72, -0.02) };
        let c = [rvb(0x8a5f3c), rvb(0x7a5236), rvb(0x946a44)][k as usize % 3];
        g.fut(p, 0.24, 0.29, 0.36, 10, eclairer(c, 0.92)); g.fut(p + Vec3::Y * 0.36, 0.29, 0.24, 0.36, 10, c);
        for y in [0.10, 0.52] { g.fut(p + Vec3::Y * y, 0.285, 0.285, 0.08, 10, FER); }
        g.fut(p + Vec3::Y * 0.70, 0.215, 0.215, 0.03, 10, if neige { rvb(0xd8e2ee) } else { rvb(0xb08658) });
    }
}
pub fn banc(g: &mut Glaise, ou: Vec3, l: f32) {
    g.boite(ou + Vec3::new(0.0, 0.42, 0.0), Vec3::new(l, 0.09, 0.32), rvb(0x9a7048));
    for s in [-1.0, 1.0] { g.boite(ou + Vec3::new(s * (l / 2.0 - 0.18), 0.19, 0.0), Vec3::new(0.10, 0.38, 0.26), rvb(0x5a3d2a)); }
}
/// Le bois de l'hiver, bûche par bûche, sous la fenêtre.
pub fn buches(g: &mut Glaise, ou: Vec3, l: f32, graine: i32, neige: bool) {
    let n = (l / 0.21) as i32;
    g.boite(ou + Vec3::new(0.0, 0.34, -0.08), Vec3::new(l - 0.05, 0.68, 0.26), rvb(0x33221a));
    for r in 0..4 { for k in 0..n - r % 2 {
        let p = ou + Vec3::new(-l / 2.0 + 0.105 + 0.21 * k as f32 + 0.105 * (r % 2) as f32, 0.105 + 0.185 * r as f32, 0.10);
        let s = sort(graine + k, r, 44);
        let v = |a: i32, r: f32, z: f32| { let a = a as f32 / 6.0 * std::f32::consts::TAU; p + Vec3::new(a.cos() * r, a.sin() * r, z) };
        for (r, z, c) in [(0.108, 0.0, eclairer(rvb(0x6b4a32), 0.8 + 0.4 * s)), (0.078, 0.005, eclairer(rvb(0xc49a66), 0.82 + 0.3 * s)), (0.034, 0.01, rvb(0x9a7048))] { for a in 0..6 { g.tri(p + Vec3::Z * z, v(a, r, z), v(a + 1, r, z), c); } }
    } }
    g.boite(ou + Vec3::new(0.0, 0.80, -0.02), Vec3::new(l + 0.1, 0.05, 0.34), if neige { rvb(0xe3ebf3) } else { rvb(0x7a5a40) });
}
/// Un sac de grain, assis, noué au col. Ouvert, son ourlet est roulé et l'on voit l'or qu'il contient.
pub fn sac(g: &mut Glaise, ou: Vec3, c: Teinte, ouvert: bool) {
    let r = Vec2::new(0.28, 0.21);
    let y = |h: f32| ou + Vec3::Y * h;
    g.fut_ovale(ou, r * 0.86, r, 0.20, 10, eclairer(c, 0.80));
    if ouvert {
        g.fut_ovale(y(0.20), r, r * 0.84, 0.20, 10, c);
        g.fut_ovale(y(0.38), r * 0.94, r * 0.94, 0.07, 10, eclairer(c, 1.16));
        g.fut_ovale(y(0.42), r * 0.76, r * 0.40, 0.09, 10, rvb(0xe2b95a));
        return;
    }
    g.fut_ovale(y(0.20), r, r * 0.74, 0.20, 10, c);
    g.fut_ovale(y(0.40), r * 0.74, r * 0.24, 0.12, 10, eclairer(c, 1.06));
    g.fut(y(0.50), 0.085, 0.085, 0.05, 6, rvb(0x54382d));
    g.fut(y(0.54), 0.06, 0.13, 0.10, 6, eclairer(c, 1.12));
}
/// De la toile, jamais deux fois la même.
pub fn jute(n: i32) -> Teinte { eclairer(rvb([0xa08c70, 0x8a7657, 0xb4a084][n.rem_euclid(3) as usize]), 0.94 + 0.12 * sort(n, 2, 85)) }
fn sacs(g: &mut Glaise, ou: Vec3, n: i32) {
    for (k, (x, z)) in [(-0.35, 0.0), (0.33, 0.02), (0.0, 0.26)].into_iter().enumerate() { let k = k as i32; sac(g, ou + Vec3::new(x + 0.06 * (sort(n, k, 84) - 0.5), 0.0, z), jute(n + k), k == 2 && sort(n, 7, 84) > 0.4); }
}
fn planches(g: &mut Glaise, ou: Vec3, l: f32, graine: i32) {
    for r in 0..5 { let s = sort(graine, r, 45); g.boite(ou + Vec3::new((s - 0.5) * 0.16, 0.10 + 0.11 * r as f32, 0.0), Vec3::new(l, 0.09, 0.34), eclairer(rvb(0xb58a5a), 0.80 + 0.30 * s)); }
    for x in [-0.4, 0.4] { g.boite(ou + Vec3::new(x * l, 0.03, 0.02), Vec3::new(0.12, 0.08, 0.36), rvb(0x4d3122)); }
}
fn outils(g: &mut Glaise, ou: Vec3) {
    // Une bêche, une fourche, une faux, appuyées là.
    g.motif(ou + Vec3::X * -0.24, &["b...", "b...", "b...", "b...", "b...", ".b..", ".b..", ".b..", ".b..", ".b..", ".b..", "ffff", "ffff", "gffg", ".ff."], outil);
    g.motif(ou + Vec3::X * 0.14, &["f.f.f", "f.f.f", "f.f.f", "fffff", "..b..", "..b..", "..b..", "..b..", "..b..", "..b..", "..b..", "..b..", "..b..", "..b..", "..b..", "..b..", "..b.."], outil);
}
fn outil(c: char) -> Teinte { match c { 'b' => rvb(0x94683f), 'f' => rvb(0x9aa3b2), _ => rvb(0x565d70) } }
/// Une roue de charrette contre le mur.
fn roue_de_face(g: &mut Glaise, ou: Vec3, r: f32) {
    let n = (2.0 * r / PX) as i32;
    let w = n as f32 / 2.0;
    g.dessin(ou, (n, n), |i, j| {
        let (x, y) = (i as f32 + 0.5 - w, j as f32 + 0.5 - w);
        let d = x.hypot(y);
        let rayon = (y.atan2(x) / PI * 4.0 + 8.0) % 1.0;
        if d > w { None } else if d > w - 1.1 { Some(FER) } else if d > w - 3.0 { Some(if x + y < 0.0 { rvb(0x94683f) } else { rvb(0x5f412b) }) } else if d < 2.0 { Some(rvb(0x5f412b)) } else if rayon.min(1.0 - rayon) * d < 0.75 { Some(rvb(0x7f5a3b)) } else { None }
    });
}
/// Un filet qui sèche, ses flotteurs, deux rames.
fn filet(g: &mut Glaise, ou: Vec3, graine: i32) {
    g.dessin(ou + Vec3::Y * 0.7, (26, 19), |i, j| {
        let creux = ((i as f32 / 26.0 * PI).sin() * 5.0) as i32 + 13;
        if j > creux { None } else if j == 0 { Some(rvb(0x5a3d2a)) } else if j == creux && i % 3 == 0 { Some(rvb(0xc87a3a)) } else if (i + j) % 4 == 0 || (i - j).rem_euclid(4) == 0 { Some(if sort(graine + i, j, 46) > 0.4 { rvb(0xa89878) } else { rvb(0x857860) }) } else { None }
    });
    for x in [-0.95, 0.98] { g.motif(ou + Vec3::new(x, 0.0, 0.05), &[".b.", ".b.", ".b.", ".b.", ".b.", ".b.", ".b.", ".b.", ".b.", ".b.", ".b.", ".b.", ".b.", ".b.", ".b.", "bbb", "bbb", "bbb", "bbb", "bbb", ".b."], |_| rvb(0xa87c4e)); }
}

fn tourelle(g: &mut Glaise, maison: Teinte, toit: Teinte, devant: bool) {
    let (r, h) = (1.55, 7.4);
    g.en(Peau::Moellons).pans(Vec3::ZERO, r + 0.22, r, 0.9, 10, rvb(0x7d7880));
    g.pans(Vec3::Y * 0.9, r, r - 0.05, h - 0.9, 10, rvb(0x959098));
    // L'encorbellement et ses corbeaux.
    g.en(Peau::Taillee).pans(Vec3::Y * (h - 0.75), r, r + 0.24, 0.35, 10, rvb(0x7a757c)); g.pans(Vec3::Y * (h - 0.40), r + 0.24, r + 0.24, 0.55, 10, rvb(0xa39ea4)); g.en(Peau::Unie);
    if devant {
        for (y, l) in [(4.55, true), (2.2, false)] { g.dessin(Vec3::new(0.0, y, r + 0.02), (9, 15), |i, j| {
            let x = i as f32 - 4.0;
            let d = if j < 4 { x.hypot(4.0 - j as f32) } else { x.abs() };
            if d > 4.5 { None } else if d > 3.0 { Some(if x < 0.0 { rvb(0xb0abb0) } else { rvb(0x68636c) }) } else if i == 4 || j == 8 { Some(rvb(0x2b2a36)) } else if l { Some(if (i + j) % 4 == 0 { [1.0, 0.82, 0.46, 3.4] } else { VITRE }) } else { Some(rvb(0x141c30)) }
        }); }
    }
    // L'ardoise du grand toit, et trois rangs vernissés aux couleurs de la maison.
    g.en(Peau::Ardoise).pans(Vec3::Y * (h + 0.12), r + 0.50, r + 0.06, 0.62, 10, toit);
    let (large, haut) = (r + 0.06, 3.7);
    let rang = 0.32 / (large * 0.95).hypot(haut);
    for (de, a, c) in [(0.0, 3.0 * rang, toit), (3.0 * rang, 5.0 * rang, maison), (5.0 * rang, 6.0 * rang, toit), (6.0 * rang, 7.0 * rang, maison), (7.0 * rang, 1.0, toit)] {
        g.pans(Vec3::Y * (h + 0.74 + haut * de), large * (1.0 - de), large * (1.0 - a), haut * (a - de), 10, c);
    }
    g.en(Peau::Unie);
    g.fut(Vec3::Y * (h + 4.2), 0.10, 0.04, 0.45, 6, rvb(0xe0b050));
    g.boite(Vec3::Y * (h + 5.0), Vec3::new(0.07, 1.4, 0.07), FER);
    // La flamme aux couleurs de la maison.
    for k in 0..5 { let a = 0.62 - 0.09 * k as f32; g.boite(Vec3::new(0.16 + 0.25 * k as f32, h + 5.35 - 0.02 * k as f32, 0.0), Vec3::new(0.26, a, 0.05), avec(eclairer(maison, if k % 2 == 0 { 1.05 } else { 0.86 }), 0.96 - 0.05 * k as f32)); }
}

/// Le clocher : une tour carrée, l'étage des cloches, et sa flèche à huit pans.
fn clocher(g: &mut Glaise, faite: f32, e: &Etoffe) {
    let (d, h) = (1.45, faite + 1.3);
    let c = e.mur;
    g.en(Peau::Taillee).boite(Vec3::Y * h / 2.0, Vec3::new(2.0 * d, h, 2.0 * d), eclairer(c, 1.04));
    for (y, k) in [(faite - 2.0, 1.12), (h - 0.1, 1.18)] { g.boite(Vec3::Y * y, Vec3::new(2.0 * d + 0.22, 0.20, 2.0 * d + 0.22), eclairer(c, k)); }
    g.en(Peau::Unie);
    // Deux baies jumelles, et la cloche dans l'ombre.
    for x in [-0.55, 0.55] { g.dessin(Vec3::new(x, h - 2.35, d + 0.02), (12, 24), |i, j| {
        let x = i as f32 + 0.5 - 6.0;
        let r = if j < 6 { x.hypot(6.0 - j as f32) } else { x.abs() };
        if r > 6.0 { None } else if r > 4.6 { Some(eclairer(c, if x < 0.0 || j < 3 { 1.25 } else { 0.72 })) } else if (9..14).contains(&j) && x.abs() < (j - 7) as f32 * 0.7 { Some(if x < 0.0 { rvb(0xd9a441) } else { rvb(0x9a6a2a) }) } else if j > 15 && j % 3 == 0 { Some(rvb(0x5a3d2a)) } else {
            Some(rvb(0x18131d))
        }
    }); }
    let ardoise = eclairer(e.toit, 0.96);
    g.en(Peau::Ardoise).pans(Vec3::Y * h, d * 1.42 + 0.30, d * 1.02, 0.75, 8, ardoise); g.pans(Vec3::Y * (h + 0.75), d * 1.02, 0.0, 4.6, 8, ardoise); g.en(Peau::Unie);
    let or = rvb(0xe6bb58);
    g.boite(Vec3::Y * (h + 5.75), Vec3::new(0.10, 1.15, 0.10), or); g.boite(Vec3::Y * (h + 5.95), Vec3::new(0.62, 0.10, 0.10), or); g.boule(Vec3::Y * (h + 5.25), Vec3::splat(0.13), or);
}
