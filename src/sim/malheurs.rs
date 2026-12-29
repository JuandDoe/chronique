//! Ce que les malheurs laissent derrière eux : la faim et le chagrin qui tuent des mois plus tard, les berceaux vides, ceux qui partent, et un pays qui met des années à se remplir.
//!
//! Repères : Ce que les malheurs laissent : ce qui pèse sur quelqu'un et peut l'emporter (`Peine`, `peine_de()`), la famine en cours (`famine_ici()`), l'exode, et `monde_attendu()` : la chronique suit moins de gens quand le pays se vide.

use super::*;

/// En dessous, on n'achète plus de pain une année de famine.
const PAUVRE: i64 = 6;

/// Ce qui pèse sur quelqu'un, et finit parfois par l'emporter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Peine { Faim, Fievre, Couches, Plaie, Camp, Eau, Froid, Chagrin, Sel }
impl Peine {
    fn cle(self) -> &'static str {
        match self { Peine::Faim => "mort_faim", Peine::Fievre => "mort_rechute", Peine::Couches => "mort_couches", Peine::Plaie => "mort_plaie", Peine::Camp => "mort_camp", Peine::Eau => "mort_eau", Peine::Froid => "mort_isole", Peine::Chagrin => "mort_chagrin", Peine::Sel => "mort_sel" }
    }
    /// S'accorde par le premier mot : voir `accorder()`.
    fn cause(self) -> &'static str {
        match self {
            Peine::Faim => "épuisé par la faim", Peine::Fievre => "emporté par une rechute, après la peste", Peine::Couches => "épuisé par ses couches", Peine::Plaie => "emporté par une vieille blessure",
            Peine::Camp => "emporté par la fièvre des camps", Peine::Eau => "emporté par une eau gâtée",
            Peine::Froid => "emporté par une fièvre, la route coupée par la neige", Peine::Chagrin => "usé par le chagrin", Peine::Sel => "empoisonné par une viande mal salée",
        }
    }
}

impl Monde {
    /// La famine dont ce village souffre encore. Elle dure jusqu'à la moisson d'après.
    pub fn famine_ici(&self, l: Lid) -> Option<Eid> { self.lieux[l].malheur.filter(|&e| self.evts[e].genre == Genre::Famine && self.date - self.evts[e].date < 12) }

    /// Les gens que la chronique devrait suivre : quand le pays se vide, elle se vide aussi.
    pub(super) fn monde_attendu(&self) -> i32 {
        let (peuple, plein) = (0..self.lieux.len()).filter(|&l| self.lieux[l].hameau.is_none()).fold((0, 0), |(a, b), l| (a + self.lieux[l].peuple.min(self.plafond(l)), b + self.plafond(l)));
        (self.cfg.population as i64 * peuple / plein.max(1)) as i32
    }

    /// Combien d'enfants la terre d'ici peut encore porter, sur cent. Un hameau suit son nombre de lits. Le pays est à tous : ce que les hameaux nourrissent, les villages ne l'ont plus.
    pub(super) fn place_au_monde(&self, l: Lid) -> i32 {
        let (x, gens) = (&self.lieux[l], self.par_lieu[l].len().max(1) as i64);
        let pays = self.cfg.population as i64 * 110 / self.vivants.len().max(1) as i64;
        // Un quart de trop, et chaque berceau pèse double.
        let pays = if pays < 90 { pays * pays / 90 } else { pays }.clamp(35, 115);
        if let Some(h) = &x.hameau { return (h.lits() as i64 * pays / gens).clamp(25, 120) as i32; }
        let plein = (0..self.lieux.len()).filter(|&v| self.lieux[v].hameau.is_none()).map(|v| self.plafond(v)).sum::<i64>().max(1);
        let porte = self.cfg.population as i64 * x.peuple.min(self.plafond(l)) * pays / plein;
        (porte * 68 / 100 / gens * if x.grenier * 4 > x.peuple { 100 } else { 85 } / 100).clamp(25, 150) as i32
    }

    /// Le deuil le plus proche des deux dernières années : un conjoint ou un enfant.
    fn deuil_de(&self, p: Pid) -> Option<(Eid, Pid)> {
        let q = &self.personnes[p];
        q.unions.iter().chain(&q.enfants).filter_map(|&x| self.personnes[x].mort.filter(|&d| self.date - d < 24).and(self.personnes[x].evt_mort).map(|e| (e, x))).max()
    }

    /// Une plaie de moins de quinze ans, dont il garde la marque.
    fn vieille_plaie(&self, p: Pid) -> Option<Eid> {
        let q = &self.personnes[p];
        if !q.balafres.iter().any(|&b| b) && q.membres.iter().all(|&m| m == Moignon::Entier) { return None; }
        q.evts.iter().rev().copied().take_while(|&e| self.date - self.evts[e].date < 180).find(|&e| matches!(self.evts[e].genre, Genre::Bataille | Genre::Duel))
    }

