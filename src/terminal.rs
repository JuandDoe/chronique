//! L'affichage dans le terminal : couleurs, cadres et ornements, sans aucune dépendance.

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
            Couleur::Bleu => 34,
            Couleur::Magenta => 35,
            Couleur::Cyan => 36,
            Couleur::Gris => 90,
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
    fn codes(&self) -> String {
        let mut v = vec![];
        if self.gras { v.push("1".to_string()); }
        if self.attenue { v.push("2".to_string()); }
        if self.italique { v.push("3".to_string()); }
        if self.souligne { v.push("4".to_string()); }
        if let Some(c) = self.couleur { v.push(c.code().to_string()); }
        format!("\x1b[{}m", v.join(";"))
    }
}

/// Le terminal tel qu'on peut l'utiliser : avec ou sans couleur, avec ou sans ornements.
#[derive(Clone, Debug)]
pub struct Terminal {
    couleurs: bool,
    decore: bool,
    largeur: usize,
}

impl Terminal {
    /// Lit le terminal de la sortie standard.
    pub fn detecter() -> Self { Self::pour(std::io::stdout().is_terminal()) }

    /// Lit le terminal de la sortie d'erreur.
    pub fn detecter_erreur() -> Self { Self::pour(std::io::stderr().is_terminal()) }

    /// Un terminal sans couleur ni ornement, largeur fixée : pour les tests ou une sortie neutre.
    pub fn simple(largeur: usize) -> Self {
        Terminal { couleurs: false, decore: false, largeur: largeur.clamp(20, LARGEUR_MAX) }
    }

    fn pour(tty: bool) -> Self {
        let var = |k: &str| env::var(k).ok();
        let largeur = if tty { largeur_native() } else { None };
        Self::configurer(tty, &var, largeur, systeme_pret())
    }

    fn configurer(tty: bool, var: &dyn Fn(&str) -> Option<String>, native: Option<usize>, systeme: bool) -> Self {
        let non_vide = |k: &str| var(k).is_some_and(|v| !v.is_empty());
        let actif = |k: &str| var(k).is_some_and(|v| !v.is_empty() && v != "0");
        let dumb = var("TERM").is_some_and(|v| v == "dumb");
        let interdit = non_vide("NO_COLOR") || var("CLICOLOR").is_some_and(|v| v == "0") || dumb;
        let force = actif("CLICOLOR_FORCE") || actif("FORCE_COLOR");
        let supporte = systeme || force;
        let couleurs = !interdit && (tty || force) && supporte;
        let decore = !dumb && (tty || force) && supporte;
        let colonnes = var("COLUMNS").and_then(|v| v.trim().parse::<usize>().ok()).filter(|&n| n >= 20);
        let brut = colonnes.or(native).unwrap_or(80);
        let largeur = brut.saturating_sub(2).clamp(20, LARGEUR_MAX);
        Terminal { couleurs, decore, largeur }
    }

    pub fn largeur(&self) -> usize { self.largeur }
    pub fn couleurs(&self) -> bool { self.couleurs }
    pub fn decore(&self) -> bool { self.decore }

    /// Le signe qui marque un début de ligne : losange quand les ornements sont permis.
    pub fn symbole(&self) -> &'static str { if self.decore { "◆" } else { "*" } }

