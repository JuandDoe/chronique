//! À qui sont les dés. Chacun tire avec ce qu'il est, jamais avec son rang dans une liste : c'est ce qui permet d'effacer un jour, et de voir le changement gagner le monde de proche en proche.
//!
//! Repères : `etoile()`, `trait_de()` et `genie_de()` pour quelqu'un dont on n'a que le numéro ; `cle_lieu()`, `cle_fief()` et `cle_evt()` disent ce qui ne bouge pas chez un lieu, une terre, un événement ; `au_sort()` et `tirer()` choisissent sans jeter un seul dé sur toute une liste. Un numéro (`Aid`, `Eid`, `Fid`, un lieu) ne va donc jamais dans `Cle::pour()`.

use super::ames::{caractere, genie, Aid, Etoile, Trait};
use super::des::{brasser, Des};
use super::evts::Eid;
use super::fiefs::Fid;
use super::Terre;

/// Choisit dans une liste. Chacun lance son dé, et le plus haut gagne : un de plus à l'autre bout du monde n'y change presque jamais rien. Un seul dé jeté sur la liste tomberait ailleurs dès qu'elle s'allonge.
pub(super) fn tirer<T: Copy>(v: &[T], d: &mut Des, cle: impl Fn(T) -> u64) -> Option<T> {
    let sel = d.brut();
    v.iter().copied().max_by_key(|&x| brasser(sel ^ brasser(cle(x))))
}

impl Terre {
    /// L'étoile de n'importe qui, mort ou vif.
    pub fn etoile(&self, p: Aid) -> Etoile { self.registre.proche(p).copied().or_else(|| self.registre.vie(p)).unwrap_or_default().etoile }
    pub fn trait_de(&self, p: Aid, quoi: Trait) -> i32 { caractere(self.etoile(p), quoi) }
    pub fn genie_de(&self, p: Aid) -> i32 { genie(self.etoile(p)) }

    /// Un lieu, c'est l'endroit où il est.
    pub fn cle_lieu(&self, l: usize) -> u64 { self.lieux.get(l).map_or(u32::MAX, |x| x.case) as u64 }
    /// Une terre : son siège, et le mois où on l'a faite.
    pub fn cle_fief(&self, f: Fid) -> u64 { (self.fiefs[f].fonde as u64) << 32 | self.cle_lieu(self.fiefs[f].siege as usize) }
    /// Un événement : quoi, quand, et où.
    pub fn cle_evt(&self, e: Eid) -> u64 {
        let Some(x) = self.evts.get(e as usize) else { return 0 };
        brasser(brasser((x.date as u64) << 40 | (x.genre as u64) << 32 | self.cle_lieu(x.lieu as usize)) ^ self.cle_lieu(x.autre as usize))
    }
    pub(super) fn au_sort(&self, v: &[usize], d: &mut Des) -> Option<usize> { tirer(v, d, |l| self.cle_lieu(l)) }
}

#[cfg(test)]
mod essais {
    use crate::grand::ames::an;
    use crate::grand::{evts::Genre, Interdit, Taille, Terre};
    use std::collections::BTreeMap;

    /// Le changement marche. Tant que les numéros décidaient des dés, un meurtre de moins refaisait tout le royaume en deux ans.
    /// On regarde l'an qui suit le meurtre effacé, l'âge de l'écart, pas une fin du monde choisie d'avance : au bout de vingt-cinq
    /// ans la même étincelle peut avoir gagné tout le royaume, et c'est la chaîne des causes qui l'a portée.
    #[test]
    fn un_meurtre_de_moins_ne_change_d_abord_que_les_environs() {
        let monde = |sans: Vec<Interdit>, jusqu_a: i32| { let mut t = Terre::creer(1, Taille::Royaume, None).unwrap(); t.interdits = sans; while t.an() < jusqu_a { t.passer_un_an(); } t };
        let t = monde(vec![], 330);
        let e = (0..t.evts.len() as u32).rfind(|&e| { let x = &t.evts[e as usize]; x.genre == Genre::Querelle && t.peut_s_effacer(e) && t.date - x.date > 30 }).unwrap();
        let apres = an(t.evts[e as usize].date) + 1;
        let t = monde(vec![], apres);
        let w = monde(vec![t.sans(e)], apres);
        let ici = |t: &Terre| -> BTreeMap<u32, Vec<u32>> { t.lieux.iter().map(|l| (l.case, l.ames.iter().map(|a| a.etoile.0).collect())).collect() };
        let (a, b) = (ici(&t), ici(&w));
        let autres = a.iter().filter(|(k, v)| b.get(k) != Some(v)).count();
        assert!((1..a.len() / 8).contains(&autres), "{autres} lieux sur {} ont changé l'an {apres}, un an après le meurtre", a.len());
    }
}
