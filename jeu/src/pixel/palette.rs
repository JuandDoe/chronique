//! La palette : toutes les teintes que l'image a le droit de montrer, rangées en rampes qui vont du froid de l'ombre au chaud de la lumière.

use bevy::{asset::RenderAssetUsages, image::ImageSampler, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};

pub const PALETTE: [u32; 128] = [
    0x111019, 0x1e1d26, 0x2b2a33, 0x3b3941, 0x4b494f, 0x5d595e, 0x716d70, 0x888182, 0x9d9792, 0xb3ada5, 0xcac3b9, 0xe2dacb, 0xf9efdb,
    0x231413, 0x321e1b, 0x432b24, 0x54382d, 0x674738, 0x7b5743, 0x8d6850, 0xa37d60, 0xb69472, 0xcbaf8c, 0xdfcbab,
    0x462814, 0x5c391a, 0x724c21, 0x86612c, 0x9b763a, 0xaf8d4a, 0xc2a45f, 0xd5bb75, 0xe6d497, 0xf4e9b5,
    0x222b14, 0x37421d, 0x505b28, 0x6d7333, 0x8d8c41, 0xaca456,
    0x330814, 0x510e1a, 0x6f181a, 0x8d2611, 0xa63c03, 0xbb5603, 0xce7006, 0xdd8d26, 0xe8aa4d, 0xf0c87a, 0xf8e5ad,
    0x3e1e1e, 0x5b2c27, 0x763e31, 0x8f523e, 0xa56950, 0xba8468,
    0x0f2a1e, 0x193826, 0x26462c, 0x345431, 0x446235, 0x56713b, 0x6a8143, 0x7f924c, 0x95a459, 0xafb96e, 0xc9cd89, 0xe2e2a9,
    0x0c2724, 0x16342e, 0x23433a, 0x325245, 0x446352, 0x5a7763, 0x758e77, 0x95a891,
    0x021621, 0x062431, 0x0d3340, 0x174351, 0x215561, 0x316a74, 0x437f86, 0x5d989a, 0x7fb3b0,
    0x070517, 0x0f0e26, 0x171835, 0x202446, 0x293156, 0x344068, 0x405179, 0x4e638b, 0x61799c, 0x758ead, 0x8ca4be, 0xaabdce, 0xc8d7e1, 0xe3edf3,
    0x1b1027, 0x301d3b, 0x462c4f, 0x633d66, 0x83537c, 0xa36b91, 0xc28ca6, 0xddb4c1,
    0x50322a, 0x664337, 0x815846, 0x9a6f56, 0xb28869, 0xc9a27f, 0xddbe9c, 0xf1dabb,
    0x030d13, 0x09171e, 0x12232a, 0x1e3137, 0x2c4146, 0x3f5457,
    0x464d5c, 0x5d6775, 0x76828e, 0x909da7, 0xacbac1, 0xcad7dc,
];

/// Combien de tons a chaque rampe, dans l'ordre : les gris, les bruns, les ors, les olives, les rouges, les briques, les verts, les verts-de-gris, les sarcelles, les bleus, les prunes, les peaux, les encres, l'acier.
const RAMPES: [usize; 14] = [13, 11, 10, 6, 11, 6, 12, 8, 9, 14, 8, 8, 6, 6];

const PRUNES: usize = 10;

/// Une teinte de la palette, par son nom. Dans une constante, une autre couleur ne se compile pas : ce qu'on écrit est ce qu'on verra.
pub const fn ton(h: u32) -> Color {
    let mut k = 0;
    while k < PALETTE.len() && PALETTE[k] != h { k += 1; }
    assert!(k < PALETTE.len(), "cette couleur n'est pas dans la palette");
    let [r, v, b] = octets(h);
    Color::srgb(r as f32 / 255.0, v as f32 / 255.0, b as f32 / 255.0)
}
const fn octets(h: u32) -> [u8; 3] { [(h >> 16) as u8, (h >> 8) as u8, h as u8] }
fn oklab(c: Color) -> Vec3 { let c = Oklaba::from(c); Vec3::new(c.lightness, c.a, c.b) }
fn teintes() -> [Vec3; 128] { PALETTE.map(|h| { let [r, v, b] = octets(h); oklab(Color::srgb_u8(r, v, b)) }) }

