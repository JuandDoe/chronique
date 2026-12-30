//! L'affichage dans le terminal : couleurs, cadres et ornements, sans aucune dépendance.
//!
//! Repères : Couleurs, cadres, graphiques et repli du texte dans le terminal. `Niveau` et `Signes` disent ce qu'il sait montrer : tout ornement a sa version pauvre ; rien que la bibliothèque standard.

use crate::modele::Genre;
use std::env;
use std::io::IsTerminal;

/// Largeur maximale d'une ligne dessinée : au-delà, le texte devient pénible à lire.
const LARGEUR_MAX: usize = 96;

/// Une couleur de la palette du terminal : le thème de chacun décide de sa nuance.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Couleur {
    Rouge,
    Vert,
    Jaune,
    Bleu,
    Magenta,
    Cyan,
    Gris,
}

impl Couleur {
    fn code(self) -> u8 {
        match self {
            Couleur::Rouge => 31,
            Couleur::Vert => 32,
            Couleur::Jaune => 33,
            // Le bleu ordinaire se perd sur un fond noir.
            Couleur::Bleu => 94,
            Couleur::Magenta => 35,
            Couleur::Cyan => 36,
            Couleur::Gris => 90,
        }
    }
    /// La même, dans nos nuances : lisible quel que soit le thème.
    fn nuance(self) -> Nuance {
        match self {
            Couleur::Rouge => BRAISE,
            Couleur::Vert => [60, 145, 80],
            Couleur::Jaune => OR,
            Couleur::Bleu => [65, 125, 200],
            Couleur::Magenta => [160, 95, 200],
            Couleur::Cyan => [25, 140, 150],
            Couleur::Gris => [125, 125, 125],
        }
    }
}

/// Ce qu'on demande à un bout de texte : des attributs et, au plus, une couleur.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Style {
    pub couleur: Option<Couleur>,
    pub gras: bool,
    pub attenue: bool,
    pub italique: bool,
    pub souligne: bool,
}

impl Style {
    pub const fn new() -> Self {
        Style { couleur: None, gras: false, attenue: false, italique: false, souligne: false }
    }
    pub const fn couleur(mut self, c: Couleur) -> Self { self.couleur = Some(c); self }
    pub const fn gras(mut self) -> Self { self.gras = true; self }
    pub const fn attenue(mut self) -> Self { self.attenue = true; self }
    pub const fn italique(mut self) -> Self { self.italique = true; self }
    pub const fn souligne(mut self) -> Self { self.souligne = true; self }
    fn vide(&self) -> bool { *self == Style::default() }
    fn codes(&self, niveau: Niveau) -> String {
        let mut v = vec![];
        if self.gras { v.push("1".to_string()); }
        if self.attenue { v.push("2".to_string()); }
        if self.italique { v.push("3".to_string()); }
        if self.souligne { v.push("4".to_string()); }
        if let Some(c) = self.couleur { v.push(match niveau { Niveau::Vraies => { let n = c.nuance(); format!("38;2;{};{};{}", n[0], n[1], n[2]) } Niveau::Nuancier => format!("38;5;{}", dans_le_nuancier(c.nuance())), _ => c.code().to_string() }); }
        format!("\x1b[{}m", v.join(";"))
    }
}

/// Combien de couleurs le terminal sait montrer. Dans le doute, on prend moins.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Niveau { Aucune, Seize, Nuancier, Vraies }

/// Les signes qu'on peut dessiner : de l'ASCII, les traits que connaît même la console de Linux, ou tout.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Signes { Ascii, Sobres, Riches }

/// Une nuance à nous. Assez moyenne pour se lire sur fond noir comme sur fond blanc : un test le mesure.
pub type Nuance = [u8; 3];
pub const OR: Nuance = [176, 125, 20];
pub const BRAISE: Nuance = [200, 70, 60];

/// Six familles d'événements. Chacune a son signe et sa couleur : qui ne distingue pas l'un voit l'autre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Famille { Sang, Merveille, Vie, Pouvoir, Deuil, Reste }

impl Famille {
    pub const TOUTES: [Famille; 6] = [Famille::Sang, Famille::Pouvoir, Famille::Vie, Famille::Merveille, Famille::Deuil, Famille::Reste];
    pub fn nom(self) -> &'static str { match self { Famille::Sang => "le sang", Famille::Merveille => "le cœur et la magie", Famille::Vie => "la vie", Famille::Pouvoir => "le pouvoir", Famille::Deuil => "le deuil", Famille::Reste => "le reste" } }
    fn couleur(self) -> Couleur { match self { Famille::Sang => Couleur::Rouge, Famille::Merveille => Couleur::Magenta, Famille::Vie => Couleur::Vert, Famille::Pouvoir => Couleur::Bleu, Famille::Deuil => Couleur::Gris, Famille::Reste => Couleur::Jaune } }
    pub fn nuance(self) -> Nuance { self.couleur().nuance() }
}

/// La nuance la plus proche dans le cube de 256 couleurs.
fn dans_le_nuancier(n: Nuance) -> u8 {
    const CRANS: [i32; 6] = [0, 95, 135, 175, 215, 255];
    let k = n.map(|v| (0..6).min_by_key(|&i| (CRANS[i] - v as i32).abs()).unwrap() as u8);
    16 + 36 * k[0] + 6 * k[1] + k[2]
}

