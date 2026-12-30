//! Un lieu et son année : la moisson, l'assiette, les morts, les berceaux, les noces, et ceux qui s'en vont parce qu'il n'y a plus de place.
//!
//! Repères : `Lieu::passer_l_an()` fait tout cela sans regarder ailleurs, pour que chaque unité de calcul puisse prendre un lieu ; il rend un `Bilan`, que `Terre` applique dans l'ordre. Une ration nourrit un adulte un an et se compte cent.

use super::ames::*;
use super::climat::Ciel;
use super::des::{Cle, Des};
use super::evts::{Eid, NULLE_PART, RIEN};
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
    /// À qui l'on doit la dîme. `NULLE_PART` : à personne.
    pub fief: u16,
    /// Ce que le seigneur prend de la moisson, sur cent, et ce qu'il a pris cette année.
    pub taux: i32,
    pub impot: i64,
    /// Ce qui part au marché, et ce qui en arrive : une ville ne mange que cela.
    pub vente: i64,
    pub recu: i64,
    pub or: i64,
    /// Fer, drap, sel, charrues : ce que le marché apporte, sur cent.
    pub biens: i32,
    pub port: bool,
    /// Un rempart, de zéro à cent.
    pub murs: i32,
    /// Le dernier malheur venu du dehors.
    pub plaie: Eid,
    /// Une armée est devant.
    pub siege: bool,
    /// Combien de mauvaises récoltes de suite, à peu près.
    pub soif: i16,
    /// Rebâtie en pierre, après un incendie.
    pub pierre: bool,
    /// La digue, et celui qui l'a faite. `RIEN` : pas de digue.
    pub digue: Eid,
    /// Jusqu'à quand il n'y a plus de bœufs.
    pub boeufs: Date,
    /// Ce qu'on y croit, pour la plupart.
    pub culte: u8,
    /// Ce qu'on y sait faire, un bit par savoir ; et si des livres le gardent.
    pub sait: u32,
    pub livres: bool,
    /// Comment on l'appelait, avant l'année où l'on a tout oublié.
    pub avant: Option<String>,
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
    /// Des captifs qu'on ne garde plus.
    pub libres: Vec<Ame>,
    /// Assez de monde et plus assez de terre : on fonderait bien un village.
    pub essaim: bool,
}

