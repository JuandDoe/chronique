//! Les étincelles : une borne déplacée, une vache, une fiancée. Presque toujours, cela s'arrange. Quand cela ne s'arrange pas, quelqu'un meurt, puis un village brûle, et deux rois se retrouvent face à face sans plus savoir pourquoi.
//!
//! Repères : `etincelles()` fait vivre la frontière ; ce qui s'y passe s'ajoute à la `Tension` entre deux terres, comme des grains sur un tas de sable. `conseils()` décide des guerres : la tension, l'ambition, la faim et le calcul y entrent, et chaque guerre cite l'affaire qui l'a allumée.

use super::ames::*;
use super::des::brasser;
use super::evts::{Eid, Evt, Genre, RIEN};
use super::fiefs::{Fid, Titre, PERSONNE};
use super::guerre::But;
use super::registre::Fin;
use super::Terre;
use std::collections::{BTreeMap, BTreeSet};

/// Ce qui s'est amassé entre deux terres qui se touchent.
#[derive(Clone, Copy, Debug)]
pub struct Tension {
    pub charge: i32,
    /// La dernière affaire qui l'a fait monter, et la toute première.
    pub evt: Eid,
    pub origine: Eid,
    pub treve: Date,
}
impl Default for Tension { fn default() -> Tension { Tension { charge: 0, evt: RIEN, origine: RIEN, treve: 0 } } }

/// De quoi l'on se dispute, au bord de deux pays.
pub const AFFAIRES: [&str; 14] = [
    "une borne déplacée d'un sillon", "une vache passée de l'autre côté", "une fiancée partie avec un autre", "un mot de trop à la foire", "un péage payé deux fois", "un puits qu'on a bouché",
    "un chien tué à coups de pierre", "un cheval vendu boiteux", "une barque qu'on n'a pas rendue", "un arbre abattu sur la limite", "une dette de trois pièces", "un poirier planté par un mort",
    "une chanson sur la mère de quelqu'un", "un pont où deux charrettes se sont croisées",
];

impl Terre {
    pub fn tension(&self, a: Fid, b: Fid) -> Tension { self.tensions.get(&(a.min(b) as u16, a.max(b) as u16)).copied().unwrap_or_default() }
    /// Ajoute un grain au tas.
    pub fn attiser(&mut self, a: Fid, b: Fid, combien: i32, evt: Eid) {
        if a == b { return; }
        let t = self.tensions.entry((a.min(b) as u16, a.max(b) as u16)).or_default();
        t.charge = (t.charge + combien).clamp(0, 1000);
        if evt != RIEN { t.evt = evt; if t.origine == RIEN { t.origine = evt; } }
    }

    /// Les lieux qui se touchent, et dont les maîtres ne sont pas les mêmes.
    pub(super) fn frontieres(&self) -> Vec<(usize, usize, Fid, Fid)> {
        let mut v = vec![];
        for (k, l) in self.lieux.iter().enumerate() {
            if l.fief == PERSONNE || !l.vivant() { continue; }
            let a = self.fiefs[l.fief as Fid].tete as Fid;
            for &(j, _) in &l.voisins { let j = j as usize; if j < k && self.lieux[j].fief != PERSONNE { let b = self.fiefs[self.lieux[j].fief as Fid].tete as Fid; if a != b { v.push((k, j, a, b)); } } }
        }
        v
    }

