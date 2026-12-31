//! Les lois de la bulle : un lieu vu de près reste fidèle à la chronique, et se rejoue à l'identique.
//!
//! Un fichier par thème, un seul programme : ils partagent leurs mondes. `monde()` n'en joue un qu'une fois, et le recopie.
#![allow(clippy::possible_missing_else)] // Le style compact enchaîne les gardes sur une même ligne.
#![allow(clippy::disallowed_types)] // L'ordre n'y compte pas : on n'y fait que comparer.

#[path = "../commun/mod.rs"]
mod commun;
mod chemins;
mod combats;
mod foyers;
mod metiers;
mod ombres;
mod parties;
mod sessions;
mod temoin;

use commun::{ailleurs, ensemble};
use chronique::{bulle::{affaires::*, besoins::*, combat::*, defaites::*, partie::*, plan::*, *}, modele::*, sim, vivant::empreinte};
use std::{collections::HashMap, sync::{Arc, LazyLock, Mutex, OnceLock}};

/// Un monde de cet âge. Beaucoup d'essais partent du même : il n'est joué qu'une fois, puis recopié.
fn monde(graine: u64, annees: i32) -> Monde {
    type Mondes = HashMap<(u64, i32), Arc<OnceLock<Monde>>>;
    static MONDES: LazyLock<Mutex<Mondes>> = LazyLock::new(Default::default);
    let ici = MONDES.lock().unwrap().entry((graine, annees)).or_default().clone();
    ici.get_or_init(|| {
        let mut w = sim::creer(Config { graine: graine + ailleurs(), annees: 200, population: 500 });
        w.avancer(annees * 12);
        w
    }).clone()
}

fn peuple(w: &Monde) -> Lid { (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap() }

/// De l'or pour p, pris aux maisons, de la plus riche à la plus pauvre.
fn enrichir(w: &mut Monde, p: Pid, mut n: i64) {
    let mut v: Vec<Mid> = (0..w.maisons.len()).collect();
    v.sort_by_key(|&m| (-w.maisons[m].or(), m));
    for m in v { n -= w.payer(Bourse::Maison(m), Bourse::Personne(p), n); }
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

fn dossier(nom: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("chronique-{nom}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn jouer(b: &mut Bulle, tics: u64) { let mut cible = None; for t in 0..tics { if t % 100 == 0 { querelleur(b, &mut cible); } if t == tics / 2 { b.ordonner(Ordre::Attendre); } b.tic(); } }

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

/// Quelqu'un qui court les routes avec de l'or, et refuse de payer.
fn bravache(b: &mut Bulle) {
    let moi = b.moi;
    if !b.w.vivant(moi) { return b.ordonner(Ordre::Renaitre); }
    if captif(b) || b.a_terre(moi) || b.corps_de(moi).unwrap().en_combat() { return; }
    let riche = (0..b.w.maisons.len()).max_by_key(|&m| b.w.maisons[m].or()).unwrap();
    if b.w.personnes[moi].or() == 0 { b.w.payer(Bourse::Maison(riche), Bourse::Personne(moi), 5); }
    if let Some(q) = b.menace() { return b.ordonner(Ordre::Attaquer(q)); }
    let s = match b.route { Some((_, vers)) => vers, None => b.plan.sorties[(b.tic / 5000) as usize % b.plan.sorties.len()].0 };
    let c = b.plan.sorties.iter().find(|x| x.0 == s).unwrap().1;
    b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE));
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
        let or = b.w.personnes[moi].or();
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

/// Quelqu'un qui veut un toit, des champs, une famille, et qui a de quoi.
fn casanier(b: &mut Bulle, t: u64) {
    let moi = b.moi;
    if !b.w.vivant(moi) { return b.ordonner(Ordre::Renaitre); }
    if captif(b) || b.a_terre(moi) || b.corps_de(moi).unwrap().en_combat() || b.corps_de(moi).unwrap().occupe() { return; }
    if let Some(q) = b.menace() { return b.ordonner(Ordre::Attaquer(q)); }
    if b.route.is_some() { let c = b.plan.sorties[0].1; return b.ordonner(Ordre::Aller(c.0 * CASE, c.1 * CASE)); }
    let or = b.w.personnes[moi].or();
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

/// Quelqu'un qui a de l'or, une route sous les pieds, et une idée.
fn batisseur(b: &mut Bulle, t: u64) {
    let moi = b.moi;
    if !b.w.vivant(moi) { return b.ordonner(Ordre::Renaitre); }
    if captif(b) || b.a_terre(moi) || b.corps_de(moi).unwrap().en_combat() || b.corps_de(moi).unwrap().occupe() { return; }
    if let Some(q) = b.menace() { return b.ordonner(Ordre::Attaquer(q)); }
    let (or, h) = (b.w.personnes[moi].or(), b.heure().0);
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

/// De l'or pour quelqu'un, pris aux plus riches : il ne naît pas ici.
fn donner(w: &mut Monde, p: Pid, mut n: i64) {
    let mut v: Vec<Bourse> = (0..w.lieux.len()).map(Bourse::Lieu).chain((0..w.maisons.len()).map(Bourse::Maison)).chain(w.vivants.iter().filter(|&&q| q != p).map(|&q| Bourse::Personne(q))).collect();
    v.sort_by_key(|&b| std::cmp::Reverse(w.solde(b)));
    for b in v { n -= w.payer(b, Bourse::Personne(p), n); }
    assert!(n == 0, "tout le royaume n'y suffit pas");
}

/// De quoi bâtir, pris aux villages car l'or ne naît pas ici, et de quoi le défendre.
fn doter(b: &mut Bulle) {
    let moi = b.moi;
    for l in 0..b.w.lieux.len() { let n = b.w.lieux[l].or() / 3; b.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), n); }
    b.w.personnes[moi].traits.armes = 95;
    let c = b.corps.iter_mut().find(|c| c.qui == moi).unwrap();
    (c.arme, c.harnois) = (Arme::Epee, Harnois::plein(Armure::Mailles));
}
