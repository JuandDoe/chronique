//! Les seigneurs : un village serré, un homme fort, puis des villages qui plient, des maisons qui se jurent foi, et un jour quelqu'un qu'on appelle roi. Rien n'est installé d'avance.
//!
//! Repères : `Fief` est une terre tenue par quelqu'un ; `suzerain` dit à qui il a juré, `tete` qui est tout en haut. Un royaume est un arbre de fiefs, vu depuis sa tête. `annee_des_fiefs()` lève l'impôt, le fait monter, et voit naître des chefs ; `heriter()` règle une succession ; `jurer()` et `rompre()` font et défont l'arbre.

use super::ames::*;
use super::des::{brasser, Des};
use super::bourses::Bourse;
use super::evts::{Eid, Evt, Genre, NULLE_PART};
use super::registre::Fin;
use super::{noms, Terre};
use std::collections::BTreeMap;

pub type Fid = usize;
pub const PERSONNE: u16 = u16::MAX;

/// À qui revient une terre quand son maître meurt. Chaque peuple a son usage, et l'usage fait des guerres.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Coutume { Aine, Partage, Frere, Election }
impl Coutume { pub fn au_hasard(d: &mut Des) -> Coutume { *d.choix(&[Coutume::Aine, Coutume::Aine, Coutume::Partage, Coutume::Frere, Coutume::Election]) }
    pub fn dire(self) -> &'static str { match self { Coutume::Aine => "l'aîné prend tout", Coutume::Partage => "on partage entre les enfants", Coutume::Frere => "le frère passe avant le fils", Coutume::Election => "les grands choisissent" } } }

/// Ce qu'on est quand on n'a personne au-dessus de soi.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Default)]
pub enum Titre { #[default] Chef, Comte, Duc, Roi, Empereur }
impl Titre {
    pub fn dire(self, femme: bool) -> &'static str { match (self, femme) { (Titre::Chef, false) => "chef", (Titre::Chef, true) => "cheffe", (Titre::Comte, false) => "comte", (Titre::Comte, true) => "comtesse", (Titre::Duc, false) => "duc", (Titre::Duc, true) => "duchesse", (Titre::Roi, false) => "roi", (Titre::Roi, true) => "reine", (Titre::Empereur, false) => "empereur", (Titre::Empereur, true) => "impératrice" } }
    /// Ce que tient quelqu'un qui porte ce titre.
    pub fn terre(self) -> &'static str { match self { Titre::Chef => "le pays", Titre::Comte => "le comté", Titre::Duc => "le duché", Titre::Roi => "le royaume", Titre::Empereur => "l'empire" } }
    pub fn dans(self) -> &'static str { match self { Titre::Chef => "au pays", Titre::Comte => "au comté", Titre::Duc => "au duché", Titre::Roi => "au royaume", Titre::Empereur => "à l'empire" } }
}

#[derive(Clone, Debug)]
pub struct Fief {
    pub siege: u16,
    /// Ce qu'il tient en propre, le siège compris.
    pub lieux: Vec<u16>,
    /// Zéro : personne.
    pub seigneur: Aid,
    pub maison: u16,
    pub suzerain: u16,
    pub tete: u16,
    pub grain: i64,
    pub or: i64,
    /// Ce qu'il pense de son serment, sur cent.
    pub loyal: i32,
    /// Ce qu'on pense de lui, de -100 à 100.
    pub prestige: i32,
    /// L'impôt : la part de la moisson, sur cent.
    pub impot: i32,
    pub fonde: Date,
    pub mort: Option<Date>,
    pub evt: Eid,
    pub depuis: Date,
    /// Le plus haut titre que cette terre ait porté.
    pub titre: Titre,
    /// Gens de tout l'arbre, comptés au début de l'année, et ceux de ses terres propres.
    pub gens: u32,
    pub propres: u32,
    /// Combien de lieux dans l'arbre.
    pub villages: u32,
    /// Combien de fois on s'est battu ces dernières années : la lassitude.
    pub las: i32,
    /// Trop jeune pour régner : jusqu'à quand quelqu'un d'autre décide.
    pub regence: Date,
    /// La dernière année où l'on a levé le ban.
    pub leve: i32,
    /// La dernière fois que les paysans se sont levés contre lui, et si cette terre est à eux.
    pub gueux: Date,
    pub jacquerie: bool,
    /// Une ville sans seigneur : on y élit un maire.
    pub commune: bool,
    /// Ce que celui qui règne a fait : guerres gagnées, villes saccagées, grands ouvrages.
    /// Celui d'avant.
    pub avant: Aid,
    pub victoires: u16,
    pub sacs: u16,
    pub batis: u16,
}

/// Une maison : tous ceux qui descendent de la même souche et portent le même nom.
#[derive(Clone, Debug)]
pub struct Maison { pub nom: String, pub souche: Aid, pub fonde: Date, pub evt: Eid, pub berceau: u16, pub eteinte: Option<Date> }

/// Quelqu'un dont on se souvient. On garde de lui ce qu'il faut pour en parler sans rouvrir le registre.
#[derive(Clone, Debug)]
pub struct Figure {
    pub id: Aid,
    pub prenom: u16,
    pub famille: u16,
    pub femme: bool,
    pub ne: Date,
    pub mort: Option<Date>,
    pub fin: Fin,
    pub maison: u16,
    pub mere: Aid,
    pub pere: Aid,
    /// La terre qu'il a tenue, et sous quel titre.
    pub fief: u16,
    pub titre: Titre,
    /// Le combientième de ce prénom à tenir cette terre. Zéro : personne ne compte.
    pub rang: u8,
    pub surnom: Option<Surnom>,
    /// Pourquoi on se souvient de lui.
    pub evt: Eid,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Surnom { Conquerant, Cruel, Sage, Boiteux, Pieux, Batisseur, Jeune, Vieux, SansTerre, Vengeur, Noye, Chanceux, Maudit, DeVerre, Juste, Rouge }
impl Surnom {
    pub fn dire(self, femme: bool) -> &'static str {
        match (self, femme) {
            (Surnom::Conquerant, false) => "le Conquérant", (Surnom::Conquerant, true) => "la Conquérante", (Surnom::Cruel, false) => "le Cruel", (Surnom::Cruel, true) => "la Cruelle", (Surnom::Sage, false) => "le Sage", (Surnom::Sage, true) => "la Sage",
            (Surnom::Boiteux, false) => "le Boiteux", (Surnom::Boiteux, true) => "la Boiteuse", (Surnom::Pieux, false) => "le Pieux", (Surnom::Pieux, true) => "la Pieuse", (Surnom::Batisseur, false) => "le Bâtisseur", (Surnom::Batisseur, true) => "la Bâtisseuse",
            (Surnom::Jeune, false) => "le Jeune", (Surnom::Jeune, true) => "la Jeune", (Surnom::Vieux, false) => "le Vieux", (Surnom::Vieux, true) => "la Vieille", (Surnom::SansTerre, _) => "sans Terre", (Surnom::Vengeur, false) => "le Vengeur", (Surnom::Vengeur, true) => "la Vengeresse",
            (Surnom::Noye, false) => "le Noyé", (Surnom::Noye, true) => "la Noyée", (Surnom::Chanceux, false) => "le Chanceux", (Surnom::Chanceux, true) => "la Chanceuse", (Surnom::Maudit, false) => "le Maudit", (Surnom::Maudit, true) => "la Maudite",
            (Surnom::DeVerre, _) => "de Verre", (Surnom::Juste, _) => "le Juste", (Surnom::Rouge, false) => "le Rouge", (Surnom::Rouge, true) => "la Rouge",
        }
    }
}

/// Combien de fois chaque prénom a tenu chaque terre.
pub(super) fn compter_les_regnes(f: &BTreeMap<Aid, Figure>) -> BTreeMap<(u16, u16), u32> {
    let mut n = BTreeMap::new();
    for x in f.values() { if x.fief != PERSONNE { *n.entry((x.fief, x.prenom)).or_default() += 1; } }
    n
}

impl Fief {
    pub fn vit(&self) -> bool { self.mort.is_none() }
    pub fn souverain(&self) -> bool { self.vit() && self.suzerain == PERSONNE }
}

impl Terre {
    pub fn souverains(&self) -> impl Iterator<Item = Fid> + '_ { (0..self.fiefs.len()).filter(|&f| self.fiefs[f].souverain()) }
    pub fn vassaux(&self, f: Fid) -> Vec<Fid> { (0..self.fiefs.len()).filter(|&v| self.fiefs[v].vit() && self.fiefs[v].suzerain as usize == f).collect() }
    /// Tout l'arbre, la tête d'abord.
    pub fn arbre(&self, f: Fid) -> Vec<Fid> { let mut v = vec![f]; let mut i = 0; while i < v.len() { v.extend(self.branches[v[i]].iter().map(|&x| x as Fid)); i += 1; } v }
    pub fn tete_de(&self, l: usize) -> Option<Fid> { let f = self.lieux[l].fief; (f != PERSONNE).then(|| self.fiefs[f as usize].tete as Fid) }
    pub fn peuple_de(&self, f: Fid) -> usize { self.lieux[self.fiefs[f].siege as usize].peuple as usize }
    /// Le seigneur, là où il se trouve : chez lui, à la guerre, ou en prison.
    pub fn ame_de(&self, f: Fid) -> Option<Ame> {
        let x = &self.fiefs[f];
        let l = &self.lieux[x.siege as usize];
        if x.seigneur == 0 { return None; }
        l.trouver(x.seigneur).map(|k| l.ames[k]).or_else(|| self.armees.iter().find_map(|a| a.hommes.binary_search_by_key(&x.seigneur, |h| h.ame.id).ok().map(|k| a.hommes[k].ame))).or_else(|| self.prison.iter().find(|c| c.ame.id == x.seigneur).map(|c| c.ame))
    }
    /// Ceux d'une maison : ceux qui sont là, et ceux qui sont partis se battre.
    fn les_siens(&self, siege: usize) -> Vec<Ame> {
        let mut v: Vec<Ame> = self.lieux[siege].ames.iter().filter(|a| a.rang >= 1).copied().collect();
        for a in &self.armees { v.extend(a.hommes.iter().filter(|h| h.lieu as usize == siege && h.ame.rang >= 1).map(|h| h.ame)); }
        v.sort_unstable_by_key(|a| a.id);
        v
    }

