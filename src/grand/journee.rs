//! Une journée : la bataille qu'on revoit, posée sur le vrai terrain. Chaque point est quelqu'un, avec son nom, son village et la minute de sa mort.
//!
//! Repères : `Loupe::pre()` trouve où l'on s'est battu : un endroit plat près du lieu, avec la rivière du bon côté s'il en faut une. `Loupe::journee()` rejoue la bataille et donne tout en colonnes à `web/bataille.js`. `Loupe::rangs()` fait la page de ceux qu'on peut suivre des yeux. Dans le pré, `x` court le long de la ligne et `y` va du premier camp vers le second, en mètres.

use super::ames::*;
use super::bataille::Bataille;
use super::des::Cle;
use super::dits::*;
use super::evts::{Eid, Genre};
use super::fiches::{ans, enumerer, Fiche};
use super::loupe::Loupe;
use super::melee::{Sort, Vue};
use super::traces::Traces;
use super::vue::{js, liste, Paquet};
use std::collections::BTreeMap;

type P = [f32; 2];
fn unite(a: P) -> P { let l = (a[0] * a[0] + a[1] * a[1]).sqrt().max(1e-6); [a[0] / l, a[1] / l] }

/// Tous les combien de mètres on dit où est la rive.
const RIVE: i32 = 40;

/// Le pré : son milieu en kilomètres, et la direction du premier camp vers le second.
pub struct Pre {
    pub x: f32,
    pub y: f32,
    pub vers: P,
    /// La rivière dans le dos d'un des deux : à quelle distance, de deux kilomètres à gauche à deux kilomètres à droite.
    pub rive: Vec<i16>,
    /// La moitié de sa largeur.
    pub large: f32,
}