    /// Au début de l'année : ce qui s'efface, et la liste des bords. Chaque bord a son mois.
    pub(super) fn ouvrir_l_annee(&mut self) {
        // Le temps efface, lentement. Moins vite quand on a compté des morts.
        for t in self.tensions.values_mut() { t.charge -= 1 + t.charge / 14; }
        let d = self.date;
        self.tensions.retain(|_, t| t.charge > 0 || t.treve > d);
        for h in self.griefs.values_mut() { h.0 -= 1 + h.0 / 45; }
        // Un peuple oublie moins vite qu'une maison : ce qui a tué des milliers de gens, on l'apprend aux enfants pendant quatre siècles.
        for h in self.haines.values_mut() { let x = &self.evts[h.1 as usize]; let reste = if self.date - x.date < 400 * 12 { (x.poids as i32 - 40).clamp(0, 42) } else { 0 }; h.0 -= if h.0 > reste { 1 + h.0 / 45 } else { 0 }; }
        self.griefs.retain(|_, h| h.0 > 0);
        self.haines.retain(|_, h| h.0 > 0);
        self.bords = self.frontieres();
        self.affaires.clear();
    }
    pub(super) fn etincelles(&mut self, mois: i32) {
        let cle = self.cle("frontière");
        let bords = std::mem::take(&mut self.bords);
        for &(k, j, a, b) in &bords {
            if brasser(self.cle_lieu(k) << 32 | self.cle_lieu(j)) % 12 != mois as u64 { continue; }
            // Le monde a changé depuis janvier.
            if self.tete_de(k) != Some(a) || self.tete_de(j) != Some(b) || !self.lieux[k].vivant() || !self.lieux[j].vivant() { continue; }
            if self.affaires.get(&(a.min(b) as u16, a.max(b) as u16)).is_some_and(|&n| n >= 2) { continue; }
            let charge = self.tension(a, b).charge;
            let mut d = cle.pour2(self.cle_lieu(k), self.cle_lieu(j));
            if self.en_guerre(a, b) || d.n(1000) >= 11 + charge as u32 / 14 { continue; }
            let date = self.date;
            let adulte = |v: &[Ame], d: &mut super::des::Des| (0..12).map(|_| v[d.n(v.len() as u32) as usize]).find(|a| (17..60).contains(&a.age(date)) && a.rang < 2);
            let (Some(p), Some(q)) = (adulte(&self.lieux[k].ames, &mut d), adulte(&self.lieux[j].ames, &mut d)) else { continue };
            // Deux caractères, et l'heure. Souvent, l'un des deux hausse les épaules.
            let sang = p.trait_(Trait::Courage) + q.trait_(Trait::Courage) - (p.trait_(Trait::Compassion) + q.trait_(Trait::Compassion)) / 2 + charge / 9 + d.entre(-45, 45);
            if sang < 86 { self.attiser(a, b, 2, RIEN); continue; }
            let affaire = d.n(AFFAIRES.len() as u32) as i32;
            *self.affaires.entry((a.min(b) as u16, a.max(b) as u16)).or_default() += 1;
            let avant = self.tension(a, b).evt;
            let (tue, tueur, ici, la) = if d.pct(50) { (p, q, k, j) } else { (q, p, j, k) };
            // « Et si » : on efface ce que l'événement dit, donc celui qui meurt et là où il meurt.
            if self.interdit(Genre::Querelle, ici, tue.id) { continue; }
            let e = self.arrive(Evt::new(Genre::Querelle).a(ici).vers(la).qui(tue.id).qui(tueur.id).n(affaire, 1).trone(a).trone(b).car(Some(avant).filter(|&c| charge > 60 && c != RIEN && date - self.evts[c as usize].date < 36)));
            self.retirer_les_morts(ici, &[tue.id], Fin::Meurtre, Some(e));
            self.attiser(a, b, 24, e);
            // Les siens ne dorment pas.
            let colere = sang + self.haine(self.lieux[k].peuple, self.lieux[j].peuple) / 2 + d.entre(0, 50);
            if colere < 158 { continue; }
            let n = d.entre(3, 9 + (self.lieux[la].ames.len() as i32 / 70).min(20)) as usize;
            let r = self.evts.len() as Eid;
            let morts = self.faucher(la, n, &mut d, |a, t| a.age(t) >= 13 && a.rang < 2, Fin::Meurtre, Some(r));
            let r = self.arrive(Evt::new(Genre::Represailles).a(la).vers(ici).qui(tueur.id).n(morts as i32, affaire).trone(a).trone(b).car(e).pese(12 + morts as i32));
            self.lieux[la].ravage = (self.lieux[la].ravage + 25).min(90);
            self.lieux[la].plaie = r;
            self.attiser(a, b, 58 + morts as i32 * 2, r);
        }
        self.bords = bords;
    }

