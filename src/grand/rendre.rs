//! Rendre une fiche : en JSON pour la page, qui la met en forme, ou en markdown pour Obsidian.
//!
//! Repères : `Fiche::json()` garde les jetons, que la page change en liens ; `Fiche::markdown()` demande à `lien` ce que devient chacun.

use super::ames::{an, en_toutes_lettres};
use super::dits::{clair, milliers, relier};
use super::fiches::{Bloc, Fiche};
use super::vue::{js, liste};

impl Fiche {
    pub fn json(&self) -> String {
        let blocs = liste(&self.blocs, |b| match b {
            Bloc::Partie(s) => format!("[\"P\",{}]", js(s)),
            Bloc::Dit(s) => format!("[\"D\",{}]", js(s)),
            Bloc::Fort(s) => format!("[\"F\",{}]", js(s)),
            Bloc::Faits(v) => format!("[\"K\",{}]", liste(v, |(k, x)| format!("[{},{}]", js(k), js(x)))),
            Bloc::Fil(v) => format!("[\"T\",{}]", liste(v, |(d, s, p)| format!("[{d},{},{p}]", js(s)))),
            Bloc::Liste(v) => format!("[\"L\",{}]", liste(v, |s| js(s))),
            Bloc::Courbe(s, v) => format!("[\"C\",{},{}]", js(s), liste(v, |(d, n)| format!("[{d},{n}]"))),
            Bloc::Autre(s) => format!("[\"A\",{}]", js(s)),
            Bloc::Deux(v) => format!("[\"2\",{}]", liste(v, |x| liste(x, |s| js(s)))),
            Bloc::Table(h, v) => format!("[\"M\",{},{}]", liste(h, |s| js(s)), liste(v, |x| liste(x, |s| js(s)))),
            Bloc::Braises(v) => format!("[\"B\",{}]", liste(v, |(q, n, s)| format!("[{},{n},{}]", js(q), js(s)))),
            Bloc::Geste(g, n, s) => format!("[\"G\",{},{n},{}]", js(g), js(s)),
        });
        format!("{{\"titre\":{},\"sous\":{},\"lieu\":{},\"date\":{},\"blocs\":{blocs}}}", js(&self.titre), js(&self.sous), self.lieu.map_or("null".into(), |l| l.to_string()), self.date.map_or("null".into(), |d| d.to_string()))
    }

    /// `lien` reçoit la lettre, le numéro et le nom, et rend un lien s'il y a une page au bout, le nom sinon.
    pub fn markdown(&self, mut lien: impl FnMut(char, u32, &str) -> String) -> String {
        let mut r = |s: &str| relier(s, &mut lien);
        let mut o = format!("# {}\n\n", clair(&self.titre));
        if !self.sous.is_empty() { o += &format!("*{}*\n\n", r(&self.sous)); }
        for b in &self.blocs {
            match b {
                Bloc::Partie(s) => o += &format!("## {}\n\n", r(s)),
                Bloc::Dit(s) => o += &format!("{}\n\n", r(s)),
                Bloc::Fort(s) => o += &format!("> {}\n\n", r(s)),
                Bloc::Faits(v) => { for (k, x) in v { o += &format!("- **{k}** : {}\n", r(x)); } o.push('\n'); }
                Bloc::Fil(v) => { let mut avant = i32::MIN; for (d, s, p) in v { let a = an(*d); o += &if a == avant { format!("- {}\n", r(s)) } else if *p >= 60 { format!("- **{a}** {}\n", r(s)) } else { format!("- {a} · {}\n", r(s)) }; avant = a; } o.push('\n'); }
                Bloc::Liste(v) => { for s in v { o += &format!("- {}\n", r(s)); } o.push('\n'); }
                Bloc::Courbe(s, v) => o += &courbe(s, v),
                Bloc::Autre(s) => o += &format!("> [!note] {}\n\n", r(s)),
                Bloc::Deux(v) => { o += "| | Ici | Là-bas |\n|---|---|---|\n"; for x in v { o += &format!("| {} | {} | {} |\n", x[0], r(&x[1]), r(&x[2])); } o.push('\n'); }
                Bloc::Table(h, v) => {
                    o += &format!("| {} |\n", h.join(" | "));
                    o += &format!("| {} |\n", h.iter().map(|_| "---").collect::<Vec<_>>().join(" | "));
                    for x in v { o += &format!("| {} |\n", x.iter().map(|s| r(s)).collect::<Vec<_>>().join(" | ")); }
                    o.push('\n');
                }
                Bloc::Braises(v) => { for (q, _, s) in v { o += &format!("- {}. {}\n", r(q), r(s)); } o.push('\n'); }
                Bloc::Geste("feuilleton", n, _) if *n > 0 => o += &format!("{}\n\n", r("⟦h1|Lire le feuilleton⟧ · ⟦h0|Tous les épisodes⟧")),
                Bloc::Geste(..) => {}
            }
        }
        o
    }
}

/// Une courbe en huit hauteurs, qui se lit dans n'importe quel éditeur.
fn courbe(s: &str, v: &[(i32, i64)]) -> String {
    let haut = v.iter().map(|x| x.1).max().unwrap_or(0).max(1);
    if v.len() < 3 { return String::new(); }
    let k = v.len().div_ceil(72);
    let t: String = v.chunks(k).map(|c| { let m = c.iter().map(|x| x.1).max().unwrap_or(0); ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'][(m * 7 / haut).clamp(0, 7) as usize] }).collect();
    format!("{s}, de {} à {} :\n\n`{t}` jusqu'à {}\n\n", en_toutes_lettres(v[0].0), en_toutes_lettres(v[v.len() - 1].0), milliers(haut))
}
