//! Les routes, les bêtes, le ciel, et ce qu'on trouve au bout.

use super::*;

/// On peut faire le tour du monde à pied, avec tout ce que la route réserve, sans que le monde y perde rien.
#[test]
fn on_voyage_de_village_en_village() {
    let fils = ensemble(1..=8, |g| {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (debut, mut vus, mut scene, mut arrivees) = (b.w.evts.len(), std::collections::BTreeSet::from([l]), 0, [0; 5]);
        for t in 0..JOUR * 12 {
            if t % 100 == 0 {
                let moi = b.moi;
                if !b.w.vivant(moi) { b.ordonner(Ordre::Renaitre); }
                else if captif(&mut b) {}
                else if b.exigence().is_some() { b.ordonner(Ordre::Payer); }
                else if !b.a_terre(moi) && !b.corps_de(moi).unwrap().occupe() {
                    let a_terre = b.corps.iter().find(|c| b.route.is_some() && c.qui != moi && c.sante.saigne > 0 && b.a_terre(c.qui)).map(|c| c.qui);
                    // Vers le bout de la route, ou le voisin qu'on connaît le moins.
                    let s = match b.route { Some((_, vers)) => vers, None => b.plan.sorties.iter().map(|s| s.0).min_by_key(|l| (vus.contains(l), (l * 7 + b.tic as usize / 900) % 11)).unwrap() };
                    let c = b.plan.sorties.iter().find(|x| x.0 == s).unwrap().1;
                    b.ordonner(match a_terre { Some(q) => Ordre::Panser(q), None => Ordre::Aller(c.0 * CASE, c.1 * CASE) });
                }
            }
            b.tic();
            for c in &b.corps {
                assert!(b.plan.sol((c.x.div_euclid(CASE), c.y.div_euclid(CASE))).passe(), "graine {g} : {} est dans un mur ou un arbre", b.w.nom(c.qui));
                assert!(b.w.vivant(c.qui));
            }
            if b.scene != scene {
                scene = b.scene;
                if b.route.is_none() { vus.insert(b.lieu); if b.w.vivant(b.moi) { assert_eq!(b.w.personnes[b.moi].lieu, b.lieu); } } else {
                    arrivees[0] += 1;
                    arrivees[1] += b.corps.iter().any(|c| b.hostile(c.qui)) as u32;
                    arrivees[2] += b.corps.iter().any(|c| c.sante.saigne > 0 && c.qui != b.moi) as u32;
                }
            }
        }
        let w = &b.w;
        assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : de l'or est né ou s'est perdu");
        for (i, e) in w.evts.iter().enumerate().skip(debut) {
            assert!(e.causes.iter().all(|&c| c < i));
            for &(r, p) in &e.acteurs { if r == Role::Acteur { assert!(w.personnes[p].evt_mort.is_none_or(|m| m >= i), "graine {g} : un mort agit dans « {} »", e.titre); } }
        }
        arrivees[3] = w.evts[debut..].iter().filter(|e| e.titre.contains(" secourt ")).count() as u32;
        arrivees[4] = b.journal.iter().filter(|j| j.1.contains("s'en va vivre")).count() as u32;
        // Les ordres seuls refont tout le voyage.
        let mut c = Bulle::new(monde(g, 40), l);
        for &(t, o) in &b.ordres { while c.tic < t { c.tic(); } c.ordonner(o); }
        while c.tic < b.tic { c.tic(); }
        assert_eq!(b.empreinte(), c.empreinte(), "graine {g}");
        assert_eq!(b.journal, c.journal);
        // La première fois, on voit comment c'est bâti.
        assert!(b.journal.iter().any(|j| ["se serrent autour du puits", "qu'une rue", "font un rond", "loin des autres"].iter().any(|m| j.1.contains(m))), "graine {g} : on n'a rien vu en arrivant");
        (vus.len(), arrivees)
    });
    let r: Vec<_> = fils;
    eprintln!("lieux vus, [routes, embuscades, blessés, secours, départs croisés] : {r:?}");
    let total = |k: usize| r.iter().map(|x| x.1[k]).sum::<u32>();
    assert!(r.iter().all(|x| x.0 >= 4) && total(1) > 0 && total(2) > 0 && total(3) > 0 && total(4) > 0);
}

#[test]
fn toute_route_mene_au_bout() {
    for g in 1..=6 {
        let w = monde(g, 0);
        for l in 0..w.lieux.len() { for &v in &w.lieux[l].voisins {
            let p = Plan::route(&w, l, v);
            let bout = |x: Lid| p.sorties.iter().find(|s| s.0 == x).unwrap().1;
            assert!(p.chemin(bout(l), bout(v)).is_some(), "graine {g} : {l} vers {v}");
            assert!(p.batiments.is_empty());
        } }
    }
}

