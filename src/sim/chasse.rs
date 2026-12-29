//! L'arc et l'arbalète : qui en porte, ce qu'on en rapporte des bois, et ceux qu'on touche en visant le cerf.

use super::*;

/// Ce qu'une forêt nourrit de gibier quand personne n'y chasse.
const PLEIN: i32 = 100;
/// Ce que coûte un cerf pris sur les terres d'un autre.
const AMENDE: i64 = 9;

impl Jet {
    pub fn nom(self) -> &'static str { match self { Jet::Rien => "rien", Jet::Arc => "arc", Jet::Arbalete => "arbalète" } }
    pub fn prix(self) -> i64 { match self { Jet::Rien => 0, Jet::Arc => 12, Jet::Arbalete => 38 } }
}

impl Monde {
    /// Ce que les bois de l nourrissent au mieux.
    pub(crate) fn gibier_plein(&self, l: Lid) -> i32 { (40 + self.bois(l) * 60 / 100) * match self.lieux[l].terrain { Terrain::Foret => PLEIN, Terrain::Montagne => 70, Terrain::Vallee => 45, _ => 25 } / 100 }
    fn archer(&self, p: Pid) -> bool { self.personnes[p].jet != Jet::Rien }
    /// Chasser ici est-il permis à p ? Les bois sont au seigneur, à ceux de sa maison et à qui l'a juré.
    pub(crate) fn peut_chasser(&self, p: Pid, l: Lid) -> bool {
        let m = self.lieux[l].proprietaire;
        self.personnes[p].maison == Some(m) || self.personnes[p].serment.is_some_and(|s| s.0 == m) || self.personnes[p].metier == Metier::Chevalier || self.lieux[l].hameau.is_some()
    }

    pub(super) fn vie_des_chasseurs(&mut self) {
        let mois = self.date.rem_euclid(12);
        if (3..9).contains(&mois) { for l in 0..self.lieux.len() { self.lieux[l].gibier = (self.lieux[l].gibier + 2 + self.gibier_plein(l) / 25).min(self.gibier_plein(l)); } }
        if mois == 7 { self.tailler_des_arcs(); }
        if mois == 8 { self.grandes_chasses(); }
        if !(6..12).contains(&mois) && mois != 0 { return; }
        for l in 0..self.lieux.len() {
            self.des("vie_des_chasseurs_2", l as u64);
            if self.lieux[l].gibier < 15 { continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.archer(p) && self.personnes[p].maison.is_none() && self.age(p) < 62).collect();
            for p in v { self.des_de("vie_des_chasseurs", p); if self.alea.pct(if self.a_faim(l) { 30 } else { 9 }) { self.guetter_le_cerf(p, l); } }
        }
    }

