//! Ce que la charte peut mesurer sur une image finie : ses teintes, et sa grille. `--photo` juge ainsi tout ce qu'il prend, et échoue si la charte est enfreinte.

use super::{mesure, palette::PALETTE};
use bevy::{prelude::*, render::view::screenshot::ScreenshotCaptured, window::PrimaryWindow};

/// Ce que fait un pixel du pays dans la fenêtre, quand la vue est à l'arrêt. Quand elle glisse, il n'y a pas de grille à juger.
#[derive(Resource, Default)]
pub struct Grille(pub Option<f32>);

/// Combien de points enfreignent une règle, et le premier : on sait où regarder.
type Faute = Option<(usize, (usize, usize))>;
fn compter(points: &[[u8; 3]], large: usize, faux: impl Fn(usize, usize, [u8; 3]) -> bool) -> Faute {
    let mut la = points.iter().enumerate().map(|(n, p)| (n % large, n / large, *p)).filter(|&(x, y, p)| faux(x, y, p)).map(|(x, y, _)| (x, y));
    la.next().map(|ici| (1 + la.count(), ici))
}
/// Les points d'une couleur étrangère à la palette.
fn hors_palette(points: &[[u8; 3]], large: usize) -> Faute { compter(points, large, |_, _, [r, v, b]| !PALETTE.contains(&u32::from_be_bytes([0, r, v, b]))) }
/// Les points qui n'ont pas la couleur du gros pixel où ils tombent.
fn hors_grille(points: &[[u8; 3]], large: usize, pas: usize) -> Faute { compter(points, large, |x, y, p| points[y / pas * pas * large + x / pas * pas] != p) }

pub fn juger(photo: On<ScreenshotCaptured>, grille: Res<Grille>, fenetre: Single<&Window, With<PrimaryWindow>>, mut sortie: MessageWriter<AppExit>) {
    let Ok(image) = photo.image.clone().try_into_dynamic() else { return };
    let image = image.to_rgb8();
    let (large, points) = (image.width() as usize, image.as_raw().as_chunks::<3>().0);
    // De loin ou de près, le pays et les panneaux n'ont pas les mêmes gros pixels : ils ont un diviseur commun.
    let pas = grille.0.map(|g| mesure::commun(g as u32, mesure::gros(fenetre.physical_height()) as u32) as usize);
    let fautes = [("hors de la palette", hors_palette(points, large)), ("hors de la grille", pas.and_then(|pas| hors_grille(points, large, pas)))];
    for (quoi, (n, (x, y))) in fautes.iter().filter_map(|f| Some((f.0, f.1?))) { eprintln!("Charte : {n} points {quoi}, le premier en {x},{y}."); }
    if fautes.iter().any(|f| f.1.is_some()) { sortie.write(AppExit::error()); }
    else { println!("Charte : palette tenue, {}.", pas.map_or("grille non jugée, la vue bouge".into(), |p| format!("grille de {p} tenue"))); }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une image juste passe ; un seul point changé se voit, et l'on dit où.
    #[test]
    fn un_point_faux_se_voit() {
        let teinte = |n: usize| { let [_, r, v, b] = PALETTE[n % PALETTE.len()].to_be_bytes(); [r, v, b] };
        // Quatre gros pixels de trois sur trois, et un bout du suivant, à droite comme en bas.
        let mut points: Vec<_> = (0..14 * 14).map(|n| teinte(n % 14 / 3 + n / 14 / 3 * 5)).collect();
        assert_eq!((hors_palette(&points, 14), hors_grille(&points, 14, 3)), (None, None));
        points[14 * 7 + 5] = teinte(99);
        assert_eq!((hors_palette(&points, 14), hors_grille(&points, 14, 3)), (None, Some((1, (5, 7)))));
        points[14 * 7 + 5] = [255, 0, 255];
        assert_eq!(hors_palette(&points, 14), Some((1, (5, 7))));
        assert!(hors_grille(&points, 14, 2).is_some());
    }

    /// Les fichiers du rendu, et ce qu'il y a dedans.
    fn sources() -> Vec<(String, String)> {
        let dossier = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/pixel")).unwrap();
        dossier.map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "rs")).map(|f| (f.file_name().unwrap().to_string_lossy().into(), std::fs::read_to_string(&f).unwrap())).collect()
    }

    /// Ce qui se pose tel quel à l'écran s'écrit dans la palette, et rien ici n'emprunte au hasard du monde.
    #[test]
    fn les_encres_sont_de_la_palette() {
        let sources = sources();
        for nom in ["interface.rs", "parchemin.rs", "frontispice.rs"] {
            let texte = &sources.iter().find(|s| s.0 == nom).unwrap().1;
            for h in texte.split("0x").skip(1).filter_map(|m| u32::from_str_radix(m.get(..6)?, 16).ok()) { assert!(PALETTE.contains(&h), "{nom} : #{h:06x} n'est pas dans la palette"); }
        }
        for (nom, texte) in &sources { for hasard in ["alea", "verbe"] { assert!(!texte.contains(&format!("{hasard}::")), "{nom} se sert de {hasard}"); } }
    }

    /// Chaque essai et chaque preuve que cite la charte existe, et chaque preuve y est citée.
    #[test]
    fn la_charte_cite_juste() {
        let (charte, code) = (include_str!("../../CHARTE_GRAPHIQUE.md"), sources().into_iter().map(|s| s.1).collect::<String>());
        let garde = charte.split("## Ce qui la fait tenir").nth(1).and_then(|s| s.split("\n## ").next()).expect("la charte ne dit plus ce qui la fait tenir");
        let cites: Vec<&str> = garde.split('`').skip(1).step_by(2).filter(|m| m.contains('_') && m.chars().all(|c| c.is_lowercase() || c == '_')).collect();
        for c in &cites { assert!(code.contains(&format!("fn {c}(")), "la charte cite {c}, qui n'existe pas"); }
        for p in include_str!("mesure.rs").split("#[kani::proof]").skip(1).filter_map(|s| s.split("fn ").nth(1)?.split('(').next()) { assert!(cites.contains(&p), "la charte ne cite pas la preuve {p}"); }
    }
}
