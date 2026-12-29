//! On ne reste pas celui qu'on est né. Ce qu'on fait, ce qu'on perd et ce qu'on reçoit déplace un trait de caractère, et l'on sait dire lequel, et depuis quand.
//!
//! Le joueur est celui qu'il décide d'être : la chronique ne touche pas à son caractère.
//!
//! Repères : Ce que la vie change à un caractère (`Trempe`, `Personne.epreuves`, `change()`) : chaque mois, `epreuve()` relit les événements et déplace un trait, avec sa cause ; `inne()` dit ce qu'on était en naissant, et c'est cela dont on hérite. Jamais le joueur.

use super::*;

/// Au plus loin de ce qu'on était en naissant.
const ECART: i32 = 34;
/// Assez pour que les autres le remarquent.
const TOURNANT: i32 = 22;

impl Trempe {
    pub const TOUTES: [Trempe; 7] = [Trempe::Honneur, Trempe::Courage, Trempe::Compassion, Trempe::Ruse, Trempe::Avidite, Trempe::Piete, Trempe::Ambition];
    /// Ce qu'on devient, dans un sens puis dans l'autre.
    pub(crate) fn devenir(self, plus: bool, femme: bool) -> &'static str {
        let (il, elle) = match (self, plus) {
            (Trempe::Honneur, true) => ("plus droit", "plus droite"), (Trempe::Honneur, false) => ("moins regardant sur sa parole", "moins regardante sur sa parole"),
            (Trempe::Courage, true) => ("plus hardi", "plus hardie"), (Trempe::Courage, false) => ("plus craintif", "plus craintive"),
            (Trempe::Compassion, true) => ("plus tendre", "plus tendre"), (Trempe::Compassion, false) => ("plus dur", "plus dure"),
            (Trempe::Ruse, true) => ("plus méfiant", "plus méfiante"), (Trempe::Ruse, false) => ("plus confiant", "plus confiante"),
            (Trempe::Avidite, true) => ("plus près de ses sous", "plus près de ses sous"), (Trempe::Avidite, false) => ("moins attaché à l'or", "moins attachée à l'or"),
            (Trempe::Piete, true) => ("plus pieux", "plus pieuse"), (Trempe::Piete, false) => ("fâché avec les prêtres", "fâchée avec les prêtres"),
            (Trempe::Ambition, true) => ("plus ambitieux", "plus ambitieuse"), (Trempe::Ambition, false) => ("sans plus rien vouloir", "sans plus rien vouloir"),
        };
        if femme { elle } else { il }
    }
    fn cle(self, plus: bool) -> &'static str {
        match (self, plus) {
            (Trempe::Honneur, true) => "devenu_droit", (Trempe::Honneur, false) => "devenu_tordu", (Trempe::Courage, true) => "devenu_hardi", (Trempe::Courage, false) => "devenu_craintif",
            (Trempe::Compassion, true) => "devenu_tendre", (Trempe::Compassion, false) => "devenu_dur", (Trempe::Ruse, true) => "devenu_mefiant", (Trempe::Ruse, false) => "devenu_confiant",
            (Trempe::Avidite, true) => "devenu_avare", (Trempe::Avidite, false) => "devenu_detache", (Trempe::Piete, true) => "devenu_pieux", (Trempe::Piete, false) => "devenu_impie",
            (Trempe::Ambition, true) => "devenu_ambitieux", (Trempe::Ambition, false) => "devenu_las",
        }
    }
}
impl Traits {
    fn trempe(&mut self, t: Trempe) -> &mut i32 {
        match t { Trempe::Honneur => &mut self.honneur, Trempe::Courage => &mut self.courage, Trempe::Compassion => &mut self.compassion, Trempe::Ruse => &mut self.ruse, Trempe::Avidite => &mut self.avidite, Trempe::Piete => &mut self.piete, Trempe::Ambition => &mut self.ambition }
    }
}

impl Monde {
    /// De combien ce trait a bougé depuis la naissance, et par quoi le plus.
    pub fn change(&self, p: Pid, t: Trempe) -> (i32, Option<Eid>) {
        let v = self.personnes[p].epreuves.iter().filter(|x| x.0 == t);
        let n: i32 = v.clone().map(|x| x.1).sum();
        (n, v.filter(|x| x.1.signum() == n.signum()).max_by_key(|x| (x.1.abs(), std::cmp::Reverse(x.2))).map(|x| x.2))
    }

