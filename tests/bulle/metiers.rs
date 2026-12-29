//! Gagner sa vie, et la perdre au jeu.

use super::*;

#[test]
fn on_travaille_on_mange_on_s_equipe() {
    // Des jours de printemps où personne ne vient nous vider les poches.
    let (mut b, avant, gagne, total, vus, tombe) = (10..120).find_map(|g| {
        let mut w = monde(g, 50);
        w.avancer(4);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let avant = b.w.personnes[b.moi].or();
        b.ordonner(Ordre::Travailler);
        for _ in 0..5000 { b.tic(); }
        let (moi, total) = (b.moi, b.w.or_total());
        let gagne = b.w.personnes[moi].or();
        let derange = b.journal.iter().any(|j| j.1.ends_with("vient vers toi.") || j.1.contains("s'en prend à"));
        // Un jour sans manger se sent, deux affaiblissent, quatre font tomber sans tuer.
        let (mut vus, mut tombe) = ([false; 3], false);
        for _ in 0..JOUR * 4 { b.tic(); if b.faim(moi) < 3 { vus[b.faim(moi) as usize] = true; } tombe |= b.a_terre(moi); }
        (!derange && !b.journal.iter().any(|j| j.1.contains("rigand") || j.1.contains("te met à terre") || j.1.contains("neige") || j.1.contains("plus de quoi te payer"))).then_some((b, avant, gagne, total, vus, tombe))
    }).expect("des journées calmes");
    let moi = b.moi;
    assert!(gagne > avant, "dix heures de travail n'ont rien rapporté : {:?}", b.journal);
    assert!(vus == [true; 3] && tombe && b.w.vivant(moi));
    while b.a_terre(moi) || b.heure().0 != 9 { b.tic(); }
    // Tout s'achète avec l'or des autres : rien ne se crée.
    for m in 0..b.w.maisons.len() { let n = 200 - b.w.personnes[moi].or(); b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), n); }
    for l in 0..b.w.lieux.len() { let n = 200 - b.w.personnes[moi].or(); b.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), n); }
    // Et l'on suppose des remises pleines : le reste est l'affaire de `on_coupe_une_route`.
    let l = b.lieu;
    b.w.lieux[l].matiere.reserves = [200; 5];
    assert!(commander(&mut b, Usage::Taverne, "manger") && b.faim(moi) == 0, "{} {:?} {:?}", b.faim(moi), b.comptoir, &b.journal[b.journal.len() - 12..]);
    assert!(commander(&mut b, Usage::Forge, "épée") && b.corps_de(moi).unwrap().arme == Arme::Epee);
    // Le fer s'achète à la forge, pièce par pièce.
    assert!(commander(&mut b, Usage::Forge, "une armure de fer"));
    let k = b.comptoir.as_ref().unwrap().choix.iter().position(|x| x.mots.contains("mailles")).unwrap();
    b.ordonner(Ordre::Choisir(k));
    let h = b.corps_de(moi).unwrap().harnois;
    assert!(h.piece(Morceau::Torse) == Armure::Mailles && h.piece(Morceau::Tete) == Armure::Rien);
    assert!(!commander(&mut b, Usage::Forge, "épée"), "on ne rachète pas ce qu'on a");
    assert!(commander(&mut b, Usage::Atelier, "manteau") && b.w.personnes[moi].manteau);
    b.sac = vec![EnSac { quoi: Objet::Arme(Arme::Marteau), etat: 100 }];
    assert!(commander(&mut b, Usage::Atelier, "vendre") && b.sac.is_empty());
    // Des brigands passent parfois : on paie, et l'on garde de quoi dormir.
    while b.heure().0 != 21 { if b.exigence().is_some() { b.ordonner(Ordre::Payer); } b.tic(); }
    for m in 0..b.w.maisons.len() { let n = 20 - b.w.personnes[moi].or(); b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), n.max(0)); }
    let jour = b.tic / JOUR;
    assert!(commander(&mut b, Usage::Taverne, "dormir") && b.heure().0 == 7 && b.tic / JOUR == jour + 1);
    assert_eq!(b.w.or_total(), total + b.w.or_frappe - (total - b.w.or_initial));
}

/// Une prime se gagne : la bande est vraiment sur la route, et la victoire se raconte.
#[test]
fn une_prime_se_merite() {
    let fils = ensemble(1..=12, |g| {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        { let moi = b.moi; b.w.personnes[moi].manteau = true; }
        for _ in 0..8 { if b.route.is_some() { return (0, 0); } if b.heure().0 < 9 { while b.heure().0 != 9 { b.tic(); } } if commander(&mut b, Usage::Taverne, "chasser") { break; } b.ordonner(Ordre::Arreter); while b.heure().0 != 7 { b.tic(); } while b.heure().0 != 9 { b.tic(); } }
        let Some(p) = b.prime else { return (0, 0) };
        // De quoi tenter les brigands : sans une pièce, ils passent leur chemin.
        enrichir(&mut b.w, b.moi, 8);
        // Seul contre une bande, on ne part pas en chemise.
        { let moi = b.moi; let c = b.corps.iter_mut().find(|c| c.qui == moi).unwrap(); (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles)); b.w.personnes[moi].manteau = true; }
        for t in 0..JOUR * 3 {
            let moi = b.moi;
            if !b.w.vivant(moi) { return (1, 0); }
            b.w.personnes[moi].traits.armes = 100;
            if t % 100 == 0 && !b.a_terre(moi) && !b.corps_de(moi).unwrap().en_combat() {
                let ennemi = b.corps.iter().find(|c| b.hostile(c.qui) && !b.a_terre(c.qui)).map(|c| c.qui);
                let faite = b.prime.is_some_and(|p| p.faite.is_some());
                let but = match b.route { Some(_) => if faite { p.de } else { p.vers }, None => p.vers };
                if faite && b.route.is_none() { if b.lieu != p.de { return (1, 0); } while b.heure().0 != 9 { b.tic(); }
                    let ok = commander(&mut b, Usage::Taverne, "prime"); if !ok && (b.captif.is_some() || b.a_terre(b.moi) || b.corps_de(b.moi).is_none_or(|c| c.sante.mal_en_point())) { return (1, 0); }
                    assert!(ok && b.prime.is_none(), "graine {g} : {ok} {:?} {:?}", b.comptoir, &b.journal[b.journal.len().saturating_sub(8)..]); assert!(b.w.evts.iter().any(|e| e.titre.contains("chasse les brigands") && !e.causes.is_empty())); return (1, 1); }
                let c = b.plan.sorties.iter().find(|s| s.0 == but).map(|s| s.1);
                b.ordonner(match (ennemi, c) { (Some(q), _) => Ordre::Attaquer(q), (_, Some(c)) => Ordre::Aller(c.0 * CASE, c.1 * CASE), _ => Ordre::Arreter });
            }
            b.tic();
        }
        (1, 0)
    });
    let r = fils.into_iter().fold((0, 0), |a, x| (a.0 + x.0, a.1 + x.1));
    eprintln!("primes acceptées et touchées : {r:?}");
    assert!(r.0 > 3 && r.1 > 0, "{r:?}");
}

