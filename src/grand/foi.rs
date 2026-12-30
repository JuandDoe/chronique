//! Ce qu'on croit : une phrase dite sans y penser un jour d'éclipse, une fillette noyée dont personne ne savait rien, un mot sur lequel deux moitiés du monde ne s'entendent plus.
//!
//! Repères : un `Culte` a un dogme (`DOGMES`), un élan et une ville sainte ; `croyances()` le fait passer de lieu en lieu une fois l'an. `schismes()` coupe un culte en deux pour un mot (`MOTS`). `precher()` lève une croisade quand la ville sainte est à d'autres. Une `Legende` part d'une vraie mort et grandit en trois siècles jusqu'à ne plus lui ressembler. `fin_du_monde()` la fixe à mars.

use super::ames::*;
use super::evts::{Eid, Evt, Genre, NULLE_PART};
use super::fiefs::{Fid, Titre, PERSONNE};
use super::guerre::{Armee, But, Homme};
use super::melee::Arme;
use super::registre::Fin;
use super::{noms, Terre};
use std::collections::BTreeMap;

/// Ce qu'une croyance change chez ceux qui la portent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effet { Rien, Douceur, Glaive, SansRois, SansOr, Livres, Bucher }

pub const DOGMES: [(&str, Effet); 24] = [
    ("le soleil reviendra toujours, mais il compte les fois", Effet::Rien),
    ("il n'y a qu'un dieu, et il est fatigué", Effet::Rien),
    ("les morts écoutent, il faut parler moins fort", Effet::Douceur),
    ("le pain est sacré, et qui le vend est maudit", Effet::SansOr),
    ("rien de ce qui brille n'est bon", Effet::SansOr),
    ("le feu se souvient de tout", Effet::Bucher),
    ("la mer est une personne, et on lui doit des excuses", Effet::Rien),
    ("on ne possède que ce qu'on a donné", Effet::Douceur),
    ("il ne faut rien tuer de ce qui vous regarde", Effet::Douceur),
    ("chacun a un nom que lui seul ignore", Effet::Livres),
    ("le monde a été fait un jour de pluie, par erreur", Effet::Livres),
    ("les rois naissent comme les veaux", Effet::SansRois),
    ("il y a douze vies, et celle-ci est la neuvième", Effet::Glaive),
    ("le silence est la seule prière", Effet::Rien),
    ("la nuit est plus vieille que le jour, et plus patiente", Effet::Rien),
    ("qui pardonne une fois devra pardonner toujours", Effet::Glaive),
    ("tout ce qui est écrit est vrai", Effet::Livres),
    ("l'épée est une clé, et il y a une porte", Effet::Glaive),
    ("ceux qui ont le don l'ont volé", Effet::Bucher),
    ("la terre n'est à personne, elle nous prête", Effet::SansRois),
    ("il faut compter les étoiles, et recommencer si l'on se trompe", Effet::Livres),
    ("on ne meurt que si l'on vous oublie", Effet::Rien),
    ("un seul homme juste suffit, et ce n'est pas vous", Effet::Bucher),
    ("le ciel est un couvercle, et quelqu'un le soulèvera", Effet::Glaive),
];

/// Pour quoi une moitié du monde a cessé de parler à l'autre.
pub const MOTS: [&str; 12] = [
    "s'il fallait dire « avec » ou « par »", "s'il fallait se laver d'abord la main gauche", "combien de doigts on lève pour bénir", "un calendrier qui avait neuf jours de trop", "si les chiens ont une âme", "une virgule",
    "si l'on peut prier assis", "la couleur d'un manteau que personne n'avait vu", "si le prophète avait ri", "ce qu'on mange la veille", "si l'eau devait être froide", "le nom de sa mère",
];

