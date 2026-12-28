//! Le rendu « pixel » : le même jeu, modelé en volume, peint tout petit, puis agrandi sans flou.
//!
//! Le rendu simple continue de tourner sans être vu (sa caméra regarde ailleurs) : il reste la référence, et ce rendu-ci lit ses silhouettes.
//! Le style est fixé dans `jeu/CHARTE_GRAPHIQUE.md`, à lire avant d'y toucher.

mod cour;
mod decor;
mod effets;
mod gens;
mod glaise;
mod passages;

use super::*;
use bevy::{asset::embedded_asset, camera::{visibility::RenderLayers, Hdr, ImageRenderTarget, RenderTarget}, light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, GlobalAmbientLight, NotShadowCaster},
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin}, post_process::bloom::Bloom, render::render_resource::{AsBindGroup, ShaderType, TextureFormat}, shader::ShaderRef, sprite_render::{Material2d, Material2dPlugin}};
use glaise::{rvb, Glaise};

/// L'inclinaison de la vue, depuis l'horizon.
const PENTE: f32 = 0.74;
/// Une hauteur de fenêtre fait à peu près tant de gros pixels.
const LIGNES: f32 = 300.0;
const BOUFFEES: usize = 260;
const LUCIOLES: usize = 40;

#[derive(Clone, Copy, ShaderType, Debug, Default, Reflect)]
struct Reglage { ciel: Vec4, heros: Vec4 }
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
struct Pate { #[uniform(100)] m: Reglage }
impl MaterialExtension for Pate {
    fn vertex_shader() -> ShaderRef { "embedded://jeu/pixel/matiere.wesl".into() }
    fn fragment_shader() -> ShaderRef { "embedded://jeu/pixel/matiere.wesl".into() }
}
type Matiere = ExtendedMaterial<StandardMaterial, Pate>;

#[derive(Clone, Copy, ShaderType, Debug, Reflect)]
struct Reglages { taille: Vec4, vue: Vec4, ciel: Vec4, brume: Vec4, etat: Vec4, heros: Vec4, palette: [Vec4; 64] }
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
struct Ecran { #[uniform(0)] r: Reglages, #[texture(1)] tableau: Handle<Image> }
impl Material2d for Ecran { fn fragment_shader() -> ShaderRef { "embedded://jeu/pixel/ecran.wesl".into() } }

/// Les matières communes à tout le monde.
#[derive(Resource)]
struct Atelier { solide: Handle<Matiere>, sol: Handle<Matiere>, eau: Handle<Matiere>, gens: Handle<Matiere>, fumee: Handle<Matiere>, rouge: Handle<Matiere>, roussi: Handle<Matiere>, charbon: Handle<Matiere>, ecran: Handle<Ecran>, tableau: Handle<Image> }

#[derive(Component)]
struct Volume;
#[derive(Component)]
struct Haut(usize);
#[derive(Component)]
struct Bas(usize);
#[derive(Component)]
struct Clarte { force: f32, piece: Option<usize> }
#[derive(Component)]
struct Astre;
#[derive(Component)]
struct Cadre;
#[derive(Component)]
struct Cercle;
#[derive(Component)]
struct Bouffee(usize);
#[derive(Component)]
struct Luciole(usize);
/// D'où montent les fumées et les flammes de l'endroit.
#[derive(Resource, Default)]
struct Feux { cheminees: Vec<(usize, Vec3)>, torches: Vec<Vec3> }

pub struct Pixel;
impl Plugin for Pixel {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "matiere.wesl");
        embedded_asset!(app, "ecran.wesl");
        app.add_plugins((MaterialPlugin::<Matiere>::default(), Material2dPlugin::<Ecran>::default()))
            .insert_resource(DirectionalLightShadowMap { size: 4096 })
            .init_resource::<Feux>()
            .insert_resource(Relief { biais: PENTE.cos() / PENTE.sin(), toit: decor::viser })
            .add_systems(Lever, (dresser, effets::preparer, gens::ranger).after(super::preparer))
            .add_systems(Update, (planter, (cour::elever, cour::picorer).chain(), gens::dresser, gens::lacher, gens::animer, ((effets::accompagner, effets::doubler).chain(), effets::placer, decouvrir, effets::marquer, eclairer, fumer, cercler).chain(),
                cadrer, etiqueter).chain().after(super::camera).after(super::eclairer).before(super::photographier).run_if(resource_exists::<Partie>));
    }
}

