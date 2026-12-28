//! Amitiés et rivalités : des liens choisis, hors du sang et du mariage. Ils aident, ils piquent, et parfois se retournent.

use super::*;

impl Monde {
    pub(crate) fn lien_avec(&self, p: Pid, q: Pid) -> Option<&Lien> {
        self.personnes[p].liens.iter().find(|x| x.avec == q)
    }

    /// Les amis vivants et adultes, le plus haut placé d'abord.
    pub(super) fn ami_de(&self, p: Pid, garde: impl Fn(Pid) -> bool) -> Option<Pid> {
        self.personnes[p].liens.iter().filter(|x| x.ami && self.vivant(x.avec) && garde(x.avec)).map(|x| x.avec).max_by_key(|&q| (self.rang(q), q))
    }

    pub(super) fn delier(&mut self, p: Pid, q: Pid) {
        self.personnes[p].liens.retain(|x| x.avec != q);
        self.personnes[q].liens.retain(|x| x.avec != p);
    }

    /// Un lien naît, s'il reste de la place dans les deux cœurs.
    pub(super) fn nouer(&mut self, a: Pid, b: Pid, ami: bool, cle: &'static str, causes: Vec<Eid>) -> bool {
        let place = |x: Pid| self.vivant(x) && !self.joue(x) && self.adulte(x) && self.personnes[x].liens.iter().filter(|k| k.ami == ami).count() < if ami { 3 } else { 1 };
        if a == b || !place(a) || !place(b) || self.lien_avec(a, b).is_some() || self.proche(a, b) > 1 { return false; }
        let l = self.personnes[b].lieu;
        let t = self.dire(cle, Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let r = self.rang(a).max(self.rang(b));
        let (genre, titre) = if ami { (Genre::Amitie, format!("L'amitié {} et {}", dp(a), dp(b))) } else { (Genre::Rivalite, format!("{} contre {}", tp(a), tp(b))) };
        let e = self.evt(genre, l, 14 + r * 4, titre, t, &[(Role::Acteur, a), (Role::Acteur, b)], &causes);
        for (x, y) in [(a, b), (b, a)] { self.personnes[x].liens.push(Lien { avec: y, ami, evt: e, victoires: 0 }); }
        true
    }

    /// De 0 à 100 : à quel point deux caractères se ressemblent.
    fn affinite(&self, a: Pid, b: Pid) -> i32 {
        let (x, y) = (self.personnes[a].traits, self.personnes[b].traits);
        100 - ((x.honneur - y.honneur).abs() + (x.piete - y.piete).abs() + (x.compassion - y.compassion).abs() + (x.ambition - y.ambition).abs()) / 3
    }

    /// Deux personnes passent du temps ensemble. Le plus souvent, il n'en sort rien.
    pub(super) fn rencontrer(&mut self, a: Pid, b: Pid) {
        if a == b || (self.age(a) - self.age(b)).abs() > 15 { return; }
        let f = self.affinite(a, b);
        let ambitieux = |x: Pid| self.personnes[x].traits.ambition > 45;
        if f >= 82 && self.opinion(a, b) > 0 && self.opinion(b, a) > 0 { self.nouer(a, b, true, "amitie", vec![]); }
        else if f < 72 && ambitieux(a) && ambitieux(b) { self.nouer(a, b, false, "rivalite", vec![]); }
    }

    pub(super) fn vie_des_liens(&mut self) {
        for p in self.vivants.clone() {
            if !self.adulte(p) || self.personnes[p].maison.is_none() && self.personnes[p].metier != Metier::Chevalier { continue; }
            if self.alea.sur10k(30) {
                let l = self.personnes[p].lieu;
                let q = *self.alea.choix(&self.par_lieu[l]);
                if self.personnes[q].maison.is_some() || self.personnes[q].metier == Metier::Chevalier { self.rencontrer(p, q); }
            }
        }
        for p in self.vivants.clone() {
            for k in self.personnes[p].liens.clone() {
                let q = k.avec;
                if !self.vivant(q) { self.pleurer(p, &k); }
                // Chaque paire n'est vue qu'une fois.
                else if p < q {
                    if k.ami { self.eprouver_amitie(p, &k); } else if self.alea.sur10k(260) { self.rivaliser(p, &k); }
                }
            }
        }
    }

    fn pleurer(&mut self, p: Pid, k: &Lien) {
        let q = k.avec;
        self.personnes[p].liens.retain(|x| x.avec != q);
        let l = self.personnes[p].lieu;
        let t = self.dire(if k.ami { "ami_mort" } else { "rival_mort" }, Scene { a: Some(p), b: Some(q), ..Default::default() });
        let mut causes = vec![k.evt];
        causes.extend(self.personnes[q].evt_mort);
        let poids = 12 + self.rang(p) * 3;
        let titre = if k.ami { format!("{} pleure {}", tp(p), tp(q)) } else { format!("{} sans rival", tp(p)) };
        self.evt(if k.ami { Genre::Amitie } else { Genre::Rivalite }, l, poids, titre, t, &[(Role::Acteur, p), (Role::Evoque, q)], &causes);
    }

    fn eprouver_amitie(&mut self, p: Pid, k: &Lien) {
        let q = k.avec;
        // Une amitié ne survit pas à tout.
        for (x, y) in [(p, q), (q, p)] {
            if self.opinion(x, y) > -20 { continue; }
            let Some(s) = self.pire_contre(x, y) else { continue };
            self.delier(p, q);
            let l = self.personnes[x].lieu;
            let t = self.dire("amitie_brisee", Scene { a: Some(x), b: Some(y), mots: &[("m", s.motif.clone())], ..Default::default() });
            let e = self.evt(Genre::Amitie, l, 26 + self.rang(x).max(self.rang(y)) * 5, format!("{} et {} ne se parlent plus", tp(x), tp(y)), t, &[(Role::Acteur, x), (Role::Acteur, y)], &[k.evt, s.evt]);
            self.retenir(x, y, -30, e, "une amitié trahie".into());
            return;
        }
        if !self.alea.sur10k(70) { return; }
        let (a, b) = if self.alea.pct(50) { (p, q) } else { (q, p) };
        let l = self.personnes[b].lieu;
        let r = self.rang(a).max(self.rang(b));
        // Un ami sait parfois faire taire une rancune.
        let pire = self.personnes[b].souvenirs.iter().enumerate().filter(|(_, s)| s.cible != a && self.vivant(s.cible) && self.poids_actuel(s) <= -40)
            .min_by_key(|(_, s)| self.poids_actuel(s)).map(|(i, s)| (i, s.clone()));
        if let Some((i, s)) = pire {
            self.personnes[b].souvenirs[i].poids /= 3;
            let t = self.dire("apaiser", Scene { a: Some(a), b: Some(b), mots: &[("m", s.motif), ("c", tp(s.cible))], ..Default::default() });
            self.evt(Genre::Amitie, l, 20 + r * 5, format!("{} apaise {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b), (Role::Evoque, s.cible)], &[k.evt, s.evt]);
            return;
        }
        let n = self.personnes[a].or() / 3;
        if n < 4 || self.personnes[b].or() > self.personnes[a].or() { return; }
        let n = self.payer(Bourse::Personne(a), Bourse::Personne(b), n);
        let t = self.dire("ami_genereux", Scene { a: Some(a), b: Some(b), mots: &[("n", n.to_string())], ..Default::default() });
        let e = self.evt(Genre::Amitie, l, 10 + r * 3, format!("{} aide {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b)], &[k.evt]);
        self.retenir(b, a, 20, e, "une aide sans condition".into());
    }

    /// Une manche de plus. À la troisième victoire, il faut bien que cela finisse.
    fn rivaliser(&mut self, p: Pid, k: &Lien) {
        let q = k.avec;
        let i = self.alea.entre(0, 3) as usize;
        let force = |t: Traits| [t.armes, t.ruse, t.courage, t.ambition][i];
        let ecart = force(self.personnes[p].traits) - force(self.personnes[q].traits) + self.alea.i32(-45, 45);
        let (g, v) = if ecart >= 0 { (p, q) } else { (q, p) };
        let l = self.personnes[g].lieu;
        let r = self.rang(p).max(self.rang(q));
        let t = self.dire(["manche_armes", "manche_esprit", "manche_chasse", "manche_faveur"][i], Scene { a: Some(g), b: Some(v), ..Default::default() });
        let e = self.evt(Genre::Rivalite, l, 14 + r * 4, format!("{} l'emporte sur {}", tp(g), tp(v)), t, &[(Role::Acteur, g), (Role::Acteur, v)], &[k.evt]);
        let mut score = 0;
        // Chaque manche répond à la précédente.
        for (x, y) in [(g, v), (v, g)] {
            let m = self.personnes[x].liens.iter_mut().find(|m| m.avec == y).unwrap();
            m.evt = e;
            if x == g { m.victoires += 1; score = m.victoires; }
        }
        if score < 3 { return; }
        self.delier(p, q);
        let (tg, tv) = (self.personnes[g].traits, self.personnes[v].traits);
        if tg.honneur + tv.honneur + tg.compassion > 145 && self.nouer(v, g, true, "respect", vec![e]) { return; }
        let t = self.dire("rival_vaincu", Scene { a: Some(v), b: Some(g), ..Default::default() });
        let f = self.evt(Genre::Rivalite, l, 22 + r * 5, format!("{} s'avoue vaincu{}", tp(v), self.e(v)), t, &[(Role::Acteur, v), (Role::Evoque, g)], &[e]);
        self.retenir(v, g, -46, f, "des années passées dans son ombre".into());
    }

    /// Un ami se lève au procès. Rend ce que sa parole pèse, et l'événement qui en reste.
    pub(super) fn plaider(&mut self, accuse: Pid, juge: Pid, plaignant: Pid, causes: &[Eid]) -> Option<(i32, Eid)> {
        let a = self.ami_de(accuse, |x| x != juge && x != plaignant)?;
        if self.personnes[a].traits.courage < 40 { return None; }
        let l = self.personnes[juge].lieu;
        let t = self.dire("plaidoyer", Scene { a: Some(a), b: Some(accuse), ..Default::default() });
        let mut c = causes.to_vec();
        c.push(self.lien_avec(a, accuse).unwrap().evt);
        let e = self.evt(Genre::Amitie, l, 20 + self.rang(a).max(self.rang(accuse)) * 5, format!("{} défend {}", tp(a), tp(accuse)), t, &[(Role::Acteur, a), (Role::Evoque, accuse), (Role::Evoque, juge)], &c);
        self.retenir(accuse, a, 40, e, "une voix, quand toutes les autres se taisaient".into());
        self.reputer(a, Renom::Brave, 15, e);
        Some((18 + self.opinion(juge, a).max(0) / 4, e))
    }
}
