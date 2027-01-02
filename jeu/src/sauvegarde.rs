//! Les parties et les sessions, vues du jeu : laquelle ouvrir, quand sauver, et le menu.
//! Le format des parties est dans `chronique::bulle::partie`, celui des sessions importées dans `chronique::bulle::session`.

use crate::{accueil::{accueillir, Reglages}, Options, Partie as Jeu};
use bevy::prelude::*;
use chronique::{bulle::{partie::*, session, session::{bulle_initiale, Session, Source}, Bulle}, export::Plume, modele::Monde, sim::destins::Destin};
use std::{path::{Path, PathBuf}, sync::{atomic::{AtomicU64, Ordering}, Mutex}};

/// Secondes entre deux sauvegardes automatiques.
const RYTHME: f32 = 10.0;
/// La partie à ouvrir une fois la fenêtre fermée.
static SUITE: Mutex<Option<(Option<PathBuf>, Vec<String>)>> = Mutex::new(None);

/// Ce qui se sauvegarde : une partie du petit monde, ou une session importée d'un instantané.
pub enum Sauvegarde {
    Partie(Partie),
    Session(Session),
}

impl Sauvegarde {
    fn chemin(&self) -> &Path { match self { Sauvegarde::Partie(p) => &p.chemin, Sauvegarde::Session(s) => &s.chemin } }
    fn genre(&self) -> &'static str { match self { Sauvegarde::Partie(_) => "Partie", Sauvegarde::Session(_) => "Session" } }
    fn extension(&self) -> &'static str { match self { Sauvegarde::Partie(_) => EXTENSION, Sauvegarde::Session(_) => session::EXTENSION } }
    fn en_retard(&self, b: &Bulle) -> bool { match self { Sauvegarde::Partie(p) => p.en_retard(b), Sauvegarde::Session(s) => s.en_retard(b) } }
    fn sauver(&mut self, b: &Bulle) -> Result<bool, String> { match self { Sauvegarde::Partie(p) => p.sauver(b), Sauvegarde::Session(s) => s.sauver(b) } }
    fn exporter_vers(&self, vers: &Path) -> Result<(), String> { match self { Sauvegarde::Partie(p) => exporter(&p.chemin, vers), Sauvegarde::Session(s) => session::exporter_session(&s.chemin, vers) } }
    /// Le monde d'où vient une partie, pour les commandes qui en dépendent (V, les vies du menu). Une session n'a pas de `Depart`.
    fn depart(&self) -> Option<&Depart> { match self { Sauvegarde::Partie(p) => Some(&p.depart), Sauvegarde::Session(_) => None } }
    /// Les arguments pour recommencer : une nouvelle partie dans le même monde, ou une nouvelle session de la même source.
    fn recommencer(&self, b: &Bulle) -> Result<Vec<String>, String> {
        match self {
            Sauvegarde::Partie(p) => Ok(monde(&p.depart, ["--lieu".into(), b.w.lieux[p.depart.lieu].nom.clone()])),
            Sauvegarde::Session(s) => {
                // La source est dans le fichier : une session neuve de la même source, sans fichier temporaire.
                Ok(vec!["--session-de".into(), s.chemin.to_string_lossy().into_owned()])
            }
        }
    }
}

#[derive(Resource)]
pub struct Coffre {
    dossier: PathBuf,
    sauvegarde: Option<Sauvegarde>,
    auto: bool,
    attente: f32,
    /// Un mot à l'écran, et le temps qu'il lui reste.
    avis: Option<(String, f32)>,
    pub menu: Option<String>,
    /// Les sauvegardes du menu, et le programme qui les ouvre quand ce n'est pas celui-ci.
    choix: Vec<(PathBuf, Option<PathBuf>)>,
    /// Les vies à reprendre, quand le menu les montre : le nom, et ce qu'on en dit.
    vies: Vec<(String, String)>,
    /// La touche qui ferme le menu ne doit rien faire d'autre.
    pub vient_de_fermer: bool,
    /// Le pont vers le grand monde, pour `--grand` : ce qui arrive dans la bulle y remonte.
    pub pont: Option<chronique::retour::Pont>,
    /// L'incarnation qui porte le grand monde, pour `--grand` : c'est elle que la boucle fait vivre au temps réel.
    pub incarnation: Option<chronique::incarnation::Incarnation>,
}

/// Le dossier habituel des données, selon le système.
fn dossier_habituel() -> PathBuf {
    let v = |k: &str| std::env::var_os(k).filter(|x| !x.is_empty()).map(PathBuf::from);
    v("XDG_DATA_HOME").or_else(|| v("APPDATA")).or_else(|| v("HOME").map(|h| h.join(".local/share"))).unwrap_or_default().join("chronique").join("parties")
}

pub fn dossier_des_parties(o: &Options) -> PathBuf { o.parties.clone().unwrap_or_else(dossier_habituel) }

/// Toutes celles qu'on peut ouvrir, les nôtres d'abord, et le programme qui ouvre chacune des autres.
pub fn toutes(dossier: &Path) -> Vec<(PathBuf, Option<PathBuf>)> {
    let avant = anciennes(dossier).into_iter().filter_map(|(f, r)| moteur_de(dossier, &r).map(|m| (f, Some(m))));
    let sessions_d_avant = session::anciennes_sessions(dossier).into_iter().filter_map(|(f, r)| moteur_de(dossier, &r).map(|m| (f, Some(m))));
    parties(dossier).into_iter().map(|x| (x.0, None))
        .chain(session::sessions(dossier).into_iter().map(|(f, _)| (f, None)))
        .chain(avant).chain(sessions_d_avant).take(9).collect()
}
/// Le nom d'une sauvegarde, et la version qui l'ouvre si ce n'est pas la nôtre.
pub fn etiquette(f: &Path, ancienne: bool) -> String {
    let nom = f.file_stem().map_or(String::new(), |n| n.to_string_lossy().into_owned());
    let regles = regles_de(f).or_else(|| session::regles_de_session(f));
    let version = regles.filter(|_| ancienne).map_or(String::new(), |r| format!("   (version {})", r.split('-').next().unwrap_or_default()));
    let instantane = if f.extension().is_some_and(|e| e == session::EXTENSION) { "   (instantané)" } else { "" };
    nom + &version + instantane
}
/// Ceux dont on peut prendre la vie : leur nom, et ce qu'on en dit.
pub fn vies_a_prendre(w: &Monde) -> Vec<(String, String)> {
    let pl = Plume::new(w);
    w.sorts().into_iter().map(|s| (w.nom(s.qui), format!("{}, {}\n{}", w.nom(s.qui), s.destin.nom(w.femme(s.qui)).to_lowercase(), pl.texte(&w.conter(s), false)))).collect()
}

