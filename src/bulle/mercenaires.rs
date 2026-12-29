//! Louer sa bande à une maison en guerre : l'écharpe, la solde, le butin, et ceux qui viennent dire que l'autre camp paie mieux.
//!
//! Repères : Les compagnies à la solde d'une maison en guerre (`Contrat`, `employeur()`), nous compris : butin, surenchères, villages mis à sac. Aussi : `src/sim/mercenaires.rs`.

use super::*;

impl Bulle {
    fn nos_lames(&self) -> i64 { 1 + self.bande.len() as i64 }

    // ---------- Au manoir, au grenier ----------

    pub(super) fn choix_du_contrat(&self, m: Mid) -> Choses {
        let (w, moi) = (&self.w, self.moi);
        let guerre = w.en_guerre(m);
        let mut v: Choses = vec![];
        match w.contrat_de(moi) {
            Some(k) if k.pour == m => {
                if guerre { v.push(("partir te battre pour ceux qui te paient, avec les tiens".into(), 0, Offre::Combattre)); }
                if k.impayes > 0 { v.push((format!("te payer sur le village : on te doit {} mois", k.impayes), 0, Offre::Sac)); }
                v.push((format!("rendre leur écharpe aux {}", w.nom_maison(m)), 0, Offre::Rompre));
            }
            Some(k) => if w.ennemie_de(k.pour) == Some(m) { v.push((format!("changer de camp, pour {}", pieces(w.prix_du_retour(moi))), 0, Offre::Retourner(m))); },
            None => {
                let voulu = w.decideur(m).is_some_and(|d| w.opinion(d, moi) > -20) && w.personnes[moi].renom != Some(Renom::Parjure);
                if guerre && voulu && self.serment.is_none() && self.bande.len() >= 2 && w.personnes[moi].maison.is_none() { v.push((format!("louer ta bande à la maison {}, {} par mois", w.nom_maison(m), pieces(Monde::solde_pour(self.nos_lames()))), 0, Offre::Louer(m))); }
            }
        }
        v
    }
    /// Un grenier, un village sans défense, et des gens armés derrière soi.
    pub(super) fn choix_du_sac(&self) -> Choses {
        let l = &self.w.lieux[self.lieu];
        if self.bande.len() < 2 || self.route.is_some() || l.hameau.is_some() || l.or() < 10 || l.maitre() == Some(self.moi) { return vec![]; }
        vec![("mettre le village à sac, avec les tiens".into(), 0, Offre::Sac)]
    }
    /// « Sous contrat », pour la liste de ce qu'on a promis.
    pub(super) fn mon_contrat(&self) -> Option<String> { self.w.contrat_de(self.moi).map(|k| format!("Sous contrat avec les {} : {} par mois{}", self.w.nom_maison(k.pour), pieces(k.solde), if k.impayes > 0 { ", quand ils paient" } else { "" })) }

