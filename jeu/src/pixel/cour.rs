//! La vie d'une cour, en volume : ce que `basse_cour.rs` pose, modelé. Les légumes, le linge et la palissade sont dessinés au pixel.

use super::{batiments::{banc, buches, jute, sac, tonneaux}, decor::lieu, flore::{foin, jupe, touffe}, glaise::{avec, eclairer, rvb, sort, Glaise, Peau, Teinte, PX, PY, PZ}, passages::{caisse, corde, roue}, saison::Saison, terre::bruit, *};
use basse_cour::{objets, Quoi};
use chronique::bulle::plan::Plan;
use std::f32::consts::{FRAC_PI_2, TAU};

const BOIS: Teinte = rvb(0x54382d);
const CLAIR: Teinte = rvb(0x8d6850);
const PAILLE: Teinte = rvb(0xc2a45f);

/// Ce qui pousse dans un rang, vu de face, et ses tons, du cœur à l'ombre.
type Legume = (&'static [&'static str], [u32; 4]);
const SEMIS: Legume = (&["a.a", ".c."], [0x95a459, 0x7f924c, 0x56713b, 0x345431]);
const SALADE: Legume = (&[".aab..", "abbaab", "bcaabc", ".cddc."], [0xc9cd89, 0x95a459, 0x6a8143, 0x345431]);
const FANES: Legume = (&["b..a.b", ".b.ab.", "c.bb.c", ".cbbc.", "..cd.."], [0x95a459, 0x6a8143, 0x446235, 0x26462c]);
const POIREAU: Legume = (&["b...a", "cb.ab", ".cab.", "..a..", "..c..", "..a..", "..a.."], [0xe2e2a9, 0x758e77, 0x446352, 0x23433a]);
const CHOU: Legume = (&["..cbbc..", ".cbaabb.", "cbaabbac", "cabccabc", "dcbaabcd", ".ddccdd."], [0x95a891, 0x758e77, 0x446352, 0x23433a]);
const ROUGE: Legume = (&["..cbbc..", ".cbaabb.", "cbaabbac", "dcabbacd", ".ddccdd."], [0xc28ca6, 0x83537c, 0x633d66, 0x23433a]);
const COURGE: Legume = (&[".cc....bb.", "cbbcc.babc", "bccbbcabbc", ".cc.cc.dd."], [0xe6d497, 0xd5bb75, 0x56713b, 0x86612c]);
/// Ce qui reste d'un rang qu'on a coupé.
const TROGNON: Legume = (&["b.b", ".d."], [0x95a459, 0x8d8c41, 0x505b28, 0x54382d]);

/// Le potager de ce mois : rien l'hiver que des poireaux, les semis au printemps, puis tout ensemble.
fn rangs(mois: i32) -> &'static [Option<Legume>] {
    match mois {
        2 | 3 => &[Some(SEMIS), None, Some(SEMIS), Some(SEMIS)],
        4 | 5 => &[Some(SALADE), Some(FANES), Some(SEMIS), Some(POIREAU), Some(SALADE)],
        6 | 7 => &[Some(CHOU), Some(FANES), Some(ROUGE), Some(POIREAU), Some(SALADE)],
        8 | 9 => &[Some(CHOU), Some(COURGE), Some(ROUGE), Some(TROGNON), Some(POIREAU)],
        10 => &[Some(CHOU), Some(TROGNON), Some(POIREAU), None],
        _ => &[None, Some(POIREAU), None, Some(TROGNON)],
    }
}

