//! Vivre dans un monde de Chronique. Ici, rien que l'image et les commandes : toutes les règles sont dans `chronique::bulle`.

mod betes;
mod carte;
mod ciel;
mod tir;
mod peinture;
mod sauvegarde;

use bevy::{camera::ScalingMode, input::mouse::AccumulatedMouseScroll, prelude::*, render::view::screenshot::{save_to_disk, Screenshot}, sprite::Anchor, window::PrimaryWindow};
use chronique::{bulle::{combat::*, plan::{Usage, COTE}, *}, export::couleurs, modele::*};
use sauvegarde::*;
use std::{collections::{HashMap, VecDeque}, path::PathBuf};

/// Un peu plus grands que nature : on doit les reconnaître de loin.
const CARRURE: f32 = 1.5;
/// Unités à l'écran par mètre.
const METRE: f32 = 16.0;
const VITESSES: [u32; 3] = [1, 4, 16];

const AIDE: &str = "Usage : cargo run -- [options]
Sans option, reprend la dernière partie jouée, ou en commence une.

  --graine N   même graine, même monde ; reprend la partie de ce monde s'il y en a une
  --nouvelle   recommence, sans toucher à l'ancienne partie
  --annees N   ce que le monde a vécu avant ton arrivée (défaut : 50)
  --lieu NOM   où tu arrives (défaut : le lieu le plus peuplé)
  --reprendre F  reprend cette partie-là
  --exporter F   copie la partie dans ce fichier, puis quitte
  --importer F   ajoute cette partie aux tiennes, et la reprend
  --sans-auto    pas de sauvegarde automatique cette fois-ci
  --parties D    le dossier des parties
  --photo F    prend une image après trois secondes (ou --apres N), puis quitte
  --heure N    laisse passer les heures avant de commencer";

#[derive(Default)]
struct Options { graine: Option<u64>, annees: Option<i32>, nouvelle: bool, reprendre: Option<PathBuf>, exporter: Option<PathBuf>, importer: Option<PathBuf>, sans_auto: bool, parties: Option<PathBuf>, lieu: Option<String>, photo: Option<String>, apres: u64, heure: Option<u64> }

fn options() -> Result<Options, String> {
    let mut o = Options { apres: 3, ..default() };
    let mut a = std::env::args().skip(1);
    while let Some(k) = a.next() {
        let mut suite = || a.next().ok_or(format!("Il manque une valeur après {k}."));
        let nombre = |v: String| v.parse::<u64>().map_err(|_| format!("« {v} » n'est pas un nombre."));
        match k.as_str() {
            "--graine" => o.graine = Some(nombre(suite()?)?),
            "--annees" => o.annees = Some(nombre(suite()?)?.min(1000) as i32),
            "--nouvelle" => o.nouvelle = true,
            "--sans-auto" => o.sans_auto = true,
            "--reprendre" => o.reprendre = Some(suite()?.into()),
            "--exporter" => o.exporter = Some(suite()?.into()),
            "--importer" => o.importer = Some(suite()?.into()),
            "--parties" => o.parties = Some(suite()?.into()),
            "--heure" => o.heure = Some(nombre(suite()?)? % 24),
            "--lieu" => o.lieu = Some(suite()?),
            "--apres" => o.apres = nombre(suite()?)?,
            "--photo" => o.photo = Some(suite()?),
            _ => return Err(format!("Option inconnue : {k}")),
        }
    }
    Ok(o)
}

#[derive(Resource)]
struct Partie { b: Bulle, vitesse: usize, pause: bool, choisi: Option<Pid>, suivre: bool, page: Option<Page>, photo: Option<(String, f32)> }

#[derive(Resource)]
struct Formes { corps: Handle<Mesh>, tete: Handle<Mesh>, ombre: Handle<Mesh>, jambes: Handle<Mesh>, lame: Handle<Mesh>, acier: Handle<ColorMaterial>, dorure: Handle<ColorMaterial>, bois: Handle<ColorMaterial>, rouge: Handle<ColorMaterial>, sang: Handle<ColorMaterial>, noir: Handle<ColorMaterial>, peaux: Vec<Handle<ColorMaterial>>, habits: HashMap<u32, Handle<ColorMaterial>>, police: Handle<Font>, halo: Handle<Image>, maisons: Vec<Color> }

#[derive(Resource, Default)]
struct Presents(HashMap<Pid, Entity>);

/// Où était quelqu'un au tic d'avant, et où il est : on dessine entre les deux.
#[derive(Component)]
struct Silhouette { qui: Pid, avant: Vec2, apres: Vec2 }
/// Les morceaux d'une silhouette qui bougent ou apparaissent quand on se bat.
#[derive(Component, Clone, Copy, PartialEq)]
enum Piece { Tete, Jambes, Poing, Arme, Garde, Arc, Crosse, Douleur }
/// Un chiffre qui monte au-dessus d'un coup, et le temps qu'il lui reste.
#[derive(Component)]
struct Chiffre(f32);
/// Le feu du don, et le temps qu'il lui reste.
#[derive(Component)]
struct Eclat(f32);
/// Une jauge du corps : un membre, ou le sang après le dernier.
#[derive(Component)]
struct Jauge(usize);
#[derive(Component)]
struct Anneau;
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
#[derive(Clone, Copy)]
enum Page { Aide, Vie(usize) }

const TOUCHES: &str = "LES TOUCHES

Clic droit : aller, parler, entrer, ouvrir un coffre. Un bout de route mène ailleurs.
Clic gauche : regarder.   1 à 9 : répondre, quand on te propose un choix.
F : attaquer, ou marcher sur la bête la plus proche ; morte, on la dépèce.   G : garde.   Y : l'arc au dos, ou en main.   B : panser.   E : fouiller, ou équiper un des tiens.
K : détrousser.   R : recruter.   Tab : toi, puis chacun des tiens.   H : qu'ils attendent ou te suivent.
V : travailler.   T : laisser passer une année.   P : payer.   X : s'arrêter.
N : bâtir. Au bord d'une route, un hameau ou un camp ; chez toi, l'agrandir.
J : le don, si tu le portes. Chaque fois, il te prend des années.
M : la carte.   L : le récit de ta vie.   F9 : les parties.
Espace : pause.   1 2 3 : vitesse.   C : revenir sur toi.   Molette : zoom.

Une maison vide s'achète : va frapper à sa porte.";

#[derive(Component, PartialEq, Clone, Copy)]
enum Ecrit { Temps, Fiche, Journal, Parole, Menu }

fn ecran(x: i32, y: i32) -> Vec2 { let m = COTE * CASE / 2; Vec2::new((x - m) as f32, (m - y) as f32) * METRE / CASE as f32 }
fn terrain(v: Vec2) -> (i32, i32) { let m = COTE * CASE / 2; let k = CASE as f32 / METRE; ((v.x * k) as i32 + m, m - (v.y * k) as i32) }

