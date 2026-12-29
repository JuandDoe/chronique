//! L'observatoire : une page web autonome où la carte vit et où le temps défile, dans les deux sens.
//!
//! On regarde le monde chaque mois, de l'extérieur, et on ne note que ce qui change. Les règles n'en savent rien.
//!
//! `observatoire.rs` note ce qui change chaque mois, `observatoire.html` l'affiche, en direct ou dans un fichier.

use crate::export::{couleurs, Plume};
use crate::modele::*;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// Un état et la date où il commence.
type Suivi<T> = Vec<(Date, T)>;

/// Première ligne de la page : on n'écrase qu'un fichier qui la porte.
const MARQUE: &str = "<!-- observatoire de Chronique -->";
const PAGE: &str = include_str!("observatoire.html");
/// En dessous, un événement garde son titre mais pas son texte : la page reste légère.
const SEUIL_TEXTE: i32 = 10;

#[derive(Default)]
struct Vie {
    lieu: Suivi<Lid>,
    maison: Suivi<Option<Mid>>,
    conjoint: Suivi<Option<Pid>>,
    but: Suivi<(char, Option<Pid>)>,
    renom: Suivi<Option<Renom>>,
    liens: Suivi<Vec<(Pid, bool)>>,
    /// But, étapes franchies, échecs.
    projet: Suivi<Option<(Dessein, u8, u8)>>,
}

#[derive(Default)]
pub struct Observatoire {
    vies: Vec<Vie>,
    pub terres: Vec<Suivi<Mid>>,
    pub trone: Suivi<Mid>,
    /// Pour chaque guerre, les camps au fil du temps, puis sa fin.
    guerres: Vec<(Suivi<[Vec<Mid>; 2]>, Option<Date>)>,
}

fn noter<T: PartialEq>(v: &mut Suivi<T>, d: Date, x: T) {
    if v.last().is_none_or(|a| a.1 != x) { v.push((d, x)); }
}

impl Observatoire {
    pub fn new(w: &Monde) -> Observatoire {
        let mut o = Observatoire::default();
        o.regarder(w);
        o
    }

    /// Joue `n` mois en regardant chacun d'eux.
    pub fn avancer(&mut self, w: &mut Monde, n: i32) {
        for _ in 0..n {
            w.avancer(1);
            self.regarder(w);
        }
    }

    /// Note ce qui a changé depuis la dernière fois.
    pub fn regarder(&mut self, w: &Monde) {
        let d = w.date;
        let projets: std::collections::BTreeMap<Pid, _> = w.projets.iter().map(|k| (k.qui, (k.but, k.etape, k.echecs))).collect();
        self.terres.resize_with(w.lieux.len(), Vec::new);
        let connus = self.vies.len();
        self.vies.resize_with(w.personnes.len(), Vie::default);
        for p in w.vivants.iter().copied().filter(|&p| p < connus).chain(connus..w.personnes.len()) {
            let (q, v) = (&w.personnes[p], &mut self.vies[p]);
            noter(&mut v.lieu, d, q.lieu);
            noter(&mut v.maison, d, q.maison);
            noter(&mut v.conjoint, d, q.conjoint);
            noter(&mut v.renom, d, q.renom);
            noter(&mut v.liens, d, q.liens.iter().map(|k| (k.avec, k.ami)).collect());
            noter(&mut v.projet, d, projets.get(&p).copied());
            if w.adulte(p) {
                noter(&mut v.but, d, match q.but {
                    But::Pouvoir => ('p', None), But::Vengeance(x) => ('v', Some(x)), But::Amour(x) => ('a', Some(x)),
                    But::Devoir => ('d', None), But::Richesse => ('r', None), But::Survie => ('s', None),
                });
            }
        }
        for (l, v) in w.lieux.iter().zip(&mut self.terres) { noter(v, d, l.proprietaire); }
        noter(&mut self.trone, d, w.trone);
        self.guerres.resize_with(w.guerres.len(), Default::default);
        for (g, (camps, fin)) in w.guerres.iter().zip(&mut self.guerres) {
            if fin.is_some() { continue; }
            noter(camps, d, [g.attaque.clone(), g.defense.clone()]);
            if g.finie { *fin = Some(d); }
        }
    }

    /// La page entière. En direct, `etat` dit où en est la boucle de jeu, et la page demandera la suite.
    pub fn page(&self, w: &Monde, etat: Option<&str>) -> String {
        let (avant, apres) = PAGE.split_once("/*DONNEES*/").expect("repère dans la page");
        format!("{MARQUE}\n{avant}{}{apres}", self.donnees(w, None, etat))
    }

    pub fn ecrire(&self, w: &Monde, fichier: &Path) -> Result<usize, String> {
        libre(fichier)?;
        let page = self.page(w, None);
        fs::write(fichier, &page).map_err(|e| format!("Écriture impossible : {e}"))?;
        Ok(page.len())
    }

