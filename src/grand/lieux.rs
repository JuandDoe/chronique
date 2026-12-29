//! Un lieu et son année : la moisson, l'assiette, les morts, les berceaux, les noces, et ceux qui s'en vont parce qu'il n'y a plus de place.
//!
//! Repères : `Lieu::passer_l_an()` fait tout cela sans regarder ailleurs, pour que chaque unité de calcul puisse prendre un lieu ; il rend un `Bilan`, que `Terre` applique dans l'ordre. Une ration nourrit un adulte un an et se compte cent.

use super::ames::*;
use super::climat::Ciel;
use super::des::{Cle, Des};
use super::evts::Eid;
use super::noms;
use super::registre::Fin;
use super::saisons::Saison;

/// D'où vient le nom d'un lieu. Il dit toujours vrai.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pourquoi {
    /// Ce qu'on voyait en arrivant.
    Terrain,
    /// Ceux qui venaient d'ailleurs ont emporté le nom.
    Neuf(u16),
    /// Celui ou celle qui menait les autres.
    Fondateur(Aid),
    /// Un saint, mort là.
    Saint(Aid),
    /// Ce qui s'est passé ici.
    Souvenir(Eid),
}

#[derive(Clone, Debug)]
pub struct Lieu {
    pub nom: String,
    pub pourquoi: Pourquoi,
    pub case: u32,
    /// Les cases qu'on y laboure.
    pub cases: Vec<u32>,
    /// Combien de gens elles nourrissent, une année ordinaire, avec les outils des premiers temps.
    pub terre: i32,
    pub fonde: Date,
    pub mere: u16,
    pub mort: Option<Date>,
    /// Ceux qui vivent là, par ordre de naissance.
    pub ames: Vec<Ame>,
    /// Le grain d'avance : cent font une ration d'un an.
    pub grain: i64,
    /// Ce qu'on a eu dans l'assiette, sur cent.
    pub assiette: i32,
    /// La part des champs que la guerre ou le malheur a gâtée, sur cent.
    pub ravage: i32,
    pub peuple: u16,
    /// La façon de parler : elle dérive, et se mêle à celle des voisins.
    pub accent: [f32; 3],
    /// Les lieux d'à côté : lequel, et à combien de kilomètres.
    pub voisins: Vec<(u16, u16)>,
    /// Jusqu'à quand il n'y a plus rien à défricher autour.
    pub plein: Date,
    pub evt: Eid,
    /// La dernière année de faim, et le malheur en cours.
    pub famine: Option<Eid>,
    /// Le plus de monde qu'il y ait jamais eu, et quand.
    pub faste: (u32, Date),
    /// Des gens sont arrivés : il faudra remettre la liste en ordre.
    pub brouille: bool,
}

/// Ce que tout le monde partage pendant une année.
pub struct An<'a> {
    pub date: Date,
    pub vie: Cle,
    pub noces: Cle,
    pub berceau: Cle,
    pub depart: Cle,
    /// Ce que les outils ajoutent à la terre, sur cent, pour chaque peuple.
    pub outils: &'a [i32],
    pub styles: &'a [u8],
    /// Les prénoms qu'on donne partout parce que quelqu'un les a rendus célèbres : pour chaque peuple, le prénom et sa part sur mille.
    pub modes: &'a [Vec<(u16, u16)>],
    pub saison: Saison,
    pub ciel: &'a Ciel,
}

#[derive(Default)]
pub struct Bilan {
    pub nes: Vec<Ame>,
    /// Ceux qui n'ont pas passé l'année. Ils ont un nom, et une ligne au registre.
    pub berceaux: Vec<Ame>,
    pub morts: Vec<(Ame, Fin)>,
    /// Ceux qui cherchent à se marier ailleurs, et ceux qui n'ont plus de place.
    pub noces: Vec<Ame>,
    pub partants: Vec<Ame>,
    /// Assez de monde et plus assez de terre : on fonderait bien un village.
    pub essaim: bool,
}

impl Lieu {
    pub fn vivant(&self) -> bool { self.mort.is_none() && !self.ames.is_empty() }
    pub fn trouver(&self, p: Aid) -> Option<usize> { self.ames.binary_search_by_key(&p, |a| a.id).ok() }
    /// Quelqu'un s'installe. On remet la liste en ordre au prochain passage.
    pub fn accueillir(&mut self, a: Ame) { if self.ames.last().is_some_and(|d| d.id > a.id) { self.brouille = true; } self.ames.push(a); }
    pub fn ranger(&mut self) { if self.brouille { self.ames.sort_by_key(|a| a.id); self.brouille = false; } }

    /// Ce que la terre donne à tant de bras : chaque bras de plus rapporte un peu moins que le précédent.
    pub fn moisson(&self, bras: i64, outils: i32, recolte: i32) -> i64 {
        let k = self.terre as i64 * outils as i64 * recolte as i64 / 100 * (100 - self.ravage as i64) / 10_000;
        // `k` et `l` en gens ; la réponse en rations de cent.
        let l = bras / 60;
        if k <= 0 { return 0; }
        k * 160 * l / (6 * k / 10 + l).max(1)
    }

