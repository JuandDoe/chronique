//! Les coups, les armes, les batailles, et ceux qui nous en veulent.

use super::*;

#[test]
fn la_violence_respecte_les_lois_du_monde() {
    let fils = ensemble(1..=6, |g| {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (debut, mut cible, mut chutes) = (b.w.evts.len(), None, 0);
        for t in 0..JOUR * 8 {
            if t % 100 == 0 { querelleur(&mut b, &mut cible); }
            // Un peu d'aide, sinon il ne gagne jamais.
            if t % JOUR == 1 && b.w.vivant(b.moi) { let moi = b.moi; b.w.personnes[moi].traits.armes = 95; }
            let avant = b.a_terre(b.moi);
            b.tic();
            chutes += (!avant && b.a_terre(b.moi)) as u32;
            for c in &b.corps {
                assert!(b.plan.sol((c.x.div_euclid(CASE), c.y.div_euclid(CASE))).passe(), "{} est dans un mur", b.w.nom(c.qui));
                assert!(b.w.adulte(c.qui) || c.touche == 0, "graine {g} : {} est un enfant", b.w.nom(c.qui));
            }
        }
        let w = &b.w;
        assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : de l'or est né ou s'est perdu");
        for (i, e) in w.evts.iter().enumerate().skip(debut) {
            assert!(e.causes.iter().all(|&c| c < i), "graine {g} : une cause vient après son effet");
            for &(r, p) in &e.acteurs {
                if matches!(r, Role::Acteur | Role::Temoin) { assert!(w.personnes[p].evt_mort.is_none_or(|m| m >= i), "graine {g} : un mort agit dans « {} »", e.titre); }
            }
        }
        let rixes = w.evts[debut..].iter().filter(|e| e.genre == Genre::Affront && e.titre.contains("frappe")).count();
        let morts = w.evts[debut..].iter().filter(|e| e.texte.contains("rixe") || e.genre == Genre::Meurtre && e.causes.iter().any(|&c| w.evts[c].titre.contains("frappe"))).count();
        (rixes, morts, chutes)
    });
    let (mut rixes, mut morts, mut chutes) = (0, 0, 0);
    for r in fils { rixes += r.0; morts += r.1; chutes += r.2; }
    assert!(rixes > 30 && morts > 0 && chutes > 10, "{rixes} rixes, {morts} meurtres, {chutes} chutes");
}

#[test]
fn une_bagarre_se_rejoue() {
    let jouer = || {
        let w = monde(5, 20);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let mut cible = None;
        for t in 0..JOUR * 2 { if t % 100 == 0 { querelleur(&mut b, &mut cible); } b.tic(); }
        b
    };
    let mut a = jouer();
    // Les seuls ordres enregistrés suffisent à refaire la partie.
    let w = monde(5, 20);
    let l = peuple(&w);
    let mut b = Bulle::new(w, l);
    for (t, o) in a.ordres.clone() { while b.tic < t { b.tic(); } b.ordonner(o); }
    while b.tic < a.tic { b.tic(); }
    assert_eq!(a.journal, b.journal);
    assert_eq!(empreinte(&a.w), empreinte(&b.w));
    // Mort ou vif, on peut toujours revenir une fois mort, et jamais avant.
    let moi = a.moi;
    let vivant = a.w.vivant(moi);
    a.ordonner(Ordre::Renaitre);
    assert_eq!(a.moi == moi, vivant);
}

/// Les blessures changent ce qu'on peut faire, et une plaie pansée ne tue plus.
#[test]
fn on_boite_on_rampe_on_guerit() {
    let fils = ensemble(1..=8, |g| {
    let w = monde(g, 40);
    let l = peuple(&w);
    let mut b = Bulle::new(w, l);
    let (mut boite, mut rampe, mut releve, mut panse) = (false, false, false, false);
    let mut cible = None;
    let mut captifs = std::collections::HashMap::new();
    for t in 0..JOUR * 10 {
        if t % 100 == 0 { querelleur(&mut b, &mut cible); }
        for k in &b.w.captifs { captifs.insert(k.qui, t); }
        let (avant, quand, scene): (Vec<Corps>, _, _) = (b.corps.clone(), b.tic, b.scene);
        // Sans jambes, un cheval les porte encore.
        let en_selle: Vec<Pid> = avant.iter().map(|c| c.qui).filter(|&q| b.a_cheval(q)).collect();
        b.tic();
        let en_selle: Vec<Pid> = avant.iter().map(|c| c.qui).filter(|&q| en_selle.contains(&q) || b.a_cheval(q)).collect();
        // Pendant qu'on nous emmène ou qu'on nous veille, des heures passent d'un coup.
        if b.tic != quand + 1 || b.scene != scene || b.captif.is_some() { continue; }
        // Banni, on est traîné hors des terres.
        if b.journal.iter().rev().take(3).any(|j| j.0 + 1 >= b.tic && j.1.starts_with("Trois ans sans remettre")) { continue; }
        for c in &avant {
            let Some(d) = b.corps_de(c.qui) else { continue };
            // La justice passe, ou la chronique délivre : on n'y va pas à pied.
            if b.w.captif(c.qui).is_some() || captifs.get(&c.qui).is_some_and(|&u| t < u + 100) { continue; }
            let pas = (((c.x - d.x).pow(2) + (c.y - d.y).pow(2)) as f64).sqrt();
            let sonne = c.sante.sonne != 0;
            // Sur le dos d'un autre, on va où il va.
            if b.porteur(c.qui).is_some() || c.sante.sonne != 0 && pas > 0.0 && b.corps.iter().any(|x| (x.x, x.y) == (d.x, d.y) && x.qui != c.qui) { continue; }
            // Un coup fait reculer, avec ou sans jambes.
            if !sonne && (c.en_combat() || d.en_combat()) && (10.0..21.0).contains(&pas) { continue; }
            if sonne { assert!(pas == 0.0, "{} marche sans connaissance", b.w.nom(c.qui)); }
            match c.sante.jambes_perdues() { 1 => { assert!(pas < 10.0, "graine {g}, tic {t} : {} va de {:?} à {:?} (pas {pas}), {:?} puis {:?}, {:?}", b.w.nom(c.qui), (c.x, c.y), (d.x, d.y), c.sante, d.sante, d.fait); boite |= pas > 0.0; } 2 => { assert!(pas <= 5.0 || en_selle.contains(&c.qui), "graine {g}, tic {t} : {} rampe de {pas}", b.w.nom(c.qui)); rampe |= pas > 0.0 && pas <= 5.0; } _ => {} }
            releve |= sonne && d.sante.sonne == 0;
            panse |= c.sante.saigne > 1 && d.sante.saigne == 0;
            for m in MEMBRES { assert!(d.sante.vie(m) <= m.plein() && d.sante.vie(m) >= -m.plein()); }
        }
    }
    [boite, rampe, releve, panse]
    });
    let vus = fils.into_iter().fold([0; 4], |a, v| std::array::from_fn(|i| a[i] + v[i] as u32));
    let [boite, rampe, releve, panse] = vus.map(|n| n > 0);
    eprintln!("mondes où l'on boite, rampe, se relève, se panse : {vus:?}");
    assert!(boite && rampe && releve && panse, "boite {boite}, rampe {rampe}, relevé {releve}, pansé {panse}");
}