/// Soixante-quatre teintes : des terres, des mousses, des ardoises, et l'or des lampes.
const PALETTE: [u32; 64] = [
    0x08070c, 0x110f18, 0x1b1824, 0x282433, 0x373344, 0x4a4657, 0x625f6c, 0x7f7b82, 0x9d989a, 0xbdb7b0, 0xdad3c4, 0xf4ecd8,
    0x1a110f, 0x2b1b16, 0x3f281d, 0x573826, 0x724b30, 0x8f643d, 0xad814e, 0xc9a168, 0xe2c48c,
    0x35141a, 0x4f2813, 0x7d2b24, 0xa6422b, 0xc9632f, 0xe58a3c, 0xf7b14f, 0xffd77a, 0xfff2bd,
    0x0e1714, 0x17251b, 0x223522, 0x31482a, 0x435d31, 0x5a743a, 0x768c47, 0x9aa75a, 0xc3c67e,
    0x0d1f26, 0x15323a, 0x20494d, 0x326460, 0x4d8377, 0x77a391, 0xa9c3ac,
    0x0b1026, 0x131c3b, 0x1e2d55, 0x2d4472, 0x42618f, 0x6286ab, 0x8eadc4, 0xc0d3da,
    0x211630, 0x3a2145, 0x4a3d18, 0x5f4a3a, 0x7b6650, 0x978168, 0xb59c7e, 0xe0b795, 0x7a4818, 0x33302a,
];

fn oklab(h: u32) -> Vec4 { let c = Oklaba::from(Color::srgb_u8((h >> 16) as u8, (h >> 8) as u8, h as u8)); Vec4::new(c.lightness, c.a, c.b, 0.0) }

fn dresser(mut c: Commands, mut mailles: ResMut<Assets<Mesh>>, mut plates: ResMut<Assets<Ecran>>, mut matieres: ResMut<Assets<Matiere>>, mut images: ResMut<Assets<Image>>, cam: Single<Entity, With<Camera2d>>) {
    let tableau = images.add(Image::new_target_texture(480, 300, TextureFormat::Rgba16Float, None));
    let ecran = plates.add(Ecran { r: Reglages { taille: Vec4::ONE, vue: Vec4::ZERO, ciel: Vec4::ZERO, brume: Vec4::ZERO, etat: Vec4::ZERO, heros: Vec4::ZERO, palette: PALETTE.map(oklab) }, tableau: tableau.clone() });
    let mut teinter = |genre: f32, c: Color| matieres.add(Matiere { base: StandardMaterial { base_color: c, perceptual_roughness: 1.0, reflectance: 0.0, cull_mode: None, ..default() }, extension: Pate { m: Reglage { ciel: Vec4::new(0.0, 0.0, 1.0, genre), heros: Vec4::ZERO } } });
    let (rouge, roussi, charbon) = (teinter(3.0, Color::linear_rgb(2.6, 0.35, 0.28)), teinter(0.0, Color::linear_rgb(0.42, 0.28, 0.20)), teinter(0.0, Color::linear_rgb(0.10, 0.085, 0.08)));
    let a = Atelier { solide: teinter(0.0, Color::WHITE), sol: teinter(1.0, Color::WHITE), eau: teinter(2.0, Color::WHITE), gens: teinter(3.0, Color::WHITE), fumee: teinter(4.0, Color::WHITE), rouge, roussi, charbon, ecran: ecran.clone(), tableau: tableau.clone() };
    // La caméra plate ne voit plus que le tableau et les textes. Étirée en hauteur, elle tombe juste sur le sol vu de biais : la souris n'a rien à savoir.
    c.entity(*cam).insert((RenderLayers::layer(1), Transform::from_scale(Vec3::new(1.0, 1.0 / PENTE.sin(), 1.0))));
    c.spawn((Cadre, RenderLayers::layer(1), Mesh2d(mailles.add(Rectangle::new(1.0, 1.0))), MeshMaterial2d(ecran), Transform::default(), bevy::camera::visibility::NoFrustumCulling));
    c.spawn((Volume, Camera3d::default(), Camera { order: -1, clear_color: ClearColorConfig::Custom(Color::linear_rgba(0.004, 0.005, 0.008, 1.0)), ..default() }, RenderTarget::Image(ImageRenderTarget { handle: tableau, scale_factor: 1.0 }),
        Hdr, Msaa::Off, bevy::core_pipeline::tonemapping::Tonemapping::None, bevy::core_pipeline::tonemapping::DebandDither::Disabled, Bloom { intensity: 0.16, ..Bloom::NATURAL },
        Projection::from(OrthographicProjection { near: 0.0, far: 160.0, scaling_mode: ScalingMode::Fixed { width: 48.0, height: 30.0 }, ..OrthographicProjection::default_3d() }), Transform::default()));
    c.spawn((Astre, DirectionalLight { shadow_maps_enabled: true, ..default() }, CascadeShadowConfigBuilder { num_cascades: 1, minimum_distance: 1.0, maximum_distance: 130.0, ..default() }.build(), Transform::default()));
    let mut g = Glaise::default();
    for k in 0..32 { let v = |k: i32, r: f32| { let a = k as f32 / 32.0 * std::f32::consts::TAU; Vec3::new(a.sin() * r, 0.05, a.cos() * r) }; g.quad(v(k, 0.72), v(k + 1, 0.72), v(k + 1, 0.60), v(k, 0.60), glaise::avec(rvb(0xf7b14f), 4.6)); }
    c.spawn((Cercle, Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.gens.clone()), NotShadowCaster, Transform::default()));
    // Les fumées et les flammes sont des éclats de couleur pleine, qui fondent au lieu de pâlir.
    let eclat = |c: [f32; 4]| { let mut g = Glaise::default(); g.boule(Vec3::ZERO, Vec3::splat(0.5), c); g.maille() };
    let (fumee, noire, vive, rouge, or) = (mailles.add(eclat(rvb(0x8a858c))), mailles.add(eclat(rvb(0x35313a))), mailles.add(eclat([1.0, 0.72, 0.28, 8.0])), mailles.add(eclat([1.0, 0.36, 0.10, 7.0])), mailles.add(eclat([0.85, 1.0, 0.40, 9.0])));
    for n in 0..BOUFFEES { c.spawn((Bouffee(n), Mesh3d(match n % 4 { 0 => fumee.clone(), 1 => vive.clone(), 2 => rouge.clone(), _ => noire.clone() }), MeshMaterial3d(if matches!(n % 4, 1 | 2) { a.gens.clone() } else { a.fumee.clone() }), NotShadowCaster, Transform::default(),
        Visibility::Hidden)); }
    for n in 0..LUCIOLES { c.spawn((Luciole(n), Mesh3d(or.clone()), MeshMaterial3d(a.gens.clone()), NotShadowCaster, Transform::default(), Visibility::Hidden)); }
    c.insert_resource(a);
}