// ---------- Les sauvegardes d'avant ----------

/// Une sauvegarde se rejoue ordre par ordre : elle a besoin des règles qui l'ont vue naître. Chaque version laisse donc une copie d'elle-même à côté des parties, et c'est elle qui rouvre les siennes.
fn versions(dossier: &Path) -> PathBuf { dossier.join("versions") }
/// Le nom d'une copie : `jeu-0.19-23`, et `.exe` là où il le faut.
fn copie(dossier: &Path, regles: &str) -> PathBuf { versions(dossier).join(format!("jeu-{regles}{}", std::env::consts::EXE_SUFFIX)) }
/// Le programme qui sait ouvrir cette sauvegarde, si ce n'est pas nous et s'il est là.
fn moteur_de(dossier: &Path, regles: &str) -> Option<PathBuf> { Some(copie(dossier, regles)).filter(|c| regles != nos_regles() && regles != session::nos_regles_session() && c.is_file()) }

/// Se copie dans le dossier — sous la clé des parties et sous celle des sessions —, et retire les copies dont plus aucune sauvegarde n'a besoin.
fn se_garder(dossier: &Path, moi: &Path) -> std::io::Result<()> {
    let la = versions(dossier);
    std::fs::create_dir_all(&la)?;
    let taille = |f: &Path| std::fs::metadata(f).map(|m| m.len()).ok();
    for cle in [nos_regles(), session::nos_regles_session()] {
        let ici = copie(dossier, &cle);
        if moi.canonicalize()? != ici.canonicalize().unwrap_or_default() && taille(moi) != taille(&ici) {
            // Une copie interrompue ne doit pas passer pour un programme.
            let essai = la.join(format!("en-cours-{}", std::process::id()));
            let r = std::fs::copy(moi, &essai).and_then(|_| std::fs::rename(&essai, &ici));
            if r.is_err() { let _ = std::fs::remove_file(&essai); }
            r?;
        }
    }
    let utiles: Vec<PathBuf> = anciennes(dossier).iter().map(|(_, r)| copie(dossier, r))
        .chain(session::anciennes_sessions(dossier).iter().map(|(_, r)| copie(dossier, r)))
        .chain([copie(dossier, &nos_regles()), copie(dossier, &session::nos_regles_session())]).collect();
    for f in std::fs::read_dir(&la)?.flatten().map(|f| f.path()) {
        let copie = f.file_name().is_some_and(|n| n.to_string_lossy().starts_with("jeu-"));
        if copie && !utiles.contains(&f) { std::fs::remove_file(f)?; }
    }
    Ok(())
}

fn lieu_de(w: &Monde, nom: &Option<String>) -> Result<usize, String> {
    match nom {
        Some(n) => (0..w.lieux.len()).find(|&l| w.lieux[l].nom.to_lowercase() == n.to_lowercase())
            .ok_or_else(|| format!("Aucun lieu ne s'appelle « {n} ». Il y a : {}.", w.lieux.iter().map(|l| l.nom.as_str()).collect::<Vec<_>>().join(", "))),
        None => Ok(w.lieu_d_arrivee()),
    }
}

/// La vie que demandent `--qui` ou `--destin`.
fn vie_de(w: &Monde, o: &Options) -> Result<Option<usize>, String> {
    if let Some(n) = &o.qui {
        let v: Vec<usize> = w.vivants.iter().copied().filter(|&p| w.nom(p).to_lowercase() == n.to_lowercase()).collect();
        if v.is_empty() { return Err(format!("Personne de vivant ne s'appelle « {n} » à ce moment-là.")); }
        return v.into_iter().find(|&p| w.vie_libre(p)).map(Some).ok_or_else(|| format!("La vie de {n} n'est pas à prendre : trop jeune, en route, malade, ou tenue par quelqu'un."));
    }
    let Some(d) = &o.destin else { return Ok(None) };
    let destin = Destin::TOUS.into_iter().find(|x| x.cle() == d).ok_or_else(|| format!("Destin inconnu : {d}. Il y a : {}.", Destin::TOUS.map(|x| x.cle()).join(", ")))?;
    w.sort(destin).map(|s| Some(s.qui)).ok_or_else(|| {
        let la = w.sorts().iter().map(|s| s.destin.cle()).collect::<Vec<_>>().join(", ");
        format!("Personne ne porte ce destin-là dans ce monde. {}", if la.is_empty() { "Essaie une autre graine.".into() } else { format!("Il y a : {la}.") })
    })
}

/// Les journées rejouées jusqu'ici.
static REJOUEES: AtomicU64 = AtomicU64::new(0);
pub fn rejouees() -> u64 { REJOUEES.load(Ordering::Relaxed) }
fn progres(jours: u64) { REJOUEES.store(jours, Ordering::Relaxed); if jours.is_multiple_of(50) { eprintln!("  {jours} journées rejouées…"); } }

/// Les arguments d'une nouvelle partie dans le même monde.
fn monde(d: &Depart, v: [String; 2]) -> Vec<String> {
    [vec!["--nouvelle".to_string(), "--graine".into(), d.graine.to_string(), "--annees".into(), d.annees.to_string()], v.to_vec()].concat()
}

/// Importe une partie ou une session, selon l'extension du fichier.
fn importer_sauvegarde(depuis: &Path, dossier: &Path, avance: &mut dyn FnMut(u64)) -> Result<PathBuf, String> {
    if depuis.extension().is_some_and(|e| e == session::EXTENSION) { session::importer_session(depuis, dossier, avance) } else { importer(depuis, dossier, avance) }
}

/// Exporte une partie ou une session, selon l'extension du fichier.
fn exporter_sauvegarde(de: &Path, vers: &Path) -> Result<(), String> {
    if de.extension().is_some_and(|e| e == session::EXTENSION) { session::exporter_session(de, vers) } else { exporter(de, vers) }
}

