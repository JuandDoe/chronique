//! Le temps se compte comme l'or : une année fait douze mois pour tout le monde, et tout ce qu'on entreprend se prend dessus. Qui assiège ne moissonne pas, qui part laisse les clés à quelqu'un, et ce quelqu'un ne les rend pas toujours.
//!
//! Repères : `Personne::pris` est ce qu'on doit encore de jours, `Personne::dehors` jusqu'à quand on est loin. `cout()` dit ce que vaut chaque chose, `evt()` la fait payer à ceux qui agissent : rien n'est gratuit. `a_le_temps()` s'interroge avant d'entreprendre ; `bras_de_la_moisson()` compte ceux qui restent ; `vie_des_cles()` les maisons dont le chef est parti.

use super::*;

/// Au-delà, on finit d'abord ce qu'on a commencé.
const TROP: i32 = 45;
/// On ne s'engage jamais pour plus d'un an.
const AN: i32 = 360;
/// Un complot, une vengeance : des mois à attendre la bonne heure.
pub(super) const INTRIGUE: i32 = 300;
/// Ce que prend un long projet, rien que pour le mettre en route.
pub(super) const PROJET: i32 = 110;
/// Une route aller et retour chez le voisin.
pub(super) const ROUTE: i32 = 6;

impl Genre {
    /// Les jours que prend une chose à celui qui la fait.
    fn cout(self) -> i32 {
        match self {
            Genre::Meurtre | Genre::Complot | Genre::Chantage => 30,
            Genre::Guerre | Genre::Siege => 25,
            Genre::Enquete | Genre::Fondation => 15,
            Genre::Projet | Genre::Duel | Genre::Cour | Genre::Naissance => 8,
            Genre::Proces | Genre::Foi | Genre::Mariage | Genre::Fiancailles => 5,
            _ => 2,
        }
    }
}

impl Monde {
    /// Les jours que laissent à p son métier et ses charges, dans un mois ordinaire.
    pub(super) fn loisir(&self, p: Pid) -> i32 {
        let q = &self.personnes[p];
        if let Some(m) = q.maison {
            // Chaque village demande qu'on y passe.
            return if self.decideur(m) == Some(p) { (24 - 2 * self.villages_de(m).len() as i32).max(4) } else { 20 };
        }
        // L'été, la terre prend tout.
        match q.metier { Metier::Paysan => if (6..=8).contains(&self.date.rem_euclid(12)) { 5 } else { 13 }, Metier::Artisan => 11, Metier::Chevalier => 17, _ => 14 }
    }
    pub(super) fn compter_le_temps(&mut self) {
        for p in self.vivants.clone() { if self.personnes[p].pris > 0 { let n = self.loisir(p); self.personnes[p].pris = (self.personnes[p].pris - n).max(0); } }
    }
    pub(super) fn prendre(&mut self, p: Pid, jours: i32) { if !self.joue(p) { let q = &mut self.personnes[p]; q.pris = (q.pris + jours).min(AN); } }
    pub(super) fn payer_de_son_temps(&mut self, g: Genre, acteurs: &[(Role, Pid)]) { for &(r, p) in acteurs { if r == Role::Acteur { self.prendre(p, g.cout()); } } }
    /// Peut-on encore lui demander quelque chose ? Le joueur, lui, compte ses heures dans la bulle.
    pub(super) fn a_le_temps(&self, p: Pid) -> bool { self.joue(p) || self.personnes[p].pris < TROP && !self.au_loin(p) }
    pub(super) fn au_loin(&self, p: Pid) -> bool { self.personnes[p].dehors > self.date }

