//! Le fond de la carte, tel que la page le peint : l'altitude au kilomètre, les lacs, le ciel, chaque cours d'eau de l'embouchure à la source, et les chemins qui relient les villages.
//!
//! Repères : `Terre::fond()` ne donne que des mesures ; les ombres, les couleurs et tout ce qui manque entre deux points se calculent sur la carte graphique (`web/terre.js`). `chemins()` relie chaque lieu à ceux qui étaient là avant lui, `frayer()` trouve par où l'on passe : une route cherche le col et le gué.

use super::climat::Biome;
use super::des::ensemble;
use super::evts::NULLE_PART;
use super::vue::{liste, Paquet};
use super::{Taille, Terre, PAS};
use crate::grand::carte::Sous;
use crate::grand::eaux::{PORTEUR, RUISSEAU};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

impl Terre {
    /// Un village neuf ouvre un chemin vers celui d'où il vient, et vers les deux plus proches. Rien n'en efface un, sauf la mort d'un des bouts.
    fn chemins(&self) -> (Vec<u16>, Vec<u16>) {
        let mut ici: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (k, l) in self.lieux.iter().enumerate() { ici.entry(l.case as usize).or_default().push(k); }
        let (mut a, mut b) = (vec![], vec![]);
        for (k, l) in self.lieux.iter().enumerate() {
            let i = l.case as usize;
            let mut v: Vec<(i32, usize)> = self.alentour(i, 6).flat_map(|j| ici.get(&j).into_iter().flatten().copied()).filter(|&j| j < k && self.carte.ile[self.lieux[j].case as usize] == self.carte.ile[i]).map(|j| (self.carte.distance(i, self.lieux[j].case as usize), j)).collect();
            v.sort_unstable();
            let mut pris: Vec<usize> = v.iter().take(2).map(|x| x.1).collect();
            let m = l.mere as usize;
            if l.mere != NULLE_PART && m < self.lieux.len() && m != k && !pris.contains(&m) && self.carte.ile[self.lieux[m].case as usize] == self.carte.ile[i] && self.carte.distance(i, self.lieux[m].case as usize) < 40 { pris.push(m); }
            for j in pris { a.push(k as u16); b.push(j as u16); }
        }
        (a, b)
    }

    /// Par où l'on passe de l'un à l'autre, kilomètre par kilomètre : la pente coûte cher, un fleuve encore plus, et la mer presque tout. Les points sont ceux du relief.
    fn frayer(&self, a: usize, b: usize) -> Vec<u32> {
        let r = &self.carte.relief;
        let ((ax, ay), (bx, by)) = (self.point(a), self.point(b));
        let (x0, y0) = ((ax.min(bx) - 7).max(0), (ay.min(by) - 7).max(0));
        let (l, h) = ((ax.max(bx) + 8).min(r.l as i32) - x0, (ay.max(by) + 8).min(r.h as i32) - y0);
        let ici = |x: i32, y: i32| ((y - y0) * l + x - x0) as usize;
        let reste = |x: i32, y: i32| { let (u, v) = ((x - bx) as f32, (y - by) as f32); ((u * u + v * v).sqrt() * 100.0) as u32 };
        let mut cout = vec![(u32::MAX, u32::MAX); (l * h) as usize];
        let mut file = BinaryHeap::from([(Reverse(reste(ax, ay)), 0u32, ax, ay)]);
        cout[ici(ax, ay)].0 = 0;
        while let Some((_, c, x, y)) = file.pop() {
            if (x, y) == (bx, by) { break; }
            let i = ici(x, y);
            if c > cout[i].0 { continue; }
            let g = y as usize * r.l + x as usize;
            for (dx, dy, d) in super::relief::VOISINS {
                let (u, v) = (x + dx, y + dy);
                if u < x0 || v < y0 || u >= x0 + l || v >= y0 + h { continue; }
                let j = v as usize * r.l + u as usize;
                let monte = (r.z[j].max(0.0) - r.z[g].max(0.0)).abs() / d / 55.0;
                let eau = if r.z[j] <= 0.0 { 24.0 } else if self.carte.eaux.lac[j] > 0 { 14.0 } else if self.carte.eaux.debit[j] > RUISSEAU { 0.6 + 2.4 * (self.carte.eaux.debit[j] / PORTEUR).min(1.0) } else { 0.0 };
                let n = c + (d * (1.0 + monte * monte + eau) * 100.0) as u32;
                let k = ici(u, v);
                if n < cout[k].0 { cout[k] = (n, g as u32); file.push((Reverse(n + reste(u, v)), n, u, v)); }
            }
        }
        let (mut v, mut g) = (vec![], (by * r.l as i32 + bx) as u32);
        while g != u32::MAX && v.len() < 400 { v.push(g); g = cout[ici(g as i32 % r.l as i32, g as i32 / r.l as i32)].1; }
        v.reverse();
        v
    }

