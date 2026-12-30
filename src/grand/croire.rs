//! La carte qu'on croit. Ce qu'un village sait du monde, il le tient de quelqu'un : un berger né ailleurs et venu se marier, un soldat rentré à pied. Si plus personne n'est venu d'Orval depuis trente ans, on y croit vivant un roi mort depuis trente ans.
//!
//! Repères : `Loupe::croire()` cherche dans le registre qui est arrivé là, quand et par quel chemin, et range, lieu par lieu, les jours où l'on en a eu des nouvelles. `vu()` dit de quand date ce qu'on croit d'un lieu ; la page compte pareil (`web/croire.js`). `ce_qu_on_croit()` compare au vrai et en fait une page.

use super::ames::*;
use super::des::ensemble;
use super::dits::{clair, de, lettres, majuscule, milliers, nom_de};
use super::evts::{Eid, NULLE_PART};
use super::fiches::{ans, combien, Fiche};
use super::fiefs::Titre;
use super::foyers::au_loin;
use super::loupe::Loupe;
use super::registre::Vie;
use super::vue::{js, liste, Paquet};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// Comment on l'a su.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Sorte {
    /// Né là-bas, et venu vivre ici.
    Venu,
    /// Rentré d'une bataille.
    Soldat,
    /// Il n'a fait que passer, en venant vivre ici.
    Passe,
    /// Il y est passé en rentrant de la guerre.
    Marche,
}
impl Sorte {
    /// Celui qui y a vécu en sait plus que celui qui y a dormi.
    fn mieux(self, autre: Sorte) -> bool { (self as u8).min(2) < (autre as u8).min(2) }
}
/// Une nouvelle d'un lieu : quand on l'a eue, et de qui.
#[derive(Clone, Copy, Debug)]
pub struct Su { pub date: u16, pub qui: Aid, pub sorte: Sorte }
/// Quelqu'un qui est parti vivre ailleurs, et où il est vraiment allé.
pub struct Parti { pub date: u16, pub qui: Aid, pub lieu: u16, pub femme: bool, pub nom: String }

/// Tout ce qu'un lieu a su des autres, depuis toujours.
pub struct Croyance {
    pub c: usize,
    /// Pour chaque lieu, ce qu'on en a su, dans l'ordre.
    pub su: Vec<Vec<Su>>,
    pub partis: Vec<Parti>,
    /// D'où sont rentrés les soldats : qui, quand, et quelle bataille.
    pub retours: BTreeMap<(Aid, u16), Eid>,
    /// Pour chaque siècle, par où l'on arrive : de chaque lieu, le suivant sur le chemin d'ici.
    pub par: Vec<Vec<u16>>,
}

/// Une nouvelle de moins de trente mois est encore fraîche : on n'en note pas une autre.
const FRAIS: u16 = 30;
/// Au bout d'un siècle, plus personne ne se souvient de ce qu'on racontait.
pub const OUBLI: Date = 1200;

impl Croyance {
    /// La dernière fois qu'on a eu des nouvelles de ce lieu, si quelqu'un s'en souvient.
    pub fn su(&self, l: usize, d: Date) -> Option<Su> {
        let v = &self.su[l];
        v.partition_point(|x| x.date as Date <= d).checked_sub(1).map(|k| v[k]).filter(|x| d - (x.date as Date) < OUBLI)
    }
}

impl Loupe {
    fn debout(&self, l: usize, d: Date) -> bool { let x = &self.t.lieux[l]; x.fonde <= d && x.mort.is_none_or(|m| m > d) }

