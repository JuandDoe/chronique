//! Les lois de la bulle : un lieu vu de près reste fidèle à la chronique, et se rejoue à l'identique.

use chronique::{bulle::{plan::*, *}, modele::*, sim, vivant::empreinte};

fn monde(graine: u64, annees: i32) -> Monde {
    let mut w = sim::creer(Config { graine, annees: 200, population: 500 });
    w.avancer(annees * 12);
    w
}

fn peuple(w: &Monde) -> Lid { (0..w.lieux.len()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap() }

#[test]
fn tout_village_se_parcourt() {
    for g in 1..=4 {
        let w = monde(g, 0);
        for l in 0..w.lieux.len() {
            let p = Plan::new(&w, l);
            assert!(p.batiments.iter().filter(|b| b.usage == Usage::Logis).count() >= 8, "graine {g}, {} : trop peu de maisons", w.lieux[l].nom);
            for u in [Usage::Taverne, Usage::Forge, Usage::Atelier, Usage::Chapelle] { assert!(p.premier(u).is_some(), "graine {g}, {} : pas de {u:?}", w.lieux[l].nom); }
            assert!(!p.champs.is_empty() && p.sorties.len() == w.lieux[l].voisins.len());
            let milieux = p.champs.iter().map(|z| (z.x + z.l / 2, z.y + z.h / 2));
            for c in p.batiments.iter().map(|b| b.porte).chain(p.sorties.iter().map(|s| s.1)).chain(milieux) {
                assert!(p.chemin((CENTRE.0, CENTRE.1 + 1), c).is_some(), "graine {g}, {} : {c:?} est inaccessible", w.lieux[l].nom);
            }
        }
    }
}

#[test]
fn les_journees_suivent_la_chronique() {
    let w = monde(10, 50);
    let l = peuple(&w);
    let mut b = Bulle::new(w, l);
    let mut dehors = [0; 24];
    for _ in 0..JOUR * 6 {
        b.tic();
        for c in &b.corps {
            let k = (c.x.div_euclid(CASE), c.y.div_euclid(CASE));
            assert!(b.plan.sol(k).passe(), "{} est dans un mur, en {k:?}", b.w.nom(c.qui));
            assert!(b.w.vivant(c.qui));
        }
        if b.tic.is_multiple_of(JOUR / 24) {
            let h = b.heure().0 as usize;
            dehors[h] += b.corps.iter().filter(|c| c.dedans.is_none()).count();
            // À midi, ceux que la chronique dit ici sont bien là.
            if h == 12 { for &p in &b.w.par_lieu[l] { assert!(b.corps_de(p).is_some(), "{} manque", b.w.nom(p)); } }
        }
    }
    assert_eq!(b.w.date - AN_DEBUT * 12, 50 * 12 + 6 - 1, "une journée vaut un mois");
    assert!(dehors[2] <= 6 + 6 && dehors[10] > 6 * 8, "dehors, heure par heure : {dehors:?}");
}

#[test]
fn memes_ordres_meme_partie() {
    let jouer = || {
        let w = monde(3, 30);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let q = b.corps.iter().find(|c| c.qui != b.moi && c.dedans.is_none()).unwrap().qui;
        for t in 0..JOUR + JOUR / 2 {
            if t == 50 { b.ordonner(Ordre::Aller(60 * CASE, 58 * CASE)); }
            if t == 900 { b.ordonner(Ordre::Parler(q)); }
            b.tic();
        }
        let ou: Vec<(Pid, i32, i32)> = b.corps.iter().map(|c| (c.qui, c.x, c.y)).collect();
        assert!(b.parole.as_ref().is_some_and(|p| p.0 == q), "on n'a pas pu lui parler");
        (ou, b.journal, b.parole, empreinte(&b.w))
    };
    assert_eq!(jouer(), jouer());
}

/// Rien de ce que vit le joueur n'est décidé sans lui. On peut le haïr, le soupçonner, le tuer ; pas le marier.
#[test]
fn personne_ne_choisit_a_la_place_du_joueur() {
    for g in 1..=6 {
        let mut w = monde(g, 20);
        let p = w.incarner(3);
        w.avancer(35 * 12);
        let q = &w.personnes[p];
        assert!(q.unions.is_empty() && q.amour.is_none() && q.maison.is_none() && q.liens.is_empty() && q.desseins.is_empty() && q.enfants.is_empty());
        assert!(!w.evts.iter().any(|e| e.acteurs.iter().any(|a| a.0 == Role::Acteur && a.1 == p) && !matches!(e.genre, Genre::Proces)), "graine {g}");
    }
}