/// Garde une copie du programme pour rouvrir plus tard les sauvegardes d'autres versions.
/// Pas pendant qu'on développe : le programme y pèse dix fois plus, et change toutes les heures.
fn garder_version(dossier: &Path) {
    if !cfg!(debug_assertions) {
        let dossier = dossier.to_path_buf();
        std::thread::spawn(move || if let Err(e) = std::env::current_exe().and_then(|moi| se_garder(&dossier, &moi)) { eprintln!("Cette version n'a pas pu se garder pour plus tard : {e}"); });
    }
}

pub fn ouvrir(o: &Options) -> Result<(Bulle, Coffre), String> {
    let dossier = dossier_des_parties(o);
    let auto = !o.sans_auto && !dossier.join("sans-auto").exists();
    let coffre = |sauvegarde| Coffre { dossier: dossier.clone(), sauvegarde, auto, attente: RYTHME, avis: None, menu: None, choix: vec![], vies: vec![], vient_de_fermer: false, pont: None, incarnation: None };
    // Sans précision, le monde 1 après cinquante ans.
    let depart = || -> Result<Depart, String> {
        let (graine, annees) = (o.graine.unwrap_or(1), o.annees.unwrap_or(50));
        let w = Depart::monde(graine, annees);
        let qui = vie_de(&w, o)?;
        Ok(Depart { graine, annees, lieu: qui.map_or_else(|| lieu_de(&w, &o.lieu), |q| Ok(w.personnes[q].lieu))?, qui, temoin: o.temoin })
    };
    let patienter = |b: &mut Bulle| if let Some(h) = o.heure { while b.heure().0 != h { b.tic(); } };
    if o.session && o.instantane.is_none() { return Err("--session demande --instantane FICHIER.".into()); }
    if o.session_de.is_some() && o.instantane.is_some() { return Err("--session-de ne se combine pas avec --instantane.".into()); }
    // Une session neuve de la source embarquée dans une autre session : c'est ce que demande N dans le menu, sans fichier temporaire.
    if let Some(f) = &o.session_de {
        let source = session::source_de_session(f).map_err(|e| format!("Impossible d'ouvrir {} : {e}", f.display()))?;
        let (s, b) = Session::commencer(&dossier, source).map_err(|e| format!("Impossible d'ouvrir {} : {e}", f.display()))?;
        eprintln!("{}", s.resume);
        if let Some(c) = &s.choisi { eprintln!("Vie choisie : {} (#{}), {} ans, porte {}.", c.nom, c.aid, c.age, c.porte); }
        eprintln!("Session : {}", s.chemin.display());
        garder_version(&dossier);
        return Ok((b, coffre(Some(Sauvegarde::Session(s)))));
    }
    // Le grand monde : on possède une âme du Terre et on ouvre son lieu en bulle jouable, en pixel comme en simple.
    if o.grand {
        let graine = o.graine.unwrap_or(1);
        let annees = o.annees.unwrap_or(50);
        let taille = o.taille.unwrap_or(chronique::grand::Taille::Royaume);
        let maximum = o.maximum.unwrap_or(chronique::traduire::MAXIMUM_DEFAUT);
        let qui_aid = o.qui.as_deref().and_then(|q| q.strip_prefix('#')).and_then(|n| n.parse::<u32>().ok());
        if o.qui.is_some() && qui_aid.is_none() {
            return Err("--qui attend #Aid (ex: --qui #12) pour « --grand ».".into());
        }
        eprintln!("Le grand monde, graine {}, taille {}, {} ans…", graine, taille.nom(), annees);
        let (init, inc, pont) = chronique::incarnation::ouvrir_le_lieu(graine, taille, annees, qui_aid, maximum, o.mois, o.heure)
            .map_err(|e| format!("Impossible d'ouvrir le grand monde : {e}"))?;
        eprintln!("{}", init.resume);
        if let Some(c) = &init.choisi {
            eprintln!("Vous êtes {} (#{}), {} ans. Fenêtre éphémère : le monde n'est pas gardé.", c.nom, c.aid, c.age);
        }
        // Le grand monde reste ouvert à côté de la bulle : l'incarnation le fait vivre au temps réel,
        // et ce qu'on fait dans la bulle remonte à son registre.
        let mut c = coffre(None);
        c.incarnation = Some(inc);
        c.pont = Some(pont);
        return Ok((init.bulle, c));
    }
    // Un instantané est relu et traduit à chaque ouverture ; avec --session, ses octets sont embarqués dans un fichier durable.
    if let Some(f) = &o.instantane {
        let maximum = o.maximum.unwrap_or(chronique::traduire::MAXIMUM_DEFAUT);
        let source = Source::lire(f, maximum, o.qui.clone(), o.mois, o.heure).map_err(|e| format!("Impossible d'ouvrir {} : {e}", f.display()))?;
        eprintln!("Traduction de {}…", f.display());
        if o.session {
            let (s, b) = Session::commencer(&dossier, source).map_err(|e| format!("Impossible d'ouvrir {} : {e}", f.display()))?;
            eprintln!("{}", s.resume);
            if let Some(c) = &s.choisi { eprintln!("Vie choisie : {} (#{}), {} ans, porte {}.", c.nom, c.aid, c.age, c.porte); }
            eprintln!("Session : {}", s.chemin.display());
            garder_version(&dossier);
            return Ok((b, coffre(Some(Sauvegarde::Session(s)))));
        }
        // Sans --session, rien n'est écrit : le mode éphémère est inchangé.
        let init = bulle_initiale(&source).map_err(|e| format!("Impossible d'ouvrir {} : {e}", f.display()))?;
        eprintln!("{}", init.resume);
        if let Some(c) = &init.choisi { eprintln!("Vie choisie : {} (#{}), {} ans, porte {}. Session sans sauvegarde.", c.nom, c.aid, c.age, c.porte); }
        return Ok((init.bulle, coffre(None)));
    }
    // Une image de démonstration ne laisse pas de partie derrière elle.
    if o.photo.is_some() && o.reprendre.is_none() {
        let mut w = Depart::monde(o.graine.unwrap_or(1), o.annees.unwrap_or(50));
        if let Some(m) = o.mois { w.avancer((m as i32 - 1 - Depart::MOIS).rem_euclid(12)); }
        let mut b = match vie_de(&w, o)? { None if o.temoin => { let l = lieu_de(&w, &o.lieu)?; Bulle::regarder(w, l).ok_or("Personne n'est encore mort dans ce monde : rien à regarder.")? } Some(q) => Bulle::dans_la_peau(w, q), None => { let l = lieu_de(&w, &o.lieu)?; Bulle::new(w, l) } };
        patienter(&mut b);
        return Ok((b, coffre(None)));
    }
    let connue = if let Some(f) = &o.importer {
        eprintln!("Import de {}…", f.display());
        Some(importer_sauvegarde(f, &dossier, &mut progres)?)
    } else if o.reprendre.is_some() { o.reprendre.clone() } else if o.nouvelle { None } else {
        let v = parties(&dossier);
        let la = std::fs::read_dir(&dossier).map_or(0, |d| d.flatten().filter(|f| f.path().extension().is_some_and(|e| e == EXTENSION)).count());
        if la > v.len() { eprintln!("{} partie(s) d'une autre version, ou illisibles, dans {}. F9 montre celles qui se rouvrent.", la - v.len(), dossier.display()); }
        // On ne compare que ce qui a été demandé.
        let lieu = if o.lieu.is_some() { Some(depart()?.lieu) } else { None };
        v.into_iter().find(|(_, d)| o.graine.is_none_or(|g| g == d.graine) && o.annees.is_none_or(|a| a == d.annees) && lieu.is_none_or(|l| l == d.lieu)).map(|x| x.0)
    };
    if let Some(vers) = &o.exporter {
        let de = connue.ok_or("Il n'y a pas encore de partie à exporter.")?;
        exporter_sauvegarde(&de, vers)?;
        println!("{} copiée dans {}.", de.display(), vers.display());
        std::process::exit(0);
    }
    let (sauvegarde, b) = match connue {
        Some(f) => {
            let est_session = f.extension().is_some_and(|e| e == session::EXTENSION);
            let regles = if est_session { session::regles_de_session(&f) } else { regles_de(&f) };
            if let Some(e) = regles.and_then(|r| moteur_de(&dossier, &r)) {
                eprintln!("Cette sauvegarde s'ouvre avec la version qui l'a faite…");
                let r = std::process::Command::new(&e).args(std::env::args_os().skip(1)).status().map_err(|x| format!("Impossible de lancer {} : {x}", e.display()))?;
                std::process::exit(r.code().unwrap_or(1));
            }
            eprintln!("Reprise de {}…", f.display());
            if est_session {
                let (s, mut b) = Session::reprendre(&f, &mut progres).map_err(|e| format!("{e}\n--nouvelle recommence, sans toucher à cette session."))?;
                // Pour une image, on attend l'heure voulue ; la session n'en saura rien.
                if o.photo.is_some() { patienter(&mut b); return Ok((b, coffre(None))); }
                (Sauvegarde::Session(s), b)
            } else {
                let (p, mut b) = Partie::reprendre(&f, &mut progres).map_err(|e| format!("{e}\n--nouvelle recommence, sans toucher à cette partie."))?;
                // Pour une image, on attend l'heure voulue ; la partie n'en saura rien.
                if o.photo.is_some() { patienter(&mut b); return Ok((b, coffre(None))); }
                (Sauvegarde::Partie(p), b)
            }
        }
        None => { let (p, mut b) = Partie::commencer(&dossier, depart()?)?; patienter(&mut b); (Sauvegarde::Partie(p), b) }
    };
    eprintln!("{} : {}", sauvegarde.genre(), sauvegarde.chemin().display());
    garder_version(&dossier);
    Ok((b, coffre(Some(sauvegarde))))
}

