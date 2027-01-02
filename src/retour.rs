//! Le retour : inscrire dans le grand registre ce qui arrive dans le petit monde.
//!
//! Quand une traduction a été faite (`traduire.rs`), chaque personne du petit monde a son `Aid`
//! dans le grand registre, gardé par la [`Correspondance`](crate::correspondance). Ce module
//! emprunte ce chemin en sens inverse : un événement du petit monde (meurtre, guerre, incendie)
//! est traduit en [`Evt`] du grand monde, puis inscrit par
//! [`Terre::arrive()`](crate::grand::Terre::arrive).
//!
//! Repères : [`Retour`] tient la correspondance des événements déjà traduits, pour que les
//! causes suivent ; `traduire_genre()` dit quels genres du petit monde ont un équivalent dans
//! le grand. Les genres sans équivalent sont refusés avec une erreur explicite : on ne devine
//! pas, on ne perd pas.
//!
//! Ce qui n'est pas (encore) traduit :
//! - Les **témoins et évoqués** : le grand monde ne retient que deux `qui` par événement.
//! - Le **champ `n`** : sa signification dépend du genre dans le grand monde ; il reste à zéro.
//! - Les **maisons** : les `Mid` du petit monde n'ont pas d'équivalent `trone` automatique.
//! - La **persistance** de la correspondance des événements : elle vit en mémoire dans `Retour`.

use crate::correspondance::Correspondance;
use crate::grand::ames::Aid;
use crate::grand::evts::{Evt, Genre as GenreGrand, Eid as EidGrand};
use crate::grand::Terre;
use crate::modele::{Evenement, Genre as GenrePetit, Role};
use std::collections::BTreeMap;

/// Le chemin du retour : un grand monde à qui parler, une table de correspondance
/// des personnes, et la mémoire des événements déjà traduits pour que les causes suivent.
pub struct Retour<'a> {
    terre: &'a mut Terre,
    correspondance: &'a Correspondance,
    /// Les événements déjà traduits : `Eid` du petit monde → `Eid` du grand monde.
    /// C'est ce qui permet de traduire les causes d'un événement en causes du grand monde.
    evenements: BTreeMap<usize, EidGrand>,
}

impl<'a> Retour<'a> {
    /// Ouvre un chemin de retour vers le grand monde.
    pub fn nouveau(terre: &'a mut Terre, correspondance: &'a Correspondance) -> Self {
        Retour {
            terre,
            correspondance,
            evenements: BTreeMap::new(),
        }
    }