fn melange(a: Nuance, b: Nuance, part: f32) -> Nuance { std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * part.clamp(0.0, 1.0)).round() as u8) }

/// Le terminal tel qu'on peut l'utiliser : avec ou sans couleur, avec ou sans ornements.
#[derive(Clone, Debug)]
pub struct Terminal {
    niveau: Niveau,
    signes: Signes,
    /// Quelqu'un regarde, et une ligne peut se réécrire.
    anime: bool,
    largeur: usize,
}

impl Terminal {
    /// Lit le terminal de la sortie standard.
    pub fn detecter() -> Self { Self::pour(std::io::stdout().is_terminal()) }

    /// Lit le terminal de la sortie d'erreur.
    pub fn detecter_erreur() -> Self { Self::pour(std::io::stderr().is_terminal()) }

    /// Un terminal sans couleur ni ornement, largeur fixée : pour les tests ou une sortie neutre.
    pub fn simple(largeur: usize) -> Self {
        Terminal { niveau: Niveau::Aucune, signes: Signes::Ascii, anime: false, largeur: largeur.clamp(20, LARGEUR_MAX) }
    }

    fn pour(tty: bool) -> Self {
        let var = |k: &str| env::var(k).ok();
        let largeur = if tty { largeur_native() } else { None };
        Self::configurer(tty, &var, largeur, systeme_pret())
    }

    fn configurer(tty: bool, var: &dyn Fn(&str) -> Option<String>, native: Option<usize>, systeme: bool) -> Self {
        let non_vide = |k: &str| var(k).is_some_and(|v| !v.is_empty());
        let actif = |k: &str| var(k).is_some_and(|v| !v.is_empty() && v != "0");
        let term = var("TERM").unwrap_or_default();
        let dumb = term == "dumb";
        let interdit = non_vide("NO_COLOR") || var("CLICOLOR").is_some_and(|v| v == "0") || dumb;
        let force = actif("CLICOLOR_FORCE") || actif("FORCE_COLOR");
        let supporte = systeme || force;
        let couleurs = !interdit && (tty || force) && supporte;
        let niveau = if couleurs { niveau(&term, var) } else { Niveau::Aucune };
        // Une langue réglée sans UTF-8 ne connaît pas nos traits. Sans réglage du tout, le terminal les connaît presque toujours.
        let langue = ["LC_ALL", "LC_CTYPE", "LANG"].into_iter().filter_map(var).find(|v| !v.is_empty()).map(|v| v.to_lowercase());
        let utf8 = langue.is_none_or(|v| v.contains("utf-8") || v.contains("utf8"));
        let signes = if dumb || !(tty || force) || !supporte || !utf8 { Signes::Ascii } else if term == "linux" || term.starts_with("vt") { Signes::Sobres } else { Signes::Riches };
        let colonnes = var("COLUMNS").and_then(|v| v.trim().parse::<usize>().ok()).filter(|&n| n >= 20);
        let brut = colonnes.or(native).unwrap_or(80);
        let largeur = brut.saturating_sub(2).clamp(20, LARGEUR_MAX);
        Terminal { niveau, signes, anime: tty && systeme && !dumb, largeur }
    }

    pub fn largeur(&self) -> usize { self.largeur }
    pub fn couleurs(&self) -> bool { self.niveau > Niveau::Aucune }
    pub fn decore(&self) -> bool { self.signes != Signes::Ascii }
    pub fn anime(&self) -> bool { self.anime }

    /// Le signe qui marque un début de ligne : losange quand les ornements sont permis.
    pub fn symbole(&self) -> &'static str { if self.decore() { "◆" } else { "*" } }

