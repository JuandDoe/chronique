//! Les annales : de quoi revoir mille ans d'un coup d'œil. On note au passage qui tient quoi, comment s'appelle chaque pays, et par où sont passées les armées et la peste. Rien ici ne change l'histoire.
//!
//! Repères : `noter_le_mois()` tient le journal des terres, `noter_l_annee()` celui des pays et des gens ; `terres_en()` et `nom_alors()` le relisent.

use super::ames::{Aid, Date};
use super::evts::{Eid, Genre, NULLE_PART};
use super::fiefs::{Fid, Titre};
use super::guerre::Armee;
use super::melee::Arme;
use super::{Terre, PAS};
use std::collections::BTreeMap;

/// Un compte de tous les gens, lieu par lieu.
#[derive(Clone, Debug)]
pub struct Cliche { pub date: Date, pub gens: Vec<u32> }
/// Un pays, à partir de ce jour : son nom, son titre et qui le tient.
#[derive(Clone, Copy, Debug)]
pub struct Etat { pub date: Date, pub fief: u16, pub nom: u32, pub titre: Titre, pub tete: u16, pub seigneur: Aid, pub gens: u32 }
/// Une armée a dormi là. `quand` compte les pas : six par mois.
#[derive(Clone, Copy, Debug)]
pub struct Marche { pub evt: Eid, pub quand: u32, pub ou: u16, pub hommes: u32 }
/// Un malheur est passé là ce mois-là.
#[derive(Clone, Copy, Debug)]
pub struct Touche { pub evt: Eid, pub date: Date, pub lieu: u16, pub morts: u32 }
/// Quelqu'un qui entre dans une armée, avec l'arme qu'il porte vraiment. `None` : un membre de la suite, sans arme de soldat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entree { pub id: Aid, pub arme: Option<Arme> }
/// Une halte et les changements de membres depuis la précédente. Les appels vides gardent la route des petites armées.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Appel { pub evt: Eid, pub quand: u32, pub ou: u16, pub hommes: u32, pub entres: Vec<Entree>, pub sortis: Vec<Aid> }

#[derive(Default)]
pub struct Annales {
    pub noms: Vec<String>,
    /// Chaque lieu qui change de maître : quand, lequel, et sous quelle tête. `NULLE_PART` : à personne.
    pub terres: Vec<(Date, u16, u16)>,
    /// Chaque terre, quand son nom, son titre ou son maître change.
    pub pays: Vec<Etat>,
    pub cliches: Vec<Cliche>,
    /// Ce qui couvait à la fin de chaque année : la date, les deux têtes, la charge.
    pub poudre: Vec<(Date, u16, u16, i32)>,
    pub marches: Vec<Marche>,
    /// Le dernier pas noté.
    pub pas: u32,
    pub touches: Vec<Touche>,
    /// Les cases changées en verre, une à une.
    pub verre: Vec<(Date, u32)>,
    /// La tête de chaque lieu, au dernier mois noté.
    pub sous: Vec<u16>,
    /// Ce qu'on a noté de chaque terre, dans l'ordre : des rangs dans `pays`.
    pub par_terre: Vec<Vec<u32>>,
    /// Toutes les haltes, avec les identités qui entrent et sortent. Écrit séparément depuis la forme 6.
    pub appels: Vec<Appel>,
    /// Les membres connus à la dernière halte de chaque armée, pour ne noter que les changements. Reconstruit des `appels` à la réouverture.
    pub membres: BTreeMap<Eid, BTreeMap<Aid, Option<Arme>>>,
}

/// À partir de combien d'hommes on suit une armée des yeux. Devant un mur, trente se remarquent aussi : le siège se voit de chaque fenêtre.
const VISIBLE: usize = 300;
/// Combien de mois dure, au plus, un siège dont personne n'a noté la fin.
const SANS_FIN: Date = 36;
/// À partir de combien de rancune un bord se remarque : deux morts, ou un hiver de mauvais voisins.
pub const COUVE: i32 = 40;

impl Annales {
    fn nommer(&mut self, n: String) -> u32 {
        // Les noms reviennent : on regarde d'abord parmi les derniers.
        if let Some(k) = self.noms.iter().rev().take(400).position(|x| *x == n) { return (self.noms.len() - 1 - k) as u32; }
        self.noms.push(n);
        self.noms.len() as u32 - 1
    }

