//! Les mages : rares, nés de deux parents qui ne le savaient pas, et qui font peur. Un jour ils se rassemblent dans une ville ; un jour on l'assiège ; et là où le dernier sort est tombé, l'herbe est en verre. L'année d'après, il y en a davantage.
//!
//! Repères : le don s'éveille à quatorze ans dans `lieux.rs`. `mages()` compte ceux qui vivent et les rassemble. `Verre` avance case par case, en décembre (`avancer()`), prend les villages, s'arrête à l'eau, et peut-être à un mur. Une case de verre ne nourrit plus personne, et le sac de la ville des mages passe par `dernier_sort()`.

use super::ames::*;
use super::bourses::Bourse;
use super::des::Des;
use super::evts::{Eid, Evt, Genre, NULLE_PART};
use super::fiefs::{Fid, PERSONNE};
use super::registre::Fin;
use super::{Terre, PAS};
use std::collections::BTreeSet;

pub struct Verre {
    pub evt: Eid,
    pub cases: BTreeSet<u32>,
    /// Les dernières prises : c'est de là qu'il avance.
    pub bord: Vec<u32>,
    /// Le mur : l'événement, quand il sera fini, combien il en faut, et ce qu'il garde.
    pub mur: Option<(Eid, Date)>,
    pub garde: BTreeSet<u32>,
    pub villages: u32,
    pub fin: Option<Eid>,
    /// Il y a des mondes où rien ne l'arrête.
    pub sans_fin: bool,
}

impl Terre {
    // ---------- Ceux qui font peur ----------

    /// Combien ils sont, et s'ils ont enfin un endroit où l'on ne change pas de trottoir en les voyant.
    pub(super) fn mages(&mut self) {
        let (date, cle) = (self.date, self.cle("mages"));
        let mut d = cle.des();
        let v: Vec<(usize, Ame)> = self.lieux.iter().enumerate().filter(|(_, l)| l.mort.is_none()).flat_map(|(k, l)| l.ames.iter().filter(|a| a.a(MAGE)).map(move |a| (k, *a))).collect();
        let partant = |t: &Terre, a: &Ame| a.rang < 2 && !a.a(ATTEND) && a.metier != Metier::Captif && t.regne(a.id).is_none();
        if let Some((l, evt)) = self.folie.ville_des_mages {
            let l = l as usize;
            if !self.lieux[l].vivant() { self.folie.ville_des_mages = None; return; }
            let ici = self.lieux[l].case as usize;
            for (k, a) in v { if k != l && partant(self, &a) && self.carte.distance(ici, self.lieux[k].case as usize) < 700 && cle.pour(a.etoile).pct(16) { self.deplacer(k, l, a.id, true); } }
            // On y lit la nuit. On y trouve des choses que les autres chercheront un siècle.
            if d.pct(7) { let su = self.lieux[l].sait; if let Some(s) = (0..super::savoirs::SAVOIRS.len()).find(|&s| su >> s & 1 == 0) { self.trouver_une_idee(l, s, &mut d); } }
            // Et les voisins regardent les fenêtres.
            if let Some(t) = self.tete_de(l) { let voisins: BTreeSet<Fid> = self.bords.iter().filter_map(|&(_, _, a, b)| if a == t { Some(b) } else if b == t { Some(a) } else { None }).collect(); for w in voisins { if self.fiefs[w].souverain() && w != t { self.attiser(t, w, 13, evt); } } }
            return;
        }
        // Il faut avoir eu peur pour partir : un sort sur un champ de bataille, un procès.
        let peur = self.evts.iter().enumerate().rev().take_while(|(_, x)| x.date > date - 40 * 12).filter(|(_, x)| x.genre == Genre::Sortilege && x.n[0] > 40 || x.genre == Genre::Proces || x.genre == Genre::AnneesVolees).map(|(e, _)| e as Eid).next();
        let Some(peur) = peur else { return };
        if v.len() < 9 || self.folie.verre.is_some() || !d.sur(1, 60) { return; }
        let l = (0..self.lieux.len()).filter(|&l| { let x = &self.lieux[l]; x.vivant() && !x.siege && (900..9000).contains(&x.ames.len()) && x.fief != PERSONNE && self.fiefs[x.fief as Fid].siege as usize != l }).max_by_key(|&l| (v.iter().filter(|x| x.0 == l).count(), self.lieux[l].murs, l));
        let Some(l) = l else { return };
        let ici = self.lieux[l].case as usize;
        let doyen = v.iter().filter(|x| partant(self, &x.1)).min_by_key(|x| (x.1.ne, x.1.id)).map_or(0, |x| x.1.id);
        let e = self.arrive(Evt::new(Genre::VilleDesMages).a(l).qui(doyen).n(v.len() as i32, self.lieux[l].ames.len() as i32).car(peur));
        for (k, a) in v { if k != l && partant(self, &a) && (a.id == doyen || self.carte.distance(ici, self.lieux[k].case as usize) < 700) { self.deplacer(k, l, a.id, true); } }
        let f = self.lieux[l].fief as Fid;
        if let Some(k) = self.lieux[l].trouver(doyen) {
            self.fiefs[f].lieux.retain(|&x| x as usize != l);
            self.lieux[l].fief = PERSONNE;
            let maire = self.lieux[l].ames[k];
            let g = self.fonder_un_fief(l, maire, PERSONNE, None, e);
            self.devenir_commune(g);
        }
        self.lieux[l].livres = true;
        self.folie.ville_des_mages = Some((l as u16, e));
    }

