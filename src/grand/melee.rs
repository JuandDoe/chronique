//! Une bataille, homme par homme : chaque coup est donné par quelqu'un à quelqu'un, et les gens d'un même village tombent ensemble.
//!
//! Repères : `mener()` prend deux `Ost` et un `Champ`, et rend une `Issue` : le sort de chacun, la minute, et celui qui l'a frappé. Une compagnie tient cent hommes en rangs ; seul le premier rang frappe, et celui de derrière prend la place du mort. Même liste, même terrain, même graine : même bataille, ce qui permet de la revoir mille ans après (`temoin`).

use super::ames::Aid;
use super::des::{Cle, Des};

/// Ce qu'on tient dans les mains.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, PartialOrd, Ord)]
#[repr(u8)]
pub enum Arme { #[default] Fourche, Lance, Pique, Epee, Arc, Arbalete, Cheval, Poudre }
impl Arme {
    pub fn dire(self) -> &'static str { match self { Arme::Fourche => "une fourche", Arme::Lance => "une lance", Arme::Pique => "une pique", Arme::Epee => "une épée", Arme::Arc => "un arc", Arme::Arbalete => "une arbalète", Arme::Cheval => "une lance, à cheval", Arme::Poudre => "un bâton à feu" } }
    /// Frapper, sur mille ; parer, sur cent.
    fn frappe(self) -> i32 { match self { Arme::Fourche => 8, Arme::Lance => 11, Arme::Pique => 12, Arme::Epee => 18, Arme::Arc => 5, Arme::Arbalete => 6, Arme::Cheval => 27, Arme::Poudre => 6 } }
    fn pare(self) -> i32 { match self { Arme::Fourche => 0, Arme::Lance => 10, Arme::Pique => 12, Arme::Epee => 42, Arme::Arc => 0, Arme::Arbalete => 12, Arme::Cheval => 48, Arme::Poudre => 5 } }
    /// Jusqu'où cela porte, en mètres, et combien de fois sur mille.
    fn portee(self) -> (f32, i32) { match self { Arme::Arc => (170.0, 4), Arme::Arbalete => (200.0, 4), Arme::Poudre => (120.0, 9), _ => (0.0, 0) } }
}

/// Quelqu'un dans la ligne.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Soldat {
    pub id: Aid,
    /// D'où il vient : on se bat à côté des siens.
    pub lieu: u16,
    /// Sous quelle bannière.
    pub fief: u16,
    /// Son talent de se battre et son courage, sur cent : on rejoue la journée sans rouvrir le registre.
    pub bras: u8,
    pub coeur: u8,
    pub age: u8,
    pub arme: Arme,
    /// Un soldat de métier, un noble : quelqu'un qui sait.
    pub sait: bool,
    /// Porte le don.
    pub mage: bool,
}

pub struct Ost {
    pub hommes: Vec<Soldat>,
    pub chef: Aid,
    /// Le talent de celui qui mène, de 0 à 999.
    pub genie: i32,
    /// Le cœur qu'ils ont à cela, de -40 à 40 : la faim, la fièvre, leur terre à défendre, la solde qui n'est pas venue.
    pub moral: i32,
    /// Ceux qui mènent les ailes se détestent.
    pub rancune: bool,
}

