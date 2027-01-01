//! La ligne de commande : raconter une histoire, la faire vivre, en montrer la carte.

#[cfg(feature = "sqlite")]
use chronique::base;
use chronique::{bulle::partie::relire, export::Plume, grand::Taille, modele::*, observatoire::{self, Observatoire}, serveur::{self, Demande, Question}, sim, terminal::Terminal, vivant::Vivant};
use std::path::{Path, PathBuf};
use std::process::exit;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::{Duration, Instant};

/// Écrire sans jamais planter : `chronique | head` ferme le tube avant la fin, et ce n'est pas une erreur.
macro_rules! print { ($($x:tt)*) => {{ use std::io::Write; let _ = write!(std::io::stdout(), $($x)*); }} }
macro_rules! println { ($($x:tt)*) => {{ use std::io::Write; let _ = writeln!(std::io::stdout(), $($x)*); }} }
macro_rules! eprint { ($($x:tt)*) => {{ use std::io::Write; let _ = write!(std::io::stderr(), $($x)*); }} }
macro_rules! eprintln { ($($x:tt)*) => {{ use std::io::Write; let _ = writeln!(std::io::stderr(), $($x)*); }} }

mod creer;

const AIDE: &str = "Usage : chronique [options]          raconte une histoire entière d'un coup
        chronique vivre [options]    fait vivre le monde en direct, avec sa carte, ou le reprend
        chronique observer [options] une page web autonome : la carte rejoue toute une histoire
        chronique raconter PARTIE    écrit une partie du jeu en dossier Obsidian, avec sa carte
        chronique raconter DOSSIER   écrit le feuilleton et les fiches d'un grand monde pour Obsidian
        chronique affiche DOSSIER    écrit l'affiche d'un grand monde au format SVG
        chronique descendre DOSSIER LIEU   exporte un lieu d'un grand monde : sa rue, ses familles, à une date
        chronique descendre DOSSIER --qui QUI   exporte le vrai lieu de cette personne, dans tout le registre
        chronique siens DOSSIER QUI [--an N]   montre les parents, le conjoint, les enfants et la fratrie réels
        chronique traduire FICHIER [--maximum N]
                                      traduit un instantané en petit monde valide, sans l'ouvrir
        chronique creer [options]    un grand monde, où tout le monde existe : on le regarde naître
        chronique explorer DOSSIER   rouvre un grand monde
        chronique incarner [options] possède une âme dans le grand monde et y joue (terminal)

  --graine N        même graine, même monde (défaut : 1)
  --annees N        durée de l'histoire (défaut : 200)
  --population N    personnes suivies en même temps (défaut : 1000)
  --sortie CHEMIN   où écrire (défaut : monde-<graine>, monde-<graine>-vivant
                    ou observatoire-<graine>.html)
  --sans-fichiers   simule sans rien écrire, pour mesurer la vitesse
  --recits N        affiche N récits dans le terminal
  --taille T        pour « creer » : village, royaume, continent, monde, auto (la plus grande que la machine porte), ou LARGEURxHAUTEUR (défaut : royaume)
  --rythme R        pour « creer » : combien d'années du monde passent par seconde réelle quand on l'ouvre (défaut : 1)
  --an N            pour « descendre » ou « siens » : l'année regardée (défaut : la dernière)
  --qui QUI         pour « descendre » ou « siens » : nom entier ou #Aid dans tout le registre
  --reprendre F     pour « incarner » : reprend une session sauvée par « sauvegarde F »
  --maximum N       pour « traduire » : personnes au maximum (défaut : 120, maximum : 500)

« vivre » accepte --graine, --population et --sortie. « observer » accepte aussi --annees. « raconter » et « affiche » acceptent seulement --sortie. « descendre » accepte --an, --qui et --sortie ; « siens » accepte --an et --qui.
« traduire » accepte seulement --maximum. « creer » accepte --graine, --taille, --annees (défaut : 1000), --rythme (défaut : 1 an par seconde) et --sortie. S'il s'arrête en route, la même commande le reprend.";