    /// Le mur est tombé. Il restait quelqu'un, dans une tour, qui n'avait plus rien à garder.
    pub(super) fn dernier_sort(&mut self, a: usize, l: usize, cause: Eid, d: &mut Des) {
        if self.folie.ville_des_mages.is_none_or(|v| v.0 as usize != l) { return; }
        self.folie.ville_des_mages = None;
        let date = self.date;
        let Some(mage) = self.lieux[l].ames.iter().filter(|a| a.a(MAGE)).max_by_key(|a| (a.trait_(Trait::Courage) + a.age(date), a.id)).map(|a| a.id) else { return };
        let (dehors, dedans) = (self.armees[a].hommes.len(), self.lieux[l].ames.len());
        let e = self.arrive(Evt::new(Genre::DernierSort).a(l).qui(mage).trone(self.armees[a].tete as Fid).n(0, 0).car(cause));
        let n = dehors * d.entre(42, 80) as usize / 100;
        self.tuer_des_soldats(a, n, Fin::Magie, e, d);
        let m = self.faucher(l, dedans * d.entre(50, 88) as usize / 100, d, |a, _| a.id != mage, Fin::Magie, Some(e));
        if self.lieux[l].trouver(mage).is_some() { self.retirer_les_morts(l, &[mage], Fin::Magie, Some(e)); }
        self.peser_le_malheur(e, (n + m) as i32, m as i32);
        self.evts[e as usize].poids = 60;
        self.lieux[l].plaie = e;
    }

    // ---------- Le Verre ----------

