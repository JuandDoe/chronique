//! L'écran de départ : reprendre, commencer, choisir sa vie, régler. La partie s'ouvre dans la même fenêtre, et rien du jeu ne tourne avant.

use super::*;
use bevy::{ecs::schedule::ScheduleLabel, render::renderer::RenderAdapterInfo, ui::UiScale, window::{CursorIcon, MonitorSelection, WindowMode}};
use frontispice::{ecrire, mise, Colonne, Mise, Page, Planches};
use std::{path::Path, sync::{mpsc::{channel, Receiver}, Mutex}, time::{SystemTime, UNIX_EPOCH}};

/// Ce qui se prépare une seule fois, quand la partie est là.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Lever;

/// Une partie prête, que `recevoir` met en place.
#[derive(Resource, Default)]
pub struct Arrivee(pub Option<(Bulle, Coffre)>);

// ---------- Les réglages ----------

/// Ce que l'on retient d'une fois sur l'autre : un petit fichier par réglage, à côté des parties.
pub struct Reglages { dossier: PathBuf }
impl Reglages {
    pub fn de(o: &Options) -> Self { Reglages { dossier: dossier_des_parties(o) } }
    fn lire(&self, nom: &str) -> Option<String> { std::fs::read_to_string(self.dossier.join(nom)).ok() }
    fn ecrire(&self, nom: &str, quoi: Option<&str>) {
        let f = self.dossier.join(nom);
        let r = match quoi { Some(t) => std::fs::create_dir_all(&self.dossier).and_then(|()| std::fs::write(&f, t)), None if f.exists() => std::fs::remove_file(&f), None => Ok(()) };
        if let Err(e) = r { eprintln!("Réglage non retenu : {e}"); }
    }
    pub fn plein(&self) -> bool { self.lire("plein-ecran").is_some() }
    fn choisi(&self) -> Option<bool> { self.lire("rendu").map(|t| t.trim() == "pixel") }
    pub fn retenir_le_rendu(&self, pixel: bool) { self.ecrire("rendu", Some(if pixel { "pixel" } else { "simple" })); }
    /// Le rendu de cette fois-ci : celui qu'on demande, sinon celui qu'on a choisi, sinon le beau. S'il n'a jamais fini de s'afficher la dernière fois, on n'insiste pas.
    pub fn rendu(&self, demande: Option<bool>) -> bool {
        if let Some(p) = demande { return p; }
        if self.lire(ESSAI).is_some() { self.ecrire(ESSAI, None); self.retenir_le_rendu(false); eprintln!("Le rendu pixel ne s'est pas affiché la dernière fois : rendu simple. Les réglages permettent de réessayer."); }
        self.choisi().unwrap_or(true)
    }
}
/// Posé avant la première image en pixels, retiré après quelques secondes.
const ESSAI: &str = "rendu-a-l-essai";

/// Surveille le rendu pixel : s'il fait tomber le programme, la prochaine fois sera la bonne ; s'il traîne, on le dit.
#[derive(Resource)]
pub struct Veille { reglages: Reglages, depuis: f32, images: u32, dit: bool }
impl Veille { pub fn de(o: &Options) -> Self { Veille { reglages: Reglages::de(o), depuis: 0.0, images: 0, dit: false } } }

pub fn essayer(v: Res<Veille>) { v.reglages.ecrire(ESSAI, Some("")); }
pub fn veiller(mut v: ResMut<Veille>, mut coffre: ResMut<Coffre>, rideau: Res<Rideau>, temps: Res<Time<Real>>, mut fin: MessageReader<AppExit>, mut sur: Local<bool>) {
    // Derrière le rideau, il n'y a encore rien à juger.
    if rideau.ouvert() == 1.0 { v.depuis += temps.delta_secs(); v.images += 1; }
    if !*sur && (v.depuis > 3.0 || fin.read().next().is_some()) { *sur = true; v.reglages.ecrire(ESSAI, None); (v.depuis, v.images) = (0.0, 0); }
    if *sur && v.depuis > 8.0 {
        if (v.images as f32) < 15.0 * v.depuis && !v.dit { v.dit = true; coffre.dire("L'image peine à suivre. F10 : le rendu simple, plus léger.".into()); }
        (v.depuis, v.images) = (0.0, 0);
    }
}

