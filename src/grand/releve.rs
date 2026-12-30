//! Le relevé : une lecture du registre entier, d'une couverture à l'autre, pour savoir qui a vécu le plus vieux, qui a enterré le plus d'enfants, qui a tout vu, et de qui tout le monde descend.
//!
//! Repères : `Releve::faire()` relit tout, une seule fois ; `Loupe::releve()` le garde. Un parent a un plus petit numéro que son enfant : en descendant les numéros, chacun transmet à ses parents les vivants qui descendent de lui.

use super::ames::*;
use super::des::{brasser, ensemble};
use super::evts::Genre;
use super::loupe::Loupe;
use super::registre::{Fin, Vie, SEAU};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

#[derive(Default)]
pub struct Releve {
    /// Les figures nées dans chaque village, dans l'ordre du registre.
    pub figures_nees: Vec<Vec<(Aid, Vie)>>,
    /// Les plus vieux : l'âge, et qui.
    pub doyens: Vec<(i32, Aid)>,
    /// Le plus d'enfants, et le plus d'enfants enterrés.
    pub meres: Vec<(u8, Aid)>,
    pub deuils: Vec<(u8, Aid)>,
    pub prenoms: Vec<(u32, u16)>,
    /// De quoi l'on est mort, siècle par siècle.
    pub fins: Vec<[u32; 32]>,
    /// Ceux qui ont vu passer le plus de malheurs sans bouger de chez eux.
    pub temoins: Vec<(i32, Aid)>,
    /// Le plus proche de nous dont tous les vivants descendent.
    pub ancetre: Option<Aid>,
    /// Ceux qui sont descendus du bateau, et la part des vivants qui viennent d'eux, sur soixante-trois.
    pub premiers: Vec<(Aid, u8)>,
    pub vivants: u64,
}

fn garder<T: Ord + Copy>(v: &mut Vec<T>, n: usize) { v.sort_unstable_by(|a, b| b.cmp(a)); v.truncate(n); }