/// Une vengeance vient de la chronique, met des mois à venir, et se joue devant le joueur : jamais dans son dos.
#[test]
fn le_passe_revient_en_personne() {
    let fils = ensemble(1..=60, |g| {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (debut, mut tueur, mut vus) = (b.w.evts.len(), None, [0; 5]);
        // Un monde sur trois commence avec des gens d'ailleurs qui nous doivent la vie.
        if g % 3 == 0 {
            let (moi, date) = (b.moi, b.w.date);
            let v: Vec<Pid> = b.w.vivants.iter().copied().filter(|&p| b.w.personnes[p].lieu != l && b.w.adulte(p) && b.w.age(p) < 50).take(12).collect();
            for p in v { b.w.personnes[p].souvenirs.push(Souvenir { cible: moi, poids: 60, evt: debut - 1, date, herite_de: None, motif: "une vie sauvée".into() }); }
        }
        for t in 0..JOUR * 14 {
            let moi = b.moi;
            if t % 60 == 0 && !captif(&mut b) {
                if !b.w.vivant(moi) { let suite = b.bande.iter().copied().find(|&q| b.w.vivant(q) && b.corps_de(q).is_some()); b.ordonner(Ordre::Renaitre); assert!(suite.is_none_or(|q| b.moi == q)); tueur = None; continue; }
                b.w.personnes[moi].traits.armes = 95;
    b.w.personnes[moi].manteau = true;
                // De quoi payer ceux qui voudraient suivre.
                if b.w.personnes[moi].or() < 20 { let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap(); b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 20); }
                let c = b.corps_de(moi).unwrap().clone();
                let voisin = b.corps.iter().find(|k| k.qui != moi && !b.bande.contains(&k.qui) && k.dedans.is_none() && b.w.adulte(k.qui)).map(|k| k.qui);
                if b.a_terre(moi) || c.en_combat() || c.occupe() {}
                else if c.sante.saigne > 0 { b.ordonner(Ordre::Panser(moi)); }
                else if let Some(x) = b.exigence() { b.ordonner(Ordre::Attaquer(x.qui)); }
                else if let Some(q) = b.corps.iter().find(|k| b.hostile(k.qui) && k.en_combat()).map(|k| k.qui) { b.ordonner(Ordre::Attaquer(q)); }
                // Une fois son meurtre commis, il relève ceux qu'il trouve : la reconnaissance aussi fait de la route.
                else if let Some(q) = b.corps.iter().find(|k| tueur.is_some() && k.qui != moi && k.sante.saigne > 0 && b.a_terre(k.qui)).map(|k| k.qui) { b.ordonner(Ordre::Panser(q)); }
                else if t % 1200 == 0 && b.bande.len() < 3 { if let Some(q) = b.corps.iter().filter(|k| k.dedans.is_none() && k.qui != moi && b.w.adulte(k.qui) && b.w.personnes[k.qui].conjoint.is_none()).map(|k| k.qui).nth((t / 1200 % 5) as usize) { b.ordonner(Ordre::Engager(q)); } }
                else if tueur.is_none() { if let Some(q) = voisin { b.ordonner(Ordre::Attaquer(b.corps.iter().find(|k| b.a_terre(k.qui) && k.qui != moi).map_or(q, |k| k.qui))); } }
                else if t % 2400 == 0 { b.ordonner(Ordre::Attendre); }
            }
            b.tic();
            if tueur.is_none() && b.w.evts[debut..].iter().any(|e| e.genre == Genre::Meurtre && e.acteurs.contains(&(Role::Acteur, b.moi))) { tueur = Some(b.w.date); }
        }
        let w = &b.w;
        assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : de l'or est né ou s'est perdu");
        for (i, e) in w.evts.iter().enumerate().skip(debut) {
            assert!(e.causes.iter().all(|&c| c < i));
            for &(r, p) in &e.acteurs { if r == Role::Acteur { assert!(w.personnes[p].evt_mort.is_none_or(|m| m >= i), "graine {g} : un mort agit dans « {} »", e.titre); } }
            vus[0] += e.titre.starts_with("Des brigands") as u32;
            vus[1] += e.titre.contains(" retrouve ") as u32;
            vus[2] += e.titre.contains("n'a pas oublié") as u32;
            vus[3] += (e.genre == Genre::Amitie && e.titre.contains(" suit ")) as u32;
            vus[4] += e.titre.starts_with("On vient chercher") as u32;
            // Une visite cite toujours ce qui l'a provoquée.
            if e.titre.contains(" retrouve ") || e.titre.contains("n'a pas oublié") { assert!(!e.causes.is_empty(), "graine {g} : « {} » vient de nulle part", e.titre); }
        }
        vus
    });
    let vus = fils.into_iter().fold([0; 5], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("brigands, vengeurs, reconnaissants, compagnons, justice : {vus:?}");
    assert!(vus.iter().all(|&n| n > 0), "{vus:?}");
}

/// Fuir ne suffit pas : qui te court après te suit sur la route. Et l'on retrouve les blessés comme on les a laissés.
#[test]
fn on_est_poursuivi_et_les_blessures_restent() {
    let (mut poursuites, mut retrouves) = (0, 0);
    for g in 1..=40 {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (vers, bout) = b.plan.sorties[b.moi % b.plan.sorties.len()];
        // Par gros temps, personne dehors.
        let Some(q) = b.corps.iter().filter(|c| c.dedans.is_none() && c.qui != b.moi && b.w.adulte(c.qui)).max_by_key(|c| (b.w.personnes[c.qui].traits.courage, c.qui)).map(|c| c.qui) else { continue };
        let moi = b.moi;
        b.w.personnes[moi].traits.armes = 60;
        b.ordonner(Ordre::Attaquer(q));
        for _ in 0..4000 { b.tic(); if b.corps_de(q).is_none_or(|c| c.sante.mal_en_point()) || b.a_terre(b.moi) { break; } }
        let Some(avant) = b.corps_de(q).map(|c| c.sante.clone()).filter(|s| s.mal_en_point()) else { continue };
        let quand = b.tic;
        for t in 0..6000 { if t % 40 == 0 { b.ordonner(Ordre::Aller(bout.0 * CASE, bout.1 * CASE)); } b.tic(); if b.route.is_some() { break; } }
        if b.route != Some((l, vers)) { continue; }
        poursuites += b.journal.iter().any(|j| j.1 == "On te poursuit.") as u32;
        let ici = b.plan.sorties.iter().find(|s| s.0 == l).unwrap().1;
        for t in 0..3000 { if t % 40 == 0 { b.ordonner(Ordre::Aller(ici.0 * CASE, ici.1 * CASE)); } b.tic(); if b.route.is_none() { break; } }
        if b.route.is_some() || !b.w.vivant(q) { continue; }
        // Une nuit a passé : on part, on se cache, on est pris.
        let Some(c) = b.corps_de(q) else { assert!(b.w.personnes[q].lieu != l || b.w.dans_les_bois(q) || b.w.captif(q).is_some(), "graine {g} : le blessé a disparu"); continue };
        let (apres, heures) = (&c.sante, ((b.tic - quand) / (JOUR / 24)) as i32);
        for m in MEMBRES { assert!(apres.vie(m) <= avant.vie(m) + 5 * heures + 10, "graine {g} : {avant:?} devient {apres:?} en {heures} h"); }
        retrouves += 1;
    }
    eprintln!("poursuites {poursuites}, retrouvés {retrouves}");
    assert!(poursuites > 0 && retrouves > 0);
}

