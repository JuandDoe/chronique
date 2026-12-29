//! Les usages d'un village : qui hérite, si l'on se bat, ce qu'on fait des mages, des étrangers et du sang versé.
//! Rien n'est écrit d'avance : chaque chose qui arrive fait pencher un peu, et un jour on ne fait plus comme avant.
//!
//! Repères : Les usages d'un village (`Usance`, `Pli`, `coutume()`) : héritage, duel, mages, étrangers, sang ; ce qui les fait pencher (`lecon()`), ce qu'ils changent.

use super::*;

/// Passé cette pente, un usage est tenu ; il faut redescendre bien plus bas pour qu'on l'oublie.
const TENU: i32 = 40;
const OUBLIE: i32 = 14;

impl Monde {
    /// Ce qu'on tient pour juste ici : 1, -1, ou 0 quand chacun fait à son idée. Un hameau suit le village d'où part sa route.
    pub fn coutume(&self, l: Lid, u: Usance) -> i32 { self.lieux[self.village_de(l)].moeurs[u as usize].tenu }
    pub fn origine_de_la_coutume(&self, l: Lid, u: Usance) -> Option<Eid> { self.lieux[self.village_de(l)].moeurs[u as usize].evt }
    fn village_de(&self, l: Lid) -> Lid { self.lieux[l].hameau.as_ref().map_or(l, |h| h.entre.0) }

    /// Chaque village a déjà ses habitudes quand l'histoire commence.
    pub(super) fn premieres_moeurs(&mut self) {
        for l in 0..self.lieux.len() { for u in Usance::TOUTES {
            self.des("premieres_moeurs", l as u64);
            let n = self.alea.i32(-60, 60);
            let tenu = if n.abs() >= TENU { n.signum() } else { 0 };
            self.lieux[l].moeurs[u as usize] = Pli { pente: n, tenu, ..Default::default() };
        } }
    }

    /// Ce qui s'est passé ce mois-ci, et ce que les gens en ont pensé.
    pub(super) fn vie_des_moeurs(&mut self) {
        for e in std::mem::replace(&mut self.evts_juges, self.evts.len())..self.evts.len() {
            for (u, n) in self.lecon(e) { self.pencher(self.evts[e].lieu, u, n, e); }
        }
        if self.date.rem_euclid(12) == 5 { self.deteindre(); }
        for l in 0..self.lieux.len() { self.des("vie_des_moeurs", l as u64); if self.alea.sur10k(12) { self.imposer_les_siennes(l); } }
    }

    /// Ce qu'un événement apprend à un village.
    fn lecon(&self, e: Eid) -> Vec<(Usance, i32)> {
        let x = &self.evts[e];
        let dit = |m: &str| x.titre.contains(m);
        match x.genre {
            // Un beau combat se raconte. Un mort, on le porte.
            Genre::Duel if dit(" en duel") => vec![(Usance::Duel, -11)],
            Genre::Duel => vec![(Usance::Duel, 6)],
            Genre::Foi if dit("Les torches devant") => vec![(Usance::Magie, if x.acteurs.iter().filter(|a| a.0 == Role::Acteur).count() > 1 { 16 } else { -9 })],
            Genre::Magie if dit("terre maudite") => vec![(Usance::Magie, -40)],
            Genre::Magie if dit(" le feu sur ") => vec![(Usance::Magie, -16)],
            Genre::Magie if dit(" par le don") => vec![(Usance::Magie, 18)],
            Genre::Folie => vec![(Usance::Magie, -40)],
            // On se lasse de la corde, et l'on se lasse aussi de ne jamais la voir.
            Genre::Proces if x.titre.starts_with("Exécution") => vec![(Usance::Sang, 13)],
            Genre::Meurtre => vec![(Usance::Sang, -7)],
            Genre::Enfance if dit(" se disputent un héritage") => vec![(Usance::Heritage, 12)],
            Genre::Enfance if dit(" partagent les champs") => vec![(Usance::Heritage, -8)],
            Genre::Enfance if dit(" partagent") => vec![(Usance::Heritage, 8)],
            Genre::Mercenaire if dit(" à sac") => vec![(Usance::Etranger, -28)],
            Genre::Mer if dit("Les gens de la mer") => vec![(Usance::Etranger, -22)],
            Genre::Peste if dit("La peste") || dit("La grande peste") => vec![(Usance::Etranger, -14)],
            Genre::Matiere if dit(" rapporte ") => vec![(Usance::Etranger, 10)],
            Genre::Foire => vec![(Usance::Etranger, 2)],
            // Celui qui s'installe est l'étranger d'hier.
            Genre::Fondation if dit(" s'installe ") => vec![(Usance::Etranger, 2)],
            _ => vec![],
        }
    }

    fn pencher(&mut self, l: Lid, u: Usance, n: i32, e: Eid) {
        let l = self.village_de(l);
        let p = &mut self.lieux[l].moeurs[u as usize];
        p.pente = (p.pente + n).clamp(-100, 100);
        p.traces.retain(|t| t.1 == (n > 0));
        p.traces.push((e, n > 0));
        if p.traces.len() > 4 { p.traces.remove(0); }
        self.changer_d_usage(l, u);
    }

