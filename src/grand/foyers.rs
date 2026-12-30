//! Derrière chaque porte : qui vivait là, ce jour-là. Personne ne l'a noté ; on le retrouve dans le registre, par les naissances et les morts.
//!
//! Repères : `Loupe::residents()` cherche ceux qui vivaient dans un lieu à une date : là où naît ton enfant, c'est chez toi. `foyers()` les range par famille et leur donne une porte, toujours la même tant qu'ils vivent. `croix` : ceux qui sont morts là dans l'année, et de quoi.

use super::ames::*;
use super::des::brasser;
use super::loupe::Loupe;
use super::registre::{Fin, Vie};
use super::rue::maisons;
use super::vue::{js, liste};
use std::collections::{BTreeMap, BTreeSet};

pub struct Foyer { pub porte: u32, pub gens: Vec<(Aid, Vie)>, /// Les morts de l'année.
    pub croix: Vec<(Aid, Vie)> }

/// Mort loin de chez lui : le lieu de sa mort ne dit pas où il vivait.
pub(super) fn au_loin(f: Fin) -> bool { matches!(f, Fin::Guerre | Fin::Noye | Fin::Fuite | Fin::Route | Fin::Disparu | Fin::Soif | Fin::Siege | Fin::Supplice) }

impl Loupe {
    /// Ceux qui vivaient là à cette date. Au dernier jour, on les compte ; avant, on les retrouve.
    pub fn residents(&self, l: usize, d: Date) -> BTreeMap<Aid, Vie> {
        let t = &self.t;
        if t.date - d < 12 { return t.lieux[l].ames.iter().filter_map(|a| self.vie(a.id).map(|v| (a.id, v))).collect(); }
        let ici = l as u16;
        let fin = |p: Aid, v: &Vie| if v.vit() { self.chez(p).unwrap_or(v.lieu_ne) } else { v.lieu_mort };
        let la = |v: &Vie| (v.ne as Date) <= d && (v.vit() || v.mort as Date > d);
        let mut gens: BTreeMap<Aid, Vie> = self.relire(t.seaux_nes_entre(d - 98 * 12, d), |p, v, r| if la(v) && (v.lieu_ne == ici || fin(p, v) == ici) { r.push((p, *v)); }).into_iter().collect();
        // Le dernier enfant de chacun, et où il est né.
        let mut chez: BTreeMap<Aid, (u16, u16)> = BTreeMap::new();
        for (q, x) in self.relire(t.seaux_nes_entre(d - 15 * 12, d), |_, v, r| if (d - 15 * 12..=d).contains(&(v.ne as Date)) { for q in [v.mere, v.pere] { if q != 0 && (v.lieu_ne == ici || gens.contains_key(&q)) { r.push((q, (v.ne, v.lieu_ne))); } } }) { let y = chez.entry(q).or_insert(x); if x > *y { *y = x; } }
        for (&q, x) in &chez { if x.1 == ici && !gens.contains_key(&q) { if let Some(v) = t.registre.vie(q).filter(|v| la(v)) { gens.insert(q, v); } } }
        // Qui s'éteint chez lui dans l'année y vivait déjà, même si son dernier enfant est né ailleurs : il avait déménagé.
        let bientot = |v: &Vie| !v.vit() && (v.mort as Date) <= d + 12 && !au_loin(v.fin);
        gens.retain(|&p, v| match chez.get(&p) {
            Some(x) => if bientot(v) { v.lieu_mort == ici } else { x.1 == ici },
            None => { let age = (d - v.ne as Date) / 12; let f = fin(p, v); if age < 18 { v.lieu_ne == ici } else if f == ici { age >= 20 || v.lieu_ne == ici } else { v.lieu_ne == ici && (age < 21 || au_loin(v.fin)) } }
        });
        gens
    }

