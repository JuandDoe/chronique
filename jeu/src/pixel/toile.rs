//! La toile : ce qui vit, peint au pixel près sous l'angle d'où on le voit. À vingt pixels de large, un corps ne pardonne rien : il faut choisir chacun.
//!
//! On empile des œufs, des fûts et des traits ; chacun dit sa couleur là où le regard le touche. La lumière vient toujours d'en haut à gauche, comme sur un dessin ; l'heure qu'il est s'y ajoute après, dans `matiere.wesl`.
//! L'unité est le pixel. Le modèle a les pieds à l'origine, `y` monte, et `z` va devant lui.

use super::{glaise::*, HAUT, SOL};
use bevy::{math::{Affine3A, Vec3A}, prelude::*};
use std::ops::Range;

/// D'où l'on peint ce qui est debout : d'un peu moins haut que le reste, sans quoi l'on ne verrait que des épaules.
pub const DEBOUT: (f32, f32) = (0.45, 0.893);
/// Et ce qui est couché, comme le sol.
pub const COUCHE: (f32, f32) = (SOL, HAUT);

/// Ce que l'opacité d'une teinte dit à la toile : du métal, qui luit ; ou un aplat, que rien n'ombre.
pub const METAL: f32 = 2.0;
pub const PLAT: f32 = 0.0;
/// Le jour, dans le plan de l'image : d'en haut, de gauche, et de notre côté.
const JOUR: Vec3 = Vec3::new(-0.501, 0.621, 0.602);

/// Quatre tons par matière : l'ombre tire vers le prune, la clarté vers l'or.
fn ombrer(c: Teinte, k: f32) -> Teinte {
    let t = if c[3] == PLAT { [1.0; 3] } else if c[3] == METAL {
        if k < 0.02 { [0.50, 0.48, 0.60] } else if k < 0.42 { [0.76, 0.76, 0.84] } else if k < 0.84 { [1.0; 3] } else if k < 0.96 { [1.20, 1.19, 1.16] } else { [1.45, 1.42, 1.32] }
    } else if k < -0.12 { [0.52, 0.42, 0.56] } else if k < 0.34 { [0.75, 0.66, 0.76] } else if k < 0.86 { [1.0; 3] } else { [1.17, 1.13, 1.02] };
    [c[0] * t[0], c[1] * t[1], c[2] * t[2], 1.0]
}

/// Un pixel peint : sa teinte, de combien il avance vers nous, où il regarde, de quel morceau il est, et s'il a été posé exprès.
#[derive(Clone, Copy)]
struct Grain { c: Teinte, loin: f32, n: Vec3, qui: u8, voulu: bool }

pub struct Toile { l: i32, h: i32, pied: Vec2, haut: Vec3, nous: Vec3, os: Affine3A, qui: u8, p: Vec<Option<Grain>> }

impl Toile {
    /// `pied` : sur quel pixel se pose le modèle. Le demi-pixel en travers fait que les deux yeux se répondent.
    pub fn neuve((l, h): (i32, i32), pied: (i32, i32), (s, c): (f32, f32), tour: Quat) -> Toile {
        Toile { l, h, pied: Vec2::new(pied.0 as f32 + 0.5, pied.1 as f32), haut: Vec3::new(0.0, c, -s), nous: Vec3::new(0.0, s, c), os: Affine3A::from_quat(tour), qui: 0, p: vec![None; (l * h) as usize] }
    }
    /// Ce qui suit est un autre morceau : un trait d'ombre le sépare de ce qu'il couvre.
    pub fn part(&mut self, qui: u8) -> &mut Self { self.qui = qui; self }
    /// Ce qui suit pend à cet os : une hanche, un coude, un cou.
    pub fn sous<R>(&mut self, ou: Vec3, tour: Quat, f: impl FnOnce(&mut Toile) -> R) -> R { self.dans(Affine3A::from_rotation_translation(tour, ou), f) }
    pub fn dans<R>(&mut self, os: Affine3A, f: impl FnOnce(&mut Toile) -> R) -> R { let avant = self.os; self.os = avant * os; let r = f(self); self.os = avant; r }
    /// Penche ce qui suit vers nous, d'où qu'on le voie : un visage se lève un peu, ou il n'en serait pas un.
    pub fn lever<R>(&mut self, ou: Vec3, angle: f32, f: impl FnOnce(&mut Toile) -> R) -> R {
        let (avant, la) = (self.os, self.os.transform_point3(ou));
        self.os = Affine3A::from_translation(la) * Affine3A::from_rotation_x(angle) * Affine3A::from_mat3(avant.matrix3.into());
        let r = f(self);
        self.os = avant;
        r
    }

