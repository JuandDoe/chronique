//! Un essai par règle qui rend le monde organique : chacun pose sa scène, puis regarde ce que la règle en fait.
//!
//! Repères : `scene()` donne un monde de douze ans et un village ordinaire, `quitte()` quelqu'un du commun que rien ne retient. Les règles elles-mêmes sont dans `temps.rs`, `routes.rs`, `prix.rs`, `obeissance.rs`, `droit.rs`, `envie.rs` et `coupable.rs`.

use super::*;
use std::collections::BTreeSet;

/// Un monde de douze ans, et son village le plus peuplé qui n'est le siège de personne.
fn scene() -> (Monde, Lid) {
    let mut w = creer(Config { graine: 4, annees: 60, population: 600 });
    w.avancer(12 * 12);
    let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none() && w.maisons.iter().all(|m| m.siege != l) && w.lieux[l].tenure.is_none()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap();
    for x in 0..w.lieux.len() { w.lieux[x].malheur = None; }
    (w, l)
}
/// Des adultes de l, du commun, libres de leurs gestes.
fn commun(w: &Monde, l: Lid) -> Vec<Pid> { w.par_lieu[l].iter().copied().filter(|&p| w.adulte(p) && w.disponible(p) && w.personnes[p].maison.is_none() && w.age(p) < 60).collect() }
fn rien(w: &mut Monde, l: Lid) -> Eid { w.evt(Genre::Foire, l, 20, "Un jour de foule".into(), String::new(), &[], &[]) }

#[test]
fn un_mort_au_loin_ne_change_pas_le_reste() {
    let traces = |w: &Monde, depuis: Date| -> BTreeSet<(Date, u8, Lid, u64)> {
        w.evts.iter().filter(|e| e.date > depuis).map(|e| (e.date, e.genre as u8, e.lieu, e.acteurs.first().map_or(0, |a| w.personnes[a.1].sceau))).collect()
    };
    let (mut a, l) = scene();
    let mut b = a.clone();
    // Quelqu'un que presque personne ne connaissait.
    let p = commun(&b, l).into_iter().min_by_key(|&p| (b.parente(p).len() + 3 * b.personnes[p].liens.len(), p)).unwrap();
    let e = b.evts.len() - 1;
    b.mourir(p, "essai".into(), e);
    let depuis = a.date;
    a.avancer(12);
    b.avancer(12);
    let (x, y) = (traces(&a, depuis), traces(&b, depuis));
    let communs = x.intersection(&y).count() * 100 / x.union(&y).count();
    assert!(communs >= 50, "{communs} % de l'année est restée la même");
}

#[test]
fn le_temps_se_depense_et_revient() {
    let (mut w, l) = scene();
    let p = commun(&w, l)[0];
    w.personnes[p].pris = 0;
    assert!(w.a_le_temps(p));
    w.evt(Genre::Meurtre, l, 20, "Essai".into(), String::new(), &[(Role::Acteur, p)], &[]);
    assert!(w.personnes[p].pris > 0, "rien n'est gratuit");
    w.prendre(p, 60);
    assert!(!w.a_le_temps(p), "on finit d'abord ce qu'on a commencé");
    for _ in 0..12 { w.compter_le_temps(); }
    assert!(w.a_le_temps(p));
}

#[test]
fn les_bras_pris_ailleurs_manquent_a_la_moisson() {
    let (mut w, l) = scene();
    for p in commun(&w, l) { w.personnes[p].pris = 0; w.personnes[p].dehors = 0; }
    let avant = w.bras_de_la_moisson(l).0;
    for p in commun(&w, l) { w.personnes[p].dehors = w.date + 3; }
    assert!(w.bras_de_la_moisson(l).0 + 20 < avant, "le blé se rentre tout seul");
}