// ---------- L'écran ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Salle { Titre, Parties, Neuve, Reglages, Attente }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Geste { Aller(Salle), Ouvrir(usize), Partir(usize), Regarder, Graine(i64), Hasard, Annees(i32), Rendu, Auto, Plein, Quitter }
#[derive(Clone, PartialEq, Debug)]
pub struct Ligne { pub mots: String, pub geste: Option<Geste>, pub petit: bool }
impl Ligne {
    /// Une ligne qui se règle, de gauche à droite.
    pub fn regle(&self) -> bool { matches!(self.geste, Some(Geste::Graine(_) | Geste::Annees(_) | Geste::Rendu | Geste::Auto | Geste::Plein)) }
}
fn dit(mots: impl Into<String>) -> Ligne { Ligne { mots: mots.into(), geste: None, petit: true } }
fn fait(mots: impl Into<String>, geste: Geste) -> Ligne { Ligne { mots: mots.into(), geste: Some(geste), petit: false } }

/// Un monde qu'on regarde avant d'y entrer : où l'on arriverait, et les vies à prendre.
struct Apercu { graine: u64, annees: i32, lieu: String, mots: String, vies: Vec<Vie> }
/// Quelqu'un dont on peut prendre la place : son nom, ce qu'il est, ce qu'on en raconte, et comment il est mis.
struct Vie { nom: String, titre: String, mots: String, mise: Mise }

/// Les durées qu'on propose : un monde neuf, ou qui a déjà ses rancunes.
const DUREES: [i32; 5] = [10, 25, 50, 100, 200];

#[derive(Resource)]
pub struct Accueil {
    parties: PathBuf, reglages: Reglages, sans_auto: bool, pixel: bool, force: bool,
    salle: Salle, ici: usize, souris: Vec2, avis: String,
    choix: Vec<(PathBuf, Option<PathBuf>)>,
    graine: u64, duree: usize,
    apercu: Option<Apercu>, regarde: Option<Mutex<Receiver<Apercu>>>, voulu: (u64, i32),
    ouvre: Option<Mutex<Receiver<Result<(Bulle, Coffre), String>>>>, prete: Option<(Bulle, Coffre)>,
    ecrit: Option<(Vec<Ligne>, usize)>,
}

fn au_hasard() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64 / 1000 % 9999 + 1) }

impl Accueil {
    pub fn new(o: &Options, pixel: bool) -> Self {
        let parties = dossier_des_parties(o);
        Accueil { reglages: Reglages::de(o), sans_auto: o.sans_auto, pixel, force: o.pixel.is_some(), salle: o.pose.salle.unwrap_or(Salle::Titre), ici: 0, souris: Vec2::ZERO, avis: String::new(), choix: toutes(&parties), parties,
            graine: o.graine.unwrap_or_else(au_hasard), duree: 2, apercu: None, regarde: None, voulu: (0, 0), ouvre: None, prete: None, ecrit: None }
    }
    fn annees(&self) -> i32 { DUREES[self.duree] }
    /// La vue sur laquelle s'ouvre l'écran.
    pub fn vue(&self) -> usize { self.graine as usize }

