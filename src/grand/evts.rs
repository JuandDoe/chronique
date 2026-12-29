//! Ce qui arrive, et pourquoi. Un événement garde des nombres et ses causes ; les phrases se font quand quelqu'un les lit, dans `dits.rs`.
//!
//! Repères : `Evt`, `Genre` ; `Terre::arrive()` inscrit un événement après avoir vérifié que ses causes le précèdent.

use super::ames::{Aid, Date};

/// Le numéro d'un événement.
pub type Eid = u32;
pub const RIEN: u32 = u32::MAX;
pub const NULLE_PART: u16 = u16::MAX;

macro_rules! genres {
    ($($(#[$d:meta])* $g:ident $p:literal),* $(,)?) => {
        /// Ce qui peut arriver. Le nombre dit ce que cela pèse d'ordinaire, de 0 à 100.
        #[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Default)]
        #[repr(u8)]
        pub enum Genre { #[default] $($(#[$d])* $g),* }
        impl Genre {
            pub const TOUS: &'static [Genre] = &[$(Genre::$g),*];
            pub fn poids(self) -> u8 { match self { $(Genre::$g => $p),* } }
        }
    };
}
genres! {
    /// Quelques centaines de gens posent le pied sur une terre vide.
    Debarquement 100,
    /// Des familles partent faire un village ailleurs.
    Fondation 12,
    /// Plus personne n'y habite.
    Abandon 30,
    /// Des gens cessent de se dire du même pays.
    Peuple 55,
    /// Dans tout un pays, les greniers sont vides. `n` : combien en meurent, et ce qui restait dans l'assiette.
    Famine 45,
    /// Quelqu'un parle plus fort que les autres, et le village l'écoute.
    Chef 6,
    /// Un village plie devant un seigneur. `n` : les morts, et 1 s'il a fallu se battre.
    Soumission 3,
    /// Un seigneur jure à un autre.
    Hommage 14,
    /// Il ne jure plus.
    Rupture 26,
    Titre 18,
    /// On l'appelle roi.
    Couronne 62,
    Empire 88,
    /// Quelqu'un succède à quelqu'un. `n` : la terre, et l'âge de l'héritier.
    Heritage 8,
    Regence 22,
    Partage 14,
    /// Plus personne de cette maison. `n` : la maison, et les années qu'elle a duré.
    Extinction 26,
    Usurpation 24,
    /// Plus de tête : chaque vassal reprend sa parole. `n` : combien ils étaient, et les gens du royaume.
    Eclatement 50,
    Noces 10,
    /// Deux terres n'ont plus qu'un maître, parce que quelqu'un s'est marié.
    Union 34,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Evt {
    pub date: Date,
    pub genre: Genre,
    pub poids: u8,
    pub lieu: u16,
    pub autre: u16,
    pub qui: [Aid; 2],
    /// Les royaumes en cause.
    pub trones: [u16; 2],
    /// Ce qui se compte : des morts, des hommes, des années. Chaque genre dit quoi.
    pub n: [i32; 2],
    pub causes: [Eid; 3],
}

impl Default for Evt {
    fn default() -> Evt { Evt { date: 0, genre: Genre::Debarquement, poids: 0, lieu: NULLE_PART, autre: NULLE_PART, qui: [0; 2], trones: [NULLE_PART; 2], n: [0; 2], causes: [RIEN; 3] } }
}

impl Evt {
    pub fn new(genre: Genre) -> Evt { Evt { genre, poids: genre.poids(), ..Evt::default() } }
    pub fn a(mut self, lieu: usize) -> Evt { self.lieu = lieu as u16; self }
    pub fn vers(mut self, lieu: usize) -> Evt { self.autre = lieu as u16; self }
    pub fn qui(mut self, p: Aid) -> Evt { self.qui[(self.qui[0] != 0) as usize] = p; self }
    pub fn trone(mut self, f: usize) -> Evt { self.trones[(self.trones[0] != NULLE_PART) as usize] = f as u16; self }
    pub fn n(mut self, a: i32, b: i32) -> Evt { self.n = [a, b]; self }
    pub fn pese(mut self, p: i32) -> Evt { self.poids = p.clamp(0, 255) as u8; self }
    /// Une cause de plus. Au-delà de trois, on garde les premières dites.
    pub fn car(mut self, c: impl Into<Option<Eid>>) -> Evt {
        if let Some(c) = c.into() { if c != RIEN && !self.causes.contains(&c) { if let Some(k) = self.causes.iter().position(|&x| x == RIEN) { self.causes[k] = c; } } }
        self
    }
    pub fn pourquoi(&self) -> impl Iterator<Item = Eid> + '_ { self.causes.iter().copied().filter(|&c| c != RIEN) }
}
