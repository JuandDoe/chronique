//! Le plan d'un lieu, au mètre près : rues, maisons, champs, arbres. Le même lieu donne toujours le même plan.
//!
//! Repères : Le plan d'un village ou d'une route, et la recherche de chemin. `Allure` dit comment les maisons se rangent, sans rien tirer dans l'histoire.

use crate::alea::Alea;
use crate::modele::*;
use super::CASE;
use super::pieces::Piece;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Le côté du plan, en cases d'un mètre.
pub const COTE: i32 = 120;
pub const CENTRE: (i32, i32) = (COTE / 2, COTE / 2);
/// Le demi-côté de la grand-place.
const PLACE: i32 = 8;
/// La palissade d'un hameau, à cette distance du puits.
const ENCLOS: i32 = 44;
pub type Case = (i32, i32);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sol { Herbe, Chemin, Place, Champ, Mur, Arbre, Rocher, Puits, Chantier, Pieux, Plancher, Porte, Meuble, Grille,
    Eau,
    /// L'eau dans les rues : on y marche, mal.
    Gue,
    /// Des planches au-dessus de l'eau.
    Ponton,
    /// Ce qui reste de la terre quand un mage l'a brûlée.
    Verre,
    /// Un champ que personne ne retourne plus.
    Ronces,
    /// Le mur d'un bourg.
    Rempart,
    /// De la pierre au-dessus de l'eau. Aucune crue ne l'emporte.
    Pont }