    /// Chaque famille et sa porte.
    pub fn foyers(&self, l: usize, d: Date) -> Vec<Foyer> {
        let t = &self.t;
        let gens = self.residents(l, d);
        // Qui vit avec qui : on suit les liens jusqu'à celui qui tient le foyer.
        let ids: Vec<Aid> = gens.keys().copied().collect();
        let rang = |p: Aid| ids.binary_search(&p).ok();
        let mut chef: Vec<usize> = (0..ids.len()).collect();
        fn tete(c: &mut [usize], mut i: usize) -> usize { while c[i] != i { c[i] = c[c[i]]; i = c[i]; } i }
        let lier = |c: &mut Vec<usize>, a: usize, b: usize| { let (a, b) = (tete(c, a), tete(c, b)); c[a.max(b)] = a.min(b); };
        let mut orphelins: BTreeMap<Aid, usize> = BTreeMap::new();
        let mut loge = BTreeSet::new();
        for (i, v) in gens.values().enumerate() {
            let age = (d - v.ne as Date) / 12;
            let conjoint = rang(v.conjoint).filter(|_| v.conjoint != 0 && age >= 18);
            if let Some(j) = conjoint { lier(&mut chef, i, j); }
            // On reste chez ses parents jusqu'à ses noces, et ses vieux jours se passent chez un enfant.
            if age < 20 || conjoint.is_none() && age < 30 {
                if let Some(j) = rang(v.mere).filter(|_| v.mere != 0).or(rang(v.pere).filter(|_| v.pere != 0)) { lier(&mut chef, i, j); } else if age < 20 && v.mere != 0 { if let Some(&j) = orphelins.get(&v.mere) { lier(&mut chef, i, j); } else { orphelins.insert(v.mere, i); } }
            } else {
                for q in [v.mere, v.pere] {
                    if q == 0 { continue; }
                    if let Some(j) = rang(q) { let x = &gens[&q]; if (d - x.ne as Date) / 12 >= 62 && loge.insert(q) { lier(&mut chef, i, j); } }
                }
            }
        }
        let mut par: BTreeMap<usize, Vec<(Aid, Vie)>> = BTreeMap::new();
        for (i, (&p, &v)) in gens.iter().enumerate() { par.entry(tete(&mut chef, i)).or_default().push((p, v)); }
        let mut o: Vec<Foyer> = par.into_values().map(|gens| Foyer { porte: 0, gens, croix: vec![] }).collect();
        // Les plus anciens choisissent d'abord : quand un voisin arrive, personne ne déménage.
        let n = maisons(t.gens_en(l, d)).max(1);
        let grand = t.annales.cliches.iter().filter_map(|c| c.gens.get(l)).map(|&g| maisons(g)).max().unwrap_or(1).max(1);
        let mut pris = vec![false; n];
        for f in &mut o {
            let v = &f.gens[0].1;
            // Ceux qui vendent, prient ou commandent habitent près de la place.
            let bourg = f.gens.iter().any(|x| matches!(x.1.metier, Metier::Noble | Metier::Marchand | Metier::Scribe | Metier::Pretre));
            let large = if bourg { (n / 4).max(1) } else { n };
            let cle = u64::from(v.etoile);
            let k = (0..40u64).map(|j| brasser(cle ^ j << 56) as usize % grand).find(|&k| k < large && !pris[k]).or_else(|| (0..n).map(|j| (cle as usize + j) % n).find(|&k| !pris[k]));
            f.porte = match k { Some(k) => { pris[k] = true; k as u32 } None => (brasser(cle) as usize % n) as u32 };
        }
        // Les morts de l'année, sur la porte de ceux qui restent.
        let morts: Vec<(Aid, Vie)> = self.relire(t.seaux_nes_entre(d - 98 * 12, d), |p, v, r| if !v.vit() && (d - 12..=d).contains(&(v.mort as Date)) && v.lieu_mort as usize == l && v.fin != Fin::Berceau { r.push((p, *v)); });
        let porte: BTreeMap<Aid, usize> = o.iter().enumerate().flat_map(|(k, f)| f.gens.iter().map(move |x| (x.0, k))).collect();
        let meres: BTreeMap<Aid, usize> = o.iter().enumerate().flat_map(|(k, f)| f.gens.iter().flat_map(move |x| [(x.1.mere, k), (x.1.pere, k)])).filter(|x| x.0 != 0).collect();
        for (p, v) in morts { if let Some(&k) = porte.get(&v.conjoint).or_else(|| meres.get(&p)).or_else(|| porte.get(&v.mere)).or_else(|| porte.get(&v.pere)).or_else(|| meres.get(&v.mere)) { o[k].croix.push((p, v)); } }
        o
    }

    /// Pour la page : chaque foyer, sa porte, ceux qui y vivent, et ses morts de l'année, avec un 1 pour ceux que l'histoire a pris.
    pub fn foyers_en_json(&self, l: usize, d: Date) -> String {
        let v = self.foyers(l, d);
        let qui = |x: &(Aid, Vie)| format!("[{},{},{},{},{}]", x.0, js(&self.t.nom_su(x.0, &x.1)), (d - x.1.ne as Date) / 12, x.1.femme() as u8, x.1.metier as u8);
        let foyers = liste(&v, |f| format!("[{},{},{}]", f.porte, liste(&f.gens, qui), liste(&f.croix, |x| format!("[{},{},{},{},{}]", x.0, js(&self.t.nom_su(x.0, &x.1)), x.1.fin as u8, js(&self.t.finit(&x.1)), x.1.fin.violente() as u8))));
        format!("{{\"lieu\":{l},\"date\":{d},\"foyers\":{foyers}}}")
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    #[test]
    fn on_retrouve_presque_tout_le_monde_derriere_une_porte() {
        let mut t = Terre::creer(4, Taille::Royaume, None).unwrap();
        for _ in 0..240 { t.passer_un_an(); }
        // Ce jour-là on compte ; vingt ans plus tard, on cherche à le retrouver.
        let (d, vrai): (Date, Vec<BTreeSet<Aid>>) = (t.date - 1, t.lieux.iter().map(|l| l.ames.iter().map(|a| a.id).collect()).collect());
        for _ in 0..20 { t.passer_un_an(); }
        let w = Loupe::new(t);
        let (mut bons, mut faux, mut manquent) = (0, 0, 0);
        let mut lieux: Vec<usize> = (0..vrai.len()).collect();
        lieux.sort_by_key(|&l| std::cmp::Reverse(vrai[l].len()));
        for &l in lieux.iter().take(12) {
            let f = w.foyers(l, d);
            let trouve: BTreeSet<Aid> = f.iter().flat_map(|f| f.gens.iter().map(|x| x.0)).collect();
            assert_eq!(trouve.len(), f.iter().map(|f| f.gens.len()).sum::<usize>(), "personne ne dort dans deux maisons");
            bons += trouve.intersection(&vrai[l]).count(); faux += trouve.difference(&vrai[l]).count(); manquent += vrai[l].difference(&trouve).count();
        }
        assert!(bons > 9 * (faux + manquent), "{bons} à leur place, {faux} de trop, {manquent} manquent");
    }
}
