//! Ce qui doit rester vrai dans tout monde, quelle que soit la graine.

#[cfg(feature = "sqlite")]
use chronique::base;
use chronique::{export::Plume, modele::*, sim};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

fn monde(graine: u64, annees: i32, population: usize) -> Monde {
    let mut w = sim::creer(Config { graine, annees, population });
    w.simuler();
    w
}

fn verifier(w: &Monde) {
    let g = w.cfg.graine;
    assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : de l'or est apparu ou a disparu");
    assert!(w.personnes.iter().all(|p| p.or >= 0) && w.maisons.iter().all(|m| m.or >= 0) && w.lieux.iter().all(|l| l.or >= 0 && l.peuple > 0));
    for (i, e) in w.evts.iter().enumerate() {
        for &c in &e.causes {
            assert!(c < i && w.evts[c].date <= e.date, "graine {g} : la cause {c} suit son effet {i}");
        }
        for &(r, p) in &e.acteurs {
            let q = &w.personnes[p];
            assert!(q.naissance <= e.date, "graine {g} : {} agit avant sa naissance", w.nom(p));
            if matches!(r, Role::Acteur | Role::Temoin) {
                assert!(q.mort.is_none_or(|m| m > e.date || q.evt_mort.is_some_and(|x| x >= i)), "graine {g} : {} est mort et agit : {}", w.nom(p), e.titre);
            }
        }
    }
    for (i, p) in w.personnes.iter().enumerate() {
        if let Some(m) = p.mere {
            let q = &w.personnes[m];
            assert!(q.sexe == Sexe::F && p.naissance - q.naissance >= 17 * 12, "graine {g} : mère trop jeune pour {}", w.nom(i));
            assert!(q.mort.is_none_or(|d| d >= p.naissance));
        }
        for d in [p.pere, p.pere_reel].into_iter().flatten() {
            assert!(w.personnes[d].sexe == Sexe::H && p.naissance - w.personnes[d].naissance >= 17 * 12, "graine {g} : père trop jeune pour {}", w.nom(i));
        }
        if let Some(c) = p.conjoint {
            assert_eq!(w.personnes[c].conjoint, Some(i));
            assert!(p.mort.is_none() && w.vivant(c));
        }
        assert_eq!(p.don != Don::Aucun, p.don != Don::Aucun && p.genes == 2, "un mage sans les deux allèles");
        for (&c, k) in &p.croyances {
            assert!(k.date >= w.rumeurs[c].date);
            assert!(k.source.is_none_or(|s| s != i));
        }
    }
    let actives = (0..w.maisons.len()).filter(|&m| w.active(m)).count();
    assert_eq!(actives, w.nb_maisons, "graine {g}");
    assert!(w.active(w.trone));
    for l in &w.lieux { assert!(w.active(l.proprietaire)); }
    // Les index doivent dire la même chose qu'une relecture complète du monde.
    for l in 0..w.lieux.len() {
        let v: Vec<Pid> = w.vivants.iter().copied().filter(|&p| w.personnes[p].lieu == l).collect();
        assert_eq!(w.par_lieu[l], v);
    }
    for m in 0..w.maisons.len() {
        let v: Vec<Pid> = w.vivants.iter().copied().filter(|&p| w.personnes[p].maison == Some(m)).collect();
        assert_eq!(w.par_maison[m], v);
    }
    for &p in w.vivants.iter().take(150) {
        let v: Vec<Pid> = w.vivants.iter().copied().filter(|&q| w.proche(p, q) > 0).collect();
        assert_eq!(w.parente(p), v);
    }
}

#[test]
fn les_lois_du_monde_tiennent() {
    for g in 1..=40 { verifier(&monde(g, 200, 500)); }
}

#[test]
fn un_grand_monde_tient_aussi() {
    verifier(&monde(7, 300, 3000));
}

fn fichiers(d: &Path, v: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() { fichiers(&p, v) } else { v.push(p) }
    }
}

#[test]
fn meme_graine_meme_monde_et_liens_valides() {
    let base_ = std::env::temp_dir().join(format!("chronique-test-{}", std::process::id()));
    let mut contenus: Vec<HashMap<PathBuf, String>> = vec![];
    for n in 0..2 {
        let w = monde(3, 200, 500);
        let pl = Plume::new(&w);
        let d = base_.join(n.to_string());
        pl.ecrire(&d).unwrap();
        #[cfg(feature = "sqlite")]
        base::ecrire(&w, &pl, &d.join("monde.db")).unwrap();
        let mut v = vec![];
        fichiers(&d, &mut v);
        contenus.push(v.into_iter().filter(|p| p.extension().is_some_and(|x| x == "md"))
            .map(|p| (p.strip_prefix(&d).unwrap().to_path_buf(), std::fs::read_to_string(&p).unwrap())).collect());
    }
    std::fs::remove_dir_all(&base_).unwrap();
    assert!(contenus[0] == contenus[1], "la même graine a donné deux mondes différents");

    let pages: HashMap<String, &String> = contenus[0].iter().map(|(p, t)| (p.file_stem().unwrap().to_str().unwrap().to_string(), t)).collect();
    assert_eq!(pages.len(), contenus[0].len(), "deux pages portent le même nom");
    let mut casses = HashSet::new();
    for t in contenus[0].values() {
        assert!(!t.contains("{p:") && !t.contains("{l:"), "jeton non résolu");
        for x in t.split("[[").skip(1) {
            let cible = x.split("]]").next().unwrap().split('|').next().unwrap();
            let (page, ancre) = cible.split_once('#').map_or((cible, None), |(a, b)| (a, Some(b)));
            if page == "carte.svg" { continue; }
            match pages.get(page) {
                None => { casses.insert(cible.to_string()); }
                Some(t) => if let Some(a) = ancre { if !t.contains(&format!(" {a}\n")) { casses.insert(cible.to_string()); } },
            }
        }
    }
    assert!(casses.is_empty(), "liens cassés : {casses:?}");
}

#[test]
fn les_maisons_meurent_et_renaissent() {
    let mut eteintes = 0;
    for g in 1..=12 {
        let w = monde(g, 900, 200);
        verifier(&w);
        eteintes += w.maisons.iter().filter(|m| m.eteinte.is_some()).count();
        let _ = Plume::new(&w).recits(5);
    }
    assert!(eteintes > 0, "aucune extinction : la règle n'est pas éprouvée");
}
