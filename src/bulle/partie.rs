//! Sauvegarder une partie : ce que le joueur a demandé, et quand. Le reste se rejoue à l'identique.
//!
//! Le fichier ne fait que s'allonger. Chaque sauvegarde ajoute les ordres nouveaux, puis un repère :
//! le tic atteint et un résumé du monde, qui prouve à la reprise que l'histoire est bien la même.
//!
//! Repères : `regles_de()` dit quelle version sait rouvrir une partie ; `jeu/src/sauvegarde.rs` en garde une copie (`se_garder()`). Des règles qui changent augmentent `REGLES`.

use super::*;
use crate::observatoire::Observatoire;
use crate::vivant::{empreinte, meme_histoire, VERSION};
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{Read, Seek, SeekFrom, Write as _};
use std::path::{Path, PathBuf};

/// À augmenter quand une règle de la bulle change : les parties en cours ne se rejoueraient plus.
pub const REGLES: u32 = 47;
const ENTETE: &str = "chronique partie";
/// Combien de gens on suit dans le monde d'une partie.
const AMES: usize = 1000;
pub const EXTENSION: &str = "partie";

/// Où et quand commence une partie.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Depart { pub graine: u64, pub annees: i32, pub lieu: Lid,
    /// La vie qu'on reprend, plutôt que d'arriver en inconnu.
    pub qui: Option<Pid>,
    /// Personne : on regarde.
    pub temoin: bool }

impl Depart {
    /// Le mois où l'on arrive, compté depuis janvier.
    pub const MOIS: i32 = 3;
    /// Le pays à sa création, avant que rien n'arrive.
    fn naissance(graine: u64, population: usize) -> Monde { crate::sim::creer(Config { graine, annees: 200, population }) }
    pub fn monde(graine: u64, annees: i32) -> Monde { Self::monde_de(graine, annees, AMES) }
    pub(super) fn monde_de(graine: u64, annees: i32, population: usize) -> Monde {
        let mut w = Self::naissance(graine, population);
        // On arrive au printemps : les routes sont sèches, et les gens dehors.
        w.avancer(annees * 12 + Self::MOIS);
        w
    }
    fn bulle(&self) -> Result<Bulle, String> {
        let w = Depart::monde(self.graine, self.annees);
        if self.lieu >= w.lieux.len() { return Err("Cette partie commence dans un lieu qui n'existe pas.".into()); }
        if self.temoin { return Bulle::regarder(w, self.lieu).ok_or("Ce monde est trop jeune : personne n'y est encore mort, et l'on n'a rien à regarder.".into()); }
        if let Some(q) = self.qui { return if q < w.personnes.len() && w.vie_libre(q) { Ok(Bulle::dans_la_peau(w, q)) } else { Err("Cette partie commence dans la peau de quelqu'un qu'on ne peut pas être.".into()) }; }
        Ok(Bulle::new(w, self.lieu))
    }
}

/// Un fichier de partie ouvert, tenu à jour. Un seul jeu à la fois peut l'écrire.
pub struct Partie { pub chemin: PathBuf, pub depart: Depart, fichier: File, ordres: usize, tic: u64 }

