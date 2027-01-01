//! Le grand monde : un continent où tout le monde existe, des premiers débarqués aux millions qui en descendent.
//!
//! Repères : `Terre::creer()` puis `passer_un_an()`. `Taille` dit la grandeur du monde ;
//! `relief.rs`, `climat.rs`, `eaux.rs` et `carte.rs` font la terre ; `avant.rs` dit ce qu'elle gardait avant nous ;
//! `ames.rs`, `lieux.rs` et `registre.rs` les gens ; `des.rs` donne à chacun ses dés.
//! Un événement s'inscrit par `arrive()`, une mort par `mourir()`, un village par `fonder()`.

pub mod affiche;
pub mod ames;
pub mod annales;
pub mod avant;
pub mod bandes;
pub mod bataille;
pub mod bourses;
pub mod carte;
pub mod chercher;
pub mod cites;
pub mod climat;
pub mod coffre;
pub mod des;
pub mod dits;
pub mod eaux;
pub mod couve;
pub mod croire;
pub mod ecart;
pub mod etincelles;
pub mod etoiles;
pub mod etsi;
pub mod evts;
pub mod explorer;
pub mod feuilleton;
pub mod fiefs;
pub mod fiches;
pub mod film;
pub mod foi;
pub mod folie;
pub mod fond;
pub mod foyers;
#[macro_use]
pub mod garder;
pub mod descendre;
pub mod guerre;
pub mod image;
pub mod journee;
pub mod lieux;
pub mod loupe;
pub mod malheurs;
pub mod marche;
pub mod memoire;
pub mod melee;
pub mod mondes;
pub mod montage;
pub mod naissance;
pub mod noms;
pub mod nouvelle;
pub mod pestes;
pub mod peuples;
pub mod registre;
pub mod releve;
pub mod relief;
pub mod rendre;
pub mod routes;
pub mod rue;
pub mod saisons;
pub mod savoirs;
pub mod siege;
pub mod siens;
pub mod tables;
pub mod traces;
pub mod verre;
pub mod vies;
pub mod villes;
pub mod vue;

use ames::*;
use avant::Avant;
use bandes::{Horde, Troupe};
use bataille::Bataille;
use carte::{Carte, SERRE};
use des::{ensemble, Cle, Des};
use evts::{Eid, Evt, Genre, NULLE_PART, RIEN};
use etincelles::Tension;
use fiefs::{Coutume, Fief, Figure, Maison};
use foi::Croyances;
use guerre::{Armee, Captif, Guerre};
use lieux::{An, Lieu, Pourquoi};
use malheurs::Malheurs;
use peuples::Peuple;
use registre::{Fin, Registre};
use routes::Voies;
use saisons::{vaut, Saison};
use savoirs::Savoirs;
use villes::{Banque, Chantier};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Une case de la carte fait quatre points de côté : quatre kilomètres.
pub const PAS: usize = 4;
/// En dessous, personne ne s'arrête : la toundra, le sable, la pierre.
const MAIGRE: f32 = 22.0 * SERRE;

/// Combien de mois du monde passent entre deux secondes réelles quand on le regarde vivre, au départ : un an par seconde.
/// Ce n'est que le pas de celui qui regarde ; le monde, lui, ne s'en soucie pas.
pub const RYTHME_DEFAUT: f32 = 12.0;

/// `x` élevé à la puissance `num / 32`, par racines carrées et multiplications : `powf` dépendrait de la machine.
fn racine_puissance(x: f32, num: u32) -> f32 {
    let mut r = x;
    for _ in 0..5 { r = r.sqrt(); }
    let (mut haut, mut bas, mut n) = (1.0f32, r, num);
    while n > 0 {
        if n & 1 == 1 { haut *= bas; }
        bas *= bas;
        n >>= 1;
    }
    haut
}

/// Le logarithme en base deux, approché linéairement entre deux puissances de deux : assez pour une part de terre, et sans `log2`.
fn log2_approche(x: f32) -> f32 {
    let bits = x.to_bits();
    let e = ((bits >> 23) & 0xff) as i32 - 127;
    let m = f32::from_bits((bits & 0x007f_ffff) | 0x3f80_0000);
    e as f32 + (m - 1.0)
}

/// La grandeur d'un monde. Le village, c'est le petit monde de [`crate::sim`], celui qu'on joue.
///
/// Trois tailles ont un nom ; au-delà, un monde fait `LARGEURxHAUTEUR` kilomètres, et rien ne le plafonne.
/// `Taille::auto()` prend la plus grande que la machine peut porter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Taille { l: u32, h: u32 }

