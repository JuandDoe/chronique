//! Les villes : une émeute pour du pain, une charte achetée à un comte ruiné, une église que personne de ceux qui la commencent ne verra finie, et une banque qui a prêté à un roi.
//!
//! Repères : `villes()` passe en octobre. `Chantier` garde ses maîtres, l'un après l'autre ; une commune est un `Fief` sans maison (`commune`), dont on élit le maire ; une `Banque` prête l'or de sa ville, et tombe quand un roi ne paie pas.

use super::ames::*;
use super::bourses::Bourse;
use super::evts::{Eid, Evt, Genre, RIEN};
use super::fiefs::{Fid, Titre, PERSONNE};
use super::registre::Fin;
use super::savoirs::{CHANGE, VOUTE};
use super::Terre;

/// Ce qu'on bâtit quand on a trop d'or, trop peur, ou les deux.
pub const OEUVRES: [&str; 6] = ["une église plus haute que la colline", "un pont de soixante arches", "une bibliothèque", "un phare", "un canal", "un tombeau pour quelqu'un qui vit encore"];

pub struct Chantier {
    pub lieu: u16,
    pub quoi: u8,
    pub evt: Eid,
    pub vise: i32,
    pub fait: i32,
    pub maitres: Vec<Aid>,
    /// Combien d'années on n'y a pas touché.
    pub arret: i32,
    pub fini: Option<Date>,
}

pub struct Banque {
    pub lieu: u16,
    pub evt: Eid,
    /// À qui, combien il reste, depuis combien d'années il ne paie rien, et l'événement.
    pub prets: Vec<(u16, i64, i32, Eid)>,
    pub morte: Option<Date>,
}

impl Terre {
    pub(super) fn villes(&mut self) {
        self.emeutes();
        self.batir();
        self.chartes();
        self.garder_la_cle();
        self.prets();
    }

    // ---------- Le pain ----------