impl Ordre {
    pub(crate) fn ecrire(self) -> String {
        match self {
            Ordre::Aller(x, y) => format!("aller {x} {y}"),
            Ordre::Parler(q) => format!("parler {q}"), Ordre::Detrousser(q) => format!("detrousser {q}"), Ordre::Attaquer(q) => format!("attaquer {q}"), Ordre::Traquer(b) => format!("traquer {b}"), Ordre::Panser(q) => format!("panser {q}"),
            Ordre::Fouiller(q) => format!("fouiller {q}"), Ordre::Engager(q) => format!("engager {q}"), Ordre::Mener(q) => format!("mener {q}"),
            Ordre::Entrer(b) => format!("entrer {b}"), Ordre::Ouvrir(b) => format!("ouvrir {b}"), Ordre::Choisir(n) => format!("choisir {n}"), Ordre::Travailler => "travailler".into(), Ordre::Batir => "batir".into(), Ordre::Monter => "monter".into(), Ordre::SeVetir => "vetir".into(), Ordre::Jurer => "jurer".into(),
            Ordre::Equiper(q) => format!("equiper {q}"), Ordre::Tenir(t) => format!("tenir {}", t as u8), Ordre::Crier(q) => q.map_or("crier".into(), |q| format!("crier {q}")),
            Ordre::Mettre(n, q) => format!("mettre {n} {q}"), Ordre::Jeter(n) => format!("jeter {n}"), Ordre::Troquer(d, a) => format!("troquer {} {}", d as u8, a as u8),
            Ordre::Confier(q, e) => e.map_or(format!("confier {q}"), |e| format!("confier {q} {}", e as u8)),
            Ordre::Garde(g) => format!("garde {}", g as u8), Ordre::Viser(m) => m.map_or("viser".into(), |m| format!("viser {}", m as u8)), Ordre::Appuyer => "appuyer".into(), Ordre::Esquiver => "esquiver".into(),
            Ordre::Bousculer(q) => format!("bousculer {q}"), Ordre::Porter(q) => format!("porter {q}"), Ordre::AuDos(d) => format!("audos {}", d as u8),
            Ordre::Invoquer(q) => q.map_or("invoquer".into(), |q| format!("invoquer {q}")),
            Ordre::Arreter => "arreter".into(), Ordre::Payer => "payer".into(), Ordre::Attendre => "attendre".into(), Ordre::Renaitre => "renaitre".into(), Ordre::Voir(l) => format!("voir {l}"), Ordre::Suivre(q) => format!("suivre {q}"), Ordre::Incarner(q) => format!("incarner {q}"),
        }
    }
    pub(crate) fn lire(m: &[&str]) -> Option<Ordre> {
        let pid = |t: &str| t.parse::<Pid>().ok();
        Some(match m {
            ["aller", x, y] => Ordre::Aller(x.parse().ok()?, y.parse().ok()?),
            ["parler", q] => Ordre::Parler(pid(q)?), ["detrousser", q] => Ordre::Detrousser(pid(q)?), ["attaquer", q] => Ordre::Attaquer(pid(q)?), ["traquer", b] => Ordre::Traquer(pid(b)?), ["panser", q] => Ordre::Panser(pid(q)?),
            ["fouiller", q] => Ordre::Fouiller(pid(q)?), ["engager", q] => Ordre::Engager(pid(q)?), ["mener", q] => Ordre::Mener(pid(q)?),
            ["entrer", b] => Ordre::Entrer(pid(b)?), ["ouvrir", b] => Ordre::Ouvrir(pid(b)?), ["choisir", n] => Ordre::Choisir(pid(n)?), ["travailler"] => Ordre::Travailler, ["batir"] => Ordre::Batir, ["monter"] => Ordre::Monter, ["vetir"] => Ordre::SeVetir, ["jurer"] => Ordre::Jurer,
            ["equiper", q] => Ordre::Equiper(pid(q)?), ["tenir", t] => Ordre::Tenir(*t == "1"), ["crier"] => Ordre::Crier(None), ["crier", q] => Ordre::Crier(Some(pid(q)?)),
            ["mettre", n, q] => Ordre::Mettre(pid(n)?, pid(q)?), ["jeter", n] => Ordre::Jeter(pid(n)?), ["troquer", d, a] => Ordre::Troquer(*Denree::TOUTES.get(pid(d)?)?, *a == "1"),
            ["confier", q] => Ordre::Confier(pid(q)?, None), ["confier", q, e] => Ordre::Confier(pid(q)?, Some(*Emploi::TOUS.get(pid(e)?)?)),
            ["garde", g] => Ordre::Garde(*g == "1"), ["viser"] => Ordre::Viser(None), ["viser", m] => Ordre::Viser(Some(*MEMBRES.get(pid(m)?)?)), ["appuyer"] => Ordre::Appuyer, ["esquiver"] => Ordre::Esquiver,
            ["bousculer", q] => Ordre::Bousculer(pid(q)?), ["porter", q] => Ordre::Porter(pid(q)?), ["audos", d] => Ordre::AuDos(*d == "1"),
            ["invoquer"] => Ordre::Invoquer(None), ["invoquer", q] => Ordre::Invoquer(Some(pid(q)?)),
            ["arreter"] => Ordre::Arreter, ["payer"] => Ordre::Payer, ["attendre"] => Ordre::Attendre, ["renaitre"] => Ordre::Renaitre, ["incarner", q] => Ordre::Incarner(pid(q)?), ["voir", l] => Ordre::Voir(l.parse().ok()?), ["suivre", q] => Ordre::Suivre(pid(q)?),
            _ => return None,
        })
    }
}