    pub fn passer_l_an(&mut self, c: &An) -> Bilan {
        let mut b = Bilan::default();
        self.ranger();
        if self.ames.is_empty() { return b; }
        let (d, n) = (c.date, self.ames.len());
        let (mut bouches, mut bras) = (0i64, 0i64);
        for a in &self.ames {
            let age = a.age(d);
            bouches += if age < 5 { 40 } else if age < 12 { 65 } else { 100 };
            if a.metier.nourricier() { bras += match age { 15..=60 => 100, 12..=68 => 55, _ => 0 }; }
        }
        // La moisson, le grenier, puis l'assiette.
        let i = self.case as usize;
        let annee = c.saison.recolte((i % c.ciel.l) as f32, (i / c.ciel.l) as f32, c.ciel.chaud[i], c.ciel.pluie[i]);
        let recolte = self.moisson(bras, c.outils[self.peuple as usize], annee);
        if recolte >= bouches {
            let reste = recolte - bouches;
            self.assiette = (100 + reste * 60 / bouches).min(135) as i32;
            self.grain = (self.grain * 85 / 100 + reste * 6 / 10).min(bouches * 13 / 10);
        } else {
            let pris = self.grain.min(bouches - recolte);
            self.grain = (self.grain - pris) * 85 / 100;
            self.assiette = ((recolte + pris) * 100 / bouches) as i32;
        }
        self.ravage = (self.ravage * 6 / 10).max(0);
        let dur = durete(self.assiette) + if n > 3000 { (n as u32 / 60).min(700) } else { 0 };
        let feconde = glisser(&[(50, 60), (60, 160), (70, 320), (80, 540), (90, 760), (100, 920), (112, 1000)], self.assiette);
        let style = c.styles[self.peuple as usize];
        // Mourir, mettre au monde.
        let mut partis: Vec<usize> = vec![];
        for i in 0..n {
            let a = self.ames[i];
            let age = a.age(d);
            let mut des = c.vie.pour(a.id as u64);
            if des.n(100_000) < risque(age, dur) {
                let fin = if self.assiette < 82 && des.pct(100 - self.assiette) { Fin::Faim } else if age < 2 { Fin::Berceau } else if age > 63 && des.pct(70) { Fin::Vieillesse } else if (8..60).contains(&age) && des.pct(22) { Fin::Accident } else { Fin::Maladie };
                b.morts.push((a, fin));
                partis.push(i);
                continue;
            }
            if !a.femme() || a.conjoint == 0 || !(18..47).contains(&age) { continue; }
            if des.n(1_000_000) >= ventre(age) * feconde { continue; }
            let pere = self.trouver(a.conjoint).map(|j| self.ames[j]).unwrap_or_default();
            let petit = naitre(&a, &pere, d, style, &c.modes[self.peuple as usize], &mut c.berceau.pour(a.id as u64));
            if des.n(100_000) < risque(0, dur) { b.berceaux.push(petit); } else { b.nes.push(petit); }
            self.ames[i].enfants = a.enfants.saturating_add(1);
            if let Some(j) = self.trouver(a.conjoint) { self.ames[j].enfants = self.ames[j].enfants.saturating_add(1); }
            if des.n(1000) < 9 { b.morts.push((self.ames[i], Fin::Couches)); partis.push(i); }
        }
        for &i in &partis { let q = self.ames[i].conjoint; if q != 0 { if let Some(j) = self.trouver(q) { self.ames[j].conjoint = 0; self.ames[j].etat |= VEUF; } } }
        // La mort relit la dernière page : les enfants comptés cette année aussi.
        for (m, _) in &mut b.morts { if let Some(j) = self.trouver(m.id) { *m = self.ames[j]; } }
        if !partis.is_empty() { let mut k = 0; let mut i = 0; self.ames.retain(|_| { let sort = partis.get(k) == Some(&i); i += 1; if sort { k += 1; } !sort }); }
        self.marier(c, &mut b);
        self.manquer_de_place(c, &mut b);
        if self.ames.len() as u32 > self.faste.0 { self.faste = (self.ames.len() as u32, d); }
        b
    }

