//! Ce que chacun croit, ce que chacun rumine, et ce qu'il en fait.

use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Moyen { Poison, Lame, Sbire, Fleche }

impl Monde {
    pub(super) fn rumeur(&mut self, sujet: Sujet, vraie: bool, evt: Eid, auteur: Option<Pid>, origine: String) -> Cid {
        if let Some(&c) = self.idx_rumeurs.get(&sujet) { return c; }
        self.idx_rumeurs.insert(sujet, self.rumeurs.len());
        match sujet {
            Sujet::Meurtre { victime, .. } => *self.suspects.entry(victime).or_default() += 1,
            Sujet::Batard { enfant, .. } => { self.contestes.insert(enfant); }
            Sujet::Mage { .. } => {}
        }
        self.rumeurs.push(Rumeur { sujet, vraie, evt, date: self.date, auteur, origine });
        self.rumeurs.len() - 1
    }

    /// Quelqu'un apprend une chose, vraie ou fausse, et réagit selon ce qu'il croit.
    pub(super) fn apprendre(&mut self, p: Pid, c: Cid, source: Option<Pid>) {
        if !self.vivant(p) || self.personnes[p].croyances.contains_key(&c) || self.age(p) < 8 { return; }
        let date = self.date;
        self.personnes[p].croyances.insert(c, Croyance { source, date });
        self.personnes[p].recents.push((c, date));
        let (sujet, evt) = (self.rumeurs[c].sujet, self.rumeurs[c].evt);
        match sujet {
            Sujet::Meurtre { tueur, victime } => {
                if p == tueur || p == victime { return; }
                let mut w = match self.proche(p, victime) { 3 => -95, 2 => -72, 1 => -42, _ => if self.lien_avec(p, victime).is_some_and(|k| k.ami) { -60 } else if self.opinion(p, victime) > 25 { -25 } else { -6 } };
                if self.opinion(p, victime) < -30 { w /= 3; }
                if self.proche(p, tueur) == 3 { w /= 3; }
                // Un meurtrier manque moins à ceux qui savent ce qu'il a fait.
                if self.croit_meurtrier(p, victime) { w /= 2; }
                self.retenir(p, tueur, w, evt, format!("le meurtre {}", dp(victime)));
            }
            Sujet::Batard { enfant, pere } => {
                if self.personnes[enfant].pere == Some(p) && p != pere {
                    if let Some(m) = self.personnes[enfant].mere { self.retenir(p, m, -70, evt, "une infidélité".into()); }
                    self.retenir(p, pere, -82, evt, "une liaison avec sa femme".into());
                    self.retenir(p, enfant, -30, evt, "le sang d'un autre sous son toit".into());
                }
            }
            Sujet::Mage { qui } => {
                if self.personnes[p].traits.piete > 65 && self.proche(p, qui) < 3 {
                    self.retenir(p, qui, -34, evt, "la magie, que les prêtres maudissent".into());
                }
            }
        }
    }

    pub(super) fn croit_meurtrier(&self, p: Pid, x: Pid) -> bool {
        self.personnes[p].croyances.keys().any(|&c| matches!(self.rumeurs[c].sujet, Sujet::Meurtre { tueur, .. } if tueur == x))
    }

    fn concerne(&self, p: Pid, c: Cid) -> bool {
        match self.rumeurs[c].sujet {
            Sujet::Meurtre { tueur, .. } => p == tueur || self.proche(p, tueur) == 3,
            Sujet::Batard { enfant, pere } => p == enfant || p == pere || self.personnes[enfant].mere == Some(p),
            Sujet::Mage { qui } => p == qui || self.proche(p, qui) == 3,
        }
    }

    /// Le bouche-à-oreille, un village à la fois.
    pub(super) fn colporter(&mut self) {
        let mut par_lieu: Vec<Vec<Pid>> = vec![vec![]; self.lieux.len()];
        for (l, v) in par_lieu.iter_mut().enumerate() {
            v.extend(self.par_lieu[l].iter().copied().filter(|&p| self.age(p) >= 14));
        }
        for gens in &par_lieu {
            if gens.len() < 2 { continue; }
            for &p in gens {
                if self.personnes[p].recents.is_empty() || !self.alea.pct(12) { continue; }
                let q = *self.alea.choix(gens);
                self.confier(p, q);
            }
        }
    }

