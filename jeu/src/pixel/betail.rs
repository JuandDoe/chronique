//! Les bêtes, peintes sur la même toile que les gens : du cheval à la poule. Chacune tient dans ses mesures ; ce qui la fait reconnaître, une ramure, une crinière, des côtes, vient par-dessus.

use super::{corps::{Pose, Tenue}, glaise::*, toile::{Toile, COUCHE, DEBOUT}};
use bevy::prelude::*;
use std::f32::consts::TAU;

const NOIR: Teinte = rvb(0x231a1e);
const CUIR: Teinte = rvb(0x5a3a28);
const OS: Teinte = rvb(0xd9c49a);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sorte { Cheval, Mule, Chien, Loup, Ours, Cerf(bool), Bleme, Cochon, Poule }
/// Une bête, par ses mesures, en pixels.
#[derive(Clone, Copy, Debug)]
pub struct Bete {
    pub sorte: Sorte,
    /// De la hanche à l'épaule ; ce qu'on voit des pattes, et leur épaisseur ; la moitié de la largeur du tronc, et de sa hauteur.
    dos: f32, patte: (f32, f32), gros: (f32, f32),
    /// Où va la nuque depuis le garrot, en haut et en avant ; l'épaisseur du cou en bas, puis en haut.
    cou: (f32, f32), fort: (f32, f32),
    /// La tête : sa longueur, sa grosseur au front et au bout du nez, et de combien elle pique.
    tete: (f32, f32, f32, f32),
    pub poil: Teinte, pub crin: Teinte, ventre: Teinte,
}

const CHEVAL: Bete = Bete { sorte: Sorte::Cheval, dos: 19.0, patte: (15.5, 1.75), gros: (5.4, 6.4), cou: (11.5, 9.0), fort: (4.7, 2.9), tete: (9.5, 3.0, 1.9, 0.95), poil: rvb(0x7d4a2e), crin: rvb(0x2a1e1a), ventre: rvb(0x6a3d27) };
const MULE: Bete = Bete { sorte: Sorte::Mule, dos: 16.5, patte: (13.0, 1.65), gros: (4.8, 5.6), cou: (8.0, 7.5), fort: (4.0, 2.7), tete: (9.0, 2.8, 1.9, 0.85), poil: rvb(0x7a6250), crin: rvb(0x3a2c26), ventre: rvb(0xa8917a) };
const CHIEN: Bete = Bete { sorte: Sorte::Chien, dos: 8.0, patte: (5.5, 1.10), gros: (2.2, 2.6), cou: (3.4, 2.2), fort: (1.9, 1.6), tete: (4.6, 2.05, 1.15, 0.35), poil: rvb(0x7d4a2e), crin: rvb(0x3f281c), ventre: rvb(0xc4ad8c) };
const LOUP: Bete = Bete { sorte: Sorte::Loup, dos: 11.5, patte: (7.6, 1.40), gros: (3.2, 3.8), cou: (3.0, 4.0), fort: (3.2, 2.4), tete: (6.6, 2.6, 1.25, 0.30), poil: rvb(0x6f707c), crin: rvb(0x45454f), ventre: rvb(0xa8a49e) };
const OURS: Bete = Bete { sorte: Sorte::Ours, dos: 15.0, patte: (7.0, 2.90), gros: (6.8, 7.2), cou: (0.5, 6.0), fort: (5.6, 4.0), tete: (8.4, 4.2, 2.1, 0.35), poil: rvb(0x5f4029), crin: rvb(0x3f281c), ventre: rvb(0x4d3322) };
const CERF: Bete = Bete { sorte: Sorte::Cerf(false), dos: 12.5, patte: (14.0, 1.15), gros: (3.4, 4.1), cou: (9.5, 5.0), fort: (2.6, 1.7), tete: (6.2, 2.1, 1.15, 0.70), poil: rvb(0xa06a3e), crin: rvb(0x6a4428), ventre: rvb(0xd2b48c) };
/// Trop maigre et trop haute sur pattes, couleur d'os.
const BLEME: Bete = Bete { sorte: Sorte::Bleme, dos: 15.5, patte: (16.0, 1.05), gros: (2.7, 3.7), cou: (4.0, 8.0), fort: (2.1, 1.5), tete: (9.0, 2.2, 1.1, 0.55), poil: rvb(0xc4d4d8), crin: rvb(0x8ba6b8), ventre: rvb(0x9fb6c2) };
const COCHON: Bete = Bete { sorte: Sorte::Cochon, dos: 8.0, patte: (3.4, 1.35), gros: (4.0, 4.1), cou: (-0.6, 3.6), fort: (3.4, 2.8), tete: (4.6, 2.7, 1.55, 0.35), poil: rvb(0xcf9a88), crin: rvb(0xa06a5e), ventre: rvb(0xa87a68) };
const POULE: Bete = Bete { sorte: Sorte::Poule, dos: 3.0, patte: (2.2, 0.0), gros: (1.9, 1.9), cou: (0.0, 0.0), fort: (0.0, 0.0), tete: (0.0, 0.0, 0.0, 0.0), poil: rvb(0xbc6a34), crin: rvb(0x8a4526), ventre: rvb(0x8a4824) };