/// Perdre ouvre une suite : le cachot, les brigands, une main tendue. Et ce qu'on y laisse ne repousse pas.
#[test]
fn perdre_n_est_pas_la_fin() {
    let fils = ensemble(1..=16, |g| {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (debut, mut cible, mut vus, mut pris, mut perdus) = (b.w.evts.len(), None, [0; 9], None, vec![]);
        for t in 0..JOUR * 12 {
            // Les uns cherchent querelle au village, les autres tiennent tête aux brigands des routes.
            if t % 100 == 0 { if g % 2 == 0 { querelleur(&mut b, &mut cible); } else { bravache(&mut b); } }
            b.tic();
            let geole = b.captif.map(|k| k.geole);
            if geole != pris { pris = geole; match geole { Some(Geole::Cachot | Geole::Mine) => vus[0] += 1, Some(Geole::Brigands) => vus[1] += 1, None => vus[2] += 1 } }
            if let Some(c) = b.corps_de(b.moi) {
                if geole == Some(Geole::Cachot) { let k = b.plan.dans((c.x.div_euclid(CASE), c.y.div_euclid(CASE))).map(|k| b.plan.batiments[k].usage); assert!(k == Some(Usage::Manoir) && b.route.is_none(), "graine {g} : un cachot dans {k:?}"); }
                // Un membre perdu le reste, quoi qu'on fasse, tant qu'on ne s'en fait pas tailler un autre.
                for &(p, m) in &perdus { if p == b.moi { assert!(c.sante.perdu(m)); } }
                for m in MEMBRES { if c.sante.perdu(m) && !perdus.contains(&(b.moi, m)) { perdus.push((b.moi, m)); } }
            }
        }
        let w = &b.w;
        assert_eq!(w.or_total(), w.or_initial + w.or_frappe);
        for (i, e) in w.evts.iter().enumerate().skip(debut) {
            assert!(e.causes.iter().all(|&c| c < i));
            for &(r, p) in &e.acteurs { if r == Role::Acteur { assert!(w.personnes[p].evt_mort.is_none_or(|m| m >= i), "graine {g} : un mort agit dans « {} »", e.titre); } }
            for (k, mot) in [" recueille ", " échappe à ", " défie "].into_iter().enumerate() { vus[3 + k] += e.titre.contains(mot) as u32; }
            vus[6] += e.texte.contains("y laisse") as u32;
        }
        vus[7] = perdus.len() as u32;
        vus
    });
    let v = fils.into_iter().fold([0; 9], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("cachots, enlèvements, libérations, recueillis, évasions, duels, mutilés, dont le joueur : {:?}", &v[..8]);
    assert!(v[..7].iter().all(|&n| n > 0), "{v:?}");
}

/// Une bande marche, mange, se bat et se défait ; un marchand escorté paie à l'arrivée.
#[test]
fn une_bande_a_sa_vie() {
    let fils = ensemble(1..=40, |g| {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (debut, mut vus) = (b.w.evts.len(), [0; 7]);
        for t in 0..JOUR * 14 {
            let moi = b.moi;
            if t % 100 == 0 {
                if !b.w.vivant(moi) { b.ordonner(Ordre::Renaitre); }
                else if captif(&mut b) || b.a_terre(moi) || b.corps_de(moi).unwrap().en_combat() {}
                else {
                    b.w.personnes[moi].traits.armes = 80;
                    let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap();
                    if b.w.personnes[moi].or() < 30 { b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 60); }
                    let h = b.heure().0;
                    if let Some(c) = b.comptoir.clone() {
                        if c.titre.contains("aux mains") { vus[3] += 1; }
                        if c.titre.contains("s'arrête net") { vus[4] += 1; }
                        let k = ["escorter", "manger", "raison", "ensemble"].iter().find_map(|m| c.choix.iter().position(|k| k.mots.contains(m)));
                        match k { Some(k) if !c.choix[k].mots.contains("manger") || b.faim(moi) > 0 => b.ordonner(Ordre::Choisir(k)), _ => b.ordonner(Ordre::Arreter) }
                        if b.escorte.is_some() { vus[1] += c.choix.iter().any(|k| k.mots.contains("escorter")) as u32; }
                    }
                    else if let Some(q) = b.menace() { b.ordonner(Ordre::Attaquer(q)); }
                    else if b.route.is_some() || b.escorte.is_some() || (b.tic / JOUR) % 3 == 2 {
                        let s = match (b.route, b.escorte) { (Some((_, v)), _) => v, (_, Some(e)) if b.plan.sorties.iter().any(|s| s.0 == e.vers) => e.vers, _ => b.plan.sorties[g as usize % b.plan.sorties.len()].0 };
                        let c = b.plan.sorties.iter().find(|x| x.0 == s).unwrap().1;
                        b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE));
                    }
                    else if t % 1500 == 0 && (7..22).contains(&h) { let v = batiment(&b, Usage::Taverne); b.ordonner(Ordre::Entrer(v)); }
                    else if t % 700 == 0 && b.bande.len() < 4 { if let Some(q) = b.corps.iter().filter(|k| k.dedans.is_none() && k.qui != moi && !b.bande.contains(&k.qui) && b.w.adulte(k.qui)).map(|k| k.qui).nth((t / 700 % 9) as usize) { b.ordonner(Ordre::Engager(q)); } }
                }
            }
            let paie = b.escorte.is_some();
            b.tic();
            if paie && b.escorte.is_none() && b.journal.iter().rev().take(6).any(|j| j.1.starts_with("On te paie l'escorte")) { vus[2] += 1; }
            vus[0] = vus[0].max(b.bande.len() as u32);
            assert!(b.bande.len() <= 4 && !b.bande.contains(&b.moi) && (b.mene == b.moi || b.bande.contains(&b.mene)));
            for &q in &b.bande { if b.w.vivant(q) { assert!(b.corps_de(q).is_some(), "graine {g} : {} a disparu", b.w.nom(q)); } }
        }
        let w = &b.w;
        assert_eq!(w.or_total(), w.or_initial + w.or_frappe);
        for (i, e) in w.evts.iter().enumerate().skip(debut) {
            assert!(e.causes.iter().all(|&c| c < i));
            for &(r, p) in &e.acteurs { if r == Role::Acteur { assert!(w.personnes[p].evt_mort.is_none_or(|m| m >= i), "graine {g} : un mort agit dans « {} »", e.titre); } }
        }
        vus[5] = b.journal.iter().filter(|j| j.1.contains("à tes côtés")).count() as u32;
        vus[6] = b.journal.iter().filter(|j| j.1.contains("ne se quittent plus")).count() as u32;
        vus
    });
    let v: Vec<[u32; 7]> = fils;
    let s: [u32; 7] = v.iter().fold([0; 7], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("bandes (la plus grande), escortes, payées, disputes, vieux comptes, morts, amitiés : {:?} {s:?}", v.iter().map(|v| v[0]).collect::<Vec<_>>());
    assert!(v.iter().any(|v| v[0] >= 3) && s.iter().all(|&n| n > 0));
}

/// Une vraie bataille : ceux qui y meurent sont morts, et la guerre en dépend.
#[test]
fn une_bataille_se_livre() {
    let fils = ensemble(1..=16, |g| {
        let jouer = || {
            let mut n = [0u32; 8];
            let mut w = monde(g, 30);
            for _ in 0..240 { if w.guerres.iter().any(|x| !x.finie) { break; } w.avancer(1); }
            let Some(m) = w.guerres.iter().find(|x| !x.finie).map(|x| if g % 2 == 0 { x.attaque[0] } else { x.defense[0] }) else { return (n, 0) };
            let l = w.maisons[m].siege;
            if w.lieux[l].proprietaire != m { return (n, 0); }
            let mut b = Bulle::new(w, l);
            if !commander(&mut b, Usage::Manoir, "au service") || b.serment.is_none() { return (n, 0); }
            b.w.personnes[b.moi].traits.armes = 85;
            let avant = b.w.evts.len();
            if !commander(&mut b, Usage::Manoir, "te battre pour la maison") || b.forces().is_none() { return (n, 0); }
            n[0] = 1;
            let (moi, e) = (b.moi, b.w.evts.iter().rposition(|e| e.genre == Genre::Bataille).unwrap());
            assert!(e >= avant && !b.w.evts[e].causes.is_empty());
            let ennemis: Vec<Pid> = b.corps.iter().filter(|c| b.camp_adverse(c.qui) == Some(true)).map(|c| c.qui).collect();
            let siens: Vec<Pid> = b.corps.iter().filter(|c| b.camp_adverse(c.qui) == Some(false)).map(|c| c.qui).collect();
            assert!(ennemis.len() >= 3 && siens.len() >= 3 && siens.contains(&moi));
            assert!(ennemis.iter().chain(&siens).all(|&p| b.w.adulte(p)), "graine {g} : un enfant dans la ligne");
            let mut duree = 0;
            for t in 0..JOUR / 2 {
                if t % 60 == 0 && b.w.vivant(moi) && b.moi == moi && !b.a_terre(moi) && b.captif.is_none() {
                    let c = b.corps_de(moi).unwrap().clone();
                    // Une fois sur quatre, on déserte.
                    if g % 4 == 3 && b.forces().is_some() { let s = b.plan.sorties.iter().map(|s| s.1).min_by_key(|s| carre(*s, (c.x / CASE, c.y / CASE))).unwrap(); b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                    else if b.forces().is_some() && !c.en_combat() { if let Some(q) = b.corps.iter().filter(|k| ennemis.contains(&k.qui) && k.sante.sonne == 0).min_by_key(|k| ((k.x - c.x).pow(2) + (k.y - c.y).pow(2), k.qui)).map(|k| k.qui) { b.ordonner(Ordre::Attaquer(q)); } }
                }
                b.tic();
                if b.forces().is_some() { duree = t; }
                if b.captif.is_some() { n[1] = 1; break; }
            }
            let w = &b.w;
            assert!(b.forces().is_none(), "graine {g} : la bataille ne finit pas");
            assert_eq!(w.or_total(), w.or_initial + w.or_frappe);
            let v = &w.evts[avant..];
            n[2] = v.iter().filter(|x| x.genre == Genre::Mort && x.causes == [e]).count() as u32;
            n[3] = v.iter().filter(|x| x.genre == Genre::Meurtre && x.causes.contains(&e)).count() as u32;
            n[4] = v.iter().any(|x| x.titre.contains("quitte le champ")) as u32;
            n[5] = b.journal.iter().any(|j| j.1.contains("Le champ est à vous")) as u32;
            n[6] = b.journal.iter().any(|j| j.1.contains("La ligne casse")) as u32;
            n[7] = !w.vivant(moi) as u32;
            for x in v { assert!(!x.texte.contains('<'), "{}", x.texte); }
            eprintln!("graine {g} : {} contre {}, {} secondes, {n:?}", siens.len(), ennemis.len(), duree / TICS_PAR_SECONDE);
            (n, b.empreinte())
        };
        let a = jouer();
        if g < 3 { assert_eq!(a, jouer(), "mêmes ordres, même bataille"); }
        a.0
    });
    let mut s = [0; 8];
    for n in fils { for i in 0..8 { s[i] += n[i]; } }
    eprintln!("batailles, prisons, morts, meurtres, désertions, gagnées, perdues, nos morts : {s:?}");
    assert!(s[0] >= 4 && s[2] > 0 && s[3] == 0 && s[4] > 0 && s[5] > 0 && s[6] > 0);
}

/// L'arc s'achète, touche de loin, et s'arrête aux murs. Les cerfs, eux, ne se laissent pas rattraper à pied.
#[test]
fn on_tire_de_loin() {
    let mut b = Bulle::new(monde(3, 40), peuple(&monde(3, 40)));
    let moi = b.moi;
    let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap();
    b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 60);
    while b.heure().0 != 9 { b.tic(); }
    assert!(commander(&mut b, Usage::Atelier, "acheter : arc") && b.w.personnes[moi].jet == Jet::Arc && b.fleches_de(moi) == 20);

    // [volées, flèches tirées de loin, touchées, vues entrer dans un mur], puis [cerfs croisés, tués à l'arc, tués à pied, braconnages, peaux].
    let fils = ensemble(1..=24u64, |g| {
        let arc = g % 3 != 0;
        let w = monde(g, 40);
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none() && matches!(w.lieux[l].terrain, Terrain::Foret | Terrain::Montagne)).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        let (mut n, mut scene, mut morts, mut loin) = ([0u32; 6], u32::MAX, std::collections::BTreeSet::new(), 0);
        for t in 0..JOUR * 12 {
            let moi = b.moi;
            if t % 40 == 0 {
                if !b.w.vivant(moi) { b.ordonner(Ordre::Renaitre); continue; }
                if captif(&mut b) || b.a_terre(moi) { b.tic(); continue; }
                b.w.personnes[moi].traits.armes = 60;
                b.w.personnes[moi].manteau = true;
                if arc { b.w.personnes[moi].jet = Jet::Arc; b.w.personnes[moi].savoirs[Savoir::Tir as usize] = 6000; }
                if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                let cerf = b.betes.iter().filter(|k| k.espece == Espece::Cerf).map(|k| (k.morte, k.id)).max();
                if let Some((_, id)) = cerf {
                    if scene != b.scene { scene = b.scene; n[0] += 1; }
                    if !b.corps_de(moi).unwrap().en_combat() { b.ordonner(Ordre::Traquer(id)); }
                } else if b.corps_de(moi).unwrap().en_combat() {}
                else if b.comptoir.is_some() { b.ordonner(Ordre::Arreter); }
                else if t % 400 == 0 {
                    if b.w.personnes[moi].or() < 5 { let m = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap(); b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), 10); }
                    let s = match b.route { Some((_, v)) => v, _ => b.plan.sorties[g as usize % b.plan.sorties.len()].0 };
                    if let Some(c) = b.plan.sorties.iter().find(|x| x.0 == s).map(|x| x.1) { b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE)); }
                }
            }
            let avant = b.fleches.len();
            b.tic();
            if b.fleches.len() > avant { loin += 1; let f = b.fleches.last().unwrap(); assert!((f.de.0 - f.vers.0).abs().max((f.de.1 - f.vers.1).abs()) > 150, "graine {g} : on tire à bout portant"); }
            for k in b.betes.iter().filter(|k| k.espece == Espece::Cerf && k.morte) { if morts.insert((b.scene, k.id)) { n[1] += 1; } }
        }
        n[2] = b.w.evts.iter().filter(|e| e.genre == Genre::Chasse && e.titre.contains("braconne") && e.acteurs.iter().any(|a| b.vies.iter().any(|v| v.qui == a.1))).count() as u32;
        n[3] = loin;
        n[4] = b.journal.iter().filter(|j| j.1.contains("une peau sur l'épaule")).count() as u32;
        (arc, n)
    });
    let (mut a, mut p) = ([0; 6], [0; 6]);
    for (arc, n) in fils { let s = if arc { &mut a } else { &mut p }; for k in 0..6 { s[k] += n[k]; } }
    eprintln!("hardes, cerfs tués, pris à braconner, flèches, peaux : à l'arc {a:?}, à pied {p:?}");
    assert!(a[0] > 10 && a[1] > 5 && a[2] > 0 && a[4] > 0 && p[1] * a[0] < a[1] * p[0]);
}

