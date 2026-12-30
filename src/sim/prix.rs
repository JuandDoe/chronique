//! Ce que valent un champ, une lame, une mule : ce que deux personnes d'ici ont accepté la dernière fois.
//!
//! Repères : `prix()` se lit, `marchander()` fait bouger. Une famine fait passer les champs à ceux qui avaient gardé du grain (`vendre_pour_du_pain()`). Les denrées ont leurs cours à elles, dans `src/sim/commerce.rs`.

use super::*;

impl Bien {
    /// Ce qu'on en demandait avant que quiconque ait marchandé.
    fn de_depart(self) -> i64 { match self { Bien::Champ => 30, Bien::Lame => 25, Bien::Mule => 30 } }
}

impl Monde {
    pub fn prix(&self, l: Lid, b: Bien) -> i64 { (self.cours_du_bien(l, b) + 50) / 100 }
    /// Le même, en centièmes de pièce : à la pièce près, un petit prix ne saurait que descendre.
    fn cours_du_bien(&self, l: Lid, b: Bien) -> i64 { self.prix.get(&(l, b)).copied().unwrap_or(b.de_depart() * 100) }
    fn coter(&mut self, l: Lid, b: Bien, n: i64) { self.prix.insert((l, b), n.clamp(b.de_depart() * 25, b.de_depart() * 500)); }
    /// On s'est entendu sur ce prix-là : le suivant partira de là.
    pub(crate) fn retenir_le_prix(&mut self, l: Lid, b: Bien, n: i64) { self.coter(l, b, n * 100); }

    /// p veut `b`. Celui qui vend demande un peu plus que la dernière fois, p offre ce que son envie et sa bourse lui disent. Le prix, s'ils s'entendent.
    pub(super) fn marchander(&mut self, l: Lid, b: Bien, p: Pid, vendeur: Bourse) -> Option<i64> {
        let dernier = self.cours_du_bien(l, b);
        // Un vendeur à sec ne fait pas le difficile.
        let demande = dernier * if self.solde(vendeur) < 10 { 85 } else { 106 } / 100;
        let offre = (dernier * (88 + self.alea.i32(0, 34) as i64) / 100).min(self.personnes[p].or() * 75);
        if offre < demande { self.coter(l, b, dernier * 97 / 100); return None; }
        let cours = (offre + demande) / 2;
        let n = (cours + 50) / 100;
        self.payer(Bourse::Personne(p), vendeur, n);
        self.coter(l, b, cours);
        Some(n)
    }

    /// L'année de la faim, on mange son champ. Quelqu'un avait de quoi l'acheter.
    pub(super) fn vendre_pour_du_pain(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("vendre_pour_du_pain", l as u64);
            let Some(faim) = self.famine_ici(l) else { continue };
            if self.lieux[l].hameau.is_some() || !self.alea.pct(20) { continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].terres > 0 && self.personnes[p].or() < 5).collect();
            let Some(p) = self.tirer(&v) else { continue };
            let n = (self.prix(l, Bien::Champ) * 55 / 100).max(4);
            let q = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.personnes[q].maison.is_none() && self.proche(p, q) < 2 && self.personnes[q].or() >= n + 6).max_by_key(|&q| (self.personnes[q].or() + self.personnes[q].traits.avidite as i64 / 4, q));
            let Some(q) = q else { continue };
            self.payer(Bourse::Personne(q), Bourse::Personne(p), n);
            self.personnes[p].terres -= 1;
            self.personnes[q].terres += 1;
            self.retenir_le_prix(l, Bien::Champ, n);
            let t = self.dire("champ_pour_du_pain", Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("n", n.to_string())] });
            let e = self.evt(Genre::Matiere, l, 16, format!("{} vend son champ à {}", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &[faim]);
            self.attester(l, Disputable::Champ, q, Some(p), e);
            self.retenir(p, q, -26, e, "un champ payé le prix d'un sac de grain".into());
        }
    }
}
