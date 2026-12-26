//! L'observatoire : une page web autonome où la carte vit et où le temps défile, dans les deux sens.
//!
//! On regarde le monde chaque mois, de l'extérieur, et on ne note que ce qui change. Les règles n'en savent rien.

use crate::export::{couleurs, Plume};
use crate::modele::*;
use crate::sim;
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
}

pub struct Observatoire {
    pub w: Monde,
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
    pub fn observer(cfg: Config) -> Observatoire {
        let mois = cfg.annees * 12;
        let w = sim::creer(cfg);
        let mut o = Observatoire { vies: vec![], terres: w.lieux.iter().map(|_| vec![]).collect(), trone: vec![], guerres: vec![], w };
        o.regarder();
        for _ in 0..mois {
            o.w.avancer(1);
            o.regarder();
        }
        o
    }

    fn regarder(&mut self) {
        let (w, d) = (&self.w, self.w.date);
        let connus = self.vies.len();
        self.vies.resize_with(w.personnes.len(), Vie::default);
        for p in w.vivants.iter().copied().filter(|&p| p < connus).chain(connus..w.personnes.len()) {
            let (q, v) = (&w.personnes[p], &mut self.vies[p]);
            noter(&mut v.lieu, d, q.lieu);
            noter(&mut v.maison, d, q.maison);
            noter(&mut v.conjoint, d, q.conjoint);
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

    pub fn page(&self) -> String {
        let (avant, apres) = PAGE.split_once("/*DONNEES*/").expect("repère dans la page");
        format!("{MARQUE}\n{avant}{}{apres}", self.json())
    }

    pub fn ecrire(&self, fichier: &Path) -> Result<usize, String> {
        libre(fichier)?;
        let page = self.page();
        fs::write(fichier, &page).map_err(|e| format!("Écriture impossible : {e}"))?;
        Ok(page.len())
    }

    fn json(&self) -> String {
        let w = &self.w;
        let pl = Plume::new(w);
        let teintes = couleurs(w);
        let id = |x: Option<usize>| x.map_or("-1".into(), |v| v.to_string());
        let date = |x: Option<Date>| x.map_or("null".into(), |v| v.to_string());
        let mut o = format!("{{\"graine\":\"{}\",\"debut\":{},\"fin\":{}", w.cfg.graine, AN_DEBUT * 12, w.date);
        let _ = write!(o, ",\"trone\":{}", suivi(&self.trone, |m| m.to_string()));
        let _ = write!(o, ",\"lieux\":{}", liste(w.lieux.iter().enumerate(), |(i, l)| format!("{{\"n\":{},\"x\":{},\"y\":{},\"t\":\"{:?}\",\"v\":{:?},\"p\":{}}}",
            texte(&l.nom), l.x, l.y, l.terrain, l.voisins, suivi(&self.terres[i], |m| m.to_string()))));
        let _ = write!(o, ",\"maisons\":{}", liste(w.maisons.iter().enumerate(), |(i, m)| format!("{{\"n\":{},\"c\":\"{}\",\"s\":{},\"d\":{},\"f\":{},\"chefs\":{}}}",
            texte(w.nom_maison(i)), teintes[i], m.siege, m.fondee, date(m.eteinte), liste(&m.chefs, |(p, d)| format!("[{d},{p}]")))));
        let _ = write!(o, ",\"guerres\":{}", liste(w.guerres.iter().zip(&self.guerres), |(g, (camps, fin))| format!("{{\"n\":{},\"d\":{},\"f\":{},\"c\":{}}}",
            texte(&g.nom), g.debut, date(*fin), suivi(camps, |c| format!("{c:?}")))));
        // Des tableaux plutôt que des objets : il y en a des milliers.
        let _ = write!(o, ",\"gens\":{}", liste(w.personnes.iter().enumerate(), |(i, p)| {
            let v = &self.vies[i];
            format!("[{},{},{},{},{},{},{},{},{},{},{},{}]", texte(&w.nom(i)), w.femme(i) as u8, p.naissance, date(p.mort), texte(&pl.texte(&p.cause_mort, false)),
                texte(pl.metier(i)), id(p.pere), id(p.mere), suivi(&v.lieu, |l| l.to_string()), suivi(&v.maison, |m| id(*m)), suivi(&v.conjoint, |c| id(*c)),
                suivi(&v.but, |(k, x)| format!("[\"{k}\",{}]", id(*x))))
        }));
        let _ = write!(o, ",\"evts\":{}", liste(w.evts.iter().enumerate(), |(i, e)| {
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