    /// Ce que deux peuples se sont fait, et n'ont pas oublié.
    pub fn haine(&self, a: u16, b: u16) -> i32 { if a == b { 0 } else { self.haines.get(&(a.min(b), a.max(b))).map_or(0, |h| h.0) } }
    pub fn hair(&mut self, a: u16, b: u16, combien: i32, evt: Eid) { if a != b { let poids = self.evts[evt as usize].poids; let h = self.haines.entry((a.min(b), a.max(b))).or_insert((0, evt)); h.0 = (h.0 + combien).min(200); if self.evts[h.1 as usize].poids <= poids || self.date - self.evts[h.1 as usize].date > 400 * 12 { h.1 = evt; } } }
    pub fn grief(&self, m: u16, n: u16) -> i32 { if m == n { 0 } else { self.griefs.get(&(m, n)).map_or(0, |h| h.0) } }
    /// Ce que deux maisons se veulent, dans un sens ou dans l'autre : pour savoir si elles se détestent.
    pub fn grief_mutuel(&self, m: u16, n: u16) -> i32 { self.grief(m, n).max(self.grief(n, m)) }
    pub fn en_vouloir(&mut self, m: u16, n: u16, combien: i32, evt: Eid) {
        if m == n || m == PERSONNE || n == PERSONNE { return; }
        // La victime en veut à l'autre ; l'autre aussi, par la même occasion.
        for (a, b) in [(m, n), (n, m)] { let h = self.griefs.entry((a, b)).or_insert((0, evt)); h.0 = (h.0 + combien).min(200); h.1 = evt; }
    }

    /// Celui qui a fait du mal à quelqu'un lui en veut : sans cela, il faudrait s'en vouloir à soi. Les plus honnêtes y arrivent.
    pub fn se_donner_raison(&mut self, fautif: u16, victime: u16, poids: i32, evt: Eid) {
        if fautif == victime || fautif == PERSONNE || victime == PERSONNE || poids < 20 { return; }
        let Some(a) = (0..self.fiefs.len()).filter(|&f| self.fiefs[f].vit() && self.fiefs[f].maison == fautif).max_by_key(|&f| (self.fiefs[f].titre as i32, self.fiefs[f].gens, f)).and_then(|f| self.ame_de(f as Fid)) else { return };
        // La foi tient lieu d'honneur : plus on se croit droit, plus il faut que l'autre l'ait mérité.
        let rancune = poids * (110 - a.trait_(Trait::Foi) - a.trait_(Trait::Compassion) / 4).max(0) / 160;
        if rancune < 5 { return; }
        let h = self.griefs.entry((fautif, victime)).or_insert((0, evt));
        h.0 = (h.0 + rancune.min(38)).min(200);
        h.1 = evt;
    }

    /// Pour chaque maison, celles qu'un mariage lui a unies et qui comptent encore. Fait une fois l'an, pour ne pas relire toutes les alliances à chaque bord.
    fn alliances_par_maison(&self) -> BTreeMap<u16, Vec<u16>> {
        let mut par: BTreeMap<u16, Vec<u16>> = BTreeMap::new();
        for (&(a, b), &jusque) in &self.alliances { if jusque > self.date { par.entry(a).or_default().push(b); par.entry(b).or_default().push(a); } }
        par
    }
    /// On juge une maison d'après celles qui lui sont attachées : ce que ses amies ont à dire de l'autre pèse dans ce qu'on en pense.
    pub fn par_les_siens(&self, m: u16, n: u16) -> i32 { let par = self.alliances_par_maison(); self.par_les_siens_selon(&par, m, n) }
    fn par_les_siens_selon(&self, par: &BTreeMap<u16, Vec<u16>>, m: u16, n: u16) -> i32 {
        if m == n || m == PERSONNE || n == PERSONNE { return 0; }
        let Some(amies) = par.get(&m) else { return 0 };
        let mut s = 0;
        for &autre in amies {
            if autre == n || autre == PERSONNE { continue; }
            s -= self.grief(autre, n) / 2;
            if self.alliances.get(&(autre.min(n), autre.max(n))).is_some_and(|&jusque| jusque > self.date) { s += 24; }
        }
        // Une bonne parole pèse moins qu'une mauvaise.
        (if s > 0 { s / 5 } else { s / 3 }).clamp(-25, 18)
    }

    /// Combien d'hommes une terre peut mettre en ligne, si ses vassaux viennent.
    pub fn force(&self, t: Fid) -> i64 { self.arbre(t).into_iter().filter(|&x| x == t || self.fiefs[x].loyal >= 30).map(|x| self.fiefs[x].propres as i64).sum::<i64>() * 7 / 100 }