impl Bete {
    pub fn de(sorte: Sorte) -> Bete { match sorte { Sorte::Cheval => CHEVAL, Sorte::Mule => MULE, Sorte::Chien => CHIEN, Sorte::Loup => LOUP, Sorte::Ours => OURS, Sorte::Cerf(_) => Bete { sorte, ..CERF }, Sorte::Bleme => BLEME, Sorte::Cochon => COCHON, Sorte::Poule => POULE } }
    pub fn robe(self, poil: Teinte, crin: Teinte) -> Bete { Bete { poil, crin, ventre: if self.sorte == Sorte::Chien { meler(poil, rvb(0xe0d2b8), 0.45) } else { eclairer(poil, 0.86) }, ..self } }
    /// Ce qu'elle tient de place au sol, en mètres : en travers, puis de la queue au nez.
    pub fn place(&self) -> Vec2 { Vec2::new(self.gros.0 * 2.0, self.dos + self.gros.1 * 2.0) * PX }
    /// À quelle hauteur on la monte.
    pub fn selle(&self) -> f32 { (self.patte.0 + 2.0 * self.gros.1 - 12.6) * PX }
    /// Combien de mètres elle avance pendant que ses pattes font un tour.
    pub fn foulee(&self, allure: u8) -> f32 { (self.patte.0 + self.gros.1 * 0.5) * if allure > 1 { 4.6 } else { 2.5 } * PX }
}

/// Une bête, dans cette pose. Des seaux : c'est qu'elle est chargée.
pub fn peindre(k: &Bete, p: &Pose) -> Toile {
    let mort = matches!(p.tenue, Tenue::Tombe(_));
    let tour = Quat::from_rotation_y(p.cote as f32 / 16.0 * TAU);
    let mut t = match k.sorte { Sorte::Poule => Toile::neuve((20, 20), (10, 15), DEBOUT, tour), _ if mort => Toile::neuve((76, 64), (38, 36), COUCHE, tour), _ => Toile::neuve((76, 72), (38, 56), DEBOUT, tour) };
    if k.sorte == Sorte::Poule { poule(&mut t, k, p); } else if mort {
        // Sur le flanc, elle tourne autour de son milieu, pas de ses sabots.
        t.sous(Vec3::new((k.patte.0 + k.gros.1) * 0.7, k.gros.0, 0.0), Quat::from_rotation_z(1.50), |t| quadrupede(t, k, p, true));
    } else { quadrupede(&mut t, k, p, false); }
    t.finir();
    t
}

const TRONC: u8 = 1;
const COU: u8 = 2;
const TETE: u8 = 3;
const PATTES: [u8; 4] = [4, 5, 6, 7];
const QUEUE: u8 = 8;
const HARNAIS: u8 = 9;