impl Bulle {
    /// Un résumé du monde et de la scène.
    pub fn empreinte(&self) -> u64 {
        let mut h = empreinte(&self.w);
        let mut mele = |n: u64| h = (h ^ n).wrapping_mul(0x100_0000_01b3).rotate_left(23);
        mele(self.tic);
        mele(self.lieu as u64);
        mele(self.route.map_or(0, |r| r.1 as u64 + 1));
        if let Some(h) = self.hors { mele(h.ou.0 as u64); mele(h.ou.1 as u64); }
        for b in &self.betes { mele(b.x as u64); mele(b.y as u64); }
        for c in &self.corps {
            for n in [c.qui as i64, c.x as i64, c.y as i64, c.sante.sang as i64, c.sante.sonne as i64] { mele(n as u64); }
            for m in MEMBRES { mele(c.sante.vie(m) as u64); }
        }
        h
    }
}

pub(crate) enum Ligne { Ordre(u64, Ordre), Repere(u64, u64) }

/// Lit l'en-tête, et vérifie que ce programme sait rejouer cette partie.
fn entete(t: &str) -> Result<(Depart, usize), String> {
    let mut l = t.split_inclusive('\n');
    let mut suite = |cle: &str| -> Result<(String, usize), String> {
        let x = l.next().filter(|x| x.ends_with('\n')).ok_or("Ce fichier est incomplet.")?;
        let v = x.trim_end().strip_prefix(cle).ok_or("Ce fichier n'est pas une partie de Chronique.")?;
        Ok((v.trim().to_string(), x.len()))
    };
    let mut n = suite(ENTETE)?.1;
    let mut champ = |cle: &str| -> Result<String, String> { let (v, k) = suite(cle)?; n += k; Ok(v) };
    let version = champ("version")?;
    if !version.split_once(' ').is_some_and(|(v, r)| meme_histoire(v) && r == REGLES.to_string()) { return Err(format!("Cette partie vient d'une autre version des règles ({version}, ici {}). Elle ne se rejouerait pas pareil. Le fichier n'a pas été touché.", self::version())); }
    let illisible = |_| "L'en-tête de cette partie est illisible.".to_string();
    let graine = champ("graine")?.parse().map_err(illisible)?;
    let annees: i32 = champ("annees")?.parse().map_err(illisible)?;
    let lieu = champ("lieu")?.parse().map_err(illisible)?;
    let qui = champ("qui")?;
    let temoin = qui == "temoin";
    let qui = match qui.as_str() { "inconnu" | "temoin" => None, q => Some(q.parse().map_err(illisible)?) };
    if !(0..=1000).contains(&annees) { return Err("L'en-tête de cette partie est illisible.".into()); }
    Ok((Depart { graine, annees, lieu, qui, temoin }, n))
}

fn version() -> String { format!("{} {REGLES}", VERSION) }

