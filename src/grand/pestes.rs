//! Les maladies et ce qui leur ressemble : la peste qui suit les charrettes, les bœufs qui se couchent, les sauterelles, et la danse.
//!
//! Repères : `Epidemie` passe de lieu en lieu par les routes et les bateaux, un mois à la fois (`contagion()`) ; ceux qui en réchappent portent `IMMUNE`. Une vallée sans route n'a rien vu, et personne ne sait pourquoi.

use super::ames::*;
use super::evts::{Eid, Evt, Genre};
use super::registre::Fin;
use super::Terre;
use std::collections::{BTreeMap, BTreeSet};

pub struct Epidemie {
    pub evt: Eid,
    /// Sur mille malades, combien meurent.
    pub mortelle: u32,
    /// Où elle est, depuis combien de mois, et pour combien.
    pub foyers: BTreeMap<u16, (u8, u8)>,
    pub vus: BTreeSet<u16>,
    pub morts: u32,
}

impl Terre {
    pub(super) fn contagion(&mut self) {
        self.semer_la_peste();
        for k in (0..self.malheurs.epidemies.len()).rev() {
            let mut p = self.malheurs.epidemies.swap_remove(k);
            self.un_mois_de_peste(&mut p);
            if !p.foyers.is_empty() { self.malheurs.epidemies.push(p); } else { self.apres_la_peste(&p); }
        }
    }

    /// Elle vient de loin, dans un navire où plus personne ne répond ; ou bien elle naît dans une ville assiégée.
    fn semer_la_peste(&mut self) {
        if self.gens < 90_000 || !self.malheurs.epidemies.is_empty() || self.date - self.malheurs.derniere_peste < 55 * 12 { return; }
        let mut d = self.cle("peste").des();
        let attente = (self.date - self.malheurs.derniere_peste) / 12;
        if !d.sur((attente as u32).min(300), 250_000) { return; }
        let sieges: Vec<usize> = (0..self.lieux.len()).filter(|&l| self.lieux[l].siege && self.lieux[l].ames.len() > 1500).collect();
        let ports: Vec<usize> = (0..self.lieux.len()).filter(|&l| self.lieux[l].port && self.lieux[l].ames.len() > 1200 && self.carte.cases[self.lieux[l].case as usize].cote).collect();
        let (l, navire) = if !sieges.is_empty() && d.pct(60) { (self.au_sort(&sieges, &mut d).unwrap(), 0) } else if !ports.is_empty() { (self.au_sort(&ports, &mut d).unwrap(), 1) } else { return };
        let cause = if navire == 0 { Some(self.lieux[l].plaie).filter(|&e| e != super::evts::RIEN) } else { None };
        let date = self.date;
        let temoin = self.lieux[l].ames.iter().filter(|a| a.age(date) > 15).nth(d.n(400) as usize).map_or(0, |a| a.id);
        if self.interdit(Genre::Peste, l, temoin) { return; }
        let e = self.arrive(Evt::new(Genre::Peste).a(l).qui(temoin).n(0, navire).car(cause));
        self.pendre_un_coupable(l, e);
        self.malheurs.derniere_peste = date;
        self.malheurs.epidemies.push(Epidemie { evt: e, mortelle: d.entre(330, 690) as u32, foyers: BTreeMap::from([(l as u16, (0, d.entre(4, 7) as u8))]), vus: BTreeSet::from([l as u16]), morts: 0 });
    }