    /// Quelqu'un entre dans l'histoire : on gardera de quoi parler de lui.
    pub fn retenir(&mut self, a: &Ame, evt: Eid) -> &mut Figure {
        self.figures.entry(a.id).or_insert_with(|| Figure { id: a.id, prenom: a.prenom, famille: a.famille, femme: a.femme(), ne: a.ne as Date, mort: None, fin: Fin::Vivant, maison: PERSONNE, mere: a.mere, pere: a.pere, fief: PERSONNE, titre: Titre::Chef, rang: 0, surnom: None, evt })
    }
    fn marquer(&mut self, l: usize, p: Aid, etat: u8, rang: u8) {
        let faire = |a: &mut Ame| { a.etat |= etat; a.rang = a.rang.max(rang); a.metier = Metier::Noble; };
        if let Some(k) = self.lieux[l].trouver(p) { faire(&mut self.lieux[l].ames[k]); return; }
        for a in &mut self.armees { if let Ok(k) = a.hommes.binary_search_by_key(&p, |h| h.ame.id) { faire(&mut a.hommes[k].ame); return; } }
    }

    /// Met quelqu'un à la tête d'une terre.
    pub fn investir(&mut self, f: Fid, a: Ame, evt: Eid) {
        let (siege, d) = (self.fiefs[f].siege as usize, self.date);
        // On ne tient qu'une terre : l'ancienne attend quelqu'un d'autre.
        if let Some(g) = self.regne(a.id).filter(|&g| g != f) { self.fiefs[g].seigneur = 0; self.vacances.push((g, Ame::default(), evt)); }
        self.fiefs[f].seigneur = a.id;
        self.fiefs[f].depuis = d;
        self.fiefs[f].commune = false;
        (self.fiefs[f].victoires, self.fiefs[f].sacs, self.fiefs[f].batis) = (0, 0, 0);
        self.fiefs[f].regence = if a.age(d) < 16 { a.ne as Date + 16 * 12 } else { 0 };
        self.marquer(siege, a.id, CONNU, 3);
        if a.conjoint != 0 { self.marquer(siege, a.conjoint, 0, 3); }
        for k in 0..self.lieux[siege].ames.len() { let q = &mut self.lieux[siege].ames[k]; if q.pere == a.id || q.mere == a.id { q.rang = q.rang.max(2); } }
        let (maison, titre) = (self.fiefs[f].maison, self.titre(f));
        // Une figure ne compte que pour sa dernière terre. On ne se compte jamais soi-même.
        if let Some(x) = self.figures.get(&a.id).filter(|x| x.fief != PERSONNE) {
            let cle = (x.fief, x.prenom);
            let n = self.regnes.get_mut(&cle).expect("un règne compté");
            *n -= 1;
            if *n == 0 { self.regnes.remove(&cle); }
        }
        let n = self.regnes.entry((f as u16, a.prenom)).or_default();
        let rang = 1 + (*n).min(250) as u8;
        *n += 1;
        let x = self.retenir(&a, evt);
        (x.maison, x.fief, x.rang, x.titre) = (maison, f as u16, rang, titre.max(x.titre));
    }

    pub fn fonder_une_maison(&mut self, a: &Ame, lieu: usize, evt: Eid) -> u16 {
        self.maisons.push(Maison { nom: self.lieux[lieu].nom.clone(), souche: a.id, fonde: self.date, evt, berceau: lieu as u16, eteinte: None });
        (self.maisons.len() - 1) as u16
    }

    pub fn fonder_un_fief(&mut self, siege: usize, a: Ame, maison: u16, suzerain: Option<Fid>, evt: Eid) -> Fid {
        let f = self.fiefs.len();
        self.fiefs.push(Fief { siege: siege as u16, lieux: vec![siege as u16], seigneur: 0, maison, suzerain: PERSONNE, tete: f as u16, grain: 0, or: 0, loyal: 70, prestige: 0, impot: 10, fonde: self.date, mort: None, evt, depuis: self.date, titre: Titre::Chef, gens: self.lieux[siege].ames.len() as u32, propres: self.lieux[siege].ames.len() as u32, villages: 1, las: 0, regence: 0, leve: i32::MIN, gueux: i32::MIN / 2, jacquerie: false, commune: false, avant: 0, victoires: 0, sacs: 0, batis: 0 });
        self.branches.push(vec![]);
        self.lieux[siege].fief = f as u16;
        if let Some(s) = suzerain { self.jurer(f, s); }
        self.investir(f, a, evt);
        f
    }

