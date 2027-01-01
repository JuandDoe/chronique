//! Ouvre un grand monde gardé et dit ce qu'il pèse : ses lieux, ses fiefs, ses gens, ses vies, ses événements.
//!
//! Pour juger une taille, la mémoire que prend un monde déjà fait se mesure avec `/usr/bin/time -v` autour de cette commande.
//! `Taille::auto()` s'appuie sur ces mesures : c'est ce que ce repère garde.

use chronique::grand::evts::Genre;
use chronique::grand::garder::Carnet;
use chronique::grand::Terre;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dossier = a.get(1).cloned().unwrap_or_else(|| "monde-1-royaume".into());
    let c = Carnet(std::path::PathBuf::from(&dossier));
    let d = std::time::Instant::now();
    let w = match Terre::rouvrir(&c) {
        Ok(w) => w,
        Err(e) => { eprintln!("« {dossier} » ne s'ouvre pas : {e}"); std::process::exit(1); }
    };
    let (l, h) = w.taille.points();
    eprintln!(
        "{} — {l} × {h} km, graine {}, an {} : {:.2?} pour rouvrir",
        w.taille.nom(), w.graine, w.an(), d.elapsed()
    );
    eprintln!("  gens : {} vivants ; {} lieux, dont {} vivants ; {} fiefs ; {} peuples",
        w.population(), w.lieux.len(), w.lieux.iter().filter(|x| x.vivant()).count(), w.fiefs.len(), w.peuples.len());
    eprintln!("  vies : {} au registre, {} Mo ; {} événements ; {} années comptées",
        w.registre.suivant() - 1, w.registre.ecrits() / 1_000_000, w.evts.len(), w.annees.len());
    eprintln!("  carte : {} cases, {} de terre", w.carte.cases.len(), w.carte.nourrit());
    let n = |g: Genre| w.evts.iter().filter(|e| e.genre == g).count();
    eprintln!("  événements : {} émeutes, {} soumissions, {} famines, {} pestes, {} pendus, {} fondations",
        n(Genre::Emeute), n(Genre::Soumission), n(Genre::Famine), n(Genre::Peste), n(Genre::Coupable), n(Genre::Fondation));
}
