//! Le retour : inscrire dans le grand registre ce qui arrive dans le petit monde.
//!
//! Quand une traduction a été faite (`traduire.rs`), chaque personne du petit monde a son `Aid`
//! dans le grand registre, gardé par la [`Correspondance`](crate::correspondance). Ce module
//! emprunte ce chemin en sens inverse : un événement du petit monde (meurtre, guerre, incendie)
//! est traduit en [`Evt`](crate::grand::evts::Evt) du grand monde, puis inscrit par
//! [`Terre::arrive()`](crate::grand::Terre::arrive).
//!
//! Repères : `inscrire_evenement()` fait la traduction et l'inscription ; `traduire_genre()`
//! dit quels genres du petit monde ont un équivalent dans le grand. Les genres sans équivalent
//! sont refusés avec une erreur explicite : on ne devine pas, on ne perd pas.
//!
//! Ce qui n'est pas (encore) traduit :
//! - Les **causes** : les `Eid` des deux mondes ne se correspondent pas. Un chantier à part.
//! - Les **témoins et évoqués** : le grand monde ne retient que deux `qui` par événement.
//! - Le **champ `n`** : sa signification dépend du genre dans le grand monde ; il reste à zéro.
//! - Les **maisons** : les `Mid` du petit monde n'ont pas d'équivalent `trone` automatique.

use crate::correspondance::Correspondance;
use crate::grand::evts::{Evt, Genre as GenreGrand, Eid as EidGrand};
use crate::grand::Terre;
use crate::modele::{Evenement, Genre as GenrePetit, Role};

/// Traduit un événement du petit monde et l'inscrit dans le grand registre.
///
/// Renvoie l'`Eid` du grand monde si l'événement a pu être traduit et inscrit.
/// Renvoie une erreur explicite si le genre n'a pas d'équivalent, ou si aucun
/// acteur n'a de correspondance dans le grand monde.
///
/// La date n'est pas traduite : `Terre::arrive()` pose la sienne, qui est la date
/// courante du grand monde. C'est voulu : ce qui arrive dans le petit monde arrive
/// *maintenant* dans le grand.
pub fn inscrire_evenement(
    terre: &mut Terre,
    correspondance: &Correspondance,
    evt: &Evenement,
) -> Result<EidGrand, String> {
    let genre = traduire_genre(evt.genre)?;
    let mut e = Evt::new(genre);

    // Le lieu : celui du grand monde d'où vient la traduction.
    if correspondance.lieu_source > u16::MAX as u32 {
        return Err(format!(
            "Le lieu source {} ne tient pas dans un u16 : le grand monde est trop grand pour ce retour.",
            correspondance.lieu_source
        ));
    }
    e.lieu = correspondance.lieu_source as u16;

    // Les acteurs : on prend les deux premiers qui ont une correspondance,
    // en privilégiant ceux qui agissent ou subissent sur ceux qui regardent.
    let mut pris: Vec<crate::grand::ames::Aid> = Vec::new();
    for role_prefere in [Role::Acteur, Role::Victime, Role::Temoin, Role::Evoque] {
        for (role, pid) in &evt.acteurs {
            if *role == role_prefere && !pris.contains(&correspondance.aid_de(*pid).unwrap_or(0)) {
                if let Some(aid) = correspondance.aid_de(*pid) {
                    pris.push(aid);
                    if pris.len() >= 2 {
                        break;
                    }
                }
            }
        }
        if pris.len() >= 2 {
            break;
        }
    }
    if pris.is_empty() {
        return Err(format!(
            "Aucun acteur de l'événement {:?} n'a de correspondance dans le grand monde.",
            evt.genre
        ));
    }
    for aid in pris {
        e = e.qui(aid);
    }

    // Le poids : borné à ce que le grand monde sait porter.
    e.poids = evt.poids.clamp(0, 255) as u8;

    Ok(terre.arrive(e))
}

