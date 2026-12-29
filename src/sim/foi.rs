//! Ce qu'on croit : des saints qu'on n'attendait pas, des pèlerins, l'asile des chapelles, et des prêches qui courent comme des rumeurs. Les scènes du joueur sont dans `bulle/foi.rs`.

use super::*;

const NOMS: [(Credo, [&str; 5]); 3] = [
    (Credo::Pauvrete, ["Pieds-Nus", "Sans-Bourse", "Frères du Pain", "Mains-Ouvertes", "Déchaux"]),
    (Credo::Flammes, ["Cendreux", "Porte-Cierges", "Veilleurs", "Purs", "Fils du Brasier"]),
    (Credo::Don, ["Éveillés", "Enfants du Signe", "Écoutants", "Amis de l'Aube", "Voyants"]),
];

impl Monde {
    pub fn asile_de(&self, p: Pid) -> Option<&Asile> { self.asiles.iter().find(|a| a.qui == p) }
    /// Le prêche que suit p, s'il en suit un.
    pub fn heresie_de(&self, p: Pid) -> Option<&Heresie> { self.heresies.iter().find(|h| h.gens.contains(&p)) }
    pub fn saint_de(&self, l: Lid) -> Option<&Saint> { self.saints.iter().find(|s| s.lieu == l) }
    /// Celui qui tient la chapelle.
    pub fn pretre_de(&self, l: Lid) -> Option<Pid> {
        self.par_lieu[l].iter().copied().filter(|&p| self.personnes[p].metier == Metier::Pretre && self.adulte(p) && !self.a_l_ecart(p) && !self.joue(p)).max_by_key(|&p| (self.personnes[p].traits.piete, p))
    }
    fn fideles(&self, h: &Heresie, l: Lid) -> Vec<Pid> { h.gens.iter().copied().filter(|&p| self.vivant(p) && self.personnes[p].lieu == l).collect() }

    pub(super) fn vie_de_la_foi(&mut self) {
        self.veiller_sur_l_asile();
        self.revenir_de_pelerinage();
        if (2..=9).contains(&self.date.rem_euclid(12)) { self.prendre_le_baton(); }
        self.precher();
        self.chasser_les_mages();
        self.reconnaitre_un_saint();
    }

    // ---------- L'asile ----------