impl Loupe {
    /// Où l'on s'est battu. Le moteur a dit « près d'Orval, le dos à la rivière » ; on cherche l'endroit qui y ressemble le plus.
    pub fn pre(&self, tr: &Traces, b: &Bataille) -> Pre {
        let t = &self.t;
        let (r, lac) = (&t.carte.relief, &t.carte.eaux.lac);
        let date = t.evts[b.evt as usize].date;
        let l = b.lieu as usize;
        let (lx, ly) = t.point(l);
        let ici = |x: f32, y: f32| (y.clamp(0.0, r.h as f32 - 1.0) as usize) * r.l + x.clamp(0.0, r.l as f32 - 1.0) as usize;
        let sec = |x: f32, y: f32| r.z[ici(x, y)] > 2.0 && lac[ici(x, y)] == 0;
        let penche = |x: f32, y: f32| [(r.z[ici(x + 1.0, y)] - r.z[ici(x - 1.0, y)]) / 2.0, (r.z[ici(x, y + 1.0)] - r.z[ici(x, y - 1.0)]) / 2.0];
        let mut d = Cle::new(t.graine, "pré", 0).pour(t.cle_evt(b.evt));
        // Il faut sortir de la ville, et de la place pour les deux lignes.
        let hommes: u32 = b.camps.iter().map(|c| c.hommes).max().unwrap_or(0);
        let demi = ((hommes as f32 / 90.0 * 1.9).sqrt() * 24.0 / 1000.0).min(1.1);
        let ville = 0.35 + (t.gens_en(l, date) as f32).sqrt() * 0.0075;
        let eaux = tr.eau_autour((lx, ly));
        // Les autres villages : on ne se bat pas dans une cour.
        let autres: Vec<P> = t.alentour(t.lieux[l].case as usize, 2).flat_map(|i| { let k = t.tenu[i]; (k > 0 && k as usize != l + 1).then(|| k as usize - 1) }).map(|k| { let (x, y) = t.point(k); [x as f32, y as f32] }).collect();
        let peine = |x: f32, y: f32, riviere: bool| -> f32 {
            if ![(0.0, 0.0), (demi, 0.0), (-demi, 0.0), (0.0, demi), (0.0, -demi)].iter().all(|&(a, b)| sec(x + a, y + b)) { return f32::MAX; }
            let g = penche(x, y);
            let mut p = (g[0] * g[0] + g[1] * g[1]).sqrt() / 45.0;
            let (u, v) = (x - lx as f32, y - ly as f32);
            let loin = (u * u + v * v).sqrt() - ville - demi;
            p += if loin < 0.15 { 4.0 * (0.15 - loin) } else { loin * 0.5 };
            for a in &autres { let k = ((a[0] - x) * (a[0] - x) + (a[1] - y) * (a[1] - y)).sqrt(); if k < demi + 0.7 { p += 2.0; } }
            // Une rivière ne coupe pas la ligne en deux.
            let garde = if riviere { 330.0 } else { 500.0 + demi * 300.0 };
            if eaux.iter().flatten().any(|q| { let (a, b) = (q[0] - u * 1000.0, q[1] - v * 1000.0); a * a + b * b < garde * garde }) { p += 1.5; }
            p
        };
        let mut mieux: (f32, P, P) = (f32::MAX, [lx as f32, ly as f32], [0.0, 1.0]);
        if b.champ.eau != 0 {
            for v in &eaux { for w in v.windows(3).step_by(2) {
                let n = unite([w[0][1] - w[2][1], w[2][0] - w[0][0]]);
                for s in [1.0, -1.0] {
                    let recul = 0.62 + w[1][2] / 1000.0;
                    let c = [lx as f32 + w[1][0] / 1000.0 + n[0] * s * recul, ly as f32 + w[1][1] / 1000.0 + n[1] * s * recul];
                    let p = peine(c[0], c[1], true) + d.f() * 0.2;
                    // Vers le second camp : vers la rivière si c'est lui qui l'a dans le dos.
                    let k = if b.champ.eau == 2 { -s } else { s };
                    if p < mieux.0 { mieux = (p, c, [n[0] * k, n[1] * k]); }
                }
            } }
        }
        if mieux.0 == f32::MAX {
            for _ in 0..260 {
                let u = unite([d.f() - 0.5, d.f() - 0.5]);
                let k = ville + demi + 0.2 + d.f() * 2.2;
                let c = [lx as f32 + u[0] * k, ly as f32 + u[1] * k];
                let p = peine(c[0], c[1], false) + d.f() * 0.2;
                if p >= mieux.0 { continue; }
                let g = penche(c[0], c[1]);
                let vers = match b.champ.sans_issue { 1 => u, 2 => [-u[0], -u[1]], _ if b.champ.pente != 0 && g[0] * g[0] + g[1] * g[1] > 9.0 => { let s = if b.champ.pente > 0 { -1.0 } else { 1.0 }; unite([g[0] * s, g[1] * s]) } _ => unite([d.f() - 0.5, d.f() - 0.5]) };
                mieux = (p, c, vers);
            }
        }
        let (_, c, vers) = mieux;
        let (mut rive, mut large) = (vec![], 0.0f32);
        if b.champ.eau != 0 {
            let cote = if b.champ.eau == 2 { 1.0 } else { -1.0 };
            // Chaque bout de rivière, vu du pré.
            let vu: Vec<Vec<[f32; 3]>> = eaux.iter().map(|v| v.iter().map(|q| { let (a, b) = (q[0] - (c[0] - lx as f32) * 1000.0, q[1] - (c[1] - ly as f32) * 1000.0); [a * -vers[1] + b * vers[0], a * vers[0] + b * vers[1], q[2]] }).collect()).collect();
            for x in (-2000 / RIVE..=2000 / RIVE).map(|k| (k * RIVE) as f32) {
                let mut y = f32::MAX;
                for w in vu.iter().flat_map(|v| v.windows(2)) {
                    if (w[0][0] - x) * (w[1][0] - x) > 0.0 || w[0][0] == w[1][0] { continue; }
                    let k = (x - w[0][0]) / (w[1][0] - w[0][0]);
                    let q = (w[0][1] + (w[1][1] - w[0][1]) * k) * cote;
                    if q > 340.0 && q < y { y = q; large = large.max(w[0][2]); }
                }
                rive.push(if y < 6000.0 { (y * cote) as i16 } else { i16::MAX });
            }
            if rive.iter().filter(|&&y| y != i16::MAX).count() < 12 { rive.clear(); }
        }
        Pre { x: c[0], y: c[1], vers, rive, large }
    }