/// Le terrain, vu du premier camp.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Champ {
    pub graine: u64,
    /// Positif : le premier camp tient la pente.
    pub pente: i32,
    /// Une rivière dans le dos de l'un des deux : 1 ou 2. Zéro : aucune.
    pub eau: u8,
    pub bois: bool,
    pub boue: bool,
    /// On se hait depuis longtemps : pas de prisonniers.
    pub haine: bool,
    /// Le dos à la mer, à la ville, au mur : on ne s'enfuit pas.
    pub sans_issue: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Sort { #[default] Vivant, Tue, Blesse, TueEnFuyant, Noye, Etouffe, Pris, Brule }
impl Sort { pub fn mort(self) -> bool { matches!(self, Sort::Tue | Sort::TueEnFuyant | Sort::Noye | Sort::Etouffe | Sort::Brule) } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Destin { pub sort: Sort, pub minute: u16, /// Celui qui l'a frappé. Zéro : personne ne l'a su.
    pub par: Aid, /// Combien il en a tué lui-même.
    pub tues: u8 }

/// Ce qu'on racontera de cette journée.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Moment {
    /// Les premiers se touchent.
    Choc,
    /// Le chef d'un camp tombe. `qui` l'a frappé.
    ChefTue,
    /// On a crié qu'il était mort. Il ne l'était pas.
    FauxBruit,
    /// Le messager est mort en route : la réserve attend un ordre qui ne viendra pas.
    MessagerTue,
    /// La réserve donne, et c'est ce qu'il fallait.
    Reserve,
    /// Une aile regarde mourir l'autre et ne bouge pas.
    AileImmobile,
    /// Une aile lâche.
    AileRompue,
    /// Les cavaliers arrivent dans le dos.
    ParDerriere,
    /// Un mage lève la main.
    Sort,
    /// Des gens d'un même village restent quand tous les autres sont partis. `n` : combien ils étaient.
    DernierCarre,
    /// Tout le monde court.
    Deroute,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fort { pub quoi: Moment, pub minute: u16, pub camp: u8, pub qui: Aid, pub par: Aid, pub n: u32, pub lieu: u16 }

pub struct Issue {
    pub gagnant: usize,
    pub minutes: u32,
    pub sorts: [Vec<Destin>; 2],
    pub forts: Vec<Fort>,
}
impl Issue { pub fn compter(&self, camp: usize, quoi: impl Fn(Sort) -> bool) -> usize { self.sorts[camp].iter().filter(|d| quoi(d.sort)).count() } }

/// Une compagnie, telle qu'on la revoit : où elle est, qui tient encore debout, et ce qu'elle fait.
#[derive(Clone, Copy, Debug)]
pub struct Vue<'a> { pub camp: u8, pub aile: u8, pub x: f32, pub y: f32, pub debout: &'a [u32], pub cible: Option<usize>, pub rompue: bool, pub cheval: bool, pub attend: bool, pub tire: bool }
fn regarder(c: &[Compagnie]) -> Vec<Vue<'_>> {
    c.iter().map(|q| {
        let loin = c.get(q.cible).map_or(f32::MAX, |t| { let (dx, dy) = (t.x - q.x, t.y - q.y); (dx * dx + dy * dy).sqrt() });
        Vue { camp: q.camp as u8, aile: q.aile, x: q.x, y: q.y, debout: &q.debout, cible: Some(q.cible).filter(|&k| k < c.len()), rompue: q.rompue, cheval: q.cheval, attend: q.attend, tire: !q.rompue && !q.attend && loin > 20.0 && loin < q.tire }
    }).collect()
}

const FILES: usize = 20;
/// Une demi-minute.
const PAS: f32 = 30.0;

struct Compagnie {
    camp: usize,
    x: f32,
    y: f32,
    /// 0 : aile gauche, 1 : centre, 2 : aile droite, 3 : réserve.
    aile: u8,
    debout: Vec<u32>,
    depart: usize,
    coeur: i32,
    cible: usize,
    rompue: bool,
    cheval: bool,
    tire: f32,
    /// Combien de pas de charge il lui reste.
    elan: i32,
    attend: bool,
    fatigue: i32,
}

