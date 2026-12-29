//! La guerre : on la déclare, on lève les villages un par un, on marche, on a faim, on a la fièvre, et un jour on signe. Ceux qui partent sortent vraiment de leur village ; ceux qui rentrent y retrouvent leur place, si elle est encore à eux.
//!
//! Repères : `Guerre`, `Armee`, `But` ; `declarer()`, `lever()`, puis `campagne()` chaque mois, six pas de cinq jours. La bataille est dans `bataille.rs`, le siège dans `siege.rs`. `faire_la_paix()` règle les comptes, et prépare souvent la guerre suivante.

use super::ames::*;
use super::bataille::Bataille;
use super::bourses::Bourse;
use super::des::{ensemble, Des};
use super::evts::{Eid, Evt, Genre, NULLE_PART, RIEN};
use super::fiefs::{Fid, Titre, PERSONNE};
use super::lieux::Lieu;
use super::melee::Arme;
use super::registre::Fin;
use super::savoirs::{ARBALETE, EAU_BOUILLIE, ETRIER, GOUVERNAIL, PIQUE, POUDRE};
use super::siege::Siege;
use super::Terre;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

pub type Gid = usize;

/// Ce qu'on veut, quand on se bat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum But {
    /// Cette terre-là.
    Terre(u16),
    /// Qu'il plie le genou.
    Hommage,
    /// Le trône, pour celui-là.
    Trone(Aid),
    /// Rendre le mal.
    Vengeance,
    /// Du grain, de l'or, et rentrer.
    Butin,
    /// Les tombeaux des saints, ou ce qu'on en dit.
    Foi,
    /// Passer, et ne rien laisser debout.
    Passage,
    /// Remettre chacun à sa place.
    Gueux,
}
impl But { pub fn code(self) -> i32 { match self { But::Terre(_) => 0, But::Hommage => 1, But::Trone(_) => 2, But::Vengeance => 3, But::Butin => 4, But::Foi => 5, But::Passage => 6, But::Gueux => 7 } } }

pub struct Guerre {
    /// Les têtes de chaque camp. La première est celle dont c'est l'affaire.
    pub camps: [Vec<u16>; 2],
    /// Celui à qui on l'a déclarée, même s'il n'est plus là.
    pub ennemi: u16,
    pub but: But,
    pub evt: Eid,
    /// La dernière chose qui s'y est passée.
    pub derniere: Eid,
    pub debut: Date,
    pub fin: Option<Date>,
    pub morts: [u32; 2],
    pub civils: u32,
    pub batailles: u16,
    /// Où l'on en est, vu du premier camp : cent, il a gagné.
    pub score: i32,
}

/// Quelqu'un parti de chez lui.
#[derive(Clone, Copy, Debug)]
pub struct Homme { pub ame: Ame, pub lieu: u16, pub fief: u16, pub arme: Arme }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ordre { Attendre, Aller(u16), Rentrer }

pub struct Armee {
    pub guerre: u16,
    pub camp: u8,
    /// Sous la bannière de qui.
    pub tete: u16,
    pub chef: Aid,
    pub genie: i32,
    /// Par numéro.
    pub hommes: Vec<Homme>,
    /// Combien sont partis de chaque lieu.
    pub partis: BTreeMap<u16, u32>,
    pub ou: u16,
    /// Le chemin, le prochain pas à la fin : où, à combien de dixièmes de journée, et si c'est par eau.
    pub route: Vec<(u16, u16, bool)>,
    pub reste: i32,
    pub vivres: i64,
    pub moral: i32,
    /// La fièvre, sur dix mille et par pas.
    pub mal: i32,
    pub fievreux: u32,
    pub ordre: Ordre,
    pub evt: Eid,
    pub partie: u32,
    pub pilles: BTreeSet<u16>,
    /// Les villes où l'on est déjà entré.
    pub prises: BTreeSet<u16>,
    pub ravage: Eid,
    pub siege: Option<Siege>,
    pub fievre: Eid,
    /// Les femmes, les vieux et les enfants, dans les chariots, et le village d'où ils viennent.
    pub suite: Vec<(u16, Ame)>,
    /// Une horde ne rentre pas l'hiver : elle n'a plus de chez elle.
    pub errante: bool,
    /// Le dernier endroit où on l'a notée.
    pub vue: u16,
    /// La compagnie que l'on a louée.
    pub troupe: u16,
    /// Tous ceux qui sont partis, et d'où : de quoi graver une pierre.
    pub liste: Vec<(u16, Aid)>,
}

impl Armee {
    pub fn partir(guerre: Gid, camp: usize, tete: Fid, hommes: Vec<Homme>, partis: BTreeMap<u16, u32>, ou: u16, evt: Eid) -> Armee {
        Armee { guerre: guerre as u16, camp: camp as u8, tete: tete as u16, chef: 0, genie: 0, partie: hommes.len() as u32, liste: hommes.iter().map(|h| (h.lieu, h.ame.id)).collect(), hommes, partis, ou, route: vec![], reste: 0, vivres: 0, moral: 0, mal: 0, fievreux: 0, ordre: Ordre::Attendre, evt, pilles: BTreeSet::new(), prises: BTreeSet::new(), ravage: RIEN, siege: None, fievre: RIEN, suite: vec![], errante: false, vue: NULLE_PART, troupe: NULLE_PART }
    }
}

/// Quelqu'un d'important, enfermé chez un autre.
pub struct Captif { pub ame: Ame, pub fief: u16, pub chez: u16, pub evt: Eid, pub depuis: Date }

impl Terre {
    pub fn en_guerre(&self, x: Fid, y: Fid) -> bool { self.hostiles.contains(&(x as u16, y as u16)) }
    pub fn guerres_de(&self, t: Fid) -> usize { self.actives.iter().filter(|&&g| self.guerres[g].camps.iter().any(|c| c.contains(&(t as u16)))).count() }
    fn refaire_les_camps(&mut self) {
        self.hostiles.clear();
        for &g in &self.actives { let w = &self.guerres[g]; for &a in &w.camps[0] { for &b in &w.camps[1] { self.hostiles.insert((a, b)); self.hostiles.insert((b, a)); } } }
        self.voies.vieux = true;
    }

