//! Refuser l'impôt, et ce qui s'ensuit : un seigneur qui perd patience, des hommes sur la route, un hameau qui tient ou qui brûle.

use super::*;

/// Les assauts à repousser avant qu'un seigneur renonce.
const TENACITE: u32 = 2;

impl Edifice {
    fn defini(self) -> &'static str {
        match self {
            Edifice::Maison => "une maison",
            Edifice::Champ => "un champ",
            Edifice::Grenier => "le grenier",
            Edifice::Forge => "la forge",
            Edifice::Atelier => "l'atelier",
            Edifice::Taverne => "la taverne",
            Edifice::Chapelle => "la chapelle",
            Edifice::Palissade => "la palissade",
        }
    }
}

impl Monde {
    pub(crate) fn ten(&self, l: Lid) -> &Tenure { self.lieux[l].tenure.as_ref().unwrap() }
    pub(super) fn ten_mut(&mut self, l: Lid) -> &mut Tenure { self.lieux[l].tenure.as_mut().unwrap() }
    fn a_un(&self, l: Lid, e: Edifice) -> bool { self.lieux[l].hameau.as_ref().is_some_and(|h| h.compte(e) > 0) }
    pub fn est_garde(&self, p: Pid) -> bool { self.lieux[self.personnes[p].lieu].tenure.as_ref().is_some_and(|t| t.gardes.contains(&p)) }

    pub(crate) fn refuser_l_impot(&mut self, l: Lid) {
        let (p, m, f) = (self.ten(l).maitre, self.lieux[l].proprietaire, self.ten(l).origine);
        let t = self.dire("refus_impot", Scene { a: Some(p), l: Some(l), mots: &[("m", tm(m))], ..Default::default() });
        let e = self.evt(Genre::Revolte, l, 34, format!("{} ne paie plus l'impôt", tl(l)), t, &[(Role::Acteur, p)], &[f]);
        self.lier_maison(e, m);
        if let Some(d) = self.decideur(m) { self.retenir(d, p, -30, e, "un impôt refusé".into()); }
        let date = self.date;
        self.ten_mut(l).insoumis = Some((date, e));
    }

    pub(crate) fn se_soumettre(&mut self, l: Lid) {
        let (p, m) = (self.ten(l).maitre, self.lieux[l].proprietaire);
        let causes: Vec<Eid> = self.ten(l).insoumis.map(|x| x.1).into_iter().collect();
        let t = self.dire("soumission", Scene { a: Some(p), l: Some(l), mots: &[("m", tm(m))], ..Default::default() });
        let e = self.evt(Genre::Reconciliation, l, 20, format!("{} paie de nouveau l'impôt", tl(l)), t, &[(Role::Acteur, p)], &causes);
        self.lier_maison(e, m);
        let h = self.ten_mut(l);
        (h.insoumis, h.menace) = (None, None);
    }