    pub(super) fn verre(&mut self) {
        let mut d = self.cle("le verre").des();
        if let Some(v) = self.folie.verre.take() { let v = if v.fin.is_none() { self.avancer(v, &mut d) } else { v }; self.folie.verre = Some(v); return; }
        // Un sort trop grand, cette année.
        let debut = self.date - 12;
        let sort = self.evts.iter().enumerate().rev().take_while(|(_, x)| x.date > debut).filter(|(_, x)| x.genre == Genre::DernierSort || x.genre == Genre::Sortilege && x.n[0] >= 240).max_by_key(|(e, x)| (x.genre == Genre::DernierSort, x.n[0], *e)).map(|(e, x)| (e as Eid, x.lieu as usize, x.qui[0], x.genre));
        let Some((cause, l, qui, genre)) = sort else { return };
        if genre == Genre::Sortilege && !d.pct(9) { return; }
        // Un sort laisse sa trace un an : effacé un mois, il reviendrait le suivant.
        if self.interdits.iter().any(|i| i.genre == Genre::Verre && i.lieu as usize == l && (0..24).contains(&(self.date - i.date))) { return; }
        let case = self.lieux[l].case;
        let e = self.arrive(Evt::new(Genre::Verre).a(l).qui(qui).car(cause));
        let sans_fin = d.pct(7);
        let mut v = Verre { evt: e, cases: BTreeSet::new(), bord: vec![], mur: None, garde: BTreeSet::new(), villages: 0, fin: None, sans_fin };
        // Là où il est tombé, sauf la case du village : elle attendra.
        let autour: Vec<u32> = self.alentour(case as usize, 1).filter(|&i| i as u32 != case && self.carte.cases[i].terre()).map(|i| i as u32).collect();
        for i in autour { self.vitrifier(&mut v, i, &mut d); }
        self.folie.verre = Some(v);
    }
    /// L'eau l'arrête, on ne sait pas pourquoi.
    fn coule(&self, i: usize) -> bool { let c = &self.carte.cases[i]; !c.terre() || c.navigable() }

    fn avancer(&mut self, mut v: Verre, d: &mut Des) -> Verre {
        let (date, ans) = (self.date, (self.date - self.evts[v.evt as usize].date) / 12);
        // Il ralentit, sans qu'on ose le dire.
        let vite = if v.sans_fin { 5 } else { (5 - ans / 50).max(2) };
        let mut neuf = vec![];
        let mut garde = vec![];
        for &i in &v.bord {
            let mut libre = false;
            for j in self.alentour(i as usize, 1) {
                let j32 = j as u32;
                if v.cases.contains(&j32) || self.coule(j) || v.garde.contains(&j32) { continue; }
                libre = true;
                if d.pct(vite) { neuf.push(j32); }
            }
            if libre { garde.push(i); }
        }
        v.bord = garde;
        neuf.sort_unstable(); neuf.dedup();
        for i in neuf { self.vitrifier(&mut v, i, d); }
        // Ceux d'à côté finissent par se parler.
        if v.mur.is_none() && (v.villages >= 4 || v.cases.len() > 130) && !v.bord.is_empty() {
            let mut pays: BTreeSet<Fid> = BTreeSet::new();
            for &i in v.bord.iter().step_by(1 + v.bord.len() / 60) { for j in self.alentour(i as usize, 9).step_by(5) { if self.tenu[j] > 0 { if let Some(t) = self.tete_de(self.tenu[j] as usize - 1) { pays.insert(t); } } } }
            let grand = pays.iter().copied().filter(|&t| self.fiefs[t].seigneur != 0).max_by_key(|&t| (self.fiefs[t].gens, t));
            if let Some(t) = grand.filter(|&t| self.fiefs[t].gens > 5000 && d.pct(9)) {
                let km = v.bord.len() as i32 * PAS as i32;
                let fini = date + d.entre(11, 32) * 12;
                let e = self.arrive(Evt::new(Genre::Mur).a(self.fiefs[t].siege as usize).qui(self.fiefs[t].seigneur).trone(t).n(km, pays.len() as i32).car(v.evt));
                // Pour une fois, personne ne se bat.
                let p: Vec<Fid> = pays.into_iter().collect();
                for (i, &a) in p.iter().enumerate() { for &b in &p[i + 1..] { let t = self.tensions.entry((a.min(b) as u16, a.max(b) as u16)).or_default(); t.treve = t.treve.max(fini); t.charge /= 3; } }
                v.mur = Some((e, fini));
            }
        }
        if let Some((e, fini)) = v.mur {
            if v.garde.is_empty() {
                // On met les morts dedans. Il n'y a pas le temps de les ramener.
                let c = v.cases.iter().next().copied().unwrap_or(0) as usize;
                for (km, l) in self.autour_de(c, 220) { if d.pct(20 - km / 12) && self.lieux[l].vivant() { self.emporter_sans_bruit(l, 5, Fin::Accident, e, d); let f = self.lieux[l].fief; if f != PERSONNE { let n = self.fiefs[f as Fid].or / 12; self.payer(Bourse::Fief(f), Bourse::Lieu(l as u16), n); } } }
                if date >= fini {
                    let mut g = BTreeSet::new();
                    for &i in &v.bord { for j in self.alentour(i as usize, 1) { let j = j as u32; if !v.cases.contains(&j) { g.insert(j); } } }
                    if v.sans_fin { let l = self.evts[e as usize].lieu as usize; self.arrive(Evt::new(Genre::MurPasse).a(l).n(v.villages as i32, (date - self.evts[e as usize].date) / 12).car(e)); v.mur = Some((e, i32::MAX)); }
                    else { v.garde = g; }
                }
            }
        }
        let fini = v.bord.is_empty() || !v.garde.is_empty() || !v.sans_fin && ans > 190 && d.pct(4);
        if fini {
            let l = self.evts[v.mur.map_or(v.evt, |m| m.0) as usize].lieu as usize;
            let x = self.arrive(Evt::new(Genre::VerreArrete).a(l).n(ans, v.villages as i32).car(v.mur.map(|m| m.0)).car(v.evt));
            v.fin = Some(x);
        }
        v
    }