/// Un archer blesse avant d'être rejoint, et les flèches se comptent.
#[test]
fn une_fleche_part_avant_les_poings() {
    let (mut touches, mut tires) = (0, 0);
    for g in 1..=24 {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        b.w.personnes[moi].jet = Jet::Arbalete;
        b.w.personnes[moi].savoirs[Savoir::Tir as usize] = 7000;
        while b.heure().0 != 10 { b.tic(); }
        if b.a_terre(moi) || b.route.is_some() { continue; }
        let ici = |b: &Bulle, q: Pid| b.corps_de(q).map(|c| (c.x, c.y));
        let Some((x, y)) = ici(&b, moi) else { continue };
        let Some(q) = b.corps.iter().filter(|c| c.qui != moi && b.w.adulte(c.qui) && c.dedans.is_none()).min_by_key(|c| ((c.x - x).pow(2) + (c.y - y).pow(2) - 1_000_000).abs()).map(|c| c.qui) else { continue };
        b.ordonner(Ordre::Attaquer(q));
        for _ in 0..900 {
            b.tic();
            if b.a_terre(moi) { break; }
            let Some(c) = b.corps_de(q) else { break };
            if c.touche == b.tic { let (x, y) = ici(&b, moi).unwrap(); if (c.x - x).pow(2) + (c.y - y).pow(2) > 300 * 300 { touches += 1; } }
        }
        let n = 20 - b.fleches_de(moi);
        assert!(n >= 0);
        tires += n;
        // Au dos, l'arc ne sert plus.
        b.ordonner(Ordre::AuDos(true));
        let reste = b.fleches_de(moi);
        b.ordonner(Ordre::Attaquer(q));
        for _ in 0..200 { b.tic(); }
        if b.w.vivant(moi) && b.captif.is_none() && b.w.personnes[moi].jet == Jet::Arbalete { assert!(b.fleches_de(moi) >= reste, "graine {g} : l'arc au dos tire encore"); }
    }
    eprintln!("carreaux tirés {tires}, touchés de loin {touches}");
    assert!(tires > 8 && touches > 3 && touches <= tires);
}

/// Le gant jeté, ramassé ou laissé, et la lice du Haut-Siège jusqu'au dernier.
#[test]
fn on_se_bat_dans_les_regles() {
    let fils = ensemble(1..=60u64, |g| {
        let mut w = monde(g, 40);
        // Un tournoi se prépare, et l'on est au Haut-Siège.
        let mut mois = 0;
        while w.tournoi.is_none_or(|k| k.quand > w.date + 1) || w.captifs.len() > 40 { w.avancer(1); mois += 1; assert!(mois < 2400, "graine {g} : jamais de tournoi"); }
        let l = w.tournoi.unwrap().lieu;
        let mut b = Bulle::new(w, l);
        let debut = b.w.evts.len();
        let moi = b.moi;
        b.w.personnes[moi].traits.armes = if g % 3 == 0 { 95 } else { 60 };
        b.w.personnes[moi].renom = Some(Renom::Brave);
        let r = b.w.maisons[b.w.trone].or().min(120);
        let trone = b.w.trone;
        b.w.payer(Bourse::Maison(trone), Bourse::Personne(moi), r);
        let mut n = [0i64; 12];
        for t in 0..JOUR * 6 {
            if !b.w.vivant(moi) { n[11] += 1; break; }
            if t % (JOUR * 2) == JOUR { if let Some(q) = b.corps.iter().map(|c| c.qui).find(|&q| q != moi && b.w.adulte(q) && b.w.personnes[q].traits.armes > 30) { let e = b.w.evts.len() - 1; b.w.visites.push(Visite { qui: q, affaire: Affaire::Defi, evt: e }); } }
            if t % 60 == 0 && !captif(&mut b) && !b.a_terre(moi) {
                if let Some(c) = b.comptoir.clone() {
                    let a = |m: &str| c.choix.iter().position(|k| k.mots.contains(m));
                    let (h, impair) = ((t / 60) as usize, g % 2 == 1);
                    let k = a("parier").or(a("contre un")).or(a("entrer en lice")).or(if impair { a("une sangle") } else { None }).or(a("saluer, et")).or(if impair { a("tribunes") } else { a("tendre la main") })
                        .or(if h % 3 == 0 { a("laisser par terre") } else { a("ramasser") }).or(if impair { a("la vie") } else { a("finir ce qui") }).or(if h % 2 == 0 { a("à mort") } else { a("dix pièces").or(a("au premier sang")) }).or(a("défier"));
                    n[0] += c.titre.starts_with("La lice") as i64;
                    n[1] += c.titre.contains("jette son gant") as i64;
                    b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                }
                else if b.corps_de(moi).unwrap().en_combat() || b.corps_de(moi).unwrap().sante.mal_en_point() {}
                else if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                else if t % 600 == 0 && (7..19).contains(&b.heure().0) && b.w.tournoi.is_some_and(|k| k.quand <= b.w.date) { let v = batiment(&b, if t % 1200 == 0 { Usage::Taverne } else { Usage::Manoir }); b.ordonner(Ordre::Entrer(v)); }
                else if t % 600 == 0 && b.w.tournoi.is_none() {
                    let v: Vec<Pid> = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.adulte(c.qui) && b.w.personnes[c.qui].traits.armes > 25 && b.w.rang(c.qui) > 0).map(|c| c.qui).collect();
                    if !v.is_empty() { b.ordonner(Ordre::Parler(v[(t / 600) as usize % v.len()])); }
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
            n[2] += (e.genre == Genre::Duel && e.titre.contains("en duel")) as i64; n[3] += a("Duel {"); n[4] += a("refuse le duel"); n[5] += a("Tournoi "); n[6] += a("de la lice"); n[7] += a("dans la lice"); n[8] += a(" fuit devant ");
        }
        let dit = |x: &str| b.journal.iter().filter(|j| j.1.contains(x)).count() as i64;
        n[9] = dit("Trois touches."); n[10] = dit("Tes pièces non plus") + dit("et toi aussi :");
        n
    });
    let mut s = [0; 12];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..12 { s[i] += n[i]; } }
    eprintln!("lices, gants, morts en duel, premiers sangs, refus, tournois, triches vues, humiliés, fuites, joutes perdues, paris, tué : {s:?}");
    for k in [0, 1, 2, 3, 4, 5, 6, 7, 9, 10] { assert!(s[k] > 0, "rien pour la colonne {k}"); }
}