    /// Chaque mois : le seigneur se fâche, prévient, et finit par venir. Si personne n'a joué l'assaut, il se règle ici.
    pub(super) fn tenir_tete(&mut self, l: Lid) {
        if self.lieux[l].tenure.is_none() { return; }
        let vivants: Vec<Pid> = self.ten(l).gardes.iter().copied().filter(|&p| self.vivant(p) && self.personnes[p].lieu == l).collect();
        self.ten_mut(l).gardes = vivants;
        let (h, m) = (self.ten(l), self.lieux[l].proprietaire);
        if let Some((quand, _)) = h.menace { if self.date > quand { self.regler_l_assaut(l); } return; }
        let (Some((depuis, refus)), repousses) = (h.insoumis, h.repousses) else { return };
        // Deux fois battu, un seigneur renonce. Jusqu'au jour où il entend parler du coffre.
        let coffre = self.lieux[l].or();
        let tente = repousses >= TENACITE;
        if tente && (coffre < 70 || !self.alea.pct((coffre / 30).min(12) as i32)) { return; }
        if self.date - depuis < 4 || self.en_guerre(m) || !self.alea.pct(20) { return; }
        let Some(d) = self.decideur(m).filter(|&d| !self.joue(d)) else { return };
        let t = self.dire(if tente { "menace_or" } else if self.lieux[l].hameau.is_some() { "menace_assaut" } else { "menace_fief" }, Scene { a: Some(d), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Complot, l, 24, format!("{} rassemble des hommes contre {}", tp(d), tl(l)), t, &[(Role::Acteur, d)], &[refus]);
        self.lier_maison(e, m);
        let quand = self.date + 1;
        self.ten_mut(l).menace = Some((quand, e));
        if tente { let t = self.ten_mut(l); (t.insoumis, t.repousses) = (Some((depuis, refus)), 1); }
    }

    /// Les deux camps se forment. `siens` : le joueur et sa bande, s'ils sont là.
    pub(crate) fn lancer_l_assaut(&mut self, l: Lid, siens: &[Pid]) -> Option<Champ> {
        if self.ten(l).emeute { return self.lancer_l_emeute(l, siens); }
        let (_, menace) = self.ten_mut(l).menace.take()?;
        let (m, maitre, gardes, repousses) = (self.lieux[l].proprietaire, self.ten(l).maitre, self.ten(l).gardes.clone(), self.ten(l).repousses);
        let d = self.decideur(m)?;
        let defense: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| (18..60).contains(&self.age(p)) && !self.joue(p) && !siens.contains(&p) && self.personnes[p].maison.is_none()
            && (gardes.contains(&p) || self.personnes[p].traits.courage > 45 && self.opinion(p, maitre) > -20)).collect();
        let sauf: Vec<Pid> = self.par_lieu[l].iter().chain(siens).copied().collect();
        let n = (if self.lieux[l].hameau.is_some() { 4 } else { 7 } + 2 * repousses as usize + (defense.len() + siens.len()) / 4).min(14);
        let attaque = self.lever(&[m], n, &sauf);
        if attaque.len() < 3 { return None; }
        let chef = if attaque.contains(&d) { d } else { attaque[0] };
        let t = self.dire("assaut", Scene { a: Some(chef), l: Some(l), mots: &[("n", attaque.len().to_string())], ..Default::default() });
        let mut acteurs = vec![(Role::Acteur, chef)];
        acteurs.extend(siens.iter().chain(&defense).map(|&p| (Role::Acteur, p)));
        let e = self.evt(Genre::Bataille, l, 44, format!("Assaut contre {}", tl(l)), t, &acteurs, &[menace]);
        self.lier_maison(e, m);
        Some(Champ { motif: Motif::Punir, evt: e, lieu: l, maisons: [m, m], camps: [attaque, defense], mien: 1 })
    }