    /// p pousse la porte de la chapelle, et le prêtre la referme derrière lui.
    pub(crate) fn donner_asile(&mut self, p: Pid, q: Pid) -> Eid {
        let l = self.personnes[q].lieu;
        let causes: Vec<Eid> = self.tete_de(p).map(|t| t.evt).into_iter().collect();
        let t = self.dire("asile", Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Foi, l, 20, format!("{} demande asile {}", tp(p), al(l)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &causes);
        self.retenir(p, q, 34, e, "une porte refermée derrière soi".into());
        self.asiles.push(Asile { qui: p, gardien: q, lieu: l, evt: e, depuis: self.date });
        e
    }
    /// Le prêtre est allé voir le seigneur, et il en revient avec une grâce.
    pub(crate) fn gracier_sur_l_autel(&mut self, p: Pid) -> Option<Eid> {
        let a = *self.asile_de(p)?;
        let t = self.tete_de(p).copied()?;
        self.asiles.retain(|x| x.qui != p);
        self.tetes.retain(|x| x.qui != p);
        if self.joue(p) { self.visites.retain(|v| !matches!(v.affaire, Affaire::Prime | Affaire::Justice)); }
        let s = self.dire("asile_grace", Scene { a: Some(p), b: Some(a.gardien), l: Some(a.lieu), ..Default::default() });
        let e = self.evt(Genre::Foi, a.lieu, 22, format!("{} obtient la grâce {}", tp(a.gardien), dp(p)), s, &[(Role::Acteur, a.gardien), (Role::Evoque, p)], &[a.evt, t.evt]);
        self.retenir(p, a.gardien, 48, e, "une grâce arrachée au seigneur".into());
        self.reputer(a.gardien, Renom::Juste, 24, e);
        Some(e)
    }

    fn veiller_sur_l_asile(&mut self) {
        for t in self.tetes.clone() {
            self.des_de("veiller_sur_l_asile_2", t.qui);
            let p = t.qui;
            if t.somme < AFFICHE || !self.disponible(p) || self.asile_de(p).is_some() || self.masque_de(p).is_some() || self.personnes[p].maison.is_some() { continue; }
            let l = self.personnes[p].lieu;
            let Some(q) = self.pretre_de(l).filter(|&q| q != p && self.lieux[l].hameau.is_none() && self.opinion(q, p) + self.personnes[q].traits.compassion > 20) else { continue };
            if self.alea.pct(18) { self.donner_asile(p, q); }
        }
        for a in self.asiles.clone() {
            self.des_de("veiller_sur_l_asile", a.qui);
            let p = a.qui;
            let tete = self.tete_de(p).copied();
            let ici = |w: &Monde, x: Pid| w.vivant(x) && w.personnes[x].lieu == a.lieu && !w.a_l_ecart(x);
            let Some(t) = tete.filter(|_| ici(self, p) && ici(self, a.gardien)) else { self.asiles.retain(|x| x.qui != p); continue };
            let mois = self.date - a.depuis;
            let Some(d) = self.decideur(t.par).filter(|&d| d != p) else { continue };
            let x = self.personnes[d].traits;
            if !self.joue(d) && x.piete < 45 && x.compassion < 55 && self.alea.pct(7) { self.violer_l_asile(&a, d, t.par); continue; }
            if self.joue(p) { continue; }
            if mois >= 3 && self.alea.pct(10) { self.gracier_sur_l_autel(p); continue; }
            // On ne vit pas toute une vie derrière un autel.
            if mois >= 6 && self.alea.pct(20) {
                self.asiles.retain(|x| x.qui != p);
                if self.disparaitre(p, a.evt) { continue; }
                let s = self.dire("asile_fui", Scene { a: Some(p), b: Some(a.gardien), l: Some(a.lieu), ..Default::default() });
                self.evt(Genre::Foi, a.lieu, 12, format!("{} quitte l'autel {}", tp(p), dl(a.lieu)), s, &[(Role::Acteur, p), (Role::Evoque, a.gardien)], &[a.evt]);
            }
        }
    }

    /// Des gardes dans une chapelle. Personne ici ne l'oubliera.
    fn violer_l_asile(&mut self, a: &Asile, d: Pid, m: Mid) {
        let (p, q, l) = (a.qui, a.gardien, a.lieu);
        self.asiles.retain(|x| x.qui != p);
        let t = self.dire("asile_viole", Scene { a: Some(d), b: Some(p), l: Some(l), mots: &[("c", tp(q))] });
        let e = self.evt(Genre::Foi, l, 36, format!("{} viole l'asile {}", tp(d), dl(l)), t, &[(Role::Acteur, d), (Role::Victime, p), (Role::Evoque, q)], &[a.evt]);
        self.lier_maison(e, m);
        self.retenir(q, d, -62, e, "une chapelle forcée".into());
        for x in self.par_lieu[l].clone() { if x != d && self.adulte(x) && self.personnes[x].traits.piete > 50 { self.retenir(x, d, -24, e, "une chapelle forcée".into()); } }
        self.reputer(d, Renom::Cruel, 34, e);
        self.lieux[l].colere = (self.lieux[l].colere + 25).min(150);
        if self.joue(p) { self.aller_trouver(q, Affaire::Justice, e); } else { self.arreter(p, m, Some(e)); }
    }

    // ---------- Les saints, et ceux qui marchent vers eux ----------

    /// Une mort qui laisse les gens à genoux : un juste, un innocent, quelqu'un qui soignait.
    fn reconnaitre_un_saint(&mut self) {
        if self.saints.len() >= 9 || self.saints.last().is_some_and(|s| self.date - self.evts[s.evt].date < self.au_temps(Air::Foi, 40, 110)) { return; }
        let morts: Vec<(Pid, Eid)> = (0..self.evts.len()).rev().take_while(|&e| self.evts[e].date == self.date).flat_map(|e| self.evts[e].acteurs.iter().map(move |a| (a.1, e))).filter(|&(p, e)| self.personnes[p].evt_mort == Some(e)).collect();
        for (p, e) in morts {
            self.des_de("reconnaitre_un_saint", p);
            let q = &self.personnes[p];
            let l = self.evts[e].lieu;
            if self.joue(p) || !self.adulte(p) || self.lieux[l].hameau.is_some() || self.saint_de(l).is_some() { continue; }
            // Mort sur un échafaud pour ce qu'il n'avait pas fait.
            let martyr = q.cause_mort.starts_with("exécut") && q.don == Don::Aucun && !self.evts.iter().rev().take(4000).any(|x| x.genre == Genre::Meurtre && x.acteurs.first() == Some(&(Role::Acteur, p)));
            let n = if martyr { 30 } else if q.renom == Some(Renom::Juste) { 22 + q.traits.piete / 5 } else if q.metier == Metier::Pretre && q.traits.compassion > 60 { 8 } else { 0 };
            if n == 0 || !self.alea.pct(n) { continue; }
            let t = self.dire(if martyr { "saint_martyr" } else { "saint" }, Scene { a: Some(p), l: Some(l), ..Default::default() });
            let s = self.evt(Genre::Foi, l, 34, format!("On prie sur la tombe {}", dp(p)), t, &[(Role::Evoque, p)], &[e]);
            self.saints.push(Saint { qui: p, lieu: l, evt: s });
            return;
        }
    }

    fn prendre_le_baton(&mut self) {
        if self.saints.is_empty() { return; }
        for l in 0..self.lieux.len() {
            self.des("prendre_le_baton", l as u64);
            if self.lieux[l].hameau.is_some() || !self.alea.sur10k(self.au_temps(Air::Foi, 330, 90)) { continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| {
                let q = &self.personnes[p];
                self.disponible(p) && self.age(p) < 66 && (q.traits.piete > 52 || self.a_du_sang_sur_les_mains(p)) && q.metier != Metier::Pretre && self.compagnie_de(p).is_none() && self.asile_de(p).is_none() && self.projet_de(p).is_none() && self.fief_de(p).is_none()
                    && !self.malade(p) && q.otage.is_none() && q.maison.is_none_or(|m| self.decideur(m) != Some(p)) && !self.audiences.iter().any(|a| a.accuse == p) && !q.enfants.iter().any(|&x| self.vivant(x) && self.age(x) < 10) && !self.est_garde(p)
            }).collect();
            let Some(p) = self.tirer(&v) else { continue };
            let ailleurs: Vec<Saint> = self.saints.iter().copied().filter(|s| s.lieu != l).collect();
            if ailleurs.is_empty() { continue; }
            let s = *self.alea.choix(&ailleurs);
            self.partir_en_pelerin(p, s);
        }
    }

    fn partir_en_pelerin(&mut self, p: Pid, s: Saint) {
        let l = self.personnes[p].lieu;
        let deuil = self.personnes[p].souvenirs.iter().filter(|x| self.poids_actuel(x) <= -40).max_by_key(|x| (x.date, x.evt)).map(|x| x.evt);
        let crime = self.personnes[p].evts.iter().rev().copied().find(|&e| self.evts[e].genre == Genre::Meurtre && self.evts[e].acteurs.first() == Some(&(Role::Acteur, p)));
        let (voeu, cause) = if let Some(e) = crime { (Voeu::Remords, Some(e)) } else if self.personnes[p].don != Don::Aucun && self.personnes[p].raison < 70 { (Voeu::Guerison, self.dernier_evt(p, Genre::Magie)) } else if deuil.is_some() { (Voeu::Rancune, deuil) } else { (Voeu::Ferveur, None) };
        let cle = match voeu { Voeu::Remords => "pelerin_remords", Voeu::Guerison => "pelerin_guerison", Voeu::Rancune => "pelerin_rancune", Voeu::Ferveur => "pelerin" };
        let t = self.dire(cle, Scene { a: Some(p), b: Some(s.qui), l: Some(s.lieu), ..Default::default() });
        let causes: Vec<Eid> = [s.evt].into_iter().chain(cause).collect();
        let e = self.evt(Genre::Foi, l, 11 + self.rang(p) * 4, format!("{} part prier {}", tp(p), al(s.lieu)), t, &[(Role::Acteur, p), (Role::Evoque, s.qui)], &causes);
        self.pelerins.push(Pelerin { qui: p, de: l, vers: s.lieu, retour: self.date + 2, voeu, evt: e });
        self.placer(p, s.lieu);
    }

    fn revenir_de_pelerinage(&mut self) {
        for k in self.pelerins.clone() {
            self.des_de("revenir_de_pelerinage", k.qui);
            let p = k.qui;
            // Il est mort là-bas, il s'y est marié, on l'a pris : la chronique le dit déjà.
            if !self.vivant(p) || self.personnes[p].lieu != k.vers || !self.disponible(p) { self.pelerins.retain(|x| x.qui != p); continue; }
            if self.date < k.retour { continue; }
            self.pelerins.retain(|x| x.qui != p);
            let don = (self.personnes[p].or() / 4).min(6);
            self.payer(Bourse::Personne(p), Bourse::Lieu(k.vers), don);
            // Certains ne repartent pas.
            if self.personnes[p].maison.is_none() && self.personnes[p].conjoint.is_none() && self.personnes[p].traits.piete > 72 && self.alea.pct(30) {
                self.personnes[p].metier = Metier::Pretre;
                let t = self.dire("pelerin_reste", Scene { a: Some(p), l: Some(k.vers), ..Default::default() });
                self.evt(Genre::Foi, k.vers, 16, format!("{} reste prier {}", tp(p), al(k.vers)), t, &[(Role::Acteur, p)], &[k.evt]);
                self.personnes[p].venu = Some((k.de, k.evt));
                continue;
            }
            self.placer(p, k.de);
            self.exaucer(p, k.de, k.voeu, k.evt);
            // Deux mois de route avec quelqu'un, cela lie.
            if let Some(x) = self.pelerins.iter().find(|x| x.vers == k.vers && self.vivant(x.qui)).map(|x| x.qui) { if self.alea.pct(15) { self.fraterniser(p, x); } }
        }
    }

    /// Ce que la route et la tombe ont changé.
    pub(crate) fn exaucer(&mut self, p: Pid, l: Lid, voeu: Voeu, cause: Eid) -> Eid {
        let cle = match voeu { Voeu::Remords => "retour_remords", Voeu::Guerison => "retour_guerison", Voeu::Rancune => "retour_rancune", Voeu::Ferveur => "retour" };
        let t = self.dire(cle, Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Foi, l, 10 + self.rang(p) * 3, format!("{} revient de pèlerinage", tp(p)), t, &[(Role::Acteur, p)], &[cause]);
        match voeu {
            // Ceux à qui il a fait du tort l'ont vu partir pieds nus.
            Voeu::Remords => for q in self.par_lieu[l].clone() { if q != p && self.pire_contre(q, p).is_some() { self.retenir(q, p, 26, e, "un repentir, pieds nus".into()); } },
            Voeu::Guerison => self.personnes[p].raison = (self.personnes[p].raison + 25).min(100),
            Voeu::Rancune => for s in &mut self.personnes[p].souvenirs { if s.poids < -30 { s.poids = s.poids * 6 / 10; } },
            Voeu::Ferveur => self.personnes[p].traits.compassion = (self.personnes[p].traits.compassion + 4).min(100),
        }
        e
    }

    /// Le joueur s'est agenouillé loin de chez ceux qu'il a blessés : la nouvelle les trouve.
    pub(crate) fn se_repentir(&mut self, p: Pid) {
        let e = self.evts.len() - 1;
        for q in self.vivants.clone() { if q != p && self.pire_contre(q, p).is_some_and(|s| self.poids_actuel(&s) < -20) { self.retenir(q, p, 22, e, "un repentir, pieds nus".into()); } }
    }
    /// p, mage, a juré devant les torches de q de ne plus jamais s'en servir.
    pub(crate) fn jurer_a_genoux(&mut self, p: Pid, q: Pid, cause: Eid) {
        let l = self.personnes[p].lieu;
        let t = self.dire("torches_serment", Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Foi, l, 18, format!("{} jure à genoux", tp(p)), t, &[(Role::Acteur, p), (Role::Evoque, q)], &[cause]);
        self.retenir(q, p, 30, e, "un serment à genoux".into());
        self.retenir(p, q, -50, e, "des torches devant la porte".into());
        self.reputer(p, Renom::Lache, 12, e);
    }

    // ---------- Les prêches ----------

    fn precher(&mut self) {
        self.naitre_un_preche();
        for k in 0..self.heresies.len() {
            self.des_sur("precher_2", self.heresies[k].evt);
            let mut gens = std::mem::take(&mut self.heresies[k].gens);
            gens.retain(|&p| self.vivant(p));
            self.heresies[k].gens = gens;
            for p in self.heresies[k].gens.clone() {
                self.des_de("precher", p);
                if !self.disponible(p) || !self.alea.pct(self.au_temps(Air::Foi, 11, 6)) { continue; }
                let l = self.personnes[p].lieu;
                let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.heresie_de(q).is_none() && self.ecouterait(q, p, k)).collect();
                if let Some(q) = self.tirer(&v).filter(|_| self.heresies[k].gens.len() < 60) { self.convertir(q, p, k); }
            }
            self.peser_sur_les_villages(k);
            if self.alea.pct(9) { self.poursuivre_les_fideles(k); }
        }
        for k in (0..self.heresies.len()).rev() {
            let h = &self.heresies[k];
            let (n, ans) = (h.gens.len(), (self.date - h.depuis) / 12);
            if n > 1 && ans < 25 { continue; }
            let h = self.heresies.remove(k);
            let l = self.evts[h.evt].lieu;
            // Trop de monde pour être encore une hérésie : on change le nom, et l'on garde les bancs.
            let gagne = n >= 18;
            let t = self.dire(if gagne { "preche_admis" } else { "preche_fini" }, Scene { l: Some(l), mots: &[("nom", h.nom.clone())], ..Default::default() });
            self.evt(Genre::Foi, l, 26, if gagne { format!("Les {} ont leur banc à la chapelle", h.nom) } else { format!("Il n'y a plus de {}", h.nom) }, t, &[], &[h.evt]);
        }
    }