    fn lignes(&self) -> Vec<Ligne> {
        let nom = |n: usize| self.choix.get(n).map(|(f, m)| etiquette(f, m.is_some()));
        let mut v = vec![];
        match self.salle {
            Salle::Titre => {
                if let Some(n) = nom(0) { v.push(fait(format!("Reprendre {n}"), Geste::Ouvrir(0))); }
                v.push(fait("Nouvelle partie", Geste::Aller(Salle::Neuve)));
                if self.choix.len() > 1 { v.push(fait("Les autres parties", Geste::Aller(Salle::Parties))); }
                v.push(fait("Réglages", Geste::Aller(Salle::Reglages)));
                v.push(fait("Quitter", Geste::Quitter));
            }
            Salle::Parties => v.extend((0..self.choix.len()).filter_map(|n| Some(fait(nom(n)?, Geste::Ouvrir(n))))),
            Salle::Neuve => {
                v.push(fait(format!("Monde {}", self.graine), Geste::Graine(1)));
                v.push(fait(format!("{} ans d'histoire avant toi", self.annees()), Geste::Annees(1)));
                v.push(fait("Un autre monde, au hasard", Geste::Hasard));
                match self.vu() {
                    None => {}
                    Some(a) => {
                        v.push(fait(format!("Arriver en inconnu à {}", a.lieu), Geste::Partir(0)));
                        v.extend(a.vies.iter().enumerate().map(|(n, q)| fait(format!("Être {}", q.titre), Geste::Partir(n + 1))));
                        v.push(fait("Regarder, sans être personne", Geste::Regarder));
                    }
                }
            }
            Salle::Reglages => {
                let oui = |b: bool| if b { "oui" } else { "non" };
                v.push(fait(format!("Image : {}", if self.pixel { "en volume et en gros pixels" } else { "simple, pour toutes les machines" }), Geste::Rendu));
                v.push(fait(format!("Plein écran : {}", oui(self.reglages.plein())), Geste::Plein));
                v.push(fait(format!("Sauvegarde automatique : {}", oui(!self.parties.join("sans-auto").exists())), Geste::Auto));
                v.push(dit(format!("Tes parties sont dans {}", self.parties.display())));
            }
            Salle::Attente => v.push(dit(match rejouees() { 0 => "Le monde se fait…".into(), n => format!("Ta vie se rejoue : {n} journée{}", if n > 1 { "s" } else { "" }) })),
        }
        if matches!(self.salle, Salle::Parties | Salle::Neuve | Salle::Reglages) { v.push(fait("Retour", Geste::Aller(Salle::Titre))); }
        if !self.avis.is_empty() { v.push(dit(&self.avis)); }
        v
    }

    /// Le monde qu'on demande, s'il est fait.
    fn vu(&self) -> Option<&Apercu> { self.apercu.as_ref().filter(|a| (a.graine, a.annees) == (self.graine, self.annees())) }
    /// Ce qu'il y a à savoir de la ligne qu'on tient : le monde où l'on entrerait, ou celui qu'on deviendrait.
    fn fiche(&self, tenu: Option<Geste>) -> Option<(String, Option<Mise>)> {
        if self.salle != Salle::Neuve { return None; }
        Some(match (self.vu(), tenu) {
            (None, _) => ("Le monde se fait…".into(), None),
            (Some(a), Some(Geste::Partir(n))) if n > 0 => { let q = &a.vies[n - 1]; (q.mots.clone(), Some(q.mise.clone())) }
            (Some(a), Some(Geste::Partir(_))) => (format!("Personne ne t'y connaît, et tu n'as pas une pièce. {}.", a.mots), None),
            (Some(a), Some(Geste::Regarder)) => (format!("Tu passes d'un village à l'autre, et tu suis qui tu veux. Tu pourras entrer dans une vie en cours de route. {}.", a.mots), None),
            (Some(a), Some(Geste::Graine(_))) => (format!("{}. Son numéro se tape aussi.", a.mots), None),
            (Some(a), _) => (format!("{}.", a.mots), None),
        })
    }

    /// Fait le monde demandé sans figer l'écran. Un seul à la fois : on peut en feuilleter vingt.
    fn regarder(&mut self) {
        if let Some(a) = self.regarde.as_ref().and_then(|r| r.lock().unwrap().try_recv().ok()) { self.apercu = Some(a); self.regarde = None; }
        let voulu = (self.graine, self.annees());
        if self.salle != Salle::Neuve || self.regarde.is_some() || self.voulu == voulu { return; }
        self.voulu = voulu;
        let (dire, r) = channel();
        self.regarde = Some(Mutex::new(r));
        std::thread::spawn(move || {
            let (graine, annees) = voulu;
            let w = partie::Depart::monde(graine, annees);
            let guerres = w.guerres.iter().filter(|g| !g.finie).count();
            let mots = format!("{} villages, {} maisons, {} vivants{}", w.lieux.len(), w.maisons.len(), w.vivants.len(), match guerres { 0 => ", et la paix".into(), 1 => ", une guerre en cours".into(), n => format!(", {n} guerres en cours") });
            let maisons = bannieres::nuancier(&w);
            let vies = w.sorts().iter().zip(vies_a_prendre(&w)).map(|(s, (nom, t))| {
                let (titre, mots) = t.split_once('\n').unwrap_or((&t, ""));
                Vie { nom, titre: titre.into(), mots: mots.into(), mise: mise(&w, s.qui, None, &maisons, false, [Armure::Rien; 4]) }
            }).collect();
            let _ = dire.send(Apercu { graine, annees, lieu: w.lieux[w.lieu_d_arrivee()].nom.clone(), mots, vies });
        });
    }

