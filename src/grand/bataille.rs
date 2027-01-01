//! Deux armées se trouvent, ou se manquent. Quand elles se trouvent, `melee.rs` dit qui meurt ; ici, on enterre, on compte, et l'on apprend qui a tué le roi.
//!
//! Repères : `se_rencontrer()` à chaque pas ; `livrer()` range les armées, joue la bataille et en tire tout ; `Bataille` garde de quoi la revoir, homme par homme, mille ans après (`rejouer()`).

use super::ames::*;
use super::climat::Biome;
use super::des::Des;
use super::evts::{Eid, Evt, Genre, RIEN};
use super::fiefs::{Fid, PERSONNE};
use super::guerre::{Captif, Homme, Ordre};
use super::melee::{mener, Champ, Fort, Issue, Moment, Ost, Soldat, Sort, Vue};
use super::registre::Fin;
use super::Terre;

/// Un camp, tel qu'on le racontera.
#[derive(Clone, Debug, Default)]
pub struct Camp { pub tete: u16, pub chef: Aid, pub genie: i32, pub moral: i32, pub rancune: bool, pub hommes: u32, pub tues: u32, pub fuyards: u32, pub noyes: u32, pub blesses: u32, pub pris: u32, /// Qui était là. Vide, si la bataille était trop petite pour qu'on s'en souvienne.
    pub liste: Vec<Soldat> }

pub struct Bataille {
    pub evt: Eid,
    pub guerre: u16,
    pub lieu: u16,
    pub champ: Champ,
    pub camps: [Camp; 2],
    pub gagnant: u8,
    pub minutes: u16,
    pub forts: Vec<Fort>,
    /// Celui qui en a tué le plus.
    pub heros: Aid,
    pub coups: u8,
}
impl Bataille {
    pub fn morts(&self) -> u32 { self.camps.iter().map(|c| c.tues + c.fuyards + c.noyes).sum() }
    /// Revoir la bataille : même liste, même terrain, même graine.
    pub fn rejouer(&self, temoin: Option<&mut dyn FnMut(u32, &[Vue])>) -> Option<Issue> {
        if self.camps.iter().any(|c| c.liste.is_empty()) { return None; }
        let o = [0, 1].map(|k| { let c = &self.camps[k]; Ost { hommes: c.liste.clone(), chef: c.chef, genie: c.genie, moral: c.moral, rancune: c.rancune } });
        Some(mener([&o[0], &o[1]], &self.champ, temoin))
    }
}

/// À partir de combien d'hommes on garde la liste.
const MEMORABLE: usize = 1500;

