//! Le registre : chaque vie s'y inscrit à la naissance et s'y ferme à la mort. Personne n'en sort. Ce qui est assez vieux part sur le disque, bien serré.
//!
//! Repères : `naitre()`, `mourir()`, `vie()` ; un `Seau` tient 65 536 vies de suite, et se range quand le dernier de ses gens est mort. `tasser()` écrit colonne par colonne, par différences : deux enfants d'un même village se ressemblent. Le fichier ne fait que grandir ; ce qu'il faut pour le relire (où est chaque seau, et ceux qui sont encore ouverts) s'écrit avec le monde, dans `garder.rs`. Les numéros suivent l'année puis le lieu, ce qui permet de retrouver les enfants de quelqu'un.

use super::ames::{Aid, Ame, Date, Etoile, Metier, FEMME};
use super::des::ensemble;
use super::garder::{petit, Garde};
use super::image::{ouvrir, serrer};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const SEAU: usize = 1 << 16;

/// De quoi l'on meurt.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, PartialOrd, Ord)]
#[repr(u8)]
pub enum Fin { #[default] Vivant, Berceau, Maladie, Vieillesse, Couches, Faim, Froid, Guerre, Noye, Fuite, Siege, Sac, Peste, Feu, Eau, Terre, Cendre, Meurtre, Supplice, Accident, Chagrin, Soif, Danse, Souffle, Magie, Dragon, Route, Mine, Disparu }

impl Fin {
    pub const TOUTES: [Fin; 29] = [Fin::Vivant, Fin::Berceau, Fin::Maladie, Fin::Vieillesse, Fin::Couches, Fin::Faim, Fin::Froid, Fin::Guerre, Fin::Noye, Fin::Fuite, Fin::Siege, Fin::Sac, Fin::Peste, Fin::Feu, Fin::Eau, Fin::Terre, Fin::Cendre, Fin::Meurtre, Fin::Supplice, Fin::Accident, Fin::Chagrin, Fin::Soif, Fin::Danse, Fin::Souffle, Fin::Magie, Fin::Dragon, Fin::Route, Fin::Mine, Fin::Disparu];
    pub fn dire(self, femme: bool) -> &'static str {
        match (self, femme) {
            (Fin::Vivant, _) => "vit encore", (Fin::Berceau, _) => "n'a pas passé le berceau", (Fin::Maladie, _) => "emporté par une fièvre", (Fin::Vieillesse, _) => "mort de vieillesse",
            (Fin::Couches, _) => "morte en couches", (Fin::Faim, _) => "mort de faim", (Fin::Froid, _) => "mort de froid", (Fin::Guerre, _) => "tué à la bataille", (Fin::Noye, _) => "noyé",
            (Fin::Fuite, _) => "tué en fuyant", (Fin::Siege, _) => "mort pendant le siège", (Fin::Sac, _) => "tué dans le sac de la ville", (Fin::Peste, _) => "emporté par la peste", (Fin::Feu, _) => "mort dans l'incendie",
            (Fin::Eau, _) => "emporté par les eaux", (Fin::Terre, _) => "enseveli quand la terre a tremblé", (Fin::Cendre, _) => "mort sous la cendre", (Fin::Meurtre, _) => "assassiné", (Fin::Supplice, _) => "exécuté",
            (Fin::Accident, _) => "mort d'un accident", (Fin::Chagrin, _) => "mort de chagrin", (Fin::Soif, _) => "mort de soif", (Fin::Danse, _) => "mort d'avoir dansé", (Fin::Souffle, _) => "mort dans son sommeil, sans une blessure",
            (Fin::Magie, _) => "mort d'un sort", (Fin::Dragon, _) => "tué par le dragon", (Fin::Route, _) => "mort sur la route", (Fin::Mine, _) => "mort au fond de la mine", (Fin::Disparu, _) => "jamais revenu",
        }
    }
    /// Une mort que l'histoire a donnée, et non le temps.
    pub fn violente(self) -> bool { !matches!(self, Fin::Vivant | Fin::Berceau | Fin::Maladie | Fin::Vieillesse | Fin::Couches | Fin::Accident | Fin::Chagrin) }
}