impl Sol {
    pub fn passe(self) -> bool { !matches!(self, Sol::Mur | Sol::Arbre | Sol::Rocher | Sol::Puits | Sol::Pieux | Sol::Meuble | Sol::Grille | Sol::Eau | Sol::Rempart) }
    /// On suit les chemins, et on évite de piétiner les semis.
    fn peine(self) -> i32 { match self { Sol::Chemin | Sol::Place | Sol::Ponton | Sol::Pont => 10, Sol::Champ => 20, Sol::Gue => 30, Sol::Ronces => 40, _ => 15 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Usage { Logis, Taverne, Forge, Atelier, Chapelle, Manoir, Grenier,
    /// Chez le passeur, au bord du fleuve.
    Port,
    /// Là où l'on creuse l'or, de gré ou de force.
    Mine,
    /// La plus grande tente d'une foire.
    Foire,
    /// Une tente au bord d'une route.
    Camp,
    /// Ce qui reste d'un fort ou d'une tombe.
    Ruine }

#[derive(Clone, Copy, Debug)]
pub struct Zone { pub x: i32, pub y: i32, pub l: i32, pub h: i32 }

impl Zone {
    fn de(b: &Bati) -> Zone { let (x, y, l, h) = b.zone; Zone { x, y, l, h } }
    pub fn cases(self) -> impl Iterator<Item = Case> { (self.y..self.y + self.h).flat_map(move |y| (self.x..self.x + self.l).map(move |x| (x, y))) }
    fn large(self, n: i32) -> Zone { Zone { x: self.x - n, y: self.y - n, l: self.l + 2 * n, h: self.h + 2 * n } }
    pub fn contient(self, (x, y): Case) -> bool { (self.x..self.x + self.l).contains(&x) && (self.y..self.y + self.h).contains(&y) }
}

/// Comment les maisons se rangent autour du puits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Allure { Ramasse, EnRue, EnCercle, Eparpille }

impl Allure {
    /// Le terrain penche d'un côté, le hasard du lieu choisit. Il ne tire rien : l'histoire n'en sait rien.
    pub fn de(w: &Monde, l: Lid) -> Allure {
        use Allure::*;
        let gouts = match w.lieux[l].terrain {
            Terrain::Montagne => [Ramasse, Ramasse, EnRue, EnCercle],
            Terrain::Foret => [EnCercle, EnCercle, Eparpille, Ramasse],
            Terrain::Plaine => [EnRue, EnRue, Eparpille, EnCercle],
            Terrain::Cote => [EnRue, Ramasse, Ramasse, Eparpille],
            Terrain::Vallee => [Eparpille, Eparpille, EnRue, EnCercle],
        };
        gouts[(Alea::new(w.cfg.graine.wrapping_mul(0x9E37_79B9) ^ (l as u64 + 0xA11)).i32(0, 3)) as usize]
    }
    /// Ce qu'on en voit du bout du chemin.
    pub fn mots(self, l: Lid) -> String {
        format!("{{al:{l}}}, {}", match self {
            Allure::Ramasse => "les maisons se serrent autour du puits : d'une fenêtre à l'autre, on se passerait le pain.",
            Allure::EnRue => "il n'y a qu'une rue, et tout le monde habite dessus.",
            Allure::EnCercle => "les maisons font un rond, et la place au milieu paraît trop grande.",
            Allure::Eparpille => "chacun a bâti loin des autres. On se voit, on ne s'entend pas.",
        })
    }
}

/// Les pieux autour d'un manoir assiégé : ce qu'ils enferment, le milieu de l'ouverture, et le côté du dehors.
#[derive(Clone, Debug)]
pub struct Enceinte { pub cour: Vec<Case>, pub pieux: Vec<Case>, pub porte: Case, pub vers: (i32, i32) }

#[derive(Clone, Debug)]
pub struct Batiment {
    pub usage: Usage,
    pub zone: Zone,
    /// La case devant la porte.
    pub porte: Case,
    pub piece: Option<Piece>,
}

pub struct Plan {
    sols: Vec<Sol>,
    /// Dans quel bâtiment est chaque case, à partir de un.
    dans: Vec<u8>,
    pub batiments: Vec<Batiment>,
    pub champs: Vec<Zone>,
    /// Ce qu'on bâtit, dans l'ordre du hameau.
    pub chantiers: Vec<(Edifice, Zone)>,
    pub place: Zone,
    /// Les routes vers les lieux voisins, et la case où elles quittent le plan.
    pub sorties: Vec<(Lid, Case)>,
    /// Où finissent les planches, et de quel côté est l'eau.
    pub quai: Option<(Case, (i32, i32))>,
    pub enceinte: Option<Enceinte>,
    /// Ce qui brille sur une terre morte.
    pub eclats: Vec<Case>,
    /// Hors des routes : ce qu'il y a à trouver, et où l'on est tombé.
    pub curieux: Option<Case>,
    pub restes: Option<Case>,
    pub marais: bool,
    /// Les champs que les ronces ont pris, et ce qui reste des arbres qu'on a abattus.
    pub ronces: Vec<Zone>,
    pub souches: Vec<Case>,
    /// Quand un fleuve coupe le plan : ce qu'on atteint à pied. On ne bâtit pas ailleurs.
    rive: Vec<bool>,
}

impl Plan {
    pub fn new(w: &Monde, l: Lid) -> Plan {
        if w.lieux[l].hameau.is_some() { return Plan::hameau(w, l, false); }
        // Un hasard à part : dessiner un village ne change pas l'histoire.
        let mut a = Alea::new(w.cfg.graine.wrapping_mul(0x9E37_79B9).wrapping_add(l as u64 + 1));
        let allure = Allure::de(w, l);
        let place = point(CENTRE).large(if allure == Allure::EnCercle { PLACE + 2 } else { PLACE });
        let mut p = Plan::nu(place);
        p.mener_aux_voisins(w, l);
        for c in place.cases() { p.poser(c, Sol::Place); }
        p.poser(CENTRE, Sol::Puits);
        let berge = p.creuser(w, l);

        // Un manoir bâti après coup reste où il est, même devenu le siège d'une maison.
        let apres = w.manoirs.contains(&l);
        let siege = w.maisons[w.lieux[l].proprietaire].siege == l && !apres;
        let mut voulus = vec![(Usage::Chapelle, 8, 12), (Usage::Taverne, 11, 8), (Usage::Forge, 8, 6), (Usage::Atelier, 8, 7)];
        if w.lieux[l].mine { voulus.insert(0, (Usage::Mine, 13, 17)); }
        if siege { voulus.insert(0, (Usage::Manoir, 18, 12)); }
        // Ce que la terre peut nourrir : des toits et des champs.
        let ((peu, beaucoup), champs) = match w.lieux[l].terrain { Terrain::Montagne => ((9, 12), 2), Terrain::Foret => ((10, 14), 3), Terrain::Cote => ((12, 16), 3), Terrain::Plaine => ((14, 20), 5), Terrain::Vallee => ((15, 21), 5) };
        // Une rue n'a que deux côtés.
        for _ in 0..a.i32(peu, beaucoup).min(if allure == Allure::EnRue { 15 } else { 99 }) { voulus.push((Usage::Logis, a.i32(6, 8), a.i32(5, 7))); }
        // Des maisons semées partout ne laisseraient plus de place aux champs.
        let semees = allure == Allure::Eparpille;
        if semees { for _ in 0..champs { p.labourer(&mut a); } }
        for (usage, l, h) in voulus {
            let (l, h) = if usage != Usage::Manoir && a.pct(40) { (h, l) } else { (l, h) };
            // La mine et le manoir vont où ils peuvent. Où l'on vit loin des autres, on ne va pas loin pour boire.
            let range = !matches!(usage, Usage::Mine | Usage::Manoir) && (usage == Usage::Logis || !semees);
            if let Some(zone) = if range { p.ranger(&mut a, allure, l, h) } else { p.chercher(&mut a, l, h, 12, 2) } { p.batir(usage, zone); }
        }
        // Chaque porte use son chemin jusqu'à la place.
        for i in 0..p.batiments.len() { p.tracer(p.batiments[i].porte); }
        if !semees { for _ in 0..champs { p.labourer(&mut a); } }
        if let Some(c) = berge { p.amarrer(c); }
        // Le seigneur d'un village s'y fait bâtir un toit, sans déplacer ceux des autres.
        if (apres || w.lieux[l].fief().is_some()) && !siege {
            let mut b = Alea::new(w.cfg.graine ^ (l as u64 + 77));
            if let Some(zone) = p.chercher(&mut b, 18, 12, 30, 2) { p.batir(Usage::Manoir, zone); p.tracer(p.batiments[p.batiments.len() - 1].porte); }
        }
        p.agrandir(w, l);
        if let Some(c) = berge.filter(|_| w.lieux[l].visage.pont.is_some()) { p.jeter_un_pont(c); }
        p.planter(&mut a, w.lieux[l].terrain);
        p.eclaircir(w.bois(l));
        if let Some(m) = w.lieux[l].visage.murs { p.emmurer(m.pans); }
        if w.siege_devant(l).is_some() { p.palissader(); }
        if w.foire_ici(l) { p.batir(Usage::Foire, Zone { x: place.x + 11, y: place.y + 1, l: 5, h: 4 }); }
        if w.crue_ici(l).is_some() { p.inonder(); }
        p
    }

    // ---------- Ce que les années ont changé ----------

    fn labourer(&mut self, a: &mut Alea) {
        let (l, h) = (a.i32(16, 24), a.i32(12, 18));
        let Some(z) = self.chercher(a, l, h, 26, 1) else { return };
        for c in z.cases() { self.poser(c, Sol::Champ); }
        let coin = [(z.x - 1, z.y + z.h / 2), (z.x + z.l, z.y + z.h / 2), (z.x + z.l / 2, z.y - 1), (z.x + z.l / 2, z.y + z.h)]
            .into_iter().min_by_key(|&c| eloignement(c, CENTRE)).unwrap();
        self.tracer(coin);
        self.champs.push(z);
    }

    /// Les champs gagnés et les toits du bourg, dans l'ordre où ils sont venus : rien de ce qui était là ne bouge.
    fn agrandir(&mut self, w: &Monde, lieu: Lid) {
        let v = &w.lieux[lieu].visage;
        let mut faits: Vec<(usize, u64)> = v.defriches.iter().enumerate().map(|(k, &e)| (e, k as u64 + 1)).chain(v.bourg.map(|e| (e, 0))).collect();
        faits.sort_unstable();
        for (_, k) in faits {
            let mut a = Alea::new(w.cfg.graine.wrapping_mul(0x9E37_79B9) ^ ((lieu as u64 + 1) << 24) ^ (k + 0x5EA));
            if k > 0 { self.labourer(&mut a); continue; }
            for _ in 0..7 {
                let (l, h) = (a.i32(6, 8), a.i32(5, 7));
                if let Some(z) = self.ranger(&mut a, Allure::de(w, lieu), l, h) { self.batir(Usage::Logis, z); self.tracer(self.batiments[self.batiments.len() - 1].porte); }
            }
        }
        // Le dernier labouré est le premier perdu. Il reste toujours un champ.
        for _ in 0..v.ronces.len().min(self.champs.len().saturating_sub(1)) {
            let z = self.champs.pop().unwrap();
            for c in z.cases() { if self.sol(c) == Sol::Champ { self.poser(c, Sol::Ronces); } }
            self.ronces.push(z);
        }
    }

    /// Des arbres en moins, par coupes, et des souches à leur place.
    fn eclaircir(&mut self, bois: i32) {
        if bois >= 100 { return; }
        let de = |x: i32, y: i32| ((x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77)).wrapping_mul(0xC2B2_AE3D) >> 16;
        for k in 0..COTE * COTE {
            let c = (k % COTE, k / COTE);
            if self.sol(c) != Sol::Arbre || (de(c.0 / 6 + 7, c.1 / 6 + 3) % 80 + de(c.0, c.1) % 20) as i32 <= bois { continue; }
            self.poser(c, Sol::Herbe);
            if de(c.1, c.0).is_multiple_of(3) { self.souches.push(c); }
        }
    }

    /// Un mur autour des maisons, ouvert là où passe un chemin. Tant de pans sur quatre sont debout.
    fn emmurer(&mut self, pans: i32) {
        let mut coins: Vec<Case> = vec![];
        let proches = self.batiments.iter().filter(|b| !matches!(b.usage, Usage::Port | Usage::Mine) && eloignement((b.zone.x + b.zone.l / 2, b.zone.y + b.zone.h / 2), CENTRE) <= 34).map(|b| b.zone.large(4));
        for z in proches.chain([self.place.large(7)]) { coins.extend([(z.x, z.y), (z.x + z.l - 1, z.y), (z.x, z.y + z.h - 1), (z.x + z.l - 1, z.y + z.h - 1)]); }
        let tour = pourtour(coins);
        let seuils: Vec<Case> = self.batiments.iter().map(|b| b.porte).collect();
        let avant = self.sols.clone();
        // On aime mieux couper un champ en deux que laisser un trou. Sauf si l'on n'y va plus.
        for champs in [true, false] {
            let pose: Vec<Case> = tour[..tour.len() * pans as usize / 4].iter().copied().filter(|&c| self.dedans(c) && self.dans(c).is_none() && !seuils.contains(&c)
                && (matches!(self.sol(c), Sol::Herbe | Sol::Arbre | Sol::Rocher | Sol::Ronces) || champs && self.sol(c) == Sol::Champ)).collect();
            for &c in &pose { for k in point(c).large(1).cases() { self.degager(k); } }
            for &c in &pose { self.poser(c, Sol::Rempart); }
            let au_quai = self.quai.is_none_or(|q| self.chemin(q.0, (CENTRE.0, CENTRE.1 + 1)).is_some());
            if au_quai && self.ouvert() { self.souches.retain(|&c| !pose.contains(&c)); return; }
            self.sols.clone_from(&avant);
        }
    }

    /// Trois arches, à côté du quai, vers l'autre rive. Si une route passait déjà sur des planches, c'est elle qu'on refait en pierre.
    fn jeter_un_pont(&mut self, berge: Case) {
        let Some((quai, (dx, dy))) = self.quai else { return };
        let (cx, cy) = CENTRE;
        let en_route = |c: Case| self.sorties.iter().any(|s| if s.1.1 == cy { (c.1 - cy).abs() <= 1 && (c.0 - cx) * (s.1.0 - cx) > 0 } else { (c.0 - cx).abs() <= 1 && (c.1 - cy) * (s.1.1 - cy) > 0 });
        let planches: Vec<Case> = (0..COTE * COTE).map(|k| (k % COTE, k / COTE)).filter(|&c| self.sol(c) == Sol::Ponton && en_route(c)).collect();
        if !planches.is_empty() { for c in planches { self.poser(c, Sol::Pont); } return; }
        let vu = self.atteint((CENTRE.0, CENTRE.1 + 1));
        for n in [9, -9, 13, -13, 18, -18, 24, -24] {
            let mut c = (berge.0 - n * dy, berge.1 + n * dx);
            while self.sol(c) == Sol::Eau { c = (c.0 - dx, c.1 - dy); }
            for _ in 0..12 { if self.sol((c.0 + dx, c.1 + dy)) != Sol::Eau { c = (c.0 + dx, c.1 + dy); } }
            let traverse: Vec<Case> = (1..26).map(|k| (c.0 + k * dx, c.1 + k * dy)).take_while(|&k| self.dedans(k) && self.sol(k) == Sol::Eau).collect();
            let fin = (c.0 + (traverse.len() as i32 + 1) * dx, c.1 + (traverse.len() as i32 + 1) * dy);
            if traverse.is_empty() || !self.dedans(fin) || !vu[(c.1.clamp(0, COTE - 1) * COTE + c.0.clamp(0, COTE - 1)) as usize] || !self.dedans(c) || self.dans(c).is_some() || traverse.iter().any(|&k| eloignement(k, quai) < 5) { continue; }
            for k in traverse.into_iter().chain([c, fin]) { for q in point(k).large(1).cases() { if self.sol(q) == Sol::Eau { self.poser(q, Sol::Pont); } } }
            self.tracer(c);
            return;
        }
    }

    /// Des pieux autour du manoir, aussi larges que le permettent les voisins, et des tentes en face. Le village reste ouvert.
    fn palissader(&mut self) {
        let Some(k) = self.premier(Usage::Manoir) else { return };
        let (z, porte) = (self.batiments[k].zone, self.batiments[k].porte);
        let vers = if porte.1 < z.y { (0, -1) } else if porte.1 >= z.y + z.h { (0, 1) } else if porte.0 < z.x { (-1, 0) } else { (1, 0) };
        let avant = self.sols.clone();
        // Ni le seuil des voisins, ni leur tour de maison, ni la place, ni le grand chemin.
        let murs: Vec<Zone> = self.batiments.iter().enumerate().filter(|x| x.0 != k).map(|x| x.1.zone.large(1)).collect();
        let seuils: Vec<Case> = self.batiments.iter().enumerate().filter(|x| x.0 != k).map(|x| x.1.porte).collect();
        let routes: Vec<Case> = self.sorties.iter().map(|s| s.1).collect();
        let en_route = |c: Case| routes.iter().any(|&(x, y)| if y == CENTRE.1 { (c.1 - y).abs() <= 1 && (c.0 - CENTRE.0) * (x - CENTRE.0) >= 0 } else { (c.0 - x).abs() <= 1 && (c.1 - CENTRE.1) * (y - CENTRE.1) >= 0 });
        let libre = |p: &Plan, c: Case| p.dedans(c) && p.dans(c).is_none() && !matches!(p.sol(c), Sol::Place | Sol::Eau | Sol::Ponton | Sol::Mur | Sol::Pont | Sol::Rempart) && !en_route(c) && !murs.iter().any(|m| m.contient(c)) && !seuils.iter().any(|&s| eloignement(s, c) <= 1);
        for n in (2..=6).rev() {
            let tout: Vec<Case> = z.large(n).cases().filter(|&c| !z.contient(c) && libre(self, c)).collect();
            let mut la = vec![false; self.sols.len()];
            for c in tout.iter().copied().chain(z.cases()) { la[(c.1 * COTE + c.0) as usize] = true; }
            let (cour, pieux): (Vec<Case>, Vec<Case>) = tout.iter().partition(|&&c| point(c).large(1).cases().all(|k| self.dedans(k) && la[(k.1 * COTE + k.0) as usize]));
            let Some(g) = (0..n).map(|d| (porte.0 + vers.0 * d, porte.1 + vers.1 * d)).find(|c| pieux.contains(c)) else { continue };
            let e = Enceinte { cour, pieux, porte: g, vers };
            for &c in &tout { self.degager(c); }
            for &c in &e.pieux { self.poser(c, Sol::Pieux); }
            for c in self.passage(&e) { self.poser(c, Sol::Chemin); }
            if e.cour.len() >= 24 && self.ouvert() { self.enceinte = Some(e); break; }
            self.sols.clone_from(&avant);
        }
        let Some(e) = self.enceinte.clone() else { return };
        // Une tente, à une portée de flèche, et du même côté de l'eau.
        let vu = self.atteint((CENTRE.0, CENTRE.1 + 1));
        let c = (e.porte.0 + 15 * vers.0, e.porte.1 + 15 * vers.1);
        let t = (0..COTE * COTE).map(|k| Zone { x: k % COTE, y: k / COTE, l: 5, h: 4 })
            .filter(|t| t.x > 6 && t.y > 6 && t.x + 9 < COTE && t.y + 8 < COTE && vu[(t.y * COTE + t.x) as usize] && t.large(2).cases().all(|c| matches!(self.sol(c), Sol::Herbe | Sol::Arbre) && self.dans(c).is_none() && !z.large(9).contient(c)))
            .min_by_key(|t| (carre((t.x + 2, t.y + 2), c), t.x, t.y));
        let Some(t) = t else { return };
        for c in t.large(3).cases() { self.degager(c); }
        self.batir(Usage::Camp, t);
        self.tracer(self.batiments[self.batiments.len() - 1].porte);
    }
    fn passage(&self, e: &Enceinte) -> Vec<Case> { let (g, (x, y)) = (e.porte, e.vers); [(g.0 - y, g.1 - x), g, (g.0 + y, g.1 + x)].into_iter().filter(|c| e.pieux.contains(c)).collect() }
    pub(super) fn barrer(&mut self, e: &Enceinte) { for &c in &e.pieux { self.poser(c, Sol::Pieux); } }
    /// Les pieux qui céderont, selon la façon de s'y prendre.
    pub(super) fn pans(&self, e: &Enceinte, v: Voie) -> Vec<Case> {
        let le_long = |d: i32| (e.porte.0 + e.vers.1.abs() * d, e.porte.1 + e.vers.0.abs() * d);
        let voulus = match v { Voie::Poterne => vec![e.porte], Voie::Belier => return self.passage(e), Voie::Echelles => vec![le_long(-6), le_long(6)], Voie::Sape => (2..8).map(le_long).collect() };
        // Le pieu le plus proche qui ait la cour derrière lui et le pré devant.
        let vu = self.atteint((CENTRE.0, CENTRE.1 + 1));
        let passable = |c: Case| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| e.cour.contains(&(c.0 + d.0, c.1 + d.1))) && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| { let k = (c.0 + d.0, c.1 + d.1); self.dedans(k) && vu[(k.1 * COTE + k.0) as usize] && !e.cour.contains(&k) });
        let bons: Vec<Case> = e.pieux.iter().copied().filter(|&c| passable(c)).collect();
        let mut v: Vec<Case> = voulus.into_iter().filter_map(|x| bons.iter().copied().min_by_key(|&c| (carre(c, x), c))).collect();
        v.sort_unstable();
        v.dedup();
        if v.is_empty() { self.passage(e) } else { v }
    }
    /// Où se tenir, de chaque côté des pieux : au plus près de la porte dedans, à bonne distance dehors.
    pub(super) fn de_part_et_d_autre(&self, e: &Enceinte) -> (Vec<Case>, Vec<Case>) {
        let tenable = |c: Case| self.dedans(c) && self.sol(c).passe() && self.dans(c).is_none();
        let mut dedans: Vec<Case> = e.cour.iter().copied().filter(|&c| tenable(c)).collect();
        dedans.sort_by_key(|&c| (carre(c, e.porte), c));
        let loin = (e.porte.0 + 11 * e.vers.0, e.porte.1 + 11 * e.vers.1);
        let vu = self.atteint((CENTRE.0, CENTRE.1 + 1));
        let mut dehors: Vec<Case> = point(loin).large(18).cases().filter(|&c| (c.0 + c.1) % 2 == 0 && c.0 % 2 == 0 && tenable(c) && vu[(c.1 * COTE + c.0) as usize] && e.pieux.iter().all(|&p| carre(p, c) > 25)).collect();
        dehors.sort_by_key(|&c| (carre(c, loin), c));
        (dedans, dehors)
    }

    fn nu(place: Zone) -> Plan {
        Plan { sols: vec![Sol::Herbe; (COTE * COTE) as usize], dans: vec![0; (COTE * COTE) as usize],
            batiments: vec![], champs: vec![], chantiers: vec![], place, sorties: vec![], quai: None, enceinte: None, eclats: vec![], curieux: None, restes: None, marais: false, ronces: vec![], souches: vec![], rive: vec![] }
    }

    /// Les grands chemins, du milieu jusqu'aux bords.
    fn mener_aux_voisins(&mut self, w: &Monde, l: Lid) {
        let (cx, cy) = CENTRE;
        for &v in &w.lieux[l].voisins {
            let (dx, dy) = (w.lieux[v].x - w.lieux[l].x, w.lieux[v].y - w.lieux[l].y);
            let (cote, haut) = ((if dx > 0 { COTE - 1 } else { 0 }, cy), (cx, if dy > 0 { COTE - 1 } else { 0 }));
            // Une route par bord : si deux voisins sont du même côté, le second prend le bord d'à côté.
            let gouts = if dx.abs() >= dy.abs() { [cote, haut] } else { [haut, cote] };
            let bords = [(0, cy), (COTE - 1, cy), (cx, 0), (cx, COTE - 1)];
            let Some(bout) = gouts.into_iter().chain(bords).find(|b| !self.sorties.iter().any(|s| s.1 == *b)) else { continue };
            for x in bout.0.min(cx)..=bout.0.max(cx) { for y in bout.1.min(cy)..=bout.1.max(cy) {
                for d in -1..=1 { let c = if bout.1 == cy { (x, y + d) } else { (x + d, y) }; self.poser(c, Sol::Chemin); }
            } }
            self.sorties.push((v, bout));
        }
    }

    /// Le fleuve au bord d'un village : il vient d'un voisin et va vers l'autre. Rend la case de la berge où l'on peut bâtir un quai.
    fn creuser(&mut self, w: &Monde, l: Lid) -> Option<Case> {
        let k = w.port(l)?;
        let (cx, cy) = CENTRE;
        let vers = |v: Option<&Lid>| v.and_then(|v| self.sorties.iter().find(|s| s.0 == *v)).map(|s| ((s.1.0 - cx).signum() * (s.1.1 == cy) as i32, (s.1.1 - cy).signum() * (s.1.0 == cx) as i32));
        let (amont, aval) = (vers(k.checked_sub(1).and_then(|k| w.fleuve.get(k))), vers(w.fleuve.get(k + 1)));
        let d1 = amont.or(aval.map(|d| (-d.0, -d.1)))?;
        let d2 = aval.unwrap_or((-d1.0, -d1.1));
        // Tout droit, du côté où aucune route ne part ; ou bien il coupe le coin.
        let bord = |d: (i32, i32), cote: (i32, i32), loin: i32| (cx + d.0 * 60 + cote.0 * loin, cy + d.1 * 60 + cote.1 * loin);
        let (a, b, dehors) = if d1.0 * d2.0 + d1.1 * d2.1 != 0 {
            let prise = |c: (i32, i32)| self.sorties.iter().any(|s| s.1 == ((cx + c.0 * 60).min(COTE - 1), (cy + c.1 * 60).min(COTE - 1)));
            let c = (d1.1.abs(), d1.0.abs());
            let c = if prise(c) && !prise((-c.0, -c.1)) || prise(c) == prise((-c.0, -c.1)) && l.is_multiple_of(2) { (-c.0, -c.1) } else { c };
            (bord(d1, c, 45), bord(d2, c, 45), c)
        } else { (bord(d1, d2, 16), bord(d2, d1, 16), (d1.0 + d2.0, d1.1 + d2.1)) };
        let point = |t: i32| { let e = onde(3, t + l as i32 * 7, 13); (a.0 + (b.0 - a.0) * t / 200 + dehors.0 * e, a.1 + (b.1 - a.1) * t / 200 + dehors.1 * e) };
        for t in -10..=210 {
            let c = point(t);
            for k in Zone::large(Zone { x: c.0, y: c.1, l: 1, h: 1 }, 5).cases() {
                if carre(k, c) > 27 { continue; }
                // Une route qui rencontre l'eau passe dessus.
                let s = if matches!(self.sol(k), Sol::Chemin | Sol::Ponton) { Sol::Ponton } else { Sol::Eau };
                self.poser(k, s);
            }
        }
        // À l'écart du pont, s'il y en a un.
        let mut c = point(if d1.0 * d2.0 + d1.1 * d2.1 != 0 { 135 } else { 100 });
        while self.sol(c) == Sol::Eau { c = (c.0 - dehors.0, c.1 - dehors.1); }
        self.quai = Some((c, dehors));
        self.rive = self.atteint((cx, cy + 1));
        Some(c)
    }

    /// Des planches sur l'eau, et la maison du passeur juste derrière.
    fn amarrer(&mut self, berge: Case) {
        let Some((_, (dx, dy))) = self.quai else { return };
        let mut bout = berge;
        for n in 1..=5 { for d in 0..2 {
            // En biais, les planches se touchent quand même par le côté.
            let c = if dx != 0 && dy != 0 { (berge.0 + n * dx - d * dx, berge.1 + n * dy) } else { (berge.0 + n * dx + d * dy.abs(), berge.1 + n * dy + d * dx.abs()) };
            if self.sol(c) == Sol::Eau { self.poser(c, Sol::Ponton); bout = c; }
        } }
        self.quai = Some((bout, (dx, dy)));
        let z = (0..COTE * COTE).map(|k| Zone { x: k % COTE, y: k / COTE, l: 7, h: 6 })
            .filter(|z| z.x > 2 && z.y > 2 && z.x + z.l < COTE - 2 && z.y + z.h < COTE - 2 && z.large(2).cases().all(|c| self.sol(c) == Sol::Herbe) && !z.large(3).contient(berge) && self.rive[((z.y + 3) * COTE + z.x + 3) as usize])
            .min_by_key(|z| (carre((z.x + 3, z.y + 3), berge), z.x, z.y));
        if let Some(z) = z { self.batir(Usage::Port, z); self.tracer(self.batiments[self.batiments.len() - 1].porte); }
        self.degager(berge);
        self.tracer(berge);
    }

    /// L'eau passe la berge : dix pas de plus, dans l'herbe, les champs et les rues.
    fn inonder(&mut self) {
        let eau: Vec<Case> = (0..COTE * COTE).map(|k| (k % COTE, k / COTE)).filter(|&c| self.sol(c) == Sol::Eau).collect();
        for c in eau { for k in point(c).large(10).cases() { if carre(k, c) <= 100 && matches!(self.sol(k), Sol::Herbe | Sol::Champ | Sol::Chemin | Sol::Place) { self.poser(k, Sol::Gue); } } }
    }

    /// Un hameau : ce que ses gens ont bâti, rien d'autre. `fini` montre ce qu'il sera une fois les chantiers achevés.
    pub fn hameau(w: &Monde, l: Lid, fini: bool) -> Plan {
        let h = w.lieux[l].hameau.as_ref().unwrap();
        let mut p = Plan::nu(point(CENTRE).large(3));
        p.mener_aux_voisins(w, l);
        for c in p.place.cases() { p.poser(c, Sol::Place); }
        p.poser(CENTRE, Sol::Puits);
        let mut a = Alea::new(w.cfg.graine.wrapping_mul(0x9E37_79B9).wrapping_add(l as u64 + 1));
        p.planter(&mut a, w.lieux[l].terrain);
        for c in point(CENTRE).large(18).cases() { if carre(c, CENTRE) < 18 * 18 { p.degager(c); } }
        let (finis, en_cours) = if fini { (h.batis.iter().chain(&h.chantiers).collect::<Vec<_>>(), vec![]) } else { (h.batis.iter().collect(), h.chantiers.iter().collect()) };
        for b in finis.iter().chain(&en_cours) { for c in Zone::de(b).large(2).cases() { p.degager(c); } }
        for b in en_cours {
            let z = if b.quoi == Edifice::Palissade { Zone { x: CENTRE.0 + 3, y: CENTRE.1 - ENCLOS - 1, l: 12, h: 3 } } else { Zone::de(b) };
            for c in z.cases() { p.degager(c); if p.sol(c) == Sol::Herbe { p.poser(c, Sol::Chantier); } }
            p.chantiers.push((b.quoi, z));
        }
        for b in finis {
            let usage = match b.quoi {
                Edifice::Champ => { let z = Zone::de(b); for c in z.cases() { p.poser(c, Sol::Champ); } p.champs.push(z); continue }
                Edifice::Palissade => { for c in point(CENTRE).large(ENCLOS).cases() { if eloignement(c, CENTRE) == ENCLOS && p.sol(c) != Sol::Chemin { p.poser(c, if w.emmure(l).is_some() { Sol::Rempart } else { Sol::Pieux }); } } continue }
                Edifice::Maison => Usage::Logis, Edifice::Grenier => Usage::Grenier, Edifice::Forge => Usage::Forge, Edifice::Atelier => Usage::Atelier, Edifice::Taverne => Usage::Taverne, Edifice::Chapelle => Usage::Chapelle,
            };
            p.batir(usage, Zone::de(b));
            if h.desert.is_some() { p.crouler(p.batiments.len() - 1, 22, &mut a); }
        }
        for i in 0..p.batiments.len() { p.tracer(p.batiments[i].porte); }
        p
    }

    fn degager(&mut self, c: Case) { if matches!(self.sol(c), Sol::Arbre | Sol::Rocher) { self.poser(c, Sol::Herbe); } }

    /// Peut-on bâtir là, en laissant cette marge ? On abat les arbres, mais on ne barre pas le grand chemin.
    pub fn constructible(&self, z: Zone, marge: i32) -> bool {
        let (cx, cy) = CENTRE;
        z.x > cx - ENCLOS + 1 && z.y > cy - ENCLOS + 1 && z.x + z.l < cx + ENCLOS && z.y + z.h < cy + ENCLOS
            && z.large(marge).cases().all(|c| matches!(self.sol(c), Sol::Herbe | Sol::Chemin | Sol::Arbre | Sol::Rocher))
            && z.large(1).cases().all(|c| !self.sorties.iter().any(|s| if s.1.1 == cy { (c.1 - cy).abs() <= 1 } else { (c.0 - cx).abs() <= 1 }))
    }

    /// Toutes les cases où l'on peut aller depuis celle-ci, sans couper les coins.
    fn atteint(&self, de: Case) -> Vec<bool> {
        let mut vu = vec![false; self.sols.len()];
        if !self.dedans(de) { return vu; }
        let mut file = vec![de];
        vu[(de.1 * COTE + de.0) as usize] = self.sol(de).passe();
        while let Some(c) = file.pop() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let n = (c.0 + dx, c.1 + dy);
                let k = (n.1 * COTE + n.0) as usize;
                if !self.dedans(n) || vu[k] || !self.sol(n).passe() || dx != 0 && dy != 0 && !(self.sol((c.0 + dx, c.1)).passe() && self.sol((c.0, c.1 + dy)).passe()) { continue; }
                vu[k] = true;
                file.push(n);
            }
        }
        vu
    }

    /// Du puits, atteint-on chaque porte, chaque champ et chaque bout de route ?
    pub fn ouvert(&self) -> bool {
        let mut buts: Vec<Case> = self.batiments.iter().map(|b| b.porte).chain(self.sorties.iter().map(|s| s.1)).collect();
        buts.extend(self.champs.iter().map(|z| (z.x + z.l / 2, z.y + z.h / 2)));
        let vu = self.atteint((CENTRE.0, CENTRE.1 + 1));
        buts.into_iter().all(|c| self.dedans(c) && vu[(c.1 * COTE + c.0) as usize])
    }

    /// Un bout de route entre deux villages, et ce qui se perd à côté. Le même dans les deux sens.
    pub fn route(w: &Monde, de: Lid, vers: Lid) -> Plan {
        let mut p = Plan::grand_chemin(w, de, vers);
        if let Some(r) = w.ruine_sur(de, vers) { p.ruiner(w, r); }
        if let Some(k) = w.friche_sur(de, vers) { p.vitrifier(w, k); }
        p
    }

    /// Un rond de verre noir en travers de la route, des aiguilles de roche, et ce qu'on vient y chercher.
    fn vitrifier(&mut self, w: &Monde, k: usize) {
        let f = w.friches[k];
        let mut a = Alea::new(w.cfg.graine.wrapping_mul(0x9E37_79B9) ^ f.evt as u64);
        let r = 9 + f.force / 25;
        let bosses: Vec<i32> = (0..12).map(|_| a.i32(-2, 2)).collect();
        let rayon = |c: Case| { r + bosses[heure_du_cadran(c.0 - CENTRE.0, c.1 - CENTRE.1)] };
        let rond: Vec<Case> = point(CENTRE).large(r + 2).cases().filter(|&c| self.dedans(c) && !matches!(self.sol(c), Sol::Eau) && carre(c, CENTRE) <= rayon(c) * rayon(c)).collect();
        for &c in &rond { let route = self.sol(c) == Sol::Chemin; self.poser(c, if !route && carre(c, CENTRE) > 9 && a.pct(3) { Sol::Rocher } else { Sol::Verre }); }
        for _ in 0..200 {
            if self.eclats.len() as i32 >= f.eclats { break; }
            let c = rond[a.i32(0, rond.len() as i32 - 1) as usize];
            if self.sol(c) == Sol::Verre && !self.eclats.contains(&c) && self.chemin(self.sorties[0].1, c).is_some() { self.eclats.push(c); }
        }
    }
    /// La terre se referme : l'herbe est revenue.
    pub(super) fn reverdir(&mut self) {
        for s in &mut self.sols { if *s == Sol::Verre { *s = Sol::Herbe; } }
        self.eclats.clear();
    }

    /// Un pan de pays sans route ni poteau. On y entre par n'importe quel bord, et l'on en sort de même.
    pub fn sauvage(w: &Monde, ou: Pan, de: Lid, vers: Lid) -> Plan {
        let n = w.nature(ou);
        let mut a = Alea::new(w.cfg.graine.wrapping_mul(0x9E37_79B9) ^ (ou.0 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (ou.1 as u64).wrapping_mul(0x1656_67B1_9E37_79F9));
        let mut p = Plan::nu(point(CENTRE));
        p.marais = n == Nature::Marais;
        match n {
            Nature::Bois => for _ in 0..2 { p.planter(&mut a, Terrain::Foret); },
            Nature::Lande => p.planter(&mut a, Terrain::Plaine),
            Nature::Col => {
                // Deux barres rocheuses, et un passage entre elles.
                let (haut, pente) = (a.i32(18, 34), a.i32(-20, 20));
                for t in 0..COTE { for s in [-1, 1] { for e in 0..a.i32(5, 9) {
                    let y = CENTRE.1 + s * (haut + e) + pente * (t - 60) / 60 + a.i32(-1, 1);
                    if a.pct(82) && t % 23 > 2 { p.poser((t, y), Sol::Rocher); }
                } } }
                for _ in 0..2 { p.planter(&mut a, Terrain::Montagne); }
            }
            Nature::Marais => {
                for _ in 0..34 {
                    let (c, r) = ((a.i32(0, COTE - 1), a.i32(0, COTE - 1)), a.i32(3, 8));
                    for k in point(c).large(r).cases() {
                        let d = carre(k, c) + a.i32(-3, 3);
                        if d <= (r - 3) * (r - 3) && r > 4 { p.poser(k, Sol::Eau); } else if d <= r * r && p.sol(k) == Sol::Herbe { p.poser(k, Sol::Gue); }
                    }
                }
                p.planter(&mut a, Terrain::Vallee);
            }
        }
        for c in point(CENTRE).large(4).cases() { p.poser(c, Sol::Herbe); }
        let vu = p.atteint(CENTRE);
        let joint = |c: Case| vu[(c.1 * COTE + c.0) as usize];
        // Ce qu'il y a à voir est à l'écart du milieu, dans une clairière.
        let mut coins = vec![];
        for _ in 0..400 {
            let c = (a.i32(12, COTE - 13), a.i32(12, COTE - 13));
            if coins.len() < 2 && eloignement(c, CENTRE) > 16 && joint(c) && p.sol(c) == Sol::Herbe && coins.iter().all(|&k| eloignement(k, c) > 18) { coins.push(c); }
        }
        for &c in &coins { for k in point(c).large(3).cases() { if !matches!(p.sol(k), Sol::Herbe) { p.poser(k, Sol::Herbe); } } }
        (p.curieux, p.restes) = (coins.first().copied(), coins.get(1).copied());
        // Ceux qui s'en vont s'en vont par le bord le plus proche de chez eux.
        let (x, y) = crate::sim::sauvage::centre(ou);
        for l in [de, vers] {
            let (dx, dy) = (w.lieux[l].x - x, w.lieux[l].y - y);
            let bord = |k: i32| if dx.abs() >= dy.abs() { (if dx > 0 { COTE - 1 } else { 0 }, k) } else { (k, if dy > 0 { COTE - 1 } else { 0 }) };
            let c = (0..COTE).map(bord).filter(|&c| joint(c) && p.sorties.iter().all(|s| s.1 != c)).min_by_key(|&c| (carre(c, CENTRE), c)).unwrap_or(CENTRE);
            p.sorties.push((l, c));
        }
        p
    }
    /// La case la plus proche d'où l'on peut aller partout, sans être déjà au bord.
    pub(super) fn entree(&self, c: Case) -> Case {
        let vu = self.atteint(self.sorties.first().map_or(CENTRE, |s| s.1));
        (0..COTE * COTE).map(|k| (k % COTE, k / COTE)).filter(|&k| vu[(k.1 * COTE + k.0) as usize] && self.dans(k).is_none() && (4..COTE - 4).contains(&k.0) && (4..COTE - 4).contains(&k.1)).min_by_key(|&k| (carre(k, c), k)).unwrap_or(CENTRE)
    }

    fn grand_chemin(w: &Monde, de: Lid, vers: Lid) -> Plan {
        let (l, m) = (de.min(vers), de.max(vers));
        let mut a = Alea::new(w.cfg.graine.wrapping_mul(0x9E37_79B9) ^ ((l as u64 + 1) << 32) ^ (m as u64 + 1) << 8);
        let (dx, dy) = (w.lieux[m].x - w.lieux[l].x, w.lieux[m].y - w.lieux[l].y);
        let couche = dx.abs() >= dy.abs();
        let mut p = Plan::nu(point(CENTRE));
        // La route serpente entre des points tirés au sort, et rejoint le milieu des bords.
        const PAS: i32 = 20;
        let mut points = vec![0];
        for _ in 1..COTE / PAS { points.push(a.i32(-16, 16)); }
        points.extend([0, 0]);
        let case = |t: i32, e: i32| if couche { (t, CENTRE.1 + e) } else { (CENTRE.0 + e, t) };
        for t in 0..COTE {
            let (i, r) = ((t / PAS) as usize, t % PAS);
            let e = (points[i] * (PAS - r) + points[i + 1] * r) / PAS;
            for d in -1..=1 { p.poser(case(t, e + d), Sol::Chemin); }
            if t == COTE - 1 { for d in -16..=16i32 { if d.abs() <= e.abs() && d.signum() == e.signum() || d == 0 { p.poser(case(t, d), Sol::Chemin); } } }
        }
        let (debut, fin) = (case(0, 0), case(COTE - 1, 0));
        let (pour_l, pour_m) = if if couche { dx > 0 } else { dy > 0 } { (debut, fin) } else { (fin, debut) };
        p.sorties = vec![(l, pour_l), (m, pour_m)];
        // Le fleuve longe la route de loin, toujours du même côté.
        if w.au_fil_de_l_eau(l, m) {
            let s = if a.pct(50) { 1 } else { -1 };
            let (u, v) = (a.i32(0, 90), a.i32(12, 19));
            for t in 0..COTE { let e = s * (40 + onde(4, t + u, v)); for d in -5..=5 { p.poser(case(t, e + d), Sol::Eau); } }
        }
        for t in [w.lieux[l].terrain, w.lieux[m].terrain] { p.planter(&mut a, t); }
        p.eclaircir((w.bois(l) + w.bois(m)) / 2);
        p
    }

    /// Loin de la route, derrière les arbres : des murs qui ne ferment plus rien.
    fn ruiner(&mut self, w: &Monde, r: usize) {
        let r = &w.ruines[r];
        let mut a = Alea::new(w.cfg.graine.wrapping_mul(0x9E37_79B9) ^ r.evt as u64);
        let ((l, h), trous) = match r.quoi { Vestige::Fort(_) => ((17, 12), 28), Vestige::Tombeau => ((7, 7), 14), Vestige::Tertre => ((9, 9), 72) };
        let z = (0..600).find_map(|_| {
            let z = Zone { x: a.i32(8, COTE - 9 - l), y: a.i32(8, COTE - 9 - h), l, h };
            let c = (z.x + l / 2, z.y + h / 2);
            ((26..=46).contains(&eloignement(c, CENTRE)) && z.large(7).cases().all(|c| !matches!(self.sol(c), Sol::Chemin | Sol::Eau)) && self.praticable(c).is_some_and(|k| self.chemin(self.sorties[0].1, k).is_some())).then_some(z)
        });
        let Some(z) = z else { return };
        for c in z.large(1).cases() { self.degager(c); }
        self.batir(Usage::Ruine, z);
        self.crouler(self.batiments.len() - 1, trous, &mut a);
    }
    /// Ouvre des brèches : tant de cases de mur sur cent.
    fn crouler(&mut self, k: usize, trous: i32, a: &mut Alea) {
        let z = self.batiments[k].zone;
        for c in z.cases() { if self.sol(c) == Sol::Mur && a.pct(trous) { self.poser(c, Sol::Plancher); } }
    }

    /// Une tente à l'écart du chemin, là où l'on peut encore venir à pied.
    pub fn camper(&mut self) {
        let z = (11..40).flat_map(|r| [(r, r), (-r, r), (r, -r), (-r, -r), (r, 0), (0, r), (-r, 0), (0, -r)]).map(|(dx, dy)| Zone { x: CENTRE.0 + dx - 2, y: CENTRE.1 + dy - 1, l: 4, h: 3 })
            .find(|z| z.x > 6 && z.y > 6 && z.x + z.l < COTE - 6 && z.y + z.h < COTE - 6 && z.large(5).cases().all(|c| !matches!(self.sol(c), Sol::Chemin | Sol::Eau) && self.dans(c).is_none())
                && { let c = (z.x + z.l / 2, z.y + z.h / 2); self.praticable(c).is_some_and(|k| self.chemin(self.sorties[0].1, k).is_some()) });
        let Some(z) = z else { return };
        for c in z.large(2).cases() { self.degager(c); }
        self.batir(Usage::Camp, z);
    }

    /// La même route, avec une clairière au milieu : de quoi se battre à trente.
    pub fn bataille(w: &Monde, de: Lid, vers: Lid) -> Plan {
        let mut p = Plan::grand_chemin(w, de, vers);
        for c in point(CENTRE).large(26).cases() { if carre(c, CENTRE) < 26 * 26 && !p.sol(c).passe() { p.poser(c, Sol::Herbe); } }
        p
    }

    /// Les arbres et les rochers, par bosquets, là où il reste de l'herbe.
    fn planter(&mut self, a: &mut Alea, terrain: Terrain) {
        let p = self;
        let (arbres, rochers) = match terrain { Terrain::Foret => (900, 10), Terrain::Montagne => (260, 220), Terrain::Vallee => (260, 15), Terrain::Plaine => (130, 8), Terrain::Cote => (90, 60) };
        for (n, sol) in [(arbres, Sol::Arbre), (rochers, Sol::Rocher)] {
            for _ in 0..n / 6 {
                let (x, y) = (a.i32(0, COTE - 1), a.i32(0, COTE - 1));
                for _ in 0..6 {
                    let c = (x + a.i32(-6, 6), y + a.i32(-6, 6));
                    let libre = point(c).large(1).cases().all(|k| !p.dedans(k) || matches!(p.sol(k), Sol::Herbe | Sol::Arbre | Sol::Rocher));
                    if p.dedans(c) && libre { p.poser(c, sol); }
                }
            }
        }
    }

    pub fn dedans(&self, (x, y): Case) -> bool { (0..COTE).contains(&x) && (0..COTE).contains(&y) }
    pub fn sol(&self, c: Case) -> Sol { if self.dedans(c) { self.sols[(c.1 * COTE + c.0) as usize] } else { Sol::Mur } }
    /// Le bâtiment auquel appartient cette case, murs compris.
    pub fn dans(&self, c: Case) -> Option<usize> { if self.dedans(c) { (self.dans[(c.1 * COTE + c.0) as usize] as usize).checked_sub(1) } else { None } }
    pub(super) fn marquer(&mut self, c: Case, k: usize) { if self.dedans(c) { self.dans[(c.1 * COTE + c.0) as usize] = k as u8 + 1; } }
    pub(super) fn poser(&mut self, c: Case, s: Sol) { if self.dedans(c) { self.sols[(c.1 * COTE + c.0) as usize] = s; } }

    /// Une place pour ce toit, selon l'allure du village ; à défaut, la première venue.
    fn ranger(&self, a: &mut Alea, allure: Allure, l: i32, h: i32) -> Option<Zone> {
        let (cx, cy) = CENTRE;
        let couche = self.sorties.first().is_none_or(|s| s.1.1 == cy);
        let marge = match allure { Allure::Ramasse => 1, Allure::Eparpille => 5, _ => 2 };
        (0..900).find_map(|i| {
            let cote = if a.pct(50) { 1 } else { -1 };
            let c = match allure {
                Allure::Ramasse => { let r = 13 + i / 60; (a.i32(-r, r), a.i32(-r, r)) }
                // Deux rangs, un de chaque côté du chemin.
                Allure::EnRue => {
                    let long = cote * a.i32(12, 20 + i / 24);
                    let large = (if a.pct(50) { 1 } else { -1 }) * (if couche { h } else { l } / 2 + a.i32(5, 6));
                    if couche { (long, large) } else { (large, long) }
                }
                Allure::EnCercle => (a.i32(-32, 32), a.i32(-32, 32)),
                Allure::Eparpille => (a.i32(-50, 50), a.i32(-50, 50)),
            };
            let bon = match allure { Allure::EnCercle => (19 * 19..=32 * 32).contains(&carre(c, (0, 0))), Allure::Eparpille => eloignement(c, (0, 0)) >= 20, _ => eloignement(c, (0, 0)) >= 12 };
            let z = Zone { x: cx + c.0 - l / 2, y: cy + c.1 - h / 2, l, h };
            (bon && self.libre(z, marge)).then_some(z)
        }).or_else(|| self.chercher(a, l, h, 12, 2))
    }
    fn libre(&self, z: Zone, marge: i32) -> bool {
        let ici = self.rive.is_empty() || self.rive[((z.y + z.h / 2).clamp(0, COTE - 1) * COTE + (z.x + z.l / 2).clamp(0, COTE - 1)) as usize];
        ici && z.x > 3 && z.y > 3 && z.x + z.l < COTE - 3 && z.y + z.h < COTE - 3 && z.large(marge).cases().all(|c| self.sol(c) == Sol::Herbe)
    }

    /// Une place libre, de plus en plus loin du centre.
    fn chercher(&self, a: &mut Alea, l: i32, h: i32, pres: i32, marge: i32) -> Option<Zone> {
        (0..900).find_map(|i| {
            let r = (pres + i / 14).min(COTE / 2 - 4);
            let z = Zone { x: CENTRE.0 + a.i32(-r, r) - l / 2, y: CENTRE.1 + a.i32(-r, r) - h / 2, l, h };
            let loin = eloignement((z.x + l / 2, z.y + h / 2), CENTRE) >= pres;
            (loin && self.libre(z, marge)).then_some(z)
        })
    }

    fn batir(&mut self, usage: Usage, z: Zone) {
        for c in z.cases() { self.poser(c, Sol::Mur); }
        let (mx, my) = (z.x + z.l / 2, z.y + z.h / 2);
        let porte = [(mx, z.y - 1), (mx, z.y + z.h), (z.x - 1, my), (z.x + z.l, my)].into_iter().min_by_key(|&c| eloignement(c, CENTRE)).unwrap();
        self.poser(porte, Sol::Chemin);
        self.batiments.push(Batiment { usage, zone: z, porte, piece: None });
        self.amenager(self.batiments.len() - 1);
    }

    fn tracer(&mut self, de: Case) {
        let au_puits = (CENTRE.0, CENTRE.1 + 1);
        for c in self.chemin(de, au_puits).unwrap_or_default() { if self.sol(c) == Sol::Herbe { self.poser(c, Sol::Chemin); } }
    }

    pub fn premier(&self, u: Usage) -> Option<usize> { self.batiments.iter().position(|b| b.usage == u) }

    /// La case praticable la plus proche, si l'on vise un mur. On reste du même côté : qui vise un mur vise le dehors.
    pub fn praticable(&self, c: Case) -> Option<Case> {
        let c = (c.0.clamp(0, COTE - 1), c.1.clamp(0, COTE - 1));
        let b = if self.sol(c) == Sol::Mur { None } else { self.dans(c) };
        (0..12).find_map(|r| point(c).large(r).cases().filter(|&k| self.sol(k).passe() && self.dans(k) == b).min_by_key(|&k| (carre(k, c), k)))
    }

    /// Un pas dans cette direction. On contourne le coin d'un mur ou d'un arbre, on ne le traverse pas.
    pub fn glisser(&self, (x, y): (i32, i32), (dx, dy): (i32, i32), pas: i32) -> (i32, i32) {
        let libre = |(x, y): &(i32, i32)| self.sol((x.div_euclid(CASE), y.div_euclid(CASE))).passe();
        let milieu = (x + (x.div_euclid(CASE) * CASE + 50 - x).clamp(-pas, pas), y + (y.div_euclid(CASE) * CASE + 50 - y).clamp(-pas, pas));
        [(x + dx, y + dy), (x + dx, y), (x, y + dy)].into_iter().find(|c| *c != (x, y) && libre(c)).unwrap_or(milieu)
    }

    /// Le plus court chemin, case par case, sans la case de départ. À égalité, toujours le même.
    pub fn chemin(&self, de: Case, vers: Case) -> Option<Vec<Case>> {
        if !self.sol(vers).passe() || !self.dedans(de) { return None; }
        let id = |c: Case| (c.1 * COTE + c.0) as usize;
        let reste = |c: Case| { let (x, y) = ((c.0 - vers.0).abs(), (c.1 - vers.1).abs()); 10 * x.max(y) + 4 * x.min(y) };
        // Ce que coûte une case, zéro si l'on n'y passe pas.
        let peine = |c: Case| { let s = self.sol(c); if s.passe() { s.peine() } else { 0 } };
        // L'estime d'abord, la case ensuite, dans un seul nombre : il se compare d'un coup.
        let rang = |f: i32, i: usize| Reverse((f as u64) << 32 | i as u64);
        // Pour chaque case, ce qu'elle coûte et d'où l'on y vient. L'ardoise resserre d'un appel à l'autre : on n'en efface que ce qu'on a écrit.
        ARDOISE.with_borrow_mut(|Ardoise { cases, ecrites, file }| {
            for i in ecrites.drain(..) { cases[i as usize] = VIERGE; }
            cases.resize(self.sols.len(), VIERGE);
            file.clear();
            file.push(rang(reste(de), id(de)));
            cases[id(de)].0 = 0;
            ecrites.push(id(de) as u32);
            while let Some(Reverse(r)) = file.pop() {
                let (f, i) = ((r >> 32) as i32, r as u32 as usize);
                let c = (i as i32 % COTE, i as i32 / COTE);
                if c == vers {
                    let (mut v, mut k) = (vec![], i);
                    while k != id(de) { v.push((k as i32 % COTE, k as i32 / COTE)); k = cases[k].1 as usize; }
                    v.reverse();
                    return Some(v);
                }
                let ici = cases[i].0;
                if f > ici + reste(c) { continue; }
                let mut aller = |n: Case, p: i32, pas: i32| {
                    if p == 0 { return; }
                    let (g, k) = (ici + p * pas / 10, id(n));
                    if g >= cases[k].0 { return; }
                    if cases[k].0 == i32::MAX { ecrites.push(k as u32); }
                    cases[k] = (g, i as u32);
                    file.push(rang(g + reste(n), k));
                };
                let (x, y) = c;
                let [est, ouest, sud, nord] = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)].map(|n| { let p = peine(n); aller(n, p, 10); p });
                // On ne coupe pas les coins des murs : en biais, il faut que les deux côtés soient libres.
                for (n, cote, bout) in [((x + 1, y + 1), est, sud), ((x + 1, y - 1), est, nord), ((x - 1, y + 1), ouest, sud), ((x - 1, y - 1), ouest, nord)] {
                    if cote > 0 && bout > 0 { aller(n, peine(n), 14); }
                }
            }
            None
        })
    }
}

