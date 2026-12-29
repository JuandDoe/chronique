//! Les gens : quelques os, et ce qu'on met dessus. Chaque pose se peint une fois, sur la même toile que la tête ; `gens.rs` dit laquelle.
//!
//! Tout se compte en pixels : un adulte en fait trente-six de haut, et ses mains trois de large.

use super::{glaise::*, toile::{Toile, COUCHE, DEBOUT, METAL, PLAT}, visages};
use bevy::prelude::*;
use chronique::{bulle::combat::{Armure, Arme}, modele::*};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Ce dont on teint la laine au village : garance, guède, gaude, mousse, brou de noix, rien.
pub const TEINTURES: [Teinte; 6] = [rvb(0xa24a3c), rvb(0x4d7096), rvb(0xc29a4a), rvb(0x6d8449), rvb(0x84604a), rvb(0xb6a78e)];
const LIN: Teinte = rvb(0xddd3bf);
const CUIR: Teinte = rvb(0x5a3a28);
const SEMELLE: Teinte = rvb(0x3a251d);
const BOIS: Teinte = rvb(0x7d5534);
const FER: Teinte = [0.67, 0.66, 0.68, METAL];
const OR: Teinte = [0.87, 0.66, 0.28, METAL];

/// Tout ce qu'il faut savoir de quelqu'un pour le peindre.
#[derive(Clone)]
pub struct Mise { pub habit: Teinte, pub peau: Teinte, pub poil: Teinte, pub metier: Metier, pub femme: bool, pub noble: bool, pub garde: bool, pub robe: bool, pub pelerin: bool, pub barbe: bool, pub balafre: bool, pub ans: i32, pub age: i32, pub canne: bool, pub vielle: bool, pub hiver: bool,
    pub manteau: bool, pub echarpe: Option<Teinte>,
    /// Torse, tête, bras, jambes.
    pub armure: [Armure; 4] }

/// Ce que fait un bras. `Frappe` compte de zéro, l'arme derrière l'épaule, à sept, le bras au bout de son coup.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Geste { #[default] Balance, Tient, Frappe(u8), Pare, Vise, Tire, Rene, Nage(bool) }
/// Comment l'on se tient. `Tombe` compte de un à cinq ; à cinq, on est étendu.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Tenue { #[default] Debout, Selle, Nage, Tombe(u8), Lit }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Pose {
    /// Le côté d'où on le voit, sur seize : à zéro, il nous fait face.
    pub cote: u8,
    pub tenue: Tenue,
    /// L'image du pas, de zéro à sept ; à l'arrêt, celle du souffle. Et l'ampleur : arrêté, au pas, à la course.
    pub pas: u8, pub allure: u8,
    /// Vers l'avant ou l'arrière, en huitièmes.
    pub penche: i8,
    pub droit: Geste, pub gauche: Geste,
    /// Ce qu'on a en main, une lame qui a un nom, ce qu'on porte au dos ou qu'on tend, des seaux.
    pub arme: Option<Arme2>, pub jet: Option<Jet>, pub seaux: bool,
    /// Bras droit, bras gauche, jambe droite, jambe gauche : là, en bois, ou perdu.
    pub membres: [u8; 4],
    pub cligne: bool,
}
/// L'arme, et si elle a un nom : elle se reconnaît alors à sa garde dorée.
pub type Arme2 = (Outil, bool);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Outil { Gourdin, Couteau, Marteau, Fourche, Epee }
impl Outil { pub fn de(a: Arme) -> Option<Outil> { Some(match a { Arme::Poings => return None, Arme::Gourdin => Outil::Gourdin, Arme::Couteau => Outil::Couteau, Arme::Marteau => Outil::Marteau, Arme::Fourche => Outil::Fourche, Arme::Epee => Outil::Epee }) } }

/// Les morceaux, pour le trait qui les sépare.
const TRONC: u8 = 1;
const JAMBE: [u8; 2] = [2, 3];
const BRAS: [u8; 2] = [4, 5];
const TETE: u8 = 6;
const CAPE: u8 = 7;
const OBJET: u8 = 8;

/// Un pan d'étoffe et ses plis : ils s'ouvrent vers le bas.
fn plis(c: Teinte, p: Vec3, bas: f32, haut: f32, nombre: f32, graine: f32) -> Teinte {
    let a = p.x.atan2(p.z);
    let v = ((p.y - bas) / (haut - bas)).clamp(0.0, 1.0);
    let s = (a * nombre + graine * 6.0 + 0.5 * v).sin();
    if s < -0.52 && v < 0.80 { eclairer(c, 0.80) } else if s > 0.80 && v < 0.62 { eclairer(c, 1.12) } else { c }
}
fn mailles(p: Vec3) -> Teinte { let (a, b) = ((p.y * 1.0).floor() as i32, (p.x.atan2(p.z) * 5.0).floor() as i32); avec(if (a + b) & 1 == 0 { rvb(0x8f8c94) } else { rvb(0x6f6d78) }, 1.0) }