    /// La guerre est dite. Ceux qui ont juré de s'aider se comptent.
    pub fn declarer(&mut self, a: Fid, b: Fid, but: But, cause: Option<Eid>) -> Option<Gid> {
        if a == b || self.en_guerre(a, b) || !self.fiefs[a].souverain() || !self.fiefs[b].souverain() { return None; }
        let (ici, la) = (self.fiefs[a].siege as usize, self.fiefs[b].siege as usize);
        if self.interdit(Genre::Guerre, ici, self.fiefs[a].seigneur) { return None; }
        let haut = self.fiefs[a].titre.max(self.fiefs[b].titre) as i32;
        let bas = self.fiefs[a].titre.min(self.fiefs[b].titre) as i32;
        let e = self.arrive(Evt::new(Genre::Guerre).a(ici).vers(la).qui(self.fiefs[a].seigneur).qui(self.fiefs[b].seigneur).n(but.code(), (self.fiefs[a].gens + self.fiefs[b].gens) as i32).trone(a).trone(b).car(cause).car(self.vieux_tort(a, b)).car(self.fiefs[a].evt).pese(6 + bas * 13 + haut * 4));
        let g = self.guerres.len();
        self.guerres.push(Guerre { camps: [vec![a as u16], vec![b as u16]], ennemi: b as u16, but, evt: e, derniere: e, debut: self.date, fin: None, morts: [0; 2], civils: 0, batailles: 0, score: 0 });
        self.actives.push(g);
        self.refaire_les_camps();
        let mut d = self.cle("alliés").pour(g as u64);
        for z in self.souverains().collect::<Vec<_>>() {
            if z == a || z == b || self.guerres_de(z) > 0 || self.fiefs[z].regence > self.date { continue; }
            let (pour_a, pour_b) = (self.allies(z, a), self.allies(z, b));
            if pour_a == pour_b { continue; }
            let Some(lui) = self.ame_de(z) else { continue };
            // Une parole vaut ce que vaut celui qui l'a donnée.
            if d.pct(lui.trait_(Trait::Parole) + if pour_b { 8 } else { -22 }) { self.rejoindre(g, pour_b as usize, z, e); }
        }
        Some(g)
    }
    pub fn rejoindre(&mut self, g: Gid, camp: usize, f: Fid, cause: Eid) {
        if self.guerres[g].camps.iter().any(|c| c.contains(&(f as u16))) || !self.fiefs[f].souverain() { return; }
        self.guerres[g].camps[camp].push(f as u16);
        self.refaire_les_camps();
        if self.fiefs[f].titre >= Titre::Comte { let chef = self.guerres[g].camps[camp][0] as Fid; self.arrive(Evt::new(Genre::Ralliement).a(self.fiefs[f].siege as usize).qui(self.fiefs[f].seigneur).trone(f).trone(chef).n(g as i32, camp as i32).car(cause).pese(6 + self.fiefs[f].titre as i32 * 7)); }
    }
    /// Une terre a cessé d'être sa propre tête, ou n'existe plus : elle sort des guerres où elle était.
    pub(super) fn quitter_les_guerres(&mut self) {
        let mut change = false;
        for k in 0..self.actives.len() {
            let g = self.actives[k];
            for c in 0..2 { let v: Vec<u16> = self.guerres[g].camps[c].iter().copied().filter(|&t| self.fiefs[t as Fid].souverain()).collect(); if v.len() != self.guerres[g].camps[c].len() { self.guerres[g].camps[c] = v; change = true; } }
        }
        if change { self.refaire_les_camps(); }
    }

    // ---------- Partir ----------

    /// Le ban : tant d'hommes par village, et ceux dont c'est le métier. Leurs femmes attendent.
    fn lever(&mut self, g: Gid, camp: usize, t: Fid) -> bool {
        let d = self.date;
        let eux: i64 = self.guerres[g].camps[1 - camp].iter().map(|&x| self.force(x as Fid)).sum();
        // On ne vide pas un empire pour prendre un moulin. Mais chez soi, on se lève tous.
        let pleine = (self.fiefs[t].gens as i64 * 27 / 100).max(1);
        let part = ((eux * 230 / pleine).clamp(8, 100) * if camp == 1 { 36 } else { 25 } / 100).max(3) as u32;
        let cle = self.cle("ban");
        // Ce que chaque lieu doit : à quel fief il est, et si ce fief est riche.
        let mut du: Vec<Option<(u16, i32)>> = vec![None; self.lieux.len()];
        for f in self.arbre(t) {
            if f != t && self.fiefs[f].loyal < 30 { continue; }
            let riche = self.fiefs[f].titre as i32 + (self.fiefs[f].or > 200) as i32;
            for &l in &self.fiefs[f].lieux { du[l as usize] = Some((f as u16, riche)); }
        }
        let cases = &self.carte.cases;
        let [etrier, arbalete, pique] = [ETRIER, ARBALETE, PIQUE].map(|s| self.sait(self.peuple_de(t), s));
        let mut v: Vec<(u16, u16, i32, &mut Lieu)> = self.lieux.iter_mut().enumerate().filter_map(|(l, li)| du[l].filter(|_| li.vivant() && !li.siege).map(|(f, riche)| (l as u16, f, riche, li))).collect();
        let bans = ensemble(self.fiefs[t].gens as usize, &mut v, |_, (l, f, riche, li)| {
            let (biens, steppe) = (li.biens, cases[li.case as usize].pluie < 380);
            let mut partis = vec![];
            li.ames.retain(|a| {
                let age = a.age(d);
                if a.femme() || !(16..52).contains(&age) || a.metier == Metier::Captif || a.a(ESTROPIE) { return true; }
                let metier = a.metier == Metier::Soldat || a.rang >= 2;
                let mut des = cle.pour(a.id as u64);
                // Le dernier fils de la maison reste à la maison.
                if !des.sur(if a.rang >= 2 { 62 } else if metier { 90 } else { part }, 100) { return true; }
                let arme = match a.metier {
                    _ if a.rang >= 2 => Arme::Cheval,
                    Metier::Soldat => if des.pct(9 + *riche * 6 + etrier as i32 * 13) { Arme::Cheval } else if !pique || des.pct(62) { Arme::Epee } else { Arme::Pique },
                    _ if steppe && des.pct(55) => Arme::Cheval,
                    Metier::Berger => Arme::Arc,
                    Metier::Paysan | Metier::Captif | Metier::Mendiant => if des.pct(16) { Arme::Arc } else if des.pct(biens + 12) { Arme::Lance } else { Arme::Fourche },
                    _ => if des.pct(biens / 3) { if arbalete { Arme::Arbalete } else { Arme::Arc } } else if pique && des.pct(biens + 20) { Arme::Pique } else { Arme::Lance },
                };
                partis.push(Homme { ame: *a, lieu: *l, fief: *f, arme });
                false
            });
            for h in &partis { if h.ame.conjoint != 0 { if let Some(k) = li.trouver(h.ame.conjoint) { li.ames[k].etat |= ATTEND; } } }
            partis
        });
        let mut partis = BTreeMap::new();
        for b in &bans { if let Some(h) = b.first() { partis.insert(h.lieu, b.len() as u32); } }
        let mut hommes: Vec<Homme> = bans.concat();
        if hommes.len() < 12 { self.rentrer(hommes); return false; }
        hommes.sort_unstable_by_key(|h| h.ame.id);
        let n = hommes.len();
        // Une poudre noire, dans les pays qui savent. Une compagnie sur dix, puis une sur trois.
        let feu = self.savoir_du_feu(t);
        if feu > 0 { let mut des = cle.pour(1 << 50 | t as u64); for h in hommes.iter_mut().filter(|h| matches!(h.arme, Arme::Arc | Arme::Arbalete | Arme::Epee)) { if des.pct(feu) { h.arme = Arme::Poudre; } } }
        let siege = self.fiefs[t].siege;
        let e = self.arrive(Evt::new(Genre::Levee).a(siege as usize).qui(self.fiefs[t].seigneur).n(n as i32, partis.len() as i32).trone(t).car(self.guerres[g].derniere).pese(2 + (n as u32 / 40).max(1).ilog2() as i32 * 4));
        let vivres = self.fiefs[t].grain.min(n as i64 * 26).max(0);
        self.fiefs[t].grain -= vivres;
        let moral = if camp == 1 { 9 } else { 0 } - self.fiefs[t].las / 4 + self.fiefs[t].prestige / 12;
        let mut a = Armee::partir(g, camp, t, hommes, partis, siege, e);
        (a.reste, a.vivres, a.moral) = ((18 + self.fiefs[t].villages as i32 / 3).min(150), vivres + n as i64 * 4, moral);
        self.choisir_un_chef(&mut a);
        self.armees.push(a);
        true
    }

