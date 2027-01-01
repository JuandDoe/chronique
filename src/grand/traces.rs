//! Les traces : les fleuves et les routes tels qu'on les voit, au seizième de kilomètre. La page les dessine, les maisons s'alignent dessus et les évitent.
//!
//! Repères : `Traces::faire()` ; `chemins()` relie chaque lieu à ceux qui étaient là avant lui, `frayer()` trouve par où l'on passe : une route cherche le col et le gué. `adoucir()` arrondit les coins comme la page le fait.

use super::carte::Carte;
use super::des::{ensemble, Cle, Des};
use super::eaux::{PORTEUR, RUISSEAU};
use super::evts::NULLE_PART;
use super::relief::VOISINS;
use super::{Taille, Terre};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// Un kilomètre se coupe en seize : c'est tout ce que la page reçoit.
pub const SEIZE: f32 = 16.0;

pub struct Route { pub a: u16, pub b: u16, pub points: Vec<[f32; 2]> }
pub struct Traces {
    /// De l'embouchure à la source : où, et le débit.
    pub eaux: Vec<Vec<[f32; 3]>>,
    pub routes: Vec<Route>,
    /// Les routes qui touchent chaque lieu.
    pub de: Vec<Vec<u32>>,
    /// Les bouts de fleuve, par case de quatre kilomètres.
    pres: BTreeMap<(i32, i32), Vec<(u32, u32)>>,
}

/// On coupe les coins : deux tours suffisent à faire d'un escalier une rivière.
pub fn adoucir<const N: usize>(v: &[[f32; N]], tours: usize) -> Vec<[f32; N]> {
    let mut v = v.to_vec();
    for _ in 0..tours {
        if v.len() < 2 { return v; }
        let mut w = vec![v[0]];
        for x in v.windows(2) { w.push(std::array::from_fn(|k| x[0][k] * 0.75 + x[1][k] * 0.25)); w.push(std::array::from_fn(|k| x[0][k] * 0.25 + x[1][k] * 0.75)); }
        w.push(v[v.len() - 1]);
        v = w;
    }
    v
}

impl Traces {
    pub fn faire(t: &Terre) -> Traces {
        let c = &t.carte;
        let r = &c.relief;
        let seuil = match t.taille { Taille::Royaume => RUISSEAU, Taille::Continent => RUISSEAU * 1.7, Taille::Monde => RUISSEAU * 4.0, _ => RUISSEAU * super::racine_puissance(t.taille.largeur() as f32 * t.taille.hauteur() as f32 / (768.0 * 512.0), 13) };
        // Un point au kilomètre n'est jamais tout à fait au milieu.
        let tremble = |i: usize, bout: bool, k: f32, d: &mut Des| { let mut f = || if bout { 0.0 } else { (d.f() - 0.5) * k }; [((i % r.l) as f32 + 0.5 + f()) * SEIZE, ((i / r.l) as f32 + 0.5 + f()) * SEIZE].map(|x| x.round() / SEIZE) };
        let cle = Cle::new(t.graine, "tracer", 0);
        let eaux: Vec<Vec<[f32; 3]>> = c.eaux.traits(r, seuil).iter().enumerate().map(|(k, v)| {
            let mut d = cle.pour(k as u64);
            v.iter().enumerate().map(|(n, &i)| { let [x, y] = tremble(i as usize, n == 0 || n + 1 == v.len(), 0.55, &mut d); [x, y, c.eaux.debit[v[n.max(1)] as usize].min(60_000.0)] }).collect()
        }).collect();
        let mut paires = t.chemins();
        let pas: Vec<Vec<[f32; 2]>> = ensemble(paires.len() * 400, &mut paires, |_, &mut (a, b)| {
            let v = c.frayer(t.point(a as usize), t.point(b as usize));
            let mut d = cle.pour2(t.cle_lieu(a as usize), t.cle_lieu(b as usize) + 1);
            // Les deux bouts sont au milieu du village.
            v.iter().enumerate().map(|(n, &i)| if n == 0 || n + 1 == v.len() { [(i as usize % r.l) as f32, (i as usize / r.l) as f32] } else { tremble(i as usize, false, 0.7, &mut d) }).collect()
        });
        let routes: Vec<Route> = paires.iter().zip(pas).map(|(&(a, b), points)| Route { a, b, points }).collect();
        let mut de = vec![vec![]; t.lieux.len()];
        for (k, x) in routes.iter().enumerate() { de[x.a as usize].push(k as u32); de[x.b as usize].push(k as u32); }
        let mut pres: BTreeMap<(i32, i32), Vec<(u32, u32)>> = BTreeMap::new();
        for (k, v) in eaux.iter().enumerate() { for (n, p) in v.iter().enumerate() { pres.entry((p[0] as i32 / 4, p[1] as i32 / 4)).or_default().push((k as u32, n as u32)); } }
        Traces { eaux, routes, de, pres }
    }

