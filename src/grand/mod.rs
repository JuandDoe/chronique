//! Le grand monde : un continent où tout le monde existe, des premiers débarqués aux millions qui en descendent.
//!
//! Repères : `Taille` dit la grandeur du monde ; `relief.rs`, `climat.rs` et `eaux.rs` font la terre ; `des.rs` donne à chacun ses dés.

pub mod carte;
pub mod climat;
pub mod des;
pub mod eaux;
pub mod image;
pub mod relief;

/// Une case de la carte fait quatre points de côté : quatre kilomètres.
pub const PAS: usize = 4;

/// La grandeur d'un monde. Le village, c'est le petit monde de [`crate::sim`], celui qu'on joue.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Taille { Royaume, Continent, Monde }

impl Taille {
    pub const TOUTES: [Taille; 3] = [Taille::Royaume, Taille::Continent, Taille::Monde];
    pub fn nom(self) -> &'static str { match self { Taille::Royaume => "royaume", Taille::Continent => "continent", Taille::Monde => "monde" } }
    /// Largeur et hauteur de la carte. Un point fait un kilomètre.
    pub fn points(self) -> (usize, usize) { match self { Taille::Royaume => (768, 512), Taille::Continent => (2048, 1280), Taille::Monde => (4096, 2304) } }
    fn part_de_terre(self) -> f32 { match self { Taille::Royaume => 0.46, Taille::Continent => 0.44, Taille::Monde => 0.36 } }
}
