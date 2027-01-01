//! Garder un monde sur le disque, et le rouvrir : pour l'explorer, ou pour qu'il continue comme s'il ne s'était jamais arrêté.
//!
//! Repères : `Garde` écrit et relit une valeur ; `garde!` le fait pour une structure, `garde_choix!` pour un choix. Un champ oublié ne compile pas. `Terre::garder()` et `Terre::rouvrir()` ; les vies finies restent dans leur registre, à côté. `Carnet` dit où est quoi dans un dossier de monde.

use super::ames::*;
use super::avant::Avant;
use super::bandes::{Horde, Troupe};
use super::bataille::{Bataille, Camp};
use super::carte::{Carte, Case, Sous};
use super::climat::Biome;
use super::etincelles::Tension;
use super::evts::{Eid, Evt, Genre};
use super::fiefs::{compter_les_regnes, Coutume, Fief, Figure, Maison, Surnom, Titre};
use super::foi::{Croyances, Culte, Legende};
use super::folie::{Creux, Dragon, Folie, Hantise, Immortel, Masque};
use super::guerre::{Armee, But, Captif, Guerre, Homme, Ordre};
use super::image::{ouvrir, serrer};
use super::lieux::{Lieu, Pourquoi};
use super::malheurs::{Filon, Malheurs, Menace, Quoi};
use super::melee::{Arme, Champ, Fort, Moment, Soldat};
use super::memoire::{Memoire, Pierre};
use super::pestes::Epidemie;
use super::peuples::Peuple;
use super::registre::{Fin, Registre};
use super::routes::{Voie, Voies};
use super::savoirs::Savoirs;
use super::siege::Siege;
use super::verre::Verre;
use super::villes::{Banque, Chantier};
use super::{annales::*, des::ensemble, Interdit, RYTHME_DEFAUT, Taille, Terre};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};

/// Ce qui s'écrit et se relit. Rend `None` si ce qu'on lit n'a pas de sens.
pub trait Garde: Sized {
    fn ecrire(&self, o: &mut Vec<u8>);
    fn lire(r: &mut &[u8]) -> Option<Self>;
}

pub fn petit(o: &mut Vec<u8>, mut x: u64) { while x >= 128 { o.push(x as u8 | 128); x >>= 7; } o.push(x as u8); }
pub fn grand(r: &mut &[u8]) -> Option<u64> {
    let (mut x, mut s) = (0u64, 0);
    loop {
        let (&b, reste) = r.split_first()?;
        *r = reste;
        x |= ((b & 127) as u64) << s;
        if b < 128 { return Some(x); }
        s += 7;
        if s > 63 { return None; }
    }
}
fn signe(x: i64) -> u64 { ((x << 1) ^ (x >> 63)) as u64 }
fn dessigne(x: u64) -> i64 { (x >> 1) as i64 ^ -((x & 1) as i64) }

