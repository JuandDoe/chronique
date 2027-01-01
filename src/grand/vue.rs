//! Ce que la page reçoit pour dessiner mille ans : les lieux, les pays, les armées, les malheurs, en colonnes de nombres. Les phrases, elle les demandera une à une.
//!
//! Repères : `Paquet` range des colonnes derrière une table en JSON ; `Terre::vue()` les remplit. `voisinages()` dit quels villages se partagent chaque case, `teintes()` donne à chaque pays une couleur que ses voisins n'ont pas.

use super::ames::DEBARQUEMENT;
use super::des::grille;
use super::evts::{Genre, NULLE_PART};
use super::fiefs::Fid;
use super::{Terre, PAS};
use std::collections::BTreeMap;

/// Une chaîne, comme JSON la veut.
pub fn js(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), '<' => o.push_str("\\u003c"), c if (c as u32) < 32 => o.push(' '), c => o.push(c) } }
    o.push('"');
    o
}
pub fn liste<T>(v: impl IntoIterator<Item = T>, f: impl Fn(T) -> String) -> String { format!("[{}]", v.into_iter().map(f).collect::<Vec<_>>().join(",")) }

/// Des colonnes, et une table qui dit où chacune commence. La page les lit sans rien convertir.
#[derive(Default)]
pub struct Paquet { tete: Vec<String>, v: Vec<u8> }
impl Paquet {
    pub fn dire(&mut self, cle: &str, json: String) { self.tete.push(format!("{}:{json}", js(cle))); }
    fn poser(&mut self, nom: &str, genre: &str, n: usize, v: impl Iterator<Item = u8>) {
        while !self.v.len().is_multiple_of(4) { self.v.push(0); }
        self.tete.push(format!("{}:{{\"t\":\"{genre}\",\"o\":{},\"n\":{n}}}", js(nom), self.v.len()));
        self.v.extend(v);
    }
    pub fn octets(&mut self, nom: &str, v: Vec<u8>) { self.poser(nom, "u8", v.len(), v.into_iter()); }
    pub fn courts(&mut self, nom: &str, v: Vec<u16>) { self.poser(nom, "u16", v.len(), v.iter().flat_map(|x| x.to_le_bytes())); }
    pub fn signes(&mut self, nom: &str, v: Vec<i16>) { self.poser(nom, "i16", v.len(), v.iter().flat_map(|x| x.to_le_bytes())); }
    pub fn longs(&mut self, nom: &str, v: Vec<u32>) { self.poser(nom, "u32", v.len(), v.iter().flat_map(|x| x.to_le_bytes())); }
    /// La longueur de la table, la table, puis les colonnes.
    pub fn finir(self) -> Vec<u8> {
        let mut t = format!("{{{}}}", self.tete.join(","));
        while !t.len().is_multiple_of(4) { t.push(' '); }
        let mut o = (t.len() as u32).to_le_bytes().to_vec();
        o.extend(t.as_bytes());
        o.extend(self.v);
        o
    }
}

/// Combien de villages peuvent se disputer une case, au fil des siècles.
const CANDIDATS: usize = 8;
/// Combien de couleurs la page connaît.
pub const TEINTES: usize = 16;

/// De combien de kilomètres une ville déborde sur ses voisins : la page compte pareil (`partage()` dans `terre.js`).
fn portee(gens: u32) -> f32 { ((gens as f32).sqrt() * 0.028).min(4.2) }

