//! Emprunter, prêter, réclamer. Une dette survit à celui qui l'a signée, et tient parfois une maison entière. Les scènes du joueur sont dans `bulle/dettes.rs`.

use super::*;
use seigneurie::Titre;

/// Ce qu'on laisse à qui vient de reprendre son souffle, avant de revenir.
const PATIENCE: i32 = 3;

impl Monde {
    pub(crate) fn bourse_de(&self, c: Compte) -> Bourse { c.maison.map_or(Bourse::Personne(c.qui), Bourse::Maison) }
    /// Ce que p doit, et ce qu'on lui doit, de sa propre poche.
    pub fn dettes_de(&self, p: Pid) -> Vec<&Dette> { self.dettes.iter().filter(|d| d.de.qui == p && d.de.maison.is_none()).collect() }
    pub fn creance(&self, evt: Eid) -> Option<&Dette> { self.dettes.iter().find(|d| d.evt == evt) }
    /// Ce qu'il faudra rendre pour cette somme : un quart de plus, un peu moins si l'on laisse un gage.
    pub(crate) fn interet(somme: i64, gage: Gage) -> i64 { somme + (somme * if gage == Gage::Parole { 25 } else { 15 } / 100).max(1) }

    /// Une poignée de main, et de l'or qui change de poche.
    pub(crate) fn preter(&mut self, a: Compte, de: Compte, somme: i64, du: i64, gage: Gage, causes: &[Eid]) -> Eid {
        let l = self.personnes[de.qui].lieu;
        self.payer(self.bourse_de(a), self.bourse_de(de), somme);
        let cle = match (de.maison, gage) { (Some(_), _) => "dette_maison", (_, Gage::Champs) => "dette_gage", _ => "dette" };
        let mots = [("n", somme.to_string()), ("du", du.to_string()), ("m", de.maison.map_or(String::new(), tm))];
        let t = self.dire(cle, Scene { a: Some(de.qui), b: Some(a.qui), l: Some(l), mots: &mots });
        let poids = if de.maison.is_some() { 28 } else { 9 + self.rang(a.qui).max(self.rang(de.qui)) * 4 };
        let titre = match de.maison { Some(m) => format!("Les {} empruntent à {}", tm(m), tp(a.qui)), None => format!("{} emprunte à {}", tp(de.qui), tp(a.qui)) };
        let e = self.evt(Genre::Dette, l, poids, titre, t, &[(Role::Acteur, de.qui), (Role::Acteur, a.qui)], causes);
        if let Some(m) = de.maison { self.lier_maison(e, m); }
        self.dettes.push(Dette { de, a, du, quand: self.date + if de.maison.is_some() { 18 } else { 12 }, gage, relances: 0, labeur: false, evt: e });
        e
    }