macro_rules! garde_nombre { ($($t:ty),*) => { $(impl Garde for $t {
    fn ecrire(&self, o: &mut Vec<u8>) { petit(o, *self as u64); }
    fn lire(r: &mut &[u8]) -> Option<$t> { grand(r)?.try_into().ok() }
})* } }
macro_rules! garde_signe { ($($t:ty),*) => { $(impl Garde for $t {
    fn ecrire(&self, o: &mut Vec<u8>) { petit(o, signe(*self as i64)); }
    fn lire(r: &mut &[u8]) -> Option<$t> { dessigne(grand(r)?).try_into().ok() }
})* } }
garde_nombre!(u16, u32, u64, usize);
garde_signe!(i8, i16, i32, i64);
impl Garde for u8 {
    fn ecrire(&self, o: &mut Vec<u8>) { o.push(*self); }
    fn lire(r: &mut &[u8]) -> Option<u8> { let (&b, reste) = r.split_first()?; *r = reste; Some(b) }
}
impl Garde for bool {
    fn ecrire(&self, o: &mut Vec<u8>) { o.push(*self as u8); }
    fn lire(r: &mut &[u8]) -> Option<bool> { match u8::lire(r)? { 0 => Some(false), 1 => Some(true), _ => None } }
}
impl Garde for f32 {
    fn ecrire(&self, o: &mut Vec<u8>) { o.extend(self.to_le_bytes()); }
    fn lire(r: &mut &[u8]) -> Option<f32> { let (b, reste) = r.split_first_chunk::<4>()?; *r = reste; Some(f32::from_le_bytes(*b)) }
}
impl Garde for Etoile {
    fn ecrire(&self, o: &mut Vec<u8>) { o.extend(self.0.to_le_bytes()); }
    fn lire(r: &mut &[u8]) -> Option<Etoile> { let (b, reste) = r.split_first_chunk::<4>()?; *r = reste; Some(Etoile(u32::from_le_bytes(*b))) }
}
impl Garde for String {
    fn ecrire(&self, o: &mut Vec<u8>) { self.len().ecrire(o); o.extend(self.as_bytes()); }
    fn lire(r: &mut &[u8]) -> Option<String> { let n = usize::lire(r)?; if n > r.len() { return None; } let (s, reste) = r.split_at(n); *r = reste; String::from_utf8(s.to_vec()).ok() }
}
impl<T: Garde> Garde for Vec<T> {
    fn ecrire(&self, o: &mut Vec<u8>) { self.len().ecrire(o); for x in self { x.ecrire(o); } }
    // Une longueur folle ne réserve rien : on remplit à mesure, et la fin du fichier arrête tout.
    fn lire(r: &mut &[u8]) -> Option<Vec<T>> { let n = usize::lire(r)?; let mut v = Vec::with_capacity(n.min(1 << 16)); for _ in 0..n { v.push(T::lire(r)?); } Some(v) }
}
impl<T: Garde> Garde for Option<T> {
    fn ecrire(&self, o: &mut Vec<u8>) { match self { None => o.push(0), Some(x) => { o.push(1); x.ecrire(o); } } }
    fn lire(r: &mut &[u8]) -> Option<Option<T>> { if bool::lire(r)? { Some(Some(T::lire(r)?)) } else { Some(None) } }
}
impl<K: Garde + Ord, V: Garde> Garde for BTreeMap<K, V> {
    fn ecrire(&self, o: &mut Vec<u8>) { self.len().ecrire(o); for (k, v) in self { k.ecrire(o); v.ecrire(o); } }
    fn lire(r: &mut &[u8]) -> Option<BTreeMap<K, V>> { let n = usize::lire(r)?; let mut m = BTreeMap::new(); for _ in 0..n { m.insert(K::lire(r)?, V::lire(r)?); } Some(m) }
}
impl<T: Garde + Ord> Garde for BTreeSet<T> {
    fn ecrire(&self, o: &mut Vec<u8>) { self.len().ecrire(o); for x in self { x.ecrire(o); } }
    fn lire(r: &mut &[u8]) -> Option<BTreeSet<T>> { let n = usize::lire(r)?; let mut m = BTreeSet::new(); for _ in 0..n { m.insert(T::lire(r)?); } Some(m) }
}
impl<T: Garde, const N: usize> Garde for [T; N] {
    fn ecrire(&self, o: &mut Vec<u8>) { for x in self { x.ecrire(o); } }
    fn lire(r: &mut &[u8]) -> Option<[T; N]> { (0..N).map(|_| T::lire(r)).collect::<Option<Vec<T>>>()?.try_into().ok() }
}
macro_rules! garde_paire { ($($t:ident $i:tt),*) => { impl<$($t: Garde),*> Garde for ($($t,)*) {
    fn ecrire(&self, o: &mut Vec<u8>) { $(self.$i.ecrire(o);)* }
    fn lire(r: &mut &[u8]) -> Option<Self> { Some(($($t::lire(r)?,)*)) }
} } }
garde_paire!(A 0, B 1);
garde_paire!(A 0, B 1, C 2);
garde_paire!(A 0, B 1, C 2, D 3);