/// Les meutes de la chronique rôdent sur les routes et, l'hiver, jusqu'aux portes. On les chasse, on en mange, on en meurt.
#[test]
fn les_betes_rodent_et_se_chassent() {
    let fils = ensemble(1..=16, |g| {
        let jouer = || {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            let mut n = [0u32; 7];
            let mut avant = 0;
            for t in 0..JOUR * 24 {
                let moi = b.moi;
                if !b.w.vivant(moi) { b.ordonner(Ordre::Renaitre); }
                else if t % 60 == 0 && !captif(&mut b) && !b.a_terre(moi) {
                    let c = b.corps_de(moi).unwrap().clone();
                    if c.en_combat() || c.occupe() {}
                    else if c.sante.saigne > 0 { b.ordonner(Ordre::Panser(moi)); }
                    else if let Some(q) = b.menace() { b.ordonner(Ordre::Attaquer(q)); }
                    else if let Some(x) = b.bete_proche() {
                        // Un monde sur quatre envoie quelqu'un qui ne sait pas tenir une arme : il n'en revient pas toujours.
                        b.w.personnes[moi].traits.armes = if g % 4 == 0 { 5 } else { 80 };
                        b.ordonner(Ordre::Traquer(x));
                    }
                    else {
                        let s = match b.route { Some((_, v)) => b.plan.sorties.iter().find(|s| s.0 == v).unwrap().1, None => b.plan.sorties[(t / JOUR) as usize % b.plan.sorties.len()].1 };
                        // Une nuit d'hiver sur deux, on reste au village.
                        if b.route.is_some() || (t / JOUR).is_multiple_of(2) { b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                    }
                }
                b.tic();
                let la = b.betes.iter().filter(|x| !x.morte).count();
                if la > 0 && avant == 0 { n[if b.route.is_some() { 0 } else { 1 }] += 1; }
                avant = la;
                for x in &b.betes { assert!(b.plan.sol((x.x.div_euclid(CASE), x.y.div_euclid(CASE))).passe(), "graine {g} : {:?} dans un mur, {:?}, sol {:?}, route {:?}, fuit {:?}", x.espece, (x.x, x.y), b.plan.sol((x.x.div_euclid(CASE), x.y.div_euclid(CASE))), b.route, x); }
            }
            let j = |m: &str| b.journal.iter().filter(|j| j.1.contains(m)).count() as u32;
            (n[2], n[3], n[4], n[5]) = (j("Un loup roule") + j("s'abat d'un bloc"), j("une peau sur l'épaule"), j("Des souffles chauds"), j("meurt de ses morsures") + j("Les loups t'ont eu") + j("L'ours t'a eu"));
            n[6] = j("se fondent dans les arbres");
            let w = &b.w;
            assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : l'or");
            for (i, e) in w.evts.iter().enumerate() {
                assert!(e.causes.iter().all(|&c| c < i) && !e.texte.contains('<'), "graine {g} : {}", e.texte);
                for &(r, p) in &e.acteurs { if r == Role::Acteur { assert!(w.personnes[p].evt_mort.is_none_or(|m| m >= i), "graine {g} : un mort agit dans « {} »", e.titre); } }
            }
            (n, b.empreinte())
        };
        let a = jouer();
        if g < 3 { assert_eq!(a, jouer(), "mêmes ordres, mêmes bêtes"); }
        a.0
    });
    let v: Vec<[u32; 7]> = fils;
    let s: [u32; 7] = v.iter().fold([0; 7], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("bêtes : sur la route, au village, tuées, peaux, chutes, morts, meutes en fuite : {s:?}");
    assert!(s.iter().all(|&n| n > 0));
}

/// Le ciel change, la neige ralentit, et le froid prend ceux qui partent sans manteau. Un manteau change tout.
#[test]
fn l_hiver_mord() {
    let fils = ensemble((1..=16).flat_map(|g| [(g, false), (g, true)]), |(g, couvert)| {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (mut n, mut ciels, mut or) = ([0u32; 5], std::collections::BTreeSet::new(), false);
        for t in 0..JOUR * 18 {
            let moi = b.moi;
            ciels.insert(b.ciel().nom());
            if !b.w.vivant(moi) { b.ordonner(Ordre::Renaitre); or = false; }
            else if t % 100 == 0 && !captif(&mut b) && !b.a_terre(moi) && !b.corps_de(moi).unwrap_or_else(|| panic!("graine {g} tic {} {:?}", b.tic, b.journal.iter().rev().take(6).collect::<Vec<_>>())).en_combat() {
                b.w.personnes[moi].traits.armes = 90;
                // Un sur deux part couvert, à chaque vie ; l'autre doit trouver son manteau.
                if !or && couvert && g % 2 == 0 { b.w.personnes[moi].manteau = true; }
                if !or { or = true; if b.w.lieux[b.lieu].or() > 20 { let l = b.lieu; b.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), 14); } }
                let manteau = b.w.personnes[moi].manteau;
                if let Some(q) = b.menace() { b.ordonner(Ordre::Attaquer(q)); }
                else if let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|k| k.mots.contains("manteau"))).filter(|_| couvert && !manteau) { b.ordonner(Ordre::Choisir(k)); if b.w.personnes[moi].manteau { n[3] += 1; } }
                else if couvert && !manteau && b.route.is_none() && t % 1200 == 0 && (9..17).contains(&b.heure().0) && b.w.personnes[moi].or() >= 9 { let v = batiment(&b, Usage::Atelier); b.ordonner(Ordre::Entrer(v)); }
                else if b.comptoir.is_some() || t % 1200 >= 600 || manteau || !couvert {
                    let s = match b.route { Some((_, v)) => b.plan.sorties.iter().find(|s| s.0 == v).unwrap().1, None => b.plan.sorties[(t / JOUR) as usize % b.plan.sorties.len()].1 };
                    b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE));
                }
            }
            b.tic();
        }
        let j = |m: &str| b.journal.iter().filter(|j| j.1.contains(m)).count() as u32;
        (n[0], n[1], n[2]) = (j("ne sens plus tes doigts"), j("Juste une minute"), j("Le froid t'a pris"));
        let w = &b.w;
        assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : l'or");
        for e in &w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        (couvert, g % 2 == 0, n, ciels)
    });
    // Le froid des mêmes mondes, sans rien puis couvert dès le départ.
    let transis = |couvert: bool| fils.iter().filter(|x| x.0 == couvert && x.1).map(|x| x.2[0]).sum::<u32>();
    let (nu, vetu) = (transis(false), transis(true));
    let (mut s, mut ciels) = ([[0u32; 5]; 2], std::collections::BTreeSet::new());
    for (c, _, n, k) in fils { for i in 0..5 { s[c as usize][i] += n[i]; } ciels.extend(k); }
    eprintln!("{nu} contre {vetu} ; transi, écroulé, mort de froid, manteaux : sans {:?}, avec {:?} ; ciels : {ciels:?}", s[0], s[1]);
    assert!(s[0][0] > 5 && s[0][1] > 0 && s[0][2] > 0 && s[1][3] > 0 && vetu < nu && ciels.len() == 5);
}

/// Une ruine se trouve à l'écart, se lit, se pille une fois, et ce qu'on y prend garde son nom.
#[test]
fn on_fouille_les_lieux_perdus() {
    let fils = ensemble(1..=16u64, |g| {
        // [ruines vues, atteintes, fouillées, lames, anneaux, embuscades].
        let mut n = [0u32; 6];
        let w = monde(g, 90);
        for r in w.ruines.iter().filter(|r| r.vide.is_none()).take(3).cloned().collect::<Vec<_>>() {
            let (a, v) = (r.entre.0, w.etape(r.entre.0, r.entre.1));
            let p = Plan::route(&w, a, v);
            let k = p.premier(Usage::Ruine).unwrap_or_else(|| panic!("graine {g} : pas de place pour une ruine"));
            let bout = |x: Lid| p.sorties.iter().find(|s| s.0 == x).unwrap().1;
            assert!(p.chemin(bout(a), bout(v)).is_some() && p.chemin(bout(a), p.batiments[k].piece.as_ref().unwrap().service).is_some(), "graine {g} : une ruine murée");
            n[0] += 1;
            let mut b = Bulle::new(monde(g, 90), a);
            let moi = b.moi;
            b.w.personnes[moi].manteau = true;
            let s = b.plan.sorties.iter().find(|s| b.w.etape(a, s.0) == v).unwrap().1;
            for t in 0..JOUR * 2 {
                if !b.w.vivant(moi) || b.captif.is_some() { break; }
                if t % 60 == 0 && !b.a_terre(moi) {
                    if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                    if let Some(c) = b.comptoir.clone().filter(|_| b.ruine().is_some()) {
                        { n[1] += 1; assert!(c.mots.contains(" – ") && c.choix.iter().any(|x| x.mots.starts_with("prendre") || x.mots.starts_with("retourner")), "graine {g} : {}", c.mots); }
                        b.ordonner(Ordre::Choisir(0));
                        n[2] += 1;
                        let x = b.w.ruines[b.ruine().unwrap()].clone();
                        assert!(x.vide.is_some() && x.relique.is_none());
                        if b.w.relique_de(moi, Chose::Lame).is_some() { n[3] += 1; assert!(b.corps_de(moi).unwrap().arme == Arme::Epee && !b.fiche(moi).join(" ").contains("épée")); }
                        if b.w.relique_de(moi, Chose::Anneau).is_some() { n[4] += 1; }
                        break;
                    }
                    if b.route.is_none() { b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                    else if !b.corps_de(moi).unwrap().en_combat() { if let Some(k) = b.plan.premier(Usage::Ruine) { b.ordonner(Ordre::Ouvrir(k)); } }
                }
                b.tic();
            }
            if b.journal.iter().any(|j| j.1.contains("Quelqu'un dort ici") || j.1.contains("à avoir vu ces murs") || j.1.contains("tanière")) { n[5] += 1; }
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        }
        n
    });
    let mut s = [0; 6];
    for n in fils { for k in 0..6 { s[k] += n[k]; } }
    eprintln!("ruines vues, atteintes, fouillées, lames, anneaux, mauvaises rencontres : {s:?}");
    assert!(s[1] * 2 > s[0] && s[3] > 0 && s[4] > 0 && s[5] > 0);
}

/// Une lame qui a un nom se commande, se réclame, se rend, se vend et se perd avec le combat.
#[test]
fn une_lame_passe_de_main_en_main() {
    let fils = ensemble(1..=32u64, |g| {
        // [commandées, réclamées et rendues, réclamées et défendues, prises dans la défaite, vendues].
        let mut n = [0u32; 5];
        let choisir = |b: &mut Bulle, q: Pid, m: &str| {
            for _ in 0..600 { b.ordonner(Ordre::Parler(q)); for _ in 0..40 { b.tic(); if b.comptoir.is_some() { break; } } if b.comptoir.is_some() || !b.w.vivant(b.moi) { break; } }
            let k = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|x| x.mots.contains(m)));
            if let Some(k) = k { b.ordonner(Ordre::Choisir(k)); }
            k.is_some()
        };
        for cas in 0..3 {
            let w = monde(g, 40);
            let l = (0..w.lieux.len()).filter(|&l| w.maisons[w.lieux[l].proprietaire].siege == l && w.decideur(w.lieux[l].proprietaire).is_some_and(|d| w.adulte(d) && w.personnes[d].lieu == l)).max_by_key(|&l| w.par_lieu[l].len());
            let Some(l) = l else { continue };
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            let m = b.w.lieux[l].proprietaire;
            for x in 0..b.w.maisons.len() { let n = 80 - b.w.personnes[moi].or(); b.w.payer(Bourse::Maison(x), Bourse::Personne(moi), n); }
            b.w.personnes[moi].traits.armes = if cas == 2 { 1 } else { 60 };
            while b.heure().0 < 10 { b.tic(); }
            let Some(f) = b.corps.iter().map(|c| c.qui).find(|&q| b.w.adulte(q) && b.w.personnes[q].metier == Metier::Artisan && b.w.opinion(q, moi) >= 0) else { continue };
            b.w.personnes[f].savoirs[Savoir::Forge as usize] = 9000;
            let or = b.w.personnes[moi].or();
            if or < 70 || !choisir(&mut b, f, "commander") { continue; }
            // Détroussé en chemin.
            if b.w.personnes[moi].or() < or - 70 { continue; }
            let Some(r) = b.w.relique_de(moi, Chose::Lame) else { panic!("graine {g} : payée, pas forgée") };
            assert_eq!(b.w.personnes[moi].or(), or - 70);
            assert!(b.w.reliques[r].forgeron.unwrap().0 == f && b.corps_de(moi).unwrap().arme == Arme::Epee);
            n[0] += 1;
            if cas == 0 {
                let d = b.w.decideur(m).unwrap();
                b.w.payer(Bourse::Personne(f), Bourse::Maison(m), 60);
                let avant = b.w.personnes[moi].or();
                if b.w.personnes[d].lieu == l && b.w.opinion(d, moi) > -40 && choisir(&mut b, d, "lui vendre") { assert!(b.w.reliques[r].main == Some(d) && b.w.personnes[moi].or() == avant + 50 && b.corps_de(moi).unwrap().arme == Arme::Poings); n[4] += 1; }
                continue;
            }
            // Quelqu'un dit qu'elle est à lui.
            let Some(q) = b.w.vivants.iter().copied().find(|&q| b.w.adulte(q) && b.w.age(q) < 45 && q != moi && b.w.personnes[q].lieu != l && b.w.personnes[q].maison.is_none() && b.w.personnes[q].traits.armes > 40 && b.corps_de(q).is_none() && !b.w.a_l_ecart(q)) else { continue };
            b.w.reliques[r].du = Some(q);
            if cas == 2 { b.w.personnes[q].traits.armes = 95; }
            let e = b.w.reliques[r].passe[0].1;
            b.w.visites.push(Visite { qui: q, affaire: Affaire::Reclamer, evt: e });
            let mut vu = false;
            for t in 0..JOUR * 3 {
                if !b.w.vivant(moi) { break; }
                if b.exigence().is_some_and(|x| x.qui == q) {
                    vu = true;
                    if cas == 1 { b.ordonner(Ordre::Payer); assert!(b.w.reliques[r].main == Some(q) && b.w.reliques[r].du.is_none(), "graine {g} : rendue, mais à qui ?"); n[1] += 1; break; }
                }
                if t % 100 == 0 && !vu && b.menace().is_some() { b.ordonner(Ordre::Payer); }
                b.tic();
                if vu && b.w.reliques[r].main == Some(q) { n[3] += 1; break; }
            }
            if vu && cas == 2 && b.w.reliques[r].main == Some(moi) { n[2] += 1; }
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        }
        n
    });
    let mut s = [0; 5];
    for n in fils { for k in 0..5 { s[k] += n[k]; } }
    eprintln!("lames commandées, rendues, gardées de force, prises dans la défaite, vendues : {s:?}");
    assert!(s[0] > 6 && s[1] > 1 && s[3] > 0 && s[4] > 0);
}

