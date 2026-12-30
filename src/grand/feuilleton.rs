//! Le feuilleton. Chaque génération a son épisode, qu'on peut lire sur la carte ou emporter dans le coffre.
//!
//! Repères : `decouper()` choisit un fait marquant et deux échos par tranche de vingt-cinq ans. `episode()` remonte ses causes, puis cherche ce qui en est venu avant la fin de la tranche. Le jeton h0 ouvre la table, h1 le premier épisode.

use super::ames::{an, en_toutes_lettres, DEBARQUEMENT};
use super::dits::{clair, majuscule};
use super::evts::{Eid, Evt, Genre, NULLE_PART};
use super::fiches::{combien, Fiche};
use super::loupe::Loupe;
use super::tables::FOLIES;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

const DUREE: i32 = 25 * 12;

pub(super) struct Episode {
    pub jour: Eid,
    pub fil: Vec<Eid>,
    echos: Vec<Eid>,
}

/// Un fait qui a une cause donne quelque chose à raconter. À poids égal, on préfère ce qu'on n'a pas encore vu.
fn note(x: &Evt, deja: &BTreeMap<Genre, i32>) -> i32 {
    let n = deja.get(&x.genre).copied().unwrap_or(0);
    let poids = if x.genre == Genre::Famine && x.n[0] == 0 { 10 } else { i32::from(x.poids).min(100) };
    poids + 12 * i32::from(x.pourquoi().next().is_some()) + 15 * i32::from(FOLIES.contains(&x.genre)) - 18 * n.min(5)
}

impl Loupe {
    /// Les tranches sont comptées depuis le débarquement. Prolonger la simulation ne décale pas les épisodes déjà lus.
    pub(super) fn episodes(&self) -> &[Episode] { self.feuilleton.get_or_init(|| self.decouper()) }

    fn decouper(&self) -> Vec<Episode> {
        let mut v = vec![];
        let mut deja = BTreeMap::new();
        let mut debut = 0;
        for tranche in self.evts.chunk_by(|x, y| (x.date - DEBARQUEMENT) / DUREE == (y.date - DEBARQUEMENT) / DUREE) {
            let fin = debut + tranche.len() as Eid;
            let ev = |e: Eid| &self.evts[e as usize];
            let valeur = |&e: &Eid| (note(ev(e), &deja), Reverse(e));
            let jour = if debut == 0 { 0 } else { (debut..fin).max_by_key(valeur).unwrap() };
            // Une cause peut venir d'un autre siècle. Elle se lit comme un rappel, à sa vraie date.
            let mut fil = self.etincelle(jour);
            if fil.len() == 1 {
                if let Some(c) = ev(jour).pourquoi().max_by_key(valeur) { fil.insert(0, c); }
            }
            // L'après doit descendre du jour choisi. Un événement arrivé dans le même village ne suffit pas.
            let mut suite = BTreeSet::from([jour]);
            for e in jour + 1..fin {
                if ev(e).pourquoi().any(|c| suite.contains(&c)) { suite.insert(e); }
            }
            if let Some(e) = suite.into_iter().skip(1).max_by_key(valeur) { fil.push(e); }
            let mut vus: BTreeSet<Genre> = fil.iter().map(|&e| ev(e).genre).collect();
            let mut echos = vec![];
            for _ in 0..2 {
                let Some(e) = (debut..fin).filter(|&e| !vus.contains(&ev(e).genre)).max_by_key(valeur) else { break };
                echos.push(e);
                vus.insert(ev(e).genre);
            }
            *deja.entry(ev(jour).genre).or_default() += 1;
            v.push(Episode { jour, fil, echos });
            debut = fin;
        }
        v
    }