#[test]
fn qui_part_laisse_les_cles_et_ne_les_retrouve_pas_toujours() {
    let (mut w, _) = scene();
    let m = (0..w.maisons.len()).find(|&m| w.active(m) && w.maisons[m].cles.is_none() && w.maisons[m].chef.is_some_and(|c| w.adulte(c) && w.disponible(c) && w.qui_garde(m, c).is_some_and(|g| w.personnes[g].famille == w.maisons[m].famille))).unwrap();
    let c = w.maisons[m].chef.unwrap();
    w.personnes[c].dehors = w.date + 8;
    w.vie_des_cles();
    let (g, _) = w.maisons[m].cles.expect("personne ne tient la maison");
    // Huit mois plus tard, il rentre : l'un rend tout, l'autre s'y est fait.
    let retour = |ambition: i32, honneur: i32| (0..24).filter(|k| {
        let mut w = w.clone();
        w.date += 8 + k;
        (w.personnes[g].traits.ambition, w.personnes[g].traits.honneur) = (ambition, honneur);
        w.vie_des_cles();
        assert!(w.maisons[m].cles.is_none());
        w.maisons[m].chef == Some(g)
    }).count();
    assert_eq!(retour(10, 95), 0);
    assert!(retour(95, 5) > 3);
}

#[test]
fn une_nouvelle_ne_marche_pas_seule() {
    let (mut w, l) = scene();
    let e = w.evt(Genre::Feu, l, 95, "Tout a brûlé".into(), String::new(), &[], &[]);
    let (v, p) = (w.lieux[l].voisins.iter().copied().filter(|&v| w.lieux[v].hameau.is_none()).max_by_key(|&v| (w.par_lieu[v].len(), v)).unwrap(), commun(&w, l)[0]);
    for _ in 0..12 { w.date += 1; w.repandre_les_nouvelles(&[]); }
    assert!((0..w.lieux.len()).all(|x| x == l || !w.sait_on(x, e)), "su sans que personne ait marché");
    let t = Trajet { qui: p, de: l, a: v, retour: true };
    for _ in 0..12 { w.date += 1; w.repandre_les_nouvelles(&[t, t, t]); }
    assert!(w.sait_on(v, e));
}

#[test]
fn un_chef_mort_au_loin_n_a_pas_d_heritier_le_jour_meme() {
    let (mut w, _) = scene();
    // Un bout du pays où il n'y a personne des siens.
    let (m, c, la) = (0..w.maisons.len()).filter(|&m| w.active(m)).filter_map(|m| {
        let c = w.maisons[m].chef.filter(|&c| w.adulte(c) && w.qui_garde(m, c).is_some())?;
        let la = (0..w.lieux.len()).find(|&x| w.lieux[x].hameau.is_none() && w.etapes(x, w.maisons[m].siege) >= 3 && w.par_lieu[x].iter().all(|&p| w.personnes[p].maison != Some(m)))?;
        Some((m, c, la))
    }).next().unwrap();
    w.placer(c, la);
    let cause = rien(&mut w, la);
    w.mourir(c, "essai".into(), cause);
    let e = w.personnes[c].evt_mort.unwrap();
    assert!(!w.maison_prevenue(m, e), "on l'a su sans que personne ne vienne le dire");
    assert!(w.maisons[m].regent.is_some(), "quelqu'un tient la maison en attendant");
    w.date += 12;
    assert!(w.maison_prevenue(m, e), "on finit par le savoir");
}