fn main() {
    let o = options().unwrap_or_else(|e| { eprintln!("{e}\n\n{AIDE}"); std::process::exit(2) });
    let (b, coffre) = ouvrir(&o).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) });
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(Window { title: "Chronique".into(), resolution: (1440, 900).into(), ..default() }), ..default() }))
        .insert_resource(ClearColor(Color::srgb(0.10, 0.12, 0.09)))
        .insert_resource(Time::<Fixed>::from_hz(TICS_PAR_SECONDE as f64))
        .insert_resource(Partie { b, vitesse: 0, pause: false, choisi: None, suivre: true, page: None, photo: o.photo.map(|f| (f, o.apres as f32)) })
        .insert_resource(coffre)
        .init_resource::<Presents>()
        .init_resource::<Survol>()
        .add_systems(Startup, (preparer, betes::preparer, ciel::preparer, tir::preparer))
        .add_systems(FixedUpdate, (avancer, betes::suivre).chain())
        .add_systems(Update, (choisir, souris, clavier, carte::ouvrir, planter, peupler, (betes::lacher, betes::courir, tir::voler, ciel::tomber, ciel::voiler).chain(), dessiner, (decouvrir, marquer), mener, frapper, eteindre, camera, eclairer, ecrire, jauger, photographier).chain())
        .add_systems(Last, tenir_a_jour)
        .run();
    relancer();
}

fn preparer(mut c: Commands, partie: Res<Partie>, mut mailles: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>, mut polices: ResMut<Assets<Font>>, mut images: ResMut<Assets<Image>>) {
    let b = &partie.b;
    let maisons: Vec<Color> = couleurs(&b.w).iter().map(|h| Srgba::hex(h).map_or(Color::WHITE, Color::from)).collect();
    c.spawn((Camera2d, Projection::from(OrthographicProjection { scaling_mode: ScalingMode::WindowSize, scale: 0.55, ..OrthographicProjection::default_2d() })));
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
    c.spawn((cadre(Node { top: px(14), left: px(14), ..default() }), fond, children![(Ecrit::Temps, Text::new(""), lettre(20.0), encre)]));
    c.spawn((cadre(Node { top: px(14), right: px(14), max_width: px(320), ..default() }), fond, children![(Ecrit::Fiche, Text::new(""), lettre(16.0), encre)]));
    c.spawn((cadre(Node { bottom: px(14), right: px(14), flex_direction: FlexDirection::Column, ..default() }), fond)).with_children(|c| {
        for k in 0..=MEMBRES.len() {
            let nom = MEMBRES.get(k).map_or("sang", |m| m.nom());
            c.spawn((Node { align_items: AlignItems::Center, column_gap: px(10), margin: UiRect::top(px(1)), ..default() }, children![
                (Text::new(nom), lettre(13.0), encre, Node { width: px(96), ..default() }),
                (Node { width: px(150), height: px(7), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.10)), children![(Jauge(k), Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(Color::WHITE))]),
            ]));
        }
    });
    c.spawn((cadre(Node { bottom: px(14), left: px(14), max_width: px(460), ..default() }), fond, children![(Ecrit::Journal, Text::new(""), lettre(14.0), encre)]));
    c.spawn((Node { position_type: PositionType::Absolute, bottom: px(90), width: percent(100), justify_content: JustifyContent::Center, ..default() },
        children![(Node { max_width: px(620), padding: UiRect::axes(px(18), px(12)), border_radius: BorderRadius::all(px(6)), ..default() }, fond, children![(Ecrit::Parole, Text::new(""), lettre(19.0), encre)])]));

    c.spawn((GlobalZIndex(5), Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
        children![(Node { max_width: px(760), padding: UiRect::axes(px(26), px(20)), border_radius: BorderRadius::all(px(8)), ..default() }, BackgroundColor(Color::srgba(0.07, 0.08, 0.10, 0.96)), children![(Ecrit::Menu, Text::new(""), lettre(18.0), encre)])]));

    let peaux = [(0.93, 0.76, 0.62), (0.85, 0.65, 0.50), (0.72, 0.52, 0.38), (0.55, 0.38, 0.27)].map(|(r, v, b)| teintes.add(Color::srgb(r, v, b))).to_vec();
    c.insert_resource(Formes {
        corps: mailles.add(Ellipse::new(0.40 * METRE, 0.25 * METRE)), tete: mailles.add(Circle::new(0.17 * METRE)), ombre: mailles.add(Ellipse::new(0.42 * METRE, 0.32 * METRE)),
        jambes: mailles.add(Capsule2d::new(0.17 * METRE, 0.55 * METRE)), lame: mailles.add(Rectangle::new(1.0, 1.0)),
        acier: teintes.add(Color::srgb(0.78, 0.79, 0.80)), dorure: teintes.add(Color::srgb(0.95, 0.76, 0.28)), bois: teintes.add(Color::srgb(0.36, 0.22, 0.12)), rouge: teintes.add(Color::srgba(0.85, 0.10, 0.08, 0.65)), sang: teintes.add(Color::srgba(0.35, 0.04, 0.03, 0.75)),
        noir: teintes.add(Color::srgba(0.0, 0.0, 0.0, 0.30)), peaux, habits: HashMap::new(), police, halo: images.add(peinture::halo()), maisons,
    });
}