    /// Les fleuves autour d'un lieu, en mètres depuis son milieu : où, et la moitié de leur largeur.
    pub fn eau_autour(&self, (x, y): (i32, i32)) -> Vec<Vec<[f32; 3]>> {
        let mut bouts: Vec<(u32, u32)> = (-1..=1).flat_map(|a| (-1..=1).map(move |b| (x / 4 + a, y / 4 + b))).filter_map(|k| self.pres.get(&k)).flatten().copied().collect();
        bouts.sort_unstable();
        let mut o = vec![];
        for g in bouts.chunk_by(|a, b| a.0 == b.0) {
            let v = &self.eaux[g[0].0 as usize];
            let (bas, haut) = ((g[0].1 as usize).saturating_sub(2), (g[g.len() - 1].1 as usize + 3).min(v.len()));
            // La même largeur que dans `EAU_V` : douze mètres, et cinq de plus par racine de débit.
            o.push(adoucir(&v[bas..haut], 2).iter().map(|p| [(p[0] - x as f32) * 1000.0, (p[1] - y as f32) * 1000.0, (0.012 + p[2].sqrt() * 0.0052) * 500.0]).collect());
        }
        o
    }
}

impl Terre {
    /// Un village neuf ouvre un chemin vers celui d'où il vient, et vers les deux plus proches. Rien n'en efface un, sauf la mort d'un des bouts.
    fn chemins(&self) -> Vec<(u16, u16)> {
        let mut ici: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (k, l) in self.lieux.iter().enumerate() { ici.entry(l.case as usize).or_default().push(k); }
        let c = &self.carte;
        let mut o = vec![];
        for (k, l) in self.lieux.iter().enumerate() {
            let i = l.case as usize;
            let mut v: Vec<(i32, usize)> = self.alentour(i, 6).flat_map(|j| ici.get(&j).into_iter().flatten().copied()).filter(|&j| j < k && c.ile[self.lieux[j].case as usize] == c.ile[i]).map(|j| (c.distance(i, self.lieux[j].case as usize), j)).collect();
            v.sort_unstable();
            let mut pris: Vec<usize> = v.iter().take(2).map(|x| x.1).collect();
            let m = l.mere as usize;
            if l.mere != NULLE_PART && m < self.lieux.len() && m != k && !pris.contains(&m) && c.ile[self.lieux[m].case as usize] == c.ile[i] && c.distance(i, self.lieux[m].case as usize) < 40 { pris.push(m); }
            o.extend(pris.into_iter().map(|j| (k as u16, j as u16)));
        }
        o
    }
}

impl Carte {
    /// Par où l'on passe de l'un à l'autre, kilomètre par kilomètre : la pente coûte cher, un fleuve encore plus, et la mer presque tout. Les points sont ceux du relief.
    pub fn frayer(&self, (ax, ay): (i32, i32), (bx, by): (i32, i32)) -> Vec<u32> {
        let r = &self.relief;
        let (x0, y0) = ((ax.min(bx) - 7).max(0), (ay.min(by) - 7).max(0));
        let (l, h) = ((ax.max(bx) + 8).min(r.l as i32) - x0, (ay.max(by) + 8).min(r.h as i32) - y0);
        let ici = |x: i32, y: i32| ((y - y0) * l + x - x0) as usize;
        let reste = |x: i32, y: i32| { let (u, v) = ((x - bx) as f32, (y - by) as f32); ((u * u + v * v).sqrt() * 100.0) as u32 };
        let mut cout = vec![(u32::MAX, u32::MAX); (l * h) as usize];
        let mut file = BinaryHeap::from([(Reverse(reste(ax, ay)), 0u32, ax, ay)]);
        cout[ici(ax, ay)].0 = 0;
        while let Some((_, c, x, y)) = file.pop() {
            if (x, y) == (bx, by) { break; }
            if c > cout[ici(x, y)].0 { continue; }
            let g = y as usize * r.l + x as usize;
            for (dx, dy, d) in VOISINS {
                let (u, v) = (x + dx, y + dy);
                if u < x0 || v < y0 || u >= x0 + l || v >= y0 + h { continue; }
                let j = v as usize * r.l + u as usize;
                let monte = (r.z[j].max(0.0) - r.z[g].max(0.0)).abs() / d / 55.0;
                let debit = self.eaux.debit[j];
                let eau = if r.z[j] <= 0.0 { 24.0 } else if self.eaux.lac[j] > 0 { 14.0 } else if debit > RUISSEAU { 0.6 + 2.4 * (debit / PORTEUR).min(1.0) } else { 0.0 };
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
}
