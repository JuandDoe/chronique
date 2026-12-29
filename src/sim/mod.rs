//! Les règles du monde, mois après mois.
//!
//! Repères : La boucle : `avancer()`, `mois()`, `evt()`, `dire()`.

pub(crate) mod animaux;
#[cfg(test)]
mod essais;
mod bataille;
pub(crate) mod betes;
mod departs;
mod dettes;
pub mod destins;
mod droit;
mod envie;
mod duels;
mod age;
mod buts;
mod caractere;
mod chansons;
mod chasse;
mod cartes;
mod compagnies;
mod coupable;
mod coups_bas;
pub(crate) mod commerce;
mod enfants;
mod epoques;
pub(crate) mod friches;
mod ennemis;
mod enquetes;
mod feu;
mod foires;
mod fiancailles;
pub(crate) mod fleuve;
pub(crate) mod forge;
mod foi;
mod genese;
pub(crate) mod hameau;
pub(crate) mod hiver;
mod intrigue;
mod haut_siege;
mod hors_la_loi;
mod liens;
use liens::Vecu;
mod magie;
mod malheurs;
pub(crate) mod maisons;
pub(crate) mod matiere;
mod mercenaires;
mod metiers;
mod guilde;
mod jeux;
mod mer;
mod mine;
mod murs;
pub(crate) mod masques;
pub(crate) mod peste;
pub(crate) mod pays;
mod petites_gens;
mod pouvoir;
mod precisions;
mod prix;
pub(crate) mod projets;
pub(crate) mod reliques;
mod proces;
mod renom;
mod retombees;
pub(crate) mod rescapes;
pub(crate) mod serments;
mod ruines;
pub mod sauvage;
mod affaires;
mod rixe;
mod routes;
mod siege;
mod moeurs;
mod obeissance;
pub(crate) mod nouvelles;
pub use nouvelles::public as nouvelles_publiques;
pub(crate) mod seigneurie;
mod suites;
mod tactique;
mod temps;
mod vie;
mod voisinage;

pub use bataille::{Champ, Motif};
pub use tactique::Plans;
pub use genese::creer;
#[cfg(kani)]
pub(crate) use genese::vide;

use crate::alea::{brasser, Alea};
use crate::modele::*;
pub(crate) use guilde::{DELATION, GRILLE, RECEL};
pub(crate) use hors_la_loi::AFFICHE;
pub(crate) use enfants::{Jour, BOUDE, HERITAGE};
pub(crate) use foires::PRIX;
pub(crate) use mine::FORCAT;
pub(crate) use murs::{GALERIE, POTERNE};
use std::collections::BTreeSet;

// Jetons résolus à l'export : lien Obsidian, ou texte simple.
pub(crate) fn tp(p: Pid) -> String { format!("{{p:{p}}}") }
pub(crate) fn dp(p: Pid) -> String { format!("{{dp:{p}}}") }
/// Le prénom seul, quand le nom vient d'être dit.
pub(crate) fn pp(p: Pid) -> String { format!("{{f:{p}}}") }
pub(crate) fn tl(l: Lid) -> String { format!("{{l:{l}}}") }
pub(crate) fn al(l: Lid) -> String { format!("{{al:{l}}}") }
pub(crate) fn dl(l: Lid) -> String { format!("{{dl:{l}}}") }
pub(crate) fn tm(m: Mid) -> String { format!("{{m:{m}}}") }

/// Ce qui remplit une tournure : deux personnes, un lieu, et des mots propres à la scène.
#[derive(Default)]
pub(crate) struct Scene<'a> {
    pub a: Option<Pid>,
    pub b: Option<Pid>,
    pub l: Option<Lid>,
    pub mots: &'a [(&'a str, String)],
}

