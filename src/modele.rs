//! Les données du monde. Aucune règle ici : elles sont dans `sim/`.
//!
//! Repères : Les données, `opinion()`, `payer()`, les index.

use crate::alea::Alea;
use std::collections::{BTreeMap, BTreeSet};

/// Une personne : sa place dans `Monde::personnes`.
pub type Pid = usize;
/// Un événement : sa place dans `Monde::evts`. Plus petit veut dire plus ancien.
pub type Eid = usize;
/// Un lieu : sa place dans `Monde::lieux`.
pub type Lid = usize;
/// Une maison noble : sa place dans `Monde::maisons`.
pub type Mid = usize;
/// Une famille : sa place dans `Monde::familles`.
pub type Fid = usize;
/// Une rumeur : sa place dans `Monde::rumeurs`.
pub type Cid = usize;
/// Nombre de mois écoulés depuis l'an 0.
pub type Date = i32;

pub const MOIS: [&str; 12] = [
    "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre",
    "octobre", "novembre", "décembre",
];

pub fn an(d: Date) -> i32 {
    d.div_euclid(12)
}
pub fn date_txt(d: Date) -> String {
    format!("{} {}", MOIS[d.rem_euclid(12) as usize], an(d))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sexe {
    F,
    H,
}

/// Ce que quelqu'un fait de ses journées.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Metier {
    Noble,
    Chevalier,
    Pretre,
    Marchand,
    Artisan,
    Paysan,
}

/// Ce qui, dans un caractère, peut changer avec la vie. Les `armes` s'apprennent autrement.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trempe { Honneur, Courage, Compassion, Ruse, Avidite, Piete, Ambition }

/// Le caractère, de 1 à 100. Il pèse sur chaque décision. Les épreuves le déplacent (`sim/caractere.rs`), les `armes` progressent en se battant.
#[derive(Clone, Copy, Debug)]
pub struct Traits {
    pub ambition: i32,
    pub honneur: i32,
    pub courage: i32,
    pub ruse: i32,
    pub compassion: i32,
    pub avidite: i32,
    pub piete: i32,
    pub armes: i32,
}

/// Le don de magie, vu par les autres.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Don {
    /// Pas de don manifesté (mais les gènes peuvent dormir).
    Aucun,
    /// Éveillé et dissimulé.
    Cache,
    /// Éveillé et connu de tous.
    Connu,
}

/// Ce qu'une personne garde sur le cœur. Négatif : rancune. Positif : gratitude.
#[derive(Clone, Debug)]
pub struct Souvenir {
    pub cible: Pid,
    pub poids: i32,
    pub evt: Eid,
    pub date: Date,
    pub herite_de: Option<Pid>,
    pub motif: String,
}

/// Une croyance peut être fausse. Les décisions s'appuient sur elle, jamais sur la vérité.
#[derive(Clone, Debug)]
pub struct Croyance {
    pub source: Option<Pid>,
    pub date: Date,
}

/// Un événement que les villages se répètent, et où il en est.
#[derive(Clone, Debug)]
pub struct Nouvelle {
    pub evt: Eid,
    pub recues: BTreeMap<Lid, Recue>,
    /// Quelqu'un, quelque part, a déjà envoyé de l'aide.
    pub aidee: bool,
}
/// Quand un village l'a apprise, d'où elle venait, ce qu'on lui a dit, et qui a brodé.
#[derive(Clone, Copy, Debug)]
pub struct Recue {
    pub date: Date, pub de: Lid, pub dite: Dite, pub par: Option<Pid>,
    /// Elle est arrivée fausse, même si l'on sait mieux depuis.
    pub fausse: bool,
}
/// Ce qui reste du vrai à l'arrivée.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dite { Vraie, Enflee,
    /// On nomme quelqu'un d'autre : un frère, un fils.
    Autre(Pid) }

/// Ce dont on parle à voix basse.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Sujet {
    Meurtre { tueur: Pid, victime: Pid },
    Batard { enfant: Pid, pere: Pid },
    Mage { qui: Pid },
}

/// Une affirmation qui circule, vraie ou non.
#[derive(Clone, Debug)]
pub struct Rumeur {
    pub sujet: Sujet,
    pub vraie: bool,
    pub evt: Eid,
    pub date: Date,
    /// Qui l'a inventée, si elle est fausse et délibérée.
    pub auteur: Option<Pid>,
    pub origine: String,
    /// Tout le monde sait maintenant que c'était un mensonge.
    pub eventee: bool,
}

/// Un meurtre que personne n'a vu. Tant qu'il est là, on peut encore se tromper, ou comprendre.
#[derive(Clone, Copy, Debug)]
pub struct Mystere {
    pub victime: Pid,
    pub tueur: Pid,
    /// Le meurtre, ou ce qu'on a fait depuis pour le cacher.
    pub evt: Eid,
    /// On croit à un accident, ou à une fièvre.
    pub accident: bool,
    /// Les proches ont déjà cherché un nom.
    pub cherche: bool,
    /// Le tueur a déjà tenté de brouiller les pistes : on ne trompe pas deux fois.
    pub brouille: bool,
}

/// Ce que vaut une parole. Celui qui l'entend n'en sait rien.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dit {
    Rien,
    Vu,
    /// Il croit avoir vu.
    Confond,
    /// Il sait, et se tait pour quelqu'un.
    Couvre,
    Ment,
    /// Il sait seulement qui en voulait au mort.
    Grief,
    /// Un objet, une trace : cela ne ment pas, mais on peut l'avoir posé là.
    Chose,
}
/// Une parole ou une trace, et qui elle accable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Indice { pub de: Option<Pid>, pub contre: Option<Pid>, pub dit: Dit }
/// `qui` cherche qui a tué `victime`. `evt` : le dernier pas ; `mort` : le meurtre.
#[derive(Clone, Debug)]
pub struct Enquete { pub qui: Pid, pub victime: Pid, pub tueur: Pid, pub mort: Eid, pub evt: Eid, pub debut: Date, pub indices: Vec<Indice>, pub nomme: Option<Pid>,
    /// Le tueur a arrangé la scène.
    pub brouille: bool }

/// Où l'on croit que se trouve un lieu, à qui on le croit, et depuis quand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Repere { pub x: i32, pub y: i32, pub maitre: Mid, pub date: Date,
    /// De ses propres yeux.
    pub vu: bool }
/// Une carte du royaume, avec ses erreurs. `main` : la maison qui l'a achetée.
#[derive(Clone, Debug)]
pub struct Carte { pub auteur: Pid, pub evt: Eid, pub main: Option<Mid>, pub reperes: BTreeMap<Lid, Repere>,
    /// On y a déplacé des villages pour nuire.
    pub expres: bool }

/// Un carré de pays, loin de tout.
pub type Pan = (i32, i32);
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nature { Lande, Bois, Marais, Col }
impl Nature { pub fn nom(self) -> &'static str { match self { Nature::Lande => "la lande", Nature::Bois => "les bois", Nature::Marais => "le marais", Nature::Col => "les cols" } } }
/// Ce que cachent les endroits où personne ne passe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Merveille { Source, Grotte, Pierres, Arbre, Epave }
impl Merveille { pub fn nom(self) -> &'static str { match self { Merveille::Source => "La Source", Merveille::Grotte => "La Grotte", Merveille::Pierres => "Les Pierres", Merveille::Arbre => "Le Chêne", Merveille::Epave => "La Charrette" } } }
/// Le premier à l'avoir vue lui a laissé un nom.
#[derive(Clone, Debug)]
pub struct Trouvaille { pub ou: Pan, pub quoi: Merveille, pub nom: String, pub par: Pid, pub evt: Eid }
/// Mort hors des routes. Tant qu'on ne l'a pas trouvé, les siens laissent la porte ouverte.
#[derive(Clone, Copy, Debug)]
pub struct Perdu { pub qui: Pid, pub ou: Pan, pub evt: Eid, pub trouve: Option<Eid> }

/// Ce que quelqu'un cherche en ce moment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum But {
    Pouvoir,
    Vengeance(Pid),
    Amour(Pid),
    Devoir,
    Richesse,
    Survie,
}

/// Ce qu'on dit de quelqu'un, partout et toute sa vie.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Renom {
    Juste,
    Parjure,
    Brave,
    Lache,
    Cruel,
}

impl Renom {
    pub fn contraires(self) -> &'static [Renom] {
        match self {
            Renom::Juste => &[Renom::Parjure, Renom::Cruel],
            Renom::Parjure | Renom::Cruel => &[Renom::Juste],
            Renom::Brave => &[Renom::Lache],
            Renom::Lache => &[Renom::Brave],
        }
    }
    pub fn surnom(self, femme: bool) -> &'static str {
        match (self, femme) {
            (Renom::Juste, false) => "le Juste", (Renom::Juste, true) => "la Juste",
            (Renom::Parjure, false) => "le Parjure", (Renom::Parjure, true) => "la Parjure",
            (Renom::Brave, false) => "le Brave", (Renom::Brave, true) => "la Brave",
            (Renom::Lache, false) => "le Lâche", (Renom::Lache, true) => "la Lâche",
            (Renom::Cruel, false) => "le Cruel", (Renom::Cruel, true) => "la Cruelle",
        }
    }
    /// L'effet de ce nom sur quelqu'un qui a ces traits : on juge selon ce qu'on est.
    pub(crate) fn regard(self, t: &Traits) -> i32 {
        match self {
            Renom::Juste => 8 + t.honneur / 8,
            Renom::Parjure => -10 - t.honneur / 5,
            Renom::Brave => 5 + t.courage / 8,
            Renom::Lache => -5 - t.courage / 6,
            Renom::Cruel => -8 - t.compassion / 5,
        }
    }
}

