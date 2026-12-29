//! Les fiançailles arrangées : deux maisons promettent leurs héritiers encore enfants.
//!
//! C'est un contrat entre chefs, avec une dot versée d'avance. Les promis grandissent chacun chez soi,
//! et les noces n'ont lieu que lorsque tous deux sont adultes. D'ici là, bien des choses peuvent la défaire.

use super::*;

impl Monde {
    pub(crate) fn promis(&self, x: Pid) -> Option<&Promesse> {
        self.promesses.iter().find(|p| p.a == x || p.b == x)
    }

    fn a_promettre(&self, x: Pid) -> bool {
        let q = &self.personnes[x];
        (3..16).contains(&self.age(x)) && q.conjoint.is_none() && q.otage.is_none() && self.promis(x).is_none()
    }

    fn ennemies(&self, m: Mid, n: Mid) -> Option<Eid> {
        self.guerres.iter().find(|g| !g.finie && (g.attaque.contains(&m) && g.defense.contains(&n) || g.attaque.contains(&n) && g.defense.contains(&m))).map(|g| g.evt)
    }

    /// Ce que vaut une alliance avec la maison n, aux yeux de d.
    fn valeur(&self, d: Pid, n: Mid) -> i32 {
        let avis = self.decideur(n).map_or(0, |dn| self.opinion(d, dn));
        self.terres(n).len() as i32 * 5 + avis / 2 + if n == self.trone { 20 } else { 0 }
    }

    /// Le meilleur parti pour x, promis ou non par ailleurs.
    fn meilleur_parti(&self, x: Pid, m: Mid, d: Pid) -> Option<(i32, Mid, Pid)> {
        let mut meilleur = None;
        for n in 0..self.maisons.len() {
            if n == m || !self.active(n) || self.ennemies(m, n).is_some() { continue; }
            let Some(dn) = self.decideur(n) else { continue };
            if dn == d || !self.adulte(dn) || self.pire_contre(d, dn).is_some() { continue; }
            let v = self.valeur(d, n);
            for &q in &self.par_maison[n] {
                let ecart = (self.age(x) - self.age(q)).abs();
                if ecart > 7 || self.personnes[q].sexe == self.personnes[x].sexe || !self.a_promettre(q) || self.proche(x, q) > 0 { continue; }
                meilleur = meilleur.max(Some((v - ecart, n, q)));
            }
        }
        meilleur
    }

    fn accepte(&mut self, n: Mid, d: Pid, m: Mid) -> bool {
        let Some(dn) = self.decideur(n) else { return false };
        self.opinion(dn, d) + self.terres(m).len() as i32 * 4 + self.alea.i32(-20, 20) > 0
    }

    /// Une fois l'an, les chefs cherchent un parti pour leurs héritiers.
    pub(super) fn projets_de_fiancailles(&mut self) {
        for m in 0..self.maisons.len() {
            self.des("projets_de_fiancailles", m as u64);
            if !self.active(m) || self.maisons[m].or() < 20 { continue; }
            let Some(d) = self.decideur(m).filter(|&d| self.adulte(d)) else { continue };
            if !self.alea.pct(8) { continue; }
            let Some(x) = self.enfant_a_promettre(m) else { continue };
            let Some((_, n, q)) = self.meilleur_parti(x, m, d) else { continue };
            if self.accepte(n, d, m) { self.promettre((m, x), (n, q), vec![]); }
        }
    }

    fn enfant_a_promettre(&self, m: Mid) -> Option<Pid> {
        let chef = self.maisons[m].chef?;
        self.par_maison[m].iter().copied().filter(|&x| self.a_promettre(x)).max_by_key(|&x| (self.proche(x, chef), self.age(x), x))
    }

    /// Une paix peut se sceller par une promesse plutôt que par un otage.
    pub(super) fn promesse_de_paix(&mut self, perdant: Mid, gagnant: Mid, paix: Eid) {
        let Some(x) = self.enfant_a_promettre(perdant) else { return };
        let q = self.par_maison[gagnant].iter().copied().filter(|&q| self.a_promettre(q) && self.personnes[q].sexe != self.personnes[x].sexe
            && self.proche(x, q) == 0 && (self.age(x) - self.age(q)).abs() <= 7).max_by_key(|&q| (self.age(q), q));
        if let Some(q) = q { self.promettre((perdant, x), (gagnant, q), vec![paix]); }
    }

