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

pub struct Glaise { p: Vec<[f32; 3]>, n: Vec<[f32; 3]>, c: Vec<Teinte>, pub ou: Affine3A }

impl Default for Glaise { fn default() -> Self { Glaise { p: vec![], n: vec![], c: vec![], ou: Affine3A::IDENTITY } } }

impl Glaise {
    pub fn vide(&self) -> bool { self.p.is_empty() }
    /// Ce qui suit se pose là, tourné ainsi.
    pub fn aller(&mut self, ou: Vec3, tour: Quat) -> &mut Self { self.ou = Affine3A::from_rotation_translation(tour, ou); self }
    fn sommet(&mut self, p: Vec3, n: Vec3, c: Teinte) {
        self.p.push(self.ou.transform_point3(p).to_array());
        self.n.push(self.ou.transform_vector3(n).normalize_or(Vec3::Y).to_array());
        // Les couleurs s'écrivent comme on les voit, la lumière compte autrement.
        self.c.push([c[0].powf(2.2), c[1].powf(2.2), c[2].powf(2.2), c[3]]);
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
    /// Un tronc de cône debout : un fût, une tour, une robe, un toit pointu.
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
    pub fn maille(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.n).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.c)
    }
}