/// Le sol, les lampes et les écriteaux de l'endroit où l'on arrive.
#[allow(clippy::too_many_arguments)]
fn planter(mut c: Commands, mut p: ResMut<Partie>, f: Res<Formes>, mut images: ResMut<Assets<Image>>, mut vue: Local<Option<(u32, bool)>>, decor: Query<Entity, With<Decor>>, mut la: ResMut<Presents>, mut cam: Single<&mut Transform, With<Camera2d>>, mut fenetre: Single<&mut Window, With<PrimaryWindow>>) {
    let neige = p.b.enneige();
    if *vue == Some((p.b.scene, neige)) { return; }
    // Quand la neige tombe ou fond, on repeint ; on ne change pas d'endroit pour autant.
    let ailleurs = vue.is_none_or(|v| v.0 != p.b.scene);
    *vue = Some((p.b.scene, neige));
    for e in &decor { c.entity(e).despawn(); }
    // Les silhouettes aussi : personne ne doit glisser d'un lieu à l'autre.
    if ailleurs { for (_, e) in la.0.drain() { c.entity(e).despawn(); } (p.choisi, p.suivre) = (None, true); }
    let b = &p.b;
    let m = f.maisons[b.w.lieux[b.lieu].proprietaire].to_srgba();
    c.spawn((Decor, Sprite { image: images.add(peinture::peindre(&b.plan, b.terrain(), neige, b.desert())), custom_size: Some(Vec2::splat(COTE as f32 * METRE)), ..default() }, Transform::from_xyz(0.0, 0.0, 0.0)));
    // Les lampes, devant les portes.
    let milieu = |x: (i32, i32)| ecran(x.0 * CASE + CASE / 2, x.1 * CASE + CASE / 2);
    for (n, t) in b.plan.batiments.iter().enumerate().filter(|(_, t)| !b.desert() && !matches!(t.usage, Usage::Atelier | Usage::Grenier | Usage::Ruine)) {
        c.spawn((Decor, Lueur(n), Sprite { image: f.halo.clone(), custom_size: Some(Vec2::splat(11.0 * METRE)), ..default() }, Transform::from_translation(milieu(t.porte).extend(51.0)), Visibility::Hidden));
    }
    for (n, t) in b.plan.batiments.iter().enumerate() {
        let ruine = t.usage == Usage::Ruine || b.desert();
        let (image, ou, taille) = peinture::couvrir(t, [m.red, m.green, m.blue], neige);
        let ou = ecran((ou.x * CASE as f32) as i32, (ou.y * CASE as f32) as i32);
        if !ruine { c.spawn((Decor, Toit(n), Sprite { image: images.add(image), custom_size: Some(taille * METRE), ..default() }, Transform::from_translation(ou.extend(20.0)))); }
        if t.usage == Usage::Logis && !ruine {
            let porte = milieu(t.porte);
            let la = porte + (ou - porte).normalize_or_zero() * 1.5 * METRE;
            for a in [0.8, -0.75] { c.spawn((Decor, Marque::Croix(n), Sprite { color: Color::srgba(0.95, 0.95, 0.90, 0.92), custom_size: Some(Vec2::new(2.1, 0.30) * METRE), ..default() }, Transform::from_translation(la.extend(21.0)).with_rotation(Quat::from_rotation_z(a)), Visibility::Hidden)); }
        }
        // Le feu qui éclaire la pièce, une fois le toit levé.
        if t.piece.is_some() && !ruine { c.spawn((Decor, Foyer(n), Sprite { image: f.halo.clone(), color: Color::srgba(1.0, 1.0, 1.0, 0.3), custom_size: Some(Vec2::splat(t.zone.l.max(t.zone.h) as f32 * 1.9 * METRE)), ..default() }, Transform::from_translation(ou.extend(51.0)), Visibility::Hidden)); }
        let ecriteau = b.ecriteau_de_la_ruine();
        let nom = match t.usage { Usage::Ruine => ecriteau.as_deref().unwrap_or("Des ruines"), Usage::Taverne => "Taverne", Usage::Forge => "Forge", Usage::Atelier => "Atelier", Usage::Chapelle => "Chapelle", Usage::Manoir => "Manoir", Usage::Grenier => "Grenier", Usage::Camp => "Ton camp", Usage::Logis if b.chez_nous() == Some(n) => "Chez toi", Usage::Logis if b.a_vendre(n) => "À vendre", Usage::Logis => continue };
        let z = t.zone;
        let v = ecran(z.x * CASE + z.l * CASE / 2, z.y * CASE + z.h * CASE / 2);
        c.spawn((Decor, Toit(n), Text2d::new(nom), TextFont { font: f.police.clone().into(), font_size: FontSize::Px(40.0), ..default() }, TextColor(Color::srgba(1.0, 0.97, 0.88, 0.85)), Transform::from_translation(v.extend(49.0)).with_scale(Vec3::splat(0.42))));
    }
    for (quoi, z) in &b.plan.chantiers {
        let v = ecran(z.x * CASE + z.l * CASE / 2, z.y * CASE + z.h * CASE / 2);
        c.spawn((Decor, Text2d::new(format!("Chantier : {}", quoi.nom())), TextFont { font: f.police.clone().into(), font_size: FontSize::Px(40.0), ..default() }, TextColor(Color::srgba(1.0, 0.97, 0.88, 0.70)), Transform::from_translation(v.extend(49.0)).with_scale(Vec3::splat(0.32))));
    }
    for &(l, bout) in &b.plan.sorties {
        let l = if b.route.is_some() { l } else { b.w.etape(b.lieu, l) };
        let v = milieu(bout);
        // À côté du chemin, tourné vers l'intérieur.
        let (ancre, ecart) = if v.x.abs() > v.y.abs() { (if v.x > 0.0 { Anchor::BOTTOM_RIGHT } else { Anchor::BOTTOM_LEFT }, Vec2::Y) } else { (if v.y > 0.0 { Anchor::TOP_LEFT } else { Anchor::BOTTOM_LEFT }, Vec2::X) };
        if b.route.is_none() {
            let la = v * 0.90;
            let tour = Quat::from_rotation_z(if v.x.abs() > v.y.abs() { 1.75 } else { 0.2 });
            for (d, taille, k) in [(Vec2::ZERO, Vec2::new(3.4, 1.5), Color::srgb(0.34, 0.23, 0.13)), (Vec2::new(0.0, 0.0), Vec2::new(3.2, 0.12), Color::srgb(0.22, 0.14, 0.08)), (Vec2::new(-1.0, 0.95), Vec2::new(1.1, 0.22), Color::srgb(0.16, 0.10, 0.06)), (Vec2::new(-1.0, -0.95), Vec2::new(1.1, 0.22), Color::srgb(0.16, 0.10, 0.06)), (Vec2::new(2.5, 0.35), Vec2::new(1.7, 0.14), Color::srgb(0.30, 0.20, 0.11)), (Vec2::new(2.5, -0.35), Vec2::new(1.7, 0.14), Color::srgb(0.30, 0.20, 0.11))] {
                c.spawn((Decor, Marque::Barriere, Sprite { color: k, custom_size: Some(taille * METRE), ..default() }, Transform::from_translation((la + (tour * (d * METRE).extend(0.0)).truncate()).extend(if d == Vec2::ZERO { 8.0 + taille.x * -0.1 } else { 8.1 })).with_rotation(tour), Visibility::Hidden));
            }
        }
        c.spawn((Decor, Text2d::new(format!("vers {}", b.w.lieux[l].nom)), TextFont { font: f.police.clone().into(), font_size: FontSize::Px(40.0), ..default() }, TextColor(Color::srgb(0.97, 0.92, 0.78)), ancre, Transform::from_translation((v * 0.985 + ecart * 2.6 * METRE).extend(62.0)).with_scale(Vec3::splat(0.45))));
    }
    if let Some(k) = b.corps_de(b.mene).filter(|_| ailleurs) { let v = ecran(k.x, k.y); (cam.translation.x, cam.translation.y) = (v.x, v.y); }
    fenetre.title = format!("Chronique — {}", b.endroit());
}

fn avancer(mut p: ResMut<Partie>, coffre: Res<Coffre>, mut gens: Query<&mut Silhouette>) {
    if p.pause || p.page.is_some() || coffre.menu.is_some() { for mut s in &mut gens { s.avant = s.apres; } return; }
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
}

fn habit(w: &Monde, p: Pid, moi: Pid, maisons: &[Color]) -> Color {
    let q = &w.personnes[p];
    let base = if p == moi { Color::srgb(0.88, 0.84, 0.74) } else if let Some(m) = q.maison { maisons.get(m).copied().unwrap_or(Color::WHITE) } else {
        match q.metier {
            _ if w.est_garde(p) => Color::srgb(0.42, 0.50, 0.58),
            Metier::Chevalier => Color::srgb(0.55, 0.58, 0.64), Metier::Pretre => Color::srgb(0.86, 0.83, 0.76), Metier::Marchand => Color::srgb(0.48, 0.27, 0.42),
            Metier::Artisan => Color::srgb(0.38, 0.33, 0.44), _ => Color::srgb(0.47, 0.36, 0.23),
        }
    };
    if p == moi || q.maison.is_some() { base } else { base.lighter((p % 5) as f32 * 0.025) }
}