/// Les trois tailles nommées gardent leur nom propre (Royaume, Continent, Monde) pour qu'aucun appel ne change : ce sont des constantes, pas des variantes.
#[allow(non_upper_case_globals)]
impl Taille {
    pub const Royaume: Taille = Taille { l: 768, h: 512 };
    pub const Continent: Taille = Taille { l: 2048, h: 1280 };
    pub const Monde: Taille = Taille { l: 4096, h: 2304 };
    pub const TOUTES: [Taille; 3] = [Taille::Royaume, Taille::Continent, Taille::Monde];
    pub fn nom(self) -> String {
        match self { Taille::Royaume => "royaume".into(), Taille::Continent => "continent".into(), Taille::Monde => "monde".into(), _ => format!("{}x{}", self.l, self.h) }
    }
    /// Le nom tel qu'on le lit dans une phrase : « Le royaume », « Le monde de 8192 × 4608 km ».
    pub fn titre(self) -> String {
        match self { Taille::Royaume => "Le royaume".into(), Taille::Continent => "Le continent".into(), Taille::Monde => "Le monde".into(), _ => format!("Le monde de {} × {} km", self.l, self.h) }
    }
    /// Largeur et hauteur de la carte. Un point fait un kilomètre.
    pub fn points(self) -> (usize, usize) { (self.l as usize, self.h as usize) }
    pub fn largeur(self) -> u32 { self.l }
    pub fn hauteur(self) -> u32 { self.h }
    /// Combien de gens il faut pour faire figure de quelqu'un : un duc d'ici serait un comte là-bas.
    pub fn mesure(self) -> i64 {
        match self { Taille::Royaume => 18_000, Taille::Continent => 32_000, Taille::Monde => 45_000, _ => (18_000.0 * racine_puissance(self.l as f32 / 768.0, 18)).round() as i64 }
    }
    fn part_de_terre(self) -> f32 {
        match self { Taille::Royaume => 0.46, Taille::Continent => 0.44, Taille::Monde => 0.36, _ => (0.36 - 0.02 * log2_approche(self.l as f32 / 4096.0)).max(0.22) }
    }
    /// Une taille écrite à la main : `royaume`, `continent`, `monde`, ou `LARGEURxHAUTEUR` (par exemple `8192x4608`).
    pub fn depuis_texte(s: &str) -> Option<Taille> {
        if let Some(t) = Taille::TOUTES.into_iter().find(|t| t.nom() == s) { return Some(t); }
        let (l, h) = s.split_once(['x', 'X', '×'])?;
        let (l, h): (u32, u32) = (l.parse().ok()?, h.parse().ok()?);
        (l >= 256 && h >= 256 && l <= 65_536 && h <= 65_536).then_some(Taille { l, h })
    }
    /// La plus grande taille que cette machine peut porter, selon sa mémoire libre et son disque.
    /// On ne lui prend que `PART_MEMOIRE` pour cent de l'une et `PART_DISQUE` pour cent de l'autre : le reste est à la machine.
    pub fn auto() -> Taille { Taille::auto_selon(Taille::memoire_libre(), Taille::disque_libre()) }
    /// Ce qu'on accepte de prendre à la machine, en pour cent de ce qu'elle a de libre.
    const PART_MEMOIRE: u64 = 60;
    const PART_DISQUE: u64 = 80;
    /// Le choix, à partir de la mémoire libre et du disque libre, en octets. À part pour pouvoir l'essayer.
    pub fn auto_selon(memoire: u64, disque: u64) -> Taille {
        let (memoire, disque) = (memoire / 100 * Taille::PART_MEMOIRE, disque / 100 * Taille::PART_DISQUE);
        let tient = |t: Taille| Taille::pendant(t) <= memoire && Taille::garde(t) <= disque;
        let mut choix = Taille::Royaume;
        for t in [Taille::Continent, Taille::Monde] { if tient(t) { choix = t; } }
        // Sans plafond fixe : tant que la machine suit, on double. Le garde-fou n'arrête que le débordement des nombres.
        let mut t = Taille::Monde;
        while t.l < 131_072 {
            t = Taille { l: t.l * 2, h: t.h * 2 };
            if tient(t) { choix = t; } else { break; }
        }
        choix
    }
    /// La racine carrée entière d'un nombre, sans flottant : deux machines en donnent toujours le même chiffre.
    fn racine_entiere(n: u64) -> u64 {
        let (mut bas, mut haut) = (0u64, 1u64 << 32);
        while bas + 1 < haut {
            let m = bas + (haut - bas) / 2;
            if m.saturating_mul(m) <= n { bas = m; } else { haut = m; }
        }
        bas
    }
    /// Combien de mémoire il faut, en octets, pour faire vivre ce monde : mesuré sur les trois tailles connues.
    /// Mille ans, graine 1 : le royaume (768 × 512) a pris 1 315 Mo au plus haut, le continent (2 048 × 1 280) 3 280 Mo,
    /// le monde (4 096 × 2 304) 5 823 Mo. Le besoin suit la racine de la surface — moins vite que les points —
    /// et la droite qui passe au plus près de ces mesures donne 216 Mo + 1 837 kilooctets par racine de point.
    /// On la majore de 40 % : une taille non mesurée (8 192 × 4 608, 16 384 × 9 216…) garde ainsi de quoi respirer.
    fn pendant(t: Taille) -> u64 {
        let points = t.l as u64 * t.h as u64;
        1_400 * (216_000_000 + 1_837_000 * Taille::racine_entiere(points)) / 1000
    }
    /// Combien tient sur le disque un monde de cette taille, gardé au bout de mille ans : mesuré sur les tailles connues.
    /// Royaume : 366 Mo (état 181, vies 184) ; continent : 744 Mo (état 467, vies 277) ; monde : 959 Mo (état 639, vies 320).
    /// D'où 120 Mo + 330 000 octets par racine de point, majorés de 15 %.
    fn garde(t: Taille) -> u64 {
        let points = t.l as u64 * t.h as u64;
        1_150 * (120_000_000 + 330_000 * Taille::racine_entiere(points)) / 1000
    }
    /// Ce que la machine a de libre, en octets : `/proc/meminfo` sur Linux, sinon rien de sûr.
    fn memoire_libre() -> u64 {
        let texte = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let kb = texte.lines().find_map(|l| l.strip_prefix("MemAvailable:")).and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse::<u64>().ok());
        kb.unwrap_or(0) * 1024
    }
    /// Ce que le disque qui porte le dossier a de libre, en octets. On demande à `df` ; sans lui, on suppose que non.
    fn disque_libre() -> u64 {
        let Ok(sortie) = std::process::Command::new("df").args(["-Pk", "."]).output() else { return 0 };
        let texte = String::from_utf8_lossy(&sortie.stdout).into_owned();
        // La dernière ligne : le point de montage, puis deux nombres en blocs de mille octets.
        texte.lines().last().and_then(|l| l.split_whitespace().rev().nth(2)).and_then(|n| n.parse::<u64>().ok()).map_or(0, |kb| kb * 1000)
    }
    /// Combien de fois le royaume, pour les grandeurs qui suivent la surface : un fief de ce monde
    /// là où le royaume en a un.
    pub fn fois(self) -> f32 { racine_puissance(self.l as f32 * self.h as f32 / (768.0 * 512.0), 29) }
    /// Les mines : combien de fois le royaume.
    pub fn mines(self) -> u32 { match self { Taille::Royaume => 1, Taille::Continent => 6, Taille::Monde => 18, _ => self.fois().round().max(1.0) as u32 } }
    /// Les degrés de latitude d'un bord à l'autre de la carte.
    pub fn latitudes(self) -> (f32, f32) { match self { Taille::Royaume => (3.5, 12.5), Taille::Continent => (-1.5, 21.0), Taille::Monde => (-12.0, 27.0), _ => { let s = self.h as f32 / 57.0; (8.0 - s / 2.0, 8.0 + s / 2.0) } } }
    /// Combien de lacs dans le monde.
    pub fn lacs(self) -> usize { match self { Taille::Royaume => 7, Taille::Continent => 34, Taille::Monde => 90, _ => (7.0 * racine_puissance(self.l as f32 * self.h as f32 / (768.0 * 512.0), 26)).round().max(1.0) as usize } }
    /// Les sites des royaumes d'avant : combien de mondes il faut pour faire celui-ci.
    pub fn sites(self) -> usize { match self { Taille::Royaume => 9, Taille::Continent => 21, Taille::Monde => 39, _ => (9.0 * racine_puissance(self.l as f32 * self.h as f32 / (768.0 * 512.0), 15)).round().max(1.0) as usize } }
    /// Combien de fois le royaume pour les choses rares : fleuves qui bougent, bêtes, pestes.
    pub fn rares(self) -> u32 { match self { Taille::Royaume => 1, Taille::Continent => 5, Taille::Monde => 14, _ => racine_puissance(self.l as f32 * self.h as f32 / (768.0 * 512.0), 27).round().max(1.0) as u32 } }
    /// Combien de plaques sous la terre.
    pub fn plaques(self) -> usize { match self { Taille::Royaume => 5, Taille::Continent => 9, Taille::Monde => 20, _ => (5.0 * self.fois()).round().max(2.0) as usize } }
    /// Combien de volcans.
    pub fn volcans(self) -> usize { match self { Taille::Royaume => 3, Taille::Continent => 11, Taille::Monde => 30, _ => (3.0 * racine_puissance(self.l as f32 * self.h as f32 / (768.0 * 512.0), 29)).round().max(1.0) as usize } }
    /// La part de la largeur que fait un continent, quand on le voit de loin.
    pub fn grand(self) -> f32 { match self { Taille::Royaume => 0.52, Taille::Continent => 0.40, Taille::Monde => 0.24, _ => 0.24 * racine_puissance(4096.0 / self.l as f32, 8) } }
    /// La part de terre : plus le monde est grand, plus la mer y prend de place.
    pub fn terre(self) -> f32 { self.part_de_terre() }
}

