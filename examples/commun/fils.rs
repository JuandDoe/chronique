//! Un monde par fil, jamais plus de fils que de cœurs. Les réponses reviennent dans l'ordre des graines.

use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};

pub fn ensemble<T: Send>(graines: std::ops::Range<u64>, f: impl Fn(u64) -> T + Sync) -> Vec<T> {
    let g: Vec<u64> = graines.collect();
    let (suivant, vus) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).min(g.len());
    std::thread::scope(|s| for _ in 0..n { s.spawn(|| loop {
        let k = suivant.fetch_add(1, Ordering::Relaxed);
        let Some(&x) = g.get(k) else { break };
        let r = f(x);
        vus.lock().unwrap().push((k, r));
    }); });
    let mut vus = vus.into_inner().unwrap();
    vus.sort_by_key(|x| x.0);
    vus.into_iter().map(|x| x.1).collect()
}