#[test]
fn le_prix_suit_ce_qu_on_accepte() {
    let (mut w, l) = scene();
    let v = commun(&w, l);
    let (p, vendeur) = (v[0], Bourse::Personne(v[1]));
    let poser = |w: &mut Monde, n: i64| {
        for x in [p, v[1]] { let or = w.personnes[x].or(); w.payer(Bourse::Personne(x), Bourse::Lieu(l), or); }
        // Un vendeur qui a de quoi attendre : à sec, il brade.
        // Ce qui manque au village vient des coffres des maisons.
        for m in 0..w.maisons.len() { let or = w.maisons[m].or(); w.payer(Bourse::Maison(m), Bourse::Lieu(l), or); }
        assert_eq!(w.payer(Bourse::Lieu(l), Bourse::Personne(p), n) + w.payer(Bourse::Lieu(l), vendeur, 20), n + 20);
    };
    let depart = w.prix(l, Bien::Champ);
    poser(&mut w, 1);
    for _ in 0..10 { assert!(w.marchander(l, Bien::Champ, p, vendeur).is_none()); }
    let bas = w.prix(l, Bien::Champ);
    assert!(bas < depart, "personne n'en veut, et le prix tient : {bas}");
    let total = w.or_total();
    w.retenir_le_prix(l, Bien::Champ, depart);
    for _ in 0..60 { poser(&mut w, 200); w.marchander(l, Bien::Champ, p, vendeur); }
    assert!(w.prix(l, Bien::Champ) > depart, "tout le monde en veut, et le prix ne bouge pas");
    assert_eq!(w.or_total(), total);
}

/// Chacun attend qu'il y en ait assez d'autres debout. Le même village, moins celui qui commence, ne bouge pas.
#[test]
fn une_revolte_tient_a_celui_qui_commence() {
    let (mut w, l) = scene();
    let d = w.decideur(w.lieux[l].proprietaire).unwrap();
    w.lieux[l].colere = 90;
    let gens: Vec<Pid> = w.par_lieu[l].iter().copied().filter(|&p| w.personnes[p].maison.is_none() && w.disponible(p) && !w.est_garde(p)).collect();
    assert!(gens.len() > 8);
    // Le premier n'a besoin de personne, le deuxième d'un seul, et ainsi de suite.
    // En changeant quelqu'un, on change un peu ce qu'on pense de lui : on s'y reprend à trois fois.
    for (k, &p) in gens.iter().enumerate().cycle().take(3 * gens.len()) {
        let besoin = if k == 0 { 0 } else { ((k * 100 / gens.len()) as i32).clamp(1, 80) };
        w.personnes[p].traits.courage = 50 + 2 * (85 - besoin - 60 - (-w.opinion(p, d) / 2).clamp(-15, 35));
    }
    let debout = w.qui_bougerait(l, d);
    assert_eq!((debout[0], debout.len()), (gens[0], gens.len()), "tout le village suit");
    w.personnes[gens[0]].traits.courage = -200;
    assert!(w.qui_bougerait(l, d).is_empty(), "personne ne veut être le premier");
    // Et rien ne le laissait deviner : la colère, elle, n'a pas bougé.
    assert_eq!(w.lieux[l].colere, 90);
}

#[test]
fn une_maison_battue_se_fait_moins_obeir() {
    let (mut w, l) = scene();
    let m = w.lieux[l].proprietaire;
    // Pour l'instant, tout le monde paie.
    for x in &mut w.lieux { x.refus = None; }
    w.maisons[m].prestige = 0;
    let avant = w.tenue(l);
    w.impressionner(m, -30);
    assert!(w.tenue(l) < avant);
    let voisin = w.villages_de(m).into_iter().find(|&x| x != l && w.maisons[m].siege != x);
    if let Some(x) = voisin {
        let avant = w.tenue(l);
        let e = rien(&mut w, x);
        w.lieux[x].refus = Some((w.date, e));
        assert!(w.tenue(l) < avant, "l'exemple d'à côté compte");
    }
}