impl Monde {
    /// Choisit une tournure qui n'a pas servi récemment, et la remplit.
    pub(crate) fn dire(&mut self, cle: &'static str, s: Scene) -> String {
        let mut r: Vec<(&str, String)> = vec![];
        let mut met = |k, v| r.push((k, v));
        for (p, n, m, d, dm, il, il2, e) in [(s.a, "a", "A", "da", "dA", "il", "Il", "e"), (s.b, "b", "B", "db", "dB", "ilb", "Ilb", "eb")] {
            let Some(p) = p else { continue };
            met(n, tp(p));
            met(m, pp(p));
            met(d, dp(p));
            met(dm, format!("{{df:{p}}}"));
            met(il, self.il(p).into());
            met(il2, if self.femme(p) { "Elle" } else { "Il" }.into());
            met(e, self.e(p).into());
        }
        if let (Some(a), Some(b)) = (s.a, s.b) {
            let elles = self.femme(a) && self.femme(b);
            met("ils", if elles { "elles" } else { "ils" }.into());
            met("Ils", if elles { "Elles" } else { "Ils" }.into());
            met("es", if elles { "es" } else { "s" }.into());
        }
        if let Some(l) = s.l {
            met("l", tl(l));
            met("al", al(l));
            met("Al", al(l));
            met("dl", dl(l));
        }
        for (k, v) in s.mots { met(k, v.clone()); }
        let v = crate::textes::tournures(cle);
        let connus = |t: &str| t.split('<').skip(1).all(|x| x.split_once('>').is_some_and(|(k, _)| r.iter().any(|x| x.0 == k)));
        let ok: Vec<usize> = (0..v.len()).filter(|&i| connus(v[i])).collect();
        assert!(!ok.is_empty(), "aucune tournure pour {cle}");
        // Pas de neige en juillet, ni de fleuve où il n'y en a pas. Les chansons, elles, disent ce qu'elles veulent.
        let mois = self.date.rem_euclid(12);
        let (froid, eau) = match s.l { Some(l) => (self.enneige(l), self.port(l).is_some()), None => (matches!(mois, 11 | 0 | 1), true) };
        let vrais: Vec<usize> = ok.iter().copied().filter(|&i| cle.starts_with("couplet") || !crate::textes::dementi(v[i], mois, froid, eau)).collect();
        let ok = if vrais.is_empty() { ok } else { vrais };
        let dits = self.dits.entry(cle).or_default();
        let garde = ok.len().saturating_sub(2).min(ok.len() * 2 / 3);
        let frais: Vec<usize> = ok.iter().copied().filter(|i| !dits.iter().rev().take(garde).any(|d| d == i)).collect();
        let i = *self.verbe.choix(if frais.is_empty() { &ok } else { &frais });
        dits.push(i);
        if dits.len() > 24 { dits.remove(0); }
        // Chaque morceau commence par un repère : on le remplace, on garde la suite.
        let mut morceaux = v[i].split('<');
        let mut t = morceaux.next().unwrap_or_default().to_string();
        for m in morceaux {
            let (k, suite) = m.split_once('>').unwrap();
            let mot = &r.iter().find(|x| x.0 == k).unwrap().1;
            // « qu'Arnaud », comme « d'Arnaud ».
            let p = match k { "a" | "A" => s.a, "b" | "B" => s.b, _ => None };
            if t.ends_with("que ") && p.is_some_and(|p| crate::modele::de(&self.personnes[p].prenom).starts_with("d'")) { t.truncate(t.len() - 2); t.push('\''); }
            t.push_str(mot);
            t.push_str(suite);
        }
        t
    }

    /// Une fois sur trois, le temps qu'il fait.
    pub(crate) fn ambiance(&mut self, l: Lid) -> String {
        if !self.verbe.pct(33) { return String::new(); }
        let saison = match self.date.rem_euclid(12) { 11 | 0 | 1 => "hiver", 2..=4 => "printemps", 5..=7 => "ete", _ => "automne" };
        let terrain = match self.lieux[l].terrain { Terrain::Montagne if saison == "hiver" => "Montagne", Terrain::Cote => "Cote", Terrain::Foret => "Foret", _ => saison };
        let cle = if self.verbe.pct(40) { terrain } else { saison };
        format!("{} ", self.dire(cle, Scene { l: Some(l), ..Default::default() }))
    }