pub struct Terre {
    pub graine: u64,
    pub taille: Taille,
    /// Combien de mois du monde sont une seconde réelle, choisi au départ : le pas de celui qui le regarde, pas une règle du monde.
    pub rythme: f32,
    pub carte: Carte,
    /// Ce que la terre gardait avant le débarquement : le peuple d'avant, le jour de sa chute, et les sites qu'on voit encore (`avant.rs`).
    pub avant: Avant,
    pub date: Date,
    pub lieux: Vec<Lieu>,
    /// Combien de gens y vivaient au dernier compte.
    pub gens: usize,
    /// À qui est chaque case : le numéro du lieu, plus un. Zéro : à personne.
    pub tenu: Vec<u16>,
    pub registre: Registre,
    pub peuples: Vec<Peuple>,
    /// Ce que les outils de chaque peuple ajoutent à la terre, sur cent.
    pub outils: Vec<i32>,
    pub evts: Vec<Evt>,
    pub noms_pris: BTreeSet<String>,
    /// Ce que les volcans ont laissé dans le ciel, en dixièmes de degré.
    pub cendres: i32,
    pub fiefs: Vec<Fief>,
    /// Ceux qui ont juré à chaque fief.
    pub branches: Vec<Vec<u16>>,
    pub maisons: Vec<Maison>,
    /// Ceux dont on se souvient.
    pub figures: BTreeMap<Aid, Figure>,
    /// Combien ont régné sur une terre sous un même prénom, pour dire « Raoul III ». Se recompte des figures (`compter_les_regnes()`).
    regnes: BTreeMap<(u16, u16), u32>,
    /// Les terres dont le maître vient de mourir.
    pub vacances: Vec<(usize, Ame, Eid)>,
    /// Les maisons unies par un mariage, et jusqu'à quand cela compte.
    pub alliances: BTreeMap<(u16, u16), Date>,
    pub voies: Voies,
    /// Ce que vaut une ration, en millièmes de pièce.
    pub cours: i64,
    pub or_frappe: i64,
    pub or_perdu: i64,
    pub or_du_dragon: i64,
    pub troupes: Vec<Troupe>,
    pub hordes: Vec<Horde>,
    pub derniere_horde: Date,
    /// Ce qui s'amasse entre deux terres, entre deux peuples, entre deux maisons.
    pub tensions: BTreeMap<(u16, u16), Tension>,
    pub haines: BTreeMap<(u16, u16), (i32, Eid)>,
    pub griefs: BTreeMap<(u16, u16), (i32, Eid)>,
    /// Les bords de cette année : deux lieux qui se touchent, et leurs deux maîtres. Et combien de morts on s'y est déjà faits.
    pub bords: Vec<(usize, usize, usize, usize)>,
    pub affaires: BTreeMap<(u16, u16), u32>,
    pub guerres: Vec<Guerre>,
    /// Les guerres en cours, et qui se bat contre qui.
    pub actives: Vec<usize>,
    pub hostiles: BTreeSet<(u16, u16)>,
    pub armees: Vec<Armee>,
    pub batailles: Vec<Bataille>,
    pub prison: Vec<Captif>,
    /// Les lettres perdues : quand elles arrivent, où, et à qui.
    pub attentes: Vec<(Date, u16, Aid)>,
    /// Ce qui couve.
    pub malheurs: Malheurs,
    pub foi: Croyances,
    pub savoirs: Savoirs,
    pub chantiers: Vec<Chantier>,
    pub banques: Vec<Banque>,
    pub memoire: memoire::Memoire,
    pub folie: folie::Folie,
    /// Le premier numéro donné chaque année : qui est né quand.
    pub annees: Vec<Aid>,
    /// « Et si cela n'était pas arrivé ? »
    pub interdits: Vec<Interdit>,
    pub annales: annales::Annales,
}

/// Là où quelqu'un se trouve.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ou { Lieu(usize), Armee(usize), Troupe(usize), Prison(u16), /// Nulle part, avec une armée entière.
    Creux(usize) }

/// Ce qu'on efface pour voir ce que le monde devient sans.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Interdit { pub genre: Genre, pub date: Date, pub lieu: u16, pub qui: Aid }

impl Terre {
    /// Des ruines d'un monde parti avant nous, et quelques centaines de gens qui débarquent. `registre` : où écrire les vies finies.
    pub fn creer(graine: u64, taille: Taille, registre: Option<&Path>) -> std::io::Result<Terre> { Terre::sur(Carte::dresser(graine, taille), graine, registre) }
    /// Sur une carte déjà faite, le premier jour : des bateaux arrivent.
    pub fn sur(carte: Carte, graine: u64, registre: Option<&Path>) -> std::io::Result<Terre> {
        let taille = carte.taille;
        let tenu = vec![0; carte.cases.len()];
        // La terre d'avant se dresse d'un coup, sur la carte, avec des dés à part : rien de l'histoire n'y entre, et elle n'y touche pas.
        let avant = Avant::dresser(graine, &carte);
        let mut t = Terre {
            graine, taille, rythme: RYTHME_DEFAUT, carte, avant, date: DEBARQUEMENT, lieux: vec![], gens: 0, tenu,
            registre: Registre::new(registre)?, peuples: vec![], outils: vec![100], evts: vec![],
            noms_pris: BTreeSet::new(), cendres: 0, fiefs: vec![], branches: vec![], maisons: vec![],
            figures: BTreeMap::new(), regnes: BTreeMap::new(), vacances: vec![], alliances: BTreeMap::new(),
            voies: Voies::default(), cours: 1, or_frappe: 0, or_perdu: 0, or_du_dragon: 0,
            troupes: vec![], hordes: vec![], derniere_horde: 0, tensions: BTreeMap::new(),
            haines: BTreeMap::new(), griefs: BTreeMap::new(), bords: vec![], affaires: BTreeMap::new(),
            guerres: vec![], actives: vec![], hostiles: BTreeSet::new(), armees: vec![], batailles: vec![],
            prison: vec![], attentes: vec![], malheurs: Malheurs::default(), foi: Croyances::default(),
            savoirs: Savoirs::default(), chantiers: vec![], banques: vec![], memoire: memoire::Memoire::default(),
            folie: folie::Folie::default(), annees: vec![], interdits: vec![], annales: annales::Annales::default(),
        };
        t.debarquer();
        Ok(t)
    }

    pub fn cle(&self, regle: &str) -> Cle { Cle::new(self.graine, regle, self.date as i64) }
    /// Une distance pensée à l'échelle du royaume, mise à l'échelle de la carte : à largeur égale, identique.
    pub fn portee(&self, km: i32) -> i32 { km * self.carte.l as i32 / 768 }
    pub fn an(&self) -> i32 { an(self.date) }
    pub fn population(&self) -> usize { self.lieux.iter().map(|l| l.ames.len()).sum::<usize>() + self.armees.iter().map(|a| a.hommes.len() + a.suite.len()).sum::<usize>() + self.troupes.iter().map(|t| t.hommes.len()).sum::<usize>() + self.prison.len() + self.folie.creux.iter().map(|c| c.hommes.len()).sum::<usize>() }
    /// Est-ce cela qu'on a effacé ?
    pub fn interdit(&self, genre: Genre, lieu: usize, qui: Aid) -> bool { self.interdits.contains(&Interdit { genre, date: self.date, lieu: lieu as u16, qui }) }

    /// Peut-on refaire le monde sans cela ? Une affaire de borne, un navire, une digue : ce qui aurait pu ne pas être. Chacun de ces genres demande `interdit()` avant d'arriver.
    pub fn peut_s_effacer(&self, e: Eid) -> bool {
        use Genre::*;
        matches!(self.evts[e as usize].genre, Querelle | Guerre | Ligue | Pretendant | Peste | Danse | Horde | Gueux | Culte | Schisme | Croisade | Coupe | AnneesVolees | FausseLettre | Genie | Eruption | Tremblement | DigueRompue | Vague | Incendie | Verre)
    }
    /// Ce qu'il faut interdire pour que cet événement n'arrive pas.
    pub fn sans(&self, e: Eid) -> Interdit { let x = &self.evts[e as usize]; Interdit { genre: x.genre, date: x.date, lieu: x.lieu, qui: x.qui[0] } }

    /// Inscrit un événement. Une cause précède toujours son effet.
    pub fn arrive(&mut self, mut e: Evt) -> Eid {
        e.date = self.date;
        debug_assert!(e.pourquoi().all(|c| (c as usize) < self.evts.len() && self.evts[c as usize].date <= e.date), "{e:?}");
        self.evts.push(e);
        (self.evts.len() - 1) as Eid
    }

    /// Quelqu'un meurt. S'il tenait une terre, elle n'a plus de maître.
    pub fn mourir(&mut self, a: &Ame, lieu: usize, fin: Fin, evt: Option<Eid>) {
        self.registre.mourir(a, self.date, lieu, fin, evt);
        if !a.a(CONNU) { return; }
        let Some(x) = self.figures.get_mut(&a.id) else { return };
        (x.mort, x.fin) = (Some(self.date), fin);
        let f = x.fief as usize;
        if f < self.fiefs.len() && self.fiefs[f].seigneur == a.id {
            self.fiefs[f].seigneur = 0;
            let e = evt.unwrap_or(self.fiefs[f].evt);
            if !self.cacher(f, a, lieu, fin, evt) { self.vacances.push((f, *a, e)); }
        }
    }
    /// Les terres sans maître en retrouvent un, bon ou mauvais.
    pub(crate) fn pourvoir(&mut self) { while let Some((f, a, e)) = self.vacances.pop() { self.heriter(f, a, e); } }