/// Bâtit en volume l'endroit où l'on arrive.
fn planter(mut c: Commands, p: Res<Partie>, f: Res<Formes>, a: Res<Atelier>, mut mailles: ResMut<Assets<Mesh>>, mut matieres: ResMut<Assets<Matiere>>, mut images: ResMut<Assets<Image>>, mut feux: ResMut<Feux>, stock: Res<effets::Stock>, mut vue: Local<Option<(u32, bool)>>, vieux: Query<Entity,
    Or<(With<Haut>, With<Bas>, With<Pousse>, With<Clarte>, With<effets::Croix>, With<effets::Barriere>, With<effets::Poutres>)>>) {
    let neige = p.b.enneige();
    if *vue == Some((p.b.scene, neige)) { return; }
    *vue = Some((p.b.scene, neige));
    for e in &vieux { c.entity(e).despawn(); }
    let (plan, desert) = (&p.b.plan, p.b.desert());
    let m = f.maisons[p.b.w.lieux[p.b.lieu].proprietaire].to_srgba();
    let rive = decor::Rive::new(plan);
    if let Some(mut s) = matieres.get_mut(&a.sol) { s.base.base_color_texture = Some(images.add(decor::terre(plan, p.b.terrain(), &rive, desert))); }
    let (sol, eau) = decor::relief(&rive, decor::niveau(plan));
    c.spawn((Pousse, Mesh3d(mailles.add(sol)), MeshMaterial3d(a.sol.clone())));
    if let Some(e) = decor::inonder(plan) { c.spawn((Pousse, Mesh3d(mailles.add(e)), MeshMaterial3d(a.eau.clone()), NotShadowCaster)); }
    if p.b.route.is_none() { for s in &plan.sorties { effets::barrer(&mut c, &stock, &a, decor::lieu(s.1.0 as f32 + 0.5, s.1.1 as f32 + 0.5)); } }
    if let Some(e) = eau { c.spawn((Pousse, Mesh3d(mailles.add(e)), MeshMaterial3d(a.eau.clone()), NotShadowCaster)); }
    for g in decor::pousser(plan, p.b.terrain(), neige, desert) { c.spawn((Pousse, Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.solide.clone()))); }
    let (g, torches) = decor::garnir(plan, !desert && p.b.route.is_none());
    if !g.vide() { c.spawn((Pousse, Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.solide.clone()))); }
    if p.b.foire_ouverte() { c.spawn((Pousse, Mesh3d(mailles.add(passages::foire(plan).maille())), MeshMaterial3d(a.solide.clone()))); }
    if !desert && p.b.route.is_none() {
        let g = cour::garnir(plan, neige);
        if !g.vide() { c.spawn((Pousse, Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.solide.clone()))); }
        let etals = basse_cour::etals(&p.b);
        if !etals.is_empty() {
            let mut g = Glaise::default();
            for (n, e) in etals { passages::etal(&mut g, n, e); }
            c.spawn((Pousse, basse_cour::Marche, Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.solide.clone()), Visibility::Hidden));
        }
    }
    let mut lampe = |ou: Vec3, force: f32, piece: Option<usize>| { c.spawn((Clarte { force, piece }, PointLight { color: Color::srgb(1.0, 0.72, 0.42), range: 13.0, radius: 0.1, intensity: 0.0, shadow_maps_enabled: false, ..default() }, Transform::from_translation(ou),
        Visibility::Hidden)); };
    for &t in &torches { lampe(t + Vec3::Y * 0.3, 1.5, None); }
    *feux = Feux { cheminees: vec![], torches };
    let siege = plan.batiments.iter().position(|t| t.usage == Usage::Manoir).zip(bannieres::drap(&p.b));
    let mut batis = vec![];
    for n in 0..plan.batiments.len() {
        let mut b = decor::batir(plan, n, [m.red, m.green, m.blue, 1.0], desert);
        if let Some((_, (_, _, blason))) = siege.filter(|s| s.0 == n && !desert) { passages::draps(&mut b.haut, &plan.batiments[n], blason); }
        for l in &b.lampes { lampe(l.ou, l.force, l.piece); }
        if let Some(v) = b.cheminee { feux.cheminees.push((n, v)); }
        batis.push((n, b));
    }
    for (n, b) in batis {
        let ouvert = b.haut.vide();
        if plan.batiments[n].usage == Usage::Logis && !ouvert {
            if let Some(ou) = b.croix { effets::croiser(&mut c, &stock, &a, n, ou); }
            c.spawn((effets::Poutres(n), Mesh3d(mailles.add(decor::ecrouler(plan.batiments[n].zone).maille())), MeshMaterial3d(a.charbon.clone()), Visibility::Hidden));
        }
        if !ouvert { c.spawn((Haut(n), Mesh3d(mailles.add(b.haut.maille())), MeshMaterial3d(a.solide.clone()))); }
        if !b.bas.vide() { let mut e = c.spawn((Mesh3d(mailles.add(b.bas.maille())), MeshMaterial3d(a.solide.clone()))); if ouvert { e.insert(Pousse); } else { e.insert(Bas(n)); } }
    }
}
/// Ce qui tient au lieu sans appartenir à un bâtiment.
#[derive(Component)]
struct Pousse;

