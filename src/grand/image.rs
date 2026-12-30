//! Des images et des paquets serrés, sans rien emprunter à personne : le PNG de la carte, et les données que le navigateur sait rouvrir tout seul.
//!
//! Repères : `serrer()` écrit au format zlib, `ouvrir()` le relit ; `png()` en fait une image ; `base64()` la glisse dans une page.

/// Les bits s'écrivent du plus petit au plus grand, comme le veut le format.
struct Bits { v: Vec<u8>, tas: u64, n: u32 }
impl Bits {
    fn mettre(&mut self, x: u32, n: u32) {
        self.tas |= (x as u64) << self.n;
        self.n += n;
        while self.n >= 8 { self.v.push(self.tas as u8); self.tas >>= 8; self.n -= 8; }
    }
    fn finir(&mut self) { if self.n > 0 { self.v.push(self.tas as u8); self.tas = 0; self.n = 0; } }
}

const LONG: [(u16, u8); 29] = [(3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0)];
const LOIN: [(u16, u8); 30] = [(1, 0), (2, 0), (3, 0), (4, 0), (5, 1), (7, 1), (9, 2), (13, 2), (17, 3), (25, 3), (33, 4), (49, 4), (65, 5), (97, 5), (129, 6), (193, 6), (257, 7), (385, 7), (513, 8), (769, 8), (1025, 9), (1537, 9), (2049, 10), (3073, 10), (4097, 11), (6145, 11), (8193, 12), (12289, 12), (16385, 13), (24577, 13)];
const ORDRE: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

fn rang(t: &[(u16, u8)], x: u16) -> usize { t.partition_point(|c| c.0 <= x) - 1 }

/// La longueur du code de chaque signe : les plus fréquents ont les plus courts, et aucun ne dépasse `max`.
fn longueurs(freq: &[u32], max: usize) -> Vec<u8> {
    let mut l = vec![0u8; freq.len()];
    let mut feuilles: Vec<(u64, u16)> = freq.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, &f)| (f as u64, i as u16)).collect();
    if feuilles.len() < 2 { l[..freq.len().min(2)].fill(1); for f in feuilles { l[f.1 as usize] = 1; if f.1 > 1 { l[1] = 0; } } return l; }
    feuilles.sort_unstable();
    // On assemble les moins fréquents deux par deux, `max` fois : chaque passage d'un signe allonge son code d'un bit.
    let mut paquet: Vec<(u64, Vec<u16>)> = vec![];
    for _ in 0..max {
        let mut deux: Vec<(u64, Vec<u16>)> = paquet.as_chunks::<2>().0.iter().map(|p| (p[0].0 + p[1].0, [p[0].1.as_slice(), p[1].1.as_slice()].concat())).collect();
        deux.extend(feuilles.iter().map(|f| (f.0, vec![f.1])));
        deux.sort_by_key(|x| x.0);
        paquet = deux;
    }
    for p in paquet.iter().take(2 * feuilles.len() - 2) { for &s in &p.1 { l[s as usize] += 1; } }
    l
}

/// Les codes, déjà retournés pour l'écriture.
fn codes(l: &[u8]) -> Vec<u16> {
    let mut combien = [0u16; 17];
    for &n in l { combien[n as usize] += 1; }
    combien[0] = 0;
    let (mut c, mut suivant) = (0u16, [0u16; 17]);
    for n in 1..17 { c = (c + combien[n - 1]) << 1; suivant[n] = c; }
    l.iter().map(|&n| if n == 0 { 0 } else { let c = suivant[n as usize]; suivant[n as usize] += 1; c.reverse_bits() >> (16 - n as u32) }).collect()
}