const TOUCHES: &str = "Tape une commande, puis Entrée :
  (rien)  pause ou reprise
  + ou -  plus vite, moins vite
  10      sauter 10 ans d'un coup
  q       quitter ; la même commande reprendra ici";

/// Du plus lent au plus rapide : mois joués par pas, millisecondes entre deux pas.
const RYTHMES: [(i32, u64, &str); 7] = [
    (1, 20_000, "un mois toutes les 20 s"), (1, 10_000, "un mois toutes les 10 s"), (1, 5_000, "un mois toutes les 5 s"),
    (1, 2_000, "un mois toutes les 2 s"), (1, 1_000, "un mois par seconde"), (3, 1_000, "une saison par seconde"), (12, 1_000, "un an par seconde"),
];

/// À partir de ce poids, un événement mérite une ligne dans le terminal.
const MARQUANT: i32 = 38;

/// L'aide, les options en couleur.
fn aide(t: &Terminal) -> String {
    AIDE.lines().map(|l| match l.trim_start().split_once("  ") {
        Some((o, suite)) if o.starts_with("--") => format!("  {}  {suite}", t.touche(o)),
        _ => match l.split_once(" : ") { Some(("Usage", suite)) => format!("{} : {suite}", t.accent("Usage")), _ if !l.starts_with(' ') => t.envelopper(l, t.largeur()).join("\n"), _ => l.to_string() },
    }).collect::<Vec<_>>().join("\n")
}

/// Joue toute l'histoire, année par année. Si quelqu'un attend, il voit où l'on en est ; la barre s'efface ensuite.
fn derouler(w: &mut Monde, mut annee: impl FnMut(&mut Monde)) {
    let (t, debut, n) = (Terminal::detecter_erreur(), Instant::now(), w.cfg.annees);
    let mut dit = Duration::ZERO;
    for i in 0..n {
        annee(w);
        let la = debut.elapsed();
        if t.anime() && la > Duration::from_millis(400) && la - dit > Duration::from_millis(80) { eprint!("{}", t.avancement(&format!("L'an {}", an(w.date)), (i + 1) as f32 / n as f32)); dit = la; }
    }
    if dit > Duration::ZERO { eprint!("{}", t.effacer()); }
}

fn erreur(m: &str) -> ! {
    let t = Terminal::detecter_erreur();
    eprintln!("{}\n\n{}", t.erreur(m), aide(&t));
    exit(2)
}

fn stop(m: String) -> ! {
    eprintln!("{}", Terminal::detecter_erreur().erreur(&m));
    exit(1)
}

/// Joue `n` mois et annonce ce qui s'est passé de marquant.
fn pas(v: &mut Vivant, n: i32, t: &Terminal) {
    let avant = v.w.evts.len();
    if let Err(e) = v.avancer(n) { stop(format!("Écriture impossible : {e}. Relance la même commande pour reprendre.")); }
    let plume = Plume::new(&v.w);
    let marquants: Vec<Eid> = (avant..v.w.evts.len()).filter(|&e| v.w.evts[e].poids >= MARQUANT).collect();
    let tus = marquants.len().saturating_sub(12);
    if tus > 0 { println!("  {}", t.discret_italique(&format!("… {tus} autres événements marquants"))); }
    // Une année nouvelle s'annonce une fois.
    let mut annee = v.w.evts[..avant].iter().rev().find(|e| e.poids >= MARQUANT).map(|e| an(e.date));
    for &e in &marquants[tus..] {
        let evt = &v.w.evts[e];
        if annee != Some(an(evt.date)) { annee = Some(an(evt.date)); println!("{}", t.filet(&an(evt.date).to_string())); }
        println!("  {} {}  {}", t.marque_genre(evt.genre), t.date(&date_txt(evt.date)), t.titre(&plume.titre(e)));
    }
}