fn decouvrir(p: Res<Partie>, mut hauts: Query<(&Haut, &mut Visibility), Without<Bas>>, mut bas: Query<(&Bas, &mut Visibility), Without<Haut>>) {
    let ouvert = |n: usize| p.b.pieces.contains(&n) || p.b.brule(n);
    for (h, mut v) in &mut hauts { v.set_if_neq(if ouvert(h.0) { Visibility::Hidden } else { Visibility::Inherited }); }
    for (b, mut v) in &mut bas { v.set_if_neq(if ouvert(b.0) { Visibility::Inherited } else { Visibility::Hidden }); }
}

/// L'heure en décimales, et ce qu'il fait noir : 0 en plein jour, 1 la nuit.
fn heure(p: &Partie) -> (f32, f32) {
    let (h, m) = p.b.heure();
    let h = h as f32 + m as f32 / 60.0;
    (h, if h < 12.0 { (7.5 - h) / 2.5 } else { (h - 18.5) / 2.5 }.clamp(0.0, 1.0))
}

/// Le soleil, la lune, les lampes : la couleur du temps qui passe.
fn eclairer(p: Res<Partie>, temps: Res<Time>, a: Res<Atelier>, mut matieres: ResMut<Assets<Matiere>>, mut plates: ResMut<Assets<Ecran>>, mut fond: ResMut<GlobalAmbientLight>, astre: Single<(&mut DirectionalLight, &mut Transform), With<Astre>>, mut lampes: Query<(&Clarte,
    &mut PointLight, &mut Visibility, &Transform), Without<Astre>>, gens: Query<(&Silhouette, &Transform), (Without<Astre>, Without<Clarte>)>) {
    let (h, noir) = heure(&p);
    let ciel = p.b.ciel();
    let couvert = match ciel { Ciel::Clair => 0.0, Ciel::Neige => 0.55, Ciel::Pluie => 0.72, Ciel::Brouillard => 0.80, Ciel::Tempete => 0.85 };
    let (mut l, mut t) = astre.into_inner();
    // Le soleil fait le tour par le sud, bas le matin et le soir ; la lune reste haute, à l'est.
    let jour = ((h - 6.0) / 13.5).clamp(0.0, 1.0);
    let or = (1.0 - (jour * 2.0 - 1.0).abs()).clamp(0.0, 1.0);
    let clair = |a: Vec3, b: Vec3, t: f32| a.lerp(b, t.clamp(0.0, 1.0));
    let lune = noir > 0.75;
    let (angle, leve) = if lune { (0.9f32, 0.95f32) } else { (std::f32::consts::FRAC_PI_2 * (1.0 - 2.0 * jour) * 0.92, 0.24 + 0.72 * (or * std::f32::consts::FRAC_PI_2).sin()) };
    let vers = Vec3::new(angle.sin() * leve.cos(), leve.sin(), angle.cos() * leve.cos());
    // Par petits crans : les ombres avancent sans trembler.
    let vers = (vers * 90.0).round() / 90.0;
    *t = Transform::from_translation(vers).looking_at(Vec3::ZERO, Vec3::Y);
    let teinte = if lune { Vec3::new(0.42, 0.56, 1.0) } else { clair(Vec3::new(1.0, 0.50, 0.22), Vec3::new(1.0, 0.92, 0.78), or * 2.2) };
    l.color = Color::linear_rgb(teinte.x, teinte.y, teinte.z);
    let force = if lune { 1500.0 * ((noir - 0.75) * 4.0) } else { 9000.0 * (1.0 - noir / 0.75).max(0.0).sqrt() };
    l.illuminance = force * (1.0 - couvert * 0.85);
    let air = clair(clair(Vec3::new(0.62, 0.60, 0.82), Vec3::new(0.72, 0.82, 1.0), or * 2.0), Vec3::new(0.26, 0.34, 0.74), noir);
    fond.color = Color::linear_rgb(air.x, air.y, air.z);
    fond.brightness = (900.0 + 700.0 * couvert) * (1.0 - noir) + 420.0 * noir;
    let s = temps.elapsed_secs();
    for (k, mut l, mut v, t) in &mut lampes {
        let vu = match k.piece { Some(n) => p.b.pieces.contains(&n), None => noir > 0.15 };
        v.set_if_neq(if vu { Visibility::Inherited } else { Visibility::Hidden });
        let u = t.translation.x * 1.7 + t.translation.z;
        let vacille = 1.0 + 0.10 * ((s * 8.0).floor() * 1.9 + u).sin() * ((s * 8.0).floor() * 0.7 + u).cos();
        l.intensity = 260_000.0 * k.force * vacille * if k.piece.is_some() { 0.45 + 0.55 * noir } else { noir };
    }
    let suivi = gens.iter().find(|(s, _)| s.qui == p.b.mene).map(|(_, t)| Vec4::new(t.translation.x, 0.0, -t.translation.y, 0.0) / METRE);
    let heros = gens.iter().find(|(s, _)| s.qui == p.b.mene).filter(|_| p.b.pieces.is_empty()).map_or(Vec4::ZERO, |(_, t)| Vec4::new(t.translation.x / METRE, 0.0, -t.translation.y / METRE, PENTE.cos() / PENTE.sin()));
    let vent = match ciel { Ciel::Tempete => 3.2, Ciel::Pluie => 1.8, Ciel::Brouillard => 0.4, _ => 1.0 };
    for (m, genre) in [(&a.solide, 0.0), (&a.sol, 1.0), (&a.eau, 2.0), (&a.gens, 3.0), (&a.fumee, 4.0), (&a.rouge, 3.0), (&a.roussi, 0.0), (&a.charbon, 0.0)] { if let Some(mut m) = matieres.get_mut(m) { m.extension.m = Reglage { ciel: Vec4::new(noir, p.b.enneige() as i32 as f32, vent,
        genre), heros }; } }
    if let Some(mut e) = plates.get_mut(&a.ecran) {
        let dehors = p.b.pieces.is_empty() as i32 as f32;
        let r = &mut e.r;
        if let Some(h) = suivi { r.heros = h; }
        let voulu = Vec4::new(noir, dehors * match ciel { Ciel::Brouillard => 0.94, Ciel::Tempete => 0.80, Ciel::Neige => 0.15, _ => 0.0 }, dehors * match ciel { Ciel::Pluie => 1.0, Ciel::Tempete => 0.6, _ => 0.0 }, dehors * match ciel { Ciel::Neige => 0.6, Ciel::Tempete => 1.0,
            _ => 0.0 });
        let k = (temps.delta_secs() * 1.5).min(1.0);
        r.ciel = if r.taille.w == 0.0 { voulu } else { r.ciel.lerp(voulu, k) }.with_x(noir);
        // La brume du matin et du soir, plus épaisse par temps humide.
        let aube = (1.0 - ((h - 6.8) / 1.8).abs()).max(1.0 - ((h - 20.0) / 2.6).abs()).max(0.0);
        let b = clair(clair(Vec3::new(0.24, 0.17, 0.20), Vec3::new(0.46, 0.50, 0.54), or * 3.0), Vec3::new(0.030, 0.042, 0.085), noir * 1.1);
        // Le brouillard du jour est gris, pas blanc : on doit encore y lire les lampes.
        let b = b.lerp(clair(b * 0.42, Vec3::new(0.016, 0.020, 0.032), noir), r.ciel.y);
        r.brume = Vec4::new(b.x, b.y, b.z, dehors * (0.15 * aube + 0.06 * noir + 0.15 * couvert).min(0.35));
        r.etat = Vec4::new(if p.b.a_terre(p.b.moi) || !p.b.w.vivant(p.b.moi) { 0.8 } else { 0.0 }, 0.0, 0.92 + 0.80 * noir - 0.14 * p.b.enneige() as i32 as f32 * (1.0 - noir), 0.0);
    }
}

