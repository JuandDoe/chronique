//! Les dés de chacun : un tirage se calcule à partir de la graine, de la règle, du moment et de qui tire. Rien d'autre n'y entre, ni l'ordre des calculs, ni le nombre d'unités qui travaillent.
//!
//! Repères : `Cle` est une règle à un moment donné, `cle.pour(qui)` rend les dés de quelqu'un ; `ensemble()` partage un travail entre les unités de calcul et rend les réponses dans l'ordre ; `bruit()` et `relief()` donnent les hasards du terrain, qui se ressemblent d'un pas à l'autre.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const PHI: u64 = 0x9E37_79B9_7F4A_7C15;

/// Mélange les bits : deux nombres voisins donnent deux nombres sans rapport.
#[inline]
pub const fn brasser(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Le nom d'une règle, réduit à un nombre.
pub const fn nom(s: &str) -> u64 {
    let (b, mut h, mut i) = (s.as_bytes(), 0xCBF2_9CE4_8422_2325_u64, 0);
    while i < b.len() { h = (h ^ b[i] as u64).wrapping_mul(0x0100_0000_01B3); i += 1; }
    h
}

/// Une règle à un moment donné. On la calcule une fois, puis chacun y prend ses dés.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cle(u64);

impl Cle {
    pub fn new(graine: u64, regle: &str, quand: i64) -> Cle { Cle(brasser(brasser(graine.wrapping_add(PHI)) ^ nom(regle) ^ (quand as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93))) }
    #[inline]
    pub fn pour(self, qui: impl Into<u64>) -> Des { Des(brasser(self.0 ^ qui.into().wrapping_mul(0xC2B2_AE3D_27D4_EB4F))) }
    /// Les dés de la règle elle-même, quand elle n'arrive à personne en particulier.
    pub fn des(self) -> Des { self.pour(0u64) }
    /// Les dés d'une rencontre : l'ordre des deux compte.
    pub fn pour2(self, a: impl Into<u64>, b: impl Into<u64>) -> Des { self.pour(brasser(a.into().wrapping_add(PHI)) ^ b.into()) }
}

/// Les dés de quelqu'un, pour une règle et un moment.
#[derive(Clone, Copy, Debug)]
pub struct Des(u64);

impl Des {
    /// Des dés faits d'un nombre, quand une règle n'a personne à qui les donner.
    pub fn semer(g: u64) -> Des { Des(brasser(g.wrapping_add(PHI))) }
    #[inline]
    pub fn brut(&mut self) -> u64 { self.0 = self.0.wrapping_add(PHI); brasser(self.0) }
    /// De 0 à k, sans atteindre k.
    #[inline]
    pub fn n(&mut self, k: u32) -> u32 { (((self.brut() >> 32) * k as u64) >> 32) as u32 }
    /// Entre a et b, tous deux compris.
    pub fn entre(&mut self, a: i32, b: i32) -> i32 { debug_assert!(a <= b); a + self.n((b - a + 1) as u32) as i32 }
    /// n chances sur m.
    #[inline]
    pub fn sur(&mut self, n: u32, m: u32) -> bool { self.n(m) < n }
    pub fn pct(&mut self, n: i32) -> bool { self.n(100) < n.max(0) as u32 }
    /// De 0 à 1, sans atteindre 1.
    #[inline]
    pub fn f(&mut self) -> f32 { (self.brut() >> 40) as f32 / 16_777_216.0 }
    /// Une valeur en cloche, autour de 0 : deux fois sur trois entre -1 et 1.
    pub fn cloche(&mut self) -> f32 { (0..6).map(|_| self.f()).sum::<f32>() * std::f32::consts::SQRT_2 - 4.242_640_5 }
    /// Une valeur en cloche, entre 1 et 100, autour de 50.
    pub fn trait_(&mut self) -> i32 { ((self.n(101) + self.n(101) + self.n(101)) as i32 / 3).clamp(1, 100) }
    pub fn choix<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.n(v.len() as u32) as usize] }
}

static FILS: AtomicUsize = AtomicUsize::new(0);
/// Combien d'unités de calcul travaillent. Zéro : toutes. L'histoire n'en dépend pas, un essai le vérifie.
pub fn regler_fils(n: usize) { FILS.store(n, Ordering::Relaxed); }
pub fn fils() -> usize { match FILS.load(Ordering::Relaxed) { 0 => std::thread::available_parallelism().map_or(1, |n| n.get()), n => n } }