    // ---------- Les premiers ----------

    /// Ils arrivent par la mer, avec des enfants, des outils et du grain pour deux ans. D'où, personne ne le saura.
    fn debarquer(&mut self) {
        let c = &self.carte;
        let bon = |i: usize| { let k = &c.cases[i]; if c.ile[i] != 1 || !k.cote || (k.nourrit as f32) < 60.0 * SERRE { return 0; } self.alentour(i, 3).map(|j| c.cases[j].nourrit as i32).sum::<i32>() + (k.fleuve as i32).min(400) + if (6..18).contains(&k.chaud) { 500 } else { 0 } };
        let ici = (0..c.cases.len()).max_by_key(|&i| (bon(i), std::cmp::Reverse(i))).unwrap();
        let cle = self.cle("premiers");
        let mut gens: Vec<Ame> = vec![];
        // Autant de couples que la taille du monde le demande : un royaume se remplit de cent quatre-vingt-dix, un monde de près de cinq cents.
        let couples = (self.taille.mesure() / 95).max(190) as u64;
        for k in 0..couples {
            let mut d = cle.pour(k);
            let age = |d: &mut Des| d.entre(19, 38) * 12 + d.entre(0, 11);
            let famille = noms::surnommer(0, &mut d);
            // Le don est venu avec eux : cinq ou six personnes le portent, sans le savoir.
            let sang = |d: &mut Des| d.sur(1, 58) as u8;
            let mut lui = Ame { etoile: Etoile(d.brut() as u32), ne: (self.date - age(&mut d)) as u16, prenom: noms::donner(0, false, &mut d), famille, sang: sang(&mut d), ..Ame::default() };
            let mut elle = Ame { etoile: Etoile(d.brut() as u32), ne: (self.date - age(&mut d) + 24) as u16, prenom: noms::donner(0, true, &mut d), famille: noms::surnommer(0, &mut d), etat: FEMME, sang: sang(&mut d), ..Ame::default() };
            self.registre.naitre(&mut lui, 0);
            self.registre.naitre(&mut elle, 0);
            (lui.conjoint, elle.conjoint) = (elle.id, lui.id);
            let age_d_elle = elle.age(self.date);
            for rang in 0..d.n((age_d_elle as u32 - 16) / 5 + 1) as i32 {
                // Des frères et sœurs : à chacun son étoile, même s'ils débarquent le même jour.
                let mut e = lieux::naitre(&elle, &lui, rang - 9, 0, &[], &mut d);
                e.ne = (self.date - d.entre(1, ((age_d_elle - 17) * 12).max(2))) as u16;
                self.registre.naitre(&mut e, 0);
                elle.enfants += 1; lui.enfants += 1;
                gens.push(e);
            }
            gens.extend([lui, elle]);
        }
        gens.sort_by_key(|a| a.id);
        let chef = gens.iter().filter(|a| a.age(self.date) > 25).max_by_key(|a| (a.trait_(Trait::Ambition) + a.trait_(Trait::Courage), a.id)).unwrap().id;
        let n = gens.len();
        let e = self.arrive(Evt::new(Genre::Debarquement).a(0).qui(chef).n(n as i32, 0));
        self.peuples.push(Peuple { nom: String::new(), style: 0, parent: None, ne: self.date, berceau: 0, evt: e, accent: [0.0; 3], modes: vec![], coutume: Coutume::au_hasard(&mut cle.pour(1u64 << 40)), egaux: cle.pour(1u64 << 41).pct(30) });
        self.fonder(gens, ici, NULLE_PART as usize, 0, [0.0; 3], Pourquoi::Terrain, e);
        self.lieux[0].grain = n as i64 * 200;
        self.peuples[0].nom = peuples::gentile(&self.lieux[0].nom, 0);
    }

    // ---------- Fonder ----------

    /// Les cases à moins de `r` cases, celle du milieu d'abord.
    pub fn alentour(&self, i: usize, r: i32) -> impl Iterator<Item = usize> {
        let (l, h) = (self.carte.l as i32, self.carte.h as i32);
        let (x, y) = (i as i32 % l, i as i32 / l);
        (0..=r).flat_map(move |k| (-k..=k).flat_map(move |b| (-k..=k).filter(move |a| a.abs().max(b.abs()) == k).map(move |a| (x + a, y + b)))).filter(move |&(a, b)| a >= 0 && b >= 0 && a < l && b < h && (a - x) * (a - x) + (b - y) * (b - y) <= r * r + 1).map(move |(a, b)| (b * l + a) as usize)
    }

    /// Des gens s'arrêtent là et y font un village. Son nom dit pourquoi.
    pub fn fonder(&mut self, gens: Vec<Ame>, case: usize, mere: usize, peuple: u16, accent: [f32; 3], pourquoi: Pourquoi, evt: Eid) -> usize {
        let k = self.lieux.len();
        let style = self.peuples[peuple as usize].style;
        let mut d = self.cle("nommer").pour(case as u64);
        let nom = self.nommer(case, style, pourquoi, &mut d);
        let port = self.alentour(case, 1).any(|i| self.carte.cases[i].cote || self.carte.cases[i].navigable());
        let culte = self.lieux.get(mere).map_or(0, |m| m.culte);
        let mut l = Lieu { nom, pourquoi, culte, case: case as u32, fonde: self.date, mere: mere as u16, grain: gens.len() as i64 * 60, ames: gens, peuple, accent, plein: self.date + 60, evt, faste: (0, self.date), port, ..Lieu::default() };
        l.ranger();
        self.lieux.push(l);
        self.defricher(k, 460);
        self.voisiner(k);
        k
    }

    /// Prend des terres autour du lieu, les plus proches d'abord, tant qu'il en manque.
    fn defricher(&mut self, k: usize, voulu: i32) -> bool {
        let case = self.lieux[k].case as usize;
        let libres: Vec<usize> = self.alentour(case, 3).filter(|&i| self.tenu[i] == 0 && self.carte.cases[i].terre()).collect();
        let mut pris = false;
        for i in libres {
            if self.lieux[k].terre >= voulu { break; }
            self.tenu[i] = k as u16 + 1;
            self.lieux[k].cases.push(i as u32);
            self.lieux[k].terre += self.carte.cases[i].nourrit as i32;
            pris = true;
        }
        pris
    }

    /// Qui habite à côté, et à quelle distance.
    fn voisiner(&mut self, k: usize) {
        let case = self.lieux[k].case as usize;
        let mut v: Vec<(i32, usize)> = vec![];
        for i in self.alentour(case, 9) { if self.tenu[i] > 0 { let j = self.tenu[i] as usize - 1; if j != k && !v.iter().any(|x| x.1 == j) && self.lieux[j].mort.is_none() { v.push((self.carte.distance(case, self.lieux[j].case as usize), j)); } } }
        v.sort_unstable();
        for &(km, j) in v.iter().take(8) {
            self.lieux[k].voisins.push((j as u16, km as u16));
            let w = &mut self.lieux[j].voisins;
            w.push((k as u16, km as u16));
            w.sort_unstable_by_key(|x| (x.1, x.0));
            w.truncate(10);
        }
    }