fn cycle(n: usize, k: i32) -> f32 { glaise::sort(n as i32, k, 99) }

/// Les cheminées fument, les torches flambent, les toits brûlent. Chaque bouffée ne dépend que de l'heure et de son numéro.
fn fumer(p: Res<Partie>, temps: Res<Time>, feux: Res<Feux>, mut bouffees: Query<(&Bouffee, &mut Transform, &mut Visibility), Without<Luciole>>, mut lucioles: Query<(&Luciole, &mut Transform, &mut Visibility), Without<Bouffee>>, cam: Single<&Transform, (With<Camera2d>,
    Without<Bouffee>, Without<Luciole>)>) {
    let t = (temps.elapsed_secs() * 12.0).floor() / 12.0;
    let (h, noir) = heure(&p);
    let vent = if p.b.ciel() == Ciel::Tempete { 3.0 } else { 0.7 };
    let brasiers: Vec<_> = p.b.brasiers.iter().filter_map(|f| p.b.plan.batiments.get(f.toit).map(|b| (f, b.zone))).collect();
    let fument: Vec<_> = feux.cheminees.iter().filter(|(n, _)| !(n * 7 + h as usize / 3).is_multiple_of(3) || noir > 0.3).collect();
    for (b, mut tr, mut v) in &mut bouffees {
        let (r, g) = (cycle(b.0, 1), cycle(b.0, 2));
        let (chaud, noire) = (matches!(b.0 % 4, 1 | 2), b.0 % 4 == 3);
        let ou = if let Some((f, z)) = (!brasiers.is_empty() && b.0 % 4 != 0).then(|| brasiers[b.0 / 4 % brasiers.len()]) {
            // Un toit en feu : les flammes naissent partout dessus, la fumée part haut.
            let force = (f.force as f32 / 1000.0).clamp(0.15, 1.0);
            let vie = (t * (0.5 + 0.4 * r) + g * 7.0).fract();
            let base = decor::lieu(z.x as f32 + z.l as f32 * (0.5 + (cycle(b.0, 3) - 0.5) * (0.4 + 0.6 * force)), z.y as f32 + z.h as f32 * (0.5 + (cycle(b.0, 4) - 0.5) * (0.4 + 0.6 * force)));
            Some((base + Vec3::new(vent * vie * 1.5, 2.6 + vie * if noire { 7.0 } else { 3.0 }, 0.0), (0.5 + force) * if noire { 0.6 + 1.6 * vie } else { 1.5 * (1.0 - vie) }))
        } else if chaud && noir > 0.15 && !feux.torches.is_empty() {
            let vie = (t * (0.9 + 0.6 * r) + g * 5.0).fract();
            Some((feux.torches[b.0 / 4 % feux.torches.len()] + Vec3::new((r - 0.5) * 0.22 + vent * vie * 0.15, vie * 0.75, (g - 0.5) * 0.2), 0.34 * (1.0 - vie)))
        } else if b.0 % 4 == 0 && !fument.is_empty() {
            let vie = (t * 0.16 + g * 9.0).fract();
            let c = fument[b.0 / 4 % fument.len()].1;
            Some((c + Vec3::new(vent * (vie * 2.4 + vie * vie * 1.6) + (vie * 9.0 + r * 6.0).sin() * 0.18, vie * 4.6, 0.0), (0.35 + 1.0 * vie) * (1.0 - vie.powi(3))))
        } else { None };
        match ou {
            Some((ou, taille)) if taille > 0.06 => { *tr = Transform::from_translation(ou).with_scale(Vec3::splat(taille)); v.set_if_neq(Visibility::Inherited); }
            _ => { v.set_if_neq(Visibility::Hidden); }
        }
    }
    let douce = noir > 0.35 && p.b.ciel() == Ciel::Clair && !p.b.enneige() && p.b.pieces.is_empty();
    for (l, mut tr, mut v) in &mut lucioles {
        // Elles tournent en rond autour de la vue, et ne s'aventurent que sur l'herbe.
        let k = |i: i32| cycle(l.0, 10 + i);
        let pan = Vec2::new(40.0, 34.0);
        let c = Vec2::new(cam.translation.x, -cam.translation.y) / METRE;
        let o = Vec2::new(k(0), k(1)) * pan + Vec2::new((t * 0.5 + k(2) * 9.0).sin(), (t * 0.4 + k(3) * 9.0).cos()) * 1.5;
        let o = c + (o - c).rem_euclid(pan) - pan / 2.0;
        let case = (o.x.floor() as i32 + COTE / 2, o.y.floor() as i32 + COTE / 2);
        let brille = (t * (0.6 + 0.5 * k(4)) + k(5) * 6.0).sin() > 0.1;
        let vu = douce && brille && p.b.plan.sol(case) == chronique::bulle::plan::Sol::Herbe;
        v.set_if_neq(if vu { Visibility::Inherited } else { Visibility::Hidden });
        *tr = Transform::from_translation(Vec3::new(o.x, 0.7 + 0.5 * (t * 0.8 + k(6) * 6.0).sin(), o.y)).with_scale(Vec3::splat(0.11));
    }
}

