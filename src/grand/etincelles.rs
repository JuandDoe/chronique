//! Les étincelles : une borne déplacée, une vache, une fiancée. Presque toujours, cela s'arrange. Quand cela ne s'arrange pas, quelqu'un meurt, puis un village brûle, et deux rois se retrouvent face à face sans plus savoir pourquoi.
//!
//! Repères : `etincelles()` fait vivre la frontière ; ce qui s'y passe s'ajoute à la `Tension` entre deux terres, comme des grains sur un tas de sable. `conseils()` décide des guerres : la tension, l'ambition, la faim et le calcul y entrent, et chaque guerre cite l'affaire qui l'a allumée.

use super::ames::*;
use super::evts::{Eid, Evt, Genre, RIEN};
use super::fiefs::{Fid, Titre, PERSONNE};
use super::guerre::But;
use super::registre::Fin;
use super::Terre;
use std::collections::BTreeMap;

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
    fn frontieres(&self) -> Vec<(usize, usize, Fid, Fid)> {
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
        for &(k, j, a, b) in bords.iter().filter(|x| (x.0 + x.1 * 7) % 12 == mois as usize) {
            // Le monde a changé depuis janvier.
            if self.tete_de(k) != Some(a) || self.tete_de(j) != Some(b) || !self.lieux[k].vivant() || !self.lieux[j].vivant() { continue; }
            if self.affaires.get(&(a.min(b) as u16, a.max(b) as u16)).is_some_and(|&n| n >= 2) { continue; }
            let charge = self.tension(a, b).charge;
            let mut d = cle.pour2(k as u64, j as u64);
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
    pub fn grief(&self, m: u16, n: u16) -> i32 { if m == n { 0 } else { self.griefs.get(&(m.min(n), m.max(n))).map_or(0, |h| h.0) } }
    pub fn en_vouloir(&mut self, m: u16, n: u16, combien: i32, evt: Eid) { if m != n && m != PERSONNE && n != PERSONNE { let h = self.griefs.entry((m.min(n), m.max(n))).or_insert((0, evt)); h.0 = (h.0 + combien).min(200); h.1 = evt; } }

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
        let force = |f: u16| forces.get(&f).copied().unwrap_or(1);
        let cle = self.cle("conseil");
        let mut choix: Vec<(i32, u16, u16)> = vec![];
        for (&(x, y), &n) in &bords {
            let (a, b) = (x as Fid, y as Fid);
            if !self.fiefs[a].souverain() || !self.fiefs[b].souverain() || self.fiefs[a].regence > self.date { continue; }
            let t = self.tension(a, b);
            if t.treve > self.date || self.en_guerre(a, b) || self.guerres_de(a) > 1 { continue; }
            let Some(moi) = self.ame_de(a) else { continue };
            let mut d = cle.pour2(x as u64, y as u64);
            // Ce qu'on croit de l'autre. Un homme rusé se trompe moins.
            let flou = 46 - moi.trait_(Trait::Ruse) / 3;
            let (nous, eux) = (force(x).max(1), (force(y) * (100 + d.entre(-flou, flou)) as i64 / 100).max(1));
            let ratio = (nous * 100 / eux).min(400) as i32;
            let (pa, pb) = (self.peuple_de(a) as u16, self.peuple_de(b) as u16);
            let faim = self.lieux[self.fiefs[a].siege as usize].assiette;
            let mut envie = t.charge / 6 + (moi.trait_(Trait::Ambition) - 50) * 7 / 10 + (moi.trait_(Trait::Courage) - 50) / 4 + ((ratio - 110) / 4).clamp(-60, 30) + self.haine(pa, pb) / 5 + self.grief(self.fiefs[a].maison, self.fiefs[b].maison) / 4 + (n as i32).min(12);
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
            self.declarer(a, b, but, if t.charge > 60 || faim.is_none() { affaire } else { faim });
        }
    }

    /// Un vassal qui n'en peut plus, ou qui se croit assez fort. S'il part, d'autres le suivent.
    fn revoltes(&mut self) {
        let cle = self.cle("révolte");
        for v in 0..self.fiefs.len() {
            let x = &self.fiefs[v];
            if !x.vit() || x.suzerain == PERSONNE || x.loyal >= 19 || x.regence > self.date { continue; }
            let t = x.tete as Fid;
            let mut d = cle.pour(v as u64);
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
            if let Some(g) = g { for w in amis { self.rejoindre(g, 1, w, e); } }
            self.recompter(t);
        }
    }
}