/// Une silhouette par personne présente, ni plus ni moins.
fn peupler(mut c: Commands, p: Res<Partie>, mut f: ResMut<Formes>, mut la: ResMut<Presents>, mut teintes: ResMut<Assets<ColorMaterial>>) {
    let ici = |q: Pid| p.b.corps_de(q).is_some() || p.b.depouilles.iter().any(|d| d.qui == q);
    la.0.retain(|&q, e| { let reste = ici(q); if !reste { c.entity(*e).despawn(); } reste });
    for (qui, x, y) in p.b.corps.iter().map(|k| (k.qui, k.x, k.y)).chain(p.b.depouilles.iter().map(|d| (d.qui, d.x, d.y))) {
        if la.0.contains_key(&qui) { continue; }
        let couleur = habit(&p.b.w, qui, p.b.moi, &f.maisons);
        let cle = u32::from_le_bytes(couleur.to_srgba().to_u8_array());
        let tissu = f.habits.entry(cle).or_insert_with(|| teintes.add(couleur)).clone();
        let v = ecran(x, y);
        let e = c.spawn((Silhouette { qui, avant: v, apres: v }, Transform::from_translation(v.extend(10.0)), Visibility::Inherited, children![
            (Mesh2d(f.ombre.clone()), MeshMaterial2d(f.noir.clone()), Transform::from_xyz(1.5, -2.0, -0.2)),
            (Piece::Jambes, Mesh2d(f.jambes.clone()), MeshMaterial2d(tissu.clone()), Transform::from_xyz(0.0, -0.5 * METRE, -0.1), Visibility::Hidden),
            (Mesh2d(f.corps.clone()), MeshMaterial2d(tissu)),
            (Piece::Arme, Mesh2d(f.lame.clone()), MeshMaterial2d(f.acier.clone()), Transform::default(), Visibility::Hidden),
            // Une lame qui a un nom se reconnaît à sa garde.
            (Piece::Garde, Mesh2d(f.lame.clone()), MeshMaterial2d(f.dorure.clone()), Transform::default(), Visibility::Hidden),
            (Piece::Poing, Mesh2d(f.tete.clone()), MeshMaterial2d(f.peaux[qui % f.peaux.len()].clone()), Transform::default(), Visibility::Hidden),
            (Piece::Arc, Transform::default(), Visibility::Hidden, children![
                (Mesh2d(f.lame.clone()), MeshMaterial2d(f.bois.clone()), Transform::from_xyz(-0.21 * METRE, 0.06 * METRE, 0.0).with_rotation(Quat::from_rotation_z(0.42)).with_scale(Vec3::new(0.46 * METRE, 0.07 * METRE, 1.0))),
                (Mesh2d(f.lame.clone()), MeshMaterial2d(f.bois.clone()), Transform::from_xyz(0.21 * METRE, 0.06 * METRE, 0.0).with_rotation(Quat::from_rotation_z(-0.42)).with_scale(Vec3::new(0.46 * METRE, 0.07 * METRE, 1.0))),
                (Mesh2d(f.lame.clone()), MeshMaterial2d(f.acier.clone()), Transform::from_xyz(0.0, -0.03 * METRE, 0.0).with_scale(Vec3::new(0.82 * METRE, 0.025 * METRE, 1.0)))
            ]),
            (Piece::Crosse, Mesh2d(f.lame.clone()), MeshMaterial2d(f.bois.clone()), Transform::default(), Visibility::Hidden),
            (Piece::Douleur, Mesh2d(f.corps.clone()), MeshMaterial2d(f.rouge.clone()), Transform::from_xyz(0.0, 0.0, 0.3), Visibility::Hidden),
            (Piece::Tete, Mesh2d(f.tete.clone()), MeshMaterial2d(f.peaux[qui % f.peaux.len()].clone()), Transform::from_xyz(0.0, 0.6, 0.2)),
            (Nom, Text2d::new(p.b.w.personnes[qui].prenom.clone()), TextFont { font: f.police.clone().into(), font_size: FontSize::Px(28.0), ..default() }, TextColor(Color::WHITE), Anchor::BOTTOM_CENTER, Transform::from_xyz(0.0, 9.0, 60.0).with_scale(Vec3::splat(0.25)), Visibility::Hidden)
        ])).id();
        la.0.insert(qui, e);
    }
}