    /// La maison qui demande verse la dot.
    fn promettre(&mut self, (m, x): (Mid, Pid), (n, q): (Mid, Pid), causes: Vec<Eid>) {
        let (Some(d), Some(dn)) = (self.decideur(m), self.decideur(n)) else { return };
        // Ses enfants, le joueur les mariera lui-même.
        if self.joue(d) || self.joue(dn) { return; }
        let l = self.maisons[n].siege;
        let or = (self.maisons[m].or() / 4).clamp(5, 60);
        let dot = self.payer(Bourse::Maison(m), Bourse::Maison(n), or);
        let jure = self.pacte(m, n).is_none() && [m, n].iter().all(|&y| self.pactes.iter().filter(|p| !p.rompu && (p.a == y || p.b == y)).count() < 2);
        let ages = |w: &Monde, y: Pid| { let a = w.age(y); format!("{a} an{}", if a > 1 { "s" } else { "" }) };
        let (n1, n2) = (ages(self, x), ages(self, q));
        let mut t = self.dire("promesse", Scene { a: Some(d), b: Some(dn), mots: &[("x", tp(x)), ("y", tp(q)), ("n1", n1), ("n2", n2)], ..Default::default() });
        let attente = self.dire("noces_plus_tard", Scene { mots: &[("n", dot.to_string())], ..Default::default() });
        t.push_str(&format!(" {attente}"));
        if jure { t.push_str(" En attendant, les deux maisons jurent un pacte."); }
        let e = self.evt(Genre::Fiancailles, l, 26, format!("Fiançailles {} et {}", dp(x), dp(q)), t,
            &[(Role::Acteur, d), (Role::Acteur, dn), (Role::Evoque, x), (Role::Evoque, q)], &causes);
        if jure { self.pactes.push(Pacte { a: m, b: n, evt: e, rompu: false }); }
        self.retenir(d, dn, 18, e, "des enfants promis l'un à l'autre".into());
        self.retenir(dn, d, 18, e, "des enfants promis l'un à l'autre".into());
        self.promesses.push(Promesse { a: x, b: q, ma: m, mb: n, dot, evt: e });
    }

    /// Chaque mois : une promesse tient, se défait, ou s'accomplit.
    pub(super) fn suivre_promesses(&mut self) {
        let mut i = 0;
        while i < self.promesses.len() {
            let evt = self.promesses[i].evt;
            self.suivre(i);
            if self.promesses.get(i).is_some_and(|p| p.evt == evt) { i += 1; }
        }
    }

    fn suivre(&mut self, i: usize) {
        let p = self.promesses[i].clone();
        let fin = format!("La fin des fiançailles {} et {}", dp(p.a), dp(p.b));
        if let Some(x) = [p.a, p.b].into_iter().find(|&x| !self.vivant(x)) {
            let y = if x == p.a { p.b } else { p.a };
            let t = self.dire("promis_mort", Scene { a: Some(x), b: Some(y), ..Default::default() });
            let c = self.personnes[x].evt_mort.into_iter().collect();
            self.defaire(i, (Genre::Fiancailles, 24), fin, t, &[(Role::Evoque, x), (Role::Evoque, y)], c, None);
            return;
        }
        for (x, m) in [(p.a, p.ma), (p.b, p.mb)] {
            if self.personnes[x].maison == Some(m) { continue; }
            let c = self.personnes[x].evts.last().copied().into_iter().collect();
            self.defaire(i, (Genre::Fiancailles, 24), fin, format!("{} n'est plus des {}. La promesse ne vaut plus rien.", tp(x), tm(m)), &[(Role::Evoque, x)], c, None);
            return;
        }
        if let Some(g) = self.ennemies(p.ma, p.mb) {
            let t = self.dire("promesse_guerre", Scene { a: Some(p.a), b: Some(p.b), mots: &[("m", tm(p.ma)), ("n", tm(p.mb))], ..Default::default() });
            self.defaire(i, (Genre::Fiancailles, 32), fin, t, &[(Role::Evoque, p.a), (Role::Evoque, p.b)], vec![g], None);
            return;
        }
        if self.adulte(p.a) && self.adulte(p.b) {
            if self.refuser_les_noces(i, &p, p.a, p.b) || self.refuser_les_noces(i, &p, p.b, p.a) { return; }
            self.promesses.remove(i);
            let e = self.celebrer(p.a, p.b, None, vec![p.evt]);
            let quand = an(self.evts[p.evt].date);
            self.evts[e].texte.push_str(&format!(" La promesse de l'an {quand} est tenue."));
            self.evts[e].poids = 32;
            for m in [p.ma, p.mb] { if let Some(d) = self.decideur(m) { self.reputer(d, Renom::Juste, 30, e); } }
            return;
        }
        if self.date.rem_euclid(12) == 3 && !self.trahir_la_promesse(i, (p.a, p.ma), (p.b, p.mb)) {
            self.trahir_la_promesse(i, (p.b, p.mb), (p.a, p.ma));
        }
    }

