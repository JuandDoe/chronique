//! Ce qui couve : deux pays qui se touchent, et ce qu'ils ont sur le cœur. On y voit monter la rancune, de la vache au village brûlé, des années avant que quelqu'un prononce le mot de guerre.
//!
//! Repères : une `Rancune` dure tant que la charge notée chaque année (`annales.poudre`) ne redescend pas sous `COUVE`. `rancunes()` les range toutes, une fois ; `ce_qui_couve()` est la page d'une date, `fiche_de_deux_pays()` celle de deux voisins (jeton `k` : les deux numéros l'un derrière l'autre), `les_voisins()` la liste des pires. `fronts()` dit qui se bat contre qui, et de quand à quand.

use super::ames::{an, en_toutes_lettres, Date};
use super::dits::*;
use super::etincelles::AFFAIRES;
use super::evts::{Eid, Evt, Genre, NULLE_PART};
use super::fiches::{ans, combien, des_morts, Bloc, Fiche};
use super::fiefs::PERSONNE;
use super::loupe::Loupe;
use super::Terre;
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// Deux pays, le plus petit numéro d'abord.
type Deux = (u16, u16);
fn deux(a: u16, b: u16) -> Deux { (a.min(b), a.max(b)) }

/// Un accès de rancune, d'un premier mort jusqu'à ce qu'on n'y pense plus.
#[derive(Clone, Debug)]
pub struct Rancune {
    pub qui: Deux,
    pub de: Date,
    pub fin: Date,
    /// Le plus haut, et quand.
    pub haut: (i32, Date),
    /// Les guerres qu'elle a faites, et leur premier jour.
    pub guerres: Vec<(Date, u16)>,
    /// Les bagarres et les granges brûlées qui l'ont nourrie.
    pub affaires: Vec<Eid>,
}
impl Rancune {
    /// La prochaine guerre entre ces deux-là, si celle-ci y mène encore.
    fn apres(&self, d: Date) -> Option<(Date, u16)> { self.guerres.iter().copied().find(|g| g.0 > d) }
}
/// Deux terres qui se battent, de quand à quand. `Date::MAX` : encore.
#[derive(Clone, Copy, Debug)]
pub struct Front { pub guerre: u16, pub qui: Deux, pub debut: Date, pub fin: Date }

/// Ce qu'on voit au bord de deux pays, selon ce qu'ils ont sur le cœur.
fn mot(c: i32) -> &'static str {
    match c {
        ..60 => "on ne se salue plus à la foire", ..90 => "chacun compte ses vaches deux fois", ..130 => "on ferme les portes avant la nuit", ..200 => "on aiguise les faux, et ce n'est pas la saison",
        ..320 => "plus personne ne passe la limite seul", ..600 => "un rien suffirait", _ => "on n'attend qu'un prétexte, et il y en a tous les jours",
    }
}
/// Le nom d'un pays sans son titre : le royaume d'Orval est « Orval », l'empire des Gardois, « les Gardois ».
fn sans_titre(n: &str) -> String {
    [(" des ", "les "), (" du ", "le "), (" de ", ""), (" d'", "")].iter().filter_map(|&(m, a)| n.find(m).map(|i| (i, format!("{a}{}", &n[i + m.len()..])))).min().map_or(n.to_string(), |x| x.1)
}
/// Toutes commencent par « un » ou « une ».
fn affaire(x: &Evt) -> &'static str { AFFAIRES[if x.genre == Genre::Querelle { x.n[0] } else { x.n[1] } as usize % AFFAIRES.len()] }
fn tues(x: &Evt) -> i32 { if x.genre == Genre::Querelle { 1 } else { x.n[0] } }