    /// Les membres réels d'une armée, soldats et suite, avec ce qu'ils portent. Aucun dé n'intervient ici.
    fn actuels(a: &Armee) -> BTreeMap<Aid, Option<Arme>> {
        a.hommes.iter().map(|h| (h.ame.id, Some(h.arme))).chain(a.suite.iter().map(|(_, a)| (a.id, None))).collect()
    }
    /// Note une halte et seulement ce qui a changé depuis la précédente. Une arme qui change est une sortie suivie d'une entrée.
    fn appeler(&mut self, a: &Armee, quand: u32) {
        let actuels = Self::actuels(a);
        let avant = self.membres.entry(a.evt).or_default();
        let mut sortis: Vec<Aid> = avant.iter().filter(|(id, arme)| actuels.get(*id) != Some(*arme)).map(|(id, _)| *id).collect();
        let mut entres: Vec<Entree> = actuels.iter().filter(|(id, arme)| avant.get(*id) != Some(*arme)).map(|(id, arme)| Entree { id: *id, arme: *arme }).collect();
        sortis.sort_unstable(); entres.sort_unstable_by_key(|e| e.id);
        self.appels.push(Appel { evt: a.evt, quand, ou: a.ou, hommes: actuels.len() as u32, entres, sortis });
        *avant = actuels;
    }
    /// La dernière halte d'une armée qui n'existe plus. On note d'abord ses membres actuels, puis leur sortie : une armée brève n'a pas de trou.
    fn congedier_appel(&mut self, a: &Armee, quand: u32) {
        self.appeler(a, quand);
        let avant = self.membres.entry(a.evt).or_default();
        let mut sortis: Vec<Aid> = avant.keys().copied().collect();
        sortis.sort_unstable();
        self.appels.push(Appel { evt: a.evt, quand, ou: a.ou, hommes: 0, entres: vec![], sortis });
        avant.clear();
    }
    /// Refait le cache des membres sans relire le registre ni changer les appels.
    pub fn reconstruire_membres(&mut self) {
        self.membres.clear();
        let (appels, membres) = (&self.appels, &mut self.membres);
        for a in appels {
            let m = membres.entry(a.evt).or_default();
            for &p in &a.sortis { m.remove(&p); }
            for e in &a.entres { m.insert(e.id, e.arme); }
        }
    }
}

impl Terre {
    /// Qui tient quoi, ce mois-ci. On n'écrit que ce qui a changé.
    pub(super) fn noter_le_mois(&mut self) {
        self.annales.sous.resize(self.lieux.len(), NULLE_PART);
        for l in 0..self.lieux.len() {
            let t = if self.lieux[l].vivant() { self.tete_de(l).map_or(NULLE_PART, |t| t as u16) } else { NULLE_PART };
            if self.annales.sous[l] != t { self.annales.sous[l] = t; self.annales.terres.push((self.date, l as u16, t)); }
        }
    }
    pub(super) fn noter_l_annee(&mut self) {
        self.annales.par_terre.resize(self.fiefs.len(), vec![]);
        for f in 0..self.fiefs.len() {
            let x = &self.fiefs[f];
            if !x.vit() { continue; }
            let nom = self.nom_du_pays(f);
            if let Some(a) = self.annales.par_terre[f].last().map(|&k| self.annales.pays[k as usize]) { if a.titre == x.titre && a.seigneur == x.seigneur && a.tete == x.tete && self.annales.noms[a.nom as usize] == nom { continue; } }
            let e = Etat { date: self.date, fief: f as u16, nom: 0, titre: x.titre, tete: x.tete, seigneur: x.seigneur, gens: x.gens };
            let nom = self.annales.nommer(nom);
            let k = self.annales.pays.len() as u32;
            self.annales.par_terre[f].push(k);
            self.annales.pays.push(Etat { nom, ..e });
        }
        if self.an() % 10 == 0 { self.lever_la_carte(); }
        // Chaque bord où l'on s'en veut assez pour que cela se voie.
        let d = self.date;
        let v: Vec<(Date, u16, u16, i32)> = self.tensions.iter().filter(|(k, t)| t.charge >= COUVE && self.fiefs[k.0 as Fid].souverain() && self.fiefs[k.1 as Fid].souverain()).map(|(k, t)| (d, k.0, k.1, t.charge)).collect();
        self.annales.poudre.extend(v);
    }
    /// On compte tout le monde, lieu par lieu.
    pub fn lever_la_carte(&mut self) { self.annales.cliches.push(Cliche { date: self.date, gens: self.lieux.iter().map(|l| l.ames.len() as u32).collect() }); }

    /// Où dorment les armées, ce pas-ci.
    pub(super) fn noter_les_marches(&mut self, pas: i32) {
        let quand = (self.date * 6 + pas) as u32;
        self.annales.pas = quand;
        for a in &mut self.armees {
            // Une fois qu'on l'a vue, on ne la quitte plus : sinon elle sauterait d'un bout à l'autre du pays le jour où elle se disperse.
            if a.vue != a.ou && (a.hommes.len() >= VISIBLE || a.siege.is_some() || a.vue != NULLE_PART) {
                a.vue = a.ou;
                self.annales.marches.push(Marche { evt: a.evt, quand, ou: a.ou, hommes: (a.hommes.len() + a.suite.len()) as u32 });
            }
            // Les identités sont notées pour toutes les armées, même celles que la carte ne montre pas encore.
            self.annales.appeler(a, quand);
        }
    }
    /// Une armée n'est plus là : dispersée, rentrée chez elle, ou fondue dans une autre. Zéro homme : c'est fini.
    pub(super) fn congedier(&mut self, k: usize) -> Armee {
        let a = self.armees.remove(k);
        let quand = self.annales.pas.max(self.date as u32 * 6);
        if a.vue != NULLE_PART { self.annales.marches.push(Marche { evt: a.evt, quand, ou: a.ou, hommes: 0 }); }
        self.annales.congedier_appel(&a, quand);
        a
    }
    pub(super) fn toucher(&mut self, evt: Eid, lieu: usize, morts: usize) { let date = self.date; self.annales.touches.push(Touche { evt, date, lieu: lieu as u16, morts: morts as u32 }); }

