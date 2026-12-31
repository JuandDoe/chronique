//! La terre d'avant : le peuple qui marchait sur ces cases avant le débarquement, sa chute, et ce qu'il a laissé derrière lui.
//!
//! Repères : `Avant::dresser(graine, &carte)` pose tout d'un coup — un peuple, une date de chute, des sites — avec des dés à part, la règle `"avant"` à date fixe : rien de la simulation n'y entre, et elle n'y touche pas.
//! `SiteAvant` dit où est chaque site et sous quel nom ; `SorteAvant` ce qu'on y voit encore. Ni âme ni événement n'y naît : c'est ce que la terre gardait avant nous, pas de l'histoire.

use super::ames::{Date, DEBARQUEMENT};
use super::carte::Carte;
use super::des::{Cle, Des};
use super::garder::Garde;
use super::noms;
use super::peuples::gentile;
use super::Taille;
use std::collections::BTreeSet;

/// Ce qu'il reste d'un monde parti avant nous : son peuple, le jour de sa chute, et les sites qu'on voit encore.
#[derive(Clone, PartialEq, Debug)]
pub struct Avant {
    /// Comment on appellerait ces gens, si personne ne les avait oubliés.
    pub peuple: String,
    /// Le mois où leur monde s'est éteint : toujours avant le débarquement.
    pub chute: Date,
    /// Ce qu'ils ont laissé, sur la carte.
    pub sites: Vec<SiteAvant>,
}

/// Une chose d'avant, posée sur une case et toujours visible.
#[derive(Clone, PartialEq, Debug)]
pub struct SiteAvant {
    /// La case de la carte, en cases de quatre kilomètres.
    pub case: u32,
    pub sorte: SorteAvant,
    pub nom: String,
}

/// Ce qu'on voit encore, selon ce que c'était.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum SorteAvant { Ruine, Enceinte, Tombeau, Voie }

// Garde écrit à la main plutôt qu'avec `garde!` et `garde_choix!` : le module se déclare ainsi où le parent le met, sans dépendre de la portée des macros de `garder.rs`. Le format est le même : un octet pour le choix, puis les champs dans l'ordre.
impl Garde for SorteAvant {
    fn ecrire(&self, o: &mut Vec<u8>) { o.push(*self as u8); }
    fn lire(r: &mut &[u8]) -> Option<SorteAvant> { match u8::lire(r)? { 0 => Some(SorteAvant::Ruine), 1 => Some(SorteAvant::Enceinte), 2 => Some(SorteAvant::Tombeau), 3 => Some(SorteAvant::Voie), _ => None } }
}
impl Garde for SiteAvant {
    fn ecrire(&self, o: &mut Vec<u8>) { self.case.ecrire(o); self.sorte.ecrire(o); self.nom.ecrire(o); }
    fn lire(r: &mut &[u8]) -> Option<SiteAvant> { Some(SiteAvant { case: Garde::lire(r)?, sorte: Garde::lire(r)?, nom: Garde::lire(r)? }) }
}
impl Garde for Avant {
    fn ecrire(&self, o: &mut Vec<u8>) { self.peuple.ecrire(o); self.chute.ecrire(o); self.sites.ecrire(o); }
    fn lire(r: &mut &[u8]) -> Option<Avant> { Some(Avant { peuple: Garde::lire(r)?, chute: Garde::lire(r)?, sites: Garde::lire(r)? }) }
}

impl Avant {
    /// Le monde d'avant, dressé sur une carte : un peuple, sa chute, et des sites sur de la terre ferme, jamais deux sur la même case.
    ///
    /// Les dés viennent de `Cle::new(graine, "avant", 0)` : une règle que la simulation n'emploie nulle part, à une date fixe. En tirer ici ne déplace aucun dé de l'histoire, et le moment où l'on dresse n'y change rien : même graine, même carte, même monde d'avant.
    pub fn dresser(graine: u64, carte: &Carte) -> Avant {
        let cle = Cle::new(graine, "avant", 0);
        let mut d = cle.des();
        // Le peuple d'avant : un pays nommé dans sa façon à lui, et les gens qu'on en tire.
        let style = d.n(noms::STYLES as u32) as u8;
        let pays = noms::lieu(style, &mut d);
        let peuple = format!("les {}", gentile(&pays, d.brut()));
        // Sa chute : de deux à trois cent vingt ans avant le débarquement, jamais après.
        let chute = DEBARQUEMENT - d.entre(24, 12 * 320);
        // Autant de sites que la taille du monde en comporte, un peu au hasard.
        let vouloir: usize = (match carte.taille { Taille::Royaume => 9, Taille::Continent => 21, Taille::Monde => 39 }) + d.n(7) as usize;
        let mut pris: BTreeSet<u32> = BTreeSet::new();
        let mut noms_pris: BTreeSet<String> = BTreeSet::new();
        let mut sites: Vec<SiteAvant> = vec![];
        for n in 0..vouloir as u64 {
            // Chaque site tire ses dés pour lui, et à chaque essai les siens : les essais des autres n'y changent rien.
            let mut essai = 0u64;
            while essai < 2000 {
                let mut d = cle.pour2(n, essai);
                essai += 1;
                let i = d.n(carte.cases.len() as u32);
                let c = &carte.cases[i as usize];
                // De la terre ferme, et personne avant nous sur la même case.
                if !c.terre() || c.lac || pris.contains(&i) { continue; }
                let sorte = match d.n(100) { 0..=43 => SorteAvant::Ruine, 44..=67 => SorteAvant::Tombeau, 68..=86 => SorteAvant::Enceinte, _ => SorteAvant::Voie };
                let Some(nom) = nom_de_sorte(sorte, style, &mut d, &mut noms_pris) else { continue };
                pris.insert(i);
                sites.push(SiteAvant { case: i, sorte, nom });
                break;
            }
        }
        sites.sort_unstable_by_key(|s| s.case);
        Avant { peuple, chute, sites }
    }
}

