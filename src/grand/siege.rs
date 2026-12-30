//! Une ville fermée : le grain qui baisse, les bouches qu'on met dehors, la mine sous le rempart, et quelqu'un qui ouvre la porte. Puis trois jours.
//!
//! Repères : `poser_le_siege()`, `assieger()` à chaque pas de cinq jours, `prendre()` quand la ville tombe, `sac()` quand on ne retient plus personne. Le grain est celui de la ville : elle tient ce qu'elle a mis de côté.

use super::ames::*;
use super::bourses::Bourse;
use super::des::Des;
use super::evts::{Eid, Evt, Genre};
use super::fiefs::{Fid, Titre};
use super::guerre::{famille_de, Armee, But, Captif, Ordre};
use super::registre::Fin;
use super::Terre;

pub struct Siege {
    pub lieu: u16,
    pub depuis: Date,
    /// Combien de fois cinq jours.
    pub pas: i32,
    /// Ce qu'on a fait du mur, sur cent.
    pub breche: i32,
    pub evt: Eid,
    pub morts: u32,
    pub dehors: u32,
    /// Depuis combien de pas il n'y a plus rien.
    pub jeune: i32,
    pub chasses: bool,
    pub garnison: usize,
}

impl Terre {
    /// Ceux qui tiendraient un mur.
    pub fn garnison(&self, l: usize) -> usize { let d = self.date; self.lieux[l].ames.iter().map(|a| if a.metier == Metier::Soldat { 5 } else if !a.femme() && (16..56).contains(&a.age(d)) { 2 } else { 0 }).sum::<usize>() / 4 }

    pub(super) fn poser_le_siege(&mut self, a: usize, l: usize) {
        if self.lieux[l].siege { return; }
        let (t, evt, n) = (self.armees[a].tete as Fid, self.armees[a].evt, self.armees[a].hommes.len());
        let Some(eux) = self.tete_de(l) else { return };
        let gens = self.lieux[l].ames.len();
        let e = self.arrive(Evt::new(Genre::Siege).a(l).qui(self.armees[a].chef).qui(self.fiefs[eux].seigneur).trone(t).trone(eux).n(gens as i32, n as i32).car(evt).pese(8 + (gens as u32 / 100).max(1).ilog2() as i32 * 5));
        self.lieux[l].siege = true;
        self.voies.vieux = true;
        self.armees[a].route.clear();
        self.armees[a].siege = Some(Siege { lieu: l as u16, depuis: self.date, pas: 0, breche: 0, evt: e, morts: 0, dehors: 0, jeune: 0, chasses: false, garnison: 0 });
        self.armees[a].partie = self.armees[a].partie.max(n as u32);
    }

