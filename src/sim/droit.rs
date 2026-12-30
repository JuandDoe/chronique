//! Un droit n'existe que si quelqu'un s'en souvient : un champ, une dette tiennent à trois voisins qui ont vu, ou à une feuille dans un coffre. Quand le dernier témoin meurt, quelqu'un essaie.
//!
//! Repères : `attester()` note qui a vu, `temoins()` ceux qui vivent encore ; `montrer_la_borne()` fait un témoin d'un enfant, `disputer()` ouvre le procès, `ce_qu_on_dit()` ce que le juge entend, `appliquer()` ce que la sentence change ; `bruler_le_coffre()` les révoltes. On ne garde de témoins que pour ce qui peut se disputer. Aussi : `src/sim/seigneurie.rs`.

use super::*;

/// Au-delà, plus personne ne pense à disputer un champ que rien n'a troublé.
const OUBLI: i32 = 70 * 12;

impl Disputable {
    pub(super) fn dit(self) -> &'static str { match self { Disputable::Champ => "un champ", Disputable::Dette(_) => "une dette que plus personne n'a vue" } }
}

impl Monde {
    /// `qui` tient quelque chose que `contre` pourrait vouloir. Trois ou quatre voisins étaient là ; un prêtre l'a peut-être écrit.
    pub(super) fn attester(&mut self, l: Lid, quoi: Disputable, qui: Pid, contre: Option<Pid>, evt: Eid) {
        if self.joue(qui) || contre.is_some_and(|c| self.joue(c)) || self.personnes[qui].maison.is_some() || self.lieux[l].hameau.is_some() || !self.vivant(qui) { return; }
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&x| x != qui && Some(x) != contre && self.adulte(x) && !self.joue(x) && self.personnes[x].maison.is_none() && self.proche(qui, x) < 3).collect();
        let mut temoins = vec![];
        for _ in 0..4 { temoins.extend(self.tirer(&v)); }
        temoins.sort_unstable();
        temoins.dedup();
        let pretre = self.par_lieu[l].iter().copied().find(|&x| x != qui && self.personnes[x].metier == Metier::Pretre && self.disponible(x));
        let ecrit = pretre.is_some_and(|x| self.personnes[qui].or() >= 12 && self.alea.pct(20) && self.payer(Bourse::Personne(qui), Bourse::Personne(x), 2) > 0);
        if quoi == Disputable::Champ { self.droits.retain(|d| d.qui != qui || d.quoi != Disputable::Champ); }
        self.droits.push(Droit { lieu: l, quoi, qui, contre, evt, temoins, ecrit, dernier: None });
    }

    /// Ceux qui ont vu, et qui sont encore là pour le dire.
    pub(crate) fn temoins(&self, d: &Droit) -> Vec<Pid> { d.temoins.iter().copied().filter(|&p| self.vivant(p) && self.captif(p).is_none()).collect() }

    pub(super) fn vie_des_droits(&mut self) {
        let date = self.date;
        let mut v = std::mem::take(&mut self.droits);
        v.retain(|d| self.vivant(d.qui) && date - self.evts[d.evt].date < OUBLI && self.personnes[d.qui].maison.is_none() && self.personnes[d.qui].lieu == d.lieu && (d.quoi != Disputable::Champ || self.personnes[d.qui].terres > 0));
        for d in &mut v {
            let mort = d.temoins.iter().filter(|&&p| !self.vivant(p)).filter_map(|&p| self.personnes[p].evt_mort).max();
            d.dernier = d.dernier.max(mort);
            d.temoins.retain(|&p| self.vivant(p));
        }
        self.droits = v;
        for evt in self.droits.iter().map(|d| d.evt).collect::<Vec<_>>() {
            self.des_sur("vie_des_droits", evt);
            let Some(d) = self.droits.iter().find(|d| d.evt == evt).cloned() else { continue };
            if d.ecrit { continue; }
            let ages: Vec<i32> = d.temoins.iter().map(|&p| self.age(p)).collect();
            if matches!(d.quoi, Disputable::Dette(_)) { if self.alea.pct(25) { self.disputer(&d); } continue; }
            if ages.len() > 2 { continue; }
            // Le joueur juge plus souvent : dans son village, on n'attend pas que le dernier soit mort.
            let chez_lui = self.lieux[d.lieu].fief().is_some_and(|t| self.joue(t.maitre));
            if !ages.is_empty() && ages.iter().all(|&a| a > 52) && self.alea.pct(4) { self.montrer_la_borne(&d); }
            else if (ages.len() <= 1 || chez_lui) && self.alea.pct(if chez_lui { 12 } else { 5 }) { self.disputer(&d); }
        }
    }

    /// Le vieux témoin emmène un enfant voir la borne. Un gâteau, pour qu'il s'en souvienne dans cinquante ans.
    fn montrer_la_borne(&mut self, d: &Droit) {
        let vieux = d.temoins[0];
        let v: Vec<Pid> = self.par_lieu[d.lieu].iter().copied().filter(|&c| (7..14).contains(&self.age(c)) && self.personnes[c].maison.is_none() && !self.joue(c)).collect();
        let Some(c) = self.tirer(&v) else { return };
        let t = self.dire("borne_montree", Scene { a: Some(vieux), b: Some(c), l: Some(d.lieu), mots: &[("dq", dp(d.qui))] });
        self.evt(Genre::Proces, d.lieu, 9, format!("{} montre la borne à {}", tp(vieux), tp(c)), t, &[(Role::Acteur, vieux), (Role::Evoque, c), (Role::Evoque, d.qui)], &[d.evt]);
        if let Some(x) = self.droits.iter_mut().find(|x| x.evt == d.evt) { x.temoins.push(c); }
    }

    /// Celui qui a perdu quelque chose ce jour-là, son enfant, ou un voisin qui a remarqué que plus personne ne savait.
    fn disputer(&mut self, d: &Droit) {
        let (l, qui) = (d.lieu, d.qui);
        if self.litiges.iter().any(|x| x.lieu == l || x.sur == Some(d.evt)) || !self.disponible(qui) { return; }
        let ici = |w: &Monde, p: Pid| p != qui && w.disponible(p) && !w.joue(p) && w.personnes[p].lieu == l && w.personnes[p].maison.is_none() && !d.temoins.contains(&p);
        let lignee: Vec<Pid> = d.contre.into_iter().flat_map(|c| std::iter::once(c).chain(self.personnes[c].enfants.iter().copied())).filter(|&p| ici(self, p) && self.proche(p, qui) < 3).collect();
        let avide = || self.par_lieu[l].iter().copied().filter(|&p| ici(self, p) && self.proche(p, qui) < 2 && self.personnes[p].traits.avidite > 58 && self.personnes[p].traits.honneur < 50 && self.opinion(p, qui) < 5).min_by_key(|&p| (self.opinion(p, qui), p));
        let Some(p) = lignee.first().copied().or_else(avide) else { return };
        // Une ancienne dispute se plaide une fois par génération.
        if d.contre == Some(p) && !d.temoins.is_empty() && self.personnes[p].traits.honneur > 60 { return; }
        // L'un réclame, ou bien il laboure sans rien dire, et c'est l'autre qui vient se plaindre.
        let laboure = self.personnes[p].traits.courage > 50;
        let (a, b) = if laboure { (qui, p) } else { (p, qui) };
        let causes: Vec<Eid> = [Some(d.evt), d.dernier].into_iter().flatten().collect();
        let t = self.dire(match d.quoi { Disputable::Dette(_) => "droit_dette", _ if laboure => "droit_laboure", _ => "droit_reclame" }, Scene { a: Some(p), b: Some(qui), l: Some(l), ..Default::default() });
        let mots = self.dire(if d.temoins.is_empty() { "droit_oublie" } else { "droit_un_vieux" }, Scene { a: d.temoins.first().copied(), l: Some(l), ..Default::default() });
        let juge = self.lieux[l].fief().map(|t| t.maitre);
        let mut ac = vec![(Role::Acteur, p), (if laboure { Role::Victime } else { Role::Evoque }, qui)];
        ac.extend(juge.map(|j| (Role::Evoque, j)));
        let evt = self.evt(Genre::Proces, l, 15, format!("{} et {} se disputent {}", tp(a), tp(b), if d.quoi == Disputable::Champ { "un champ" } else { "une dette" }), format!("{t} {mots}"), &ac, &causes);
        self.retenir(qui, p, -30, evt, match d.quoi { Disputable::Champ => "mon champ, qu'il disait sien", _ => "une dette niée" }.into());
        self.acheter_un_oubli(d, p, evt);
        self.litiges.push(Litige { lieu: l, entre: (a, b), quoi: d.quoi.dit(), droit: a == qui, evt, depuis: self.date, sur: Some(d.evt) });
        if juge.is_none() { self.demander_a_l_ancien(l); }
    }

    /// Un témoin gêne : on lui paie un oubli.
    fn acheter_un_oubli(&mut self, d: &Droit, p: Pid, proces: Eid) {
        let Some(&x) = d.temoins.iter().find(|&&x| self.personnes[x].traits.avidite > self.personnes[x].traits.honneur && self.proche(x, d.qui) == 0) else { return };
        if self.personnes[p].or() < 8 || !self.alea.pct(50) { return; }
        self.payer(Bourse::Personne(p), Bourse::Personne(x), 5);
        let t = self.dire("oubli_paye", Scene { a: Some(x), b: Some(p), l: Some(d.lieu), ..Default::default() });
        let e = self.evt(Genre::Proces, d.lieu, 16, format!("{} ne se souvient plus", tp(x)), t, &[(Role::Acteur, x), (Role::Acteur, p), (Role::Victime, d.qui)], &[proces]);
        self.retenir(d.qui, x, -40, e, "une mémoire vendue cinq pièces".into());
        self.reputer(x, Renom::Parjure, 14, e);
        if let Some(k) = self.droits.iter_mut().find(|k| k.evt == d.evt) { k.temoins.retain(|&y| y != x); }
    }

    /// Pas de seigneur ici : on va voir le plus vieux du village.
    fn demander_a_l_ancien(&mut self, l: Lid) {
        let Some(x) = self.litiges.iter().find(|x| x.lieu == l).copied() else { return };
        let (a, b) = x.entre;
        let vieux = self.par_lieu[l].iter().copied().filter(|&p| p != a && p != b && self.disponible(p) && !self.joue(p) && self.personnes[p].maison.is_none()).max_by_key(|&p| (self.age(p), p));
        match vieux { Some(j) => { let pour = self.entendre(&x, j); self.trancher(l, j, pour, 0); } None => self.litiges.retain(|k| k.evt != x.evt) }
    }

    /// Ce que le juge j retient : les témoins s'il y en a, sinon celui qu'il croit volontiers.
    pub(super) fn entendre(&mut self, x: &Litige, j: Pid) -> Option<bool> {
        let (a, b) = x.entre;
        let dit = self.ce_qu_on_dit(x);
        // Un témoin convainc. Le juge était parfois là lui-même.
        if let Some(vrai) = dit { if self.alea.pct(90) { return Some(vrai); } }
        if self.alea.pct(12) { return None; }
        let penche = self.opinion(j, a) + self.personnes[a].traits.honneur / 4 - self.opinion(j, b) - self.personnes[b].traits.honneur / 4 + self.alea.i32(-15, 15);
        Some(penche >= 0)
    }

    /// Ce que disent ceux qui ont vu, ou la feuille. Rien, si tout le monde est mort.
    pub(crate) fn ce_qu_on_dit(&self, x: &Litige) -> Option<bool> {
        let d = self.droits.iter().find(|d| Some(d.evt) == x.sur)?;
        (d.ecrit || !self.temoins(d).is_empty()).then_some(x.entre.0 == d.qui)
    }

    /// La sentence est rendue : ce qu'on a dit devant tout le monde devient ce qui est vrai.
    pub(super) fn appliquer(&mut self, x: &Litige, pour: Option<bool>, e: Eid) {
        let Some(k) = self.droits.iter().position(|d| Some(d.evt) == x.sur) else { return };
        let d = self.droits.remove(k);
        let (a, b) = x.entre;
        let autre = if a == d.qui { b } else { a };
        let gagne = pour.map(|p| if p { a } else { b });
        match d.quoi {
            Disputable::Dette(n) => { if gagne != Some(autre) { let n = n.min(self.personnes[autre].or()); self.payer(Bourse::Personne(autre), Bourse::Personne(d.qui), if gagne.is_none() { n / 2 } else { n }); } }
            Disputable::Champ => {
                let tient = if gagne == Some(autre) { autre } else { d.qui };
                if tient == autre && self.personnes[d.qui].terres > 0 { self.personnes[d.qui].terres -= 1; self.personnes[autre].terres += 1; }
                self.attester(x.lieu, Disputable::Champ, tient, Some(if tient == autre { d.qui } else { autre }), e);
            }
        }
    }

    /// La colère passe d'abord par le coffre. Ce qui était écrit redevient ce dont on se souvient.
    pub(super) fn bruler_le_coffre(&mut self, l: Lid, q: Pid, cause: Eid) {
        let ecrits = self.droits.iter().filter(|d| d.lieu == l && d.ecrit).count();
        if ecrits == 0 && !self.alea.pct(35) { return; }
        let t = self.dire("coffre_brule", Scene { a: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Revolte, l, 28, format!("On brûle les parchemins {}", al(l)), t, &[(Role::Acteur, q)], &[cause]);
        let m = self.lieux[l].proprietaire;
        self.lier_maison(e, m);
        for d in self.droits.iter_mut().filter(|d| d.lieu == l && d.ecrit) { d.ecrit = false; d.dernier = Some(e); }
        // Ce que le village doit n'est plus écrit nulle part.
        self.lieux[l].colere = (self.lieux[l].colere - 15).max(0);
    }
}
