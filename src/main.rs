#[cfg(feature = "sqlite")]
use chronique::base;
use chronique::{export::Plume, modele::*, observatoire::{self, Observatoire}, sim, vivant::Vivant};
use std::path::{Path, PathBuf};
use std::process::exit;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::{Duration, Instant};

const AIDE: &str = "Usage : chronique [options]          raconte une histoire entière d'un coup
        chronique vivre [options]    fait vivre le monde en direct, ou le reprend
        chronique observer [options] une page web : la carte qui vit et le temps qui défile

  --graine N        même graine, même monde (défaut : 1)
  --annees N        durée de l'histoire (défaut : 200)
  --population N    personnes suivies en même temps (défaut : 500)
  --sortie CHEMIN   où écrire (défaut : monde-<graine>, monde-<graine>-vivant
                    ou observatoire-<graine>.html)
  --sans-fichiers   simule sans rien écrire, pour mesurer la vitesse
  --recits N        affiche N récits dans le terminal

« vivre » n'accepte que --graine, --population et --sortie ; « observer » accepte aussi --annees.";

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

fn erreur(m: &str) -> ! {
    eprintln!("{m}\n\n{AIDE}");
    exit(2)
}

fn stop(m: String) -> ! {
    eprintln!("{m}");
    exit(1)
}

/// Joue `n` mois et annonce ce qui s'est passé de marquant.
fn pas(v: &mut Vivant, n: i32) {
    let avant = v.w.evts.len();
    if let Err(e) = v.avancer(n) { stop(format!("Écriture impossible : {e}. Relance la même commande pour reprendre.")); }
    let plume = Plume::new(&v.w);
    let marquants: Vec<Eid> = (avant..v.w.evts.len()).filter(|&e| v.w.evts[e].poids >= MARQUANT).collect();
    let tus = marquants.len().saturating_sub(12);
    if tus > 0 { println!("  … {tus} autres événements marquants"); }
    for &e in &marquants[tus..] { println!("  {} : {}", date_txt(v.w.evts[e].date), plume.titre(e)); }
}

fn base_a_jour(v: &Vivant) {
    #[cfg(feature = "sqlite")]
    if let Err(e) = v.base() { eprintln!("monde.db n'a pas pu être écrite : {e}"); }
    #[cfg(not(feature = "sqlite"))]
    let _ = v;
}

fn vivre(dossier: &Path, graine: u64, population: Option<usize>) {
    let mut v = Vivant::ouvrir(dossier, graine, population).unwrap_or_else(|e| stop(e));
    if v.w.joues == 0 { pas(&mut v, 1); }
    let mut r = 2;
    println!("Le monde {graine} vit dans « {} ». Nous sommes en {}, {}.\nOuvre ce dossier dans Obsidian, puis En direct.md.\n\n{TOUCHES}\n", dossier.display(), date_txt(v.w.date), RYTHMES[r].2);
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for l in std::io::stdin().lines().map_while(Result::ok) { if tx.send(l).is_err() { return; } }
        // Fin de l'entrée (Ctrl+D) : le canal se ferme, et l'on quitte.
    });
    let mut pause = false;
    let mut dernier = Instant::now();
    loop {
        let (mois, ms, _) = RYTHMES[r];
        let ordre = if pause { rx.recv().map_err(|_| RecvTimeoutError::Disconnected) }
            else { rx.recv_timeout((dernier + Duration::from_millis(ms)).saturating_duration_since(Instant::now())) };
        let ordre = match ordre {
            Ok(x) => x,
            Err(RecvTimeoutError::Timeout) => { dernier = Instant::now(); pas(&mut v, mois); continue; }
            Err(RecvTimeoutError::Disconnected) => "q".into(),
        };
        match ordre.trim() {
            "" | "p" => {
                pause = !pause;
                if pause { base_a_jour(&v); println!("Pause en {}. Entrée pour reprendre.", date_txt(v.w.date)); }
                else { dernier = Instant::now(); println!("Le temps reprend."); }
            }
            s @ ("+" | "-") => {
                r = if s == "+" { (r + 1).min(RYTHMES.len() - 1) } else { r.saturating_sub(1) };
                println!("Vitesse : {}{}.", RYTHMES[r].2, if pause { " (en pause)" } else { "" });
            }
            "q" => {
                base_a_jour(&v);
                println!("Arrêt en {}. La même commande reprendra ici.", date_txt(v.w.date));
                return;
            }
            s => match s.parse::<i32>() {
                Ok(n) if (1..=1000).contains(&n) => {
                    println!("{n} an{} passe{}…", if n > 1 { "s" } else { "" }, if n > 1 { "nt" } else { "" });
                    pas(&mut v, n * 12);
                    if pause { base_a_jour(&v); }
                    dernier = Instant::now();
                    println!("Nous sommes en {}.", date_txt(v.w.date));
                }
                _ => println!("{TOUCHES}"),
            },
        }
    }
}