impl Releve {
    pub fn faire(w: &Loupe) -> Releve {
        let t = &w.t;
        let nes = t.registre.suivant() as usize;
        let masques: BTreeSet<Aid> = t.folie.immortel.iter().flat_map(|i| i.vies.iter().map(|m| m.qui)).collect();
        // Ce qui est passé par chaque lieu : la somme, jusqu'à chaque date.
        let passe: Vec<Vec<(Date, i32)>> = (0..t.lieux.len()).map(|l| {
            let mut s = 0;
            w.ici(l).iter().filter(|&&e| t.evts[e as usize].lieu as usize == l).filter_map(|&e| { let x = &t.evts[e as usize]; let n = t.morts_de(e); let note = x.poids as i32 + (n / 25).min(90) as i32; (note >= 24 && !matches!(x.genre, Genre::Heritage | Genre::Noces | Genre::Titre | Genre::Regence)).then_some((x.date, note)) }).map(|(d, n)| { s += n; (d, s) }).collect()
        }).collect();
        let jusque = |l: usize, d: Date| { let v = &passe[l]; let k = v.partition_point(|x| x.0 <= d); if k == 0 { 0 } else { v[k - 1].1 } };
        let siecles = (t.an() / 100 + 1) as usize;
        let mort_en: Vec<u16> = { let mut v: Vec<usize> = (0..t.registre.seaux()).collect(); let mut r = Vec::with_capacity(nes); for s in ensemble(1 << 30, &mut v, |_, &mut k| t.registre.seau(k).map_or(vec![], |s| s.iter().map(|v| if v.vit() { u16::MAX } else { v.mort }).collect::<Vec<u16>>())) { r.extend(s); } r };
        let enterres: Vec<AtomicU8> = (0..nes).map(|_| AtomicU8::new(0)).collect();
        #[derive(Default)]
        struct Part { figures: Vec<(Aid, Vie)>, doyens: Vec<(i32, Aid)>, meres: Vec<(u8, Aid)>, prenoms: BTreeMap<u16, u32>, fins: Vec<[u32; 32]>, temoins: Vec<(i32, Aid)>, tires: Vec<(u64, Aid)>, vivants: u64 }
        let mut seaux: Vec<usize> = (0..t.registre.seaux()).collect();
        let parts = ensemble(1 << 30, &mut seaux, |_, &mut k| {
            let mut p = Part { fins: vec![[0; 32]; siecles], ..Part::default() };
            let Some(s) = t.registre.seau(k) else { return p };
            let debut = (k * SEAU) as Aid;
            for (&q, _) in t.figures.range(debut..debut + s.len() as Aid) {
                p.figures.push((q, s[(q - debut) as usize]));
            }
            for (i, v) in s.iter().enumerate() {
                let q = (k * SEAU + i) as Aid;
                if q == 0 { continue; }
                *p.prenoms.entry(v.prenom).or_default() += 1;
                if v.vit() { p.vivants += 1; p.tires.push((brasser(u64::from(v.etoile) ^ t.graine ^ 0x5EC7), q)); if p.tires.len() > 4000 { p.tires.sort_unstable(); p.tires.truncate(63); } continue; }
                let siecle = ((an(v.mort as Date) - 1).max(0) / 100) as usize;
                if let Some(f) = p.fins.get_mut(siecle) { f[v.fin as usize] += 1; }
                for m in [v.mere, v.pere] { if m != 0 && v.mort <= mort_en[m as usize] { let x = &enterres[m as usize]; if x.load(Relaxed) < 255 { x.fetch_add(1, Relaxed); } } }
                let age = v.age(0);
                if v.etat & HORS_DU_TEMPS == 0 && !masques.contains(&q) {
                    if age > 80 { p.doyens.push((age, q)); }
                    if v.enfants > 8 { p.meres.push((v.enfants, q)); }
                    if age >= 60 && v.lieu_ne == v.lieu_mort && v.metier != Metier::Noble && v.etat & CONNU == 0 { let l = v.lieu_ne as usize; let n = jusque(l, v.mort as Date) - jusque(l, v.ne as Date + 72); if n > 150 { p.temoins.push((n + n / 8 * v.femme() as i32, q)); } }
                }
            }
            garder(&mut p.doyens, 8); garder(&mut p.meres, 8); garder(&mut p.temoins, 40); p.tires.sort_unstable(); p.tires.truncate(63);
            p
        });
        let mut r = Releve { figures_nees: vec![vec![]; t.lieux.len()], fins: vec![[0; 32]; siecles], ..Releve::default() };
        let (mut prenoms, mut tires): (BTreeMap<u16, u32>, Vec<(u64, Aid)>) = Default::default();
        for p in parts {
            for (q, v) in p.figures { if let Some(l) = r.figures_nees.get_mut(v.lieu_ne as usize) { l.push((q, v)); } }
            r.doyens.extend(p.doyens); r.meres.extend(p.meres); r.temoins.extend(p.temoins); r.vivants += p.vivants; tires.extend(p.tires);
            for (k, n) in p.prenoms { *prenoms.entry(k).or_default() += n; }
            for (a, b) in r.fins.iter_mut().zip(p.fins) { for (x, y) in a.iter_mut().zip(b) { *x += y; } }
        }
        garder(&mut r.doyens, 8); garder(&mut r.meres, 8); garder(&mut r.temoins, 200);
        r.prenoms = prenoms.into_iter().map(|(k, n)| (n, k)).collect();
        garder(&mut r.prenoms, 12);
        r.deuils = enterres.iter().enumerate().map(|(q, n)| (n.load(Relaxed), q as Aid)).filter(|x| x.0 > 7).collect();
        garder(&mut r.deuils, 8);
        // Celle qui a tout vu a vu des choses différentes : dix famines ne valent pas un siège.
        for x in &mut r.temoins { let v = t.registre.vie(x.1).unwrap_or_default(); let g: BTreeSet<Genre> = w.ici(v.lieu_ne as usize).iter().map(|&e| &t.evts[e as usize]).filter(|y| y.poids >= 26 && (v.ne as Date + 72..=v.mort as Date).contains(&y.date)).map(|y| y.genre).collect(); x.0 += g.len() as i32 * 60; }
        garder(&mut r.temoins, 8);
        tires.sort_unstable();
        tires.truncate(63);
        r.descendre(w, nes, &tires.into_iter().map(|x| x.1).collect::<Vec<_>>());
        r
    }

    /// Chacun transmet à ses parents les vivants qui descendent de lui : soixante-trois tirés au sort, et un dernier signe pour « quelqu'un ».
    fn descendre(&mut self, w: &Loupe, nes: usize, tires: &[Aid]) {
        let t = &w.t;
        let mut m = vec![0u64; nes];
        for (k, &p) in tires.iter().enumerate() { m[p as usize] |= 1 << k; }
        let plein = (1u64 << tires.len()) - 1;
        let premiers = t.annees.first().copied().unwrap_or(1);
        let mut haut = t.registre.seaux();
        while haut > 0 {
            let bas = haut.saturating_sub(24);
            let mut v: Vec<usize> = (bas..haut).collect();
            let seaux = ensemble(1 << 30, &mut v, |_, &mut k| t.registre.seau(k));
            for (k, s) in (bas..haut).zip(seaux).rev() {
                let Some(s) = s else { continue };
                for (i, v) in s.iter().enumerate().rev() {
                    let v: &Vie = v;
                    let q = k * SEAU + i;
                    let x = m[q] | if v.fin == Fin::Vivant { 1 << 63 } else { 0 };
                    if x == 0 { continue; }
                    if self.ancetre.is_none() && x & plein == plein && plein != 0 { self.ancetre = Some(q as Aid); }
                    for p in [v.mere, v.pere] { if p != 0 { m[p as usize] |= x; } }
                    m[q] = x;
                }
            }
            haut = bas;
        }
        self.premiers = (1..premiers).map(|p| { let x = m[p as usize]; (p, if x == 0 { 0 } else { ((x & plein).count_ones() as u8).max(1) }) }).collect();
    }
}