/// Un cheval porte, charge, tombe et se vole ; un chien mord, veille et retrouve un meurtrier.
#[test]
fn on_a_un_cheval_et_un_chien() {
    let fils = ensemble(1..=16, |g| {
        let w = monde(g, 60);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let mut n = [0i64; 14];
        let nette = |b: &Bulle, p: Pid| { let c = b.corps_de(p).unwrap(); (c.x, c.y) };
        enrichir(&mut b.w, moi, 80);
        // Le marché, chez un marchand.
        let marchand = b.w.par_lieu[l].iter().copied().find(|&q| q != moi && b.w.adulte(q)).unwrap();
        b.w.personnes[marchand].metier = Metier::Marchand;
        for t in 0..JOUR {
            if b.w.bete_de(moi, Betail::Cheval).is_some() && b.w.bete_de(moi, Betail::Chien).is_some() { break; }
            if t % 40 == 0 {
                match b.comptoir.clone() {
                    Some(k) => { let a = |m: &str| k.choix.iter().position(|x| x.mots.contains(m) && x.prix <= b.w.personnes[moi].or()); let x = a("acheter un cheval").or(a("prendre un chien")).or(a("voir les bêtes")).or(a("ce qui s'achète")); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); }
                    None => if b.corps_de(marchand).is_some_and(|c| c.dedans.is_none()) { b.ordonner(Ordre::Parler(marchand)); }
                }
            }
            b.tic();
        }
        n[0] = b.w.bete_de(moi, Betail::Cheval).is_some() as i64; n[1] = b.w.bete_de(moi, Betail::Chien).is_some() as i64;
        for e in [Betail::Cheval, Betail::Chien] { if b.w.bete_de(moi, e).is_none() { let nom = "Essai".to_string(); let (ne, acquis) = (b.w.date - 48, b.w.evts.len() - 1); b.w.animaux.push(Animal { espece: e, nom, robe: 0, ne, maitre: Some(moi), acquis, mort: None }); } }
        for _ in 0..30 { b.tic(); }
        if b.a_terre(moi) || b.captif.is_some() { return n; }
        // À cheval, on va presque deux fois plus vite.
        let course = |b: &mut Bulle| { let a = nette(b, moi); let but = if a.0 > 5000 { a.0 - 1600 } else { a.0 + 1600 }; b.ordonner(Ordre::Aller(but, a.1)); let mut d = 0; let mut p = a; for _ in 0..30 { b.tic(); let c = nette(b, moi); d += (c.0 - p.0).abs() + (c.1 - p.1).abs(); p = c; } d };
        let a_pied = course(&mut b);
        for _ in 0..200 { if b.a_cheval(moi) { break; } b.ordonner(Ordre::Monter); for _ in 0..10 { b.tic(); } }
        n[2] = b.a_cheval(moi) as i64;
        if n[2] > 0 { n[3] = (course(&mut b) * 10 > a_pied * 14) as i64; }
        // On se bat contre le plus solide du village, en selle et le chien aux talons.
        let v: Vec<Pid> = b.corps.iter().filter(|c| c.qui != moi && b.w.adulte(c.qui) && c.dedans.is_none()).map(|c| c.qui).collect();
        if let Some(q) = v.into_iter().max_by_key(|&q| (b.w.personnes[q].traits.courage, q)) {
            b.w.personnes[q].traits.armes = 90;
            if let Some(c) = b.corps.iter_mut().find(|c| c.qui == q) { (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles)); }
            b.ordonner(Ordre::Attaquer(q));
            for _ in 0..1600 { b.tic(); for x in &b.troupeau { if x.maitre == moi && x.touche + 1 >= b.tic && x.touche > 0 { n[if x.espece == Betail::Cheval { 4 } else { 5 }] += 1; }
                if x.elan.is_some() { n[6] = 1; } } }
            let mort = |e: Betail| b.w.animaux.iter().any(|a| a.espece == e && a.mort.is_some_and(|m| m.1 >= b.w.evts.len() - 40 && b.w.evts[m.1].titre.contains(&format!("{{dp:{moi}}}"))));
            (n[7], n[8]) = (mort(Betail::Cheval) as i64, mort(Betail::Chien) as i64);
        }
        for k in &b.troupeau { assert!(b.plan.sol((k.x.div_euclid(CASE), k.y.div_euclid(CASE))).passe(), "graine {g} : une bête dans un mur"); assert!(b.w.animaux[k.animal].mort.is_none()); }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        // Un meurtre sans témoin, et quelqu'un qui le pleure. On cherche le mois où cela arrive.
        let mut w = monde(g, 60);
        w.joueur = Some(0);
        let trouve = |w: &Monde| w.mysteres.iter().filter(|m| !m.accident && !m.brouille && w.vivant(m.tueur) && w.personnes[m.tueur].lieu == w.personnes[m.victime].lieu)
            .find_map(|m| { let l = w.personnes[m.victime].lieu; w.par_lieu[l].iter().copied().find(|&q| q != m.tueur && w.adulte(q) && w.proche(q, m.victime) >= 2 && !w.a_l_ecart(q)).map(|q| (l, q)) });
        let mut deuil = None;
        for _ in 0..600 { deuil = trouve(&w); if deuil.is_some() { break; } w.avancer(1); }
        let l = deuil.map_or(l, |d| d.0);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let (ne, acquis) = (b.w.date - 48, b.w.evts.len() - 1);
        b.w.animaux.push(Animal { espece: Betail::Chien, nom: "Miraut".into(), robe: 0, ne, maitre: Some(moi), acquis, mort: None });
        let gens: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&q| q != moi && b.w.adulte(q) && b.w.personnes[q].maison.is_none()).collect();
        if let Some((_, q)) = deuil {
            for t in 0..JOUR {
                if t % 40 == 0 { match b.comptoir.clone() {
                    Some(c) => { let x = c.choix.iter().position(|x| x.mots.contains("faire sentir")); n[9] += x.is_some() as i64; b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); }
                    None => if n[9] == 0 && b.corps_de(q).is_some_and(|c| c.dedans.is_none()) { b.ordonner(Ordre::Parler(q)); }
                } }
                b.tic();
                if n[9] > 0 && t % 40 == 30 { break; }
            }
            n[10] = b.w.evts.iter().rev().take(30).any(|e| e.titre.starts_with("Miraut mène")) as i64;
        }
        // Le cheval d'un autre, devant sa porte.
        let autre = gens.into_iter().find(|&q| b.w.vivant(q) && b.w.bete_de(q, Betail::Cheval).is_none() && b.corps_de(q).is_some());
        if let Some(q) = autre.filter(|_| b.w.vivant(moi) && !b.a_terre(moi) && b.route.is_none() && b.captif.is_none()) {
            b.w.animaux.push(Animal { espece: Betail::Cheval, nom: "Bayard".into(), robe: 1, ne, maitre: Some(q), acquis, mort: None });
            for t in 0..1200 {
                if t % 20 == 0 { if let Some(k) = b.troupeau.iter().find(|k| k.maitre == q && k.espece == Betail::Cheval) { let c = nette(&b, moi); let (x, y) = (k.x, k.y); b.ordonner(if (c.0 - x).pow(2) + (c.1 - y).pow(2) < 200 * 200 { Ordre::Monter } else { Ordre::Aller(x, y) }); } }
                b.tic();
                if b.a_cheval(moi) { n[11] = 1; break; }
            }
            n[12] = b.w.evts.iter().rev().take(20).any(|e| e.titre.contains("vole Bayard")) as i64;
            n[13] = (b.w.prix_de_sa_tete(moi) > 0) as i64;
        }
        n
    });
    let mut s = [0; 14];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..14 { s[i] += n[i]; } }
    eprintln!("cheval, chien, en selle, plus vite, cheval touché, chien touché, morsures, cheval tué, chien tué, pistes proposées, trouvées, vol, écrit, prix : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On descend le fleuve, on paie une chaîne ou l'on passe dessous, on tombe sur des hommes dans les roseaux, et l'on plonge pour quelqu'un.
#[test]
fn on_prend_le_fleuve() {
    let fils = ensemble(1..=20, |g| {
        let mut w = monde(g, 60);
        w.avancer(4);
        let f = w.fleuve.clone();
        let (depart, milieu, arrivee) = (f[0], f[1], f[2]);
        w.masques.clear();
        (w.crues, w.peages) = (vec![], vec![Peage { lieu: milieu, somme: 2, evt: 0 }]);
        w.bandes.retain(|b| !b.gens.iter().any(|&p| f.contains(&w.personnes[p].lieu)));
        let (mut n, date) = ([0i64; 8], w.date);
        let mut b = Bulle::new(w, depart);
        let moi = b.moi;
        enrichir(&mut b.w, moi, 100);
        let faire = |b: &mut Bulle, mot: &str| { for t in 0..JOUR {
            if !b.w.vivant(moi) || b.captif.is_some() || b.route.is_some() { return false; }
            if t % 30 == 0 && !b.a_terre(moi) { match b.comptoir.clone() {
                Some(c) => { let x = c.choix.iter().position(|x| x.mots.contains(mot)); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); if x.is_some() { return true; } }
                None if b.menace().is_some() => b.ordonner(Ordre::Payer),
                None if (6..20).contains(&b.heure().0) => { let p = batiment(b, Usage::Port); b.ordonner(Ordre::Entrer(p)); }
                None => {}
            } }
            b.tic();
        } false };
        // Une barque à soi, une journée de rames, puis deux villages en aval.
        n[0] = (faire(&mut b, "acheter une barque") && b.w.passeurs.contains(&moi)) as i64;
        let or = b.w.personnes[moi].or();
        if faire(&mut b, "passer les gens") { n[1] = (b.w.personnes[moi].or() > or) as i64; }
        let caisse = if let Some(p) = b.w.lieux[milieu].fief() { Bourse::Personne(p.maitre) } else { Bourse::Maison(b.w.lieux[milieu].proprietaire) };
        let nom = b.w.lieux[arrivee].nom.clone();
        let (or, bourse) = (b.w.personnes[moi].or(), b.w.solde(caisse));
        let voles = |b: &Bulle| b.journal.iter().filter(|x| x.1.starts_with("Tu paies") || x.1.starts_with("On te donne")).count();
        let avant = voles(&b);
        if faire(&mut b, &nom) && b.lieu == arrivee {
            n[2] = 1;
            assert!(b.w.personnes[moi].lieu == arrivee && b.route.is_none() && b.corps_de(moi).is_some(), "graine {g}");
            // Un brigand a pu passer pendant qu'on cherchait le passeur.
            if voles(&b) == avant { assert_eq!(b.w.personnes[moi].or(), or - 2, "graine {g} : une chaîne, deux pièces"); }
            // Un autre que nous a pu passer le même jour.
            assert!(b.w.solde(caisse) >= bourse + 2, "graine {g} : la chaîne rapporte à son maître");
            let (x, y) = { let c = b.corps_de(moi).unwrap(); (c.x / CASE, c.y / CASE) };
            assert!(b.plan.chemin((x, y), (60, 61)).is_some(), "graine {g} : débarqué du mauvais côté");
        }
        // De nuit, sous la chaîne.
        let depuis = b.w.evts.len();
        let retour = format!("{}, de nuit", b.w.lieux[depart].nom);
        if n[2] == 1 && faire(&mut b, &retour) {
            let pris = b.w.evts[depuis..].iter().any(|e| e.genre == Genre::Fleuve && e.titre.contains(" passe sous la chaîne") && e.acteurs[0].1 == moi);
            if pris { n[4] = 1; } else if b.lieu == depart { n[3] = 1; }
        }
        // Des hommes tiennent ce bout de fleuve.
        if b.w.vivant(moi) && b.captif.is_none() && b.route.is_none() && b.w.port(b.lieu).is_some() {
            let ici = b.lieu;
            let la = b.w.fleuve[if b.w.port(ici) == Some(0) { 1 } else { b.w.port(ici).unwrap() - 1 }];
            let gens: Vec<Pid> = b.w.vivants.iter().copied().filter(|&p| p != moi && b.w.adulte(p) && b.w.age(p) < 50 && b.w.personnes[p].maison.is_none() && b.w.personnes[p].lieu == la && !b.w.a_l_ecart(p) && !b.w.passeurs.contains(&p)).take(3).collect();
            if gens.len() == 3 {
                b.w.bandes.push(Bande { gens, entre: (ici.min(la), ici.max(la)), evt: 0, depuis: date });
                let nom = b.w.lieux[la].nom.clone();
                faire(&mut b, &nom);
                if b.route.is_some() {
                    assert!(b.corps.len() >= 3, "graine {g} : personne dans les roseaux");
                    for t in 0..JOUR / 4 { if t % 30 == 0 && b.menace().is_some() { n[5] = 1; b.ordonner(Ordre::Payer); } b.tic(); }
                }
            }
        }
        // L'eau monte, et quelqu'un crie.
        let mut w = monde(g, 60);
        w.avancer(4);
        let e = w.evts.len() - 1;
        w.crues = vec![Crue { lieu: depart, evt: e, jusque: w.date + 24 }];
        let mut b = Bulle::new(w, depart);
        let moi = b.moi;
        b.w.personnes[moi].traits.armes = 60;
        assert!((0..120).any(|y| (0..120).any(|x| b.plan.sol((x, y)) == chronique::bulle::plan::Sol::Gue)), "graine {g} : les rues sont sèches");
        for t in 0..JOUR * 8 {
            if !b.w.vivant(moi) { break; }
            if t % 30 == 0 && !b.a_terre(moi) {
                let noye = b.corps.iter().map(|c| c.qui).find(|&q| b.dans_l_eau(q));
                match (noye, b.comptoir.clone()) {
                    (Some(q), Some(c)) => {
                        let k = c.choix.iter().position(|x| x.mots == "plonger");
                        b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                        if k.is_some() && b.w.vivant(q) && !b.dans_l_eau(q) { n[6] = 1; assert!(b.w.opinion(q, moi) > 0 && b.w.evts.iter().any(|e| e.titre == format!("{{p:{moi}}} tire {{p:{q}}} du fleuve")), "graine {g}"); break; }
                    }
                    _ if b.menace().is_some() => b.ordonner(Ordre::Payer),
                    (Some(q), None) => { n[7] = 1; b.ordonner(Ordre::Parler(q)); }
                    (None, Some(_)) => b.ordonner(Ordre::Arreter),
                    _ => {}
                }
            }
            b.tic();
        }
        for b in [&b] { assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe); for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); } }
        n
    });
    let mut s = [0; 8];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..8 { s[i] += n[i]; } }
    eprintln!("une barque, une journée, un voyage, passé dessous, pris, les roseaux, repêché, des cris : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un bateau devant le quai : on le garde, on paie, on se cache, ou l'on saute à bord.
#[test]
fn des_voiles_devant_le_quai() {
    let fils = ensemble(1..=48u64, |g| {
        let mut n = [0; 9];
        for (k, choix) in ["garder le quai", "dire au village", "filer dans les bois", "te battre avec eux"].into_iter().enumerate() {
            // Un équipage déjà là, et un village au bord de l'eau.
            let mut w = monde(g, 60);
            for _ in 0..900 { if w.date.rem_euclid(12) == 4 && w.voiles.first().is_some_and(|v| w.vivant(v.gens[0])) { break; } w.avancer(1); }
            if w.voiles.is_empty() { eprintln!("graine {g} : pas de voile, fleuve {}", w.fleuve.len()); continue; }
            let l = *w.fleuve.iter().max_by_key(|&&l| w.par_lieu[l].len()).unwrap();
            let (chef, evt) = (w.voiles[0].gens[0], w.voiles[0].evt);
            if !w.vivant(chef) { continue; }
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            b.w.visites.push(Visite { qui: chef, affaire: Affaire::Voiles, evt });
            b.w.personnes[moi].traits.armes = if k == 0 { 5 } else { 70 };
            let mut fait = false;
            for t in 0..JOUR * 5 {
                if !b.w.vivant(moi) { break; }
                if t % 20 == 0 {
                    if b.bateau().is_some_and(|x| x.2 > 0.5) { n[0] = 1; }
                    if let Some(c) = b.comptoir.clone() {
                        let vu = |m: &str| c.choix.iter().position(|x| x.mots.contains(m));
                        if c.titre.starts_with("Des voiles") {
                            if let Some(i) = vu(choix) { b.ordonner(Ordre::Choisir(i)); fait = true; } else { b.ordonner(Ordre::Choisir(0)); }
                        } else if let Some(i) = vu("prendre la rame") { b.ordonner(Ordre::Choisir(i)); }
                        else if b.captif.is_none() { b.ordonner(Ordre::Arreter); }
                    } else if b.exigence().is_some() { b.ordonner(Ordre::Payer); }
                    else if k == 0 && t % 60 == 0 && b.assiege() && !b.a_terre(moi) && !b.corps_de(moi).unwrap().en_combat() { if let Some(q) = b.corps.iter().map(|c| c.qui).find(|&q| b.w.equipage_de(q).is_some() && !b.a_terre(q)) { b.ordonner(Ordre::Attaquer(q)); } }
                    else if let Some(q) = b.menace().filter(|_| !b.a_terre(moi) && !b.corps_de(moi).unwrap().en_combat()) { b.ordonner(Ordre::Attaquer(q)); }
                }
                if b.captif.is_some_and(|k| b.w.equipage_de(k.par).is_some()) { n[5] = 1; break; }
                b.tic();
            }
            if fait { n[1 + k] = 1; }
            let titre = |t: &str| b.w.evts.iter().skip(evt).any(|e| e.genre == Genre::Mer && e.titre.contains(t) && e.acteurs.iter().any(|a| a.1 == moi));
            if k == 0 && titre("Les gens de la mer") { n[6] = 1; }
            if k == 1 && titre("paie les gens") { n[7] = 1; }
            if k == 3 && titre(" rame avec ") { n[8] = 1; }
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        }
        n
    });
    let mut s = [0; 9];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..9 { s[i] += n[i]; } }
    eprintln!("bateau vu, gardé, payer, caché, avec eux, emmené, on s'est battu, payé, à la rame : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Traverser le verre : des bêtes s'y lèvent, on y ramasse de quoi payer le don, et l'on y laisse sa tête.
#[test]
fn on_traverse_une_terre_morte() {
    use chronique::modele::Friche;
    let fils = ensemble(1..=16u64, |g| {
        // [éclat, bête levée, bête couchée, murmure, mort à côté, tête perdue, vendu, prix payé, refermée].
        let mut n = [0u32; 9];
        for mode in 0..3 {
            let mut w = monde(g, 60);
            let l = peuple(&w);
            let mage = w.vivants[0];
            let v = w.lieux[l].voisins.iter().copied().find(|&v| w.lieux[v].hameau.is_none() && w.ruine_sur(l, v).is_none()).unwrap_or(w.lieux[l].voisins[0]);
            w.ruines.retain(|r| r.entre != (l.min(v), l.max(v)));
            w.friches = vec![Friche { entre: (l.min(v), l.max(v)), evt: 0, mage, force: 100, eclats: 4, depuis: w.date }];
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            { let p = &mut b.w.personnes[moi]; (p.traits.armes, p.raison) = (95, if mode == 1 { 40 } else { 100 }); if mode == 2 { p.don = Don::Cache; } }
            b.w.personnes[moi].souvenirs.push(Souvenir { cible: b.w.par_lieu[l].iter().copied().find(|&q| q != moi).unwrap(), poids: -80, evt: 0, date: b.w.date, herite_de: None, motif: "un vieux tort".into() });
            // Le mage a déjà de quoi payer, et de quoi refermer.
            if mode == 2 { b.w.eclats.push((moi, 3)); }
            while b.heure().0 != 9 { b.tic(); }
            let avant = b.w.eclats_de(moi);
            for t in 0..JOUR {
                if !b.w.vivant(moi) || captif(&mut b) { break; }
                if t % 20 == 0 && !b.a_terre(moi) {
                    if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                    else if b.route.is_none() {
                        if b.journal.iter().any(|j| j.1.contains("Tu rouvres les yeux au village")) { n[5] = 1; break; }
                        if let Some(s) = b.plan.sorties.iter().find(|s| b.w.au_dela(l, s.0) == v || s.0 == v) { let c = s.1; b.ordonner(Ordre::Aller(c.0 * CASE + 50, c.1 * CASE + 50)); }
                    } else if let Some(k) = b.bete_proche() {
                        n[1] |= (b.betes.iter().any(|x| x.espece == Espece::Bleme)) as u32;
                        if mode != 1 { b.ordonner(Ordre::Traquer(k)); }
                    } else if let Some(&c) = b.plan.eclats.first() { b.ordonner(Ordre::Aller(c.0 * CASE + 50, c.1 * CASE + 50)); }
                    else if b.plan.sol(CENTRE) == Sol::Verre {
                        // Plus rien par terre : on reste, on écoute. Un mage a mieux à faire.
                        if mode == 2 && b.comptoir.is_none() { b.ordonner(Ordre::Invoquer(None)); }
                        else if let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|x| x.mots.contains("refermer cette terre"))) {
                            let (u, e) = (b.w.personnes[moi].usure, b.w.eclats_de(moi));
                            b.ordonner(Ordre::Choisir(k));
                            assert!(b.w.personnes[moi].usure == u + 10 && b.w.eclats_de(moi) == e && b.w.friches.is_empty() && b.plan.sol(CENTRE) != Sol::Verre, "graine {g}");
                            n[8] = 1;
                        } else { b.ordonner(Ordre::Aller(CENTRE.0 * CASE + 50, CENTRE.1 * CASE + 50)); }
                    } else { break; }
                }
                b.tic();
            }
            let dit = |t: &str| b.journal.iter().any(|j| j.1.contains(t)) as u32;
            n[0] |= (b.w.eclats_de(moi) > avant) as u32;
            n[2] |= dit("tombe sans un bruit"); n[3] |= dit("On dit ton prénom"); n[4] |= dit("marche à ta hauteur");
            if !b.w.vivant(moi) { continue; }
            // Un éclat paie à notre place.
            if mode == 2 && b.w.eclats_de(moi) > 0 && b.route.is_some() {
                b.corps.iter_mut().find(|c| c.qui == moi).unwrap().sante.saigne = 2;
                let (u, e) = (b.w.personnes[moi].usure, b.w.eclats_de(moi));
                b.ordonner(Ordre::Arreter);
                b.ordonner(Ordre::Invoquer(None));
                if let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|x| x.mots.contains("tes plaies"))) { b.ordonner(Ordre::Choisir(k)); assert!(b.w.personnes[moi].usure == u && b.w.eclats_de(moi) == e - 1, "graine {g}"); n[7] = 1; }
            }
            if mode == 1 && b.route.is_none() {
                b.w.eclats = vec![(moi, 2)];
                let Some(q) = b.corps.iter().map(|c| c.qui).find(|&q| q != moi && b.w.adulte(q) && b.w.personnes[q].metier != Metier::Noble && b.w.personnes[q].maison.is_none()) else { continue };
                b.w.personnes[q].metier = Metier::Marchand;
                b.w.personnes[q].souvenirs.clear();
                enrichir(&mut b.w, q, 40);
                let or = b.w.personnes[moi].or();
                for t in 0..JOUR / 2 {
                    if !b.w.vivant(moi) || !b.w.vivant(q) || captif(&mut b) { break; }
                    if t % 30 == 0 && !b.a_terre(moi) { match b.comptoir.clone() {
                        Some(c) => match c.choix.iter().position(|x| x.mots.contains("ouvrir le chiffon")) { Some(k) => { b.ordonner(Ordre::Choisir(k)); n[6] |= (b.w.personnes[moi].or() > or) as u32; break; } None => b.ordonner(Ordre::Arreter) },
                        None if b.menace().is_some() => b.ordonner(Ordre::Payer),
                        None => b.ordonner(Ordre::Parler(q)),
                    } }
                    b.tic();
                }
            }
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        }
        n
    });
    let mut s = [0; 9];
    for n in fils { for k in 0..9 { s[k] += n[k]; } }
    eprintln!("éclat, bête levée, couchée, murmure, mort à côté, tête perdue, vendu, prix payé, refermée : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Une carte blanche au départ. On y met ce qu'on voit, ce qu'on nous raconte, et on la corrige en marchant.
#[test]
fn on_se_fait_une_carte() {
    let fils = ensemble(1..=10, |g| {
        let w = monde(g, 30);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        assert!(b.carte.iter().filter(|c| c.1.vu).map(|c| *c.0).eq([l]) && b.carte.len() <= 1 + b.plan.sorties.len(), "graine {g} : la carte n'est pas vide");
        let mut n = [0; 6];
        enrichir(&mut b.w, moi, 60);
        b.w.personnes[moi].manteau = true;
        let enseignes = b.carte.len();
        for t in 0..JOUR * 24 {
            if !b.w.vivant(moi) { break; }
            if t % 60 == 0 && b.captif.is_none() && !b.a_terre(moi) {
                if b.exigence().is_some() { b.ordonner(Ordre::Payer); }
                else if let Some(q) = b.menace() { b.w.personnes[moi].traits.armes = 90; b.ordonner(Ordre::Attaquer(q)); }
                else if let Some((_, v)) = b.route {
                    // On lui a mal dit où cela se trouvait.
                    let x = b.w.lieux[v].x + 400;
                    if let Some(r) = b.carte.get_mut(&v).filter(|r| !r.vu) { r.x = x; }
                    let s = b.plan.sorties.iter().find(|s| s.0 == v).unwrap().1; b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                else if let Some(c) = b.comptoir.clone() {
                    let veut = |m: &str| c.choix.iter().position(|x| x.mots.contains(m) && x.prix <= b.w.personnes[moi].or());
                    let (avant, k) = (b.carte.len(), [("plus loin", 0), ("copier sa carte", 1), ("déplacé quelques villages", 3), ("vendre ta carte", 2), ("manger", 5)].into_iter().filter(|k| g % 2 == 0 || k.1 != 3).find_map(|(m, k)| veut(m).map(|i| (i, k))));
                    b.ordonner(k.map_or(Ordre::Arreter, |k| Ordre::Choisir(k.0)));
                    if let Some((_, k)) = k { n[k] += 1; if k == 0 { assert!(b.carte.len() > avant, "graine {g} : rien appris"); } }
                }
                // Un village par jour, après quelques questions.
                else if t % JOUR < JOUR / 3 { if t % 300 == 0 { let mut v: Vec<Pid> = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.adulte(c.qui)).map(|c| c.qui).collect(); v.sort_by_key(|&q| (b.w.personnes[q].metier != Metier::Marchand, q)); v.truncate(4); if !v.is_empty() { b.ordonner(Ordre::Parler(v[(t / 300) as usize % v.len()])); } } }
                else if t % JOUR < JOUR * 5 / 12 { if t % 300 == 0 { let u = if !(t / JOUR).is_multiple_of(3) { Usage::Manoir } else { Usage::Taverne }; if let Some(k) = b.plan.premier(u) { b.ordonner(Ordre::Entrer(k)); } } }
                else { let v = b.plan.sorties.iter().min_by_key(|s| (b.carte.get(&s.0).is_some_and(|r| r.vu), (s.0 as u64 * 7 + t / JOUR) % 5)).unwrap().1; b.ordonner(Ordre::Aller(v.0 * CASE, v.1 * CASE)); }
            }
            b.tic();
        }
        for x in b.journal.iter().filter(|x| x.1.contains("vient de toi")) { eprintln!("{}", x.1); }
        n[4] = b.journal.iter().filter(|x| x.1.contains("Tu corriges")).count();
        for (&l, r) in b.carte.iter().filter(|c| c.1.vu) { assert_eq!(b.w.erreur(l, r), 0, "graine {g}"); }
        let vus = b.carte.values().filter(|r| r.vu).count();
        eprintln!("graine {g} : {enseignes} noms au départ, {} à la fin dont {vus} vus, {n:?}", b.carte.len());
        n
    });
    let mut s = [0; 6];
    for v in fils { for i in 0..6 { s[i] += v[i]; } }
    eprintln!("chemins demandés, cartes copiées, vendues, faussées, corrections : {s:?}");
    assert!(s[..5].iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On quitte la route à pied, on s'y perd, on y trouve des endroits et des morts, et l'on ressort ailleurs.
#[test]
fn on_quitte_les_routes() {
    let ici = |b: &Bulle| { let c = b.corps_de(b.moi).unwrap(); (c.x / CASE, c.y / CASE) };
    let fils = ensemble(1..=120, |g| {
        let mut n = [0; 8];
        let mut b = Bulle::new(monde(g, 80), 5 + g as usize % 10);
        let (moi, depart) = (b.moi, b.lieu);
        // Le même mort sous tous les arbres d'alentour : un jour ou l'autre, on marche dessus.
        let v = (0..b.w.personnes.len()).find(|&p| b.w.personnes[p].evt_mort.is_some()).unwrap();
        b.w.payer(Bourse::Lieu(depart), Bourse::Cache(v), 9);
        let (px, py) = chronique::sim::sauvage::pan(b.w.lieux[depart].x, b.w.lieux[depart].y);
        if g % 3 == 0 { for i in -9..=9 { for j in -9..=9 { let e = b.w.personnes[v].evt_mort.unwrap(); b.w.perdus.push(Perdu { qui: v, ou: (px + i, py + j), evt: e, trouve: None }); } } }
        let d = [(1, 0), (0, 1), (-1, 0), (0, -1)][g as usize % 4];
        let mut pans = 0;
        let mut scene = 0;
        let mut but = None;
        for t in 0..JOUR * 5 {
            if !b.w.vivant(moi) || b.captif.is_some() { break; }
            // Au bout de quatre pans, on s'arrête là pour la nuit.
            if g % 4 == 1 && pans == 4 { break; }
            if b.scene != scene {
                scene = b.scene;
                but = None;
                match b.hors {
                    Some(h) => {
                        pans += 1;
                        n[0] = n[0].max(pans);
                        n[1] |= h.perdu as i32;
                        assert!(b.w.sans_chemin(h.ou) && b.plan.sorties.len() == 2 && b.route.is_some(), "graine {g}");
                        for c in &b.curiosites { let (x, y) = (c.x / CASE, c.y / CASE); assert!(b.plan.chemin(ici(&b), (x, y)).is_some(), "graine {g} : hors d'atteinte"); }
                        but = b.curiosites.last().map(|c| (c.x, c.y));
                        // Le même pan, vu deux fois, est le même.
                        assert_eq!(chronique::bulle::plan::Plan::sauvage(&b.w, h.ou, b.route.unwrap().0, b.route.unwrap().1).curieux, b.plan.curieux);
                    }
                    None if pans > 0 && pans < 3 && g % 2 == 0 => { if b.route.is_none() && b.lieu != depart { n[3] = 1; } }
                    None if pans > 0 => { if b.route.is_some() { n[2] = 1; } else { n[3] = (b.lieu != depart) as i32; } break; }
                    None => {}
                }
            }
            if t % 40 == 0 {
                if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                else if let Some(c) = b.comptoir.clone() {
                    let i = c.choix.iter().position(|c| ["ramener", "fouiller", "boire", "main sur", "la ramener"].iter().any(|m| c.mots.contains(m)));
                    if let Some(i) = i { if c.choix[i].mots.contains("nom") { n[4] = 1; } else { n[5] = 1; } }
                    b.ordonner(i.map_or(Ordre::Arreter, Ordre::Choisir));
                    but = None;
                } else if let Some((x, y)) = but { b.ordonner(Ordre::Aller(x, y)); if t % 4000 == 3960 { but = None; } }
                else {
                    let (x, y) = ici(&b);
                    // Le bord d'en face, tout droit.
                    let c = match d { (1, 0) => (COTE - 1, y), (-1, 0) => (0, y), (0, 1) => (x, COTE - 1), _ => (x, 0) };
                    b.ordonner(Ordre::Aller(c.0 * CASE + 50, c.1 * CASE + 50));
                }
            }
            b.tic();
        }
        n[6] = b.w.trouvailles.iter().any(|t| t.par == moi) as i32;
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        // Une toile, un feu, une nuit ; et un arbre pour savoir où l'on est.
        if b.hors.is_some() && b.w.vivant(moi) && b.menace().is_none() {
            b.ordonner(Ordre::Batir);
            if let Some(i) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|c| c.mots.contains("toile"))) { b.ordonner(Ordre::Choisir(i)); n[7] = b.plan.premier(Usage::Camp).is_some() as i32; }
        }
        n
    });
    let mut s = [0; 8];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..8 { s[i] += n[i]; } }
    eprintln!("pans, perdu, route, village, mort ramené, endroit, trouvé, toile : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On coupe une route : ce qu'elle portait est à nous, et manque ailleurs. Une forge sans fer ne vend pas d'épée.
#[test]
fn on_coupe_une_route() {
    let (mut pris, mut forges, mut manques) = (0, 0, 0);
    for g in 1..=24 {
        let mut b = Bulle::new(monde(g, 40), peuple(&monde(g, 40)));
        let (moi, l) = (b.moi, b.lieu);
        enrichir(&mut b.w, moi, 200);
        b.w.lieux[l].matiere.reserves[Denree::Fer as usize] = 0;
        let porte = batiment(&b, Usage::Forge);
        b.ordonner(Ordre::Entrer(porte));
        for _ in 0..3000 { b.tic(); if b.comptoir.is_some() { break; } }
        if let Some(c) = b.comptoir.as_ref().filter(|c| c.titre.starts_with("La forge")) {
            assert!(c.choix.iter().all(|k| !k.mots.contains("épée")), "graine {g} : une épée sans fer");
            assert!(c.choix.iter().any(|k| k.mots.contains("gourdin")), "graine {g} : le bois ne manque pas");
            forges += 1;
        }
        // Un seul barrage à la fois, sur une seule route, et tout ce qui s'y arrête a quitté un village.
        let v = b.w.lieux[l].voisins[0];
        b.w.barrage = Some(Barrage { par: moi, entre: (l.min(v), l.max(v)), evt: b.w.evts.len() - 1, jusque: b.w.date + 6, pris: [0; 5] });
        assert_eq!(b.w.route_coupee(l, v).map(|c| c.1), Some(0));
        // Quand les remises restent vides sept mois, ce qui manque manque à cause du tronc. Une route après l'autre.
        for z in b.w.lieux[l].voisins.clone() {
            let mut w = monde(g, 40);
            let tronc = w.evts.len() - 1;
            // Personne ne vient l'enlever avant la fin, et rien ne manquait avant lui.
            w.penuries.clear();
            for x in &mut w.lieux { x.matiere.vides = [0; 5]; }
            for _ in 0..8 { w.barrage = Some(Barrage { par: w.vivants[0], entre: (l.min(z), l.max(z)), evt: tronc, jusque: w.date + 9, pris: [0; 5] }); for x in [l, z] { w.lieux[x].matiere.reserves = [0; 5]; } w.avancer(1); }
            manques += w.evts.iter().filter(|e| e.titre.starts_with("Plus de ") && e.causes.contains(&tronc)).count();
        }
        b.w.avancer(5);
        pris += b.w.barrage.as_ref().map_or(0, |k| k.pris.iter().sum::<i64>());
        b.w.avancer(3);
        assert!(b.w.barrage.as_ref().is_none_or(|k| k.par != moi), "graine {g} : un barrage ne dure pas toujours");
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
    }
    // Par le vrai chemin : une route, un compagnon, une tente, un tronc.
    let mut charges = 0;
    for g in 1..=12 {
        let mut b = Bulle::new(monde(g, 40), peuple(&monde(g, 40)));
        let moi = b.moi;
        b.w.personnes[moi].manteau = true;
        let c = b.plan.sorties[0].1;
        b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE));
        for _ in 0..4000 { b.tic(); if b.route.is_some() { break; } }
        let Some((a, z)) = b.route else { continue };
        b.ordonner(Ordre::Batir);
        let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|k| k.mots.contains("tente"))) else { continue };
        b.ordonner(Ordre::Choisir(k));
        if !commander(&mut b, Usage::Camp, "dormir") { continue; }
        let Some(ami) = b.w.par_lieu[a].iter().copied().find(|&p| b.w.adulte(p) && p != moi && b.w.personnes[p].maison.is_none()) else { continue };
        b.bande.push(ami);
        if !commander(&mut b, Usage::Camp, "arrêter toutes les charrettes") { continue; }
        assert!(b.w.barrage.as_ref().is_some_and(|k| k.par == moi) && b.w.route_coupee(a, z).is_some() && b.w.prix_de_sa_tete(moi) > 0, "graine {g}");
        b.w.barrage.as_mut().unwrap().pris = [0, 25, 0, 10, 0];
        if commander(&mut b, Usage::Camp, "prendre ce que vous avez arrêté") { assert_eq!((b.commerce.charge(), b.w.barrage.as_ref().unwrap().pris), (3, [0, 5, 0, 0, 0]), "graine {g}"); charges += 1; }
    }
    eprintln!("{pris} dixièmes de ballot arrêtés, {forges} forges vues, {charges} fois chargés, {manques} pénuries");
    assert!(pris > 0 && forges >= 3 && charges >= 2 && manques > 0, "{manques} pénuries");
}