/// Livre la bataille. `temoin` reçoit la place de chaque compagnie toutes les deux minutes.
pub fn mener(osts: [&Ost; 2], champ: &Champ, mut temoin: Option<&mut dyn FnMut(u32, &[Vue])>) -> Issue {
    let cle = Cle::new(champ.graine, "mêlée", 0);
    let mut d = cle.des();
    let mut sorts = [vec![Destin::default(); osts[0].hommes.len()], vec![Destin::default(); osts[1].hommes.len()]];
    let mut forts: Vec<Fort> = vec![];
    let mut c: Vec<Compagnie> = vec![];
    for (camp, ost) in osts.iter().enumerate() { ranger(camp, ost, champ, &mut c, &mut cle.pour(1 + camp as u64)); }
    // Ce que vaut chacun, une fois pour toutes.
    let vaut: [Vec<i16>; 2] = [0, 1].map(|k| osts[k].hommes.iter().map(|h| {
        let age = h.age as i32;
        (h.bras as i32 / 2 + if h.sait { 45 } else { 0 } + 25 - (age - 28).abs().min(40) * 2 / 3) as i16
    }).collect());
    let total = [osts[0].hommes.len().max(1), osts[1].hommes.len().max(1)];
    let chef_rang = [0, 1].map(|k| osts[k].hommes.iter().position(|h| h.id == osts[k].chef));
    let mut chef_ou = [None; 2];
    for (k, q) in c.iter().enumerate() { if q.debout.iter().any(|&h| osts[q.camp].hommes[h as usize].id == osts[q.camp].chef) { chef_ou[q.camp] = Some(k); } }
    let (mut chef_mort, mut bruit, mut choc) = ([false; 2], [false; 2], false);
    let mut ordre: [i32; 2] = [-1; 2];
    let mut immobile = [false; 2];
    let mut perdant = None;
    let mut aile_dite = [[false; 4]; 2];
    let mut pas = 0u32;
    while pas < 900 {
        let minute = (pas / 2) as u16;
        if let Some(t) = temoin.as_mut() { if pas.is_multiple_of(4) { t(pas / 2, &regarder(&c)); } }
        // Qui vise qui. On ne change pas d'avis à chaque instant.
        if pas % 3 == 0 { viser(&mut c); }
        let mut coups: Vec<(usize, usize, bool)> = vec![];
        for k in 0..c.len() {
            if c[k].debout.is_empty() { continue; }
            if c[k].rompue {
                // Ils courent vers l'arrière, et jettent ce qui pèse.
                c[k].y += if c[k].camp == 0 { -1.7 } else { 1.7 } * PAS;
                continue;
            }
            if c[k].attend || c[k].cible == usize::MAX { continue; }
            let t = c[k].cible;
            let (dx, dy) = (c[t].x - c[k].x, c[t].y - c[k].y);
            let loin = (dx * dx + dy * dy).sqrt();
            let contact = if dx.abs() < 24.0 { 14.0 } else { 20.0 };
            if loin <= contact {
                let dos = if c[k].camp == 0 { c[k].y > c[t].y + 6.0 } else { c[k].y < c[t].y - 6.0 };
                // Déjà pris de face par un autre, et voilà qu'on arrive de côté.
                let flanc = dos || c[t].cible != k && c[t].cible != usize::MAX && c[t].elan == 0;
                coups.push((k, t, flanc));
                if !choc { choc = true; forts.push(Fort { quoi: Moment::Choc, minute, camp: c[k].camp as u8, qui: 0, par: 0, n: 0, lieu: 0 }); }
            } else {
                if c[k].tire > 0.0 && loin < c[k].tire { tirer(&mut c, k, t, osts, &vaut, &mut sorts, minute, &mut cle.pour2(pas as u64, k as u64)); if loin < c[k].tire * 0.8 { continue; } }
                let mut v = if c[k].cheval { 4.6 } else { 1.25 };
                if champ.boue { v *= if c[k].cheval { 0.45 } else { 0.7 }; }
                if champ.bois && c[k].cheval { v *= 0.6; }
                let p = (v * PAS).min(loin - contact * 0.7);
                c[k].x += dx / loin * p;
                c[k].y += dy / loin * p;
                c[k].fatigue += c[k].cheval as i32;
            }
        }
        // Les coups.
        for (k, t, flanc) in coups {
            if c[k].debout.is_empty() || c[t].debout.is_empty() || c[k].rompue { continue; }
            frapper(&mut c, k, t, flanc, osts, &vaut, &mut sorts, champ, minute, &mut cle.pour2(pas as u64 | 1 << 32, k as u64));
        }
        // Le chef est-il toujours debout ?
        for camp in 0..2 {
            if chef_mort[camp] { continue; }
            let Some(k) = chef_ou[camp] else { continue };
            let Some(i) = chef_rang[camp] else { chef_mort[camp] = true; continue };
            if sorts[camp][i].sort.mort() {
                chef_mort[camp] = true;
                forts.push(Fort { quoi: Moment::ChefTue, minute, camp: camp as u8, qui: osts[camp].chef, par: sorts[camp][i].par, n: 0, lieu: 0 });
                for q in c.iter_mut().filter(|q| q.camp == camp) { q.coeur -= 13; }
            } else if !bruit[camp] && pas > 24 && sorts[camp].len() > 300 && c[k].debout.len() * 10 < (c[k].depart * 9).max(1) && d.sur(1, 260) {
                // Son cheval est tombé. De loin, on a cru que c'était lui.
                bruit[camp] = true;
                forts.push(Fort { quoi: Moment::FauxBruit, minute, camp: camp as u8, qui: osts[camp].chef, par: 0, n: 0, lieu: 0 });
                for q in c.iter_mut().filter(|q| q.camp == camp) { q.coeur -= 11; }
            }
        }
        // Un mage, s'il s'en trouve un. Cela ne sert qu'une fois, et cela coûte.
        if choc && pas % 20 == 10 { for camp in 0..2 { sort_de_mage(camp, &mut c, osts, &mut sorts, &mut forts, minute, &mut cle.pour2(pas as u64, 7 + camp as u64)); } }
        if pas % 4 == 3 {
            let rompues = [0, 1].map(|k| c.iter().filter(|q| q.camp == k && q.rompue).map(|q| q.depart).sum::<usize>() * 100 / total[k]);
            // La réserve : un messager part, à pied, à travers ce qui se passe là.
            for camp in 0..2 {
                if ordre[camp] < 0 && choc && (rompues[camp] >= 12 || pas > 60 + (999 - osts[camp].genie as u32) / 12) {
                    let mort = total[camp] > 1500 && d.pct(11);
                    ordre[camp] = if mort { i32::MAX } else { pas as i32 + 4 + d.entre(0, 8) };
                    if mort { forts.push(Fort { quoi: Moment::MessagerTue, minute, camp: camp as u8, qui: 0, par: 0, n: c.iter().filter(|q| q.camp == camp && q.attend).map(|q| q.debout.len() as u32).sum(), lieu: 0 }); }
                }
                if ordre[camp] >= 0 && ordre[camp] <= pas as i32 && c.iter().any(|q| q.camp == camp && q.attend) {
                    let n = c.iter().filter(|q| q.camp == camp && q.attend).map(|q| q.debout.len() as u32).sum();
                    for q in c.iter_mut().filter(|q| q.camp == camp) { q.attend = false; }
                    // Un grand capitaine ne les envoie pas devant : il les envoie autour.
                    if osts[camp].genie > 860 {
                        let cote = if d.pct(50) { 1.0 } else { -1.0 };
                        let (large, fond) = (c.iter().filter(|q| q.camp != camp).map(|q| (q.x * cote) as i32).max().unwrap_or(0) as f32, c.iter().filter(|q| q.camp != camp && !q.rompue).map(|q| q.y).sum::<f32>() / c.iter().filter(|q| q.camp != camp && !q.rompue).count().max(1) as f32);
                        let sens = if camp == 0 { 1.0 } else { -1.0 };
                        for (i, q) in c.iter_mut().filter(|q| q.camp == camp && q.aile == 3).enumerate() { q.x = cote * (large + 40.0 + (i % 6) as f32 * 24.0); q.y = fond + sens * (60.0 + (i / 6) as f32 * 30.0); q.elan = 4; }
                        for q in c.iter_mut().filter(|q| q.camp != camp) { q.coeur -= 9; }
                        forts.push(Fort { quoi: Moment::ParDerriere, minute, camp: camp as u8, qui: osts[camp].chef, par: 0, n, lieu: 0 });
                    } else if n > 0 { forts.push(Fort { quoi: Moment::Reserve, minute, camp: camp as u8, qui: osts[camp].chef, par: 0, n, lieu: 0 }); }
                }
                // Une aile plie. L'autre pourrait venir.
                if osts[camp].rancune && !immobile[camp] && rompues[camp] >= 18 {
                    immobile[camp] = true;
                    let aile = if c.iter().any(|q| q.camp == camp && q.aile == 0 && q.rompue) { 2 } else { 0 };
                    let mut n = 0;
                    for q in c.iter_mut().filter(|q| q.camp == camp && q.aile == aile && !q.rompue && q.debout.len() * 10 > q.depart * 8) { q.attend = true; n += q.debout.len() as u32; }
                    if n > 0 { forts.push(Fort { quoi: Moment::AileImmobile, minute, camp: camp as u8, qui: 0, par: 0, n, lieu: aile as u16 }); }
                }
            }
            eprouver(&mut c, osts, champ, &mut d);
            for camp in 0..2 {
                for aile in 0..3u8 {
                    let v: Vec<&Compagnie> = c.iter().filter(|q| q.camp == camp && q.aile == aile).collect();
                    if !aile_dite[camp][aile as usize] && v.len() > 3 && v.iter().filter(|q| q.rompue).count() * 10 > v.len() * 7 { aile_dite[camp][aile as usize] = true; forts.push(Fort { quoi: Moment::AileRompue, minute, camp: camp as u8, qui: 0, par: 0, n: v.iter().map(|q| q.depart as u32).sum(), lieu: aile as u16 }); }
                }
                let rompus = c.iter().filter(|q| q.camp == camp && (q.rompue || q.debout.is_empty())).map(|q| q.depart).sum::<usize>() * 100 / total[camp];
                if rompus >= if chef_mort[camp] { 42 } else { 56 } && perdant.is_none() { perdant = Some(camp); }
            }
            if perdant.is_some() { break; }
        }
        pas += 1;
    }
    // La nuit tombe sur deux armées debout : celui qui a perdu le plus s'en va.
    let nuit = perdant.is_none();
    let perd = perdant.unwrap_or_else(|| { let p = [0, 1].map(|k| sorts[k].iter().filter(|s| s.sort != Sort::Vivant).count() * 1000 / total[k]); (p[1] > p[0]) as usize });
    let minute = (pas / 2) as u16;
    if !nuit { fuir(perd, &mut c, osts, champ, &mut sorts, &mut forts, minute, &mut cle.pour(99u64)); }
    if let Some(t) = temoin.as_mut() { t(pas / 2, &regarder(&c)); }
    Issue { gagnant: 1 - perd, minutes: pas / 2, sorts, forts }
}