    /// Tout ce qu'il faut pour peindre la terre sans les hommes, et leurs chemins.
    pub fn fond(&self) -> Vec<u8> {
        let mut p = Paquet::default();
        let c = &self.carte;
        let r = &c.relief;
        p.dire("l", r.l.to_string());
        p.dire("h", r.h.to_string());
        p.dire("pas", PAS.to_string());
        // Au quart de mètre : une plage à soixante centimètres n'est pas la mer.
        p.signes("z", r.z.iter().map(|&z| if z > 0.0 { (z * 4.0).clamp(2.0, 32_000.0) } else { (z * 4.0).clamp(-32_000.0, -2.0) } as i16).collect());
        p.octets("lac", c.eaux.lac.iter().map(|&x| if x > 0 { 255 } else { 0 }).collect());
        // La chaleur comme au bord de la mer : chaque point retire la sienne selon sa hauteur.
        p.octets("chaud", c.ciel.chaud.iter().zip(&c.cases).map(|(&t, k)| ((t + k.z.max(0) as f32 * 0.006 + 40.0) * 3.0).clamp(0.0, 255.0) as u8).collect());
        p.octets("pluie", c.ciel.pluie.iter().map(|&x| (x / 13.0).clamp(0.0, 255.0) as u8).collect());
        let seuil = match self.taille { Taille::Royaume => RUISSEAU, Taille::Continent => RUISSEAU * 1.7, Taille::Monde => RUISSEAU * 4.0 };
        let v = c.eaux.traits(r, seuil);
        p.longs("f_n", v.iter().map(|x| x.len() as u32).collect());
        p.courts("f_x", v.iter().flatten().map(|&i| (i as usize % r.l) as u16).collect());
        p.courts("f_y", v.iter().flatten().map(|&i| (i as usize / r.l) as u16).collect());
        p.courts("f_debit", v.iter().flatten().map(|&i| c.eaux.debit[i as usize].min(60_000.0) as u16).collect());
        let (a, b) = self.chemins();
        let mut paires: Vec<(u16, u16)> = a.iter().copied().zip(b.iter().copied()).collect();
        let pas: Vec<Vec<u32>> = ensemble(paires.len() * 400, &mut paires, |_, &mut (a, b)| self.frayer(a as usize, b as usize));
        p.courts("r_a", a);
        p.courts("r_b", b);
        p.courts("r_n", pas.iter().map(|x| x.len() as u16).collect());
        p.courts("r_x", pas.iter().flatten().map(|&i| (i as usize % r.l) as u16).collect());
        p.courts("r_y", pas.iter().flatten().map(|&i| (i as usize / r.l) as u16).collect());
        p.dire("volcans", liste(&r.volcans, |v| format!("[{},{},{}]", v.x, v.y, v.haut)));
        p.dire("mines", liste(c.cases.iter().enumerate().filter(|x| x.1.mine != Sous::Rien), |(i, k)| { let (x, y) = c.ou(i); format!("[{},{},{}]", x * PAS as i32 + 2, y * PAS as i32 + 2, k.mine as u8) }));
        p.octets("biome", c.cases.iter().map(|k| Biome::TOUS.iter().position(|&b| b == k.biome).unwrap_or(0) as u8).collect());
        p.finir()
    }
}
