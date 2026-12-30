//! La carte : la terre vue par ceux qui y marchent et la labourent, en cases de quatre kilomètres. Et de quoi la peindre.
//!
//! Repères : `Carte::dresser()` enchaîne relief, ciel et eaux. `Case` dit ce qu'une terre nourrit (`nourrit`), ce qu'elle coûte à traverser (`marche`) et ce qu'elle cache (`mine`). `peindre()` rend l'image, au kilomètre près.

use super::climat::{Biome, Ciel};
use super::des::{brasser, bruit, grille, Cle};
use super::eaux::{Eaux, PORTEUR, RUISSEAU};
use super::relief::{Ebauche, Relief};
use super::{Taille, PAS};

/// Combien de gens on serre sur la même terre. À 2,5, un village tous les six kilomètres, et des armées de quarante mille hommes ; le temps de calcul suit.
pub const SERRE: f32 = 2.5;

/// Ce que la terre cache.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, PartialOrd, Ord)]
#[repr(u8)]
pub enum Sous { #[default] Rien, Or, Fer, Sel, Houille, Cuivre }

#[derive(Clone, Copy, Default, Debug)]
pub struct Case {
    pub z: i16,
    /// En mètres par kilomètre.
    pub pente: u16,
    pub biome: Biome,
    /// Combien de gens cette terre nourrit, une année ordinaire, avec les outils des premiers temps.
    pub nourrit: u16,
    /// Ce qu'il en coûte de la traverser, sur cent. Zéro : la mer.
    pub marche: u16,
    /// Le débit du fleuve qui y passe, en mètres cubes par seconde.
    pub fleuve: u16,
    pub cote: bool,
    pub lac: bool,
    pub chaud: i8,
    pub pluie: u16,
    pub mine: Sous,
}

impl Case {
    pub fn terre(&self) -> bool { self.marche > 0 }
    pub fn mer(&self) -> bool { self.marche == 0 }
    pub fn navigable(&self) -> bool { self.fleuve as f32 >= PORTEUR || self.lac }
}

pub struct Carte {
    pub taille: Taille,
    /// En cases.
    pub l: usize,
    pub h: usize,
    pub cases: Vec<Case>,
    pub relief: Relief,
    pub ciel: Ciel,
    pub eaux: Eaux,
    /// Chaque terre d'un seul tenant a son numéro, de la plus grande à la plus petite. La mer : 0.
    pub ile: Vec<u16>,
}

impl Carte {
    pub fn dresser(graine: u64, taille: Taille) -> Carte { Carte::dresser_devant(graine, taille, None) }
    /// La même carte, sous les yeux de quelqu'un (`naissance.rs`).
    pub fn dresser_devant(graine: u64, taille: Taille, voir: Option<&mut dyn FnMut(Ebauche)>) -> Carte {
        let mut relief = Relief::sculpter_devant(graine, taille, voir);
        let ciel = Ciel::lever(graine, taille, &relief);
        let eaux = Eaux::couler(graine, taille, &mut relief, &ciel);
        let (l, h) = (ciel.l, ciel.h);
        let g = Cle::new(graine, "sol", 0).des().brut();
        let cases: Vec<Case> = grille(l, h, |x, y| {
            let (mut terre, mut z, mut haut, mut bas, mut fleuve, mut lac) = (0, 0.0, f32::MIN, f32::MAX, 0f32, 0);
            for b in 0..PAS { for a in 0..PAS {
                let i = (y * PAS + b) * relief.l + x * PAS + a;
                if relief.z[i] <= 0.0 { continue; }
                terre += 1; z += relief.z[i]; haut = haut.max(relief.z[i]); bas = bas.min(relief.z[i]); fleuve = fleuve.max(eaux.debit[i]); lac += (eaux.lac[i] > 0) as usize;
            } }
            let tout = PAS * PAS;
            if terre * 3 < tout { return Case { cote: terre > 0, ..Case::default() }; }
            let (z, pente, k) = (z / terre as f32, (haut - bas) / PAS as f32, y * l + x);
            let (chaud, pluie) = (ciel.chaud[k], ciel.pluie[k]);
            let biome = Biome::de(z, pente, chaud, pluie);
            let cote = terre < tout || [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().any(|d| { let (a, b) = (((x * PAS + PAS / 2) as i32 + d.0 * PAS as i32).clamp(0, relief.l as i32 - 1), ((y * PAS + PAS / 2) as i32 + d.1 * PAS as i32).clamp(0, relief.h as i32 - 1)); relief.a(a as usize, b as usize) <= 0.0 });
            // La bonne terre se trouve par poches ; les vallées gardent la leur.
            let sol = 0.72 + 0.62 * bruit(g, x as f32 / 7.0, y as f32 / 7.0) + 0.35 * bruit(g ^ 1, x as f32 / 23.0, y as f32 / 23.0);
            let doux = (1.25 - pente / 75.0).clamp(0.06, 1.0);
            let vallee = if fleuve > PORTEUR { 1.7 } else if fleuve > RUISSEAU * 2.0 { 1.3 } else { 1.0 };
            let arrose = if matches!(biome, Biome::Steppe | Biome::Desert) && fleuve > PORTEUR { 90.0 } else { 0.0 };
            let part = terre as f32 / tout as f32 * (1.0 - lac as f32 / tout as f32);
            let nourrit = (((biome.rend() as f32 * 1.75 * sol.clamp(0.25, 1.5) * doux * vallee) + arrose) * part + if cote { 16.0 } else { 0.0 } + if lac > 0 { 12.0 } else { 0.0 }).clamp(0.0, 420.0) * SERRE;
            let marche = (biome.marche() as f32 + pente * 1.1).min(900.0);
            Case { z: z as i16, pente: pente as u16, biome, nourrit: nourrit as u16, marche: (marche as u16).max(1), fleuve: fleuve.min(60_000.0) as u16, cote, lac: lac * 2 > tout, chaud: chaud as i8, pluie: pluie as u16, mine: Sous::Rien }
        });
        let ile = iles(l, h, &cases);
        let mut c = Carte { taille, l, h, cases, relief, ciel, eaux, ile };
        c.enfouir(graine);
        c
    }

    /// Les mines : l'or et le cuivre dans la montagne, le fer dans les collines, la houille sous les plaines, le sel où la mer s'est retirée.
    fn enfouir(&mut self, graine: u64) {
        let cle = Cle::new(graine, "mines", 0);
        let k = match self.taille { Taille::Royaume => 1, Taille::Continent => 6, Taille::Monde => 18 };
        for (n, (quoi, combien)) in [(Sous::Or, 3), (Sous::Fer, 9), (Sous::Sel, 5), (Sous::Houille, 4), (Sous::Cuivre, 5)].into_iter().enumerate() {
            let (mut poses, mut essai) = (0, 0u64);
            while poses < combien * k && essai < 400_000 {
                let mut d = cle.pour2(n as u64, essai);
                essai += 1;
                let i = d.n(self.cases.len() as u32) as usize;
                let c = &self.cases[i];
                let bon = c.terre() && c.mine == Sous::Rien && c.chaud > -4 && match quoi { Sous::Or => c.z > 450 && c.pente > 45, Sous::Cuivre => c.z > 250 && c.pente > 25, Sous::Fer => c.z > 90 && c.pente > 8, Sous::Houille => c.z < 420 && c.pente < 40, _ => c.cote || c.pluie < 400 };
                if bon { self.cases[i].mine = quoi; poses += 1; }
            }
        }
    }

    pub fn a(&self, x: usize, y: usize) -> &Case { &self.cases[y * self.l + x] }
    pub fn ou(&self, i: usize) -> (i32, i32) { ((i % self.l) as i32, (i / self.l) as i32) }
    /// À vol d'oiseau, en kilomètres.
    pub fn distance(&self, a: usize, b: usize) -> i32 { let ((x, y), (u, v)) = (self.ou(a), self.ou(b)); ((((x - u) * (x - u) + (y - v) * (y - v)) as f32).sqrt() * PAS as f32) as i32 }
    /// Combien de gens toute cette terre nourrirait, avec les outils des premiers temps.
    pub fn nourrit(&self) -> u64 { self.cases.iter().map(|c| c.nourrit as u64).sum() }

    /// L'image du monde, au kilomètre près, comme avant les hommes. Sans `soleil`, rien n'a d'ombre : c'est à celui qui la pose sur du relief de l'éclairer.
    pub fn peindre(&self, soleil: bool) -> Vec<u8> {
        let (r, l, h) = (&self.relief, self.relief.l, self.relief.h);
        let teinte = |b: Biome| -> [f32; 3] { match b { Biome::Mer => [70.0, 110.0, 130.0], Biome::Glace => [232.0, 236.0, 238.0], Biome::Toundra => [156.0, 152.0, 122.0], Biome::Taiga => [74.0, 98.0, 78.0], Biome::Foret => [92.0, 118.0, 66.0], Biome::Prairie => [150.0, 160.0, 92.0], Biome::Steppe => [184.0, 170.0, 112.0], Biome::Desert => [212.0, 188.0, 138.0], Biome::Garrigue => [158.0, 152.0, 88.0], Biome::Marais => [102.0, 118.0, 88.0], Biome::Montagne => [134.0, 122.0, 106.0] } };
        let z = |x: usize, y: usize| r.a(x.min(l - 1), y.min(h - 1));
        let lignes: Vec<[u8; 3]> = grille(l, h, |x, y| {
            let (i, v) = (y * l + x, z(x, y));
            let grain = (brasser(i as u64) & 255) as f32 / 255.0 - 0.5;
            if v <= 0.0 {
                let k = (1.0 + v / 2600.0).clamp(0.0, 1.0);
                let k = k * k * k;
                let ecume = if [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().any(|d| z((x as i32 + d.0).max(0) as usize, (y as i32 + d.1).max(0) as usize) > 0.0) { 16.0 } else { 0.0 };
                return [26.0 + 62.0 * k, 54.0 + 76.0 * k, 78.0 + 66.0 * k].map(|c| (c + ecume + grain * 3.0).clamp(0.0, 255.0) as u8);
            }
            let (cx, cy) = (x as f32 / PAS as f32 - 0.5, y as f32 / PAS as f32 - 0.5);
            let lit = |t: &[f32]| { let (a, b) = (cx.clamp(0.0, self.l as f32 - 1.001), cy.clamp(0.0, self.h as f32 - 1.001)); let (p, q) = (a as usize, b as usize); let (u, w) = (a - p as f32, b - q as f32); let k = q * self.l + p; (t[k] * (1.0 - u) + t[k + 1] * u) * (1.0 - w) + (t[k + self.l] * (1.0 - u) + t[k + self.l + 1] * u) * w };
            if self.eaux.lac[i] > 0 { return [76.0, 118.0, 138.0].map(|c: f32| (c + grain * 4.0) as u8); }
            let k = ((y / PAS).min(self.h - 1)) * self.l + (x / PAS).min(self.l - 1);
            // La lisière d'un biome n'est pas une ligne : on tremble un peu.
            let tremble = bruit(77, x as f32 / 6.0, y as f32 / 6.0) + 0.6 * grain;
            let chaud = lit(&self.ciel.chaud) + self.cases[k].z.max(0) as f32 * 0.006 - v * 0.006 + tremble * 0.9;
            let pluie = lit(&self.ciel.pluie) * (1.0 + tremble * 0.10);
            let pente = ((z(x + 1, y) - z(x.saturating_sub(1), y)).abs() + (z(x, y + 1) - z(x, y.saturating_sub(1))).abs()) / 2.0;
            let b = Biome::de(v, pente, chaud, pluie);
            let mut c = teinte(b);
            // Les bois moutonnent, le reste est plus uni.
            let bosse = match b { Biome::Foret | Biome::Taiga => bruit(5, x as f32 / 2.1, y as f32 / 2.1) * 17.0 + grain * 15.0, Biome::Montagne | Biome::Glace => grain * 9.0, _ => bruit(6, x as f32 / 9.0, y as f32 / 9.0) * 7.0 + grain * 6.0 };
            let debit = self.eaux.debit[i];
            let ombre = (1.0 + (z(x, y) - z(x.saturating_sub(1), y.saturating_sub(1)) + (z(x + 1, y + 1) - z(x, y)) * 0.6) / (90.0 + v * 0.10) * 0.9).clamp(0.42, 1.42);
            for q in &mut c { *q = (*q + bosse) * if soleil { ombre } else { 1.0 }; }
            if debit > RUISSEAU { let k = (0.35 + (debit / 260.0).min(1.0) * 0.6).min(0.95); for (q, e) in c.iter_mut().zip([70.0, 112.0, 134.0]) { *q = *q * (1.0 - k) + e * k; } }
            c.map(|q| q.clamp(0.0, 255.0) as u8)
        });
        // Les grands fleuves débordent sur les points d'à côté.
        let mut o: Vec<u8> = lignes.iter().flatten().copied().collect();
        for i in 0..l * h { if self.eaux.debit[i] > 700.0 && r.z[i] > 0.0 { for j in [i + 1, i + l] { if j < l * h && r.z[j] > 0.0 { for (q, e) in [70u16, 112, 134].into_iter().enumerate() { let p = &mut o[j * 3 + q]; *p = ((*p as u16 + e * 3) / 4) as u8; } } } } }
        o
    }
}

fn iles(l: usize, h: usize, cases: &[Case]) -> Vec<u16> {
    let (mut o, mut v) = (vec![0usize; l * h], vec![]);
    for i in 0..l * h {
        if cases[i].mer() || o[i] > 0 { continue; }
        v.push((0usize, v.len() + 1));
        let n = v.len();
        let mut pile = vec![i];
        o[i] = n;
        while let Some(j) = pile.pop() { v[n - 1].0 += 1; for (k, _) in super::relief::autour(l, h, j) { if cases[k].terre() && o[k] == 0 { o[k] = n; pile.push(k); } } }
    }
    v.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut rang = vec![0u16; v.len() + 1];
    for (k, x) in v.iter().enumerate() { rang[x.1] = (k + 1).min(65_535) as u16; }
    o.into_iter().map(|n| rang[n]).collect()
}
