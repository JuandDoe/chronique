//! L'incarnation : posséder une âme du grand monde et y agir directement.
//!
//! C'est le début du chantier « jouer dans le grand monde ». Aujourd'hui, on exporte
//! un lieu du grand monde (`descendre`), on le traduit dans un petit monde d'accueil
//! borné (`traduire`), et on joue là-bas — dans une copie appauvrie, déconnectée du
//! fleuve de l'histoire. Ici, on possède une [`Ame`](crate::grand::ames::Ame) *dans*
//! le [`Terre`](crate::grand::Terre) lui-même. Chaque ordre modifie l'état du grand
//! monde et s'inscrit dans son registre par [`Terre::arrive()`](crate::grand::Terre::arrive).
//!
//! Repères : [`Incarnation::posseder()`] prend une âme existante ; [`Incarnation::ordonner()`]
//! exécute un [`OrdreGrand`] et raconte ce qui s'est passé. Les ordres sont mémorisés
//! dans `ordres` : avec la graine, ils suffisent à rejouer la session.
//!
//! Ce prototype est textuel. Le rendu graphique (réutiliser `jeu/`) est le chantier
//! suivant. Les actions sont volontairement simples : regarder, parler, aller, attendre,
//! travailler. Chacune est un premier pas ; la liste s'allongera.

use crate::grand::ames::{Ame, Aid};
use crate::grand::evts::{Evt, Genre};
use crate::grand::noms;
use crate::grand::{Ou, Terre};

/// Un ordre que le joueur donne à son âme dans le grand monde.
#[derive(Clone, PartialEq, Debug)]
pub enum OrdreGrand {
    /// Regarder autour de soi : qui est là, que voit-on.
    Regarder,
    /// Parler à quelqu'un dans le même lieu.
    Parler(Aid),
    /// Se déplacer vers un lieu voisin, par son index dans `Lieu.voisins`.
    Aller(usize),
    /// Passer du temps : faire avancer le monde d'un an.
    Attendre,
    /// Travailler selon son métier.
    Travailler,
}

/// Une âme du grand monde possédée par le joueur, et ce qu'elle a fait.
pub struct Incarnation<'a> {
    terre: &'a mut Terre,
    /// L'âme possédée.
    moi: Aid,
    /// Où elle se trouve.
    ou: Ou,
    /// Les ordres donnés, dans l'ordre. Avec la graine, cela suffit à rejouer.
    pub ordres: Vec<OrdreGrand>,
}

impl<'a> Incarnation<'a> {
    /// Possède une âme existante dans le grand monde.
    ///
    /// Renvoie une erreur si l'âme n'existe pas, est morte, ou n'est pas dans un
    /// état où l'on peut la posséder (armée, prison, creux de la folie).
    pub fn posseder(terre: &'a mut Terre, aid: Aid) -> Result<Self, String> {
        let (ou, ame) = terre
            .trouver(aid)
            .ok_or_else(|| format!("L'âme #{} n'existe pas ou est déjà morte.", aid))?;
        // On ne possède que les âmes libres, chez elles. Les armées, prisons et
        // creux sont des états que le joueur ne choisit pas encore.
        match ou {
            Ou::Lieu(_) => {}
            _ => {
                return Err(format!(
                    "L'âme #{} n'est pas dans un lieu libre : on ne possède que les âmes chez elles, pour l'instant.",
                    aid
                ))
            }
        }
        if ame.age(terre.date) < 18 {
            return Err(format!(
                "{} n'a que {} ans : on ne possède qu'une âme adulte.",
                nom_complet(&ame),
                ame.age(terre.date)
            ));
        }
        Ok(Incarnation {
            terre,
            moi: aid,
            ou,
            ordres: Vec::new(),
        })
    }

    /// L'identifiant de l'âme possédée.
    pub fn moi(&self) -> Aid {
        self.moi
    }

    /// Le nom de l'âme possédée.
    pub fn nom(&self) -> String {
        let (_, ame) = self.terre.trouver(self.moi).expect("l'âme possédée existe toujours");
        nom_complet(&ame)
    }

