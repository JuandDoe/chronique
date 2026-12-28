//! Les têtes, peintes au pixel près, une image par côté d'où on les voit : à onze pixels de large, un visage ne pardonne rien.
//!
//! On empile des œufs, et chacun dit sa couleur là où le regard le touche. La lumière y vient toujours d'en haut à gauche, comme sur un dessin ; l'heure qu'il est s'y ajoute après, dans `matiere.wesl`.

use super::{gens::Mise, glaise::*, HAUT, SOL};
use bevy::prelude::*;
use chronique::{bulle::combat::Armure, modele::*};

/// Le côté de la toile, en pixels, et son milieu : au centre d'un pixel, pour que les deux yeux se répondent.
const COTE: i32 = 34;
const MILIEU: f32 = COTE as f32 / 2.0 + 0.5;
/// Debout, une tête se lève un peu vers nous : vue d'aussi haut que le reste, elle n'aurait pas de visage.
const LEVEE: (f32, f32) = (0.31, 0.95);

const LIN: Teinte = rvb(0xd8cfbb);
const FER: Teinte = rvb(0xa39e9f);
const OR: Teinte = rvb(0xd9a441);
const CUIR: Teinte = rvb(0x5d402c);

/// Ce qu'on peint : la teinte de chaque pixel, et de combien il avance vers nous. L'unité est le rayon d'une tête.
struct Toile { p: Vec<Option<(Teinte, f32)>>, r: f32, droite: Vec3, haut: Vec3, nous: Vec3 }

/// Quatre tons par matière : l'ombre tire vers le prune, la clarté vers l'or.
fn ombrer(c: Teinte, k: f32) -> Teinte {
    let t = if k < -0.02 { [0.70, 0.62, 0.72] } else if k < 0.42 { [0.87, 0.82, 0.87] } else if k < 0.88 { [1.0; 3] } else { [1.10, 1.08, 1.02] };
    [c[0] * t[0], c[1] * t[1], c[2] * t[2], c[3]]
}

impl Toile {
    fn neuve(vers: Quat, r: f32, couche: bool) -> Toile {
        let ((s, h), i) = (if couche { (SOL, HAUT) } else { LEVEE }, vers.inverse());
        Toile { p: vec![None; (COTE * COTE) as usize], r, droite: i * Vec3::X, haut: i * Vec3::new(0.0, h, -s), nous: i * Vec3::new(0.0, s, h) }
    }
    /// Un œuf : son milieu, ses rayons, et sa couleur en chaque point. Rien : on voit ce qui est derrière.
    fn oeuf(&mut self, m: Vec3, r: Vec3, ton: impl Fn(Vec3) -> Option<Teinte>) {
        for j in 0..COTE { for i in 0..COTE {
            let (u, v) = ((i as f32 + 0.5 - MILIEU) / self.r, (MILIEU - j as f32 - 0.5) / self.r);
            let (o, d) = ((self.droite * u + self.haut * v - m) / r, self.nous / r);
            let (a, b, c) = (d.length_squared(), o.dot(d), o.length_squared() - 1.0);
            let q = b * b - a * c;
            if q < 0.0 { continue; }
            let t = (q.sqrt() - b) / a;
            let k = (j * COTE + i) as usize;
            if self.p[k].is_some_and(|p| p.1 >= t) { continue; }
            let p = o + d * t;
            let Some(c) = ton(p * r + m) else { continue };
            let n = (p / r).normalize();
            self.p[k] = Some((ombrer(c, n.dot(self.droite * -0.50 + self.haut * 0.62 + self.nous * 0.60)), t));
        } }
    }
    fn boule(&mut self, m: Vec3, r: f32, c: Teinte) { self.oeuf(m, Vec3::splat(r), |_| Some(c)); }
    /// Quelques pixels posés sur la peau, si on les voit d'ici et que rien ne les couvre. `x` et `y` se comptent en pixels depuis ce point.
    fn trait_(&mut self, m: Vec3, pixels: &[(i32, i32)], c: Teinte) {
        if m.normalize().dot(self.nous) < 0.22 { return; }
        let (i, j) = ((MILIEU + m.dot(self.droite) * self.r).floor() as i32, (MILIEU - m.dot(self.haut) * self.r).floor() as i32);
        for (x, y) in pixels { let k = ((j + y) * COTE + i + x) as usize; if let Some(Some(p)) = self.p.get_mut(k) && p.1 < m.dot(self.nous) + 0.16 { p.0 = c; } }
    }
    /// Les pixels, posés debout face à nous, chacun à sa profondeur.
    fn maille(self) -> Mesh {
        let mut g = Glaise::default();
        g.en(Peau::Peinte);
        let (haut, nous) = (Vec3::new(0.0, HAUT, -SOL), Vec3::new(0.0, SOL, HAUT));
        for j in 0..COTE { let mut i = 0; while i < COTE {
            let k = (j * COTE) as usize;
            let (debut, premier) = (i, self.p[k + i as usize]);
            let mut loin = premier.map_or(0.0, |p| p.1);
            while i < COTE && self.p[k + i as usize].map(|p| p.0) == premier.map(|p| p.0) { loin = self.p[k + i as usize].map_or(loin, |p| p.1.max(loin)); i += 1; }
            let Some((c, _)) = premier else { continue };
            let v = |x: i32, y: i32| (Vec3::X * (x as f32 - MILIEU) + haut * (MILIEU - y as f32) + nous * loin * self.r) * PX;
            g.quad(v(debut, j + 1), v(i, j + 1), v(i, j), v(debut, j), c);
        } }
        g.maille()
    }
}

