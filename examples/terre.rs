use chronique::grand::{evts::Genre, image::png, Taille, Terre};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g: u64 = a[1].parse().unwrap();
    let t = Taille::TOUTES.into_iter().find(|t| t.nom() == a[2]).unwrap();
    let ans: i32 = a[3].parse().unwrap();
    let limite: f32 = a.get(4).map_or(60.0, |x| x.parse().unwrap());
    let d = std::time::Instant::now();
    let chemin = std::path::PathBuf::from(format!("vies-{g}.bin"));
    let mut w = Terre::creer(g, t, Some(&chemin)).unwrap();
    eprintln!("dressée en {:.1?} ; {} nourrit {}", d.elapsed(), w.lieux[0].nom, w.carte.nourrit());
    let d = std::time::Instant::now();
    for k in 0..ans {
        w.passer_un_an();
        if std::env::var("LOIS").is_ok() && k % if k > std::env::var("FIN").ok().and_then(|x| x.parse().ok()).unwrap_or(i32::MAX) { 1 } else { 5 } == 0 { let f = w.lois(); if !f.is_empty() {
            eprintln!("an {} : {}", w.an(), f.join(" ; "));
            for n in f[0].split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse::<u32>().ok()).filter(|&x| x > 5000) { let v = w.registre.vie(n); eprintln!("  {n} : {:?} {:?} {}\n    {}", w.trouver(n), v, v.filter(|v| v.evt > 0).map_or(String::new(), |v| chronique::grand::dits::clair(&w.dire(v.evt - 1))), w.traces(n).iter().rev().take(4).map(|&e| format!("{} {}", w.quand(e), chronique::grand::dits::clair(&w.dire(e)))).collect::<Vec<_>>().join(" | ")); }
            break;
        } }
        if k % (ans / 20).max(1) == 0 || k + 1 == ans {
            let vivants = w.lieux.iter().filter(|l| l.vivant()).count();
            let gros = w.lieux.iter().max_by_key(|l| l.ames.len()).unwrap();
            let assiette = w.lieux.iter().filter(|l| l.vivant()).map(|l| l.assiette as i64 * l.ames.len() as i64).sum::<i64>() / w.population().max(1) as i64;
            eprintln!("an {:>4} : {:>8} gens, {:>5} lieux ({} morts), assiette {assiette}, {} nés en tout, {} peuples, plus gros {} {} ; {:.1?}, registre {} Mo", w.an(), w.population(), vivants, w.lieux.len() - vivants, w.registre.suivant() - 1, w.peuples.len(), gros.nom, gros.ames.len(), d.elapsed(), w.registre.poids() / 1_000_000);
        }
        // Les six plus grosses villes : ce qu'elles ont, et de qui elles dépendent.
        if std::env::var("SONDE").is_ok() && k % (ans / 6).max(1) == 0 {
            let mut v: Vec<usize> = (0..w.lieux.len()).collect();
            v.sort_by_key(|&l| std::cmp::Reverse(w.lieux[l].ames.len()));
            eprintln!("    frappé {}, perdu {}, chez les seigneurs {}, dans les villes {}, dans les villages {} ; cours {}", w.or_frappe, w.or_perdu, w.fiefs.iter().map(|f| f.or).sum::<i64>(), w.lieux.iter().filter(|l| l.ames.len() > 1500).map(|l| l.or).sum::<i64>(), w.lieux.iter().filter(|l| l.ames.len() <= 1500).map(|l| l.or).sum::<i64>(), w.cours); eprintln!("    savoirs : {:?}", w.savoirs.villes);
            for &l in v.iter().take(6) { let x = &w.lieux[l]; let f = w.fiefs.get(x.fief as usize); eprintln!("    {:<24} {:>6} gens, or {:>6}, biens {:>3}, assiette {:>3}, murs {:>3}, sait {:>2} | seigneur : or {:>6}, {:>2} lieux, las {:>3}", x.nom, x.ames.len(), x.or, x.biens, x.assiette, x.murs, x.sait.count_ones(), f.map_or(0, |f| f.or), f.map_or(0, |f| f.lieux.len()), f.map_or(0, |f| w.fiefs[f.tete as usize].las)); }
        }
        if d.elapsed().as_secs_f32() > limite { eprintln!("coupé en l'an {}", w.an()); break; }
    }
    let f = w.lois();
    eprintln!("lois : {}", if f.is_empty() { "tout tient".into() } else { f.join("\n  ") });
    // Ce que l'histoire a produit.
    let mut n = std::collections::BTreeMap::new();
    for e in &w.evts { let x = n.entry(format!("{:?}", e.genre)).or_insert((0, 0i64)); x.0 += 1; x.1 += e.n[0] as i64; }
    eprintln!("{}", n.iter().map(|(k, v)| format!("{k} {} ({})", v.0, v.1)).collect::<Vec<_>>().join(", "));
    let mut b: Vec<_> = w.batailles.iter().collect();
    b.sort_by_key(|b| std::cmp::Reverse(b.morts()));
    for b in b.iter().take(6) { let c = &b.camps; eprintln!("  bataille {} en {} : {} contre {}, {} morts en {} min, héros {} coups ; {:?}", chronique::grand::noms::de(&w.lieux[b.lieu as usize].nom), chronique::grand::ames::an(w.evts[b.evt as usize].date), c[0].hommes, c[1].hommes, b.morts(), b.minutes, b.coups, b.forts.iter().map(|f| f.quoi).collect::<Vec<_>>()); }
    let mut t: Vec<_> = w.souverains().collect();
    t.sort_by_key(|&f| std::cmp::Reverse(w.fiefs[f].gens));
    eprintln!("{} terres sans maître au-dessus, {} fiefs en tout ; {}", t.len(), w.fiefs.iter().filter(|f| f.vit()).count(), t.iter().take(8).map(|&f| format!("{} ({} gens, {} lieux)", w.nom_du_pays(f), w.fiefs[f].gens, w.fiefs[f].villages)).collect::<Vec<_>>().join(", "));
    // Les dix pires journées, et la plus petite chose d'où elles viennent.
    if std::env::var("DITS").is_ok() {
        use chronique::grand::dits::clair;
        let mut v: Vec<u32> = (0..w.evts.len() as u32).collect();
        v.sort_by_key(|&e| std::cmp::Reverse((w.morts_de(e), e)));
        for &e in v.iter().take(5) { eprintln!("\n--- {} morts, {}", w.morts_de(e), w.quand(e)); for x in w.etincelle(e) { eprintln!("  {} : {}", w.quand(x), clair(&w.dire(x))); } }
        // La pire bataille, et le jour d'après.
        if let Some(b) = w.batailles.iter().filter(|b| !b.camps[0].liste.is_empty()).max_by_key(|b| b.morts()) { eprintln!("\nLendemain : {}", clair(&w.dire(b.evt))); for x in w.dire_le_lendemain(b) { eprintln!("Lendemain : {}", clair(&x)); } }
        let mut n = std::collections::BTreeMap::new();
        for f in w.figures.values() { if let Some(s) = f.surnom { *n.entry(s.dire(false)).or_insert(0) += 1; } }
        eprintln!("surnoms : {n:?}");
        // Vingt événements au hasard, un par genre.
        let mut vus = std::collections::BTreeSet::new();
        eprintln!();
        for i in 0..w.evts.len() { let i = (i * 7919 + 13) % w.evts.len(); if vus.insert(w.evts[i].genre) { eprintln!("{:?} : {}", w.evts[i].genre, clair(&w.dire(i as u32))); } }
    }
    use chronique::grand::registre::Fin;
    eprintln!("morts : {}", Fin::TOUTES.iter().filter(|f| w.registre.fins[**f as usize] > 0).map(|f| format!("{f:?} {}", w.registre.fins[*f as usize])).collect::<Vec<_>>().join(", "));
    for p in &w.peuples { eprintln!("  {} (style {}), né en {}, {} lieux", p.nom, p.style, chronique::grand::ames::an(p.ne), w.lieux.iter().filter(|l| l.vivant() && w.peuples[l.peuple as usize].nom == p.nom).count()); }
    let nes = w.registre.suivant() as u64;
    let c = chronique::grand::garder::Carnet(std::path::PathBuf::from(format!("monde-{g}")));
    let d = std::time::Instant::now();
    let n = w.garder(&c).unwrap();
    let a = &w.annales;
    eprintln!("gardé en {:.1?}, {} Mo ; annales : {} terres, {} pays, {} marches, {} touches, {} noms", d.elapsed(), n / 1_000_000, a.terres.len(), a.pays.len(), a.marches.len(), a.touches.len(), a.noms.len());
    let o = w.registre.ecrits();
    eprintln!("registre : {} vies, {} Mo, {:.1} octets par vie ; {} fondations", nes, o / 1_000_000, o as f64 / nes as f64, w.evts.iter().filter(|e| e.genre == Genre::Fondation).count());
    // La carte des gens.
    let (l, h) = (w.carte.relief.l, w.carte.relief.h);
    let mut p = w.carte.peindre();
    const C: [[u8; 3]; 12] = [[214, 74, 58], [66, 112, 200], [236, 184, 58], [112, 60, 150], [40, 150, 120], [230, 120, 40], [200, 90, 150], [90, 90, 90], [150, 200, 70], [120, 70, 40], [70, 180, 220], [240, 220, 200]];
    for x in w.lieux.iter().filter(|x| x.vivant()) {
        let c = C[x.peuple as usize % 12];
        let (cx, cy) = ((x.case as usize % w.carte.l * 4 + 2) as i32, (x.case as usize / w.carte.l * 4 + 2) as i32);
        let r = if x.ames.len() > 2000 { 3 } else { 1 };
        for b in -r..=r { for a in -r..=r { let (u, v) = (cx + a, cy + b); if u >= 0 && v >= 0 && (u as usize) < l && (v as usize) < h { let i = (v as usize * l + u as usize) * 3; p[i..i + 3].copy_from_slice(&c); } } }
    }
    std::fs::write(format!("gens-{g}.png"), png(l, h, &p)).unwrap();
}