fn quadrupede(t: &mut Toile, k: &Bete, p: &Pose, mort: bool) {
    let v = Vec3::new;
    let &Bete { sorte, dos, patte: (patte, fin), gros: (large, haut), cou, fort, tete, poil, crin, ventre } = k;
    let sabot = matches!(sorte, Sorte::Cheval | Sorte::Mule | Sorte::Cerf(_) | Sorte::Cochon);
    let monture = matches!(sorte, Sorte::Cheval | Sorte::Mule);
    let phase = p.pas as f32 / 8.0 * TAU;
    let ample = if mort { 0.0 } else { [0.0, 0.38, 0.66][p.allure.min(2) as usize] };
    // Au pas, le corps se balance ; au galop, il se cabre et retombe.
    let saut = if p.allure > 1 { 1.1 * (phase + 0.6).sin().max(0.0) } else if p.allure == 1 { 0.45 * (2.0 * phase).cos() } else { 0.0 };
    let milieu = patte + haut * 0.86;
    let bascule = if p.allure > 1 { 0.07 * phase.cos() } else { 0.0 };
    t.sous(Vec3::Y * saut, Quat::from_rotation_x(bascule), |t| {
        // Les pattes : devant à droite, devant à gauche, derrière à droite, derrière à gauche.
        for (n, (x, z, temps)) in [(-1.0, 1.0, 0.0), (1.0, 1.0, 0.5), (-1.0, -1.0, if p.allure > 1 { 0.42 } else { 0.72 }), (1.0, -1.0, if p.allure > 1 { 0.55 } else { 0.22 })].into_iter().enumerate() {
            let temps = if p.allure > 1 && z > 0.0 { temps * 0.28 } else { temps };
            let f = phase + temps * TAU;
            let (a, b) = (-ample * f.sin(), ample * 1.7 * f.cos().max(0.0));
            let derriere = z < 0.0;
            let (a0, b0) = if mort { (0.10 * z + 0.12 * x, 0.25 * z) } else if derriere { (0.24, -0.26) } else { (0.0, 0.0) };
            let (cuisse, canon) = (patte * 0.52, patte * 0.52);
            let ton = eclairer(poil, if derriere { 0.94 } else { 0.97 });
            let bas = match sorte { Sorte::Cheval if sort(n as i32, (poil[0] * 255.0) as i32, 3) > 0.62 => rvb(0xe4dccd), Sorte::Cheval | Sorte::Mule => meler(poil, crin, 0.75), Sorte::Loup | Sorte::Chien => ventre, Sorte::Ours => crin, _ => eclairer(poil, 0.88) };
            t.part(PATTES[n]).sous(v(x * large * if mort { 0.25 } else { 0.56 }, patte + haut * 0.30, z * dos * 0.46 - if derriere { haut * 0.10 } else { 0.0 }), Quat::from_rotation_x(a + a0), |t| {
                t.membre(Vec3::Y * haut * 0.10, Vec3::Y * -(cuisse + haut * 0.24), (fin + haut * if derriere { 0.34 } else { 0.20 }, fin), |u| if u > 0.86 { eclairer(ton, 0.92) } else { ton });
                t.sous(Vec3::Y * -(cuisse + haut * 0.24), Quat::from_rotation_x(b + b0), |t| {
                    t.membre(Vec3::ZERO, Vec3::Y * -canon * 0.82, (fin, fin * 0.80), |u| if u > 0.45 { bas } else { ton });
                    if sabot { t.fut(Vec3::Y * -canon, (fin * 1.20, fin * 0.95), 1.0, canon * 0.24, |_| Some(if monture { rvb(0x3a2e30) } else { NOIR })); } else { t.oeuf(v(0.0, -canon * 0.88, fin * 0.5), v(fin * 1.10, fin * 0.80, fin * 1.5), |_| Some(bas)); }
                });
            });
        }
        // Le tronc : le poitrail, le ventre, la croupe. Dessous, la robe s'éclaircit ou s'assombrit.
        t.part(TRONC);
        let robe = |q: Vec3| -> Teinte {
            let y = (q.y - milieu) / haut;
            match sorte {
                Sorte::Bleme if q.z.abs() < dos * 0.42 && y < 0.42 && y > -0.75 && (q.z * 0.55).rem_euclid(1.0) < 0.42 => crin,
                Sorte::Bleme if y > 0.80 => crin,
                Sorte::Cerf(_) if q.z < -dos * 0.62 && y > -0.35 && q.x.abs() < large * 0.62 => rvb(0xe8dcc4),
                Sorte::Loup | Sorte::Ours if y > 0.52 => crin,
                Sorte::Mule if q.x.abs() < 0.8 && y > 0.6 => crin,
                _ if y < if sorte == Sorte::Cochon { -0.45 } else { -0.52 } => ventre,
                _ => poil,
            }
        };
        t.oeuf(v(0.0, milieu, 0.0), v(large * 0.96, haut * 0.92, dos * 0.62), |q| Some(robe(q)));
        t.oeuf(v(0.0, milieu + haut * 0.05, dos * 0.42), v(large * 0.94, haut * 1.02, haut * 0.92), |q| Some(robe(q)));
        t.oeuf(v(0.0, milieu + haut * 0.10, -dos * 0.44), v(large, haut * 0.98, haut * 0.98), |q| Some(robe(q)));
        if sorte == Sorte::Ours { t.oeuf(v(0.0, milieu + haut * 0.62, dos * 0.30), v(large * 0.72, haut * 0.62, haut * 0.8), |q| Some(robe(q))); }
        self::queue(t, k, p, milieu, ample, phase);

        // Le cou et la tête, qui hochent avec le pas.
        let hoche = if mort { 0.10 } else if p.pas & 4 != 0 && ample == 0.0 { 0.05 } else { 0.10 * ample / 0.38 * (2.0 * phase).sin() };
        let garrot = v(0.0, milieu + haut * 0.42, dos * 0.50);
        // Elle nous montre sa tête plutôt que sa nuque, comme les gens.
        t.lever(garrot, if mort { 0.0 } else { -0.22 }, |t| t.sous(Vec3::ZERO, Quat::from_rotation_x(hoche), |t| {
            let nuque = v(0.0, cou.0, cou.1);
            t.part(if monture || matches!(sorte, Sorte::Cerf(_) | Sorte::Bleme) { TRONC } else { COU }).membre(v(0.0, -haut * 0.22, -0.4), nuque, fort, |_| poil);
            if sorte == Sorte::Loup { t.oeuf(nuque * 0.42 - Vec3::Y * 0.4, v(large * 1.06, haut * 0.98, haut * 0.80), |q| Some(if q.y > nuque.y * 0.42 + haut * 0.30 { crin } else if q.y < -haut * 0.25 { ventre } else { poil })); }
            if monture {
                // La crinière tombe d'un côté, et se dresse un peu sur la nuque.
                t.part(COU);
                for n in 0..=6 { let u = n as f32 / 6.0; let m = v(0.0, -haut * 0.05, -1.0).lerp(nuque, u) + v(0.0, 1.5 - 0.5 * u, -fort.0 * 0.55 * (1.0 - u) - fort.1 * 0.75); t.boule(m, if sorte == Sorte::Mule { 1.0 } else { 1.5 }, if n % 2 == 0 { crin } else { eclairer(crin, 1.35) }); }
                if sorte == Sorte::Cheval { t.oeuf(nuque * 0.55 + v(fort.0 * 0.72, 0.6, -1.4), v(0.9, 3.6, 2.2), |q| Some(if (q.z * 1.4).rem_euclid(2.0) < 1.0 { crin } else { eclairer(crin, 1.35) })); }
            }
            self::tete(t, k, nuque + v(0.0, 0.4, 0.4), tete.3 + if mort { 0.25 } else { 0.0 }, mort);
        }));
        if monture && !mort { harnacher(t, k, p.seaux, milieu); }
    });
}

