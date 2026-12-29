//! Les mesures de la charte : ce qui tombe sur la grille, ce qui va par à-coups, ce que l'image tire au sort.
//!
//! Des nombres et rien d'autre, sans Bevy : Kani peut donc prouver ce fichier, pour toutes les valeurs à la fois. La commande est dans `CHARTE_GRAPHIQUE.md`.

use std::f32::consts::TAU;

/// Ce que font à l'écran un mètre de sol vers le fond et un mètre de haut : le triangle 3-4-5. Vue de trente-sept degrés, jamais tournée.
pub const SOL: f32 = 0.6;
pub const HAUT: f32 = 0.8;
/// Une hauteur de fenêtre fait à peu près tant de gros pixels.
pub const LIGNES: f32 = 400.0;
/// Une case fait seize gros pixels, à tous les zooms : ceux du sol tombent alors juste sur ceux de l'écran.
pub const CASE_EN_PIXELS: f32 = 16.0;
/// Un gros pixel sur un mur qui nous fait face, en mètres : la vue de biais écrase la hauteur.
pub const PX: f32 = 1.0 / CASE_EN_PIXELS;
pub const PY: f32 = PX / HAUT;
/// Et le même, posé par terre : la vue de biais écrase aussi la profondeur.
pub const PZ: f32 = PX / SOL;

/// Un nombre entre 0 et 1, toujours le même pour les mêmes trois. L'image n'emprunte rien au hasard du monde.
pub fn sort(x: i32, y: i32, n: i32) -> f32 {
    let mut k = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ (n as u32).wrapping_mul(0xC2B2_AE3D);
    k = (k ^ (k >> 15)).wrapping_mul(0x2C1B_3C6D);
    k = (k ^ (k >> 12)).wrapping_mul(0x297A_2D39);
    ((k ^ (k >> 15)) & 0xFFFF) as f32 / 65536.0
}

/// La marche de la grille juste avant ce point, puis la plus proche. Un `pas` est un gros pixel, en mètres ou en pixels de la fenêtre.
pub fn avant(v: f32, pas: f32) -> f32 { (v / pas).floor() * pas }
pub fn pres(v: f32, pas: f32) -> f32 { (v / pas).round() * pas }

/// Combien de pixels de la fenêtre fait un gros pixel, de près comme on commence : c'est aussi la taille des panneaux.
pub fn gros(haut: u32) -> f32 { (haut as f32 / LIGNES).round().max(1.0) }

/// Le plus grand pas qui tombe juste dans deux grilles à la fois.
pub fn commun(a: u32, b: u32) -> u32 { if b == 0 { a } else { commun(b, a % b) } }

/// L'échelle où un pixel de l'image en fait un de la fenêtre ; puis combien il en fait au plus loin, au plus près, et ce qu'on y ajoute à chaque cran. Toujours un compte rond : entre deux, des pixels seraient plus larges que d'autres.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Crans { un: f32, loin: f32, pres: f32, pas: f32 }
impl Crans {
    /// Autour de ce qu'on voit au départ.
    pub fn autour(gros: f32, un: f32) -> Crans { Crans { un, loin: (gros / 2.6).round().max(1.0), pres: gros * 4.0, pas: (gros / 3.0).round().max(1.0) } }
    /// Combien de pixels de la fenêtre en fait un de l'image : la mesure permise la plus proche de celle-ci, puis à tant de crans de là.
    fn compte(&self, vu: f32, crans: f32) -> f32 { (vu.round() + crans * self.pas).clamp(self.loin, self.pres) }
    /// Le même, d'une échelle à l'autre.
    pub fn caler(&self, echelle: f32, crans: f32) -> f32 { self.un / self.compte(self.un / echelle, crans) }
    /// Ce que fait un pixel de l'image à cette échelle, le temps qu'on y glisse : le compte rond juste en dessous.
    pub fn grain(&self, echelle: f32) -> f32 { (self.un / echelle + 0.01).floor().max(1.0) }
}

/// Le temps, par à-coups, comme une animation dessinée : tant d'images par seconde.
pub fn cadence(t: f32, images: f32) -> f32 { (t * images).floor() / images }

/// Un des seize côtés d'où l'on voit quelqu'un.
pub fn cote(tour: f32) -> u8 { let n = (tour / TAU * 16.0).round(); (n - (n / 16.0).floor() * 16.0) as u8 }

/// Lequel de ses tons prend une surface, de l'ombre à la clarté : combien de marches la lumière a montées.
pub fn marche(jour: f32, marches: &[f32]) -> usize { marches.iter().take_while(|m| jour >= **m).count() }

