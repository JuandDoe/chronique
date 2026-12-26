//! La vie du Haut-Siège : charges, impôts, arbitrages, tournois et otages. La politique sans le sang, ou presque.

use super::*;

impl Monde {
    pub(super) fn vie_du_trone(&mut self) {
        let Some(roi) = self.decideur(self.trone) else { return };
        if !self.adulte(roi) || !self.alea.pct(55) { return; }
        let t = self.personnes[roi].traits;
        let vacante = self.senechal.is_none_or(|(s, d)| !self.vivant(s) || self.date - d > 96);
        let poids = [
            if vacante { 30 + t.ambition / 4 } else { 0 },
            if self.maisons[self.trone].or < 500 { t.avidite * 2 / 3 } else { t.avidite / 5 },
            20 + t.honneur / 3,
            12 + t.compassion / 3,
        ];
        let mut x = self.alea.i32(0, poids.iter().sum::<i32>() - 1);
        for (i, p) in poids.into_iter().enumerate() {
            if x < p {
                match i { 0 => self.nommer_senechal(roi), 1 => self.impot_nouveau(roi), 2 => self.arbitrer(roi), _ => self.tournoi(roi) }
                return;
            }
            x -= p;
        }
    }

    fn nommer_senechal(&mut self, roi: Pid) {
        let l = self.maisons[self.trone].siege;
        let nobles: Vec<Pid> = self.nobles().into_iter().filter(|&p| self.adulte(p) && p != roi && self.age(p) < 60 && self.personnes[p].maison != Some(self.trone)).collect();
        let Some(elu) = nobles.iter().copied().max_by_key(|&p| (self.opinion(roi, p) + self.personnes[p].traits.ruse / 4 + self.alea.i32(0, 25), p)) else { return };
        let decu = nobles.iter().copied().filter(|&p| self.personnes[p].maison != self.personnes[elu].maison && self.personnes[p].traits.ambition > 58)
            .max_by_key(|&p| (self.personnes[p].traits.ambition + self.rang(p) * 8, p));
        self.senechal = Some((elu, self.date));
        let mut txt = self.dire("senechal", Scene { a: Some(roi), b: Some(elu), ..Default::default() });
        let mut ac = vec![(Role::Acteur, roi), (Role::Acteur, elu)];
        if let Some(c) = decu {
            let s = self.dire("ecarte", Scene { mots: &[("c", tp(c))], ..Default::default() });
            txt.push_str(&format!(" {s}"));
            ac.push((Role::Evoque, c));
        }
        let e = self.evt(Genre::Cour, l, 32, format!("{} devient sénéchal", tp(elu)), txt, &ac, &[]);
        self.retenir(elu, roi, 45, e, "la charge de sénéchal".into());
        if let Some(c) = decu {
            self.retenir(c, roi, -42, e, "la charge de sénéchal donnée à un autre".into());
            self.retenir(c, elu, -44, e, "une charge volée".into());
        }
    }

    fn impot_nouveau(&mut self, roi: Pid) {
        let l = self.maisons[self.trone].siege;
        let mut total = 0;
        let mut payeurs = vec![];
        for m in 0..self.maisons.len() {
            if m == self.trone || !self.active(m) { continue; }
            total += self.payer(Bourse::Maison(m), Bourse::Maison(self.trone), self.maisons[m].or * 15 / 100);
            payeurs.extend(self.decideur(m));
        }
        let causes: Vec<Eid> = self.guerres.iter().rev().take(6).filter(|g| (g.attaque[0] == self.trone || g.defense[0] == self.trone) && self.date - g.debut < 60).map(|g| g.evt).take(1).collect();
        let txt = self.dire("impot", Scene { a: Some(roi), mots: &[("n", total.to_string())], ..Default::default() });
        let e = self.evt(Genre::Cour, l, 34, "Un impôt du Haut-Siège".into(), txt, &[(Role::Acteur, roi)], &causes);
        self.reputer(roi, Renom::Cruel, 15, e);
        for p in payeurs {
            let w = -24 - self.personnes[p].traits.avidite / 4;
            self.retenir(p, roi, w, e, "un impôt injuste".into());
        }
    }

    fn arbitrer(&mut self, roi: Pid) {
        let mut cas: Vec<(Lid, Mid, Mid)> = vec![];
        for l in 0..self.lieux.len() {
            let n = self.lieux[l].proprietaire;
            if n == self.trone || self.maisons[n].siege == l { continue; }
            for &v in &self.lieux[l].voisins {
                let m = self.lieux[v].proprietaire;
                if m != n && m != self.trone && !cas.contains(&(l, n, m)) { cas.push((l, n, m)); }
            }
        }
        if cas.is_empty() { return; }
        let (l, n, m) = *self.alea.choix(&cas);
        let (Some(a), Some(b)) = (self.decideur(n), self.decideur(m)) else { return };
        let garde = self.opinion(roi, a) + 10 + self.alea.i32(-15, 15) >= self.opinion(roi, b);
        let (gm, pm, g, p) = if garde { (n, m, a, b) } else { (m, n, b, a) };
        self.lieux[l].proprietaire = gm;
        let txt = self.dire("arbitrage", Scene { a: Some(roi), b: Some(g), l: Some(l), mots: &[("m", tm(gm)), ("n", tm(pm))] });
        let e = self.evt(Genre::Cour, l, 38, format!("Le Haut-Siège tranche le sort {}", dl(l)), txt, &[(Role::Acteur, roi), (Role::Acteur, g), (Role::Evoque, p)], &[]);
        self.reputer(roi, Renom::Juste, 30, e);
        self.retenir(g, roi, 36, e, "un jugement favorable".into());
        self.retenir(p, roi, -46, e, format!("le jugement {}", dl(l)));
        self.retenir(p, g, -48, e, format!("la dispute {}", dl(l)));
    }

