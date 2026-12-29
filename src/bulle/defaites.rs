//! Perdre n'est pas la fin : le cachot, les brigands qui vous gardent, ou une porte qui s'ouvre.

use super::*;

/// Comment on est tombé, pour savoir où l'on se réveillera.
#[derive(Clone, Debug)]
pub(super) struct Defaite { par: Pid, bande: Vec<Pid>, affaire: Option<Affaire>, evt: Eid, commence: bool }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Geole { Cachot, Mine, Brigands }

/// Le joueur n'est plus libre. Chaque nuit enlève un mois à sa peine.
#[derive(Clone, Copy, Debug)]
pub struct Captivite { pub geole: Geole, pub par: Pid, pub mois: i32, pub somme: i64, pub(super) evt: Eid,
    /// La grille est ouverte, mais on n'est pas dehors.
    pub en_fuite: bool }

impl Bulle {
    /// Retient qui nous a mis à terre, au moment où l'on tombe.
    pub(super) fn retenir_la_defaite(&mut self, par: Option<Pid>) {
        self.defaite = par.map(|a| {
            let q = self.querelle(a, self.moi).map(|n| &self.querelles[n]);
            Defaite { par: a, bande: self.camp(a), affaire: self.affaire_de(a), evt: q.map_or(0, |q| q.evt), commence: q.is_some_and(|q| q.a.contains(&self.moi)) }
        });
    }

    /// Les yeux se rouvrent. Où est-on ? Appelé en toute fin de tic, car on peut y changer de lieu.
    pub(super) fn se_reveiller(&mut self) {
        if !std::mem::take(&mut self.reveil) { return; }
        let (Some(i), d) = (self.indice(self.moi), self.defaite.take()) else { return };
        if let Some(k) = self.captif.as_mut().filter(|k| k.en_fuite) {
            (k.en_fuite, k.mois) = (false, k.mois + 2);
            let mine = k.geole == Geole::Mine;
            if let Some(i) = self.indice(self.moi) { self.corps[i].sante.saigne = 0; self.corps[i].sante.guerir(15); }
            self.finir_la_revolte(false);
            return self.noter(if mine { "Le noir, encore, et un fer plus lourd. On a compté ceux qui restaient. Deux mois de plus." } else { "La paille, encore. La grille a un cadenas neuf. Deux mois de plus." }.into());
        }
        if self.etre_pris() { return; }
        let cause = d.as_ref().map(|d| d.evt).filter(|&e| e > 0);
        let seul = !self.corps.iter().enumerate().any(|(k, c)| c.qui != self.moi && self.guide(c.qui) && !self.sonne(k));
        let village = self.route.is_none();
        if let Some(d) = d.filter(|d| seul && self.w.vivant(d.par) && !self.guide(d.par)) {
            if d.affaire == Some(Affaire::Piller) && self.alea.pct(45) { return self.etre_enleve(d); }
            if d.affaire == Some(Affaire::Prime) { self.w.livrer(d.par, self.moi, self.lieu, cause); }
            if matches!(d.affaire, Some(Affaire::Justice | Affaire::Prime)) || village && d.commence && self.alea.pct(70) { return self.etre_jete_au_cachot(d); }
        }
        if seul && self.alea.pct(70)
            && village {
                // Quelqu'un de bon, qui ne nous en veut pas, et qui habite ici.
                let bon = self.corps.iter().filter(|c| c.qui != self.moi && self.habite_ici(c.qui) && c.sante.sonne == 0 && self.w.adulte(c.qui) && self.w.personnes[c.qui].maison.is_none() && self.w.personnes[c.qui].traits.compassion > 50 && self.w.opinion(c.qui, self.moi) > -10)
                    .map(|c| c.qui).max_by_key(|&q| (self.w.opinion(q, self.moi), q));
                if let Some(q) = bon {
                    let b = self.logis(q);
                    (self.corps[i].x, self.corps[i].y) = Self::repere(self.moi, self.plan.batiments[b].porte);
                    self.corps[i].sante.saigne = 0;
                    self.corps[i].sante.guerir(15);
                    self.w.recueillir(q, self.moi, self.lieu, cause);
                    let t = format!("{} t'a porté{} jusque chez {}. Tu dors un jour entier sous une couverture.", self.w.nom(q), self.w.e(self.moi), if self.w.femme(q) { "elle" } else { "lui" });
                    self.noter(t);
                    self.dormir(i);
                    self.rassasier();
                    self.parole = Some((q, "« Mange. Tu me remercieras quand tu tiendras debout. »".into(), self.tic));
                    return;
                }
            }
        self.noter("Tu rouvres les yeux.".into());
    }