impl Terre {
    /// Qui s'est battu contre qui. Les camps se vident à la paix : on les refait avec ceux qui s'y sont mis.
    pub fn fronts(&self) -> Vec<Front> {
        let mut v: BTreeMap<(u16, Deux), Front> = BTreeMap::new();
        let mut camps: Vec<[Vec<(u16, Date)>; 2]> = self.guerres.iter().map(|w| {
            let q = self.evts[w.evt as usize].trones;
            let mut c = w.camps.clone();
            for (c, t) in c.iter_mut().zip(q) { if t != PERSONNE && !c.contains(&t) { c.insert(0, t); } }
            c.map(|c| c.into_iter().map(|t| (t, w.debut)).collect())
        }).collect();
        for x in self.evts.iter().filter(|x| x.genre == Genre::Ralliement) {
            let Some(c) = camps.get_mut(x.n[0] as usize) else { continue };
            let (nouveau, chef) = (x.trones[0], x.trones[1]);
            for c in c { if c.iter().any(|t| t.0 == chef) { match c.iter_mut().find(|t| t.0 == nouveau) { Some(t) => t.1 = x.date, None => c.push((nouveau, x.date)) } } }
        }
        for (g, (w, c)) in self.guerres.iter().zip(&camps).enumerate() {
            for a in &c[0] { for b in &c[1] { if a.0 != b.0 { let qui = deux(a.0, b.0); v.insert((g as u16, qui), Front { guerre: g as u16, qui, debut: a.1.max(b.1), fin: w.fin.unwrap_or(Date::MAX) }); } } }
        }
        let mut v: Vec<Front> = v.into_values().collect();
        v.sort_by_key(|f| (f.debut, f.guerre, f.qui));
        v
    }
}

impl Loupe {
    /// Deux pays, avec un jeton qui mène à leur page.
    fn jk(&self, (a, b): Deux, d: Date) -> String { format!("⟦k{}|{} et {}⟧", (a as u32) << 16 | b as u32, majuscule(&sans_titre(&self.t.nom_alors(a, d))), sans_titre(&self.t.nom_alors(b, d))) }
    fn morts_de_guerre(&self, g: u16) -> i64 { let w = &self.t.guerres[g as usize]; (w.morts[0] + w.morts[1] + w.civils) as i64 }

    /// Tous les accès de rancune, dans l'ordre où ils commencent.
    pub fn rancunes(&self) -> &[Rancune] {
        self.couve.get_or_init(|| {
            let mut guerres: BTreeMap<Deux, Vec<(Date, u16)>> = BTreeMap::new();
            for (g, w) in self.t.guerres.iter().enumerate() { let q = self.t.evts[w.evt as usize].trones; guerres.entry(deux(q[0], q[1])).or_default().push((w.debut, g as u16)); }
            let mut affaires: BTreeMap<Deux, Vec<Eid>> = BTreeMap::new();
            for (e, x) in self.t.evts.iter().enumerate() { if matches!(x.genre, Genre::Querelle | Genre::Represailles) { affaires.entry(deux(x.trones[0], x.trones[1])).or_default().push(e as Eid); } }
            let mut ouvertes: BTreeMap<Deux, Rancune> = BTreeMap::new();
            let mut v = vec![];
            let neuve = |qui: Deux, d: Date| Rancune { qui, de: d, fin: d, haut: (0, d), guerres: vec![], affaires: vec![] };
            for &(d, a, b, c) in &self.t.annales.poudre {
                let x = ouvertes.entry((a, b)).or_insert_with(|| neuve((a, b), d));
                if d - x.fin > 12 { v.push(std::mem::replace(x, neuve((a, b), d))); }
                x.fin = d;
                if c > x.haut.0 { x.haut = (c, d); }
            }
            v.extend(ouvertes.into_values());
            // On note en décembre : ce qui a pris feu dans l'année, ou au printemps d'après, en vient aussi.
            for x in &mut v {
                x.guerres = guerres.get(&x.qui).into_iter().flatten().copied().filter(|g| (x.de - 11..=x.fin + 14).contains(&g.0)).collect();
                x.affaires = affaires.get(&x.qui).into_iter().flatten().copied().filter(|&e| (x.de - 24..=x.fin + 12).contains(&self.t.evts[e as usize].date)).collect();
            }
            v.sort_by_key(|x| (x.de, x.qui));
            v
        })
    }
    /// Ce qui couvait à cette date : la charge, et l'accès dont elle est. Les pires d'abord.
    pub fn couvait(&self, d: Date) -> Vec<(i32, &Rancune)> {
        let p = &self.t.annales.poudre;
        let v = &p[p.partition_point(|x| x.0 <= d - 12)..p.partition_point(|x| x.0 <= d)];
        let r: BTreeMap<Deux, &Rancune> = self.rancunes().iter().take_while(|x| x.de <= d).filter(|x| x.fin > d - 12).map(|x| (x.qui, x)).collect();
        let mut v: Vec<(i32, &Rancune)> = v.iter().filter_map(|&(_, a, b, c)| r.get(&(a, b)).map(|&r| (c, r))).collect();
        v.sort_by_key(|x| (Reverse(x.0), x.1.qui));
        v
    }
    /// Tout ce qui est arrivé entre deux pays.
    fn entre(&self, q: Deux) -> Vec<Eid> { self.t.evts.iter().enumerate().filter(|(_, x)| x.trones[0] != PERSONNE && x.trones[1] != PERSONNE && deux(x.trones[0], x.trones[1]) == q).map(|x| x.0 as Eid).collect() }