    fn confier(&mut self, p: Pid, q: Pid) {
        if p == q { return; }
        // On parle de ce qu'on a appris récemment, pas de ce qui nous perdrait.
        let d = self.date;
        self.personnes[p].recents.retain(|r| d - r.1 < 40);
        let v: Vec<Cid> = self.personnes[p].recents.iter().map(|r| r.0).filter(|&c| !self.concerne(p, c)).collect();
        if v.is_empty() || self.opinion(p, q) < -10 { return; }
        let c = *self.alea.choix(&v);
        // Déformation : le nom change en chemin, pour un parent du coupable.
        if self.alea.pct(2) {
            if let Sujet::Meurtre { tueur, victime } = self.rumeurs[c].sujet {
                let autres: Vec<Pid> = self.vivants.iter().copied().filter(|&x| x != tueur && x != victime && x != p && x != q
                    && self.adulte(x) && self.personnes[x].famille == self.personnes[tueur].famille
                    && self.personnes[victime].mort.is_some()).collect();
                if !autres.is_empty() {
                    let x = *self.alea.choix(&autres);
                    let evt = self.rumeurs[c].evt;
                    let vraie = false;
                    let s = Sujet::Meurtre { tueur: x, victime };
                    let variantes = self.suspects.get(&victime).copied().unwrap_or(0);
                    if variantes < 3 && !self.idx_rumeurs.contains_key(&s) {
                        let c2 = self.rumeur(s, vraie, evt, None, format!("un nom déformé, {} l'a mal répété", tp(p)));
                        self.apprendre(q, c2, Some(p));
                    }
                    return;
                }
            }
        }
        self.apprendre(q, c, Some(p));
    }

    /// Une fois l'an, les nobles se retrouvent. On y dîne, et surtout on y parle.
    pub(super) fn grande_cour(&mut self) {
        let nobles: Vec<Pid> = self.nobles().into_iter().filter(|&p| self.adulte(p)).collect();
        if nobles.len() < 4 { return; }
        for _ in 0..nobles.len() / 2 {
            let (a, b) = (*self.alea.choix(&nobles), *self.alea.choix(&nobles));
            let (Some(ma), Some(mb)) = (self.personnes[a].maison, self.personnes[b].maison) else { continue };
            if ma != mb && self.guerres.iter().any(|g| !g.finie && (g.attaque.contains(&ma) && g.defense.contains(&mb) || g.attaque.contains(&mb) && g.defense.contains(&ma))) { continue; }
            self.confier(a, b);
            if ma != mb && self.alea.pct(9) { self.rencontrer(a, b); }
        }
    }

    pub(crate) fn pire_contre(&self, p: Pid, t: Pid) -> Option<Souvenir> {
        self.personnes[p].souvenirs.iter().filter(|s| s.cible == t && self.poids_actuel(s) <= -20)
            .min_by_key(|s| self.poids_actuel(s)).cloned()
    }
    pub(crate) fn pire_grief(&self, p: Pid, m: Mid) -> Option<Souvenir> {
        self.personnes[p].souvenirs.iter()
            .filter(|s| self.vivant(s.cible) && self.personnes[s.cible].maison == Some(m) && self.poids_actuel(s) <= -25)
            .min_by_key(|s| self.poids_actuel(s)).cloned()
    }

    fn pire(&self, p: Pid) -> Option<Souvenir> {
        self.personnes[p].souvenirs.iter()
            .filter(|s| self.vivant(s.cible) && self.poids_actuel(s) <= -40)
            .min_by_key(|s| self.poids_actuel(s)).cloned()
    }

    fn choisir_but(&self, p: Pid) -> But {
        let t = self.personnes[p].traits;
        let mut v = vec![(t.honneur + 5, But::Devoir), (t.avidite, But::Richesse), (t.ambition + if self.personnes[p].maison.is_some() { 15 } else { -10 }, But::Pouvoir)];
        if let Some(s) = self.pire(p) { v.push((-self.poids_actuel(&s) + 5, But::Vengeance(s.cible))); }
        if let Some(a) = self.personnes[p].amour { if self.vivant(a) { v.push((58 + t.compassion / 4, But::Amour(a))); } }
        if self.personnes[p].don == Don::Cache { v.push((70 + t.ruse / 5, But::Survie)); }
        v.into_iter().max_by_key(|x| x.0).unwrap().1
    }

    pub(super) fn intrigues(&mut self) {
        for p in self.vivants.clone() {
            if !self.vivant(p) || !self.adulte(p) || self.joue(p) || self.captif(p).is_some() { continue; }
            if (p as i32 + self.date) % 12 == 0 { self.personnes[p].but = self.choisir_but(p); }
            let n = if self.personnes[p].maison.is_some() { 7 } else { 2 };
            if self.date - self.personnes[p].derniere_action < 18 || !self.alea.pct(n) { continue; }
            if self.agir(p) { self.personnes[p].derniere_action = self.date; }
        }
    }