    /// Cinq jours de plus.
    pub(super) fn assieger(&mut self, a: usize, _pas: i32) {
        let Some(mut s) = self.armees[a].siege.take() else { return };
        let l = s.lieu as usize;
        let (n, t) = (self.armees[a].hommes.len(), self.armees[a].tete as Fid);
        let gens = self.lieux[l].ames.len();
        if gens == 0 || !self.lieux[l].vivant() { self.lieux[l].siege = false; return; }
        let mut d = self.cle("siège").pour2(self.cle_lieu(l), self.cle_evt(s.evt).wrapping_add(s.pas as u64));
        s.pas += 1;
        if s.pas % 4 == 1 || s.garnison == 0 { s.garnison = self.garnison(l).max(4); }
        let garnison = s.garnison;
        let affame = self.armees[a].moral < -30;
        if n < garnison / 3 || affame && d.pct(30) || !self.tete_de(l).is_some_and(|e| self.en_guerre(t, e)) {
            self.armees[a].siege = Some(s);
            let ar = &self.armees[a];
            let (evt, perdus) = (ar.siege.as_ref().unwrap().evt, ar.partie as i32 - n as i32);
            self.lieux[l].siege = false;
            self.arrive(Evt::new(Genre::SiegeLeve).a(l).trone(t).n(self.armees[a].siege.as_ref().unwrap().pas * 5, perdus).car(evt).car(Some(ar_fievre(&self.armees[a])).filter(|&e| e != u32::MAX)).pese(8 + (gens as u32 / 100).max(1).ilog2() as i32 * 4));
            let g = self.armees[a].guerre as usize;
            let k = if self.armees[a].camp == 0 { -18 } else { 18 };
            self.guerres[g].score = (self.guerres[g].score + k).clamp(-100, 100);
            self.armees[a].siege = None;
            self.armees[a].ordre = Ordre::Rentrer;
            return;
        }
        // Le pain.
        let besoin = gens as i64 * 128 / 100;
        let li = &mut self.lieux[l];
        let du_marche = li.recu.min(besoin); li.recu -= du_marche;
        let du_grenier = li.grain.min(besoin - du_marche); li.grain -= du_grenier;
        let reste = (li.recu + li.grain) / besoin.max(1);
        let manque = besoin - du_marche - du_grenier;
        if manque * 2 > besoin { s.jeune += 1; } else { s.jeune = (s.jeune - 1).max(0); }
        li.ravage = 88;
        // Ceux qui mangent et ne se battent pas.
        let maitre = self.fiefs[self.lieux[l].fief as Fid].seigneur;
        if !s.chasses && reste < 5 && s.pas > 6 && gens > 600 && self.trait_de(maitre, Trait::Compassion) < 52 { s.chasses = true; self.chasser_les_bouches(a, l, &mut s); }
        if s.jeune > 0 {
            // On a mangé les chevaux, puis les rats, puis le cuir.
            let part = [0, 9, 16, 26, 38, 46][s.jeune.min(5) as usize];
            let morts = self.faucher(l, gens * part / 1000 + 1, &mut d, |a, t| a.rang < 2 && (a.age(t) < 8 || a.age(t) > 50 || a.etoile.0 % 3 == 0), Fin::Siege, Some(s.evt));
            s.morts += morts as u32;
            let g = self.armees[a].guerre as usize;
            self.guerres[g].civils += morts as u32;
        }
        self.evts[s.evt as usize].n = [gens.max(self.evts[s.evt as usize].n[0] as usize) as i32, s.morts as i32 + s.dehors as i32];
        // La sape avance d'un pas par jour, quand la pierre le veut bien.
        let macons = self.armees[a].hommes.iter().step_by(9).filter(|h| matches!(h.ame.metier, Metier::Macon | Metier::Mineur | Metier::Forgeron)).count() as i32 * 9;
        let feu = self.armees[a].hommes.iter().step_by(11).filter(|h| h.arme == super::melee::Arme::Poudre).count() as i32 * 11;
        s.breche += 1 + (macons / 40).min(4) + (feu / 60).min(9) + self.armees[a].genie / 420 + (n / 9000).min(3) as i32;
        let murs = self.lieux[l].murs;
        // Quelqu'un, dedans, a faim, ou de l'or plein la main.
        let main = s.pas > 4 && self.main_ici(l) && d.pct(9);
        if main || s.pas > 4 && d.n(1000) < 3 + s.jeune as u32 * 7 {
            let date = self.date;
            if let Some(q) = (0..60).map(|_| self.lieux[l].ames[d.n(self.lieux[l].ames.len() as u32) as usize]).filter(|q| q.age(date) > 15 && q.trait_(Trait::Parole) < 34).min_by_key(|q| (q.trait_(Trait::Parole), q.id)) {
                let e = self.arrive(Evt::new(Genre::Trahison).a(l).qui(q.id).trone(t).n(s.pas * 5, 0).car(s.evt).pese(20 + (gens as u32 / 400).max(1).ilog2() as i32 * 6));
                // On a pendu celui-là. Ce n'était pas lui.
                if main { self.signer(e); }
                self.armees[a].siege = Some(s);
                self.tomber(a, l, e, true, &mut d);
                return;
            }
        }
        // On se rend, ou l'on essaie de passer.
        let cran = 4 + self.trait_de(maitre, Trait::Courage) / 9;
        if s.jeune > cran { let e = s.evt; self.armees[a].siege = Some(s); let pitie = self.trait_de(self.armees[a].chef, Trait::Compassion) > 34; self.tomber(a, l, e, !pitie, &mut d); return; }
        let ouvert = s.breche * 100 / (murs * 3).max(20);
        if ouvert >= 60 && d.pct(ouvert / 9 + (n * 3 / garnison) as i32) && n > garnison {
            // L'échelle, la brèche, et ceux qui passent les premiers.
            let force = n as i32 * 100 / garnison as i32 * (40 + ouvert.min(160)) / 100 + self.armees[a].genie / 12 + self.armees[a].moral;
            let tient = 150 + murs * 2 + d.entre(-60, 60);
            let perdus = (garnison as i32 * d.entre(20, 70) / 100).min(n as i32 / 4) as usize;
            let e = self.arrive(Evt::new(Genre::Assaut).a(l).qui(self.armees[a].chef).trone(t).n(perdus as i32, (force > tient) as i32).car(s.evt).pese(8 + (perdus as u32 / 30).max(1).ilog2() as i32 * 6));
            self.tuer_des_soldats(a, perdus, Fin::Guerre, e, &mut d);
            let dedans = self.faucher(l, garnison * d.entre(8, 30) as usize / 100, &mut d, |a, t| !a.femme() && (16..56).contains(&a.age(t)), Fin::Guerre, Some(e));
            s.morts += dedans as u32;
            self.armees[a].siege = Some(s);
            if force > tient { self.tomber(a, l, e, true, &mut d); } else { self.armees[a].moral -= 9; if let Some(s) = self.armees[a].siege.as_mut() { s.breche = s.breche * 6 / 10; } }
            return;
        }
        self.armees[a].siege = Some(s);
    }