    /// Ce qui couve à une date. Eux ne savent pas la suite ; nous, si.
    pub fn ce_qui_couve(&self, d: Date) -> Fiche {
        let t = &self.t;
        let v = self.couvait(d);
        let mut f = Fiche::new("Ce qui couve", en_toutes_lettres(d));
        let bientot = v.iter().filter(|x| x.1.apres(d).is_some_and(|g| g.0 < d + 120)).count();
        if v.is_empty() { f.fort("Personne n'en veut à personne. Cela ne dure jamais."); return f; }
        f.fort(format!("{}. {}", majuscule(&combien(v.len() as i64, "frontière où l'on s'en veut", "frontières où l'on s'en veut")), match bientot { 0 => "Aucune ne prendra feu avant dix ans, et personne ne le sait.".into(), 1 => "Une seule prendra feu avant dix ans. Personne ne sait laquelle.".into(), n => format!("{} prendront feu avant dix ans. Personne ne sait lesquelles.", majuscule(&lettres(n as i32))) }));
        let en_guerre: BTreeMap<Deux, u16> = t.fronts().into_iter().filter(|w| w.debut <= d && w.fin > d).map(|w| (w.qui, w.guerre)).collect();
        f.blocs.push(Bloc::Braises(v.into_iter().take(18).map(|(c, r)| {
            let siennes: Vec<(Eid, &Evt)> = r.affaires.iter().map(|&e| (e, &t.evts[e as usize])).take_while(|x| x.1.date <= d).collect();
            let morts: i32 = siennes.iter().map(|x| tues(x.1)).sum();
            let mut s = if let Some(&g) = en_guerre.get(&r.qui) { format!("Ils se battent : {}.", self.jg(g)) } else { format!("{}.", majuscule(mot(c))) };
            if let Some(&(e, x)) = siennes.first() { s += &format!(" Cela vient d'⟦e{e}|{}⟧, en {}{}.", affaire(x), an(x.date), if morts > 1 { format!(" : {} morts depuis", lettres(morts)) } else { String::new() }); }
            if !en_guerre.contains_key(&r.qui) {
                s += &match r.apres(d) {
                    Some((q, g)) => format!(" {} : {}, {}.", majuscule(&match (q - d) / 12 { 0 => "avant un an".into(), 1 => "dans un an".into(), n => format!("dans {}", ans(n)) }), self.jg(g), des_morts(self.morts_de_guerre(g))),
                    None => match (r.fin - d) / 12 { n if n > 1 => format!(" On n'y pensera plus dans {}.", ans(n)), _ => " L'an prochain, on n'y pensera plus.".into() },
                };
            }
            (self.jk(r.qui, d), c, s)
        }).collect()));
        f
    }

