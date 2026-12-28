//! Les lois de la bulle : un lieu vu de près reste fidèle à la chronique, et se rejoue à l'identique.
#![allow(clippy::possible_missing_else)] // Le style compact enchaîne les gardes sur une même ligne.

use chronique::{bulle::{affaires::*, besoins::*, combat::*, defaites::*, partie::*, plan::*, *}, modele::*, sim, vivant::empreinte};

fn monde(graine: u64, annees: i32) -> Monde {
    let mut w = sim::creer(Config { graine, annees: 200, population: 500 });
    w.avancer(annees * 12);
    w
}

fn peuple(w: &Monde) -> Lid { (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap() }
/// De l'or pour p, pris aux maisons, de la plus riche à la plus pauvre.
fn enrichir(w: &mut Monde, p: Pid, mut n: i64) {
    let mut v: Vec<Mid> = (0..w.maisons.len()).collect();
    v.sort_by_key(|&m| (-w.maisons[m].or, m));
    for m in v { n -= w.payer(Bourse::Maison(m), Bourse::Personne(p), n); }
}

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

fn des_journees_tranquilles(g: u64) -> bool {
    let w = monde(g, 50);
    let l = peuple(&w);
    let mut b = Bulle::new(w, l);
    let mut dehors = [0; 24];
    for _ in 0..JOUR * 6 {
        b.tic();
        if b.captif.is_some() || b.lieu != l || b.route.is_some() { return false; }
        for c in &b.corps {
            let k = (c.x.div_euclid(CASE), c.y.div_euclid(CASE));
            assert!(b.plan.sol(k).passe(), "{} est dans un mur, en {k:?}", b.w.nom(c.qui));
            assert!(b.w.vivant(c.qui));
        }
        if b.tic.is_multiple_of(JOUR / 24) {
            let h = b.heure().0 as usize;
            dehors[h] += b.corps.iter().filter(|c| c.dedans.is_none()).count();
            // À midi, ceux que la chronique dit ici sont bien là.
            if h == 12 { for &p in &b.w.par_lieu[l] { assert!(b.corps_de(p).is_some() || b.w.dans_les_bois(p), "{} manque", b.w.nom(p)); } }
        }
    }
    // Un joueur assommé dort parfois un jour entier : on compte les jours passés, pas les tics joués.
    assert_eq!(b.w.date - AN_DEBUT * 12, 50 * 12 - 1 + ((b.tic - JOUR / 8) / JOUR) as i32, "une journée vaut un mois");
    assert!(dehors[2] <= 6 + 6 && dehors[10] > 6 * 8, "dehors, heure par heure : {dehors:?}");
    true
}

#[test]
fn memes_ordres_meme_partie() {
    let jouer = || {
        let w = monde(3, 30);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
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

/// Un captif essaie tour à tour tout ce qu'on lui propose.
fn captif(b: &mut Bulle) -> bool {
    let Some(k) = b.captif else { return false };
    // La grille est ouverte : on court vers la porte.
    if k.en_fuite { if let Some(m) = b.plan.premier(Usage::Manoir).filter(|_| b.tic % 100 < 60 && !b.a_terre(b.moi)) { let c = b.plan.batiments[m].porte; b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE)); } return true; }
    if let Some(n) = b.comptoir.as_ref().map(|c| c.choix.len()) { b.ordonner(Ordre::Choisir((b.tic / 700) as usize % n)); }
    true
}

/// Quelqu'un qui cherche les ennuis : il frappe le plus proche, se panse, fouille, et revient s'il meurt.
fn querelleur(b: &mut Bulle, cible: &mut Option<Pid>) {
    let moi = b.moi;
    if captif(b) { return; }
    if !b.w.vivant(moi) { *cible = None; return b.ordonner(Ordre::Renaitre); }
    let c = b.corps_de(moi).unwrap().clone();
    if b.a_terre(moi) || c.en_combat() || c.occupe() { return; }
    if c.sante.saigne > 0 { return b.ordonner(Ordre::Panser(moi)); }
    if b.exigence().is_some() && b.tic % 200 < 100 { return b.ordonner(Ordre::Payer); }
    if !b.bande.is_empty() && b.tic % 700 < 100 { let q = if b.mene == moi { b.bande[0] } else { moi }; return b.ordonner(Ordre::Mener(q)); }
    if let Some(q) = cible.take().filter(|&q| b.a_terre(q)) { return b.ordonner(if q % 2 == 0 { Ordre::Fouiller(q) } else { Ordre::Attaquer(q) }); }
    *cible = b.corps.iter().filter(|k| k.qui != moi && k.dedans.is_none() && b.w.adulte(k.qui)).min_by_key(|k| ((k.x - c.x).pow(2) + (k.y - c.y).pow(2), k.qui)).map(|k| k.qui);
    if let Some(q) = *cible { b.ordonner(Ordre::Attaquer(q)); }
}

#[test]
fn la_violence_respecte_les_lois_du_monde() {
    let fils: Vec<_> = (1..=6).map(|g| std::thread::spawn(move || {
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
    })).collect();
    let (mut rixes, mut morts, mut chutes) = (0, 0, 0);
    for f in fils { let r = f.join().unwrap(); rixes += r.0; morts += r.1; chutes += r.2; }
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
    let fils: Vec<_> = (1..=8).map(|g| std::thread::spawn(move || {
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
        b.tic();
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
            if sonne { assert!(pas == 0.0, "{} marche sans connaissance", b.w.nom(c.qui)); }
            match c.sante.jambes_perdues() { 1 => { assert!(pas < 10.0, "graine {g}, tic {t} : {} va de {:?} à {:?} (pas {pas}), {:?} puis {:?}, {:?}", b.w.nom(c.qui), (c.x, c.y), (d.x, d.y), c.sante, d.sante, d.fait); boite |= pas > 0.0; } 2 => { assert!(pas <= 5.0); rampe |= pas > 0.0; } _ => {} }
            releve |= sonne && d.sante.sonne == 0;
            panse |= c.sante.saigne > 1 && d.sante.saigne == 0;
            for m in MEMBRES { assert!(d.sante.vie(m) <= m.plein() && d.sante.vie(m) >= -m.plein()); }
        }
    }
    [boite, rampe, releve, panse]
    })).collect();
    let vus = fils.into_iter().map(|f| f.join().unwrap()).fold([0; 4], |a, v| std::array::from_fn(|i| a[i] + v[i] as u32));
    let [boite, rampe, releve, panse] = vus.map(|n| n > 0);
    eprintln!("mondes où l'on boite, rampe, se relève, se panse : {vus:?}");
    assert!(boite && rampe && releve && panse, "boite {boite}, rampe {rampe}, relevé {releve}, pansé {panse}");
}

/// Une vengeance vient de la chronique, met des mois à venir, et se joue devant le joueur : jamais dans son dos.
#[test]
fn le_passe_revient_en_personne() {
    let fils: Vec<_> = (1..=60).map(|g| std::thread::spawn(move || {
        let w = monde(g, 40);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (debut, mut tueur, mut vus) = (b.w.evts.len(), None, [0; 5]);
        for t in 0..JOUR * 14 {
            let moi = b.moi;
            if t % 60 == 0 && !captif(&mut b) {
                if !b.w.vivant(moi) { let suite = b.bande.iter().copied().find(|&q| b.w.vivant(q) && b.corps_de(q).is_some()); b.ordonner(Ordre::Renaitre); assert!(suite.is_none_or(|q| b.moi == q)); tueur = None; continue; }
                b.w.personnes[moi].traits.armes = 95;
    b.w.personnes[moi].manteau = true;
                // De quoi payer ceux qui voudraient suivre.
                if b.w.personnes[moi].or < 20 { let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap(); b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 20); }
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
    })).collect();
    let vus = fils.into_iter().map(|f| f.join().unwrap()).fold([0; 5], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("brigands, vengeurs, reconnaissants, compagnons, justice : {vus:?}");
    assert!(vus.iter().all(|&n| n > 0), "{vus:?}");
}

fn dossier(nom: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("chronique-{nom}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn jouer(b: &mut Bulle, tics: u64) { let mut cible = None; for t in 0..tics { if t % 100 == 0 { querelleur(b, &mut cible); } if t == tics / 2 { b.ordonner(Ordre::Attendre); } b.tic(); } }

#[test]
fn une_partie_se_sauve_et_se_reprend() {
    let d = dossier("parties");
    let depart = Depart { graine: 5, annees: 20, lieu: 2, qui: None };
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
    const TEMOIN: (u32, u64) = (23, 12611124197054287644);
    let w = monde(7, 30);
    let l = peuple(&w);
    let mut b = Bulle::new(w, l);
    jouer(&mut b, JOUR * 3);
    assert_eq!((REGLES, b.empreinte()), TEMOIN);
}

/// On peut faire le tour du monde à pied, avec tout ce que la route réserve, sans que le monde y perde rien.
#[test]
fn on_voyage_de_village_en_village() {
    let fils: Vec<_> = (1..=8).map(|g| std::thread::spawn(move || {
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
        (vus.len(), arrivees)
    })).collect();
    let r: Vec<_> = fils.into_iter().map(|f| f.join().unwrap()).collect();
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

fn batiment(b: &Bulle, u: Usage) -> usize { b.plan.batiments.iter().position(|x| x.usage == u).unwrap_or(0) }
/// Marche jusqu'à ce bâtiment, puis prend le premier choix qui contient ces mots.
fn commander(b: &mut Bulle, u: Usage, mots: &str) -> bool {
    // Un hameau n'a pas tout.
    if b.plan.batiments.iter().all(|x| x.usage != u) { return false; }
    b.ordonner(Ordre::Entrer(batiment(b, u)));
    for _ in 0..3000 { b.tic(); if b.comptoir.is_some() { break; } }
    let k = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|k| k.mots.contains(mots)));
    if let Some(k) = k { b.ordonner(Ordre::Choisir(k)); }
    k.is_some()
}

#[test]
fn on_travaille_on_mange_on_s_equipe() {
    // Des jours de printemps où personne ne vient nous vider les poches.
    let (mut b, avant, gagne, total, vus, tombe) = (10..120).find_map(|g| {
        let mut w = monde(g, 50);
        w.avancer(4);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let avant = b.w.personnes[b.moi].or;
        b.ordonner(Ordre::Travailler);
        for _ in 0..5000 { b.tic(); }
        let (moi, total) = (b.moi, b.w.or_total());
        let gagne = b.w.personnes[moi].or;
        // Un jour sans manger se sent, deux affaiblissent, quatre font tomber sans tuer.
        let (mut vus, mut tombe) = ([false; 3], false);
        for _ in 0..JOUR * 4 { b.tic(); if b.faim(moi) < 3 { vus[b.faim(moi) as usize] = true; } tombe |= b.a_terre(moi); }
        (!b.journal.iter().any(|j| j.1.contains("rigand") || j.1.contains("te met à terre") || j.1.contains("neige") || j.1.contains("plus de quoi te payer"))).then_some((b, avant, gagne, total, vus, tombe))
    }).expect("des journées calmes");
    let moi = b.moi;
    assert!(gagne > avant, "dix heures de travail n'ont rien rapporté : {:?}", b.journal);
    assert!(vus == [true; 3] && tombe && b.w.vivant(moi));
    while b.a_terre(moi) || b.heure().0 != 9 { b.tic(); }
    // Tout s'achète avec l'or des autres : rien ne se crée.
    for m in 0..b.w.maisons.len() { let n = 200 - b.w.personnes[moi].or; b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), n); }
    for l in 0..b.w.lieux.len() { let n = 200 - b.w.personnes[moi].or; b.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), n); }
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
    for m in 0..b.w.maisons.len() { let n = 20 - b.w.personnes[moi].or; b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), n.max(0)); }
    let jour = b.tic / JOUR;
    assert!(commander(&mut b, Usage::Taverne, "dormir") && b.heure().0 == 7 && b.tic / JOUR == jour + 1);
    assert_eq!(b.w.or_total(), total + b.w.or_frappe - (total - b.w.or_initial));
}

/// Une prime se gagne : la bande est vraiment sur la route, et la victoire se raconte.
#[test]
fn une_prime_se_merite() {
    let fils: Vec<_> = (1..=12).map(|g| std::thread::spawn(move || {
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
    })).collect();
    let r = fils.into_iter().map(|f| f.join().unwrap()).fold((0, 0), |a, x| (a.0 + x.0, a.1 + x.1));
    eprintln!("primes acceptées et touchées : {r:?}");
    assert!(r.0 > 3 && r.1 > 0, "{r:?}");
}

/// Quelqu'un qui court les routes avec de l'or, et refuse de payer.
fn bravache(b: &mut Bulle) {
    let moi = b.moi;
    if !b.w.vivant(moi) { return b.ordonner(Ordre::Renaitre); }
    if captif(b) || b.a_terre(moi) || b.corps_de(moi).unwrap().en_combat() { return; }
    let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap();
    if b.w.personnes[moi].or == 0 { b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 5); }
    if let Some(q) = b.menace() { return b.ordonner(Ordre::Attaquer(q)); }
    let s = match b.route { Some((_, vers)) => vers, None => b.plan.sorties[(b.tic / 5000) as usize % b.plan.sorties.len()].0 };
    let c = b.plan.sorties.iter().find(|x| x.0 == s).unwrap().1;
    b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE));
}

/// Perdre ouvre une suite : le cachot, les brigands, une main tendue. Et ce qu'on y laisse ne repousse pas.
#[test]
fn perdre_n_est_pas_la_fin() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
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
    })).collect();
    let v = fils.into_iter().map(|f| f.join().unwrap()).fold([0; 9], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("cachots, enlèvements, libérations, recueillis, évasions, duels, mutilés, dont le joueur : {:?}", &v[..8]);
    assert!(v[..7].iter().all(|&n| n > 0), "{v:?}");
}

/// Une bande marche, mange, se bat et se défait ; un marchand escorté paie à l'arrivée.
#[test]
fn une_bande_a_sa_vie() {
    let fils: Vec<_> = (1..=40).map(|g| std::thread::spawn(move || {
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
                    let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap();
                    if b.w.personnes[moi].or < 30 { b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 60); }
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
    })).collect();
    let v: Vec<[u32; 7]> = fils.into_iter().map(|f| f.join().unwrap()).collect();
    let s: [u32; 7] = v.iter().fold([0; 7], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("bandes (la plus grande), escortes, payées, disputes, vieux comptes, morts, amitiés : {:?} {s:?}", v.iter().map(|v| v[0]).collect::<Vec<_>>());
    assert!(v.iter().any(|v| v[0] >= 3) && s.iter().all(|&n| n > 0));
}

/// Le prochain village sur le chemin le plus court.
fn vers(w: &Monde, de: Lid, a: Lid) -> Lid {
    let mut d = vec![usize::MAX; w.lieux.len()];
    let mut file = std::collections::VecDeque::from([a]);
    d[a] = 0;
    while let Some(l) = file.pop_front() { for &v in &w.lieux[l].voisins { if d[v] == usize::MAX { d[v] = d[l] + 1; file.push_back(v); } } }
    w.lieux[de].voisins.iter().copied().min_by_key(|&v| (d[v], v)).unwrap()
}

/// Quelqu'un qui parle à tout le monde, accepte tout, et tient parole.
fn aventurier(b: &mut Bulle, t: u64, prises: &mut std::collections::BTreeMap<String, u32>) {
    let moi = b.moi;
    if !b.w.vivant(moi) { return b.ordonner(Ordre::Renaitre); }
    if captif(b) || b.a_terre(moi) || b.corps_de(moi).unwrap().en_combat() || b.corps_de(moi).unwrap().occupe() { return; }
    b.w.personnes[moi].traits.armes = 90;
    if b.corps_de(moi).unwrap().sante.saigne > 0 { return b.ordonner(Ordre::Panser(moi)); }
    if let Some(q) = b.menace() { return b.ordonner(Ordre::Attaquer(q)); }
    let h = b.heure().0;
    if let Some(c) = b.comptoir.clone() {
        let or = b.w.personnes[moi].or;
        let mots = ["agenouiller", "dénoncer", "battre pour la maison", "au service", "monnayer", "promettre", "porter la lettre", "retenir ce nom", "braises", "manger"];
        let k = mots.iter().filter(|m| **m != "manger" || b.faim(moi) > 0).find_map(|m| c.choix.iter().position(|k| k.prix <= or && k.mots.contains(m)).map(|k| (k, m.to_string())));
        return match k { Some((k, m)) => { *prises.entry(m).or_default() += 1; b.ordonner(Ordre::Choisir(k)) } None => b.ordonner(Ordre::Arreter) };
    }
    let but = b.missions.iter().find(|_| true).copied();
    let l = but.map(|m| b.w.personnes[if m.faite.is_some() { m.de } else { m.vers }].lieu);
    if b.route.is_some() || l.is_some_and(|l| l != b.lieu) || t % 24000 > 20000 {
        let s = match b.route { Some((_, v)) => v, None => l.filter(|&l| l != b.lieu).map_or(b.plan.sorties[(t / 24000) as usize % b.plan.sorties.len()].0, |l| vers(&b.w, b.lieu, l)) };
        let c = b.plan.sorties.iter().find(|x| x.0 == s).unwrap().1;
        return b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE));
    }
    if let Some(m) = but {
        let q = if m.faite.is_some() { m.de } else { m.vers };
        if b.corps_de(q).is_some_and(|c| c.dedans.is_none()) && (9..18).contains(&h) { if t.is_multiple_of(300) { b.ordonner(if m.quoi == Demande::Venger && m.faite.is_none() { Ordre::Attaquer(q) } else { Ordre::Parler(q) }); } return; }
    }
    if t.is_multiple_of(2500) && (8..20).contains(&h) { if let Some(m) = b.plan.batiments.iter().position(|x| x.usage == Usage::Manoir) { return b.ordonner(Ordre::Entrer(m)); } }
    if t.is_multiple_of(5000) && b.faim(moi) > 0 { let v = batiment(b, Usage::Taverne); return b.ordonner(Ordre::Entrer(v)); }
    if t.is_multiple_of(400) { if let Some(q) = b.corps.iter().filter(|k| k.dedans.is_none() && k.qui != moi && b.w.adulte(k.qui)).map(|k| k.qui).nth((t / 400 % 12) as usize) { b.ordonner(Ordre::Parler(q)); } }
}