    /// `v` devient le vassal de `s`. Un serment ne fait jamais une boucle.
    pub fn jurer(&mut self, v: Fid, s: Fid) {
        if v == s || self.fiefs[s].tete as Fid == v || self.arbre(v).contains(&s) { return; }
        self.rompre(v);
        self.fiefs[v].suzerain = s as u16;
        self.branches[s].push(v as u16);
        let t = self.fiefs[s].tete;
        for x in self.arbre(v) { self.fiefs[x].tete = t; }
    }
    pub fn rompre(&mut self, v: Fid) {
        let s = self.fiefs[v].suzerain;
        if s == PERSONNE { return; }
        self.branches[s as Fid].retain(|&x| x as Fid != v);
        self.fiefs[v].suzerain = PERSONNE;
        for x in self.arbre(v) { self.fiefs[x].tete = v as u16; }
    }

    /// Une terre change de mains.
    pub fn donner_un_lieu(&mut self, l: usize, f: Fid) {
        let avant = self.lieux[l].fief;
        if avant as Fid == f { return; }
        if avant != PERSONNE { let a = avant as Fid; self.fiefs[a].lieux.retain(|&x| x as usize != l); }
        self.lieux[l].fief = f as u16;
        self.fiefs[f].lieux.push(l as u16);
    }
    /// Plus rien à tenir : la terre redevient à ceux qui l'habitent, ou à celui d'au-dessus.
    pub fn dissoudre(&mut self, f: Fid) {
        let s = self.fiefs[f].suzerain;
        for l in std::mem::take(&mut self.fiefs[f].lieux) { let l = l as usize; self.lieux[l].fief = PERSONNE; if s != PERSONNE && self.lieux[l].vivant() { self.donner_un_lieu(l, s as Fid); } }
        for v in self.branches[f].clone() { let v = v as Fid; self.rompre(v); if s != PERSONNE { self.jurer(v, s as Fid); } }
        self.rompre(f);
        let or = self.fiefs[f].or;
        self.payer(Bourse::Fief(f as u16), if s != PERSONNE { Bourse::Fief(s) } else { Bourse::Lieu(self.fiefs[f].siege) }, or);
        if s != PERSONNE { self.fiefs[s as Fid].grain += self.fiefs[f].grain; }
        (self.fiefs[f].grain, self.fiefs[f].seigneur, self.fiefs[f].mort) = (0, 0, Some(self.date));
    }

    /// Ce que vaut une terre qui n'a personne au-dessus d'elle.
    pub fn titre(&self, f: Fid) -> Titre {
        let x = &self.fiefs[f];
        let g = x.gens as i64 * 100 / self.taille.mesure();
        if x.commune { return Titre::Chef; }
        if g >= 2200 && self.peuples_de(f) >= 2 || g >= 3600 { Titre::Empereur } else if g >= 420 { Titre::Roi } else if g >= 130 { Titre::Duc } else if g >= 28 { Titre::Comte } else { Titre::Chef }
    }
    fn peuples_de(&self, f: Fid) -> usize { let mut v: Vec<usize> = self.arbre(f).into_iter().map(|x| self.peuple_de(x)).collect(); v.sort_unstable(); v.dedup(); v.len() }

    // ---------- L'année ----------

    pub(super) fn annee_des_fiefs(&mut self) {
        self.recenser();
        self.fixer_l_impot();
        self.lever_l_impot();
        self.fidelites();
        self.chefs_nouveaux();
        self.soumettre();
        self.couronnes();
    }

    /// Compte les gens de chaque terre, puis de chaque arbre. Un siège mort emporte son fief.
    pub(super) fn recenser(&mut self) {
        for f in 0..self.fiefs.len() {
            if !self.fiefs[f].vit() { continue; }
            let v = std::mem::take(&mut self.fiefs[f].lieux);
            let (v, vides): (Vec<u16>, Vec<u16>) = v.into_iter().partition(|&l| self.lieux[l as usize].vivant());
            for l in vides { self.lieux[l as usize].fief = PERSONNE; }
            self.fiefs[f].propres = v.iter().map(|&l| self.lieux[l as usize].ames.len() as u32).sum();
            let siege = self.fiefs[f].siege;
            self.fiefs[f].lieux = v;
            if !self.fiefs[f].lieux.contains(&siege) { self.changer_de_siege(f); }
            self.fiefs[f].las = (self.fiefs[f].las - 4).max(0);
            let p = &mut self.fiefs[f].prestige;
            *p -= p.signum();
        }
        for f in 0..self.fiefs.len() {
            if !self.fiefs[f].souverain() { continue; }
            // Des feuilles vers la tête.
            let v = self.arbre(f);
            for &x in &v { (self.fiefs[x].gens, self.fiefs[x].villages) = (self.fiefs[x].propres, self.fiefs[x].lieux.len() as u32); }
            for &x in v.iter().rev() { let s = self.fiefs[x].suzerain; if s != PERSONNE { let (g, n) = (self.fiefs[x].gens, self.fiefs[x].villages); self.fiefs[s as Fid].gens += g; self.fiefs[s as Fid].villages += n; } }
        }
    }

    /// Le siège a disparu : on s'installe ailleurs, ou bien il n'y a plus de terre.
    fn changer_de_siege(&mut self, f: Fid) {
        let Some(&n) = self.fiefs[f].lieux.iter().filter(|&&l| self.lieux[l as usize].vivant()).max_by_key(|&&l| (self.lieux[l as usize].ames.len(), l)) else { self.dissoudre(f); return };
        self.fiefs[f].siege = n;
        // Le maître est parti avec les siens, là où ils sont allés.
        let p = self.fiefs[f].seigneur;
        if self.lieux[n as usize].trouver(p).is_none() { self.deplacer_les_nobles(p, n as usize); }
        if self.lieux[n as usize].trouver(p).is_none() { self.fiefs[f].seigneur = 0; self.vacances.push((f, Ame::default(), self.fiefs[f].evt)); }
    }
    fn deplacer_les_nobles(&mut self, p: Aid, vers: usize) {
        let Some(l) = (0..self.lieux.len()).find(|&l| self.lieux[l].trouver(p).is_some()) else { return };
        self.deplacer(l, vers, p, true);
    }
    /// La terre que quelqu'un tient.
    pub fn regne(&self, p: Aid) -> Option<Fid> { let f = self.figures.get(&p)?.fief as Fid; (f < self.fiefs.len() && self.fiefs[f].seigneur == p).then_some(f) }
    /// Quelqu'un part vivre ailleurs, avec les siens ou seul : les enfants d'une maison restent dans la maison.
    pub fn deplacer(&mut self, de: usize, vers: usize, p: Aid, avec: bool) {
        let vers = self.habitable(vers);
        if de == vers { return; }
        let d = self.date;
        let Some(k) = self.lieux[de].trouver(p) else { return };
        let c = self.lieux[de].ames[k].conjoint;
        let part = |a: &Ame| a.id == p || c != 0 && a.id == c || avec && a.age(d) < 18 && a.conjoint == 0 && (a.pere == p || a.mere == p || c != 0 && (a.pere == c || a.mere == c));
        // Celle qui règne ne suit pas son mari : elle a une terre à garder.
        let v: Vec<Ame> = self.lieux[de].ames.iter().filter(|a| part(a) && (a.id == p || self.regne(a.id).is_none())).copied().collect();
        self.lieux[de].ames.retain(|a| !v.iter().any(|b| b.id == a.id));
        // Chacun sa terre, et trois jours de cheval entre les deux : on dit que ce mariage n'a jamais eu lieu.
        let reste = c != 0 && !v.iter().any(|a| a.id == c);
        if reste { if let Some(k) = self.lieux[de].trouver(c) { let x = &mut self.lieux[de].ames[k]; x.conjoint = 0; x.etat = x.etat & !ATTEND | VEUF; } }
        for mut a in v { if reste && a.id == p && !a.a(ATTEND) { a.conjoint = 0; a.etat |= VEUF; } self.lieux[vers].accueillir(a); }
        self.lieux[vers].ranger();
    }

