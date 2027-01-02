//! Vivre dans un monde de Chronique. Ici, rien que l'image et les commandes : toutes les règles sont dans `chronique::bulle`.

mod accueil;
mod animaux;
mod bannieres;
mod basse_cour;
mod betes;
mod carte;
mod ciel;
mod commandes;
mod ecrans;
mod enquete;
mod feu;
mod foire;
mod gestes;
mod guilde;
mod lointain;
mod manette;
mod mer;
mod fanions;
mod murs;
mod tir;
mod verre;
mod ombres;
mod panneaux;
mod peinture;
mod pixel;
mod poids;
mod sauvegarde;
mod silhouettes;

use bevy::{camera::ScalingMode, input::mouse::{AccumulatedMouseScroll, MouseScrollUnit}, prelude::*, render::view::screenshot::{save_to_disk, Screenshot}, sprite::Anchor, window::PrimaryWindow};
use chronique::{bulle::{combat::*, plan::{Usage, COTE}, *}, export::couleurs, grand::Taille, modele::*};
use accueil::{Lever, Reglages};
use commandes::*;
use manette::Manette;
use panneaux::*;
use pixel::{frontispice, rideau::{Rideau, Tringle}, vernis::Vernissage};
use sauvegarde::*;
use silhouettes::*;
use std::{collections::{HashMap, VecDeque}, path::PathBuf};

/// Un peu plus grands que nature : on doit les reconnaître de loin.
const CARRURE: f32 = 1.5;
/// Unités à l'écran par mètre.
const METRE: f32 = 16.0;
const VITESSES: [u32; 3] = [1, 4, 16];

const AIDE: &str = "Usage : cargo run -- [options]
Sans option, l'écran de départ : reprendre, commencer, choisir sa vie, régler.
Une de ces options y va droit, et reprend la dernière partie si rien ne s'y oppose.

  --graine N   même graine, même monde ; reprend la partie de ce monde s'il y en a une
  --grand       possède une âme du grand monde et ouvre son lieu, en pixel ou en simple
  --taille T    avec --grand : royaume (défaut), continent ou monde
  --nouvelle   recommence, sans toucher à l'ancienne partie
  --annees N   ce que le monde a vécu avant ton arrivée (défaut : 50)
  --lieu NOM   où tu arrives (défaut : le lieu le plus peuplé)
  --destin D   reprend une vie déjà commencée : forcat, ruine, veuf, mage, deserteur, orphelin, traque
  --qui NOM    reprend la vie de cette personne-là ; avec --instantane : nom entier ou #Aid
  --regarder   sans personnage : aller d'un village à l'autre, suivre qui l'on veut
  --instantane F  ouvre un lieu exporté par `chronique descendre`, en spectateur ou avec --qui, sans sauvegarde, sauf avec --session
  --session      avec --instantane : garde la session dans un fichier .session, pour la reprendre plus tard
  --session-de F  recommence une session neuve de la source embarquée dans cette session .session
  --maximum N     avec --instantane : personnes au maximum (120 par défaut, 500 au maximum)
  --reprendre F  reprend cette partie ou cette session-là
  --exporter F   copie la partie dans ce fichier, puis quitte
  --importer F   ajoute cette partie aux tiennes, et la reprend
  --sans-auto    pas de sauvegarde automatique cette fois-ci
  --parties D    le dossier des parties
  --rendu R    pixel (défaut) ou simple : le même jeu, en volume et en gros pixels, ou à plat, pour toutes les machines
  --photo F    prend une image une seconde après le lever du rideau (ou --apres N), dit combien il en a dessinées par seconde, puis quitte
  --heure N    laisse passer les heures avant de commencer
  --mois N     avec --photo ou --instantane, le mois affiché (1 = janvier ; défaut : 4 pour une photo)
  --cadre X,Y,Z  avec --photo, regarde la case X,Y du plan (de 0 à 120), Z fois plus près
  --nu         avec --photo, sans les panneaux
  --fond       avec --photo, une vue pour l'écran de départ : sans panneaux ni fumées, le haut des cheminées marqué
  --page P     avec --photo, ouvre cette page : aide, sac, tiens, carte, vie, monde (avec --regarder), parties ; ou l'écran de départ : accueil, neuve, reglages";

#[derive(Default)]
struct Options { destin: Option<String>, qui: Option<String>, temoin: bool, grand: bool, taille: Option<Taille>, instantane: Option<PathBuf>, maximum: Option<usize>, session: bool, session_de: Option<PathBuf>,
    graine: Option<u64>, annees: Option<i32>, nouvelle: bool, reprendre: Option<PathBuf>, exporter: Option<PathBuf>, importer: Option<PathBuf>, sans_auto: bool, parties: Option<PathBuf>, lieu: Option<String>, photo: Option<String>, apres: u64, heure: Option<u64>,
    mois: Option<u64>, pixel: Option<bool>, pose: Pose }
impl Options {
    /// Rien ne dit quelle partie ouvrir : on passe par l'écran de départ.
    fn accueil(&self) -> bool {
        self.pose.salle.is_some() || !self.nouvelle && !self.grand && self.taille.is_none() && self.graine.is_none() && self.annees.is_none() && self.instantane.is_none() && self.session_de.is_none() && self.maximum.is_none()
            && self.reprendre.is_none() && self.exporter.is_none() && self.importer.is_none() && self.lieu.is_none() && self.photo.is_none() && self.heure.is_none() && self.mois.is_none()
    }

