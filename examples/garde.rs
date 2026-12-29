//! Ce qui juge le code ne se desserre pas en silence.
//!
//! `cargo run --release --no-default-features --example garde` compare la branche à `origin/main` (ou au commit donné). Une borne élargie, une empreinte changée,
//! un essai supprimé, un avertissement éteint : c'est refusé, sauf si un commit de la branche dit lequel et pourquoi, sur une ligne à part :
//!
//! ```text
//! Garde-fou : Bagarreur a_terre, deux fois plus de témoins depuis que les villages sont pleins
//! ```
//!
//! `-- notes` rend ces lignes depuis la dernière version, à recopier dans les notes. Resserrer une borne ne demande rien à personne.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

type Bornes = BTreeMap<String, (f64, f64)>;
/// Les mots que CLAUDE.md ne dépasse pas : il est relu en entier à chaque conversation.
const MOTS: usize = 1500;

fn git(args: &[&str]) -> Result<String, String> {
    let r = Command::new("git").args(args).output().map_err(|e| format!("git ne se lance pas : {e}"))?;
    if !r.status.success() { return Err(format!("git {} : {}", args.join(" "), String::from_utf8_lossy(&r.stderr).trim())); }
    Ok(String::from_utf8_lossy(&r.stdout).into_owned())
}

fn nombre(t: &str) -> Option<f64> { let t = t.trim(); if t == "SANS_FIN" { Some(f64::INFINITY) } else { t.parse().ok() } }
/// Le premier « (a, b) » de ce texte, et ce qui le suit.
fn paire(t: &str) -> Option<((f64, f64), &str)> {
    let (dedans, reste) = t.split_once('(')?.1.split_once(')')?;
    let (a, b) = dedans.split_once(',')?;
    Some(((nombre(a)?, nombre(b)?), reste))
}

/// Ce que `sante` et `equilibre` exigent : `m("quoi", (de, à), …)` et `Vie::X => Bornes { … }`.
fn bornes(t: &str) -> Bornes {
    let mut v = Bornes::new();
    for l in t.lines().map(str::trim) {
        if let Some((quoi, reste)) = l.strip_prefix("m(\"").and_then(|r| r.split_once("\", ")) { if let Some((b, _)) = paire(reste) { v.insert(quoi.into(), b); } }
        let Some((vie, corps)) = l.strip_prefix("Vie::").and_then(|r| r.split_once(" => Bornes {")) else { continue };
        for champ in ["morts", "a_terre"] { if let Some((b, _)) = corps.split_once(&format!("{champ}: ")).and_then(|x| paire(x.1)) { v.insert(format!("{vie} {champ}"), b); } }
        for champ in ["premier_jour", "affames"] { if let Some(n) = corps.split_once(&format!("{champ}: ")).and_then(|x| nombre(x.1.split([',', ' ']).next()?)) { v.insert(format!("{vie} {champ}"), (0.0, n)); } }
        let mut reste = corps.split_once("paliers: Some([").map_or("", |x| x.1);
        for k in 1.. { let Some((b, r)) = paire(reste) else { break }; v.insert(format!("{vie} palier {k}"), b); reste = r; }
    }
    v
}