impl Lieu {
    pub fn vivant(&self) -> bool { self.mort.is_none() && !self.ames.is_empty() }
    pub fn trouver(&self, p: Aid) -> Option<usize> { self.ames.binary_search_by_key(&p, |a| a.id).ok() }
    /// Sous quel toit : l'étoile de celle qui le tient, ou la sienne. Un ménage et ses enfants ont la même : ils partent ensemble, ou restent ensemble.
    pub fn foyer(&self, a: &Ame) -> Etoile {
        let elle = if a.conjoint != 0 { if a.femme() { None } else { self.trouver(a.conjoint) } } else if a.mere != 0 { self.trouver(a.mere) } else { None };
        elle.map_or(a.etoile, |k| self.ames[k].etoile)
    }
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
        self.soif = if annee < 80 { (self.soif + 1).min(8) } else { (self.soif - 2 - (annee > 104) as i16).max(0) };
        if self.boeufs > d { self.ravage = self.ravage.max(34); }
        let brut = self.moisson(bras, c.outils[self.peuple as usize] * (100 + self.biens / 7) / 100, annee);
        // Le seigneur d'abord, puis le marché : du sel et du fer, il en faut toujours.
        self.impot = if self.fief == NULLE_PART { 0 } else { brut * self.taux as i64 / 100 };
        let reste = brut - self.impot + std::mem::take(&mut self.recu);
        self.vente = (brut / 22 + (reste - bouches).max(0) * 48 / 100).min(reste / 2);
        let recolte = reste - self.vente;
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
        let mut freres: Vec<(Aid, u16)> = self.ames.iter().filter(|a| a.mere != 0 && a.age(d) < 29).map(|a| (a.mere, a.prenom)).collect();
        freres.sort_unstable();
        for i in 0..n {
            let a = self.ames[i];
            let age = a.age(d);
            let mut des = c.vie.pour(a.etoile);
            if des.n(100_000) < risque(age, dur) && a.sang != super::folie::AUTRE_CHOSE {
                let fin = if self.assiette < 82 && des.pct(100 - self.assiette) { Fin::Faim } else if age < 2 { Fin::Berceau } else if age > 63 && des.pct(70) { Fin::Vieillesse } else if (8..60).contains(&age) && des.pct(22) { Fin::Accident } else { Fin::Maladie };
                b.morts.push((a, fin));
                partis.push(i);
                continue;
            }
            if !a.femme() || a.conjoint == 0 || !(18..47).contains(&age) { continue; }
            if des.n(1_000_000) >= ventre(age) * feconde { continue; }
            let pere = match self.trouver(a.conjoint) {
                Some(j) => self.ames[j],
                // Il est à la guerre. Neuf mois, on sait compter ; dix-huit mois aussi.
                None if des.pct(4) => match (0..9).map(|_| self.ames[des.n(n as u32) as usize]).find(|q| !q.femme() && (18..56).contains(&q.age(d)) && q.id != a.pere && (a.mere == 0 || q.mere != a.mere)) { Some(q) => q, None => continue },
                None => continue,
            };
            let mut sien = c.berceau.pour(a.etoile);
            let mut petit = naitre(&a, &pere, d, style, &c.modes[self.peuple as usize], &mut sien);
            // On reprend le prénom d'un enfant mort, jamais celui d'un vivant.
            for _ in 0..4 { if freres.binary_search(&(a.id, petit.prenom)).is_err() { break; } petit.prenom = noms::donner(style, petit.femme(), &mut sien); }
            if des.n(100_000) < risque(0, dur) { b.berceaux.push(petit); } else { b.nes.push(petit); }
            self.ames[i].enfants = a.enfants.saturating_add(1);
            if let Some(j) = self.trouver(a.conjoint) { self.ames[j].enfants = self.ames[j].enfants.saturating_add(1); }
            if des.n(1000) < 9 { b.morts.push((self.ames[i], Fin::Couches)); partis.push(i); }
        }
        for &i in &partis {
            let (p, q) = (self.ames[i].id, self.ames[i].conjoint);
            // Il s'est peut-être remarié, en la croyant morte : ce veuvage-là n'est plus le sien.
            if q != 0 { if let Some(j) = self.trouver(q) { if self.ames[j].conjoint == p { self.ames[j].conjoint = 0; self.ames[j].etat |= VEUF; } } }
        }
        // La mort relit la dernière page : les enfants comptés cette année aussi.
        for (m, _) in &mut b.morts { if let Some(j) = self.trouver(m.id) { *m = self.ames[j]; } }
        if !partis.is_empty() { let mut k = 0; let mut i = 0; self.ames.retain(|_| { let sort = partis.get(k) == Some(&i); i += 1; if sort { k += 1; } !sort }); }
        self.apprendre(c);
        self.affranchir(c, &mut b);
        self.marier(c, &mut b);
        self.manquer_de_place(c, &mut b);
        if self.ames.len() as u32 > self.faste.0 { self.faste = (self.ames.len() as u32, d); }
        b
    }

    /// Au bout de quelques années, on ne regarde plus les captifs. Les uns restent ; les autres rentrent, à pied.
    fn affranchir(&mut self, c: &An, b: &mut Bilan) {
        if !self.ames.iter().any(|a| a.metier == Metier::Captif) { return; }
        let mut partis = vec![];
        for k in 0..self.ames.len() {
            let a = self.ames[k];
            if a.metier != Metier::Captif || !c.depart.pour2(a.etoile, 3u64).pct(9) { continue; }
            self.ames[k].metier = Metier::Paysan;
            if let Some(j) = self.trouver(a.conjoint).filter(|_| a.conjoint != 0) {
                // On les avait séparés, et ils se retrouvent ici, sans l'avoir cherché.
                match self.ames[j].conjoint { 0 => { self.ames[j].conjoint = a.id; self.ames[j].etat &= !VEUF; } q if q != a.id => self.ames[k].conjoint = 0, _ => {} }
                continue;
            }
            if a.age(c.date) < 15 { continue; }
            partis.push(a.id);
            b.libres.push(self.ames[k]);
        }
        if !partis.is_empty() { self.ames.retain(|a| partis.binary_search(&a.id).is_err()); }
    }

    /// À quatorze ans on prend un métier : souvent celui du père, quand il y a du travail. Là où la terre manque de place, on lâche la charrue.
    fn apprendre(&mut self, c: &An) {
        let d = c.date;
        let champs = self.ames.iter().filter(|a| a.metier.nourricier() && (14..60).contains(&a.age(d))).count() as i32;
        let trop = champs * 100 / (self.terre * 7 / 10).max(1);
        let chaud = c.ciel.chaud[self.case as usize];
        let ville = self.ames.len() > 900;
        for a in &mut self.ames {
            let age = a.age(d);
            if age != 14 && !(trop > 115 && a.metier == Metier::Paysan && (15..45).contains(&age)) { continue; }
            if a.rang > 1 { a.metier = Metier::Noble; continue; }
            let mut des = c.depart.pour2(a.etoile, 1u64);
            // Deux parents qui le portaient, et quelque chose se casse dans la pièce sans qu'on l'ait touché.
            if age == 14 && a.sang == 2 && des.pct(60) { a.etat |= MAGE; a.metier = Metier::Mage; continue; }
            if age == 14 { if a.metier != Metier::Paysan && des.pct(if ville { 74 } else { 34 }) { continue; } } else if !des.sur((trop - 100).min(100) as u32, 700) { continue; }
            a.metier = if trop < 115 && des.pct(if ville { 40 } else { 87 }) {
                if self.port && des.pct(26) { Metier::Pecheur } else if chaud < 5.0 && des.pct(45) || des.pct(9) { Metier::Berger } else { Metier::Paysan }
            } else {
                match des.n(100) { 0..=39 => Metier::Artisan, 40..=51 => Metier::Forgeron, 52..=63 => Metier::Macon, 64..=76 => Metier::Marchand, 77..=86 => if self.port { Metier::Marin } else { Metier::Artisan }, 87..=91 => Metier::Pretre, 92..=94 => Metier::Scribe, _ => Metier::Mendiant }
            };
        }
    }

    /// Chacune cherche parmi ceux d'ici : à peu près de son âge, et pas son frère.
    fn marier(&mut self, c: &An, b: &mut Bilan) {
        let d = c.date;
        let part = glisser(&[(60, 30), (80, 90), (100, 190), (120, 330)], self.assiette);
        let (mut hommes, mut femmes): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
        for (i, a) in self.ames.iter().enumerate() {
            // Dans les grandes maisons, on ne se marie pas comme cela. Et l'on épouse rarement quelqu'un qui fait trembler la vaisselle.
            if a.conjoint != 0 || a.rang > 1 || a.a(ATTEND) || a.a(MAGE) && a.etoile.0 % 4 != 0 { continue; }
            let age = a.age(d);
            if a.femme() { if (18..44).contains(&age) { femmes.push(i); } } else if (18..60).contains(&age) { hommes.push(i); }
        }
        let mut pris = vec![false; hommes.len()];
        for i in femmes {
            let a = self.ames[i];
            let mut des = c.noces.pour(a.etoile);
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
        for a in &self.ames { if a.conjoint == 0 && (16..34).contains(&a.age(c.date)) && a.rang < 2 && c.depart.pour(a.etoile).n(1000) < part { v.push(a.id); b.partants.push(*a); } }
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
    // L'étoile, le sexe, le mois et le sang d'abord : un prénom à la mode ne doit rien changer d'autre.
    let etoile = Etoile::naitre(mere.etoile, pere.etoile, d);
    let (femme, ne) = (des.n(1000) < 488, (d - des.n(12) as i32).max(1) as u16);
    let sang = des.sur(mere.sang as u32, 2) as u8 + des.sur(pere.sang as u32, 2) as u8;
    let mut tire = des.n(1000) as i32;
    let mut prenom = None;
    for &(p, part) in modes { if (p >> 7 & 1 == 1) == femme { if tire < part as i32 { prenom = Some(p); break; } tire -= part as i32; } }
    // On porte souvent le prénom d'un parent.
    let prenom = prenom.unwrap_or_else(|| if des.pct(9) { if femme { mere.prenom } else if pere.id != 0 { pere.prenom } else { noms::donner(style, false, des) } } else { noms::donner(style, femme, des) });
    let du_pere = if pere.id != 0 { pere } else { mere };
    let famille = if noms::du_pere(style) { noms::fils_de(du_pere.prenom) } else if des.n(1000) < 6 { noms::surnommer(style, des) } else { du_pere.famille };
    Ame { mere: mere.id, pere: pere.id, etoile, ne, prenom, famille, metier: if pere.id != 0 { pere.metier } else { mere.metier }, etat: if femme { FEMME } else { 0 }, sang, foi: mere.foi, rang: mere.rang.max(pere.rang).saturating_sub(1), ..Ame::default() }
}

impl Default for Lieu {
    fn default() -> Lieu { Lieu { nom: String::new(), pourquoi: Pourquoi::Terrain, case: 0, cases: vec![], terre: 0, fonde: 0, mere: NULLE_PART, mort: None, ames: vec![], grain: 0, assiette: 100, ravage: 0, peuple: 0, accent: [0.0; 3], voisins: vec![], plein: 0, evt: 0, famine: None, faste: (0, 0), brouille: true, fief: NULLE_PART, taux: 0, impot: 0, vente: 0, recu: 0, or: 0, biens: 0, port: false, murs: 0, plaie: RIEN, siege: false, soif: 0, pierre: false, digue: RIEN, boeufs: 0, culte: 0, sait: 0, livres: false, avant: None } }
}