/// Quelqu'un, dans cette pose.
pub fn peindre(k: &Mise, p: &Pose) -> Toile {
    let couche = matches!(p.tenue, Tenue::Tombe(_) | Tenue::Lit);
    let tour = Quat::from_rotation_y(p.cote as f32 / 16.0 * TAU);
    let mut t = if couche { Toile::neuve((72, 60), (36, 34), COUCHE, tour) } else { Toile::neuve((72, 70), (36, 60), DEBOUT, tour) };
    if p.tenue == Tenue::Lit { t.part(TETE).dans(bevy::math::Affine3A::from_scale_rotation_translation(Vec3::splat(visages::rayon(k.age)), Quat::from_rotation_x(-FRAC_PI_2), Vec3::ZERO), |t| visages::peindre(t, k, visages::Etat::Borde)); t.finir(); return t; }
    let chute = if let Tenue::Tombe(n) = p.tenue { n as f32 / 5.0 } else { 0.0 };
    let e = 0.55 + 0.45 * (k.age.clamp(0, 17) as f32 / 17.0);
    // Étendu, on tourne autour de son milieu, pas de ses talons.
    t.sous(Vec3::new(0.0, 2.6 * chute, 15.0 * e * chute), Quat::from_rotation_x(-FRAC_PI_2 * chute), |t| Corps::de(k, p, e).peindre(t));
    t.finir();
    t
}

/// Les mesures de quelqu'un, une fois prises.
struct Corps<'a> { k: &'a Mise, p: &'a Pose, e: f32, phase: f32, ample: f32, chute: f32, village: bool, robe: bool, pretre: bool }

impl<'a> Corps<'a> {
    fn de(k: &'a Mise, p: &'a Pose, e: f32) -> Self {
        let pretre = k.metier == Metier::Pretre;
        Corps { k, p, e, phase: p.pas as f32 / 8.0 * TAU, ample: [0.0, 0.46, 0.78][p.allure.min(2) as usize], chute: if let Tenue::Tombe(n) = p.tenue { n as f32 / 5.0 } else { 0.0 },
            village: !k.garde && !k.noble && !pretre && !k.pelerin, robe: k.robe || k.noble && sort(k.ans, 2, 71) > 0.5, pretre }
    }
    fn s(&self, n: i32) -> f32 { sort(self.k.ans, n, 71) }
    fn accent(&self) -> Teinte { TEINTURES[(self.s(1) * 5.99) as usize] }

    fn peindre(&self, t: &mut Toile) {
        let (k, p, e) = (self.k, self.p, self.e);
        let (cuisse, mollet) = (6.4 * e, 5.6 * e);
        // Une jambe se plie en l'air, et se tend quand elle porte.
        let jambe = |x: f32| { let f = self.phase + if x < 0.0 { 0.0 } else { PI }; (-self.ample * f.sin(), if self.ample > 0.0 { 0.10 + self.ample * 1.9 * f.cos().max(0.0) } else { 0.0 }) };
        let selle = p.tenue == Tenue::Selle;
        let haut = |x: f32| { let (a, b) = jambe(x); cuisse * a.cos() + mollet * (a + b).cos() };
        let souffle = if self.ample == 0.0 && p.pas & 4 != 0 && self.chute == 0.0 { 0.35 } else { 0.0 };
        let hanche = if selle { 13.0 * e } else if self.chute > 0.0 { cuisse + mollet + 1.4 } else { haut(-1.0).max(haut(1.0)) + 1.4 };
        for (n, x) in [-1.0f32, 1.0].into_iter().enumerate() {
            let (a, b) = if selle { (-0.95, 1.15) } else if self.chute > 0.0 { (0.10 * x * self.chute, 0.0) } else { jambe(x) };
            t.part(JAMBE[n]);
            self.jambe(t, Vec3::new(x * 2.15 * e.max(0.7), hanche, 0.0), Quat::from_rotation_z(if selle { x * 0.62 } else { x * (0.03 + 0.10 * self.chute) }) * Quat::from_rotation_x(a), b, (cuisse, mollet), p.membres[2 + n]);
        }
        // Le bassin suit la jambe qui avance, les épaules font l'inverse.
        let tour = if self.ample > 0.0 { 0.16 * self.phase.sin() * (self.ample / 0.46) } else if let Geste::Frappe(n) = p.droit { -0.42 + 0.13 * n as f32 } else { 0.0 };
        self.bas(t, hanche);
        let vieux = if k.age > 62 { 0.16 } else { 0.0 };
        let penche = p.penche as f32 * 0.115 + vieux + if self.ample > 0.6 { 0.16 } else if self.ample > 0.0 { 0.04 } else { 0.0 };
        t.sous(Vec3::new(0.0, hanche, 0.0), Quat::from_rotation_x(penche) * Quat::from_rotation_y(tour), |t| {
            self.haut(t, souffle);
            let cou = Vec3::new(0.0, (12.2 + souffle) * e, 0.2);
            let r = visages::rayon(k.age);
            t.part(TETE);
            let face = Vec3::new(0.0, cou.y + r * 1.02 + 0.2, 0.5);
            let etat = if self.chute > 0.6 || p.cligne { visages::Etat::Etendu } else { visages::Etat::Debout };
            let tete = |t: &mut Toile| t.dans(bevy::math::Affine3A::from_scale_rotation_translation(Vec3::splat(r), Quat::from_rotation_y(-tour) * Quat::from_rotation_x(-penche * 0.7), Vec3::ZERO), |t| visages::peindre(t, k, etat));
            if self.chute > 0.0 { t.sous(face, Quat::IDENTITY, tete); } else { t.lever(face, -0.30, tete); }
        });
    }