    /// Qui est venu vivre là, qui est rentré d'une bataille, qui est parti. Le registre se lit une fois, en entier.
    pub fn croire(&self, c: usize) -> Croyance {
        enum Trace { Enfant(Aid, u16), Venu(Aid, Vie), Parti(Aid, Vie, u16) }
        let (t, ici) = (&self.t, c as u16);
        let (mut enfants, mut venus, mut partis) = (vec![], vec![], vec![]);
        for x in self.relire(0..t.registre.seaux(), |p, v, r| {
            if v.lieu_ne == ici { for q in [v.mere, v.pere] { if q != 0 { r.push(Trace::Enfant(q, v.ne)); } } }
            let la = if v.vit() { self.chez(p).unwrap_or(v.lieu_ne) } else { v.lieu_mort };
            if la == v.lieu_ne || la != ici && v.lieu_ne != ici || la == NULLE_PART || v.age(t.date) < 15 || au_loin(v.fin) { return; }
            r.push(if la == ici { Trace::Venu(p, *v) } else { Trace::Parti(p, *v, la) });
        }) { match x { Trace::Enfant(q, d) => enfants.push((q, d)), Trace::Venu(p, v) => venus.push((p, v)), Trace::Parti(p, v, l) => partis.push((p, v, l)) } }
        // Personne n'a noté le jour où ils sont arrivés : c'était un peu avant leur premier enfant, ou vers vingt ans.
        enfants.sort_unstable();
        enfants.dedup_by_key(|x| x.0);
        let fin = |v: &Vie| if v.vit() { t.date as u16 } else { v.mort };
        let arrive = |p: Aid, v: &Vie| { let tot = v.ne + 14 * 12; enfants.binary_search_by_key(&p, |x| x.0).map_or(v.ne + 19 * 12, |k| enfants[k].1.saturating_sub(10)).clamp(tot, fin(v).max(tot)) };
        let mut temoins: Vec<(u16, Sorte, Aid, u16)> = venus.iter().map(|(p, v)| (arrive(*p, v), Sorte::Venu, *p, v.lieu_ne)).collect();
        // D'une bataille, il suffit qu'un seul rentre.
        let mut batailles: Vec<_> = t.batailles.iter().filter(|b| b.camps.iter().any(|c| c.liste.iter().any(|s| s.lieu == ici))).collect();
        let mut retours = BTreeMap::new();
        for x in ensemble(1 << 30, &mut batailles, |_, b| {
            let d = t.evts[b.evt as usize].date;
            b.camps.iter().flat_map(|c| &c.liste).filter(|s| s.lieu == ici).find(|s| self.vie(s.id).is_some_and(|v| v.vit() || v.mort as Date > d + 2)).map(|s| (d as u16 + 1, s.id, b.lieu, b.evt))
        }).into_iter().flatten() { temoins.push((x.0, Sorte::Soldat, x.1, x.2)); retours.insert((x.1, x.0), x.3); }
        temoins.sort_unstable();

        // Les chemins de chaque siècle : on passe par des villages avant d'arriver.
        let fonde = t.lieux[c].fonde;
        let mut siecles: Vec<Date> = (0..=(t.date - DEBARQUEMENT) / 1200).map(|k| (DEBARQUEMENT + k * 1200 + 600).max(fonde).min(t.date - 1)).collect();
        let par: Vec<Vec<u16>> = ensemble(1 << 30, &mut siecles, |_, &mut d| self.courir(c, d).par);
        let mut cases: BTreeMap<u32, Vec<u16>> = BTreeMap::new();
        for (l, x) in t.lieux.iter().enumerate() { cases.entry(x.case).or_default().push(l as u16); }
        let mut su: Vec<Vec<Su>> = vec![vec![]; t.lieux.len()];
        let noter = |su: &mut Vec<Vec<Su>>, l: u16, x: Su| {
            let v = &mut su[l as usize];
            let neuf = self.debout(l as usize, x.date as Date) && v.last().is_none_or(|y| x.date >= y.date + FRAIS || x.sorte.mieux(y.sorte) && x.date >= y.date + 6);
            if neuf { v.push(x); }
            neuf
        };
        for (date, sorte, qui, de) in temoins {
            if de as usize >= t.lieux.len() || !noter(&mut su, de, Su { date, qui, sorte }) { continue; }
            let passe = Su { date, qui, sorte: if sorte == Sorte::Soldat { Sorte::Marche } else { Sorte::Passe } };
            // Il connaît ses voisins, et ceux chez qui il a dormi.
            for i in t.alentour(t.lieux[de as usize].case as usize, 3) { for &j in cases.get(&(i as u32)).into_iter().flatten() { if j != de { noter(&mut su, j, passe); } } }
            let vers = &par[((date as Date - DEBARQUEMENT).max(0) / 1200) as usize];
            let mut x = de;
            for _ in 0..600 { let y = vers[x as usize]; if y == NULLE_PART || y == ici || y == x { break; } x = y; noter(&mut su, x, passe); }
        }

        // Ceux qui sont partis loin. Un par endroit et par génération : les autres ont fait pareil.
        let mut vus = BTreeSet::new();
        let mut partis: Vec<(u16, Aid, u16, Vie)> = partis.into_iter().map(|(p, v, l)| ((v.ne + 19 * 12).min(fin(&v)), p, l, v)).collect();
        partis.sort_unstable_by_key(|x| (x.0, x.1));
        partis.retain(|&(d, _, l, _)| { let k = t.lieux[l as usize].case as usize; let (x, y) = t.carte.ou(k); t.carte.distance(t.lieux[c].case as usize, k) >= 60 && vus.insert((d / 240, x / 8, y / 8)) });
        let partis = partis.into_iter().map(|(date, qui, lieu, v)| Parti { date, qui, lieu, femme: v.femme(), nom: if t.figures.contains_key(&qui) { t.nom(qui) } else { nom_de(&v) } }).collect();
        Croyance { c, su, partis, retours, par }
    }