    // ---------- Relire ----------

    /// Chaque ville fermée : l'événement, le lieu, du jour où l'on ferme les portes au jour où elles s'ouvrent. Une fin qu'on n'a pas notée est celle de l'armée, partie sans un mot.
    pub fn sieges(&self) -> Vec<(Eid, u16, Date, Date)> {
        let mut v: Vec<(Eid, u16, Date, Date)> = vec![];
        let mut ici: Vec<Option<usize>> = vec![None; self.lieux.len()];
        for (e, x) in self.evts.iter().enumerate() {
            let l = x.lieu as usize;
            match x.genre {
                Genre::Siege => { ici[l] = Some(v.len()); v.push((e as Eid, x.lieu, x.date, x.date + SANS_FIN)); }
                Genre::Chute | Genre::SiegeLeve => if let Some(k) = ici[l].take() { v[k].3 = v[k].3.min(x.date); },
                _ => {}
            }
        }
        v
    }

    /// Qui tenait chaque lieu à cette date.
    pub fn terres_en(&self, d: Date) -> Vec<u16> {
        let mut v = vec![NULLE_PART; self.lieux.len()];
        for &(_, l, t) in self.annales.terres.iter().take_while(|x| x.0 <= d) { v[l as usize] = t; }
        v
    }
    /// L'état d'une terre à cette date : le dernier qu'on ait noté. Avant le premier, on prend le premier.
    pub fn etat_en(&self, f: u16, d: Date) -> Option<&Etat> {
        let v = self.annales.par_terre.get(f as usize)?;
        let k = v.partition_point(|&k| self.annales.pays[k as usize].date <= d);
        v.get(k.saturating_sub(1)).map(|&k| &self.annales.pays[k as usize])
    }
    /// Comment on l'appelait alors.
    pub fn nom_alors(&self, f: u16, d: Date) -> String { self.etat_en(f, d).map_or_else(|| self.nom_du_pays(f as Fid), |e| self.annales.noms[e.nom as usize].clone()) }
    /// Combien de gens vivaient là au compte le plus proche.
    pub fn gens_en(&self, l: usize, d: Date) -> u32 { self.annales.cliches.iter().min_by_key(|c| (c.date - d).abs()).and_then(|c| c.gens.get(l)).copied().unwrap_or(0) }
    /// Le milieu d'un lieu, en points de la carte : en kilomètres.
    pub fn point(&self, l: usize) -> (i32, i32) { let (x, y) = self.carte.ou(self.lieux[l].case as usize); (x * PAS as i32 + PAS as i32 / 2, y * PAS as i32 + PAS as i32 / 2) }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::Taille;

    /// Chaque appel reconstruit exactement les membres de sa halte, et le cache final retrouve les armées qui existent encore.
    #[test]
    fn les_appels_reproduisent_les_vrais_membres_sans_echantillon() {
        let mut w = Terre::creer(11, Taille::Royaume, None).unwrap();
        for _ in 0..500 {
            w.passer_un_an();
            if !w.annales.appels.is_empty() && !w.armees.is_empty() { break; }
        }
        assert!(!w.annales.appels.is_empty() && !w.armees.is_empty(), "ce monde doit avoir une armée active");
        let mut membres: BTreeMap<Eid, BTreeMap<Aid, Option<Arme>>> = BTreeMap::new();
        for (i, a) in w.annales.appels.iter().enumerate() {
            let m = membres.entry(a.evt).or_default();
            for &p in &a.sortis { m.remove(&p); }
            for e in &a.entres {
                assert!(w.registre.vie(e.id).is_some(), "l'appel {i} cite #{}, qui n'existe pas", e.id);
                m.insert(e.id, e.arme);
            }
            assert_eq!(m.len(), a.hommes as usize, "les membres de l'appel {i}");
        }
        for a in &w.armees {
            let attendus = Annales::actuels(a);
            assert_eq!(membres.get(&a.evt), Some(&attendus), "les membres de l'armée {}", a.evt);
            assert!(w.annales.appels.iter().any(|x| x.evt == a.evt), "même une petite armée est notée");
        }
        w.annales.reconstruire_membres();
        assert_eq!(w.annales.membres, membres, "le cache reconstruit est celui des appels");
        assert!(w.lois().is_empty(), "{:?}", w.lois());
    }
}
