//! La justice : on accuse, un mois passe, puis on juge. Entre les deux, tout se plaide et presque tout s'achète. Les scènes du joueur sont dans `bulle/proces.rs`.

use super::*;

/// Ce que pèse chaque bouche qui répète l'accusation devant le juge.
const TEMOIN: i32 = 5;

impl Monde {
    /// En dessous, c'est la mort. Là où le sang se paie par le sang, on y vient plus vite.
    pub(crate) fn seuil_de_la_corde(&self, l: Lid) -> i32 { if self.coutume(l, Usance::Sang) < 0 { -24 } else { -48 } }

    /// p accuse c de ce que dit la rumeur r. L'audience aura lieu le mois suivant.
    pub(super) fn proces(&mut self, p: Pid, c: Pid, r: Cid, mut causes: Vec<Eid>) -> bool {
        let faute = match self.rumeurs[r].sujet {
            Sujet::Meurtre { victime, .. } => format!("du meurtre {}", dp(victime)),
            _ => "de sorcellerie".into(),
        };
        if self.deja_juge(c, &faute) || !self.adulte(c) || self.audiences.iter().any(|a| a.accuse == c) { return false; }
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
        self.ouvrir_une_audience(c, p, Some(r), if mage { 6 } else { 22 }, if mage { "pour sorcellerie" } else { "pour meurtre" }, e);
        true
    }

    pub(crate) fn ouvrir_une_audience(&mut self, accuse: Pid, plaignant: Pid, rumeur: Option<Cid>, severite: i32, pourquoi: &'static str, evt: Eid) {
        if self.audiences.iter().any(|a| a.accuse == accuse) { return; }
        let m = self.suzerain(accuse);
        let chef = self.decideur(m) == Some(accuse);
        // Un seigneur juge les gens de son village. Le joueur, lui, est convoqué au manoir de la maison.
        let chez = self.personnes[accuse].lieu;
        let ici = !self.joue(accuse) && self.personnes[accuse].maison.is_none() && self.juge_du_village(chez, accuse, plaignant).is_some();
        let lieu = if ici { chez } else { self.maisons[if chef { self.trone } else { m }].siege };
        // Le joueur a un mois de plus : il faut le temps de le trouver.
        let joue = self.joue(accuse);
        self.audiences.push(Audience { accuse, plaignant, rumeur, severite, pourquoi, evt, lieu, quand: self.date + if joue { 2 } else { 1 }, poids: 0, tus: vec![], appuis: vec![] });
        if joue { self.aller_trouver(plaignant, Affaire::Citer, evt); }
    }

    /// Qui juge : le maître de la maison, ou le Haut-Siège quand c'est le maître qu'on accuse.
    pub(crate) fn juge_de(&self, a: &Audience) -> Option<Pid> {
        if let Some(j) = self.juge_du_village(a.lieu, a.accuse, a.plaignant) { return Some(j); }
        let m = self.suzerain(a.accuse);
        let j = if self.decideur(m) != Some(a.accuse) { self.decideur(m) } else if m == self.trone { None } else { self.decideur(self.trone) };
        j.filter(|&j| j != a.accuse)
    }
    /// Ceux qui viendront répéter ce qu'ils croient savoir. Cinq suffisent.
    pub(crate) fn temoins_de(&self, a: &Audience) -> Vec<Pid> {
        let Some(r) = a.rumeur else { return vec![] };
        self.par_lieu[a.lieu].iter().copied().filter(|&q| q != a.accuse && q != a.plaignant && !a.tus.contains(&q) && !self.joue(q) && self.adulte(q) && self.proche(q, a.accuse) < 2 && self.personnes[q].croyances.contains_key(&r)).take(5).collect()
    }
    /// Vers quoi le juge penche : bas, c'est la corde ; haut, la porte.
    pub(crate) fn balance(&self, a: &Audience, j: Pid) -> i32 {
        let t = self.personnes[j].traits;
        self.opinion(j, a.accuse) - self.opinion(j, a.plaignant) / 2 + t.compassion / 3 - a.severite - TEMOIN * self.temoins_de(a).len() as i32 + a.poids - if a.pourquoi.contains("sorcellerie") { t.piete / 3 } else { 0 }
    }

    // ---------- Avant l'audience ----------