    /// Le maître mène, s'il en a l'âge et le cœur. Sinon, celui qu'on dit le meilleur ; on se trompe souvent.
    pub(super) fn choisir_un_chef(&mut self, a: &mut Armee) {
        let d = self.date;
        let maitre = self.fiefs[a.tete as Fid].seigneur;
        let lui = a.hommes.binary_search_by_key(&maitre, |h| h.ame.id).ok().map(|k| a.hommes[k].ame).filter(|x| x.age(d) >= 17 && x.trait_(Trait::Courage) > 30);
        let meilleur = a.hommes.iter().filter(|h| h.ame.rang >= 2 || h.ame.metier == Metier::Soldat || h.ame.a(CONNU)).max_by_key(|h| (h.ame.rang.min(3) as i32 * 60 + h.ame.trait_(Trait::Guerre) + if h.ame.a(CONNU) { genie(h.ame.id) / 3 } else { 0 }, Reverse(h.ame.id))).or(a.hommes.first()).map(|h| h.ame);
        let Some(x) = lui.or(meilleur) else { return };
        (a.chef, a.genie) = (x.id, (genie(x.id) + x.trait_(Trait::Guerre) * 2).min(999));
        if let Ok(k) = a.hommes.binary_search_by_key(&x.id, |h| h.ame.id) { a.hommes[k].ame.etat |= CONNU; let e = a.evt; self.retenir(&x, e); }
    }

    /// Des hommes retrouvent leur maison, ou ce qui en reste.
    pub(super) fn rentrer(&mut self, mut v: Vec<Homme>) {
        v.sort_unstable_by_key(|h| (h.lieu, h.ame.id));
        for g in v.chunk_by_mut(|a, b| a.lieu == b.lieu) {
            let mut l = g[0].lieu as usize;
            if self.lieux[l].mort.is_some() { l = self.autre_lieu(l); }
            self.lieux[l].ranger();
            for h in g.iter_mut() {
                let a = &mut h.ame;
                if a.conjoint == 0 { continue; }
                match self.lieux[l].trouver(a.conjoint) {
                    Some(k) if self.lieux[l].ames[k].conjoint == a.id => self.lieux[l].ames[k].etat &= !ATTEND,
                    _ => { a.conjoint = 0; a.etat |= VEUF; }
                }
            }
            for h in g { self.lieux[l].accueillir(h.ame); }
            self.lieux[l].ranger();
        }
    }
    /// Où l'on va quand son village n'existe plus.
    /// Ce lieu, s'il y reste quelqu'un ; sinon le plus proche. Un siège meurt en septembre, et l'on n'en choisit un autre qu'en décembre.
    pub fn habitable(&self, l: usize) -> usize { if self.lieux[l].vivant() { l } else { self.autre_lieu(l) } }
    pub fn autre_lieu(&self, l: usize) -> usize {
        let case = self.lieux[l].case as usize;
        (0..self.lieux.len()).filter(|&j| self.lieux[j].vivant()).min_by_key(|&j| (self.carte.distance(case, self.lieux[j].case as usize), j)).unwrap_or(l)
    }
    pub(super) fn ranger_les_lieux(&mut self) { for l in &mut self.lieux { l.ranger(); } }

    /// Une armée se défait. Chacun rentre, et l'on apprend dans chaque village qui ne rentre pas.
    pub(super) fn renvoyer(&mut self, mut a: Armee) {
        if a.troupe != NULLE_PART { self.rendre_la_compagnie(a); return; }
        if self.guerres[a.guerre as usize].fin.is_some() { self.garder_une_compagnie(&mut a); }
        let d = self.date;
        let mut des = self.cle("retour").pour(a.evt as u64);
        for l in a.partis.keys() { self.lieux[*l as usize].ranger(); }
        let mut revenus: BTreeMap<u16, u32> = BTreeMap::new();
        for h in &a.hommes { *revenus.entry(h.lieu).or_default() += 1; }
        self.rentrer(a.hommes);
        let mut liste = std::mem::take(&mut a.liste);
        liste.sort_unstable();
        let cause = [a.fievre, self.guerres[a.guerre as usize].derniere].into_iter().find(|&e| e != RIEN).unwrap_or(a.evt);
        for (l, partis) in a.partis {
            let l = l as usize;
            if self.lieux[l].mort.is_some() { continue; }
            self.lieux[l].ranger();
            let la = revenus.get(&(l as u16)).copied().unwrap_or(0);
            let perdus = partis.saturating_sub(la);
            // Trois lettres sur cent se perdent. Elle attendra.
            let mut attendent = vec![];
            for k in 0..self.lieux[l].ames.len() {
                let x = self.lieux[l].ames[k];
                if !x.a(ATTEND) || x.conjoint == 0 || self.lieux[l].trouver(x.conjoint).is_some() { continue; }
                if self.ailleurs(x.conjoint) { continue; }
                if !self.registre.vit(x.conjoint) && des.pct(3) { attendent.push((d + des.entre(5, 40), l as u16, x.id)); continue; }
                let y = &mut self.lieux[l].ames[k];
                y.conjoint = 0; y.etat = y.etat & !ATTEND | VEUF; y.marque = cause;
            }
            self.attentes.extend(attendent);
            if perdus >= 20 && perdus * 100 >= partis * 45 { let e = self.arrive(Evt::new(Genre::Deuil).a(l).n(partis as i32, la as i32).trone(a.tete as Fid).car(cause).pese(9 + (perdus / 10).max(1).ilog2() as i32 * 5));
                self.lieux[l].plaie = e;
                if des.pct(15) { let i = liste.partition_point(|x| (x.0 as usize) < l); self.graver(l, e, liste[i..].iter().take_while(|x| x.0 as usize == l).map(|x| x.1)); }
            }
        }
        self.ranger_les_lieux();
    }
    /// Est-il dans une armée, une prison, ou captif quelque part ? En tout cas il n'est pas rentré, et il n'est pas mort.
    fn ailleurs(&self, p: Aid) -> bool { self.armees.iter().any(|a| a.hommes.binary_search_by_key(&p, |h| h.ame.id).is_ok()) || self.prison.iter().any(|c| c.ame.id == p) }

    /// Les lettres en retard finissent par arriver.
    pub(super) fn lettres(&mut self) {
        let d = self.date;
        let v = std::mem::take(&mut self.attentes);
        for (quand, l, p) in v {
            if quand > d { self.attentes.push((quand, l, p)); continue; }
            let l = l as usize;
            let Some(k) = self.lieux[l].trouver(p) else { continue };
            let x = self.lieux[l].ames[k];
            if !x.a(ATTEND) || self.registre.vit(x.conjoint) { continue; }
            let mort = self.registre.proche(x.conjoint).copied();
            let cause = mort.map(|m| m.evt).filter(|&e| e > 0).map(|e| e - 1);
            let retard = mort.map_or(0, |m| d - m.mort as i32);
            let e = self.arrive(Evt::new(Genre::Lettre).a(l).qui(x.id).qui(x.conjoint).n(retard, 0).car(cause));
            let y = &mut self.lieux[l].ames[k];
            y.conjoint = 0; y.etat = y.etat & !ATTEND | VEUF; y.marque = e;
        }
    }

    // ---------- En campagne ----------