pub struct Culte {
    pub nom: String,
    pub dogme: u8,
    pub fondateur: Aid,
    /// Celui dont il s'est séparé. `u8::MAX` : aucun.
    pub parent: u8,
    pub ne: Date,
    pub evt: Eid,
    /// La ville sainte.
    pub saint: u16,
    /// L'ardeur des débuts, de 0 à 100.
    pub elan: i32,
    pub lieux: u32,
    /// Jusqu'à quand on ne prêchera plus.
    pub treve: Date,
}

/// Quelqu'un de mort, et ce qu'on en dit.
pub struct Legende { pub qui: Aid, pub lieu: u16, pub evt: Eid, pub etape: u8, pub quand: Date }

#[derive(Default)]
pub struct Croyances {
    pub cultes: Vec<Culte>,
    pub legendes: Vec<Legende>,
    /// La fin du monde est pour ce jour-là, ici.
    pub fin: Option<(Eid, Date, Vec<u16>)>,
    pub derniere_fin: Date,
    pub croisades: Vec<(Eid, u8)>,
}

/// Ce qu'une enfant cherchait au bord de l'eau.
pub const CHERCHAIT: [&str; 10] = ["un canard", "sa chaussure", "une bille", "son frère, qui était rentré", "à voir le fond", "un mouchoir", "rien du tout", "une grenouille", "l'anneau de sa mère", "à boire"];

impl Terre {
    pub fn culte(&self, l: usize) -> &Culte { &self.foi.cultes[self.lieux[l].culte as usize % self.foi.cultes.len()] }
    pub fn effet(&self, l: usize) -> Effet { if self.foi.cultes.is_empty() { Effet::Rien } else { DOGMES[self.culte(l).dogme as usize % DOGMES.len()].1 } }

    /// Chaque mois, après les bandes.
    pub(super) fn croyances(&mut self, mois: i32) {
        if self.foi.cultes.is_empty() {
            let e = self.lieux[0].evt;
            self.foi.cultes.push(Culte { nom: "les Pierres".into(), dogme: 14, fondateur: 0, parent: u8::MAX, ne: self.date, evt: e, saint: 0, elan: 12, lieux: 1, treve: 0 });
        }
        self.attendre_la_fin();
        self.croises();
        if mois == 4 { self.precher(); }
        if mois == 6 { self.une_enfant_se_noie(); }
        if mois == 7 { self.grandir(); }
        if mois == 10 { self.repandre(); self.schismes(); self.fin_du_monde(); }
    }

    /// Quelqu'un parle, et cent personnes l'écoutent. Le plus souvent, cela passe.
    pub(super) fn croire(&mut self, l: usize, p: Aid, cause: Eid) {
        if self.foi.cultes.len() >= 250 { return; }
        let mut d = self.cle("croire").pour(self.etoile(p));
        let voix = self.trait_de(p, Trait::Parole) + self.trait_de(p, Trait::Foi) / 2;
        if !d.pct((voix - 30).clamp(5, 90)) { return; }
        let v = self.registre.proche(p).copied().unwrap_or_default();
        let nom = match d.n(4) { 0 => format!("la Voie {}", noms::de(noms::prenom(v.prenom))), 1 => format!("ceux {}", noms::de(noms::prenom(v.prenom))), 2 => format!("la Parole {}", noms::de(noms::prenom(v.prenom))), _ => format!("les Enfants {}", noms::de(noms::prenom(v.prenom))) };
        if self.interdit(Genre::Culte, l, p) { return; }
        self.fonder_un_culte(nom, l, p, u8::MAX, 78, cause);
    }
    fn fonder_un_culte(&mut self, nom: String, l: usize, p: Aid, parent: u8, elan: i32, cause: Eid) -> u8 {
        let mut d = self.cle("dogme").pour(self.etoile(p));
        let dogme = d.n(DOGMES.len() as u32) as u8;
        let c = self.foi.cultes.len() as u8;
        let e = self.arrive(Evt::new(Genre::Culte).a(l).qui(p).n(c as i32, dogme as i32).car(cause));
        self.foi.cultes.push(Culte { nom, dogme, fondateur: p, parent, ne: self.date, evt: e, saint: l as u16, elan, lieux: 1, treve: 0 });
        self.convertir(l, c, 90);
        c
    }
    fn convertir(&mut self, l: usize, c: u8, part: i32) {
        let cle = self.cle("baptême");
        self.lieux[l].culte = c;
        for a in &mut self.lieux[l].ames { if cle.pour(a.etoile).pct(part) { a.foi = c; } }
    }