    /// Ce que le maître demande. Il monte vite, l'année d'une guerre, et redescend quand on a oublié laquelle.
    fn fixer_l_impot(&mut self) {
        for f in 0..self.fiefs.len() {
            let x = &self.fiefs[f];
            if !x.vit() || x.seigneur == 0 { continue; }
            let p = x.seigneur;
            let guerre = self.fiefs[x.tete as Fid].las.min(40) / 6;
            let vise = (8 + (self.trait_de(p, Trait::Ambition) - self.trait_de(p, Trait::Compassion)) / 9 + guerre).clamp(4, 24);
            let tenace = self.etoile(p).0 % 3 == 0;
            let i = &mut self.fiefs[f].impot;
            *i += if *i < vise { 1 + (vise - *i) / 5 } else if *i > vise && !tenace { -1 } else { 0 };
        }
    }

    /// L'impôt monte : du champ au seigneur, du seigneur au suzerain. En route, les mulets en mangent. Ce qui reste nourrit la ville où il vit.
    fn lever_l_impot(&mut self) {
        // Obéir : un village paie parce qu'il croit que les autres paieront. La faim fait douter ; un voisin qui refuse, et l'idée se défait de proche en proche.
        let cle = self.cle("obeir");
        let mut refuse = vec![false; self.lieux.len()];
        for k in 0..self.lieux.len() {
            let x = &self.lieux[k];
            if x.fief == PERSONNE || !x.vivant() || x.impot == 0 { continue; }
            let doute = (84 - x.assiette).clamp(0, 40) + (self.fiefs[x.fief as Fid].impot - 12).max(0) * 2;
            if doute > 0 && cle.pour(self.cle_lieu(k)).pct(doute) { refuse[k] = true; }
        }
        for _ in 0..3 {
            for k in 0..self.lieux.len() {
                if refuse[k] || self.lieux[k].fief == PERSONNE || self.lieux[k].assiette >= 96 { continue; }
                if !self.voies.de.get(k).is_some_and(|v| v.iter().any(|e| refuse[e.vers as usize] && !e.eau)) { continue; }
                if cle.pour2(self.cle_lieu(k), 1u64).pct(60) { refuse[k] = true; }
            }
        }
        for k in 0..self.lieux.len() {
            let n = std::mem::take(&mut self.lieux[k].impot);
            let f = self.lieux[k].fief;
            if f == PERSONNE { continue; }
            // Ce que le village ne donne pas, il le garde.
            let n = if refuse[k] { self.lieux[k].grain += n; 0 } else { n };
            // Et un peu d'or, quand il y en a.
            let or = self.lieux[k].or * self.fiefs[f as Fid].impot as i64 / 200;
            self.payer(Bourse::Lieu(k as u16), Bourse::Fief(f), or);
            let km = self.carte.distance(self.lieux[k].case as usize, self.lieux[self.fiefs[f as Fid].siege as usize].case as usize) as i64;
            self.fiefs[f as Fid].grain += n * (700 - km.min(500)) / 700;
            self.lieux[k].taux = self.fiefs[f as Fid].impot;
        }
        let tetes: Vec<Fid> = self.souverains().collect();
        for t in tetes {
            for x in self.arbre(t).into_iter().rev() {
                let s = self.fiefs[x].suzerain;
                if s != PERSONNE && self.fiefs[x].loyal >= 30 {
                    let km = self.carte.distance(self.lieux[self.fiefs[x].siege as usize].case as usize, self.lieux[self.fiefs[s as Fid].siege as usize].case as usize) as i64;
                    let or = self.fiefs[x].or * 9 / 100;
                    self.payer(Bourse::Fief(x as u16), Bourse::Fief(s), or);
                    let part = self.fiefs[x].grain.max(0) * 28 / 100;
                    self.fiefs[x].grain -= part;
                    // Par eau, le grain voyage presque pour rien.
                    let eau = self.lieux[self.fiefs[s as Fid].siege as usize].port;
                    self.fiefs[s as Fid].grain += part * (900 - km.min(if eau { 300 } else { 720 })) / 900;
                }
                // La table du maître : ses gens, ses gardes, et tous ceux que sa table attire. On garde de quoi faire une guerre.
                let siege = self.fiefs[x].siege as usize;
                let reserve = self.fiefs[x].propres as i64 * 14;
                let g = self.fiefs[x].grain;
                let table = (g - reserve).max(g / 2);
                self.fiefs[x].grain -= table;
                self.lieux[siege].recu += table;
                // L'or aussi se dépense : des pierres, des gardes, du vin.
                let or = self.fiefs[x].or * 22 / 100;
                self.payer(Bourse::Fief(x as u16), Bourse::Lieu(siege as u16), or);
                self.batir_les_murs(x, siege);
            }
        }
    }

    /// On lève un mur autour de ce qu'on a peur de perdre.
    fn batir_les_murs(&mut self, f: Fid, l: usize) {
        let gens = self.lieux[l].ames.len() as i32;
        let vise = (4 + self.fiefs[f].titre as i32 * 13 + (gens / 700).min(40)).min(96);
        let murs = self.lieux[l].murs;
        if murs >= vise || gens < 500 || self.fiefs[f].impot == 0 { return; }
        self.lieux[l].murs += 1 + (vise - murs) / 14;
        if murs < 40 && self.lieux[l].murs >= 40 { let p = self.fiefs[f].seigneur; let (e, m) = (self.fiefs[f].evt, self.lieux[l].murs); self.arrive(Evt::new(Genre::Rempart).a(l).qui(p).trone(f).n(m, gens).car(e)); }
    }

