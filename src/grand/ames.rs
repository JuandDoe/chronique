//! Une âme : quelqu'un. Trente-six octets suffisent pour naître quelque part, avoir une mère et un père, un métier, un conjoint, et mourir un jour. Des millions vivent en même temps.
//!
//! Repères : `Ame` ; `Metier` ; les drapeaux d'`etat` (`FEMME`, `VEUF`…) ; `risque()` dit la chance de mourir dans l'année, `ventre()` celle d'avoir un enfant. `caractere()` lit en chacun un trait que personne n'a écrit : il vient de son numéro.

use super::des::{brasser, nom};

/// Le numéro d'une âme, dans l'ordre des naissances. Zéro : personne.
pub type Aid = u32;

/// L'étoile sous laquelle on naît. Tous les dés de quelqu'un, son caractère et son talent viennent d'elle ; elle vient de sa mère, de son père et de l'année.
///
/// Le numéro, lui, ne dit que l'ordre des inscriptions : une naissance de plus décale toutes les suivantes. S'il décidait de quoi que ce soit, un enfant né à un bout du monde rebattrait les cartes à l'autre bout, sans aucune cause.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, PartialOrd, Ord)]
#[repr(transparent)]
pub struct Etoile(pub u32);
impl Etoile { pub fn naitre(mere: Etoile, pere: Etoile, quand: i32) -> Etoile { Etoile((brasser(brasser((mere.0 as u64) << 32 | pere.0 as u64) ^ quand as u32 as u64 ^ nom("étoile")) >> 20) as u32) } }
impl From<Etoile> for u64 { fn from(e: Etoile) -> u64 { e.0 as u64 } }

/// Des mois. Les premiers débarquent en l'an 1, et ils avaient déjà un âge : on compte d'un peu plus tôt.
pub type Date = i32;
pub const DEBARQUEMENT: Date = 1200;

/// L'année d'une date : l'an 1 est celui du débarquement.
pub fn an(d: Date) -> i32 { (d - DEBARQUEMENT).div_euclid(12) + 1 }
pub const MOIS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
pub fn en_toutes_lettres(d: Date) -> String { format!("{} {}", MOIS[d.rem_euclid(12) as usize], an(d)) }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, PartialOrd, Ord)]
#[repr(u8)]
pub enum Metier { #[default] Paysan, Berger, Pecheur, Artisan, Forgeron, Macon, Mineur, Marchand, Marin, Pretre, Scribe, Soldat, Noble, Mage, Mendiant, Captif }

impl Metier {
    pub const TOUS: [Metier; 16] = [Metier::Paysan, Metier::Berger, Metier::Pecheur, Metier::Artisan, Metier::Forgeron, Metier::Macon, Metier::Mineur, Metier::Marchand, Metier::Marin, Metier::Pretre, Metier::Scribe, Metier::Soldat, Metier::Noble, Metier::Mage, Metier::Mendiant, Metier::Captif];
    pub fn nom(self, femme: bool) -> &'static str {
        match (self, femme) {
            (Metier::Paysan, false) => "paysan", (Metier::Paysan, true) => "paysanne", (Metier::Berger, false) => "berger", (Metier::Berger, true) => "bergère",
            (Metier::Pecheur, false) => "pêcheur", (Metier::Pecheur, true) => "pêcheuse", (Metier::Artisan, false) => "artisan", (Metier::Artisan, true) => "artisane",
            (Metier::Forgeron, false) => "forgeron", (Metier::Forgeron, true) => "forgeronne", (Metier::Macon, false) => "maçon", (Metier::Macon, true) => "maçonne",
            (Metier::Mineur, false) => "mineur", (Metier::Mineur, true) => "mineuse", (Metier::Marchand, false) => "marchand", (Metier::Marchand, true) => "marchande",
            (Metier::Marin, false) => "marin", (Metier::Marin, true) => "marin", (Metier::Pretre, false) => "prêtre", (Metier::Pretre, true) => "prêtresse",
            (Metier::Scribe, false) => "scribe", (Metier::Scribe, true) => "scribe", (Metier::Soldat, false) => "soldat", (Metier::Soldat, true) => "soldate",
            (Metier::Noble, false) => "noble", (Metier::Noble, true) => "noble", (Metier::Mage, false) => "mage", (Metier::Mage, true) => "mage",
            (Metier::Mendiant, false) => "mendiant", (Metier::Mendiant, true) => "mendiante", (Metier::Captif, false) => "captif", (Metier::Captif, true) => "captive",
        }
    }
    /// Ceux qui tirent leur pain de la terre ou de l'eau.
    pub fn nourricier(self) -> bool { matches!(self, Metier::Paysan | Metier::Berger | Metier::Pecheur | Metier::Captif) }
}

