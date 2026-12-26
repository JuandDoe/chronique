//! Vivre dans un monde de Chronique. Ici, rien que l'image et les commandes : toutes les règles sont dans `chronique::bulle`.

mod peinture;

use bevy::{camera::ScalingMode, input::mouse::AccumulatedMouseScroll, prelude::*, render::view::screenshot::{save_to_disk, Screenshot}, sprite::Anchor, window::PrimaryWindow};
use chronique::{bulle::{plan::{Usage, COTE}, *}, export::couleurs, modele::*, sim};
use std::collections::HashMap;

/// Un peu plus grands que nature : on doit les reconnaître de loin.
const CARRURE: f32 = 1.5;
/// Unités à l'écran par mètre.
const METRE: f32 = 16.0;
const VITESSES: [u32; 3] = [1, 4, 16];

const AIDE: &str = "Usage : cargo run -- [options]
  --graine N   même graine, même monde (défaut : 1)
  --annees N   ce que le monde a vécu avant ton arrivée (défaut : 50)
  --lieu NOM   où tu arrives (défaut : le lieu le plus peuplé)
  --photo F    prend une image après trois secondes (ou --apres N), puis quitte
  --heure N    laisse passer les heures avant de commencer";

struct Options { graine: u64, annees: i32, lieu: Option<String>, photo: Option<String>, apres: u64, heure: Option<u64> }

