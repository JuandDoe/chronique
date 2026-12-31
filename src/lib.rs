#![doc = include_str!("wiki/accueil.md")]

pub mod alea;
#[cfg(feature = "sqlite")]
pub mod base;
pub mod bulle;
pub mod correspondance;
pub mod export;
pub mod grand;
pub mod incarnation;
pub mod modele;
pub mod noms;
pub mod observatoire;
pub mod retour;
pub mod serveur;
pub mod sim;
pub mod terminal;
pub mod textes;
pub mod traduire;
pub mod vivant;
/// Les pages du wiki. Elles n'existent que dans la documentation : le programme ne les contient pas.
#[cfg(doc)]
pub mod wiki {
    #[doc = include_str!("wiki/jouer.md")]
    pub mod jouer {}
    #[doc = include_str!("wiki/regarder.md")]
    pub mod regarder {}
    #[doc = include_str!("wiki/grand.md")]
    pub mod grand {}
    #[doc = include_str!("wiki/histoires.md")]
    pub mod histoires {}
    #[doc = include_str!("wiki/causes.md")]
    pub mod causes {}
    #[doc = include_str!("wiki/organique.md")]
    pub mod organique {}
    #[doc = include_str!("wiki/matiere.md")]
    pub mod matiere {}
    #[doc = include_str!("wiki/usages.md")]
    pub mod usages {}
    #[doc = include_str!("wiki/or.md")]
    pub mod or {}
    #[doc = include_str!("wiki/hasard.md")]
    pub mod hasard {}
    #[doc = include_str!("wiki/lois.md")]
    pub mod lois {}
    #[doc = include_str!("wiki/decisions.md")]
    pub mod decisions {}
    #[doc = include_str!("wiki/passage.md")]
    pub mod passage {}
}
