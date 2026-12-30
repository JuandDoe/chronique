//! L'or : les mines en font, les bourses se le passent, et il ne s'en perd pas une pièce.
//!
//! Repères : `payer()` est le seul chemin d'une bourse à l'autre ; `frapper()` le seul qui en crée, et il compte. `or_en_tout()` doit toujours valoir ce qu'on a frappé : une loi le vérifie.

use super::Terre;

/// Où l'or se trouve.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Bourse {
    Lieu(u16),
    Fief(u16),
    /// Une troupe de soldats qui se louent.
    Troupe(u16),
    /// Sous une bête, dans une montagne.
    Tresor,
    /// Au fond de l'eau, sous une ville brûlée, dans un champ : quelqu'un le retrouvera peut-être.
    Perdu,
}

impl Terre {
    pub(super) fn bourse(&mut self, b: Bourse) -> &mut i64 {
        match b { Bourse::Lieu(k) => &mut self.lieux[k as usize].or, Bourse::Fief(f) => &mut self.fiefs[f as usize].or, Bourse::Troupe(t) => &mut self.troupes[t as usize].or, Bourse::Tresor => &mut self.or_du_dragon, Bourse::Perdu => &mut self.or_perdu }
    }
    /// Fait passer de l'or d'une bourse à l'autre. On ne donne jamais ce qu'on n'a pas : rend ce qui est vraiment passé.
    pub fn payer(&mut self, de: Bourse, a: Bourse, combien: i64) -> i64 {
        // Une terre qui n'existe plus n'a plus de coffre : ce qu'on lui devait reste où il est.
        if let Bourse::Fief(f) = a { if !self.fiefs[f as usize].vit() { return 0; } }
        let n = combien.clamp(0, (*self.bourse(de)).max(0));
        *self.bourse(de) -= n;
        *self.bourse(a) += n;
        n
    }
    /// Une mine donne de l'or neuf.
    pub(super) fn frapper(&mut self, l: usize, combien: i64) { self.lieux[l].or += combien; self.or_frappe += combien; }
    /// Chaque année, un peu d'or s'en va : des pièces rognées, et des pots que leur maître n'est pas revenu déterrer.
    pub(super) fn user_l_or(&mut self) {
        let an = self.date as i64 / 12;
        for k in 0..self.lieux.len() { let n = (self.lieux[k].or + (an * 7 + k as i64) % 300) / 300; self.payer(Bourse::Lieu(k as u16), Bourse::Perdu, n); }
        for f in 0..self.fiefs.len() { let n = (self.fiefs[f].or + (an * 7 + f as i64) % 300) / 300; self.payer(Bourse::Fief(f as u16), Bourse::Perdu, n); }
    }
    pub fn or_en_tout(&self) -> i64 { self.lieux.iter().map(|l| l.or).sum::<i64>() + self.fiefs.iter().map(|f| f.or).sum::<i64>() + self.troupes.iter().map(|t| t.or).sum::<i64>() + self.or_du_dragon + self.or_perdu }
}