    /// Le signe d'une famille d'événements.
    pub fn signe(&self, f: Famille) -> &'static str {
        let k = Famille::TOUTES.iter().position(|&x| x == f).unwrap();
        if self.signes == Signes::Riches { ["▲", "■", "●", "◆", "†", "○"][k] } else { ["!", "#", "+", "*", "x", "-"][k] }
    }

    /// Peint dans une nuance à nous, si le terminal en est capable.
    fn nuancer(&self, texte: &str, n: Nuance) -> String {
        if self.niveau == Niveau::Vraies { format!("\x1b[38;2;{};{};{}m{texte}\x1b[0m", n[0], n[1], n[2]) } else { format!("\x1b[38;5;{}m{texte}\x1b[0m", dans_le_nuancier(n)) }
    }

    /// Un ornement qui passe d'une nuance à l'autre. `total` et `debut` placent un bout dans un dégradé plus long.
    fn degrader(&self, texte: &str, debut: usize, total: usize, secours: Style) -> String {
        if self.niveau < Niveau::Nuancier { return self.peindre(texte, secours); }
        let mut o = String::new();
        let (mut suite, mut avant) = (String::new(), None);
        for (i, c) in texte.chars().enumerate() {
            // Seize paliers suffisent à l'œil, et gardent des lignes courtes.
            let palier = (debut + i) * 16 / total.max(1);
            if avant.is_some_and(|a| a != palier) { o += &self.nuancer(&std::mem::take(&mut suite), melange(OR, BRAISE, avant.unwrap() as f32 / 15.0)); }
            avant = Some(palier);
            suite.push(c);
        }
        if let Some(a) = avant { o += &self.nuancer(&suite, melange(OR, BRAISE, a as f32 / 15.0)); }
        o
    }

    /// Une suite de nombres, en petites colonnes : le plus grand touche le haut, et rien n'est rien.
    pub fn courbe(&self, v: &[usize], n: Famille) -> String {
        let marches: Vec<char> = if self.signes == Signes::Riches { " ▁▂▃▄▅▆▇█" } else { " .:-=+*#" }.chars().collect();
        let (haut, max) = (marches.len() - 1, v.iter().copied().max().unwrap_or(0).max(1));
        let t: String = v.iter().map(|&x| marches[(x * haut).div_ceil(max)]).collect();
        self.peindre(&t, Style::new().couleur(n.couleur()))
    }

    /// Une barre pleine à `part` sur `long` colonnes.
    pub fn barre(&self, part: f32, long: usize) -> String {
        let plein = ((part.clamp(0.0, 1.0) * long as f32).round() as usize).min(long);
        let (a, b) = match self.signes { Signes::Riches => ("━", "─"), Signes::Sobres => ("═", "─"), Signes::Ascii => ("=", "-") };
        self.degrader(&a.repeat(plein), 0, long, Style::new().couleur(Couleur::Jaune)) + &self.discret(&b.repeat(long - plein))
    }

    /// Une image de `l` points de large, deux points par caractère : l'un l'encre, l'autre le papier. Rien si le terminal n'a pas assez de couleurs.
    pub fn image(&self, l: usize, v: &[Nuance]) -> Vec<String> {
        if self.niveau < Niveau::Nuancier || !self.decore() { return vec![]; }
        let code = |n: Nuance| if self.niveau == Niveau::Vraies { format!("2;{};{};{}", n[0], n[1], n[2]) } else { format!("5;{}", dans_le_nuancier(n)) };
        v.chunks(l * 2).map(|deux| {
            let (mut o, mut avant) = (String::new(), None);
            for x in 0..l {
                let c = (deux[x], deux.get(l + x).copied().unwrap_or(deux[x]));
                if avant != Some(c) { o += &format!("\x1b[38;{};48;{}m", code(c.0), code(c.1)); avant = Some(c); }
                o.push('▀');
            }
            o + "\x1b[0m"
        }).collect()
    }

    /// Une ligne qui se réécrit sur place : ce qui avance, et de combien. À effacer avec `effacer()`.
    pub fn avancement(&self, quoi: &str, part: f32) -> String {
        let quoi = self.tronquer(quoi, self.largeur.saturating_sub(18));
        let long = self.largeur.saturating_sub(largeur_visible(&quoi) + 7).min(40);
        format!("\r{quoi} {} {:3} %\x1b[K", self.barre(part, long), (part * 100.0) as u32)
    }
    pub fn effacer(&self) -> &'static str { "\r\x1b[K" }

    /// Le fil qui relie les épisodes d'un récit.
    pub fn fil(&self) -> String { self.peindre(if self.decore() { "│" } else { "|" }, Style::new().attenue()) }

    /// Peint un texte, mot par mot : chaque mot porte sa propre fin de style, même coupé à la ligne.
    pub fn peindre(&self, texte: &str, style: Style) -> String {
        if !self.couleurs() || style.vide() || texte.is_empty() { return texte.to_string(); }
        let codes = style.codes(self.niveau);
        let mut o = String::with_capacity(texte.len() + 16);
        let mut mot = String::new();
        for c in texte.chars() {
            if c.is_whitespace() {
                if !mot.is_empty() {
                    o.push_str(&codes);
                    o.push_str(&mot);
                    o.push_str("\x1b[0m");
                    mot.clear();
                }
                o.push(c);
            } else {
                mot.push(c);
            }
        }
        if !mot.is_empty() {
            o.push_str(&codes);
            o.push_str(&mot);
            o.push_str("\x1b[0m");
        }
        o
    }

    pub fn accent(&self, s: &str) -> String { self.peindre(s, Style::new().couleur(Couleur::Jaune).gras()) }
    pub fn date(&self, s: &str) -> String { self.peindre(s, Style::new().couleur(Couleur::Jaune)) }
    pub fn titre(&self, s: &str) -> String { self.peindre(s, Style::new().gras()) }
    pub fn personne(&self, s: &str) -> String { self.peindre(s, Style::new().gras()) }
    pub fn lieu(&self, s: &str) -> String { self.peindre(s, Style::new().couleur(Couleur::Vert)) }
    pub fn maison(&self, s: &str) -> String { self.peindre(s, Style::new().couleur(Couleur::Bleu)) }
    pub fn discret(&self, s: &str) -> String { self.peindre(s, Style::new().attenue()) }
    pub fn discret_italique(&self, s: &str) -> String { self.peindre(s, Style::new().attenue().italique()) }
    pub fn italique(&self, s: &str) -> String { self.peindre(s, Style::new().italique()) }
    pub fn erreur(&self, s: &str) -> String { self.peindre(s, Style::new().couleur(Couleur::Rouge).gras()) }
    pub fn avertissement(&self, s: &str) -> String { self.peindre(s, Style::new().couleur(Couleur::Jaune)) }
    pub fn touche(&self, s: &str) -> String { self.peindre(s, Style::new().couleur(Couleur::Cyan).gras()) }

    /// La famille d'un genre d'événement : le sang, le merveilleux, la vie, le pouvoir, le deuil.
    pub fn famille(g: Genre) -> Famille {
        use Genre::*;
        match g {
            Meurtre | Complot | Duel | Guerre | Bataille | Trahison | Revolte | Affront | Rivalite | Chantage | Feu | Mercenaire | Ennemi | Siege => Famille::Sang,
            Magie | Eveil | Folie | Masque | Friche | Ruine | Relique | Amour | Mariage | Fiancailles => Famille::Merveille,
            Naissance | Enfance | Amitie | Reconciliation | Paix | Alliance | Foire | Betes | Animal | Chasse | Fleuve | Mer | Hiver => Famille::Vie,
            Fondation | Succession | Anoblissement | Cour | Proces | Otage | Renom | Projet | Dette | Guilde | Compagnie | Matiere | Chanson | Jeu | Mine | Age => Famille::Pouvoir,
            Mort | Famine | Peste => Famille::Deuil,
            _ => Famille::Reste,
        }
    }

    pub fn marque_genre(&self, g: Genre) -> String {
        self.marque_famille(Self::famille(g))
    }
    pub fn marque_famille(&self, f: Famille) -> String { self.peindre(self.signe(f), Style::new().couleur(f.couleur()).gras()) }
    pub fn marque(&self) -> String { self.peindre(self.symbole(), Style::new().couleur(Couleur::Jaune).gras()) }

    /// Découpe un texte en lignes visibles, sans jamais casser un mot coloré au milieu de son style.
    pub fn envelopper(&self, texte: &str, largeur: usize) -> Vec<String> {
        let largeur = largeur.max(1);
        let mut sortie = Vec::new();
        for paragraphe in texte.split('\n') {
            if paragraphe.trim().is_empty() { sortie.push(String::new()); continue; }
            // Ce qui tient garde ses espaces : des colonnes restent des colonnes.
            if largeur_visible(paragraphe) <= largeur { sortie.push(paragraphe.to_string()); continue; }
            let mut ligne = String::new();
            let mut lw = 0usize;
            // Une espace insécable en est une : « 15 965 883 » ne se coupe pas.
            for mot in paragraphe.split([' ', '\t']).filter(|m| !m.is_empty()) {
                let mw = largeur_visible(mot);
                if mw <= largeur {
                    if lw > 0 && lw + 1 + mw > largeur {
                        sortie.push(std::mem::take(&mut ligne));
                        lw = 0;
                    }
                    if lw > 0 { ligne.push(' '); lw += 1; }
                    ligne.push_str(mot);
                    lw += mw;
                } else {
                    if lw > 0 { sortie.push(std::mem::take(&mut ligne)); lw = 0; }
                    let pieces = couper_mot(mot, largeur);
                    for (i, piece) in pieces.iter().enumerate() {
                        if i + 1 < pieces.len() { sortie.push(piece.clone()); }
                        else { lw = largeur_visible(piece); ligne = piece.clone(); }
                    }
                }
            }
            if !ligne.is_empty() { sortie.push(ligne); }
        }
        sortie
    }

    /// Coupe un texte trop long pour tenir dans `max` colonnes.
    pub fn tronquer(&self, texte: &str, max: usize) -> String {
        if largeur_visible(texte) <= max { return texte.to_string(); }
        if max == 0 { return String::new(); }
        let mut o: String = texte.chars().take(max - 1).collect();
        o.push('…');
        o
    }

    /// Un cadre autour de quelques lignes, avec un titre facultatif sur la bordure haute.
    pub fn panneau(&self, titre: &str, lignes: &[String]) -> String {
        let l = self.largeur;
        let interieur = l.saturating_sub(4);
        let (tl, tr, bl, br, h, v, sep) = match self.signes { Signes::Riches => ("╭", "╮", "╰", "╯", "─", "│", " "), Signes::Sobres => ("┌", "┐", "└", "┘", "─", "│", " "), Signes::Ascii => ("+", "+", "+", "+", "-", "|", " ") };
        let bord = Style::new().attenue();
        let mut o = String::new();
        let titre = self.tronquer(titre, l.saturating_sub(5));
        let etiquette = if titre.is_empty() { String::new() } else { self.peindre(&titre, Style::new().couleur(Couleur::Jaune).gras()) };
        let tw = largeur_visible(&etiquette);
        if tw == 0 {
            o.push_str(&self.degrader(&format!("{tl}{}{tr}", h.repeat(l.saturating_sub(2))), 0, l, bord));
            o.push('\n');
        } else {
            let reste = l.saturating_sub(5 + tw);
            let gauche = self.degrader(&format!("{tl}{h}"), 0, l, bord);
            let droite = self.degrader(&format!("{}{tr}", h.repeat(reste)), l - reste - 1, l, bord);
            o.push_str(&format!("{gauche}{sep}{etiquette}{sep}{droite}\n"));
        }
        for ligne in lignes {
            let morceaux = if ligne.is_empty() { vec![String::new()] } else { self.envelopper(ligne, interieur) };
            for morceau in morceaux {
                let w = largeur_visible(&morceau);
                let pad = interieur.saturating_sub(w);
                let gauche = self.degrader(v, 0, l, bord) + sep;
                let droite = sep.to_string() + &self.degrader(v, l - 1, l, bord);
                o.push_str(&format!("{gauche}{morceau}{}{droite}\n", " ".repeat(pad)));
            }
        }
        o.push_str(&self.degrader(&format!("{bl}{}{br}", h.repeat(l.saturating_sub(2))), 0, l, bord));
        o.push('\n');
        o
    }

    /// Un filet de séparation avec une étiquette, sur toute la largeur du terminal.
    pub fn filet(&self, etiquette: &str) -> String {
        let h = if self.decore() { "─" } else { "-" };
        let l = self.largeur;
        let bord = Style::new().attenue();
        if etiquette.is_empty() { return self.degrader(&h.repeat(l), 0, l, bord); }
        let etiquette = self.tronquer(etiquette, l.saturating_sub(3));
        let e = self.peindre(&etiquette, Style::new().couleur(Couleur::Jaune).gras());
        let ew = largeur_visible(&e);
        let reste = l.saturating_sub(ew + 3);
        format!("{}{} {}", self.degrader(&format!("{h} "), 0, l, bord), e, self.degrader(&h.repeat(reste), l - reste, l, bord))
    }
}