    pub(super) fn fiche_de_deux_pays(&self, n: u32) -> Option<Fiche> {
        let t = &self.t;
        let q = deux((n >> 16) as u16, n as u16);
        if q.0 == q.1 || q.1 as usize >= t.fiefs.len() { return None; }
        let v = self.entre(q);
        let (debut, fin) = (v.first().map_or(t.date, |&e| t.evts[e as usize].date), v.last().map_or(t.date, |&e| t.evts[e as usize].date));
        let mut f = Fiche::new(clair(&self.jk(q, fin)), if an(debut) == an(fin) { format!("en {}", an(debut)) } else { format!("{} – {}", an(debut), an(fin)) });
        let querelles: Vec<Eid> = v.iter().copied().filter(|&e| t.evts[e as usize].genre == Genre::Querelle).collect();
        f.lieu = v.iter().rev().map(|&e| t.evts[e as usize].lieu).find(|&l| l != NULLE_PART);
        let guerres: Vec<u16> = (0..t.guerres.len()).filter(|&g| { let x = t.evts[t.guerres[g].evt as usize].trones; deux(x[0], x[1]) == q }).map(|g| g as u16).collect();
        let morts: i64 = guerres.iter().map(|&g| self.morts_de_guerre(g)).sum();
        let note: Vec<&Rancune> = self.rancunes().iter().filter(|x| x.qui == q).collect();
        let premiere = querelles.first().map_or(String::new(), |&e| { let x = &t.evts[e as usize]; if guerres.first().is_some_and(|&g| t.guerres[g as usize].debut < x.date) { format!(" Entre deux guerres, on s'y tue pour {}.", affaire(x)) } else { format!(" La première fois, c'était pour {}.", affaire(x)) } });
        f.fort(match guerres.len() {
            0 => format!("Ils ne se sont jamais fait la guerre.{}", note.iter().map(|x| x.haut).max().map_or(String::new(), |h| format!(" En {}, {}.", an(h.1), mot(h.0)))),
            1 => format!("Ils se sont battus une fois : {}.{premiere}", des_morts(morts)),
            n => format!("Ils se sont battus {} fois : {}.{premiere}", lettres(n as i32), des_morts(morts)),
        });
        f.dire(format!("D'un côté, {}. De l'autre, {}.", t.jf_en(q.0, fin), t.jf_en(q.1, fin)));
        // La rancune, année après année ; là où rien n'est noté, il n'y en avait presque plus.
        if let (Some(a), Some(b)) = (note.first(), note.last()) {
            let mut c: BTreeMap<Date, i64> = (a.de - 12..=b.fin + 12).step_by(12).map(|d| (d, 0)).collect();
            for &(d, x, y, n) in &t.annales.poudre { if (x, y) == q { c.insert(d, n as i64); } }
            f.blocs.push(Bloc::Courbe("Ce qu'ils ont sur le cœur".into(), c.into_iter().collect()));
        }
        f.liste("Leurs guerres", guerres.iter().map(|&g| { let w = &t.guerres[g as usize]; format!("{} : {}, {}", super::fiches::de_a(w.debut, w.fin), self.jg(g), des_morts(self.morts_de_guerre(g))) }).collect());
        let mut e = v.clone();
        e.sort_by_key(|&e| { let x = &t.evts[e as usize]; (Reverse(x.poids as i32 + if x.genre == Genre::Querelle { 20 } else { 0 }), e) });
        e.truncate(48);
        f.fil("Ce qu'ils se sont fait", e.into_iter().map(|e| self.ligne(e)).collect());
        // Ce qu'ils sont devenus l'un pour l'autre.
        let (x, y) = (&t.fiefs[q.0 as usize], &t.fiefs[q.1 as usize]);
        f.dire(match (x.vit(), y.vit()) {
            (true, true) if x.tete == q.1 || y.tete == q.0 => { let (a, b) = if x.tete == q.1 { q } else { (q.1, q.0) }; format!("Aujourd'hui, {} obéit à {}.", t.jf(a), t.jf(b)) }
            (true, true) if x.tete == y.tete => format!("Aujourd'hui, les deux obéissent à {}.", t.jf(x.tete)),
            (true, true) => "Ils se touchent encore.".into(),
            (false, false) => "Ni l'un ni l'autre n'existe plus. Leurs vaches non plus.".into(),
            (a, _) => { let (reste, parti, m) = if a { (q.0, q.1, y.mort) } else { (q.1, q.0, x.mort) }; format!("{} n'existe plus{}. {} est encore là.", majuscule(&t.jf_en(parti, m.unwrap_or(fin) - 1)), m.map_or(String::new(), |m| format!(" depuis {}", an(m))), majuscule(&t.jf(reste))) }
        });
        if let Some(&e) = querelles.iter().find(|&&e| t.peut_s_effacer(e)) { f.blocs.push(Bloc::Geste("etsi", e, "Et si la première fois, on s'était calmé ?".into())); }
        Some(f)
    }