    /// Au sortir de l'hiver, chacun regarde ses voisins.
    pub(super) fn conseils(&mut self) {
        let mut bords: BTreeMap<(u16, u16), u32> = BTreeMap::new();
        for &(_, _, a, b) in &self.bords { *bords.entry((a as u16, b as u16)).or_default() += 1; *bords.entry((b as u16, a as u16)).or_default() += 1; }
        // Par mer aussi, on a des voisins.
        for k in 0..self.lieux.len() { if !self.lieux[k].port || self.voies.de.len() <= k { continue; } let Some(a) = self.tete_de(k) else { continue }; for v in &self.voies.de[k] { if v.eau && v.dixiemes < 40 { if let Some(b) = self.tete_de(v.vers as usize) { if a != b { *bords.entry((a as u16, b as u16)).or_default() += 1; } } } } }
        self.revoltes();
        let forces: BTreeMap<u16, i64> = self.souverains().collect::<Vec<_>>().into_iter().map(|f| (f as u16, self.force(f))).collect();
        let siens = self.alliances_par_maison();
        self.ouvrir_les_portes(&bords, &forces, &siens);
        self.liguer(&bords, &forces, &siens);
        let force = |f: u16| forces.get(&f).copied().unwrap_or(1);
        let cle = self.cle("conseil");
        let mut choix: Vec<(i32, u16, u16)> = vec![];
        for (&(x, y), &n) in &bords {
            let (a, b) = (x as Fid, y as Fid);
            if !self.fiefs[a].souverain() || !self.fiefs[b].souverain() || self.fiefs[a].regence > self.date { continue; }
            let t = self.tension(a, b);
            if t.treve > self.date || self.en_guerre(a, b) || self.guerres_de(a) > 1 { continue; }
            let Some(moi) = self.ame_de(a) else { continue };
            let mut d = cle.pour2(self.cle_fief(a), self.cle_fief(b));
            // Ce qu'on croit de l'autre. Un homme rusé se trompe moins.
            let flou = 46 - moi.trait_(Trait::Ruse) / 3;
            let (nous, eux) = (force(x).max(1), (force(y) * (100 + d.entre(-flou, flou)) as i64 / 100).max(1));
            let ratio = (nous * 100 / eux).min(400) as i32;
            let (pa, pb) = (self.peuple_de(a) as u16, self.peuple_de(b) as u16);
            let faim = self.lieux[self.fiefs[a].siege as usize].assiette;
            let mut envie = t.charge / 6 + (moi.trait_(Trait::Ambition) - 50) * 7 / 10 + (moi.trait_(Trait::Courage) - 50) / 4 + ((ratio - 110) / 4).clamp(-60, 30) + self.haine(pa, pb) / 5 + self.grief(self.fiefs[a].maison, self.fiefs[b].maison) / 4 + self.grief(self.fiefs[b].maison, self.fiefs[a].maison) / 8 + self.par_les_siens_selon(&siens, self.fiefs[a].maison, self.fiefs[b].maison) + (n as i32).min(12);
            if faim < 88 { envie += 14; }
            if self.fiefs[b].regence > self.date { envie += 14; }
            if self.guerres_de(b) > 0 { envie += 10; }
            if self.allies(a, b) { envie -= 38; }
            // On ne prie pas pareil. Le pire, c'est quand on prie presque pareil.
            let (la, lb) = (self.fiefs[a].siege as usize, self.fiefs[b].siege as usize);
            let (ca, cb) = (self.lieux[la].culte, self.lieux[lb].culte);
            if ca != cb { envie += if self.foi.cultes[ca as usize].parent == cb || self.foi.cultes[cb as usize].parent == ca { 15 } else { 6 }; }
            envie += match self.effet(la) { super::foi::Effet::Glaive => 6, super::foi::Effet::Douceur => -9, _ => 0 };
            // Des marchands préfèrent payer.
            if self.fiefs[a].commune { envie -= 30; }
            // Un pays neuf veut s'étendre ; un vieux pays repu n'en a plus envie.
            let age = (self.date - self.fiefs[a].fonde) / 12;
            envie += if age < 90 { 6 } else if age > 260 { -8 } else { 0 };
            envie -= self.fiefs[a].las / 2 + self.guerres_de(a) as i32 * 34 + (moi.trait_(Trait::Compassion) - 50) / 5;
            if envie + d.entre(-22, 22) > 53 { choix.push((-envie, x, y)); }
        }
        choix.sort_unstable();
        let mut convoite: BTreeMap<u16, Fid> = BTreeMap::new();
        for (_, x, y) in choix {
            let (a, b) = (x as Fid, y as Fid);
            if !self.fiefs[a].souverain() || !self.fiefs[b].souverain() || self.en_guerre(a, b) || self.guerres_de(a) > 1 { continue; }
            let t = self.tension(a, b);
            let ratio = force(x) * 100 / force(y).max(1);
            let bord = self.arbre(b).into_iter().filter(|&f| f != b && self.fiefs[f].lieux.iter().any(|&l| self.lieux[l as usize].voisins.iter().any(|v| self.tete_de(v.0 as usize) == Some(a)))).max_by_key(|&f| (self.fiefs[f].propres, f));
            let but = if t.charge > 260 { But::Vengeance } else if ratio > 150 && self.fiefs[b].titre < Titre::Roi || ratio > 260 { But::Hommage } else if let Some(f) = bord { But::Terre(f as u16) } else if ratio > 105 { But::Hommage } else { But::Butin };
            // Ce qui pousse : une affaire, ou un hiver sans pain.
            let l = &self.lieux[self.fiefs[a].siege as usize];
            let faim = l.famine.filter(|&e| self.date - self.evts[e as usize].date < 30);
            let affaire = Some(t.evt).filter(|&e| e != RIEN);
            if self.declarer(a, b, but, if t.charge > 60 || faim.is_none() { affaire } else { faim }).is_none() { continue; }
            // Deux voisins convoitent la même terre : fussent-ils amis, ils ne le restent pas.
            match convoite.get(&y) {
                Some(&rival) if rival != a => {
                    let (m, n) = (self.fiefs[a].maison, self.fiefs[rival].maison);
                    if m != n && m != PERSONNE && n != PERSONNE && self.allies(a, rival) {
                        self.alliances.remove(&(m.min(n), m.max(n)));
                        self.en_vouloir(m, n, 12, t.evt);
                    }
                }
                Some(_) => {}
                None => { convoite.insert(y, a); }
            }
        }
    }