/// Une vie, telle que le registre la garde : trente-six octets.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(C)]
pub struct Vie {
    pub mere: Aid,
    pub pere: Aid,
    pub conjoint: Aid,
    /// L'événement qui l'a tué, plus un. Zéro : aucun.
    pub evt: u32,
    pub etoile: Etoile,
    pub ne: u16,
    /// Le mois de sa mort. Zéro : encore en vie.
    pub mort: u16,
    pub lieu_ne: u16,
    pub lieu_mort: u16,
    pub prenom: u16,
    pub famille: u16,
    pub metier: Metier,
    pub etat: u8,
    pub enfants: u8,
    pub fin: Fin,
}

impl Vie {
    pub fn femme(&self) -> bool { self.etat & FEMME != 0 }
    pub fn vit(&self) -> bool { self.fin == Fin::Vivant }
    pub fn age(&self, d: Date) -> i32 { ((if self.vit() { d } else { self.mort as i32 }) - self.ne as i32).max(0) / 12 }
}

struct Seau { base: Aid, vivants: u32, vies: Vec<Vie> }

/// Où un seau rangé se trouve dans le fichier.
#[derive(Clone, Copy, Debug)]
struct Range { debut: u64, long: u32 }

pub struct Registre {
    ouverts: VecDeque<Seau>,
    ranges: Vec<Range>,
    fichier: Option<Mutex<File>>,
    /// Les derniers seaux qu'on a rouverts : quand on suit une famille, on y revient sans cesse.
    relus: Mutex<Vec<(usize, Arc<Vec<Vie>>)>>,
    chemin: Option<PathBuf>,
    fin: u64,
    pub morts: u64,
    /// Combien de gens sont morts de chaque façon.
    pub fins: [u64; 32],
    /// Sans fichier, les seaux pleins de morts s'oublient.
    pub oublies: u64,
}

impl Registre {
    /// `chemin` : le fichier où ranger les vies finies. Sans lui, on les oublie : c'est le mode des mesures.
    pub fn new(chemin: Option<&Path>) -> std::io::Result<Registre> {
        let fichier = match chemin { Some(p) => Some(Mutex::new(std::fs::OpenOptions::new().create(true).truncate(true).read(true).write(true).open(p)?)), None => None };
        Ok(Registre { ouverts: VecDeque::from([Seau { base: 0, vivants: 0, vies: vec![Vie::default()] }]), ranges: vec![], fichier, relus: Mutex::default(), chemin: chemin.map(Path::to_path_buf), fin: 0, morts: 0, fins: [0; 32], oublies: 0 })
    }
    /// Combien de gens ont vécu, plus un : le prochain numéro.
    pub fn suivant(&self) -> Aid { let s = self.ouverts.back().unwrap(); s.base + s.vies.len() as Aid }

    /// Inscrit quelqu'un et lui donne son numéro.
    pub fn naitre(&mut self, a: &mut Ame, lieu: usize) -> Aid {
        if self.ouverts.back().unwrap().vies.len() == SEAU { let base = self.suivant(); self.ouverts.push_back(Seau { base, vivants: 0, vies: Vec::with_capacity(SEAU) }); }
        let s = self.ouverts.back_mut().unwrap();
        a.id = s.base + s.vies.len() as Aid;
        s.vies.push(Vie { mere: a.mere, pere: a.pere, etoile: a.etoile, ne: a.ne, lieu_ne: lieu as u16, prenom: a.prenom, famille: a.famille, etat: a.etat, metier: a.metier, ..Vie::default() });
        s.vivants += 1;
        a.id
    }
    /// Ferme une vie. On ne meurt qu'une fois.
    pub fn mourir(&mut self, a: &Ame, d: Date, lieu: usize, fin: Fin, evt: Option<u32>) {
        let k = self.rang(a.id).expect("un seau ne se range que quand tous ses gens sont morts");
        let s = &mut self.ouverts[k];
        let v = &mut s.vies[(a.id - s.base) as usize];
        assert!(v.vit(), "{} est mort deux fois", a.id);
        (v.conjoint, v.mort, v.lieu_mort, v.metier, v.etat, v.enfants, v.fin, v.evt, v.famille) = (a.conjoint, d.max(1) as u16, lieu as u16, a.metier, a.etat, a.enfants, fin, evt.map_or(0, |e| e + 1), a.famille);
        s.vivants -= 1;
        self.morts += 1;
        self.fins[fin as usize] += 1;
    }
    fn rang(&self, p: Aid) -> Option<usize> { let b = self.ouverts.front()?.base; (p >= b).then(|| (p - b) as usize / SEAU).filter(|&k| k < self.ouverts.len()) }

