//! Des centaines de vies jouées toutes seules, pour savoir ce que le jeu fait vraiment aux gens.
//!
//! `cargo run --release --example equilibre` ; `-- 96 40` pour 96 parties par façon de vivre, de 40 jours chacune.
//! Rien n'est vérifié ici : on compte. De quoi l'on tombe, de quoi l'on meurt, ce qu'on gagne, ce que personne ne choisit jamais.

use chronique::{bulle::{combat::Arme, plan::*, *}, modele::*, sim};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Vie { Paysan, Curieux, Bagarreur, Marcheur, Voleur }
const VIES: [Vie; 5] = [Vie::Paysan, Vie::Curieux, Vie::Bagarreur, Vie::Marcheur, Vie::Voleur];

/// Ce qu'une partie laisse derrière elle.
#[derive(Default)]
struct Bilan { chute: Option<u64>, chutes: u32, par: BTreeMap<String, u32>, mort: Option<(u64, String)>, cachot: u64, or: Vec<i64>, arme: Option<u64>, faim: u64, impayes: u32, payes: u32, vues: BTreeMap<String, u32>, prises: BTreeMap<String, u32> }

/// Un hasard à part, pour ne rien prendre à celui du jeu.
struct De(u64);
impl De { fn tirer(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 20) as usize % n.max(1) } }

fn porte(b: &Bulle, u: Usage) -> Option<Ordre> { b.plan.premier(u).map(Ordre::Entrer) }
fn sortir(b: &Bulle, k: usize) -> Ordre {
    let s = match b.route { Some((_, v)) => b.plan.sorties.iter().find(|s| s.0 == v), None => None }.unwrap_or(&b.plan.sorties[k % b.plan.sorties.len()]);
    Ordre::Aller(s.1.0 * CASE, s.1.1 * CASE)
}

/// Ce que ferait quelqu'un qui vit ainsi, là, maintenant.
fn vouloir(b: &Bulle, vie: Vie, d: &mut De) -> Option<Ordre> {
    let moi = b.moi;
    if let Some(k) = b.captif {
        if k.en_fuite { return b.plan.premier(Usage::Manoir).map(|m| b.plan.batiments[m].porte).map(|c| Ordre::Aller(c.0 * CASE, c.1 * CASE)); }
        return b.comptoir.as_ref().filter(|c| !c.choix.is_empty()).map(|c| Ordre::Choisir(d.tirer(c.choix.len())));
    }
    let c = b.corps_de(moi)?;
    if b.a_terre(moi) || c.occupe() { return None; }
    if let Some(x) = b.exigence() {
        let combatif = matches!(vie, Vie::Bagarreur | Vie::Voleur) && c.arme != Arme::Poings;
        return Some(if combatif { Ordre::Attaquer(x.qui) } else { Ordre::Payer });
    }
    if c.en_combat() { return None; }
    // Quand les doigts s'engourdissent, n'importe qui cherche un toit.
    if b.transi(moi) > 0 && b.route.is_none() && b.comptoir.is_none() { return if c.chemin_vide() && b.pieces.is_empty() { porte(b, if (8..23).contains(&b.heure().0) { Usage::Taverne } else { Usage::Chapelle }) } else { None }; }
    if c.sante.saigne > 0 { return Some(Ordre::Panser(moi)); }
    let (h, or) = (b.heure().0, b.w.personnes[moi].or);
    if let Some(k) = b.comptoir.as_ref().filter(|k| !k.choix.is_empty()) {
        let trouver = |mots: &[&str]| mots.iter().find_map(|m| k.choix.iter().position(|x| x.prix <= or && x.genre() == *m)).map(Ordre::Choisir);
        let vital = trouver(if b.faim(moi) > 0 { &["Manger", "Aumone"] } else { &[] }).or_else(|| if c.sante.mal_en_point() { trouver(&["Soigner"]) } else { None }).or_else(|| if h >= 20 { trouver(&["Dormir"]) } else { None });
        if vital.is_some() { return vital; }
        return Some(match vie {
            Vie::Paysan => trouver(&["Manger", "Acquerir", "Defricher", "Epouser", "Soiree"]).filter(|_| d.tirer(3) > 0).unwrap_or(Ordre::Arreter),
            Vie::Bagarreur => trouver(&["Prime", "Toucher", "Acheter", "Vendre", "Combattre", "Servir", "Defier"]).filter(|_| d.tirer(3) > 0).unwrap_or(Ordre::Arreter),
            Vie::Marcheur => trouver(if d.tirer(2) == 0 { &["Ceder", "Marche", "Escorter", "Charger", "Mule"] } else { &["Ceder", "Charger", "Marche"] }).filter(|_| d.tirer(6) > 0).unwrap_or(Ordre::Arreter),
            _ if d.tirer(5) == 0 => Ordre::Arreter,
            // On essaie tout, sauf de mourir pour une phrase : sans arme, on ne se bat pas à mort.
            _ => { let v: Vec<usize> = (0..k.choix.len()).filter(|&i| k.choix[i].prix <= or && !(c.arme == Arme::Poings && k.choix[i].mots.contains("mort"))).collect(); if v.is_empty() { Ordre::Arreter } else { Ordre::Choisir(v[d.tirer(v.len())]) } }
        });
    }
    if b.route.is_some() {
        if vie == Vie::Curieux && d.tirer(12) == 0 { return Some(Ordre::Batir); }
        return Some(sortir(b, 0));
    }
    if b.au_travail() { return None; }
    if b.faim(moi) > 0 && d.tirer(2) == 0 { return porte(b, if or >= 2 { Usage::Taverne } else { Usage::Chapelle }); }
    if c.sante.mal_en_point() { return porte(b, Usage::Chapelle).filter(|_| d.tirer(4) == 0); }
    if !(6..21).contains(&h) { return if vie == Vie::Voleur && d.tirer(3) == 0 { Some(Ordre::Entrer(d.tirer(b.plan.batiments.len()))) } else { porte(b, Usage::Taverne).filter(|_| d.tirer(4) == 0) }; }
    if !c.chemin_vide() { return None; }
    let passant = |d: &mut De| { let v: Vec<Pid> = b.corps.iter().filter(|k| k.dedans.is_none() && k.qui != moi && b.w.adulte(k.qui)).map(|k| k.qui).collect(); if v.is_empty() { None } else { Some(v[d.tirer(v.len())]) } };
    match vie {
        Vie::Paysan => if d.tirer(4) > 0 { Some(Ordre::Travailler) } else if d.tirer(2) == 0 { passant(d).map(Ordre::Parler) } else { Some(Ordre::Entrer(d.tirer(b.plan.batiments.len()))) },
        Vie::Bagarreur => if c.arme == Arme::Poings && or < 6 { Some(Ordre::Travailler) } else if let Some(p) = b.prime { Some(match b.plan.sorties.iter().find(|s| s.0 == p.vers || s.0 == p.de).filter(|_| p.faite.is_none()) { Some(s) => Ordre::Aller(s.1.0 * CASE, s.1.1 * CASE), None => porte(b, Usage::Taverne)? }) } else { porte(b, [Usage::Forge, Usage::Taverne, Usage::Manoir, Usage::Atelier][d.tirer(4)]) },
        Vie::Marcheur => match d.tirer(6) { 0 => Some(sortir(b, d.tirer(9))), 1 if or < 12 => Some(Ordre::Travailler), 2 | 3 => porte(b, Usage::Atelier), _ => passant(d).map(Ordre::Parler) },
        Vie::Voleur => match d.tirer(6) { 0 => passant(d).map(Ordre::Detrousser), 1 => Some(sortir(b, d.tirer(9))), 2 | 3 => passant(d).map(Ordre::Parler), _ => Some(Ordre::Entrer(d.tirer(b.plan.batiments.len()))) },
        Vie::Curieux => match d.tirer(8) { 0 => Some(sortir(b, d.tirer(9))), 1 => Some(Ordre::Travailler), 2 => Some(Ordre::Batir), 3 => passant(d).map(Ordre::Engager), 4 | 5 => passant(d).map(Ordre::Parler), _ => Some(Ordre::Entrer(d.tirer(b.plan.batiments.len()))) },
    }
}