/// Ce que le terminal dit de ses couleurs. Les variables qu'il pose lui-même passent avant le nom qu'il se donne.
fn niveau(term: &str, var: &dyn Fn(&str) -> Option<String>) -> Niveau {
    let est = |k: &str, v: &[&str]| var(k).is_some_and(|x| v.contains(&x.to_lowercase().as_str()));
    match var("FORCE_COLOR").as_deref() { Some("1") => return Niveau::Seize, Some("2") => return Niveau::Nuancier, Some("3") => return Niveau::Vraies, _ => {} }
    let nom = |v: &[&str]| v.iter().any(|x| term.contains(x));
    // Le terminal de macOS et GNU screen laissent traîner des promesses qu'ils ne tiennent pas.
    let menteur = est("TERM_PROGRAM", &["apple_terminal"]) || term.starts_with("screen") && var("TMUX").is_none();
    let vraies = est("COLORTERM", &["truecolor", "24bit"]) || var("WT_SESSION").is_some() || est("TERM_PROGRAM", &["iterm.app", "wezterm", "vscode", "ghostty"]) || nom(&["kitty", "alacritty", "foot", "ghostty", "-direct"]);
    if vraies && !menteur && term != "linux" { Niveau::Vraies } else if nom(&["256color"]) { Niveau::Nuancier } else { Niveau::Seize }
}