    /// Un mois de guerre, partout où l'on se bat.
    pub(super) fn campagne(&mut self, mois: i32) {
        if self.actives.is_empty() && self.armees.is_empty() { return; }
        self.quitter_les_guerres();
        if (3..=6).contains(&mois) {
            for g in self.actives.clone() { for c in 0..2 { for t in self.guerres[g].camps[c].clone() {
                let f = t as Fid;
                if self.fiefs[f].las > 66 || self.armees.iter().any(|a| a.tete == t) || self.fiefs[f].leve == an(self.date) { continue; }
                self.fiefs[f].leve = an(self.date);
                self.lever(g, c, f);
            } } }
        }
        for pas in 0..6 {
            for a in 0..self.armees.len() { self.marcher(a, mois, pas); }
            self.noter_les_marches(pas);
            self.se_rencontrer(mois, pas);
            for a in 0..self.armees.len() { if self.armees[a].siege.is_some() { self.assieger(a, pas); } }
            self.compter_les_armees(false);
            if self.armees.is_empty() { break; }
        }
        self.pourvoir();
        self.peser(mois);
        // L'hiver, on rentre. Sauf ceux qui sont assis devant une ville.
        if mois >= 10 { self.compter_les_armees(true); }
    }

    /// Les armées qui n'en sont plus, celles dont la guerre est finie : chacun chez soi.
    pub(super) fn compter_les_armees(&mut self, hiver: bool) {
        let mut k = 0;
        while k < self.armees.len() {
            let a = &self.armees[k];
            if a.errante { k += 1; continue; }
            let finie = self.guerres[a.guerre as usize].fin.is_some() || !self.fiefs[a.tete as Fid].souverain();
            if a.hommes.len() < 10 || finie || a.ordre == Ordre::Rentrer || hiver && a.siege.is_none() {
                let a = self.armees.remove(k);
                if let Some(s) = &a.siege { let l = s.lieu as usize; self.lieux[l].siege = false; if !finie { self.lever_le_siege(&a); } }
                self.renvoyer(a);
            } else { k += 1; }
        }
    }

    /// Le chemin d'une armée, le prochain pas à la fin.
    pub fn chemin(&self, de: usize, vers: usize) -> Vec<(u16, u16, bool)> {
        let mut vus: Vec<(u32, u16, u16, bool)> = vec![(u32::MAX, 0, 0, false); self.lieux.len()];
        vus[de].0 = 0;
        let mut file = BinaryHeap::from([Reverse((0u32, de as u16))]);
        while let Some(Reverse((d, k))) = file.pop() {
            if k as usize == vers { break; }
            if vus[k as usize].0 < d { continue; }
            for v in self.voies.de.get(k as usize).map_or(&[][..], |v| &v[..]) {
                // Embarquer une armée, c'est deux semaines de plus.
                let e = d + v.dixiemes as u32 + if v.eau { 90 } else { 0 };
                if e < vus[v.vers as usize].0 { vus[v.vers as usize] = (e, k, v.dixiemes, v.eau); file.push(Reverse((e, v.vers))); }
            }
        }
        let mut r = vec![];
        let mut k = vers;
        while k != de { let (d, p, c, eau) = vus[k]; if d == u32::MAX { return vec![]; } r.push((k as u16, c, eau)); k = p as usize; }
        r
    }

    fn marcher(&mut self, a: usize, mois: i32, pas: i32) {
        if self.armees[a].guerre as usize >= self.guerres.len() { return; }
        self.nourrir(a);
        self.fievre(a, mois, pas);
        if self.armees[a].hommes.len() < 10 || self.armees[a].siege.is_some() { return; }
        let (g, camp) = (self.armees[a].guerre as usize, self.armees[a].camp as usize);
        if self.armees[a].reste > 0 && self.armees[a].route.is_empty() { self.armees[a].reste -= 50; return; }
        if self.armees[a].route.is_empty() { self.decider(a, g, camp); }
        if self.armees[a].route.is_empty() { return; }
        let n = self.armees[a].hommes.len();
        let mut allant = if n > 60_000 { 22 } else if n > 20_000 { 28 } else if n > 5_000 { 36 } else { 48 };
        while allant > 0 {
            let Some(&(vers, cout, eau)) = self.armees[a].route.last() else { break };
            if self.armees[a].reste <= 0 { self.armees[a].reste = cout as i32; }
            if eau && self.glace(a, vers) { if self.armees[a].hommes.len() < 10 { return; } } else if eau && self.tempete(a, mois, pas) { return; }
            let p = self.armees[a].reste.min(allant * if eau { 3 } else { 1 });
            self.armees[a].reste -= p;
            allant -= p.max(1);
            if self.armees[a].reste > 0 { break; }
            self.armees[a].route.pop();
            self.armees[a].ou = vers;
            if self.arriver(a, vers as usize) { break; }
        }
    }

    /// Où aller ? L'attaquant va droit au but ; le défenseur attend, et s'il est le plus fort, va prendre la ville de l'autre.
    fn decider(&mut self, a: usize, g: Gid, camp: usize) {
        let w = &self.guerres[g];
        let Some(&eux) = w.camps[1 - camp].first() else { return };
        let cible = match w.but { But::Terre(f) if camp == 0 && self.fiefs[f as Fid].vit() && self.fiefs[f as Fid].tete == eux => self.fiefs[f as Fid].siege, _ => self.fiefs[eux as Fid].siege };
        let nous = self.armees[a].hommes.len() as i64;
        let leurs: i64 = self.armees.iter().filter(|b| b.guerre as usize == g && b.camp as usize != camp).map(|b| b.hommes.len() as i64).sum();
        let ose = camp == 0 || nous * 100 > leurs * 125 || leurs == 0;
        if !ose { return; }
        let ou = self.armees[a].ou as usize;
        // La ville est prise, et l'on attend qu'ils viennent signer.
        if self.armees[a].prises.contains(&cible) { self.armees[a].reste = 60; return; }
        if ou == cible as usize { self.arriver(a, ou); return; }
        self.armees[a].route = self.chemin(ou, cible as usize);
        if self.armees[a].route.is_empty() { self.armees[a].ordre = Ordre::Rentrer; return; }
        (self.armees[a].reste, self.armees[a].ordre) = (0, Ordre::Aller(cible));
    }

    /// On entre dans un village. Rend vrai si l'on s'y arrête.
    fn arriver(&mut self, a: usize, l: usize) -> bool {
        let t = self.armees[a].tete as Fid;
        let Some(eux) = self.tete_de(l) else { return false };
        if !self.lieux[l].vivant() || !self.en_guerre(t, eux) || self.armees[a].prises.contains(&(l as u16)) { return false; }
        let but = self.armees[a].ordre == Ordre::Aller(l as u16) || self.armees[a].route.is_empty();
        let n = self.armees[a].hommes.len();
        let garnison = self.garnison(l);
        if self.lieux[l].murs < 12 && garnison * 3 < n { if but { self.prendre(a, l, true); return true; } self.piller(a, l); return false; }
        if but { self.poser_le_siege(a, l); return true; }
        self.piller_autour(a, l);
        false
    }