/// Debout ; étendu, les yeux fermés ; ou au lit, sans rien sur la tête.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Etat { Debout, Etendu, Borde }

/// La tête de quelqu'un, tournée ainsi.
pub fn peindre(k: &Mise, vers: Quat, etat: Etat) -> Mesh {
    let (couche, borde) = (etat != Etat::Debout, etat == Etat::Borde);
    let mut t = Toile::neuve(vers, if k.age < 8 { 4.8 } else if k.age < 14 { 5.1 } else { 5.5 }, couche);
    let s = |n: i32| sort(k.ans, n, 91);
    let v = Vec3::new;
    let (homme, enfant, vieux) = (!k.femme, k.age < 14, k.age > 58);
    // Des mèches, une par quartier : quelques-unes plus sombres, quelques-unes plus claires.
    let meche = |p: Vec3| { let s = sort((p.x.atan2(p.z) * 5.5).floor() as i32, k.ans, 92); eclairer(k.poil, if s < 0.28 { 0.86 } else if s > 0.80 { 1.12 } else { 1.0 }) };
    let frange = |p: Vec3| 0.10 * ((p.x * 7.0 + k.ans as f32).sin() + 0.6 * (p.x * 13.0).sin()) + (s(1) - 0.5) * 0.34 * p.x;

    let maille_ = |p: Vec3| if ((p.y * 6.5).floor() as i32 + (p.x.atan2(p.z) * 6.0).floor() as i32) & 1 == 0 { rvb(0x7d7a82) } else { rvb(0x676570) };
    let casque = !borde && (k.armure[1] != Armure::Rien || k.garde);
    let village = !borde && !casque && !k.pelerin && !k.noble && !enfant;
    // Le chapeau de paille est pour l'été ; l'hiver, tout le monde a son bonnet.
    let paille = village && !k.hiver && !k.vielle && homme && k.metier == Metier::Paysan && k.ans % 3 != 0;
    let bonnet = village && homme && (k.hiver && k.metier == Metier::Paysan || k.metier == Metier::Artisan && (k.hiver || k.ans % 3 == 1));
    let feutre = village && (k.metier == Metier::Marchand && homme || k.vielle);
    let coiffe = village && k.femme && k.ans % 2 == 0 && k.metier != Metier::Pretre && !feutre;
    let couvert = paille || feutre || casque && k.garde;

    // La peau, le nez, les oreilles. Sous un bord de chapeau, le front est à l'ombre.
    let peau = |p: Vec3| Some(if couvert && p.y > 0.12 { eclairer(k.peau, 0.80) } else if p.y < -0.72 { eclairer(k.peau, 0.90) } else { k.peau });
    t.oeuf(Vec3::ZERO, v(0.98, 1.04, 0.98), peau);
    t.oeuf(v(0.0, -0.12, 0.98), v(0.15, 0.17, 0.17), |_| Some(eclairer(k.peau, 1.02)));
    for x in [-1.0, 1.0] { t.oeuf(v(x * 0.98, -0.08, -0.04), v(0.14, 0.24, 0.20), |_| Some(eclairer(k.peau, 0.94))); }

    // Les cheveux.
    let calotte = |t: &mut Toile, r: f32, la: &dyn Fn(Vec3) -> bool| t.oeuf(v(0.0, 0.05, -0.05), v(r, r * 1.04, r * 1.02), |p| la(p).then(|| meche(p)));
    let nuque = |p: Vec3, bas: f32| p.z < 0.12 && p.y > -0.18 || p.z < -0.20 && p.y > bas;
    let chauve = homme && !enfant && (vieux && s(2) > 0.45 || s(2) > 0.90);
    match () {
        _ if k.metier == Metier::Pretre && homme || chauve && !casque => calotte(&mut t, 1.08, &|p| p.y < 0.52 && nuque(p, -0.55)),
        _ if homme || enfant && s(3) > 0.5 => calotte(&mut t, 1.12, &|p| p.y > 0.40 + frange(p) || nuque(p, -0.60 - 0.25 * s(4))),
        _ => {
            calotte(&mut t, 1.12, &|p| p.y > 0.46 + frange(p) * 0.6 || p.z < 0.30 && p.y > -0.60);
            match if enfant { 1 } else { k.ans % 4 } {
                // Lâchés dans le dos ; en deux tresses ; en chignon.
                0 | 3 => t.oeuf(v(0.0, -0.62, -0.42), v(1.10, 1.28, 0.74), |p| Some(meche(p))),
                1 => for x in [-0.90, 0.90] { for n in 0..4 { t.boule(v(x, -0.45 - 0.36 * n as f32, 0.22), 0.27 - 0.03 * n as f32, if n == 3 { rvb(0xa8453a) } else { eclairer(k.poil, if n % 2 == 0 { 1.0 } else { 0.88 }) }); } },
                _ => t.oeuf(v(0.0, 0.62, -0.92), v(0.46, 0.44, 0.44), |p| Some(if coiffe { LIN } else { meche(p * 2.0) })),
            }
        }
    }
    if k.barbe {
        t.oeuf(v(0.0, -0.10, 0.04), v(1.06, 1.08, 1.06), |p| (p.y < -0.40 && p.z > -0.10 || p.y < -0.10 && p.z > -0.10 && p.x.abs() > 0.74).then(|| meche(p)));
        if vieux || s(5) > 0.6 { t.oeuf(v(0.0, -0.98, 0.52), v(0.56, 0.52, 0.42), |p| Some(meche(p))); }
        t.trait_(v(0.0, -0.36, 1.0), &[(-1, 0), (0, 0), (1, 0)], eclairer(k.poil, 0.92));
    }

    // Ce qu'on a sur la tête.
    let coiffer_de_mailles = |t: &mut Toile| t.oeuf(v(0.0, -0.10, -0.05), v(1.16, 1.24, 1.14), |p| (!(p.z > 0.42 && p.y > -0.62)).then(|| maille_(p)));
    if borde {
        // On dort tête nue.
    } else if k.garde && k.armure[1] == Armure::Rien {
        // Un chapel de fer : des mailles, une cloche, un large bord.
        coiffer_de_mailles(&mut t);
        t.oeuf(v(0.0, 0.22, 0.0), v(1.12, 1.02, 1.12), |p| (p.y > 0.26).then(|| if p.x.abs() < 0.12 { eclairer(FER, 1.14) } else { FER }));
        t.oeuf(v(0.0, 0.28, 0.0), v(1.48, 0.11, 1.48), |_| Some(eclairer(FER, 0.92)));
    } else if k.armure[1] == Armure::Mailles {
        // Un casque pointu, et son nasal.
        coiffer_de_mailles(&mut t);
        t.oeuf(v(0.0, 0.24, 0.0), v(1.16, 1.20, 1.16), |p| (p.y > 0.20 || p.z > 0.86 && p.x.abs() < 0.14 && p.y > -0.30).then(|| if p.y < 0.36 { eclairer(FER, 0.74) } else if p.x.abs() < 0.10 { eclairer(FER, 1.14) } else { FER }));
    } else if k.armure[1] == Armure::Cuir {
        t.oeuf(v(0.0, 0.10, -0.03), v(1.15, 1.12, 1.15), |p| (p.y > 0.32 || p.z < 0.25 && p.y > -0.55).then(|| if p.x.abs() < 0.09 || (p.y - 0.40).abs() < 0.09 { eclairer(CUIR, 0.76) } else { CUIR }));
    } else if k.pelerin {
        // Le capuchon, sa pointe, et l'ombre qu'il y a dedans.
        let bure = rvb(0x5a4c40);
        t.oeuf(v(0.0, 0.05, -0.06), v(1.13, 1.16, 1.12), |p| (p.y > 0.42 || p.z < 0.40).then(|| rvb(0x2a2024)));
        t.oeuf(v(0.0, 0.02, -0.14), v(1.32, 1.36, 1.26), |p| (!(p.z > 0.44 && p.y < 0.72 && p.x.abs() < 0.94)).then(|| if p.z > 0.28 && p.y < 0.86 { eclairer(bure, 1.12) } else { bure }));
        t.oeuf(v(0.0, 0.56, -1.10), v(0.42, 0.40, 0.55), |_| Some(bure));
    } else if k.noble {
        if k.femme { t.oeuf(v(0.0, -0.40, -0.30), v(1.24, 1.62, 1.00), |p| (p.z < 0.18).then(|| if (p.x.atan2(p.z) * 4.0).floor() as i32 & 1 == 0 { LIN } else { eclairer(LIN, 0.90) })); }
        t.oeuf(v(0.0, 0.05, -0.03), v(1.17, 1.20, 1.18), |p| (0.44..0.64).contains(&p.y).then(|| if p.z > 1.0 && p.x.abs() < 0.20 { rvb(0xb8322e) } else { OR }));
        for n in 0..6 { let a = n as f32 / 6.0 * std::f32::consts::TAU; t.boule(v(a.sin() * 0.94, 0.80, a.cos() * 0.94 - 0.03), 0.17, OR); }
    } else if paille {
        let c = rvb(0xc9a355);
        t.oeuf(v(0.0, 0.42, 0.0), v(1.72, 0.12, 1.66), |p| Some(if ((p.x.hypot(p.z) * 5.0).floor() as i32) & 1 == 0 { c } else { eclairer(c, 0.88) }));
        t.oeuf(v(0.0, 0.52, -0.02), v(1.02, 0.86, 1.02), |p| (p.y > 0.46).then(|| if p.y < 0.72 { [rvb(0x8c3b2e), rvb(0x4d5a3a), rvb(0x5b4436)][(s(6) * 2.99) as usize] } else { c }));
    } else if feutre {
        let c = if k.vielle { [rvb(0x4f6b3c), rvb(0x8c3b2e)][(s(7) * 1.99) as usize] } else { eclairer(k.habit, 0.74) };
        t.oeuf(v(0.0, 0.40, 0.0), v(1.38, 0.17, 1.34), |_| Some(eclairer(c, 0.86)));
        t.oeuf(v(0.12, 0.54, -0.10), v(1.02, 0.74, 1.04), |p| (p.y > 0.42).then(|| if p.y < 0.60 { eclairer(c, 0.70) } else { c }));
        for n in 0..5 { let f = n as f32 / 4.0; t.oeuf(v(0.92 + 0.10 * f, 0.62 + 0.92 * f, -0.10 - 0.66 * f), v(0.13, 0.24, 0.20), |_| Some(if k.vielle { rvb(0xd9a441) } else { LIN })); }
    } else if coiffe {
        // La coiffe de lin des femmes du village.
        t.oeuf(v(0.0, 0.06, -0.10), v(1.18, 1.16, 1.14), |p| (p.y > 0.52 || p.z < 0.28 && p.y > -0.50).then(|| if p.y > 0.40 && p.y < 0.64 && p.z > 0.0 { eclairer(LIN, 0.86) } else { LIN }));
    } else if bonnet {
        // Un bonnet de laine, roulé au bord.
        let c = [rvb(0x7a3a30), rvb(0x3f5a6b), rvb(0x6a6a3a)][(s(8) * 2.99) as usize];
        t.oeuf(v(0.0, 0.20, -0.08), v(1.12, 1.10, 1.12), |p| (p.y > 0.44 - 0.3 * (0.3 - p.z).max(0.0)).then(|| if p.y < 0.66 - 0.3 * (0.3 - p.z).max(0.0) { eclairer(c, 1.18) } else { c }));
    }

    // Les yeux en dernier : deux pixels chacun, fermés quand on est couché. Un peu de rouge aux joues des jeunes.
    let y = if casque { 0.06 } else { 0.02 };
    for x in [-0.42, 0.42] {
        if couche { t.trait_(v(x, y - 0.10, 0.90), &[(0, 0), (if x < 0.0 { -1 } else { 1 }, 0)], eclairer(k.peau, 0.52)); }
        else { t.trait_(v(x, y, 0.90), &[(0, 0), (0, 1)], rvb(0x271a22)); }
        if k.age < 26 || k.femme && !vieux { t.trait_(v(x * 1.48, -0.34, 0.74), &[(0, 0)], meler(k.peau, rvb(0xc05a4c), 0.34)); }
    }
    if !k.barbe { t.trait_(v(0.0, -0.50, 0.90), &[(0, 0)], eclairer(k.peau, 0.70)); }
    if k.balafre { t.trait_(v(0.52, 0.02, 0.84), &[(0, -1), (0, 0), (0, 1), (-1, 2)], rvb(0x9a4038)); }
    t.maille()
}
