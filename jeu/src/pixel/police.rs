//! La police du rendu pixel : dessinée ici, lettre par lettre, puis écrite en mémoire comme un fichier TrueType. Un pixel de lettre fait un gros pixel de l'image.

/// Une ligne fait onze pixels : neuf au-dessus du pied des lettres, deux dessous.
pub const HAUTE: i32 = 11;
const PIED: i32 = 9;
/// Le corps de la police, en pixels : écrite à cette taille, une lettre tombe juste sur la grille.
pub const CORPS: i32 = 8;

/// Une lettre : la rangée où elle commence, puis ses rangées. Les capitales commencent à 2, les minuscules à 4, les jambages finissent à 10.
const LETTRES: &[(char, i32, &str)] = &[
    ('a', 4, ".##./...#/.###/#..#/.###"), ('b', 2, "#.../#.../###./#..#/#..#/#..#/###."), ('c', 4, ".##/#../#../#../.##"), ('d', 2, "...#/...#/.###/#..#/#..#/#..#/.###"), ('e', 4, ".##./#..#/####/#.../.###"),
    ('f', 2, ".##/#../###/#../#../#../#.."), ('g', 4, ".###/#..#/#..#/#..#/.###/...#/.##."), ('h', 2, "#.../#.../###./#..#/#..#/#..#/#..#"), ('i', 2, "#/./#/#/#/#/#"), ('j', 2, ".#/../.#/.#/.#/.#/.#/.#/#."),
    ('k', 2, "#.../#.../#..#/#.#./##../#.#./#..#"), ('l', 2, "#./#./#./#./#./#./.#"), ('m', 4, "##.#./#.#.#/#.#.#/#.#.#/#.#.#"), ('n', 4, "###./#..#/#..#/#..#/#..#"), ('o', 4, ".##./#..#/#..#/#..#/.##."),
    ('p', 4, "###./#..#/#..#/#..#/###./#.../#..."), ('q', 4, ".###/#..#/#..#/#..#/.###/...#/...#"), ('r', 4, "#.#/##./#../#../#.."), ('s', 4, ".##/#../.#./..#/##."), ('t', 2, ".#./.#./###/.#./.#./.#./..#"),
    ('u', 4, "#..#/#..#/#..#/#..#/.###"), ('v', 4, "#.#/#.#/#.#/#.#/.#."), ('w', 4, "#.#.#/#.#.#/#.#.#/#.#.#/.#.#."), ('x', 4, "#.#/#.#/.#./#.#/#.#"), ('y', 4, "#..#/#..#/#..#/#..#/.###/...#/.##."), ('z', 4, "####/...#/.##./#.../####"),
    ('ı', 4, "#/#/#/#/#"), ('œ', 4, ".##.##./#..#..#/#..####/#..#.../.##.###"), ('æ', 4, "##.##./..#..#/.#####/#.#.../.#.###"),
    ('A', 2, ".##./#..#/#..#/####/#..#/#..#/#..#"), ('B', 2, "###./#..#/#..#/###./#..#/#..#/###."), ('C', 2, ".##./#..#/#.../#.../#.../#..#/.##."), ('D', 2, "###./#..#/#..#/#..#/#..#/#..#/###."), ('E', 2, "####/#.../#.../###./#.../#.../####"),
    ('F', 2, "####/#.../#.../###./#.../#.../#..."), ('G', 2, ".##./#..#/#.../#.##/#..#/#..#/.###"), ('H', 2, "#..#/#..#/#..#/####/#..#/#..#/#..#"), ('I', 2, "###/.#./.#./.#./.#./.#./###"), ('J', 2, "..##/...#/...#/...#/...#/#..#/.##."),
    ('K', 2, "#..#/#..#/#.#./##../#.#./#..#/#..#"), ('L', 2, "#.../#.../#.../#.../#.../#.../####"), ('M', 2, "#...#/##.##/#.#.#/#.#.#/#...#/#...#/#...#"), ('N', 2, "#..#/#..#/##.#/##.#/#.##/#.##/#..#"), ('O', 2, ".##./#..#/#..#/#..#/#..#/#..#/.##."),
    ('P', 2, "###./#..#/#..#/###./#.../#.../#..."), ('Q', 2, ".##./#..#/#..#/#..#/#..#/#.#./.#.#"), ('R', 2, "###./#..#/#..#/###./#.#./#..#/#..#"), ('S', 2, ".###/#.../#.../.##./...#/...#/###."), ('T', 2, "#####/..#../..#../..#../..#../..#../..#.."),
    ('U', 2, "#..#/#..#/#..#/#..#/#..#/#..#/.##."), ('V', 2, "#...#/#...#/#...#/#...#/.#.#./.#.#./..#.."), ('W', 2, "#...#/#...#/#...#/#.#.#/#.#.#/##.##/#...#"), ('X', 2, "#...#/#...#/.#.#./..#../.#.#./#...#/#...#"), ('Y', 2, "#...#/#...#/.#.#./..#../..#../..#../..#.."),
    ('Z', 2, "####/...#/...#/.##./#.../#.../####"), ('Œ', 2, ".######/#..#.../#..#.../#..###./#..#.../#..#.../.######"), ('Æ', 2, ".######/#..#.../#..#.../######./#..#.../#..#.../#..####"),
    ('0', 2, ".##./#..#/#..#/#..#/#..#/#..#/.##."), ('1', 2, ".#./##./.#./.#./.#./.#./###"), ('2', 2, ".##./#..#/...#/..#./.#../#.../####"), ('3', 2, ".##./#..#/...#/.##./...#/#..#/.##."), ('4', 2, "...#/..##/.#.#/#..#/####/...#/...#"),
    ('5', 2, "####/#.../###./...#/...#/#..#/.##."), ('6', 2, ".##./#.../#.../###./#..#/#..#/.##."), ('7', 2, "####/...#/...#/..#./..#./.#../.#.."), ('8', 2, ".##./#..#/#..#/.##./#..#/#..#/.##."), ('9', 2, ".##./#..#/#..#/.###/...#/...#/.##."),
    ('.', 8, "#"), (',', 8, ".#/.#/#."), (':', 5, "#/././#"), (';', 5, ".#/../../.#/#."), ('!', 2, "#/#/#/#/#/./#"), ('?', 2, ".##./#..#/...#/..#./.#../..../.#.."), ('\'', 2, ".#/.#/#."), ('’', 2, ".#/.#/#."), ('‘', 2, "#./#./.#"), ('"', 2, "#.#/#.#"),
    ('«', 5, ".#.#/#.#./.#.#"), ('»', 5, "#.#./.#.#/#.#."), ('(', 2, ".#/#./#./#./#./#./#./.#"), (')', 2, "#./.#/.#/.#/.#/.#/.#/#."), ('[', 2, "##/#./#./#./#./#./##"), (']', 2, "##/.#/.#/.#/.#/.#/##"),
    ('-', 6, "###"), ('–', 6, "####"), ('—', 6, "######"), ('…', 8, "#.#.#"), ('/', 2, "..#/..#/.#./.#./.#./#../#.."), ('+', 5, ".#./###/.#."), ('=', 5, "###/.../###"), ('%', 3, "##..#/##.#./..#../.#.##/#..##"), ('*', 2, "#.#/.#./#.#"),
    ('°', 2, ".#./#.#/.#."), ('·', 6, "#"), ('_', 9, "####"), ('<', 4, "..#/.#./#../.#./..#"), ('>', 4, "#../.#./..#/.#./#.."), ('|', 2, "#/#/#/#/#/#/#/#"), ('→', 5, "..#./####/..#."), ('←', 5, ".#../####/.#.."), ('↑', 3, "..#../.###./#.#.#/..#../..#../..#.."),
        ('↓', 3, "..#../..#../..#../#.#.#/.###./..#.."), ('†', 2, ".#./###/.#./.#./.#./.#./.#."),
    ('◆', 3, "..#../.###./#####/.###./..#.."), ('■', 4, "####/####/####/####"), ('●', 4, ".##./####/####/.##."), ('○', 4, ".##./#..#/#..#/.##."), ('&', 2, ".#../#.#./#.#./.#../#.##/#.#./.#.#"), ('#', 3, ".#.#/####/.#.#/####/.#.#"),
];

