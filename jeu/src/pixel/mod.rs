//! Le rendu « pixel » : le même jeu, modelé en volume, peint tout petit, puis agrandi sans flou.
//!
//! Le rendu simple continue de tourner sans être vu (sa caméra regarde ailleurs) : il reste la référence, et ce rendu-ci lit ses silhouettes.
//! Le style est fixé dans `jeu/CHARTE_GRAPHIQUE.md`, à lire avant d'y toucher.

mod batiments;
mod betail;
mod corps;
mod cour;
mod decor;
mod effets;
mod flore;
pub mod frontispice;
mod gens;
mod glaise;
mod interface;
mod interieurs;
mod lueurs;
mod merveilles;
pub mod controle;
pub mod mesure;
mod ouvrages;
mod palette;
mod parchemin;
mod passages;
mod police;
pub mod rideau;
mod saison;
mod terre;
mod toile;
pub mod vernis;
mod visages;
mod volee;

use super::*;
use bevy::{asset::embedded_asset, camera::{visibility::{NoFrustumCulling, RenderLayers}, Hdr, ImageRenderTarget, RenderTarget}, core_pipeline::tonemapping::{DebandDither, Tonemapping}, image::ImageSampler,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, ShadowFilteringMethod}, mesh::{MeshVertexBufferLayoutRef}, pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin}, post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter},
    render::render_resource::{AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, ColorWrites, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError, TextureFormat},
    shader::ShaderRef, sprite_render::{Material2d, Material2dPlugin}, tasks::{ComputeTaskPool, TaskPool}};
use glaise::{rvb, Glaise};
use lueurs::{Lampe, Sorte};
use mesure::{avant, cadence, pres, Crans, CASE_EN_PIXELS, HAUT, PX, SOL};
use rideau::Rideau;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const BOUFFEES: usize = 130;
const NOIRES: usize = 12;
const LUCIOLES: usize = 40;

#[derive(Clone, Copy, ShaderType, Debug, Default, Reflect)]
struct Reglage { ciel: Vec4, heros: Vec4, soleil: Vec4, zenith: Vec4, rebond: Vec4, teinte: Vec4, oeil: Vec4 }
/// Ce dont tout est fait. `pose` : une ombre ou une lueur, qui change ce qui est dessous sans rien dire de sa hauteur.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[bind_group_data(Pose2)]
struct Matiere { #[uniform(0)] m: Reglage, #[texture(1)] #[sampler(2)] lueurs: Option<Handle<Image>>, #[texture(3)] #[sampler(4)] peinture: Option<Handle<Image>> }
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
struct Pose2 { ombre: bool, fumee: bool }
impl From<&Matiere> for Pose2 { fn from(m: &Matiere) -> Self { Pose2 { ombre: m.m.ciel.w == 5.0, fumee: matches!(m.m.ciel.w as i32, 4 | 6) } } }
impl Material for Matiere {
    fn vertex_shader() -> ShaderRef { "embedded://jeu/pixel/matiere.wesl".into() }
    fn fragment_shader() -> ShaderRef { "embedded://jeu/pixel/matiere.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { if self.m.ciel.w >= 4.0 { AlphaMode::Blend } else { AlphaMode::Opaque } }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, k: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        let k = k.bind_group_data;
        // L'ombre multiplie, la fumée voile ; ni l'une ni l'autre ne touche à la hauteur de ce qui est dessous.
        if (k.ombre || k.fumee) && let Some(f) = &mut d.fragment { for c in f.targets.iter_mut().flatten() {
            let fois = BlendComponent { src_factor: BlendFactor::Dst, dst_factor: BlendFactor::Zero, operation: BlendOperation::Add };
            (c.blend, c.write_mask) = (Some(if k.ombre { BlendState { color: fois, alpha: fois } } else { BlendState::ALPHA_BLENDING }), ColorWrites::COLOR);
        } }
        Ok(())
    }
}

#[derive(Clone, Copy, ShaderType, Debug, Default, Reflect)]
struct Reglages { taille: Vec4, vue: Vec4, ciel: Vec4, brume: Vec4, etat: Vec4, heros: Vec4, piece: Vec4, soleil: Vec4, rais: Vec4, ombres: Vec4, clartes: Vec4 }
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
struct Ecran { #[uniform(0)] r: Reglages, #[texture(1)] tableau: Handle<Image>, #[texture(2, dimension = "3d")] table: Handle<Image>, #[texture(3)] #[sampler(4)] lueurs: Option<Handle<Image>> }
impl Material2d for Ecran { fn fragment_shader() -> ShaderRef { "embedded://jeu/pixel/ecran.wesl".into() } }

/// Les matières communes à tout le monde, et les deux images : le tableau où l'on peint, le tirage qu'on agrandit.
#[derive(Resource)]
struct Atelier { solide: Handle<Matiere>, dedans: Handle<Matiere>, sol: Handle<Matiere>, eau: Handle<Matiere>, gens: Handle<Matiere>, fumee: Handle<Matiere>, ombre: Handle<Matiere>, air: Handle<Matiere>,
    rouge: Handle<Matiere>, pale: Handle<Matiere>, roussi: Handle<Matiere>, charbon: Handle<Matiere>, ecran: Handle<Ecran>, tableau: Handle<Image>, tirage: Handle<Image> }
impl Atelier { fn matieres(&self) -> [&Handle<Matiere>; 12] { [&self.air, &self.solide, &self.dedans, &self.sol, &self.eau, &self.gens, &self.fumee, &self.ombre, &self.rouge, &self.pale, &self.roussi, &self.charbon] } }

#[derive(Component)]
struct Volume;
#[derive(Component)]
struct Haut(usize);
#[derive(Component)]
struct Bas(usize);
#[derive(Component)]
struct Astre;
#[derive(Component)]
struct Cadre;
#[derive(Component)]
struct Cercle;
#[derive(Component)]
struct Bouffee(usize);
/// Une fumée : celle qui sort de ce bâtiment, ou l'une des noires, que se partagent les toits en feu.
#[derive(Component)]
enum Panache { Souche(usize), Noir(usize) }
#[derive(Component)]
struct Luciole(usize);
/// Les torches de l'endroit, d'où sautent des étincelles.
#[derive(Resource, Default)]
struct Torches(Vec<Vec3>);
/// Les lampes d'un lieu, et la maison de chacune ; puis les maisons brûlées, la dernière fois qu'on a compté la lumière.
#[derive(Resource, Default)]
struct Foyers { scene: Option<u32>, lampes: Vec<(Option<usize>, Lampe)>, brulees: Option<Vec<usize>> }
/// Ce qui tient encore d'une maison brûlée.
#[derive(Component)]
struct Restes;

pub struct Pixel;
impl Plugin for Pixel {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "matiere.wesl");
        embedded_asset!(app, "ecran.wesl");
        app.add_plugins((MaterialPlugin::<Matiere>::default(), Material2dPlugin::<Ecran>::default()))
            .insert_resource(DirectionalLightShadowMap { size: 4096 })
            .init_resource::<Torches>()
            .init_resource::<Foyers>()
            .init_resource::<Masque>()
            .init_resource::<volee::Coins>()
            .insert_resource(Relief { biais: HAUT / SOL, toit: batiments::viser, ailleurs: AU_BORD, ..default() })
            .add_systems(Lever, ((dresser, volee::eclore).chain(), effets::preparer, gens::ranger, interface::graver).after(super::preparer))
            .add_systems(Update, regarder.before(super::camera).run_if(resource_exists::<Partie>))
            .add_systems(Update, (planter, allumer, gens::dresser, gens::lacher, gens::animer, ((effets::accompagner, effets::doubler).chain(), effets::placer, decouvrir, effets::marquer, eclairer, fumer, volee::vivre, cercler).chain(),
                cadrer).chain().after(super::poser).after(super::eclairer).before(super::photographier).run_if(resource_exists::<Partie>))
            .add_systems(Update, (interface::viser, interface::ajuster, interface::ceder, interface::copier, interface::habiller, interface::tenir, interface::etiqueter, interface::suivre, interface::montrer, parchemin::etaler,
                parchemin::sautiller).chain().after(cadrer).after(super::jauger).before(super::photographier).run_if(resource_exists::<Partie>));
    }
}

