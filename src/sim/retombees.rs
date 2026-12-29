//! Ce qui arrive dans un domaine finit par peser sur un autre : la fièvre rentre de la foire, la boue de la crue nourrit les champs, la paix laisse des soldats sans solde, un surnom attire ceux qui veulent s'en faire un.
//! Chaque retombée change quelque chose et cite ce qui l'a causée.
//!
//! Repères : `vie_des_retombees()` : foire et peste, crue et moisson, paix et brigands, surnom et duels.

use super::*;

impl Monde {
    pub(super) fn vie_des_retombees(&mut self) {
        for e in std::mem::replace(&mut self.evts_retombes, self.evts.len())..self.evts.len() {
            let (l, t) = (self.evts[e].lieu, self.evts[e].titre.clone());
            match self.evts[e].genre {
                Genre::Paix => self.rester_sans_solde(l, e),
                Genre::Pays if t.starts_with("Un pont ") => self.s_installer_au_pont(l, e),
                Genre::Pays if t.starts_with("Un champ de plus") => self.deranger_les_betes(l, e),
                _ => {}
            }
        }
        if let Some(f) = self.foire.filter(|f| f.quand == self.date) { self.rapporter_la_fievre(f); }
        if self.date.rem_euclid(12) == 8 { self.moissonner_le_limon(); }
        if self.date.rem_euclid(12) == 4 { for k in 0..self.friches.len() { self.quitter_la_terre_morte(k); } }
        for p in self.vivants.clone() {
            if self.personnes[p].renom.is_none() || !self.vivant(p) || !self.joue(p) && !self.disponible(p) { continue; }
            self.porter_son_surnom(p);
        }
    }

    /// Le surnom, et le jour où il s'est dit.
    fn jour_du_surnom(&self, p: Pid) -> Option<Eid> { self.dernier_evt(p, Genre::Renom).or(self.personnes[p].evts.last().copied()) }