impl Terre {
    /// Qui se trouve nez à nez ?
    pub(super) fn se_rencontrer(&mut self, mois: i32, pas: i32) {
        if self.armees.len() < 2 { return; }
        let mut paires = vec![];
        for a in 0..self.armees.len() { for b in a + 1..self.armees.len() {
            let (x, y) = (&self.armees[a], &self.armees[b]);
            if x.camp == y.camp && x.guerre == y.guerre || !self.en_guerre(x.tete as Fid, y.tete as Fid) { continue; }
            let suivant = |r: &super::guerre::Armee| r.route.last().filter(|_| r.reste > 0).map(|r| r.0);
            let meme = x.ou == y.ou;
            let croise = suivant(x) == Some(y.ou) && (suivant(y) == Some(x.ou) || y.route.is_empty()) || suivant(y) == Some(x.ou) && x.route.is_empty() || x.avant == y.ou && y.avant == x.ou;
            // À une vallée l'une de l'autre, chacune sur sa route.
            let frole = !meme && !croise && x.hommes.len() + y.hommes.len() > 3000 && !x.route.is_empty() && !y.route.is_empty() && x.manquee != y.evt && self.carte.distance(self.lieux[x.ou as usize].case as usize, self.lieux[y.ou as usize].case as usize) < 34;
            if meme || croise || frole { paires.push((a, b, meme, frole)); }
        } }
        for (a, b, meme, frole) in paires {
            if a >= self.armees.len() || b >= self.armees.len() { continue; }
            let (x, y) = (&self.armees[a], &self.armees[b]);
            if x.hommes.len() < 10 || y.hommes.len() < 10 || x.ordre == Ordre::Rentrer || y.ordre == Ordre::Rentrer { continue; }
            let mut d = self.cle("rencontre").pour2(self.cle_evt(x.evt), self.cle_evt(y.evt).wrapping_add(pas as u64));
            let (n, m) = (x.hommes.len() as i64, y.hommes.len() as i64);
            // Une grande armée se voit de loin ; et pourtant.
            if !d.pct(if meme { 78 } else { 58 } + ((n + m) / 1500).min(20) as i32) {
                if frole {
                    let (l, t, u, e, f) = (x.ou as usize, x.tete as Fid, y.tete as Fid, x.evt, y.evt);
                    self.arrive(Evt::new(Genre::Croisement).a(l).trone(t).trone(u).n(n as i32, m as i32).car(e).car(f).pese(16 + ((n + m) / 500).max(1).ilog2() as i32 * 5));
                    (self.armees[a].manquee, self.armees[b].manquee) = (f, e);
                }
                continue;
            }
            // Chacun compte les feux d'en face, et se trompe un peu.
            let cran = |ar: &super::guerre::Armee, n: i64, m: i64, d: &mut Des| { let flou = 34 - ar.genie / 40; n * 100 / (m * (100 + d.entre(-flou, flou)) as i64 / 100).max(1) + (self.trait_de(ar.chef, Trait::Courage) - 50) as i64 / 2 + ar.moral as i64 / 3 };
            let (ca, cb) = (cran(x, n, m, &mut d), cran(y, m, n, &mut d));
            let assis = |ar: &super::guerre::Armee| ar.siege.is_some() || self.fiefs[ar.tete as Fid].siege == ar.ou;
            let (va, vb) = (ca > 62 || assis(x), cb > 62 || assis(y));
            if !va && !vb { continue; }
            // On a vu leurs feux de l'autre côté de la crête. On change de route.
            if frole {
                let (e, f) = (x.evt, y.evt);
                if va { self.armees[a].ordre = Ordre::Chercher(f); }
                if vb { self.armees[b].ordre = Ordre::Chercher(e); }
                (self.armees[a].manquee, self.armees[b].manquee) = (f, e); continue;
            }
            // Celui qui ne veut pas s'écarte, s'il le peut encore.
            if (!va || !vb) && d.pct(68) { let k = if va { b } else { a }; let t = self.fiefs[self.armees[k].tete as Fid].siege as usize; let ou = self.armees[k].ou as usize; self.armees[k].route = self.chemin(ou, t); self.armees[k].reste = 0; self.armees[k].moral -= 6; if self.armees[k].ou as usize == t { self.livrer(a, b, mois, &mut d); } continue; }
            self.livrer(a, b, mois, &mut d);
        }
    }

    /// Le terrain, tel que le premier camp le voit.
    fn terrain(&self, a: usize, b: usize, mois: i32, d: &mut Des) -> Champ {
        let (x, y) = (&self.armees[a], &self.armees[b]);
        let c = &self.carte.cases[self.lieux[x.ou as usize].case as usize];
        let (p, q) = (self.peuple_de(x.tete as Fid) as u16, self.peuple_de(y.tete as Fid) as u16);
        // Celui qui voit le mieux choisit où l'on se bat.
        let mieux = (x.genie - y.genie) / 160 + d.entre(-3, 3);
        let eau = if c.fleuve > 12 && d.pct(46) { if mieux + d.entre(-2, 2) >= 0 { 2 } else { 1 } } else { 0 };
        let cruel = 50 - (self.trait_de(x.chef, Trait::Compassion) + self.trait_de(y.chef, Trait::Compassion)) / 2;
        let chez = |ar: &super::guerre::Armee| ar.camp == 1 && self.fiefs[ar.tete as Fid].siege == ar.ou;
        Champ { graine: d.brut(), pente: (mieux * (c.pente as i32).min(60) / 60).clamp(-3, 3), eau, bois: matches!(c.biome, Biome::Foret | Biome::Taiga | Biome::Marais), boue: c.pluie > 700 && d.pct(if (5..=8).contains(&mois) { 16 } else { 44 }), haine: self.haine(p, q) + cruel > 72, sans_issue: if chez(x) { 1 } else if chez(y) { 2 } else { 0 } }
    }

