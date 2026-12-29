//! Un pays qui change : les bois reculent, les ronces reviennent, un hameau devient un bourg, un village s'entoure de pierre. Rien n'est décidé d'avance : chaque trait nouveau a une raison, et ce qui a été gagné peut se perdre.
//!
//! Repères : Ce qui change pour de bon (`Visage`, `Travaux`) : champs défrichés, ronces, bourgs, murs (`emmure()`), ponts, bois restants (`bois()`). `Plan::agrandir()` ajoute à la fin, dans l'ordre des années : rien de ce qui était là ne bouge.

use super::*;


/// Ce qu'un champ de plus, ou de moins, change à la terre.
const CHAMP: i32 = 3;
/// Une enceinte se bâtit en tant de morceaux, un par an.
pub(crate) const PANS: i32 = 4;
/// Ce que coûte un pan de mur.
const PIERRE: i64 = 14;
/// Un raid ou un siège qu'on n'a pas oublié.
const MEMOIRE: i32 = 180;

/// Ce qu'on peut faire d'un lieu, quand on en décide.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Travaux { Defricher, Arracher, Murer, Ponter }

impl Travaux {
    pub const TOUS: [Travaux; 4] = [Travaux::Defricher, Travaux::Arracher, Travaux::Murer, Travaux::Ponter];
    pub(crate) fn prix(self) -> i64 { match self { Travaux::Defricher => 15, Travaux::Arracher => 8, Travaux::Murer => 40, Travaux::Ponter => 50 } }
}

impl Monde {
    /// Ce qu'un village peut encore arracher aux arbres. La montagne et la côte ne se labourent pas loin.
    fn a_defricher(&self, l: Lid) -> usize { match self.lieux[l].terrain { Terrain::Foret => 5, Terrain::Vallee => 4, Terrain::Plaine => 3, _ => 2 } }
    /// Combien de gens cette terre peut nourrir.
    pub fn plafond(&self, l: Lid) -> i64 { self.lieux[l].fertilite_base as i64 * if self.lieux[l].visage.bourg.is_some() { 19 } else { 17 } }
    /// Ce qui reste des bois autour d'un lieu, sur cent.
    pub fn bois(&self, l: Lid) -> i32 { let v = &self.lieux[l].visage; (100 - 17 * v.defriches.len() as i32 + 10 * v.ronces.len() as i32).clamp(10, 100) }
    /// L'enceinte est-elle fermée ? Rend l'événement qui l'a finie.
    pub fn emmure(&self, l: Lid) -> Option<Eid> { self.lieux[l].visage.murs.filter(|m| m.pans == PANS).map(|m| m.evt) }
    /// Le fleuve en crue a-t-il emporté les planches ? Un pont de pierre tient.
    pub(crate) fn planches_parties(&self, l: Lid) -> Option<Eid> { self.crue_ici(l).filter(|_| self.lieux[l].visage.pont.is_none()) }

    pub(super) fn vie_du_pays(&mut self) {
        let mois = self.date.rem_euclid(12);
        for l in 0..self.lieux.len() {
            if self.par_lieu[l].is_empty() { continue; }
            match mois {
                // L'hiver, on abat et on arrache : la terre est nue et les bras sont libres.
                1 => self.travailler_la_terre(l),
                4 => self.monter_les_murs(l),
                9 => { self.tenir_son_rang_de_bourg(l); self.jeter_un_pont(l); }
                _ => {}
            }
        }
    }