    /// Ce que chacun pense de son serment, cette année.
    fn fidelites(&mut self) {
        let cle = self.cle("serment");
        for v in 0..self.fiefs.len() {
            if !self.fiefs[v].vit() || self.fiefs[v].suzerain == PERSONNE { continue; }
            let s = self.fiefs[v].suzerain as Fid;
            let t = self.fiefs[v].tete as Fid;
            let (Some(lui), Some(haut)) = (self.ame_de(v), self.ame_de(s)) else { continue };
            let km = self.carte.distance(self.lieux[self.fiefs[v].siege as usize].case as usize, self.lieux[self.fiefs[s].siege as usize].case as usize);
            let (gv, gt) = (self.fiefs[v].gens.max(1), self.fiefs[t].gens);
            let mut d = cle.pour(self.cle_fief(v));
            let mut cible = 62 + self.fiefs[t].prestige / 3 - km / 11 - (lui.trait_(Trait::Ambition) - 50) / 2 + (haut.trait_(Trait::Parole) - 50) / 5;
            if self.fiefs[v].maison == self.fiefs[s].maison { cible += 14; }
            cible += if self.peuple_de(v) == self.peuple_de(t) { 6 } else { -14 };
            // Seul contre le reste, on réfléchit.
            cible += ((gt / gv) as i32 * 2).min(20);
            if self.fiefs[t].regence > self.date { cible -= 16; }
            if self.parents(lui.id, haut.id) { cible += 10; }
            // Un roi qui laisse ses gens mourir de faim n'est plus tout à fait un roi.
            if self.lieux[self.fiefs[v].siege as usize].assiette < 76 { cible -= 13; }
            // Trop de monde à tenir : on ne peut pas être partout.
            cible -= (self.branches[s].len() as i32 - 7 - haut.trait_(Trait::Parole) / 14).max(0) * 4;
            cible += d.entre(-9, 9);
            let l = &mut self.fiefs[v].loyal;
            *l = (*l + (cible - *l) / 4).clamp(0, 100);
        }
    }
    /// Frères, parents, ou mariés l'un à l'autre.
    pub fn parents(&self, a: Aid, b: Aid) -> bool {
        let (Some(x), Some(y)) = (self.registre.proche(a), self.registre.proche(b)) else { return false };
        x.pere == b || x.mere == b || y.pere == a || y.mere == a || x.pere != 0 && x.pere == y.pere || x.mere != 0 && x.mere == y.mere || x.conjoint == b && b != 0
    }

    /// Là où l'on se serre, quelqu'un finit par parler plus fort que les autres.
    fn chefs_nouveaux(&mut self) {
        let cle = self.cle("chef");
        // Le seuil descend avec la taille du monde : sur un monde, un gros village suffit à faire naître un chef.
        let seuil = (200 * 18000 / self.taille.mesure()).max(50) as usize;
        for k in 0..self.lieux.len() {
            let l = &self.lieux[k];
            if l.fief != PERSONNE || !l.vivant() || l.ames.len() < seuil { continue; }
            let mut d = cle.pour(self.cle_lieu(k));
            // Un village entouré de seigneurs en a vite un ; un village au bout du monde attend longtemps.
            let menace = l.voisins.iter().filter(|v| self.lieux[v.0 as usize].fief != PERSONNE).count() as u32;
            let serre = (l.plein > self.date) as u32 + (l.assiette < 100) as u32;
            if d.n(10_000) >= 9 + serre * 16 + menace * 26 { continue; }
            let date = self.date;
            let Some(a) = l.ames.iter().filter(|a| (22..52).contains(&a.age(date)) && a.metier != Metier::Captif).max_by_key(|a| (a.trait_(Trait::Ambition) + a.trait_(Trait::Courage) + a.trait_(Trait::Ruse) / 2, a.id)).copied() else { continue };
            let e = self.arrive(Evt::new(Genre::Chef).a(k).qui(a.id).n(l.ames.len() as i32, 0).car(self.lieux[k].famine).car(self.lieux[k].evt));
            let m = self.fonder_une_maison(&a, k, e);
            self.fonder_un_fief(k, a, m, None, e);
        }
    }

    /// Un seigneur regarde les villages d'à côté qui n'ont personne.
    fn soumettre(&mut self) {
        let cle = self.cle("soumettre");
        for f in 0..self.fiefs.len() {
            if !self.fiefs[f].vit() || self.fiefs[f].seigneur == 0 || self.fiefs[f].regence > self.date { continue; }
            let Some(a) = self.ame_de(f) else { continue };
            let mut d = cle.pour(self.cle_fief(f));
            if self.fiefs[f].lieux.len() as i32 >= 7 + a.trait_(Trait::Parole) / 12 || !d.pct((a.trait_(Trait::Ambition) - 22) / 2) { continue; }
            let siege = self.lieux[self.fiefs[f].siege as usize].case as usize;
            let libre = self.fiefs[f].lieux.iter().flat_map(|&l| self.lieux[l as usize].voisins.iter().map(|v| v.0 as usize)).filter(|&l| self.lieux[l].fief == PERSONNE && self.lieux[l].vivant()).min_by_key(|&l| (self.carte.distance(siege, self.lieux[l].case as usize), l));
            let Some(l) = libre else { continue };
            let (nous, eux) = (self.fiefs[f].propres as i32, self.lieux[l].ames.len() as i32);
            let peur = nous * 100 / eux.max(1) + self.fiefs[f].prestige + d.entre(-60, 60);
            if peur < 90 { continue; }
            let mut e = Evt::new(Genre::Soumission).a(l).vers(self.fiefs[f].siege as usize).qui(a.id).car(self.fiefs[f].evt);
            if peur < 190 {
                // Ils ont pris les fourches. Quelques-uns ne les ont pas reposées.
                let n = d.entre(2, 9 + eux / 60);
                let ev = self.evts.len() as Eid;
                let morts = self.faucher(l, n as usize, &mut d, |a, t| a.age(t) >= 16 && !a.femme(), Fin::Meurtre, Some(ev));
                e = e.n(morts as i32, 1).pese(16);
            }
            self.arrive(e);
            self.donner_un_lieu(l, f);
        }
    }

    /// Fait mourir des gens d'un lieu, pris au hasard parmi ceux qui conviennent. Rend combien.
    pub fn faucher(&mut self, l: usize, n: usize, d: &mut Des, qui: impl Fn(&Ame, Date) -> bool, fin: Fin, evt: Option<Eid>) -> usize {
        let date = self.date;
        // Un seul dé pour tous, mêlé à l'étoile de chacun : quelqu'un de plus dans le village ne change pas le sort des autres.
        let sel = d.brut();
        let mut v: Vec<(u64, Aid)> = self.lieux[l].ames.iter().filter(|a| qui(a, date)).map(|a| (brasser(sel ^ u64::from(a.etoile)), a.id)).collect();
        v.sort_unstable();
        v.truncate(n);
        let mut morts: Vec<Aid> = v.into_iter().map(|x| x.1).collect();
        morts.sort_unstable();
        self.retirer_les_morts(l, &morts, fin, evt);
        morts.len()
    }
    /// Tue ces gens-là, tous d'un même lieu, et laisse des veufs et des veuves. La liste doit être en ordre.
    pub fn retirer_les_morts(&mut self, l: usize, morts: &[Aid], fin: Fin, evt: Option<Eid>) {
        if morts.is_empty() { return; }
        self.lieux[l].ranger();
        let mut v = Vec::with_capacity(morts.len());
        self.lieux[l].ames.retain(|a| if morts.binary_search(&a.id).is_ok() { v.push(*a); false } else { true });
        for a in v {
            if a.conjoint != 0 { if let Some(k) = self.lieux[l].trouver(a.conjoint) { let c = &mut self.lieux[l].ames[k]; if c.conjoint == a.id { c.conjoint = 0; c.etat |= VEUF; } } }
            self.mourir(&a, l, fin, evt);
        }
    }