    /// On ne se bat pas contre celui-là. On lui apporte les clés avant qu'il les ait demandées.
    fn ouvrir_les_portes(&mut self, bords: &BTreeMap<(u16, u16), u32>, forces: &BTreeMap<u16, i64>, siens: &BTreeMap<u16, Vec<u16>>) {
        let cle = self.cle("ouvrir");
        for (&x, &n) in forces {
            let t = x as Fid;
            let gloire = self.fiefs[t].prestige;
            if !self.fiefs[t].souverain() || gloire < 40 || self.fiefs[t].victoires < 3 || self.fiefs[t].regence > self.date { continue; }
            let mut combien = 0;
            for y in bords.range((x, 0)..=(x, u16::MAX)).map(|b| b.0.1) {
                let u = y as Fid;
                let eux = forces.get(&y).copied().unwrap_or(1).max(1);
                if !self.fiefs[u].souverain() || self.en_guerre(t, u) || eux * 4 > n || combien > 3 { continue; }
                let Some(lui) = self.ame_de(u) else { continue };
                let peur = gloire / 2 + (n / eux).min(18) as i32 * 2 - lui.trait_(Trait::Courage) / 2 - self.grief(self.fiefs[t].maison, self.fiefs[u].maison) / 4 - self.haine(self.peuple_de(t) as u16, self.peuple_de(u) as u16) / 5 + self.par_les_siens_selon(siens, self.fiefs[u].maison, self.fiefs[t].maison);
                if !cle.pour2(self.cle_fief(t), self.cle_fief(u)).pct(peur.clamp(0, 64)) { continue; }
                combien += 1;
                let h = self.arrive(Evt::new(Genre::Hommage).a(self.fiefs[u].siege as usize).vers(self.fiefs[t].siege as usize).qui(lui.id).qui(self.fiefs[t].seigneur).trone(u).trone(t).n(self.fiefs[u].gens as i32, 1).car(self.fiefs[t].evt).pese(4 + self.fiefs[u].titre as i32 * 12));
                self.jurer(u, t);
                (self.fiefs[u].loyal, self.fiefs[u].evt) = (44, h);
            }
            if combien > 0 { self.recompter(t); }
        }
    }