    fn changer_d_usage(&mut self, l: Lid, u: Usance) {
        let p = &self.lieux[l].moeurs[u as usize];
        let neuf = if p.pente >= TENU { 1 } else if p.pente <= -TENU { -1 } else if p.pente.abs() < OUBLIE || p.pente.signum() != p.tenu { 0 } else { p.tenu };
        if neuf == p.tenu { return; }
        let mut causes: Vec<Eid> = p.traces.iter().map(|t| t.0).collect();
        // Rien de neuf ne l'a chassé : il s'est perdu, depuis ce qui l'avait fait naître.
        if causes.is_empty() { causes.extend(p.evt); }
        // Une vieille habitude dont personne ne sait plus l'origine s'en va sans qu'on l'écrive.
        if causes.is_empty() { let p = &mut self.lieux[l].moeurs[u as usize]; (p.tenu, p.evt) = (neuf, None); return; }
        let t = self.dire(u.cle(neuf), Scene { l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Coutume, l, if neuf == 0 { 14 } else { 26 }, u.titre(neuf, &al(l)), t, &[], &causes);
        let p = &mut self.lieux[l].moeurs[u as usize];
        (p.tenu, p.evt) = (neuf, Some(e));
        p.traces.clear();
    }

    /// Une fois l'an, chaque village déteint un peu sur ceux où ses gens sont passés. Ce que personne ne nourrit s'use, bien plus lentement.
    fn deteindre(&mut self) {
        let use_ = self.date.div_euclid(12) % 4 == 0;
        let avant: Vec<[i32; 5]> = self.lieux.iter().map(|x| [0, 1, 2, 3, 4].map(|k| x.moeurs[k].tenu)).collect();
        for l in 0..self.lieux.len() {
            if self.lieux[l].hameau.is_some() { continue; }
            for u in Usance::TOUTES {
                let autour: i32 = self.lieux[l].voisins.iter().filter(|&&v| self.venus_de(v, l) > 5).map(|&v| avant[v][u as usize]).sum();
                let p = &mut self.lieux[l].moeurs[u as usize];
                p.pente = (p.pente - if use_ { p.pente.signum() } else { 0 } + autour.signum()).clamp(-100, 100);
                self.changer_d_usage(l, u);
            }
        }
        self.passages.values_mut().for_each(|n| *n = 0);
    }

    /// Le seigneur vient d'ailleurs, et l'on y fait autrement.
    fn imposer_les_siennes(&mut self, l: Lid) {
        let m = self.lieux[l].proprietaire;
        let siege = self.maisons[m].siege;
        let Some(c) = self.maisons[m].chef.filter(|&c| self.vivant(c) && !self.joue(c) && siege != l && self.lieux[l].hameau.is_none() && self.lieux[l].tenure.is_none()) else { return };
        let v: Vec<Usance> = Usance::TOUTES.into_iter().filter(|&u| self.coutume(siege, u) != 0 && self.coutume(siege, u) != self.coutume(l, u)).collect();
        if v.is_empty() { return; }
        let u = *self.alea.choix(&v);
        self.imposer_un_usage(c, l, u, self.coutume(siege, u));
    }

    /// p décide pour tout le village. On obéit ; on n'oublie pas.
    pub(crate) fn imposer_un_usage(&mut self, p: Pid, l: Lid, u: Usance, sens: i32) -> Eid {
        let l = self.village_de(l);
        let vieux = &self.lieux[l].moeurs[u as usize];
        let contre = vieux.tenu != 0;
        let mut causes: Vec<Eid> = vieux.evt.into_iter().collect();
        // Ce qu'il impose vient de chez lui, ou de la terre qu'il tient.
        if let Some(siege) = self.personnes[p].maison.map(|m| self.maisons[m].siege) { causes.extend(self.origine_de_la_coutume(siege, u)); }
        if let Some(fief) = self.fief_de(p) { causes.extend(self.lieux[fief].tenure.as_ref().map(|t| t.origine)); }
        causes.extend(self.lieux[l].ancien.map(|x| x.1));
        causes.sort_unstable();
        causes.dedup();
        let t = format!("{} {}", self.dire("usage_impose", Scene { a: Some(p), l: Some(l), ..Default::default() }), self.dire(u.cle(sens), Scene { l: Some(l), ..Default::default() }));
        let e = self.evt(Genre::Coutume, l, 30, format!("{} change les usages {}", tp(p), dl(l)), t, &[(Role::Acteur, p)], &causes);
        self.lieux[l].moeurs[u as usize] = Pli { pente: sens * (TENU + 10), tenu: sens, evt: Some(e), traces: vec![] };
        self.lieux[l].colere = (self.lieux[l].colere + if contre { 35 } else { 15 }).min(150);
        self.lieux[l].malheur = Some(e);
        for q in self.par_lieu[l].clone() { if q != p && self.adulte(q) && self.personnes[q].traits.honneur > 55 { self.retenir(q, p, if contre { -22 } else { -10 }, e, "un usage changé sans rien demander".into()); } }
        e
    }

    // ---------- Ce que cela change ----------

    /// Né ailleurs, et venu vivre ou passer ici.
    pub fn etranger(&self, p: Pid) -> bool { let q = &self.personnes[p]; q.maison.is_none() && (self.joue(p) || q.venu.is_some_and(|v| v.0 != q.lieu)) }

    /// Chez ceux qui partagent, chacun des enfants de p a sa part ; ce qui ne tombe pas juste reste à l'aîné.
    pub(super) fn partager_entre_tous(&mut self, p: Pid, l: Lid, mort: Eid) {
        if self.personnes[p].maison.is_some() || self.coutume(l, Usance::Heritage) <= 0 || self.testaments.iter().any(|t| t.0 == p) { return; }
        let Some(h) = self.prefere(p) else { return };
        let v: Vec<Pid> = self.personnes[p].enfants.iter().copied().filter(|&c| c != h && self.vivant(c) && self.personnes[c].maison.is_none()).collect();
        let n = v.len() as i64 + 1;
        let (or, terres) = (self.personnes[p].or() / n, self.personnes[p].terres / n);
        if v.is_empty() || or == 0 && self.personnes[p].terres == 0 { return; }
        for &c in &v {
            self.payer(Bourse::Personne(p), Bourse::Personne(c), or);
            self.personnes[p].terres -= terres;
            self.personnes[c].terres = (self.personnes[c].terres + terres).min(8);
        }
        // Un champ coupé en trois ne nourrit plus personne, et cela aussi se remarque.
        if self.personnes[p].terres > 0 && n > 2 {
            let t = self.dire("champs_partages", Scene { a: Some(h), b: Some(p), l: Some(l), ..Default::default() });
            let mut ac = vec![(Role::Evoque, p), (Role::Acteur, h)];
            ac.extend(v.iter().map(|&c| (Role::Acteur, c)));
            let causes: Vec<Eid> = [mort].into_iter().chain(self.origine_de_la_coutume(l, Usance::Heritage)).collect();
            self.evt(Genre::Enfance, l, 12, format!("Les enfants {} partagent les champs", dp(p)), t, &ac, &causes);
        }
    }

    /// Là où le duel est défendu, qui a tué doit répondre.
    pub(super) fn repondre_d_un_duel(&mut self, g: Pid, v: Pid, l: Lid, e: Eid) {
        if self.coutume(l, Usance::Duel) >= 0 { return; }
        let proche = self.parente(v).into_iter().filter(|&q| q != g && self.disponible(q) && self.proche(q, v) >= 2).max_by_key(|&q| (self.proche(q, v), q));
        if let Some(q) = proche { self.ouvrir_une_audience(g, q, None, 8, "pour un duel", e); }
    }

    /// Ce qu'il en coûte ici de racheter un mort, si l'usage le permet et que l'accusé a de quoi.
    pub(crate) fn prix_du_sang(&self, a: &Audience) -> Option<(Bourse, i64)> {
        let meurtre = a.pourquoi == "pour un duel" || a.rumeur.is_some_and(|r| matches!(self.rumeurs[r].sujet, Sujet::Meurtre { .. }));
        if !meurtre || self.coutume(a.lieu, Usance::Sang) <= 0 || !self.vivant(a.plaignant) { return None; }
        let prix = 10 + self.rang(a.accuse) as i64 * 15;
        let b = self.personnes[a.accuse].maison.map_or(Bourse::Personne(a.accuse), Bourse::Maison);
        (self.solde(b) >= prix).then_some((b, prix))
    }
    /// De l'or sur la table, devant tout le monde. Les vivants s'en contentent, à peu près.
    pub(crate) fn payer_le_sang(&mut self, a: &Audience, mut causes: Vec<Eid>) -> bool {
        let Some((b, prix)) = self.prix_du_sang(a) else { return false };
        let (p, q) = (a.accuse, a.plaignant);
        self.payer(b, Bourse::Personne(q), prix);
        causes.extend(self.origine_de_la_coutume(a.lieu, Usance::Sang));
        let t = self.dire("sang_rachete", Scene { a: Some(p), b: Some(q), l: Some(a.lieu), mots: &[("n", mercenaires::or(prix))] });
        self.evt(Genre::Proces, a.lieu, 24 + self.rang(p) * 6, format!("{} paie le prix du sang", tp(p)), t, &[(Role::Acteur, p), (Role::Evoque, q)], &causes);
        self.audiences.retain(|x| x.accuse != p);
        if self.joue(p) { self.visites.retain(|v| !matches!(v.affaire, Affaire::Justice | Affaire::Citer)); }
        self.solder_sa_tete(p, a.lieu);
        for x in self.parente(q).into_iter().chain([q]) { for s in self.personnes[x].souvenirs.iter_mut().filter(|s| s.cible == p && s.poids < 0) { s.poids /= 2; } }
        true
    }
}
