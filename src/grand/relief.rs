//! La terre avant les hommes : des plaques qui se poussent, des montagnes qui montent, et l'eau qui les use pendant des millions d'années.
//!
//! Repères : `Relief::sculpter()` fait tout. On essaie d'abord vingt-quatre formes de continent et l'on garde la plus belle (`forme()`, `beaute()`), puis l'érosion travaille du grossier au fin (`user()`). `Pente` dit par où l'eau s'en va. Un point fait un kilomètre.

use super::des::{brasser, bruit, ensemble, grille, relief as etages, Cle};
use super::Taille;

/// Une montagne qui fume, ou qui fumera.
#[derive(Clone, Copy, Debug)]
pub struct Volcan { pub x: u16, pub y: u16, pub haut: i32 }

/// Deux plaques qui se touchent, en morceaux d'une centaine de kilomètres : ce qui tient, et ce qui finit par céder.
#[derive(Clone, Debug)]
pub struct Faille { pub points: Vec<(u16, u16)>, pub vitesse: f32 }

pub struct Relief {
    pub l: usize,
    pub h: usize,
    /// L'altitude en mètres. Sous zéro, la mer.
    pub z: Vec<f32>,
    pub volcans: Vec<Volcan>,
    pub failles: Vec<Faille>,
}

struct Plaque { x: f32, y: f32, vx: f32, vy: f32 }

/// Par où l'eau s'en va : `ordre` va de la mer vers les sources, et ce qui est en aval vient toujours avant.
pub struct Pente { pub ordre: Vec<u32>, pub aval: Vec<u32>, pub eau: Vec<f32> }

pub const VOISINS: [(i32, i32, f32); 8] = [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 1.414), (-1, 1, 1.414), (1, -1, 1.414), (-1, -1, 1.414)];

/// Les huit cases d'à côté, sans sortir de la carte.
pub fn autour(l: usize, h: usize, i: usize) -> impl Iterator<Item = (usize, f32)> {
    let (x, y) = ((i % l) as i32, (i / l) as i32);
    VOISINS.iter().filter_map(move |&(dx, dy, d)| { let (a, b) = (x + dx, y + dy); (a >= 0 && b >= 0 && a < l as i32 && b < h as i32).then(|| (b as usize * l + a as usize, d)) })
}

/// Suit l'eau depuis la mer : chaque terre se déverse vers le voisin le plus bas déjà atteint. Les creux se remplissent. L'eau hésite un peu, autrement à chaque `tour` : sans cela, elle suivrait la grille.
pub fn ecouler(l: usize, h: usize, z: &[f32], terre: &[bool], tour: u64) -> Pente {
    let n = l * h;
    let (mut aval, mut eau, mut vu, mut ordre) = (vec![u32::MAX; n], vec![0f32; n], vec![0u8; n], Vec::with_capacity(n / 2));
    let mut seaux: Vec<Vec<u32>> = vec![];
    let poser = |s: &mut Vec<Vec<u32>>, w: f32, i: usize| { let k = (w.max(0.0) * 8.0) as usize; if s.len() <= k { s.resize(k + 1, vec![]); } s[k].push(i as u32); };
    for i in 0..n {
        if terre[i] { continue; }
        vu[i] = 2;
        for (j, _) in autour(l, h, i) { if terre[j] && vu[j] == 0 { vu[j] = 1; eau[j] = z[j].max(0.01); aval[j] = i as u32; poser(&mut seaux, eau[j], j); } }
    }
    let mut k = 0;
    while k < seaux.len() {
        let Some(i) = seaux[k].pop() else { k += 1; continue };
        let i = i as usize;
        let (mut pente, mut vers) = (f32::MIN, aval[i]);
        for (j, d) in autour(l, h, i) {
            match vu[j] {
                2 => { let p = (eau[i] - if terre[j] { eau[j] } else { 0.0 }) / d * (0.8 + (brasser((i * 8191 + j) as u64 ^ tour << 40) & 255) as f32 / 640.0); if p > pente && p >= 0.0 { pente = p; vers = j as u32; } }
                0 => { vu[j] = 1; eau[j] = z[j].max(eau[i] + 0.002); aval[j] = i as u32; poser(&mut seaux, eau[j].max(k as f32 / 8.0), j); }
                _ => {}
            }
        }
        aval[i] = vers;
        vu[i] = 2;
        ordre.push(i as u32);
    }
    Pente { ordre, aval, eau }
}

