//! Les routes et les marchés : le surplus de mille villages descend vers un bourg, puis une ville, puis une cité. Personne n'a dessiné les villes ; elles sont là où les chemins se rejoignent, et elles meurent quand on les coupe.
//!
//! Repères : `Voies::tracer()` relie les lieux par terre et par eau, en dixièmes de journée ; `ranger_les_marches()` dit où chacun vend, `vendre()` fait descendre le grain et l'or une fois l'an. On ne laisse pas passer le grain de l'ennemi : c'est ainsi qu'un détroit fermé affame une ville à huit cents kilomètres.

use super::bourses::Bourse;
use super::evts::NULLE_PART;
use super::Terre;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Un chemin entre deux lieux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voie {
    pub vers: u16,
    /// En dixièmes de journée, pour une charrette ou une barque.
    pub dixiemes: u16,
    pub eau: bool,
}

#[derive(Default)]
pub struct Voies {
    pub de: Vec<Vec<Voie>>,
    /// Où chacun vend, et à combien de dixièmes de journée. `NULLE_PART` : trop loin de tout.
    pub marche: Vec<u16>,
    pub loin: Vec<u16>,
    /// Zéro pour un village, un pour un bourg, deux pour une ville, trois pour une cité.
    pub niveau: Vec<u8>,
    /// Quelque chose a changé : il faut tout revoir.
    pub vieux: bool,
}

/// Au-delà d'un mois de charrette, on ne vend plus rien.
const TROP_LOIN: u32 = 300;