    fn nommer(&mut self, case: usize, style: u8, p: Pourquoi, d: &mut Des) -> String {
        for essai in 0..40 {
            let n = match p {
                Pourquoi::Neuf(m) if essai < 2 => { let n = &self.lieux[m as usize].nom; if n.starts_with("Neuve-") || n.starts_with("Nouvelle-") || n.starts_with("Les ") || n.contains("Saint") { continue } else { format!("{}-{}", if d.pct(50) { "Neuve" } else { "Nouvelle" }, n) } }
                Pourquoi::Fondateur(q) if essai < 3 => { let q = noms::prenom(self.registre.proche(q).map_or(0, |v| v.prenom)); match d.n(4) { 0 => format!("Ville-{q}"), 1 => format!("Mont-{q}"), 2 => format!("Pont-{q}"), _ => format!("Clos-{q}") } }
                Pourquoi::Souvenir(e) if essai < 9 => noms::souvenir(self.evts[e as usize].genre, d).to_string(),
                Pourquoi::Saint(q) if essai < 2 => { let v = self.registre.proche(q).copied().unwrap_or_default(); format!("{}-{}", if v.femme() { "Sainte" } else { "Saint" }, noms::prenom(v.prenom)) }
                _ => {
                    let c = &self.carte.cases[case];
                    // Ce qu'on voit d'abord.
                    let n = noms::lieu(style, d);
                    if style == 0 && essai < 12 { if c.cote && d.pct(22) { format!("Port-{}", n.split('-').next_back().unwrap_or(&n)) } else if c.lac && d.pct(40) { format!("{n}-le-Lac") } else { n } } else if essai > 24 { format!("{n}-{}", ["le-Haut", "le-Bas", "le-Vieux", "la-Forêt", "des-Champs", "sur-l'Eau"][d.n(6) as usize]) } else { n }
                }
            };
            if self.noms_pris.insert(n.clone()) { return n; }
        }
        let n = format!("{}-{}", noms::lieu(style, d), noms::lieu(style, d));
        self.noms_pris.insert(n.clone());
        n
    }

    /// Le meilleur endroit libre où refaire sa vie : de la bonne terre, de l'eau, et pas trop loin. Quand il n'y a plus rien, on regarde de l'autre côté de l'eau.
    fn chercher_une_terre(&self, k: usize, d: &mut Des) -> Option<usize> {
        let l = &self.lieux[k];
        let ici = l.case as usize;
        let c = &self.carte;
        let vaut_pour = |i: usize| -> i32 { self.alentour(i, 2).filter(|&j| self.tenu[j] == 0).map(|j| c.cases[j].nourrit as i32).sum::<i32>().min(700) + (c.cases[i].fleuve as i32).min(150) / 2 + if c.cases[i].cote { 30 } else { 0 } };
        // Le rayon grandit avec la carte : sur un monde, on entend parler d'une vallée plus loin que sur un royaume.
        let r = ((12 * self.carte.l / 768).max(12)) as i32;
        let mut mieux: Option<(i32, usize)> = None;
        for i in self.alentour(ici, r) {
            let x = &c.cases[i];
            if self.tenu[i] != 0 || (x.nourrit as f32) < MAIGRE || c.ile[i] != c.ile[ici] { continue; }
            let (km, v) = (c.distance(ici, i), vaut_pour(i));
            if v < 190 { continue; }
            let note = v - km * 5 - x.marche as i32 / 8 + d.entre(0, 60);
            if mieux.is_none_or(|m| note > m.0) { mieux = Some((note, i)); }
        }
        if mieux.is_some() { return mieux.map(|m| m.1); }
        self.partir_loin(ici, &vaut_pour, d)
    }
    /// On a entendu parler d'une vallée, de l'autre côté des montagnes. Ou bien une barque, une voile, une île au loin.
    fn partir_loin(&self, ici: usize, vaut_pour: &dyn Fn(usize) -> i32, d: &mut Des) -> Option<usize> {
        let c = &self.carte;
        let (x, y) = c.ou(ici);
        let mut mieux: Option<(i32, usize)> = None;
        // La portée des nouvelles lointaines grandit avec la carte, comme la voix qui porte.
        let portee = ((80 * self.carte.l / 768).max(80)) as i32;
        for _ in 0..70 {
            let (a, b) = (x + d.entre(-portee, portee), y + d.entre(-portee, portee));
            if a < 1 || b < 1 || a + 1 >= c.l as i32 || b + 1 >= c.h as i32 { continue; }
            let i = b as usize * c.l + a as usize;
            if !c.cases[i].terre() || c.ile[i] != c.ile[ici] || self.tenu[i] != 0 || (c.cases[i].nourrit as f32) < MAIGRE { continue; }
            let v = vaut_pour(i);
            if v < 260 { continue; }
            let note = v - c.distance(ici, i) * 2 / 3;
            if mieux.is_none_or(|m| note > m.0) { mieux = Some((note, i)); }
        }
        if mieux.is_some() { return mieux.map(|m| m.1); }
        if !c.cases[ici].cote && !self.alentour(ici, 2).any(|i| c.cases[i].cote) { return None; }
        for _ in 0..60 {
            let (x, y) = c.ou(ici);
            let (a, b) = (x + d.entre(-34, 34), y + d.entre(-34, 34));
            if a < 1 || b < 1 || a + 1 >= c.l as i32 || b + 1 >= c.h as i32 { continue; }
            let i = b as usize * c.l + a as usize;
            if !c.cases[i].cote || !c.cases[i].terre() || self.tenu[i] != 0 || vaut_pour(i) < 190 { continue; }
            return Some(i);
        }
        None
    }

    // ---------- L'année ----------

    /// L'hiver on s'est disputé, au printemps on décide, l'été on se bat, en septembre on moissonne, et l'on compte.
    pub fn passer_un_an(&mut self) {
        let debut = self.date;
        self.annees.push(self.registre.suivant());
        self.ouvrir_l_annee();
        for mois in 0..11 {
            self.date = debut + mois;
            if mois == 1 { self.conseils(); }
            self.etincelles(mois);
            self.malheurs(mois);
            if mois > 1 { self.campagne(mois); }
            self.pourvoir();
            self.bandes(mois);
            self.croyances(mois);
            self.folies(mois);
            if mois == 8 { self.vivre(); }
            self.noter_le_mois();
        }
        self.date = debut + 11;
        let annee = self.an();
        self.croupir();
        self.lettres();
        self.mages();
        self.verre();
        self.annee_des_fiefs();
        self.pourvoir();
        self.noces_des_grands();
        if annee % 5 == 1 { self.tracer_les_routes(); }
        if annee % 5 == 1 || self.voies.vieux { self.ranger_les_marches(); }
        self.vendre();
        self.user_l_or();
        self.villes();
        self.se_rappeler();
        self.folies_de_l_annee();
        self.apprendre_des_autres();
        if annee % 10 == 0 { self.parler(); }
        if annee % 30 == 0 { self.se_separer(); }
        self.noter_le_mois();
        self.noter_l_annee();
        let _ = self.registre.ranger();
        self.recoudre_les_liens();
        self.date = debut + 12;
    }

    /// Les liens conjugaux ne restent pas pendants : à la fin de l'année, comme les terres
    /// sans maître sont pourvues à la fin du mois, tout lien dont un côté est coupé ou parti
    /// sans l'autre est coupé des deux côtés. Les conjoints qui attendent (ATTEND) et les
    /// captifs sont exemptés, comme la loi les exempte. Sans dés : même graine, même monde.
    fn recoudre_les_liens(&mut self) {
        for l in &mut self.lieux { l.ranger(); }
        let mut coupures: Vec<(Aid, Aid)> = vec![];
        for l in &self.lieux {
            if l.mort.is_some() { continue; }
            for a in &l.ames {
                if a.conjoint == 0 || a.a(ATTEND) || a.metier == Metier::Captif { continue; }
                if !l.trouver(a.conjoint).is_some_and(|j| l.ames[j].conjoint == a.id) { coupures.push((a.id, a.conjoint)); }
            }
        }
        for (p, q) in coupures {
            if let Some((Ou::Lieu(l), _)) = self.trouver(p) {
                if let Some(k) = self.lieux[l].ames.iter().position(|a| a.id == p) {
                    let x = &mut self.lieux[l].ames[k];
                    if x.conjoint == q { x.conjoint = 0; x.etat = x.etat & !ATTEND | VEUF; }
                }
            }
            self.couper_le_lien_restant(p, q);
        }
    }

