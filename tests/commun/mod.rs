//! Ce que partagent les essais : une graine par fil, sans jamais en lancer plus que la machine n'a de cœurs.

use std::sync::{Condvar, Mutex, OnceLock};

/// Le nombre de places libres, pour tous les essais à la fois.
static PLACES: OnceLock<(Mutex<usize>, Condvar)> = OnceLock::new();

/// Une place parmi les cœurs, rendue même si l'essai échoue.
struct Place;
impl Place {
    fn prendre() -> Place {
        let (m, c) = PLACES.get_or_init(|| (Mutex::new(std::thread::available_parallelism().map_or(4, |n| n.get())), Condvar::new()));
        *c.wait_while(m.lock().unwrap(), |n| *n == 0).unwrap() -= 1;
        Place
    }
}
impl Drop for Place {
    fn drop(&mut self) { let (m, c) = PLACES.get().unwrap(); *m.lock().unwrap() += 1; c.notify_one(); }
}

/// `GRAINES=100 cargo test --release` joue les mêmes essais sur d'autres mondes : celui qui ne tient qu'à ses graines tombe.
pub fn ailleurs() -> u64 { static A: OnceLock<u64> = OnceLock::new(); *A.get_or_init(|| std::env::var("GRAINES").ok().and_then(|n| n.parse().ok()).unwrap_or(0)) }

/// Joue f sur chacun, tous en même temps, et rend les résultats dans l'ordre.
pub fn ensemble<G: Send, T: Send>(sur: impl IntoIterator<Item = G>, f: impl Fn(G) -> T + Sync) -> Vec<T> {
    let f = &f;
    std::thread::scope(|s| {
        let fils: Vec<_> = sur.into_iter().map(|g| s.spawn(move || { let _place = Place::prendre(); f(g) })).collect();
        fils.into_iter().map(|x| x.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}
