//! Le sol du village, peint une fois pour toutes dans une seule image.

use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use chronique::{bulle::{pieces::Meuble, plan::*}, modele::Terrain};

/// Pixels par mètre dans l'image.
const FIN: i32 = 16;
const TAILLE: i32 = COTE * FIN;
type Teinte = [f32; 3];

pub fn hachage(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    ((n ^ (n >> 15)) & 0xFFFF) as f32 / 65535.0
}

/// Un bruit doux, entre 0 et 1. `pas` est la taille des taches.
fn bruit(x: f32, y: f32, pas: f32) -> f32 {
    let (x, y) = (x / pas, y / pas);
    let (i, j) = (x.floor(), y.floor());
    let doux = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (doux(x - i), doux(y - j));
    let h = |a, b| hachage(i as i32 + a, j as i32 + b);
    let (haut, bas) = (h(0, 0) + (h(1, 0) - h(0, 0)) * u, h(0, 1) + (h(1, 1) - h(0, 1)) * u);
    haut + (bas - haut) * v
}

fn meler(a: Teinte, b: Teinte, t: f32) -> Teinte { [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0)) }
fn eclairer(a: Teinte, k: f32) -> Teinte { a.map(|c| c * k) }

/// Un morceau d'image : son coin et sa taille en pixels, dans le repère du plan. La quatrième valeur est l'opacité.
struct Toile { x: i32, y: i32, l: i32, h: i32, d: Vec<[f32; 4]> }

