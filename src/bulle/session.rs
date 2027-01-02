//! Une session importée, durable : un instantané du grand monde embarqué, et ce que le joueur y a demandé.
//!
//! Le fichier `.session` est hybride : un en-tête texte qui dit d'où vient la session (`version`, `lieu`,
//! `maximum`, `qui`, `aid`, `mois`, `heure`), puis les octets exacts du `.chr` derrière `chr {n} {empreinte}`,
//! puis l'`empreinte` de la bulle initiale, puis le journal — les mêmes lignes `ordre` et `repere` qu'une
//! partie (`partie.rs`). Le `.chr` d'origine peut donc déménager ou disparaître : la session se rouvre seule.
//! À la reprise, on vérifie la version (`REGLES` et `SESSIONS` comprises), l'empreinte du blob, puis celle du
//! monde de départ, avant de rejouer quoi que ce soit ; un fichier refusé n'est jamais touché.
//!
//! Repères : `Source` dit d'où vient la session ; `bulle_initiale()` refait le monde de départ — la traduction
//! de `traduire.rs`, puis `--mois` et `--heure`, comme le jeu le faisait en ouvrant un instantané — de façon
//! déterministe. `Session` tient le fichier ouvert et verrouillé, et n'ajoute que des lignes ; la troncature
//! d'une reprise ne mord jamais dans l'en-tête ni dans le blob. `REGLES` (`partie.rs`) ne bouge pas ici :
//! c'est `SESSIONS` qui compte les changements de traduction ou de format de session. Le journal, le verrou
//! et la création de fichier sont ceux de `partie.rs`.

use super::partie::{self, Ligne};
use super::*;
use crate::correspondance::Correspondance;
use crate::grand::ames::Aid;
use crate::grand::descendre::Instantane;
use crate::traduire::{traduire, traduire_pour_jouer};
use crate::vivant::{meme_histoire, VERSION};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write as _};
use std::path::{Path, PathBuf};

/// À augmenter quand la traduction (`traduire.rs`) ou ce format change : les sessions en cours ne se rejoueraient plus.
pub const SESSIONS: u32 = 1;
const ENTETE: &str = "chronique session";
pub const EXTENSION: &str = "session";

/// Ce qui définit une session importée : l'instantané exact, et les réglages de son ouverture.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Source {
    /// Les octets exacts du fichier `.chr`, embarqués dans la session.
    pub chr: Vec<u8>,
    /// Personnes au maximum dans la traduction.
    pub maximum: usize,
    /// La personne choisie (nom entier ou `#Aid`) ; `None` : on regarde, en témoin.
    pub qui: Option<String>,
    /// Le mois affiché à l'ouverture (1 = janvier), l'attente jusqu'à l'heure étant compensée.
    pub mois: Option<u64>,
    /// L'heure où l'on ouvre les yeux.
    pub heure: Option<u64>,
}

impl Source {
    /// Lit le `.chr` et garde ses octets exacts. Dit tout de suite si ce n'est pas un instantané lisible.
    pub fn lire(chemin: &Path, maximum: usize, qui: Option<String>, mois: Option<u64>, heure: Option<u64>) -> Result<Source, String> {
        let chr = fs::read(chemin).map_err(|e| format!("Impossible de lire {} : {e}", chemin.display()))?;
        if Instantane::lire_octets(&chr).is_none() { return Err(format!("« {} » n'est pas un instantané Chronique lisible.", chemin.display())); }
        Ok(Source { chr, maximum, qui, mois, heure })
    }
}

/// La personne choisie par `--qui`, telle que la traduction l'a installée.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PersonneChoisie {
    /// Son identifiant dans le grand monde.
    pub aid: Aid,
    /// Son nom tel que le fichier le dit, titres compris.
    pub nom: String,
    /// Son âge au moment où la session s'ouvre.
    pub age: i32,
    /// La porte de son foyer d'origine.
    pub porte: u32,
}