/// Un ami, ou un rival. Le lien existe toujours des deux côtés.
#[derive(Clone)]
pub struct Lien {
    pub avec: Pid,
    pub ami: bool,
    /// Ce qui l'a fait naître, puis la dernière manche entre rivaux.
    pub evt: Eid,
    pub victoires: i32,
}

/// Ce qu'on peut poursuivre pendant des années.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dessein {
    /// Reprendre une terre perdue par sa maison.
    Terre(Lid),
    /// Marier cet enfant, adulte, dans la maison qui tient le Haut-Siège.
    HautSiege(Pid),
    /// Venger ce parent assassiné.
    Venger(Pid),
    /// Bâtir ici un des `OUVRAGES`.
    Batir(Lid, usize),
}

/// Un but qu'on se donne soi-même.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Envie { Or(i64), Champs, Hameau, Fief, Maison, Nom, Metier(Savoir), Pays,
    /// Le mort, et celui qu'on tient pour coupable.
    Venger(Pid, Pid) }
/// Un but dit tout haut. `vus` : les villages où l'on est passé depuis.
#[derive(Clone, Debug)]
pub struct Jure { pub qui: Pid, pub quoi: Envie, pub evt: Eid, pub debut: Date, pub vus: Vec<Lid> }

/// Un projet en cours. Il finit après trois étapes, trois échecs, ou quand son but disparaît.
#[derive(Clone)]
pub struct Projet {
    pub qui: Pid,
    pub maison: Option<Mid>,
    pub but: Dessein,
    /// Contre qui, pour une vengeance ; avec qui, pour un mariage.
    pub cible: Option<Pid>,
    pub etape: u8,
    pub echecs: u8,
    /// Le dernier pas, que le suivant citera.
    pub evt: Eid,
    pub debut: Date,
    pub prochain: Date,
}

/// Ce qui amène quelqu'un devant une autre personne, dans la bulle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Affaire { Piller, Venger, Justice, Remercier, Prime,
    /// Reprendre une lame de famille.
    Reclamer,
    /// Jeter son gant.
    Defi,
    /// Porter une convocation.
    Citer,
    /// Dire au seigneur que le village n'en peut plus.
    Doleances,
    /// Demander un prêt, et venir reprendre ce qui est dû.
    Quemander, Recouvrer,
    /// Demander où l'on était, cette nuit-là.
    Questionner,
    /// Des torches, la nuit, pour un mage.
    Purifier,
    /// Dire qu'en face, on paie mieux.
    Debaucher,
    /// Rendre les coups d'il y a des années.
    Retour,
    /// Remonter le fleuve, et se servir.
    Voiles,
    /// Faire mal, parce qu'un autre a payé pour.
    Besogne,
    /// Proposer un pacte à une maison, ou lui rappeler celui qu'elle a juré.
    Pacte, Appel }
impl Affaire { pub fn paisible(self) -> bool { matches!(self, Affaire::Pacte | Affaire::Appel | Affaire::Questionner | Affaire::Remercier | Affaire::Citer | Affaire::Doleances | Affaire::Quemander | Affaire::Debaucher) } }

/// D'où vient l'or, et où il doit revenir : quelqu'un, pour lui-même ou pour la maison qu'il mène.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Compte { pub qui: Pid, pub maison: Option<Mid> }
impl Compte { pub fn de(qui: Pid) -> Compte { Compte { qui, maison: None } } }
/// Ce qu'on perd si l'on ne paie pas : rien que sa parole, ou ses champs et sa maison.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gage { Parole, Champs }
/// `de` doit `du` à `a`, au mois `quand`.
#[derive(Clone, Debug)]
pub struct Dette { pub de: Compte, pub a: Compte, pub du: i64, pub quand: Date, pub gage: Gage, pub evt: Eid,
    /// Combien de fois on a déjà réclamé.
    pub relances: u32,
    /// Il paie de ses bras, mois après mois.
    pub labeur: bool }

/// Réfugié dans une chapelle, sous la garde d'un prêtre.
#[derive(Clone, Copy, Debug)]
pub struct Asile { pub qui: Pid, pub gardien: Pid, pub lieu: Lid, pub evt: Eid, pub depuis: Date }
/// Un mort sur la tombe de qui l'on prie.
#[derive(Clone, Copy, Debug)]
pub struct Saint { pub qui: Pid, pub lieu: Lid, pub evt: Eid }
/// Ce qu'on va demander à une tombe : un pardon, l'oubli d'une haine, un peu de raison, ou rien.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Voeu { Remords, Rancune, Guerison, Ferveur }
#[derive(Clone, Copy, Debug)]
pub struct Pelerin { pub qui: Pid, pub de: Lid, pub vers: Lid, pub retour: Date, pub voeu: Voeu, pub evt: Eid }
/// L'or est une faute, les mages sont une souillure, ou les mages sont un signe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Credo { Pauvrete, Flammes, Don }
/// Un prêche que les prêtres n'aiment pas. `gens` : ceux qui y croient, le fondateur d'abord.
#[derive(Clone, Debug)]
pub struct Heresie { pub evt: Eid, pub nom: String, pub credo: Credo, pub gens: Vec<Pid>, pub depuis: Date }

/// Une lice au Haut-Siège, ouverte pendant le mois `quand`.
#[derive(Clone, Copy, Debug)]
pub struct Tournoi { pub lieu: Lid, pub quand: Date, pub evt: Eid }

/// Une affaire qui attend son juge.
#[derive(Clone, Debug)]
pub struct Audience { pub accuse: Pid, pub plaignant: Pid, pub rumeur: Option<Cid>, pub severite: i32, pub pourquoi: &'static str, pub evt: Eid, pub lieu: Lid, pub quand: Date,
    /// Ce qu'on a dit pour lui, moins ce qu'on a dit contre.
    pub poids: i32,
    /// Ceux qui ne diront plus rien, et tout ce que chacun a fait avant l'audience.
    pub tus: Vec<Pid>, pub appuis: Vec<(Pid, Eid)> }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict { Mort, Exil, Grace }

/// Une tête mise à prix.
#[derive(Clone, Copy, Debug)]
pub struct Tete { pub qui: Pid, pub somme: i64, pub evt: Eid, pub par: Mid, pub depuis: Date }

/// Quelqu'un qu'on tient enfermé : un seigneur dans son cachot, ou une bande dans les bois.
#[derive(Clone, Copy, Debug)]
pub struct Captif { pub qui: Pid, pub par: Pid, pub brigands: bool, pub mois: i32, pub somme: i64, pub evt: Eid,
    /// Au fond d'une mine plutôt qu'au cachot.
    pub mine: bool,
    /// Où il est tenu, et où il vivait.
    pub lieu: Lid, pub chez: Lid }

/// Des gens sans maître, dans les bois, au bord d'une route. Le chef vient en premier.
#[derive(Clone, Debug)]
pub struct Bande { pub gens: Vec<Pid>, pub entre: (Lid, Lid), pub evt: Eid, pub depuis: Date }

/// La peste dans un village. `source` est la première, celle dont toutes les autres viennent.
#[derive(Clone, Copy, Debug)]
pub struct Fleau { pub lieu: Lid, pub source: Eid, pub evt: Eid, pub jusque: Date, pub barre: Option<Eid>,
    /// Une fois par siècle ou deux, celle dont on parlera encore dans cent ans.
    pub grande: bool }

/// Quelqu'un que la peste tient. À zéro il meurt, à cent il se lève.
#[derive(Clone, Copy, Debug)]
pub struct Malade { pub qui: Pid, pub evt: Eid, pub source: Eid, pub forces: i32,
    /// Qui est resté à son chevet.
    pub garde: Option<Pid> }

/// Ce qu'un compagnon de route fait de ses journées.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Emploi { Garder, Chasser, Forger, Soigner, Peiner }
impl Emploi {
    pub const TOUS: [Emploi; 5] = [Emploi::Garder, Emploi::Chasser, Emploi::Forger, Emploi::Soigner, Emploi::Peiner];
    pub fn verbe(self) -> &'static str { match self { Emploi::Garder => "monte la garde", Emploi::Chasser => "chasse", Emploi::Forger => "forge", Emploi::Soigner => "soigne", Emploi::Peiner => "loue ses bras" } }
}

/// Des gens sans terre qui marchent ensemble, chacun à sa tâche. Le chef vient en premier.
#[derive(Clone, Debug)]
pub struct Compagnie { pub gens: Vec<(Pid, Emploi)>, pub evt: Eid, pub depuis: Date, pub faits: u32,
    /// Elle s'est déjà battue pour de l'or.
    pub lames: bool }