/// De combien la grille est tordue en ce point, en kilomètres. Jamais assez pour se replier.
fn tordre(g: u64, x: f32, y: f32) -> (f32, f32) {
    let d = |k: u64| 13.0 * bruit(g ^ k, x / 61.0, y / 61.0) + 3.4 * bruit(g ^ (k + 1), x / 17.0, y / 17.0);
    (d(0x71), d(0x73))
}

/// Entre deux grilles : la valeur au point (x, y) de la petite, comptés en fractions de case.
fn entre(l: usize, h: usize, v: &[f32], x: f32, y: f32) -> f32 {
    let (x, y) = (x.clamp(0.0, l as f32 - 1.001), y.clamp(0.0, h as f32 - 1.001));
    let (a, b) = (x as usize, y as usize);
    let (u, w) = (x - a as f32, y - b as f32);
    let i = b * l + a;
    (v[i] * (1.0 - u) + v[i + 1] * u) * (1.0 - w) + (v[i + l] * (1.0 - u) + v[i + l + 1] * u) * w
}

/// À quel point ce lieu tient de la terre plutôt que de la mer.
fn forme(g: u64, t: Taille, x: f32, y: f32) -> f32 {
    let (l, h) = t.points();
    let (l, h) = (l as f32, h as f32);
    let grand = match t { Taille::Monde => l * 0.24, Taille::Continent => l * 0.40, _ => l * 0.52 };
    let (ox, oy) = (x + grand * 0.16 * etages(g ^ 0x11, x / grand * 2.1, y / grand * 2.1, 4), y + grand * 0.16 * etages(g ^ 0x12, x / grand * 2.1, y / grand * 2.1, 4));
    // La mer finit toujours par gagner, mais pas en suivant le cadre : le bord lui-même est un hasard.
    let (a, b) = ((x / l - 0.5) * 2.0, (y / h - 0.5) * 2.0);
    let loin = (a * a * a * a + b * b * b * b).sqrt().sqrt() + 0.30 * etages(g ^ 0x15, x / l * 3.1, y / l * 3.1, 4);
    let large = ((loin - 0.52) / 0.40).clamp(0.0, 1.0);
    let centre = if t == Taille::Monde { 0.06 } else { 0.26 - 0.30 * (a * a + b * b) };
    let cadre = ((0.055 + 0.03 * bruit(g ^ 0x16, x / l * 11.0, y / l * 11.0) - (x.min(l - x) / l).min(y.min(h - y) / h)) / 0.055).max(0.0);
    etages(g ^ 0x13, ox / grand, oy / grand, 6) * 1.45 + etages(g ^ 0x14, ox / grand * 3.7, oy / grand * 3.7, 7) * 0.46 + centre - large * large * (3.0 - 2.0 * large) * 0.95 - cadre * 6.0
}

/// Un continent se choisit : d'un seul tenant ou presque, découpé, avec des îles, et de l'eau tout autour.
fn beaute(g: u64, t: Taille) -> (f32, f32) {
    let (l, h) = t.points();
    let pas = l / 128;
    let (a, b) = (l / pas, h / pas);
    let v: Vec<f32> = (0..a * b).map(|i| forme(g, t, ((i % a) * pas) as f32, ((i / a) * pas) as f32)).collect();
    let mut tri = v.clone();
    tri.sort_unstable_by(f32::total_cmp);
    let niveau = tri[((a * b) as f32 * (1.0 - t.part_de_terre())) as usize];
    let terre: Vec<bool> = v.iter().map(|&x| x > niveau).collect();
    let total = terre.iter().filter(|&&x| x).count().max(1);
    let (mut vu, mut iles) = (vec![false; a * b], vec![]);
    for i in 0..a * b {
        if !terre[i] || vu[i] { continue; }
        let (mut pile, mut n) = (vec![i], 0);
        vu[i] = true;
        while let Some(j) = pile.pop() { n += 1; for (k, _) in autour(a, b, j) { if terre[k] && !vu[k] { vu[k] = true; pile.push(k); } } }
        iles.push(n);
    }
    iles.sort_unstable_by(|a, b| b.cmp(a));
    let cotes = (0..a * b).filter(|&i| terre[i] && autour(a, b, i).any(|(j, _)| !terre[j])).count();
    let premier = iles[0] as f32 / total as f32;
    let voulu = match t { Taille::Monde => 0.42, _ => 0.84 };
    let moyennes = iles.iter().skip(1).filter(|&&n| n * 200 > total && n * 9 < total).count().min(6) as f32;
    let cadre = (0..a * b).filter(|&i| terre[i] && { let (x, y) = (i % a, i / a); x * 20 < a || y * 20 < b || (a - x) * 20 < a || (b - y) * 20 < b }).count() as f32 / total as f32;
    (cotes as f32 / (total as f32).sqrt() * 0.16 + moyennes * 0.16 - (premier - voulu).abs() * 4.0 - cadre * 30.0, niveau)
}