/// Le nom de la fonction qui suit chaque ligne où se trouve cette marque.
fn fonctions(t: &str, marque: &str) -> BTreeSet<String> {
    let (mut v, mut attend) = (BTreeSet::new(), false);
    for l in t.lines().map(str::trim) {
        attend |= l.starts_with(marque);
        if let Some((_, r)) = l.split_once("fn ").filter(|_| attend && !l.starts_with("//")) { v.insert(r.split(['(', '<']).next().unwrap_or(r).to_string()); attend = false; }
    }
    v
}
/// Les listes dont `lois_des_vivants` ne regarde pas les gens.
fn dispenses(t: &str) -> BTreeSet<String> {
    let monde = t.split_once("let Monde {").and_then(|x| x.1.split_once("} = self")).map_or("", |x| x.0);
    monde.lines().filter(|l| !l.trim_start().starts_with("//")).flat_map(|l| l.split(',')).filter_map(|c| c.trim().strip_suffix(": _")).map(String::from).collect()
}
fn surveillees(t: &str) -> BTreeSet<String> {
    let monde = t.split_once("let Monde {").and_then(|x| x.1.split_once("} = self")).map_or("", |x| x.0);
    monde.lines().filter(|l| !l.trim_start().starts_with("//")).flat_map(|l| l.split(',')).map(str::trim).filter(|c| !c.is_empty() && !c.contains(':')).map(String::from).collect()
}
fn empreintes(t: &str) -> Vec<&str> { t.lines().map(str::trim).filter(|l| l.starts_with("const TEMOIN")).collect() }
fn permissions(t: &str) -> usize { t.lines().map(str::trim).filter(|l| l.starts_with("#[allow(") || l.starts_with("#![allow(") || l.contains("= \"allow\"") && !l.contains("starts_with")).count() }
/// Les ordres qu'aucun robot n'a à essayer.
fn jamais(t: &str) -> BTreeSet<String> { t.lines().filter(|l| l.starts_with("const JAMAIS")).flat_map(|l| l.split('"').skip(1).step_by(2)).map(String::from).collect() }

/// Tout ce qui s'est desserré entre deux états des mêmes fichiers : (chemin, avant, après). La clé, puis ce qui s'est passé.
fn relachements(fichiers: &[(String, String, String)]) -> Vec<(String, String)> {
    let mut v = vec![];
    let tous = |f: &dyn Fn(&str) -> BTreeSet<String>, apres: bool| fichiers.iter().filter(|x| x.0.ends_with(".rs")).flat_map(|x| f(if apres { &x.2 } else { &x.1 })).collect::<BTreeSet<_>>();
    for (chemin, avant, apres) in fichiers {
        if chemin.starts_with("examples/") {
            let ici = bornes(apres);
            for (quoi, (a, b)) in bornes(avant) {
                match ici.get(&quoi) {
                    None => v.push((quoi.clone(), format!("la mesure « {quoi} » a disparu de {chemin}"))),
                    Some(&(c, d)) if c < a || d > b => v.push((quoi.clone(), format!("« {quoi} » allait de {a} à {b}, va de {c} à {d}"))),
                    _ => {}
                }
            }
            for o in jamais(apres).difference(&jamais(avant)) { v.push((o.clone(), format!("plus aucun robot n'a à essayer l'ordre {o}"))); }
        }
        let vues = empreintes(avant);
        if !vues.is_empty() && vues != empreintes(apres) { v.push(("empreintes".into(), format!("les empreintes de {chemin} ont changé : l'histoire ou les règles ne sont plus les mêmes"))); }
        if permissions(apres) > permissions(avant) { v.push((chemin.clone(), format!("{chemin} éteint un avertissement de plus"))); }
        if chemin == "clippy.toml" { for l in avant.lines().filter(|l| l.contains("path = ") && !apres.contains(l.split(", reason").next().unwrap_or(l))) { let nom = l.split('"').nth(1).unwrap_or(l); v.push((nom.into(), format!("{nom} n'est plus interdit"))); } }
        if chemin == "src/modele/lois.rs" { for c in surveillees(avant).intersection(&dispenses(apres)) { v.push((c.clone(), format!("la loi des vivants ne regarde plus « {c} »"))); } }
    }
    for (marque, quoi) in [("#[test]", "l'essai"), ("#[kani::proof]", "la preuve")] {
        let f = |t: &str| fonctions(t, marque);
        for e in tous(&f, false).difference(&tous(&f, true)) { v.push((e.clone(), format!("{quoi} {e} a disparu"))); }
    }
    let f = |t: &str| fonctions(t, "#[ignore");
    for e in tous(&f, true).difference(&tous(&f, false)) { v.push((e.clone(), format!("l'essai {e} ne se joue plus"))); }
    v
}