    fn tournoi(&mut self, roi: Pid) {
        let l = self.maisons[self.trone].siege;
        let mut joutes: Vec<(i32, Pid)> = vec![];
        for p in self.nobles() {
            if (18..52).contains(&self.age(p)) && self.personnes[p].traits.armes > 40 { let s = self.personnes[p].traits.armes + self.alea.i32(0, 50); joutes.push((s, p)); }
        }
        joutes.sort_unstable_by(|a, b| b.cmp(a));
        let [(_, g), (_, s), ..] = joutes[..] else { return };
        self.payer(Bourse::Maison(self.trone), Bourse::Personne(g), 12);
        let mut txt = self.dire("tournoi", Scene { a: Some(roi), b: Some(g), l: Some(l), ..Default::default() });
        let mortel = self.alea.pct(12) && s != roi;
        if mortel { txt.push_str(&format!(" En finale, la lance éclate, et {} ne se relève pas.", tp(s))); }
        let e = self.evt(Genre::Cour, l, if mortel { 44 } else { 24 }, format!("Tournoi {}", al(l)), txt, &[(Role::Acteur, roi), (Role::Acteur, g), (Role::Evoque, s)], &[]);
        if mortel {
            for q in self.parente(s) {
                let w = match self.proche(q, s) { 3 => -52, 2 => -36, _ => continue };
                self.retenir(q, g, w, e, format!("la mort {} au tournoi", dp(s)));
            }
            let c = self.accorder(s, "tué");
            self.mourir(s, format!("{c} dans un tournoi"), e);
        } else {
            self.reputer(g, Renom::Brave, 25, e);
            self.retenir(s, g, 22, e, "un combat loyal".into());
            if self.alea.pct(45) { self.nouer(s, g, false, "rival_tournoi", vec![e]); }
        }
    }

    // ---------- Otages ----------

    /// Un enfant de la maison vaincue part grandir chez le vainqueur.
    pub(super) fn livrer_otage(&mut self, perdant: Mid, gagnant: Mid, paix: Eid) {
        let Some(chef) = self.maisons[perdant].chef else { return };
        let Some(cv) = self.decideur(gagnant) else { return };
        let x = self.membres(perdant).into_iter().filter(|&p| p != chef && (6..16).contains(&self.age(p)) && self.personnes[p].otage.is_none() && self.proche(p, chef) >= 1)
            .max_by_key(|&p| (self.proche(p, chef), self.age(p), p));
        let Some(x) = x else { return };
        let l = self.maisons[gagnant].siege;
        let n = self.age(x);
        let txt = self.dire("otage", Scene { a: Some(cv), b: Some(x), mots: &[("n", n.to_string())], ..Default::default() });
        let e = self.evt(Genre::Otage, l, 36, format!("{} livré{} en otage", tp(x), self.e(x)), txt, &[(Role::Acteur, cv), (Role::Evoque, x)], &[paix]);
        self.personnes[x].otage = Some((gagnant, e));
        self.placer(x, l);
    }

    pub(crate) fn otage_chez(&self, de: Mid, chez: Mid) -> Option<Pid> {
        self.par_maison[de].iter().copied().find(|&p| self.personnes[p].otage.is_some_and(|(m, _)| m == chez))
    }

    pub(super) fn retours_d_otages(&mut self) {
        for x in self.nobles() {
            let Some((m, e0)) = self.personnes[x].otage else { continue };
            if !self.adulte(x) && self.active(m) { continue; }
            self.personnes[x].otage = None;
            let Some(sienne) = self.personnes[x].maison else { continue };
            let l = self.maisons[sienne].siege;
            self.placer(x, l);
            let Some(h) = self.decideur(m) else { continue };
            // Bien traité ou non : cela dépend de l'hôte, et de l'enfant.
            let doux = self.personnes[h].traits.compassion + self.alea.i32(-25, 25) > 52;
            let txt = self.dire(if doux { "retour_doux" } else { "retour_dur" }, Scene { a: Some(x), b: Some(h), ..Default::default() });
            let e = self.evt(Genre::Otage, l, 34, format!("Le retour {}", dp(x)), txt, &[(Role::Acteur, x), (Role::Evoque, h)], &[e0]);
            if doux { self.retenir(x, h, 62, e, "une enfance sous son toit".into());
                let foyer = self.personnes[h].enfants.iter().copied().filter(|&c| self.vivant(c)).min_by_key(|&c| ((self.age(c) - self.age(x)).abs(), c));
                if let Some(c) = foyer { self.nouer(x, c, true, "ami_otage", vec![e]); }
            } else { self.retenir(x, h, -72, e, "les années d'otage".into()); }
        }
    }
}
