//! Les objets qui ont une histoire : qui les a forgés, portés, volés, et ceux qui viennent les réclamer.
//!
//! Repères : Les lames qui ont un nom et les anneaux : forger, prendre, réclamer, vendre. La bulle en parle dans `src/bulle/ruines.rs`.

use super::*;

/// Ce que demande un maître pour une lame qui aura un nom, et ce qu'on en donne d'occasion.
pub(crate) const COMMANDE: i64 = 70;
pub(crate) const OCCASION: i64 = 50;
/// Ce qu'il faut savoir de la forge pour qu'on retienne son nom.
pub(crate) const MAITRE: i32 = 62;

/// Ce que répond celui à qui l'on réclame une lame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Reponse { Rend, Vend, Refuse }

impl Monde {
    /// Ce qu'une lame qui a un nom ajoute au bras. On craint celle qui a déjà tué.
    pub(super) fn tranchant(&self, p: Pid) -> i32 { self.relique_de(p, Chose::Lame).filter(|&r| self.reliques[r].brisee.is_none()).map_or(0, |r| (6 + self.reliques[r].tues.len().min(6) as i32) * if self.reliques[r].etat < 40 { 1 } else { 2 } / 2) }

    /// Tout ce qu'on en sait, en une phrase.
    pub fn histoire_de_relique(&self, r: usize) -> String {
        let q = &self.reliques[r];
        let an = |e: Eid| self.evts[e].date.div_euclid(12);
        let mut v = vec![match q.forgeron { Some((p, e)) => format!("forgée par {} en {}", tp(p), an(e)), None if q.chose == Chose::Lame => "d'une forge oubliée".into(), None => "porté jusque dans la tombe".to_string() }];
        match q.tues.len() { 0 => {} 1 => v.push(format!("a tué {}", tp(q.tues[0].0))), n => v.push(format!("a tué {n} fois, {} en dernier", tp(q.tues[n - 1].0))) }
        if q.passe.len() > 1 && q.du.filter(|&d| q.main != Some(d)) != Some(q.passe[q.passe.len() - 2].0) { v.push(format!("fut {}", dp(q.passe[q.passe.len() - 2].0).replace("{dp:", "à {p:"))); }
        if let Some(d) = q.du.filter(|&d| q.main != Some(d)) { v.push(format!("{} à {}, et on le sait encore", if q.chose == Chose::Lame { "prise" } else { "pris" }, tp(d))); }
        if let Some((p, e)) = q.reforgee { v.push(format!("reforgée par {} en {}", tp(p), an(e))); }
        if let Some(e) = q.brisee { v.push(format!("brisée {} en {}", al(self.evts[e].lieu), an(e))); }
        v.join(", ")
    }

