//! Les petites vies qui ne comptent pour rien : papillons, moineaux, vols de passage, feuilles qui tombent, canards. Elles ne dépendent que de l'heure et de leur numéro, et personne n'en tire rien.

use super::{batiments, decor::{lieu, niveau}, glaise::*, saison::Saison, *};
use chronique::bulle::plan::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sorte { Papillon, Feuille, Passage, Perche, Canard, Souris }
/// Combien il y en a au plus de chaque sorte.
const NOMBRES: [(Sorte, usize); 6] = [(Sorte::Papillon, 16), (Sorte::Feuille, 64), (Sorte::Passage, 9), (Sorte::Perche, 14), (Sorte::Canard, 6), (Sorte::Souris, 4)];

/// `ou`, `depuis` et `fois` : d'où elle part, à quelle heure elle s'est envolée, et combien de fois elle a recommencé.
#[derive(Component)]
pub struct Vie { sorte: Sorte, n: usize, ou: Vec3, depuis: f32, fois: i32 }
/// L'ombre d'un oiseau qui passe.
#[derive(Component)]
pub struct Ombrelle(usize);

/// Où se tiennent les petites vies de cet endroit.
#[derive(Resource, Default)]
pub struct Coins { arbres: Vec<(Vec3, bool)>, perchoirs: Vec<(Vec3, usize)>, mares: Vec<Vec3>, clocher: Option<Vec3>, saison: Option<Saison> }

/// Leurs dessins, image par image.
#[derive(Resource)]
pub struct Nuee { papillons: Vec<[Handle<Mesh>; 2]>, feuilles: Vec<[Handle<Mesh>; 2]>, petales: [Handle<Mesh>; 2], oiseaux: [[Handle<Mesh>; 3]; 3], poses: [[Handle<Mesh>; 3]; 3], canards: [[Handle<Mesh>; 3]; 2], souris: [Handle<Mesh>; 2] }

fn encre(c: char) -> Teinte {
    match c {
        'n' => rvb(0x1e1d26), 'g' => rvb(0x3b3941), 'b' => rvb(0x54382d), 'm' => rvb(0x7b5743), 'c' => rvb(0xa37d60), 'k' => rvb(0xcbaf8c), 'w' => rvb(0xf9efdb), 'v' => rvb(0x5a7763), 'V' => rvb(0x23433a),
        'j' => rvb(0xdd8d26), 'l' => rvb(0x4e638b), 'L' => rvb(0x202446), 'r' => rvb(0xa63c03), 'o' => rvb(0xaabdce), 'p' => rvb(0x462c4f), _ => rvb(0x888182),
    }
}