    /// Toute la journée, en colonnes : les compagnies toutes les deux minutes, et le sort de chacun.
    pub fn journee(&self, tr: &Traces, e: Eid) -> Option<Vec<u8>> {
        let t = &self.t;
        let b = self.bataille(e)?;
        let date = t.evts[e as usize].date;
        let mut lots: Vec<(u8, u8, bool, Vec<u32>)> = vec![];
        let (mut minutes, mut x, mut y, mut etat, mut cible) = (vec![], vec![], vec![], vec![], vec![]);
        let mut voir = |m: u32, v: &[Vue]| {
            if lots.is_empty() { lots = v.iter().map(|q| (q.camp, q.aile, q.cheval, q.debout.to_vec())).collect(); }
            minutes.push(m as u16);
            for q in v { x.push((q.x * 2.0) as i16); y.push((q.y * 2.0).clamp(-32_000.0, 32_000.0) as i16); etat.push(q.rompue as u8 | (q.attend as u8) << 1 | (q.tire as u8) << 2); cible.push(q.cible.map_or(u16::MAX, |k| k as u16)); }
        };
        let issue = b.rejouer(Some(&mut voir))?;
        let pre = self.pre(tr, b);
        let mut p = Paquet::default();
        p.dire("evt", e.to_string());
        p.dire("lieu", b.lieu.to_string());
        p.dire("date", date.to_string());
        p.dire("fin", issue.minutes.to_string());
        p.dire("gagnant", b.gagnant.to_string());
        p.dire("ou", format!("[{},{}]", pre.x, pre.y));
        p.dire("vers", format!("[{},{}]", pre.vers[0], pre.vers[1]));
        p.dire("eau", if pre.rive.is_empty() { "0".into() } else { b.champ.eau.to_string() });
        p.dire("large", pre.large.to_string());
        p.dire("pas_rive", RIVE.to_string());
        p.dire("camps", liste(&b.camps, |c| format!("[{},{},{},{}]", js(&clair(&t.jf_en(c.tete, date))), c.tete, c.chef, c.hommes)));
        p.dire("forts", liste(&b.forts, |m| format!("[{},{},{},{},{},{}]", m.minute, m.camp, m.quoi as u8, m.n, m.qui, js(&majuscule(&self.dire_le_moment(b, m))))));
        let tous: Vec<(usize, u32)> = lots.iter().flat_map(|c| c.3.iter().map(|&h| (c.0 as usize, h))).collect();
        let homme = |&(c, h): &(usize, u32)| &b.camps[c].liste[h as usize];
        let sort = |&(c, h): &(usize, u32)| &issue.sorts[c][h as usize];
        p.dire("noms", js(&tous.iter().map(|h| t.nom(homme(h).id)).collect::<Vec<_>>().join("|")));
        p.signes("rive", pre.rive);
        p.octets("c_camp", lots.iter().map(|c| c.0).collect());
        p.octets("c_aile", lots.iter().map(|c| c.1).collect());
        p.octets("c_cheval", lots.iter().map(|c| c.2 as u8).collect());
        p.courts("c_n", lots.iter().map(|c| c.3.len() as u16).collect());
        // Sous quelle bannière elle marche : celle de son pays, même chez un allié.
        p.courts("c_fief", lots.iter().map(|c| { let f = b.camps[c.0 as usize].liste[c.3[0] as usize].fief; t.etat_en(f, date).map_or(f, |e| e.tete) }).collect());
        p.courts("minutes", minutes);
        p.signes("v_x", x);
        p.signes("v_y", y);
        p.octets("v_etat", etat);
        p.courts("v_cible", cible);
        p.longs("h_id", tous.iter().map(|h| homme(h).id).collect());
        p.octets("h_arme", tous.iter().map(|h| { let x = homme(h); x.arme as u8 | (x.sait as u8) << 4 | (x.mage as u8) << 5 }).collect());
        p.octets("h_age", tous.iter().map(|h| homme(h).age).collect());
        p.courts("h_lieu", tous.iter().map(|h| homme(h).lieu).collect());
        p.octets("h_sort", tous.iter().map(|h| sort(h).sort as u8).collect());
        p.courts("h_min", tous.iter().map(|h| if sort(h).sort == Sort::Vivant { u16::MAX } else { sort(h).minute }).collect());
        p.longs("h_par", tous.iter().map(|h| sort(h).par).collect());
        p.octets("h_tues", tous.iter().map(|h| sort(h).tues).collect());
        Some(p.finir())
    }