    /// Un titre se prend le jour où personne ne rit.
    fn couronnes(&mut self) {
        let tetes: Vec<Fid> = self.souverains().collect();
        for f in tetes {
            let t = self.titre(f);
            if t <= self.fiefs[f].titre || self.fiefs[f].seigneur == 0 || self.fiefs[f].regence > self.date { continue; }
            self.fiefs[f].titre = t;
            let (p, siege, n) = (self.fiefs[f].seigneur, self.fiefs[f].siege as usize, self.fiefs[f].gens);
            let e = self.arrive(Evt::new(match t { Titre::Empereur => Genre::Empire, Titre::Roi => Genre::Couronne, _ => Genre::Titre }).a(siege).qui(p).n(f as i32, n as i32).trone(f).car(self.fiefs[f].evt));
            self.fiefs[f].evt = e;
            self.fiefs[f].prestige = (self.fiefs[f].prestige + 15).min(100);
            if let Some(x) = self.figures.get_mut(&p) { x.titre = t; }
        }
        // Personne ne reste roi sous un comte : la terre garde le titre de celle qui la tient. Une ville libre fait des ducs, pas des rois.
        for f in 0..self.fiefs.len() {
            let s = self.fiefs[f].suzerain;
            if !self.fiefs[f].vit() || s == PERSONNE { continue; }
            let haut = if self.fiefs[s as Fid].commune { Titre::Duc } else { self.fiefs[s as Fid].titre };
            if self.fiefs[f].titre > haut { self.fiefs[f].titre = haut; }
        }
    }

    // ---------- Hériter ----------

    /// Le maître d'une terre est mort. Qui vient après dépend de l'usage, de ce qu'il a laissé, et de qui le veut.
    pub(super) fn heriter(&mut self, f: Fid, mort: Ame, evt: Eid) {
        if !self.fiefs[f].vit() || self.fiefs[f].seigneur != 0 { return; }
        // Le siège est mort en septembre, et l'on n'en choisit un autre qu'en décembre : celui qui hérite n'aurait pas de maison où aller.
        if !self.lieux[self.fiefs[f].siege as usize].vivant() { self.changer_de_siege(f); if !self.fiefs[f].vit() { return; } }
        if let Some(fin) = self.registre.proche(mort.id).filter(|v| !v.vit()).map(|v| v.fin) { self.surnommer(f, &mort, fin); }
        self.fiefs[f].avant = mort.id;
        // Ce qu'un seul homme avait ramassé.
        let conquete = self.fiefs[f].victoires >= 4 && self.fiefs[f].gens as i64 > self.taille.mesure() * 9;
        if self.fiefs[f].commune && self.elire(f, mort.id, evt) { return; }
        let (siege, d) = (self.fiefs[f].siege as usize, self.date);
        let coutume = self.peuples[self.peuple_de(f)].coutume;
        let enfant = |a: &Ame| mort.id != 0 && (a.pere == mort.id || a.mere == mort.id);
        let frere = |a: &Ame| mort.id != 0 && a.id != mort.id && (mort.pere != 0 && a.pere == mort.pere || mort.mere != 0 && a.mere == mort.mere);
        let siens = self.les_siens(siege);
        let mut enfants: Vec<Ame> = siens.iter().filter(|a| enfant(a)).copied().collect();
        // D'usage, les fils passent d'abord. Pas partout.
        let egaux = self.peuples[self.peuple_de(f)].egaux;
        enfants.sort_by_key(|a| (!egaux && a.femme(), a.id));
        let freres: Vec<Ame> = siens.iter().filter(|a| frere(a) && a.age(d) >= 16).copied().collect();
        // Et derrière eux, les petits-enfants et les neveux.
        let parent = |p: Aid| self.registre.proche(p).map_or((0, 0), |v| (v.mere, v.pere));
        let neveux: Vec<Ame> = siens.iter().filter(|a| mort.id != 0 && !enfant(a) && !frere(a) && [a.mere, a.pere].iter().any(|&q| q != 0 && { let (m, p) = parent(q); m == mort.id || p == mort.id || p != 0 && p == mort.pere || m != 0 && m == mort.mere })).copied().collect();
        let mut choix: Vec<Ame> = match coutume { Coutume::Frere => freres.iter().chain(&enfants).copied().collect(), _ => enfants.iter().chain(&freres).copied().collect() };
        choix.extend(neveux);
        if coutume == Coutume::Election { choix.sort_by_key(|a| std::cmp::Reverse((a.age(d) >= 18) as i32 * 100 + a.trait_(Trait::Parole) + a.trait_(Trait::Courage) / 2)); }
        choix.retain(|a| self.regne(a.id).is_none());
        let tete = self.fiefs[f].souverain();
        if choix.is_empty() && self.fiefs[f].titre >= Titre::Comte && self.chercher_au_loin(f, mort, evt) { return; }
        if let Some(&h) = choix.first() {
            let e = self.arrive(Evt::new(Genre::Heritage).a(siege).qui(h.id).qui(mort.id).n(f as i32, h.age(d)).trone(f).car(evt).pese(if tete { 24 + self.fiefs[f].titre as i32 * 7 } else { 7 }));
            self.fiefs[f].evt = e;
            self.investir(f, h, e);
            if h.age(d) < 16 && tete { let e = self.arrive(Evt::new(Genre::Regence).a(siege).qui(h.id).n(f as i32, h.age(d)).trone(f).car(e)); self.fiefs[f].evt = e; }
            if coutume == Coutume::Partage && choix.len() > 1 { self.partager(f, enfants.get(1..).unwrap_or_default(), e); }
            self.ebranler(f, h, e);
            // Ceux qui commandaient sous lui se partagent la carte avant l'enterrement.
            if tete && conquete && self.cle("généraux").pour(self.cle_fief(f)).pct(26 + (50 - h.trait_(Trait::Parole)) / 2 + if h.age(d) < 20 { 24 } else { 0 }) { self.eclater(f, e); return; }
            // Celui qui ne règne pas, et qui y avait pensé.
            if tete && self.fiefs[f].titre >= Titre::Comte {
                let jaloux = choix[1..].iter().filter(|a| a.age(d) >= 18 && a.trait_(Trait::Ambition) > 62).max_by_key(|a| (a.trait_(Trait::Ambition), a.id)).copied();
                if let Some(a) = jaloux { self.pretendre(f, a, e); }
            }
            return;
        }
        // Personne. La maison s'éteint.
        let m = self.fiefs[f].maison;
        if m != PERSONNE && !(0..self.fiefs.len()).any(|x| x != f && self.fiefs[x].vit() && self.fiefs[x].maison == m) && self.maisons[m as usize].eteinte.is_none() {
            self.maisons[m as usize].eteinte = Some(d);
            let e = self.arrive(Evt::new(Genre::Extinction).a(siege).qui(mort.id).n(m as i32, an(d) - an(self.maisons[m as usize].fonde)).trone(f).car(evt).pese(16 + self.fiefs[f].titre as i32 * 12));
            self.fiefs[f].evt = e;
        }
        let e = self.fiefs[f].evt;
        if tete && self.branches[f].len() >= 2 && self.cle("éclater").pour(self.cle_fief(f)).pct(34 + self.fiefs[f].titre as i32 * 7) { self.eclater(f, e); }
        // Le plus fort de ceux qui restent là se sert.
        let Some(a) = self.lieux[siege].ames.iter().filter(|a| (20..58).contains(&a.age(d)) && a.metier != Metier::Captif && self.regne(a.id).is_none()).max_by_key(|a| ((a.metier == Metier::Soldat) as i32 * 30 + a.rang as i32 * 25 + a.trait_(Trait::Ambition) + a.trait_(Trait::Courage), a.id)).copied() else { self.dissoudre(f); return };
        let e = self.arrive(Evt::new(Genre::Usurpation).a(siege).qui(a.id).qui(mort.id).n(f as i32, 0).trone(f).car(e).pese(12 + self.fiefs[f].titre as i32 * 10));
        self.fiefs[f].maison = self.fonder_une_maison(&a, siege, e);
        self.fiefs[f].evt = e;
        self.investir(f, a, e);
        self.fiefs[f].prestige = -20;
    }