pub fn eclore(mut c: Commands, mut mailles: ResMut<Assets<Mesh>>, a: Res<Atelier>) {
    let mut faire = |lignes: &[&str], ton: &dyn Fn(char) -> Teinte| { let mut g = Glaise::default(); g.motif(Vec3::ZERO, lignes, ton); mailles.add(g.maille()) };
    let ailes = [rvb(0xf9efdb), rvb(0xe6d497), rvb(0xdd8d26), rvb(0x8ca4be)];
    let mut papillons: Vec<_> = ailes.iter().enumerate().map(|(k, t)| {
        let ton = |c: char| match c { 'x' => *t, 'X' => glaise::eclairer(*t, 0.72), _ => rvb(0x432b24) };
        if k % 2 == 0 { [faire(&["xx.xx", "Xxoxx", ".XoX."], &ton), faire(&[".x.x.", ".XoX.", "..o.."], &ton)] } else { [faire(&["x.x", "XoX"], &ton), faire(&[".x.", ".o."], &ton)] }
    }).collect();
    // Au bord de l'eau, une libellule.
    let libellule = |c: char| if c == 'x' { rvb(0xc8d7e1) } else { rvb(0x437f86) };
    papillons.push([faire(&["..xx.", "ooooo", ".xx.."], &libellule), faire(&[".xx..", "ooooo", "..xx."], &libellule)]);
    let feuilles = [0xdd8d26, 0xce7006, 0xe8aa4d, 0xa63c03].map(|h| { let ton = |_: char| rvb(h); [faire(&["xx"], &ton), faire(&["x", "x"], &ton)] }).to_vec();
    let petales = { let ton = |_: char| rvb(0xf1dabb); [faire(&["x"], &ton), faire(&["xx"], &ton)] };
    // Vus de haut, les ailes ouvertes, à demi, puis serrées : des oies au long cou, des corbeaux aux ailes en doigts, des hirondelles à la queue fourchue.
    let vol: [[&[&str]; 3]; 3] = [
        [&["...gg.........", "...ggg........", "....ggg.......", "....gggk......", ".w..gggkk.....", "gwwggggkkkggnj", ".w..gggkk.....", "....gggk......", "....ggg.......", "...ggg........", "...gg........."],
         &["..............", "...gg.........", "...gggg.......", "....gggk......", ".w..gggkk.....", "gwwggggkkkggnj", ".w..gggkk.....", "....gggk......", "...gggg.......", "...gg.........", ".............."],
         &["..............", "..............", "..ggg.........", "...ggggk......", ".w..gggkk.....", "gwwggggkkkggnj", ".w..gggkk.....", "...ggggk......", "..ggg.........", "..............", ".............."]],
        [&["..n.n......", "..nnnn.....", "...nnnn....", "...nnnng...", "nn..nnnn...", "nnnnnnnnnng", "nn..nnnn...", "...nnnng...", "...nnnn....", "..nnnn.....", "..n.n......"],
         &["...........", "..n.nn.....", "...nnnn....", "...nnnng...", "nn..nnnn...", "nnnnnnnnnng", "nn..nnnn...", "...nnnng...", "...nnnn....", "..n.nn.....", "..........."],
         &["...........", "...........", ".n.nn......", "..nnnnng...", "nn..nnnn...", "nnnnnnnnnng", "nn..nnnn...", "..nnnnng...", ".n.nn......", "...........", "..........."]],
        [&["...L......", "...LL.....", "....Ll....", "LL..Lllw..", "..LLLllllr", "LL..Lllw..", "....Ll....", "...LL.....", "...L......"],
         &["..........", "..LL......", "...LLl....", "LL..Lllw..", "..LLLllllr", "LL..Lllw..", "...LLl....", "..LL......", ".........."],
         &["..........", "..........", ".LLLl.....", "LL.LLllw..", "..LLLllllr", "LL.LLllw..", ".LLLl.....", "..........", ".........."]],
    ];
    let oiseaux = vol.map(|o| o.map(|i| faire(i, &encre)));
    // Posés, la tête en bas, puis en l'air : un moineau, un pigeon, un corbeau.
    let poses = [
        [faire(&["..m.", "bmcj", ".n.."], &encre), faire(&["....", "bmm.", ".ncj"], &encre), faire(&[".mm..", "..mm.", "bmmmc", "..mm.", ".mm.."], &encre)],
        [faire(&["...l.", ".llvj", "gloo.", "..j.."], &encre), faire(&[".....", ".ll..", "gloo.", "..jvj"], &encre), faire(&["..ol...", "...ol..", "g.llll.", "gllllvj", "g.llll.", "...ol..", "..ol..."], &encre)],
        [faire(&["...nn.", ".nnnnj", "ngnn..", "..g..."], &encre), faire(&["......", ".nnn..", "ngnnn.", "..g.nj"], &encre), oiseaux[1][1].clone()],
    ];
    let canards = [[["....VV.", "....Vvj", "gooww..", ".ooom.."], ["....VV.", "....Vvj", "ooooww.", "goomm.."], [".......", "..oVV..", "gooooj.", ".ooom.."]],
        [["....bb.", "....bcj", "bmcmc..", ".mcmm.."], ["....bb.", "....bcj", "cmcmcm.", "bmcmm.."], [".......", "..mbb..", "bmcmmj.", ".mcmm.."]]].map(|o| o.map(|i| faire(&i, &encre)));
    let souris = [faire(&["p...p", "pp.pp", "..p.."], &encre), faire(&[".ppp.", "p.p.p"], &encre)];
    for (sorte, n) in NOMBRES.iter().flat_map(|&(s, n)| (0..n).map(move |k| (s, k))) {
        c.spawn((Vie { sorte, n, ou: Vec3::ZERO, depuis: -1.0, fois: i32::MIN }, Mesh3d(souris[0].clone()), MeshMaterial3d(a.air.clone()), NotShadowCaster, NoFrustumCulling, Transform::default(), Visibility::Hidden));
        if sorte == Sorte::Passage {
            let mut g = Glaise::default();
            g.nappe(Vec3::ZERO, (9, 6), |i, j| (((i - 4) as f32 / 4.6).powi(2) + ((j as f32 - 2.5) / 1.6).powi(2) < 1.0 || (3..6).contains(&i)).then_some(rvb(0xa6aebc)));
            c.spawn((Ombrelle(n), Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.ombre.clone()), NotShadowCaster, NoFrustumCulling, Transform::default(), Visibility::Hidden));
        }
    }
    c.insert_resource(Nuee { papillons, feuilles, petales, oiseaux, poses, canards, souris });
}