    /// Ce qui pèse le plus lourd sur p : la peine, d'où elle vient, qui l'on pleure, et le risque d'en mourir ce mois-ci, sur dix mille.
    pub(super) fn peine_de(&self, p: Pid) -> Option<(Peine, Eid, Option<Pid>, i32)> {
        let (q, l, age) = (&self.personnes[p], self.personnes[p].lieu, self.age(p));
        let faim = self.famine_ici(l).filter(|_| q.maison.is_none()).map(|e| (Peine::Faim, e, None, if q.or() < PAUVRE { 70 } else { 28 }));
        let fievre = || self.remis.get(&p).map(|&e| (Peine::Fievre, e, None, 40));
        let couches = || q.enfants.last().filter(|&&c| self.femme(p) && self.date - self.personnes[c].naissance < 8).and_then(|&c| Some((Peine::Couches, self.personnes[c].evt_naissance?, Some(c), 26)));
        let plaie = || self.vieille_plaie(p).map(|e| (Peine::Plaie, e, None, 18));
        // Une armée laisse ses fosses, une crue ses bêtes noyées.
        let puits = || self.lieux[l].malheur.filter(|&e| q.maison.is_none() && self.date - self.evts[e].date < 10).and_then(|e| Some((match self.evts[e].genre { Genre::Bataille => Peine::Camp, Genre::Fleuve => Peine::Eau, _ => return None }, e, None, 24)));
        let froid = || self.lieux[l].neige.filter(|n| n.0 > self.date && q.maison.is_none()).map(|n| (Peine::Froid, n.1, None, 20));
        let chagrin = || self.deuil_de(p).filter(|_| age >= 12).map(|(e, x)| (Peine::Chagrin, e, Some(x), 23));
        let sel = || self.penurie(l, Denree::Sel).filter(|_| q.maison.is_none()).map(|e| (Peine::Sel, e, None, 4));
        let (quoi, e, qui, n) = faim.or_else(fievre).or_else(couches).or_else(plaie).or_else(puits).or_else(froid).or_else(chagrin).or_else(sel)?;
        // Un enfant et un corps usé y résistent moins.
        Some((quoi, e, qui, n * match age + q.usure { ..=5 => 2, 6..=45 => 1, 46..=58 => 2, _ => 3 }))
    }

    /// p meurt de ce qui pesait sur lui.
    pub(super) fn mourir_de_peine(&mut self, p: Pid, (quoi, cause, qui, _): (Peine, Eid, Option<Pid>, i32)) {
        let (l, rang) = (self.personnes[p].lieu, self.rang(p));
        if self.age(p) < 40 && self.tenter_guerison(p) { return; }
        // Des herbes n'ont jamais nourri ni consolé personne.
        if !matches!(quoi, Peine::Faim | Peine::Chagrin) && self.adulte(p) && self.soigner_par_les_herbes(p, &[cause]) { return; }
        let t = self.dire(quoi.cle(), Scene { a: Some(p), b: qui, l: Some(l), ..Default::default() });
        let mut acteurs = vec![(Role::Victime, p)];
        acteurs.extend(qui.map(|x| (Role::Evoque, x)));
        let e = self.evt(Genre::Mort, l, [4, 6, 16, 36, 44][rang as usize], format!("Mort {}", dp(p)), t, &acteurs, &[cause]);
        let cs = self.accorder(p, quoi.cause());
        self.mourir(p, cs, e);
    }

