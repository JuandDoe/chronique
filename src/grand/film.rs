//! Le film : mille ans en dix minutes, vus par une seule famille.
//!
//! Repères : `Loupe::lignee_du_film()` lit le registre entier et choisit, parmi tous ceux dont un enfant d'aujourd'hui descend, la suite de parents à qui il est arrivé les choses les plus diverses. `Famille` dit où chacun vivait et qui était en vie ; `Loupe::scenes()` choisit les jours qu'on ira voir. Le montage est dans `montage.rs`, l'image dans `web/film.js`.
//! Rien n'est inventé : ce que le registre ne dit pas, le film ne le dit pas non plus.

use super::ames::*;
use super::des::ensemble;
use super::evts::{Eid, Genre, NULLE_PART};
use super::loupe::Loupe;
use super::registre::{Fin, Vie, SEAU};
use std::collections::{BTreeMap, BTreeSet};

/// Les façons d'avoir compté, au-delà de la façon de mourir : dans une ligne qu'on peut revoir, pour une vache, avec un don, sur un trône, dans le brouillard, dans les annales.
const LIGNE: usize = 32;
const VACHE: usize = 33;
const DON: usize = 34;
const TRONE: usize = 35;
const BRUME: usize = 36;
const NOMME: usize = 37;
const SORTES: usize = 38;

/// Ce que vaut une fin, au cinéma. Une mort ordinaire ne vaut rien : il en faut, pour qu'on respire.
fn interet(f: Fin) -> i32 {
    match f {
        Fin::Vivant | Fin::Berceau | Fin::Maladie => 0,
        Fin::Vieillesse => 2, Fin::Accident => 5, Fin::Route => 9, Fin::Faim => 14, Fin::Couches => 15, Fin::Fuite | Fin::Guerre => 16, Fin::Chagrin => 18,
        Fin::Froid | Fin::Peste => 20, Fin::Meurtre => 22, Fin::Siege | Fin::Mine => 24, Fin::Noye | Fin::Sac | Fin::Soif => 28, Fin::Feu | Fin::Eau | Fin::Supplice => 30,
        Fin::Terre | Fin::Disparu => 32, Fin::Cendre | Fin::Danse | Fin::Magie => 40, Fin::Souffle | Fin::Dragon => 48,
    }
}
fn autrement(k: usize) -> i32 { match k { LIGNE => 74, VACHE => 44, DON => 20, TRONE => 14, BRUME => 60, NOMME => 8, _ => 0 } }

/// Quelqu'un de la famille, et tous les enfants qu'il a eus.
#[derive(Clone, Debug)]
pub struct Aieul { pub qui: Aid, pub v: Vie, pub enfants: Vec<(Aid, Vie)> }
impl Aieul {
    pub fn vivait(&self, d: Date) -> bool { self.v.ne as Date <= d && (self.v.vit() || self.v.mort as Date >= d) }
    pub fn age(&self, d: Date) -> i32 { (d - self.v.ne as Date).max(0) / 12 }
}

/// La lignée, de celui qui est descendu du bateau à l'enfant d'aujourd'hui.
pub struct Famille(pub Vec<Aieul>);
impl Famille {
    /// Où quelqu'un vivait. Le registre ne le dit que certains jours : sa naissance, celle de chacun de ses enfants, sa mort chez lui. Vrai : deux de ces jours l'entourent au même endroit.
    pub fn ou(&self, k: usize, d: Date) -> (u16, bool) {
        let p = self.jalons(k);
        let i = p.partition_point(|x| x.0 <= d).max(1);
        (p[i - 1].1, p.get(i).is_none_or(|x| x.1 == p[i - 1].1))
    }
    /// Les jours où l'on sait où il était.
    pub fn jalons(&self, k: usize) -> Vec<(Date, u16)> {
        let x = &self.0[k];
        let mut p = vec![(x.v.ne as Date, x.v.lieu_ne)];
        p.extend(x.enfants.iter().map(|(_, v)| (v.ne as Date, v.lieu_ne)));
        // Un soldat ne meurt pas chez lui.
        if !matches!(x.v.fin, Fin::Guerre | Fin::Fuite | Fin::Noye | Fin::Disparu) && x.v.lieu_mort != NULLE_PART { p.push((if x.v.vit() { Date::MAX } else { x.v.mort as Date }, x.v.lieu_mort)); }
        p.sort_unstable_by_key(|x| x.0);
        p
    }
    /// Ceux qui vivent à cette date, du plus vieux au plus jeune.
    pub fn vivants(&self, d: Date) -> Vec<usize> { (0..self.0.len()).filter(|&k| self.0[k].vivait(d)).collect() }
}

