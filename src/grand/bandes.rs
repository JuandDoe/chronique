//! Ceux qui marchent et ne rentrent pas le soir : un peuple entier dans ses chariots, des soldats que personne n'a payés, des paysans qui ont compté les pains.
//!
//! Repères : `Horde` est une armée qui emmène les siens (`Armee::suite`) ; `la_horde()` la lève après des années sans pluie, `en_route()` la mène de royaume en royaume, `s_installer()` ou `disperser()` la finit. `Troupe` garde des hommes entre deux guerres : on la loue, on oublie de la payer, elle se paie. `les_gueux()` se lèvent quand l'assiette est vide et l'impôt lourd.

use super::ames::*;
use super::bourses::Bourse;
use super::climat::Biome;
use super::des::Des;
use super::evts::{Eid, Evt, Genre, NULLE_PART};
use super::fiefs::{Fid, PERSONNE};
use super::guerre::{Armee, But, Homme};
use super::melee::Arme;
use super::registre::Fin;
use super::Terre;
use std::collections::BTreeMap;

pub struct Horde {
    pub evt: Eid,
    pub fief: u16,
    pub chef: Aid,
    /// Combien ils étaient au départ, et combien de pays ils ont cassés.
    pub partis: u32,
    pub pays: i32,
    /// Combien il en veut.
    pub envie: i32,
}

/// Des soldats qui se louent.
pub struct Troupe {
    pub or: i64,
    pub chef: Aid,
    pub evt: Eid,
    pub hommes: Vec<Homme>,
    pub ou: u16,
    /// Depuis quand personne ne les paie.
    pub libre: Date,
    /// Ce qu'on leur doit encore, et qui.
    pub du: Option<(u16, i64)>,
}

impl Terre {
    /// Chaque mois, après la campagne.
    pub(super) fn bandes(&mut self, mois: i32) {
        if mois == 2 { self.la_horde(); self.les_gueux(); }
        self.en_route();
        self.compagnies(mois);
        if mois == 9 { self.vieillir_en_route(); }
        self.pourvoir();
    }

    // ---------- La horde ----------