    pub(super) fn vendre_ses_lames(&mut self, o: Offre) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Louer(m) => {
                let Some((g, _)) = self.w.guerre_de(m) else { return };
                let guerre = self.w.guerres[g].evt;
                self.dire_qui_nous_suit();
                self.w.louer_ses_lames(moi, m, self.nos_lames(), guerre);
                self.noter("On vous donne à chacun une écharpe, et une avance. Personne ne vous demande pourquoi vous êtes là.".into());
            }
            Offre::Retourner(m) => {
                let n = self.w.changer_de_camp(moi, m);
                self.noter(format!("Tu dénoues une écharpe et tu en noues une autre. {}.", majuscule(&pieces(n))));
                for q in self.bande.clone() { if self.w.personnes[q].traits.honneur > 58 { let e = self.w.contrat_de(moi).unwrap().evt; self.w.retenir(q, moi, -16, e, "une écharpe trop vite changée".into()); } }
            }
            Offre::Rompre => {
                let Some(k) = self.w.contrat_de(moi).copied() else { return };
                self.w.rompre(moi);
                if let Some(d) = self.w.decideur(k.pour).filter(|_| self.w.en_guerre(k.pour)) { self.w.retenir(d, moi, -14, k.evt, "une écharpe rendue en pleine guerre".into()); }
                self.noter("Tu poses l'écharpe sur la table. On la plie sans te regarder.".into());
            }
            Offre::Sac => {
                let mien = self.w.contrat_de(moi).copied();
                if mien.is_some_and(|k| k.pour == self.w.lieux[l].proprietaire) { self.w.rompre(moi); }
                let cause = mien.map(|k| k.evt).or(self.bande.first().and_then(|&q| self.w.dernier_evt(q, Genre::Amitie)));
                let (n, e) = self.w.mettre_a_sac(moi, l, cause);
                self.noter(format!("Tes gens savent où chercher. {}, du grain, et des portes qui ne ferment plus.", majuscule(&pieces(n))));
                self.commettre(e, 35);
                self.donner_l_alarme(e);
            }
            Offre::Butin(l, e, true) => { let n = self.w.prendre_le_butin(moi, l, e); self.noter(match n { 0 => "Il n'y avait plus rien à prendre. D'autres étaient passés.".into(), n => format!("{}, tirées des coffres et de dessous les lits.", majuscule(&pieces(n))) }); }
            Offre::Butin(l, e, false) => {
                self.w.retenir_les_siens(moi, l, e);
                self.noter("Les tiens grognent, et te suivent. Derrière les volets, on vous regarde passer.".into());
                for q in self.bande.clone() { if self.w.personnes[q].traits.avidite > 60 { self.w.retenir(q, moi, -8, e, "un butin laissé là".into()); } }
            }
            Offre::Fidele(q) => {
                let Some(k) = self.w.contrat_de(moi).copied() else { return };
                if let Some(d) = self.w.decideur(k.pour) { self.w.retenir(d, moi, 22, k.evt, "une offre refusée".into()); }
                self.parole = Some((q, "« Comme tu voudras. Je ne suis jamais venu. »".replace("venu", if self.w.femme(q) { "venue" } else { "venu" }), self.tic));
            }
            _ => {}
        }
    }

    // ---------- La bataille, et après ----------

    /// Pour qui l'on part se battre : un serment, ou une solde.
    pub(super) fn mon_camp(&self) -> Option<Mid> { self.w.personnes[self.moi].maison.filter(|&m| self.w.active(m)).or(self.serment.map(|s| s.0)).or_else(|| self.w.contrat_de(self.moi).map(|k| k.pour)) }
    /// Le champ est à nous. Le village d'à côté aussi, si on le veut.
    pub(super) fn voir_le_butin(&mut self, l: Lid, e: Eid) {
        if self.w.contrat_de(self.moi).is_none() { return; }
        let mots = format!("{} est à deux pas, et personne ne garde plus les portes. Les tiens te regardent.", self.w.lieux[l].nom);
        self.proposer("Après la bataille".into(), mots, vec![("les laisser se servir".into(), 0, Offre::Butin(l, e, true)), ("tenir tes gens".into(), 0, Offre::Butin(l, e, false))]);
    }

    /// Quelqu'un de discret, venu de l'autre camp.
    pub(super) fn ecouter_une_offre(&mut self, q: Pid) {
        let vers = self.w.contrat_de(self.moi).and_then(|k| self.w.ennemie_de(k.pour));
        let Some(m) = vers else { self.parole = Some((q, "« On m'avait dit que tu étais sous contrat. Oublie-moi. »".into(), self.tic)); return };
        self.noter(format!("{} attend que tu sois à l'écart pour te parler.", self.w.nom(q)));
        let mots = format!("« Les {} paient mieux. Une autre écharpe, la même épée. Qui verrait la différence ? »", self.w.nom_maison(m));
        self.proposer(self.w.nom(q), mots, vec![(format!("changer de camp, pour {}", pieces(self.w.prix_du_retour(self.moi))), 0, Offre::Retourner(m)), ("répondre que tu as déjà une écharpe".into(), 0, Offre::Fidele(q))]);
    }
}