/// Ce qu'une chanson fait de celui qu'elle raconte.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ton { Gloire, Honte, Larmes }
/// En quoi elle ment : sur le nombre, sur l'endroit (voici le vrai), ou sur la personne (voici la vraie).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ecart { Nombre, Lieu(Lid), Autre(Pid) }
/// Un fait arrivé pour de bon, et ce qu'on en chante. `connue` : les villages où on la sait, le premier d'abord.
#[derive(Clone, Debug)]
pub struct Chanson { pub sur: Pid, pub fait: Eid, pub ton: Ton, pub titre: String, pub couplets: Vec<String>, pub ecart: Ecart, pub auteur: Pid, pub client: Option<Pid>, pub evt: Eid,
    pub connue: Vec<Lid>, pub depuis: Date, pub oubliee: Option<Date> }
/// Des lames louées à une maison, le temps d'une guerre. `compagnie` : son événement fondateur ; rien, c'est la bande du joueur.
#[derive(Clone, Copy, Debug)]
pub struct Contrat { pub chef: Pid, pub compagnie: Option<Eid>, pub pour: Mid, pub solde: i64, pub evt: Eid,
    /// La dernière fois qu'on les a vus se battre.
    pub vu: Date, pub impayes: u8 }

/// Ce qu'un meneur crie avant que tout le monde coure : foncer, serrer les rangs, passer par le côté, reculer pour mieux revenir.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tactique { Charge, Ligne, Flanc, Feinte }

/// Le temps qu'il fait.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ciel { Clair, Pluie, Brouillard, Neige, Tempete }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Espece { Loup, Ours, Cerf,
    /// Ce qui sort d'une terre morte.
    Bleme }

/// Une route que le don a brûlée. `force` : ce qu'il lui reste à vivre, `eclats` : ce qui brille encore par terre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Friche { pub entre: (Lid, Lid), pub evt: Eid, pub mage: Pid, pub force: i32, pub eclats: i32, pub depuis: Date }

/// Ce qui tue de loin.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Jet { Rien, Arc, Arbalete }

/// Ce qui reste d'une histoire finie : le fort d'une maison qui a perdu sa terre, la tombe d'un mage, le tertre d'un tué à la guerre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vestige { Fort(Mid), Tombeau, Tertre }

/// Un lieu perdu, à l'écart d'une route. `evt` dit d'où il vient, `gens` qui y repose, `vide` qui l'a pillé et quand.
#[derive(Clone, Debug)]
pub struct Ruine { pub quoi: Vestige, pub entre: (Lid, Lid), pub evt: Eid, pub gens: Vec<Pid>, pub relique: Option<usize>, pub depuis: Date, pub vide: Option<(Date, Eid)> }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chose { Lame, Anneau }

/// Un objet dont on sait à qui il fut. `main` : qui l'a sur lui, mort ou vif. `passe` : chacun de ses maîtres, et comment il l'est devenu.
#[derive(Clone, Debug)]
pub struct Relique { pub chose: Chose, pub nom: String, pub main: Option<Pid>, pub passe: Vec<(Pid, Eid)>, pub forgeron: Option<(Pid, Eid)>, pub tues: Vec<(Pid, Eid)>,
    /// À qui on l'a prise, tant que les siens la réclament.
    pub du: Option<Pid>,
    /// Ce qui lui reste de fil, sur cent ; quand elle s'est brisée ; qui l'a reforgée.
    pub etat: i32, pub brisee: Option<Eid>, pub reforgee: Option<(Pid, Eid)> }

/// Ce qu'on porte à la guerre. `etat` : sur cent. `de` : qui l'a faite, et quand. `manque` : ce qui a empêché de la réparer.
#[derive(Clone, Copy, Debug)]
pub struct Cotte { pub mailles: bool, pub etat: i32, pub de: Option<(Pid, Eid)>, pub manque: Option<Eid> }

/// Une armure commandée, que l'on bat mois après mois. `fer` : ce qu'on y a déjà mis, en dixièmes de ballot.
#[derive(Clone, Copy, Debug)]
pub struct Facon { pub pour: Pid, pub artisan: Pid, pub finit: i32, pub evt: Eid, pub retard: Option<Eid>, pub fer: i64 }

/// L'habit qu'on a mis pour ne plus être soi.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tenue { Pelerin, Couleurs(Mid) }

/// Quelqu'un qui se fait passer pour un autre. `somme` : ce que vaut la tête du faux nom. `connu` : ceux qui savent.
#[derive(Clone, Debug)]
pub struct Masque { pub qui: Pid, pub tenue: Tenue, pub nom: String, pub evt: Eid, pub somme: i64, pub connu: Vec<Pid>,
    /// Ceux qui en veulent au faux nom : combien, depuis quoi, pourquoi.
    pub dettes: Vec<(Pid, i32, Eid, String)> }

/// Un toit parti en fumée : celui de ce foyer, et de ceux qui y dormaient. `reste` : les mois qu'il faut pour le relever.
#[derive(Clone, Debug)]
pub struct Brulis { pub lieu: Lid, pub foyer: Pid, pub gens: Vec<Pid>, pub evt: Eid, pub reste: i32 }
/// Un feu que la chronique a décidé là où se tient le joueur : la bulle le fera prendre. `par` : qui l'a mis, et si on l'a vu.
#[derive(Clone, Debug)]
pub struct Etincelle { pub chez: Pid, pub par: Option<(Pid, bool)>, pub causes: Vec<Eid> }

/// Les bêtes qui vivent avec nous.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Betail { Cheval, Chien }

/// Un cheval ou un chien. `acquis` : comment son maître l'a eu. Sans maître, on l'a perdu de vue.
#[derive(Clone, Debug)]
pub struct Animal { pub espece: Betail, pub nom: String, pub robe: u8, pub ne: Date, pub maitre: Option<Pid>, pub acquis: Eid, pub mort: Option<(Date, Eid)> }

/// Des bêtes qui rôdent autour d'un village. `evt` : leur dernier méfait, ou ce qu'on a tenté contre elles.
#[derive(Clone, Debug)]
pub struct Meute { pub id: usize, pub espece: Espece, pub nombre: i32, pub lieu: Lid, pub tues: i32, pub evt: Option<Eid>, pub nom: Option<String>, pub depuis: Date }

/// Ce qui s'achète et se vend d'un village à l'autre.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Denree { Grain, Sel, Fer, Drap, Fourrures }

/// Une chaîne en travers du fleuve, dans ce village, et ce qu'il faut payer pour qu'on la baisse.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Peage { pub lieu: Lid, pub somme: i64, pub evt: Eid }

/// L'eau dans les rues d'un village, et jusqu'à quand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Crue { pub lieu: Lid, pub evt: Eid, pub jusque: Date }

/// Une mine d'or : ce que risque le plafond, et ce que ruminent ceux qu'on y enchaîne, sur cent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Galerie { pub lieu: Lid, pub peril: i32, pub hargne: i32 }

/// Un équipage venu de la mer. Le premier des `gens` mène. `quand` : le mois où l'on remet la voile ; `coups` : les villages déjà pris cette saison.
#[derive(Clone, Debug)]
pub struct Voile { pub gens: Vec<Pid>, pub prises: Vec<Prise>, pub evt: Eid, pub quand: Date, pub coups: i32 }
/// Quelqu'un qu'ils ont emmené, et d'où.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Prise { pub qui: Pid, pub chez: Lid, pub evt: Eid, pub depuis: Date }

/// Un enfant parti une nuit. `de` : le village où on l'attend.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fugue { pub qui: Pid, pub de: Lid, pub vers: Lid, pub depuis: Date, pub evt: Eid }

/// La foire de l'année. `lutte`, `course` : déjà courues, avec le joueur.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Foire { pub lieu: Lid, pub quand: Date, pub evt: Eid, pub lutte: bool, pub course: bool }

/// Par où l'on entre chez quelqu'un qui n'ouvre pas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Voie { Echelles, Belier, Sape, Poterne }
/// Une maison devant le manoir d'une autre. `vivres` : les mois qu'il reste à manger dedans ; `sape` : l'avancée de la galerie ;
/// `assaut` : celui qu'on a annoncé au joueur, et quand ; `camp` : le sien, 0 dehors, 1 derrière les pieux.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Siege { pub guerre: usize, pub lieu: Lid, pub par: Mid, pub contre: Mid, pub evt: Eid, pub depuis: Date, pub vivres: i32, pub sape: i32, pub belier: bool, pub rates: i32,
    pub assaut: Option<(Date, Voie)>, pub camp: Option<usize> }

/// Ce qui pèse sur tout un temps.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Air { Froid, Fer, Foi, Voiles, Or }
/// Des dizaines d'années qui se ressemblent, et le nom qu'elles ont pris. `jusque` : quand elle s'usera ; une fois finie, quand une autre peut commencer. `fin` : le mois où l'on en a parlé au passé.
#[derive(Clone, Debug)]
pub struct Epoque { pub air: Air, pub nom: String, pub evt: Eid, pub depuis: Date, pub jusque: Date, pub fin: Option<(Date, Eid)> }

/// Un receleur (le premier des `gens`) et ceux qui travaillent pour lui. `quand` : le mois où l'on repensera à un coup.
#[derive(Clone, Debug)]
pub struct Guilde { pub gens: Vec<Pid>, pub lieu: Lid, pub evt: Eid, pub quand: Date, pub coup: Option<Casse>, pub commandes: Vec<Commande> }
/// Ce qu'on projette à plusieurs : l'impôt sur la route, le coffre d'un manoir, quelqu'un au cachot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Projete { Convoi, Coffre, Ami(Pid) }
/// `vendu` : celui qui a parlé, et où c'est écrit. `attendu` : le joueur a dit qu'il viendrait.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Casse { pub quoi: Projete, pub lieu: Lid, pub quand: Date, pub evt: Eid, pub vendu: Option<(Pid, Eid)>, pub attendu: bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Besogne { Bourse, Raclee }
/// Payé d'avance. `prise` : le joueur s'en charge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Commande { pub par: Pid, pub cible: Pid, pub quoi: Besogne, pub somme: i64, pub evt: Eid, pub quand: Date, pub jusqu: Date, pub prise: bool }