    /// Quand l'un d'eux devient trop fort, les autres cessent un moment de se détester.
    fn liguer(&mut self, bords: &BTreeMap<(u16, u16), u32>, forces: &BTreeMap<u16, i64>, siens: &BTreeMap<u16, Vec<u16>>) {
        let force = |f: u16| forces.get(&f).copied().unwrap_or(0);
        let autour = |x: u16| bords.range((x, 0)..=(x, u16::MAX)).map(|b| b.0.1);
        let mut v: Vec<(i64, u16)> = forces.iter().map(|(&f, &n)| (n, f)).collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        v.truncate(6);
        let cle = self.cle("ligue");
        for (n, x) in v {
            let t = x as Fid;
            if !self.fiefs[t].souverain() || self.fiefs[t].titre < Titre::Duc || self.guerres_de(t) > 0 { continue; }
            // Ceux qui le touchent, et ceux qui touchent ceux-là.
            let mut pres: BTreeSet<u16> = autour(x).collect();
            for y in pres.clone() { pres.extend(autour(y)); }
            pres.remove(&x);
            let autres: i64 = pres.iter().map(|&y| force(y)).sum();
            let second = pres.iter().map(|&y| force(y)).max().unwrap_or(0);
            if n * 100 < autres * 42 || n * 10 < second * 14 { continue; }
            // La peur met des années à passer d'une cour à l'autre.
            let mut d = cle.pour(self.cle_fief(t));
            let part = (n * 100 / (n + autres)) as i32;
            if !d.pct((part - 22 + self.fiefs[t].prestige / 5).clamp(2, 34)) { continue; }
            let mut qui = vec![];
            for y in pres {
                let u = y as Fid;
                if !self.fiefs[u].souverain() || self.fiefs[u].titre < Titre::Comte || self.fiefs[u].regence > self.date || self.guerres_de(u) > 0 || self.allies(t, u) || self.fiefs[u].las > 50 { continue; }
                let Some(lui) = self.ame_de(u) else { continue };
                let peur = 34 + (n * 6 / force(y).max(1)).min(34) as i32 + (lui.trait_(Trait::Ruse) - 50) / 3 + self.tension(t, u).charge / 12 + self.haine(self.peuple_de(t) as u16, self.peuple_de(u) as u16) / 6 - self.par_les_siens_selon(siens, self.fiefs[u].maison, self.fiefs[t].maison);
                if cle.pour2(self.cle_fief(t), self.cle_fief(u)).pct(peur) { qui.push(y); }
            }
            let ensemble: i64 = qui.iter().map(|&y| force(y)).sum();
            if qui.len() < 3 || ensemble * 100 < n * 72 { continue; }
            let chef = qui.iter().copied().max_by_key(|&y| (force(y), y)).unwrap();
            let (siege, p) = (self.fiefs[chef as Fid].siege as usize, self.fiefs[chef as Fid].seigneur);
            if self.interdit(Genre::Ligue, siege, p) { continue; }
            let affaire = Some(self.tension(t, chef as Fid).evt).filter(|&e| e != RIEN);
            let e = self.arrive(Evt::new(Genre::Ligue).a(siege).vers(self.fiefs[t].siege as usize).qui(p).qui(self.fiefs[t].seigneur).trone(chef as Fid).trone(t).n(qui.len() as i32, ensemble as i32).car(self.fiefs[t].evt).car(affaire).pese(26 + self.fiefs[t].titre as i32 * 13));
            if let Some(g) = self.declarer(chef as Fid, t, But::Abaisser, Some(e)) { for y in qui { self.rejoindre(g, 0, y as Fid, e, false); } }
        }
    }

