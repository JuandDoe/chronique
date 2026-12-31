//! La bulle : un seul lieu du monde, vu de près et en temps réel, avec ses vrais habitants.
//!
//! Tout y est en nombres entiers et se joue par tics. Une journée vécue ici vaut un mois dans la chronique,
//! qui avance chaque nuit à trois heures. Mêmes ordres aux mêmes tics, même monde.
//!
//! Repères : Un lieu vu de près, en temps réel : journées (`emploi()`, `corvee()`, `jour_de_marche()`), déplacements, paroles.

pub mod affaires;
mod ailleurs;
pub mod assemblees;
mod causeries;
mod journees;
pub mod animaux;
pub mod bande;
pub mod bataille;
pub mod besoins;
mod cartes;
pub mod betes;
mod age;
mod chansons;
pub mod ciel;
pub mod combat;
mod commandement;
pub mod commerce;
pub mod coups_bas;
pub mod defaites;
pub mod don;
mod destins;
mod dettes;
mod enquetes;
mod ennemis;
mod duels;
pub mod ecrans;
pub mod feu;
mod fleuve;
mod masques;
pub mod foi;
mod foyer;
pub mod hameau;
pub mod harnois;
mod mains;
mod maisons;
mod matiere;
pub mod mercenaires;
pub mod metiers;
mod guilde;
mod enfants;
mod nouvelles;
mod foires;
mod friches;
mod murs;
mod jeux;
mod mer;
mod mine;
pub mod partie;
pub mod peste;
pub mod plan;
mod proces;
pub mod hors_la_loi;
pub mod interieur;
pub mod pieces;
mod route;
mod ruines;
pub mod sauvage;
pub mod siege;
mod rescapes;
mod seigneurie;
mod serments;
pub mod session;
pub mod taches;
mod temoin;
pub mod tir;
mod regards;
pub mod visites;
pub mod voisinage;

use crate::alea::Alea;
use crate::export::{majuscule, Plume};
use crate::modele::*;
use crate::sim::Motif;
use affaires::*;
pub use ailleurs::Ailleurs;
use animaux::*;
pub use assemblees::{Assemblee, Rite};
use bande::*;
use bataille::*;
use besoins::*;
use betes::*;
use combat::*;
use commandement::*;
pub use harnois::{Harnois, Morceau, EnSac};
use commerce::*;
use defaites::*;
use enquetes::*;
use feu::*;
use foyer::*;
use hors_la_loi::*;
use plan::*;
use taches::*;
use tir::*;
use std::collections::BTreeMap;
use visites::*;

/// Ce qu'un comptoir propose : les mots, le prix, et ce que cela fait.
type Choses = Vec<(String, i64, besoins::Offre)>;

pub const TICS_PAR_SECONDE: u64 = 20;
/// Dix minutes de jeu.
pub const JOUR: u64 = 600 * TICS_PAR_SECONDE;
const HEURE: u64 = JOUR / 24;
/// Une case mesure cent centimètres. Toutes les positions sont en centimètres.
pub const CASE: i32 = 100;
/// À cette distance, on peut se parler.
const PORTEE: i32 = 220;

