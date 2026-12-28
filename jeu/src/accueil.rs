//! L'écran de départ : reprendre, commencer, choisir sa vie, régler. La partie s'ouvre dans la même fenêtre, et rien du jeu ne tourne avant.

use super::*;
use bevy::{asset::RenderAssetUsages, ecs::schedule::ScheduleLabel, image::{CompressedImageFormats, ImageSampler, ImageType}, render::renderer::RenderAdapterInfo, window::{MonitorSelection, WindowMode}};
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
pub fn veiller(mut v: ResMut<Veille>, mut coffre: ResMut<Coffre>, temps: Res<Time<Real>>, mut fin: MessageReader<AppExit>, mut sur: Local<bool>) {
    v.depuis += temps.delta_secs();
    v.images += 1;
    if !*sur && (v.depuis > 3.0 || fin.read().next().is_some()) { *sur = true; v.reglages.ecrire(ESSAI, None); (v.depuis, v.images) = (0.0, 0); }
    if *sur && v.depuis > 8.0 {
        if (v.images as f32) < 15.0 * v.depuis && !v.dit { v.dit = true; coffre.dire("L'image peine à suivre. F10 : le rendu simple, plus léger.".into()); }
        (v.depuis, v.images) = (0.0, 0);
    }
}

// ---------- L'écran ----------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Salle { Titre, Parties, Neuve, Reglages, Attente }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Geste { Aller(Salle), Ouvrir(usize), Partir(usize), Graine(i64), Hasard, Annees(i32), Rendu, Auto, Plein, Quitter }
#[derive(Clone, PartialEq, Debug)]
struct Ligne { mots: String, geste: Option<Geste>, petit: bool }
fn dit(mots: impl Into<String>) -> Ligne { Ligne { mots: mots.into(), geste: None, petit: true } }
fn fait(mots: impl Into<String>, geste: Geste) -> Ligne { Ligne { mots: mots.into(), geste: Some(geste), petit: false } }

/// Un monde qu'on regarde avant d'y entrer : où l'on arriverait, et les vies à prendre.
struct Apercu { graine: u64, annees: i32, lieu: String, mots: String, vies: Vec<(String, String)> }

/// Les durées qu'on propose : un monde neuf, ou qui a déjà ses rancunes.
const DUREES: [i32; 5] = [10, 25, 50, 100, 200];

#[derive(Resource)]
pub struct Accueil {
    parties: PathBuf, reglages: Reglages, sans_auto: bool, pixel: bool, force: bool,
    salle: Salle, ici: usize, souris: Vec2, avis: String,
    choix: Vec<(PathBuf, Option<PathBuf>)>,
    graine: u64, duree: usize,
    apercu: Option<Apercu>, regarde: Option<Mutex<Receiver<Apercu>>>, voulu: (u64, i32),
    ouvre: Option<Mutex<Receiver<Result<(Bulle, Coffre), String>>>>,
    ecrit: Option<(Vec<Ligne>, usize)>,
}

fn au_hasard() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64 / 1000 % 9999 + 1) }