/// Partage `v` entre les unités de calcul. Les réponses reviennent dans l'ordre de `v`, quelle que soit celle qui a fini la première.
/// `poids` dit la peine que cela représente, en âmes à regarder : réveiller tout le monde pour un village coûterait plus que de le faire soi-même.
pub fn ensemble<T: Send, R: Send>(poids: usize, v: &mut [T], f: impl Fn(usize, &mut T) -> R + Sync) -> Vec<R> {
    let n = fils().min(v.len()).min(poids / 6000 + 1);
    if n < 2 { return v.iter_mut().enumerate().map(|(i, t)| f(i, t)).collect(); }
    // De petits lots : une ville pèse cent villages, et personne ne doit l'attendre.
    let lot = (v.len() / (n * 8)).max(1);
    let lots = Mutex::new(v.chunks_mut(lot).enumerate());
    let mut rendus: Vec<(usize, Vec<R>)> = std::thread::scope(|s| {
        let v: Vec<_> = (0..n).map(|_| s.spawn(|| {
            let mut faits = vec![];
            loop {
                let Some((k, l)) = lots.lock().unwrap().next() else { return faits };
                faits.push((k, l.iter_mut().enumerate().map(|(i, t)| f(k * lot + i, t)).collect::<Vec<R>>()));
            }
        })).collect();
        v.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    rendus.sort_unstable_by_key(|r| r.0);
    rendus.into_iter().flat_map(|r| r.1).collect()
}

/// Remplit une grille ligne par ligne, chaque ligne par l'unité qui est libre.
pub fn grille<T: Send + Clone + Default>(l: usize, h: usize, f: impl Fn(usize, usize) -> T + Sync) -> Vec<T> {
    let mut v = vec![T::default(); l * h];
    let mut lignes: Vec<&mut [T]> = v.chunks_mut(l).collect();
    ensemble(l * h, &mut lignes, |y, li| for (x, c) in li.iter_mut().enumerate() { *c = f(x, y); });
    v
}

// ---------- Les hasards du terrain ----------

const PENTES: [(f32, f32); 8] = [(1.0, 0.0), (0.707, 0.707), (0.0, 1.0), (-0.707, 0.707), (-1.0, 0.0), (-0.707, -0.707), (0.0, -1.0), (0.707, -0.707)];

/// Un hasard qui varie doucement, entre -1 et 1 : deux points voisins se ressemblent.
pub fn bruit(g: u64, x: f32, y: f32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (dx, dy, xi, yi) = (x - x0, y - y0, x0 as i64, y0 as i64);
    let doux = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let coin = |i: i64, j: i64| {
        let k = brasser(g ^ ((xi + i) as u64).wrapping_mul(0x9E37_79B1) ^ ((yi + j) as u64).wrapping_mul(0x85EB_CA77_C2B2_AE63));
        let (a, b) = PENTES[(k & 7) as usize];
        a * (dx - i as f32) + b * (dy - j as f32)
    };
    let (u, v) = (doux(dx), doux(dy));
    let mele = |a: f32, b: f32, t: f32| a + (b - a) * t;
    mele(mele(coin(0, 0), coin(1, 0), u), mele(coin(0, 1), coin(1, 1), u), v) * 1.5
}

/// Plusieurs hasards empilés, de plus en plus fins : ce qui fait une côte ou une colline.
pub fn relief(g: u64, x: f32, y: f32, couches: u32) -> f32 {
    let (mut s, mut a, mut k, mut t) = (0.0, 0.5, 1.0, 0.0);
    for i in 0..couches { s += a * bruit(g.wrapping_add(i as u64 * 7919), x * k, y * k); t += a; a *= 0.5; k *= 2.03; }
    s / t
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_reponses_reviennent_dans_l_ordre() {
        let mut v: Vec<u64> = (0..10_007).collect();
        assert_eq!(ensemble(1 << 30, &mut v, |i, x| { *x += 1; i as u64 * 2 + *x }), (0..10_007).map(|i| i * 3 + 1).collect::<Vec<u64>>());
        assert_eq!(v[41], 42);
    }

    #[test]
    fn chacun_tire_a_son_tour_sans_rien_devoir_aux_autres() {
        let c = Cle::new(3, "mourir", 120);
        assert_eq!(c.pour(7u64).brut(), Cle::new(3, "mourir", 120).pour(7u64).brut());
        assert_ne!(c.pour(7u64).brut(), c.pour(8u64).brut());
        assert_ne!(c.pour(7u64).brut(), Cle::new(3, "naître", 120).pour(7u64).brut());
        // Une chance sur dix, pour cent mille personnes de suite : ni leurs numéros ni leur nombre n'y changent rien.
        let n = (0..100_000u64).filter(|&q| c.pour(q).sur(1, 10)).count();
        assert!((9_700..10_300).contains(&n), "{n}");
        let m: f32 = (0..100_000u64).map(|q| c.pour(q).cloche()).sum::<f32>() / 1e5;
        assert!(m.abs() < 0.02, "{m}");
    }
}