/// Une palissade d'osier tressé : des piquets, et des brins qui passent devant l'un, derrière l'autre. `trou` laisse le passage.
fn claie(g: &mut Glaise, ou: Vec3, l: i32, trou: Option<i32>) {
    g.dessin(ou, (l, 9), |i, j| {
        if trou.is_some_and(|t| (t..t + 11).contains(&i)) { return None; }
        let (piquet, brin) = (i % 6 == 2 || i == l - 1, (i + 3) / 6 + j / 2);
        if piquet && (j < 2 || brin % 2 == 0) { return Some(if j == 0 { CLAIR } else { BOIS }); }
        if j < 2 { return None; }
        Some(eclairer(rvb(if j % 2 == 0 { 0xa37d60 } else { 0x674738 }), if brin % 2 == 0 { 0.82 } else { 1.0 }))
    });
}
fn potager(g: &mut Glaise, l: f32, p: f32, saison: Saison, n: i32) {
    let (large, profond) = ((l / PX) as i32, (p / PZ) as i32);
    // La terre, par sillons de six pixels ; l'herbe en ronge le bord.
    g.nappe(Vec3::new(0.0, 0.03, -p / 2.0), (large, profond), |i, j| {
        let bord = i.min(large - 1 - i).min(j).min(profond - 1 - j);
        (bord > 1 || bruit(i as f32 + n as f32, j as f32, 3.0) > 0.30 + 0.25 * bord as f32).then(|| eclairer(saison.sillon((j % 6) as usize), 0.94 + 0.12 * sort(i / 3 + n, j, 80)))
    });
    let v = rangs(saison.mois);
    let nb = profond / 6;
    for r in 0..nb {
        let z = -p / 2.0 + (r as f32 * 6.0 + 4.0) * PZ;
        // Au fond, les fèves montent à leurs perches.
        if r == 0 && matches!(saison.mois, 3..=9) { perches(g, Vec3::new(0.0, 0.03, z), large - 8, saison, n); continue; }
        let Some((dessin, tons)) = v[(r + n) as usize % v.len()] else { continue };
        let pas = dessin[0].len() as i32 + 1;
        for k in 0..(large - 8) / pas {
            let s = sort(n + k, r, 81);
            if s < 0.10 { continue; }
            let c = tons.map(|t| avec(eclairer(rvb(t), 0.92 + 0.16 * s), 0.97));
            g.motif(Vec3::new(((k as f32 + 0.5) * pas as f32 - (large - 8) as f32 / 2.0).round() * PX, 0.03, z + 0.06 * (s - 0.5)), dessin, |t| c[(t as usize - 'a' as usize).min(3)]);
        }
    }
    // De chaque côté on ne voit que la tranche de la claie ; devant, on a laissé l'entrée.
    claie(g, Vec3::new(0.0, 0.0, -p / 2.0 + 0.02), large, None);
    for x in [-1.0, 1.0] {
        g.boite(Vec3::new(x * (l / 2.0 - 0.05), 0.20, 0.0), Vec3::new(0.07, 0.36, p - 0.1), rvb(0x7b5743));
        for k in 0..5 { g.boite(Vec3::new(x * (l / 2.0 - 0.05), 0.25, (k as f32 / 4.0 - 0.5) * (p - 0.1)), Vec3::new(0.11, 0.50, 0.09), BOIS); }
    }
    claie(g, Vec3::new(0.0, 0.0, p / 2.0), large, Some(large / 2 - 5 + (sort(n, 1, 82) * 16.0) as i32 - 8));
    if n % 3 == 0 && matches!(saison.mois, 2..=9) { epouvantail(g, Vec3::new(l * (0.12 + 0.2 * sort(n, 2, 82)), 0.0, 0.1), n); }
}
/// Des perches croisées, et ce qui y grimpe : des fleurs en été, des gousses ensuite.
fn perches(g: &mut Glaise, ou: Vec3, l: i32, saison: Saison, n: i32) {
    let feuilles = match saison.mois { 3 => 0.0, 4 => 0.45, 5..=7 => 1.0, 8 => 0.85, _ => 0.6 };
    let verts = if saison.mois == 9 { [0xaca456, 0x8d8c41, 0x6d7333] } else { [0x95a459, 0x6a8143, 0x446235] }.map(rvb);
    g.dessin(ou, (l, 21), |i, j| {
        let (x, y) = ((i % 8) as f32 - 3.5, 20 - j);
        // Chaque paire se croise un peu sous la cime.
        let ecart = (y as f32 - 16.0) / 16.0 * 3.6;
        let perche = (x - ecart).abs() < 0.55 || (x + ecart).abs() < 0.55;
        let s = sort(i + n, j, 83);
        let pousse = bruit(i as f32 + n as f32, y as f32, 3.2) * 0.7 + s * 0.3;
        if (y as f32) < 18.0 * feuilles && pousse > 0.42 + 0.10 * (x.abs() - ecart.abs()).abs() {
            return Some(avec(if s > 0.93 { match saison.mois { 5 | 6 => rvb(0xefe6d0), 7 | 8 => rvb(0xc9cd89), _ => verts[0] } } else { verts[if pousse > 0.70 { 0 } else if pousse > 0.55 { 1 } else { 2 }] }, 0.97));
        }
        if j == 4 || perche { Some(if j == 4 || x < 0.0 { CLAIR } else { rvb(0x674738) }) } else { None }
    });
}
/// Deux bâtons, un sac de paille, une vieille cotte. Les moineaux n'y croient plus.
fn epouvantail(g: &mut Glaise, ou: Vec3, n: i32) {
    let habit = [rvb(0x763e31), rvb(0x4e638b), rvb(0x6d7333)][(sort(n, 3, 82) * 2.99) as usize];
    g.motif(ou, &["....ppp....", "...pppppp..", "..PPPPPPPP.", "...tttt....", "...tnnt....", "....tt.....", ".hhhhhhhhh.", "bhhhhhhhhhp", "p.hhhrhhs.b", "..hhhrhhs..", "..hhhhhss..", "..hh.hhss..", "..h...h.s..", ".....b.....", ".....b.....", ".....b.....", ".....b....."],
        |c| match c { 'p' => rvb(0xd5bb75), 'P' => rvb(0x9b763a), 't' => rvb(0xcbaf8c), 'n' => rvb(0x54382d), 'h' => avec(habit, 0.96), 's' => avec(eclairer(habit, 0.70), 0.96), 'r' => avec(rvb(0xaf8d4a), 0.96), _ => BOIS });
}