/// Ce que le joueur peut demander.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ordre {
    Aller(i32, i32),
    Parler(Pid),
    Arreter,
    /// Se battre. Contre quelqu'un qui est déjà à terre, c'est l'achever.
    Attaquer(Pid),
    /// Aller sur une bête : la combattre, ou la dépecer si elle est morte.
    Traquer(usize),
    Panser(Pid),
    Fouiller(Pid),
    /// Parer plus, frapper moins. Levée juste avant le coup, elle l'arrête.
    Garde(bool),
    /// Viser un membre, ou frapper comme cela vient.
    Viser(Option<Membre>),
    /// Appuyer le prochain coup : plus lent, plus lourd, et l'on voit venir.
    Appuyer,
    /// Un pas en arrière, face à l'autre.
    Esquiver,
    /// L'épaule en avant.
    Bousculer(Pid),
    /// Charger sur son dos quelqu'un qui est à terre, ou le poser.
    Porter(Pid),
    /// Vrai : l'arc reste au dos. Faux : on s'en sert.
    AuDos(bool),
    /// Donner ce qu'on exige de nous.
    Payer,
    /// Proposer à quelqu'un de nous suivre. À celui qui nous suit déjà : le laisser partir.
    Engager(Pid),
    /// Les ordres suivants vont à cette personne : soi-même, ou l'un des siens.
    Mener(Pid),
    /// Aller à la porte de ce bâtiment, voir ce qui s'y propose.
    Entrer(usize),
    /// Prendre ce choix du comptoir, à partir de zéro.
    Choisir(usize),
    /// Louer ses bras au champ le plus proche.
    Travailler,
    /// Voir ce qu'on peut bâtir là où l'on se tient.
    Batir,
    /// Monter en selle ou en descendre. De loin, siffler son cheval ; près de celui d'un autre, le voler.
    Monter,
    /// Aller fouiller le coffre de ce bâtiment.
    Ouvrir(usize),
    /// Exiger la bourse de quelqu'un.
    Detrousser(Pid),
    /// Donner à l'un des nôtres le meilleur de ce qu'on a dans le sac.
    Equiper(Pid),
    /// Mettre sur soi, ou sur l'un des nôtres, telle chose du sac ; ou la laisser là.
    Mettre(usize, Pid),
    Jeter(usize),
    /// Donner une tâche à l'un des nôtres, ou la lui ôter.
    Confier(Pid, Option<Emploi>),
    /// À l'étal : acheter un ballot (vrai), ou en vendre un.
    Troquer(Denree, bool),
    /// Changer d'habit et de nom, ou reprendre les siens.
    SeVetir,
    /// Se demander ce qu'on veut, et le jurer.
    Jurer,
    /// Vrai : que tous les nôtres restent où ils sont. Faux : qu'ils nous suivent.
    Tenir(bool),
    /// Crier un ordre aux siens, ou à la ligne qu'on mène : voir lesquels. Contre quelqu'un, s'il est montré.
    Crier(Option<Pid>),
    /// Laisser passer une année, sauf si quelqu'un vient nous trouver.
    Attendre,
    /// Appeler le don, sur quelqu'un ou sur soi.
    Invoquer(Option<Pid>),
    /// Après la mort : reprendre la vie d'un compagnon, ou celle d'un autre inconnu.
    Renaitre,
    /// Une fois mort, reprendre la vie de quelqu'un d'autre.
    Incarner(Pid),
    /// Sans personnage : regarder vivre ce lieu, ou suivre quelqu'un des yeux où qu'il aille.
    Voir(Lid), Suivre(Pid),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cible { Batiment(usize), Feu(usize), Champ(usize), Chantier(usize), Place, Sortie(usize), Puits,
    /// Devant une porte, à portée de voix.
    Seuil(usize),
    /// À moins de tant de pas de quelqu'un ou de quelque chose.
    Autour(Case, i32),
    /// Près de quelqu'un, où qu'il soit.
    Avec(Pid) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fait { Dort, Travaille, Mange, Boit, Prie, Flane, Joue, Garde, Part, Attend, SeBat, Fuit, SeRemet, Suit, Vient, Seaux,
    /// Au puits, un seau à la main.
    Puise }

/// Un vrai habitant, présent ici en chair et en os.
#[derive(Clone, Debug)]
pub struct Corps {
    pub qui: Pid,
    pub x: i32,
    pub y: i32,
    /// La direction du regard, en centimètres par tic.
    pub cap: (i32, i32),
    /// Dans quel bâtiment, s'il n'est pas dehors.
    pub dedans: Option<usize>,
    pub fait: Fait,
    cible: Option<Cible>,
    chemin: Vec<Case>,
    /// Ne bouge pas avant ce tic.
    pause: u64,
    /// Combien de fois le joueur lui a parlé : on ne répète pas la même chose.
    mots: usize,
    pub sante: Sante,
    pub arme: Arme,
    pub harnois: Harnois,
    /// L'arme est sortie.
    pub degaine: bool,
    /// Le joueur se tient en garde.
    pub garde: bool,
    /// Le tic du dernier coup reçu.
    pub touche: u64,
    combat: Combat,
    main: mains::Main,
}

/// Une bulle derrière une vitre : on voit tout, on ne touche à rien. L'image ne tient que cela, et n'a que deux gestes : donner un ordre, laisser passer un instant.
pub struct Vitre(Bulle);
impl Vitre {
    pub fn new(b: Bulle) -> Vitre { Vitre(b) }
    pub fn ordonner(&mut self, o: Ordre) { self.0.ordonner(o) }
    pub fn tic(&mut self) { self.0.tic() }
}
impl std::ops::Deref for Vitre { type Target = Bulle; fn deref(&self) -> &Bulle { &self.0 } }

/// Un lieu, ceux qui s'y trouvent, et le monde entier derrière.
pub struct Bulle {
    pub w: Monde,
    /// Le village où l'on est, ou le dernier traversé.
    pub lieu: Lid,
    /// Sur la route : d'où l'on vient, où elle mène.
    pub route: Option<(Lid, Lid)>,
    /// Change à chaque fois qu'on change d'endroit.
    pub scene: u32,
    /// Les blessures et les armes de ceux qu'on a laissés, et quand.
    absents: BTreeMap<Pid, (u64, Sante, Arme, Harnois)>,
    pub plan: Plan,
    /// Triés par personne.
    pub corps: Vec<Corps>,
    pub moi: Pid,
    pub tic: u64,
    /// Ce qui se dit et se passe, avec le tic.
    pub journal: Vec<(u64, String)>,
    /// La dernière parole adressée au joueur : qui, quoi, quand.
    pub parole: Option<(Pid, String, u64)>,
    /// Tout ce que le joueur a demandé. Avec la graine, cela suffit à rejouer la partie.
    pub ordres: Vec<(u64, Ordre)>,
    /// Les coups des deux dernières secondes.
    pub coups: Vec<Coup>,
    /// Où le feu vient de tomber, et quand.
    pub feux: Vec<(u64, (i32, i32))>,
    /// Les toits qui brûlent en ce moment, et celui devant lequel on passe des seaux.
    pub brasiers: Vec<Brasier>,
    seaux: Option<usize>,
    /// La dernière fois qu'on s'est agenouillé sur une tombe, et ceux à qui l'on a parlé de sa foi.
    dernier_voeu: Option<Date>,
    /// Le dernier mois où le prêtre a plaidé pour nous sans être payé.
    supplie: Option<Date>,
    preches: Vec<(Pid, Date)>,
    pub depouilles: Vec<Depouille>,
    /// Là où l'on a trouvé des morts que personne n'explique.
    pub traces: Vec<Trace>,
    depositions: Vec<Deposition>,
    pub betes: Vec<Bete>,
    /// Les flèches en l'air, et celles qui viennent de se planter.
    pub fleches: Vec<Fleche>,
    /// Ce qu'il reste dans les carquois entamés.
    carquois: BTreeMap<Pid, i32>,
    /// Ceux des nôtres qui gardent leur arc au dos.
    pub au_dos: Vec<Pid>,
    /// On porte la tête d'une bête célèbre.
    hure: bool,
    /// Les habits qui ne sont pas les nôtres.
    pub malle: Vec<Tenue>,
    /// Les chevaux et les chiens de ceux qui sont là.
    pub troupeau: Vec<Bestiau>,
    abattues: Vec<(usize, Option<Pid>)>,
    querelles: Vec<Querelle>,
    /// Ceux qui viennent trouver quelqu'un, une bande à la fois.
    groupe: Option<Groupe>,
    bataille: Option<Bataille>,
    /// Ceux qui nous suivent, par ancienneté.
    pub bande: Vec<Pid>,
    pub escorte: Option<Escorte>,
    /// Celui qui obéit aux ordres.
    pub mene: Pid,
    /// Ceux qui restent où on les a envoyés.
    pub tiennent: Vec<Pid>,
    /// Ce qu'on a crié à chacun, et ce que suivent les deux lignes d'une bataille.
    consignes: BTreeMap<Pid, Consigne>,
    rangs: Option<Rangs>,
    /// Le tic de la dernière arrivée à surveiller.
    pub alerte: u64,
    approche: Approche,
    interlocuteur: Option<Pid>,
    /// Le tic du dernier repas, pour ceux qu'on dirige.
    repas: BTreeMap<Pid, u64>,
    /// Les heures de froid accumulées, pour ceux qu'on dirige.
    froid: BTreeMap<Pid, i32>,
    /// Le bâtiment vers lequel on marche, puis ce qu'on y propose.
    seuil: Option<usize>,
    pub comptoir: Option<Comptoir>,
    labeur: Option<Labeur>,
    pub prime: Option<Prime>,
    /// Ceux qui nous suivent pour une part de cette prime, et depuis quand.
    a_part: Vec<(Pid, Date)>,
    /// Ce qu'on a ramassé, à vendre.
    pub sac: Vec<EnSac>,
    /// Les fioles de poison qu'on garde sur soi, et les verres déjà servis.
    pub fioles: u8,
    verres: Vec<coups_bas::Verre>,
    duel: Option<duels::Duel>,
    lice: Option<duels::Lice>,
    /// Le tournoi d'où l'on nous a chassé.
    exclu: Option<Eid>,
    /// Le gant jeté devant nous : par qui, pourquoi, jusqu'à quand il attend.
    gant: Option<(Pid, Eid, u64)>,
    /// Sur qui l'on a misé, et à combien contre un.
    pari: Option<(Pid, i64)>,
    /// Le duel en cours vaut jugement : l'affaire, et le juge.
    jugement: Option<(Audience, Pid)>,
    /// Condamné : l'heure, le juge, la sentence.
    pub echafaud: Option<(u64, Pid, Eid)>,
    /// Les terres d'où l'on nous a chassé, et jusqu'à quand.
    exils: Vec<(Mid, Date, Eid)>,
    pub commerce: Commerce,
    /// Celui qui marche vers nous pour nous parler, et ce que la journée a déjà donné.
    solliciteur: Option<voisinage::Solliciteur>,
    journee: voisinage::Journee,
    /// Ceux à qui l'on a parlé, et les villages quittés : quand, et où en était la chronique.
    entendus: std::collections::BTreeSet<Pid>,
    laisses: BTreeMap<Lid, (Date, usize)>,
    /// Ce qu'on nous a appris des autres villages.
    sues: std::collections::BTreeSet<Eid>,
    /// On regarde sans y être (`bulle/temoin.rs`).
    pub temoin: bool,
    suivi: Option<Pid>,
    pub camp: Option<Camp>,
    /// Les ruines qu'on a vues, par leur événement, et la scène où l'une d'elles nous a déjà répondu.
    pub ruines_vues: std::collections::BTreeSet<Eid>,
    /// Notre carte, et les routes qu'on y a tracées.
    pub carte: BTreeMap<Lid, Repere>,
    pub chemins: std::collections::BTreeSet<(Lid, Lid)>,
    /// Hors des routes : où, ce qu'il y a là, et celui qui s'y est perdu avant nous.
    pub hors: Option<sauvage::Hors>,
    pub curiosites: Vec<sauvage::Curiosite>,
    egare: Option<(u32, Pid)>,
    /// Le pays traversé, là où l'on nous a dit d'aller voir, et ce qu'on a déjà pris.
    pub explores: std::collections::BTreeSet<Pan>,
    pub pistes: std::collections::BTreeSet<Pan>,
    touches: std::collections::BTreeSet<Pan>,
    /// Ceux qui nous ont déjà dit ce qu'ils savaient, ceux dont on a copié la carte, et quand on a vendu la nôtre.
    renseignes: std::collections::BTreeSet<Pid>,
    copiees: std::collections::BTreeSet<Pid>,
    carte_vendue: Option<Date>,
    hantee: Option<u32>,
    /// Les terres mortes déjà vues, la scène où l'on a posé le pied sur l'une d'elles, et le dernier murmure entendu.
    pub friches_vues: std::collections::BTreeSet<Eid>,
    verre: Option<u32>,
    murmure: i32,
    /// Les portes forcées cette nuit : où, laquelle, quelle nuit.
    forces: Vec<(Lid, usize, u64)>,
    /// Les bâtiments où se tient l'un des nôtres : on y voit tout.
    pub pieces: Vec<usize>,
    /// La porte qu'on a forcée, et la scène où c'était.
    entree: Option<(u32, usize)>,
    /// Le coffre vers lequel on marche.
    coffre: Option<usize>,
    /// Où l'on vit, s'il y a un tel endroit.
    pub foyer: Option<Foyer>,
    /// La scène où l'on a payé pour franchir la barrière.
    passage: Option<u32>,
    /// Les tâches des nôtres, leurs vivres, et ceux qui tiennent la maison.
    pub maisonnee: Maisonnee,
    /// La dernière soirée passée avec quelqu'un.
    soirees: BTreeMap<Pid, Date>,
    /// Celui que le courant emporte, s'il y en a un.
    noye: Option<fleuve::Noye>,
    /// Qui est tombé aujourd'hui, devant qui, et la dernière fois qu'on a tendu la main à son ennemi.
    chutes: Vec<(Pid, Pid, Eid)>,
    voiles: Option<mer::Voiles>,
    /// Le coup de cette nuit, la scène où l'on a arrêté une charrette, et ceux qu'on a couchés contre de l'or.
    nuit: Option<guilde::Nuit>,
    breche: Option<murs::Breche>,
    cohue: Option<foires::Cohue>,
    /// Ce qui rassemble le village aujourd'hui.
    pub assemblees: Vec<Assemblee>,
    /// Avec qui chacun aime être, et qui il pleure.
    humeurs: BTreeMap<Pid, journees::Humeur>,
    /// Ce qui se dit près de nous, ce qu'on a déjà surpris, et jusqu'à quand personne n'ouvre la bouche.
    causerie: Option<causeries::Causerie>,
    redites: std::collections::VecDeque<String>,
    sujets: std::collections::VecDeque<causeries::Sorte>,
    silence: u64,
    /// Le mois où l'on a pris du temps pour chacun de nos enfants, et depuis combien de mois ils ne nous ont pas vus.
    /// L'année du dernier caprice de notre règne, et le mois où l'on a cherché un parti à quelqu'un.
    decret: Option<Date>,
    demarche: Option<Date>,
    eduques: BTreeMap<Pid, Date>,
    loin: BTreeMap<Pid, i32>,
    renie: bool,
    lutte: Option<foires::Empoignade>,
    galop: Option<foires::Galop>,
    /// Le mois où l'on a sifflé sous une petite porte.
    sifflet: Option<Date>,
    charrette: Option<(u32, Case, (i32, i32))>,
    couches: Vec<(Pid, Eid)>,
    tapis: Option<jeux::Tapis>,
    bras: Option<jeux::Bras>,
    des_plombes: bool,
    interdit_de_table: Option<(Lid, Date)>,
    main_tendue: Option<Date>,
    /// Au fond de la mine : ceux qui remonteront avec nous, et le soulèvement en cours.
    complices: Vec<Pid>,
    leve: Option<Eid>,
    /// Le dernier jour où l'on a fait travailler son élève, et celui où l'on s'est laissé battre par plus vieux que soi.
    exercice: Option<Date>,
    passe: Option<Date>,
    /// Toutes les vies jouées dans ce monde, la dernière en cours.
    pub vies: Vec<Vie>,
    /// La dernière fois qu'un autre mage nous a appris à nous tenir.
    lecon: Option<Date>,
    /// Ce qu'on a promis à d'autres.
    pub missions: Vec<Mission>,
    /// La maison qu'on sert, et depuis quand.
    pub serment: Option<(Mid, Date)>,
    /// La dernière fois qu'on a parlé à la foule.
    harangue: Option<Date>,
    /// Le joueur n'est plus libre de ses pas.
    pub captif: Option<Captivite>,
    defaite: Option<Defaite>,
    /// Le joueur vient de rouvrir les yeux.
    reveil: bool,
    alea: Alea,
}

impl Bulle {
    /// Le tic où une bulle neuve ouvre les yeux : huit heures.
    pub const OUVERTURE: u64 = 8 * HEURE;

    /// Fait entrer un inconnu dans ce monde, par la première route de ce lieu.
    pub fn new(mut w: Monde, lieu: Lid) -> Bulle {
        let moi = w.incarner(lieu);
        let mut b = Bulle::vide(w, lieu, moi);
        b.peupler();
        b.entrer(moi, true);
        b.arriver_en_ville(true);
        b
    }
    /// Le lieu, sans personne encore.
    fn vide(w: Monde, lieu: Lid, moi: Pid) -> Bulle {
        let plan = Plan::new(&w, lieu);
        let alea = Alea::new(w.cfg.graine ^ 0x00B0_11E5 ^ lieu as u64);
        Bulle {
            w,
            lieu,
            route: None,
            scene: 0,
            absents: BTreeMap::new(),
            plan,
            corps: vec![],
            moi,
            tic: Self::OUVERTURE,
            journal: vec![],
            parole: None,
            ordres: vec![],
            coups: vec![],
            feux: vec![],
            brasiers: vec![],
            seaux: None,
            dernier_voeu: None,
            supplie: None,
            preches: vec![],
            depouilles: vec![],
            traces: vec![],
            depositions: vec![],
            betes: vec![],
            fleches: vec![],
            carquois: BTreeMap::new(),
            au_dos: vec![],
            hure: false,
            malle: vec![],
            troupeau: vec![],
            abattues: vec![],
            querelles: vec![],
            groupe: None,
            bataille: None,
            bande: vec![],
            escorte: None,
            mene: moi,
            tiennent: vec![],
            consignes: BTreeMap::new(),
            rangs: None,
            alerte: 0,
            approche: Approche::Parler,
            camp: None,
            ruines_vues: Default::default(),
            carte: Default::default(),
            chemins: Default::default(),
            hors: None,
            curiosites: vec![],
            egare: None,
            explores: Default::default(),
            pistes: Default::default(),
            touches: Default::default(),
            renseignes: Default::default(),
            copiees: Default::default(),
            carte_vendue: None,
            hantee: None,
            friches_vues: Default::default(),
            verre: None,
            murmure: 100,
            forces: vec![],
            pieces: vec![],
            entree: None,
            coffre: None,
            interlocuteur: None,
            repas: BTreeMap::new(),
            froid: BTreeMap::new(),
            seuil: None,
            comptoir: None,
            labeur: None,
            prime: None,
            a_part: vec![],
            sac: vec![], fioles: 0, verres: vec![], duel: None, lice: None, exclu: None, gant: None, pari: None, jugement: None, echafaud: None, exils: vec![],
            commerce: Commerce::default(),
            solliciteur: None,
            journee: Default::default(),
            entendus: Default::default(),
            laisses: Default::default(),
            sues: Default::default(), temoin: false, suivi: None,
            foyer: None,
            maisonnee: Maisonnee::default(),
            passage: None,
            soirees: BTreeMap::new(),
            noye: None,
            chutes: vec![],
            voiles: None,
            nuit: None,
            charrette: None,
            breche: None,
            cohue: None, assemblees: vec![], humeurs: BTreeMap::new(), causerie: None, redites: Default::default(), sujets: Default::default(), silence: 0,
            decret: None,
            demarche: None,
            eduques: BTreeMap::new(),
            loin: BTreeMap::new(),
            renie: false,
            lutte: None,
            galop: None,
            sifflet: None,
            couches: vec![],
            tapis: None,
            bras: None,
            des_plombes: false,
            interdit_de_table: None,
            main_tendue: None,
            complices: vec![],
            leve: None,
            exercice: None,
            passe: None,
            vies: vec![],
            lecon: None,
            missions: vec![],
            serment: None,
            harangue: None,
            captif: None,
            defaite: None,
            reveil: false,
            alea,
        }
    }

    /// Le joueur entre par la route, déjà presque au bout.
    fn arriver_en_ville(&mut self, inconnu: bool) {
        let moi = self.moi;
        self.vies.push(Vie { qui: moi, debut: self.w.date });
        let (i, bout) = (self.indice(moi).unwrap(), self.plan.sorties[moi % self.plan.sorties.len()].1);
        let c = (bout.0 + (CENTRE.0 - bout.0) * 4 / 5, bout.1 + (CENTRE.1 - bout.1) * 4 / 5);
        (self.corps[i].x, self.corps[i].y) = Self::repere(moi, c);
        let ce_mois = self.w.evts.partition_point(|e| e.date < self.w.date);
        self.relire_les_humeurs();
        self.convoquer(ce_mois);
        if !inconnu { return; }
        self.corps[i].arme = Arme::Poings;
        self.tout_laisser();
        let bourse = match self.w.personnes[moi].or() { 0 => "sans une pièce".into(), 1 => "avec une pièce d'or".into(), n => format!("avec {n} pièces d'or") };
        let t = Plume::new(&self.w).texte(&format!("Tu arrives {} {bourse}. Personne ne te connaît.", crate::sim::al(self.lieu)), false);
        self.noter(t);
    }

    /// Ce que l'on avait à la vie d'avant ne suit pas.
    fn tout_laisser(&mut self) {
        let moi = self.moi;
        self.depositions.clear();
        self.carte.clear();
        self.chemins.clear();
        self.explores.clear();
        self.pistes.clear();
        self.renseignes.clear();
        self.copiees.clear();
        self.carte_vendue = None;
        self.relever_le_lieu();
        (self.foyer, self.soirees) = (None, BTreeMap::new());
        self.maisonnee = Maisonnee::default();
        self.repas = BTreeMap::from([(moi, self.tic)]);
        self.commerce = Commerce::default();
        (self.solliciteur, self.journee) = (None, Default::default());
        self.entendus.clear();
        self.laisses.clear();
        self.sues.clear();
        (self.prime, self.sac, self.comptoir, self.labeur) = (None, vec![], None, None);
        (self.captif, self.defaite, self.reveil, self.escorte) = (None, None, false, None);
        (self.bande, self.tiennent, self.hure) = (vec![], vec![], false);
        self.consignes.clear();
        (self.missions, self.serment, self.harangue, self.lecon) = (vec![], None, None, None);
        (self.jugement, self.echafaud, self.exils, self.pari) = (None, None, vec![], None);
        self.malle.clear();
    }

    pub fn heure(&self) -> (u64, u64) { let m = self.tic % JOUR * 1440 / JOUR; (m / 60, m % 60) }
    pub fn corps_de(&self, p: Pid) -> Option<&Corps> { self.corps.binary_search_by_key(&p, |c| c.qui).ok().map(|i| &self.corps[i]) }
    fn indice(&self, p: Pid) -> Option<usize> { self.corps.binary_search_by_key(&p, |c| c.qui).ok() }
    fn noter(&mut self, t: String) { self.journal.push((self.tic, t)); }

    /// La seule porte d'entrée du joueur : l'ordre est noté avec son tic, puis suivi.
    pub fn ordonner(&mut self, o: Ordre) {
        self.ordres.push((self.tic, o));
        if self.temoin || matches!(o, Ordre::Voir(_) | Ordre::Suivre(_)) && !self.w.vivant(self.moi) { return self.assister(o); }
        if let Ordre::Incarner(q) = o { if self.changer_de_vie(q) { self.parole = None; } return; }
        if o == Ordre::Renaitre && !self.w.vivant(self.moi) {
            self.parole = None;
            // Un nom ne se laisse pas au premier venu, même s'il tenait bien son épée.
            if self.w.personnes[self.moi].maison.is_some() && self.heriter() || self.succeder() || self.heriter() { return; }
            return self.renaitre_ici();
        }
        if self.captif.is_some_and(|k| !k.en_fuite) { if let Ordre::Choisir(n) = o { self.choisir(n); } return; }
        if let Ordre::Mener(q) = o { if q == self.moi || self.bande.contains(&q) { self.mene = q; self.tiennent.retain(|&p| p != q); } return; }
        if let Ordre::Crier(q) = o { return self.crier(q); }
        if let Ordre::Tenir(t) = o { self.consignes.clear(); self.tiennent = if t { self.bande.clone() } else { vec![] }; return self.noter(if t { "Les tiens t'attendent ici." } else { "Les tiens te suivent." }.into()); }
        if let Ordre::Equiper(q) = o { return self.equiper(q); }
        match o { Ordre::Mettre(n, q) => return self.mettre(n, q), Ordre::Jeter(n) => return self.jeter(n), Ordre::Confier(q, e) => return self.confier(q, e), Ordre::Troquer(d, achete) => return self.troquer(d, achete), _ => {} }
        if o == Ordre::Payer { return self.payer(); }
        if o == Ordre::Attendre { return self.laisser_passer(); }
        if let Ordre::Choisir(n) = o { return self.choisir(n); }
        if let Ordre::Invoquer(q) = o { return self.invoquer(q); }
        // On parle toujours soi-même.
        let qui = if matches!(o, Ordre::Parler(_) | Ordre::Detrousser(_) | Ordre::Engager(_) | Ordre::Entrer(_) | Ordre::Ouvrir(_) | Ordre::Travailler | Ordre::Batir | Ordre::Jurer) { self.moi } else { self.mene };
        if o == Ordre::Monter { return self.monter(); }
        if o == Ordre::SeVetir { return self.changer_d_habit(); }
        if o == Ordre::Jurer { return self.penser_a_la_suite(); }
        let Some(i) = self.indice(qui).filter(|&i| !self.sonne(i)) else { return };
        if self.jouer_de_la_main(i, o) { return; }
        if let Ordre::AuDos(d) = o { self.au_dos.retain(|&q| q != qui); if d { self.au_dos.push(qui); } self.corps[i].combat.vise = None; return; }
        if qui == self.moi { self.seaux = None; (self.interlocuteur, self.seuil, self.comptoir, self.labeur, self.coffre) = (None, None, None, None, None); self.corps[i].dedans = None; }
        else { self.oublier_la_consigne(qui); self.tiennent.retain(|&q| q != qui); if matches!(o, Ordre::Aller(..)) { self.tiennent.push(qui); } }
        self.cesser(i);
        match o {
            Ordre::Aller(x, y) => if let Some(c) = self.plan.praticable((x.div_euclid(CASE), y.div_euclid(CASE))) { self.diriger(i, c); },
            Ordre::Parler(q) => if q != self.moi && self.indice(q).is_some() { (self.interlocuteur, self.approche) = (Some(q), Approche::Parler); },
            Ordre::Detrousser(q) => if q != self.moi && self.indice(q).is_some() { (self.interlocuteur, self.approche) = (Some(q), Approche::Detrousser); },
            Ordre::Engager(q) => if self.bande.contains(&q) { self.congedier(q); } else if q != self.moi && self.indice(q).is_some() { (self.interlocuteur, self.approche) = (Some(q), Approche::Engager); },
            Ordre::Attaquer(q) => self.attaquer(i, q),
            Ordre::Traquer(id) => self.traquer(i, id),
            Ordre::Panser(q) => self.entreprendre(i, Tache::Panser(q)),
            Ordre::Bousculer(q) => self.bousculer(i, q),
            Ordre::Porter(q) => self.porter_quelqu_un(i, q),
            Ordre::Entrer(b) => self.aller_au_comptoir(i, b),
            Ordre::Ouvrir(b) => self.aller_au_coffre(b),
            Ordre::Travailler => self.travailler(i, false),
            Ordre::Batir => self.envisager_de_batir(),
            Ordre::Fouiller(q) if q != qui => { self.entreprendre(i, Tache::Fouiller(q)); },
            _ => {}
        }
    }

    /// Un inconnu de plus arrive par la route.
    fn renaitre_ici(&mut self) {
        self.moi = self.w.incarner(self.lieu);
        self.mene = self.moi;
        // Mort en chemin, on recommence au dernier village.
        if self.route.is_some() { self.oublier_la_scene(); self.peupler(); }
        self.entrer(self.moi, true);
        self.arriver_en_ville(true);
    }

    /// Un vingtième de seconde.
    pub fn tic(&mut self) {
        self.tic += 1;
        if self.tic % JOUR == 3 * HEURE { self.mois(); self.feux_de_la_nuit(); }
        for i in 0..self.corps.len() {
            if self.corps[i].qui != self.moi && (self.tic + i as u64 * 7).is_multiple_of(TICS_PAR_SECONDE) { self.occuper(i); }
            self.marcher(i);
        }
        self.reveler();
        self.accompagner();
        self.violence();
        self.voler_droit();
        self.vivre_en_betes();
        self.vivre_avec_les_betes();
        if self.tic.is_multiple_of(TICS_PAR_SECONDE) { self.bruler_ici(); self.guetter(); self.hanter(); self.fouler_le_verre(); self.attendre_l_effet(); self.devant_une_trace(); self.devant_une_curiosite(); self.arbitrer_le_duel(); }
        self.aborder();
        self.tenir_comptoir();
        self.devant_le_coffre();
        self.mener_la_mule();
        self.suer();
        if self.tic.is_multiple_of(HEURE) { self.avoir_faim(); self.etre_reconnu_en_exil(); self.etre_devisage(); self.avoir_froid(); self.avoir_la_fievre(); self.tenir_la_corde(); self.roder(); self.cerfs_a_l_aube(); self.montrer_la_hure(); self.tenir_ce_qu_on_a_jure(); }
        // Ceux qui sont arrivés au bout de la route ne sont plus d'ici.
        let sortis: Vec<Pid> = (0..self.corps.len()).filter(|&i| matches!(self.corps[i].cible, Some(Cible::Sortie(s)) if self.case(i) == self.plan.sorties[s].1 && !self.guide(self.corps[i].qui))).map(|i| self.corps[i].qui).collect();
        for p in sortis { let c = self.corps.remove(self.indice(p).unwrap()); self.se_souvenir(&c); }
        self.voyager();
        self.subir_l_assaut();
        self.attendre_l_escalade();
        self.tenir_la_foire();
        self.tenir_l_assemblee();
        self.causer();
        self.guetter_les_voiles();
        self.veiller_sur_la_nuit();
        self.se_reveiller();
        if self.captif.is_some() { self.garder_captif(); }
    }

    // ---------- Le lien avec la chronique ----------

    /// La chronique ne décide pas à la place de ceux qui nous suivent : elle doit savoir qui.
    fn dire_qui_nous_suit(&mut self) { self.w.suite = self.bande.iter().copied().chain(self.escorte.map(|x| x.qui)).chain(self.maisonnee.restes.iter().copied()).filter(|&q| self.w.vivant(q)).collect(); }

    /// Un mois passe dans le monde entier, puis on regarde ce qui a changé ici.
    fn mois(&mut self) {
        let (avant, don) = (self.w.evts.len(), self.w.personnes[self.moi].don);
        let (ouvrages, trone, mienne) = (self.ouvrages(), self.w.trone, self.ma_maison());
        self.dire_qui_nous_suit();
        self.w.avancer(1);
        if self.route.is_none() && ouvrages != self.ouvrages() { self.remodeler(); }
        self.entendre_crier();
        self.garder_sa_raison();
        self.sentir_le_don(don);
        self.penser_aux_enfants();
        self.w.penser_au_joueur();
        self.poser_les_traces();
        self.relever_le_lieu();
        self.ruminer();
        self.enterrer();
        let miens = self.les_miens();
        self.carquois.retain(|q, _| miens.contains(q));
        let nouvelles: Vec<Eid> = (avant..self.w.evts.len()).filter(|&e| { let v = &self.w.evts[e]; (v.lieu == self.lieu || mienne.is_some_and(|m| v.maisons.contains(&m))) && v.poids >= 14 || v.acteurs.iter().any(|a| a.1 == self.moi) }).collect();
        if !nouvelles.is_empty() {
            let pl = Plume::new(&self.w);
            let lignes: Vec<String> = nouvelles.iter().map(|&e| format!("{} ({})", pl.titre(e), self.w.lieux[self.w.evts[e].lieu].nom)).collect();
            for t in lignes { self.noter(t); }
        }
        self.sues.extend(nouvelles);
        self.apprendre_les_nouvelles();
        self.suivre_sa_maison(trone);
        let w = &self.w;
        self.corps.retain(|c| w.vivant(c.qui));
        self.compter_les_siens();
        self.tenir_la_maison();
        self.ceindre_les_lames();
        self.compter_la_peine();
        self.tenir_ses_promesses();
        self.lasser_les_associes();
        self.tenir_ses_comptes();
        self.tenir_le_foyer();
        self.sentir_les_ans();
        self.toucher_sa_part();
        self.tenir_son_rang_de_seigneur();
        self.toucher_son_pari();
        self.oublier_les_cours();
        for i in 0..self.corps.len() {
            let p = self.corps[i].qui;
            if self.habite_ici(p) || self.guide(p) || !self.tranquille(i) || self.en_visite(p) || self.en_ligne(p).is_some() || matches!(self.corps[i].cible, Some(Cible::Sortie(_))) { continue; }
            self.partir(i);
        }
        if self.route.is_some() { return; }
        for p in self.w.par_lieu[self.lieu].clone() { if self.indice(p).is_none() && self.habite_ici(p) { self.entrer(p, self.w.age(p) > 0); } }
        self.relire_les_humeurs();
        self.convoquer(avant);
        self.tourner_la_tete(avant);
    }

    /// Parti vivre ailleurs : il prend la route de ce côté-là.
    fn partir(&mut self, i: usize) {
        let vers = &self.w.lieux[self.w.personnes[self.corps[i].qui].lieu];
        let Some(s) = (0..self.plan.sorties.len()).min_by_key(|&s| { let v = &self.w.lieux[self.plan.sorties[s].0]; ((v.x - vers.x).pow(2) + (v.y - vers.y).pow(2), s) }) else { return };
        self.corps[i].fait = Fait::Part;
        if self.corps[i].cible != Some(Cible::Sortie(s)) || self.corps[i].chemin.is_empty() { self.viser(i, Cible::Sortie(s)); }
    }

    /// Apparaît sur la route, ou chez lui pour un nouveau-né.
    fn entrer(&mut self, p: Pid, par_la_route: bool) {
        let c = if par_la_route { let s = self.w.arrive_depuis(p, 1).map_or(p % self.plan.sorties.len(), |de| self.sortie_vers(de)); self.plan.sorties[s].1 } else { let b = self.logis(p); self.place_dans(b, p, Fait::Attend) };
        let i = self.corps.partition_point(|k| k.qui < p);
        let dedans = (!par_la_route).then(|| self.logis(p));
        // Les blessures d'hier n'ont pas disparu parce qu'on regardait ailleurs.
        let (sante, arme, harnois) = match self.absents.remove(&p) {
            Some((t, mut s, a, b)) if self.tic - t < 3 * JOUR => { if self.tic > t { s.saigne = 0; } s.guerir(((self.tic - t) / HEURE) as i32 * 5); (s, a, b) }
            Some((_, s, ..)) => (s.refaite(), Arme::de(self.w.personnes[p].metier), self.harnois_de(p)),
            _ => (Sante::neuve(), Arme::de(self.w.personnes[p].metier), self.harnois_de(p)),
        };
        let sante = sante.selon(&self.w.personnes[p].membres, self.w.personnes[p].balafres);
        let (arme, harnois) = match self.armer_un_garde(p) { Some((a, b)) => { let mut h = harnois; h.au_moins(b); (a, h) } None => (arme, harnois) };
        let arme = if self.w.relique_de(p, Chose::Lame).is_some_and(|r| self.w.reliques[r].brisee.is_none()) && self.w.adulte(p) { Arme::Epee } else { arme };
        self.corps.insert(i, Corps { qui: p, x: c.0 * CASE + CASE / 2, y: c.1 * CASE + CASE / 2, cap: (0, 1), dedans, fait: Fait::Attend, cible: None,
            chemin: vec![], pause: 0, mots: 0, sante, arme, harnois, degaine: false, garde: false, touche: 0, main: mains::Main::neuve(), combat: Combat::paix() });
    }

    /// Une famille, un toit. Les nobles vivent au manoir.
    fn logis(&self, p: Pid) -> usize {
        if let Some(b) = self.sous_notre_toit(p) { return b; }
        let q = &self.w.personnes[p];
        if q.maison.is_some() || self.w.lieux[self.lieu].maitre() == Some(p) { if let Some(m) = self.plan.premier(Usage::Manoir) { return m; } }
        let foyer = self.w.foyer_de(p);
        let mut toits = self.toits();
        // Dans un hameau, la première cabane est à nous.
        if toits.len() > 1 && self.w.lieux[self.lieu].hameau.is_some() { if let Some(n) = self.chez_nous() { toits.retain(|&b| b != n); } }
        // Sans toit, on dort chez les voisins.
        let k = foyer % toits.len();
        (0..toits.len()).map(|n| toits[(k + n) % toits.len()]).find(|&b| !self.brule(b)).unwrap_or(toits[k])
    }

    // ---------- Les journées ----------

    /// Où p devrait être à cette heure, et ce qu'il y fait. Chacun a ses habitudes, à une demi-heure près.
    fn emploi(&self, p: Pid) -> (Cible, Fait) {
        let q = &self.w.personnes[p];
        let (jour, m) = (self.tic / JOUR, (self.tic % JOUR * 1440 / JOUR) as i64 + (p * 37 % 60) as i64 - 30);
        let soir = (self.meneur(p) as u64 * 31 + jour * 17) % 100;
        let logis = Cible::Batiment(self.logis(p));
        let chez = |u: Usage| self.plan.premier(u).map_or(Cible::Place, Cible::Batiment);
        let age = self.w.age(p);
        if let Some(x) = self.appele_par_le_feu(p) { return x; }
        // Par gros temps, chacun chez soi.
        if self.ciel() == Ciel::Tempete && !self.w.est_garde(p) { return (logis, if (6 * 60..22 * 60).contains(&m) { Fait::Mange } else { Fait::Dort }); }
        if self.w.malade(p) { return (logis, Fait::SeRemet); }
        if self.corps_de(p).is_some_and(|c| c.sante.mal_en_point()) { return (logis, Fait::SeRemet); }
        // Les cris, la fumée : ceux qui ne se battent pas s'enferment.
        if self.assiege() { return (logis, Fait::Fuit); }
        // Un garde veille de jour, l'œil sur la route.
        if (7 * 60..20 * 60).contains(&m) && self.w.est_garde(p) { return (Cible::Sortie(p % self.plan.sorties.len()), Fait::Garde); }
        if let Some(k) = self.w.captif(p) { return (chez(if k.mine { Usage::Mine } else { Usage::Manoir }), Fait::Attend); }
        if self.maisonnee.restes.contains(&p) && (7 * 60..19 * 60).contains(&m) {
            let au = |c: Cible| (c, Fait::Travaille);
            match self.maisonnee.emplois.get(&p) {
                Some(Emploi::Garder) => return (Cible::Sortie(p % self.plan.sorties.len()), Fait::Garde),
                Some(Emploi::Forger) if self.plan.premier(Usage::Forge).is_some() => return au(chez(Usage::Forge)),
                Some(Emploi::Soigner) if self.plan.premier(Usage::Chapelle).is_some() => return au(chez(Usage::Chapelle)),
                Some(Emploi::Peiner) if !self.plan.chantiers.is_empty() => return au(Cible::Chantier(p % self.plan.chantiers.len())),
                Some(Emploi::Peiner | Emploi::Chasser) if !self.plan.champs.is_empty() => return au(Cible::Champ(p % self.plan.champs.len())),
                _ => {}
            }
        }
        if let Some(x) = self.attendu(p, m) { return x; }
        // Les tout-petits prennent l'air devant la porte, quand il fait doux.
        if (2..5).contains(&age) && (9 * 60..17 * 60).contains(&m) && self.fait_bon() && !self.peste() { return (Cible::Seuil(self.logis(p)), Fait::Joue); }
        if age < 5 || !(6 * 60..22 * 60).contains(&m) { return (logis, Fait::Dort); }
        if age < 13 { return if m < 18 * 60 { (Cible::Place, Fait::Joue) } else { (logis, Fait::Mange) }; }
        // Quand la peste est là, la moitié des portes ne s'ouvrent plus.
        if self.peste() && ((p as u64 + jour).is_multiple_of(2) || m >= 1080) && !matches!(q.metier, Metier::Pretre) { return (logis, Fait::Mange); }
        if (420..1080).contains(&m) && self.w.passeurs.contains(&p) { if let Some(b) = self.plan.premier(Usage::Port) { return (Cible::Batiment(b), Fait::Travaille); } }
        if let Some(x) = self.porter_le_deuil(p, jour, m).or_else(|| self.travail_de_saison(p, jour, m)) { return x; }
        if let Some(x) = self.corvee(p, jour, m) { return self.plutot_avec(p, x); }
        let (cible, fait) = match m {
            ..420 => (Cible::Place, Fait::Flane),
            720..810 => if soir < if self.fait_bon() { 80 } else { 50 } { (Cible::Place, Fait::Flane) } else { (logis, Fait::Mange) },
            ..1080 => match q.metier {
                // Un jour aux champs, un jour au chantier.
                Metier::Paysan | Metier::Artisan | Metier::Marchand if !self.plan.chantiers.is_empty() && (self.plan.champs.is_empty() || (p as u64 + jour).is_multiple_of(2)) => (Cible::Chantier(p % self.plan.chantiers.len()), Fait::Travaille),
                Metier::Paysan if !self.plan.champs.is_empty() => (Cible::Champ(p % self.plan.champs.len()), Fait::Travaille),
                Metier::Artisan => (chez(if p.is_multiple_of(2) { Usage::Forge } else { Usage::Atelier }), Fait::Travaille),
                Metier::Marchand => (Cible::Place, Fait::Travaille),
                Metier::Pretre => (chez(Usage::Chapelle), Fait::Prie),
                Metier::Chevalier => (Cible::Place, Fait::Garde),
                // Les nobles sortent une moitié du temps.
                Metier::Noble if (soir + m as u64 / 120 * 40) % 100 < 50 => (Cible::Place, Fait::Flane),
                _ => (chez(Usage::Manoir), Fait::Attend),
            },
            _ => match soir { 0..45 => (chez(Usage::Taverne), Fait::Boit), 45..65 => (Cible::Place, Fait::Flane), _ => (logis, Fait::Mange) },
        };
        self.plutot_avec(p, self.sortir_sa_chaise(p, jour, m, cible, fait))
    }

    /// Ni pluie, ni neige, ni gel : on sort sa chaise.
    fn fait_bon(&self) -> bool { self.ciel() == Ciel::Clair && !self.enneige() }

    /// Un matin sur trois, chacun apporte sur la place ce qu'il a de trop.
    pub fn jour_de_marche(&self) -> bool { self.route.is_none() && (self.tic / JOUR + self.lieu as u64).is_multiple_of(3) && !self.desert() && !self.peste() && !self.assiege() && self.ciel() != Ciel::Tempete }

    /// Ce qui fait sortir de chez soi ou quitter l'ouvrage une heure ou deux : l'eau, le bois, le linge, le marché.
    fn corvee(&self, p: Pid, jour: u64, m: i64) -> Option<(Cible, Fait)> {
        let metier = self.w.personnes[p].metier;
        if !(7 * 60..18 * 60).contains(&m) || !matches!(metier, Metier::Paysan | Metier::Artisan | Metier::Marchand) { return None; }
        if self.jour_de_marche() && (8 * 60..13 * 60).contains(&m) && !(p as u64 + jour / 3).is_multiple_of(3) { return Some((Cible::Place, Fait::Travaille)); }
        // L'heure tirée d'avance : la même pour tout le monde, à la même date.
        let h = (p as u64 * 41 + jour * 23 + m as u64 / 60 * 37) % 100;
        let dehors = if self.fait_bon() { 34 } else { 24 };
        let vieux = if self.w.age(p) >= 60 { 25 } else { 0 };
        // On va au puits à la même heure que les autres : c'est là qu'on apprend tout.
        let eau = if matches!(m / 60, 7 | 8 | 17) { 34 } else { 8 };
        if h < eau { Some((Cible::Puits, Fait::Puise)) } else if h < dehors + vieux && eau < 20 { Some((Cible::Seuil(self.logis(p)), Fait::Travaille)) } else if h < 46 + vieux && self.fait_bon() { Some((Cible::Place, Fait::Flane)) } else { None }
    }

    fn occuper(&mut self, i: usize) {
        let p = self.corps[i].qui;
        if self.corps[i].pause > self.tic || !self.tranquille(i) || self.guide(p) || self.en_visite(p) || self.en_ligne(p).is_some() { return; }
        if self.forain(p) { self.corps[i].fait = Fait::Flane; self.corps[i].pause = self.tic + self.alea.entre(4, 25) as u64 * TICS_PAR_SECONDE; return self.viser(i, Cible::Place); }
        if !self.habite_ici(p) { return self.partir(i); }
        self.corps[i].degaine = false;
        if self.tenir_au_fond(i) || self.tenir_la_cage(i) { return; }
        let (cible, fait) = self.emploi(self.corps[i].qui);
        self.corps[i].fait = fait;
        if self.corps[i].cible != Some(cible) { return self.viser(i, cible); }
        // Sur place, on ne reste pas planté : le rang suivant, l'étal d'à côté, un autre jeu.
        if self.corps[i].chemin.is_empty() && self.corps[i].dedans.is_none() {
            // Au lit, à table : on y reste.
            if matches!(cible, Cible::Batiment(b) if self.plan.dans(self.case(i)) == Some(b)) && matches!(fait, Fait::Dort | Fait::SeRemet | Fait::Mange | Fait::Fuit) { return; }
            let (min, max) = if fait == Fait::Joue { (1, 5) } else { (6, 20) };
            self.corps[i].pause = self.tic + self.alea.entre(min, max) as u64 * TICS_PAR_SECONDE;
            self.viser(i, cible);
        }
    }

    fn viser(&mut self, i: usize, cible: Cible) {
        self.corps[i].cible = Some(cible);
        let c = match cible {
            Cible::Batiment(b) => { let c = &self.corps[i]; let (p, f) = (c.qui, c.fait); self.place_dans(b, p, f) }
            // Celui qui garde la route s'arrête à la barrière.
            Cible::Sortie(s) if self.corps[i].fait == Fait::Garde => { let b = self.plan.sorties[s].1; let c = (CENTRE.0 + (b.0 - CENTRE.0) * 2 / 3, CENTRE.1 + (b.1 - CENTRE.1) * 2 / 3); self.plan.praticable((c.0 + self.alea.i32(-2, 2), c.1 + self.alea.i32(-2, 2))).unwrap_or(CENTRE) }
            Cible::Sortie(s) => self.plan.sorties[s].1,
            Cible::Feu(b) => self.autour_du_feu(b),
            Cible::Place => self.parmi_les_autres(i),
            // Autour de la margelle.
            Cible::Puits => self.au_hasard(Zone { x: CENTRE.0 - 2, y: CENTRE.1 - 2, l: 5, h: 5 }),
            Cible::Seuil(b) => self.devant_la_porte(b),
            Cible::Avec(q) => self.aux_cotes_de(i, q),
            Cible::Autour(c, r) => self.au_hasard(Zone { x: c.0 - r, y: c.1 - r, l: 2 * r + 1, h: 2 * r + 1 }),
            Cible::Champ(k) => self.au_hasard(self.plan.champs[k]),
            Cible::Chantier(k) => self.au_hasard(self.plan.chantiers[k].1),
        };
        self.diriger(i, c);
    }

    fn au_hasard(&mut self, z: Zone) -> Case {
        let c = (z.x + self.alea.i32(0, z.l - 1), z.y + self.alea.i32(0, z.h - 1));
        self.plan.praticable(c).unwrap_or(CENTRE)
    }

    /// Sur la place, on va plutôt vers quelqu'un que vers un pavé vide, et jamais vers celui qu'on ne peut pas voir.
    fn parmi_les_autres(&mut self, i: usize) -> Case {
        let place = self.plan.place;
        let agreable = |j: &usize| *j != i && self.corps[*j].cible == Some(Cible::Place) && self.corps[*j].chemin.is_empty() && self.w.opinion(self.corps[i].qui, self.corps[*j].qui) > -20;
        let la: Vec<Case> = if self.alea.pct(60) { (0..self.corps.len()).filter(agreable).map(|j| self.case(j)).filter(|&c| place.contient(c)).collect() } else { vec![] };
        if la.is_empty() { return self.au_hasard(place); }
        let c = la[self.alea.i32(0, la.len() as i32 - 1) as usize];
        self.au_hasard(Zone { x: c.0 - 1, y: c.1 - 1, l: 3, h: 3 })
    }

    /// Dehors, à deux pas du seuil.
    fn devant_la_porte(&mut self, b: usize) -> Case {
        let p = self.plan.batiments[b].porte;
        let c = (p.0 + self.alea.i32(-3, 3), p.1 + self.alea.i32(-3, 3));
        if self.plan.sol(c).passe() && self.plan.dans(c).is_none() && self.plan.chemin(p, c).is_some_and(|v| v.len() < 8) { c } else { p }
    }

    fn case(&self, i: usize) -> Case { (self.corps[i].x.div_euclid(CASE), self.corps[i].y.div_euclid(CASE)) }

    fn diriger(&mut self, i: usize, c: Case) {
        self.corps[i].dedans = None;
        self.corps[i].chemin = self.plan.chemin(self.case(i), c).unwrap_or_default();
        // Le chemin se lit par la fin.
        self.corps[i].chemin.reverse();
    }

    /// Le milieu de la case, décalé un peu selon la personne : on ne marche pas les uns sur les autres.
    fn repere(p: Pid, c: Case) -> (i32, i32) { (c.0 * CASE + 25 + (p * 53 % 50) as i32, c.1 * CASE + 25 + (p * 29 % 50) as i32) }

    fn marcher(&mut self, i: usize) {
        if self.corps[i].pause > self.tic || self.sonne(i) || self.arrete_a_la_porte(i) { return; }
        let Some(&but) = self.corps[i].chemin.last() else { return self.arriver(i) };
        let moi = self.moi;
        let selle = self.pas_en_selle(self.corps[i].qui);
        let pas = ({
            let c = &self.corps[i];
            if let Some(n) = selle { n } else if c.qui == moi || c.fait == Fait::Suit {
                if self.commerce.mule { 14 } else { 16 }
            } else if matches!(c.fait, Fait::Joue | Fait::SeBat | Fait::Fuit | Fait::Seaux) {
                15
            } else {
                9 + (c.qui % 3) as i32
            }
        } * if selle.is_some() { 100 } else { self.corps[i].sante.allure() * (100 - self.w.declin(self.corps[i].qui)) / 100 }
            / if selle.is_some() { 100 } else if self.faim(self.corps[i].qui) >= 2 || self.transi(self.corps[i].qui) > 0 { 125 } else { 100 }
            * self.dans_la_neige(self.case(i))
            / if self.corps[i].main.porte.is_some() { 170 } else { 100 })
            .max(2);
        let c = &mut self.corps[i];
        let (bx, by) = Self::repere(c.qui, but);
        let (dx, dy) = (bx - c.x, by - c.y);
        let d = ((dx * dx + dy * dy) as u32).isqrt() as i32;
        if d <= pas { (c.x, c.y) = (bx, by); c.chemin.pop(); } else { c.cap = (dx * pas / d, dy * pas / d); (c.x, c.y) = self.plan.glisser((c.x, c.y), c.cap, pas); }
        if c.chemin.is_empty() { self.arriver(i); }
    }

    /// Au bout du chemin, on entre si l'on allait quelque part.
    fn arriver(&mut self, i: usize) {
        // Debout près d'un autre, on se tourne vers lui.
        if matches!(self.corps[i].cible, Some(Cible::Place | Cible::Autour(..) | Cible::Avec(_))) && self.corps[i].fait != Fait::Joue && self.corps[i].qui != self.moi {
            let (x, y) = (self.corps[i].x, self.corps[i].y);
            let ecart = |c: &Corps| (c.x - x).pow(2) + (c.y - y).pow(2);
            let voisin = self.corps.iter().filter(|c| c.qui != self.corps[i].qui && c.dedans.is_none() && ecart(c) < 300 * 300).min_by_key(|c| (ecart(c), c.qui));
            if let Some(v) = voisin.map(|c| (c.x - x, c.y - y)).filter(|&v| v != (0, 0)) { self.corps[i].cap = (v.0.signum() * v.0.abs().min(9), v.1.signum() * v.1.abs().min(9)); }
        }
        let Some(Cible::Batiment(b)) = self.corps[i].cible else { return };
        // La tête vers le mur, comme tout le monde.
        if self.corps[i].fait == Fait::Dort { if let Some(p) = &self.plan.batiments[b].piece { self.corps[i].cap = p.vers; } }
        if !self.pieces.contains(&b) { self.corps[i].dedans = Some(b); }
    }

    /// Place quelqu'un directement là où il allait.
    fn installer(&mut self, i: usize) {
        let c = &mut self.corps[i];
        if let Some(&fin) = c.chemin.first() { (c.x, c.y) = Self::repere(c.qui, fin); }
        c.chemin.clear();
        self.arriver(i);
    }

    // ---------- Parler ----------

    /// Le joueur suit celui à qui il veut parler, puis l'arrête.
    fn aborder(&mut self) {
        let Some(q) = self.interlocuteur else { return };
        let (Some(i), Some(j)) = (self.indice(self.moi), self.indice(q)) else { self.interlocuteur = None; return };
        let (a, b) = (&self.corps[i], &self.corps[j]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        if dx * dx + dy * dy > PORTEE * PORTEE {
            if a.chemin.is_empty() || self.tic.is_multiple_of(10) {
                let c = self.case(j);
                self.diriger(i, c);
                if self.corps[i].chemin.is_empty() { self.interlocuteur = None; }
            }
            return;
        }
        self.interlocuteur = None;
        self.corps[i].chemin.clear();
        self.corps[i].cap = (dx.signum(), dy.signum());
        if self.dans_l_eau(q) { return self.devant_l_eau(q); }
        let t = if self.corps[j].dedans.is_some() { format!("{} est à l'intérieur, et n'ouvre pas.", self.w.nom(q)) }
        else if self.sonne(j) { "Aucune réponse. À peine un souffle.".into() } else if !self.tranquille(j) { "« Pas maintenant ! »".into() } else {
            self.corps[j].cap = (-dx.signum(), -dy.signum());
            self.corps[j].pause = self.tic + 5 * TICS_PAR_SECONDE;
            if self.approche == Approche::Parler && self.se_trahir_en_parlant(q) { return; }
            if self.approche == Approche::Engager { self.negocier(q) } else if self.approche == Approche::Detrousser { self.detrousser(q) } else {
                self.corps[j].mots += 1;
                self.entendus.insert(q);
                let n = self.corps[j].mots - 1;
                let t = self.tenir_parole(q).unwrap_or_else(|| self.dire(q, n));
                let mut demande = self.demander(q, n);
                for v in [
                    self.parler_de_la_lame(q),
                    self.parler_d_argent(q),
                    self.parler_de_foi(q),
                    self.parler_de_chansons(q),
                    self.courtiser(q),
                    self.parler_d_alliance(q),
                    self.parler_du_don(q),
                    self.inviter(q),
                    self.poster(q),
                    self.parler_des_taches(q),
                    self.enseigner(q),
                    self.parler_de_la_suite(q),
                    self.parler_a_son_enfant(q),
                    self.parler_de_l_heritage(q),
                    self.parler_a_l_ennemi(q),
                    self.parler_des_eclats(q),
                    self.parler_du_proces(q),
                    self.provoquer(q),
                    self.verser(q),
                    self.vendre_une_fiole(q),
                    self.parler_aux_chandelles(q),
                    self.souffler(q),
                    self.faire_sentir(q),
                    self.parler_des_morts(q),
                    self.parler_du_pays(q),
                    self.parler_du_chemin(q),
                    self.percer(q),
                    (self.w.personnes[q].metier == Metier::Marchand && self.w.adulte(q) && self.route.is_none())
                        .then(|| vec![("voir ce qui s'achète et se vend".to_string(), 0, Offre::Marche(false))]),
                ]
                .into_iter()
                .flatten()
                {
                    demande.get_or_insert_default().1.extend(v);
                }
                if let Some((mots, choix)) = demande { return self.proposer(self.w.nom(q), format!("{t}\n{mots}"), choix); }
                t
            }
        };
        self.parole = Some((q, t, self.tic));
    }

    /// Ce que q a sur le cœur, sujet après sujet. Tout vient de la chronique.
    fn dire(&self, q: Pid, n: usize) -> String {
        let w = &self.w;
        let x = &w.personnes[q];
        let pl = Plume::new(w);
        if w.age(q) < 13 { return ["« T'es qui, toi ? »", "« Tu sais te battre ? Montre ! »", "« Ma mère dit de ne pas parler aux inconnus. »"][n % 3].into(); }
        if let Some(m) = w.masque_de(self.moi).filter(|_| self.trompe(q)) {
            return match m.tenue {
                Tenue::Pelerin => [format!("« {}, c'est ça ? On n'en voit plus guère, des pèlerins. »", m.nom), "« Tu vas loin, comme ça ? »".into(), "« Prie pour nous, si tu y penses. »".into()][n % 3].clone(),
                Tenue::Couleurs(h) if w.opinion(q, w.decideur(h).unwrap_or(q)) < -15 => format!("« Un manteau des {}. Passe ton chemin. »", w.nom_maison(h)),
                Tenue::Couleurs(h) => format!("« Que veulent les {}, cette fois ? »", w.nom_maison(h)),
            };
        }
        if let Some(t) = self.se_souvenir_de_nous(q).filter(|_| n.is_multiple_of(3)) { return t; }
        if w.opinion(q, self.moi) <= -40 { return ["« Toi. Ne t'approche pas. »", "« Je n'ai rien oublié. »", "« Un jour, tu paieras. »"][n % 3].into(); }
        let salut = match (x.metier, x.traits.compassion > 50) {
            (Metier::Noble, true) => format!("« {}. Et toi, tu as un nom ? »", w.nom(q)),
            (Metier::Noble, false) => "« On s'écarte, quand je passe. »".into(),
            (Metier::Chevalier, _) => "« Garde tes mains loin de ta ceinture, et tout ira bien. »".into(),
            (Metier::Pretre, _) => "« Les dieux voient aussi les inconnus. »".into(),
            (Metier::Marchand, _) => "« Regarder ne coûte rien. Toucher, si. »".into(),
            (_, true) => format!("« Tu n'es pas d'ici. Moi, c'est {}. »", x.prenom),
            _ => "« J'ai du travail. »".into(),
        };
        let mut v = vec![salut];
        if let Some(t) = self.propos_de_peste(q).filter(|_| n.is_multiple_of(2)) { return t; }
        if self.bande.contains(&q) { v = self.propos_de_route(q); }
        if let Some(l) = w.arrive_depuis(q, 60) { v.push(pl.texte(&format!("« J'ai vécu {}, avant. On s'habitue. »", crate::sim::al(l)), false)); }
        if let Some(k) = w.compagnie_de(q) { v.push(if k.gens[0].0 == q { "« On ne reste nulle part. C'est là qu'on est le mieux. »".into() } else { format!("« Je marche avec {}. Demain, on sera ailleurs. »", w.personnes[k.gens[0].0].prenom) }); }
        // On ne confie ses rancunes qu'à quelqu'un qu'on ne déteste pas.
        if w.opinion(q, self.moi) > -15 {
            if let Some(s) = x.souvenirs.iter().filter(|s| w.vivant(s.cible) && s.cible != self.moi && w.poids_actuel(s) <= -25).min_by_key(|s| w.poids_actuel(s)) {
                v.push(format!("« {}, je m'en souviens. Entre nous, il y a {}. »", w.nom(s.cible), pl.texte(&s.motif, false)));
            }
            let bruit = x.croyances.keys().rev().copied().find(|&c| match w.rumeurs[c].sujet { Sujet::Meurtre { tueur, victime } => tueur != q && victime != q && w.proche(q, tueur) < 3, _ => false });
            if let Some(Sujet::Meurtre { tueur, victime }) = bruit.map(|c| w.rumeurs[c].sujet) {
                v.push(format!("« On dit que la mort {}, c'était {}. Je n'ai rien dit, hein. »", de(&w.nom(victime)), w.nom(tueur)));
            }
        }
        let proche = |f: &dyn Fn(&Evenement) -> bool| w.evts.iter().enumerate().rev().take_while(|(_, e)| w.date - e.date < 60).find(|(_, e)| f(e)).map(|(i, _)| i);
        if let Some(e) = proche(&|e| e.poids >= 45) { v.push(format!("{} {}. »", pl.texte(&format!("« Tu as entendu, {} ?", crate::sim::al(w.evts[e].lieu)), false), pl.titre(e))); }
        if let Some(c) = x.conjoint { v.push(format!("« {} m'attend à la maison. »", w.personnes[c].prenom)); }
        if let Some(k) = x.liens.iter().find(|k| k.ami && w.vivant(k.avec)) { v.push(format!("« Si tu croises {}, dis bonjour de ma part. »", w.nom(k.avec))); }
        v[n % v.len()].clone()
    }

    /// Ce que tout le monde sait de quelqu'un, une ligne par fait.
    pub fn fiche(&self, q: Pid) -> Vec<String> {
        let w = &self.w;
        let (x, e, pl) = (&w.personnes[q], w.e(q), Plume::new(w));
        let mut v = vec![self.nom_vu(q) + &x.renom.map_or(String::new(), |r| format!(", dit{e} {}", r.surnom(w.femme(q))))];
        let a = w.age(q);
        v.push(format!("{}, {a} an{}", majuscule(if a < 13 { "enfant" } else { pl.metier(q) }), if a > 1 { "s" } else { "" }));
        if let Some(c) = self.corps_de(q).filter(|_| w.adulte(q)) { v.push(format!("Armes {}, {}", x.traits.armes, pl.texte(&self.nom_de_l_arme(q, c.arme), false))); v.extend(self.dire_le_harnois(c)); }
        if let Some(r) = w.relique_de(q, Chose::Lame) { v.push(format!("{} : {}", w.nom_de_relique(r), pl.texte(&w.histoire_de_relique(r), false))); }
        v.extend(self.savoirs_de(q));
        v.extend(self.ses_betes(q));
        if w.malade(q) { v.push(match w.forces_de(q) { 60.. => "Malade, mais la fièvre recule".into(), 25.. => "Malade de la peste".to_string(), _ => "La peste. À peine un souffle".into() }); }
        match self.transi(q) { 0 => {} 1 => v.push(format!("Transi{e}")), _ => v.push(format!("Gelé{e}")) }
        if let Some(r) = w.relique_de(q, Chose::Anneau) { v.push(majuscule(&pl.texte(&w.nom_de_relique(r), false))); }
        if w.personnes[q].manteau { v.push("Un manteau".into()); }
        if x.jet != Jet::Rien { let n = self.fleches_de(q); v.push(format!("{}, {}{}", majuscule(x.jet.nom()), match n { 0 => "plus une flèche".into(), 1 => "une flèche".into(), n => format!("{n} flèches") }, if self.au_dos.contains(&q) { ", au dos" } else { "" })); }
        match self.faim(q) { 0 => {} 1 => v.push("A faim".into()), _ => v.push(format!("Affamé{e}")) }
        if q != self.moi { v.extend(self.corps_de(q).and_then(|c| c.sante.plaies())); }
        if let Some(m) = self.corps_de(q).map(|c| c.sante.marques()).filter(|m| !m.is_empty()) { v.push(majuscule(&m)); }
        if w.tremblement(q) > 0 { v.push("La main tremble".into()); }
        if let Some(k) = w.ecole_de(q).map(|k| &w.ecoles[k]) { v.push(if k.maitre == q { format!("Enseigne à {} : {}", w.nom(k.eleve), k.quoi.nom()) } else { format!("Apprend auprès {} : {}", de(&w.nom(k.maitre)), k.quoi.nom()) }); }
        if let Some(k) = w.ennemi_de(q).filter(|k| k.cible == self.moi) { v.push(match k.retours { 0 => "A juré de te retrouver".into(), 1 => "Ton ennemi, une rencontre".into(), n => format!("Ton ennemi, {n} rencontres") }); }
        v.extend(self.etat_du_don(q));
        if !w.vivant(q) { v.push(format!("Mort{e}, {}", pl.texte(&x.cause_mort, false))); return v; }
        if q == self.moi {
            if let Some(m) = w.masque_de(q) { v.push(match m.tenue { Tenue::Pelerin => format!("Se fait appeler {}", m.nom), Tenue::Couleurs(h) => format!("Aux couleurs des {}, sous le nom de {}", w.nom_maison(h), m.nom) }); if m.somme > 0 { v.push(format!("Ce nom vaut {}", pieces(m.somme))); } }
            v.push(match x.or() { 0 => "Pas une pièce".into(), 1 => "1 pièce d'or".into(), n => format!("{n} pièces d'or") });
            if !self.sac.is_empty() { v.push(format!("Dans ton sac : {}", self.sac.iter().map(|t| t.quoi.nom()).collect::<Vec<_>>().join(", "))); }
            if !self.commerce.cargaison.is_empty() { v.push(format!("Tu portes : {}", self.commerce.cargaison.iter().map(|(d, n)| format!("{n} {}", d.nom())).collect::<Vec<_>>().join(", "))); }
            if let Some(k) = w.cherche(q) { v.push(format!("Te cherche : {}", w.nom(k.qui))); }
            if self.fioles > 0 { v.push(if self.fioles == 1 { "Une fiole de poison".into() } else { format!("{} fioles de poison", self.fioles) }); }
            if self.maisonnee.vivres > 0 { v.push(format!("{} repas d'avance", self.maisonnee.vivres)); }
            if w.prix_de_sa_tete(q) > 0 { v.push(format!("Ta tête vaut {}", pieces(w.prix_de_sa_tete(q)))); }
            if self.au_travail() { v.push("Travaille".into()); }
            return v;
        }
        v.extend(self.regard(q));
        if let Some(m) = x.maison { v.push(format!("Maison {}{}", w.nom_maison(m), if w.maisons[m].chef == Some(q) { ", à sa tête" } else { "" })); }
        if let Some(k) = w.compagnie_de(q) { v.push(if k.gens[0].0 == q { "Mène une compagnie sur les routes".into() } else { format!("Marche avec {}", w.nom(k.gens[0].0)) }); }
        if let Some(l) = w.arrive_depuis(q, 120) { v.push(pl.texte(&format!("Arrivé{e} {}", crate::sim::dl(l)), false)); }
        if let Some(c) = x.conjoint { v.push(format!("Marié{e} à {}", w.nom(c))); }
        if let Some(c) = self.corps_de(q) {
            if c.sante.sonne != 0 { v.push("Sans connaissance".into()); return v; }
            if let Some(t) = self.occupation(q) { v.push(t.into()); return v; }
            v.push(match (c.fait, c.dedans.is_some()) {
                (Fait::Dort, true) => "Dort", (Fait::Dort, _) => "Rentre dormir", (Fait::Travaille, false) if c.chemin.is_empty() && matches!(c.cible, Some(Cible::Seuil(_))) => ["Fend du bois", "File de la laine", "Répare un outil", "Écosse des fèves"][q % 4],
                (Fait::Travaille, false) if c.cible == Some(Cible::Place) && self.jour_de_marche() => "Fait le marché", (Fait::Travaille, _) => "Travaille", (Fait::Puise, _) => "Tire de l'eau", (Fait::Mange, true) => "Mange", (Fait::Mange, _) => "Rentre manger",
                (Fait::Boit, true) => "Boit à la taverne", (Fait::Boit, _) if c.chemin.is_empty() => "Boit devant la taverne", (Fait::Boit, _) => "Va à la taverne", (Fait::Prie, true) => "Prie", (Fait::Prie, _) => "Va prier", (Fait::Flane, _) => "Flâne",
                (Fait::Joue, _) => "Joue", (Fait::Garde, _) => "Monte la garde", (Fait::Part, _) => if self.route.is_some() { "Voyage" } else { "Quitte le village" }, (Fait::Attend, _) => "Attend",
                (Fait::Seaux, _) => "Passe des seaux",
                (Fait::Suit, _) => "Te suit", (Fait::Vient, _) => "Cherche quelqu'un", (Fait::SeBat, _) => "Se bat", (Fait::Fuit, true) => "Se cache", (Fait::Fuit, _) => "S'enfuit", (Fait::SeRemet, true) => "Se remet de ses blessures", (Fait::SeRemet, _) => "Rentre se soigner",
            }.into());
        }
        v
    }
}