fn queue(t: &mut Toile, k: &Bete, p: &Pose, milieu: f32, ample: f32, phase: f32) {
    let v = Vec3::new;
    let &Bete { sorte, dos, gros: (_, haut), poil, crin, ventre, .. } = k;
    let pied = v(0.0, milieu + haut * 0.62, -dos * 0.44 - haut * 0.86);
    // Une mouche passe : la queue bat, même à l'arrêt.
    let bat = if ample > 0.0 { 0.16 * phase.sin() } else if p.pas & 4 != 0 { 0.22 } else { 0.0 };
    t.part(QUEUE).sous(pied, Quat::from_rotation_z(bat) * Quat::from_rotation_x(if ample > 0.5 { 0.75 } else { 0.0 }), |t| match sorte {
        Sorte::Cheval => { t.membre(v(0.0, 0.4, 0.6), v(0.0, -2.0, -2.2), (1.2, 1.9), |_| crin); t.membre(v(0.0, -2.0, -2.2), v(0.0, -12.5, -2.6), (1.9, 0.8), |u| if (u * 5.0) as i32 % 2 == 0 { crin } else { eclairer(crin, 1.35) }); }
        Sorte::Mule => { t.membre(Vec3::Z * 0.4, v(0.0, -6.0, -1.2), (0.8, 0.6), |_| poil); t.membre(v(0.0, -6.0, -1.2), v(0.0, -9.5, -1.4), (1.2, 0.7), |_| crin); }
        Sorte::Chien => { t.membre(Vec3::ZERO, v(0.0, 2.6, -1.8), (0.9, 0.8), |_| poil); t.membre(v(0.0, 2.6, -1.8), v(0.0, 4.4, -1.0), (0.8, 0.6), |_| crin); }
        Sorte::Loup => { t.membre(Vec3::ZERO, v(0.0, -3.4, -2.4), (1.3, 1.9), |_| poil); t.membre(v(0.0, -3.4, -2.4), v(0.0, -7.4, -2.8), (1.9, 0.8), |u| if u > 0.5 { crin } else { poil }); }
        Sorte::Ours => t.boule(v(0.0, -0.6, 0.2), 1.6, crin),
        Sorte::Cerf(_) => { t.membre(Vec3::ZERO, v(0.0, -2.4, -0.9), (1.0, 0.7), |u| if u > 0.6 { ventre } else { crin }); }
        Sorte::Bleme => { t.membre(Vec3::ZERO, v(0.0, -4.5, -4.0), (0.9, 0.7), |_| poil); t.membre(v(0.0, -4.5, -4.0), v(0.0, -11.0, -5.0), (0.7, 0.4), |_| crin); }
        Sorte::Cochon => { t.ligne(v(0.0, -1.0, 0.0), v(0.6, -0.4, -1.6), &[crin]); t.ligne(v(0.6, -0.4, -1.6), v(-0.6, 0.8, -1.8), &[crin]); }
        Sorte::Poule => {}
    });
}