pub(crate) fn lire_ligne(t: &str) -> Option<Ligne> {
    let m: Vec<&str> = t.split_whitespace().collect();
    match m.as_slice() {
        ["ordre", t, reste @ ..] => Some(Ligne::Ordre(t.parse().ok()?, Ordre::lire(reste)?)),
        ["repere", t, h] => Some(Ligne::Repere(t.parse().ok()?, u64::from_str_radix(h, 16).ok()?)),
        _ => None,
    }
}

/// Relit une partie sans l'ouvrir ni la verrouiller. Rend la bulle, et la carte de toute son histoire, d'avant le joueur à aujourd'hui.
pub fn relire(chemin: &Path, avance: &mut dyn FnMut(u64)) -> Result<(Bulle, Observatoire), String> {
    let t = lire(chemin)?;
    let (depart, _) = entete(&t)?;
    let mut w = Depart::naissance(depart.graine, AMES);
    let mut o = Observatoire::new(&w);
    o.avancer(&mut w, depart.annees * 12 + Depart::MOIS);
    let mut date = w.date;
    let (_, b, _) = rejouer_en_regardant(&t, avance, &mut |w| if w.date != date { date = w.date; o.regarder(w); })?;
    o.regarder(&b.w);
    Ok((b, o))
}

/// Rejoue tout le texte. Rend la bulle, et ce qu'il faut garder du fichier : une dernière ligne coupée ne compte pas.
fn rejouer(t: &str, avance: &mut dyn FnMut(u64)) -> Result<(Depart, Bulle, usize), String> { rejouer_en_regardant(t, avance, &mut |_| ()) }
fn rejouer_en_regardant(t: &str, avance: &mut dyn FnMut(u64), voir: &mut dyn FnMut(&Monde)) -> Result<(Depart, Bulle, usize), String> {
    let (depart, n) = entete(t)?;
    let fin = t.rfind('\n').map_or(0, |i| i + 1);
    let mut lignes = vec![];
    for (i, l) in t[n..fin].lines().enumerate() { lignes.push(lire_ligne(l).ok_or(format!("La ligne {} de cette partie est abîmée.", i + 7))?); }
    let mut b = depart.bulle()?;
    let depuis = b.tic;
    for l in lignes {
        let (Ligne::Ordre(tic, _) | Ligne::Repere(tic, _)) = l;
        while b.tic < tic { b.tic(); voir(&b.w); if b.tic.is_multiple_of(JOUR) { avance((b.tic - depuis) / JOUR); } }
        let juste = b.tic == tic && match l { Ligne::Ordre(_, o) => { b.ordonner(o); voir(&b.w); true } Ligne::Repere(_, h) => b.empreinte() == h };
        if !juste { return Err("Cette partie ne se rejoue pas à l'identique : les règles ont changé, ou le fichier a été modifié. Il n'a pas été touché.".into()); }
    }
    Ok((depart, b, fin))
}

fn lire(chemin: &Path) -> Result<String, String> { fs::read_to_string(chemin).map_err(|e| format!("Impossible de lire {} : {e}", chemin.display())) }
pub(crate) fn souci(chemin: &Path, e: std::io::Error) -> String { format!("Impossible d'écrire {} : {e}", chemin.display()) }

pub(crate) fn verrouiller(f: &File, chemin: &Path) -> Result<(), String> {
    match f.try_lock() {
        Ok(()) => Ok(()),
        Err(TryLockError::WouldBlock) => Err(format!("{} est déjà ouverte dans un autre jeu.", chemin.display())),
        Err(TryLockError::Error(e)) => Err(souci(chemin, e)),
    }
}

