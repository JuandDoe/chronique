//! Ce qui reste, des siècles après : une pierre avec des noms, des os dans une cave, un pot d'or, un vieux tort dont on a oublié la raison, et trois versions d'un même jour.
//!
//! Repères : une `Pierre` garde les vrais noms d'un village. `se_rappeler()` passe une fois l'an. `appeler()` donne le nom que les gens donnent à un événement. `versions()`, `lendemain()` et `fosse()` ne changent rien : ils se calculent à la lecture, dans le registre.

use super::ames::*;
use super::bataille::Bataille;
use super::bourses::Bourse;
use super::dits::{de, lettres, milliers};
use super::evts::{Eid, Evt, Genre, RIEN};
use super::fiefs::{Fid, Surnom, Titre};
use super::melee::{Arme, Issue, Ost};
use super::registre::Fin;
use super::Terre;
use std::collections::{BTreeMap, BTreeSet};

/// Ceux d'un village qui ne sont pas revenus, gravés l'hiver d'après.
pub struct Pierre {
    pub lieu: u16,
    pub deuil: Eid,
    /// Le numéro, le prénom, la famille.
    pub noms: Vec<(Aid, u16, u16)>,
    pub trouvee: Option<Eid>,
}

#[derive(Default)]
pub struct Memoire {
    pub pierres: Vec<Pierre>,
    /// Les fosses déjà rouvertes.
    pub fosses: BTreeSet<Eid>,
    /// Les armes qui ont déjà surpris tout le monde, un bit chacune.
    pub armes: u8,
}

/// Ce qu'on trouve quand on creuse.
#[derive(Default, Clone, Copy, Debug)]
pub struct Os { pub hommes: u32, pub femmes: u32, pub enfants: u32, pub vieux: u32 }
impl Os { pub fn tous(&self) -> u32 { self.hommes + self.femmes + self.enfants + self.vieux } }

/// Ce que le jour d'après apprend à ceux qui retournent les corps.
#[derive(Default, Debug)]
pub struct Lendemain {
    pub peres: Vec<(Aid, Aid)>,
    pub freres: Vec<(Aid, Aid)>,
    pub ennemis: Vec<(Aid, Aid)>,
    pub jeune: Aid,
    pub vieux: Aid,
    pub enfants: Aid,
    pub villages: u32,
    /// Le village qui a le plus perdu, et combien.
    pub vide: (u16, u32),
}