#[allow(clippy::type_complexity)]
fn dessiner(
    p: Res<Partie>, temps: Res<Time<Fixed>>, mut gens: Query<(&Silhouette, &mut Transform, &mut Visibility, &Children)>,
    mut noms: Query<(&mut Transform, &mut Visibility, &mut TextColor), (With<Nom>, Without<Silhouette>, Without<Piece>)>, mut pieces: Query<(&Piece, &mut Transform, &mut Visibility), Without<Silhouette>>, mut anneau: Single<(&mut Transform, &mut Visibility), (With<Anneau>, Without<Silhouette>, Without<Nom>, Without<Piece>)>,
    vue: Single<&Projection, With<Camera2d>>, survol: Res<Survol>,
) {
    let zoom = if let Projection::Orthographic(o) = *vue { o.scale } else { 1.0 };
    let mut la = false;
    for (s, mut t, mut v, enfants) in &mut gens {
        let corps = p.b.corps_de(s.qui);
        let (cap, ou, dedans) = match corps { Some(c) => (c.cap, (c.x, c.y), c.dedans.is_some()), None => p.b.depouilles.iter().find(|d| d.qui == s.qui).map_or(((0, 0), (0, 0), false), |d| (d.cap, (d.x, d.y), false)) };
        let dedans = dedans || p.b.cache(ou);
        let couche = corps.is_none_or(|c| c.sante.jambes_perdues() == 2 || matches!(c.fait, Fait::Dort | Fait::SeRemet) && c.elan().is_none() && s.avant == s.apres && p.b.plan.dans((c.x / CASE, c.y / CASE)).is_some()) || p.b.a_terre(s.qui);
        let ici = s.avant.lerp(s.apres, temps.overstep_fraction());
        t.translation = ici.extend(if couche { 9.0 } else { 10.0 });
        if cap != (0, 0) { t.rotation = t.rotation.slerp(Quat::from_rotation_z((-cap.1 as f32).atan2(cap.0 as f32) - std::f32::consts::FRAC_PI_2), 0.2); }
        t.scale = Vec3::splat(CARRURE * (0.55 + 0.45 * (p.b.w.age(s.qui).min(17) as f32 / 17.0)));
        v.set_if_neq(if dedans { Visibility::Hidden } else { Visibility::Inherited });
        for e in enfants.iter() {
            if let Ok((piece, mut m, mut mv)) = pieces.get_mut(e) {
                let vu = match piece {
                    Piece::Tete => { m.translation.y = if couche { 0.36 * METRE } else { 0.6 }; true }
                    Piece::Jambes => couche,
                    Piece::Douleur => corps.is_some_and(|c| c.touche > 0 && p.b.tic - c.touche < 4),
                    Piece::Arc | Piece::Crosse => corps.is_some_and(|c| {
                        let jet = p.b.w.personnes[s.qui].jet;
                        // Tendu devant soi, ou en travers du dos.
                        let tend = p.b.vise(s.qui);
                        let axe = Quat::from_rotation_z(if tend { 0.0 } else { 0.55 });
                        let y = if tend { 0.46 } else { -0.16 };
                        let croc = *piece == Piece::Crosse;
                        *m = Transform { translation: Vec3::new(0.0, y * METRE, if tend { 0.25 } else { 0.12 }) + axe * Vec3::new(0.0, if croc { -0.12 * METRE } else { 0.0 }, 0.01), rotation: axe, scale: if croc { Vec3::new(0.09 * METRE, 0.62 * METRE, 1.0) } else if jet == Jet::Arbalete { Vec3::new(0.72, 0.8, 1.0) } else { Vec3::ONE } };
                        !couche && c.dedans.is_none() && if croc { jet == Jet::Arbalete } else { jet != Jet::Rien }
                    }),
                    Piece::Poing | Piece::Arme | Piece::Garde => corps.is_some_and(|c| {
                        // Au travail, chacun a son outil, et le lève de temps en temps.
                        let outil = p.b.outil(c).filter(|_| s.avant == s.apres);
                        let geste = outil.and_then(|_| { let t = (p.b.tic + s.qui as u64 * 7) % 32; (t < 10).then_some(t as f32 / 10.0) });
                        // De droite à gauche, le temps d'un élan.
                        let fin = c.elan().map(|t| 1.0 - (t.saturating_sub(p.b.tic) as f32 - temps.overstep_fraction()).clamp(0.0, ELAN as f32) / ELAN as f32).or(geste);
                        let arme = if let Some(o) = outil { o } else if c.degaine || s.qui == p.b.moi || p.b.bande.contains(&s.qui) { c.arme } else { Arme::Poings };
                        let (l, h) = match arme { Arme::Poings => (0.0, 0.0), Arme::Gourdin => (0.13, 0.65), Arme::Couteau => (0.08, 0.38), Arme::Marteau => (0.20, 0.55), Arme::Fourche => (0.09, 1.25), Arme::Epee => (0.10, 0.95) };
                        let angle = fin.map_or(-0.5, |f| -1.3 + 2.4 * f * f);
                        let bras = 0.30 + if fin.is_some() { 0.18 } else { 0.0 };
                        let axe = Quat::from_rotation_z(angle);
                        let (poing, garde) = (*piece == Piece::Poing, *piece == Piece::Garde);
                        let loin = if poing { bras } else if garde { bras + 0.10 } else { bras + h * 0.35 };
                        *m = Transform { translation: (Vec3::new(0.20, 0.0, 0.0) + axe * Vec3::new(0.0, loin, 0.0)) * METRE + Vec3::Z * if poing { 0.16 } else if garde { 0.155 } else { 0.15 }, rotation: axe, scale: if poing { Vec3::splat(0.5) } else if garde { Vec3::new(0.34 * METRE, 0.09 * METRE, 1.0) } else { Vec3::new(l * METRE, h * METRE, 1.0) } };
                        !couche && !p.b.vise(s.qui) && if poing { c.en_combat() || arme != Arme::Poings } else if garde { outil.is_none() && arme == Arme::Epee && p.b.w.relique_de(s.qui, Chose::Lame).is_some() } else { arme != Arme::Poings }
                    }),
                };
                mv.set_if_neq(if vu { Visibility::Inherited } else { Visibility::Hidden });
                continue;
            }
            let Ok((mut n, mut nv, mut encre)) = noms.get_mut(e) else { continue };
            // Le nom reste droit et lisible, quel que soit le zoom.
            let droit = t.rotation.inverse();
            n.rotation = droit;
            n.scale = Vec3::splat(zoom * 0.5 / t.scale.x);
            n.translation = (droit * Vec3::new(0.0, 11.0 / t.scale.x, 0.0)).with_z(60.0);
            let teinte = if p.b.hostile(s.qui) { Color::srgb(1.0, 0.45, 0.36) } else if p.b.bande.contains(&s.qui) { Color::srgb(0.62, 0.90, 0.58) } else if p.b.camp_adverse(s.qui) == Some(false) { Color::srgb(0.55, 0.78, 1.0) } else { Color::WHITE };
            if encre.0 != teinte { encre.0 = teinte; }
            nv.set_if_neq(if s.qui == p.b.moi || p.b.hostile(s.qui) || p.b.camp_adverse(s.qui).is_some() || p.b.bande.contains(&s.qui) || p.choisi == Some(s.qui) || survol.0 == Some(s.qui) { Visibility::Inherited } else { Visibility::Hidden });
        }
        if s.qui == p.choisi.unwrap_or(p.b.mene) && !dedans { anneau.0.translation = ici.extend(5.0); la = true; }
    }
    *anneau.1 = if la { Visibility::Inherited } else { Visibility::Hidden };
}