    /// Jusqu'où l'on va soi-même, en kilomètres : au marché d'à côté pour un village, plus loin pour une grande ville.
    pub fn pres(&self, c: usize, d: Date) -> i32 { 14 + self.gens_en(c, d).isqrt() as i32 * 35 / 100 }
    /// De quand date ce qu'on croit de chaque lieu, et qui l'a raconté. Rien : on n'en a jamais entendu parler, ou plus personne ne s'en souvient.
    pub fn vu(&self, q: &Croyance, d: Date) -> Vec<Option<(Date, Option<Su>)>> {
        let t = &self.t;
        let (pres, terres, ici) = (self.pres(q.c, d), t.terres_en(d), t.lieux[q.c].case as usize);
        // Une capitale compte ses terres chaque hiver.
        let mien = Some(terres[q.c]).filter(|&f| f != NULLE_PART && t.fiefs[f as usize].siege as usize == q.c);
        (0..t.lieux.len()).map(|l| {
            let km = t.carte.distance(ici, t.lieux[l].case as usize);
            if km <= pres { return Some((d - km / 8, None)); }
            if mien.is_some_and(|f| terres[l] == f) { return Some((d - d % 12 - 1, None)); }
            q.su(l, d).map(|x| (x.date as Date, Some(x)))
        }).collect()
    }