/// Un jour qu'on ira voir. `qui` : ceux de la famille qui y sont, `morts` : ceux qui n'en reviennent pas.
#[derive(Clone, Debug)]
pub struct Scene { pub e: Eid, pub qui: Vec<usize>, pub morts: Vec<usize>, pub note: i32 }

/// Combien de jours on s'arrête, au plus, et combien d'années au moins entre deux.
const SCENES: usize = 13;
const ECART: Date = 15 * 12;

/// Ce que le film sait montrer, et combien de fois au plus.
fn fois(g: Genre) -> usize {
    match g {
        Genre::Bataille => 3,
        Genre::Peste | Genre::Sac | Genre::Siege => 2,
        Genre::Eruption | Genre::Tremblement | Genre::Vague | Genre::DigueRompue | Genre::Incendie | Genre::LacSouffle | Genre::DernierSort | Genre::Raid | Genre::Horde | Genre::Couronne | Genre::Empire => 1,
        Genre::Creux | Genre::Ressortis | Genre::Danse | Genre::AnneesVolees | Genre::Croisade | Genre::RoiDesGueux | Genre::VilleNoyee | Genre::Famine | Genre::ChantierFini | Genre::VouteTombee | Genre::Ile | Genre::Glace | Genre::DragonTue | Genre::MurPasse => 1,
        _ => 0,
    }
}

impl Loupe {
    /// Ce que pèse un événement sur un écran, de zéro à cent : ce qu'il est, et combien en sont morts.
    pub fn grandeur(&self, e: Eid) -> i32 {
        let n = self.t.morts_de(e).max(1) as u64;
        (self.t.evts[e as usize].poids as i32).min(100) / 2 + (64 - n.leading_zeros() as i32) * 5 / 2
    }
    /// Combien ils étaient sur toute la terre, au compte le plus proche.
    pub fn gens_du_monde(&self, d: Date) -> i64 { self.t.annales.cliches.iter().min_by_key(|c| (c.date - d).abs()).map_or(0, |c| c.gens.iter().map(|&n| n as i64).sum()) }

    // ---------- La famille ----------

    /// Ce qui distingue une vie des autres : de quoi elle est faite, et ce que pèse ce qui s'est passé autour.
    fn sortes(&self, p: Aid, v: &Vie, vu: &impl Fn(usize, Date) -> i32) -> ([u8; 3], i32) {
        let t = &self.t;
        let mut s = [v.fin as u8, 0, 0];
        let mut autour = 0;
        if let Some(e) = v.evt.checked_sub(1) {
            autour += (self.grandeur(e) - 40).max(0) * 2 / 3;
            if matches!(v.fin, Fin::Guerre | Fin::Fuite | Fin::Noye) && self.bataille(e).is_some_and(|b| b.camps.iter().all(|c| !c.liste.is_empty())) { s[0] = LIGNE as u8; }
            if t.evts[e as usize].genre == Genre::Querelle { s[0] = VACHE as u8; }
        }
        if v.etat & MAGE != 0 { s[1] = DON as u8; }
        // Ceux des châteaux ont déjà leurs livres : le film ne les suit que si cela en vaut la peine.
        if v.metier == Metier::Noble { s[1] = TRONE as u8; autour -= 9; }
        if v.etat & HORS_DU_TEMPS != 0 { s[1] = BRUME as u8; }
        if v.etat & CONNU != 0 && self.traces(p).any(|e| t.evts[e as usize].poids >= 14) { s[2] = NOMME as u8; }
        // Ce qui est passé devant sa porte : là où il est né jusqu'à vingt ans, là où il est mort ensuite.
        let (ne, fin) = (v.ne as Date, if v.vit() { t.date } else { v.mort as Date });
        let (l, m, part) = (v.lieu_ne as usize, v.lieu_mort as usize, (ne + 240).min(fin));
        let mut n = vu(l, part) - vu(l, ne + 60);
        if m < t.lieux.len() { n += vu(m, fin) - vu(m, part); }
        (s, autour + (n / 22).clamp(0, 10))
    }
    /// Une famille qui part : le fil se déplace, et l'on voit du pays.
    fn depart(&self, de: u16, a: u16) -> i32 {
        if de == a { return 0; }
        14 + (self.t.carte.distance(self.t.lieux[de as usize].case as usize, self.t.lieux[a as usize].case as usize) / 4).min(26)
    }