    /// Devenu adulte, x choisit : son cœur ou sa rancune, contre la parole de sa maison.
    fn refuser_les_noces(&mut self, i: usize, p: &Promesse, x: Pid, y: Pid) -> bool {
        let (mx, my) = if x == p.a { (p.ma, p.mb) } else { (p.mb, p.ma) };
        let t = self.personnes[x].traits;
        if t.courage + 35 <= t.honneur + self.alea.i32(-10, 50) { return false; }
        let aime = self.personnes[x].amour.filter(|&a| a != y && self.vivant(a));
        let grief = self.pire_grief(x, my).filter(|s| self.poids_actuel(s) < -45);
        let (texte, cause) = match (aime, grief) {
            (Some(a), _) => (self.dire("refus_coeur", Scene { a: Some(x), b: Some(y), mots: &[("c", tp(a))], ..Default::default() }), self.dernier_evt(x, Genre::Amour)),
            (_, Some(s)) => (self.dire("refus_haine", Scene { a: Some(x), b: Some(y), mots: &[("m", s.motif)], ..Default::default() }), Some(s.evt)),
            _ => return false,
        };
        let mut ac = vec![(Role::Acteur, x), (Role::Victime, y)];
        ac.extend(aime.map(|a| (Role::Evoque, a)));
        let e = self.defaire(i, (Genre::Affront, 46), format!("{} refuse d'épouser {}", tp(x), tp(y)), texte, &ac, cause.into_iter().collect(), Some(mx));
        self.reputer(x, Renom::Parjure, 25, e);
        self.retenir(y, x, -40, e, "des noces refusées au dernier moment".into());
        if let Some(d) = self.decideur(mx) { self.retenir(d, x, -42, e, "la parole de la maison bafouée".into()); }
        if let Some(d) = self.decideur(my) {
            self.retenir(d, x, -50, e, "des noces refusées au dernier moment".into());
            if let Some(dx) = self.decideur(mx) { self.retenir(d, dx, -30, e, "une promesse que sa maison n'a pas su tenir".into()); }
        }
        true
    }

    /// Une meilleure alliance se présente : le chef de m reprend sa parole.
    fn trahir_la_promesse(&mut self, i: usize, (x, m): (Pid, Mid), (y, n): (Pid, Mid)) -> bool {
        let (Some(d), Some(dn)) = (self.decideur(m), self.decideur(n)) else { return false };
        // Au-delà de quinze ans, il est trop tard pour chercher un autre parti.
        if !self.adulte(d) || self.age(x) > 15 { return false; }
        let Some((v, n2, q)) = self.meilleur_parti(x, m, d).filter(|b| b.1 != n) else { return false };
        let t = self.personnes[d].traits;
        if v - self.valeur(d, n) + (t.ambition - t.honneur) / 2 <= self.alea.i32(15, 90) || !self.accepte(n2, d, m) { return false; }
        let texte = self.dire("promesse_rompue", Scene { a: Some(d), b: Some(dn), mots: &[("x", tp(x)), ("y", tp(y)), ("n", tm(n2))], ..Default::default() });
        let causes = self.pire_grief(d, n).map(|s| s.evt).into_iter().collect();
        let e = self.defaire(i, (Genre::Affront, 48), format!("{} reprend sa parole", tp(d)), texte, &[(Role::Acteur, d), (Role::Victime, dn), (Role::Evoque, x), (Role::Evoque, y)], causes, Some(m));
        self.reputer(d, Renom::Parjure, 45, e);
        for q in self.membres(n) {
            if self.adulte(q) { self.retenir(q, d, if q == dn { -64 } else { -34 }, e, "une promesse de mariage rompue".into()); }
        }
        self.promettre((m, x), (n2, q), vec![e]);
        true
    }

    /// Efface la promesse, tranche le sort de la dot et raconte le tout. `fautif` est la maison qui manque à sa parole.
    fn defaire(&mut self, i: usize, (genre, poids): (Genre, i32), titre: String, mut texte: String, acteurs: &[(Role, Pid)], mut causes: Vec<Eid>, fautif: Option<Mid>) -> Eid {
        let p = self.promesses.remove(i);
        causes.push(p.evt);
        let mut ac = acteurs.to_vec();
        let mut garde = None;
        let mut rend = false;
        if let (Some(da), Some(db)) = (self.decideur(p.ma), self.decideur(p.mb)) {
            let s = Scene { a: Some(db), b: Some(da), mots: &[("n", p.dot.to_string())], ..Default::default() };
            let cle = if fautif == Some(p.ma) { "dot_perdue" } else {
                let honnete = self.personnes[db].traits.honneur + self.opinion(db, da) / 3 + self.alea.i32(-20, 20) > 42;
                rend = honnete && self.maisons[p.mb].or() >= p.dot;
                if !rend { garde = Some((da, db)); }
                if rend { "dot_rendue" } else { "dot_gardee" }
            };
            texte.push(' ');
            texte.push_str(&self.dire(cle, s));
            ac.extend([(Role::Evoque, da), (Role::Evoque, db)]);
        }
        let l = self.maisons[p.mb].siege;
        let e = self.evt(genre, l, poids, titre, texte, &ac, &causes);
        if rend {
            self.payer(Bourse::Maison(p.mb), Bourse::Maison(p.ma), p.dot);
            if let Some(d) = self.decideur(p.mb) { self.reputer(d, Renom::Juste, 40, e); }
        }
        if let Some((da, db)) = garde { self.retenir(da, db, -34, e, "une dot jamais rendue".into()); self.reputer(db, Renom::Parjure, 25, e); }
        if fautif.is_some() {
            // Le pacte juré avec cette promesse tombe avec elle.
            for k in &mut self.pactes { if k.evt == p.evt { k.rompu = true; } }
        }
        e
    }
}
