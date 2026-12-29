//! Le monde où tu n'es jamais venu : la même graine, les mêmes années, sans toi. Ce qu'il en sort est dans `sim/suites.rs`.
//!
//! Repères : Le monde sans le joueur : la même graine revécue (`sans_moi()`), comparée (`Ecarts`), et ce qui descend de ses actes (`suites_de()`). Aussi : `src/sim/suites.rs`, `jeu/src/ombres.rs`.

use super::*;

/// Ce que l'autre monde a gardé, et ceux d'ici qui y vivent encore.
#[derive(Clone, Debug)]
pub struct Ailleurs { pub recit: String, pub ombres: Vec<Pid> }

const LIGNES: usize = 4;

impl Bulle {
    /// Revit tout depuis le jour de ton arrivée, sans toi. Quelques secondes, et rien ne change ici.
    pub fn sans_moi(&self) -> Ailleurs {
        let w = &self.w;
        let depuis = self.vies.first().map_or(w.date, |v| v.debut);
        let mut autre = partie::Depart::monde_de(w.cfg.graine, (depuis - AN_DEBUT * 12) / 12, w.cfg.population);
        let avant = autre.personnes.len();
        autre.avancer(w.date - autre.date);
        let nous: Vec<Pid> = self.vies.iter().map(|v| v.qui).collect();
        let x = w.comparer(&autre, avant, depuis, &nous);
        let (ici, la) = (Plume::new(w), Plume::new(&autre));
        let couper = |v: Vec<String>| { let n = v.len(); let mut v: Vec<String> = v.into_iter().take(LIGNES).collect(); if n > LIGNES { v.push(format!("et {} autre{}", n - LIGNES, if n - LIGNES > 1 { "s" } else { "" })); } v.into_iter().map(|t| format!("    {t}\n")).collect::<String>() };
        let ans = (w.date - depuis) / 12;
        let mut t = format!("LE MONDE SANS TOI\nLa même graine, et {} où personne n'est arrivé ce jour-là.\n", match ans { 0 => "la même année".into(), 1 => "la même année, plus une".into(), n => format!("les mêmes {n} ans") });
        let maison = |w: &Monde, m: Mid| if m < w.maisons.len() { format!("les {}", w.nom_maison(m)) } else { "personne".into() };
        let chef = |w: &Monde, m: Mid| w.decideur(m).map_or("personne".into(), |p| w.nom(p));
        t += &if (x.trones.0, chef(w, x.trones.0)) == (x.trones.1, chef(&autre, x.trones.1)) { format!("\nSur le Haut-Siège, le même visage : {}.\n", chef(w, x.trones.0)) }
            else { format!("\nSur le Haut-Siège, {} ({}). Ici, c'est {} ({}).\n", chef(&autre, x.trones.1), maison(&autre, x.trones.1), chef(w, x.trones.0), maison(w, x.trones.0)) };
        // Celui dont on a repris la vie a eu la sienne, là-bas.
        for &p in nous.iter().filter(|&&p| p < avant) {
            let q = &autre.personnes[p];
            t += &format!("\n{}, sans toi : {}.\n", w.nom(p), match q.mort { Some(d) => format!("mort{} en {}, {}", w.e(p), an(d), la.texte(&q.cause_mort, false)), None => format!("toujours en vie à {}, {} ans", autre.lieux[q.lieu].nom, autre.age(p)) });
        }
        if !x.perdus.is_empty() { t += "\nMorts ici, et qui y vivent encore :\n"; t += &couper(x.perdus.iter().map(|&(p, par)| format!("{}, {}{}", w.nom(p), ici.texte(&w.personnes[p].cause_mort, false), if par { ". Cela remonte jusqu'à toi" } else { "" })).collect()); }
        if !x.sauves.is_empty() { t += "\nVivants ici, et morts là-bas :\n"; t += &couper(x.sauves.iter().map(|(p, d, c)| format!("{}, {} en {}", w.nom(*p), la.texte(c, false), an(*d))).collect()); }
        if !x.maisons.1.is_empty() { t += "\nDes maisons éteintes ici, et qui y tiennent toujours :\n"; t += &couper(x.maisons.1.iter().map(|&m| maison(w, m)).collect()); }
        if !x.maisons.0.is_empty() { t += "\nDes maisons d'ici qui n'y sont plus :\n"; t += &couper(x.maisons.0.iter().map(|&m| maison(w, m)).collect()); }
        if !x.terres.is_empty() { t += "\nDes villages qui n'y ont pas le même maître :\n"; t += &couper(x.terres.iter().map(|&(l, a, b)| format!("{} : là-bas {}, ici {}", w.lieux[l].nom, maison(&autre, b), maison(w, a))).collect()); }
        if !x.unions.is_empty() { t += "\nDes gens qui y ont dormi à côté de quelqu'un d'autre :\n"; t += &couper(x.unions.iter().map(|&(p, a, b)| format!("{} : là-bas {}, ici {}", w.nom(p), w.nom(b), w.nom(a))).collect()); }
        if x.perdus.is_empty() && x.sauves.is_empty() && x.terres.is_empty() { t += "\nPour l'instant, on ne verrait pas la différence.\n"; }
        t += &format!("\n{} événements ici depuis ton arrivée, dont {} qui descendent de tes actes. {} morts ici, {} là-bas.\n", x.suites.1, x.suites.0, x.morts.0, x.morts.1);
        t += "Le reste n'est la faute de personne : un pas de plus dans une rue, et tous les dés du monde tombent autrement.\n";
        // Ceux d'ici qui y sont encore, et dont la mort remonte à nous.
        let ombres = x.perdus.iter().filter(|k| w.personnes[k.0].lieu == self.lieu).map(|k| k.0).take(12).collect();
        Ailleurs { recit: t, ombres }
    }
}
