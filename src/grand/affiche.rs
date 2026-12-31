//! Une affiche à imprimer, tirée des annales. Le relief est une image au kilomètre, tout le reste se lit à n'importe quelle échelle.
//!
//! Repères : `affiche()` compose une feuille au format A, `carte_de_fin()` place les noms sans les superposer, `peuplement()` date chaque relevé et `dates()` choisit des épisodes du feuilleton.

use super::ames::{an, DEBARQUEMENT};
use super::dits::{clair, majuscule, milliers};
use super::fiches::{ans, combien};
use super::image::{base64, png};
use super::loupe::Loupe;
use super::PAS;
use std::cmp::Reverse;
use std::fmt::Write;

const LARGEUR: f32 = 1060.;
const GAUCHE: f32 = 70.;
const HAUT: f32 = 222.;

fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }

/// Largeur approchée en cadratins. Les noms sont posés avec un peu de marge pour les différences de police.
fn largeur(s: &str) -> f32 {
    s.chars().map(|c| match c {
        ' ' | '\u{202f}' | '\'' | '’' | '.' | ',' | 'i' | 'j' | 'l' | 't' | 'f' | 'r' => 0.34,
        'm' | 'w' | 'œ' | 'M' | 'W' | 'Œ' => 0.96, c if c.is_uppercase() => 0.78, _ => 0.56,
    }).sum()
}

fn lignes(s: &str, largeur_max: f32, nombre: usize) -> Vec<String> {
    let mut v = vec![String::new()];
    for mot in s.split_ascii_whitespace() {
        let i = v.len() - 1;
        if largeur(&v[i]) + largeur(mot) + 0.34 > largeur_max {
            if v.len() == nombre {
                // Quand c'est possible, finir sur une phrase entière.
                for j in (0..=i).rev() {
                    if let Some(fin) = v[j].rfind(['.', '?', '!']) {
                        v[j].truncate(fin + 1);
                        v.truncate(j + 1);
                        return v;
                    }
                }
                v[i].push('…');
                break;
            }
            v.push(String::new());
        }
        let ligne = v.last_mut().unwrap();
        if !ligne.is_empty() { ligne.push(' '); }
        ligne.push_str(mot);
    }
    v
}

