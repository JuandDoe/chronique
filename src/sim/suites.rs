//! Ce qui vient de quelqu'un : les suites de ses actes, et ce qu'aurait été le même monde sans lui.
//! La même graine donne le même monde : il suffit de le revivre sans le joueur, et de comparer.

use super::*;

/// Ce qui sépare deux mondes partis du même jour. Les personnes citées vivaient déjà ce jour-là.
#[derive(Clone, Debug, Default)]
pub struct Ecarts {
    /// Morts ici, vivants là-bas, et si cette mort descend d'un acte du joueur.
    pub perdus: Vec<(Pid, bool)>,
    /// Vivants ici, morts là-bas : quand et de quoi.
    pub sauves: Vec<(Pid, Date, String)>,
    /// Qui règne ici, qui règne là-bas : la maison, et son nom.
    pub trones: (Mid, Mid),
    /// Les maisons d'alors qui n'existent plus que d'un côté : ici, puis là-bas.
    pub maisons: (Vec<Mid>, Vec<Mid>),
    /// À qui appartient chaque village, quand ce n'est pas la même maison : le lieu, ici, là-bas.
    pub terres: Vec<(Lid, Mid, Mid)>,
    /// Mariés ici, et à quelqu'un d'autre là-bas.
    pub unions: Vec<(Pid, Pid, Pid)>,
    /// Les suites de nos actes, sur tout ce qui est arrivé depuis.
    pub suites: (usize, usize),
    /// Les morts des deux côtés, depuis ce jour.
    pub morts: (usize, usize),
}

impl Monde {
    /// Tout ce qui descend des actes de ces gens depuis `debut`, d'une cause à l'autre.
    pub fn suites_de(&self, gens: &[Pid], debut: Date) -> Vec<bool> {
        let mut v = vec![false; self.evts.len()];
        for (i, e) in self.evts.iter().enumerate() { v[i] = e.date >= debut && (e.acteurs.iter().any(|a| a.0 == Role::Acteur && gens.contains(&a.1)) || e.causes.iter().any(|&c| c < i && v[c])); }
        v
    }

    /// Ce monde-ci, et l'autre, qui n'a pas connu `nous`. Avant `depuis`, ils n'en faisaient qu'un ; `avant` personnes vivaient ou avaient vécu.
    pub fn comparer(&self, autre: &Monde, avant: usize, depuis: Date, nous: &[Pid]) -> Ecarts {
        let suites = self.suites_de(nous, depuis);
        let vivait = |w: &Monde, p: Pid| w.personnes[p].mort.is_none_or(|d| d >= depuis);
        let mut x = Ecarts { trones: (self.trone, autre.trone), suites: (suites.iter().filter(|&&s| s).count(), self.evts.iter().filter(|e| e.date >= depuis).count()), ..Default::default() };
        x.morts = (self.personnes.iter().filter(|q| q.mort.is_some_and(|d| d >= depuis)).count(), autre.personnes.iter().filter(|q| q.mort.is_some_and(|d| d >= depuis)).count());
        for p in (0..avant).filter(|p| !nous.contains(p) && vivait(self, *p)) {
            match (self.vivant(p), autre.vivant(p)) {
                (false, true) => x.perdus.push((p, self.personnes[p].evt_mort.is_some_and(|e| suites[e]))),
                (true, false) => x.sauves.push((p, autre.personnes[p].mort.unwrap_or(0), autre.personnes[p].cause_mort.clone())),
                _ => {}
            }
            let (a, b) = (self.personnes[p].unions.last(), autre.personnes[p].unions.last());
            if let (Some(&a), Some(&b)) = (a, b) { if a != b && a < avant && b < avant && p < a { x.unions.push((p, a, b)); } }
        }
        let n = self.maisons.len().min(autre.maisons.len());
        // Une maison fondée depuis n'est la même des deux côtés que si le même l'a fondée.
        let meme = |m: Mid| m < n && self.nom_maison(m) == autre.nom_maison(m);
        for m in (0..n).filter(|&m| meme(m)) { match (self.active(m), autre.active(m)) { (true, false) => x.maisons.0.push(m), (false, true) => x.maisons.1.push(m), _ => {} } }
        for l in 0..self.lieux.len().min(autre.lieux.len()) {
            if self.lieux[l].nom != autre.lieux[l].nom { continue; }
            let (a, b) = (self.lieux[l].proprietaire, autre.lieux[l].proprietaire);
            if a != b || !meme(a) { x.terres.push((l, a, b)); }
        }
        // Les plus connus d'abord.
        let poids = |p: Pid| (std::cmp::Reverse(self.personnes[p].maison.is_some() as i32 * 1000 + self.personnes[p].evts.len() as i32), p);
        x.perdus.sort_by_key(|k| (!k.1, poids(k.0)));
        x.sauves.sort_by_key(|k| poids(k.0));
        x.unions.sort_by_key(|k| poids(k.0));
        x
    }
}