fn options() -> Result<Options, String> {
    let mut o = Options { graine: 1, annees: 50, lieu: None, photo: None, apres: 3, heure: None };
    let mut a = std::env::args().skip(1);
    while let Some(k) = a.next() {
        let mut suite = || a.next().ok_or(format!("Il manque une valeur après {k}."));
        let nombre = |v: String| v.parse::<u64>().map_err(|_| format!("« {v} » n'est pas un nombre."));
        match k.as_str() {
            "--graine" => o.graine = nombre(suite()?)?,
            "--annees" => o.annees = nombre(suite()?)?.min(1000) as i32,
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
struct Partie { b: Bulle, vitesse: usize, pause: bool, choisi: Option<Pid>, suivre: bool, photo: Option<(String, f32)> }

#[derive(Resource)]
struct Formes { corps: Handle<Mesh>, tete: Handle<Mesh>, ombre: Handle<Mesh>, noir: Handle<ColorMaterial>, peaux: Vec<Handle<ColorMaterial>>, habits: HashMap<u32, Handle<ColorMaterial>>, police: Handle<Font>, maisons: Vec<Color> }

#[derive(Resource, Default)]
struct Presents(HashMap<Pid, Entity>);

/// Où était quelqu'un au tic d'avant, et où il est : on dessine entre les deux.
#[derive(Component)]
struct Silhouette { qui: Pid, avant: Vec2, apres: Vec2 }
#[derive(Component)]
struct Anneau;
#[derive(Component)]
struct Nom;
#[derive(Component)]
struct Nuit;
#[derive(Component)]
struct Lueur;
#[derive(Component, PartialEq, Clone, Copy)]
enum Ecrit { Temps, Fiche, Journal, Parole }

fn ecran(x: i32, y: i32) -> Vec2 { let m = COTE * CASE / 2; Vec2::new((x - m) as f32, (m - y) as f32) * METRE / CASE as f32 }
fn terrain(v: Vec2) -> (i32, i32) { let m = COTE * CASE / 2; let k = CASE as f32 / METRE; ((v.x * k) as i32 + m, m - (v.y * k) as i32) }

fn main() {
    let o = options().unwrap_or_else(|e| { eprintln!("{e}\n\n{AIDE}"); std::process::exit(2) });
    let mut w = sim::creer(Config { graine: o.graine, annees: 200, population: 500 });
    w.avancer(o.annees * 12);
    let lieu = match &o.lieu {
        Some(n) => (0..w.lieux.len()).find(|&l| w.lieux[l].nom.to_lowercase() == n.to_lowercase()).unwrap_or_else(|| {
            eprintln!("Aucun lieu ne s'appelle « {n} ». Il y a : {}.", w.lieux.iter().map(|l| l.nom.as_str()).collect::<Vec<_>>().join(", "));
            std::process::exit(2)
        }),
        None => (0..w.lieux.len()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap(),
    };
    let mut b = Bulle::new(w, lieu);
    if let Some(h) = o.heure { while b.heure().0 != h { b.tic(); } }
    let titre = format!("Chronique — {}", b.w.lieux[lieu].nom);
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(Window { title: titre, resolution: (1440, 900).into(), ..default() }), ..default() }))
        .insert_resource(ClearColor(Color::srgb(0.10, 0.12, 0.09)))
        .insert_resource(Time::<Fixed>::from_hz(TICS_PAR_SECONDE as f64))
        .insert_resource(Partie { b, vitesse: 0, pause: false, choisi: None, suivre: true, photo: o.photo.map(|f| (f, o.apres as f32)) })
        .init_resource::<Presents>()
        .init_resource::<Survol>()
        .add_systems(Startup, preparer)
        .add_systems(FixedUpdate, avancer)
        .add_systems(Update, (clavier, souris, peupler, dessiner, camera, eclairer, ecrire, photographier).chain())
        .run();
}

fn preparer(mut c: Commands, partie: Res<Partie>, mut images: ResMut<Assets<Image>>, mut mailles: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>, mut polices: ResMut<Assets<Font>>) {
    let b = &partie.b;
    let l = &b.w.lieux[b.lieu];
    let maisons: Vec<Color> = couleurs(&b.w).iter().map(|h| Srgba::hex(h).map_or(Color::WHITE, Color::from)).collect();
    let m = maisons[l.proprietaire].to_srgba();
    c.spawn((Camera2d, Projection::from(OrthographicProjection { scaling_mode: ScalingMode::WindowSize, scale: 0.55, ..OrthographicProjection::default_2d() })));
    let cote = COTE as f32 * METRE;
    c.spawn((Sprite { image: images.add(peinture::peindre(&b.plan, l.terrain, [m.red, m.green, m.blue])), custom_size: Some(Vec2::splat(cote)), ..default() }, Transform::from_xyz(0.0, 0.0, 0.0)));
    c.spawn((Nuit, Sprite::from_color(Color::NONE, Vec2::splat(cote * 3.0)), Transform::from_xyz(0.0, 0.0, 50.0)));
    // Les lampes, devant les portes.
    let halo = images.add(peinture::halo());
    for t in b.plan.batiments.iter().filter(|t| t.usage != Usage::Atelier) {
        let p = ecran(t.porte.0 * CASE + CASE / 2, t.porte.1 * CASE + CASE / 2);
        c.spawn((Lueur, Sprite { image: halo.clone(), custom_size: Some(Vec2::splat(11.0 * METRE)), ..default() }, Transform::from_translation(p.extend(51.0)), Visibility::Hidden));
    }
    let police = polices.add(Font::from_bytes(include_bytes!("../assets/NotoSerif-Regular.ttf").to_vec()));
    c.spawn((Anneau, Mesh2d(mailles.add(Annulus::new(0.74 * METRE, 0.84 * METRE))), MeshMaterial2d(teintes.add(Color::srgb(0.95, 0.80, 0.42))), Transform::from_xyz(0.0, 0.0, 5.0)));

    let encre = TextColor(Color::srgb(0.93, 0.90, 0.83));
    let fond = BackgroundColor(Color::srgba(0.07, 0.08, 0.10, 0.80));
    let lettre = |t: f32| TextFont { font: police.clone().into(), font_size: FontSize::Px(t), ..default() };
    let cadre = |n: Node| Node { position_type: PositionType::Absolute, padding: UiRect::axes(px(14), px(10)), border_radius: BorderRadius::all(px(6)), ..n };
    c.spawn((cadre(Node { top: px(14), left: px(14), ..default() }), fond, children![(Ecrit::Temps, Text::new(""), lettre(20.0), encre)]));
    c.spawn((cadre(Node { top: px(14), right: px(14), max_width: px(320), ..default() }), fond, children![(Ecrit::Fiche, Text::new(""), lettre(16.0), encre)]));
    c.spawn((cadre(Node { bottom: px(14), left: px(14), max_width: px(460), ..default() }), fond, children![(Ecrit::Journal, Text::new(""), lettre(14.0), encre)]));
    c.spawn((Node { position_type: PositionType::Absolute, bottom: px(90), width: percent(100), justify_content: JustifyContent::Center, ..default() },
        children![(Node { max_width: px(620), padding: UiRect::axes(px(18), px(12)), border_radius: BorderRadius::all(px(6)), ..default() }, fond, children![(Ecrit::Parole, Text::new(""), lettre(19.0), encre)])]));

    let peaux = [(0.93, 0.76, 0.62), (0.85, 0.65, 0.50), (0.72, 0.52, 0.38), (0.55, 0.38, 0.27)].map(|(r, v, b)| teintes.add(Color::srgb(r, v, b))).to_vec();
    c.insert_resource(Formes {
        corps: mailles.add(Ellipse::new(0.40 * METRE, 0.25 * METRE)), tete: mailles.add(Circle::new(0.17 * METRE)), ombre: mailles.add(Ellipse::new(0.42 * METRE, 0.32 * METRE)),
        noir: teintes.add(Color::srgba(0.0, 0.0, 0.0, 0.30)), peaux, habits: HashMap::new(), police, maisons,
    });
}

fn avancer(mut p: ResMut<Partie>, mut gens: Query<&mut Silhouette>) {
    if p.pause || !p.b.w.vivant(p.b.moi) { for mut s in &mut gens { s.avant = s.apres; } return; }
    for _ in 0..VITESSES[p.vitesse] { p.b.tic(); }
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
            Metier::Chevalier => Color::srgb(0.55, 0.58, 0.64), Metier::Pretre => Color::srgb(0.86, 0.83, 0.76), Metier::Marchand => Color::srgb(0.48, 0.27, 0.42),
            Metier::Artisan => Color::srgb(0.38, 0.33, 0.44), _ => Color::srgb(0.47, 0.36, 0.23),
        }
    };
    if p == moi || q.maison.is_some() { base } else { base.lighter((p % 5) as f32 * 0.025) }
}