    /// Rendre ce qu'on peut. Vrai si c'est fini.
    pub(crate) fn rendre_l_argent(&mut self, evt: Eid, n: i64) -> bool {
        let Some(k) = self.dettes.iter().position(|d| d.evt == evt) else { return true };
        let d = self.dettes[k].clone();
        let n = self.payer(self.bourse_de(d.de), self.bourse_de(d.a), n.min(d.du));
        self.dettes[k].du -= n;
        if self.dettes[k].du > 0 { return false; }
        self.dettes.remove(k);
        self.solder(&d, "dette_rendue", "rend son dû à", 7);
        true
    }
    /// La dette est finie, d'une façon ou d'une autre. Celui qui a emprunté est l'acteur.
    fn solder(&mut self, d: &Dette, cle: &'static str, verbe: &str, poids: i32) -> Eid {
        let l = self.personnes[d.de.qui].lieu;
        let mots = [("m", d.de.maison.map_or(String::new(), tm))];
        let t = self.dire(cle, Scene { a: Some(d.de.qui), b: Some(d.a.qui), l: Some(l), mots: &mots });
        self.evt(Genre::Dette, l, poids + self.rang(d.de.qui) * 4, format!("{} {verbe} {}", tp(d.de.qui), tp(d.a.qui)), t, &[(Role::Acteur, d.de.qui), (Role::Evoque, d.a.qui)], &[d.evt])
    }
    /// a passe l'éponge.
    pub(crate) fn effacer(&mut self, evt: Eid) -> Option<Eid> {
        let k = self.dettes.iter().position(|d| d.evt == evt)?;
        let d = self.dettes.remove(k);
        let (p, a, l) = (d.de.qui, d.a.qui, self.personnes[d.a.qui].lieu);
        let t = self.dire("dette_effacee", Scene { a: Some(a), b: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Dette, l, 14 + self.rang(a) * 4, format!("{} efface la dette {}", tp(a), dp(p)), t, &[(Role::Acteur, a), (Role::Evoque, p)], &[evt]);
        self.retenir(p, a, 42, e, "une dette effacée".into());
        self.reputer(a, Renom::Juste, 14, e);
        Some(e)
    }
    /// Le gage change de main : des champs, ou une terre entière. Le reste de la dette tombe avec.
    pub(crate) fn saisir(&mut self, evt: Eid) -> Option<Eid> {
        let k = self.dettes.iter().position(|d| d.evt == evt)?;
        let d = self.dettes[k].clone();
        let (p, a) = (d.de.qui, d.a.qui);
        if let Some(m) = d.de.maison {
            let l = self.terre_a_ceder(m).filter(|_| d.a.maison.is_none() && self.personnes[a].maison.is_none() && self.fief_de(a).is_none())?;
            self.dettes.remove(k);
            let e = self.infeoder(a, l, Titre::Saisi, vec![evt]);
            self.retenir(p, a, -28, e, format!("{} cédé pour une dette", tl(l)));
            return Some(e);
        }
        let n = self.personnes[p].terres;
        if n == 0 { return None; }
        self.dettes.remove(k);
        self.personnes[p].terres = 0;
        // La bulle range elle-même les champs du joueur.
        if !self.joue(a) && self.personnes[a].maison.is_none() { self.personnes[a].terres = (self.personnes[a].terres + n).min(8); }
        let e = self.solder(&d, "dette_saisie", "perd ses champs au profit de", 16);
        let l = self.personnes[a].lieu;
        self.attester(l, Disputable::Champ, a, Some(p), e);
        self.retenir(p, a, -52, e, "des champs perdus pour une dette".into());
        for x in self.parente(p) { if self.adulte(x) && self.proche(x, p) == 3 { self.retenir(x, a, -26, e, format!("les champs {}", dp(p))); } }
        self.reputer(a, Renom::Cruel, 12, e);
        Some(e)
    }

    /// Ceux qui restent paient pour celui qui est parti, ou se font payer.
    /// On ne réclame rien à un enfant : à défaut d'un adulte, la dette s'éteint.
    pub(super) fn leguer_ses_dettes(&mut self, p: Pid, h: Option<Pid>, mort: Eid) {
        let h = h.filter(|&h| self.adulte(h)).or_else(|| self.personnes[p].unions.iter().rev().copied().find(|&c| self.vivant(c) && self.adulte(c)));
        for k in (0..self.dettes.len()).rev() {
            let d = self.dettes[k].clone();
            if d.de.qui != p && d.a.qui != p { continue; }
            // Une maison ne meurt pas avec son chef : on verra le mois prochain qui la mène.
            if d.de.qui == p && d.de.maison.is_some() || d.a.qui == p && d.a.maison.is_some() { continue; }
            let doit = d.de.qui == p;
            let autre = if doit { d.a.qui } else { d.de.qui };
            let Some(h) = h.filter(|&h| h != autre && self.vivant(autre)) else { self.dettes.remove(k); continue };
            if doit { self.dettes[k].de = Compte::de(h); self.dettes[k].labeur = false; } else { self.dettes[k].a = Compte::de(h); }
            self.dettes[k].quand = self.dettes[k].quand.max(self.date + 4);
            let l = self.personnes[h].lieu;
            let t = self.dire(if doit { "dette_heritee" } else { "creance_heritee" }, Scene { a: Some(h), b: Some(autre), l: Some(l), mots: &[("mort", tp(p)), ("du", d.du.to_string())] });
            let titre = if doit { format!("{} hérite d'une dette", tp(h)) } else { format!("{} hérite d'une créance", tp(h)) };
            let e = self.evt(Genre::Dette, l, 11, titre, t, &[(Role::Evoque, h), (Role::Evoque, autre), (Role::Evoque, p)], &[d.evt, mort]);
            // Ceux qui s'étaient serré la main ne sont plus là tous les deux. L'autre peut toujours dire qu'il ne sait pas de quoi l'on parle.
            let (de, a) = if doit { (h, autre) } else { (autre, h) };
            if self.dettes[k].de.maison.is_none() && self.dettes[k].a.maison.is_none() && !self.joue(de) && !self.joue(a) && self.personnes[de].lieu == self.personnes[a].lieu && self.personnes[de].maison.is_none() && self.personnes[de].traits.honneur < 50 && self.alea.pct(40) {
                let du = self.dettes.remove(k).du;
                self.attester(l, Disputable::Dette(du), a, Some(de), e);
            }
        }
    }

    /// La grâce d'un prince, contre ce qu'il doit.
    pub(crate) fn absoudre(&mut self, d: &Dette) {
        let a = d.a.qui;
        self.dettes.retain(|x| x.evt != d.evt);
        let e = self.solder(d, "dette_grace", "oublie, contre une dette, les crimes", 26);
        self.evts[e].titre = format!("La grâce {} vaut une dette", dp(a));
        self.tetes.retain(|t| t.qui != a);
    }
    /// Le joueur n'a pas payé, et sa maison était en gage.
    pub(crate) fn prendre_la_maison(&mut self, d: &Dette) {
        self.dettes.retain(|x| x.evt != d.evt);
        self.solder(d, "dette_maison_prise", "perd sa maison au profit de", 20);
    }

    // ---------- Chaque mois ----------

    pub(super) fn vie_des_dettes(&mut self) {
        self.tenir_les_comptes();
        for l in 0..self.lieux.len() { self.des("vie_des_dettes", l as u64); if self.lieux[l].hameau.is_none() && self.alea.sur10k(if self.a_faim(l) { 1500 } else { self.au_temps(Air::Froid, 800, 400) }) { self.demander_un_pret(l); } }
        if self.date.rem_euclid(3) == 1 { for m in 0..self.maisons.len() { self.renflouer(m); } }
        for e in self.dettes.iter().map(|d| d.evt).collect::<Vec<_>>() { self.suivre_une_dette(e); }
    }

    /// Les maisons ont pu changer de tête, ou s'éteindre.
    fn tenir_les_comptes(&mut self) {
        let mut v = std::mem::take(&mut self.dettes);
        v.retain_mut(|d| {
            for c in [&mut d.de, &mut d.a] { if let Some(m) = c.maison { match self.decideur(m).filter(|_| self.active(m)) { Some(x) => c.qui = x, None => return false } } }
            self.vivant(d.de.qui) && self.vivant(d.a.qui) && self.adulte(d.de.qui) && self.adulte(d.a.qui) && d.de.qui != d.a.qui
        });
        self.dettes = v;
    }

    /// Qui a de l'or de côté, ici, et ne le garderait pas pour lui ?
    pub(crate) fn preteur(&self, l: Lid, p: Pid, somme: i64) -> Option<Pid> {
        self.par_lieu[l].iter().copied().filter(|&q| {
            let x = &self.personnes[q];
            q != p && self.disponible(q) && x.maison.is_none() && x.or() >= somme * 2 + 10 && self.opinion(q, p) > -15 && self.proche(p, q) < 3 && (x.metier == Metier::Marchand || x.traits.avidite.max(x.traits.compassion) > 45)
        }).max_by_key(|&q| (self.personnes[q].metier == Metier::Marchand, self.opinion(q, p) + self.personnes[q].or().min(60) as i32, q))
    }

    /// Un mois sans rien, ou un champ qu'on voudrait à soi.
    fn demander_un_pret(&mut self, l: Lid) {
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| {
            let q = &self.personnes[p];
            self.disponible(p) && q.maison.is_none() && self.age(p) < 60 && self.dettes_de(p).is_empty() && !matches!(q.metier, Metier::Pretre) && (q.or() < 5 || q.terres == 0 && (12..30).contains(&q.or()) && q.traits.ambition > 45)
        }).collect();
        let Some(p) = self.tirer(&v) else { return };
        let projet = self.personnes[p].or() >= 5;
        let somme = if projet { 40 - self.personnes[p].or() } else { self.alea.entre(6, 14) };
        let gage = if self.personnes[p].terres > 0 { Gage::Champs } else { Gage::Parole };
        let causes: Vec<Eid> = self.lieux[l].malheur.filter(|&e| self.a_faim(l) && self.date - self.evts[e].date < 12).into_iter().collect();
        // Le joueur est là, et cela se sait qu'il a de quoi : on vient le lui demander.
        let connu = self.joueur.is_some_and(|j| self.vivant(j) && self.personnes[j].lieu == l && !self.a_l_ecart(j) && self.personnes[j].or() >= somme * 3 && self.opinion(p, j) > -10);
        if connu && !self.visites.iter().any(|v| v.affaire == Affaire::Quemander) && self.alea.pct(50) { return self.aller_trouver(p, Affaire::Quemander, causes.first().copied().unwrap_or(0)); }
        let Some(a) = self.preteur(l, p, somme) else { return };
        self.preter(Compte::de(a), Compte::de(p), somme, Self::interet(somme, gage), gage, &causes);
        if projet { self.payer(Bourse::Personne(p), Bourse::Lieu(l), 30); self.personnes[p].terres += 1; self.dettes.last_mut().unwrap().gage = Gage::Champs; }
    }