    /// Une suite de parents et d'enfants, de quelqu'un qui est descendu du bateau jusqu'à un enfant d'aujourd'hui.
    ///
    /// Un parent a toujours un plus petit numéro que son enfant : une seule lecture du registre, dans l'ordre, donne à chacun la meilleure suite qui mène à lui. On recommence en payant moins ce que les dernières avaient déjà, et l'on garde la plus variée.
    pub fn lignee_du_film(&self) -> Famille {
        let t = &self.t;
        let nes = t.registre.suivant() as usize;
        let passe: Vec<Vec<(Date, i32)>> = (0..t.lieux.len()).map(|l| {
            let mut s = 0;
            let compte = |&e: &Eid| { let x = &t.evts[e as usize]; (x.lieu as usize == l && x.poids >= 26 && !matches!(x.genre, Genre::Guerre | Genre::Savoir)).then_some((x.date, x.poids as i32)) };
            self.ici(l).iter().filter_map(compte).map(|(d, n)| { s += n; (d, s) }).collect()
        }).collect();
        let vu = |l: usize, d: Date| { let v = &passe[l]; let k = v.partition_point(|x| x.0 <= d); if k == 0 { 0 } else { v[k - 1].1 } };
        let base: Vec<i32> = (0..SORTES).map(|k| Fin::TOUTES.iter().find(|f| **f as usize == k).map_or(autrement(k), |&f| interet(f))).collect();
        let (mut prix, mut deja) = (base.clone(), vec![0.0f32; SORTES]);
        let (mut meilleure, mut note): (Vec<Aid>, f32) = (vec![], -1.0);
        for _ in 0..6 {
            let suite = self.une_lignee(nes, &prix, &vu);
            let mut fois = vec![0i32; SORTES];
            let (mut n, mut avant) = (0.0, None);
            for (p, v) in self.les_vies(&suite) {
                let (s, m) = self.sortes(p, &v, &vu);
                n += (m + avant.map_or(0, |l| self.depart(l, v.lieu_ne))) as f32 / 2.0;
                avant = Some(v.lieu_ne);
                // La deuxième peste vaut quatre fois moins que la première.
                for k in s { if base[k as usize] > 0 { fois[k as usize] += 1; n += base[k as usize] as f32 / (fois[k as usize] * fois[k as usize]) as f32; } }
            }
            for k in 0..SORTES { deja[k] = deja[k] * 0.6 + fois[k] as f32 * 0.4; prix[k] = (base[k] as f32 / (1.0 + deja[k])) as i32; }
            if n > note { (note, meilleure) = (n, suite); }
        }
        let mut enfants = self.enfants(&meilleure.iter().copied().collect::<BTreeSet<Aid>>());
        Famille(self.les_vies(&meilleure).into_iter().map(|(qui, v)| Aieul { qui, v, enfants: self.les_vies(&enfants.remove(&qui).unwrap_or_default()) }).collect())
    }
    /// La meilleure suite, à ces prix-là.
    fn une_lignee(&self, nes: usize, prix: &[i32], vu: &(impl Fn(usize, Date) -> i32 + Sync)) -> Vec<Aid> {
        let t = &self.t;
        let (mut mieux, mut parent, mut ou) = (vec![0i16; nes], vec![0 as Aid; nes], vec![0u16; nes]);
        let mut dernier: (i16, Aid) = (0, 0);
        let mut bas = 0;
        while bas < t.registre.seaux() {
            let haut = (bas + 24).min(t.registre.seaux());
            let mut v: Vec<usize> = (bas..haut).collect();
            // Ce que vaut chacun se compte tous ensemble ; la suite, dans l'ordre.
            let lus = ensemble(1 << 30, &mut v, |_, &mut k| t.registre.seau(k).map_or(vec![], |s| s.iter().enumerate().map(|(i, v)| {
                if v.fin == Fin::Berceau || v.enfants == 0 && !v.vit() { return (0i16, 0, 0, 0u16, false); }
                let (s, n) = self.sortes((k * SEAU + i) as Aid, v, vu);
                ((s.iter().map(|&k| prix[k as usize]).sum::<i32>() + n) as i16, v.mere, v.pere, v.lieu_ne, v.vit() && (5..=12).contains(&v.age(t.date)))
            }).collect::<Vec<_>>()));
            for (k, s) in (bas..haut).zip(lus) {
                for (i, (n, mere, pere, l, enfant)) in s.into_iter().enumerate() {
                    let p = k * SEAU + i;
                    let par = |q: Aid| if q == 0 { 0 } else { mieux[q as usize].saturating_add(self.depart(ou[q as usize], l) as i16) };
                    let q = if par(pere) > par(mere) { pere } else { mere };
                    (mieux[p], parent[p], ou[p]) = (par(q).saturating_add(n), q, l);
                    if enfant && mieux[p] > dernier.0 { dernier = (mieux[p], p as Aid); }
                }
            }
            bas = haut;
        }
        // Un monde mort n'a pas d'enfant : le dernier né fera l'affaire.
        if dernier.1 == 0 { dernier.1 = (1..nes).rev().max_by_key(|&p| mieux[p]).unwrap_or(1) as Aid; }
        let mut suite = vec![dernier.1];
        while let Some(&p) = suite.last() { let q = parent[p as usize]; if q == 0 { break; } suite.push(q); }
        suite.reverse();
        suite
    }
    /// Plusieurs vies d'un coup, chaque unité son seau.
    fn les_vies(&self, v: &[Aid]) -> Vec<(Aid, Vie)> { let mut v = v.to_vec(); ensemble(1 << 30, &mut v, |_, p| self.vie(*p).map(|v| (*p, v))).into_iter().flatten().collect() }