fn base_a_jour(v: &Vivant) {
    #[cfg(feature = "sqlite")]
    if let Err(e) = v.base() { eprintln!("{}", Terminal::detecter_erreur().avertissement(&format!("monde.db n'a pas pu être écrite : {e}"))); }
    #[cfg(not(feature = "sqlite"))]
    let _ = v;
}

enum Signal {
    Ligne(String),
    Web(Demande),
    /// Plus rien à lire au clavier (Ctrl+D).
    Fin,
}

impl From<Demande> for Signal {
    fn from(d: Demande) -> Signal { Signal::Web(d) }
}

/// La boucle de jeu. Le terminal et la carte lui donnent les mêmes ordres.
struct Jeu {
    v: Vivant,
    /// Indice dans `RYTHMES`.
    r: usize,
    pause: bool,
    dernier: Instant,
    t: Terminal,
}

impl Jeu {
    fn pauser(&mut self, pause: bool) {
        if pause == self.pause { return; }
        self.pause = pause;
        self.dernier = Instant::now();
        if pause {
            base_a_jour(&self.v);
            println!("{} {}. Entrée pour reprendre.", self.t.accent("Pause en"), self.t.date(&date_txt(self.v.w.date)));
        } else {
            println!("{}", self.t.italique("Le temps reprend."));
        }
    }

    fn regler(&mut self, r: usize) {
        self.r = r.min(RYTHMES.len() - 1);
        println!("{} : {}{}.", self.t.accent("Vitesse"), RYTHMES[self.r].2, if self.pause { self.t.discret(" (en pause)") } else { String::new() });
    }

    fn sauter(&mut self, n: i32) {
        println!("{}", self.t.italique(&format!("{n} an{} passe{}…", if n > 1 { "s" } else { "" }, if n > 1 { "nt" } else { "" })));
        let t = self.t.clone();
        pas(&mut self.v, n * 12, &t);
        if self.pause { base_a_jour(&self.v); }
        self.dernier = Instant::now();
        println!("{} {}.", self.t.accent("Nous sommes en"), self.t.date(&date_txt(self.v.w.date)));
    }

    /// Ce que la carte doit savoir de la boucle, en JSON.
    fn etat(&self) -> String {
        let noms: Vec<String> = RYTHMES.iter().map(|r| format!("{:?}", r.2)).collect();
        let (mois, ms, _) = RYTHMES[self.r];
        format!("{{\"pause\":{},\"r\":{},\"ms\":{},\"rythmes\":[{}]}}", self.pause, self.r, ms / mois as u64, noms.join(","))
    }

    fn repondre(&mut self, q: Question) -> String {
        match q {
            Question::Page => return self.v.vue.page(&self.v.w, Some(&self.etat())),
            Question::Suite(d, n) => return self.v.vue.donnees(&self.v.w, Some((d, n)), Some(&self.etat())),
            Question::Ordre(o) => match o.split_once(' ').unwrap_or((&o, "")) {
                ("pause", _) => self.pauser(true),
                ("reprise", _) => self.pauser(false),
                ("vitesse", r) => if let Ok(r) = r.parse() { self.regler(r); },
                ("saut", n) => if let Some(n) = annees(n) { self.sauter(n); },
                _ => {}
            },
        }
        self.etat()
    }
}

fn annees(s: &str) -> Option<i32> { s.parse().ok().filter(|n| (1..=1000).contains(n)) }

