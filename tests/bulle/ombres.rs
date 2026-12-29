//! Ce qui se fait la nuit, et ce que la justice en dit.

use super::*;

/// Détrousser, forcer des portes, se cacher : on en vit, mais on finit par avoir un prix, et par rencontrer ceux qui le lisent.
#[test]
fn on_passe_hors_la_loi() {
    let fils = ensemble(1..=36, |g| {
        let jouer = || {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            let debut = b.w.evts.len();
            let (mut n, mut maisons) = ([0i64; 12], 0usize);
            for t in 0..JOUR * 40 {
                let moi = b.moi;
                if !b.w.vivant(moi) { b.ordonner(Ordre::Renaitre); n[11] += 1; }
                else if t % 60 == 0 && b.captif.is_some() { if let Some(k) = b.comptoir.clone().and_then(|c| c.choix.iter().position(|k| k.mots.contains(if t % 7 == 0 { "évader" } else { "purger" }) || k.mots.contains("travailler et") || k.mots.contains("et filer, seul"))) { b.ordonner(Ordre::Choisir(k)); } }
                else if t % 60 == 0 && !b.a_terre(moi) {
                    let c = b.corps_de(moi).unwrap().clone();
                    let (h, au_camp) = (b.heure().0, b.route.is_some() && b.plan.batiments.iter().any(|x| x.usage == Usage::Camp));
                    n[5] = n[5].max(b.w.prix_de_sa_tete(moi));
                    n[6] = n[6].max(b.bande.len() as i64);
                    n[7] = n[7].max(b.w.personnes[moi].cache());
                    if c.en_combat() || c.occupe() {}
                    else if c.sante.saigne > 0 { b.ordonner(Ordre::Panser(moi)); }
                    else if let Some(q) = b.menace() { b.ordonner(Ordre::Attaquer(q)); }
                    else if let Some(c) = b.comptoir.clone() {
                        let mots: &[&str] = if b.faim(moi) > 0 { &["chasser", "manger", "vider", "forcer"] } else if t / 60 % 5 == 0 { &["à couvert", "terrés"] } else { &["à couvert", "faire venir", "enterrer ton or", "vider", "forcer la porte", "terrés"] };
                        let k = mots.iter().find_map(|m| c.choix.iter().position(|k| k.prix <= b.w.personnes[moi].or() && !(m == &"enterrer ton or" && k.mots.starts_with("dé")) && k.mots.contains(m)));
                        if let Some(k) = k { let m = &c.choix[k].mots; n[4] += m.contains("faire venir") as i64; n[8] += m.contains("terrés") as i64; }
                        b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                    }
                    else if b.route.is_some() {
                        let proie = b.corps.iter().filter(|k| k.dedans.is_none() && k.sante.sonne == 0 && b.w.adulte(k.qui) && k.qui != moi && !b.bande.contains(&k.qui) && k.fait == Fait::Part).map(|k| k.qui).next();
                        if let Some(q) = proie { b.ordonner(Ordre::Detrousser(q)); }
                        else if b.camp.is_none() { b.ordonner(Ordre::Batir); }
                        else if au_camp && t % 3600 < 1800 { let v = batiment(&b, Usage::Camp); b.ordonner(Ordre::Entrer(v)); }
                        else { let v = b.route.unwrap().1; let s = b.plan.sorties.iter().find(|s| s.0 == v).unwrap().1; b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                    }
                    else if b.faim(moi) > 0 && t % 600 == 0 && h >= 6 { let v = batiment(&b, Usage::Taverne); b.ordonner(Ordre::Entrer(v)); }
                    else if !(5..22).contains(&h) { if t % 600 == 0 { maisons += 1; let v = maisons % b.plan.batiments.len(); b.ordonner(Ordre::Entrer(v)); } }
                    else if t % 600 == 0 && (12..15).contains(&h) { let s = b.plan.sorties[(t / JOUR) as usize % b.plan.sorties.len()].1; b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                }
                b.tic();
                if t % 40 == 0 { for c in &b.corps { assert!(b.plan.sol((c.x.div_euclid(CASE), c.y.div_euclid(CASE))).passe(), "graine {g} : {} est dans un mur", b.w.nom(c.qui)); } }
            }
            let w = &b.w;
            assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : l'or");
            for (i, e) in w.evts.iter().enumerate().skip(debut) {
                assert!(e.causes.iter().all(|&c| c < i) && !e.texte.contains('<'), "graine {g} : {}", e.texte);
                let a = |x: &str| e.titre.contains(x) as i64;
                n[0] += a("détrousse"); n[1] += a("Un vol "); n[2] += a("mise à prix"); n[3] += a("veut la tête"); n[9] += a("livre "); n[10] += a("a payé sa dette");
            }
            (n, b.empreinte())
        };
        let a = jouer();
        if g < 3 { assert_eq!(a, jouer(), "mêmes ordres, mêmes crimes"); }
        a.0
    });
    let mut s = [0; 12];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..12 { s[i] += n[i]; } }
    eprintln!("détroussés, vols, mises à prix, chasseurs, ralliés, prix max, bande, caché, terrés, livrés, soldés, morts : {s:?}");
    assert!(s[0] > 10 && s[1] > 10 && s[2] > 3 && s[3] > 3 && s[4] > 0 && s[7] > 0 && s[9] > 0 && s[10] > 0);
}

/// On entre, on voit qui est là, on s'y bat entre les tables. Une maison fermée le reste, à moins de forcer.
#[test]
fn on_passe_la_porte() {
    let (mut vus, mut coups, mut forcees, mut surpris) = (0, 0, 0, 0);
    for g in 1..=16 {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        b.w.personnes[moi].traits.armes = 90;
        let ici = |b: &Bulle, q: Pid| b.corps_de(q).and_then(|c| b.plan.dans((c.x.div_euclid(CASE), c.y.div_euclid(CASE))));
        // De jour, chez quelqu'un : la porte reste close.
        let m = (0..b.plan.batiments.len()).find(|&k| b.plan.batiments[k].usage == Usage::Logis && !b.a_vendre(k)).unwrap();
        let c = b.plan.batiments[m].piece.as_ref().unwrap().places[0];
        b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE));
        for _ in 0..1500 { b.tic(); assert!(ici(&b, moi) != Some(m), "graine {g} : on entre sans frapper"); }
        // Le soir, à la taverne.
        while b.heure().0 != 19 { b.tic(); }
        if b.route.is_some() || b.captif.is_some() || !b.w.vivant(moi) { continue; }
        let v = batiment(&b, Usage::Taverne);
        b.ordonner(Ordre::Entrer(v));
        for _ in 0..1500 { b.tic(); if b.comptoir.is_some() { break; } }
        if ici(&b, moi) != Some(v) { continue; }
        assert!(b.pieces == [v] && b.corps.iter().all(|c| c.dedans != Some(v)), "graine {g} : quelqu'un se cache dans la pièce où l'on est");
        let gens: Vec<Pid> = b.corps.iter().filter(|c| c.qui != moi && ici(&b, c.qui) == Some(v)).map(|c| c.qui).collect();
        vus += gens.len();
        if g % 2 == 0 {
            if let Some(&q) = gens.iter().find(|&&q| b.w.adulte(q)) {
                b.ordonner(Ordre::Attaquer(q));
                for _ in 0..400 { b.tic(); if b.corps_de(q).is_some_and(|c| c.touche > 0) { coups += (ici(&b, moi) == Some(v)) as u32; break; } }
            }
            continue;
        }
        // Puis on sort : la pièce se referme derrière nous.
        let p = b.plan.batiments[v].porte;
        b.ordonner(Ordre::Aller(p.0 * CASE, p.1 * CASE));
        // On a pu nous retenir au passage : on insiste.
        for t in 0..6000 { if b.pieces.is_empty() { break; } if t % 300 == 299 { b.ordonner(Ordre::Arreter); b.ordonner(Ordre::Aller(p.0 * CASE, p.1 * CASE)); } b.tic(); }
        assert!(b.pieces.is_empty(), "graine {g} : {:?}", b.journal.iter().rev().take(4).collect::<Vec<_>>());
        while b.heure().0 != 23 { b.tic(); }
        b.ordonner(Ordre::Entrer(m));
        for _ in 0..2500 {
            b.tic();
            let k = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|k| k.mots.contains("forcer") || k.mots.contains("vider")));
            if let Some(k) = k { b.ordonner(Ordre::Choisir(k)); }
        }
        forcees += b.journal.iter().any(|j| j.1.starts_with("La porte cède")) as u32;
        surpris += b.journal.iter().any(|j| j.1.contains("Au voleur")) as u32;
    }
    eprintln!("gens vus à la taverne {vus}, coups échangés {coups}, portes forcées {forcees}, surpris {surpris}");
    assert!(vus > 8 && coups > 0 && forcees > 0);
}