    /// Un instantané est une autre source de monde : les options qui choisissent une partie ne doivent pas être ignorées.
    fn verifier(&self) -> Result<(), String> {
        if self.temoin && self.qui.is_some() { return Err("--regarder et --qui ne se combinent pas.".into()); }
        if self.grand {
            // Le grand monde est une autre source de monde : il ne se combine pas avec les autres.
            let conflits = [
                (self.instantane.is_some(), "--instantane"), (self.session, "--session"), (self.session_de.is_some(), "--session-de"),
                (self.nouvelle, "--nouvelle"), (self.destin.is_some(), "--destin"), (self.lieu.is_some(), "--lieu"), (self.temoin, "--regarder"),
                (self.reprendre.is_some(), "--reprendre"), (self.importer.is_some(), "--importer"), (self.exporter.is_some(), "--exporter"),
                (self.pose.salle.is_some(), "--page accueil, neuve ou reglages"), (self.pose.fond, "--fond"),
            ];
            let noms: Vec<&str> = conflits.into_iter().filter_map(|(oui, nom)| oui.then_some(nom)).collect();
            if !noms.is_empty() { return Err(format!("--grand ne se combine pas avec {}.", noms.join(", "))); }
            return Ok(());
        }
        if self.session && self.instantane.is_none() { return Err("--session demande --instantane FICHIER : c'est l'instantané que la session embarque.".into()); }
        if self.session_de.is_some() {
            // Une session neuve d'une source déjà embarquée : rien d'autre ne doit désigner la source ou la partie.
            let conflits = [
                (self.instantane.is_some(), "--instantane"), (self.session, "--session"), (self.nouvelle, "--nouvelle"), (self.graine.is_some(), "--graine"),
                (self.annees.is_some(), "--annees"), (self.destin.is_some(), "--destin"), (self.lieu.is_some(), "--lieu"), (self.qui.is_some(), "--qui"),
                (self.temoin, "--regarder"), (self.maximum.is_some(), "--maximum"), (self.mois.is_some(), "--mois"), (self.heure.is_some(), "--heure"),
                (self.reprendre.is_some(), "--reprendre"), (self.importer.is_some(), "--importer"), (self.exporter.is_some(), "--exporter"),
                (self.pose.salle.is_some(), "--page accueil, neuve ou reglages"), (self.pose.fond, "--fond"),
            ];
            let noms: Vec<&str> = conflits.into_iter().filter_map(|(oui, nom)| oui.then_some(nom)).collect();
            if !noms.is_empty() { return Err(format!("--session-de ne se combine pas avec {}.", noms.join(", "))); }
            return Ok(());
        }
        if self.instantane.is_none() {
            return if self.maximum.is_some() { Err("--maximum demande --instantane FICHIER.".into()) } else { Ok(()) };
        }
        let conflits = [
            (self.nouvelle, "--nouvelle"), (self.graine.is_some(), "--graine"), (self.annees.is_some(), "--annees"),
            (self.destin.is_some(), "--destin"), (self.lieu.is_some(), "--lieu"),
            (self.reprendre.is_some(), "--reprendre"), (self.importer.is_some(), "--importer"), (self.exporter.is_some(), "--exporter"),
            (self.pose.salle.is_some(), "--page accueil, neuve ou reglages"), (self.pose.fond, "--fond"),
        ];
        let noms: Vec<&str> = conflits.into_iter().filter_map(|(oui, nom)| oui.then_some(nom)).collect();
        if noms.is_empty() { Ok(()) } else { Err(format!("--instantane ne se combine pas avec {}.", noms.join(", "))) }
    }
}

/// Ce qu'on demande à une photo : où regarder, de cacher les panneaux, d'appuyer sur la touche d'une page ; ou d'être une vue de l'écran de départ.
#[derive(Resource, Default, Clone, Copy)]
struct Pose { cadre: Option<Vec3>, nu: bool, fond: bool, page: Option<KeyCode>, salle: Option<accueil::Salle> }

fn options() -> Result<Options, String> { analyser(std::env::args().skip(1)) }

fn analyser(mut a: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut o = Options { apres: 1, ..default() };
    while let Some(k) = a.next() {
        let mut suite = || a.next().ok_or(format!("Il manque une valeur après {k}."));
        let nombre = |v: String| v.parse::<u64>().map_err(|_| format!("« {v} » n'est pas un nombre."));
        match k.as_str() {
            "--graine" => o.graine = Some(nombre(suite()?)?),
            "--grand" => o.grand = true,
            "--taille" => { let v = suite()?; o.taille = Some(Taille::TOUTES.into_iter().find(|t| t.nom() == v).ok_or_else(|| format!("« {} » n'est pas une taille : royaume, continent ou monde.", v))?); }
            "--annees" => o.annees = Some(nombre(suite()?)?.min(1000) as i32),
            "--nouvelle" => o.nouvelle = true,
            "--sans-auto" => o.sans_auto = true,
            "--reprendre" => o.reprendre = Some(suite()?.into()),
            "--exporter" => o.exporter = Some(suite()?.into()),
            "--importer" => o.importer = Some(suite()?.into()),
            "--instantane" => o.instantane = Some(suite()?.into()),
            "--session" => o.session = true,
            "--session-de" => o.session_de = Some(suite()?.into()),
            "--maximum" => o.maximum = Some(usize::try_from(nombre(suite()?)?).map_err(|_| "Le maximum est trop grand.".to_string())?),
            "--parties" => o.parties = Some(suite()?.into()),
            "--heure" => o.heure = Some(nombre(suite()?)? % 24),
            "--mois" => o.mois = Some(nombre(suite()?)?.clamp(1, 12)),
            "--lieu" => o.lieu = Some(suite()?),
            "--regarder" => o.temoin = true,
            "--destin" => o.destin = Some(suite()?),
            "--qui" => o.qui = Some(suite()?),
            "--rendu" => o.pixel = match suite()?.as_str() { "pixel" => Some(true), "simple" => Some(false), r => return Err(format!("Rendu inconnu : {r}. Il y a : simple, pixel.")) },
            "--apres" => o.apres = nombre(suite()?)?,
            "--photo" => o.photo = Some(suite()?),
            "--nu" => o.pose.nu = true,
            "--fond" => (o.pose.nu, o.pose.fond) = (true, true),
            "--page" => match suite()?.as_str() {
                "accueil" => o.pose.salle = Some(accueil::Salle::Titre), "neuve" => o.pose.salle = Some(accueil::Salle::Neuve), "reglages" => o.pose.salle = Some(accueil::Salle::Reglages),
                p => o.pose.page = Some(match p { "aide" => KeyCode::F1, "sac" => KeyCode::F2, "tiens" => KeyCode::F3, "carte" => KeyCode::KeyM, "vie" => KeyCode::KeyL, "monde" => KeyCode::KeyN, "parties" => KeyCode::F9,
                    x => return Err(format!("Page inconnue : {x}. Il y a : aide, sac, tiens, carte, vie, monde, parties, et sur l'écran de départ : accueil, neuve, reglages.")) }),
            },
            "--cadre" => {
                let v = suite()?;
                let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                let [x, y, z] = n[..] else { return Err(format!("« {v} » : il faut trois nombres, comme 60,60,1.")) };
                o.pose.cadre = Some(Vec3::new(x, y, z.max(0.1)));
            }
            _ => return Err(format!("Option inconnue : {k}")),
        }
    }
    o.verifier()?;
    // Sans personne choisie, l'instantané s'ouvre en spectateur, quel que soit l'ordre des options.
    if o.instantane.is_some() && o.qui.is_none() { o.temoin = true; }
    // Regarder ou reprendre un destin commence un monde neuf, sauf quand l'instantané est déjà cette source.
    if o.instantane.is_none() && !o.grand && (o.temoin || o.destin.is_some() || o.qui.is_some()) { o.nouvelle = true; }
    Ok(o)
}

#[derive(Resource)]
struct Partie { b: Vitre, vitesse: usize, pause: bool, choisi: Option<Pid>, suivre: bool, page: Option<Page>,
    /// Le monde sans nous, et le mois où on l'a regardé.
    ailleurs: Option<(i32, chronique::bulle::Ailleurs)>,
    /// La touche choisie dans la liste des gestes : elle s'enfonce à l'image suivante.
    geste: Option<KeyCode> }

#[derive(Resource)]
struct Formes {
    corps: Handle<Mesh>,
    tete: Handle<Mesh>,
    ombre: Handle<Mesh>,
    jambes: Handle<Mesh>,
    lame: Handle<Mesh>,
    acier: Handle<ColorMaterial>,
    dorure: Handle<ColorMaterial>,
    bois: Handle<ColorMaterial>,
    rouge: Handle<ColorMaterial>,
    sang: Handle<ColorMaterial>,
    noir: Handle<ColorMaterial>,
    peaux: Vec<Handle<ColorMaterial>>,
    habits: HashMap<u32, Handle<ColorMaterial>>,
    police: Handle<Font>,
    halo: Handle<Image>,
    rond: Handle<Image>,
    maisons: Vec<Color>,
    /// De combien élargir les colonnes : une police de rendu peut être plus large que l'autre.
    ampleur: f32,
}