fn dresser(mut c: Commands, mut mailles: ResMut<Assets<Mesh>>, mut plates: ResMut<Assets<Ecran>>, mut matieres: ResMut<Assets<Matiere>>, mut images: ResMut<Assets<Image>>, cam: Single<(Entity, &mut Projection), With<Vue>>, fenetre: Single<&Window, With<PrimaryWindow>>) {
    let tableau = images.add(Image::new_target_texture(720, 450, TextureFormat::Rgba16Float, None));
    let mut petit = Image::new_target_texture(720, 450, TextureFormat::Rgba8UnormSrgb, None);
    petit.sampler = ImageSampler::nearest();
    let (tirage, table) = (images.add(petit), images.add(palette::table()));
    let ecran = plates.add(Ecran { r: Reglages::default(), tableau: tableau.clone(), table, lueurs: None });
    let mut teinter = |genre: f32, c: [f32; 3], dedans: bool| matieres.add(Matiere { m: Reglage { ciel: Vec4::new(0.0, 0.0, 1.0, genre), teinte: Vec4::new(c[0], c[1], c[2], dedans as i32 as f32), ..default() }, lueurs: None, peinture: None });
    const UN: [f32; 3] = [1.0; 3];
    let a = Atelier { solide: teinter(0.0, UN, false), dedans: teinter(0.0, UN, true), sol: teinter(1.0, UN, true), eau: teinter(2.0, UN, false), gens: teinter(3.0, UN, true), fumee: teinter(4.0, UN, false), ombre: teinter(5.0, UN, false), air: teinter(6.0, UN, false),
        rouge: teinter(3.0, [2.6, 0.35, 0.28], true), pale: teinter(3.2, UN, true),
        roussi: teinter(0.0, [0.42, 0.28, 0.20], false), charbon: teinter(0.0, [0.10, 0.085, 0.08], false), ecran: ecran.clone(), tableau: tableau.clone(), tirage: tirage.clone() };
    // La caméra plate ne voit plus que le tirage et les textes. Étirée en hauteur, elle tombe juste sur le sol vu de biais : la souris n'a rien à savoir.
    let (cam, mut vue) = cam.into_inner();
    if let Projection::Orthographic(o) = &mut *vue { o.scale = METRE / CASE_EN_PIXELS * fenetre.scale_factor() / gros(&fenetre); }
    c.entity(cam).insert((vernis::Vernis, RenderLayers::layer(1), Transform::from_scale(Vec3::new(1.0, 1.0 / SOL, 1.0))));
    c.spawn((Cadre, RenderLayers::layer(1), Sprite { image: tirage.clone(), custom_size: Some(Vec2::ONE), ..default() }, Transform::default(), NoFrustumCulling));
    // Le volume, peint dans le tableau ; puis le tableau, repris pixel par pixel dans le tirage.
    c.spawn((Volume, Camera3d::default(), Camera { order: -2, clear_color: ClearColorConfig::Custom(Color::linear_rgba(0.004, 0.005, 0.008, 1.0)), ..default() }, RenderTarget::Image(ImageRenderTarget { handle: tableau, scale_factor: 1.0 }),
        Hdr, Msaa::Off, Tonemapping::None, DebandDither::Disabled, ShadowFilteringMethod::Hardware2x2,
        Bloom { intensity: 0.10, low_frequency_boost: 0.55, low_frequency_boost_curvature: 0.9, prefilter: BloomPrefilter { threshold: 2.6, threshold_softness: 0.3 }, composite_mode: BloomCompositeMode::Additive, ..Bloom::NATURAL },
        Projection::from(OrthographicProjection { near: 0.0, far: RECUL * 2.0, scaling_mode: ScalingMode::Fixed { width: 45.0, height: 28.0 }, ..OrthographicProjection::default_3d() }), Transform::default()));
    let plan = OrthographicProjection { scaling_mode: ScalingMode::Fixed { width: 1.0, height: 1.0 }, ..OrthographicProjection::default_2d() };
    c.spawn((Camera2d, Camera { order: -1, clear_color: ClearColorConfig::None, ..default() }, RenderTarget::Image(ImageRenderTarget { handle: tirage, scale_factor: 1.0 }), Msaa::Off, Tonemapping::None, DebandDither::Disabled, RenderLayers::layer(2), Projection::from(plan)));
    c.spawn((RenderLayers::layer(2), Mesh2d(mailles.add(Rectangle::new(1.0, 1.0))), MeshMaterial2d(ecran), Transform::default(), NoFrustumCulling));
    c.spawn((Astre, DirectionalLight { shadow_maps_enabled: true, illuminance: 1000.0, ..default() }, CascadeShadowConfigBuilder { num_cascades: 1, minimum_distance: 0.0, maximum_distance: RECUL * 2.0, ..default() }.build(), Transform::default(), RenderLayers::from_layers(&[0, gens::COULISSE])));
    let mut g = Glaise::default();
    // Quatre arcs : on reconnaît celui qu'on mène sans lui mettre une auréole.
    for k in (0..48).filter(|k| k % 12 > 2) { let v = |k: i32, r: f32| { let a = (k as f32 - 1.0) / 48.0 * std::f32::consts::TAU; Vec3::new(a.sin() * r, 0.05, a.cos() * r) }; g.quad(v(k, 0.70), v(k + 1, 0.70), v(k + 1, 0.63), v(k, 0.63), glaise::avec(rvb(0xf4e2b0), 3.6)); }
    c.spawn((Cercle, Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.solide.clone()), NotShadowCaster, Transform::default()));
    // Les braises et les lucioles, un pixel ou deux.
    let eclat = |c: [f32; 4]| { let mut g = Glaise::default(); g.boule(Vec3::ZERO, Vec3::splat(0.5), c); g.maille() };
    let (braise, or) = (mailles.add(eclat([1.0, 0.50, 0.14, 8.0])), mailles.add(eclat([0.85, 1.0, 0.40, 9.0])));
    let langues: Vec<_> = (0..6).map(|k| { let mut g = Glaise::default(); g.langue(Vec3::ZERO, [(14, 20), (11, 25), (17, 17)][k % 3], 6.0, k as f32 / 6.0); mailles.add(g.maille()) }).collect();
    for n in 0..BOUFFEES { c.spawn((Bouffee(n), Mesh3d(if n % 2 == 0 { langues[n / 2 % 6].clone() } else { braise.clone() }), MeshMaterial3d(a.solide.clone()), NotShadowCaster, Transform::default(), Visibility::Hidden)); }
    for n in 0..NOIRES { let mut g = Glaise::default(); g.panache(Vec3::ZERO, n as f32 / NOIRES as f32, true); c.spawn((Panache::Noir(n), Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.fumee.clone()), NotShadowCaster, Transform::default(), Visibility::Hidden)); }
    for n in 0..LUCIOLES { c.spawn((Luciole(n), Mesh3d(or.clone()), MeshMaterial3d(a.solide.clone()), NotShadowCaster, Transform::default(), Visibility::Hidden)); }
    c.insert_resource(a);
}
/// Ce qu'on voit de pays au-delà du plan, en mètres. Plus en hauteur, où sont les panneaux : qui arrive par le nord ne doit pas naître dessous.
const AU_BORD: Vec2 = Vec2::new(8.0, 14.0);
/// À quelle distance on se tient du sol : juste assez pour que rien de haut ne passe derrière nous.
const RECUL: f32 = 42.0;
/// Combien de pixels de cette fenêtre fait un gros pixel.
fn gros(f: &Window) -> f32 { mesure::gros(f.physical_height()) }
/// Le grain ne change jamais, un seizième de mètre : zoomer ne fait que le grossir, toujours d'un compte rond.
fn crans(f: &Window) -> Crans { Crans::autour(gros(f), METRE / CASE_EN_PIXELS * f.scale_factor()) }