/// Des preuves, et non des essais : chacune vaut pour toutes les valeurs que Kani peut donner à ses `any`.
#[cfg(kani)]
mod preuves {
    use super::*;
    fn entre(a: f32, b: f32) -> f32 { kani::any_where(|v: &f32| (a..=b).contains(v)) }
    fn rond(v: f32) -> bool { v == v.floor() }

    /// On écrit partout `tons[(sort(x, y, n) * tons.len() as f32) as usize]` : cela ne sort jamais de la liste, où que ce soit.
    #[kani::proof]
    fn le_sort_reste_dans_sa_liste() {
        let (v, n): (f32, u8) = (sort(kani::any(), kani::any(), kani::any()), kani::any_where(|n| *n > 0));
        assert!((0.0..1.0).contains(&v) && ((v * n as f32) as usize) < n as usize);
    }

    /// Du plus petit écran au plus grand, un gros pixel fait un nombre entier de pixels ; dès trois cents lignes, l'image en a de trois cents à six cents.
    #[kani::proof]
    fn un_gros_pixel_est_un_compte_rond() {
        let h: u32 = kani::any_where(|h| (1..=16384).contains(h));
        let g = gros(h);
        assert!(g >= 1.0 && rond(g) && (h < 300 || (300.0..=600.0).contains(&(h as f32 / g))));
    }

    /// Où que soit la molette, un pixel de l'image en fait un nombre entier à l'écran, et l'on peut toujours revenir à la mesure du départ.
    #[kani::proof]
    fn le_zoom_s_arrete_sur_un_compte_rond() {
        let k = Crans::autour(gros(kani::any_where(|h| (1..=16384).contains(h))), 1.0);
        let n = k.compte(entre(0.0, 1024.0), kani::any::<i8>() as f32);
        assert!(n >= 1.0 && rond(n) && rond(k.loin) && rond(k.pres) && k.loin <= k.pres / 4.0 && k.pas >= 1.0);
    }

    /// La vue s'arrête sur un gros pixel, jamais au-delà de ce qu'elle vise.
    #[kani::proof]
    fn la_vue_tombe_sur_la_grille() {
        let v = entre(-4096.0, 4096.0);
        let c = avant(v, PX);
        assert!(rond(c / PX) && c <= v && v - c <= PX);
    }

    /// Ce qui se pose va au gros pixel le plus proche : jamais plus d'une moitié d'écart. Ce qui y est déjà n'en bouge pas.
    #[kani::proof]
    fn ce_qui_se_pose_tombe_sur_la_grille() {
        let v = entre(-4096.0, 4096.0);
        let c = pres(v, PX);
        assert!(rond(c / PX) && (c - v).abs() <= PX / 2.0 && pres(c, PX) == c);
    }

    /// Le temps montré ne devance pas le vrai, et ne traîne jamais de plus d'une image : pendant tout un jour de jeu, à huit images par seconde comme à douze.
    #[kani::proof]
    fn le_mouvement_va_par_a_coups() {
        let (t, n) = (entre(0.0, 86_400.0), if kani::any() { 8.0 } else { 12.0 });
        let c = cadence(t, n);
        assert!(c <= t + 0.01 && t - c <= 1.0 / n + 0.01);
    }

    /// Où qu'il se tourne, on a une image de lui.
    #[kani::proof]
    fn on_se_tourne_de_seize_cotes() { assert!(cote(entre(-1000.0, 1000.0)) < 16); }

    /// Plus de lumière ne rend jamais plus sombre, et l'on ne sort pas des tons.
    #[kani::proof]
    #[kani::unwind(6)]
    fn plus_de_jour_ne_rend_jamais_plus_sombre() {
        let marches: [f32; 4] = kani::any_where(|m: &[f32; 4]| m[0] < m[1] && m[1] < m[2] && m[2] < m[3]);
        let (a, b): (f32, f32) = (kani::any(), kani::any());
        kani::assume(a <= b);
        assert!(marche(a, &marches) <= marche(b, &marches) && marche(b, &marches) <= marches.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kani se perd dans une division par un nombre qu'il ne connaît pas ; mais les bords et les grains sont des entiers, et l'on peut les essayer tous.
    /// Chaque bord va au gros pixel le plus proche, et deux panneaux qui ne se couvraient pas ne se couvrent toujours pas.
    #[test]
    fn les_panneaux_tombent_sur_la_grille() {
        for g in 1..=41 {
            let mut avant = i32::MIN;
            for v in -20_000..=20_000 {
                let c = pres(v as f32, g as f32) as i32;
                assert!(c % g == 0 && (c - v).abs() * 2 <= g && c >= avant, "{v} va en {c}, sur une grille de {g}");
                avant = c;
            }
        }
    }
}
