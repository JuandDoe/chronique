//! Amitiés et rivalités : des liens choisis, hors du sang et du mariage. Ils aident, ils piquent, et parfois se retournent.
//!
//! Repères : Amitiés et rivalités ; `vecu()` dit ce que deux personnes ont en commun (`Vecu` : service, épreuve, enfance, noces), et sert aussi aux amours et aux mariages. Entre gens du commun, un lien ne s'écrit que s'il sort de l'ordinaire.

use super::*;

/// Ce que deux personnes ont en commun, et qui peut en faire des amis ou des amants.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Vecu { Service, Epreuve, Enfance, Noces }

impl Vecu {
    pub(super) fn cle(self) -> &'static str {
        match self { Vecu::Service => "vecu_service", Vecu::Epreuve => "vecu_epreuve", Vecu::Enfance => "vecu_enfance", Vecu::Noces => "vecu_noces" }
    }
}

impl Monde {
    /// Ce qui rapproche a de b, le plus fort d'abord : un bien reçu, une même épreuve, une enfance côte à côte.
    pub(super) fn vecu(&self, a: Pid, b: Pid) -> Option<(i32, Eid, Vecu)> {
        let (x, y) = (&self.personnes[a], &self.personnes[b]);
        let service = x.souvenirs.iter().filter(|s| s.cible == b && s.herite_de.is_none()).map(|s| (self.poids_actuel(s), s.evt, Vecu::Service)).filter(|s| s.0 >= 6).max_by_key(|s| (s.0, s.1));
        // Le même jour les a changés tous les deux.
        let epreuve = || x.epreuves.iter().rev().find(|k| y.epreuves.iter().any(|j| j.2 == k.2)).map(|k| (18, k.2, Vecu::Epreuve));
        let enfance = || {
            let (e, f) = (x.evt_naissance?, y.evt_naissance?);
            (self.evts[e].lieu == self.evts[f].lieu && (x.naissance - y.naissance).abs() <= 36).then(|| (12, e.max(f), Vecu::Enfance))
        };
        service.or_else(epreuve).or_else(enfance)
    }