/// Le monde de départ d'une session : la bulle prête à jouer, et ce qu'on en dit.
pub struct Initiale {
    pub bulle: Bulle,
    pub choisi: Option<PersonneChoisie>,
    /// Ce que dit la traduction, pour le terminal.
    pub resume: String,
    /// Le nom du lieu exporté, et la graine du grand monde : de quoi nommer le fichier.
    pub lieu: String,
    pub graine: u64,
    /// La table qui relie chaque personne traduite à son `Aid` du grand monde : de quoi remonter ses actes.
    pub correspondance: Correspondance,
}

/// Combien de fois l'attente jusqu'à cette heure franchit 3 h, où une bulle simule un mois.
fn mois_franchis_en_attendant(heure: u64) -> i32 {
    debug_assert!(heure < 24);
    let l_heure = |tic: u64| tic % JOUR * 1440 / JOUR / 60;
    let trois_heures = 3 * (JOUR / 24);
    let (mut tic, mut n) = (Bulle::OUVERTURE, 0);
    while l_heure(tic) != heure { tic += 1; if tic % JOUR == trois_heures { n += 1; } }
    n
}

/// Refait le monde de départ d'une session : la traduction de l'instantané embarqué, puis `--mois` et `--heure`,
/// avec les mêmes vérifications que le jeu faisait en ouvrant un instantané. Déterministe : mêmes octets,
/// mêmes réglages, même monde — c'est ce que l'empreinte de départ vérifie à la reprise.
pub fn bulle_initiale(source: &Source) -> Result<Initiale, String> {
    if source.heure.is_some_and(|h| h >= 24) { return Err("L'heure demandée doit être entre 0 et 23.".into()); }
    if source.mois.is_some_and(|m| !(1..=12).contains(&m)) { return Err("Le mois demandé doit être entre 1 et 12.".into()); }
    let x = Instantane::lire_octets(&source.chr).ok_or("L'instantané embarqué dans cette session est illisible.")?;
    let (mut t, pid) = match &source.qui {
        Some(qui) => traduire_pour_jouer(&x, source.maximum, qui).map(|(t, pid)| (t, Some(pid)))?,
        None => (traduire(&x, source.maximum)?, None),
    };
    let resume = t.resume();
    if let Some(m) = source.mois {
        // Comme pour une photo ordinaire, --mois désigne le mois affiché (date + 1), pas le dernier mois simulé.
        // L'attente jusqu'à une heure matinale peut elle-même franchir 3 h et simuler un mois : on le retranche d'avance.
        let franchis = source.heure.map_or(0, mois_franchis_en_attendant);
        let mois = (t.monde.date + 1).rem_euclid(12);
        t.monde.avancer((m as i32 - 1 - franchis - mois).rem_euclid(12));
    }
    let fautes = t.monde.lois(0);
    if !fautes.is_empty() { return Err(format!("Le monde traduit n'est pas valide : {}", fautes.join(" | "))); }
    if let Some(pid) = pid {
        if !t.monde.vivant(pid) { return Err(format!("La personne choisie dans « {} » est morte pendant le réglage du mois : choisis une autre personne ou un autre mois.", x.nom)); }
        if !t.monde.vie_libre(pid) { return Err(format!("La vie choisie dans « {} » n'est plus libre après le réglage du mois : choisis une autre personne ou un autre mois.", x.nom)); }
    }
    let choisi = pid.map(|pid| {
        let p = t.personnes.iter().find(|p| p.pid == pid).expect("la personne choisie est traduite");
        PersonneChoisie { aid: p.aid, nom: p.nom.clone(), age: t.monde.age(pid), porte: p.porte }
    });
    let mut b = match pid {
        Some(pid) => Bulle::dans_la_peau(t.monde, pid),
        None => Bulle::regarder(t.monde, t.lieu).ok_or_else(|| format!("« {} » n'a pas de mort sans maison pour servir de témoin.", x.nom))?,
    };
    if let Some(h) = source.heure { while b.heure().0 != h { b.tic(); } }
    if let Some(m) = source.mois {
        let (voulu, obtenu) = ((m as i32 - 1).rem_euclid(12), (b.w.date + 1).rem_euclid(12));
        if obtenu != voulu { return Err(format!("Le mois demandé n'a pas tenu après l'attente : mois {} au lieu de {}.", obtenu + 1, voulu + 1)); }
    }
    let fautes = b.w.lois(0);
    if !fautes.is_empty() { return Err(format!("Le monde traduit n'est plus valide après l'attente : {}", fautes.join(" | "))); }
    Ok(Initiale { bulle: b, choisi, resume, lieu: t.nom_lieu.clone(), graine: t.graine_source, correspondance: t.correspondance })
}