    /// La bataille.
    pub(super) fn livrer(&mut self, a: usize, b: usize, mois: i32, d: &mut Des) {
        let champ = self.terrain(a, b, mois, d);
        let date = self.date;
        // Les amis qui campent au même endroit viennent aussi.
        let cotes: [Vec<usize>; 2] = [a, b].map(|k| { let (g, c, ou) = (self.armees[k].guerre, self.armees[k].camp, self.armees[k].ou); let mut v = vec![k]; v.extend((0..self.armees.len()).filter(|&j| j != k && j != a && j != b && self.armees[j].guerre == g && self.armees[j].camp == c && self.armees[j].ou == ou && self.armees[j].hommes.len() > 9)); v });
        let mut places: [Vec<(Aid, usize, usize)>; 2] = [vec![], vec![]];
        let osts = [0, 1].map(|c| {
            for &k in &cotes[c] { for (i, h) in self.armees[k].hommes.iter().enumerate() { places[c].push((h.ame.id, k, i)); } }
            places[c].sort_unstable();
            let hommes = places[c].iter().map(|&(_, k, i)| { let h = &self.armees[k].hommes[i]; Soldat { id: h.ame.id, lieu: h.lieu, fief: h.fief, bras: h.ame.trait_(Trait::Guerre) as u8, coeur: h.ame.trait_(Trait::Courage) as u8, age: h.ame.age(date).min(99) as u8, arme: h.arme, sait: h.ame.metier == Metier::Soldat || h.ame.rang >= 2, mage: h.ame.a(MAGE) } }).collect();
            let ar = &self.armees[cotes[c][0]];
            Ost { hommes, chef: ar.chef, genie: ar.genie, moral: ar.moral, rancune: self.rancuniers(&cotes[c]) }
        });
        let issue = mener([&osts[0], &osts[1]], &champ, None);
        let l = self.armees[a].ou as usize;
        let g = self.armees[a].guerre as usize;
        let n = [osts[0].hommes.len(), osts[1].hommes.len()];
        let morts: usize = (0..2).map(|c| issue.compter(c, Sort::mort)).sum();
        let gagne = issue.gagnant;
        let e = self.arrive(Evt::new(Genre::Bataille).a(l).qui(osts[gagne].chef).qui(osts[1 - gagne].chef).trone(self.armees[cotes[gagne][0]].tete as Fid).trone(self.armees[cotes[1 - gagne][0]].tete as Fid).n(morts as i32, (n[0] + n[1]) as i32)
            .car(self.armees[a].evt).car(self.armees[b].evt).car(self.guerres[g].evt).pese(6 + ((morts as u32 / 12).max(1).ilog2() as i32) * 7));
        if morts > 300 { self.se_souvenir(l, e); }
        self.premiere_fois(&issue, &osts, l, e);
        self.enterrer(&issue, &osts, &cotes, &places, &champ, l, e, d);
        // Le sort des camps.
        let bilan = |c: usize| Camp { tete: self.armees[cotes[c][0]].tete, chef: osts[c].chef, genie: osts[c].genie, moral: osts[c].moral, rancune: osts[c].rancune, hommes: n[c] as u32, tues: issue.compter(c, |s| matches!(s, Sort::Tue | Sort::Brule)) as u32, fuyards: issue.compter(c, |s| s == Sort::TueEnFuyant || s == Sort::Etouffe) as u32, noyes: issue.compter(c, |s| s == Sort::Noye) as u32, blesses: issue.compter(c, |s| s == Sort::Blesse) as u32, pris: issue.compter(c, |s| s == Sort::Pris) as u32, liste: vec![] };
        let mut camps = [bilan(0), bilan(1)];
        for c in 0..2 {
            let part = (camps[c].tues + camps[c].fuyards + camps[c].noyes) * 100 / camps[c].hommes.max(1);
            for &k in &cotes[c] {
                let t = self.armees[k].tete as Fid;
                for u in self.armees[k].bannieres.clone() { let las = &mut self.fiefs[u as Fid].las; *las = (*las + part as i32 * 6 / 10 + 3).min(100); }
                self.armees[k].moral = (self.armees[k].moral + if c == gagne { 12 } else { -34 }).clamp(-60, 40);
                if c != gagne {
                    if let Some(s) = self.armees[k].siege.take() { self.lieux[s.lieu as usize].siege = false; }
                    // Ce qui reste d'une armée battue rentre, ou se jette dans la première ville.
                    if self.armees[k].camp == 0 || part > 30 { self.armees[k].ordre = Ordre::Rentrer; } else { let (ou, vers) = (self.armees[k].ou as usize, self.fiefs[t].siege as usize); self.armees[k].route = self.chemin(ou, vers); self.armees[k].reste = 0; }
                }
            }
        }
        let (p, q) = (self.peuple_de(camps[0].tete as Fid) as u16, self.peuple_de(camps[1].tete as Fid) as u16);
        self.hair(p, q, (morts / 160).min(70) as i32 + champ.haine as i32 * 8, e);
        let w = &mut self.guerres[g];
        let camp_gagnant = self.armees[cotes[gagne][0]].camp as usize;
        for c in 0..2 { let k = self.armees[cotes[c][0]].camp as usize; w.morts[k] += camps[c].tues + camps[c].fuyards + camps[c].noyes; }
        let pertes = (camps[1 - gagne].tues + camps[1 - gagne].fuyards + camps[1 - gagne].noyes + camps[1 - gagne].pris) as i32 * 100 / camps[1 - gagne].hommes.max(1) as i32;
        let points = (14 + pertes).min(60);
        w.score = (w.score + if camp_gagnant == 0 { points } else { -points }).clamp(-100, 100);
        w.batailles += 1;
        w.derniere = e;
        let heros = (0..2).flat_map(|c| osts[c].hommes.iter().zip(&issue.sorts[c]).map(|(h, s)| (s.tues, h.id))).max().unwrap_or((0, 0));
        if n[0] + n[1] >= MEMORABLE { for c in 0..2 { camps[c].liste = osts[c].hommes.clone(); } }
        self.batailles.push(Bataille { evt: e, guerre: g as u16, lieu: l as u16, champ, camps, gagnant: gagne as u8, minutes: issue.minutes as u16, forts: issue.forts, heros: heros.1, coups: heros.0 });
        for k in cotes.concat() { let c = self.armees[k].chef; if self.armees[k].hommes.binary_search_by_key(&c, |h| h.ame.id).is_err() { self.remplacer_le_chef(k); } }
        self.remarquer(a.min(b), a.max(b), heros, e, d);
        self.un_nom_a_la_mode(e, gagne, d);
    }