#[derive(Resource, Default)]
struct Presents(HashMap<Pid, Entity>);

/// Où était quelqu'un au tic d'avant, et où il est : on dessine entre les deux.
#[derive(Component)]
struct Silhouette { qui: Pid, avant: Vec2, apres: Vec2 }
/// Les morceaux d'une silhouette qui bougent ou apparaissent quand on se bat.
#[derive(Component, Clone, Copy, PartialEq)]
enum Piece { Tete, Coiffe, Casque, Jambes, Jambieres, Poing, Arme, Garde, Arc, Crosse, Seau, Douleur }
/// Un chiffre qui monte au-dessus d'un coup, et le temps qu'il lui reste.
#[derive(Component)]
struct Chiffre(f32);
/// Le feu du don, et le temps qu'il lui reste.
#[derive(Component)]
struct Eclat(f32);
/// Une tache au sol : du sang, ou de la cendre.
#[derive(Component)]
struct Tache(bool);
/// Une jauge du corps : un membre, ou le sang après le dernier.
#[derive(Component)]
struct Jauge(usize);
#[derive(Component)]
struct Anneau;
/// La caméra du joueur : un rendu peut en avoir d'autres, pour son propre travail.
#[derive(Component)]
struct Vue;
/// La mule, et les ballots sur son dos.
#[derive(Component)]
struct Mule;
#[derive(Component)]
struct Ballots;
#[derive(Component)]
struct Nom;
#[derive(Component)]
struct Nuit;
#[derive(Component)]
struct Lueur(usize);
/// Ce qui tient à l'endroit où l'on est, et disparaît quand on en change.
#[derive(Component)]
struct Decor;
/// Ce qui couvre un bâtiment, et ce qui l'éclaire dedans.
#[derive(Component)]
struct Toit(usize);
#[derive(Component)]
struct Foyer(usize);
/// Une croix à la chaux sur une porte, ou une charrette en travers de la route : ce que la peste met et enlève.
#[derive(Component)]
enum Marque { Croix(usize), Barriere }
/// Ce qu'on lit au milieu de l'écran, le monde arrêté.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Page { Aide, Gestes, Vie(usize), Carnet, Ailleurs, Sac(Pid), Bande,
    /// Où aller voir, quand on regarde sans personnage : chez quelqu'un à qui il arrive quelque chose, ou dans un village.
    Monde, Villages }

#[derive(Component, PartialEq, Clone, Copy)]
enum Ecrit { Temps, Fiche, Journal, Parole, Menu }
/// Un panneau de l'écran : un rendu peut l'habiller à sa façon.
#[derive(Component, PartialEq, Clone, Copy)]
enum Panneau { Temps, Fiche, Corps, Journal, Voix, Page }

fn ecran(x: i32, y: i32) -> Vec2 { let m = COTE * CASE / 2; Vec2::new((x - m) as f32, (m - y) as f32) * METRE / CASE as f32 }
fn terrain(v: Vec2) -> (i32, i32) { let m = COTE * CASE / 2; let k = CASE as f32 / METRE; ((v.x * k) as i32 + m, m - (v.y * k) as i32) }

fn main() {
    let o = options().unwrap_or_else(|e| { eprintln!("{e}\n\n{AIDE}"); std::process::exit(2) });
    let (reglages, demarre) = (Reglages::de(&o), o.accueil());
    let pixel = reglages.rendu(o.pixel);
    let partie = (!demarre).then(|| ouvrir(&o).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) }));
    let mut jeu = App::new();
    let taille = if o.pose.fond { frontispice::VUE } else { (1440, 900) };
    jeu.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(Window { title: "Chronique".into(), resolution: taille.into(), mode: accueil::mode(reglages.plein() && o.photo.is_none()), ..default() }), ..default() }))
        .insert_resource(ClearColor(Color::srgb(0.10, 0.12, 0.09)))
        .insert_resource(Time::<Fixed>::from_hz(TICS_PAR_SECONDE as f64))
        .insert_resource(accueil::Arrivee(partie))
        .insert_resource(accueil::Photo(o.photo.clone().map(|f| (f, o.apres as f32))))
        .insert_resource(o.pose)
        .insert_resource(Rideau::LEVE)
        .init_resource::<Presents>()
        .init_resource::<Survol>()
        .init_resource::<gestes::Lettres>()
        .init_resource::<poids::Poids>()
        .init_resource::<ecrans::Ecran>()
        .init_resource::<Manette>()
        .init_resource::<Relief>()
        // Rien du jeu ne tourne avant qu'une partie soit là.
        .add_systems(PreUpdate, accueil::recevoir)
        .add_systems(Lever, (preparer, animaux::preparer, betes::preparer, ciel::preparer, fanions::preparer, feu::preparer, guilde::preparer, manette::preparer, mer::preparer, murs::preparer, tir::preparer, verre::preparer))
        .add_systems(FixedUpdate, (avancer, betes::suivre, animaux::suivre).chain().run_if(resource_exists::<Partie>))
        .add_systems(Update, (gestes::apprendre, manette::lire, feuilleter, ecrans::tenir, (choisir, souris, clavier).chain(), bannieres::teindre, (carte::ouvrir, planter, peupler).chain(),
            (betes::lacher, betes::courir, animaux::amener, animaux::trotter, mer::voguer, guilde::arreter, murs::dresser, (tir::voler, verre::briller,
            fanions::planter, enquete::poser, enquete::vaciller, lointain::semer, ombres::venir, ombres::attendre),
            ciel::tomber, ciel::voiler,
            basse_cour::elever, basse_cour::picorer, basse_cour::marcher).chain(), (poids::peser, dessiner).chain(), (decouvrir, marquer, feu::consumer, feu::flamber).chain(),
            mener, frapper, eteindre, (camera, poser, manette::montrer).chain(), eclairer, ecrire, jauger).chain().before(photographier).run_if(resource_exists::<Partie>))
        .add_systems(Update, photographier)
        .add_systems(Last, tenir_a_jour.run_if(resource_exists::<Partie>));
    if pixel || demarre { jeu.add_plugins((Tringle, Vernissage)); }
    if demarre { jeu.insert_resource(accueil::Accueil::new(&o, pixel)).add_systems(Startup, frontispice::dresser).add_systems(Update, (frontispice::defiler, accueil::tenir, frontispice::animer, frontispice::respirer).chain().run_if(resource_exists::<accueil::Accueil>)); }
    if pixel { jeu.add_plugins(pixel::Pixel).insert_resource(accueil::Veille::de(&o)).add_systems(Lever, accueil::essayer).add_systems(Last, accueil::veiller.run_if(resource_exists::<Partie>)); }
    jeu.run();
    relancer();
}

