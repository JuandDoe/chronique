//! Les têtes, peintes sur la même toile que les corps : à onze pixels de large, un visage ne pardonne rien.

use super::{corps::Mise, glaise::*, toile::Toile};
use bevy::prelude::*;
use chronique::{bulle::combat::Armure, modele::*};

const LIN: Teinte = rvb(0xd8cfbb);
const FER: Teinte = rvb(0xa39e9f);
const OR: Teinte = rvb(0xd9a441);
const CUIR: Teinte = rvb(0x5d402c);

/// Le rayon d'une tête, en pixels : celle d'un enfant est à peine plus petite.
pub fn rayon(age: i32) -> f32 { if age < 8 { 4.8 } else if age < 14 { 5.1 } else { 5.5 } }

/// Debout ; étendu, les yeux fermés ; ou au lit, sans rien sur la tête.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Etat { Debout, Etendu, Borde }

/// La tête de quelqu'un, au bout de son cou. L'unité est son rayon.
pub fn peindre(t: &mut Toile, k: &Mise, etat: Etat) {
    let (couche, borde) = (etat != Etat::Debout, etat == Etat::Borde);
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
        // Sous les mailles, on ne les voit pas.
        _ if !borde && (k.garde && k.armure[1] == Armure::Rien || k.armure[1] == Armure::Mailles) => {}
        _ if k.metier == Metier::Pretre && homme || chauve && !casque => calotte(t, 1.08, &|p| p.y < 0.52 && nuque(p, -0.55)),
        _ if homme || enfant && s(3) > 0.5 => calotte(t, 1.12, &|p| p.y > 0.40 + frange(p) || nuque(p, -0.60 - 0.25 * s(4))),
        _ => {
            calotte(t, 1.12, &|p| p.y > 0.46 + frange(p) * 0.6 || p.z < 0.30 && p.y > -0.60);
            match if enfant { 1 } else { k.ans % 4 } {
                // Lâchés dans le dos ; en deux tresses ; en chignon.
                0 | 3 => t.oeuf(v(0.0, -0.62, -0.55), v(1.08, 1.25, 0.66), |p| (p.y > -0.40 || p.z < -0.35 || p.x.abs() > 0.80).then(|| meche(p))),
                1 => for x in [-0.90, 0.90] { for n in 0..4 { t.boule(v(x, -0.45 - 0.36 * n as f32, 0.22), 0.27 - 0.03 * n as f32, if n == 3 { rvb(0xa8453a) } else { eclairer(k.poil, if n % 2 == 0 { 1.0 } else { 0.88 }) }); } },
                _ => t.oeuf(v(0.0, 0.62, -0.92), v(0.46, 0.44, 0.44), |p| Some(if coiffe { LIN } else { meche(p * 2.0) })),
            }
        }
    }
    if k.barbe {
        t.oeuf(v(0.0, -0.10, 0.04), v(1.06, 1.08, 1.06), |p| (p.y < -0.40 && p.z > -0.10 || p.y < -0.10 && p.z > -0.10 && p.x.abs() > 0.74).then(|| meche(p)));
        if vieux || s(5) > 0.6 { t.oeuf(v(0.0, -0.98, 0.52), v(0.56, 0.52, 0.42), |p| Some(meche(p))); }
        t.touches(Vec3::ZERO, v(0.0, -0.36, 1.0), &[(-1, 0), (0, 0), (1, 0)], eclairer(k.poil, 0.92));
    }

    // Ce qu'on a sur la tête.
    let coiffer_de_mailles = |t: &mut Toile| t.oeuf(v(0.0, -0.10, -0.05), v(1.16, 1.24, 1.14), |p| (!(p.z > 0.42 && p.y > -0.62)).then(|| maille_(p)));
    if borde {
        // On dort tête nue.
    } else if k.garde && k.armure[1] == Armure::Rien {
        // Un chapel de fer : des mailles, une cloche, un large bord.
        coiffer_de_mailles(t);
        t.oeuf(v(0.0, 0.26, -0.02), v(1.22, 1.08, 1.24), |p| (p.y > 0.40).then(|| if p.x.abs() < 0.12 { eclairer(FER, 1.14) } else { FER }));
        t.oeuf(v(0.0, 0.44, 0.0), v(1.54, 0.12, 1.54), |_| Some(eclairer(FER, 0.92)));
    } else if k.armure[1] == Armure::Mailles {
        // Un casque pointu, et son nasal.
        coiffer_de_mailles(t);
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
        t.oeuf(v(0.0, 0.46, -0.03), v(1.12, 0.92, 1.14), |p| (p.y > 0.46).then(|| if p.y < 0.72 { [rvb(0x8c3b2e), rvb(0x4d5a3a), rvb(0x5b4436)][(s(6) * 2.99) as usize] } else { c }));
    } else if feutre {
        let c = if k.vielle { [rvb(0x4f6b3c), rvb(0x8c3b2e)][(s(7) * 1.99) as usize] } else { eclairer(k.habit, 0.74) };
        t.oeuf(v(0.0, 0.40, 0.0), v(1.38, 0.17, 1.34), |_| Some(eclairer(c, 0.86)));
        t.oeuf(v(0.10, 0.46, -0.08), v(1.18, 0.86, 1.20), |p| (p.y > 0.42).then(|| if p.y < 0.60 { eclairer(c, 0.70) } else { c }));
        for n in 0..5 { let f = n as f32 / 4.0; t.oeuf(v(0.92 + 0.10 * f, 0.62 + 0.92 * f, -0.10 - 0.66 * f), v(0.13, 0.24, 0.20), |_| Some(if k.vielle { rvb(0xd9a441) } else { LIN })); }
    } else if coiffe {
        // La coiffe de lin des femmes du village.
        t.oeuf(v(0.0, 0.08, -0.08), v(1.22, 1.22, 1.22), |p| (p.y > 0.52 || p.z < 0.28 && p.y > -0.50).then(|| if p.y > 0.40 && p.y < 0.64 && p.z > 0.0 { eclairer(LIN, 0.86) } else { LIN }));
    } else if bonnet {
        // Un bonnet de laine, roulé au bord.
        let c = [rvb(0x7a3a30), rvb(0x3f5a6b), rvb(0x6a6a3a)][(s(8) * 2.99) as usize];
        t.oeuf(v(0.0, 0.16, -0.08), v(1.20, 1.18, 1.20), |p| (p.y > 0.44 - 0.3 * (0.3 - p.z).max(0.0)).then(|| if p.y < 0.66 - 0.3 * (0.3 - p.z).max(0.0) { eclairer(c, 1.18) } else { c }));
    }

    // Les yeux en dernier : deux pixels chacun, fermés quand on est couché. Un peu de rouge aux joues des jeunes.
    let y = if casque { 0.06 } else { 0.02 };
    for x in [-0.42, 0.42] {
        if couche { t.touches(Vec3::ZERO, v(x, y - 0.10, 0.90), &[(0, 0), (if x < 0.0 { -1 } else { 1 }, 0)], eclairer(k.peau, 0.52)); }
        else { t.touches(Vec3::ZERO, v(x, y, 0.90), &[(0, 0), (0, 1)], rvb(0x271a22)); }
        if k.age < 26 || k.femme && !vieux { t.touches(Vec3::ZERO, v(x * 1.48, -0.34, 0.74), &[(0, 0)], meler(k.peau, rvb(0xc05a4c), 0.34)); }
    }
    if !k.barbe { t.touches(Vec3::ZERO, v(0.0, -0.50, 0.90), &[(0, 0)], eclairer(k.peau, 0.70)); }
    if k.balafre { t.touches(Vec3::ZERO, v(0.52, 0.02, 0.84), &[(0, -1), (0, 0), (0, 1), (-1, 2)], rvb(0x9a4038)); }
}