fn vivre(dossier: &Path, graine: u64, population: Option<usize>) {
    let t = Terminal::detecter();
    let mut v = Vivant::ouvrir(dossier, graine, population).unwrap_or_else(|e| stop(e));
    if v.w.joues == 0 { pas(&mut v, 1, &t); }
    let mut j = Jeu { v, r: 2, pause: false, dernier: Instant::now(), t: t.clone() };
    let (tx, rx) = channel();
    let carte = match serveur::ouvrir::<Signal>(tx.clone()) {
        Some(port) => format!("{} {}", t.accent("La carte en direct :"), t.touche(&format!("http://localhost:{port}"))),
        None => t.avertissement("La carte en direct n'a pas pu s'ouvrir : tous ses ports sont pris."),
    };
    let lignes = vec![
        format!("Le monde {graine} vit dans « {} ».", t.titre(&dossier.display().to_string())),
        format!("Nous sommes en {}, {}.", t.date(&date_txt(j.v.w.date)), RYTHMES[j.r].2),
        String::new(),
        carte,
        format!("Dans Obsidian : ouvre ce dossier, puis {}.", t.titre("En direct.md")),
        String::new(),
        t.accent("Tape une commande, puis Entrée :"),
        format!("{}   pause ou reprise", t.touche("(rien)")),
        format!("{}   plus vite, moins vite", t.touche("+ ou -")),
        format!("{}       sauter 10 ans d'un coup", t.touche("10")),
        format!("{}        quitter ; la même commande reprendra ici", t.touche("q")),
    ];
    println!("{}", t.panneau(&format!("{} Monde {graine} en direct", t.symbole()), &lignes));
    std::thread::spawn(move || {
        for l in std::io::stdin().lines().map_while(Result::ok) { if tx.send(Signal::Ligne(l)).is_err() { return; } }
        let _ = tx.send(Signal::Fin);
    });
    loop {
        let (mois, ms, _) = RYTHMES[j.r];
        let signal = if j.pause { rx.recv().map_err(|_| RecvTimeoutError::Disconnected) }
            else { rx.recv_timeout((j.dernier + Duration::from_millis(ms)).saturating_duration_since(Instant::now())) };
        let ligne = match signal {
            Err(RecvTimeoutError::Timeout) => { j.dernier = Instant::now(); let t = j.t.clone(); pas(&mut j.v, mois, &t); continue; }
            Ok(Signal::Web(d)) => { let _ = d.reponse.send(j.repondre(d.question)); continue; }
            Ok(Signal::Ligne(l)) => l,
            Ok(Signal::Fin) | Err(RecvTimeoutError::Disconnected) => "q".into(),
        };
        match ligne.trim() {
            "" | "p" => j.pauser(!j.pause),
            "+" => j.regler(j.r + 1),
            "-" => j.regler(j.r.saturating_sub(1)),
            "q" => {
                base_a_jour(&j.v);
                println!("{} {}. La même commande reprendra ici.", j.t.accent("Arrêt en"), j.t.date(&date_txt(j.v.w.date)));
                return;
            }
            s => match annees(s) {
                Some(n) => j.sauter(n),
                None => println!("{TOUCHES}"),
            },
        }
    }
}

/// Une partie jouée devient un dossier comme les autres. Le fichier de la partie n'est que lu.
fn raconter(partie: &Path, sortie: Option<PathBuf>) {
    let t = Terminal::detecter();
    let dossier = sortie.unwrap_or_else(|| PathBuf::from(partie.file_stem().unwrap_or(partie.as_os_str())));
    if dossier.exists() { stop(format!("« {} » existe déjà. Rien n'a été touché : choisis un autre --sortie.", dossier.display())); }
    println!("{}", t.italique("Je rejoue la partie…"));
    let (b, o) = relire(partie, &mut |_| ()).unwrap_or_else(|e| stop(e));
    let plume = Plume::new(&b.w);
    let vies: Vec<String> = (0..b.vies.len()).map(|v| format!("{}\n\n```text\n{}\n```\n", plume.texte(&format!("{{p:{}}}", b.vies[v].qui), true), b.recit(v))).collect();
    let r = plume.ecrire(&dossier).map_err(|e| e.to_string());
    #[cfg(feature = "sqlite")]
    let r = r.and_then(|n| base::ecrire(&b.w, &plume, &dossier.join("monde.db")).map(|_| n).map_err(|e| e.to_string()));
    let sans = format!("[[Mes vies]] · [[Accueil]]\n\n```text\n{}\n```\n", b.sans_moi().recit);
    let r = r.and_then(|n| std::fs::write(dossier.join("Le monde sans moi.md"), sans).map(|()| n + 1).map_err(|e| e.to_string()));
    let r = r.and_then(|n| std::fs::write(dossier.join("Mes vies.md"), vies.join("\n")).map(|()| n + 1).map_err(|e| e.to_string()))
        .and_then(|n| o.ecrire(&b.w, &dossier.join("carte.html")).map(|_| n + 1));
    match r {
        Ok(n) => {
            let phrase = format!("Ton histoire jusqu'en {}, en {} fichiers dans « {} ». Dans Obsidian : ouvre ce dossier, puis Accueil.md et Mes vies.md. La carte :", t.date(&date_txt(b.w.date)), t.titre(&n.to_string()), t.titre(&dossier.display().to_string()));
            println!("{}\n\n  {}\n", phrase, t.touche(&format!("xdg-open \"{}\"", dossier.join("carte.html").display())));
        }
        Err(e) => stop(format!("Écriture impossible : {e}")),
    }
}