/// Devant une prime, on suit pour une part. Elle se partage à la taverne, tombe si la route est vide, et ne s'attend pas toujours.
#[test]
fn une_prime_se_partage_et_se_perd() {
    // Trois façons d'en finir, à partir du même matin.
    let fils = ensemble(1..=24, |g| (0..3).map(|cas| {
        let mut b = Bulle::new(monde(g, 40), peuple(&monde(g, 40)));
        let moi = b.moi;
        let cours = |b: &Bulle| b.w.vivant(moi) && b.captif.is_none() && !b.a_terre(moi) && b.route.is_none();
        for _ in 0..4 { while b.heure().0 != 9 { b.tic(); } if !cours(&b) { return [0; 5]; } if commander(&mut b, Usage::Taverne, "chasser") { break; } b.ordonner(Ordre::Arreter); while b.heure().0 != 12 { b.tic(); } }
        let Some(p) = b.prime else { return [0; 5] };
        // Rien que des gens honnêtes : personne ne vient troubler l'essai, et les bois sont vides.
        b.w.bandes.clear();
        for p in &mut b.w.personnes { p.traits.honneur = 90; p.traits.courage = 70; }
        // On demande à qui peut partir : ni vieillards, ni parents, ni nobles.
        let libre = |b: &Bulle, q: Pid| (18..60).contains(&b.w.age(q)) && b.w.personnes[q].maison.is_none() && !b.w.personnes[q].enfants.iter().any(|&e| b.w.vivant(e) && b.w.age(e) < 14);
        let or = b.w.personnes[moi].or();
        for t in 0..JOUR / 4 {
            if !b.bande.is_empty() || !cours(&b) { break; }
            if t % 600 == 0 { if let Some(q) = b.corps.iter().filter(|k| k.dedans.is_none() && k.qui != moi && libre(&b, k.qui)).map(|k| k.qui).nth((t / 600 % 5) as usize) { b.ordonner(Ordre::Engager(q)); } }
            b.tic();
        }
        let Some(&q) = b.bande.first().filter(|_| cours(&b)) else { return [1, 0, 0, 0, 0] };
        assert_eq!(b.w.personnes[moi].or(), or, "graine {g} : une part, pas une avance");
        let seuls = |b: &Bulle, quoi: &str| assert!(b.prime.is_none() && !b.bande.contains(&q), "graine {g}, {quoi} : {:?} {:?}", b.prime, &b.journal[b.journal.len().saturating_sub(6)..]);
        match cas {
            0 => {
                b.prime.as_mut().unwrap().faite = Some(0);
                while b.heure().0 != 9 { b.tic(); }
                let sien = b.w.personnes[q].or();
                if !cours(&b) || !b.w.vivant(q) || !commander(&mut b, Usage::Taverne, "prime") { return [1, 1, 0, 0, 0]; }
                seuls(&b, "partage");
                assert!(b.w.personnes[q].or() > sien && b.w.personnes[moi].or() >= or, "graine {g} : chacun sa part");
                assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
                [1, 1, 1, 0, 0]
            }
            1 => {
                while b.heure().0 != 9 { b.tic(); }
                let Some(c) = b.plan.sorties.iter().find(|s| s.0 == p.vers).map(|s| s.1).filter(|_| cours(&b)) else { return [1, 1, 0, 0, 0] };
                b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE));
                for _ in 0..JOUR / 2 { b.tic(); if b.route.is_some() || !cours(&b) { break; } }
                // Qui a quelqu'un aux trousses ne trouve pas la route vide.
                if b.route.is_none() || b.hors.is_some() || b.journal.iter().rev().take(4).any(|j| j.1 == "On te poursuit.") { return [1, 1, 0, 0, 0]; }
                seuls(&b, "route vide");
                [1, 1, 0, 1, 0]
            }
            _ => {
                for _ in 0..JOUR * 9 { b.tic(); if !b.w.vivant(moi) { return [1, 1, 0, 0, 0]; } }
                seuls(&b, "trop tard");
                [1, 1, 0, 0, 1]
            }
        }
    }).fold([0; 5], |s, n| std::array::from_fn(|i| s[i] + n[i])));
    let mut s = [0; 5];
    for n in fils { for i in 0..5 { s[i] += n[i]; } }
    eprintln!("primes, associés, partages, routes vides, oublis : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "{s:?}");
}

/// Qui apporte quelque chose au village y mange et y dort sans payer. Racheter ce qu'on vient de vendre ne compte pas.
#[test]
fn qui_apporte_mange_a_table() {
    let fils = ensemble(1..=8, |g| {
        let mut b = Bulle::new(monde(g, 40), peuple(&monde(g, 40)));
        let (moi, l) = (b.moi, b.lieu);
        b.w.lieux[l].grenier = b.w.lieux[l].grenier.max(50);
        while b.heure().0 != 9 { b.tic(); }
        b.commerce.cargaison.insert(Denree::Sel, 1);
        if !commander(&mut b, Usage::Atelier, "se vend") { return 0; }
        let choix = |b: &Bulle, mots: &str| b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|k| k.mots.starts_with(mots)));
        let Some(k) = choix(&b, "vendre ce que") else { return 0 };
        b.ordonner(Ordre::Choisir(k));
        let grenier = b.w.lieux[l].grenier;
        let Some(k) = choix(&b, "vendre d") else { return 0 };
        b.ordonner(Ordre::Choisir(k));
        if b.commerce.charge() > 0 { return 0; }
        assert_eq!((b.faim(moi), b.w.lieux[l].grenier), (0, grenier - 1), "graine {g} : on mange, et le grain vient du grenier");
        let paille = |b: &mut Bulle| { commander(b, Usage::Taverne, "aucun choix"); b.comptoir.as_ref().map(|c| c.choix.iter().any(|k| k.mots.contains("dans la paille") && k.prix == 0)) };
        assert_ne!(paille(&mut b), Some(false), "graine {g} : le lit est offert");
        1
    });
    assert!(fils.iter().sum::<i32>() > 2, "{fils:?}");
}

/// Acheter où c'est commun, vendre où ça manque. On en vit, sans s'enrichir d'un coup, et l'or ne naît pas du commerce.
#[test]
fn on_vit_du_commerce() {
    let fils = ensemble(1..=16, |g| {
        let jouer = || {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            for m in 0..b.w.maisons.len() { if b.w.personnes[moi].or() < 80 { b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), 40); } }
            let depart = b.w.personnes[moi].or();
            // Un marchand prudent : l'épée au côté, la maille sur le dos.
            { let c = b.corps.iter_mut().find(|c| c.qui == moi).unwrap(); (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles)); }
            let (mut n, mut achete) = ([0i64; 6], std::collections::BTreeMap::new());
            for t in 0..JOUR * 40 {
                // On essaie le commerce, pas les embuscades.
                if t % 20 == 0 && b.route.is_some() { let v: Vec<Pid> = b.corps.iter().map(|c| c.qui).filter(|&q| b.hostile(q)).collect(); b.corps.retain(|c| !v.contains(&c.qui)); b.betes.clear(); }
                if t % 60 == 0 && b.w.vivant(moi) && !captif(&mut b) && !b.a_terre(moi) {
                    let c = b.corps_de(moi).unwrap().clone();
                    if c.en_combat() || c.occupe() {}
                    else if c.sante.saigne > 0 { b.ordonner(Ordre::Panser(moi)); }
                    else if let Some(q) = b.menace() { b.w.personnes[moi].traits.armes = 90; b.ordonner(Ordre::Attaquer(q)); }
                    else if b.route.is_some() { let v = b.route.unwrap().1; let s = b.plan.sorties.iter().find(|s| s.0 == v).unwrap().1; b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                    else if let Some(c) = b.comptoir.clone() {
                        // Le meilleur gain chez les voisins.
                        let gain = Denree::TOUTES.iter().flat_map(|&d| b.plan.sorties.iter().map(move |s| (s.0, d))).map(|(v, d)| (b.cours(v, d) - b.cours(b.lieu, d) - 1, d)).max_by_key(|x| (x.0, x.1)).filter(|x| x.0 >= 2).map(|x| x.1);
                        let or = b.w.personnes[moi].or();
                        let trouve = |m: &str| c.choix.iter().position(|k| k.prix <= or && k.mots.contains(m));
                        let ici = b.lieu;
                        let k = if b.faim(moi) > 0 && trouve("manger").is_some() { trouve("manger") }
                            else if let Some(k) = trouve("ce que tu portes").filter(|_| achete.keys().any(|k: &(Lid, Denree)| k.0 != ici)) { Some(k) }
                            else if c.choix.iter().any(|k| k.mots.starts_with("vendre d")) { n[1] += 1; if b.commerce.charge() == 1 { achete.clear(); } c.choix.iter().position(|k| k.mots.starts_with("vendre d")) }
                            else if let Some(k) = trouve("mule").or(trouve("voir les bêtes").filter(|_| !b.commerce.mule)).filter(|_| or > 60) { Some(k) }
                            else if let Some(d) = gain.filter(|_| b.commerce.charge() < b.portage() && or > 15 && c.titre.starts_with("Le marché")) { let k = trouve(&format!("acheter {} {}", if d == Denree::Fourrures { "des" } else { "du" }, d.nom())); if k.is_some() { achete.insert((ici, d), ()); n[0] += 1; } k }
                            else { trouve("ce qui s'achète et se vend") };
                        b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                    }
                    else if t % 1200 == 0 && b.heure().0 >= 18 && b.plan.batiments.iter().any(|x| x.usage == Usage::Taverne) { let v = batiment(&b, Usage::Taverne); b.ordonner(Ordre::Entrer(v)); }
                    else if t % 600 == 0 && (9..12).contains(&b.heure().0) && b.plan.batiments.iter().any(|x| x.usage == Usage::Atelier) { let v = batiment(&b, Usage::Atelier); b.ordonner(Ordre::Entrer(v)); }
                    else if t % 600 == 0 && (12..15).contains(&b.heure().0) {
                        let porte: Vec<_> = b.commerce.cargaison.keys().copied().collect();
                        let s = b.plan.sorties.iter().max_by_key(|s| (porte.iter().map(|&d| b.cours(s.0, d)).max().unwrap_or(0), s.0)).unwrap().1;
                        b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE));
                    }
                }
                b.tic();
                n[5] = n[5].max(b.w.personnes[moi].or() - depart);
                assert!(b.commerce.charge() >= 0 && b.w.lieux.iter().all(|x| x.grenier >= 0));
            }
            let w = &b.w;
            assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : l'or");
            n[2] = w.personnes[moi].or() - depart; n[3] = w.evts.iter().filter(|e| e.titre.contains("apporte du grain")).count() as i64; n[4] = b.commerce.mule as i64;
            (n, b.empreinte())
        };
        let a = jouer();
        if g < 3 { assert_eq!(a, jouer(), "mêmes ordres, mêmes affaires"); }
        a.0
    });
    let mut s = [0; 6];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..6 { s[i] += n[i]; } }
    eprintln!("achats, ventes, gain, villages nourris, mules, au mieux : {s:?}");
    assert!(s[0] > 100 && s[1] > 100 && s[4] > 0 && s[5] > 50);
}