    /// Chacune cherche parmi ceux d'ici : à peu près de son âge, et pas son frère.
    fn marier(&mut self, c: &An, b: &mut Bilan) {
        let d = c.date;
        let part = glisser(&[(60, 30), (80, 90), (100, 190), (120, 330)], self.assiette);
        let (mut hommes, mut femmes): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
        for (i, a) in self.ames.iter().enumerate() {
            if a.conjoint != 0 || a.a(ATTEND) { continue; }
            let age = a.age(d);
            if a.femme() { if (18..44).contains(&age) { femmes.push(i); } } else if (18..60).contains(&age) { hommes.push(i); }
        }
        let mut pris = vec![false; hommes.len()];
        for i in femmes {
            let a = self.ames[i];
            let mut des = c.noces.pour(a.id as u64);
            if des.n(1000) >= if a.age(d) < 20 || a.a(VEUF) { part * 6 / 10 } else { part } { continue; }
            // Il a trois ou quatre ans de plus, d'ordinaire ; sinon on regarde un peu plus loin.
            let vise = a.ne as i32 - des.entre(6, 84);
            let ici = hommes.partition_point(|&j| (self.ames[j].ne as i32) < vise);
            let trouve = (0..24usize).filter_map(|k| if k % 2 == 0 { ici.checked_add(k / 2) } else { ici.checked_sub(k / 2 + 1) }).filter(|&k| k < hommes.len() && !pris[k]).find(|&k| {
                let q = &self.ames[hommes[k]];
                let ecart = (a.ne as i32 - q.ne as i32) / 12;
                (-7..=18).contains(&ecart) && !(a.mere != 0 && q.mere == a.mere || a.pere != 0 && q.pere == a.pere || q.id == a.pere)
            });
            match trouve {
                Some(k) => {
                    pris[k] = true;
                    let j = hommes[k];
                    (self.ames[i].conjoint, self.ames[j].conjoint) = (self.ames[j].id, a.id);
                }
                // Personne ici : le village d'à côté est à une demi-journée.
                None => if !self.voisins.is_empty() && des.pct(55) { b.noces.push(a); },
            }
        }
        if !b.noces.is_empty() { let v: Vec<Aid> = b.noces.iter().map(|a| a.id).collect(); self.ames.retain(|a| v.binary_search(&a.id).is_err()); }
    }

    /// Quand la terre ne suffit plus, les jeunes regardent la route.
    fn manquer_de_place(&mut self, c: &An, b: &mut Bilan) {
        if self.assiette < 106 && self.ames.len() >= 110 && c.date >= self.plein { b.essaim = true; return; }
        if self.assiette >= 99 || self.voisins.is_empty() { return; }
        let part = ((99 - self.assiette) as u32 * 5).min(140);
        let mut v = vec![];
        for a in &self.ames { if a.conjoint == 0 && (16..34).contains(&a.age(c.date)) && a.rang < 2 && c.depart.pour(a.id as u64).n(1000) < part { v.push(a.id); b.partants.push(*a); } }
        if !v.is_empty() { self.ames.retain(|a| v.binary_search(&a.id).is_err()); }
    }

    /// Prend avec soi des couples jeunes et leurs enfants : de quoi recommencer ailleurs.
    pub fn essaimer(&mut self, d: Date, combien: usize, des: &mut Des) -> Vec<Ame> {
        let mut parents: Vec<Aid> = vec![];
        let depart = des.n(self.ames.len() as u32) as usize;
        for k in 0..self.ames.len() {
            if parents.len() * 2 >= combien { break; }
            let a = &self.ames[(depart + k) % self.ames.len()];
            if a.femme() && a.conjoint != 0 && a.rang < 2 && (18..38).contains(&a.age(d)) && des.pct(60) { parents.push(a.id); parents.push(a.conjoint); }
        }
        parents.sort_unstable();
        let part = |a: &Ame| parents.binary_search(&a.id).is_ok() || a.age(d) < 15 && parents.binary_search(&a.mere).is_ok();
        let v: Vec<Ame> = self.ames.iter().filter(|a| part(a)).copied().collect();
        self.ames.retain(|a| !part(a));
        v
    }
}

/// Un enfant : la moitié du sang de chacun, et un prénom qui dit de qui l'on parlait cette année-là.
pub fn naitre(mere: &Ame, pere: &Ame, d: Date, style: u8, modes: &[(u16, u16)], des: &mut Des) -> Ame {
    let femme = des.n(1000) < 488;
    let sang = des.sur(mere.sang as u32, 2) as u8 + des.sur(pere.sang as u32, 2) as u8;
    let mut tire = des.n(1000) as i32;
    let mut prenom = None;
    for &(p, part) in modes { if (p >> 7 & 1 == 1) == femme { if tire < part as i32 { prenom = Some(p); break; } tire -= part as i32; } }
    // On porte souvent le prénom d'un parent.
    let prenom = prenom.unwrap_or_else(|| if des.pct(9) { if femme { mere.prenom } else if pere.id != 0 { pere.prenom } else { noms::donner(style, false, des) } } else { noms::donner(style, femme, des) });
    let du_pere = if pere.id != 0 { pere } else { mere };
    let famille = if noms::du_pere(style) { noms::fils_de(du_pere.prenom) } else if des.n(1000) < 6 { noms::surnommer(style, des) } else { du_pere.famille };
    Ame { mere: mere.id, pere: pere.id, ne: (d - des.n(12) as i32).max(1) as u16, prenom, famille, metier: if pere.id != 0 { pere.metier } else { mere.metier }, etat: if femme { FEMME } else { 0 }, sang, foi: mere.foi, rang: mere.rang.max(pere.rang), ..Ame::default() }
}