/// L'usure : ce qui monte est rongé par l'eau qui passe, d'autant plus qu'il en passe beaucoup. `pas` est la taille d'une case, en kilomètres.
fn user(l: usize, h: usize, pas: f32, z: &mut [f32], terre: &[bool], monte: &[f32], tours: usize, mut pendant: impl FnMut(usize, &[f32])) {
    const USURE: f32 = 0.14;
    let mut aire = vec![1f32; l * h];
    for tour in 0..tours {
        let p = ecouler(l, h, z, terre, tour as u64 + 1);
        aire.fill(1.0);
        for &i in p.ordre.iter().rev() { let (i, r) = (i as usize, p.aval[i as usize] as usize); if terre[r] { aire[r] += aire[i]; } }
        for &i in &p.ordre {
            let i = i as usize;
            let r = p.aval[i] as usize;
            let bas = if terre[r] { z[r] } else { 0.0 };
            let long = if (i % l) != (r % l) && (i / l) != (r / l) { 1.414 } else { 1.0 };
            let k = USURE * aire[i].sqrt() / long;
            let fond = if p.eau[i] > z[i] + 0.5 { z[i] + (p.eau[i] - z[i]) * 0.6 } else { z[i] };
            let mut n = (fond + monte[i] + k * bas) / (1.0 + k);
            // Une pente trop raide s'éboule.
            let raide = bas + 420.0 * pas * long;
            if n > raide { n = raide; }
            z[i] = n.max(0.5);
        }
        // Les versants s'arrondissent un peu.
        if tour % 4 == 3 { let v = z.to_vec(); for i in 0..l * h { if terre[i] { let (mut s, mut q) = (0.0, 0.0); for (j, _) in autour(l, h, i) { s += v[j].max(0.0); q += 1.0; } z[i] = v[i] * 0.9 + s / q * 0.1; } } }
        pendant(tour, z);
    }
}

/// La terre telle qu'elle est en chemin, remise droite : de quoi la montrer pendant qu'elle se fait. `part` : où l'on en est, de 0 à 1. La mer est sous zéro.
pub struct Ebauche { pub part: f32, pub l: usize, pub h: usize, pub z: Vec<f32> }
/// La finesse de chaque étape, en kilomètres, et combien de fois l'eau y passe.
const ETAPES: [(usize, usize); 5] = [(16, 110), (8, 70), (4, 34), (2, 14), (1, 5)];
/// Tous les combien de tours on se montre.
const MONTRER: usize = 4;