#[test]
fn on_pese_sur_la_chronique() {
    let fils: Vec<_> = (1..=12).map(|g| std::thread::spawn(move || {
        let w = monde(g, 45);
        let l = if g % 2 == 0 { peuple(&w) } else { w.maisons[w.lieux[0].proprietaire].siege };
        let mut b = Bulle::new(w, l);
        let (debut, mut prises) = (b.w.evts.len(), std::collections::BTreeMap::new());
        for t in 0..JOUR * 25 { if t % 100 == 0 { aventurier(&mut b, t, &mut prises); } b.tic(); }
        let w = &b.w;
        assert_eq!(w.or_total(), w.or_initial + w.or_frappe);
        for (i, e) in w.evts.iter().enumerate().skip(debut) {
            assert!(e.causes.iter().all(|&c| c < i), "graine {g} : « {} »", e.titre);
            assert!(!e.texte.contains('<') && !e.texte.contains('>'), "tournure mal remplie : {}", e.texte);
            for &(r, p) in &e.acteurs { if r == Role::Acteur { assert!(w.personnes[p].evt_mort.is_none_or(|m| m >= i), "graine {g} : un mort agit dans « {} »", e.titre); } }
        }
        for (mot, cle) in [("Une lettre ", "* lettres remises"), (" venge ", "* vengeances"), (" adoubé", "* adoubements"), (" fait chanter ", "* chantages"), ("soulève les esprits", "* harangues"), (" prévient ", "* trahisons")] {
            *prises.entry(cle.into()).or_default() += w.evts[debut..].iter().filter(|e| e.titre.contains(mot)).count() as u32;
        }
        // Une révolte soufflée par le joueur le cite parmi ses causes.
        *prises.entry("* révoltes nées de nous".into()).or_default() += w.evts[debut..].iter().filter(|e| e.genre == Genre::Revolte && e.causes.iter().any(|&c| w.evts[c].titre.contains("soulève les esprits"))).count() as u32;
        prises
    })).collect();
    let mut s = std::collections::BTreeMap::<String, u32>::new();
    for f in fils { for (k, n) in f.join().unwrap() { *s.entry(k).or_default() += n; } }
    eprintln!("ce qu'on a choisi, et ce qui en reste : {s:?}");
    for k in ["* lettres remises", "* vengeances", "* chantages", "* harangues", "* révoltes nées de nous", "au service", "dénoncer"] { assert!(s.get(k).is_some_and(|&n| n > 0), "{k} : jamais vu"); }
}

/// Une vraie bataille : ceux qui y meurent sont morts, et la guerre en dépend.
#[test]
fn une_bataille_se_livre() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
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
    })).collect();
    let mut s = [0; 8];
    for f in fils { let n = f.join().unwrap(); for i in 0..8 { s[i] += n[i]; } }
    eprintln!("batailles, prisons, morts, meurtres, désertions, gagnées, perdues, nos morts : {s:?}");
    assert!(s[0] >= 4 && s[2] > 0 && s[3] == 0 && s[4] > 0 && s[5] > 0 && s[6] > 0);
}

/// Quelqu'un qui veut un toit, des champs, une famille, et qui a de quoi.
fn casanier(b: &mut Bulle, t: u64) {
    let moi = b.moi;
    if !b.w.vivant(moi) { return b.ordonner(Ordre::Renaitre); }
    if captif(b) || b.a_terre(moi) || b.corps_de(moi).unwrap().en_combat() || b.corps_de(moi).unwrap().occupe() { return; }
    if let Some(q) = b.menace() { return b.ordonner(Ordre::Attaquer(q)); }
    if b.route.is_some() { let c = b.plan.sorties[0].1; return b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE)); }
    let or = b.w.personnes[moi].or;
    if let Some(c) = b.comptoir.clone() {
        let mots = ["acheter cette maison", "acheter un champ", "en mariage", "soirée ensemble", "manger", "cuisiner", "dormir"];
        let k = mots.iter().filter(|m| !["manger", "cuisiner"].contains(m) || b.faim(moi) > 0).find_map(|m| c.choix.iter().position(|k| k.prix <= or && k.mots.contains(m)));
        return b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
    }
    let h = b.heure().0;
    if t.is_multiple_of(1500) && (b.foyer.is_none() || b.faim(moi) > 0 || h > 20) {
        let v: Vec<usize> = (0..b.plan.batiments.len()).filter(|&k| b.plan.batiments[k].usage == Usage::Logis).collect();
        let k = b.foyer.and(b.chez_nous()).unwrap_or(v[(t / 1500) as usize % v.len()]);
        return b.ordonner(Ordre::Entrer(k));
    }
    if t.is_multiple_of(300) && b.w.personnes[moi].conjoint.is_none() && (9..20).contains(&h) {
        let libre = |p: Pid| p != moi && b.w.adulte(p) && b.w.personnes[p].conjoint.is_none() && b.w.personnes[p].maison.is_none() && b.w.femme(p) != b.w.femme(moi) && b.w.opinion(p, moi) > -5 && b.w.age(p) < 38;
        if let Some(q) = b.corps.iter().filter(|c| c.dedans.is_none() && libre(c.qui)).map(|c| c.qui).max_by_key(|&q| (b.w.opinion(q, moi), (q as u64 * 7 + t / 3000) % 13)) { b.ordonner(Ordre::Parler(q)); }
    }
}

#[test]
fn on_fonde_un_foyer_et_il_continue() {
    let fils: Vec<_> = (1..=24).map(|g| std::thread::spawn(move || {
        let jouer = |jours: u64| {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            // De quoi s'établir, pris au village : l'or ne naît pas ici.
            b.w.personnes[b.moi].or += 100;
            b.w.lieux[l].or -= 100;
            let mut n = [0u32; 5];
            let mut t = 0;
            while t < JOUR * jours {
                if t % 100 == 0 { casanier(&mut b, t); }
                b.tic();
                t += 1;
            }
            let x = &b.w.personnes[b.moi];
            n[0] = b.foyer.is_some() as u32;
            n[1] = b.foyer.is_some_and(|f| f.terres > 0) as u32;
            n[2] = x.conjoint.is_some() as u32;
            // Des années passent, la famille grandit.
            b.w.avancer(12 * 8);
            let x = &b.w.personnes[b.moi];
            n[3] = x.enfants.len() as u32;
            if let Some(&u) = x.unions.first() { let e = b.w.evts.iter().find(|e| e.genre == Genre::Mariage && e.acteurs.iter().any(|a| a.1 == u) && e.acteurs.iter().any(|a| a.1 == b.moi)).unwrap(); for p in [b.moi, u] { assert!(e.date - b.w.personnes[p].naissance >= 18 * 12, "graine {g} : marié trop jeune"); } }
            let (heritier, foyer) = (b.heritier(), b.foyer.map(|f| (f.lieu, f.terres)));
            // Le grand âge finit par l'emporter.
            b.w.personnes[b.moi].naissance -= 70 * 12;
            for _ in 0..400 { if b.w.vivant(b.moi) { b.w.avancer(1); } }
            assert!(!b.w.vivant(b.moi), "graine {g} : le joueur ne vieillit pas");
            let heritier = b.heritier().or(heritier);
            b.ordonner(Ordre::Renaitre);
            if b.w.vivant(heritier.unwrap_or(0)) && heritier.is_some() && b.bande.is_empty() && b.moi == heritier.unwrap() {
                n[4] = 1;
                assert!(b.w.adulte(b.moi), "graine {g} : on ne joue pas un enfant");
                assert_eq!(b.foyer.map(|f| (f.lieu, f.terres)), foyer, "graine {g} : le toit se transmet");
            }
            for _ in 0..JOUR { b.tic(); }
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe, "graine {g} : l'or");
            assert!(b.vies.len() >= 2);
            for v in 0..b.vies.len() { let r = b.recit(v); assert!(r.starts_with("LA VIE") && !r.contains('{') && !r.contains('<'), "graine {g} : {r}"); }
            (n, b.recit(0), empreinte(&b.w))
        };
        let a = jouer(30);
        if g == 1 { assert_eq!(a.2, jouer(30).2, "mêmes ordres, même famille"); }
        a
    })).collect();
    let mut s = [0; 5];
    for (g, f) in fils.into_iter().enumerate() { let (n, r, _) = f.join().unwrap(); for i in 0..5 { s[i] += n[i]; } if g < 3 { eprintln!("graine {} {n:?}\n{r}", g + 1); } }
    eprintln!("graines : maisons, terres, mariages, enfants, héritages : {s:?}");
    assert!(s.iter().all(|&n| n > 0));
}

/// Le don se voit, se paie, soigne, effraie, et finit par emporter la raison.
#[test]
fn le_don_se_paie() {
    let fils: Vec<_> = (1..=10).map(|g| std::thread::spawn(move || {
        let jouer = || {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            // Sans le don, rien ne vient.
            b.ordonner(Ordre::Invoquer(None));
            assert!(b.comptoir.is_none());
            // Le joueur et quelques autres le portent.
            let elus: Vec<Pid> = std::iter::once(b.moi).chain(b.w.par_lieu[l].iter().copied().filter(|&p| b.w.adulte(p)).step_by(9)).collect();
            for p in elus { b.w.personnes[p].genes = 2; b.w.personnes[p].don = Don::Cache; }
            let (debut, mut n) = (b.w.evts.len(), [0u32; 6]);
            for t in 0..JOUR * 12 {
                if t % 100 == 0 {
                    let moi = b.moi;
                    if !b.w.vivant(moi) { b.ordonner(Ordre::Renaitre); b.w.personnes[b.moi].don = Don::Cache; }
                    else if captif(&mut b) || b.a_terre(moi) || b.corps_de(moi).unwrap().dedans.is_some() {}
                    else if let Some(c) = b.comptoir.clone() {
                        let mots = ["feu", "refermer", "rendre", "ce que tu es", "maudire"];
                        let k = mots.iter().filter(|m| **m != "maudire" || t > JOUR * 8).find_map(|m| c.choix.iter().position(|k| k.mots.contains(m)));
                        let avant = b.w.personnes[moi].usure;
                        b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                        if b.w.personnes[moi].usure > avant { n[0] += 1; }
                    } else if t % 1500 == 0 {
                        let (x, y) = { let c = b.corps_de(moi).unwrap(); (c.x, c.y) };
                        let q = b.menace().or(b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.adulte(c.qui)).min_by_key(|c| ((c.x - x).pow(2) + (c.y - y).pow(2), c.qui)).map(|c| c.qui));
                        b.ordonner(Ordre::Invoquer(q));
                    } else if t % 1500 == 700 { if let Some(q) = b.corps.iter().filter(|c| c.dedans.is_none() && b.sait_mage(c.qui) && c.qui != moi).map(|c| c.qui).next() { b.ordonner(Ordre::Parler(q)); } }
                }
                b.tic();
            }
            let w = &b.w;
            assert_eq!(w.or_total(), w.or_initial + w.or_frappe);
            for (i, e) in w.evts.iter().enumerate().skip(debut) {
                assert!(e.causes.iter().all(|&c| c < i), "graine {g} : « {} »", e.titre);
                assert!(!e.texte.contains('<') && !e.texte.contains('>'), "tournure mal remplie : {}", e.texte);
                for (k, m) in [(1, "appelle le feu"), (2, "par le don"), (3, "La terre maudite"), (4, "La nuit de folie"), (5, "de sorcellerie")] { n[k] += e.titre.contains(m) as u32; }
                // Le feu ne tombe jamais sur un enfant.
                if e.genre == Genre::Folie || e.titre.contains("appelle le feu") { for &(r, p) in &e.acteurs { if r != Role::Acteur && e.acteurs[0].1 != p && b.vies.iter().any(|v| v.qui == e.acteurs[0].1) { assert!(e.date - w.personnes[p].naissance >= 18 * 12); } } }
            }
            (n, b.empreinte())
        };
        let a = jouer();
        if g == 1 { assert_eq!(a, jouer(), "mêmes ordres, même feu"); }
        a.0
    })).collect();
    let mut s = [0; 6];
    for f in fils { let n = f.join().unwrap(); for i in 0..6 { s[i] += n[i]; } }
    eprintln!("sorts du joueur, feux, soins, terres maudites, folies, accusations : {s:?}");
    assert!(s.iter().all(|&n| n > 0));
}

/// Quelqu'un qui a de l'or, une route sous les pieds, et une idée.
fn batisseur(b: &mut Bulle, t: u64) {
    let moi = b.moi;
    if !b.w.vivant(moi) { return b.ordonner(Ordre::Renaitre); }
    if captif(b) || b.a_terre(moi) || b.corps_de(moi).unwrap().en_combat() || b.corps_de(moi).unwrap().occupe() { return; }
    if let Some(q) = b.menace() { return b.ordonner(Ordre::Attaquer(q)); }
    let (or, h) = (b.w.personnes[moi].or, b.heure().0);
    if let Some(c) = b.comptoir.clone() {
        let mots: &[&str] = &["fonder un hameau", "un toit", "manger", "cuisiner", "dormir"];
        let finis = b.w.lieux[b.lieu].hameau.as_ref();
        // Tout, dans l'ordre, puis encore des maisons et des champs.
        let voulu = finis.map(|h| Edifice::TOUS.into_iter().find(|&e| h.compte(e) == 0 && h.chantiers.iter().all(|c| c.quoi != e) || e == Edifice::Maison && h.compte(e) + h.chantiers.len() < 4 || e == Edifice::Champ && h.compte(e) < 3).unwrap_or(Edifice::Maison).nom());
        let k = mots.iter().copied().chain(voulu.filter(|_| b.w.lieux[b.lieu].hameau.as_ref().unwrap().chantiers.is_empty())).find_map(|m| c.choix.iter().position(|k| k.prix <= or && k.mots.contains(m) && (!["manger", "cuisiner"].contains(&m) || b.faim(moi) > 0)));
        return b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
    }
    if b.mon_hameau().is_none() {
        if let Some((_, vers)) = b.route {
            // La place est prise : on va voir plus loin.
            if !b.journal.iter().rev().take(3).any(|j| j.1.starts_with("Trop près")) { return b.ordonner(Ordre::Batir); }
            let c = b.plan.sorties.iter().find(|s| s.0 == vers).unwrap_or(&b.plan.sorties[0]).1;
            return b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE));
        }
        // Une route où personne n'a encore planté de piquet.
        let libre = b.plan.sorties.iter().find(|s| b.w.lieux[s.0].hameau.is_none() && b.w.etape(b.lieu, s.0) == s.0);
        let c = libre.unwrap_or(&b.plan.sorties[(t / JOUR) as usize % b.plan.sorties.len()]).1;
        return b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE));
    }
    let chez = b.mon_hameau().unwrap();
    // Deux jours sur quatre au hameau, le reste à chercher du monde au village.
    let but = if t / JOUR % 4 < 2 { chez } else { b.w.lieux[chez].hameau.as_ref().unwrap().entre.0 };
    if b.route.is_some() || b.lieu != but {
        let s = b.plan.sorties.iter().find(|s| s.0 == but || b.route.is_none() && b.w.etape(b.lieu, s.0) == but).unwrap_or(&b.plan.sorties[0]).1;
        return b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE));
    }
    // Les mains bleues, on rentre avant de tomber.
    if b.transi(moi) > 0 { if t.is_multiple_of(500) { b.ordonner(Ordre::Entrer(0)); } return; }
    if b.au_travail() { return; }
    if b.lieu == chez {
        if t.is_multiple_of(1500) && (b.faim(moi) > 0 || h > 20) { return b.ordonner(Ordre::Entrer(0)); }
        if t % 2000 == 100 { let (dx, dy) = [(-20, -20), (22, -18), (-24, 20), (20, 22), (-14, 30), (14, -32), (30, 14), (-32, -10)][(t / 2000) as usize % 8]; return b.ordonner(Ordre::Aller((60 + dx) * CASE, (60 + dy) * CASE)); }
        if t % 2000 == 1100 { return b.ordonner(Ordre::Batir); }
        if t % 2000 == 1300 && !b.plan.chantiers.is_empty() && (6..18).contains(&h) { b.ordonner(Ordre::Travailler); }
    } else if t.is_multiple_of(300) && (8..20).contains(&h) {
        let v: Vec<Pid> = b.corps.iter().filter(|c| c.dedans.is_none() && c.qui != moi && b.w.adulte(c.qui) && b.w.personnes[c.qui].maison.is_none()).map(|c| c.qui).collect();
        if !v.is_empty() { b.ordonner(Ordre::Parler(v[(t / 300) as usize % v.len()])); }
    }
}

/// De quoi bâtir, pris aux villages car l'or ne naît pas ici, et de quoi le défendre.
fn doter(b: &mut Bulle) {
    let moi = b.moi;
    for l in 0..b.w.lieux.len() { let n = b.w.lieux[l].or / 3; b.w.lieux[l].or -= n; b.w.personnes[moi].or += n; }
    b.w.personnes[moi].traits.armes = 95;
    let c = b.corps.iter_mut().find(|c| c.qui == moi).unwrap();
    (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles));
}

