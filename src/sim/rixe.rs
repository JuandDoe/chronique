//! Ce que la chronique retient des coups échangés dans la bulle. Les coups eux-mêmes sont dans `bulle/combat.rs`.

use super::*;

impl Monde {
    /// a lève la main sur b.
    pub(crate) fn agresser(&mut self, a: Pid, b: Pid) -> Eid {
        let l = self.personnes[b].lieu;
        let causes: Vec<Eid> = self.pire_contre(a, b).map(|s| s.evt).into_iter().collect();
        let t = self.dire("rixe", Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Affront, l, 14 + self.rang(a).max(self.rang(b)) * 6, format!("{} frappe {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b)], &causes);
        self.retenir(b, a, -30, e, "des coups reçus devant tous".into());
        e
    }

    /// Où a frappe b. La haine cherche la tête ; un garde, ou qui a pitié, les jambes ; le métier, le bras qui tient l'arme.
    pub(crate) fn ou_frapper(&self, a: Pid, b: Pid) -> Option<Vise> {
        let t = self.personnes[a].traits;
        if self.opinion(a, b) < -100 { Some(Vise::Tete) } else if self.est_garde(a) || t.compassion > 70 { Some(Vise::Jambes) } else if t.armes > 65 { Some(Vise::Bras) } else { None }
    }

    /// Ajoute ce qui a suivi au récit d'une rixe.
    pub(crate) fn completer_rixe(&mut self, e: Eid, cle: &'static str, a: Pid, b: Pid) {
        let t = self.dire(cle, Scene { a: Some(a), b: Some(b), ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
    }

    /// v meurt des coups de x. Meurtre, ou juste défense : la bulle le sait.
    pub(crate) fn tuer_en_rixe(&mut self, x: Pid, v: Pid, rixe: Eid, meurtre: bool, temoins: &[Pid]) {
        let (l, rang) = (self.personnes[v].lieu, self.rang(v));
        let t = self.dire(if meurtre { "rixe_meurtre" } else { "rixe_defense" }, Scene { a: Some(x), b: Some(v), l: Some(l), ..Default::default() });
        // On peut mourir des coups de quelqu'un qui est mort avant nous.
        let mut acteurs = vec![(if self.vivant(x) { Role::Acteur } else { Role::Evoque }, x), (Role::Victime, v)];
        acteurs.extend(temoins.iter().map(|&q| (Role::Temoin, q)));
        let (genre, poids, titre) = if meurtre { (Genre::Meurtre, 38 + rang * 11, format!("Meurtre {}", dp(v))) } else { (Genre::Duel, 26 + rang * 9, format!("{} meurt en attaquant {}", tp(v), tp(x))) };
        let e = self.evt(genre, l, poids, titre, t, &acteurs, &[rixe]);
        let deuil: Vec<Pid> = self.parente(v).into_iter().filter(|&q| q != x && self.adulte(q) && self.proche(q, v) >= 2).collect();
        if meurtre {
            let c = self.rumeur(Sujet::Meurtre { tueur: x, victime: v }, true, e, None, if temoins.is_empty() { "personne n'a rien vu" } else { "tout s'est passé devant témoins" }.into());
            self.apprendre(x, c, None);
            for &q in temoins { self.apprendre(q, c, None); }
            // On a vu un manteau, un faux nom : on cherche le mauvais homme.
            let couleurs = if let Some(Masque { tenue: Tenue::Couleurs(m), .. }) = self.masque_de(x) { Some(*m) } else { None };
            if let Some(m) = couleurs.filter(|_| !temoins.is_empty()) { self.accuser_les_couleurs(x, v, m, e); }
            if !temoins.is_empty() { self.reputer(x, Renom::Cruel, 50, e); if self.vivant(x) && self.personnes[x].maison.is_none() { self.mettre_a_prix(x, e, 30); } }
            // Quelqu'un d'honnête ira le dire.
            if self.joue(x) {
                let juste = temoins.iter().copied().filter(|&q| self.adulte(q) && self.vivant(q) && !self.dupe(q, x) && self.personnes[q].traits.honneur > 45).max_by_key(|&q| (self.personnes[q].traits.honneur, q));
                if let Some(q) = juste { self.aller_trouver(q, Affaire::Justice, e); }
            }
        } else {
            for &q in &deuil { self.retenir(q, x, if self.proche(q, v) == 3 { -50 } else { -30 }, e, format!("la mort {}", dp(v))); }
        }
        let cause = self.accorder(v, if meurtre { "battu à mort" } else { "tué dans une rixe" });
        if self.vivant(x) { self.ensanglanter(x, v, e); }
        self.mourir(v, cause, e);
        if meurtre && temoins.iter().all(|&q| self.dupe(q, x)) { self.laisser_un_mystere(x, v, e, false); }
    }

    /// a panse b, qui perdait son sang.
    pub(crate) fn secourir(&mut self, a: Pid, b: Pid, rixe: Option<Eid>) {
        let l = self.personnes[b].lieu;
        let t = self.dire("secours", Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = rixe.into_iter().collect();
        let e = self.evt(Genre::Reconciliation, l, 12 + self.rang(b) * 5, format!("{} secourt {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Victime, b)], &causes);
        self.retenir(b, a, 45, e, "une vie sauvée".into());
    }

    // ---------- Aller trouver le joueur ----------

    pub(super) fn aller_trouver(&mut self, qui: Pid, affaire: Affaire, evt: Eid) {
        if !self.visites.iter().any(|v| v.qui == qui) { self.visites.push(Visite { qui, affaire, evt }); }
    }

    /// Chaque mois, ceux qui ont une dette ou une rancune envers le joueur se décident, ou pas.
    pub(crate) fn penser_au_joueur(&mut self) {
        let Some(j) = self.joueur.filter(|&j| self.vivant(j)) else { return };
        for p in self.vivants.clone() {
            if p == j || !self.adulte(p) || self.age(p) > 65 || self.a_l_ecart(p) || self.poursuit(p, j) || self.ennemi_de(p).is_some_and(|k| k.cible == j) || self.date - self.personnes[p].derniere_action < 18 { continue; }
            let q = &self.personnes[p];
            let Some(s) = q.souvenirs.iter().filter(|s| s.cible == j).max_by_key(|s| self.poids_actuel(s).abs()).cloned() else { continue };
            let n = self.poids_actuel(&s);
            let affaire = if n >= 30 { Affaire::Remercier } else if n <= -45 && q.traits.courage > 45 { Affaire::Venger } else { continue };
            if !self.alea.sur10k(if n > 0 { 900 } else { 250 }) { continue; }
            self.personnes[p].derniere_action = self.date;
            self.aller_trouver(p, affaire, s.evt);
        }
    }

    /// La rencontre a lieu. Si elle fait partie d'un projet, elle en devient le dernier pas.
    pub(crate) fn se_presenter(&mut self, gens: &[Pid], b: Pid, l: Lid, affaire: Affaire, cause: Option<Eid>) -> Eid {
        let a = gens[0];
        let (cle, genre, titre) = match affaire {
            Affaire::Piller => ("visite_piller", Genre::Affront, format!("Des brigands {}", al(l))),
            Affaire::Venger => ("visite_venger", Genre::Affront, format!("{} retrouve {}", tp(a), tp(b))),
            Affaire::Justice => ("visite_justice", Genre::Proces, format!("On vient chercher {}", tp(b))),
            Affaire::Prime => ("visite_prime", Genre::Affront, format!("{} veut la tête {}", tp(a), dp(b))),
            Affaire::Reclamer => ("visite_reclamer", Genre::Relique, format!("{} vient réclamer sa lame à {}", tp(a), tp(b))),
            Affaire::Defi => ("visite_defi", Genre::Affront, format!("{} jette son gant à {}", tp(a), tp(b))),
            Affaire::Citer => ("visite_citer", Genre::Proces, format!("{} convoque {} devant le juge", tp(a), tp(b))),
            Affaire::Doleances => ("visite_doleances", Genre::Affront, format!("{} parle pour le village", tp(a))),
            Affaire::Quemander => ("visite_quemander", Genre::Dette, format!("{} demande un prêt à {}", tp(a), tp(b))),
            Affaire::Questionner => ("visite_questionner", Genre::Enquete, format!("{} interroge {}", tp(a), tp(b))),
            Affaire::Debaucher => ("visite_debaucher", Genre::Mercenaire, format!("{} a une offre pour {}", tp(a), tp(b))),
            Affaire::Pacte => ("visite_pacte", Genre::Alliance, format!("{} vient parler à {}", tp(a), tp(b))),
            Affaire::Appel => ("visite_appel", Genre::Alliance, format!("{} rappelle à {} ce qui fut juré", tp(a), tp(b))),
            Affaire::Voiles => ("mer_raid", Genre::Mer, format!("Les gens de la mer {}", al(l))),
            Affaire::Besogne => ("visite_besogne", Genre::Guilde, format!("On a payé pour {}", tp(b))),
            Affaire::Retour => ("visite_retour", Genre::Ennemi, format!("{} revient chercher {}", tp(a), tp(b))),
            Affaire::Purifier => ("visite_purifier", Genre::Foi, format!("Des torches pour {}", tp(b))),
            Affaire::Recouvrer => ("visite_recouvrer", Genre::Dette, format!("{} vient réclamer de l'or à {}", tp(a), tp(b))),
            Affaire::Remercier => ("visite_remercier", Genre::Reconciliation, format!("{} n'a pas oublié {}", tp(a), tp(b))),
        };
        let mut causes: Vec<Eid> = cause.into_iter().collect();
        let k = self.projets.iter().position(|k| k.qui == a && k.cible == Some(b));
        causes.extend(k.map(|k| self.projets[k].evt));
        let t = self.dire(cle, Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let mut acteurs: Vec<(Role, Pid)> = gens.iter().map(|&p| (Role::Acteur, p)).collect();
        acteurs.push((Role::Evoque, b));
        let e = self.evt(genre, l, if affaire == Affaire::Piller { 20 } else { 24 }, titre, t, &acteurs, &causes);
        if let Some(k) = k { self.projets[k].evt = e; }
        e
    }

    /// b paie pour que a s'en tienne là.
    pub(crate) fn acheter_la_paix(&mut self, a: Pid, b: Pid, n: i64, e: Eid) {
        let m = self.pire_contre(a, b).map_or("une vieille affaire".into(), |s| s.motif);
        let l = self.evts[e].lieu;
        let t = self.dire("prix_du_sang", Scene { a: Some(a), b: Some(b), mots: &[("m", m), ("n", n.to_string())], ..Default::default() });
        self.evt(Genre::Reconciliation, l, 22, format!("{} paie sa dette à {}", tp(b), tp(a)), t, &[(Role::Acteur, a), (Role::Acteur, b)], &[e]);
        for s in self.personnes[a].souvenirs.iter_mut().filter(|s| s.cible == b && s.poids < 0) { s.poids /= 4; }
        self.projets.retain(|k| !(k.qui == a && k.cible == Some(b)));
    }

    /// b n'a pas de quoi payer : `n` pièces tout de suite, et le reste devient une dette comme une autre.
    pub(crate) fn devoir_le_sang(&mut self, a: Pid, b: Pid, n: i64, du: i64, motif: String, causes: &[Eid]) {
        let l = self.personnes[b].lieu;
        let n = self.payer(Bourse::Personne(b), Bourse::Personne(a), n);
        let t = self.dire("sang_du", Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("m", motif), ("du", du.to_string())] });
        let evt = self.evt(Genre::Dette, l, 16 + self.rang(a).max(self.rang(b)) * 4, format!("{} doit le prix du sang à {}", tp(b), tp(a)), t, &[(Role::Acteur, b), (Role::Acteur, a)], causes);
        for s in self.personnes[a].souvenirs.iter_mut().filter(|s| s.cible == b && s.poids < 0) { s.poids /= if n > 0 { 4 } else { 3 }; }
        self.projets.retain(|k| !(k.qui == a && k.cible == Some(b)));
        self.dettes.push(Dette { de: Compte::de(b), a: Compte::de(a), du, quand: self.date + 12, gage: Gage::Parole, relances: 0, labeur: false, evt });
    }

    /// a a défendu b contre ceux de l'événement e.
    pub(crate) fn defendre(&mut self, a: Pid, b: Pid, e: Eid) {
        self.completer_rixe(e, "defendre", a, b);
        if !self.evts[e].acteurs.iter().any(|x| x.1 == a) { self.evts[e].acteurs.push((Role::Evoque, a)); self.personnes[a].evts.push(e); }
        self.retenir(b, a, 40, e, "un coup de main contre des brigands".into());
    }

    // ---------- Les défaites ----------

    /// b y laisse un bras ou une jambe.
    pub(crate) fn mutiler(&mut self, a: Pid, b: Pid, e: Eid, membre: &str) {
        self.evts[e].texte.push_str(&format!(" {} y laisse {} {membre}.", tp(b), if membre.starts_with("jambe") { "sa" } else { "son" }));
        if let Some(k) = MEMBRES_PERDABLES.iter().position(|&m| m == membre) { self.personnes[b].membres[k] = Moignon::Perdu; }
        self.retenir(b, a, -65, e, format!("un{} {membre} perdu{0}", if membre.starts_with("jambe") { "e" } else { "" }));
    }
    pub(crate) fn a_du_sang_sur_les_mains(&self, p: Pid) -> bool { self.personnes[p].evts.iter().any(|&e| self.evts[e].genre == Genre::Meurtre && self.date - self.evts[e].date < 120 && self.evts[e].acteurs.contains(&(Role::Acteur, p))) }

    fn scene_a_deux(&mut self, cle: &'static str, genre: Genre, poids: i32, a: Pid, b: Pid, verbe: &str, l: Lid, cause: Option<Eid>) -> Eid {
        let t = self.dire(cle, Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = cause.into_iter().collect();
        self.evt(genre, l, poids, format!("{} {verbe} {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Evoque, b)], &causes)
    }
    pub(crate) fn recueillir(&mut self, q: Pid, p: Pid, l: Lid, cause: Option<Eid>) {
        let e = self.scene_a_deux("recueillir", Genre::Reconciliation, 14, q, p, "recueille", l, cause);
        self.retenir(q, p, 15, e, "des nuits passées à veiller".into());
    }
    pub(crate) fn emprisonner(&mut self, p: Pid, m: Mid, l: Lid, cause: Option<Eid>) -> Eid {
        let t = self.dire("cachot", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = cause.into_iter().collect();
        let e = self.evt(Genre::Proces, l, 20, format!("{} au cachot {}", tp(p), al(l)), t, &[(Role::Evoque, p)], &causes);
        self.lier_maison(e, m);
        e
    }
    pub(crate) fn enlever(&mut self, x: Pid, p: Pid, l: Lid, cause: Option<Eid>) -> Eid { self.scene_a_deux("enlever", Genre::Affront, 22, x, p, "enlève", l, cause) }
    pub(crate) fn defier(&mut self, p: Pid, x: Pid, l: Lid, cause: Eid) { let e = self.scene_a_deux("defier", Genre::Duel, 22, p, x, "défie", l, Some(cause)); self.reputer(p, Renom::Brave, 15, e); }
    pub(crate) fn delivrer(&mut self, q: Pid, p: Pid, l: Lid, cause: Eid) { let e = self.scene_a_deux("delivrer", Genre::Amitie, 24, q, p, "délivre", l, Some(cause)); self.reputer(q, Renom::Brave, 20, e); }
    pub(crate) fn s_evader(&mut self, p: Pid, x: Pid, l: Lid, cause: Eid) {
        let e = self.scene_a_deux("evasion", Genre::Affront, 24, p, x, "échappe à", l, Some(cause));
        self.retenir(x, p, -20, e, "une évasion".into());
    }

    // ---------- Les compagnons ----------

    /// a rapporte la preuve que la route est libre, et touche sa prime.
    pub(crate) fn nettoyer_la_route(&mut self, a: Pid, l: Lid, vers: Lid, bande: Eid) {
        let t = self.dire("prime", Scene { a: Some(a), l: Some(l), mots: &[("vers", dl(vers))], ..Default::default() });
        let e = self.evt(Genre::Duel, l, 20, format!("{} chasse les brigands de la route {}", tp(a), dl(vers)), t, &[(Role::Acteur, a)], &[bande]);
        self.reputer(a, Renom::Brave, 25, e);
        for q in self.par_lieu[l].clone() { if self.adulte(q) && self.alea.pct(30) { self.retenir(q, a, 12, e, "une route plus sûre".into()); } }
    }

    /// Ce que b doit à a, s'il lui doit quelque chose.
    pub(crate) fn dette(&self, b: Pid, a: Pid) -> Option<Eid> { self.personnes[b].souvenirs.iter().filter(|s| s.cible == a && self.poids_actuel(s) >= 30).max_by_key(|s| s.poids).map(|s| s.evt) }

    /// b suit désormais a.
    pub(crate) fn accompagner(&mut self, b: Pid, a: Pid, l: Lid) {
        if self.personnes[b].lieu != l { self.placer(b, l); }
        let causes: Vec<Eid> = self.dette(b, a).into_iter().collect();
        let t = self.dire(if causes.is_empty() { "suivre_or" } else { "suivre_dette" }, Scene { a: Some(b), b: Some(a), l: Some(l), ..Default::default() });
        self.evt(Genre::Amitie, l, 18, format!("{} suit {}", tp(b), tp(a)), t, &[(Role::Acteur, b), (Role::Acteur, a)], &causes);
        self.visites.retain(|v| v.qui != b);
    }

    /// Deux compagnons de route deviennent amis.
    pub(crate) fn fraterniser(&mut self, a: Pid, b: Pid) -> bool { self.lien_avec(a, b).is_none() && self.nouer(a, b, true, "fraternite", vec![]) }
    /// q est mort en suivant p.
    pub(crate) fn pleurer_un_compagnon(&mut self, q: Pid, p: Pid, bande: &[Pid]) {
        let Some(e) = self.personnes[q].evt_mort else { return };
        let siens: Vec<Pid> = self.parente(q).into_iter().filter(|&k| k != p && self.proche(k, q) >= 2).collect();
        for k in siens { let n = if self.proche(k, q) == 3 { -48 } else { -25 }; self.retenir(k, p, n, e, format!("la mort {}, loin de chez {}", dp(q), if self.femme(q) { "elle" } else { "lui" })); }
        for &k in bande { if self.opinion(k, q) > 20 { self.retenir(k, p, -10, e, format!("la mort {}", dp(q))); } }
    }
    /// p tranche une dispute entre a et b.
    pub(crate) fn trancher_dispute(&mut self, p: Pid, a: Pid, b: Pid, l: Lid, pour_a: bool) -> Eid {
        let t = self.dire(if pour_a { "arbitrage_bande" } else { "dos_a_dos" }, Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = self.pire_contre(b, a).map(|s| s.evt).into_iter().collect();
        self.evt(Genre::Affront, l, 8, format!("{} se dispute avec {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b), (Role::Evoque, p)], &causes)
    }
    pub(crate) fn mener_a_bon_port(&mut self, p: Pid, q: Pid, l: Lid) {
        let t = self.dire("escorte", Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Reconciliation, l, 12, format!("{} mène {} à bon port", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &[]);
        self.retenir(q, p, 20, e, "une route sans encombre".into());
    }

    /// a laisse b à terre et s'en va.
    pub(crate) fn abandonner(&mut self, a: Pid, b: Pid, l: Lid) {
        let t = self.dire("abandon", Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = self.dernier_evt(b, Genre::Amitie).into_iter().collect();
        let e = self.evt(Genre::Affront, l, 18, format!("{} abandonne {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Evoque, b)], &causes);
        self.retenir(b, a, -55, e, "un abandon".into());
    }

    /// Le joueur est mort, et reprend la vie de celui qui l'accompagnait.
    pub(crate) fn devenir(&mut self, p: Pid) {
        self.joueur = Some(p);
        self.visites.clear();
        // Ce qu'il voulait, c'est désormais au joueur d'en décider.
        self.projets.retain(|k| k.qui != p);
    }
}

impl Monde {
    /// p meurt de plaies dont plus personne ne répond.
    pub(crate) fn succomber(&mut self, p: Pid, l: Lid) {
        let t = self.dire("succombe", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Mort, l, [9, 12, 26, 44, 50][self.rang(p) as usize], format!("{} succombe à ses blessures", tp(p)), t, &[(Role::Victime, p)], &[]);
        let cs = if self.femme(p) { "morte de ses blessures" } else { "mort de ses blessures" };
        self.mourir(p, cs.into(), e);
    }
}