    /// Tout le monde, ou seulement ce qui a changé après une date et un nombre d'événements déjà connus.
    pub fn donnees(&self, w: &Monde, connu: Option<(Date, usize)>, etat: Option<&str>) -> String {
        let id = |x: Option<usize>| x.map_or("-1".into(), |v| v.to_string());
        let date = |x: Option<Date>| x.map_or("null".into(), |v| v.to_string());
        let mut o = format!("{{\"graine\":\"{0}\",\"id\":\"{0}-{1}-{2}\",\"debut\":{3},\"fin\":{4}", w.cfg.graine, w.cfg.population, env!("CARGO_PKG_VERSION"), AN_DEBUT * 12, w.date);
        if let Some(e) = etat { let _ = write!(o, ",\"etat\":{e}"); }
        if connu.is_some_and(|(d, _)| d >= w.date) { return o + "}"; }
        let (depuis, deja) = connu.unwrap_or((Date::MIN, 0));
        let pl = Plume::new(w);
        let teintes = couleurs(w);
        let _ = write!(o, ",\"trone\":{}", suivi(&self.trone, |m| m.to_string()));
        let _ = write!(o, ",\"lieux\":{}", liste(w.lieux.iter().enumerate(), |(i, l)| format!("{{\"n\":{},\"x\":{},\"y\":{},\"t\":\"{:?}\",\"v\":{:?},\"h\":{},\"p\":{}}}",
            texte(&l.nom), l.x, l.y, l.terrain, l.voisins, l.hameau.is_some(), suivi(&self.terres[i], |m| m.to_string()))));
        let _ = write!(o, ",\"fleuve\":{}", liste(w.trace_du_fleuve(), |(x, y)| format!("[{x},{y}]")));
        let _ = write!(o, ",\"maisons\":{}", liste(w.maisons.iter().enumerate(), |(i, m)| format!("{{\"n\":{},\"c\":\"{}\",\"s\":{},\"d\":{},\"f\":{},\"chefs\":{}}}",
            texte(w.nom_maison(i)), teintes[i], m.siege, m.fondee, date(m.eteinte), liste(&m.chefs, |(p, d)| format!("[{d},{p}]")))));
        let _ = write!(o, ",\"guerres\":{}", liste(w.guerres.iter().zip(&self.guerres), |(g, (camps, fin))| format!("{{\"n\":{},\"d\":{},\"f\":{},\"c\":{}}}",
            texte(&g.nom), g.debut, date(*fin), suivi(camps, |c| format!("{c:?}")))));
        // Des tableaux plutôt que des objets : il y en a des milliers.
        let change = |i: usize| {
            let v = &self.vies[i];
            fn neuf<T>(s: &Suivi<T>, d: Date) -> bool { s.last().is_some_and(|x| x.0 > d) }
            neuf(&v.lieu, depuis) || neuf(&v.maison, depuis) || neuf(&v.conjoint, depuis) || neuf(&v.but, depuis) || neuf(&v.renom, depuis) || neuf(&v.liens, depuis) || neuf(&v.projet, depuis) || w.personnes[i].mort.is_some_and(|m| m > depuis)
        };
        let _ = write!(o, ",\"gens\":{}", liste((0..w.personnes.len()).filter(|&i| change(i)), |i| {
            let (p, v) = (&w.personnes[i], &self.vies[i]);
            format!("[{i},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}]", texte(&w.nom(i)), w.femme(i) as u8, p.naissance, date(p.mort), texte(&pl.texte(&p.cause_mort, false)),
                texte(pl.metier(i)), id(p.pere), id(p.mere), suivi(&v.lieu, |l| l.to_string()), suivi(&v.maison, |m| id(*m)), suivi(&v.conjoint, |c| id(*c)),
                suivi(&v.but, |(k, x)| format!("[\"{k}\",{}]", id(*x))),
                suivi(&v.renom, |r| texte(r.map_or("", |r| r.surnom(w.femme(i))))),
                suivi(&v.liens, |k| liste(k, |(q, ami)| format!("[{q},{}]", *ami as u8))),
                suivi(&v.projet, |k| k.map_or("0".into(), |(but, etape, echecs)| format!("[{},{etape},{echecs}]", texte(&crate::export::majuscule(&pl.texte(&crate::sim::projets::intention(but), false)))))))
        }));
        let _ = write!(o, ",\"evts\":{}", liste(deja..w.evts.len(), |i| {
            let e = &w.evts[i];
            let mut ac: Vec<Pid> = vec![];
            for &(_, p) in &e.acteurs { if !ac.contains(&p) { ac.push(p); } }
            format!("[{},\"{:?}\",{},{},{},{},{ac:?},{:?}]", e.date, e.genre, e.lieu, e.poids, texte(&pl.titre(i)),
                if e.poids >= SEUIL_TEXTE { texte(&pl.texte(&e.texte, false)) } else { "\"\"".into() }, e.causes)
        }));
        o + "}"
    }
}

/// Peut-on écrire ici sans abîmer un fichier qui n'est pas à nous ?
pub fn libre(fichier: &Path) -> Result<(), String> {
    if !fichier.exists() || fs::read(fichier).is_ok_and(|t| t.starts_with(MARQUE.as_bytes())) { return Ok(()); }
    Err(format!("« {} » existe déjà et n'est pas un observatoire. Rien n'a été touché : choisis un autre --sortie.", fichier.display()))
}

fn liste<T>(v: impl IntoIterator<Item = T>, f: impl FnMut(T) -> String) -> String {
    format!("[{}]", v.into_iter().map(f).collect::<Vec<_>>().join(","))
}

fn suivi<T>(v: &Suivi<T>, f: impl Fn(&T) -> String) -> String {
    liste(v, |(d, x)| format!("[{d},{}]", f(x)))
}

/// Une chaîne JSON, sans rien qui puisse refermer la balise `<script>`.
fn texte(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => { o.push('\\'); o.push(c); }
            c if c < ' ' || c == '<' => { let _ = write!(o, "\\u{:04x}", c as u32); }
            c => o.push(c),
        }
    }
    o + "\""
}