/// Une écharpe, une solde, et quelqu'un qui paie mieux.
#[test]
fn on_se_loue_au_plus_offrant() {
    let fils = ensemble(1..=32, |g| {
        let (mut n, mut w) = ([0i64; 11], monde(g, 30));
        for _ in 0..400 { if w.guerres.iter().any(|x| !x.finie) && (3..9).contains(&w.date.rem_euclid(12)) { break; } w.avancer(1); }
        let Some(m) = w.guerres.iter().find(|x| !x.finie).map(|x| if g % 8 < 4 { x.attaque[0] } else { x.defense[0] }) else { return n };
        let l = w.maisons[m].siege;
        if w.lieux[l].proprietaire != m || w.decideur(m).is_none() { return n; }
        // Des bras à louer, venus d'ailleurs s'il le faut.
        let libre = |w: &Monde, q: Pid| { let x = &w.personnes[q]; w.adulte(q) && w.age(q) < 55 && x.maison.is_none() && x.traits.courage >= 40 && x.conjoint.is_none() && !w.a_l_ecart(q) && w.compagnie_de(q).is_none() && !x.enfants.iter().any(|&e| w.vivant(e) && w.age(e) < 14) };
        for q in w.vivants.iter().copied().filter(|&q| libre(&w, q)).take(6).collect::<Vec<_>>() { w.placer(q, l); }
        let mut b = Bulle::new(w, l);
        let (moi, r) = (b.moi, (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap());
        b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), 150);
        while b.heure().0 != 8 { b.tic(); }
        let (date, e) = (b.w.date, b.w.evts.len() - 1);
        let gens: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&q| q != moi && libre(&b.w, q) && b.corps_de(q).is_some()).collect();
        for &q in &gens {
            if b.bande.len() >= 3 { break; }
            b.w.personnes[q].souvenirs.push(Souvenir { cible: moi, poids: 70, evt: e, date, herite_de: None, motif: "un service".into() });
            for t in 0..JOUR / 4 { if b.bande.contains(&q) || !b.w.vivant(moi) { break; } if t % 60 == 0 { if b.menace().is_some() { b.ordonner(Ordre::Payer); } else { b.ordonner(Ordre::Engager(q)); } } b.tic(); }
        }
        if b.bande.len() < 2 || !b.w.en_guerre(m) || b.w.lieux[l].proprietaire != m { return n; }
        n[0] = 1;
        while b.heure().0 != 9 { b.tic(); }
        if !b.w.vivant(moi) || !commander(&mut b, Usage::Manoir, "louer ta bande") { return n; }
        let k = *b.w.contrat_de(moi).unwrap();
        assert!(k.pour == m && k.solde == 2 * (1 + b.bande.len() as i64) && b.w.employeur(b.bande[0]) == Some(m), "graine {g}");
        assert!(b.promesses().iter().any(|p| p.starts_with("Sous contrat")));
        n[1] = 1;
        let attendre = |b: &mut Bulle, mot: &str, tics: u64| { for t in 0..tics {
            if !b.w.vivant(b.moi) || b.captif.is_some() { return false; }
            if let Some(x) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|x| x.mots.contains(mot))) { b.ordonner(Ordre::Choisir(x)); return true; }
            if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); }
            b.tic();
        } false };
        match g % 4 {
            0 | 1 => {
                let Some(q) = b.w.vivants.iter().copied().find(|&q| b.w.adulte(q) && b.w.age(q) < 60 && b.w.personnes[q].maison.is_none() && b.w.personnes[q].lieu != l && !b.w.a_l_ecart(q) && b.w.compagnie_de(q).is_none()) else { return n };
                b.w.visites.clear();
                b.w.visites.push(Visite { qui: q, affaire: Affaire::Debaucher, evt: k.evt });
                let mot = if g % 4 == 0 { "changer de camp" } else { "déjà une écharpe" };
                if attendre(&mut b, mot, JOUR) {
                    n[2 + (g % 4) as usize] = 1;
                    let pour = b.w.contrat_de(moi).unwrap().pour;
                    assert!((pour != m) == (g % 4 == 0), "graine {g}");
                    if g % 4 == 1 && commander(&mut b, Usage::Manoir, "rendre leur écharpe") { n[8] = 1; assert!(b.w.contrat_de(moi).is_none()); }
                }
                // Une autre compagnie, sans guerre, passe par ici.
                let v: Vec<Pid> = b.w.vivants.iter().copied().filter(|&q| b.w.adulte(q) && b.w.age(q) < 50 && b.w.personnes[q].maison.is_none() && b.w.personnes[q].lieu != l && !b.w.a_l_ecart(q) && b.w.compagnie_de(q).is_none() && !b.bande.contains(&q)).take(3).collect();
                let evt = b.w.evts.len() - 1;
                b.w.compagnies.push(Compagnie { gens: v.iter().map(|&q| (q, Emploi::Garder)).collect(), evt, depuis: date, faits: 0, lames: true });
                b.w.visites.clear();
                b.w.visites.push(Visite { qui: v[0], affaire: Affaire::Piller, evt });
                for t in 0..JOUR { if b.journal.iter().any(|j| j.1.contains("n'ont plus de guerre")) { n[9] = 1; break; } if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); } b.tic(); }
            }
            2 => {
                for q in b.bande.clone().into_iter().chain([moi]) { b.w.personnes[q].traits.armes = 95; let c = b.corps.iter_mut().find(|c| c.qui == q).unwrap(); (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles)); }
                if !commander(&mut b, Usage::Manoir, "te battre pour ceux") || b.forces().is_none() { return n; }
                n[4] = 1;
                // En face, des gens qui n'ont jamais tenu une lame : c'est l'après qui nous intéresse.
                for q in b.corps.iter().map(|c| c.qui).filter(|&q| b.camp_adverse(q) == Some(true)).collect::<Vec<_>>() { b.w.personnes[q].traits.armes = 1; let c = b.corps.iter_mut().find(|c| c.qui == q).unwrap(); (c.arme, c.harnois) = (Arme::Poings, Harnois::plein(Armure::Rien)); }
                for t in 0..JOUR / 2 {
                    if !b.w.vivant(moi) || b.captif.is_some() || b.forces().is_none() { break; }
                    let c = b.corps_de(moi).unwrap().clone();
                    if t % 60 == 0 && !b.a_terre(moi) && !c.en_combat() { if let Some(q) = b.corps.iter().filter(|k| b.camp_adverse(k.qui) == Some(true) && k.sante.sonne == 0).min_by_key(|k| ((k.x - c.x).pow(2) + (k.y - c.y).pow(2), k.qui)).map(|k| k.qui) { b.ordonner(Ordre::Attaquer(q)); } }
                    b.tic();
                }
                if attendre(&mut b, if g % 8 == 2 { "se servir" } else { "tenir tes gens" }, 1500) { n[if g % 8 == 2 { 5 } else { 6 }] = 1; }
            }
            _ => {
                b.w.contrats.iter_mut().find(|k| k.chef == moi).unwrap().impayes = 2;
                if commander(&mut b, Usage::Manoir, "te payer sur le village") { n[7] = 1; assert!(b.w.contrat_de(moi).is_none() && b.w.prix_de_sa_tete(moi) > 0, "graine {g}"); }
                n[10] = b.w.evts.iter().any(|e| e.titre.contains("à sac") && e.acteurs[0].1 == moi) as i64;
            }
        }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        n
    });
    let mut s = [0; 11];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..11 { s[i] += n[i]; } }
    eprintln!("bande, contrat, retourné, fidèle, bataille, butin, retenus, payé sur le village, écharpe rendue, écorcheurs, à sac : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Celui qu'on a couché revient avec du monde ; on plie, on se bat, on lui tend la main, et il finit par nous suivre.
#[test]
fn l_ennemi_jure_revient() {
    let fils = ensemble(1..=20u64, |g| {
        let mut n = [0; 6];
        for plie in [true, false] {
            let mut w = monde(g, 60);
            w.avancer(4);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            let Some(q) = b.w.vivants.iter().copied().find(|&p| p != moi && b.w.personnes[p].lieu == l && b.w.adulte(p) && b.w.age(p) < 48 && b.w.personnes[p].maison.is_none() && b.w.personnes[p].metier != Metier::Pretre && !b.w.a_l_ecart(p)) else { continue };
            let e = b.w.evts.len() - 1;
            b.w.personnes[moi].traits.armes = 95;
            b.w.personnes[q].traits.honneur = 95;
            b.w.ennemis = vec![Ennemi { qui: q, cible: moi, evt: e, retours: 3, quand: b.w.date + 1, perdu: true }];
            for t in 0..JOUR * 9 {
                if !b.w.vivant(moi) || b.captif.is_some() { break; }
                if t % 20 == 0 && !b.a_terre(moi) {
                    if let Some(x) = b.exigence() {
                        if x.qui == q { n[0] = 1; if b.corps.iter().filter(|c| b.hostile(c.qui)).count() > 1 { n[1] = 1; } }
                        b.ordonner(if plie || x.qui != q { Ordre::Payer } else { Ordre::Attaquer(q) });
                    } else if let Some(c) = b.comptoir.clone() {
                        let k = c.choix.iter().position(|x| x.mots == "lui tendre la main");
                        if k.is_some() { n[3] = 1; }
                        b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                    } else if b.menace().is_none() && t % 2000 == 0 && b.w.vivant(q) && b.w.ennemi_de(q).is_some() && t > JOUR * 3 { b.ordonner(Ordre::Parler(q)); }
                }
                b.tic();
            }
            let titre = |t: &str| b.w.evts.iter().any(|e| e.genre == Genre::Ennemi && e.titre.contains(t) && e.acteurs.iter().any(|a| a.1 == moi));
            if titre(" revient chercher") && plie { n[2] = 1; }
            if titre(" se serrent la main") { n[4] = 1; assert!(b.w.opinion(q, moi) > 0 || !b.w.vivant(q), "graine {g} : on se serre la main sans s'aimer"); }
            // Une chute devant nous finit par faire un ennemi.
            if !plie {
                let mut w = monde(g, 60);
                w.avancer(4);
                let mut b = Bulle::new(w, l);
                let moi = b.moi;
                b.w.personnes[moi].traits.armes = 95;
                // De quoi rester debout, devant un village qui n'ose pas s'en mêler : la nuit venue, les vaincus sont là pour ruminer.
                b.corps.iter_mut().find(|c| c.qui == moi).unwrap().harnois = Harnois::plein(Armure::Mailles);
                for q in b.w.par_lieu[l].clone() { b.w.personnes[q].traits.courage = 20; }
                let mut vus = vec![];
                for t in 0..JOUR * 12 {
                    if t % 40 == 0 && !captif(&mut b) && !b.a_terre(moi) && b.w.vivant(moi) {
                        let c = b.corps_de(moi).unwrap().clone();
                        if b.exigence().is_some() { b.ordonner(Ordre::Payer); } else if b.comptoir.is_some() { b.ordonner(Ordre::Arreter); }
                        else if !c.en_combat() && !c.sante.mal_en_point() {
                            let loin = |k: &&Corps| ((k.x - c.x).pow(2) + (k.y - c.y).pow(2), k.qui);
                            let q = b.corps.iter().filter(|k| k.qui != moi && k.dedans.is_none() && b.w.adulte(k.qui) && b.w.personnes[k.qui].metier != Metier::Chevalier && !vus.contains(&k.qui)).min_by_key(loin).map(|k| k.qui).filter(|&q| !b.a_terre(q));
                            if let Some(q) = q { b.w.personnes[q].traits.courage = 90; b.ordonner(Ordre::Attaquer(q)); }
                        }
                        for q in b.corps.iter().map(|c| c.qui).filter(|&q| b.a_terre(q)).collect::<Vec<_>>() { if !vus.contains(&q) { vus.push(q); } }
                    }
                    b.tic();
                    if b.w.ennemis.iter().any(|k| k.cible == moi) { n[5] = 1; break; }
                    if !b.w.vivant(moi) { break; }
                }
            }
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        }
        n
    });
    let mut s = [0; 6];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..6 { s[i] += n[i]; } }
    eprintln!("revenu, pas seul, plié, main offerte, main serrée, un nouvel ennemi : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Devant les pieux, on monte, on enfonce, on creuse, on siffle ; derrière, on tient, on sort de nuit, ou l'on tire le verrou.
#[test]
fn on_est_des_deux_cotes_du_mur() {
    let fils = ensemble(1..=32u64, |g| {
        let mut n = [0u32; 14];
        for mode in 0..6 {
            let mut w = monde(g, 60 + 7 * mode);
            let pret = |w: &Monde| w.sieges.iter().position(|s| w.par_lieu[s.lieu].iter().filter(|&&p| w.adulte(p)).count() > 12);
            for _ in 0..900 { if pret(&w).is_some() { break; } w.avancer(1); }
            let Some(k) = pret(&w) else { continue };
            let (l, par, contre) = (w.sieges[k].lieu, w.sieges[k].par, w.sieges[k].contre);
            (w.sieges[k].vivres, w.sieges[k].depuis, w.sieges[k].belier) = (6, w.date, mode == 5);
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            for m in [par, contre] { if let Some(d) = b.w.decideur(m) { b.w.personnes[d].souvenirs.retain(|s| s.cible != moi); } }
            { let t = &mut b.w.personnes[moi].traits; (t.ruse, t.armes, t.courage) = (90, 80, 80); }
            assert!(b.plan.ouvert(), "graine {g} : le village est coupé en deux");
            n[0] += b.plan.enceinte.is_some() as u32;
            let mut etage = false;
            for t in 0..JOUR * 6 {
                if !b.w.vivant(moi) || b.moi != moi || b.captif.is_some() { break; }
                let ligne = b.forces().is_some();
                if ligne {
                    if !etage {
                        etage = true; n[1] += 1;
                        // Une fois sur deux, ceux d'en face n'y croient pas : le mur tient.
                        if mode == 4 && g % 2 == 0 { for q in b.corps.iter().filter(|c| b.camp_adverse(c.qui) == Some(true)).map(|c| c.qui).collect::<Vec<_>>() { let t = &mut b.w.personnes[q].traits; (t.armes, t.courage) = (1, 5); } }
                    }
                    if b.belier().is_some_and(|x| x.2) { n[2] = 1; }
                    if !b.echelles().is_empty() { n[3] = 1; }
                    if t % 100 == 0 && !b.a_terre(moi) {
                        let e = b.corps.iter().filter(|c| b.camp_adverse(c.qui) == Some(true) && !b.a_terre(c.qui)).map(|c| c.qui).min();
                        if let Some(q) = e { b.ordonner(Ordre::Attaquer(q)); }
                    }
                }
                else if etage { break; }
                else if t % 40 == 0 && !b.a_terre(moi) && !captif(&mut b) {
                    if let Some(c) = b.comptoir.clone() {
                        assert!(c.choix.len() <= 9, "graine {g} : trop de choix");
                        let vu = |m: &str| c.choix.iter().position(|x| x.mots.contains(m));
                        let k = match mode {
                            0 => vu("dresser les échelles"),
                            1 => vu("pousser le bélier").or_else(|| vu("abattre un chêne")),
                            2 => vu("mettre le feu aux étais").or_else(|| vu("creuser sous le mur")),
                            3 => vu("siffler sous la petite").or_else(|| vu("attendre une journée")),
                            4 => vu("tenir les murs").or_else(|| vu("attendre une journée")),
                            _ => vu("brûler le bélier").or_else(|| vu("tirer le verrou")),
                        };
                        b.ordonner(k.or_else(|| vu("monter sur les murs")).map_or(Ordre::Arreter, Ordre::Choisir));
                    }
                    else if b.exigence().is_some() { b.ordonner(Ordre::Payer); }
                    else if t % 400 == 0 && (8..19).contains(&b.heure().0) { if let Some(x) = b.plan.premier(if mode < 4 { Usage::Camp } else { Usage::Manoir }) { b.ordonner(Ordre::Entrer(x)); } }
                }
                b.tic();
            }
            let e = |t: &str| b.w.evts.iter().any(|e| e.acteurs.contains(&(Role::Acteur, moi)) && e.genre == Genre::Siege && e.titre.contains(t)) as u32;
            n[4] += e("L'assaut"); n[5] += e("ouvre la poterne"); n[6] += e("brûle le bélier"); n[7] += e("Une sortie");
            let dit = |t: &str| b.journal.iter().any(|j| j.1.contains(t)) as u32;
            n[8] += dit("Le premier passe"); n[9] += dit("tombe d'un bloc"); n[10] += dit("s'assoit dans son trou"); n[11] += dit("On retourne les matelas"); n[12] += dit("Le mur est toujours là"); n[13] += dit("La ligne casse");
        }
        n
    });
    let mut s = [0; 14];
    for v in fils { eprintln!("{v:?}"); for i in 0..14 { s[i] += v[i]; } }
    eprintln!("enceintes, assauts joués, bélier qui frappe, échelles, assauts écrits, verrous, béliers brûlés, sorties ratées, échelles passées, portes, sapes, pris, tenus, perdus : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Le casque prend le coup de la tête, une lame s'émousse et casse, et tout se répare. Du minerai au lingot, on peut le faire seul.
#[test]
fn ce_qu_on_porte_s_use() {
    let fils = ensemble(1..=12u64, |g| {
        let mut n = [0u32; 9];
        let mut w = monde(g, 60);
        w.avancer(4);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        b.w.personnes[moi].traits.armes = 70;
        let pose = |b: &mut Bulle| if let Some(c) = b.corps.iter_mut().find(|c| c.qui == moi) { (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles)); };
        pose(&mut b);
        let etats = |b: &Bulle| b.corps_de(moi).map(|c| (Morceau::TOUS.map(|m| c.harnois.etat(m)), c.harnois.fil(), c.arme)).unwrap();
        // On se bat contre des gens d'ici jusqu'à ce que quelque chose cède.
        for t in 0..JOUR {
            if !b.w.vivant(moi) || b.moi != moi { return n; }
            if t % 50 == 0 && !b.a_terre(moi) && !captif(&mut b) {
                let c = b.corps_de(moi).unwrap();
                let (x, y, libre) = (c.x, c.y, !c.en_combat());
                if b.exigence().is_some() { b.ordonner(Ordre::Payer); }
                if libre { if let Some(q) = b.corps.iter().filter(|k| k.dedans.is_none() && k.qui != moi && b.w.adulte(k.qui) && !b.a_terre(k.qui)).min_by_key(|k| ((k.x - x).pow(2) + (k.y - y).pow(2), k.qui)).map(|k| k.qui) { b.ordonner(Ordre::Attaquer(q)); } }
            }
            if t % 100 == 0 { if let Some(c) = b.corps_de(moi) { for m in Morceau::TOUS { assert!((1..=100).contains(&c.harnois.etat(m))); } } }
            b.tic();
            n[2] += (b.corps_de(moi).is_some_and(|c| c.arme == Arme::Poings)) as u32;
            if n[2] > 0 { break; }
        }
        if b.corps_de(moi).is_none() { return n; }
        let (e, fil, _) = etats(&b);
        n[0] = e.iter().any(|&x| x < 100) as u32;
        n[1] = (fil < 100) as u32;
        n[2] = n[2].min(1);
        // Un matin calme, à la forge, dans un autre monde : ce qui est usé redevient neuf, et le fer sort de la remise.
        let mut w = monde(g, 60);
        w.avancer(4);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        for m in 0..b.w.maisons.len() { let n = 200 - b.w.personnes[moi].or(); b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), n); }
        b.w.lieux[l].matiere.reserves = [200; 5];
        if let Some(c) = b.corps.iter_mut().find(|c| c.qui == moi) { c.arme = Arme::Epee; c.harnois = Harnois::use_(Armure::Mailles, 30); }
        if commander(&mut b, Usage::Forge, "remettre en état") { let (e, fil, _) = etats(&b); n[3] = (e == [100; 4] && fil == 100) as u32; assert!(b.w.lieux[l].matiere.reserves[Denree::Fer as usize] < 200, "graine {g}"); }
        if let Some(c) = b.corps.iter_mut().find(|c| c.qui == moi) { c.harnois = Harnois::plein(Armure::Rien); }
        b.w.lieux[l].matiere.reserves = [0; 5];
        if b.w.lieux[l].hameau.is_none() { n[4] = !commander(&mut b, Usage::Forge, "une armure de fer") as u32; }
        // Fondre soi-même : deux ballots de minerai, un de charbon, et de la chance si l'on n'y connaît rien.
        (b.commerce.minerai, b.commerce.charbon) = (4, 2);
        b.w.personnes[moi].savoirs = [6000; 5];
        for _ in 0..2 { if commander(&mut b, Usage::Forge, "fondre") { n[5] = 1; } }
        n[6] = b.commerce.cargaison.get(&Denree::Fer).is_some_and(|&n| n > 0) as u32;
        // Une lame qui a un nom se brise, et se reforge chez un maître.
        if let Some(q) = b.corps.iter().map(|c| c.qui).find(|&q| q != moi && b.w.adulte(q) && b.w.personnes[q].lieu == l && b.w.personnes[q].metier == Metier::Artisan) {
            b.w.personnes[q].savoirs = [9000; 5];
            let e = b.w.evts.len() - 1;
            b.w.reliques.push(Relique { chose: Chose::Lame, nom: "Vieille-Dent".into(), main: Some(moi), passe: vec![(moi, e)], forgeron: None, tues: vec![], du: None, etat: 0, brisee: Some(e), reforgee: None });
            b.w.lieux[l].matiere.reserves = [200; 5];
            n[7] = 1;
            if commander(&mut b, Usage::Forge, "reforger") { n[8] = (b.w.reliques.last().unwrap().brisee.is_none() && b.corps_de(moi).unwrap().arme == Arme::Epee) as u32; }
        }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe, "graine {g}");
        n
    });
    let mut s = [0; 9];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..9 { s[i] += n[i]; } }
    eprintln!("armure marquée, lame émoussée, lame cassée, réparé, rien sans fer, fondu, un lingot, brisée, reforgée : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Crier un ordre : on tient une porte sans courir après personne, on prend quelqu'un à revers, on se replie.
#[test]
fn on_crie_aux_siens() {
    let fils = ensemble(1..=32, |g| {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let mut n = [0u32; 5];
        let ici = |b: &Bulle| { let c = b.corps_de(b.moi).unwrap(); (c.x / CASE, c.y / CASE) };
        let crier = |b: &mut Bulle, q: Option<Pid>, mot: &str| {
            b.ordonner(Ordre::Crier(q));
            let k = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|k| k.mots.contains(mot)));
            if let Some(k) = k { b.ordonner(Ordre::Choisir(k)); }
            k.is_some()
        };
        assert!(!crier(&mut b, None, "tenir") && b.comptoir.is_none(), "personne n'écoute");
        while !(9..16).contains(&b.heure().0) { b.tic(); }
        // Deux solides gaillards nous suivent ; un troisième nous attend de pied ferme.
        let gens: Vec<Pid> = b.corps.iter().filter(|c| !c.en_combat() && !matches!(c.fait, Fait::Fuit | Fait::SeBat)).map(|c| c.qui).filter(|&p| p != moi && (18..50).contains(&b.w.age(p)) && b.w.personnes[p].maison.is_none()).collect();
        if gens.len() < 6 { return n; }
        let amis = [gens[0], gens[1]];
        for q in amis { b.bande.push(q); b.w.personnes[q].traits.armes = 60; b.w.personnes[q].traits.courage = 95; }
        // Ils sont déjà près de nous, pas à l'autre bout du village.
        let (x, y) = b.corps_de(moi).map(|c| (c.x, c.y)).unwrap();
        for c in b.corps.iter_mut().filter(|c| amis.contains(&c.qui)) { (c.x, c.y, c.dedans) = (x, y, None); }
        // Devant une porte.
        let porte = b.plan.batiments[batiment(&b, Usage::Taverne)].porte;
        b.ordonner(Ordre::Aller(porte.0 * CASE + 50, porte.1 * CASE + 50));
        for _ in 0..3000 { b.tic(); if carre(ici(&b), porte) <= 4 { break; } }
        if !crier(&mut b, None, "tenir") { eprintln!("graine {g} : personne n'écoute"); return n; }
        let Some(&(poste, true)) = b.fanions().first() else { panic!("graine {g} : pas de fanion") };
        let loin = |b: &Bulle, q: Pid| b.corps_de(q).map_or(0, |c| carre((c.x / CASE, c.y / CASE), poste));
        // Ils viennent parfois de l'autre bout du village.
        for t in 0..2000 { b.tic(); if t > 400 && amis.iter().all(|&q| loin(&b, q) <= 25) { break; } }
        if b.menace().is_none() { for q in amis { assert!(loin(&b, q) <= 25, "graine {g} : à {} du poste", loin(&b, q)); } n[0] = 1; }
        // On s'éloigne se battre : ils ne suivent pas.
        // Le plus proche de ceux qui sont dehors, et qui n'est le parent de personne ici.
        let autour = |b: &Bulle| { let (u, v) = ici(b); b.corps.iter().filter(|c| c.dedans.is_none() && gens.contains(&c.qui) && !amis.contains(&c.qui) && amis.iter().all(|&q| b.w.proche(q, c.qui) == 0)).min_by_key(|c| (carre((c.x / CASE, c.y / CASE), (u, v)), c.qui)).map(|c| c.qui) };
        let mut x = None;
        for _ in 0..4000 { x = autour(&b); if x.is_some() { break; } b.tic(); }
        let Some(x) = x else { eprintln!("graine {g} : personne dehors"); return n };
        for p in [moi, x] { b.w.personnes[p].traits.armes = 70; b.w.personnes[p].traits.courage = 99; }
        b.ordonner(Ordre::Attaquer(x));
        let mut suivis = false;
        for _ in 0..1200 {
            b.tic();
            let d = b.corps_de(x).map_or(0, |c| carre((c.x / CASE, c.y / CASE), poste));
            suivis |= d > 100 && amis.iter().any(|&q| b.corps_de(q).is_some_and(|c| c.adversaire() == Some(x)) && loin(&b, q) > 64);
            if b.corps_de(moi).unwrap().en_combat() && b.corps_de(x).is_some_and(|c| c.adversaire() == Some(moi)) { break; }
        }
        assert!(!suivis, "graine {g} : on a quitté la porte");
        // Occupé avec nous, il ne voit pas l'autre passer.
        if b.corps_de(x).is_some_and(|c| c.adversaire() == Some(moi)) && crier(&mut b, Some(x), "par-derrière") {
            assert!(amis.iter().all(|&q| b.consigne(q) == Some("passe derrière") || b.a_terre(q)));
            for _ in 0..900 {
                b.tic();
                let Some(e) = b.corps_de(x).filter(|c| c.sante.sonne == 0) else { break };
                if let Some(c) = amis.iter().filter_map(|&q| b.corps_de(q)).find(|c| c.adversaire() == Some(x)) {
                    n[1] += 1;
                    n[2] += ((c.x - e.x) * e.cap.0 + (c.y - e.y) * e.cap.1 < 0) as u32;
                    break;
                }
            }
        }
        if b.w.vivant(moi) && !b.a_terre(moi) && crier(&mut b, None, "replier") {
            for _ in 0..200 { b.tic(); }
            n[3] = amis.iter().any(|&q| b.corps_de(q).zip(b.corps_de(moi)).is_some_and(|(c, m)| (c.x - m.x).pow(2) + (c.y - m.y).pow(2) < 900 * 900)) as u32;
        }
        // Qui est à terre n'entend pas.
        if b.w.vivant(moi) && !b.a_terre(moi) && amis.iter().all(|&q| b.corps_de(q).is_some() && !b.a_terre(q)) && crier(&mut b, None, "suivre") { assert!(b.fanions().is_empty() && b.tiennent.is_empty() && amis.iter().all(|&q| b.consigne(q).is_none())); n[4] = 1; }
        n
    });
    let mut s = [0; 5];
    for n in fils { for i in 0..5 { s[i] += n[i]; } }
    eprintln!("tenu, contourné, vraiment dans le dos, repliés, suivis : {s:?}");
    assert!(s.iter().all(|&n| n >= 3) && s[2] * 2 >= s[1], "{s:?}");
}