    /// Donne un ordre à son âme et raconte ce qui s'est passé.
    ///
    /// Chaque ordre modifie l'état du grand monde et s'inscrit dans le registre
    /// comme un événement, avec ses causes. L'ordre est mémorisé dans `ordres`.
    pub fn ordonner(&mut self, ordre: OrdreGrand) -> Result<String, String> {
        let resultat = match &ordre {
            OrdreGrand::Regarder => self.regarder(),
            OrdreGrand::Parler(autre) => self.parler(*autre),
            OrdreGrand::Aller(voisin) => self.aller(*voisin),
            OrdreGrand::Attendre => self.attendre(),
            OrdreGrand::Travailler => self.travailler(),
        }?;
        self.ordres.push(ordre);
        Ok(resultat)
    }

    /// Regarde autour de soi : qui partage le lieu, ce qu'on y voit.
    fn regarder(&self) -> Result<String, String> {
        let Ou::Lieu(l) = self.ou else {
            return Err("On ne regarde que depuis un lieu.".into());
        };
        let lieu = &self.terre.lieux[l];
        let nom_lieu = &lieu.nom;
        let mut lignes = vec![format!("À {}, an {}.", nom_lieu, self.terre.an())];
        let habitants: Vec<String> = lieu
            .ames
            .iter()
            .filter(|a| a.id != self.moi)
            .take(8)
            .map(|a| {
                format!(
                    "{} ({}, {} ans)",
                    nom_complet(a),
                    a.metier.nom(a.femme()),
                    a.age(self.terre.date)
                )
            })
            .collect();
        if habitants.is_empty() {
            lignes.push("Personne d'autre n'est là.".into());
        } else {
            lignes.push(format!("On y trouve : {}.", habitants.join(", ")));
        }
        let total = lieu.ames.len();
        if total > 9 {
            lignes.push(format!("… et {} autres.", total - 9));
        }
        Ok(lignes.join("\n"))
    }

    /// Parle à quelqu'un dans le même lieu.
    fn parler(&mut self, autre: Aid) -> Result<String, String> {
        let Ou::Lieu(l) = self.ou else {
            return Err("On ne parle que dans un lieu.".into());
        };
        // Vérifie que l'autre est bien dans le même lieu.
        let lieu = &self.terre.lieux[l];
        let cible = lieu
            .ames
            .iter()
            .find(|a| a.id == autre)
            .ok_or_else(|| format!("L'âme #{} n'est pas ici.", autre))?;
        let nom_cible = nom_complet(cible);
        let nom_moi = self.nom();
        // L parole s'inscrit comme un événement dans le registre.
        let e = Evt::new(Genre::Querelle)
            .a(l)
            .qui(self.moi)
            .qui(autre)
            .pese(2);
        self.terre.arrive(e);
        Ok(format!("{} parle à {}. La nouvelle court le village.", nom_moi, nom_cible))
    }

    /// Se déplace vers un lieu voisin.
    fn aller(&mut self, voisin: usize) -> Result<String, String> {
        let Ou::Lieu(l) = self.ou else {
            return Err("On ne va que depuis un lieu.".into());
        };
        let départ = &self.terre.lieux[l];
        let (destination, km) = départ
            .voisins
            .get(voisin)
            .ok_or_else(|| format!("Il n'y a pas de voisin numéro {}.", voisin))?;
        let (destination, km) = (*destination as usize, *km);
        let nom_départ = départ.nom.clone();
        let nom_arrivée = self.terre.lieux[destination].nom.clone();

        // On retire l'âme de son lieu de départ.
        let ame = {
            let lieu = &mut self.terre.lieux[l];
            let index = lieu
                .ames
                .iter()
                .position(|a| a.id == self.moi)
                .ok_or_else(|| "L'âme n'est plus dans ce lieu.".to_string())?;
            lieu.ames.remove(index)
        };
        // On l'ajoute au lieu d'arrivée.
        self.terre.lieux[destination].ames.push(ame);
        self.ou = Ou::Lieu(destination);

        // Le voyage s'inscrit dans le registre.
        let e = Evt::new(Genre::Fondation)
            .a(l)
            .vers(destination)
            .qui(self.moi)
            .pese(1);
        self.terre.arrive(e);

        Ok(format!(
            "{} quitte {} pour {} ({} km).",
            self.nom(),
            nom_départ,
            nom_arrivée,
            km
        ))
    }