fn bloc(b: &mut Bits, jetons: &[(u16, u16)], dernier: bool) {
    let (mut fl, mut fd) = (vec![0u32; 286], vec![0u32; 30]);
    for &(a, d) in jetons { if d == 0 { fl[a as usize] += 1; } else { fl[257 + rang(&LONG, a)] += 1; fd[rang(&LOIN, d)] += 1; } }
    fl[256] = 1;
    let (ll, ld) = (longueurs(&fl, 15), longueurs(&fd, 15));
    let (nl, nd) = (ll.iter().rposition(|&x| x > 0).unwrap().max(256) + 1, ld.iter().rposition(|&x| x > 0).unwrap_or(0) + 1);
    // Les longueurs elles-mêmes se répètent : on dit combien de fois.
    let tout: Vec<u8> = ll[..nl].iter().chain(&ld[..nd]).copied().collect();
    let (mut suite, mut i) = (vec![], 0);
    while i < tout.len() {
        let x = tout[i];
        let n = tout[i..].iter().take_while(|&&y| y == x).count();
        if x == 0 && n >= 3 { let k = n.min(138); suite.push(if k > 10 { (18u8, (k - 11) as u32, 7) } else { (17, (k - 3) as u32, 3) }); i += k; }
        else if n >= 4 { suite.push((x, 0, 0)); let k = (n - 1).min(6); suite.push((16, (k - 3) as u32, 2)); i += k + 1; }
        else { suite.push((x, 0, 0)); i += 1; }
    }
    let mut fc = vec![0u32; 19];
    for s in &suite { fc[s.0 as usize] += 1; }
    let lc = longueurs(&fc, 7);
    let nc = ORDRE.iter().rposition(|&o| lc[o] > 0).unwrap().max(3) + 1;
    b.mettre(dernier as u32 | 2 << 1, 3);
    b.mettre((nl - 257) as u32, 5); b.mettre((nd - 1) as u32, 5); b.mettre((nc - 4) as u32, 4);
    for &o in &ORDRE[..nc] { b.mettre(lc[o] as u32, 3); }
    let cc = codes(&lc);
    for &(s, x, n) in &suite { b.mettre(cc[s as usize] as u32, lc[s as usize] as u32); if n > 0 { b.mettre(x, n); } }
    let (cl, cd) = (codes(&ll), codes(&ld));
    for &(a, d) in jetons {
        if d == 0 { b.mettre(cl[a as usize] as u32, ll[a as usize] as u32); continue; }
        let (r, k) = (rang(&LONG, a), rang(&LOIN, d));
        b.mettre(cl[257 + r] as u32, ll[257 + r] as u32); b.mettre((a - LONG[r].0) as u32, LONG[r].1 as u32);
        b.mettre(cd[k] as u32, ld[k] as u32); b.mettre((d - LOIN[k].0) as u32, LOIN[k].1 as u32);
    }
    b.mettre(cl[256] as u32, ll[256] as u32);
}

fn adler(v: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for c in v.chunks(5552) { for &x in c { a += x as u32; b += a; } a %= 65521; b %= 65521; }
    b << 16 | a
}

/// Serre des octets, au format zlib : ce qui se répète ne s'écrit qu'une fois.
pub fn serrer(v: &[u8]) -> Vec<u8> {
    const FEN: usize = 32768;
    let mut b = Bits { v: vec![0x78, 0x9C], tas: 0, n: 0 };
    let (mut tete, mut avant) = (vec![-1i32; 1 << 15], vec![-1i32; FEN]);
    let cle = |i: usize| ((v[i] as u32 | (v[i + 1] as u32) << 8 | (v[i + 2] as u32) << 16).wrapping_mul(0x9E37_79B1) >> 17) as usize;
    let (mut jetons, mut i): (Vec<(u16, u16)>, usize) = (Vec::with_capacity(1 << 15), 0);
    while i < v.len() {
        let (mut long, mut loin) = (0, 0);
        if i + 3 <= v.len() {
            let max = (v.len() - i).min(258);
            let (mut j, mut essais) = (tete[cle(i)], 48);
            while j >= 0 && i - (j as usize) < FEN && essais > 0 {
                let k = j as usize;
                if long == 0 || v[k + long] == v[i + long] {
                    let n = v[k..k + max].iter().zip(&v[i..i + max]).take_while(|(a, b)| a == b).count();
                    if n > long { long = n; loin = i - k; if n == max { break; } }
                }
                j = avant[k % FEN]; essais -= 1;
            }
        }
        let pas = if long >= 3 && (long > 3 || loin < 4096) { jetons.push((long as u16, loin as u16)); long } else { jetons.push((v[i] as u16, 0)); 1 };
        for k in i..(i + pas).min(v.len().saturating_sub(2)) { let c = cle(k); avant[k % FEN] = tete[c]; tete[c] = k as i32; }
        i += pas;
        if jetons.len() >= 1 << 15 { bloc(&mut b, &jetons, false); jetons.clear(); }
    }
    bloc(&mut b, &jetons, true);
    b.finir();
    b.v.extend(adler(v).to_be_bytes());
    b.v
}