const VIERGE: (i32, u32) = (i32::MAX, u32::MAX);
#[derive(Default)]
struct Ardoise { cases: Vec<(i32, u32)>, ecrites: Vec<u32>, file: BinaryHeap<Reverse<u64>> }
thread_local! { static ARDOISE: std::cell::RefCell<Ardoise> = std::cell::RefCell::default(); }

/// Le tour le plus court qui enferme tous ces points, case par case.
fn pourtour(mut v: Vec<Case>) -> Vec<Case> {
    v.sort_unstable();
    v.dedup();
    let cote = |o: Case, a: Case, b: Case| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let demi = |v: &mut dyn Iterator<Item = Case>| { let mut h: Vec<Case> = vec![]; for p in v { while h.len() > 1 && cote(h[h.len() - 2], h[h.len() - 1], p) <= 0 { h.pop(); } h.push(p); } h.pop(); h };
    let mut h = demi(&mut v.iter().copied());
    h.extend(demi(&mut v.iter().rev().copied()));
    let mut tour = vec![];
    for (k, &a) in h.iter().enumerate() {
        let b = h[(k + 1) % h.len()];
        let mut c = a;
        // De côté ou de haut en bas, jamais en biais : un mur n'a pas de fente.
        while c != b {
            tour.push(c);
            let (dx, dy) = ((b.0 - c.0).signum(), (b.1 - c.1).signum());
            let en_large = (cote(a, b, (c.0 + dx, c.1)).abs(), 0) < (cote(a, b, (c.0, c.1 + dy)).abs(), (dx != 0) as i32);
            c = if dy == 0 || dx != 0 && en_large { (c.0 + dx, c.1) } else { (c.0, c.1 + dy) };
        }
    }
    tour
}
/// `ampleur` fois le sinus de `n / d`, sans la virgule. Le sinus de la machine n'est pas le même partout : l'eau d'une partie aurait pu changer de place d'un système à l'autre.
fn onde(ampleur: i32, n: i32, d: i32) -> i32 {
    const UN: i64 = 1 << 24;
    const TOUR: i64 = 105_414_357; // 2π
    let mut x = (n as i64 * UN / d as i64).rem_euclid(TOUR);
    let signe = if x >= TOUR / 2 { x -= TOUR / 2; -1 } else { 1 };
    x = x.min(TOUR / 2 - x);
    // x - x³/6 + x⁵/120 - …
    let (c, mut terme, mut s) = (x * x / UN, x, x);
    for k in 1..6 { terme = -terme * c / UN / (2 * k * (2 * k + 1)); s += terme; }
    (signe * ampleur as i64 * s / UN) as i32
}
/// Dans laquelle des douze parts d'un cadran tombe ce point : la 6 part vers la droite, puis on tourne.
fn heure_du_cadran(mut x: i32, mut y: i32) -> usize {
    let mut part = 6;
    if (x, y) == (0, 0) { return part; }
    while !(x > 0 && y >= 0) { (x, y) = (y, -x); part += 3; }
    // Trente degrés, puis soixante.
    (part + (3 * y * y >= x * x) as usize + (y * y >= 3 * x * x) as usize) % 12
}
fn point((x, y): Case) -> Zone { Zone { x, y, l: 1, h: 1 } }
pub fn carre(a: Case, b: Case) -> i32 { (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2) }
fn eloignement(a: Case, b: Case) -> i32 { (a.0 - b.0).abs().max((a.1 - b.1).abs()) }

#[cfg(test)]
mod essais {
    use super::*;

    /// Les calculs en entiers donnent ce que donnaient ceux à virgule : aucun village n'a bougé.
    #[test]
    #[allow(clippy::disallowed_methods)] // On compare justement à ce que calcule la machine.
    fn l_eau_reste_ou_elle_etait() {
        for d in 12..=19 { for n in -10..700 { for a in [3, 4] {
            assert_eq!(onde(a, n, d), (a as f32 * (n as f32 / d as f32).sin()) as i32, "{a} fois le sinus de {n}/{d}");
        } } }
        for x in -40..=40i32 { for y in -40..=40i32 {
            let t = (y as f32).atan2(x as f32) / std::f32::consts::TAU * 12.0 + 6.0;
            assert_eq!(heure_du_cadran(x, y), t as usize % 12, "({x}, {y})");
        } }
    }
}