/// Chacun avec ceux de chez lui, cent par cent ; les cavaliers aux ailes, ceux qui savent autour du chef.
fn ranger(camp: usize, ost: &Ost, champ: &Champ, c: &mut Vec<Compagnie>, d: &mut Des) {
    let v = &ost.hommes;
    let mut ordre: Vec<u32> = (0..v.len() as u32).collect();
    ordre.sort_by_key(|&i| { let h = &v[i as usize]; (h.arme == Arme::Cheval, h.sait, h.fief, h.lieu, h.id) });
    let mut lots: Vec<Vec<u32>> = vec![];
    for i in ordre {
        let h = &v[i as usize];
        let neuf = lots.last().is_none_or(|l| { let p = &v[l[0] as usize]; l.len() >= 100 || (p.arme == Arme::Cheval) != (h.arme == Arme::Cheval) || p.sait != h.sait || l.len() >= 55 && p.lieu != h.lieu });
        if neuf { lots.push(vec![i]); } else { lots.last_mut().unwrap().push(i); }
    }
    let n = lots.len();
    let sens = if camp == 0 { -1.0 } else { 1.0 };
    let talent = ost.genie / 90;
    // Sur combien de rangs de compagnies on se met : un grand capitaine étire sa ligne juste assez.
    let larges = ((n as f32 * 1.9).sqrt() as usize * 2).clamp(1, 90);
    let reserve = if n >= 8 { n * 18 / 100 } else { 0 };
    let ligne = n - reserve;
    for (k, l) in lots.into_iter().enumerate() {
        let h = &v[l[0] as usize];
        let (cheval, sait) = (h.arme == Arme::Cheval, h.sait);
        let en_reserve = k >= ligne;
        let (rang, file) = if en_reserve { (ligne / larges + 3, (k - ligne) % larges) } else { (k / larges, k % larges) };
        let combien = if en_reserve { reserve.min(larges) } else { (ligne - rang * larges).min(larges) };
        let x = (file as f32 - (combien as f32 - 1.0) / 2.0) * 24.0;
        let y = sens * (260.0 + rang as f32 * 26.0);
        let aile = if en_reserve { 3 } else if file * 3 < combien { 0 } else if file * 3 >= combien * 2 { 2 } else { 1 };
        let brave: i32 = l.iter().step_by(4).map(|&i| v[i as usize].coeur as i32).sum::<i32>() / l.len().div_ceil(4) as i32;
        let pente = if camp == 0 { champ.pente } else { -champ.pente };
        let tire = l.iter().step_by(5).map(|&i| v[i as usize].arme.portee().0).fold(0.0, f32::max);
        c.push(Compagnie { camp, x, y, aile, depart: l.len(), coeur: 20 + brave / 2 + if sait { 22 } else { 0 } + talent + ost.moral + pente * 3 + d.entre(-7, 7) + if champ.haine { 5 } else { 0 }, debout: l, cible: usize::MAX, rompue: false, cheval, tire, elan: if cheval { 3 } else { 1 }, attend: en_reserve, fatigue: 0 });
    }
}