    pub(super) fn episode(&self, n: u32) -> Option<Fiche> {
        let v = self.episodes();
        if n == 0 {
            let mut f = Fiche::new("Le feuilleton", combien(v.len() as i64, "épisode", "épisodes"));
            f.liste("", v.iter().enumerate().map(|(i, x)| {
                let (k, annee) = (i + 1, an(self.evts[x.jour as usize].date));
                let titre = majuscule(&self.titre_de(x.jour));
                let date = if titre.ends_with(&format!(" {annee}")) { String::new() } else { format!(" · an {annee}") };
                format!("⟦h{k}|{k}. {titre}⟧{date}")
            }).collect());
            f.dire("⟦x0|Retour au monde⟧");
            return Some(f);
        }
        let episode = v.get(n as usize - 1)?;
        let jour = episode.jour;
        let x = &self.evts[jour as usize];
        let mut f = Fiche::new(majuscule(&self.titre_de(jour)), format!("Le feuilleton · épisode {n} sur {} · {}", v.len(), en_toutes_lettres(x.date)));
        f.date = Some(x.date);
        f.lieu = (x.lieu != NULLE_PART).then_some(x.lieu);
        // Une disette peut durer plusieurs années de suite, mot pour mot. Garder la date du fait principal.
        let recit = self.dire(jour);
        let mut lus = BTreeSet::from([clair(&recit)]);
        for &e in &episode.fil {
            let d = self.evts[e as usize].date;
            if e == jour {
                f.fort(&recit);
                f.dire(format!("⟦e{e}|Ouvrir cette journée⟧"));
            } else {
                let phrase = self.dire(e);
                if !lus.insert(clair(&phrase)) { continue; }
                if e > jour { f.partie("Ce qui a suivi"); }
                f.dire(format!("⟦e{e}|{}⟧ · {phrase}", majuscule(&en_toutes_lettres(d))));
            }
        }
        f.fil("Dans ces années-là", episode.echos.iter().map(|&e| {
            let (d, s, p) = self.ligne(e);
            (d, format!("⟦e{e}|{}⟧ · {s}", super::ames::MOIS[d.rem_euclid(12) as usize]), p)
        }).collect());
        if (n as usize) < v.len() { f.partie(&format!("⟦h{}|Lire la suite →⟧", n + 1)); }
        else { f.partie("Fin des annales"); f.dire("⟦x0|Retour au monde⟧"); }
        let retour = if n > 1 { format!("⟦h{}|Épisode précédent⟧ · ", n - 1) } else { String::new() };
        f.dire(format!("{retour}⟦h0|Tous les épisodes⟧"));
        Some(f)
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    #[test]
    fn le_feuilleton_suit_les_causes_et_s_arrete_a_la_bonne_date() {
        let mut t = Terre::creer(5, Taille::Royaume, None).unwrap();
        t.date += DUREE - 1;
        let signe = t.arrive(Evt::new(Genre::Signe).a(0).qui(1));
        t.date += 1;
        let feu = t.arrive(Evt::new(Genre::Incendie).a(0).n(71, 33).car(signe).pese(90));
        let suite = t.arrive(Evt::new(Genre::Coupable).a(0).qui(2).car(feu));
        t.date += DUREE;
        t.arrive(Evt::new(Genre::Abandon).a(0).qui(3).car(feu).pese(100));
        let w = Loupe::new(t);
        assert_eq!(w.episodes().len(), 3);
        assert_eq!(w.episodes()[1].fil, [signe, feu, suite]);
        let f = w.fiche('h', 2).unwrap();
        assert_eq!((f.lieu, f.date), (Some(0), Some(DEBARQUEMENT + DUREE)));
        assert!(f.json().contains("⟦h3|"));
        assert!(!w.fiche('h', 3).unwrap().json().contains("⟦h4|"));
        assert!(w.fiche('h', u32::MAX).is_none());
        assert_eq!(w.fiche('h', 0).unwrap().json().matches("⟦h").count(), 3);
    }

    #[test]
    fn trois_ans_de_disette_ne_se_lisent_pas_trois_fois() {
        let mut t = Terre::creer(5, Taille::Royaume, None).unwrap();
        t.date += DUREE;
        let a = t.arrive(Evt::new(Genre::Famine).a(0));
        t.date += 12;
        let b = t.arrive(Evt::new(Genre::Famine).a(0).car(a));
        t.date += 12;
        t.arrive(Evt::new(Genre::Famine).a(0).car(b));
        let w = Loupe::new(t);
        let f = w.fiche('h', 2).unwrap();
        assert_eq!(f.date, Some(w.evts[b as usize].date));
        assert_eq!(f.json().matches("Les greniers sont vides").count(), 1);
        assert!(!f.json().contains("Ce qui a suivi"));
    }
}
