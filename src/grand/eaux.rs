//! L'eau : ce que la pluie donne aux ruisseaux, les ruisseaux aux fleuves, et ce que les vallées retiennent.
//!
//! Repères : `Eaux::couler()` suit chaque goutte jusqu'à la mer. `debit` est en mètres cubes par seconde ; `Fleuve` est un cours d'eau qui mérite un nom, de l'embouchure à la source. `lac` porte le numéro du lac.

use super::climat::Ciel;
use super::des::{bruit, Cle};
use super::relief::{autour, ecouler, Relief};
use super::{Taille, PAS};

#[derive(Clone, Debug)]
pub struct Fleuve {
    /// De l'embouchure à la source.
    pub points: Vec<u32>,
    pub debit: f32,
    /// Le fleuve où il se jette, sinon la mer.
    pub dans: Option<usize>,
}

pub struct Eaux {
    pub debit: Vec<f32>,
    pub aval: Vec<u32>,
    /// Zéro : pas de lac.
    pub lac: Vec<u8>,
    pub lacs: usize,
    pub fleuves: Vec<Fleuve>,
}

/// À partir de là, un cours d'eau se voit sur la carte ; à partir de là, il porte un nom ; et un bateau y passe.
pub const RUISSEAU: f32 = 9.0;
pub const NOMME: f32 = 55.0;
pub const PORTEUR: f32 = 110.0;

impl Eaux {
    pub fn couler(graine: u64, t: Taille, r: &mut Relief, c: &Ciel) -> Eaux {
        let (l, h) = (r.l, r.h);
        let terre: Vec<bool> = r.z.iter().map(|&z| z > 0.0).collect();
        let p = ecouler(l, h, &r.z, &terre, 0);
        let mut debit = vec![0f32; l * h];
        for &i in &p.ordre {
            let k = (i as usize / l / PAS) * c.l + (i as usize % l) / PAS;
            // Ce qui ne s'évapore pas ruisselle.
            let reste = (c.pluie[k] - (230.0 + c.chaud[k].max(0.0) * 21.0) * (c.pluie[k] / (c.pluie[k] + 330.0))).max(c.pluie[k] * 0.05);
            debit[i as usize] = reste * 3.17e-5;
        }
        for &i in p.ordre.iter().rev() { let (i, a) = (i as usize, p.aval[i as usize] as usize); if terre[a] { debit[a] += debit[i]; } }
        // Un fleuve creuse son lit et aplanit ses rives.
        for &i in &p.ordre { let i = i as usize; if debit[i] > RUISSEAU { let a = p.aval[i] as usize; let bas = if terre[a] { r.z[a] } else { 0.0 }; r.z[i] = (r.z[i] * 0.45 + bas * 0.55).max(bas + 0.02).max(0.5); } }
        let (lac, lacs) = lacs(graine, t, r, &debit, &p.aval, &terre);
        let fleuves = nommer(l, h, &debit, &p.aval, &terre, NOMME);
        Eaux { debit, aval: p.aval, lac, lacs, fleuves }
    }
    /// Chaque cours d'eau qui se dessine, un point de plus en aval : de la mer, ou du fleuve qu'il rejoint, jusqu'à sa source.
    pub fn traits(&self, r: &Relief, seuil: f32) -> Vec<Vec<u32>> {
        let terre: Vec<bool> = r.z.iter().map(|&z| z > 0.0).collect();
        nommer(r.l, r.h, &self.debit, &self.aval, &terre, seuil).into_iter().map(|f| std::iter::once(self.aval[f.points[0] as usize]).chain(f.points).collect()).filter(|v: &Vec<u32>| v.len() > 3).collect()
    }
}

/// Un éboulement, un verrou de roche : l'eau monte derrière et remplit la vallée.
fn lacs(graine: u64, t: Taille, r: &Relief, debit: &[f32], aval: &[u32], terre: &[bool]) -> (Vec<u8>, usize) {
    let (l, h) = (r.l, r.h);
    let (mut lac, mut n) = (vec![0u8; l * h], 0usize);
    let voulu = match t { Taille::Royaume => 7, Taille::Continent => 34, Taille::Monde => 90 };
    let cle = Cle::new(graine, "lacs", 0);
    for k in 0..200_000u64 {
        if n == voulu { break; }
        let mut d = cle.pour(k);
        let i = d.n((l * h) as u32) as usize;
        if !terre[i] || !(3.0..700.0).contains(&debit[i]) || r.z[i] < 25.0 { continue; }
        let (niveau, rayon) = (r.z[i] + d.entre(8, 46) as f32, d.entre(9, 27));
        let (mut pile, mut pris) = (vec![i], vec![i]);
        let mut vu = std::collections::BTreeSet::from([i, aval[i] as usize]);
        while let Some(j) = pile.pop() {
            for (v, _) in autour(l, h, j) {
                if !terre[v] || r.z[v] >= niveau || lac[v] > 0 || !vu.insert(v) { continue; }
                // On remonte la vallée, on ne la descend pas ; et un lac reste un lac, pas un collier autour de la montagne.
                let (dx, dy) = ((v % l) as i32 - (i % l) as i32, (v / l) as i32 - (i / l) as i32);
                let bord = rayon as f32 * (0.8 + 0.7 * bruit(graine ^ k, dx as f32 / 7.0, dy as f32 / 7.0));
                if r.z[v] + 0.5 < r.z[i] || (dx * dx + dy * dy) as f32 > bord * bord { continue; }
                pris.push(v); pile.push(v);
            }
            if pris.len() > 1500 { break; }
        }
        if !(45..1500).contains(&pris.len()) { continue; }
        n += 1;
        for j in pris { lac[j] = n as u8; }
    }
    (lac, n)
}

/// Chaque embouchure donne son nom au plus gros des bras, jusqu'à la source ; les autres sont des affluents.
fn nommer(l: usize, h: usize, debit: &[f32], aval: &[u32], terre: &[bool], seuil: f32) -> Vec<Fleuve> {
    let mut bouches: Vec<(usize, Option<usize>)> = (0..l * h).filter(|&i| terre[i] && debit[i] >= seuil && !terre[aval[i] as usize]).map(|i| (i, None)).collect();
    bouches.sort_by(|a, b| debit[b.0].total_cmp(&debit[a.0]).then(a.0.cmp(&b.0)));
    let (mut o, mut k): (Vec<Fleuve>, usize) = (vec![], 0);
    while k < bouches.len() {
        let (bouche, dans) = bouches[k];
        k += 1;
        let (mut points, mut i) = (vec![bouche as u32], bouche);
        loop {
            let mut bras: Vec<usize> = autour(l, h, i).map(|x| x.0).filter(|&j| terre[j] && aval[j] as usize == i && debit[j] > RUISSEAU * 0.5).collect();
            bras.sort_by(|a, b| debit[*b].total_cmp(&debit[*a]).then(a.cmp(b)));
            let Some(&premier) = bras.first() else { break };
            bouches.extend(bras[1..].iter().filter(|&&j| debit[j] >= seuil).map(|&j| (j, Some(k - 1))));
            points.push(premier as u32);
            i = premier;
        }
        o.push(Fleuve { points, debit: debit[bouche], dans });
    }
    o
}