    fn ouvrir(&mut self, o: Options) {
        let (dire, r) = channel();
        (self.ouvre, self.salle, self.avis) = (Some(Mutex::new(r)), Salle::Attente, String::new());
        std::thread::spawn(move || { let _ = dire.send(ouvrir(&o)); });
    }
    fn demande(&self) -> Options { Options { parties: Some(self.parties.clone()), sans_auto: self.sans_auto, ..default() } }

    /// Gauche et droite, sur une ligne qui se règle.
    fn regler(&mut self, g: Geste, sens: i32) -> Option<Geste> {
        match g { Geste::Graine(_) => Some(Geste::Graine(sens as i64)), Geste::Annees(_) => Some(Geste::Annees(sens)), Geste::Rendu | Geste::Auto | Geste::Plein => Some(g), _ => None }
    }
}

/// Tout ce que montre l'accueil, et qui s'en va avec lui.
#[derive(Component)]
pub struct Tenture;
#[derive(Component)]
pub struct Rang(pub usize);

pub fn tenir(mut c: Commands, mut a: ResMut<Accueil>, planches: Res<Planches>, carte: Option<Res<RenderAdapterInfo>>, t: Res<ButtonInput<KeyCode>>, clics: Res<ButtonInput<MouseButton>>, pads: Query<&Gamepad>, mut fenetre: Single<&mut Window, With<PrimaryWindow>>, mut rideau: ResMut<Rideau>,
    colonne: Single<Entity, With<Colonne>>, rangs: Query<(&Rang, &ComputedNode, &UiGlobalTransform)>, mut fin: MessageWriter<AppExit>) {
    let a = &mut *a;
    // Sans vraie carte graphique, le rendu en volume se traînerait : on ne le propose pas d'office.
    if a.pixel && !a.force && a.reglages.choisi().is_none() && carte.is_some_and(|i| format!("{:?}", i.device_type) == "Cpu") { a.reglages.retenir_le_rendu(false); recommencer(a, &mut fin); return; }
    a.regarder();
    let recu = a.ouvre.as_ref().and_then(|r| r.lock().unwrap().try_recv().ok());
    if let Some(r) = recu {
        a.ouvre = None;
        match r { Ok(x) => a.prete = Some(x), Err(e) => (a.salle, a.ici, a.avis) = (Salle::Titre, 0, e) }
    }
    // Le rideau tombe sur l'accueil, et se relèvera sur le village.
    if a.prete.is_some() { if rideau.fermer() { c.insert_resource(Arrivee(a.prete.take())); } return; }
    let lignes = a.lignes();
    let prises: Vec<usize> = (0..lignes.len()).filter(|&i| lignes[i].geste.is_some()).collect();
    let bouton = |b| pads.iter().any(|g| g.just_pressed(b));
    use GamepadButton as B;
    let appui = |k, b| (t.just_pressed(k) || bouton(b)) as i32;
    if !prises.is_empty() {
        a.ici = (a.ici.min(prises.len() - 1) as i32 + appui(KeyCode::ArrowDown, B::DPadDown) - appui(KeyCode::ArrowUp, B::DPadUp)).rem_euclid(prises.len() as i32) as usize;
        let curseur = fenetre.physical_cursor_position();
        let sous = curseur.and_then(|v| rangs.iter().find(|x| x.1.contains_point(*x.2, v))).and_then(|x| prises.iter().position(|&p| p == x.0.0));
        if let (Some(n), Some(v)) = (sous, curseur) && (v != a.souris || clics.just_pressed(MouseButton::Left)) { (a.ici, a.souris) = (n, v); }
        let tenu = lignes[prises[a.ici]].geste;
        let sens = appui(KeyCode::ArrowRight, B::DPadRight) - appui(KeyCode::ArrowLeft, B::DPadLeft);
        let valide = t.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) || bouton(B::South) || clics.just_pressed(MouseButton::Left) && sous.is_some();
        let geste = if valide { tenu } else if sens != 0 { tenu.and_then(|g| a.regler(g, sens)) } else { None };
        if let Some(g) = geste { agir(a, g, &mut fenetre, &mut fin); }
    }
    if a.salle == Salle::Neuve { chiffrer(a, &t); }
    if (t.just_pressed(KeyCode::Escape) || bouton(B::East)) && !matches!(a.salle, Salle::Titre | Salle::Attente) { (a.salle, a.ici) = (Salle::Titre, 0); }

    let vue = (a.lignes(), a.ici);
    if a.ecrit.as_ref() != Some(&vue) {
        let tenu = vue.0.iter().filter_map(|l| l.geste).nth(a.ici);
        let tete = match a.salle { Salle::Titre | Salle::Attente => "Un monde qui vit sans toi. Tu peux y entrer.", Salle::Parties => "LES PARTIES", Salle::Neuve => "UNE NOUVELLE PARTIE", Salle::Reglages => "RÉGLAGES" };
        ecrire(&mut c, *colonne, &planches, Page { tete, lignes: &vue.0, ici: a.ici, fiche: a.fiche(tenu), grand: matches!(a.salle, Salle::Titre | Salle::Attente) });
        a.ecrit = Some(vue);
    }
}