    // ---------- Être pris ----------

    /// Les compagnons tombés avec nous sont emmenés aussi ; ils seront libres avant nous.
    pub(super) fn relever_les_siens(&mut self) {
        for q in self.les_miens() { if let Some(k) = self.indice(q) { let s = &mut self.corps[k].sante; (s.sonne, s.saigne) = (0, 0); s.guerir(10); } }
    }

    pub(super) fn se_rendre(&mut self, par: Pid, bande: Vec<Pid>, affaire: Affaire, evt: Eid) { self.etre_jete_au_cachot(Defaite { par, bande, affaire: Some(affaire), evt, commence: false }); }
    fn etre_jete_au_cachot(&mut self, d: Defaite) { self.etre_jete_au_cachot_de(self.w.lieux[self.lieu].proprietaire, Some(d)); }

    pub(super) fn etre_jete_au_cachot_de(&mut self, m: Mid, d: Option<Defaite>) {
        let (siege, moi) = (self.w.maisons[m].siege, self.moi);
        let cause = d.as_ref().map(|d| d.evt).or(self.bataille.as_ref().map(|b| b.champ.evt)).filter(|&e| e > 0);
        self.relever_les_siens();
        self.commerce.perdre();
        let sang = self.w.a_du_sang_sur_les_mains(moi);
        let tete = self.w.prix_de_sa_tete(moi);
        let (mois, somme) = if sang { (18, 40) } else { (4, 12) };
        let (mois, somme) = (mois.max((tete / 4).min(24) as i32), somme.max(tete));
        // Un condamné à mort attend au cachot ; les autres longues peines se creusent.
        if let Some(l) = self.w.mine_pour(m).filter(|_| cause.is_some() && (mois >= crate::sim::FORCAT || tete >= crate::sim::AFFICHE)) { return self.etre_envoye_a_la_mine(l, m, mois.max(12), somme, cause); }
        if self.lieu != siege || self.route.is_some() { self.etre_emmene(siege); }
        let evt = self.w.emprisonner(moi, m, siege, cause);
        self.captif = Some(Captivite { geole: Geole::Cachot, par: self.w.decideur(m).or(d.map(|d| d.par)).unwrap_or(moi), mois, somme, evt, en_fuite: false });
        self.garder_captif();
        let t = Plume::new(&self.w).texte(&format!("Tu te réveilles sur de la paille humide. Une grille, un rai de lumière : le cachot {}. {mois} mois, dit le geôlier.", crate::sim::dl(siege)), false);
        self.noter(t);
    }