pub const FEMME: u8 = 1;
/// A perdu quelqu'un avec qui il était marié.
pub const VEUF: u8 = 2;
/// Quelqu'un dont l'histoire se souvient : il a une page.
pub const CONNU: u8 = 4;
/// A eu la peste et n'en est pas mort.
pub const IMMUNE: u8 = 8;
/// Attend quelqu'un qui ne rentrera pas, et ne le sait pas.
pub const ATTEND: u8 = 16;
/// Revenu d'une guerre avec quelque chose en moins.
pub const ESTROPIE: u8 = 32;
/// Porte le don, éveillé.
pub const MAGE: u8 = 64;
/// Le temps ne passe plus sur lui.
pub const HORS_DU_TEMPS: u8 = 128;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(C)]
pub struct Ame {
    pub id: Aid,
    pub mere: Aid,
    pub pere: Aid,
    pub conjoint: Aid,
    /// L'événement qui l'a marqué.
    pub marque: u32,
    pub etoile: Etoile,
    pub ne: u16,
    pub prenom: u16,
    pub famille: u16,
    pub metier: Metier,
    pub etat: u8,
    /// Combien de fois on lui a transmis le don : zéro, une ou deux.
    pub sang: u8,
    pub enfants: u8,
    pub foi: u8,
    /// Son rang : zéro pour tout le monde, un pour les libres qui ont du bien, deux et plus pour les maisons.
    pub rang: u8,
}

impl Ame {
    pub fn femme(&self) -> bool { self.etat & FEMME != 0 }
    pub fn a(&self, quoi: u8) -> bool { self.etat & quoi != 0 }
    pub fn age(&self, d: Date) -> i32 { (d - self.ne as i32).max(0) / 12 }
    pub fn trait_(&self, quoi: Trait) -> i32 { caractere(self.etoile, quoi) }
    pub fn genie(&self) -> i32 { genie(self.etoile) }
}

/// Ce qu'on est, et que personne n'a décidé.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Trait { Courage, Ambition, Compassion, Ruse, Foi, Parole, Guerre, Folie }
impl Trait {
    const fn cle(self) -> u64 { match self { Trait::Courage => nom("courage"), Trait::Ambition => nom("ambition"), Trait::Compassion => nom("compassion"), Trait::Ruse => nom("ruse"), Trait::Foi => nom("foi"), Trait::Parole => nom("parole"), Trait::Guerre => nom("guerre"), Trait::Folie => nom("folie") } }
}

/// Un trait, entre 1 et 100, autour de 50. Il ne se range nulle part : il se lit dans l'étoile de chacun, toujours pareil.
#[inline]
pub fn caractere(e: Etoile, quoi: Trait) -> i32 {
    let k = brasser(e.0 as u64 ^ quoi.cle());
    (((k & 0xFFFF) * 101 >> 16) + ((k >> 16 & 0xFFFF) * 101 >> 16) + ((k >> 32 & 0xFFFF) * 101 >> 16)) as i32 / 3
}
/// Le talent de mener des hommes. Un sur un million en a plus de 990 : il peut naître roi ou berger.
#[inline]
pub fn genie(e: Etoile) -> i32 {
    let k = brasser(e.0 as u64 ^ nom("génie"));
    let u = (k >> 44) as i64; // vingt bits : un million de rangs
    // La plupart sont ordinaires ; le reste monte de plus en plus haut, et de plus en plus seul.
    let reste = ((1i64 << 20) - u).max(1);
    (1000 - (1000 * reste / (reste + (1i64 << 20) / 24)).clamp(1, 999)) as i32
}

