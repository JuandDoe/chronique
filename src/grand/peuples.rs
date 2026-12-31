//! Les peuples : des gens qui parlaient pareil, et qui ne se comprennent plus. Personne ne le décide ; une montagne ou un bras de mer suffit, et quelques siècles.
//!
//! Repères : `Peuple` ; `parler()` fait dériver les accents et les mêle entre voisins, `se_separer()` voit quand on ne se comprend plus.

use super::ames::Date;
use super::des::{brasser, bruit, ensemble, nom};
use super::evts::{Eid, Evt, Genre};
use super::fiefs::Coutume;
use super::{noms, Terre};

/// Au-delà, on ne se comprend plus.
const ECART: f32 = 2.1;

pub struct Peuple {
    /// Les gens d'Orval : les Orvalois.
    pub nom: String,
    pub style: u8,
    pub parent: Option<u16>,
    pub ne: Date,
    pub berceau: u16,
    pub evt: Eid,
    /// La façon de parler qu'on tient pour la bonne.
    pub accent: [f32; 3],
    /// Les prénoms que tout le monde donne en ce moment : lequel, sa part sur mille, jusqu'à quand, et à cause de quoi.
    pub modes: Vec<(u16, u16, Date, Eid)>,
    /// À qui revient la terre, et si les filles y ont droit comme les fils.
    pub coutume: Coutume,
    pub egaux: bool,
}

/// Le nom des gens d'un lieu : ceux d'Orval sont les Orvalois.
pub fn gentile(lieu: &str, k: u64) -> String {
    let base: String = lieu.split(['-', ' ', '\'']).filter(|m| m.chars().count() > 3 && !matches!(*m, "Neuve" | "Nouvelle" | "Neuf" | "Saint" | "Sainte" | "Vieux" | "Ville")).max_by_key(|m| m.chars().count()).unwrap_or(lieu).into();
    let mut b: String = base;
    while b.chars().last().is_some_and(|c| "aeiouyéèêëïîôûàâ".contains(c)) && b.chars().count() > 3 { b.pop(); }
    let mut c = b.chars();
    let b: String = c.next().map(|x| x.to_uppercase().collect::<String>()).unwrap_or_default() + c.as_str();
    format!("{b}{}", ["ois", "ais", "iens", "ins", "ards", "ains"][(k % 6) as usize])
}

fn loin(a: &[f32; 3], b: &[f32; 3]) -> f32 { ((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]) + (a[2] - b[2]) * (a[2] - b[2])).sqrt() }

impl Terre {
    /// Tous les dix ans, on parle un peu autrement : chaque pays à sa façon, et chaque village un peu comme ses voisins.
    pub(super) fn parler(&mut self) {
        // On parle surtout à ceux qui ont le même maître, et la cour lance des modes.
        const LIBRE: u64 = u64::MAX;
        let avant: Vec<([f32; 3], u64)> = self.lieux.iter().map(|l| (l.accent, if l.fief == super::fiefs::PERSONNE { LIBRE } else { self.cle_fief(self.fiefs[l.fief as usize].tete as usize) })).collect();
        let (g, t, large) = (brasser(self.graine ^ nom("accents") ^ (self.date as u64) << 20), self.carte.l, 26.0);
        let cour = brasser(self.graine ^ nom("cour") ^ (self.date as u64 / 720) << 20);
        ensemble(self.lieux.len() * 40, &mut self.lieux, |k, l| {
            if !l.vivant() { return; }
            let (x, y) = ((l.case as usize % t) as f32 / large, (l.case as usize / t) as f32 / large);
            let mut m = l.accent;
            let maitre = avant[k].1;
            if !l.voisins.is_empty() {
                let (mut s, mut n) = ([0.0; 3], 0.0);
                for v in &l.voisins { let (a, m) = avant[v.0 as usize]; let p = if m == maitre { 1.0 } else { 0.22 }; n += p; for (q, a) in s.iter_mut().zip(a) { *q += a * p; } }
                for (q, a) in m.iter_mut().zip(s) { *q = *q * 0.72 + a / n * 0.28; }
            }
            for (k, q) in m.iter_mut().enumerate() { *q += 0.31 * bruit(g ^ k as u64, x, y); if maitre != LIBRE { *q += 0.17 * bruit(cour ^ k as u64, (brasser(maitre) % 60_000) as f32 * 1.37 + 0.5, 0.31); } }
            l.accent = m;
        });
    }