    fn jambe(&self, t: &mut Toile, hanche: Vec3, tour: Quat, genou: f32, (cuisse, mollet): (f32, f32), etat: u8) {
        if etat == 2 { return; }
        let k = self.k;
        let chausse = if k.garde { rvb(0x565260) } else if k.noble { eclairer(k.habit, 0.62) } else { [rvb(0x7a6248), rvb(0x63533f), rvb(0x66695c), rvb(0x877556)][(self.s(6) * 3.99) as usize] };
        let botte = [rvb(0x543524), rvb(0x452c22), rvb(0x5f4129)][(self.s(9) * 2.99) as usize];
        t.sous(hanche, tour, |t| {
            if etat == 1 { t.membre(Vec3::ZERO, Vec3::Y * -cuisse * 0.8, (1.9, 1.5), |_| chausse); t.membre(Vec3::Y * -cuisse * 0.7, Vec3::Y * -(cuisse + mollet + 1.0), (1.0, 0.6), |_| BOIS); return; }
            t.membre(Vec3::ZERO, Vec3::Y * -cuisse, (2.15, 1.75), |_| chausse);
            t.sous(Vec3::Y * -cuisse, Quat::from_rotation_x(genou), |t| {
                t.membre(Vec3::ZERO, Vec3::Y * -mollet, (1.75, 1.5), |u| if u > 0.42 { botte } else if u > 0.26 { eclairer(botte, 1.28) } else { chausse });
                t.oeuf(Vec3::new(0.0, -mollet - 0.10, 0.7), Vec3::new(1.80, 1.25, 2.4), |_| Some(botte));
                t.fut(Vec3::new(0.0, -mollet - 1.40, 0.7), (1.70, 1.75), 1.40, 0.9, |_| Some(SEMELLE));
                if k.armure[3] != Armure::Rien {
                    let c = if k.armure[3] == Armure::Mailles { FER } else { eclairer(CUIR, 1.25) };
                    t.membre(Vec3::new(0.0, -0.6, 0.25), Vec3::new(0.0, -mollet * 0.86, 0.25), (1.85, 1.6), |_| c);
                    t.boule(Vec3::new(0.0, 0.1, 0.7), 1.7, eclairer(c, 1.06));
                }
            });
        });
    }

    /// Sous la ceinture : une jupe jusqu'aux pieds, ou une tunique à mi-cuisse.
    fn bas(&self, t: &mut Toile, hanche: f32) {
        let (k, e) = (self.k, self.e);
        let sombre = eclairer(k.habit, 0.72);
        let galon = if k.noble { OR } else { sombre };
        let taille = hanche + 2.4 * e;
        t.part(TRONC);
        // L'étoffe traîne derrière le pas, et se balance de côté.
        let vent = if self.ample > 0.0 { Quat::from_rotation_x(0.07 * self.ample / 0.46) * Quat::from_rotation_z(0.055 * (self.phase).cos()) } else { Quat::IDENTITY };
        t.sous(Vec3::Y * taille, vent, |t| {
            if self.robe {
                let h = taille - if self.p.tenue == Tenue::Selle { 6.0 * e } else { 0.9 };
                let large = if k.femme { 6.9 } else if self.pretre { 6.0 } else { 6.4 } * e.powf(0.8);
                let ceint = if k.femme { 3.5 } else { 4.1 } * e.powf(0.7);
                let tablier = (self.village && k.femme && self.s(3) > 0.30).then(|| if self.s(4) > 0.45 { LIN } else { eclairer(self.accent(), 1.10) });
                t.fut(Vec3::Y * -h, (large, ceint), 0.90, h, |p| {
                    let v = (p.y + h) / h;
                    if let Some(c) = tablier && p.z > 0.0 && p.x.abs() < 3.4 * (1.0 - 0.42 * v) * e && v > 0.13 && v < 0.98 { return Some(if v < 0.19 || (v - 0.55).abs() < 0.035 && p.x > 0.2 && p.x < 2.2 { eclairer(c, 0.80) } else { plis(c, p, -h, 0.0, 9.0, 0.3) }); }
                    if v < 0.075 { return Some(galon); }
                    if k.noble && (0.10..0.15).contains(&v) { return Some(sombre); }
                    if self.pretre && p.z > 0.0 && p.x.abs() < 0.55 { return Some(eclairer(k.habit, 0.84)); }
                    Some(plis(k.habit, p, -h, 0.0, if k.femme { 7.0 } else { 6.0 }, self.s(8)))
                });
            } else {
                let h = (hanche - 7.4 * e).max(3.0) + 2.4 * e - if self.p.tenue == Tenue::Selle { 2.0 } else { 0.0 };
                t.fut(Vec3::Y * -h, (5.7 * e.powf(0.8), 4.05 * e.powf(0.7)), 0.86, h, |p| {
                    let v = (p.y + h) / h;
                    if k.garde { return Some(if p.x.abs() < 3.1 { if v < 0.12 { eclairer(k.habit, 0.70) } else { plis(k.habit, p, -h, 0.0, 6.0, 0.2) } } else { mailles(p) }); }
                    if v < 0.13 { return Some(galon); }
                    // Fendue devant, pour marcher.
                    if p.z > 0.0 && p.x.abs() < 0.5 && v < 0.55 { return Some(eclairer(k.habit, 0.66)); }
                    // Une pièce cousue sur le devant, chez ceux qui n'ont qu'un habit.
                    if self.village && self.s(10) > 0.62 && p.z > 0.0 && (1.0..3.2).contains(&p.x) && (0.24..0.60).contains(&v) { return Some(meler(k.habit, self.accent(), 0.45)); }
                    Some(plis(k.habit, p, -h, 0.0, 6.0, self.s(8)))
                });
            }
        });
        if k.metier == Metier::Artisan && self.village && !k.robe {
            // Le tablier de cuir, jusqu'aux genoux.
            t.fut(Vec3::new(0.0, taille - 9.6 * e, 0.35), (5.7 * e, 4.2 * e), 0.88, 9.8 * e, |p| (p.z > 0.4 && p.x.abs() < 3.3 * e).then(|| if p.y < taille - 8.9 * e { eclairer(rvb(0x8f6239), 0.76) } else { rvb(0x8f6239) }));
        }
    }