impl Accueil {
    pub fn new(o: &Options, pixel: bool) -> Self {
        let parties = dossier_des_parties(o);
        Accueil { reglages: Reglages::de(o), sans_auto: o.sans_auto, pixel, force: o.pixel.is_some(), salle: Salle::Titre, ici: 0, souris: Vec2::ZERO, avis: String::new(), choix: toutes(&parties), parties,
            graine: au_hasard(), duree: 2, apercu: None, regarde: None, voulu: (0, 0), ouvre: None, ecrit: None }
    }
    fn annees(&self) -> i32 { DUREES[self.duree] }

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
                match self.apercu.as_ref().filter(|a| (a.graine, a.annees) == (self.graine, self.annees())) {
                    None => v.push(dit("Le monde se fait…")),
                    Some(a) => {
                        v.push(dit(&a.mots));
                        v.push(fait(format!("Arriver en inconnu à {}", a.lieu), Geste::Partir(0)));
                        for (n, (_, t)) in a.vies.iter().enumerate() {
                            let (tete, suite) = t.split_once('\n').unwrap_or((t, ""));
                            v.push(fait(format!("Être {tete}"), Geste::Partir(n + 1)));
                            v.push(dit(suite));
                        }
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
            let _ = dire.send(Apercu { graine, annees, lieu: w.lieux[w.lieu_d_arrivee()].nom.clone(), mots, vies: vies_a_prendre(&w) });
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
pub struct Fond;
#[derive(Component)]
pub struct Colonne;
#[derive(Component)]
pub struct Rang(usize);
#[derive(Resource)]
pub struct Police(Handle<Font>);

const FOND: Vec2 = Vec2::new(480.0, 300.0);

pub fn preparer(mut c: Commands, mut polices: ResMut<Assets<Font>>, mut images: ResMut<Assets<Image>>) {
    c.spawn((Tenture, Camera2d));
    // Une image du jeu, à la taille de ses gros pixels.
    match Image::from_buffer(include_bytes!("../assets/accueil.png"), ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::nearest(), RenderAssetUsages::RENDER_WORLD) {
        Ok(i) => { c.spawn((Tenture, Fond, Sprite { image: images.add(i), custom_size: Some(FOND), ..default() })); }
        Err(e) => eprintln!("Pas d'image de fond : {e}"),
    }
    let police = polices.add(Font::from_bytes(include_bytes!("../assets/NotoSerif-Regular.ttf").to_vec()));
    c.spawn((Tenture, Colonne, BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.80)), Node { position_type: PositionType::Absolute, left: px(0), top: px(0), width: px(560), height: percent(100), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, row_gap: px(4), padding: UiRect::horizontal(px(48)), overflow: Overflow::clip(), ..default() }));
    c.insert_resource(Police(police));
}

/// Le fond couvre la fenêtre par agrandissements entiers, et glisse lentement.
pub fn glisser(temps: Res<Time>, fenetre: Single<&Window, With<PrimaryWindow>>, mut fond: Single<(&mut Sprite, &mut Transform), With<Fond>>) {
    let f = Vec2::new(fenetre.width(), fenetre.height());
    let k = (f / FOND).max_element().ceil().max(1.0) + 1.0;
    let marge = (FOND * k - f) / 2.0;
    let t = temps.elapsed_secs() * 0.03;
    fond.0.custom_size = Some(FOND * k);
    fond.1.translation = ((Vec2::new(t.sin(), (t * 0.7).cos()) * marge / k).round() * k).extend(-1.0);
}

pub fn tenir(mut c: Commands, mut a: ResMut<Accueil>, police: Res<Police>, carte: Option<Res<RenderAdapterInfo>>, t: Res<ButtonInput<KeyCode>>, clics: Res<ButtonInput<MouseButton>>, pads: Query<&Gamepad>, mut fenetre: Single<&mut Window, With<PrimaryWindow>>,
    colonne: Single<Entity, With<Colonne>>, rangs: Query<(&Rang, &ComputedNode, &UiGlobalTransform)>, mut fin: MessageWriter<AppExit>) {
    let a = &mut *a;
    // Sans vraie carte graphique, le rendu en volume se traînerait : on ne le propose pas d'office.
    if a.pixel && !a.force && a.reglages.choisi().is_none() && carte.is_some_and(|i| format!("{:?}", i.device_type) == "Cpu") { a.reglages.retenir_le_rendu(false); recommencer(a, &mut fin); return; }
    a.regarder();
    let recu = a.ouvre.as_ref().and_then(|r| r.lock().unwrap().try_recv().ok());
    if let Some(r) = recu {
        a.ouvre = None;
        match r { Ok(x) => { c.insert_resource(Arrivee(Some(x))); return; } Err(e) => (a.salle, a.ici, a.avis) = (Salle::Titre, 0, e) }
    }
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
    if a.ecrit.as_ref() != Some(&vue) { ecrire(&mut c, *colonne, &police.0, &vue.0, vue.1, a.salle); a.ecrit = Some(vue); }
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
            let Some(w) = a.apercu.as_ref().filter(|w| (w.graine, w.annees) == (a.graine, a.annees())) else { return };
            let (graine, annees) = (Some(w.graine), Some(w.annees));
            let (lieu, qui) = if n == 0 { (Some(w.lieu.clone()), None) } else { (None, w.vies.get(n - 1).map(|v| v.0.clone())) };
            a.ouvrir(Options { nouvelle: true, graine, annees, lieu, qui, ..a.demande() });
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

fn ecrire(c: &mut Commands, colonne: Entity, police: &Handle<Font>, lignes: &[Ligne], ici: usize, salle: Salle) {
    let lettre = |t: f32| TextFont { font: police.clone().into(), font_size: FontSize::Px(t), ..default() };
    let encre = |k: f32| TextColor(Color::srgba(0.95, 0.91, 0.82, k));
    c.entity(colonne).despawn_related::<Children>();
    c.entity(colonne).with_children(|c| {
        c.spawn((Text::new("Chronique"), lettre(64.0), TextColor(Color::srgb(0.97, 0.80, 0.48))));
        c.spawn((Text::new("Un monde qui vit sans toi. Tu peux y entrer."), lettre(17.0), encre(0.75), Node { margin: UiRect::bottom(px(26)), ..default() }));
        let mut n = 0;
        for (i, l) in lignes.iter().enumerate() {
            let tenue = l.geste.is_some() && n == ici;
            if l.geste.is_some() { n += 1; }
            let regle = matches!(l.geste, Some(Geste::Graine(_) | Geste::Annees(_) | Geste::Rendu | Geste::Auto | Geste::Plein));
            let mots = if tenue && regle { format!("<  {}  >", l.mots) } else { l.mots.clone() };
            let mut e = c.spawn((Node { padding: UiRect::axes(px(12), px(if l.petit { 1 } else { 5 })), border_radius: BorderRadius::all(px(4)), flex_shrink: 0.0, ..default() }, children![(Text::new(mots), lettre(if l.petit { 14.0 } else if salle == Salle::Titre { 23.0 } else { 18.0 }), encre(if l.petit { 0.70 } else { 1.0 }))]));
            if l.geste.is_some() { e.insert((Rang(i), BackgroundColor(if tenue { Color::srgba(0.95, 0.76, 0.40, 0.30) } else { Color::NONE }))); }
        }
        c.spawn((Text::new(if salle == Salle::Neuve { "Flèches et Entrée, souris ou manette. Le numéro du monde se tape aussi." } else { "Flèches et Entrée, souris ou manette." }), lettre(13.0), encre(0.50), Node { margin: UiRect::top(px(26)), ..default() }));
    });
}

/// La partie est prête : l'accueil s'en va, et le jeu se lève.
pub fn recevoir(w: &mut World) {
    let Some((b, coffre)) = w.resource_mut::<Arrivee>().0.take() else { return };
    w.remove_resource::<Accueil>();
    let vieux: Vec<Entity> = w.query_filtered::<Entity, With<Tenture>>().iter(w).collect();
    for e in vieux { w.despawn(e); }
    let photo = w.remove_resource::<Photo>().and_then(|p| p.0);
    w.insert_resource(coffre);
    w.insert_resource(Partie { b, vitesse: 0, pause: false, choisi: None, suivre: true, page: None, photo, ailleurs: None, geste: None });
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
        let (lieu, qui) = (w.lieu.clone(), w.vies[0].0.clone());
        let (b, c) = ouvrir(&Options { nouvelle: true, graine: Some(3), annees: Some(10), qui: Some(qui.clone()), ..a.demande() }).unwrap();
        assert_eq!(b.w.nom(b.moi), qui);
        drop(c);
        let (b, c) = ouvrir(&Options { nouvelle: true, graine: Some(3), annees: Some(10), lieu: Some(lieu.clone()), ..a.demande() }).unwrap();
        assert_eq!(b.w.lieux[b.lieu].nom, lieu);
        drop(c);
        let a = Accueil::new(&o, false);
        assert!(a.choix.len() == 2 && matches!(a.lignes()[0].geste, Some(Geste::Ouvrir(0))));
        std::fs::remove_dir_all(o.parties.unwrap()).unwrap();
    }
}