/// Quelqu'un qui ne sait plus se lever de table. `gagnant` : celui qui lui a pris le dernier coup.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mordu { pub qui: Pid, pub perdu: i64, pub gagnant: Pid, pub evt: Eid }

/// Quelqu'un que les coups ont lié à un autre. `qui` cherche `cible`, s'entraîne, et revient en `quand`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ennemi { pub qui: Pid, pub cible: Pid,
    /// Leur dernière rencontre.
    pub evt: Eid, pub retours: u32, pub quand: Date,
    /// C'est lui qui est tombé, la dernière fois.
    pub perdu: bool }

/// Ce qu'un maître enseigne.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Matiere { Armes, Main(Savoir) }

impl Matiere { pub fn nom(self) -> &'static str { match self { Matiere::Armes => "armes", Matiere::Main(s) => s.nom() } } }

/// Quelqu'un qui apprend de quelqu'un, jusqu'à en savoir autant, claquer la porte (`fache`), ou l'enterrer.
#[derive(Clone)]
pub struct Ecole { pub maitre: Pid, pub eleve: Pid, pub quoi: Matiere, pub depuis: Date, pub evt: Eid, pub fin: Option<Date>, pub fache: bool }

/// L'état d'un bras ou d'une jambe : là, perdu, ou remplacé par du bois ou du fer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Moignon { Entier, Perdu, Remplace }

/// Ce que quelqu'un cherche à atteindre quand il frappe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vise { Tete, Bras, Jambes }
pub const MEMBRES_PERDABLES: [&str; 4] = ["bras gauche", "bras droit", "jambe gauche", "jambe droite"];

/// Quelqu'un a décidé d'aller trouver le joueur. La chronique décide, la bulle joue la scène.
#[derive(Clone, Debug)]
pub struct Visite {
    pub qui: Pid,
    pub affaire: Affaire,
    pub evt: Eid,
}

/// Ce qui s'apprend en le faisant.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Savoir { Forge, Soins, Champs, Discretion, Tir }

impl Savoir {
    pub const TOUS: [Savoir; 5] = [Savoir::Forge, Savoir::Soins, Savoir::Champs, Savoir::Discretion, Savoir::Tir];
    pub fn nom(self) -> &'static str { match self { Savoir::Forge => "forge", Savoir::Soins => "soins", Savoir::Champs => "champs", Savoir::Discretion => "discrétion", Savoir::Tir => "tir" } }
}

/// Quelqu'un, vivant ou mort. On n'efface personne : la chronique en a encore besoin.
#[derive(Clone)]
pub struct Personne {
    /// Ce qui fait ses dés à lui, tiré à sa naissance. Son numéro ne convient pas : il dépend de tous ceux qui sont nés avant.
    pub sceau: u64,
    pub prenom: String,
    pub famille: Fid,
    pub sexe: Sexe,
    pub naissance: Date,
    pub mort: Option<Date>,
    pub cause_mort: String,
    pub evt_mort: Option<Eid>,
    pub evt_naissance: Option<Eid>,
    /// Père reconnu par tous.
    pub pere: Option<Pid>,
    /// Père véritable.
    pub pere_reel: Option<Pid>,
    pub mere: Option<Pid>,
    pub conjoint: Option<Pid>,
    pub unions: Vec<Pid>,
    pub enfants: Vec<Pid>,
    pub lieu: Lid,
    pub metier: Metier,
    pub maison: Option<Mid>,
    pub traits: Traits,
    /// La pratique de chaque savoir, en centièmes, en plus de ce que donne le métier.
    pub savoirs: [i32; 5],
    /// Les bras puis les jambes, dans l'ordre de `MEMBRES_PERDABLES`.
    pub membres: [Moignon; 4],
    /// Les marques qui ne partiront plus : au visage, en travers du torse.
    pub balafres: [bool; 2],
    /// Les champs à son nom, et l'or enterré que personne d'autre ne connaît.
    pub terres: i64,
    cache: i64,
    pub mule: bool,
    pub manteau: bool,
    /// La dernière fois qu'on a tenté quelque chose pour son but.
    pub geste: Option<Date>,
    /// Ce que la vie a changé à son caractère : quel trait, de combien, et par quoi.
    pub epreuves: Vec<(Trempe, i32, Eid)>,
    pub jet: Jet,
    /// La maison qu'il a juré de servir.
    pub serment: Option<(Mid, Eid)>,
    /// Le dernier village quitté, et ce qui l'en a fait partir.
    pub venu: Option<(Lid, Eid)>,
    /// Allèles du don (0, 1 ou 2). Il ne s'éveille qu'avec deux.
    pub genes: u8,
    pub don: Don,
    pub raison: i32,
    /// Années de vie brûlées par la magie.
    pub usure: i32,
    or: i64,
    pub souvenirs: Vec<Souvenir>,
    pub croyances: BTreeMap<Cid, Croyance>,
    pub but: But,
    pub amour: Option<Pid>,
    /// Les actes publics dont on se souvient, et le surnom qu'ils ont fini par donner.
    pub actes: Vec<(Renom, i32, Eid)>,
    pub renom: Option<Renom>,
    pub liens: Vec<Lien>,
    /// Tout ce qu'on a entrepris : on ne s'y remet pas deux fois.
    pub desseins: Vec<Dessein>,
    pub evts: Vec<Eid>,
    pub derniere_action: Date,
    /// Les jours déjà promis à quelque chose, et jusqu'à quand on est loin.
    pub pris: i32,
    pub dehors: Date,
    /// Ce qu'on a appris récemment, dans l'ordre : seule matière des conversations.
    pub recents: Vec<(Cid, Date)>,
    /// Chez qui l'on grandit en gage de paix.
    pub otage: Option<(Mid, Eid)>,
}

impl Personne {
    pub(crate) fn nouvelle(prenom: String, famille: Fid, sexe: Sexe, naissance: Date, lieu: Lid, traits: Traits, sceau: u64) -> Personne {
        Personne {
            sceau,
            prenom, famille, sexe, naissance, mort: None, cause_mort: String::new(), evt_mort: None,
            evt_naissance: None, pere: None, pere_reel: None, mere: None, conjoint: None,
            unions: vec![], enfants: vec![], lieu, metier: Metier::Paysan, maison: None, traits, savoirs: [0; 5], membres: [Moignon::Entier; 4], balafres: [false; 2], terres: 0, cache: 0, mule: false, manteau: false, geste: None, epreuves: vec![], jet: Jet::Rien, serment: None, venu: None,
            genes: 0, don: Don::Aucun, raison: 100, usure: 0, or: 0, souvenirs: vec![],
            croyances: BTreeMap::new(), but: But::Devoir, amour: None, actes: vec![], renom: None, liens: vec![], desseins: vec![], evts: vec![],
            derniere_action: 0, pris: 0, dehors: 0, recents: vec![], otage: None,
        }
    }
    /// Ce qu'il a sur lui. Pour le changer : `Monde::payer`.
    pub fn or(&self) -> i64 { self.or }
    /// Ce qu'il a enterré.
    pub fn cache(&self) -> i64 { self.cache }
}

/// Les gens du commun qui portent le même nom.
#[derive(Clone)]
pub struct Famille {
    pub nom: String,
    pub gens: Vec<Pid>,
}

/// Ce qu'on peint sur le drap : un champ, un meuble, et de quel métal.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Blason { pub champ: u8, pub meuble: u8, pub or: bool }

/// Les `par` sont attaqués, et ont fait dire au joueur, qui mène les `allie`, qu'un pacte est un pacte. Passé `quand`, c'est non.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Appel { pub guerre: usize, pub evt: Eid, pub par: Mid, pub allie: Mid, pub quand: Date }

/// Une maison noble : son chef, son or, sa devise.
#[derive(Clone)]
pub struct Maison {
    pub famille: Fid,
    pub siege: Lid,
    pub devise: String,
    pub blason: Blason,
    /// L'impôt, sur cent, quand c'est le joueur qui l'a fixé.
    pub taux: Option<i32>,
    pub chef: Option<Pid>,
    pub regent: Option<Pid>,
    or: i64,
    pub fondee: Date,
    pub eteinte: Option<Date>,
    pub chefs: Vec<(Pid, Date)>,
    pub evts: Vec<Eid>,
    /// Ce qu'on croit d'elle : une victoire, une pendaison ou un défilé le montent, une défaite ou un refus impuni le baissent.
    pub prestige: i32,
    /// Qui garde la maison quand le chef est loin, et depuis quel départ.
    pub cles: Option<(Pid, Eid)>,
    /// Jusqu'à quand son dernier défilé la fait paraître plus forte qu'elle n'est.
    pub parade: Date,
    /// Ce qu'elle croit de la force des autres, et depuis quand.
    pub idees: BTreeMap<Mid, (i32, Date)>,
}

impl Maison {
    pub(crate) fn neuve(famille: Fid, siege: Lid, devise: &str, blason: Blason, fondee: Date) -> Maison {
        Maison {
            famille, siege, devise: devise.into(), blason, taux: None, chef: None, regent: None, or: 0,
            fondee, eteinte: None, chefs: vec![], evts: vec![], prestige: 0, cles: None, parade: 0, idees: BTreeMap::new(),
        }
    }
    /// Son trésor. Pour le changer : `Monde::payer`.
    pub fn or(&self) -> i64 { self.or }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Terrain {
    Plaine,
    Vallee,
    Cote,
    Montagne,
    Foret,
}

/// Ce que les gens ont fait d'un lieu, et ce que la terre leur a repris. Chaque trait garde l'événement qui l'a tracé.
#[derive(Clone, Debug, Default)]
pub struct Visage {
    /// Les champs gagnés sur les arbres, et ceux que les ronces ont pris.
    pub defriches: Vec<Eid>,
    pub ronces: Vec<Eid>,
    pub bourg: Option<Eid>,
    pub murs: Option<Murs>,
    pub pont: Option<Eid>,
}
/// Une enceinte de pierre, et combien de ses quatre pans sont debout.
#[derive(Clone, Copy, Debug)]
pub struct Murs { pub evt: Eid, pub pans: i32 }

/// Un village ou un hameau.
#[derive(Clone)]
pub struct Lieu {
    pub visage: Visage,
    pub nom: String,
    pub terrain: Terrain,
    pub x: i32,
    pub y: i32,
    pub voisins: Vec<Lid>,
    pub proprietaire: Mid,
    /// La maison qui l'a perdue en dernier, et comment.
    pub ancien: Option<(Mid, Eid)>,
    pub ouvrages: Vec<usize>,
    pub fertilite: i32,
    /// Fertilité naturelle : une terre maudite y revient lentement.
    pub fertilite_base: i32,
    pub peuple: i64,
    pub grenier: i64,
    /// Ce qu'il y a dans les remises : sel, fer, drap, fourrures.
    pub matiere: Remise,
    /// Ce qu'on y tient pour juste, rangé par `Usance`.
    pub moeurs: [Pli; 5],
    /// Ce qui court dans les bois alentour, sur cent.
    pub gibier: i32,
    or: i64,
    pub mine: bool,
    /// Ce que le village a à reprocher à son maître. Personne ne sait combien les autres en pensent : voir `qui_bougerait()`.
    pub colere: i32,
    /// Depuis quand il ne paie plus sa maison, et le jour où il l'a dit.
    pub refus: Option<(Date, Eid)>,
    pub malheur: Option<Eid>,
    /// Coupé du monde par la neige : jusqu'à quand, et depuis quel événement.
    pub neige: Option<(Date, Eid)>,
    pub evts: Vec<Eid>,
    /// Bâti au bord d'une route. Les villages n'en ont pas.
    pub hameau: Option<Hameau>,
    /// Celui qui la tient. Un hameau en a toujours un, un village rarement.
    pub tenure: Option<Tenure>,
}

impl Lieu {
    pub(crate) fn neuf(nom: String, terrain: Terrain, (x, y): (i32, i32), fertilite: i32, peuple: i64, grenier: i64) -> Lieu {
        Lieu {
            nom, terrain, x, y, voisins: vec![], proprietaire: 0, fertilite, fertilite_base: fertilite, peuple, grenier, gibier: 40, or: 0,
            mine: false, colere: 0, refus: None, malheur: None, neige: None, matiere: Remise::neuve(peuple), moeurs: Default::default(), ancien: None, ouvrages: vec![], evts: vec![], hameau: None, tenure: None, visage: Visage::default(),
        }
    }
    /// L'or du village. Pour le changer : `Monde::payer`.
    pub fn or(&self) -> i64 { self.or }
}
/// Les réserves d'un lieu, en dixièmes de ballot, rangées par denrée. Le grain n'y est pas : il est au grenier.
#[derive(Clone, Debug)]
pub struct Remise {
    pub reserves: [i64; 5],
    /// Depuis combien de mois chaque remise est vide.
    pub vides: [i32; 5],
    /// L'état des outils, sur cent. Sans fer, ils s'usent et la moisson s'en ressent.
    pub outils: i32,
    /// Ce qu'on tirait d'ici ne sort plus : jusqu'à quand, et pourquoi.
    pub arret: Option<(Date, Eid)>,
}
/// Ce sur quoi les villages ne s'accordent pas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Usance { Heritage, Duel, Magie, Etranger, Sang }
impl Usance {
    pub const TOUTES: [Usance; 5] = [Usance::Heritage, Usance::Duel, Usance::Magie, Usance::Etranger, Usance::Sang];
    /// Comment on le dit, une fois que c'est tenu.
    pub fn dit(self, tenu: i32) -> &'static str {
        match (self, tenu.signum()) {
            (Usance::Heritage, 1) => "les enfants partagent tout", (Usance::Heritage, -1) => "l'aîné prend tout, et personne ne discute",
            (Usance::Duel, 1) => "on règle ses comptes devant tous", (Usance::Duel, -1) => "tuer en duel, c'est tuer",
            (Usance::Magie, 1) => "on laisse les mages en paix", (Usance::Magie, -1) => "on brûle les mages",
            (Usance::Etranger, 1) => "l'étranger mange à table", (Usance::Etranger, -1) => "l'étranger paie plus cher",
            (Usance::Sang, 1) => "un mort se rachète", (Usance::Sang, -1) => "le sang se paie par le sang",
            _ => "chacun fait à son idée",
        }
    }
    pub(crate) fn cle(self, tenu: i32) -> &'static str {
        const CLES: [[&str; 3]; 5] = [["us_aine", "us_heritage", "us_partage"], ["us_sans_duel", "us_duel", "us_gant"], ["us_bucher", "us_magie", "us_mages"], ["us_porte", "us_etranger", "us_table"], ["us_corde", "us_sang", "us_rachat"]];
        CLES[self as usize][(tenu.signum() + 1) as usize]
    }
    pub(crate) fn titre(self, tenu: i32, al: &str) -> String {
        let quoi = match self { Usance::Heritage => "les héritages", Usance::Duel => "les duels", Usance::Magie => "les mages", Usance::Etranger => "les étrangers", Usance::Sang => "le sang versé" };
        if tenu == 0 { format!("On ne s'accorde plus sur {quoi} {al}") } else { format!("Un usage {al} : {}", self.dit(tenu)) }
    }
}
/// De quel côté penche un usage, sur cent, et s'il est tenu : 1, -1, ou 0.
#[derive(Clone, Default, Debug)]
pub struct Pli { pub pente: i32, pub tenu: i32, pub evt: Option<Eid>,
    /// Ce qui l'a fait pencher de ce côté, et duquel.
    pub traces: Vec<(Eid, bool)> }