/// Ce qu'on a mis à sécher : une chemise, un drap, des braies, un tablier.
const CHEMISE: &[&str] = &["..aabaabaa..", ".aaaabaaaaa.", "aaaaaaaaaaab", "aab.aaaa.aab", "aab.aaab.aab", "ab..aaab..ab", "....aaab....", "....aaab....", "...aaaabb...", "...abaabb..."];
const BRAIES: &[&str] = &["aaaaaaab", "aaaaaaab", "aaabaaab", "aab.aaab", "aab.aaab", "aab..aab", "aab..aab", "ab...aab", "ab....ab"];
const TABLIER: &[&str] = &["c.aaaab.c", "ccaaaabcc", ".aaaaaab.", "aaabaaabb", "aaabaaabb", "aaabaaabb", "aabbaabbb", "aabb.abb."];
fn linge(g: &mut Glaise, tour: bool, n: i32) {
    // La corde, qui pend entre ses deux piquets. Droit vers nous, on n'en verrait que la tranche : elle va alors de biais.
    let axe = if tour { Vec3::new(0.70, 0.0, 0.71) } else { Vec3::X };
    let la = |t: f32| axe * t * 1.85 + Vec3::Y * (1.52 + 0.20 * t * t);
    for t in [-1.0, 1.0] { g.fut(axe * t * 1.88, 0.07, 0.05, 1.80, 6, BOIS); g.boite(axe * t * 1.88 + Vec3::Y * 1.74, Vec3::new(0.07, 0.07, 0.30), CLAIR); }
    for k in 0..10 { let (a, b) = (la(k as f32 / 5.0 - 1.0), la((k + 1) as f32 / 5.0 - 1.0)); let d = b - a; g.sous(a, Quat::from_rotation_arc(Vec3::Z, d.normalize()), |g| g.boite(Vec3::Z * d.length() / 2.0, Vec3::new(0.05, 0.05, d.length()), rvb(0xb69472))); }
    let teintures = [0xe2dacb, 0xe2dacb, 0x8f523e, 0xd5bb75, 0x4e638b, 0xcbaf8c].map(rvb);
    for k in 0..4 {
        if tour && k == 3 { break; }
        let (s, ou) = (sort(n, k, 84), la(if tour { -0.62 + 0.62 * k as f32 } else { -0.70 + 0.47 * k as f32 }));
        let c = teintures[(sort(n, k, 85) * 5.99) as usize];
        g.sous(ou, Quat::IDENTITY, |g| {
            // Le vent prend le bas d'abord : un rang de pixels après l'autre.
            let mut pendre = |l: i32, h: i32, f: &dyn Fn(i32, i32) -> Option<Teinte>| g.dessin(Vec3::NEG_Y * h as f32 * PY, (l, h), |i, j| f(i, j).map(|t| avec(t, 0.985 - 0.16 * (j as f32 / 12.0).powf(1.4))));
            let ton = |m: &'static [&'static str]| move |i: i32, j: i32| match m[j as usize].as_bytes().get(i as usize) { Some(b'a') => Some(c), Some(b'b') => Some(eclairer(c, 0.80)), Some(b'c') => Some(eclairer(c, 0.62)), _ => None };
            match (s * 3.99) as i32 {
                0 => pendre(12, 10, &ton(CHEMISE)),
                1 => pendre(8, 9, &ton(BRAIES)),
                2 => pendre(9, 8, &ton(TABLIER)),
                _ => pendre(13, 12, &|i, j| Some(eclairer(c, match (i * 2 + j / 4) % 9 { 0 | 1 => 0.80, 4 => 1.06, _ => 1.0 } * if j == 11 { 0.86 } else { 1.0 }))),
            }
            for x in [-3.0, 3.0] { g.boite(Vec3::new(x * PX, 0.0, 0.03), Vec3::new(PX, 0.14, PX), CLAIR); }
        });
    }
}