    /// Au-dessus : le buste, ce qui le couvre, les bras et ce qu'ils tiennent. L'origine est aux hanches.
    fn haut(&self, t: &mut Toile, souffle: f32) {
        let (k, p, e) = (self.k, self.p, self.e);
        let sombre = eclairer(k.habit, 0.72);
        let v = Vec3::new;
        let (ceint, large) = if k.femme { (3.5, 4.35) } else { (4.0, 4.95) };
        let (ceint, large) = (ceint * e.powf(0.7), large * e.powf(0.7));
        let (bas, epaule) = (1.6 * e, (10.4 + souffle) * e);
        let corsage = self.village && k.femme && self.s(5) > 0.5;
        let etoffe = if corsage { eclairer(k.habit, 0.76) } else { k.habit };
        t.part(TRONC);
        let buste = |p: Vec3| -> Teinte {
            let devant = p.z > 0.0;
            // L'écharpe de ceux qu'une maison paie barre la poitrine et le dos.
            if let Some(c) = k.echarpe && (p.x * 0.85 * p.z.signum() + p.y - 6.4 * e).abs() < 1.05 { return c; }
            if k.armure[0] == Armure::Mailles { return mailles(p); }
            if k.armure[0] == Armure::Cuir { return if devant && p.x.abs() < 0.5 && (p.y as i32) & 1 == 0 { rvb(0xc29a62) } else if (p.y - 5.4 * e).abs() < 0.5 { eclairer(CUIR, 0.9) } else { eclairer(CUIR, 1.32) }; }
            if k.garde { return if p.x.abs() < 3.1 { if devant && (p.y - 5.0 - p.x.abs() * 0.8).abs() < 0.75 { eclairer(k.habit, 1.55) } else { k.habit } } else { mailles(p) }; }
            if devant && self.village && (p.y > (if k.femme { 7.6 } else { 7.0 }) * e + p.x.abs() * 1.9 || corsage && p.x.abs() < 0.5 && (p.y as i32) & 1 == 0) { return LIN; }
            if k.noble && devant && p.x.abs() < 0.55 { return OR; }
            if k.noble && devant && p.y > 7.4 * e + p.x.abs() * 1.4 { return LIN; }
            if self.pretre && devant && ((p.x).abs() < 0.55 && (3.4..7.4).contains(&p.y) || p.x.abs() < 1.6 && (5.6..6.7).contains(&p.y)) { return rvb(0xd9a441); }
            etoffe
        };
        t.fut(v(0.0, bas, 0.0), (ceint, large), 0.80, epaule - bas - 1.6 * e, |p| Some(buste(p)));
        t.oeuf(v(0.0, epaule - 1.7 * e, 0.0), v(large, 2.7 * e, large * 0.80), |p| (p.y > epaule - 1.9 * e).then(|| buste(p)));
        // Le cou, dans son col.
        t.fut(v(0.0, epaule - 0.6, 0.1), (2.0, 1.7), 1.0, 2.6 * e, |_| Some(k.peau));
        let col = if k.garde { rvb(0x6f6d78) } else if self.pretre { sombre } else if k.noble { rvb(0xefe6d6) } else { LIN };
        t.fut(v(0.0, epaule - 0.3 * e, 0.0), (2.9 * e.powf(0.6), 2.2 * e.powf(0.6)), 0.9, 1.1, |_| Some(col));
        // La ceinture et sa boucle ; chez un clerc, une corde qui pend.
        let boucle = if self.pretre { rvb(0xcdbb95) } else { eclairer(CUIR, if k.noble { 0.8 } else { 1.0 }) };
        t.fut(v(0.0, bas - 0.3, 0.0), (ceint + 0.28, ceint + 0.28), 0.86, 1.35, |_| Some(boucle));
        if self.pretre { t.ligne(v(1.0, bas, ceint * 0.86 + 0.4), v(1.6, bas - 5.5, ceint * 0.9 + 1.6), &[rvb(0xcdbb95)]); } else { t.touches(v(0.0, bas + 0.4, 0.0), v(0.0, bas + 0.4, ceint * 0.86 + 0.3), &[(0, 0)], rvb(0xe8c987)); }
        if self.village && !k.femme && self.s(11) > 0.5 || k.metier == Metier::Marchand { t.oeuf(v(ceint * 0.86, bas - 1.4, ceint * 0.5), v(1.35, 1.6, 1.2), |p| Some(if p.y > bas - 0.9 { SEMELLE } else { rvb(0x9a6b3d) })); }
        if k.metier == Metier::Marchand { t.membre(v(-large * 0.72, epaule - 0.7, 0.6), v(ceint * 0.8, bas - 0.6, ceint * 0.62), (0.75, 0.75), |_| CUIR); }

        self.epaules(t, epaule, large);
        if k.vielle && self.chute == 0.0 {
            t.part(OBJET);
            t.sous(v(0.4, 5.2 * e, -large * 0.8 - 1.4), Quat::from_rotation_z(0.62), |t| {
                t.oeuf(v(0.0, -0.6, 0.0), v(2.9, 3.9, 1.4), |p| Some(if (p.x * p.x + (p.y + 0.6).powi(2)) < 1.1 { SEMELLE } else { rvb(0xb0763c) }));
                t.ligne(v(0.0, 3.0, -0.3), v(0.0, 9.6, -0.3), &[rvb(0x8a5a30), rvb(0x5a3a22)]);
                t.ligne(v(-1.0, 9.4, -0.3), v(1.2, 9.4, -0.3), &[rvb(0x5a3a22)]);
            });
        }
        for (n, x) in [-1.0f32, 1.0].into_iter().enumerate() { if p.membres[n] < 2 { self.bras(t, n, x, v(x * (large + 0.25), epaule - 1.5 * e, 0.0)); } }
        self.dos(t, epaule);
    }

