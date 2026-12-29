//! Le feu : une chandelle ou une torche, du chaume, du vent. Il prend les toits un par un, et montre qui court vers lui.

use super::*;

/// Les mois qu'il faut pour relever un toit, si l'on s'y met.
const RELEVER: i32 = 5;

impl Monde {
    /// Celui dont le nom désigne le foyer de p : lui, son conjoint ou l'un de ses parents. La bulle range les gens par foyer.
    pub fn foyer_de(&self, p: Pid) -> Pid {
        let q = &self.personnes[p];
        let ici = |x: &Pid| self.vivant(*x) && self.personnes[*x].lieu == q.lieu;
        let tete = |x: Pid| self.personnes[x].conjoint.filter(ici).map_or(x, |c| c.min(x));
        if self.adulte(p) { tete(p) } else { q.mere.filter(ici).or(q.pere.filter(ici)).map_or(p, tete) }
    }
    /// Ceux qui dorment sous le toit de p.
    fn maisonnee_de(&self, p: Pid) -> Vec<Pid> {
        let (f, l) = (self.foyer_de(p), self.personnes[p].lieu);
        self.par_lieu[l].iter().copied().filter(|&q| self.personnes[q].maison.is_none() && self.foyer_de(q) == f).collect()
    }
    pub(crate) fn sans_toit(&self, p: Pid) -> Option<&Brulis> { let l = self.personnes[p].lieu; self.brulis.iter().find(|b| b.lieu == l && b.gens.contains(&p)) }

    // ---------- Chaque mois ----------