    /// De marché en marché. Un prince qui change de dieu en fait changer beaucoup.
    fn repandre(&mut self) {
        let cle = self.cle("prêcher");
        let mut n = vec![0u32; self.foi.cultes.len()];
        for l in &self.lieux { if l.vivant() { n[l.culte as usize] += 1; } }
        for (c, n) in self.foi.cultes.iter_mut().zip(&n) { c.lieux = *n; c.elan = (c.elan - (c.elan > 14) as i32 - (c.elan > 50) as i32).max(8); }
        let mut change = vec![];
        for k in 0..self.lieux.len() {
            let l = &self.lieux[k];
            if !l.vivant() || l.voisins.is_empty() { continue; }
            let mut d = cle.pour(self.cle_lieu(k));
            let m = self.voies.marche.get(k).copied().unwrap_or(NULLE_PART);
            let j = if m != NULLE_PART && d.pct(40) { m } else { d.choix(&l.voisins).0 } as usize;
            let (ici, la) = (l.culte, self.lieux[j].culte);
            if ici == la || !self.lieux[j].vivant() { continue; }
            let (a, b) = (&self.foi.cultes[ici as usize], &self.foi.cultes[la as usize]);
            let cour = self.tete_de(k).map(|t| self.lieux[self.fiefs[t].siege as usize].culte);
            let mut p = b.elan * 2 - a.elan + if cour == Some(la) { 70 } else if cour == Some(ici) { -24 } else { 0 } + (self.lieux[j].ames.len() as i32 / 400).min(30);
            // Un malheur, et l'on change de saint.
            if l.assiette < 82 { p += 20; }
            if a.parent == la || b.parent == ici { p -= 12; }
            if d.n(1000) < p.max(1) as u32 { change.push((k, la)); }
        }
        for (k, c) in change {
            self.convertir(k, c, 84);
            let Some(f) = Some(self.lieux[k].fief).filter(|&f| f != PERSONNE).map(|f| f as Fid) else { continue };
            if self.fiefs[f].siege as usize == k && self.fiefs[f].souverain() && self.fiefs[f].titre >= Titre::Duc && self.fiefs[f].seigneur != 0 {
                let e = self.foi.cultes[c as usize].evt;
                let p = 12 + self.fiefs[f].titre as i32 * 8;
                self.arrive(Evt::new(Genre::Conversion).a(k).qui(self.fiefs[f].seigneur).trone(f).n(c as i32, self.fiefs[f].gens as i32).car(e).pese(p));
                // Ses vassaux n'ont pas tous changé.
                for v in self.branches[f].clone() { let l = self.fiefs[v as Fid].siege as usize; if self.lieux[l].culte != c { self.fiefs[v as Fid].loyal = (self.fiefs[v as Fid].loyal - 10).max(0); } }
            }
        }
    }