/// On apprend en faisant : le soufflet, une leçon, puis une épée tirée de deux ballots de fer.
#[test]
fn un_metier_s_apprend() {
    let fils = ensemble(1..=16, |g| {
        let jouer = || {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            for m in 0..b.w.maisons.len() { if b.w.personnes[moi].or() < 150 { b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), 60); } }
            let depart = Savoir::TOUS.map(|s| b.w.savoir(moi, s));
            let (mut lecons, mut fabriques, mut rates) = (0, 0, 0);
            for t in 0..JOUR * 45 {
                if !b.w.vivant(moi) { break; }
                if t % 60 == 0 && !captif(&mut b) && !b.a_terre(moi) {
                    let c = b.corps_de(moi).unwrap().clone();
                    // Le fer ne vient pas tout seul, mais ce n'est pas ce qu'on éprouve ici.
                    if b.commerce.cargaison.get(&Denree::Fer).is_none_or(|n| *n < 4) { b.commerce.cargaison.insert(Denree::Fer, 4); }
                    if c.en_combat() || c.occupe() {}
                    else if c.sante.saigne > 0 { b.ordonner(Ordre::Panser(moi)); }
                    else if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                    else if let Some(c) = b.comptoir.clone() {
                        let k = ["manger", "cotte de mailles, avec", "épée, avec", "marteau, avec", "couteau, avec", "à apprendre : forge", "vendre ton butin", "soufflet"].iter().filter(|m| **m != "manger" || b.faim(moi) > 0).find_map(|m| c.choix.iter().position(|k| k.prix <= b.w.personnes[moi].or() && k.mots.contains(m)));
                        if let Some(k) = k { lecons += c.choix[k].mots.contains("apprendre") as i32; }
                        let n = b.journal.len();
                        b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                        for (_, x) in &b.journal[n.min(b.journal.len())..] { fabriques += x.starts_with("C'est fini, et c'est solide") as i32; rates += x.starts_with("Raté") as i32; }
                    }
                    else if b.au_travail() {}
                    else if t % 600 == 0 && b.faim(moi) > 0 { let v = batiment(&b, Usage::Taverne); b.ordonner(Ordre::Entrer(v)); }
                    else if t % 5400 == 0 && b.heure().0 < 14 { if let Some(q) = b.corps.iter().find(|k| k.dedans.is_none() && b.w.personnes[k.qui].metier == Metier::Artisan && b.w.adulte(k.qui) && b.w.opinion(k.qui, moi) >= 0).map(|k| k.qui) { b.ordonner(Ordre::Parler(q)); } }
                    else if t % 1800 == 600 && !(t / JOUR).is_multiple_of(4) { let v = batiment(&b, Usage::Forge); b.ordonner(Ordre::Entrer(v)); }
                    else if t % 1800 == 1200 && (t / JOUR).is_multiple_of(4) { b.ordonner(Ordre::Travailler); }
                }
                b.tic();
            }
            let w = &b.w;
            assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : l'or");
            let fin = Savoir::TOUS.map(|s| w.savoir(moi, s));
            assert!(fin.iter().zip(&depart).all(|(a, b)| a >= b && *a <= 100));
            ([fin[0] - depart[0], fin[2] - depart[2], lecons, fabriques, rates], b.empreinte())
        };
        let a = jouer();
        if g < 3 { assert_eq!(a, jouer(), "mêmes ordres, même métier"); }
        a.0
    });
    let mut s = [0; 5];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..5 { s[i] += n[i]; } }
    eprintln!("forge apprise, champs appris, leçons, objets, ratés : {s:?}");
    assert!(s[0] > 100 && s[1] > 20 && s[2] > 0 && s[3] > 5 && s[4] > 0);
}

/// Trois sacs de grain dans un village qui n'en a plus : le grenier remonte, et l'on s'en souvient.
#[test]
fn du_grain_au_pire_moment() {
    let w = monde(3, 40);
    let l = peuple(&w);
    let mut b = Bulle::new(w, l);
    let moi = b.moi;
    b.w.lieux[l].grenier = 0;
    b.w.nourris.remove(&l);
    // De quoi payer les sacs : un village sans le sou n'achète rien.
    let riche = (0..b.w.lieux.len()).filter(|&x| x != l).max_by_key(|&x| b.w.lieux[x].or()).unwrap();
    b.w.payer(Bourse::Lieu(riche), Bourse::Lieu(l), 60);
    b.commerce.cargaison.insert(Denree::Grain, 4);
    while b.heure().0 != 9 { b.tic(); }
    let (cher, aimes) = (b.cours(l, Denree::Grain), |b: &Bulle| b.w.par_lieu[l].iter().filter(|&&q| b.w.personnes[q].souvenirs.iter().any(|s| s.cible == moi && s.poids > 0)).count());
    let avant = aimes(&b);
    assert!(commander(&mut b, Usage::Atelier, "s'achète et se vend"));
    for mots in ["ce que tu portes", "vendre du grain", "vendre du grain", "vendre du grain"] {
        let k = b.comptoir.as_ref().unwrap().choix.iter().position(|k| k.mots.contains(mots)).unwrap();
        b.ordonner(Ordre::Choisir(k));
    }
    // Trois sacs de vingt parts, moins celle du livreur : qui apporte mange.
    assert!(b.w.lieux[l].grenier >= 59 && b.cours(l, Denree::Grain) < cher && b.commerce.charge() == 1);
    assert!(b.w.evts.iter().any(|e| e.titre.contains("apporte du grain")) && aimes(&b) > avant + 1);
    assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
}

