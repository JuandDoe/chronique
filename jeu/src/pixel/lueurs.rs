//! Les lampes qui ne bougent pas, cuites d'avance dans une petite carte du lieu : leur clarté s'arrête aux murs, et ne coûte plus rien ensuite.
//!
//! Quatre nombres par point. Dehors : les lanternes, les fenêtres, ce qui manque de ciel au pied des murs, rien.
//! Dedans : le jour qui entre par les fenêtres, rien, zéro (c'est à cela que `matiere.wesl` reconnaît une pièce), le foyer.

use super::{batiments, par_points};
use bevy::{asset::RenderAssetUsages, image::ImageSampler, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use chronique::bulle::plan::{Plan, Sol, COTE};

/// D'où vient la clarté : une flamme, une fenêtre (et vers où elle donne, dehors), une ouverture qui n'éclaire que dedans, le foyer d'une pièce.
#[derive(Clone, Copy, PartialEq)]
pub enum Sorte { Flamme, Fenetre(Vec2), Jour(Vec2), Foyer }
#[derive(Clone, Copy)]
pub struct Lampe { pub ou: Vec3, pub force: f32, pub sorte: Sorte }

/// Points par mètre.
const FIN: i32 = 4;
const T: i32 = COTE * FIN;

/// Ce que quelqu'un placé là reçoit d'une flamme placée ici, murs compris. La flamme a une largeur : l'ombre a un bord doux.
fn recu(ferme: &impl Fn(Vec2) -> bool, flamme: Vec2, la: Vec2, portee: f32) -> f32 {
    let d = flamme.distance(la);
    if d >= portee { return 0.0; }
    let travers = (la - flamme).perp().normalize_or_zero() * 0.22;
    let vues = [-1.0f32, 0.0, 1.0].into_iter().filter(|&k| {
        let de = flamme + travers * k;
        let n = (d / 0.28).ceil() as i32;
        !(1..n).any(|i| ferme(de.lerp(la, i as f32 / n as f32)))
    }).count();
    let k = 1.0 - (d / portee).powi(2);
    k * k / (1.0 + 0.16 * d * d) * vues as f32 / 3.0
}

/// `nu` : ce bâtiment n'a plus de toit. Le ciel y entre, et seuls ses murs font de l'ombre.
pub fn cuire(plan: &Plan, lampes: &[Lampe], nu: impl Fn(usize) -> bool + Sync) -> Image {
    let demi = COTE as f32 / 2.0;
    let case = |v: Vec2| (v.x.floor() as i32, v.y.floor() as i32);
    let mur = |v: Vec2| matches!(plan.sol(case(v)), Sol::Mur);
    let bati = |v: Vec2| plan.dans(case(v)).is_some() || matches!(plan.sol(case(v)), Sol::Rempart | Sol::Pieux);
    // Un feu n'éclaire que la pièce où il brûle, une fenêtre que celle où elle est percée.
    let lampes: Vec<_> = lampes.iter().map(|l| {
        let ou = Vec2::new(l.ou.x + demi, l.ou.z + demi);
        let chez = plan.dans(case(match l.sorte { Sorte::Fenetre(d) | Sorte::Jour(d) => ou - d * 0.6, _ => ou }));
        (ou, l.force, l.sorte, chez)
    }).collect();
    let mut d = vec![0u8; (T * T * 4) as usize];
    par_points(&mut d, T, 4, |i, j, p| {
        let la = Vec2::new(i as f32 + 0.5, j as f32 + 0.5) / FIN as f32;
        let piece = batiments::sous_toit(plan, la.x, la.y).filter(|&n| !nu(n));
        let mut c = [0.0f32; 4];
        for &(ou, force, sorte, chez) in &lampes {
            if (ou.x - la.x).abs() > 10.0 || (ou.y - la.y).abs() > 10.0 { continue; }
            match sorte {
                Sorte::Flamme if piece.is_none() => c[0] += force * recu(&bati, ou, la, 9.5),
                Sorte::Foyer if piece.is_some() && piece == chez => c[3] += force * recu(&mur, ou, la, 4.0 + 6.0 * force),
                Sorte::Jour(_) if piece.is_none() || piece != chez => {}
                Sorte::Fenetre(dehors) | Sorte::Jour(dehors) => {
                    // Le carreau se couche sur le sol, plus large et plus pâle en s'éloignant, avec l'ombre de sa croisée.
                    let v = la - ou;
                    let (loin, cote) = (v.dot(dehors), v.dot(dehors.perp()).abs());
                    let (loin, long) = if piece.is_some() { (-loin, 4.6) } else { (loin, 3.4) };
                    if loin < -0.1 || loin > long { continue; }
                    let large = 0.46 + 0.20 * loin;
                    let bord = ((large - cote) / 0.16 + 0.5).clamp(0.0, 1.0);
                    let croisee = if cote < 0.05 + 0.02 * loin || (loin - long * 0.42).abs() < 0.10 { 0.55 } else { 1.0 };
                    let clair = force * bord * croisee * (1.0 - loin / long).powf(0.7);
                    if piece.is_some() { if piece == chez { c[0] = c[0].max(clair); } } else { c[1] = c[1].max(clair + 0.22 * force * (1.0 - v.length() / 3.0).max(0.0)); }
                }
                _ => {}
            }
        }
        if piece.is_none() {
            let mut creux = 0.0f32;
            for j in -1..=1 { for i in -1..=1 {
                let q = (la.x as i32 + i, la.y as i32 + j);
                let m = Vec2::new(q.0 as f32 + 0.5, q.1 as f32 + 0.5);
                let ecart = ((la - m).abs() - 0.5).max(Vec2::ZERO).length();
                creux = creux.max(match plan.sol(q) {
                    s if plan.dans(q).is_some_and(|n| s == Sol::Mur || !nu(n)) => 0.50 * (1.0 - ecart / 0.95),
                    Sol::Rempart | Sol::Pieux | Sol::Rocher => 0.42 * (1.0 - ecart / 0.8),
                    Sol::Arbre => 0.40 * (1.0 - la.distance(m) / 1.45),
                    _ => 0.0,
                });
            } }
            c[2] = 1.0 - creux;
        }
        // Une pièce a ses ronds de lumière et ses coins : dix chandelles n'en font pas un plein jour.
        c[3] = 1.0 - (-1.15 * c[3]).exp();
        for (p, c) in p.iter_mut().zip(c) { *p = (c.clamp(0.0, 1.0) * 255.0) as u8; }
    });
    let mut image = Image::new(Extent3d { width: T as u32, height: T as u32, depth_or_array_layers: 1 }, TextureDimension::D2, d, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    image.sampler = ImageSampler::linear();
    image
}