    /// Une case de plus. Ceux qui l'habitaient ont une nuit pour comprendre.
    fn vitrifier(&mut self, v: &mut Verre, i: u32, d: &mut Des) {
        if !v.cases.insert(i) { return; }
        v.bord.push(i);
        self.annales.verre.push((self.date, i));
        let k = self.tenu[i as usize];
        if k > 0 {
            let k = k as usize - 1;
            if self.lieux[k].case == i { v.villages += 1; self.quitter_le_verre(k, v.evt, d); }
            if self.lieux[k].mort.is_none() {
                self.lieux[k].cases.retain(|&x| x != i);
                self.lieux[k].terre -= self.carte.cases[i as usize].nourrit as i32;
                self.tenu[i as usize] = 0;
            }
        }
        let c = &mut self.carte.cases[i as usize];
        c.nourrit = 0;
        c.marche = 900;
    }
    fn quitter_le_verre(&mut self, k: usize, e: Eid, d: &mut Des) {
        let n = self.lieux[k].ames.len();
        self.lieux[k].plaie = e;
        let vers = self.lieux[k].voisins.iter().map(|v| v.0 as usize).find(|&j| j != k && self.lieux[j].vivant()).or_else(|| Some(self.autre_lieu(k)).filter(|&j| j != k && self.lieux[j].vivant()));
        let Some(vers) = vers else { return };
        let temoin = self.lieux[k].ames.get(d.n(n.max(1) as u32) as usize).map_or(0, |a| a.id);
        let x = self.arrive(Evt::new(Genre::PrisDansLeVerre).a(k).vers(vers).qui(temoin).n(0, n as i32).car(e).pese(8 + (n as u32 / 60).max(1).ilog2() as i32 * 6));
        let morts = self.faucher(k, n * d.entre(2, 14) as usize / 100, d, |a, _| a.id != temoin, Fin::Magie, Some(x));
        self.evts[x as usize].n[0] = morts as i32;
        for a in std::mem::take(&mut self.lieux[k].ames) { self.lieux[vers].accueillir(a); }
        self.lieux[vers].ranger();
        self.fermer_le_lieu(k);
    }
    /// Comme `emporter()`, pour un malheur qui dure : on ne le note pas chaque année.
    fn emporter_sans_bruit(&mut self, l: usize, part: i32, fin: Fin, e: Eid, d: &mut Des) { let n = self.lieux[l].ames.len() * part as usize / 1000; if n > 0 { self.faucher(l, n, d, |a, t| (14..60).contains(&a.age(t)) && a.rang < 2, fin, Some(e)); } }
}

const _: () = assert!(NULLE_PART == PERSONNE);
