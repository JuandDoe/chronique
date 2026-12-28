//! La pâte à modeler : des triangles de couleur, posés l'un après l'autre, qui finissent en un seul maillage.

use bevy::{asset::RenderAssetUsages, math::Affine3A, mesh::PrimitiveTopology, prelude::*};

/// Rouge, vert, bleu, puis ce que la matière en fait : moins de 1, ça ploie au vent ; plus de 1, ça éclaire.
pub type Teinte = [f32; 4];

pub const fn rvb(h: u32) -> Teinte { [((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0] }
pub fn eclairer(c: Teinte, k: f32) -> Teinte { [c[0] * k, c[1] * k, c[2] * k, c[3]] }
pub fn meler(a: Teinte, b: Teinte, t: f32) -> Teinte { [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0)) }
pub fn avec(c: Teinte, a: f32) -> Teinte { [c[0], c[1], c[2], a] }
/// Un nombre entre 0 et 1, toujours le même pour les mêmes trois. L'image n'emprunte rien au hasard du monde.
pub fn sort(x: i32, y: i32, n: i32) -> f32 {
    let mut k = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ (n as u32).wrapping_mul(0xC2B2_AE3D);
    k = (k ^ (k >> 15)).wrapping_mul(0x2C1B_3C6D);
    k = (k ^ (k >> 12)).wrapping_mul(0x297A_2D39);
    ((k ^ (k >> 15)) & 0xFFFF) as f32 / 65536.0
}

/// Un gros pixel sur un mur qui nous fait face, en mètres : la vue de biais écrase la hauteur.
pub const PX: f32 = 1.0 / super::CASE_EN_PIXELS;
pub const PY: f32 = PX / super::HAUT;
/// Et le même, posé par terre : la vue de biais écrase aussi la profondeur.
pub const PZ: f32 = PX / super::SOL;

/// La peau d'une matière, que `matiere.wesl` peint au pixel près. À partir du chaume, on compte depuis le bas de `pente`.
/// `Peinte` : c'est déjà un dessin, il n'y a rien à ombrer. `Flamme` : elle danse. `Roc` : la pente en dit le dos, où la mousse prend. `Panache` : une fumée qui monte.
/// `Onde` : c'est de l'eau, plus claire à mesure que le rouge approche de 1, qui est la rive, et plus trouble à mesure que le vert monte.
/// `Ecorce` : du bois sur pied, qui reste debout quand les feuilles s'écartent devant celui qu'on suit. `Clairseme` : un feuillage dont il manque des bouquets, au printemps et à l'automne.
#[derive(Clone, Copy, PartialEq)]
pub enum Peau { Unie, Paille, BoisDebout, BoisCouche, Crepi, Taillee, Moellons, Feuillage, Chaume, Tuile, Ardoise, Bardeau, Sapin, Epis, Peinte, Flamme, Onde, Roc, Panache, Ecorce, Clairseme }

pub struct Glaise { p: Vec<[f32; 3]>, n: Vec<[f32; 3]>, c: Vec<Teinte>, uv: Vec<[f32; 2]>, pub ou: Affine3A, peau: Peau,
    /// Plus personne pour entretenir le feu : les flammes ne se dessinent pas.
    pub eteint: bool,
    /// D'où l'on compte les rangs d'un toit, et vers où ils montent.
    pub pente: (Vec3, Vec3) }

impl Default for Glaise { fn default() -> Self { Glaise { p: vec![], n: vec![], c: vec![], uv: vec![], ou: Affine3A::IDENTITY, peau: Peau::Unie, eteint: false, pente: (Vec3::ZERO, Vec3::Y) } } }

impl Glaise {
    pub fn vide(&self) -> bool { self.p.is_empty() }
    pub fn triangles(&self) -> impl Iterator<Item = [Vec3; 3]> { self.p.as_chunks::<3>().0.iter().map(|t| t.map(Vec3::from)) }
    /// Ce qui suit est fait de cela.
    pub fn en(&mut self, p: Peau) -> &mut Self { self.peau = p; self }
    /// Ce qui suit, tourné et déplacé, sans perdre l'endroit où l'on était.
    pub fn sous(&mut self, ou: Vec3, tour: Quat, f: impl FnOnce(&mut Glaise)) { let avant = self.ou; self.ou = avant * Affine3A::from_rotation_translation(tour, ou); f(self); self.ou = avant; }
    /// Ce qui suit se pose là, tourné ainsi.
    pub fn aller(&mut self, ou: Vec3, tour: Quat) -> &mut Self { self.ou = Affine3A::from_rotation_translation(tour, ou); self }
    fn sommet(&mut self, p: Vec3, n: Vec3, c: Teinte) {
        self.p.push(self.ou.transform_point3(p).to_array());
        self.n.push(self.ou.transform_vector3(n).normalize_or(Vec3::Y).to_array());
        // Les couleurs s'écrivent comme on les voit, la lumière compte autrement.
        self.c.push([c[0].powf(2.2), c[1].powf(2.2), c[2].powf(2.2), c[3]]);
        self.uv.push([self.peau as u8 as f32, (p - self.pente.0).dot(self.pente.1)]);
    }
    pub fn tri(&mut self, a: Vec3, b: Vec3, d: Vec3, c: Teinte) { let n = (b - a).cross(d - a); for p in [a, b, d] { self.sommet(p, n, c); } }
    /// Un triangle éclairé comme s'il regardait par là : l'herbe et les feuilles.
    pub fn feuille(&mut self, a: Vec3, b: Vec3, d: Vec3, n: Vec3, c: [Teinte; 3]) { for (p, c) in [a, b, d].into_iter().zip(c) { self.sommet(p, n, c); } }
    pub fn quad(&mut self, a: Vec3, b: Vec3, d: Vec3, e: Vec3, c: Teinte) { self.tri(a, b, d, c); self.tri(a, d, e, c); }
    /// Une boîte, par son milieu et ses dimensions.
    pub fn boite(&mut self, m: Vec3, t: Vec3, c: Teinte) {
        let h = t / 2.0;
        let v = |x: f32, y: f32, z: f32| m + Vec3::new(x, y, z) * h;
        self.quad(v(-1.0, -1.0, 1.0), v(1.0, -1.0, 1.0), v(1.0, 1.0, 1.0), v(-1.0, 1.0, 1.0), c);
        self.quad(v(1.0, -1.0, -1.0), v(-1.0, -1.0, -1.0), v(-1.0, 1.0, -1.0), v(1.0, 1.0, -1.0), c);
        self.quad(v(1.0, -1.0, 1.0), v(1.0, -1.0, -1.0), v(1.0, 1.0, -1.0), v(1.0, 1.0, 1.0), c);
        self.quad(v(-1.0, -1.0, -1.0), v(-1.0, -1.0, 1.0), v(-1.0, 1.0, 1.0), v(-1.0, 1.0, -1.0), c);
        self.quad(v(-1.0, 1.0, 1.0), v(1.0, 1.0, 1.0), v(1.0, 1.0, -1.0), v(-1.0, 1.0, -1.0), c);
        self.quad(v(-1.0, -1.0, -1.0), v(1.0, -1.0, -1.0), v(1.0, -1.0, 1.0), v(-1.0, -1.0, 1.0), c);
    }
    /// Ce qu'on voit d'une boîte posée contre un mur : sa face et son dessus.
    pub fn plaque(&mut self, m: Vec3, t: Vec3, c: Teinte) {
        let v = |x: f32, y: f32, z: f32| m + Vec3::new(x, y, z) * t / 2.0;
        self.quad(v(-1.0, -1.0, 1.0), v(1.0, -1.0, 1.0), v(1.0, 1.0, 1.0), v(-1.0, 1.0, 1.0), c);
        self.quad(v(-1.0, 1.0, 1.0), v(1.0, 1.0, 1.0), v(1.0, 1.0, -1.0), v(-1.0, 1.0, -1.0), c);
    }
    /// Un dessin sur un pan debout qui nous fait face, pixel par pixel depuis le haut à gauche. `ou` est le milieu de son pied.
    pub fn dessin(&mut self, ou: Vec3, (l, h): (i32, i32), f: impl Fn(i32, i32) -> Option<Teinte>) {
        let coin = ou - Vec3::X * l as f32 * PX / 2.0;
        for j in 0..h { let mut i = 0; while i < l {
            let (c, d) = (f(i, j), i);
            while i < l && f(i, j) == c { i += 1; }
            let v = |x: i32, y: i32| coin + Vec3::new(x as f32 * PX, (h - y) as f32 * PY, 0.0);
            if let Some(c) = c { self.quad(v(d, j + 1), v(i, j + 1), v(i, j), v(d, j), c); }
        } }
    }
    /// Le même, écrit en toutes lettres ; le point laisse voir ce qui est derrière.
    pub fn motif(&mut self, ou: Vec3, lignes: &[&str], ton: impl Fn(char) -> Teinte) {
        let l: Vec<Vec<char>> = lignes.iter().map(|l| l.chars().collect()).collect();
        self.dessin(ou, (l.iter().map(Vec::len).max().unwrap_or(0) as i32, l.len() as i32), |i, j| l[j as usize].get(i as usize).filter(|c| **c != '.').map(|c| ton(*c)));
    }
    /// Un dessin posé à plat, vu d'en haut : un tapis, un plateau. `ou` est le milieu de son bord du fond.
    pub fn nappe(&mut self, ou: Vec3, (l, h): (i32, i32), f: impl Fn(i32, i32) -> Option<Teinte>) {
        let coin = ou - Vec3::X * l as f32 * PX / 2.0;
        for j in 0..h { let mut i = 0; while i < l {
            let (c, d) = (f(i, j), i);
            while i < l && f(i, j) == c { i += 1; }
            let v = |x: i32, y: i32| coin + Vec3::new(x as f32 * PX, 0.0, y as f32 * PZ);
            if let Some(c) = c { self.quad(v(d, j + 1), v(i, j + 1), v(i, j), v(d, j), c); }
        } }
    }
    /// Une flamme de `l` pixels sur `h`, posée par son pied, que `matiere.wesl` fait danser. Une lampe de nuit ne brûle que le soir.
    pub fn flamme(&mut self, ou: Vec3, taille: (i32, i32), nuit: bool) {
        let ici = self.ou.transform_point3(ou) * 16.0;
        if !self.eteint { self.langue(ou, taille, if nuit { 1.5 } else { 6.0 }, sort(ici.x as i32, ici.z as i32, 71)); }
    }
    /// La même, dont on choisit le pas : deux flammes de même graine dansent ensemble.
    pub fn langue(&mut self, ou: Vec3, (l, h): (i32, i32), quand: f32, graine: f32) {
        let (d, m) = (l as f32 * PX / 2.0, h as f32 * PY);
        let avant = (self.peau, self.pente);
        (self.peau, self.pente) = (Peau::Flamme, (ou, Vec3::Y / m));
        // Le rouge dit où l'on est en travers, le vert laquelle c'est, l'opacité quand elle brûle.
        let [a, b, c, e] = [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y): (f32, f32)| (ou + Vec3::new(x * d, y * m, 0.0), [(x + 1.0) / 2.0, graine, 0.0, quand]));
        self.feuille(a.0, b.0, c.0, Vec3::Z, [a.1, b.1, c.1]);
        self.feuille(a.0, c.0, e.0, Vec3::Z, [a.1, c.1, e.1]);
        (self.peau, self.pente) = avant;
    }
    /// Le pan où `matiere.wesl` peint un panache, que le vent emporte vers la droite : `SOUCHE` mètres à gauche de son pied, puis tout ce qu'il lui faut.
    pub fn panache(&mut self, ou: Vec3, graine: f32, noir: bool) {
        const SOUCHE: f32 = 0.9;
        let (l, h) = (6.4, 6.0);
        (self.peau, self.pente) = (Peau::Panache, (ou, Vec3::Y / h));
        let [a, b, c, e] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y): (f32, f32)| (ou + Vec3::new(x * l - SOUCHE, y * h, 0.0), [x, graine, noir as i32 as f32, 1.0]));
        self.feuille(a.0, b.0, c.0, Vec3::Z, [a.1, b.1, c.1]);
        self.feuille(a.0, c.0, e.0, Vec3::Z, [a.1, c.1, e.1]);
        self.en(Peau::Unie);
    }
    /// Une tour ou un toit pointu à pans francs : chaque pan prend la lumière d'un bloc, et compte ses rangs depuis le bas.
    pub fn pans(&mut self, bas: Vec3, r0: f32, r1: f32, h: f32, cotes: u32, c: Teinte) {
        let v = |k: u32, r: f32, y: f32| { let a = (k as f32 + 0.5) / cotes as f32 * std::f32::consts::TAU; bas + Vec3::new(a.sin() * r, y, a.cos() * r) };
        for k in 0..cotes {
            let (a, b, d, e) = (v(k, r0, 0.0), v(k + 1, r0, 0.0), v(k + 1, r1, h), v(k, r1, h));
            let pied = (a + b) / 2.0;
            self.pente = (pied, ((d + e) / 2.0 - pied).normalize());
            if r1 > 0.01 { self.quad(a, b, d, e, c); self.tri(bas + Vec3::Y * h, e, d, c); } else { self.tri(a, b, d, c); }
        }
    }
    /// Un tronc de cône debout : un fût, une robe, une branche.
    pub fn fut(&mut self, bas: Vec3, r0: f32, r1: f32, h: f32, cotes: u32, c: Teinte) { self.fut_ovale(bas, Vec2::splat(r0), Vec2::splat(r1), h, cotes, c); }
    pub fn fut_ovale(&mut self, bas: Vec3, r0: Vec2, r1: Vec2, h: f32, cotes: u32, c: Teinte) {
        let v = |k: u32, r: Vec2, y: f32| { let a = (k as f32 + 0.5) / cotes as f32 * std::f32::consts::TAU; bas + Vec3::new(a.sin() * r.x, y, a.cos() * r.y) };
        let pente = (r0.x - r1.x) / h;
        for k in 0..cotes {
            let (a, b, d, e) = (v(k, r0, 0.0), v(k + 1, r0, 0.0), v(k + 1, r1, h), v(k, r1, h));
            let n = |k: u32| { let a = (k as f32 + 0.5) / cotes as f32 * std::f32::consts::TAU; Vec3::new(a.sin(), pente, a.cos()) };
            for (p, m) in [(a, k), (b, k + 1), (d, k + 1), (a, k), (d, k + 1), (e, k)] { self.sommet(p, n(m), c); }
            if r1.x > 0.01 { self.tri(bas + Vec3::Y * h, e, d, c); }
        }
    }
    /// Une boule, ou un œuf.
    pub fn boule(&mut self, m: Vec3, r: Vec3, c: Teinte) {
        const L: u32 = 10;
        const H: u32 = 6;
        let v = |i: u32, j: u32| { let (a, b) = (i as f32 / L as f32 * std::f32::consts::TAU, j as f32 / H as f32 * std::f32::consts::PI); Vec3::new(b.sin() * a.sin(), b.cos(), b.sin() * a.cos()) };
        for j in 0..H { for i in 0..L { for (i, j) in [(i, j), (i, j + 1), (i + 1, j + 1), (i, j), (i + 1, j + 1), (i + 1, j)] { let n = v(i, j); self.sommet(m + n * r, n / r, c); } } }
    }
    /// Ce que le feu en laisse : du charbon, qui garde ses clairs et ses ombres.
    pub fn noircir(&mut self) { for c in &mut self.c { let gris = c[0] * 0.3 + c[1] * 0.6 + c[2] * 0.1; for (v, k) in c.iter_mut().zip([0.150, 0.118, 0.125]) { *v = (*v * 0.35 + gris * 0.65) * k + 0.004; } } }
    pub fn maille(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.n).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.c).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
    }
}