    pub(super) fn vie_du_feu(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("vie_du_feu", l as u64);
            let n = if self.hiver() || matches!(self.date.rem_euclid(12), 6 | 7) && self.meteo < 90 { 16 } else { 5 };
            if self.lieux[l].hameau.is_none() && self.alea.sur10k(self.au_temps(Air::Froid, 70, 30)) { self.guetter_une_nuit_de_vent(l); }
            if !self.alea.sur10k(n) { continue; }
            if self.lieux[l].hameau.is_some() { self.un_toit_du_hameau(l); continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.peut_bruler(p)).collect();
            if let Some(p) = self.tirer(&v) { self.incendie(p, None, &[]); }
        }
        self.relever_les_toits();
    }

    /// Le toit de p peut-il prendre feu dans la chronique ? Celui du joueur, c'est la bulle qui en décide.
    fn peut_bruler(&self, p: Pid) -> bool {
        self.disponible(p) && self.personnes[p].maison.is_none() && self.lieux[self.personnes[p].lieu].hameau.is_none() && self.sans_toit(p).is_none()
            && self.maisonnee_de(p).iter().all(|&q| !self.joue(q) && !self.suite.contains(&q))
    }

    fn un_toit_du_hameau(&mut self, l: Lid) {
        let n = self.lieux[l].hameau.as_ref().map_or(0, |h| if h.desert.is_some() { 0 } else { h.batis.len() });
        if n < 2 || self.par_lieu[l].iter().any(|&p| self.joue(p) || self.suite.contains(&p)) { return; }
        let t = self.dire("feu_hameau", Scene { l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Feu, l, 16, format!("Le feu {}", al(l)), t, &[], &[]);
        let k = self.alea.entre(1, n as i64 - 1) as usize;
        self.bruler(l, k, e);
    }

    // ---------- Une torche ----------

    /// Une vieille rancune, et quelqu'un que rien n'arrête.
    fn guetter_une_nuit_de_vent(&mut self, l: Lid) {
        let v: Vec<(Pid, Souvenir)> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].maison.is_none() && self.personnes[p].traits.honneur < 50 && self.personnes[p].traits.compassion < 52)
            .filter_map(|p| self.personnes[p].souvenirs.iter().filter(|s| self.vivant(s.cible) && self.personnes[s.cible].lieu == l && self.poids_actuel(s) <= -28 && self.proche(p, s.cible) < 2).min_by_key(|s| self.poids_actuel(s)).map(|s| (p, s.clone()))).collect();
        if v.is_empty() { return; }
        let (p, s) = self.alea.choix(&v).clone();
        self.se_venger_par_le_feu(p, s.cible, &[s.evt]);
    }

    /// p en veut à c, et n'a pas le cran de le lui dire en face. Il attend une nuit de vent.
    pub(super) fn se_venger_par_le_feu(&mut self, p: Pid, c: Pid, causes: &[Eid]) -> bool {
        let t = self.personnes[p].traits;
        if self.personnes[p].lieu != self.personnes[c].lieu || t.compassion > 55 || t.honneur > 52 || !self.disponible(p) || !self.peut_bruler(c) || self.foyer_de(p) == self.foyer_de(c) { return false; }
        let vu = !self.alea.pct((62 + self.savoir(p, Savoir::Discretion) / 3 + t.ruse / 6 - self.chien_de_garde(c)).clamp(15, 92));
        self.pratiquer(p, Savoir::Discretion, 160);
        self.incendie(c, Some((p, vu)), causes);
        true
    }

    /// Le récit du départ de feu. Sans témoin, on ne saura pas que c'était p.
    pub(crate) fn partir_en_feu(&mut self, c: Pid, l: Lid, par: Option<(Pid, bool)>, causes: &[Eid]) -> Eid {
        let (cle, b) = match par { None => ("feu_accident", None), Some((p, true)) => ("feu_vu", Some(p)), Some((p, false)) => ("feu_mis", Some(p)) };
        let t = self.dire(cle, Scene { a: Some(c), b, l: Some(l), ..Default::default() });
        let mut acteurs = vec![(Role::Victime, c)];
        acteurs.extend(b.map(|p| (Role::Acteur, p)));
        let titre = match par { Some((p, true)) => format!("{} met le feu chez {}", tp(p), tp(c)), _ => format!("Le feu chez {}", tp(c)) };
        let e = self.evt(Genre::Feu, l, if par.is_some() { 24 } else { 16 }, titre, t, &acteurs, causes);
        if let Some((p, true)) = par { self.repondre_du_feu(p, c, e); }
        e
    }

    /// On l'a vu, la torche à la main.
    pub(crate) fn repondre_du_feu(&mut self, p: Pid, c: Pid, e: Eid) {
        for q in self.maisonnee_de(c) { if q != p && self.adulte(q) { self.retenir(q, p, -60, e, "un toit parti en fumée".into()); } }
        self.reputer(p, Renom::Cruel, 40, e);
        self.mettre_a_prix(p, e, 22);
        if self.adulte(c) && self.vivant(c) && !self.dupe(c, p) && self.personnes[p].maison.is_none() { self.ouvrir_une_audience(p, c, None, 34, "pour incendie", e); }
    }

    /// Personne n'a rien vu. On cherche quand même un nom, et c'est rarement le hasard qui le souffle.
    pub(crate) fn chercher_l_incendiaire(&mut self, c: Pid, vrai: Pid, e: Eid) {
        if !self.vivant(c) || !self.disponible(c) || !self.alea.pct(55) { return; }
        let l = self.personnes[c].lieu;
        // Celui qui nous aime le moins, parmi ceux qu'on n'aime pas.
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != c && self.adulte(q) && self.personnes[q].maison.is_none() && self.proche(c, q) < 2 && !self.suite.contains(&q) && self.opinion(c, q) < -12).collect();
        let Some(q) = v.into_iter().min_by_key(|&q| (self.opinion(c, q), q)) else { return };
        let t = self.dire("feu_accuse", Scene { a: Some(c), b: Some(q), l: Some(l), ..Default::default() });
        let x = self.evt(Genre::Rumeur, l, if q == vrai { 18 } else { 22 }, format!("{} accuse {} du feu", tp(c), tp(q)), t, &[(Role::Acteur, c), (Role::Evoque, q)], &[e]);
        self.retenir(c, q, -50, x, "un feu qu'on n'explique pas".into());
        if q != vrai { self.retenir(q, c, -40, x, "une accusation injuste".into()); }
        if self.personnes[c].traits.honneur > 45 && self.alea.pct(45) { self.ouvrir_une_audience(q, c, None, if q == vrai { 16 } else { 2 }, "pour incendie", x); }
    }

    // ---------- Les flammes ----------

    /// Du premier cri aux cendres froides.
    fn incendie(&mut self, c: Pid, par: Option<(Pid, bool)>, causes: &[Eid]) {
        let l = self.personnes[c].lieu;
        // Là où se tient le joueur, c'est la bulle qui joue la scène.
        if self.par_lieu[l].iter().any(|&q| self.joue(q)) { self.etincelles.push(Etincelle { chez: c, par, causes: causes.to_vec() }); return; }
        self.propager(c, l, par, causes);
    }
    /// Le feu qu'on attendait a pris sans le joueur.
    pub(crate) fn feu_au_loin(&mut self, f: Etincelle) {
        if self.vivant(f.chez) && self.sans_toit(f.chez).is_none() && f.par.is_none_or(|x| self.vivant(x.0)) { self.propager(f.chez, self.personnes[f.chez].lieu, f.par, &f.causes); }
    }
    fn propager(&mut self, c: Pid, l: Lid, par: Option<(Pid, bool)>, causes: &[Eid]) {
        let quart = self.alea.entre(0, 3) as u64;
        let ciel = self.ciel(l, quart);
        let e = self.partir_en_feu(c, l, par, causes);
        let auteur = par.map(|x| x.0);
        let chez = self.maisonnee_de(c);
        let bras: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| self.disponible(q) && !chez.contains(&q) && Some(q) != auteur && self.age(q) < 65 && self.opinion(q, c) > -20 && self.personnes[q].traits.courage + self.personnes[q].traits.compassion > 95).collect();
        self.braver_les_flammes(&chez, &bras, l, e, par);
        // Un seau passe de main en main. La pluie en vaut dix.
        let chance = 12 + 4 * bras.len().min(10) as i32 + match ciel { Ciel::Pluie | Ciel::Neige => 35, Ciel::Tempete => -15, _ => 0 };
        if self.alea.pct(chance) {
            let t = self.dire("feu_eteint", Scene { a: Some(c), l: Some(l), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {t}"));
            for &q in bras.iter().take(3) { self.retenir(c, q, 14, e, "un seau, la nuit du feu".into()); }
        } else {
            self.perdre_son_toit(c, l, e);
            // De chaume en chaume, tant que le vent porte.
            let vent = match ciel { Ciel::Pluie | Ciel::Neige => 3, Ciel::Tempete => 40, _ => 18 };
            for _ in 0..4 {
                if !self.alea.pct(vent) { break; }
                let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| self.peut_bruler(q)).collect();
                let Some(q) = self.tirer(&v) else { break };
                let chez = self.maisonnee_de(q);
                self.braver_les_flammes(&chez, &bras, l, e, par);
                self.perdre_son_toit(q, l, e);
            }
            self.compter_les_toits(l, e);
        }
        if let Some((p, false)) = par { self.chercher_l_incendiaire(c, p, e); }
    }

    /// Ce que devient le récit quand il ne reste que des murs noirs.
    pub(crate) fn compter_les_toits(&mut self, l: Lid, e: Eid) {
        let n = self.brulis.iter().filter(|b| b.evt == e).count();
        if n == 0 { return; }
        let t = self.dire(if n > 1 { "feu_plusieurs" } else { "feu_cendres" }, Scene { l: Some(l), mots: &[("n", n.to_string())], ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
        self.evts[e].poids += 6 * n as i32;
        self.lieux[l].grenier -= self.lieux[l].grenier * n.min(5) as i64 / 20;
        if n > 2 { self.lieux[l].malheur = Some(e); }
    }

    /// Le toit, le manteau, et ce qu'on n'a pas eu le temps de prendre.
    pub(crate) fn perdre_son_toit(&mut self, c: Pid, l: Lid, e: Eid) {
        let (foyer, gens) = (self.foyer_de(c), self.maisonnee_de(c));
        if gens.is_empty() || self.brulis.iter().any(|b| b.lieu == l && b.foyer == foyer) { return; }
        for &q in &gens { if !self.joue(q) && !self.suite.contains(&q) && self.alea.pct(60) { self.personnes[q].manteau = false; } }
        self.brulis.push(Brulis { lieu: l, foyer, gens, evt: e, reste: RELEVER });
    }

    /// Quelqu'un est resté dedans. Quelqu'un d'autre y retourne, ou non.
    fn braver_les_flammes(&mut self, chez: &[Pid], bras: &[Pid], l: Lid, e: Eid, par: Option<(Pid, bool)>) {
        let v: Vec<Pid> = chez.iter().copied().filter(|&q| self.adulte(q) && self.disponible(q)).collect();
        if v.is_empty() || !self.alea.pct(16) { return; }
        let p = self.tirer(&v).unwrap();
        let brave = v.iter().chain(bras).copied().filter(|&q| q != p && self.vivant(q)).max_by_key(|&q| (self.personnes[q].traits.courage + self.opinion(q, p) / 2 + 20 * self.proche(q, p), q)).filter(|&q| self.personnes[q].traits.courage + self.opinion(q, p) / 2 + 20 * self.proche(q, p) > 72);
        match brave {
            Some(q) if self.alea.pct(88) => { self.sauver_du_feu(q, p, l, e); }
            Some(q) => { let x = self.sauver_du_feu(q, p, l, e); self.perir_par_le_feu(q, l, &[e, x], par); }
            None if self.alea.pct(45) => self.perir_par_le_feu(p, l, &[e], par),
            None => {}
        }
    }

    /// q est ressorti avec p sur l'épaule.
    pub(crate) fn sauver_du_feu(&mut self, q: Pid, p: Pid, l: Lid, feu: Eid) -> Eid {
        let t = self.dire("feu_sauve", Scene { a: Some(q), b: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Feu, l, 20 + self.rang(p) * 5, format!("{} tire {} des flammes", tp(q), tp(p)), t, &[(Role::Acteur, q), (Role::Victime, p)], &[feu]);
        self.retenir(p, q, 65, e, "deux bras au milieu des flammes".into());
        for x in self.parente(p) { if x != q && self.proche(x, p) == 3 { self.retenir(x, q, 35, e, format!("{} tiré{} du feu", tp(p), self.e(p))); } }
        self.reputer(q, Renom::Brave, 35, e);
        e
    }

    /// Le feu ne choisit pas. Si une main l'a mis, c'est un meurtre.
    pub(crate) fn perir_par_le_feu(&mut self, p: Pid, l: Lid, causes: &[Eid], par: Option<(Pid, bool)>) {
        if !self.vivant(p) { return; }
        let t = self.dire("feu_mort", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let mut acteurs = vec![(Role::Victime, p)];
        let auteur = par.filter(|x| x.0 != p);
        acteurs.extend(auteur.map(|x| (if self.vivant(x.0) { Role::Acteur } else { Role::Evoque }, x.0)));
        let rang = self.rang(p);
        let (genre, poids, titre) = if auteur.is_some() { (Genre::Meurtre, 38 + rang * 11, format!("Meurtre {}", dp(p))) } else { (Genre::Mort, 16 + rang * 9, format!("Le feu emporte {}", tp(p))) };
        let e = self.evt(genre, l, poids, titre, t, &acteurs, causes);
        if let Some((k, vu)) = auteur {
            let c = self.rumeur(Sujet::Meurtre { tueur: k, victime: p }, true, e, None, if vu { "on a vu la torche" } else { "personne n'a rien vu" }.into());
            self.apprendre(k, c, None);
            if vu {
                let temoins: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != k && q != p && self.adulte(q) && !self.dupe(q, k)).take(3).collect();
                for q in temoins { self.apprendre(q, c, None); }
            }
        }
        let cause = self.accorder(p, "mort dans les flammes");
        self.mourir(p, cause, e);
        if let Some((k, false)) = auteur { self.laisser_un_mystere(k, p, e, true); }
    }

    // ---------- Après ----------

    /// On s'y met à dix, ou l'on finit par s'en aller.
    fn relever_les_toits(&mut self) {
        for k in (0..self.brulis.len()).rev() {
            self.des("relever_les_toits", self.brulis[k].lieu as u64);
            let b = self.brulis[k].clone();
            let l = b.lieu;
            let gens: Vec<Pid> = b.gens.iter().copied().filter(|&p| self.vivant(p) && self.personnes[p].lieu == l).collect();
            // Le joueur relève le sien lui-même.
            if gens.iter().any(|&p| self.joue(p)) { continue; }
            // Personne ne reviendra : d'autres prendront les pierres.
            let Some(p) = gens.iter().copied().filter(|&p| self.disponible(p)).max_by_key(|&p| (self.age(p), p)) else {
                self.brulis[k].reste -= 1;
                if self.brulis[k].reste < -12 { self.brulis.remove(k); }
                continue;
            };
            if self.hiver() && self.alea.pct(60) { continue; }
            self.brulis[k].reste -= 1;
            if self.brulis[k].reste > 0 { continue; }
            let amis: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| !gens.contains(&q) && self.disponible(q) && self.personnes[q].maison.is_none() && self.opinion(q, p) > -5 && self.personnes[q].traits.compassion > 48).take(3).collect();
            let retenu = self.personnes[p].terres > 0 || self.lieux[l].maitre() == Some(p) || self.est_garde(p) || self.personnes[p].serment.is_some() || self.compagnie_de(p).is_some();
            if amis.is_empty() && !retenu && self.brulis[k].reste > -6 {
                let v: Vec<Lid> = self.lieux[l].voisins.iter().copied().filter(|&v| self.lieux[v].hameau.is_none() && self.peste_ici(v).is_none() && !self.isole(v)).collect();
                if self.alea.pct(25) { if let Some(v) = self.elire(&v) {
                    let t = self.dire("feu_depart", Scene { a: Some(p), l: Some(l), mots: &[("vers", tl(v))], ..Default::default() });
                    let e = self.evt(Genre::Feu, l, 12, format!("{} quitte ses cendres", tp(p)), t, &[(Role::Acteur, p)], &[b.evt]);
                    let conjoint = self.personnes[p].conjoint.filter(|&c| self.personnes[c].lieu == l && !self.suite.contains(&c) && !self.a_l_ecart(c));
                    self.arriver(p, v, e);
                    if let Some(c) = conjoint { self.arriver(c, v, e); }
                    self.brulis.remove(k);
                } }
                continue;
            }
            let t = self.dire("feu_releve", Scene { a: Some(p), b: amis.first().copied(), l: Some(l), ..Default::default() });
            let mut acteurs = vec![(Role::Acteur, p)];
            acteurs.extend(amis.iter().map(|&q| (Role::Acteur, q)));
            let e = self.evt(Genre::Feu, l, 10, format!("Un toit neuf pour {}", tp(p)), t, &acteurs, &[b.evt]);
            for q in amis { self.retenir(p, q, 22, e, "une charpente levée ensemble".into()); }
            self.brulis.remove(k);
        }
    }
}