    /// k a tué v de sa lame.
    pub(super) fn ensanglanter(&mut self, k: Pid, v: Pid, e: Eid) {
        let Some(r) = self.relique_de(k, Chose::Lame).filter(|&r| k != v && self.reliques[r].brisee.is_none()) else { return };
        self.reliques[r].tues.push((v, e));
        self.reliques[r].etat = (self.reliques[r].etat - 4).max(5);
        if self.verbe.pct(50) { return; }
        let t = self.dire("lame_sert", Scene { a: Some(k), mots: &[("x", self.reliques[r].nom.clone())], ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
    }
    /// Sur un mort, on trouve parfois mieux qu'une bourse.
    pub(super) fn prendre_sa_lame(&mut self, k: Pid, v: Pid, l: Lid) {
        if !self.vivant(k) || k == v || self.joue(k) || self.joue(v) || self.relique_de(k, Chose::Lame).is_some() { return; }
        let Some(r) = self.lame_au_cote(v) else { return };
        if self.alea.pct(if self.personnes[k].traits.honneur > 55 { 15 } else { 60 }) { self.arracher_la_lame(k, v, l, r, "lame_prise"); }
    }

    /// La lame que portait q, même si un héritier la réclame déjà de loin.
    pub(crate) fn lame_au_cote(&self, q: Pid) -> Option<usize> {
        self.relique_de(q, Chose::Lame).or_else(|| { let e = self.personnes[q].evt_mort?; self.reliques.iter().position(|r| r.chose == Chose::Lame && r.passe.last().is_some_and(|x| x.1 == e) && r.passe.iter().rev().nth(1).is_some_and(|x| x.0 == q)) })
    }
    /// a prend à q, à terre, endormi ou mort, la lame qu'il portait. Les siens l'apprendront.
    pub(crate) fn arracher_la_lame(&mut self, a: Pid, q: Pid, l: Lid, r: usize, cle: &'static str) {
        let nom = self.nom_de_relique(r);
        let causes: Vec<Eid> = self.personnes[q].evt_mort.into_iter().chain(self.reliques[r].passe.last().map(|x| x.1)).collect();
        // Reprendre ce qui est à soi n'est pas voler.
        let sienne = self.reliques[r].du.is_some_and(|d| d == a || self.proche(a, d) >= 2);
        let t = self.dire(if sienne { "lame_reprise" } else { cle }, Scene { a: Some(a), b: Some(q), l: Some(l), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Relique, l, 26, format!("{} {} {nom} à {}", tp(a), if sienne { "reprend" } else { "prend" }, tp(q)), t, &[(Role::Acteur, a), (if self.vivant(q) { Role::Victime } else { Role::Evoque }, q)], &causes);
        self.retenir(q, a, -30, e, format!("{nom}, perdue devant tous"));
        if !sienne { for x in self.parente(q) { if x != a && self.proche(x, q) >= 2 { self.retenir(x, a, -24, e, format!("{nom}, prise à {}", tp(q))); } } }
        // L'héritier n'a pas eu le temps de la toucher.
        let mort = self.personnes[q].evt_mort;
        let k = &mut self.reliques[r];
        if k.main != Some(q) && k.passe.len() > 1 && k.passe.last().map(|x| x.1) == mort { k.passe.pop(); }
        (k.main, k.du) = (Some(a), if sienne { None } else { k.du.or(Some(q)) });
        k.passe.push((a, e));
    }

    /// Celui qui peut dire « elle est à nous ».
    pub(crate) fn ayant_droit(&self, r: usize) -> Option<Pid> {
        let q = &self.reliques[r];
        let (d, tient) = (q.du?, q.main?);
        let bon = |p: Pid| p != tient && self.vivant(p) && self.adulte(p) && !self.a_l_ecart(p);
        if bon(d) { return Some(d); }
        let sang = self.parente(d).into_iter().filter(|&p| bon(p) && self.proche(p, d) >= 2 && self.proche(p, tient) < 2).max_by_key(|&p| (self.proche(p, d), self.personnes[p].traits.courage, p));
        sang.or_else(|| self.personnes[d].maison.filter(|&m| self.active(m)).and_then(|m| self.decideur(m)).filter(|&p| bon(p)))
    }

    /// p la réclame à q. Un cœur droit la rend, un avide la vend, un autre la garde.
    pub(crate) fn reclamer(&mut self, p: Pid, q: Pid, r: usize, l: Lid) -> Reponse {
        let (nom, t) = (self.nom_de_relique(r), self.personnes[q].traits);
        let bourse = match self.personnes[p].maison { Some(m) if self.decideur(m) == Some(p) => Bourse::Maison(m), _ => Bourse::Personne(p) };
        let penche = t.honneur + self.opinion(q, p) / 2 + self.alea.i32(-15, 15);
        let quoi = if penche > 62 { Reponse::Rend } else if t.avidite > 45 && self.solde(bourse) >= OCCASION { Reponse::Vend } else { Reponse::Refuse };
        let prise = self.reliques[r].passe.last().map(|x| x.1).into_iter().collect::<Vec<_>>();
        let sc = |cle, w: &mut Monde| w.dire(cle, Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("x", nom.clone())] });
        match quoi {
            Reponse::Refuse => {
                let t = sc("lame_refusee", self);
                let e = self.evt(Genre::Relique, l, 22, format!("{} réclame {nom} à {}", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &prise);
                self.retenir(p, q, -38, e, format!("{nom}, qu'on refuse de rendre"));
                self.retenir(q, p, -10, e, "des menaces pour une lame".into());
            }
            _ => {
                if quoi == Reponse::Vend { self.payer(bourse, Bourse::Personne(q), OCCASION); }
                self.rendre_la_lame(q, p, r, l, quoi == Reponse::Vend);
            }
        }
        quoi
    }

    /// q remet la lame à p, qui la réclamait.
    pub(crate) fn rendre_la_lame(&mut self, q: Pid, p: Pid, r: usize, l: Lid, payee: bool) {
        let nom = self.nom_de_relique(r);
        let causes: Vec<Eid> = self.reliques[r].passe.last().map(|x| x.1).into_iter().collect();
        let t = self.dire(if payee { "lame_rachetee" } else { "lame_rendue" }, Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Relique, l, 26, format!("{} rend {nom} à {}", tp(q), tp(p)), t, &[(Role::Acteur, q), (Role::Acteur, p)], &causes);
        for s in self.personnes[p].souvenirs.iter_mut().filter(|s| s.cible == q && s.poids < 0 && s.motif.contains(&nom)) { s.poids /= 5; }
        if !payee { self.retenir(p, q, 34, e, format!("{nom}, rendue sans marchander")); self.reputer(q, Renom::Juste, 15, e); }
        self.changer_de_main(r, p, e);
        self.reliques[r].du = None;
    }
    pub(super) fn changer_de_main(&mut self, r: usize, p: Pid, e: Eid) { let k = &mut self.reliques[r]; k.main = Some(p); k.passe.push((p, e)); }

    /// p l'achète à q. Ce qui était volé l'est toujours.
    pub(crate) fn acheter_la_lame(&mut self, p: Pid, q: Pid, r: usize, l: Lid, bourse: Bourse) {
        self.payer(bourse, Bourse::Personne(q), OCCASION);
        let nom = self.nom_de_relique(r);
        let causes: Vec<Eid> = self.reliques[r].passe.last().map(|x| x.1).into_iter().collect();
        let t = self.dire("lame_vendue", Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Relique, l, 20, format!("{} achète {nom} à {}", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &causes);
        self.changer_de_main(r, p, e);
    }

    /// Un maître forge une lame pour p, et lui donne un nom.
    pub(crate) fn forger_une_lame(&mut self, f: Pid, p: Pid, l: Lid) -> Option<usize> {
        let nom = self.un_nom_de_lame()?;
        let t = self.dire(if f == p { "lame_forgee_a_soi" } else { "lame_forgee" }, Scene { a: Some(f), b: Some(p), l: Some(l), mots: &[("x", nom.clone())] });
        let mut ac = vec![(Role::Acteur, f)];
        if f != p { ac.push((Role::Acteur, p)); }
        let e = self.evt(Genre::Relique, l, 26, format!("{} forge {nom}", tp(f)), t, &ac, &[]);
        self.reliques.push(Relique { chose: Chose::Lame, nom, main: Some(p), forgeron: Some((f, e)), tues: vec![], du: None, etat: 100, brisee: None, reforgee: None, passe: vec![(p, e)] });
        Some(self.reliques.len() - 1)
    }

    // ---------- L'année ----------

    pub(super) fn vie_des_reliques(&mut self) {
        match self.date.rem_euclid(12) { 6 => self.commander_des_lames(), 10 => self.disputer_les_lames(), _ => {} }
    }

    fn commander_des_lames(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("commander_des_lames", l as u64);
            let f = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].metier == Metier::Artisan && self.savoir(p, Savoir::Forge) >= MAITRE).max_by_key(|&p| (self.savoir(p, Savoir::Forge), p));
            let Some(f) = f.filter(|_| self.alea.pct(7) && self.lieux[l].matiere.reserves[Denree::Fer as usize] >= 2 * matiere::BALLOT) else { continue };
            let bourse = |w: &Monde, p: Pid| match w.personnes[p].maison { Some(m) => Bourse::Maison(m), None => Bourse::Personne(p) };
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| p != f && self.disponible(p) && self.age(p) < 55 && self.personnes[p].traits.armes > 48 && self.relique_de(p, Chose::Lame).is_none() && self.solde(bourse(self, p)) >= COMMANDE + 30).collect();
            let Some(p) = self.tirer(&v) else { continue };
            if self.forger_une_lame(f, p, l).is_some() { self.puiser(l, Denree::Fer, 2 * matiere::BALLOT); let b = bourse(self, p); self.payer(b, Bourse::Personne(f), COMMANDE); }
        }
    }

    /// Personne n'en avait hérité. Une charrue la remonte.
    fn retrouver_la_lame(&mut self, r: usize, m: Pid) {
        let l = self.personnes[m].lieu;
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].metier == Metier::Paysan && self.relique_de(p, Chose::Lame).is_none()).collect();
        let Some(p) = self.tirer(&v) else { return };
        let nom = self.nom_de_relique(r);
        let causes: Vec<Eid> = self.personnes[m].evt_mort.into_iter().collect();
        let t = self.dire("lame_retrouvee", Scene { a: Some(p), b: Some(m), l: Some(l), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Relique, l, 18, format!("{} retrouve {nom}", tp(p)), t, &[(Role::Acteur, p), (Role::Evoque, m)], &causes);
        self.changer_de_main(r, p, e);
    }

    /// Avant l'hiver, chacun regarde ce que porte l'autre.
    fn disputer_les_lames(&mut self) {
        for r in 0..self.reliques.len() {
            self.des("disputer_les_lames", r as u64);
            if self.reliques[r].chose != Chose::Lame { continue; }
            if let Some(m) = self.reliques[r].main.filter(|&m| !self.vivant(m) && !self.joue(m)) { if self.alea.pct(3) { self.retrouver_la_lame(r, m); } continue; }
            let Some(q) = self.reliques[r].main.filter(|&q| self.vivant(q) && !self.suite.contains(&q) && !self.a_l_ecart(q)) else { continue };
            let l = self.personnes[q].lieu;
            if let Some(p) = self.ayant_droit(r).filter(|&p| !self.joue(p) && !self.suite.contains(&p)) {
                if self.personnes[p].traits.courage > 40 && self.alea.pct(9) {
                    if self.joue(q) { let e = self.reliques[r].passe.last().unwrap().1; self.aller_trouver(p, Affaire::Reclamer, e); } else if self.adulte(q) { self.reclamer(p, q, r, l); }
                    continue;
                }
            }
            if self.joue(q) { continue; }
            // Une belle lame au côté d'un pauvre fait envie à deux sortes de gens.
            let riche = self.decideur(self.lieux[l].proprietaire).filter(|&d| d != q && self.disponible(d) && self.relique_de(d, Chose::Lame).is_none() && self.personnes[d].traits.armes > 40);
            if let Some(d) = riche.filter(|_| self.adulte(q) && self.personnes[q].maison.is_none() && self.personnes[q].or() < 20 && self.personnes[q].traits.avidite > 35) {
                let m = self.personnes[d].maison.map_or(Bourse::Personne(d), Bourse::Maison);
                if self.solde(m) >= OCCASION + 40 && self.alea.pct(15) { self.acheter_la_lame(d, q, r, l, m); continue; }
            }
            if !self.alea.pct(7) { continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| { let t = self.personnes[p].traits; p != q && self.disponible(p) && self.age(p) < 50 && t.honneur < 35 && t.avidite > 55 && self.proche(p, q) < 2 && self.relique_de(p, Chose::Lame).is_none() }).collect();
            if let Some(p) = self.tirer(&v) { self.arracher_la_lame(p, q, l, r, "lame_volee"); self.mettre_a_prix(p, self.evts.len() - 1, 8); }
        }
    }
}