/// « Garde-fou : lequel, pourquoi ». Le pourquoi ne peut pas être vide.
fn aveux(messages: &str) -> Vec<&str> { messages.lines().filter_map(|l| l.trim().strip_prefix("Garde-fou : ")).map(str::trim).collect() }
fn explique(cle: &str, aveux: &[&str]) -> bool { aveux.iter().any(|a| a.to_lowercase().split_once(&cle.to_lowercase()).is_some_and(|(_, r)| r.split_whitespace().count() >= 3)) }

/// Ce que CLAUDE.md cite et qui n'existe pas, ou ce qu'il a de trop.
fn consignes(t: &str, existe: &dyn Fn(&str) -> bool) -> Vec<String> {
    let n = t.split_whitespace().count();
    let mut v = if n > MOTS { vec![format!("CLAUDE.md fait {n} mots, pour {MOTS} au plus : ce que dit déjà l'en-tête d'un fichier n'a rien à y faire")] } else { vec![] };
    let hors_code: String = t.split("```").step_by(2).collect();
    let cites = hors_code.split('`').skip(1).step_by(2).chain(hors_code.split("](").skip(1).filter_map(|x| x.split(')').next()));
    for c in cites.filter(|c| c.contains('/') && !c.contains([' ', '*', '{', '<', ':']) && !c.starts_with(['.', '-', '/']) || c.ends_with(".md") && !c.contains([' ', ':', '*'])) {
        if !existe(c.trim_end_matches('/')) { v.push(format!("CLAUDE.md cite {c}, qui n'existe pas")); }
    }
    v
}

