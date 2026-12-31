//! Emporter une chronique dans Obsidian. Les pages sont celles de la carte, les liens ne vont qu'aux pages écrites.
//!
//! Repères : `choisir()` part du feuilleton et des tables, `chemin()` distingue les homonymes, `coffre()` écrit dans un dossier neuf.

use super::dits::clair;
use super::fiches::{Fiche, PAGES};
use super::loupe::Loupe;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

type Jeton = (char, u32);
type Pages = BTreeMap<Jeton, Fiche>;

/// Le numéro distingue deux Jeanne et deux villes du même nom. Aucun titre ne peut créer un sous-dossier.
fn chemin((c, n): Jeton, f: &Fiche) -> String {
    let dossier = match c {
        'x' if n == 0 => return "Accueil".into(),
        'h' if n == 0 => return "Le feuilleton".into(),
        'h' => "Feuilleton", 'e' => "Journées", 'p' => "Gens", 'l' => "Lieux", 'f' => "Pays", 'm' => "Maisons",
        'g' => "Guerres", 'u' => "Peuples", 'c' => "Cultes", 'k' => "Frontières", _ => "Tables",
    };
    let titre: String = clair(&f.titre).chars().take(64).map(|c| if c.is_alphanumeric() || " -'’".contains(c) { c } else { ' ' }).collect();
    let titre = titre.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("{dossier}/{n:03} - {titre}")
}

impl Loupe {
    /// Tout le feuilleton, ses protagonistes et les fiches les plus citées par les tables, par genre.
    /// On s'arrête aux noms cités directement, sinon les liens de famille mèneraient à des millions de pages.
    fn choisir(&self) -> Pages {
        let mut pages = Pages::new();
        let mut mentions = BTreeMap::<Jeton, usize>::new();
        let mut garder = BTreeSet::new();
        let tables = PAGES.iter().enumerate().filter(|(_, (nom, _))| *nom != "masque").map(|(i, _)| ('x', i as u32));
        let episodes = (0..=self.episodes().len() as u32).map(|i| ('h', i));
        for (c, n) in episodes.chain(tables) {
            let Some(f) = self.fiche(c, n) else { continue };
            f.markdown(|q, k, _| {
                if c == 'h' { garder.insert((q, k)); }
                else { *mentions.entry((q, k)).or_default() += 1; }
                String::new()
            });
            pages.insert((c, n), f);
        }
        let mut cites: Vec<_> = mentions.into_iter().map(|((q, k), n)| (q, Reverse(n), k)).collect();
        cites.sort_unstable();
        for liste in cites.chunk_by(|x, y| x.0 == y.0) {
            for &(q, _, k) in liste.iter().take(24) { garder.insert((q, k)); }
        }
        let mut famille = BTreeSet::new();
        let mut vies = vec![];
        for j @ (c, n) in garder {
            if pages.contains_key(&j) { continue; }
            if c == 'p' {
                if let Some(v) = self.vie(n) {
                    famille.insert(n);
                    if v.mere != 0 { famille.insert(v.mere); }
                    vies.push((n, v));
                }
            } else if let Some(f) = self.fiche(c, n) { pages.insert(j, f); }
        }
        let enfants = self.enfants(&famille);
        // En remontant toutes les lignées ensemble, chaque seau du registre ne s'ouvre qu'une fois.
        let mut meres = BTreeMap::new();
        let depart = vies.iter().filter(|(_, v)| v.mere != 0).map(|(_, v)| (v.mere, ())).collect();
        self.remonter(depart, |q, m, (), file| {
            meres.insert(q, *m);
            if m.mere != 0 { file.insert(m.mere, ()); }
            true
        });
        for (p, v) in vies { pages.insert(('p', p), self.avec_enfants(p, v, &enfants, &meres)); }
        pages
    }