/// Enlève les séquences d'échappement d'un texte déjà peint.
pub fn sans_style(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut esc = false;
    for c in s.chars() {
        if esc {
            if c.is_ascii_alphabetic() { esc = false; }
        } else if c == '\x1b' {
            esc = true;
        } else {
            o.push(c);
        }
    }
    o
}

/// Ce qu'occupe un texte à l'écran, sans compter les séquences d'échappement.
pub fn largeur_visible(s: &str) -> usize {
    let mut n = 0usize;
    let mut esc = false;
    for c in s.chars() {
        if esc {
            if c.is_ascii_alphabetic() { esc = false; }
        } else if c == '\x1b' {
            esc = true;
        } else if c != '\n' && c != '\r' {
            n += 1;
        }
    }
    n
}

fn est_reset(seq: &str) -> bool {
    seq.strip_prefix("\x1b[").and_then(|s| s.strip_suffix('m')).is_some_and(|s| s.split(';').all(|x| x.parse::<u16>().is_ok_and(|n| n == 0)))
}

/// Coupe un mot trop long en morceaux, en refermant puis rouvrant son style à chaque ligne.
fn couper_mot(mot: &str, largeur: usize) -> Vec<String> {
    let largeur = largeur.max(1);
    let mut pieces = Vec::new();
    let mut piece = String::new();
    let mut visibles = 0usize;
    let mut actif = String::new();
    let mut c = mot.chars().peekable();
    while let Some(x) = c.next() {
        if x == '\x1b' {
            let mut seq = String::from(x);
            if c.peek() == Some(&'[') {
                seq.push(c.next().unwrap());
                for y in c.by_ref() {
                    seq.push(y);
                    if y.is_ascii_alphabetic() { break; }
                }
            }
            if est_reset(&seq) { actif.clear(); } else if seq.ends_with('m') { actif = seq.clone(); }
            piece.push_str(&seq);
            continue;
        }
        if visibles >= largeur {
            if !actif.is_empty() { piece.push_str("\x1b[0m"); }
            pieces.push(std::mem::take(&mut piece));
            if !actif.is_empty() { piece.push_str(&actif); }
            visibles = 0;
        }
        piece.push(x);
        visibles += 1;
    }
    if !piece.is_empty() { pieces.push(piece); }
    pieces
}

fn systeme_pret() -> bool {
    #[cfg(windows)]
    { windows::activer_vt() }
    #[cfg(not(windows))]
    { true }
}

fn largeur_native() -> Option<usize> { taille().map(|t| t.0) }
/// Combien de colonnes et de lignes on voit.
pub fn taille() -> Option<(usize, usize)> {
    #[cfg(unix)]
    { unix::taille() }
    #[cfg(windows)]
    { windows::taille() }
    #[cfg(not(any(unix, windows)))]
    { None }
}