    /// Ce qu'une armée mange, elle le prend. Chez l'ennemi, elle prend le reste aussi.
    fn nourrir(&mut self, a: usize) {
        let n = (self.armees[a].hommes.len() + self.armees[a].suite.len() * 7 / 10) as i64;
        let mut besoin = n * 137 / 100 + 1;
        let (ou, t) = (self.armees[a].ou as usize, self.armees[a].tete as Fid);
        let en_mer = self.armees[a].route.last().is_some_and(|r| r.2) && self.armees[a].reste > 0;
        if !en_mer {
            let mut autour: Vec<usize> = vec![ou];
            autour.extend(self.lieux[ou].voisins.iter().take(6).map(|v| v.0 as usize));
            for l in autour {
                if besoin < -n * 4 { break; }
                if !self.lieux[l].vivant() || self.lieux[l].siege { continue; }
                let ennemi = self.tete_de(l).is_some_and(|e| self.en_guerre(t, e));
                let sien = self.tete_de(l) == Some(t);
                let part = if ennemi { 70 } else if sien { 9 } else { 22 };
                let pris = (self.lieux[l].grain.max(0) * part / 100).min(besoin + n * 4).max(0);
                self.lieux[l].grain -= pris;
                besoin -= pris;
            }
        }
        let ar = &mut self.armees[a];
        ar.vivres -= besoin;
        if ar.vivres < 0 {
            // Trois jours sans pain. Puis on regarde les chevaux.
            ar.vivres = 0;
            ar.moral = (ar.moral - 5).max(-60);
            ar.mal += 14;
        } else { ar.vivres = ar.vivres.min(n * 30); ar.moral += (ar.moral < 0) as i32; }
        if ar.moral <= -34 {
            // La nuit, par deux ou trois, ils s'en vont.
            let mut d = self.cle("déserter").pour(a as u64 ^ (n as u64) << 20);
            let ar = &mut self.armees[a];
            let (mut partis, chef) = (vec![], ar.chef);
            ar.hommes.retain(|h| if h.ame.id != chef && h.ame.rang < 2 && d.n(1000) < 38 { partis.push(*h); false } else { true });
            self.rentrer(partis);
        }
    }

    /// La fièvre des camps tue plus que l'ennemi. Elle vient de l'eau, et personne ne le sait.
    fn fievre(&mut self, a: usize, mois: i32, pas: i32) {
        let bouillie = self.sait(self.peuple_de(self.armees[a].tete as Fid), EAU_BOUILLIE);
        let ar = &mut self.armees[a];
        let n = ar.hommes.len() as i32;
        let assis = ar.siege.is_some();
        let chaud = (5..=8).contains(&mois);
        ar.mal += (n / 9000).min(6) + if assis { 5 } else { 1 } + if chaud { 2 } else { 0 } - 4 - if ar.mal > 70 { 5 } else { 0 };
        ar.mal = ar.mal.clamp(3, 190);
        let mal = ar.mal as u32 * if bouillie { 6 } else { 10 } / 10;
        if n < 40 { return; }
        let mut d = Des::semer(self.graine ^ (self.date as u64) << 24 ^ (a as u64) << 8 ^ pas as u64 ^ 0xF1E5);
        // Pour une grande armée, on compte d'abord combien, puis qui.
        let mut morts = vec![];
        let combien = (n as u32 * mal / 10_000) as usize + d.sur(n as u32 * mal % 10_000, 10_000) as usize;
        for _ in 0..combien { morts.push(d.n(n as u32) as usize); }
        morts.sort_unstable();
        morts.dedup();
        if morts.is_empty() { return; }
        let (ou, chef) = (ar.ou as usize, ar.chef);
        let mut tues = Vec::with_capacity(morts.len());
        let (mut k, mut i) = (0, 0);
        ar.hommes.retain(|h| { let sort = morts.get(k) == Some(&i); i += 1; if sort { k += 1; tues.push(h.ame); } !sort });
        ar.fievreux += tues.len() as u32;
        let (fievreux, partie, evt) = (ar.fievreux, ar.partie, ar.evt);
        if ar.fievre == RIEN && fievreux > 150 && fievreux * 100 > partie * 7 {
            let t = ar.tete as Fid;
            let e = self.arrive(Evt::new(Genre::Fievre).a(ou).trone(t).n(0, n).car(evt).pese(14 + (fievreux / 100).max(1).ilog2() as i32 * 6));
            self.armees[a].fievre = e;
        }
        let e = self.armees[a].fievre;
        if e != RIEN { self.evts[e as usize].n[0] = fievreux as i32; }
        let e = if e == RIEN { evt } else { e };
        for x in &tues { self.mourir(x, ou, Fin::Maladie, Some(e)); }
        // Dans les chariots, on tousse aussi.
        if !self.armees[a].suite.is_empty() {
            let (perdus, vifs): (Vec<_>, Vec<_>) = std::mem::take(&mut self.armees[a].suite).into_iter().partition(|_| d.n(10_000) < mal * 2 / 3);
            for x in &perdus { self.mourir(&x.1, ou, Fin::Maladie, Some(e)); }
            self.armees[a].suite = vifs;
        }
        let (g, c) = (self.armees[a].guerre as usize, self.armees[a].camp as usize);
        self.guerres[g].morts[c] += tues.len() as u32;
        if tues.iter().any(|x| x.id == chef) { self.remplacer_le_chef(a); }
    }
    pub(super) fn remplacer_le_chef(&mut self, a: usize) { let mut ar = self.armees.swap_remove(a); self.choisir_un_chef(&mut ar); self.armees.push(ar); let n = self.armees.len(); self.armees.swap(a, n - 1); }

    /// L'hiver où la mer porte. On passe à pied, et l'on parle tout bas.
    fn glace(&mut self, a: usize, vers: u16) -> bool {
        let Some(gel) = self.malheurs.gel else { return false };
        let ou = self.armees[a].ou as usize;
        if self.carte.cases[self.lieux[ou].case as usize].chaud > 10 || self.carte.cases[self.lieux[vers as usize].case as usize].chaud > 10 { return false; }
        if self.armees[a].hommes.len() < 400 || self.armees[a].reste * 2 > 100 { return true; }
        let mut d = self.cle("glace").pour2(self.armees[a].evt as u64, vers as u64);
        if !d.pct(34) { return true; }
        let n = self.armees[a].hommes.len();
        let e = self.evts.len() as Eid;
        let casse = d.pct(38);
        self.arrive(Evt::new(Genre::Glace).a(vers as usize).trone(self.armees[a].tete as Fid).n(n as i32, 0).car(gel).car(self.armees[a].evt));
        if casse { let k = n * d.entre(8, 60) as usize / 100; self.tuer_des_soldats(a, k, Fin::Noye, e, &mut d); let k = n - self.armees[a].hommes.len(); self.evts[e as usize].n[1] = k as i32; self.evts[e as usize].poids = 60; }
        true
    }