    /// La part du blé qu'on arrive à rentrer, sur cent, et la guerre qui a pris les autres bras.
    pub(super) fn bras_de_la_moisson(&self, l: Lid) -> (i64, Option<Eid>) {
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.adulte(p) && self.personnes[p].maison.is_none() && self.age(p) < 65).collect();
        let la = v.iter().filter(|&&p| !self.au_loin(p) && self.personnes[p].pris < 2 * TROP && !self.malade(p)).count() as i64;
        let part = if v.len() < 5 { 100 } else { la * 100 / v.len() as i64 };
        let m = self.lieux[l].proprietaire;
        // L'été où l'on se bat, le seigneur a levé un homme sur huit.
        let guerre = self.guerres.iter().find(|g| (g.attaque.contains(&m) || g.defense.contains(&m)) && (!g.finie || g.batailles.last().is_some_and(|&b| self.date - self.evts[b].date < 4))).map(|g| g.evt);
        ((64 + part / 2).min(100) - if guerre.is_some() { 10 } else { 0 }, guerre)
    }

    // ---------- Les clés ----------

    /// Chaque mois : le chef est-il chez lui ? Sinon, quelqu'un tient la maison.
    pub(super) fn vie_des_cles(&mut self) {
        for m in 0..self.maisons.len() {
            self.des("vie_des_cles", m as u64);
            if !self.active(m) { self.maisons[m].cles = None; continue; }
            let Some(c) = self.maisons[m].chef else { continue };
            let loin = self.au_loin(c) || self.captif(c).is_some() || self.pelerins.iter().any(|k| k.qui == c);
            match self.maisons[m].cles {
                None if loin && self.adulte(c) && !self.joue(c) => {
                    let Some(g) = self.qui_garde(m, c) else { continue };
                    let causes: Vec<Eid> = self.personnes[c].evts.last().copied().into_iter().collect();
                    let l = self.maisons[m].siege;
                    let t = self.dire("cles_laissees", Scene { a: Some(c), b: Some(g), l: Some(l), ..Default::default() });
                    let e = self.evt(Genre::Cour, l, 13, format!("{} garde la maison {}", tp(g), dp(c)), t, &[(Role::Evoque, c), (Role::Acteur, g)], &causes);
                    self.lier_maison(e, m);
                    self.maisons[m].cles = Some((g, e));
                }
                Some((g, _)) if !self.vivant(g) || self.personnes[g].maison != Some(m) => self.maisons[m].cles = None,
                Some((g, e)) if !loin => { self.maisons[m].cles = None; self.rendre_les_cles(m, c, g, e); }
                _ => {}
            }
        }
    }

    /// Celui des siens en qui il a le plus confiance, ou celui qui reste.
    pub(super) fn qui_garde(&self, m: Mid, c: Pid) -> Option<Pid> {
        self.membres(m).into_iter().filter(|&p| p != c && self.disponible(p) && !self.au_loin(p) && self.personnes[p].otage.is_none())
            .max_by_key(|&p| (self.opinion(c, p) + 25 * self.proche(c, p) + if self.personnes[p].lieu == self.maisons[m].siege { 20 } else { 0 }, p))
    }

    /// Le chef est rentré. On lui rend les clés, ou l'on découvre qu'on s'y est fait.
    fn rendre_les_cles(&mut self, m: Mid, c: Pid, g: Pid, depart: Eid) {
        let t = self.personnes[g].traits;
        let mois = self.date - self.evts[depart].date;
        let l = self.maisons[m].siege;
        let du_sang = self.personnes[g].famille == self.maisons[m].famille;
        let gout = t.ambition + mois - t.honneur - self.opinion(g, c) / 3;
        if du_sang && self.disponible(g) && self.adulte(c) && !self.joue(c) && mois >= 5 && gout > 22 && self.alea.pct((gout / 2).min(60)) {
            let mut causes = vec![depart];
            causes.extend(self.pire_contre(g, c).map(|s| s.evt));
            let t = self.dire("cles_gardees", Scene { a: Some(g), b: Some(c), l: Some(l), mots: &[("n", mois.to_string())] });
            let e = self.evt(Genre::Succession, l, if m == self.trone { 74 } else { 60 }, format!("{} ne rend pas les clés à {}", tp(g), tp(c)), t, &[(Role::Acteur, g), (Role::Victime, c)], &causes);
            self.lier_maison(e, m);
            self.maisons[m].chef = Some(g);
            self.maisons[m].chefs.push((g, self.date));
            (self.maisons[m].regent, self.maisons[m].taux) = (None, None);
            self.impressionner(m, -24);
            self.retenir(c, g, -88, e, "des clés qu'on ne m'a pas rendues".into());
            for x in self.membres(m) { if x != g && x != c && self.proche(x, c) >= 2 { self.retenir(x, g, -40, e, format!("les clés {}", dp(c))); } }
            self.reputer(g, Renom::Parjure, 40, e);
            return;
        }
        self.retenir(c, g, 18, depart, "la maison, bien tenue en mon absence".into());
    }
}