    /// La vie de quelqu'un, tant que son seau est ouvert : tous les vivants, et la plupart de leurs parents.
    #[inline]
    pub fn proche(&self, p: Aid) -> Option<&Vie> { let s = &self.ouverts[self.rang(p)?]; s.vies.get((p - s.base) as usize).filter(|_| p > 0) }
    pub fn vit(&self, p: Aid) -> bool { self.proche(p).is_some_and(|v| v.vit()) }

    /// La vie de n'importe qui, même mort il y a mille ans. Plus lent : il faut parfois rouvrir le fichier.
    pub fn vie(&self, p: Aid) -> Option<Vie> {
        if p == 0 { return None; }
        if let Some(v) = self.proche(p) { return Some(*v); }
        let k = p as usize / SEAU;
        self.seau(k)?.get(p as usize % SEAU).copied()
    }
    /// Toutes les vies d'un seau, dans l'ordre. Le fichier ne reste pris que le temps d'y lire : on ouvre ensuite chacun le sien.
    pub fn seau(&self, k: usize) -> Option<Arc<Vec<Vie>>> {
        if let Some(b) = self.ouverts.front() { let k0 = b.base as usize / SEAU; if k >= k0 { return self.ouverts.get(k - k0).map(|s| Arc::new(s.vies.clone())); } }
        { let mut relus = self.relus.lock().ok()?; if let Some(i) = relus.iter().position(|r| r.0 == k) { let r = relus.remove(i); relus.push(r.clone()); return Some(r.1); } }
        let r = *self.ranges.get(k)?;
        let mut v = vec![0; r.long as usize];
        { let mut f = self.fichier.as_ref()?.lock().ok()?; f.seek(SeekFrom::Start(r.debut)).ok()?; f.read_exact(&mut v).ok()?; }
        let v = Arc::new(detasser(&ouvrir(&v)?)?);
        let mut relus = self.relus.lock().ok()?;
        if relus.len() > 60 { relus.remove(0); }
        relus.push((k, v.clone()));
        Some(v)
    }
    pub fn seaux(&self) -> usize { self.ranges.len() + self.ouverts.len() }

    /// Range les seaux dont tout le monde est mort. À appeler de temps en temps ; les unités de calcul se partagent le travail.
    pub fn ranger(&mut self) -> std::io::Result<()> {
        let n = self.ouverts.iter().take(self.ouverts.len() - 1).take_while(|s| s.vivants == 0 && s.vies.len() == SEAU).count();
        if n < 24 { return Ok(()); }
        self.ranger_les(n)
    }
    fn ranger_les(&mut self, n: usize) -> std::io::Result<()> {
        let mut pleins: Vec<Seau> = self.ouverts.drain(..n).collect();
        if self.fichier.is_none() { self.oublies += pleins.iter().map(|s| s.vies.len() as u64).sum::<u64>(); self.ranges.extend(pleins.iter().map(|_| Range { debut: 0, long: 0 })); return Ok(()); }
        let v = ensemble(1 << 30, &mut pleins, |_, s| serrer(&tasser(&s.vies)));
        let f = self.fichier.as_mut().unwrap().get_mut().unwrap();
        f.seek(SeekFrom::Start(self.fin))?;
        for p in v { f.write_all(&p)?; self.ranges.push(Range { debut: self.fin, long: p.len() as u32 }); self.fin += p.len() as u64; }
        Ok(())
    }
    /// Tout ce qui est rangé est bien sur le disque. À faire avant d'écrire le monde.
    pub fn poser(&mut self) -> std::io::Result<()> { if let Some(f) = self.fichier.as_mut() { f.get_mut().unwrap().sync_all()?; } Ok(()) }
    /// Combien d'octets on a écrits.
    pub fn ecrits(&self) -> u64 { self.fin }