    /// Un peuple de l'herbe. Il n'a pas plu depuis des années, et quelqu'un leur a dit où il pleut.
    fn la_horde(&mut self) {
        if !self.hordes.is_empty() || self.date - self.derniere_horde < 220 * 12 { return; }
        let mut par_peuple: BTreeMap<u16, (usize, Vec<usize>)> = BTreeMap::new();
        for l in 0..self.lieux.len() {
            let c = &self.carte.cases[self.lieux[l].case as usize];
            if !self.lieux[l].vivant() || self.lieux[l].siege || !(c.biome == Biome::Steppe || c.pluie < 430 && c.biome != Biome::Montagne) { continue; }
            let x = par_peuple.entry(self.lieux[l].peuple).or_default();
            x.0 += self.lieux[l].ames.len(); x.1.push(l);
        }
        let Some((peuple, (gens, lieux))) = par_peuple.into_iter().max_by_key(|x| (x.1 .0, x.0)) else { return };
        if (gens as i64) < self.taille.mesure() * 3 / 2 { return; }
        let mut d = self.cle("horde").pour(self.cle_evt(self.peuples[peuple as usize].evt));
        // Ce qui les pousse : la terre qui ne boit plus, le ciel gris. Ou rien, quand c'est lui.
        let sec = lieux.iter().filter_map(|&l| self.secheresse(l)).max_by_key(|&e| (self.evts[e as usize].n[0], e)).filter(|&e| self.evts[e as usize].n[0] >= 5);
        let ciel = self.malheurs.ciel.filter(|c| c.1 > self.date).map(|c| c.0);
        let date = self.date;
        let meneur = lieux.iter().filter(|&&l| self.lieux[l].fief == PERSONNE || self.fiefs[self.lieux[l].fief as Fid].siege as usize != l).flat_map(|&l| self.lieux[l].ames.iter().filter(|a| !a.femme() && (22..46).contains(&a.age(date)) && a.rang < 2 && a.metier != Metier::Captif).map(move |a| (a.genie(), a.id, l))).max();
        let Some((talent, chef, ici)) = meneur else { return };
        let chance = if sec.is_some() { 26 } else if ciel.is_some() { 18 } else if talent > 992 { 4 } else { 1 };
        if !d.sur(chance, 1000) { return; }
        let Some(k) = self.lieux[ici].trouver(chef) else { return };
        let lui = self.lieux[ici].ames[k];
        // Ceux qui l'ont entendu parler, les plus proches d'abord : un monde ne part pas tout entier.
        let mut lieux = lieux;
        let case = self.lieux[ici].case as usize;
        lieux.sort_by_key(|&l| (self.carte.distance(case, self.lieux[l].case as usize), l));
        let mut reste = (self.gens / 4).min(230_000);
        lieux.retain(|&l| { let n = self.lieux[l].ames.len(); let va = n <= reste; reste = reste.saturating_sub(n); va });
        let gens: usize = lieux.iter().map(|&l| self.lieux[l].ames.len()).sum();
        if self.interdit(Genre::Horde, ici, chef) { return; }
        let e = self.arrive(Evt::new(Genre::Horde).a(ici).qui(chef).n(gens as i32, lieux.len() as i32).car(sec).car(ciel).car(self.lieux[ici].famine).pese(70 + (gens as u32 / 20_000).max(1).ilog2() as i32 * 6));
        self.derniere_horde = date;
        // Il les a tous réunis, l'un après l'autre.
        let vieux = self.lieux[ici].fief;
        if vieux != PERSONNE { self.fiefs[vieux as Fid].lieux.retain(|&x| x as usize != ici); self.lieux[ici].fief = PERSONNE; }
        let maison = self.fonder_une_maison(&lui, ici, e);
        let f = self.fonder_un_fief(ici, lui, maison, None, e);
        for &l in &lieux {
            let g = self.lieux[l].fief;
            if g == PERSONNE { self.donner_un_lieu(l, f); continue; }
            let g = g as Fid;
            if self.fiefs[g].siege as usize == l && self.fiefs[g].tete as Fid != f { self.rompre(g); self.jurer(g, f); self.fiefs[g].loyal = 90; }
        }
        // On attelle. Les vieux qui restent regardent la poussière jusqu'au soir.
        let (mut hommes, mut suite, mut partis) = (vec![], vec![], BTreeMap::new());
        for &l in &lieux {
            let mut v = vec![];
            self.lieux[l].ranger();
            let roi: Vec<Aid> = self.fiefs.iter().filter(|x| x.vit() && x.siege as usize == l && x.seigneur != chef).map(|x| x.seigneur).collect();
            let mut des = self.cle("chariots").pour(self.cle_lieu(l));
            if l != ici && des.pct(12) { continue; }
            self.lieux[l].ames.retain(|a| { let reste = a.id != chef && (a.rang >= 2 || roi.contains(&a.id) || a.metier == Metier::Captif || a.a(ATTEND) || a.age(date) > 60 && des.pct(60) || l == ici && des.pct(14)); if !reste { v.push(*a); } reste });
            let ids: Vec<Aid> = v.iter().map(|a| a.id).collect();
            for a in &mut self.lieux[l].ames { if a.conjoint != 0 && ids.binary_search(&a.conjoint).is_ok() { a.conjoint = 0; a.etat |= VEUF; } }
            for a in &mut v { if a.conjoint != 0 && ids.binary_search(&a.conjoint).is_err() { a.conjoint = 0; a.etat |= VEUF; } }
            partis.insert(l as u16, v.iter().filter(|a| !a.femme() && (16..56).contains(&a.age(date))).count() as u32);
            for a in v { if !a.femme() && (16..56).contains(&a.age(date)) { let arme = if des.pct(66) { Arme::Cheval } else { Arme::Arc }; hommes.push(Homme { ame: a, lieu: l as u16, fief: f as u16, arme }); } else { suite.push((l as u16, a)); } }
        }
        hommes.sort_unstable_by_key(|h| h.ame.id);
        let n = (hommes.len() + suite.len()) as u32;
        self.evts[e as usize].n = [n as i32, hommes.len() as i32];
        let mut a = Armee::partir(usize::MAX, 0, f, hommes, partis, ici as u16, e);
        (a.suite, a.errante, a.chef, a.genie, a.moral) = (suite, true, chef, talent, 26);
        a.vivres = n as i64 * 20;
        self.fiefs[f].gens = n;
        self.hordes.push(Horde { evt: e, fief: f as u16, chef, partis: n, pays: 0, envie: 1 + lui.trait_(Trait::Ambition) / 22 });
        self.armees.push(a);
        self.voies.vieux = true;
    }

    /// Un royaume, puis le suivant.
    fn en_route(&mut self) {
        for k in (0..self.hordes.len()).rev() {
            let f = self.hordes[k].fief as Fid;
            let Some(a) = self.armees.iter().position(|a| a.errante && a.tete as Fid == f) else { self.hordes.swap_remove(k); continue };
            let n = self.armees[a].hommes.len();
            let mort = !self.registre.vit(self.hordes[k].chef);
            // Celui qui les avait réunis n'est plus là. Ses lieutenants se regardent.
            let brisee = n < 60 || (n + self.armees[a].suite.len()) * 5 < self.hordes[k].partis as usize || !self.fiefs[f].souverain();
            let g = self.armees[a].guerre as usize;
            let en_cours = g < self.guerres.len() && self.guerres[g].fin.is_none() && !brisee;
            if en_cours { continue; }
            if g < self.guerres.len() {
                let gagne = self.guerres[g].score > 0;
                let eux = self.guerres[g].ennemi;
                if gagne { self.hordes[k].pays += 1; }
                if brisee || !gagne && self.guerres[g].score < -50 { let h = self.hordes.swap_remove(k); self.disperser(h, a, eux); continue; }
                if gagne && (mort || self.hordes[k].pays >= self.hordes[k].envie || (n as u32) * 3 < self.hordes[k].partis / 3) { let h = self.hordes.swap_remove(k); self.s_installer(h, a, eux); continue; }
            } else if brisee { let h = self.hordes.swap_remove(k); self.disperser(h, a, NULLE_PART); continue; }
            // Où il y a de l'or, du grain, et des rois qui se croient loin.
            let ici = self.lieux[self.armees[a].ou as usize].case as usize;
            let cible = self.souverains().filter(|&x| x != f && self.fiefs[x].gens as i64 > self.taille.mesure() / 9).map(|x| { let km = self.carte.distance(ici, self.lieux[self.fiefs[x].siege as usize].case as usize) as i64; ((self.fiefs[x].gens as i64 + self.fiefs[x].or / 9) * 100 / (90 + km), x) }).max();
            let Some((_, x)) = cible else { let h = self.hordes.swap_remove(k); self.s_installer(h, a, NULLE_PART); continue };
            let e = self.hordes[k].evt;
            let Some(g) = self.declarer(f, x, But::Passage, Some(self.fiefs[f].evt.max(e))) else { continue };
            self.armees[a].guerre = g as u16;
            self.armees[a].camp = 0;
            self.armees[a].prises.clear();
            self.armees[a].route.clear();
            self.armees[a].reste = 0;
            self.fiefs[f].las = 0;
            // On a vu la fumée à trois jours de marche. Les vieilles querelles attendront.
            let (cle, ici) = (self.cle("fumée"), self.cle_fief(x));
            for z in self.souverains().collect::<Vec<_>>() {
                if z == f || z == x || self.guerres_de(z) > 0 || self.fiefs[z].regence > self.date { continue; }
                let km = self.carte.distance(self.lieux[self.fiefs[z].siege as usize].case as usize, self.lieux[self.fiefs[x].siege as usize].case as usize);
                if km < 420 && cle.pour2(ici, self.cle_fief(z)).pct(46 - km / 14 - self.haine(self.peuple_de(z) as u16, self.peuple_de(x) as u16) / 4) { self.rejoindre(g, 1, z, e, false); }
            }
        }
    }