    fn cases(&self, bas: Vec2, haut: Vec2) -> (Range<i32>, Range<i32>) {
        let borne = |v: f32, n: i32| (v as i32).clamp(0, n);
        (borne((bas.x + self.pied.x).floor(), self.l)..borne((haut.x + self.pied.x).ceil() + 1.0, self.l), borne((self.pied.y - haut.y).floor(), self.h)..borne((self.pied.y - bas.y).ceil() + 1.0, self.h))
    }
    /// Le regard qui passe par ce pixel, dans le repère de l'os.
    fn regard(&self, inv: &Affine3A, i: i32, j: i32) -> (Vec3, Vec3) {
        (inv.transform_point3(Vec3::X * (i as f32 + 0.5 - self.pied.x) + self.haut * (self.pied.y - j as f32 - 0.5)), inv.transform_vector3(self.nous))
    }
    fn poser(&mut self, inv: &Affine3A, i: i32, j: i32, loin: f32, n: Vec3, c: Teinte) {
        let k = (j * self.l + i) as usize;
        if self.p[k].is_some_and(|g| g.loin >= loin) { return; }
        let n = Vec3::from(inv.matrix3.transpose() * Vec3A::from(n)).normalize_or(self.nous);
        let n = Vec3::new(n.x, n.dot(self.haut), n.dot(self.nous));
        self.p[k] = Some(Grain { c: ombrer(c, n.dot(JOUR)), loin, n, qui: self.qui, voulu: false });
    }

    /// Un œuf : son milieu, ses rayons, et sa couleur en chaque point. Rien : on voit ce qui est derrière.
    pub fn oeuf(&mut self, m: Vec3, r: Vec3, ton: impl Fn(Vec3) -> Option<Teinte>) {
        let (inv, mt) = (self.os.inverse(), self.os.matrix3.transpose());
        let large = |axe: Vec3| (Vec3::from(mt * Vec3A::from(axe)) * r).length();
        let c = self.os.transform_point3(m);
        let (c, e) = (Vec2::new(c.x, c.dot(self.haut)), Vec2::new(large(Vec3::X), large(self.haut)));
        let (colonnes, rangs) = self.cases(c - e, c + e);
        for j in rangs { for i in colonnes.clone() {
            let (o, d) = self.regard(&inv, i, j);
            let (o, d) = ((o - m) / r, d / r);
            let (a, b, c) = (d.length_squared(), o.dot(d), o.length_squared() - 1.0);
            let q = b * b - a * c;
            if q < 0.0 { continue; }
            let t = (q.sqrt() - b) / a;
            let p = o + d * t;
            if let Some(c) = ton(p * r + m) { self.poser(&inv, i, j, t, p / r, c); }
        } }
    }
    pub fn boule(&mut self, m: Vec3, r: f32, c: Teinte) { self.oeuf(m, Vec3::splat(r), |_| Some(c)); }
    /// Un fût debout sur `bas`, de tel rayon au pied et tel autre en haut, aplati d'avant en arrière : un buste, une jupe.
    pub fn fut(&mut self, bas: Vec3, (r0, r1): (f32, f32), plat: f32, h: f32, ton: impl Fn(Vec3) -> Option<Teinte>) {
        let (inv, mt) = (self.os.inverse(), self.os.matrix3.transpose());
        let etendue = |axe: Vec3, r: f32| { let a = Vec3::from(mt * Vec3A::from(axe)); r * Vec2::new(a.x, a.z * plat).length() };
        let (mut coin, mut autre) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for (p, r) in [(bas, r0), (bas + Vec3::Y * h, r1)] {
            let p = self.os.transform_point3(p);
            let (c, e) = (Vec2::new(p.x, p.dot(self.haut)), Vec2::new(etendue(Vec3::X, r), etendue(self.haut, r)));
            (coin, autre) = (coin.min(c - e), autre.max(c + e));
        }
        let s = (r1 - r0) / h;
        let mince = Vec3::new(1.0, 1.0, 1.0 / plat);
        let (colonnes, rangs) = self.cases(coin, autre);
        for j in rangs { for i in colonnes.clone() {
            let (o, d) = self.regard(&inv, i, j);
            let (o, d) = ((o - bas) * mince, d * mince);
            let (r, dr) = (r0 + s * o.y, s * d.y);
            let (a, b, c) = (d.x * d.x + d.z * d.z - dr * dr, o.x * d.x + o.z * d.z - r * dr, o.x * o.x + o.z * o.z - r * r);
            let mut vus = [None; 4];
            let q = b * b - a * c;
            if q >= 0.0 && a.abs() > 1e-6 {
                for (n, t) in [(-b + q.sqrt()) / a, (-b - q.sqrt()) / a].into_iter().enumerate() { let p = o + d * t; if (0.0..=h).contains(&p.y) && r + dr * t > 0.0 { vus[n] = Some((t, p, Vec3::new(p.x, -s * (r + dr * t), p.z / plat))); } }
            }
            if d.y.abs() > 1e-6 { for (n, (y, r, m)) in [(h, r1, Vec3::Y), (0.0, r0, Vec3::NEG_Y)].into_iter().enumerate() { let t = (y - o.y) / d.y; let p = o + d * t; if p.x * p.x + p.z * p.z <= r * r { vus[2 + n] = Some((t, p, m)); } } }
            vus.sort_by(|a, b| b.map_or(f32::MIN, |x| x.0).total_cmp(&a.map_or(f32::MIN, |x| x.0)));
            // Un pan qui s'ouvre laisse voir l'autre bord.
            for (t, p, n) in vus.into_iter().flatten() { if let Some(c) = ton(p / mince + bas) { self.poser(&inv, i, j, t, n, c); break; } }
        } }
    }
    /// Un membre, d'une articulation à l'autre. La teinte se donne le long, de zéro à un.
    pub fn membre(&mut self, a: Vec3, b: Vec3, (ra, rb): (f32, f32), ton: impl Fn(f32) -> Teinte) {
        let l = (b - a).length().max(0.01);
        self.sous(a, Quat::from_rotation_arc(Vec3::Y, (b - a) / l), |t| {
            t.fut(Vec3::ZERO, (ra, rb), 1.0, l, |p| Some(ton(p.y / l)));
            t.boule(Vec3::ZERO, ra, ton(0.0));
            t.boule(Vec3::Y * l, rb, ton(1.0));
        });
    }

