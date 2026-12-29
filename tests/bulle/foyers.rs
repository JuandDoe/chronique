//! Bâtir, aimer, croire, gouverner.

use super::*;

#[test]
fn on_pese_sur_la_chronique() {
    let fils = ensemble(1..=12, |g| {
        let mut w = monde(g, 45);
        let l = if g % 2 == 0 { peuple(&w) } else { w.maisons[w.lieux[0].proprietaire].siege };
        // Un village sur trois n'attend que quelqu'un pour le dire tout haut.
        if g % 3 == 0 { w.lieux[l].colere = 90; }
        // Trois timides en veulent au même voisin, et n'oseront pas le lui dire.
        let v: Vec<Pid> = w.par_lieu[l].iter().copied().filter(|&p| w.adulte(p) && w.personnes[p].maison.is_none()).collect();
        if let Some((&z, reste)) = v.split_first() {
            let (evt, date) = (w.evts.len() - 1, w.date);
            for &q in reste.iter().filter(|&&q| w.proche(q, z) == 0).take(3).collect::<Vec<_>>() {
                w.personnes[q].traits.courage = 30;
                w.personnes[q].souvenirs.push(Souvenir { cible: z, poids: -95, evt, date, herite_de: None, motif: "une grange brûlée".into() });
            }
        }
        let mut b = Bulle::new(w, l);
        // On a entendu dire qui a tué, dans le pays de celui qui juge ici.
        let (w, m) = (&b.w, b.w.lieux[l].proprietaire);
        let su = (0..w.rumeurs.len()).rev().find(|&c| matches!(w.rumeurs[c].sujet, Sujet::Meurtre { tueur, .. } if w.vivant(tueur) && w.adulte(tueur) && w.suzerain(tueur) == m));
        let (moi, date) = (b.moi, b.w.date);
        if let Some(c) = su { b.w.personnes[moi].croyances.insert(c, Croyance { source: None, date }); }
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
    });
    let mut s = std::collections::BTreeMap::<String, u32>::new();
    for f in fils { for (k, n) in f { *s.entry(k).or_default() += n; } }
    eprintln!("ce qu'on a choisi, et ce qui en reste : {s:?}");
    for k in ["* lettres remises", "* vengeances", "* chantages", "* harangues", "* révoltes nées de nous", "au service", "dénoncer"] { assert!(s.get(k).is_some_and(|&n| n > 0), "{k} : jamais vu"); }
}