/// Verser, attendre, arranger un corps, accuser un autre, mentir : tout cela sans un combat.
#[test]
fn on_tue_sans_se_battre() {
    let fils = ensemble(1..=36u64, |g| {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        // Quelqu'un, ici, vend de tout.
        if g % 4 == 1 { let q = b.corps.iter().map(|c| c.qui).find(|&q| q != b.moi && b.w.adulte(q)).unwrap(); let t = &mut b.w.personnes[q].traits; (t.ruse, t.honneur) = (70, 30); }
        let debut = b.w.evts.len();
        let mut n = [0i64; 12];
        for t in 0..JOUR * 12 {
            let moi = b.moi;
            if !b.w.vivant(moi) { break; }
            if t % 60 == 0 && !captif(&mut b) && !b.a_terre(moi) && !b.corps_de(moi).unwrap().en_combat() && !b.corps_de(moi).unwrap().occupe() {
                if b.w.personnes[moi].or() < 30 { let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap(); b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), 40); }
                b.w.personnes[moi].traits.ruse = 75;
                if g % 4 != 1 && b.fioles == 0 { b.fioles = 1; }
                let nuit = !(5..22).contains(&b.heure().0);
                let mort = b.depouilles.iter().map(|d| d.qui).find(|&q| b.w.mysteres.iter().any(|m| m.victime == q && m.tueur == moi && !m.brouille && !m.accident));
                if let Some(c) = b.comptoir.clone() {
                    let mots: &[&str] = if c.titre == "La taverne" { &["manger"] } else if g % 2 == 0 { &["arranger", "vider ta fiole", "fiole", "mentir", "forcer"] } else { &["accuse", "vider ta fiole", "petite fiole", "mentir", "forcer"] };
                    let k = mots.iter().find_map(|m| c.choix.iter().position(|k| k.mots.contains(m)));
                    // Un nom, quand on nous en demande un.
                    let k = k.or_else(|| c.mots.contains("« Qui ? »").then_some(0));
                    if let Some(k) = k { let m = &c.choix[k].mots; n[8] += m.contains("petite fiole") as i64; n[0] += m.contains("vider ta fiole") as i64; }
                    assert!(c.choix.len() <= 9, "trop de choix : {:?}", c.choix.iter().map(|k| &k.mots).collect::<Vec<_>>());
                    b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                }
                else if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                else if let Some(q) = mort { b.ordonner(Ordre::Fouiller(q)); }
                else if g % 4 == 1 && t > JOUR * 2 && (18..23).contains(&b.heure().0) && t % 300 == 0 {
                    let q = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.adulte(c.qui)).map(|c| c.qui).nth((t / 300 % 3) as usize);
                    if let Some(q) = q { b.ordonner(Ordre::Attaquer(q)); }
                }
                else if nuit && b.route.is_none() && t % 600 == 0 { let v = (t / 600) as usize % b.plan.batiments.len(); if b.plan.batiments[v].usage == Usage::Logis { b.ordonner(Ordre::Entrer(v)); } }
                else if !nuit && t % 300 == 0 {
                    let v = batiment(&b, Usage::Taverne);
                    let dedans = b.pieces.contains(&v);
                    let gens: Vec<Pid> = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && c.fait != Fait::Dort).map(|c| c.qui).filter(|&q| b.w.adulte(q)).collect();
                    if (17..22).contains(&b.heure().0) && !dedans { b.ordonner(Ordre::Entrer(v)); }
                    else if !gens.is_empty() { let q = gens[(t / 300) as usize % gens.len()]; b.ordonner(Ordre::Parler(q)); }
                }
            }
            b.tic();
        }
        let w = &b.w;
        assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : l'or");
        let moi = b.vies[0].qui;
        for (i, e) in w.evts.iter().enumerate().skip(debut) {
            assert!(e.causes.iter().all(|&c| c < i) && !e.texte.contains('<'), "graine {g} : {}", e.texte);
            if !e.acteurs.iter().any(|a| a.1 == moi) { continue; }
            let mien = e.acteurs[0].1 == moi;
            let a = |x: &str| (mien && e.titre.contains(x)) as i64;
            n[1] += (mien && e.genre == Genre::Meurtre) as i64; n[2] += a("L'accident"); n[3] += a("fait accuser"); n[4] += a(" ment à "); n[5] += a("échappe à la mort");
            n[6] += (!mien && e.titre.contains("On vient chercher")) as i64;
            n[7] += (!mien && e.titre.contains("échappe à la mort")) as i64;
            n[9] += (!mien && e.titre.contains(" soupçonne ")) as i64;
        }
        n[10] = w.mysteres.iter().filter(|m| m.tueur == moi && m.accident).count() as i64;
        n[11] = b.journal.iter().filter(|j| j.1.contains("rien vu venir")).count() as i64;
        n
    });
    let mut s = [0; 12];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..12 { s[i] += n[i]; } }
    eprintln!("verres, morts, accidents, accusés, mensonges, ratés, justice, soupe, fioles achetées, soupçons, crus, par surprise : {s:?}");
    for k in [0, 1, 2, 3, 4, 5, 8, 9, 10, 11] { assert!(s[k] > 0, "rien pour la colonne {k}"); }
}