    /// L'été, ceux des bois se taillent un arc ; d'autres paient une arbalète.
    fn tailler_des_arcs(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("tailler_des_arcs", p);
            let q = &self.personnes[p];
            let l = q.lieu;
            if q.jet != Jet::Rien { if self.alea.pct(4) && !self.joue(p) && !self.suite.contains(&p) { self.personnes[p].jet = Jet::Rien; } continue; }
            if !self.disponible(p) || self.age(p) > 50 || q.metier == Metier::Pretre { continue; }
            let bois = matches!(self.lieux[l].terrain, Terrain::Foret | Terrain::Montagne);
            let (jet, chance) = match (q.maison, q.metier) { (Some(_), _) => (Jet::Arc, 12), (_, Metier::Chevalier | Metier::Marchand) => (Jet::Arbalete, 7), _ if bois => (Jet::Arc, 14), _ => (Jet::Arc, 3) };
            let bourse = match q.maison { Some(m) => Bourse::Maison(m), None => Bourse::Personne(p) };
            if self.solde(bourse) < jet.prix() + 3 || !self.alea.pct(chance) { continue; }
            self.payer(bourse, Bourse::Lieu(l), jet.prix());
            self.personnes[p].jet = jet;
        }
    }

    /// Une aube à l'affût. Le village mange, et le seigneur n'aime pas cela.
    fn guetter_le_cerf(&mut self, p: Pid, l: Lid) {
        let adresse = self.savoir(p, Savoir::Tir);
        self.pratiquer(p, Savoir::Tir, 170);
        if !self.alea.pct(18 + adresse / 2 + self.lieux[l].gibier / 4) { return; }
        self.lieux[l].gibier -= 5;
        let affames = self.a_faim(l);
        self.lieux[l].grenier += if affames { 3 } else { 1 };
        self.ceder_un_ballot(p, l, Denree::Fourrures);
        if !self.peut_chasser(p, l) && self.alea.pct((14 - self.savoir(p, Savoir::Discretion) / 9).max(3)) { return self.prendre_un_braconnier(p, l); }
        if affames && self.alea.pct(30) {
            let causes: Vec<Eid> = self.lieux[l].malheur.into_iter().collect();
            let t = self.dire("cerf_partage", Scene { a: Some(p), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Chasse, l, 12, format!("{} nourrit ses voisins", tp(p)), t, &[(Role::Acteur, p)], &causes);
            for q in self.par_lieu[l].clone() { if q != p && self.adulte(q) && self.alea.pct(25) { self.retenir(q, p, 14, e, "un cerf partagé en pleine disette".into()); } }
        } else if self.alea.pct(5) {
            let t = self.dire("cerf", Scene { a: Some(p), l: Some(l), ..Default::default() });
            self.evt(Genre::Chasse, l, 6, format!("{} abat un grand cerf", tp(p)), t, &[(Role::Acteur, p)], &[]);
        }
    }

    /// On a vu p avec un cerf sur le dos, et le cerf était au seigneur.
    pub(crate) fn prendre_un_braconnier(&mut self, p: Pid, l: Lid) {
        let m = self.lieux[l].proprietaire;
        let chef = self.decideur(m).filter(|&c| c != p);
        let causes: Vec<Eid> = self.lieux[l].malheur.filter(|_| self.a_faim(l)).into_iter().collect();
        let t = self.dire("braconnier", Scene { a: Some(p), b: chef, l: Some(l), mots: &[("m", tm(m))] });
        let e = self.evt(Genre::Chasse, l, 14, format!("{} braconne {}", tp(p), al(l)), t, &[(Role::Evoque, p)], &causes);
        self.lier_maison(e, m);
        let Some(c) = chef.filter(|&c| !self.joue(p) && !self.suite.contains(&p) && !self.joue(c)) else { return self.mettre_a_prix(p, e, AMENDE) };
        let k = self.personnes[c].traits;
        if k.compassion > if self.a_faim(l) { 50 } else { 82 } {
            let t = self.dire("braconnier_gracie", Scene { a: Some(c), b: Some(p), l: Some(l), ..Default::default() });
            let g = self.evt(Genre::Reconciliation, l, 14, format!("{} ferme les yeux", tp(c)), t, &[(Role::Acteur, c), (Role::Acteur, p)], &[e]);
            return self.retenir(p, c, 30, g, "un cerf pardonné".into());
        }
        if k.compassion < 38 && self.alea.pct(45) {
            // La main qui tient la corde.
            let v: Vec<usize> = (0..2).filter(|&n| self.personnes[p].membres[n] == Moignon::Entier).collect();
            if v.len() == 2 {
                let t = self.dire("braconnier_mutile", Scene { a: Some(c), b: Some(p), l: Some(l), ..Default::default() });
                let g = self.evt(Genre::Proces, l, 24, format!("{} fait un exemple {}", tp(c), dp(p)), t, &[(Role::Acteur, c), (Role::Evoque, p)], &[e]);
                self.mutiler(c, p, g, MEMBRES_PERDABLES[1]);
                self.reputer(c, Renom::Cruel, 25, g);
                self.personnes[p].jet = Jet::Rien;
                return;
            }
        }
        self.retenir(p, c, -14, e, "un cerf payé trop cher".into());
        self.mettre_a_prix(p, e, AMENDE);
    }

    /// À l'automne, les maisons chassent à courre. Dans les fourrés, on ne voit pas toujours qui tire, ni pourquoi.
    fn grandes_chasses(&mut self) {
        for m in 0..self.maisons.len() {
            self.des("grandes_chasses", m as u64);
            let Some(c) = self.decideur(m).filter(|_| self.active(m)) else { continue };
            let l = self.maisons[m].siege;
            if self.lieux[l].gibier < 10 || !self.alea.pct(14) || self.joue(c) { continue; }
            let mut v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| p != c && self.disponible(p) && self.age(p) < 65 && (self.personnes[p].maison.is_some() || self.personnes[p].metier == Metier::Chevalier)).collect();
            if v.len() < 2 || !self.disponible(c) { continue; }
            v.insert(0, c);
            for &p in &v { if self.archer(p) { self.pratiquer(p, Savoir::Tir, 200); } }
            self.lieux[l].gibier -= 8;
            // Celui qui hait quelqu'un, et qui sait que les bois sont profonds.
            let haine = v.iter().flat_map(|&p| v.iter().map(move |&x| (p, x))).filter(|&(p, x)| p != x && self.proche(p, x) < 3 && self.personnes[p].traits.honneur < 50 && self.personnes[p].traits.ruse > 45 && self.opinion(p, x) < -45).min_by_key(|&(p, x)| (self.opinion(p, x), p, x));
            if let Some((p, x)) = haine.filter(|_| self.alea.pct(45)) { self.tuer_a_la_chasse(p, x, l, true); }
            else if self.alea.pct(5) { let x = self.tirer(&v).unwrap(); let p = v.iter().copied().find(|&p| p != x).unwrap(); self.tuer_a_la_chasse(p, x, l, false); }
            else {
                let g = v.into_iter().max_by_key(|&p| (self.savoir(p, Savoir::Tir) + self.personnes[p].traits.courage / 3, p)).unwrap();
                let t = self.dire("grande_chasse", Scene { a: Some(c), b: (g != c).then_some(g), l: Some(l), ..Default::default() });
                self.evt(Genre::Chasse, l, 10, format!("Grande chasse {}", al(l)), t, &[(Role::Acteur, c), (Role::Evoque, g)], &[]);
            }
        }
    }

    /// Une flèche perdue. Ou pas perdue du tout.
    fn tuer_a_la_chasse(&mut self, p: Pid, x: Pid, l: Lid, voulu: bool) {
        let causes: Vec<Eid> = if voulu { self.pire_contre(p, x).map(|s| s.evt).into_iter().collect() } else { vec![] };
        let t = self.dire(if voulu { "chasse_meurtre" } else { "chasse_accident" }, Scene { a: Some(p), b: Some(x), l: Some(l), ..Default::default() });
        let rang = self.rang(x);
        let e = self.evt(if voulu { Genre::Meurtre } else { Genre::Chasse }, l, 36 + rang * 8, format!("{} ne revient pas de la chasse", tp(x)), t, &[(Role::Acteur, p), (Role::Victime, x)], &causes);
        let proches: Vec<Pid> = self.parente(x).into_iter().filter(|&q| q != p && self.adulte(q) && self.proche(q, x) >= 2).collect();
        if voulu { let c = self.rumeur(Sujet::Meurtre { tueur: p, victime: x }, true, e, None, "un valet a ramassé la flèche".into()); self.apprendre(p, c, None); }
        else { for &q in &proches { self.retenir(q, p, if self.proche(q, x) == 3 { -30 } else { -16 }, e, format!("la mort {} à la chasse", dp(x))); } }
        let cs = self.accorder(x, "tué");
        self.mourir(x, format!("{cs} d'une flèche, à la chasse"), e);
        if voulu { self.laisser_un_mystere(p, x, e, false); }
    }
}