impl Toile {
    fn nue(x: i32, y: i32, l: i32, h: i32) -> Toile { Toile { x, y, l, h, d: vec![[0.0; 4]; (l * h) as usize] } }
    fn meler(&mut self, x: i32, y: i32, c: Teinte, t: f32) {
        let (x, y) = (x - self.x, y - self.y);
        if !(0..self.l).contains(&x) || !(0..self.h).contains(&y) { return; }
        let p = &mut self.d[(y * self.l + x) as usize];
        let t = t.clamp(0.0, 1.0);
        let a = t + p[3] * (1.0 - t);
        if a <= 0.0 { return; }
        for i in 0..3 { p[i] = (c[i] * t + p[i] * p[3] * (1.0 - t)) / a; }
        p[3] = a;
    }
    fn image(self) -> Image {
        let data = self.d.iter().flat_map(|c| c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)).collect();
        Image::new(Extent3d { width: self.l as u32, height: self.h as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
    }
    /// Un disque aux bords doux, en mètres.
    fn disque(&mut self, x: f32, y: f32, r: f32, c: Teinte, t: f32) {
        let f = FIN as f32;
        let (cx, cy, r) = (x * f, y * f, r * f);
        for j in (cy - r) as i32..=(cy + r) as i32 { for i in (cx - r) as i32..=(cx + r) as i32 {
            let d = ((i as f32 - cx).powi(2) + (j as f32 - cy).powi(2)).sqrt();
            self.meler(i, j, c, t * ((r - d) / 1.5).clamp(0.0, 1.0));
        } }
    }
    fn rectangle(&mut self, x: f32, y: f32, l: f32, h: f32, c: Teinte, t: f32) {
        let f = FIN as f32;
        for j in (y * f) as i32..((y + h) * f) as i32 { for i in (x * f) as i32..((x + l) * f) as i32 { self.meler(i, j, c, t); } }
    }
}

fn au_verre(plan: &Plan, x: i32, y: i32) -> bool { [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| plan.sol((x + d.0, y + d.1)) == Sol::Verre) }

/// Le sol et ce qui est posé dessus, intérieurs compris. Les toits se posent par-dessus, un par un.
pub fn peindre(plan: &Plan, terrain: Terrain, neige: bool, desert: bool) -> Image {
    let herbe = match terrain { Terrain::Plaine => [0.40, 0.46, 0.24], Terrain::Vallee => [0.34, 0.45, 0.25], Terrain::Cote => [0.45, 0.47, 0.31], Terrain::Montagne => [0.42, 0.43, 0.34], Terrain::Foret => [0.27, 0.37, 0.21] };
    let mut t = Toile::nue(0, 0, TAILLE, TAILLE);
    // Chaque pixel ne dépend que de sa place : les cœurs se partagent les lignes.
    let bandes = std::thread::available_parallelism().map_or(4, |n| n.get()) as i32;
    let par = (TAILLE + bandes - 1) / bandes;
    std::thread::scope(|s| for (b, lignes) in t.d.chunks_mut((par * TAILLE) as usize).enumerate() { s.spawn(move || for (k, p) in lignes.iter_mut().enumerate() {
        let (i, j) = (k as i32 % TAILLE, b as i32 * par + k as i32 / TAILLE);
        let (x, y) = (i as f32 / FIN as f32, j as f32 / FIN as f32);
        // On regarde le sol un peu à côté : les bords des chemins cessent d'être des carrés.
        let (dx, dy) = (bruit(x, y, 0.9) - 0.5, bruit(x + 77.0, y, 0.9) - 0.5);
        let sol = plan.sol(((x + dx * 1.3).clamp(0.0, COTE as f32 - 1.0) as i32, (y + dy * 1.3).clamp(0.0, COTE as f32 - 1.0) as i32));
        // Des planches, elles, sont droites.
        let droit = plan.sol((x as i32, y as i32));
        let sol = if matches!(droit, Sol::Ponton | Sol::Pont) || matches!(sol, Sol::Ponton | Sol::Pont) { droit } else { sol };
        // Au pied d'une aiguille, c'est encore du verre.
        let sol = if sol == Sol::Rocher && au_verre(plan, (x + dx * 1.3) as i32, (y + dy * 1.3) as i32) { Sol::Verre } else { sol };
        let grain = 0.9 + 0.2 * hachage(i, j) * 0.5 + 0.12 * (bruit(x, y, 0.35) - 0.5);
        let vert = meler(eclairer(herbe, 0.88), eclairer(herbe, 1.16), bruit(x, y, 7.0) * 0.65 + bruit(x, y, 1.6) * 0.35);
        let c = match sol {
            Sol::Chemin => meler([0.47, 0.39, 0.28], [0.56, 0.47, 0.34], bruit(x, y, 1.2)),
            Sol::Place | Sol::Puits => {
                // Des pavés, usés par endroits.
                let decale = if (y * 2.0) as i32 % 2 == 0 { 0.0 } else { 0.35 };
                let joint = (y * 2.0).fract() < 0.14 || ((x + decale) * 1.45).fract() < 0.1;
                let pave = meler([0.50, 0.47, 0.41], [0.60, 0.56, 0.48], hachage(((x + decale) * 1.45) as i32, (y * 2.0) as i32));
                if joint { eclairer(pave, 0.8) } else { pave }
            }
            // De petites rides, qui vont toutes dans le même sens.
            Sol::Eau => meler([0.13, 0.25, 0.30], [0.25, 0.40, 0.44], bruit(x, y, 5.0) * 0.6 + bruit(x * 0.5, y * 2.2, 0.9) * 0.4),
            // Du verre noir, des veines claires, et par endroits un morceau de ciel.
            Sol::Verre => {
                let v = (bruit(x, y, 2.4) - 0.5).abs() + (bruit(x + 40.0, y + 9.0, 0.9) - 0.5).abs() * 0.35;
                let fond = meler([0.05, 0.06, 0.09], [0.16, 0.20, 0.25], bruit(x * 0.6, y * 1.7, 3.0));
                if v < 0.045 { meler([0.42, 0.62, 0.64], fond, v / 0.045) } else { fond }
            }
            Sol::Gue => meler(vert, [0.40, 0.38, 0.28], 0.55 + 0.35 * bruit(x, y, 1.8)),
            Sol::Ponton => if (x + y).fract() < 0.13 { [0.24, 0.17, 0.11] } else { meler([0.46, 0.35, 0.22], [0.57, 0.45, 0.30], hachage((x + y) as i32, 3)) },
            Sol::Champ => { let sillon = (y * std::f32::consts::TAU / 0.9).sin() * 0.5 + 0.5; meler([0.38, 0.29, 0.18], [0.66, 0.57, 0.27], sillon * (0.55 + 0.45 * bruit(x, y, 4.0))) }
            Sol::Ronces => { let sillon = (y * std::f32::consts::TAU / 0.9).sin() * 0.5 + 0.5; meler(vert, [0.38, 0.31, 0.19], 0.18 + 0.22 * sillon * bruit(x, y, 3.0)) }
            // De la pierre d'une rive à l'autre, en rangs serrés.
            Sol::Pont => {
                let decale = if (y * 1.6) as i32 % 2 == 0 { 0.0 } else { 0.5 };
                let joint = (y * 1.6).fract() < 0.12 || ((x + decale) * 1.1).fract() < 0.09;
                eclairer(meler([0.52, 0.50, 0.46], [0.64, 0.61, 0.55], hachage(((x + decale) * 1.1) as i32, (y * 1.6) as i32)), if joint { 0.72 } else { 1.0 })
            }
            // La terre retournée, et des planches posées là.
            Sol::Chantier => if (x * 0.55).fract() < 0.16 && (y * 0.4).fract() < 0.6 { [0.62, 0.48, 0.30] } else { meler([0.40, 0.31, 0.21], [0.50, 0.40, 0.28], bruit(x, y, 1.4)) },
            _ => vert,
        };
        // La neige tient partout, un peu moins là où l'on marche.
        let c = if !neige || matches!(sol, Sol::Eau | Sol::Gue | Sol::Verre) { c } else {
            let blanc = meler([0.80, 0.84, 0.90], [0.95, 0.96, 0.98], bruit(x, y, 3.5) * 0.7 + bruit(x, y, 0.8) * 0.3);
            meler(c, blanc, match sol { Sol::Chemin | Sol::Place | Sol::Puits | Sol::Ponton | Sol::Pont => 0.12 + 0.62 * bruit(x + 31.0, y, 1.1), Sol::Champ => 0.80, Sol::Chantier => 0.55, _ => 0.90 + 0.10 * bruit(x, y, 1.7) })
        };
        let c = eclairer(c, grain);
        *p = [c[0], c[1], c[2], 1.0];
    }); });
    if plan.sol(CENTRE) == Sol::Puits { puits(&mut t); }
    if let Some((c, d)) = plan.quai { barque(&mut t, c, d); }
    for b in plan.batiments.iter().filter(|b| b.usage != Usage::Ruine) { ombre(&mut t, b); }
    for b in &plan.batiments { interieur(&mut t, plan, b, desert || b.usage == Usage::Ruine); }
    nature(&mut t, plan, terrain, neige);
    t.image()
}

/// Une barque amarrée au bout des planches, dans le sens du courant.
fn barque(t: &mut Toile, c: (i32, i32), d: (i32, i32)) {
    let n = ((d.0 * d.0 + d.1 * d.1) as f32).sqrt();
    let (dx, dy) = (d.0 as f32 / n, d.1 as f32 / n);
    let (cx, cy) = (c.0 as f32 + 0.5 + dx * 1.7, c.1 as f32 + 0.5 + dy * 1.7);
    // La coque, plus fine aux deux bouts, puis le fond et les bancs.
    for (grandeur, teinte) in [(1.0, [0.23, 0.15, 0.09]), (0.76, [0.45, 0.33, 0.20])] {
        for k in -24..=24 { let u = k as f32 / 24.0; t.disque(cx - dy * u * 2.4, cy + dx * u * 2.4, 0.85 * grandeur * (1.0 - u * u * 0.85), teinte, 1.0); }
    }
    for u in [-0.9, 0.1, 1.0] { for k in -5..=5 { let v = k as f32 / 5.0 * 0.5; t.disque(cx - dy * u + dx * v, cy + dx * u + dy * v, 0.13, [0.62, 0.48, 0.31], 1.0); } }
}

/// Une lueur ronde qui s'éteint doucement.
pub fn halo() -> Image {
    const N: i32 = 128;
    let data = (0..N * N).flat_map(|i| {
        let (x, y) = ((i % N) as f32 / N as f32 * 2.0 - 1.0, (i / N) as f32 / N as f32 * 2.0 - 1.0);
        let k = (1.0 - (x * x + y * y).sqrt()).max(0.0);
        [255, 184, 92, (k * k * 165.0) as u8]
    }).collect();
    Image::new(Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

/// Une bouffée ronde et blanche, qu'on teinte en flamme ou en fumée.
pub fn souffle() -> Image {
    const N: i32 = 32;
    let data = (0..N * N).flat_map(|i| {
        let (x, y) = ((i % N) as f32 / N as f32 * 2.0 - 1.0, (i / N) as f32 / N as f32 * 2.0 - 1.0);
        let k = (1.0 - (x * x + y * y)).max(0.0);
        [255, 255, 255, (k * k * 255.0) as u8]
    }).collect();
    Image::new(Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

fn puits(t: &mut Toile) {
    let (x, y) = (CENTRE.0 as f32 + 0.5, CENTRE.1 as f32 + 0.5);
    t.disque(x + 0.3, y + 0.35, 1.0, [0.0; 3], 0.35);
    t.disque(x, y, 0.85, [0.62, 0.60, 0.56], 1.0);
    t.disque(x, y, 0.55, [0.09, 0.14, 0.18], 1.0);
    t.rectangle(x - 0.9, y - 0.07, 1.8, 0.14, [0.30, 0.21, 0.13], 1.0);
}

fn ombre(t: &mut Toile, b: &Batiment) {
    let z = b.zone;
    for k in 0..5 { let d = 0.25 * k as f32; t.rectangle(z.x as f32 + d, z.y as f32 + d, z.l as f32, z.h as f32, [0.05, 0.05, 0.08], 0.2); }
}

/// Le toit d'un bâtiment, et son milieu en cases. Autour, une marge pour les tours.
pub fn couvrir(b: &Batiment, maison: Teinte, neige: bool) -> (Image, Vec2, Vec2) {
    const M: i32 = 3;
    let z = b.zone;
    let mut t = Toile::nue((z.x - M) * FIN, (z.y - M) * FIN, (z.l + 2 * M) * FIN, (z.h + 2 * M) * FIN);
    toit(&mut t, b, maison, neige);
    (t.image(), Vec2::new(z.x as f32 + z.l as f32 / 2.0, z.y as f32 + z.h as f32 / 2.0), Vec2::new((z.l + 2 * M) as f32, (z.h + 2 * M) as f32))
}

/// Ce qu'on voit une fois le toit levé.
fn interieur(t: &mut Toile, plan: &Plan, b: &Batiment, ouvert: bool) {
    let Some(p) = &b.piece else { return };
    let pierre = matches!(b.usage, Usage::Manoir | Usage::Chapelle | Usage::Forge | Usage::Ruine | Usage::Mine);
    // Au fond, il n'y a que les chandelles.
    let nuit = if b.usage == Usage::Mine { 0.62 } else { 1.0 };
    let f = FIN as f32;
    for y in b.zone.y..b.zone.y + b.zone.h { for x in b.zone.x..b.zone.x + b.zone.l {
        for j in 0..FIN { for i in 0..FIN {
            let (px, py) = (x as f32 + i as f32 / f, y as f32 + j as f32 / f);
            let (i, j) = (x * FIN + i, y * FIN + j);
            let grain = 0.94 + 0.12 * hachage(i, j);
            let c = match plan.sol((x, y)) {
                Sol::Mur => {
                    let bord = |dx, dy| plan.sol((x + dx, y + dy)) != Sol::Mur;
                    let (u, v) = (px.fract(), py.fract());
                    let arete = bord(-1, 0) && u < 0.1 || bord(1, 0) && u > 0.9 || bord(0, -1) && v < 0.1 || bord(0, 1) && v > 0.9;
                    let mur = if pierre { meler([0.42, 0.41, 0.39], [0.50, 0.48, 0.45], hachage((px * 1.6) as i32, (py * 2.5) as i32)) } else { meler([0.33, 0.24, 0.16], [0.40, 0.30, 0.20], hachage(x * 3 + 1, y * 5)) };
                    if arete { eclairer(mur, 0.55) } else { mur }
                }
                _ if pierre => {
                    let joint = (px * 1.25).fract() < 0.07 || (py * 1.25).fract() < 0.07;
                    let dalle = meler([0.40, 0.39, 0.37], [0.47, 0.46, 0.43], hachage((px * 1.25) as i32 + 7, (py * 1.25) as i32));
                    if joint { eclairer(dalle, 0.78) } else { dalle }
                }
                _ => {
                    let decale = hachage((py * 3.0) as i32, 3) * 3.0;
                    let planche = meler([0.45, 0.33, 0.21], [0.54, 0.41, 0.27], hachage((py * 3.0) as i32, ((px + decale) * 0.45) as i32));
                    if (py * 3.0).fract() < 0.09 || ((px + decale) * 0.45).fract() < 0.015 { eclairer(planche, 0.72) } else { planche }
                }
            };
            // Sans toit, l'herbe revient entre les dalles.
            let tient = if ouvert && plan.sol((x, y)) != Sol::Mur { (bruit(px, py, 1.7) * 2.2 - 0.75).clamp(0.0, 0.92) } else { 1.0 };
            t.meler(i, j, eclairer(c, grain * nuit), tient);
        } }
        // L'ombre des murs, au nord et à l'ouest.
        if plan.sol((x, y)) != Sol::Mur {
            if plan.sol((x, y - 1)) == Sol::Mur { for k in 0..4 { t.rectangle(x as f32, y as f32, 1.0, 0.10 * (k + 1) as f32, [0.0; 3], 0.14); } }
            if plan.sol((x - 1, y)) == Sol::Mur { for k in 0..4 { t.rectangle(x as f32, y as f32, 0.08 * (k + 1) as f32, 1.0, [0.0; 3], 0.12); } }
        }
        if plan.sol((x, y)) == Sol::Porte { t.rectangle(x as f32 + 0.08, y as f32 + 0.08, 0.84, 0.84, [0.27, 0.18, 0.11], 0.8); }
        if plan.sol((x, y)) == Sol::Grille {
            let couche = [plan.sol((x - 1, y)), plan.sol((x + 1, y))].iter().any(|s| matches!(s, Sol::Grille | Sol::Mur)) && plan.sol((x, y + 1)) != Sol::Grille;
            for k in 0..4 { let d = 0.06 + 0.25 * k as f32; if couche { t.rectangle(x as f32 + d, y as f32 + 0.38, 0.12, 0.24, [0.16, 0.16, 0.18], 1.0); } else { t.rectangle(x as f32 + 0.38, y as f32 + d, 0.24, 0.12, [0.16, 0.16, 0.18], 1.0); } }
            if couche { t.rectangle(x as f32, y as f32 + 0.46, 1.0, 0.08, [0.30, 0.30, 0.33], 1.0); } else { t.rectangle(x as f32 + 0.46, y as f32, 0.08, 1.0, [0.30, 0.30, 0.33], 1.0); }
        }
    } }
    // De la paille dans la cage.
    if let Some(c) = p.cellule { for k in 0..70 { let (a, b) = (hachage(k, 1), hachage(k, 2)); t.rectangle(c.fond.0 as f32 - 0.9 + a * 2.6, c.fond.1 as f32 - 0.7 + b * 2.2, 0.32, 0.06, [0.72, 0.62, 0.32], 0.7); } }
    let bois = [0.42, 0.28, 0.16];
    for &((x, y), m) in &p.meubles {
        let (x, y) = (x as f32, y as f32);
        if !matches!(m, Meuble::Banc | Meuble::Lit) { t.rectangle(x + 0.14, y + 0.16, 0.9, 0.9, [0.0; 3], 0.28); }
        match m {
            Meuble::Table => { t.rectangle(x + 0.03, y + 0.03, 0.94, 0.94, eclairer(bois, 0.8), 1.0); t.rectangle(x + 0.08, y + 0.08, 0.84, 0.84, eclairer(bois, 1.35), 1.0); t.disque(x + 0.35, y + 0.4, 0.14, [0.70, 0.62, 0.50], 1.0); t.disque(x + 0.68, y + 0.62, 0.10, [0.33, 0.30, 0.28], 1.0); }
            Meuble::Banc => { t.rectangle(x + 0.12, y + 0.30, 0.76, 0.40, eclairer(bois, 0.7), 1.0); t.rectangle(x + 0.14, y + 0.33, 0.72, 0.30, eclairer(bois, 1.15), 1.0); }
            Meuble::Lit => {
                // La tête au mur, les pieds vers la porte.
                let (dx, dy) = (-p.vers.0 as f32, -p.vers.1 as f32);
                let (cx, cy) = (x + 0.5 + dx * 0.42, y + 0.5 + dy * 0.42);
                let (l, h) = if dx == 0.0 { (0.92, 1.80) } else { (1.80, 0.92) };
                t.rectangle(cx - l / 2.0, cy - h / 2.0, l, h, eclairer(bois, 0.75), 1.0);
                t.rectangle(cx - l / 2.0 + 0.07, cy - h / 2.0 + 0.07, l - 0.14, h - 0.14, [0.72, 0.66, 0.53], 1.0);
                let drap = meler([0.42, 0.24, 0.20], [0.25, 0.33, 0.40], hachage(x as i32, y as i32 + 40));
                let (l2, h2) = if dx == 0.0 { (l - 0.14, 1.10) } else { (1.10, h - 0.14) };
                t.rectangle(cx + dx * 0.28 - l2 / 2.0, cy + dy * 0.28 - h2 / 2.0, l2, h2, drap, 1.0);
            }
            Meuble::Coffre => {
                t.rectangle(x + 0.08, y + 0.18, 0.84, 0.64, [0.30, 0.19, 0.10], 1.0);
                t.rectangle(x + 0.12, y + 0.22, 0.76, 0.26, [0.44, 0.29, 0.15], 1.0);
                for d in [0.2, 0.7] {
                    t.rectangle(x + d, y + 0.18, 0.09, 0.64, [0.55, 0.52, 0.45], 1.0);
                }
                t.rectangle(x + 0.44, y + 0.44, 0.12, 0.14, [0.85, 0.70, 0.30], 1.0);
            }
            Meuble::Comptoir => {
                t.rectangle(x, y + 0.02, 1.0, 0.96, eclairer(bois, 0.75), 1.0);
                t.rectangle(x, y + 0.10, 1.0, 0.72, eclairer(bois, 1.25), 1.0);
                if hachage(x as i32, y as i32) > 0.5 {
                    t.disque(x + 0.5, y + 0.42, 0.13, [0.62, 0.58, 0.50], 1.0);
                    t.disque(x + 0.5, y + 0.42, 0.08, [0.50, 0.32, 0.12], 1.0);
                }
            }
            Meuble::Tonneau => { t.disque(x + 0.5, y + 0.5, 0.46, eclairer(bois, 0.7), 1.0); t.disque(x + 0.5, y + 0.5, 0.39, eclairer(bois, 1.2), 1.0); t.disque(x + 0.5, y + 0.5, 0.30, eclairer(bois, 0.95), 1.0); }
            Meuble::Foyer => { t.rectangle(x + 0.02, y + 0.02, 0.96, 0.96, [0.34, 0.33, 0.32], 1.0); t.rectangle(x + 0.16, y + 0.16, 0.68, 0.68, [0.10, 0.08, 0.07], 1.0); t.disque(x + 0.5, y + 0.5, 0.30, [0.95, 0.42, 0.10], 0.95); t.disque(x + 0.5, y + 0.54, 0.16, [1.0, 0.82, 0.35], 1.0); }
            Meuble::Enclume => { t.disque(x + 0.5, y + 0.5, 0.42, eclairer(bois, 0.8), 1.0); t.rectangle(x + 0.12, y + 0.36, 0.76, 0.28, [0.24, 0.25, 0.28], 1.0); t.rectangle(x + 0.18, y + 0.39, 0.60, 0.10, [0.52, 0.54, 0.58], 1.0); }
            Meuble::Filon => {
                t.rectangle(x - 0.02, y - 0.02, 1.04, 1.04, [0.22, 0.21, 0.21], 1.0);
                for k in 0..5 { let (a, b) = (hachage(x as i32 * 7 + k, y as i32), hachage(x as i32, y as i32 * 5 + k)); t.disque(x + 0.12 + a * 0.76, y + 0.12 + b * 0.76, 0.17, eclairer([0.34, 0.32, 0.31], 0.8 + 0.5 * a), 1.0); }
                for k in 0..3 { let (a, b) = (hachage(x as i32 * 3 + k, y as i32 + 9), hachage(x as i32 + 9, y as i32 * 3 + k)); t.disque(x + 0.15 + a * 0.7, y + 0.15 + b * 0.7, 0.055, [0.95, 0.76, 0.26], 0.95); }
            }
            Meuble::Etai => { t.rectangle(x + 0.30, y + 0.30, 0.40, 0.40, eclairer(bois, 1.25), 1.0); t.rectangle(x - 0.5, y + 0.42, 2.0, 0.16, eclairer(bois, 0.95), 0.9); t.disque(x + 0.5, y + 0.95, 0.10, [1.0, 0.80, 0.38], 0.9); t.disque(x + 0.5, y + 0.95, 0.5, [1.0, 0.72, 0.30], 0.13); }
            Meuble::Etabli => { t.rectangle(x, y + 0.08, 1.0, 0.84, eclairer(bois, 1.05), 1.0); t.rectangle(x + 0.15, y + 0.3, 0.5, 0.07, [0.62, 0.63, 0.65], 1.0); t.rectangle(x + 0.55, y + 0.5, 0.25, 0.2, [0.55, 0.36, 0.22], 1.0); }
            Meuble::Autel => { t.rectangle(x - 0.3, y + 0.1, 1.6, 0.8, [0.72, 0.70, 0.66], 1.0); t.rectangle(x + 0.3, y + 0.1, 0.4, 0.8, [0.55, 0.16, 0.14], 1.0); for d in [-0.12, 1.12] { t.disque(x + d, y + 0.4, 0.09, [1.0, 0.85, 0.45], 1.0); } }
            Meuble::Tombe => {
                // Une dalle de biais, une croix effacée, de la mousse.
                t.rectangle(x - 0.35, y - 0.55, 1.7, 2.1, [0.30, 0.29, 0.28], 1.0);
                t.rectangle(x - 0.27, y - 0.47, 1.54, 1.94, [0.60, 0.59, 0.55], 1.0);
                t.rectangle(x + 0.42, y - 0.25, 0.16, 1.4, [0.42, 0.41, 0.39], 1.0);
                t.rectangle(x + 0.10, y + 0.10, 0.80, 0.16, [0.42, 0.41, 0.39], 1.0);
                for (d, e) in [(-0.1, 1.3), (1.1, 0.9), (1.0, -0.3)] { t.disque(x + d, y + e, 0.24, [0.27, 0.37, 0.18], 0.75); }
            }
            Meuble::Trone => { t.rectangle(x + 0.08, y + 0.04, 0.84, 0.92, [0.32, 0.20, 0.10], 1.0); t.rectangle(x + 0.20, y + 0.16, 0.60, 0.68, [0.60, 0.14, 0.14], 1.0); }
        }
    }
}

fn toit(t: &mut Toile, b: &Batiment, maison: Teinte, neige: bool) {
    let (x, y, l, h) = (b.zone.x as f32, b.zone.y as f32, b.zone.l as f32, b.zone.h as f32);
    let couleur = match b.usage {
        Usage::Logis => meler([0.52, 0.41, 0.24], [0.62, 0.50, 0.30], hachage(b.zone.x, b.zone.y)),
        Usage::Taverne => [0.56, 0.27, 0.18], Usage::Forge => [0.31, 0.32, 0.35], Usage::Atelier => [0.44, 0.31, 0.20],
        Usage::Chapelle => [0.40, 0.47, 0.54], Usage::Manoir => [0.47, 0.46, 0.45], Usage::Grenier => [0.60, 0.47, 0.22], Usage::Port => [0.37, 0.44, 0.42], Usage::Mine => [0.36, 0.34, 0.33], Usage::Foire => [0.66, 0.22, 0.18], Usage::Camp | Usage::Ruine => [0.50, 0.46, 0.34],
    };
    let couche = l >= h;
    let f = FIN as f32;
    for j in 0..(h * f) as i32 { for i in 0..(l * f) as i32 {
        let (u, v) = (i as f32 / f, j as f32 / f);
        let (travers, long, large) = if couche { (v, u, h) } else { (u, v, l) };
        // Le soleil vient du nord-ouest : un pan clair, un pan sombre.
        let pan = if travers < large / 2.0 { 1.12 } else { 0.78 };
        let rang = (travers * 2.6).fract();
        let tuile = 0.90 + 0.12 * rang + 0.10 * hachage((long * 3.0) as i32 + b.zone.x * 31, (travers * 2.6) as i32 + b.zone.y * 17);
        let faite = (travers - large / 2.0).abs() < 0.13;
        let bord = u < 0.14 || v < 0.14 || u > l - 0.14 || v > h - 0.14;
        let k = if faite { 1.3 } else if bord { 0.6 } else { pan * tuile };
        // Le pan au soleil fond le premier.
        let blanc = if neige { (0.55 + 0.75 * bruit(x + u, y + v, 1.6) - if travers < large / 2.0 { 0.12 } else { 0.0 }).min(0.96) } else { 0.0 };
        t.meler((x * f) as i32 + i, (y * f) as i32 + j, meler(eclairer(couleur, k), eclairer([0.93, 0.95, 0.98], if faite { 1.0 } else if bord { 0.78 } else { pan.min(1.0) }), blanc), 1.0);
    } }
    match b.usage {
        Usage::Foire => { for k in 0..(l * 2.0) as i32 { if k % 2 == 0 { t.rectangle(x + k as f32 * 0.5, y, 0.5, h, [0.93, 0.89, 0.78], 0.85); } } t.disque(x + l / 2.0, y + h / 2.0, 0.35, [0.85, 0.68, 0.25], 1.0); }
        Usage::Chapelle => { let (cx, cy) = (x + l / 2.0, y + h / 2.0); t.rectangle(cx - 0.13, cy - 1.1, 0.26, 2.2, [0.90, 0.86, 0.70], 1.0); t.rectangle(cx - 0.7, cy - 0.5, 1.4, 0.26, [0.90, 0.86, 0.70], 1.0); }
        Usage::Manoir => for (tx, ty) in [(x, y), (x + l, y), (x, y + h), (x + l, y + h)] {
            t.disque(tx + 0.35, ty + 0.35, 2.1, [0.0; 3], 0.3);
            t.disque(tx, ty, 2.0, [0.58, 0.56, 0.53], 1.0);
            t.disque(tx, ty, 1.55, maison, 1.0);
            t.disque(tx - 0.3, ty - 0.3, 0.7, eclairer(maison, 1.35), 0.6);
        },
        Usage::Forge | Usage::Taverne => { t.rectangle(x + l * 0.72, y + h * 0.2, 0.9, 0.9, [0.24, 0.22, 0.21], 1.0); t.rectangle(x + l * 0.72 + 0.2, y + h * 0.2 + 0.2, 0.5, 0.5, [0.05, 0.05, 0.05], 1.0); }
        _ => {}
    }
    // Le seuil.
    let (px, py) = b.porte;
    let (sx, sy) = (px.clamp(b.zone.x, b.zone.x + b.zone.l - 1) as f32, py.clamp(b.zone.y, b.zone.y + b.zone.h - 1) as f32);
    let (ox, oy) = ((px as f32 - sx) * 0.42, (py as f32 - sy) * 0.42);
    t.rectangle(sx + 0.12 + ox, sy + 0.12 + oy, 0.76, 0.76, [0.20, 0.13, 0.08], 1.0);
}

/// Près d'une ouverture, le mur monte d'un étage : c'est une tour.
pub fn tour(plan: &Plan, x: i32, y: i32) -> bool { [(1, 0), (-1, 0), (0, 1), (0, -1), (2, 0), (-2, 0), (0, 2), (0, -2)].iter().any(|d| matches!(plan.sol((x + d.0, y + d.1)), Sol::Chemin | Sol::Place)) }

fn nature(t: &mut Toile, plan: &Plan, terrain: Terrain, neige: bool) {
    // Ce qui reste des arbres abattus : un rond clair, et son ombre.
    for &(x, y) in &plan.souches {
        let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
        t.disque(cx + 0.12, cy + 0.14, 0.36, [0.0; 3], 0.35);
        t.disque(cx, cy, 0.32, [0.30, 0.21, 0.13], 1.0);
        t.disque(cx - 0.02, cy - 0.03, 0.24, if neige { [0.92, 0.94, 0.97] } else { [0.72, 0.58, 0.38] }, 1.0);
        if !neige { t.disque(cx - 0.02, cy - 0.03, 0.09, [0.52, 0.38, 0.23], 1.0); }
    }
    let feuille = if terrain == Terrain::Montagne { [0.17, 0.29, 0.20] } else { [0.21, 0.33, 0.14] };
    for passe in 0..2 { for y in 0..COTE { for x in 0..COTE {
        let (h, k) = (hachage(x + 9, y), hachage(x, y + 5));
        let (cx, cy) = (x as f32 + 0.5 + (h - 0.5) * 0.4, y as f32 + 0.5 + (k - 0.5) * 0.4);
        match (plan.sol((x, y)), passe) {
            (Sol::Arbre, 0) => t.disque(cx + 0.45, cy + 0.5, 1.15 + h * 0.3, [0.03, 0.05, 0.03], 0.35),
            (Sol::Arbre, _) => {
                let r = 1.0 + h * 0.35;
                t.disque(cx, cy, r, eclairer(feuille, 0.75 + k * 0.4), 1.0);
                for n in 0..5 { let a = n as f32 * 1.3 + h * 6.0; t.disque(cx + a.cos() * r * 0.4 - 0.12, cy + a.sin() * r * 0.4 - 0.14, r * 0.42, eclairer(feuille, 1.0 + k * 0.45), 0.55); }
                if neige { t.disque(cx - 0.1, cy - 0.12, r * 0.72, [0.90, 0.93, 0.97], 0.78); t.disque(cx - 0.22, cy - 0.25, r * 0.42, [0.99, 0.99, 1.0], 0.8); }
            }
            (Sol::Gue, 1) if plan.marais && h > 0.70 => for n in 0..5 {
                let (px, py) = (x as f32 + hachage(x * 5 + n, y), y as f32 + hachage(y * 5 + n, x));
                for d in 0..4 { t.disque(px + 0.03 * d as f32, py - 0.14 * d as f32, 0.075, eclairer([0.42, 0.47, 0.24], 0.7 + 0.18 * d as f32), 1.0); }
                if n < 2 { t.disque(px + 0.13, py - 0.62, 0.10, [0.30, 0.18, 0.10], 1.0); }
            },
            (Sol::Ronces, 1) if h > 0.30 => for n in 0..4 {
                let (px, py) = (x as f32 + hachage(x * 5 + n, y), y as f32 + hachage(y * 5 + n, x));
                let r = 0.26 + 0.26 * hachage(x + n, y * 3);
                t.disque(px + 0.1, py + 0.14, r, [0.03, 0.05, 0.03], 0.35);
                t.disque(px, py, r, eclairer([0.27, 0.31, 0.16], 0.7 + 0.5 * hachage(x * 7 + n, y)), 1.0);
                t.disque(px - 0.06, py - 0.08, r * 0.5, if neige { [0.92, 0.94, 0.97] } else { [0.42, 0.46, 0.24] }, 0.7);
                if !neige && n == 0 && k > 0.6 { t.disque(px + 0.1, py - 0.05, 0.08, [0.36, 0.10, 0.22], 1.0); }
            },
            (Sol::Rempart, 0) => { let d = if tour(plan, x, y) { 1.5 } else { 0.95 }; t.rectangle(x as f32 + 0.1, y as f32 + 0.1, 1.0 + d * 0.5, 1.0 + d * 0.5, [0.0; 3], 0.30); }
            (Sol::Rempart, _) => {
                // Vu d'en haut : le chemin de ronde, et des créneaux du côté du dehors.
                let (u, v) = (x as f32, y as f32);
                let haut = tour(plan, x, y);
                let c = if haut { [0.66, 0.64, 0.60] } else { [0.54, 0.52, 0.49] };
                t.rectangle(u - 0.04, v - 0.04, 1.08, 1.08, eclairer(c, 0.55), 1.0);
                t.rectangle(u + 0.05, v + 0.05, 0.90, 0.90, eclairer(c, 0.85 + 0.25 * h), 1.0);
                for (a, b) in [(0.02, 0.02), (0.62, 0.02), (0.02, 0.62), (0.62, 0.62)] { t.rectangle(u + a, v + b, 0.34, 0.34, if neige { [0.93, 0.95, 0.98] } else { eclairer(c, 1.28) }, 0.9); }
            }
            (Sol::Pieux, 0) => t.disque(cx + 0.35, cy + 0.4, 0.7, [0.0; 3], 0.4),
            (Sol::Pieux, _) => for d in [0.25, 0.75] { let (px, py) = (x as f32 + d, y as f32 + d); t.disque(px, py, 0.36, eclairer([0.42, 0.29, 0.17], 0.8 + h * 0.4), 1.0); t.disque(px - 0.08, py - 0.08, 0.16, [0.70, 0.55, 0.35], 0.9); },
            // Là où la terre a coulé, elle s'est dressée en aiguilles.
            (Sol::Rocher, 1) if au_verre(plan, x, y) => {
                t.disque(cx, cy, 0.5, [0.03, 0.04, 0.06], 1.0);
                for n in 0..4 { let a = n as f32 * 1.7 + h * 6.0; t.disque(cx + a.cos() * 0.24, cy + a.sin() * 0.24, 0.17, eclairer([0.22, 0.31, 0.35], 0.7 + 0.25 * n as f32), 1.0); }
                t.disque(cx - 0.05, cy - 0.08, 0.1, [0.72, 0.88, 0.88], 0.9);
            }
            (Sol::Rocher, 0) => t.disque(cx + 0.2, cy + 0.25, 0.6, [0.0; 3], 0.3),
            (Sol::Rocher, _) => { t.disque(cx, cy, 0.42 + h * 0.2, [0.45, 0.45, 0.43], 1.0); t.disque(cx - 0.12, cy - 0.14, 0.25, [0.62, 0.61, 0.58], 0.8); }
            _ => {}
        }
    } } }
}