impl Terre {
    /// Pour chaque case, les villages qui l'ont tenue un jour. À chaque compte, les trois plus proches votent : un village mort depuis longtemps ne prend la place de personne.
    fn voisinages(&self) -> Vec<u16> {
        let c = &self.carte;
        let mut ici: Vec<Vec<u16>> = vec![vec![]; c.cases.len()];
        for (k, l) in self.lieux.iter().enumerate() { ici[l.case as usize].push(k as u16); }
        let v: Vec<[u16; CANDIDATS]> = grille(c.l, c.h, |x, y| {
            let i = y * c.l + x;
            let mut r = [NULLE_PART; CANDIDATS];
            // Une case de mer peut porter un bout de plage.
            if !c.cases[i].terre() && !self.alentour(i, 1).any(|j| c.cases[j].terre()) { return r; }
            // Une case a un milieu et quatre coins : chacun peut être plus près d'un autre village.
            let pres: Vec<([f32; 5], u16)> = self.alentour(i, 6).flat_map(|j| ici[j].iter().map(move |&k| (j, k))).map(|(j, k)| {
                let (a, b) = c.ou(j);
                let (dx, dy) = ((a - x as i32) as f32, (b - y as i32) as f32);
                ([(0.0, 0.0), (0.5, 0.5), (-0.5, 0.5), (0.5, -0.5), (-0.5, -0.5)].map(|(u, v)| ((dx + u) * (dx + u) + (dy + v) * (dy + v)).sqrt() * PAS as f32), k)
            }).collect();
            let mut voix = vec![0u32; pres.len()];
            for t in &self.annales.cliches {
                let mut tete = [[(f32::MAX, usize::MAX); 3]; 5];
                for (j, (d, l)) in pres.iter().enumerate() {
                    let g = t.gens.get(*l as usize).copied().unwrap_or(0);
                    if g == 0 { continue; }
                    let p = portee(g);
                    for (d, tete) in d.iter().zip(&mut tete) { let mut lui = (d - p, j); for x in tete.iter_mut() { if lui.0 < x.0 { std::mem::swap(x, &mut lui); } } }
                }
                for tete in tete { for ((_, j), n) in tete.into_iter().zip([6, 2, 1]) { if j != usize::MAX { voix[j] += n; } } }
            }
            let mut v: Vec<(u32, u16)> = voix.into_iter().zip(&pres).filter(|x| x.0 > 0).map(|(n, x)| (n, x.1)).collect();
            v.sort_unstable_by_key(|&(n, k)| (std::cmp::Reverse(n), k));
            for (a, b) in r.iter_mut().zip(v) { *a = b.1; }
            r
        });
        v.into_iter().flatten().collect()
    }

    /// Une couleur par pays, différente de celles de ses voisins de tous les siècles : ceux qui comptent le plus choisissent d'abord.
    pub fn teintes(&self) -> Vec<u8> {
        let mut bords: BTreeMap<(u16, u16), u32> = BTreeMap::new();
        let mut poids = vec![0u64; self.fiefs.len()];
        // Les voisins d'un lieu mort ne sont plus notés : on les retrouve sur la carte.
        let pres: Vec<Vec<usize>> = { let mut ici: BTreeMap<usize, Vec<usize>> = BTreeMap::new(); for (k, l) in self.lieux.iter().enumerate() { ici.entry(l.case as usize).or_default().push(k); } (0..self.lieux.len()).map(|k| self.alentour(self.lieux[k].case as usize, 5).flat_map(|i| ici.get(&i).into_iter().flatten().copied()).filter(|&j| j < k).take(8).collect()).collect() };
        for c in &self.annales.cliches {
            let t = self.terres_en(c.date);
            for (l, &a) in t.iter().enumerate() {
                if a == NULLE_PART { continue; }
                poids[a as usize] += c.gens.get(l).copied().unwrap_or(0) as u64 + 1;
                for &j in &pres[l] { let b = t[j]; if b != NULLE_PART && b != a { *bords.entry((a.min(b), a.max(b))).or_default() += 1; } }
            }
        }
        let mut voisins: Vec<Vec<(u16, u32)>> = vec![vec![]; self.fiefs.len()];
        for (&(a, b), &n) in &bords { voisins[a as usize].push((b, n)); voisins[b as usize].push((a, n)); }
        let mut ordre: Vec<usize> = (0..self.fiefs.len()).collect();
        ordre.sort_by_key(|&f| (std::cmp::Reverse(poids[f]), f));
        let mut teinte = vec![u8::MAX; self.fiefs.len()];
        for f in ordre {
            let mut gene = [0u64; TEINTES];
            for &(g, n) in &voisins[f] { if teinte[g as usize] != u8::MAX { gene[teinte[g as usize] as usize] += n as u64 * 1000; } }
            // À gêne égale, chacun commence ailleurs : sinon tout le monde serait rouge.
            let d = super::des::brasser(self.graine ^ self.cle_fief(f)) as usize % TEINTES;
            teinte[f] = (0..TEINTES).map(|k| (k + d) % TEINTES).min_by_key(|&k| gene[k]).unwrap() as u8;
        }
        teinte
    }