/// Un village qui manque de quelque chose, et l'événement qui le dit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Penurie { pub lieu: Lid, pub quoi: Denree, pub evt: Eid }

/// Quelqu'un arrête les charrettes entre deux villages. `pris` : ce qu'il a gardé, en dixièmes de ballot.
#[derive(Clone, Debug)]
pub struct Barrage { pub par: Pid, pub entre: (Lid, Lid), pub evt: Eid, pub jusque: Date, pub pris: [i64; 5] }

impl Lieu {
    pub fn maitre(&self) -> Option<Pid> { self.tenure.as_ref().map(|t| t.maitre) }
    /// Un village tenu par quelqu'un, et pas un hameau.
    pub fn fief(&self) -> Option<&Tenure> { self.tenure.as_ref().filter(|_| self.hameau.is_none()) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edifice { Maison, Champ, Grenier, Forge, Atelier, Taverne, Chapelle, Palissade }

/// Une construction : son coin, sa largeur, sa hauteur, et les heures d'ouvrage qui manquent.
#[derive(Clone, Debug)]
pub struct Bati { pub quoi: Edifice, pub zone: (i32, i32, i32, i32), pub reste: i32 }

#[derive(Clone, Debug)]
pub struct Hameau {
    /// Les deux villages que relie la route, le plus petit numéro d'abord.
    pub entre: (Lid, Lid),
    pub fondation: Eid,
    /// Quand le dernier est parti, s'il n'y a plus personne.
    pub desert: Option<Eid>,
    /// Dans l'ordre où ils ont été finis.
    pub batis: Vec<Bati>,
    pub chantiers: Vec<Bati>,
}

/// Une terre que quelqu'un tient : un hameau par son maître, un village par le seigneur à qui la maison l'a laissé. Qui le possède en droit reste `proprietaire`.
#[derive(Clone, Debug)]
pub struct Tenure {
    pub maitre: Pid,
    /// Comment il l'a eue.
    pub origine: Eid,
    pub gardes: Vec<Pid>,
    /// Depuis quand la maison ne touche plus rien.
    pub insoumis: Option<(Date, Eid)>,
    /// Le mois où l'on viendra en armes : la maison, ou les villageois si `emeute`.
    pub menace: Option<(Date, Eid)>,
    pub emeute: bool,
    pub repousses: u32,
    /// L'impôt du village, sur cent. Un hameau n'en a pas.
    pub taille: i32,
    /// Ce qu'elle a rapporté au dernier automne.
    pub rente: i64,
}
impl Tenure { pub fn new(maitre: Pid, origine: Eid, taille: i32) -> Tenure { Tenure { maitre, origine, gardes: vec![], insoumis: None, menace: None, emeute: false, repousses: 0, taille, rente: 0 } } }

/// Deux villageois devant leur seigneur. `droit` : le premier a raison.
#[derive(Clone, Copy, Debug)]
pub struct Litige { pub lieu: Lid, pub entre: (Pid, Pid), pub quoi: &'static str, pub droit: bool, pub evt: Eid, pub depuis: Date,
    /// Le droit qu'on se dispute.
    pub sur: Option<Eid> }
/// Quelqu'un est allé d'un village à l'autre, et peut-être revenu.
#[derive(Clone, Copy, Debug)]
pub struct Trajet { pub qui: Pid, pub de: Lid, pub a: Lid, pub retour: bool }
/// `qui` attend quelqu'un qui est mort loin de là. `fini` : le jour où l'on a cessé de mettre son écuelle.
#[derive(Clone, Copy, Debug)]
pub struct Attente { pub qui: Pid, pub mort: Pid, pub evt: Eid, pub fini: Option<Eid> }
/// Ce qui peut se disputer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Disputable { Champ, Dette(i64) }
/// Un droit, et ceux qui s'en souviennent. `contre` : celui qui le tenait avant, ou qui doit. `dernier` : la dernière fois qu'un témoin s'est perdu.
#[derive(Clone, Debug)]
pub struct Droit { pub lieu: Lid, pub quoi: Disputable, pub qui: Pid, pub contre: Option<Pid>, pub evt: Eid, pub temoins: Vec<Pid>, pub ecrit: bool, pub dernier: Option<Eid> }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Genre {
    Fondation,
    Naissance,
    Mort,
    Mariage,
    Amour,
    Affront,
    Eveil,
    Magie,
    Folie,
    Meurtre,
    Complot,
    Duel,
    Revelation,
    Rumeur,
    Proces,
    Chantage,
    Succession,
    Alliance,
    Guerre,
    Bataille,
    Trahison,
    Paix,
    Famine,
    Peste,
    Revolte,
    Reconciliation,
    Anoblissement,
    /// Charges, impôts, arbitrages, tournois : la vie du Haut-Siège.
    Cour,
    Otage,
    Fiancailles,
    Renom,
    Amitie,
    Rivalite,
    Projet,
    /// Les faux noms, et ceux qui s'y sont trompés.
    Masque,
    /// Les toits qui brûlent, ceux qui les allument et ceux qui y courent.
    Feu,
    /// Ce qu'on doit, ce qu'on réclame, ce qu'on oublie.
    Dette,
    /// L'asile, les tombes où l'on prie, les prêches.
    Foi,
    /// Les compagnies qui se louent, et ce qu'elles prennent quand on ne les paie plus.
    Mercenaire,
    /// Ce qui manque dans un village, pourquoi, et qui le rapporte.
    Matiere,
    /// Ce qu'un village tient pour juste, et le jour où cela change.
    Coutume,
    /// Ce que l'on chante, et ce que cela change.
    Chanson,
    /// Les cicatrices, les mains qui tremblent, et ceux à qui l'on passe la main.
    Age,
    /// Les barques, les chaînes, les crues et les noyés.
    Fleuve,
    /// Ceux qui reviennent, et ce que cela finit par faire d'eux.
    Ennemi,
    /// Les questions qu'on pose après une mort, et les noms qu'on en tire.
    Enquete,
    /// Les cartes, les chemins qu'on perd et ceux qu'on trouve.
    Voyage,
    /// Les champs gagnés ou perdus, les bourgs, les murs, les ponts.
    Pays,
    /// Les armures : commandées, attendues, et ce qu'elles valent le jour venu.
    Forge,
    /// Les forçats, les éboulements, et ceux qui remontent.
    Mine,
    /// Les dés, les bras de fer, et ce qu'on y laisse.
    Jeu,
    /// Les voiles, ceux qu'elles emportent et ceux qui en reviennent.
    Mer,
    Guilde,
    Siege,
    Foire,
    Enfance,
    Friche,
    /// Les chevaux et les chiens, et ce qu'on leur doit.
    Animal,
    /// Loups et ours, et ceux qui les chassent.
    Betes,
    /// Les lieux perdus, et ce qu'on y trouve.
    Ruine,
    /// Les objets qui ont un nom.
    Relique,
    /// Ceux qui marchent ensemble.
    Compagnie,
    Hiver,
    /// L'arc, les cerfs, et ceux qui n'en reviennent pas.
    Chasse,
}

/// La place de quelqu'un dans un événement.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    /// Agit : doit être vivant.
    Acteur,
    /// Voit la scène : doit être vivant.
    Temoin,
    /// Subit.
    Victime,
    /// Est mentionné.
    Evoque,
}

/// Dans les textes, `{p:3}` désigne une personne, `{l:2}` un lieu, `{m:1}` une maison.
#[derive(Clone)]
pub struct Evenement {
    pub date: Date,
    pub genre: Genre,
    pub lieu: Lid,
    pub titre: String,
    pub texte: String,
    pub acteurs: Vec<(Role, Pid)>,
    pub maisons: BTreeSet<Mid>,
    pub causes: Vec<Eid>,
    pub poids: i32,
}

/// Une alliance entre deux maisons.
#[derive(Clone)]
pub struct Pacte {
    pub a: Mid,
    pub b: Mid,
    pub evt: Eid,
    pub rompu: bool,
}

/// Deux enfants promis l'un à l'autre par leurs maisons. `ma` a versé la dot à `mb`.
#[derive(Clone)]
pub struct Promesse {
    pub a: Pid,
    pub b: Pid,
    pub ma: Mid,
    pub mb: Mid,
    pub dot: i64,
    pub evt: Eid,
}

/// Ce qui se marchande de gré à gré.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Bien { Champ, Lame, Mule }

/// Pourquoi on fait la guerre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Enjeu {
    Trone,
    Terre(Lid),
}