#[test]
fn on_fonde_un_foyer_et_il_continue() {
    let fils = ensemble(1..=40, |g| {
        let jouer = |jours: u64| {
            let w = monde(g, 40);
            let l = peuple(&w);
            let mut b = Bulle::new(w, l);
            // De quoi s'établir, pris au village : l'or ne naît pas ici.
            b.w.payer(Bourse::Lieu(l), Bourse::Personne(b.moi), 100);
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
    });
    let mut s = [0; 5];
    for (g, (n, r, _)) in fils.into_iter().enumerate() { for i in 0..5 { s[i] += n[i]; } if g < 3 { eprintln!("graine {} {n:?}\n{r}", g + 1); } }
    eprintln!("graines : maisons, terres, mariages, enfants, héritages : {s:?}");
    assert!(s.iter().all(|&n| n > 0));
}

/// Le don se voit, se paie, soigne, effraie, et finit par emporter la raison.
#[test]
fn le_don_se_paie() {
    let fils = ensemble(1..=18, |g| {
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
            // Une fois sur deux, un village de dévots : c'est là qu'on dénonce.
            if g % 2 == 0 { for p in b.w.par_lieu[l].clone() { b.w.personnes[p].traits.piete = 95; } }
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
    });
    let mut s = [0; 6];
    for n in fils { for i in 0..6 { s[i] += n[i]; } }
    eprintln!("sorts du joueur, feux, soins, terres maudites, folies, accusations : {s:?}");
    assert!(s.iter().all(|&n| n > 0));
}

/// Un hameau naît sur une route, grandit de ses propres bras, nourrit son monde, et survit à son maître.
#[test]
fn on_batit_un_hameau() {
    let fils = ensemble(1..=10, |g| {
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
        let h = (n0..b.w.lieux.len()).find(|&l| nous(b.w.evts[b.w.lieux[l].hameau.as_ref().unwrap().fondation].acteurs[0].1)).unwrap_or_else(|| panic!("graine {g} : rien de fondé, lieu {} route {:?} hameau {} or {} vivant {} {:?}", b.lieu, b.route, b.w.lieux[b.lieu].hameau.is_some(), b.w.personnes[b.moi].or(), b.w.vivant(b.moi), b.journal.iter().rev().take(4).collect::<Vec<_>>()));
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
        for l in &b.w.lieux { assert!(l.or() >= 0 && l.peuple > 0 && l.grenier >= 0); }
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
            // L'héritier avait peut-être déjà le sien : c'est celui-ci qui doit avoir changé de mains.
            assert_eq!(b.w.lieux[h].maitre() == Some(b.moi), suite, "graine {g} : le hameau se transmet");
            legs = suite as u32;
            for _ in 0..JOUR { b.tic(); }
        }
        let histoire: Vec<String> = b.w.lieux[h].evts.iter().map(|&e| format!("{} : {}", date_txt(b.w.evts[e].date), chronique::export::Plume::new(&b.w).titre(e))).collect();
        (b.w.lieux[h].nom.clone(), tot, tard, formes, legs, histoire)
    });
    let r: Vec<_> = fils;
    for (i, x) in r.iter().enumerate() { eprintln!("graine {} : {} (bâtis, âmes, lits) {:?}, dix ans après {:?}, {} formes, legs {}{}", i + 1, x.0, x.1, x.2, x.3, x.4, if i < 2 { format!("\n    {}", x.5.join("\n    ")) } else { String::new() }); }
    assert!(r.iter().filter(|x| x.1.0 >= 4).count() >= 6 && r.iter().filter(|x| x.1.1 >= 4).count() >= 5);
}

/// Refuser l'impôt amène des hommes et des torches. On les repousse deux fois et l'on est libre, ou l'on plie.
#[test]
fn on_tient_tete_au_seigneur() {
    let fils = ensemble(1..=18, |g| {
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
                        let k = ["ne plus payer", "confier la garde", "manger", "cuisiner"].iter().filter(|m| **m != "manger" || b.faim(moi) > 0).find_map(|m| c.choix.iter().position(|k| k.prix <= b.w.personnes[moi].or() && k.mots.contains(m)));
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
    });
    let mut s = [0; 8];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..8 { s[i] += n[i]; } }
    eprintln!("assauts vécus, assauts en tout, brûlés, libres, refus, morts, gardes, joueur vivant : {s:?}");
    assert!(s[0] >= 3 && s[1] > s[0] && s[2] > 0 && s[3] > 0 && s[4] > 0 && s[5] > 0 && s[6] > 0);
}

/// La peste vue de près : on veille, on l'attrape, on en meurt ou l'on guérit, on paie la barrière, on l'emporte ailleurs.
#[test]
fn la_peste_se_voit_de_pres() {
    let fils = ensemble(1..=70u64, |g| {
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
                let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap();
                if b.w.personnes[moi].or() < 30 { b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 60); }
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
    });
    let v: Vec<[u32; 9]> = fils;
    let s: [u32; 9] = v.iter().fold([0; 9], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("croix, attrapée, guérie, morts, barrière, voyages, apportée, veillés debout, pains : {s:?} {v:?}");
    for (k, n) in s.iter().enumerate() { assert!(*n > 0, "rien pour la colonne {k}"); }
}