    /// Ce que p était en naissant.
    pub(super) fn inne(&self, p: Pid) -> Traits {
        let mut t = self.personnes[p].traits;
        for &(x, n, _) in &self.personnes[p].epreuves { *t.trempe(x) -= n; }
        t
    }

    /// Ce mois-ci a laissé des traces : on les relève, puis on voit qui n'est plus le même.
    pub(super) fn vie_des_caracteres(&mut self) {
        let depuis = std::mem::replace(&mut self.a_eprouver, self.evts.len());
        let mut touches: Vec<(Pid, Trempe, i32, Eid)> = vec![];
        for e in depuis..self.evts.len() {
            for &(r, p) in &self.evts[e].acteurs { touches.extend(self.epreuve(e, r, p).into_iter().map(|(t, n)| (p, t, n, e))); }
            if self.evts[e].genre == Genre::Famine && self.evts[e].titre.starts_with("Famine") {
                // Avoir eu faim ne s'oublie pas, enfant surtout.
                for &p in &self.par_lieu[self.evts[e].lieu] { if self.personnes[p].maison.is_none() { touches.push((p, Trempe::Avidite, if self.age(p) < 16 { 7 } else { 3 }, e)); } }
            }
        }
        // Ce qu'on nous a fait, en bien ou en mal, et ceux qu'on a perdus.
        for &p in &self.vivants {
            for s in self.personnes[p].souvenirs.iter().rev().take_while(|s| s.date >= self.date - 1) {
                if s.herite_de.is_some() || s.evt < depuis { continue; }
                if s.poids >= 40 { touches.push((p, Trempe::Compassion, 4, s.evt)); }
                else if s.poids <= -60 { touches.push((p, Trempe::Compassion, -4, s.evt)); touches.push((p, Trempe::Ruse, 4, s.evt)); }
            }
        }
        for e in depuis..self.evts.len() {
            let morts: Vec<Pid> = self.evts[e].acteurs.iter().map(|a| a.1).filter(|&v| self.personnes[v].evt_mort == Some(e)).collect();
            for &v in &morts { self.pleurer_a_deux(v, e); }
            for v in morts { for q in self.parente(v) { if self.vivant(q) && self.proche(q, v) == 3 { let (t, n) = self.deuil(q, v); touches.push((q, t, n, e)); } } }
        }
        for (p, t, n, e) in touches { self.tremper(p, t, n, e); }
    }

    /// Un enfant mort rapproche ses parents, ou met une table entre eux.
    pub(super) fn pleurer_a_deux(&mut self, v: Pid, e: Eid) {
        let (Some(a), Some(b)) = (self.personnes[v].mere, self.personnes[v].pere) else { return };
        if self.personnes[a].conjoint != Some(b) { return; }
        let (n, m) = if self.affinite(a, b) >= 76 { (18, "un enfant porté en terre à deux") } else { (-18, "un deuil où chacun s'est tu de son côté") };
        for (x, y) in [(a, b), (b, a)] { self.retenir(x, y, n, e, m.into()); }
    }

    /// Un deuil endurcit les uns, courbe les autres, et en fâche quelques-uns avec le ciel. Cela dépend de ce qu'on était.
    fn deuil(&self, q: Pid, v: Pid) -> (Trempe, i32) {
        let t = self.personnes[q].traits;
        // Un vieux père qui s'éteint, c'est dans l'ordre des choses.
        let n = if self.age(v) >= 60 { 3 } else { 8 };
        if t.piete >= 58 { (Trempe::Piete, n) } else if t.piete < 36 { (Trempe::Piete, -n) } else if t.courage >= 55 { (Trempe::Compassion, -n) }
        // Perdre son père ou sa mère laisse une place à tenir ; perdre un enfant, un mari ou une sœur en laisse une vide.
        else if self.parents(q).contains(&v) { if self.age(q) < 25 { (Trempe::Courage, n) } else { (Trempe::Ambition, n) } } else { (Trempe::Ambition, -n) }
    }