/// Le même travail sur chaque chose, partagé entre les cœurs : qui a fini prend la suivante. Les réponses gardent l'ordre des questions.
fn partager<Q: Send, R: Send + 'static>(questions: impl IntoIterator<Item = Q>, f: impl Fn(Q) -> R + Sync) -> Vec<R> {
    let f = &f;
    ComputeTaskPool::get_or_init(TaskPool::default).scope(|s| for q in questions { s.spawn(async move { f(q) }); })
}
/// Chaque point d'une image, par lots de quelques lignes.
fn par_points<T: Send>(d: &mut [T], large: i32, par_point: i32, f: impl Fn(i32, i32, &mut [T]) + Sync) {
    const LOT: i32 = 8;
    partager(d.chunks_mut((LOT * large * par_point) as usize).enumerate(), |(b, lignes)| for (k, p) in lignes.chunks_mut(par_point as usize).enumerate() { f(k as i32 % large, b as i32 * LOT + k as i32 / large, p); });
}

/// Bâtit en volume l'endroit où l'on arrive.
fn planter(mut c: Commands, p: Res<Partie>, f: Res<Formes>, a: Res<Atelier>, mut mailles: ResMut<Assets<Mesh>>, mut matieres: ResMut<Assets<Matiere>>, mut images: ResMut<Assets<Image>>, mut feux: ResMut<Torches>, stock: Res<effets::Stock>, pose: Res<Pose>,
    mut rideau: ResMut<Rideau>, mut masque: ResMut<Masque>, mut foyers: ResMut<Foyers>, mut vue: Local<Option<(u32, saison::Saison)>>,
    vieux: Query<Entity, Or<(With<Haut>, With<Bas>, With<Pousse>, With<effets::Croix>, With<effets::Barriere>, With<Restes>)>>) {
    let saison = saison::Saison::de(&p.b);
    if *vue == Some((p.b.scene, saison)) { return; }
    // Ailleurs, on bâtit derrière le rideau ; la neige, elle, tombe sous nos yeux.
    if vue.is_none_or(|v| v.0 != p.b.scene) && rideau.baisser() { return; }
    *vue = Some((p.b.scene, saison));
    for e in &vieux { c.entity(e).despawn(); }
    let (plan, desert) = (&p.b.plan, p.b.desert());
    c.insert_resource(volee::reperer(plan, saison, desert, |x, y| flore::nu(plan, p.b.terrain(), (x, y), saison, desert)));
    let m = f.maisons[p.b.w.lieux[p.b.lieu].proprietaire].to_srgba();
    let eaux = terre::Eaux::de(plan);
    if let Some(mut s) = matieres.get_mut(&a.sol) { s.peinture = Some(images.add(terre::peindre(plan, p.b.terrain(), &eaux, desert, saison))); }
    let (sol, eau) = decor::relief(plan, &eaux);
    c.spawn((Pousse, Mesh3d(mailles.add(sol)), MeshMaterial3d(a.sol.clone())));
    if p.b.route.is_none() { for s in &plan.sorties { effets::barrer(&mut c, &stock, &a, decor::lieu(s.1.0 as f32 + 0.5, s.1.1 as f32 + 0.5)); } }
    if let Some(e) = eau { c.spawn((Pousse, Mesh3d(mailles.add(e)), MeshMaterial3d(a.eau.clone()), NotShadowCaster)); }
    // Ce qui se dresse là pour de bon, et peut cacher quelqu'un.
    let mut debout = flore::pousser(plan, p.b.terrain(), &eaux, saison, [m.red, m.green, m.blue, 1.0], desert);
    let (g, torches) = decor::garnir(plan, !desert && p.b.route.is_none());
    debout.push(g);
    if p.b.foire_ouverte() { debout.push(passages::foire(plan)); }
    if !desert && p.b.route.is_none() {
        debout.push(cour::garnir(plan, saison));
        let etals = basse_cour::etals(&p.b);
        if !etals.is_empty() {
            let mut g = Glaise::default();
            for (n, e) in etals { passages::etal(&mut g, n, e); }
            c.spawn((Pousse, basse_cour::Marche, Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.solide.clone()), Visibility::Hidden));
        }
    }
    *foyers = Foyers { scene: Some(p.b.scene), lampes: torches.iter().map(|&t| (None, Lampe { ou: t, force: 1.0, sorte: Sorte::Flamme })).collect(), brulees: None };
    feux.0 = torches;
    let siege = plan.batiments.iter().position(|t| t.usage == Usage::Manoir).zip(bannieres::drap(&p.b));
    let mut batis = vec![];
    for (n, mut b) in partager(0..plan.batiments.len(), |n| batiments::batir(plan, n, [m.red, m.green, m.blue, 1.0], p.b.terrain(), saison, desert)).into_iter().enumerate() {
        if let Some((_, (_, _, blason))) = siege.filter(|s| s.0 == n && !desert) { passages::draps(&mut b.haut, &plan.batiments[n], blason); }
        foyers.lampes.extend(b.lampes.drain(..).map(|l| (Some(n), l)));
        if let Some(v) = b.cheminee {
            if pose.fond { marquer_la_souche(&mut c, v); } else { let mut g = Glaise::default(); g.panache(v, glaise::sort(n as i32, 3, 98), false); c.spawn((Pousse, Panache::Souche(n), Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.fumee.clone()), NotShadowCaster)); }
        }
        batis.push((n, b));
    }
    *masque = Masque::neuf();
    partager(debout.iter().chain(batis.iter().filter(|(n, _)| !p.b.brule(*n)).map(|(_, b)| if b.haut.vide() { &b.bas } else { &b.haut })), |g| masque.coucher(g, Vec3::ZERO));
    for t in &p.b.curiosites { masque.coucher(&merveilles::endroit(lointain::rang(t.quoi)), gens::debout(&Transform::from_translation(ecran(t.x, t.y).extend(0.0))).0); }
    for g in debout.into_iter().filter(|g| !g.vide()) { c.spawn((Pousse, Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.solide.clone()))); }
    for (n, b) in batis {
        let ouvert = b.haut.vide();
        if plan.batiments[n].usage == Usage::Logis && !ouvert && let Some(ou) = b.croix { effets::croiser(&mut c, &stock, &a, n, ou); }
        if !ouvert { c.spawn((Haut(n), Mesh3d(mailles.add(b.haut.maille())), MeshMaterial3d(a.solide.clone()))); }
        if !b.bas.vide() {
            let mut e = c.spawn((Mesh3d(mailles.add(b.bas.maille())), MeshMaterial3d(if ouvert { &a.solide } else { &a.dedans }.clone())));
            if ouvert { e.insert(Pousse); } else { e.insert(Bas(n)); }
            if !b.rais.vide() { let rais = mailles.add(b.rais.maille()); e.with_children(|c| { c.spawn((Mesh3d(rais), MeshMaterial3d(a.ombre.clone()), NotShadowCaster)); }); }
        }
    }
}
/// Ce qui tient au lieu sans appartenir à un bâtiment.
#[derive(Component)]
struct Pousse;