fn preparer(mut c: Commands, partie: Res<Partie>, mut mailles: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>, mut polices: ResMut<Assets<Font>>, mut images: ResMut<Assets<Image>>) {
    let b = &partie.b;
    let maisons = bannieres::nuancier(&b.w);
    c.spawn((Vue, Camera2d, Projection::from(OrthographicProjection { scaling_mode: ScalingMode::WindowSize, scale: 0.55, ..OrthographicProjection::default_2d() })));
    c.spawn((Nuit, Sprite::from_color(Color::NONE, Vec2::splat(COTE as f32 * METRE * 3.0)), Transform::from_xyz(0.0, 0.0, 50.0)));
    let police = polices.add(Font::from_bytes(include_bytes!("../assets/NotoSerif-Regular.ttf").to_vec()));
    c.spawn((Anneau, Mesh2d(mailles.add(Annulus::new(0.74 * METRE, 0.84 * METRE))), MeshMaterial2d(teintes.add(Color::srgb(0.95, 0.80, 0.42))), Transform::from_xyz(0.0, 0.0, 5.0)));

    let robe = teintes.add(Color::srgb(0.42, 0.33, 0.26));
    let (tete, oreille, ballot) = (mailles.add(Ellipse::new(0.15 * METRE, 0.30 * METRE)), mailles.add(Ellipse::new(0.05 * METRE, 0.16 * METRE)), mailles.add(Rectangle::new(0.34 * METRE, 0.62 * METRE)));
    let toile = teintes.add(Color::srgb(0.74, 0.66, 0.48));
    c.spawn((Mule, Mesh2d(mailles.add(Capsule2d::new(0.27 * METRE, 0.80 * METRE))), MeshMaterial2d(robe.clone()), Transform::from_xyz(0.0, 0.0, 9.5), Visibility::Hidden)).with_children(|c| {
        c.spawn((Mesh2d(tete), MeshMaterial2d(robe.clone()), Transform::from_xyz(0.0, 0.88 * METRE, 0.1)));
        for x in [-0.13, 0.13] { c.spawn((Mesh2d(oreille.clone()), MeshMaterial2d(robe.clone()), Transform::from_xyz(x * METRE, 0.72 * METRE, 0.2).with_rotation(Quat::from_rotation_z(-x * 3.0)))); }
        for x in [-0.30, 0.30] { c.spawn((Ballots, Mesh2d(ballot.clone()), MeshMaterial2d(toile.clone()), Transform::from_xyz(x * METRE, -0.05 * METRE, 0.3))); }
    });

    let encre = TextColor(Color::srgb(0.93, 0.90, 0.83));
    let fond = BackgroundColor(Color::srgba(0.07, 0.08, 0.10, 0.80));
    let lettre = |t: f32| TextFont { font: police.clone().into(), font_size: FontSize::Px(t), ..default() };
    let cadre = |n: Node| Node { position_type: PositionType::Absolute, padding: UiRect::axes(px(14), px(10)), border_radius: BorderRadius::all(px(6)), ..n };
    c.spawn((Panneau::Temps, cadre(Node { top: px(14), left: px(14), ..default() }), fond, children![(Ecrit::Temps, Text::new(""), lettre(20.0), encre)]));
    c.spawn((Panneau::Fiche, cadre(Node { top: px(14), right: px(14), max_width: px(320), ..default() }), fond, children![(Ecrit::Fiche, Text::new(""), lettre(16.0), encre)]));
    c.spawn((Panneau::Corps, cadre(Node { bottom: px(14), right: px(14), flex_direction: FlexDirection::Column, ..default() }), fond)).with_children(|c| {
        for k in 0..=MEMBRES.len() + 1 {
            let nom = MEMBRES.get(k).map_or(if k > MEMBRES.len() { "souffle" } else { "sang" }, |m| m.nom());
            c.spawn((Node { align_items: AlignItems::Center, column_gap: px(10), margin: UiRect::top(px(1)), ..default() }, children![
                (Text::new(nom), lettre(13.0), encre, Node { width: px(96), ..default() }),
                (Node { width: px(150), height: px(7), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.10)), children![(Jauge(k), Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(Color::WHITE))]),
            ]));
        }
    });
    c.spawn((Panneau::Journal, cadre(Node { bottom: px(14), left: px(14), max_width: px(460), ..default() }), fond, children![(Ecrit::Journal, Text::new(""), lettre(14.0), encre)]));
    c.spawn((Node { position_type: PositionType::Absolute, bottom: px(90), width: percent(100), justify_content: JustifyContent::Center, ..default() },
        children![(Panneau::Voix, Node { max_width: px(620), padding: UiRect::axes(px(18), px(12)), border_radius: BorderRadius::all(px(6)), ..default() }, fond, children![(Ecrit::Parole, Text::new(""), lettre(19.0), encre)])]));

    c.spawn((GlobalZIndex(5), Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
        children![(Panneau::Page, Node { max_width: px(760), padding: UiRect::axes(px(26), px(20)), border_radius: BorderRadius::all(px(8)), ..default() }, BackgroundColor(Color::srgba(0.07, 0.08, 0.10, 0.96)), children![(Ecrit::Menu, Text::new(""), lettre(18.0), encre)])]));

    let peaux = [(0.93, 0.76, 0.62), (0.85, 0.65, 0.50), (0.72, 0.52, 0.38), (0.55, 0.38, 0.27)].map(|(r, v, b)| teintes.add(Color::srgb(r, v, b))).to_vec();
    c.insert_resource(Formes {
        corps: mailles.add(Ellipse::new(0.40 * METRE, 0.25 * METRE)), tete: mailles.add(Circle::new(0.17 * METRE)), ombre: mailles.add(Ellipse::new(0.42 * METRE, 0.32 * METRE)),
        jambes: mailles.add(Capsule2d::new(0.17 * METRE, 0.55 * METRE)), lame: mailles.add(Rectangle::new(1.0, 1.0)),
        acier: teintes.add(Color::srgb(0.78, 0.79, 0.80)), dorure: teintes.add(Color::srgb(0.95, 0.76, 0.28)), bois: teintes.add(Color::srgb(0.36, 0.22, 0.12)), rouge: teintes.add(Color::srgba(0.85, 0.10, 0.08, 0.65)), sang: teintes.add(Color::srgba(0.35, 0.04, 0.03, 0.75)),
        noir: teintes.add(Color::srgba(0.0, 0.0, 0.0, 0.30)), peaux, habits: HashMap::new(), police, halo: images.add(peinture::halo()), rond: images.add(basse_cour::rond()), maisons, ampleur: 1.0,
    });
}