/// Le nom d'un site, dans la façon de nommer du peuple d'avant, et jamais celui d'un autre site.
fn nom_de_sorte(sorte: SorteAvant, style: u8, d: &mut Des, pris: &mut BTreeSet<String>) -> Option<String> {
    for _ in 0..50 {
        let de = noms::de(&noms::lieu(style, d));
        let nom = match sorte {
            SorteAvant::Ruine => format!("les Ruines {de}"),
            SorteAvant::Enceinte => format!("l'Enceinte {de}"),
            SorteAvant::Tombeau => format!("le Tombeau {de}"),
            SorteAvant::Voie => format!("la Voie {de}"),
        };
        if pris.insert(nom.clone()) { return Some(nom); }
    }
    None
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Même graine, même carte : même monde d'avant, quel que soit le moment où on le dresse, et sans toucher aux dés des autres règles.
    #[test]
    fn la_meme_graine_redonne_le_meme_monde_d_avant() {
        let c = Carte::dresser(1, Taille::Royaume);
        assert_eq!(Avant::dresser(1, &c), Avant::dresser(1, &c));
        assert_ne!(Avant::dresser(1, &c), Avant::dresser(2, &c));
        let des = || Cle::new(1, "vivre", DEBARQUEMENT as i64).pour(9u64).brut();
        let avant = des();
        let _ = Avant::dresser(1, &c);
        assert_eq!(des(), avant);
    }

    /// Chaque site est sur une case qui existe, de terre, et hors des lacs.
    #[test]
    fn des_sites_sur_de_la_terre_ferme() {
        let c = Carte::dresser(2, Taille::Royaume);
        let a = Avant::dresser(2, &c);
        assert!(!a.sites.is_empty());
        for s in &a.sites {
            assert!((s.case as usize) < c.cases.len(), "la case {} n'existe pas", s.case);
            let k = &c.cases[s.case as usize];
            assert!(k.terre(), "{} est en mer", s.nom);
            assert!(!k.lac, "{} est dans un lac", s.nom);
        }
    }

    /// Deux sites ne se marchent jamais dessus, et deux sites ne portent jamais le même nom.
    #[test]
    fn jamais_deux_sites_sur_la_meme_case() {
        let c = Carte::dresser(3, Taille::Royaume);
        let a = Avant::dresser(3, &c);
        let cases: BTreeSet<u32> = a.sites.iter().map(|s| s.case).collect();
        assert_eq!(cases.len(), a.sites.len());
        let noms_vus: BTreeSet<&str> = a.sites.iter().map(|s| s.nom.as_str()).collect();
        assert_eq!(noms_vus.len(), a.sites.len());
        assert!(a.sites.iter().all(|s| !s.nom.is_empty()));
    }

    /// La chute est toujours antérieure au débarquement, de quelques années à quelques siècles.
    #[test]
    fn une_chute_toujours_avant_le_debarquement() {
        let c = Carte::dresser(4, Taille::Royaume);
        for g in [4u64, 5, 6, 7] {
            let a = Avant::dresser(g, &c);
            assert!(a.chute < DEBARQUEMENT, "graine {g} : une chute en {}", a.chute);
        }
    }

    /// Ce qui s'écrit se relit pareil, et un fichier coupé se refuse.
    #[test]
    fn un_monde_d_avant_se_garde_et_se_relit() {
        let c = Carte::dresser(5, Taille::Royaume);
        let a = Avant::dresser(5, &c);
        let mut o = vec![];
        a.ecrire(&mut o);
        assert_eq!(Avant::lire(&mut &o[..]), Some(a.clone()));
        assert!(Avant::lire(&mut &o[..o.len() - 1]).is_none());
        assert!(SorteAvant::lire(&mut &[9u8][..]).is_none());
    }
}