    pub(crate) fn finir_l_assaut(&mut self, c: &Champ, vainqueur: usize) {
        match c.motif {
            Motif::Emeute(q) => return self.finir_l_emeute(c, q, vainqueur), Motif::Prise(p) => return self.finir_la_prise(c, p, vainqueur),
            Motif::Voiles(p) => return self.finir_le_raid(c, p, vainqueur), Motif::Convoi(g) => return self.finir_le_convoi(c, g, vainqueur), Motif::Siege(s) => return self.finir_l_escalade(c, s, vainqueur), _ => {}
        }
        let (l, m) = (c.lieu, c.maisons[0]);
        let (maitre, d) = (self.ten(l).maitre, self.decideur(m));
        if vainqueur == 0 {
            let t = self.dire("assaut_perdu", Scene { l: Some(l), mots: &[("m", tm(m))], ..Default::default() });
            self.evts[c.evt].texte.push_str(&format!(" {t}"));
            let or = self.lieux[l].or();
            self.payer(Bourse::Lieu(l), Bourse::Maison(m), or * 2 / 3);
            for _ in 0..2 { let n = self.lieux[l].hameau.as_ref().map_or(0, |h| h.batis.len()); if n > 1 { let k = self.alea.entre(1, n as i64 - 1) as usize; self.bruler(l, k, c.evt); } }
            self.lieux[l].grenier /= 2;
            self.lieux[l].malheur = Some(c.evt);
            if self.lieux[l].hameau.is_none() { return self.perdre_la_terre(l, "fief_repris", c.evt); }
            let h = self.ten_mut(l);
            (h.insoumis, h.repousses) = (None, 0);
            return;
        }
        let t = self.dire("assaut_repousse", Scene { l: Some(l), mots: &[("m", tm(m))], ..Default::default() });
        self.evts[c.evt].texte.push_str(&format!(" {t}"));
        self.ten_mut(l).repousses += 1;
        if self.vivant(maitre) {
            self.reputer(maitre, Renom::Brave, 30, c.evt);
            if let Some(d) = d { self.retenir(d, maitre, -35, c.evt, format!("une défaite {}", al(l))); }
            for p in c.camps[1].clone() { if self.vivant(p) { self.retenir(p, maitre, 15, c.evt, "un assaut repoussé ensemble".into()); } }
        }
        if self.ten(l).repousses < TENACITE { return; }
        let t = self.dire(if self.lieux[l].hameau.is_some() { "hameau_libre" } else { "fief_libre" }, Scene { l: Some(l), mots: &[("m", tm(m))], ..Default::default() });
        let gens: Vec<(Role, Pid)> = d.map(|d| (Role::Evoque, d)).into_iter().collect();
        self.evt(Genre::Paix, l, 48, format!("{} ne doit plus rien à personne", tl(l)), t, &gens, &[c.evt]);
        self.lieux[l].colere = 0;
    }

    /// Un bâtiment part en fumée. L'emplacement reste, à rebâtir pour une part du travail.
    pub(crate) fn bruler(&mut self, l: Lid, k: usize, e: Eid) {
        let Some(h) = self.lieux[l].hameau.as_mut() else { return };
        // La première cabane est en pierre, dit-on. Elle reste toujours debout.
        if k == 0 || k >= h.batis.len() { return; }
        let mut b = h.batis.remove(k);
        b.reste = b.quoi.travail() * 2 / 3;
        let quoi = b.quoi;
        h.chantiers.push(b);
        self.evts[e].texte.push_str(&format!(" {} a brûlé.", crate::export::majuscule(quoi.defini())));
    }

    /// L'assaut a eu lieu loin du joueur.
    fn regler_l_assaut(&mut self, l: Lid) {
        let Some(c) = self.lancer_l_assaut(l, &[]) else { return };
        let force = |w: &Monde, v: &[Pid]| v.iter().map(|&p| 20 + w.personnes[p].traits.armes + if w.est_garde(p) { 25 } else { 0 }).sum::<i32>();
        let mur = if self.a_un(l, Edifice::Palissade) { 140 } else { 100 };
        let maitre = self.ten(l).maitre;
        let plans = self.dresser_les_plans([c.camps[0][0], if self.vivant(maitre) { maitre } else { c.camps[1].first().copied().unwrap_or(maitre) }]);
        let (a, d) = (force(self, &c.camps[0]) * (self.alea.i32(75, 125) + plans.avantage(0)), force(self, &c.camps[1]) * mur * (self.alea.i32(75, 125) + plans.avantage(1)) / 100);
        let v = (d >= a) as usize;
        self.finir_les_plans(&plans, v, c.evt);
        for (n, pct) in [(v, 6), (1 - v, 18)] {
            for p in c.camps[n].clone() {
                if !self.vivant(p) || !self.alea.pct(pct) { continue; }
                let en_face: Vec<Pid> = c.camps[1 - n].iter().copied().filter(|&q| self.vivant(q)).collect();
                if !en_face.is_empty() { let k = self.tirer(&en_face).unwrap(); self.mourir_au_combat(p, k, &c); }
            }
        }
        self.finir_l_assaut(&c, v);
    }
}