/// Le numéro du monde se tape aussi.
fn chiffrer(a: &mut Accueil, t: &ButtonInput<KeyCode>) {
    use KeyCode::*;
    let chiffres = [[Digit0, Numpad0], [Digit1, Numpad1], [Digit2, Numpad2], [Digit3, Numpad3], [Digit4, Numpad4], [Digit5, Numpad5], [Digit6, Numpad6], [Digit7, Numpad7], [Digit8, Numpad8], [Digit9, Numpad9]];
    if t.just_pressed(Backspace) { a.graine /= 10; }
    for (n, k) in chiffres.into_iter().enumerate() { if t.any_just_pressed(k) && a.graine < 1_000_000_000 { a.graine = a.graine * 10 + n as u64; } }
}

fn agir(a: &mut Accueil, g: Geste, fenetre: &mut Window, fin: &mut MessageWriter<AppExit>) {
    match g {
        Geste::Aller(s) => { (a.salle, a.ici, a.avis) = (s, 0, String::new()); if s == Salle::Neuve { a.ici = 3; } }
        Geste::Ouvrir(n) => {
            let Some((f, m)) = a.choix.get(n).cloned() else { return };
            if m.is_some() { suivre(m, vec!["--reprendre".into(), f.to_string_lossy().into_owned(), "--parties".into(), a.parties.to_string_lossy().into_owned()]); fin.write(AppExit::Success); return; }
            a.ouvrir(Options { reprendre: Some(f), ..a.demande() });
        }
        Geste::Partir(n) => {
            let Some(w) = a.vu() else { return };
            let (graine, annees) = (Some(w.graine), Some(w.annees));
            let (lieu, qui) = if n == 0 { (Some(w.lieu.clone()), None) } else { (None, w.vies.get(n - 1).map(|v| v.nom.clone())) };
            a.ouvrir(Options { nouvelle: true, graine, annees, lieu, qui, ..a.demande() });
        }
        Geste::Regarder => {
            let Some(w) = a.vu() else { return };
            let (graine, annees, lieu) = (Some(w.graine), Some(w.annees), Some(w.lieu.clone()));
            a.ouvrir(Options { nouvelle: true, temoin: true, graine, annees, lieu, ..a.demande() });
        }
        Geste::Graine(d) => a.graine = (a.graine as i64 + d).max(0) as u64,
        Geste::Hasard => { a.graine = au_hasard(); }
        Geste::Annees(d) => a.duree = (a.duree as i32 + d).rem_euclid(DUREES.len() as i32) as usize,
        // Le rendu se choisit avant la fenêtre : on la rouvre.
        Geste::Rendu => { a.reglages.retenir_le_rendu(!a.pixel); recommencer(a, fin); }
        Geste::Auto => a.reglages.ecrire("sans-auto", if a.parties.join("sans-auto").exists() { None } else { Some("") }),
        Geste::Plein => { let p = !a.reglages.plein(); a.reglages.ecrire("plein-ecran", p.then_some("")); fenetre.mode = mode(p); }
        Geste::Quitter => { fin.write(AppExit::Success); }
    }
}

pub fn mode(plein: bool) -> WindowMode { if plein { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed } }

fn recommencer(a: &Accueil, fin: &mut MessageWriter<AppExit>) { accueillir(&a.parties, a.sans_auto); fin.write(AppExit::Success); }
/// Rouvre le programme sur son écran de départ.
pub fn accueillir(parties: &Path, sans_auto: bool) {
    let mut v = vec!["--parties".to_string(), parties.to_string_lossy().into_owned()];
    if sans_auto { v.push("--sans-auto".into()); }
    suivre(None, v);
}