    pub(super) fn enlever_le_joueur(&mut self, par: Pid, bande: Vec<Pid>, evt: Eid) { self.etre_enleve(Defaite { par, bande, affaire: None, evt, commence: false }); }
    fn etre_enleve(&mut self, d: Defaite) {
        let chez = self.w.personnes[d.par].lieu;
        self.relever_les_siens();
        self.commerce.perdre();
        self.groupe = None;
        if self.route.is_none() {
            let Some(vers) = self.plan.sorties.iter().map(|s| s.0).min_by_key(|&l| (l != chez, l)) else { return };
            self.etre_emmene_sur_la_route(vers);
        }
        // Lui aussi pouvait saigner : s'il est mort en chemin, un autre prend sa place, ou personne ne nous tient.
        let Some(par) = std::iter::once(d.par).chain(d.bande.iter().copied()).find(|&p| self.w.vivant(p)) else { return self.noter("Tu rouvres les yeux au bord d'une route. Ceux qui te portaient n'ont pas été plus loin.".into()) };
        let evt = self.w.enlever(par, self.moi, self.lieu, Some(d.evt).filter(|&e| e > 0));
        if let Some(a) = self.w.bete_de(self.moi, Betail::Cheval) { self.w.prendre_le_cheval(par, a, self.lieu, &[evt]); }
        self.captif = Some(Captivite { geole: Geole::Brigands, par, mois: 6, somme: 0, evt, en_fuite: false });
        let Some(i) = self.indice(self.moi) else { return };
        let ici = self.case(i);
        for (k, &p) in d.bande.iter().filter(|&&p| self.w.vivant(p)).collect::<Vec<_>>().into_iter().enumerate() {
            self.placer_sur(p, (ici.0 + 3 + k as i32, ici.1 + 2));
            let j = self.indice(p).unwrap();
            self.cesser(j);
            let c = &mut self.corps[j];
            (c.fait, c.arme) = (Fait::Garde, if c.arme == Arme::Poings { Arme::Gourdin } else { c.arme });
            (c.sante.sonne, c.sante.saigne) = (0, 0);
            c.sante.guerir(40);
        }
        self.garder_captif();
        self.noter("Tu te réveilles les mains liées, près d'un feu. Ils rient. Ils parlent de ce que tu vaux.".into());
    }

    /// Celui qui nous tenait est mort : un autre prend ses clés, celui qui décide pour la maison, ou l'un de ceux qui nous gardent.
    fn changer_de_geolier(&mut self) {
        let Some(k) = self.captif.filter(|k| !self.w.vivant(k.par)) else { return };
        let suivant = match k.geole {
            Geole::Brigands => self.corps.iter().find(|c| c.fait == Fait::Garde && self.w.vivant(c.qui)).map(|c| c.qui),
            _ => self.w.decideur(self.w.lieux[self.lieu].proprietaire).filter(|&d| self.w.vivant(d)),
        };
        if let (Some(d), Some(k)) = (suivant, &mut self.captif) { k.par = d; }
    }

    /// Tant qu'on est captif : les gardes restent, on est nourri, et les choix sont sous nos yeux.
    pub(super) fn garder_captif(&mut self) {
        self.changer_de_geolier();
        let Some(k) = self.captif else { return };
        if self.monter_a_l_echafaud() { return; }
        if k.en_fuite { return self.courir_dehors(); }
        let Some(i) = self.indice(self.moi) else { self.captif = None; return };
        self.rassasier();
        self.corps[i].sante.saigne = 0;
        self.corps[i].chemin.clear();
        match k.geole {
            Geole::Mine => if !self.rester_au_fond() { self.corps[i].dedans = self.plan.premier(Usage::Manoir); },
            Geole::Cachot => if !self.mettre_en_cage() { self.corps[i].dedans = self.plan.premier(Usage::Manoir); },
            Geole::Brigands => for j in 0..self.corps.len() { if self.corps[j].fait == Fait::Garde && !self.habite_ici(self.corps[j].qui) { self.corps[j].pause = self.tic + 40; } },
        }
        if self.comptoir.is_some() || self.sonne(i) { return; }
        let mots = if k.geole == Geole::Mine { self.craquements() } else { String::new() };
        let ami = self.plus_devoue().map(|q| self.w.nom(q));
        let (titre, mut v) = match k.geole {
            Geole::Cachot if self.echafaud.is_some() => ("Au cachot, jusqu'à l'aube".into(), vec![("tenter de t'évader".to_string(), 0, Offre::Evader)]),
            Geole::Cachot => (format!("Au cachot, encore {} mois", k.mois), vec![
                ("payer l'amende".to_string(), k.somme, Offre::Racheter), (format!("purger ta peine : {} mois", k.mois), 0, Offre::Purger), ("tenter de t'évader".into(), 0, Offre::Evader)]),
            Geole::Mine => self.choix_du_forcat(k),
            Geole::Brigands => (format!("Aux mains {}", de(&self.w.nom(k.par))), vec![
                (format!("travailler et te battre pour eux : {} mois", k.mois), 0, Offre::Purger), ("défier leur chef, contre ta liberté".into(), 0, Offre::Defier), ("couper tes liens et filer dans le noir".into(), 0, Offre::Evader)]),
        };
        if k.geole != Geole::Brigands && self.echafaud.is_none() && k.somme >= 20 { v.push(("demander à être jugé".into(), 0, Offre::Comparaitre)); }
        if let Some(n) = ami { v.push((format!("attendre que {n} vienne te chercher"), 0, Offre::Esperer)); }
        self.proposer(titre, mots, v);
    }