    /// Ce qu'on a sur les épaules : une cape, un chaperon, une pèlerine.
    fn epaules(&self, t: &mut Toile, epaule: f32, large: f32) {
        let (k, e) = (self.k, self.e);
        let v = Vec3::new;
        if k.garde && k.armure[0] == Armure::Rien || k.armure[2] == Armure::Mailles { for x in [-1.0, 1.0] { t.oeuf(v(x * large, epaule - 1.2, 0.0), v(2.4, 1.9, 2.4), |_| Some(FER)); } }
        if self.pretre { t.fut(v(0.0, epaule - 3.0, 0.0), (large + 1.9, 2.6), 0.84, 4.0, |p| Some(if p.y < epaule - 2.2 { eclairer(k.habit, 0.60) } else { eclairer(k.habit, 0.80) })); return; }
        // Au village, un homme sur trois porte un chaperon, la capuche rabattue sur la nuque.
        if self.village && !k.femme && !k.manteau && k.age >= 14 && k.armure[0] == Armure::Rien && self.s(12) > 0.60 {
            let c = eclairer(self.accent(), 0.92);
            t.fut(v(0.0, epaule - 2.9, 0.0), (large + 2.0, 3.3), 0.90, 4.1, |p| Some(if p.y < epaule - 2.3 + 0.5 * ((p.x.atan2(p.z) * 8.0).sin()) { eclairer(c, 0.76) } else { c }));
            t.oeuf(v(0.0, epaule + 0.4, -large * 0.62), v(2.5, 1.8, 1.7), |_| Some(eclairer(c, 0.90)));
        }
        if !(k.noble || k.pelerin || k.manteau) { return; }
        let c = if k.noble { eclairer(k.habit, 0.66) } else if k.pelerin { rvb(0x66564a) } else { [rvb(0x7a6856), rvb(0x685549), rvb(0x877456), rvb(0x5b6370)][(self.s(7) * 3.99) as usize] };
        let long = if self.p.tenue == Tenue::Selle { 9.0 } else { 19.5 } * e;
        let traine = if self.ample > 0.0 { 0.10 + 0.14 * self.ample } else { 0.03 };
        // La cape tombe des épaules, ouverte devant ; elle montre son revers.
        t.part(CAPE).sous(v(0.0, epaule - 0.6, -0.4), Quat::from_rotation_x(traine) * Quat::from_rotation_z(0.05 * self.phase.cos() * self.ample), |t| {
            t.fut(v(0.0, -long, 0.0), (large + 3.2 * e, large + 0.7), 0.84, long, |p| { let u = (p.y + long) / long; (p.z < 0.4 + 1.9 * u).then(|| if u < 0.05 { eclairer(c, 0.70) } else { plis(c, p, -long, 0.0, 6.0, self.s(13)) }) });
        });
        t.part(TRONC);
        let col = if k.noble { rvb(0xefe6d6) } else { eclairer(c, 1.10) };
        t.fut(v(0.0, epaule - 2.3, 0.0), (large + 1.6, 2.7), 0.86, 3.4, |p| Some(if k.noble && sort((p.x.atan2(p.z) * 5.0).floor() as i32, (p.y * 0.8).floor() as i32, 5) > 0.80 { rvb(0x3a3036) } else { col }));
        if k.noble { t.touches(v(0.0, epaule - 1.6, 0.0), v(0.0, epaule - 1.6, large + 0.9), &[(0, 0), (-1, 0), (0, 1), (-1, 1)], rvb(0xf0b84a)); }
    }