    /// Des vieux, des enfants, entre deux murs. Ceux d'en face ne les laissent pas toujours passer.
    fn chasser_les_bouches(&mut self, a: usize, l: usize, s: &mut Siege) {
        let date = self.date;
        let laisse = self.trait_de(self.armees[a].chef, Trait::Compassion) > 57;
        let (li, cle) = (&self.lieux[l], self.cle("bouches"));
        let v: Vec<Ame> = li.ames.iter().filter(|x| x.rang < 2 && !x.a(CONNU) && (x.age(date) > 52 || x.metier == Metier::Mendiant || x.age(date) < 11 && li.foyer(x).0 % 3 == 0) && cle.pour(x.etoile).pct(64)).copied().collect();
        if v.is_empty() { return; }
        let e = self.arrive(Evt::new(Genre::Bouches).a(l).qui(self.fiefs[self.lieux[l].fief as Fid].seigneur).qui(self.armees[a].chef).n(v.len() as i32, laisse as i32).car(s.evt).pese(18 + (v.len() as u32 / 40).max(1).ilog2() as i32 * 7));
        s.dehors += if laisse { 0 } else { v.len() as u32 };
        let ids: Vec<Aid> = v.iter().map(|x| x.id).collect();
        if laisse { let vers = self.autre_ville(l); self.lieux[l].ames.retain(|x| ids.binary_search(&x.id).is_err()); for x in v { self.lieux[vers].accueillir(x); } self.lieux[vers].ranger(); self.recoudre(vers, &ids); self.recoudre(l, &ids); } else { self.retirer_les_morts(l, &ids, Fin::Siege, Some(e)); }
    }
    pub(super) fn autre_ville(&self, l: usize) -> usize { self.lieux[l].voisins.iter().map(|v| v.0 as usize).filter(|&j| self.lieux[j].vivant() && !self.lieux[j].siege).max_by_key(|&j| (self.lieux[j].ames.len(), j)).unwrap_or_else(|| self.autre_lieu(l)) }

    pub(super) fn tuer_des_soldats(&mut self, a: usize, n: usize, fin: Fin, e: Eid, d: &mut Des) {
        let total = self.armees[a].hommes.len();
        if total == 0 { return; }
        let mut v: Vec<usize> = (0..n).map(|_| d.n(total as u32) as usize).collect();
        v.sort_unstable(); v.dedup();
        let mut tues = vec![];
        let (mut q, mut i) = (0, 0);
        let (chef, ou) = (self.armees[a].chef, self.armees[a].ou as usize);
        self.armees[a].hommes.retain(|h| { let sort = v.get(q) == Some(&i); i += 1; if sort { q += 1; tues.push(h.ame); } !sort });
        for x in &tues { self.mourir(x, ou, fin, Some(e)); }
        let (g, c) = (self.armees[a].guerre as usize, self.armees[a].camp as usize);
        self.guerres[g].morts[c] += tues.len() as u32;
        if tues.iter().any(|x| x.id == chef) { self.remplacer_le_chef(a); }
    }