/// Le sol, les lampes et les écriteaux de l'endroit où l'on arrive.
fn planter(
    mut c: Commands,
    mut p: ResMut<Partie>,
    f: Res<Formes>,
    mut images: ResMut<Assets<Image>>,
    mut vue: Local<Option<(u32, bool)>>,
    decor: Query<Entity, With<Decor>>,
    mut la: ResMut<Presents>,
    mut cam: Single<&mut Transform, With<Vue>>,
    mut fenetre: Single<&mut Window, With<PrimaryWindow>>,
) {
    let neige = p.b.enneige();
    if *vue == Some((p.b.scene, neige)) { return; }
    // Quand la neige tombe ou fond, on repeint ; on ne change pas d'endroit pour autant.
    let ailleurs = vue.is_none_or(|v| v.0 != p.b.scene);
    *vue = Some((p.b.scene, neige));
    for e in &decor { c.entity(e).despawn(); }
    // Les silhouettes aussi : personne ne doit glisser d'un lieu à l'autre.
    if ailleurs { for (_, e) in la.0.drain() { c.entity(e).despawn(); } (p.choisi, p.suivre) = (None, true); }
    let b = &p.b;
    c.spawn((Decor, Sprite { image: images.add(peinture::peindre(&b.plan, b.terrain(), neige, b.desert())), custom_size: Some(Vec2::splat(COTE as f32 * METRE)), ..default() }, Transform::from_xyz(0.0, 0.0, 0.0)));
    if b.foire_ouverte() { foire::dresser(&mut c, b); }
    if !b.desert() && b.route.is_none() { basse_cour::poser(&mut c, b, &f, neige); }
    for (n, e) in basse_cour::etals(b) { foire::etaler(&mut c, n, e, |e| { e.insert((basse_cour::Marche, Visibility::Hidden)); }); }
    bannieres::pendre(&mut c, b);
    dresser_les_toits(&mut c, b, &f, &mut images, neige);
    planter_les_poteaux(&mut c, b, &f);
    if let Some(k) = b.corps_de(b.au_centre()).filter(|_| ailleurs) { let v = ecran(k.x, k.y); (cam.translation.x, cam.translation.y) = (v.x, v.y); }
    fenetre.title = format!("Chronique — {}", b.endroit());
}

/// Le milieu d'une case, à l'écran.
fn milieu(x: (i32, i32)) -> Vec2 { ecran(x.0 * CASE + CASE / 2, x.1 * CASE + CASE / 2) }

/// Les lampes, les toits, les feux et ce qui est écrit dessus.
fn dresser_les_toits(c: &mut Commands, b: &Bulle, f: &Formes, images: &mut Assets<Image>, neige: bool) {
    let m = f.maisons[b.w.lieux[b.lieu].proprietaire].to_srgba();
    // Les lampes, devant les portes.
    for (n, t) in b.plan.batiments.iter().enumerate().filter(|(_, t)| !b.desert() && !matches!(t.usage, Usage::Atelier | Usage::Grenier | Usage::Ruine)) {
        c.spawn((Decor, Lueur(n), Sprite { image: f.halo.clone(), custom_size: Some(Vec2::splat(11.0 * METRE)), ..default() }, Transform::from_translation(milieu(t.porte).extend(51.0)), Visibility::Hidden));
    }
    for (n, t) in b.plan.batiments.iter().enumerate() {
        let ruine = t.usage == Usage::Ruine || b.desert();
        let (image, ou, taille) = peinture::couvrir(t, [m.red, m.green, m.blue], neige);
        let ou = ecran((ou.x * CASE as f32) as i32, (ou.y * CASE as f32) as i32);
        if !ruine { c.spawn((Decor, Toit(n), Sprite { image: images.add(image), custom_size: Some(taille * METRE), ..default() }, Transform::from_translation(ou.extend(20.0)))); }
        if t.usage == Usage::Logis && !ruine {
            feu::noircir(c, n, ou, Vec2::new(t.zone.l as f32, t.zone.h as f32) * METRE);
            let porte = milieu(t.porte);
            let la = porte + (ou - porte).normalize_or_zero() * 1.5 * METRE;
            for a in [0.8, -0.75] { c.spawn((Decor, Marque::Croix(n), Sprite { color: Color::srgba(0.95, 0.95, 0.90, 0.92), custom_size: Some(Vec2::new(2.1, 0.30) * METRE), ..default() }, Transform::from_translation(la.extend(21.0)).with_rotation(Quat::from_rotation_z(a)), Visibility::Hidden)); }
        }
        // Le feu qui éclaire la pièce, une fois le toit levé.
        if t.piece.is_some() && !ruine {
            c.spawn((
                Decor,
                Foyer(n),
                Sprite {
                    image: f.halo.clone(),
                    color: Color::srgba(1.0, 1.0, 1.0, 0.3),
                    custom_size: Some(Vec2::splat(t.zone.l.max(t.zone.h) as f32 * 1.9 * METRE)),
                    ..default()
                },
                Transform::from_translation(ou.extend(51.0)),
                Visibility::Hidden,
            ));
        }
        let ecriteau = b.ecriteau_de_la_ruine();
        let chapelle = b.nom_de_la_chapelle();
        let nom = match t.usage {
            Usage::Ruine => ecriteau.as_deref().unwrap_or("Des ruines"),
            Usage::Taverne => "Taverne",
            Usage::Forge => "Forge",
            Usage::Atelier => "Atelier",
            Usage::Chapelle => &chapelle,
            Usage::Manoir => "Manoir",
            Usage::Grenier => "Grenier",
            Usage::Port => "Le passeur",
            Usage::Mine => "La mine",
            Usage::Foire => "La foire",
            Usage::Camp if b.route.is_none() => "Les tentes",
            Usage::Camp => "Ton camp",
            Usage::Logis if b.chez_nous() == Some(n) => "Chez toi",
            Usage::Logis if b.a_vendre(n) => "À vendre",
            Usage::Logis => continue,
        };
        let z = t.zone;
        let v = ecran(z.x * CASE + z.l * CASE / 2, z.y * CASE + z.h * CASE / 2);
        c.spawn((Decor, Toit(n), Text2d::new(nom), TextFont { font: f.police.clone().into(), font_size: FontSize::Px(40.0), ..default() }, TextColor(Color::srgba(1.0, 0.97, 0.88, 0.85)), Transform::from_translation(v.extend(49.0)).with_scale(Vec3::splat(0.42))));
    }
}