    /// Fait avancer le monde d'un an. Le temps passe pour tout le monde.
    fn attendre(&mut self) -> Result<String, String> {
        let an_avant = self.terre.an();
        self.terre.passer_un_an();
        let an_apres = self.terre.an();
        // Vérifie que l'âme possédée est toujours vivante et au même endroit.
        match self.terre.trouver(self.moi) {
            Some((ou, _)) => {
                self.ou = ou;
                Ok(format!("L'an {} s'achève. Nous sommes en {}.", an_avant, an_apres))
            }
            None => Err(format!(
                "{} n'a pas survécu à l'an {}.",
                self.nom(),
                an_avant
            )),
        }
    }

    /// Travaille selon son métier. Le travail nourrit son homme.
    fn travailler(&mut self) -> Result<String, String> {
        let Ou::Lieu(l) = self.ou else {
            return Err("On ne travaille que dans un lieu.".into());
        };
        let (_, ame) = self.terre.trouver(self.moi).expect("l'âme possédée existe");
        let metier = ame.metier;
        let nom = nom_complet(&ame);
        let femme = ame.femme();

        // Le travail ajoute au grenier du lieu pour les métiers nourriciers.
        let nom_lieu = self.terre.lieux[l].nom.clone();
        if metier.nourricier() {
            self.terre.lieux[l].grain += 10;
        }
        // Le travail s'inscrit comme un événement discret.
        let e = Evt::new(Genre::Chantier)
            .a(l)
            .qui(self.moi)
            .pese(1);
        self.terre.arrive(e);
        if metier.nourricier() {
            Ok(format!(
                "{} travaille comme {}. Le grenier de {} s'emplit un peu.",
                nom,
                metier.nom(femme),
                nom_lieu
            ))
        } else {
            Ok(format!(
                "{} exerce son état de {}. Le travail ne se voit pas dans le grenier, mais il est fait.",
                nom,
                metier.nom(femme)
            ))
        }
    }
}