    /// On s'en va, l'hiver ou la paix aidant.
    pub(super) fn lever_le_siege(&mut self, a: &Armee) { let Some(s) = &a.siege else { return }; let l = s.lieu as usize; self.arrive(Evt::new(Genre::SiegeLeve).a(l).trone(a.tete as Fid).n(s.pas * 5, a.partie as i32 - a.hommes.len() as i32).car(s.evt).pese(8 + (self.lieux[l].ames.len() as u32 / 100).max(1).ilog2() as i32 * 4)); }

    /// Un bourg sans murs : on entre.
    pub(super) fn prendre(&mut self, a: usize, l: usize, _facile: bool) {
        let mut d = self.cle("prendre").pour2(self.cle_lieu(l), self.cle_evt(self.armees[a].evt));
        let e = self.armees[a].evt;
        let dur = self.trait_de(self.armees[a].chef, Trait::Compassion) < 44;
        self.tomber(a, l, e, dur && d.pct(60), &mut d);
    }

    /// La ville est tombée.
    fn tomber(&mut self, a: usize, l: usize, cause: Eid, sac: bool, d: &mut Des) {
        let (t, g, camp, chef) = (self.armees[a].tete as Fid, self.armees[a].guerre as usize, self.armees[a].camp as usize, self.armees[a].chef);
        let pas = self.armees[a].siege.take().map_or(0, |s| s.pas);
        self.lieux[l].siege = false;
        self.armees[a].prises.insert(l as u16);
        self.voies.vieux = true;
        let gens = self.lieux[l].ames.len();
        let eux = self.tete_de(l);
        let mut e = Evt::new(Genre::Chute).a(l).qui(chef).trone(t).n(gens as i32, pas * 5).car(cause).pese(6 + (gens as u32 / 100).max(1).ilog2() as i32 * 6);
        if let Some(x) = eux { e = e.trone(x); }
        let e = self.arrive(e);
        self.lieux[l].plaie = e;
        self.guerres[g].derniere = e;
        if sac { self.sac(a, l, e, d); }
        let f = self.lieux[l].fief as Fid;
        // Le maître de la maison, s'il y est encore.
        if f < self.fiefs.len() && self.fiefs[f].siege as usize == l {
            let p = self.fiefs[f].seigneur;
            if let Some(k) = self.lieux[l].trouver(p) {
                let x = self.lieux[l].ames[k];
                if self.trait_de(chef, Trait::Compassion) < 24 && self.grief(self.fiefs[f].maison, self.fiefs[t].maison) > 20 {
                    let m = self.arrive(Evt::new(Genre::Execution).a(l).qui(p).qui(chef).trone(f).car(e).pese(14 + self.fiefs[f].titre as i32 * 13));
                    self.retirer_les_morts(l, &[p], Fin::Supplice, Some(m));
                } else if self.fiefs[f].titre >= Titre::Comte && self.fiefs[f].suzerain != u16::MAX {
                    self.lieux[l].ames.remove(k);
                    if x.conjoint != 0 { if let Some(q) = self.lieux[l].trouver(x.conjoint) { self.lieux[l].ames[q].etat |= ATTEND; } }
                    self.prison.push(Captif { ame: x, fief: f as u16, chez: t as u16, evt: e, depuis: self.date });
                }
            }
        }
        let w = &mut self.guerres[g];
        let but = match w.but { But::Terre(x) if camp == 0 => x as Fid == f, _ => eux == Some(w.camps[1 - camp].first().map_or(usize::MAX, |&x| x as Fid)) && eux.is_some_and(|x| self.fiefs[x].siege as usize == l) };
        let points = if but { 100 } else { 24 };
        w.score = (w.score + if camp == 0 { points } else { -points }).clamp(-100, 100);
        self.armees[a].moral = (self.armees[a].moral + 10).min(40);
        self.armees[a].vivres += self.lieux[l].grain / 2;
        self.lieux[l].grain /= 2;
        self.armees[a].route.clear();
        self.armees[a].reste = 40;
        self.pourvoir();
    }

