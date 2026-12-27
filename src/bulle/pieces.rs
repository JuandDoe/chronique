//! L'intérieur des bâtiments : une porte, des meubles, et au manoir une cage. Le même bâtiment est toujours meublé pareil.

use super::plan::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Meuble { Table, Banc, Lit, Coffre, Comptoir, Tonneau, Foyer, Enclume, Etabli, Autel, Trone, Tombe,
    /// La veine dans la roche, et le bois qui tient le plafond.
    Filon, Etai }

impl Meuble { fn solide(self) -> bool { !matches!(self, Meuble::Banc | Meuble::Lit) } }

/// Ce qu'il y a derrière une porte.
#[derive(Clone, Debug, Default)]
pub struct Piece {
    /// La case de la porte, dans le mur.
    pub seuil: Case,
    /// Vers le fond, depuis la porte.
    pub vers: (i32, i32),
    /// Là où l'on se tient pour parler affaires.
    pub service: Case,
    pub meubles: Vec<(Case, Meuble)>,
    pub coffre: Option<Case>,
    pub lits: Vec<Case>,
    /// Là où l'on peut se tenir sans gêner.
    pub places: Vec<Case>,
    pub cellule: Option<Cellule>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cellule { pub fond: Case, pub grille: Case }

impl Plan {
    /// Creuse et meuble un bâtiment aux murs pleins. Rien pour une tente.
    pub(super) fn amenager(&mut self, k: usize) {
        let (usage, z, porte) = { let b = &self.batiments[k]; (b.usage, b.zone, b.porte) };
        let (w, h) = (z.l - 2, z.h - 2);
        if matches!(usage, Usage::Camp | Usage::Foire) || w < 3 || h < 3 { return; }
        let seuil = (porte.0.clamp(z.x, z.x + z.l - 1), porte.1.clamp(z.y, z.y + z.h - 1));
        let (dx, dy) = (seuil.0 - porte.0, seuil.1 - porte.1);
        let (x0, y0) = (z.x + 1, z.y + 1);
        // u le long du mur de la porte, v vers le fond.
        let (large, fond) = if dx == 0 { (w, h) } else { (h, w) };
        let loc = |u: i32, v: i32| match (dx, dy) { (0, 1) => (x0 + u, y0 + v), (0, _) => (x0 + u, y0 + h - 1 - v), (1, _) => (x0 + v, y0 + u), _ => (x0 + w - 1 - v, y0 + u) };
        for v in 0..fond { for u in 0..large { self.poser(loc(u, v), Sol::Plancher); } }
        self.poser(seuil, Sol::Porte);
        for v in 0..z.h { for u in 0..z.l { self.marquer((z.x + u, z.y + v), k); } }
        let entree = (seuil.0 + dx, seuil.1 + dy);
        let eu = if dx == 0 { entree.0 - x0 } else { entree.1 - y0 };
        let (mu, loin) = (large / 2, if eu > large / 2 { 0 } else { large - 1 });
        let mut p = Piece { seuil, vers: (dx, dy), service: loc(mu, fond / 2), ..Piece::default() };
        if usage == Usage::Manoir {
            // La cage, dans un coin du fond.
            for v in fond - 4..fond { self.poser(loc(4, v), Sol::Grille); }
            for u in 0..4 { self.poser(loc(u, fond - 4), Sol::Grille); }
            p.cellule = Some(Cellule { fond: loc(1, fond - 2), grille: loc(3, fond - 4) });
        }
        use Meuble::*;
        let mut v: Vec<(i32, i32, Meuble)> = vec![];
        match usage {
            Usage::Logis => {
                for u in [0, large - 1, mu] { if u != mu || large >= 5 { v.push((u, fond - 1, Lit)); } }
                v.extend([(loin, 0, Coffre), (large - 1 - loin, 1, Foyer)]);
                if fond >= 4 { v.push((mu, fond / 2 - 1, Table)); }
                p.service = loc(mu, fond / 2);
            }
            Usage::Taverne => {
                for u in 1..large - 1 { v.push((u, fond - 2, Comptoir)); }
                v.extend([(0, fond - 1, Tonneau), (1, fond - 1, Tonneau), (large - 2, fond - 1, Coffre), (loin, 0, Foyer)]);
                for b in (1..fond - 3).step_by(3) { for u in (1..large - 1).step_by(3) { v.push((u, b, Table)); v.push((u + 1, b, Banc)); } }
                p.service = loc(mu, fond - 3);
            }
            Usage::Forge => { v.extend([(mu, fond - 1, Foyer), (mu + 1, fond - 2, Enclume), (0, fond - 1, Etabli), (large - 1, fond - 1, Coffre), (loin, 0, Tonneau)]); p.service = loc(mu, fond - 2); }
            Usage::Atelier => { v.extend([(0, fond - 1, Etabli), (1, fond - 1, Etabli), (large - 1, fond / 2, Etabli), (large - 1, fond - 1, Coffre), (loin, 0, Tonneau)]); p.service = loc(mu, fond - 2); }
            Usage::Chapelle => { v.push((mu, fond - 1, Autel)); for b in (1..fond - 3).step_by(2) { for u in 0..large { if u != mu { v.push((u, b, Banc)); } } } p.service = loc(mu, fond - 2); }
            Usage::Manoir => {
                let t = (4 + large) / 2;
                v.extend([(t, fond - 1, Trone), (t + 1, fond - 1, Coffre), (loin, 0, Foyer)]);
                for u in t - 1..=t + 1 { v.push((u, fond - 5, Table)); }
                for b in (1..fond - 5).step_by(2) { v.push((if loin == 0 { large - 1 } else { 0 }, b + 1, Lit)); }
                p.service = loc(t, fond - 2);
            }
            Usage::Grenier => { for b in 0..fond { v.extend([(0, b, Tonneau), (large - 1, b, Tonneau)]); } }
            Usage::Camp | Usage::Foire => {}
            Usage::Mine => {
                for b in 1..fond { if b % 4 != 0 { v.extend([(0, b, Filon), (large - 1, b, Filon)]); } }
                for b in (2..fond - 1).step_by(3) { v.extend([(3, b, Etai), (large - 4, b, Etai)]); }
                for u in 2..large - 2 { if u != mu { v.push((u, fond - 1, Filon)); } }
                v.push((loin, 0, Tonneau));
                p.service = loc(mu, 1);
            }
            Usage::Port => { v.extend([(0, fond - 1, Tonneau), (1, fond - 1, Tonneau), (large - 1, fond - 1, Etabli), (loin, 0, Tonneau)]); p.service = loc(mu, fond - 2); }
            Usage::Ruine if large * fond > 60 => { v.extend([(mu, fond - 1, Coffre), (0, fond - 1, Tonneau), (large - 1, 0, Table)]); p.service = loc(mu, fond - 2); }
            Usage::Ruine => { v.push((mu, fond / 2, Tombe)); p.service = loc(mu, fond / 2 - 1); }
        }
        for (u, w, m) in v {
            let c = loc(u, w);
            if self.sol(c) != Sol::Plancher || c == entree || c == p.service || p.meubles.iter().any(|x| x.0 == c) { continue; }
            if m.solide() {
                self.poser(c, Sol::Meuble);
                // Un meuble ne mure personne.
                if !self.tout_se_touche(z, entree, p.cellule) { self.poser(c, Sol::Plancher); continue; }
            }
            if m == Lit { p.lits.push(c); }
            if matches!(m, Coffre | Tombe) { p.coffre = Some(c); }
            p.meubles.push((c, m));
        }
        let en_cage = |c: Case| p.cellule.is_some_and(|k| (c.0 - k.fond.0).abs() <= 2 && (c.1 - k.fond.1).abs() <= 2);
        p.places = z.cases().filter(|&c| self.sol(c) == Sol::Plancher && c != entree && c != p.service && !p.lits.contains(&c) && !en_cage(c)).collect();
        if p.places.is_empty() { p.places.push(p.service); }
        self.batiments[k].piece = Some(p);
    }

    /// Depuis l'entrée, atteint-on tout ce qui n'est pas en cage ?
    fn tout_se_touche(&self, z: Zone, entree: Case, cage: Option<Cellule>) -> bool {
        let mut vus = vec![entree];
        let mut n = 0;
        while let Some(&c) = vus.get(n) {
            n += 1;
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let k = (c.0 + d.0, c.1 + d.1); if z.contient(k) && self.sol(k) == Sol::Plancher && !vus.contains(&k) { vus.push(k); } }
        }
        z.cases().filter(|&c| self.sol(c) == Sol::Plancher).count() == vus.len() + if cage.is_some() { 12 } else { 0 }
    }

    /// Ouvre ou referme la cage. Vrai si cela a changé quelque chose.
    pub(super) fn ouvrir_la_cage(&mut self, k: usize, ouverte: bool) -> bool {
        let Some(c) = self.batiments[k].piece.as_ref().and_then(|p| p.cellule) else { return false };
        let s = if ouverte { Sol::Plancher } else { Sol::Grille };
        let change = self.sol(c.grille) != s;
        self.poser(c.grille, s);
        change
    }
}
