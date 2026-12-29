//! Le sol, peint pixel par pixel : un point de la peinture tombe sur un pixel de l'écran. De grands aplats calmes, puis des marques posées à la main.

use super::{batiments, glaise::*, merveilles, par_points, partager, saison::Saison};
use bevy::{asset::RenderAssetUsages, image::ImageSampler, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use chronique::{bulle::plan::*, modele::Terrain};

/// Points de peinture par mètre, en large et vers le fond : seize pixels, écrasés par la vue de biais.
const FIN: Vec2 = Vec2::new(super::CASE_EN_PIXELS, super::CASE_EN_PIXELS * super::SOL);
/// Combien de mètres de pays on peint encore au-delà du plan, avant que la brume ne le prenne. Un multiple de cinq : la peinture tombe juste sur les pixels.
pub const AILLEURS: i32 = 10;
const PEINT: i32 = COTE + 2 * AILLEURS;
const LARGE: i32 = (PEINT as f32 * FIN.x) as i32;
const HAUTE: i32 = (PEINT as f32 * FIN.y + 0.5) as i32;
/// Où regarder dans la peinture pour ce point du plan.
pub fn toile(x: f32, y: f32) -> [f32; 2] { [(x + AILLEURS as f32) / PEINT as f32, (y + AILLEURS as f32) / PEINT as f32] }

/// Ce dont le sol est fait à cet endroit.
#[derive(Clone, Copy, PartialEq, Eq)]
enum M { Herbe, Nue, Chemin, Pave, Champ, Ronces, Verre, Cendre, Chantier, Planche, Dalle, Fond, Greve, Vase, Tablier }

pub fn bruit(x: f32, y: f32, pas: f32) -> f32 {
    let (x, y) = (x / pas, y / pas);
    let (i, j) = (x.floor(), y.floor());
    let doux = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (doux(x - i), doux(y - j));
    let h = |a, b| sort(i as i32 + a, j as i32 + b, 0);
    let (haut, bas) = (h(0, 0) + (h(1, 0) - h(0, 0)) * u, h(0, 1) + (h(1, 1) - h(0, 1)) * u);
    haut + (bas - haut) * v
}

/// Quelle part de ce qui entoure chaque demi-mètre est comme ceci : 0 loin de tout, 1 en plein dedans.
pub struct Etendue(Vec<f32>);
pub const DEMI: i32 = COTE * 2;
/// Au-delà du bord, ce que le sol a d'ici : ses chemins et ses eaux s'y prolongent comme dans un miroir, qui glisse à mesure qu'on s'éloigne. L'herbe, les fleurs et les pierres, elles, y poussent pour leur compte.
pub fn reflet(x: f32, y: f32) -> (f32, f32) {
    let n = COTE as f32;
    let glisse = |k: f32| (-k).max(k - n).max(0.0).powi(2) / 10.0;
    let plie = |k: f32| { let k = k.abs(); if k > n { 2.0 * n - k } else { k } };
    (plie(x + glisse(y)), plie(y + glisse(x)))
}
fn case_de((x, y): (f32, f32)) -> Case { let borne = |k: f32| (k as i32).clamp(0, COTE - 1); (borne(x), borne(y)) }
/// Jusqu'où tout est compté d'avance, en demi-mètres au-delà du bord.
const MARGE: i32 = 2 * AILLEURS + 2;
const RANG: i32 = DEMI + 1 + 2 * MARGE;
impl Etendue {
    pub fn de(p: &Plan, pas: f32, est: impl Fn(Sol) -> bool) -> Etendue {
        let la: Vec<bool> = (0..COTE * COTE).map(|k| est(p.sol((k % COTE, k / COTE)))).collect();
        let borne = |v: f32| (v.floor() as i32).clamp(0, COTE - 1);
        let ici = partager(0..=DEMI, |j| (0..=DEMI).map(|i| {
            let (x, y) = (i as f32 / 2.0, j as f32 / 2.0);
            (0..25).filter(|i| la[(borne(y + (i / 5 - 2) as f32 * pas) * COTE + borne(x + (i % 5 - 2) as f32 * pas)) as usize]).count() as f32 / 25.0
        }).collect::<Vec<_>>());
        Etendue((0..RANG * RANG).map(|k| { let (i, j) = Etendue::ici(k % RANG - MARGE, k / RANG - MARGE); ici[j as usize][i as usize] }).collect())
    }
    /// Où regarder, sur le plan, pour ce demi-mètre-là.
    fn ici(i: i32, j: i32) -> (i32, i32) { let (x, y) = reflet(i as f32 / 2.0, j as f32 / 2.0); ((x * 2.0).round() as i32, (y * 2.0).round() as i32) }
    pub fn a(&self, i: i32, j: i32) -> f32 {
        let compte = -MARGE..DEMI + 1 + MARGE;
        let (i, j) = if compte.contains(&i) && compte.contains(&j) { (i, j) } else { Etendue::ici(i, j) };
        self.0[((j + MARGE) * RANG + i + MARGE) as usize]
    }
    pub fn pres(&self, x: f32, y: f32) -> f32 {
        let (x, y) = (x * 2.0, y * 2.0);
        let (i, j, u, v) = (x.floor() as i32, y.floor() as i32, x - x.floor(), y - y.floor());
        (self.a(i, j) * (1.0 - u) + self.a(i + 1, j) * u) * (1.0 - v) + (self.a(i, j + 1) * (1.0 - u) + self.a(i + 1, j + 1) * u) * v
    }
}

/// Les eaux d'un lieu : ce que couvre le fleuve, la hauteur du sol en chaque demi-mètre, jusqu'où l'eau monte. `gue` : on la passe à pied par endroits, elle est au marais ou en crue.
pub struct Eaux { pub fleuve: Etendue, pub lit: Etendue, pub niveau: f32, pub gue: bool }
impl Eaux {
    pub fn de(p: &Plan) -> Eaux {
        let profond = |s: Sol| matches!(s, Sol::Eau | Sol::Ponton | Sol::Pont);
        let doux = |a: f32, b: f32, v: f32| { let t = ((v - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
        let fleuve = Etendue::de(p, 0.6, profond);
        let gue = super::decor::a_gue(p).then(|| Etendue::de(p, 0.4, |s| s == Sol::Gue || profond(s)));
        let lit = (0..RANG * RANG).map(|k| {
            let (i, j) = (k % RANG - MARGE, k / RANG - MARGE);
            let creux = -1.1 * doux(0.30, 0.75, fleuve.a(i, j));
            let Some(g) = &gue else { return creux };
            // Un marais a ses bancs de vase et ses mottes : l'eau y passe entre.
            let banc = if p.marais { (1.55 - 1.95 * bruit(i as f32 / 2.0, j as f32 / 2.0, 2.4)).clamp(0.0, 1.0) } else { 1.0 };
            creux.min(-0.28 * banc * doux(0.12, 0.62, g.a(i, j)))
        }).collect();
        Eaux { fleuve, lit: Etendue(lit), niveau: super::decor::niveau(p), gue: gue.is_some() }
    }
    /// De combien l'eau couvre le sol ici, en mètres. Négatif : on est au sec.
    pub fn fond(&self, x: f32, y: f32) -> f32 { self.niveau - self.lit.pres(x, y) }
}

/// Ce que tous les points ont besoin de savoir.
struct Lieu<'a> { plan: &'a Plan, eaux: &'a Eaux, foule: Etendue, bois: Etendue, verre: Option<Etendue>, desert: bool, herbe: [Teinte; 5], saison: Saison }

/// La couleur du sol, et dans l'opacité ce qui y tient : de 0 à 8 sur 255, le verre et le numéro de l'éclat ; un demi pour ce qui est dur ; 1 pour l'herbe.
pub fn peindre(plan: &Plan, terrain: Terrain, eaux: &Eaux, desert: bool, saison: Saison) -> Image {
    let verre = (0..COTE * COTE).any(|k| plan.sol((k % COTE, k / COTE)) == Sol::Verre).then(|| Etendue::de(plan, 0.8, |s| s == Sol::Verre));
    let l = Lieu { plan, eaux, foule: Etendue::de(plan, 0.55, |s| s == Sol::Chemin), bois: Etendue::de(plan, 1.1, |s| s == Sol::Arbre), verre, desert, herbe: saison.herbe(terrain), saison };
    let mut quoi = vec![M::Herbe; (LARGE * HAUTE) as usize];
    par_points(&mut quoi, LARGE, 1, |i, j, m| m[0] = l.matiere(i, j));
    let mut d = vec![0u8; (LARGE * HAUTE * 4) as usize];
    par_points(&mut d, LARGE, 4, |i, j, p| p.copy_from_slice(&octets(l.point(&quoi, i, j))));
    let mut t = Tampons { l: &l, quoi: &quoi, d };
    for y in -AILLEURS..COTE + AILLEURS { for x in -AILLEURS..COTE + AILLEURS { t.case(x, y); } }
    let mut image = Image::new(Extent3d { width: LARGE as u32, height: HAUTE as u32, depth_or_array_layers: 1 }, TextureDimension::D2, t.d, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    image.sampler = ImageSampler::nearest();
    image
}
fn octets(c: Teinte) -> [u8; 4] { [c[0], c[1], c[2], c[3]].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8) }
fn metres(i: i32, j: i32) -> (f32, f32) { ((i as f32 + 0.5) / FIN.x - AILLEURS as f32, (j as f32 + 0.5) / FIN.y - AILLEURS as f32) }
/// Un ton parmi d'autres, selon où tombe `k` entre 0 et 1.
fn parmi<const N: usize>(c: [Teinte; N], k: f32) -> Teinte { c[((k * N as f32) as usize).min(N - 1)] }

const TERRES: [Teinte; 5] = [rvb(0x33251f), rvb(0x4a372c), rvb(0x5c483a), rvb(0x6f5947), rvb(0x816b57)];
const PIERRES: [Teinte; 5] = [rvb(0x2f2a30), rvb(0x5b5450), rvb(0x6a625c), rvb(0x7a7067), rvb(0x8f8478)];
const PLANCHES: [Teinte; 4] = [rvb(0x38281f), rvb(0x5e4735), rvb(0x6b523d), rvb(0x7d6249)];
const SABLES: [Teinte; 4] = [rvb(0x453a2e), rvb(0x6b5a42), rvb(0x84704f), rvb(0x9c875f)];
/// La neige : ses creux bleus, sa clarté.
const NEIGES: [Teinte; 5] = [rvb(0x6479a6), rvb(0x889fc4), rvb(0xa9bfdc), rvb(0xc4d6ea), rvb(0xdfeaf5)];

/// Les bords ondulent : la case dont ce point tient sa matière.
fn voisine(x: f32, y: f32) -> Case {
    let (dx, dy) = (bruit(x, y, 0.9) - 0.5 + (bruit(x, y, 0.3) - 0.5) * 0.35, bruit(x + 77.0, y, 0.9) - 0.5 + (bruit(x + 33.0, y, 0.3) - 0.5) * 0.35);
    case_de(reflet(x + dx * 1.3, y + dy * 1.3))
}
/// La dalle sous ce point, et où l'on y est, en pixels : un rang sur deux est décalé.
fn dalle(x: f32, y: f32) -> (Case, Case) {
    let u = x + if (y as i32) % 2 == 0 { 0.5 } else { 0.0 };
    ((u.floor() as i32, y.floor() as i32), ((u.fract() * FIN.x) as i32, (y.fract() * FIN.y) as i32))
}
/// Le sol d'une ruine s'en va par morceaux : les dalles se soulèvent une à une, et chaque lame casse où elle peut.
fn creve(m: M, x: f32, j: i32) -> bool {
    let y = (j as f32 + 0.5) / FIN.y - AILLEURS as f32;
    if m == M::Dalle {
        let (a, b) = dalle(x, y).0;
        return bruit(a as f32, b as f32, 2.1) * 0.62 + sort(a, b, 21) * 0.20 + bruit(x, y, 0.35) * 0.18 < 0.47;
    }
    let rang = j / 4;
    let (x, y) = (x + 1.1 * sort(rang, 7, 21), (rang as f32 * 4.0 + 2.0) / FIN.y - AILLEURS as f32);
    bruit(x, y, 1.9) * 0.75 + bruit(x, y, 0.8) * 0.25 < 0.48
}
/// Le blé ne pousse que là où l'on a peint des sillons.
pub fn au_champ(plan: &Plan, x: f32, y: f32) -> bool { plan.sol(voisine(x, y)) == Sol::Champ && plan.dans((x as i32, y as i32)).is_none() }

impl Lieu<'_> {
    fn matiere(&self, i: i32, j: i32) -> M {
        let (x, y) = metres(i, j);
        let plan = self.plan;
        let ici = case_de(reflet(x, y));
        let hors = !plan.dedans((x.floor() as i32, y.floor() as i32));
        let droit = plan.sol(ici);
        let (fx, fy) = voisine(x, y);
        let flou = plan.sol((fx, fy));
        // Au pied d'une aiguille, c'est encore du verre.
        let flou = if flou == Sol::Rocher && merveilles::au_verre(plan, fx, fy) { Sol::Verre } else { flou };
        let dedans = |s: Sol| matches!(s, Sol::Mur | Sol::Plancher | Sol::Porte | Sol::Meuble | Sol::Grille);
        let sol = if hors && (dedans(flou) || matches!(flou, Sol::Pont | Sol::Ponton)) { Sol::Herbe } else if dedans(droit) || dedans(flou) || droit == Sol::Pont || flou == Sol::Pont { droit } else { flou };
        let r = self.eaux.fleuve.pres(x, y) + (bruit(x, y, 0.6) - 0.5) * 0.22;
        // Le chemin va jusqu'au pont sans se perdre dans le sable.
        let au_pont = sol == Sol::Chemin && (0..9).any(|k| plan.sol((ici.0 + k % 3 - 1, ici.1 + k / 3 - 1)) == Sol::Pont);
        if !matches!(sol, Sol::Ponton | Sol::Pont) && !dedans(sol) && !au_pont {
            // Sous l'eau d'un gué et un peu autour, tout est vase.
            let creux = if self.eaux.gue { -self.eaux.lit.pres(x, y) } else { 0.0 };
            if creux > 0.012 && creux + (bruit(x, y, 0.55) - 0.5) * 0.06 > 0.025 { return M::Vase; }
            if r > 0.24 { return if r > 0.44 { M::Vase } else { M::Greve }; }
        }
        // Autour du verre, la terre a brûlé sans fondre.
        if sol != Sol::Verre && !hors && self.brule(x, y) > 0.30 { return M::Cendre; }
        match sol {
            Sol::Chemin => M::Chemin,
            Sol::Place | Sol::Puits => M::Pave,
            Sol::Pont => M::Tablier,
            Sol::Champ => M::Champ,
            Sol::Ronces => M::Ronces,
            Sol::Verre => M::Verre,
            // Ce qui dépasse de l'eau : des mottes d'herbe au marais, de la boue dans les rues.
            Sol::Gue => if plan.marais && bruit(x, y, 1.1) < 0.50 { M::Herbe } else { M::Nue },
            Sol::Chantier => M::Chantier,
            // Sous l'égout, l'herbe ne pousse guère : de la terre battue.
            _ if dedans(sol) && batiments::sous_toit(plan, x, y).is_none() => if bruit(x, y, 0.8) > 0.62 { M::Herbe } else { M::Nue },
            _ if dedans(sol) => {
                let usage = plan.dans((x as i32, y as i32)).map(|b| plan.batiments[b].usage);
                let m = if usage == Some(Usage::Mine) { M::Fond } else if usage.is_none_or(|u| matches!(u, Usage::Manoir | Usage::Chapelle | Usage::Forge | Usage::Ruine)) { M::Dalle } else { M::Planche };
                if self.nu(x, y) && creve(m, x, j) { M::Herbe } else { m }
            }
            // L'herbe s'use au bord des chemins et sous les arbres, jamais toute seule au milieu d'un pré.
            _ if bruit(x + 13.0, y + 5.0, 1.5) * 0.58 + bruit(x, y + 21.0, 0.45) * 0.42 > 0.84 - 0.42 * self.foule.pres(x, y) - 0.30 * self.bois.pres(x, y) => M::Nue,
            _ => M::Herbe,
        }
    }

    /// Est-on dans des murs qui n'ont plus de toit ?
    fn nu(&self, x: f32, y: f32) -> bool { self.plan.dans((x.floor() as i32, y.floor() as i32)).is_some_and(|n| self.desert || self.plan.batiments[n].usage == Usage::Ruine) }
    /// Combien la terre a brûlé ici : rien loin du verre, 1 à son bord.
    fn brule(&self, x: f32, y: f32) -> f32 { self.verre.as_ref().map_or(0.0, |v| { let k = v.pres(x, y); if k == 0.0 { 0.0 } else { (k * 1.9 + (bruit(x, y, 0.8) - 0.5) * 0.45 + (bruit(x, y, 0.3) - 0.5) * 0.30).clamp(0.0, 1.0) } }) }
    /// L'éclat de verre sous ce point. Il s'est fendu d'un coup, depuis le milieu : des fentes en étoile, de plus en plus nombreuses, et d'autres en travers, droites d'une fente à l'autre.
    fn fente(&self, i: i32, j: i32) -> (i32, i32) {
        let (x, y) = metres(i, j);
        let (dx, dy) = (x - CENTRE.0 as f32 - 0.5, y - CENTRE.1 as f32 - 0.5);
        let r = dx.hypot(dy);
        let n = if r < 2.2 { 7 } else if r < 5.6 { 14 } else { 28 };
        let t = (dy.atan2(dx) / std::f32::consts::TAU + 0.5) * 28.0 + 0.55 * (bruit(r * 1.1, 3.0, 1.0) - 0.5) + 28.0;
        // Les fentes du milieu courent jusqu'au bord ; entre elles, il en part de nouvelles.
        let bord = |k: i32| (k * 28 / n) as f32 + (sort(k.rem_euclid(n) * 28 / n, 1, 170) - 0.5) * 0.62;
        let mut s = (t * n as f32 / 28.0).floor() as i32;
        if t < bord(s) { s -= 1; } else if t >= bord(s + 1) { s += 1; }
        let (a, b) = (bord(s), bord(s + 1));
        let droit = r * ((t - (a + b) / 2.0) / 28.0 * std::f32::consts::TAU).cos();
        let s = s.rem_euclid(n);
        (s * 8 + (n / 14), (droit / (0.95 + 0.10 * droit) + 0.9 * sort(s, n, 171) + 0.10 * (t - a) / (b - a) * (sort(s, n, 172) - 0.5) * 6.0) as i32)
    }

    /// Le pavé sous ce point : les pierres tournent autour du puits, rang après rang.
    fn pave(&self, i: i32, j: i32) -> (i32, i32) {
        let (x, y) = metres(i, j);
        let (dx, dy) = (x - CENTRE.0 as f32 - 0.5, y - CENTRE.1 as f32 - 0.5);
        let r = dx.hypot(dy) + (bruit(x, y, 1.6) - 0.5) * 0.22;
        let rang = (r / 0.47) as i32;
        let n = ((rang as f32 + 0.5) * 0.47 * std::f32::consts::TAU / (0.58 + 0.16 * sort(rang, 1, 4))).round().max(5.0);
        (rang, ((dx.atan2(dy) / std::f32::consts::TAU + 0.5 + sort(rang, 2, 4)) * n) as i32 % n as i32)
    }

    fn point(&self, quoi: &[M], i: i32, j: i32) -> Teinte {
        let ici = |a: i32, b: i32| quoi[((j + b).clamp(0, HAUTE - 1) * LARGE + (i + a).clamp(0, LARGE - 1)) as usize];
        let (x, y) = metres(i, j);
        let m = ici(0, 0);
        let neige = self.saison.neige;
        // Une herbe plus haute que le chemin : elle y laisse son ombre d'un côté, ses pointes de l'autre.
        let pousse = |m: M| matches!(m, M::Herbe | M::Ronces);
        let nu = matches!(m, M::Planche | M::Dalle) && self.nu(x, y);
        let dure = nu || matches!(m, M::Chemin | M::Pave | M::Champ | M::Chantier | M::Nue | M::Greve);
        if dure && !neige {
            let brin = (sort(i / 2, j / 7, 11) * 3.6) as i32;
            if (1..=brin).any(|k| pousse(ici(0, k))) { return self.herbe[if brin == 3 { 3 } else { 2 }]; }
        }
        let ombre = dure && (pousse(ici(0, -1)) || pousse(ici(0, -2)) && sort(i / 3, j / 3, 12) > 0.4);
        let mut tient = 0.5;
        let c = match m {
            M::Herbe | M::Ronces => return self.pre(x, y, m),
            M::Chemin | M::Nue => {
                // Battu au milieu, là où l'on marche ; plus sombre aux bords.
                let b = if m == M::Chemin { self.foule.pres(x, y) } else { 0.55 };
                let k = b * 0.75 + (bruit(x, y, 1.7) - 0.5) * 0.40 + (bruit(x * 0.6, y * 1.5, 0.35) - 0.5) * 0.16;
                TERRES[if k < 0.24 { 1 } else if k < 0.52 { 2 } else if k < 0.74 { 3 } else { 4 }]
            }
            M::Pave => {
                let p = self.pave(i, j);
                let usure = bruit(x, y, 3.2);
                if sort(p.0, p.1, 9) > 0.965 { return if neige { NEIGES[2] } else { TERRES[1] }; }
                // Le joint en bas et à droite, le jour en haut et à gauche : chaque pierre a son épaisseur.
                if self.pave(i + 1, j) != p || self.pave(i, j + 1) != p { if neige { NEIGES[2] } else if usure < 0.34 { self.herbe[1] } else { PIERRES[0] } }
                else {
                    let ton = 1 + (sort(p.0, p.1, 3) * 1.9 + usure * 1.1) as usize;
                    let c = PIERRES[if self.pave(i - 1, j) != p || self.pave(i, j - 1) != p { ton + 1 } else { ton }.min(4)];
                    // Une pierre est plus chaude, l'autre plus froide.
                    let s = sort(p.0, p.1, 6);
                    if s > 0.72 { meler(c, rvb(0x8a6a4e), 0.30) } else if s < 0.24 { meler(c, rvb(0x56607a), 0.28) } else { c }
                }
            }
            M::Tablier => {
                // De longues pierres en travers du pont, polies au milieu par les roues.
                let long = self.plan.sol((x as i32 + 1, y as i32)) == Sol::Pont && self.plan.sol((x as i32 - 1, y as i32)) == Sol::Pont;
                let dalle = |i: i32, j: i32| { let (a, b) = if long { (i, j * 5 / 3) } else { (j * 5 / 3, i) }; let rang = a.div_euclid(8); (rang, (b + (sort(rang, 1, 97) * 14.0) as i32).div_euclid(16)) };
                let ici = dalle(i, j);
                let c = eclairer(PIERRES[3], 0.80 + 0.28 * sort(ici.0, ici.1, 98));
                if dalle(i + 1, j) != ici || dalle(i, j + 1) != ici { PIERRES[1] } else if dalle(i - 1, j) != ici || dalle(i, j - 1) != ici { eclairer(c, 1.14) } else if sort(i / 2, j, 99) > 0.95 { eclairer(c, 0.84) } else { c }
            }
            M::Champ => {
                // Les sillons, en travers, avec le jour sur la crête.
                let s = raie(x, j);
                let c = self.saison.sillon(s);
                // L'eau ne reste qu'au creux.
                if !(3..5).contains(&s) { tient = 1.0; }
                if sort(i / 3, j, 7) > 0.90 { eclairer(c, 0.84) } else { c }
            }
            M::Verre => {
                // Du verre noir : chaque éclat a son ton, sa lèvre claire en haut à gauche, sa fente en bas à droite, et par endroits deux barres de ciel en biais.
                let e = self.fente(i, j);
                let k = |n: i32| sort(e.0, e.1, n);
                let numero = (k(173) * 8.99).floor() / 255.0;
                let bord = |a: i32, b: i32| ici(a, b) != M::Verre;
                let c = if bord(0, 1) || bord(1, 0) { rvb(0x215561) } else if bord(0, 2) { rvb(0x316a74) } else if bord(0, -1) || bord(-1, 0) { rvb(0x7fb3b0) }
                    else if self.fente(i + 1, j) != e || self.fente(i, j + 1) != e { rvb(0x070517) }
                    else if self.fente(i - 1, j) != e || self.fente(i, j - 1) != e { if sort(i / 3, j / 2, 174) > 0.80 { rvb(0xc8d7e1) } else if k(175) > 0.45 { rvb(0x5d989a) } else { rvb(0x344068) } }
                    else {
                        let barre = (i + j + (k(176) * 90.0) as i32).rem_euclid(34 + (k(177) * 22.0) as i32);
                        let fond = parmi([rvb(0x0b0a1c), rvb(0x120f2a), rvb(0x0d1530), rvb(0x1b1430), rvb(0x182044)], k(178));
                        if k(179) > 0.40 && barre < 5 { meler(fond, rvb(0x61799c), 0.62) } else if k(179) > 0.40 && (8..10).contains(&barre) { meler(fond, rvb(0x61799c), 0.40) } else { fond }
                    };
                return avec(c, numero);
            }
            M::Cendre => {
                // Contre le verre, du charbon craquelé ; plus loin, de la cendre qui se mêle à la terre.
                let b = self.brule(x, y);
                let craque = (bruit(x, y, 0.7) - 0.5).abs();
                if craque < 0.030 && b > 0.5 { rvb(0x111019) } else if bruit(x * 0.8, y * 1.6, 0.45) > 0.72 { rvb(0x716d70) } else { parmi([rvb(0x5d5048), rvb(0x4b434a), rvb(0x3b3941), rvb(0x2b2a33), rvb(0x231f28)], b * 0.9 + (bruit(x, y, 1.3) - 0.5) * 0.5) }
            }
            M::Chantier => parmi([TERRES[1], TERRES[2], TERRES[3]], bruit(x, y, 0.9)),
            M::Planche => {
                // Des lames de quatre pixels : le joint, le jour, le bois.
                let (rang, s) = (j / 4, j % 4);
                let (long, u) = (2.0 + 1.4 * sort(rang, 5, 1), x + sort(rang, 3, 1) * 3.0);
                let lame = (u / long) as i32;
                if s == 3 || u.rem_euclid(long) < 1.0 / FIN.x || nu && (pousse(ici(1, 0)) || pousse(ici(-1, 0))) { PLANCHES[0] } else {
                    let c = PLANCHES[1 + (sort(rang, lame, 4) * 1.99) as usize];
                    if u.rem_euclid(long) < 3.0 / FIN.x && s == 1 { PLANCHES[0] } else if s == 0 { meler(c, PLANCHES[3], 0.7) } else if sort(i / 5, j, 8) > 0.80 { eclairer(c, 0.86) } else { c }
                }
            }
            M::Dalle => {
                let ((a, b), (du, dv)) = dalle(x, y);
                let c = parmi([rvb(0x4e4a54), rvb(0x5a565f), rvb(0x67626a)], sort(a, b, 2));
                // À ciel ouvert, l'herbe prend d'abord par les joints.
                if du == 0 || dv == 0 { if nu && !neige && bruit(x, y, 0.7) > 0.42 { self.herbe[(sort(i / 2, j, 6) * 1.99) as usize] } else { rvb(0x2a2730) } } else if du == 1 || dv == 1 { eclairer(c, 1.18) } else if sort(i / 2, j, 5) > 0.94 { eclairer(c, 0.80) } else { c }
            }
            // Au fond de la mine, de la terre battue et des gravats, noirs hors des chandelles.
            M::Fond => parmi([rvb(0x1f1b26), rvb(0x2a2530), rvb(0x37302f)], bruit(x, y, 0.6) * 0.6 + bruit(x, y, 2.1) * 0.4),
            M::Greve => parmi([SABLES[1], SABLES[2], SABLES[3]], 1.15 - self.eaux.fleuve.pres(x, y) * 2.2 + (bruit(x, y, 0.8) - 0.5) * 0.5),
            M::Vase if self.eaux.gue => parmi([rvb(0x2a2a28), rvb(0x37332a), SABLES[0], rvb(0x56483a)], 0.50 - self.eaux.fond(x, y) * 7.0 + (bruit(x * 0.7, y * 1.5, 0.5) - 0.5) * 0.7),
            M::Vase => parmi([rvb(0x2a2a28), rvb(0x37332a), SABLES[0]], 1.5 - self.eaux.fleuve.pres(x, y) * 2.2 + (bruit(x, y, 0.7) - 0.5) * 0.4),
        };
        let c = if ombre { meler(c, TERRES[0], 0.62) } else { c };
        let c = if neige && (nu || !matches!(m, M::Planche | M::Dalle | M::Fond | M::Vase)) { self.sous_la_neige(c, m, x, y, i, j) } else { c };
        avec(c, tient)
    }

    /// Le pré : trois tons en grandes plages, plus sombre et plus frais sous les arbres.
    fn pre(&self, x: f32, y: f32, m: M) -> Teinte {
        if self.saison.neige { return self.manteau(x, y); }
        let k = bruit(x, y, 7.5) * 0.52 + bruit(x + 50.0, y, 2.6) * 0.30 + bruit(x * 0.7, y * 1.6 + 9.0, 0.5) * 0.18 - self.bois.pres(x, y) * 0.55;
        let v = &self.herbe;
        if m == M::Ronces && (y * 7.0).sin() > 0.5 && bruit(x, y, 2.0) > 0.45 { return rvb(0x57452c); }
        let c = if k < 0.25 { v[0] } else if k < 0.44 { v[1] } else if k < 0.62 { v[2] } else { meler(v[2], v[3], 0.55) };
        // Au bord de ce qui a brûlé, l'herbe a roussi sur pied.
        let b = self.brule(x, y);
        if b > 0.16 { rvb(0x4a3a2a) } else if b > 0.04 { meler(c, rvb(0x7a6638), 0.62) } else { c }
    }

    /// Sur l'herbe, la neige est entière : des creux bleus, des dos clairs.
    fn manteau(&self, x: f32, y: f32) -> Teinte {
        let k = bruit(x, y, 5.5) * 0.55 + bruit(x * 0.8, y * 1.5 + 9.0, 1.7) * 0.33 + bruit(x * 0.6, y * 1.8, 0.45) * 0.12 - self.bois.pres(x, y) * 0.22;
        NEIGES[if k < 0.24 { 1 } else if k < 0.42 { 2 } else if k < 0.64 { 3 } else { 4 }]
    }
    /// Là où l'on passe, elle est tassée, sale ou partie.
    fn sous_la_neige(&self, c: Teinte, m: M, x: f32, y: f32, i: i32, j: i32) -> Teinte {
        let tasse = match m { M::Chemin => self.foule.pres(x, y) * 0.95, M::Pave | M::Tablier => 0.62, M::Champ => 0.40, M::Chantier => 0.7, M::Greve => 0.75, M::Planche | M::Dalle => 0.72, M::Cendre => 0.35 + 0.65 * self.brule(x, y), _ => 0.3 };
        let k = tasse + (bruit(x, y, 1.9) - 0.5) * 0.75 + (bruit(x * 0.7, y * 1.6, 0.4) - 0.5) * 0.35;
        let blanc = self.manteau(x, y);
        if m == M::Champ {
            // Elle arrondit les sillons : épaisse, elle n'en laisse qu'une ombre ; mince, la terre reste au creux.
            let s = raie(x, j);
            let mince = bruit(x * 0.7 + 31.0, y * 1.2, 4.2) * 0.60 + bruit(x * 0.35, y * 2.0 + 7.0, 1.1) * 0.40;
            return if mince > 0.66 && matches!(s, 3 | 4) { meler(c, NEIGES[1], 0.45) } else { NEIGES[(if mince > 0.52 { [4, 3, 3, 2, 1, 2] } else if mince > 0.36 { [4, 4, 3, 3, 2, 3] } else { [4, 4, 4, 3, 3, 4] })[s]] };
        }
        if k > 0.78 { meler(c, NEIGES[0], 0.12) } else if k > 0.58 { meler(c, NEIGES[1], 0.50 + 0.15 * sort(i / 3, j / 2, 13)) } else { blanc }
    }
}

/// Où l'on est d'un sillon, de la crête au creux : la charrue n'a pas la main bien droite.
fn raie(x: f32, j: i32) -> usize { (j + ((bruit(x + (j / 6) as f32 * 0.43, 3.0, 2.6) - 0.5) * 3.0).floor() as i32).rem_euclid(6) as usize }

/// Des marques de quelques pixels, dessinées à la main. Chaque lettre choisit un ton ; le point ne touche à rien.
const TOUFFES: [&[&str]; 7] = [
    &["c...c", ".c.cb", ".bcb."],
    &[".c.", "cb.", ".bc"],
    &["..c...", "c.c.c.", ".cbc.c", "..bcb."],
    &["c..c", ".cb.", ".bb."],
    &[".c..c.", "cb.cb.", ".bcb.c", ".bbcb."],
    &["c.c", ".b."],
    &["...c..c", ".c.c.c.", "..cbcb.", "..bbb.."],
];
const CREUX: [&[&str]; 3] = [&["a.a", ".aa"], &["aa..a", ".aaa."], &[".a", "a.", ".a"]];
const CAILLOUX: [&[&str]; 5] = [&["hh", "gd"], &[".hh.", "hggd", ".dd."], &["hg", "dd"], &[".hhh.", "hhggd", "gggdd", ".ddd."], &["h", "d"]];
const FLEURS: [&[&str]; 4] = [&["f", "t"], &[".f.", "fof", ".t."], &["f.", "tf", ".t"], &["ff", ".t"]];
const FEUILLE: [&[&str]; 4] = [&["ff"], &["f.", ".f"], &[".f", "ff"], &["fo"]];

struct Tampons<'a> { l: &'a Lieu<'a>, quoi: &'a [M], d: Vec<u8> }
impl Tampons<'_> {
    fn tamponner(&mut self, x: f32, y: f32, motif: &[&str], sur: impl Fn(M) -> bool, ton: impl Fn(char) -> Teinte) {
        let (i0, j0) = (((x + AILLEURS as f32) * FIN.x) as i32, ((y + AILLEURS as f32) * FIN.y) as i32);
        for (b, ligne) in motif.iter().enumerate() { for (a, s) in ligne.chars().enumerate() {
            let (i, j) = (i0 + a as i32, j0 + b as i32);
            if s == '.' || !(0..LARGE).contains(&i) || !(0..HAUTE).contains(&j) { continue; }
            let k = (j * LARGE + i) as usize;
            if sur(self.quoi[k]) { let dur = self.d[k * 4 + 3]; self.d[k * 4..k * 4 + 3].copy_from_slice(&octets(ton(s))[..3]); self.d[k * 4 + 3] = dur; }
        } }
    }

    fn case(&mut self, x: i32, y: i32) {
        let l = self.l;
        let s = |n: i32| sort(x, y, n);
        let (fx, fy) = (x as f32, y as f32);
        let v = l.herbe;
        let neige = l.saison.neige;
        let la = |n: i32| (fx + s(n), fy + s(n + 1));
        let sur_l_herbe = |m: M| m == M::Herbe;
        let foulee = |m: M| matches!(m, M::Chemin | M::Nue | M::Greve | M::Chantier);
        // Entre les murs d'une ruine, c'est un pré comme un autre.
        match if l.nu(fx, fy) { Sol::Herbe } else { l.plan.sol(case_de(reflet(fx + 0.5, fy + 0.5))) } {
            Sol::Herbe | Sol::Arbre | Sol::Ronces if neige => {
                // Quelques herbes sèches percent la neige, et des bêtes y ont passé.
                if s(20) > 0.72 { let (px, py) = la(21); self.tamponner(px, py, TOUFFES[(s(23) * 6.99) as usize], sur_l_herbe, |c| if c == 'c' { rvb(0x8a7350) } else { rvb(0x5f4c3a) }); }
                if s(24) > 0.60 { let (px, py) = la(25); self.tamponner(px, py, CREUX[(s(27) * 2.99) as usize], sur_l_herbe, |_| NEIGES[1]); }
                if bruit(fx * 0.4 + fy, fy * 0.3, 6.0) > 0.80 { for k in 0..2 { self.tamponner(fx + 0.5 * k as f32, fy + 0.3 * (k % 2) as f32 + 0.3 * s(28), &["a"], sur_l_herbe, |_| NEIGES[0]); } }
            }
            Sol::Herbe | Sol::Arbre => {
                let dru = bruit(fx, fy, 4.0);
                let ombre = l.bois.pres(fx + 0.5, fy + 0.5);
                for k in 0..if dru > 0.62 { 3 } else if dru > 0.40 { 2 } else { (s(29) > 0.5) as i32 } {
                    let (px, py) = la(30 + k * 5);
                    let base = if ombre > 0.25 { [v[0], v[1], v[2]] } else { [v[1], v[2], v[3]] };
                    self.tamponner(px, py, TOUFFES[(s(32 + k * 5) * 6.99) as usize], sur_l_herbe, |c| if c == 'c' { base[2] } else { base[1] });
                }
                if s(50) > 0.55 { let (px, py) = la(51); self.tamponner(px, py, CREUX[(s(53) * 2.99) as usize], sur_l_herbe, |_| if ombre > 0.25 { v[0] } else { v[1] }); }
                // Les fleurs vont par taches, chacune de sa couleur ; l'automne, les feuilles tombent autour des arbres.
                let tache = bruit(fx + 31.0, fy + 17.0, 5.0);
                if let Some(c) = l.saison.fleurs().filter(|_| tache > 0.66 && ombre < 0.3) {
                    let c = c[(sort(x / 6, y / 6, 60) * 3.99) as usize];
                    for k in 0..2 { if s(61 + k) > 0.45 { let (px, py) = la(63 + k * 3); self.tamponner(px, py, FLEURS[(s(65 + k * 3) * 3.99) as usize], sur_l_herbe, |q| match q { 'f' => c, 'o' => rvb(0xe9c24f), _ => v[1] }); } }
                }
                let mortes = l.saison.feuilles_mortes() * (ombre * 2.4 + 0.08);
                for k in 0..4 {
                    if s(70 + k) < mortes {
                        let (px, py) = la(75 + k * 3); let c = [rvb(0xa4562a), rvb(0xc9882e), rvb(0x7d3a22), rvb(0xb98a3c)][(s(76 + k * 3) * 3.99) as usize]; self.tamponner(px, py, FEUILLE[(s(77 + k * 3) * 3.99) as usize], |m| m != M::Verre, |q| if q == 'f' { c } else { eclairer(c, 0.7) });
                    }
                }
                if s(90) > 0.985 { let (px, py) = la(91); self.tamponner(px, py, CAILLOUX[(s(93) * 4.99) as usize], sur_l_herbe, pierre); }
            }
            Sol::Chemin => {
                for k in 0..2 { if s(20 + k) > 0.70 { let (px, py) = la(22 + k * 4); self.tamponner(px, py, CAILLOUX[(s(24 + k * 4) * 4.99) as usize], foulee, |c| if neige { meler(pierre(c), NEIGES[2], 0.35) } else { pierre(c) }); } }
                // Des traces de roues et de pas, dans le sens où l'on voit le mieux : en travers.
                if s(31) > 0.45 { let (px, py) = la(32); self.tamponner(px, py, [&["aaaa"][..], &["aa.", ".aa"], &["aaaaaa"]][(s(34) * 2.99) as usize], foulee, |_| if neige { rvb(0x7a7a92) } else { TERRES[1] }); }
                if s(35) > 0.55 && !neige { let (px, py) = la(36); self.tamponner(px, py, [&["aaa"][..], &["aaaa", ".aa."], &["aa"]][(s(38) * 2.99) as usize], foulee, |_| TERRES[4]); }
            }
            // Ce qui lève, ou ce qu'on a laissé : des pousses, des plants, des chaumes, jamais au même pas.
            Sol::Champ if !neige => if let Some(c) = l.saison.semis() {
                let plants: &[&[&str]] = match l.saison.mois { 2 => &[&[".c", "b."], &["c.", ".b"], &["c", "b"]], 3 | 4 => &[&["c..c", ".cb.", ".b.."], &[".c.", "cbc", ".b."], &["c.c.", "bc.c", ".bb."], &["..c", "cc.", ".b."]], _ => &[&["c", "b"], &["c.c", "b.b"], &["c", "b"], &[".c", "cb"]] };
                for r in 0..2 { for k in 0..4 { if s(40 + k + r * 8) > 0.16 {
                    let (px, rang) = (fx + (k as f32 + 0.8 * s(44 + k + r * 8)) / 4.0, ((fy + 0.5 * r as f32) * 9.6 / 6.0).floor() * 6.0 / 9.6);
                    self.tamponner(px, rang + 0.02, plants[(s(56 + k + r * 8) * plants.len() as f32) as usize], |m| m == M::Champ, |q| eclairer(if q == 'c' { c } else { eclairer(c, 0.66) }, 0.86 + 0.24 * s(80 + k)));
                } } }
            },
            Sol::Chantier => { for k in 0..3 { let (px, py) = la(20 + k * 3); self.tamponner(px, py, FEUILLE[(s(22 + k * 3) * 3.99) as usize], foulee, |_| rvb(0xb08a56)); } }
            _ => {}
        }
        // Sur la grève, des galets.
        if l.eaux.fleuve.pres(fx + 0.5, fy + 0.5) > 0.12 { for k in 0..2 { let (px, py) = la(95 + k * 3); self.tamponner(px, py, CAILLOUX[(s(97 + k * 3) * 4.99) as usize], |m| m == M::Greve, pierre); } }
    }
}
fn pierre(c: char) -> Teinte { match c { 'h' => rvb(0xa39a8c), 'g' => rvb(0x7d756c), _ => rvb(0x40353a) } }