    /// Une maison à sec, surtout en guerre, frappe à la porte de qui a de l'or.
    fn renflouer(&mut self, m: Mid) {
        let guerre = self.en_guerre(m);
        if !self.active(m) || self.maisons[m].or() >= if guerre { 90 } else { 45 } || self.dettes.iter().any(|d| d.de.maison == Some(m)) || !self.alea.pct(if guerre { 14 } else { 4 }) { return; }
        let Some(p) = self.decideur(m).filter(|&p| self.adulte(p) && !self.joue(p)) else { return };
        // Un marchand cousu d'or, sinon une autre maison qui ne nous fait pas la guerre.
        let riche = self.vivants.iter().copied().filter(|&q| self.disponible(q) && self.personnes[q].maison.is_none() && self.personnes[q].or() >= 70 && self.opinion(q, p) > -25).max_by_key(|&q| (self.personnes[q].or(), q)).map(Compte::de);
        let voisine = (0..self.maisons.len()).filter(|&x| x != m && self.active(x) && self.maisons[x].or() >= 100 && !self.guerres.iter().any(|g| !g.finie && (g.attaque.contains(&x) && g.defense.contains(&m) || g.attaque.contains(&m) && g.defense.contains(&x))))
            .filter_map(|x| self.decideur(x).filter(|&q| q != p && self.adulte(q) && !self.joue(q) && self.opinion(q, p) > -5).map(|q| Compte { qui: q, maison: Some(x) })).max_by_key(|c| (self.opinion(c.qui, p), c.qui));
        // Il y a toujours un marchand riche quelque part : sans ce tirage, aucune maison n'en tiendrait jamais une autre.
        let a = match (riche, voisine) { (Some(r), Some(v)) => if self.alea.pct(55) { v } else { r }, (r, v) => { let Some(a) = r.or(v) else { return }; a } };
        // Une maison garde de quoi tenir ; un marchand croit pouvoir se refaire.
        let somme = (self.solde(self.bourse_de(a)) * if a.maison.is_some() { 4 } else { 6 } / 10).min(150);
        let causes: Vec<Eid> = self.guerres.iter().filter(|g| !g.finie && (g.attaque.contains(&m) || g.defense.contains(&m))).map(|g| g.evt).take(1).collect();
        self.preter(a, Compte { qui: p, maison: Some(m) }, somme, Self::interet(somme, Gage::Parole), Gage::Parole, &causes);
    }