#[cfg(unix)]
mod unix {
    use std::ffi::c_ulong;
    #[repr(C)]
    struct Winsize { rows: u16, cols: u16, x: u16, y: u16 }
    unsafe extern "C" {
        fn ioctl(fd: i32, request: c_ulong, ...) -> i32;
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub fn taille() -> Option<(usize, usize)> {
        const TIOCGWINSZ: c_ulong = 0x5413;
        let mut ws = Winsize { rows: 0, cols: 0, x: 0, y: 0 };
        // SAFETY: TIOCGWINSZ écrit une structure winsize dans le pointeur fourni.
        let r = unsafe { ioctl(1, TIOCGWINSZ, &mut ws) };
        (r == 0 && ws.cols > 0).then_some((ws.cols as usize, ws.rows as usize))
    }
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly"))]
    pub fn taille() -> Option<(usize, usize)> {
        const TIOCGWINSZ: c_ulong = 0x4008_7468;
        let mut ws = Winsize { rows: 0, cols: 0, x: 0, y: 0 };
        // SAFETY: TIOCGWINSZ écrit une structure winsize dans le pointeur fourni.
        let r = unsafe { ioctl(1, TIOCGWINSZ, &mut ws) };
        (r == 0 && ws.cols > 0).then_some((ws.cols as usize, ws.rows as usize))
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly")))]
    pub fn taille() -> Option<(usize, usize)> { None }
}

#[cfg(windows)]
mod windows {
    use std::ffi::c_void;
    use std::sync::OnceLock;
    #[repr(C)]
    struct Coord { x: i16, y: i16 }
    #[repr(C)]
    struct Rect { left: i16, top: i16, right: i16, bottom: i16 }
    #[repr(C)]
    struct Info { size: Coord, cursor: Coord, attrs: u16, window: Rect, max: Coord }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(id: u32) -> *mut c_void;
        fn GetConsoleMode(h: *mut c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: *mut c_void, mode: u32) -> i32;
        fn GetConsoleScreenBufferInfo(h: *mut c_void, info: *mut Info) -> i32;
    }
    const STD_OUTPUT_HANDLE: u32 = 0u32.wrapping_sub(11);
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
    pub fn activer_vt() -> bool {
        static PRET: OnceLock<bool> = OnceLock::new();
        *PRET.get_or_init(|| {
            let h = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
            if h.is_null() || h as isize == -1 { return false; }
            let mut mode = 0u32;
            if unsafe { GetConsoleMode(h, &mut mode) } == 0 { return false; }
            if mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0 { return true; }
            unsafe { SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0 }
        })
    }
    pub fn taille() -> Option<(usize, usize)> {
        let h = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
        if h.is_null() || h as isize == -1 { return None; }
        let mut info = Info {
            size: Coord { x: 0, y: 0 }, cursor: Coord { x: 0, y: 0 }, attrs: 0,
            window: Rect { left: 0, top: 0, right: 0, bottom: 0 }, max: Coord { x: 0, y: 0 },
        };
        if unsafe { GetConsoleScreenBufferInfo(h, &mut info) } == 0 { return None; }
        let (w, h) = ((info.window.right - info.window.left + 1).max(0) as usize, (info.window.bottom - info.window.top + 1).max(0) as usize);
        (w > 0).then_some((w, h))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn reglage(tty: bool, vars: &[(&str, &str)], native: Option<usize>, systeme: bool) -> Terminal {
        let m: BTreeMap<&str, &str> = vars.iter().copied().collect();
        let var = |k: &str| m.get(k).map(|v| v.to_string());
        Terminal::configurer(tty, &var, native, systeme)
    }

    fn nu(s: &str) -> String {
        let mut o = String::new();
        let mut esc = false;
        for c in s.chars() {
            if esc {
                if c.is_ascii_alphabetic() { esc = false; }
            } else if c == '\x1b' {
                esc = true;
            } else {
                o.push(c);
            }
        }
        o
    }

    #[test]
    fn la_couleur_respecte_le_terminal_et_les_variables() {
        let t = reglage(true, &[("TERM", "xterm-256color")], Some(100), true);
        assert!(t.couleurs() && t.decore());
        assert_eq!(t.largeur(), 96);
        assert!(t.titre("Bonjour").contains('\x1b'));
        let t = reglage(false, &[("TERM", "xterm-256color")], Some(100), true);
        assert!(!t.couleurs() && !t.decore());
        assert!(!t.titre("Bonjour").contains('\x1b'));
        let t = reglage(true, &[("TERM", "xterm"), ("NO_COLOR", "1")], None, true);
        assert!(!t.couleurs() && t.decore());
        assert!(!t.titre("Bonjour").contains('\x1b'));
        assert!(t.panneau("◆ Titre", &["un texte".into()]).contains('╭'));
        let t = reglage(true, &[("TERM", "dumb")], None, true);
        assert!(!t.couleurs() && !t.decore());
        assert!(t.panneau("Titre", &["un texte".into()]).contains('+'));
        let t = reglage(true, &[("TERM", "xterm"), ("CLICOLOR", "0")], None, true);
        assert!(!t.couleurs());
        let t = reglage(true, &[("TERM", "xterm"), ("NO_COLOR", ""), ("CLICOLOR_FORCE", "1")], None, true);
        assert!(t.couleurs(), "NO_COLOR vide ne compte pas");
        let t = reglage(true, &[("TERM", "xterm"), ("NO_COLOR", "1"), ("CLICOLOR_FORCE", "1")], None, true);
        assert!(!t.couleurs(), "NO_COLOR l'emporte");
        let t = reglage(false, &[("TERM", "xterm"), ("CLICOLOR_FORCE", "1")], None, true);
        assert!(t.couleurs() && t.decore());
        let t = reglage(true, &[("TERM", "xterm")], None, false);
        assert!(!t.couleurs() && !t.decore(), "sans VT, pas d'ANSI");
        let t = reglage(true, &[("COLUMNS", "120")], None, true);
        assert_eq!(t.largeur(), 96);
    }

    #[test]
    fn les_cadres_et_les_filets_tiennent_dans_la_largeur() {
        let t = reglage(true, &[("TERM", "xterm")], Some(80), true);
        assert_eq!(t.largeur(), 78);
        let p = t.panneau("◆ Récit 1", &["Un titre un peu long qui doit se replier proprement sur plusieurs lignes dans le cadre.".into(), String::new(), "court".into()]);
        let lignes: Vec<&str> = p.lines().collect();
        assert!(lignes.len() >= 5);
        for l in &lignes {
            assert_eq!(largeur_visible(l), t.largeur(), "ligne mal calée : {l:?}");
        }
        assert!(p.contains('\x1b'));
        assert_eq!(largeur_visible(&t.filet("LES VISAGES")), t.largeur());
        let simple = Terminal::simple(50);
        assert!(!simple.panneau("Titre", &["texte".into()]).contains('\x1b'));
        assert!(simple.panneau("Titre", &["texte".into()]).starts_with('+'));
        let etroit = reglage(true, &[("TERM", "xterm")], Some(24), true);
        let p = etroit.panneau("Un titre beaucoup trop long pour ce cadre", &["texte".into()]);
        assert!(p.lines().all(|l| largeur_visible(l) == etroit.largeur()));
        assert_eq!(largeur_visible(&etroit.filet("UN FILET BEAUCOUP TROP LONG")), etroit.largeur());
    }

    /// Un terminal qui promet peu reçoit peu ; un terminal muet ne reçoit rien.
    #[test]
    fn chaque_terminal_recoit_ce_qu_il_comprend() {
        let cas: [(&[(&str, &str)], Niveau, Signes); 12] = [
            (&[("TERM", "xterm-256color"), ("COLORTERM", "truecolor"), ("LANG", "fr_FR.UTF-8")], Niveau::Vraies, Signes::Riches),
            (&[("TERM", "xterm-256color"), ("LANG", "fr_FR.UTF-8")], Niveau::Nuancier, Signes::Riches),
            (&[("TERM", "xterm-kitty")], Niveau::Vraies, Signes::Riches),
            (&[("TERM", "xterm")], Niveau::Seize, Signes::Riches),
            (&[("WT_SESSION", "x")], Niveau::Vraies, Signes::Riches),
            (&[("TERM", "xterm-256color"), ("TERM_PROGRAM", "Apple_Terminal"), ("COLORTERM", "truecolor")], Niveau::Nuancier, Signes::Riches),
            (&[("TERM", "screen"), ("COLORTERM", "truecolor")], Niveau::Seize, Signes::Riches),
            (&[("TERM", "linux"), ("COLORTERM", "truecolor")], Niveau::Seize, Signes::Sobres),
            (&[("TERM", "xterm"), ("LC_ALL", "C"), ("LANG", "fr_FR.UTF-8")], Niveau::Seize, Signes::Ascii),
            (&[("TERM", "xterm"), ("LC_ALL", ""), ("LANG", "C.utf8")], Niveau::Seize, Signes::Riches),
            (&[("TERM", "xterm-256color"), ("NO_COLOR", "1")], Niveau::Aucune, Signes::Riches),
            (&[("TERM", "dumb"), ("COLORTERM", "truecolor")], Niveau::Aucune, Signes::Ascii),
        ];
        for (vars, niveau, signes) in cas {
            let t = reglage(true, vars, Some(80), true);
            assert_eq!((t.niveau, t.signes), (niveau, signes), "{vars:?}");
            let tout = [t.panneau("Titre", &["un  deux".into()]), t.filet("ÉTAPE"), t.courbe(&[0, 1, 9], Famille::Sang), t.barre(0.4, 30), t.marque_genre(Genre::Guerre)].concat();
            assert_eq!(tout.contains("\x1b[38;2;"), niveau == Niveau::Vraies, "{vars:?}");
            assert_eq!(tout.contains("\x1b[38;5;"), niveau == Niveau::Nuancier, "{vars:?}");
            assert_eq!(tout.contains('\x1b'), niveau != Niveau::Aucune, "{vars:?}");
            // L'accent de « É » est à nous ; aucun ornement ne doit s'y ajouter.
            if signes == Signes::Ascii { assert!(sans_style(&tout).chars().all(|c| c.is_ascii() || c == 'É'), "{tout}"); }
            // Ce qu'on allume, on l'éteint avant la fin de chaque ligne.
            for l in tout.lines().filter(|l| l.contains('\x1b')) { assert!(!l.rsplit("\x1b[0m").next().unwrap().contains('\x1b'), "{l:?}"); }
        }
        assert!(!reglage(false, &[("TERM", "xterm")], None, true).anime() && !reglage(true, &[("TERM", "dumb")], None, true).anime());
    }

    /// Personne ne nous dit si le fond est clair ou sombre : nos nuances se lisent sur les deux.
    #[test]
    #[allow(clippy::disallowed_methods)] // Des couleurs, pas de l'histoire.
    fn les_nuances_se_lisent_sur_tous_les_fonds() {
        let clarte = |n: Nuance| { let k = n.map(|v| { let v = v as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }); 0.2126 * k[0] + 0.7152 * k[1] + 0.0722 * k[2] };
        let contraste = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
        for n in Famille::TOUTES.iter().map(|f| f.nuance()).chain([Couleur::Cyan.nuance()]).chain((0..16).map(|i| melange(OR, BRAISE, i as f32 / 15.0))) {
            for fond in [[0; 3], [30; 3], [255; 3]] { let c = contraste(clarte(n), clarte(fond)); assert!(c >= 3.0, "{n:?} sur {fond:?} : {c:.1}"); }
        }
    }

    #[test]
    fn les_graphiques_ont_la_largeur_demandee() {
        for t in [Terminal::simple(60), Terminal { niveau: Niveau::Vraies, signes: Signes::Riches, anime: true, largeur: 60 }] {
            assert_eq!(largeur_visible(&t.courbe(&[0, 3, 0, 12], Famille::Vie)), 4);
            for part in [-1.0, 0.0, 0.33, 1.0, 7.0] { assert_eq!(largeur_visible(&t.barre(part, 25)), 25); }
            // Une ligne qui déborderait ne pourrait plus se réécrire sur place.
            for quoi in ["200 ans", &"un nom interminable ".repeat(9)] { assert!(largeur_visible(&t.avancement(quoi, 1.0)) <= t.largeur()); }
        }
        // Un seul événement se voit encore à côté de mille.
        assert_eq!(sans_style(&Terminal { niveau: Niveau::Seize, signes: Signes::Riches, anime: false, largeur: 60 }.courbe(&[0, 1, 1000], Famille::Sang)), " ▁█");
    }

    #[test]
    fn envelopper_garde_les_mots_et_les_couleurs() {
        let t = Terminal { niveau: Niveau::Vraies, signes: Signes::Riches, anime: false, largeur: 40 };
        let phrase = "écrit une très longue phrase qui doit passer à la ligne sans dépasser la largeur donnée.";
        let texte = format!("{} {phrase}", t.personne("Isabeau Hautelande"));
        let lignes = t.envelopper(&texte, 20);
        assert!(lignes.iter().all(|l| largeur_visible(l) <= 20));
        let rejoint = lignes.iter().map(|l| nu(l)).collect::<Vec<_>>().join(" ");
        assert_eq!(rejoint.split_whitespace().collect::<Vec<_>>(), format!("Isabeau Hautelande {phrase}").split_whitespace().collect::<Vec<_>>());
        let long = t.peindre("abcdefghijklmnopqrstuvwxyz", Style::new().couleur(Couleur::Jaune));
        let morceaux = t.envelopper(&long, 10);
        assert!(morceaux.len() >= 3 && morceaux.iter().all(|m| largeur_visible(m) <= 10));
        assert!(morceaux.iter().all(|m| m.contains("\x1b[38;2;176;125;20m") && m.contains("\x1b[0m")));
        assert_eq!(morceaux.iter().map(|m| nu(m)).collect::<String>(), "abcdefghijklmnopqrstuvwxyz");
    }

    #[test]
    fn les_recits_du_terminal_restent_lisibles() {
        use crate::export::Plume;
        use crate::modele::Config;
        use crate::sim;
        let mut w = sim::creer(Config { graine: 10, annees: 30, population: 300 });
        w.simuler();
        let plume = Plume::new(&w);
        let rs = plume.recits(3);
        let titres = plume.titres(&rs);
        let simple = Terminal::simple(80);
        // Le bilan tient dans son cadre, de la montre au grand écran.
        for l in 20..=96 {
            for t in [Terminal::simple(l), Terminal { niveau: Niveau::Nuancier, signes: Signes::Riches, anime: false, largeur: l }] {
                assert!(t.panneau("Bilan", &plume.bilan_console(&t)).lines().all(|x| largeur_visible(x) == l), "bilan trop large à {l}");
            }
        }
        let colore = Terminal { niveau: Niveau::Vraies, signes: Signes::Riches, anime: false, largeur: 80 };
        for (i, r) in rs.iter().enumerate() {
            let p = plume.recit_console(r, &titres[i], i + 1, &simple);
            assert!(!p.contains('\x1b'));
            assert!(!p.contains("{p:") && !p.contains("{l:") && !p.contains("{m:") && !p.contains("**"));
            assert!(p.lines().all(|l| largeur_visible(l) <= 80), "ligne trop large");
            let c = plume.recit_console(r, &titres[i], i + 1, &colore);
            assert!(c.contains("\x1b["));
            assert!(c.lines().all(|l| largeur_visible(l) <= 80), "ligne colorée trop large");
            let etroit = plume.recit_console(r, &titres[i], i + 1, &Terminal::simple(40));
            assert!(etroit.lines().all(|l| largeur_visible(l) <= 40), "récit trop large pour 40 colonnes : {:?}", etroit.lines().find(|l| largeur_visible(l) > 40));
        }
    }
}