    /// Un nom se défend, se redoute, ou sert à autre chose.
    fn porter_son_surnom(&mut self, p: Pid) {
        let Some(e) = self.jour_du_surnom(p) else { return };
        let l = self.personnes[p].lieu;
        match self.personnes[p].renom {
            Some(Renom::Brave) if self.alea.sur10k(if self.joue(p) { 250 } else { 14 }) => {
                // Pour le joueur, on fait la route : il n'y en a pas toujours un au village.
                let d_ou: Vec<Lid> = [l].into_iter().chain(self.lieux[l].voisins.iter().copied().filter(|_| self.joue(p))).collect();
                let v: Vec<Pid> = d_ou.iter().flat_map(|&l| self.par_lieu[l].iter().copied()).filter(|&q| q != p && (18..32).contains(&self.age(q)) && self.disponible(q) && !self.joue(q) && !self.suite.contains(&q) && self.personnes[q].renom.is_none()
                    && self.proche(p, q) == 0 && self.personnes[q].traits.courage > 60 && self.personnes[q].traits.ambition > 50).collect();
                if self.age(p) >= 60 { return; }
                let Some(q) = self.tirer(&v) else { return };
                // Contre le joueur, on vient jeter son gant, et c'est lui qui le ramasse ou non.
                if self.joue(p) { if !self.visites.iter().any(|v| v.affaire == Affaire::Defi) { self.aller_trouver(q, Affaire::Defi, e); } return; }
                let t = self.dire("defier_un_nom", Scene { a: Some(q), b: Some(p), ..Default::default() });
                self.duel(q, p, t, vec![e]);
            }
            Some(Renom::Juste) if !self.joue(p) && self.alea.sur10k(90) => {
                let libre = |x: Pid| x != p && !self.joue(x) && self.adulte(x) && self.disponible(x) && self.personnes[x].lieu == l;
                // La plus vieille querelle du village, tant qu'il n'y a pas de sang dedans.
                let v: Vec<(Pid, Pid, Eid)> = self.par_lieu[l].iter().copied().filter(|&a| libre(a)).filter_map(|a| {
                    let s = self.personnes[a].souvenirs.iter().find(|s| (-45..=-18).contains(&self.poids_actuel(s)) && libre(s.cible) && !matches!(self.evts[s.evt].genre, Genre::Meurtre | Genre::Mort))?;
                    Some((a, s.cible, s.evt))
                }).collect();
                let Some(&(a, b, cause)) = v.iter().min_by_key(|x| x.2) else { return };
                let t = self.dire("juste_tranche", Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("j", tp(p))] });
                let x = self.evt(Genre::Reconciliation, l, 18, format!("{} met d'accord {} et {}", tp(p), tp(a), tp(b)), t, &[(Role::Acteur, p), (Role::Evoque, a), (Role::Evoque, b)], &[e, cause]);
                self.delier(a, b);
                for (a, b) in [(a, b), (b, a)] { self.retenir(a, b, 22, x, "une querelle finie devant témoin".into()); self.retenir(a, p, 16, x, "quelqu'un qui a écouté les deux".into()); }
            }
            Some(Renom::Cruel) if self.alea.sur10k(110) => {
                let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.adulte(q) && self.age(q) < 55 && self.peut_partir(q) && !self.joue(q) && !self.suite.contains(&q)
                    && self.proche(p, q) == 0 && self.personnes[q].traits.courage < 60 && self.personnes[q].conjoint.is_none()).collect();
                let Some(q) = self.tirer(&v) else { return };
                self.s_en_aller(q, "fuir_un_nom", Some(p), vec![e], format!("{} s'en va, à cause {}", tp(q), dp(p)));
            }
            _ => {}
        }
    }

    /// Quelqu'un fait son sac pour un village voisin, le moins peuplé.
    fn s_en_aller(&mut self, q: Pid, cle: &'static str, b: Option<Pid>, causes: Vec<Eid>, titre: String) {
        let l = self.personnes[q].lieu;
        let Some(vers) = self.lieux[l].voisins.iter().copied().filter(|&v| self.lieux[v].hameau.is_none() && self.route_coupee(l, v).is_none() && self.peste_ici(v).is_none()).min_by_key(|&v| (self.par_lieu[v].len(), v)) else { return };
        let t = self.dire(cle, Scene { a: Some(q), b, l: Some(l), mots: &[("vers", tl(vers))] });
        let mut ac = vec![(Role::Acteur, q)];
        ac.extend(b.map(|b| (Role::Evoque, b)));
        let e = self.evt(Genre::Fondation, l, 12, titre, t, &ac, &causes);
        self.arriver(q, vers, e);
    }

    /// Cent personnes autour d'un mât de cocagne, et l'une d'elles a dormi dans une maison marquée.
    fn rapporter_la_fievre(&mut self, f: Foire) {
        let l = f.lieu;
        if self.siege_devant(l).is_some() || self.peste_ici(l).is_some() || !self.alea.pct(85) { return; }
        let v: Vec<Pid> = self.malades.iter().map(|m| m.qui).filter(|&p| {
            let d = self.personnes[p].lieu;
            self.vivant(p) && !self.joue(p) && !self.suite.contains(&p) && self.lieux[l].voisins.contains(&d) && !self.barre(d)
        }).collect();
        let Some(p) = self.tirer(&v) else { return };
        let x = self.evts.len();
        if !self.apporter_la_peste(p, l, false) { return; }
        self.evts[x].texte = self.dire("peste_foire", Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evts[x].causes.push(f.evt);
        self.evts[x].causes.sort_unstable();
    }

    /// L'eau a pris les caves, et laissé un doigt de boue noire sur les champs.
    fn moissonner_le_limon(&mut self) {
        for l in self.fleuve.clone() {
            let crue = self.lieux[l].evts.iter().rev().copied().take_while(|&e| self.date - self.evts[e].date < 12).find(|&e| self.evts[e].genre == Genre::Fleuve && self.evts[e].titre.starts_with("Le fleuve en crue") && self.date - self.evts[e].date >= 3);
            let Some(crue) = crue else { continue };
            if self.par_lieu[l].is_empty() { continue; }
            let n = self.lieux[l].peuple / 4;
            self.lieux[l].grenier += n;
            self.lieux[l].colere = (self.lieux[l].colere - 6).max(0);
            let t = self.dire("limon", Scene { l: Some(l), mots: &[("n", n.to_string())], ..Default::default() });
            self.evt(Genre::Pays, l, 14, format!("Une belle moisson sur la boue {}", dl(l)), t, &[], &[crue]);
        }
    }

    /// La guerre est finie, la solde aussi. On n'a appris que cela.
    fn rester_sans_solde(&mut self, l: Lid, paix: Eid) {
        let v: Vec<Pid> = [l].into_iter().chain(self.lieux[l].voisins.iter().copied()).flat_map(|v| self.par_lieu[v].iter().copied())
            .filter(|&p| self.adulte(p) && !self.joue(p) && !self.suite.contains(&p) && self.age(p) < 50 && self.peut_partir(p) && self.personnes[p].conjoint.is_none() && self.personnes[p].traits.armes > 40 && self.personnes[p].traits.honneur < 60 && self.personnes[p].or() < 12).collect();
        // Pas à chaque fois : des brigands de plus, ce sont des battues, des primes et des morts pendant des années.
        let Some(p) = self.tirer(&v).filter(|_| self.alea.pct(20)) else { return };
        let x = self.evts.len();
        self.gagner_les_bois(p);
        // Il a pu en rejoindre d'autres sans que personne n'en parle.
        if !self.evts.get(x).is_some_and(|e| e.titre.contains("prend le maquis")) { return; }
        self.evts[x].texte = self.dire("sans_solde", Scene { a: Some(p), l: Some(self.personnes[p].lieu), ..Default::default() });
        self.evts[x].causes.push(paix);
        self.evts[x].causes.sort_unstable();
        self.evts[x].causes.dedup();
    }

    /// Là où l'on passe, on s'arrête, et là où l'on s'arrête, on achète.
    fn s_installer_au_pont(&mut self, l: Lid, pont: Eid) {
        let v: Vec<Pid> = self.lieux[l].voisins.iter().flat_map(|&v| self.par_lieu[v].iter().copied())
            .filter(|&p| self.adulte(p) && !self.joue(p) && !self.suite.contains(&p) && self.age(p) < 50 && self.peut_partir(p) && self.personnes[p].conjoint.is_none() && matches!(self.personnes[p].metier, Metier::Artisan | Metier::Marchand | Metier::Paysan)).collect();
        let Some(p) = self.tirer(&v) else { return };
        let t = self.dire("pont_auberge", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Fondation, l, 16, format!("{} s'installe au bout du pont {}", tp(p), dl(l)), t, &[(Role::Acteur, p)], &[pont]);
        self.personnes[p].metier = Metier::Marchand;
        self.arriver(p, l, e);
    }

    /// Le champ de plus, c'était leur bois.
    fn deranger_les_betes(&mut self, l: Lid, champ: Eid) {
        let Some(id) = self.meutes.iter().find(|m| m.lieu == l && m.nombre > 0).map(|m| m.id) else { return };
        if !self.alea.pct(60) { return; }
        let x = self.evts.len();
        self.attaquer_un_berger(id);
        if let Some(e) = self.evts.get_mut(x) { e.causes.push(champ); e.causes.sort_unstable(); e.causes.dedup(); }
    }

    /// Rien ne repousse, les bêtes ne passent plus, et le verre chante la nuit.
    fn quitter_la_terre_morte(&mut self, k: usize) {
        let f = self.friches[k];
        if f.force <= 0 || !self.alea.pct(9) { return; }
        let v: Vec<Pid> = self.riverains(f).into_iter().filter(|&p| self.adulte(p) && !self.joue(p) && !self.suite.contains(&p) && self.peut_partir(p) && self.personnes[p].conjoint.is_none() && self.personnes[p].metier == Metier::Paysan).collect();
        if let Some(p) = self.tirer(&v) { self.s_en_aller(p, "fuir_le_verre", None, vec![f.evt], format!("{} quitte la terre morte", tp(p))); }
    }

    /// La neige a coupé ce village il y a neuf mois : on s'est tenu chaud.
    pub(super) fn neuf_mois_apres(&self, l: Lid) -> Option<Eid> {
        self.lieux[l].evts.iter().rev().copied().take_while(|&e| self.date - self.evts[e].date <= 10).find(|&e| self.date - self.evts[e].date >= 8 && self.evts[e].genre == Genre::Hiver && self.evts[e].titre.starts_with("La neige coupe "))
    }

    /// Une chanson de gloire arrive au village, et quelqu'un de jeune la prend pour soi.
    pub(super) fn se_monter_la_tete(&mut self, l: Lid, chanson: Eid) {
        if !self.alea.pct(2) { return; }
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| (18..27).contains(&self.age(p)) && !self.joue(p) && !self.suite.contains(&p) && self.disponible(p) && self.jure_de(p).is_none() && self.personnes[p].traits.courage > 50).collect();
        let Some(p) = self.tirer(&v) else { return };
        let Some(but) = self.de_quoi_rever(p) else { return };
        self.faire_serment(p, but, &[chanson]);
        self.personnes[p].traits.courage = (self.personnes[p].traits.courage + 4).min(100);
    }
}