    /// Les pires voisins de l'histoire, et ceux qui se sont retenus.
    pub(super) fn les_voisins(&self) -> Fiche {
        let t = &self.t;
        let r = self.rancunes();
        let mut par: BTreeMap<Deux, (i64, i64, Date, Date)> = BTreeMap::new();
        for (g, w) in t.guerres.iter().enumerate() { let q = t.evts[w.evt as usize].trones; let x = par.entry(deux(q[0], q[1])).or_insert((0, 0, w.debut, w.debut)); x.0 += self.morts_de_guerre(g as u16); x.1 += 1; x.3 = w.debut; }
        let feu = r.iter().filter(|x| !x.guerres.is_empty()).count();
        let mut f = Fiche::new("Les pires voisins", format!("{} accès de rancune, dont {} qui ont fini en guerre", milliers(r.len() as i64), milliers(feu as i64)));
        f.dire(format!("Une frontière sur laquelle on s'en veut prend feu {}. Les autres fois, quelqu'un pardonne, ou tout le monde oublie.", match feu * 10 / r.len().max(1) { 5 => "une fois sur deux".into(), n => format!("{} fois sur dix", lettres(n as i32)) }));
        f.blocs.push(Bloc::Geste("couve", 0, "Voir ce qui couve".into()));
        let mut v: Vec<_> = par.into_iter().filter(|x| x.1.1 > 1).collect();
        v.sort_by_key(|x| (Reverse(x.1.0), x.0));
        f.liste("Ceux qui n'ont jamais su s'arrêter", v.into_iter().take(24).map(|(q, (morts, n, a, b))| format!("{} : {} guerres de {} à {}, {}", self.jk(q, b), lettres(n as i32), an(a), an(b), des_morts(morts))).collect());
        let mut v: Vec<&Rancune> = r.iter().filter(|x| x.guerres.is_empty() && x.haut.0 > 100).collect();
        v.sort_by_key(|x| (Reverse(x.haut.0), x.qui));
        f.liste("Il s'en est fallu de peu", v.into_iter().take(16).map(|x| { let n: i32 = x.affaires.iter().map(|&e| tues(&t.evts[e as usize])).sum(); format!("{} : {}, jusqu'en {}, et pas de guerre.", self.jk(x.qui, x.haut.1), match n { 0 => "beaucoup de cris".into(), 1 => "un mort au bord d'un champ".into(), n => format!("{} morts au bord des champs", lettres(n)) }, an(x.fin)) }).collect());
        f
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::Taille;

    /// La rancune monte avant la guerre, jamais pour rien, et chaque page dit ce que les annales ont noté.
    #[test]
    fn la_rancune_precede_la_guerre_et_se_raconte() {
        let mut t = Terre::creer(3, Taille::Royaume, None).unwrap();
        while t.frontieres().len() < 12 { t.passer_un_an(); assert!(t.an() < 700, "des pays, mais qui ne se touchent pas"); }
        // Un poirier, partout à la fois : l'année d'après, on se bat.
        let avant = t.guerres.len();
        let bords: BTreeMap<Deux, (usize, usize)> = t.frontieres().into_iter().map(|(k, j, a, b)| (deux(a as u16, b as u16), (k, j))).collect();
        for (&(a, b), &(k, j)) in &bords {
            let (p, q) = (t.lieux[k].ames[0].id, t.lieux[j].ames[0].id);
            let e = t.arrive(Evt::new(Genre::Querelle).a(k).vers(j).qui(p).qui(q).n(11, 1).trone(a as usize).trone(b as usize));
            t.attiser(a as usize, b as usize, 700, e);
        }
        t.noter_l_annee();
        for _ in 0..6 { t.passer_un_an(); }
        assert!(t.guerres.len() > avant, "personne ne s'est battu");
        let w = Loupe::new(t);
        let r = w.rancunes();
        assert!(r.len() >= bords.len());
        assert!(r.windows(2).all(|x| x[0].de <= x[1].de));
        for x in r {
            assert!(x.qui.0 < x.qui.1 && x.de <= x.fin && x.haut.0 >= super::super::annales::COUVE);
            for &e in &x.affaires { let q = w.evts[e as usize].trones; assert_eq!(deux(q[0], q[1]), x.qui); }
            for &(d, g) in &x.guerres { let q = w.evts[w.guerres[g as usize].evt as usize].trones; assert_eq!((w.guerres[g as usize].debut, deux(q[0], q[1])), (d, x.qui)); }
        }
        assert!(r.iter().any(|x| x.guerres.iter().any(|g| g.0 > x.de)), "au moins une guerre couvait depuis l'année d'avant");
        // Chaque note se retrouve à sa date, et la page parle des mêmes.
        for d in (1200..w.date).step_by(12 * 23) {
            let n = w.annales.poudre.iter().filter(|x| x.0 > d - 12 && x.0 <= d).count();
            assert_eq!(w.couvait(d).len(), n);
            let f = w.ce_qui_couve(d);
            assert_eq!(f.blocs.iter().any(|b| matches!(b, Bloc::Braises(v) if v.len() == n.min(18))), n > 0);
        }
        for x in r { let f = w.fiche('k', (x.qui.0 as u32) << 16 | x.qui.1 as u32).unwrap().markdown(&|_, _, s| s.to_string()); assert!(!f.contains(" 0 morts") && !f.contains('⟦'), "{f}"); }
        for f in w.fronts() { assert!(f.debut <= f.fin && f.qui.0 < f.qui.1); }
    }
}