    fn bras(&self, t: &mut Toile, n: usize, x: f32, epaule: Vec3) {
        let (k, p, e) = (self.k, self.p, self.e);
        let droit = x < 0.0;
        let geste = if droit { p.droit } else { p.gauche };
        let pas = (self.phase + if droit { PI } else { 0.0 }).sin();
        // L'épaule, de combien le bras s'écarte, le coude.
        let (a, z, b) = match geste {
            _ if self.chute > 0.5 => (-0.25, 0.50, -0.5),
            Geste::Balance if p.seaux => (0.0, 0.20, 0.0),
            Geste::Balance if k.canne && droit && self.ample == 0.0 => (-0.45, 0.12, -0.55),
            Geste::Balance if self.ample > 0.6 => (-pas * 0.85, 0.12, -1.25),
            Geste::Balance if self.ample > 0.0 => (-pas * 0.50, 0.11, -0.30),
            Geste::Balance => (0.02, 0.13, -0.22),
            Geste::Tient => (-0.20 - 0.18 * pas * self.ample, 0.16, -1.05),
            Geste::Frappe(f) => { let f = f.min(7) as usize; ([-2.70, -2.90, -2.65, -2.05, -1.45, -1.05, -0.85, -0.75][f], [0.10, 0.12, 0.10, 0.02, -0.08, -0.16, -0.20, -0.20][f], [-1.25, -1.55, -1.25, -0.65, -0.22, -0.08, -0.10, -0.18][f]) }
            Geste::Pare => (-0.85, -0.18, -1.45),
            Geste::Vise => (-1.50, 0.02, 0.0),
            Geste::Tire => (-1.25, 0.46, -1.95),
            Geste::Rene => (-0.62, 0.05, -0.62),
            Geste::Nage(h) => (if h { -2.7 } else { -2.0 }, 0.35, -0.3),
        };
        let manche = if k.garde { rvb(0x7b7984) } else if self.village && self.s(5) > 0.5 { LIN } else { eclairer(k.habit, 0.93) };
        // On retrousse ses manches, aux champs comme à la forge.
        let nu = self.village && !k.hiver && matches!(k.metier, Metier::Paysan | Metier::Artisan) && self.s(14) > 0.45;
        let (haut, bas) = (5.0 * e, 4.8 * e);
        let gros = e.powf(0.6);
        t.part(BRAS[n]).sous(epaule, Quat::from_rotation_z(x * z) * Quat::from_rotation_x(a), |t| {
            t.membre(Vec3::ZERO, Vec3::Y * -haut, (if k.noble { 2.35 } else { 2.0 } * gros, 1.65 * gros), |_| manche);
            t.sous(Vec3::Y * -haut, Quat::from_rotation_x(b), |t| {
                if p.membres[n] == 1 {
                    // Un avant-bras de bois, et son crochet.
                    t.membre(Vec3::ZERO, Vec3::Y * -bas * 0.8, (1.35, 0.95), |u| if u < 0.25 { CUIR } else { BOIS });
                    t.ligne(Vec3::Y * -bas * 0.8, Vec3::Y * -(bas + 1.6), &[rvb(0xb3ada5)]);
                    t.ligne(Vec3::Y * -(bas + 1.6), Vec3::new(0.0, -(bas + 1.0), 1.8), &[rvb(0xb3ada5)]);
                } else {
                    let poignet = if k.noble { rvb(0xefe6d6) } else { eclairer(manche, 0.74) };
                    t.membre(Vec3::ZERO, Vec3::Y * -bas, (1.62 * gros, 1.35 * gros), |u| if nu { if u < 0.22 { poignet } else { k.peau } } else if u > 0.74 { poignet } else { manche });
                    t.oeuf(Vec3::Y * -(bas + 0.65), Vec3::new(1.20, 1.50, 1.30) * gros.max(0.85), |_| Some(k.peau));
                }
                if k.armure[2] != Armure::Rien { let c = if k.armure[2] == Armure::Mailles { FER } else { eclairer(CUIR, 1.25) }; t.membre(Vec3::Y * -0.7, Vec3::Y * -bas * 0.78, (1.85, 1.6), |_| c); }
                let main = Vec3::Y * -(bas + 0.8);
                if droit { self.tenir(t, main, geste); }
                if p.seaux { self.seau(t, main, Quat::from_rotation_x(-b) * Quat::from_rotation_x(-a) * Quat::from_rotation_z(-x * z)); }
                if !droit && geste == Geste::Vise && p.jet.is_some() { self.tendre(t, main); }
            });
        });
    }

    /// Ce qu'il a dans la main droite. L'arme fait un angle droit avec l'avant-bras.
    fn tenir(&self, t: &mut Toile, main: Vec3, geste: Geste) {
        let v = Vec3::new;
        if self.k.canne && self.p.arme.is_none() && self.chute == 0.0 && geste == Geste::Balance {
            t.part(OBJET).sous(main, Quat::from_rotation_x(1.0), |t| { t.ligne(v(0.0, 1.4, 0.0), v(0.0, -12.5 * self.e, 1.0), &[rvb(0x9a6f44), rvb(0x5a3a22)]); t.ligne(v(0.0, 1.6, 0.0), v(0.0, 1.9, -1.8), &[rvb(0x9a6f44)]); });
            return;
        }
        let Some((quoi, nom)) = self.p.arme else { return };
        if self.chute > 0.6 { return; }
        t.part(OBJET);
        let debout = geste == Geste::Tient && quoi == Outil::Fourche;
        // Une fourche se porte droite, comme un bâton.
        let angle = if debout { PI - 0.15 } else { FRAC_PI_2 + 0.10 };
        let sillage = if let Geste::Frappe(n @ 3..=5) = geste { Some(n) } else { None };
        t.sous(main, Quat::from_rotation_x(angle), |t| {
            let (bois, ombre) = (rvb(0xa3754a), rvb(0x5f3f27));
            let bout = match quoi { Outil::Gourdin => 12.0, Outil::Couteau => 7.0, Outil::Marteau => 9.5, Outil::Fourche => 17.0, Outil::Epee => 16.5 };
            match quoi {
                Outil::Gourdin => { t.ligne(v(0.0, -2.0, 0.0), v(0.0, 6.0, 0.0), &[bois, ombre]); t.membre(v(0.0, 6.0, 0.0), v(0.0, 11.0, 0.0), (1.0, 1.6), |_| rvb(0x86592f)); }
                Outil::Couteau => { t.ligne(v(0.0, -1.0, 0.0), v(0.0, 1.0, 0.0), &[ombre]); t.ligne(v(0.0, 1.6, 0.0), v(0.0, 7.0, 0.0), &[rvb(0xe3edf3)]); }
                Outil::Marteau => { t.ligne(v(0.0, -2.0, 0.0), v(0.0, 8.0, 0.0), &[bois, ombre]); t.membre(v(0.0, 8.6, -2.0), v(0.0, 8.6, 2.6), (1.5, 1.5), |_| [0.52, 0.52, 0.56, METAL]); }
                Outil::Fourche => {
                    t.ligne(v(0.0, -13.0, 0.0), v(0.0, 13.0, 0.0), &[bois, ombre]);
                    // Les dents s'ouvrent toujours vers nous : vues par la tranche, on ne saurait pas ce que c'est.
                    t.ligne(v(-2.2, 13.4, 0.0), v(2.2, 13.4, 0.0), &[rvb(0x9d9792)]);
                    for x in [-2.2, 0.0, 2.2] { t.ligne(v(x, 13.4, 0.0), v(x, 17.6, 0.5), &[rvb(0xcac3b9)]); }
                }
                Outil::Epee => {
                    let garde = if nom { rvb(0xf0b84a) } else { rvb(0x716d70) };
                    t.ligne(v(0.0, -1.8, 0.0), v(0.0, 1.0, 0.0), &[rvb(0x5a3a28)]);
                    t.ligne(v(0.0, 2.4, 0.0), v(0.0, 16.5, 0.0), &[rvb(0xe3edf3), rvb(0x909da7)]);
                    t.ligne(v(0.0, 1.7, -2.2), v(0.0, 1.7, 2.2), &[garde]);
                    t.boule(v(0.0, -2.4, 0.0), if nom { 1.1 } else { 0.8 }, garde);
                }
            }
            // Le sillage du coup : l'air blanchit derrière la lame.
            if let Some(n) = sillage { for q in 1..=8 {
                let a = q as f32 * 0.085 * [1.0, 1.5, 0.9][n as usize - 3];
                let r = bout * (1.0 - 0.02 * q as f32);
                let bas = r * (0.55 + 0.05 * q as f32);
                t.sous(v(0.0, 0.0, 0.0), Quat::from_rotation_x(-a), |t| if (bas as i32) < r as i32 { t.ligne(v(0.0, bas, 0.0), v(0.0, r, 0.0), &[if q < 4 { rvb(0xf9efdb) } else { rvb(0xc8d7e1) }]); });
            } }
        });
    }