    fn agir(&mut self, p: Pid) -> bool {
        let t = self.personnes[p].traits;
        self.personnes[p].but = self.choisir_but(p);
        // La raison d'un mage peut céder.
        if self.personnes[p].raison < 35 && self.alea.pct(45) { return self.folie(p); }

        if let Some(s) = self.pire(p).filter(|s| !self.poursuit(p, s.cible)) {
            let envie = -self.poids_actuel(&s) + t.courage / 3 + t.ruse / 6 - t.compassion / 3 - t.piete / 6;
            if envie > self.alea.i32(50, 125) && self.venger(p, &s) { return true; }
        }
        if let But::Amour(a) = self.personnes[p].but {
            if let Some(r) = self.personnes[a].conjoint {
                if r != p && t.honneur < 32 && t.compassion < 45 && self.alea.pct(16) && self.proche(p, r) < 3 {
                    let e = self.dernier_evt(p, Genre::Amour).into_iter().collect::<Vec<_>>();
                    self.assassiner(p, r, format!("{} se dresse entre {} et {}.", tp(r), tp(p), tp(a)), e);
                    return true;
                }
            }
        }
        if let Some(m) = self.personnes[p].maison {
            if self.comploter(p, m) { return true; }
        }
        self.user_des_secrets(p) || self.pardonner(p)
    }

    fn venger(&mut self, p: Pid, s: &Souvenir) -> bool {
        let c = s.cible;
        let t = self.personnes[p].traits;
        let (mp, mc) = (self.personnes[p].maison, self.personnes[c].maison);
        // Un chef a une armée pour cela : il attend le conseil de mars.
        if let (Some(a), Some(b)) = (mp, mc) {
            if a != b && self.decideur(a) == Some(p) && self.maisons[a].lasse_jusqua <= self.date && self.alea.pct(60) { return false; }
        }
        let motif = self.motif_de(p, s);
        let causes = vec![s.evt];
        // Au grand jour, par la justice.
        let accus = self.personnes[p].croyances.keys().copied().find(|&r| matches!(self.rumeurs[r].sujet, Sujet::Meurtre { tueur, .. } if tueur == c));
        if let Some(r) = accus {
            if t.honneur > 48 && t.ruse < 65 && self.alea.pct(60) { return self.proces(p, c, r, causes); }
        }
        if self.joue(c) { self.aller_trouver(p, Affaire::Venger, s.evt); return true; }
        // Face à face.
        if t.honneur > 50 && t.armes + t.courage > 105 && self.age(c) < 65 && self.adulte(c) && self.personnes[c].traits.armes > 25 {
            let tc = self.personnes[c].traits;
            if tc.courage < 45 && tc.armes < t.armes && self.alea.pct(75) { self.refuser_le_duel(p, c, motif, causes); } else { self.duel(p, c, motif, causes); }
            return true;
        }
        if !self.adulte(c) { return false; }
        // Tuer reste l'exception : il faut beaucoup de haine et peu de scrupules.
        let haine = -self.poids_actuel(s);
        if haine < 60 || t.honneur > 55 || t.compassion > 66 || self.alea.pct(36) {
            if mp.is_none() && t.courage < 58 && self.alea.pct(35) && self.louer_des_poings(p, c, &causes) { return true; }
            return self.demander_raison(p, c, s, causes);
        }
        if self.personnes[p].don != Don::Aucun && mc.is_some() && self.alea.pct(45) { return self.malediction(p, c, motif, causes); }
        self.assassiner(p, c, motif, causes);
        true
    }

    fn motif_de(&mut self, p: Pid, s: &Souvenir) -> String {
        let ans = (self.date - self.evts[s.evt].date) / 12;
        let mut mots = vec![("m", s.motif.clone())];
        if let Some(h) = s.herite_de {
            if let Some(l) = self.lien(p, h) {
                mots.push(("lien", l.into()));
                mots.push(("h", tp(h)));
                return self.dire("motif_herite", Scene { a: Some(p), b: Some(s.cible), mots: &mots, ..Default::default() });
            }
        }
        if ans >= 3 { mots.push(("ans", ans.to_string())); }
        self.dire("motif", Scene { a: Some(p), b: Some(s.cible), mots: &mots, ..Default::default() })
    }

    /// Se venger sans tuer : l'or, ou la honte.
    fn demander_raison(&mut self, p: Pid, c: Pid, s: &Souvenir, causes: Vec<Eid>) -> bool {
        let t = self.personnes[p].traits;
        let l = self.personnes[c].lieu;
        let r = self.rang(p).max(self.rang(c));
        let bourse = match self.personnes[c].maison { Some(m) if self.decideur(m) == Some(c) => Bourse::Maison(m), _ => Bourse::Personne(c) };
        let n = (self.solde(bourse) / 3).min(40);
        let i = self.personnes[p].souvenirs.iter().position(|x| x.evt == s.evt && x.cible == c);
        if n >= 4 && t.avidite + t.compassion > 85 && self.opinion(c, p) > -70 && self.alea.pct(55) {
            self.payer(bourse, Bourse::Personne(p), n);
            let txt = self.dire("prix_du_sang", Scene { a: Some(p), b: Some(c), mots: &[("m", s.motif.clone()), ("n", n.to_string())], ..Default::default() });
            self.evt(Genre::Reconciliation, l, 18 + r * 5, format!("{} paie sa dette à {}", tp(c), tp(p)), txt, &[(Role::Acteur, p), (Role::Acteur, c)], &causes);
            if let Some(i) = i { self.personnes[p].souvenirs[i].poids /= 3; }
            return true;
        }
        let txt = self.dire("insulte", Scene { a: Some(p), b: Some(c), mots: &[("m", s.motif.clone())], ..Default::default() });
        let e = self.evt(Genre::Affront, l, 14 + r * 6, format!("{} humilie {}", tp(p), tp(c)), txt, &[(Role::Acteur, p), (Role::Acteur, c)], &causes);
        self.retenir(c, p, -36 - self.personnes[c].traits.ambition / 8, e, "une humiliation publique".into());
        if let Some(i) = i { let x = &mut self.personnes[p].souvenirs[i].poids; *x = *x * 3 / 4; }
        true
    }