    /// Une année sans grain, ceux qui n'ont ni champ ni or s'en vont chez les voisins. Quelqu'un leur ouvre, ou non.
    pub(super) fn fuir_la_faim(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("fuir_la_faim", l as u64);
            let Some(cause) = self.famine_ici(l) else { continue };
            if self.lieux[l].hameau.is_some() || !self.alea.pct(22) { continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.adulte(p) && self.personnes[p].terres == 0 && self.personnes[p].or() < 2 * PAUVRE && self.peut_partir(p) && !self.malade(p)
                && self.personnes[p].conjoint.is_none_or(|c| self.personnes[c].lieu != l || self.peut_partir(c))).collect();
            let ou: Vec<Lid> = self.lieux[l].voisins.iter().copied().filter(|&v| self.lieux[v].hameau.is_none() && self.famine_ici(v).is_none() && self.peste_ici(v).is_none()).collect();
            let (Some(p), Some(vers)) = (self.tirer(&v), self.elire(&ou)) else { continue };
            let hote = self.par_lieu[vers].iter().copied().filter(|&q| self.disponible(q) && !self.joue(q) && self.personnes[q].traits.compassion > 60 && self.opinion(q, p) > -20).max_by_key(|&q| (self.opinion(q, p) + self.personnes[q].traits.compassion, q));
            let t = self.dire(if hote.is_some() { "faim_accueil" } else { "faim_exode" }, Scene { a: Some(p), b: hote, l: Some(vers), mots: &[("de", dl(l))] });
            let mut acteurs = vec![(Role::Acteur, p)];
            acteurs.extend(hote.map(|q| (Role::Acteur, q)));
            let e = self.evt(Genre::Fondation, vers, 12, format!("{} fuit la faim", tp(p)), t, &acteurs, &[cause]);
            let conjoint = self.personnes[p].conjoint.filter(|&c| self.personnes[c].lieu == l);
            for x in [Some(p), conjoint].into_iter().flatten() { self.arriver(x, vers, e); if let Some(q) = hote.filter(|&q| q != x) { self.retenir(x, q, 45, e, "une porte ouverte, l'année de la faim".into()); } }
            if let Some(q) = hote { self.retenir(q, p, 15, e, "l'hiver où l'on a partagé la soupe".into()); }
        }
    }

    /// Une grande peste s'éteint : on compte.
    pub(super) fn refaire_la_liste(&mut self, source: Eid, l: Lid) {
        let depuis = self.evts[source].date;
        let n = self.personnes.iter().filter(|q| q.mort.is_some_and(|d| d >= depuis) && q.cause_mort.ends_with("par la peste")).count();
        let t = self.dire("grande_peste_finie", Scene { l: Some(l), mots: &[("n", n.to_string())], ..Default::default() });
        self.evt(Genre::Peste, l, 60, "On compte les morts de la grande peste".into(), t, &[], &[source]);
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Un village affamé où p, pauvre et du commun, n'a rien qui le retienne.
    fn village_affame() -> (Monde, Pid, Lid, Eid) {
        let mut w = creer(Config { graine: 4, annees: 60, population: 500 });
        w.avancer(12 * 12);
        let p = w.vivants.iter().copied().find(|&p| w.adulte(p) && w.age(p) < 45 && w.personnes[p].conjoint.is_none() && w.peut_partir(p) && w.lieux[w.personnes[p].lieu].hameau.is_none()).unwrap();
        let l = w.personnes[p].lieu;
        for x in 0..w.lieux.len() { w.lieux[x].malheur = None; }
        let or = w.personnes[p].or();
        w.payer(Bourse::Personne(p), Bourse::Lieu(l), or);
        w.personnes[p].terres = 0;
        let e = w.evt(Genre::Famine, l, 40, "Famine".into(), String::new(), &[], &[]);
        w.lieux[l].malheur = Some(e);
        (w, p, l, e)
    }

    #[test]
    fn la_faim_pese_un_an_et_se_nomme() {
        let (mut w, p, _, e) = village_affame();
        let peine = w.peine_de(p).unwrap();
        assert_eq!((peine.0, peine.1), (Peine::Faim, e));
        w.mourir_de_peine(p, peine);
        assert_eq!(w.evts[w.personnes[p].evt_mort.unwrap()].causes, [e], "on sait de quoi il est mort");
        let (mut w, p, l, e) = village_affame();
        w.date += 12;
        assert!(w.famine_ici(l).is_none() && w.peine_de(p).is_none_or(|x| x.1 != e), "la moisson d'après y met fin");
    }

    #[test]
    fn on_fuit_la_faim_vers_un_village_qui_mange() {
        let (mut w, _, l, e) = village_affame();
        for _ in 0..60 { w.date += 1; w.evts[e].date = w.date; w.fuir_la_faim(); }
        let partis: Vec<&Evenement> = w.evts.iter().filter(|x| x.titre.ends_with("fuit la faim") && x.causes == [e]).collect();
        assert!(!partis.is_empty(), "personne n'est parti");
        for x in partis { assert!(x.lieu != l && w.personnes[x.acteurs[0].1].lieu == x.lieu); }
    }

    #[test]
    fn une_peste_ne_repasse_pas_et_le_pays_se_vide() {
        let mut w = creer(Config { graine: 4, annees: 60, population: 500 });
        w.avancer(12);
        let avant = w.monde_attendu();
        // Au milieu du pays, là où les routes partent de partout.
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.lieux[l].voisins.len(), w.par_lieu[l].len(), l)).unwrap();
        let source = w.evt(Genre::Peste, l, 92, "La grande peste".into(), String::new(), &[], &[]);
        w.atteindre(l, source, source, true);
        w.avancer(60);
        let mut passee = std::collections::BTreeMap::new();
        for (k, e) in w.evts.iter().enumerate().filter(|(_, e)| e.date >= w.evts[source].date && e.titre.starts_with("La peste gagne")) {
            let mut racine = k;
            while let Some(&c) = w.evts[racine].causes.first().filter(|&&c| w.evts[c].genre == Genre::Peste) { racine = c; }
            if racine == source { *passee.entry(e.lieu).or_insert(0) += 1; }
        }
        assert!(passee.len() > 3 && passee.values().all(|&n| n == 1), "{passee:?}");
        assert!(w.monde_attendu() < avant, "le pays s'est vidé");
        assert!(w.evts.iter().any(|e| e.titre.starts_with("On compte les morts") && e.causes == [source]));
    }
}
