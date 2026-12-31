//! La loupe : un monde fini, et de quoi y retrouver n'importe qui, ses enfants, ses morts, et tout ce qui lui est arrivé.
//!
//! Repères : `Loupe::new()` prend un monde et en fait les index ; `vie()` rend la vie de quelqu'un, vivant compris ; `enfants()` relit le registre, toutes les unités de calcul ensemble ; `lignee()` remonte de mère en mère, `communs()` cherche d'où viennent deux personnes, `nouvelle()` dit quel jour chaque lieu apprend quelque chose.

use super::ames::*;
use super::annales::Cliche;
use super::bataille::Bataille;
use super::des::ensemble;
use super::dits::clair;
use super::evts::{Eid, Genre, NULLE_PART};
use super::registre::{Vie, SEAU};
use super::releve::Releve;
use super::Terre;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

pub struct Loupe {
    pub t: Terre,
    /// Ceux qui vivent encore, et où.
    vivants: Vec<(Aid, u16)>,
    par_qui: Vec<(Aid, Eid)>,
    par_lieu: Vec<Vec<Eid>>,
    /// Les batailles mémorables où chacun était, indexées à la première demande.
    par_batailles: OnceLock<BTreeMap<Aid, Vec<Eid>>>,
    /// Les armées dont chacun a été membre, indexées à la première demande (`marche.rs`).
    par_marches: OnceLock<BTreeMap<Aid, Vec<Eid>>>,
    releve: OnceLock<Releve>,
    pub(super) feuilleton: OnceLock<Vec<super::feuilleton::Episode>>,
    /// Les accès de rancune entre deux pays (`couve.rs`).
    pub(super) couve: OnceLock<Vec<super::couve::Rancune>>,
}

/// Quelqu'un dont deux personnes descendent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Commun { pub qui: Aid, pub de_a: u32, pub de_b: u32 }

impl std::ops::Deref for Loupe { type Target = Terre; fn deref(&self) -> &Terre { &self.t } }

impl Loupe {
    pub fn new(mut t: Terre) -> Loupe {
        // On ne compte les gens que tous les dix ans : le premier et le dernier jour se comptent ici, pour que chacun lise partout le même nombre.
        let bord = t.evts.first().copied().filter(|x| x.genre == Genre::Debarquement);
        if let Some(x) = bord.filter(|x| t.annales.cliches.first().is_none_or(|c| c.date > x.date)) { let gens = (0..t.lieux.len()).map(|l| if l == x.lieu as usize { x.n[0] as u32 } else { 0 }).collect(); t.annales.cliches.insert(0, Cliche { date: x.date, gens }); }
        if t.annales.cliches.last().is_none_or(|c| c.date < t.date) { t.lever_la_carte(); }
        let mut vivants: Vec<(Aid, u16)> = t.lieux.iter().enumerate().flat_map(|(l, x)| x.ames.iter().map(move |a| (a.id, l as u16))).collect();
        vivants.sort_unstable();
        let mut par_qui = vec![];
        let mut par_lieu = vec![vec![]; t.lieux.len()];
        for (e, x) in t.evts.iter().enumerate() {
            for p in x.qui { if p != 0 { par_qui.push((p, e as Eid)); } }
            if x.lieu != NULLE_PART { par_lieu[x.lieu as usize].push(e as Eid); }
            if x.autre != NULLE_PART && x.autre != x.lieu { par_lieu[x.autre as usize].push(e as Eid); }
        }
        par_qui.sort_unstable();
        par_qui.dedup();
        Loupe { t, vivants, par_qui, par_lieu, par_batailles: OnceLock::new(), par_marches: OnceLock::new(), releve: OnceLock::new(), feuilleton: OnceLock::new(), couve: OnceLock::new() }
    }
    /// Le relevé du registre entier : fait la première fois qu'on le demande.
    pub fn releve(&self) -> &Releve { self.releve.get_or_init(|| Releve::faire(self)) }