    /// Ce qu'on y croit, et ce qui est.
    pub fn ce_qu_on_croit(&self, q: &Croyance, d: Date) -> Fiche {
        let t = &self.t;
        let c = q.c as u16;
        // Personne n'y croyait rien avant qu'on s'y installe ; après le départ du dernier, il reste sa dernière carte.
        let d = d.min(t.lieux[q.c].mort.map_or(Date::MAX, |m| m - 1)).max(t.lieux[q.c].fonde + 1);
        let vu = self.vu(q, d);
        let ici = t.lieux[q.c].case as usize;
        let km = |l: usize| t.carte.distance(ici, t.lieux[l].case as usize);
        let mut f = Fiche::new(format!("Le monde, vu {}", t.de_l(c)), format!("Ce qu'on y croit en {}", an(d)));
        (f.lieu, f.date) = (Some(c), Some(d));
        let connus: Vec<usize> = (0..vu.len()).filter(|&l| vu[l].is_some_and(|x| self.debout(l, x.0))).collect();
        let (vrais, morts) = ((0..vu.len()).filter(|&l| self.debout(l, d)).count(), connus.iter().filter(|&&l| !self.debout(l, d)).count());
        f.fort(format!("On y connaît {}. Il y en a {}.{}", combien(connus.len() as i64, "village", "villages"), milliers(vrais as i64), match morts { 0 => String::new(), 1 => " Parmi ceux qu'on connaît, un n'existe plus.".into(), n => format!(" Parmi ceux qu'on connaît, {} n'existent plus.", milliers(n as i64)) }));
        // Chaque témoin, le jour où il est arrivé, et les villages dont on ne sait rien sans lui.
        let mut par: BTreeMap<(Aid, u16), Vec<usize>> = BTreeMap::new();
        for &l in &connus { if let Some((_, Some(x))) = vu[l] { par.entry((x.qui, x.date)).or_default().push(l); } }
        let bataille = |k: &(Aid, u16)| q.retours.get(k).copied();
        // D'où il venait, vraiment.
        let origine = |k: &(Aid, u16)| bataille(k).map_or_else(|| self.vie(k.0).map_or(q.c, |v| v.lieu_ne as usize), |e| t.evts[e as usize].lieu as usize);
        let venu = |k: &(Aid, u16)| {
            let v = self.vie(k.0).unwrap_or_default();
            if let Some(e) = bataille(k) { return format!("{} est rentré {} en {}", t.jp(k.0), de(&t.appeler(e)), an(k.1 as Date)); }
            format!("{}, {}, est venu{} {} en {}, à {}", t.jp(k.0), v.metier.nom(v.femme()), if v.femme() { "e" } else { "" }, t.de_l(origine(k) as u16), an(k.1 as Date), ans(self.vecu(k.0, &v, k.1 as Date)))
        };
        if !par.is_empty() { f.dire(format!("Ce qu'on sait de plus loin que le marché, on le tient de {}.", combien(par.keys().map(|k| k.0).collect::<BTreeSet<_>>().len() as i64, "personne", "personnes"))); }
        if let Some(k) = par.keys().max_by_key(|k| (km(origine(k)), Reverse(**k))) { let l = origine(k); f.dire(format!("Pour eux, le monde finit à {} kilomètres, {}. {}.", milliers(km(l) as i64), t.a_l(l as u16), majuscule(&venu(k)))); }

        // Ce qui n'est plus vrai.
        let selon = |x: Option<Su>| x.map_or(String::new(), |x| format!(" (d'après {}, en {})", t.jp(x.qui), an(x.date as Date)));
        let mut faux: Vec<(i64, u8, String)> = vec![];
        for k in 0..t.fiefs.len() {
            let s = t.fiefs[k].siege as usize;
            let Some((quand, x)) = vu[s] else { continue };
            if t.fiefs[k].fonde > quand || d - quand < 12 { continue; }
            let Some(e) = t.etat_en(k as u16, quand).filter(|e| e.tete as usize == k && e.titre >= Titre::Comte && e.date <= quand) else { continue };
            let gens = (e.gens as i64).max(500).isqrt();
            if let Some(m) = t.fiefs[k].mort.filter(|&m| m > quand && m <= d) { faux.push((gens * (d - m) as i64 / 24, 1, format!("On craint encore {}. Il n'en reste rien depuis {}.{}", t.jf_en(k as u16, quand), an(m), selon(x)))); continue; }
            let Some(v) = self.vie(e.seigneur).filter(|v| e.seigneur != 0 && !v.vit() && (v.mort as Date) < d - 12) else { continue };
            let e_ = if v.femme() { "e" } else { "" };
            let n = (d - v.mort as Date) / 12;
            let fin = t.finit(&v);
            let fin = fin.strip_prefix("morte ").or(fin.strip_prefix("mort ")).unwrap_or(&fin);
            faux.push((gens * n as i64 / 2, 0, format!("{} règne {}. {} est mort{e_} depuis {}, {fin}.{}", majuscule(&t.titre_et_nom(e.seigneur)), t.a_l(s as u16), if v.femme() { "Elle" } else { "Il" }, if n == 1 { "un an".into() } else { format!("{} ans", lettres(n)) }, selon(x))));
        }
        for &l in &connus {
            let (quand, x) = vu[l].unwrap();
            let (g, h) = (t.gens_en(l, quand) as i64, t.gens_en(l, d) as i64);
            let nom = t.jl(l as u16);
            if let Some(m) = t.lieux[l].mort.filter(|&m| m <= d) { faux.push((g.isqrt() * (d - m) as i64 / 12, 2, format!("{nom} a {}. Il n'y a plus personne depuis {}.{}", combien(g, "habitant", "habitants"), an(m), selon(x)))); }
            else if g >= 1200 && h * 2 < g { faux.push(((g - h).isqrt() * 6, 3, format!("{nom} a {} habitants. Il en reste {}.{}", milliers(g), milliers(h), selon(x)))); }
            else if h >= 2500 && g * 4 < h { faux.push(((h - g).isqrt() * 6, 4, format!("{nom} est un village de {}. Il y vit {} personnes.{}", combien(g, "habitant", "habitants"), milliers(h), selon(x)))); }
        }
        faux.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.2.cmp(&b.2)));
        let mut combien_de = [0; 5];
        faux.retain(|x| { combien_de[x.1 as usize] += 1; combien_de[x.1 as usize] <= [4, 2, 3, 2, 2][x.1 as usize] });
        f.liste("Ce qu'on y croit encore", faux.into_iter().map(|x| x.2).collect());

        // Ce qu'ils ignorent.
        let mut grands: Vec<(u32, u16)> = (0..t.fiefs.len()).filter(|&k| t.fiefs[k].fonde <= d && t.fiefs[k].mort.is_none_or(|m| m > d) && vu[t.fiefs[k].siege as usize].is_none()).filter_map(|k| t.etat_en(k as u16, d).filter(|e| e.tete as usize == k && e.titre >= Titre::Comte).map(|e| (e.gens, k as u16))).collect();
        grands.sort_unstable_by_key(|x| (Reverse(x.0), x.1));
        let mut ignore: Vec<String> = grands.iter().take(4).map(|x| format!("{}, {} personnes", majuscule(&t.jf_en(x.1, d)), milliers(x.0 as i64))).collect();
        if let Some(&(quand, case)) = t.annales.verre.first().filter(|x| x.0 <= d) {
            let pres = (0..vu.len()).filter(|&l| t.lieux[l].fonde <= quand).min_by_key(|&l| (t.carte.distance(case as usize, t.lieux[l].case as usize), l));
            if let Some(l) = pres.filter(|&l| vu[l].is_none_or(|x| x.0 < quand)) { ignore.push(format!("Le Verre. Il avance depuis {}, {}", an(quand), t.de_l(l as u16).replacen("de ", "à partir de ", 1).replacen("d'", "à partir d'", 1).replacen("du ", "à partir du ", 1))); }
        }
        if let Some(l) = (0..vu.len()).filter(|&l| vu[l].is_none() && self.debout(l, d)).min_by_key(|&l| (km(l), l)) { ignore.push(format!("{}, à {} kilomètres d'ici. Personne n'en est jamais venu", t.jl(l as u16), milliers(km(l) as i64))); }
        f.liste("Ce dont ils n'ont jamais entendu parler", ignore.into_iter().map(|s| s + ".").collect());

        // Ceux qui ont apporté le monde sur leur dos.
        let mut qui: Vec<(&(Aid, u16), usize)> = par.iter().map(|(k, x)| (k, x.len())).collect();
        qui.sort_by_key(|x| (Reverse(x.1), x.0));
        // Pas plus de trois soldats, pas plus de quatre voisins : les deux racontent un autre monde.
        let mut n = [0; 2];
        qui.retain(|x| { let k = bataille(x.0).is_some() as usize; n[k] += 1; n[k] <= [4, 3][k] });
        f.liste("Ceux qui l'ont raconté", qui.into_iter().take(6).map(|(k, n)| format!("{}. Sans {}, on ne saurait rien de {}.", majuscule(&venu(k)), if self.vie(k.0).is_some_and(|v| v.femme()) { "elle" } else { "lui" }, combien(n as i64, "village", "villages"))).collect());

        // Et ceux qu'on attend.
        let mut loin: Vec<&Parti> = q.partis.iter().filter(|x| (d - 50 * 12..d).contains(&(x.date as Date)) && vu[x.lieu as usize].is_none_or(|y| y.0 < x.date as Date)).collect();
        loin.sort_by_key(|x| (Reverse(km(x.lieu as usize)), x.qui));
        let v: Vec<String> = loin.into_iter().take(5).filter_map(|x| Some(format!("{} est parti{} en {}. {}.", t.jp(x.qui), if x.femme { "e" } else { "" }, an(x.date as Date), majuscule(&self.destin(x.qui, &self.vie(x.qui)?))))).collect();
        f.liste("Partis, et l'on n'en sait pas plus", v);
        f
    }

    /// Qui l'a dit, et comment il le savait : ce qu'on lit en montrant un lieu du doigt.
    pub fn selon(&self, p: Aid, sorte: u32, date: Date) -> Option<String> {
        let v = self.vie(p)?;
        let (e, a) = (if v.femme() { "e" } else { "" }, an(date));
        let qui = format!("D'après {}, {}", self.t.jp(p), v.metier.nom(v.femme()));
        Some(match sorte {
            0 => format!("{qui}, né{e} là-bas et venu{e} vivre ici en {a}."),
            1 => format!("{qui}, rentré{e} d'une bataille en {a}."),
            2 => format!("{qui}, qui y est passé{e} en venant vivre ici, en {a}."),
            _ => format!("{qui}, qui y est passé{e} en rentrant de la guerre, en {a}."),
        })
    }

    /// De quoi dessiner cette carte à n'importe quelle date.
    pub fn croyance_en_colonnes(&self, q: &Croyance) -> Vec<u8> {
        let mut p = Paquet::default();
        p.dire("lieu", q.c.to_string());
        p.dire("a", js(&clair(&self.t.a_l(q.c as u16))));
        p.dire("oubli", OUBLI.to_string());
        let mut debut = vec![0u32];
        for v in &q.su { debut.push(debut.last().unwrap() + v.len() as u32); }
        p.longs("s_debut", debut);
        p.courts("s_date", q.su.iter().flatten().map(|x| x.date).collect());
        p.longs("s_qui", q.su.iter().flatten().map(|x| x.qui).collect());
        p.octets("s_sorte", q.su.iter().flatten().map(|x| x.sorte as u8).collect());
        p.courts("par", q.par.concat());
        p.courts("p_date", q.partis.iter().map(|x| x.date).collect());
        p.courts("p_lieu", q.partis.iter().map(|x| x.lieu).collect());
        p.longs("p_qui", q.partis.iter().map(|x| x.qui).collect());
        p.octets("p_e", q.partis.iter().map(|x| x.femme as u8).collect());
        p.dire("p_nom", liste(&q.partis, |x| js(&x.nom)));
        p.finir()
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    #[test]
    fn on_ne_croit_que_ce_que_quelqu_un_a_raconte() {
        let mut t = Terre::creer(2, Taille::Royaume, None).unwrap();
        for _ in 0..300 { t.passer_un_an(); }
        let w = Loupe::new(t);
        let d = w.date - 1;
        let vieux = || (0..w.lieux.len()).filter(|&l| w.lieux[l].vivant() && w.lieux[l].fonde < d - 1200);
        let (ville, village) = (vieux().max_by_key(|&l| w.lieux[l].ames.len()).unwrap(), vieux().min_by_key(|&l| w.lieux[l].ames.len()).unwrap());
        let connus: Vec<usize> = [ville, village].into_iter().map(|c| {
            let q = w.croire(c);
            for (l, v) in q.su.iter().enumerate() {
                assert!(v.windows(2).all(|x| x[0].date < x[1].date), "les nouvelles se suivent");
                for x in v {
                    assert!(w.debout(l, x.date as Date), "on ne raconte pas un village qui n'est pas là");
                    let v = w.vie(x.qui).unwrap();
                    assert!(v.age(x.date as Date) >= 14 && (v.vit() || v.mort >= x.date), "un mort ne raconte rien");
                    if x.sorte == Sorte::Venu { assert_eq!(v.lieu_ne as usize, l); }
                    if x.sorte == Sorte::Soldat { assert_eq!(w.evts[q.retours[&(x.qui, x.date)] as usize].lieu as usize, l); }
                }
            }
            assert!(q.partis.iter().all(|x| w.vie(x.qui).unwrap().lieu_ne as usize == c));
            // Chez soi on sait tout ; ailleurs, jamais plus que ce qui est arrivé.
            let vu = w.vu(&q, d);
            assert_eq!(vu[c].map(|x| x.0), Some(d));
            assert!(vu.iter().flatten().all(|x| x.0 <= d));
            let f = w.ce_qu_on_croit(&q, d).json();
            assert!(f.contains("On y connaît") && !f.contains("morte de vieillesse"));
            vu.iter().flatten().count()
        }).collect();
        assert!(connus[0] > connus[1], "une ville en sait plus qu'un hameau : {connus:?}");
        assert!(connus[1] < w.lieux.len() / 2, "un hameau ne connaît pas le monde : {connus:?} sur {}", w.lieux.len());
    }
}