    fn suivre_une_dette(&mut self, evt: Eid) {
        let Some(d) = self.creance(evt).cloned() else { return };
        let (p, a) = (d.de.qui, d.a.qui);
        if !self.vivant(p) || !self.vivant(a) { return; }
        // Il paie de ses bras : deux pièces par mois.
        if d.labeur {
            let k = self.dettes.iter().position(|x| x.evt == evt).unwrap();
            self.dettes[k].du -= 2;
            if self.dettes[k].du <= 0 { self.dettes.remove(k); self.solder(&d, "dette_purgee", "ne doit plus rien à", 12); }
            return;
        }
        if self.date < d.quand { return; }
        // Ce que doit le joueur, on vient le lui demander. Ce qu'on lui doit, les honnêtes gens le rapportent ; aux autres, c'est à lui d'aller le dire.
        if self.joue(p) { if d.de.maison.is_none() { self.relancer_le_joueur(&d); } return; }
        if self.suite.contains(&p) || self.a_l_ecart(p) { return; }
        let avoir = self.solde(self.bourse_de(d.de));
        let honnete = self.personnes[p].traits.honneur + self.opinion(p, a) / 2 > 34;
        if avoir >= d.du + if d.de.maison.is_some() { 30 } else { 0 } && (honnete || d.relances > 0) && !(self.joue(a) && !honnete) { self.rendre_l_argent(evt, d.du); return; }
        if self.joue(a) || self.suite.contains(&a) { return; }
        self.reclamer_son_du(&d);
    }