    /// Traduit un événement du petit monde et l'inscrit dans le grand registre.
    ///
    /// `petit_eid` est l'`Eid` de l'événement dans le petit monde (`Monde.evts`). Il sert à
    /// mémoriser la correspondance pour que les événements suivants puissent citer celui-ci
    /// en cause.
    ///
    /// Renvoie l'`Eid` du grand monde si l'événement a pu être traduit et inscrit.
    /// Renvoie une erreur explicite si le genre n'a pas d'équivalent, ou si aucun
    /// acteur n'a de correspondance dans le grand monde.
    ///
    /// La date n'est pas traduite : `Terre::arrive()` pose la sienne, qui est la date
    /// courante du grand monde. C'est voulu : ce qui arrive dans le petit monde arrive
    /// *maintenant* dans le grand.
    ///
    /// Les causes dont la correspondance n'est pas encore connue (événements antérieurs
    /// à l'ouverture de ce `Retour`) sont silencieusement omises : on ne invente pas
    /// de lien qu'on ne peut pas résoudre.
    pub fn inscrire(&mut self, evt: &Evenement, petit_eid: usize) -> Result<EidGrand, String> {
        let genre = traduire_genre(evt.genre)?;
        let mut e = Evt::new(genre);

        // Le lieu : celui du grand monde d'où vient la traduction.
        if self.correspondance.lieu_source > u16::MAX as u32 {
            return Err(format!(
                "Le lieu source {} ne tient pas dans un u16 : le grand monde est trop grand pour ce retour.",
                self.correspondance.lieu_source
            ));
        }
        e.lieu = self.correspondance.lieu_source as u16;

        // Les acteurs : on prend les deux premiers qui ont une correspondance,
        // en privilégiant ceux qui agissent ou subissent sur ceux qui regardent.
        let mut pris: Vec<Aid> = Vec::new();
        for role_prefere in [Role::Acteur, Role::Victime, Role::Temoin, Role::Evoque] {
            for (role, pid) in &evt.acteurs {
                if *role == role_prefere {
                    if let Some(aid) = self.correspondance.aid_de(*pid) {
                        if !pris.contains(&aid) {
                            pris.push(aid);
                            if pris.len() >= 2 {
                                break;
                            }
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

        // Les causes : on ne traduit que celles dont on connaît la correspondance.
        for &cause in &evt.causes {
            if let Some(&grande) = self.evenements.get(&cause) {
                e = e.car(grande);
            }
        }

        // Le poids : borné à ce que le grand monde sait porter.
        e.poids = evt.poids.clamp(0, 255) as u8;

        let grand_eid = self.terre.arrive(e);
        self.evenements.insert(petit_eid, grand_eid);
        Ok(grand_eid)
    }

    /// Combien d'événements ont été traduits par ce retour.
    pub fn traduits(&self) -> usize {
        self.evenements.len()
    }

    /// L'`Eid` du grand monde correspondant à un événement du petit monde, s'il a été traduit.
    pub fn grand_eid_de(&self, petit_eid: usize) -> Option<EidGrand> {
        self.evenements.get(&petit_eid).copied()
    }
}

/// Ce que la remontée a fait d'une série d'événements du petit monde.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Remontee {
    /// Ceux qui sont entrés dans le grand registre.
    pub inscrits: usize,
    /// Ceux dont le grand monde n'a pas encore l'équivalent : le genre n'a pas de correspondance.
    pub refuses: usize,
    /// Ceux qu'on n'a pas pu situer : aucun acteur n'a de correspondance dans le grand monde.
    pub sans_acteur: usize,
}

impl std::fmt::Display for Remontee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Remontée : {} inscrits, {} refusés, {} sans acteur.", self.inscrits, self.refuses, self.sans_acteur)
    }
}

/// Le pont vivant : un grand monde tenu ouvert, la correspondance des âmes, et la mémoire des
/// événements déjà remontés. C'est lui qu'on garde pendant qu'on joue un de ses lieux en bulle.
///
/// Repères : [`Pont::nouveau()`] l'ouvre, [`Pont::remonter()`] y fait entrer ce qui arrive dans le
/// petit monde depuis le dernier passage — le curseur `depuis` avance à chaque appel.
pub struct Pont {
    /// Le grand monde, tenu ouvert pendant la partie.
    pub terre: Terre,
    /// La table qui relie chaque personne du petit monde à son `Aid` du grand.
    pub correspondance: Correspondance,
    evenements: BTreeMap<usize, EidGrand>,
    /// Le premier événement du petit monde qui n'a pas encore été remonté.
    pub depuis: usize,
    /// Ce que le pont a fait de tout ce qu'il a vu depuis son ouverture.
    pub total: Remontee,
}

impl Pont {
    /// Un pont neuf : rien n'a encore remonté.
    pub fn nouveau(terre: Terre, correspondance: Correspondance) -> Self {
        Pont { terre, correspondance, evenements: BTreeMap::new(), depuis: 0, total: Remontee::default() }
    }

    /// Inscrit dans le grand registre tout ce qui est arrivé dans le petit monde depuis le
    /// dernier passage, puis avance le curseur jusqu'à la fin de `evts`.
    ///
    /// Les genres sans équivalent et les événements sans acteur connu sont comptés, jamais
    /// devinés ; le curseur avance quand même, pour ne pas les revoir sans fin.
    pub fn remonter(&mut self, evts: &[Evenement]) -> Remontee {
        let mut compte = Remontee::default();
        if self.depuis >= evts.len() {
            return compte;
        }
        let mut memoire = std::mem::take(&mut self.evenements);
        {
            let mut retour = Retour { terre: &mut self.terre, correspondance: &self.correspondance, evenements: memoire };
            for (i, evt) in evts.iter().enumerate().skip(self.depuis) {
                if traduire_genre(evt.genre).is_err() { compte.refuses += 1; continue; }
                match retour.inscrire(evt, i) {
                    Ok(_) => compte.inscrits += 1,
                    Err(_) => compte.sans_acteur += 1,
                }
            }
            memoire = retour.evenements;
        }
        self.evenements = memoire;
        self.depuis = evts.len();
        self.total.inscrits += compte.inscrits;
        self.total.refuses += compte.refuses;
        self.total.sans_acteur += compte.sans_acteur;
        compte
    }
}

/// Traduit un genre du petit monde vers le grand monde.
///
/// Seuls les genres qui ont un équivalent clair sont acceptés. Les autres sont
/// refusés avec une erreur qui dit lequel : la liste s'allonge à mesure qu'on
/// décide des correspondances, jamais par devinette.
pub fn traduire_genre(g: GenrePetit) -> Result<GenreGrand, String> {
    match g {
        // --- La violence et la guerre ---
        GenrePetit::Meurtre => Ok(GenreGrand::ChefTue),
        GenrePetit::Guerre => Ok(GenreGrand::Guerre),
        GenrePetit::Bataille => Ok(GenreGrand::Bataille),
        GenrePetit::Trahison => Ok(GenreGrand::Trahison),
        GenrePetit::Siege => Ok(GenreGrand::Siege),
        GenrePetit::Paix => Ok(GenreGrand::Paix),
        GenrePetit::Revolte => Ok(GenreGrand::Emeute),
        GenrePetit::Affront => Ok(GenreGrand::Querelle),
        GenrePetit::Rivalite => Ok(GenreGrand::Querelle),
        GenrePetit::Duel => Ok(GenreGrand::Querelle),

        // --- Les flammes et les fléaux ---
        GenrePetit::Feu => Ok(GenreGrand::Incendie),
        GenrePetit::Peste => Ok(GenreGrand::Peste),
        GenrePetit::Famine => Ok(GenreGrand::Famine),
        GenrePetit::Hiver => Ok(GenreGrand::GrandHiver),
        GenrePetit::Mer => Ok(GenreGrand::Tempete),
        GenrePetit::Fleuve => Ok(GenreGrand::Crue),

        // --- La vie des gens ---
        GenrePetit::Mariage => Ok(GenreGrand::Noces),
        GenrePetit::Succession => Ok(GenreGrand::Heritage),
        GenrePetit::Fondation => Ok(GenreGrand::Fondation),
        GenrePetit::Anoblissement => Ok(GenreGrand::Titre),

        // --- Le pouvoir et la loi ---
        GenrePetit::Proces => Ok(GenreGrand::Proces),
        GenrePetit::Alliance => Ok(GenreGrand::Ligue),
        GenrePetit::Mercenaire => Ok(GenreGrand::Embauche),
        GenrePetit::Compagnie => Ok(GenreGrand::Compagnie),

        // --- L'esprit et la matière ---
        GenrePetit::Magie => Ok(GenreGrand::Sortilege),
        GenrePetit::Foi => Ok(GenreGrand::Culte),
        GenrePetit::Dette => Ok(GenreGrand::Pret),
        GenrePetit::Projet => Ok(GenreGrand::Chantier),
        GenrePetit::Mine => Ok(GenreGrand::Filon),
        GenrePetit::Pays => Ok(GenreGrand::Rempart),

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

    fn evenement_avec_causes(
        genre: GenrePetit,
        acteurs: Vec<(Role, usize)>,
        causes: Vec<usize>,
    ) -> Evenement {
        Evenement {
            date: 300,
            genre,
            lieu: 0,
            titre: "Test".into(),
            texte: "Un événement de test.".into(),
            acteurs,
            maisons: Default::default(),
            causes,
            poids: 50,
        }
    }

    #[test]
    fn un_meurtre_devient_un_chef_tue_dans_le_grand_registre() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        let mut r = Retour::nouveau(&mut t, &c);
        let evt = evenement(GenrePetit::Meurtre, vec![(Role::Acteur, 100), (Role::Victime, 200)]);
        let avant = r.terre.evts.len();
        let eid = r.inscrire(&evt, 0).unwrap();
        assert_eq!(r.terre.evts.len(), avant + 1);
        let e = &r.terre.evts[eid as usize];
        assert_eq!(e.genre, GenreGrand::ChefTue);
        assert_eq!(e.qui, [10, 20]);
        assert_eq!(e.poids, 50);
        assert_eq!(r.traduits(), 1);
        assert_eq!(r.grand_eid_de(0), Some(eid));
    }

    #[test]
    fn une_guerre_et_un_incendie_passent_aussi() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        let mut r = Retour::nouveau(&mut t, &c);
        let guerre = evenement(GenrePetit::Guerre, vec![(Role::Acteur, 100)]);
        let feu = evenement(GenrePetit::Feu, vec![(Role::Acteur, 200), (Role::Victime, 300)]);
        let eid_g = r.inscrire(&guerre, 0).unwrap();
        let eid_f = r.inscrire(&feu, 1).unwrap();
        assert_eq!(r.terre.evts[eid_g as usize].genre, GenreGrand::Guerre);
        assert_eq!(r.terre.evts[eid_f as usize].genre, GenreGrand::Incendie);
        assert_eq!(r.terre.evts[eid_f as usize].qui, [20, 30]);
        assert_eq!(r.traduits(), 2);
    }

    #[test]
    fn les_causes_suivent_quand_elles_ont_ete_traduites() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        let mut r = Retour::nouveau(&mut t, &c);

        // Premier événement : un affront (Querelle dans le grand monde).
        let affront = evenement(GenrePetit::Affront, vec![(Role::Acteur, 100), (Role::Victime, 200)]);
        let eid_affront = r.inscrire(&affront, 42).unwrap();

        // Second événement : un meurtre qui a pour cause l'affront.
        let meurtre = evenement_avec_causes(
            GenrePetit::Meurtre,
            vec![(Role::Acteur, 200), (Role::Victime, 100)],
            vec![42],
        );
        let eid_meurtre = r.inscrire(&meurtre, 43).unwrap();

        // Le meurtre cite l'affront en cause, dans le grand monde aussi.
        let e = &r.terre.evts[eid_meurtre as usize];
        assert!(e.pourquoi().any(|c| c == eid_affront), "la cause n'a pas été traduite");
        assert_eq!(r.traduits(), 2);
    }

