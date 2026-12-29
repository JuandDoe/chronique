//! Le ciel : le froid qui vient du nord et de l'altitude, le vent qui porte la pluie, la perd sur les montagnes et n'en a plus pour la steppe.
//!
//! Repères : `Ciel::lever()` calcule la chaleur (degrés) et la pluie (millimètres par an) d'une année ordinaire, sur la grille des cases. `Biome::de()` dit ce qui pousse.

use super::des::{grille, relief as etages};
use super::{relief::Relief, Taille, PAS};

pub struct Ciel { pub l: usize, pub h: usize, pub chaud: Vec<f32>, pub pluie: Vec<f32> }

/// Ce qui couvre une terre où personne n'a encore rien fait.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, PartialOrd, Ord)]
#[repr(u8)]
pub enum Biome { #[default] Mer, Glace, Toundra, Taiga, Foret, Prairie, Steppe, Desert, Garrigue, Marais, Montagne }

impl Biome {
    pub const TOUS: [Biome; 11] = [Biome::Mer, Biome::Glace, Biome::Toundra, Biome::Taiga, Biome::Foret, Biome::Prairie, Biome::Steppe, Biome::Desert, Biome::Garrigue, Biome::Marais, Biome::Montagne];
    /// `z` : l'altitude ; `pente` : en mètres par kilomètre.
    pub fn de(z: f32, pente: f32, chaud: f32, pluie: f32) -> Biome {
        if z <= 0.0 { Biome::Mer }
        else if chaud < -5.0 { Biome::Glace }
        else if z > 1300.0 && pente > 60.0 || pente > 190.0 { Biome::Montagne }
        else if chaud < 0.5 { Biome::Toundra }
        else if chaud < 5.0 { if pluie > 330.0 { Biome::Taiga } else { Biome::Steppe } }
        else if pluie > 900.0 && pente < 1.6 && z < 45.0 { Biome::Marais }
        else if chaud < 14.0 { if pluie > 590.0 { Biome::Foret } else if pluie > 360.0 { Biome::Prairie } else if pluie > 190.0 { Biome::Steppe } else { Biome::Desert } }
        else if pluie > 860.0 { Biome::Foret } else if pluie > 390.0 { Biome::Garrigue } else if pluie > 220.0 { Biome::Steppe } else { Biome::Desert }
    }
    /// Ce qu'un paysan des premiers temps tire de cette terre, sur cent.
    pub fn rend(self) -> i32 { match self { Biome::Mer | Biome::Glace => 0, Biome::Toundra => 5, Biome::Taiga => 26, Biome::Foret => 72, Biome::Prairie => 100, Biome::Steppe => 24, Biome::Desert => 3, Biome::Garrigue => 66, Biome::Marais => 34, Biome::Montagne => 8 } }
    /// Le temps qu'on met à le traverser à pied, sur cent. La plaine ouverte fait cent.
    pub fn marche(self) -> i32 { match self { Biome::Mer => 0, Biome::Glace => 420, Biome::Toundra => 170, Biome::Taiga => 190, Biome::Foret => 150, Biome::Prairie => 100, Biome::Steppe => 95, Biome::Desert => 210, Biome::Garrigue => 115, Biome::Marais => 260, Biome::Montagne => 340 } }
}

/// Le vent traverse la carte, se charge sur la mer et se vide sur la terre. `cote` : d'où il souffle (0 ouest, 1 sud, 2 est).
fn souffler(l: usize, h: usize, z: &[f32], chaud: &[f32], cote: usize) -> Vec<f32> {
    let (long, large) = if cote == 1 { (h, l) } else { (l, h) };
    let place = |k: usize, j: usize| match cote { 0 => j * l + k, 1 => (h - 1 - k) * l + j, _ => j * l + (l - 1 - k) };
    let (mut m, mut pluie) = (vec![0.7f32; large], vec![0f32; l * h]);
    for k in 0..long {
        let v = m.clone();
        for j in 0..large {
            m[j] = v[j] * 0.6 + v[j.saturating_sub(1)] * 0.2 + v[(j + 1).min(large - 1)] * 0.2;
            let i = place(k, j);
            if z[i] <= 0.0 { m[j] += ((0.45 + chaud[i] * 0.035).clamp(0.15, 1.35) - m[j]) * 0.05; pluie[i] = m[j] * 0.0105; continue; }
            let monte = z[i] - if k > 0 { z[place(k - 1, j)].max(0.0) } else { 0.0 };
            let part = (0.0095 + if monte > 0.0 { monte * 0.00042 } else { monte * 0.00003 }).clamp(0.003, 0.30);
            pluie[i] = m[j] * part;
            m[j] -= m[j] * part * 0.72;
        }
    }
    pluie
}

fn etaler(l: usize, h: usize, v: &[f32], fois: usize) -> Vec<f32> {
    let mut v = v.to_vec();
    for _ in 0..fois {
        let a = v.clone();
        v = grille(l, h, |x, y| { let (mut s, mut n) = (0.0, 0.0); for b in y.saturating_sub(1)..(y + 2).min(h) { for c in x.saturating_sub(1)..(x + 2).min(l) { s += a[b * l + c]; n += 1.0; } } s / n });
    }
    v
}

impl Ciel {
    pub fn lever(graine: u64, t: Taille, r: &Relief) -> Ciel {
        let (l, h) = (r.l / PAS, r.h / PAS);
        let g = super::des::Cle::new(graine, "ciel", 0).pour(0).brut();
        let z = grille(l, h, |x, y| { let mut s = 0.0; for b in 0..PAS { for a in 0..PAS { s += r.a(x * PAS + a, y * PAS + b); } } s / (PAS * PAS) as f32 });
        let (nord, sud) = match t { Taille::Royaume => (3.5, 12.5), Taille::Continent => (-1.5, 21.0), Taille::Monde => (-12.0, 27.0) };
        let mer = grille(l, h, |x, y| nord + (sud - nord) * (y as f32 / h as f32) + 1.6 * etages(g, x as f32 / 60.0, y as f32 / 60.0, 3));
        let chaud: Vec<f32> = (0..l * h).map(|i| mer[i] - z[i].max(0.0) * 0.0060).collect();
        let (o, s, e) = (souffler(l, h, &z, &mer, 0), souffler(l, h, &z, &mer, 1), souffler(l, h, &z, &mer, 2));
        // Au nord le vent vient de l'ouest ; au sud, de l'est et du large.
        let v: Vec<f32> = (0..l * h).map(|i| { let k = (i / l) as f32 / h as f32; o[i] * (0.86 - 0.44 * k) + s[i] * 0.28 + e[i] * 0.34 * k }).collect();
        let v = etaler(l, h, &v, 3);
        let grain = grille(l, h, |x, y| 1.0 + 0.28 * etages(g ^ 7, x as f32 / 34.0, y as f32 / 34.0, 4));
        let echelle = match t { Taille::Royaume => 92_000.0, _ => 116_000.0 };
        Ciel { l, h, chaud, pluie: (0..l * h).map(|i| (v[i] * echelle * grain[i]).min(3200.0)).collect() }
    }
}