/// Une meule : des gerbes tassées, quatre jupes de chaume par-dessus, la perche qui la tient, et des cordes lestées de pierres contre le vent.
fn meule(g: &mut Glaise, n: i32) {
    g.nappe(Vec3::new(0.0, 0.02, -1.45), (50, 28), |i, j| { let (x, y) = ((i as f32 - 25.0) / 25.0, (j as f32 - 14.0) / 14.0); let d = x.hypot(y); (d < 0.80 + 0.35 * (sort(i / 3 + n, j, 87) - 0.4)).then(|| rvb([0x86612c, 0x9b763a, 0xaf8d4a, 0xc2a45f][(sort(i / 2, j + n, 88) * 3.99) as usize])) });
    let c = eclairer(PAILLE, 0.94 + 0.12 * sort(n, 4, 87));
    let (large, haut) = (1.0 + 0.10 * (sort(n, 5, 87) - 0.5), 1.0 + 0.16 * (sort(n, 6, 87) - 0.5));
    // Le ventre, à l'ombre de son toit.
    g.en(Peau::Paille);
    g.fut(Vec3::ZERO, 1.02 * large, 1.18 * large, 1.15 * haut, 14, eclairer(c, 0.66));
    g.en(Peau::Unie);
    let jupes = [((0.98, 1.36), (1.55, 1.10)), ((1.42, 1.20), (1.95, 0.86)), ((1.82, 0.96), (2.30, 0.52)), ((2.16, 0.62), (2.66, 0.06))];
    for (k, (bas, dessus)) in jupes.into_iter().enumerate() { jupe(g, Vec3::ZERO, Vec2::splat(large), (bas.0 * haut, bas.1), (dessus.0 * haut, dessus.1), c, n + 7 * k as i32); }
    g.fut(Vec3::Y * 2.5 * haut, 0.05, 0.04, 0.62, 5, BOIS);
    let corde = rvb(0x54382d);
    for k in 0..6 {
        let a = (k as f32 + 0.5 + 0.3 * (sort(n, k, 93) - 0.5)) / 6.0 * TAU;
        let (dehors, cote) = (Vec3::new(a.sin(), 0.0, a.cos()), Vec3::new(a.cos(), 0.0, -a.sin()) * PX / 2.0);
        let v = |y: f32, r: f32| dehors * (r * large + 0.04) + Vec3::Y * (y * haut + 0.03);
        let fil = [v(2.60, 0.10), v(2.10, 0.68), v(1.76, 1.02), v(1.36, 1.25), v(0.98, 1.39), v(0.70, 1.40)];
        for w in fil.windows(2) { g.quad(w[0] - cote, w[1] - cote, w[1] + cote, w[0] + cote, corde); }
        g.boule(v(0.62, 1.40), Vec3::splat(0.12), rvb(0x8b8791));
    }
    for k in 0..9 { let a = k as f32 / 9.0 * TAU + sort(n, k, 89); let r = 1.16 * large; touffe(g, Vec3::new(a.sin() * r, 0.0, a.cos() * r), 0.20 + 0.14 * sort(n, k, 90), [rvb(0x86612c), rvb(0xaf8d4a), rvb(0xd5bb75)], n + k); }
}

