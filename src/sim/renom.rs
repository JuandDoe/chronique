//! La réputation : ce que tout le monde sait de quelqu'un. Elle vient d'actes publics et ne s'use pas ;
//! seuls des actes contraires la défont. Elle pèse sur `opinion()`, donc sur presque toutes les décisions.

use super::*;

/// À partir de ce total, les actes deviennent un surnom. Il se perd en dessous de `PERDU`.
const GAGNE: i32 = 100;
const PERDU: i32 = 50;

impl Monde {
    pub(super) fn total(&self, p: Pid, r: Renom) -> i32 {
        self.personnes[p].actes.iter().map(|a| if a.0 == r { a.1 } else if r.contraires().contains(&a.0) { -a.1 } else { 0 }).sum()
    }

    /// Un acte public compte. À force, il donne un nom.
    pub(crate) fn reputer(&mut self, p: Pid, r: Renom, points: i32, acte: Eid) {
        // Sous un faux nom, la gloire et la honte sont pour le faux nom.
        if !self.vivant(p) || !self.adulte(p) || self.masque_de(p).is_some() { return; }
        self.personnes[p].actes.push((r, points, acte));
        let ancien = self.personnes[p].renom;
        if ancien.is_some_and(|x| self.total(p, x) >= PERDU && (x == r || self.total(p, r) < GAGNE + 40)) { return; }
        self.personnes[p].renom = None;
        if self.total(p, r) < GAGNE { return; }
        self.personnes[p].renom = Some(r);
        if ancien == Some(r) { return; }
        let causes: Vec<Eid> = self.personnes[p].actes.iter().rev().filter(|a| a.0 == r).map(|a| a.2).take(3).collect();
        let nom = r.surnom(self.femme(p));
        let cle = match r { Renom::Juste => "renom_juste", Renom::Parjure => "renom_parjure", Renom::Brave => "renom_brave", Renom::Lache => "renom_lache", Renom::Cruel => "renom_cruel" };
        let mut t = self.dire(cle, Scene { a: Some(p), mots: &[("nom", nom.into())], ..Default::default() });
        if let Some(x) = ancien { t.push_str(&format!(" On disait autrefois : {}.", x.surnom(self.femme(p)))); }
        let l = self.personnes[p].lieu;
        self.evt(Genre::Renom, l, 22 + self.rang(p) * 5, format!("{}, dit{} {nom}", tp(p), self.e(p)), t, &[(Role::Evoque, p)], &causes);
    }
}