/// Un accent, posé au milieu de la lettre : ses deux rangées, comptées depuis celle du haut.
const ACCENTS: &[(&str, &str, [&str; 2])] = &[("éúíóáý", "euıoay", [".#", "#."]), ("èùìòà", "euıoa", ["#.", ".#"]), ("êûîôâ", "euıoa", [".#.", "#.#"]), ("ëüïöäÿ", "euıoay", ["...", "#.#"]), ("ñõã", "noa", [".#.#", "#.#."]), ("å", "a", ["##", "##"]),
    ("ÉÚÍÓÁÝ", "EUIOAY", [".#", "#."]), ("ÈÙÌÒÀ", "EUIOA", ["#.", ".#"]), ("ÊÛÎÔÂ", "EUIOA", [".#.", "#.#"]), ("ËÜÏÖÄŸ", "EUIOAY", ["...", "#.#"]), ("ÑÕÃ", "NOA", [".#.#", "#.#."]), ("Å", "A", ["##", "##"])];

/// Une lettre, pixel par pixel.
#[derive(Clone)]
pub struct Lettre { pub large: i32, pub points: Vec<(i32, i32)> }

fn lire(depart: i32, dessin: &str) -> Lettre {
    let large = dessin.split('/').map(|l| l.len()).max().unwrap_or(0) as i32;
    Lettre { large, points: dessin.split('/').enumerate().flat_map(|(j, l)| l.bytes().enumerate().filter(|x| x.1 == b'#').map(move |(i, _)| (i as i32, depart + j as i32))).collect() }
}