impl Terre {
    /// Une fois l'an : ce que la terre rend.
    pub(super) fn se_rappeler(&mut self) {
        let (date, cle) = (self.date, self.cle("mémoire"));
        for k in 0..self.memoire.pierres.len() {
            let p = &self.memoire.pierres[k];
            let l = p.lieu as usize;
            if p.trouvee.is_some() || !self.lieux[l].vivant() || self.lieux[l].ames.len() < 40 || date - self.evts[p.deuil as usize].date < 190 * 12 { continue; }
            let mut d = cle.pour2(self.cle_lieu(l), self.cle_evt(p.deuil));
            if !d.sur(1, 1300) { continue; }
            // Quelqu'un porte encore un de ces noms : le même, en entier.
            let ici = &self.lieux[l].ames;
            let meme = p.noms.iter().enumerate().find_map(|(i, &(_, pre, fam))| ici.iter().filter(|a| a.prenom == pre && a.famille == fam && a.age(date) > 5).min_by_key(|a| (a.age(date), a.id)).map(|a| (i as i32 + 1, a.id)));
            let enfant = ici.iter().filter(|a| (6..14).contains(&a.age(date))).nth(d.n(9) as usize).or(ici.first()).map_or(0, |a| a.id);
            let (rang, qui) = meme.unwrap_or((0, enfant));
            let (n, deuil) = (p.noms.len() as i32, p.deuil);
            let e = self.arrive(Evt::new(Genre::PierreTrouvee).a(l).qui(qui).n(n, rang).car(deuil));
            self.memoire.pierres[k].trouvee = Some(e);
        }
        // On creuse une cave, et la terre n'est pas pareille.
        let vieux: Vec<Eid> = self.malheurs.memoires.values().copied().filter(|&e| date - self.evts[e as usize].date > 150 * 12 && !self.memoire.fosses.contains(&e)).collect();
        for e in vieux {
            let l = self.evts[e as usize].lieu as usize;
            if l >= self.lieux.len() || !self.lieux[l].vivant() || self.lieux[l].ames.len() < 250 { continue; }
            let mut d = cle.pour2(self.cle_evt(e), 1u64);
            let n = self.morts_de(e) as i32;
            if n < 300 || !d.sur(1, 1600) { continue; }
            let Some(q) = self.lieux[l].ames.iter().filter(|a| matches!(a.metier, Metier::Macon | Metier::Paysan) && a.age(date) > 16).nth(d.n(40) as usize).map(|a| a.id) else { continue };
            self.memoire.fosses.insert(e);
            self.arrive(Evt::new(Genre::Os).a(l).qui(q).n(n, (date - self.evts[e as usize].date) / 12).car(e));
        }
        // Le pot de quelqu'un qui pensait revenir.
        let mut d = cle.des();
        if self.or_perdu > 4000 && d.sur(1, 26) {
            let debout: Vec<usize> = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant()).collect();
            let Some(l) = self.au_sort(&debout, &mut d) else { return };
            let Some(q) = Some(()).and_then(|_| self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Paysan && a.age(date) > 11 && a.rang < 2).nth(d.n(20) as usize).copied()) else { return };
            let n = (self.or_perdu / d.entre(200, 1600) as i64).max(30);
            let n = self.payer(Bourse::Perdu, Bourse::Lieu(l as u16), n);
            // Une tête sur la pièce. Il y a eu des rois, ici.
            let rois: Vec<Aid> = self.evts.iter().filter(|x| x.genre == Genre::Couronne && date - x.date > 140 * 12).map(|x| x.qui[0]).collect();
            let roi = super::etoiles::tirer(&rois, &mut d, |p| self.etoile(p).into()).unwrap_or(0);
            let tue = d.pct(30);
            let e = self.arrive(Evt::new(Genre::Pot).a(l).qui(q.id).qui(roi).n(n as i32, tue as i32));
            if tue { self.retirer_les_morts(l, &[q.id], Fin::Meurtre, Some(e)); } else { self.connaitre(l, q.id, e); }
        }
    }

    /// Un village fait graver ceux qui manquent. Le tailleur demande comment cela s'écrit.
    pub(super) fn graver(&mut self, l: usize, deuil: Eid, partis: impl Iterator<Item = Aid>) {
        let noms: Vec<(Aid, u16, u16)> = partis.filter_map(|p| self.registre.proche(p).filter(|v| !v.vit()).map(|v| (p, v.prenom, v.famille))).collect();
        if noms.len() > 9 { self.memoire.pierres.push(Pierre { lieu: l as u16, deuil, noms, trouvee: None }); }
    }

    /// La première fois qu'un homme qui ne sait pas se battre tue un cavalier de loin, tous les cavaliers l'apprennent.
    pub(super) fn premiere_fois(&mut self, issue: &Issue, osts: &[Ost; 2], l: usize, e: Eid) {
        for (bit, arme, savoir) in [(1u8, Arme::Arbalete, super::savoirs::ARBALETE), (2, Arme::Pique, super::savoirs::PIQUE), (4, Arme::Poudre, super::savoirs::POUDRE)] {
            if self.memoire.armes & bit != 0 { continue; }
            let (mut n, mut mieux): (i32, Option<(i32, u8, Aid, Aid)>) = (0, None);
            for c in 0..2 {
                for (h, s) in osts[c].hommes.iter().zip(&issue.sorts[c]) {
                    if !s.sort.mort() || s.par == 0 { continue; }
                    let Ok(k) = osts[1 - c].hommes.binary_search_by_key(&s.par, |x| x.id) else { continue };
                    let q = &osts[1 - c].hommes[k];
                    if q.arme != arme { continue; }
                    n += 1;
                    if h.arme == Arme::Cheval && !q.sait { let rang = self.figures.get(&h.id).map_or(0, |f| f.titre as i32 + 1); if mieux.is_none_or(|(r, a, ..)| (rang, h.age) > (r, a)) { mieux = Some((rang, h.age, h.id, q.id)); } }
                }
            }
            let Some((rang, _, mort, tueur)) = mieux.filter(|_| n >= 12) else { continue };
            self.memoire.armes |= bit;
            let x = self.arrive(Evt::new(Genre::Arme).a(l).qui(tueur).qui(mort).n(arme as i32, n).car(e).car(self.savoirs.trouves.get(savoir).copied().flatten().map(|x| x.0)).pese(40 + rang * 5));
            self.nommer_un_heros(tueur, x);
        }
    }

    /// Le plus vieux tort entre deux peuples, s'il fait encore mal.
    pub(super) fn vieux_tort(&self, a: Fid, b: Fid) -> Option<Eid> {
        let (p, q) = (self.peuple_de(a) as u16, self.peuple_de(b) as u16);
        self.haines.get(&(p.min(q), p.max(q))).filter(|h| h.0 > 24 && h.1 != RIEN).map(|h| h.1)
    }

    /// On donne un nom à quelqu'un quand il ne peut plus répondre.
    pub(super) fn surnommer(&mut self, f: Fid, m: &Ame, fin: Fin) {
        let x = &self.fiefs[f];
        if x.titre < Titre::Comte || self.figures.get(&m.id).is_none_or(|y| y.surnom.is_some()) { return; }
        let (age, regne) = (m.age(self.date), (self.date - x.depuis) / 12);
        let mut d = self.cle("surnom").pour(m.etoile);
        let haut = x.titre >= Titre::Duc;
        let peste = self.malheurs.derniere_peste > x.depuis;
        let s = if fin == Fin::Noye { Surnom::Noye }
            else if x.sacs >= 2 && m.trait_(Trait::Compassion) < 45 { Surnom::Cruel }
            else if x.victoires >= 4 { Surnom::Conquerant }
            else if x.sacs >= 3 { Surnom::Rouge }
            else if x.batis >= 1 && regne > 9 { Surnom::Batisseur }
            else if m.a(ESTROPIE) && d.pct(60) { Surnom::Boiteux }
            else if haut && age < 21 { Surnom::Jeune }
            else if haut && age > 71 { Surnom::Vieux }
            else if peste && d.pct(34) { Surnom::Maudit }
            else if haut && regne > 22 && x.victoires == 0 && m.trait_(Trait::Compassion) > 62 { if d.pct(50) { Surnom::Juste } else { Surnom::Sage } }
            else if haut && m.trait_(Trait::Foi) > 88 { Surnom::Pieux }
            else if haut && x.victoires >= 2 && d.pct(30) { if d.pct(50) { Surnom::Vengeur } else { Surnom::Chanceux } }
            else { return };
        if let Some(y) = self.figures.get_mut(&m.id) { y.surnom = Some(s); }
    }

    // ---------- À la lecture ----------

    /// Comment on appelle cela, dans les villages.
    pub fn appeler(&self, e: Eid) -> String {
        let x = &self.evts[e as usize];
        let (dl, quand) = (super::dits::clair(&self.de_l(x.lieu)), an(x.date));
        let s = match x.genre {
            Genre::Bataille => format!("la bataille {dl}"),
            Genre::Sac => format!("le sac {dl}"),
            Genre::Assaut => format!("l'assaut {dl}"),
            Genre::Bouches => format!("la porte {dl}"),
            Genre::Deportation => format!("les chariots {dl}"),
            Genre::Peste => format!("la peste de {quand}"),
            Genre::Famine => format!("la faim de {quand}"),
            Genre::Eruption => format!("la montagne {dl}"),
            Genre::Vague => format!("la vague de {quand}"),
            Genre::DigueRompue => format!("la digue {dl}"),
            Genre::Incendie => format!("le feu {dl}"),
            Genre::Tremblement => format!("la secousse de {quand}"),
            Genre::Horde => format!("l'année de la poussière, {quand}"),
            Genre::Croisade => format!("le grand départ de {quand}"),
            _ => format!("l'année {quand}"),
        };
        format!("⟦e{e}|{s}⟧")
    }
    /// Une bataille, trois nombres : ce qu'écrit le vainqueur, ce qu'avoue le vaincu, et ce que compte le registre.
    pub fn versions(&self, b: &Bataille) -> (u32, u32, u32) {
        let d = super::des::brasser(b.evt as u64 ^ self.graine);
        let p = &b.camps[1 - b.gagnant as usize];
        let morts = |c: &super::bataille::Camp| c.tues + c.fuyards + c.noyes;
        let rond = |n: u32| { let pas = if n >= 5000 { 1000 } else if n >= 1000 { 500 } else { 50 }; ((n + pas / 2) / pas).max(1) * pas };
        (rond(morts(p) * (3 + (d % 5) as u32)), rond(morts(p) / (4 + (d >> 8) as u32 % 9)), b.morts())
    }
    /// Qui est là-dessous ? Le registre le sait.
    pub fn fosse(&self, e: Eid) -> Os {
        let mut o = Os::default();
        let date = self.evts[e as usize].date;
        for k in self.seaux_nes_entre(date - 96 * 12, date) {
            let Some(s) = self.registre.seau(k) else { continue };
            for v in s.iter().filter(|v| v.evt == e + 1 && !v.vit()) {
                match (v.age(date), v.femme()) { (0..=11, _) => o.enfants += 1, (56.., _) => o.vieux += 1, (_, true) => o.femmes += 1, _ => o.hommes += 1 }
            }
        }
        o
    }
    /// Les seaux du registre où se trouvent ceux qui sont nés entre deux dates.
    pub fn seaux_nes_entre(&self, a: Date, b: Date) -> std::ops::Range<usize> {
        let ligne = |d: Date| { let y = (d - DEBARQUEMENT).div_euclid(12); if y < 0 { 0 } else { self.annees.get(y as usize).copied().unwrap_or(self.registre.suivant()) } };
        ligne(a) as usize / super::registre::SEAU..(ligne(b + 12) as usize / super::registre::SEAU + 1).min(self.registre.seaux())
    }
    /// Le jour d'après, on retourne les corps et l'on cherche des visages.
    pub fn lendemain(&self, b: &Bataille) -> Lendemain {
        let mut r = Lendemain::default();
        // Les morts, leur camp, et ceux dont ils sont nés.
        let mut morts: BTreeMap<Aid, (usize, Aid, Aid, u8, u8)> = BTreeMap::new();
        let mut villages: BTreeMap<u16, u32> = BTreeMap::new();
        for c in 0..2 {
            for h in &b.camps[c].liste {
                let Some(v) = self.registre.vie(h.id).filter(|v| v.evt == b.evt + 1) else { continue };
                morts.insert(h.id, (c, v.mere, v.pere, h.age, v.enfants));
                *villages.entry(h.lieu).or_default() += 1;
            }
        }
        let mut meres: BTreeMap<Aid, Vec<Aid>> = BTreeMap::new();
        for (&p, &(_, mere, pere, ..)) in &morts {
            if pere != 0 && morts.contains_key(&pere) { r.peres.push((pere, p)); }
            if mere != 0 { meres.entry(mere).or_default().push(p); }
        }
        for v in meres.values() { for (i, &p) in v.iter().enumerate() { for &q in &v[i + 1..] { if morts[&p].0 == morts[&q].0 { r.freres.push((p, q)); } else { r.ennemis.push((p, q)); } } } }
        r.jeune = morts.iter().min_by_key(|(p, v)| (v.3, **p)).map_or(0, |x| *x.0);
        r.vieux = morts.iter().max_by_key(|(p, v)| (v.3, **p)).map_or(0, |x| *x.0);
        r.enfants = morts.iter().max_by_key(|(p, v)| (v.4, **p)).filter(|x| x.1.4 > 2).map_or(0, |x| *x.0);
        r.villages = villages.len() as u32;
        r.vide = villages.into_iter().max_by_key(|&(l, n)| (n, l)).unwrap_or((super::evts::NULLE_PART, 0));
        r
    }
    /// La même chose, en phrases.
    pub fn dire_le_lendemain(&self, b: &Bataille) -> Vec<String> {
        let r = self.lendemain(b);
        let mut v = vec![];
        if r.vide.1 == 0 { return v; }
        let ans = |p: Aid| self.registre.vie(p).map_or(0, |x| x.age(self.date));
        v.push(format!("Ils venaient de {} villages. {} en a perdu {}.", milliers(r.villages as i64), self.jl(r.vide.0), lettres(r.vide.1 as i32)));
        if let Some(&(p, q)) = r.peres.first() { v.push(format!("{} et son fils {} étaient dans la même ligne{}.", self.jp(p), self.jp(q), match r.peres.len() { 1 => String::new(), n => format!(". On compte {} pères qui sont morts avec un fils", lettres(n as i32)) })); }
        if let Some(&(p, q)) = r.freres.first() { v.push(format!("{} et {} avaient la même mère. {}", self.jp(p), self.jp(q), match r.freres.len() { 1 => "Elle vit encore, ou pas.".into(), n => format!("Elles sont {} dans ce cas.", lettres(n as i32)) })); }
        if let Some(&(p, q)) = r.ennemis.first() { v.push(format!("{} et {} aussi, mais pas du même côté.", self.jp(p), self.jp(q))); }
        if r.jeune != 0 { v.push(format!("Le plus jeune, {}, avait {} ans. Le plus vieux, {}, en avait {}.", self.jp(r.jeune), lettres(ans(r.jeune)), self.jp(r.vieux), lettres(ans(r.vieux)))); }
        if r.enfants != 0 { let n = self.registre.vie(r.enfants).map_or(0, |x| x.enfants); v.push(format!("{} avait {} enfants. On a gardé la place {} à table.", self.jp(r.enfants), lettres(n as i32), de(&self.jp(r.enfants)))); }
        v
    }
}