/// Accusé ou témoin : on achète des silences, on ment au juge, on se bat pour sa tête, et parfois l'aube se lève.
#[test]
fn on_passe_en_justice() {
    let fils = ensemble(1..=32u64, |g| {
        let w = monde(g, 40);
        // Un siège de maison, avec son maître et son manoir.
        let l = (0..w.maisons.len()).filter(|&m| w.active(m) && w.decideur(m).is_some_and(|d| w.personnes[d].lieu == w.maisons[m].siege)).map(|m| w.maisons[m].siege).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        let (debut, moi) = (b.w.evts.len(), b.moi);
        enrichir(&mut b.w, moi, 80);
        b.w.personnes[moi].traits.armes = 90;
        let mut n = [0i64; 14];
        let mut tue = 0;
        for t in 0..JOUR * 10 {
            if !b.w.vivant(moi) { break; }
            if t % 50 == 0 && !b.a_terre(moi) {
                // Un seul meurtre, et l'on attend la suite.
                let c = b.corps_de(moi).unwrap().clone();
                if let Some(k) = b.comptoir.clone() {
                    let a = |m: &str| k.choix.iter().position(|x| x.mots.contains(m) && x.prix <= b.w.personnes[moi].or());
                    let defense = [a("tout nier"), a("avouer"), a("bourse au juge"), a("dire que c'était").or(a("tout nier")), a("le fer décide").or(a("tout nier"))][(g % 5) as usize];
                    let x = a("comparaître").or(a("être jugé")).or(defense).or(a("son silence")).or(a("faire peur")).or(a("parler pour toi"))
                        .or(if g % 2 == 0 { a("parler au juge pour") } else { a("parler contre") }).or(a("la vie")).or(if b.captif.is_some() { a("évader").or(Some(0)) } else { None });
                    if let Some(x) = x { let m = &k.choix[x].mots; for (i, y) in ["comparaître", "être jugé", "silence", "parler pour toi", "parler au juge pour", "parler contre", "le fer décide"].iter().enumerate() { n[i] += m.contains(y) as i64; } }
                    b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir));
                }
                else if b.captif.is_some() || c.en_combat() || c.occupe() {}
                else if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                else if tue == 0 && t > 500 {
                    // Quelqu'un ici pleure un mort, et croit que c'était nous.
                    tue = 1;
                    let (date, e) = (b.w.date, b.w.evts.len() - 1);
                    let deuil = b.w.par_lieu[l].iter().copied().filter(|&p| p != moi && b.w.adulte(p)).find_map(|p| b.w.personnes[p].pere.filter(|&v| b.w.personnes[v].mort.is_some() && !b.w.suspects.contains_key(&v)).map(|v| (p, v)));
                    let Some((p, v)) = deuil else { continue };
                    let c = b.w.rumeurs.len();
                    let sujet = Sujet::Meurtre { tueur: moi, victime: v };
                    b.w.rumeurs.push(Rumeur { sujet, vraie: false, evt: e, date, auteur: None, origine: "un test".into(), eventee: false });
                    b.w.idx_rumeurs.insert(sujet, c);
                    for q in b.w.par_lieu[l].clone().into_iter().filter(|q| q % 3 == 0 && *q != moi) { b.w.personnes[q].croyances.insert(c, Croyance { source: None, date }); }
                    // D'autres nous doivent quelque chose.
                    for q in b.w.par_lieu[l].clone().into_iter().filter(|q| q % 3 == 1 && *q != moi) { b.w.personnes[q].souvenirs.push(Souvenir { cible: moi, poids: 45, evt: e, date, herite_de: None, motif: "un coup de main".into() }); }
                    b.w.audiences.push(Audience { accuse: moi, plaignant: p, rumeur: Some(c), severite: 22, pourquoi: "pour meurtre", evt: e, lieu: l, quand: date + 2, poids: 0, tus: vec![], appuis: vec![] });
                    b.w.visites.push(Visite { qui: p, affaire: Affaire::Citer, evt: e });
                }
                else if b.lieu == l && b.route.is_none() && t % 300 == 0 && (9..18).contains(&b.heure().0) {
                    if t % 1500 == 0 { let v = batiment(&b, Usage::Manoir); b.ordonner(Ordre::Entrer(v)); }
                    else { let v: Vec<Pid> = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.adulte(c.qui)).map(|c| c.qui).collect(); if !v.is_empty() { b.ordonner(Ordre::Parler(v[(t / 300) as usize % v.len()])); } }
                }
            }
            b.tic();
        }
        let w = &b.w;
        assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : l'or");
        for (i, e) in w.evts.iter().enumerate().skip(debut) {
            assert!(e.causes.iter().all(|&c| c < i) && !e.texte.contains('<'), "graine {g} : {}", e.texte);
            if !e.acteurs.iter().any(|a| a.1 == moi) { continue; }
            let a = |x: &str| e.titre.contains(x) as i64;
            n[7] += a(" gracié"); n[8] += a(" à mort"); n[9] += a(" chassé"); n[10] += a("Exécution "); n[11] += a("refuse de comparaître"); n[12] += a("convoque");
        }
        n[13] = b.journal.iter().filter(|j| j.1.contains("Tu n'as plus le droit d'être ici")).count() as i64;
        n
    });
    let mut s = [0; 14];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..14 { s[i] += n[i]; } }
    eprintln!("comparutions, jugé au cachot, silences, demandes, pour, contre, fer, grâces, à mort, exils, exécutés, défauts, convocations, reconnus : {s:?}");
    for k in [0, 2, 3, 6, 7, 8, 9, 10, 12, 13] { assert!(s[k] > 0, "rien pour la colonne {k}"); }
}