    /// Ce qu'un événement change chez p, selon le rôle qu'il y a tenu.
    fn epreuve(&self, e: Eid, r: Role, p: Pid) -> Vec<(Trempe, i32)> {
        let x = &self.evts[e];
        let dit = |m: &str| x.titre.contains(m);
        let (acteur, t) = (r == Role::Acteur, self.personnes[p].traits);
        match x.genre {
            // Tuer ronge ceux qui avaient un cœur, et finit d'éteindre les autres.
            Genre::Meurtre if acteur => if t.compassion > 50 { vec![(Trempe::Piete, 9), (Trempe::Courage, -5)] } else { vec![(Trempe::Compassion, -8), (Trempe::Honneur, -6)] },
            Genre::Bataille if acteur => vec![(Trempe::Courage, if t.courage > 45 { 5 } else { -7 })],
            Genre::Duel if acteur => vec![(Trempe::Courage, if self.vivant(p) && t.courage > 50 { 4 } else { -7 })],
            Genre::Trahison if acteur => vec![(Trempe::Honneur, -8), (Trempe::Ruse, 4)],
            Genre::Proces if dit(" au cachot ") && !acteur => vec![(Trempe::Ruse, 8), (Trempe::Honneur, -9)],
            Genre::Reconciliation if dit(" revient de loin") => if acteur { vec![(Trempe::Compassion, 5)] } else { vec![(Trempe::Courage, -7), (Trempe::Piete, 5)] },
            Genre::Reconciliation if dit(" prend chez ") => vec![(Trempe::Compassion, if acteur { 6 } else { 9 })],
            Genre::Peste if dit(" sort du lit") => vec![(Trempe::Compassion, 6)],
            Genre::Peste if dit(" et laisse ") && acteur => vec![(Trempe::Courage, -7), (Trempe::Honneur, -4)],
            Genre::Naissance if acteur && self.personnes[p].enfants.len() == 1 => vec![(Trempe::Compassion, 5), (Trempe::Courage, -3)],
            Genre::Succession if acteur => vec![(Trempe::Ambition, 7)],
            Genre::Revolte if acteur => vec![(Trempe::Courage, 7), (Trempe::Piete, -3)],
            Genre::Dette if dit(" efface la dette") => vec![(Trempe::Avidite, -5)],
            Genre::Dette if dit(" perd ses champs") => vec![(Trempe::Avidite, 8), (Trempe::Compassion, -4)],
            Genre::Projet if dit(" a tenu parole") && acteur => vec![(Trempe::Honneur, 9), (Trempe::Ambition, 4)],
            Genre::Projet if dit(" ne parle plus de") && acteur => vec![(Trempe::Ambition, -7), (Trempe::Honneur, -4)],
            Genre::Foi if dit(" revient de pèlerinage") && acteur => vec![(Trempe::Piete, 6), (Trempe::Avidite, -4)],
            Genre::Feu if dit(" des flammes") && acteur => vec![(Trempe::Courage, 9)],
            _ => vec![],
        }
    }

    /// Un trait bouge un peu, jamais très loin de ce qu'on était en naissant.
    fn tremper(&mut self, p: Pid, t: Trempe, n: i32, e: Eid) {
        if !self.vivant(p) || self.joue(p) || self.age(p) < 5 { return; }
        let avant = self.change(p, t).0;
        // Jeune, on plie ; passé quarante ans, on a pris son pli.
        let n = n * match self.age(p) { ..=20 => 3, 21..=40 => 2, _ => 1 } / 2;
        let n = (avant + n).clamp(-ECART, ECART) - avant;
        let x = self.personnes[p].traits.trempe(t);
        let n = (*x + n).clamp(0, 100) - *x;
        if n == 0 { return; }
        *x += n;
        self.personnes[p].epreuves.push((t, n, e));
        let apres = avant + n;
        if self.adulte(p) && apres.abs() >= TOURNANT && avant.abs() < TOURNANT { self.n_etre_plus_le_meme(p, t, apres > 0); }
    }