/// La tête, au bout du cou. Elle pique du nez de `pique`.
fn tete(t: &mut Toile, k: &Bete, ou: Vec3, pique: f32, mort: bool) {
    let v = Vec3::new;
    let &Bete { sorte, tete: (long, front, nez, _), poil, crin, ventre, .. } = k;
    t.part(TETE).sous(ou, Quat::from_rotation_x(pique), |t| {
        let sombre = eclairer(poil, 0.84);
        match sorte {
            Sorte::Cheval | Sorte::Mule | Sorte::Cerf(_) | Sorte::Bleme => {
                t.oeuf(v(0.0, 0.0, front * 0.2), v(front * 0.82, front, front * 1.15), |_| Some(poil));
                let liste = sorte == Sorte::Cheval && sort((poil[1] * 255.0) as i32, 7, 5) > 0.45;
                t.membre(v(0.0, -0.2, front * 0.5), v(0.0, -0.5, long - nez), (front * 0.72, nez), |u| match sorte { Sorte::Mule if u > 0.62 => rvb(0xcbb9a2), Sorte::Cerf(_) if u > 0.70 => ventre, Sorte::Cheval if u > 0.74 => meler(poil, NOIR, 0.55), Sorte::Bleme if u > 0.5 => crin, _ => poil });
                if liste { t.membre(v(0.0, front * 0.62, front * 0.7), v(0.0, nez * 0.62, long - nez * 1.6), (0.7, 0.5), |_| rvb(0xe8e0d0)); }
                t.oeuf(v(0.0, -0.3, long - nez * 0.3), v(nez * 0.80, nez * 0.74, nez * 0.55), |_| Some(match sorte { Sorte::Mule => rvb(0x5a4a48), Sorte::Bleme => rvb(0x5a6c7c), _ => NOIR }));
            }
            _ => {
                t.oeuf(Vec3::ZERO, v(front, front * 0.94, front * 1.02), |q| Some(match sorte { Sorte::Loup if q.y < -front * 0.25 => ventre, Sorte::Loup if q.y > front * 0.45 => crin, _ => poil }));
                t.membre(v(0.0, -front * 0.22, front * 0.5), v(0.0, -front * 0.34, long - nez), (front * 0.62, nez), |_| match sorte { Sorte::Loup | Sorte::Chien => ventre, Sorte::Ours => rvb(0x9a7450), _ => sombre });
                // Une truffe, ou un groin et ses deux trous.
                if sorte == Sorte::Cochon { t.fut(v(0.0, -front * 0.34 - nez * 0.9, long - 0.6), (nez, nez), 0.8, nez * 1.8, |_| Some(rvb(0xe0ac9a))); t.touches(Vec3::ZERO, v(0.0, -front * 0.34, long + 0.6), &[(-1, 0), (1, 0)], rvb(0x7a4640)); }
                else { t.oeuf(v(0.0, -front * 0.20, long - nez * 0.2), v(nez * 0.62, nez * 0.56, nez * 0.5), |_| Some(NOIR)); }
            }
        }
        // Les oreilles.
        for x in [-1.0, 1.0] {
            let pied = v(x * front * 0.55, front * 0.66, -front * 0.15);
            match sorte {
                Sorte::Cheval => t.membre(pied, pied + v(x * 0.4, 2.8, -0.9), (0.95, 0.4), |u| if u > 0.5 { crin } else { poil }),
                Sorte::Mule => t.membre(pied, pied + v(x * 1.3, 5.6, -2.2), (1.05, 0.5), |u| if u > 0.6 { crin } else { poil }),
                Sorte::Cerf(_) => t.membre(pied, pied + v(x * 2.8, 1.4, -1.4), (0.9, 0.4), |_| sombre),
                Sorte::Bleme => t.membre(pied, pied + v(x * 0.6, 2.6, -2.2), (0.7, 0.3), |_| crin),
                Sorte::Loup => t.membre(pied, pied + v(x * 0.3, 2.3, -0.5), (1.0, 0.35), |_| crin),
                Sorte::Chien => t.membre(pied, pied + v(x * 1.2, -1.9, -0.3), (0.95, 0.7), |_| crin),
                Sorte::Ours => t.boule(pied + Vec3::Y * 0.5, 1.35, crin),
                Sorte::Cochon => t.membre(pied, pied + v(x * 0.7, 0.9, 1.7), (1.0, 0.5), |_| crin),
                Sorte::Poule => {}
            }
        }
        if sorte == Sorte::Cheval { t.membre(v(0.0, front * 0.9, -0.4), v(0.4, front * 0.35, front * 1.25), (1.1, 0.5), |_| crin); }
        if let Sorte::Cerf(true) = sorte {
            // La ramure : deux perches qui s'ouvrent, et leurs andouillers.
            for x in [-1.0, 1.0] {
                // Un peu décalées, pour qu'on en compte deux de profil aussi.
                let z = x * 1.4;
                let (a, b, c) = (v(x * 0.9, front * 0.8, -0.6), v(x * 4.4, front + 3.6, z - 2.6), v(x * 4.6, front + 9.0, z * 1.8));
                for (d, f) in [(a, b), (b, c), (a.lerp(b, 0.35), v(x * 2.6, front + 4.2, z + 3.0)), (b, v(x * 7.0, front + 5.8, z * 2.0)), (b.lerp(c, 0.5), v(x * 7.2, front + 9.6, z * 2.0 - 1.8))] { t.ligne(d, f, &[OS, eclairer(OS, 0.62)]); }
            }
        }
        // Un œil de chaque côté.
        let pique_l_oeil = if matches!(sorte, Sorte::Loup | Sorte::Chien | Sorte::Ours | Sorte::Cochon) { v(front * 0.52, front * 0.18, front * 0.84) } else { v(front * 0.74, front * 0.22, front * 0.75) };
        for x in [-1.0, 1.0] {
            let ou = pique_l_oeil * v(x, 1.0, 1.0);
            let ton = if mort { eclairer(poil, 0.5) } else { match sorte { Sorte::Loup => rvb(0xe8b84a), Sorte::Bleme => rvb(0x1a2030), _ => rvb(0x17111a) } };
            t.touches(Vec3::ZERO, ou, if sorte == Sorte::Bleme { &[(0, 0), (0, 1), (1, 0)] } else { &[(0, 0)] }, ton);
        }
    });
}