    /// Une femme demande le prix du pain, et le répète plus fort.
    fn emeutes(&mut self) {
        let cle = self.cle("émeute");
        for l in 0..self.lieux.len() {
            let n = self.lieux[l].ames.len();
            if n < 3500 || self.lieux[l].assiette >= 80 || self.lieux[l].siege || !self.lieux[l].vivant() { continue; }
            // Se taire : on attend, pour se lever, que d'autres soient déjà debout. Le même village, moins un voisin affamé, ne bouge pas.
            if !self.voies.de.get(l).is_some_and(|v| v.iter().any(|e| { let q = &self.lieux[e.vers as usize]; q.vivant() && q.assiette < 80 })) { continue; }
            let mut d = cle.pour(self.cle_lieu(l));
            if !d.pct((84 - self.lieux[l].assiette).min(40)) { continue; }
            let date = self.date;
            let Some(q) = self.lieux[l].ames.iter().filter(|a| a.femme() && (22..60).contains(&a.age(date)) && a.enfants > 1 && a.rang < 2).nth(d.n((n / 12) as u32) as usize).map(|a| a.id) else { continue };
            let cause = self.lieux[l].famine.filter(|&e| date - self.evts[e as usize].date < 24).or(Some(self.lieux[l].plaie).filter(|&e| e != RIEN && date - self.evts[e as usize].date < 48));
            let e = self.evts.len() as Eid;
            // Celui qui gardait le grenier avait la clé, et une bonne mine.
            let gardien = self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Marchand && a.age(date) > 25 && a.rang < 2).nth(d.n(30) as usize).map_or(0, |a| a.id);
            let k = d.entre(3, 14 + (n / 900) as i32) as usize;
            self.arrive(Evt::new(Genre::Emeute).a(l).qui(q).qui(gardien).n(0, n as i32).car(cause).pese(18 + (n as u32 / 3000).max(1).ilog2() as i32 * 7));
            let mut morts = self.faucher(l, k, &mut d, |a, t| a.age(t) > 13 && a.rang < 2, Fin::Meurtre, Some(e));
            if gardien != 0 && self.registre.vit(gardien) { self.retirer_les_morts(l, &[gardien], Fin::Meurtre, Some(e)); morts += 1; }
            self.evts[e as usize].n[0] = morts as i32;
            if let Some(f) = self.tete_de(l) { self.fiefs[f].prestige -= 6; }
            let f = self.lieux[l].fief;
            // Il y a des rues, maintenant, où le guet ne va plus.
            if f != PERSONNE { let f = f as Fid; self.fiefs[f].impot = (self.fiefs[f].impot - 3).max(3); self.lieux[l].biens = self.lieux[l].biens * 9 / 10; }
        }
    }

    // ---------- La pierre ----------

    /// Ceux qui posent la première pierre savent très bien qu'ils ne verront pas la dernière.
    fn batir(&mut self) {
        let (cle, date) = (self.cle("chantier"), self.date);
        for l in 0..self.lieux.len() {
            let n = self.lieux[l].ames.len();
            if n < 4200 || self.lieux[l].fief == PERSONNE || self.lieux[l].siege || self.chantiers.iter().any(|c| c.lieu as usize == l && (c.fini.is_none() || date - c.fini.unwrap() < 160 * 12)) { continue; }
            let mut d = cle.pour(self.cle_lieu(l));
            let f = self.lieux[l].fief as Fid;
            if !d.sur(1 + (self.fiefs[f].or > n as i64 / 8) as u32 * 2, 120) || self.fiefs[f].las > 30 { continue; }
            let c = &self.carte.cases[self.lieux[l].case as usize];
            let mut choix = vec![2u8];
            if self.ville_sait(l, VOUTE) { choix.extend([0, 0, 0, 1]); }
            if c.cote { choix.push(3); }
            if c.navigable() && !c.cote { choix.push(4); }
            if self.fiefs[f].titre >= Titre::Roi { choix.push(5); }
            let quoi = *d.choix(&choix);
            let vise = match quoi { 0 => d.entre(900, 1500), 1 => d.entre(300, 600), 2 => d.entre(150, 420), 3 => d.entre(160, 380), 4 => d.entre(420, 900), _ => d.entre(160, 420) };
            let Some(q) = self.un_maitre(l) else { continue };
            let e = self.arrive(Evt::new(Genre::Chantier).a(l).qui(q).qui(self.fiefs[f].seigneur).n(quoi as i32, vise).trone(f));
            self.connaitre(l, q, e);
            self.chantiers.push(Chantier { lieu: l as u16, quoi, evt: e, vise, fait: 0, maitres: vec![q], arret: 0, fini: None });
        }
        for k in 0..self.chantiers.len() {
            if self.chantiers[k].fini.is_some() { continue; }
            let l = self.chantiers[k].lieu as usize;
            if !self.lieux[l].vivant() { self.chantiers[k].fini = Some(date); continue; }
            let mut d = cle.pour2(self.cle_evt(self.chantiers[k].evt), 1u64);
            let f = self.lieux[l].fief;
            let guerre = f != PERSONNE && self.fiefs[self.fiefs[f as Fid].tete as Fid].las > 34;
            let plaie = self.lieux[l].plaie;
            let mal = plaie != RIEN && date - self.evts[plaie as usize].date < 36;
            // Le maître est mort. Le suivant regarde les plans, et change une fenêtre.
            let maitre = *self.chantiers[k].maitres.last().unwrap();
            if !self.registre.vit(maitre) { if let Some(q) = self.un_maitre(l) { self.chantiers[k].maitres.push(q); let e = self.chantiers[k].evt; self.connaitre(l, q, e); } }
            if guerre || mal || self.lieux[l].siege { self.chantiers[k].arret += 1; continue; }
            let macons = self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Macon).count() as i32;
            let mut or = 0;
            if f != PERSONNE { let n = self.fiefs[f as Fid].or / 30; or = self.payer(Bourse::Fief(f), Bourse::Lieu(l as u16), n); }
            self.chantiers[k].fait += (macons / 60).min(9) + 1 + (or > 0) as i32 * 2;
            // La voûte tombe un jour de messe, parce que celui qui savait est mort sans le dire.
            let quoi = self.chantiers[k].quoi;
            if quoi == 0 && self.chantiers[k].fait * 2 > self.chantiers[k].vise && d.sur(if self.ville_sait(l, VOUTE) { 1 } else { 9 }, 900) {
                let e = self.evts.len() as Eid;
                let n = d.entre(20, 190) as usize;
                let morts = self.faucher(l, n, &mut d, |a, t| a.age(t) > 4 && a.rang < 3, Fin::Accident, Some(e));
                self.arrive(Evt::new(Genre::VouteTombee).a(l).qui(*self.chantiers[k].maitres.last().unwrap()).n(morts as i32, self.chantiers[k].maitres.len() as i32).car(self.chantiers[k].evt));
                self.chantiers[k].fait = self.chantiers[k].fait * 6 / 10;
                continue;
            }
            if self.chantiers[k].fait < self.chantiers[k].vise { continue; }
            let c = &mut self.chantiers[k];
            c.fini = Some(date);
            let (evt, premier, dernier) = (c.evt, c.maitres[0], *c.maitres.last().unwrap());
            let ans = (date - self.evts[evt as usize].date) / 12;
            self.arrive(Evt::new(Genre::ChantierFini).a(l).qui(dernier).qui(premier).n(quoi as i32, ans).car(evt).pese(20 + ans / 5));
            self.lieux[l].murs += (quoi == 0) as i32 * 4;
            if f != PERSONNE { let x = &mut self.fiefs[f as Fid]; x.prestige = (x.prestige + 18).min(100); x.batis += 1; }
            if quoi == 0 { let c = self.lieux[l].culte as usize; self.foi.cultes[c].elan = (self.foi.cultes[c].elan + 9).min(90); }
            if quoi == 2 { self.lieux[l].livres = true; }
        }
    }
    fn un_maitre(&self, l: usize) -> Option<Aid> { let d = self.date; self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Macon && (26..56).contains(&a.age(d)) && a.rang < 2).max_by_key(|a| (a.trait_(Trait::Ruse) + a.trait_(Trait::Ambition) / 2, a.id)).map(|a| a.id) }

    // ---------- La ville sans roi ----------

    /// Un comte ruiné, une ville riche, une table. À la fin de la nuit, il signe.
    fn chartes(&mut self) {
        let cle = self.cle("charte");
        // Un rêve se prend chez un voisin qui a réussi : la liste des villes libres qui prospèrent se lit une fois l'an, pas à chaque ville.
        let libres: Vec<usize> = self.fiefs.iter().filter(|x| x.vit() && x.commune && self.lieux[x.siege as usize].ames.len() >= 2000).map(|x| self.lieux[x.siege as usize].case as usize).collect();
        for l in 0..self.lieux.len() {
            let n = self.lieux[l].ames.len();
            let f = self.lieux[l].fief;
            if n < 4200 || f == PERSONNE || self.lieux[l].siege || !self.lieux[l].vivant() { continue; }
            let f = f as Fid;
            if self.fiefs[f].commune || self.fiefs[f].seigneur == 0 || self.fiefs[f].lieux.len() < 2 { continue; }
            let t = self.fiefs[f].tete as Fid;
            let mut d = cle.pour(self.cle_lieu(l));
            // Il lui faut de l'or tout de suite, et elle en a.
            let or = self.lieux[l].or * 6 / 10;
            if or < n as i64 / 14 || or < self.fiefs[f].or || self.fiefs[t].las < 16 { continue; }
            let case = self.lieux[l].case as usize;
            let exemple = libres.iter().any(|&c| self.carte.distance(case, c) < 180);
            if !d.pct(if exemple { 7 } else { 2 }) { continue; }
            let date = self.date;
            let Some(maire) = self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Marchand && (30..66).contains(&a.age(date)) && a.rang < 2 && !a.a(ATTEND)).max_by_key(|a| (a.trait_(Trait::Parole) + a.trait_(Trait::Ruse), a.id)).copied() else { continue };
            let lui = self.fiefs[f].seigneur;
            self.payer(Bourse::Lieu(l as u16), Bourse::Fief(f as u16), or);
            let e = self.arrive(Evt::new(Genre::Charte).a(l).qui(maire.id).qui(lui).trone(f).n(or.min(1 << 30) as i32, n as i32).car(self.fiefs[t].evt).pese(26 + (n as u32 / 4000).max(1).ilog2() as i32 * 7));
            // Il s'en va avec ses coffres. On lui tient la porte.
            if self.fiefs[f].siege as usize == l {
                let Some(&neuf) = self.fiefs[f].lieux.iter().filter(|&&x| x as usize != l && self.lieux[x as usize].vivant() && !self.lieux[x as usize].siege).max_by_key(|&&x| (self.lieux[x as usize].ames.len(), x)) else { continue };
                self.fiefs[f].siege = neuf;
                let siens: Vec<Aid> = self.lieux[l].ames.iter().filter(|a| a.rang >= 2).map(|a| a.id).collect();
                for p in siens { self.deplacer(l, neuf as usize, p, true); }
            }
            self.fiefs[f].lieux.retain(|&x| x as usize != l);
            self.lieux[l].fief = PERSONNE;
            let Some(k) = self.lieux[l].trouver(maire.id) else { continue };
            let maire = self.lieux[l].ames[k];
            let g = self.fonder_un_fief(l, maire, PERSONNE, None, e);
            self.devenir_commune(g);
        }
    }
    /// Une ville libre trop grande, un maire trop aimé : il oublie de s'en aller.
    fn garder_la_cle(&mut self) {
        let (cle, date) = (self.cle("prince"), self.date);
        for f in 0..self.fiefs.len() {
            let x = &self.fiefs[f];
            if !x.vit() || !x.commune || x.seigneur == 0 || x.villages < 6 || date - x.depuis < 6 * 12 { continue; }
            let (p, l) = (x.seigneur, x.siege as usize);
            let envie = self.trait_de(p, Trait::Ambition) - 62 + (x.villages as i32 / 12).min(12);
            if envie < 1 || !cle.pour(self.cle_fief(f)).sur(envie as u32, 420) { continue; }
            let e = self.arrive(Evt::new(Genre::Prince).a(l).qui(p).trone(f).n(self.fiefs[f].gens as i32, 0).car(self.fiefs[f].evt).pese(20 + (self.fiefs[f].gens / 6000).max(1).ilog2() as i32 * 7));
            self.fiefs[f].commune = false;
            self.fiefs[f].evt = e;
        }
    }
    pub(super) fn devenir_commune(&mut self, g: Fid) { let l = self.fiefs[g].siege as usize; self.fiefs[g].commune = true; self.fiefs[g].impot = 6; self.lieux[l].murs = (self.lieux[l].murs + 12).min(96); }
    /// On vote avec des fèves. Il y a toujours quelques fèves de trop.
    pub(super) fn elire(&mut self, f: Fid, mort: Aid, evt: Eid) -> bool {
        let (l, date) = (self.fiefs[f].siege as usize, self.date);
        let Some(q) = self.lieux[l].ames.iter().filter(|a| matches!(a.metier, Metier::Marchand | Metier::Artisan | Metier::Scribe) && (30..68).contains(&a.age(date)) && a.rang < 2 && !a.a(ATTEND) && self.regne(a.id).is_none()).max_by_key(|a| (a.trait_(Trait::Parole) + a.trait_(Trait::Ambition) / 2, a.id)).copied() else { return false };
        let e = self.arrive(Evt::new(Genre::Maire).a(l).qui(q.id).qui(mort).trone(f).car(evt));
        self.fiefs[f].evt = e;
        self.investir(f, q, e);
        self.fiefs[f].commune = true;
        true
    }

    // ---------- L'or des autres ----------

    /// Un roi emprunte à quatre cents familles. Il signe sans lire.
    fn prets(&mut self) {
        let (cle, date) = (self.cle("banque"), self.date);
        for l in 0..self.lieux.len() {
            let n = self.lieux[l].ames.len();
            if n < 5200 || !self.ville_sait(l, CHANGE) || self.lieux[l].or < n as i64 / 9 || self.banques.iter().any(|b| b.lieu as usize == l && b.morte.is_none_or(|m| date - m < 60 * 12)) { continue; }
            let mut d = cle.pour(self.cle_lieu(l));
            if !d.pct(3 + self.fiefs.get(self.lieux[l].fief as usize).is_some_and(|f| f.commune) as i32 * 9) { continue; }
            let Some(q) = self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Marchand && (28..64).contains(&a.age(date)) && a.rang < 2).max_by_key(|a| (a.trait_(Trait::Ruse) + a.trait_(Trait::Ambition), a.id)).map(|a| a.id) else { continue };
            let e = self.arrive(Evt::new(Genre::Banque).a(l).qui(q).n(n as i32, 0).car(self.savoirs.trouves.get(CHANGE).copied().flatten().map(|x| x.0)));
            self.connaitre(l, q, e);
            self.banques.push(Banque { lieu: l as u16, evt: e, prets: vec![], morte: None });
        }
        for k in 0..self.banques.len() {
            if self.banques[k].morte.is_some() { continue; }
            let l = self.banques[k].lieu as usize;
            let mut d = cle.pour2(self.cle_evt(self.banques[k].evt), 1u64);
            if !self.lieux[l].vivant() { self.banques[k].morte = Some(date); continue; }
            // Les intérêts, une fois l'an.
            let mut ruine = None;
            for i in 0..self.banques[k].prets.len() {
                let (f, reste, retard, _) = self.banques[k].prets[i];
                let vit = self.fiefs[f as Fid].vit();
                let honnete = vit && (self.fiefs[f as Fid].seigneur == 0 || self.trait_de(self.fiefs[f as Fid].seigneur, Trait::Parole) > 26);
                let paye = if honnete { self.payer(Bourse::Fief(f), Bourse::Lieu(l as u16), reste / 7 + 1) } else { 0 };
                let p = &mut self.banques[k].prets[i];
                if paye * 9 > reste { p.1 -= paye * 7 / 10; p.2 = 0; } else { p.2 += 1; }
                if retard >= 3 { ruine = Some(i); }
            }
            self.banques[k].prets.retain(|p| p.1 > 5 || p.2 > 3);
            if let Some(i) = ruine.filter(|&i| i < self.banques[k].prets.len()) {
                let (f, reste, _, evt) = self.banques[k].prets[i];
                let gros = reste > 1500 && reste * 3 > self.lieux[l].or;
                self.banques[k].prets.swap_remove(i);
                if !gros { continue; }
                // Un matin, il y a une queue devant une porte. À midi, elle fait le tour de la ville.
                let n = self.lieux[l].ames.len();
                let e = self.arrive(Evt::new(Genre::Banqueroute).a(l).qui(self.fiefs[f as Fid].seigneur).trone(f as Fid).n(reste.min(1 << 30) as i32, (n / 30) as i32).car(evt).car(self.banques[k].evt).pese(30 + (n as u32 / 4000).max(1).ilog2() as i32 * 7));
                self.banques[k].morte = Some(date);
                let li = &mut self.lieux[l];
                (li.biens, li.plaie) = (li.biens / 4, e);
                for a in &mut li.ames { if matches!(a.metier, Metier::Marchand | Metier::Artisan) && d.pct(24) { a.metier = Metier::Mendiant; } }
                self.fiefs[f as Fid].prestige -= 24;
                self.fuir_le_pays(l, 6, &mut d);
                continue;
            }
            // Qui a besoin d'or ce matin ?
            let ici = self.lieux[l].case as usize;
            let dispo = self.lieux[l].or * 3 / 10;
            if self.banques[k].prets.len() > 3 || dispo < 40 { continue; }
            let client = self.souverains().filter(|&f| self.guerres_de(f) > 0 && !self.fiefs[f].commune && self.fiefs[f].gens > 9000 && self.fiefs[f].or < dispo && !self.banques[k].prets.iter().any(|p| p.0 as Fid == f)).map(|f| (self.carte.distance(ici, self.lieux[self.fiefs[f].siege as usize].case as usize) - (self.fiefs[f].gens / 2500) as i32, f)).filter(|x| x.0 < 520).min();
            if let Some((_, f)) = client.filter(|_| d.pct(40)) {
                self.payer(Bourse::Lieu(l as u16), Bourse::Fief(f as u16), dispo);
                let e = self.arrive(Evt::new(Genre::Pret).a(l).qui(self.fiefs[f].seigneur).trone(f).n(dispo.min(1 << 30) as i32, 0).car(self.banques[k].evt).car(self.fiefs[f].evt));
                self.banques[k].prets.push((f as u16, dispo, 0, e));
            }
        }
    }
}