/// Un hameau naît sur une route, grandit de ses propres bras, nourrit son monde, et survit à son maître.
#[test]
fn on_batit_un_hameau() {
    let fils: Vec<_> = (1..=10).map(|g| std::thread::spawn(move || {
        let w = monde(g, 40);
        let l = peuple(&w);
        let avant: Vec<usize> = (0..w.lieux.len()).map(|l| Plan::new(&w, l).batiments.iter().filter(|b| b.usage != Usage::Manoir).count()).collect();
        let n0 = w.lieux.len();
        let mut b = Bulle::new(w, l);
        doter(&mut b);
        let debut = b.w.evts.len();
        let (mut formes, mut scene) = (0, u32::MAX);
        for t in 0..JOUR * 24 {
            if t % 100 == 0 { batisseur(&mut b, t); }
            b.tic();
            if b.scene != scene {
                scene = b.scene;
                if b.route.is_none() && b.lieu >= n0 { formes += 1; assert!(b.plan.ouvert(), "graine {g} : le hameau est coupé en deux"); }
            }
            if t % 50 == 0 { for c in b.corps.iter() { assert!(b.plan.sol((c.x.div_euclid(CASE), c.y.div_euclid(CASE))).passe(), "graine {g} : {} est dans un mur", b.w.nom(c.qui)); } }
        }
        // Les ordres seuls refont tout. La dot se redonne de la même façon.
        if g <= 2 {
            let mut c = Bulle::new(monde(g, 40), l);
            doter(&mut c);
            for &(t, o) in &b.ordres { while c.tic < t { c.tic(); } c.ordonner(o); }
            while c.tic < b.tic { c.tic(); }
            assert_eq!(b.empreinte(), c.empreinte(), "graine {g}");
        }
        // D'autres que nous fondent des hameaux : le nôtre est celui dont un de nos personnages a planté le piquet.
        let nous = |p: Pid| p == b.moi || b.vies.iter().any(|v| v.qui == p);
        let h = (n0..b.w.lieux.len()).find(|&l| nous(b.w.evts[b.w.lieux[l].hameau.as_ref().unwrap().fondation].acteurs[0].1)).unwrap_or_else(|| panic!("graine {g} : rien de fondé, lieu {} route {:?} hameau {} or {} vivant {} {:?}", b.lieu, b.route, b.w.lieux[b.lieu].hameau.is_some(), b.w.personnes[b.moi].or, b.w.vivant(b.moi), b.journal.iter().rev().take(4).collect::<Vec<_>>()));
        let compte = |b: &Bulle| { let x = b.w.lieux[h].hameau.as_ref().unwrap(); (x.batis.len(), b.w.par_lieu[h].len(), x.lits()) };
        let tot = compte(&b);
        // Dix ans passent sans qu'on y touche.
        let maitre = b.w.lieux[h].tenure.as_ref().unwrap().maitre;
        b.w.avancer(120);
        let tard = compte(&b);
        for (i, e) in b.w.evts.iter().enumerate().skip(debut) {
            assert!(e.causes.iter().all(|&c| c < i), "graine {g} : « {} »", e.titre);
            assert!(!e.texte.contains('<') && !e.texte.contains('>'), "tournure mal remplie : {}", e.texte);
        }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe, "graine {g} : l'or");
        for l in &b.w.lieux { assert!(l.or >= 0 && l.peuple > 0 && l.grenier >= 0); }
        let gens: Vec<Pid> = b.w.vivants.iter().copied().filter(|&p| b.w.personnes[p].lieu == h).collect();
        assert_eq!(b.w.par_lieu[h], gens, "graine {g} : l'index des habitants");
        // Les villages n'ont pas bougé d'une pierre, sauf là où un seigneur s'est installé.
        assert!((0..n0).filter(|&l| b.w.lieux[l].visage.bourg.is_none() && Plan::new(&b.w, l).batiments.iter().filter(|b| b.usage != Usage::Manoir).count() != avant[l]).count() <= 4, "graine {g}");
        // Quand son maître meurt, le hameau passe à l'héritier.
        let mut legs = 0;
        // En dix ans, il a pu le perdre.
        if maitre == b.moi && b.mon_hameau() == Some(h) && b.w.vivant(maitre) && b.bande.is_empty() {
            if b.heritier().is_none() {
                let e = b.w.vivants.iter().copied().find(|&p| b.w.adulte(p) && b.w.age(p) < 30 && b.w.personnes[p].maison.is_none() && p != maitre).unwrap();
                b.w.personnes[maitre].enfants.push(e);
            }
            b.w.personnes[maitre].naissance -= 70 * 12;
            for _ in 0..200 { if b.w.vivant(maitre) { b.w.avancer(1); } }
            let heritier = b.heritier();
            b.ordonner(Ordre::Renaitre);
            // Un héritier trop jeune peut mourir avant ses dix-huit ans, et le hameau est alors perdu pour nous.
            let suite = heritier == Some(b.moi);
            assert!(suite || heritier.is_none_or(|q| !b.w.vivant(q)), "graine {g}");
            assert_eq!(b.mon_hameau(), suite.then_some(h), "graine {g} : le hameau se transmet");
            legs = suite as u32;
            for _ in 0..JOUR { b.tic(); }
        }
        let histoire: Vec<String> = b.w.lieux[h].evts.iter().map(|&e| format!("{} : {}", date_txt(b.w.evts[e].date), chronique::export::Plume::new(&b.w).titre(e))).collect();
        (b.w.lieux[h].nom.clone(), tot, tard, formes, legs, histoire)
    })).collect();
    let r: Vec<_> = fils.into_iter().map(|f| f.join().unwrap()).collect();
    for (i, x) in r.iter().enumerate() { eprintln!("graine {} : {} (bâtis, âmes, lits) {:?}, dix ans après {:?}, {} formes, legs {}{}", i + 1, x.0, x.1, x.2, x.3, x.4, if i < 2 { format!("\n    {}", x.5.join("\n    ")) } else { String::new() }); }
    assert!(r.iter().filter(|x| x.1.0 >= 4).count() >= 6 && r.iter().filter(|x| x.1.1 >= 4).count() >= 5);
}

/// Refuser l'impôt amène des hommes et des torches. On les repousse deux fois et l'on est libre, ou l'on plie.
#[test]
fn on_tient_tete_au_seigneur() {
    let fils: Vec<_> = (1..=18).map(|g| std::thread::spawn(move || {
        let jouer = || {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            doter(&mut b);
            for t in 0..JOUR * 14 { if t % 100 == 0 { batisseur(&mut b, t); } b.tic(); }
            let mut n = [0u32; 8];
            let Some(h) = b.mon_hameau() else { return (n, 0) };
            let debut = b.w.evts.len();
            let mut siege = false;
            // Qui refuse l'impôt s'y prépare.
            { let moi = b.moi; b.w.personnes[moi].traits.armes = 70; if let Some(c) = b.corps.iter_mut().find(|c| c.qui == moi) { (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles)); } }
            for t in 0..JOUR * 40 {
                let moi = b.moi;
                if t % 60 == 0 && b.w.vivant(moi) && b.mon_hameau() == Some(h) && !captif(&mut b) && !b.a_terre(moi) {
                    let c = b.corps_de(moi).unwrap().clone();
                    if b.assiege() {
                        if !c.en_combat() { if let Some(q) = b.corps.iter().filter(|k| b.camp_adverse(k.qui) == Some(true) && k.sante.sonne == 0).min_by_key(|k| ((k.x - c.x).pow(2) + (k.y - c.y).pow(2), k.qui)).map(|k| k.qui) { b.ordonner(Ordre::Attaquer(q)); } }
                    } else if c.en_combat() || c.occupe() {} else if let Some(q) = b.menace() { b.ordonner(Ordre::Attaquer(q)); }
                    else if b.route.is_some() || b.lieu != h {
                        // Emmené loin, on rentre de village en village.
                        let bout = b.w.lieux[h].hameau.as_ref().unwrap().entre;
                        let vise = match b.route { Some(r) => r.1, None => if b.lieu == bout.0 { bout.1 } else if b.lieu == bout.1 { bout.0 } else if b.w.lieux[b.lieu].hameau.is_some() { b.plan.sorties[0].0 } else { vers(&b.w, b.lieu, bout.0) } };
                        let s = b.plan.sorties.iter().find(|s| s.0 == h || s.0 == vise).unwrap_or(&b.plan.sorties[0]).1; b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                    else if let Some(c) = b.comptoir.clone() {
                        let k = ["ne plus payer", "confier la garde", "manger", "cuisiner"].iter().filter(|m| **m != "manger" || b.faim(moi) > 0).find_map(|m| c.choix.iter().position(|k| k.prix <= b.w.personnes[moi].or && k.mots.contains(m)));
                        b.ordonner(k.map_or(Ordre::Arreter, Ordre::Choisir));
                    }
                    else if t % 1200 == 0 { b.ordonner(Ordre::Entrer(0)); }
                    else if t % 1200 == 600 { let q = b.corps.iter().filter(|c| c.dedans.is_none() && !b.w.est_garde(c.qui) && c.qui != moi && b.w.adulte(c.qui) && b.w.personnes[c.qui].lieu == h).map(|c| c.qui).next(); if let Some(q) = q { b.ordonner(Ordre::Parler(q)); } }
                }
                b.tic();
                if b.assiege() != siege { siege = !siege; n[0] += siege as u32; }
                if t % 40 == 0 { for c in &b.corps { assert!(b.plan.sol((c.x.div_euclid(CASE), c.y.div_euclid(CASE))).passe(), "graine {g} : {} est dans un mur", b.w.nom(c.qui)); assert!(c.dedans.is_none_or(|d| d < b.plan.batiments.len())); } }
            }
            // Le reste se règle sans nous.
            b.w.avancer(60);
            let w = &b.w;
            assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : l'or");
            for (i, e) in w.evts.iter().enumerate().skip(debut) {
                assert!(e.causes.iter().all(|&c| c < i) && !e.texte.contains('<'), "graine {g} : {}", e.texte);
                let a = |x: &str| e.titre.contains(x) as u32;
                n[1] += a("Assaut contre"); n[2] += e.texte.matches("a brûlé").count() as u32; n[3] += a("ne doit plus rien");
                n[4] += a("ne paie plus"); n[5] += (e.genre == Genre::Mort && e.causes.iter().any(|&c| w.evts[c].titre.contains("Assaut"))) as u32;
            }
            n[6] = w.lieux[h].tenure.as_ref().unwrap().gardes.len() as u32;
            n[7] = w.vivant(b.moi) as u32;
            (n, b.empreinte())
        };
        let a = jouer();
        if g < 3 { assert_eq!(a, jouer(), "mêmes ordres, même siège"); }
        a.0
    })).collect();
    let mut s = [0; 8];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..8 { s[i] += n[i]; } }
    eprintln!("assauts vécus, assauts en tout, brûlés, libres, refus, morts, gardes, joueur vivant : {s:?}");
    assert!(s[0] >= 3 && s[1] > s[0] && s[2] > 0 && s[3] > 0 && s[4] > 0 && s[5] > 0 && s[6] > 0);
}

/// Acheter où c'est commun, vendre où ça manque. On en vit, sans s'enrichir d'un coup, et l'or ne naît pas du commerce.
#[test]
fn on_vit_du_commerce() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
        let jouer = || {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            for m in 0..b.w.maisons.len() { if b.w.personnes[moi].or < 80 { b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), 40); } }
            let depart = b.w.personnes[moi].or;
            // Un marchand prudent : l'épée au côté, la maille sur le dos.
            { let c = b.corps.iter_mut().find(|c| c.qui == moi).unwrap(); (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles)); }
            let (mut n, mut achete) = ([0i64; 6], std::collections::BTreeMap::new());
            for t in 0..JOUR * 40 {
                if t % 60 == 0 && b.w.vivant(moi) && !captif(&mut b) && !b.a_terre(moi) {
                    let c = b.corps_de(moi).unwrap().clone();
                    if c.en_combat() || c.occupe() {}
                    else if c.sante.saigne > 0 { b.ordonner(Ordre::Panser(moi)); }
                    else if let Some(q) = b.menace() { b.w.personnes[moi].traits.armes = 90; b.ordonner(Ordre::Attaquer(q)); }
                    else if b.route.is_some() { let v = b.route.unwrap().1; let s = b.plan.sorties.iter().find(|s| s.0 == v).unwrap().1; b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                    else if let Some(c) = b.comptoir.clone() {
                        // Le meilleur gain chez les voisins.
                        let gain = Denree::TOUTES.iter().flat_map(|&d| b.plan.sorties.iter().map(move |s| (s.0, d))).map(|(v, d)| (b.cours(v, d) - b.cours(b.lieu, d) - 1, d)).max_by_key(|x| (x.0, x.1)).filter(|x| x.0 >= 2).map(|x| x.1);
                        let or = b.w.personnes[moi].or;
                        let trouve = |m: &str| c.choix.iter().position(|k| k.prix <= or && k.mots.contains(m));
                        let ici = b.lieu;
                        let k = if b.faim(moi) > 0 && trouve("manger").is_some() { trouve("manger") }
                            else if let Some(k) = trouve("ce que tu portes").filter(|_| achete.keys().any(|k: &(Lid, Denree)| k.0 != ici)) { Some(k) }
                            else if c.choix.iter().any(|k| k.mots.starts_with("vendre d")) { n[1] += 1; if b.commerce.charge() == 1 { achete.clear(); } c.choix.iter().position(|k| k.mots.starts_with("vendre d")) }
                            else if let Some(k) = trouve("mule").filter(|_| or > 60) { Some(k) }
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
                n[5] = n[5].max(b.w.personnes[moi].or - depart);
                assert!(b.commerce.charge() >= 0 && b.w.lieux.iter().all(|x| x.grenier >= 0));
            }
            let w = &b.w;
            assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : l'or");
            n[2] = w.personnes[moi].or - depart; n[3] = w.evts.iter().filter(|e| e.titre.contains("apporte du grain")).count() as i64; n[4] = b.commerce.mule as i64;
            (n, b.empreinte())
        };
        let a = jouer();
        if g < 3 { assert_eq!(a, jouer(), "mêmes ordres, mêmes affaires"); }
        a.0
    })).collect();
    let mut s = [0; 6];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..6 { s[i] += n[i]; } }
    eprintln!("achats, ventes, gain, villages nourris, mules, au mieux : {s:?}");
    assert!(s[0] > 100 && s[1] > 100 && s[4] > 0 && s[5] > 100);
}

/// Détrousser, forcer des portes, se cacher : on en vit, mais on finit par avoir un prix, et par rencontrer ceux qui le lisent.
#[test]
fn on_passe_hors_la_loi() {
    let fils: Vec<_> = (1..=36).map(|g| std::thread::spawn(move || {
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
                    n[7] = n[7].max(b.w.personnes[moi].cache);
                    if c.en_combat() || c.occupe() {}
                    else if c.sante.saigne > 0 { b.ordonner(Ordre::Panser(moi)); }
                    else if let Some(q) = b.menace() { b.ordonner(Ordre::Attaquer(q)); }
                    else if let Some(c) = b.comptoir.clone() {
                        let mots: &[&str] = if b.faim(moi) > 0 { &["chasser", "manger", "vider", "forcer"] } else if t / 60 % 5 == 0 { &["à couvert", "terrés"] } else { &["à couvert", "faire venir", "enterrer ton or", "vider", "forcer la porte", "terrés"] };
                        let k = mots.iter().find_map(|m| c.choix.iter().position(|k| k.prix <= b.w.personnes[moi].or && !(m == &"enterrer ton or" && k.mots.starts_with("dé")) && k.mots.contains(m)));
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
    })).collect();
    let mut s = [0; 12];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..12 { s[i] += n[i]; } }
    eprintln!("détroussés, vols, mises à prix, chasseurs, ralliés, prix max, bande, caché, terrés, livrés, soldés, morts : {s:?}");
    assert!(s[0] > 10 && s[1] > 10 && s[2] > 3 && s[3] > 3 && s[4] > 3 && s[7] > 0 && s[9] > 0 && s[10] > 0);
}

/// On apprend en faisant : le soufflet, une leçon, puis une épée tirée de deux ballots de fer.
#[test]
fn un_metier_s_apprend() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
        let jouer = || {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            let moi = b.moi;
            for m in 0..b.w.maisons.len() { if b.w.personnes[moi].or < 150 { b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), 60); } }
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
                        let k = ["manger", "cotte de mailles, avec", "épée, avec", "marteau, avec", "couteau, avec", "à apprendre : forge", "vendre ton butin", "soufflet"].iter().filter(|m| **m != "manger" || b.faim(moi) > 0).find_map(|m| c.choix.iter().position(|k| k.prix <= b.w.personnes[moi].or && k.mots.contains(m)));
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
    })).collect();
    let mut s = [0; 5];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..5 { s[i] += n[i]; } }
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
    // De quoi payer les sacs : un village sans le sou n'achète rien.
    let riche = (0..b.w.lieux.len()).filter(|&x| x != l).max_by_key(|&x| b.w.lieux[x].or).unwrap();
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
    assert!(b.w.lieux[l].grenier >= 60 && b.cours(l, Denree::Grain) < cher && b.commerce.charge() == 1);
    assert!(b.w.evts.iter().any(|e| e.titre.contains("apporte du grain")) && aimes(&b) > avant + 3);
    assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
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
        for _ in 0..600 { b.tic(); }
        assert!(b.pieces.is_empty());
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

/// Les meutes de la chronique rôdent sur les routes et, l'hiver, jusqu'aux portes. On les chasse, on en mange, on en meurt.
#[test]
fn les_betes_rodent_et_se_chassent() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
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
                    else if let Some(x) = b.bete_proche() { b.w.personnes[moi].traits.armes = 80; b.ordonner(Ordre::Traquer(x)); }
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
    })).collect();
    let v: Vec<[u32; 7]> = fils.into_iter().map(|f| f.join().unwrap()).collect();
    let s: [u32; 7] = v.iter().fold([0; 7], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("bêtes : sur la route, au village, tuées, peaux, chutes, morts, meutes en fuite : {s:?}");
    assert!(s.iter().all(|&n| n > 0));
}

/// Le ciel change, la neige ralentit, et le froid prend ceux qui partent sans manteau. Un manteau change tout.
#[test]
fn l_hiver_mord() {
    let fils: Vec<_> = (1..=16).flat_map(|g| [false, true].map(|couvert| std::thread::spawn(move || {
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
                if !or { or = true; if b.w.lieux[b.lieu].or > 20 { let l = b.lieu; b.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), 14); } }
                let manteau = b.w.personnes[moi].manteau;
                if let Some(q) = b.menace() { b.ordonner(Ordre::Attaquer(q)); }
                else if let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|k| k.mots.contains("manteau"))).filter(|_| couvert && !manteau) { b.ordonner(Ordre::Choisir(k)); if b.w.personnes[moi].manteau { n[3] += 1; } }
                else if couvert && !manteau && b.route.is_none() && t % 1200 == 0 && (9..17).contains(&b.heure().0) && b.w.personnes[moi].or >= 9 { let v = batiment(&b, Usage::Atelier); b.ordonner(Ordre::Entrer(v)); }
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
        (couvert, n, ciels)
    }))).collect();
    let (mut s, mut ciels) = ([[0u32; 5]; 2], std::collections::BTreeSet::new());
    for f in fils { let (c, n, k) = f.join().unwrap(); for i in 0..5 { s[c as usize][i] += n[i]; } ciels.extend(k); }
    eprintln!("transi, écroulé, mort de froid, manteaux : sans {:?}, avec {:?} ; ciels : {ciels:?}", s[0], s[1]);
    assert!(s[0][0] > 5 && s[0][1] > 0 && s[0][2] > 0 && s[1][3] > 0 && s[1][0] < s[0][0] && ciels.len() == 5);
}

/// L'arc s'achète, touche de loin, et s'arrête aux murs. Les cerfs, eux, ne se laissent pas rattraper à pied.
#[test]
fn on_tire_de_loin() {
    let mut b = Bulle::new(monde(3, 40), peuple(&monde(3, 40)));
    let moi = b.moi;
    let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap();
    b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 60);
    while b.heure().0 != 9 { b.tic(); }
    assert!(commander(&mut b, Usage::Atelier, "acheter : arc") && b.w.personnes[moi].jet == Jet::Arc && b.fleches_de(moi) == 20);

    // [volées, flèches tirées de loin, touchées, vues entrer dans un mur], puis [cerfs croisés, tués à l'arc, tués à pied, braconnages, peaux].
    let fils: Vec<_> = (1..=24u64).map(|g| std::thread::spawn(move || {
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
                    if b.w.personnes[moi].or < 5 { let m = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap(); b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), 10); }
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
    })).collect();
    let (mut a, mut p) = ([0; 6], [0; 6]);
    for f in fils { let (arc, n) = f.join().unwrap(); let s = if arc { &mut a } else { &mut p }; for k in 0..6 { s[k] += n[k]; } }
    eprintln!("hardes, cerfs tués, pris à braconner, flèches, peaux : à l'arc {a:?}, à pied {p:?}");
    assert!(a[0] > 10 && a[1] > 5 && a[2] > 0 && a[4] > 0 && p[1] * a[0] < a[1] * p[0]);
}