/// À la tête d'une compagnie sous contrat, on choisit comment la ligne se bat, et les quatre façons ne se ressemblent pas.
#[test]
fn on_mene_la_ligne() {
    const T: [&str; 4] = ["foncer", "serrer", "côté", "reculer"];
    let fils = ensemble(0..64u64, |n| {
        let (g, t) = (n / 4 + 1, (n % 4) as usize);
        let mut w = monde(g, 30);
        for _ in 0..240 { if w.guerres.iter().any(|x| !x.finie) { break; } w.avancer(1); }
        let m = w.guerres.iter().find(|x| !x.finie).map(|x| if g % 2 == 0 { x.attaque[0] } else { x.defense[0] })?;
        let l = w.maisons[m].siege;
        if w.lieux[l].proprietaire != m { return None; }
        let mut b = Bulle::new(w, l);
        if !commander(&mut b, Usage::Manoir, "au service") || b.serment.is_none() { return None; }
        let (moi, evt, vu) = (b.moi, b.w.evts.len() - 1, b.w.date);
        b.w.contrats.push(Contrat { chef: moi, compagnie: None, pour: m, solde: 0, evt, vu, impayes: 0 });
        if !commander(&mut b, Usage::Manoir, "te battre pour la maison") || b.forces().is_none() { return None; }
        assert!(b.je_commande(), "graine {g}");
        let e = b.w.evts.iter().rposition(|e| e.genre == Genre::Bataille).unwrap();
        let k = b.comptoir.as_ref().unwrap().choix.iter().position(|k| k.mots.contains(T[t])).unwrap();
        b.ordonner(Ordre::Choisir(k));
        let miens: Vec<Pid> = b.corps.iter().filter(|c| b.camp_adverse(c.qui) == Some(false) && c.qui != moi).map(|c| c.qui).collect();
        let place = |b: &Bulle, p: Pid| b.corps_de(p).map_or((0, 0), |c| (c.x, c.y));
        let avant: Vec<_> = miens.iter().map(|&p| place(&b, p)).collect();
        let mut plante = false;
        for _ in 0..10 * TICS_PAR_SECONDE { b.tic(); plante |= b.fanions().iter().any(|f| f.1); }
        let bouge = miens.iter().zip(&avant).filter(|(&p, a)| (t != 1 || b.corps_de(p).is_some_and(|c| !c.en_combat())) && carre(place(&b, p), **a) > 300 * 300).count();
        if t == 1 { assert!(bouge <= miens.len() / 2, "graine {g} : {bouge} sur {} ont bougé", miens.len()); assert!(plante || b.forces().is_none()); }
        let mut reste = (0, 0);
        for _ in 0..JOUR / 2 { let Some(f) = b.forces() else { break }; reste = f; b.tic(); }
        assert!(b.forces().is_none(), "graine {g} : la bataille ne finit pas");
        assert!(!b.w.evts[e].texte.contains('<'));
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        let j = |t: &str| b.journal.iter().any(|x| x.1.contains(t));
        let eux = if j("ils plantent les talons") { 1 } else if j("il y a moins de monde") { 2 } else if j("ils regardent derrière eux") { 3 } else { 0 };
        Some((t, eux, j("Le champ est à vous"), bouge > 3, reste.0 as i32 - reste.1 as i32))
    });
    let (mut s, mut bouge, mut reste) = ([[(0u32, 0u32); 4]; 4], [0; 4], [[0; 4]; 4]);
    for (t, e, gagne, b, r) in fils.into_iter().flatten() { s[t][e].0 += gagne as u32; s[t][e].1 += 1; bouge[t] += b as u32; reste[t][e] += r; }
    eprintln!("gagnées sur livrées, foncer/serrer/côté/reculer contre les mêmes : {s:?} ; ceux qui restent, les nôtres moins les leurs : {reste:?} ; ont bougé tout de suite {bouge:?}");
    assert!(s.iter().all(|l| l.iter().map(|x| x.1).sum::<u32>() >= 4) && bouge[0] > 0 && bouge[2] > 0);
}

