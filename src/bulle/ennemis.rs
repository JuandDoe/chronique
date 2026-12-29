//! L'ennemi juré vu de près : il revient armé, avec du monde, et prend quelque chose en partant. On peut l'attendre, le tuer, le soigner, plier, ou lui tendre la main. Le reste est dans `sim/ennemis.rs`.
//!
//! Repères : L'ennemi juré (`Ennemi`) : il s'entraîne, revient (`Affaire::Retour`), renonce ou s'estime (`s_estimer()`). Les chutes du jour attendent la nuit dans `Bulle.chutes`. Aussi : `src/sim/ennemis.rs`.

use super::*;

impl Bulle {
    /// Quelqu'un est tombé, de la main de l'autre. On verra cette nuit ce qu'il en pense.
    pub(super) fn retenir_la_chute(&mut self, d: Pid, g: Pid) {
        if self.guide(g) { self.cocher_la_besogne(d); }
        if d != self.moi && g != self.moi || self.bataille.is_some() || self.duellistes(g, d) { return; }
        let Some(e) = self.querelle(g, d).map(|q| self.querelles[q].evt) else { return };
        self.chutes.retain(|c| (c.0, c.1) != (d, g));
        self.chutes.push((d, g, e));
    }

    /// La nuit, les vaincus ne dorment pas.
    pub(super) fn ruminer(&mut self) {
        for (d, g, e) in std::mem::take(&mut self.chutes) {
            let autre = if d == self.moi { g } else { d };
            if !self.w.vivant(d) || !self.w.vivant(g) || self.guide(autre) { continue; }
            let compte = self.w.ennemi_de(autre).is_some_and(|k| k.cible == self.moi);
            // Celui qui l'a mis à terre l'a aussi empêché de mourir.
            let panse = d == autre && self.w.personnes[d].souvenirs.iter().any(|s| s.cible == self.moi && s.poids > 0 && self.w.date - s.date <= 1);
            if compte {
                self.w.croiser(g, d, e);
                if panse && self.w.ennemi_de(autre).is_some() && self.alea.pct(60) { self.se_reconnaitre(autre, e); }
            } else if d == autre && !panse && self.w.personnes[d].traits.courage > 45 && self.alea.pct(45) && self.w.jurer(d, g, e) {
                self.noter(format!("{} s'est relevé{}. On dit qu'{} a juré quelque chose, en crachant du sang.", self.w.nom(d), self.w.e(d), self.w.il(d)));
            }
        }
        // Le bruit précède l'homme.
        if let Some(k) = self.w.cherche(self.moi).copied().filter(|k| k.quand - self.w.date == 2) {
            let t = Plume::new(&self.w).texte(&format!("Un marchand l'a vu{} {}. {} s'entraîne tous les matins, et demande où tu es.", self.w.e(k.qui), crate::sim::al(self.w.personnes[k.qui].lieu), crate::sim::tp(k.qui)), false);
            self.noter(t);
        }
    }

    fn se_reconnaitre(&mut self, q: Pid, cause: Eid) {
        self.w.s_estimer(q, self.moi, cause);
        self.noter(format!("{} aurait pu te tuer cent fois, et toi aussi. Personne n'a plus envie.", self.w.nom(q)));
    }

    /// Il ne vient plus les mains vides, ni seul.
    pub(super) fn armer_l_ennemi(&mut self, gens: &mut Vec<Pid>, l: Lid, s: usize) {
        let chef = gens[0];
        let n = self.w.ennemi_de(chef).map_or(0, |k| k.retours);
        self.recruter(gens, l, s, n.min(3) as usize);
        let Some(i) = self.indice(chef) else { return };
        let c = &mut self.corps[i];
        if n >= 1 && c.arme.vaut() < Arme::Epee.vaut() { c.arme = Arme::Epee; }
        let mieux = if n >= 2 { Armure::Mailles } else { Armure::Cuir };
        if n >= 1 { c.harnois.au_moins(mieux); }
    }

    pub(super) fn mots_de_l_ennemi(&self, q: Pid) -> String {
        let Some(k) = self.w.ennemi_de(q) else { return "« Toi et moi. Maintenant. »".into() };
        match (k.retours, k.perdu) {
            (0, _) => "« Tu ne me remets pas ? La boue. Le goût du sang. Moi, j'y pense tous les matins. »".into(),
            (_, true) if self.w.personnes[q].balafres[0] => "« Regarde bien cette balafre. C'est toi qui l'as faite. Je viens te la rendre. »".into(),
            (1, true) => "« Encore moi. J'ai appris des choses. »".into(),
            (n, true) => format!("« {} fois que tu me couches. Il paraît que je suis têtu{}. »", n, self.w.e(q)),
            (_, false) => "« Tu t'es relevé{} ? Bien. J'avais peur de m'ennuyer. »".replace("{}", self.w.e(self.moi)),
        }
    }

    /// Plier le genou : il prend ce qu'il veut, et tout le monde le voit.
    pub(super) fn plier(&mut self, q: Pid, e: Eid) {
        let moi = self.moi;
        let or = self.w.personnes[moi].or();
        self.w.payer(Bourse::Personne(moi), Bourse::Personne(q), or);
        self.w.reputer(moi, Renom::Lache, 40, e);
        self.w.croiser(q, moi, e);
        let reste = self.w.ennemi_de(q).is_some();
        self.noter(format!("Tu poses un genou à terre. {} te regarde longtemps, prend ta bourse, et rit. {}", self.w.nom(q), if reste { "Ce n'est pas fini." } else { "C'est tout ce qu'il fallait." }));
    }

    /// Parler à celui qui a juré de nous retrouver, chez lui, un jour où personne ne se bat.
    pub(super) fn parler_a_l_ennemi(&self, q: Pid) -> Option<Choses> {
        self.w.ennemi_de(q).filter(|k| k.cible == self.moi)?;
        (self.menace().is_none() && self.main_tendue != Some(self.w.date)).then(|| vec![("lui tendre la main".to_string(), 0, Offre::Main(q))])
    }
    pub(super) fn tendre_la_main(&mut self, q: Pid) {
        let Some(k) = self.w.ennemi_de(q).copied().filter(|k| k.cible == self.moi) else { return };
        self.main_tendue = Some(self.w.date);
        let t = self.w.personnes[q].traits;
        let chance = t.honneur / 2 + 14 * k.retours as i32 - 15 + if k.perdu { 0 } else { 15 };
        if self.alea.pct(chance.clamp(3, 85)) { self.parole = Some((q, "« … Tu frappes comme un âne. Assieds-toi. »".into(), self.tic)); return self.se_reconnaitre(q, k.evt); }
        self.parole = Some((q, if k.retours == 0 { "« Pas avant de t'avoir vu par terre. »" } else { "« Garde-la. Tu en auras besoin pour te protéger le visage. »" }.into(), self.tic));
    }
}