/// Un tas qui s'éloigne de nous : on n'en voit que la dernière pile, et le dessus.
fn bucher(g: &mut Glaise, n: i32) {
    g.en(Peau::BoisCouche);
    for r in 0..4 { for k in 0..9 {
        let s = sort(n + k, r, 83);
        if r < 3 && k < 8 { continue; }
        g.boite(Vec3::new(0.05 * (s - 0.5), 0.10 + 0.185 * r as f32, -0.84 + 0.21 * k as f32), Vec3::new(0.62 + 0.10 * s, 0.17, 0.18), eclairer(rvb(0x7b5743), 0.80 + 0.34 * s));
    } }
    g.boite(Vec3::new(0.0, 0.34, -0.1), Vec3::new(0.60, 0.68, 1.6), rvb(0x432b24));
    g.boite(Vec3::new(0.0, 0.80, -0.30), Vec3::new(0.80, 0.05, 1.30), CLAIR);
    g.en(Peau::Unie);
}

/// Tout ce qui est posé dans le village, en un seul maillage.
pub fn garnir(plan: &Plan, saison: Saison) -> Glaise {
    let mut g = Glaise::default();
    for o in objets(plan) {
        let (n, tour, base) = (o.n as i32, if o.tour { FRAC_PI_2 } else { 0.0 }, lieu(o.ou.x, o.ou.y));
        g.aller(base, Quat::IDENTITY);
        match o.quoi {
            Quoi::Potager => if o.tour { potager(&mut g, 2.8, 3.8, saison, n) } else { potager(&mut g, 3.8, 2.8, saison, n) },
            Quoi::Linge => linge(&mut g, o.tour, n),
            Quoi::Meule => meule(&mut g, n),
            Quoi::Bois if o.tour => bucher(&mut g, n),
            Quoi::Bois => buches(&mut g, Vec3::ZERO, 1.8, n, saison.neige),
            Quoi::Banc => { g.aller(base, Quat::from_rotation_y(tour)); banc(&mut g, Vec3::ZERO, 1.7); }
            Quoi::Tonneaux => {
                g.aller(base, Quat::from_rotation_y(tour));
                tonneaux(&mut g, Vec3::X * -0.55, 2, saison.neige);
                // Un seau, à côté.
                g.fut(Vec3::new(0.62, 0.0, 0.05), 0.14, 0.19, 0.32, 8, CLAIR); g.fut(Vec3::new(0.62, 0.20, 0.05), 0.185, 0.19, 0.05, 8, rvb(0x3b3941)); g.fut(Vec3::new(0.62, 0.30, 0.05), 0.15, 0.15, 0.025, 8, rvb(0x215561));
            }
            Quoi::Charrette => {
                // Dételée, elle pique du nez sur ses brancards, un peu de travers.
                let de_biais = Quat::from_rotation_y(if o.tour { 0.62 - FRAC_PI_2 } else { 0.40 * (sort(n, 7, 86) - 0.5) });
                g.aller(base + de_biais * Vec3::X * -0.35, de_biais);
                for s in [-1.0, 1.0] { g.sous(Vec3::new(-0.10, 0.50, s * 0.70), Quat::from_rotation_y(FRAC_PI_2), |g| roue(g, Vec3::ZERO, 0.50)); }
                g.sous(Vec3::Y * 0.66, Quat::from_rotation_z(-0.20), |g| {
                    caisse(g, 1.75, 1.10, 1.25, n);
                    match n % 4 {
                        0 | 1 => {
                            foin(g, Vec3::new(-0.06, 0.40, 0.0), Vec3::new(1.95, 0.86, 1.36), n);
                            // On y a laissé la fourche.
                            corde(g, Vec3::new(-0.35, 0.95, 0.10), Vec3::new(-0.95, 1.95, 0.28), 0.07, CLAIR);
                        }
                        2 => for (k, (x, z)) in [(-0.56, -0.24), (0.02, -0.26), (0.58, -0.22), (-0.30, 0.20), (0.28, 0.22)].into_iter().enumerate() { let k = k as i32; sac(g, Vec3::new(x, 0.05, z), jute(n + k), k == 3); },
                        _ => { g.en(Peau::BoisCouche); for k in 0..6 { let s = sort(n, k, 86); g.boite(Vec3::new(0.06 * s, 0.14 + 0.17 * (k / 3) as f32, -0.30 + 0.29 * (k % 3) as f32), Vec3::new(1.5 + 0.2 * s, 0.16, 0.24), eclairer(rvb(0x8d6850), 0.80 + 0.36 * s)); } g.en(Peau::Unie); }
                    }
                });
            }
        }
    }
    g
}