/// Un nouvel endroit : où sont les arbres qui perdent leurs feuilles, les faîtes, les mares.
pub fn reperer(plan: &Plan, saison: Saison, desert: bool, nus: impl Fn(i32, i32) -> bool) -> Coins {
    let cases = || (0..COTE * COTE).map(|k| (k % COTE, k / COTE));
    let arbres = cases().filter(|&(x, y)| plan.sol((x, y)) == Sol::Arbre && !nus(x, y)).map(|(x, y)| (lieu(x as f32 + 0.5, y as f32 + 0.5), sort(x, y, 81) > 0.45)).collect();
    let mut perchoirs: Vec<(Vec3, usize)> = vec![];
    // Sur la place, des pigeons ; sur un faîte sur deux, deux moineaux ; dans les champs, des corbeaux quand il y a du grain par terre.
    if !desert { for k in 0..9 { let a = k as f32 * 2.4; let r = 3.4 + 2.6 * sort(k, 0, 82); let (x, y) = (CENTRE.0 as f32 + 0.5 + a.sin() * r, CENTRE.1 as f32 + 0.5 + a.cos() * r); if plan.sol((x as i32, y as i32)) == Sol::Place { perchoirs.push((lieu(x, y), 1)); } } }
    for (n, b) in plan.batiments.iter().enumerate().filter(|(_, b)| !desert && b.piece.is_some() && !matches!(b.usage, Usage::Ruine | Usage::Mine)) {
        if sort(n as i32, b.zone.x, 83) < 0.5 { continue; }
        let (m, long) = batiments::faite(b);
        for k in 0..2 { perchoirs.push((m + long * (0.9 + 0.32 * k as f32 + 0.5 * sort(n as i32, k, 84)), 0)); }
    }
    if matches!(saison.mois, 2 | 3 | 8 | 9 | 10) || desert {
        for (n, z) in plan.champs.iter().enumerate() { for k in 0..4 { let s = |i: i32| sort(n as i32 * 7 + k, i, 85); let (x, y) = (z.x as f32 + 1.0 + s(0) * (z.l - 2) as f32, z.y as f32 + 1.0 + s(1) * (z.h - 2) as f32); perchoirs.push((lieu(x, y), 2)); } }
    }
    let large = |x: i32, y: i32| (-2..=2).all(|j| (-2..=2).all(|i| plan.sol((x + i, y + j)) == Sol::Eau));
    let bas = Vec3::Y * niveau(plan);
    let mut mares: Vec<Vec3> = vec![];
    for (x, y) in cases().filter(|&(x, y)| large(x, y)) { let v = lieu(x as f32 + 0.5, y as f32 + 0.5) + bas; if mares.iter().all(|m| m.distance(v) > 13.0 + 6.0 * sort(x, y, 86)) { mares.push(v); } }
    let clocher = plan.batiments.iter().find(|b| b.usage == Usage::Chapelle).or(plan.batiments.iter().find(|b| b.usage == Usage::Ruine)).map(|b| lieu(b.zone.x as f32 + b.zone.l as f32 / 2.0, b.zone.y as f32 + b.zone.h as f32 / 2.0));
    Coins { arbres, perchoirs, mares, clocher, saison: Some(saison) }
}

/// Le temps d'un vol, de l'un à l'autre.
const PASSAGE: f32 = 34.0;