    pub(crate) fn ecouterait(&self, q: Pid, p: Pid, k: usize) -> bool {
        let t = self.personnes[q].traits;
        let gout = match self.heresies[k].credo { Credo::Pauvrete => t.compassion - t.avidite, Credo::Flammes => t.piete - t.compassion, Credo::Don => t.compassion - t.piete / 2 };
        self.personnes[q].metier != Metier::Pretre && self.opinion(q, p) + gout > 12 && !(self.heresies[k].credo == Credo::Flammes && self.personnes[q].don != Don::Aucun)
    }
    /// q rejoint p. Le premier d'une maison entraîne les siens.
    pub(crate) fn convertir(&mut self, q: Pid, p: Pid, k: usize) {
        let (nom, evt, l) = (self.heresies[k].nom.clone(), self.heresies[k].evt, self.personnes[q].lieu);
        self.heresies[k].gens.push(q);
        let maison = self.personnes[q].maison.filter(|&m| self.decideur(m) == Some(q));
        if maison.is_none() && !self.joue(q) && !self.joue(p) && self.heresies[k].gens.len() > 4 && !self.alea.pct(12) { return; }
        let t = self.dire(if maison.is_some() { "preche_maison" } else { "preche_gagne" }, Scene { a: Some(q), b: Some(p), l: Some(l), mots: &[("nom", nom.clone()), ("m", maison.map_or(String::new(), tm))] });
        let e = self.evt(Genre::Foi, l, if maison.is_some() { 32 } else { 9 }, format!("{} suit les {nom}", tp(q)), t, &[(Role::Acteur, q), (Role::Evoque, p)], &[evt]);
        if let Some(m) = maison { self.lier_maison(e, m); }
    }