/// Rouvre ce que `serrer()` a écrit.
pub fn ouvrir(v: &[u8]) -> Option<Vec<u8>> {
    struct Lire<'a> { v: &'a [u8], i: usize, tas: u64, n: u32 }
    impl Lire<'_> {
        fn bits(&mut self, n: u32) -> Option<u32> {
            while self.n < n { self.tas |= (*self.v.get(self.i)? as u64) << self.n; self.i += 1; self.n += 8; }
            let x = (self.tas & ((1u64 << n) - 1)) as u32; self.tas >>= n; self.n -= n; Some(x)
        }
        fn signe(&mut self, t: &(Vec<u16>, [u16; 17])) -> Option<u16> {
            let (mut code, mut premier, mut rang) = (0i32, 0i32, 0i32);
            for n in 1..16 { code |= self.bits(1)? as i32; let c = t.1[n] as i32; if code - c < premier { return t.0.get((rang + code - premier) as usize).copied(); } rang += c; premier = (premier + c) << 1; code <<= 1; }
            None
        }
    }
    let table = |l: &[u8]| { let mut c = [0u16; 17]; for &n in l { if n > 0 { c[n as usize] += 1; } } let mut s: Vec<(u8, u16)> = l.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, &n)| (n, i as u16)).collect(); s.sort_unstable(); (s.into_iter().map(|x| x.1).collect::<Vec<u16>>(), c) };
    let mut b = Lire { v: v.get(2..)?, i: 0, tas: 0, n: 0 };
    let mut o: Vec<u8> = vec![];
    loop {
        let fin = b.bits(1)? == 1;
        if b.bits(2)? != 2 { return None; }
        let (nl, nd, nc) = (b.bits(5)? as usize + 257, b.bits(5)? as usize + 1, b.bits(4)? as usize + 4);
        let mut lc = [0u8; 19];
        for &k in &ORDRE[..nc] { lc[k] = b.bits(3)? as u8; }
        let tc = table(&lc);
        let mut l: Vec<u8> = vec![];
        while l.len() < nl + nd {
            match b.signe(&tc)? {
                16 => l.resize(l.len() + b.bits(2)? as usize + 3, *l.last()?),
                17 => l.resize(l.len() + b.bits(3)? as usize + 3, 0),
                18 => l.resize(l.len() + b.bits(7)? as usize + 11, 0),
                s => l.push(s as u8),
            }
        }
        let (tl, td) = (table(&l[..nl]), table(&l[nl..]));
        loop {
            let s = b.signe(&tl)? as usize;
            if s < 256 { o.push(s as u8); continue; }
            if s == 256 { break; }
            let (a, n) = *LONG.get(s - 257)?;
            let long = a as usize + b.bits(n as u32)? as usize;
            let (a, n) = *LOIN.get(b.signe(&td)? as usize)?;
            let loin = a as usize + b.bits(n as u32)? as usize;
            let d = o.len().checked_sub(loin)?;
            for k in 0..long { o.push(o[d + k]); }
        }
        if fin { return Some(o); }
    }
}