/// Cuit la clarté des lampes, et recommence quand un toit tombe ou se relève : une maison brûlée n'éclaire plus personne, et le ciel y entre.
fn allumer(mut c: Commands, p: Res<Partie>, a: Res<Atelier>, mut foyers: ResMut<Foyers>, mut mailles: ResMut<Assets<Mesh>>, mut matieres: ResMut<Assets<Matiere>>, mut plates: ResMut<Assets<Ecran>>, mut images: ResMut<Assets<Image>>, restes: Query<Entity, With<Restes>>) {
    let plan = &p.b.plan;
    let brulees: Vec<usize> = (0..plan.batiments.len()).filter(|&n| p.b.brule(n)).collect();
    // On n'a pas fini d'arriver.
    if foyers.scene != Some(p.b.scene) || foyers.brulees.as_ref() == Some(&brulees) { return; }
    for e in &restes { c.entity(e).despawn(); }
    let saison = saison::Saison::de(&p.b);
    for &n in &brulees { c.spawn((Restes, Mesh3d(mailles.add(interieurs::calciner(plan, n, saison).maille())), MeshMaterial3d(a.solide.clone()))); }
    let lampes: Vec<Lampe> = foyers.lampes.iter().filter(|(n, _)| n.is_none_or(|n| !brulees.contains(&n))).map(|l| l.1).collect();
    let carte = images.add(lueurs::cuire(plan, &lampes, |n| ciel::a_ciel_ouvert(&p.b, n)));
    for m in a.matieres() { if let Some(mut m) = matieres.get_mut(m) { m.lueurs = Some(carte.clone()); } }
    if let Some(mut e) = plates.get_mut(&a.ecran) { e.lueurs = Some(carte); }
    foyers.brulees = Some(brulees);
}

/// Dans une vue pour l'écran de départ, un seul pixel, d'une couleur qu'aucune image n'a : `frontispice.rs` y fera monter sa fumée.
fn marquer_la_souche(c: &mut Commands, v: Vec3) {
    let cale = |v: f32| ((v / PX).floor() + 0.5) * PX * METRE;
    c.spawn((Decor, RenderLayers::layer(1), Sprite::from_color(frontispice::MARQUE, Vec2::new(PX, PX / SOL) * METRE), Transform::from_xyz(cale(v.x), cale(v.y * HAUT - v.z * SOL) / SOL, 90.0)));
}

fn decouvrir(p: Res<Partie>, mut hauts: Query<(&Haut, &mut Visibility), Without<Bas>>, mut bas: Query<(&Bas, &mut Visibility), Without<Haut>>) {
    // D'une maison brûlée, il ne reste ni le toit ni la pièce : `Restes` les remplace.
    for (h, mut v) in &mut hauts { v.set_if_neq(if p.b.pieces.contains(&h.0) || p.b.brule(h.0) { Visibility::Hidden } else { Visibility::Inherited }); }
    for (b, mut v) in &mut bas { v.set_if_neq(if p.b.pieces.contains(&b.0) && !p.b.brule(b.0) { Visibility::Inherited } else { Visibility::Hidden }); }
}

/// L'heure en décimales, et ce qu'il fait noir : 0 en plein jour, 1 la nuit. Par gros temps, on allume les lampes à midi.
fn heure(p: &Partie) -> (f32, f32) {
    let (h, m) = p.b.heure();
    let h = h as f32 + m as f32 / 60.0;
    let bas = match p.b.ciel() { Ciel::Tempete => 0.50, Ciel::Brouillard => 0.36, Ciel::Pluie => 0.18, _ => 0.0 };
    (h, if h < 12.0 { (7.5 - h) / 2.5 } else { (h - 18.5) / 2.5 }.clamp(bas, 1.0))
}