    /// La mer. On ne la passe pas toujours.
    fn tempete(&mut self, a: usize, mois: i32, pas: i32) -> bool {
        let mut d = Des::semer(self.graine ^ (self.date as u64) << 24 ^ (a as u64) << 8 ^ pas as u64 ^ 0x5EA);
        let mut vent = if mois >= 9 { 60 } else { 14 };
        if self.sait(self.peuple_de(self.armees[a].tete as Fid), GOUVERNAIL) { vent = vent * 6 / 10; }
        if !d.sur(vent, 1000) { return false; }
        let n = self.armees[a].hommes.len();
        let part = d.entre(18, 74) as u32;
        // Un bateau porte soixante hommes, et coule avec les soixante.
        let (ou, t, evt) = (self.armees[a].ou as usize, self.armees[a].tete as Fid, self.armees[a].evt);
        let mut noyes = vec![];
        let mut coule = false;
        let mut k = 0;
        self.armees[a].hommes.retain(|h| { if k % 60 == 0 { coule = d.n(100) < part; } k += 1; if coule { noyes.push(h.ame); } !coule });
        let e = self.arrive(Evt::new(Genre::Tempete).a(ou).trone(t).n(noyes.len() as i32, (n / 60 + 1) as i32).car(evt).pese(16 + (noyes.len() as u32 / 30).max(1).ilog2() as i32 * 7));
        for x in &noyes { self.mourir(x, ou, Fin::Noye, Some(e)); }
        let (g, c) = (self.armees[a].guerre as usize, self.armees[a].camp as usize);
        self.guerres[g].morts[c] += noyes.len() as u32;
        self.guerres[g].derniere = e;
        self.armees[a].moral -= 20;
        if noyes.len() * 2 > n { self.armees[a].ordre = Ordre::Rentrer; }
        let chef = self.armees[a].chef;
        if noyes.iter().any(|x| x.id == chef) { self.remplacer_le_chef(a); }
        true
    }

    /// Un village sur le passage. Une seule fois : après, il n'y a plus rien.
    pub(super) fn piller(&mut self, a: usize, l: usize) {
        if !self.armees[a].pilles.insert(l as u16) || self.lieux[l].siege { return; }
        let ar = &self.armees[a];
        let (t, g, chef, evt) = (ar.tete as Fid, ar.guerre as usize, ar.chef, ar.evt);
        let mut d = self.cle("piller").pour2(l as u64, evt as u64);
        let dur = 60 - caractere(chef, Trait::Compassion) + self.haine(self.lieux[l].peuple, self.peuple_de(t) as u16) / 2;
        let part = (6 + dur.max(0) / 2 + d.entre(0, 14)).min(260);
        let n = self.lieux[l].ames.len();
        let combien = (n as i32 * part / 1000).min(ar.hommes.len() as i32 / 2) as usize;
        if self.armees[a].ravage == RIEN { let e = self.arrive(Evt::new(Genre::Ravage).a(l).qui(chef).trone(t).n(0, 0).car(evt).pese(8)); self.armees[a].ravage = e; }
        let e = self.armees[a].ravage;
        let morts = self.faucher(l, combien, &mut d, |a, _| a.rang < 2 || a.a(FEMME), Fin::Guerre, Some(e));
        let x = &mut self.evts[e as usize];
        x.n[0] += morts as i32; x.n[1] += 1;
        x.poids = (8 + (x.n[0].max(1) as u32).ilog2() * 5).min(70) as u8;
        self.guerres[g].civils += morts as u32;
        let li = &mut self.lieux[l];
        li.ravage = (li.ravage + 45 + dur.clamp(0, 40)).min(95);
        li.plaie = e;
        let butin = li.or * 55 / 100;
        self.payer(Bourse::Lieu(l as u16), Bourse::Fief(t as u16), butin);
        self.fuir_le_pays(l, 12 + dur.clamp(0, 60) / 3, &mut d);
        let (p, q) = (self.lieux[l].peuple, self.peuple_de(t) as u16);
        self.hair(p, q, (morts / 25) as i32, e);
    }
    fn piller_autour(&mut self, a: usize, l: usize) { if let Some(t) = self.tete_de(l) { for j in self.lieux[l].voisins.iter().map(|v| v.0 as usize).take(4).collect::<Vec<_>>() { if self.tete_de(j) == Some(t) && self.lieux[j].murs < 12 && self.lieux[j].vivant() { self.piller(a, j); } } } }

    /// Des familles sur la route, vers la première ville qui a des murs.
    pub(super) fn fuir_le_pays(&mut self, l: usize, part: i32, d: &mut Des) {
        let m = self.voies.marche.get(l).copied().unwrap_or(u16::MAX) as usize;
        let vers = self.lieux[l].voisins.iter().map(|v| v.0 as usize).filter(|&j| self.lieux[j].vivant() && !self.lieux[j].siege).max_by_key(|&j| (self.lieux[j].murs, self.lieux[j].ames.len(), j));
        let Some(vers) = (m < self.lieux.len() && self.lieux[m].vivant() && !self.lieux[m].siege).then_some(m).or(vers) else { return };
        if vers == l || self.lieux[l].ames.len() < 24 { return; }
        let s = d.brut();
        self.emmener(l, vers, usize::MAX, |a| a.rang < 2 && famille_de(a, s) < part as u64, |_| {});
    }

    /// Des gens changent de lieu, avec les leurs : personne ne laisse sa femme derrière. Rend combien.
    pub(super) fn emmener(&mut self, de: usize, vers: usize, au_plus: usize, qui: impl Fn(&Ame) -> bool, change: impl Fn(&mut Ame)) -> usize {
        self.lieux[de].ranger();
        let mut v: Vec<Ame> = self.lieux[de].ames.iter().filter(|a| qui(a)).take(au_plus).copied().collect();
        let ids: Vec<Aid> = v.iter().map(|a| a.id).collect();
        let li = &self.lieux[de];
        v.retain(|a| a.conjoint == 0 || ids.binary_search(&a.conjoint).is_ok() || !li.trouver(a.conjoint).is_some_and(|k| li.ames[k].conjoint == a.id));
        if v.is_empty() || v.len() + 9 > self.lieux[de].ames.len() { return 0; }
        let ids: Vec<Aid> = v.iter().map(|a| a.id).collect();
        self.lieux[de].ames.retain(|a| ids.binary_search(&a.id).is_err());
        for mut a in v { change(&mut a); self.lieux[vers].accueillir(a); }
        self.lieux[vers].ranger();
        ids.len()
    }

    // ---------- Finir ----------

    /// Où en est-on ? Une guerre finit parce qu'on a gagné, parce qu'on n'en peut plus, ou parce qu'on a oublié pourquoi.
    fn peser(&mut self, mois: i32) {
        self.quitter_les_guerres();
        for g in self.actives.clone() {
            let w = &self.guerres[g];
            if w.fin.is_some() { continue; }
            if w.camps[0].is_empty() || w.camps[1].is_empty() { let v = if w.camps[0].is_empty() && w.camps[1].is_empty() { None } else { Some(w.camps[0].is_empty() as usize) }; self.clore(g, v); continue; }
            let (a, b) = (w.camps[0][0] as Fid, w.camps[1][0] as Fid);
            let ans = (self.date - w.debut) / 12;
            let las = self.fiefs[a].las.max(self.fiefs[b].las);
            if w.score >= 80 { self.faire_la_paix(g, Some(0)); }
            else if w.score <= -70 { self.faire_la_paix(g, Some(1)); }
            else if mois >= 10 {
                let mut d = self.cle("peser").pour(g as u64);
                let lasse = 6 + ans * 9 + las / 2 + if w.batailles == 0 { 34 } else { 0 };
                if self.armees.iter().any(|x| x.guerre as usize == g && x.siege.is_some()) { continue; }
                if d.pct(lasse) { let v = if w.score > 38 { Some(0) } else if w.score < -38 { Some(1) } else { None }; self.faire_la_paix(g, v); }
            }
        }
        self.actives.retain(|&g| self.guerres[g].fin.is_none());
    }
    pub(super) fn clore(&mut self, g: Gid, _qui: Option<usize>) { self.guerres[g].fin = Some(self.date); self.actives.retain(|&x| x != g); self.refaire_les_camps(); }