impl Coffre {
    pub fn dire(&mut self, t: String) { self.avis = Some((t, 5.0)); }

    /// Fait remonter au grand registre ce qui est arrivé dans la bulle depuis le dernier passage.
    /// Sans pont (`--grand` seulement), il n'y a rien à remonter.
    pub fn remonter(&mut self, b: &Bulle) -> Option<chronique::retour::Remontee> {
        let inc = self.incarnation.as_mut()?;
        let pont = self.pont.as_mut()?;
        Some(pont.remonter(&mut inc.terre, &b.w.evts))
    }

    /// Fait vivre le grand monde au temps réel : la boucle du jeu l'appelle à chaque tic fixe (1/20 s).
    ///
    /// Rien tant qu'une année n'est pas achevée ; quand elle s'achève, rend le mot qui la dit.
    /// Si l'âme possédée n'a pas survécu à l'année, le mot le dit et le grand monde cesse de vivre :
    /// elle n'est plus dans le `Terre`, donc les tics suivants ne diront plus rien.
    pub fn grand_temps_reel(&mut self, secondes: f32) -> Option<String> {
        let inc = self.incarnation.as_mut()?;
        // Sans âme vivante dans le Terre, le monde cesse de vivre : les tics suivants ne disent plus rien.
        inc.terre.trouver(inc.moi())?;
        match inc.temps_reel(secondes) {
            Ok(mot) => mot,
            Err(mot) => Some(mot),
        }
    }

    fn sauver(&mut self, b: &Bulle) -> bool {
        let Some(s) = &mut self.sauvegarde else { return true };
        match s.sauver(b) { Ok(_) => true, Err(e) => { self.dire(e); false } }
    }

    /// Ce que le coin de l'écran dit de la sauvegarde.
    pub fn etat(&self, b: &Bulle) -> String {
        if let Some((t, _)) = &self.avis { return format!("\n{t}"); }
        match &self.sauvegarde { Some(s) if !self.auto => format!("\nSauvegarde auto coupée{}", if s.en_retard(b) { " — F5 : sauver" } else { "" }), _ => String::new() }
    }

    /// Combien de chiffres répondent dans le menu, et si ce sont des vies plutôt que des sauvegardes.
    pub fn nombre(&self) -> (usize, bool) { if self.vies.is_empty() { (self.choix.len(), false) } else { (self.vies.len(), true) } }