    /// Ceux qui mènent les ailes : deux maisons qui ne se parlent plus.
    fn rancuniers(&self, v: &[usize]) -> bool {
        let mut n: std::collections::BTreeMap<u16, u32> = Default::default();
        for &k in v { for h in self.armees[k].hommes.iter().step_by(7) { *n.entry(h.fief).or_default() += 1; } }
        let mut n: Vec<(u32, u16)> = n.into_iter().map(|(f, n)| (n, f)).collect();
        n.sort_unstable_by(|a, b| b.cmp(a));
        n.truncate(4);
        n.iter().any(|x| n.iter().any(|y| x.1 < y.1 && self.grief_mutuel(self.fiefs[x.1 as Fid].maison, self.fiefs[y.1 as Fid].maison) > 24))
    }

    /// Chacun a son sort. Les morts au registre, les blessés sur la paille, les prisonniers sur la route.
    fn enterrer(&mut self, issue: &Issue, osts: &[Ost; 2], cotes: &[Vec<usize>; 2], places: &[Vec<(Aid, usize, usize)>; 2], champ: &Champ, l: usize, e: Eid, d: &mut Des) {
        let gagne = issue.gagnant;
        for c in 0..2 {
            let autre = self.armees[cotes[1 - c][0]].tete as Fid;
            let chez = self.habitable(self.fiefs[autre].siege as usize);
            let mut sortis: Vec<(usize, usize, Homme, Fin, bool)> = vec![];
            for (i, &(_, k, j)) in places[c].iter().enumerate() {
                let s = issue.sorts[c][i];
                let h = self.armees[k].hommes[j];
                match s.sort {
                    Sort::Vivant => {}
                    Sort::Tue => sortis.push((k, j, h, Fin::Guerre, false)),
                    Sort::TueEnFuyant => sortis.push((k, j, h, Fin::Fuite, false)),
                    Sort::Etouffe => sortis.push((k, j, h, Fin::Fuite, false)),
                    Sort::Noye => sortis.push((k, j, h, Fin::Noye, false)),
                    Sort::Brule => sortis.push((k, j, h, Fin::Magie, false)),
                    // Une nuit, une semaine : la plaie sent mauvais, et l'on sait.
                    Sort::Blesse => if d.pct(if c == gagne { 34 } else { 52 }) { sortis.push((k, j, h, Fin::Guerre, false)) } else if d.pct(30) { self.armees[k].hommes[j].ame.etat |= ESTROPIE },
                    Sort::Pris => sortis.push((k, j, h, Fin::Vivant, true)),
                }
            }
            let mut par_armee: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
            for &(k, j, ..) in &sortis { par_armee.entry(k).or_default().push(j); }
            for (k, mut v) in par_armee { v.sort_unstable(); let (mut q, mut i) = (0, 0); self.armees[k].hommes.retain(|_| { let sort = v.get(q) == Some(&i); i += 1; if sort { q += 1; } !sort }); }
            for (_, _, h, fin, pris) in sortis {
                if !pris { self.mourir(&h.ame, l, fin, Some(e)); continue; }
                let mut a = h.ame;
                // Celui qui reste derrière attend, où qu'il soit.
                self.faire_attendre(a.conjoint);
                if a.rang >= 3 || self.regne(a.id).is_some() {
                    let f = self.regne(a.id).unwrap_or(h.fief as Fid);
                    let x = self.arrive(Evt::new(Genre::Pris).a(l).qui(a.id).trone(f).trone(autre).car(e).pese(14 + self.fiefs[f].titre as i32 * 13));
                    let g = self.guerres.len(); let _ = g;
                    self.prison.push(Captif { ame: a, fief: f as u16, chez: autre as u16, evt: x, depuis: self.date });
                    continue;
                }
                // Les autres labourent chez le vainqueur, jusqu'à ce qu'on les oublie.
                a.metier = Metier::Captif; a.rang = 0; a.marque = e;
                self.lieux[chez].accueillir(a);
            }
            self.lieux[chez].ranger();
        }
        for f in &issue.forts {
            if f.quoi == Moment::ChefTue {
                let autre = 1 - f.camp as usize;
                let t = self.armees[cotes[f.camp as usize][0]].tete as Fid;
                let roi = self.fiefs[t].seigneur == 0;
                self.arrive(Evt::new(Genre::ChefTue).a(l).qui(f.qui).qui(f.par).trone(t).n(roi as i32, f.minute as i32).car(e).pese(8 + self.fiefs[t].titre as i32 * if roi { 14 } else { 6 }));
                if f.par != 0 { self.nommer_un_heros(f.par, e); }
                let _ = (autre, osts);
            } else if f.quoi == Moment::Sort {
                // Ce qu'il a pris au feu, il l'a donné en années.
                for k in cotes[f.camp as usize].iter().copied() { if let Ok(j) = self.armees[k].hommes.binary_search_by_key(&f.qui, |h| h.ame.id) { let a = &mut self.armees[k].hommes[j].ame; a.ne = a.ne.saturating_sub(12 * (8 + (f.n / 9).min(22)) as u16); a.etat |= CONNU; let a = *a; self.retenir(&a, e); } }
                self.arrive(Evt::new(Genre::Sortilege).a(l).qui(f.qui).n(f.n as i32, 0).car(e).pese(18 + (f.n / 20).max(1).ilog2() as i32 * 6));
            }
        }
        let _ = champ;
    }