/// Traduit un genre du petit monde vers le grand monde.
///
/// Seuls les genres qui ont un équivalent clair sont acceptés. Les autres sont
/// refusés avec une erreur qui dit lequel : la liste s'allonge à mesure qu'on
/// décide des correspondances, jamais par devinette.
pub fn traduire_genre(g: GenrePetit) -> Result<GenreGrand, String> {
    match g {
        GenrePetit::Meurtre => Ok(GenreGrand::ChefTue),
        GenrePetit::Guerre => Ok(GenreGrand::Guerre),
        GenrePetit::Trahison => Ok(GenreGrand::Trahison),
        GenrePetit::Feu => Ok(GenreGrand::Incendie),
        GenrePetit::Mariage => Ok(GenreGrand::Noces),
        GenrePetit::Peste => Ok(GenreGrand::Peste),
        GenrePetit::Famine => Ok(GenreGrand::Famine),
        GenrePetit::Revolte => Ok(GenreGrand::Emeute),
        GenrePetit::Siege => Ok(GenreGrand::Siege),
        GenrePetit::Bataille => Ok(GenreGrand::Bataille),
        GenrePetit::Paix => Ok(GenreGrand::Paix),
        GenrePetit::Dette => Ok(GenreGrand::Pret),
        GenrePetit::Foi => Ok(GenreGrand::Culte),
        _ => Err(format!(
            "Le genre {:?} n'a pas encore d'équivalent dans le grand monde.",
            g
        )),
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::correspondance::Correspondance;
    use crate::grand::ames::DEBARQUEMENT;
    use crate::grand::{Taille, Terre};
    use crate::modele::{Evenement, Genre as GenrePetit, Role};

    fn terre_de_test() -> Terre {
        let mut t = Terre::creer(4, Taille::Royaume, None).unwrap();
        for _ in 0..12 {
            t.passer_un_an();
        }
        t
    }

    fn correspondance_de_test() -> Correspondance {
        let mut c = Correspondance::nouvelle(4, DEBARQUEMENT, 0, 99, 300, 0, "Bourg-test".into());
        c.inscrire(10, 100).unwrap();
        c.inscrire(20, 200).unwrap();
        c.inscrire(30, 300).unwrap();
        c
    }

    fn evenement(genre: GenrePetit, acteurs: Vec<(Role, usize)>) -> Evenement {
        Evenement {
            date: 300,
            genre,
            lieu: 0,
            titre: "Test".into(),
            texte: "Un événement de test.".into(),
            acteurs,
            maisons: Default::default(),
            causes: vec![],
            poids: 50,
        }
    }

    #[test]
    fn un_meurtre_devient_un_chef_tue_dans_le_grand_registre() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        let evt = evenement(GenrePetit::Meurtre, vec![(Role::Acteur, 100), (Role::Victime, 200)]);
        let avant = t.evts.len();
        let eid = inscrire_evenement(&mut t, &c, &evt).unwrap();
        assert_eq!(t.evts.len(), avant + 1);
        let e = &t.evts[eid as usize];
        assert_eq!(e.genre, GenreGrand::ChefTue);
        assert_eq!(e.qui, [10, 20]);
        assert_eq!(e.poids, 50);
    }

    #[test]
    fn une_guerre_et_un_incendie_passent_aussi() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        let guerre = evenement(GenrePetit::Guerre, vec![(Role::Acteur, 100)]);
        let feu = evenement(GenrePetit::Feu, vec![(Role::Acteur, 200), (Role::Victime, 300)]);
        let eid_g = inscrire_evenement(&mut t, &c, &guerre).unwrap();
        let eid_f = inscrire_evenement(&mut t, &c, &feu).unwrap();
        assert_eq!(t.evts[eid_g as usize].genre, GenreGrand::Guerre);
        assert_eq!(t.evts[eid_f as usize].genre, GenreGrand::Incendie);
        assert_eq!(t.evts[eid_f as usize].qui, [20, 30]);
    }

    #[test]
    fn un_genre_sans_equivalent_est_refuse_explicitement() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        // Naissance n'a pas d'équivalent : le grand monde gère les naissances par son registre.
        let evt = evenement(GenrePetit::Naissance, vec![(Role::Acteur, 100)]);
        let erreur = inscrire_evenement(&mut t, &c, &evt).unwrap_err();
        assert!(erreur.contains("Naissance"));
        assert!(erreur.contains("pas encore d'équivalent"));
    }

    #[test]
    fn un_evenement_sans_acteur_connu_est_refuse() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        // Le Pid 999 n'a pas de correspondance.
        let evt = evenement(GenrePetit::Meurtre, vec![(Role::Acteur, 999)]);
        let erreur = inscrire_evenement(&mut t, &c, &evt).unwrap_err();
        assert!(erreur.contains("aucun acteur") || erreur.contains("correspondance"));
    }

    #[test]
    fn les_acteurs_sont_pris_par_role_puis_limite_a_deux() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        // Trois acteurs : le premier et le deuxième par rôle préféré sont pris.
        let evt = evenement(
            GenrePetit::Meurtre,
            vec![
                (Role::Temoin, 300),
                (Role::Acteur, 100),
                (Role::Victime, 200),
            ],
        );
        let eid = inscrire_evenement(&mut t, &c, &evt).unwrap();
        // Acteur (100→Aid 10) et Victime (200→Aid 20) passent avant Temoin (300→Aid 30).
        assert_eq!(t.evts[eid as usize].qui, [10, 20]);
    }

    #[test]
    fn traduire_genre_couvre_les_genres_essentiels() {
        assert_eq!(traduire_genre(GenrePetit::Meurtre).unwrap(), GenreGrand::ChefTue);
        assert_eq!(traduire_genre(GenrePetit::Guerre).unwrap(), GenreGrand::Guerre);
        assert_eq!(traduire_genre(GenrePetit::Trahison).unwrap(), GenreGrand::Trahison);
        assert_eq!(traduire_genre(GenrePetit::Feu).unwrap(), GenreGrand::Incendie);
        assert_eq!(traduire_genre(GenrePetit::Mariage).unwrap(), GenreGrand::Noces);
        assert_eq!(traduire_genre(GenrePetit::Peste).unwrap(), GenreGrand::Peste);
        assert_eq!(traduire_genre(GenrePetit::Famine).unwrap(), GenreGrand::Famine);
        assert_eq!(traduire_genre(GenrePetit::Revolte).unwrap(), GenreGrand::Emeute);
        assert_eq!(traduire_genre(GenrePetit::Siege).unwrap(), GenreGrand::Siege);
        assert_eq!(traduire_genre(GenrePetit::Bataille).unwrap(), GenreGrand::Bataille);
        assert_eq!(traduire_genre(GenrePetit::Paix).unwrap(), GenreGrand::Paix);
        // Un genre sans équivalent est refusé.
        assert!(traduire_genre(GenrePetit::Amour).is_err());
        assert!(traduire_genre(GenrePetit::Naissance).is_err());
        assert!(traduire_genre(GenrePetit::Mort).is_err());
    }
}