    fn ecrire_menu(&mut self) {
        let ici = self.sauvegarde.as_ref().map(|s| s.chemin().to_path_buf());
        let mut t = String::from("PARTIES\n\n");
        self.choix = toutes(&self.dossier);
        for (i, (f, m)) in self.choix.iter().enumerate() {
            t += &format!("{} : {}{}\n", i + 1, etiquette(f, m.is_some()), if Some(f) == ici.as_ref() { "   (en cours)" } else { "" });
        }
        t += &format!(concat!(
            "\nN : nouvelle partie ou session, même monde ou même source\n",
            "V : reprendre la vie de quelqu'un (une partie seulement)\n",
            "F5 : sauver maintenant\nF6 : exporter la sauvegarde en cours\n",
            "F8 : sauvegarde automatique, {}\nF10 : changer de rendu\n",
            "F7 : l'écran de départ\nF9 ou Échap : revenir au jeu\n\n",
        ), if self.auto { "active" } else { "coupée" });
        t += &format!("Pour importer une partie ou une session, dépose son fichier .{EXTENSION} ou .{}\ndans {}", session::EXTENSION, self.dossier.display());
        if let Some((a, _)) = &self.avis { t += &format!("\n\n{a}"); }
        self.vies.clear();
        self.menu = Some(t);
    }

    /// Ceux dont on peut reprendre la vie, au jour où commence la partie. Une session importée ne prête pas ses vies.
    fn ecrire_vies(&mut self) {
        let Some(d) = self.sauvegarde.as_ref().and_then(|s| s.depart()) else { return };
        let w = Depart::monde(d.graine, d.annees);
        let mut t = String::from("LA VIE D'UN AUTRE\n\n");
        self.vies = vies_a_prendre(&w);
        for (i, (_, v)) in self.vies.iter().enumerate() { t += &format!("{} : {v}\n\n", i + 1); }
        t += if self.vies.is_empty() { "Personne, dans ce monde, n'a une vie à céder.\n\nÉchap : revenir au jeu" } else { "Un chiffre commence une nouvelle partie.\nÉchap : revenir au jeu" };
        self.menu = Some(t);
    }
}

/// Les touches de sauvegarde, et le menu quand il est ouvert.
pub fn choisir(mut c: ResMut<Coffre>, p: Res<Jeu>, veille: Option<Res<crate::accueil::Veille>>, t: Res<ButtonInput<KeyCode>>, mut fin: MessageWriter<AppExit>) {
    c.vient_de_fermer = false;
    // Sur une photo, il n'y a pas de fichier : on ne fait que regarder le menu.
    if c.sauvegarde.is_none() { if t.just_pressed(KeyCode::F9) { c.ecrire_menu(); } return; }
    let mut change = false;
    if t.just_pressed(KeyCode::F5) && c.sauver(&p.b) {
        let genre = c.sauvegarde.as_ref().unwrap().genre();
        c.dire(if genre == "Session" { "Session sauvegardée.".into() } else { "Partie sauvegardée.".into() });
        change = true;
    }
    if t.just_pressed(KeyCode::F6) && c.sauver(&p.b) {
        let s = c.sauvegarde.as_ref().unwrap();
        let de = s.chemin().to_path_buf();
        let dossier = c.dossier.join("exports");
        let vers = dossier.join(format!("{}-{}.{}", de.file_stem().unwrap_or_default().to_string_lossy(), p.b.tic, s.extension()));
        let r = std::fs::create_dir_all(&dossier).map_err(|e| e.to_string()).and_then(|()| s.exporter_vers(&vers));
        c.dire(match r { Ok(()) => format!("Exportée dans\n{}", vers.display()), Err(e) => e });
        change = true;
    }
    if t.just_pressed(KeyCode::F8) {
        c.auto = !c.auto;
        // Le choix vaut aussi pour les prochaines fois.
        let f = c.dossier.join("sans-auto");
        let r = if c.auto { if f.exists() { std::fs::remove_file(&f) } else { Ok(()) } } else { std::fs::write(&f, "") };
        let mot = if c.auto { "Sauvegarde automatique active." } else { "Sauvegarde automatique coupée." };
        c.dire(r.map_or_else(|e| format!("Réglage non retenu : {e}"), |()| mot.into()));
        change = true;
    }
    // Le rendu et l'écran de départ se prennent dans une fenêtre neuve ; la sauvegarde, elle, ne bouge pas.
    let (rendu, accueil) = (t.just_pressed(KeyCode::F10), c.menu.is_some() && t.just_pressed(KeyCode::F7));
    if rendu || accueil {
        if !c.auto && c.sauvegarde.as_ref().is_some_and(|s| s.en_retard(&p.b)) { c.dire("Sauvegarde pas à jour : F5 d'abord.".into()); if c.menu.is_some() { c.ecrire_menu(); } return; }
        if accueil { accueillir(&c.dossier, false); } else {
            Reglages::de(&Options { parties: Some(c.dossier.clone()), ..default() }).retenir_le_rendu(veille.is_none());
            suivre(None, ["--reprendre".into(), c.sauvegarde.as_ref().unwrap().chemin().to_string_lossy().into_owned(), "--parties".into(), c.dossier.to_string_lossy().into_owned()].to_vec());
        }
        fin.write(AppExit::Success);
        return;
    }
    if c.menu.is_none() { if t.just_pressed(KeyCode::F9) { c.ecrire_menu(); } return; }
    if t.just_pressed(KeyCode::F9) || t.just_pressed(KeyCode::Escape) { c.menu = None; c.vient_de_fermer = true; return; }
    let touches = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];
    if t.just_pressed(KeyCode::KeyV) {
        let a_des_vies = c.sauvegarde.as_ref().and_then(|s| s.depart()).is_some();
        if a_des_vies { c.ecrire_vies(); } else { c.dire("Une session importée ne prête pas ses vies : V ne s'y applique pas.".into()); }
        return;
    }
    let ici = c.sauvegarde.as_ref().unwrap();
    let chiffre = touches.into_iter().position(|k| t.just_pressed(k));
    let autre = if !c.vies.is_empty() { chiffre.and_then(|i| c.vies.get(i)).and_then(|v| ici.depart().map(|d| (None, monde(d, ["--qui".into(), v.0.clone()])))) }
        else { chiffre.and_then(|i| c.choix.get(i)).filter(|f| f.0 != ici.chemin()).map(|(f, m)| (m.clone(), vec!["--reprendre".to_string(), f.to_string_lossy().into_owned()])) };
    if let Some((moteur, mut args)) = autre {
        if !c.auto && ici.en_retard(&p.b) { c.dire("Sauvegarde pas à jour : F5 d'abord.".into()); c.ecrire_menu(); return; }
        args.extend(["--parties".into(), c.dossier.to_string_lossy().into_owned()]);
        suivre(moteur, args);
        fin.write(AppExit::Success);
        return;
    }
    if t.just_pressed(KeyCode::KeyN) {
        if !c.auto && ici.en_retard(&p.b) { c.dire("Sauvegarde pas à jour : F5 d'abord.".into()); c.ecrire_menu(); return; }
        match ici.recommencer(&p.b) {
            Ok(mut args) => { args.extend(["--parties".into(), c.dossier.to_string_lossy().into_owned()]); suivre(None, args); fin.write(AppExit::Success); }
            Err(e) => c.dire(e),
        }
        return;
    }
    if change { c.ecrire_menu(); }
}