    /// La moisson, les morts, les berceaux, les noces : l'année de tout le monde.
    fn vivre(&mut self) {
        let annee = self.an();
        let saison = Saison::new(self.graine, annee, self.cendres);
        self.cendres = (self.cendres * 55 / 100).max(0);
        let styles: Vec<u8> = self.peuples.iter().map(|p| p.style).collect();
        let date = self.date;
        for p in &mut self.peuples { p.modes.retain(|m| m.2 > date); }
        let modes: Vec<Vec<(u16, u16)>> = self.peuples.iter().map(|p| p.modes.iter().map(|m| (m.0, m.1)).collect()).collect();
        let c = An { date, vie: self.cle("vivre"), noces: self.cle("noces"), berceau: self.cle("berceau"), depart: self.cle("depart"), outils: &self.outils, styles: &styles, modes: &modes, saison, ciel: &self.carte.ciel };
        let bilans = ensemble(self.gens, &mut self.lieux, |_, l| l.passer_l_an(&c));
        self.gens = 0;
        let mut faims = BTreeMap::new();
        let (mut fiancees, mut partants, mut essaims, mut libres) = (vec![], vec![], vec![], vec![]);
        for (k, b) in bilans.into_iter().enumerate() {
            for mut a in b.nes { self.registre.naitre(&mut a, k); self.lieux[k].ames.push(a); }
            for mut a in b.berceaux { self.registre.naitre(&mut a, k); self.registre.mourir(&a, self.date, k, Fin::Berceau, None); }
            if self.lieux[k].assiette < 66 { self.avoir_faim(k, &mut faims); }
            for (a, fin) in b.morts {
                let e = if fin == Fin::Faim { self.lieux[k].famine } else { None };
                if let Some(e) = e { self.evts[e as usize].n[0] += 1; }
                self.mourir(&a, k, fin, e);
            }
            fiancees.extend(b.noces.into_iter().map(|a| (k, a)));
            partants.extend(b.partants.into_iter().map(|a| (k, a)));
            libres.extend(b.libres);
            if b.essaim { essaims.push(k); }
            self.gens += self.lieux[k].ames.len();
        }
        self.voyager(fiancees, partants);
        self.essaimer(essaims);
        self.compter_les_absents();
        for a in libres { self.revenir(a); }
        for l in &mut self.lieux { l.ranger(); }
        self.pourvoir();
    }

    /// Un captif rentre là où il est né. Sept ans, dix ans. Il y a quelqu'un d'autre à sa table.
    fn revenir(&mut self, mut a: Ame) {
        let l = self.registre.proche(a.id).map_or(0, |v| v.lieu_ne) as usize;
        let l = if self.lieux[l].vivant() { l } else { self.autre_lieu(l) };
        if a.conjoint != 0 {
            let elle = self.lieux[l].ames.iter().position(|q| q.id == a.conjoint);
            match elle {
                Some(k) if self.lieux[l].ames[k].conjoint == a.id => self.lieux[l].ames[k].etat &= !ATTEND,
                Some(k) => {
                    let elle = self.lieux[l].ames[k];
                    let depuis = if a.marque != 0 && (a.marque as usize) < self.evts.len() { (self.date - self.evts[a.marque as usize].date) / 12 } else { 0 };
                    if elle.conjoint != 0 { let e = Some(a.marque).filter(|&m| m != 0 && (m as usize) < self.evts.len()); self.arrive(Evt::new(Genre::Revenant).a(l).qui(a.id).qui(elle.id).n(depuis, 0).car(e)); let conjoint = a.conjoint; a.conjoint = 0; self.couper_le_lien_restant(a.id, conjoint); } else { self.lieux[l].ames[k].conjoint = a.id; }
                }
                None => { let conjoint = a.conjoint; a.conjoint = 0; a.etat |= VEUF; self.couper_le_lien_restant(a.id, conjoint); }
            }
        }
        self.lieux[l].accueillir(a);
    }

    /// Le conjoint resté dans son lieu garde un lien pendant quand l'autre est coupé ailleurs :
    /// on le coupe ici aussi, des deux côtés. `p` est celui dont le lien vient d'être coupé, `q` l'autre.
    /// Recherche linéaire : on peut être en plein passage, avant que la liste ne soit rangée.
    fn couper_le_lien_restant(&mut self, p: Aid, q: Aid) {
        if q == 0 { return; }
        if let Some((Ou::Lieu(l), _)) = self.trouver(q) {
            if let Some(k) = self.lieux[l].ames.iter().position(|a| a.id == q) {
                let x = &mut self.lieux[l].ames[k];
                if x.conjoint == p { x.conjoint = 0; x.etat = x.etat & !ATTEND | VEUF; }
            }
        }
    }

    /// Quelqu'un part sans son conjoint (armée, prison, captivité) : celui qui reste attend, où qu'il soit.
    fn faire_attendre(&mut self, q: Aid) {
        if q == 0 { return; }
        if let Some((Ou::Lieu(l), _)) = self.trouver(q) {
            if let Some(k) = self.lieux[l].ames.iter().position(|a| a.id == q) { self.lieux[l].ames[k].etat |= ATTEND; }
        }
    }

    /// Dans tout un pays, la même famine. On compte ses morts à mesure.
    fn avoir_faim(&mut self, k: usize, faims: &mut BTreeMap<usize, Eid>) {
        let tete = self.tete_de(k).unwrap_or(1 << 20 | self.lieux[k].peuple as usize);
        let e = match faims.get(&tete) {
            Some(&e) => e,
            None => {
                let (l, d) = (&self.lieux[k], self.date);
                // Une guerre, une peste ou un fleuve sorti de son lit : ce qui est arrivé ici il y a peu.
                let plaie = Some(l.plaie).filter(|&p| p != RIEN && d - self.evts[p as usize].date < 60);
                let avant = l.famine.filter(|&p| d - self.evts[p as usize].date < 36);
                // Le ciel, la terre qui ne boit plus, ou ce que des hommes ont fait.
                let ciel = self.malheurs.ciel.filter(|c| c.1 > d).map(|c| c.0);
                let mut e = Evt::new(Genre::Famine).a(k).n(0, l.assiette).car(ciel).car(self.secheresse(k)).car(plaie).car(avant);
                if tete < 1 << 20 { e = e.trone(tete); }
                let e = self.arrive(e);
                faims.insert(tete, e);
                self.pendre_un_coupable(k, e);
                e
            }
        };
        self.lieux[k].famine = Some(e);
    }

    /// Celles qui vont se marier à côté, et ceux qui n'ont plus rien à faire ici.
    fn voyager(&mut self, fiancees: Vec<(usize, Ame)>, partants: Vec<(usize, Ame)>) {
        let cle = self.cle("route");
        for (noce, (k, a)) in fiancees.into_iter().map(|x| (true, x)).chain(partants.into_iter().map(|x| (false, x))) {
            let mut d = cle.pour(a.etoile);
            let v = &self.lieux[k].voisins;
            let vers = if noce { v[d.n(v.len() as u32) as usize].0 as usize } else {
                // Là où l'on mange, et de préférence là où il y a du monde : la ville où l'on vendait son grain, une fois sur deux.
                let m = self.voies.marche.get(k).copied().unwrap_or(NULLE_PART);
                if m != NULLE_PART && self.lieux[m as usize].assiette > 84 && d.pct(55) { m as usize } else { v.iter().map(|x| x.0 as usize).max_by_key(|&j| (self.lieux[j].assiette.min(110) * 4 + (self.lieux[j].ames.len() as i32 / 100).min(120) + d.entre(0, 40), j)).unwrap() }
            };
            let vers = if self.lieux[vers].vivant() { vers } else { k };
            self.lieux[vers].accueillir(a);
        }
    }

