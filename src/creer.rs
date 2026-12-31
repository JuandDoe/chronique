//! Les grands mondes, au terminal : en faire un sous les yeux de qui attend, ou en rouvrir un. Tout ce qui s'y calcule est dans `chronique::grand`.
//!
//! Repères : `creer()` fait le monde dans un fil à part et montre où il en est ; `explorer()` rouvre un dossier. Les deux finissent par `montrer()` : la page reste ouverte tant qu'on ne ferme pas.

use chronique::grand::{ames::{an, DEBARQUEMENT}, dits::milliers, explorer, garder::Carnet, loupe::Loupe, naissance::Naissance, siens::{OuVu, ProcheVu}, traces::Traces, Taille, Terre};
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

/// La date demandée, bornée comme dans les exports de rue : du débarquement au dernier jour complet.
fn date_regard(w: &Loupe, annee: Option<i32>) -> i32 {
    let premier = w.evts.first().map_or(DEBARQUEMENT, |e| e.date);
    annee.map_or(w.date - 1, |a| DEBARQUEMENT + (a - 1) * 12).clamp(premier, (w.date - 1).max(premier))
}

/// Exporte un lieu, ou le vrai lieu d'une personne trouvée dans tout le registre.
/// Exactement l'une des deux formes `lieu` et `qui` doit être donnée.
pub fn descendre(dossier: &Path, lieu: Option<&str>, qui: Option<&str>, annee: Option<i32>, sortie: Option<PathBuf>) {
    if lieu.is_some() == qui.is_some() { super::stop("Donne soit un lieu, soit --qui avec une personne : les deux formes ne se combinent pas.".into()); }
    let w = ouvrir(dossier);
    let d = date_regard(&w, annee);
    let traces = Traces::faire(&w.t);
    println!("{}", Terminal::detecter().italique("On déplie la rue et on relit le registre…"));
    let (x, repere, personne) = match (lieu, qui) {
        (Some(lieu), None) => {
            let l = lieu.parse::<usize>().ok().filter(|&l| l < w.lieux.len())
                .or_else(|| w.lieux.iter().position(|x| x.nom == lieu))
                .unwrap_or_else(|| super::stop(format!("« {lieu} » n'est ni un numéro ni le nom d'un lieu de ce monde.")));
            let x = w.instantane(&traces, l, d).unwrap_or_else(|| super::stop("Ce lieu ne s'exporte pas.".into()));
            (x, format!("lieu{l}"), None)
        }
        (None, Some(q)) => {
            let p = w.choisir_quelqu_un(q).unwrap_or_else(|e| super::stop(e));
            let x = w.instantane_de(&traces, p, d).unwrap_or_else(|e| super::stop(e));
            (x, format!("personne{p}"), Some(p))
        }
        _ => unreachable!(),
    };
    let chemin = sortie.unwrap_or_else(|| {
        let mut nom = dossier.file_name().unwrap_or_else(|| std::ffi::OsStr::new("monde")).to_owned();
        nom.push(format!("-{repere}-an{}.chr", an(d)));
        dossier.with_file_name(nom)
    });
    if let Err(e) = x.ecrire_fichier(&chemin) { super::stop(format!("Écriture impossible dans « {} ». {e}", chemin.display())); }
    println!("{}", x.resume());
    println!("Écrit dans « {} » ({} octets). Traduis-le avec `chronique traduire FICHIER --maximum 40`.", chemin.display(), milliers(std::fs::metadata(&chemin).map_or(0, |m| m.len()) as i64));
    if let Some(p) = personne {
        println!("Pour jouer sa vie : `cd jeu && cargo run --release -- --instantane {} --qui '#{}' --rendu pixel`.", chemin.display(), p);
    } else {
        println!("Pour le regarder : `cd jeu && cargo run --release -- --instantane {} --rendu pixel`.", chemin.display());
    }
}

/// Le lieu ou l'état d'un proche, sans lui prêter une adresse que le registre ne donne pas.
fn ou_dit(ou: &OuVu) -> String {
    match ou {
        OuVu::PasNe => "pas encore né à cette date".into(),
        OuVu::Mort(Some(l)) => format!("lieu de la mort : {}", l.nom),
        OuVu::Mort(None) => "lieu de la mort inconnu".into(),
        OuVu::Lieu(l) => format!("à {}", l.nom),
        OuVu::Armee(k) => format!("avec l'armée n°{k}"),
        OuVu::Troupe(k) => format!("avec la troupe n°{k}"),
        OuVu::Prison(f, nom) => format!("prisonnier de {nom} (fief n°{f})"),
        OuVu::Creux(k) => format!("dans le creux n°{k}"),
        OuVu::Inconnu => "lieu inconnu à cette date".into(),
    }
}

fn proche_dit(label: &str, p: &ProcheVu) -> String {
    let etat = match &p.ou { OuVu::PasNe => "pas encore né", _ if p.vivant => "vivant", _ => "mort" };
    let age = if matches!(&p.ou, OuVu::PasNe) { String::new() } else { format!(", {} ans", p.age) };
    format!("{label} : {} (#{}) — {etat}{age} ; {}", p.nom, p.id, ou_dit(&p.ou))
}

/// Montre les vrais proches de quelqu'un, avec leur propre lieu ou état à la date demandée.
pub fn siens(dossier: &Path, qui: &str, annee: Option<i32>) {
    let w = ouvrir(dossier);
    let p = w.choisir_quelqu_un(qui).unwrap_or_else(|e| super::stop(e));
    let d = date_regard(&w, annee);
    let s = w.les_siens(p, d).unwrap_or_else(|| super::stop(format!("Personne ne porte le numéro #{p} dans ce registre.")));
    let v = w.vie(p).unwrap_or_else(|| super::stop(format!("La vie de #{p} ne se lit pas.")));
    println!("Les siens de {} (#{}) — an {}.", w.t.nom_su(p, &v), p, an(d));
    if d < w.date - 1 { println!("Les liens sont ceux du registre à la fin du monde ; seuls l'état et le lieu sont datés. Le conjoint n'est pas daté par les noces."); }
    for (label, proche) in [("Père", s.pere.as_ref()), ("Mère", s.mere.as_ref()), ("Conjoint", s.conjoint.as_ref())] {
        println!("{}", proche.map_or_else(|| format!("{label} : inconnu dans le registre."), |p| proche_dit(label, p)));
    }
    for (label, proches) in [("Enfants", &s.enfants), ("Fratrie", &s.fratrie)] {
        println!("{label} :");
        if proches.is_empty() { println!("  aucun dans le registre."); }
        for p in proches { println!("  {}", proche_dit(label.trim_end_matches('s'), p)); }
    }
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