/// Les chances de mourir dans l'année, sur cent mille, à chaque âge, quand on mange à sa faim.
const MORT: [u32; 101] = {
    let mut t = [0u32; 101];
    let mut a = 0;
    while a < 101 {
        t[a] = match a { 0 => 20_000, 1 => 7_200, 2 => 4_000, 3 => 2_500, 4 => 1_700, 5..=9 => 850, 10..=14 => 520, 15..=19 => 720, 20..=24 => 900, 25..=29 => 1_000, 30..=34 => 1_150, 35..=39 => 1_400, 40..=44 => 1_800, 45..=49 => 2_350, 50..=54 => 3_250, 55..=59 => 4_600, 60..=64 => 6_600, 65..=69 => 9_600, 70..=74 => 14_000, 75..=79 => 20_000, 80..=84 => 28_000, 85..=89 => 38_000, 90..=94 => 50_000, 95..=99 => 65_000, _ => 80_000 };
        a += 1;
    }
    t
};
/// La chance de mourir cette année, sur cent mille. `faim` : ce qu'on a dans l'assiette, sur cent.
#[inline]
pub fn risque(age: i32, dur: u32) -> u32 {
    let base = MORT[age.clamp(0, 100) as usize] as u64;
    // Les petits et les vieux paient les premiers.
    let dur = dur as u64;
    let k = if !(5..60).contains(&age) { dur + dur.saturating_sub(1000) / 2 } else { dur };
    ((base * k / 1000) as u32).min(97_000)
}
/// Ce que la faim fait au risque de mourir, sur mille.
pub fn durete(assiette: i32) -> u32 {
    const P: [(i32, u32); 9] = [(30, 17_000), (40, 11_500), (50, 7_200), (60, 4_400), (70, 2_800), (80, 1_850), (90, 1_360), (100, 1_100), (125, 920)];
    glisser(&P, assiette)
}
/// Une ligne brisée entre des points.
pub fn glisser(p: &[(i32, u32)], x: i32) -> u32 {
    if x <= p[0].0 { return p[0].1; }
    for w in p.windows(2) { if x <= w[1].0 { let (a, b) = (w[0], w[1]); return (a.1 as i64 + (b.1 as i64 - a.1 as i64) * (x - a.0) as i64 / (b.0 - a.0) as i64) as u32; } }
    p[p.len() - 1].1
}
/// La chance d'avoir un enfant dans l'année quand on est mariée, sur mille.
#[inline]
pub fn ventre(age: i32) -> u32 { match age { 18..=19 => 280, 20..=24 => 370, 25..=29 => 345, 30..=34 => 295, 35..=39 => 210, 40..=44 => 95, 45..=46 => 15, _ => 0 } }

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_ame_tient_en_trente_six_octets() { assert_eq!(std::mem::size_of::<Ame>(), 36); }

    #[test]
    fn le_genie_est_rare_et_le_caractere_ne_change_pas() {
        assert_eq!(caractere(Etoile(1234), Trait::Courage), caractere(Etoile(1234), Trait::Courage));
        let n = 2_000_000;
        let m = (1..=n).filter(|&p| genie(Etoile(p)) > 990).count();
        assert!((200..2_000).contains(&m), "{m} génies sur deux millions");
        let moyen: i64 = (1..=100_000).map(|p| caractere(Etoile(p), Trait::Foi) as i64).sum::<i64>() / 100_000;
        assert!((48..=51).contains(&moyen), "{moyen}");
    }

    #[test]
    fn on_vit_une_trentaine_d_annees_en_moyenne() {
        // De quoi se remplir quand la terre est vide : à table servie, plus de naissances que de morts.
        let (mut vivants, mut somme, mut filles) = (1.0f64, 0.0, 0.0);
        for a in 0..100 { somme += vivants; filles += vivants * ventre(a) as f64 / 1000.0 * 0.78 * 0.488; vivants *= 1.0 - risque(a, durete(115)) as f64 / 1e5; }
        assert!((31.0..42.0).contains(&somme), "{somme} ans");
        assert!((1.25..1.75).contains(&filles), "{filles} filles par femme");
    }
}