fn cercler(anneau: Single<(&Transform, &Visibility), (With<Anneau>, Without<Cercle>)>, mut cercle: Single<(&mut Transform, &mut Visibility), With<Cercle>>) {
    cercle.0.translation = Vec3::new(anneau.0.translation.x, 0.0, -anneau.0.translation.y) / METRE;
    cercle.1.set_if_neq(*anneau.1);
}

/// Cale la vue sur la grille des gros pixels, et rend le reste à l'agrandissement : rien ne tremble, et tout glisse.
fn cadrer(temps: Res<Time>, a: Res<Atelier>, fenetre: Single<&Window, With<PrimaryWindow>>, plate: Single<(&Transform, &Projection), (With<Camera2d>, Without<Volume>, Without<Cadre>)>, volume: Single<(&mut Transform, &mut Projection), (With<Volume>, Without<Cadre>)>,
    mut cadre: Single<&mut Transform, (With<Cadre>, Without<Volume>)>, mut images: ResMut<Assets<Image>>, mut plates: ResMut<Assets<Ecran>>) {
    let (Projection::Orthographic(o), (mut vt, mut vp)) = (plate.1, volume.into_inner()) else { return };
    let gros = (fenetre.physical_height() as f32 / LIGNES).round().max(1.0);
    let pair = |n: u32| ((n as f32 / gros).ceil() as u32 + 3) & !1;
    let taille = UVec2::new(pair(fenetre.physical_width()), pair(fenetre.physical_height()));
    if images.get(&a.tableau).is_some_and(|i| i.size() != taille) && let Some(mut i) = images.get_mut(&a.tableau) { i.resize(bevy::render::render_resource::Extent3d { width: taille.x, height: taille.y, depth_or_array_layers: 1 }); }
    // Un gros pixel, en mètres.
    let grain = gros / fenetre.scale_factor() * o.scale / METRE;
    let (sin, cos) = (PENTE.sin(), PENTE.cos());
    let c = plate.0.translation;
    let vise = Vec2::new(c.x / METRE, c.y / METRE * sin);
    let cale = (vise / grain).floor() * grain;
    let cible = Vec3::new(cale.x, 0.0, -cale.y / sin);
    *vt = Transform::from_translation(cible + Vec3::new(0.0, sin, cos) * 70.0).looking_at(cible, Vec3::Y);
    let etendue = taille.as_vec2() * grain;
    if let Projection::Orthographic(o) = &mut *vp { o.scaling_mode = ScalingMode::Fixed { width: etendue.x, height: etendue.y }; }
    let reste = (cale - vise) * METRE;
    **cadre = Transform::from_xyz(c.x + reste.x, c.y + reste.y / sin, -50.0).with_scale(Vec3::new(etendue.x * METRE, etendue.y * METRE / sin, 1.0));
    if let Some(mut e) = plates.get_mut(&a.ecran) { e.r.taille = Vec4::new(taille.x as f32, taille.y as f32, grain, temps.elapsed_secs()); e.r.vue = Vec4::new(cale.x, cale.y, cos, sin); e.tableau = a.tableau.clone(); }
}