    /// Peint un texte, mot par mot : chaque mot porte sa propre fin de style, même coupé à la ligne.
    pub fn peindre(&self, texte: &str, style: Style) -> String {
        if !self.couleurs || style.vide() || texte.is_empty() { return texte.to_string(); }
        let codes = style.codes();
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

    /// La couleur d'un genre d'événement : le sang, le merveilleux, la vie, le pouvoir, le deuil.
    pub fn teinte_genre(&self, g: Genre) -> Couleur {
        use Genre::*;
        match g {
            Meurtre | Complot | Duel | Guerre | Bataille | Trahison | Revolte | Affront | Rivalite | Chantage | Feu | Mercenaire | Ennemi | Siege => Couleur::Rouge,
            Magie | Eveil | Folie | Masque | Friche | Ruine | Relique | Amour | Mariage | Fiancailles => Couleur::Magenta,
            Naissance | Enfance | Amitie | Reconciliation | Paix | Alliance | Foire | Betes | Animal | Chasse | Fleuve | Mer | Hiver => Couleur::Vert,
            Fondation | Succession | Anoblissement | Cour | Proces | Otage | Renom | Projet | Dette | Guilde | Compagnie | Matiere | Chanson | Jeu | Mine | Age => Couleur::Bleu,
            Mort | Famine | Peste => Couleur::Gris,
            _ => Couleur::Jaune,
        }
    }

    pub fn marque_genre(&self, g: Genre) -> String {
        self.peindre(self.symbole(), Style::new().couleur(self.teinte_genre(g)).gras())
    }
    pub fn marque(&self) -> String { self.peindre(self.symbole(), Style::new().couleur(Couleur::Jaune).gras()) }

    /// Découpe un texte en lignes visibles, sans jamais casser un mot coloré au milieu de son style.
    pub fn envelopper(&self, texte: &str, largeur: usize) -> Vec<String> {
        let largeur = largeur.max(1);
        let mut sortie = Vec::new();
        for paragraphe in texte.split('\n') {
            if paragraphe.trim().is_empty() { sortie.push(String::new()); continue; }
            let mut ligne = String::new();
            let mut lw = 0usize;
            for mot in paragraphe.split_whitespace() {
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
    fn tronquer(&self, texte: &str, max: usize) -> String {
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
        let (tl, tr, bl, br, h, v, sep) = if self.decore { ("╭", "╮", "╰", "╯", "─", "│", " ") } else { ("+", "+", "+", "+", "-", "|", " ") };
        let bord = Style::new().attenue();
        let mut o = String::new();
        let titre = self.tronquer(titre, l.saturating_sub(5));
        let etiquette = if titre.is_empty() { String::new() } else { self.peindre(&titre, Style::new().couleur(Couleur::Jaune).gras()) };
        let tw = largeur_visible(&etiquette);
        if tw == 0 {
            o.push_str(&self.peindre(&format!("{tl}{}{tr}", h.repeat(l.saturating_sub(2))), bord));
            o.push('\n');
        } else {
            let reste = l.saturating_sub(5 + tw);
            let gauche = self.peindre(&format!("{tl}{h}"), bord);
            let droite = self.peindre(&format!("{}{tr}", h.repeat(reste)), bord);
            o.push_str(&format!("{gauche}{sep}{etiquette}{sep}{droite}\n"));
        }
        for ligne in lignes {
            let morceaux = if ligne.is_empty() { vec![String::new()] } else { self.envelopper(ligne, interieur) };
            for morceau in morceaux {
                let w = largeur_visible(&morceau);
                let pad = interieur.saturating_sub(w);
                let gauche = self.peindre(&format!("{v}{sep}"), bord);
                let droite = self.peindre(&format!("{sep}{v}"), bord);
                o.push_str(&format!("{gauche}{morceau}{}{droite}\n", " ".repeat(pad)));
            }
        }
        o.push_str(&self.peindre(&format!("{bl}{}{br}", h.repeat(l.saturating_sub(2))), bord));
        o.push('\n');
        o
    }

    /// Un filet de séparation avec une étiquette, sur toute la largeur du terminal.
    pub fn filet(&self, etiquette: &str) -> String {
        let h = if self.decore { "─" } else { "-" };
        let l = self.largeur;
        let bord = Style::new().attenue();
        if etiquette.is_empty() { return self.peindre(&h.repeat(l), bord); }
        let etiquette = self.tronquer(etiquette, l.saturating_sub(3));
        let e = self.peindre(&etiquette, Style::new().couleur(Couleur::Jaune).gras());
        let ew = largeur_visible(&e);
        let reste = l.saturating_sub(ew + 3);
        format!("{}{} {}", self.peindre(&format!("{h} "), bord), e, self.peindre(&h.repeat(reste), bord))
    }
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

fn largeur_native() -> Option<usize> {
    #[cfg(unix)]
    { unix::largeur() }
    #[cfg(windows)]
    { windows::largeur() }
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
    pub fn largeur() -> Option<usize> {
        const TIOCGWINSZ: c_ulong = 0x5413;
        let mut ws = Winsize { rows: 0, cols: 0, x: 0, y: 0 };
        // SAFETY: TIOCGWINSZ écrit une structure winsize dans le pointeur fourni.
        let r = unsafe { ioctl(1, TIOCGWINSZ, &mut ws) };
        (r == 0 && ws.cols > 0).then_some(ws.cols as usize)
    }
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly"))]
    pub fn largeur() -> Option<usize> {
        const TIOCGWINSZ: c_ulong = 0x4008_7468;
        let mut ws = Winsize { rows: 0, cols: 0, x: 0, y: 0 };
        // SAFETY: TIOCGWINSZ écrit une structure winsize dans le pointeur fourni.
        let r = unsafe { ioctl(1, TIOCGWINSZ, &mut ws) };
        (r == 0 && ws.cols > 0).then_some(ws.cols as usize)
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly")))]
    pub fn largeur() -> Option<usize> { None }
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
    pub fn largeur() -> Option<usize> {
        let h = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
        if h.is_null() || h as isize == -1 { return None; }
        let mut info = Info {
            size: Coord { x: 0, y: 0 }, cursor: Coord { x: 0, y: 0 }, attrs: 0,
            window: Rect { left: 0, top: 0, right: 0, bottom: 0 }, max: Coord { x: 0, y: 0 },
        };
        if unsafe { GetConsoleScreenBufferInfo(h, &mut info) } == 0 { return None; }
        let w = (info.window.right - info.window.left + 1).max(0) as usize;
        (w > 0).then_some(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn reglage(tty: bool, vars: &[(&str, &str)], native: Option<usize>, systeme: bool) -> Terminal {
        let m: HashMap<&str, &str> = vars.iter().copied().collect();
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

    #[test]
    fn envelopper_garde_les_mots_et_les_couleurs() {
        let t = Terminal { couleurs: true, decore: true, largeur: 40 };
        let phrase = "écrit une très longue phrase qui doit passer à la ligne sans dépasser la largeur donnée.";
        let texte = format!("{} {phrase}", t.personne("Isabeau Hautelande"));
        let lignes = t.envelopper(&texte, 20);
        assert!(lignes.iter().all(|l| largeur_visible(l) <= 20));
        let rejoint = lignes.iter().map(|l| nu(l)).collect::<Vec<_>>().join(" ");
        assert_eq!(rejoint.split_whitespace().collect::<Vec<_>>(), format!("Isabeau Hautelande {phrase}").split_whitespace().collect::<Vec<_>>());
        let long = t.peindre("abcdefghijklmnopqrstuvwxyz", Style::new().couleur(Couleur::Jaune));
        let morceaux = t.envelopper(&long, 10);
        assert!(morceaux.len() >= 3 && morceaux.iter().all(|m| largeur_visible(m) <= 10));
        assert!(morceaux.iter().all(|m| m.contains("\x1b[33m") && m.contains("\x1b[0m")));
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
        let colore = Terminal { couleurs: true, decore: true, largeur: 80 };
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