fn verifier(base: Option<&str>) -> Result<Vec<String>, String> {
    let base = git(&["merge-base", base.unwrap_or("origin/main"), "HEAD"])?.trim().to_string();
    let lire = |rev: &str, f: &str| git(&["show", &format!("{rev}:{f}")]).unwrap_or_default();
    let fichiers: Vec<(String, String, String)> = git(&["diff", "--name-only", "--no-renames", &base, "HEAD"])?.lines().filter(|f| f.ends_with(".rs") || f.ends_with(".toml")).map(|f| (f.into(), lire(&base, f), lire("HEAD", f))).collect();
    let messages = git(&["log", "--format=%B", &format!("{base}..HEAD")])?;
    let aveux = aveux(&messages);
    let mut fautes = vec![];
    for (cle, quoi) in relachements(&fichiers) {
        if explique(&cle, &aveux) { println!("  dit et expliqué : {quoi}"); } else { fautes.push(format!("{quoi}\n    si c'est voulu, dans le message d'un commit : Garde-fou : {cle}, POURQUOI")); }
    }
    let tous = git(&["ls-tree", "-r", "-t", "--name-only", "HEAD"])?;
    let tous: BTreeSet<&str> = tous.lines().collect();
    fautes.extend(consignes(&lire("HEAD", "CLAUDE.md"), &|c| tous.contains(c)));
    Ok(fautes)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r = if a.first().is_some_and(|x| x == "notes") {
        git(&["describe", "--tags", "--abbrev=0"]).and_then(|t| git(&["log", "--reverse", "--format=%B", &format!("{}..HEAD", t.trim())])).map(|m| { for l in aveux(&m) { println!("- {l}"); } vec![] })
    } else { verifier(a.first().map(String::as_str)) };
    match r {
        Ok(v) if v.is_empty() => {}
        Ok(v) => { eprintln!("Un garde-fou se desserre sans le dire :\n  {}", v.join("\n  ")); std::process::exit(1); }
        Err(e) => { eprintln!("{e}"); std::process::exit(2); }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn vu(chemin: &str, avant: &str, apres: &str) -> Vec<String> { relachements(&[(chemin.into(), avant.into(), apres.into())]).into_iter().map(|x| x.0).collect() }

    #[test]
    fn une_borne_elargie_se_voit_une_borne_resserree_non() {
        let m = |t: &str| format!("    m(\"prêtres (%)\", {t}, (2.0, 15.0)),");
        assert_eq!(vu("examples/sante.rs", &m("(0.0, 20.0)"), &m("(0.0, 25.0)")), ["prêtres (%)"]);
        assert_eq!(vu("examples/sante.rs", &m("(3.0, SANS_FIN)"), &m("(2.0, SANS_FIN)")), ["prêtres (%)"]);
        assert!(vu("examples/sante.rs", &m("(0.0, 20.0)"), &m("(1.0, 18.0)")).is_empty());
        assert_eq!(vu("examples/sante.rs", &m("(0.0, 20.0)"), ""), ["prêtres (%)"]);
        let e = |n: i32, p: &str| format!("        Vie::Sage => Bornes {{ morts: (0, {n}), a_terre: (0, 25), premier_jour: 5, affames: 5, paliers: Some([(8, 25), {p}]) }},");
        assert_eq!(vu("examples/equilibre.rs", &e(10, "(15, 60)"), &e(12, "(15, 70)")), ["Sage morts", "Sage palier 2"]);
    }

    /// Le contrôle ne vaut que s'il lit vraiment les bornes d'aujourd'hui.
    #[test]
    fn les_bornes_du_projet_se_lisent_toutes() {
        let sante = include_str!("sante.rs");
        let n: usize = sante.split_once("const MESURES: [Mesure; ").and_then(|x| x.1.split_once(']')).and_then(|x| x.0.parse().ok()).unwrap();
        assert_eq!(bornes(sante).len(), n);
        let e = include_str!("equilibre.rs");
        assert_eq!(bornes(e).len(), 4 * e.matches(" => Bornes {").count() + 3);
        assert_eq!(jamais(e).len(), 4);
        assert_eq!(empreintes(include_str!("../tests/invariants.rs")).len() + empreintes(include_str!("../tests/bulle/parties.rs")).len(), 2);
        assert!(surveillees(include_str!("../src/modele/lois.rs")).contains("captifs"));
    }

    #[test]
    fn un_essai_qui_part_ou_qu_on_endort_se_voit() {
        let t = "#[test]\nfn un() {}\n#[test]\nfn deux() {}";
        assert_eq!(vu("tests/a.rs", t, "#[test]\nfn un() {}"), ["deux"]);
        assert_eq!(vu("tests/a.rs", t, "#[test]\nfn un() {}\n#[test]\n#[ignore]\nfn deux() {}"), ["deux"]);
        assert_eq!(vu("src/a.rs", "", "#[allow(dead_code)]\nfn a() {}"), ["src/a.rs"]);
        assert_eq!(vu("tests/invariants.rs", "const TEMOINS: [u64; 1] = [1];", "const TEMOINS: [u64; 1] = [2];"), ["empreintes"]);
        // Un essai qui change de fichier n'a pas disparu.
        assert!(relachements(&[("a.rs".into(), t.into(), String::new()), ("b.rs".into(), String::new(), t.into())]).is_empty());
    }

    #[test]
    fn il_faut_dire_lequel_et_pourquoi() {
        let a = aveux("fix: x\n\nGarde-fou : empreintes, un geôlier mort ne compte plus ses clés\nGarde-fou : Sage morts");
        assert!(explique("empreintes", &a) && !explique("Sage morts", &a) && !explique("deux", &a));
    }

    #[test]
    fn les_consignes_ne_citent_que_ce_qui_existe() {
        let existe = |c: &str| c == "src/alea.rs";
        assert!(consignes("`src/alea.rs`, `examples/*.rs`, [ici](src/alea.rs)", &existe).is_empty());
        assert_eq!(consignes("`src/parti.rs`", &existe).len(), 1);
        assert_eq!(consignes(&"mot ".repeat(MOTS + 1), &existe).len(), 1);
    }
}