/// Un résumé des octets, pour détecter un blob abîmé dès la lecture de l'en-tête.
fn empreinte_octets(o: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in o { h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3); }
    h
}

/// Ce que dit l'en-tête d'une session, une fois lu et vérifié.
struct Entete {
    source: Source,
    /// L'Aid de la personne choisie à la création (0 : personne, on regarde en témoin).
    aid: u32,
    /// Le nom du lieu exporté, pour les listes.
    lieu: String,
    /// L'empreinte de la bulle initiale, après `--mois` et `--heure`.
    empreinte: u64,
    /// Où commencent les lignes `ordre` et `repere`.
    journal: usize,
}

/// La ligne qui commence à `pos` (sans son `\n`), et la position de la suivante. Erreur si elle n'est pas finie.
fn ligne<'a>(o: &'a [u8], pos: &mut usize) -> Result<&'a [u8], String> {
    let fin = o.get(*pos..).and_then(|r| r.iter().position(|&b| b == b'\n')).map(|i| *pos + i).ok_or("Ce fichier est incomplet.")?;
    let l = &o[*pos..fin];
    *pos = fin + 1;
    Ok(l)
}

/// Le champ `cle` de la ligne courante, sans les espaces autour.
fn champ(o: &[u8], pos: &mut usize, cle: &str) -> Result<String, String> {
    let illisible = || "L'en-tête de cette session est illisible.".to_string();
    let l = std::str::from_utf8(ligne(o, pos)?).map_err(|_| illisible())?;
    l.strip_prefix(cle).map(|v| v.trim().to_string()).ok_or_else(illisible)
}

/// Lit l'en-tête — texte, puis blob — et vérifie que ce programme sait rouvrir cette session.
fn entete(o: &[u8]) -> Result<Entete, String> {
    let illisible = || "L'en-tête de cette session est illisible.".to_string();
    let mut pos = 0;
    if std::str::from_utf8(ligne(o, &mut pos)?).map_err(|_| illisible())? != ENTETE { return Err("Ce fichier n'est pas une session de Chronique.".into()); }
    let version = champ(o, &mut pos, "version ")?;
    let v: Vec<&str> = version.split_whitespace().collect();
    if v.len() != 3 || !meme_histoire(v[0]) || v[1] != partie::REGLES.to_string() || v[2] != SESSIONS.to_string() {
        return Err(format!("Cette session vient d'une autre version ({version} ; ici {}). Elle ne se rejouerait pas pareil. Le fichier n'a pas été touché.", self::version()));
    }
    let lieu = champ(o, &mut pos, "lieu ")?;
    let maximum = champ(o, &mut pos, "maximum ")?.parse().map_err(|_| illisible())?;
    let qui = champ(o, &mut pos, "qui ")?;
    let aid: u32 = champ(o, &mut pos, "aid ")?.parse().map_err(|_| illisible())?;
    let mois = champ(o, &mut pos, "mois ")?;
    let heure = champ(o, &mut pos, "heure ")?;
    let chr = champ(o, &mut pos, "chr ")?;
    let mut c = chr.split_whitespace();
    let (n, h) = (c.next().and_then(|n| n.parse::<usize>().ok()), c.next().and_then(|h| u64::from_str_radix(h, 16).ok()));
    let (Some(n), Some(h), None) = (n, h, c.next()) else { return Err(illisible()) };
    // Le blob : les n octets exacts du .chr, puis une ligne vide qui le sépare de la suite. On ne tronque jamais dedans.
    let blob = o.get(pos..pos.saturating_add(n)).ok_or("Ce fichier est incomplet : l'instantané embarqué est tronqué.")?;
    if empreinte_octets(blob) != h { return Err("L'instantané embarqué dans cette session est abîmé. Le fichier n'a pas été touché.".into()); }
    let chr = blob.to_vec();
    pos += n;
    if !ligne(o, &mut pos)?.is_empty() { return Err(illisible()); }
    let empreinte = u64::from_str_radix(&champ(o, &mut pos, "empreinte ")?, 16).map_err(|_| illisible())?;
    let nombre = |t: &str| t.parse::<u64>().map_err(|_| illisible());
    let (mois, heure) = (if mois == "-" { None } else { Some(nombre(&mois)?) }, if heure == "-" { None } else { Some(nombre(&heure)?) });
    if mois.is_some_and(|m| !(1..=12).contains(&m)) || heure.is_some_and(|h| h >= 24) { return Err(illisible()); }
    // L'Aid dit si une personne a été choisie : son nom peut être quelconque, même « temoin ».
    let qui = (aid != 0).then_some(qui);
    Ok(Entete { source: Source { chr, maximum, qui, mois, heure }, aid, lieu, empreinte, journal: pos })
}

