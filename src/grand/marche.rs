//! Marcher avec une armée : les vraies haltes et les vraies entrées et sorties d'un membre, sans échantillon.
//!
//! `Loupe::marche_de()` choisit les armées dont une personne a été membre ; `Loupe::marche()` les envoie en colonnes à `web/marche.js`.
//! Les positions dans la colonne sont une lecture graphique, pas un fait du registre : seuls la route, les membres et leurs armes sont enregistrés.

use super::ames::Aid;
use super::annales::Appel;
use super::evts::Eid;
use super::loupe::Loupe;
use super::vue::Paquet;
use std::collections::BTreeSet;

/// Les armées et les appels qui racontent le voyage d'une personne. Les appels empruntent le monde, ils ne le copient pas.
pub struct MarcheDe<'a> {
    pub armees: Vec<Eid>,
    pub appels: Vec<&'a Appel>,
    pub debut: u32,
    pub fin: u32,
}

impl Loupe {
    /// Toutes les haltes des armées de `p`, dans l'ordre des pas. Une fusion fait entrer la personne dans une autre armée, sans la perdre.
    pub fn marche_de(&self, p: Aid) -> Option<MarcheDe<'_>> {
        let armees = self.marches_de(p);
        if armees.is_empty() { return None; }
        let choisies: BTreeSet<Eid> = armees.iter().copied().collect();
        let mut appels: Vec<(usize, &Appel)> = self.annales.appels.iter().enumerate().filter(|(_, a)| choisies.contains(&a.evt)).collect();
        // Le rang initial départage deux appels au même pas, notamment une fusion et la sortie qui la suit.
        appels.sort_by_key(|(i, a)| (a.quand, *i));
        let debut = appels.first()?.1.quand;
        let fin = appels.last()?.1.quand;
        Some(MarcheDe { armees: armees.to_vec(), appels: appels.into_iter().map(|(_, a)| a).collect(), debut, fin })
    }

    /// Les colonnes de la scène. Les armes vaut 255 pour un membre de la suite, qui n'a pas d'arme de soldat.
    pub fn marche(&self, p: Aid) -> Option<Vec<u8>> {
        let s = self.marche_de(p)?;
        let mut paquet = Paquet::default();
        paquet.dire("p", p.to_string());
        paquet.dire("debut", s.debut.to_string());
        paquet.dire("fin", s.fin.to_string());
        paquet.longs("v_evt", s.armees.clone());
        paquet.courts("v_fief", s.armees.iter().map(|&e| self.evts[e as usize].trones[0]).collect());
        paquet.octets("v_sorte", s.armees.iter().map(|&e| self.evts[e as usize].genre as u8).collect());
        paquet.longs("a_evt", s.appels.iter().map(|a| a.evt).collect());
        paquet.longs("a_quand", s.appels.iter().map(|a| a.quand).collect());
        paquet.courts("a_ou", s.appels.iter().map(|a| a.ou).collect());
        paquet.longs("a_hommes", s.appels.iter().map(|a| a.hommes).collect());
        paquet.longs("a_n_entres", s.appels.iter().map(|a| a.entres.len() as u32).collect());
        paquet.longs("a_n_sortis", s.appels.iter().map(|a| a.sortis.len() as u32).collect());
        let entres: Vec<_> = s.appels.iter().flat_map(|a| a.entres.iter().copied()).collect();
        paquet.longs("a_entres", entres.iter().map(|e| e.id).collect());
        paquet.octets("a_armes", entres.iter().map(|e| e.arme.map_or(255, |a| a as u8)).collect());
        paquet.longs("a_sortis", s.appels.iter().flat_map(|a| a.sortis.iter().copied()).collect());
        Some(paquet.finir())
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};
    use std::collections::BTreeMap;

    fn monde() -> Loupe {
        let mut t = Terre::creer(11, Taille::Royaume, None).unwrap();
        for _ in 0..500 {
            t.passer_un_an();
            if !t.annales.appels.is_empty() && !t.armees.is_empty() { break; }
        }
        Loupe::new(t)
    }

    /// La scène reçoit toutes les identités de l'armée, et chaque halte reconstruit le compte enregistré.
    #[test]
    fn la_route_d_un_aid_garde_tous_ses_membres() {
        let w = monde();
        let (p, evt) = w.annales.appels.iter().find_map(|a| a.entres.first().map(|e| (e.id, a.evt))).expect("une armée et un membre");
        let s = w.marche_de(p).expect("ce membre a une route");
        assert!(s.armees.contains(&evt));
        let premier = s.appels.iter().find(|a| a.evt == evt).unwrap();
        assert_eq!(premier.entres.len(), premier.hommes as usize, "la première halte donne tout le monde, sans plafond");
        let mut membres: BTreeMap<Eid, BTreeMap<Aid, Option<super::super::melee::Arme>>> = BTreeMap::new();
        let mut vu = false;
        for a in s.appels {
            let m = membres.entry(a.evt).or_default();
            for &q in &a.sortis { m.remove(&q); }
            for e in &a.entres { m.insert(e.id, e.arme); }
            assert_eq!(m.len(), a.hommes as usize, "le compte de l'appel {}", a.quand);
            if a.evt == evt && m.contains_key(&p) { vu = true; }
        }
        assert!(vu, "la personne suivie est bien dans les membres reconstruits");
        assert!(w.fiche_de_quelqu_un(p).is_some_and(|f| f.blocs.iter().any(|b| matches!(b, crate::grand::fiches::Bloc::Geste("marche", q, _) if *q == p))), "sa fiche propose le voyage");
        assert!(w.marche(p).is_some_and(|v| v.len() > 64));
        assert!(w.marche_de(Aid::MAX).is_none(), "personne ne marche sous un Aid absent");
    }
}