    /// Le vécu, raconté. Un service se dit avec les mots qu'on en a gardés.
    pub(super) fn dire_le_vecu(&mut self, a: Pid, b: Pid, (_, evt, v): (i32, Eid, Vecu)) -> String {
        let trouve = |x: Pid, y: Pid| self.personnes[x].souvenirs.iter().filter(|s| s.evt == evt && s.cible == y && s.poids > 0).map(|s| s.motif.clone()).next();
        // Celui qui se souvient parle le premier.
        let (a, b, m) = match (trouve(a, b), trouve(b, a)) { (Some(m), _) => (a, b, m), (None, Some(m)) => (b, a, m), _ => (a, b, String::new()) };
        let l = self.personnes[b].lieu;
        self.dire(v.cle(), Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("m", m)] })
    }

    /// Les gens du commun aussi ont des amis. Il faut avoir vécu quelque chose ensemble, et se supporter.
    fn se_faire_un_ami(&mut self, p: Pid) {
        let l = self.personnes[p].lieu;
        let mut choix: Vec<(i32, Pid, Eid, Vecu)> = vec![];
        for &q in &self.par_lieu[l] {
            if q == p || self.joue(q) || !self.adulte(q) || self.personnes[q].maison.is_some() || (self.age(p) - self.age(q)).abs() > 25 || self.proche(p, q) > 1 { continue; }
            let Some((n, e, v)) = self.vecu(p, q).or_else(|| self.vecu(q, p)) else { continue };
            if self.opinion(p, q) < 5 || self.opinion(q, p) < 5 { continue; }
            choix.push((n + self.affinite(p, q) / 2, q, e, v));
        }
        let Some(&(n, q, e, v)) = choix.iter().max_by_key(|x| (x.0, x.1)) else { return };
        if n < 45 { return; }
        // Deux voisins qui s'entendent, cela se voit sans qu'on l'écrive.
        if self.alea.pct(18) { let t = self.dire_le_vecu(p, q, (n, e, v)); self.nouer_ainsi(p, q, true, t, vec![e]); }
        else if self.peuvent_se_lier(p, q, true) { self.lier(p, q, true, e); }
    }

    pub(super) fn peuvent_se_lier(&self, a: Pid, b: Pid, ami: bool) -> bool {
        let place = |x: Pid| self.vivant(x) && !self.joue(x) && self.adulte(x) && self.personnes[x].liens.iter().filter(|k| k.ami == ami).count() < if ami { 3 } else { 1 };
        a != b && place(a) && place(b) && self.lien_avec(a, b).is_none() && self.proche(a, b) <= 1
    }

    pub(super) fn lier(&mut self, a: Pid, b: Pid, ami: bool, evt: Eid) {
        for (x, y) in [(a, b), (b, a)] { self.personnes[x].liens.push(Lien { avec: y, ami, evt, victoires: 0 }); }
    }

    /// Entre gens du commun, seul ce qui sort de l'ordinaire s'écrit.
    fn cela_se_raconte(&mut self, a: Pid, b: Pid, sur_cent: i32) -> bool { self.rang(a).max(self.rang(b)) > 0 || self.alea.pct(sur_cent) }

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
        if !self.peuvent_se_lier(a, b, ami) { return false; }
        let l = self.personnes[b].lieu;
        let t = self.dire(cle, Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        self.nouer_ainsi(a, b, ami, t, causes)
    }
    pub(super) fn nouer_ainsi(&mut self, a: Pid, b: Pid, ami: bool, t: String, causes: Vec<Eid>) -> bool {
        if !self.peuvent_se_lier(a, b, ami) { return false; }
        let l = self.personnes[b].lieu;
        let r = self.rang(a).max(self.rang(b));
        let (genre, titre) = if ami { (Genre::Amitie, format!("L'amitié {} et {}", dp(a), dp(b))) } else { (Genre::Rivalite, format!("{} contre {}", tp(a), tp(b))) };
        let e = self.evt(genre, l, 14 + r * 4, titre, t, &[(Role::Acteur, a), (Role::Acteur, b)], &causes);
        self.lier(a, b, ami, e);
        true
    }

    /// De 0 à 100 : à quel point deux caractères se ressemblent.
    pub(super) fn affinite(&self, a: Pid, b: Pid) -> i32 {
        let (x, y) = (self.personnes[a].traits, self.personnes[b].traits);
        100 - ((x.honneur - y.honneur).abs() + (x.piete - y.piete).abs() + (x.compassion - y.compassion).abs() + (x.ambition - y.ambition).abs()) / 3
    }

    /// Deux personnes passent du temps ensemble. Le plus souvent, il n'en sort rien.
    pub(super) fn rencontrer(&mut self, a: Pid, b: Pid) {
        if a == b || (self.age(a) - self.age(b)).abs() > 15 { return; }
        let f = self.affinite(a, b);
        let ambitieux = |x: Pid| self.personnes[x].traits.ambition > 45;
        if f >= 82 && self.opinion(a, b) > 0 && self.opinion(b, a) > 0 { self.nouer(a, b, true, "amitie", vec![]); }
        else if f < 83 && (ambitieux(a) || ambitieux(b)) && !self.se_disputer_la_place(a, b) { self.se_disputer_la_place(b, a); }
    }

    pub(super) fn vie_des_liens(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("vie_des_liens_2", p);
            if !self.adulte(p) || self.joue(p) { continue; }
            if self.personnes[p].maison.is_none() {
                // On cherche surtout quand on n'a personne.
                let n = self.personnes[p].liens.iter().filter(|k| k.ami).count();
                if self.alea.sur10k([150, 40, 10, 0][n.min(3)]) { self.se_faire_un_ami(p); }
                if self.personnes[p].metier != Metier::Chevalier { continue; }
            }
            if self.alea.sur10k(30) {
                let l = self.personnes[p].lieu;
                let q = self.tirer(&self.par_lieu[l].clone()).unwrap();
                if self.personnes[q].maison.is_some() || self.personnes[q].metier == Metier::Chevalier { self.rencontrer(p, q); }
            }
        }
        for p in self.vivants.clone() {
            self.des_de("vie_des_liens", p);
            for k in self.personnes[p].liens.clone() {
                let q = k.avec;
                if !self.vivant(q) { self.pleurer(p, &k); }
                // Chaque paire n'est vue qu'une fois.
                else if p < q {
                    if k.ami { self.eprouver_amitie(p, &k); } else if self.alea.sur10k(self.au_temps(Air::Fer, 450, 220)) { self.rivaliser(p, &k); }
                }
            }
        }
    }

    fn pleurer(&mut self, p: Pid, k: &Lien) {
        let q = k.avec;
        self.personnes[p].liens.retain(|x| x.avec != q);
        // L'ami vient à l'enterrement, et ceux du mort s'en souviennent.
        if let Some(e) = self.personnes[q].evt_mort.filter(|_| k.ami && self.personnes[p].lieu == self.personnes[q].lieu) {
            for x in self.parente(q) { if self.vivant(x) && self.proche(x, q) == 3 { self.retenir(x, p, 14, e, "sa présence, le jour où l'on enterrait l'un des nôtres".into()); } }
        }
        if !self.cela_se_raconte(p, q, 15) { return; }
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
        if !self.cela_se_raconte(a, b, 15) { return self.retenir(b, a, 20, k.evt, "une aide sans condition".into()); }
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

#[cfg(test)]
mod essais {
    use super::*;

    /// Deux adultes du commun du même village, sans lien, sans passé commun, et de même humeur.
    fn deux_inconnus() -> (Monde, Pid, Pid) {
        let mut w = creer(Config { graine: 6, annees: 60, population: 500 });
        w.avancer(12);
        for l in 0..w.lieux.len() {
            let v: Vec<Pid> = w.par_lieu[l].iter().copied().filter(|&p| w.disponible(p) && w.personnes[p].maison.is_none() && (20..45).contains(&w.age(p))).collect();
            for &p in &v { for &q in &v {
                if p < q && w.proche(p, q) == 0 && w.vecu(p, q).is_none() && w.vecu(q, p).is_none() && (w.age(p) - w.age(q)).abs() < 14 {
                    w.personnes[q].traits = w.personnes[p].traits;
                    for x in [p, q] { w.personnes[x].liens.clear(); w.personnes[x].souvenirs.clear(); w.personnes[x].renom = None; }
                    return (w, p, q);
                }
            } }
        }
        panic!("personne")
    }

    #[test]
    fn une_amitie_nait_de_ce_qu_on_a_vecu() {
        let (mut w, p, q) = deux_inconnus();
        let l = w.personnes[p].lieu;
        for x in w.par_lieu[l].clone() { if x != p && x != q { let ailleurs = (l + 1) % w.lieux.len(); w.placer(x, ailleurs); } }
        w.se_faire_un_ami(p);
        assert!(w.lien_avec(p, q).is_none(), "amis sans rien avoir vécu");
        let e = w.evt(Genre::Feu, l, 10, "Un feu".into(), String::new(), &[(Role::Acteur, p)], &[]);
        for (x, y) in [(p, q), (q, p)] { w.retenir(x, y, 40, e, "des seaux portés à deux".into()); }
        assert_eq!(w.vecu(p, q).unwrap().1, e);
        w.se_faire_un_ami(p);
        let (a, b) = (w.lien_avec(p, q).unwrap().evt, w.lien_avec(q, p).unwrap().evt);
        assert!(a == b && (a == e || w.evts[a].causes == [e]));
        assert!(w.dire_le_vecu(q, p, (40, e, Vecu::Service)).contains("des seaux portés à deux"));
    }

    #[test]
    fn un_enfant_mort_change_un_couple() {
        for (piete, signe) in [(None, 1), (Some(100), -1)] {
            let (mut w, _, _) = deux_inconnus();
            let v = w.vivants.iter().copied().find(|&v| w.age(v) < 12 && matches!((w.personnes[v].mere, w.personnes[v].pere), (Some(a), Some(b)) if w.vivant(a) && w.personnes[a].conjoint == Some(b))).unwrap();
            let (a, b) = (w.personnes[v].mere.unwrap(), w.personnes[v].pere.unwrap());
            w.personnes[b].traits = w.personnes[a].traits;
            if let Some(n) = piete { (w.personnes[a].traits.piete, w.personnes[b].traits.piete, w.personnes[b].traits.compassion, w.personnes[a].traits.compassion) = (n, 0, 0, n); }
            let avant = w.opinion(a, b);
            let e = w.evt(Genre::Mort, w.personnes[v].lieu, 5, "Mort".into(), String::new(), &[(Role::Victime, v)], &[]);
            w.mourir(v, "essai".into(), e);
            w.pleurer_a_deux(v, e);
            assert_eq!((w.opinion(a, b) - avant).signum(), signe);
        }
    }
}