/// Une guerre, ses deux camps et ses batailles.
#[derive(Clone)]
pub struct Guerre {
    pub nom: String,
    pub attaque: Vec<Mid>,
    pub defense: Vec<Mid>,
    pub enjeu: Enjeu,
    pub debut: Date,
    pub evt: Eid,
    /// Ce que valaient les deux camps le jour où l'on a marché.
    pub forces: (i32, i32),
    pub score: i32,
    pub batailles: Vec<Eid>,
    /// On ne trahit qu'une fois par guerre.
    pub traitres: Vec<Mid>,
    pub finie: bool,
}

/// Là où l'or peut se trouver. Voir [la page sur l'or](crate::wiki::or).
#[derive(Clone, Copy)]
pub enum Bourse {
    Lieu(Lid),
    Maison(Mid),
    Personne(Pid),
    /// Ce que quelqu'un a enterré. À sa mort, l'or y reste.
    Cache(Pid),
}

/// Ce qui suffit à refaire un monde à l'identique.
#[derive(Clone)]
pub struct Config {
    pub graine: u64,
    pub annees: i32,
    pub population: usize,
}

/// L'année où commence l'histoire.
pub const AN_DEBUT: i32 = 300;

/// Tout ce qui existe. Les règles sont dans [`sim`](crate::sim) et [`bulle`](crate::bulle).
#[derive(Clone)]
pub struct Monde {
    pub cfg: Config,
    pub alea: Alea,
    /// Hasard réservé aux tournures : changer un texte ne change pas l'histoire.
    pub verbe: Alea,
    pub dits: BTreeMap<&'static str, Vec<usize>>,
    pub nb_maisons: usize,
    /// Le dernier mois joué.
    pub date: Date,
    /// Combien de mois ont été joués depuis la création.
    pub joues: i32,
    pub personnes: Vec<Personne>,
    pub vivants: Vec<Pid>,
    /// Index des vivants par lieu et par maison, triés : ils évitent de relire tout le monde à chaque événement.
    pub par_lieu: Vec<Vec<Pid>>,
    pub par_maison: Vec<Vec<Pid>>,
    pub idx_rumeurs: BTreeMap<Sujet, Cid>,
    /// Combien de noms circulent pour le meurtre de chaque victime.
    pub suspects: BTreeMap<Pid, usize>,
    /// Enfants dont la naissance est mise en doute.
    pub contestes: BTreeSet<Pid>,
    pub familles: Vec<Famille>,
    pub maisons: Vec<Maison>,
    pub lieux: Vec<Lieu>,
    pub evts: Vec<Evenement>,
    pub rumeurs: Vec<Rumeur>,
    pub mysteres: Vec<Mystere>,
    pub enquetes: Vec<Enquete>,
    pub cartes: Vec<Carte>,
    pub pactes: Vec<Pacte>,
    /// Les fiançailles en cours, et elles seules.
    pub promesses: Vec<Promesse>,
    /// Les projets en cours, un par personne au plus.
    pub projets: Vec<Projet>,
    /// Ce que chacun s'est juré, un serment par personne au plus. Ceux des morts attendent là qu'on les reprenne.
    pub jures: Vec<Jure>,
    pub guerres: Vec<Guerre>,
    pub trone: Mid,
    pub audiences: Vec<Audience>,
    pub litiges: Vec<Litige>,
    pub droits: Vec<Droit>,
    /// Qui a marché ce mois-ci, et combien sont passés d'un village à l'autre dans l'année.
    pub trajets: Vec<Trajet>,
    pub passages: BTreeMap<(Lid, Lid), i32>,
    pub attentes: Vec<Attente>,
    /// Celui qui a pris la place d'un mort, le mort, et le jour où il a frappé à la porte.
    pub revenants: Vec<(Pid, Pid, Eid)>,
    /// Jusqu'où l'on a déjà cherché ce qui rassemble, et ce qui se reproche.
    pub evts_vus: usize,
    /// Le tournoi qu'on prépare, puis celui qu'on a gagné en dernier : quand, qui, où c'est écrit.
    pub tournoi: Option<Tournoi>,
    pub palmares: Option<(Date, Pid, Eid)>,
    /// Qui tient les sceaux du Haut-Siège, et depuis quand.
    pub senechal: Option<(Pid, Date)>,
    /// La personne que le joueur incarne : ses choix ne se tirent pas au sort.
    pub joueur: Option<Pid>,
    /// Ceux qui sont en route vers le joueur.
    pub visites: Vec<Visite>,
    /// Ceux qui suivent le joueur : la chronique ne décide pas à leur place.
    pub suite: Vec<Pid>,
    pub tetes: Vec<Tete>,
    pub captifs: Vec<Captif>,
    pub bandes: Vec<Bande>,
    pub compagnies: Vec<Compagnie>,
    pub fleaux: Vec<Fleau>,
    pub malades: Vec<Malade>,
    /// Ceux qui ont eu cette peste-là, et n'y reviendront pas.
    pub remis: BTreeMap<Pid, Eid>,
    /// Le premier événement dont on n'a pas encore regardé ce qu'il a changé chez les gens.
    pub a_eprouver: Eid,
    pub meutes: Vec<Meute>,
    /// Combien de meutes ce monde a connues : le numéro de la prochaine.
    pub meutes_vues: usize,
    pub ruines: Vec<Ruine>,
    pub trouvailles: Vec<Trouvaille>,
    pub perdus: Vec<Perdu>,
    pub reliques: Vec<Relique>,
    pub cottes: BTreeMap<Pid, Cotte>,
    /// L'ordre qui a battu ce meneur la dernière fois, et la bataille où c'était.
    pub revers: BTreeMap<Pid, (Tactique, Eid)>,
    pub facons: Vec<Facon>,
    pub animaux: Vec<Animal>,
    pub masques: Vec<Masque>,
    pub brulis: Vec<Brulis>,
    pub etincelles: Vec<Etincelle>,
    pub dettes: Vec<Dette>,
    pub asiles: Vec<Asile>,
    pub saints: Vec<Saint>,
    pub pelerins: Vec<Pelerin>,
    /// Les prêches qui courent, avec ceux qui les suivent.
    pub heresies: Vec<Heresie>,
    pub contrats: Vec<Contrat>,
    pub penuries: Vec<Penurie>,
    pub barrage: Option<Barrage>,
    /// Les événements dont les villages ont déjà tiré leur leçon.
    pub evts_juges: usize,
    /// Le premier événement que personne n'a encore été raconter ailleurs, ce qui court en ce moment, et ce que cela a fait faire.
    pub evts_annonces: usize,
    /// Le premier récit auquel on n'a pas encore cherché une précision vraie à ajouter.
    pub evts_precises: usize,
    /// Le premier événement dont on n'a pas encore cherché ce qu'il entraîne ailleurs (`sim/retombees.rs`).
    pub evts_retombes: usize,
    /// Les époques, de la plus ancienne à celle où l'on est.
    pub epoques: Vec<Epoque>,
    pub nouvelles: Vec<Nouvelle>,
    pub echos: Vec<Eid>,
    /// Ceux qui vont chanter de village en village, et tout ce qu'on a chanté.
    pub menestrels: Vec<Pid>,
    pub chansons: Vec<Chanson>,
    /// Qui a appris de qui, dans l'ordre où cela a commencé.
    pub ecoles: Vec<Ecole>,
    /// Les villages du fleuve, d'amont en aval.
    pub fleuve: Vec<Lid>,
    /// Ceux qui ont une barque.
    pub passeurs: Vec<Pid>,
    pub peages: Vec<Peage>,
    pub crues: Vec<Crue>,
    /// Ceux qui ont juré de retrouver quelqu'un, un par personne au plus.
    pub ennemis: Vec<Ennemi>,
    pub galeries: Vec<Galerie>,
    pub mordus: Vec<Mordu>,
    pub voiles: Vec<Voile>,
    pub guildes: Vec<Guilde>,
    pub sieges: Vec<Siege>,
    pub foire: Option<Foire>,
    pub fugues: Vec<Fugue>,
    pub friches: Vec<Friche>,
    pub appels: Vec<Appel>,
    /// Les villages où l'on a bâti un manoir après coup, et qui sont devenus le siège d'une maison.
    pub manoirs: Vec<Lid>,
    /// Les éclats de verre que chacun a sur lui.
    pub eclats: Vec<(Pid, i32)>,
    /// Qui a promis tout ce qu'il a, et à lequel de ses enfants.
    pub testaments: Vec<(Pid, Pid)>,
    /// Les mages et les tués à la guerre du mois, qu'il faut mettre quelque part.
    pub a_enterrer: Vec<(Pid, Eid)>,
    /// Ce qu'on a vendu quelque part, moins ce qu'on y a acheté, il y a peu.
    pub cours: BTreeMap<(Lid, Denree), i64>,
    /// Le dernier prix accepté dans chaque village, en centièmes de pièce.
    pub prix: BTreeMap<(Lid, Bien), i64>,
    /// Les villages nourris cette année.
    pub nourris: BTreeMap<Lid, Date>,
    pub or_initial: i64,
    /// Or sorti des mines : la seule source de monnaie nouvelle.
    pub or_frappe: i64,
    pub meteo: i32,
    pub evt_meteo: Option<Eid>,
    /// Maisons dont le chef vient de mourir, avec l'événement en cause.
    pub a_regler: Vec<(Mid, Eid)>,
}