    /// Ceux qu'on peut suivre des yeux : un roi, un gamin, deux frères, le dernier debout.
    pub fn rangs(&self, e: Eid) -> Option<Fiche> {
        let t = &self.t;
        let b = self.bataille(e)?;
        let issue = b.rejouer(None)?;
        let x = &t.evts[e as usize];
        let mut f = Fiche::new(format!("La bataille {}", clair(&t.de_l(x.lieu))), en_toutes_lettres(x.date));
        let tous: BTreeMap<Aid, (usize, usize)> = (0..2).flat_map(|c| b.camps[c].liste.iter().enumerate().map(move |(i, h)| (h.id, (c, i)))).collect();
        let h = |p: Aid| { let (c, i) = tous[&p]; &b.camps[c].liste[i] };
        let sort = |p: Aid| { let (c, i) = tous[&p]; issue.sorts[c][i] };
        let dire = |p: Aid| { let s = sort(p); let m = ordinal(s.minute.max(1) as i32); match s.sort {
            Sort::Vivant => "en sort debout".to_string(), Sort::Tue => format!("tombe à la {m} minute"), Sort::Blesse => format!("tombe à la {m} minute, et respire encore"), Sort::TueEnFuyant => format!("meurt de dos, à la {m} minute"),
            Sort::Noye => format!("se noie à la {m} minute"), Sort::Etouffe => format!("meurt sous les autres, à la {m} minute"), Sort::Pris => format!("est pris à la {m} minute"), Sort::Brule => format!("brûle à la {m} minute") } };
        let villages: BTreeMap<u16, (u32, u32)> = tous.keys().fold(BTreeMap::new(), |mut m, &p| { let v: &mut (u32, u32) = m.entry(h(p).lieu).or_default(); v.0 += 1; v.1 += sort(p).sort.mort() as u32; m });
        f.fort(format!("{} hommes, de {} villages. Chaque point est quelqu'un.", milliers(tous.len() as i64), milliers(villages.len() as i64)));
        let mut v: Vec<String> = vec![];
        // Les pays qui marchaient avec celui qui mène.
        for (k, c) in b.camps.iter().enumerate() {
            let mut pays: BTreeMap<u16, u32> = BTreeMap::new();
            for h in &c.liste { *pays.entry(t.etat_en(h.fief, x.date).map_or(h.fief, |e| e.tete)).or_default() += 1; }
            pays.remove(&c.tete);
            let mut pays: Vec<(u32, u16)> = pays.into_iter().map(|(f, n)| (n, f)).filter(|p| p.0 > 60).collect();
            pays.sort_unstable_by(|a, b| b.cmp(a));
            let reste = pays.len().saturating_sub(4);
            let mut noms: Vec<String> = pays.iter().take(4).map(|p| format!("{} ({} hommes)", t.jf_en(p.1, x.date), milliers(p.0 as i64))).collect();
            if reste > 0 { noms.push(format!("{} autres bannières", lettres(reste as i32))); }
            if !noms.is_empty() { v.push(format!("{} {} : {}.", if k == b.gagnant as usize { "Chez le vainqueur, avec" } else { "Chez le vaincu, avec" }, t.jf_en(c.tete, x.date), enumerer(&noms))); }
        }
        for c in &b.camps { if tous.contains_key(&c.chef) { v.push(format!("{} mène {} hommes, et {}.", t.jp(c.chef), milliers(c.hommes as i64), dire(c.chef))); } }
        if b.coups > 2 && tous.contains_key(&b.heros) { v.push(format!("{}, {}, {}, en tue {} et {}.", t.jp(b.heros), ans(h(b.heros).age as i32), t.de_l(h(b.heros).lieu), lettres(b.coups as i32), dire(b.heros))); }
        // Ceux d'une même famille.
        let vies: BTreeMap<Aid, (Aid, Aid)> = tous.keys().filter_map(|&p| t.registre.vie(p).map(|v| (p, (v.mere, v.pere)))).collect();
        let mut meres: BTreeMap<Aid, Vec<Aid>> = BTreeMap::new();
        for (&p, &(mere, _)) in &vies { if mere != 0 { meres.entry(mere).or_default().push(p); } }
        let peres: Vec<(Aid, Aid)> = vies.iter().filter(|(_, v)| tous.contains_key(&v.1)).map(|(&p, v)| (v.1, p)).collect();
        if let Some(v2) = meres.values().max_by_key(|v| (v.len(), v.iter().filter(|&&p| sort(p).sort.mort()).count(), v[0])).filter(|v| v.len() > 2) {
            let n = v2.iter().filter(|&&p| !sort(p).sort.mort()).count();
            v.push(format!("{} frères {} : {}. {}", majuscule(&lettres(v2.len() as i32)), t.de_l(h(v2[0]).lieu), enumerer(&v2.iter().map(|&p| t.jp(p)).collect::<Vec<_>>()), match n { 0 => "Aucun ne rentrera.".into(), n if n == v2.len() => "Tous rentreront.".into(), 1 => "Un seul rentrera.".into(), n => format!("{} rentreront.", majuscule(&lettres(n as i32))) }));
        }
        let ennemis: Vec<(Aid, Aid)> = meres.values().filter_map(|v| { let a = v.iter().find(|&&p| tous[&p].0 == 0)?; let b = v.iter().find(|&&p| tous[&p].0 == 1)?; Some((*a, *b)) }).collect();
        if let Some(&(p, q)) = ennemis.iter().max_by_key(|x| (sort(x.0).par == x.1 || sort(x.1).par == x.0, sort(x.0).sort.mort() as u8 + sort(x.1).sort.mort() as u8, x.0)) {
            v.push(format!("{} et {} ont la même mère, et pas la même bannière.{} Le premier {}, le second {}.", t.jp(p), t.jp(q), if ennemis.len() > 1 { format!(" {} familles sont dans ce cas.", majuscule(&lettres(ennemis.len() as i32))) } else { String::new() }, dire(p), dire(q)));
        }
        if let Some(&(p, q)) = peres.iter().max_by_key(|x| (sort(x.0).sort.mort() && sort(x.1).sort.mort(), x.1)) { v.push(format!("{} est venu avec son fils {}, qui a {}. Le père {}. Le fils {}.", t.jp(p), t.jp(q), ans(h(q).age as i32), dire(p), dire(q))); }
        // Les bouts de la chaîne.
        let jeune = tous.keys().copied().min_by_key(|&p| (h(p).age, p))?;
        let vieux = tous.keys().copied().max_by_key(|&p| (h(p).age, p))?;
        v.push(format!("Le plus jeune, {}, a {}. Il {}.", t.jp(jeune), ans(h(jeune).age as i32), dire(jeune)));
        v.push(format!("Le plus vieux, {}, en a {}. Il {}.", t.jp(vieux), lettres(h(vieux).age as i32), dire(vieux)));
        let morts = || tous.keys().copied().filter(|&p| sort(p).sort.mort());
        if let Some(p) = morts().min_by_key(|&p| (sort(p).minute, p)) { v.push(format!("{} est le premier à tomber. Il venait {}.", t.jp(p), t.de_l(h(p).lieu))); }
        if let Some(p) = morts().max_by_key(|&p| (sort(p).minute, p)) { v.push(format!("{} est le dernier. Tout était fini depuis {} minutes.", t.jp(p), lettres(sort(p).minute as i32 - issue.minutes as i32))); }
        if let Some(p) = tous.keys().copied().find(|&p| h(p).mage) { v.push(format!("{} porte le don, et {}.", t.jp(p), dire(p))); }
        // Ceux dont on parlera plus tard, et que personne ne regarde ce jour-là.
        let apres: Vec<(Aid, Eid)> = t.figures.keys().filter(|p| tous.contains_key(p) && !b.camps.iter().any(|c| c.chef == **p)).filter_map(|&p| self.traces(p).find(|&k| k > e && matches!(t.evts[k as usize].genre, Genre::Couronne | Genre::Empire | Genre::Genie | Genre::Culte | Genre::RoiDesGueux | Genre::Usurpation) && t.evts[k as usize].qui[0] == p).map(|k| (p, k))).collect();
        for &(p, k) in apres.iter().take(3) {
            let quand = match (t.evts[k as usize].date - x.date) / 12 { 0 => "Avant l'hiver".to_string(), 1 => "Un an plus tard".into(), n => format!("{} ans plus tard", majuscule(&lettres(n))) };
            v.push(format!("{}, {}, est dans la ligne. {quand} : {}", t.jp(p), ans(h(p).age as i32), minuscule(&t.dire(k))));
        }
        if let Some((&l, &(n, m))) = villages.iter().max_by_key(|(&l, v)| (v.1, l)) { if m > 3 { v.push(format!("{} a envoyé {} hommes. {} ne rentreront pas.", t.jl(l), lettres(n as i32), majuscule(&lettres(m as i32)))); } }
        f.liste("À suivre des yeux", v);
        (f.lieu, f.date) = (Some(x.lieu), Some(x.date));
        Some(f)
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    #[test]
    fn la_journee_qu_on_revoit_est_celle_qui_a_eu_lieu() {
        let mut t = Terre::creer(1, Taille::Royaume, None).unwrap();
        while t.batailles.iter().all(|b| b.camps[0].liste.is_empty()) { t.passer_un_an(); assert!(t.an() < 760, "personne ne s'est battu"); }
        let w = Loupe::new(t);
        let b = w.batailles.iter().find(|b| !b.camps[0].liste.is_empty()).unwrap();
        // Rejouée avec un témoin, la bataille rend les mêmes morts que ceux qu'on a enterrés.
        let mut images = 0;
        let issue = b.rejouer(Some(&mut |_, v| { images += 1; assert!(v.iter().all(|q| q.x.abs() < 6000.0)); })).unwrap();
        assert!(images > 3);
        for (c, camp) in b.camps.iter().enumerate() { assert_eq!(issue.compter(c, Sort::mort) as u32, camp.tues + camp.fuyards + camp.noyes, "camp {c}"); }
        // Le pré est au sec, près du lieu, et la page dit quelque chose de chacun.
        let tr = Traces::faire(&w);
        let p = w.pre(&tr, b);
        let (x, y) = w.point(b.lieu as usize);
        assert!((p.x - x as f32).abs() < 9.0 && (p.y - y as f32).abs() < 9.0);
        assert!((p.vers[0] * p.vers[0] + p.vers[1] * p.vers[1] - 1.0).abs() < 0.01);
        assert!(w.journee(&tr, b.evt).unwrap().len() > 20 * b.camps.iter().map(|c| c.hommes as usize).sum::<usize>());
        assert!(w.rangs(b.evt).is_some());
    }
}
