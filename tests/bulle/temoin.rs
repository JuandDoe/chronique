//! Regarder le monde sans personnage.

use super::*;

/// Trente jours sans joueur : le village vit, on suit quelqu'un, et rien ne se casse.
#[test]
fn on_regarde_sans_toucher() {
    let voix: usize = ensemble(1..=4, |g| {
        let w = monde(g, 50);
        let l = peuple(&w);
        let mut b = Bulle::regarder(w, l).unwrap();
        let q = b.corps.iter().map(|c| c.qui).find(|&q| b.w.adulte(q)).unwrap();
        b.ordonner(Ordre::Suivre(q));
        let (mut dites, mut derniere) = (0, None);
        for _ in 0..30 * JOUR {
            b.tic();
            assert!(b.temoin && b.w.joueur.is_none() && b.corps_de(b.moi).is_none(), "un témoin n'est nulle part");
            assert!(b.exigence().is_none() && b.comptoir.is_none() && b.captif.is_none(), "rien ne s'adresse à lui");
            if let Some(q) = b.suivi() { assert!(b.w.personnes[q].lieu == b.lieu || b.tic % JOUR != (JOUR / 6), "on l'a perdu"); }
            let dite = b.parole.as_ref().map(|p| p.2);
            if dite != derniere { derniere = dite; dites += dite.is_some() as usize; }
        }
        assert_eq!(b.w.lois(0), Vec::<String>::new());
        // Le reste des ordres ne s'adresse à personne.
        let avant = b.empreinte();
        for o in [Ordre::Payer, Ordre::Travailler, Ordre::Aller(10, 10), Ordre::Attaquer(q), Ordre::Batir, Ordre::Voir(9999), Ordre::Suivre(b.moi)] { b.ordonner(o); }
        assert_eq!(b.empreinte(), avant);
        dites
    }).into_iter().sum();
    assert!(voix > 100, "{voix} phrases entendues en quatre mois de trente jours");
}

/// Celui qu'on suit déménage : on y va avec lui. Il meurt : on le dit, et l'on reste.
#[test]
fn on_suit_quelqu_un_jusqu_au_bout() {
    let w = monde(1, 50);
    let l = peuple(&w);
    let mut b = Bulle::regarder(w, l).unwrap();
    let loin = (0..b.w.lieux.len()).find(|&v| v != l && b.w.lieux[v].hameau.is_none() && !b.w.par_lieu[v].is_empty()).unwrap();
    let q = b.w.par_lieu[loin].iter().copied().find(|&q| b.w.vie_libre(q)).unwrap();
    b.ordonner(Ordre::Suivre(q));
    assert_eq!((b.lieu, b.suivi()), (loin, Some(q)));
    b.w.placer(q, l);
    b.ordonner(Ordre::Suivre(q));
    assert_eq!(b.lieu, l);
    // Des années, une par une, jusqu'à sa mort.
    for _ in 0..100 { if b.suivi().is_none() { break; } b.ordonner(Ordre::Attendre); }
    assert!(!b.w.vivant(q) && b.suivi().is_none() && b.temoin);
    let nom = b.w.nom(q);
    assert!(b.journal.iter().any(|x| x.1.starts_with(&nom) && x.1.contains("est mort")), "on nous le dit");
    assert!(!b.qui_regarder().is_empty(), "il se passe toujours quelque chose quelque part");
}

/// On entre dans une vie, on la perd, et l'on se remet à regarder.
#[test]
fn on_passe_de_l_un_a_l_autre() {
    let mut b = Bulle::regarder(monde(2, 50), 0).unwrap();
    let q = b.w.vivants.iter().copied().find(|&q| b.w.vie_libre(q)).unwrap();
    b.ordonner(Ordre::Incarner(q));
    assert!(!b.temoin && b.moi == q && b.corps_de(q).is_some() && b.w.joueur == Some(q));
    // Tant qu'on vit, on ne sort pas de soi.
    b.ordonner(Ordre::Voir(1));
    assert!(!b.temoin && b.moi == q);
    // Le grand âge l'emporte ; puis on lui rend son vrai âge, pour ses parents.
    b.w.personnes[q].naissance -= 80 * 12;
    for _ in 0..400 { if b.w.vivant(q) { b.w.avancer(1); } }
    assert!(!b.w.vivant(q));
    b.w.personnes[q].naissance += 80 * 12;
    b.ordonner(Ordre::Voir(1));
    assert!(b.temoin && b.lieu == 1 && b.w.joueur.is_none());
    b.ordonner(Ordre::Renaitre);
    assert!(!b.temoin && b.lieu == 1 && b.corps_de(b.moi).is_some());
    for _ in 0..JOUR { b.tic(); }
    assert_eq!(b.w.lois(0), Vec::<String>::new());
}

/// Une partie de témoin se sauve et se rejoue comme les autres.
#[test]
fn un_temoin_se_reprend() {
    let d = std::env::temp_dir().join(format!("chronique-temoin-{}", std::process::id()));
    let (mut p, mut b) = Partie::commencer(&d, Depart { graine: 5, annees: 30, lieu: 2, qui: None, temoin: true }).unwrap();
    for _ in 0..JOUR { b.tic(); }
    let q = b.qui_regarder().first().map(|x| x.0).or(b.w.vivants.first().copied()).unwrap();
    for o in [Ordre::Suivre(q), Ordre::Attendre, Ordre::Voir(3)] { b.ordonner(o); for _ in 0..500 { b.tic(); } }
    p.sauver(&b).unwrap();
    let chemin = p.chemin.clone();
    drop(p);
    let c = Partie::reprendre(&chemin, &mut |_| ()).unwrap().1;
    assert!(c.temoin && c.empreinte() == b.empreinte() && c.journal == b.journal);
    std::fs::remove_dir_all(d).unwrap();
}