pub fn vivre(p: Res<Partie>, temps: Res<Time>, coins: Res<Coins>, nuee: Res<Nuee>, cam: Single<&Transform, (With<Vue>, Without<Vie>, Without<Ombrelle>)>, astre: Single<&Transform, (With<Astre>, Without<Vie>, Without<Ombrelle>)>, gens: Query<&Transform,
    (With<Silhouette>, Without<Vie>, Without<Ombrelle>)>,
    mut vies: Query<(&mut Vie, &mut Transform, &mut Visibility, &mut Mesh3d), Without<Ombrelle>>, mut ombres: Query<(&Ombrelle, &mut Transform, &mut Visibility), Without<Vie>>) {
    let Some(saison) = coins.saison else { return };
    let t = (temps.elapsed_secs() * 12.0).floor() / 12.0;
    let (h, _) = heure(&p);
    let ciel = p.b.ciel();
    let (jour, sec) = ((6.5..19.8).contains(&h), !matches!(ciel, Ciel::Pluie | Ciel::Tempete));
    let c = Vec2::new(cam.translation.x, -cam.translation.y) / METRE;
    let pres = |v: Vec3| (v.x - c.x).abs() < 25.0 && (v.z - c.y).abs() < 28.0;
    let sol = |x: f32, z: f32| p.b.plan.sol((x.floor() as i32 + COTE / 2, z.floor() as i32 + COTE / 2));
    let chute = match saison.mois { 3 | 4 if !saison.neige => 0.55, _ => saison.feuilles_mortes() };
    let vent = match ciel { Ciel::Tempete => 3.0, Ciel::Pluie => 1.7, _ => 0.8 };
    let mut vol = [None; 9];
    for (mut v, mut tr, mut vu, mut dessin) in &mut vies {
        let n = v.n;
        let k = |i: i32| cycle(n, 30 + i);
        let onde = |vite: f32, i: i32| (t * vite + k(i) * 9.0).sin();
        // Où elle est, quel dessin, et si elle regarde à gauche.
        let ici: Option<(Vec3, &Handle<Mesh>, bool)> = match v.sorte {
            Sorte::Papillon => {
                let pan = Vec2::new(46.0, 50.0);
                let o = Vec2::new(k(0), k(1)) * pan + Vec2::new(t * 0.5 * (k(2) - 0.5) + 1.3 * onde(0.7, 3) + 0.35 * onde(3.1, 4), 1.1 * onde(0.55, 5) + 0.30 * onde(2.7, 6));
                let o = c + (o - c).rem_euclid(pan) - pan / 2.0;
                let mouille = (0..9).any(|i| sol(o.x + (i % 3 - 1) as f32 * 1.6, o.y + (i / 3 - 1) as f32 * 1.6) == Sol::Eau);
                let vole = matches!(saison.mois, 3..=8) && (8.0..18.8).contains(&h) && ciel == Ciel::Clair && !saison.neige && matches!(sol(o.x, o.y), Sol::Herbe | Sol::Champ | Sol::Eau);
                // Il se pose un moment, et referme les ailes.
                let pose = onde(0.31, 7) > 0.72 && !mouille;
                let aile = if pose { (t * 0.9 + k(8)) as i32 % 2 } else { (t * 11.0 + k(8) * 7.0) as i32 % 2 };
                vole.then(|| (Vec3::new(o.x, if pose { 0.24 } else { 0.70 + 0.32 * onde(1.3, 9) + 0.12 * onde(6.0, 10) }, o.y), &nuee.papillons[if mouille { 4 } else { n % 4 }][aile as usize], false))
            }
            Sorte::Feuille => {
                let x = t / (5.0 + 3.0 * k(0)) + k(1);
                let (fois, vie) = (x.floor() as i32, x.fract());
                if fois != v.fois {
                    // Elle se détache d'un arbre qu'on voit.
                    let s = |i: i32| sort(n as i32, fois, 90 + i);
                    let l = coins.arbres.len();
                    let arbre = (0..90.min(l)).map(|j| coins.arbres[((s(0) * l as f32) as usize + j * 37) % l]).find(|a| pres(a.0) && (a.1 || saison.mois > 6));
                    (v.fois, v.depuis) = (fois, if arbre.is_some() { 0.0 } else { -1.0 });
                    if let Some(a) = arbre { v.ou = a.0 + Vec3::new((s(1) - 0.5) * 2.6, 2.4 + 1.6 * s(2), 0.2 + 1.2 * s(3)); }
                }
                let (f, bas) = ((vie / 0.74).min(1.0), vie > 0.74);
                let pas = Vec3::new(vent * f * (1.0 + f) + 0.40 * (f * 13.0 + k(2) * 6.0).sin(), 0.05 + (v.ou.y - 0.05) * (1.0 - f), 0.22 * (f * 9.0 + k(3) * 6.0).sin());
                let dessins = if saison.mois < 6 { &nuee.petales } else { &nuee.feuilles[n % 4] };
                ((n as f32) < 64.0 * chute && v.depuis >= 0.0).then(|| (Vec3::new(v.ou.x, 0.0, v.ou.z) + pas, &dessins[if bas { 0 } else { (t * 4.0 + n as f32) as usize % 2 }], false))
            }
            Sorte::Passage => {
                let x = t / PASSAGE + 0.62;
                let fois = x.floor() as i32;
                let s = |i: i32| sort(fois, i, 97);
                // Le vol part du bord de ce qu'on voit, et traverse.
                if fois != v.fois { v.fois = fois; v.ou = Vec3::new(c.x, 0.0, c.y); }
                let (sorte, vite) = match saison.mois { 4..=7 => (2, 10.0), 9 | 10 | 2 => (0, 7.0), _ => (1, 6.0) };
                let gauche = s(0) < 0.5;
                let angle = (s(1) - 0.5) * 0.9;
                let sens = Vec2::new(if gauche { -angle.cos() } else { angle.cos() }, angle.sin());
                let loin = x.fract() * PASSAGE * vite - 36.0;
                let rang = n.div_ceil(2) as f32 * if n % 2 == 0 { 1.0 } else { -1.0 };
                // Les oies vont en triangle, les corbeaux en désordre, les hirondelles en se poursuivant.
                let (recul, cote) = match sorte { 0 => (rang.abs() * 1.35, rang * 1.05), 1 => (rang.abs() * 1.8 + 2.2 * k(11), rang * 1.7 + 1.5 * onde(0.5, 12)), _ => (rang.abs() * 2.0 + 1.5 * onde(1.1, 13), rang * 1.3 + 2.0 * onde(1.7, 14)) };
                let o = Vec2::new(v.ou.x, v.ou.z) + sens * (loin - recul) + sens.perp() * cote;
                let haut = if sorte == 2 { 7.0 } else { 12.0 } + 0.4 * onde(1.5, 15);
                let la = Vec3::new(o.x, haut, o.y + haut * HAUT / SOL * 0.8);
                let combien = if sorte == 0 { 6 + (s(2) * 3.9) as usize } else { 4 + (s(2) * 4.9) as usize };
                // Elles battent des ailes, puis planent.
                let aile = if onde(0.8, 16) > if sorte == 0 { 0.95 } else { 0.35 } { 1 } else { [0, 1, 2, 1][(t * 8.0 + k(17) * 4.0) as usize % 4] };
                let passe = jour && sec && ciel != Ciel::Brouillard && n < combien && loin < 80.0;
                if passe { vol[n] = Some(la); }
                passe.then_some((la, &nuee.oiseaux[sorte][aile], gauche))
            }
            Sorte::Perche => {
                // Chacun a son coin parmi ceux qu'on voit, et n'en change pas tant qu'on le voit.
                let l = coins.perchoirs.len();
                if v.fois < 0 || !pres(v.ou) {
                    let libre = (0..l).map(|j| (n * 5 + j * 11) % l.max(1)).find(|&j| pres(coins.perchoirs[j].0) && j % NOMBRES[3].1 == n);
                    (v.fois, v.depuis) = (libre.map_or(-1, |j| j as i32), -1.0);
                    if let Some(j) = libre { v.ou = coins.perchoirs[j].0; }
                }
                let Some(&(base, qui)) = coins.perchoirs.get(v.fois.max(0) as usize).filter(|_| v.fois >= 0 && jour && sec) else { vu.set_if_neq(Visibility::Hidden); continue };
                let dessins = &nuee.poses[qui];
                let peur = base.y < 1.0 && gens.iter().any(|g| (g.translation.truncate() / METRE * Vec2::new(1.0, -1.0)).distance(Vec2::new(base.x, base.z)) < [2.3, 2.0, 4.0][qui]);
                if v.depuis < 0.0 && peur { v.depuis = t; }
                let s = t - v.depuis;
                let gauche = k(18) < 0.5;
                let bat = if qui == 2 { &nuee.oiseaux[1][(t * 9.0) as usize % 3] } else { &dessins[2] };
                let essor = |u: f32| base + Vec3::new(if gauche { -u } else { u } * 7.0, u * 5.5, -u * 2.5);
                let absence = 13.0 + 9.0 * k(20);
                if v.depuis < 0.0 {
                    // Il sautille, il picore.
                    let pas = (t * 0.7 + k(21) * 5.0).floor() as i32;
                    let saut = if base.y < 1.0 { Vec3::new(sort(n as i32, pas, 98) - 0.5, 0.0, sort(n as i32, pas, 99) - 0.5) * 0.9 } else { Vec3::ZERO };
                    Some((base + saut, &dessins[(sort(n as i32, (t * 2.5) as i32, 100) > 0.62 && base.y < 1.0) as usize], sort(n as i32, pas / 2, 101) < 0.5))
                } else if s < 1.8 { Some((essor(s / 1.8), bat, gauche)) }
                else if s < absence { None }
                else if peur && s > absence { v.depuis = t - 1.8; None }
                else if s < absence + 1.8 { Some((essor(1.0 - (s - absence) / 1.8), bat, !gauche)) }
                else { v.depuis = -1.0; None }
            }
            Sorte::Canard => {
                // Elle le suit, à une longueur.
                let paire = n / 2;
                let q = |i: i32| cycle(paire, 60 + i);
                let mare = coins.mares.iter().filter(|m| pres(**m)).nth(paire);
                let nuit = !(5.5..20.5).contains(&h);
                let tard = if nuit { q(0) * 40.0 } else { t - 3.2 * (n % 2) as f32 };
                let au = |t: f32| Vec2::new(1.6 * (t * 0.16 + q(1) * 6.0).sin() + 0.4 * (t * 0.41 + q(2) * 6.0).sin(), 0.9 * (t * 0.12 + q(3) * 6.0).cos());
                let (o, avant) = (au(tard), au(tard - 0.4));
                mare.map(|m| (*m + Vec3::new(o.x + if nuit { 0.6 * (n % 2) as f32 } else { 0.0 }, 0.01, o.y), &nuee.canards[n % 2][if nuit { 2 } else { (t * 1.6 + k(22)) as usize % 2 }], o.x < avant.x))
            }
            Sorte::Souris => {
                let vole = ((20.2..23.0).contains(&h) || (3.8..5.4).contains(&h)) && matches!(saison.mois, 3..=9) && ciel == Ciel::Clair;
                coins.clocher.filter(|v| vole && pres(*v)).map(|m| (m + Vec3::new(5.0 * onde(1.1, 23) + 1.4 * onde(3.7, 24), 6.5 + 1.2 * onde(1.9, 25), 5.0 + 3.0 * onde(0.9, 26) + 0.9 * onde(3.1, 27)), &nuee.souris[(t * 9.0 + k(28) * 3.0) as usize % 2], false))
            }
        };
        let Some((ou, d, gauche)) = ici else { vu.set_if_neq(Visibility::Hidden); continue };
        vu.set_if_neq(Visibility::Inherited);
        *tr = Transform::from_translation(ou).with_scale(Vec3::new(if gauche { -1.0 } else { 1.0 }, 1.0, 1.0));
        if dessin.0 != *d { dessin.0 = d.clone(); }
    }
    // Leur ombre court dans l'herbe, là où le soleil la pousse.
    let vers = astre.translation;
    for (o, mut tr, mut vu) in &mut ombres {
        let la = vol[o.0].filter(|_| ciel == Ciel::Clair && vers.y > 0.35);
        vu.set_if_neq(if la.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(v) = la { let v = v - vers * (v.y / vers.y); tr.translation = Vec3::new(v.x, 0.05, v.z); }
    }
}
