//! Mille ans joués sans personne, pour savoir si le monde tient debout quand on ne le regarde pas.
//!
//! `cargo run --release --example sante` ; `-- 4 300` pour quatre mondes de trois cents ans.
//! Un métier qui disparaît, un nom qui prend toute la place, des phrases qu'on a déjà lues : cela ne se voit pas en un siècle, et aucun essai ne le dirait.
//!
//! `-- verifier` échoue si une mesure sort de ce qu'elle doit `tenir`. `viser` dit où l'on voudrait l'amener : tant qu'on n'y est pas, la ligne est marquée.
//! Mêmes graines, mêmes chiffres. `-- neuves` prend celles de cette version, qu'on n'a jamais vues : un écart y avertit, sans rien refuser.
//! `./verifier` lance les deux.

#[path = "commun/graines.rs"]
mod graines;
use chronique::{bulle::{plan::*, *}, modele::*, sim, textes::dementi};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};

/// Ce qu'une mesure doit rester, et ce qu'on voudrait qu'elle soit. Resserrer `tenir` à chaque progrès ; l'élargir se décide, et se dit dans les notes de version.
struct Mesure { quoi: &'static str, tenir: (f64, f64), viser: (f64, f64) }
const fn m(quoi: &'static str, tenir: (f64, f64), viser: (f64, f64)) -> Mesure { Mesure { quoi, tenir, viser } }
const SANS_FIN: f64 = f64::INFINITY;
const MESURES: [Mesure; 37] = [
    m("paysans, au plus bas (% des adultes)", (28.0, 100.0), (30.0, 80.0)),
    m("prêtres, au plus haut (%)", (0.0, 20.0), (2.0, 15.0)),
    m("nobles, au plus haut (%)", (0.0, 38.0), (5.0, 30.0)),
    m("le métier le plus rare, en moyenne (%)", (2.0, 100.0), (1.0, 100.0)),
    m("noms de famille portés, au plus bas", (40.0, SANS_FIN), (40.0, SANS_FIN)),
    m("le nom le plus porté, au plus haut (% des vivants)", (0.0, 12.0), (0.0, 20.0)),
    m("ceux qui ont un homonyme, au plus haut (%)", (0.0, 5.0), (0.0, 15.0)),
    m("population, de la plus basse à la plus haute (% de la moyenne)", (35.0, 100.0), (35.0, 100.0)),
    m("morts dans l'année d'une famine (fois l'ordinaire)", (1.4, 5.0), (1.5, 5.0)),
    m("naissances dans l'année d'une famine (fois l'ordinaire)", (0.2, 0.9), (0.2, 0.8)),
    m("morts entre 12 et 59 ans sans la moindre raison (%)", (0.0, 40.0), (0.0, 35.0)),
    m("or d'un adulte du commun, en médiane", (1.0, 100.0), (4.0, 40.0)),
    m("or que plus personne ne touche (%)", (0.0, 10.0), (0.0, 15.0)),
    m("adultes qui ont agi en cinq ans, noces à part (%)", (45.0, 100.0), (45.0, 100.0)),
    m("buts suivis d'un geste en cinq ans (% des adultes)", (32.0, 100.0), (40.0, 100.0)),
    m("adultes qui ont juré quelque chose (%)", (5.0, 40.0), (8.0, 30.0)),
    m("passé quarante ans, ceux que la vie a changés (%)", (50.0, 90.0), (40.0, 85.0)),
    m("gens du commun qui ont un ami (%)", (28.0, 92.0), (30.0, 90.0)),
    m("conjoints : l'écart entre un couple tiède et un couple uni (opinion)", (18.0, 200.0), (25.0, 200.0)),
    m("amours qui ont une cause (%)", (75.0, 100.0), (60.0, 100.0)),
    m("événements sans cause ni suite (%)", (0.0, 18.0), (0.0, 15.0)),
    m("causes qui passent d'un domaine à l'autre (%)", (52.0, 100.0), (65.0, 100.0)),
    m("récits jamais lus, en l'an 50 (%)", (42.0, 100.0), (30.0, 100.0)),
    m("récits jamais lus, après un siècle (%)", (33.0, 100.0), (20.0, 100.0)),
    m("récits jamais lus, à la fin (%)", (13.0, 100.0), (8.0, 100.0)),
    m("récits que la saison ou le lieu dément (%)", (0.0, 0.02), (0.0, 0.02)),
    m("d'un siècle à l'autre, ce qui change (%)", (22.0, 200.0), (35.0, 200.0)),
    m("sortes d'histoires qui s'éteignent", (0.0, 4.0), (0.0, 1.0)),
    m("gens suivis dans le village médian", (24.0, 200.0), (30.0, 200.0)),
    m("de jour, gens dehors à moins d'un écran", (4.0, 200.0), (8.0, 200.0)),
    m("dehors, deux qui s'aiment sont côte à côte (fois deux voisins quelconques)", (1.6, 200.0), (3.0, 200.0)),
    m("phrases qu'on surprend en une journée près du puits", (6.0, SANS_FIN), (12.0, SANS_FIN)),
    m("jours où cinq personnes se retrouvent pour la même chose (%)", (30.0, 95.0), (30.0, 85.0)),
    m("ce qui distingue deux villages, vus d'en haut (%)", (38.0, SANS_FIN), (35.0, SANS_FIN)),
    m("mois avant que la moitié des villages sachent ce qui s'est passé", (3.0, 9.0), (3.0, 12.0)),
    m("nouvelles qui arrivent déformées (%)", (15.0, 40.0), (10.0, 35.0)),
    m("ce qu'une nouvelle venue d'ailleurs a fait faire (par siècle)", (25.0, 200.0), (20.0, SANS_FIN)),
];

/// Combien d'années entre deux relevés.
const PAS: i32 = 25;
const METIERS: [(Metier, &str); 6] = [(Metier::Paysan, "paysans"), (Metier::Artisan, "artisans"), (Metier::Marchand, "marchands"), (Metier::Pretre, "prêtres"), (Metier::Noble, "nobles"), (Metier::Chevalier, "chevaliers")];

/// Ce qu'on a vu d'un monde : une ligne par relevé, puis ce qui se lit une fois l'histoire finie.
#[derive(Default)]
struct Releve {
    metiers: Vec<[f64; 6]>, noms: Vec<f64>, premier: Vec<f64>, homonymes: Vec<f64>, foule: Vec<f64>, bourse: Vec<f64>, endormi: Vec<f64>, actifs: Vec<f64>, gestes: Vec<f64>, jures: Vec<f64>, changes: Vec<f64>, amis: Vec<f64>, couples: Vec<f64>, village: Vec<f64>,
    famine: [(f64, f64); 2], sans_raison: f64, amours: f64, isoles: f64, croises: f64, neufs: Vec<f64>, dementis: f64, siecles: f64, eteints: Vec<String>, rue: [f64; 4], traits: f64, delais: Vec<f64>, deformees: Vec<f64>, echos: f64,
}

fn part(n: usize, sur: usize) -> f64 { 100.0 * n as f64 / sur.max(1) as f64 }
fn rang(mut v: Vec<f64>, sur_cent: usize) -> f64 { v.sort_by(f64::total_cmp); v.get((v.len() * sur_cent / 100).min(v.len().saturating_sub(1))).copied().unwrap_or(0.0) }
fn moyenne(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len().max(1) as f64 }
fn bas(v: impl Iterator<Item = f64>) -> f64 { v.fold(SANS_FIN, f64::min) }
fn haut(v: impl Iterator<Item = f64>) -> f64 { v.fold(0.0, f64::max) }

/// Le récit, sans les noms ni les nombres : deux noces racontées pareil n'en font qu'un.
fn squelette(t: &str) -> String {
    let (mut s, mut dans) = (String::new(), false);
    for c in t.chars() {
        match c { '{' => { dans = true; s.push('@'); } '}' => dans = false, _ if dans => {} '0'..='9' => if !s.ends_with('#') { s.push('#') }, _ => s.push(c) }
    }
    s
}

fn noter(w: &Monde, r: &mut Releve) {
    let adultes: Vec<Pid> = w.vivants.iter().copied().filter(|&p| w.adulte(p)).collect();
    let commun: Vec<Pid> = adultes.iter().copied().filter(|&p| w.personnes[p].maison.is_none()).collect();
    r.metiers.push(METIERS.map(|(m, _)| part(adultes.iter().filter(|&&p| w.personnes[p].metier == m).count(), adultes.len())));
    let (mut noms, mut entiers) = (BTreeMap::<Fid, usize>::new(), BTreeMap::<String, usize>::new());
    for &p in &w.vivants { *noms.entry(w.personnes[p].famille).or_default() += 1; *entiers.entry(w.nom(p)).or_default() += 1; }
    r.noms.push(noms.len() as f64);
    r.premier.push(part(noms.values().copied().max().unwrap_or(0), w.vivants.len()));
    r.homonymes.push(part(entiers.values().filter(|&&n| n > 1).sum(), w.vivants.len()));
    r.foule.push(w.vivants.len() as f64);
    r.bourse.push(rang(commun.iter().map(|&p| w.personnes[p].or() as f64).collect(), 50));
    let perdu = (0..w.lieux.len()).filter(|&l| w.par_lieu[l].is_empty()).map(|l| w.lieux[l].or()).sum::<i64>() + w.personnes.iter().filter(|q| q.mort.is_some()).map(|q| q.or() + q.cache()).sum::<i64>()
        + w.maisons.iter().filter(|m| m.eteinte.is_some()).map(|m| m.or()).sum::<i64>();
    r.endormi.push(100.0 * perdu as f64 / w.or_total().max(1) as f64);
    let agit = |p: Pid| w.personnes[p].evts.iter().rev().take_while(|&&e| w.date - w.evts[e].date < 60).any(|&e| !matches!(w.evts[e].genre, Genre::Naissance | Genre::Mariage | Genre::Fiancailles) && w.evts[e].acteurs.contains(&(Role::Acteur, p)));
    r.actifs.push(part(adultes.iter().filter(|&&p| agit(p)).count(), adultes.len()));
    let geste = |p: Pid| w.personnes[p].geste.is_some_and(|d| w.date - d < 60);
    r.gestes.push(part(adultes.iter().filter(|&&p| geste(p)).count(), adultes.len()));
    r.jures.push(part(adultes.iter().filter(|&&p| w.jure_de(p).is_some()).count(), adultes.len()));
    let murs: Vec<Pid> = adultes.iter().copied().filter(|&p| w.age(p) >= 40).collect();
    r.changes.push(part(murs.iter().filter(|&&p| Trempe::TOUTES.iter().any(|&t| w.change(p, t).0.abs() >= 10)).count(), murs.len()));
    r.amis.push(part(commun.iter().filter(|&&p| w.personnes[p].liens.iter().any(|k| k.ami && w.vivant(k.avec))).count(), commun.len()));
    let avis: Vec<f64> = commun.iter().filter_map(|&p| w.personnes[p].conjoint.map(|c| w.opinion(p, c) as f64)).collect();
    r.couples.push(rang(avis.clone(), 75) - rang(avis, 25));
    // Ce qui court depuis deux ans : qui le sait, depuis quand, et ce qu'il en reste.
    let villages = w.lieux.iter().filter(|x| x.hameau.is_none()).count();
    for n in w.nouvelles.iter().filter(|n| w.date - w.evts[n.evt].date >= 24) {
        let mut d: Vec<Date> = n.recues.iter().filter(|x| w.lieux[*x.0].hameau.is_none()).map(|x| x.1.date - w.evts[n.evt].date).collect();
        d.sort_unstable();
        r.delais.push(d.get(villages / 2 - 1).copied().unwrap_or(36) as f64);
        r.deformees.push(part(n.recues.values().filter(|x| x.fausse).count(), n.recues.len()));
    }
    r.village.push(rang((0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).map(|l| w.par_lieu[l].len() as f64).collect(), 50));
}

/// Morts et naissances dans un village l'année qui suit une famine, et ce qu'on en attendrait sans elle.
fn apres_famine(w: &Monde, genre: Genre) -> (f64, f64) {
    let mut par: Vec<Vec<Date>> = vec![vec![]; w.lieux.len()];
    for e in w.evts.iter().filter(|e| e.genre == genre) { par[e.lieu].push(e.date); }
    w.evts.iter().filter(|e| e.genre == Genre::Famine && e.titre.starts_with("Famine")).fold((0.0, 0.0), |(vu, attendu), e| {
        let (d, voisins) = (&par[e.lieu], |a: Date, b: Date| par[e.lieu].iter().filter(|&&x| (e.date + a..e.date + b).contains(&x)).count() as f64);
        // L'ordinaire : ce village-là, dix ans avant et dix ans après.
        if d.is_empty() { (vu, attendu) } else { (vu + voisins(0, 12), attendu + (voisins(-120, 0) + voisins(12, 132)) / 20.0) }
    })
}

fn relever(graine: u64, annees: i32) -> Releve {
    let (mut w, mut r) = (sim::creer(Config { graine, annees, population: 1000 }), Releve::default());
    for k in 1..=annees / PAS {
        w.avancer(PAS * 12);
        noter(&w, &mut r);
        if k * PAS == 50 { r.rue = rue(&w); r.traits = traits(&w); }
    }
    let exemple = |e: &Evenement| e.genre == Genre::Revolte && e.causes.iter().any(|&c| w.evts[c].genre == Genre::Revolte && w.evts[c].lieu != e.lieu);
    r.echos = 100.0 * (w.echos.len() + w.evts.iter().filter(|e| exemple(e)).count()) as f64 / annees as f64;
    r.famine = [apres_famine(&w, Genre::Mort), apres_famine(&w, Genre::Naissance)];
    let jeunes: Vec<&Evenement> = w.personnes.iter().filter_map(|q| Some((q.mort? - q.naissance, q.evt_mort?))).filter(|(a, _)| (144..720).contains(a)).map(|(_, e)| &w.evts[e]).collect();
    r.sans_raison = part(jeunes.iter().filter(|e| e.causes.is_empty()).count(), jeunes.len());
    let amours: Vec<&Evenement> = w.evts.iter().filter(|e| e.genre == Genre::Amour && e.titre.starts_with("L'amour")).collect();
    r.amours = part(amours.iter().filter(|e| !e.causes.is_empty()).count(), amours.len());
    let mut suite = vec![false; w.evts.len()];
    let (mut liens, mut croises) = (0, 0);
    for e in &w.evts { for &c in &e.causes { suite[c] = true; liens += 1; if w.evts[c].genre != e.genre { croises += 1; } } }
    r.isoles = part(w.evts.iter().enumerate().filter(|(i, e)| e.causes.is_empty() && !suite[*i]).count(), w.evts.len());
    r.croises = part(croises, liens);
    let (mut lus, mut par) = (BTreeSet::new(), vec![(0, 0); (annees / PAS) as usize + 1]);
    for e in &w.evts { let x = &mut par[(an(e.date) - AN_DEBUT) as usize / PAS as usize]; x.1 += 1; if lus.insert(squelette(&e.texte)) { x.0 += 1; } }
    r.neufs = par.iter().take((annees / PAS) as usize).map(|&(n, sur)| part(n, sur)).collect();
    r.dementis = part(w.evts.iter().filter(|e| {
        let mois = e.date.rem_euclid(12);
        dementi(&e.texte, mois, w.lieux[e.lieu].terrain == Terrain::Montagne || matches!(mois, 10 | 11 | 0..=5), w.port(e.lieu).is_some())
    }).count(), w.evts.len());
    // Un genre qui compte autant à chaque siècle n'a pas d'histoire.
    let n = (annees / 100) as usize;
    let mut genres = BTreeMap::<String, Vec<f64>>::new();
    for e in &w.evts { let k = (an(e.date) - AN_DEBUT) as usize / 100; if k < n { genres.entry(format!("{:?}", e.genre)).or_insert_with(|| vec![0.0; n])[k] += 1.0; } }
    let remous: Vec<f64> = genres.values().filter(|v| moyenne(&v[1..]) >= 8.0).map(|v| { let m = moyenne(&v[1..]); 100.0 * moyenne(&v[1..].iter().map(|x| (x - m).powi(2)).collect::<Vec<_>>()).sqrt() / m }).collect();
    r.siecles = moyenne(&remous);
    let tiers = (n / 3).max(1);
    r.eteints = genres.iter().filter(|(_, v)| v[..tiers].iter().sum::<f64>() >= 5.0 && v[n - tiers..].iter().sum::<f64>() == 0.0).map(|(g, _)| g.clone()).collect();
    r
}

/// Les toits, les champs, les arbres, ce qu'il y a du puits aux maisons et d'une maison à l'autre : de combien un village s'écarte-t-il des autres ?
fn traits(w: &Monde) -> f64 {
    let vus: Vec<[f64; 5]> = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).map(|l| {
        let p = Plan::new(w, l);
        let toits: Vec<Case> = p.batiments.iter().filter(|b| b.usage == Usage::Logis).map(|b| (b.zone.x + b.zone.l / 2, b.zone.y + b.zone.h / 2)).collect();
        let loin = |a: Case, b: Case| (carre(a, b) as f64).sqrt();
        let voisin = |a: Case| toits.iter().filter(|&&b| b != a).map(|&b| loin(a, b)).fold(f64::MAX, f64::min);
        [toits.len() as f64, p.champs.len() as f64, (0..COTE * COTE).filter(|k| p.sol((k % COTE, k / COTE)) == Sol::Arbre).count() as f64,
            moyenne(&toits.iter().map(|&c| loin(c, CENTRE)).collect::<Vec<_>>()), moyenne(&toits.iter().map(|&c| voisin(c)).collect::<Vec<_>>())]
    }).collect();
    let ecart = |k: usize| { let v: Vec<f64> = vus.iter().map(|x| x[k]).collect(); let m = moyenne(&v); 100.0 * moyenne(&v.iter().map(|x| (x - m).powi(2)).collect::<Vec<_>>()).sqrt() / m };
    moyenne(&[0, 1, 2, 3, 4].map(ecart))
}

/// Quelques jours dans les villages du milieu, sans rien faire : combien de gens dehors, à moins d'un écran, de huit heures à vingt heures ?
fn rue(w: &Monde) -> [f64; 4] {
    let mut v: Vec<Lid> = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).collect();
    v.sort_by_key(|&l| (w.par_lieu[l].len(), l));
    let mut cote = [(0usize, 0usize); 2];
    let (mut phrases, mut derniere) = (0, 0);
    let (mut vus, mut jours) = (vec![], vec![0; 18]);
    // Trois villages ordinaires : un seul dépend trop du temps qu'il fait.
    for k in 0..3 { let mut b = Bulle::new(w.clone(), v[v.len() / 2 + k - 1]); for t in 0..6 * JOUR {
        b.tic();
        // Deux jours où l'on est arrivé, puis quatre près du puits.
        if t >= 2 * JOUR && t % (JOUR / 4) == JOUR / 8 { b.ordonner(Ordre::Aller(COTE * CASE / 2 - 250, COTE * CASE / 2 + 250)); }
        if let Some(p) = b.parole.as_ref().filter(|p| p.2 != derniere && p.0 != b.moi && t >= 2 * JOUR) { (phrases, derniere) = (phrases + 1, p.2); }
        if t % (JOUR / 48) != 0 || !(8..20).contains(&b.heure().0) { continue; }
        if let Some(a) = b.assemblee() { let n = b.reunis(a); let j = &mut jours[k * 6 + (t / JOUR) as usize]; *j = n.max(*j); }
        let la: Vec<&Corps> = b.corps.iter().filter(|c| c.qui != b.moi && c.dedans.is_none() && b.w.adulte(c.qui)).collect();
        for (k, c) in la.iter().enumerate() { for d in &la[k + 1..] {
            let (p, q) = (c.qui, d.qui);
            let x = &b.w.personnes[p];
            // Ceux qui se choisissent, et ceux que rien ne lie.
            let i = if (x.conjoint == Some(q) || x.amour == Some(q) || x.liens.iter().any(|k| k.ami && k.avec == q)) && b.w.opinion(p, q) >= 25 { 0 } else if b.w.proche(p, q) == 0 && b.w.opinion(p, q) < 25 { 1 } else { continue };
            cote[i].1 += 1;
            if (c.x - d.x).pow(2) + (c.y - d.y).pow(2) < 250 * 250 { cote[i].0 += 1; }
        } }
        if t >= 2 * JOUR { continue; }
        let Some((x, y)) = b.corps.iter().find(|c| c.qui == b.moi).map(|c| (c.x, c.y)) else { continue };
        vus.push(b.corps.iter().filter(|c| c.qui != b.moi && c.dedans.is_none() && (c.x - x).abs() < 15 * CASE && (c.y - y).abs() < 9 * CASE).count() as f64);
    } }
    [moyenne(&vus), part(cote[0].0, cote[0].1) / part(cote[1].0, cote[1].1).max(0.1), phrases as f64 / 12.0, part(jours.iter().filter(|&&n| n >= 5).count(), jours.len())]
}

fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let (n, annees) = (a.first().copied().unwrap_or(8), a.get(1).copied().unwrap_or(1000).max(200) as i32);
    let premiere = graines::premiere(10);
    let (suivant, vus) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let fils = std::thread::available_parallelism().map_or(4, |n| n.get()).min(n);
    std::thread::scope(|s| for _ in 0..fils { s.spawn(|| loop {
        let k = suivant.fetch_add(1, Ordering::Relaxed);
        if k >= n { break; }
        let r = relever(premiere + k as u64, annees);
        vus.lock().unwrap().push((k, r));
    }); });
    let mut vus = vus.into_inner().unwrap();
    vus.sort_by_key(|x| x.0);
    let r: Vec<Releve> = vus.into_iter().map(|x| x.1).collect();
    println!("{n} mondes de {annees} ans, à partir de la graine {premiere}\n\n== Les métiers, en % des adultes, de siècle en siècle (moyenne des mondes)");
    let pas = (100 / PAS) as usize;
    for (k, (_, nom)) in METIERS.iter().enumerate() {
        println!("  {nom:<11}{}", (pas - 1..r[0].metiers.len()).step_by(pas).map(|t| format!("{:>5.0}", moyenne(&r.iter().map(|x| x.metiers[t][k]).collect::<Vec<_>>()))).collect::<String>());
    }
    println!("== Récits jamais lus, en %, par quart de siècle\n  {}", (0..r[0].neufs.len()).filter(|t| *t < 8 || t % 8 == 7).map(|t| format!("an {} : {:.0}", t as i32 * PAS, moyenne(&r.iter().map(|x| x.neufs[t]).collect::<Vec<_>>()))).collect::<Vec<_>>().join(", "));
    let mut eteints = BTreeMap::<&str, usize>::new();
    for x in &r { for g in &x.eteints { *eteints.entry(g).or_default() += 1; } }
    println!("== Ce qui s'éteint\n  {}\n", if eteints.is_empty() { "rien".into() } else { eteints.iter().map(|(g, k)| format!("{g} dans {k} mondes")).collect::<Vec<_>>().join(", ") });

    let de = |f: &dyn Fn(&Releve) -> f64| moyenne(&r.iter().map(f).collect::<Vec<_>>());
    let metier = |k: usize| r.iter().flat_map(move |x| x.metiers.iter().map(move |m| m[k]));
    let famine = |k: usize| r.iter().map(|x| x.famine[k].0).sum::<f64>() / r.iter().map(|x| x.famine[k].1).sum::<f64>().max(1.0);
    let neuf = |an: i32| de(&|x| x.neufs[((an / PAS) as usize).min(x.neufs.len() - 1)]);
    let valeurs = [
        bas(metier(0)), haut(metier(3)), haut(metier(4)), bas((0..6).map(|k| moyenne(&metier(k).collect::<Vec<_>>()))),
        bas(r.iter().flat_map(|x| x.noms.iter().copied())), haut(r.iter().flat_map(|x| x.premier.iter().copied())), haut(r.iter().flat_map(|x| x.homonymes.iter().copied())),
        de(&|x| 100.0 * (haut(x.foule.iter().copied()) - bas(x.foule.iter().copied())) / moyenne(&x.foule)), famine(0), famine(1), de(&|x| x.sans_raison),
        de(&|x| moyenne(&x.bourse)), de(&|x| moyenne(&x.endormi)), de(&|x| moyenne(&x.actifs)), de(&|x| moyenne(&x.gestes)), de(&|x| moyenne(&x.jures)), de(&|x| moyenne(&x.changes)), de(&|x| moyenne(&x.amis)), de(&|x| moyenne(&x.couples)), de(&|x| x.amours),
        de(&|x| x.isoles), de(&|x| x.croises), neuf(50), neuf(100), neuf(annees), de(&|x| x.dementis), de(&|x| x.siecles), de(&|x| x.eteints.len() as f64), de(&|x| moyenne(&x.village)), de(&|x| x.rue[0]), de(&|x| x.rue[1]), de(&|x| x.rue[2]), de(&|x| x.rue[3]),
        de(&|x| x.traits), de(&|x| moyenne(&x.delais)), de(&|x| moyenne(&x.deformees)), de(&|x| x.echos),
    ];
    let borne = |(a, b): (f64, f64)| if b == SANS_FIN { format!("{a} ou plus") } else { format!("{a} à {b}") };
    let (mut ecarts, mut loin) = (vec![], 0);
    println!("== Mesures{:>70}{:>18}", "valeur", "visé");
    for (m, v) in MESURES.iter().zip(valeurs) {
        let arrive = m.viser.0 <= v && v <= m.viser.1;
        if !arrive { loin += 1; }
        println!("  {} {:<68}{v:>8.1}{:>18}", if arrive { "✓" } else { "·" }, m.quoi, borne(m.viser));
        if v < m.tenir.0 || v > m.tenir.1 { ecarts.push(format!("{} : {v:.1}, attendu {}", m.quoi, borne(m.tenir))); }
    }
    println!("\n{} mesures sur {} là où on les veut.\n== Écarts\n  {}", MESURES.len() - loin, MESURES.len(), if ecarts.is_empty() { "aucun".into() } else { ecarts.join("\n  ") });
    if !ecarts.is_empty() && std::env::args().any(|a| a == "verifier") { std::process::exit(1); }
}
