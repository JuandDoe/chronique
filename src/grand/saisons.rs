//! Le temps qu'il fait, d'une année à l'autre et d'un siècle à l'autre : une sécheresse s'installe, le froid descend, et une bonne année rattrape tout.
//!
//! Repères : `Saison` est une année ; `ecart()` dit de combien elle s'éloigne de l'ordinaire à un endroit, `recolte()` ce qu'il en reste dans les greniers. `long_cours()` est ce qui met des générations à changer.

use super::des::{brasser, bruit, nom};

/// Une année, vue du ciel.
#[derive(Clone, Copy, Debug)]
pub struct Saison { g: u64, an: i32, /// Ce que l'année a de plus froid ou de plus chaud partout, en degrés.
    pub partout: f32 }

/// Ce que valent la chaleur et la pluie d'un lieu pour qui sème : 1 quand tout va bien, 0 quand rien ne pousse.
pub fn vaut(chaud: f32, pluie: f32) -> f32 {
    let doux = ((chaud + 1.0) / 7.0).clamp(0.0, 1.0) * ((33.0 - chaud) / 9.0).clamp(0.0, 1.0);
    let mouille = ((pluie - 130.0) / 420.0).clamp(0.0, 1.0) - ((pluie - 1350.0) / 1700.0).clamp(0.0, 0.45);
    doux * mouille
}

/// Les grands mouvements : un siècle doux, un siècle froid.
pub fn long_cours(g: u64, an: i32) -> f32 {
    let t = an as f32;
    0.95 * bruit(g ^ nom("siècles"), t / 170.0, 0.5) + 0.55 * bruit(g ^ nom("décennies"), t / 41.0, 0.5)
}

impl Saison {
    /// `cendres` : ce que les volcans ont mis dans le ciel, en dixièmes de degré.
    pub fn new(graine: u64, an: i32, cendres: i32) -> Saison {
        let g = brasser(graine ^ nom("saisons"));
        Saison { g, an, partout: long_cours(g, an) + 0.35 * bruit(brasser(g ^ an as u64), 0.5, 0.5) - cendres as f32 / 10.0 }
    }
    /// L'écart de cette année, à cet endroit : en degrés, et en part de la pluie ordinaire.
    pub fn ecart(&self, x: f32, y: f32) -> (f32, f32) {
        let (t, an) = (self.an as f32, brasser(self.g ^ (self.an as u64).wrapping_mul(0x9E37_79B9)));
        // La sécheresse est une tache qui dérive lentement sur la carte, et qui met trente ans à passer.
        let lente = bruit(self.g ^ 1, x / 46.0 + t * 0.019, y / 46.0 + 9.5) + 0.5 * bruit(self.g ^ 2, x / 90.0 - t * 0.006, y / 90.0);
        (self.partout + 1.7 * bruit(an ^ 3, x / 60.0, y / 60.0), 0.42 * lente + 0.72 * bruit(an ^ 4, x / 34.0, y / 34.0))
    }
    /// Ce que la terre rend cette année, sur cent, pour un lieu dont on connaît l'ordinaire.
    pub fn recolte(&self, x: f32, y: f32, chaud: f32, pluie: f32) -> i32 {
        let (dc, dp) = self.ecart(x, y);
        let (a, b) = (vaut(chaud, pluie), vaut(chaud + dc, pluie * (1.0 + dp)));
        // Trop d'eau d'un coup couche les blés, trop peu les brûle, même dans un bon pays.
        let peine = (dp - 0.36).max(0.0) * 0.8 + (-0.10 - dp).max(0.0) * 0.75;
        ((b / a.max(0.05) * (1.03 + 0.16 * dp - peine)).clamp(0.08, 1.42) * 100.0) as i32
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_annees_se_suivent_et_ne_se_ressemblent_pas() {
        let v: Vec<i32> = (0..3000).map(|an| Saison::new(4, an, 0).recolte(100.0, 60.0, 11.0, 720.0)).collect();
        let m = v.iter().sum::<i32>() / 3000;
        assert!((86..=108).contains(&m), "en moyenne {m}");
        let mauvaises = v.iter().filter(|&&x| x < 75).count();
        assert!((60..700).contains(&mauvaises), "{mauvaises} mauvaises années sur trois mille");
        // Une marge du pays souffre plus que son cœur.
        let steppe = (0..3000).filter(|&an| Saison::new(4, an, 0).recolte(100.0, 60.0, 11.0, 330.0) < 75).count();
        assert!(steppe > mauvaises, "{steppe} contre {mauvaises}");
        // Une année sans été : la même, avec des cendres.
        assert!(Saison::new(4, 500, 40).recolte(100.0, 60.0, 7.0, 720.0) + 15 < Saison::new(4, 500, 0).recolte(100.0, 60.0, 7.0, 720.0));
    }
}