    fn relancer_le_joueur(&mut self, d: &Dette) {
        let Some(q) = self.recouvreur(d) else { return };
        if self.visites.iter().any(|v| v.affaire == Affaire::Recouvrer) { return; }
        self.repousser(d.evt, 2);
        self.aller_trouver(q, Affaire::Recouvrer, d.evt);
    }
    pub(crate) fn repousser(&mut self, evt: Eid, mois: i32) {
        let date = self.date;
        if let Some(d) = self.dettes.iter_mut().find(|d| d.evt == evt) { d.quand = date + mois; d.relances += 1; }
    }
    /// Celui qu'on paie pour faire peur, ou le prêteur lui-même s'il en a l'étoffe.
    fn recouvreur(&self, d: &Dette) -> Option<Pid> {
        let a = d.a.qui;
        let l = self.personnes[a].lieu;
        let dur = |q: Pid| { let x = &self.personnes[q]; self.disponible(q) && q != d.de.qui && self.age(q) < 55 && x.maison.is_none() && x.traits.compassion < 62 && self.vigueur(q) > 42 && self.proche(q, d.de.qui) < 2 && !self.suite.contains(&q) };
        if dur(a) { return Some(a); }
        self.par_lieu[l].iter().copied().filter(|&q| dur(q)).max_by_key(|&q| (self.vigueur(q), q)).or(Some(a).filter(|&a| self.disponible(a)))
    }

    /// Le jour est passé, et la bourse est vide.
    fn reclamer_son_du(&mut self, d: &Dette) {
        let (p, a, evt) = (d.de.qui, d.a.qui, d.evt);
        let (tp_, ta) = (self.personnes[p].traits, self.personnes[a].traits);
        if let Some(m) = d.de.maison { return self.tenir_une_maison(d, m); }
        // La famille, les amis, les bons cœurs.
        if self.opinion(a, p) + ta.compassion - ta.avidite > 45 && self.alea.pct(35) || self.proche(a, p) == 3 { self.effacer(evt); return; }
        let avoir = self.personnes[p].or();
        if avoir > 3 { self.rendre_l_argent(evt, avoir * 2 / 3); }
        if self.creance(evt).is_none() { return; }
        if tp_.honneur < 46 && d.relances > 0 && self.alea.pct(30) && self.disparaitre(p, evt) { self.dettes.retain(|x| x.evt != evt); return; }
        if d.relances == 0 { self.repousser(evt, PATIENCE); if self.alea.pct(50) { return; } }
        if d.gage == Gage::Champs && d.relances >= 1 && self.alea.pct(40) && self.saisir(evt).is_some() { return; }
        if d.relances >= 1 && ta.compassion < 60 {
            if let Some(q) = self.recouvreur(d).filter(|&q| self.vigueur(q) > 42 && self.alea.pct(60)) { return self.envoyer_un_recouvreur(d, q); }
        }
        if d.relances >= 1 && self.personnes[p].lieu == self.personnes[a].lieu && self.age(p) < 60 {
            self.dettes.iter_mut().find(|x| x.evt == evt).unwrap().labeur = true;
            let e = self.solder(d, "dette_labeur", "travaille pour rien chez", 14);
            self.retenir(p, a, if ta.compassion > 55 { -12 } else { -34 }, e, "des mois de travail pour une dette".into());
            return;
        }
        if d.relances > 6 { self.dettes.retain(|x| x.evt != evt); return; }
        self.repousser(evt, PATIENCE);
    }