    pub(super) fn refuser_le_duel(&mut self, p: Pid, c: Pid, motif: String, causes: Vec<Eid>) {
        let l = self.personnes[c].lieu;
        let t = self.dire("duel_refuse", Scene { a: Some(p), b: Some(c), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Affront, l, 16 + self.rang(p).max(self.rang(c)) * 6, format!("{} refuse le duel", tp(c)), format!("{motif} {t}"), &[(Role::Acteur, p), (Role::Acteur, c)], &causes);
        self.reputer(c, Renom::Lache, 75, e);
        self.retenir(c, p, -26, e, "un défi lancé devant tous".into());
        // La honte de l'autre console à moitié.
        for x in self.personnes[p].souvenirs.iter_mut().filter(|x| x.cible == c && x.poids < 0) { x.poids = x.poids / 2; }
    }

    pub(super) fn duel(&mut self, p: Pid, c: Pid, motif: String, mut causes: Vec<Eid>) {
        let l = self.personnes[c].lieu;
        let (a, b) = (self.vigueur(p) + self.alea.i32(0, 60), self.vigueur(c) + self.alea.i32(0, 60));
        let (g, v) = if a >= b { (p, c) } else { (c, p) };
        let mortel = self.alea.pct(65);
        causes.dedup();
        let poids = 26 + self.rang(p).max(self.rang(c)) * 9;
        let defi = self.dire("duel", Scene { a: Some(p), b: Some(c), l: Some(l), ..Default::default() });
        let fin = self.dire(if mortel { "duel_mort" } else { "duel_vie" }, Scene { a: Some(g), b: Some(v), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Duel, l, if mortel { poids } else { poids - 14 }, if mortel { format!("{} tue {} en duel", tp(g), tp(v)) } else { format!("Duel {} et {}", dp(p), dp(c)) },
            format!("{motif} {defi} {fin}"),
            &[(Role::Acteur, p), (Role::Acteur, c)], &causes);
        for x in [p, c] { if x != v || !mortel { self.reputer(x, Renom::Brave, if x == p { 30 } else { 20 }, e); } }
        if mortel {
            for q in self.parente(v) {
                let w = match self.proche(q, v) { 3 => -62, 2 => -42, _ => continue };
                self.retenir(q, g, w, e, format!("la mort {} en duel", dp(v)));
            }
            let cs = self.accorder(v, "tué en duel");
            self.ensanglanter(g, v, e);
            self.mourir(v, cs, e);
            self.prendre_sa_lame(g, v, l);
        } else {
            self.retenir(v, g, -30, e, "un duel perdu devant tous".into());
            let nobles_coeurs = self.personnes[g].traits.honneur > 50 && self.personnes[v].traits.honneur > 50;
            if self.alea.pct(50) { self.nouer(v, g, nobles_coeurs, if nobles_coeurs { "ami_duel" } else { "rival_duel" }, vec![e]); }
        }
    }

    pub(super) fn assassiner(&mut self, p: Pid, c: Pid, motif: String, causes: Vec<Eid>) -> bool {
        if self.joue(c) { self.aller_trouver(p, Affaire::Venger, causes.last().copied().unwrap_or(0)); return true; }
        let l = self.personnes[c].lieu;
        let (tp_, tc) = (self.personnes[p].traits, self.personnes[c].traits);
        let ailleurs = self.personnes[p].lieu != l;
        let bourse = match self.personnes[p].maison { Some(m) if self.decideur(m) == Some(p) => Bourse::Maison(m), _ => Bourse::Personne(p) };
        let moyen = if ailleurs && self.solde(bourse) >= 15 { Moyen::Sbire } else if self.personnes[p].jet != Jet::Rien && self.savoir(p, Savoir::Tir) >= 25 { Moyen::Fleche } else if tp_.ruse > tp_.armes { Moyen::Poison } else { Moyen::Lame };
        if ailleurs && moyen != Moyen::Sbire && self.alea.pct(50) { return false; }
        if moyen == Moyen::Sbire { self.payer(bourse, Bourse::Lieu(l), 15); }
        let chance = 42 + tp_.ruse / 3 - tc.ruse / 4 - self.rang(c) * 3 + if moyen == Moyen::Sbire { 6 } else { 0 } - if ailleurs { 6 } else { 0 };
        let garde = self.ami_de(c, |x| x != p && self.personnes[x].lieu == l);
        let chance = chance - if garde.is_some() { 16 } else { 0 };
        let reussi = self.alea.pct(chance.clamp(10, 85));
        let rang = self.rang(c);
        let sc = || Scene { a: Some(p), b: Some(c), l: Some(l), mots: &[] };
        let comment = self.dire(match moyen { Moyen::Poison => "poison", Moyen::Lame => "lame", Moyen::Sbire => "sbire", Moyen::Fleche => "fleche" }, sc());
        let ouverture = self.ambiance(l);
        let suite = self.dire(if reussi { "succes" } else { "echec" }, sc());
        let texte = format!("{ouverture}{motif} {comment} {suite}");
        if !reussi {
            let e = self.evt(Genre::Complot, l, 24 + rang * 8, format!("{} échappe à la mort", tp(c)),
                texte, &[(Role::Acteur, p), (Role::Victime, c)], &causes);
            if let Some(x) = garde {
                let t = self.dire("ami_garde", Scene { a: Some(x), b: Some(c), ..Default::default() });
                self.evts[e].texte.push_str(&format!(" {t}"));
                self.evts[e].acteurs.push((Role::Temoin, x));
                self.personnes[x].evts.push(e);
                self.retenir(c, x, 50, e, "une vie sauvée".into());
            }
            if self.alea.pct(65 - tp_.ruse / 4) {
                let d = self.dire("decouvert", sc());
                self.evts[e].texte.push_str(&format!(" {d}"));
                self.reputer(p, Renom::Cruel, 60, e);
                self.retenir(c, p, -85, e, "une tentative d'assassinat".into());
                for q in self.parente(c) {
                    if self.proche(q, c) == 3 { self.retenir(q, p, -50, e, format!("la tentative d'assassinat contre {}", tp(c))); }
                }
                self.juger(p, c, 70, "pour avoir voulu tuer", vec![e]);
            }
            return true;
        }
        let e = self.evt(Genre::Meurtre, l, 38 + rang * 11, format!("Meurtre {}", dp(c)),
            texte, &[(Role::Acteur, p), (Role::Victime, c)], &causes);
        let vrai = self.rumeur(Sujet::Meurtre { tueur: p, victime: c }, true, e, None, "quelqu'un a vu, ou deviné juste".into());
        self.apprendre(p, vrai, None);
        // Des témoins ?
        let mut vu = false;
        for q in self.par_lieu[l].clone() {
            if q == p || q == c || self.age(q) < 12 { continue; }
            let pct = if self.proche(q, c) == 3 { 7 } else { 1 };
            if self.alea.pct(pct) {
                self.evts[e].acteurs.push((Role::Temoin, q));
                self.personnes[q].evts.push(e);
                self.apprendre(q, vrai, None);
                vu = true;
            }
        }
        let cs = self.accorder(c, "assassiné");
        let proches: Vec<Pid> = {
            let mut v: Vec<Pid> = self.parente(c).into_iter().filter(|&q| q != p && self.adulte(q) && self.proche(q, c) >= 2).collect();
            v.sort_by_key(|&q| (-self.proche(q, c), q));
            v
        };
        let ami = self.ami_de(c, |x| x != p);
        if moyen == Moyen::Lame { self.ensanglanter(p, c, e); }
        self.mourir(c, cs, e);
        if !vu {
            if let Some(k) = proches.first().copied().or(ami) { if self.alea.pct(70) { self.soupconner(k, c, p, e); } }
        }
        true
    }

    /// Le deuil cherche un coupable. Il ne trouve pas toujours le bon.
    pub(super) fn soupconner(&mut self, k: Pid, victime: Pid, tueur: Pid, e: Eid) {
        let l = self.personnes[victime].lieu;
        let mut m: Option<(i32, Pid)> = None;
        let mut candidats = self.nobles();
        candidats.extend(&self.par_lieu[l]);
        if self.vivant(tueur) { candidats.push(tueur); }
        candidats.sort_unstable();
        candidats.dedup();
        for x in candidats {
            if x == k || !self.adulte(x) || self.proche(k, x) == 3 { continue; }
            let s = -self.opinion(k, x) + self.alea.i32(0, 45) + if x == tueur { 28 } else { 0 }
                + if self.personnes[victime].souvenirs.iter().any(|s| s.cible == x && s.poids < -30) { 25 } else { 0 };
            if m.is_none_or(|(b, _)| s > b) { m = Some((s, x)); }
        }
        let Some((s, x)) = m else { return };
        if s < 42 { return; }
        let vrai = x == tueur;
        let r = self.rang(k).max(self.rang(x));
        let lien = self.lien(k, victime).unwrap_or("un proche");
        let txt = self.dire("soupcon", Scene { a: Some(k), b: Some(x), mots: &[("lien", lien.into())], ..Default::default() });
        let ev = self.evt(Genre::Rumeur, l, if vrai { 14 } else { 22 } + r * 4, format!("{} soupçonne {}", tp(k), tp(x)),
            format!("{txt} {}", if vrai { "C'est juste." } else { "C'est faux." }), &[(Role::Acteur, k), (Role::Evoque, x), (Role::Evoque, victime)], &[e]);
        let c = self.rumeur(Sujet::Meurtre { tueur: x, victime }, vrai, ev, None, format!("les soupçons {}", dp(k)));
        self.apprendre(k, c, None);
    }

    fn comploter(&mut self, p: Pid, m: Mid) -> bool {
        let t = self.personnes[p].traits;
        let Some(chef) = self.maisons[m].chef else { return false };
        if p == chef || t.ambition < 62 { return false; }
        let h = self.heritiers(m);
        let place = h.iter().position(|&x| x == p).unwrap_or(99);
        let regent = self.maisons[m].regent == Some(p);
        let titre = if m == self.trone { "le Haut-Siège" } else { "la tête de la maison" };
        let dette: Vec<Eid> = self.pire_contre(p, chef).map(|s| s.evt).into_iter().collect();
        if (place == 0 || regent && place <= 2) && t.honneur < 42 && self.opinion(p, chef) < 48 + (t.ambition - 62)
            && self.alea.pct(if self.proche(p, chef) == 3 { 14 } else { 40 })
        {
            let motif = if regent { format!("{} gouverne au nom {}, qui grandit trop vite.", tp(p), dp(chef)) }
                else { format!("Entre {} et {titre}, il ne reste que {}.", tp(p), if let Some(x) = self.lien(p, chef) { format!("{x}, {}", tp(chef)) } else { tp(chef) }) };
            let mut c = dette;
            c.extend(self.dernier_evt(p, Genre::Succession));
            return self.assassiner(p, chef, motif, c);
        }
        // Salir l'héritier : un faux bien placé vaut une armée.
        if place == 1 && t.ruse > 52 && t.honneur < 52 && self.alea.pct(45) {
            let aine = h[0];
            let Some(mere) = self.personnes[aine].mere else { return false };
            if self.contestes.contains(&aine) { return false; }
            let cand: Vec<Pid> = self.vivants.iter().copied().filter(|&x| !self.femme(x) && x != p && self.proche(x, mere) == 0
                && Some(x) != self.personnes[aine].pere && self.age(x) >= self.age(aine) + 18).collect();
            if cand.is_empty() { return false; }
            let faux = *self.alea.choix(&cand);
            let l = self.personnes[p].lieu;
            let vrai = self.personnes[aine].pere_reel == Some(faux);
            let e = self.evt(Genre::Complot, l, 44 + if m == self.trone { 10 } else { 0 }, format!("Le mensonge {}", dp(p)),
                format!("{} veut l'héritage {}. Une lettre forgée, trois serviteurs bien payés, et l'on commence à dire que le vrai père est {}.", tp(p), dp(aine), tp(faux)),
                &[(Role::Acteur, p), (Role::Victime, aine), (Role::Evoque, faux)], &dette);
            let c = self.rumeur(Sujet::Batard { enfant: aine, pere: faux }, vrai, e, Some(p), format!("inventée par {}", tp(p)));
            let mut gens: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| self.adulte(q) && q != p).collect();
            // L'auteur sait que c'est faux : il ne fait que semer.
            for _ in 0..5 {
                if gens.is_empty() { break; }
                let i = self.alea.entre(0, gens.len() as i64 - 1) as usize;
                let q = gens.swap_remove(i);
                if self.personnes[q].traits.ruse < 78 && !self.concerne(q, c) { self.apprendre(q, c, Some(p)); }
            }
            return true;
        }
        false
    }

    fn user_des_secrets(&mut self, p: Pid) -> bool {
        let t = self.personnes[p].traits;
        for c in self.personnes[p].croyances.keys().copied().collect::<Vec<_>>() {
            if self.concerne(p, c) { continue; }
            let r = self.rumeurs[c].clone();
            let (cible, quoi) = match r.sujet {
                Sujet::Mage { qui } => (qui, "un don caché"),
                Sujet::Batard { enfant, .. } => match self.personnes[enfant].mere { Some(m) => (m, "la naissance d'un enfant"), None => continue },
                Sujet::Meurtre { tueur, .. } => (tueur, "du sang sur les mains"),
            };
            if !self.vivant(cible) || self.joue(cible) || cible == p || !self.adulte(cible) { continue; }
            if t.avidite > 60 && t.ruse > 48 && t.honneur < 50 && self.personnes[cible].or >= 12
                && !self.personnes[cible].souvenirs.iter().any(|s| s.cible == p && s.motif == "un chantage") && self.alea.pct(40)
            {
                let l = self.personnes[cible].lieu;
                let n = (self.personnes[cible].or / 2).min(60);
                let n = self.payer(Bourse::Personne(cible), Bourse::Personne(p), n);
                let mut txt = self.dire("chantage", Scene { a: Some(p), b: Some(cible), mots: &[("quoi", quoi.into()), ("n", n.to_string())], ..Default::default() });
                if !r.vraie { txt.push_str(" C'est pourtant un mensonge, mais un mensonge peut suffire à perdre quelqu'un."); }
                let e = self.evt(Genre::Chantage, l, 20 + self.rang(cible) * 6, format!("{} fait chanter {}", tp(p), tp(cible)),
                    txt,
                    &[(Role::Acteur, p), (Role::Acteur, cible)], &[r.evt]);
                self.retenir(cible, p, -62, e, "un chantage".into());
                return true;
            }
            match r.sujet {
                Sujet::Mage { qui } if t.piete > 68 && self.opinion(p, qui) < 15 && self.alea.pct(35) => return self.proces(p, qui, c, vec![r.evt]),
                Sujet::Batard { enfant, .. } if self.personnes[enfant].maison.is_some() && (t.honneur > 58 || self.opinion(p, enfant) < 0) && self.alea.pct(45) => {
                    if self.dernier_evt(enfant, Genre::Revelation).is_some() { continue; }
                    let l = self.maisons[self.personnes[enfant].maison.unwrap()].siege;
                    let txt = self.dire("sang_faux", Scene { a: Some(p), b: Some(enfant), ..Default::default() });
                    let e = self.evt(Genre::Revelation, l, 46, format!("On met en doute le sang {}", dp(enfant)),
                        format!("{txt}{}", if r.vraie { " C'est la vérité." } else { " C'est faux, mais qui peut encore le prouver ?" }),
                        &[(Role::Acteur, p), (Role::Victime, enfant)], &[r.evt]);
                    self.retenir(enfant, p, -66, e, "le mot « bâtard », lancé devant tous".into());
                    for q in self.par_lieu[l].clone() {
                        if !self.concerne(q, c) && self.alea.pct(60) { self.apprendre(q, c, Some(p)); }
                    }
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    pub(super) fn proces(&mut self, p: Pid, c: Pid, r: Cid, mut causes: Vec<Eid>) -> bool {
        let faute = match self.rumeurs[r].sujet {
            Sujet::Meurtre { victime, .. } => format!("du meurtre {}", dp(victime)),
            _ => "de sorcellerie".into(),
        };
        let deja = self.personnes[c].evts.iter().any(|&e| self.evts[e].genre == Genre::Proces && self.evts[e].titre.contains(&faute));
        if deja || !self.adulte(c) { return false; }
        causes.push(self.rumeurs[r].evt);
        let l = self.maisons[self.suzerain(c)].siege;
        let innocent = !self.rumeurs[r].vraie;
        let mut texte = self.dire("accuse", Scene { a: Some(p), b: Some(c), mots: &[("faute", faute.clone())], ..Default::default() });
        if innocent { texte = format!("{texte} {}", self.dire("innocent", Scene { a: Some(p), b: Some(c), ..Default::default() })); }
        let e = self.evt(Genre::Proces, l, 26 + self.rang(c) * 8 + if innocent { 8 } else { 0 }, format!("{} accusé{} {faute}", tp(c), self.e(c)), texte,
            &[(Role::Acteur, p), (Role::Evoque, c)], &causes);
        self.retenir(c, p, -52, e, "une accusation publique".into());
        for q in self.par_lieu[l].clone() {
            if q != c && self.alea.pct(50) { self.apprendre(q, r, Some(p)); }
        }
        let mage = matches!(self.rumeurs[r].sujet, Sujet::Mage { .. });
        if mage && !innocent && self.personnes[c].don == Don::Cache { self.personnes[c].don = Don::Connu; }
        if self.joue(c) { self.aller_trouver(p, Affaire::Justice, e); return true; }
        let sev = if mage { 25 } else { 45 };
        self.juger(c, p, sev, if mage { "pour sorcellerie" } else { "pour meurtre" }, vec![e]);
        true
    }

    /// Le suzerain tranche selon ce qu'il croit et qui il aime.
    fn juger(&mut self, accuse: Pid, plaignant: Pid, severite: i32, pourquoi: &str, mut causes: Vec<Eid>) {
        let m = self.suzerain(accuse);
        let chef = self.decideur(m) == Some(accuse);
        let juge = if chef { if m == self.trone { None } else { self.decideur(self.trone) } } else { self.decideur(m) };
        let Some(j) = juge else { return };
        if j == accuse || j == plaignant && self.alea.pct(20) { return; }
        let tj = self.personnes[j].traits;
        let mut s = self.opinion(j, accuse) - self.opinion(j, plaignant) / 2 + tj.compassion / 3 + self.alea.i32(-15, 15) - severite;
        if pourquoi.contains("sorcellerie") { s -= tj.piete / 3; }
        if let Some((poids, e)) = self.plaider(accuse, j, plaignant, &causes) { s += poids; causes.push(e); }
        let l = self.personnes[j].lieu;
        let rang = self.rang(accuse);
        if chef {
            if s < 0 {
                let txt = self.dire("comparaitre", Scene { a: Some(accuse), mots: &[("motif", pourquoi.into())], ..Default::default() });
                let e = self.evt(Genre::Affront, l, 40, format!("{} refuse de comparaître", tp(accuse)), txt,
                    &[(Role::Acteur, accuse), (Role::Acteur, j)], &causes);
                self.reputer(accuse, Renom::Lache, 35, e);
                self.retenir(j, accuse, -55, e, "un refus de comparaître".into());
                self.retenir(accuse, j, -45, e, "une convocation humiliante".into());
            }
            return;
        }
        let motif = pourquoi.to_string();
        if s < -48 {
            let txt = self.dire("execution", Scene { a: Some(j), b: Some(accuse), l: Some(l), mots: &[("motif", motif)] });
            let e = self.evt(Genre::Proces, l, 34 + rang * 12, format!("Exécution {}", dp(accuse)), txt,
                &[(Role::Acteur, j), (Role::Victime, accuse)], &causes);
            self.reputer(j, Renom::Cruel, 35, e);
            for q in self.parente(accuse) {
                let mut w = match self.proche(q, accuse) { 3 => -84, 2 => -56, 1 => -28, _ => continue };
                if self.croit_meurtrier(q, accuse) { w = w * 2 / 3; }
                self.retenir(q, j, w, e, format!("l'exécution {}", dp(accuse)));
                self.retenir(q, plaignant, w / 2, e, format!("la dénonciation {}", dp(accuse)));
            }
            let cs = self.accorder(accuse, "exécuté");
            self.mourir(accuse, cs, e);
        } else if s < 5 {
            let loin: Vec<Lid> = (0..self.lieux.len()).filter(|&x| self.lieux[x].proprietaire != m).collect();
            if loin.is_empty() { return; }
            let v = *self.alea.choix(&loin);
            let txt = self.dire("exil", Scene { a: Some(j), b: Some(accuse), l: Some(l), mots: &[("vers", tl(v)), ("motifM", crate::export::majuscule(&motif)), ("motif", motif)] });
            let e = self.evt(Genre::Proces, l, 26 + rang * 9, format!("Exil {}", dp(accuse)), txt,
                &[(Role::Acteur, j), (Role::Acteur, accuse)], &causes);
            self.retenir(accuse, j, -72, e, "l'exil".into());
            for q in self.parente(accuse) {
                if self.proche(q, accuse) == 3 { self.retenir(q, j, -38, e, format!("l'exil {}", dp(accuse))); }
            }
            if self.personnes[accuse].maison.is_some() { self.affilier(accuse, None); self.personnes[accuse].metier = Metier::Chevalier; }
            self.placer(accuse, v);
            for h in 0..self.maisons.len() { if self.maisons[h].regent == Some(accuse) { self.maisons[h].regent = None; } }
        } else {
            let txt = self.dire("grace", Scene { a: Some(j), b: Some(accuse), ..Default::default() });
            let e = self.evt(Genre::Proces, l, 14 + rang * 5, format!("{} gracié{}", tp(accuse), self.e(accuse)), txt, &[(Role::Acteur, j), (Role::Evoque, accuse), (Role::Evoque, plaignant)], &causes);
            self.reputer(j, Renom::Juste, 45, e);
            self.retenir(accuse, j, 35, e, "une grâce".into());
            self.retenir(plaignant, j, -30, e, "une justice refusée".into());
        }
    }

    fn pardonner(&mut self, p: Pid) -> bool {
        if self.personnes[p].traits.compassion < 66 { return false; }
        let Some(s) = self.pire(p) else { return false };
        if self.date - s.date < 96 || self.poids_actuel(&s) < -75 || !self.alea.pct(30) || !self.adulte(s.cible) { return false; }
        let (c, l) = (s.cible, self.personnes[s.cible].lieu);
        let txt = self.dire("pardon", Scene { a: Some(p), b: Some(c), mots: &[("m", s.motif.clone())], ..Default::default() });
        let e = self.evt(Genre::Reconciliation, l, 20 + self.rang(p).max(self.rang(c)) * 5, format!("{} pardonne à {}", tp(p), tp(c)), txt, &[(Role::Acteur, p), (Role::Acteur, c)], &[s.evt]);
        for x in self.personnes[p].souvenirs.iter_mut().filter(|x| x.cible == c && x.poids < 0) { x.poids /= 4; }
        self.reputer(p, Renom::Juste, 55, e);
        self.retenir(c, p, 45, e, "un pardon inattendu".into());
        true
    }
}