    /// Une fois par génération, on s'aperçoit qu'on ne comprend plus ceux d'en face.
    pub(super) fn se_separer(&mut self) {
        // Sur un grand monde, les accents dérivent plus loin avant qu'on ne se comprenne plus : l'écart se mesure à la taille.
        let ecart = ECART * (18000.0 / self.taille.mesure() as f32).sqrt();
        for p in 0..self.peuples.len() {
            let gens: Vec<usize> = (0..self.lieux.len()).filter(|&k| self.lieux[k].vivant() && self.lieux[k].peuple as usize == p).collect();
            if gens.is_empty() { continue; }
            // La bonne façon de parler suit le plus grand nombre, lentement.
            let mut m = [0.0; 3];
            for &k in &gens { for (q, a) in m.iter_mut().zip(self.lieux[k].accent) { *q += a; } }
            for (q, a) in self.peuples[p].accent.iter_mut().zip(m) { *q = *q * 0.6 + a / gens.len() as f32 * 0.4; }
            if self.date - self.peuples[p].ne < 180 * 12 || gens.len() < 60 { continue; }
            let centre = self.peuples[p].accent;
            let germe = *gens.iter().max_by(|&&a, &&b| loin(&self.lieux[a].accent, &centre).total_cmp(&loin(&self.lieux[b].accent, &centre)).then(b.cmp(&a))).unwrap();
            let la = self.lieux[germe].accent;
            if loin(&la, &centre) < ecart { continue; }
            let eux: Vec<usize> = gens.iter().copied().filter(|&k| loin(&self.lieux[k].accent, &la) < loin(&self.lieux[k].accent, &centre) * 0.8).collect();
            if eux.len() < 24 || eux.len() * 3 > gens.len() * 2 { continue; }
            // Ils prennent le nom du plus gros de leurs villages.
            let gros = *eux.iter().max_by_key(|&&k| (self.lieux[k].ames.len(), std::cmp::Reverse(k))).unwrap();
            let mut d = self.cle("peuple").pour(self.cle_lieu(gros));
            let mut combien = [0u32; noms::STYLES];
            for q in &self.peuples { combien[q.style as usize] += 1; }
            let style = if d.pct(28) { self.peuples[p].style } else { let mini = *combien.iter().min().unwrap(); let v: Vec<u8> = (0..noms::STYLES as u8).filter(|&s| combien[s as usize] == mini).collect(); *d.choix(&v) };
            let n: usize = eux.iter().map(|&k| self.lieux[k].ames.len()).sum();
            let mut nom_du_peuple = gentile(&self.lieux[gros].nom, d.brut());
            while self.peuples.iter().any(|q| q.nom == nom_du_peuple) { nom_du_peuple = gentile(&noms::lieu(style, &mut d), d.brut()); }
            let k = self.peuples.len();
            let e = self.arrive(Evt::new(Genre::Peuple).a(gros).n(k as i32, n as i32).car(self.lieux[gros].evt).car(self.peuples[p].evt));
            // On garde souvent l'usage des pères. Pas toujours.
            let coutume = if d.pct(55) { self.peuples[p].coutume } else { Coutume::au_hasard(&mut d) };
            let egaux = if d.pct(70) { self.peuples[p].egaux } else { d.pct(35) };
            self.peuples.push(Peuple { nom: nom_du_peuple, style, parent: Some(p as u16), ne: self.date, berceau: gros as u16, evt: e, accent: la, modes: vec![], coutume, egaux });
            self.outils.push(self.outils[p]);
            for l in eux { self.lieux[l].peuple = k as u16; }
        }
    }
}
