//! Naître, aimer, se marier, hériter, mourir.

use super::*;

impl Monde {
    pub(super) fn mortalite(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("mortalite", p);
            // Le joueur ne meurt pas de maladie dans son dos ; la vieillesse, elle, ne prévient personne.
            if self.joue(p) && self.age(p) + self.personnes[p].usure < 60 { continue; }
            let a = self.age(p) + self.personnes[p].usure;
            let risque = match a {
                i32::MIN..=0 => 80,
                1..=5 => 12,
                6..=45 => 2,
                46..=58 => 7,
                59..=68 => 75,
                69..=78 => 180,
                _ => 420,
            };
            if self.alea.sur10k(risque) { self.mort_naturelle(p); continue; }
            // Le reste a une raison, et la chronique la cite.
            if let Some(peine) = self.peine_de(p) { if self.alea.sur10k(peine.3) { self.mourir_de_peine(p, peine); } }
        }
    }

    fn mort_naturelle(&mut self, p: Pid) {
        let (l, rang, age) = (self.personnes[p].lieu, self.rang(p), self.age(p));
        // Un mage aimant peut payer de sa vie pour retenir la mort.
        if age < 40 && self.tenter_guerison(p) {
            return;
        }
        if (12..60).contains(&age) && self.personnes[p].usure <= 8 && self.soigner_par_les_herbes(p, &[]) { return; }
        let use_ = self.personnes[p].usure > 8;
        let cause = if use_ { "consumé par sa propre magie" } else if age < 12 { "emporté par une fièvre d'enfance" }
            else if age > 60 { "éteint de vieillesse" } else { *self.alea.choix(&["emporté par la maladie", if rang >= 1 { "tombé de cheval" } else { "tombé d'un toit" }, "pris par une mauvaise fièvre"]) };
        let cause = self.accorder(p, cause);
        let poids = [3, 5, 14, 34, 42][rang as usize].min(if age < 12 { 8 } else { 99 });
        let cle = if use_ { "mort_magie" } else if age < 12 { "mort_petite" } else if age > 60 { if rang >= 2 { "mort_age" } else { "mort_vieillesse" } } else if cause.starts_with("tombé") { "mort_chute" } else { "mort_maladie" };
        let ans = if age < 1 { "quelques mois".into() } else { format!("{age} an{}", if age > 1 { "s" } else { "" }) };
        let mots = [("n", age.to_string()), ("ans", ans), ("cause", cause.clone()), ("quoi", if rang >= 1 { "cheval" } else { "toit" }.into())];
        let texte = self.dire(cle, Scene { a: Some(p), l: Some(l), mots: &mots, ..Default::default() });
        let mut causes = vec![];
        if use_ { causes.extend(self.dernier_evt(p, Genre::Magie)); }
        let e = self.evt(Genre::Mort, l, poids, format!("Mort {}", dp(p)),
            texte,
            &[(Role::Victime, p)], &causes);
        self.mourir(p, cause, e);
    }

    /// "emporté par..." devient "emportée par..." pour une femme.
    pub(super) fn accorder(&self, p: Pid, s: &str) -> String {
        if !self.femme(p) { return s.to_string(); }
        match s.split_once(' ') {
            Some((t, r)) => format!("{t}e {r}"),
            None => format!("{s}e"),
        }
    }

    pub fn mourir(&mut self, p: Pid, cause: String, e: Eid) {
        if !self.vivant(p) { return; }
        self.personnes[p].mort = Some(self.date);
        self.personnes[p].cause_mort = cause;
        self.personnes[p].evt_mort = Some(e);
        oter(&mut self.vivants, p);
        // Ni les geôles, ni l'autel, ni les bois ne gardent un mort, et il ne cherche plus personne.
        self.captifs.retain(|k| k.qui != p);
        self.ennemis.retain(|k| k.qui != p);
        self.asiles.retain(|a| a.qui != p);
        self.quitter_les_bois(p);
        for k in &mut self.malades { if k.garde == Some(p) { k.garde = None; } }
        let (l, m) = (self.personnes[p].lieu, self.personnes[p].maison);
        oter(&mut self.par_lieu[l], p);
        if let Some(m) = m { oter(&mut self.par_maison[m], p); }
        let conjoint = self.personnes[p].conjoint.take();
        if let Some(c) = conjoint {
            self.personnes[c].conjoint = None;
            self.laisser_attendre(p, c, e);
        }
        let enfants: Vec<Pid> = self.personnes[p].enfants.iter().copied().filter(|&c| self.vivant(c)).collect();
        // L'or passe à celui à qui on l'a promis, à l'aîné, sinon au conjoint, sinon à celui à qui l'on a tout appris, sinon il reste au village.
        let suite = conjoint.or_else(|| self.eleve_de(p).filter(|&q| m.is_none() && self.personnes[q].maison.is_none()));
        let h = self.prefere(p).or(suite);
        self.partager_entre_tous(p, l, e);
        let vers = h.map(Bourse::Personne).unwrap_or(Bourse::Lieu(self.personnes[p].lieu));
        let or = self.personnes[p].or();
        self.payer(Bourse::Personne(p), vers, or);
        if let (Some(h), None) = (h, m) { self.se_disputer_l_heritage(p, h, or, e); }
        self.leguer(p, h, e);
        self.leguer_ses_dettes(p, h, e);
        self.reprendre_le_flambeau(p, e);
        if !self.joue(p) && self.adulte(p) && (self.personnes[p].don == Don::Connu || m.is_some() && self.evts[e].causes.iter().any(|&c| self.evts[c].genre == Genre::Bataille)) { self.a_enterrer.push((p, e)); }
        // Les champs suivent l'or.
        let terres = std::mem::take(&mut self.personnes[p].terres);
        if let Bourse::Personne(h) = vers { if self.personnes[h].maison.is_none() { self.personnes[h].terres = (self.personnes[h].terres + terres).min(8); if terres > 0 { let puine = enfants.iter().copied().find(|&c| c != h && self.personnes[c].lieu == l && self.personnes[c].maison.is_none()); self.attester(l, Disputable::Champ, h, puine, e); } } }
        // Les rancunes s'héritent.
        let legs: Vec<Souvenir> = self.personnes[p].souvenirs.iter()
            .filter(|s| self.poids_actuel(s) <= -40 && self.vivant(s.cible)).cloned().collect();
        for &c in &enfants {
            if self.age(c) < 6 { continue; }
            for s in &legs {
                if s.cible == c || self.proche(c, s.cible) == 3
                    || self.personnes[c].souvenirs.iter().any(|x| x.evt == s.evt && x.cible == s.cible) { continue; }
                let poids = self.poids_actuel(s) * 3 / 4;
                self.personnes[c].souvenirs.push(Souvenir {
                    cible: s.cible, poids, evt: s.evt, date: self.date, herite_de: Some(p), motif: s.motif.clone(),
                });
            }
        }
        for m in 0..self.maisons.len() {
            if self.maisons[m].regent == Some(p) {
                self.maisons[m].regent = None;
                if self.maisons[m].chef.is_some_and(|c| self.vivant(c) && !self.adulte(c)) {
                    self.nommer_regent(m);
                }
            }
            if self.maisons[m].chef == Some(p) {
                self.maisons[m].chef = None;
                self.a_regler.push((m, e));
            }
        }
    }

    pub(super) fn naissances(&mut self) {
        let cible = self.monde_attendu();
        let berceaux: Vec<i32> = (0..self.lieux.len()).map(|l| self.place_au_monde(l)).collect();
        let neiges: Vec<Option<Eid>> = (0..self.lieux.len()).map(|l| self.neuf_mois_apres(l)).collect();
        for p in self.vivants.clone() {
            self.des_de("naissances", p);
            if !self.femme(p) || !(18..=43).contains(&self.age(p)) || !self.vivant(p) { continue; }
            let mari = self.personnes[p].conjoint.filter(|&h| !self.femme(h));
            let amant = self.personnes[p].amour.filter(|&a| self.vivant(a) && !self.femme(a)
                && Some(a) != mari && self.personnes[a].amour == Some(p)
                && self.personnes[a].lieu == self.personnes[p].lieu
                && self.personnes[p].traits.honneur < 62);
            let maison = self.personnes[p].maison;
            let mut chance = if mari.is_some() { 178 } else if amant.is_some() { 50 } else { continue };
            chance = match maison {
                // On fait des enfants tant qu'il y a de quoi les nourrir : ceux qui seront de trop viendront plus tard.
                Some(m) => chance * (20 + (self.maisons[m].or() / (self.par_maison[m].len() as i64 + 1)) as i32 * 8).clamp(30, 120) / 100,
                // Chaque village fait les siens, selon ce que ses champs peuvent porter.
                None => { let r = berceaux[self.personnes[p].lieu]; chance * r / 100 * r / 100 * r / 100 }
            };
            let neige = neiges[self.personnes[p].lieu].filter(|_| mari.is_some());
            if neige.is_some() { chance *= 3; }
            let n = self.personnes[p].enfants.len() as i32;
            if n > 4 { chance /= 3; }
            // Le ventre vide, on perd l'enfant ; la peste au village, on dort chacun de son côté.
            if maison.is_none() && self.famine_ici(self.personnes[p].lieu).is_some() { chance /= 4; } else if self.peste_ici(self.personnes[p].lieu).is_some() { chance /= 2; }
            if !self.alea.sur10k(chance) { continue; }
            // Pas deux naissances en moins d'un an.
            if self.personnes[p].enfants.last().is_some_and(|&c| self.date - self.personnes[c].naissance < 12) { continue; }

            let reel = match (mari, amant) {
                (Some(h), Some(a)) => if self.alea.pct(55) { a } else { h },
                (Some(h), None) => h,
                (None, Some(a)) => a,
                _ => continue,
            };
            let (l, fam) = (self.personnes[p].lieu, match (maison, mari) {
                (Some(m), _) => self.maisons[m].famille,
                (None, Some(h)) => self.personnes[h].famille,
                _ => self.personnes[p].famille,
            });
            let (fam, nomme) = if maison.is_none() { self.nom_du_foyer(p, mari, fam) } else { (fam, String::new()) };
            let e = self.enfant(p, mari, Some(reel), maison, fam);
            let poids = if maison.is_some() { if mari.is_some_and(|h| self.rang(h) >= 3) || self.rang(p) >= 3 { 14 } else { 10 } } else { 3 };
            let mut causes: Vec<Eid> = if Some(reel) != mari { self.dernier_evt(p, Genre::Amour).into_iter().collect() }
                else { self.dernier_evt(p, Genre::Mariage).into_iter().collect() };
            let cle = match mari { Some(h) if h == reel => "naissance", Some(_) => "naissance_cachee", None => "naissance_seule" };
            let mots = [("un", if self.femme(e) { "une fille" } else { "un fils" }.to_string()), ("x", tp(e)), ("p", tp(reel)), ("dp", dp(reel))];
            let texte = self.dire(cle, Scene { a: Some(p), b: mari, l: Some(l), mots: &mots });
            causes.extend(neige.filter(|_| Some(reel) == mari));
            let texte = texte + &nomme;
            let mut ac = vec![(Role::Acteur, p), (Role::Evoque, e)];
            if let Some(h) = mari { ac.push((Role::Evoque, h)); }
            if Some(reel) != mari { ac.push((Role::Evoque, reel)); }
            let ev = self.evt(Genre::Naissance, l, if Some(reel) != mari && maison.is_some() { 38 } else { poids },
                format!("Naissance {}", dp(e)), texte, &ac, &causes);
            self.personnes[e].evt_naissance = Some(ev);
            if Some(reel) != mari {
                let c = self.rumeur(Sujet::Batard { enfant: e, pere: reel }, true, ev, None, "un secret gardé par la mère".into());
                self.apprendre(p, c, None);
                self.apprendre(reel, c, Some(p));
            }
            // Mourir en couches.
            if self.alea.sur10k(110) && !self.joue(p) {
                let t = self.dire("mort_en_couches", Scene { a: Some(p), b: Some(e), l: Some(l), ..Default::default() });
                let d = self.evt(Genre::Mort, l, if maison.is_some() { 24 } else { 5 }, format!("{} meurt en couches", tp(p)),
                    t, &[(Role::Victime, p), (Role::Evoque, e)], &[ev]);
                self.mourir(p, "morte en couches".into(), d);
            }
        }
        // Des visages sortent de la foule quand la chronique se vide.
        while (self.vivants.len() as i32) < cible * 9 / 10 {
            let a = self.alea.i32(18, 30);
            let l = self.ou_il_y_a_de_la_place();
            self.roturier_de(l, a);
        }
    }

    // ---------- Mariages ----------

    pub(super) fn mariages(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("mariages", p);
            if !self.vivant(p) || self.joue(p) || self.a_l_ecart(p) || self.personnes[p].conjoint.is_some() || self.promis(p).is_some() || self.attend(p) { continue; }
            let age = self.age(p);
            if !(18..=if self.femme(p) { 38 } else { 50 }).contains(&age) { continue; }
            if !self.alea.pct(if self.personnes[p].maison.is_some() { 7 } else { 4 }) { continue; }
            match self.personnes[p].maison {
                Some(m) => self.mariage_noble(p, m),
                None => {
                    let sexe = self.personnes[p].sexe;
                    let l = self.personnes[p].lieu;
                    let cand: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| {
                        let y = &self.personnes[q];
                        y.lieu == l && !self.joue(q) && !self.a_l_ecart(q) && y.sexe != sexe && y.maison.is_none() && y.conjoint.is_none()
                            && (18..=45).contains(&self.age(q)) && self.proche(p, q) == 0
                    }).collect();
                    let aime = self.personnes[p].amour.filter(|a| cand.contains(a));
                    let q = aime.or_else(|| cand.into_iter().max_by_key(|&q| (self.opinion(p, q), q)));
                    let paire = match q { Some(q) => Some((p, q)), None => self.chercher_a_cote(p) };
                    if let Some((p, q)) = paire {
                        let aveu = self.dernier_evt(p, Genre::Amour).filter(|&e| self.personnes[p].amour == Some(q) && self.evts[e].acteurs.iter().any(|a| a.1 == q));
                        let causes = aveu.or_else(|| self.vecu(p, q).or_else(|| self.vecu(q, p)).map(|v| v.1)).into_iter().collect();
                        self.celebrer(p, q, None, causes);
                    }
                }
            }
        }
    }

    fn mariage_noble(&mut self, p: Pid, m: Mid) {
        let Some(d) = self.decideur(m) else { return };
        // L'amour contre le devoir : épouser qui l'on aime, contre l'avis du chef.
        if let Some(a) = self.personnes[p].amour {
            let t = self.personnes[p].traits;
            if self.vivant(a) && self.personnes[a].conjoint.is_none() && self.promis(a).is_none() && self.personnes[a].sexe != self.personnes[p].sexe
                && self.personnes[a].amour == Some(p) && self.proche(p, a) == 0
                && t.courage + 40 > t.honneur + self.alea.i32(-20, 40)
            {
                let cause: Vec<Eid> = self.dernier_evt(p, Genre::Amour).into_iter().collect();
                let e = self.celebrer(p, a, Some(m), cause);
                if d != p {
                    self.evts[e].texte.push_str(&format!(" {} l'apprend trop tard, et ne pardonne pas l'affront.", tp(d)));
                    self.evts[e].acteurs.push((Role::Evoque, d));
                    self.evts[e].poids = 36;
                    self.retenir(d, p, -45, e, "un mariage conclu contre sa volonté".into());
                }
                return;
            }
        }
        // Un enfant du joueur attend qu'on lui en parle.
        if self.reserve(p) || self.joue(d) { return; }
        self.chercher_un_parti(p, m, d);
    }

    /// d fait le tour des bonnes familles pour p. Rend celui ou celle qu'on épouse, si l'on dit oui.
    pub(crate) fn chercher_un_parti(&mut self, p: Pid, m: Mid, d: Pid) -> Option<Pid> {
        let sexe = self.personnes[p].sexe;
        let mut meilleurs: Vec<(i32, Pid)> = vec![];
        for q in self.vivants.clone() {
            let y = &self.personnes[q];
            if y.sexe == sexe || self.joue(q) || y.conjoint.is_some() || !(18..=if self.femme(q) { 38 } else { 50 }).contains(&self.age(q))
                || self.proche(p, q) > 0 || self.promis(q).is_some() || self.reserve(q) { continue; }
            let score = match y.maison {
                Some(n) if n != m => {
                    let Some(dn) = self.decideur(n) else { continue };
                    // On ne frappe pas deux fois à une porte claquée.
                    if dn == d || self.joue(dn) || self.pire_contre(d, dn).is_some() { continue; }
                    40 + self.terres(n).len() as i32 * 5 + self.opinion(d, dn) / 2 + if n == self.trone { 20 } else { 0 }
                }
                Some(_) => continue,
                None if y.metier == Metier::Chevalier => 18,
                None if y.metier == Metier::Marchand => 12,
                _ => continue,
            };
            let s = score - (self.age(p) - self.age(q)).abs() + self.alea.i32(0, 25);
            meilleurs.push((s, q));
        }
        meilleurs.sort_unstable_by(|a, b| b.cmp(a));
        let &(_, q) = meilleurs.first()?;
        if let Some(n) = self.personnes[q].maison {
            let dn = self.decideur(n).unwrap();
            let avis = self.opinion(dn, d) + self.terres(m).len() as i32 * 4 + self.alea.i32(-25, 25);
            if avis < -5 {
                let l = self.maisons[n].siege;
                let causes = self.pire_grief(dn, m).map(|s| vec![s.evt]).unwrap_or_default();
                let refus = self.dire("refus", Scene { b: Some(dn), ..Default::default() });
                let grief = self.pire_grief(dn, m).map(|s| format!(" On devine pourquoi : {}.", s.motif)).unwrap_or_default();
                let qui = if d != p { tp(p) } else if self.femme(p) { "elle-même".into() } else { "lui-même".into() };
                let demande = self.dire("demande", Scene { a: Some(d), b: Some(q), mots: &[("qui", qui)], ..Default::default() });
                let texte = format!("{demande} {refus}{grief}");
                let e = self.evt(Genre::Affront, l, 30, format!("Les {} éconduits", tm(m)), texte,
                    &[(Role::Acteur, d), (Role::Acteur, dn), (Role::Evoque, p), (Role::Evoque, q)], &causes);
                self.retenir(d, dn, -38, e, "une demande en mariage refusée en public".into());
                return None;
            }
        }
        let cause = vec![];
        self.celebrer(p, q, Some(m), cause);
        Some(q)
    }

    pub(super) fn celebrer(&mut self, p: Pid, q: Pid, m: Option<Mid>, causes: Vec<Eid>) -> Eid {
        let l = self.personnes[p].lieu;
        let (mp, mq) = (self.personnes[p].maison, self.personnes[q].maison);
        let mut noble = mp.or(mq).is_some();
        noble |= m.is_some();
        let txt = self.dire(if noble { "noces" } else { "noces_simples" }, Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Mariage, l, if mp.is_some() && mq.is_some() { 24 } else if noble { 16 } else { 3 },
            format!("Mariage {} et {}", dp(p), dp(q)), txt,
            &[(Role::Acteur, p), (Role::Acteur, q)], &causes);
        // Aimer ailleurs, épouser par devoir.
        for (x, y) in [(p, q), (q, p)] {
            if let Some(a) = self.personnes[x].amour {
                if a != y && self.vivant(a) {
                    let t = self.dire("pense", Scene { a: Some(x), b: Some(a), ..Default::default() });
                    self.evts[e].texte.push_str(&format!(" {t}"));
                    if let Some(c) = self.dernier_evt(x, Genre::Amour) { self.evts[e].causes.push(c); }
                    if self.personnes[a].amour == Some(x) {
                        self.retenir(a, y, -40, e, format!("le mariage qui lui a pris {}", tp(x)));
                    }
                }
            }
        }
        self.unir(p, q);
        // Qui rejoint qui : le chef et l'héritier restent, sinon la femme suit son mari.
        let ancre = |w: &Monde, x: Pid| -> i32 {
            let Some(mx) = w.personnes[x].maison else { return 0 };
            if w.maisons[mx].chef == Some(x) { 4 } else if w.heritiers(mx).first() == Some(&x) { 3 }
            else if w.femme(x) { 1 } else { 2 }
        };
        let (reste, suit) = if ancre(self, p) >= ancre(self, q) { (p, q) } else { (q, p) };
        let m_reste = self.personnes[reste].maison;
        self.affilier(suit, m_reste);
        if noble { self.personnes[suit].metier = Metier::Noble; }
        let vers = self.personnes[reste].lieu;
        let de = self.personnes[suit].lieu;
        if !noble && de != vers {
            let t = self.dire("mariage_loin", Scene { a: Some(reste), b: Some(suit), l: Some(de), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {t}"));
            self.evts[e].poids = 8;
        }
        self.arriver(suit, vers, e);
        if let (Some(a), Some(b)) = (mp, mq) {
            if a != b {
                let (da, db) = (self.decideur(a), self.decideur(b));
                if let (Some(da), Some(db)) = (da, db) {
                    self.retenir(da, db, 28, e, "une alliance de sang".into());
                    self.retenir(db, da, 28, e, "une alliance de sang".into());
                }
            }
        }
        e
    }

    // ---------- Amours ----------

    pub(super) fn amours(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("amours", p);
            if !self.adulte(p) || self.age(p) > 55 || !self.vivant(p) || self.joue(p) || self.a_l_ecart(p) { continue; }
            if let Some(a) = self.personnes[p].amour {
                if !self.vivant(a) {
                    if self.alea.pct(4) { self.personnes[p].amour = None; }
                } else if self.alea.sur10k(60) { self.personnes[p].amour = None; }
                continue;
            }
            if !self.alea.sur10k(if self.personnes[p].maison.is_some() { 60 } else if self.personnes[p].conjoint.is_some() { 7 } else { 200 }) { continue; }
            let l = self.personnes[p].lieu;
            let meme = self.alea.pct(5);
            let cand: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && !self.joue(q) && !self.a_l_ecart(q) && self.personnes[q].lieu == l
                && self.adulte(q) && (self.age(q) - self.age(p)).abs() < 14 && self.proche(p, q) == 0
                && (self.personnes[q].sexe == self.personnes[p].sexe) == meme).collect();
            // On aime rarement au hasard : c'est quelqu'un qu'on a vu faire, ou souffrir, ou danser.
            let noces = self.evts.iter().rev().take_while(|e| self.date - e.date <= 6).position(|e| e.genre == Genre::Mariage && e.lieu == l).map(|i| (0, self.evts.len() - 1 - i, Vecu::Noces));
            let mut mieux: Option<(i32, Pid, Option<(i32, Eid, Vecu)>)> = None;
            for q in cand {
                let v = self.vecu(p, q).or_else(|| self.vecu(q, p)).or(noces);
                let n = self.opinion(p, q) + v.map_or(0, |v| v.0) + self.alea.i32(0, 60) - if self.personnes[q].conjoint.is_some() { 45 } else { 0 };
                if n > if v.is_some() { 20 } else { 60 } && mieux.as_ref().is_none_or(|m| n > m.0) { mieux = Some((n, q, v)); }
            }
            let Some((_, q, vecu)) = mieux else { continue };
            self.personnes[p].amour = Some(q);
            let partage = self.personnes[q].amour.is_none() && self.alea.pct(50);
            if partage { self.personnes[q].amour = Some(p); }
            let (cp, cq) = (self.personnes[p].conjoint, self.personnes[q].conjoint);
            let noble = self.personnes[p].maison.is_some() || self.personnes[q].maison.is_some();
            let interdit = cp.is_some() || cq.is_some() || (self.personnes[p].maison != self.personnes[q].maison && noble);
            if !noble && !interdit && !self.alea.pct(50) { continue; }
            let mut t = self.dire(if partage { "amour_partage" } else { "amour_seul" }, Scene { a: Some(p), b: Some(q), ..Default::default() });
            let obstacle = match (cp.is_some(), cq.is_some()) {
                (true, true) => "deux_maries",
                (true, false) | (false, true) => "un_marie",
                _ if interdit => "interdit",
                _ => "",
            };
            if let Some(v) = vecu { t = format!("{t} {}", self.dire_le_vecu(p, q, v)); }
            if !obstacle.is_empty() { t = format!("{t} {}", self.dire(obstacle, Scene::default())); }
            self.evt(Genre::Amour, l, if noble && partage { 26 } else if noble { 12 } else { 6 },
                format!("L'amour {} pour {}", dp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Evoque, q)], &vecu.map(|v| v.1).into_iter().collect::<Vec<_>>());
        }
    }

    // ---------- Successions ----------

    pub(crate) fn legitime(&self, p: Pid) -> bool {
        self.personnes[p].mere.is_none() || self.personnes[p].pere.is_some()
    }

    /// Ordre de succession : enfants par âge, puis petits-enfants, fratrie, autres parents.
    pub(crate) fn heritiers(&self, m: Mid) -> Vec<Pid> {
        let maison = &self.maisons[m];
        let ancien = maison.chef.or(maison.chefs.last().map(|c| c.0));
        let mut v: Vec<(i32, Date, Pid)> = self.membres(m).into_iter().filter(|&p| Some(p) != maison.chef).map(|p| {
            let q = &self.personnes[p];
            let r = if ancien.is_some_and(|a| self.testaments.contains(&(a, p))) { -1 } else if q.famille != maison.famille { 9 } else if !self.legitime(p) { 7 } else if let Some(a) = ancien {
                if q.pere == Some(a) || q.mere == Some(a) { 0 }
                else if self.parents(p).iter().any(|&x| self.parents(x).contains(&a)) { 1 }
                else { match self.proche(p, a) { 2 => 2, 1 => 3, _ => 5 } }
            } else { 5 };
            (r, q.naissance, p)
        }).collect();
        v.sort_unstable();
        v.into_iter().map(|x| x.2).collect()
    }

    fn croit_batard(&self, p: Pid, enfant: Pid) -> Option<Cid> {
        self.personnes[p].croyances.keys().copied()
            .find(|&c| matches!(self.rumeurs[c].sujet, Sujet::Batard { enfant: x, .. } if x == enfant))
    }

    pub(crate) fn regler_successions(&mut self) {
        let mut plus_tard = vec![];
        while let Some((m, e)) = self.a_regler.pop() {
            if !self.active(m) || self.maisons[m].chef.is_some() { continue; }
            // Il est mort loin d'ici, et l'on met encore son couvert.
            if !self.maison_prevenue(m, e) { plus_tard.push((m, e)); continue; }
            self.succession(m, e);
        }
        self.a_regler = plus_tard;
    }

    fn succession(&mut self, m: Mid, mort: Eid) {
        self.des("successions", m as u64);
        let h = self.heritiers(m);
        let Some(&aine) = h.first() else { return };
        let l = self.maisons[m].siege;
        let tenait = self.maisons[m].regent.take();
        let mut gagnant = aine;
        let ancien = self.maisons[m].chefs.last().unwrap().0;
        let siege = if m == self.trone { "le Haut-Siège" } else { "la maison" };
        // Un ambitieux conteste-t-il ?
        let rival = h.iter().copied().skip(1).filter(|&r| self.adulte(r) && self.personnes[r].famille == self.maisons[m].famille).filter_map(|r| {
            let b = self.croit_batard(r, aine);
            let mut s = self.personnes[r].traits.ambition - self.opinion(r, aine) / 2 - self.personnes[r].traits.honneur / 3;
            if b.is_some() { s += 45; }
            // Il avait les clés pendant que l'autre mourait au loin.
            if tenait == Some(r) { s += 18; }
            if !self.adulte(aine) { s += 25; }
            (s > 62).then_some((s, r, b))
        }).max();
        let e;
        if let Some((_, r, b)) = rival {
            let (mut pour, mut contre) = (0, 0);
            let mut camp_aine = vec![];
            for p in self.membres(m) {
                self.des_de("succession", p);
                if !self.adulte(p) || p == r || p == aine { continue; }
                let mut v = self.opinion(p, r) - self.opinion(p, aine) + self.alea.i32(-20, 20);
                if self.croit_batard(p, aine).is_some() { v += 50; }
                if !self.adulte(aine) { v += 15; }
                if v > 0 { pour += 1 } else { contre += 1; camp_aine.push(p) }
            }
            pour += self.personnes[r].traits.armes / 40;
            contre += self.personnes[aine].traits.armes / 50;
            let usurpe = pour > contre;
            let mut causes = vec![mort];
            let motif = match b {
                Some(c) => {
                    causes.push(self.rumeurs[c].evt);
                    format!("{} jure que {} n'est pas du sang de la maison", tp(r), tp(aine))
                }
                None if !self.adulte(aine) => format!("{} refuse de plier le genou devant un enfant", tp(r)),
                None => format!("{} tient {} pour indigne", tp(r), tp(aine)),
            };
            if b.is_none() {
                if let Some(s) = self.pire_contre(r, aine) { causes.push(s.evt); }
            }
            let ctx = format!("{} est mort{}, et {}. ", tp(ancien), self.e(ancien), motif);
            let suite = self.dire(if usurpe { "usurpe" } else { "defie" }, Scene { a: Some(r), b: Some(aine), mots: &[("leA", if self.femme(r) { "la" } else { "le" }.into()),
                ("n", pour.to_string()), ("n2", contre.to_string()), ("siege", siege.into())], ..Default::default() });
            if usurpe {
                gagnant = r;
                e = self.evt(Genre::Succession, l, if m == self.trone { 78 } else { 66 }, format!("{} écarte {}", tp(r), tp(aine)),
                    format!("{ctx}{suite}"),
                    &[(Role::Acteur, r), (Role::Victime, aine), (Role::Evoque, ancien)], &causes);
                self.retenir(aine, r, -88, e, "l'héritage volé".into());
                for p in camp_aine {
                    if self.proche(p, aine) >= 2 { self.retenir(p, r, -45, e, format!("l'héritage volé à {}", tp(aine))); }
                }
            } else {
                e = self.evt(Genre::Succession, l, if m == self.trone { 62 } else { 52 }, format!("{} défie {}", tp(r), tp(aine)),
                    format!("{ctx}{suite}"),
                    &[(Role::Acteur, r), (Role::Evoque, aine), (Role::Evoque, ancien)], &causes);
                self.retenir(aine, r, -60, e, "un héritage contesté".into());
                self.retenir(r, aine, -40, e, "une humiliation devant toute la maison".into());
            }
        } else {
            let titre = format!("{} {}", if m == self.trone { "du Haut-Siège et de la maison" } else { "de la maison" }, tm(m));
            let mut t = self.dire("succession", Scene { a: Some(aine), b: Some(ancien), mots: &[("titre", titre)], ..Default::default() });
            if !self.adulte(aine) { let a = self.age(aine); t.push_str(&format!(" {} n'a que {} an{}.", if self.femme(aine) { "Elle" } else { "Il" }, a, if a > 1 { "s" } else { "" })); }
            e = self.evt(Genre::Succession, l, if m == self.trone { 40 } else { 28 }, format!("{} succède à {}", tp(aine), tp(ancien)), t,
                &[(Role::Evoque, aine), (Role::Evoque, ancien)], &[mort]);
        }
        self.lier_maison(e, m);
        self.maisons[m].chef = Some(gagnant);
        // Un nouveau visage : chacun se demande si les autres vont encore payer.
        self.maisons[m].prestige = self.maisons[m].prestige.min(0) - if !self.adulte(gagnant) { 28 } else if rival.is_some() { 24 } else { 12 } - (self.villages_de(m).len() as i32 - 4).max(0);
        (self.maisons[m].regent, self.maisons[m].taux) = (None, None);
        self.maisons[m].chefs.push((gagnant, self.date));
        self.demenager(gagnant, l);
        if !self.adulte(gagnant) { self.nommer_regent(m); }
    }

    pub(super) fn nommer_regent(&mut self, m: Mid) {
        let Some(c) = self.maisons[m].chef else { return };
        let r = self.membres(m).into_iter().filter(|&p| self.adulte(p) && !self.joue(p))
            .max_by_key(|&p| (self.proche(p, c) * 20 + self.personnes[p].traits.ambition / 2 + self.age(p) / 4, p));
        self.maisons[m].regent = r;
        if let Some(r) = r {
            let l = self.maisons[m].siege;
            let cause: Vec<Eid> = self.dernier_evt(c, Genre::Succession).into_iter().collect();
            self.evt(Genre::Succession, l, 22, format!("Régence {}", dp(r)),
                format!("{} gouvernera les {} jusqu'à ce que {} soit en âge de régner.", tp(r), tm(m), tp(c)),
                &[(Role::Acteur, r), (Role::Evoque, c)], &cause);
        }
    }

    /// Régences qui s'achèvent, maisons qui s'éteignent, maisons qui naissent.
    pub(super) fn extinctions(&mut self) {
        for m in 0..self.maisons.len() {
            if !self.active(m) { continue; }
            if let Some(c) = self.maisons[m].chef {
                if self.maisons[m].regent.is_some() && self.adulte(c) { self.maisons[m].regent = None; }
                if self.maisons[m].regent.is_none() && !self.adulte(c) { self.nommer_regent(m); }
                continue;
            }
            if self.a_regler.iter().any(|x| x.0 == m) && !self.membres(m).is_empty() { continue; }
            let derniere = self.maisons[m].evts.last().copied();
            let l = self.maisons[m].siege;
            self.maisons[m].eteinte = Some(self.date);
            let fin = self.evt(Genre::Fondation, l, 72, format!("Fin de la maison {}", tm(m)),
                format!("Plus personne ne porte le nom {{dm:{m}}}. La maison s'éteint, et ses terres n'ont plus de maître."), &[], &derniere.into_iter().collect::<Vec<_>>());
            self.lier_maison(fin, m);
            for g in &mut self.guerres {
                if !g.finie && (g.attaque.first() == Some(&m) || g.defense.first() == Some(&m)) { g.finie = true; }
                g.attaque.retain(|&x| x != m || g.finie);
                g.defense.retain(|&x| x != m || g.finie);
            }
            for p in &mut self.pactes { if p.a == m || p.b == m { p.rompu = true; } }
            if self.trone == m {
                let t = (0..self.maisons.len()).filter(|&x| self.active(x) && self.maisons[x].chef.is_some())
                    .max_by_key(|&x| (self.force(x), x));
                if let Some(t) = t {
                    self.trone = t;
                    let c = self.maisons[t].chef.unwrap();
                    let lt = self.maisons[t].siege;
                    self.evt(Genre::Succession, lt, 74, format!("Le Haut-Siège passe aux {}", tm(t)),
                        format!("Le trône est vide. {} est le plus fort, et s'y assied.", tp(c)).replace("le plus fort", if self.femme(c) { "la plus forte" } else { "le plus fort" }), &[(Role::Evoque, c)], &[fin]);
                }
            }
            self.laisser_un_fort(m, l, fin);
            if !self.disperser(m, fin) { self.anoblir(m, fin); }
        }
    }

    fn anoblir(&mut self, ancienne: Mid, fin: Eid) {
        let l = self.maisons[ancienne].siege;
        let elu = self.vivants.iter().copied().filter(|&p| self.personnes[p].maison.is_none() && !self.joue(p) && (22..50).contains(&self.age(p))
            && !self.maisons.iter().any(|m| m.eteinte.is_none() && m.famille == self.personnes[p].famille))
            .max_by_key(|&p| {
                let t = self.personnes[p].traits;
                (t.armes + t.ambition + if self.personnes[p].metier == Metier::Chevalier { 40 } else { 0 }
                    + if self.personnes[p].conjoint.is_some() { 15 } else { 0 }, p)
            });
        // Personne d'assez grand ? Un inconnu sort de la foule.
        let p = elu.unwrap_or_else(|| loop {
            let x = self.roturier(30);
            if !self.maisons.iter().any(|m| m.eteinte.is_none() && m.famille == self.personnes[x].famille) { break x; }
        });
        let devises = ["Partis de rien", "Le nom se gagne", "Hier la boue", "Ce que nos mains ont pris", "Nul ne nous l'a donné"];
        let dv = *self.alea.choix(&devises);
        let m = self.ajouter_maison(self.personnes[p].famille, l, dv);
        let or = self.maisons[ancienne].or();
        self.payer(Bourse::Maison(ancienne), Bourse::Maison(m), or);
        for t in self.terres(ancienne) { self.lieux[t].proprietaire = m; }
        let mut foyer = vec![p];
        foyer.extend(self.personnes[p].conjoint);
        let fam = self.personnes[p].famille;
        foyer.extend(self.personnes[p].enfants.iter().copied().filter(|&c| self.vivant(c) && self.personnes[c].maison.is_none()
            && self.personnes[c].conjoint.is_none() && self.personnes[c].famille == fam));
        for &q in &foyer {
            self.affilier(q, Some(m));
            self.personnes[q].metier = Metier::Noble;
            self.placer(q, l);
        }
        self.maisons[m].chef = Some(p);
        self.maisons[m].chefs.push((p, self.date));
        self.evt(Genre::Anoblissement, l, 70, format!("{} fonde une maison", tp(p)),
            format!("Né{} sans titre, {} reçoit les terres des {} et fonde la maison {}. Sa devise : « {dv} ».", self.e(p), tp(p), tm(ancienne), tm(m)),
            &[(Role::Acteur, p)], &[fin]);
    }
}