    /// Tout ce que la page doit savoir pour dessiner.
    pub fn vue(&self) -> Vec<u8> {
        let mut p = Paquet::default();
        let (c, a) = (&self.carte, &self.annales);
        p.dire("graine", self.graine.to_string());
        p.dire("taille", js(&self.taille.nom()));
        // En mois par seconde : le pas initial de celui qui regarde, choisi à la naissance du monde.
        p.dire("rythme", self.rythme.to_string());
        // La graine peut dépasser les entiers exacts du navigateur. Les jours effacés distinguent deux mondes de même graine.
        p.dire("carnet", js(&format!("{}-{}-{:?}", self.taille.nom(), self.graine, self.interdits)));
        p.dire("l", c.relief.l.to_string());
        p.dire("h", c.relief.h.to_string());
        p.dire("pas", PAS.to_string());
        p.dire("debut", DEBARQUEMENT.to_string());
        p.dire("fin", self.date.to_string());
        p.dire("nes", (self.registre.suivant() - 1).to_string());
        p.dire("noms_lieux", liste(&self.lieux, |l| js(&l.nom)));
        p.dire("noms_pays", liste(&a.noms, |n| js(n)));
        p.dire("genres", liste(Genre::TOUS, |g| js(&format!("{g:?}"))));
        p.dire("peuples", liste(&self.peuples, |q| format!("[{},{},{}]", js(&q.nom), q.ne, q.berceau)));
        // Les lieux.
        let ou: Vec<(i32, i32)> = (0..self.lieux.len()).map(|l| self.point(l)).collect();
        p.courts("lx", ou.iter().map(|p| p.0 as u16).collect());
        p.courts("ly", ou.iter().map(|p| p.1 as u16).collect());
        p.courts("fonde", self.lieux.iter().map(|l| l.fonde as u16).collect());
        p.courts("mort", self.lieux.iter().map(|l| l.mort.map_or(u16::MAX, |m| m as u16)).collect());
        p.octets("genre_lieu", self.lieux.iter().map(|l| l.port as u8 | (c.cases[l.case as usize].cote as u8) << 1).collect());
        p.courts("peuple", self.lieux.iter().map(|l| l.peuple).collect());
        // Les terres et les pays.
        p.courts("t_date", a.terres.iter().map(|t| t.0 as u16).collect());
        p.courts("t_lieu", a.terres.iter().map(|t| t.1).collect());
        p.courts("t_tete", a.terres.iter().map(|t| t.2).collect());
        p.courts("p_date", a.pays.iter().map(|t| t.date as u16).collect());
        p.courts("p_fief", a.pays.iter().map(|t| t.fief).collect());
        p.longs("p_nom", a.pays.iter().map(|t| t.nom).collect());
        p.octets("p_titre", a.pays.iter().map(|t| t.titre as u8).collect());
        p.courts("p_tete", a.pays.iter().map(|t| t.tete).collect());
        p.longs("p_seigneur", a.pays.iter().map(|t| t.seigneur).collect());
        p.courts("siege", self.fiefs.iter().map(|f| f.siege).collect());
        p.octets("teinte", self.teintes());
        // Les gens, tous les dix ans. Une ville de plus de soixante mille habitants se note soixante mille : sur la carte, c'est la même tache. Le total, lui, est juste, et compte le dernier jour ceux qui marchent avec une armée.
        p.longs("c_tous", a.cliches.iter().map(|k| if k.date == self.date { self.population() as u32 } else { k.gens.iter().sum() }).collect());
        p.courts("c_date", a.cliches.iter().map(|k| k.date as u16).collect());
        let n = self.lieux.len();
        p.courts("c_gens", a.cliches.iter().flat_map(|k| (0..n).map(|l| k.gens.get(l).copied().unwrap_or(0).min(60_000) as u16)).collect());
        // Ce qui passe.
        p.longs("m_evt", a.marches.iter().map(|m| m.evt).collect());
        p.longs("m_quand", a.marches.iter().map(|m| m.quand).collect());
        p.courts("m_ou", a.marches.iter().map(|m| m.ou).collect());
        p.longs("m_hommes", a.marches.iter().map(|m| m.hommes).collect());
        p.courts("m_fief", a.marches.iter().map(|m| self.evts[m.evt as usize].trones[0]).collect());
        p.octets("m_sorte", a.marches.iter().map(|m| self.evts[m.evt as usize].genre as u8).collect());
        let g = self.sieges();
        p.longs("g_evt", g.iter().map(|s| s.0).collect());
        p.courts("g_lieu", g.iter().map(|s| s.1).collect());
        p.courts("g_de", g.iter().map(|s| s.2 as u16).collect());
        p.courts("g_a", g.iter().map(|s| s.3 as u16).collect());
        p.longs("x_evt", a.touches.iter().map(|m| m.evt).collect());
        p.courts("x_date", a.touches.iter().map(|m| m.date as u16).collect());
        p.courts("x_lieu", a.touches.iter().map(|m| m.lieu).collect());
        p.longs("x_morts", a.touches.iter().map(|m| m.morts).collect());
        p.courts("v_date", a.verre.iter().map(|v| v.0 as u16).collect());
        p.longs("v_case", a.verre.iter().map(|v| v.1).collect());
        p.courts("q_date", a.poudre.iter().map(|v| v.0 as u16).collect());
        p.courts("q_a", a.poudre.iter().map(|v| v.1).collect());
        p.courts("q_b", a.poudre.iter().map(|v| v.2).collect());
        p.courts("q_charge", a.poudre.iter().map(|v| v.3 as u16).collect());
        // Les étincelles : un mort au bord d'un champ, puis des granges la nuit. Et qui se bat contre qui.
        let o: Vec<(usize, &super::evts::Evt)> = self.evts.iter().enumerate().filter(|(_, x)| matches!(x.genre, Genre::Querelle | Genre::Represailles)).collect();
        p.dire("affaires", liste(super::etincelles::AFFAIRES, js));
        p.longs("o_evt", o.iter().map(|x| x.0 as u32).collect());
        p.courts("o_date", o.iter().map(|x| x.1.date as u16).collect());
        p.courts("o_lieu", o.iter().map(|x| x.1.lieu).collect());
        p.courts("o_autre", o.iter().map(|x| x.1.autre).collect());
        p.courts("o_a", o.iter().map(|x| x.1.trones[0]).collect());
        p.courts("o_b", o.iter().map(|x| x.1.trones[1]).collect());
        p.octets("o_quoi", o.iter().map(|x| if x.1.genre == Genre::Querelle { x.1.n[0] } else { x.1.n[1] } as u8).collect());
        p.octets("o_morts", o.iter().map(|x| if x.1.genre == Genre::Querelle { 0 } else { x.1.n[0].min(255) as u8 }).collect());
        let w = self.fronts();
        p.courts("w_guerre", w.iter().map(|x| x.guerre).collect());
        p.courts("w_a", w.iter().map(|x| x.qui.0).collect());
        p.courts("w_b", w.iter().map(|x| x.qui.1).collect());
        p.courts("w_debut", w.iter().map(|x| x.debut as u16).collect());
        p.courts("w_fin", w.iter().map(|x| x.fin.min(u16::MAX as i32) as u16).collect());
        // Ce qui arrive : tout ce qui se verrait de loin.
        let gros: Vec<u32> = (0..self.evts.len() as u32).filter(|&e| { let x = &self.evts[e as usize]; x.poids >= 20 || self.morts_de(e) >= 40 || matches!(x.genre, Genre::Levee | Genre::Guerre) && x.n[0] >= 300 }).collect();
        let e = |f: &dyn Fn(&super::evts::Evt) -> u16| gros.iter().map(|&e| f(&self.evts[e as usize])).collect::<Vec<u16>>();
        p.longs("e_id", gros.clone());
        p.courts("e_date", e(&|x| x.date as u16));
        p.octets("e_genre", gros.iter().map(|&e| self.evts[e as usize].genre as u8).collect());
        p.octets("e_poids", gros.iter().map(|&e| self.evts[e as usize].poids).collect());
        p.courts("e_lieu", e(&|x| x.lieu));
        p.courts("e_autre", e(&|x| x.autre));
        p.courts("e_a", e(&|x| x.trones[0]));
        p.courts("e_b", e(&|x| x.trones[1]));
        p.longs("e_morts", gros.iter().map(|&e| self.morts_de(e).max(0) as u32).collect());
        p.longs("e_n", gros.iter().map(|&e| self.evts[e as usize].n[0].max(0) as u32).collect());
        // Les morts de chaque année, pour la frise.
        let mut par_an = vec![0u32; (self.an().max(1) + 1) as usize];
        for e in 0..self.evts.len() as u32 { let k = super::ames::an(self.evts[e as usize].date).max(0) as usize; if let Some(x) = par_an.get_mut(k) { *x += self.morts_de(e).max(0) as u32; } }
        p.longs("morts_an", par_an);
        // La terre, vue de loin : où finit la mer, et qui se partage chaque case.
        let z = &c.relief.z;
        p.octets("terre", (0..z.len().div_ceil(8)).map(|k| (0..8).fold(0u8, |o, b| o | ((z.get(k * 8 + b).copied().unwrap_or(-1.0) > 0.0) as u8) << b)).collect());
        p.dire("candidats", CANDIDATS.to_string());
        p.courts("cand", self.voisinages());
        p.finir()
    }

    /// Le numéro du fief dont `f` relevait à cette date.
    pub fn tete_en(&self, f: u16, d: i32) -> Fid { self.etat_en(f, d).map_or(f as Fid, |e| e.tete as Fid) }
}