    /// Personne à la maison. Mais une fille s'est mariée au loin, et elle a des enfants.
    fn chercher_au_loin(&mut self, f: Fid, mort: Ame, evt: Eid) -> bool {
        if mort.id == 0 { return false; }
        let (siege, d) = (self.fiefs[f].siege as usize, self.date);
        for g in 0..self.fiefs.len() {
            if g == f || !self.fiefs[g].vit() { continue; }
            let la = self.fiefs[g].siege as usize;
            let v = &self.lieux[la].ames;
            let Some(elle) = v.iter().find(|a| a.rang >= 2 && (a.pere == mort.id || a.mere == mort.id)).copied() else { continue };
            // Un enfant qui n'attendait rien là où il est.
            let petit = v.iter().filter(|a| (a.mere == elle.id || a.pere == elle.id) && self.fiefs[g].seigneur != a.id && a.age(d) >= 8 && (a.conjoint == 0 || self.regne(a.conjoint).is_none())).nth(1).copied();
            if let Some(p) = petit.or_else(|| (elle.conjoint == 0 && self.fiefs[g].seigneur != elle.id).then_some(elle)) {
                self.deplacer(la, siege, p.id, true);
                let e = self.arrive(Evt::new(Genre::Heritage).a(siege).vers(la).qui(p.id).qui(mort.id).n(f as i32, p.age(d)).trone(f).trone(g).car(evt).pese(20 + self.fiefs[f].titre as i32 * 9));
                self.fiefs[f].evt = e;
                self.investir(f, p, e);
                self.ebranler(f, p, e);
                return true;
            }
            // Sinon, les deux terres n'en font plus qu'une. Celui qui gouvernait ici pour le mort gouverne pour l'autre.
            if self.fiefs[g].tete == self.fiefs[f].tete || self.fiefs[g].titre < self.fiefs[f].titre { continue; }
            let e = self.arrive(Evt::new(Genre::Union).a(siege).vers(la).qui(elle.id).qui(mort.id).trone(f).trone(g).car(evt).pese(24 + self.fiefs[f].titre as i32 * 12));
            self.fiefs[f].evt = e;
            let Some(a) = self.lieux[siege].ames.iter().filter(|a| (24..58).contains(&a.age(d)) && a.metier != Metier::Captif).max_by_key(|a| (a.rang, a.trait_(Trait::Parole), a.id)).copied() else { return false };
            self.fiefs[f].maison = self.fonder_une_maison(&a, siege, e);
            self.investir(f, a, e);
            self.jurer(f, g);
            self.fiefs[f].loyal = 60;
            return true;
        }
        false
    }

    /// Chaque enfant a sa part. En trois générations, il ne reste d'un royaume que des cousins.
    fn partager(&mut self, f: Fid, autres: &[Ame], evt: Eid) {
        let (siege, d) = (self.fiefs[f].siege, self.date);
        for a in autres.iter().filter(|a| a.age(d) >= 16).take(3) {
            let Some(&l) = self.fiefs[f].lieux.iter().filter(|&&l| l != siege).max_by_key(|&&l| (self.lieux[l as usize].ames.len(), l)) else { return };
            if self.fiefs[f].lieux.len() < 3 { return; }
            self.deplacer(siege as usize, l as usize, a.id, true);
            let Some(k) = self.lieux[l as usize].trouver(a.id) else { continue };
            let a = self.lieux[l as usize].ames[k];
            self.fiefs[f].lieux.retain(|&x| x != l);
            let m = self.fiefs[f].maison;
            let e = self.arrive(Evt::new(Genre::Partage).a(l as usize).vers(siege as usize).qui(a.id).trone(f).car(evt).pese(8 + self.fiefs[f].titre as i32 * 5));
            // Un frère de roi tient sa part de lui ; mais il est roi chez lui.
            let n = self.fonder_un_fief(l as usize, a, m, Some(f), e);
            self.fiefs[n].loyal = 45;
            // Des vassaux le suivent.
            let v: Vec<u16> = self.branches[f].iter().copied().filter(|&x| x as Fid != n).collect();
            for (i, x) in v.into_iter().enumerate() { if i % (autres.len() + 1) == 1 { self.jurer(x as Fid, n); } }
        }
    }

    /// Un nouveau maître : tous ceux qui avaient juré à l'ancien se demandent s'ils ont juré à celui-là.
    fn ebranler(&mut self, f: Fid, h: Ame, _evt: Eid) {
        // On avait juré à celui qui gagnait, pas à son fils.
        let gloire = self.fiefs[f].prestige.max(0);
        self.fiefs[f].prestige -= gloire / 2;
        let choc = 8 + if h.age(self.date) < 20 { 12 } else { 0 } + (50 - h.trait_(Trait::Parole)) / 5 + gloire / 6;
        for v in self.branches[f].clone() { let l = &mut self.fiefs[v as Fid].loyal; *l = (*l - choc).max(0); }
    }

    /// Plus de tête : chaque branche redevient un arbre.
    pub fn eclater(&mut self, f: Fid, evt: Eid) -> Eid {
        let (siege, n, gens) = (self.fiefs[f].siege as usize, self.branches[f].len(), self.fiefs[f].gens);
        let e = self.arrive(Evt::new(Genre::Eclatement).a(siege).n(n as i32, gens as i32).trone(f).car(evt).pese(20 + self.fiefs[f].titre as i32 * 16));
        for v in self.branches[f].clone() { self.rompre(v as Fid); self.fiefs[v as Fid].evt = e; }
        self.fiefs[f].evt = e;
        e
    }