impl Relief {
    pub fn sculpter(graine: u64, t: Taille) -> Relief { Relief::sculpter_devant(graine, t, None) }
    /// La même terre, sous les yeux de quelqu'un : `voir` en reçoit une ébauche tous les quelques tours.
    pub fn sculpter_devant(graine: u64, t: Taille, mut voir: Option<&mut dyn FnMut(Ebauche)>) -> Relief {
        let (l, h) = t.points();
        let cle = Cle::new(graine, "terre", 0);
        let mut essais: Vec<u64> = (0..24u64).map(|k| cle.pour(k).brut()).collect();
        let notes = ensemble(1 << 30, &mut essais, |_, g| beaute(*g, t));
        let k = (0..essais.len()).max_by(|&a, &b| notes[a].0.total_cmp(&notes[b].0).then(b.cmp(&a))).unwrap();
        let (g, niveau) = (essais[k], notes[k].1);
        let plaques = plaques(g, t, l as f32, h as f32);
        let large = match t { Taille::Royaume => 70.0, Taille::Continent => 120.0, _ => 170.0 };
        // Ce que la poussée des plaques fait monter ici, en mètres par tour, et si cela serre.
        let pousse = |x: f32, y: f32| {
            let c = contact(&plaques, g, x, y);
            // Une chaîne n'est pas un mur : des massifs et des cols, des plis qui se suivent, et un versant plus raide que l'autre.
            let massif = (0.62 + 1.25 * etages(g ^ 0x21, x / 46.0, y / 46.0, 4)).clamp(0.10, 1.7);
            let onde = c.loin / 21.0 + 1.6 * etages(g ^ 0x23, x / 70.0, y / 70.0, 3);
            let onde = ((onde - onde.floor()) * 2.0 - 1.0).abs();
            let pli = (1.0 - c.loin / (large * if c.a < c.b { 0.8 } else { 1.25 })).max(0.0);
            let mont = c.serre.max(0.0) * pli * pli * 112.0 * massif * (0.45 + 0.95 * onde * onde * (3.0 - 2.0 * onde));
            // De grandes plaines, et des pays de collines.
            let bosse = (0.10 + 1.5 * etages(g ^ 0x22, x / 230.0, y / 230.0, 4)).max(0.0);
            1.1 + mont + 11.0 * bosse * bosse
        };
        let mut z: Vec<f32> = vec![];
        let (mut pl, mut ph) = (0, 0);
        let (vl, vh) = (l.min(if t == Taille::Royaume { 384 } else { 512 }), h * l.min(if t == Taille::Royaume { 384 } else { 512 }) / l);
        let mut faits = 0;
        for (pas, tours) in ETAPES {
            let (a, b) = (l / pas, h / pas);
            // L'eau suit la grille, et cela se voit. On use donc une grille tordue, et l'on ne la redresse qu'au dernier tour.
            let ou = |x: usize, y: usize| { let (x, y) = ((x * pas) as f32, (y * pas) as f32); if pas == 1 { (x, y) } else { let (u, v) = tordre(g, x, y); (x + u, y + v) } };
            let terre: Vec<bool> = grille(a, b, |x, y| { let (x, y) = ou(x, y); forme(g, t, x, y) > niveau });
            let monte: Vec<f32> = grille(a, b, |x, y| { let (x, y) = ou(x, y); pousse(x, y) });
            let mut n: Vec<f32> = if z.is_empty() { grille(a, b, |x, y| 30.0 + 20.0 * bruit(g ^ 0x31, x as f32 / 3.0, y as f32 / 3.0)) } else {
                let k = pas as f32;
                grille(a, b, |x, y| {
                    let (mut u, mut w) = (x as f32, y as f32);
                    if pas == 1 { let (p, q) = tordre(g, u, w); let (p, q) = tordre(g, u - p, w - q); u -= p; w -= q; }
                    let v = entre(pl, ph, &z, u / 2.0, w / 2.0);
                    (v + (4.0 + v * 0.05) * bruit(g ^ (0x40 + pas as u64), x as f32 * k / 2.3 / k, y as f32 * k / 2.3 / k)).max(0.5)
                })
            };
            for i in 0..a * b { if !terre[i] { n[i] = 0.0; } }
            // La grille est tordue : pour la montrer, on cherche où tombe chaque point de l'image.
            let mire: Vec<(f32, f32)> = if voir.is_none() { vec![] } else { grille(vl, vh, |x, y| {
                let (mut u, mut w) = (((x * l) as f32 + 0.5) / vl as f32, ((y * h) as f32 + 0.5) / vh as f32);
                if pas > 1 { let (p, q) = tordre(g, u, w); let (p, q) = tordre(g, u - p, w - q); u -= p; w -= q; }
                (u / pas as f32, w / pas as f32)
            }) };
            let dessus: Vec<f32> = if voir.is_none() { vec![] } else { terre.iter().map(|&t| t as u8 as f32).collect() };
            user(a, b, pas as f32, &mut n, &terre, &monte, tours, |tour, z| if let Some(voir) = voir.as_mut().filter(|_| tour % MONTRER == 0) {
                let z = grille(vl, vh, |x, y| { let (u, w) = mire[y * vl + x]; let k = entre(a, b, &dessus, u, w); if k > 0.5 { entre(a, b, z, u, w).max(1.0) } else { (k - 0.5) * 240.0 } });
                voir(Ebauche { part: (faits + tour) as f32 / ETAPES.iter().map(|e| e.1).sum::<usize>() as f32, l: vl, h: vh, z });
            });
            faits += tours;
            for i in 0..a * b { if !terre[i] { n[i] = 0.0; } }
            (z, pl, ph) = (n, a, b);
        }
        let terre: Vec<bool> = grille(l, h, |x, y| forme(g, t, x as f32, y as f32) > niveau);
        // En plaine, la terre comble les petits vallons ; en montagne, elle ne tient pas.
        for _ in 0..3 {
            let v = std::mem::take(&mut z);
            z = grille(l, h, |x, y| { let i = y * l + x; if !terre[i] { return 0.0; } let (mut s, mut q) = (v[i] * 2.0, 2.0); for (j, d) in autour(l, h, i) { s += v[j] / d; q += 1.0 / d; } let k = (1.0 - v[i] / 900.0).clamp(0.08, 0.9); (v[i] * (1.0 - k) + s / q * k).max(0.6) });
        }
        fonds(l, h, g, &mut z, &terre);
        let volcans = volcans(g, t, &plaques, l, h, &mut z, &terre, large);
        let failles = failles(&plaques, g, l, h);
        Relief { l, h, z, volcans, failles }
    }