/// Les chantiers, et au bout de chaque chemin, où il mène.
fn planter_les_poteaux(c: &mut Commands, b: &Bulle, f: &Formes) {
    for (quoi, z) in &b.plan.chantiers {
        let v = ecran(z.x * CASE + z.l * CASE / 2, z.y * CASE + z.h * CASE / 2);
        c.spawn((Decor, Text2d::new(format!("Chantier : {}", quoi.nom())), TextFont { font: f.police.clone().into(), font_size: FontSize::Px(40.0), ..default() }, TextColor(Color::srgba(1.0, 0.97, 0.88, 0.70)), Transform::from_translation(v.extend(49.0)).with_scale(Vec3::splat(0.32))));
    }
    // Hors des routes, aucun poteau.
    for &(l, bout) in b.plan.sorties.iter().filter(|_| b.hors.is_none()) {
        let l = if b.route.is_some() { l } else { b.w.etape(b.lieu, l) };
        let v = milieu(bout);
        // À côté du chemin, tourné vers l'intérieur.
        let (ancre, ecart) = if v.x.abs() > v.y.abs() { (if v.x > 0.0 { Anchor::BOTTOM_RIGHT } else { Anchor::BOTTOM_LEFT }, Vec2::Y) } else { (if v.y > 0.0 { Anchor::TOP_LEFT } else { Anchor::BOTTOM_LEFT }, Vec2::X) };
        if b.route.is_none() {
            let la = v * 0.90;
            let tour = Quat::from_rotation_z(if v.x.abs() > v.y.abs() { 1.75 } else { 0.2 });
            for (d, taille, k) in [
                (Vec2::ZERO, Vec2::new(3.4, 1.5), Color::srgb(0.34, 0.23, 0.13)),
                (Vec2::new(0.0, 0.0), Vec2::new(3.2, 0.12), Color::srgb(0.22, 0.14, 0.08)),
                (Vec2::new(-1.0, 0.95), Vec2::new(1.1, 0.22), Color::srgb(0.16, 0.10, 0.06)),
                (Vec2::new(-1.0, -0.95), Vec2::new(1.1, 0.22), Color::srgb(0.16, 0.10, 0.06)),
                (Vec2::new(2.5, 0.35), Vec2::new(1.7, 0.14), Color::srgb(0.30, 0.20, 0.11)),
                (Vec2::new(2.5, -0.35), Vec2::new(1.7, 0.14), Color::srgb(0.30, 0.20, 0.11)),
            ] {
                c.spawn((
                    Decor,
                    Marque::Barriere,
                    Sprite { color: k, custom_size: Some(taille * METRE), ..default() },
                    Transform::from_translation((la + (tour * (d * METRE).extend(0.0)).truncate()).extend(if d == Vec2::ZERO {
                        8.0 + taille.x * -0.1
                    } else {
                        8.1
                    }))
                    .with_rotation(tour),
                    Visibility::Hidden,
                ));
            }
        }
        c.spawn((
            Decor,
            Text2d::new(format!("vers {}", b.w.lieux[l].nom)),
            TextFont { font: f.police.clone().into(), font_size: FontSize::Px(40.0), ..default() },
            TextColor(Color::srgb(0.97, 0.92, 0.78)),
            ancre,
            Transform::from_translation((v * 0.985 + ecart * 2.6 * METRE).extend(62.0)).with_scale(Vec3::splat(0.45)),
        ));
    }
}

fn avancer(mut p: ResMut<Partie>, mut coffre: ResMut<Coffre>, rideau: Res<Rideau>, mut poids: ResMut<poids::Poids>, mut gens: Query<&mut Silhouette>) {
    // Un coup lourd arrête tout, le temps qu'on le sente.
    let retenu = poids.retenir();
    // Et rien n'arrive derrière le rideau : on ne meurt pas sans le voir.
    poids.fige = retenu || p.pause || p.page.is_some() || coffre.menu.is_some() || rideau.ouvert() == 0.0;
    if poids.fige { for mut s in &mut gens { s.avant = s.apres; } return; }
    // Le grand monde vit au temps réel : la boucle frappe à vingt tics par seconde, et `temps_reel`
    // garde le reste entre deux tics ; quand une année s'achève, le mot le dit à l'écran.
    if let Some(mot) = coffre.grand_temps_reel(1.0 / TICS_PAR_SECONDE as f32) { coffre.dire(mot); }
    for _ in 0..VITESSES[p.vitesse] {
        p.b.tic();
        // Un coup reçu ou une visite ramène à la vitesse normale : on ne meurt pas en accéléré.
        if p.vitesse > 0 && !p.b.a_terre(p.b.moi) && (p.b.alerte == p.b.tic || p.b.corps_de(p.b.moi).is_some_and(|c| c.touche == p.b.tic)) { p.vitesse = 0; break; }
    }
    for mut s in &mut gens {
        let Some(c) = p.b.corps_de(s.qui) else { continue };
        s.avant = s.apres;
        s.apres = ecran(c.x, c.y);
    }
    if p.vitesse == 0 { poids.arreter(&p.b); }
}

/// Le toit se lève sur les pièces où se tient l'un des nôtres.
fn decouvrir(p: Res<Partie>, mut toits: Query<(&Toit, &mut Visibility), Without<Foyer>>, mut foyers: Query<(&Foyer, &mut Visibility), Without<Toit>>) {
    let nuit = !(7..19).contains(&p.b.heure().0);
    for (t, mut v) in &mut toits { let n = if p.b.pieces.contains(&t.0) || p.b.brule(t.0) { Visibility::Hidden } else { Visibility::Inherited }; if *v != n { *v = n; } }
    for (t, mut v) in &mut foyers { let n = if nuit && p.b.pieces.contains(&t.0) { Visibility::Inherited } else { Visibility::Hidden }; if *v != n { *v = n; } }
}

/// Les croix viennent et s'effacent avec les malades, la barrière avec l'ordre du seigneur.
fn marquer(p: Res<Partie>, mut marques: Query<(&Marque, &mut Visibility)>) {
    for (m, mut v) in &mut marques {
        let vu = match m { Marque::Croix(n) => *n < p.b.plan.batiments.len() && !p.b.pieces.contains(n) && p.b.marquee(*n), Marque::Barriere => p.b.barree() };
        let n = if vu { Visibility::Inherited } else { Visibility::Hidden };
        if *v != n { *v = n; }
    }
}

/// La mule regarde vers nous, et n'arrive jamais tout à fait.
fn mener(p: Res<Partie>, temps: Res<Time>, mut mule: Single<(&mut Transform, &mut Visibility), With<Mule>>, mut ballots: Query<&mut Visibility, (With<Ballots>, Without<Mule>)>) {
    let Some((x, y)) = p.b.commerce.ou_est_la_mule() else { *mule.1 = Visibility::Hidden; return };
    let (mut la, cachee) = (ecran(x, y), *mule.1 == Visibility::Hidden);
    // À l'arrêt, elle se tient à côté, pas sur nos pieds.
    if let Some(c) = p.b.corps_de(p.b.moi) {
        let (moi, pres) = (ecran(c.x, c.y), 1.3 * METRE);
        if la.distance(moi) < pres { la = moi + (la - moi).try_normalize().unwrap_or(Vec2::new(0.9, -0.44)) * pres; }
    }
    let t = &mut mule.0;
    let ici = t.translation.truncate();
    let loin = ici.distance(la) > 6.0 * METRE || cachee;
    t.translation = if loin { la } else { ici.lerp(la, (8.0 * temps.delta_secs()).min(1.0)) }.extend(9.5);
    if let Some(c) = p.b.corps_de(p.b.moi) {
        let v = ecran(c.x, c.y) - t.translation.truncate();
        if v.length() > 0.4 * METRE { t.rotation = t.rotation.slerp(Quat::from_rotation_z(v.y.atan2(v.x) - std::f32::consts::FRAC_PI_2), 0.15); }
    }
    *mule.1 = Visibility::Inherited;
    for mut b in &mut ballots { *b = if p.b.commerce.charge() > 0 { Visibility::Inherited } else { Visibility::Hidden }; }
}

