//! Le fond de la carte, tel que la page le peint : l'altitude au kilomètre, les lacs, le ciel, chaque cours d'eau de l'embouchure à la source, et les chemins qui relient les villages.
//!
//! Repères : `Terre::fond()` ne donne que des mesures ; les ombres, les couleurs et tout ce qui manque entre deux points se calculent sur la carte graphique (`web/terre.js`). Les fleuves et les routes viennent de `traces.rs`.

use super::carte::Sous;
use super::climat::Biome;
use super::traces::{Traces, SEIZE};
use super::vue::{liste, Paquet};
use super::{Terre, PAS};

impl Terre {
    /// Tout ce qu'il faut pour peindre la terre sans les hommes, et leurs chemins.
    pub fn fond(&self, traces: &Traces) -> Vec<u8> {
        let mut p = Paquet::default();
        let c = &self.carte;
        let r = &c.relief;
        p.dire("l", r.l.to_string());
        p.dire("h", r.h.to_string());
        p.dire("pas", PAS.to_string());
        // Au quart de mètre : une plage à soixante centimètres n'est pas la mer.
        p.signes("z", r.z.iter().map(|&z| if z > 0.0 { (z * 4.0).clamp(2.0, 32_000.0) } else { (z * 4.0).clamp(-32_000.0, -2.0) } as i16).collect());
        p.octets("lac", c.eaux.lac.iter().map(|&x| if x > 0 { 255 } else { 0 }).collect());
        // La chaleur comme au bord de la mer : chaque point retire la sienne selon sa hauteur.
        p.octets("chaud", c.ciel.chaud.iter().zip(&c.cases).map(|(&t, k)| ((t + k.z.max(0) as f32 * 0.006 + 40.0) * 3.0).clamp(0.0, 255.0) as u8).collect());
        p.octets("pluie", c.ciel.pluie.iter().map(|&x| (x / 13.0).clamp(0.0, 255.0) as u8).collect());
        let seizes = |x: f32| (x * SEIZE).clamp(0.0, 65_535.0) as u16;
        let v = &traces.eaux;
        p.longs("f_n", v.iter().map(|x| x.len() as u32).collect());
        p.courts("f_x", v.iter().flatten().map(|q| seizes(q[0])).collect());
        p.courts("f_y", v.iter().flatten().map(|q| seizes(q[1])).collect());
        p.courts("f_debit", v.iter().flatten().map(|q| q[2] as u16).collect());
        let v = &traces.routes;
        p.courts("r_a", v.iter().map(|x| x.a).collect());
        p.courts("r_b", v.iter().map(|x| x.b).collect());
        p.courts("r_n", v.iter().map(|x| x.points.len() as u16).collect());
        p.courts("r_x", v.iter().flat_map(|x| &x.points).map(|q| seizes(q[0])).collect());
        p.courts("r_y", v.iter().flat_map(|x| &x.points).map(|q| seizes(q[1])).collect());
        p.dire("volcans", liste(&r.volcans, |v| format!("[{},{},{}]", v.x, v.y, v.haut)));
        p.dire("mines", liste(c.cases.iter().enumerate().filter(|x| x.1.mine != Sous::Rien), |(i, k)| { let (x, y) = c.ou(i); format!("[{},{},{}]", x * PAS as i32 + 2, y * PAS as i32 + 2, k.mine as u8) }));
        p.octets("biome", c.cases.iter().map(|k| Biome::TOUS.iter().position(|&b| b == k.biome).unwrap_or(0) as u8).collect());
        p.finir()
    }
}