/// Une silhouette par personne présente, ni plus ni moins.
fn peupler(mut c: Commands, p: Res<Partie>, mut f: ResMut<Formes>, mut la: ResMut<Presents>, mut teintes: ResMut<Assets<ColorMaterial>>) {
    la.0.retain(|&q, e| { let reste = p.b.corps_de(q).is_some(); if !reste { c.entity(*e).despawn(); } reste });
    for k in &p.b.corps {
        if la.0.contains_key(&k.qui) { continue; }
        let couleur = habit(&p.b.w, k.qui, p.b.moi, &f.maisons);
        let cle = u32::from_le_bytes(couleur.to_srgba().to_u8_array());
        let tissu = f.habits.entry(cle).or_insert_with(|| teintes.add(couleur)).clone();
        let v = ecran(k.x, k.y);
        let e = c.spawn((Silhouette { qui: k.qui, avant: v, apres: v }, Transform::from_translation(v.extend(10.0)), Visibility::Inherited, children![
            (Mesh2d(f.ombre.clone()), MeshMaterial2d(f.noir.clone()), Transform::from_xyz(1.5, -2.0, -0.2)),
            (Mesh2d(f.corps.clone()), MeshMaterial2d(tissu)),
            (Mesh2d(f.tete.clone()), MeshMaterial2d(f.peaux[k.qui % f.peaux.len()].clone()), Transform::from_xyz(0.0, 0.6, 0.2)),
            (Nom, Text2d::new(p.b.w.personnes[k.qui].prenom.clone()), TextFont { font: f.police.clone().into(), font_size: FontSize::Px(28.0), ..default() }, TextColor(Color::WHITE), Anchor::BOTTOM_CENTER, Transform::from_xyz(0.0, 9.0, 60.0).with_scale(Vec3::splat(0.25)), Visibility::Hidden)
        ])).id();
        la.0.insert(k.qui, e);
    }
}

#[allow(clippy::type_complexity)]
fn dessiner(
    p: Res<Partie>, temps: Res<Time<Fixed>>, mut gens: Query<(&Silhouette, &mut Transform, &mut Visibility, &Children)>,
    mut noms: Query<(&mut Transform, &mut Visibility), (With<Nom>, Without<Silhouette>)>, mut anneau: Single<(&mut Transform, &mut Visibility), (With<Anneau>, Without<Silhouette>, Without<Nom>)>,
    vue: Single<&Projection, With<Camera2d>>, survol: Res<Survol>,
) {
    let zoom = if let Projection::Orthographic(o) = *vue { o.scale } else { 1.0 };
    let mut la = false;
    for (s, mut t, mut v, enfants) in &mut gens {
        let Some(c) = p.b.corps_de(s.qui) else { continue };
        let ici = s.avant.lerp(s.apres, temps.overstep_fraction());
        t.translation = ici.extend(10.0);
        if c.cap != (0, 0) { t.rotation = t.rotation.slerp(Quat::from_rotation_z((-c.cap.1 as f32).atan2(c.cap.0 as f32) - std::f32::consts::FRAC_PI_2), 0.2); }
        t.scale = Vec3::splat(CARRURE * (0.55 + 0.45 * (p.b.w.age(s.qui).min(17) as f32 / 17.0)));
        *v = if c.dedans.is_some() { Visibility::Hidden } else { Visibility::Inherited };
        for e in enfants.iter() {
            let Ok((mut n, mut nv)) = noms.get_mut(e) else { continue };
            // Le nom reste droit et lisible, quel que soit le zoom.
            let droit = t.rotation.inverse();
            n.rotation = droit;
            n.scale = Vec3::splat(zoom * 0.5 / t.scale.x);
            n.translation = (droit * Vec3::new(0.0, 11.0 / t.scale.x, 0.0)).with_z(60.0);
            *nv = if s.qui == p.b.moi || p.choisi == Some(s.qui) || survol.0 == Some(s.qui) { Visibility::Inherited } else { Visibility::Hidden };
        }
        if s.qui == p.choisi.unwrap_or(p.b.moi) && c.dedans.is_none() { anneau.0.translation = ici.extend(5.0); la = true; }
    }
    *anneau.1 = if la { Visibility::Inherited } else { Visibility::Hidden };
}