fn crc(v: &[u8]) -> u32 {
    const T: [u32; 256] = { let (mut t, mut i) = ([0u32; 256], 0); while i < 256 { let (mut c, mut k) = (i as u32, 0); while k < 8 { c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 }; k += 1; } t[i] = c; i += 1; } t };
    !v.iter().fold(!0, |c, &x| T[((c ^ x as u32) & 255) as usize] ^ (c >> 8))
}

/// Une image : trois octets par point, ligne après ligne.
pub fn png(l: usize, h: usize, rvb: &[u8]) -> Vec<u8> {
    debug_assert_eq!(rvb.len(), l * h * 3);
    // Chaque ligne s'écrit par différence avec ce qui l'entoure, de la façon qui laisse les plus petits nombres.
    let pas = l * 3;
    let mut lignes = Vec::with_capacity((pas + 1) * h);
    let zero = vec![0u8; pas];
    for y in 0..h {
        let (li, haut) = (&rvb[y * pas..][..pas], if y > 0 { &rvb[(y - 1) * pas..][..pas] } else { &zero[..] });
        let g = |i: usize| if i >= 3 { li[i - 3] } else { 0 };
        let hg = |i: usize| if i >= 3 { haut[i - 3] } else { 0 };
        let paeth = |a: u8, b: u8, c: u8| { let p = a as i32 + b as i32 - c as i32; let (x, y, z) = ((p - a as i32).abs(), (p - b as i32).abs(), (p - c as i32).abs()); if x <= y && x <= z { a } else if y <= z { b } else { c } };
        let (_, k, v) = (0..5u8).map(|k| {
            let v: Vec<u8> = (0..pas).map(|i| li[i].wrapping_sub(match k { 0 => 0, 1 => g(i), 2 => haut[i], 3 => ((g(i) as u16 + haut[i] as u16) / 2) as u8, _ => paeth(g(i), haut[i], hg(i)) })).collect();
            (v.iter().map(|&x| (x as i8).unsigned_abs() as u32).sum::<u32>(), k, v)
        }).min_by_key(|x| (x.0, x.1)).unwrap();
        lignes.push(k);
        lignes.extend(v);
    }
    let mut o = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut morceau = |nom: &[u8; 4], corps: &[u8]| { o.extend((corps.len() as u32).to_be_bytes()); let d = o.len(); o.extend(nom); o.extend(corps); let c = crc(&o[d..]); o.extend(c.to_be_bytes()); };
    morceau(b"IHDR", &[(l as u32).to_be_bytes().as_slice(), &(h as u32).to_be_bytes(), &[8, 2, 0, 0, 0]].concat());
    morceau(b"IDAT", &serrer(&lignes));
    morceau(b"IEND", &[]);
    o
}

/// Des octets en lettres, pour les glisser dans une page.
pub fn base64(v: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(v.len().div_ceil(3) * 4);
    for c in v.chunks(3) {
        let x = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 { o.push(if k <= c.len() { A[(x >> (18 - 6 * k)) as usize & 63] as char } else { '=' }); }
    }
    o
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::des::Cle;

    #[test]
    fn ce_qu_on_serre_se_rouvre_pareil() {
        let c = Cle::new(1, "octets", 0);
        let hasard: Vec<u8> = (0..70_000u64).map(|i| c.pour(i).n(256) as u8).collect();
        let texte: Vec<u8> = (0..90_000u64).map(|i| b"le roi est mort, vive le roi. "[(i % 30) as usize] + (c.pour(i / 400).n(3)) as u8).collect();
        for v in [vec![], vec![7], vec![0; 100_000], hasard, texte.clone()] { assert_eq!(ouvrir(&serrer(&v)).as_deref(), Some(v.as_slice()), "{} octets", v.len()); }
        assert!(serrer(&texte).len() * 8 < texte.len(), "{}", serrer(&texte).len());
        assert_eq!(base64(b"Orval"), "T3J2YWw=");
    }
}