/// Changer de peau : le faux nom porte les crimes, les vengeurs se trompent, et quelqu'un finit par savoir.
#[test]
fn on_se_fait_passer_pour_un_autre() {
    let fils = ensemble(1..=36, |g| {
        let w = monde(g, 60);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (moi, m) = (b.moi, b.w.lieux[l].proprietaire);
        let mut n = [0i64; 14];
        enrichir(&mut b.w, moi, 60);
        // On achète l'habit, puis on le met.
        for t in 0..JOUR / 2 {
            if b.malle.len() == 2 { break; }
            if t % 40 == 0 { match b.comptoir.clone() {
                Some(k) => { let a = |m: &str| k.choix.iter().position(|x| x.mots.contains(m)); b.ordonner(a("habit de pèlerin").or(a("faire coudre")).or(a("fond de l'échoppe")).map_or(Ordre::Arreter, Ordre::Choisir)); }
                None => { let v = batiment(&b, Usage::Atelier); b.ordonner(Ordre::Entrer(v)); }
            } }
            b.tic();
        }
        n[0] = b.malle.contains(&Tenue::Pelerin) as i64; n[1] = b.malle.contains(&Tenue::Couleurs(m)) as i64;
        if !b.w.vivant(moi) || b.captif.is_some() || b.malle.len() < 2 { return n; }
        // Un pour deux : le pèlerin, ou les couleurs du seigneur d'ici.
        let voulu = if g % 2 == 0 { "pèlerin" } else { "couleurs" };
        for t in 0..JOUR { if b.w.masque_de(moi).is_some() { break; }
            if t % 40 == 0 { match b.comptoir.clone() { Some(k) => { let x = k.choix.iter().position(|x| x.mots.contains(voulu)); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); } None => b.ordonner(Ordre::SeVetir) } } b.tic(); }
        let Some(k) = b.w.masque_de(moi).cloned() else { return n };
        n[2] = 1; n[3] = (!k.connu.is_empty()) as i64;
        assert!(b.fiche(moi).iter().any(|x| x.contains(&k.nom)) && b.w.nom(moi) != k.nom);
        // Un crime : la tête du faux nom, pas la nôtre.
        let avant = b.w.prix_de_sa_tete(moi);
        for t in 0..JOUR {
            if b.w.masque_de(moi).is_none_or(|k| k.somme > 0) || !b.w.vivant(moi) || b.captif.is_some() { break; }
            if t % 60 == 0 && !b.a_terre(moi) { let q = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.adulte(c.qui) && b.w.dupe(c.qui, moi)).map(|c| c.qui).next(); if let Some(q) = q { b.ordonner(Ordre::Detrousser(q)); } }
            b.tic();
        }
        if let Some(k) = b.w.masque_de(moi) { n[4] = (k.somme > 0) as i64; n[5] = (!k.dettes.is_empty()) as i64; if k.somme > 0 { assert_eq!(b.w.prix_de_sa_tete(moi), avant, "graine {g} : le vrai nom paie"); } }
        // Des vengeurs viennent, et des gens d'ici se souviennent de nous.
        let e = b.w.evts.len() - 1;
        let gens: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&q| q != moi && b.w.adulte(q) && !b.w.a_l_ecart(q)).collect();
        for (k, &q) in gens.iter().enumerate() {
            let date = b.w.date;
            if k < 2 { b.w.visites.push(Visite { qui: q, affaire: Affaire::Venger, evt: e }); }
            else if k % 3 == 0 { b.w.personnes[q].souvenirs.push(Souvenir { cible: moi, poids: if g % 3 == 0 { 70 } else { -70 }, evt: e, date, herite_de: None, motif: "une vieille histoire".into() }); }
        }
        let somme = b.w.masque_de(moi).map_or(0, |k| k.somme);
        for t in 0..JOUR * 3 {
            if !b.w.vivant(moi) || b.captif.is_some() || b.w.masque_de(moi).is_none() { break; }
            if t % 200 == 0 && !b.a_terre(moi) { if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                else if let Some(q) = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.dupe(c.qui, moi) && gens.contains(&c.qui)).map(|c| c.qui).nth(t as usize / 200 % 3) { b.ordonner(Ordre::Parler(q)); } }
            b.tic();
        }
        let j = |x: &str| b.journal.iter().any(|j| j.1.contains(x)) as i64;
        n[6] = j("répétant ton nom"); n[7] = j("et n'en dira rien"); n[8] = j("Ton masque tombe");
        if n[8] > 0 && somme > 0 && b.w.vivant(moi) { n[9] = (b.w.prix_de_sa_tete(moi) > avant) as i64; }
        // Quelqu'un d'autre se cache ici, et nous le savons.
        if b.w.vivant(moi) && b.captif.is_none() && b.route.is_none() { if let Some(&q) = gens.iter().find(|&&q| b.w.vivant(q) && b.w.proche(moi, q) < 2 && b.corps_de(q).is_some()) {
            let date = b.w.date;
            b.w.masques.push(Masque { qui: q, tenue: Tenue::Pelerin, nom: "Aubin Lescot".into(), evt: e, somme: 0, connu: vec![], dettes: vec![] });
            b.w.personnes[moi].souvenirs.push(Souvenir { cible: q, poids: -5, evt: e, date, herite_de: None, motif: "un visage".into() });
            n[10] = (b.fiche(q)[0].starts_with("Aubin Lescot")) as i64;
            let mot = if g % 2 == 0 { "tout haut" } else { "tu te tairas" };
            for t in 0..JOUR {
                if b.w.masques.iter().all(|m| m.qui != q || m.connu.contains(&moi)) || !b.w.vivant(moi) || b.captif.is_some() { break; }
                if t % 40 == 0 && !b.a_terre(moi) { match b.comptoir.clone() { Some(k) => { let x = k.choix.iter().position(|x| x.mots.contains(mot)); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); }
                    None if b.menace().is_some() => b.ordonner(Ordre::Payer), None => b.ordonner(Ordre::Parler(q)) } }
                b.tic();
            }
            let t = |x: &str| b.w.evts.iter().rev().take(200).any(|e| e.genre == Genre::Masque && e.titre.starts_with(&format!("{{p:{moi}}} {x}"))) as i64;
            n[11] = t("démasque"); n[12] = t("reconnaît");
        } }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        // Ôter le masque à l'écart : le faux nom s'en va avec ses crimes. Un autre jour, et sans personne autour.
        b = Bulle::new(monde(g, 60), l);
        b.w.masques.push(Masque { qui: moi, tenue: Tenue::Pelerin, nom: "Aubin Lescot".into(), evt: 0, somme: 12, connu: vec![], dettes: vec![] });
        b.corps.retain(|c| c.qui == moi);
        { if let Some(k) = b.w.masque_de(moi).cloned() { let avant = b.w.prix_de_sa_tete(moi); b.ordonner(Ordre::SeVetir);
            if b.journal.iter().any(|j| j.1.contains("n'a jamais existé")) { n[13] = 1; assert!(b.w.prix_de_sa_tete(moi) == avant || k.somme == 0); } } }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        n
    });
    let mut s = [0; 14];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..14 { s[i] += n[i]; } }
    eprintln!("habit, manteau, masqué, vu en se changeant, tête du faux nom, rancunes, vengeurs égarés, reconnu en silence, démasqué, tête reprise, faux nom lu, crié, tu, ôté : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Les chandelles, une besogne, le coffre d'un manoir, une charrette, un ami derrière une grille, et l'intendant à qui l'on dit tout.
#[test]
fn on_passe_la_seconde_porte() {
    let fils = ensemble(1..=16u64, |g| {
        let mut n = [0u32; 14];
        for mode in 0..5 {
            let mut w = monde(g, 60);
            // Une guilde au complet, qui ne prépare rien encore.
            let pret = |w: &Monde| w.guildes.iter().position(|x| x.coup.is_none() && x.gens.iter().filter(|&&p| !w.a_l_ecart(p)).count() >= 3 && !w.a_l_ecart(x.gens[0]));
            for _ in 0..1200 { if pret(&w).is_some() { break; } w.avancer(1); }
            let Some(k) = pret(&w) else { continue };
            let (evt, l, chef) = (w.guildes[k].evt, w.guildes[k].lieu, w.guildes[k].gens[0]);
            let m = w.lieux[l].proprietaire;
            let riche = (0..w.maisons.len()).filter(|&x| x != m).max_by_key(|&x| w.maisons[x].or()).unwrap();
            w.payer(Bourse::Maison(riche), Bourse::Maison(m), 90);
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            { let t = &mut b.w.personnes[moi].traits; (t.ruse, t.armes) = (90, 85); }
            b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 60);
            // Une cible, ici, qu'on n'aime pas, et une commande sur son nom.
            let cible = b.w.par_lieu[l].iter().copied().filter(|&q| q != moi && b.w.adulte(q) && !b.w.a_l_ecart(q) && b.w.guilde_de(q).is_none() && b.w.personnes[q].metier != Metier::Chevalier).min_by_key(|&q| (b.w.personnes[q].traits.armes, q));
            let Some(cible) = cible else { continue };
            let date = b.w.date;
            if mode == 0 { b.w.guildes[k].commandes.push(Commande { par: chef, cible, quoi: Besogne::Raclee, somme: 12, evt, quand: date + 99, jusqu: date + 199, prise: false }); }
            let dessein = |quoi, lieu| Casse { quoi, lieu, quand: date + 1, evt, vendu: None, attendu: false };
            let siege = b.w.maisons[m].siege;
            match mode {
                1 | 4 => b.w.guildes[k].coup = Some(dessein(Projete::Coffre, siege)),
                2 => b.w.guildes[k].coup = Some(dessein(Projete::Convoi, l)),
                3 => {
                    let p = b.w.guildes[k].gens[2];
                    let par = b.w.decideur(m).unwrap();
                    b.w.captifs.push(Captif { qui: p, par, brigands: false, mine: false, mois: 30, somme: 90, evt, lieu: siege, chez: l });
                    b.w.guildes[k].coup = Some(dessein(Projete::Ami(p), siege));
                }
                _ => {}
            }
            if mode == 4 && g % 2 == 0 { let x = b.w.guildes[k].gens[1]; b.w.guildes[k].coup.as_mut().unwrap().vendu = Some((x, evt)); }
            let debut = b.w.evts.len();
            let mut faite = false;
            for t in 0..JOUR * 5 {
                if !b.w.vivant(moi) || b.moi != moi { break; }
                if b.charrette().is_some() { n[10] = 1; }
                if b.captif.is_some() { n[13] = 1; }
                if t % 40 == 0 && !b.a_terre(moi) && !captif(&mut b) {
                    let nuit = b.journal.iter().any(|j| j.1.starts_with("Une heure du matin"));
                    if let Some(c) = b.comptoir.clone() {
                        assert!(c.choix.len() <= 9, "graine {g} : trop de choix");
                        let vu = |m: &str| c.choix.iter().position(|x| x.mots.contains(m));
                        if c.titre.starts_with("Derrière les chandelles") { n[0] = 1; }
                        let k = vu("« C'est fait. »").inspect(|_| n[3] = 1).or_else(|| vu("vider le coffre")).or_else(|| if mode == 0 { vu(" pour toi") } else { vu("être de la partie") }).or_else(|| vu("autres chandelles"));
                        b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                    }
                    else if b.exigence().is_some() { b.ordonner(Ordre::Payer); }
                    else if b.corps_de(moi).unwrap().en_combat() { }
                    else if nuit && b.route.is_none() {
                        if let Some(v) = b.plan.premier(Usage::Manoir) {
                            if t % 200 == 0 {
                                if mode == 3 { let c = b.plan.batiments[v].piece.as_ref().unwrap().cellule.unwrap().grille; let c = b.plan.praticable((c.0 + 1, c.1 + 1)).unwrap(); b.ordonner(Ordre::Aller(c.0 * CASE + 50, c.1 * CASE + 50)); } else { b.ordonner(Ordre::Ouvrir(v)); }
                            }
                        }
                    }
                    else if b.assiege() { if let Some(q) = b.corps.iter().map(|c| c.qui).find(|&q| b.camp_adverse(q) == Some(true) && !b.a_terre(q)) { b.ordonner(Ordre::Attaquer(q)); } }
                    else if b.route.is_none() && b.lieu == l && (8..20).contains(&b.heure().0) {
                        let prise = b.w.guildes.iter().flat_map(|x| &x.commandes).any(|c| c.prise);
                        if prise { n[1] = 1; }
                        if prise && !faite && b.corps_de(cible).is_some() { if b.a_terre(cible) { faite = true; n[2] = 1; } else if t % 200 == 0 { b.ordonner(Ordre::Attaquer(cible)); } }
                        else if t % 400 == 0 && b.corps_de(chef).is_some() && (mode != 0 || !prise || faite) { b.ordonner(Ordre::Parler(chef)); }
                    }
                }
                b.tic();
            }
            let vu = |m: &str| b.journal.iter().any(|j| j.1.contains(m)) as u32;
            n[4] |= vu("Une heure du matin"); n[5] |= vu("dans le coffre. On compte"); n[6] |= vu("L'arbre est tombé"); n[7] |= vu("Sous la paille, des sacs"); n[8] |= vu("trois tours. "); n[9] |= vu("Vous êtes en retard");
            n[11] |= b.w.evts[debut..].iter().any(|e| e.genre == Genre::Guilde && e.acteurs.contains(&(Role::Acteur, moi))) as u32;
            n[12] |= (b.w.prix_de_sa_tete(moi) > 0) as u32;
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe, "graine {g}");
            for (i, e) in b.w.evts.iter().enumerate().skip(debut) { assert!(e.causes.iter().all(|&c| c < i) && !e.texte.contains('<'), "graine {g} : {}", e.texte); }
        }
        n
    });
    let v: Vec<[u32; 14]> = fils;
    let s: [u32; 14] = v.iter().fold([0; 14], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("étal, besogne prise, couché, livrée, nuit, coffre, arbre, charrette prise, grille, piège, charrette vue, écrit, tête, captif : {s:?} {v:?}");
    for (k, n) in s.iter().enumerate() { assert!(*n > 0, "rien pour la colonne {k}"); }
}