/// Qui est sous le curseur.
#[derive(Resource, Default)]
struct Survol(Option<Pid>);

fn souris(mut p: ResMut<Partie>, mut survol: ResMut<Survol>, boutons: Res<ButtonInput<MouseButton>>, fenetre: Single<&Window, With<PrimaryWindow>>, cam: Single<(&Camera, &GlobalTransform)>, gens: Query<&Silhouette>) {
    survol.0 = None;
    let Some(v) = fenetre.cursor_position().and_then(|c| cam.0.viewport_to_world_2d(cam.1, c).ok()) else { return };
    survol.0 = gens.iter().filter(|s| p.b.corps_de(s.qui).is_some_and(|c| c.dedans.is_none())).map(|s| (s.apres.distance(v), s.qui)).filter(|x| x.0 < 0.9 * METRE).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
    if boutons.just_pressed(MouseButton::Left) { p.choisi = survol.0; }
    if boutons.just_pressed(MouseButton::Right) {
        match survol.0.filter(|&q| q != p.b.moi) {
            Some(q) => { p.choisi = Some(q); p.b.ordonner(Ordre::Parler(q)); }
            None => { let (x, y) = terrain(v); p.b.ordonner(Ordre::Aller(x, y)); }
        }
    }
}

fn clavier(mut p: ResMut<Partie>, t: Res<ButtonInput<KeyCode>>) {
    if t.just_pressed(KeyCode::Space) { p.pause = !p.pause; }
    for (i, k) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3].into_iter().enumerate() { if t.just_pressed(k) { p.vitesse = i; p.pause = false; } }
    if t.just_pressed(KeyCode::KeyC) { p.suivre = true; }
    if t.just_pressed(KeyCode::Escape) { p.choisi = None; }
    if t.just_pressed(KeyCode::KeyX) { p.b.ordonner(Ordre::Arreter); }
}

#[allow(clippy::too_many_arguments)]
fn camera(mut p: ResMut<Partie>, t: Res<ButtonInput<KeyCode>>, molette: Res<AccumulatedMouseScroll>, temps: Res<Time>, cam: Single<(&mut Transform, &mut Projection), With<Camera2d>>, gens: Query<&Silhouette>, fenetre: Single<&Window, With<PrimaryWindow>>) {
    let (mut c, mut vue) = cam.into_inner();
    let Projection::Orthographic(o) = &mut *vue else { return };
    // Une molette donne des crans, un pavé tactile des dizaines de pixels.
    if molette.delta.y != 0.0 { o.scale = (o.scale * 0.88f32.powf(molette.delta.y.clamp(-2.0, 2.0))).clamp(0.12, 1.3); }
    // Les touches se lisent par leur place : ZQSD sur un clavier français, WASD ailleurs.
    let axe = |a, b, c, d| (t.pressed(a) || t.pressed(b)) as i32 as f32 - (t.pressed(c) || t.pressed(d)) as i32 as f32;
    let v = Vec2::new(axe(KeyCode::KeyD, KeyCode::ArrowRight, KeyCode::KeyA, KeyCode::ArrowLeft), axe(KeyCode::KeyW, KeyCode::ArrowUp, KeyCode::KeyS, KeyCode::ArrowDown));
    if v != Vec2::ZERO { p.suivre = false; c.translation += (v.normalize() * 900.0 * o.scale * temps.delta_secs()).extend(0.0); }
    if p.suivre && let Some(s) = gens.iter().find(|s| s.qui == p.b.moi) { let z = c.translation.z; c.translation.smooth_nudge(&s.apres.extend(z), 4.0, temps.delta_secs()); }
    // On ne regarde pas au-delà du plan, tant qu'il est plus grand que la fenêtre.
    let marge = (Vec2::splat(COTE as f32 * METRE) - Vec2::new(fenetre.width(), fenetre.height()) * o.scale).max(Vec2::ZERO) / 2.0;
    let v = c.translation.truncate().clamp(-marge, marge);
    (c.translation.x, c.translation.y) = (v.x, v.y);
}