    fn essaimer(&mut self, v: Vec<usize>) {
        let cle = self.cle("essaim");
        for k in v {
            if self.lieux.len() >= NULLE_PART as usize - 1 { return; }
            let mut d = cle.pour(self.cle_lieu(k));
            // D'abord les terres d'à côté, s'il en reste.
            if self.lieux[k].terre < 620 && self.defricher(k, 620) { continue; }
            let Some(case) = self.chercher_une_terre(k, &mut d) else { self.lieux[k].plein = self.date + 12 * d.entre(9, 26); continue };
            let n = (self.lieux[k].ames.len() / 4).clamp(24, 70);
            let gens = self.lieux[k].essaimer(self.date, n, &mut d);
            if gens.len() < 14 { for a in gens { self.lieux[k].accueillir(a); } continue; }
            let meneur = gens.iter().filter(|a| a.age(self.date) >= 18).max_by_key(|a| (a.trait_(Trait::Ambition), a.id)).unwrap().id;
            // Il s'est passé quelque chose ici, autrefois. On le voit encore dans l'herbe.
            let pourquoi = if let Some(e) = self.souvenir_ici(case).filter(|_| d.pct(70)) { Pourquoi::Souvenir(e) } else { match d.n(10) { 0..=1 => Pourquoi::Neuf(k as u16), 2 => Pourquoi::Fondateur(meneur), _ => Pourquoi::Terrain } };
            let e = self.arrive(Evt::new(Genre::Fondation).a(self.lieux.len()).vers(k).qui(meneur).n(gens.len() as i32, 0).car(self.lieux[k].evt));
            let pourquoi = if pourquoi == Pourquoi::Terrain && d.pct(24) { self.un_saint(k).map_or(pourquoi, Pourquoi::Saint) } else { pourquoi };
            let (peuple, accent) = (self.lieux[k].peuple, self.lieux[k].accent);
            self.fonder(gens, case, k, peuple, accent, pourquoi, e);
        }
    }

    /// Un lieu où il ne reste presque personne se vide : les derniers partent, et la forêt revient.
    fn compter_les_absents(&mut self) {
        for k in 0..self.lieux.len() {
            if self.lieux[k].mort.is_some() || self.lieux[k].ames.len() >= 9 { continue; }
            let gens = std::mem::take(&mut self.lieux[k].ames);
            let vers = self.lieux[k].voisins.iter().map(|v| v.0 as usize).find(|&j| self.lieux[j].vivant());
            let dernier = gens.last().map_or(0, |a| a.id);
            let Some(vers) = vers.or_else(|| (0..self.lieux.len()).find(|&j| j != k && self.lieux[j].vivant())) else { self.lieux[k].ames = gens; continue };
            for a in gens { self.lieux[vers].accueillir(a); }
            self.arrive(Evt::new(Genre::Abandon).a(k).vers(vers).qui(dernier).n(self.lieux[k].faste.0 as i32, an(self.lieux[k].fonde)).car(Some(self.lieux[k].plaie).filter(|&p| p != RIEN && self.date - self.evts[p as usize].date < 240)).car(self.lieux[k].famine).car(self.lieux[k].evt));
            self.fermer_le_lieu(k);
        }
    }

    pub(crate) fn fermer_le_lieu(&mut self, k: usize) {
        self.lieux[k].mort = Some(self.date);
        let or = self.lieux[k].or;
        self.payer(bourses::Bourse::Lieu(k as u16), bourses::Bourse::Perdu, or);
        for i in std::mem::take(&mut self.lieux[k].cases) { self.tenu[i as usize] = 0; }
        for (j, _) in std::mem::take(&mut self.lieux[k].voisins) { self.lieux[j as usize].voisins.retain(|v| v.0 as usize != k); }
    }

    /// Où quelqu'un se trouve en ce moment. Personne : il est mort, ou il n'est pas né.
    pub fn trouver(&self, p: Aid) -> Option<(Ou, Ame)> {
        let v = self.registre.proche(p)?;
        // Chez lui, d'abord ; puis partout.
        let chez = v.lieu_ne as usize;
        for l in std::iter::once(chez).chain(0..self.lieux.len()) { if let Some(a) = self.lieux.get(l).and_then(|l| l.ames.iter().find(|a| a.id == p)) { return Some((Ou::Lieu(l), *a)); } }
        for (k, a) in self.armees.iter().enumerate() { if let Some(h) = a.hommes.iter().map(|h| &h.ame).chain(a.suite.iter().map(|x| &x.1)).find(|a| a.id == p) { return Some((Ou::Armee(k), *h)); } }
        for (k, t) in self.troupes.iter().enumerate() { if let Some(h) = t.hommes.iter().find(|h| h.ame.id == p) { return Some((Ou::Troupe(k), h.ame)); } }
        for (k, c) in self.folie.creux.iter().enumerate() { if let Some(h) = c.hommes.iter().find(|h| h.ame.id == p) { return Some((Ou::Creux(k), h.ame)); } }
        self.prison.iter().find(|c| c.ame.id == p).map(|c| (Ou::Prison(c.chez), c.ame))
    }

    /// Ce que vaut l'endroit pour qui sème, une année ordinaire : zéro, rien n'y pousse.
    pub fn douceur(&self, case: usize) -> f32 { vaut(self.carte.ciel.chaud[case], self.carte.ciel.pluie[case]) }

    /// Tout ce qui doit être vrai, à chaque instant. Rend les fautes.
    pub fn lois(&self) -> Vec<String> {
        let mut f = vec![];
        let mut vus = 0u64;
        for (k, l) in self.lieux.iter().enumerate() {
            if l.mort.is_some() && !l.ames.is_empty() { f.push(format!("{} est mort, et {} personnes y vivent", l.nom, l.ames.len())); }
            // En ordre, et personne deux fois.
            if let Some(w) = l.ames.windows(2).find(|w| w[0].id >= w[1].id) { f.push(format!("{} : la liste n'est pas en ordre, ou {} y est deux fois", l.nom, w[0].id)); continue; }
            for a in &l.ames {
                vus += 1;
                if !self.registre.vit(a.id) { f.push(format!("{} est mort au registre, et vit {}", a.id, noms::a(&l.nom))); }
                if a.conjoint != 0 && !a.a(ATTEND) && a.metier != Metier::Captif && !l.trouver(a.conjoint).is_some_and(|j| l.ames[j].conjoint == a.id) { f.push(format!("{} a un conjoint qui n'est pas là ({})", a.id, a.conjoint)); }
            }
            for &i in &l.cases { if self.tenu[i as usize] as usize != k + 1 { f.push(format!("une terre {} est à deux villages", noms::de(&l.nom))); } }
            if f.len() > 12 { return f; }
        }
        for h in self.armees.iter().flat_map(|a| a.hommes.iter().map(|h| h.ame).chain(a.suite.iter().map(|x| x.1))).chain(self.troupes.iter().flat_map(|t| t.hommes.iter().map(|h| h.ame))).chain(self.prison.iter().map(|c| c.ame)).chain(self.folie.creux.iter().flat_map(|c| c.hommes.iter().map(|h| h.ame))) { vus += 1; if !self.registre.vit(h.id) { f.push(format!("{} est mort, et marche encore", h.id)); } }
        let nes = self.registre.suivant() as u64 - 1;
        if vus + self.registre.morts != nes { f.push(format!("{nes} naissances, {} morts, et {vus} vivants : il manque quelqu'un", self.registre.morts)); }
        if self.or_en_tout() != self.or_frappe { f.push(format!("{} pièces frappées, et {} quelque part", self.or_frappe, self.or_en_tout())); }
        self.lois_des_fiefs(&mut f);
        for (i, e) in self.evts.iter().enumerate() { if e.pourquoi().any(|c| c as usize >= i || self.evts[c as usize].date > e.date) { f.push(format!("l'événement {i} précède sa cause")); } }
        f
    }
}