    /// q frappe à la porte, puis frappe tout court.
    fn envoyer_un_recouvreur(&mut self, d: &Dette, q: Pid) {
        let (p, a, evt) = (d.de.qui, d.a.qui, d.evt);
        let l = self.personnes[p].lieu;
        let t = self.dire(if q == a { "dette_poings" } else { "dette_recouvreur" }, Scene { a: Some(q), b: Some(p), l: Some(l), mots: &[("c", tp(a))] });
        let mut acteurs = vec![(Role::Acteur, q), (Role::Victime, p)];
        if q != a { acteurs.push((Role::Evoque, a)); }
        let e = self.evt(Genre::Dette, l, 18, format!("{} réclame son dû à {}", tp(q), tp(p)), t, &acteurs, &[evt]);
        self.repousser(evt, 4);
        self.retenir(p, a, -36, e, "des coups pour une dette".into());
        let or = self.personnes[p].or();
        self.rendre_l_argent(evt, or);
        // Il y en a qui rendent les coups.
        if self.personnes[p].traits.courage > 55 {
            let (g, t) = if self.l_emporte(q, p, 0) { (q, p) } else { (p, q) };
            self.completer_rixe(e, "rixe_chute", g, t);
            self.apres_les_coups(g, t, l, e);
        }
    }

    /// Qui tient la dette d'une maison tient un peu la maison.
    fn tenir_une_maison(&mut self, d: &Dette, m: Mid) {
        let (p, a, evt) = (d.de.qui, d.a.qui, d.evt);
        if d.relances == 0 { return self.repousser(evt, 6); }
        // Une autre maison demande un serment, un marchand demande une terre, un homme traqué demande l'oubli.
        if let Some(n) = d.a.maison {
            if self.pactes.iter().any(|x| !x.rompu && (x.a == m && x.b == n || x.a == n && x.b == m)) { if d.relances > 4 { self.effacer(evt); } else { self.repousser(evt, 6); } return; }
            self.dettes.retain(|x| x.evt != evt);
            let e = self.solder(d, "dette_pacte", "paie d'un serment ce qu'il doit à", 26);
            self.lier_maison(e, m);
            self.lier_maison(e, n);
            self.pactes.push(Pacte { a: m, b: n, evt: e, rompu: false });
            return self.retenir(p, a, -20, e, "un serment arraché par une dette".into());
        }
        if self.tete_de(a).is_some_and(|t| t.par == m) {
            return self.absoudre(d);
        }
        if self.saisir(evt).is_some() { return; }
        if d.relances > 3 && self.personnes[p].traits.honneur < 60 {
            // Le prince ne paiera pas, et le dit.
            self.dettes.retain(|x| x.evt != evt);
            let e = self.solder(d, "dette_reniee", "renie sa dette envers", 26);
            self.lier_maison(e, m);
            self.retenir(a, p, -55, e, "une dette reniée".into());
            return self.reputer(p, Renom::Parjure, 30, e);
        }
        let n = (self.maisons[m].or() / 3).min(d.du);
        self.rendre_l_argent(evt, n);
        self.repousser(evt, 6);
    }
}