fn eclairer(p: Res<Partie>, mut nuit: Single<&mut Sprite, With<Nuit>>, mut lueurs: Query<&mut Visibility, With<Lueur>>) {
    let (h, m) = p.b.heure();
    let h = h as f32 + m as f32 / 60.0;
    let noir = if h < 12.0 { (7.5 - h) / 2.5 } else { (h - 18.5) / 2.5 }.clamp(0.0, 1.0);
    // Un peu d'or au lever et au coucher.
    let or = (1.0 - (noir - 0.35).abs() / 0.35).clamp(0.0, 1.0);
    nuit.color = Color::srgba(0.03 + 0.45 * or, 0.05 + 0.18 * or, 0.16, noir * 0.78 + or * 0.04);
    for mut v in &mut lueurs { *v = if noir > 0.5 { Visibility::Inherited } else { Visibility::Hidden }; }
}

fn ecrire(p: Res<Partie>, temps: Res<Time>, mut attente: Local<f32>, mut vu: Local<Option<Option<Pid>>>, mut textes: Query<(&Ecrit, &mut Text, &ChildOf)>, mut cadres: Query<&mut Visibility>) {
    // La fiche se relit quatre fois par seconde, ou dès qu'on choisit quelqu'un d'autre.
    *attente -= temps.delta_secs();
    let relire = *attente <= 0.0 || *vu != Some(p.choisi);
    if relire { *attente = 0.25; *vu = Some(p.choisi); }
    let b = &p.b;
    for (e, mut t, parent) in &mut textes {
        let neuf = match e {
            Ecrit::Temps => {
                let (h, m) = b.heure();
                let allure = if !b.w.vivant(b.moi) { "Tu es mort" } else if p.pause { "En pause" } else { ["Vitesse 1", "Vitesse 2", "Vitesse 3"][p.vitesse] };
                format!("{}\n{h} h {m:02}   {}\n{allure}", b.w.lieux[b.lieu].nom, date_txt(b.w.date + 1))
            }
            Ecrit::Fiche if relire => b.fiche(p.choisi.filter(|&q| b.corps_de(q).is_some()).unwrap_or(b.moi)).join("\n"),
            Ecrit::Fiche => continue,
            Ecrit::Journal => {
                let mut v: Vec<&str> = b.journal.iter().rev().take(6).map(|x| x.1.as_str()).collect();
                v.reverse();
                format!("{}\n\nClic droit : aller, parler. Clic gauche : regarder. Espace : pause. 1 2 3 : vitesse.", v.join("\n"))
            }
            Ecrit::Parole => b.parole.as_ref().filter(|x| b.tic - x.2 < 7 * TICS_PAR_SECONDE * VITESSES[p.vitesse] as u64).map_or(String::new(), |x| format!("{}\n{}", b.w.nom(x.0), x.1)),
        };
        if let Ok(mut v) = cadres.get_mut(parent.parent()) { *v = if neuf.is_empty() { Visibility::Hidden } else { Visibility::Inherited }; }
        if t.0 != neuf { t.0 = neuf; }
    }
}

fn photographier(mut c: Commands, mut p: ResMut<Partie>, touches: Res<ButtonInput<KeyCode>>, temps: Res<Time>, mut fin: Local<Option<f32>>, mut sortie: MessageWriter<AppExit>) {
    let t = temps.elapsed_secs();
    if touches.just_pressed(KeyCode::F12) { c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("photo-{}.png", p.b.tic))); }
    if p.photo.as_ref().is_some_and(|x| t > x.1) && let Some((f, _)) = p.photo.take() { c.spawn(Screenshot::primary_window()).observe(save_to_disk(f)); *fin = Some(t + 1.5); }
    if fin.is_some_and(|x| t > x) { sortie.write(AppExit::Success); }
}