impl Loupe {
    /// Le fichier contient sa propre carte. Pas besoin du programme ni du réseau pour le lire.
    pub fn affiche(&self) -> String {
        let duree = match self.an() - 1 { 0 => "Le débarquement".into(), 1 => "Un an d’histoire".into(), 1000 => "Mille ans d’histoire".into(), n => format!("{} d’histoire", ans(n)) };
        let taille = self.taille.nom().to_uppercase();
        let graine = self.graine;
        let mut o = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 1697" lang="fr">
<title>{duree} · {taille} n° {graine}</title>
<style>
@page {{size:420mm 594mm;margin:0}}
text {{font-family:"Liberation Serif",Georgia,serif;fill:#203438}}
.marque {{font-family:"Liberation Sans",sans-serif;font-size:15px;letter-spacing:3px;fill:#8c3d26;font-weight:bold}}
.nom {{font-weight:bold;fill:#ffefc9;stroke:#122e32;stroke-width:4px;stroke-linejoin:round;paint-order:stroke}}
.an {{fill:#963e25;font-style:italic}}
.ligne {{fill:none;stroke:#a88351;stroke-width:1}}
</style>
<rect width="1200" height="1697" fill="#f7eed7"/>
<path class="ligne" d="M27 27H1173V1670H27Z M33 33H1167V1664H33Z M70 82H552 M648 82H1130"/>
<g transform="translate(600 82) scale(.8)" fill="#963e25">
<circle class="ligne" r="20"/><path d="M0 -33L6 -6L31 0L6 6L0 33L-6 6L-31 0L-6 -6Z"/><circle fill="#f7eed7" r="4"/>
</g>
<text x="70" y="70" class="marque">CHRONIQUE</text>
<text x="1130" y="70" text-anchor="end" class="marque">{taille} N° {graine}</text>
<text x="600" y="162" font-size="68" text-anchor="middle">{duree}</text>"##);
        let vies = combien(self.registre.suivant() as i64 - 1, "vie", "vies");
        let lieux = combien(self.lieux.len() as i64, "lieu fondé", "lieux fondés");
        let guerres = combien(self.guerres.len() as i64, "guerre", "guerres");
        writeln!(o, r#"<text x="600" y="196" text-anchor="middle" font-size="24" font-style="italic">{vies}　·　{lieux}　·　{guerres}</text>"#).unwrap();
        let bas = self.carte_de_fin(&mut o);
        self.peuplement(&mut o, bas);
        self.dates(&mut o);
        writeln!(o, r#"<path class="ligne" d="M70 1606H1130"/><text x="600" y="1642" font-size="22" text-anchor="middle" font-style="italic">{}</text></svg>"#,
            xml(&match self.population() { 0 => "Il ne reste personne.".into(), 1 => "Une personne vit encore ici.".into(), n => format!("{} personnes vivent encore ici.", milliers(n as i64)) })).unwrap();
        o
    }

    fn carte_de_fin(&self, o: &mut String) -> f32 {
        let (l, h) = self.taille.points();
        let pas = LARGEUR / l as f32;
        let hauteur = h as f32 * pas;
        let bas = HAUT + hauteur;
        let fond = base64(&png(l, h, &self.carte.peindre(true)));
        writeln!(o, r#"<rect class="ligne" x="65" y="217" width="1070" height="{}"/>
<image x="{GAUCHE}" y="{HAUT}" width="{LARGEUR}" height="{hauteur}" href="data:image/png;base64,{fond}"/>"#, hauteur + 10.).unwrap();
        // La première ville garde son losange, même s'il n'en reste plus une pierre.
        let premier = self.evts[0].lieu as usize;
        let point = |k| { let (x, y) = self.point(k); (GAUCHE + x as f32 * pas, HAUT + y as f32 * pas) };
        let mut villes: Vec<_> = (0..self.lieux.len()).filter(|&k| k == premier || self.lieux[k].vivant()).collect();
        villes.sort_unstable_by_key(|&k| (k != premier, Reverse(self.lieux[k].ames.len()), k));
        writeln!(o, r##"<g fill="#fff1ba" opacity=".8">"##).unwrap();
        for &k in &villes {
            let (x, y) = point(k);
            let rayon = ((self.lieux[k].ames.len() as f32).sqrt() * 0.023 + 0.55).min(4.);
            writeln!(o, r#"<circle cx="{x:.1}" cy="{y:.1}" r="{rayon:.1}"/>"#).unwrap();
        }
        o.push_str("</g>\n");
        // Ce que la terre d'avant a laissé : une croix par site, plus discrète que les villes.
        writeln!(o, r##"<g class="sites-d-avant" stroke="#6b4a2f" stroke-width="1.3" fill="none" opacity=".85">"##).unwrap();
        for s in &self.avant.sites {
            let (cx, cy) = self.carte.ou(s.case as usize);
            let (x, y) = (GAUCHE + (cx * PAS as i32 + PAS as i32 / 2) as f32 * pas, HAUT + (cy * PAS as i32 + PAS as i32 / 2) as f32 * pas);
            writeln!(o, r#"<path d="M{:.1} {:.1}L{:.1} {:.1}M{:.1} {:.1}L{:.1} {:.1}"/>"#, x - 3., y - 3., x + 3., y + 3., x - 3., y + 3., x + 3., y - 3.).unwrap();
        }
        o.push_str("</g>\n");
        let mut occupe = vec![(1028., HAUT, 1130., HAUT + 118.), (70., bas - 77., 280., bas)];
        for &k in villes.iter().take(120) {
            if occupe.len() >= 16 { break; }
            let (x, y) = point(k);
            let nom = &self.lieux[k].nom;
            let taille = if k == premier { 24. } else { 19. };
            let long = largeur(nom) * taille;
            let place = [(x + 12., y + 6.), (x - 12. - long, y + 6.), (x - long / 2., y - 16.), (x - long / 2., y + 31.)];
            for (a, b) in place {
                let (x0, y0, x1, y1) = ((a - 6.).min(x - 9.), (b - taille).min(y - 9.), (a + long + 6.).max(x + 9.), (b + 8.).max(y + 9.));
                if x0 < GAUCHE || x1 > 1130. || y0 < HAUT || y1 > bas || occupe.iter().any(|&(u, v, r, s)| x0 < r && x1 > u && y0 < s && y1 > v) { continue; }
                occupe.push((x0, y0, x1, y1));
                let forme = if k == premier { r#"<path d="M0 -9L9 0L0 9L-9 0Z"/>"# } else { r#"<circle r="4.3"/>"# };
                writeln!(o, r##"<g transform="translate({x:.1} {y:.1})" stroke="#fef0c2" stroke-width="2.5" fill="#8b3022">{forme}</g>
<text x="{a:.1}" y="{b:.1}" font-size="{taille}" class="nom">{}</text>"##, xml(nom)).unwrap();
                break;
            }
        }
        let km = match l { 768 => 100, 2048 => 250, _ => 500 };
        let barre = km as f32 * pas;
        writeln!(o, r##"<g transform="translate(1074 289)" fill="#fbefca" stroke="#223738">
<circle fill="none" stroke="#fbefca" r="19"/><path d="M0 -30L6 -5L26 0L6 5L0 30L-6 5L-26 0L-6 -5Z"/><path fill="#943822" d="M0 -30V0L6 -5Z"/>
<text y="-34" class="nom" font-size="17" text-anchor="middle">N</text></g>
<g transform="translate(96 {})"><text class="nom" y="-10" font-size="17">{km} km</text>
<path stroke="#203438" stroke-width="6" d="M0 0h{barre}"/><path stroke="#ffefc9" stroke-width="3" d="M0 0h{barre}"/></g>"##, bas - 25.).unwrap();
        let ville = xml(&clair(&self.a_l(premier as u16)));
        writeln!(o, r#"<text x="70" y="{}" font-size="19">◆ Débarquement {ville}　 ·　 ● Villes et villages habités à la fin des annales</text>"#, bas + 34.).unwrap();
        writeln!(o, r#"<text x="70" y="{}" font-size="19">Sites de la terre d'avant : une croix par site</text>"#, bas + 56.).unwrap();
        bas
    }

    /// La hauteur représente les habitants des lieux. Les soldats en campagne sont comptés à part dans le registre.
    fn peuplement(&self, o: &mut String, bas: f32) {
        let v: Vec<_> = self.annales.cliches.iter().map(|c| (c.date, c.gens.iter().map(|&g| g as i64).sum::<i64>())).collect();
        let haut = v.iter().map(|x| x.1).max().unwrap_or(0);
        let x = |d| GAUCHE + LARGEUR * (d - DEBARQUEMENT) as f32 / (self.date - DEBARQUEMENT).max(1) as f32;
        let y = |n| 1120. - (1120. - bas - 108.) * n as f32 / haut.max(1) as f32;
        let mut courbe = String::new();
        for (d, n) in v { write!(courbe, "L{:.1} {:.1}", x(d), y(n)).unwrap(); }
        let titre = bas + 81.;
        let pic = milliers(haut);
        writeln!(o, r##"<text x="70" y="{titre}" class="marque">HABITANTS DES VILLES ET VILLAGES</text>
<text x="1130" y="{titre}" text-anchor="end" font-size="21">Maximum relevé　{pic}</text>
<path class="ligne" stroke-dasharray="3 5" d="M70 {}H1130 M70 {}H1130"/>
<path fill="#44706b" d="M70 1120{courbe}V1120Z"/>
<path class="ligne" d="M70 1120H1130"/>"##, y(haut), y(haut / 2)).unwrap();
        let duree = self.an() - 1;
        let pas = [1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000].into_iter().find(|&n| n * 6 >= duree).unwrap_or(1000);
        for a in (0..duree).step_by(pas as usize).filter(|a| (duree - a) * 10 >= duree).chain([duree]) {
            let px = x(DEBARQUEMENT + a * 12);
            let (mot, ancre) = if a == 0 { ("Débarquement".into(), "start") } else { (format!("an {a}"), if a == duree { "end" } else { "middle" }) };
            writeln!(o, r#"<path class="ligne" d="M{px} 1120v6"/><text x="{px}" y="1147" text-anchor="{ancre}" font-size="17">{mot}</text>"#).unwrap();
        }
    }

    fn dates(&self, o: &mut String) {
        let v = self.episodes();
        let n = v.len().min(6);
        if n == 1 {
            let recit = clair(&self.dire(v[0].jour));
            o.push_str(r#"<g text-anchor="middle"><text x="600" y="1260" class="an" font-size="44">Le débarquement</text>"#);
            for (j, ligne) in lignes(&recit, 30., 7).iter().enumerate() {
                writeln!(o, r#"<text x="600" y="{}" font-size="29">{}</text>"#, 1320 + j * 38, xml(ligne)).unwrap();
            }
            o.push_str("</g>");
            return;
        }
        let colonnes = if n > 3 { 2 } else { 1 };
        let pas = 386 / n.div_ceil(colonnes).max(1);
        o.push_str(r#"<path class="ligne" d="M70 1185H421 M779 1185H1130"/><text class="marque" x="600" y="1190" text-anchor="middle">AU FIL DES GÉNÉRATIONS</text>"#);
        for i in 0..n {
            let e = v[i * (v.len() - 1) / (n - 1).max(1)].jour;
            let x = 70 + (i % colonnes) * 545;
            let y = 1242 + i / colonnes * pas;
            let annee = an(self.evts[e as usize].date);
            let titre = majuscule(&clair(&self.titre_de(e)));
            let place = if colonnes == 1 { 960. } else { 425. };
            let corps = (place / largeur(&titre).max(1.)).min(26.);
            writeln!(o, r#"<g transform="translate({x} {y})"><text class="an" font-size="29">{annee}</text>
<text x="83" font-size="{corps:.1}" font-weight="bold">{}</text>"#, xml(&titre)).unwrap();
            let texte = clair(&self.dire(e));
            for (j, ligne) in lignes(&texte, place / 19., 3).iter().enumerate() {
                writeln!(o, r#"<text x="83" y="{}" font-size="19">{}</text>"#, 28 + j * 23, xml(ligne)).unwrap();
            }
            o.push_str("</g>\n");
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};
    #[test]
    fn une_affiche_tient_sur_une_feuille_des_la_premiere_annee() {
        let mut t = Terre::creer(u64::MAX, Taille::Royaume, None).unwrap();
        t.passer_un_an();
        let w = Loupe::new(t);
        let s = w.affiche();
        assert!(s.contains("Un an d’histoire") && s.contains("18446744073709551615"));
        assert!(s.contains("data:image/png;base64,iVBOR") && s.contains(&xml(&w.lieux[0].nom)));
        assert_eq!(s.matches("class=\"an\"").count(), 1);
        // « NaN » peut se trouver dans les octets de l'image encodée en base64.
        let (avant, fin) = s.split_once("data:image/png;base64,").unwrap();
        let (image, apres) = fin.split_once('"').unwrap();
        assert!(image.starts_with("iVBOR") && !avant.contains("NaN") && !apres.contains("NaN"));
        assert!(!s.contains('⟦'));
        // Les sites de la terre d'avant sont sur la carte : une croix chacun, et leur légende.
        let (_, suite) = s.split_once(r#"<g class="sites-d-avant""#).unwrap();
        let (croix, _) = suite.split_once("</g>").unwrap();
        assert_eq!(croix.matches("<path").count(), w.avant.sites.len());
        assert!(s.contains("Sites de la terre d'avant : une croix par site"));
        assert_eq!(xml("A & B < C > D"), "A &amp; B &lt; C &gt; D");
        assert_eq!(lignes("Il meurt. Il laisse trois enfants.", 6., 1), ["Il meurt."]);
    }
}