/// Le plus proche des ennemis debout. On préfère celui qu'on a devant soi.
fn viser(c: &mut [Compagnie]) {
    let ou: Vec<(usize, f32, f32, bool)> = c.iter().map(|q| (q.camp, q.x, q.y, !q.rompue && !q.debout.is_empty())).collect();
    for q in c.iter_mut() {
        if q.rompue || q.debout.is_empty() || q.attend { q.cible = usize::MAX; continue; }
        let mut mieux = (f32::MAX, usize::MAX);
        for (j, &(camp, x, y, debout)) in ou.iter().enumerate() {
            if camp == q.camp || !debout { continue; }
            let (dx, dy) = ((x - q.x) * 1.7, y - q.y);
            let d = dx * dx + dy * dy;
            if d < mieux.0 { mieux = (d, j); }
        }
        q.cible = mieux.1;
    }
}

/// Quelqu'un tombe. Celui de derrière avance d'un pas.
fn tomber(c: &mut Compagnie, k: usize, sorts: &mut [Destin], sort: Sort, minute: u16, par: Aid) {
    let h = c.debout[k] as usize;
    (sorts[h].sort, sorts[h].minute, sorts[h].par) = (sort, minute, par);
    c.debout.swap_remove(k);
}

#[allow(clippy::too_many_arguments)]
fn frapper(c: &mut [Compagnie], k: usize, t: usize, flanc: bool, osts: [&Ost; 2], vaut: &[Vec<i16>; 2], sorts: &mut [Vec<Destin>; 2], champ: &Champ, minute: u16, d: &mut Des) {
    let (nous, eux) = (c[k].camp, c[t].camp);
    let files = FILES.min(c[k].debout.len());
    let charge = c[k].elan > 0 && c[k].cheval;
    let pente = if nous == 0 { champ.pente } else { -champ.pente };
    for f in 0..files {
        if c[t].debout.is_empty() { break; }
        let moi = c[k].debout[f] as usize;
        let cible = d.n(FILES.min(c[t].debout.len()) as u32) as usize;
        let lui = c[t].debout[cible] as usize;
        let (a, b) = (&osts[nous].hommes[moi], &osts[eux].hommes[lui]);
        let mut p = a.arme.frappe() * (100 + (vaut[nous][moi] - vaut[eux][lui]) as i32).clamp(30, 230) / 100 * (100 - b.arme.pare()).max(8) / 10;
        if flanc { p = p * 32 / 10; }
        if charge { p = if b.arme == Arme::Pique { p / 3 } else { p * 28 / 10 }; }
        // Une pique arrête un cheval, et le cheval tombe sur son cavalier.
        if a.arme == Arme::Pique && b.arme == Arme::Cheval { p *= 4; }
        p = p * (100 + pente * 7) / 100;
        if c[k].fatigue > 40 { p = p * 7 / 10; }
        if d.n(10_000) < p.max(4) as u32 {
            let qui = a.id;
            sorts[nous][moi].tues = sorts[nous][moi].tues.saturating_add(1);
            let sort = if d.pct(58) { Sort::Tue } else { Sort::Blesse };
            tomber(&mut c[t], cible, &mut sorts[eux], sort, minute, qui);
        }
    }
    let q = &mut c[k];
    q.elan = (q.elan - 1).max(0);
    q.fatigue += 1;
}