/// Les chiffres et les taches que laissent les coups.
fn frapper(mut c: Commands, p: Res<Partie>, f: Res<Formes>, temps: Res<Time>, vue: Single<&Projection, With<Vue>>, mut vu: Local<u64>, mut taches: Local<VecDeque<Entity>>, mut scene: Local<u32>, mut chiffres: Query<(Entity, &mut Chiffre, &mut Transform, &mut TextColor)>) {
    let zoom = if let Projection::Orthographic(o) = *vue { o.scale } else { 1.0 };
    for (e, mut n, mut t, mut k) in &mut chiffres {
        n.0 -= temps.delta_secs();
        if n.0 <= 0.0 { c.entity(e).despawn(); continue; }
        t.translation.y += 14.0 * temps.delta_secs();
        k.0.set_alpha((n.0 * 2.0).min(1.0));
    }
    if *scene != p.b.scene { *scene = p.b.scene; for e in taches.drain(..) { c.entity(e).despawn(); } }
    for k in p.b.coups.iter().filter(|k| k.tic > *vu) {
        let v = ecran(k.x, k.y);
        let (mot, couleur) = if k.degats == PARE { ("paré".into(), Color::srgb(0.98, 0.94, 0.70)) } else if k.degats <= 0 { ("manqué".into(), Color::srgb(0.80, 0.82, 0.86)) } else if k.sur == p.b.moi { (k.degats.to_string(), Color::srgb(1.0, 0.42, 0.34)) } else { (k.degats.to_string(), Color::srgb(1.0, 0.86, 0.50)) };
        let taille = if k.degats >= 20 { 38.0 } else { 26.0 };
        c.spawn((Chiffre(0.9), Text2d::new(mot), TextFont { font: f.police.clone().into(), font_size: FontSize::Px(taille), ..default() }, TextColor(couleur), Transform::from_translation((v + Vec2::new((k.tic % 7) as f32 - 3.0, 14.0)).extend(61.0)).with_scale(Vec3::splat(zoom * 0.95))));
        if k.degats >= 12 || k.sanglant && k.degats > 0 {
            let ici = v + Vec2::new((k.tic * 37 % 17) as f32 - 8.0, (k.tic * 53 % 17) as f32 - 8.0);
            let r = 0.4 + k.degats as f32 / 40.0 * if k.sanglant { 1.3 } else { 0.6 };
            taches.push_back(c.spawn((Tache(true), Mesh2d(f.ombre.clone()), MeshMaterial2d(f.sang.clone()), Transform::from_translation(ici.extend(1.0 + (k.tic % 100) as f32 * 0.001)).with_scale(Vec3::splat(r)).with_rotation(Quat::from_rotation_z(k.tic as f32)))).id());
            if taches.len() > 200 && let Some(e) = taches.pop_front() { c.entity(e).despawn(); }
        }
    }
    // Le feu : une lueur blanche, puis de la cendre.
    for &(_, (x, y)) in p.b.feux.iter().filter(|k| k.0 > *vu) {
        let v = ecran(x, y);
        for (r, k, t) in [(7.0, Color::linear_rgba(2.0, 0.5, 0.15, 1.0), 0.8), (4.0, Color::linear_rgba(2.0, 1.4, 0.5, 1.0), 0.6), (2.6, Color::linear_rgba(3.0, 3.0, 3.0, 1.0), 0.45)] {
            c.spawn((Eclat(t), Sprite { image: f.halo.clone(), color: k, custom_size: Some(Vec2::splat(r * 2.0 * METRE)), ..default() }, Transform::from_translation(v.extend(60.0 - r / 10.0))));
        }
        taches.push_back(c.spawn((Tache(false), Mesh2d(f.ombre.clone()), MeshMaterial2d(f.noir.clone()), Transform::from_translation(v.extend(1.2)).with_scale(Vec3::splat(3.0)))).id());
    }
    *vu = p.b.tic;
}

/// L'éclat du feu s'éteint en grandissant.
fn eteindre(mut c: Commands, temps: Res<Time>, mut eclats: Query<(Entity, &mut Eclat, &mut Transform, &mut Sprite)>) {
    for (e, mut k, mut t, mut s) in &mut eclats {
        k.0 -= temps.delta_secs();
        if k.0 <= 0.0 { c.entity(e).despawn(); continue; }
        t.scale *= 1.0 + temps.delta_secs() * 0.8;
        let a = s.color.alpha();
        s.color.set_alpha(a * (1.0 - temps.delta_secs() * 2.0).max(0.0));
    }
}

fn eclairer(p: Res<Partie>, mut nuit: Single<&mut Sprite, With<Nuit>>, mut lueurs: Query<(&Lueur, &mut Visibility)>) {
    let (h, m) = p.b.heure();
    let h = h as f32 + m as f32 / 60.0;
    let noir = if h < 12.0 { (7.5 - h) / 2.5 } else { (h - 18.5) / 2.5 }.clamp(0.0, 1.0);
    // Sous un toit, il y a du feu : on y voit mieux, et la lampe de la porte ne cache plus la pièce.
    // Un peu d'or au lever et au coucher.
    let or = (1.0 - (noir - 0.35).abs() / 0.35).clamp(0.0, 1.0);
    nuit.color = Color::srgba(0.03 + 0.45 * or, 0.05 + 0.18 * or, 0.16, noir * if ciel::sous_un_toit(&p.b) { 0.42 } else { 0.78 } + or * 0.04);
    // Sans connaissance, on ne voit presque plus rien.
    if !p.b.temoin && (p.b.a_terre(p.b.moi) || !p.b.w.vivant(p.b.moi)) { nuit.color = Color::srgba(0.07, 0.01, 0.02, 0.72); }
    for (l, mut v) in &mut lueurs { v.set_if_neq(if noir > 0.5 && !p.b.pieces.contains(&l.0) { Visibility::Inherited } else { Visibility::Hidden }); }
}

/// Ouvre la page qu'une photo demande, comme le ferait le joueur.
fn feuilleter(mut pose: ResMut<Pose>, temps: Res<Time>, mut touches: ResMut<ButtonInput<KeyCode>>) { if temps.elapsed_secs() > 1.0 && let Some(k) = pose.page.take() { touches.press(k); } }

/// Tient la pose qu'une photo demande.
fn poser(pose: Res<Pose>, mut p: ResMut<Partie>, relief: Res<Relief>, cam: Single<(&mut Transform, &mut Projection), With<Vue>>, mut panneaux: Query<&mut Node, Without<ChildOf>>, mut base: Local<Option<f32>>) {
    if pose.nu { for mut n in &mut panneaux { n.display = Display::None; } }
    let (Some(k), (mut c, mut vue)) = (pose.cadre, cam.into_inner()) else { return };
    p.suivre = false;
    (c.translation.x, c.translation.y) = ((k.x - COTE as f32 / 2.0) * METRE, (COTE as f32 / 2.0 - k.y) * METRE);
    if let Projection::Orthographic(o) = &mut *vue { let z = *base.get_or_insert(o.scale) / k.z; o.scale = relief.crans.map_or(z, |c| c.caler(z, 0.0)); }
}