fn version() -> String { format!("{} {} {}", VERSION, partie::REGLES, SESSIONS) }

/// Une valeur d'en-tête tient sur une ligne : pas de retour à la ligne dedans.
fn sain(t: &str) -> String { t.replace(['\n', '\r'], " ") }

/// Rejoue les lignes du journal sur la bulle de départ. Rend la bulle, et la fin des lignes complètes :
/// une dernière ligne coupée ne compte pas.
fn rejouer_journal(o: &[u8], e: &Entete, mut b: Bulle, avance: &mut dyn FnMut(u64)) -> Result<(Bulle, usize), String> {
    let fin = o.iter().rposition(|&c| c == b'\n').map_or(0, |i| i + 1);
    if fin < e.journal { return Err("Ce fichier est incomplet.".into()); }
    let journal = std::str::from_utf8(&o[e.journal..fin]).map_err(|_| "Le journal de cette session est abîmé.".to_string())?;
    let depuis = b.tic;
    for (i, l) in journal.lines().enumerate() {
        let l = partie::lire_ligne(l).ok_or(format!("La ligne {} du journal de cette session est abîmée.", i + 1))?;
        let (Ligne::Ordre(tic, _) | Ligne::Repere(tic, _)) = l;
        while b.tic < tic { b.tic(); if b.tic.is_multiple_of(JOUR) { avance((b.tic - depuis) / JOUR); } }
        let juste = b.tic == tic && match l { Ligne::Ordre(_, o) => { b.ordonner(o); true } Ligne::Repere(_, h) => b.empreinte() == h };
        if !juste { return Err("Cette session ne se rejoue pas à l'identique : les règles ont changé, ou le fichier a été modifié. Il n'a pas été touché.".into()); }
    }
    Ok((b, fin))
}

/// Ce que la réouverture d'une session a trouvé.
struct Rouvert {
    entete: Entete,
    choisi: Option<PersonneChoisie>,
    resume: String,
    bulle: Bulle,
    /// La fin des lignes complètes : on tronque à cette taille, jamais avant la fin du blob.
    fin: usize,
}

/// Rouvre une session lue en entier : vérifie l'en-tête, refait le monde de départ et le compare à
/// l'empreinte notée, puis rejoue le journal. Un fichier refusé n'a pas été touché.
fn rouvrir(o: &[u8], avance: &mut dyn FnMut(u64)) -> Result<Rouvert, String> {
    let e = entete(o)?;
    let init = bulle_initiale(&e.source).map_err(|er| format!("{er} Le fichier n'a pas été touché."))?;
    // L'empreinte de départ prouve que la traduction redonne le même monde ; l'Aid, que `--qui` désigne toujours la même personne.
    if init.bulle.empreinte() != e.empreinte || init.choisi.as_ref().map_or(0, |c| c.aid) != e.aid {
        return Err("Cette session ne se rejoue pas à l'identique : les règles ont changé, ou le fichier a été modifié. Il n'a pas été touché.".into());
    }
    let Initiale { bulle, choisi, resume, .. } = init;
    let (bulle, fin) = rejouer_journal(o, &e, bulle, avance)?;
    Ok(Rouvert { entete: e, choisi, resume, bulle, fin })
}