    /// Ils descendent de cheval. Dans trente ans, leurs fils auront des vergers ; dans cent, un accent.
    fn s_installer(&mut self, h: Horde, a: usize, conquis: u16) {
        let a = self.congedier(a);
        let (ou, f) = (a.ou as usize, h.fief as Fid);
        // La capitale, si elle est à eux ; sinon la ville la plus proche où quelqu'un commande.
        let ici_meme = self.lieux[ou].fief;
        let ville = if conquis != NULLE_PART && self.fiefs[conquis as Fid].vit() { self.fiefs[conquis as Fid].siege as usize } else if ici_meme != PERSONNE && ici_meme as Fid != f { self.fiefs[ici_meme as Fid].siege as usize } else { ou };
        let peuple = self.lieux[self.fiefs[f].siege as usize].peuple;
        let ici = self.lieux[ville].case as usize;
        let mut v: Vec<(i32, usize)> = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && !self.lieux[l].siege).map(|l| (self.carte.distance(ici, self.lieux[l].case as usize), l)).filter(|x| x.0 < 160).collect();
        v.sort_unstable();
        let n = a.hommes.len() + a.suite.len();
        v.truncate((n / 130).max(1));
        if v.is_empty() { self.disperser_les_gens(a, h.evt, 0, NULLE_PART); return; }
        let e = self.arrive(Evt::new(Genre::Installation).a(ville).qui(a.chef).n(n as i32, v.len() as i32).trone(f).car(h.evt).car(self.guerres.get(a.guerre as usize).map(|g| g.derniere)).pese(56 + h.pays * 5));
        // Ceux d'un même village restent ensemble.
        let mut gens: BTreeMap<u16, Vec<Ame>> = BTreeMap::new();
        for x in a.hommes { gens.entry(x.lieu).or_default().push(x.ame); }
        for (l, x) in a.suite { gens.entry(l).or_default().push(x); }
        let chef = a.chef;
        for (i, (_, mut g)) in gens.into_iter().enumerate() {
            let vers = if g.iter().any(|x| x.id == chef) { ville } else { v[i % v.len()].1 };
            self.renouer(&mut g);
            let (anciens, neufs) = (self.lieux[vers].ames.len(), g.len());
            let (acc, ac2) = (self.lieux[vers].accent, self.lieux[self.fiefs[f].siege as usize].accent);
            for x in g { self.lieux[vers].accueillir(x); }
            self.lieux[vers].ranger();
            if neufs > anciens { self.lieux[vers].peuple = peuple; self.lieux[vers].accent = ac2; } else { let p = neufs as f32 / (neufs + anciens).max(1) as f32; for q in 0..3 { self.lieux[vers].accent[q] = acc[q] + (ac2[q] - acc[q]) * p; } }
            self.lieux[vers].evt = e;
        }
        // Il s'assied dans une chaise qui n'est pas à sa taille.
        let g = self.lieux[ville].fief;
        if g != PERSONNE && g as Fid != f && self.lieux[ville].trouver(chef).is_some() {
            let g = g as Fid;
            if self.fiefs[g].siege as usize == ville { self.chasser_du_trone(g, chef, e); }
            let k = self.lieux[ville].trouver(chef).unwrap();
            let lui = self.lieux[ville].ames[k];
            self.fiefs[f].seigneur = 0;
            self.vacances.push((f, Ame::default(), e));
            self.rompre(g);
            self.fiefs[g].maison = self.fiefs[f].maison;
            self.fiefs[g].evt = e;
            self.investir(g, lui, e);
            for x in self.branches[f].clone() { self.jurer(x as Fid, g); }
            self.jurer(f, g);
            for w in v.iter().take(40).map(|x| self.lieux[x.1].fief).filter(|&w| w != PERSONNE).collect::<std::collections::BTreeSet<_>>() { let w = w as Fid; if w != g && self.fiefs[w].souverain() && self.fiefs[w].gens < self.fiefs[g].gens * 3 + 4000 { self.jurer(w, g); self.fiefs[w].loyal = 48; } }
            self.fiefs[g].prestige = 60;
            self.recompter(g);
        } else if self.lieux[ville].trouver(chef).is_some() && self.regne(chef) == Some(f) { self.fiefs[f].seigneur = 0; self.vacances.push((f, Ame::default(), e)); }
        self.voies.vieux = true;
    }
    /// Celui qui était assis là n'y est plus.
    pub(super) fn chasser_du_trone(&mut self, g: Fid, par: Aid, e: Eid) {
        let (vieux, l) = (self.fiefs[g].seigneur, self.fiefs[g].siege as usize);
        if vieux == 0 || vieux == par { return; }
        self.fiefs[g].seigneur = 0;
        if self.lieux[l].trouver(vieux).is_some() {
            let x = self.arrive(Evt::new(Genre::Execution).a(l).qui(vieux).qui(par).trone(g).car(e).pese(16 + self.fiefs[g].titre as i32 * 11));
            self.retirer_les_morts(l, &[vieux], Fin::Supplice, Some(x));
        }
        self.vacances.retain(|v| v.0 != g);
    }
    /// Après des années de route, qui est encore marié à qui.
    fn renouer(&self, g: &mut [Ame]) {
        g.sort_unstable_by_key(|a| a.id);
        let ids: Vec<(Aid, Aid)> = g.iter().map(|a| (a.id, a.conjoint)).collect();
        for a in g { if a.conjoint != 0 && !ids.binary_search_by_key(&a.conjoint, |x| x.0).is_ok_and(|k| ids[k].1 == a.id) { a.conjoint = 0; a.etat |= VEUF; } a.etat &= !ATTEND; }
    }

    /// Une défaite de trop. Il y avait des enfants dans les chariots.
    fn disperser(&mut self, h: Horde, a: usize, eux: u16) {
        let a = self.congedier(a);
        let n = a.hommes.len() + a.suite.len();
        let e = self.arrive(Evt::new(Genre::HordeBrisee).a(a.ou as usize).qui(h.chef).n(n as i32, h.partis as i32).trone(h.fief as Fid).car(h.evt).car(self.guerres.get(a.guerre as usize).map(|g| g.derniere)).pese(50 + h.pays * 4));
        self.disperser_les_gens(a, e, 26, eux);
        let f = h.fief as Fid;
        if self.fiefs[f].vit() && (self.fiefs[f].seigneur == 0 || self.ame_de(f).is_none()) { self.fiefs[f].seigneur = 0; self.vacances.push((f, Ame::default(), e)); }
    }
    /// Village par village : les uns tués, les autres emmenés, le reste sur les routes.
    fn disperser_les_gens(&mut self, a: Armee, e: Eid, tues: i32, eux: u16) {
        let ici = self.lieux[a.ou as usize].case as usize;
        let mut pres: Vec<(i32, usize)> = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && !self.lieux[l].siege).map(|l| (self.carte.distance(ici, self.lieux[l].case as usize), l)).collect();
        pres.sort_unstable();
        pres.truncate(120);
        let maitres: Vec<usize> = if eux != NULLE_PART && self.fiefs[eux as Fid].vit() { self.arbre(eux as Fid).into_iter().flat_map(|f| self.fiefs[f].lieux.clone()).map(|l| l as usize).filter(|&l| self.lieux[l].vivant() && !self.lieux[l].siege).take(200).collect() } else { vec![] };
        if pres.is_empty() { return; }
        let mut gens: BTreeMap<u16, Vec<Ame>> = BTreeMap::new();
        for x in a.hommes { gens.entry(x.lieu).or_default().push(x.ame); }
        for (l, x) in a.suite { gens.entry(l).or_default().push(x); }
        let cle = self.cle("débandade");
        for (l, mut g) in gens {
            let mut d = cle.pour(self.cle_lieu(l as usize));
            let sort = d.entre(0, 99);
            if sort < tues { let (vivants, morts): (Vec<Ame>, Vec<Ame>) = g.into_iter().partition(|_| d.pct(18)); for x in &morts { self.mourir(x, a.ou as usize, Fin::Sac, Some(e)); } g = vivants; }
            self.renouer(&mut g);
            let captifs = sort < tues + 38 && !maitres.is_empty();
            let vers = if captifs { *d.choix(&maitres) } else { d.choix(&pres).1 };
            for mut x in g { if captifs && x.rang < 2 { x.metier = Metier::Captif; x.marque = e; } self.lieux[vers].accueillir(x); }
            self.lieux[vers].ranger();
        }
    }

    /// Sur la route aussi, on vieillit, et les garçons prennent un cheval.
    fn vieillir_en_route(&mut self) {
        let (cle, date) = (self.cle("chariot"), self.date);
        for a in 0..self.armees.len() {
            if !self.armees[a].errante { continue; }
            let (ou, evt) = (self.armees[a].ou as usize, self.armees[a].evt);
            let part = |x: &Ame| cle.pour(x.etoile).n(100_000) < risque(x.age(date), 2100);
            let (morts, vifs): (Vec<_>, Vec<_>) = std::mem::take(&mut self.armees[a].suite).into_iter().partition(|x| part(&x.1));
            for x in &morts { self.mourir(&x.1, ou, if x.1.age(date) > 60 { Fin::Vieillesse } else { Fin::Maladie }, Some(evt)); }
            let (grands, reste): (Vec<_>, Vec<_>) = vifs.into_iter().partition(|x| !x.1.femme() && (16..50).contains(&x.1.age(date)));
            let fief = self.armees[a].tete;
            self.armees[a].hommes.extend(grands.into_iter().map(|(l, x)| Homme { ame: x, lieu: l, fief, arme: Arme::Cheval }));
            self.armees[a].hommes.sort_unstable_by_key(|h| h.ame.id);
            self.armees[a].suite = reste;
        }
        for t in 0..self.troupes.len() {
            let (ou, evt) = (self.troupes[t].ou as usize, self.troupes[t].evt);
            let (morts, vifs): (Vec<Homme>, Vec<Homme>) = std::mem::take(&mut self.troupes[t].hommes).into_iter().partition(|h| cle.pour(h.ame.etoile).n(100_000) < risque(h.ame.age(date), 2600));
            for h in &morts { self.mourir(&h.ame, ou, Fin::Maladie, Some(evt)); }
            self.troupes[t].hommes = vifs;
        }
    }

    // ---------- Les compagnies ----------

    /// La guerre est finie, et eux ne savent rien faire d'autre. Ceux qui restent ensemble au lieu de rentrer.
    pub(super) fn garder_une_compagnie(&mut self, a: &mut Armee) {
        let d = self.date;
        let w = &self.guerres[a.guerre as usize];
        if a.hommes.len() < 500 || d - w.debut < 20 || self.troupes.iter().filter(|t| !t.hommes.is_empty()).count() > 9 { return; }
        let mut des = self.cle("compagnie").pour(self.cle_evt(a.evt));
        if !des.pct(20) { return; }
        let part = |h: &Homme| h.ame.conjoint == 0 && h.ame.rang < 2 && h.ame.age(d) < 44 && (h.ame.metier == Metier::Soldat || h.ame.trait_(Trait::Courage) + h.ame.trait_(Trait::Ambition) - h.ame.trait_(Trait::Compassion) > 52);
        let (v, reste): (Vec<Homme>, Vec<Homme>) = std::mem::take(&mut a.hommes).into_iter().partition(part);
        a.hommes = reste;
        if v.len() < 160 { a.hommes.extend(v); a.hommes.sort_unstable_by_key(|h| h.ame.id); return; }
        let chef = v.iter().max_by_key(|h| (h.ame.genie() + h.ame.trait_(Trait::Ambition) * 4, h.ame.id)).unwrap().ame;
        let e = self.arrive(Evt::new(Genre::Compagnie).a(a.ou as usize).qui(chef.id).n(v.len() as i32, 0).trone(a.tete as Fid).car(self.guerres[a.guerre as usize].derniere).pese(12 + (v.len() as u32 / 100).max(1).ilog2() as i32 * 6));
        let mut v = v;
        for h in &mut v { h.ame.metier = Metier::Soldat; if matches!(h.arme, Arme::Fourche | Arme::Lance) { h.arme = Arme::Pique; } *a.partis.entry(h.lieu).or_insert(1) -= 1; }
        if let Ok(k) = v.binary_search_by_key(&chef.id, |h| h.ame.id) { v[k].ame.etat |= CONNU; let x = v[k].ame; self.retenir(&x, e); }
        self.troupes.push(Troupe { or: 0, chef: chef.id, evt: e, hommes: v, ou: a.ou, libre: d, du: None });
    }
    /// Une armée louée se défait : la compagnie revient à elle-même, et tend la main.
    pub(super) fn rendre_la_compagnie(&mut self, a: Armee) {
        let t = a.troupe as usize;
        let d = self.date;
        self.troupes[t].hommes = a.hommes;
        self.troupes[t].ou = a.ou;
        self.troupes[t].libre = d;
        self.troupes[t].evt = self.guerres[a.guerre as usize].derniere;
        for h in &mut self.troupes[t].hommes { h.ame.etat &= !ATTEND; }
        if let Some((f, n)) = self.troupes[t].du.take() {
            let paye = if self.fiefs[f as Fid].vit() { self.payer(Bourse::Fief(f), Bourse::Troupe(t as u16), n) } else { 0 };
            if paye * 2 < n { self.troupes[t].du = Some((f, n - paye)); }
        }
    }

    fn compagnies(&mut self, mois: i32) {
        for t in 0..self.troupes.len() {
            let n = self.troupes[t].hommes.len();
            if n == 0 { continue; }
            let mut d = self.cle("troupe").pour(self.cle_evt(self.troupes[t].evt));
            if n < 70 { self.poser_les_armes(t); continue; }
            if !self.registre.vit(self.troupes[t].chef) || !self.troupes[t].hommes.iter().any(|h| h.ame.id == self.troupes[t].chef) { let c = self.troupes[t].hommes.iter().max_by_key(|h| (h.ame.trait_(Trait::Ambition) + h.ame.trait_(Trait::Courage), h.ame.id)).unwrap().ame; self.troupes[t].chef = c.id; let e = self.troupes[t].evt; self.retenir(&c, e); }
            // Celui qui devait payer a oublié. Eux non.
            if let Some((f, du)) = self.troupes[t].du { if self.fiefs[f as Fid].vit() && self.date - self.troupes[t].libre >= 2 { self.troupes[t].du = None; self.se_payer(t, f as Fid, du, &mut d); continue; } }
            // Un roi qui se bat, et qui a de l'or.
            let prix = (n as i64 * self.cours / 420).max(n as i64 / 30 + 1);
            if (2..=6).contains(&mois) {
                let ici = self.lieux[self.troupes[t].ou as usize].case as usize;
                let client = self.actives.iter().flat_map(|&g| (0..2).filter_map(move |c| Some((g, c)))).filter_map(|(g, c)| { let f = *self.guerres[g].camps[c].first()? as Fid; let km = self.carte.distance(ici, self.lieux[self.fiefs[f].siege as usize].case as usize); (self.fiefs[f].or >= prix / 2 && km < 380 && self.fiefs[f].las < 60).then_some((self.fiefs[f].or / prix.max(1) * 40 - km as i64, g, c, f)) }).max();
                if let Some((_, g, c, f)) = client.filter(|_| d.pct(45)) {
                    self.payer(Bourse::Fief(f as u16), Bourse::Troupe(t as u16), prix / 2);
                    self.troupes[t].du = Some((f as u16, prix / 2));
                    let hommes: Vec<Homme> = std::mem::take(&mut self.troupes[t].hommes).into_iter().map(|h| Homme { fief: f as u16, ..h }).collect();
                    let e = self.arrive(Evt::new(Genre::Embauche).a(self.troupes[t].ou as usize).qui(self.troupes[t].chef).qui(self.fiefs[f].seigneur).trone(f).n(n as i32, prix as i32).car(self.troupes[t].evt).car(self.guerres[g].evt).pese(10 + (n as u32 / 200).max(1).ilog2() as i32 * 5));
                    let mut a = Armee::partir(g, c, f, hommes, BTreeMap::new(), self.troupes[t].ou, e);
                    a.troupe = t as u16;
                    a.vivres = n as i64 * 20;
                    a.chef = self.troupes[t].chef;
                    a.genie = (self.genie_de(a.chef) + self.trait_de(a.chef, Trait::Guerre) * 2).min(999);
                    self.armees.push(a);
                    continue;
                }
            }
            self.vivre_sur_le_pays(t, &mut d);
            // Un an sans personne à qui se vendre. Il y a une ville, là, avec un mur bas.
            if self.date - self.troupes[t].libre > 10 && d.pct(16) { if !self.s_asseoir(t, &mut d) && d.pct(24) { self.poser_les_armes(t); } }
        }
    }
    /// Ils prennent ce qu'il y a, et vont voir plus loin.
    fn vivre_sur_le_pays(&mut self, t: usize, d: &mut Des) {
        let (l, n) = (self.troupes[t].ou as usize, self.troupes[t].hommes.len());
        if self.lieux[l].vivant() && !self.lieux[l].siege {
            let li = &mut self.lieux[l];
            li.grain -= (n as i64 * 9).min(li.grain.max(0) / 2);
            li.ravage = li.ravage.max(42);
            let or = li.or * 6 / 100;
            self.payer(Bourse::Lieu(l as u16), Bourse::Troupe(t as u16), or);
            if d.pct(30) { let e = self.troupes[t].evt; let k = d.entre(1, 6) as usize; self.faucher(l, k, d, |a, t| a.age(t) > 12 && a.rang < 2, Fin::Meurtre, Some(e)); self.lieux[l].plaie = e; }
        }
        let v: Vec<u16> = self.lieux[l].voisins.iter().map(|v| v.0).filter(|&j| self.lieux[j as usize].vivant()).collect();
        if !v.is_empty() { self.troupes[t].ou = *d.choix(&v); }
    }
    /// On leur devait de l'argent.
    fn se_payer(&mut self, t: usize, f: Fid, du: i64, d: &mut Des) {
        let n = self.troupes[t].hommes.len();
        let siege = self.fiefs[f].siege as usize;
        let e = self.arrive(Evt::new(Genre::Mutinerie).a(siege).qui(self.troupes[t].chef).qui(self.fiefs[f].seigneur).trone(f).n(n as i32, du.min(1 << 30) as i32).car(self.troupes[t].evt).pese(18 + self.fiefs[f].titre as i32 * 8));
        self.troupes[t].evt = e;
        self.troupes[t].ou = siege as u16;
        if self.lieux[siege].siege || self.garnison(siege) * (100 + self.lieux[siege].murs as usize) / 100 > n * 2 {
            // Trop de murs. On se paie sur les villages.
            for l in self.fiefs[f].lieux.clone().into_iter().take(6) { let l = l as usize; if self.lieux[l].siege || l == siege { continue; } let k = d.entre(2, 14) as usize; self.faucher(l, k, d, |a, _| a.rang < 2, Fin::Meurtre, Some(e)); let li = &mut self.lieux[l]; (li.ravage, li.plaie) = (80, e); let or = li.or * 7 / 10; self.payer(Bourse::Lieu(l as u16), Bourse::Troupe(t as u16), or); }
            return;
        }
        self.prendre_la_chaise(t, f, e, d);
    }
    /// Une compagnie sans maître se trouve une ville.
    fn s_asseoir(&mut self, t: usize, d: &mut Des) -> bool {
        let ici = self.lieux[self.troupes[t].ou as usize].case as usize;
        let n = self.troupes[t].hommes.len();
        let cible = (0..self.fiefs.len()).filter(|&f| self.fiefs[f].vit() && !self.lieux[self.fiefs[f].siege as usize].siege).map(|f| (self.carte.distance(ici, self.lieux[self.fiefs[f].siege as usize].case as usize), f)).filter(|x| x.0 < 90 && self.garnison(self.fiefs[x.1].siege as usize) * (100 + self.lieux[self.fiefs[x.1].siege as usize].murs as usize) / 100 < n * 3 / 2).max_by_key(|&(km, f)| (self.fiefs[f].propres as i32 - km * 40, f));
        let Some((_, f)) = cible else { return false };
        let e = self.troupes[t].evt;
        self.prendre_la_chaise(t, f, e, d);
        true
    }
    fn prendre_la_chaise(&mut self, t: usize, f: Fid, cause: Eid, d: &mut Des) {
        let (siege, chef) = (self.fiefs[f].siege as usize, self.troupes[t].chef);
        let n = self.troupes[t].hommes.len();
        let e = self.arrive(Evt::new(Genre::Condottiere).a(siege).qui(chef).qui(self.fiefs[f].seigneur).trone(f).n(n as i32, self.lieux[siege].ames.len() as i32).car(cause).pese(22 + self.fiefs[f].titre as i32 * 14));
        let k = d.entre(5, 40) as usize;
        self.faucher(siege, k, d, |a, t| !a.femme() && a.age(t) > 15 && a.rang < 2, Fin::Guerre, Some(e));
        self.chasser_du_trone(f, chef, e);
        // Ils se marient, ils ouvrent des auberges. Dans vingt ans, ils raconteront.
        let mut hommes: Vec<Ame> = std::mem::take(&mut self.troupes[t].hommes).into_iter().map(|h| h.ame).collect();
        self.renouer(&mut hommes);
        let ou = self.habitable(siege);
        for a in hommes { self.lieux[ou].accueillir(a); }
        self.lieux[ou].ranger();
        let or = self.troupes[t].or;
        self.payer(Bourse::Troupe(t as u16), Bourse::Fief(f as u16), or);
        let Some(k) = self.lieux[siege].trouver(chef) else { return };
        let lui = self.lieux[siege].ames[k];
        if self.fiefs[f].seigneur == 0 { let m = self.fonder_une_maison(&lui, siege, e); self.fiefs[f].maison = m; self.fiefs[f].evt = e; self.investir(f, lui, e); self.fiefs[f].loyal = 20; self.fiefs[f].prestige = -10; }
    }
    /// Ils n'ont plus l'âge. Chacun s'arrête où il est.
    fn poser_les_armes(&mut self, t: usize) {
        let mut l = self.troupes[t].ou as usize;
        if !self.lieux[l].vivant() { l = self.autre_lieu(l); }
        let mut v: Vec<Ame> = std::mem::take(&mut self.troupes[t].hommes).into_iter().map(|h| h.ame).collect();
        self.renouer(&mut v);
        let vers: Vec<usize> = std::iter::once(l).chain(self.lieux[l].voisins.iter().map(|v| v.0 as usize).filter(|&j| self.lieux[j].vivant())).collect();
        for (i, a) in v.into_iter().enumerate() { self.lieux[vers[i % vers.len()]].accueillir(a); }
        for &l in &vers { self.lieux[l].ranger(); }
        let or = self.troupes[t].or;
        self.payer(Bourse::Troupe(t as u16), Bourse::Lieu(l as u16), or);
    }

    // ---------- Les gueux ----------

    /// Quelqu'un a compté : tant de pains cuits, tant de pains mangés ici. Il le dit tout haut, sur une charrette.
    fn les_gueux(&mut self) {
        let cle = self.cle("gueux");
        for t in self.souverains().collect::<Vec<_>>() {
            if self.fiefs[t].gens < 6000 || self.fiefs[t].seigneur == 0 || self.guerres_de(t) > 1 || self.date - self.fiefs[t].gueux < 45 * 12 { continue; }
            let mut d = cle.pour(self.cle_fief(t));
            let v: Vec<usize> = self.arbre(t).into_iter().flat_map(|f| self.fiefs[f].lieux.clone()).map(|l| l as usize).filter(|&l| self.lieux[l].vivant() && !self.lieux[l].siege).collect();
            if v.is_empty() { continue; }
            let faim: Vec<usize> = v.iter().copied().filter(|&l| self.lieux[l].assiette < 84 && self.lieux[l].taux >= 12).collect();
            let durs = faim.len() * 100 / v.len();
            let sans_rois = self.effet(self.fiefs[t].siege as usize) == super::foi::Effet::SansRois;
            let riche = self.evts.get(self.fiefs[t].evt as usize).is_some_and(|e| e.genre == Genre::Salaires);
            if !d.sur((durs as u32).pow(2) / 60 + riche as u32 * 26 + sans_rois as u32 * 5, 1000) { continue; }
            let date = self.date;
            let source = if faim.is_empty() { &v } else { &faim };
            // Celui qui parle. Un prêtre sans église, un soldat qui boite, une fille d'auberge.
            let meneur = (0..14).map(|_| *d.choix(source)).filter(|&l| self.lieux[l].fief != PERSONNE && self.fiefs[self.lieux[l].fief as Fid].siege as usize != l).filter_map(|l| self.lieux[l].ames.iter().filter(|a| (19..56).contains(&a.age(date)) && a.rang < 2 && !a.a(ATTEND)).max_by_key(|a| (a.trait_(Trait::Parole) + a.trait_(Trait::Courage) / 2, a.id)).map(|a| (a.trait_(Trait::Parole), l, *a))).max_by_key(|x| (x.0, x.1));
            let Some((_, ici, lui)) = meneur else { continue };
            let case = self.lieux[ici].case as usize;
            let siens: Vec<usize> = v.iter().copied().filter(|&l| l != ici && self.carte.distance(case, self.lieux[l].case as usize) < 60 + durs as i32 && self.lieux[l].fief != PERSONNE && self.fiefs[self.lieux[l].fief as Fid].siege as usize != l && d.pct(34 + durs as i32 / 2)).collect();
            if siens.len() < 7 { continue; }
            let gens: usize = siens.iter().map(|&l| self.lieux[l].ames.len()).sum::<usize>() + self.lieux[ici].ames.len();
            self.fiefs[t].gueux = date;
            if self.interdit(Genre::Gueux, ici, lui.id) { continue; }
            let cause = self.lieux[ici].famine.filter(|&e| date - self.evts[e as usize].date < 40).or(Some(self.fiefs[t].evt).filter(|_| riche)).or(self.secheresse(ici));
            let e = self.arrive(Evt::new(Genre::Gueux).a(ici).qui(lui.id).qui(self.fiefs[t].seigneur).trone(t).n(siens.len() as i32 + 1, gens as i32).car(cause).car(self.fiefs[t].evt).pese(30 + self.fiefs[t].titre as i32 * 8 + (gens as u32 / 4000).max(1).ilog2() as i32 * 4));
            let vieux = self.lieux[ici].fief as Fid;
            self.fiefs[vieux].lieux.retain(|&x| x as usize != ici);
            self.lieux[ici].fief = PERSONNE;
            let m = self.fonder_une_maison(&lui, ici, e);
            let f = self.fonder_un_fief(ici, lui, m, None, e);
            for l in siens { self.donner_un_lieu(l, f); }
            self.fiefs[f].jacquerie = true;
            self.fiefs[f].impot = 2;
            self.fiefs[f].prestige = 40;
            self.recenser();
            self.declarer(t, f, But::Gueux, Some(e));
            self.voies.vieux = true;
        }
    }
    /// La fin des gueux. L'un, l'autre, ou une promesse.
    pub(super) fn finir_les_gueux(&mut self, roi: Fid, gueux: Fid, vainqueur: Option<usize>, e: Eid) {
        if !self.fiefs[gueux].vit() || !self.fiefs[roi].vit() { return; }
        self.fiefs[gueux].jacquerie = false;
        let (ici, chez) = (self.fiefs[gueux].siege as usize, self.fiefs[roi].siege as usize);
        let lui = self.fiefs[gueux].seigneur;
        let mut d = self.cle("gibets").pour(self.cle_fief(gueux));
        if vainqueur == Some(1) && lui != 0 && self.lieux[ici].trouver(lui).is_some() {
            // Il dort dans le lit du roi. Le matin, on lui demande quoi faire pour l'impôt.
            let x = self.arrive(Evt::new(Genre::RoiDesGueux).a(chez).qui(lui).qui(self.fiefs[roi].seigneur).trone(roi).n(self.fiefs[roi].gens as i32, 0).car(e).pese(40 + self.fiefs[roi].titre as i32 * 14));
            self.fiefs[gueux].seigneur = 0;
            self.vacances.push((gueux, Ame::default(), x));
            let m = self.fiefs[gueux].maison;
            self.couronner(lui, gueux, roi, x);
            (self.fiefs[roi].impot, self.fiefs[roi].evt, self.fiefs[roi].maison) = (5, x, m);
            return;
        }
        // On leur a tout promis. Ils sont rentrés. En novembre, on est venu les chercher un par un.
        let promis = vainqueur.is_none();
        let x = self.evts.len() as Eid;
        let mut pendus = 0;
        for l in self.fiefs[gueux].lieux.clone() {
            let l = l as usize;
            let n = self.lieux[l].ames.len() / d.entre(22, 60) as usize / (1 + promis as usize);
            pendus += self.faucher(l, n, &mut d, |a, t| !a.femme() && (15..60).contains(&a.age(t)) && a.rang < 3, Fin::Supplice, Some(x));
            self.lieux[l].plaie = x;
        }
        self.arrive(Evt::new(Genre::Pendus).a(ici).qui(self.fiefs[roi].seigneur).qui(lui).trone(roi).n(pendus as i32, promis as i32).car(e).pese(20 + (pendus as u32 / 10).max(1).ilog2() as i32 * 7));
        if lui != 0 && self.lieux[ici].trouver(lui).is_some() { self.fiefs[gueux].seigneur = 0; self.retirer_les_morts(ici, &[lui], Fin::Supplice, Some(x)); }
        // Chaque village retrouve un maître, et l'impôt de l'an dernier.
        let maitres: Vec<(usize, Fid)> = self.arbre(roi).into_iter().filter(|&f| f != gueux).map(|f| (self.lieux[self.fiefs[f].siege as usize].case as usize, f)).collect();
        for l in self.fiefs[gueux].lieux.clone() { let c = self.lieux[l as usize].case as usize; if let Some(&(_, f)) = maitres.iter().min_by_key(|m| (self.carte.distance(c, m.0), m.1)) { self.donner_un_lieu(l as usize, f); } }
        self.dissoudre(gueux);
        self.vacances.retain(|v| v.0 != gueux);
        self.recompter(roi);
    }
}

const _: () = assert!(PERSONNE == NULLE_PART);