    pub fn a(&self, x: usize, y: usize) -> f32 { self.z[y * self.l + x] }
}

/// Le fond de la mer descend en s'éloignant des côtes.
fn fonds(l: usize, h: usize, g: u64, z: &mut [f32], terre: &[bool]) {
    let mut d: Vec<f32> = terre.iter().map(|&t| if t { 0.0 } else { 1e6 }).collect();
    for i in 0..l * h {
        let (x, y) = (i % l, i / l);
        if x > 0 { d[i] = d[i].min(d[i - 1] + 1.0); }
        if y > 0 {
            d[i] = d[i].min(d[i - l] + 1.0);
            if x > 0 { d[i] = d[i].min(d[i - l - 1] + 1.4); }
            if x + 1 < l { d[i] = d[i].min(d[i - l + 1] + 1.4); }
        }
    }
    for i in (0..l * h).rev() {
        let (x, y) = (i % l, i / l);
        if x + 1 < l { d[i] = d[i].min(d[i + 1] + 1.0); }
        if y + 1 < h {
            d[i] = d[i].min(d[i + l] + 1.0);
            if x > 0 { d[i] = d[i].min(d[i + l - 1] + 1.4); }
            if x + 1 < l { d[i] = d[i].min(d[i + l + 1] + 1.4); }
        }
    }
    let n = grille(l, h, |x, y| etages(g ^ 0x51, x as f32 / 60.0, y as f32 / 60.0, 4));
    for i in 0..l * h { if !terre[i] { let k = d[i] * (1.0 + 0.6 * n[i]); z[i] = -(6.0 + k * 3.5 + (k - 45.0).max(0.0) * 34.0).min(4200.0); } }
}

fn plaques(g: u64, t: Taille, l: f32, h: f32) -> Vec<Plaque> {
    let n = match t { Taille::Royaume => 5, Taille::Continent => 9, _ => 20 };
    let cle = Cle::new(g, "plaques", 0);
    let mut v: Vec<Plaque> = vec![];
    let mut k = 0;
    while v.len() < n {
        let mut d = cle.pour(k as u64);
        k += 1;
        let (x, y) = (d.f() * l, d.f() * h);
        if k < 400 && v.iter().any(|p| (p.x - x) * (p.x - x) + (p.y - y) * (p.y - y) < l * h / n as f32 * 0.45) { continue; }
        let (vx, vy) = (d.f() * 2.0 - 1.0, d.f() * 2.0 - 1.0);
        let s = (vx * vx + vy * vy).sqrt().max(0.2);
        v.push(Plaque { x, y, vx: vx / s, vy: vy / s });
    }
    v
}