/// Toutes les dix secondes, et en quittant.
pub fn tenir_a_jour(mut c: ResMut<Coffre>, p: Res<Jeu>, temps: Res<Time>, mut fin: MessageReader<AppExit>) {
    if let Some(a) = &mut c.avis { a.1 -= temps.delta_secs(); if a.1 <= 0.0 { c.avis = None; } }
    let quitte = fin.read().next().is_some();
    c.attente -= temps.delta_secs();
    if c.auto && (quitte || c.attente <= 0.0) { c.attente = RYTHME; c.sauver(&p.b); }
    // La remontée suit le grand monde pas à pas : le pont ne fait rien quand rien n'est nouveau.
    if c.pont.is_some() { c.remonter(&p.b); }
    // Le verrou se lève avec le fichier : la sauvegarde suivante peut être la même.
    if quitte {
        if let Some((a, _)) = &c.avis { eprintln!("{a}"); }
        let pont = c.pont.take();
        if let Some(pont) = &pont { eprintln!("{}", pont.total); }
        c.sauvegarde = None;
    }
}

/// Ce qu'on ouvrira une fois la fenêtre fermée.
pub fn suivre(moteur: Option<PathBuf>, args: Vec<String>) { *SUITE.lock().unwrap() = Some((moteur, args)); }