/// Chacun des nôtres tient la tâche qu'on lui a confiée, sous nos yeux comme à la maison.
#[test]
fn chacun_a_sa_tache() {
    const TACHES: [&str; 5] = ["chasser", "à la forge", "soigner les", "louer ses bras", "monter la garde"];
    let fils = ensemble(1..=72, |g| {
        let w = monde(g, 60);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let mut n = [0u32; 10];
        let (mut fer, mut guet) = (false, false);
        // On nous connaît, ici : on ne refuse pas de nous suivre.
        for q in b.w.par_lieu[l].clone() { b.w.personnes[q].souvenirs.push(Souvenir { cible: moi, poids: 45, evt: 0, date: b.w.date, herite_de: None, motif: "un vieux service".into() }); }
        for t in 0..JOUR * 12 {
            if b.moi != moi || !b.w.vivant(moi) { break; }
            if t % 100 == 0 && !captif(&mut b) && !b.a_terre(moi) && !b.corps_de(moi).unwrap().en_combat() {
                b.w.personnes[moi].traits.armes = 80;
                let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap();
                if b.w.personnes[moi].or() < 60 { b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 80); }
                let jour = t / JOUR;
                // Quelqu'un nous cherche, le jour où l'on a posté un guetteur.
                if !guet && b.sentinelle().is_some() { guet = true; if let Some(q) = b.w.par_lieu[l].iter().copied().find(|&q| q != moi && b.w.adulte(q) && !b.bande.contains(&q) && !b.w.a_l_ecart(q)) { b.w.visites.push(Visite { qui: q, affaire: Affaire::Venger, evt: 0 }); } }
                if let Some(c) = b.comptoir.clone() {
                    let sans = b.bande.iter().position(|q| c.titre == b.w.nom(*q));
                    let mut mots: Vec<&str> = vec!["acheter cette maison", "charger ce que"];
                    if c.mots.contains("Dis-moi ce qu'il y a") { if let Some(k) = sans { mots = vec![TACHES[(k + g as usize) % 5]]; } else { mots = vec!["chasser pour"]; } }
                    else if (5..9).contains(&jour) && b.maisonnee.restes.is_empty() { mots.push("lui laisser la maison"); }
                    else if jour >= 10 { mots.push("reprendre la route"); }
                    else { mots.push("lui confier une tâche"); }
                    if b.faim(moi) > 0 { mots.push("manger"); }
                    match mots.iter().find_map(|m| c.choix.iter().position(|k| k.mots.contains(m))) { Some(k) => b.ordonner(Ordre::Choisir(k)), None => b.ordonner(Ordre::Arreter) }
                }
                else if let Some(q) = b.menace() { b.ordonner(Ordre::Attaquer(q)); }
                else if let Some(k) = (0..b.plan.batiments.len()).find(|&k| b.a_vendre(k)).filter(|_| jour >= 3 && t % 1000 == 0) { b.ordonner(Ordre::Entrer(k)); }
                else if let Some(k) = b.chez_nous().filter(|_| jour == 9 && t % 500 == 0) { b.ordonner(Ordre::Entrer(k)); }
                else if t % 500 == 0 && (5..9).contains(&jour) && b.chez_nous().is_some() && b.maisonnee.restes.is_empty() && !b.bande.is_empty() { b.ordonner(Ordre::Parler(b.bande[0])); }
                else if t % 500 == 0 && jour >= 10 && !b.maisonnee.restes.is_empty() { b.ordonner(Ordre::Parler(b.maisonnee.restes[0])); }
                else if let Some(q) = b.bande.iter().copied().find(|q| !b.maisonnee.emplois.contains_key(q)).filter(|_| t % 500 == 0) { b.ordonner(Ordre::Parler(q)); }
                else if t % 700 == 0 && b.bande.len() < 4 && jour < 5 { if let Some(q) = b.corps.iter().filter(|k| k.dedans.is_none() && k.qui != moi && !b.bande.contains(&k.qui) && b.w.adulte(k.qui)).map(|k| k.qui).nth((t / 700 % 9) as usize) { b.ordonner(Ordre::Engager(q)); } }
                if !fer && b.maisonnee.emplois.values().any(|&e| e == Emploi::Forger) { fer = true; b.commerce.cargaison.insert(Denree::Fer, 2); for q in b.bande.clone() { b.w.personnes[q].savoirs = [6000; 5]; } }
            }
            b.tic();
            n[0] = n[0].max(b.maisonnee.vivres as u32);
            n[8] += (b.maisonnee.restes.len() == 1 && t % JOUR == 0) as u32;
            n[9] = n[9].max(b.maisonnee.reserve.values().sum::<i64>() as u32);
            for q in b.maisonnee.emplois.keys() { assert!(b.bande.contains(q) || b.maisonnee.restes.contains(q) || !b.w.vivant(*q), "graine {g} : {} garde une tâche sans être des nôtres", b.w.nom(*q)); }
            assert!(b.maisonnee.restes.iter().all(|q| !b.bande.contains(q)) && b.maisonnee.vivres >= 0);
        }
        let dit = |x: &str| b.journal.iter().filter(|j| j.1.contains(x)).count() as u32;
        n[1] = dit("rapporte"); n[2] = dit("a fini :"); n[3] = dit("a tenu l'enclume"); n[4] = dit("pose une pièce"); n[5] = dit("sur pied") + dit("recoud"); n[6] = dit("siffle") + dit("vus bouger"); n[7] = b.w.evts.iter().filter(|e| e.titre.contains("secourt")).count() as u32;
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        n
    });
    let v: Vec<[u32; 10]> = fils;
    eprintln!("vivres, chasses, pièces forgées, soufflet, bras loués, guéris, sentinelle, secours, jours gardés, réserve : {v:?}");
    let s: [u32; 10] = v.iter().fold([0; 10], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    for k in 0..10 { assert!(s[k] > 0, "rien pour la colonne {k} : {s:?}"); }
}