    /// Le nom d'une terre, comme on la nomme quand elle n'a personne au-dessus d'elle.
    pub fn nom_du_pays(&self, f: Fid) -> String {
        let x = &self.fiefs[f];
        let nom = &self.lieux[x.siege as usize].nom;
        if x.commune { return format!("la {} {}", if x.villages > 12 { "république" } else { "ville libre" }, noms::de(nom)); }
        if x.titre >= Titre::Roi { let p = &self.peuples[self.peuple_de(f)]; if p.berceau == x.siege || x.titre == Titre::Empereur { return format!("{} des {}", x.titre.terre(), p.nom); } }
        format!("{} {}", x.titre.terre(), noms::de(nom))
    }
}

impl Terre {
    /// Dans les grandes maisons, on se marie d'un château à l'autre, et quelqu'un d'autre a choisi.
    pub(super) fn noces_des_grands(&mut self) {
        let d = self.date;
        let (mut hommes, mut femmes): (Vec<(Fid, Ame)>, Vec<(Fid, Ame)>) = (vec![], vec![]);
        for f in 0..self.fiefs.len() {
            if !self.fiefs[f].vit() { continue; }
            for a in &self.lieux[self.fiefs[f].siege as usize].ames {
                if a.rang < 2 || a.conjoint != 0 || a.a(ATTEND) { continue; }
                let age = a.age(d);
                if a.femme() { if (18..42).contains(&age) { femmes.push((f, *a)); } } else if (18..56).contains(&age) { hommes.push((f, *a)); }
            }
        }
        let cle = self.cle("noces des grands");
        let mut prises = vec![false; femmes.len()];
        for (f, a) in hommes {
            if !cle.pour(a.etoile).pct(38) { continue; }
            let (siege, regne) = (self.fiefs[f].siege, self.fiefs[f].seigneur == a.id);
            let mieux = (0..femmes.len()).filter(|&i| !prises[i] && femmes[i].0 != f && !self.parents(a.id, femmes[i].1.id)).filter_map(|i| {
                let (g, b) = femmes[i];
                // Celle qui règne ne quitte pas sa terre ; celui qui règne non plus.
                if regne && self.fiefs[g].seigneur == b.id || self.en_guerre(self.fiefs[f].tete as Fid, self.fiefs[g].tete as Fid) { return None; }
                let km = self.carte.distance(self.lieux[siege as usize].case as usize, self.lieux[self.fiefs[g].siege as usize].case as usize);
                let ecart = (a.age(d) - b.age(d) - 4).abs();
                let rang = (self.fiefs[f].titre as i32 - self.fiefs[g].titre as i32).abs();
                Some((400 - km - ecart * 9 - rang * 45 + if self.peuple_de(f) == self.peuple_de(g) { 60 } else { 0 } + cle.pour2(a.etoile, b.etoile).entre(0, 90), i))
            }).max();
            let siege = siege as usize;
            if let Some((_, i)) = mieux.filter(|m| m.0 > 60) {
                prises[i] = true;
                let (g, b) = femmes[i];
                let la = self.fiefs[g].siege as usize;
                let elle_regne = self.fiefs[g].seigneur == b.id;
                if elle_regne { self.deplacer(siege, la, a.id, false); } else { self.deplacer(la, siege, b.id, false); }
                let ici = if elle_regne { la } else { siege };
                self.unir(ici, a.id, b.id);
                let (m, n) = (self.fiefs[f].maison, self.fiefs[g].maison);
                self.alliances.insert((m.min(n), m.max(n)), d + 30 * 12);
                if self.fiefs[f].titre.max(self.fiefs[g].titre) >= Titre::Duc { let p = 6 + 4 * (self.fiefs[f].titre as i32 + self.fiefs[g].titre as i32); self.arrive(Evt::new(Genre::Noces).a(ici).qui(a.id).qui(b.id).trone(f).trone(g).pese(p)); }
            } else if a.age(d) > 23 {
                // Personne de son rang. Quelqu'un d'ici, alors.
                let v = &self.lieux[siege].ames;
                let b = v.iter().filter(|b| b.femme() && b.conjoint == 0 && !b.a(ATTEND) && b.rang < 2 && (18..34).contains(&b.age(d)) && b.pere != a.id).max_by_key(|b| (b.rang, b.trait_(Trait::Parole), b.id)).map(|b| b.id);
                if let Some(b) = b { self.unir(siege, a.id, b); self.marquer(siege, b, 0, a.rang.min(2)); }
            }
        }
        // Celles qui attendent depuis trop longtemps choisissent elles-mêmes.
        for (i, (f, b)) in femmes.into_iter().enumerate() {
            if prises[i] || b.age(d) < 27 { continue; }
            let siege = self.fiefs[f].siege as usize;
            let q = self.lieux[siege].ames.iter().filter(|a| !a.femme() && a.conjoint == 0 && !a.a(ATTEND) && a.rang < 2 && (20..46).contains(&a.age(d)) && a.id != b.pere).max_by_key(|a| (a.rang, a.trait_(Trait::Courage), a.id)).map(|a| a.id);
            if let Some(q) = q { self.unir(siege, q, b.id); }
        }
        self.alliances.retain(|_, jusque| *jusque > d);
    }
    pub fn unir(&mut self, l: usize, a: Aid, b: Aid) { if let (Some(i), Some(j)) = (self.lieux[l].trouver(a), self.lieux[l].trouver(b)) { let v = &mut self.lieux[l].ames; if v[i].conjoint == 0 && v[j].conjoint == 0 { (v[i].conjoint, v[j].conjoint) = (b, a); } } }
    /// Deux maisons unies par un mariage qui compte encore.
    pub fn allies(&self, f: Fid, g: Fid) -> bool { let (m, n) = (self.fiefs[f].maison, self.fiefs[g].maison); m == n || self.alliances.contains_key(&(m.min(n), m.max(n))) }

    pub(super) fn lois_des_fiefs(&self, f: &mut Vec<String>) {
        if self.regnes != compter_les_regnes(&self.figures) { f.push("le compte des règnes ne correspond plus aux figures".into()); }
        for (k, x) in self.fiefs.iter().enumerate() {
            if f.len() > 12 { return; }
            if !x.vit() { if !x.lieux.is_empty() || !self.branches[k].is_empty() || x.or != 0 { f.push(format!("le fief {k} n'existe plus, et tient encore quelque chose")); } continue; }
            for &l in &x.lieux { if self.lieux[l as usize].fief as usize != k { f.push(format!("{} est au fief {k}, et ne le sait pas", self.lieux[l as usize].nom)); } }
            if x.seigneur != 0 && !self.registre.vit(x.seigneur) { f.push(format!("un mort tient le fief {k} : {:?} {:?}", self.registre.proche(x.seigneur), self.figures.get(&x.seigneur))); }
            if x.seigneur != 0 && self.ame_de(k).is_none() {
                let ou = (0..self.lieux.len()).find(|&l| self.lieux[l].ames.iter().any(|a| a.id == x.seigneur));
                f.push(format!("le maître du fief {k}, {}, n'est pas chez lui {} mais {:?}, {:?}, dernier événement {:?}", x.seigneur, x.siege, ou, ou.map(|l| self.lieux[l].ames.iter().find(|a| a.id == x.seigneur).unwrap()), self.evts[x.evt as usize]));
            }
            if self.ame_de(k).is_some_and(|a| !a.a(CONNU)) { f.push(format!("{} tient le fief {k}, et personne n'apprendra sa mort", x.seigneur)); }
            if x.suzerain != PERSONNE && !self.fiefs[x.suzerain as Fid].vit() { f.push(format!("le fief {k} a juré à une terre qui n'existe plus")); }
            let mut t = k; let mut pas = 0;
            while self.fiefs[t].suzerain != PERSONNE && pas < 40 { t = self.fiefs[t].suzerain as Fid; pas += 1; }
            if x.tete as Fid != t { f.push(format!("le fief {k} ne sait plus qui est au-dessus de lui")); }
        }
        for (k, l) in self.lieux.iter().enumerate() { if l.fief != PERSONNE && !self.fiefs[l.fief as Fid].lieux.contains(&(k as u16)) { f.push(format!("{} croit être au fief {}", l.nom, l.fief)); } }
    }
}

const _: () = assert!(PERSONNE == NULLE_PART);