    /// q parle pour ou contre l'accusé.
    pub(crate) fn temoigner(&mut self, q: Pid, accuse: Pid, pour: bool) {
        let Some(k) = self.audiences.iter().position(|a| a.accuse == accuse) else { return };
        let a = self.audiences[k].clone();
        // Celui qui charge un accusé sans rien savoir ment.
        let ment = !pour && a.rumeur.is_some_and(|r| !self.personnes[q].croyances.contains_key(&r));
        let j = self.juge_de(&a);
        let poids = 12 + j.map_or(0, |j| self.opinion(j, q).clamp(-20, 40) / 4) + match self.personnes[q].renom { Some(Renom::Juste) => 14, Some(Renom::Parjure) => -16, _ => 0 };
        let t = self.dire(if pour { "temoin_pour" } else if ment { "temoin_faux" } else { "temoin_contre" }, Scene { a: Some(q), b: Some(accuse), l: Some(a.lieu), ..Default::default() });
        let e = self.evt(Genre::Proces, a.lieu, 14 + self.rang(q).max(self.rang(accuse)) * 4, format!("{} témoigne {} {}", tp(q), if pour { "pour" } else { "contre" }, tp(accuse)), t, &[(Role::Acteur, q), (Role::Evoque, accuse)], &[a.evt]);
        self.retenir(accuse, q, if pour { 38 } else { -48 }, e, if pour { "une voix au procès".into() } else if ment { "un faux témoignage".into() } else { "un témoignage à charge".to_string() });
        self.retenir(a.plaignant, q, if pour { -24 } else { 24 }, e, "un témoignage au procès".into());
        let mut p = if pour { poids } else { -poids };
        // Mentir devant un juge attentif, c'est risquer de servir l'autre.
        if ment && self.alea.pct(38 + j.map_or(0, |j| self.personnes[j].traits.ruse / 3) - self.personnes[q].traits.ruse / 2) {
            let x = self.dire("temoin_confondu", Scene { a: Some(q), b: Some(accuse), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {x}"));
            self.reputer(q, Renom::Parjure, 60, e);
            p = 20;
        }
        let b = &mut self.audiences[k];
        b.poids += p;
        b.appuis.push((q, e));
    }

    /// p fait taire q, avec de l'or ou une menace. Rend vrai si q se taira.
    pub(crate) fn faire_taire(&mut self, p: Pid, q: Pid, accuse: Pid, or: i64) -> bool {
        let Some(k) = self.audiences.iter().position(|a| a.accuse == accuse) else { return false };
        let (l, evt) = (self.audiences[k].lieu, self.audiences[k].evt);
        let (tp_, tq) = (self.personnes[p].traits, self.personnes[q].traits);
        let ok = if or > 0 { self.payer(Bourse::Personne(p), Bourse::Personne(q), or); self.alea.pct((45 + tq.avidite / 2 - tq.honneur / 2 + or as i32).clamp(5, 95)) } else { self.alea.pct((40 + tp_.armes / 2 - tq.courage * 2 / 3).clamp(5, 90)) };
        let cle = match (or > 0, ok) { (true, true) => "taire_or", (false, true) => "taire_peur", _ => "taire_non" };
        let t = self.dire(cle, Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(if or > 0 { Genre::Complot } else { Genre::Affront }, l, 14 + self.rang(p) * 4, if ok { format!("{} n'a plus rien vu", tp(q)) } else { format!("{} ne se taira pas", tp(q)) }, t, &[(Role::Acteur, p), (Role::Acteur, q)], &[evt]);
        if or == 0 { self.retenir(q, p, -38, e, "une menace avant le procès".into()); }
        if ok { self.audiences[k].tus.push(q); self.audiences[k].appuis.push((p, e)); }
        else { self.audiences[k].poids -= 12; self.audiences[k].appuis.push((q, e)); if or > 0 { self.reputer(p, Renom::Parjure, 20, e); } }
        ok
    }

    /// Avant l'aube du procès, chacun fait ce qu'il croit devoir faire.
    fn preparer_l_audience(&mut self, accuse: Pid) {
        let Some(a) = self.audiences.iter().find(|a| a.accuse == accuse).cloned() else { return };
        let t = self.personnes[accuse].traits;
        if t.honneur < 58 {
            for q in self.temoins_de(&a).into_iter().take(2) {
                if !self.alea.pct(30) { continue; }
                if self.personnes[accuse].or() >= 10 { self.faire_taire(accuse, q, accuse, 8); } else if t.armes > 50 && t.compassion < 50 { self.faire_taire(accuse, q, accuse, 0); }
            }
        }
        // Une vieille rancune vient témoigner, qu'elle sache quelque chose ou non.
        let haineux = self.par_lieu[a.lieu].iter().copied().filter(|&q| self.disponible(q) && q != accuse && q != a.plaignant && self.personnes[q].traits.honneur < 50 && self.opinion(q, accuse) <= -25)
            .min_by_key(|&q| (a.rumeur.is_some_and(|r| self.personnes[q].croyances.contains_key(&r)), self.opinion(q, accuse), q));
        if let Some(q) = haineux { if self.alea.pct(45) { self.temoigner(q, accuse, false); } }
        let sien = self.par_lieu[a.lieu].iter().copied().filter(|&q| self.disponible(q) && q != accuse && q != a.plaignant && self.personnes[q].traits.courage > 45 && self.opinion(q, accuse) >= 45).max_by_key(|&q| (self.opinion(q, accuse), std::cmp::Reverse(q)));
        if let Some(q) = sien { if self.alea.pct(45) { self.temoigner(q, accuse, true); } }
    }

    // ---------- L'audience ----------

    /// Chaque mois, les affaires en attente viennent devant leur juge.
    pub(super) fn vie_du_tribunal(&mut self) {
        let prets: Vec<Pid> = self.audiences.iter().filter(|a| a.quand <= self.date).map(|a| a.accuse).collect();
        for c in prets {
            let Some(a) = self.audiences.iter().find(|a| a.accuse == c).cloned() else { continue };
            self.des_sur("vie_du_tribunal", a.evt);
            if !self.vivant(c) || !self.vivant(a.plaignant) || self.captif(c).is_some_and(|k| k.brigands) { self.audiences.retain(|x| x.accuse != c); continue; }
            if self.joue(c) { self.audiences.retain(|x| x.accuse != c); self.juger_par_defaut(&a); continue; }
            if let Some(j) = self.juge_de(&a).filter(|&j| self.joue(j)) {
                if self.date >= a.quand + 2 { self.audiences.retain(|x| x.accuse != c); self.siege_vide(&a, j); }
                continue;
            }
            let t = self.personnes[c].traits;
            // Certains n'attendent pas.
            if self.disponible(c) && self.personnes[c].maison.is_none() && t.courage < 48 && self.alea.pct(22) {
                self.audiences.retain(|x| x.accuse != c);
                self.fuir_la_justice(&a);
                continue;
            }
            self.preparer_l_audience(c);
            let Some(k) = self.audiences.iter().position(|x| x.accuse == c) else { continue };
            let a = self.audiences.remove(k);
            // Que le fer décide : on le demande quand on sait s'en servir.
            if t.armes > 55 && t.courage > 58 && a.rumeur.is_some() && self.adulte(a.plaignant) && self.age(a.plaignant) < 60 && self.alea.pct(25) { self.jugement_par_le_fer(&a); continue; }
            self.juger(a);
        }
        self.regler_successions();
    }

    fn fuir_la_justice(&mut self, a: &Audience) {
        let c = a.accuse;
        let v: Vec<Lid> = self.lieux[self.personnes[c].lieu].voisins.iter().copied().filter(|&v| self.lieux[v].hameau.is_none()).collect();
        let Some(v) = self.elire(&v) else { return };
        let t = self.dire("fuite_proces", Scene { a: Some(c), l: Some(a.lieu), mots: &[("vers", tl(v))], ..Default::default() });
        let e = self.evt(Genre::Proces, a.lieu, 20, format!("{} n'attend pas son procès", tp(c)), t, &[(Role::Acteur, c), (Role::Evoque, a.plaignant)], &[a.evt]);
        self.placer(c, v);
        self.mettre_a_prix(c, e, 25);
    }

    /// Le joueur n'est pas venu : on a jugé sa chaise.
    fn juger_par_defaut(&mut self, a: &Audience) {
        let (c, l) = (a.accuse, a.lieu);
        let t = self.dire("defaut", Scene { a: Some(c), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Proces, l, 24, format!("{} refuse de comparaître", tp(c)), t, &[(Role::Evoque, c), (Role::Evoque, a.plaignant)], &[a.evt]);
        self.reputer(c, Renom::Lache, 35, e);
        self.mettre_a_prix(c, e, 35);
        self.aller_trouver(a.plaignant, Affaire::Justice, e);
    }

    fn jugement_par_le_fer(&mut self, a: &Audience) {
        let (p, c) = (a.accuse, a.plaignant);
        let g = if self.l_emporte(p, c, 0) { p } else { c };
        let mortel = self.alea.pct(50);
        let motif = self.dire("par_le_fer", Scene { a: Some(p), b: Some(c), l: Some(a.lieu), ..Default::default() });
        let e = self.conclure_le_duel(p, c, g, mortel, motif, vec![a.evt]);
        if g == c && !mortel { let mut b = a.clone(); b.poids -= 40; b.appuis.push((g, e)); self.juger(b); }
    }

    pub(super) fn juger(&mut self, a: Audience) {
        let (accuse, plaignant) = (a.accuse, a.plaignant);
        let Some(j) = self.juge_de(&a) else { return };
        if j == plaignant && self.alea.pct(20) { return; }
        let mut s = self.balance(&a, j) + self.alea.i32(-15, 15);
        let mut causes = vec![a.evt];
        causes.extend(a.appuis.iter().map(|x| x.1));
        if let Some((poids, e)) = self.plaider(accuse, j, plaignant, &causes) { s += poids; causes.push(e); }
        if self.decideur(self.suzerain(accuse)) == Some(accuse) {
            if s < 0 {
                let l = self.personnes[j].lieu;
                let txt = self.dire("comparaitre", Scene { a: Some(accuse), mots: &[("motif", a.pourquoi.into())], ..Default::default() });
                let e = self.evt(Genre::Affront, l, 40, format!("{} refuse de comparaître", tp(accuse)), txt,
                    &[(Role::Acteur, accuse), (Role::Acteur, j)], &causes);
                self.reputer(accuse, Renom::Lache, 35, e);
                self.retenir(j, accuse, -55, e, "un refus de comparaître".into());
                self.retenir(accuse, j, -45, e, "une convocation humiliante".into());
            }
            return;
        }
        let corde = self.seuil_de_la_corde(a.lieu);
        if s < 5 && self.payer_le_sang(&a, causes.clone()) { return; }
        if self.coutume(a.lieu, Usance::Sang) < 0 && s < corde { causes.extend(self.origine_de_la_coutume(a.lieu, Usance::Sang)); }
        self.rendre_la_sentence(&a, j, if s < corde { Verdict::Mort } else if s < 5 { Verdict::Exil } else { Verdict::Grace }, causes);
    }

    /// Ce que le juge a dit, et ce que cela fait à tout le monde.
    pub(super) fn rendre_la_sentence(&mut self, a: &Audience, j: Pid, verdict: Verdict, causes: Vec<Eid>) {
        let (accuse, plaignant, l) = (a.accuse, a.plaignant, self.personnes[j].lieu);
        let (rang, m, motif) = (self.rang(accuse), self.suzerain(accuse), a.pourquoi.to_string());
        if verdict == Verdict::Mort {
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
        } else if verdict == Verdict::Exil {
            let loin: Vec<Lid> = (0..self.lieux.len()).filter(|&x| self.lieux[x].proprietaire != m).collect();
            if loin.is_empty() { return; }
            let v = *self.alea.elire(&loin);
            let txt = self.dire("exil", Scene { a: Some(j), b: Some(accuse), l: Some(l), mots: &[("vers", tl(v)), ("motifM", crate::export::majuscule(&motif)), ("motif", motif)] });
            let e = self.evt(Genre::Proces, l, 26 + rang * 9, format!("Exil {}", dp(accuse)), txt,
                &[(Role::Acteur, j), (Role::Acteur, accuse)], &causes);
            self.retenir(accuse, j, -72, e, "l'exil".into());
            for q in self.parente(accuse) {
                if self.proche(q, accuse) == 3 { self.retenir(q, j, -38, e, format!("l'exil {}", dp(accuse))); }
            }
            if self.personnes[accuse].maison.is_some() { self.affilier(accuse, None); self.personnes[accuse].metier = Metier::Chevalier; }
            // Là-bas, personne n'a besoin de savoir.
            if !self.joue(accuse) && self.adulte(accuse) && self.personnes[accuse].traits.ruse > 42 && self.alea.pct(35) { self.se_masquer(accuse, Tenue::Pelerin, &[], &[e]); }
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

    // ---------- Le joueur devant son juge ----------

    /// Le verdict, écrit. Ce qui arrive au corps du joueur est l'affaire de la bulle.
    pub(crate) fn condamner(&mut self, a: &Audience, j: Pid, verdict: Verdict) -> Eid {
        let (p, l) = (a.accuse, a.lieu);
        self.audiences.retain(|x| x.accuse != p);
        let mut causes = vec![a.evt];
        causes.extend(a.appuis.iter().map(|x| x.1));
        if verdict == Verdict::Grace {
            self.rendre_la_sentence(a, j, verdict, causes);
            let e = self.evts.len() - 1;
            self.visites.retain(|v| !matches!(v.affaire, Affaire::Justice | Affaire::Citer));
            return e;
        }
        let (cle, titre) = if verdict == Verdict::Mort { ("condamne_mort", format!("{} condamné{} à mort", tp(p), self.e(p))) } else { ("condamne_exil", format!("{} chassé{} {}", tp(p), self.e(p), dl(l))) };
        let t = self.dire(cle, Scene { a: Some(j), b: Some(p), l: Some(l), mots: &[("motif", a.pourquoi.into())] });
        // Le juge a pu tomber pendant qu'on se battait pour savoir qui avait raison.
        let vif = if self.vivant(j) { Role::Acteur } else { Role::Evoque };
        self.evt(Genre::Proces, l, 30, titre, t, &[(vif, j), (Role::Evoque, p), (Role::Evoque, a.plaignant)], &causes)
    }
    pub(crate) fn executer(&mut self, p: Pid, j: Pid, sentence: Eid) {
        let l = self.personnes[p].lieu;
        let vif = if self.vivant(j) { Role::Acteur } else { Role::Evoque };
        let t = self.dire("echafaud", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Proces, l, 34, format!("Exécution {}", dp(p)), t, &[(vif, j), (Role::Victime, p)], &[sentence]);
        for q in self.parente(p) { let w = match self.proche(q, p) { 3 => -84, 2 => -56, _ => continue }; self.retenir(q, j, w, e, format!("l'exécution {}", dp(p))); }
        let cs = self.accorder(p, "exécuté");
        self.mourir(p, cs, e);
        self.regler_successions();
    }
    /// Du fond du cachot, p demande qu'on l'entende. Celui qui lui en veut le plus parlera contre lui.
    pub(crate) fn demander_un_proces(&mut self, p: Pid, m: Mid, cause: Eid) -> bool {
        let l = self.maisons[m].siege;
        let crime = self.personnes[p].evts.iter().rev().copied().find(|&e| self.evts[e].genre == Genre::Meurtre && self.evts[e].acteurs.first() == Some(&(Role::Acteur, p)));
        let victime = crime.and_then(|e| self.evts[e].acteurs.iter().find(|a| a.0 == Role::Victime)).map(|a| a.1);
        let Some(j) = self.decideur(m) else { return false };
        let contre = victime.and_then(|v| self.parente(v).into_iter().filter(|&q| q != p && self.adulte(q)).max_by_key(|&q| (self.proche(q, v), q))).or_else(|| self.par_lieu[l].iter().copied().filter(|&q| q != p && self.adulte(q)).min_by_key(|&q| (self.opinion(q, p), q))).unwrap_or(j);
        let r = victime.and_then(|v| self.idx_rumeurs.get(&Sujet::Meurtre { tueur: p, victime: v }).copied());
        self.audiences.retain(|a| a.accuse != p);
        self.audiences.push(Audience { accuse: p, plaignant: contre, rumeur: r, severite: if r.is_some() { 22 } else { 5 }, pourquoi: if r.is_some() { "pour meurtre" } else { "pour ses crimes" }, evt: cause, lieu: l, quand: self.date + 2, poids: 0, tus: vec![], appuis: vec![] });
        true
    }
}