#[allow(clippy::too_many_arguments)]
fn tirer(c: &mut [Compagnie], k: usize, t: usize, osts: [&Ost; 2], vaut: &[Vec<i16>; 2], sorts: &mut [Vec<Destin>; 2], minute: u16, d: &mut Des) {
    let (nous, eux) = (c[k].camp, c[t].camp);
    for f in 0..c[k].debout.len() {
        if c[t].debout.is_empty() { break; }
        let moi = c[k].debout[f] as usize;
        let a = &osts[nous].hommes[moi];
        let (_, p) = a.arme.portee();
        if p == 0 { continue; }
        let cible = d.n(c[t].debout.len() as u32) as usize;
        let b = &osts[eux].hommes[c[t].debout[cible] as usize];
        // Une flèche glisse sur le fer ; un carreau ou une balle, non.
        let pare = if a.arme == Arme::Arc { b.arme.pare() } else { b.arme.pare() / 4 };
        if d.n(100_000) < (p * (80 + vaut[nous][moi] as i32) / 100 * (100 - pare)) as u32 {
            let qui = a.id;
            sorts[nous][moi].tues = sorts[nous][moi].tues.saturating_add(1);
            let sort = if d.pct(45) { Sort::Tue } else { Sort::Blesse };
            tomber(&mut c[t], cible, &mut sorts[eux], sort, minute, qui);
        }
    }
    c[k].fatigue += 1;
}

/// Tiendront-ils ? On regarde ses morts, et ceux d'à côté.
fn eprouver(c: &mut [Compagnie], osts: [&Ost; 2], champ: &Champ, d: &mut Des) {
    let ou: Vec<(usize, usize, f32, f32)> = c.iter().enumerate().filter(|(_, q)| q.rompue).map(|(j, q)| (j, q.camp, q.x, q.y)).collect();
    for k in 0..c.len() {
        if c[k].rompue || c[k].debout.is_empty() { continue; }
        let q = &c[k];
        let pertes = (100 - q.debout.len() * 100 / q.depart) as i32;
        let (mut pres, mut chance) = (0, 0);
        for &(j, camp, x, y) in &ou { if j != k && (x - q.x).abs() < 80.0 && (y - q.y).abs() < 110.0 { if camp == q.camp { pres += 1; } else { chance += 1; } } }
        let peur = pertes * 11 / 10 + pres * 5 + q.fatigue / 9 - chance * 4;
        if peur < q.coeur + d.entre(-10, 14) { continue; }
        // Derrière eux, il n'y a rien. Alors ils restent.
        if champ.sans_issue as usize == q.camp + 1 && d.pct(82) { continue; }
        c[k].rompue = true;
        let _ = osts;
    }
}