    /// Après un malheur, quelqu'un explique pourquoi.
    fn naitre_un_preche(&mut self) {
        if self.heresies.len() >= 2 || !self.alea.sur10k(self.au_temps(Air::Foi, 420, 80)) { return; }
        let lieux: Vec<(Lid, Eid)> = (0..self.lieux.len()).filter(|&l| self.lieux[l].hameau.is_none()).filter_map(|l| self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < 24).map(|e| (l, e))).collect();
        if lieux.is_empty() { return; }
        let (l, malheur) = *self.alea.choix(&lieux);
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].maison.is_none() && self.heresie_de(p).is_none() && (self.personnes[p].metier == Metier::Pretre || self.personnes[p].traits.piete > 58) && self.personnes[p].traits.courage > 45).collect();
        let Some(p) = self.tirer(&v) else { return };
        let t = self.personnes[p].traits;
        let mage = self.personnes[p].don != Don::Aucun || self.parente(p).iter().any(|&x| self.personnes[x].don != Don::Aucun);
        let credo = if mage { Credo::Don } else if t.compassion < 48 { Credo::Flammes } else { Credo::Pauvrete };
        let vus = &NOMS.iter().find(|x| x.0 == credo).unwrap().1;
        let Some(nom) = vus.iter().find(|n| !self.evts.iter().any(|e| e.genre == Genre::Foi && e.titre.ends_with(**n))).map(|n| n.to_string()) else { return };
        let cle = match credo { Credo::Pauvrete => "preche_pauvrete", Credo::Flammes => "preche_flammes", Credo::Don => "preche_don" };
        let texte = self.dire(cle, Scene { a: Some(p), l: Some(l), mots: &[("nom", nom.clone())], ..Default::default() });
        let e = self.evt(Genre::Foi, l, 34, format!("{} fonde les {nom}", tp(p)), texte, &[(Role::Acteur, p)], &[malheur]);
        self.heresies.push(Heresie { evt: e, nom, credo, gens: vec![p], depuis: self.date });
        let k = self.heresies.len() - 1;
        for q in self.par_lieu[l].clone() { if q != p && self.disponible(q) && self.heresie_de(q).is_none() && self.ecouterait(q, p, k) && self.alea.pct(30) { self.heresies[k].gens.push(q); } }
    }

    /// Des gens qui disent que l'or est une faute paient l'impôt de mauvais cœur.
    fn peser_sur_les_villages(&mut self, k: usize) {
        if self.heresies[k].credo != Credo::Pauvrete { return; }
        for l in 0..self.lieux.len() {
            let n = self.fideles(&self.heresies[k], l).len() as i32;
            if n >= 4 && self.lieux[l].hameau.is_none() { self.lieux[l].colere = (self.lieux[l].colere + (n / 4).min(3)).min(150); }
        }
    }

    /// Un seigneur, ou un prêtre, trouve que cela suffit.
    fn poursuivre_les_fideles(&mut self, k: usize) {
        let h = self.heresies[k].clone();
        let lieux: Vec<Lid> = (0..self.lieux.len()).filter(|&l| self.fideles(&h, l).len() >= 3).collect();
        if lieux.is_empty() { return; }
        let l = *self.alea.choix(&lieux);
        let Some(d) = self.decideur(self.lieux[l].proprietaire).filter(|&d| !h.gens.contains(&d) && !self.joue(d)) else { return };
        let t = self.personnes[d].traits;
        if t.piete < 48 && !(h.credo == Credo::Pauvrete && t.avidite > 50) { return; }
        let v: Vec<Pid> = self.fideles(&h, l).into_iter().filter(|&p| (self.disponible(p) || self.joue(p) && !self.a_l_ecart(p)) && self.personnes[p].maison.is_none()).collect();
        let (Some(p), Some(q)) = (self.tirer(&v), self.pretre_de(l).filter(|&q| !h.gens.contains(&q))) else { return };
        self.accuser_d_heresie(q, p);
    }
    /// q montre p du doigt : le mois prochain, un juge. Certains préfèrent se renier tout de suite.
    pub(crate) fn accuser_d_heresie(&mut self, q: Pid, p: Pid) -> bool {
        let Some(h) = self.heresie_de(p).cloned() else { return false };
        if self.audiences.iter().any(|a| a.accuse == p) || !self.adulte(p) || p == q { return false; }
        let l = self.personnes[p].lieu;
        if !self.joue(p) && self.personnes[p].traits.courage < 45 && self.alea.pct(55) { self.abjurer(p); return true; }
        let t = self.dire("heresie_accuse", Scene { a: Some(q), b: Some(p), l: Some(l), mots: &[("nom", h.nom)] });
        let e = self.evt(Genre::Proces, l, 20, format!("{} accusé{} d'hérésie", tp(p), self.e(p)), t, &[(Role::Acteur, q), (Role::Evoque, p)], &[h.evt]);
        self.retenir(p, q, -46, e, "une foi montrée du doigt".into());
        self.ouvrir_une_audience(p, q, None, 9, "pour hérésie", e);
        true
    }
    /// p dit tout haut qu'il n'y a jamais cru.
    pub(crate) fn abjurer(&mut self, p: Pid) -> Option<Eid> {
        let k = self.heresies.iter().position(|h| h.gens.contains(&p))?;
        self.heresies[k].gens.retain(|&x| x != p);
        let (nom, evt, l) = (self.heresies[k].nom.clone(), self.heresies[k].evt, self.personnes[p].lieu);
        let t = self.dire("abjurer", Scene { a: Some(p), l: Some(l), mots: &[("nom", nom.clone())], ..Default::default() });
        let e = self.evt(Genre::Foi, l, 12, format!("{} renie les {nom}", tp(p)), t, &[(Role::Acteur, p)], &[evt]);
        for q in self.heresies[k].gens.clone() { if self.personnes[q].lieu == l { self.retenir(q, p, -18, e, "un reniement".into()); } }
        Some(e)
    }

    // ---------- Les torches ----------

    fn chasser_les_mages(&mut self) {
        let bruits: Vec<(Pid, Cid)> = self.idx_rumeurs.iter().filter_map(|(s, &c)| if let Sujet::Mage { qui } = *s { Some((qui, c)) } else { None }).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        for (p, c) in bruits {
            self.des_de("chasser_les_mages", p);
            if !self.vivant(p) || !(self.disponible(p) || self.joue(p) && !self.a_l_ecart(p)) || !self.adulte(p) || self.personnes[p].maison.is_some() || self.asile_de(p).is_some() { continue; }
            let l = self.personnes[p].lieu;
            let foule: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.personnes[q].croyances.contains_key(&c) && self.opinion(q, p) < 15
                && (self.heresie_de(q).is_some_and(|h| h.credo == Credo::Flammes) || self.personnes[q].metier == Metier::Pretre && self.personnes[q].traits.compassion < 42)).collect();
            let elan = match self.coutume(l, Usance::Magie) { 1 => 0, 0 => 1, _ => 3 } * self.au_temps(Air::Foi, 2, 1);
            if foule.is_empty() || !self.alea.pct((1 + 3 * foule.len().min(5) as i32) * elan) { continue; }
            let q = foule.iter().copied().max_by_key(|&q| (self.personnes[q].traits.piete, q)).unwrap();
            if self.joue(p) { if !self.visites.iter().any(|v| v.affaire == Affaire::Purifier) { self.aller_trouver(q, Affaire::Purifier, self.rumeurs[c].evt); } continue; }
            self.lever_les_torches(p, q, c, l);
        }
    }

    /// Une foule, la nuit, devant la porte de p.
    fn lever_les_torches(&mut self, p: Pid, q: Pid, c: Cid, l: Lid) {
        let t = self.dire("torches", Scene { a: Some(q), b: Some(p), l: Some(l), ..Default::default() });
        let us = self.origine_de_la_coutume(l, Usance::Magie).filter(|_| self.coutume(l, Usance::Magie) < 0);
        let causes: Vec<Eid> = [self.rumeurs[c].evt].into_iter().chain(self.heresie_de(q).map(|h| h.evt)).chain(us).collect();
        let e = self.evt(Genre::Foi, l, 28, format!("Les torches devant chez {}", tp(p)), t, &[(Role::Acteur, q), (Role::Victime, p)], &causes);
        self.retenir(p, q, -70, e, "des torches devant la porte".into());
        for x in self.parente(p) { if self.adulte(x) && self.proche(x, p) >= 2 { self.retenir(x, q, -48, e, format!("les torches devant chez {}", tp(p))); } }
        let protege = self.pretre_de(l).filter(|&x| x != q && self.personnes[x].traits.compassion > 55)
            .or_else(|| self.par_lieu[l].iter().copied().find(|&x| x != p && x != q && self.disponible(x) && (self.heresie_de(x).is_some_and(|h| h.credo == Credo::Don) || self.opinion(x, p) > 35 && self.personnes[x].traits.courage > 60)));
        let n = self.alea.i32(0, 99);
        if let Some(x) = protege.filter(|_| n < 45) {
            let s = self.dire("torches_arretees", Scene { a: Some(x), b: Some(p), l: Some(l), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {s}"));
            self.evts[e].acteurs.push((Role::Acteur, x));
            self.personnes[x].evts.push(e);
            self.retenir(p, x, 66, e, "quelqu'un qui s'est mis devant la porte".into());
            return self.reputer(x, Renom::Brave, 30, e);
        }
        let v = self.lieux[l].voisins.clone();
        if n < 78 && !v.is_empty() {
            let vers = *self.alea.elire(&v);
            let s = self.dire("torches_fuite", Scene { a: Some(p), l: Some(vers), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {s}"));
            self.demenager(p, vers);
            self.personnes[p].venu = Some((l, e));
            return;
        }
        let s = self.dire("torches_mort", Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {s}"));
        self.reputer(q, Renom::Cruel, 45, e);
        let cause = self.accorder(p, "brûlé");
        self.mourir(p, format!("{cause} par la foule"), e);
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Devant les torches : quelqu'un s'interpose, le mage s'enfuit, ou il brûle. Un prêtre au grand cœur est là.
    #[test]
    fn les_torches_finissent_de_trois_facons() {
        let mut w = creer(Config { graine: 2, annees: 60, population: 500 });
        w.avancer(24);
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap();
        let v: Vec<Pid> = w.par_lieu[l].iter().copied().filter(|&p| w.disponible(p) && w.adulte(p) && w.personnes[p].maison.is_none()).take(3).collect();
        let (mage, meneur, pretre) = (v[0], v[1], v[2]);
        for q in w.par_lieu[l].clone() { if q != pretre && w.personnes[q].metier == Metier::Pretre { w.personnes[q].metier = Metier::Paysan; } }
        w.personnes[pretre].metier = Metier::Pretre;
        w.personnes[pretre].traits.compassion = 90;
        w.personnes[mage].don = Don::Connu;
        let e = w.evt(Genre::Magie, l, 10, "Un don".into(), String::new(), &[], &[]);
        let c = w.rumeur(Sujet::Mage { qui: mage }, true, e, None, "essai".into());
        let mut vus = [0; 3];
        for _ in 0..60 {
            let mut x = w.clone();
            for _ in 0..vus.iter().sum::<usize>() { x.alea.pct(50); }
            x.lever_les_torches(mage, meneur, c, l);
            vus[if !x.vivant(mage) { 2 } else if x.personnes[mage].lieu != l { 1 } else { 0 }] += 1;
        }
        assert!(vus.iter().all(|&n| n > 0), "arrêtées, fuites, brûlés : {vus:?}");
    }
}