/// Écrit les ordres nouveaux puis un repère à la fin du fichier. En cas d'échec, ne laisse rien derrière nous.
/// C'est le journal des parties et des sessions : les mêmes lignes `ordre` et `repere`.
pub(crate) fn ecrire_journal(fichier: &mut File, chemin: &Path, ordres: &[(u64, Ordre)], tic: u64, empreinte: u64) -> Result<(), String> {
    let mut t = String::new();
    for (tic, o) in ordres { let _ = writeln!(t, "ordre {tic} {}", o.ecrire()); }
    let _ = writeln!(t, "repere {tic} {:016x}", empreinte);
    let avant = fichier.seek(SeekFrom::End(0)).map_err(|e| souci(chemin, e))?;
    if let Err(e) = fichier.write_all(t.as_bytes()).and_then(|()| fichier.sync_data()) {
        // Disque plein, par exemple : on ne laisse pas une moitié de sauvegarde derrière nous.
        let _ = fichier.set_len(avant);
        return Err(souci(chemin, e));
    }
    Ok(())
}

impl Partie {
    /// Commence une partie, dans un fichier neuf. N'écrase jamais rien.
    pub fn commencer(dossier: &Path, depart: Depart) -> Result<(Partie, Bulle), String> {
        let b = depart.bulle()?;
        let nom = depart.qui.map_or(b.w.lieux[depart.lieu].nom.clone(), |q| b.w.nom(q)).to_lowercase().replace([' ', '\''], "-") + &format!("-{}", depart.graine);
        let (chemin, mut fichier) = creer(dossier, &nom, EXTENSION)?;
        verrouiller(&fichier, &chemin)?;
        let qui = if depart.temoin { "temoin".into() } else { depart.qui.map_or("inconnu".into(), |q| q.to_string()) };
        let t = format!("{ENTETE}\nversion {}\ngraine {}\nannees {}\nlieu {}\nqui {qui}\n", version(), depart.graine, depart.annees, depart.lieu);
        fichier.write_all(t.as_bytes()).and_then(|()| fichier.sync_all()).map_err(|e| souci(&chemin, e))?;
        let tic = b.tic;
        Ok((Partie { chemin, depart, fichier, ordres: 0, tic }, b))
    }

    /// Reprend là où l'on s'était arrêté. `avance` reçoit le nombre de journées rejouées.
    pub fn reprendre(chemin: &Path, avance: &mut dyn FnMut(u64)) -> Result<(Partie, Bulle), String> {
        let mut fichier = OpenOptions::new().read(true).write(true).open(chemin).map_err(|e| format!("Impossible d'ouvrir {} : {e}", chemin.display()))?;
        verrouiller(&fichier, chemin)?;
        let mut t = String::new();
        fichier.read_to_string(&mut t).map_err(|e| format!("Impossible de lire {} : {e}", chemin.display()))?;
        let (depart, b, fin) = rejouer(&t, avance)?;
        // Une coupure a pu laisser une ligne à moitié écrite : on reprend juste avant.
        fichier.set_len(fin as u64).and_then(|()| fichier.seek(SeekFrom::End(0))).map_err(|e| souci(chemin, e))?;
        let (ordres, tic) = (b.ordres.len(), b.tic);
        Ok((Partie { chemin: chemin.into(), depart, fichier, ordres, tic }, b))
    }

    /// Ajoute ce qui s'est passé depuis la dernière fois. Rend faux s'il n'y avait rien de neuf.
    pub fn sauver(&mut self, b: &Bulle) -> Result<bool, String> {
        if !self.en_retard(b) { return Ok(false); }
        ecrire_journal(&mut self.fichier, &self.chemin, &b.ordres[self.ordres..], b.tic, b.empreinte())?;
        (self.ordres, self.tic) = (b.ordres.len(), b.tic);
        Ok(true)
    }
    pub fn en_retard(&self, b: &Bulle) -> bool { self.ordres < b.ordres.len() || self.tic < b.tic }
}