/// Les textes passent du côté visible, redressés, et les noms montent au-dessus des têtes.
fn etiqueter(mut c: Commands, neufs: Query<(Entity, Has<Nom>, Has<Chiffre>, Has<Toit>), Added<Text2d>>, mut textes: Query<&mut Transform, With<Text2d>>, noms: Query<Entity, With<Nom>>) {
    for (e, nom, chiffre, toit) in &neufs {
        c.entity(e).insert(RenderLayers::layer(1));
        // Les dégâts montent d'une poitrine, les noms des bâtiments se lisent sur le toit.
        let haut = if chiffre { 1.6 } else if toit { 2.6 } else { 0.0 };
        if !nom && let Ok(mut t) = textes.get_mut(e) { t.scale.y /= PENTE.sin(); t.translation.y += haut * METRE * PENTE.cos() / PENTE.sin(); }
    }
    for e in &noms { if let Ok(mut t) = textes.get_mut(e) { let s = t.scale.x; t.scale.y = s / PENTE.sin(); let v = t.translation.truncate(); let d = v.normalize_or_zero() * 2.2 * METRE * PENTE.cos() / PENTE.sin() / 1.5; if v.length() < METRE * 1.2 { t.translation += d.extend(0.0); } } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chronique::bulle::{partie::Depart, plan::CENTRE};

    /// La charte et le code disent la même chose, teinte par teinte.
    #[test]
    fn la_charte_dit_vrai() {
        let charte = include_str!("../../CHARTE_GRAPHIQUE.md");
        let dites: Vec<u32> = charte.split('#').skip(1).filter_map(|m| u32::from_str_radix(m.get(..6)?, 16).ok()).collect();
        assert_eq!(dites, PALETTE, "la palette de CHARTE_GRAPHIQUE.md n'est pas celle du code");
        let virgule = |x: f32| x.to_string().replace('.', ",");
        for (quoi, dit) in [("PENTE", format!("{} radian", virgule(PENTE))), ("LIGNES", format!("environ {LIGNES} lignes")), ("EAU", format!("{} m sous le sol", virgule(-decor::EAU)))] { assert!(charte.contains(&dit), "{quoi} : la charte devrait dire « {dit} »"); }
        assert!(include_str!("ecran.wesl").contains(&format!("const EAU: f32 = {};", decor::EAU)), "ecran.wesl met l'eau à un autre niveau");
    }

    /// Cliquer sur le faîte d'un toit désigne ce bâtiment, ou celui qui le cache.
    #[test]
    fn on_vise_ce_qu_on_voit() {
        let mut b = Bulle::new(Depart::monde(1, 1), 0);
        // Une tente aussi se vise par sa toile.
        b.plan.camper();
        assert!(b.plan.batiments.iter().any(|t| t.usage == Usage::Camp));
        let mut nets = 0;
        let toits: Vec<_> = b.plan.batiments.iter().enumerate().filter(|(_, t)| t.usage != Usage::Ruine).collect();
        for &(n, t) in &toits {
            let (mur, monte) = decor::dimensions(t);
            let pied = ecran(t.zone.x * CASE + t.zone.l * CASE / 2, t.zone.y * CASE + t.zone.h * CASE / 2);
            let vu = decor::viser(&b, pied + Vec2::Y * (mur + monte - 0.3) * PENTE.cos() / PENTE.sin() * METRE).expect("un toit qu'on ne peut pas viser");
            let (x, y) = terrain(vu);
            let m = decor::bati(&b.plan, (x.div_euclid(CASE), y.div_euclid(CASE))).expect("on vise à côté");
            assert!(m == n || b.plan.batiments[m].zone.y > t.zone.y, "le toit {n} désigne {m}, qui est derrière lui");
            nets += (m == n) as usize;
        }
        assert!(nets * 2 > toits.len(), "{nets} toits visés juste sur {}", toits.len());
        assert!(decor::viser(&b, ecran(CENTRE.0 * CASE, CENTRE.1 * CASE)).is_none(), "la place n'est pas un toit");
    }

    /// De biais, la tête compte autant que les pieds ; vu d'aplomb, il n'y a que les pieds.
    #[test]
    fn on_vise_une_tete() {
        let (pixel, simple) = (Relief { biais: PENTE.cos() / PENTE.sin(), toit: decor::viser }, Relief::default());
        let (pieds, tete) = (Vec2::new(40.0, -70.0), Vec2::new(40.0, -70.0 + 1.9 * PENTE.cos() / PENTE.sin() * METRE));
        assert!(pixel.ecart(pieds, 2.0, pieds) < 0.01 && pixel.ecart(pieds, 2.0, tete) < 0.01);
        assert!(simple.ecart(pieds, 2.0, tete) > 0.9 * METRE);
    }
}