/// On a payé quelqu'un pour nous coucher. Autant d'or, et l'on sait qui.
#[test]
fn on_a_paye_pour_nous() {
    let (mut coups, mut noms) = (0, 0);
    for g in 1..=10 {
        let mut w = monde(g, 60);
        for _ in 0..900 { if !w.guildes.is_empty() { break; } w.avancer(1); }
        if w.guildes.is_empty() { continue; }
        let (x, l) = (w.guildes[0].clone(), w.guildes[0].lieu);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        // La commande est écrite, et quelqu'un est déjà en route.
        let evt = b.w.evts.len() - 1;
        let e = b.w.evts.iter().rposition(|e| e.genre == Genre::Guilde && e.titre.contains(" paie pour ")).unwrap_or(evt);
        b.w.visites.push(Visite { qui: x.gens[1], affaire: Affaire::Besogne, evt: e });
        for _ in 0..JOUR * 2 {
            if !b.w.vivant(moi) { break; }
            if b.exigence().is_some() {
                coups += 1;
                if g % 2 == 0 { let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap(); b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), 30); b.ordonner(Ordre::Payer); noms += b.journal.iter().any(|j| j.1.contains("Tu ne le tiens pas de moi")) as u32; }
                break;
            }
            b.tic();
        }
    }
    eprintln!("venus : {coups}, noms : {noms}");
    assert!(coups > 0 && noms > 0);
}