/// Une page web autonome : la carte y rejoue toute l'histoire.
fn observer(cfg: Config, sortie: Option<PathBuf>) {
    let f = sortie.unwrap_or_else(|| PathBuf::from(format!("observatoire-{}.html", cfg.graine)));
    observatoire::libre(&f).unwrap_or_else(|e| stop(e));
    let mut w = sim::creer(cfg);
    let mut o = Observatoire::new(&w);
    derouler(&mut w, |w| o.avancer(w, 12));
    let n = o.ecrire(&w, &f).unwrap_or_else(|e| stop(e));
    let t = Terminal::detecter();
    let taille = format!("{:.1}", n as f32 / 1e6).replace('.', ",");
    let phrase = format!("{} ans d'histoire dans « {} » ({} Mo). Ouvre ce fichier dans ton navigateur :", t.titre(&w.cfg.annees.to_string()), t.titre(&f.display().to_string()), t.date(&taille));
    println!("{}\n\n  {}", phrase, t.touche(&format!("xdg-open \"{}\"", f.display())));
}

fn main() {
    let mut cfg = Config { graine: 1, annees: 200, population: 1000 };
    let (mut sortie, mut ecrire, mut recits) = (None, true, 0usize);
    let mut population = None;
    let mut maximum = None;
    let mut qui = None;
    let mut reprendre = None;
    let mut donnees = vec![];
    let mut a = std::env::args().skip(1).peekable();
    let commande = a.next_if(|x| ["vivre", "observer", "raconter", "creer", "explorer", "affiche", "descendre", "siens", "traduire", "incarner"].contains(&x.as_str())).unwrap_or_default();
    if commande == "creer" { cfg.annees = 1000; }
    let mut taille = Some(Taille::Royaume);
    let mut rythme: Option<f32> = None;
    let mut annee = None;
    let (source, second) = match commande.as_str() {
        "explorer" | "raconter" | "affiche" | "traduire" => (a.next_if(|x| !x.starts_with('-')).map(PathBuf::from), None),
        "descendre" | "siens" => (a.next_if(|x| !x.starts_with('-')).map(PathBuf::from), a.next_if(|x| !x.starts_with('-'))),
        _ => (None, None),
    };
    while let Some(x) = a.next() {
        let mut val = || a.next().unwrap_or_else(|| erreur(&format!("Il manque une valeur après {x}.")));
        fn nb<T: std::str::FromStr>(s: String) -> T {
            s.parse().unwrap_or_else(|_| erreur(&format!("« {s} » n'est pas un nombre valide.")))
        }
        donnees.push(x.clone());
        match x.as_str() {
            "--graine" => cfg.graine = nb(val()),
            "--annees" => cfg.annees = nb(val()),
            "--taille" => { let v = val(); taille = if v == "village" { None } else if v == "auto" { Some(Taille::auto()) } else { let t = Taille::depuis_texte(&v); if t.is_none() { erreur(&format!("« {v} » n'est pas une taille : village, royaume, continent, monde, auto, ou LARGEURxHAUTEUR (ex. 8192x4608).")); } t }; }
            "--rythme" => { let v: f32 = nb(val()); if !(v > 0.0 && v <= 100_000.0) { erreur("--rythme attend combien d'années du monde passent par seconde réelle, au-dessus de zéro (ex. 1, 0.5, 12)."); } rythme = Some(v * 12.0); }
            "--population" => { cfg.population = nb(val()); population = Some(cfg.population); }
            "--recits" => recits = nb(val()),
            "--sortie" => sortie = Some(PathBuf::from(val())),
            "--an" => annee = Some(nb(val())),
            "--maximum" => maximum = Some(nb(val())),
            "--qui" => qui = Some(val()),
            "--reprendre" => reprendre = Some(PathBuf::from(val())),
            "--sans-fichiers" => ecrire = false,
            "-h" | "--help" | "--aide" => { println!("{}", aide(&Terminal::detecter())); return; }
            _ => erreur(&format!("Option inconnue : {x}")),
        }
    }
    if !(1..=5000).contains(&cfg.annees) { erreur("--annees doit être entre 1 et 5000."); }
    if !(100..=200_000).contains(&cfg.population) { erreur("--population doit être entre 100 et 200000."); }
    let permis: &[&str] = match commande.as_str() {
        "vivre" => &["--graine", "--population", "--sortie"],
        "observer" => &["--graine", "--population", "--annees", "--sortie"],
        "creer" => &["--graine", "--taille", "--annees", "--rythme", "--sortie"],
        "explorer" => &[],
        "raconter" | "affiche" => &["--sortie"],
        "descendre" => &["--an", "--sortie", "--qui"],
        "siens" => &["--an", "--qui"],
        "traduire" => &["--maximum"],
        "incarner" => &["--graine", "--taille", "--annees", "--qui", "--sortie", "--reprendre"],
        _ => &["--graine", "--population", "--annees", "--sortie", "--sans-fichiers", "--recits"],
    };
    if let Some(x) = donnees.iter().find(|x| !permis.contains(&x.as_str())) { erreur(&format!("{x} n'a pas de sens avec « chronique {commande} ».")); }
    if commande == "descendre" && second.is_some() == qui.is_some() { erreur("Donne soit un LIEU, soit --qui QUI : les deux formes ne se combinent pas."); }
    if commande == "siens" && second.is_some() == qui.is_some() { erreur("Donne une personne, par son nom entier ou #Aid, soit en argument soit avec --qui."); }
    if matches!(commande.as_str(), "explorer" | "affiche") {
        let monde = source.unwrap_or_else(|| erreur(&format!("Quel monde ? Donne son dossier : chronique {commande} monde-1-royaume")));
        if commande == "affiche" { return creer::emporter(&monde, sortie, true); }
        return creer::explorer(&monde);
    }
    if commande == "traduire" {
        let fichier = source.unwrap_or_else(|| erreur("Quel instantané ? Donne un fichier .chr : chronique traduire monde-1-royaume-lieu12-an500.chr"));
        return creer::traduire(&fichier, maximum.unwrap_or(chronique::traduire::MAXIMUM_DEFAUT));
    }
    if commande == "descendre" {
        let monde = source.unwrap_or_else(|| erreur("Quel monde ? Donne son dossier : chronique descendre monde-1-royaume Montfaucon"));
        return creer::descendre(&monde, second.as_deref(), qui.as_deref(), annee, sortie);
    }
    if commande == "siens" {
        let monde = source.unwrap_or_else(|| erreur("Quel monde ? Donne son dossier : chronique siens monde-1-royaume '#12'"));
        let personne = second.as_deref().or(qui.as_deref()).unwrap_or_else(|| erreur("Quelle personne ? Donne son nom entier ou #Aid."));
        return creer::siens(&monde, personne, annee);
    }
    if commande == "creer" {
        // Le village, c'est l'autre moteur : mille personnes, et une page qui les montre toutes.
        let Some(t) = taille else { return observer(cfg, sortie); };
        let dossier = sortie.unwrap_or_else(|| PathBuf::from(format!("monde-{}-{}", cfg.graine, t.nom())));
        return creer::creer(&dossier, cfg.graine, t, cfg.annees, rythme.unwrap_or(chronique::grand::RYTHME_DEFAUT));
    }
    if commande == "incarner" {
        if let Some(f) = reprendre {
            if qui.is_some() || donnees.iter().any(|x| ["--graine", "--taille", "--annees"].contains(&x.as_str())) {
                erreur("--reprendre relit une session sauvée : --graine, --taille, --annees et --qui n'y ont pas de sens.");
            }
            if let Err(e) = chronique::incarnation::reprendre_cli(&f, sortie.as_deref()) {
                erreur(&e);
            }
            return;
        }
        let t = taille.unwrap_or(Taille::Royaume);
        let qui_aid = qui.as_deref().and_then(|q| q.strip_prefix('#')).and_then(|n| n.parse::<u32>().ok());
        if qui.is_some() && qui_aid.is_none() {
            erreur("--qui attend #Aid (ex: --qui #12) pour « incarner ».");
        }
        if let Err(e) = chronique::incarnation::jouer_cli(cfg.graine, t, cfg.annees, qui_aid, sortie.as_deref()) {
            erreur(&e);
        }
        return;
    }
    if commande == "observer" { return observer(cfg, sortie); }
    if commande == "raconter" {
        let f = source.unwrap_or_else(|| erreur("Donne le fichier d'une partie ou le dossier d'un grand monde."));
        if f.is_dir() { return creer::emporter(&f, sortie, false); }
        return raconter(&f, sortie);
    }
    if commande == "vivre" {
        vivre(&sortie.unwrap_or_else(|| PathBuf::from(format!("monde-{}-vivant", cfg.graine))), cfg.graine, population);
        return;
    }
    let dossier = sortie.unwrap_or_else(|| PathBuf::from(format!("monde-{}", cfg.graine)));
    if ecrire && dossier.exists() {
        erreur(&format!("« {} » existe déjà. Rien n'a été touché : choisis un autre --sortie.", dossier.display()));
    }
    let t = Terminal::detecter();
    let debut = Instant::now();
    let mut w = sim::creer(cfg);
    derouler(&mut w, |w| w.avancer(12));
    let duree = format!("{:.2}", debut.elapsed().as_secs_f32()).replace('.', ",");
    let mut lignes = vec![
        format!("{} ans simulés en {} s", t.titre(&w.cfg.annees.to_string()), t.date(&duree)),
        format!("{} personnes · {} événements", t.titre(&w.personnes.len().to_string()), t.titre(&w.evts.len().to_string())),
        String::new(),
    ];
    let plume = Plume::new(&w);
    lignes.extend(plume.bilan_console(&t));
    println!("{}", t.panneau(&format!("{} Chronique du monde n° {}", t.symbole(), w.cfg.graine), &lignes));
    if recits > 0 {
        let rs = plume.recits(recits);
        let titres = plume.titres(&rs);
        for (i, r) in rs.iter().enumerate() {
            print!("{}", plume.recit_console(r, &titres[i], i + 1, &t));
        }
    }
    if ecrire {
        let debut = Instant::now();
        let r = plume.ecrire(&dossier).map_err(|e| e.to_string());
        #[cfg(feature = "sqlite")]
        let r = r.and_then(|n| base::ecrire(&w, &plume, &dossier.join("monde.db")).map(|_| n).map_err(|e| e.to_string()));
        match r {
            Ok(n) => {
                let duree = format!("{:.1}", debut.elapsed().as_secs_f32()).replace('.', ",");
                println!("{} fichiers écrits dans « {} » en {} s. Ouvre ce dossier dans Obsidian, puis Accueil.md.", t.titre(&n.to_string()), t.titre(&dossier.display().to_string()), t.date(&duree));
            }
            Err(e) => stop(format!("Écriture impossible : {e}")),
        }
    }
}