    // ---------- Les scènes ----------

    /// Où un malheur qui voyage est passé, et quand.
    pub(super) fn passages(&self, e: Eid) -> BTreeMap<u16, (Date, u32)> { self.t.annales.touches.iter().filter(|x| x.evt == e).map(|x| (x.lieu, (x.date, x.morts))).collect() }

    /// Les jours où l'on s'arrête : ce que pèse l'événement, ce que la famille y risque, et ce qu'on n'a pas encore vu.
    pub fn scenes(&self, f: &Famille) -> Vec<Scene> {
        let t = &self.t;
        let mut v: Vec<Scene> = vec![];
        let mut premiers: BTreeSet<Genre> = BTreeSet::new();
        // La pire de chaque sorte, et la plus grande bataille qu'on puisse revoir : on ne quitte pas ce monde sans les avoir vues.
        let mut pires: BTreeMap<Genre, (i64, Eid)> = BTreeMap::new();
        for (e, x) in t.evts.iter().enumerate() { let q = pires.entry(x.genre).or_insert((-1, 0)); let n = t.morts_de(e as Eid); if x.genre != Genre::Bataille && n > q.0 { *q = (n, e as Eid); } }
        let hommes = |b: &super::bataille::Bataille| (b.camps[0].hommes + b.camps[1].hommes) as i64;
        if let Some(b) = t.batailles.iter().filter(|b| b.camps.iter().all(|c| !c.liste.is_empty())).max_by_key(|b| (hommes(b), std::cmp::Reverse(b.evt))) { pires.insert(Genre::Bataille, (hommes(b), b.evt)); }
        for (e, x) in t.evts.iter().enumerate() {
            let e = e as Eid;
            if fois(x.genre) == 0 || x.lieu == NULLE_PART || x.date < t.evts[0].date + ECART || x.date > t.date - 8 * 12 { continue; }
            let premier = premiers.insert(x.genre);
            let part = t.morts_de(e) * 400 / self.gens_du_monde(x.date).max(1);
            let mut note = self.grandeur(e) + part.min(34) as i32 + if premier { 8 } else { 0 } + if pires.get(&x.genre).is_some_and(|q| q.1 == e) { if x.genre == Genre::Bataille { 46 } else { 10 } } else { 0 } + match x.genre { Genre::Couronne if premier => 26, Genre::Empire if premier => 10, Genre::Ressortis => 34, Genre::Horde => 14, _ => 0 };
            let touches = if x.genre == Genre::Peste { self.passages(e) } else { BTreeMap::new() };
            let vivants = f.vivants(x.date);
            let la = |k: usize| { let (l, sur) = f.ou(k, x.date); sur && (l == x.lieu || touches.contains_key(&l)) };
            let morts: Vec<usize> = (0..f.0.len()).filter(|&k| f.0[k].v.evt == e + 1).collect();
            let mut qui: Vec<usize> = vivants.iter().copied().filter(|&k| morts.contains(&k) || la(k) && x.genre != Genre::Bataille).collect();
            // L'enfant de la suite naît parfois pendant la peste.
            for &k in &morts { if !qui.contains(&k) { qui.push(k); } }
            qui.sort_unstable();
            note += 30 * morts.len().min(2) as i32;
            if !qui.is_empty() { note += 12; }
            // Personne ne regarde de la même façon quelqu'un dont tout dépend.
            if qui.iter().any(|&k| !morts.contains(&k) && f.0.get(k + 1).is_some_and(|y| y.v.ne as Date > x.date)) { note += 12; }
            // Une bataille qu'on ne peut pas revoir ne se montre que de loin.
            if x.genre == Genre::Bataille && self.bataille(e).is_none_or(|b| b.camps.iter().any(|c| c.liste.is_empty())) { note -= 40; }
            if note >= 12 { v.push(Scene { e, qui, morts, note }); }
        }
        let mut prises: Vec<Scene> = vec![];
        let date = |s: &Scene| t.evts[s.e as usize].date;
        let mut vus: BTreeMap<Genre, usize> = BTreeMap::new();
        while prises.len() < SCENES {
            let vaut = |s: &Scene| {
                let g = t.evts[s.e as usize].genre;
                let n = vus.get(&g).copied().unwrap_or(0);
                if n >= fois(g) { return i32::MIN; }
                let pres = prises.iter().map(date).chain([t.evts[0].date, t.date]).map(|d| (d - date(s)).abs()).min().unwrap_or(0);
                if pres < ECART { return i32::MIN; }
                // Un siècle et demi sans rien voir, c'est long : ce qui tombe au milieu vaut davantage.
                s.note - n as i32 * 26 + (pres / 12).min(150) * 2 / 5
            };
            let Some(s) = v.iter().max_by_key(|s| (vaut(s), std::cmp::Reverse(s.e))).filter(|s| vaut(s) > 45) else { break };
            let g = t.evts[s.e as usize].genre;
            *vus.entry(g).or_default() += 1;
            prises.push(s.clone());
        }
        prises.sort_by_key(|s| s.e);
        prises
    }
}
