//! Des mondes que personne n'a vus en écrivant le code : `-- neuves` les tire du numéro de version, et en change donc à chaque version.

/// La première graine à jouer : toujours la même, ou celle de cette version.
pub fn premiere(connue: u64) -> u64 {
    if !std::env::args().any(|a| a == "neuves") { return connue; }
    env!("CARGO_PKG_VERSION").split('.').filter_map(|n| n.parse::<u64>().ok()).fold(1, |t, n| t * 100 + n) * 200
}