/// Le toit se lève sur les pièces où se tient l'un des nôtres.
fn decouvrir(p: Res<Partie>, mut toits: Query<(&Toit, &mut Visibility), Without<Foyer>>, mut foyers: Query<(&Foyer, &mut Visibility), Without<Toit>>) {
    let nuit = !(7..19).contains(&p.b.heure().0);
    for (t, mut v) in &mut toits { let n = if p.b.pieces.contains(&t.0) { Visibility::Hidden } else { Visibility::Inherited }; if *v != n { *v = n; } }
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
fn frapper(mut c: Commands, p: Res<Partie>, f: Res<Formes>, temps: Res<Time>, vue: Single<&Projection, With<Camera2d>>, mut vu: Local<u64>, mut taches: Local<VecDeque<Entity>>, mut scene: Local<u32>, mut chiffres: Query<(Entity, &mut Chiffre, &mut Transform, &mut TextColor)>) {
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
        let (mot, couleur) = if k.degats == 0 { ("paré".into(), Color::srgb(0.80, 0.82, 0.86)) } else if k.sur == p.b.moi { (k.degats.to_string(), Color::srgb(1.0, 0.42, 0.34)) } else { (k.degats.to_string(), Color::srgb(1.0, 0.86, 0.50)) };
        let taille = if k.degats >= 20 { 38.0 } else { 26.0 };
        c.spawn((Chiffre(0.9), Text2d::new(mot), TextFont { font: f.police.clone().into(), font_size: FontSize::Px(taille), ..default() }, TextColor(couleur), Transform::from_translation((v + Vec2::new((k.tic % 7) as f32 - 3.0, 14.0)).extend(61.0)).with_scale(Vec3::splat(zoom * 0.95))));
        if k.degats >= 12 || k.sanglant && k.degats > 0 {
            let ici = v + Vec2::new((k.tic * 37 % 17) as f32 - 8.0, (k.tic * 53 % 17) as f32 - 8.0);
            let r = 0.4 + k.degats as f32 / 40.0 * if k.sanglant { 1.3 } else { 0.6 };
            taches.push_back(c.spawn((Mesh2d(f.ombre.clone()), MeshMaterial2d(f.sang.clone()), Transform::from_translation(ici.extend(1.0 + (k.tic % 100) as f32 * 0.001)).with_scale(Vec3::splat(r)).with_rotation(Quat::from_rotation_z(k.tic as f32)))).id());
            if taches.len() > 200 && let Some(e) = taches.pop_front() { c.entity(e).despawn(); }
        }
    }
    // Le feu : une lueur blanche, puis de la cendre.
    for &(_, (x, y)) in p.b.feux.iter().filter(|k| k.0 > *vu) {
        let v = ecran(x, y);
        for (r, k, t) in [(7.0, Color::linear_rgba(2.0, 0.5, 0.15, 1.0), 0.8), (4.0, Color::linear_rgba(2.0, 1.4, 0.5, 1.0), 0.6), (2.6, Color::linear_rgba(3.0, 3.0, 3.0, 1.0), 0.45)] {
            c.spawn((Eclat(t), Sprite { image: f.halo.clone(), color: k, custom_size: Some(Vec2::splat(r * 2.0 * METRE)), ..default() }, Transform::from_translation(v.extend(60.0 - r / 10.0))));
        }
        taches.push_back(c.spawn((Mesh2d(f.ombre.clone()), MeshMaterial2d(f.noir.clone()), Transform::from_translation(v.extend(1.2)).with_scale(Vec3::splat(3.0)))).id());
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

/// Ton corps, toujours sous les yeux : du vert au rouge ; vides quand le membre ne sert plus.
fn jauger(p: Res<Partie>, mut jauges: Query<(&Jauge, &mut Node, &mut BackgroundColor)>) {
    let s = p.b.corps_de(p.b.mene).map(|c| &c.sante);
    for (j, mut n, mut f) in &mut jauges {
        let part = s.map_or(0.0, |s| match MEMBRES.get(j.0) { Some(&m) => s.vie(m) as f32 / m.plein() as f32, None => s.sang as f32 / 1000.0 }).clamp(0.0, 1.0);
        let large = percent(part * 100.0);
        if n.width != large { n.width = large; }
        let k = if j.0 == MEMBRES.len() { Color::srgb(0.72, 0.16, 0.14) } else { Color::srgb(0.85 - 0.40 * part, 0.30 + 0.38 * part, 0.28) };
        if f.0 != k { f.0 = k; }
    }
}

/// Qui est sous le curseur.
#[derive(Resource, Default)]
struct Survol(Option<Pid>);

fn souris(mut p: ResMut<Partie>, coffre: Res<Coffre>, mut survol: ResMut<Survol>, boutons: Res<ButtonInput<MouseButton>>, fenetre: Single<&Window, With<PrimaryWindow>>, cam: Single<(&Camera, &GlobalTransform)>, gens: Query<&Silhouette>, fauves: Query<&betes::Fauve>) {
    survol.0 = None;
    if coffre.menu.is_some() || p.page.is_some() { return; }
    let Some(v) = fenetre.cursor_position().and_then(|c| cam.0.viewport_to_world_2d(cam.1, c).ok()) else { return };
    survol.0 = gens.iter().filter(|s| p.b.corps_de(s.qui).is_none_or(|c| c.dedans.is_none() && !p.b.cache((c.x, c.y)))).map(|s| (s.apres.distance(v), s.qui)).filter(|x| x.0 < 0.9 * METRE).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
    if boutons.just_pressed(MouseButton::Left) { p.choisi = survol.0; }
    if boutons.just_pressed(MouseButton::Right) {
        let fauve = fauves.iter().map(|k| (k.apres.distance(v), k.id)).filter(|x| x.0 < 1.1 * METRE).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id)) = fauve.filter(|_| survol.0.is_none()) { p.b.ordonner(Ordre::Traquer(id)); return; }
        match survol.0.filter(|&q| q != p.b.mene) {
            Some(q) if p.b.mene == p.b.moi || !p.b.w.vivant(q) => { p.choisi = Some(q); let mort = !p.b.w.vivant(q); p.b.ordonner(if mort { Ordre::Fouiller(q) } else { Ordre::Parler(q) }); }
            _ => {
                let (x, y) = terrain(v);
                let c = (x.div_euclid(CASE), y.div_euclid(CASE));
                // Dehors, on clique sur un toit ; dedans, sur le sol, le coffre ou le comptoir.
                let ordre = match p.b.plan.dans(c) {
                    Some(b) if !p.b.pieces.contains(&b) => Ordre::Entrer(b),
                    Some(b) if p.b.plan.batiments[b].piece.as_ref().is_some_and(|k| k.coffre == Some(c)) => Ordre::Ouvrir(b),
                    Some(b) if p.b.plan.sol(c) == chronique::bulle::plan::Sol::Meuble => Ordre::Entrer(b),
                    _ => match p.b.plan.batiments.iter().position(|b| b.piece.is_none() && b.zone.contient(c)) { Some(b) => Ordre::Entrer(b), None => Ordre::Aller(x, y) },
                };
                p.b.ordonner(ordre);
            }
        }
    }
}