/// Un fichier de session ouvert, tenu à jour. Un seul jeu à la fois peut l'écrire.
pub struct Session {
    pub chemin: PathBuf,
    /// D'où vient la session : l'instantané embarqué et les réglages de son ouverture.
    pub source: Source,
    /// La personne choisie, si `--qui` en a désigné une.
    pub choisi: Option<PersonneChoisie>,
    /// Ce que disait la traduction à l'ouverture, pour le terminal.
    pub resume: String,
    fichier: File,
    ordres: usize,
    tic: u64,
}

impl Session {
    /// Commence une session, dans un fichier neuf qui embarque le `.chr` exact. N'écrase jamais rien.
    pub fn commencer(dossier: &Path, source: Source) -> Result<(Session, Bulle), String> {
        let init = bulle_initiale(&source)?;
        let base = init.choisi.as_ref().map_or(init.lieu.clone(), |c| c.nom.clone()).to_lowercase().replace([' ', '\''], "-");
        let (chemin, mut fichier) = partie::creer(dossier, &format!("{base}-{}", init.graine), EXTENSION)?;
        partie::verrouiller(&fichier, &chemin)?;
        let aid = init.choisi.as_ref().map_or(0, |c| c.aid);
        let quand = |v: Option<u64>| v.map_or("-".to_string(), |n| n.to_string());
        let t = format!("{ENTETE}\nversion {}\nlieu {}\nmaximum {}\nqui {}\naid {aid}\nmois {}\nheure {}\nchr {} {:016x}\n",
            version(), sain(&init.lieu), source.maximum, sain(source.qui.as_deref().unwrap_or("temoin")), quand(source.mois), quand(source.heure), source.chr.len(), empreinte_octets(&source.chr));
        let empreinte = format!("empreinte {:016x}\n", init.bulle.empreinte());
        fichier.write_all(t.as_bytes()).and_then(|()| fichier.write_all(&source.chr)).and_then(|()| fichier.write_all(b"\n"))
            .and_then(|()| fichier.write_all(empreinte.as_bytes())).and_then(|()| fichier.sync_all()).map_err(|e| partie::souci(&chemin, e))?;
        let (ordres, tic) = (init.bulle.ordres.len(), init.bulle.tic);
        Ok((Session { chemin, source, choisi: init.choisi, resume: init.resume, fichier, ordres, tic }, init.bulle))
    }

    /// Reprend là où l'on s'était arrêté, sans le `.chr` d'origine : il est dans le fichier.
    /// `avance` reçoit le nombre de journées rejouées.
    pub fn reprendre(chemin: &Path, avance: &mut dyn FnMut(u64)) -> Result<(Session, Bulle), String> {
        let mut fichier = OpenOptions::new().read(true).write(true).open(chemin).map_err(|e| format!("Impossible d'ouvrir {} : {e}", chemin.display()))?;
        partie::verrouiller(&fichier, chemin)?;
        let mut o = Vec::new();
        fichier.read_to_end(&mut o).map_err(|e| format!("Impossible de lire {} : {e}", chemin.display()))?;
        let r = rouvrir(&o, avance)?;
        // Une coupure a pu laisser une ligne à moitié écrite : on reprend juste avant, jamais dans le blob.
        fichier.set_len(r.fin as u64).and_then(|()| fichier.seek(SeekFrom::End(0))).map_err(|e| partie::souci(chemin, e))?;
        let (ordres, tic) = (r.bulle.ordres.len(), r.bulle.tic);
        Ok((Session { chemin: chemin.into(), source: r.entete.source, choisi: r.choisi, resume: r.resume, fichier, ordres, tic }, r.bulle))
    }