/// Un fichier neuf dans ce dossier, numéroté si le nom est pris.
pub(crate) fn creer(dossier: &Path, nom: &str, extension: &str) -> Result<(PathBuf, File), String> {
    fs::create_dir_all(dossier).map_err(|e| souci(dossier, e))?;
    for i in 1.. {
        let chemin = dossier.join(if i == 1 { format!("{nom}.{extension}") } else { format!("{nom}-{i}.{extension}") });
        match OpenOptions::new().read(true).write(true).create_new(true).open(&chemin) {
            Ok(f) => return Ok((chemin, f)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(souci(&chemin, e)),
        }
    }
    unreachable!()
}

/// Les parties du dossier que ce programme sait reprendre, la dernière jouée d'abord.
pub fn parties(dossier: &Path) -> Vec<(PathBuf, Depart)> {
    let Ok(d) = fs::read_dir(dossier) else { return vec![] };
    let mut v: Vec<_> = d.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|f| { let (depart, _) = entete(&fs::read_to_string(&f).ok()?).ok()?; Some((fs::metadata(&f).ok()?.modified().ok()?, f, depart)) }).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    v.into_iter().map(|(_, f, d)| (f, d)).collect()
}

/// Les règles d'une partie, telles que `0.19-23` : deux versions qui ont les mêmes se reprennent l'une l'autre.
pub fn regles_de(chemin: &Path) -> Option<String> {
    let mut l = String::new();
    let mut f = std::io::BufReader::new(File::open(chemin).ok()?).take(400);
    std::io::BufRead::read_line(&mut f, &mut l).ok().filter(|_| l.starts_with(ENTETE))?;
    l.clear();
    std::io::BufRead::read_line(&mut f, &mut l).ok()?;
    cle(l.trim().strip_prefix("version ")?)
}
/// Celles de ce programme.
pub fn nos_regles() -> String { cle(&version()).unwrap_or_default() }
fn cle(version: &str) -> Option<String> {
    let (v, r) = version.split_once(' ')?;
    let (v, _) = v.rsplit_once('.')?;
    // Ce qu'on lit dans un fichier finit dans un nom de fichier : rien que des chiffres.
    let sain = |t: &str| !t.is_empty() && t.bytes().all(|c| c.is_ascii_digit() || c == b'.');
    (sain(v) && sain(r)).then(|| format!("{v}-{r}"))
}

/// Les parties du dossier faites sous d'autres règles, la dernière jouée d'abord, et ces règles.
pub fn anciennes(dossier: &Path) -> Vec<(PathBuf, String)> {
    let Ok(d) = fs::read_dir(dossier) else { return vec![] };
    let ici = nos_regles();
    let mut v: Vec<_> = d.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|f| { let r = regles_de(&f).filter(|r| *r != ici)?; Some((fs::metadata(&f).ok()?.modified().ok()?, f, r)) }).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    v.into_iter().map(|(_, f, r)| (f, r)).collect()
}

/// Copie une partie ailleurs. Refuse d'écraser.
pub fn exporter(partie: &Path, vers: &Path) -> Result<(), String> {
    let t = lire(partie)?;
    entete(&t)?;
    let mut f = OpenOptions::new().write(true).create_new(true).open(vers).map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { format!("{} existe déjà, je ne l'écrase pas.", vers.display()) } else { souci(vers, e) })?;
    f.write_all(t.as_bytes()).and_then(|()| f.sync_all()).map_err(|e| souci(vers, e))
}

/// Ajoute au dossier une partie venue d'ailleurs, après l'avoir rejouée en entier pour s'assurer qu'elle marche.
pub fn importer(depuis: &Path, dossier: &Path, avance: &mut dyn FnMut(u64)) -> Result<PathBuf, String> {
    let t = lire(depuis)?;
    rejouer(&t, avance)?;
    let nom = depuis.file_stem().map_or("partie".into(), |n| n.to_string_lossy().into_owned());
    let (chemin, mut f) = creer(dossier, &nom, EXTENSION)?;
    f.write_all(t.as_bytes()).and_then(|()| f.sync_all()).map_err(|e| souci(&chemin, e))?;
    Ok(chemin)
}