    /// Où vit quelqu'un qui n'est pas mort. Rien : il est parti avec une armée, ou il n'est plus.
    pub fn chez(&self, p: Aid) -> Option<u16> { self.vivants.binary_search_by_key(&p, |v| v.0).ok().map(|k| self.vivants[k].1) }
    /// Toute la vie de quelqu'un. Celui qui vit encore est noté là où il est, avec ce qu'il a aujourd'hui.
    pub fn vie(&self, p: Aid) -> Option<Vie> {
        let mut v = self.t.registre.vie(p)?;
        if v.vit() {
            let a = match self.chez(p) { Some(l) => { v.lieu_mort = l; let x = &self.t.lieux[l as usize]; x.trouver(p).map(|k| x.ames[k]) } None => self.t.trouver(p).map(|x| x.1) };
            if let Some(a) = a { (v.conjoint, v.metier, v.etat, v.enfants, v.famille) = (a.conjoint, a.metier, a.etat, a.enfants, a.famille); }
        }
        Some(v)
    }
    /// Les événements où quelqu'un est nommé.
    pub fn traces(&self, p: Aid) -> impl Iterator<Item = Eid> + '_ { let k = self.par_qui.partition_point(|x| x.0 < p); self.par_qui[k..].iter().take_while(move |x| x.0 == p).map(|x| x.1) }
    /// Ce qui est arrivé à un lieu.
    pub fn ici(&self, l: usize) -> &[Eid] { self.par_lieu.get(l).map_or(&[], |v| v) }
    pub fn bataille(&self, e: Eid) -> Option<&Bataille> { self.t.batailles.binary_search_by_key(&e, |b| b.evt).ok().map(|k| &self.t.batailles[k]) }
    /// Les batailles mémorables où cette personne était, sans parcourir toutes les batailles à chaque fiche.
    pub fn batailles_de(&self, p: Aid) -> &[Eid] {
        let index = self.par_batailles.get_or_init(|| {
            let mut m = BTreeMap::<Aid, Vec<Eid>>::new();
            for b in &self.t.batailles {
                if b.camps.iter().any(|c| c.liste.is_empty()) { continue; }
                for h in b.camps.iter().flat_map(|c| c.liste.iter()) {
                    let v = m.entry(h.id).or_default();
                    if v.last() != Some(&b.evt) { v.push(b.evt); }
                }
            }
            m
        });
        index.get(&p).map_or(&[], Vec::as_slice)
    }
    /// Les armées dont cette personne a été membre, sans parcourir tous les appels à chaque fiche.
    pub fn marches_de(&self, p: Aid) -> &[Eid] {
        let index = self.par_marches.get_or_init(|| {
            let mut m = BTreeMap::<Aid, Vec<Eid>>::new();
            for a in &self.t.annales.appels {
                for e in &a.entres { m.entry(e.id).or_default().push(a.evt); }
                for &q in &a.sortis { m.entry(q).or_default().push(a.evt); }
            }
            for v in m.values_mut() { v.sort_unstable(); v.dedup(); }
            m
        });
        index.get(&p).map_or(&[], Vec::as_slice)
    }

    /// Relit une part du registre, chaque unité son seau. `f` reçoit le numéro et la vie.
    pub fn relire<R: Send>(&self, seaux: std::ops::Range<usize>, f: impl Fn(Aid, &Vie, &mut Vec<R>) + Sync) -> Vec<R> {
        let mut v: Vec<usize> = seaux.collect();
        ensemble(1 << 30, &mut v, |_, &mut k| {
            let mut r = vec![];
            if let Some(s) = self.t.registre.seau(k) { for (i, x) in s.iter().enumerate() { let p = (k * SEAU + i) as Aid; if p > 0 { f(p, x, &mut r); } } }
            r
        }).into_iter().flatten().collect()
    }
    /// Les enfants de chacun, dans l'ordre. Une seule lecture pour tous.
    pub fn enfants(&self, de: &BTreeSet<Aid>) -> BTreeMap<Aid, Vec<Aid>> {
        let (mut debut, mut fin) = (Date::MAX, 0);
        for &p in de { if let Some(v) = self.t.registre.vie(p) { debut = debut.min(v.ne as i32 + 15 * 12); fin = fin.max(if v.vit() { self.t.date } else { v.mort as i32 + 12 }); } }
        let mut r: BTreeMap<Aid, Vec<Aid>> = de.iter().map(|&p| (p, vec![])).collect();
        if debut > fin { return r; }
        for (parent, p) in self.relire(self.t.seaux_nes_entre(debut, fin), |p, v, r| {
            for parent in [v.mere, v.pere] { if parent != 0 && de.contains(&parent) { r.push((parent, p)); } }
        }) { r.get_mut(&parent).unwrap().push(p); }
        r
    }
    pub fn enfants_de(&self, p: Aid) -> Vec<Aid> { self.enfants(&BTreeSet::from([p])).remove(&p).unwrap_or_default() }

