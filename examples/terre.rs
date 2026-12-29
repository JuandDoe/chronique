use chronique::grand::{carte::{Carte, Sous}, climat::Biome, image::png, Taille};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g: u64 = a[1].parse().unwrap();
    let t = Taille::TOUTES.into_iter().find(|t| t.nom() == a[2]).unwrap();
    let d = std::time::Instant::now();
    let c = Carte::dresser(g, t);
    eprintln!("graine {g} : dressée en {:.1?} ; {} fleuves, {} lacs, {} volcans, {} îles ; nourrit {} personnes", d.elapsed(), c.eaux.fleuves.len(), c.eaux.lacs, c.relief.volcans.len(), c.ile.iter().max().unwrap(), c.nourrit());
    let n = c.cases.iter().filter(|c| c.terre()).count();
    let parts: Vec<String> = Biome::TOUS[1..].iter().map(|&b| format!("{b:?} {}", c.cases.iter().filter(|c| c.terre() && c.biome == b).count() * 100 / n)).collect();
    eprintln!("  {} ; mines d'or {}", parts.join(", "), c.cases.iter().filter(|c| c.mine == Sous::Or).count());
    let v = png(c.relief.l, c.relief.h, &c.peindre());
    std::fs::write(&a[3], &v).unwrap();
    eprintln!("  {} Ko, en tout {:.1?}", v.len() / 1000, d.elapsed());
}