/// Toutes les lettres qu'on sait écrire, accents compris.
pub fn lettres() -> Vec<(char, Lettre)> {
    let mut v: Vec<(char, Lettre)> = LETTRES.iter().map(|&(c, j, d)| (c, lire(j, d))).collect();
    let trouver = |c: char| LETTRES.iter().find(|l| l.0 == c).map(|&(_, j, d)| (j, d));
    for &(faits, bases, accent) in ACCENTS { for (fait, base) in faits.chars().zip(bases.chars()) {
        let Some((j, d)) = trouver(base) else { continue };
        // Une capitale perd une rangée, pour que son accent tienne dans la ligne.
        let grande = j == 2;
        let d = if grande { let mut l: Vec<&str> = d.split('/').collect(); l.remove(if base == 'Y' { 5 } else { 2 }); l.join("/") } else { d.into() };
        let mut l = lire(j + grande as i32, &d);
        let a = lire(if grande { 0 } else { 1 }, &accent.join("/"));
        // Un accent plus large que la lettre la pousse.
        let pousse = ((a.large - l.large + 1) / 2).max(0);
        let decale = pousse + (l.large - a.large + if accent[0] == ".#" { 1 } else { 0 }).div_euclid(2);
        for p in &mut l.points { p.0 += pousse; }
        l.large = (l.large + pousse).max(decale + a.large);
        l.points.extend(a.points.iter().map(|&(x, y)| (x + decale, y)));
        v.push((fait, l));
    } }
    for (c, base) in [('ç', 'c'), ('Ç', 'C')] { if let Some((j, d)) = trouver(base) { let mut l = lire(j, d); let m = l.large / 2; l.points.extend([(m, 9), (m - 1, 10)]); v.push((c, l)); } }
    v.push((' ', Lettre { large: 2, points: vec![] }));
    v.push(('\u{a0}', Lettre { large: 2, points: vec![] }));
    v.sort_by_key(|x| x.0);
    v
}

/// Unités par pixel de lettre.
const U: i32 = 128;

/// La même lettre, deux fois plus grande : chaque point en fait quatre, et l'escalier d'une diagonale s'arrondit. Agrandie sans cela, elle aurait des pixels plus gros que l'image.
fn grandir(l: &Lettre) -> Lettre {
    let est = |x: i32, y: i32| l.points.contains(&(x, y));
    let mut points = vec![];
    for (x, y) in (-1..HAUTE + 1).flat_map(|y| (-1..l.large + 1).map(move |x| (x, y))) {
        let (ici, haut, bas, gauche, droite) = (est(x, y), est(x, y - 1), est(x, y + 1), est(x - 1, y), est(x + 1, y));
        // À chaque coin : ses deux voisins s'accordent, et les deux d'en face n'en sont pas.
        for (dx, dy, a, b, c, d) in [(0, 0, gauche, haut, bas, droite), (1, 0, droite, haut, bas, gauche), (0, 1, gauche, bas, haut, droite), (1, 1, droite, bas, haut, gauche)] {
            if if a == b && a != c && b != d { a } else { ici } { points.push((x * 2 + dx, y * 2 + dy)); }
        }
    }
    Lettre { large: l.large * 2, points: points.into_iter().filter(|p| p.0 >= 0 && p.0 < l.large * 2 && p.1 >= 0 && p.1 < HAUTE * 2).collect() }
}

