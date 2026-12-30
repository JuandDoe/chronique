//! Les grands mondes, au terminal : en faire un sous les yeux de qui attend, ou en rouvrir un. Tout ce qui s'y calcule est dans `chronique::grand`.
//!
//! Repères : `creer()` fait le monde dans un fil à part et montre où il en est ; `explorer()` rouvre un dossier. Les deux finissent par `montrer()` : la page reste ouverte tant qu'on ne ferme pas.

use chronique::grand::{ames::{an, DEBARQUEMENT}, dits::milliers, explorer, garder::Carnet, loupe::Loupe, naissance::Naissance, traces::Traces, Taille, Terre};
use chronique::terminal::{self, Terminal};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Entre deux images, au terminal.
const PAS: Duration = Duration::from_millis(90);

/// Fait un monde de mille ans, ou reprend celui de ce dossier.
pub fn creer(dossier: &Path, graine: u64, taille: Taille, annees: i32) {
    let (t, c, debut) = (Terminal::detecter(), Carnet(dossier.to_path_buf()), Instant::now());
    let reprise = c.est_un_monde();
    if !reprise && !c.est_libre() { super::stop(format!("« {} » existe déjà, et ce n'est pas un grand monde. Rien n'a été touché : choisis un autre --sortie.", dossier.display())); }
    let n = Arc::new(Naissance::new(graine, taille, annees));
    let port = explorer::naitre(n.clone());
    if let Some(p) = port { println!("{} {}", t.accent(if reprise { "On le reprend où il s'est arrêté. À regarder :" } else { "À regarder naître :" }), t.touche(&format!("http://localhost:{p}"))); }
    let (m, fil) = (n.clone(), Carnet(dossier.to_path_buf()));
    let fil = std::thread::spawn(move || m.faire(&fil));
    let (mut k, mut lignes, mut dit) = (0, 0, 0);
    while !fil.is_finished() {
        std::thread::sleep(PAS);
        if t.anime() {
            // La carte prend ce que la fenêtre lui laisse, en hauteur comme en largeur.
            let (l, h) = taille.points();
            let haut = terminal::taille().map_or(30, |x| x.1).saturating_sub(9).max(8) * 2;
            let e = n.ecran(k, t.largeur().min(haut * l / h).max(20));
            let mut o = vec![format!("{} {}", t.accent(&e.titre), t.discret(&e.sous)), t.barre(e.part, e.l.min(60))];
            o.extend(t.image(e.l, &e.image));
            for i in 0..if e.image.is_empty() { 0 } else { 4 } { o.push(e.dits.get(i).map(|s| t.tronquer(s, t.largeur())).map(|s| if i == 0 { s } else { t.discret(&s) }).unwrap_or_default()); }
            if lignes > 0 { print!("\x1b[{lignes}A"); }
            for l in &o { println!("\r{l}\x1b[K"); }
            for _ in o.len()..lignes { println!("\r\x1b[K"); }
            lignes = lignes.max(o.len());
            k += 1;
        } else if let Some(s) = n.siecle().filter(|&s| s > dit) { dit = s; println!("L'an {}", s * 100); }
    }
    if let Err(e) = fil.join().unwrap_or_else(|_| super::stop("Le monde s'est défait en route : c'est un bug de Chronique. Relance la même commande, elle reprendra au dernier point gardé.".into())) { super::stop(format!("Le monde n'a pas pu se faire : {e}")); }
    let Some(x) = n.fini.get() else { super::stop("Le monde n'est pas prêt.".into()) };
    montrer(&t, &x.w, dossier, port, Some(debut.elapsed()));
}

fn ouvrir(dossier: &Path) -> Loupe {
    let c = Carnet(dossier.to_path_buf());
    if !c.est_un_monde() { super::stop(format!("« {} » n'est pas un grand monde. Pour en faire un : chronique creer", dossier.display())); }
    let w = Terre::rouvrir(&c).unwrap_or_else(|e| super::stop(format!("« {} » ne s'ouvre pas : {e}.", dossier.display())));
    Loupe::new(w)
}

/// Rouvre un monde déjà fait.
pub fn explorer(dossier: &Path) {
    let t = Terminal::detecter();
    println!("{}", t.italique("On déplie la carte…"));
    let x = Arc::new(explorer::Explorateur::new(ouvrir(dossier)));
    montrer(&t, &x.w, dossier, explorer::servir(x.clone()), None);
}

