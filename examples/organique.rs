//! Le monde vit-il, ou tourne-t-il en rond ? Ce qui se transmet, ce qui monte et ce qui tombe, sur des mondes de mille ans.
//!
//! `cargo run --release --no-default-features --example organique` ; `-- 4 300` pour quatre mondes de trois cents ans ; `-- 8 1000 1010` à partir de la graine 1010.
//! Comme dans `sante.rs`, `-- verifier` échoue si une mesure sort de ce qu'elle doit `tenir`, et `-- neuves` joue des mondes que personne n'a vus.

#[path = "commun/fils.rs"]
mod fils;
#[path = "commun/graines.rs"]
mod graines;
use chronique::{modele::*, sim};
use std::collections::BTreeSet;

/// Ce qu'une mesure doit rester, et ce qu'on voudrait qu'elle soit. Voir `sante.rs`.
struct Mesure { quoi: &'static str, tenir: (f64, f64), viser: (f64, f64) }
const fn m(quoi: &'static str, tenir: (f64, f64), viser: (f64, f64)) -> Mesure { Mesure { quoi, tenir, viser } }
const MESURES: [Mesure; 19] = [
    m("événements communs, un an après un mort au loin (%)", (90.0, 100.0), (95.0, 100.0)),
    m("événements communs, dix ans après (%)", (40.0, 90.0), (60.0, 90.0)),
    m("maisons nobles, au moins", (2.0, 12.0), (4.0, 8.0)),
    m("maisons nobles, au plus", (8.0, 24.0), (10.0, 18.0)),
    m("maisons nobles : l'écart entre le plus et le moins", (3.0, 22.0), (4.0, 14.0)),
    m("or qui dort dans les hameaux à la fin (%)", (0.0, 20.0), (0.0, 15.0)),
    m("nobles, en moyenne (%)", (5.0, 18.0), (5.0, 15.0)),
    m("temps où une maison tient la moitié du pays (%)", (0.0, 25.0), (2.0, 20.0)),
    m("grandes maisons qui perdent la moitié en dix ans (par monde)", (0.0, 10.0), (0.3, 3.0)),
    m("guerres par siècle", (3.0, 14.0), (5.0, 12.0)),
    m("guerres entre forces presque égales (%)", (9.0, 100.0), (25.0, 100.0)),
    m("guerres tranchées que l'attaquant gagne (%)", (38.0, 62.0), (45.0, 58.0)),
    m("trios cohérents (%)", (50.0, 100.0), (60.0, 100.0)),
    m("fautifs qui en veulent à leur victime (%)", (62.0, 90.0), (65.0, 85.0)),
    m("meurtres par siècle", (7.0, 25.0), (8.0, 20.0)),
    m("révoltes par siècle", (40.0, 130.0), (20.0, 80.0)),
    m("villages qui cessent de payer, par siècle", (12.0, 50.0), (10.0, 40.0)),
    m("maisons qui plient sans combattre, par siècle", (8.0, 28.0), (8.0, 15.0)),
    m("lois enfreintes", (0.0, 0.0), (0.0, 0.0)),
];

/// Un événement, reconnu sans son numéro : celui-ci dépend de tout ce qui l'a précédé.
type Trace = (Date, u8, Lid, u64);
fn traces(w: &Monde, depuis: Date) -> BTreeSet<Trace> {
    w.evts.iter().rev().take_while(|e| e.date > depuis).map(|e| (e.date, e.genre as u8, e.lieu, e.acteurs.first().map_or(0, |a| w.personnes[a.1].sceau))).collect()
}
fn part(n: usize, sur: usize) -> f64 { 100.0 * n as f64 / sur.max(1) as f64 }

/// Un paysan meurt au bout du pays : que reste-t-il de l'histoire un an, puis dix ans après ?
fn ecart(graine: u64) -> [f64; 2] {
    let mut a = sim::creer(Config { graine, annees: 0, population: 500 });
    a.avancer(80 * 12);
    let mut b = a.clone();
    let p = b.vivants.iter().copied().find(|&p| b.personnes[p].metier == Metier::Paysan && b.age(p) > 30 && b.personnes[p].maison.is_none()).unwrap();
    let e = b.evts.len() - 1;
    b.mourir(p, "essai".into(), e);
    [1, 9].map(|ans| {
        a.avancer(ans * 12); b.avancer(ans * 12);
        let depuis = a.date - 12;
        let (x, y) = (traces(&a, depuis), traces(&b, depuis));
        part(x.intersection(&y).count(), x.union(&y).count())
    })
}

/// Ce qu'on a vu d'un monde, année après année.
#[derive(Default)]
struct Vie { maisons: (usize, usize), hameaux: f64, empire: f64, chutes: f64, guerres: f64, egales: f64, gagnees: f64, trios: f64, haines: f64, meurtres: f64, revoltes: f64, refus: f64, plies: f64, lois: Vec<String>, nobles: f64, gens: (usize, usize), tendances: f64 }

fn vivre(graine: u64, annees: i32) -> Vie {
    let mut w = sim::creer(Config { graine, annees, population: 500 });
    let villages = w.lieux.iter().filter(|x| x.hameau.is_none()).count();
    let mut v = Vie { maisons: (99, 0), gens: (9999, 0), ..Vie::default() };
    // Les terres de chaque maison, sur dix ans glissants.
    let mut passe: Vec<Vec<usize>> = vec![];
    let mut deja: BTreeSet<Mid> = BTreeSet::new();
    let (mut coherents, mut trios, mut fautifs, mut faits) = (0, 0, 0, 0);
    let mut par_siecle: Vec<[usize; 80]> = vec![];
    for an_ in 0..annees {
        let vus = w.evts.len();
        w.avancer(12);
        if v.lois.len() < 3 { v.lois.extend(w.lois(vus).into_iter().take(2).map(|x| format!("graine {graine}, an {an_} : {x}"))); }
        let n = (0..w.maisons.len()).filter(|&m| w.active(m)).count();
        v.maisons = (v.maisons.0.min(n), v.maisons.1.max(n));
        v.gens = (v.gens.0.min(w.vivants.len()), v.gens.1.max(w.vivants.len()));
        v.nobles += part(w.par_maison.iter().map(|x| x.len()).sum(), w.vivants.len()) / annees as f64;
        let terres: Vec<usize> = (0..w.maisons.len()).map(|m| w.terres(m).iter().filter(|&&l| w.lieux[l].hameau.is_none()).count()).collect();
        if terres.iter().any(|&t| t * 2 >= villages) { v.empire += 1.0; }
        for (m, &t) in terres.iter().enumerate() {
            let sommet = passe.iter().rev().take(10).filter_map(|p| p.get(m)).copied().max().unwrap_or(0);
            if sommet * 2 >= villages && t * 2 <= sommet { if deja.insert(m) { v.chutes += 1.0; } } else if t * 2 >= villages { deja.remove(&m); }
        }
        passe.push(terres);
        if an_ % 50 == 49 {
            // L'ami de mon ami est-il mon ami ? Parmi ceux qui ont un avis les uns sur les autres.
            for l in 0..w.lieux.len() {
                let g: Vec<Pid> = w.par_lieu[l].iter().copied().filter(|&p| w.adulte(p)).take(14).collect();
                let avis = |a: Pid, b: Pid| w.opinion(a, b) + w.opinion(b, a);
                let paires: Vec<i32> = (0..g.len()).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| avis(g[i], g[j])).collect();
                let tiede = paires.iter().sum::<i32>() / paires.len().max(1) as i32;
                let s = |a: Pid, b: Pid| { let o = avis(a, b) - tiede; if o.abs() < 15 { 0 } else { o.signum() } };
                for i in 0..g.len() { for j in 0..i { for k in 0..j {
                    let p = s(g[i], g[j]) * s(g[j], g[k]) * s(g[i], g[k]);
                    if p != 0 { trios += 1; if p > 0 { coherents += 1; } }
                } } }
            }
        }
    }
    v.hameaux = part(w.lieux.iter().filter(|x| x.hameau.is_some()).map(|x| x.or() as usize).sum(), w.or_total() as usize);
    v.empire = v.empire * 100.0 / annees as f64;
    v.trios = part(coherents, trios);
    // Celui qui a fait du mal en veut-il à sa victime ? On regarde les vivants que quelqu'un hait en propre.
    for &p in &w.vivants { for s in w.personnes[p].souvenirs.iter().filter(|s| s.poids <= -30 && s.herite_de.is_none() && w.vivant(s.cible)) {
        faits += 1;
        if w.opinion(s.cible, p) < 0 { fautifs += 1; }
    } }
    v.haines = part(fautifs, faits);
    let siecles = annees as f64 / 100.0;
    let finies: Vec<&Guerre> = w.guerres.iter().filter(|g| g.finie).collect();
    v.guerres = w.guerres.len() as f64 / siecles;
    v.egales = part(finies.iter().filter(|g| { let (a, d) = g.forces; a.max(d) * 10 <= a.min(d) * 12 }).count(), finies.len());
    v.gagnees = part(finies.iter().filter(|g| g.score >= 2).count(), finies.iter().filter(|g| g.score.abs() >= 2).count());
    let compte = |g: Genre| w.evts.iter().filter(|e| e.genre == g).count() as f64 / siecles;
    v.meurtres = compte(Genre::Meurtre);
    v.revoltes = compte(Genre::Revolte);
    v.refus = w.evts.iter().filter(|e| e.titre.ends_with("ne paie plus")).count() as f64 / siecles;
    v.plies = w.evts.iter().filter(|e| e.titre.ends_with("plient sans combattre")).count() as f64 / siecles;
    for e in &w.evts { let s = ((e.date / 12 - AN_DEBUT) / 100) as usize; while par_siecle.len() <= s { par_siecle.push([0; 80]); } par_siecle[s][e.genre as usize] += 1; }
    // Une sorte d'événement suit une tendance si son rang monte ou descend avec les siècles, plus que le hasard ne le ferait.
    let n = par_siecle.len();
    let (mut vues, mut penchent) = (0, 0);
    for g in 0..80 {
        if par_siecle.iter().map(|s| s[g]).sum::<usize>() < 30 { continue; }
        vues += 1;
        let k: i64 = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| (par_siecle[i][g] as i64 - par_siecle[j][g] as i64).signum()).sum();
        let ecart = (n * n.saturating_sub(1) * (2 * n + 5)) as f64 / 18.0;
        if k.abs() as f64 > 2.6 * ecart.sqrt() { penchent += 1; }
    }
    v.tendances = part(penchent, vues);
    v
}

fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let (n, annees, premiere) = (a.first().copied().unwrap_or(16), a.get(1).copied().unwrap_or(300), a.get(2).copied().unwrap_or(graines::premiere(10)));
    let commun = fils::ensemble(premiere..premiere + n, ecart);
    let r = fils::ensemble(premiere..premiere + n, |g| vivre(g, annees as i32));
    let de = |f: &dyn Fn(&Vie) -> f64| r.iter().map(f).sum::<f64>() / n as f64;
    println!("{n} mondes de {annees} ans, à partir de la graine {premiere}");
    println!("  maisons nobles, au moins et au plus : {}", r.iter().map(|v| format!("{}-{}", v.maisons.0, v.maisons.1)).collect::<Vec<_>>().join(" "));
    println!("  gens suivis, au moins et au plus : {}", r.iter().map(|v| format!("{}-{}", v.gens.0, v.gens.1)).collect::<Vec<_>>().join(" "));
    println!("  sortes d'événements qui suivent une tendance (%) : {:.1}", de(&|v| v.tendances));
    for x in r.iter().flat_map(|v| &v.lois) { println!("  LOI ENFREINTE : {x}"); }
    let reste = |k: usize| commun.iter().map(|x| x[k]).sum::<f64>() / n as f64;
    let valeurs = [
        reste(0), reste(1), de(&|v| v.maisons.0 as f64), de(&|v| v.maisons.1 as f64), de(&|v| (v.maisons.1 - v.maisons.0) as f64), de(&|v| v.hameaux), de(&|v| v.nobles), de(&|v| v.empire), de(&|v| v.chutes),
        de(&|v| v.guerres), de(&|v| v.egales), de(&|v| v.gagnees), de(&|v| v.trios), de(&|v| v.haines), de(&|v| v.meurtres), de(&|v| v.revoltes), de(&|v| v.refus), de(&|v| v.plies), de(&|v| v.lois.len() as f64),
    ];
    let borne = |(a, b): (f64, f64)| format!("{a} à {b}");
    let mut ecarts = vec![];
    println!("\n== Mesures{:>62}{:>14}", "valeur", "visé");
    for (m, v) in MESURES.iter().zip(valeurs) {
        println!("  {} {:<60}{v:>8.1}{:>14}", if m.viser.0 <= v && v <= m.viser.1 { "✓" } else { "·" }, m.quoi, borne(m.viser));
        if v < m.tenir.0 || v > m.tenir.1 { ecarts.push(format!("{} : {v:.1}, attendu {}", m.quoi, borne(m.tenir))); }
    }
    println!("== Écarts\n  {}", if ecarts.is_empty() { "aucun".into() } else { ecarts.join("\n  ") });
    if !ecarts.is_empty() && std::env::args().any(|a| a == "verifier") { std::process::exit(1); }
}