fn jouer(vie: Vie, graine: u64, jours: u64) -> Bilan {
    let mut w = sim::creer(Config { graine, annees: 200, population: 500 });
    w.avancer(12 * (20 + graine as i32 % 5 * 15));
    let villages: Vec<Lid> = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).collect();
    let mut b = Bulle::new(w, villages[graine as usize % villages.len()]);
    let (moi, debut) = (b.moi, b.tic);
    let mut d = De(graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (vie as u64 + 1) << 40 | 1);
    let (mut x, mut a_terre, mut titre) = (Bilan::default(), false, String::new());
    while b.tic - debut < jours * JOUR {
        let jour = (b.tic - debut) / JOUR;
        if x.or.len() as u64 <= jour { x.or.push(b.w.personnes[moi].or); }
        if !b.w.vivant(moi) { x.mort = Some((b.tic - debut, b.w.personnes[moi].cause_mort.clone())); break; }
        let t = b.a_terre(moi);
        if t && !a_terre {
            x.chutes += 1;
            x.chute.get_or_insert(b.tic - debut);
            let qui = b.journal.iter().rev().take(6).map(|l| l.1.as_str()).find(|l| l.contains("à terre") || l.contains("écroules") || l.contains("noir") || l.contains("froid") || l.contains("sang")).unwrap_or("?");
            // Le nom ne compte pas, la façon oui.
            let quoi = if qui.contains("te met à terre") { let s = b.corps.iter().any(|c| b.w.est_garde(c.qui) && c.degaine); if s { "coups, un garde s'en mêle" } else if b.route.is_some() { "coups, sur la route" } else { "coups, au village" } } else if qui.contains("ventre") { "la faim" } else if qui.contains("souffles") { "les bêtes" } else { b.journal.last().map_or("?", |l| l.1.as_str()) };
            *x.par.entry(quoi.into()).or_default() += 1;
        }
        a_terre = t;
        x.cachot += b.captif.is_some() as u64;
        x.faim += (b.faim(moi) >= 2) as u64;
        if x.arme.is_none() && b.corps_de(moi).is_some_and(|c| c.arme != Arme::Poings) { x.arme = Some(b.tic - debut); }
        if b.tic.is_multiple_of(40) {
            if let Some(c) = &b.comptoir { let n = format!("{}{}{}", c.titre, c.mots, c.choix.len()); if n != titre { for k in &c.choix { *x.vues.entry(k.genre()).or_default() += 1; } titre = n; } } else { titre.clear(); }
            if let Some(o) = vouloir(&b, vie, &mut d) {
                if let Ordre::Choisir(n) = o { if let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.get(n)) { *x.prises.entry(k.genre()).or_default() += 1; } }
                b.ordonner(o);
            }
        }
        b.tic();
    }
    if std::env::var("JOURNAL").is_ok_and(|g| g == format!("{vie:?}{graine}")) { for (t, l) in &b.journal { eprintln!("{}j{:02}h {l}", t / JOUR, t % JOUR * 24 / JOUR); } for o in &b.ordres { eprintln!("{} {:?}", o.0 as f64 / JOUR as f64, o.1); } }
    for (_, l) in &b.journal { x.impayes += l.contains("n'a plus de quoi te payer") as u32; x.payes += (l == "On te donne une pièce.") as u32; }
    x
}