    /// Sa mère, la mère de sa mère, et ainsi jusqu'à celle qui est descendue du bateau.
    pub fn lignee(&self, p: Aid) -> Vec<Aid> {
        let (mut r, mut x) = (vec![], p);
        while let Some(v) = self.t.registre.vie(x) { if v.mere == 0 { break; } x = v.mere; r.push(x); }
        r
    }
    /// Remonte d'enfant en parent. Un parent a toujours un plus petit numéro que son enfant : on descend donc les numéros, on n'ouvre chaque seau qu'une fois, et vingt-quatre à la fois. `f` rend faux pour s'arrêter.
    pub(super) fn remonter<T>(&self, mut file: BTreeMap<Aid, T>, mut f: impl FnMut(Aid, &Vie, T, &mut BTreeMap<Aid, T>) -> bool) {
        while let Some((&haut, _)) = file.last_key_value() {
            let k = haut as usize / SEAU;
            let bas = k.saturating_sub(23);
            let mut v: Vec<usize> = (bas..=k).collect();
            let seaux = ensemble(1 << 30, &mut v, |_, &mut k| self.t.registre.seau(k));
            while let Some(e) = file.last_entry() {
                let p = *e.key();
                let i = p as usize / SEAU;
                if i < bas { break; }
                let x = e.remove();
                if let Some(v) = seaux[i - bas].as_ref().and_then(|s| s.get(p as usize % SEAU)) { if !f(p, v, x, &mut file) { return; } }
            }
        }
    }
    /// D'où viennent deux personnes : la plus proche de nous dont les deux descendent.
    pub fn commun(&self, a: Aid, b: Aid) -> Option<Commun> {
        const LOIN: u32 = u32::MAX;
        let mut file: BTreeMap<Aid, (u32, u32)> = BTreeMap::from([(a, (0, LOIN))]);
        file.entry(b).or_insert((LOIN, 0)).1 = 0;
        let mut r = None;
        self.remonter(file, |p, v, (i, j), file| {
            if i != LOIN && j != LOIN { r = Some(Commun { qui: p, de_a: i, de_b: j }); return false; }
            for q in [v.mere, v.pere] {
                if q == 0 { continue; }
                let x = file.entry(q).or_insert((LOIN, LOIN));
                if i != LOIN { x.0 = x.0.min(i + 1); }
                if j != LOIN { x.1 = x.1.min(j + 1); }
            }
            true
        });
        r
    }
    /// De combien de façons quelqu'un descend de chacun des premiers. Mille ans plus tard, il y a plus de chemins que de gens.
    pub fn premiers(&self, p: Aid) -> Vec<(Aid, f64)> {
        let mut r = vec![];
        self.remonter(BTreeMap::from([(p, 1.0f64)]), |q, v, n, file| {
            if v.mere == 0 && v.pere == 0 { r.push((q, n)); }
            for m in [v.mere, v.pere] { if m != 0 { *file.entry(m).or_insert(0.0) += n; } }
            true
        });
        r.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        r
    }

    /// Le nom de famille d'un endroit, à une date : à qui il était, et combien ils étaient.
    pub fn maitre_en(&self, l: usize, d: Date) -> u16 { self.t.annales.terres.iter().take_while(|x| x.0 <= d).filter(|x| x.1 as usize == l).last().map_or(NULLE_PART, |x| x.2) }

    /// Le nom tout nu, sans jeton.
    pub fn nu(&self, s: &str) -> String { clair(s) }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::Taille;

    #[test]
    fn tout_le_monde_descend_des_premiers() {
        let mut t = Terre::creer(3, Taille::Royaume, None).unwrap();
        for _ in 0..260 { t.passer_un_an(); }
        let w = Loupe::new(t);
        let qui: Vec<Aid> = w.lieux.iter().filter_map(|l| l.ames.last().map(|a| a.id)).collect();
        for &p in qui.iter().take(20) {
            let mere = *w.lignee(p).last().unwrap_or_else(|| panic!("{p} n'a pas de mère : {:?}", w.vie(p)));
            assert_eq!(w.vie(mere).unwrap().mere, 0, "la première n'a pas de mère au registre");
            // Sauf une : celle qui ne meurt pas, et qui revient sous un autre nom sans dire de qui elle est.
            let masque = |p: Aid| w.folie.immortel.iter().any(|i| i.vies.iter().any(|m| m.qui == p));
            assert!(w.premiers(p).iter().all(|x| w.vie(x.0).unwrap().ne < 1200 || masque(x.0)), "ils sont tous nés avant le débarquement");
        }
        // Au bout de deux siècles et demi, deux villages éloignés peuvent n'avoir encore personne en commun ; deux voisins, non.
        let l = w.lieux.iter().max_by_key(|l| l.ames.len()).unwrap();
        let c = w.commun(l.ames[0].id, l.ames[l.ames.len() - 1].id).expect("tout le village est cousin");
        assert!(w.vie(c.qui).is_some());
        let v = w.vie(qui[0]).unwrap();
        assert_eq!(w.commun(v.mere, qui[0]), Some(Commun { qui: v.mere, de_a: 0, de_b: 1 }));
        // Un enfant se retrouve chez ses deux parents.
        assert!(w.enfants_de(v.mere).contains(&qui[0]) && w.enfants_de(v.pere).contains(&qui[0]));
        // Une nouvelle met du temps.
        let l = w.lieux.iter().position(|l| l.vivant()).unwrap();
        let j = w.courir(l, w.date - 1).jours;
        assert_eq!(j[l], Some(0.0));
        assert!(j.iter().flatten().any(|&x| x > 1.0));
    }
}