    /// De quoi le retrouver : où est chaque seau, et les seaux encore ouverts, entiers.
    pub fn ecrire(&self, o: &mut Vec<u8>) {
        (self.morts, self.fin, self.oublies).ecrire(o);
        self.fins.ecrire(o);
        self.ranges.iter().map(|r| (r.debut, r.long)).collect::<Vec<_>>().ecrire(o);
        self.ouverts.len().ecrire(o);
        for s in &self.ouverts { (s.base, s.vivants).ecrire(o); let v = tasser(&s.vies); v.len().ecrire(o); o.extend(v); }
    }
    pub fn lire(r: &mut &[u8], chemin: Option<&Path>) -> Option<Registre> {
        let (morts, fin, oublies) = Garde::lire(r)?;
        let fins = Garde::lire(r)?;
        let ranges = Vec::<(u64, u32)>::lire(r)?.into_iter().map(|(debut, long)| Range { debut, long }).collect();
        let mut ouverts = VecDeque::new();
        for _ in 0..usize::lire(r)? {
            let ((base, vivants), n) = (Garde::lire(r)?, usize::lire(r)?);
            if n > r.len() { return None; }
            let (v, reste) = r.split_at(n);
            *r = reste;
            ouverts.push_back(Seau { base, vivants, vies: detasser(v)? });
        }
        if ouverts.is_empty() { return None; }
        // Un monde qu'on ne fait que lire peut être sur un disque où l'on n'écrit pas.
        let ouvrir = |p: &Path| std::fs::OpenOptions::new().read(true).write(true).open(p).or_else(|_| File::open(p)).ok();
        let fichier = match chemin { Some(p) => Some(Mutex::new(ouvrir(p)?)), None => None };
        Some(Registre { ouverts, ranges, fichier, relus: Mutex::default(), chemin: chemin.map(Path::to_path_buf), fin, morts, fins, oublies })
    }
    pub fn chemin(&self) -> Option<&Path> { self.chemin.as_deref() }
    /// Ce que le registre prend en mémoire en ce moment, en octets.
    pub fn poids(&self) -> usize { self.ouverts.len() * SEAU * std::mem::size_of::<Vie>() }
}

fn signe(x: i64) -> u64 { ((x << 1) ^ (x >> 63)) as u64 }

/// Colonne par colonne, chacun par différence avec le précédent : ce qui se répète ne coûte presque rien.
fn tasser(v: &[Vie]) -> Vec<u8> {
    let mut o = Vec::with_capacity(v.len() * 14);
    petit(&mut o, v.len() as u64);
    let mut colonne = |f: &dyn Fn(usize) -> i64| { let mut avant = 0; for i in 0..v.len() { let x = f(i); petit(&mut o, signe(x - avant)); avant = x; } };
    colonne(&|i| v[i].mere as i64);
    colonne(&|i| v[i].pere as i64 - v[i].mere as i64);
    colonne(&|i| v[i].ne as i64 / 12);
    colonne(&|i| v[i].lieu_ne as i64);
    let mut droit = |f: &dyn Fn(usize) -> i64| for i in 0..v.len() { petit(&mut o, signe(f(i))); };
    droit(&|i| v[i].ne as i64 % 12);
    // Zéro veut dire « personne » : les écarts sautent donc ce nombre.
    droit(&|i| if v[i].conjoint == 0 { 0 } else { let k = v[i].conjoint as i64 - v[i].mere as i64; k + (k >= 0) as i64 });
    droit(&|i| if v[i].mort == 0 { 0 } else { v[i].mort as i64 - v[i].ne as i64 + 1 });
    droit(&|i| if v[i].mort == 0 { 0 } else { v[i].lieu_mort as i64 - v[i].lieu_ne as i64 });
    droit(&|i| v[i].evt as i64);
    droit(&|i| v[i].prenom as i64);
    droit(&|i| v[i].famille as i64);
    for x in v { o.push(x.metier as u8); }
    for x in v { o.push(x.etat); }
    for x in v { o.push(x.enfants); }
    for x in v { o.push(x.fin as u8); }
    // Une étoile ne ressemble à aucune autre : elle s'écrit telle quelle.
    for x in v { o.extend(x.etoile.0.to_le_bytes()); }
    o
}