/// Un seigneur change son pays : un champ de plus, des ronces en moins, des murs, un pont. On le voit sur le plan, et tout reste ouvert.
#[test]
fn on_change_le_pays() {
    let fils = ensemble(1..=12, |g| {
        let w = monde(g, 40);
        // Un tiers du temps, au bord du fleuve : il faut de l'eau pour un pont.
        let l = if g % 3 == 0 { w.fleuve.iter().copied().find(|&l| w.lieux[l].hameau.is_none() && w.lieux[l].visage.pont.is_none()).unwrap_or(peuple(&w)) } else { peuple(&w) };
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let e = b.w.evts.len() - 1;
        b.w.lieux[l].tenure = Some(Tenure::new(moi, e, 17));
        donner(&mut b.w, moi, 400);
        let mut n = [0usize; 5];
        for t in 0..JOUR / 2 {
            if !b.w.vivant(moi) || b.lieu != l || b.route.is_some() { break; }
            if t % 40 == 0 {
                let avant = b.w.lieux[l].visage.clone();
                let neuf = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|x| ["changer le pays", "abattre un bois", "arracher les ronces", "commencer des murs", "pont de pierre"].iter().any(|m| x.mots.contains(m))));
                match neuf { Some(i) => b.ordonner(Ordre::Choisir(i)), None => b.ordonner(Ordre::Batir) }
                let v = b.w.lieux[l].visage.clone();
                n[0] += (v.defriches.len() > avant.defriches.len()) as usize;
                n[1] += (v.ronces.len() < avant.ronces.len()) as usize;
                n[2] += (v.murs.is_some() && avant.murs.is_none()) as usize;
                n[3] += (v.pont.is_some() && avant.pont.is_none()) as usize;
                assert!(b.plan.ouvert(), "graine {g}");
                if n[0] == 1 && n[1] == 0 && v.ronces.is_empty() { b.w.lieux[l].visage.ronces.push(e); }
            }
            b.tic();
        }
        // Vingt-cinq ans ailleurs, puis on revient.
        if b.w.vivant(moi) && b.lieu == l && b.route.is_none() {
            let d = b.w.date;
            b.w.avancer(25 * 12);
            n[4] += !b.w.change_depuis(l, d).is_empty() as usize;
        }
        n
    });
    let mut s = [0; 5];
    for v in fils { for i in 0..5 { s[i] += v[i]; } }
    eprintln!("bois abattus, ronces arrachées, murs, ponts, changements en vingt-cinq ans : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un village a l'air habité : en plein jour il y a du monde dehors, du marché certains matins, et l'on se tient près des autres.
#[test]
fn le_village_vit_dehors() {
    let fils = ensemble(1..=8, |g| {
        let w = Depart::monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (mut n, mut vus) = ([0; 2], std::collections::BTreeSet::new());
        for _ in 0..JOUR * 6 {
            b.tic();
            if b.lieu != l || b.route.is_some() || b.captif.is_some() { break; }
            let h = b.heure().0;
            if !b.tic.is_multiple_of(JOUR / 48) || !(8..17).contains(&h) { continue; }
            let dehors: Vec<Pid> = b.corps.iter().filter(|c| c.dedans.is_none() && c.qui != b.moi).map(|c| c.qui).collect();
            n = [n[0] + dehors.len(), n[1] + 1];
            for q in dehors {
                let f = b.fiche(q);
                for (k, mot) in ["Fait le marché", "Tire de l'eau", "Fend du bois", "Joue"].iter().enumerate() { if f.iter().any(|x| x == mot) { vus.insert(k); assert!(k != 0 || b.jour_de_marche(), "graine {g} : un marché sans jour de marché"); } }
            }
        }
        (n, vus)
    });
    let (mut n, mut vus) = ([0; 2], std::collections::BTreeSet::new());
    for (m, v) in fils { n = [n[0] + m[0], n[1] + m[1]]; vus.extend(v); }
    assert!(n[0] > 12 * n[1], "gens dehors, en {} relevés : {}", n[1], n[0]);
    assert_eq!(vus.len(), 4, "marché, puits, bois, jeux : {vus:?}");
}

/// On arrive avant la nouvelle, et on la dit. Ou bien c'est elle qui arrive la première.
#[test]
fn on_porte_les_nouvelles() {
    let fils = ensemble(1..=8, |g| {
        let w = monde(g, 50);
        let l = peuple(&w);
        let Some(e) = (0..w.evts.len()).rev().take_while(|&e| w.date - w.evts[e].date < 20).find(|&e| w.evts[e].lieu != l && sim::nouvelles_publiques(w.evts[e].genre) && w.evts[e].poids >= 14) else { return [0; 3] };
        let jouer = |mots: Option<&str>| {
            let mut b = Bulle::new(w.clone(), l);
            let (moi, date) = (b.moi, b.w.date);
            b.w.nouvelles = vec![Nouvelle { evt: e, recues: Default::default(), aidee: false }];
            let Some(mots) = mots else {
                b.w.nouvelles[0].recues.insert(l, Recue { date, de: b.w.evts[e].lieu, dite: Dite::Vraie, par: None, fausse: false });
                for _ in 0..JOUR { b.tic(); }
                return b.journal.iter().any(|j| j.1.starts_with("On raconte, ")) as i32;
            };
            b.w.evts[e].acteurs.push((Role::Evoque, moi));
            b.w.personnes[moi].traits.armes = 95;
            if !commander(&mut b, Usage::Taverne, mots) { return 0; }
            let r = b.w.nouvelles[0].recues[&l];
            assert_eq!((r.par, r.dite), if mots.contains("du tien") { (Some(moi), Dite::Enflee) } else { (None, Dite::Vraie) }, "graine {g}");
            assert_eq!(b.faim(moi), 0, "graine {g} : on nourrit qui raconte");
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
            1
        };
        [jouer(None), jouer(Some("raconter la nouvelle")), jouer(Some("en y mettant du tien"))]
    });
    let s: [i32; 3] = std::array::from_fn(|k| fils.iter().map(|n| n[k]).sum());
    eprintln!("apprises, dites, brodées : {s:?}");
    assert!(s.iter().all(|&n| n >= 5));
}