    /// Ne jamais modifier un coffre existant, même vide. L'accueil se pose en dernier.
    pub fn coffre(&self, dossier: &Path) -> io::Result<usize> {
        fs::create_dir(dossier)?;
        let pages = self.choisir();
        File::create_new(dossier.join("Affiche.svg"))?.write_all(self.affiche().as_bytes())?;
        let noms: BTreeMap<_, _> = pages.iter().map(|(&j, f)| (j, chemin(j, f))).collect();
        let lien = |c, n, s: &str| match noms.get(&(c, n)) {
            Some(ou) => format!("[[{ou}|{s}]]"),
            None if s == "↪" => String::new(),
            None => s.to_string(),
        };
        let accueil = ('x', 0);
        for (&j, f) in pages.iter().filter(|(&j, _)| j != accueil).chain(pages.get_key_value(&accueil)) {
            let chemin = dossier.join(format!("{}.md", noms[&j]));
            if let Some(parent) = chemin.parent() { fs::create_dir_all(parent)?; }
            let mut fichier = File::create_new(chemin)?;
            fichier.write_all(f.markdown(lien).as_bytes())?;
            if j == accueil { writeln!(fichier, "## L’affiche\n\n![[Affiche.svg]]")?; }
            if j != accueil && j.0 != 'h' { writeln!(fichier, "---\n\n[[Accueil]] · [[Le feuilleton]]")?; }
        }
        Ok(pages.len())
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    #[test]
    fn chaque_lien_du_coffre_aboutit_et_aucune_note_ne_se_perd() {
        let mut t = Terre::creer(9, Taille::Royaume, None).unwrap();
        for _ in 0..55 { t.passer_un_an(); }
        let w = Loupe::new(t);
        for (l, ids) in w.releve().figures_nees.iter().enumerate() {
            let attendus = w.figures.keys().copied().filter(|&p| w.vie(p).is_some_and(|v| v.lieu_ne as usize == l));
            assert!(ids.iter().map(|x| x.0).eq(attendus));
        }
        let d = std::env::temp_dir().join(format!("chronique-coffre-{}", std::process::id()));
        let n = w.coffre(&d).unwrap();
        let accueil = fs::read_to_string(d.join("Accueil.md")).unwrap();
        assert!(accueil.contains("Lire le feuilleton") && accueil.contains("[[Le feuilleton|"));
        assert!(accueil.contains("![[Affiche.svg]]") && d.join("Affiche.svg").is_file());
        assert_eq!(fs::read_dir(d.join("Feuilleton")).unwrap().count(), w.episodes().len());
        let mut fichiers = vec![d.clone()];
        let mut lus = 0;
        while let Some(p) = fichiers.pop() {
            if p.is_dir() { fichiers.extend(fs::read_dir(p).unwrap().map(|x| x.unwrap().path())); continue; }
            if p == d.join("Affiche.svg") { continue; }
            let s = fs::read_to_string(&p).unwrap();
            assert!(!s.contains(['⟦', '⟧']), "{p:?}");
            for lien in s.split("[[").skip(1) {
                let cible = lien.split_once("]]").unwrap().0.split('|').next().unwrap();
                if cible == "Affiche.svg" { continue; }
                assert!(d.join(format!("{cible}.md")).is_file(), "{p:?} → {cible}");
            }
            lus += 1;
        }
        assert_eq!(n, lus);
        let pages = w.choisir();
        // La terre d'avant entre dans le coffre comme les autres pages à part.
        let k = PAGES.iter().position(|p| p.0 == "avant").unwrap() as u32;
        assert!(pages.contains_key(&('x', k)));
        let p = w.evts[0].qui[0];
        assert_eq!(pages[&('p', p)].json(), w.fiche('p', p).unwrap().json());
        fs::write(d.join("Accueil.md"), "mes notes").unwrap();
        assert_eq!(w.coffre(&d).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(d.join("Accueil.md")).unwrap(), "mes notes");
        fs::remove_dir_all(d).unwrap();
    }
}
