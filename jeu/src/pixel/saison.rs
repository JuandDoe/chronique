//! Ce que le mois change à tout ce qui pousse. Un jour de jeu fait un mois : on voit le blé lever, mûrir et tomber en une semaine.

use super::glaise::*;
use chronique::modele::Terrain;

/// Le mois, de janvier (0) à décembre (11), et s'il a neigé.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Saison { pub mois: i32, pub neige: bool }

impl Saison {
    /// Le monde compte les mois finis : on vit donc celui d'après, comme le dit le calendrier du joueur.
    pub fn de(b: &chronique::bulle::Bulle) -> Saison { Saison { mois: (b.w.date + 1).rem_euclid(12), neige: b.enneige() } }
    /// L'hiver, on sort les bonnets et les manteaux.
    pub fn hiver(self) -> bool { self.neige || matches!(self.mois, 10 | 11 | 0 | 1) }
    /// Cinq verts, du creux à la pointe : frais au printemps, pleins l'été, roussis à l'automne.
    pub fn herbe(self, t: Terrain) -> [Teinte; 5] {
        let v = match t {
            Terrain::Plaine => [0x22392a, 0x33502c, 0x476632, 0x64813a, 0x93a552],
            Terrain::Vallee => [0x1d3a2c, 0x2b5230, 0x3e6a36, 0x5c853f, 0x8ea853],
            Terrain::Cote => [0x2c4038, 0x42583c, 0x5a6e44, 0x7a8a50, 0xa9ac68],
            Terrain::Montagne => [0x1f372e, 0x304b34, 0x46633a, 0x657e45, 0x939f5a],
            Terrain::Foret => [0x14302a, 0x20432d, 0x305833, 0x4a723b, 0x7c944b],
        }.map(rvb);
        let (vers, k) = match self.mois { 2 => (0x6f7440, 0.22), 3 | 4 => (0x6fa03c, 0.26), 5 => (0x5f9038, 0.12), 7 => (0x8a8440, 0.16), 8 => (0x95823f, 0.26), 9 => (0x8c6c38, 0.34), 10 => (0x745a3a, 0.44), 11 | 0 | 1 => (0x6c6846, 0.40), _ => (0, 0.0) };
        [0.6, 0.8, 1.0, 1.0, 1.0].iter().zip(v).map(|(p, c)| { let (a, b) = (c, rvb(vers)); let clair = |c: Teinte| 0.3 * c[0] + 0.6 * c[1] + 0.1 * c[2]; meler(a, eclairer(b, clair(a) / clair(b).max(0.01)), k * p) }).collect::<Vec<_>>().try_into().unwrap_or(v)
    }
    /// Six pixels d'un sillon, de la crête au creux.
    pub fn sillon(self, k: usize) -> Teinte {
        let c = match self.mois {
            // La terre nue, puis verte, puis sous le blé mûr, puis les chaumes.
            3 | 4 => [0x6d5a3a, 0x5d4a30, 0x4c3a28, 0x3e2d22, 0x33241d, 0x46372a],
            5..=7 => [0x7c5f34, 0x6c502d, 0x5a4128, 0x4a3422, 0x3d2a1e, 0x533b26],
            8 | 9 => [0xa98a4e, 0x8a6c3e, 0x6b5133, 0x523c28, 0x45311f, 0x6b5133],
            _ => [0x7d5f45, 0x694c37, 0x553c2d, 0x432e25, 0x36241f, 0x4c3529],
        };
        rvb(c[k.min(5)])
    }
    /// Ce qui lève dans les champs avant d'être du blé.
    pub fn semis(self) -> Option<Teinte> { match self.mois { 2 => Some(rvb(0x6f8a3e)), 3 | 4 => Some(rvb(0x7fa043)), 8 | 9 => Some(rvb(0xcaa75c)), _ => None } }
    /// Ce qu'on a déjà coupé d'un champ, de rien à tout, et les gerbes qui y sèchent encore.
    pub fn moisson(self) -> f32 { match self.mois { 8 => 0.5, 9 => 1.0, _ => 0.0 } }
    /// Le blé : sa hauteur, le pied et l'épi. Rien quand il est moissonné ; en septembre, il l'est à moitié.
    pub fn ble(self) -> Option<(f32, Teinte, Teinte)> {
        match self.mois { 4 => Some((0.42, rvb(0x3f5a2a), rvb(0x7fa043))), 5 => Some((0.80, rvb(0x4c662c), rvb(0xa3ad4c))), 6 => Some((0.95, rvb(0x7d6228), rvb(0xd2a648))), 7 | 8 => Some((0.92, rvb(0x86622a), rvb(0xe0b054))), _ => None }
    }
    /// Les fleurs des prés, quand il y en a.
    pub fn fleurs(self) -> Option<[Teinte; 4]> {
        match self.mois { 2 => Some([0xefe6d0, 0xe9c24f, 0xefe6d0, 0x9a7ab8]), 3 | 4 => Some([0xefe6d0, 0xe9c24f, 0xc98aa8, 0x8f7cc0]), 5 | 6 => Some([0xc4442e, 0xefe6d0, 0xe9c24f, 0x6f86c4]), 7 => Some([0xb0567c, 0xe3b04a, 0xefe6d0, 0x8a6ab0]), _ => None }.map(|v: [u32; 4]| v.map(rvb))
    }
    pub fn feuilles_mortes(self) -> f32 { match self.mois { 8 => 0.12, 9 => 0.75, 10 => 0.95, _ => 0.0 } }
}