fn detasser(o: &[u8]) -> Option<Vec<Vie>> {
    let mut i = 0;
    let mut lire = || { let (mut x, mut s) = (0u64, 0); loop { let b = *o.get(i)?; i += 1; x |= ((b & 127) as u64) << s; if b < 128 { return Some(x); } s += 7; if s > 63 { return None; } } };
    let n = lire()? as usize;
    if n > SEAU { return None; }
    let des = |x: u64| (x >> 1) as i64 ^ -((x & 1) as i64);
    let mut v = vec![Vie::default(); n];
    let mut a = 0; for x in v.iter_mut() { a += des(lire()?); x.mere = a as u32; }
    let mut a = 0; for x in v.iter_mut() { a += des(lire()?); x.pere = (a + x.mere as i64) as u32; }
    let mut a = 0; for x in v.iter_mut() { a += des(lire()?); x.ne = (a * 12) as u16; }
    let mut a = 0; for x in v.iter_mut() { a += des(lire()?); x.lieu_ne = a as u16; }
    for x in v.iter_mut() { x.ne += des(lire()?) as u16; }
    for x in v.iter_mut() { let k = des(lire()?); x.conjoint = if k == 0 { 0 } else { (k - (k > 0) as i64 + x.mere as i64) as u32 }; }
    for x in v.iter_mut() { let k = des(lire()?); x.mort = if k == 0 { 0 } else { (k + x.ne as i64 - 1) as u16 }; }
    for x in v.iter_mut() { let k = des(lire()?); x.lieu_mort = if x.mort == 0 { 0 } else { (k + x.lieu_ne as i64) as u16 }; }
    for x in v.iter_mut() { x.evt = des(lire()?) as u32; }
    for x in v.iter_mut() { x.prenom = des(lire()?) as u16; }
    for x in v.iter_mut() { x.famille = des(lire()?) as u16; }
    let r = o.get(i..i + n * 8)?;
    for (k, x) in v.iter_mut().enumerate() { x.metier = *Metier::TOUS.get(r[k] as usize)?; x.etat = r[n + k]; x.enfants = r[2 * n + k]; x.fin = *Fin::TOUTES.get(r[3 * n + k] as usize)?; x.etoile = Etoile(u32::from_le_bytes(r[4 * (n + k)..][..4].try_into().ok()?)); }
    Some(v)
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::des::Cle;

    #[test]
    fn une_vie_rangee_se_relit_pareille() {
        assert_eq!(std::mem::size_of::<Vie>(), 36);
        let dossier = std::env::temp_dir().join(format!("chronique-registre-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let chemin = dossier.join("vies.bin");
        let mut r = Registre::new(Some(&chemin)).unwrap();
        let c = Cle::new(5, "registre", 0);
        let mut attendu = vec![Vie::default()];
        for k in 1..=(SEAU as u32 * 25 + 17) {
            let mut d = c.pour(k as u64);
            let mut a = Ame { mere: d.n(k), pere: d.n(k), etoile: Etoile(d.brut() as u32), ne: (k / 3000) as u16, prenom: d.n(2000) as u16, famille: d.n(60_000) as u16, etat: d.n(2) as u8, ..Ame::default() };
            assert_eq!(r.naitre(&mut a, k as usize % 900), k);
            // Celui-ci ne meurt jamais : son seau attendra la fin.
            if k as usize != SEAU * 24 + 5 { (a.conjoint, a.enfants) = (d.n(k), d.n(9) as u8); r.mourir(&a, 1000 + d.n(400) as i32, d.n(900) as usize, *d.choix(&Fin::TOUTES[1..]), d.sur(1, 9).then_some(k)); }
            attendu.push(*r.proche(k).unwrap());
        }
        r.ranger().unwrap();
        assert!(r.ouverts.len() < 4, "les seaux pleins de morts partent sur le disque");
        for k in [1u32, 77, 65_535, 65_536, 1_000_000, SEAU as u32 * 24 + 5, SEAU as u32 * 25 + 17] { assert_eq!(r.vie(k), Some(attendu[k as usize]), "vie {k}"); }
        r.poser().unwrap();
        let mut o = vec![];
        r.ecrire(&mut o);
        let r = Registre::lire(&mut &o[..], Some(&chemin)).unwrap();
        let tout: Vec<Vie> = (0..r.seaux()).flat_map(|k| r.seau(k).unwrap().to_vec()).collect();
        assert_eq!(tout, attendu);
        std::fs::remove_dir_all(dossier).unwrap();
    }
}