impl Monde {
    pub fn vivant(&self, p: Pid) -> bool {
        self.personnes[p].mort.is_none()
    }
    pub fn joue(&self, p: Pid) -> bool {
        self.joueur == Some(p)
    }
    /// Le cheval ou le chien de p, s'il en a un.
    pub fn bete_de(&self, p: Pid, espece: Betail) -> Option<usize> { self.animaux.iter().rposition(|a| a.maitre == Some(p) && a.espece == espece && a.mort.is_none()) }
    pub fn age(&self, p: Pid) -> i32 {
        (self.personnes[p].mort.unwrap_or(self.date) - self.personnes[p].naissance).div_euclid(12)
    }
    pub fn adulte(&self, p: Pid) -> bool {
        self.age(p) >= 18
    }
    pub fn femme(&self, p: Pid) -> bool {
        self.personnes[p].sexe == Sexe::F
    }
    /// Accord : "né" + e.
    pub fn e(&self, p: Pid) -> &'static str {
        if self.femme(p) { "e" } else { "" }
    }
    pub fn il(&self, p: Pid) -> &'static str {
        if self.femme(p) { "elle" } else { "il" }
    }
    pub fn nom(&self, p: Pid) -> String {
        format!("{} {}", self.personnes[p].prenom, self.familles[self.personnes[p].famille].nom)
    }
    pub fn nom_maison(&self, m: Mid) -> &str {
        &self.familles[self.maisons[m].famille].nom
    }
    pub fn active(&self, m: Mid) -> bool {
        self.maisons[m].eteinte.is_none()
    }
    pub fn terres(&self, m: Mid) -> Vec<Lid> {
        (0..self.lieux.len()).filter(|&l| self.lieux[l].proprietaire == m).collect()
    }
    pub fn membres(&self, m: Mid) -> Vec<Pid> {
        self.par_maison[m].clone()
    }
    /// Celui qui décide : le régent s'il y en a un, sinon le chef.
    pub fn decideur(&self, m: Mid) -> Option<Pid> {
        self.maisons[m].regent.or(self.maisons[m].chef)
    }
    /// La maison à qui la personne doit obéissance.
    pub fn suzerain(&self, p: Pid) -> Mid {
        self.personnes[p].maison.unwrap_or(self.lieux[self.personnes[p].lieu].proprietaire)
    }
    /// Ce que p tire vraiment de ce qu'il sait : une main qui tremble gâche l'ouvrage fin.
    pub fn savoir(&self, p: Pid, s: Savoir) -> i32 {
        let fin = matches!(s, Savoir::Forge | Savoir::Soins | Savoir::Tir);
        (self.su(p, s) - if fin { self.tremblement(p) } else { 0 }).max(0)
    }
    /// Ce que p sait, de 0 à 100 : le métier donne une base, la pratique fait le reste. Cela ne se perd pas.
    pub fn su(&self, p: Pid, s: Savoir) -> i32 {
        let q = &self.personnes[p];
        let base = match (s, q.metier) { (Savoir::Forge, Metier::Artisan) | (Savoir::Soins, Metier::Pretre) => 50, (Savoir::Champs, Metier::Paysan) => 40, (Savoir::Discretion, _) => q.traits.ruse / 6, _ => 0 };
        (base + q.savoirs[s as usize] / 100).clamp(0, 100)
    }
    pub fn solde(&self, b: Bourse) -> i64 {
        match b {
            Bourse::Lieu(l) => self.lieux[l].or,
            Bourse::Maison(m) => self.maisons[m].or,
            Bourse::Personne(p) => self.personnes[p].or,
            Bourse::Cache(p) => self.personnes[p].cache,
        }
    }
    fn crediter(&mut self, b: Bourse, n: i64) {
        match b {
            Bourse::Lieu(l) => self.lieux[l].or += n,
            Bourse::Maison(m) => self.maisons[m].or += n,
            Bourse::Personne(p) => self.personnes[p].or += n,
            Bourse::Cache(p) => self.personnes[p].cache += n,
        }
    }
    /// Le trésor de départ, compté dans `or_initial`. Une fois le premier mois passé, plus personne ne reçoit rien d'en haut.
    pub(crate) fn doter(&mut self, a: Bourse, n: i64) {
        assert!(self.joues == 0 && n >= 0, "l'or ne naît plus que dans les mines");
        self.crediter(a, n);
        self.or_initial += n;
    }
    /// Ce qu'une mine remonte : la seule monnaie nouvelle.
    pub(crate) fn frapper(&mut self, l: Lid, n: i64) {
        assert!(self.lieux[l].mine && n >= 0, "on ne frappe l'or que dans une mine");
        self.crediter(Bourse::Lieu(l), n);
        self.or_frappe += n;
    }
    /// Tout l'or du jeu passe par ici : rien ne se crée, rien ne se perd.
    pub fn payer(&mut self, de: Bourse, a: Bourse, montant: i64) -> i64 {
        let n = montant.min(self.solde(de)).max(0);
        self.crediter(de, -n);
        self.crediter(a, n);
        n
    }
    pub fn or_total(&self) -> i64 {
        self.lieux.iter().map(|l| l.or).sum::<i64>()
            + self.maisons.iter().map(|m| m.or).sum::<i64>()
            + self.personnes.iter().map(|p| p.or + p.cache).sum::<i64>()
    }

    pub fn placer(&mut self, p: Pid, l: Lid) {
        let avant = std::mem::replace(&mut self.personnes[p].lieu, l);
        oter(&mut self.par_lieu[avant], p);
        mettre(&mut self.par_lieu[l], p);
        if avant != l { self.trajets.push(Trajet { qui: p, de: avant, a: l, retour: false }); }
    }
    pub fn affilier(&mut self, p: Pid, m: Option<Mid>) {
        if let Some(a) = std::mem::replace(&mut self.personnes[p].maison, m) { oter(&mut self.par_maison[a], p); }
        if let Some(m) = m { mettre(&mut self.par_maison[m], p); }
    }

    /// Toute la parenté vivante de p, sans relire le monde entier. Équivaut à filtrer sur `proche`.
    pub fn parente(&self, p: Pid) -> Vec<Pid> {
        let pa = self.parents(p);
        let ga: Vec<Pid> = pa.iter().flat_map(|&x| self.parents(x)).collect();
        let mut v = self.personnes[p].unions.clone();
        let enfants = |x: &Pid| self.personnes[*x].enfants.iter().copied();
        v.extend(&pa);
        v.extend(&ga);
        let fratrie: Vec<Pid> = pa.iter().flat_map(enfants).collect();
        let oncles: Vec<Pid> = ga.iter().flat_map(enfants).collect();
        let les_miens: Vec<Pid> = enfants(&p).collect();
        for groupe in [&fratrie, &oncles, &les_miens] {
            v.extend(groupe);
            v.extend(groupe.iter().flat_map(enfants));
        }
        v.retain(|&x| x != p && self.vivant(x));
        v.sort_unstable();
        v.dedup();
        v
    }
    pub fn nobles(&self) -> Vec<Pid> {
        let mut v: Vec<Pid> = self.par_maison.iter().flatten().copied().collect();
        v.sort_unstable();
        v
    }

    pub fn parents(&self, p: Pid) -> Vec<Pid> {
        let q = &self.personnes[p];
        q.pere.into_iter().chain(q.mere).collect()
    }
    /// 3 : enfant, parent ou conjoint. 2 : fratrie. 1 : cousinage proche ou grands-parents. 0 : rien.
    pub fn proche(&self, a: Pid, b: Pid) -> i32 {
        if a == b {
            return 0;
        }
        // Appelé des millions de fois : pas d'allocation ici.
        let deux = |x: Pid| [self.personnes[x].pere, self.personnes[x].mere];
        let quatre = |v: [Option<Pid>; 2]| {
            let f = |x: Option<Pid>| x.map_or([None, None], deux);
            let ([c, d], [e, f]) = (f(v[0]), f(v[1]));
            [c, d, e, f]
        };
        let commun = |u: &[Option<Pid>], v: &[Option<Pid>]| u.iter().any(|x| x.is_some() && v.contains(x));
        let (pa, pb) = (deux(a), deux(b));
        if self.personnes[a].unions.contains(&b) || pa.contains(&Some(b)) || pb.contains(&Some(a)) {
            return 3;
        }
        if commun(&pa, &pb) {
            return 2;
        }
        let (ga, gb) = (quatre(pa), quatre(pb));
        if ga.contains(&Some(b)) || gb.contains(&Some(a)) || commun(&ga, &gb) || commun(&ga, &pb) || commun(&gb, &pa) {
            return 1;
        }
        0
    }

    /// Poids d'un souvenir aujourd'hui. Il s'use, mais lentement : la moitié en quarante ans.
    pub fn poids_actuel(&self, s: &Souvenir) -> i32 {
        let ans = (self.date - s.date) / 12;
        s.poids * (80 - ans).max(10) / 80
    }

    /// Ce que ceux que `a` aime pensent de `b` : on pense à travers les siens, en bien comme en mal.
    fn par_les_siens(&self, a: Pid, b: Pid) -> i32 {
        let q = &self.personnes[a];
        let mut n = 0;
        for x in q.liens.iter().filter(|k| k.ami).map(|k| k.avec).chain(q.conjoint) {
            if x == b { continue; }
            let y = &self.personnes[x];
            if let Some(k) = y.liens.iter().find(|k| k.avec == b) { n += if k.ami { 24 } else { -30 }; }
            if y.conjoint == Some(b) { n += 20; }
            n += y.souvenirs.iter().filter(|s| s.cible == b).map(|s| self.poids_actuel(s)).sum::<i32>().clamp(-60, 60);
        }
        // Une bonne parole pèse moins qu'une mauvaise.
        (if n > 0 { n / 5 } else { n / 3 }).clamp(-25, 18)
    }

    /// Ce que `a` pense de `b`, de -200 à 200.
    pub fn opinion(&self, a: Pid, b: Pid) -> i32 {
        if a == b {
            return 100;
        }
        let (pa, pb) = (&self.personnes[a], &self.personnes[b]);
        let proche = self.proche(a, b);
        let mut o = match proche { 3 => 45, 2 => 25, 1 => 10, _ => 0 };
        // Les siens savent à quoi s'en tenir ; les autres écoutent ce qu'on dit.
        if let Some(k) = pa.liens.iter().find(|k| k.avec == b) { o += if k.ami { 40 } else { -22 }; }
        if proche < 3 { o += pb.renom.map_or(0, |r| r.regard(&pa.traits)); }
        o += self.par_les_siens(a, b);
        if pa.amour == Some(b) {
            o += 60;
        }
        o += (pb.traits.compassion - 50) / 5 + (pb.traits.honneur - 50) / 6;
        o -= (pa.traits.piete - pb.traits.piete).abs() / 10;
        if pb.don == Don::Connu {
            o -= pa.traits.piete / 4;
            o += 12 * self.coutume(pa.lieu, Usance::Magie);
        }
        if proche == 0 && pa.lieu == pb.lieu && self.etranger(b) { o += 9 * self.coutume(pa.lieu, Usance::Etranger); }
        for s in &pa.souvenirs {
            if s.cible == b {
                o += self.poids_actuel(s);
            } else if pb.maison.is_some() && self.personnes[s.cible].maison == pb.maison
                && pa.maison != pb.maison
            {
                // La faute d'un seul rejaillit sur tout son sang.
                o += self.poids_actuel(s) / 4;
            }
        }
        o.clamp(-200, 200)
    }

    pub fn pacte(&self, a: Mid, b: Mid) -> Option<Eid> {
        self.pactes.iter()
            .find(|p| !p.rompu && ((p.a == a && p.b == b) || (p.a == b && p.b == a)))
            .map(|p| p.evt)
    }
    pub fn en_guerre(&self, m: Mid) -> bool {
        self.guerres.iter().any(|g| !g.finie && (g.attaque.contains(&m) || g.defense.contains(&m)))
    }
}

pub fn oter(v: &mut Vec<Pid>, p: Pid) {
    if let Ok(i) = v.binary_search(&p) { v.remove(i); }
}
pub fn mettre(v: &mut Vec<Pid>, p: Pid) {
    if let Err(i) = v.binary_search(&p) { v.insert(i, p); }
}

/// "de Valdombre", "d'Orval".
pub fn de(nom: &str) -> String {
    match nom.chars().next() {
        // "d'Yvain", mais "de Yolande".
        Some(c) if "AEIOUYÉÈÊÂÎÔ".contains(c) && !nom.starts_with("Yo") => format!("d'{nom}"),
        _ => format!("de {nom}"),
    }
}

mod lois;
#[cfg(kani)]
mod preuves;