    // Le hasard attaché aux gens : ce que tire quelqu'un ce mois-ci ne dépend que de lui, du mois et de la règle.
    pub(crate) fn des(&mut self, regle: &'static str, cle: u64) {
        let r = regle.bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, c| (h ^ c as u64).wrapping_mul(0x0100_0000_01B3));
        self.alea = Alea::new(brasser(brasser(brasser(self.cfg.graine ^ r) ^ self.date as u64) ^ cle));
    }
    pub(crate) fn des_de(&mut self, regle: &'static str, p: Pid) { self.des(regle, self.personnes[p].sceau); }
    /// Une affaire se reconnaît à l'événement qui l'a ouverte : où, quand, qui. Son numéro, lui, dépend de tout le pays.
    pub(crate) fn des_sur(&mut self, regle: &'static str, e: Eid) {
        let x = &self.evts[e];
        let cle = x.acteurs.first().map_or(0, |a| self.personnes[a.1].sceau) ^ brasser((x.lieu as u64) << 32 | x.date as u64);
        self.des(regle, cle);
    }

    pub fn simuler(&mut self) {
        self.avancer(self.cfg.annees * 12 - self.joues);
    }

    /// Joue `n` mois de plus. Avancer en dix fois ou d'un coup donne le même monde.
    pub fn avancer(&mut self, n: i32) {
        for _ in 0..n {
            self.date = AN_DEBUT * 12 + self.joues;
            self.mois();
            self.joues += 1;
        }
    }

    fn mois(&mut self) {
        // Chaque règle a ses propres dés : en ajouter une ne change rien à ce que tirent les autres.
        macro_rules! regle { ($f:ident) => { self.des(stringify!($f), 0); self.$f(); } }
        regle!(compter_le_temps);
        regle!(vie_des_epoques);
        regle!(vie_des_cles);
        regle!(mortalite);
        regle!(vie_de_la_peste);
        regle!(fuir_la_faim);
        regle!(vendre_pour_du_pain);
        self.regler_successions();
        regle!(naissances);
        regle!(vie_des_metiers);
        regle!(eveils);
        regle!(suivre_promesses);
        regle!(mariages);
        regle!(amours);
        regle!(vie_des_liens);
        regle!(vie_des_projets);
        regle!(vie_des_serments);
        regle!(vie_des_buts);
        if self.date.rem_euclid(12) == 3 { regle!(essaimer); }
        if self.date.rem_euclid(12) == 2 { regle!(repeupler); }
        regle!(vie_du_pays);
        regle!(vie_des_hameaux);
        regle!(vie_des_droits);
        regle!(vie_des_fiefs);
        self.regler_successions();
        regle!(vie_de_la_matiere);
        regle!(vie_des_marches);
        regle!(vie_des_petites_gens);
        regle!(vie_des_voisins);
        regle!(vie_des_bandes);
        regle!(vie_des_compagnies);
        regle!(vie_de_l_hiver);
        regle!(vie_des_betes);
        regle!(vie_des_chasseurs);
        regle!(vie_des_ruines);
        regle!(vie_des_reliques);
        regle!(vie_de_la_forge);
        regle!(vie_des_animaux);
        regle!(vie_des_geoles);
        regle!(vie_des_masques);
        regle!(vie_du_feu);
        regle!(vie_des_dettes);
        regle!(vie_de_la_foi);
        regle!(vie_des_chansons);
        regle!(vie_des_vieux);
        regle!(vie_du_fleuve);
        regle!(vie_des_ennemis);
        regle!(vie_des_mines);
        regle!(vie_des_jeux);
        regle!(vie_des_cartes);
        regle!(vie_sauvage);
        regle!(vie_de_la_mer);
        regle!(vie_de_la_guilde);
        regle!(vie_des_sieges);
        regle!(vie_des_foires);
        regle!(vie_des_enfants);
        regle!(vie_des_friches);
        regle!(vie_des_maisons);
        regle!(traquer);
        regle!(trouver_un_tresor);
        self.regler_successions();
        regle!(vie_du_tribunal);
        regle!(vie_du_tournoi);
        regle!(vie_des_secrets);
        regle!(vie_des_enquetes);
        regle!(vie_des_moeurs);
        regle!(vie_des_routes);
        regle!(vie_des_revenants);
        regle!(vie_des_retombees);
        regle!(colere_des_villages);
        regle!(intrigues);
        self.regler_successions();
        regle!(colporter);
        regle!(vie_des_mercenaires);
        self.regler_successions();
        regle!(campagnes);
        self.regler_successions();
        match self.date.rem_euclid(12) {
            0 => { regle!(meteo_annuelle); },
            1 => { regle!(donner_des_terres); },
            2 => { regle!(conseils); },
            3 => { regle!(projets_de_fiancailles); },
            4 => { regle!(caser_les_cadets); },
            5 => { regle!(grande_cour); regle!(vie_du_trone); }
            8 => { regle!(recoltes); },
            9 => { regle!(impots); },
            11 => { regle!(bilan); },
            _ => {}
        }
        self.regler_successions();
        regle!(retours_d_otages);
        regle!(extinctions);
        // Un malade meurt parfois d'autre chose, et l'on ne cherche pas un mort.
        let mut malades = std::mem::take(&mut self.malades);
        malades.retain(|m| self.vivant(m.qui));
        self.malades = malades;
        let mut passeurs = std::mem::take(&mut self.passeurs);
        passeurs.retain(|&p| self.vivant(p) && self.port(self.personnes[p].lieu).is_some());
        self.passeurs = passeurs;
        let mut tetes = std::mem::take(&mut self.tetes);
        tetes.retain(|t| self.vivant(t.qui));
        self.tetes = tetes;
        self.nettoyer_les_voiles();
        regle!(vie_des_caracteres);
        self.preciser();
    }

    pub(crate) fn evt(
        &mut self, genre: Genre, lieu: Lid, poids: i32, titre: String, texte: String,
        acteurs: &[(Role, Pid)], causes: &[Eid],
    ) -> Eid {
        let id = self.evts.len();
        let mut maisons = BTreeSet::new();
        for &(_, p) in acteurs {
            if !self.personnes[p].evts.contains(&id) {
                self.personnes[p].evts.push(id);
            }
            if let Some(m) = self.personnes[p].maison {
                maisons.insert(m);
            }
        }
        for &m in &maisons {
            self.maisons[m].evts.push(id);
        }
        self.lieux[lieu].evts.push(id);
        self.payer_de_son_temps(genre, acteurs);
        let mut c: Vec<Eid> = causes.to_vec();
        c.sort_unstable();
        c.dedup();
        self.evts.push(Evenement {
            date: self.date, genre, lieu, titre, texte, acteurs: acteurs.to_vec(), maisons,
            causes: c, poids,
        });
        id
    }

    pub(crate) fn lier_maison(&mut self, e: Eid, m: Mid) {
        if self.evts[e].maisons.insert(m) {
            self.maisons[m].evts.push(e);
        }
    }

    pub(crate) fn retenir(&mut self, p: Pid, cible: Pid, poids: i32, evt: Eid, motif: String) {
        if p == cible || !self.vivant(p) {
            return;
        }
        if self.en_vouloir_au_faux_nom(p, cible, poids, evt, &motif) { return; }
        // Un même événement ne pèse qu'une fois sur une même personne.
        let date = self.date;
        if let Some(s) = self.personnes[p].souvenirs.iter_mut()
            .find(|s| s.evt == evt && s.cible == cible)
        {
            if poids.abs() > s.poids.abs() {
                s.poids = poids;
                s.motif = motif;
            }
            return;
        }
        self.personnes[p].souvenirs.push(Souvenir { cible, poids, evt, date, herite_de: None, motif });
        if poids <= -40 { self.l_avoir_bien_cherche(cible, p, poids, evt); }
    }

    /// Celui qui a fait du mal à quelqu'un lui en veut : sans cela, il faudrait s'en vouloir à soi. Les plus honnêtes y arrivent.
    fn l_avoir_bien_cherche(&mut self, fautif: Pid, victime: Pid, poids: i32, evt: Eid) {
        if !self.vivant(fautif) || self.joue(fautif) || self.proche(fautif, victime) == 3 || !self.evts[evt].acteurs.contains(&(Role::Acteur, fautif)) { return; }
        let t = self.personnes[fautif].traits;
        let rancune = -poids * (110 - t.honneur - t.compassion / 4).max(0) / 160;
        if rancune < 5 || self.personnes[fautif].souvenirs.iter().any(|s| s.evt == evt && s.cible == victime) { return; }
        let (date, motif) = (self.date, format!("une faute qu'{} n'avouera pas", self.il(fautif)));
        self.personnes[fautif].souvenirs.push(Souvenir { cible: victime, poids: -rancune.min(38), evt, date, herite_de: None, motif });
    }

    /// Ce que b est pour a, vu par a : "son père", "sa fille"...
    pub(crate) fn lien(&self, a: Pid, b: Pid) -> Option<&'static str> {
        let f = self.femme(b);
        let (pa, pb) = (&self.personnes[a], &self.personnes[b]);
        if pa.conjoint == Some(b) || pa.unions.contains(&b) {
            return Some(if f { "sa femme" } else { "son mari" });
        }
        if pa.pere == Some(b) || pa.mere == Some(b) {
            return Some(if f { "sa mère" } else { "son père" });
        }
        if pb.pere == Some(a) || pb.mere == Some(a) {
            return Some(if f { "sa fille" } else { "son fils" });
        }
        match self.proche(a, b) {
            2 => Some(if f { "sa sœur" } else { "son frère" }),
            1 => {
                let parents_a = self.parents(a);
                if parents_a.iter().any(|&x| self.parents(x).contains(&b)) {
                    return Some(if f { "sa grand-mère" } else { "son grand-père" });
                }
                if self.parents(b).iter().any(|&x| self.parents(x).contains(&a)) {
                    return Some(if f { "sa petite-fille" } else { "son petit-fils" });
                }
                if parents_a.iter().any(|&x| self.proche(x, b) == 2) {
                    return Some(if f { "sa tante" } else { "son oncle" });
                }
                if self.parents(b).iter().any(|&x| self.proche(x, a) == 2) {
                    return Some(if f { "sa nièce" } else { "son neveu" });
                }
                Some(if f { "sa cousine" } else { "son cousin" })
            }
            _ => None,
        }
    }

    pub fn rang(&self, p: Pid) -> i32 {
        match self.personnes[p].maison {
            Some(m) if self.maisons[m].chef == Some(p) => if m == self.trone { 4 } else { 3 },
            Some(_) => 2,
            None => if self.personnes[p].metier == Metier::Chevalier { 1 } else { 0 },
        }
    }

    pub(crate) fn dernier_evt(&self, p: Pid, g: Genre) -> Option<Eid> {
        self.personnes[p].evts.iter().rev().copied().find(|&e| self.evts[e].genre == g)
    }

    pub(crate) fn demenager(&mut self, p: Pid, l: Lid) {
        self.placer(p, l);
        // Les enfants suivent.
        for c in self.personnes[p].enfants.clone() {
            if self.vivant(c) && self.age(c) < 16 {
                self.placer(c, l);
            }
        }
    }
}