    /// Les autres le disent, souvent avant lui.
    fn n_etre_plus_le_meme(&mut self, p: Pid, t: Trempe, plus: bool) {
        let mut causes: Vec<Eid> = self.personnes[p].epreuves.iter().rev().filter(|x| x.0 == t && (x.1 > 0) == plus).map(|x| x.2).take(3).collect();
        causes.sort_unstable();
        causes.dedup();
        let l = self.personnes[p].lieu;
        let texte = self.dire(t.cle(plus), Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evt(Genre::Age, l, 8 + 4 * self.rang(p), format!("{} n'est plus {}", tp(p), if self.femme(p) { "la même" } else { "le même" }), texte, &[(Role::Acteur, p)], &causes);
        // Un conjoint n'a pas épousé cela.
        if let Some(c) = self.personnes[p].conjoint {
            let e = self.evts.len() - 1;
            let n = match (t, plus) { (Trempe::Compassion, _) | (Trempe::Honneur, _) => if plus { 18 } else { -22 }, (Trempe::Avidite, true) | (Trempe::Courage, false) | (Trempe::Ambition, false) => -14, _ => 0 };
            if n != 0 { self.retenir(c, p, n, e, if n > 0 { "quelqu'un de meilleur qu'au premier jour" } else { "quelqu'un qu'on ne reconnaît plus" }.into()); }
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Un adulte du commun, qui n'a encore rien vécu, et son village.
    fn quelqu_un() -> (Monde, Pid, Lid) {
        let mut w = creer(Config { graine: 6, annees: 60, population: 500 });
        w.avancer(1);
        let p = w.vivants.iter().copied().find(|&p| w.disponible(p) && w.personnes[p].maison.is_none() && (20..30).contains(&w.age(p)) && w.personnes[p].epreuves.is_empty()).unwrap();
        let l = w.personnes[p].lieu;
        (w, p, l)
    }

    #[test]
    fn tuer_change_un_homme_et_cela_se_dit() {
        let (mut w, p, l) = quelqu_un();
        w.personnes[p].traits.compassion = 45;
        let avant = w.personnes[p].traits;
        let v = w.vivants.iter().copied().find(|&v| v != p && w.adulte(v) && w.proche(p, v) == 0).unwrap();
        for _ in 0..4 {
            w.a_eprouver = w.evts.len();
            w.evt(Genre::Meurtre, l, 30, "Un essai".into(), String::new(), &[(Role::Acteur, p), (Role::Victime, v)], &[]);
            w.vie_des_caracteres();
        }
        let (n, e) = w.change(p, Trempe::Compassion);
        assert!((-ECART..=-TOURNANT).contains(&n), "{n}");
        assert_eq!(w.evts[e.unwrap()].genre, Genre::Meurtre);
        let dit: Vec<&Evenement> = w.evts.iter().filter(|e| e.titre.contains(" n'est plus l") && e.acteurs.contains(&(Role::Acteur, p))).collect();
        assert!(!dit.is_empty() && dit.iter().all(|e| e.causes.iter().all(|&c| w.evts[c].genre == Genre::Meurtre) && !e.causes.is_empty()));
        // Ses enfants tiendront de ce qu'il était, pas de ce qu'il est devenu.
        assert_eq!((w.inne(p).compassion, w.inne(p).honneur), (avant.compassion, avant.honneur));
    }

    #[test]
    fn un_meme_deuil_ne_fait_pas_le_meme_homme() {
        let (mut w, p, _) = quelqu_un();
        let v = w.vivants.iter().copied().find(|&v| w.adulte(v) && w.age(v) < 50 && v != p && w.proche(p, v) == 0).unwrap();
        let mut suites = vec![];
        for (piete, courage) in [(80, 50), (20, 50), (45, 80), (45, 30)] {
            (w.personnes[p].traits.piete, w.personnes[p].traits.courage) = (piete, courage);
            suites.push(w.deuil(p, v));
        }
        assert_eq!(suites, [(Trempe::Piete, 8), (Trempe::Piete, -8), (Trempe::Compassion, -8), (Trempe::Ambition, -8)]);
    }

    #[test]
    fn le_joueur_reste_celui_qu_il_decide_d_etre() {
        let (mut w, p, l) = quelqu_un();
        w.joueur = Some(p);
        let e = w.evt(Genre::Meurtre, l, 30, "Un essai".into(), String::new(), &[(Role::Acteur, p)], &[]);
        w.tremper(p, Trempe::Honneur, -9, e);
        assert!(w.personnes[p].epreuves.is_empty());
    }
}
