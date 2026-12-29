//! Le monde vit-il, ou tourne-t-il en rond ? Ce qui se transmet, ce qui monte et ce qui tombe, sur des mondes de mille ans.
//!
//! `cargo run --release --no-default-features --example organique` ; `-- 4 300` pour quatre mondes de trois cents ans ; `-- 8 1000 1010` à partir de la graine 1010.

#[path = "commun/fils.rs"]
mod fils;
use chronique::{modele::*, sim};
use std::collections::BTreeSet;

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
struct Vie { maisons: (usize, usize), hameaux: f64, empire: f64, chutes: f64, guerres: f64, egales: f64, gagnees: f64, trios: f64, haines: f64, meurtres: f64, revoltes: f64, gens: (usize, usize), tendances: f64 }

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
        w.avancer(12);
        let n = (0..w.maisons.len()).filter(|&m| w.active(m)).count();
        v.maisons = (v.maisons.0.min(n), v.maisons.1.max(n));
        v.gens = (v.gens.0.min(w.vivants.len()), v.gens.1.max(w.vivants.len()));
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
                let s = |a: Pid, b: Pid| { let o = w.opinion(a, b) + w.opinion(b, a); if o.abs() < 20 { 0 } else { o.signum() } };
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
    let (n, annees, premiere) = (a.first().copied().unwrap_or(8), a.get(1).copied().unwrap_or(1000), a.get(2).copied().unwrap_or(10));
    if !std::env::args().any(|a| a == "monde") {
        let r = fils::ensemble(premiere..premiere + n, ecart);
        for k in 0..2 { println!("événements communs, {} après un mort : {:.0} %", ["un an", "dix ans"][k], r.iter().map(|x| x[k]).sum::<f64>() / n as f64); }
    }
    let r = fils::ensemble(premiere..premiere + n, |g| vivre(g, annees as i32));
    let de = |f: &dyn Fn(&Vie) -> f64| r.iter().map(f).sum::<f64>() / n as f64;
    println!("{n} mondes de {annees} ans, à partir de la graine {premiere}");
    println!("  maisons nobles, au moins et au plus : {}", r.iter().map(|v| format!("{}-{}", v.maisons.0, v.maisons.1)).collect::<Vec<_>>().join(" "));
    println!("  gens suivis, au moins et au plus : {}", r.iter().map(|v| format!("{}-{}", v.gens.0, v.gens.1)).collect::<Vec<_>>().join(" "));
    for (quoi, f) in [
        ("or qui dort dans les hameaux à la fin (%)", &(|v: &Vie| v.hameaux) as &dyn Fn(&Vie) -> f64),
        ("temps où une maison tient la moitié du pays (%)", &|v| v.empire), ("grandes maisons qui perdent la moitié en dix ans (par monde)", &|v| v.chutes),
        ("guerres par siècle", &|v| v.guerres), ("guerres entre forces presque égales (%)", &|v| v.egales), ("guerres tranchées que l'attaquant gagne (%)", &|v| v.gagnees),
        ("trios cohérents (%)", &|v| v.trios), ("fautifs qui en veulent à leur victime (%)", &|v| v.haines), ("meurtres par siècle", &|v| v.meurtres), ("révoltes par siècle", &|v| v.revoltes),
        ("sortes d'événements qui suivent une tendance (%)", &|v| v.tendances),
    ] { println!("  {quoi:<62}{:>7.1}", de(f)); }
}