fn mediane(mut v: Vec<f64>) -> f64 { v.sort_by(f64::total_cmp); v.get(v.len() / 2).copied().unwrap_or(f64::NAN) }

fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let (n, jours) = (a.first().copied().unwrap_or(48), a.get(1).copied().unwrap_or(30));
    let (suivant, bilans) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let fils = std::thread::available_parallelism().map_or(4, |n| n.get() * 2 / 3).max(1);
    std::thread::scope(|s| for _ in 0..fils { s.spawn(|| loop {
        let k = suivant.fetch_add(1, Ordering::Relaxed);
        if k >= n as usize * VIES.len() { break; }
        let x = jouer(VIES[k % VIES.len()], 100 + (k / VIES.len()) as u64, jours);
        bilans.lock().unwrap().push((k % VIES.len(), x));
    }); });
    let bilans = bilans.into_inner().unwrap();
    println!("{n} parties de {jours} jours par façon de vivre\n");
    let jour = |t: u64| t as f64 / JOUR as f64;
    for (v, vie) in VIES.iter().enumerate() {
        let x: Vec<&Bilan> = bilans.iter().filter(|b| b.0 == v).map(|b| &b.1).collect();
        let pour = |f: &dyn Fn(&Bilan) -> bool| 100 * x.iter().filter(|b| f(b)).count() / x.len();
        println!("== {vie:?}");
        println!("  à terre : {} % le premier jour, {} % en tout, {:.1} chutes par partie", pour(&|b| b.chute.is_some_and(|t| t < JOUR)), pour(&|b| b.chute.is_some()), x.iter().map(|b| b.chutes as f64).sum::<f64>() / x.len() as f64);
        println!("  morts : {} %, vers le jour {:.0} ; armés : {} %, vers le jour {:.1}", pour(&|b| b.mort.is_some()), mediane(x.iter().filter_map(|b| b.mort.as_ref()).map(|m| jour(m.0)).collect()), pour(&|b| b.arme.is_some()), mediane(x.iter().filter_map(|b| b.arme).map(jour).collect()));
        println!("  temps au cachot : {:.0} %, affamé : {:.0} %", x.iter().map(|b| b.cachot as f64).sum::<f64>() / (x.len() as u64 * jours * JOUR) as f64 * 100.0, x.iter().map(|b| b.faim as f64).sum::<f64>() / (x.len() as u64 * jours * JOUR) as f64 * 100.0);
        println!("  journées payées : {}, refusées faute d'or : {} ; parties où l'on refuse plus souvent qu'on ne paie : {} %", x.iter().map(|b| b.payes).sum::<u32>(), x.iter().map(|b| b.impayes).sum::<u32>(), pour(&|b| b.impayes > b.payes));
        println!("  or, au jour 0, 5, 10, 20, dernier : {}", [0, 5, 10, 20, jours as usize - 1].map(|j| format!("{:.0}", mediane(x.iter().filter_map(|b| b.or.get(j)).map(|&o| o as f64).collect()))).join(", "));
        let (mut par, mut morts) = (BTreeMap::<&str, u32>::new(), BTreeMap::<&str, u32>::new());
        for b in &x { for (k, n) in &b.par { *par.entry(k).or_default() += n; } if let Some(m) = &b.mort { *morts.entry(m.1.split(" {").next().unwrap()).or_default() += 1; } }
        println!("  chutes : {par:?}\n  morts : {morts:?}\n");
    }
    let mut offres = BTreeMap::<&str, (u32, u32)>::new();
    for (_, b) in &bilans { for (k, n) in &b.vues { offres.entry(k).or_default().0 += n; } for (k, n) in &b.prises { offres.entry(k).or_default().1 += n; } }
    println!("== Offres (vues, prises)\n  {}", offres.iter().map(|(k, (v, p))| format!("{k} {v}/{p}")).collect::<Vec<_>>().join(", "));
}