/// Emprunter, prêter, être réclamé, réclamer, tenir une maison par sa dette, et perdre la sienne.
#[test]
fn on_doit_et_on_nous_doit() {
    // Répéter un geste jusqu'à pouvoir choisir ce qui contient ce mot.
    let faire = |b: &mut Bulle, geste: Ordre, mot: &str, tics: u64| {
        for t in 0..tics {
            if !b.w.vivant(b.moi) || b.captif.is_some() { return false; }
            if t % 30 == 0 && !b.a_terre(b.moi) { match b.comptoir.clone() {
                Some(c) => { let x = c.choix.iter().position(|x| x.mots.contains(mot)); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); if x.is_some() { return true; } }
                None if b.menace().is_some() => b.ordonner(Ordre::Payer),
                None => b.ordonner(geste),
            } }
            b.tic();
        }
        false
    };
    let fils = ensemble(1..=36, |g| {
        let w = monde(g, 60);
        // Un manoir où frapper, et le plus de petites gens autour.
        let commun = |q: Pid| w.adulte(q) && w.personnes[q].maison.is_none() && w.personnes[q].metier != Metier::Pretre;
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.maisons[w.lieux[l].proprietaire].siege == l, w.par_lieu[l].iter().filter(|&&q| commun(q)).count(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        let (moi, m, mut n) = (b.moi, b.w.lieux[l].proprietaire, [0i64; 15]);
        let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap();
        // Une seule maison n'a pas toujours de quoi : on fait le tour des coffres.
        let doter = |b: &mut Bulle, p: Pid, n: i64| { let mut reste = n; for k in (0..b.w.maisons.len()).filter(|&k| k != m) { reste -= b.w.payer(Bourse::Maison(k), Bourse::Personne(p), reste); } for k in 0..b.w.lieux.len() { reste -= b.w.payer(Bourse::Lieu(k), Bourse::Personne(p), reste); } };
        let gens: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&q| q != moi && b.w.adulte(q) && b.w.age(q) < 60 && b.w.personnes[q].maison.is_none() && b.w.personnes[q].metier != Metier::Pretre && b.corps_de(q).is_some() && !b.w.a_l_ecart(q)).collect();
        if gens.len() < 4 { return n; }
        let (riche, pauvre, dur) = (gens[0], gens[1], gens[2]);
        b.w.dettes.retain(|d| ![riche, pauvre, dur].contains(&d.de.qui) && ![riche, pauvre, dur].contains(&d.a.qui) && d.de.maison != Some(m));
        b.w.personnes[riche].traits.avidite = 70;
        while b.heure().0 != 8 { b.tic(); }
        // La maison en gage, une fois sur trois ; sinon, la parole.
        doter(&mut b, riche, 120);
        let date = b.w.date;
        b.w.personnes[riche].souvenirs.push(Souvenir { cible: moi, poids: 60, evt: 0, date, herite_de: None, motif: "un service".into() });
        let gage = g % 3 == 0;
        if gage {
            doter(&mut b, moi, 60);
            if let Some(k) = (0..b.plan.batiments.len()).find(|&k| b.a_vendre(k)) { faire(&mut b, Ordre::Entrer(k), "acheter cette maison", JOUR / 3); }
        }
        let mot = if gage && b.foyer.is_some() { "ta maison en gage" } else { "sur ta parole" };
        if faire(&mut b, Ordre::Parler(riche), mot, JOUR / 3) {
            let d = b.w.dettes.iter().find(|d| d.de.qui == moi).cloned();
            n[if gage { 1 } else { 0 }] = d.is_some() as i64;
            assert!(b.promesses().iter().any(|p| p.starts_with("Rendre")), "graine {g}");
            if let Some(d) = d {
                // Le jour passe, et quelqu'un vient.
                let k = b.w.dettes.iter().position(|x| x.evt == d.evt).unwrap();
                b.w.dettes[k].quand = date;
                if g % 2 == 0 { b.w.dettes[k].relances = 0; n[2] = faire(&mut b, Ordre::Parler(riche), "demander du temps", JOUR / 4) as i64; }
                if let Some(k) = b.w.dettes.iter().position(|x| x.evt == d.evt) { b.w.dettes[k].relances = 2; }
                if gage || g % 4 == 1 { let or = b.w.personnes[moi].or(); b.w.payer(Bourse::Personne(moi), Bourse::Lieu(l), or - 4 * (g % 2) as i64); }
                b.w.visites.clear();
                b.w.visites.push(Visite { qui: dur, affaire: Affaire::Recouvrer, evt: d.evt });
                let avant = b.w.creance(d.evt).map_or(0, |d| d.du);
                for t in 0..JOUR * 2 {
                    if !b.w.vivant(moi) || b.captif.is_some() || b.w.creance(d.evt).is_none_or(|x| x.du < avant) { break; }
                    if b.exigence().is_some() { n[3] = 1; if t % 40 == 0 { b.ordonner(Ordre::Payer); if b.menace().is_none() { break; } } }
                    b.tic();
                }
                if b.journal.iter().any(|j| j.1.contains("Ta maison est à")) { n[4] = 1; assert!(b.foyer.is_none()); }
                n[5] = b.journal.iter().any(|j| j.1.contains("retourne tes poches") || j.1.contains("le compte est bon") || j.1.contains("regarde tes bottes")) as i64;
                if let Some(x) = b.w.creance(d.evt).map(|d| d.du) { doter(&mut b, moi, x); if faire(&mut b, Ordre::Parler(riche), "lui rendre", JOUR / 3) && b.w.creance(d.evt).is_none() { n[6] = 1; } }
            }
        }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        // La suite se joue un autre jour : ce que le recouvreur nous a fait n'y change rien.
        b = Bulle::new(monde(g, 60), l);
        assert_eq!(b.moi, moi);
        b.w.dettes.retain(|d| ![riche, pauvre, dur].contains(&d.de.qui) && ![riche, pauvre, dur].contains(&d.a.qui) && d.de.maison != Some(m));
        // Prêter à qui n'a rien, puis réclamer, ou laisser.
        while b.heure().0 != 9 { b.tic(); }
        doter(&mut b, moi, 90);
        let or = b.w.personnes[pauvre].or();
        b.w.payer(Bourse::Personne(pauvre), Bourse::Maison(r), or);
        if faire(&mut b, Ordre::Parler(pauvre), "lui prêter", JOUR / 3) {
            n[7] = 1;
            if g % 2 == 0 { doter(&mut b, pauvre, 20); }
            if g % 4 == 3 { b.w.personnes[pauvre].terres = 1; for d in &mut b.w.dettes { if d.a.qui == moi { d.quand = date; } } }
            let mot = ["réclamer tes", "c'est oublié", "réclamer tes", "prendre ses champs"][g as usize % 4];
            if faire(&mut b, Ordre::Parler(pauvre), mot, JOUR / 3) { n[if g % 4 == 1 { 9 } else if g % 4 == 3 { 10 } else { 8 }] = 1; }
        }
        // Quelqu'un vient de lui-même.
        if let Some(&q) = gens.iter().find(|&&q| q != riche && q != pauvre && b.w.vivant(q) && b.w.dettes_de(q).is_empty()) {
            b.w.visites.clear();
            b.w.visites.push(Visite { qui: q, affaire: Affaire::Quemander, evt: 0 });
            for t in 0..JOUR { if b.comptoir.as_ref().is_some_and(|c| c.mots.contains("Dix pièces")) { n[11] = 1; b.ordonner(Ordre::Choisir(0)); break; } if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); } b.tic(); }
        }
        // Une maison ruinée nous ouvre sa porte.
        if b.w.vivant(moi) && b.captif.is_none() && b.route.is_none() && b.w.decideur(m).is_some() {
            while b.heure().0 != 9 { b.tic(); }
            let v = batiment(&b, Usage::Manoir);
            doter(&mut b, moi, 60);
            let or = b.w.maisons[m].or();
            b.w.payer(Bourse::Maison(m), Bourse::Lieu(l), or);
            if faire(&mut b, Ordre::Entrer(v), "à la maison, qui en rendra", JOUR / 3) {
                n[12] = 1;
                for d in &mut b.w.dettes { if d.de.maison == Some(m) { d.quand = date; } }
                if g % 2 == 0 { b.w.payer(Bourse::Lieu(l), Bourse::Maison(m), 100); }
                // Il faut trois villages pour en céder un.
                else { let sieges: Vec<Lid> = b.w.maisons.iter().map(|x| x.siege).collect(); for x in (0..b.w.lieux.len()).filter(|x| !sieges.contains(x) && b.w.lieux[*x].tenure.is_none()).take(4).collect::<Vec<_>>() { b.w.lieux[x].proprietaire = m; } }
                if faire(&mut b, Ordre::Entrer(v), if g % 2 == 0 { "réclamer ton or" } else { "à la place" }, JOUR / 3) { n[if g % 2 == 0 { 13 } else { 14 }] = 1; }
            }
        }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        n
    });
    let mut s = [0; 15];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..15 { s[i] += n[i]; } }
    eprintln!("emprunt, gage, délai, on vient, maison prise, on paie, rendu, prêté, réclamé, oublié, champs pris, demandé, maison prêtée, or rendu, village : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un vieux bras apprend à un jeune, lui donne sa lame, et le jeune continue quand le vieux n'est plus là.
#[test]
fn on_vieillit_et_on_transmet() {
    let fils = ensemble(1..=16, |g| {
        let mut w = monde(g, 60);
        w.avancer(4);
        let libre = |w: &Monde, q: Pid| w.adulte(q) && w.personnes[q].maison.is_none() && w.personnes[q].metier == Metier::Paysan && !w.a_l_ecart(q) && w.compagnie_de(q).is_none() && w.ecole_de(q).is_none() && w.personnes[q].conjoint.is_none();
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].iter().filter(|&&q| libre(&w, q)).count(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        let (moi, mut n) = (b.moi, [0i32; 7]);
        let gens: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&q| q != moi && libre(&b.w, q) && b.corps_de(q).is_some()).collect();
        if gens.len() < 2 { return n; }
        let (jeune, vieux, date) = (gens[0], gens[1], b.w.date);
        // À vingt-cinq ans, puis à soixante-dix : la même traversée du village.
        let marche = |b: &mut Bulle| { let (x, y) = b.plan.sorties[0].1; let but = (x * CASE + 50, y * CASE + 50); let c = b.corps_de(moi).unwrap(); let d = (((c.x - but.0).pow(2) + (c.y - but.1).pow(2)) as f64).sqrt();
            b.ordonner(Ordre::Aller(but.0, but.1)); for _ in 0..100 { b.tic(); } let c = b.corps_de(moi).unwrap(); d - (((c.x - but.0).pow(2) + (c.y - but.1).pow(2)) as f64).sqrt() };
        let mut essai = Bulle::new({ let mut w = monde(g, 60); w.avancer(4); w }, l);
        essai.w.personnes[moi].naissance = date - 70 * 12;
        b.w.personnes[moi].naissance = date - 25 * 12;
        assert!(essai.w.declin(moi) > 20 && b.w.declin(moi) == 0);
        let (vif, lent) = (marche(&mut b), marche(&mut essai));
        n[0] = (vif > 100.0 && lent < vif * 0.9) as i32;
        // Cinquante ans, et de quoi montrer.
        b.w.personnes[moi].naissance = date - 50 * 12 - 6;
        b.w.personnes[moi].traits.armes = 70;
        (b.w.personnes[jeune].naissance, b.w.personnes[jeune].traits.armes) = (date - 20 * 12 - 3, 20);
        (b.w.personnes[vieux].naissance, b.w.personnes[vieux].traits.armes) = (date - 52 * 12 - 3, 95);
        for q in [jeune, vieux] { b.w.personnes[q].souvenirs.push(Souvenir { cible: moi, poids: 60, evt: 0, date, herite_de: None, motif: "un vieux service".into() }); }
        enrichir(&mut b.w, moi, 60);
        let faire = |b: &mut Bulle, q: Pid, mot: &str| { for t in 0..JOUR / 2 {
            if !b.w.vivant(moi) || b.captif.is_some() { return false; }
            if t % 30 == 0 && !b.a_terre(moi) { match b.comptoir.clone() {
                Some(c) => { let x = c.choix.iter().position(|x| x.mots.contains(mot)); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); if x.is_some() { return true; } }
                None if b.menace().is_some() => b.ordonner(Ordre::Payer),
                None => b.ordonner(Ordre::Parler(q)),
            } }
            b.tic();
        } false };
        while b.heure().0 != 8 { b.tic(); }
        n[1] = (faire(&mut b, vieux, "apprendre à te battre") && b.w.personnes[moi].traits.armes > 70) as i32;
        while b.heure().0 != 8 { b.tic(); }
        if !faire(&mut b, jeune, "pour élève : armes") { return n; }
        n[2] = 1;
        assert!(b.w.ecole_de(moi).is_some() && b.w.eleve_de(moi) == Some(jeune), "graine {g}");
        for _ in 0..6 {
            while b.heure().0 != 8 { b.tic(); }
            if b.w.vivant(jeune) { faire(&mut b, jeune, "faire travailler"); }
            for _ in 0..JOUR / 24 { b.tic(); }
        }
        if !b.w.vivant(moi) || !b.w.vivant(jeune) { return n; }
        n[3] = (b.w.personnes[jeune].traits.armes >= 26) as i32;
        // La lame change de côté.
        b.w.reliques.push(Relique { chose: Chose::Lame, nom: "Vieille-Amie".into(), main: Some(moi), forgeron: None, tues: vec![], du: None, etat: 100, brisee: None, reforgee: None, passe: vec![(moi, 0)] });
        while b.heure().0 != 8 { b.tic(); }
        if faire(&mut b, jeune, "lui donner Vieille-Amie") {
            let r = b.w.reliques.iter().position(|r| r.nom == "Vieille-Amie").unwrap();
            assert!(b.w.reliques[r].main == Some(jeune) && b.w.relique_de(moi, Chose::Lame).is_none(), "graine {g}");
            n[4] = 1;
        }
        // Personne d'autre derrière nous : c'est l'élève qui continue.
        if b.w.personnes[moi].conjoint.is_some() || !b.w.personnes[moi].enfants.is_empty() || !b.bande.is_empty() || !b.w.vivant(jeune) || b.w.a_l_ecart(jeune) || b.w.eleve_de(moi) != Some(jeune) || b.w.personnes[jeune].maison.is_some() { return n; }
        assert_eq!(b.heritier(), Some(jeune), "graine {g}");
        b.w.personnes[moi].naissance = date - 95 * 12;
        for t in 0..JOUR * 60 { if !b.w.vivant(moi) { break; } if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); } b.tic(); }
        if b.w.vivant(moi) || b.heritier() != Some(jeune) { return n; }
        b.ordonner(Ordre::Renaitre);
        // Les pillards qui l'ont tué ont pu emmener l'élève avec eux.
        if b.moi != jeune && b.w.a_l_ecart(jeune) { return n; }
        assert_eq!(b.moi, jeune, "graine {g}");
        n[5] = 1;
        n[6] = b.journal.iter().any(|x| x.1.contains("ton maître")) as i32;
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        n
    });
    let mut s = [0; 7];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..7 { s[i] += n[i]; } }
    eprintln!("plus lent, une leçon, un élève, il progresse, la lame, il continue, on s'en souvient : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On perd contre des gardes, on se réveille au fond : on pioche, on étaye, on complote, et l'on remonte.
#[test]
fn on_descend_a_la_mine() {
    let fils = ensemble(1..=60u64, |g| {
        let mut n = [0; 10];
        let mut w = monde(g, 60);
        w.avancer(4);
        let l = peuple(&w);
        let fond = w.lieux.iter().position(|l| l.mine).unwrap();
        let e = w.evts.len() - 1;
        // Trois forçats y sont déjà.
        let gens: Vec<Pid> = w.vivants.iter().copied().filter(|&p| w.age(p) > 20 && w.age(p) < 45 && w.personnes[p].maison.is_none() && !w.a_l_ecart(p) && w.compagnie_de(p).is_none()).take(3).collect();
        for &p in &gens { let chez = w.personnes[p].lieu; w.placer(p, fond); w.captifs.push(Captif { qui: p, par: p, brigands: false, mine: true, mois: 60, somme: 40, evt: e, lieu: fond, chez }); }
        let garde = w.vivants.iter().copied().find(|&p| w.personnes[p].metier == Metier::Chevalier && w.age(p) < 50 && w.personnes[p].maison.is_none() && !w.a_l_ecart(p));
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let Some(q) = garde else { return n };
        b.w.tetes.push(Tete { qui: moi, somme: 100, evt: e, par: b.w.lieux[l].proprietaire, depuis: b.w.date });
        b.w.visites.push(Visite { qui: q, affaire: Affaire::Justice, evt: e });
        // On y descend aussi de son plein gré, avec une lime dans un pain.
        let mut choisis: Vec<String> = vec![];
        for t in 0..JOUR * 30 {
            if !b.w.vivant(moi) { break; }
            if t % 20 == 0 {
                if let Some(k) = b.captif {
                    if k.geole != Geole::Mine { break; }
                    n[0] = 1;
                    if k.en_fuite {
                        n[6] = 1;
                        if t % 100 == 0 && !b.a_terre(moi) { let m = b.plan.premier(Usage::Mine).unwrap(); let c = b.plan.batiments[m].porte; b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE)); }
                    } else if let Some(c) = b.comptoir.clone() {
                        let libre = |m: &str| c.choix.iter().position(|x| x.mots.contains(m));
                        let k = libre("creuser avec les mains").or(libre("dans ta botte")).or(libre("donner le signal : vous êtes 3")).or(libre("donner le signal : vous êtes 4"))
                            .or(if choisis.iter().any(|m| m.starts_with("étayer")) { None } else { libre("étayer") }).or(if t % 60 == 0 { libre("parler bas") } else { None }).or(libre("piocher"));
                        if let Some(k) = k { choisis.push(c.choix[k].mots.clone()); b.ordonner(Ordre::Choisir(k)); }
                    }
                }
                // Repris, puis sa peine finie, on ne s'est pas évadé.
                else if n[6] == 1 { n[7] = !b.journal.iter().any(|j| j.1.contains("On fait sauter le fer")) as i32; break; }
            }
            b.tic();
        }
        for (i, m) in ["piocher", "étayer", "parler bas", "le garder dans ta botte", "creuser avec"].into_iter().enumerate() { if choisis.iter().any(|x| x.starts_with(m)) { n[i + 1] = 1; } }
        // On est parfois remonté avec d'autres que ces trois-là.
        if n[7] == 1 { assert!(b.w.prix_de_sa_tete(moi) > 0, "graine {g}"); n[7] = (b.w.captifs.iter().filter(|k| k.mine && gens.contains(&k.qui)).count() < 3) as i32; }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        // Libre, on y gagne sa journée, et l'on peut aider quelqu'un à en sortir.
        let mut w = monde(g, 60);
        w.avancer(4);
        for &p in &gens { let chez = w.personnes[p].lieu; w.placer(p, fond); w.captifs.push(Captif { qui: p, par: p, brigands: false, mine: true, mois: 60, somme: 40, evt: e, lieu: fond, chez }); }
        let mut b = Bulle::new(w, fond);
        let moi = b.moi;
        assert!(b.plan.ouvert() && b.plan.premier(Usage::Mine).is_some(), "graine {g} : pas de mine {}", b.w.lieux[fond].nom);
        let or = b.w.lieux[fond].or();
        if commander(&mut b, Usage::Mine, "descendre piocher") { let gagne = b.w.personnes[moi].or(); if gagne > 0 || or == 0 { n[8] = 1; } }
        let lime = (0..6).any(|_| b.w.vivant(moi) && b.captif.is_none() && { b.w.payer(Bourse::Lieu(fond), Bourse::Personne(moi), 4); commander(&mut b, Usage::Mine, "glisser une lime") && b.w.captifs.iter().filter(|k| k.mine && gens.contains(&k.qui)).count() < 3 });
        if lime { n[9] = 1; }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        n
    });
    let mut s = [0; 10];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..10 { s[i] += n[i]; } }
    eprintln!("au fond, pioché, étayé, comploté, une pépite, des pierres, le signal, dehors, payé, une lime : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Des dés, honnêtes ou non, un cheval et une maison sur la table, et un bras à coucher.
#[test]
fn on_joue_a_la_table() {
    let fils = ensemble(1..=16u64, |g| {
        let mut n = [0; 9];
        let mut w = monde(g, 60);
        w.avancer(4);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let don = |b: &mut Bulle, p: Pid, n: i64| { let l = b.lieu; let k = b.w.lieux[l].or().min(n); b.w.payer(Bourse::Lieu(l), Bourse::Personne(p), k); };
        don(&mut b, moi, 60);
        if commander(&mut b, Usage::Atelier, "fond de l'échoppe") {
            let k = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|x| x.mots.contains("tombent toujours bien")));
            if let Some(k) = k { b.ordonner(Ordre::Choisir(k)); n[0] = 1; }
        }
        // Une maison à perdre.
        if let Some(v) = (0..b.plan.batiments.len()).find(|&v| b.a_vendre(v)) {
            b.ordonner(Ordre::Entrer(v));
            for _ in 0..3000 { b.tic(); if b.comptoir.is_some() { break; } }
            if let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|k| k.mots.contains("acheter"))) { b.ordonner(Ordre::Choisir(k)); }
        }
        while !(18..21).contains(&b.heure().0) { b.tic(); }
        let mut coups = 0;
        for t in 0..JOUR * 10 {
            if !b.w.vivant(moi) || b.captif.is_some() { break; }
            if t % 40 == 0 && !b.a_terre(moi) && (17..24).contains(&b.heure().0) {
                if b.exigence().is_some() { b.ordonner(Ordre::Payer); }
                else if let Some(c) = b.comptoir.clone() {
                    let libre = |m: &str| c.choix.iter().position(|x| x.mots.contains(m));
                    let k = if c.titre.starts_with("Des dés") {
                        coups += 1;
                        libre("ton cheval, contre").or(libre("miser ta maison")).or(if c.mots.contains("ne rebondissent pas") { libre("les ouvrir au couteau") } else { None }).or(if coups % 9 == 4 { libre("avec tes dés à toi") } else { None }).or(libre("tout pousser")).or(libre("miser 8")).or(libre("miser 2")).or(libre("te lever"))
                    } else if c.titre.starts_with("Bras de fer") { if c.mots.contains("cou gonflent") { libre("tenir") } else if c.mots.contains("par la bouche") { libre("tout donner") } else { libre("sa mère") } }
                    else if c.titre.starts_with("Le coude") { Some(0) }
                    else { if t / 40 % 3 == 0 { libre("poser le coude").or(libre("jouer aux dés")) } else { libre("jouer aux dés") }.or(libre("où l'on joue")) };
                    if let Some(k) = k {
                        let m = &c.choix[k].mots;
                        for (i, x) in [(1, "tout pousser"), (2, "avec tes dés à toi"), (3, "ouvrir au couteau"), (4, "ton cheval, contre"), (5, "miser ta maison")] { if m.contains(x) { n[i] = 1; } }
                        b.ordonner(Ordre::Choisir(k));
                        let or = b.w.personnes[moi].or();
                        if or < 8 && n[4] == 0 && b.w.bete_de(moi, Betail::Cheval).is_none() { b.w.animaux.push(Animal { espece: Betail::Cheval, nom: "Cendre".into(), robe: 1, ne: b.w.date - 60, maitre: Some(moi), acquis: 0, mort: None }); }
                    } else { b.ordonner(Ordre::Arreter); }
                } else if b.menace().is_none() && !b.corps_de(moi).unwrap().en_combat() && t % 400 == 0 {
                    if b.w.personnes[moi].or() < 2 { don(&mut b, moi, 20); }
                    let v = batiment(&b, Usage::Taverne);
                    b.ordonner(Ordre::Entrer(v));
                }
            }
            b.tic();
        }
        let titre = |t: &str| b.w.evts.iter().any(|e| e.genre == Genre::Jeu && e.titre.contains(t) && e.acteurs.iter().any(|a| a.1 == moi));
        if titre("joue sa maison") { assert!(b.foyer.is_none(), "graine {g} : on dort encore chez l'autre"); }
        if titre("couche le bras") { n[6] = 1; }
        if titre("triche aux dés contre") { n[7] = 1; }
        if titre(", le cheval ") { n[8] = 1; }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        n
    });
    let mut s = [0; 9];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..9 { s[i] += n[i]; } }
    eprintln!("dés plombés, tout poussé, triché, ouverts, un cheval en jeu, une maison en jeu, un bras, une triche vue, un cheval gagné : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// À la foire : la sciure, la piste, la thériaque, un cadeau, une bourse qui ne nous appartient pas, et ceux qui nous en veulent.
#[test]
fn on_va_a_la_foire() {
    let fils = ensemble(1..=12u64, |g| {
        let mut n = [0u32; 14];
        for mode in 0..4 {
            let mut w = monde(g, 40 + 9 * mode);
            for _ in 0..40 { if w.foire.is_some_and(|f| f.quand == w.date && w.foire_ici(f.lieu)) { break; } w.avancer(1); }
            let Some(f) = w.foire.filter(|f| w.foire_ici(f.lieu)) else { continue };
            let mut b = Bulle::new(w, f.lieu);
            let moi = b.moi;
            { let t = &mut b.w.personnes[moi].traits; (t.ruse, t.armes) = (80, 85); }
            enrichir(&mut b.w, moi, 90);
            // Quelqu'un, très loin, qui ne nous a pas oublié ; et un cheval pour nous.
            let l = f.lieu;
            let loin = b.w.vivants.iter().copied().find(|&p| b.w.personnes[p].lieu != l && b.w.adulte(p) && b.w.age(p) < 60 && !b.w.a_l_ecart(p)).unwrap();
            let date = b.w.date;
            b.w.personnes[loin].souvenirs.push(Souvenir { cible: moi, poids: -90, evt: 0, date, herite_de: None, motif: "un vieux tort".into() });
            if mode == 1 { if let Some(a) = b.w.animaux.iter().position(|a| a.espece == Betail::Cheval && a.mort.is_none() && a.maitre.is_some()) { b.w.animaux[a].maitre = Some(moi); } }
            assert!(b.plan.ouvert() && b.plan.premier(Usage::Foire).is_some(), "graine {g}");
            let debut = b.w.evts.len();
            let mut coups = 0u8;
            for t in 0..JOUR * 3 / 4 {
                if !b.w.vivant(moi) || b.moi != moi || b.captif.is_some() { break; }
                if b.foire_ouverte() && b.corps_de(loin).is_some() { n[1] = 1; }
                if t % 20 == 0 && !b.a_terre(moi) && !captif(&mut b) {
                    if let Some(c) = b.comptoir.clone() {
                        assert!(c.choix.len() <= 9, "graine {g} : trop de choix");
                        let vu = |m: &str| c.choix.iter().position(|x| x.mots.contains(m));
                        coups = coups.wrapping_add(1);
                        // On lit le corps d'en face.
                        let k = if c.titre.starts_with("Dans la sciure") { n[2] = 1; Some(if c.mots.contains("rentre dans ses") { 1 } else if c.mots.contains("sur l'arrière") { 2 } else { 0 }) }
                            else if c.titre.starts_with("La course") { n[3] = 1; Some(if c.mots.contains("comme une forge") { 0 } else if coups.is_multiple_of(5) { 3 } else if c.mots.contains("La ruelle") { 2 } else { 1 }) }
                            else if c.titre.starts_with("Quelque chose") { n[4] = 1; Some(0) }
                            else if c.titre == "La foire" { n[0] = 1; match mode { 0 => vu("descendre dans la sciure"), 1 => vu("inscrire ton cheval"), 2 => vu("un couteau dans la manche"), _ => vu("à offrir").filter(|_| coups < 6).or_else(|| vu("thériaque").filter(|_| coups < 8)).or_else(|| vu("qui est venu").filter(|_| coups < 12)) } }
                            else { None };
                        b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                    }
                    else if b.exigence().is_some() { b.ordonner(Ordre::Payer); }
                    else if t % 300 == 0 && b.foire_ouverte() { let x = b.plan.premier(Usage::Foire).unwrap(); b.ordonner(Ordre::Entrer(x)); }
                }
                b.tic();
            }
            let dit = |t: &str| b.journal.iter().any(|j| j.1.contains(t)) as u32;
            n[5] |= dit("C'est la foire");
            let e = |t: &str| b.w.evts[debut..].iter().any(|e| e.genre == Genre::Foire && e.titre.contains(t) && e.acteurs.iter().any(|a| a.1 == moi)) as u32;
            n[6] |= e(&format!("{{p:{moi}}} reste debout")); n[7] |= e(&format!("{{p:{moi}}} gagne la course")); n[8] |= e("reste debout"); n[9] |= e("La bourse"); n[10] |= e("la main dans un sac"); n[11] |= e("rapporte quelque chose");
            n[12] |= b.w.evts[debut..].iter().any(|e| e.genre == Genre::Foire && e.titre.contains("La bourse") && e.acteurs.contains(&(Role::Victime, moi))) as u32;
            // Le soir, tout le monde est reparti.
            n[13] |= (!b.foire_ouverte() && b.route.is_none() && b.lieu == l && b.corps_de(loin).is_none()) as u32;
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe, "graine {g}");
            for e in &b.w.evts[debut..] { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        }
        n
    });
    let mut s = [0; 14];
    for v in fils { for i in 0..14 { s[i] += v[i]; } }
    eprintln!("tente, vieil ennemi, sciure, piste, cadeau choisi, cohue, lutte gagnée, course gagnée, lutte écrite, bourses, mains prises, cadeau, volé, rentrés : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Dans un village, un inconnu n'attend pas : on lui confie un paquet, on le prend pour juge, on le soupçonne, on l'enrôle. Et ses réponses laissent des traces.
#[test]
fn on_vient_trouver_l_inconnu() {
    let fils = ensemble(1..=16, |g| {
        let mut w = monde(g, 30);
        // Une fois sur deux, on attend la guerre : c'est là qu'on enrôle.
        let front = |w: &Monde| (0..w.lieux.len()).find(|&l| w.lieux[l].hameau.is_none() && w.en_guerre(w.lieux[l].proprietaire));
        while g % 2 == 0 && front(&w).is_none() { w.avancer(1); }
        let l = front(&w).unwrap_or(w.lieu_d_arrivee());
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let (mut n, mut titre) = ([0; 6], String::new());
        while b.tic < JOUR * 14 && b.w.vivant(moi) {
            b.tic();
            if b.captif.is_some() || b.route.is_some() { break; }
            if b.exigence().is_some() { b.ordonner(Ordre::Payer); }
            let Some(c) = b.comptoir.clone().filter(|c| c.titre != titre) else { continue };
            titre = c.titre.clone();
            // Une question a toujours de quoi répondre, et personne ne parle de la chronique en jetons.
            assert!(c.choix.len() >= 2 && !c.mots.contains('{') && !c.mots.contains('<'), "graine {g} : {}", c.mots);
            let k = |m: &str| c.choix.iter().position(|x| x.mots.contains(m));
            let (avant, or) = (b.w.evts.len(), b.w.or_total());
            // On ne répond pas au milieu d'une bagarre.
            if b.corps_de(moi).is_none_or(|c| c.en_combat() || c.occupe()) || b.a_terre(moi) { continue; }
            if let Some(i) = k("donner raison à") { b.ordonner(Ordre::Choisir(i)); if b.journal.last().is_some_and(|j| j.1.starts_with("Il n'y a plus rien")) { continue; } n[0] += 1; assert!(b.w.evts[avant].titre.contains(" donne raison à ") && b.w.evts[avant].acteurs[0].1 == moi, "graine {g}"); }
            else if let Some(i) = k("porter un paquet") { b.ordonner(Ordre::Choisir(i)); n[1] += 1; assert!(b.missions.iter().any(|m| m.quoi == Demande::Paquet && m.somme > 0), "graine {g}"); }
            else if let Some(i) = k("jurer que ce") { b.ordonner(Ordre::Choisir(i)); n[2] += 1; }
            else if let Some(i) = k("te mettre au service") { b.ordonner(Ordre::Choisir(i)); n[3] += 1; assert!(b.serment.is_some(), "graine {g}"); }
            else { b.ordonner(Ordre::Arreter); n[4] += 1; }
            assert_eq!(b.w.or_total(), or, "graine {g}");
        }
        n[5] = b.journal.iter().filter(|x| x.1.ends_with(" vient vers toi.")).count();
        n
    });
    let mut s = [0; 6];
    for v in fils { for i in 0..6 { s[i] += v[i]; } }
    assert!(s[0] > 5 && s[1] > 5 && s[3] > 0 && s[5] > 40, "raisons, paquets, soupçons, enrôlements, autres, visites : {s:?}");
}

/// Un paquet arrive et se paie, ou se vend à l'atelier et se paie autrement.
#[test]
fn un_paquet_se_porte_ou_se_vole() {
    let mut faits = [0; 2];
    for g in 1..=12 {
        let w = monde(g, 30);
        for l in (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()) {
            if faits.iter().all(|&n| n > 0) { return; }
            let mut b = Bulle::new(monde(g, 30), l);
            let moi = b.moi;
            let garder = faits[0] > 0;
            if !commander(&mut b, Usage::Taverne, "porter un paquet") { continue; }
            let m = *b.missions.last().unwrap();
            assert!(b.promesses().iter().any(|t| t.contains("Porter le paquet")));
            let or = b.w.personnes[moi].or();
            if garder {
                if !commander(&mut b, Usage::Atelier, "ouvrir le paquet") { continue; }
                assert!(b.missions.is_empty() && b.w.personnes[moi].or() >= or && b.w.prix_de_sa_tete(moi) > 0 && b.w.opinion(m.de, moi) < 0, "graine {g}");
                faits[1] += 1;
            } else {
                // Le voisin est justement de passage.
                let vers = b.w.personnes[m.vers].lieu;
                let mut c = Bulle::new(b.w, vers);
                c.missions = vec![m];
                let (moi, or) = (c.moi, c.w.personnes[c.moi].or());
                if c.corps_de(m.vers).is_none() { continue; }
                for t in 0..JOUR { if t % 400 == 0 && !c.missions.is_empty() { c.ordonner(Ordre::Parler(m.vers)); } c.tic(); if c.missions.is_empty() { break; } }
                if !c.missions.is_empty() || !c.w.evts.last().unwrap().titre.starts_with("Un paquet ") { continue; }
                assert!(c.w.personnes[moi].or() > or && c.w.personnes[m.de].souvenirs.iter().any(|s| s.cible == moi && s.poids > 0), "graine {g}");
                faits[0] += 1;
            }
        }
    }
    panic!("portés, volés : {faits:?}");
}

/// Une journée de travail nourrit et loge ; le métier appris paie mieux ; et les poches vides d'un village n'arrêtent pas ceux qui ont encore de quoi.
#[test]
fn une_journee_de_travail_nourrit_et_loge() {
    // Une matinée où personne ne vient nous en tirer.
    let mut b = (5..60).find_map(|g| {
    let mut b = Bulle::new(monde(g, 30), peuple(&monde(g, 30)));
    while b.tic % JOUR < 14 * (JOUR / 24) { if !b.au_travail() { b.ordonner(Ordre::Travailler); } b.tic(); if b.comptoir.is_some() { b.ordonner(Ordre::Arreter); } if b.exigence().is_some() { b.ordonner(Ordre::Payer); } }
    (b.journal.iter().any(|x| x.1.contains("tu manges")) && b.route.is_none() && !b.a_terre(b.moi) && b.captif.is_none()).then_some(b)
    }).expect("une matinée de travail");
    let moi = b.moi;
    assert_eq!(b.faim(moi), 0);
    commander(&mut b, Usage::Taverne, "rien de tel");
    let c = b.comptoir.clone().expect("la taverne");
    assert!(c.choix.iter().any(|x| x.mots.contains("dormir dans la paille") && x.prix == 0), "{:?}", c.choix);
}
