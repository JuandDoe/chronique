#[cfg(feature = "sqlite")]
use chronique::base;
use chronique::{export::Plume, modele::*, sim};
use std::path::PathBuf;
use std::process::exit;
use std::time::Instant;

const AIDE: &str = "Usage : chronique [options]

  --graine N        même graine, même monde (défaut : 1)
  --annees N        durée de l'histoire (défaut : 200)
  --population N    personnes suivies en même temps (défaut : 500)
  --sortie DOSSIER  dossier à créer (défaut : monde-<graine>)
  --sans-fichiers   simule sans rien écrire, pour mesurer la vitesse
  --recits N        affiche N récits dans le terminal";

fn erreur(m: &str) -> ! {
    eprintln!("{m}\n\n{AIDE}");
    exit(2)
}

fn main() {
    let mut cfg = Config { graine: 1, annees: 200, population: 500 };
    let (mut sortie, mut ecrire, mut recits) = (None, true, 0usize);
    let mut a = std::env::args().skip(1);
    while let Some(x) = a.next() {
        let mut val = || a.next().unwrap_or_else(|| erreur(&format!("Il manque une valeur après {x}.")));
        fn nb<T: std::str::FromStr>(s: String) -> T {
            s.parse().unwrap_or_else(|_| erreur(&format!("« {s} » n'est pas un nombre valide.")))
        }
        match x.as_str() {
            "--graine" => cfg.graine = nb(val()),
            "--annees" => cfg.annees = nb(val()),
            "--population" => cfg.population = nb(val()),
            "--recits" => recits = nb(val()),
            "--sortie" => sortie = Some(PathBuf::from(val())),
            "--sans-fichiers" => ecrire = false,
            "-h" | "--help" | "--aide" => { println!("{AIDE}"); return; }
            _ => erreur(&format!("Option inconnue : {x}")),
        }
    }
    if !(1..=5000).contains(&cfg.annees) { erreur("--annees doit être entre 1 et 5000."); }
    if !(100..=200_000).contains(&cfg.population) { erreur("--population doit être entre 100 et 200000."); }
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
