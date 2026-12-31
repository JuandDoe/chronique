//! La correspondance entre les identifiants du grand monde et du petit.
//!
//! Le grand monde (`grand/`) désigne chaque âme par son `Aid` (`u32`) ; le petit monde
//! (`modele.rs`, `bulle/`) par son `Pid` (`usize`). Quand un lieu du grand monde est traduit
//! dans un monde d'accueil, chaque personne traduite reçoit un `Pid` qui ne ressemble en rien
//! à son `Aid` d'origine. Cette table garde la correspondance dans les deux sens, et se garde
//! sur le disque avec le monde traduit : c'est le fondement d'un pont qui ne perd pas les gens.
//!
//! Repères : `Correspondance::inscrire()` ajoute un couple, `pid_de()` et `aid_de()` cherchent
//! dans chaque sens, `depuis_traduction()` remplit la table depuis une `Traduction` existante.
//! La table s'écrit et se relit par `Garde` (`grand/garder.rs`), comme tout le grand monde.
//! Les `BTreeMap` garantissent que l'ordre ne dépend jamais du hasard.

use crate::grand::ames::{Aid, Date as DateGrand};
use crate::grand::garder::Garde;
use crate::modele::{Date as DatePetit, Lid, Pid};
use std::collections::BTreeMap;

/// La correspondance entre les âmes du grand monde et les personnes du petit, pour un lieu traduit.
#[derive(Clone, PartialEq, Debug)]
pub struct Correspondance {
    /// Du grand monde vers le petit : à chaque `Aid` traduit, son `Pid` dans le monde d'accueil.
    direct: BTreeMap<Aid, Pid>,
    /// Du petit vers le grand : la réciproque, pour retrouver d'où vient une personne du jeu.
    inverse: BTreeMap<Pid, Aid>,
    /// Le monde d'où vient la traduction : sa graine, la date de l'instantané exporté, et le lieu.
    pub graine_source: u64,
    pub date_source: DateGrand,
    /// L'index du lieu dans le grand monde (`Instantane.lieu`), pour y réinscrire des événements.
    pub lieu_source: u32,
    /// Le monde d'accueil technique qui reçoit la traduction.
    pub graine_accueil: u64,
    pub date_accueil: DatePetit,
    /// Le lieu du monde d'accueil qui porte le nom du lieu exporté.
    pub lieu: Lid,
    pub nom_lieu: String,
}

impl Correspondance {
    /// Une table vide, pour un lieu et une date donnés.
    pub fn nouvelle(
        graine_source: u64,
        date_source: DateGrand,
        lieu_source: u32,
        graine_accueil: u64,
        date_accueil: DatePetit,
        lieu: Lid,
        nom_lieu: String,
    ) -> Self {
        Correspondance {
            direct: BTreeMap::new(),
            inverse: BTreeMap::new(),
            graine_source,
            date_source,
            lieu_source,
            graine_accueil,
            date_accueil,
            lieu,
            nom_lieu,
        }
    }

    /// Inscrit qu'une âme du grand monde est devenue une personne du petit.
    ///
    /// Renvoie une erreur si l'`Aid` ou le `Pid` est déjà pris par quelqu'un d'autre : une
    /// correspondance ne se devine pas, elle s'écrit une fois.
    pub fn inscrire(&mut self, aid: Aid, pid: Pid) -> Result<(), String> {
        if aid == 0 {
            return Err("L'identifiant #0 est réservé à « personne » dans le grand monde.".into());
        }
        if let Some(&autre) = self.direct.get(&aid) {
            if autre != pid {
                return Err(format!("L'âme #{} est déjà devenue la personne {} : on ne la traduit pas deux fois.", aid, autre));
            }
            return Ok(()); // Déjà inscrite pareil : rien à faire.
        }
        if let Some(&autre) = self.inverse.get(&pid) {
            return Err(format!("La personne {} est déjà l'âme #{} : deux âmes ne partagent pas un corps.", pid, autre));
        }
        self.direct.insert(aid, pid);
        self.inverse.insert(pid, aid);
        Ok(())
    }

    /// Le `Pid` d'une âme du grand monde, si elle a été traduite.
    pub fn pid_de(&self, aid: Aid) -> Option<Pid> {
        self.direct.get(&aid).copied()
    }

    /// L'`Aid` d'une personne du petit monde, si elle vient du grand.
    pub fn aid_de(&self, pid: Pid) -> Option<Aid> {
        self.inverse.get(&pid).copied()
    }

    /// Retire une correspondance, dans les deux sens. Renvoie ce qui été retiré.
    pub fn retirer(&mut self, aid: Aid) -> Option<Pid> {
        let pid = self.direct.remove(&aid)?;
        self.inverse.remove(&pid);
        Some(pid)
    }

    /// Combien de correspondances la table tient.
    pub fn len(&self) -> usize {
        self.direct.len()
    }

    /// Si la table est vide.
    pub fn is_empty(&self) -> bool {
        self.direct.is_empty()
    }

    /// Remplit une table depuis une `Traduction` existante, pour ne pas perdre ce qui est déjà fait.
    pub fn depuis_traduction(t: &crate::traduire::Traduction) -> Result<Self, String> {
        let mut c = Correspondance::nouvelle(
            t.graine_source,
            t.date_source,
            t.correspondance.lieu_source,
            t.graine_accueil,
            t.date_accueil,
            t.lieu,
            t.nom_lieu.clone(),
        );
        for p in &t.personnes {
            c.inscrire(p.aid, p.pid)?;
        }
        Ok(c)
    }