    /// Ajoute ce qui s'est passé depuis la dernière fois. Rend faux s'il n'y avait rien de neuf.
    pub fn sauver(&mut self, b: &Bulle) -> Result<bool, String> {
        if !self.en_retard(b) { return Ok(false); }
        partie::ecrire_journal(&mut self.fichier, &self.chemin, &b.ordres[self.ordres..], b.tic, b.empreinte())?;
        (self.ordres, self.tic) = (b.ordres.len(), b.tic);
        Ok(true)
    }
    pub fn en_retard(&self, b: &Bulle) -> bool { self.ordres < b.ordres.len() || self.tic < b.tic }
}

/// Les sessions du dossier que ce programme sait reprendre, la dernière jouée d'abord : le chemin, et le lieu.
pub fn sessions(dossier: &Path) -> Vec<(PathBuf, String)> {
    let Ok(d) = fs::read_dir(dossier) else { return vec![] };
    let mut v: Vec<_> = d.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|f| { let e = entete(&fs::read(&f).ok()?).ok()?; Some((fs::metadata(&f).ok()?.modified().ok()?, f, e.lieu)) }).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    v.into_iter().map(|(_, f, lieu)| (f, lieu)).collect()
}

/// Les règles d'une session, telles que `0.43-47-1` : version, `REGLES`, `SESSIONS`.
/// Deux programmes qui ont les mêmes se reprennent l'une l'autre.
pub fn regles_de_session(chemin: &Path) -> Option<String> {
    let mut l = String::new();
    let mut f = std::io::BufReader::new(File::open(chemin).ok()?).take(400);
    std::io::BufRead::read_line(&mut f, &mut l).ok().filter(|_| l.starts_with(ENTETE))?;
    l.clear();
    std::io::BufRead::read_line(&mut f, &mut l).ok()?;
    cle_session(l.trim().strip_prefix("version ")?)
}
/// Celles de ce programme.
pub fn nos_regles_session() -> String { cle_session(&version()).unwrap_or_default() }

fn cle_session(version: &str) -> Option<String> {
    let mut m = version.split_whitespace();
    let (v, _) = m.next()?.rsplit_once('.')?;
    // Ce qu'on lit dans un fichier finit dans un nom de fichier : rien que des chiffres.
    let sain = |t: &str| !t.is_empty() && t.bytes().all(|c| c.is_ascii_digit() || c == b'.');
    let suite: Vec<&str> = m.collect();
    (sain(v) && !suite.is_empty() && suite.iter().all(|r| sain(r))).then(|| format!("{v}-{}", suite.join("-")))
}

/// Les sessions du dossier faites sous d'autres règles, la dernière jouée d'abord, et ces règles.
pub fn anciennes_sessions(dossier: &Path) -> Vec<(PathBuf, String)> {
    let Ok(d) = fs::read_dir(dossier) else { return vec![] };
    let ici = nos_regles_session();
    let mut v: Vec<_> = d.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|f| { let r = regles_de_session(&f).filter(|r| *r != ici)?; Some((fs::metadata(&f).ok()?.modified().ok()?, f, r)) }).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    v.into_iter().map(|(_, f, r)| (f, r)).collect()
}

/// Copie une session ailleurs. Refuse d'écraser.
pub fn exporter_session(session: &Path, vers: &Path) -> Result<(), String> {
    let o = fs::read(session).map_err(|e| format!("Impossible de lire {} : {e}", session.display()))?;
    entete(&o)?;
    let mut f = OpenOptions::new().write(true).create_new(true).open(vers).map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { format!("{} existe déjà, je ne l'écrase pas.", vers.display()) } else { partie::souci(vers, e) })?;
    f.write_all(&o).and_then(|()| f.sync_all()).map_err(|e| partie::souci(vers, e))
}

/// Ajoute au dossier une session venue d'ailleurs, après l'avoir rouverte en entier pour s'assurer qu'elle marche.
pub fn importer_session(depuis: &Path, dossier: &Path, avance: &mut dyn FnMut(u64)) -> Result<PathBuf, String> {
    let o = fs::read(depuis).map_err(|e| format!("Impossible de lire {} : {e}", depuis.display()))?;
    rouvrir(&o, avance)?;
    let nom = depuis.file_stem().map_or("session".into(), |n| n.to_string_lossy().into_owned());
    let (chemin, mut f) = partie::creer(dossier, &nom, EXTENSION)?;
    f.write_all(&o).and_then(|()| f.sync_all()).map_err(|e| partie::souci(&chemin, e))?;
    Ok(chemin)
}