    // ---------- En sortir ----------

    pub(super) fn sortir_de_captivite(&mut self, o: Offre) {
        let Some(k) = self.captif else { return };
        let (moi, nom) = (self.moi, self.w.nom(k.par));
        if matches!(o, Offre::Comparaitre | Offre::Plaider(_)) { return self.passer_en_justice(o); }
        if matches!(o, Offre::Piocher | Offre::Etayer | Offre::Botte(_) | Offre::Comploter(_) | Offre::Signal | Offre::Degager(_) | Offre::Reculer) { return self.trimer(o); }
        match o {
            Offre::Racheter => { self.noter("La grille s'ouvre. L'or a parlé.".into()); self.w.solder_sa_tete(moi, self.lieu); self.liberer(); }
            Offre::Purger => {
                for _ in 0..k.mois { self.tic += JOUR; self.mois(); if self.captif.is_none() || !self.w.vivant(moi) { break; } }
                if k.geole == Geole::Brigands && self.w.vivant(moi) {
                    let a = &mut self.w.personnes[moi].traits.armes;
                    *a = (*a + 8).min(100);
                    self.noter("À force de coups pris et rendus, tu te bats mieux.".into());
                }
                if let Some(i) = self.indice(moi) { self.corps[i].sante = self.corps[i].sante.refaite(); }
            }
            Offre::Evader => {
                let nuit = !(6..21).contains(&self.heure().0);
                let chance = 20 + self.w.personnes[moi].traits.ruse / 3 + self.w.savoir(moi, Savoir::Discretion) / 2 + 20 * nuit as i32;
                self.pratiquer(moi, Savoir::Discretion, 180);
                if !self.alea.pct(chance) {
                    if let Some(i) = self.indice(moi) { let c = &mut self.corps[i]; c.sante.meurtrir(12); c.touche = self.tic; }
                    if let Some(k) = &mut self.captif { k.mois += 2; }
                    // On n'essaie pas deux fois la même nuit.
                    self.passer_les_heures(12);
                    return self.noter("Une main te rattrape par le col. Des coups, et deux mois de plus.".into());
                }
                if k.geole == Geole::Cachot && self.sortir_de_la_cage() { return; }
                if let Some(b) = self.prison().filter(|_| k.geole == Geole::Mine) {
                    if let Some(k) = &mut self.captif { k.en_fuite = true; }
                    let (c, i) = (self.plan.batiments[b].porte, self.indice(moi).unwrap());
                    self.diriger(i, c);
                    return self.noter("Le fer s'ouvre. Il reste l'échelle, et ceux qui la regardent.".into());
                }
                self.w.s_evader(moi, k.par, self.lieu, k.evt);
                if k.geole != Geole::Brigands { self.w.mettre_a_prix(moi, k.evt, 10); }
                self.liberer();
                self.noter("Le verrou cède, ou la corde. Tu cours sans te retourner.".into());
                self.eloigner();
                if k.geole != Geole::Brigands { self.donner_l_alarme(k.evt); }
            }
            Offre::Defier => {
                self.liberer();
                let (Some(i), Some(j)) = (self.indice(moi), self.indice(k.par)) else { return };
                self.corps[i].sante.guerir(50);
                self.w.defier(moi, k.par, self.lieu, k.evt);
                // Les autres regardent : c'est entre lui et nous.
                for c in &mut self.corps { if c.fait == Fait::Garde && c.qui != k.par { c.pause = self.tic + 90 * TICS_PAR_SECONDE; } }
                let mut q = Querelle::new(vec![moi], vec![k.par], k.evt);
                q.vue = true;
                self.querelles.push(q);
                self.engager(i, k.par, false);
                self.engager(j, moi, false);
                self.noter(format!("On coupe tes liens. {nom} crache dans ses mains. Les autres font cercle."));
            }
            Offre::Esperer => {
                let Some(q) = self.plus_devoue() else { return };
                let t = self.w.personnes[q].traits;
                let ami = self.w.nom(q);
                self.passer_les_heures(24);
                if self.captif.is_none() || !self.bande.contains(&q) { return; }
                if !self.alea.pct(20 + (t.courage + t.ruse.max(t.armes)) / 3) { return self.noter(format!("Une nuit d'attente. {ami} n'a pas trouvé comment faire.")); }
                self.w.delivrer(q, moi, self.lieu, k.evt);
                self.liberer();
                self.noter(format!("Une lame passe entre les barreaux, puis un visage : {ami}. « Debout. On s'en va. »").replace("les barreaux", if k.geole == Geole::Cachot { "les barreaux" } else { "tes poignets" }));
                self.eloigner();
            }
            _ => {}
        }
    }