    /// Il y a trois siècles qu'on se tait sur ce point. Un matin, quelqu'un en parle.
    fn schismes(&mut self) {
        let vivants = self.lieux.iter().filter(|l| l.vivant()).count() as u32;
        for c in 1..self.foi.cultes.len().min(240) {
            let x = &self.foi.cultes[c];
            if x.lieux < 260 || x.lieux * 100 < vivants * 22 || self.date - x.ne < 130 * 12 || x.treve > self.date { continue; }
            let mut d = self.cle("schisme").pour(self.cle_evt(x.evt));
            if !d.sur(1, 130) { continue; }
            // Un pays loin de la ville sainte, et qui n'aime pas qu'on lui dise comment prier.
            let maitre = self.tete_de(x.saint as usize);
            let Some(h) = self.souverains().filter(|&f| Some(f) != maitre && self.fiefs[f].titre >= Titre::Duc && self.lieux[self.fiefs[f].siege as usize].culte as usize == c).max_by_key(|&f| (self.fiefs[f].gens, f)) else { continue };
            let l = self.fiefs[h].siege as usize;
            let date = self.date;
            let Some(q) = self.lieux[l].ames.iter().filter(|a| matches!(a.metier, Metier::Pretre | Metier::Scribe) && a.age(date) > 28).max_by_key(|a| (a.trait_(Trait::Parole), a.id)).map(|a| a.id) else { continue };
            if self.interdit(Genre::Schisme, l, q) { continue; }
            let mot = d.n(MOTS.len() as u32) as i32;
            let siens: Vec<usize> = self.arbre(h).into_iter().flat_map(|f| self.fiefs[f].lieux.clone()).map(|l| l as usize).filter(|&k| self.lieux[k].vivant() && self.lieux[k].culte as usize == c).collect();
            let e = self.arrive(Evt::new(Genre::Schisme).a(l).vers(x.saint as usize).qui(q).trone(h).n(siens.len() as i32, mot).car(self.foi.cultes[c].evt).pese(56));
            let nom = format!("les {} {}", ["Vrais", "Anciens", "Purs", "Droits", "Fidèles"][d.n(5) as usize], self.foi.cultes[c].nom.trim_start_matches("les ").trim_start_matches("la ").trim_start_matches("ceux "));
            let n = self.foi.cultes.len() as u8;
            let dogme = self.foi.cultes[c].dogme;
            self.foi.cultes.push(Culte { nom, dogme, fondateur: q, parent: c as u8, ne: date, evt: e, saint: l as u16, elan: 62, lieux: siens.len() as u32, treve: date + 40 * 12 });
            for k in siens { self.convertir(k, n, 78); }
            self.foi.cultes[c].treve = date + 90 * 12;
            if let Some(m) = maitre { self.attiser(h, m, 130, e); let (p, q) = (self.peuple_de(h) as u16, self.peuple_de(m) as u16); self.hair(p, q, 30, e); }
            self.connaitre(l, q, e);
            return;
        }
    }

    // ---------- La croisade ----------