/// Un mort que personne n'explique : on fouille l'herbe, on interroge, on insiste, on confronte, on donne un nom. Et quand c'est nous, on nous interroge.
#[test]
fn on_cherche_qui_a_tue() {
    let fils = ensemble(1..=40, |g| {
        let mut n = [0; 9];
        for coupable in [false, true] {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            let nous = b.w.par_lieu[l].iter().copied().filter(|&p| p != moi && b.w.adulte(p) && b.w.personnes[p].maison.is_none()).collect::<Vec<_>>();
            // Une victime que quelqu'un pleure ici, et un tueur qui avait une raison.
            let Some((v, k)) = nous.iter().flat_map(|&v| nous.iter().map(move |&k| (v, k))).find(|&(v, k)| b.w.proche(k, v) == 3 && b.w.personnes[k].traits.ruse > 38) else { continue };
            let tueur = if coupable { Some(moi) } else { nous.iter().copied().find(|&t| t != v && t != k && b.w.proche(t, v) < 2) };
            let Some(t) = tueur else { continue };
            b.w.tuer_sans_temoin(t, v);
            // Il ne sait pas mentir, et n'a pas de cran ; nous, on sait y faire.
            if !coupable { b.w.personnes[moi].traits.ruse = 99; b.w.personnes[t].traits.compassion = 99; (b.w.personnes[t].traits.ruse, b.w.personnes[t].traits.courage) = (5, 5); }
            for _ in 0..JOUR { b.tic(); }
            if !b.w.vivant(moi) || b.lieu != l || b.route.is_some() { continue; }
            if !coupable { assert!(b.traces.iter().any(|x| x.victime == v) || b.w.mysteres.iter().all(|m| m.victime != v), "graine {g} : pas de trace"); }
            let trace = b.traces.iter().find(|x| x.victime == v).copied();
            let mut dits = 0;
            for tour in 0..60 * TICS_PAR_SECONDE * 12 {
                b.tic();
                if !b.w.vivant(moi) { break; }
                // Le proche a fini par nous dire un nom, et c'est le bon.
                if let Some(x) = b.w.enquetes.iter_mut().find(|x| !coupable && x.qui == moi && x.indices.iter().all(|d| d.contre != Some(t))) { x.indices.push(Indice { de: Some(k), contre: Some(t), dit: Dit::Vu }); }
                if let Some(c) = b.comptoir.clone() {
                    let veut = |m: &str| c.choix.iter().position(|x| x.mots.contains(m));
                    if veut("rien vu").is_some() { n[7] += 1; let i = if g % 3 > 0 { veut("que c'est toi") } else { Some(c.choix.len().saturating_sub(2).min(1)) }.unwrap_or(0); n[8] += c.choix[i].mots.contains("c'est toi") as usize; b.ordonner(Ordre::Choisir(i)); continue; }
                    let ordre = ["chercher dans l'herbe", "demander comment", "en face ce qu'on", "demander ce qu'on sait", "insister"].iter().enumerate().find_map(|(k, m)| veut(m).map(|i| (k, i)));
                    if let Some(i) = veut("lui donner un nom").filter(|_| dits > 9) { n[6] += 1; b.ordonner(Ordre::Choisir(i)); continue; }
                    if let Some((k, i)) = ordre { n[k] += 1; dits += (k >= 2) as usize; b.ordonner(Ordre::Choisir(i)); continue; }
                }
                if tour % 90 == 0 {
                    if let (Some(x), true) = (trace, tour < 900 && g % 2 == 1) { b.ordonner(Ordre::Aller(x.x, x.y)); continue; }
                    // Le proche d'abord, puis chacun à son tour.
                    let gens: Vec<Pid> = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.age(c.qui) >= 12).map(|c| c.qui).collect();
                    if !gens.is_empty() { let q = if (tour / 90) % 3 == 1 && gens.contains(&k) { k } else if (tour / 90) % 3 == 2 && gens.contains(&t) { t } else { gens[(tour / 90) as usize % gens.len()] }; b.ordonner(Ordre::Parler(q)); }
                }
            }
            let carnet = b.carnet();
            assert!(!carnet.contains('{') && !carnet.contains('<'), "graine {g} : {carnet}");
            if g % 9 == 3 && !coupable { eprintln!("{carnet}"); }
            n[5] += b.w.enquetes.iter().any(|x| x.qui == moi && x.indices.iter().any(|d| d.de.is_some() && d.de == d.contre)) as usize;
        }
        n
    });
    let mut s = [0; 9];
    for v in fils { for i in 0..9 { s[i] += v[i]; } }
    eprintln!("herbe, ouvertes, en face, questions, insister, aveux, noms donnés, interrogé, avoué : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}
