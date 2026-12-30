//! Chercher un nom : un lieu, un pays sous n'importe lequel de ses noms, quelqu'un dont on se souvient, ou n'importe qui parmi les millions du registre.
//!
//! Repères : `Index::faire()` range ce qui a laissé un nom ; `Loupe::homonymes()` relit le registre entier et rend tous ceux qui s'appelaient ainsi. `plier()` enlève les accents et les majuscules.

use super::ames::{an, Aid};
use super::dits::majuscule;
use super::fiches::PAGES;
use super::fiefs::PERSONNE;
use super::loupe::Loupe;
use super::noms;
use super::vue::{js, liste};
use std::cmp::Reverse;

/// « Éléonore d'Aiguës » devient « eleonore d'aigues ».
pub fn plier(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars().flat_map(|c| c.to_lowercase()) { match c { 'à' | 'â' | 'ä' => o.push('a'), 'é' | 'è' | 'ê' | 'ë' => o.push('e'), 'î' | 'ï' => o.push('i'), 'ô' | 'ö' => o.push('o'), 'ù' | 'û' | 'ü' => o.push('u'), 'ç' => o.push('c'), 'ñ' => o.push('n'), 'œ' => o.push_str("oe"), 'æ' => o.push_str("ae"), '’' => o.push('\''), '-' => o.push(' '), c => o.push(c) } }
    o
}

/// Une chose qui a un nom : ce nom plié, ce qu'on affiche, ce qu'on en dit, et ce qu'elle pèse.
struct Nom { plie: String, lettre: char, n: u32, nom: String, dit: String, poids: u32 }
pub struct Index { noms: Vec<Nom> }

impl Index {
    pub fn faire(w: &Loupe) -> Index {
        let t = &w.t;
        let mut v = vec![];
        let mut poser = |lettre: char, n: u32, nom: String, dit: String, poids: u32| v.push(Nom { plie: plier(&nom), lettre, n, nom, dit, poids });
        for (l, x) in t.lieux.iter().enumerate() { poser('l', l as u32, x.nom.clone(), if x.vivant() { w.genre_de_lieu(l).into() } else { format!("{}, vide en {}", w.genre_de_lieu(l), an(x.mort.unwrap_or(0))) }, x.faste.0); }
        // Un pays se trouve sous tous les noms qu'il a portés.
        for (f, etats) in t.annales.par_terre.iter().enumerate() {
            let mut dits: Vec<u32> = vec![];
            for &i in etats { let e = &t.annales.pays[i as usize]; if e.tete as usize != f || dits.contains(&e.nom) { continue; } dits.push(e.nom);
                // Trois pays ont pu porter ce nom : les années disent duquel il s'agit.
                let fin = etats.iter().map(|&j| &t.annales.pays[j as usize]).filter(|x| x.nom == e.nom && x.tete as usize == f).map(|x| an(x.date)).max().unwrap_or(0);
                poser('f', f as u32, t.annales.noms[e.nom as usize].clone(), if fin > an(e.date) { format!("{} – {fin}", an(e.date)) } else { format!("en {}", an(e.date)) }, 400 + e.gens / 2); }
        }
        for q in t.figures.values() { let n = w.traces(q.id).count() as u32; if n == 0 && q.fief == PERSONNE { continue; } poser('p', q.id, t.nom(q.id), if q.fief != PERSONNE { format!("{}, {}", q.titre.dire(q.femme), t.nom_alors(q.fief, q.mort.unwrap_or(t.date))) } else { format!("en {}", an(q.mort.unwrap_or(q.ne + 360))) }, 200 * q.titre as u32 + n * 40); }
        for (g, x) in t.guerres.iter().enumerate() { let morts = x.morts[0] + x.morts[1] + x.civils; if morts > 200 { poser('g', g as u32, w.nom_de_guerre(x), format!("en {}", an(x.debut)), morts); } }
        for (u, x) in t.peuples.iter().enumerate() { poser('u', u as u32, format!("les {}", x.nom), format!("depuis {}", an(x.ne)), 5000); }
        for (c, x) in t.foi.cultes.iter().enumerate() { poser('c', c as u32, x.nom.clone(), format!("depuis {}", an(x.ne)), 1000 + x.lieux); }
        // La réponse ne se trouve pas en la cherchant.
        for (k, p) in PAGES.iter().enumerate() { if p.0 != "masque" { poser('x', k as u32, p.1.into(), String::new(), 9000); } }
        Index { noms: v }
    }
    /// Les meilleurs d'abord : ceux qui commencent ainsi, puis les plus lourds.
    pub fn chercher(&self, q: &str) -> String {
        let q = plier(q.trim());
        if q.len() < 2 { return "[]".into(); }
        let mut v: Vec<(u32, Reverse<u32>, usize)> = self.noms.iter().enumerate().filter_map(|(i, x)| {
            let k = x.plie.find(&q)?;
            let rang = if x.plie == q { 0 } else if k == 0 { 1 } else if !x.plie.as_bytes()[k - 1].is_ascii_alphanumeric() { 2 } else { 3 };
            Some((rang, Reverse(x.poids), i))
        }).collect();
        v.sort_unstable();
        liste(v.into_iter().take(24), |(_, _, i)| { let x = &self.noms[i]; format!("[{},{}]", js(&format!("⟦{}{}|{}⟧", x.lettre, x.n, majuscule(&x.nom))), js(&x.dit)) })
    }
}

impl Loupe {
    /// Tous ceux qui se sont appelés ainsi, les plus anciens d'abord. Rend au plus `max` d'entre eux, et combien ils étaient. Il faut un prénom ; le nom peut n'être qu'un début.
    pub fn homonymes(&self, q: &str, max: usize) -> (Vec<Aid>, usize) {
        let q = plier(q.trim());
        let (p, f) = q.split_once(' ').unwrap_or((&q, ""));
        let prenoms: Vec<bool> = (0..=u16::MAX).map(|n| (n >> 8) < noms::STYLES as u16 && plier(noms::prenom(n)) == p).collect();
        if !prenoms.iter().any(|&x| x) { return (vec![], 0); }
        let familles: [Vec<bool>; 2] = [false, true].map(|femme| (0..=u16::MAX).map(|n| f.is_empty() || plier(&noms::famille(n, femme)).starts_with(f)).collect());
        let mut v = self.relire(0..self.t.registre.seaux(), |p, v, r| if prenoms[v.prenom as usize] && familles[v.femme() as usize][v.famille as usize] { r.push(p) });
        let tous = v.len();
        // S'ils sont trop, on en montre qui ont vécu, de tous les siècles.
        if tous > max { v.retain(|&p| self.t.registre.vie(p).is_some_and(|x| x.age(self.t.date) > 14)); let pas = v.len().div_ceil(max).max(1); v = v.into_iter().step_by(pas).collect(); }
        (v, tous)
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn les_accents_ne_genent_personne() { assert_eq!(plier("Éléonore d’Aiguës-Mortes"), "eleonore d'aigues mortes"); }
}