    /// Un raid, un siège, un pillage : ce qui fait qu'on veut des murs.
    fn mauvais_souvenir(&self, l: Lid) -> Option<Eid> {
        self.lieux[l].evts.iter().rev().take_while(|&&e| self.date - self.evts[e].date < MEMOIRE).copied()
            .find(|&e| matches!(self.evts[e].genre, Genre::Mer | Genre::Siege | Genre::Mercenaire | Genre::Bataille) && self.evts[e].poids >= 24)
    }
    fn malheur_recent(&self, l: Lid, ans: i32) -> Option<Eid> { self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < ans * 12) }

    // ---------- Les champs, les bois, les ronces ----------

    fn travailler_la_terre(&mut self, l: Lid) {
        if self.lieux[l].hameau.is_some() || self.peste_ici(l).is_some() { return; }
        let (peuple, plafond, v) = (self.lieux[l].peuple, self.plafond(l), self.lieux[l].visage.clone());
        if peuple * 100 < plafond * 80 {
            // Plus assez de bras. Le champ le plus loin s'en va le premier.
            if v.ronces.len() < 2 + v.defriches.len() && self.alea.pct(22) { self.rendre_aux_ronces(l); }
        } else if !v.ronces.is_empty() {
            if peuple * 100 > plafond * 92 && self.alea.pct(20) { let p = self.meneur_de_champs(l); self.arracher_les_ronces(l, p); }
        } else if peuple * 100 > plafond * 97 && v.defriches.len() < self.a_defricher(l) && self.alea.pct(if self.malheur_recent(l, 5).is_some() { 6 } else { 2 }) {
            let p = self.meneur_de_champs(l);
            self.defricher(l, p);
        }
    }
    /// Celui que les autres suivent, une hache sur l'épaule.
    fn meneur_de_champs(&self, l: Lid) -> Option<Pid> {
        self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.adulte(p) && !self.joue(p) && self.age(p) < 60 && self.personnes[p].metier == Metier::Paysan).max_by_key(|&p| (self.personnes[p].traits.ambition + self.personnes[p].traits.courage, p))
    }
    fn gagner(&mut self, l: Lid, n: i32) {
        let x = &mut self.lieux[l];
        x.fertilite_base = (x.fertilite_base + n).max(20);
        x.fertilite = x.fertilite.min(x.fertilite_base);
        let n = self.gibier_plein(l);
        self.lieux[l].gibier = self.lieux[l].gibier.min(n);
    }
    fn defricher(&mut self, l: Lid, p: Option<Pid>) -> Eid {
        let dernier = self.lieux[l].visage.defriches.len() + 1 == self.a_defricher(l) && self.lieux[l].terrain == Terrain::Foret;
        let cause = self.malheur_recent(l, 5);
        let t = self.dire(if dernier { "defriche_dernier" } else if p.is_some() { "defriche" } else { "defriche_seul" }, Scene { a: p, l: Some(l), ..Default::default() });
        let e = self.marquer_le_pays(l, p, if dernier { 26 } else { 14 }, format!("Un champ de plus {}", al(l)), t, cause);
        self.lieux[l].visage.defriches.push(e);
        self.gagner(l, CHAMP);
        e
    }
    fn rendre_aux_ronces(&mut self, l: Lid) -> Eid {
        let cause = self.malheur_recent(l, 15);
        let t = self.dire("ronces", Scene { l: Some(l), ..Default::default() });
        let e = self.marquer_le_pays(l, None, 14, format!("Les ronces reprennent un champ {}", al(l)), t, cause);
        self.lieux[l].visage.ronces.push(e);
        self.gagner(l, -CHAMP);
        e
    }
    fn arracher_les_ronces(&mut self, l: Lid, p: Option<Pid>) -> Eid {
        let cause = self.lieux[l].visage.ronces.pop();
        let t = self.dire(if p.is_some() { "ronces_arrachees" } else { "ronces_arrachees_seul" }, Scene { a: p, l: Some(l), ..Default::default() });
        let e = self.marquer_le_pays(l, p, 12, format!("On reprend un champ aux ronces {}", al(l)), t, cause);
        self.gagner(l, CHAMP);
        e
    }
    fn marquer_le_pays(&mut self, l: Lid, p: Option<Pid>, poids: i32, titre: String, texte: String, cause: Option<Eid>) -> Eid {
        let e = self.evt(Genre::Pays, l, poids, titre, texte, &p.map(|p| (Role::Acteur, p)).into_iter().collect::<Vec<_>>(), &cause.into_iter().collect::<Vec<_>>());
        let m = self.lieux[l].proprietaire;
        self.lier_maison(e, m);
        e
    }

    // ---------- Les bourgs ----------

    fn tenir_son_rang_de_bourg(&mut self, l: Lid) {
        let (peuple, plafond) = (self.lieux[l].peuple, self.plafond(l));
        let v = &self.lieux[l].visage;
        let gens = self.par_lieu[l].len();
        if v.bourg.is_some() {
            if if self.lieux[l].hameau.is_some() { gens < 6 } else { peuple * 100 < plafond * 50 } { return self.fermer_le_marche(l); }
            // Le jour du marché : ceux d'à côté y laissent leurs pièces.
            for v in self.lieux[l].voisins.clone() { if self.route_coupee(l, v).is_none() { self.payer(Bourse::Lieu(v), Bourse::Lieu(l), 3); } }
            return;
        }
        let pret = match &self.lieux[l].hameau {
            Some(h) => h.desert.is_none() && gens >= 13 && h.batis.len() >= 9 && h.compte(Edifice::Taverne) > 0,
            None => peuple * 100 > plafond * 85 && (v.defriches.len() >= 2 || self.lieux[l].ouvrages.contains(&projets::HALLE)) && v.ronces.is_empty(),
        };
        // Un marché en tue un autre : il en faut un par journée de marche.
        if !pret || self.lieux[l].voisins.iter().any(|&v| self.lieux[v].visage.bourg.is_some() || self.lieux[self.etape(l, v)].visage.bourg.is_some()) || !self.alea.pct(self.au_temps(Air::Or, 26, 9)) { return; }
        let cause = match &self.lieux[l].hameau { Some(h) => Some(h.fondation), None => v.defriches.last().copied() };
        let maitre = self.lieux[l].maitre().filter(|&p| self.vivant(p));
        let t = self.dire(if self.lieux[l].hameau.is_some() { "bourg_hameau" } else { "bourg" }, Scene { l: Some(l), ..Default::default() });
        let e = self.marquer_le_pays(l, None, 34, format!("{} devient un bourg", tl(l)), t, cause);
        self.lieux[l].visage.bourg = Some(e);
        if let Some(p) = maitre { self.reputer(p, Renom::Juste, 25, e); }
    }
    fn fermer_le_marche(&mut self, l: Lid) {
        let cause = self.malheur_recent(l, 15).or(self.lieux[l].visage.bourg);
        let t = self.dire("bourg_perdu", Scene { l: Some(l), ..Default::default() });
        self.marquer_le_pays(l, None, 30, format!("Le marché {} ferme", dl(l)), t, cause);
        self.lieux[l].visage.bourg = None;
    }

    // ---------- La pierre ----------

    fn monter_les_murs(&mut self, l: Lid) {
        let Some(m) = self.lieux[l].visage.murs else {
            // On ne met pas de murs autour de rien, ni sans raison.
            let hameau = self.lieux[l].hameau.is_some();
            let bourg = self.lieux[l].visage.bourg.is_some();
            if hameau && !bourg || self.lieux[l].or() < PIERRE * 2 { return; }
            let peur = self.mauvais_souvenir(l);
            if self.alea.pct(match (peur.is_some(), bourg) { (true, true) => 12, (true, false) => 1, (false, true) => 3, _ => 0 }) { self.commencer_les_murs(l, None, peur); }
            return;
        };
        if m.pans == PANS {
            // Un village vide ne garde pas ses murs : les pierres sont bonnes à prendre.
            if self.lieux[l].hameau.is_none() && self.lieux[l].peuple * 100 < self.plafond(l) * 45 && self.alea.pct(25) {
                let t = self.dire("murs_tombes", Scene { l: Some(l), ..Default::default() });
                let cause = self.malheur_recent(l, 20).unwrap_or(m.evt);
                let evt = self.marquer_le_pays(l, None, 24, format!("Les murs {} s'ouvrent", dl(l)), t, Some(cause));
                self.lieux[l].visage.murs = Some(Murs { evt, pans: PANS - 1 });
            }
            return;
        }
        if self.siege_devant(l).is_some() || self.a_faim(l) || self.lieux[l].or() < PIERRE { return; }
        self.payer_les_macons(l, PIERRE);
        let pans = m.pans + 1;
        let mut evt = m.evt;
        if pans == PANS {
            let t = self.dire("murs_finis", Scene { l: Some(l), ..Default::default() });
            evt = self.marquer_le_pays(l, None, 32, format!("{} ferme ses murs", tl(l)), t, Some(m.evt));
        }
        self.lieux[l].visage.murs = Some(Murs { evt, pans });
    }
    /// L'argent de la pierre reste au pays : il va à ceux qui la taillent.
    fn payer_les_macons(&mut self, l: Lid, n: i64) {
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.adulte(p) && !self.joue(p) && matches!(self.personnes[p].metier, Metier::Artisan | Metier::Paysan)).take(4).collect();
        for &p in &v { self.payer(Bourse::Lieu(l), Bourse::Personne(p), n / v.len() as i64); }
    }
    fn commencer_les_murs(&mut self, l: Lid, p: Option<Pid>, cause: Option<Eid>) -> Eid {
        let t = self.dire(if cause.is_some() { "murs_peur" } else { "murs" }, Scene { a: p, l: Some(l), ..Default::default() });
        let evt = self.marquer_le_pays(l, p, 22, format!("{} commence ses murs", tl(l)), t, cause);
        self.lieux[l].visage.murs = Some(Murs { evt, pans: 1 });
        evt
    }

    /// Après une crue, certains ne veulent plus de planches.
    fn jeter_un_pont(&mut self, l: Lid) {
        if self.port(l).is_none() || self.lieux[l].visage.pont.is_some() || self.lieux[l].or() < Travaux::Ponter.prix() { return; }
        let crue = self.lieux[l].evts.iter().rev().take_while(|&&e| self.date - self.evts[e].date < 72).copied().find(|&e| self.evts[e].genre == Genre::Fleuve && self.evts[e].poids >= 20);
        if crue.is_some() && self.alea.pct(12) { self.payer_les_macons(l, Travaux::Ponter.prix()); self.finir_le_pont(l, None, crue); }
    }
    pub(super) fn finir_le_pont(&mut self, l: Lid, p: Option<Pid>, cause: Option<Eid>) -> Eid {
        let t = self.dire("pont_de_pierre", Scene { l: Some(l), ..Default::default() });
        let e = self.marquer_le_pays(l, p, 30, format!("Un pont de pierre {}", al(l)), t, cause);
        self.poser_un_pont(l, e);
        e
    }
    pub(super) fn poser_un_pont(&mut self, l: Lid, e: Eid) {
        self.lieux[l].visage.pont = Some(e);
        if !self.lieux[l].ouvrages.contains(&projets::PONT) { self.lieux[l].ouvrages.push(projets::PONT); }
    }

    // ---------- Quand quelqu'un en décide ----------

    pub(crate) fn peut_travailler(&self, l: Lid, t: Travaux) -> bool {
        let (x, village) = (&self.lieux[l], self.lieux[l].hameau.is_none());
        match t {
            Travaux::Defricher => village && x.visage.ronces.is_empty() && x.visage.defriches.len() < self.a_defricher(l),
            Travaux::Arracher => village && !x.visage.ronces.is_empty(),
            Travaux::Murer => x.visage.murs.is_none() && (village || x.visage.bourg.is_some()),
            Travaux::Ponter => x.visage.pont.is_none() && self.port(l).is_some(),
        }
    }
    /// p a payé le lieu pour changer le pays : ceux d'ici s'y mettent.
    pub(crate) fn ordonner_des_travaux(&mut self, p: Pid, l: Lid, t: Travaux) -> Eid {
        self.payer_les_macons(l, t.prix() / 2);
        match t {
            Travaux::Defricher => self.defricher(l, Some(p)),
            Travaux::Arracher => self.arracher_les_ronces(l, Some(p)),
            Travaux::Murer => { let c = self.mauvais_souvenir(l); self.commencer_les_murs(l, Some(p), c) }
            Travaux::Ponter => self.finir_le_pont(l, Some(p), None),
        }
    }
    /// Ce qui a changé ici depuis cette date, pour qui revient.
    pub fn change_depuis(&self, l: Lid, d: Date) -> Vec<Eid> { self.lieux[l].evts.iter().copied().filter(|&e| self.evts[e].genre == Genre::Pays && self.evts[e].date > d).collect() }
}