    /// La ville sainte est à d'autres. Un homme maigre va de foire en foire et pleure en le disant.
    fn precher(&mut self) {
        for c in 1..self.foi.cultes.len() {
            let x = &self.foi.cultes[c];
            let s = x.saint as usize;
            if x.treve > self.date || x.lieux < 200 || !self.lieux[s].vivant() { continue; }
            let Some(h) = self.tete_de(s) else { continue };
            if self.lieux[self.fiefs[h].siege as usize].culte as usize == c { continue; }
            let mut d = self.cle("croisade").pour(self.cle_evt(x.evt));
            if !d.sur(1, 34) { continue; }
            let Some(roi) = self.souverains().filter(|&f| f != h && self.lieux[self.fiefs[f].siege as usize].culte as usize == c && self.guerres_de(f) == 0 && self.fiefs[f].regence <= self.date && self.fiefs[f].seigneur != 0 && !self.armees.iter().any(|a| a.tete as Fid == f)).max_by_key(|&f| (self.fiefs[f].gens, f)) else { continue };
            let date = self.date;
            let ou = self.fiefs[roi].siege as usize;
            let Some(q) = self.lieux[ou].ames.iter().filter(|a| a.age(date) > 25 && a.rang < 2).max_by_key(|a| ((a.metier == Metier::Pretre) as i32 * 30 + a.trait_(Trait::Foi) + a.trait_(Trait::Parole), a.id)).map(|a| a.id) else { continue };
            if self.interdit(Genre::Croisade, ou, q) { continue; }
            // Des hommes, des femmes, et des garçons qui ont dit qu'ils avaient dix-sept ans.
            let cle = self.cle("croix");
            let (mut hommes, mut partis) = (vec![], BTreeMap::new());
            for l in 0..self.lieux.len() {
                if self.lieux[l].culte as usize != c || !self.lieux[l].vivant() || self.lieux[l].siege { continue; }
                let part = 58 + 30 * (self.tete_de(l) == Some(roi)) as u32;
                let mut v = vec![];
                self.lieux[l].ranger();
                self.lieux[l].ames.retain(|a| {
                    let age = a.age(date);
                    if !(15..50).contains(&age) || a.rang >= 3 || a.foi as usize != c || a.a(ATTEND) || a.metier == Metier::Captif || a.femme() && a.conjoint != 0 || cle.pour(a.etoile).n(1000) >= if a.femme() { part / 5 } else { part + a.trait_(Trait::Foi) as u32 / 2 } { return true; }
                    v.push(*a); false
                });
                if v.is_empty() { continue; }
                for a in &v { if a.conjoint != 0 { if let Some(k) = self.lieux[l].trouver(a.conjoint) { self.lieux[l].ames[k].etat |= ATTEND; } } }
                partis.insert(l as u16, v.len() as u32);
                let f = self.lieux[l].fief;
                for a in v { let arme = if a.metier == Metier::Soldat { Arme::Epee } else if a.rang >= 2 { Arme::Cheval } else if a.femme() || a.age(date) < 17 { Arme::Fourche } else if a.etoile.0 % 3 == 0 { Arme::Lance } else { Arme::Fourche }; hommes.push(Homme { ame: a, lieu: l as u16, fief: if f == PERSONNE { roi as u16 } else { f }, arme }); }
            }
            hommes.sort_unstable_by_key(|h| h.ame.id);
            let n = hommes.len();
            let e = self.arrive(Evt::new(Genre::Croisade).a(ou).vers(s).qui(q).qui(self.fiefs[roi].seigneur).trone(roi).trone(h).n(n as i32, 0).car(self.foi.cultes[c].evt).pese(40 + (n as u32 / 800).max(1).ilog2() as i32 * 6));
            self.foi.cultes[c].treve = date + 60 * 12;
            self.connaitre(ou, q, e);
            let Some(g) = (if n >= 200 { self.declarer(roi, h, But::Foi, Some(e)) } else { None }) else { self.rentrer(hommes); continue };
            let mut a = Armee::partir(g, 0, roi, hommes, partis, ou as u16, e);
            (a.errante, a.moral, a.vivres) = (true, 24, n as i64 * 6);
            // Personne ne sait vraiment où c'est, ni combien il faut d'eau.
            (a.reste, a.mal) = (30, 95);
            self.choisir_un_chef(&mut a);
            self.armees.push(a);
            self.foi.croisades.push((e, c as u8));
        }
    }
    /// Combien arrivent. Et, quand tout est fini, ceux qui rentrent.
    fn croises(&mut self) {
        for k in (0..self.foi.croisades.len()).rev() {
            let (e, _) = self.foi.croisades[k];
            let Some(a) = self.armees.iter().position(|a| a.evt == e) else { self.foi.croisades.swap_remove(k); continue };
            let g = self.armees[a].guerre as usize;
            let eux = self.guerres[g].ennemi;
            if self.evts[e as usize].n[1] == 0 && self.tete_de(self.armees[a].ou as usize) == Some(eux as Fid) { self.evts[e as usize].n[1] = self.armees[a].hommes.len() as i32; }
            if self.guerres[g].fin.is_some() || self.armees[a].hommes.len() < 40 { self.armees[a].errante = false; self.foi.croisades.swap_remove(k); }
        }
    }
    /// La ville sainte change de mains.
    pub(super) fn delivrer(&mut self, g: usize, gagne: Fid, e: Eid) {
        let evt = self.guerres[g].evt;
        let Some(c) = self.evts[evt as usize].pourquoi().find(|&x| self.evts[x as usize].genre == Genre::Croisade).and_then(|x| self.foi.cultes.iter().position(|c| c.saint == self.evts[x as usize].autre)) else { return };
        let s = self.foi.cultes[c].saint as usize;
        let f = self.lieux[s].fief;
        if f == PERSONNE { return; }
        let f = f as Fid;
        if self.fiefs[f].siege as usize != s { self.donner_un_lieu(s, gagne); } else if self.fiefs[f].tete as Fid != gagne { self.jurer(f, gagne); self.fiefs[f].loyal = 60; }
        self.convertir(s, c as u8, 60);
        self.arrive(Evt::new(Genre::VilleSainte).a(s).qui(self.fiefs[gagne].seigneur).trone(gagne).n(self.lieux[s].ames.len() as i32, c as i32).car(e).pese(46));
    }