const _: () = assert!(RIEN == u32::MAX);

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn effacer_un_jour_ne_change_rien_avant_lui() {
        let monde = |sans: Vec<Interdit>, ans: i32| { let mut t = Terre::creer(1, Taille::Royaume, None).unwrap(); t.interdits = sans; for _ in 0..ans { t.passer_un_an(); } t };
        let t = monde(vec![], 560);
        let qui = |x: &Evt| (x.genre, x.date, x.lieu, x.qui);
        for genre in [Genre::Querelle, Genre::Guerre, Genre::Tremblement] {
            let v: Vec<Eid> = (0..t.evts.len() as Eid).filter(|&e| t.evts[e as usize].genre == genre).collect();
            let e = v[v.len() / 2];
            assert!(t.peut_s_effacer(e));
            let w = monde(vec![t.sans(e)], ames::an(t.evts[e as usize].date) + 12);
            assert_eq!(t.evts.iter().zip(&w.evts).position(|(a, b)| qui(a) != qui(b)), Some(e as usize), "{genre:?} : le premier écart est ce qu'on a effacé");
            assert_eq!(w.lois(), Vec::<String>::new());
        }
    }

    /// Un lien conjugal coupé d'un côté doit l'être de l'autre, où que soit le conjoint.
    #[test]
    fn un_lien_conjugal_ne_reste_pas_pendant() {
        let mut t = Terre::creer(1, Taille::Royaume, None).unwrap();
        for _ in 0..30 { t.passer_un_an(); }
        // Un couple marié, dans le même lieu, lien réciproque.
        let mut couple = None;
        for (l, lieu) in t.lieux.iter().enumerate() {
            for a in &lieu.ames {
                if a.conjoint != 0 && lieu.ames.iter().any(|q| q.id == a.conjoint && q.conjoint == a.id) { couple = Some((l, a.id, a.conjoint)); break; }
            }
            if couple.is_some() { break; }
        }
        let Some((l, a, b)) = couple else { return };
        // L'un part ailleurs, comme le fait une déportation, et son lien à lui est coupé au retour.
        let vers = (0..t.lieux.len()).find(|&j| j != l && t.lieux[j].vivant()).unwrap();
        let mut parti = { let lieu = &mut t.lieux[l]; let k = lieu.ames.iter().position(|x| x.id == a).unwrap(); lieu.ames.remove(k) };
        parti.conjoint = 0;
        parti.metier = Metier::Captif;
        t.lieux[vers].accueillir(parti);
        t.lieux[l].ranger();
        t.lieux[vers].ranger();
        // Couper le lien restant doit couper aussi celui de l'autre, où qu'il soit.
        t.couper_le_lien_restant(a, b);
        let Some((Ou::Lieu(lb), _)) = t.trouver(b) else { panic!("l'autre est dans un lieu") };
        let restant = t.lieux[lb].ames.iter().find(|x| x.id == b).unwrap();
        assert_eq!(restant.conjoint, 0, "le lien est coupé des deux côtés");
        assert_ne!(restant.etat & VEUF, 0, "l'autre est veuf");
        assert!(t.lois().is_empty(), "{:?}", t.lois());
    }

    /// Celui qui part sans son conjoint le fait attendre, où qu'il soit.
    #[test]
    fn celui_qui_part_fait_attendre_son_conjoint() {
        let mut t = Terre::creer(1, Taille::Royaume, None).unwrap();
        for _ in 0..30 { t.passer_un_an(); }
        let mut couple = None;
        for (l, lieu) in t.lieux.iter().enumerate() {
            for a in &lieu.ames {
                if a.conjoint != 0 && lieu.ames.iter().any(|q| q.id == a.conjoint) { couple = Some((l, a.id, a.conjoint)); break; }
            }
            if couple.is_some() { break; }
        }
        let Some((l, _, b)) = couple else { return };
        t.faire_attendre(b);
        let Some((Ou::Lieu(lb), _)) = t.trouver(b) else { panic!("le conjoint est dans un lieu") };
        assert_ne!(t.lieux[lb].ames.iter().find(|x| x.id == b).unwrap().etat & ATTEND, 0, "il attend");
        // Même changé de lieu, on le retrouve.
        let vers = (0..t.lieux.len()).find(|&j| j != lb && t.lieux[j].vivant()).unwrap();
        let demenage = { let lieu = &mut t.lieux[lb]; let k = lieu.ames.iter().position(|x| x.id == b).unwrap(); lieu.ames.remove(k) };
        t.lieux[vers].accueillir(demenage);
        t.lieux[lb].ranger();
        t.lieux[vers].ranger();
        { let lieu = &mut t.lieux[vers]; let k = lieu.ames.iter().position(|x| x.id == b).unwrap(); lieu.ames[k].etat &= !ATTEND; }
        t.faire_attendre(b);
        assert_ne!(t.lieux[vers].ames.iter().find(|x| x.id == b).unwrap().etat & ATTEND, 0, "on le retrouve ailleurs");
        let _ = l;
    }

    /// Une taille sans nom se lit en toutes lettres ; les trois tailles nommées gardent leur nom.
    #[test]
    fn une_taille_s_ecrit_et_se_relit() {
        for s in ["royaume", "continent", "monde", "768x512", "8192x4608", "32768x18432"] {
            let t = Taille::depuis_texte(s).unwrap();
            assert_eq!(Taille::depuis_texte(&t.nom()), Some(t), "{s}");
            assert_eq!(t.points(), (t.largeur() as usize, t.hauteur() as usize));
        }
        assert_eq!(Taille::depuis_texte("8192x4608").unwrap().nom(), "8192x4608");
        assert_eq!(Taille::depuis_texte("12x12"), None, "trop petit");
        assert_eq!(Taille::depuis_texte("n'importe quoi"), None);
        // Les tailles nommées gardent leurs mesures ; plus loin, rien ne se contredit.
        assert_eq!(Taille::Monde.volcans(), 30);
        assert!(Taille::depuis_texte("16384x9216").unwrap().mesure() > Taille::Monde.mesure());
        assert!(Taille::depuis_texte("8192x4608").unwrap().mines() > Taille::Monde.mines());
        // L'auto prend ce que la machine porte, et jamais plus qu'à elle d'en donner.
        let t = Taille::auto_selon(8u64 << 30, 100u64 << 30);
        assert!(Taille::pendant(t) <= 8u64 << 30 && Taille::garde(t) <= 100u64 << 30);
        assert_eq!(t, Taille::Continent, "8 Go : le continent, et pas le monde qui demande 9 Go");
        assert_eq!(Taille::auto_selon(16u64 << 30, 100u64 << 30), Taille::Monde, "16 Go : le monde");
        assert_eq!(Taille::auto_selon(128u64 << 30, 200u64 << 30), Taille::depuis_texte("32768x18432").unwrap(), "128 Go : quatre fois le monde");
        assert_eq!(Taille::auto_selon(0, 0), Taille::Royaume, "sans rien savoir, le royaume");
        // Le disque peut refuser tout seul, même avec de la mémoire à revendre.
        assert_eq!(Taille::auto_selon(128u64 << 30, 1u64 << 30), Taille::Continent, "1 Go de disque : le monde n'y tient pas, le continent si");
    }

    /// Les lois tiennent année après année sur le plus grand monde : c'est là que les liens
    /// pendants sont apparus (an 642, puis an 912), et nulle part ailleurs.
    #[test]
    fn les_lois_tiennent_sur_le_grand_monde() {
        let mut t = Terre::creer(1, Taille::Monde, None).unwrap();
        for an in 1..=700 {
            t.passer_un_an();
            if an % 10 == 0 { let f = t.lois(); assert!(f.is_empty(), "an {an} : {f:?}"); }
        }
        assert!(t.lois().is_empty(), "{:?}", t.lois());
    }
}