/// Un archer blesse avant d'être rejoint, et les flèches se comptent.
#[test]
fn une_fleche_part_avant_les_poings() {
    let (mut touches, mut tires) = (0, 0);
    for g in 1..=10 {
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

/// Une ruine se trouve à l'écart, se lit, se pille une fois, et ce qu'on y prend garde son nom.
#[test]
fn on_fouille_les_lieux_perdus() {
    let fils: Vec<_> = (1..=16u64).map(|g| std::thread::spawn(move || {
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
    })).collect();
    let mut s = [0; 6];
    for f in fils { let n = f.join().unwrap(); for k in 0..6 { s[k] += n[k]; } }
    eprintln!("ruines vues, atteintes, fouillées, lames, anneaux, mauvaises rencontres : {s:?}");
    assert!(s[1] * 2 > s[0] && s[3] > 0 && s[4] > 0 && s[5] > 0);
}

/// Une lame qui a un nom se commande, se réclame, se rend, se vend et se perd avec le combat.
#[test]
fn une_lame_passe_de_main_en_main() {
    let fils: Vec<_> = (1..=32u64).map(|g| std::thread::spawn(move || {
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
            for x in 0..b.w.maisons.len() { let n = 80 - b.w.personnes[moi].or; b.w.payer(Bourse::Maison(x), Bourse::Personne(moi), n); }
            b.w.personnes[moi].traits.armes = if cas == 2 { 1 } else { 60 };
            while b.heure().0 < 10 { b.tic(); }
            let Some(f) = b.corps.iter().map(|c| c.qui).find(|&q| b.w.adulte(q) && b.w.personnes[q].metier == Metier::Artisan && b.w.opinion(q, moi) >= 0) else { continue };
            b.w.personnes[f].savoirs[Savoir::Forge as usize] = 9000;
            let or = b.w.personnes[moi].or;
            if or < 70 || !choisir(&mut b, f, "commander") { continue; }
            // Détroussé en chemin.
            if b.w.personnes[moi].or < or - 70 { continue; }
            let Some(r) = b.w.relique_de(moi, Chose::Lame) else { panic!("graine {g} : payée, pas forgée") };
            assert_eq!(b.w.personnes[moi].or, or - 70);
            assert!(b.w.reliques[r].forgeron.unwrap().0 == f && b.corps_de(moi).unwrap().arme == Arme::Epee);
            n[0] += 1;
            if cas == 0 {
                let d = b.w.decideur(m).unwrap();
                b.w.payer(Bourse::Personne(f), Bourse::Maison(m), 60);
                let avant = b.w.personnes[moi].or;
                if b.w.personnes[d].lieu == l && b.w.opinion(d, moi) > -40 && choisir(&mut b, d, "lui vendre") { assert!(b.w.reliques[r].main == Some(d) && b.w.personnes[moi].or == avant + 50 && b.corps_de(moi).unwrap().arme == Arme::Poings); n[4] += 1; }
                continue;
            }
            // Quelqu'un dit qu'elle est à lui.
            let Some(q) = b.w.vivants.iter().copied().find(|&q| b.w.adulte(q) && b.w.age(q) < 45 && q != moi && b.w.personnes[q].lieu != l && b.w.personnes[q].maison.is_none() && b.w.personnes[q].traits.armes > 40 && b.corps_de(q).is_none() && !b.w.a_l_ecart(q)) else { continue };
            b.w.reliques[r].du = Some(q);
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
    })).collect();
    let mut s = [0; 5];
    for f in fils { let n = f.join().unwrap(); for k in 0..5 { s[k] += n[k]; } }
    eprintln!("lames commandées, rendues, gardées de force, prises dans la défaite, vendues : {s:?}");
    assert!(s[0] > 10 && s[1] > 3 && s[3] > 0 && s[4] > 0);
}

/// Chacun des nôtres tient la tâche qu'on lui a confiée, sous nos yeux comme à la maison.
#[test]
fn chacun_a_sa_tache() {
    const TACHES: [&str; 5] = ["chasser", "à la forge", "soigner les", "louer ses bras", "monter la garde"];
    let fils: Vec<_> = (1..=72).map(|g| std::thread::spawn(move || {
        let w = monde(g, 60);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let mut n = [0u32; 10];
        let mut fer = false;
        // On nous connaît, ici : on ne refuse pas de nous suivre.
        for q in b.w.par_lieu[l].clone() { b.w.personnes[q].souvenirs.push(Souvenir { cible: moi, poids: 45, evt: 0, date: b.w.date, herite_de: None, motif: "un vieux service".into() }); }
        for t in 0..JOUR * 12 {
            if b.moi != moi || !b.w.vivant(moi) { break; }
            if t % 100 == 0 && !captif(&mut b) && !b.a_terre(moi) && !b.corps_de(moi).unwrap().en_combat() {
                b.w.personnes[moi].traits.armes = 80;
                let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap();
                if b.w.personnes[moi].or < 60 { b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 80); }
                let jour = t / JOUR;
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
    })).collect();
    let v: Vec<[u32; 10]> = fils.into_iter().map(|f| f.join().unwrap()).collect();
    eprintln!("vivres, chasses, pièces forgées, soufflet, bras loués, guéris, sentinelle, secours, jours gardés, réserve : {v:?}");
    let s: [u32; 10] = v.iter().fold([0; 10], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    for k in 0..10 { assert!(s[k] > 0, "rien pour la colonne {k} : {s:?}"); }
}

/// La peste vue de près : on veille, on l'attrape, on en meurt ou l'on guérit, on paie la barrière, on l'emporte ailleurs.
#[test]
fn la_peste_se_voit_de_pres() {
    let fils: Vec<_> = (1..=70u64).map(|g| std::thread::spawn(move || {
        // Un monde où elle vient d'arriver, et le village où elle est.
        let mut w = monde(g, 60);
        let mut mois = 0;
        while w.fleaux.iter().all(|f| w.par_lieu[f.lieu].len() < 25 || w.lieux[f.lieu].hameau.is_some()) || w.malades.len() < 3 { w.avancer(1); mois += 1; if mois > 2400 { return [0; 9]; } }
        let f = *w.fleaux.iter().find(|f| w.par_lieu[f.lieu].len() >= 25 && w.lieux[f.lieu].hameau.is_none()).unwrap();
        let mut b = Bulle::new(w, f.lieu);
        let moi = b.moi;
        let mut n = [0u32; 9];
        // Certains arrivent déjà malades.
        if g % 5 == 0 { b.w.malades.push(Malade { qui: moi, evt: f.evt, source: f.source, forces: 70, garde: None }); }
        // Un monde sur deux se barre ; un sur trois ne fait que fuir.
        if g % 2 == 0 { b.w.fleaux.iter_mut().find(|x| x.evt == f.evt).unwrap().barre = Some(f.evt); }
        for t in 0..JOUR * 5 {
            if b.moi != moi || !b.w.vivant(moi) { break; }
            let (lieu, malade) = (b.lieu, b.malade(moi));
            let h = b.heure().0;
            if t % 100 == 0 && !captif(&mut b) && !b.a_terre(moi) && !b.corps_de(moi).unwrap().en_combat() {
                let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap();
                if b.w.personnes[moi].or < 30 { b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 60); }
                let croix = (0..b.plan.batiments.len()).find(|&k| b.marquee(k));
                n[0] |= croix.is_some() as u32;
                let partir = g % 3 == 0 || t > JOUR * 2 && !(b.malade(moi) && g % 4 < 2);
                if let Some(c) = b.comptoir.clone() {
                    let mots = if c.titre.contains("barrée") { n[4] += 1; ["regarder ailleurs", "-", "-"] } else if b.malade(moi) { ["dormir", "manger", "-"] } else if t % 300 == 0 { ["laisser du pain", "veiller", "manger"] } else { ["veiller", "manger", "dormir"] };
                    match mots.iter().find_map(|m| c.choix.iter().position(|k| k.mots.contains(m))) { Some(k) => b.ordonner(Ordre::Choisir(k)), None => b.ordonner(Ordre::Arreter) }
                }
                else if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                else if (b.faim(moi) > 0 || b.malade(moi) && g % 4 < 2) && b.route.is_none() && t % 500 == 0 { let v = batiment(&b, Usage::Taverne); b.ordonner(Ordre::Entrer(v)); }
                else if partir || b.route.is_some() { let s = b.route.map_or(b.plan.sorties[g as usize % b.plan.sorties.len()].0, |r| r.1); let c = b.plan.sorties.iter().find(|x| x.0 == s).unwrap().1; if t < JOUR * 4 { b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE)); } }
                else if let Some(k) = croix.filter(|_| (8..19).contains(&h) && t % 300 == 0) { b.ordonner(Ordre::Entrer(k)); }
            }
            b.tic();
            n[1] += (!malade && b.malade(moi)) as u32;
            n[2] += (malade && !b.malade(moi) && b.w.vivant(moi)) as u32;
            n[5] += (lieu != b.lieu) as u32;
        }
        n[3] = (b.w.personnes[moi].cause_mort.contains("peste")) as u32;
        n[6] = b.w.evts.iter().filter(|e| e.titre.contains("gagne") && e.acteurs.iter().any(|a| a.1 == moi)).count() as u32;
        n[7] = b.w.evts.iter().filter(|e| e.titre.contains("sort du lit") && e.acteurs.iter().any(|a| a.1 == moi)).count() as u32;
        n[8] = b.w.evts.iter().filter(|e| e.titre.contains("laisse du pain") && e.acteurs[0].1 == moi).count() as u32;
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        n
    })).collect();
    let v: Vec<[u32; 9]> = fils.into_iter().map(|f| f.join().unwrap()).collect();
    let s: [u32; 9] = v.iter().fold([0; 9], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("croix, attrapée, guérie, morts, barrière, voyages, apportée, veillés debout, pains : {s:?} {v:?}");
    for (k, n) in s.iter().enumerate() { assert!(*n > 0, "rien pour la colonne {k}"); }
}

/// Verser, attendre, arranger un corps, accuser un autre, mentir : tout cela sans un combat.
#[test]
fn on_tue_sans_se_battre() {
    let fils: Vec<_> = (1..=36u64).map(|g| std::thread::spawn(move || {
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
                if b.w.personnes[moi].or < 30 { let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap(); b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), 40); }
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
    })).collect();
    let mut s = [0; 12];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..12 { s[i] += n[i]; } }
    eprintln!("verres, morts, accidents, accusés, mensonges, ratés, justice, soupe, fioles achetées, soupçons, crus, par surprise : {s:?}");
    for k in [0, 1, 2, 3, 4, 5, 8, 9, 10, 11] { assert!(s[k] > 0, "rien pour la colonne {k}"); }
}

/// Le gant jeté, ramassé ou laissé, et la lice du Haut-Siège jusqu'au dernier.
#[test]
fn on_se_bat_dans_les_regles() {
    let fils: Vec<_> = (1..=60u64).map(|g| std::thread::spawn(move || {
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
        let r = b.w.maisons[b.w.trone].or.min(120);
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
                    let k = a("parier").or(a("entrer en lice")).or(if impair { a("une sangle") } else { None }).or(a("saluer, et")).or(if impair { a("tribunes") } else { a("tendre la main") })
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
    })).collect();
    let mut s = [0; 12];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..12 { s[i] += n[i]; } }
    eprintln!("lices, gants, morts en duel, premiers sangs, refus, tournois, triches vues, humiliés, fuites, joutes perdues, paris, tué : {s:?}");
    for k in [0, 1, 2, 3, 4, 5, 6, 7, 9, 10] { assert!(s[k] > 0, "rien pour la colonne {k}"); }
}

/// Accusé ou témoin : on achète des silences, on ment au juge, on se bat pour sa tête, et parfois l'aube se lève.
#[test]
fn on_passe_en_justice() {
    let fils: Vec<_> = (1..=32u64).map(|g| std::thread::spawn(move || {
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
                    let a = |m: &str| k.choix.iter().position(|x| x.mots.contains(m) && x.prix <= b.w.personnes[moi].or);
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
    })).collect();
    let mut s = [0; 14];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..14 { s[i] += n[i]; } }
    eprintln!("comparutions, jugé au cachot, silences, demandes, pour, contre, fer, grâces, à mort, exils, exécutés, défauts, convocations, reconnus : {s:?}");
    for k in [0, 2, 3, 6, 7, 8, 9, 10, 12, 13] { assert!(s[k] > 0, "rien pour la colonne {k}"); }
}

/// Un village se reçoit, s'achète ou se prend ; on y juge, on le presse, et un jour il se lève.
#[test]
fn on_devient_seigneur() {
    let fils: Vec<_> = (1..=32u64).map(|g| std::thread::spawn(move || {
        let w = monde(g, 40);
        let cour = g % 4 < 2;
        let l = if cour { (0..w.maisons.len()).filter(|&m| w.active(m) && w.decideur(m).is_some_and(|d| w.personnes[d].lieu == w.maisons[m].siege)).map(|m| w.maisons[m].siege).max_by_key(|&l| (w.terres(w.lieux[l].proprietaire).len(), l)).unwrap() }
            else { (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none() && w.maisons[w.lieux[l].proprietaire].siege != l).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap() };
        let mut b = Bulle::new(w, l);
        let (debut, moi) = (b.w.evts.len(), b.moi);
        let m = b.w.lieux[l].proprietaire;
        for _ in 0..3 { let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap(); let n = b.w.maisons[r].or; b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), n.min(150)); }
        b.w.personnes[moi].traits.armes = 95;
        { let c = b.corps.iter_mut().find(|c| c.qui == moi).unwrap(); (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles)); }
        if g % 4 == 0 {
            let (d, date, evt) = (b.w.decideur(m).unwrap(), b.w.date, debut - 1);
            b.w.personnes[moi].metier = Metier::Chevalier;
            b.w.personnes[d].souvenirs.push(Souvenir { cible: moi, poids: 80, evt, date, herite_de: None, motif: "un service".into() });
        }
        if g % 4 == 1 { let (t, n) = (b.w.lieux.len() - 1, b.w.maisons[m].or - 100); b.w.payer(Bourse::Maison(m), Bourse::Lieu(t), n); }
        if !cour { b.w.lieux[l].colere = 70; }
        let (mut n, mut mien, mut accuse, mut assauts) = ([0i64; 16], false, false, false);
        for t in 0..JOUR * if cour { 4 } else { 38 } {
            if !b.w.vivant(moi) { n[15] = 1; break; }
            if t % 50 == 0 && !captif(&mut b) && !b.a_terre(moi) {
                let c = b.corps_de(moi).unwrap().clone();
                let ici = b.lieu == l && b.route.is_none();
                if b.assiege() { if !c.en_combat() { if let Some(q) = b.corps.iter().filter(|k| b.camp_adverse(k.qui) == Some(true) && k.sante.sonne == 0 && k.dedans.is_none()).min_by_key(|k| ((k.x - c.x).pow(2) + (k.y - c.y).pow(2), k.qui)).map(|k| k.qui) { b.ordonner(Ordre::Attaquer(q)); } } }
                else if c.en_combat() || c.occupe() {}
                else if c.sante.saigne > 0 { b.ordonner(Ordre::Panser(moi)); }
                else if b.menace().is_some() { b.ordonner(Ordre::Payer); }
                else if let Some(k) = b.comptoir.clone() {
                    let a = |m: &str| k.choix.iter().position(|x| x.mots.contains(m) && x.prix <= b.w.personnes[moi].or);
                    let faim = if b.faim(moi) > 0 { a("manger") } else { None };
                    let verdict = [a("la corde"), a("qu'on l"), a("rien à juger")][(t / 50 % 3) as usize];
                    let raison = [a("couper la poire"), a("6 pièces").or(a("donner raison")), a("donner raison")][(b.w.date as u64 % 3) as usize];
                    let x = faim.or(a("demander une terre")).or(if g % 4 == 0 { a("te mettre au service") } else { a("ses gens et son impôt") }).or(a("par la force")).or(a("trahir ton serment"))
                        .or(verdict).or(raison).or(a("juger ")).or(a("entendre ")).or(a("presser le village")).or(a("emmener tes gardes")).or(if b.w.lieux[l].tenure.as_ref().is_some_and(|t| t.gardes.len() < 2) { a("confier la garde") } else { None });
                    // Une fois sur deux, on écoute le meneur.
                    let x = if g % 16 == 2 && b.w.lieux[l].fief().is_some_and(|t| t.emeute) { a("alléger").or(x) } else { x };
                    b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir));
                }
                else if !ici {}
                else if b.faim(moi) > 0 && t % 200 == 0 { let v = batiment(&b, Usage::Taverne); b.ordonner(Ordre::Entrer(v)); }
                else if cour { if t % 300 == 0 && (8..19).contains(&b.heure().0) { let v = batiment(&b, Usage::Manoir); b.ordonner(Ordre::Entrer(v)); } }
                else if b.mon_fief().is_none() && b.bande.len() < 3 {
                    if t % 200 == 0 { let v: Vec<Pid> = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.adulte(c.qui) && !b.bande.contains(&c.qui)).map(|c| c.qui).collect(); if !v.is_empty() { b.ordonner(Ordre::Engager(v[(t / 200) as usize % v.len()])); } }
                    for q in b.bande.clone() { b.w.personnes[q].traits.armes = 85; if let Some(c) = b.corps.iter_mut().find(|c| c.qui == q) { (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles)); } }
                }
                else if t % 600 == 0 { b.ordonner(Ordre::Batir); }
                else if t % 600 == 300 && b.mon_fief() == Some(l) { let v: Vec<Pid> = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.adulte(c.qui) && !b.bande.contains(&c.qui)).map(|c| c.qui).collect();
                    if !v.is_empty() { b.ordonner(Ordre::Parler(v[(t / 600) as usize % v.len()])); } }
                if b.mon_fief() == Some(l) && !accuse {
                    accuse = true;
                    // Une fois sur deux, la maison renonce tout de suite : il ne reste que le village à craindre.
                    if g % 8 < 4 { b.w.lieux[l].tenure.as_mut().unwrap().repousses = 2; }
                    b.w.lieux[l].colere = 150;
                    let (date, e) = (b.w.date, b.w.evts.len() - 1);
                    let v: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&p| p != moi && b.w.adulte(p) && b.w.personnes[p].maison.is_none() && !b.bande.contains(&p)).take(2).collect();
                    if v.len() == 2 && !b.w.audiences.iter().any(|a| a.accuse == v[0]) { b.w.audiences.push(Audience { accuse: v[0], plaignant: v[1], rumeur: None, severite: 6, pourquoi: "pour vol", evt: e, lieu: l, quand: date + 1, poids: 0, tus: vec![], appuis: vec![] }); }
                }
            }
            b.tic();
            if b.mon_fief().is_some() != mien { mien = !mien; n[mien as usize] += 1; }
            if b.assiege() != assauts { assauts = !assauts; n[2] += assauts as i64; }
            if t % 40 == 0 { for c in &b.corps { assert!(b.plan.sol((c.x.div_euclid(CASE), c.y.div_euclid(CASE))).passe(), "graine {g} : {} est dans un mur", b.w.nom(c.qui)); assert!(c.dedans.is_none_or(|d| d < b.plan.batiments.len())); } }
        }
        let w = &b.w;
        assert_eq!(w.or_total(), w.or_initial + w.or_frappe, "graine {g} : l'or");
        let j = format!("{{p:{moi}}}");
        for (i, e) in w.evts.iter().enumerate().skip(debut) {
            assert!(e.causes.iter().all(|&c| c < i) && !e.texte.contains('<'), "graine {g} : {}", e.texte);
            let a = |x: &str| e.titre.contains(x) as i64;
            let sien = e.titre.contains(&j) as i64;
            n[3] += sien * a("reçoit"); n[4] += sien * a("achète"); n[5] += sien * a("prend {"); n[6] += sien * a("raison"); n[7] += sien * a("poire"); n[8] += a("On gronde"); n[9] += a("Émeute"); n[10] += sien * a("l'impôt {"); n[11] += sien * a(" marche sur");
            n[13] += (e.genre == Genre::Proces && e.acteurs.contains(&(Role::Acteur, moi)) && !e.titre.contains("raison") && !e.titre.contains("poire")) as i64;
        }
        n[12] = b.journal.iter().filter(|j| j.1.starts_with("L'impôt d")).count() as i64;
        n[14] = w.lieux[l].fief().map_or(0, |t| t.gardes.len() as i64);
        n
    })).collect();
    let mut s = [0; 16];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..16 { s[i] += n[i]; } }
    eprintln!("perdu, tenu, assauts, reçu, acheté, pris, raison, poire, grondements, émeutes, impôts changés, marches, impôts touchés, sentences, gardes, mort : {s:?}");
    for k in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14] { assert!(s[k] > 0, "rien pour la colonne {k}"); }
}