#[test]
fn un_droit_meurt_avec_son_dernier_temoin() {
    let (mut w, l) = scene();
    let v = commun(&w, l);
    let (qui, autre, vieux) = (v[0], v[1], v[2]);
    let evt = rien(&mut w, l);
    let droit = |temoins: Vec<Pid>, ecrit: bool| Droit { lieu: l, quoi: Disputable::Champ, qui, contre: Some(autre), evt, temoins, ecrit, dernier: None };
    let x = Litige { lieu: l, entre: (autre, qui), quoi: "un champ", droit: false, evt, depuis: w.date, sur: Some(evt) };
    w.droits = vec![droit(vec![vieux], false)];
    assert_eq!(w.ce_qu_on_dit(&x), Some(false), "le vieux a vu : ce n'est pas à celui qui réclame");
    w.mourir(vieux, "essai".into(), evt);
    assert_eq!(w.ce_qu_on_dit(&x), None, "plus personne ne sait");
    w.droits = vec![droit(vec![], true)];
    assert_eq!(w.ce_qu_on_dit(&x), Some(false), "la feuille s'en souvient");
    w.bruler_le_coffre(l, autre, evt);
    assert_eq!(w.ce_qu_on_dit(&x), None, "la feuille a brûlé");
    // Et le juge donne le champ à l'autre : il est à lui, puisqu'on l'a dit devant tout le monde.
    (w.personnes[qui].terres, w.personnes[autre].terres) = (1, 0);
    w.appliquer(&x, Some(true), evt);
    assert_eq!((w.personnes[qui].terres, w.personnes[autre].terres), (0, 1));
}

#[test]
fn deux_qui_veulent_la_meme_chose_se_brouillent() {
    let (mut w, l) = scene();
    let v = commun(&w, l);
    // Deux inconnus l'un pour l'autre, que l'on fait amis.
    let (a, b) = v.iter().flat_map(|&a| v.iter().map(move |&b| (a, b))).find(|&(a, b)| a < b && w.peuvent_se_lier(a, b, false) && w.peuvent_se_lier(a, b, true)).unwrap();
    let e = rien(&mut w, l);
    w.lier(a, b, true, e);
    let c = v.iter().copied().find(|&c| c != a && c != b).unwrap();
    (w.personnes[a].amour, w.personnes[b].amour) = (Some(c), Some(c));
    assert_eq!(w.convoitise(a, b).unwrap().0, "envie_coeur");
    assert!(w.se_disputer_la_place(a, b));
    assert!(w.lien_avec(a, b).is_some_and(|k| !k.ami), "encore amis");
    assert!(w.evts.last().unwrap().causes.contains(&e), "on sait quelle amitié s'est perdue");
}

/// Celui qui parle fort montre celui qu'il n'aimait déjà pas ; à qui n'en veut à personne, le malheur suffit rarement.
#[test]
fn un_malheur_cherche_son_coupable() {
    let (mut w, l) = scene();
    let v = commun(&w, l);
    let k = v[0];
    let x = v.iter().copied().find(|&x| x != k && w.proche(k, x) == 0 && w.personnes[x].metier == Metier::Paysan).unwrap();
    let t = &mut w.personnes[k].traits;
    (t.courage, t.piete, t.compassion) = (150, 150, 0);
    let doigts = |w: &Monde| (0..30).filter(|m| {
        let mut w = w.clone();
        w.date += m;
        let e = w.evt(Genre::Famine, l, 40, format!("Famine {}", al(l)), String::new(), &[], &[]);
        w.chercher_les_coupables(e);
        let Some(d) = w.evts[e + 1..].iter().find(|d| d.titre.ends_with("du doigt")) else { return false };
        assert_eq!(d.causes, [e], "on sait de quel malheur il s'agit");
        assert!(w.personnes[d.acteurs[1].1].souvenirs.iter().any(|s| s.cible == k && s.poids < 0 && w.evts[s.evt].titre == d.titre), "l'accusé n'oublie pas");
        d.acteurs[1].1 == x
    }).count();
    let avant = doigts(&w);
    let e = rien(&mut w, l);
    w.retenir(k, x, -95, e, "une vieille histoire".into());
    let apres = doigts(&w);
    assert!(apres >= avant + 5, "{avant} fois sur 30, puis {apres}");
}