/// Ouvre la sauvegarde choisie dans le menu, dans une fenêtre neuve.
pub fn relancer() {
    let Some((moteur, args)) = SUITE.lock().unwrap().take() else { return };
    let r = moteur.map_or_else(std::env::current_exe, Ok).and_then(|e| std::process::Command::new(e).args(args).status());
    if let Err(e) = r { eprintln!("Impossible d'ouvrir l'autre partie : {e}"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chronique::bulle::Ordre;

    /// Une version se garde une fois, et ne garde des autres que celles dont une partie ou une session a encore besoin.
    #[test]
    fn les_parties_gardent_leur_version() {
        let d = std::env::temp_dir().join(format!("chronique-versions-{}", std::process::id()));
        std::fs::create_dir_all(versions(&d)).unwrap();
        let partie = |nom: &str, version: &str| std::fs::write(d.join(format!("{nom}.{EXTENSION}")), format!("chronique partie\nversion {version}\ngraine 1\n")).unwrap();
        partie("vieille", "0.3.1 7");
        partie("perdue", "0.2.0 5");
        partie("louche", "../../x.1 7");
        std::fs::write(d.join(format!("vieille-session.{}", session::EXTENSION)), "chronique session\nversion 0.3.1 7 1\nlieu Nulle part\n").unwrap();
        std::fs::write(copie(&d, "0.3-7"), "trois").unwrap();
        std::fs::write(copie(&d, "0.3-7-1"), "trois-session").unwrap();
        std::fs::write(copie(&d, "0.1-2"), "inutile").unwrap();
        let moi = d.join("moi");
        std::fs::write(&moi, "moi-même").unwrap();
        for _ in 0..2 { se_garder(&d, &moi).unwrap(); }
        assert_eq!(std::fs::read_to_string(copie(&d, &nos_regles())).unwrap(), "moi-même");
        assert_eq!(std::fs::read_to_string(copie(&d, &session::nos_regles_session())).unwrap(), "moi-même", "le programme se garde aussi pour ses sessions");
        assert_eq!(moteur_de(&d, "0.3-7"), Some(copie(&d, "0.3-7")));
        assert_eq!(moteur_de(&d, "0.3-7-1"), Some(copie(&d, "0.3-7-1")), "une vieille session retrouve son programme");
        assert!(moteur_de(&d, "0.2-5").is_none() && moteur_de(&d, &nos_regles()).is_none() && moteur_de(&d, &session::nos_regles_session()).is_none() && !copie(&d, "0.1-2").exists());
        assert_eq!(std::fs::read_dir(versions(&d)).unwrap().count(), 4);
        assert_eq!(anciennes(&d).len(), 2, "un nom qui sort du dossier ne se lit pas");
        assert_eq!(session::anciennes_sessions(&d).len(), 1);
        // La vieille partie effacée, sa version s'en va aussi ; la vieille session garde la sienne.
        std::fs::remove_file(d.join(format!("vieille.{EXTENSION}"))).unwrap();
        se_garder(&d, &moi).unwrap();
        assert!(!copie(&d, "0.3-7").exists());
        assert!(copie(&d, "0.3-7-1").exists(), "tant qu'une session en a besoin");
        std::fs::remove_file(d.join(format!("vieille-session.{}", session::EXTENSION))).unwrap();
        se_garder(&d, &moi).unwrap();
        assert!(!copie(&d, "0.3-7-1").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    fn instantane_de_essai(d: &Path) -> PathBuf {
        use chronique::grand::{ames::DEBARQUEMENT, descendre::{FoyerVu, Instantane, PersonneVu}, noms, registre::Vie, Taille};
        std::fs::create_dir_all(d).unwrap();
        let vie = Vie { ne: (DEBARQUEMENT - 30 * 12) as u16, prenom: noms::code(0, false, 1), ..Default::default() };
        let personne = PersonneVu { id: 1, nom: "Bertrand Test".into(), vie, age: 30 };
        let x = Instantane { lieu: 0, nom: "Bourg-test".into(), date: DEBARQUEMENT, graine: 4, taille: Taille::Royaume,
            plan: Default::default(), foyers: vec![FoyerVu { porte: 7, gens: vec![personne], croix: vec![] }] };
        let f = d.join("lieu.chr");
        x.ecrire_fichier(&f).unwrap();
        f
    }

    #[test]
    fn un_instantane_s_ouvre_en_spectateur_sans_ecrire_une_partie() {
        use chronique::grand::noms;
        let d = std::env::temp_dir().join(format!("chronique-instantane-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let f = instantane_de_essai(&d);
        let doss = d.join("parties");
        let o = Options { instantane: Some(f), maximum: Some(1), temoin: true, parties: Some(doss.clone()), mois: Some(1), heure: Some(5), ..Default::default() };
        let (b, mut c) = ouvrir(&o).unwrap();
        assert!(b.temoin && b.w.joueur.is_none());
        assert_eq!(b.w.lieux[b.lieu].nom, "Bourg-test");
        let prenom = noms::prenom(noms::code(0, false, 1));
        assert!(b.w.personnes.iter().any(|p| p.prenom == prenom), "l'habitant du fichier doit etre dans le monde ouvert");
        assert_eq!((b.w.date + 1).rem_euclid(12), 0, "--mois 1 affiche janvier, meme apres le passage de 3 h");
        assert_eq!(b.heure().0, 5, "--heure regle l'heure avant l'image");
        assert!(b.w.lois(0).is_empty(), "{}", b.w.lois(0).join("\n"));
        assert!(c.sauvegarde.is_none() && c.sauver(&b), "un instantane ne devient pas une partie");
        assert!(!doss.exists(), "ni la partie ni son dossier ne doivent etre crees");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn le_grand_monde_s_ouvre_sur_le_lieu_de_l_ame_possedee() {
        let d = std::env::temp_dir().join(format!("chronique-grand-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let doss = d.join("parties");
        let o = Options { grand: true, graine: Some(4), annees: Some(30), parties: Some(doss.clone()), ..Default::default() };
        let (b, mut c) = ouvrir(&o).unwrap();
        // On possède une âme du grand monde : ce n'est pas un témoin, elle est jouée, vivante, adulte.
        let pid = b.moi;
        assert!(!b.temoin && b.w.joue(pid) && b.w.vivant(pid) && b.w.adulte(pid));
        assert!(b.corps.iter().any(|corps| corps.qui == pid), "l'âme possédée a un corps dans la bulle");
        assert!(b.w.lois(0).is_empty(), "{}", b.w.lois(0).join("\n"));
        assert!(c.sauvegarde.is_none() && c.sauver(&b), "une fenêtre éphémère ne devient pas une partie");
        assert!(!doss.exists(), "ni la partie ni son dossier ne doivent etre crees");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn le_grand_monde_remonte_les_actes_joues_au_registre() {
        let d = std::env::temp_dir().join(format!("chronique-grand-remontee-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let doss = d.join("parties");
        let o = Options { grand: true, graine: Some(4), annees: Some(30), parties: Some(doss.clone()), maximum: Some(60), ..Default::default() };
        let (mut b, mut c) = ouvrir(&o).unwrap();
        assert!(c.pont.is_some(), "--grand doit garder le grand monde ouvert à côté de la bulle");
        // On vit une année dans la bulle : son petit monde produit ses événements.
        b.ordonner(Ordre::Attendre);
        for _ in 0..2000 { b.tic(); }
        let evts = b.w.evts.len();
        assert!(evts > 0, "une année de vie doit produire des événements");
        let avant = c.incarnation.as_ref().unwrap().terre.evts.len();
        let r = c.remonter(&b).unwrap();
        assert_eq!(r.inscrits + r.refuses + r.sans_acteur, evts, "chaque événement est compté une fois");
        assert_eq!(c.incarnation.as_ref().unwrap().terre.evts.len(), avant + r.inscrits, "les inscrits entrent au grand registre");
        assert_eq!(c.pont.as_ref().unwrap().depuis, evts);
        // Le passage suivant ne refait rien : le curseur a avancé.
        assert_eq!(c.remonter(&b).unwrap(), chronique::retour::Remontee::default());
        // Ce que la remontée n'a pas inscrit est refusé ou sans acteur, jamais inventé.
        assert_eq!(c.pont.as_ref().unwrap().total, r);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn le_grand_monde_avance_au_temps_reel_de_la_boucle() {
        let d = std::env::temp_dir().join(format!("chronique-grand-temps-reel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let doss = d.join("parties");
        let o = Options { grand: true, graine: Some(4), annees: Some(30), parties: Some(doss.clone()), maximum: Some(60), ..Default::default() };
        let (mut b, mut c) = ouvrir(&o).unwrap();
        assert!(c.incarnation.is_some(), "--grand, l'incarnation porte le grand monde");
        assert_eq!(c.incarnation.as_ref().unwrap().terre.rythme, chronique::grand::RYTHME_DEFAUT, "le monde vit à son rythme choisi");
        let date = c.incarnation.as_ref().unwrap().terre.date;
        // La boucle du jeu frappe à vingt tics par seconde : un tic fait 50 ms de temps réel.
        let pas = 1.0 / chronique::bulle::TICS_PAR_SECONDE as f32;
        for i in 0..19 { assert!(c.grand_temps_reel(pas).is_none(), "tic {i} : rien avant l'année"); }
        assert_eq!(c.incarnation.as_ref().unwrap().terre.date, date, "rien ne change avant l'année entière");
        let mot = c.grand_temps_reel(pas).expect("le vingtième tic achève l'an à un an par seconde réelle");
        assert!(mot.contains("s'achève"), "le mot dit l'année écoulée : {mot}");
        assert_eq!(c.incarnation.as_ref().unwrap().terre.date, date + 12);
        // L'année vécue en temps réel s'inscrit dans les ordres, comme un attendre du terminal.
        let inc = c.incarnation.as_ref().unwrap();
        assert!(inc.ordres.iter().any(|o| matches!(o, chronique::incarnation::OrdreGrand::Attendre)));
        // Et le pont continue de remonter ce qui arrive dans la bulle.
        b.ordonner(Ordre::Attendre);
        for _ in 0..2000 { b.tic(); }
        let r = c.remonter(&b).unwrap();
        assert!(r.inscrits + r.refuses + r.sans_acteur > 0, "la bulle produit des événements à remonter");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn un_instantane_peut_etre_habite_sans_ecrire_une_partie() {
        use chronique::grand::noms;
        let d = std::env::temp_dir().join(format!("chronique-instantane-jouer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let f = instantane_de_essai(&d);
        let doss = d.join("parties");
        let o = Options { instantane: Some(f), maximum: Some(1), qui: Some("bertrand test".into()), parties: Some(doss.clone()), mois: Some(1), heure: Some(5), ..Default::default() };
        let (b, mut c) = ouvrir(&o).unwrap();
        let pid = b.moi;
        assert!(!b.temoin && b.w.joue(pid) && b.w.vivant(pid) && b.w.adulte(pid));
        let prenom = noms::prenom(noms::code(0, false, 1));
        assert_eq!(b.w.personnes[pid].prenom, prenom, "c'est bien la personne du fichier qui est jouée");
        assert!(b.corps.iter().any(|corps| corps.qui == pid));
        assert_eq!((b.w.date + 1).rem_euclid(12), 0, "--mois fonctionne aussi dans une vie importée");
        assert_eq!(b.heure().0, 5);
        assert!(b.w.lois(0).is_empty(), "{}", b.w.lois(0).join("\n"));
        assert!(c.sauvegarde.is_none() && c.sauver(&b), "jouer un instantané ne devient pas une partie");
        assert!(!doss.exists(), "ni la partie ni son dossier ne doivent être créés");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn une_session_se_recommence_de_sa_propre_source_sans_fichier_temporaire() {
        let d = std::env::temp_dir().join(format!("chronique-session-neuve-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let f = instantane_de_essai(&d);
        let doss = d.join("parties");
        let o = Options { instantane: Some(f), session: true, maximum: Some(1), qui: Some("#1".into()), parties: Some(doss.clone()), ..Default::default() };
        let (b, c) = ouvrir(&o).unwrap();
        let chemin = match &c.sauvegarde { Some(Sauvegarde::Session(s)) => s.chemin.clone(), _ => panic!("--session doit ouvrir une session durable") };
        let empreinte = b.empreinte();
        // N dans le menu : les arguments ne passent par aucun fichier temporaire.
        let args = c.sauvegarde.as_ref().unwrap().recommencer(&b).unwrap();
        assert_eq!(args, vec!["--session-de".to_string(), chemin.to_string_lossy().into_owned()]);
        drop(c);
        // Et ces arguments ouvrent une session neuve, à côté, sur le même monde de départ.
        let o2 = Options { session_de: Some(chemin.clone()), parties: Some(doss.clone()), ..Default::default() };
        let (b2, c2) = ouvrir(&o2).unwrap();
        assert_eq!(b2.empreinte(), empreinte, "même source, même monde de départ");
        match &c2.sauvegarde { Some(Sauvegarde::Session(s2)) => assert!(s2.chemin != chemin, "une session neuve, à côté de l'ancienne"), _ => panic!("--session-de doit ouvrir une session durable") }
        drop(c2);
        assert_eq!(session::sessions(&doss).len(), 2);
        assert!(parties(&doss).is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn un_instantane_illisible_dit_quel_fichier_est_refuse() {
        let d = std::env::temp_dir().join(format!("chronique-instantane-illisible-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("mauvais.chr");
        std::fs::write(&f, "rien a voir").unwrap();
        let Err(e) = ouvrir(&Options { instantane: Some(f), ..Default::default() }) else { panic!("ce fichier doit etre refuse") };
        assert!(e.contains("Impossible d'ouvrir") && e.contains("instantané Chronique lisible"), "{e}");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn une_session_durable_se_rouvre_meme_sans_le_chr_d_origine() {
        let d = std::env::temp_dir().join(format!("chronique-session-durable-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let f = instantane_de_essai(&d);
        let doss = d.join("parties");
        let o = Options { instantane: Some(f.clone()), session: true, maximum: Some(1), qui: Some("bertrand test".into()), parties: Some(doss.clone()), ..Default::default() };
        let (mut b, mut c) = ouvrir(&o).unwrap();
        let chemin = match &c.sauvegarde { Some(Sauvegarde::Session(s)) => s.chemin.clone(), _ => panic!("--session doit ouvrir une session durable") };
        assert!(chemin.extension().is_some_and(|e| e == session::EXTENSION));
        assert!(!b.temoin && b.w.joue(b.moi));
        // On joue, et la sauvegarde — celle que tenir_a_jour fait toutes les dix secondes et en quittant — ajoute au fichier.
        b.ordonner(Ordre::Attendre);
        for _ in 0..2000 { b.tic(); }
        assert!(c.sauver(&b));
        let (empreinte, taille) = (b.empreinte(), std::fs::metadata(&chemin).unwrap().len());
        drop(c);
        // Le .chr d'origine disparaît : la session l'embarque.
        std::fs::remove_file(&f).unwrap();
        let o2 = Options { reprendre: Some(chemin.clone()), parties: Some(doss.clone()), ..Default::default() };
        let (b2, c2) = ouvrir(&o2).unwrap();
        assert_eq!(b2.empreinte(), empreinte, "la session se rouvre à l'identique");
        // Le verrou : une seconde ouverture pendant qu'elle est ouverte est refusée.
        assert!(ouvrir(&o2).is_err_and(|e| e.contains("déjà ouverte")));
        drop(c2);
        // Rien n'a écrit de .partie, et le fichier n'a pas rétréci.
        assert!(parties(&doss).is_empty());
        assert!(std::fs::metadata(&chemin).unwrap().len() >= taille);
        // Le mode éphémère, lui, n'écrit toujours rien.
        let f2 = instantane_de_essai(&d);
        let o3 = Options { instantane: Some(f2), maximum: Some(1), qui: Some("bertrand test".into()), parties: Some(doss.clone()), ..Default::default() };
        let (_b3, c3) = ouvrir(&o3).unwrap();
        assert!(c3.sauvegarde.is_none(), "sans --session, pas de fichier");
        drop(c3);
        let nb_sessions = std::fs::read_dir(&doss).unwrap().filter(|f| f.as_ref().map(|f| f.path().extension().is_some_and(|e| e == session::EXTENSION)).unwrap_or(false)).count();
        assert_eq!(nb_sessions, 1, "seule la session demandée a été écrite");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