/// Une structure, champ par champ. Celui qu'on oublie fait échouer la compilation.
macro_rules! garde { ($($t:ident { $($c:ident)* })*) => { $(impl Garde for $t {
    fn ecrire(&self, o: &mut Vec<u8>) { $(self.$c.ecrire(o);)* }
    fn lire(r: &mut &[u8]) -> Option<$t> { Some($t { $($c: Garde::lire(r)?),* }) }
})* } }
/// Un choix, avec ce qu'il porte. L'ordre compte : on n'ajoute qu'à la fin.
macro_rules! garde_choix { ($($t:ident { $($v:ident $(($x:ident))?)* })*) => { $(impl Garde for $t {
    fn ecrire(&self, o: &mut Vec<u8>) { #[allow(dead_code)] #[repr(u8)] enum N { $($v),* } match self { $($t::$v $(($x))? => { o.push(N::$v as u8); $($x.ecrire(o);)? })* } }
    fn lire(r: &mut &[u8]) -> Option<$t> { #[allow(dead_code)] #[repr(u8)] enum N { $($v),* } let n = u8::lire(r)?; $(if n == N::$v as u8 { return Some($t::$v $(({ let $x = Garde::lire(r)?; $x }))?); })* None }
})* } }
/// Une liste fermée, par son rang.
macro_rules! garde_liste { ($($t:ident)*) => { $(impl Garde for $t {
    fn ecrire(&self, o: &mut Vec<u8>) { o.push(*self as u8); }
    fn lire(r: &mut &[u8]) -> Option<$t> { let n = u8::lire(r)? as usize; $t::LISTE.get(n).copied() }
})* } }

trait Liste: Sized + 'static { const LISTE: &'static [Self]; }
impl Liste for Metier { const LISTE: &'static [Metier] = &Metier::TOUS; }
impl Liste for Fin { const LISTE: &'static [Fin] = &Fin::TOUTES; }
impl Liste for Genre { const LISTE: &'static [Genre] = Genre::TOUS; }
garde_liste!(Metier Fin Genre);
/// Une taille : largeur et hauteur, en kilomètres. Ce n'est plus un nom parmi trois.
impl Garde for Taille {
    fn ecrire(&self, o: &mut Vec<u8>) { self.largeur().ecrire(o); self.hauteur().ecrire(o); }
    fn lire(r: &mut &[u8]) -> Option<Taille> { Some(Taille { l: u32::lire(r)?, h: u32::lire(r)? }) }
}

garde_choix! {
    Coutume { Aine Partage Frere Election }
    Titre { Chef Comte Duc Roi Empereur }
    Surnom { Conquerant Cruel Sage Boiteux Pieux Batisseur Jeune Vieux SansTerre Vengeur Noye Chanceux Maudit DeVerre Juste Rouge }
    Sous { Rien Or Fer Sel Houille Cuivre }
    Biome { Mer Glace Toundra Taiga Foret Prairie Steppe Desert Garrigue Marais Montagne }
    Arme { Fourche Lance Pique Epee Arc Arbalete Cheval Poudre }
    Moment { Choc ChefTue FauxBruit MessagerTue Reserve AileImmobile AileRompue ParDerriere Sort DernierCarre Deroute }
    Quoi { Volcan(x) Faille(x) Digue Lac Mine Feu }
    But { Terre(x) Hommage Trone(x) Vengeance Butin Foi Passage Gueux Abaisser }
    Ordre { Attendre Aller(x) Rentrer Rejoindre(x) Chercher(x) }
    Pourquoi { Terrain Neuf(x) Fondateur(x) Saint(x) Souvenir(x) }
}
garde! {
    Ame { id mere pere conjoint marque etoile ne prenom famille metier etat sang enfants foi rang }
    Case { z pente biome nourrit marche fleuve cote lac chaud pluie mine }
    Horde { evt fief chef partis pays envie }
    Troupe { or chef evt hommes ou libre du }
    Homme { ame lieu fief arme }
    Camp { tete chef genie moral rancune hommes tues fuyards noyes blesses pris liste }
    Champ { graine pente eau bois boue haine sans_issue }
    Fort { quoi minute camp qui par n lieu }
    Bataille { evt guerre lieu champ camps gagnant minutes forts heros coups }
    Tension { charge evt origine treve }
    Fief { siege lieux seigneur maison suzerain tete grain or loyal prestige impot fonde mort evt depuis titre gens propres villages las regence leve gueux jacquerie commune avant victoires sacs batis }
    Maison { nom souche fonde evt berceau eteinte }
    Figure { id prenom famille femme ne mort fin maison mere pere fief titre rang surnom evt }
    Culte { nom dogme fondateur parent ne evt saint elan lieux treve }
    Legende { qui lieu evt etape quand }
    Croyances { cultes legendes fin derniere_fin croisades }
    Hantise { evt bataille lieu veuves fin }
    Creux { evt hommes chef roi couronne tete lieu depuis retour rendu }
    Dragon { case evt faim vole raids mort }
    Masque { qui lieu de a tue }
    Immortel { femme vies faits prochain }
    Folie { hantises creux dragon verre immortel caches ville_des_mages oubli annees fini }
    Guerre { camps ennemi but evt derniere debut fin morts civils batailles score }
    Armee { guerre camp tete chef genie hommes partis ou route reste vivres moral mal fievreux ordre evt partie pilles prises ravage siege fievre suite errante troupe liste vue bannieres avant manquee }
    Siege { lieu depuis pas breche evt morts dehors jeune chasses garnison }
    Captif { ame fief chez evt depuis }
    Lieu { nom pourquoi case cases terre fonde mere mort ames grain assiette ravage peuple accent voisins plein evt famine faste brouille fief taux impot vente recu or biens port murs plaie siege soif pierre digue boeufs culte sait livres avant }
    Menace { quoi lieu quand force signe ecoute }
    Filon { evt lieu par_an fin }
    Epidemie { evt mortelle foyers vus morts }
    Malheurs { menaces failles volcans ciel gel secheresses epidemies derniere_peste feux gisements filons memoires ile cours eclipse }
    Pierre { lieu deuil noms trouvee }
    Memoire { pierres fosses armes }
    Peuple { nom style parent ne berceau evt accent modes coutume egaux }
    Voie { vers dixiemes eau }
    Voies { de marche loin niveau vieux }
    Savoirs { trouves villes peuples }
    Verre { evt cases bord mur garde villages fin sans_fin }
    Chantier { lieu quoi evt vise fait maitres arret fini }
    Banque { lieu evt prets morte }
    Interdit { genre date lieu qui }
    Cliche { date gens }
    Etat { date fief nom titre tete seigneur gens }
    Marche { evt quand ou hommes }
    Touche { evt date lieu morts }
    Entree { id arme }
    Appel { evt quand ou hommes entres sortis }
}

/// Les annales gardent leur ancienne forme dans le flot principal. Les appels et le cache des membres sont écrits à part depuis la forme 6.
impl Garde for Annales {
    fn ecrire(&self, o: &mut Vec<u8>) {
        self.noms.ecrire(o); self.terres.ecrire(o); self.pays.ecrire(o); self.cliches.ecrire(o); self.poudre.ecrire(o);
        self.marches.ecrire(o); self.pas.ecrire(o); self.touches.ecrire(o); self.verre.ecrire(o); self.sous.ecrire(o); self.par_terre.ecrire(o);
    }
    fn lire(r: &mut &[u8]) -> Option<Annales> {
        Some(Annales {
            noms: Garde::lire(r)?, terres: Garde::lire(r)?, pays: Garde::lire(r)?, cliches: Garde::lire(r)?, poudre: Garde::lire(r)?,
            marches: Garde::lire(r)?, pas: Garde::lire(r)?, touches: Garde::lire(r)?, verre: Garde::lire(r)?, sous: Garde::lire(r)?, par_terre: Garde::lire(r)?,
            ..Default::default()
        })
    }
}

/// Les soldats d'une bataille se suivent par numéro : l'écart suffit, et trois mille batailles tiennent sur une clé.
impl Garde for Soldat {
    fn ecrire(&self, o: &mut Vec<u8>) { self.id.ecrire(o); self.lieu.ecrire(o); self.fief.ecrire(o); o.extend([self.bras, self.coeur, self.age, self.arme as u8 | (self.sait as u8) << 4 | (self.mage as u8) << 5]); }
    fn lire(r: &mut &[u8]) -> Option<Soldat> {
        let (id, lieu, fief) = (u32::lire(r)?, u16::lire(r)?, u16::lire(r)?);
        let [bras, coeur, age, b] = <[u8; 4]>::lire(r)?;
        Some(Soldat { id, lieu, fief, bras, coeur, age, arme: Arme::lire(&mut &[b & 15][..])?, sait: b & 16 != 0, mage: b & 32 != 0 })
    }
}
/// Les événements, colonne par colonne : presque tous ont la date du précédent, et la moitié de leurs cases sont vides.
struct Colonnes(Vec<Evt>);
impl Garde for Colonnes {
    fn ecrire(&self, o: &mut Vec<u8>) {
        let v = &self.0;
        v.len().ecrire(o);
        let mut avant = 0;
        for e in v { (e.date - avant).ecrire(o); avant = e.date; }
        for e in v { o.push(e.genre as u8); }
        for e in v { o.push(e.poids); }
        // « Personne » et « nulle part » valent le plus grand nombre : un de plus, et c'est zéro.
        for e in v { e.lieu.wrapping_add(1).ecrire(o); e.autre.wrapping_add(1).ecrire(o); }
        for e in v { e.qui.ecrire(o); }
        for e in v { for t in e.trones { t.wrapping_add(1).ecrire(o); } }
        for e in v { e.n.ecrire(o); }
        // Une cause est souvent proche : on compte à rebours.
        for (i, e) in v.iter().enumerate() { for c in e.causes { (if c == u32::MAX { 0 } else { i as u32 - c + 1 }).ecrire(o); } }
    }
    fn lire(r: &mut &[u8]) -> Option<Colonnes> {
        let n = usize::lire(r)?;
        if n > r.len() { return None; }
        let mut v = vec![Evt::default(); n];
        let mut avant = 0;
        for e in &mut v { avant += i32::lire(r)?; e.date = avant; }
        for e in &mut v { e.genre = Genre::lire(r)?; }
        for e in &mut v { e.poids = u8::lire(r)?; }
        for e in &mut v { e.lieu = u16::lire(r)?.wrapping_sub(1); e.autre = u16::lire(r)?.wrapping_sub(1); }
        for e in &mut v { e.qui = Garde::lire(r)?; }
        for e in &mut v { for t in &mut e.trones { *t = u16::lire(r)?.wrapping_sub(1); } }
        for e in &mut v { e.n = Garde::lire(r)?; }
        for (i, e) in v.iter_mut().enumerate() { for c in &mut e.causes { let k = u32::lire(r)?; *c = if k == 0 { u32::MAX } else { (i as u32 + 1).checked_sub(k)? }; } }
        Some(Colonnes(v))
    }
}

/// Un grand paquet d'octets, serré par morceaux : chaque unité de calcul en prend un.
pub fn serrer_tout(v: &[u8]) -> Vec<u8> {
    let mut morceaux: Vec<&[u8]> = v.chunks(1 << 20).collect();
    let serres = ensemble(1 << 30, &mut morceaux, |_, m| serrer(m));
    let mut o = vec![];
    serres.len().ecrire(&mut o);
    for s in &serres { s.len().ecrire(&mut o); }
    for s in serres { o.extend(s); }
    o
}
pub fn ouvrir_tout(mut r: &[u8]) -> Option<Vec<u8>> {
    let n = usize::lire(&mut r)?;
    let mut longs = vec![];
    for _ in 0..n { longs.push(usize::lire(&mut r)?); }
    let mut morceaux = vec![];
    for l in longs { if l > r.len() { return None; } let (m, reste) = r.split_at(l); morceaux.push(m); r = reste; }
    let v = ensemble(1 << 30, &mut morceaux, |_, m| ouvrir(m));
    let mut o = Vec::with_capacity(n << 20);
    for m in v { o.extend(m?); }
    Some(o)
}

/// Ce que ce fichier sait lire. À augmenter dès qu'une structure change : un vieux monde se refuse poliment, il ne se lit pas de travers.
/// La forme 4 se rouvre encore : elle n'écrivait pas la terre d'avant, qu'on redresse alors à la lecture, des mêmes dés.
/// La forme 5 ne connaissait pas les appels des armées ; on la lit avec un journal vide, sans inventer les membres du passé.
const FORME: u32 = 8;
/// La forme 7 n'écrivait pas dans quel sens une maison en voulait à une autre : les deux s'en voulaient également.
/// On la lit en donnant à chaque rancune ses deux sens.
const FORME_RANCUNE_EGALE: u32 = 7;
/// La forme 6 écrivait déjà la terre d'avant et les appels, mais la taille d'un seul octet : son rang.
const FORME_TAILLE_COURTE: u32 = 6;
const FORME_AVANT: u32 = 5;
const FORME_SANS_AVANT: u32 = 4;
const ENTETE: &[u8; 16] = b"CHRONIQUE-TERRE\n";

/// Où est quoi, dans le dossier d'un monde.
pub struct Carnet(pub PathBuf);
impl Carnet {
    pub fn cache(&self) -> PathBuf { self.0.join(".monde") }
    pub fn etat(&self) -> PathBuf { self.cache().join("etat.chr") }
    pub fn vies(&self) -> PathBuf { self.cache().join("vies.chr") }
    pub fn est_un_monde(&self) -> bool { self.etat().is_file() }
    /// Rien d'autre ici que, peut-être, le début d'un monde coupé avant d'avoir été gardé : on peut recommencer dedans.
    pub fn est_libre(&self) -> bool {
        let vide = |d: &Path, permis: fn(std::fs::DirEntry) -> bool| {
            std::fs::read_dir(d).map_or_else(|e| e.kind() == ErrorKind::NotFound, |mut v| v.all(|x| x.is_ok_and(permis)))
        };
        vide(&self.0, |x| x.file_name() == ".monde" && x.file_type().is_ok_and(|t| t.is_dir()))
            && vide(&self.cache(), |x| x.file_type().is_ok_and(|t| t.is_file()) && match x.file_name().to_str() {
                Some("vies.chr" | "verrou") => x.metadata().is_ok_and(|m| m.len() == 0),
                Some("etat.neuf") => true,
                _ => false,
            })
    }

    /// Une seule création à la fois dans un dossier. Le système rend le verrou même après une coupure.
    pub(super) fn reserver(&self) -> Result<std::fs::File> {
        if !self.est_un_monde() && !self.est_libre() { return Err(Error::new(ErrorKind::AlreadyExists, "le dossier n'est pas vide")); }
        std::fs::create_dir_all(self.cache())?;
        let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(self.cache().join("verrou"))?;
        f.try_lock().map_err(|e| match e {
            std::fs::TryLockError::WouldBlock => Error::other("ce monde est déjà en cours de création"),
            std::fs::TryLockError::Error(e) => e,
        })?;
        Ok(f)
    }
}

fn mal(m: &str) -> Error { Error::new(ErrorKind::InvalidData, m.to_string()) }

impl Terre {
    /// Tout ce qu'il faut pour continuer. Les vies finies sont déjà dans leur registre.
    fn tasser(&self) -> Vec<u8> {
        let mut o = vec![];
        self.tasser_sans_l_avant_dans(&mut o, false);
        self.avant.ecrire(&mut o);
        // Depuis la forme 6, les identités qui marchent s'écrivent après la terre d'avant. Le cache, lui, se reconstruit.
        self.annales.appels.ecrire(&mut o);
        o
    }
    /// Ce que la forme 5 écrivait : tout le monde et la terre d'avant, sans les appels des armées.
    #[cfg(test)]
    fn tasser_forme_cinq(&self) -> Vec<u8> {
        let mut o = vec![];
        self.tasser_sans_l_avant_dans(&mut o, true);
        self.avant.ecrire(&mut o);
        o
    }
    /// Ce que la forme 6 écrivait : la taille d'un seul octet de rang, puis les appels.
    #[cfg(test)]
    fn tasser_forme_six(&self) -> Vec<u8> {
        let mut o = vec![];
        self.tasser_sans_l_avant_dans(&mut o, true);
        self.avant.ecrire(&mut o);
        self.annales.appels.ecrire(&mut o);
        o
    }
    /// Ce que la forme 4 écrivait : tout le monde, sauf la terre d'avant.
    #[cfg(test)]
    fn tasser_sans_l_avant(&self) -> Vec<u8> {
        let mut o = vec![];
        self.tasser_sans_l_avant_dans(&mut o, true);
        o
    }
    /// Les champs du monde, dans l'ordre. `taille_courte` : la taille d'alors, un seul octet de rang.
    fn tasser_sans_l_avant_dans(&self, o: &mut Vec<u8>, taille_courte: bool) {
        self.graine.ecrire(o);
        if taille_courte {
            let rang = Taille::TOUTES.iter().position(|t| *t == self.taille).unwrap_or(0);
            (rang as u8).ecrire(o);
        } else {
            self.taille.ecrire(o);
            self.rythme.ecrire(o);
        }
        macro_rules! dire { ($($c:ident)*) => { $(self.$c.ecrire(o);)* } }
        dire!(date lieux gens tenu peuples outils noms_pris cendres fiefs branches maisons figures vacances alliances voies cours or_frappe or_perdu or_du_dragon troupes hordes derniere_horde tensions haines);
        if taille_courte {
            // Un monde d'avant ne distinguait pas qui en voulait à qui : on écrit la rancune la plus forte, des deux côtés.
            let mut g: BTreeMap<(u16, u16), (i32, Eid)> = BTreeMap::new();
            for (&(a, b), &(x, e)) in &self.griefs { let k = (a.min(b), a.max(b)); let x = g.get(&k).map_or(x, |h| h.0.max(x)); g.insert(k, (x, e)); }
            g.ecrire(o);
        } else {
            self.griefs.ecrire(o);
        }
        dire!(affaires);
        dire!(guerres actives hostiles armees batailles prison attentes malheurs foi savoirs chantiers banques memoire folie annees interdits annales);
        self.bords.iter().map(|b| ((b.0, b.1), (b.2, b.3))).collect::<Vec<_>>().ecrire(o);
        self.carte.cases.ecrire(o);
        Colonnes(self.evts.clone()).ecrire(o);
        self.registre.ecrire(o);
    }
    fn detasser(mut r: &[u8], vies: Option<&Path>, forme: u32) -> Option<Terre> {
        let r = &mut r;
        macro_rules! lire { ($($c:ident)*) => { $(let $c = Garde::lire(r)?;)* } }
        lire!(graine);
        // Depuis la forme 7, la taille s'écrit en toutes lettres : largeur et hauteur. Avant, c'était le rang d'un nom.
        let taille = if forme >= FORME_RANCUNE_EGALE { Taille::lire(r)? } else { let n = u8::lire(r)? as usize; *Taille::TOUTES.get(n)? };
        // Le rythme s'écrit depuis la forme 7. Les mondes d'avant se rouvrent au rythme de toujours.
        let rythme = if forme >= FORME_RANCUNE_EGALE { f32::lire(r)? } else { RYTHME_DEFAUT };
        lire!(date lieux gens tenu peuples outils noms_pris cendres fiefs branches maisons figures vacances alliances voies cours or_frappe or_perdu or_du_dragon troupes hordes derniere_horde tensions haines griefs affaires);
        // Avant la forme 8, une rancune n'avait pas de sens : les deux maisons s'en voulaient autant l'une que l'autre.
        let griefs: BTreeMap<(u16, u16), (i32, Eid)> = if forme >= FORME { griefs } else {
            let mut v = BTreeMap::new();
            for (&(a, b), &(x, e)) in &griefs { v.insert((a, b), (x, e)); if a != b { v.insert((b, a), (x, e)); } }
            v
        };
        lire!(guerres actives hostiles armees batailles prison attentes malheurs foi savoirs chantiers banques memoire folie annees interdits annales);
        let bords = Vec::<((usize, usize), (usize, usize))>::lire(r)?.into_iter().map(|(a, b)| (a.0, a.1, b.0, b.1)).collect();
        // Le relief se refait depuis la graine ; les fleuves détournés et le verre, non.
        let mut carte = Carte::dresser(graine, taille);
        carte.cases = Garde::lire(r)?;
        let evts = Colonnes::lire(r)?.0;
        let registre = Registre::lire(r, vies)?;
        // La terre d'avant est écrite depuis la forme 5, les appels depuis la forme 6. Dans les anciennes formes, on ne les invente pas.
        let (avant, appels) = match forme {
            FORME | FORME_RANCUNE_EGALE | FORME_TAILLE_COURTE => { let a = Avant::lire(r)?; let v = Vec::<Appel>::lire(r)?; if !r.is_empty() { return None; } (a, v) }
            FORME_AVANT => { let a = Avant::lire(r)?; if !r.is_empty() { return None; } (a, vec![]) }
            FORME_SANS_AVANT => { if !r.is_empty() { return None; } (Avant::dresser(graine, &carte), vec![]) }
            _ => return None,
        };
        let mut annales: Annales = annales;
        annales.appels = appels;
        annales.reconstruire_membres();
        Some(Terre {
            graine, taille, rythme, carte, avant, date, lieux, gens, tenu, registre, peuples, outils, evts,
            noms_pris, cendres, fiefs, branches, maisons, regnes: compter_les_regnes(&figures), figures,
            vacances, alliances, voies, cours, or_frappe, or_perdu, or_du_dragon, troupes, hordes,
            derniere_horde, tensions, haines, griefs, bords, affaires, guerres, actives, hostiles,
            armees, batailles, prison, attentes, malheurs, foi, savoirs, chantiers, banques,
            memoire, folie, annees, interdits, annales,
        })
    }

    /// Écrit le monde tel qu'il est. On peut le faire en chemin : si tout s'arrête, on repart de là.
    pub fn garder(&mut self, c: &Carnet) -> Result<usize> {
        std::fs::create_dir_all(c.cache())?;
        self.registre.poser()?;
        let mut o = ENTETE.to_vec();
        FORME.ecrire(&mut o);
        o.extend(serrer_tout(&self.tasser()));
        // D'abord à côté, puis d'un coup : une coupure de courant laisse l'ancien.
        let neuf = c.etat().with_extension("neuf");
        std::fs::write(&neuf, &o)?;
        std::fs::rename(neuf, c.etat())?;
        Ok(o.len())
    }
    pub fn rouvrir(c: &Carnet) -> Result<Terre> {
        let v = std::fs::read(c.etat())?;
        let mut r = v.strip_prefix(ENTETE).ok_or_else(|| mal("ce n'est pas un monde de Chronique"))?;
        let forme = match u32::lire(&mut r) { Some(f) if f == FORME || f == FORME_RANCUNE_EGALE || f == FORME_TAILLE_COURTE || f == FORME_AVANT || f == FORME_SANS_AVANT => f, _ => return Err(mal("ce monde a été écrit par une autre version de Chronique : relance la même graine")) };
        let v = ouvrir_tout(r).ok_or_else(|| mal("ce monde est abîmé"))?;
        Terre::detasser(&v, Some(&c.vies()), forme).ok_or_else(|| mal("ce monde est abîmé"))
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Ce qui est arrivé, en un nombre.
    fn empreinte(w: &Terre) -> u64 {
        let mut o = vec![];
        Colonnes(w.evts.clone()).ecrire(&mut o);
        for l in &w.lieux { l.ecrire(&mut o); }
        o.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
    }

    #[test]
    fn un_monde_rouvert_continue_comme_s_il_ne_s_etait_jamais_arrete() {
        let c = Carnet(std::env::temp_dir().join(format!("chronique-garder-{}", std::process::id())));
        std::fs::create_dir_all(c.cache()).unwrap();
        // Assez longtemps pour des guerres, des sièges, une peste ou deux.
        let mut w = Terre::creer(11, Taille::Royaume, Some(&c.vies())).unwrap();
        for _ in 0..420 { w.passer_un_an(); }
        w.garder(&c).unwrap();
        let mut v = Terre::rouvrir(&c).unwrap();
        assert_eq!(empreinte(&w), empreinte(&v), "le même monde, juste après");
        assert_eq!(w.avant, v.avant, "la terre d'avant, juste après");
        assert_eq!(w.annales.appels, v.annales.appels, "les appels, juste après");
        assert_eq!(w.annales.membres, v.annales.membres, "le cache reconstruit, juste après");
        assert_eq!(w.registre.vie(1234), v.registre.vie(1234));
        let e = |w: &mut Terre| { for _ in 0..60 { w.passer_un_an(); } empreinte(w) };
        // Chacun son registre : l'original d'abord, en mémoire, puis l'autre depuis le fichier.
        let attendu = e(&mut w);
        assert_eq!(e(&mut v), attendu, "soixante ans plus tard");
        assert_eq!(w.annales.appels, v.annales.appels, "les mêmes appels après soixante ans");
        assert!(v.lois().is_empty(), "{:?}", v.lois());
        std::fs::remove_dir_all(&c.0).unwrap();
    }

    /// Un monde écrit à l'ancienne, en forme 4, se rouvre : la terre d'avant y est redressée à la lecture, et l'histoire continue pareil.
    #[test]
    fn un_monde_de_la_forme_4_s_ouvre_avec_sa_terre_d_avant() {
        let c = Carnet(std::env::temp_dir().join(format!("chronique-garder4-{}", std::process::id())));
        std::fs::create_dir_all(c.cache()).unwrap();
        let mut w = Terre::creer(11, Taille::Royaume, Some(&c.vies())).unwrap();
        for _ in 0..42 { w.passer_un_an(); }
        w.garder(&c).unwrap();
        // On réécrit le même monde comme le faisait la forme 4 : sans la terre d'avant, qui s'écrit à la fin.
        let mut o = ENTETE.to_vec();
        FORME_SANS_AVANT.ecrire(&mut o);
        o.extend(serrer_tout(&w.tasser_sans_l_avant()));
        std::fs::write(c.etat(), &o).unwrap();
        let mut v = Terre::rouvrir(&c).unwrap();
        assert_eq!(empreinte(&w), empreinte(&v), "le même monde, juste après");
        // La terre d'avant redressée est celle que les mêmes dés donnent sur la carte lue.
        assert_eq!(v.avant, Avant::dresser(v.graine, &v.carte));
        assert!(!v.avant.sites.is_empty());
        let e = |w: &mut Terre| { for _ in 0..30 { w.passer_un_an(); } empreinte(w) };
        let attendu = e(&mut w);
        assert_eq!(e(&mut v), attendu, "trente ans plus tard, comme si le fichier avait toujours été en forme 4");
        assert!(v.lois().is_empty(), "{:?}", v.lois());
        std::fs::remove_dir_all(&c.0).unwrap();
    }

    /// La forme 6, qui n'écrivait que le rang de la taille, se relit encore : c'est le même monde, et il continue pareil.
    #[test]
    fn un_monde_de_la_forme_6_s_ouvre_avec_sa_taille() {
        let mut w = Terre::creer(11, Taille::Continent, None).unwrap();
        for _ in 0..30 { w.passer_un_an(); }
        let o = w.tasser_forme_six();
        let mut v = Terre::detasser(&o, None, FORME_TAILLE_COURTE).unwrap();
        assert_eq!(v.taille, Taille::Continent, "la taille d'un octet de rang se relit");
        assert_eq!(empreinte(&w), empreinte(&v), "le même monde, juste après");
        assert_eq!(v.avant, w.avant);
        assert_eq!(v.annales.appels, w.annales.appels);
        let e = |w: &mut Terre| { for _ in 0..20 { w.passer_un_an(); } empreinte(w) };
        assert_eq!(e(&mut w), e(&mut v), "vingt ans plus tard");
    }

    /// Une taille sans nom, écrite LARGEURxHAUTEUR, se garde en toutes lettres et se rouvre telle quelle.
    #[test]
    fn une_taille_sans_nom_se_garde_et_se_rouvre() {
        let c = Carnet(std::env::temp_dir().join(format!("chronique-garder-libre-{}", std::process::id())));
        std::fs::create_dir_all(c.cache()).unwrap();
        let t = Taille::depuis_texte("512x384").unwrap();
        let mut w = Terre::creer(11, t, Some(&c.vies())).unwrap();
        for _ in 0..30 { w.passer_un_an(); }
        w.garder(&c).unwrap();
        let v = Terre::rouvrir(&c).unwrap();
        assert_eq!(v.taille, t, "la taille sans nom revient en entier");
        assert_eq!(v.taille.nom(), "512x384");
        assert_eq!(empreinte(&w), empreinte(&v), "le même monde, juste après");
        assert_eq!(v.avant, w.avant);
        std::fs::remove_dir_all(&c.0).unwrap();
    }

    /// Le rythme choisi à la naissance est gardé avec le monde : celui qui le rouvre retrouve son pas ; un monde d'avant retrouve le pas de toujours.
    #[test]
    fn le_rythme_choisi_se_garde_et_se_rouvre() {
        let c = Carnet(std::env::temp_dir().join(format!("chronique-garder-rythme-{}", std::process::id())));
        std::fs::create_dir_all(c.cache()).unwrap();
        let mut w = Terre::creer(11, Taille::Royaume, Some(&c.vies())).unwrap();
        w.rythme = 36.0;
        for _ in 0..30 { w.passer_un_an(); }
        w.garder(&c).unwrap();
        assert_eq!(Terre::rouvrir(&c).unwrap().rythme, 36.0, "le pas choisi revient");
        let o = w.tasser_forme_six();
        assert_eq!(Terre::detasser(&o, None, FORME_TAILLE_COURTE).unwrap().rythme, RYTHME_DEFAUT, "un monde d'avant se rouvre au pas de toujours");
        std::fs::remove_dir_all(&c.0).unwrap();
    }

    /// La forme 5 reste lisible : elle n'a pas d'appels, et on ne lui en invente pas.
    #[test]
    fn un_monde_de_la_forme_5_s_ouvre_sans_inventer_ses_appels() {
        let mut w = Terre::creer(11, Taille::Royaume, None).unwrap();
        for _ in 0..42 { w.passer_un_an(); }
        let o = w.tasser_forme_cinq();
        let v = Terre::detasser(&o, None, FORME_AVANT).unwrap();
        assert_eq!(empreinte(&w), empreinte(&v));
        assert_eq!(v.avant, w.avant);
        assert!(v.annales.appels.is_empty() && v.annales.membres.is_empty());
        let mut de_trop = o;
        de_trop.push(0);
        assert!(Terre::detasser(&de_trop, None, FORME_AVANT).is_none(), "un octet de trop après la forme 5");
    }

    /// Ce qui ne veut rien dire se refuse : une terre d'avant coupée, ou des octets de trop après elle.
    #[test]
    fn une_terre_d_avant_abimee_se_refuse() {
        let w = Terre::creer(3, Taille::Royaume, None).unwrap();
        let o = w.tasser();
        assert!(Terre::detasser(&o, None, FORME).is_some());
        assert!(Terre::detasser(&o[..o.len() - 1], None, FORME).is_none(), "un octet manquant à la fin");
        let mut de_trop = o.clone();
        de_trop.push(0);
        assert!(Terre::detasser(&de_trop, None, FORME).is_none(), "un octet de trop après la terre d'avant");
        // Le même monde en forme 4, sans le champ, se lit toujours ; des octets de trop se refusent aussi.
        let ancien = w.tasser_sans_l_avant();
        assert!(Terre::detasser(&ancien, None, FORME_SANS_AVANT).is_some());
        let mut ancien_de_trop = ancien;
        ancien_de_trop.push(0);
        assert!(Terre::detasser(&ancien_de_trop, None, FORME_SANS_AVANT).is_none(), "un octet de trop après la forme 4");
    }

    /// Dresser la terre d'avant ne déplace aucun dé de l'histoire : à graine égale, le monde suit le même cours.
    #[test]
    fn redresser_la_terre_d_avant_ne_change_rien_a_l_histoire() {
        let mut a = Terre::creer(11, Taille::Royaume, None).unwrap();
        let mut b = Terre::creer(11, Taille::Royaume, None).unwrap();
        assert_eq!(a.avant, b.avant);
        assert_eq!(a.avant, Avant::dresser(11, &Carte::dresser(11, Taille::Royaume)));
        for _ in 0..60 {
            a.passer_un_an();
            b.passer_un_an();
            // Redresser le monde d'avant entre deux ans ne change rien à ce qui suit.
            let _ = Avant::dresser(b.graine, &b.carte);
        }
        assert_eq!(empreinte(&a), empreinte(&b));
    }

    #[test]
    fn un_fichier_abime_se_refuse() {
        let o = serrer_tout(&[7u8; 3_000_000]);
        assert_eq!(ouvrir_tout(&o), Some(vec![7u8; 3_000_000]));
        assert!(ouvrir_tout(&o[..o.len() / 2]).is_none());
        assert!(Vec::<String>::lire(&mut &[255u8, 255, 255, 255, 255, 3][..]).is_none());
    }
}
