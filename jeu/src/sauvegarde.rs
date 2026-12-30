//! Les parties, vues du jeu : laquelle ouvrir, quand sauver, et le menu. Le format est dans `chronique::bulle::partie`.

use crate::{accueil::{accueillir, Reglages}, Options, Partie as Jeu};
use bevy::prelude::*;
use chronique::{bulle::{partie::*, Bulle, JOUR}, export::Plume, modele::Monde, sim::destins::Destin};
use std::{path::{Path, PathBuf}, sync::{atomic::{AtomicU64, Ordering}, Mutex}};

/// Secondes entre deux sauvegardes automatiques.
const RYTHME: f32 = 10.0;
/// La partie à ouvrir une fois la fenêtre fermée.
static SUITE: Mutex<Option<(Option<PathBuf>, Vec<String>)>> = Mutex::new(None);

#[derive(Resource)]
pub struct Coffre {
    dossier: PathBuf,
    partie: Option<Partie>,
    auto: bool,
    attente: f32,
    /// Un mot à l'écran, et le temps qu'il lui reste.
    avis: Option<(String, f32)>,
    pub menu: Option<String>,
    /// Les parties du menu, et le programme qui les ouvre quand ce n'est pas celui-ci.
    choix: Vec<(PathBuf, Option<PathBuf>)>,
    /// Les vies à reprendre, quand le menu les montre : le nom, et ce qu'on en dit.
    vies: Vec<(String, String)>,
    /// La touche qui ferme le menu ne doit rien faire d'autre.
    pub vient_de_fermer: bool,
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
    parties(dossier).into_iter().map(|x| (x.0, None)).chain(avant).take(9).collect()
}
/// Le nom d'une partie, et la version qui l'ouvre si ce n'est pas la nôtre.
pub fn etiquette(f: &Path, ancienne: bool) -> String {
    let nom = f.file_stem().map_or(String::new(), |n| n.to_string_lossy().into_owned());
    let version = regles_de(f).filter(|_| ancienne).map_or(String::new(), |r| format!("   (version {})", r.split('-').next().unwrap_or_default()));
    nom + &version
}
/// Ceux dont on peut prendre la vie : leur nom, et ce qu'on en dit.
pub fn vies_a_prendre(w: &Monde) -> Vec<(String, String)> {
    let pl = Plume::new(w);
    w.sorts().into_iter().map(|s| (w.nom(s.qui), format!("{}, {}\n{}", w.nom(s.qui), s.destin.nom(w.femme(s.qui)).to_lowercase(), pl.texte(&w.conter(s), false)))).collect()
}

// ---------- Les parties d'avant ----------

/// Une partie se rejoue ordre par ordre : elle a besoin des règles qui l'ont vue naître. Chaque version laisse donc une copie d'elle-même à côté des parties, et c'est elle qui rouvre les siennes.
fn versions(dossier: &Path) -> PathBuf { dossier.join("versions") }
/// Le nom d'une copie : `jeu-0.19-23`, et `.exe` là où il le faut.
fn copie(dossier: &Path, regles: &str) -> PathBuf { versions(dossier).join(format!("jeu-{regles}{}", std::env::consts::EXE_SUFFIX)) }
/// Le programme qui sait ouvrir cette partie, si ce n'est pas nous et s'il est là.
fn moteur_de(dossier: &Path, regles: &str) -> Option<PathBuf> { Some(copie(dossier, regles)).filter(|c| regles != nos_regles() && c.is_file()) }