/// La mort rate parfois son coup : on se réveille chez quelqu'un, avec un membre, de l'or ou un ami en moins. Sur la route, on nous porte au village. Et la chance s'use.
#[test]
fn on_revient_de_loin() {
    let fils = ensemble(1..=16, |g| {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let mut n = [0; 5];
        if g % 2 == 0 {
            let c = b.plan.sorties[0].1;
            for t in 0..JOUR { if b.route.is_some() || !b.w.vivant(moi) { break; } if t % 100 == 0 { b.ordonner(if b.exigence().is_some() { Ordre::Payer } else { Ordre::Aller(c.0 * CASE, c.1 * CASE) }); } b.tic(); }
        }
        for fois in 0..12 {
            let route = b.route.is_some();
            let (sante, evts) = (b.w.personnes[moi].membres, b.w.evts.len());
            let c = b.corps.iter_mut().find(|c| c.qui == moi).unwrap();
            // Exsangue, une jambe et un bras hors d'usage.
            (c.sante.sang, c.sante.saigne) = (1, 90);
            for _ in 0..200 { b.tic(); if !b.w.vivant(moi) || b.w.evts[evts..].iter().any(|e| e.titre.contains("revient de loin") && e.acteurs[0].1 == moi) { break; } }
            if !b.w.vivant(moi) { n[4] += (fois > 0) as u32; break; }
            let e = (evts..b.w.evts.len()).find(|&e| b.w.evts[e].titre.contains("revient de loin")).unwrap_or_else(|| panic!("graine {g} : ni mort ni sauvé"));
            let ami = b.w.evts[e].acteurs[1].1;
            assert!(b.w.vivant(ami) || b.w.personnes[ami].evt_mort.is_some_and(|m| m > e), "graine {g} : veillé par un mort");
            assert!(b.route.is_none() && b.journal.iter().any(|j| j.1.starts_with("On t'a cru mort")), "graine {g} : pas ramené au village");
            n[0] += 1;
            n[1] += route as u32;
            n[2] += (b.w.personnes[moi].membres != sante) as u32;
            n[3] += b.w.dettes.iter().any(|d| d.evt == e && d.de.qui == moi && d.a.qui == ami) as u32;
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
            // Ce que la chronique dit perdu l'est aussi sur le corps.
            for (k, m) in [Membre::BrasG, Membre::BrasD, Membre::JambeG, Membre::JambeD].into_iter().enumerate() { assert_eq!(b.corps_de(moi).unwrap().sante.perdu(m), b.w.personnes[moi].membres[k] == Moignon::Perdu, "graine {g} : {m:?}"); }
            if b.captif.is_some() { break; }
        }
        n
    });
    let mut s = [0; 5];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..5 { s[i] += n[i]; } }
    eprintln!("sauvé, depuis la route, un membre perdu, une dette, mort plus tard : {s:?}");
    assert!(s[0] > 10 && s[1..].iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}