/// Des rectangles pour tracer des points : par rangées, puis réunis de haut en bas.
fn rectangles(l: &Lettre) -> Vec<[i32; 4]> {
    let mut r: Vec<[i32; 4]> = vec![];
    for y in l.points.iter().map(|p| p.1).min().unwrap_or(0)..l.points.iter().map(|p| p.1 + 1).max().unwrap_or(0) {
        let mut x = 0;
        while x < l.large {
            if !l.points.contains(&(x, y)) { x += 1; continue; }
            let debut = x;
            while l.points.contains(&(x, y)) { x += 1; }
            match r.iter_mut().find(|q| q[0] == debut && q[2] == x && q[3] == y) { Some(q) => q[3] = y + 1, None => r.push([debut, y, x, y + 1]) }
        }
    }
    r
}

/// La police, au format TrueType : ce que tout logiciel sait lire. En grand, elle a deux fois plus de pixels pour la même taille : on l'écrit deux fois plus haut.
pub fn ttf(grande: bool) -> Vec<u8> {
    fn u16s(v: &[i32]) -> Vec<u8> { v.iter().flat_map(|&x| (x as u16).to_be_bytes()).collect() }
    fn u32s(v: &[u32]) -> Vec<u8> { v.iter().flat_map(|x| x.to_be_bytes()).collect() }
    let mut lettres = lettres();
    if grande { for l in &mut lettres { l.1 = grandir(&l.1); } }
    let fois = 1 + grande as i32;
    let un = U / fois;
    // La première lettre du fichier est celle qui manque : un carré vide.
    let manque = lire(2, "####/#..#/#..#/#..#/#..#/#..#/####");
    let toutes: Vec<&Lettre> = std::iter::once(&manque).chain(lettres.iter().map(|x| &x.1)).collect();
    let n = toutes.len() as i32;
    let (mut glyf, mut loca, mut hmtx) = (vec![], vec![0u32], vec![]);
    let (mut points_max, mut traits_max) = (0, 0);
    for l in &toutes {
        let r = rectangles(l);
        if !r.is_empty() {
            let coins: Vec<(i32, i32)> = r.iter().flat_map(|&[x0, y0, x1, y1]| { let (h, b) = ((PIED * fois - y0) * un, (PIED * fois - y1) * un); [(x0 * un, b), (x0 * un, h), (x1 * un, h), (x1 * un, b)] }).collect();
            let borne = |f: fn(&(i32, i32)) -> i32| (coins.iter().map(f).min().unwrap_or(0), coins.iter().map(f).max().unwrap_or(0));
            let ((x0, x1), (y0, y1)) = (borne(|p| p.0), borne(|p| p.1));
            glyf.extend(u16s(&[r.len() as i32, x0, y0, x1, y1]));
            glyf.extend(u16s(&(0..r.len() as i32).map(|k| k * 4 + 3).collect::<Vec<_>>()));
            glyf.extend(u16s(&[0]));
            glyf.extend(coins.iter().map(|_| 1u8));
            for axe in [|p: &(i32, i32)| p.0, |p: &(i32, i32)| p.1] { let mut avant = 0; for p in &coins { glyf.extend(u16s(&[axe(p) - avant])); avant = axe(p); } }
            while glyf.len() % 4 != 0 { glyf.push(0); }
            (points_max, traits_max) = (points_max.max(coins.len() as i32), traits_max.max(r.len() as i32));
        }
        loca.push(glyf.len() as u32);
        hmtx.extend(u16s(&[(l.large + fois) * un, l.points.iter().map(|p| p.0).min().unwrap_or(0) * un]));
    }
    // Une plage par lettre, et la dernière que le format réclame.
    let codes: Vec<i32> = lettres.iter().map(|x| x.0 as i32).collect();
    let plages = codes.len() as i32 + 1;
    let puissance = (plages as f32).log2().floor() as i32;
    let cherche = 2 * (1 << puissance);
    let bouts = |de: i32| codes.iter().map(|c| c + de).chain([0xFFFF]).collect::<Vec<_>>();
    let ecarts: Vec<i32> = codes.iter().enumerate().map(|(k, c)| k as i32 + 1 - c).chain([1]).collect();
    let cmap = [u16s(&[0, 1, 3, 1, 0, 12]), u16s(&[4, 16 + 8 * plages, 0, plages * 2, cherche, puissance, plages * 2 - cherche]), u16s(&bouts(0)), u16s(&[0]), u16s(&bouts(0)), u16s(&ecarts), u16s(&vec![0; plages as usize])].concat();
    let noms = [(1, "Chronique Pixel"), (2, "Regular"), (3, "Chronique Pixel 1"), (4, "Chronique Pixel"), (5, "Version 1.0"), (6, "ChroniquePixel")];
    let (mut table, mut textes) = (u16s(&[0, noms.len() as i32, 6 + 12 * noms.len() as i32]), vec![]);
    for (quoi, mots) in noms { let m: Vec<u8> = mots.encode_utf16().flat_map(|c| c.to_be_bytes()).collect(); table.extend(u16s(&[3, 1, 0x409, quoi, m.len() as i32, textes.len() as i32])); textes.extend(m); }
    table.extend(textes);
    let (monte, descend) = (PIED * U, (PIED - HAUTE) * U);
    let head = [u32s(&[0x10000, 0x10000, 0, 0x5F0F_3CF5]), u16s(&[3, CORPS * U]), vec![0; 16], u16s(&[0, descend, 9 * U, monte, 0, 6, 2, 1, 0])].concat();
    let hhea = [u32s(&[0x10000]), u16s(&[monte, descend, 0, 9 * U, 0, 0, 9 * U, 1, 0, 0, 0, 0, 0, 0, 0, n])].concat();
    let maxp = [u32s(&[0x10000]), u16s(&[n, points_max, traits_max, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0])].concat();
    let os2 = [u16s(&[4, 5 * U, 400, 5, 0, 4 * U, 4 * U, 0, U, 4 * U, 4 * U, 0, 4 * U, U, 5 * U, 0]), vec![0; 10], u32s(&[1, 0, 0, 0]), b"CHRO".to_vec(), u16s(&[0x40, codes[0], 0xFFFD, monte, descend, 0, monte, -descend]), u32s(&[1, 0]), u16s(&[5 * U, 7 * U, 0, 32, 1])].concat();
    let post = [u32s(&[0x30000, 0]), u16s(&[-U, U]), u32s(&[0, 0, 0, 0, 0])].concat();
    let tables: [(&[u8; 4], Vec<u8>); 10] = [(b"OS/2", os2), (b"cmap", cmap), (b"glyf", glyf), (b"head", head), (b"hhea", hhea), (b"hmtx", hmtx), (b"loca", u32s(&loca)), (b"maxp", maxp), (b"name", table), (b"post", post)];
    let mut fichier = [u32s(&[0x10000]), u16s(&[tables.len() as i32, 128, 3, tables.len() as i32 * 16 - 128])].concat();
    let mut ou = 12 + 16 * tables.len();
    for (nom, t) in &tables {
        let somme = t.chunks(4).fold(0u32, |s, b| { let mut q = [0; 4]; q[..b.len()].copy_from_slice(b); s.wrapping_add(u32::from_be_bytes(q)) });
        fichier.extend(*nom);
        fichier.extend(u32s(&[somme, ou as u32, t.len() as u32]));
        ou += t.len().next_multiple_of(4);
    }
    for (_, t) in &tables { fichier.extend(t); while fichier.len() % 4 != 0 { fichier.push(0); } }
    fichier
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tout ce que le jeu peut écrire a sa lettre : une case vide au milieu d'une phrase se verrait.
    #[test]
    fn toutes_les_lettres_y_sont() {
        let la: Vec<char> = lettres().into_iter().map(|x| x.0).collect();
        for c in ('a'..='z').chain('A'..='Z').chain('0'..='9').chain("éèêëàâäùûüîïôöçœæÿÉÈÊËÀÂÙÛÎÏÔÇŒ «»…—–’'\",.:;!?()[]-+=/%°·*<>_\u{a0}".chars()) { assert!(la.contains(&c), "il manque « {c} »"); }
        for (_, l) in lettres() { assert!(l.points.iter().all(|p| (0..l.large).contains(&p.0) && (0..HAUTE).contains(&p.1))); }
        // En grand, une barre reste une barre, et un rond n'a plus de coins.
        let grande = |c: char| grandir(&lettres().into_iter().find(|x| x.0 == c).unwrap().1);
        assert_eq!(grande('i').points.len(), 4 * lettres().iter().find(|x| x.0 == 'i').unwrap().1.points.len());
        assert!(!grande('o').points.contains(&(1, 8)) && grande('o').points.contains(&(2, 8)));
    }
}