    /// Où tombe ce point sur la toile, et de combien il avance.
    fn vu(&self, p: Vec3) -> Vec3 { let p = self.os.transform_point3(p); Vec3::new(p.x + self.pied.x, self.pied.y - p.dot(self.haut), p.dot(self.nous)) }
    fn forcer(&mut self, i: i32, j: i32, loin: f32, c: Teinte) {
        if !(0..self.l).contains(&i) || !(0..self.h).contains(&j) { return; }
        let k = (j * self.l + i) as usize;
        if self.p[k].is_none_or(|g| g.loin < loin) { self.p[k] = Some(Grain { c: [c[0], c[1], c[2], 1.0], loin, n: Vec3::Z, qui: self.qui, voulu: true }); }
    }
    /// Un trait d'un point à l'autre, sans escalier double : un ton par pixel d'épaisseur, le plus clair d'abord. Une hampe, une lame, une corde.
    pub fn ligne(&mut self, a: Vec3, b: Vec3, tons: &[Teinte]) {
        let (a, b) = (self.vu(a), self.vu(b));
        let d = (b - a).truncate().abs();
        let n = d.max_element().round().max(1.0);
        for k in 0..=n as i32 {
            let p = a.lerp(b, k as f32 / n);
            for (m, c) in tons.iter().enumerate() { let m = m as i32 - (tons.len() as i32 - 1) / 2; let (x, y) = if d.y >= d.x { (m, 0) } else { (0, m) }; self.forcer(p.x.floor() as i32 + x, p.y.floor() as i32 + y, p.z, *c); }
        }
    }
    /// Quelques pixels posés sur ce qui est peint, comptés depuis ce point : un œil, une boucle, une bouche. `ou` doit nous faire face, vu de `coeur`, et rien ne doit le couvrir.
    pub fn touches(&mut self, coeur: Vec3, ou: Vec3, pixels: &[(i32, i32)], c: Teinte) {
        let vers = self.os.transform_vector3(ou - coeur).normalize_or_zero();
        if vers.dot(self.nous) < 0.20 { return; }
        let v = self.vu(ou);
        for (x, y) in pixels {
            let (i, j) = (v.x.floor() as i32 + x, v.y.floor() as i32 + y);
            if !(0..self.l).contains(&i) || !(0..self.h).contains(&j) { continue; }
            if let Some(g) = &mut self.p[(j * self.l + i) as usize] && g.loin < v.z + 1.0 { (g.c, g.voulu) = ([c[0], c[1], c[2], 1.0], true); }
        }
    }