/// La source embarquée dans une session : l'instantané exact et les réglages de son ouverture.
/// De quoi en recommencer une neuve, même sans le `.chr` d'origine.
pub fn source_de_session(chemin: &Path) -> Result<Source, String> {
    let o = fs::read(chemin).map_err(|e| format!("Impossible de lire {} : {e}", chemin.display()))?;
    Ok(entete(&o)?.source)
}

/// Les octets exacts de l'instantané embarqué : de quoi rouvrir la session ailleurs, même sans le `.chr` d'origine.
pub fn extraire_chr(chemin: &Path) -> Result<Vec<u8>, String> { Ok(source_de_session(chemin)?.chr) }

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::ames::DEBARQUEMENT;
    use crate::grand::descendre::{FoyerVu, PersonneVu};
    use crate::grand::noms;
    use crate::grand::registre::Vie;
    use crate::grand::Taille;

    /// Un instantané tenu pour de vrai : une personne de trente ans derrière la porte 7.
    fn instantane_de_essai() -> Instantane {
        let vie = Vie { ne: (DEBARQUEMENT - 30 * 12) as u16, prenom: noms::code(0, false, 1), ..Default::default() };
        let personne = PersonneVu { id: 1, nom: "Bertrand Test".into(), vie, age: 30 };
        Instantane { lieu: 0, nom: "Bourg-test".into(), date: DEBARQUEMENT, graine: 4, taille: Taille::Royaume, plan: Default::default(), foyers: vec![FoyerVu { porte: 7, gens: vec![personne], croix: vec![] }] }
    }

    fn source_de_essai() -> Source { Source { chr: instantane_de_essai().octets(), maximum: 10, qui: Some("#1".into()), mois: None, heure: None } }

    /// Remplace la première occurrence de `de` dans ces octets.
    fn remplace(o: &[u8], de: &str, vers: &str) -> Vec<u8> {
        let i = o.windows(de.len()).position(|w| w == de.as_bytes()).expect("la chaîne à remplacer y est");
        let mut r = o[..i].to_vec();
        r.extend_from_slice(vers.as_bytes());
        r.extend_from_slice(&o[i + de.len()..]);
        r
    }

    #[test]
    fn l_attente_ne_franchit_un_mois_qu_en_passant_par_trois_heures() {
        for (heure, mois) in [(0, 0), (2, 0), (3, 1), (5, 1), (7, 1), (8, 0), (15, 0), (22, 0)] {
            assert_eq!(mois_franchis_en_attendant(heure), mois, "{heure} h");
        }
    }

    #[test]
    fn la_cle_d_une_session_distingue_ses_trois_compteurs() {
        assert_eq!(cle_session("0.43.2 47 1").as_deref(), Some("0.43-47-1"));
        assert_eq!(cle_session(&version()), Some(nos_regles_session()));
        assert_eq!(nos_regles_session().matches('-').count(), 2, "version, REGLES, SESSIONS");
        assert_eq!(cle_session("../../x.1 7 1"), None, "un nom qui sort du dossier ne se lit pas");
        assert_eq!(cle_session(""), None);
    }

    /// L'ancien pipeline du jeu et `bulle_initiale` donnent le même monde, avec ou sans personne et avec les réglages de date.
    #[test]
    fn l_ancien_pipeline_et_bulle_initiale_donnent_le_meme_monde() {
        use crate::traduire::{lire_et_traduire, lire_et_traduire_pour_jouer};
        fn ancien_mois_franchis(heure: u64) -> i32 {
            let l_heure = |tic: u64| tic % JOUR * 1440 / JOUR / 60;
            let trois_heures = 3 * (JOUR / 24);
            let (mut tic, mut n) = (Bulle::OUVERTURE, 0);
            while l_heure(tic) != heure { tic += 1; if tic % JOUR == trois_heures { n += 1; } }
            n
        }
        let ancien = |chr: &[u8], maximum: usize, qui: Option<&str>, mois: Option<u64>, heure: Option<u64>| -> Bulle {
            let f = std::env::temp_dir().join(format!("chronique-pipeline-{}.chr", std::process::id()));
            std::fs::write(&f, chr).unwrap();
            let (mut t, pid) = match qui {
                Some(q) => { let (t, pid) = lire_et_traduire_pour_jouer(&f, maximum, q).unwrap(); (t, Some(pid)) }
                None => (lire_et_traduire(&f, maximum).unwrap(), None),
            };
            if let Some(m) = mois {
                let franchis = heure.map_or(0, ancien_mois_franchis);
                let courant = (t.monde.date + 1).rem_euclid(12);
                t.monde.avancer((m as i32 - 1 - franchis - courant).rem_euclid(12));
            }
            assert!(t.monde.lois(0).is_empty());
            if let Some(pid) = pid { assert!(t.monde.vivant(pid) && t.monde.vie_libre(pid)); }
            let mut b = match pid { Some(pid) => Bulle::dans_la_peau(t.monde, pid), None => Bulle::regarder(t.monde, t.lieu).unwrap() };
            if let Some(h) = heure { while b.heure().0 != h { b.tic(); } }
            let _ = std::fs::remove_file(&f);
            b
        };
        for (qui, mois, heure) in [(None, None, None), (Some("#1"), None, None), (None, Some(1), Some(5)), (Some("#1"), Some(1), Some(5)), (Some("#1"), Some(7), Some(15)), (None, Some(7), Some(15))] {
            let source = Source { chr: instantane_de_essai().octets(), maximum: 10, qui: qui.map(str::to_string), mois, heure };
            let nouveau = bulle_initiale(&source).unwrap().bulle;
            let vieux = ancien(&source.chr, 10, qui, mois, heure);
            assert_eq!(nouveau.empreinte(), vieux.empreinte(), "qui={qui:?} mois={mois:?} heure={heure:?}");
        }
    }

    #[test]
    fn l_entete_se_relit_et_refuse_ce_qui_est_trafique() {
        let d = std::env::temp_dir().join(format!("chronique-session-entete-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let source = source_de_essai();
        let (s, b) = Session::commencer(&d, source.clone()).unwrap();
        let o = fs::read(&s.chemin).unwrap();
        let e = entete(&o).unwrap();
        assert_eq!(e.source, source, "les octets du .chr et les réglages se relisent pareils");
        assert_eq!((e.aid, e.lieu.as_str()), (1, "Bourg-test"));
        assert_eq!(e.empreinte, b.empreinte());
        assert_eq!(&o[e.journal..], b"", "rien après l'en-tête tant qu'on n'a pas joué");
        assert_eq!(extraire_chr(&s.chemin).unwrap(), source.chr);
        drop(s);
        // La version : un compteur qui change, et la session est refusée sans être touchée.
        let v = format!("version {}", version());
        for faux in [remplace(&o, &v, &format!("version {} {} 9", VERSION, partie::REGLES)), remplace(&o, &v, &format!("version 9.9.9 {} {}", partie::REGLES, SESSIONS))] {
            let f = d.join("faux.session");
            fs::write(&f, &faux).unwrap();
            assert!(entete(&faux).err().unwrap().contains("autre version"));
            assert_eq!(fs::read(&f).unwrap(), faux, "le fichier refusé n'a pas été touché");
        }
        // Le blob : un octet changé, ou tronqué, se voit dès l'en-tête.
        let debut = o.windows(source.chr.len()).position(|w| w == source.chr.as_slice()).unwrap();
        let mut flipped = o.clone();
        flipped[debut + source.chr.len() / 2] ^= 0xFF;
        assert!(entete(&flipped).err().unwrap().contains("abîmé"));
        assert!(entete(&o[..debut + source.chr.len() / 2]).err().unwrap().contains("incomplet"));
        // Le séparateur entre le blob et la suite a disparu.
        let mut sans_separateur = o.clone();
        sans_separateur.remove(debut + source.chr.len());
        assert!(entete(&sans_separateur).is_err());
        fs::remove_dir_all(&d).unwrap();
    }
}