struct Contact { loin: f32, serre: f32, a: usize, b: usize }
/// La limite de plaques la plus proche : à combien de kilomètres, et si les deux côtés se rapprochent.
fn contact(v: &[Plaque], g: u64, x: f32, y: f32) -> Contact {
    let (x, y) = (x + 70.0 * etages(g ^ 0x61, x / 240.0, y / 240.0, 3), y + 70.0 * etages(g ^ 0x62, x / 240.0, y / 240.0, 3));
    let d = |p: &Plaque| (p.x - x) * (p.x - x) + (p.y - y) * (p.y - y);
    let (mut a, mut b) = (0, 1);
    if d(&v[1]) < d(&v[0]) { (a, b) = (1, 0); }
    for k in 2..v.len() { let q = d(&v[k]); if q < d(&v[a]) { b = a; a = k; } else if q < d(&v[b]) { b = k; } }
    let (dx, dy) = (v[b].x - v[a].x, v[b].y - v[a].y);
    let s = (dx * dx + dy * dy).sqrt().max(1.0);
    Contact { loin: (d(&v[b]) - d(&v[a])) / (2.0 * s), serre: ((v[a].vx - v[b].vx) * dx + (v[a].vy - v[b].vy) * dy) / s, a, b }
}

/// Les volcans poussent là où une plaque plonge sous l'autre, un peu en arrière de la limite. Chacun est un cône, avec son cratère.
fn volcans(g: u64, t: Taille, v: &[Plaque], l: usize, h: usize, z: &mut [f32], terre: &[bool], large: f32) -> Vec<Volcan> {
    let n = match t { Taille::Royaume => 3, Taille::Continent => 11, _ => 30 };
    let (cle, mut o): (Cle, Vec<Volcan>) = (Cle::new(g, "volcans", 0), vec![]);
    for k in 0..6000u64 {
        if o.len() == n { break; }
        let mut d = cle.pour(k);
        let (x, y) = (d.n(l as u32) as usize, d.n(h as u32) as usize);
        if x < 20 || y < 20 || x + 20 > l || y + 20 > h || !terre[y * l + x] { continue; }
        let c = contact(v, g, x as f32, y as f32);
        // De temps en temps, un volcan seul, loin de tout.
        let arc = c.serre > 0.35 && c.loin > large * 0.25 && c.loin < large * 0.95;
        if !(arc || k > 3000 || d.sur(1, 60)) || o.iter().any(|w| (w.x as i32 - x as i32).abs() + (w.y as i32 - y as i32).abs() < (l / 26) as i32) { continue; }
        let (rayon, haut) = (d.entre(9, 15), d.entre(1100, 2300));
        let socle = z[y * l + x];
        for dy in -rayon..=rayon { for dx in -rayon..=rayon {
            let i = (y as i32 + dy) as usize * l + (x as i32 + dx) as usize;
            if !terre[i] { continue; }
            let r = ((dx * dx + dy * dy) as f32).sqrt() / rayon as f32;
            if r >= 1.0 { continue; }
            let c = (1.0 - r) * (1.0 - r) * haut as f32 * (1.0 + 0.12 * bruit(g ^ k, dx as f32 / 2.5, dy as f32 / 2.5));
            z[i] = z[i].max(z[i] * 0.4 + socle * 0.6 + c) - if r < 0.09 { haut as f32 * 0.13 } else { 0.0 };
        } }
        o.push(Volcan { x: x as u16, y: y as u16, haut: socle as i32 + haut });
    }
    o
}

fn failles(v: &[Plaque], g: u64, l: usize, h: usize) -> Vec<Faille> {
    let mut bords: std::collections::BTreeMap<(usize, usize, usize), Vec<(u16, u16)>> = Default::default();
    for y in (0..h).step_by(4) { for x in (0..l).step_by(4) {
        let c = contact(v, g, x as f32, y as f32);
        if c.loin < 4.0 { bords.entry((c.a.min(c.b), c.a.max(c.b), x / 110 * 1000 + y / 110)).or_default().push((x as u16, y as u16)); }
    } }
    bords.into_iter().filter(|b| b.1.len() > 5).map(|((a, b, _), points)| {
        let (p, q) = (&v[a], &v[b]);
        Faille { points, vitesse: ((p.vx - q.vx) * (p.vx - q.vx) + (p.vy - q.vy) * (p.vy - q.vy)).sqrt() }
    }).collect()
}
