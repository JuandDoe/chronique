//! Les lieux, les ordres et les sauvegardes : mêmes ordres, même partie.

use super::*;

#[test]
fn tout_village_se_parcourt() {
    for g in 1..=4 {
        let w = monde(g, 0);
        for l in 0..w.lieux.len() {
            let p = Plan::new(&w, l);
            assert!(p.batiments.iter().filter(|b| b.usage == Usage::Logis).count() >= 8, "graine {g}, {} : trop peu de maisons", w.lieux[l].nom);
            for u in [Usage::Taverne, Usage::Forge, Usage::Atelier, Usage::Chapelle] { assert!(p.premier(u).is_some(), "graine {g}, {} : pas de {u:?}", w.lieux[l].nom); }
            assert!(!p.champs.is_empty() && p.sorties.len() == w.lieux[l].voisins.len());
            // Chaque pièce a sa porte, et l'on y atteint tout, sauf la cage.
            for b in &p.batiments {
                let k = b.piece.as_ref().expect("une pièce");
                assert!(!k.places.is_empty() && (b.usage != Usage::Logis || !k.lits.is_empty() && k.coffre.is_some()), "graine {g}, {} : {:?} mal meublé", w.lieux[l].nom, b.usage);
                for &c in k.places.iter().chain(&k.lits).chain([&k.service]) { assert!(p.chemin(b.porte, c).is_some(), "graine {g}, {} : {:?} {c:?} est muré", w.lieux[l].nom, b.usage); }
                if let Some(c) = k.cellule { assert!(p.sol(c.fond).passe() && p.chemin(b.porte, c.fond).is_none(), "graine {g} : une cage ouverte"); }
            }
            let milieux = p.champs.iter().map(|z| (z.x + z.l / 2, z.y + z.h / 2));
            for c in p.batiments.iter().map(|b| b.porte).chain(p.sorties.iter().map(|s| s.1)).chain(milieux) {
                assert!(p.chemin((CENTRE.0, CENTRE.1 + 1), c).is_some(), "graine {g}, {} : {c:?} est inaccessible", w.lieux[l].nom);
            }
        }
    }
}

#[test]
fn les_journees_suivent_la_chronique() {
    // Il faut rester au village pour en voir les journées : on cherche un monde où personne n'enlève le joueur ces jours-là.
    assert!((11..30).any(des_journees_tranquilles), "jamais six jours tranquilles");
}