/// La selle et la bride d'un cheval ; le bât d'une mule, et ses ballots quand elle est chargée.
fn harnacher(t: &mut Toile, k: &Bete, charge: bool, milieu: f32) {
    let v = Vec3::new;
    let (large, haut) = k.gros;
    let tapis = if k.sorte == Sorte::Mule { rvb(0x8a7a4a) } else { rvb(0x9a3c30) };
    t.part(HARNAIS);
    t.oeuf(v(0.0, milieu + 0.4, -0.8), v(large * 1.06, haut * 1.0, 4.6), |q| (q.y > milieu - haut * 0.18).then(|| if q.y < milieu - haut * 0.02 || (q.z + 0.8).abs() > 3.5 { rvb(0xd9a441) } else { tapis }));
    t.oeuf(v(0.0, milieu, 1.4), v(large * 1.02, haut * 0.96, 0.8), |_| Some(CUIR));
    t.oeuf(v(0.0, milieu + haut * 0.92, -0.8), v(large * 0.60, haut * 0.26, 3.3), |_| Some(eclairer(CUIR, 1.25)));
    for z in [-3.6, 2.2] { t.oeuf(v(0.0, milieu + haut * 1.12, z), v(large * 0.42, haut * 0.24, 0.9), |_| Some(eclairer(CUIR, 1.05))); }
    if charge { for x in [-1.0, 1.0] {
        t.part(HARNAIS + 1 + (x > 0.0) as u8).oeuf(v(x * (large + 2.6), milieu + 1.6, -0.8), v(3.6, 4.8, 6.4), |q| Some(if (q.z + 3.6).abs() < 0.6 || (q.z - 2.0).abs() < 0.6 { CUIR } else { rvb(0xc9a871) }));
    } }
}