    #[test]
    fn une_cause_inconnue_est_omise_sans_erreur() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        let mut r = Retour::nouveau(&mut t, &c);

        // Un événement qui cite une cause jamais traduite (Eid 999).
        let evt = evenement_avec_causes(
            GenrePetit::Meurtre,
            vec![(Role::Acteur, 100)],
            vec![999],
        );
        // Ça ne doit pas échouer : la cause inconnue est juste omise.
        let eid = r.inscrire(&evt, 0).unwrap();
        let e = &r.terre.evts[eid as usize];
        assert_eq!(e.pourquoi().count(), 0, "une cause inconnue ne doit pas être inventée");
    }

    #[test]
    fn un_genre_sans_equivalent_est_refuse_explicitement() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        let mut r = Retour::nouveau(&mut t, &c);
        let evt = evenement(GenrePetit::Naissance, vec![(Role::Acteur, 100)]);
        let erreur = r.inscrire(&evt, 0).unwrap_err();
        assert!(erreur.contains("Naissance"));
        assert!(erreur.contains("pas encore d'équivalent"));
    }

    #[test]
    fn un_evenement_sans_acteur_connu_est_refuse() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        let mut r = Retour::nouveau(&mut t, &c);
        let evt = evenement(GenrePetit::Meurtre, vec![(Role::Acteur, 999)]);
        let erreur = r.inscrire(&evt, 0).unwrap_err();
        assert!(erreur.contains("aucun acteur") || erreur.contains("correspondance"));
    }

    #[test]
    fn les_acteurs_sont_pris_par_role_puis_limite_a_deux() {
        let mut t = terre_de_test();
        let c = correspondance_de_test();
        let mut r = Retour::nouveau(&mut t, &c);
        let evt = evenement(
            GenrePetit::Meurtre,
            vec![
                (Role::Temoin, 300),
                (Role::Acteur, 100),
                (Role::Victime, 200),
            ],
        );
        let eid = r.inscrire(&evt, 0).unwrap();
        assert_eq!(r.terre.evts[eid as usize].qui, [10, 20]);
    }

    #[test]
    fn traduire_genre_couvre_les_genres_essentiels() {
        // Violence et guerre
        assert_eq!(traduire_genre(GenrePetit::Meurtre).unwrap(), GenreGrand::ChefTue);
        assert_eq!(traduire_genre(GenrePetit::Guerre).unwrap(), GenreGrand::Guerre);
        assert_eq!(traduire_genre(GenrePetit::Bataille).unwrap(), GenreGrand::Bataille);
        assert_eq!(traduire_genre(GenrePetit::Trahison).unwrap(), GenreGrand::Trahison);
        assert_eq!(traduire_genre(GenrePetit::Siege).unwrap(), GenreGrand::Siege);
        assert_eq!(traduire_genre(GenrePetit::Paix).unwrap(), GenreGrand::Paix);
        assert_eq!(traduire_genre(GenrePetit::Revolte).unwrap(), GenreGrand::Emeute);
        assert_eq!(traduire_genre(GenrePetit::Affront).unwrap(), GenreGrand::Querelle);
        assert_eq!(traduire_genre(GenrePetit::Rivalite).unwrap(), GenreGrand::Querelle);
        assert_eq!(traduire_genre(GenrePetit::Duel).unwrap(), GenreGrand::Querelle);

        // Flammes et fléaux
        assert_eq!(traduire_genre(GenrePetit::Feu).unwrap(), GenreGrand::Incendie);
        assert_eq!(traduire_genre(GenrePetit::Peste).unwrap(), GenreGrand::Peste);
        assert_eq!(traduire_genre(GenrePetit::Famine).unwrap(), GenreGrand::Famine);
        assert_eq!(traduire_genre(GenrePetit::Hiver).unwrap(), GenreGrand::GrandHiver);
        assert_eq!(traduire_genre(GenrePetit::Mer).unwrap(), GenreGrand::Tempete);
        assert_eq!(traduire_genre(GenrePetit::Fleuve).unwrap(), GenreGrand::Crue);

        // Vie des gens
        assert_eq!(traduire_genre(GenrePetit::Mariage).unwrap(), GenreGrand::Noces);
        assert_eq!(traduire_genre(GenrePetit::Succession).unwrap(), GenreGrand::Heritage);
        assert_eq!(traduire_genre(GenrePetit::Fondation).unwrap(), GenreGrand::Fondation);
        assert_eq!(traduire_genre(GenrePetit::Anoblissement).unwrap(), GenreGrand::Titre);

        // Pouvoir et loi
        assert_eq!(traduire_genre(GenrePetit::Proces).unwrap(), GenreGrand::Proces);
        assert_eq!(traduire_genre(GenrePetit::Alliance).unwrap(), GenreGrand::Ligue);
        assert_eq!(traduire_genre(GenrePetit::Mercenaire).unwrap(), GenreGrand::Embauche);
        assert_eq!(traduire_genre(GenrePetit::Compagnie).unwrap(), GenreGrand::Compagnie);

        // Esprit et matière
        assert_eq!(traduire_genre(GenrePetit::Magie).unwrap(), GenreGrand::Sortilege);
        assert_eq!(traduire_genre(GenrePetit::Foi).unwrap(), GenreGrand::Culte);
        assert_eq!(traduire_genre(GenrePetit::Dette).unwrap(), GenreGrand::Pret);
        assert_eq!(traduire_genre(GenrePetit::Projet).unwrap(), GenreGrand::Chantier);
        assert_eq!(traduire_genre(GenrePetit::Mine).unwrap(), GenreGrand::Filon);
        assert_eq!(traduire_genre(GenrePetit::Pays).unwrap(), GenreGrand::Rempart);

        // Genres sans équivalent : refusés.
        assert!(traduire_genre(GenrePetit::Amour).is_err());
        assert!(traduire_genre(GenrePetit::Naissance).is_err());
        assert!(traduire_genre(GenrePetit::Mort).is_err());
        assert!(traduire_genre(GenrePetit::Amitie).is_err());
    }

    #[test]
    fn le_pont_remonte_seulement_ce_qui_est_nouveau() {
        let t = terre_de_test();
        let c = correspondance_de_test();
        let avant = t.evts.len();
        let mut p = Pont::nouveau(t, c);
        let evts = vec![
            evenement(GenrePetit::Meurtre, vec![(Role::Acteur, 100), (Role::Victime, 200)]),
            evenement(GenrePetit::Naissance, vec![(Role::Acteur, 100)]),
            evenement(GenrePetit::Meurtre, vec![(Role::Acteur, 999)]),
        ];
        let r = p.remonter(&evts);
        assert_eq!(r, Remontee { inscrits: 1, refuses: 1, sans_acteur: 1 });
        assert_eq!(p.terre.evts.len(), avant + 1);
        assert_eq!(p.depuis, 3);
        // Le second passage ne refait rien : le curseur a avancé.
        assert_eq!(p.remonter(&evts), Remontee::default());
        assert_eq!(p.terre.evts.len(), avant + 1);
        assert_eq!(p.total, Remontee { inscrits: 1, refuses: 1, sans_acteur: 1 });
        // Un événement de plus : seul le nouveau remonte.
        let mut evts = evts;
        evts.push(evenement(GenrePetit::Feu, vec![(Role::Acteur, 200), (Role::Victime, 300)]));
        assert_eq!(p.remonter(&evts), Remontee { inscrits: 1, refuses: 0, sans_acteur: 0 });
        assert_eq!(p.terre.evts.len(), avant + 2);
    }

    #[test]
    fn les_causes_suivent_d_une_remontee_a_l_autre() {
        let t = terre_de_test();
        let c = correspondance_de_test();
        let avant = t.evts.len();
        let mut p = Pont::nouveau(t, c);
        let mut evts = vec![evenement(GenrePetit::Affront, vec![(Role::Acteur, 100), (Role::Victime, 200)])];
        assert_eq!(p.remonter(&evts).inscrits, 1);
        let cause = avant as EidGrand;
        assert_eq!(p.terre.evts[cause as usize].genre, GenreGrand::Querelle);
        // Au passage suivant, le petit monde a grandi : le meurtre cite un affront remonté la fois d'avant.
        evts.push(evenement_avec_causes(
            GenrePetit::Meurtre,
            vec![(Role::Acteur, 200), (Role::Victime, 100)],
            vec![0],
        ));
        assert_eq!(p.remonter(&evts).inscrits, 1);
        let meurtre = p.terre.evts.last().unwrap();
        assert_eq!(meurtre.genre, GenreGrand::ChefTue);
        assert!(meurtre.pourquoi().any(|c| c == cause), "la cause remontee d'une fois sur l'autre doit suivre");
    }
}