    /// On signe. Ce qu'on y met fait la guerre suivante, ou l'empêche.
    pub(super) fn faire_la_paix(&mut self, g: Gid, vainqueur: Option<usize>) {
        let w = &self.guerres[g];
        let (but, a, b, derniere, debut) = (w.but, w.camps[0][0] as Fid, w.camps[1][0] as Fid, w.derniere, w.debut);
        let morts = w.morts[0] + w.morts[1] + w.civils;
        let (gagne, perd) = match vainqueur { Some(1) => (b, a), _ => (a, b) };
        let siege = self.fiefs[perd].siege as usize;
        let haut = self.fiefs[a].titre.max(self.fiefs[b].titre) as i32;
        let e = self.arrive(Evt::new(Genre::Paix).a(siege).vers(self.fiefs[gagne].siege as usize).qui(self.fiefs[gagne].seigneur).qui(self.fiefs[perd].seigneur).trone(gagne).trone(perd).n(vainqueur.map_or(-1, |_| but.code()), morts as i32).car(derniere).car(self.guerres[g].evt).pese(6 + haut * 7 + (morts / 100).max(1).ilog2() as i32 * 4));
        let mut d = self.cle("paix").pour(g as u64);
        let durete = d.entre(20, 70) + if vainqueur.is_some() { 40 } else { 0 };
        if vainqueur.is_some() {
            let grace = self.ame_de(gagne).map_or(50, |x| x.trait_(Trait::Compassion));
            let or = self.fiefs[perd].or * 45 / 100;
            self.payer(Bourse::Fief(perd as u16), Bourse::Fief(gagne as u16), or);
            self.fiefs[gagne].prestige = (self.fiefs[gagne].prestige + 12 + haut * 5).min(100);
            self.fiefs[gagne].victoires += 1;
            self.fiefs[perd].prestige = (self.fiefs[perd].prestige - 14 - haut * 5).max(-100);
            let camp = vainqueur.unwrap();
            let plie = self.fiefs[perd].gens < self.fiefs[gagne].gens * 13 / 10;
            match (but, camp) {
                (But::Trone(p), 0) => self.couronner(p, gagne, perd, e),
                // Ils ne veulent pas de cette terre. Ils veulent la suivante.
                (But::Passage, 0) => { let or = self.fiefs[perd].or * 7 / 10; self.payer(Bourse::Fief(perd as u16), Bourse::Fief(gagne as u16), or); self.fiefs[perd].prestige = -90; if d.pct(58) && !self.branches[perd].is_empty() { self.eclater(perd, e); } }
                (But::Foi, 0) => self.delivrer(g, gagne, e),
                (But::Passage, _) | (But::Gueux, _) => {}
                (But::Hommage | But::Vengeance, 0) | (But::Hommage, 1) if plie => self.plier(perd, gagne, grace, e, &mut d),
                (But::Terre(f), 0) if self.fiefs[f as Fid].vit() && self.fiefs[f as Fid].tete as Fid == perd => self.ceder(f as Fid, gagne, grace, e, &mut d),
                (But::Butin, 0) => { let n = self.fiefs[perd].grain / 2; self.fiefs[perd].grain -= n; self.fiefs[gagne].grain += n; }
                _ => {
                    // Une terre du bord, pour la peine.
                    let f = self.branches[perd].iter().map(|&x| x as Fid).filter(|&f| self.fiefs[f].lieux.iter().any(|&l| self.lieux[l as usize].voisins.iter().any(|v| self.tete_de(v.0 as usize) == Some(gagne)))).max_by_key(|&f| (self.fiefs[f].gens, f));
                    if let Some(f) = f { self.ceder(f, gagne, grace, e, &mut d); }
                }
            }
        }
        if but == But::Gueux { self.finir_les_gueux(a, b, vainqueur, e); }
        // Les prisonniers de marque rentrent, un peu plus pauvres.
        self.vider_les_prisons(a, b);
        for (x, y) in [(a, b)] {
            let ans = d.entre(5, 16);
            let t = self.tensions.entry((x.min(y) as u16, x.max(y) as u16)).or_default();
            (t.charge, t.evt, t.treve) = (durete, e, self.date + ans * 12);
        }
        let _ = debut;
        self.fiefs[a].evt = e; self.fiefs[b].evt = e;
        let (m, n) = (self.fiefs[a].maison, self.fiefs[b].maison);
        self.en_vouloir(m, n, 18 + (morts / 800).min(60) as i32, e);
        self.clore(g, vainqueur);
        self.recompter(gagne); self.recompter(perd);
    }

    /// Il jure. Ou bien on en met un autre à sa place.
    fn plier(&mut self, perd: Fid, gagne: Fid, grace: i32, e: Eid, d: &mut Des) {
        if d.pct(62 - grace) { self.remplacer(perd, gagne, e); }
        let fidele = 34 + grace / 4;
        // Un grand royaume ne tient pas dans une seule main : ses vassaux jurent chacun pour soi.
        let v: Vec<Fid> = if self.fiefs[perd].titre >= Titre::Duc { self.branches[perd].iter().map(|&x| x as Fid).collect() } else { vec![] };
        for x in v { if d.pct(45) { self.jurer(x, gagne); self.fiefs[x].loyal = 38; } }
        self.jurer(perd, gagne);
        self.fiefs[perd].loyal = fidele;
        let titre = self.fiefs[perd].titre as i32;
        let h = self.arrive(Evt::new(Genre::Hommage).a(self.fiefs[perd].siege as usize).vers(self.fiefs[gagne].siege as usize).qui(self.fiefs[perd].seigneur).qui(self.fiefs[gagne].seigneur).trone(perd).trone(gagne).n(self.fiefs[perd].gens as i32, 0).car(e).pese(4 + titre * 12));
        self.fiefs[perd].evt = h;
    }
    fn ceder(&mut self, f: Fid, gagne: Fid, grace: i32, e: Eid, d: &mut Des) {
        if d.pct(70 - grace) { self.remplacer(f, gagne, e); }
        self.jurer(f, gagne);
        self.fiefs[f].loyal = 40;
        self.fiefs[f].evt = e;
    }
    /// L'ancien maître s'en va, quand il est encore en vie. Un cadet du vainqueur prend sa chaise.
    fn remplacer(&mut self, f: Fid, gagne: Fid, e: Eid) {
        let (la, ici, d) = (self.fiefs[gagne].siege as usize, self.fiefs[f].siege as usize, self.date);
        let maitre = self.fiefs[gagne].seigneur;
        let cadet = self.lieux[la].ames.iter().filter(|a| a.id != maitre && a.conjoint != maitre && a.rang >= 2 && !a.a(ATTEND) && (18..50).contains(&a.age(d)) && self.regne(a.id).is_none() && (!a.femme() || self.peuples[self.peuple_de(gagne)].egaux)).max_by_key(|a| (a.trait_(Trait::Parole) + a.trait_(Trait::Courage), a.id)).copied();
        let Some(c) = cadet else { return };
        // Celui qu'on chasse garde sa vie et perd tout le reste.
        let vieux = self.fiefs[f].seigneur;
        if let Some(k) = self.lieux[ici].trouver(vieux) { self.lieux[ici].ames[k].rang = 2; }
        self.deplacer(la, ici, c.id, true);
        let Some(k) = self.lieux[ici].trouver(c.id) else { return };
        let c = self.lieux[ici].ames[k];
        self.fiefs[f].maison = self.fiefs[gagne].maison;
        self.investir(f, c, e);
    }
    /// Celui pour qui l'on s'est battu s'assied enfin.
    pub(super) fn couronner(&mut self, p: Aid, partisan: Fid, trone: Fid, e: Eid) {
        let (la, ici) = (self.fiefs[partisan].siege as usize, self.fiefs[trone].siege as usize);
        let ou = [la, ici].into_iter().find(|&l| self.lieux[l].trouver(p).is_some());
        let Some(ou) = ou else { return };
        self.deplacer(ou, ici, p, true);
        let Some(k) = self.lieux[ici].trouver(p) else { return };
        let a = self.lieux[ici].ames[k];
        let vieux = self.fiefs[trone].seigneur;
        if vieux != 0 && vieux != p && self.lieux[ici].trouver(vieux).is_some() {
            // Deux rois vivants, c'est un de trop.
            self.fiefs[trone].seigneur = 0;
            let x = self.arrive(Evt::new(Genre::Execution).a(ici).qui(vieux).qui(p).trone(trone).car(e).pese(20 + self.fiefs[trone].titre as i32 * 10));
            self.retirer_les_morts(ici, &[vieux], Fin::Supplice, Some(x));
            self.vacances.retain(|v| v.0 != trone);
        }
        self.investir(trone, a, e);
        for v in std::iter::once(partisan).chain(self.branches[partisan].iter().map(|&x| x as Fid).collect::<Vec<_>>()) { self.jurer(v, trone); self.fiefs[v].loyal = 78; }
    }