/// Celui qui porte le don n'en revient pas pareil : il paie en années, dans `guerre.rs`.
fn sort_de_mage(camp: usize, c: &mut [Compagnie], osts: [&Ost; 2], sorts: &mut [Vec<Destin>; 2], forts: &mut Vec<Fort>, minute: u16, d: &mut Des) {
    if forts.iter().any(|f| f.quoi == Moment::Sort && f.camp as usize == camp) { return; }
    let Some(m) = osts[camp].hommes.iter().enumerate().find(|(i, h)| h.mage && sorts[camp][*i].sort == Sort::Vivant).map(|(_, h)| h.id) else { return };
    let Some(t) = (0..c.len()).filter(|&k| c[k].camp != camp && !c[k].rompue && !c[k].debout.is_empty()).max_by_key(|&k| (c[k].debout.len(), k)) else { return };
    let (x, y) = (c[t].x, c[t].y);
    let mut n = 0;
    for q in c.iter_mut().filter(|q| q.camp != camp && !q.debout.is_empty() && (q.x - x).abs() < 40.0 && (q.y - y).abs() < 40.0) {
        for k in (0..q.debout.len()).rev() { if d.pct(46) { tomber(q, k, &mut sorts[1 - camp], Sort::Brule, minute, m); n += 1; } }
        q.coeur -= 30;
    }
    forts.push(Fort { quoi: Moment::Sort, minute, camp: camp as u8, qui: m, par: 0, n, lieu: 0 });
}