/// Exporte un lieu d'un grand monde — sa rue, ses familles, à une date — dans un fichier que le jeu lira demain.
/// `lieu` est son numéro ou son nom ; `annee` la date regardée (défaut : le dernier jour complet).
pub fn descendre(dossier: &Path, lieu: &str, annee: Option<i32>, sortie: Option<PathBuf>) {
    let w = ouvrir(dossier);
    let l = lieu.parse::<usize>().ok().filter(|&l| l < w.lieux.len())
        .or_else(|| w.lieux.iter().position(|x| x.nom == lieu))
        .unwrap_or_else(|| super::stop(format!("« {lieu} » n'est ni un numéro ni le nom d'un lieu de ce monde.")));
    let premier = w.evts.first().map_or(DEBARQUEMENT, |e| e.date);
    let d = annee.map_or(w.date - 1, |a| DEBARQUEMENT + (a - 1) * 12).clamp(premier, (w.date - 1).max(premier));
    println!("{}", Terminal::detecter().italique("On déplie la rue et on relit le registre…"));
    let x = w.instantane(&Traces::faire(&w.t), l, d).unwrap_or_else(|| super::stop("Ce lieu ne s'exporte pas.".into()));
    let chemin = sortie.unwrap_or_else(|| {
        let mut nom = dossier.file_name().unwrap_or_else(|| std::ffi::OsStr::new("monde")).to_owned();
        nom.push(format!("-lieu{}-an{}.chr", l, an(d)));
        dossier.with_file_name(nom)
    });
    if let Err(e) = x.ecrire_fichier(&chemin) { super::stop(format!("Écriture impossible dans « {} ». {e}", chemin.display())); }
    println!("{}", x.resume());
    println!("Écrit dans « {} » ({} octets). Traduis-le avec `chronique traduire FICHIER --maximum 40`.", chemin.display(), milliers(std::fs::metadata(&chemin).map_or(0, |m| m.len()) as i64));
}

/// Traduit un instantané exporté en petit monde, sans écrire de partie.
pub fn traduire(chemin: &Path, maximum: usize) {
    let t = chronique::traduire::lire_et_traduire(chemin, maximum).unwrap_or_else(|e| super::stop(e));
    println!("{}", t.resume());
    println!("Aucun fichier écrit. Pour le regarder : `cd jeu && cargo run --release -- --instantane {} --rendu pixel`.", chemin.display());
}

/// Écrit un coffre indépendant ou son affiche seule. Un monde prolongé n'efface jamais les notes du lecteur.
pub fn emporter(dossier: &Path, sortie: Option<PathBuf>, affiche: bool) {
    let chemin = sortie.unwrap_or_else(|| {
        let mut nom = dossier.file_name().unwrap_or_else(|| std::ffi::OsStr::new("monde")).to_owned();
        nom.push(if affiche { "-affiche.svg" } else { "-chronique" });
        dossier.with_file_name(nom)
    });
    if chemin.exists() { super::stop(format!("« {} » existe déjà. Rien n'a été touché. Choisis un autre --sortie.", chemin.display())); }
    let w = ouvrir(dossier);
    if affiche {
        use std::io::Write;
        let svg = w.affiche();
        if let Err(e) = std::fs::File::create_new(&chemin).and_then(|mut f| f.write_all(svg.as_bytes())) { super::stop(format!("Écriture impossible dans « {} ». {e}", chemin.display())); }
        println!("Affiche à ouvrir dans le navigateur ou à imprimer, « {} ».", chemin.display());
        return;
    }
    println!("On relit les annales…");
    let n = w.coffre(&chemin).unwrap_or_else(|e| super::stop(format!("Écriture impossible dans « {} ». {e}", chemin.display())));
    println!("{} notes. Ouvre « {} » dans Obsidian, puis Accueil.md.", milliers(n as i64), chemin.display());
}

fn montrer(t: &Terminal, w: &Loupe, dossier: &Path, port: Option<u16>, duree: Option<Duration>) {
    let n = |x: usize| t.titre(&milliers(x as i64));
    let (ans, lieux) = (w.an() as usize - 1, w.lieux.iter().filter(|l| l.vivant()).count());
    let ou = match (w.population(), lieux) { (0, _) => "Il n'y a plus personne.".into(), (p, 1) => format!("{} personnes y vivent encore, dans un seul village.", n(p)), (p, l) => format!("{} personnes y vivent encore, dans {} villes et villages.", n(p), n(l)) };
    let mut lignes = vec![format!("{} an{}, {} vies. {ou}", n(ans), if ans > 1 { "s" } else { "" }, n(w.registre.suivant() as usize - 1))];
    if let Some(d) = duree { lignes.push(t.discret(&format!("Fait en {}.", temps(d)))); }
    lignes.push(String::new());
    match port {
        Some(p) => { lignes.push(t.accent("À ouvrir dans ton navigateur :")); lignes.push(format!("  {}", t.touche(&format!("xdg-open http://localhost:{p}")))); }
        None => lignes.push(t.avertissement("La page n'a pas pu s'ouvrir : tous ses ports sont pris. Ferme un autre monde, puis relance.")),
    }
    lignes.push(String::new());
    lignes.push(format!("{} pour fermer. Pour le rouvrir :", t.touche("Entrée")));
    lignes.push(format!("  {}", t.touche(&format!("chronique explorer {}", dossier.display()))));
    println!("{}", t.panneau(&format!("{} {} n° {}", t.symbole(), match w.taille { Taille::Royaume => "Le royaume", Taille::Continent => "Le continent", Taille::Monde => "Le monde" }, w.graine), &lignes));
    if port.is_some() { let _ = std::io::stdin().lines().next(); }
}

/// « 45 s », « 12 min 30 ».
fn temps(d: Duration) -> String { let s = d.as_secs(); if s < 60 { format!("{s} s") } else { format!("{} min {:02}", s / 60, s % 60) } }