    // ---------- Les légendes ----------

    /// Cela arrive tous les ans, quelque part. Presque toujours, on pleure, puis on n'y pense plus.
    fn une_enfant_se_noie(&mut self) {
        let mut d = self.cle("roseaux").des();
        if self.gens < 3000 || !d.sur(1, if self.foi.legendes.len() < 3 { 16 } else { 60 }) { return; }
        let v: Vec<usize> = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && self.lieux[l].port).collect();
        let Some(l) = self.au_sort(&v, &mut d) else { return };
        let date = self.date;
        let Some(q) = self.lieux[l].ames.iter().filter(|a| a.femme() && (5..15).contains(&a.age(date)) && a.rang < 2).nth(d.n(20) as usize).map(|a| a.id) else { return };
        let e = self.evts.len() as Eid;
        let age = self.lieux[l].trouver(q).map_or(0, |k| self.lieux[l].ames[k].age(date));
        self.arrive(Evt::new(Genre::Noyee).a(l).qui(q).n(age, d.n(CHERCHAIT.len() as u32) as i32));
        self.connaitre(l, q, e);
        self.retirer_les_morts(l, &[q], Fin::Noye, Some(e));
        if d.pct(42) { self.foi.legendes.push(Legende { qui: q, lieu: l as u16, evt: e, etape: 0, quand: date + d.entre(35, 95) * 12 }); }
    }
    /// Un pendu innocent, un roi qu'on n'a pas retrouvé : eux aussi, on en reparlera.
    pub(super) fn mettre_en_legende(&mut self, p: Aid, l: usize, e: Eid) { let mut d = self.cle("légende").pour(self.etoile(p)); if self.foi.legendes.len() < 9 && d.pct(7) { self.foi.legendes.push(Legende { qui: p, lieu: l as u16, evt: e, etape: 0, quand: self.date + d.entre(40, 110) * 12 }); } }

    /// À chaque fois qu'on la raconte, elle est un peu plus grande.
    fn grandir(&mut self) {
        for k in (0..self.foi.legendes.len()).rev() {
            let x = &self.foi.legendes[k];
            if x.quand > self.date { continue; }
            let (l, p, etape, avant) = (x.lieu as usize, x.qui, x.etape, x.evt);
            if !self.lieux[l].vivant() { self.foi.legendes.swap_remove(k); continue; }
            let mut d = self.cle("raconter").pour(self.etoile(p));
            // Beaucoup s'arrêtent en chemin.
            if etape == 0 && d.pct(34) || etape == 1 && d.pct(38) { self.foi.legendes.swap_remove(k); continue; }
            let depuis = (self.date - self.evts[avant as usize].date) / 12;
            let genre = match etape { 0 => Genre::Source, 1 => Genre::Sainte, _ => Genre::Deesse };
            let e = self.arrive(Evt::new(genre).a(l).qui(p).n(depuis, d.n(1000) as i32).car(avant));
            if let Some(f) = self.figures.get_mut(&p) { f.evt = e; }
            let x = &mut self.foi.legendes[k];
            (x.etape, x.evt, x.quand) = (etape + 1, e, self.date + d.entre(90, 210) * 12);
            if etape >= 2 {
                self.foi.legendes.swap_remove(k);
                if self.foi.cultes.len() < 250 { let v = self.registre.proche(p).copied().unwrap_or_default(); let nom = format!("ceux {}", if v.femme() { format!("{}-des-Eaux", noms::de(noms::prenom(v.prenom))) } else { noms::de(noms::prenom(v.prenom)) }); self.fonder_un_culte(nom, l, p, u8::MAX, 66, e); }
            }
        }
    }
    /// Un saint d'ici, qu'on peut donner à un village neuf.
    pub(super) fn un_saint(&self, l: usize) -> Option<Aid> { self.foi.legendes.iter().filter(|x| x.etape >= 2 && self.carte.distance(self.lieux[l].case as usize, self.lieux[x.lieu as usize].case as usize) < 130).map(|x| x.qui).min() }

    // ---------- La fin du monde ----------

    /// Il a fait le calcul trois fois. C'est pour mars.
    fn fin_du_monde(&mut self) {
        if self.foi.fin.is_some() || self.gens < 25_000 || self.date - self.foi.derniere_fin < 140 * 12 { return; }
        let mut d = self.cle("calcul").des();
        let mal = self.malheurs.ciel.filter(|c| c.1 > self.date).map(|c| c.0).or(self.malheurs.epidemies.first().map(|p| p.evt));
        if !d.sur(if mal.is_some() { 60 } else { 6 }, 1000) { return; }
        let date = self.date;
        let v: Vec<usize> = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && self.lieux[l].ames.len() > 600).collect();
        let Some(l) = self.au_sort(&v, &mut d) else { return };
        let Some(q) = self.lieux[l].ames.iter().filter(|a| a.age(date) > 30 && a.rang < 2).max_by_key(|a| (matches!(a.metier, Metier::Pretre | Metier::Scribe) as i32 * 30 + a.trait_(Trait::Folie) + a.trait_(Trait::Foi), a.id)).map(|a| a.id) else { return };
        let (case, cle) = (self.lieux[l].case as usize, self.cle("y croire"));
        let ceux: Vec<u16> = (0..self.lieux.len()).filter(|&k| self.lieux[k].vivant() && self.carte.distance(case, self.lieux[k].case as usize) < 190 && cle.pour(self.cle_lieu(k)).pct(62)).map(|k| k as u16).collect();
        let e = self.arrive(Evt::new(Genre::FinAnnoncee).a(l).qui(q).n(ceux.len() as i32, an(date) + 1).car(mal));
        self.connaitre(l, q, e);
        self.foi.derniere_fin = date;
        self.foi.fin = Some((e, date - date.rem_euclid(12) + 12 + 3, ceux));
    }
    /// Le lendemain, il faut se lever.
    fn attendre_la_fin(&mut self) {
        if self.foi.fin.as_ref().is_none_or(|f| f.1 > self.date) { return; }
        let (e, _, ceux) = self.foi.fin.take().unwrap();
        let l = self.evts[e as usize].lieu as usize;
        let x = self.arrive(Evt::new(Genre::Avril).a(l).qui(self.evts[e as usize].qui[0]).n(ceux.len() as i32, 0).car(e));
        // Personne n'avait semé. Beaucoup avaient donné leur vache.
        for k in ceux { let li = &mut self.lieux[k as usize]; if !li.vivant() { continue; } li.ravage = li.ravage.max(46); li.grain /= 2; li.biens = li.biens * 6 / 10; li.plaie = x; }
    }
}