    /// Toutes les correspondances, dans l'ordre des `Aid` : de quoi parcourir sans hasard.
    pub fn toutes(&self) -> impl Iterator<Item = (Aid, Pid)> + '_ {
        self.direct.iter().map(|(&a, &p)| (a, p))
    }
}

// La table s'écrit champ par champ, comme tout ce qui se garde dans le grand monde.
// L'ordre des champs compte : on n'ajoute qu'à la fin.
impl Garde for Correspondance {
    fn ecrire(&self, o: &mut Vec<u8>) {
        self.direct.ecrire(o);
        self.inverse.ecrire(o);
        self.graine_source.ecrire(o);
        self.date_source.ecrire(o);
        self.lieu_source.ecrire(o);
        self.graine_accueil.ecrire(o);
        self.date_accueil.ecrire(o);
        self.lieu.ecrire(o);
        self.nom_lieu.ecrire(o);
    }
    fn lire(r: &mut &[u8]) -> Option<Self> {
        let direct = BTreeMap::lire(r)?;
        let inverse = BTreeMap::lire(r)?;
        // On vérifie que les deux sens disent la même chose : une table corrompue ne se relit pas.
        if direct.len() != inverse.len() {
            return None;
        }
        for (&a, &p) in &direct {
            if inverse.get(&p) != Some(&a) {
                return None;
            }
        }
        Some(Correspondance {
            direct,
            inverse,
            graine_source: u64::lire(r)?,
            date_source: DateGrand::lire(r)?,
            lieu_source: u32::lire(r)?,
            graine_accueil: u64::lire(r)?,
            date_accueil: DatePetit::lire(r)?,
            lieu: Lid::lire(r)?,
            nom_lieu: String::lire(r)?,
        })
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn table_vide() -> Correspondance {
        Correspondance::nouvelle(42, 1200, 5, 99, 300, 3, "Montfaucon".into())
    }

    #[test]
    fn inscrire_puis_retrouver_dans_les_deux_sens() {
        let mut c = table_vide();
        c.inscrire(7, 100).unwrap();
        c.inscrire(12, 101).unwrap();
        c.inscrire(3, 102).unwrap();
        assert_eq!(c.len(), 3);
        assert_eq!(c.pid_de(7), Some(100));
        assert_eq!(c.pid_de(12), Some(101));
        assert_eq!(c.aid_de(100), Some(7));
        assert_eq!(c.aid_de(102), Some(3));
        assert_eq!(c.pid_de(999), None);
        assert_eq!(c.aid_de(999), None);
    }

    #[test]
    fn on_ne_traduit_pas_deux_fois_la_meme_ame() {
        let mut c = table_vide();
        c.inscrire(7, 100).unwrap();
        // Réinscrire pareil ne change rien.
        c.inscrire(7, 100).unwrap();
        assert_eq!(c.len(), 1);
        // Réinscrire autrement est refusé.
        assert!(c.inscrire(7, 200).is_err());
        assert_eq!(c.pid_de(7), Some(100));
    }

    #[test]
    fn deux_ames_ne_partagent_pas_un_corps() {
        let mut c = table_vide();
        c.inscrire(7, 100).unwrap();
        assert!(c.inscrire(8, 100).is_err());
        assert_eq!(c.aid_de(100), Some(7));
        assert_eq!(c.pid_de(8), None);
    }

    #[test]
    fn l_identifiant_zero_est_refuse() {
        let mut c = table_vide();
        assert!(c.inscrire(0, 100).is_err());
    }

    #[test]
    fn retirer_enleve_des_deux_cotes() {
        let mut c = table_vide();
        c.inscrire(7, 100).unwrap();
        c.inscrire(12, 101).unwrap();
        assert_eq!(c.retirer(7), Some(100));
        assert_eq!(c.len(), 1);
        assert_eq!(c.pid_de(7), None);
        assert_eq!(c.aid_de(100), None);
        assert_eq!(c.pid_de(12), Some(101));
        assert_eq!(c.retirer(999), None);
    }

    #[test]
    fn la_table_se_garde_et_se_relit_pareille() {
        let mut c = table_vide();
        c.inscrire(7, 100).unwrap();
        c.inscrire(12, 101).unwrap();
        c.inscrire(3, 102).unwrap();
        let mut octets = Vec::new();
        c.ecrire(&mut octets);
        let relue = Correspondance::lire(&mut octets.as_slice()).unwrap();
        assert_eq!(c, relue);
        assert_eq!(relue.pid_de(7), Some(100));
        assert_eq!(relue.aid_de(102), Some(3));
        assert_eq!(relue.nom_lieu, "Montfaucon");
        assert_eq!(relue.graine_source, 42);
    }

    #[test]
    fn une_table_corroinee_ne_se_relit_pas() {
        let mut c = table_vide();
        c.inscrire(7, 100).unwrap();
        let mut octets = Vec::new();
        c.ecrire(&mut octets);
        // On tronque : la relecture doit échouer proprement.
        octets.truncate(octets.len() / 2);
        assert!(Correspondance::lire(&mut octets.as_slice()).is_none());
    }

    #[test]
    fn toutes_les_correspondances_se_parcourent_sans_hasard() {
        let mut c = table_vide();
        c.inscrire(12, 101).unwrap();
        c.inscrire(3, 102).unwrap();
        c.inscrire(7, 100).unwrap();
        let liste: Vec<(Aid, Pid)> = c.toutes().collect();
        // L'ordre est celui des Aid, pas celui de l'insertion.
        assert_eq!(liste, vec![(3, 102), (7, 100), (12, 101)]);
    }
}