/// D'abord la rampe, puis le ton. La teinte la plus proche, prise au hasard des rampes, ferait passer une même neige du bleu au gris et du gris au bleu à mesure qu'elle s'assombrit.
fn choisir(teintes: &[Vec3; 128], ici: Vec3) -> usize {
    // Le pire serait d'inventer une couleur là où il n'y a que du gris.
    let vive = |c: Vec3| c.yz().length();
    let terne = (1.0 - vive(ici) / 0.030).max(0.0);
    let (mut debut, mut mieux) = (0, (f32::MAX, 0));
    for (rang, n) in RAMPES.into_iter().enumerate() {
        let tons = &teintes[debut..debut + n];
        // Ce que serait cette rampe, juste à cette clarté.
        let k = tons.partition_point(|t| t.x < ici.x).clamp(1, n - 1);
        let t = ((ici.x - tons[k - 1].x) / (tons[k].x - tons[k - 1].x)).clamp(0.0, 1.0);
        let (la, ton) = (tons[k - 1].lerp(tons[k], t), if t > 0.5 { k } else { k - 1 });
        let ecart = ((la - ici) * Vec3::new(1.0, 2.0, 2.0)).length_squared() + ((vive(la) - vive(ici)).max(0.0) * 2.4 * terne).powi(2) + (0.30 * (tons[ton].x - ici.x)).powi(2)
            // Entre l'or d'une lampe et le bleu de la nuit, un beige rosit à peine : le mauve ne se donne qu'à ce qui l'est franchement.
            + if rang == PRUNES { 0.003 } else { 0.0 };
        if ecart < mieux.0 { mieux = (ecart, debut + ton); }
        debut += n;
    }
    mieux.1
}

/// Une table de ce côté : à chaque couleur, le rang de la teinte la plus proche. Elle se calcule une fois, au lancement : chercher à chaque pixel coûterait cent fois plus.
fn ranger(cote: usize) -> Vec<usize> {
    let teintes = teintes();
    let mut d = vec![0; cote * cote * cote];
    std::thread::scope(|s| for (z, etage) in d.chunks_mut(cote * cote).enumerate() { let teintes = &teintes; s.spawn(move || for (k, p) in etage.iter_mut().enumerate() {
        let v = |n: usize| n as f32 / (cote - 1) as f32;
        *p = choisir(teintes, oklab(Color::srgb(v(k % cote), v(k / cote), v(z))));
    }); });
    d
}
fn image(cote: usize, rangs: Vec<usize>) -> Image {
    let d = rangs.into_iter().flat_map(|n| { let [r, v, b] = octets(PALETTE[n]); [r, v, b, 255] }).collect();
    let mut image = Image::new(Extent3d { width: cote as u32, height: cote as u32, depth_or_array_layers: cote as u32 }, TextureDimension::D3, d, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    image.sampler = ImageSampler::nearest();
    image
}
/// Celle du pays, que lit `ecran.wesl`.
pub fn table() -> Image { image(48, ranger(48)) }

/// Celle du vernis a une case tous les cinq niveaux, sur 256 : aucune couleur n'est à cheval sur deux cases, et deux teintes n'ont jamais la même.
const COTE: usize = 52;
fn case(c: [u8; 3]) -> usize { let [r, v, b] = c.map(|n| (n as usize + 2) / 5); (b * COTE + v) * COTE + r }
/// Chaque teinte de la palette y garde la sienne : le vernis ne touche pas à ce qui est déjà juste.
fn cases() -> Vec<usize> { let mut d = ranger(COTE); for (n, h) in PALETTE.into_iter().enumerate() { d[case(octets(h))] = n; } d }
pub fn vernis() -> Image { image(COTE, cases()) }

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque rampe monte de l'ombre à la lumière.
    #[test]
    fn les_rampes_montent() {
        assert_eq!(RAMPES.iter().sum::<usize>(), PALETTE.len());
        let (teintes, mut debut) = (teintes(), 0);
        for n in RAMPES {
            for k in debut + 1..debut + n { assert!(teintes[k].x > teintes[k - 1].x, "#{:06x} n'est pas plus clair que #{:06x}", PALETTE[k], PALETTE[k - 1]); }
            debut += n;
        }
    }

    /// Les 256 niveaux de chaque voie tombent dans la bonne case, même si la carte graphique se trompe de presque un demi-niveau. Et une teinte de la palette reste elle-même : passer deux fois le vernis ne change rien.
    #[test]
    fn le_vernis_ne_se_trompe_pas() {
        assert!(include_str!("vernis.wesl").contains(&format!("const CASES: f32 = {}.0;", COTE - 1)), "vernis.wesl ne lit pas une table de {COTE}");
        for n in 0..=255u8 { for e in [-0.4, 0.0, 0.4] { assert_eq!(((n as f32 + e) / 255.0 * (COTE - 1) as f32 + 0.5) as usize, case([n, 0, 0]), "le niveau {n}"); } }
        let cases = cases();
        for (n, h) in PALETTE.into_iter().enumerate() { assert_eq!(cases[case(octets(h))], n, "#{h:06x} devient #{:06x}", PALETTE[cases[case(octets(h))]]); }
    }
}
