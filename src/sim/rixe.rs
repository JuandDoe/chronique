//! Ce que la chronique retient des coups échangés dans la bulle. Les coups eux-mêmes sont dans `bulle/combat.rs`.

use super::*;

impl Monde {
    /// a lève la main sur b.
    pub(crate) fn agresser(&mut self, a: Pid, b: Pid) -> Eid {
        let l = self.personnes[b].lieu;
        let causes: Vec<Eid> = self.pire_contre(a, b).map(|s| s.evt).into_iter().collect();
        let t = self.dire("rixe", Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Affront, l, 14 + self.rang(a).max(self.rang(b)) * 6, format!("{} frappe {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b)], &causes);
        self.retenir(b, a, -30, e, "des coups reçus devant tous".into());
        e
    }

    /// Ajoute ce qui a suivi au récit d'une rixe.
    pub(crate) fn completer_rixe(&mut self, e: Eid, cle: &'static str, a: Pid, b: Pid) {
        let t = self.dire(cle, Scene { a: Some(a), b: Some(b), ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
    }

    /// v meurt des coups de x. Meurtre, ou juste défense : la bulle le sait.
    pub(crate) fn tuer_en_rixe(&mut self, x: Pid, v: Pid, rixe: Eid, meurtre: bool, temoins: &[Pid]) {
        let (l, rang) = (self.personnes[v].lieu, self.rang(v));
        let t = self.dire(if meurtre { "rixe_meurtre" } else { "rixe_defense" }, Scene { a: Some(x), b: Some(v), l: Some(l), ..Default::default() });
        // On peut mourir des coups de quelqu'un qui est mort avant nous.
        let mut acteurs = vec![(if self.vivant(x) { Role::Acteur } else { Role::Evoque }, x), (Role::Victime, v)];
        acteurs.extend(temoins.iter().map(|&q| (Role::Temoin, q)));
        let (genre, poids, titre) = if meurtre { (Genre::Meurtre, 38 + rang * 11, format!("Meurtre {}", dp(v))) } else { (Genre::Duel, 26 + rang * 9, format!("{} meurt en attaquant {}", tp(v), tp(x))) };
        let e = self.evt(genre, l, poids, titre, t, &acteurs, &[rixe]);
        let deuil: Vec<Pid> = self.parente(v).into_iter().filter(|&q| q != x && self.adulte(q) && self.proche(q, v) >= 2).collect();
        let ami = self.ami_de(v, |q| q != x);
        if meurtre {
            let c = self.rumeur(Sujet::Meurtre { tueur: x, victime: v }, true, e, None, if temoins.is_empty() { "personne n'a rien vu" } else { "tout s'est passé devant témoins" }.into());
            self.apprendre(x, c, None);
            for &q in temoins { self.apprendre(q, c, None); }
            if !temoins.is_empty() { self.reputer(x, Renom::Cruel, 50, e); }
        } else {
            for &q in &deuil { self.retenir(q, x, if self.proche(q, v) == 3 { -50 } else { -30 }, e, format!("la mort {}", dp(v))); }
        }
        let cause = self.accorder(v, if meurtre { "battu à mort" } else { "tué dans une rixe" });
        self.mourir(v, cause, e);
        if meurtre && temoins.is_empty() {
            if let Some(k) = deuil.iter().copied().max_by_key(|&q| (self.proche(q, v), q)).or(ami).filter(|&k| !self.joue(k)) { self.soupconner(k, v, x, e); }
        }
    }

    /// a panse b, qui perdait son sang.
    pub(crate) fn secourir(&mut self, a: Pid, b: Pid, rixe: Option<Eid>) {
        let l = self.personnes[b].lieu;
        let t = self.dire("secours", Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = rixe.into_iter().collect();
        let e = self.evt(Genre::Reconciliation, l, 12 + self.rang(b) * 5, format!("{} secourt {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Victime, b)], &causes);
        self.retenir(b, a, 45, e, "une vie sauvée".into());
    }
}