/// Un village se reçoit, s'achète ou se prend ; on y juge, on le presse, et un jour il se lève.
#[test]
fn on_devient_seigneur() {
    let fils = ensemble(1..=48u64, |g| {
        let w = monde(g, 40);
        let cour = g % 4 < 2;
        let l = if cour { (0..w.maisons.len()).filter(|&m| w.active(m) && w.decideur(m).is_some_and(|d| w.personnes[d].lieu == w.maisons[m].siege)).map(|m| w.maisons[m].siege).max_by_key(|&l| (w.terres(w.lieux[l].proprietaire).len(), l)).unwrap() }
            else { (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none() && w.maisons[w.lieux[l].proprietaire].siege != l).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap() };
        let mut b = Bulle::new(w, l);
        let (debut, moi) = (b.w.evts.len(), b.moi);
        let m = b.w.lieux[l].proprietaire;
        for _ in 0..3 { let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap(); let n = b.w.maisons[r].or(); b.w.payer(Bourse::Maison(r), Bourse::Personne(moi), n.min(150)); }
        b.w.personnes[moi].traits.armes = 95;
        { let c = b.corps.iter_mut().find(|c| c.qui == moi).unwrap(); (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles)); }
        if g % 4 == 0 {
            let (d, date, evt) = (b.w.decideur(m).unwrap(), b.w.date, debut - 1);
            b.w.personnes[moi].metier = Metier::Chevalier;
            b.w.personnes[d].souvenirs.push(Souvenir { cible: moi, poids: 80, evt, date, herite_de: None, motif: "un service".into() });
        }
        if g % 4 == 1 { let (t, n) = (b.w.lieux.len() - 1, b.w.maisons[m].or() - 100); b.w.payer(Bourse::Maison(m), Bourse::Lieu(t), n); }
        if !cour { b.w.lieux[l].colere = 70; }
        let (mut n, mut mien, mut accuse, mut assauts) = ([0i64; 16], false, false, false);
        let sain = b.corps_de(moi).unwrap().sante.clone();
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
                    let a = |m: &str| k.choix.iter().position(|x| x.mots.contains(m) && x.prix <= b.w.personnes[moi].or());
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
                // Ailleurs, on prend le village sans tomber, rien ne le calme, et l'on tient assez longtemps pour l'entendre.
                if g % 4 == 2 { if b.mon_fief() == Some(l) { b.w.lieux[l].colere = 150; } for q in b.bande.clone().into_iter().chain([moi]) { if let Some(c) = b.corps.iter_mut().find(|c| c.qui == q) { c.sante = sain.clone(); } } }
                // Deux voisins ont toujours quelque chose à se disputer.
                if g % 4 == 2 && b.mon_fief() == Some(l) && !b.w.litiges.iter().any(|x| x.lieu == l) {
                    let v: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&p| p != moi && b.w.adulte(p) && b.w.captif(p).is_none() && b.w.personnes[p].maison.is_none() && !b.bande.contains(&p)).take(2).collect();
                    if v.len() == 2 { let (evt, depuis) = (b.w.evts.len() - 1, b.w.date); b.w.litiges.push(Litige { lieu: l, entre: (v[0], v[1]), quoi: "une clôture", droit: true, evt, depuis, sur: None }); }
                }
                if b.mon_fief() == Some(l) && !accuse {
                    accuse = true;
                    // Une fois sur deux, la maison renonce tout de suite : il ne reste que le village à craindre.
                    if g % 8 < 4 { b.w.lieux[l].tenure.as_mut().unwrap().repousses = 2; }
                    // Et une fois sur quatre, on l'attend sans armes : le village est perdu.
                    if g % 8 >= 6 { for q in b.bande.clone().into_iter().chain([moi]) { b.w.personnes[q].traits.armes = 1; if let Some(c) = b.corps.iter_mut().find(|c| c.qui == q) { (c.arme, c.harnois) = (Arme::Poings, Harnois::plein(Armure::Rien)); } } }
                    b.w.lieux[l].colere = 150;
                    let (date, e) = (b.w.date, b.w.evts.len() - 1);
                    // Parfois ils ont déjà grondé, et c'est pour le mois qui vient.
                    if g % 8 == 3 { let t = b.w.lieux[l].tenure.as_mut().unwrap(); (t.menace, t.emeute) = (Some((date + 1, e)), true); }
                    // Six d'entre eux ont du cran, et de quoi nous en vouloir.
                    for q in b.w.par_lieu[l].clone().into_iter().filter(|q| *q != moi && !b.bande.contains(q) && (18..60).contains(&b.w.age(*q)) && b.w.personnes[*q].maison.is_none()).take(6).collect::<Vec<_>>() {
                        b.w.personnes[q].traits.courage = 80;
                        b.w.personnes[q].souvenirs.push(Souvenir { cible: moi, poids: -60, evt: e, date, herite_de: None, motif: "un village pris".into() });
                    }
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
    });
    let mut s = [0; 16];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..16 { s[i] += n[i]; } }
    eprintln!("perdu, tenu, assauts, reçu, acheté, pris, raison, poire, grondements, émeutes, impôts changés, marches, impôts touchés, sentences, gardes, mort : {s:?}");
    for k in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14] { assert!(s[k] > 0, "rien pour la colonne {k}"); }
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
    let fils = ensemble(1..=42, |g| {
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
            // Une fois sur deux, quelqu'un rentre tard et passe au mauvais moment.
            if g % 2 == 0 { if let Some(&k) = v.iter().find(|&&k| b.plan.batiments[k].usage == Usage::Logis && b.corps.iter().any(|c| c.dedans == Some(k))) {
                b.ordonner(Ordre::Entrer(k));
                for _ in 0..1000 { if b.comptoir.is_some() { break; } b.tic(); }
                let p = b.plan.batiments[k].porte;
                for c in b.corps.iter_mut().filter(|c| c.qui != moi && c.dedans.is_some_and(|d| d != k)).take(4) { (c.x, c.y, c.dedans, c.fait) = (p.0 * CASE + 50, p.1 * CASE + 50, None, Fait::Flane); }
            } }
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
            let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap();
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
    });
    let mut s = [0; 13];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..13 { s[i] += n[i]; } }
    eprintln!("torche, tête, seaux, entré, rendu, gardé, chaîne, d'un toit à l'autre, consumé, éteint, tiré des flammes, notre maison, relevée : {s:?}");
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
    let fils = ensemble(1..=24, |g| {
        let mut w = monde(g, 60);
        w.avancer(4);
        let commun = |q: Pid| w.adulte(q) && w.personnes[q].maison.is_none() && w.personnes[q].metier != Metier::Pretre;
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.pretre_de(l).is_some(), w.par_lieu[l].iter().filter(|&&q| commun(q)).count(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        let (moi, m, mut n) = (b.moi, b.w.lieux[l].proprietaire, [0i64; 11]);
        let r = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap();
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
    });
    let mut s = [0; 11];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..11 { s[i] += n[i]; } }
    eprintln!("asile, au seuil, gracié, prié, torches, juré, livré, cru, prêché, converti, renié : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On paie pour son nom, on l'entend au fond d'une taverne, et ce n'est pas comme cela que c'est arrivé.
#[test]
fn on_entend_chanter_son_nom() {
    let fils = ensemble(1..=16, |g| {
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
                Some(c) => { let x = c.choix.iter().position(|x| x.mots.contains(mot) && x.prix <= b.w.personnes[moi].or()); b.ordonner(x.map_or(Ordre::Arreter, Ordre::Choisir)); if x.is_some() { return true; } }
                None if b.menace().is_some() => b.ordonner(Ordre::Payer),
                None => b.ordonner(geste),
            } }
            b.tic();
        } false };
        while b.heure().0 != 8 { b.tic(); }
        let avant = b.w.personnes[chanteur].or();
        if faire(&mut b, Ordre::Parler(chanteur), "qu'on chante ton nom") {
            n[0] = 1;
            let c = b.w.chansons.last().unwrap();
            assert!(c.sur == moi && c.client == Some(moi) && c.ton == Ton::Gloire && c.connue == [l] && b.w.personnes[chanteur].or() > avant, "graine {g}");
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
    });
    let mut s = [0; 6];
    for (g, n) in fils.into_iter().enumerate() { eprintln!("graine {} : {n:?}", g + 1); for i in 0..6 { s[i] += n[i]; } }
    eprintln!("payée, entendue, contre quelqu'un, il l'apprend, partie ailleurs, on nous en parle : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un enfant se montre, s'oublie, se perd et se ramène. Celui qui nous suit est celui qu'on a élevé.
#[test]
fn on_eleve_ses_enfants() {
    let fils = ensemble(1..=16u64, |g| {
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
                    // Entre-temps, ils ont pu faire la paix.
                    if hait && b.w.opinion(aine, moi) > -60 { continue; }
                    b.ordonner(Ordre::Renaitre);
                    if hait { assert!(b.moi == aine && b.journal.iter().any(|j| j.1.contains("Qu'on la jette")), "graine {g}"); n[7] = 1; continue; }
                    assert_eq!(b.moi, autre, "graine {g}");
                    n[8] = 1;
                    // L'aîné avait compté sur la moitié.
                    let date = b.w.date;
                    b.w.personnes[aine].souvenirs.push(Souvenir { cible: autre, poids: -62, evt: 0, date, herite_de: None, motif: "ce qu'on avait laissé pour deux".into() });
                    let or = b.w.personnes[aine].or();
                    while b.heure().0 != 9 { b.tic(); }
                    if faire(&mut b, aine, "ouvrir ta bourse") {
                        assert!(b.w.personnes[aine].or() > or || b.w.personnes[b.moi].or() == 0, "graine {g}");
                        assert!(!b.w.personnes[aine].souvenirs.iter().any(|s| s.motif == "ce qu'on avait laissé pour deux"), "graine {g}");
                        n[9] = 1;
                    }
                }
            }
        }
        n
    });
    let mut s = [0; 10];
    for n in fils { for k in 0..10 { s[k] += n[k]; } }
    eprintln!("leçon, bâton, veillée, champs, promesse, ramené, sac fait, clé jetée, préféré, partage : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un village, soixante pièces, un drap peint : on fonde sa maison, on signe, on se bat, on dote les siens, on s'assoit sur le trône, et quelqu'un prend la suite.
#[test]
fn on_fonde_sa_maison() {
    const T: [&str; 16] = ["fondée", "impôt", "coffre", "guerre déclarée", "bataille", "paix", "lames", "pacte signé", "pacte refusé", "appel tenu", "appel ignoré", "terre donnée", "règne", "mariage", "héritier", "visite pour un pacte"];
    let fils = ensemble(1..=24u64, |g| {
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
            assert!(m >= nb && b.w.maisons[m].or() >= 60 && b.w.lieux[l].proprietaire == m && b.w.lieux[l].tenure.is_none() && b.w.active(avant), "graine {g}");
            n[0] += 1;
            for _ in 0..JOUR { b.tic(); }
            let max = b.w.personnes[moi].or();
            b.w.payer(Bourse::Personne(moi), Bourse::Maison(m), max - 30);
            match mode {
                0 => {
                    n[1] += (manoir(&mut b, &["presser tes villages"]) && b.w.maisons[m].taux == Some(30)) as u32;
                    let or = b.w.maisons[m].or();
                    n[2] += (manoir(&mut b, &["ouvrir le coffre", "prendre 20"]) && b.w.maisons[m].or() == or - 20) as u32;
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
                        let avant = b.w.guerres[x].score;
                        for t in 0..JOUR { if b.forces().is_none() || !b.w.vivant(moi) { break; } if t % 40 == 0 && !b.a_terre(moi) { let c = b.corps_de(moi).unwrap().clone(); if let Some(q) = b.corps.iter().filter(|k| b.camp_adverse(k.qui) == Some(true) && k.sante.sonne == 0).min_by_key(|k| ((k.x - c.x).pow(2) + (k.y - c.y).pow(2), k.qui)).map(|k| k.qui) { b.ordonner(Ordre::Attaquer(q)); } } b.tic(); }
                        assert!(b.w.guerres[x].score != avant || b.w.guerres[x].finie || b.forces().is_some() || !b.w.vivant(moi), "graine {g} : une bataille pour rien");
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
                    b.w.guerres.push(Guerre { forces: (10, 10), nom: "guerre d'essai".into(), attaque: vec![avant], defense: vec![o], enjeu: Enjeu::Terre(b.w.maisons[o].siege), debut: b.w.date, evt, score: 0, batailles: vec![], traitres: vec![], finie: false });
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
                    // Un refus n'est pas la fin : on redemande, un autre jour.
                    for _ in 0..8 { if b.w.personnes[c].conjoint.is_some() || !b.w.vivant(moi) || !b.w.vivant(c) { break; } manoir(&mut b, &["chercher un parti"]); if b.w.personnes[c].conjoint.is_none() { for _ in 0..JOUR { b.tic(); } } }
                    n[13] += b.w.personnes[c].conjoint.is_some() as u32;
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
    });
    let mut s = [0; 16];
    for n in fils { for i in 0..16 { s[i] += n[i]; } }
    eprintln!("{:?}", T.iter().zip(s).collect::<Vec<_>>());
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On se donne un but, on le tient ou on y renonce ; mort trop tôt, celui dont on prend la suite peut le reprendre. Personne ne le fait à notre place.
#[test]
fn on_jure_et_on_tient() {
    let w = monde(4, 40);
    let l = peuple(&w);
    let mut b = Bulle::new(w, l);
    let moi = b.moi;
    let choix = |b: &mut Bulle, mot: &str| { b.ordonner(Ordre::Jurer); let n = b.comptoir.as_ref().and_then(|c| c.choix.iter().position(|x| x.mots.contains(mot))); if let Some(n) = n { b.ordonner(Ordre::Choisir(n)); } n.is_some() };
    assert!(b.w.jure_de(moi).is_none() && choix(&mut b, "pièces de côté"));
    let evt = b.w.jure_de(moi).unwrap().evt;
    assert!(b.promesses().iter().any(|t| t.starts_with("Tu as juré de mettre 60 pièces")), "{:?}", b.promesses());
    // Un seul à la fois.
    assert!(!choix(&mut b, "voir tous") && b.w.jure_de(moi).is_some());
    enrichir(&mut b.w, moi, 80);
    for _ in 0..JOUR / 12 { b.tic(); }
    let tenu = b.w.evts.iter().rfind(|e| e.titre.contains("a tenu parole") && e.acteurs[0].1 == moi).expect("serment tenu");
    assert!(tenu.causes.contains(&evt) && b.w.jure_de(moi).is_none() && b.promesses().iter().all(|t| !t.contains("juré")));
    assert!(choix(&mut b, "voir tous") && choix(&mut b, "renoncer") && b.w.jure_de(moi).is_none());
    assert_eq!(b.w.personnes[moi].actes.iter().map(|a| a.0).collect::<Vec<_>>(), [Renom::Juste, Renom::Parjure]);

    // Des mois passent : la chronique laisse son serment tranquille. Puis la mort, et un autre qui peut le reprendre.
    assert!(choix(&mut b, "voir tous"));
    b.w.avancer(200);
    if b.w.vivant(moi) { assert!(b.w.jure_de(moi).is_some()); let t = b.w.vivants.iter().copied().find(|&q| q != moi && b.w.adulte(q)).unwrap(); b.w.tuer_sans_temoin(t, moi); }
    b.ordonner(Ordre::Renaitre);
    assert!(b.moi != moi && b.w.jure_de(b.moi).is_none());
    b.tic();
    assert!(choix(&mut b, "reprendre ce qu'avait juré"), "{:?}", b.comptoir);
    assert!(b.w.jure_de(moi).is_none() && b.w.jure_de(b.moi).is_some_and(|j| j.quoi == Envie::Pays));
}
