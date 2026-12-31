//! Ce qui arrive, et pourquoi. Un événement garde des nombres et ses causes ; les phrases se font quand quelqu'un les lit, dans `dits.rs`.
//!
//! Repères : `Evt`, `Genre` ; `Terre::arrive()` inscrit un événement après avoir vérifié que ses causes le précèdent.

use super::ames::{Aid, Date};

/// Le numéro d'un événement.
pub type Eid = u32;
pub const RIEN: u32 = u32::MAX;
pub const NULLE_PART: u16 = u16::MAX;

macro_rules! genres {
    ($($(#[$d:meta])* $g:ident $p:literal),* $(,)?) => {
        /// Ce qui peut arriver. Le nombre dit ce que cela pèse d'ordinaire, de 0 à 100.
        #[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Default)]
        #[repr(u8)]
        pub enum Genre { #[default] $($(#[$d])* $g),* }
        impl Genre {
            pub const TOUS: &'static [Genre] = &[$(Genre::$g),*];
            pub fn poids(self) -> u8 { match self { $(Genre::$g => $p),* } }
        }
    };
}
genres! {
    /// Quelques centaines de gens posent le pied sur une terre où d'autres sont passés avant eux.
    Debarquement 100,
    /// Des familles partent faire un village ailleurs.
    Fondation 12,
    /// Plus personne n'y habite.
    Abandon 30,
    /// Des gens cessent de se dire du même pays.
    Peuple 55,
    /// Dans tout un pays, les greniers sont vides. `n` : combien en meurent, et ce qui restait dans l'assiette.
    Famine 45,
    /// Quelqu'un parle plus fort que les autres, et le village l'écoute.
    Chef 6,
    /// Un village plie devant un seigneur. `n` : les morts, et 1 s'il a fallu se battre.
    Soumission 3,
    /// Un seigneur jure à un autre.
    Hommage 14,
    /// Il ne jure plus.
    Rupture 26,
    Titre 18,
    /// On l'appelle roi.
    Couronne 62,
    Empire 88,
    /// Quelqu'un succède à quelqu'un. `n` : la terre, et l'âge de l'héritier.
    Heritage 8,
    Regence 22,
    Partage 14,
    /// Plus personne de cette maison. `n` : la maison, et les années qu'elle a duré.
    Extinction 26,
    Usurpation 24,
    /// Plus de tête : chaque vassal reprend sa parole. `n` : combien ils étaient, et les gens du royaume.
    Eclatement 50,
    Noces 10,
    /// Deux terres n'ont plus qu'un maître, parce que quelqu'un s'est marié.
    Union 34,
    /// Deux personnes que personne ne connaît, au bord de deux pays. L'une en meurt. `n` : pour quoi (`AFFAIRES`).
    Querelle 5,
    /// Les siens passent la limite, la nuit. `n` : les morts, et pour quoi.
    Represailles 14,
    /// Un roi le dit à voix haute. `n` : ce qu'il veut (`But::code`), et les gens des deux pays.
    Guerre 30,
    Ralliement 16,
    /// Le ban. `n` : les hommes, et les villages.
    Levee 8,
    /// Toutes les bannières au même endroit. `n` : les hommes, et combien de bannières.
    Rassemblement 20,
    /// Il est devenu trop grand, et ceux qui se détestaient s'assoient à la même table. `n` : combien ils sont, et leurs hommes.
    Ligue 46,
    /// Deux armées qui se sont manquées, et qui vont chacune chez l'autre. `n` : combien, et combien.
    Croisement 26,
    /// Des villages sur le passage. `n` : les morts, et les villages.
    Ravage 10,
    /// `n` : ceux qu'elle a tués, et ceux qui étaient là.
    Fievre 18,
    /// `n` : les noyés, et les bateaux.
    Tempete 26,
    /// `n` : les morts, et les hommes en ligne.
    Bataille 30,
    /// Celui qui menait est tombé ; le second l'a frappé. `n` : 1 s'il régnait, et la minute.
    ChefTue 30,
    Pris 34,
    /// Un mage a levé la main. `n` : combien.
    Sortilege 30,
    /// Quelqu'un que personne ne regardait. `n` : son talent, et ce qu'il faisait avant.
    Genie 40,
    /// `n` : les gens dans la ville, et ceux qui y sont morts.
    Siege 26,
    /// `n` : les jours, et ce qu'on y a laissé.
    SiegeLeve 14,
    /// Les vieux et les enfants, entre deux murs. `n` : combien, et 1 si on les a laissés passer.
    Bouches 30,
    /// Quelqu'un a ouvert une porte. `n` : les jours.
    Trahison 34,
    /// `n` : les morts, et 1 si l'on est passé.
    Assaut 16,
    /// La ville est tombée. `n` : ses gens, et les jours.
    Chute 30,
    /// Trois jours. `n` : les morts, et ceux qui y vivaient.
    Sac 50,
    /// `n` : combien on en a emmené.
    Deportation 30,
    /// Un village compte ceux qui ne rentrent pas. `n` : partis, revenus.
    Deuil 16,
    /// Une lettre qui s'était perdue. `n` : les mois de retard.
    Lettre 9,
    /// Un homme qu'on disait mort pousse la porte. `n` : les années.
    Revenant 13,
    /// `n` : ce qu'on y a pris (`But::code`, ou -1 si personne n'a rien pris), et tous les morts de la guerre.
    Paix 24,
    Execution 30,
    Rancon 12,
    /// Celui qui n'a pas hérité, et qui a des amis. `n` : combien, et leur part des forces.
    Pretendant 32,
    /// Une enceinte autour d'une ville. `n` : ce qu'elle vaut.
    Rempart 10,
    /// Quelqu'un a vu venir. `n` : quoi (`Quoi::code`), et 1 si on l'a écouté.
    Signe 5,
    /// `n` : les morts, et la force, sur cent.
    Eruption 60,
    Tremblement 40,
    /// `n` : les noyés, et les ports touchés.
    Vague 60,
    /// `n` : les morts, et la part de la ville, sur cent.
    Incendie 30,
    /// Il fallait quelqu'un à pendre.
    Coupable 14,
    /// `n` : les dixièmes de degré en moins.
    GrandHiver 44,
    /// Une armée passe la mer à pied. `n` : combien, et combien la glace en a pris.
    Glace 50,
    /// `n` : les années, et les villages.
    Secheresse 24,
    /// Le lac a baissé, et l'on voit un clocher. `n` : depuis combien d'années.
    VilleNoyee 36,
    /// Un maçon bâtit une digue. `n` : ce qu'elle vaut, et combien dorment derrière.
    Digue 9,
    DigueRompue 40,
    Crue 24,
    /// Le fleuve passe ailleurs. `n` : ceux qui l'ont perdu, ceux qui l'ont gagné.
    Fleuve 44,
    /// Le lac a soufflé dans la nuit. Celui qui reste.
    LacSouffle 50,
    MineBrule 32,
    /// Une rue s'enfonce. `n` : les morts, et depuis combien d'années cela brûle.
    Effondrement 14,
    Eclipse 22,
    /// Il avait dit cela sans y penser. `n` : son métier.
    Prophete 26,
    /// Une île sort de la mer. `n` : sa largeur, en pas.
    Ile 34,
    /// Elle est repartie. `n` : 1 si l'on se battait pour elle, et combien de mois elle a duré.
    IleCoule 38,
    /// `n` : l'or par an.
    Filon 14,
    /// `n` : combien d'années il a duré, et les gens qui vivaient de lui.
    FilonEpuise 18,
    /// `n` : par combien, en dixièmes, tout a renchéri.
    CriseOr 40,
    /// `n` : les morts, et deux fois les lieux touchés, plus un si elle est venue par mer.
    Peste 80,
    /// Un lieu où elle n'est pas passée.
    Epargnee 24,
    Salaires 30,
    /// Les bœufs. `n` : les villages, et les années.
    Boeufs 28,
    /// `n` : les villages.
    Sauterelles 26,
    /// Le procès des sauterelles. `n` : les jours qu'on leur a laissés.
    Proces 20,
    /// `n` : les morts, et deux fois les danseurs, plus un si l'on a payé des musiciens.
    Danse 34,
    /// Un peuple entier attelle ses chariots. `n` : combien ils sont, et combien se battent.
    Horde 80,
    /// Ils descendent de cheval. `n` : combien ils sont, et dans combien de villages.
    Installation 60,
    /// `n` : ceux qui restaient, et combien ils étaient partis.
    HordeBrisee 56,
    /// Ils ne rentrent pas : ils n'ont pas d'autre métier. `n` : combien.
    Compagnie 14,
    /// `n` : combien, et le prix.
    Embauche 10,
    /// On leur devait de l'argent. `n` : combien ils sont, et combien on leur doit.
    Mutinerie 24,
    /// Ils entrent dans une ville et leur chef s'assied. `n` : combien, et les gens de la ville.
    Condottiere 34,
    /// Les paysans. `n` : les villages, et les gens.
    Gueux 40,
    /// Il dort dans le lit du roi. `n` : ceux qui ont maintenant ce roi-là.
    RoiDesGueux 70,
    /// `n` : combien, et 1 si on leur avait promis la vie.
    Pendus 34,
    /// Ceux qui ont écouté se comptent. `n` : le culte, et ce qu'il dit (`DOGMES`).
    Culte 32,
    /// Un prince change de dieu. `n` : pour lequel, et les gens du pays.
    Conversion 24,
    /// Un mot. `n` : les lieux qui s'en vont, et le mot (`MOTS`).
    Schisme 56,
    /// `n` : combien partent, et combien arrivent.
    Croisade 60,
    VilleSainte 46,
    /// `n` : son âge, et ce qu'elle cherchait.
    Noyee 6,
    /// Ce qu'on raconte, trois générations après. `n` : les années.
    Source 9,
    Sainte 20,
    Deesse 36,
    /// `n` : les villages qui y croient, et l'année.
    FinAnnoncee 34,
    /// Le monde est toujours là. `n` : les villages où personne n'a semé.
    Avril 30,
    /// Quelqu'un a une idée. `n` : laquelle (`SAVOIRS`), et depuis combien d'années on l'avait oubliée.
    Savoir 26,
    /// Plus personne ne sait. `n` : quoi, et depuis combien d'années on savait.
    SavoirPerdu 36,
    /// `n` : les morts, et les gens de la ville.
    Emeute 20,
    /// La première pierre. `n` : ce qu'on bâtit (`OEUVRES`), et ce qu'il faudra.
    Chantier 16,
    /// `n` : ce que c'était, et les années.
    ChantierFini 30,
    /// `n` : les morts, et combien de maîtres s'étaient suivis.
    VouteTombee 30,
    /// Une ville s'achète. `n` : le prix, et ses gens.
    Charte 30,
    Maire 7,
    Banque 20,
    /// `n` : combien.
    Pret 9,
    /// `n` : ce qu'il devait, et les familles.
    Banqueroute 34,
    /// Une pierre dans une porcherie. `n` : les noms, et le rang de celui que quelqu'un porte encore.
    PierreTrouvee 26,
    /// `n` : combien de crânes, et depuis combien d'années.
    Os 34,
    /// Un pot. `n` : les pièces, et si cela lui a coûté la vie.
    Pot 12,
    /// Une arme nouvelle a tué quelqu'un qui savait se battre. `n` : laquelle, et combien ce jour-là.
    Arme 40,
    /// Un maire garde la clé.
    Prince 26,
    /// Des morts se battent encore. `n` : celles qui viennent les voir, et combien ils sont.
    Hantise 40,
    /// `n` : les années, et son âge.
    DerniereVeuve 34,
    /// Une armée entre dans le brouillard. `n` : combien.
    Creux 40,
    /// Elle en ressort. `n` : combien, et les années.
    Ressortis 50,
    /// Un homme et l'enfant de son enfant. `n` : leurs âges.
    PetiteFille 30,
    /// Un village entier vieillit de quarante ans. `n` : combien de gens, et ce qu'un seul y a gagné.
    AnneesVolees 44,
    Dragon 36,
    /// `n` : les morts, et l'or emporté.
    Raid 1,
    /// Quelqu'un a pris une coupe. `n` : ce qu'elle valait.
    Coupe 26,
    /// `n` : l'or, et les morts.
    DragonTue 60,
    Verre 60,
    /// `n` : les morts, et ceux qui vivaient là.
    PrisDansLeVerre 8,
    /// `n` : les kilomètres, et les pays.
    Mur 46,
    /// `n` : les villages pris, et les années qu'il a fallu.
    MurPasse 60,
    /// `n` : les années, et les villages.
    VerreArrete 50,
    /// `n` : les villages touchés, et les gens.
    Oubli 56,
    /// `n` : les mages, et les gens de la ville.
    VilleDesMages 40,
    /// `n` : les morts, dont ceux de la ville.
    DernierSort 60,
    RoiDeVerre 26,
    /// `n` : depuis combien d'années il était mort, et de quoi on l'accuse.
    ProcesDuMort 36,
    /// Un roi mort qu'on promène. `n` : les mois, et les kilomètres.
    Poisson 30,
    /// Personne ne l'a signée.
    FausseLettre 14,
    /// `n` : les années passées là, et l'âge qu'on lui donnait.
    Disparu 4,
    /// `n` : tous ceux qui ont vécu.
    FinDuMonde 100,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Evt {
    pub date: Date,
    pub genre: Genre,
    pub poids: u8,
    pub lieu: u16,
    pub autre: u16,
    pub qui: [Aid; 2],
    /// Les royaumes en cause.
    pub trones: [u16; 2],
    /// Ce qui se compte : des morts, des hommes, des années. Chaque genre dit quoi.
    pub n: [i32; 2],
    pub causes: [Eid; 3],
}

impl Default for Evt {
    fn default() -> Evt { Evt { date: 0, genre: Genre::Debarquement, poids: 0, lieu: NULLE_PART, autre: NULLE_PART, qui: [0; 2], trones: [NULLE_PART; 2], n: [0; 2], causes: [RIEN; 3] } }
}

impl Evt {
    pub fn new(genre: Genre) -> Evt { Evt { genre, poids: genre.poids(), ..Evt::default() } }
    pub fn a(mut self, lieu: usize) -> Evt { self.lieu = lieu as u16; self }
    pub fn vers(mut self, lieu: usize) -> Evt { self.autre = lieu as u16; self }
    pub fn qui(mut self, p: Aid) -> Evt { self.qui[(self.qui[0] != 0) as usize] = p; self }
    pub fn trone(mut self, f: usize) -> Evt { self.trones[(self.trones[0] != NULLE_PART) as usize] = f as u16; self }
    pub fn n(mut self, a: i32, b: i32) -> Evt { self.n = [a, b]; self }
    pub fn pese(mut self, p: i32) -> Evt { self.poids = p.clamp(0, 255) as u8; self }
    /// Une cause de plus. Au-delà de trois, on garde les premières dites.
    pub fn car(mut self, c: impl Into<Option<Eid>>) -> Evt {
        if let Some(c) = c.into() { if c != RIEN && !self.causes.contains(&c) { if let Some(k) = self.causes.iter().position(|&x| x == RIEN) { self.causes[k] = c; } } }
        self
    }
    pub fn pourquoi(&self) -> impl Iterator<Item = Eid> + '_ { self.causes.iter().copied().filter(|&c| c != RIEN) }
}