    fn un_mois_de_peste(&mut self, p: &mut Epidemie) {
        let cle = self.cle("contagion");
        let foyers = std::mem::take(&mut p.foyers);
        let froid = matches!(self.date.rem_euclid(12), 11 | 0 | 1);
        for (l, (mois, duree)) in foyers {
            let k = l as usize;
            if !self.lieux[k].vivant() { continue; }
            // Un tiers l'attrape chaque mois, au plus fort ; ceux qui l'ont eue ne l'auront plus.
            let prudents = self.ville_sait(k, super::savoirs::QUARANTAINE);
            let prise = [18, 34, 30, 22, 14, 9, 6, 4][(mois as usize).min(7)] * if froid { 6 } else { 10 } / if prudents { 17 } else { 10 };
            let mortelle = p.mortelle;
            let mut morts = vec![];
            for a in &mut self.lieux[k].ames {
                let x = cle.pour(a.etoile).brut();
                if a.a(IMMUNE) || x % 100 >= prise as u64 { continue; }
                if (x >> 32) % 1000 < mortelle as u64 { morts.push(a.id); } else { a.etat |= IMMUNE; }
            }
            self.lieux[k].plaie = p.evt;
            p.morts += morts.len() as u32;
            let part = morts.len() * 100 / self.lieux[k].ames.len().max(1);
            self.toucher(p.evt, k, morts.len());
            self.retirer_les_morts(k, &morts, Fin::Peste, Some(p.evt));
            if part > 12 { self.oublier(k, part as i32, p.evt); }
            // Elle prend la charrette du marché, et le premier bateau.
            if mois >= 1 {
                for v in self.voies.de.get(k).cloned().unwrap_or_default() {
                    if p.vus.contains(&v.vers) || !self.lieux[v.vers as usize].vivant() || self.lieux[v.vers as usize].siege { continue; }
                    let gros = (self.lieux[v.vers as usize].ames.len() as u32).max(1).ilog2() as i32;
                    let part = if v.eau { 8 + gros * 2 - v.dixiemes as i32 / 14 } else { (gros * 2 - 3 - v.dixiemes as i32 / 2).max(1) };
                    let part = if self.ville_sait(v.vers as usize, super::savoirs::QUARANTAINE) { part / 2 } else { part };
                    let mut d = cle.pour2(self.cle_lieu(k), self.cle_lieu(v.vers as usize));
                    if d.pct(part) { p.vus.insert(v.vers); p.foyers.insert(v.vers, (0, d.entre(3, 7) as u8)); }
                }
            }
            if mois + 1 < duree { p.foyers.insert(l, (mois + 1, duree)); }
        }
        let n = p.vus.len() as i32;
        let navire = self.evts[p.evt as usize].n[1] % 2;
        self.peser_le_malheur(p.evt, p.morts as i32, n * 2 + navire);
        self.voies.vieux = true;
    }

    /// On compte ceux qui restent, et l'on s'aperçoit que ce sont eux qui font les prix.
    fn apres_la_peste(&mut self, p: &Epidemie) {
        if p.morts < 2000 { return; }
        let l = self.evts[p.evt as usize].lieu as usize;
        // Un pays entier où personne n'a rien eu.
        let epargne = (0..self.lieux.len()).filter(|&k| self.lieux[k].vivant() && !p.vus.contains(&(k as u16)) && self.lieux[k].ames.len() > 120 && self.lieux[k].voisins.iter().filter(|v| p.vus.contains(&v.0)).count() >= 2).max_by_key(|&k| (self.lieux[k].ames.len(), k));
        if let Some(k) = epargne { self.arrive(Evt::new(Genre::Epargnee).a(k).n(self.lieux[k].ames.len() as i32, 0).car(p.evt)); }
        if self.lieux[l].vivant() {
            let date = self.date;
            let q = self.lieux[l].ames.iter().filter(|a| a.metier.nourricier() && a.age(date) > 20).min_by_key(|a| (a.trait_(Trait::Compassion), a.id)).map_or(0, |a| a.id);
            let e = self.arrive(Evt::new(Genre::Salaires).a(l).qui(q).n(p.morts as i32, 0).car(p.evt));
            // Les seigneurs reçoivent moins, et le disent aux paysans.
            for f in 0..self.fiefs.len() { if self.fiefs[f].vit() && self.fiefs[f].lieux.iter().any(|x| p.vus.contains(x)) { self.fiefs[f].loyal = (self.fiefs[f].loyal - 9).max(0); self.fiefs[f].impot = (self.fiefs[f].impot + 4).min(26); self.fiefs[f].evt = e; } }
        }
    }