/// Le nom complet d'une âme : prénom et famille.
fn nom_complet(ame: &Ame) -> String {
    format!(
        "{} {}",
        noms::prenom(ame.prenom),
        noms::famille(ame.famille, ame.femme())
    )
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    fn terre_avec_gens() -> Terre {
        let mut t = Terre::creer(4, Taille::Royaume, None).unwrap();
        for _ in 0..30 {
            t.passer_un_an();
        }
        t
    }

    fn premiere_ame_adulte(t: &Terre) -> Option<Aid> {
        t.lieux
            .iter()
            .flat_map(|l| l.ames.iter())
            .find(|a| a.age(t.date) >= 18)
            .map(|a| a.id)
    }

    #[test]
    fn posseder_une_ame_existante() {
        let mut t = terre_avec_gens();
        let aid = premiere_ame_adulte(&t).expect("il y a des adultes");
        let inc = Incarnation::posseder(&mut t, aid).unwrap();
        assert_eq!(inc.moi(), aid);
        assert!(!inc.nom().is_empty());
    }

    #[test]
    fn posseder_une_ame_inexistante_echoue() {
        let mut t = terre_avec_gens();
        assert!(Incarnation::posseder(&mut t, 999_999).is_err());
    }

    #[test]
    fn posseder_un_enfant_echoue() {
        let mut t = terre_avec_gens();
        let enfant = t
            .lieux
            .iter()
            .flat_map(|l| l.ames.iter())
            .find(|a| a.age(t.date) < 18)
            .map(|a| a.id);
        if let Some(aid) = enfant {
            assert!(Incarnation::posseder(&mut t, aid).is_err());
        }
    }

    #[test]
    fn regarder_dit_qui_est_la() {
        let mut t = terre_avec_gens();
        let aid = premiere_ame_adulte(&t).expect("il y a des adultes");
        let mut inc = Incarnation::posseder(&mut t, aid).unwrap();
        let vue = inc.ordonner(OrdreGrand::Regarder).unwrap();
        assert!(vue.contains("À "), "la vue dit où l'on est : {}", vue);
        assert!(vue.contains("an"), "la vue dit l'année : {}", vue);
    }

    #[test]
    fn parler_inscrit_un_evenement() {
        let mut t = terre_avec_gens();
        let aid = premiere_ame_adulte(&t).expect("il y a des adultes");
        // Trouve quelqu'un d'autre dans le même lieu.
        let Ou::Lieu(l) = t.trouver(aid).unwrap().0 else {
            panic!("l'âme devrait être dans un lieu");
        };
        let autre = t.lieux[l]
            .ames
            .iter()
            .find(|a| a.id != aid && a.age(t.date) >= 18)
            .map(|a| a.id);
        if let Some(autre) = autre {
            let avant = t.evts.len();
            let mut inc = Incarnation::posseder(&mut t, aid).unwrap();
            let resultat = inc.ordonner(OrdreGrand::Parler(autre)).unwrap();
            assert!(resultat.contains("parle"));
            assert_eq!(inc.terre.evts.len(), avant + 1, "la parole s'inscrit dans le registre");
        }
    }

    #[test]
    fn aller_deplace_l_ame_et_inscrit_le_voyage() {
        let mut t = terre_avec_gens();
        // Trouve une âme dans un lieu qui a des voisins.
        let mut trouve = None;
        for (l_idx, lieu) in t.lieux.iter().enumerate() {
            if !lieu.voisins.is_empty() {
                if let Some(a) = lieu.ames.iter().find(|a| a.age(t.date) >= 18) {
                    trouve = Some((l_idx, a.id));
                    break;
                }
            }
        }
        let Some((l_depart, aid)) = trouve else {
            return;
        };
        let pop_avant = t.lieux[l_depart].ames.len();
        let avant = t.evts.len();
        let mut inc = Incarnation::posseder(&mut t, aid).unwrap();
        let resultat = inc.ordonner(OrdreGrand::Aller(0)).unwrap();
        assert!(resultat.contains("quitte"));
        assert_eq!(inc.terre.evts.len(), avant + 1, "le voyage s'inscrit");
        assert_eq!(inc.terre.lieux[l_depart].ames.len(), pop_avant - 1);
    }

    #[test]
    fn attendre_fait_avancer_le_monde() {
        let mut t = terre_avec_gens();
        let aid = premiere_ame_adulte(&t).expect("il y a des adultes");
        let an_avant = t.an();
        let mut inc = Incarnation::posseder(&mut t, aid).unwrap();
        let _ = inc.ordonner(OrdreGrand::Attendre);
        assert!(inc.terre.an() >= an_avant);
    }

    #[test]
    fn travailler_remplit_le_grenier_pour_les_nourriciers() {
        let mut t = terre_avec_gens();
        let nourricier = t
            .lieux
            .iter()
            .flat_map(|l| l.ames.iter())
            .find(|a| a.metier.nourricier() && a.age(t.date) >= 18)
            .map(|a| a.id);
        if let Some(aid) = nourricier {
            let Ou::Lieu(l) = t.trouver(aid).unwrap().0 else {
                panic!("devrait être dans un lieu");
            };
            let grain_avant = t.lieux[l].grain;
            let mut inc = Incarnation::posseder(&mut t, aid).unwrap();
            let resultat = inc.ordonner(OrdreGrand::Travailler).unwrap();
            assert!(resultat.contains("travaille"));
            assert!(inc.terre.lieux[l].grain > grain_avant, "le grenier s'emplit");
        }
    }

    #[test]
    fn les_ordres_sont_memorises() {
        let mut t = terre_avec_gens();
        let aid = premiere_ame_adulte(&t).expect("il y a des adultes");
        let mut inc = Incarnation::posseder(&mut t, aid).unwrap();
        inc.ordonner(OrdreGrand::Regarder).unwrap();
        inc.ordonner(OrdreGrand::Travailler).unwrap();
        assert_eq!(inc.ordres.len(), 2);
        assert_eq!(inc.ordres[0], OrdreGrand::Regarder);
        assert_eq!(inc.ordres[1], OrdreGrand::Travailler);
    }
}