impl Terre {
    pub(super) fn tracer_les_routes(&mut self) {
        let n = self.lieux.len();
        let c = &self.carte;
        let mut de: Vec<Vec<Voie>> = vec![vec![]; n];
        for (k, l) in self.lieux.iter().enumerate() {
            if !l.vivant() { continue; }
            for &(j, km) in &l.voisins {
                if (j as usize) < k && self.lieux[j as usize].voisins.iter().any(|v| v.0 as usize == k) { continue; }
                // La peine de la route : ce qu'on traverse entre les deux.
                let ((x, y), (u, v)) = (c.ou(l.case as usize), c.ou(self.lieux[j as usize].case as usize));
                let (mut peine, mut mer) = (0i32, 0);
                for s in 1..6 { let i = ((y + (v - y) * s / 6) * c.l as i32 + x + (u - x) * s / 6) as usize; if c.cases[i].mer() { mer += 1; } else { peine += c.cases[i].marche as i32; } }
                if mer > 1 { continue; }
                let peine = (peine / (5 - mer)).max(80);
                let jours = (km as i32 * peine / 100 * 10 / 28).clamp(2, 400) as u16;
                de[k].push(Voie { vers: j, dixiemes: jours, eau: false });
                de[j as usize].push(Voie { vers: k as u16, dixiemes: jours, eau: false });
            }
        }
        // Par eau : chaque goutte de mer est au port le plus proche ; deux ports dont les eaux se touchent sont voisins.
        let (l, h) = (c.l as i32, c.h as i32);
        let eau = |i: usize| c.cases[i].mer() || c.cases[i].navigable();
        let mut a: Vec<(u32, u16)> = vec![(u32::MAX, NULLE_PART); c.cases.len()];
        let mut file = BinaryHeap::new();
        for (k, v) in self.lieux.iter().enumerate() {
            if !v.vivant() || !v.port { continue; }
            let i = v.case as usize;
            if (3, k as u16) < a[i] { a[i] = (3, k as u16); file.push(Reverse((3u32, i as u32, k as u16))); }
        }
        const PAS: [(i32, i32, u32); 8] = [(1, 0, 10), (-1, 0, 10), (0, 1, 10), (0, -1, 10), (1, 1, 14), (1, -1, 14), (-1, 1, 14), (-1, -1, 14)];
        while let Some(Reverse((d, i, k))) = file.pop() {
            if a[i as usize] != (d, k) || d > 1500 { continue; }
            let (x, y) = c.ou(i as usize);
            for (u, v, p) in PAS {
                let (u, v) = (x + u, y + v);
                if u < 0 || v < 0 || u >= l || v >= h { continue; }
                let j = (v * l + u) as usize;
                if !eau(j) { continue; }
                // Une barque remonte un fleuve deux fois moins vite qu'une voile ne passe la mer.
                let d = d + if c.cases[j].mer() { p } else { p * 2 };
                if (d, k) < a[j] { a[j] = (d, k); file.push(Reverse((d, j as u32, k))); }
            }
        }
        let mut ponts: Vec<(u16, u16, u32)> = vec![];
        for y in 0..h { for x in 0..l {
            let i = (y * l + x) as usize;
            if a[i].1 == NULLE_PART { continue; }
            for (u, v) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                let (u, v) = (x + u, y + v);
                if u < 0 || u >= l || v >= h { continue; }
                let b = a[(v * l + u) as usize];
                if b.1 != NULLE_PART && b.1 != a[i].1 { ponts.push((a[i].1.min(b.1), a[i].1.max(b.1), a[i].0 + b.0 + 10)); }
            }
        } }
        ponts.sort_unstable();
        ponts.dedup_by_key(|p| (p.0, p.1));
        // Quatre kilomètres font dix ; cent kilomètres, une journée de voile.
        for (p, q, d) in ponts { let j = (d * 4 / 100 + 3).min(4000) as u16; de[p as usize].push(Voie { vers: q, dixiemes: j, eau: true }); de[q as usize].push(Voie { vers: p, dixiemes: j, eau: true }); }
        self.voies.de = de;
    }

    /// Qui vend où. Une grande ville attire de plus loin, et l'or aussi ; l'ennemi ne laisse rien passer.
    pub(super) fn ranger_les_marches(&mut self) {
        let n = self.lieux.len();
        let mut poids = vec![0i32; n];
        for (k, l) in self.lieux.iter().enumerate() { if l.vivant() { poids[k] = l.ames.len() as i32 + if l.port { 160 } else { 0 } + (self.carte.cases[l.case as usize].fleuve as i32 / 8).min(120) + (l.or / 25).min(2500) as i32; } }
        for f in &self.fiefs { if f.vit() { poids[f.siege as usize] += 260 + 220 * f.titre as i32; } }
        let mut niveau = vec![0u8; n];
        for k in 0..n {
            let p = poids[k];
            if p == 0 { continue; }
            let seul = self.voies.de.get(k).is_none_or(|v| v.iter().filter(|v| v.dixiemes < 16).all(|v| (poids[v.vers as usize], v.vers as usize) < (p, k)));
            niveau[k] = if p >= 14_000 { 3 } else if p >= 3_800 { 2 } else { (p >= 700 && seul || p >= 1600) as u8 };
        }
        (self.voies.marche, self.voies.loin) = (vec![NULLE_PART; n], vec![0; n]);
        for haut in 1..=3u8 {
            let mut vus = vec![(u32::MAX, NULLE_PART); n];
            let mut file = BinaryHeap::new();
            for k in 0..n { if niveau[k] >= haut { let d = 90 - (poids[k].max(1).ilog2() * 6).min(90); vus[k] = (d, k as u16); file.push(Reverse((d, k as u16, k as u16))); } }
            while let Some(Reverse((d, k, s))) = file.pop() {
                if vus[k as usize] != (d, s) || d > TROP_LOIN * haut as u32 + 90 { continue; }
                let Some(v) = self.voies.de.get(k as usize) else { continue };
                for v in v {
                    let j = v.vers as usize;
                    let e = d + v.dixiemes as u32;
                    if (e, s) < vus[j] && self.lieux[j].vivant() && !self.ennemis_ici(s as usize, j) { vus[j] = (e, s); file.push(Reverse((e, v.vers, s))); }
                }
            }
            for k in 0..n { if niveau[k] + 1 == haut && vus[k].1 != NULLE_PART { self.voies.marche[k] = vus[k].1; self.voies.loin[k] = (vus[k].0 as i32 - 90 + (poids[vus[k].1 as usize].max(1).ilog2() * 6).min(90) as i32).max(0) as u16; } }
        }
        self.voies.niveau = niveau;
        self.voies.vieux = false;
    }
    /// Deux lieux dont les maîtres se battent.
    pub fn ennemis_ici(&self, a: usize, b: usize) -> bool { match (self.tete_de(a), self.tete_de(b)) { (Some(x), Some(y)) if x != y => self.en_guerre(x, y), _ => false } }

    /// Le grain descend vers les villes, l'or remonte vers les champs, et les outils avec lui.
    pub(super) fn vendre(&mut self) {
        // Ce que vaut une ration : tout l'or qui circule, partagé entre tout le monde.
        let circule = self.lieux.iter().map(|l| l.or).sum::<i64>() + self.fiefs.iter().map(|f| f.or).sum::<i64>();
        self.cours = (circule * 1000 / self.gens.max(1) as i64).clamp(1, 1_000_000);
        // Ce que chaque marché doit à ses villages. Il n'y met jamais plus d'un tiers de sa bourse : sinon la plus grande ville du monde est aussi la plus pauvre.
        let faim = |l: &super::lieux::Lieu| (150 - l.assiette as i64).clamp(30, 110);
        let mut du = vec![0i64; self.lieux.len()];
        let mut prix = vec![0i64; self.lieux.len()];
        for k in 0..self.lieux.len() {
            let m = self.voies.marche.get(k).copied().unwrap_or(NULLE_PART);
            if m == NULLE_PART { continue; }
            prix[k] = self.lieux[k].vente * self.cours * faim(&self.lieux[m as usize]) / 6_000_000;
            du[m as usize] += prix[k];
        }
        let bourse: Vec<i64> = self.lieux.iter().map(|l| l.or / 3).collect();
        for k in 0..self.lieux.len() {
            let v = std::mem::take(&mut self.lieux[k].vente);
            // Ce qu'une ville sait faire : du fer, du drap, du sel, des charrues. D'abord pour elle.
            let ici = self.ouvrages(k);
            let m = self.voies.marche.get(k).copied().unwrap_or(NULLE_PART);
            let mut vise = ici;
            if m == NULLE_PART || !self.lieux[m as usize].vivant() { self.lieux[k].grain += v; } else {
                let m = m as usize;
                let loin = self.voies.loin[k] as i64;
                self.lieux[m].recu += v * (TROP_LOIN as i64 - loin.min(290)) / TROP_LOIN as i64;
                // Le grain se paie plus cher quand on a faim ; les outils, toujours le même prix.
                let paye = if du[m] > bourse[m] { prix[k] * bourse[m] / du[m] } else { prix[k] };
                self.payer(Bourse::Lieu(m as u16), Bourse::Lieu(k as u16), paye);
                let achat = self.lieux[k].or * 38 / 100;
                self.payer(Bourse::Lieu(k as u16), Bourse::Lieu(m as u16), achat);
                vise = vise.max(self.ouvrages(m) - loin as i32 / 6);
            }
            let b = &mut self.lieux[k].biens;
            *b += (vise - *b).signum() * ((vise - *b).abs() + 5) / 6;
        }
    }
    /// Ce que valent les ateliers d'un lieu, de 0 à 100.
    fn ouvrages(&self, m: usize) -> i32 { ((self.lieux[m].ames.len() as u32).max(1).ilog2() as i32 * 9 - 42 + self.savoir_de(m)).clamp(0, 100) }
    /// Ce que les ateliers d'une ville savent, en plus de leur nombre.
    fn savoir_de(&self, m: usize) -> i32 { (self.outils[self.lieux[m].peuple as usize] - 100) / 2 }

    /// Combien de jours, d'un lieu à un autre, par le chemin le plus court. `None` : personne n'y va.
    pub fn jours(&self, de: usize, vers: usize) -> Option<i32> {
        let mut vus = std::collections::BTreeMap::new();
        let mut file = BinaryHeap::from([Reverse((0u32, de as u16))]);
        while let Some(Reverse((d, k))) = file.pop() {
            if k as usize == vers { return Some((d / 10) as i32 + 1); }
            if vus.get(&k).is_some_and(|&v| v < d) || d > 3000 || vus.len() > 6000 { continue; }
            for v in self.voies.de.get(k as usize)? { let e = d + v.dixiemes as u32; if vus.get(&v.vers).is_none_or(|&x| e < x) { vus.insert(v.vers, e); file.push(Reverse((e, v.vers))); } }
        }
        None
    }
}