    /// Les bœufs se couchent et ne se relèvent pas. Au printemps, on s'attelle à leur place.
    pub(super) fn betes(&mut self) {
        let mut d = self.cle("bœufs").des();
        if self.gens < 30_000 || !d.sur(match self.taille { super::Taille::Royaume => 1, _ => 3 }, 170) { return; }
        let v: Vec<usize> = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant()).collect();
        let Some(l) = self.au_sort(&v, &mut d) else { return };
        let cle = self.cle("étables");
        let ici = self.lieux[l].case as usize;
        let large = d.entre(60, 260);
        let e = self.arrive(Evt::new(Genre::Boeufs).a(l).n(0, 0));
        let fin = self.date + d.entre(2, 5) * 12;
        let mut n = 0;
        for k in v { if self.carte.distance(ici, self.lieux[k].case as usize) < large && cle.pour(self.cle_lieu(k)).pct(82) { self.lieux[k].boeufs = fin; self.lieux[k].plaie = e; n += 1; } }
        let x = &mut self.evts[e as usize]; x.n = [n, (fin - x.date) / 12]; x.poids = (14 + (n as u32).max(1).ilog2() * 5) as u8;
    }

    /// Un nuage, au sud, qui fait du bruit.
    pub(super) fn sauterelles(&mut self) {
        let mut d = self.cle("sauterelles").des();
        let v: Vec<usize> = (0..self.lieux.len()).filter(|&l| { let c = &self.carte.cases[self.lieux[l].case as usize]; self.lieux[l].vivant() && c.chaud >= 13 && c.pluie < 620 }).collect();
        if v.len() < 6 || !d.sur((v.len() as u32 / 40).clamp(1, 14), 260) { return; }
        let Some(mut l) = self.au_sort(&v, &mut d) else { return };
        let e = self.arrive(Evt::new(Genre::Sauterelles).a(l).n(0, 0));
        let (dx, dy) = (d.entre(-3, 3), d.entre(-3, 3));
        let mut vus = BTreeSet::new();
        for _ in 0..d.entre(6, 34) {
            if !vus.insert(l) { break; }
            for k in std::iter::once(l).chain(self.lieux[l].voisins.iter().take(4).map(|v| v.0 as usize)).collect::<Vec<_>>() { if self.lieux[k].vivant() { let r = &mut self.lieux[k]; r.ravage = 88; r.grain = r.grain * 6 / 10; r.plaie = e; vus.insert(k); } }
            let (x, y) = self.carte.ou(self.lieux[l].case as usize);
            let Some(&(n, _)) = self.lieux[l].voisins.iter().filter(|v| !vus.contains(&(v.0 as usize))).max_by_key(|v| { let (a, b) = self.carte.ou(self.lieux[v.0 as usize].case as usize); ((a - x) * dx + (b - y) * dy, v.0) }) else { break };
            l = n as usize;
        }
        let n = vus.len() as i32;
        let x = &mut self.evts[e as usize]; x.n[0] = n; x.poids = (12 + (n as u32).max(1).ilog2() * 6) as u8;
        // On leur a fait un procès, dans les formes. Elles avaient un avocat.
        if d.pct(22) { let date = self.date; if let Some(q) = self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Pretre && a.age(date) > 24).max_by_key(|a| (a.trait_(Trait::Foi), a.id)).map(|a| a.id) { self.arrive(Evt::new(Genre::Proces).a(l).qui(q).n(d.entre(4, 12), 0).car(e)); } }
    }

    /// Une femme se met à danser sur la place. Au bout d'une semaine, elles sont quarante.
    pub(super) fn danser(&mut self) {
        let cle = self.cle("danse");
        for l in 0..self.lieux.len() {
            let n = self.lieux[l].ames.len();
            if n < 1800 || !self.lieux[l].vivant() { continue; }
            let mut d = cle.pour(self.cle_lieu(l));
            let mal = self.lieux[l].plaie;
            let dur = mal != super::evts::RIEN && self.date - self.evts[mal as usize].date < 60;
            if !dur || !d.sur(1, 450) { continue; }
            let date = self.date;
            let Some(q) = self.lieux[l].ames.iter().filter(|a| a.femme() && (17..50).contains(&a.age(date)) && a.rang < 2).nth(d.n((n / 5) as u32) as usize).map(|a| a.id) else { continue };
            if self.interdit(Genre::Danse, l, q) { continue; }
            let danseurs = d.entre(30, 420).min(n as i32 / 9);
            // Le médecin a dit que cela passerait en dansant. On a payé des musiciens.
            let musique = d.pct(66);
            let c = self.evts.len() as Eid;
            let morts = self.faucher(l, (danseurs * if musique { d.entre(16, 38) } else { d.entre(3, 9) } / 100) as usize, &mut d, |a, t| (14..60).contains(&a.age(t)) && a.rang < 2, Fin::Danse, Some(c));
            self.arrive(Evt::new(Genre::Danse).a(l).qui(q).n(morts as i32, danseurs * 2 + musique as i32).car(mal).pese(30 + (morts as u32).max(1).ilog2() as i32 * 5));
        }
    }
}