fn main() {
    let mut cfg = Config { graine: 1, annees: 200, population: 500 };
    let (mut sortie, mut ecrire, mut recits) = (None, true, 0usize);
    let mut population = None;
    let mut donnees = vec![];
    let mut a = std::env::args().skip(1).peekable();
    let commande = a.next_if(|x| x == "vivre" || x == "observer").unwrap_or_default();
    while let Some(x) = a.next() {
        let mut val = || a.next().unwrap_or_else(|| erreur(&format!("Il manque une valeur après {x}.")));
        fn nb<T: std::str::FromStr>(s: String) -> T {
            s.parse().unwrap_or_else(|_| erreur(&format!("« {s} » n'est pas un nombre valide.")))
        }
        donnees.push(x.clone());
        match x.as_str() {
            "--graine" => cfg.graine = nb(val()),
            "--annees" => cfg.annees = nb(val()),
            "--population" => { cfg.population = nb(val()); population = Some(cfg.population); }
            "--recits" => recits = nb(val()),
            "--sortie" => sortie = Some(PathBuf::from(val())),
            "--sans-fichiers" => ecrire = false,
            "-h" | "--help" | "--aide" => { println!("{AIDE}"); return; }
            _ => erreur(&format!("Option inconnue : {x}")),
        }
    }
    if !(1..=5000).contains(&cfg.annees) { erreur("--annees doit être entre 1 et 5000."); }
    if !(100..=200_000).contains(&cfg.population) { erreur("--population doit être entre 100 et 200000."); }
    let hors_sujet: &[&str] = match commande.as_str() { "vivre" => &["--annees", "--recits", "--sans-fichiers"], "observer" => &["--recits", "--sans-fichiers"], _ => &[] };
    if let Some(x) = donnees.iter().find(|x| hors_sujet.contains(&x.as_str())) { erreur(&format!("{x} n'a pas de sens avec « {commande} ».")); }
    if commande == "observer" {
        let f = sortie.unwrap_or_else(|| PathBuf::from(format!("observatoire-{}.html", cfg.graine)));
        observatoire::libre(&f).unwrap_or_else(|e| stop(e));
        let annees = cfg.annees;
        let n = Observatoire::observer(cfg).ecrire(&f).unwrap_or_else(|e| stop(e));
        println!("{annees} ans d'histoire dans « {} » ({:.1} Mo). Ouvre ce fichier dans ton navigateur :\n\n  xdg-open \"{}\"", f.display(), n as f32 / 1e6, f.display());
        return;
    }
    if commande == "vivre" {
        vivre(&sortie.unwrap_or_else(|| PathBuf::from(format!("monde-{}-vivant", cfg.graine))), cfg.graine, population);
        return;
    }
    let dossier = sortie.unwrap_or_else(|| PathBuf::from(format!("monde-{}", cfg.graine)));
    if ecrire && dossier.exists() {
        erreur(&format!("« {} » existe déjà. Rien n'a été touché : choisis un autre --sortie.", dossier.display()));
    }
    let t = Instant::now();
    let mut w = sim::creer(cfg);
    w.simuler();
    println!("Monde {} : {} ans simulés en {:.2} s. {} personnes, {} événements.", w.cfg.graine, w.cfg.annees, t.elapsed().as_secs_f32(), w.personnes.len(), w.evts.len());
    let plume = Plume::new(&w);
    for r in plume.recits(recits) { println!("\n==========\n\n{}", plume.recit_txt(&r, false)); }
    if ecrire {
        let t = Instant::now();
        let r = plume.ecrire(&dossier).map_err(|e| e.to_string());
        #[cfg(feature = "sqlite")]
        let r = r.and_then(|n| base::ecrire(&w, &plume, &dossier.join("monde.db")).map(|_| n).map_err(|e| e.to_string()));
        match r {
            Ok(n) => println!("{n} fichiers écrits dans « {} » en {:.1} s. Ouvre ce dossier dans Obsidian, puis Accueil.md.", dossier.display(), t.elapsed().as_secs_f32()),
            Err(e) => { eprintln!("Écriture impossible : {e}"); exit(1) }
        }
    }
}