    /// Celui qui n'a pas hérité, et qui a des amis.
    pub(super) fn pretendre(&mut self, f: Fid, a: Ame, cause: Eid) {
        if !self.fiefs[f].souverain() || self.guerres_de(f) > 1 { return; }
        let mut d = self.cle("prétendre").pour(a.id as u64);
        let vassaux: Vec<Fid> = self.branches[f].iter().map(|&x| x as Fid).collect();
        let amis: Vec<Fid> = vassaux.iter().copied().filter(|&v| d.pct(64 - self.fiefs[v].loyal / 2 + (a.trait_(Trait::Parole) - 50) / 2)).collect();
        let pour: i64 = amis.iter().map(|&v| self.force(v)).sum();
        let tout = self.force(f).max(1);
        if pour * 100 < tout * 34 || !d.pct(a.trait_(Trait::Ambition)) { return; }
        let Some(&gros) = amis.iter().max_by_key(|&&v| (self.fiefs[v].gens, v)) else { return };
        let siege = self.fiefs[f].siege as usize;
        if self.interdit(Genre::Pretendant, siege, a.id) { return; }
        let e = self.arrive(Evt::new(Genre::Pretendant).a(siege).vers(self.fiefs[gros].siege as usize).qui(a.id).qui(self.fiefs[f].seigneur).trone(f).trone(gros).n(amis.len() as i32, (pour * 100 / tout) as i32).car(cause).pese(14 + self.fiefs[f].titre as i32 * 13));
        self.deplacer(siege, self.fiefs[gros].siege as usize, a.id, true);
        for &v in &amis { self.rompre(v); }
        for &v in &amis { if v != gros { self.jurer(v, gros); self.fiefs[v].loyal = 60; } }
        self.recompter(gros); self.recompter(f);
        self.declarer(gros, f, But::Trone(a.id), Some(e));
    }

    /// Les captifs de marque rentrent chez eux. On a payé, ou l'on a eu pitié.
    pub(super) fn vider_les_prisons(&mut self, a: Fid, b: Fid) {
        let v = std::mem::take(&mut self.prison);
        for c in v {
            let (f, chez) = (c.fief as Fid, c.chez as Fid);
            if (f, chez) != (a, b) && (f, chez) != (b, a) && self.fiefs[f].vit() && self.fiefs[chez].vit() && self.en_guerre(self.fiefs[f].tete as Fid, self.fiefs[chez].tete as Fid) { self.prison.push(c); continue; }
            let or = self.payer(Bourse::Fief(f as u16), Bourse::Fief(chez as u16), self.fiefs[f].or * 35 / 100);
            let l = self.fiefs[f].siege as usize;
            let l = if self.fiefs[f].vit() && self.lieux[l].vivant() { l } else { self.autre_lieu(l) };
            if self.fiefs[f].titre >= Titre::Comte { self.arrive(Evt::new(Genre::Rancon).a(l).qui(c.ame.id).trone(f).trone(chez).n(or as i32, self.date - c.depuis).car(c.evt).pese(8 + self.fiefs[f].titre as i32 * 5)); }
            let mut x = c.ame;
            if x.conjoint != 0 && !self.lieux[l].ames.iter().any(|q| q.id == x.conjoint) { x.conjoint = 0; x.etat |= VEUF; } else if x.conjoint != 0 { if let Some(q) = self.lieux[l].ames.iter_mut().find(|q| q.id == x.conjoint) { q.etat &= !ATTEND; } }
            self.lieux[l].accueillir(x);
            self.lieux[l].ranger();
        }
    }
    /// Une année en prison.
    pub(super) fn croupir(&mut self) {
        let cle = self.cle("croupir");
        let mut k = 0;
        while k < self.prison.len() {
            let c = &self.prison[k];
            let guerre = self.fiefs[c.fief as Fid].vit() && self.fiefs[c.chez as Fid].vit() && self.en_guerre(self.fiefs[c.fief as Fid].tete as Fid, self.fiefs[c.chez as Fid].tete as Fid);
            if !guerre { let (a, b) = (c.fief as Fid, c.chez as Fid); let n = self.prison.len(); self.vider_les_prisons(a, b); if self.prison.len() == n { k += 1; } else { k = 0; } continue; }
            if cle.pour(c.ame.id as u64).pct(6) { let c = self.prison.remove(k); let l = self.fiefs[c.chez as Fid].siege as usize; self.mourir(&c.ame, l, Fin::Maladie, Some(c.evt)); } else { k += 1; }
        }
    }

    /// Le compte de tout un arbre, quand il vient de changer.
    pub fn recompter(&mut self, t: Fid) {
        if !self.fiefs[t].souverain() { return; }
        let v = self.arbre(t);
        let (g, n) = (v.iter().map(|&x| self.fiefs[x].propres).sum(), v.iter().map(|&x| self.fiefs[x].lieux.len() as u32).sum());
        (self.fiefs[t].gens, self.fiefs[t].villages) = (g, n);
    }
    pub fn batailles_de(&self, g: Gid) -> impl Iterator<Item = &Bataille> + '_ { self.batailles.iter().filter(move |b| b.guerre as usize == g) }
    /// La part de ceux qui portent une poudre, sur cent : rien, puis une compagnie sur trente, puis une sur trois.
    fn savoir_du_feu(&self, t: Fid) -> i32 { if !self.sait(self.peuple_de(t), POUDRE) { return 0; } self.savoirs.trouves.get(POUDRE).copied().flatten().map_or(0, |(_, d)| (3 + (self.date - d) / 12 / 5).min(38)) }
}

/// Ceux d'un même lit, ceux d'une même mère : un nombre qu'ils ont en commun, de 0 à 99.
pub(super) fn famille_de(a: &Ame, sel: u64) -> u64 { super::des::brasser(sel ^ if a.conjoint != 0 { a.id.min(a.conjoint) } else if a.mere != 0 { a.mere } else { a.id } as u64) % 100 }

const _: () = assert!(PERSONNE == u16::MAX);