    pub(super) fn nommer_un_heros(&mut self, p: Aid, e: Eid) {
        for k in 0..self.armees.len() { if let Ok(j) = self.armees[k].hommes.binary_search_by_key(&p, |h| h.ame.id) { let h = &mut self.armees[k].hommes[j].ame; h.etat |= CONNU; h.rang = h.rang.max(1); let a = *h; self.retenir(&a, e); return; } }
    }

    /// Quelqu'un que personne ne regardait. Une fois par siècle, celui-là voit la bataille comme on voit une carte.
    fn remarquer(&mut self, a: usize, b: usize, heros: (u8, Aid), e: Eid, d: &mut Des) {
        if heros.0 >= 7 { self.nommer_un_heros(heros.1, e); }
        for k in [a, b] {
            if self.armees[k].hommes.len() < 300 || self.armees[k].genie > 940 || self.armees[k].moral > -8 && !d.pct(25) { continue; }
            let Some(h) = self.armees[k].hommes.iter().filter(|h| h.ame.genie() > 975).max_by_key(|h| (h.ame.genie(), h.ame.id)).map(|h| h.ame) else { continue };
            if h.id == self.armees[k].chef || !d.pct(34) { continue; }
            let (l, t) = (self.armees[k].ou as usize, self.armees[k].tete as Fid);
            if self.interdit(Genre::Genie, l, h.id) { continue; }
            let x = self.arrive(Evt::new(Genre::Genie).a(l).qui(h.id).qui(self.armees[k].chef).trone(t).n(h.genie(), h.metier as i32).car(e).pese(30 + (h.genie() - 975)));
            self.nommer_un_heros(h.id, x);
            let j = self.armees[k].hommes.binary_search_by_key(&h.id, |h| h.ame.id).unwrap();
            self.armees[k].hommes[j].ame.metier = Metier::Soldat;
            self.armees[k].hommes[j].ame.rang = self.armees[k].hommes[j].ame.rang.max(2);
            (self.armees[k].chef, self.armees[k].genie) = (h.id, h.genie());
            self.armees[k].moral += 14;
            if self.armees[k].ordre == Ordre::Rentrer && self.armees[k].hommes.len() > 900 { self.armees[k].ordre = Ordre::Attendre; self.armees[k].route.clear(); }
        }
    }

    /// Après une grande victoire, une enfant sur huit porte le prénom de celle qui l'a remportée.
    fn un_nom_a_la_mode(&mut self, e: Eid, gagne: usize, d: &mut Des) {
        let b = self.batailles.last().unwrap();
        if b.morts() < 1200 { return; }
        let c = &b.camps[gagne];
        let (chef, t, morts) = (c.chef, c.tete as Fid, b.morts());
        let Some(x) = self.registre.proche(chef) else { return };
        let (prenom, p) = (x.prenom, self.peuple_de(t));
        let part = (40 + morts / 60).min(180) as u16;
        self.peuples[p].modes.retain(|m| m.0 != prenom);
        self.peuples[p].modes.push((prenom, part, self.date + d.entre(6, 22) * 12, e));
        if self.peuples[p].modes.len() > 3 { self.peuples[p].modes.remove(0); }
    }
}

const _: () = assert!(RIEN == u32::MAX && PERSONNE == u16::MAX);