/// Une journée : l'heure, puis ce que donnent le soleil (ou la lune), le ciel, et la terre qui renvoie la lumière.
const JOURNEE: [(f32, [f32; 3], [f32; 3], [f32; 3]); 16] = [
    (0.0, [0.16, 0.25, 0.50], [0.060, 0.085, 0.200], [0.034, 0.040, 0.085]),
    (4.7, [0.16, 0.25, 0.50], [0.060, 0.085, 0.200], [0.034, 0.040, 0.085]),
    (5.2, [0.0, 0.0, 0.0], [0.13, 0.18, 0.44], [0.115, 0.095, 0.165]),
    (5.5, [0.85, 0.40, 0.36], [0.20, 0.23, 0.48], [0.165, 0.130, 0.175]),
    (6.2, [2.40, 1.24, 0.62], [0.33, 0.33, 0.50], [0.25, 0.20, 0.17]),
    (7.6, [2.95, 1.84, 1.02], [0.37, 0.43, 0.64], [0.29, 0.25, 0.21]),
    (10.0, [2.40, 1.94, 1.36], [0.40, 0.50, 0.73], [0.30, 0.28, 0.23]),
    (13.0, [2.30, 2.02, 1.56], [0.42, 0.54, 0.77], [0.32, 0.31, 0.25]),
    (16.0, [2.50, 1.90, 1.18], [0.41, 0.49, 0.71], [0.33, 0.29, 0.23]),
    (18.2, [3.10, 1.92, 0.86], [0.40, 0.42, 0.60], [0.34, 0.28, 0.20]),
    (19.6, [3.05, 1.42, 0.50], [0.32, 0.34, 0.56], [0.30, 0.23, 0.20]),
    (20.0, [1.90, 0.74, 0.34], [0.19, 0.25, 0.57], [0.185, 0.160, 0.225]),
    (20.25, [0.0, 0.0, 0.0], [0.15, 0.20, 0.50], [0.130, 0.125, 0.215]),
    (20.5, [0.0, 0.0, 0.0], [0.12, 0.16, 0.42], [0.100, 0.095, 0.170]),
    (21.2, [0.16, 0.25, 0.50], [0.060, 0.085, 0.200], [0.034, 0.040, 0.085]),
    (24.0, [0.16, 0.25, 0.50], [0.060, 0.085, 0.200], [0.034, 0.040, 0.085]),
];
fn journee(h: f32) -> [Vec3; 3] {
    let k = JOURNEE.iter().position(|j| j.0 > h).unwrap_or(JOURNEE.len() - 1).max(1);
    let (a, b) = (JOURNEE[k - 1], JOURNEE[k]);
    let t = ((h - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    [(a.1, b.1), (a.2, b.2), (a.3, b.3)].map(|(a, b)| Vec3::from(a).lerp(Vec3::from(b), t))
}

/// Ce qui passe devant les gens, relevé une fois pour toutes sur ce qu'on a bâti. En chaque point du sol, tous les quarts de mètre : jusqu'où, vers le sud, va ce qui y cacherait une poitrine.
#[derive(Resource, Default)]
struct Masque(Vec<AtomicU32>);
impl Masque {
    const FIN: f32 = 4.0;
    const LARGE: i32 = COTE * Self::FIN as i32;
    /// Au 256e de mètre : en nombres entiers, plusieurs cœurs y écrivent à la fois sans que l'ordre compte.
    const GRAIN: f32 = 256.0;
    fn neuf() -> Self { Masque((0..Self::LARGE * Self::LARGE).map(|_| AtomicU32::new(0)).collect()) }
    /// Couche une forme sur le sol, comme la caméra la voit.
    fn coucher(&self, g: &Glaise, ou: Vec3) {
        let (coin, bord) = (ou + Vec3::new(COTE as f32 / 2.0, -1.0, COTE as f32 / 2.0), Vec2::splat(Self::LARGE as f32 - 1.0));
        for t in g.triangles().map(|t| t.map(|p| p + coin)).filter(|t| t.iter().any(|p| p.y > 0.0)) {
            let [a, b, c] = t.map(|p| Vec2::new(p.x, p.z - p.y * HAUT / SOL) * Self::FIN - 0.5);
            let aire = (b - a).perp_dot(c - a);
            if aire.abs() < 1e-4 { continue; }
            let (de, jusque) = (a.min(b).min(c).max(Vec2::ZERO).ceil().as_ivec2(), a.max(b).max(c).min(bord).floor().as_ivec2());
            for j in de.y..=jusque.y { for i in de.x..=jusque.x {
                let v = IVec2::new(i, j).as_vec2();
                let part = Vec3::new((c - b).perp_dot(v - b), (a - c).perp_dot(v - c), (b - a).perp_dot(v - a)) / aire;
                if part.min_element() >= 0.0 { self.0[(j * Self::LARGE + i) as usize].fetch_max((part.dot(Vec3::new(t[0].z, t[1].z, t[2].z)) * Self::GRAIN) as u32, Relaxed); }
            } }
        }
    }
    /// Quelqu'un debout là est-il caché ? On regarde à droite et à gauche, à la poitrine et à la tête : un tronc n'en cache que la moitié.
    fn cache(&self, x: f32, y: f32) -> bool {
        let couvert = |dx: f32, haut: f32| {
            let (i, j) = (((x + dx) * Self::FIN) as i32, ((y - haut * HAUT / SOL) * Self::FIN) as i32);
            (0..Self::LARGE).contains(&i) && self.0.get((j * Self::LARGE + i) as usize).is_some_and(|v| v.load(Relaxed) as f32 / Self::GRAIN > y + 0.05)
        };
        [(-0.2, 0.0), (0.2, 0.0), (-0.2, 0.45), (0.2, 0.45)].into_iter().filter(|&(dx, haut)| couvert(dx, haut)).count() > 2
    }
}

/// Le soleil, la lune, le temps qu'il fait : la couleur de l'heure.
fn eclairer(p: Res<Partie>, temps: Res<Time>, a: Res<Atelier>, mut matieres: ResMut<Assets<Matiere>>, mut plates: ResMut<Assets<Ecran>>, mut astre: Single<&mut Transform, With<Astre>>, gens: Query<(&Silhouette, &Transform), Without<Astre>>, mut entre: Local<f32>, mut jour_ouvert: Local<f32>,
    mut halo: Single<&mut Bloom>, rideau: Res<Rideau>, masque: Res<Masque>) {
    // Derrière le rideau, rien ne se fait peu à peu.
    let d_un_coup = rideau.ouvert() == 0.0;
    let (h, noir) = heure(&p);
    let ciel = p.b.ciel();
    let couvert = match ciel { Ciel::Clair => 0.0, Ciel::Neige => 0.62, Ciel::Pluie => 0.80, Ciel::Brouillard => 0.88, Ciel::Tempete => 0.94 };
    // Le soleil fait le tour par le sud, bas le matin et le soir ; la lune reste haute, à l'est. Ils se relaient quand il fait trop sombre pour qu'on le voie.
    let jour = ((h - 5.6) / 14.4).clamp(0.0, 1.0);
    let lune = !(5.2..20.5).contains(&h);
    let (angle, leve) = if lune { (0.75f32, 0.90f32) } else { (std::f32::consts::FRAC_PI_2 * (1.0 - 2.0 * jour) * 0.86, 0.20 + 0.70 * (jour * std::f32::consts::PI).sin()) };
    let vers = Vec3::new(angle.sin() * leve.cos(), leve.sin(), angle.cos() * leve.cos());
    // Par petits crans : les ombres avancent sans trembler.
    let vers = (vers * 90.0).round() / 90.0;
    **astre = Transform::from_translation(vers).looking_at(Vec3::ZERO, Vec3::Y);
    let [soleil, zenith, rebond] = journee(h);
    // Sur la neige, le soleil d'hiver est pâle : elle renvoie déjà bien assez de clarté.
    let soleil = if p.b.enneige() { soleil.lerp(Vec3::new(0.95, 1.0, 1.07) * soleil.dot(Vec3::new(0.3, 0.6, 0.1)), 0.86) * 0.86 } else { soleil } * (1.0 - couvert);
    // Sous les nuages, la clarté est froide et vient de partout. La neige la rend toute : il lui en faut moins, pour qu'elle garde ses creux.
    let gris = |v: Vec3, k: f32| v.lerp(Vec3::splat(v.dot(Vec3::new(0.3, 0.6, 0.1))) * Vec3::new(0.80, 1.02, 1.16), k);
    // Le jour, le brouillard est laiteux ; la nuit, il ne doit pas noyer les lampes.
    let laiteux = 1.0 - ((noir - 0.36) / 0.64).clamp(0.0, 1.0);
    let epais = match ciel { Ciel::Tempete => 0.82, Ciel::Brouillard => 0.64 + 0.18 * laiteux, Ciel::Neige => 1.12, _ => 1.0 };
    let part = couvert * (1.0 - noir) * if p.b.enneige() { 0.45 } else { 1.0 };
    // Un ciel de neige reste bleu : gris, il salirait tout.
    let voile = if p.b.enneige() { couvert * 0.45 } else { couvert * 0.8 };
    // La nuit, il ne grise plus rien : même sous la pluie, elle est bleue.
    let voile = voile * (1.0 - 0.8 * noir);
    let (zenith, rebond) = (gris(zenith, voile) * (1.0 + 0.75 * part) * epais, gris(rebond, voile * 0.9) * (1.0 + 0.6 * part) * epais);
    let suivi = gens.iter().find(|(s, _)| s.qui == p.b.au_centre()).map(|(_, t)| Vec4::new(t.translation.x, 0.0, -t.translation.y, 0.0) / METRE);
    // La pièce où il se tient, s'il est sous un toit levé.
    let demi = COTE as f32 / 2.0;
    let piece = suivi.and_then(|v| p.b.plan.dans(((v.x + demi).floor() as i32, (v.z + demi).floor() as i32))).filter(|&n| p.b.pieces.contains(&n) && !ciel::a_ciel_ouvert(&p.b, n)).map(|n| p.b.plan.batiments[n].zone)
        .map(|z| Vec4::new(z.x as f32 - demi + 0.25, z.y as f32 - demi + 0.25, (z.x + z.l) as f32 - demi - 0.25, (z.y + z.h) as f32 - demi - 0.20));
    // Derrière un toit ou un arbre, un jour s'ouvre devant lui ; il se referme dès qu'on le voit.
    let cache = suivi.is_some_and(|v| masque.cache(v.x + demi, v.z + demi)) as i32 as f32;
    *jour_ouvert = if d_un_coup { cache } else { *jour_ouvert + (cache - *jour_ouvert).clamp(-temps.delta_secs() * 4.0, temps.delta_secs() * 4.0) };
    let heros = match (piece, suivi) { (Some(z), _) => Vec4::new(z.x, z.z, z.w, -1.0), (None, Some(v)) => Vec4::new(v.x, *jour_ouvert * 1.9, v.z, HAUT / SOL), _ => Vec4::ZERO };
    let vent = match ciel { Ciel::Tempete => 3.2, Ciel::Pluie => 1.8, Ciel::Brouillard => 0.4, _ => 1.0 };
    let pluie = (ciel == Ciel::Pluie) as i32 as f32;
    let lunettes = piece.is_some() as i32 as f32;
    // En entrant, l'œil se fait à la pénombre : la pièce s'éclaire et le dehors s'éteint, en une demi-seconde.
    *entre = if d_un_coup { lunettes } else { *entre + (lunettes - *entre).clamp(-temps.delta_secs() * 2.5, temps.delta_secs() * 2.5) };
    let dedans = *entre;
    let pose = 1.0 + 1.1 * noir + dedans * (0.55 - 0.25 * noir);
    // Entre chien et loup, l'ombre perd ses couleurs avant que le ciel ne s'éteigne.
    let oeil = if h < 12.0 { (6.3 - h) / 0.8 } else { (h - 19.2) / 0.8 }.clamp(0.0, 1.0);
    let oeil = Vec4::new(pose, dedans, oeil * oeil * (3.0 - 2.0 * oeil), lune as i32 as f32);
    for m in a.matieres() {
        if let Some(mut m) = matieres.get_mut(m) { m.m = Reglage { ciel: Vec4::new(noir, p.b.enneige() as i32 as f32, vent, m.m.ciel.w), heros, soleil: soleil.extend(couvert), zenith: zenith.extend(pluie), rebond: rebond.extend(h), teinte: m.m.teinte, oeil }; }
    }
    // Dans le brouillard, chaque lampe a son halo.
    let trouble = if !ciel::sous_un_toit(&p.b) { match ciel { Ciel::Brouillard => 1.0, Ciel::Tempete => 0.7, Ciel::Pluie => 0.35, _ => 0.0 } } else { 0.0 };
    halo.intensity = 0.10 + 0.26 * trouble;
    halo.prefilter.threshold = 2.6 - 1.5 * trouble;
    if let Some(mut e) = plates.get_mut(&a.ecran) {
        let dehors = !ciel::sous_un_toit(&p.b) as i32 as f32;
        let r = &mut e.r;
        if let Some(h) = suivi { r.heros = h; }
        let voulu = Vec4::new(noir, dehors * match ciel { Ciel::Brouillard => 1.0, Ciel::Tempete => 0.85, Ciel::Neige => 0.12, _ => 0.0 }, dehors * pluie, dehors * match ciel { Ciel::Neige => 0.6, Ciel::Tempete => 1.0, _ => 0.0 });
        let k = (temps.delta_secs() * 1.5).min(1.0);
        if let Some(z) = piece { r.piece = z; }
        r.ciel = if d_un_coup { voulu } else { r.ciel.lerp(voulu, k) }.with_x(noir);
        // La brume du matin et du soir, plus épaisse par temps humide. Elle a la couleur du ciel, et le brouillard du jour est gris, pas blanc : on doit encore y lire les lampes.
        let aube = (1.0 - ((h - 6.6) / 1.9).abs()).max(0.4 - ((h - 20.6) / 1.8).abs()).max(0.0);
        // Quand le soleil ne touche plus le sol, il ne dore plus la brume non plus.
        let au_sol = if lune { 1.0 } else { ((19.7 - h).min(h - 5.8) / 0.4).clamp(0.0, 1.0) };
        let b = (zenith * 0.62 + soleil * 0.24 * au_sol).lerp(zenith * if p.b.enneige() { 1.10 } else { 0.72 + 0.28 * laiteux } + Vec3::splat(0.03), (r.ciel.y * 2.0).min(1.0));
        // Une seule teinte pour toute la brume, bleue sur la neige et la nuit, d'acier ailleurs : c'est elle que prend ce qui s'éloigne.
        let teinte = if p.b.enneige() || ciel == Ciel::Tempete { Vec3::new(0.78, 1.035, 1.43) } else { Vec3::new(0.86, 1.04, 1.18) }.lerp(Vec3::new(0.61, 0.96, 2.30), ((noir - 0.36) / 0.5).clamp(0.0, 1.0));
        let b = b.lerp(teinte * b.dot(Vec3::new(0.3, 0.6, 0.1)), if p.b.enneige() { 1.0 } else { (r.ciel.y * 2.0).min(1.0) });
        r.brume = b.extend(dehors * (0.20 * aube + 0.10 * noir) * (1.0 - 0.85 * pluie));
        r.soleil = vers.extend((1.0 - couvert) * dehors);
        // Bleu dans les ombres et or dans les clartés ; tout s'éteint un peu quand le ciel est bas.
        r.ombres = (Vec3::new(0.004, 0.006, 0.020) * (1.0 - 0.6 * noir)).extend(0.0);
        // À l'heure dorée, les couleurs sont plus pleines qu'à midi, et le soleil passe par rais.
        let doree = (1.0 - ((h - 6.8) / 1.6).abs()).max(1.0 - ((h - 18.8) / 1.7).abs()).max(0.0) * (1.0 - couvert);
        r.clartes = Vec3::new(1.04, 1.0, 0.95).extend(1.10 + 0.22 * doree + 0.10 * noir - 0.18 * couvert);
        r.rais = soleil.extend(0.050 * doree * dehors * au_sol);
        r.etat = Vec4::new(if !p.b.temoin && (p.b.a_terre(p.b.moi) || !p.b.w.vivant(p.b.moi)) { 1.0 } else { 0.0 }, dedans, pose, 1.0 - rideau.ouvert());
    }
}

fn cycle(n: usize, k: i32) -> f32 { glaise::sort(n as i32, k, 99) }

/// Les cheminées fument, les toits brûlent, les feux crachent des braises. Chaque étincelle ne dépend que de l'heure et de son numéro.
fn fumer(p: Res<Partie>, temps: Res<Time>, torches: Res<Torches>, mut bouffees: Query<(&Bouffee, &mut Transform, &mut Visibility), (Without<Luciole>, Without<Panache>)>, mut panaches: Query<(&Panache, &mut Transform, &mut Visibility), Without<Luciole>>,
    mut lucioles: Query<(&Luciole, &mut Transform, &mut Visibility)>, cam: Single<&Transform, (With<Vue>, Without<Bouffee>, Without<Luciole>, Without<Panache>)>) {
    let t = cadence(temps.elapsed_secs(), 12.0);
    let (h, noir) = heure(&p);
    let vent = if p.b.ciel() == Ciel::Tempete { 3.0 } else { 0.7 };
    let brasiers: Vec<_> = p.b.brasiers.iter().filter_map(|f| p.b.plan.batiments.get(f.toit).map(|b| (b, (f.force as f32 / 1000.0).clamp(0.15, 1.0), p.b.brule(f.toit)))).collect();
    // Un point du toit en feu, de l'égout au faîte ; une fois qu'il est tombé, du plancher.
    let la = |(b, _, nu): (&chronique::bulle::plan::Batiment, f32, bool), u: f32, haut: f32| {
        let (z, (mur, monte)) = (b.zone, batiments::dimensions(b));
        let x = z.x as f32 + z.l as f32 * (0.5 + u);
        if nu { decor::lieu(x, z.y as f32 + z.h as f32 * (0.2 + 0.7 * haut)) } else { decor::lieu(x, z.y as f32 + z.h as f32 * (1.0 - 0.5 * haut) + 0.15) + Vec3::Y * (mur + monte * haut - 0.25) }
    };
    for (f, mut tr, mut v) in &mut panaches {
        let vu = match *f {
            // On cuisine à ses heures ; l'hiver et la nuit, personne ne laisse mourir son feu.
            Panache::Souche(n) => !p.b.pieces.contains(&n) && !p.b.brule(n) && (!(n * 7 + h as usize / 3).is_multiple_of(3) || noir > 0.3 || p.b.enneige()),
            Panache::Noir(n) if n < 4 * brasiers.len() => {
                let b = brasiers[n % brasiers.len()];
                let r = cycle(n, 4);
                *tr = Transform::from_translation(la(b, (n / brasiers.len()) as f32 * 0.24 - 0.36, 0.55 + 0.3 * r)).with_scale(Vec3::splat(0.8 + (0.7 + 0.5 * r) * b.1));
                true
            }
            Panache::Noir(_) => false,
        };
        v.set_if_neq(if vu { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (b, mut tr, mut v) in &mut bouffees {
        let (r, g, rang, flamme) = (cycle(b.0, 1), cycle(b.0, 2), b.0 / 2, b.0 % 2 == 0);
        // Où ça naît, de quelle taille.
        let ou = if !brasiers.is_empty() {
            let ici = brasiers[rang % brasiers.len()];
            let vie = t * if flamme { 0.75 + 0.5 * r } else { 0.35 + 0.3 * r } + g * 7.0;
            let (fois, vie) = (vie.floor() as i32, vie.fract());
            let base = la(ici, (glaise::sort(b.0 as i32, fois, 41) - 0.5) * (0.35 + 0.55 * ici.1), glaise::sort(b.0 as i32, fois, 42));
            Some(if flamme { (base, (0.75 + 1.0 * ici.1) * (0.55 + 0.6 * r) * (vie * std::f32::consts::PI).sin().sqrt()) }
                else { (base + Vec3::new(vent * vie * 3.0 + (vie * 11.0 + r * 6.0).sin() * 0.4, 0.8 + vie * (4.0 + 4.0 * r), 0.0), 0.17 * (1.0 - vie * vie)) })
        } else if !flamme && noir > 0.15 && !torches.0.is_empty() && rang < torches.0.len() * 5 {
            let vie = (t * (0.5 + 0.4 * r) + g * 5.0).fract();
            Some((torches.0[rang % torches.0.len()] + Vec3::new((r - 0.5) * 0.3 + vent * vie * 0.5 + (vie * 9.0 + g * 6.0).sin() * 0.12, 0.3 + vie * 1.7, 0.1), 0.12 * (1.0 - vie)))
        } else { None };
        match ou {
            Some((ou, taille)) if taille > 0.05 => { *tr = Transform::from_translation(ou).with_scale(Vec3::splat(taille)); v.set_if_neq(Visibility::Inherited); }
            _ => { v.set_if_neq(Visibility::Hidden); }
        }
    }
    let douce = noir > 0.35 && p.b.ciel() == Ciel::Clair && !p.b.enneige() && !ciel::sous_un_toit(&p.b);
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

fn cercler(pose: Res<Pose>, anneau: Single<(&Transform, &Visibility), (With<Anneau>, Without<Cercle>)>, mut cercle: Single<(&mut Transform, &mut Visibility), With<Cercle>>) {
    cercle.0.translation = Vec3::new(anneau.0.translation.x, 0.0, -anneau.0.translation.y) / METRE;
    cercle.1.set_if_neq(if pose.fond { Visibility::Hidden } else { *anneau.1 });
}

/// Où regarder : dans une pièce, la pièce entière et non sa porte ; au comptoir, plus bas, pour que la scène tienne au-dessus du panneau.
fn regarder(p: Res<Partie>, mut relief: ResMut<Relief>, ecrans: Res<ecrans::Ecran>, panneau: Query<(&ComputedNode, &UiGlobalTransform), With<ecrans::Cadre>>, vue: Single<(&Transform, &Projection), With<Vue>>, fenetre: Single<&Window, With<PrimaryWindow>>) {
    let Projection::Orthographic(o) = vue.1 else { return };
    let mut cale = Vec2::ZERO;
    if let Some(b) = p.b.corps_de(p.b.au_centre()).and_then(|k| k.dedans).filter(|n| p.b.pieces.contains(n)).map(|n| &p.b.plan.batiments[n]) {
        let z = b.zone;
        cale = ecran(z.x * CASE + z.l * CASE / 2, z.y * CASE + z.h * CASE / 2) - ecran(b.porte.0 * CASE, b.porte.1 * CASE) + Vec2::Y * batiments::dimensions(b).0 * 0.5 * HAUT / SOL * METRE;
    }
    if ecrans.demande() && let Some((n, g)) = panneau.iter().next().filter(|x| x.0.size().y > 0.0) {
        let cache = (fenetre.physical_height() as f32 - (g.translation.y - n.size().y / 2.0)).max(0.0) / fenetre.scale_factor();
        cale.y -= cache / 2.0 * o.scale * vue.0.scale.y;
    }
    let crans = Some(crans(&fenetre));
    if relief.cale != cale || relief.crans != crans { (relief.cale, relief.crans) = (cale, crans); }
}

/// Cale la vue sur la grille des gros pixels, et rend le reste à l'agrandissement : rien ne tremble, et tout glisse. À l'arrêt, il n'y a plus de reste : le pays et les panneaux sont sur la même grille.
fn cadrer(mut avant_elle: Local<Vec3>, mut grille: ResMut<controle::Grille>, temps: Res<Time>, a: Res<Atelier>, fenetre: Single<&Window, With<PrimaryWindow>>, plate: Single<(&Transform, &Projection), (With<Vue>, Without<Volume>, Without<Cadre>)>, volume: Single<(&mut Transform, &mut Projection), (With<Volume>, Without<Vue>, Without<Cadre>)>,
    mut cadre: Single<(&mut Transform, &mut Sprite), (With<Cadre>, Without<Volume>, Without<Vue>)>, mut images: ResMut<Assets<Image>>, mut plates: ResMut<Assets<Ecran>>) {
    let ((ici, vue), (mut vt, mut vp)) = (plate.into_inner(), volume.into_inner());
    let Projection::Orthographic(o) = vue else { return };
    // Pendant qu'on zoome, le tableau est à la taille du cran le plus lointain des deux.
    let gros = crans(&fenetre).grain(o.scale);
    let pair = |n: u32| ((n as f32 / gros).ceil() as u32 + 3) & !1;
    let taille = UVec2::new(pair(fenetre.physical_width()), pair(fenetre.physical_height()));
    for i in [&a.tableau, &a.tirage] { if images.get(i).is_some_and(|i| i.size() != taille) && let Some(mut i) = images.get_mut(i) { i.resize(Extent3d { width: taille.x, height: taille.y, depth_or_array_layers: 1 }); } }
    let c = ici.translation;
    let vise = Vec2::new(c.x / METRE, c.y / METRE * SOL);
    // En gros pixels par seconde : on marche à plus de quinze.
    let arret = std::mem::replace(&mut *avant_elle, c).distance(c) / METRE / PX < 3.0 * temps.delta_secs();
    grille.0 = arret.then_some(gros);
    let cale = if arret { Vec2::new(pres(vise.x, PX), pres(vise.y, PX)) } else { Vec2::new(avant(vise.x, PX), avant(vise.y, PX)) };
    let cible = Vec3::new(cale.x, 0.0, -cale.y / SOL);
    *vt = Transform::from_translation(cible + Vec3::new(0.0, SOL, HAUT) * RECUL).looking_at(cible, Vec3::Y);
    let etendue = taille.as_vec2() * PX;
    if let Projection::Orthographic(o) = &mut *vp { o.scaling_mode = ScalingMode::Fixed { width: etendue.x, height: etendue.y }; }
    // Le milieu de la fenêtre ne tombe pas toujours entre deux gros pixels : on part de son coin, comme les panneaux.
    let milieu = fenetre.physical_size().as_vec2() / 2.0;
    let coin = Vec2::new(pres(milieu.x, gros) - milieu.x, milieu.y - pres(milieu.y, gros)) * PX / gros;
    let reste = (if arret { Vec2::ZERO } else { cale - vise } + coin) * METRE;
    *cadre.0 = Transform::from_xyz(c.x + reste.x, c.y + reste.y / SOL, -50.0);
    cadre.1.custom_size = Some(Vec2::new(etendue.x * METRE, etendue.y * METRE / SOL));
    if let Some(mut e) = plates.get_mut(&a.ecran) { e.r.taille = Vec4::new(taille.x as f32, taille.y as f32, PX, temps.elapsed_secs()); e.r.vue = Vec4::new(cale.x, cale.y, HAUT, SOL); e.tableau = a.tableau.clone(); }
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
        assert_eq!(dites, palette::PALETTE, "la palette de CHARTE_GRAPHIQUE.md n'est pas celle du code");
        let virgule = |x: f32| x.to_string().replace('.', ",");
        for (quoi, dit) in [("SOL", format!("{} m vers le fond", virgule(SOL))), ("HAUT", format!("{} m vers le haut", virgule(HAUT))), ("LIGNES", format!("environ {} lignes", mesure::LIGNES)), ("EAU", format!("{} m sous le sol", virgule(-decor::EAU)))] {
            assert!(charte.contains(&dit), "{quoi} : la charte devrait dire « {dit} »");
        }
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
            let (mur, monte) = batiments::dimensions(t);
            let pied = ecran(t.zone.x * CASE + t.zone.l * CASE / 2, t.zone.y * CASE + t.zone.h * CASE / 2);
            let vu = batiments::viser(&b, pied + Vec2::Y * (mur + monte - 0.3) * HAUT / SOL * METRE).expect("un toit qu'on ne peut pas viser");
            let (x, y) = terrain(vu);
            let m = batiments::bati(&b.plan, (x.div_euclid(CASE), y.div_euclid(CASE))).expect("on vise à côté");
            assert!(m == n || b.plan.batiments[m].zone.y > t.zone.y, "le toit {n} désigne {m}, qui est derrière lui");
            nets += (m == n) as usize;
        }
        assert!(nets * 2 > toits.len(), "{nets} toits visés juste sur {}", toits.len());
        assert!(batiments::viser(&b, ecran(CENTRE.0 * CASE, CENTRE.1 * CASE)).is_none(), "la place n'est pas un toit");
    }

    /// Derrière un toit ou un sapin, on est caché ; devant, ou à côté, on se voit.
    #[test]
    fn on_sait_qui_est_cache() {
        let b = Bulle::new(Depart::monde(1, 1), 0);
        let coucher = |g: &Glaise| { let m = Masque::neuf(); m.coucher(g, Vec3::ZERO); m };
        for (n, t) in b.plan.batiments.iter().enumerate().filter(|(_, t)| t.piece.is_some() && t.usage != Usage::Ruine) {
            let (m, z) = (coucher(&batiments::batir(&b.plan, n, [1.0; 4], b.terrain(), saison::Saison::de(&b), false).haut), t.zone);
            let (milieu, nord, sud) = (z.x as f32 + z.l as f32 / 2.0, z.y as f32, (z.y + z.h) as f32);
            assert!(m.cache(milieu, nord - 0.5), "derrière le toit {n} ({:?}), on se verrait", t.usage);
            assert!(!m.cache(milieu, sud + 0.8), "devant le toit {n} ({:?}), on serait caché", t.usage);
            assert!(!m.cache((z.x + z.l) as f32 + 2.0, nord), "à côté du toit {n} ({:?}), on serait caché", t.usage);
        }
        let mut g = Glaise::default();
        flore::sapin(&mut g, decor::lieu(60.0, 60.0), 1.0, 1);
        let m = coucher(&g);
        assert!(m.cache(60.0, 59.0) && !m.cache(60.0, 61.6) && !m.cache(63.0, 59.0));
    }

    /// De biais, la tête compte autant que les pieds ; vu d'aplomb, il n'y a que les pieds.
    #[test]
    fn on_vise_une_tete() {
        let (pixel, simple) = (Relief { biais: HAUT / SOL, toit: batiments::viser, ..default() }, Relief::default());
        let (pieds, tete) = (Vec2::new(40.0, -70.0), Vec2::new(40.0, -70.0 + 1.9 * HAUT / SOL * METRE));
        assert!(pixel.ecart(pieds, 2.0, pieds) < 0.01 && pixel.ecart(pieds, 2.0, tete) < 0.01);
        assert!(simple.ecart(pieds, 2.0, tete) > 0.9 * METRE);
    }
}