    /// Trois jours. Après, on ne sait plus qui a commencé.
    pub(super) fn sac(&mut self, a: usize, l: usize, cause: Eid, d: &mut Des) {
        let (t, g, chef) = (self.armees[a].tete as Fid, self.armees[a].guerre as usize, self.armees[a].chef);
        let gens = self.lieux[l].ames.len();
        let haine = self.haine(self.lieux[l].peuple, self.peuple_de(t) as u16);
        let dur = (60 - self.trait_de(chef, Trait::Compassion) + haine / 2 + (self.trait_de(chef, Trait::Folie) - 60).max(0)).clamp(0, 150);
        // Il est arrivé qu'on n'en laisse aucun.
        let part = if dur > 112 && d.pct(40) { d.entre(82, 97) } else { (3 + dur / 4 + d.entre(0, 9)).min(60) };
        let combien = (gens * part as usize / 100).min(self.armees[a].hommes.len() * 3);
        let e = self.arrive(Evt::new(Genre::Sac).a(l).qui(chef).trone(t).n(0, gens as i32).car(cause).pese(1));
        let feu = d.pct(20 + dur / 3);
        let brules = if feu { combien / 5 } else { 0 };
        let mut morts = self.faucher(l, combien - brules, d, |x, _| x.rang < 3 && x.metier != Metier::Captif, Fin::Sac, Some(e));
        morts += self.faucher(l, brules, d, |x, _| x.rang < 3, Fin::Feu, Some(e));
        let x = &mut self.evts[e as usize];
        x.n[0] = morts as i32;
        x.poids = (12 + (morts as u32 / 12).max(1).ilog2() * 7).min(100) as u8;
        if morts > 300 { self.se_souvenir(l, e); }
        if morts > 100 { self.fiefs[t].sacs += 1; }
        self.oublier(l, part + if feu { 25 } else { 0 }, e);
        self.guerres[g].civils += morts as u32;
        self.guerres[g].derniere = e;
        let or = self.lieux[l].or * 78 / 100;
        self.payer(Bourse::Lieu(l as u16), Bourse::Fief(t as u16), or);
        let li = &mut self.lieux[l];
        li.murs = li.murs * if feu { 3 } else { 7 } / 10;
        li.ravage = 95;
        li.biens /= 3;
        li.plaie = e;
        let (p, q) = (self.lieux[l].peuple, self.peuple_de(t) as u16);
        self.hair(p, q, 12 + (morts / 90).min(80) as i32, e);
        if let Some(f) = self.tete_de(l) { let (m, n) = (self.fiefs[f].maison, self.fiefs[t].maison); self.en_vouloir(m, n, 40, e); }
        self.fuir_le_pays(l, 22, d);
        // Ceux qu'on emmène.
        if dur > 30 && gens > 300 { self.deporter(a, l, 6 + dur / 8, e, d); }
        self.dernier_sort(a, l, e, d);
    }

    /// On emmène un quartier entier. Leurs enfants parleront une autre langue, et ne sauront pas tout de suite pourquoi.
    fn deporter(&mut self, a: usize, l: usize, part: i32, cause: Eid, d: &mut Des) {
        let t = self.armees[a].tete as Fid;
        let vers = self.fiefs[t].lieux.iter().map(|&x| x as usize).filter(|&x| x != l && self.lieux[x].vivant()).min_by_key(|&x| (self.lieux[x].ames.len(), x));
        let Some(vers) = vers else { return };
        let s = d.brut();
        let e = self.evts.len() as Eid;
        let n = self.emmener(l, vers, self.armees[a].hommes.len() / 3, |x, toit| x.rang < 2 && !x.a(CONNU) && famille_de(toit, s) < part as u64, |x| { x.metier = Metier::Captif; x.marque = e; });
        if n > 0 { self.arrive(Evt::new(Genre::Deportation).a(l).vers(vers).trone(t).n(n as i32, 0).car(cause).pese(10 + (n as u32 / 20).max(1).ilog2() as i32 * 6)); }
    }

    /// Des gens sont partis d'un côté, d'autres sont restés. Ceux que le mur a séparés ne se retrouveront pas.
    fn recoudre(&mut self, l: usize, partis: &[Aid]) {
        for k in 0..self.lieux[l].ames.len() {
            let a = self.lieux[l].ames[k];
            if a.conjoint == 0 || a.a(ATTEND) || a.metier == Metier::Captif || partis.binary_search(&a.conjoint).is_ok() == partis.binary_search(&a.id).is_ok() { continue; }
            let y = &mut self.lieux[l].ames[k]; y.conjoint = 0; y.etat |= VEUF;
        }
    }
}

fn ar_fievre(a: &Armee) -> Eid { a.fievre }