fn poule(t: &mut Toile, k: &Bete, p: &Pose) {
    let v = Vec3::new;
    let picore = p.penche > 0;
    let pas = if p.allure > 0 { (p.pas as f32 / 8.0 * TAU).sin() * 1.3 } else { 0.0 };
    let y = 3.9;
    for x in [-0.8, 0.8f32] { t.part(PATTES[(x > 0.0) as usize]).ligne(v(x, 2.6, 0.0), v(x, 0.0, x.signum() * pas), &[rvb(0xd08a3a)]); }
    t.part(TRONC).sous(v(0.0, y, 0.0), Quat::from_rotation_x(if picore { 0.45 } else { -0.12 }), |t| {
        t.oeuf(Vec3::ZERO, v(1.9, 1.9, 2.9), |q| Some(if q.x.abs() > 1.05 && q.y > -0.9 && q.z < 1.0 { k.crin } else { k.poil }));
        t.membre(v(0.0, 0.5, -2.0), v(0.0, 2.7, -3.3), (1.1, 0.8), |u| if u > 0.5 { eclairer(k.crin, 0.8) } else { k.crin });
    });
    // Le cou se tend pour marcher, et le bec cherche le grain.
    let tete = if picore { v(0.0, 1.7, 3.6) } else { v(0.0, 7.0, 2.4 + if p.allure > 0 && p.pas & 2 != 0 { 0.8 } else { 0.0 }) };
    t.membre(v(0.0, y + 0.5, 1.4), tete, (1.25, 0.95), |_| eclairer(k.poil, 1.06));
    t.part(TETE).boule(tete, 1.15, eclairer(k.poil, 1.06));
    let bec = if picore { v(0.0, -1.0, 0.8) } else { v(0.0, -0.1, 1.5) };
    t.ligne(tete + bec * 0.9, tete + bec * 1.2, &[rvb(0xe8a83c)]);
    t.ligne(tete + v(0.0, 1.2, -0.3), tete + v(0.0, 1.2, 0.7), &[rvb(0xc03a2a)]);
    if !picore { t.touches(tete, tete + v(0.0, -0.9, 0.9), &[(0, 0)], rvb(0xc03a2a)); }
}

#[cfg(test)]
mod tests {
    use super::{super::corps::tests::planche, *};

    /// `cargo test planche -- --ignored` peint tout le bétail dans le dossier temporaire.
    #[test]
    #[ignore = "peint des images à regarder"]
    fn planche_des_betes() {
        let tous = [Sorte::Cheval, Sorte::Mule, Sorte::Cerf(true), Sorte::Cerf(false), Sorte::Bleme, Sorte::Ours, Sorte::Loup, Sorte::Chien, Sorte::Cochon].map(Bete::de);
        planche("betes-debout", 10, tous.iter().flat_map(|k| (0..8).map(|c| peindre(k, &Pose { cote: c * 2, seaux: true, ..default() })).chain([3, 11].map(|c| peindre(k, &Pose { cote: c, tenue: Tenue::Tombe(5), ..default() })))).collect(), (76, 72));
        planche("betes-pas", 16, tous.iter().flat_map(|k| (0..8).map(|n| peindre(k, &Pose { cote: 4, pas: n, allure: 1, ..default() })).chain((0..8).map(|n| peindre(k, &Pose { cote: 4, pas: n, allure: 2, ..default() })))).collect(), (76, 72));
        let k = Bete::de(Sorte::Poule);
        planche("poules", 16, (0..16).map(|c| peindre(&k, &Pose { cote: c, ..default() })).chain((0..16).map(|c| peindre(&k, &Pose { cote: c, penche: 1, ..default() }))).chain((0..16).map(|c| peindre(&k, &Pose { cote: 4, pas: c % 8, allure: 1, ..default() }))).collect(), (20, 20));
    }
}