    /// Un vassal qui n'en peut plus, ou qui se croit assez fort. S'il part, d'autres le suivent.
    fn revoltes(&mut self) {
        let cle = self.cle("révolte");
        for v in 0..self.fiefs.len() {
            let x = &self.fiefs[v];
            if !x.vit() || x.suzerain == PERSONNE || x.loyal >= 19 || x.regence > self.date { continue; }
            let t = x.tete as Fid;
            let mut d = cle.pour(self.cle_fief(v));
            let (Some(lui), force, haut) = (self.ame_de(v), self.force(v), self.force(t)) else { continue };
            // On compte ceux qui viendraient.
            let amis: Vec<Fid> = self.branches[t].iter().map(|&w| w as Fid).filter(|&w| w != v && self.fiefs[w].loyal < 34 && self.fiefs[w].regence <= self.date).collect();
            let ensemble = force + amis.iter().map(|&w| self.force(w)).sum::<i64>();
            let chances = (ensemble * 100 / (haut - ensemble).max(1)).min(200) as i32 + lui.trait_(Trait::Courage) / 2 + if self.guerres_de(t) > 0 { 30 } else { 0 };
            if chances < 62 || !d.pct(34) { continue; }
            let e = self.arrive(Evt::new(Genre::Rupture).a(self.fiefs[v].siege as usize).qui(lui.id).n(amis.len() as i32, self.fiefs[v].gens as i32).trone(v).trone(t).car(self.lieux[self.fiefs[v].siege as usize].famine.filter(|&e| self.date - self.evts[e as usize].date < 40)).car(self.fiefs[v].evt).car(self.fiefs[t].evt).pese(18 + self.fiefs[t].titre as i32 * 9));
            self.rompre(v);
            for &w in &amis { self.rompre(w); self.fiefs[w].evt = e; }
            self.fiefs[v].evt = e;
            let g = self.declarer(t, v, But::Hommage, Some(e));
            if let Some(g) = g { for w in amis { self.rejoindre(g, 1, w, e, false); } }
            self.recompter(t);
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::Taille;

    /// Celui qui a fait du mal à quelqu'un lui en veut : sans cela, il faudrait s'en vouloir à soi. Les plus honnêtes y arrivent.
    #[test]
    fn se_donner_raison_n_a_qu_un_sens() {
        let mut t = Terre::creer(1, Taille::Royaume, None).unwrap();
        let a = t.lieux[0].ames.iter().copied().find(|a| a.age(t.date) >= 18 && 110 - a.trait_(Trait::Foi) - a.trait_(Trait::Compassion) / 4 >= 20).expect("un homme du commun qui se croit assez droit");
        let e = 0 as Eid;
        let m = t.fonder_une_maison(&a, 0, e);
        let n = t.fonder_une_maison(&a, 0, e);
        let f = t.fonder_un_fief(0, a, m, None, e);
        assert!(t.ame_de(f).is_some(), "la maison a bien un seigneur");
        // En vouloir va des deux côtés.
        t.en_vouloir(n, m, 40, e);
        assert_eq!(t.grief(m, n), 40);
        assert_eq!(t.grief(n, m), 40);
        // Celui qui a fait le mal ne s'en prend qu'à sa victime ; elle, n'a pas à se donner raison.
        let (avant_m, avant_n) = (t.grief(m, n), t.grief(n, m));
        t.se_donner_raison(m, n, 40, e);
        assert!(t.grief(m, n) > avant_m, "le fautif en veut un peu plus à sa victime");
        assert_eq!(t.grief(n, m), avant_n, "la victime n'a pas à se donner raison");
        // Un petit mal ne se justifie pas.
        let avant = t.grief(m, n);
        t.se_donner_raison(m, n, 10, e);
        assert_eq!(t.grief(m, n), avant, "sous vingt, on ne se donne pas raison");
    }

    /// On juge une maison d'après celles qui lui sont attachées, en bien comme en mal.
    #[test]
    fn on_juge_une_maison_par_les_siennes() {
        let mut t = Terre::creer(1, Taille::Royaume, None).unwrap();
        let (a, e) = (t.lieux[0].ames[0], 0 as Eid);
        let (m, k, n) = (t.fonder_une_maison(&a, 0, e), t.fonder_une_maison(&a, 0, e), t.fonder_une_maison(&a, 0, e));
        // M et K sont amies ; K en veut à N.
        t.alliances.insert((m.min(k), m.max(k)), t.date + 120);
        t.en_vouloir(k, n, 60, e);
        let rancune = t.par_les_siens(m, n);
        assert!(rancune < 0, "m juge n à travers son amie k qui lui en veut : {rancune}");
        // K et N s'allient : m en pense du bien.
        t.griefs.clear();
        t.alliances.insert((k.min(n), k.max(n)), t.date + 120);
        let amitie = t.par_les_siens(m, n);
        assert!(amitie > 0, "l'amie de m aime n : m en pense du bien : {amitie}");
        // Sans alliance, rien.
        t.alliances.clear();
        assert_eq!(t.par_les_siens(m, n), 0);
        // Une alliance échue ne compte plus.
        t.alliances.insert((m.min(k), m.max(k)), t.date - 1);
        t.en_vouloir(k, n, 60, e);
        assert_eq!(t.par_les_siens(m, n), 0);
    }
}