/// Une armée qui se débande. C'est là qu'on meurt le plus : de dos, dans la rivière, ou sous les autres.
#[allow(clippy::too_many_arguments)]
fn fuir(perd: usize, c: &mut [Compagnie], osts: [&Ost; 2], champ: &Champ, sorts: &mut [Vec<Destin>; 2], forts: &mut Vec<Fort>, minute: u16, d: &mut Des) {
    let gagne = 1 - perd;
    let n: usize = c.iter().filter(|q| q.camp == perd).map(|q| q.debout.len()).sum();
    forts.push(Fort { quoi: Moment::Deroute, minute, camp: perd as u8, qui: 0, par: 0, n: n as u32, lieu: 0 });
    // Ceux d'un même village, qui ne sont pas partis.
    let carre = (0..c.len()).filter(|&k| c[k].camp == perd && !c[k].rompue && c[k].debout.len() > 12).max_by_key(|&k| (c[k].coeur, k));
    // On court après celui qu'on avait en face, pas après quelqu'un à l'autre bout du champ : les chasseurs sont rangés le long de la ligne.
    let mut chasseurs: Vec<(i32, Aid)> = c.iter().filter(|q| q.camp == gagne && !q.rompue).flat_map(|q| q.debout.iter().filter(|&&h| q.cheval || h % 3 == 0).map(|&h| (q.x as i32, osts[gagne].hommes[h as usize].id))).collect();
    chasseurs.sort_unstable();
    let chasseur = |x: f32, d: &mut Des| -> Aid {
        if chasseurs.is_empty() { return 0; }
        let debut = chasseurs.partition_point(|q| q.0 < x as i32).saturating_sub(120).min(chasseurs.len().saturating_sub(240));
        d.choix(&chasseurs[debut..(debut + 240).min(chasseurs.len())]).1
    };
    let cavaliers = c.iter().filter(|q| q.camp == gagne && q.cheval && !q.rompue).map(|q| q.debout.len()).sum::<usize>();
    // Plus ils ont de chevaux, et moins il y a de bois, plus la fuite est longue.
    let acharnes = (90 + (cavaliers * 900 / n.max(1)).min(230) + if champ.haine { 120 } else { 0 } - if champ.bois { 70 } else { 0 }).max(30) as u32;
    let eau = champ.eau as usize == perd + 1;
    let coince = champ.sans_issue as usize == perd + 1;
    let presse = n > 6000 && (eau || coince);
    for (k, q) in c.iter_mut().enumerate() {
        if q.camp != perd { continue; }
        if carre == Some(k) {
            let lieu = osts[perd].hommes[q.debout[0] as usize].lieu;
            forts.push(Fort { quoi: Moment::DernierCarre, minute: minute + 20, camp: perd as u8, qui: osts[perd].hommes[q.debout[0] as usize].id, par: 0, n: q.debout.len() as u32, lieu });
            for i in (0..q.debout.len()).rev() { if d.pct(93) { let par = chasseur(q.x, d); let m = minute + d.entre(2, 40) as u16; tomber(q, i, &mut sorts[perd], Sort::Tue, m, par); } }
            continue;
        }
        q.rompue = true;
        for i in (0..q.debout.len()).rev() {
            let h = &osts[perd].hommes[q.debout[i] as usize];
            let m = minute + d.entre(1, 150) as u16;
            let lent = if h.arme == Arme::Cheval { 30 } else { 100 + (h.age as u32).saturating_sub(34) * 3 };
            if eau && d.n(1000) < 120 + if champ.boue { 90 } else { 0 } { tomber(q, i, &mut sorts[perd], Sort::Noye, m, 0); continue; }
            if presse && d.n(1000) < 60 { tomber(q, i, &mut sorts[perd], Sort::Etouffe, m, 0); continue; }
            if d.n(1000) < acharnes * lent / 100 * if coince { 2 } else { 1 } {
                let par = chasseur(q.x, d);
                if !champ.haine && d.pct(if h.sait { 52 } else { 24 }) { tomber(q, i, &mut sorts[perd], Sort::Pris, m, par); } else { tomber(q, i, &mut sorts[perd], Sort::TueEnFuyant, m, par); }
            }
        }
    }
    // Ce que chacun a fait de cette nuit-là.
    for k in 0..sorts[perd].len() { let p = sorts[perd][k]; if p.sort == Sort::TueEnFuyant && p.par != 0 { if let Ok(i) = osts[gagne].hommes.binary_search_by_key(&p.par, |h| h.id) { sorts[gagne][i].tues = sorts[gagne][i].tues.saturating_add(1); } } }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn ost(n: usize, premier: u32, sait: usize, chevaux: usize) -> Ost {
        let hommes = (0..n as u32).map(|k| Soldat { id: premier + k, lieu: (premier / 1000 + k / 130) as u16, fief: (k / 900) as u16, bras: 30 + (k * 11 % 41) as u8, coeur: 30 + (k * 17 % 41) as u8, age: 18 + (k * 7 % 30) as u8, arme: if (k as usize) < chevaux { Arme::Cheval } else if (k as usize) < sait { Arme::Epee } else if k % 6 == 0 { Arme::Arc } else { Arme::Lance }, sait: (k as usize) < sait, mage: false }).collect();
        Ost { hommes, chef: premier, genie: 300, moral: 0, rancune: false }
    }

    #[test]
    fn la_meme_bataille_se_revoit_a_l_identique() {
        let (a, b) = (ost(3000, 1, 200, 80), ost(2600, 9001, 150, 60));
        let champ = Champ { graine: 5, eau: 2, ..Champ::default() };
        let (x, y) = (mener([&a, &b], &champ, None), mener([&a, &b], &champ, Some(&mut |_, _| {})));
        assert_eq!((x.gagnant, x.minutes, &x.sorts), (y.gagnant, y.minutes, &y.sorts));
        assert_ne!(x.sorts, mener([&a, &b], &Champ { graine: 6, ..champ }, None).sorts);
    }

    #[test]
    fn le_vaincu_meurt_en_fuyant_et_le_nombre_compte() {
        let (mut gagne, mut perte_v, mut perte_p) = (0, 0, 0);
        for g in 0..40 {
            let (a, b) = (ost(2400, 1, 200, 60), ost(1500, 9001, 120, 40));
            let r = mener([&a, &b], &Champ { graine: g, ..Champ::default() }, None);
            gagne += (r.gagnant == 0) as i32;
            let morts = |k: usize| r.compter(k, Sort::mort) * 1000 / if k == 0 { 2400 } else { 1500 };
            perte_v += morts(r.gagnant); perte_p += morts(1 - r.gagnant);
            // Personne n'est frappé par un mort de la veille, ni par quelqu'un de son camp.
            for (k, o) in [&a, &b].iter().enumerate() { for (h, s) in o.hommes.iter().zip(&r.sorts[k]) { assert!(s.par == 0 || (s.par >= 9001) == (h.id < 9001)); } }
        }
        assert!(gagne >= 31, "le plus nombreux ne gagne que {gagne} fois sur 40");
        assert!(perte_v / 40 < 200 && perte_p > perte_v * 2, "{perte_v} {perte_p}");
    }
}