/// Un cheval porte, charge, tombe et se vole ; un chien mord, veille et retrouve un meurtrier.
#[test]
fn on_a_un_cheval_et_un_chien() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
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
                    Some(k) => { let a = |m: &str| k.choix.iter().position(|x| x.mots.contains(m) && x.prix <= b.w.personnes[moi].or); let x = a("acheter un cheval").or(a("prendre un chien")).or(a("ce qui s'achète")); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); }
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
    })).collect();
    let mut s = [0; 14];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..14 { s[i] += n[i]; } }
    eprintln!("cheval, chien, en selle, plus vite, cheval touché, chien touché, morsures, cheval tué, chien tué, pistes proposées, trouvées, vol, écrit, prix : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Changer de peau : le faux nom porte les crimes, les vengeurs se trompent, et quelqu'un finit par savoir.
#[test]
fn on_se_fait_passer_pour_un_autre() {
    let fils: Vec<_> = (1..=24).map(|g| std::thread::spawn(move || {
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
                Some(k) => { let a = |m: &str| k.choix.iter().position(|x| x.mots.contains(m)); b.ordonner(a("habit de pèlerin").or(a("faire coudre")).map_or(Ordre::Arreter, Ordre::Choisir)); }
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
        // Ôter le masque à l'écart : le faux nom s'en va avec ses crimes.
        if b.w.vivant(moi) && b.captif.is_none() { if let Some(k) = b.w.masque_de(moi).cloned() { let avant = b.w.prix_de_sa_tete(moi); b.ordonner(Ordre::SeVetir);
            if b.journal.iter().any(|j| j.1.contains("n'a jamais existé")) { n[13] = 1; assert!(b.w.prix_de_sa_tete(moi) == avant || k.somme == 0); } } }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        n
    })).collect();
    let mut s = [0; 14];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..14 { s[i] += n[i]; } }
    eprintln!("habit, manteau, masqué, vu en se changeant, tête du faux nom, rancunes, vengeurs égarés, reconnu en silence, démasqué, tête reprise, faux nom lu, crié, tu, ôté : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un toit prend feu : on l'allume, on passe des seaux, on entre chercher quelqu'un, on vole un coffre, on relève sa maison.
#[test]
fn un_toit_brule_sous_nos_yeux() {
    // Devant ce bâtiment, choisir ce qui contient ce mot.
    let faire = |b: &mut Bulle, k: usize, mot: &str, tics: u64| {
        for t in 0..tics {
            if !b.w.vivant(b.moi) || b.captif.is_some() { return false; }
            if t % 30 == 0 && !b.a_terre(b.moi) { match b.comptoir.clone() {
                Some(c) => { let x = c.choix.iter().position(|x| x.mots.contains(mot)); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); if x.is_some() { return true; } }
                None if b.menace().is_some() => b.ordonner(Ordre::Payer),
                None => b.ordonner(Ordre::Entrer(k)),
            } }
            b.tic();
        }
        false
    };
    let fils: Vec<_> = (1..=42).map(|g| std::thread::spawn(move || {
        let mut w = monde(g, 60);
        // Au printemps, une nuit dehors ne tue personne.
        w.avancer(4);
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].iter().filter(|&&q| w.adulte(q) && w.personnes[q].maison.is_none()).count(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        let (moi, mut n) = (b.moi, [0i64; 13]);
        // Quelqu'un qui a une maison, et des gens autour.
        let habite = |b: &Bulle| b.w.par_lieu[l].iter().copied().find(|&q| q != moi && b.w.adulte(q) && b.w.personnes[q].maison.is_none() && b.corps_de(q).is_some() && !b.w.a_l_ecart(q) && b.w.lieux[l].maitre() != Some(q));
        let Some(q) = habite(&b) else { return n };
        if g % 3 == 0 {
            // Une torche, la nuit, chez le premier venu.
            while b.heure().0 != 23 { b.tic(); }
            let Some(c) = b.corps_de(moi) else { return n };
            let (x, y) = (c.x / CASE, c.y / CASE);
            let mut v: Vec<usize> = (0..b.plan.batiments.len()).collect();
            v.sort_by_key(|&k| { let p = b.plan.batiments[k].porte; ((p.0 - x).pow(2) + (p.1 - y).pow(2), k) });
            for k in v { if b.plan.batiments[k].usage == Usage::Logis && b.brasiers.is_empty() && b.corps.iter().any(|c| c.dedans == Some(k)) && !(5..22).contains(&b.heure().0) && faire(&mut b, k, "torche", 1100) { break; } b.ordonner(Ordre::Arreter); }
            n[0] = (!b.brasiers.is_empty()) as i64;
            n[1] = (b.w.prix_de_sa_tete(moi) > 0) as i64;
        } else {
            b.w.etincelles.push(Etincelle { chez: q, par: None, causes: vec![] });
            // On attend devant chez lui.
            while b.brasiers.is_empty() && b.tic < JOUR * 2 {
                if b.heure() == (2, 0) { if let Some(k) = b.corps_de(q).and_then(|c| c.dedans) { let p = b.plan.batiments[k].porte; b.ordonner(Ordre::Aller(p.0 * CASE + 300, p.1 * CASE)); } }
                b.tic();
            }
            let Some(k) = b.brasiers.first().map(|f| f.toit) else { return n };
            // D'abord les gens, puis le coffre ou les seaux.
            for mot in ["entrer chercher", ["le rendre", "le garder"][(g / 3 % 2) as usize], "seaux"] {
                let tics = if mot == "entrer chercher" { 260 } else { 900 };
                if !b.brasiers.is_empty() && faire(&mut b, k, mot, tics) { match mot { "seaux" => n[2] = 1, "entrer chercher" => n[3] = 1, "le rendre" => n[4] = 1, _ => n[5] = 1 } }
            }
        }
        let feu = b.brasiers.first().map(|f| f.toit);
        for _ in 0..JOUR { if b.brasiers.is_empty() { break; } if b.corps.iter().any(|c| c.fait == Fait::Seaux) { n[6] = 1; } if b.brasiers.len() > 1 { n[7] = 1; } b.tic(); }
        assert!(b.brasiers.is_empty(), "graine {g} : un feu qui ne finit pas");
        if let Some(k) = feu { if b.route.is_none() { if b.brule(k) { n[8] = 1; } else { n[9] = 1; } } }
        n[10] = b.w.evts.iter().any(|e| e.titre.contains(&format!("{{p:{moi}}} tire "))) as i64;
        // Personne ne dort dans des ruines.
        for _ in 0..JOUR { b.tic(); }
        if b.route.is_none() { for c in &b.corps { assert!(c.dedans.is_none_or(|k| !b.brule(k)) || c.qui == moi, "graine {g} : {} dort sous un toit brûlé", b.w.nom(c.qui)); } }
        // Notre maison, maintenant : on la perd, on la relève.
        if b.w.vivant(moi) && b.captif.is_none() && b.route.is_none() && b.foyer.is_none() {
            let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap();
            b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), 120);
            if let Some(k) = (0..b.plan.batiments.len()).find(|&k| b.a_vendre(k)) { if faire(&mut b, k, "acheter cette maison", JOUR / 2) {
                b.w.etincelles.push(Etincelle { chez: moi, par: None, causes: vec![] });
                for _ in 0..JOUR * 2 { b.tic(); if b.brule(k) { n[11] = 1; break; } }
                while b.w.vivant(moi) && b.heure().0 != 7 { b.tic(); }
                if n[11] == 1 && faire(&mut b, k, "relever le toit", JOUR / 2) && !b.brule(k) { n[12] = 1; }
            } }
        }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        n
    })).collect();
    let mut s = [0; 13];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..13 { s[i] += n[i]; } }
    eprintln!("torche, tête, seaux, entré, rendu, gardé, chaîne, d'un toit à l'autre, consumé, éteint, tiré des flammes, notre maison, relevée : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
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
    let fils: Vec<_> = (1..=36).map(|g| std::thread::spawn(move || {
        let w = monde(g, 60);
        // Un manoir où frapper, et le plus de petites gens autour.
        let commun = |q: Pid| w.adulte(q) && w.personnes[q].maison.is_none() && w.personnes[q].metier != Metier::Pretre;
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.maisons[w.lieux[l].proprietaire].siege == l, w.par_lieu[l].iter().filter(|&&q| commun(q)).count(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        let (moi, m, mut n) = (b.moi, b.w.lieux[l].proprietaire, [0i64; 15]);
        let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap();
        let gens: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&q| q != moi && b.w.adulte(q) && b.w.age(q) < 60 && b.w.personnes[q].maison.is_none() && b.w.personnes[q].metier != Metier::Pretre && b.corps_de(q).is_some() && !b.w.a_l_ecart(q)).collect();
        if gens.len() < 4 { return n; }
        let (riche, pauvre, dur) = (gens[0], gens[1], gens[2]);
        b.w.dettes.retain(|d| ![riche, pauvre, dur].contains(&d.de.qui) && ![riche, pauvre, dur].contains(&d.a.qui) && d.de.maison != Some(m));
        b.w.personnes[riche].traits.avidite = 70;
        while b.heure().0 != 8 { b.tic(); }
        // La maison en gage, une fois sur trois ; sinon, la parole.
        b.w.payer(Bourse::Maison(r), Bourse::Personne(riche), 120);
        let date = b.w.date;
        b.w.personnes[riche].souvenirs.push(Souvenir { cible: moi, poids: 60, evt: 0, date, herite_de: None, motif: "un service".into() });
        let gage = g % 3 == 0;
        if gage {
            b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), 60);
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
                if gage || g % 4 == 1 { let or = b.w.personnes[moi].or; b.w.payer(Bourse::Personne(moi), Bourse::Lieu(l), or - 4 * (g % 2) as i64); }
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
                if let Some(x) = b.w.creance(d.evt).map(|d| d.du) { b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), x); if faire(&mut b, Ordre::Parler(riche), "lui rendre", JOUR / 3) && b.w.creance(d.evt).is_none() { n[6] = 1; } }
            }
        }
        if !b.w.vivant(moi) || b.captif.is_some() { return n; }
        // Prêter à qui n'a rien, puis réclamer, ou laisser.
        while b.heure().0 != 9 { b.tic(); }
        b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), 90);
        let or = b.w.personnes[pauvre].or;
        b.w.payer(Bourse::Personne(pauvre), Bourse::Maison(r), or);
        if faire(&mut b, Ordre::Parler(pauvre), "lui prêter", JOUR / 3) {
            n[7] = 1;
            if g % 2 == 0 { b.w.payer(Bourse::Maison(r), Bourse::Personne(pauvre), 20); }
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
            b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), 60);
            let or = b.w.maisons[m].or;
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
    })).collect();
    let mut s = [0; 15];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..15 { s[i] += n[i]; } }
    eprintln!("emprunt, gage, délai, on vient, maison prise, on paie, rendu, prêté, réclamé, oublié, champs pris, demandé, maison prêtée, or rendu, village : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// L'autel protège, une tombe apaise, et l'on se dit des choses à voix basse.
#[test]
fn on_a_sa_foi() {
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
    let fils: Vec<_> = (1..=24).map(|g| std::thread::spawn(move || {
        let mut w = monde(g, 60);
        w.avancer(4);
        let commun = |q: Pid| w.adulte(q) && w.personnes[q].maison.is_none() && w.personnes[q].metier != Metier::Pretre;
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.pretre_de(l).is_some(), w.par_lieu[l].iter().filter(|&&q| commun(q)).count(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        let (moi, m, mut n) = (b.moi, b.w.lieux[l].proprietaire, [0i64; 11]);
        let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap();
        let j = |b: &Bulle, x: &str| b.journal.iter().any(|j| j.1.contains(x)) as i64;
        let (date, e) = (b.w.date, b.w.evts.len() - 1);
        let gens: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&q| q != moi && b.w.adulte(q) && b.w.age(q) < 60 && b.w.personnes[q].maison.is_none() && b.w.personnes[q].metier != Metier::Pretre && b.corps_de(q).is_some() && !b.w.a_l_ecart(q)).collect();
        if gens.len() < 5 { return n; }
        while b.heure().0 != 8 { b.tic(); }
        let chapelle = batiment(&b, Usage::Chapelle);
        if g % 3 == 0 {
            // Traqué, on demande asile. Ceux qui viennent s'arrêtent au seuil.
            b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), 60);
            b.w.tetes.push(Tete { qui: moi, somme: 40, evt: e, par: m, depuis: date });
            if faire(&mut b, Ordre::Entrer(chapelle), "demander asile", JOUR / 3) {
                n[0] = b.w.asile_de(moi).is_some() as i64;
                b.w.visites.clear();
                b.w.visites.push(Visite { qui: gens[0], affaire: Affaire::Justice, evt: e });
                for _ in 0..JOUR { b.tic(); if j(&b, "s'arrête au seuil") > 0 { n[1] = 1; break; } }
                if n[1] == 1 { for _ in 0..1200 { b.tic(); } assert!(b.captif.is_none(), "graine {g} : pris devant l'autel"); }
                for _ in 0..4 { if b.w.tete_de(moi).is_none() { break; } faire(&mut b, Ordre::Entrer(chapelle), "plaide ta grâce", JOUR / 4); }
                n[2] = b.w.tete_de(moi).is_none() as i64;
            }
        } else if g % 3 == 1 {
            // Une tombe, et quelqu'un qui nous en veut.
            let mort = (0..b.w.personnes.len()).find(|&p| !b.w.vivant(p) && b.w.age(p) > 20).unwrap();
            b.w.saints.retain(|s| s.lieu != l);
            b.w.saints.push(Saint { qui: mort, lieu: l, evt: e });
            assert!(b.nom_de_la_chapelle().contains(&b.w.personnes[mort].prenom));
            b.w.personnes[gens[1]].souvenirs.push(Souvenir { cible: moi, poids: -60, evt: e, date, herite_de: None, motif: "un vieux tort".into() });
            let avant = b.w.opinion(gens[1], moi);
            if faire(&mut b, Ordre::Entrer(chapelle), "à qui tu as fait du tort", JOUR / 3) { n[3] = 1; assert!(b.w.opinion(gens[1], moi) > avant, "graine {g}"); }
            // Un mage que l'on sait mage, et des torches.
            b.w.personnes[moi].don = Don::Connu;
            b.w.heresies.clear();
            b.w.heresies.push(Heresie { evt: e, nom: "Cendreux".into(), credo: Credo::Flammes, gens: gens[2..5].to_vec(), depuis: date });
            b.w.visites.clear();
            b.w.visites.push(Visite { qui: gens[2], affaire: Affaire::Purifier, evt: e });
            for t in 0..JOUR * 2 { if b.exigence().is_some_and(|x| x.mots.contains("À genoux")) { n[4] = 1; b.ordonner(Ordre::Payer); break; } if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); } b.tic(); }
            n[5] = j(&b, "Tu dis les mots");
        } else {
            b.w.heresies.clear();
            for &q in &gens { b.w.personnes[q].traits.compassion = 80; b.w.personnes[q].traits.avidite = 20; }
            b.w.heresies.push(Heresie { evt: e, nom: "Pieds-Nus".into(), credo: Credo::Pauvrete, gens: vec![gens[0], gens[1]], depuis: date });
            if g % 2 == 0 && faire(&mut b, Ordre::Parler(gens[1]), "l'accuser", JOUR / 4) { n[6] = (b.w.heresie_de(gens[1]).is_none() || b.w.audiences.iter().any(|a| a.accuse == gens[1])) as i64; }
            if faire(&mut b, Ordre::Parler(gens[0]), "écouter ce que disent", JOUR / 3) {
                n[7] = b.w.heresie_de(moi).is_some() as i64;
                for &q in &gens[2..5] { if b.w.heresie_de(q).is_none() && faire(&mut b, Ordre::Parler(q), "lui parler des Pieds-Nus", JOUR / 4) { n[8] = 1; if b.w.heresie_de(q).is_some() { n[9] = 1; } } }
                if faire(&mut b, Ordre::Entrer(chapelle), "devant l'autel", JOUR) && b.w.heresie_de(moi).is_none() { n[10] = 1; }
            }
        }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        n
    })).collect();
    let mut s = [0; 11];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..11 { s[i] += n[i]; } }
    eprintln!("asile, au seuil, gracié, prié, torches, juré, livré, cru, prêché, converti, renié : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Une écharpe, une solde, et quelqu'un qui paie mieux.
#[test]
fn on_se_loue_au_plus_offrant() {
    let fils: Vec<_> = (1..=32).map(|g| std::thread::spawn(move || {
        let (mut n, mut w) = ([0i64; 11], monde(g, 30));
        for _ in 0..400 { if w.guerres.iter().any(|x| !x.finie) && (3..9).contains(&w.date.rem_euclid(12)) { break; } w.avancer(1); }
        let Some(m) = w.guerres.iter().find(|x| !x.finie).map(|x| if g % 8 < 4 { x.attaque[0] } else { x.defense[0] }) else { return n };
        let l = w.maisons[m].siege;
        if w.lieux[l].proprietaire != m || w.decideur(m).is_none() { return n; }
        // Des bras à louer, venus d'ailleurs s'il le faut.
        let libre = |w: &Monde, q: Pid| { let x = &w.personnes[q]; w.adulte(q) && w.age(q) < 55 && x.maison.is_none() && x.traits.courage >= 40 && x.conjoint.is_none() && !w.a_l_ecart(q) && w.compagnie_de(q).is_none() && !x.enfants.iter().any(|&e| w.vivant(e) && w.age(e) < 14) };
        for q in w.vivants.iter().copied().filter(|&q| libre(&w, q)).take(6).collect::<Vec<_>>() { w.placer(q, l); }
        let mut b = Bulle::new(w, l);
        let (moi, r) = (b.moi, (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap());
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
    })).collect();
    let mut s = [0; 11];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..11 { s[i] += n[i]; } }
    eprintln!("bande, contrat, retourné, fidèle, bataille, butin, retenus, payé sur le village, écharpe rendue, écorcheurs, à sac : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On paie pour son nom, on l'entend au fond d'une taverne, et ce n'est pas comme cela que c'est arrivé.
#[test]
fn on_entend_chanter_son_nom() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
        let mut w = monde(g, 60);
        w.avancer(4);
        let commun = |w: &Monde, q: Pid| w.adulte(q) && w.age(q) < 60 && w.personnes[q].maison.is_none() && !matches!(w.personnes[q].metier, Metier::Pretre | Metier::Marchand) && !w.a_l_ecart(q) && w.compagnie_de(q).is_none();
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].iter().filter(|&&q| commun(&w, q)).count(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        let (moi, mut n) = (b.moi, [0i64; 6]);
        let gens: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&q| q != moi && commun(&b.w, q) && b.corps_de(q).is_some()).collect();
        if gens.len() < 3 { return n; }
        let (chanteur, ennemi, date) = (gens[0], gens[1], b.w.date);
        b.w.menestrels = vec![chanteur];
        b.w.chansons.clear();
        // Deux faits : le nôtre, et celui de quelqu'un qui nous en veut.
        for q in [moi, ennemi] {
            let e = b.w.evts.len();
            b.w.evts.push(Evenement { date, genre: Genre::Affront, lieu: l, titre: format!("{{p:{q}}} fait parler"), texte: "Cela arrive.".into(), acteurs: vec![(Role::Acteur, q)], maisons: Default::default(), causes: vec![], poids: 90 });
            b.w.personnes[q].evts.push(e);
        }
        b.w.personnes[ennemi].souvenirs.push(Souvenir { cible: moi, poids: -90, evt: 0, date, herite_de: None, motif: "un vieux tort".into() });
        enrichir(&mut b.w, moi, 60);
        let faire = |b: &mut Bulle, geste: Ordre, mot: &str| { for t in 0..JOUR / 2 {
            if !b.w.vivant(moi) || b.captif.is_some() { return false; }
            if t % 30 == 0 && !b.a_terre(moi) { match b.comptoir.clone() {
                Some(c) => { let x = c.choix.iter().position(|x| x.mots.contains(mot)); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); if x.is_some() { return true; } }
                None if b.menace().is_some() => b.ordonner(Ordre::Payer),
                None => b.ordonner(geste),
            } }
            b.tic();
        } false };
        while b.heure().0 != 8 { b.tic(); }
        let avant = b.w.personnes[chanteur].or;
        if faire(&mut b, Ordre::Parler(chanteur), "qu'on chante ton nom") {
            n[0] = 1;
            let c = b.w.chansons.last().unwrap();
            assert!(c.sur == moi && c.client == Some(moi) && c.ton == Ton::Gloire && c.connue == [l] && b.w.personnes[chanteur].or > avant, "graine {g}");
            let v = batiment(&b, Usage::Taverne);
            if faire(&mut b, Ordre::Entrer(v), "écouter «") {
                n[1] = 1;
                let c = b.comptoir.as_ref().unwrap();
                assert!(c.mots.lines().count() >= 8 && c.mots.contains("Personne ne te demande") && !c.mots.contains(['{', '<']), "graine {g} : {}", c.mots);
                if g == 1 { eprintln!("{}\n{}", c.titre, c.mots); }
                b.ordonner(Ordre::Choisir(0));
            }
        }
        while b.heure().0 != 9 { b.tic(); }
        // On a pu le détrousser entre-temps.
        enrichir(&mut b.w, moi, 20);
        if b.w.vivant(moi) && b.corps_de(chanteur).is_some() && faire(&mut b, Ordre::Parler(chanteur), "qu'on rie") {
            n[2] = 1;
            let c = b.w.chansons.last().unwrap().clone();
            assert!(c.ton == Ton::Honte && c.client == Some(moi) && c.sur != moi, "graine {g}");
            n[3] = b.w.personnes[c.sur].souvenirs.iter().any(|s| s.cible == chanteur && s.evt == c.evt) as i64;
        }
        for _ in 0..JOUR * 12 { b.tic(); if !b.w.vivant(moi) { break; } if b.tic.is_multiple_of(60) && b.menace().is_some() { b.ordonner(Ordre::Payer); } }
        n[4] = b.w.chansons.iter().any(|c| c.sur == moi && c.connue.len() > 1) as i64;
        n[5] = b.w.vivants.iter().any(|&q| b.w.personnes[q].souvenirs.iter().any(|s| s.cible == moi && s.motif == "une chanson sur son compte")) as i64;
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        n
    })).collect();
    let mut s = [0; 6];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..6 { s[i] += n[i]; } }
    eprintln!("payée, entendue, contre quelqu'un, il l'apprend, partie ailleurs, on nous en parle : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un vieux bras apprend à un jeune, lui donne sa lame, et le jeune continue quand le vieux n'est plus là.
#[test]
fn on_vieillit_et_on_transmet() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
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
        if b.w.personnes[moi].conjoint.is_some() || !b.w.personnes[moi].enfants.is_empty() || !b.bande.is_empty() || !b.w.vivant(jeune) || b.w.a_l_ecart(jeune) { return n; }
        assert_eq!(b.heritier(), Some(jeune), "graine {g}");
        b.w.personnes[moi].naissance = date - 95 * 12;
        for t in 0..JOUR * 60 { if !b.w.vivant(moi) { break; } if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); } b.tic(); }
        if b.w.vivant(moi) || b.heritier() != Some(jeune) { return n; }
        b.ordonner(Ordre::Renaitre);
        assert_eq!(b.moi, jeune, "graine {g}");
        n[5] = 1;
        n[6] = b.journal.iter().any(|x| x.1.contains("ton maître")) as i32;
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        for e in &b.w.evts { assert!(!e.texte.contains('<'), "graine {g} : {}", e.texte); }
        n
    })).collect();
    let mut s = [0; 7];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..7 { s[i] += n[i]; } }
    eprintln!("plus lent, une leçon, un élève, il progresse, la lame, il continue, on s'en souvient : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On descend le fleuve, on paie une chaîne ou l'on passe dessous, on tombe sur des hommes dans les roseaux, et l'on plonge pour quelqu'un.
#[test]
fn on_prend_le_fleuve() {
    let fils: Vec<_> = (1..=20).map(|g| std::thread::spawn(move || {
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
        let or = b.w.personnes[moi].or;
        if faire(&mut b, "passer les gens") { n[1] = (b.w.personnes[moi].or > or) as i64; }
        let caisse = if let Some(p) = b.w.lieux[milieu].fief() { Bourse::Personne(p.maitre) } else { Bourse::Maison(b.w.lieux[milieu].proprietaire) };
        let nom = b.w.lieux[arrivee].nom.clone();
        let (or, bourse) = (b.w.personnes[moi].or, b.w.solde(caisse));
        let voles = |b: &Bulle| b.journal.iter().filter(|x| x.1.starts_with("Tu paies") || x.1.starts_with("On te donne")).count();
        let avant = voles(&b);
        if faire(&mut b, &nom) && b.lieu == arrivee {
            n[2] = 1;
            assert!(b.w.personnes[moi].lieu == arrivee && b.route.is_none() && b.corps_de(moi).is_some(), "graine {g}");
            // Un brigand a pu passer pendant qu'on cherchait le passeur.
            if voles(&b) == avant { assert_eq!(b.w.personnes[moi].or, or - 2, "graine {g} : une chaîne, deux pièces"); }
            assert_eq!(b.w.solde(caisse), bourse + 2, "graine {g} : la chaîne rapporte à son maître");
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
    })).collect();
    let mut s = [0; 8];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..8 { s[i] += n[i]; } }
    eprintln!("une barque, une journée, un voyage, passé dessous, pris, les roseaux, repêché, des cris : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Celui qu'on a couché revient avec du monde ; on plie, on se bat, on lui tend la main, et il finit par nous suivre.
#[test]
fn l_ennemi_jure_revient() {
    let fils: Vec<_> = (1..=20u64).map(|g| std::thread::spawn(move || {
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
                // De quoi rester debout quand le village s'en mêle.
                b.corps.iter_mut().find(|c| c.qui == moi).unwrap().harnois = Harnois::plein(Armure::Mailles);
                let mut vus = vec![];
                for t in 0..JOUR * 12 {
                    if t % 40 == 0 && !captif(&mut b) && !b.a_terre(moi) && b.w.vivant(moi) {
                        let c = b.corps_de(moi).unwrap().clone();
                        if b.exigence().is_some() { b.ordonner(Ordre::Payer); } else if b.comptoir.is_some() { b.ordonner(Ordre::Arreter); }
                        else if !c.en_combat() && !c.sante.mal_en_point() {
                            let q = b.corps.iter().filter(|k| k.dedans.is_none() && b.w.adulte(k.qui) && b.w.personnes[k.qui].traits.courage > 45 && b.w.personnes[k.qui].metier != Metier::Chevalier && !vus.contains(&k.qui)).min_by_key(|k| ((k.x - c.x).pow(2) + (k.y - c.y).pow(2), k.qui)).map(|k| k.qui).filter(|&q| q != moi && !b.a_terre(q));
                            if let Some(q) = q { b.ordonner(Ordre::Attaquer(q)); }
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
    })).collect();
    let mut s = [0; 6];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..6 { s[i] += n[i]; } }
    eprintln!("revenu, pas seul, plié, main offerte, main serrée, un nouvel ennemi : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On perd contre des gardes, on se réveille au fond : on pioche, on étaye, on complote, et l'on remonte.
#[test]
fn on_descend_a_la_mine() {
    let fils: Vec<_> = (1..=60u64).map(|g| std::thread::spawn(move || {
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
        let or = b.w.lieux[fond].or;
        if commander(&mut b, Usage::Mine, "descendre piocher") { let gagne = b.w.personnes[moi].or; if gagne > 0 || or == 0 { n[8] = 1; } }
        let lime = (0..6).any(|_| b.w.vivant(moi) && b.captif.is_none() && { let d = b.w.lieux[fond].or.min(4); b.w.lieux[fond].or -= d; b.w.personnes[moi].or += d; commander(&mut b, Usage::Mine, "glisser une lime") && b.w.captifs.iter().filter(|k| k.mine && gens.contains(&k.qui)).count() < 3 });
        if lime { n[9] = 1; }
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        n
    })).collect();
    let mut s = [0; 10];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..10 { s[i] += n[i]; } }
    eprintln!("au fond, pioché, étayé, comploté, une pépite, des pierres, le signal, dehors, payé, une lime : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Des dés, honnêtes ou non, un cheval et une maison sur la table, et un bras à coucher.
#[test]
fn on_joue_a_la_table() {
    let fils: Vec<_> = (1..=16u64).map(|g| std::thread::spawn(move || {
        let mut n = [0; 9];
        let mut w = monde(g, 60);
        w.avancer(4);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let don = |b: &mut Bulle, p: Pid, n: i64| { let l = b.lieu; let k = b.w.lieux[l].or.min(n); b.w.payer(Bourse::Lieu(l), Bourse::Personne(p), k); };
        don(&mut b, moi, 60);
        if commander(&mut b, Usage::Atelier, "tombent toujours bien") { n[0] = 1; }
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
                    else { if t / 40 % 3 == 0 { libre("poser le coude").or(libre("jouer aux dés")) } else { libre("jouer aux dés") } };
                    if let Some(k) = k {
                        let m = &c.choix[k].mots;
                        for (i, x) in [(1, "tout pousser"), (2, "avec tes dés à toi"), (3, "ouvrir au couteau"), (4, "ton cheval, contre"), (5, "miser ta maison")] { if m.contains(x) { n[i] = 1; } }
                        b.ordonner(Ordre::Choisir(k));
                        let or = b.w.personnes[moi].or;
                        if or < 8 && n[4] == 0 && b.w.bete_de(moi, Betail::Cheval).is_none() { b.w.animaux.push(Animal { espece: Betail::Cheval, nom: "Cendre".into(), robe: 1, ne: b.w.date - 60, maitre: Some(moi), acquis: 0, mort: None }); }
                    } else { b.ordonner(Ordre::Arreter); }
                } else if b.menace().is_none() && !b.corps_de(moi).unwrap().en_combat() && t % 400 == 0 {
                    if b.w.personnes[moi].or < 2 { don(&mut b, moi, 20); }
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
    })).collect();
    let mut s = [0; 9];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..9 { s[i] += n[i]; } }
    eprintln!("dés plombés, tout poussé, triché, ouverts, un cheval en jeu, une maison en jeu, un bras, une triche vue, un cheval gagné : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un bateau devant le quai : on le garde, on paie, on se cache, ou l'on saute à bord.
#[test]
fn des_voiles_devant_le_quai() {
    let fils: Vec<_> = (1..=48u64).map(|g| std::thread::spawn(move || {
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
    })).collect();
    let mut s = [0; 9];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..9 { s[i] += n[i]; } }
    eprintln!("bateau vu, gardé, payer, caché, avec eux, emmené, on s'est battu, payé, à la rame : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Les chandelles, une besogne, le coffre d'un manoir, une charrette, un ami derrière une grille, et l'intendant à qui l'on dit tout.
#[test]
fn on_passe_la_seconde_porte() {
    let fils: Vec<_> = (1..=16u64).map(|g| std::thread::spawn(move || {
        let mut n = [0u32; 14];
        for mode in 0..5 {
            let mut w = monde(g, 60);
            // Une guilde au complet, qui ne prépare rien encore.
            let pret = |w: &Monde| w.guildes.iter().position(|x| x.coup.is_none() && x.gens.iter().filter(|&&p| !w.a_l_ecart(p)).count() >= 3 && !w.a_l_ecart(x.gens[0]));
            for _ in 0..1200 { if pret(&w).is_some() { break; } w.avancer(1); }
            let Some(k) = pret(&w) else { continue };
            let (evt, l, chef) = (w.guildes[k].evt, w.guildes[k].lieu, w.guildes[k].gens[0]);
            let m = w.lieux[l].proprietaire;
            let riche = (0..w.maisons.len()).filter(|&x| x != m).max_by_key(|&x| w.maisons[x].or).unwrap();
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
    })).collect();
    let v: Vec<[u32; 14]> = fils.into_iter().map(|f| f.join().unwrap()).collect();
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
                if g % 2 == 0 { let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or).unwrap(); b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), 30); b.ordonner(Ordre::Payer); noms += b.journal.iter().any(|j| j.1.contains("Tu ne le tiens pas de moi")) as u32; }
                break;
            }
            b.tic();
        }
    }
    eprintln!("venus : {coups}, noms : {noms}");
    assert!(coups > 0 && noms > 0);
}

/// Devant les pieux, on monte, on enfonce, on creuse, on siffle ; derrière, on tient, on sort de nuit, ou l'on tire le verrou.
#[test]
fn on_est_des_deux_cotes_du_mur() {
    let fils: Vec<_> = (1..=32u64).map(|g| std::thread::spawn(move || {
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
                    if !etage { etage = true; n[1] += 1; }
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
    })).collect();
    let mut s = [0; 14];
    for f in fils { let v = f.join().unwrap(); eprintln!("{v:?}"); for i in 0..14 { s[i] += v[i]; } }
    eprintln!("enceintes, assauts joués, bélier qui frappe, échelles, assauts écrits, verrous, béliers brûlés, sorties ratées, échelles passées, portes, sapes, pris, tenus, perdus : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// À la foire : la sciure, la piste, la thériaque, un cadeau, une bourse qui ne nous appartient pas, et ceux qui nous en veulent.
#[test]
fn on_va_a_la_foire() {
    let fils: Vec<_> = (1..=12u64).map(|g| std::thread::spawn(move || {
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
    })).collect();
    let mut s = [0; 14];
    for f in fils { let v = f.join().unwrap(); for i in 0..14 { s[i] += v[i]; } }
    eprintln!("tente, vieil ennemi, sciure, piste, cadeau choisi, cohue, lutte gagnée, course gagnée, lutte écrite, bourses, mains prises, cadeau, volé, rentrés : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un enfant se montre, s'oublie, se perd et se ramène. Celui qui nous suit est celui qu'on a élevé.
#[test]
fn on_eleve_ses_enfants() {
    let fils: Vec<_> = (1..=16u64).map(|g| std::thread::spawn(move || {
        // [leçon, bâton, veillée, champs, tout promis, fugue ramenée, sac fait de force, clé jetée, préféré qui succède, partage].
        let mut n = [0u32; 10];
        let faire = |b: &mut Bulle, q: Pid, mot: &str| { let moi = b.moi; for t in 0..JOUR / 2 {
            if !b.w.vivant(moi) || !b.w.vivant(q) || captif(b) { return false; }
            if t % 30 == 0 && !b.a_terre(moi) { match b.comptoir.clone() {
                Some(c) => { assert!(c.choix.len() <= 9, "trop de choix"); let x = c.choix.iter().position(|x| x.mots.contains(mot)); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); if x.is_some() { return true; } }
                None if b.menace().is_some() => b.ordonner(Ordre::Payer),
                None => b.ordonner(Ordre::Parler(q)),
            } }
            b.tic();
        } false };
        for mode in 0..4 {
            let mut b = Bulle::new(monde(g, 40), {
                let w = monde(g, 40);
                (0..w.lieux.len()).max_by_key(|&l| w.par_lieu[l].iter().filter(|&&p| (12..15).contains(&w.age(p))).count()).unwrap()
            });
            let (moi, l, date) = (b.moi, b.lieu, b.w.date);
            let v: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&p| (12..15).contains(&b.w.age(p)) && p != moi).take(2).collect();
            let &[aine, autre] = &v[..] else { continue };
            for q in b.w.personnes[moi].enfants.clone() { b.w.personnes[q].souvenirs.clear(); }
            b.w.personnes[moi].enfants = vec![aine, autre];
            b.w.personnes[moi].conjoint = None;
            b.w.personnes[moi].naissance = date - 45 * 12;
            for &q in &v {
                for p in [b.w.personnes[q].mere, b.w.personnes[q].pere].into_iter().flatten() { b.w.personnes[p].enfants.retain(|&c| c != q); }
                let homme = b.w.personnes[moi].sexe == chronique::modele::Sexe::H;
                (b.w.personnes[q].pere, b.w.personnes[q].mere) = if homme { (Some(moi), None) } else { (None, Some(moi)) };
                (b.w.personnes[q].maison, b.w.personnes[q].metier) = (None, Metier::Paysan);
                b.w.personnes[q].souvenirs.clear();
            }
            { let p = &mut b.w.personnes[moi]; (p.traits.armes, p.maison) = (70, None); p.savoirs[Savoir::Forge as usize] = 6000; }
            enrichir(&mut b.w, moi, 40);
            while b.heure().0 != 9 { b.tic(); }
            if !b.w.vivant(moi) { continue; }
            match mode {
                0 => for (k, (q, m)) in [(aine, "passer la journée à lui montrer"), (autre, "un bâton"), (aine, "lui raconter"), (autre, "aux champs des autres"), (autre, "lui promettre tout")].into_iter().enumerate() {
                    for _ in 0..JOUR * 5 { if b.heure().0 == 8 { break; } b.tic(); }
                    let (o, su) = (b.w.opinion(q, moi), b.w.su(aine, Savoir::Forge));
                    if !faire(&mut b, q, m) || !b.w.vivant(q) { break; }
                    let o2 = b.w.opinion(q, moi);
                    let bon = match k { 0 => b.w.su(aine, Savoir::Forge) > su, 3 => o2 < o, 4 => b.w.prefere(moi) == Some(autre) && b.heritier() == Some(autre), _ => o2 > o };
                    n[k] = bon as u32;
                    // Demain, peut-être : pas deux leçons le même jour.
                    for _ in 0..JOUR { b.tic(); }
                },
                1 | 2 => {
                    // Il est parti d'un autre village. On le retrouve ici.
                    let de = b.w.lieux[l].voisins[0];
                    b.w.fugues.push(chronique::modele::Fugue { qui: aine, de, vers: l, depuis: date, evt: 0 });
                    b.w.personnes[aine].souvenirs.push(Souvenir { cible: moi, poids: -40, evt: 1, date, herite_de: None, motif: "une promesse d'enfance".into() });
                    let o = b.w.opinion(aine, moi);
                    for _ in 0..6 {
                        if !faire(&mut b, aine, if mode == 1 { "lui demander de rentrer" } else { "prendre son sac" }) { break; }
                        if !b.w.fugues.iter().any(|f| f.qui == aine) { break; }
                        for _ in 0..JOUR { b.tic(); }
                    }
                    if b.w.vivant(aine) && !b.w.fugues.iter().any(|f| f.qui == aine) && b.w.personnes[aine].lieu == de {
                        let o2 = b.w.opinion(aine, moi);
                        assert!(if mode == 1 { o2 > o } else { o2 < o }, "graine {g}, mode {mode} : {o} puis {o2}");
                        n[4 + mode as usize] = 1;
                    }
                }
                _ => {
                    // Le premier a tout eu à craindre de nous, le second tout eu.
                    for &q in &v { b.w.personnes[q].naissance = date - 20 * 12; }
                    b.w.personnes[aine].naissance -= 12;
                    let hait = g % 2 == 0;
                    if hait { for _ in 0..3 { b.w.personnes[aine].souvenirs.push(Souvenir { cible: moi, poids: -90, evt: 0, date, herite_de: None, motif: "des mots durs".into() }); } }
                    else {
                        b.w.testaments.push((moi, autre));
                        b.w.personnes[aine].souvenirs.push(Souvenir { cible: moi, poids: 30, evt: 0, date, herite_de: None, motif: "un bâton et un poteau".into() });
                    }
                    b.w.personnes[moi].naissance = date - 95 * 12;
                    for t in 0..JOUR * 60 { if !b.w.vivant(moi) { break; } if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); } b.tic(); }
                    if b.w.vivant(moi) || !v.iter().all(|&q| b.w.vivant(q)) || b.heritier() != Some(if hait { aine } else { autre }) { continue; }
                    b.ordonner(Ordre::Renaitre);
                    if hait { assert!(b.moi == aine && b.journal.iter().any(|j| j.1.contains("Qu'on la jette")), "graine {g}"); n[7] = 1; continue; }
                    assert_eq!(b.moi, autre, "graine {g}");
                    n[8] = 1;
                    // L'aîné avait compté sur la moitié.
                    let date = b.w.date;
                    b.w.personnes[aine].souvenirs.push(Souvenir { cible: autre, poids: -62, evt: 0, date, herite_de: None, motif: "ce qu'on avait laissé pour deux".into() });
                    let or = b.w.personnes[aine].or;
                    while b.heure().0 != 9 { b.tic(); }
                    if faire(&mut b, aine, "ouvrir ta bourse") {
                        assert!(b.w.personnes[aine].or > or || b.w.personnes[b.moi].or == 0, "graine {g}");
                        assert!(!b.w.personnes[aine].souvenirs.iter().any(|s| s.motif == "ce qu'on avait laissé pour deux"), "graine {g}");
                        n[9] = 1;
                    }
                }
            }
        }
        n
    })).collect();
    let mut s = [0; 10];
    for f in fils { let n = f.join().unwrap(); for k in 0..10 { s[k] += n[k]; } }
    eprintln!("leçon, bâton, veillée, champs, promesse, ramené, sac fait, clé jetée, préféré, partage : {s:?}");
    assert!(s.iter().all(|&n| n > 1), "il manque quelque chose : {s:?}");
}

/// Traverser le verre : des bêtes s'y lèvent, on y ramasse de quoi payer le don, et l'on y laisse sa tête.
#[test]
fn on_traverse_une_terre_morte() {
    use chronique::modele::Friche;
    let fils: Vec<_> = (1..=16u64).map(|g| std::thread::spawn(move || {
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
                let or = b.w.personnes[moi].or;
                for t in 0..JOUR / 2 {
                    if !b.w.vivant(moi) || !b.w.vivant(q) || captif(&mut b) { break; }
                    if t % 30 == 0 && !b.a_terre(moi) { match b.comptoir.clone() {
                        Some(c) => match c.choix.iter().position(|x| x.mots.contains("ouvrir le chiffon")) { Some(k) => { b.ordonner(Ordre::Choisir(k)); n[6] |= (b.w.personnes[moi].or > or) as u32; break; } None => b.ordonner(Ordre::Arreter) },
                        None if b.menace().is_some() => b.ordonner(Ordre::Payer),
                        None => b.ordonner(Ordre::Parler(q)),
                    } }
                    b.tic();
                }
            }
            assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        }
        n
    })).collect();
    let mut s = [0; 9];
    for f in fils { let n = f.join().unwrap(); for k in 0..9 { s[k] += n[k]; } }
    eprintln!("éclat, bête levée, couchée, murmure, mort à côté, tête perdue, vendu, prix payé, refermée : {s:?}");
    assert!(s.iter().all(|&n| n > 1), "il manque quelque chose : {s:?}");
}

/// Un village, soixante pièces, un drap peint : on fonde sa maison, on signe, on se bat, on dote les siens, on s'assoit sur le trône, et quelqu'un prend la suite.
#[test]
fn on_fonde_sa_maison() {
    const T: [&str; 16] = ["fondée", "impôt", "coffre", "guerre déclarée", "bataille", "paix", "lames", "pacte signé", "pacte refusé", "appel tenu", "appel ignoré", "terre donnée", "règne", "mariage", "héritier", "visite pour un pacte"];
    let fils: Vec<_> = (1..=24u64).map(|g| std::thread::spawn(move || {
        let mut n = [0u32; 16];
        // Au manoir, l'un après l'autre, jusqu'au dernier mot.
        let manoir = |b: &mut Bulle, mots: &[&str]| -> bool {
            for _ in 0..4 {
                for t in 0..JOUR { if (9..17).contains(&b.heure().0) && b.route.is_none() && !b.assiege() { break; } if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); } b.tic(); }
                if !b.w.vivant(b.moi) || captif(b) { return false; }
                if !commander(b, Usage::Manoir, mots[0]) { for _ in 0..600 { b.tic(); } continue; }
                for m in &mots[1..] {
                    let Some(c) = b.comptoir.clone() else { return false };
                    assert!(c.choix.len() <= 9);
                    let Some(k) = c.choix.iter().position(|x| x.mots.contains(m)) else { return false };
                    b.ordonner(Ordre::Choisir(k));
                }
                return true;
            }
            false
        };
        let parler = |b: &mut Bulle, q: Pid, mot: &str| { let moi = b.moi; for t in 0..JOUR / 2 {
            if !b.w.vivant(moi) || !b.w.vivant(q) || captif(b) { return false; }
            if t % 30 == 0 && !b.a_terre(moi) { match b.comptoir.clone() {
                Some(c) => { let x = c.choix.iter().position(|x| x.mots.contains(mot)); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); if x.is_some() { return true; } }
                None if b.menace().is_some() => b.ordonner(Ordre::Payer),
                None => b.ordonner(Ordre::Parler(q)),
            } }
            b.tic();
        } false };
        for mode in 0..4 {
            let w = monde(g, 40);
            let siege = |l: Lid| w.maisons.iter().any(|m| m.eteinte.is_none() && m.siege == l);
            let Some(l) = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none() && !siege(l) && w.siege_devant(l).is_none()).max_by_key(|&l| (w.par_lieu[l].len(), l)) else { continue };
            let mut b = Bulle::new(w, l);
            let (moi, date) = (b.moi, b.w.date);
            let avant = b.w.lieux[l].proprietaire;
            enrichir(&mut b.w, moi, 400);
            let e = b.w.evts.len() - 1;
            b.w.lieux[l].tenure = Some(Tenure::new(moi, e, 17));
            b.w.personnes[moi].traits.armes = 95;
            b.w.personnes[moi].naissance = date - 30 * 12;
            b.plan = Plan::new(&b.w, l);
            for _ in 0..JOUR { b.tic(); }
            let nb = b.w.maisons.len();
            if !manoir(&mut b, &["fonder ta maison", "«"]) { continue; }
            let Some(m) = b.ma_maison() else { continue };
            assert!(m >= nb && b.w.maisons[m].or >= 60 && b.w.lieux[l].proprietaire == m && b.w.lieux[l].tenure.is_none() && b.w.active(avant), "graine {g}");
            n[0] += 1;
            for _ in 0..JOUR { b.tic(); }
            let max = b.w.personnes[moi].or;
            b.w.payer(Bourse::Personne(moi), Bourse::Maison(m), max - 30);
            match mode {
                0 => {
                    n[1] += (manoir(&mut b, &["presser tes villages"]) && b.w.maisons[m].taux == Some(30)) as u32;
                    let or = b.w.maisons[m].or;
                    n[2] += (manoir(&mut b, &["ouvrir le coffre", "prendre 20"]) && b.w.maisons[m].or == or - 20) as u32;
                    if !manoir(&mut b, &["déclarer une guerre", "aux "]) || !b.w.en_guerre(m) { continue; }
                    n[3] += 1;
                    // Une fois sur deux, on s'assure que quelqu'un cherche du travail quelque part.
                    if g % 2 == 1 {
                        let v: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&p| p != moi && (18..45).contains(&b.w.age(p)) && b.w.personnes[p].maison.is_none() && b.w.captif(p).is_none()).take(3).collect();
                        let (evt, depuis) = (b.w.evts.len() - 1, b.w.date);
                        if v.len() == 3 { b.w.compagnies.push(Compagnie { gens: v.into_iter().map(|p| (p, Emploi::Garder)).collect(), evt, depuis, faits: 0, lames: false }); }
                    }
                    n[6] += (manoir(&mut b, &["des lames"]) && b.w.contrats.iter().any(|c| c.pour == m)) as u32;
                    if g % 2 == 0 { n[5] += (manoir(&mut b, &["un drap blanc"]) && !b.w.en_guerre(m)) as u32; continue; }
                    if manoir(&mut b, &["partir te battre"]) && b.forces().is_some() {
                        n[4] += 1;
                        let x = b.w.guerres.iter().rposition(|x| x.attaque.contains(&m)).unwrap();
                        for t in 0..JOUR { if b.forces().is_none() || !b.w.vivant(moi) { break; } if t % 40 == 0 && !b.a_terre(moi) { let c = b.corps_de(moi).unwrap().clone(); if let Some(q) = b.corps.iter().filter(|k| b.camp_adverse(k.qui) == Some(true) && k.sante.sonne == 0).min_by_key(|k| ((k.x - c.x).pow(2) + (k.y - c.y).pow(2), k.qui)).map(|k| k.qui) { b.ordonner(Ordre::Attaquer(q)); } } b.tic(); }
                        assert!(b.w.guerres[x].score != 0 || b.w.guerres[x].finie || b.forces().is_some() || !b.w.vivant(moi), "graine {g} : une bataille pour rien");
                    }
                }
                1 => {
                    // Quelqu'un vient de loin, avec une question.
                    let Some(o) = (0..b.w.maisons.len()).filter(|&o| o != m && o != avant && b.w.active(o) && !b.w.en_guerre(o)).find(|&o| b.w.decideur(o).is_some_and(|d| b.w.adulte(d) && b.w.captif(d).is_none() && b.w.personnes[d].renom.is_none())) else { continue };
                    let d = b.w.decideur(o).unwrap();
                    b.w.pactes.iter_mut().filter(|p| p.a == o || p.b == o).for_each(|p| p.rompu = true);
                    b.w.personnes[moi].renom = None;
                    if g % 3 == 0 { b.w.personnes[d].souvenirs.push(Souvenir { cible: moi, poids: -90, evt: 0, date, herite_de: None, motif: "un regard".into() }); b.w.personnes[d].traits.courage = 10; }
                    else { b.w.personnes[d].souvenirs.push(Souvenir { cible: moi, poids: 80, evt: 0, date, herite_de: None, motif: "un service".into() }); }
                    if g % 3 == 2 { b.w.visites.push(Visite { qui: d, affaire: Affaire::Pacte, evt: 0 }); }
                    else { b.w.placer(d, l); }
                    for t in 0..JOUR * 3 { if b.comptoir.is_some() || b.corps_de(d).is_some() && g % 3 != 2 { break; } if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); } b.tic(); }
                    if g % 3 == 2 {
                        let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|x| x.mots == "signer")) else { continue };
                        b.ordonner(Ordre::Choisir(k));
                        n[15] += b.w.pacte(m, o).is_some() as u32;
                    } else {
                        while b.heure().0 != 10 { b.tic(); }
                        if !parler(&mut b, d, "proposer un pacte") { continue; }
                        if g % 3 == 0 { n[8] += b.w.pacte(m, o).is_none() as u32; continue; }
                        n[7] += b.w.pacte(m, o).is_some() as u32;
                    }
                    if b.w.pacte(m, o).is_none() || !b.w.active(avant) || b.w.en_guerre(o) { continue; }
                    // On l'attaque. Il rappelle ce qui fut juré.
                    let evt = b.w.evts.len() - 1;
                    b.w.guerres.push(Guerre { nom: "guerre d'essai".into(), attaque: vec![avant], defense: vec![o], enjeu: Enjeu::Terre(b.w.maisons[o].siege), debut: b.w.date, evt, score: 0, batailles: vec![], traitres: vec![], finie: false });
                    let guerre = b.w.guerres.len() - 1;
                    b.w.appels.push(Appel { guerre, evt, par: o, allie: m, quand: b.w.date + 2 });
                    b.w.visites.push(Visite { qui: d, affaire: Affaire::Appel, evt });
                    let vient = g % 2 == 0;
                    for t in 0..JOUR * 5 {
                        if let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|x| x.mots.contains("faire sonner la cloche"))) { if vient { b.ordonner(Ordre::Choisir(k)); } else { b.ordonner(Ordre::Arreter); } }
                        if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); }
                        b.tic();
                    }
                    if b.w.guerres[guerre].defense.contains(&m) { assert!(vient); n[9] += 1; }
                    else if b.w.evts[evt..].iter().any(|e| e.titre.contains("ne viennent pas") && e.acteurs[0].1 == moi) { n[10] += 1; assert!(b.w.pacte(m, o).is_none()); }
                }
                2 => {
                    // Une terre de plus, et quelqu'un à qui la donner. Puis le trône.
                    let v = b.w.lieux[l].voisins.iter().copied().find(|&v| b.w.lieux[v].hameau.is_none() && !b.w.maisons.iter().any(|m| m.siege == v));
                    if let Some(v) = v { b.w.lieux[v].proprietaire = m; b.w.lieux[v].tenure = None; }
                    let q = b.corps.iter().map(|c| c.qui).find(|&q| q != moi && b.w.adulte(q) && b.w.personnes[q].maison.is_none() && b.w.fief_de(q).is_none());
                    if let (Some(v), Some(q)) = (v, q) {
                        b.bande.push(q);
                        n[11] += (manoir(&mut b, &["donner une terre", " à "]) && b.w.lieux[v].maitre() == Some(q) && !b.bande.contains(&q)) as u32;
                    }
                    b.w.trone = m;
                    let evts = b.w.evts.len();
                    n[12] += (manoir(&mut b, &["dans le fauteuil", if g % 2 == 0 { "lever un impôt" } else { "tournoi" }]) && b.w.evts.len() > evts) as u32;
                }
                _ => {
                    let v: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&p| p != moi && (19..30).contains(&b.w.age(p)) && b.w.personnes[p].maison.is_none() && b.w.personnes[p].conjoint.is_none() && b.w.captif(p).is_none()).take(1).collect();
                    let Some(&c) = v.first() else { continue };
                    for q in b.w.personnes[moi].enfants.clone() { if b.w.personnes[q].maison == Some(m) { b.w.affilier(q, None); } }
                    b.w.personnes[moi].enfants = vec![c];
                    let homme = b.w.personnes[moi].sexe == chronique::modele::Sexe::H;
                    (b.w.personnes[c].pere, b.w.personnes[c].mere) = if homme { (Some(moi), None) } else { (None, Some(moi)) };
                    b.w.personnes[c].famille = b.w.personnes[moi].famille;
                    b.w.affilier(c, Some(m));
                    n[13] += (manoir(&mut b, &["chercher un parti"]) && b.w.personnes[c].conjoint.is_some()) as u32;
                    b.w.personnes[moi].naissance = date - 95 * 12;
                    for t in 0..JOUR * 60 { if !b.w.vivant(moi) { break; } if t % 60 == 0 && b.menace().is_some() { b.ordonner(Ordre::Payer); } b.tic(); }
                    if b.w.vivant(moi) || !b.w.vivant(c) || !b.w.active(m) { continue; }
                    b.ordonner(Ordre::Renaitre);
                    if b.moi == moi || b.w.personnes[b.moi].maison != Some(m) { continue; }
                    assert_eq!(b.w.maisons[m].chefs.last().unwrap().0, b.moi, "graine {g} : on n'a pas repris la maison");
                    n[14] += (b.lieu == l && b.ma_maison() == Some(m)) as u32;
                    for _ in 0..JOUR { b.tic(); }
                }
            }
        }
        n
    })).collect();
    let mut s = [0; 16];
    for f in fils { let n = f.join().unwrap(); for i in 0..16 { s[i] += n[i]; } }
    eprintln!("{:?}", T.iter().zip(s).collect::<Vec<_>>());
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On peut reprendre la vie d'un autre : son toit, sa chaîne, ses dettes. Et la même partie se rejoue.
#[test]
fn on_reprend_la_vie_d_un_autre() {
    // Le premier monde où chaque destin se trouve.
    let mut vus = std::collections::BTreeMap::new();
    for age in [50, 90, 130] {
        if vus.len() == 7 { break; }
        let fils: Vec<_> = (1..=30).map(|g| std::thread::spawn(move || (g, monde(g, age).sorts()))).collect();
        for f in fils { let (g, v) = f.join().unwrap(); for s in v { vus.entry(s.destin).or_insert((g, age, s)); } }
    }
    assert_eq!(vus.len(), 7, "destins : {vus:?}");
    let fils: Vec<_> = vus.into_values().map(|(g, age, s)| std::thread::spawn(move || {
            let jouer = || {
                let w = monde(g, age);
                let (nom, du, or, mine) = (w.nom(s.qui), w.dettes_de(s.qui).iter().map(|d| d.du).sum::<i64>(), w.personnes[s.qui].or, w.captif(s.qui).is_some());
                let mut b = Bulle::dans_la_peau(w, s.qui);
                assert!(b.moi == s.qui && b.w.joue(s.qui) && b.w.nom(s.qui) == nom && b.corps_de(s.qui).is_some(), "graine {g}, {:?}", s.destin);
                assert_eq!((b.w.dettes_de(s.qui).iter().map(|d| d.du).sum::<i64>(), b.w.personnes[s.qui].or), (du, or), "{:?}", s.destin);
                assert_eq!(mine, b.captif.is_some(), "graine {g}, {:?}", s.destin);
                assert_eq!(b.corps.iter().filter(|c| c.qui == s.qui).count(), 1);
                assert!(b.journal.iter().any(|x| x.1.contains(&nom)) && !b.journal.iter().any(|x| x.1.contains('{')));
                for t in 0..3 * JOUR { if t % 977 == 0 { b.ordonner(Ordre::Travailler); } b.tic(); }
                (b.journal, empreinte(&b.w))
            };
            assert_eq!(jouer(), jouer(), "graine {g}, {:?}", s.destin);
    })).collect();
    for f in fils { f.join().unwrap(); }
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

/// Un mort que personne n'explique : on fouille l'herbe, on interroge, on insiste, on confronte, on donne un nom. Et quand c'est nous, on nous interroge.
#[test]
fn on_cherche_qui_a_tue() {
    let fils: Vec<_> = (1..=40).map(|g| std::thread::spawn(move || {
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
            for _ in 0..JOUR { b.tic(); }
            if !b.w.vivant(moi) || b.lieu != l || b.route.is_some() { continue; }
            if !coupable { assert!(b.traces.iter().any(|x| x.victime == v) || b.w.mysteres.iter().all(|m| m.victime != v), "graine {g} : pas de trace"); }
            let trace = b.traces.iter().find(|x| x.victime == v).copied();
            let mut dits = 0;
            for tour in 0..60 * TICS_PAR_SECONDE * 12 {
                b.tic();
                if !b.w.vivant(moi) { break; }
                if let Some(c) = b.comptoir.clone() {
                    let veut = |m: &str| c.choix.iter().position(|x| x.mots.contains(m));
                    if veut("rien vu").is_some() { n[7] += 1; let i = if g % 2 == 0 { veut("que c'est toi") } else { Some(c.choix.len().saturating_sub(2).min(1)) }.unwrap_or(0); n[8] += c.choix[i].mots.contains("c'est toi") as usize; b.ordonner(Ordre::Choisir(i)); continue; }
                    let ordre = ["chercher dans l'herbe", "demander comment", "en face ce qu'on", "demander ce qu'on sait", "insister"].iter().enumerate().find_map(|(k, m)| veut(m).map(|i| (k, i)));
                    if let Some(i) = veut("lui donner un nom").filter(|_| dits > 9) { n[6] += 1; b.ordonner(Ordre::Choisir(i)); continue; }
                    if let Some((k, i)) = ordre { n[k] += 1; dits += (k >= 2) as usize; b.ordonner(Ordre::Choisir(i)); continue; }
                }
                if tour % 90 == 0 {
                    if let (Some(x), true) = (trace, tour < 900) { b.ordonner(Ordre::Aller(x.x, x.y)); continue; }
                    // Le proche d'abord, puis chacun à son tour.
                    let gens: Vec<Pid> = b.corps.iter().filter(|c| c.qui != moi && c.dedans.is_none() && b.w.age(c.qui) >= 12).map(|c| c.qui).collect();
                    if !gens.is_empty() { let q = if (tour / 90) % 3 == 1 && gens.contains(&k) { k } else { gens[(tour / 90) as usize % gens.len()] }; b.ordonner(Ordre::Parler(q)); }
                }
            }
            let carnet = b.carnet();
            assert!(!carnet.contains('{') && !carnet.contains('<'), "graine {g} : {carnet}");
            if g % 9 == 3 && !coupable { eprintln!("{carnet}"); }
            n[5] += b.w.enquetes.iter().any(|x| x.qui == moi && x.indices.iter().any(|d| d.de.is_some() && d.de == d.contre)) as usize;
        }
        n
    })).collect();
    let mut s = [0; 9];
    for f in fils { let v = f.join().unwrap(); for i in 0..9 { s[i] += v[i]; } }
    eprintln!("herbe, ouvertes, en face, questions, insister, aveux, noms donnés, interrogé, avoué : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Le même monde, sans nous : le même jour de départ, d'autres morts. On le regarde sans rien changer ici.
#[test]
fn on_voit_le_monde_sans_soi() {
    let fils: Vec<_> = (1..=8).map(|g| std::thread::spawn(move || {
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
    })).collect();
    let n: usize = fils.into_iter().map(|f| f.join().unwrap()).sum();
    assert!(n > 0, "personne ne manque nulle part");
}

/// Une carte blanche au départ. On y met ce qu'on voit, ce qu'on nous raconte, et on la corrige en marchant.
#[test]
fn on_se_fait_une_carte() {
    let fils: Vec<_> = (1..=10).map(|g| std::thread::spawn(move || {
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
                else if let Some((_, v)) = b.route { let s = b.plan.sorties.iter().find(|s| s.0 == v).unwrap().1; b.ordonner(Ordre::Aller(s.0 * CASE, s.1 * CASE)); }
                else if let Some(c) = b.comptoir.clone() {
                    let veut = |m: &str| c.choix.iter().position(|x| x.mots.contains(m) && x.prix <= b.w.personnes[moi].or);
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
    })).collect();
    let mut s = [0; 6];
    for f in fils { let v = f.join().unwrap(); for i in 0..6 { s[i] += v[i]; } }
    eprintln!("chemins demandés, cartes copiées, vendues, faussées, corrections : {s:?}");
    assert!(s[..5].iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On quitte la route à pied, on s'y perd, on y trouve des endroits et des morts, et l'on ressort ailleurs.
#[test]
fn on_quitte_les_routes() {
    let ici = |b: &Bulle| { let c = b.corps_de(b.moi).unwrap(); (c.x / CASE, c.y / CASE) };
    let fils: Vec<_> = (1..=120).map(|g| std::thread::spawn(move || {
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
    })).collect();
    let mut s = [0; 8];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..8 { s[i] += n[i]; } }
    eprintln!("pans, perdu, route, village, mort ramené, endroit, trouvé, toile : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On coupe une route : ce qu'elle portait est à nous, et manque ailleurs. Une forge sans fer ne vend pas d'épée.
#[test]
fn on_coupe_une_route() {
    let (mut pris, mut forges, mut manques) = (0, 0, 0);
    for g in 1..=6 {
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
        // Quand les remises sont vides, ce qui manque manque à cause du tronc. Une route après l'autre.
        for z in b.w.lieux[l].voisins.clone() {
            let mut w = monde(g, 40);
            let tronc = w.evts.len() - 1;
            w.barrage = Some(Barrage { par: w.vivants[0], entre: (l.min(z), l.max(z)), evt: tronc, jusque: w.date + 6, pris: [0; 5] });
            for x in [l, z] { w.lieux[x].matiere.reserves = [0; 5]; }
            w.avancer(5);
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
    assert!(pris > 0 && forges >= 3 && charges >= 2 && manques > 1, "{manques} pénuries");
}

/// Un seigneur change son pays : un champ de plus, des ronces en moins, des murs, un pont. On le voit sur le plan, et tout reste ouvert.
#[test]
fn on_change_le_pays() {
    let fils: Vec<_> = (1..=12).map(|g| std::thread::spawn(move || {
        let w = monde(g, 40);
        // Un tiers du temps, au bord du fleuve : il faut de l'eau pour un pont.
        let l = if g % 3 == 0 { w.fleuve.iter().copied().find(|&l| w.lieux[l].hameau.is_none() && w.lieux[l].visage.pont.is_none()).unwrap_or(peuple(&w)) } else { peuple(&w) };
        let mut b = Bulle::new(w, l);
        let moi = b.moi;
        let e = b.w.evts.len() - 1;
        b.w.lieux[l].tenure = Some(Tenure::new(moi, e, 17));
        b.w.personnes[moi].or += 400;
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
    })).collect();
    let mut s = [0; 5];
    for f in fils { let v = f.join().unwrap(); for i in 0..5 { s[i] += v[i]; } }
    eprintln!("bois abattus, ronces arrachées, murs, ponts, changements en vingt-cinq ans : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Le casque prend le coup de la tête, une lame s'émousse et casse, et tout se répare. Du minerai au lingot, on peut le faire seul.
#[test]
fn ce_qu_on_porte_s_use() {
    let fils: Vec<_> = (1..=12u64).map(|g| std::thread::spawn(move || {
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
        for m in 0..b.w.maisons.len() { let n = 200 - b.w.personnes[moi].or; b.w.payer(Bourse::Maison(m), Bourse::Personne(moi), n); }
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
    })).collect();
    let mut s = [0; 9];
    for (g, f) in fils.into_iter().enumerate() { let n = f.join().unwrap(); eprintln!("graine {} : {n:?}", g + 1); for i in 0..9 { s[i] += n[i]; } }
    eprintln!("armure marquée, lame émoussée, lame cassée, réparé, rien sans fer, fondu, un lingot, brisée, reforgée : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Crier un ordre : on tient une porte sans courir après personne, on prend quelqu'un à revers, on se replie.
#[test]
fn on_crie_aux_siens() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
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
        let gens: Vec<Pid> = b.corps.iter().map(|c| c.qui).filter(|&p| p != moi && (18..50).contains(&b.w.age(p)) && b.w.personnes[p].maison.is_none()).collect();
        if gens.len() < 6 { return n; }
        let amis = [gens[0], gens[1]];
        for q in amis { b.bande.push(q); b.w.personnes[q].traits.armes = 60; b.w.personnes[q].traits.courage = 95; }
        // Devant une porte.
        let porte = b.plan.batiments[batiment(&b, Usage::Taverne)].porte;
        b.ordonner(Ordre::Aller(porte.0 * CASE + 50, porte.1 * CASE + 50));
        for _ in 0..3000 { b.tic(); if carre(ici(&b), porte) <= 4 { break; } }
        if !crier(&mut b, None, "tenir") { eprintln!("graine {g} : personne n'écoute"); return n; }
        let Some(&(poste, true)) = b.fanions().first() else { panic!("graine {g} : pas de fanion") };
        for _ in 0..400 { b.tic(); }
        let loin = |b: &Bulle, q: Pid| b.corps_de(q).map_or(0, |c| carre((c.x / CASE, c.y / CASE), poste));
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
        if b.w.vivant(moi) && !b.a_terre(moi) && crier(&mut b, None, "suivre") { assert!(b.fanions().is_empty() && b.tiennent.is_empty() && amis.iter().all(|&q| b.consigne(q).is_none())); n[4] = 1; }
        n
    })).collect();
    let mut s = [0; 5];
    for f in fils { let n = f.join().unwrap(); for i in 0..5 { s[i] += n[i]; } }
    eprintln!("tenu, contourné, vraiment dans le dos, repliés, suivis : {s:?}");
    assert!(s.iter().all(|&n| n >= 3) && s[2] * 2 >= s[1], "{s:?}");
}

/// À la tête d'une compagnie sous contrat, on choisit comment la ligne se bat, et les quatre façons ne se ressemblent pas.
#[test]
fn on_mene_la_ligne() {
    const T: [&str; 4] = ["foncer", "serrer", "côté", "reculer"];
    let fils: Vec<_> = (0..64u64).map(|n| std::thread::spawn(move || {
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
        for _ in 0..10 * TICS_PAR_SECONDE { b.tic(); }
        let bouge = miens.iter().zip(&avant).filter(|(&p, a)| (t != 1 || b.corps_de(p).is_some_and(|c| !c.en_combat())) && carre(place(&b, p), **a) > 300 * 300).count();
        if t == 1 { assert!(bouge <= miens.len() / 4, "graine {g} : {bouge} sur {} ont bougé", miens.len()); assert!(b.fanions().iter().any(|f| f.1) || b.forces().is_none()); }
        let mut reste = (0, 0);
        for _ in 0..JOUR / 2 { let Some(f) = b.forces() else { break }; reste = f; b.tic(); }
        assert!(b.forces().is_none(), "graine {g} : la bataille ne finit pas");
        assert!(!b.w.evts[e].texte.contains('<'));
        assert_eq!(b.w.or_total(), b.w.or_initial + b.w.or_frappe);
        let j = |t: &str| b.journal.iter().any(|x| x.1.contains(t));
        let eux = if j("ils plantent les talons") { 1 } else if j("il y a moins de monde") { 2 } else if j("ils regardent derrière eux") { 3 } else { 0 };
        Some((t, eux, j("Le champ est à vous"), bouge > 3, reste.0 as i32 - reste.1 as i32))
    })).collect();
    let (mut s, mut bouge, mut reste) = ([[(0u32, 0u32); 4]; 4], [0; 4], [[0; 4]; 4]);
    for f in fils { if let Some((t, e, gagne, b, r)) = f.join().unwrap() { s[t][e].0 += gagne as u32; s[t][e].1 += 1; bouge[t] += b as u32; reste[t][e] += r; } }
    eprintln!("gagnées sur livrées, foncer/serrer/côté/reculer contre les mêmes : {s:?} ; ceux qui restent, les nôtres moins les leurs : {reste:?} ; ont bougé tout de suite {bouge:?}");
    assert!(s.iter().all(|l| l.iter().map(|x| x.1).sum::<u32>() >= 4) && bouge[0] > 0 && bouge[2] > 0);
}

/// Dans un village, un inconnu n'attend pas : on lui confie un paquet, on le prend pour juge, on le soupçonne, on l'enrôle. Et ses réponses laissent des traces.
#[test]
fn on_vient_trouver_l_inconnu() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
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
            if let Some(i) = k("donner raison à") { b.ordonner(Ordre::Choisir(i)); n[0] += 1; assert!(b.w.evts[avant].titre.contains(" donne raison à ") && b.w.evts[avant].acteurs[0].1 == moi, "graine {g}"); }
            else if let Some(i) = k("porter un paquet") { b.ordonner(Ordre::Choisir(i)); n[1] += 1; assert!(b.missions.iter().any(|m| m.quoi == Demande::Paquet && m.somme > 0), "graine {g}"); }
            else if let Some(i) = k("jurer que ce") { b.ordonner(Ordre::Choisir(i)); n[2] += 1; }
            else if let Some(i) = k("te mettre au service") { b.ordonner(Ordre::Choisir(i)); n[3] += 1; assert!(b.serment.is_some(), "graine {g}"); }
            else { b.ordonner(Ordre::Arreter); n[4] += 1; }
            assert_eq!(b.w.or_total(), or, "graine {g}");
        }
        n[5] = b.journal.iter().filter(|x| x.1.ends_with(" vient vers toi.")).count();
        n
    })).collect();
    let mut s = [0; 6];
    for f in fils { let v = f.join().unwrap(); for i in 0..6 { s[i] += v[i]; } }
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
            let or = b.w.personnes[moi].or;
            if garder {
                if !commander(&mut b, Usage::Atelier, "ouvrir le paquet") { continue; }
                assert!(b.missions.is_empty() && b.w.personnes[moi].or >= or && b.w.prix_de_sa_tete(moi) > 0 && b.w.opinion(m.de, moi) < 0, "graine {g}");
                faits[1] += 1;
            } else {
                // Le voisin est justement de passage.
                let vers = b.w.personnes[m.vers].lieu;
                let mut c = Bulle::new(b.w, vers);
                c.missions = vec![m];
                let (moi, or) = (c.moi, c.w.personnes[c.moi].or);
                if c.corps_de(m.vers).is_none() { continue; }
                for t in 0..JOUR { if t % 400 == 0 && !c.missions.is_empty() { c.ordonner(Ordre::Parler(m.vers)); } c.tic(); if c.missions.is_empty() { break; } }
                if !c.missions.is_empty() || !c.w.evts.last().unwrap().titre.starts_with("Un paquet ") { continue; }
                assert!(c.w.personnes[moi].or > or && c.w.opinion(m.de, moi) > 0, "graine {g}");
                faits[0] += 1;
            }
        }
    }
    panic!("portés, volés : {faits:?}");
}

/// Une journée de travail nourrit et loge ; le métier appris paie mieux ; et les poches vides d'un village n'arrêtent pas ceux qui ont encore de quoi.
#[test]
fn une_journee_de_travail_nourrit_et_loge() {
    let mut b = Bulle::new(monde(5, 30), peuple(&monde(5, 30)));
    let moi = b.moi;
    while b.tic % JOUR < 14 * (JOUR / 24) { if !b.au_travail() { b.ordonner(Ordre::Travailler); } b.tic(); if b.comptoir.is_some() { b.ordonner(Ordre::Arreter); } if b.exigence().is_some() { b.ordonner(Ordre::Payer); } }
    assert!(b.journal.iter().any(|x| x.1.contains("tu manges")) && b.faim(moi) == 0);
    commander(&mut b, Usage::Taverne, "rien de tel");
    let c = b.comptoir.clone().expect("la taverne");
    assert!(c.choix.iter().any(|x| x.mots.contains("dormir dans la paille") && x.prix == 0), "{:?}", c.choix);
}

/// On lit sur les visages, mais pas dans les têtes : la raison ne s'affiche que si l'on y était, ou si l'on s'est parlé. De retour, on voit ce qu'on a laissé.
#[test]
fn on_sait_pourquoi() {
    let fils: Vec<_> = (1..=16).map(|g| std::thread::spawn(move || {
        let w = monde(g, 30);
        let l = peuple(&w);
        let mut b = Bulle::new(w, l);
        let (moi, mut cible, mut n) = (b.moi, None, [0; 5]);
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
    })).collect();
    let mut s = [0; 5];
    for f in fils { let v = f.join().unwrap(); for i in 0..5 { s[i] += v[i]; } }
    assert!(s[0] > 20 && s[1] > 20 && s[3] > 0 && s[4] > 0, "raisons sues, airs sans raison, rappels, absences, suites : {s:?}");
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
    b.w.lieux[l].matiere.reserves = [200; 5];
    let total = b.w.or_total();
    while b.heure().0 != 9 { b.tic(); }
    assert!(commander(&mut b, Usage::Atelier, "s'achète et se vend"));
    let rayon = |b: &Bulle| b.etal().unwrap().into_iter().find(|r| r.quoi == Denree::Sel).unwrap();
    let (r, avant) = (rayon(&b), b.w.personnes[moi].or);
    b.ordonner(Ordre::Troquer(Denree::Sel, true));
    assert!(b.w.personnes[moi].or == avant - r.achat && rayon(&b).mien == 1);
    let (r, avant) = (rayon(&b), b.w.personnes[moi].or);
    b.ordonner(Ordre::Troquer(Denree::Sel, false));
    assert!(b.w.personnes[moi].or == avant + r.vente && rayon(&b).mien == 0 && b.w.or_total() == total + b.w.or_frappe - (total - b.w.or_initial));
}