fn clavier(mut p: ResMut<Partie>, coffre: Res<Coffre>, survol: Res<Survol>, t: Res<ButtonInput<KeyCode>>) {
    if coffre.menu.is_some() || coffre.vient_de_fermer { return; }
    // Une page ouverte arrête le monde, et ne laisse passer que ses propres touches.
    if let Some(page) = p.page {
        if let Page::Vie(n) = page {
            if t.just_pressed(KeyCode::ArrowLeft) { p.page = Some(Page::Vie(n.saturating_sub(1))); }
            if t.just_pressed(KeyCode::ArrowRight) { p.page = Some(Page::Vie((n + 1).min(p.b.vies.len() - 1))); }
        }
        if [KeyCode::Escape, KeyCode::Space, KeyCode::KeyL, KeyCode::F1].into_iter().any(|k| t.just_pressed(k)) { p.page = None; }
        return;
    }
    if t.just_pressed(KeyCode::F1) { p.page = Some(Page::Aide); return; }
    if t.just_pressed(KeyCode::KeyL) { p.page = Some(Page::Vie(p.b.vies.len() - 1)); return; }
    if t.just_pressed(KeyCode::Space) { p.pause = !p.pause; }
    // Devant un comptoir, les chiffres choisissent ; sinon, ils règlent la vitesse.
    const CHIFFRES: [KeyCode; 9] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];
    if let Some(n) = p.b.comptoir.as_ref().map(|c| c.choix.len()) {
        if let Some(i) = CHIFFRES.into_iter().take(n).position(|k| t.just_pressed(k)) { p.b.ordonner(Ordre::Choisir(i)); return; }
    } else { for (i, k) in CHIFFRES.into_iter().take(3).enumerate() { if t.just_pressed(k) { p.vitesse = i; p.pause = false; } } }
    if t.just_pressed(KeyCode::KeyC) { p.suivre = true; }
    if t.just_pressed(KeyCode::Escape) { p.choisi = None; }
    if t.just_pressed(KeyCode::KeyX) { p.b.ordonner(Ordre::Arreter); }
    if !p.b.w.vivant(p.b.moi) { if t.just_pressed(KeyCode::KeyR) { p.b.ordonner(Ordre::Renaitre); (p.choisi, p.suivre, p.vitesse) = (None, true, 0); } return; }
    // Sur la personne sous le curseur, sinon sur celle qu'on regarde. Panser sans personne, c'est se panser.
    let moi = p.b.mene;
    let vise = survol.0.or(p.choisi).filter(|&q| q != moi);
    if t.just_pressed(KeyCode::Tab) && !p.b.bande.is_empty() {
        // Toi, puis chacun des tiens, puis toi.
        let autre = match p.b.bande.iter().position(|&q| q == moi) { Some(i) => p.b.bande.get(i + 1).copied().unwrap_or(p.b.moi), None => p.b.bande[0] };
        p.b.ordonner(Ordre::Mener(autre)); (p.choisi, p.suivre) = (None, true); }
    if t.just_pressed(KeyCode::KeyH) { let tenir = p.b.tiennent.is_empty(); p.b.ordonner(Ordre::Tenir(tenir)); }
    if t.just_pressed(KeyCode::KeyJ) { let q = vise.or(p.b.menace()); p.b.ordonner(Ordre::Invoquer(q)); }
    if t.just_pressed(KeyCode::KeyV) { p.b.ordonner(Ordre::Travailler); }
    if t.just_pressed(KeyCode::KeyN) { p.b.ordonner(Ordre::Batir); }
    if t.just_pressed(KeyCode::KeyP) { p.b.ordonner(Ordre::Payer); }
    if t.just_pressed(KeyCode::KeyT) { p.b.ordonner(Ordre::Attendre); p.choisi = None; }
    if t.just_pressed(KeyCode::KeyY) { let d = p.b.au_dos.contains(&moi); p.b.ordonner(Ordre::AuDos(!d)); }
    if t.just_pressed(KeyCode::KeyG) { let g = p.b.corps_de(moi).is_some_and(|c| c.garde); p.b.ordonner(Ordre::Garde(!g)); }
    if t.just_pressed(KeyCode::KeyB) { p.b.ordonner(Ordre::Panser(vise.unwrap_or(moi))); }
    // Sans viser personne, on frappe celui qui nous menace ou nous attaque.
    if vise.is_none() && t.just_pressed(KeyCode::KeyF) { if let Some(q) = p.b.menace() { p.b.ordonner(Ordre::Attaquer(q)); } else if let Some(id) = p.b.bete_proche() { p.b.ordonner(Ordre::Traquer(id)); } }
    if let Some(q) = vise {
        for (k, o) in [(KeyCode::KeyF, Ordre::Attaquer(q)), (KeyCode::KeyE, if p.b.bande.contains(&q) && !p.b.a_terre(q) { Ordre::Equiper(q) } else { Ordre::Fouiller(q) }), (KeyCode::KeyR, Ordre::Engager(q)), (KeyCode::KeyK, Ordre::Detrousser(q))] { if t.just_pressed(k) { p.choisi = Some(q); p.b.ordonner(o); } }
    }
}

#[allow(clippy::too_many_arguments)]
fn camera(mut p: ResMut<Partie>, t: Res<ButtonInput<KeyCode>>, molette: Res<AccumulatedMouseScroll>, temps: Res<Time>, cam: Single<(&mut Transform, &mut Projection), With<Camera2d>>, gens: Query<&Silhouette>, fenetre: Single<&Window, With<PrimaryWindow>>) {
    let (mut c, mut vue) = cam.into_inner();
    let Projection::Orthographic(o) = &mut *vue else { return };
    // Une molette donne des crans, un pavé tactile des dizaines de pixels.
    if molette.delta.y != 0.0 { o.scale = (o.scale * 0.88f32.powf(molette.delta.y.clamp(-2.0, 2.0))).clamp(0.12, 1.3); }
    // Les touches se lisent par leur place : ZQSD sur un clavier français, WASD ailleurs.
    let axe = |a, b, c, d| (t.pressed(a) || t.pressed(b)) as i32 as f32 - (t.pressed(c) || t.pressed(d)) as i32 as f32;
    let v = if p.page.is_some() { Vec2::ZERO } else { Vec2::new(axe(KeyCode::KeyD, KeyCode::ArrowRight, KeyCode::KeyA, KeyCode::ArrowLeft), axe(KeyCode::KeyW, KeyCode::ArrowUp, KeyCode::KeyS, KeyCode::ArrowDown)) };
    if v != Vec2::ZERO { p.suivre = false; c.translation += (v.normalize() * 900.0 * o.scale * temps.delta_secs()).extend(0.0); }
    // Celui qui est à l'intérieur est caché : on regarde la porte.
    let porte = p.b.corps_de(p.b.mene).and_then(|k| p.b.plan.batiments.get(k.dedans?)).map(|d| ecran(d.porte.0 * CASE, d.porte.1 * CASE));
    let ou = porte.or(gens.iter().find(|s| s.qui == p.b.mene).map(|s| s.apres));
    if p.suivre && let Some(v) = ou { let z = c.translation.z; c.translation.smooth_nudge(&v.extend(z), 4.0, temps.delta_secs()); }
    // On ne regarde pas au-delà du plan, tant qu'il est plus grand que la fenêtre.
    let marge = (Vec2::splat(COTE as f32 * METRE) - Vec2::new(fenetre.width(), fenetre.height()) * o.scale).max(Vec2::ZERO) / 2.0;
    let v = c.translation.truncate().clamp(-marge, marge);
    (c.translation.x, c.translation.y) = (v.x, v.y);
}

fn eclairer(p: Res<Partie>, mut nuit: Single<&mut Sprite, With<Nuit>>, mut lueurs: Query<(&Lueur, &mut Visibility)>) {
    let (h, m) = p.b.heure();
    let h = h as f32 + m as f32 / 60.0;
    let noir = if h < 12.0 { (7.5 - h) / 2.5 } else { (h - 18.5) / 2.5 }.clamp(0.0, 1.0);
    // Sous un toit, il y a du feu : on y voit mieux, et la lampe de la porte ne cache plus la pièce.
    // Un peu d'or au lever et au coucher.
    let or = (1.0 - (noir - 0.35).abs() / 0.35).clamp(0.0, 1.0);
    nuit.color = Color::srgba(0.03 + 0.45 * or, 0.05 + 0.18 * or, 0.16, noir * if p.b.pieces.is_empty() { 0.78 } else { 0.42 } + or * 0.04);
    // Sans connaissance, on ne voit presque plus rien.
    if p.b.a_terre(p.b.moi) || !p.b.w.vivant(p.b.moi) { nuit.color = Color::srgba(0.07, 0.01, 0.02, 0.72); }
    for (l, mut v) in &mut lueurs { v.set_if_neq(if noir > 0.5 && !p.b.pieces.contains(&l.0) { Visibility::Inherited } else { Visibility::Hidden }); }
}