#[test]
fn memes_ordres_meme_partie() {
    let jouer = || {
        let w = monde(3, 30);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        while !b.corps.iter().any(|c| c.qui != b.moi && c.dedans.is_none()) { b.tic(); }
        let q = b.corps.iter().find(|c| c.qui != b.moi && c.dedans.is_none()).unwrap().qui;
        let mut parle = false;
        for t in 0..JOUR + JOUR / 2 {
            if t == 50 { b.ordonner(Ordre::Aller(60 * CASE, 58 * CASE)); }
            if t == 900 { b.ordonner(Ordre::Parler(q)); }
            b.tic();
            parle |= b.parole.as_ref().is_some_and(|p| p.0 == q) || b.comptoir.as_ref().is_some_and(|c| c.titre == b.w.nom(q));
        }
        let ou: Vec<(Pid, i32, i32)> = b.corps.iter().map(|c| (c.qui, c.x, c.y)).collect();
        assert!(parle, "on n'a pas pu lui parler");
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

#[test]
fn une_partie_se_sauve_et_se_reprend() {
    let d = dossier("parties");
    let depart = Depart { graine: 5, annees: 20, lieu: 2, qui: None, temoin: false };
    let (mut p, mut b) = Partie::commencer(&d, depart.clone()).unwrap();
    // Personne d'autre ne peut écrire en même temps.
    assert!(Partie::reprendre(&p.chemin, &mut |_| ()).is_err_and(|e| e.contains("déjà ouverte")));
    jouer(&mut b, 8000);
    assert!(p.sauver(&b).unwrap() && !p.sauver(&b).unwrap());
    let avant = std::fs::read_to_string(&p.chemin).unwrap();
    jouer(&mut b, 3000);
    p.sauver(&b).unwrap();
    // Une sauvegarde ne fait qu'ajouter.
    let t = std::fs::read_to_string(&p.chemin).unwrap();
    assert!(t.starts_with(&avant) && t.len() > avant.len());
    let (chemin, juste) = (p.chemin.clone(), (b.empreinte(), b.journal.clone()));
    drop(p);

    // Coupure de courant au milieu d'une ligne : on reprend juste avant, et l'on continue.
    std::fs::write(&chemin, format!("{t}ordre 99")).unwrap();
    let (mut p, mut c) = Partie::reprendre(&chemin, &mut |_| ()).unwrap();
    assert_eq!((c.empreinte(), c.journal.clone()), juste);
    assert_eq!(std::fs::read_to_string(&chemin).unwrap(), t);
    jouer(&mut b, 2000);
    jouer(&mut c, 2000);
    assert_eq!(b.empreinte(), c.empreinte());
    p.sauver(&c).unwrap();
    drop(p);

    // Exporter puis importer redonne la même partie, sans rien écraser.
    let ailleurs = d.join("copie.txt");
    exporter(&chemin, &ailleurs).unwrap();
    assert!(exporter(&chemin, &ailleurs).is_err_and(|e| e.contains("existe déjà")));
    let copie = importer(&ailleurs, &d, &mut |_| ()).unwrap();
    assert!(copie != importer(&ailleurs, &d, &mut |_| ()).unwrap());
    assert_eq!(Partie::reprendre(&copie, &mut |_| ()).unwrap().1.empreinte(), c.empreinte());
    // Relire donne la même histoire et sa carte, même pendant qu'on y joue, sans toucher au fichier.
    let (ouverte, texte) = (Partie::reprendre(&copie, &mut |_| ()).unwrap(), std::fs::read_to_string(&copie).unwrap());
    let (r, o) = relire(&copie, &mut |_| ()).unwrap();
    assert!(r.empreinte() == ouverte.1.empreinte() && std::fs::read_to_string(&copie).unwrap() == texte);
    assert_eq!((o.terres[0][0].0, o.terres.len()), (AN_DEBUT * 12, r.w.lieux.len()));
    drop(ouverte);
    let v = parties(&d);
    assert!(v.len() == 3 && v.iter().all(|x| x.1 == depart));
    // La même graine recommence à côté.
    assert!(Partie::commencer(&d, depart).unwrap().0.chemin != chemin);

    // Une correction du programme garde les parties : seul le dernier chiffre change.
    let correctif = |t: &str| { let (a, b) = t.split_once("\nversion ").unwrap(); let (v, c) = b.split_once(' ').unwrap(); format!("{a}\nversion {}.999 {c}", v.rsplit_once('.').unwrap().0) };
    std::fs::write(&copie, correctif(&std::fs::read_to_string(&chemin).unwrap())).unwrap();
    assert!(relire(&copie, &mut |_| ()).is_ok(), "un simple correctif ne doit pas perdre la partie");

    // Un fichier étranger, trafiqué ou d'une autre version est refusé, et laissé tel quel.
    let t = std::fs::read_to_string(&chemin).unwrap();
    let essais = [("coucou\n".into(), "pas une partie"), (t.replacen("version ", "version 9", 1), "autre version"), (t.replacen("\ngraine", "9\ngraine", 1), "autre version"), (t.replacen("graine 5", "graine 6", 1), "à l'identique"), (t.replacen("lieu 2", "lieu 999", 1), "n'existe pas"), (t.replacen("ordre ", "ordre x", 1), "abîmée")];
    for (faux, raison) in essais {
        let f = d.join("faux.partie");
        std::fs::write(&f, &faux).unwrap();
        for e in [Partie::reprendre(&f, &mut |_| ()).err(), importer(&f, &d, &mut |_| ()).err()] { let e = e.unwrap(); assert!(e.contains(raison), "attendu « {raison} », reçu « {e} »"); }
        assert_eq!(std::fs::read_to_string(&f).unwrap(), faux);
    }
    std::fs::remove_dir_all(&d).unwrap();
}

/// Si ce test échoue, les règles de la bulle ont changé : les parties sauvegardées ne se rejoueraient plus.
/// Si c'est voulu, augmenter `REGLES` dans `partie.rs`, recopier les valeurs, et prévenir le joueur.
#[test]
fn les_parties_en_cours_se_rejouent_encore() {
    if ailleurs() != 0 { return; }
    const TEMOIN: (u32, u64) = (47, 2429163983499739353);
    let w = monde(7, 30);
    let l = peuple(&w);
    let mut b = Bulle::new(w, l);
    jouer(&mut b, JOUR * 3);
    assert_eq!((REGLES, b.empreinte()), TEMOIN);
}

/// On peut reprendre la vie d'un autre : son toit, sa chaîne, ses dettes. Et la même partie se rejoue.
#[test]
fn on_reprend_la_vie_d_un_autre() {
    // Le premier monde où chaque destin se trouve.
    let mut vus = std::collections::BTreeMap::new();
    for age in [50, 90, 130, 170, 210] {
        if vus.len() == 7 { break; }
        let fils = ensemble(1..=30, |g| (g, monde(g, age).sorts()));
        for (g, v) in fils { for s in v { vus.entry(s.destin).or_insert((g, age, s)); } }
    }
    assert_eq!(vus.len(), 7, "destins : {vus:?}");
    ensemble(vus.into_values(), |(g, age, s)| {
            let jouer = || {
                let w = monde(g, age);
                let (nom, du, or, mine) = (w.nom(s.qui), w.dettes_de(s.qui).iter().map(|d| d.du).sum::<i64>(), w.personnes[s.qui].or(), w.captif(s.qui).is_some());
                let mut b = Bulle::dans_la_peau(w, s.qui);
                assert!(b.moi == s.qui && b.w.joue(s.qui) && b.w.nom(s.qui) == nom && b.corps_de(s.qui).is_some(), "graine {g}, {:?}", s.destin);
                assert_eq!((b.w.dettes_de(s.qui).iter().map(|d| d.du).sum::<i64>(), b.w.personnes[s.qui].or()), (du, or), "{:?}", s.destin);
                assert_eq!(mine, b.captif.is_some(), "graine {g}, {:?}", s.destin);
                assert_eq!(b.corps.iter().filter(|c| c.qui == s.qui).count(), 1);
                assert!(b.journal.iter().any(|x| x.1.contains(&nom)) && !b.journal.iter().any(|x| x.1.contains('{')));
                for t in 0..3 * JOUR { if t % 977 == 0 { b.ordonner(Ordre::Travailler); } b.tic(); }
                (b.journal, empreinte(&b.w))
            };
            assert_eq!(jouer(), jouer(), "graine {g}, {:?}", s.destin);
    });
    // Mort, on en prend une autre ; vivant, non.
    let mut b = (2..30).map(|g| { let w = monde(g, 50); let l = peuple(&w); Bulle::new(w, l) }).find(|b| b.w.sorts().len() > 3).unwrap();
    let s = b.w.sorts()[0];
    let moi = b.moi;
    b.ordonner(Ordre::Incarner(s.qui));
    assert_eq!(b.moi, moi);
    b.w.personnes[moi].naissance -= 80 * 12;
    for _ in 0..200 { if b.w.vivant(moi) { b.w.avancer(1); } }
    assert!(!b.w.vivant(moi));
    let s = b.autres_vies()[0];
    b.ordonner(Ordre::Incarner(s.qui));
    assert!(b.moi == s.qui && b.vies.len() == 2 && b.corps_de(s.qui).is_some());
    for _ in 0..JOUR { b.tic(); }
}

/// Le même monde, sans nous : le même jour de départ, d'autres morts. On le regarde sans rien changer ici.
#[test]
fn on_voit_le_monde_sans_soi() {
    let fils = ensemble(1..=8, |g| {
        let w = monde(g, 40);
        // Une vie d'inconnu, ou celle de quelqu'un d'ici.
        let sort = w.sorts().first().map(|s| s.qui).filter(|_| g % 2 == 0);
        let l = peuple(&w);
        let mut b = match sort { Some(q) => Bulle::dans_la_peau(w, q), None => Bulle::new(w, l) };
        let tot = b.sans_moi();
        assert!(tot.recit.contains("on ne verrait pas la différence") && tot.ombres.is_empty(), "graine {g}, le premier jour : {}", tot.recit);
        for t in 0..JOUR { if t % 600 == 0 { if let Some(q) = b.corps.iter().find(|c| c.qui != b.moi && b.w.adulte(c.qui)).map(|c| c.qui) { b.ordonner(Ordre::Attaquer(q)); } } b.tic(); }
        b.w.avancer(25 * 12);
        let avant = empreinte(&b.w);
        let a = b.sans_moi();
        assert_eq!(avant, empreinte(&b.w), "regarder l'autre monde a changé celui-ci");
        assert!(!a.recit.contains('{') && a.recit.contains("morts ici") && a.recit == b.sans_moi().recit, "graine {g} : {}", a.recit);
        assert!(a.ombres.iter().all(|&p| !b.w.vivant(p) && b.w.personnes[p].lieu == b.lieu));
        assert_eq!(sort.is_some(), a.recit.contains(", sans toi : "), "graine {g}");
        if g < 3 { eprintln!("{}", a.recit); }
        a.ombres.len()
    });
    let n: usize = fils.into_iter().sum();
    assert!(n > 0, "personne ne manque nulle part");
}

/// On lit sur les visages, mais pas dans les têtes : la raison ne s'affiche que si l'on y était, ou si l'on s'est parlé. De retour, on voit ce qu'on a laissé.
#[test]
fn on_sait_pourquoi() {
    let fils = ensemble(1..=24, |g| {
        let w = monde(g, 30);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (moi, mut cible, mut n, mut suite) = (b.moi, None, [0; 5], false);
        // Les uns frappent deux jours, les autres attendent qu'on les prenne pour juge. Puis la route, et le retour, encore et encore.
        let juge = |b: &Bulle| b.w.evts.iter().rev().any(|e| e.titre.contains(" donne raison à ") && e.acteurs[0].1 == moi);
        for t in 0..JOUR * 24 {
            if let Some(i) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|x| x.mots.contains("donner raison"))) { b.ordonner(Ordre::Choisir(i)); }
            if t % 100 == 0 && b.w.vivant(moi) {
                let ici = b.route.is_none() && b.lieu == l;
                if b.tic < JOUR * 3 && ici && g % 2 == 0 { querelleur(&mut b, &mut cible); } else if b.tic < JOUR * 9 && ici && g % 2 == 1 && !juge(&b) { if b.exigence().is_some() { b.ordonner(Ordre::Payer); } } else if !captif(&mut b) && !b.a_terre(moi) && b.corps_de(moi).is_some_and(|c| c.chemin_vide() && !c.en_combat()) {
                    if b.exigence().is_some() { b.ordonner(Ordre::Payer); }
                    else if b.tic % JOUR > JOUR / 3 || !ici { let s = b.plan.sorties.iter().find(|s| s.0 == l).unwrap_or(&b.plan.sorties[0]).1; b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                }
            }
            b.tic();
            // Pendant qu'on est loin, quelque chose arrive au village à cause de nous.
            if !suite && b.route.is_some() {
                if let Some(c) = b.w.evts.iter().rposition(|e| e.acteurs.contains(&(Role::Acteur, moi))) {
                    b.w.evts.push(Evenement { date: b.w.date, genre: Genre::Affront, lieu: l, titre: "On en parle encore".into(), texte: "Cela arrive.".into(), acteurs: vec![], maisons: Default::default(), causes: vec![c], poids: 60 });
                    suite = true;
                }
            }
            if t % 500 == 0 {
                for q in b.corps.iter().map(|c| c.qui).filter(|&q| q != moi).collect::<Vec<_>>() {
                    let Some(r) = b.regard(q) else { continue };
                    assert!(!r.contains('{') && !r.contains('<') && b.fiche(q).contains(&r), "graine {g} : {r}");
                    let n_ = b.w.opinion(q, moi);
                    assert_eq!(r.starts_with("T'en veut") || r.starts_with("Te hait"), n_ <= -25, "graine {g} : {r}, {n_}");
                    if r.contains(" : ") { n[0] += 1; } else { n[1] += 1; }
                }
            }
            n[2] += b.parole.as_ref().is_some_and(|p| p.1.contains("oublié") || p.1.contains("de loin") || p.1.contains("On n'est pas quittes") || p.1.contains("Tu oses")) as usize;
        }
        n[3] = b.journal.iter().filter(|x| x.1.starts_with("En ton absence")).count();
        for x in b.journal.iter().filter(|x| x.1.contains("vient de toi")) { eprintln!("{}", x.1); }
        n[4] = b.journal.iter().filter(|x| x.1.contains("la suite de ceci")).count();
        n
    });
    let mut s = [0; 5];
    for v in fils { for i in 0..5 { s[i] += v[i]; } }
    assert!(s[0] > 20 && s[1] > 20 && s[3] > 0, "raisons sues, airs sans raison, rappels, absences, suites : {s:?}");
}

/// Le sac, les tiens, l'étal : ce qu'on y choisit se fait, rien ne se perd, et cela s'enregistre avec la partie.
#[test]
fn on_se_sert_des_ecrans() {
    let w = monde(3, 40);
    let l = peuple(&w);
    let mut b = Bulle::new(w, l);
    let moi = b.moi;
    let ami = b.corps.iter().map(|c| c.qui).find(|&q| q != moi && b.w.adulte(q)).unwrap();
    b.bande.push(ami);
    let arme = |b: &Bulle, q: Pid| b.corps_de(q).unwrap().arme;
    b.corps.iter_mut().find(|c| c.qui == moi).unwrap().arme = Arme::Epee;
    b.sac = vec![EnSac { quoi: Objet::Arme(Arme::Gourdin), etat: 60 }, EnSac { quoi: Objet::Armure(Morceau::Tete, Armure::Cuir), etat: 80 }, EnSac { quoi: Objet::Manteau, etat: 100 }];
    // Moins bon, mais c'est nous qui choisissons ; et l'on revient en arrière.
    b.ordonner(Ordre::Mettre(0, moi));
    assert!(arme(&b, moi) == Arme::Gourdin && b.sac[0].quoi == Objet::Arme(Arme::Epee) && b.sac.len() == 3);
    b.ordonner(Ordre::Mettre(0, moi));
    assert!(arme(&b, moi) == Arme::Epee && b.sac[0] == EnSac { quoi: Objet::Arme(Arme::Gourdin), etat: 60 });
    // Ce qu'on met sur un autre se voit sur lui. Mains nues, il n'a rien à rendre.
    b.corps.iter_mut().find(|c| c.qui == ami).unwrap().arme = Arme::Poings;
    b.w.personnes[ami].manteau = false;
    for n in [2, 1, 0] { b.ordonner(Ordre::Mettre(n, ami)); }
    assert!(arme(&b, ami) == Arme::Gourdin && b.corps_de(ami).unwrap().harnois.piece(Morceau::Tete) != Armure::Rien && b.w.personnes[ami].manteau);
    assert!(b.porte(ami).iter().any(|a| a.nom.contains("gourdin") && a.etat == 60), "{:?}", b.porte(ami));
    // À qui n'est pas des nôtres, on ne met rien.
    b.sac = vec![EnSac { quoi: Objet::Arme(Arme::Marteau), etat: 100 }];
    let autre = b.corps.iter().map(|c| c.qui).find(|&q| q != moi && q != ami).unwrap();
    b.ordonner(Ordre::Mettre(0, autre));
    b.ordonner(Ordre::Mettre(7, moi));
    assert_eq!(b.dans_le_sac().len(), 1);
    b.ordonner(Ordre::Jeter(0));
    b.ordonner(Ordre::Jeter(0));
    assert!(b.dans_le_sac().is_empty());
    b.ordonner(Ordre::Confier(ami, Some(Emploi::Garder)));
    assert_eq!(b.tache_de(ami), Some(Emploi::Garder));
    b.ordonner(Ordre::Confier(ami, None));
    assert_eq!(b.tache_de(ami), None);
    // Sans étal devant soi, on ne troque rien.
    b.ordonner(Ordre::Troquer(Denree::Sel, true));
    assert_eq!(b.commerce.charge(), 0);
    enrichir(&mut b.w, moi, 60);
    // Le village a de quoi racheter ce qu'on lui rend.
    enrichir(&mut b.w, moi, 40);
    b.w.payer(Bourse::Personne(moi), Bourse::Lieu(l), 40);
    b.w.lieux[l].matiere.reserves = [200; 5];
    while b.heure().0 != 9 { b.tic(); }
    assert!(commander(&mut b, Usage::Atelier, "s'achète et se vend"));
    let rayon = |b: &Bulle| b.etal().unwrap().into_iter().find(|r| r.quoi == Denree::Sel).unwrap();
    let (r, avant) = (rayon(&b), b.w.personnes[moi].or());
    b.ordonner(Ordre::Troquer(Denree::Sel, true));
    assert!(b.w.personnes[moi].or() == avant - r.achat && rayon(&b).mien == 1);
    let (r, avant) = (rayon(&b), b.w.personnes[moi].or());
    b.ordonner(Ordre::Troquer(Denree::Sel, false));
    assert!(b.w.personnes[moi].or() == avant + r.vente && rayon(&b).mien == 0 && b.w.or_total() == b.w.or_initial + b.w.or_frappe);
}

/// De retour au village, on apprend d'abord ce qui y est né de nos actes, et de quel acte.
#[test]
fn on_retrouve_ce_qu_on_a_seme() {
    let w = monde(3, 40);
    let l = peuple(&w);
    let mut b = Bulle::new(w, l);
    let moi = b.moi;
    // Un serment dit ici, sur la place : c'est un acte de nous. Quelqu'un, plus tard, en tire les conséquences.
    b.ordonner(Ordre::Jurer);
    b.ordonner(Ordre::Choisir(0));
    let acte = b.w.jure_de(moi).unwrap().evt;
    let marcher = |b: &mut Bulle, vers: Option<Lid>| {
        for t in 0..JOUR * 3 {
            if b.route.is_none() == vers.is_some() && vers.is_none_or(|v| b.lieu == v) { return true; }
            if !b.w.vivant(moi) || b.captif.is_some() { return false; }
            if t % 60 == 0 && !b.a_terre(moi) {
                let c = b.plan.sorties.iter().find(|s| vers == Some(s.0)).unwrap_or(&b.plan.sorties[0]).1;
                b.ordonner(if b.exigence().is_some() { Ordre::Payer } else { Ordre::Aller(c.0 * CASE, c.1 * CASE) });
            }
            b.tic();
        }
        false
    };
    assert!(marcher(&mut b, None), "pas sorti du village");
    let (date, qui) = (b.w.date, b.w.par_lieu[l].iter().copied().find(|&p| p != moi).unwrap());
    b.w.evts.push(Evenement { date, genre: Genre::Affront, lieu: l, titre: format!("{{p:{qui}}} parie contre nous"), texte: String::new(), acteurs: vec![(Role::Acteur, qui)], maisons: Default::default(), causes: vec![acte], poids: 30 });
    assert!(marcher(&mut b, Some(l)), "pas revenu");
    assert!(b.journal.iter().any(|j| j.1.contains("parie contre nous. C'est la suite de ceci : ")), "{:?}", b.journal);
}

/// Chaque allure existe, et se reconnaît sur le plan.
#[test]
fn les_villages_ne_se_ressemblent_pas() {
    let mut vus = [0; 4];
    for g in 1..=4 {
        let w = monde(g, 0);
        for l in 0..w.lieux.len() {
            let (p, a) = (Plan::new(&w, l), Allure::de(&w, l));
            // Au bord du fleuve, on bâtit où l'on peut.
            if p.quai.is_some() { continue; }
            let toits: Vec<Case> = p.batiments.iter().filter(|b| b.usage == Usage::Logis).map(|b| (b.zone.x + b.zone.l / 2, b.zone.y + b.zone.h / 2)).collect();
            let part = |bon: &dyn Fn(Case) -> bool| 100 * toits.iter().filter(|&&c| bon(c)).count() / toits.len();
            let couche = p.sorties[0].1.1 == CENTRE.1;
            let juste = match a {
                Allure::Ramasse => part(&|c| carre(c, CENTRE) <= 30 * 30),
                Allure::EnRue => part(&|c| if couche { (c.1 - CENTRE.1).abs() <= 11 } else { (c.0 - CENTRE.0).abs() <= 11 }),
                Allure::EnCercle => part(&|c| (18 * 18..=33 * 33).contains(&carre(c, CENTRE))),
                Allure::Eparpille => part(&|c| carre(c, CENTRE) > 19 * 19),
            };
            eprintln!("graine {g}, {} : {a:?}, {} toits, {} champs, {juste} %", w.lieux[l].nom, toits.len(), p.champs.len());
            assert!(juste >= 65, "graine {g}, {} : {a:?} à {juste} %", w.lieux[l].nom);
            vus[a as usize] += 1;
        }
    }
    assert!(vus.iter().all(|&n| n >= 5), "{vus:?}");
}
