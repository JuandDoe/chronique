//! Générateur pseudo-aléatoire maison (xoshiro256**) : même graine, même monde, sur toute machine.

/// Une suite de nombres, toujours la même pour une même graine. Voir [la page sur le hasard](crate::wiki::hasard).
#[derive(Clone)]
pub struct Alea {
    s: [u64; 4],
}

impl Alea {
    pub fn new(graine: u64) -> Self {
        let mut x = graine;
        let mut suivant = || {
            x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        Alea { s: [suivant(), suivant(), suivant(), suivant()] }
    }

    pub fn brut(&mut self) -> u64 {
        let r = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        r
    }

    /// Entier entre a et b inclus.
    pub fn entre(&mut self, a: i64, b: i64) -> i64 {
        debug_assert!(a <= b);
        a + (self.brut() % ((b - a + 1) as u64)) as i64
    }

    pub fn i32(&mut self, a: i32, b: i32) -> i32 {
        self.entre(a as i64, b as i64) as i32
    }

    /// Vrai avec une probabilité de n sur dix mille.
    pub fn sur10k(&mut self, n: i32) -> bool {
        self.entre(0, 9999) < n as i64
    }

    /// Vrai avec une probabilité de n sur cent.
    pub fn pct(&mut self, n: i32) -> bool {
        self.sur10k(n * 100)
    }

    /// Valeur en cloche, entre 1 et 100, centrée sur 50.
    pub fn trait_(&mut self) -> i32 {
        ((self.i32(0, 100) + self.i32(0, 100) + self.i32(0, 100)) / 3).clamp(1, 100)
    }

    /// Un élément au hasard. La liste ne doit pas être vide.
    pub fn choix<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        let i = self.entre(0, v.len() as i64 - 1) as usize;
        &v[i]
    }
}