/// Une photo de ce qu'on voit, la partie ou l'écran de départ : celle qu'on a demandée en lançant, ou celle de F12.
fn photographier(mut c: Commands, mut photo: ResMut<accueil::Photo>, p: Option<Res<Partie>>, touches: Res<ButtonInput<KeyCode>>, temps: Res<Time>, rideau: Res<Rideau>, prises: Query<(), With<Screenshot>>, vernie: Query<(), With<pixel::vernis::Vernis>>, mut sortie: MessageWriter<AppExit>, mut prise: Local<bool>,
    mut depuis: Local<Option<(f32, u32)>>) {
    let t = temps.elapsed_secs();
    if touches.just_pressed(KeyCode::F12) { c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("photo-{}.png", p.map_or(0, |p| p.b.tic)))); }
    // La demande disparaît quand l'image est sur le disque : on ne quitte pas avant.
    if *prise && prises.is_empty() { sortie.write(AppExit::Success); }
    // Les premières images chargent tout : on ne compte qu'une fois le rideau levé.
    if rideau.ouvert() < 1.0 { return; }
    let (debut, n) = depuis.get_or_insert((t, 0));
    if photo.0.as_ref().is_some_and(|x| t - *debut >= x.1) && let Some((f, _)) = photo.0.take() {
        println!("{:.1} images par seconde", *n as f32 / (t - *debut).max(0.001));
        let mut e = c.spawn(Screenshot::primary_window());
        e.observe(save_to_disk(f));
        if !vernie.is_empty() { e.observe(pixel::controle::juger); }
        *prise = true;
    }
    *n += 1;
}

#[cfg(test)]
mod tests_options {
    use super::*;

    fn parse(mots: &[&str]) -> Result<Options, String> { analyser(mots.iter().map(|s| (*s).to_string())) }

    #[test]
    fn un_instantane_ouvre_en_spectateur_ou_dans_une_vie() {
        let o = parse(&["--instantane", "lieu.chr", "--rendu", "pixel"]).unwrap();
        assert_eq!(o.instantane.as_deref(), Some(std::path::Path::new("lieu.chr")));
        assert!(o.temoin && !o.nouvelle && !o.accueil() && o.pixel == Some(true));
        let o = parse(&["--regarder", "--instantane", "lieu.chr"]).unwrap();
        assert!(o.temoin && !o.nouvelle, "--regarder reste accepte sans changer la source");
        for mots in [
            vec!["--instantane", "lieu.chr", "--qui", "Bertrand Test"],
            vec!["--qui", "Bertrand Test", "--instantane", "lieu.chr"],
        ] {
            let o = parse(&mots).unwrap();
            assert!(o.qui.is_some() && !o.temoin && !o.nouvelle && !o.accueil(), "{mots:?}");
        }
        assert!(parse(&["--instantane", "lieu.chr", "--regarder", "--qui", "Bertrand Test"]).is_err());
        let o = parse(&["--instantane", "lieu.chr", "--maximum", "40"]).unwrap();
        assert_eq!(o.maximum, Some(40));
        assert!(parse(&["--maximum", "40"]).is_err(), "le maximum sans instantane ne doit pas etre ignore");
        assert!(AIDE.contains("--instantane F") && AIDE.contains("--maximum N") && AIDE.contains("#Aid"));
    }

    #[test]
    fn un_instantane_refuse_les_options_d_une_autre_partie() {
        for mots in [
            vec!["--instantane", "lieu.chr", "--nouvelle"],
            vec!["--instantane", "lieu.chr", "--graine", "4"],
            vec!["--instantane", "lieu.chr", "--reprendre", "vie.partie"],
            vec!["--instantane", "lieu.chr", "--exporter", "copie.partie"],
            vec!["--instantane", "lieu.chr", "--page", "accueil"],
        ] {
            let Err(e) = parse(&mots) else { panic!("cette combinaison doit etre refusee") };
            assert!(e.contains("--instantane") && e.contains(mots[2]), "{e}");
        }
    }

    #[test]
    fn une_session_se_demande_avec_un_instantane() {
        let o = parse(&["--instantane", "lieu.chr", "--session", "--qui", "#1"]).unwrap();
        assert!(o.session && o.instantane.is_some() && !o.accueil(), "--session va droit à la partie");
        let o = parse(&["--session", "--instantane", "lieu.chr"]).unwrap();
        assert!(o.session && o.temoin, "sans --qui, la session s'ouvre en spectateur");
        assert!(parse(&["--session"]).is_err(), "--session sans instantane ne doit pas etre ignore");
        assert!(parse(&["--session", "--reprendre", "vie.session"]).is_err());
        assert!(parse(&["--instantane", "lieu.chr", "--session", "--nouvelle"]).is_err());
        let o = parse(&["--reprendre", "vie.session"]).unwrap();
        assert_eq!(o.reprendre.as_deref(), Some(std::path::Path::new("vie.session")), "--reprendre ouvre une session par son extension");
        assert!(!o.session && !o.accueil());
        let o = parse(&["--session-de", "vie.session"]).unwrap();
        assert_eq!(o.session_de.as_deref(), Some(std::path::Path::new("vie.session")));
        assert!(!o.accueil());
        for mots in [
            vec!["--session-de", "vie.session", "--instantane", "lieu.chr"],
            vec!["--session-de", "vie.session", "--session"],
            vec!["--session-de", "vie.session", "--qui", "#1"],
            vec!["--session-de", "vie.session", "--reprendre", "autre.session"],
            vec!["--session-de", "vie.session", "--mois", "3"],
        ] {
            assert!(parse(&mots).is_err(), "{mots:?} ne doit pas se combiner");
        }
        assert!(AIDE.contains("--session") && AIDE.contains("--instantane F") && AIDE.contains("--session-de"));
    }

    #[test]
    fn le_grand_monde_se_demande_et_refuse_les_autres_sources() {
        let o = parse(&["--grand"]).unwrap();
        assert!(o.grand && !o.accueil() && !o.nouvelle && o.taille.is_none(), "--grand va droit au jeu");
        let o = parse(&["--grand", "--graine", "4", "--taille", "monde", "--annees", "100", "--qui", "#12"]).unwrap();
        assert!(o.grand && o.graine == Some(4) && o.annees == Some(100) && o.qui.is_some());
        assert_eq!(o.taille, Some(Taille::Monde));
        assert!(!o.nouvelle, "--grand --qui ne doit pas basculer en monde neuf");
        assert_eq!(parse(&["--grand", "--taille", "royaume"]).unwrap().taille, Some(Taille::Royaume));
        assert_eq!(parse(&["--grand", "--taille", "continent"]).unwrap().taille, Some(Taille::Continent));
        assert!(parse(&["--grand", "--taille", "village"]).is_err(), "le village est le petit monde");
        for mots in [
            vec!["--grand", "--instantane", "lieu.chr"],
            vec!["--grand", "--nouvelle"],
            vec!["--grand", "--reprendre", "vie.partie"],
            vec!["--grand", "--session", "--instantane", "lieu.chr"],
            vec!["--grand", "--regarder"],
            vec!["--grand", "--destin", "mage"],
            vec!["--grand", "--lieu", "Montfaucon"],
        ] {
            let Err(e) = parse(&mots) else { panic!("{mots:?} doit etre refuse") };
            assert!(e.contains("--grand"), "{e}");
        }
        assert!(AIDE.contains("--grand") && AIDE.contains("--taille"));
    }

    #[test]
    fn regarder_et_les_destins_commencent_toujours_un_monde_neuf() {
        for mots in [vec!["--regarder"], vec!["--destin", "mage"], vec!["--qui", "Bertrand"]] {
            let o = parse(&mots).unwrap();
            assert!(o.nouvelle && !o.accueil(), "{mots:?}");
        }
        assert!(parse(&["--regarder", "--qui", "Bertrand"]).is_err(), "le témoin ne doit pas ignorer silencieusement --qui");
    }
}