fn ecrire(p: Res<Partie>, coffre: Res<Coffre>, temps: Res<Time>, mut attente: Local<f32>, mut vu: Local<Option<Option<Pid>>>, mut lue: Local<Option<usize>>, mut textes: Query<(&Ecrit, &mut Text, &ChildOf)>, mut cadres: Query<&mut Visibility>) {
    // La fiche se relit quatre fois par seconde, ou dès qu'on choisit quelqu'un d'autre.
    *attente -= temps.delta_secs();
    let relire = *attente <= 0.0 || *vu != Some(p.choisi);
    if relire { *attente = 0.25; *vu = Some(p.choisi); }
    let b = &p.b;
    for (e, mut t, parent) in &mut textes {
        let neuf = match e {
            Ecrit::Temps => {
                let (h, m) = b.heure();
                let allure = if p.pause { "En pause" } else { ["Vitesse 1", "Vitesse 2", "Vitesse 3"][p.vitesse] };
                // Les tiens, et comment ils vont.
                let siens: String = b.bande.iter().filter_map(|&q| b.corps_de(q).map(|c| (q, c))).map(|(q, c)| {
                    let etat = if b.a_terre(q) { "à terre" } else if c.sante.saigne > 0 { "saigne" } else if c.sante.mal_en_point() { "mal en point" } else if c.en_combat() { "se bat" } else if b.faim(q) > 0 { "a faim" } else if b.tiennent.contains(&q) { "attend" } else { b.occupation(q).unwrap_or("Te suit") }.to_lowercase();
                    format!("\n{}{} : {etat}", if b.mene == q { "> " } else { "" }, b.w.personnes[q].prenom)
                }).collect();
                let siens = siens + &match b.maisonnee.vivres { 0 => String::new(), n => format!("\n{n} repas d'avance") } + &b.maisonnee.restes.iter().map(|&q| format!("\n{} garde la maison", b.w.personnes[q].prenom)).collect::<String>();
                let promis: String = b.promesses().iter().map(|t| format!("\n— {t}")).collect();
                let lignes = b.forces().map_or(String::new(), |(n, e)| format!("\nDebout : {n} avec toi, {e} en face"));
                format!("{}\n{h} h {m:02}   {}\n{}\n{allure}{}{lignes}{siens}{promis}", b.endroit(), date_txt(b.w.date + 1), b.ciel().nom(), coffre.etat(b))
            }
            Ecrit::Menu => match (&coffre.menu, p.page) {
                (Some(m), _) => m.clone(),
                (_, Some(Page::Aide)) => TOUCHES.into(),
                // Relu quand on tourne la page, pas à chaque image.
                (_, Some(Page::Vie(n))) if *lue != Some(n) || t.0.is_empty() => { *lue = Some(n); format!("{}\n{}L : fermer", b.recit(n), if b.vies.len() > 1 { format!("Vie {} sur {}, flèches gauche et droite.   ", n + 1, b.vies.len()) } else { String::new() }) }
                (_, Some(Page::Vie(_))) => continue,
                _ => String::new(),
            },
            Ecrit::Fiche if relire => {
                let q = p.choisi.unwrap_or(b.mene);
                let mut v = b.fiche(q);
                if q != b.mene && b.w.vivant(b.moi) {
                    v.push(if !b.w.vivant(q) { "\nE : fouiller" } else if b.a_terre(q) { "\nB : panser   E : fouiller   F : achever" } else if b.w.adulte(q) { "\nF : attaquer   B : panser" } else { "\nB : panser" }.into());
                    if b.w.vivant(q) && b.w.adulte(q) && !b.a_terre(q) && q != b.moi { v.push(if b.bande.contains(&q) { "Tab : le diriger   E : l'équiper   R : le laisser partir" } else { "R : proposer de te suivre" }.replace("le ", if b.w.femme(q) { "la " } else { "le " })); }
                } else if b.corps_de(q).is_some_and(|c| c.garde) { v.push("En garde".into()); }
                v.join("\n")
            }
            Ecrit::Fiche => continue,
            Ecrit::Journal => {
                let mut v: Vec<&str> = b.journal.iter().rev().take(6).map(|x| x.1.as_str()).collect();
                v.reverse();
                format!("{}\n\nClic droit : aller, parler, entrer.   F1 : toutes les touches", v.join("\n"))
            }
            Ecrit::Parole if !b.w.vivant(b.moi) => format!("{} est mort{}. Le monde continue.\nL : le récit de cette vie.   R : {}.", b.w.nom(b.moi), b.w.e(b.moi), match b.bande.iter().copied().find(|&q| b.w.vivant(q) && b.corps_de(q).is_some()) { Some(q) => format!("continuer avec {}", b.w.nom(q)), None => match b.heritier() { Some(q) => format!("continuer avec {}{}", b.w.nom(q), if b.w.adulte(q) { "" } else { ", quand viendront ses dix-huit ans" }), None => "un autre inconnu arrive".into() } }),
            Ecrit::Parole if b.exigence().is_some() => {
                let x = b.exigence().unwrap();
                format!("{}\n{}\nP : {}.   F : te battre.   {} s", b.w.nom(x.qui), x.mots, match x.somme { 0 => "céder".into(), 1 => "donner 1 pièce d'or".into(), n => format!("donner {n} pièces d'or") }, x.secondes)
            }
            Ecrit::Parole if b.a_terre(b.moi) => "Sans connaissance… (3 : laisser passer le temps)".into(),
            Ecrit::Parole if b.comptoir.is_some() => {
                let c = b.comptoir.as_ref().unwrap();
                let or = b.w.personnes[b.moi].or;
                let lignes: Vec<String> = c.choix.iter().enumerate().map(|(i, k)| format!("{} : {}{}", i + 1, k.mots, match k.prix { 0 => String::new(), n => format!("   ({n} pièce{}{})", if n > 1 { "s" } else { "" }, if n > or { ", trop cher" } else { "" }) })).collect();
                format!("{}\n{}{}{}", c.titre, c.mots, if c.mots.is_empty() { "" } else { "\n" }, if lignes.is_empty() { "Rien pour toi ici.".into() } else { lignes.join("\n") })
            }
            Ecrit::Parole => b.parole.as_ref().filter(|x| b.tic - x.2 < 7 * TICS_PAR_SECONDE * VITESSES[p.vitesse] as u64).map_or(String::new(), |x| format!("{}\n{}", b.w.nom(x.0), x.1)),
        };
        if let Ok(mut v) = cadres.get_mut(parent.parent()) { v.set_if_neq(if neuf.is_empty() { Visibility::Hidden } else { Visibility::Inherited }); }
        if t.0 != neuf { t.0 = neuf; }
    }
}

fn photographier(mut c: Commands, mut p: ResMut<Partie>, touches: Res<ButtonInput<KeyCode>>, temps: Res<Time>, mut fin: Local<Option<f32>>, mut sortie: MessageWriter<AppExit>) {
    let t = temps.elapsed_secs();
    if touches.just_pressed(KeyCode::F12) { c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("photo-{}.png", p.b.tic))); }
    if p.photo.as_ref().is_some_and(|x| t > x.1) && let Some((f, _)) = p.photo.take() { c.spawn(Screenshot::primary_window()).observe(save_to_disk(f)); *fin = Some(t + 1.5); }
    if fin.is_some_and(|x| t > x) { sortie.write(AppExit::Success); }
}