    fn seau(&self, t: &mut Toile, main: Vec3, droit: Quat) {
        let v = Vec3::new;
        t.part(OBJET).sous(main, droit, |t| {
            t.fut(v(0.0, -6.2, 0.0), (1.9, 2.5), 1.0, 3.8, |p| { let r = p.x.hypot(p.z); Some(if p.y > -2.5 && r < 2.0 { avec(rvb(0x7fb3b0), PLAT) } else if (p.y + 5.2).abs() < 0.5 || (p.y + 3.2).abs() < 0.5 { rvb(0x5d5a62) } else { rvb(0xa3754a) }) });
            for x in [-2.2, 2.2] { t.ligne(v(0.0, -0.4, 0.0), v(x, -2.6, 0.0), &[rvb(0x4b494f)]); }
        });
    }

    /// L'arc ou l'arbalète, au bout du bras tendu.
    fn tendre(&self, t: &mut Toile, main: Vec3) {
        let v = Vec3::new;
        let (bois, clair, corde) = (rvb(0x7d5534), rvb(0xa3754a), rvb(0xf4ecd8));
        t.part(OBJET).sous(main, Quat::from_rotation_x(FRAC_PI_2), |t| if self.p.jet == Some(Jet::Arc) {
            // Bandé : les bouts reviennent vers l'archer, la corde jusqu'à sa joue.
            let arc = |a: f32| v(0.0, (a * 1.25).sin() * 10.5, -(1.0 - (a * 1.25).cos()) * 7.0 + 0.5);
            for n in -5..5 { t.ligne(arc(n as f32 / 5.0), arc((n + 1) as f32 / 5.0), &[clair, bois]); }
            for s in [-1.0, 1.0] { t.ligne(arc(s), v(0.0, 0.0, -10.5), &[corde]); }
            t.ligne(v(0.0, 0.0, -10.5), v(0.0, 0.0, 5.0), &[rvb(0xdfcbab)]);
            t.ligne(v(0.0, 0.0, 5.0), v(0.0, 0.0, 6.5), &[rvb(0xcac3b9)]);
        } else {
            t.ligne(v(0.0, 0.0, -9.0), v(0.0, 0.0, 5.0), &[clair, bois]);
            for s in [-1.0, 1.0] { t.ligne(v(0.0, 0.0, 5.0), v(s * 4.0, 0.0, 4.2), &[rvb(0x9d9792)]); t.ligne(v(s * 4.0, 0.0, 4.2), v(s * 7.0, 0.0, 1.6), &[rvb(0x716d70)]); t.ligne(v(s * 7.0, 0.0, 1.6), v(0.0, 0.0, -2.0), &[corde]); }
        });
    }
    /// Ou en travers du dos.
    fn dos(&self, t: &mut Toile, epaule: f32) {
        let (Some(jet), false) = (self.p.jet, self.p.gauche == Geste::Vise || self.chute > 0.0) else { return };
        let v = Vec3::new;
        let (bois, clair) = (rvb(0x7d5534), rvb(0xa3754a));
        t.part(OBJET).sous(v(0.0, epaule * 0.52, -5.6), Quat::from_rotation_z(0.62), |t| if jet == Jet::Arc {
            let arc = |a: f32| v((1.0 - (a * 1.1).cos()) * 6.0 - 1.4, (a * 1.1).sin() * 11.0, 0.0);
            for n in -5..5 { t.ligne(arc(n as f32 / 5.0), arc((n + 1) as f32 / 5.0), &[clair, bois]); }
            t.ligne(arc(-1.0), arc(1.0), &[rvb(0xdfcbab)]);
            // Le carquois, et ses plumes.
            t.membre(v(-2.2, -4.5, 0.4), v(-2.2, 3.4, 0.4), (1.3, 1.5), |u| if u > 0.82 { SEMELLE } else { rvb(0x8f6239) });
            for x in [-3.0, -2.0] { t.ligne(v(x, 4.0, 0.4), v(x, 6.4, 0.4), &[rvb(0xf4ecd8)]); }
        } else {
            t.ligne(v(0.0, -7.0, 0.0), v(0.0, 6.5, 0.0), &[clair, bois]);
            for s in [-1.0, 1.0] { t.ligne(v(0.0, 6.0, 0.0), v(s * 5.6, 3.6, 0.0), &[rvb(0x909da7)]); }
        });
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Colle des toiles côte à côte, cernées comme à l'écran, et les agrandit.
    pub fn planche(nom: &str, colonnes: usize, toiles: Vec<Toile>, (l, h): (usize, usize)) {
        const G: usize = 5;
        let rangs = toiles.len().div_ceil(colonnes);
        let (w, z) = (colonnes * l, rangs * h);
        let mut d = vec![0u8; w * G * z * G * 4];
        let peintes: Vec<_> = toiles.iter().map(Toile::pixels).collect();
        for y in 0..z { for x in 0..w {
            let (n, i, j) = (y / h * colonnes + x / l, (x % l) as i32, (y % h) as i32);
            let la = |i: i32, j: i32| peintes.get(n).and_then(|(l, h, p)| if (0..*l).contains(&i) && (0..*h).contains(&j) { p[(j * l + i) as usize] } else { None });
            let fond = if (x / l + y / h) & 1 == 0 { [0x5a, 0x7a, 0x42] } else { [0x9a, 0x8a, 0x78] };
            let c = la(i, j).unwrap_or_else(|| [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().find_map(|(x, y)| la(i + x, j + y)).map_or(fond, |c| [(c[0] as f32 * 0.52) as u8, (c[1] as f32 * 0.44) as u8, (c[2] as f32 * 0.56) as u8]));
            for b in 0..G { for a in 0..G { let k = ((y * G + b) * w * G + x * G + a) * 4; d[k..k + 3].copy_from_slice(&c); d[k + 3] = 255; } }
        } }
        use bevy::{asset::RenderAssetUsages, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
        let i = Image::new(Extent3d { width: (w * G) as u32, height: (z * G) as u32, depth_or_array_layers: 1 }, TextureDimension::D2, d, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
        i.try_into_dynamic().unwrap().save(std::env::temp_dir().join(format!("{nom}.png"))).unwrap();
    }
    pub fn mise(n: i32) -> Mise {
        let peaux = super::super::gens::PEAUX;
        let poils = super::super::gens::CHEVEUX;
        Mise { habit: TEINTURES[n as usize % 6], peau: peaux[n as usize % 4], poil: poils[n as usize * 7 % 6], metier: Metier::Paysan, femme: false, noble: false, garde: false, robe: false, pelerin: false,
            barbe: false, balafre: false, ans: n * 13 + 5, age: 30, canne: false, vielle: false, hiver: false, manteau: false, echarpe: None, armure: [Armure::Rien; 4] }
    }
    /// `cargo test planche -- --ignored` peint toute la garde-robe dans le dossier temporaire.
    #[test]
    #[ignore = "peint des images à regarder"]
    fn planche_des_gens() {
        let dames = |n: i32| Mise { femme: true, robe: true, ..mise(n) };
        let tous = [mise(0), Mise { barbe: true, ..mise(1) }, Mise { metier: Metier::Artisan, ..mise(2) }, Mise { metier: Metier::Marchand, barbe: true, habit: rvb(0x7a4a6a), ..mise(3) }, dames(4), dames(5), dames(6), Mise { age: 70, poil: rvb(0xe0dbd2), ..dames(7) },
            Mise { metier: Metier::Pretre, robe: true, habit: rvb(0xc4bba8), age: 55, ..mise(8) }, Mise { garde: true, habit: rvb(0x5a7894), armure: [Armure::Rien; 4], ..mise(9) }, Mise { noble: true, habit: rvb(0x3f7a48), ..mise(10) }, Mise { noble: true, habit: rvb(0x8a3a34), ..dames(11) },
            Mise { pelerin: true, habit: rvb(0x66564a), ..mise(12) }, Mise { vielle: true, habit: rvb(0xb0662e), ..mise(13) }, Mise { age: 7, ..mise(14) }, Mise { age: 11, ..dames(15) },
            Mise { armure: [Armure::Mailles; 4], ..mise(16) }, Mise { armure: [Armure::Cuir; 4], echarpe: Some(rvb(0xb8322e)), ..mise(17) },
            Mise { hiver: true, manteau: true, ..mise(18) }, Mise { age: 72, canne: true, poil: rvb(0xe0dbd2), barbe: true, ..mise(19) }];
        planche("gens-debout", 16, tous.iter().flat_map(|k| (0..8).map(|c| peindre(k, &Pose { cote: c * 2, ..default() }))).collect(), (72, 70));
        planche("gens-pas", 16, tous.iter().take(12).flat_map(|k| (0..8).map(|n| peindre(k, &Pose { cote: 4, pas: n, allure: 1, ..default() })).chain((0..8).map(|n| peindre(k, &Pose { cote: 1, pas: n, allure: 1, ..default() })))).collect(), (72, 70));
    }
}