/// Se copie dans le dossier, et retire les copies dont plus aucune partie n'a besoin.
fn se_garder(dossier: &Path, moi: &Path) -> std::io::Result<()> {
    let (la, ici) = (versions(dossier), copie(dossier, &nos_regles()));
    std::fs::create_dir_all(&la)?;
    let taille = |f: &Path| std::fs::metadata(f).map(|m| m.len()).ok();
    if moi.canonicalize()? != ici.canonicalize().unwrap_or_default() && taille(moi) != taille(&ici) {
        // Une copie interrompue ne doit pas passer pour un programme.
        let essai = la.join(format!("en-cours-{}", std::process::id()));
        let r = std::fs::copy(moi, &essai).and_then(|_| std::fs::rename(&essai, &ici));
        if r.is_err() { let _ = std::fs::remove_file(&essai); }
        r?;
    }
    let utiles: Vec<PathBuf> = anciennes(dossier).iter().map(|(_, r)| copie(dossier, r)).chain([ici]).collect();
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

/// Combien de fois l'attente jusqu'à cette heure franchit 3 h, où une bulle simule un mois.
fn mois_franchis_en_attendant(heure: u64) -> i32 {
    debug_assert!(heure < 24);
    let l_heure = |tic: u64| tic % JOUR * 1440 / JOUR / 60;
    let trois_heures = 3 * (JOUR / 24);
    let (mut tic, mut n) = (Bulle::OUVERTURE, 0);
    while l_heure(tic) != heure {
        tic += 1;
        if tic % JOUR == trois_heures { n += 1; }
    }
    n
}

pub fn ouvrir(o: &Options) -> Result<(Bulle, Coffre), String> {
    let dossier = dossier_des_parties(o);
    let auto = !o.sans_auto && !dossier.join("sans-auto").exists();
    let coffre = |partie| Coffre { dossier: dossier.clone(), partie, auto, attente: RYTHME, avis: None, menu: None, choix: vec![], vies: vec![], vient_de_fermer: false };
    // Sans précision, le monde 1 après cinquante ans.
    let depart = || -> Result<Depart, String> {
        let (graine, annees) = (o.graine.unwrap_or(1), o.annees.unwrap_or(50));
        let w = Depart::monde(graine, annees);
        let qui = vie_de(&w, o)?;
        Ok(Depart { graine, annees, lieu: qui.map_or_else(|| lieu_de(&w, &o.lieu), |q| Ok(w.personnes[q].lieu))?, qui, temoin: o.temoin })
    };
    let patienter = |b: &mut Bulle| if let Some(h) = o.heure { while b.heure().0 != h { b.tic(); } };
    // Un instantané est relu et traduit à chaque ouverture : il n'y a aucune partie à reprendre ni à écrire.
    if let Some(f) = &o.instantane {
        eprintln!("Traduction de {}…", f.display());
        let maximum = o.maximum.unwrap_or(chronique::traduire::MAXIMUM_DEFAUT);
        let (mut t, pid) = match &o.qui {
            Some(qui) => chronique::traduire::lire_et_traduire_pour_jouer(f, maximum, qui).map(|(t, pid)| (t, Some(pid))),
            None => chronique::traduire::lire_et_traduire(f, maximum).map(|t| (t, None)),
        }.map_err(|e| format!("Impossible d'ouvrir {} : {e}", f.display()))?;
        eprintln!("{}", t.resume());
        if let Some(m) = o.mois {
            // Comme pour une photo ordinaire, --mois désigne le mois affiché (date + 1), pas le dernier mois simulé.
            // L'attente jusqu'à une heure matinale peut elle-même franchir 3 h et simuler un mois : on le retranche d'avance.
            let franchis = o.heure.map_or(0, mois_franchis_en_attendant);
            let mois = (t.monde.date + 1).rem_euclid(12);
            t.monde.avancer((m as i32 - 1 - franchis - mois).rem_euclid(12));
        }
        let fautes = t.monde.lois(0);
        if !fautes.is_empty() { return Err(format!("Le monde traduit n'est pas valide : {}", fautes.join(" | "))); }
        if let Some(pid) = pid {
            if !t.monde.vivant(pid) {
                return Err(format!("La personne choisie dans {} est morte pendant le réglage du mois : choisis une autre personne ou un autre mois.", f.display()));
            }
            if !t.monde.vie_libre(pid) {
                return Err(format!("La vie choisie dans {} n'est plus libre après le réglage du mois : choisis une autre personne ou un autre mois.", f.display()));
            }
        }
        if let Some(pid) = pid && let Some(p) = t.personnes.iter().find(|p| p.pid == pid) {
            eprintln!("Vie choisie : {} (#{}), {} ans, porte {}. Session sans sauvegarde.", p.nom, p.aid, t.monde.age(pid), p.porte);
        }
        let mut b = match pid {
            Some(pid) => Bulle::dans_la_peau(t.monde, pid),
            None => Bulle::regarder(t.monde, t.lieu)
                .ok_or_else(|| format!("« {} » n'a pas de mort sans maison pour servir de témoin.", f.display()))?,
        };
        patienter(&mut b);
        if let Some(m) = o.mois {
            let (voulu, obtenu) = ((m as i32 - 1).rem_euclid(12), (b.w.date + 1).rem_euclid(12));
            if obtenu != voulu { return Err(format!("Le mois demandé n'a pas tenu après l'attente : mois {} au lieu de {}.", obtenu + 1, voulu + 1)); }
        }
        let fautes = b.w.lois(0);
        if !fautes.is_empty() { return Err(format!("Le monde traduit n'est plus valide après l'attente : {}", fautes.join(" | "))); }
        return Ok((b, coffre(None)));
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
        Some(importer(f, &dossier, &mut progres)?)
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
        exporter(&de, vers)?;
        println!("{} copiée dans {}.", de.display(), vers.display());
        std::process::exit(0);
    }
    let (partie, b) = match connue {
        Some(f) => {
            if let Some(e) = regles_de(&f).and_then(|r| moteur_de(&dossier, &r)) {
                eprintln!("Cette partie s'ouvre avec la version qui l'a faite…");
                let r = std::process::Command::new(&e).args(std::env::args_os().skip(1)).status().map_err(|x| format!("Impossible de lancer {} : {x}", e.display()))?;
                std::process::exit(r.code().unwrap_or(1));
            }
            eprintln!("Reprise de {}…", f.display());
            let (p, mut b) = Partie::reprendre(&f, &mut progres).map_err(|e| format!("{e}\n--nouvelle recommence, sans toucher à cette partie."))?;
            // Pour une image, on attend l'heure voulue ; la partie n'en saura rien.
            if o.photo.is_some() { patienter(&mut b); return Ok((b, coffre(None))); }
            (p, b)
        }
        None => { let (p, mut b) = Partie::commencer(&dossier, depart()?)?; patienter(&mut b); (p, b) }
    };
    eprintln!("Partie : {}", partie.chemin.display());
    // Pas pendant qu'on développe : le programme y pèse dix fois plus, et change toutes les heures.
    if !cfg!(debug_assertions) {
        let dossier = dossier.clone();
        std::thread::spawn(move || if let Err(e) = std::env::current_exe().and_then(|moi| se_garder(&dossier, &moi)) { eprintln!("Cette version n'a pas pu se garder pour plus tard : {e}"); });
    }
    Ok((b, coffre(Some(partie))))
}

impl Coffre {
    pub fn dire(&mut self, t: String) { self.avis = Some((t, 5.0)); }

    fn sauver(&mut self, b: &Bulle) -> bool {
        let Some(p) = &mut self.partie else { return true };
        match p.sauver(b) { Ok(_) => true, Err(e) => { self.dire(e); false } }
    }

    /// Ce que le coin de l'écran dit de la sauvegarde.
    pub fn etat(&self, b: &Bulle) -> String {
        if let Some((t, _)) = &self.avis { return format!("\n{t}"); }
        match &self.partie { Some(p) if !self.auto => format!("\nSauvegarde auto coupée{}", if p.en_retard(b) { " — F5 : sauver" } else { "" }), _ => String::new() }
    }

    /// Combien de chiffres répondent dans le menu, et si ce sont des vies plutôt que des parties.
    pub fn nombre(&self) -> (usize, bool) { if self.vies.is_empty() { (self.choix.len(), false) } else { (self.vies.len(), true) } }

    fn ecrire_menu(&mut self) {
        let ici = self.partie.as_ref().map(|p| p.chemin.clone());
        let mut t = String::from("PARTIES\n\n");
        self.choix = toutes(&self.dossier);
        for (i, (f, m)) in self.choix.iter().enumerate() {
            t += &format!("{} : {}{}\n", i + 1, etiquette(f, m.is_some()), if Some(f) == ici.as_ref() { "   (en cours)" } else { "" });
        }
        t += &format!("\nN : nouvelle partie, dans le même monde\nV : reprendre la vie de quelqu'un de ce monde\nF5 : sauver maintenant\nF6 : exporter la partie en cours\nF8 : sauvegarde automatique, {}\nF10 : changer de rendu\nF7 : l'écran de départ\nF9 ou Échap : revenir au jeu\n\n", if self.auto { "active" } else { "coupée" });
        t += &format!("Pour importer une partie, dépose son fichier .{EXTENSION} dans\n{}", self.dossier.display());
        if let Some((a, _)) = &self.avis { t += &format!("\n\n{a}"); }
        self.vies.clear();
        self.menu = Some(t);
    }

    /// Ceux dont on peut reprendre la vie, au jour où commence la partie.
    fn ecrire_vies(&mut self) {
        let Some(d) = self.partie.as_ref().map(|p| &p.depart) else { return };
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
    if c.partie.is_none() { if t.just_pressed(KeyCode::F9) { c.ecrire_menu(); } return; }
    let mut change = false;
    if t.just_pressed(KeyCode::F5) && c.sauver(&p.b) { c.dire("Partie sauvegardée.".into()); change = true; }
    if t.just_pressed(KeyCode::F6) && c.sauver(&p.b) {
        let de = c.partie.as_ref().unwrap().chemin.clone();
        let dossier = c.dossier.join("exports");
        let vers = dossier.join(format!("{}-{}.{EXTENSION}", de.file_stem().unwrap_or_default().to_string_lossy(), p.b.tic));
        let r = std::fs::create_dir_all(&dossier).map_err(|e| e.to_string()).and_then(|()| exporter(&de, &vers));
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
    // Le rendu et l'écran de départ se prennent dans une fenêtre neuve ; la partie, elle, ne bouge pas.
    let (rendu, accueil) = (t.just_pressed(KeyCode::F10), c.menu.is_some() && t.just_pressed(KeyCode::F7));
    if rendu || accueil {
        if !c.auto && c.partie.as_ref().is_some_and(|q| q.en_retard(&p.b)) { c.dire("Cette partie n'est pas sauvegardée : F5 d'abord.".into()); if c.menu.is_some() { c.ecrire_menu(); } return; }
        if accueil { accueillir(&c.dossier, false); } else {
            Reglages::de(&Options { parties: Some(c.dossier.clone()), ..default() }).retenir_le_rendu(veille.is_none());
            suivre(None, ["--reprendre".into(), c.partie.as_ref().unwrap().chemin.to_string_lossy().into_owned(), "--parties".into(), c.dossier.to_string_lossy().into_owned()].to_vec());
        }
        fin.write(AppExit::Success);
        return;
    }
    if c.menu.is_none() { if t.just_pressed(KeyCode::F9) { c.ecrire_menu(); } return; }
    if t.just_pressed(KeyCode::F9) || t.just_pressed(KeyCode::Escape) { c.menu = None; c.vient_de_fermer = true; return; }
    let touches = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];
    if t.just_pressed(KeyCode::KeyV) { c.ecrire_vies(); return; }
    let ici = c.partie.as_ref().unwrap();
    let monde = |v: [String; 2]| [vec!["--nouvelle".to_string(), "--graine".into(), ici.depart.graine.to_string(), "--annees".into(), ici.depart.annees.to_string()], v.to_vec()].concat();
    let chiffre = touches.into_iter().position(|k| t.just_pressed(k));
    let autre = if !c.vies.is_empty() { chiffre.and_then(|i| c.vies.get(i)).map(|v| (None, monde(["--qui".into(), v.0.clone()]))) }
        else { chiffre.and_then(|i| c.choix.get(i)).filter(|f| f.0 != ici.chemin).map(|(f, m)| (m.clone(), vec!["--reprendre".to_string(), f.to_string_lossy().into_owned()])) };
    let neuve = t.just_pressed(KeyCode::KeyN).then(|| (None, monde(["--lieu".into(), p.b.w.lieux[ici.depart.lieu].nom.clone()])));
    if let Some((moteur, mut args)) = autre.or(neuve) {
        if !c.auto && ici.en_retard(&p.b) { c.dire("Cette partie n'est pas sauvegardée : F5 d'abord.".into()); c.ecrire_menu(); return; }
        args.extend(["--parties".into(), c.dossier.to_string_lossy().into_owned()]);
        suivre(moteur, args);
        fin.write(AppExit::Success);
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
    // Le verrou se lève avec le fichier : la partie suivante peut être la même.
    if quitte { if let Some((a, _)) = &c.avis { eprintln!("{a}"); } c.partie = None; }
}

/// Ce qu'on ouvrira une fois la fenêtre fermée.
pub fn suivre(moteur: Option<PathBuf>, args: Vec<String>) { *SUITE.lock().unwrap() = Some((moteur, args)); }

/// Ouvre la partie choisie dans le menu, dans une fenêtre neuve.
pub fn relancer() {
    let Some((moteur, args)) = SUITE.lock().unwrap().take() else { return };
    let r = moteur.map_or_else(std::env::current_exe, Ok).and_then(|e| std::process::Command::new(e).args(args).status());
    if let Err(e) = r { eprintln!("Impossible d'ouvrir l'autre partie : {e}"); }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une version se garde une fois, et ne garde des autres que celles dont une partie a encore besoin.
    #[test]
    fn les_parties_gardent_leur_version() {
        let d = std::env::temp_dir().join(format!("chronique-versions-{}", std::process::id()));
        std::fs::create_dir_all(versions(&d)).unwrap();
        let partie = |nom: &str, version: &str| std::fs::write(d.join(format!("{nom}.{EXTENSION}")), format!("chronique partie\nversion {version}\ngraine 1\n")).unwrap();
        partie("vieille", "0.3.1 7");
        partie("perdue", "0.2.0 5");
        partie("louche", "../../x.1 7");
        std::fs::write(copie(&d, "0.3-7"), "trois").unwrap();
        std::fs::write(copie(&d, "0.1-2"), "inutile").unwrap();
        let moi = d.join("moi");
        std::fs::write(&moi, "moi-même").unwrap();
        for _ in 0..2 { se_garder(&d, &moi).unwrap(); }
        assert_eq!(std::fs::read_to_string(copie(&d, &nos_regles())).unwrap(), "moi-même");
        assert_eq!(moteur_de(&d, "0.3-7"), Some(copie(&d, "0.3-7")));
        assert!(moteur_de(&d, "0.2-5").is_none() && moteur_de(&d, &nos_regles()).is_none() && !copie(&d, "0.1-2").exists());
        assert_eq!(std::fs::read_dir(versions(&d)).unwrap().count(), 2);
        assert_eq!(anciennes(&d).len(), 2, "un nom qui sort du dossier ne se lit pas");
        // La vieille partie effacée, sa version s'en va aussi.
        std::fs::remove_file(d.join(format!("vieille.{EXTENSION}"))).unwrap();
        se_garder(&d, &moi).unwrap();
        assert!(!copie(&d, "0.3-7").exists());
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
    fn l_attente_ne_franchit_un_mois_qu_en_passant_par_trois_heures() {
        for (heure, mois) in [(0, 0), (2, 0), (3, 1), (5, 1), (7, 1), (8, 0), (15, 0), (22, 0)] {
            assert_eq!(mois_franchis_en_attendant(heure), mois, "{heure} h");
        }
    }

    #[test]
    fn un_instantane_s_ouvre_en_spectateur_sans_ecrire_une_partie() {
        use chronique::grand::noms;
        let d = std::env::temp_dir().join(format!("chronique-instantane-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let f = instantane_de_essai(&d);
        let parties = d.join("parties");
        let o = Options { instantane: Some(f), maximum: Some(1), temoin: true, parties: Some(parties.clone()), mois: Some(1), heure: Some(5), ..Default::default() };
        let (b, mut c) = ouvrir(&o).unwrap();
        assert!(b.temoin && b.w.joueur.is_none());
        assert_eq!(b.w.lieux[b.lieu].nom, "Bourg-test");
        let prenom = noms::prenom(noms::code(0, false, 1));
        assert!(b.w.personnes.iter().any(|p| p.prenom == prenom), "l'habitant du fichier doit etre dans le monde ouvert");
        assert_eq!((b.w.date + 1).rem_euclid(12), 0, "--mois 1 affiche janvier, meme apres le passage de 3 h");
        assert_eq!(b.heure().0, 5, "--heure regle l'heure avant l'image");
        assert!(b.w.lois(0).is_empty(), "{}", b.w.lois(0).join("\n"));
        assert!(c.partie.is_none() && c.sauver(&b), "un instantane ne devient pas une partie");
        assert!(!parties.exists(), "ni la partie ni son dossier ne doivent etre crees");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn un_instantane_peut_etre_habite_sans_ecrire_une_partie() {
        use chronique::grand::noms;
        let d = std::env::temp_dir().join(format!("chronique-instantane-jouer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let f = instantane_de_essai(&d);
        let parties = d.join("parties");
        let o = Options { instantane: Some(f), maximum: Some(1), qui: Some("bertrand test".into()), parties: Some(parties.clone()), mois: Some(1), heure: Some(5), ..Default::default() };
        let (b, mut c) = ouvrir(&o).unwrap();
        let pid = b.moi;
        assert!(!b.temoin && b.w.joue(pid) && b.w.vivant(pid) && b.w.adulte(pid));
        let prenom = noms::prenom(noms::code(0, false, 1));
        assert_eq!(b.w.personnes[pid].prenom, prenom, "c'est bien la personne du fichier qui est jouée");
        assert!(b.corps.iter().any(|corps| corps.qui == pid));
        assert_eq!((b.w.date + 1).rem_euclid(12), 0, "--mois fonctionne aussi dans une vie importée");
        assert_eq!(b.heure().0, 5);
        assert!(b.w.lois(0).is_empty(), "{}", b.w.lois(0).join("\n"));
        assert!(c.partie.is_none() && c.sauver(&b), "jouer un instantané ne devient pas une partie");
        assert!(!parties.exists(), "ni la partie ni son dossier ne doivent être créés");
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
}