    /// Chaque nuit, un mois de moins.
    pub(super) fn compter_la_peine(&mut self) {
        let Some(mut k) = self.captif else { return };
        k.mois -= 1;
        self.captif = Some(k);
        self.comptoir = None;
        if k.mois > 0 { return; }
        if k.geole != Geole::Brigands { self.w.solder_sa_tete(self.moi, self.lieu); }
        self.complices.clear();
        self.noter(match k.geole { Geole::Cachot => "On te rend la lumière du jour.".into(), Geole::Mine => "On fait sauter le fer. En haut, il y a du vent. Tu l'avais oublié.".into(), Geole::Brigands => "Ils te laissent partir. L'un d'eux te tape même sur l'épaule.".into() });
        self.liberer();
    }

    fn passer_les_heures(&mut self, n: u64) { for _ in 0..n * HEURE { self.tic(); if self.captif.is_none() { break; } } }

    pub(super) fn liberer(&mut self) {
        (self.captif, self.comptoir, self.echafaud) = (None, None, None);
        for c in &mut self.corps { if c.fait == Fait::Garde { c.pause = 0; } }
        if let Some(i) = self.indice(self.moi) {
            let porte = self.corps[i].dedans.or(self.plan.dans(self.case(i))).map(|b| self.plan.batiments[b].porte);
            self.corps[i].dedans = None;
            if let Some(c) = porte { (self.corps[i].x, self.corps[i].y) = Self::repere(self.moi, c); }
        }
    }

    /// Celui qui viendrait nous chercher : il nous aime, et n'a pas froid aux yeux.
    fn plus_devoue(&self) -> Option<Pid> { self.bande.iter().copied().max_by_key(|&q| (self.w.opinion(q, self.moi) + self.w.personnes[q].traits.courage, q)) }

    /// À bonne distance, mais pas encore tiré d'affaire.
    pub(super) fn eloigner(&mut self) {
        let Some(i) = self.indice(self.moi) else { return };
        let (x, y) = self.case(i);
        let c = self.plan.praticable((x + self.alea.i32(12, 18) * if x > CENTRE.0 { -1 } else { 1 }, y + self.alea.i32(12, 18) * if y > CENTRE.1 { -1 } else { 1 })).unwrap_or(CENTRE);
        for p in self.les_miens() { if let Some(k) = self.indice(p) { (self.corps[k].x, self.corps[k].y) = Self::repere(p, c); self.corps[k].dedans = None; self.corps[k].chemin.clear(); } }
    }
}