    /// Le dernier passage : on retire les pixels perdus au milieu d'un aplat, puis on glisse un trait d'ombre là où un morceau passe devant un autre.
    pub fn finir(&mut self) {
        let (l, h) = (self.l, self.h);
        let la = |p: &[Option<Grain>], i: i32, j: i32| if (0..l).contains(&i) && (0..h).contains(&j) { p[(j * l + i) as usize] } else { None };
        let avant = self.p.clone();
        for j in 0..h { for i in 0..l {
            let Some(g) = la(&avant, i, j) else { continue };
            if g.voulu { continue; }
            let voisins: Vec<Teinte> = [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().filter_map(|(x, y)| la(&avant, i + x, j + y).filter(|v| v.qui == g.qui && !v.voulu).map(|v| v.c)).collect();
            if voisins.contains(&g.c) { continue; }
            if let Some(c) = voisins.iter().find(|c| voisins.iter().filter(|d| d == c).count() >= 3) { self.p[(j * l + i) as usize].as_mut().unwrap().c = *c; }
        } }
        let avant = self.p.clone();
        for j in 0..h { for i in 0..l {
            let Some(g) = la(&avant, i, j) else { continue };
            let couvert = |x: i32, y: i32, ecart: f32| la(&avant, i + x, j + y).is_some_and(|v| v.qui != g.qui && v.loin > g.loin + ecart);
            if couvert(-1, 0, 0.7) || couvert(1, 0, 0.7) || couvert(0, -1, 0.5) { let c = &mut self.p[(j * l + i) as usize].as_mut().unwrap().c; *c = [c[0] * 0.56, c[1] * 0.46, c[2] * 0.58, 1.0]; }
        } }
    }

    /// Les pixels, posés debout face à nous, chacun à sa profondeur. Leur normale dit de quel côté ils prendront la lumière.
    pub fn etaler(&self, g: &mut Glaise) {
        g.en(Peau::Peinte);
        let (haut, nous) = (Vec3::new(0.0, HAUT, -SOL), Vec3::new(0.0, SOL, HAUT));
        // Peints d'un peu moins haut qu'ils ne sont vus, ils gardent leur vraie profondeur dans le monde.
        let loin = |i: i32, j: i32, t: f32| { let p = Vec3::X * (i as f32 + 0.5 - self.pied.x) + self.haut * (self.pied.y - j as f32 - 0.5) + self.nous * t; p.dot(nous) };
        // Neuf côtés suffisent à dire d'où vient le jour.
        let cote = |n: Vec3| ((n.x * 1.49).round(), (n.y * 1.49).round());
        for j in 0..self.h { let mut i = 0; while i < self.l {
            let k = (j * self.l) as usize;
            let (debut, Some(premier)) = (i, self.p[k + i as usize]) else { i += 1; continue };
            let mut t = f32::MIN;
            while i < self.l && let Some(g) = self.p[k + i as usize] && g.c == premier.c && cote(g.n) == cote(premier.n) { t = t.max(loin(i, j, g.loin)); i += 1; }
            let v = |x: i32, y: i32| (Vec3::X * (x as f32 - self.pied.x) + haut * (self.pied.y - y as f32) + nous * t) * PX;
            let (x, y) = cote(premier.n);
            let n = (Vec3::X * x * 0.7 + haut * y * 0.7 + nous).normalize();
            let c = [premier.c; 3];
            g.feuille(v(debut, j + 1), v(i, j + 1), v(i, j), n, c);
            g.feuille(v(debut, j + 1), v(i, j), v(debut, j), n, c);
        } }
        g.en(Peau::Unie);
    }
    pub fn maille(&self) -> Mesh { let mut g = Glaise::default(); self.etaler(&mut g); g.maille() }

    /// Les pixels tels quels, sans l'heure qu'il est.
    pub fn pixels(&self) -> (i32, i32, Vec<Option<[u8; 3]>>) { (self.l, self.h, self.p.iter().map(|g| g.map(|g| [0, 1, 2].map(|k| (g.c[k].clamp(0.0, 1.0) * 255.0) as u8))).collect()) }
}