/// La partie est prête : l'accueil s'en va, et le jeu se lève.
pub fn recevoir(w: &mut World) {
    let Some((b, coffre)) = w.resource_mut::<Arrivee>().0.take() else { return };
    if w.remove_resource::<Accueil>().is_some() { w.resource_mut::<Rideau>().baisser(); }
    let vieux: Vec<Entity> = w.query_filtered::<Entity, With<Tenture>>().iter(w).collect();
    for e in vieux { w.despawn(e); }
    // Le rendu simple garde ses mesures et sa flèche ; l'autre reprendra les siennes.
    w.remove_resource::<Planches>();
    w.resource_mut::<UiScale>().0 = 1.0;
    let fenetre = w.query_filtered::<Entity, With<PrimaryWindow>>().single(w);
    if let Ok(f) = fenetre { w.entity_mut(f).remove::<CursorIcon>(); }
    w.insert_resource(coffre);
    w.insert_resource(Partie { b: chronique::bulle::Vitre::new(b), vitesse: 0, pause: false, choisi: None, suivre: true, page: None, ailleurs: None, geste: None });
    w.run_schedule(Lever);
}

/// L'image qu'on doit prendre, et après combien de secondes.
#[derive(Resource)]
pub struct Photo(pub Option<(String, f32)>);

#[cfg(test)]
mod tests {
    use super::*;

    fn essai(nom: &str) -> Options {
        let d = std::env::temp_dir().join(format!("chronique-accueil-{nom}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Options { parties: Some(d), ..default() }
    }

    /// Le beau rendu d'abord ; s'il n'a pas tenu, le simple ; et ce qu'on demande passe avant tout.
    #[test]
    fn le_rendu_se_replie() {
        let o = essai("rendu");
        let r = Reglages::de(&o);
        assert!(r.rendu(None) && !r.rendu(Some(false)));
        r.ecrire(ESSAI, Some(""));
        assert!(r.rendu(Some(true)));
        assert!(!r.rendu(None) && !r.rendu(None), "une chute se retient");
        r.retenir_le_rendu(true);
        assert!(r.rendu(None));
        std::fs::remove_dir_all(r.dossier).unwrap();
    }

    /// On commence une partie depuis l'accueil, puis il la propose.
    #[test]
    fn on_commence_et_l_on_reprend() {
        let o = essai("partie");
        let mut a = Accueil::new(&o, false);
        assert!(!a.lignes().iter().any(|l| l.mots.starts_with("Reprendre")));
        (a.salle, a.graine, a.duree) = (Salle::Neuve, 3, 0);
        a.regarder();
        while a.apercu.is_none() { std::thread::sleep(std::time::Duration::from_millis(20)); a.regarder(); }
        let l = a.lignes();
        let vies = l.iter().filter(|l| matches!(l.geste, Some(Geste::Partir(_)))).count();
        assert!(vies >= 2, "{l:?}");
        // Le monde change sous nos yeux : on ne part pas dans l'ancien.
        a.graine = 4;
        assert!(!a.lignes().iter().any(|l| matches!(l.geste, Some(Geste::Partir(_)))));
        a.graine = 3;
        let w = a.apercu.as_ref().unwrap();
        let (lieu, qui) = (w.lieu.clone(), w.vies[0].nom.clone());
        let (b, c) = ouvrir(&Options { nouvelle: true, graine: Some(3), annees: Some(10), qui: Some(qui.clone()), ..a.demande() }).unwrap();
        assert_eq!(b.w.nom(b.moi), qui);
        drop(c);
        let (b, c) = ouvrir(&Options { nouvelle: true, graine: Some(3), annees: Some(10), lieu: Some(lieu.clone()), ..a.demande() }).unwrap();
        assert_eq!(b.w.lieux[b.lieu].nom, lieu);
        drop(c);
        let a = Accueil::new(&o, false);
        assert!(a.choix.len() == 2 && matches!(a.lignes()[0].geste, Some(Geste::Ouvrir(0))));
        // Le programme se copie encore dans ce dossier, sur un autre fil : on l'efface quand il a fini.
        let d = o.parties.unwrap();
        while std::fs::remove_dir_all(&d).is_err() && d.exists() { std::thread::sleep(std::time::Duration::from_millis(20)); }
    }
}
