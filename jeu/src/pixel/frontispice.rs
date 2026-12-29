//! Le frontispice : ce que montre l'écran de départ. Un titre enluminé, un rinceau dans la marge et, derrière, des vues du pays prises dans le jeu, où ce qui bougeait bouge encore : les fumées, les lampes, l'eau, la neige, les lucioles.
//! Ce ne sont que des images posées sur la grille des gros pixels : l'accueil reste léger, même là où le rendu pixel ne le serait pas.

pub use super::{corps::Mise, gens::mise};
use super::{corps::{self, Pose}, glaise::sort, gros, interface::{cadre, image, lettre, portee, tirer, u, CASES, CREME, CURSEUR, FILET, OMBRE, OR, PALE, PIXEL}, palette::PALETTE, police, rideau::{Rideau, NUIT}, volee};
use crate::accueil::{Ligne, Rang, Tenture};
use bevy::{asset::RenderAssetUsages, image::{CompressedImageFormats, ImageSampler, ImageType}, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}, sprite::Anchor, ui::UiScale, window::{CursorIcon, CustomCursor, CustomCursorImage, PrimaryWindow}};

/// La taille d'une vue, en gros pixels : de quoi couvrir une grande fenêtre, et glisser un peu.
pub const VUE: (u32, u32) = (960, 600);
/// Ce qui marque le haut d'une cheminée, sur une vue : l'image y fera monter sa fumée.
pub const MARQUE: Color = Color::srgb(1.0, 0.0, 1.0);

#[derive(Clone, Copy, PartialEq)]
enum Air { Soir, Nuit, Neige, Aube, Jour }
/// Une vue : le temps qu'il y fait, son image, ce qu'on en dit au coin de l'écran, et d'où à où le regard y glisse, de zéro à un.
struct Vue(Air, &'static [u8], &'static str, [Vec2; 2]);
const VUES: [Vue; 5] = [
    Vue(Air::Soir, include_bytes!("../../assets/accueil/soir.png"), "Vieux-Moulin, un soir de moisson", [Vec2::new(0.05, 0.25), Vec2::new(0.55, 0.75)]),
    Vue(Air::Nuit, include_bytes!("../../assets/accueil/nuit.png"), "Mirecendre, la nuit de la Saint-Jean", [Vec2::new(0.7, 0.15), Vec2::new(0.25, 0.45)]),
    Vue(Air::Neige, include_bytes!("../../assets/accueil/neige.png"), "Noirmont, au cœur de janvier", [Vec2::new(0.2, 0.05), Vec2::new(0.6, 0.6)]),
    Vue(Air::Aube, include_bytes!("../../assets/accueil/aube.png"), "Grandlande, un matin de mai", [Vec2::new(0.7, 0.2), Vec2::new(0.2, 0.6)]),
    Vue(Air::Jour, include_bytes!("../../assets/accueil/jour.png"), "Hautecombe, un jour de marché", [Vec2::new(0.15, 1.0), Vec2::new(0.65, 0.55)]),
];
/// Combien de secondes on regarde une vue, et combien prend la nuit qui passe entre deux.
const DUREE: f32 = 18.0;
const PASSAGE: f32 = 0.9;

/// La vue qu'on a sous les yeux : laquelle, depuis quand, et ce qu'on en voit.
#[derive(Component)]
pub struct Paysage { n: usize, depuis: Option<f32>, vu: Rect, eaux: Vec<Vec2>, pres: Vec<Vec2> }
/// Ce qui vit devant une vue. Tout ne dépend que de l'heure et de son numéro, comme les petites vies du jeu.
#[derive(Component, Clone, Copy)]
pub enum Vif { Fumee(usize), Lampe(usize), Reflet(usize), Brin(usize), Oiseau(usize), Ombre(usize) }
/// La nuit qui passe d'une vue à l'autre.
#[derive(Component)]
pub struct Penombre;
/// Le nom de la vue, au coin de l'écran.
#[derive(Component)]
pub struct Legende;
/// Là où l'accueil écrit ses lignes.
#[derive(Component)]
pub struct Colonne;

/// Ce qu'on dessine une fois pour toutes.
#[derive(Resource)]
pub struct Planches { police: Handle<Font>, grande: Handle<Font>, case: Handle<Image>, filet: Handle<Image>, fumee: (Handle<Image>, Handle<TextureAtlasLayout>), brumes: [Handle<Image>; 3], oiseau: [Handle<Image>; 3],
    /// Combien de pixels de la fenêtre fait un gros pixel, en ce moment.
    pub grain: f32 }

fn peindre((l, h): (u32, u32), point: impl Fn(u32, u32) -> [u8; 4]) -> Image {
    let octets = (0..l * h).flat_map(|k| point(k % l, k / l)).collect();
    let mut i = Image::new(Extent3d { width: l, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, octets, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    i.sampler = ImageSampler::nearest();
    i
}
/// Du bruit, qui revient sur lui-même tous les `p` pas de haut en bas.
fn bruit(x: f32, y: f32, p: i32, n: i32) -> f32 {
    let lisse = |v: f32| { let f = v - v.floor(); f * f * (3.0 - 2.0 * f) };
    let coin = |a: i32, b: i32| sort(x.floor() as i32 + a, (y.floor() as i32 + b).rem_euclid(p), n);
    let (a, b) = (lisse(x), lisse(y));
    (coin(0, 0) * (1.0 - a) + coin(1, 0) * a) * (1.0 - b) + (coin(0, 1) * (1.0 - a) + coin(1, 1) * a) * b
}

/// Un panache, image par image. Le dessin est celui de `matiere.wesl`, mais son bruit se referme : la dernière image mène à la première.
const PAN: (u32, u32) = (102, 77);
const TOURS: (u32, u32) = (6, 6);
fn panaches() -> Image {
    peindre((PAN.0 * TOURS.0, PAN.1 * TOURS.1), |i, j| {
        let quand = (i / PAN.0 + j / PAN.1 * TOURS.0) as f32 / (TOURS.0 * TOURS.1) as f32;
        let (u, v) = (((i % PAN.0) as f32 + 0.5) / PAN.0 as f32, 1.0 - ((j % PAN.1) as f32 + 0.5) / PAN.1 as f32);
        let p = Vec2::new(u * 6.4 - 0.9, v * 6.0);
        let axe = 0.20 * p.y + 0.050 * p.y * p.y + 0.34 * p.y.powf(0.8) * (bruit(p.y * 0.8 - quand * 4.0, 0.5, 4, 1) - 0.5);
        let x = (p.x - axe) / (0.14 + 0.25 * p.y.powf(0.88));
        let y = p.y * 1.25 - quand * 6.0;
        let n = bruit(x * 0.9, y, 6, 2) * 0.62 + bruit(x * 2.0 + 11.0, y * 2.0, 12, 3) * 0.38;
        let k = 1.0 - x.abs() + (n - 0.5) * (0.5 + 1.9 * v) - 0.50 * v - 1.6 * ((p.x - 4.0) / 1.4).clamp(0.0, 1.0) - 1.2 * ((v - 0.8) / 0.2).clamp(0.0, 1.0);
        if k < 0.10 { return [0; 4]; }
        let ton = 0.34 * -x + (n - 0.5) * 1.1 + 0.22 * k;
        let clair = if ton > 0.34 { 255 } else if ton > 0.0 { 214 } else { 176 };
        [clair, clair, clair, ((0.86 - 0.62 * v) * if k > 0.30 { 255.0 } else { 140.0 }) as u8]
    })
}
/// Une nappe de brume, en longs traits.
fn nappe(n: i32) -> Image {
    peindre((260, 34), |x, y| {
        let (u, v) = (x as f32 / 130.0 - 1.0, y as f32 / 17.0 - 1.0);
        let k = bruit(x as f32 / 46.0, y as f32 / 4.5, 99, n) * 0.7 + bruit(x as f32 / 15.0, y as f32 / 1.9, 99, n + 9) * 0.3 - 0.62 * (u * u + v * v);
        [0xcf, 0xd8, 0xd6, if k > 0.42 { 74 } else if k > 0.22 { 40 } else { 0 }]
    })
}
/// L'ombre sous le titre : une nuit dont le bord s'effiloche.
const VOILE: (u32, u32) = (390, 600);
fn voile() -> Image {
    peindre(VOILE, |x, y| {
        let bord = 46.0 * bruit(0.0, y as f32 / 9.0, 999, 5) + 20.0 * bruit(0.0, y as f32 / 2.2, 999, 6);
        let k = 1.0 - ((x as f32 + bord - 262.0) / 128.0).clamp(0.0, 1.0);
        [0x0b, 0x0a, 0x1c, ((k * 7.0).ceil() / 7.0 * 226.0) as u8]
    })
}
/// Les lampes d'une vue, en quatre voiles : chacun baisse d'un ton les vitres et les flammes qui vacillent ensemble.
fn lampes(octets: &[u8]) -> Vec<Image> {
    // Les tons du feu, dans la palette : d'une braise à une flamme.
    const FEU: std::ops::Range<usize> = 45..51;
    let ton = |k: usize| FEU.rev().find(|&t| PALETTE[t] == u32::from_be_bytes([0, octets[k * 4], octets[k * 4 + 1], octets[k * 4 + 2]]));
    let (l, h, cote) = (VUE.0 as usize, VUE.1 as usize, 10);
    let mut clos = vec![0usize; l / cote * h / cote];
    for k in 0..l * h { if ton(k).is_some() { clos[k / l / cote * (l / cote) + k % l / cote] = usize::MAX; } }
    // Ce qui se touche vient de la même lampe.
    let mut n = 0;
    for debut in 0..clos.len() { if clos[debut] == usize::MAX {
        n += 1;
        let mut pile = vec![debut];
        while let Some(k) = pile.pop() {
            clos[k] = n;
            let (x, y) = (k % (l / cote), k / (l / cote));
            pile.extend([(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)].into_iter().filter(|v| v.0 < l / cote && v.1 < h / cote).map(|v| v.1 * (l / cote) + v.0).filter(|&v| clos[v] == usize::MAX));
        }
    } }
    (0..4).map(|g| peindre(VUE, |x, y| {
        let k = (y * VUE.0 + x) as usize;
        if clos[y as usize / cote * (l / cote) + x as usize / cote] % 4 != g { return [0; 4]; }
        ton(k).map_or([0; 4], |t| { let [_, r, v, b] = PALETTE[t - 1].to_be_bytes(); [r, v, b, 255] })
    })).collect()
}
/// Le haut des cheminées, marqué quand on a pris la vue ; chaque marque reprend la teinte d'à côté.
fn souches(octets: &mut [u8]) -> Vec<Vec2> {
    let marques: Vec<usize> = (1..octets.len() / 4).filter(|k| octets[k * 4..k * 4 + 3] == [255, 0, 255]).collect();
    for k in &marques { octets.copy_within(k * 4 - 4..k * 4, k * 4); }
    marques.into_iter().map(|k| Vec2::new((k as u32 % VUE.0) as f32, (k as u32 / VUE.0) as f32)).collect()
}

/// Dresse l'écran : la caméra, le paysage encore vide, le voile, le titre et sa marge, puis la colonne où s'écriront les lignes.
pub fn dresser(mut c: Commands, premiere: Res<crate::accueil::Accueil>, mut polices: ResMut<Assets<Font>>, mut images: ResMut<Assets<Image>>, mut plans: ResMut<Assets<TextureAtlasLayout>>, fenetre: Single<(Entity, &Window), With<PrimaryWindow>>) {
    let grain = gros(fenetre.1);
    let curseur = images.add(tirer(CURSEUR, grain as usize));
    c.entity(fenetre.0).insert(CursorIcon::Custom(CustomCursor::Image(CustomCursorImage { handle: curseur, ..default() })));
    c.spawn((Tenture, Camera2d, Camera { clear_color: ClearColorConfig::Custom(NUIT), ..default() }));
    c.spawn((Tenture, Paysage { n: premiere.vue() % VUES.len(), depuis: None, vu: Rect::default(), eaux: vec![], pres: vec![] }, Transform::default(), Visibility::Inherited));
    c.spawn((Tenture, Penombre, Sprite::from_color(NUIT, Vec2::ONE), Transform::from_xyz(0.0, 0.0, 10.0)));
    let marge: Vec<&str> = RINCEAU.iter().copied().cycle().take(VOILE.1 as usize).collect();
    let [police, grande] = [false, true].map(|g| polices.add(Font::from_bytes(police::ttf(g))));
    let p = Planches { police, grande, case: images.add(tirer(CASES[2], 1)), filet: images.add(tirer(FILET, 1)), fumee: (images.add(panaches()), plans.add(TextureAtlasLayout::from_grid(PAN.into(), TOURS.0, TOURS.1, None, None))),
        brumes: [1, 2, 3].map(|n| images.add(nappe(n))), oiseau: volee::VOLS[1].map(|o| images.add(tirer(&o.iter().map(|l| l.replace('n', "K").replace('g', "a")).collect::<Vec<_>>(), 1))), grain };
    let pose = |(i, n): (ImageNode, Node), x: i32, y: i32| (i, Node { position_type: PositionType::Absolute, left: u(x), top: u(y), ..n });
    let (v, t, r) = (images.add(voile()), images.add(tirer(TITRE, 1)), images.add(tirer(&marge, 1)));
    c.spawn((Tenture, Node { position_type: PositionType::Absolute, width: u(VOILE.0 as i32), height: percent(100), overflow: Overflow::clip(), ..default() })).with_children(|c| {
        c.spawn(pose(image(&v, VOILE.0 as i32, VOILE.1 as i32), 0, 0));
        c.spawn(pose(image(&r, RINCEAU[0].len() as i32, VOILE.1 as i32), 44, 84));
        c.spawn(pose(image(&t, TITRE[0].len() as i32, TITRE.len() as i32), 26, 26));
        c.spawn((Colonne, Node { position_type: PositionType::Absolute, left: u(78), top: u(90), bottom: u(12), width: u(250), flex_direction: FlexDirection::Column, ..default() }));
    });
    c.spawn((Tenture, cadre(&images.add(tirer(OMBRE, 1)), [2; 4], grain), Node { position_type: PositionType::Absolute, right: u(12), bottom: u(10), padding: UiRect::axes(u(5), u(1)), ..default() }, children![(Legende, Text::default(), lettre(&p.police, 1.0), TextColor(CREME), portee())]));
    c.insert_resource(p);
}

/// Pose une vue, et tout ce qui y vivra.
fn tendre(c: &mut Commands, ou: Entity, la: &mut Paysage, images: &mut Assets<Image>, p: &Planches) {
    let Vue(air, fichier, ..) = VUES[la.n];
    c.entity(ou).despawn_related::<Children>();
    let mut vue = match Image::from_buffer(fichier, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::nearest(), RenderAssetUsages::default()) { Ok(i) => i, Err(e) => { eprintln!("Pas d'image de fond : {e}"); return; } };
    let Some(octets) = vue.data.as_mut() else { return };
    let toits = souches(octets);
    let teinte = |v: Vec2| { let k = (v.y as usize * VUE.0 as usize + v.x as usize) * 4; [octets[k] as i32, octets[k + 1] as i32, octets[k + 2] as i32] };
    let semer = |n: i32, garde: &dyn Fn([i32; 3]) -> bool| -> Vec<Vec2> { (0..n).map(|k| (Vec2::new(sort(k, 1, 71), sort(k, 2, 71)) * Vec2::new(VUE.0 as f32, VUE.1 as f32)).floor()).filter(|&v| garde(teinte(v))).collect() };
    // L'eau du jour est la seule chose sarcelle ; la nuit, l'herbe est la seule qui ne tire pas vers le bleu.
    la.eaux = if matches!(air, Air::Soir | Air::Jour) { semer(4000, &|[r, v, b]| b > v && v > 2 * r && b < 0x88) } else { vec![] };
    la.pres = if air == Air::Nuit { semer(260, &|[r, v, b]| v + 12 > b && v > r && r < 0x50) } else { vec![] };
    let voiles = if matches!(air, Air::Nuit | Air::Neige) { lampes(octets) } else { vec![] };
    let brins = match air { Air::Soir => 44, Air::Nuit => la.pres.len(), Air::Neige => 340, Air::Aube => 9, Air::Jour => 26 };
    let oiseaux = if matches!(air, Air::Nuit | Air::Neige) { 0 } else { 6 };
    let uni = || Sprite::from_color(Color::WHITE, Vec2::ONE);
    c.entity(ou).with_children(|c| {
        c.spawn((Sprite::from_image(images.add(vue)), Anchor::TOP_LEFT));
        for (n, i) in voiles.into_iter().enumerate() { c.spawn((Vif::Lampe(n), Sprite::from_image(images.add(i)), Anchor::TOP_LEFT, Transform::from_xyz(0.0, 0.0, 0.1))); }
        for n in 0..if la.eaux.is_empty() { 0 } else { 40 } { c.spawn((Vif::Reflet(n), uni(), Anchor::TOP_LEFT)); }
        for (n, v) in toits.into_iter().enumerate() {
            let gris = match air { Air::Soir => [0.84, 0.78, 0.72], Air::Nuit => [0.36, 0.43, 0.62], Air::Neige => [0.62, 0.70, 0.84], Air::Aube => [0.72, 0.70, 0.72], Air::Jour => [0.84, 0.82, 0.82] };
            c.spawn((Vif::Fumee(n), Sprite { image: p.fumee.0.clone(), texture_atlas: Some(TextureAtlas { layout: p.fumee.1.clone(), index: 0 }), color: Color::srgb_from_array(gris), ..default() }, Anchor::TOP_LEFT, Transform::from_xyz(v.x - 14.0, PAN.1 as f32 - v.y, 0.4)));
        }
        for n in 0..brins { c.spawn((Vif::Brin(n), if air == Air::Aube { Sprite::from_image(p.brumes[n % 3].clone()) } else { uni() }, Anchor::TOP_LEFT)); }
        for n in 0..oiseaux { for (qui, k) in [(Vif::Ombre(n), Color::srgba(0.02, 0.02, 0.08, 0.30)), (Vif::Oiseau(n), Color::WHITE)] { c.spawn((qui, Sprite { color: k, ..Sprite::from_image(p.oiseau[0].clone()) }, Anchor::TOP_LEFT)); } }
    });
}

/// Le paysage couvre la fenêtre par agrandissements entiers, et glisse au pixel près. Une vue chasse l'autre, le temps d'une nuit.
pub fn defiler(mut c: Commands, temps: Res<Time>, mut p: ResMut<Planches>, mut images: ResMut<Assets<Image>>, mut echelle: ResMut<UiScale>, fenetre: Single<&Window, With<PrimaryWindow>>, paysage: Single<(Entity, &mut Paysage, &mut Transform), Without<Penombre>>,
    mut penombre: Single<&mut Sprite, With<Penombre>>, rideau: Res<Rideau>, mut legende: Single<&mut Text, With<Legende>>) {
    let (t, (ou, mut la, mut tr)) = (temps.elapsed_secs(), paysage.into_inner());
    let age = la.depuis.map(|d| t - d);
    if age.is_none_or(|a| a > DUREE) {
        if age.is_some() { la.n = (la.n + 1) % VUES.len(); }
        la.depuis = Some(t);
        tendre(&mut c, ou, &mut la, &mut images, &p);
        legende.0 = VUES[la.n].2.into();
    }
    // La première attend que le rideau se lève.
    if rideau.ouvert() == 0.0 { la.depuis = Some(t); }
    let age = t - la.depuis.unwrap_or(t);
    let (f, dpi) = (fenetre.physical_size().as_vec2(), fenetre.scale_factor());
    p.grain = gros(&fenetre);
    let juste = p.grain / (PIXEL * dpi);
    if echelle.0 != juste { echelle.0 = juste; }
    let vue = Vec2::new(VUE.0 as f32, VUE.1 as f32);
    let k = (f / vue).max_element().ceil().max(p.grain);
    let [de, vers] = VUES[la.n].3;
    let coin = ((vue * k - f) * de.lerp(vers, age / DUREE)).round();
    *tr = Transform::from_translation(((Vec2::new(-f.x, f.y) / 2.0 + Vec2::new(-coin.x, coin.y)) / dpi).extend(-1.0)).with_scale(Vec2::splat(k / dpi).extend(1.0));
    la.vu = Rect::from_corners(coin / k, (coin + f) / k);
    let noir = (1.0 - age / PASSAGE).max((age - DUREE) / PASSAGE + 1.0).clamp(0.0, 1.0);
    (penombre.custom_size, penombre.color) = (Some(f / dpi + 2.0), NUIT.with_alpha((noir * 7.0).ceil() / 7.0));
}

/// Tout ce qui vit devant la vue, image par image, au pas d'un dessin animé.
pub fn animer(temps: Res<Time>, p: Res<Planches>, paysage: Single<&Paysage>, mut vifs: Query<(&Vif, &mut Transform, &mut Visibility, &mut Sprite)>) {
    let t = (temps.elapsed_secs() * 12.0).floor() / 12.0;
    let (la, age) = (*paysage, t - paysage.depuis.unwrap_or(t));
    let air = VUES[la.n].0;
    let hasard = |n: usize, k: i32| sort(n as i32, k, 72);
    // Ce qui sort d'un côté rentre de l'autre : il en faut moins.
    let ici = |v: Vec2, bord: f32| { let (o, l) = (la.vu.min - bord, la.vu.size() + 2.0 * bord); o + (v - o).rem_euclid(l) };
    for (vif, mut tr, mut vu, mut s) in &mut vifs {
        let trouve = match *vif {
            Vif::Fumee(n) => { if let Some(a) = &mut s.texture_atlas { a.index = ((t * 9.0) as usize + n * 11) % (TOURS.0 * TOURS.1) as usize; } continue; }
            Vif::Lampe(n) => { vu.set_if_neq(if bruit(t * 2.6 + n as f32 * 31.0, 0.5, 9, 4) > 0.60 && sort((t * 12.0) as i32, n as i32, 73) > 0.35 { Visibility::Inherited } else { Visibility::Hidden }); continue; }
            Vif::Reflet(n) => {
                let vie = t / (1.2 + 1.4 * hasard(n, 1)) + hasard(n, 2);
                let v = la.eaux[(sort(n as i32, vie as i32, 74) * la.eaux.len() as f32) as usize];
                let large = [1.0f32, 3.0, 3.0, 1.0][((vie.fract() * 12.0) as usize).min(3)];
                (vie.fract() < 0.33).then_some((v - Vec2::X * (large / 2.0).floor(), Vec2::new(large, 1.0), Color::srgb_u8(0xc8, 0xd7, 0xe1), 0.2))
            }
            Vif::Brin(n) => brin(air, n, t, la, &hasard, &ici),
            Vif::Oiseau(n) | Vif::Ombre(n) => {
                // Un vol en coin traverse la vue, une fois.
                let (rang, cote) = (n.div_ceil(2) as f32, if n % 2 == 0 { 1.0 } else { -1.0 });
                let v = Vec2::new(la.vu.min.x - 30.0 + (age - 4.0) * 74.0 - rang * 17.0 - 5.0 * hasard(n, 3), la.vu.min.y + la.vu.height() * 0.34 + cote * rang * 12.0 + 3.0 * (t * 1.3 + n as f32).sin() - (age - 4.0) * 5.0);
                let bat = (t * 9.0 + hasard(n, 4) * 9.0) as usize % 16;
                s.image = p.oiseau[if bat < 6 { [0, 1, 2, 2, 1, 0][bat] } else { 0 }].clone();
                let ombre = matches!(vif, Vif::Ombre(_));
                let v = if ombre { v + Vec2::new(26.0, 44.0) } else { v };
                tr.translation = Vec3::new(v.x.floor(), -v.y.floor(), if ombre { 0.3 } else { 0.6 });
                vu.set_if_neq(if age > 4.0 { Visibility::Inherited } else { Visibility::Hidden });
                continue;
            }
        };
        vu.set_if_neq(if trouve.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((v, taille, encre, z)) = trouve { tr.translation = Vec3::new(v.x.floor(), -v.y.floor(), z); (s.color, s.custom_size) = (encre, Some(taille)); }
    }
}

/// Un brin de ce qui flotte dans l'air : où, de quelle taille, de quelle encre, et devant quoi.
fn brin(air: Air, n: usize, t: f32, la: &Paysage, hasard: &dyn Fn(usize, i32) -> f32, ici: &dyn Fn(Vec2, f32) -> Vec2) -> Option<(Vec2, Vec2, Color, f32)> {
    let h = |k: i32| hasard(n, 10 + k);
    let encre = |c: u32| { let [_, r, v, b] = c.to_be_bytes(); Color::srgb_u8(r, v, b) };
    let semis = Vec2::new(h(0), h(1)) * 1000.0;
    match air {
        // La neige tombe sur trois plans : au fond, lente et fine ; devant, large et pressée.
        Air::Neige => {
            let pres = n % 3;
            let v = ici(semis + Vec2::new(9.0, 21.0) * (1.0 + pres as f32 * 0.7) * t + Vec2::X * (t * (0.7 + h(2)) + h(3) * 6.3).sin() * 5.0, 4.0);
            Some((v, Vec2::splat(if pres == 2 { 2.0 } else { 1.0 }), encre([0x8ca4be, 0xc8d7e1, 0xe3edf3][pres]), 0.5))
        }
        // Les lucioles tournent au-dessus de l'herbe, et s'éteignent.
        Air::Nuit => {
            let v = *la.pres.get(n)? + Vec2::new((t * (0.3 + 0.4 * h(2)) + h(3) * 6.3).sin() * 13.0, (t * (0.25 + 0.4 * h(4)) + h(5) * 6.3).cos() * 7.0);
            let feu = (t * (0.7 + 0.6 * h(6)) + h(7) * 6.3).sin();
            (feu > 0.25).then(|| (v, Vec2::splat(if feu > 0.8 { 2.0 } else { 1.0 }), encre(if feu > 0.6 { 0xf4e9b5 } else { 0xc9cd89 }), 0.5))
        }
        // Des feuilles qui tournent en tombant, et la poussière de la moisson dans le dernier soleil.
        Air::Soir | Air::Jour if n.is_multiple_of(3) => {
            let v = ici(semis + Vec2::new(13.0, 11.0) * (0.8 + 0.5 * h(2)) * t + Vec2::X * (t * 1.7 + h(3) * 6.3).sin() * 6.0, 4.0);
            let debout = ((t * 4.0 + h(4) * 8.0) as i32) % 3 == 0;
            let tons = if air == Air::Soir { [0xdd8d26, 0xce7006, 0xe8aa4d, 0xa63c03] } else { [0xf1dabb, 0xf9efdb, 0xddb4c1, 0xf1dabb] };
            Some((v, if debout { Vec2::new(1.0, 2.0) } else { Vec2::new(2.0, 1.0) }, encre(tons[n / 3 % 4]), 0.5))
        }
        Air::Soir | Air::Jour => {
            let v = ici(semis + Vec2::new(4.0, -2.5) * (0.6 + h(2)) * t + Vec2::Y * (t * 0.8 + h(3) * 6.3).sin() * 4.0, 2.0);
            ((t * (0.5 + 0.5 * h(4)) + h(5) * 6.3).sin() > -0.2).then(|| (v, Vec2::ONE, encre(0xf4e9b5).with_alpha(0.75), 0.5))
        }
        // La brume du matin, qui passe en nappes.
        Air::Aube => Some((ici(semis * Vec2::new(1.0, 0.7) + Vec2::X * (5.0 + 6.0 * h(2)) * t, 262.0), Vec2::new(260.0, 34.0), Color::WHITE, 0.45)),
    }
}

/// Ce qu'on lit sous le titre : le nom de la salle, ses lignes, celle qu'on tient sur sa plaque, et ce qu'il y a à savoir d'elle dans la fiche.
pub struct Page<'a> { pub tete: &'a str, pub lignes: &'a [Ligne], pub ici: usize, pub fiche: Option<(String, Option<Mise>)>, pub grand: bool }
pub fn ecrire(c: &mut Commands, colonne: Entity, p: &Planches, page: Page) {
    c.entity(colonne).despawn_related::<Children>().with_children(|c| {
        c.spawn((Text::new(page.tete), lettre(&p.police, 1.0), TextColor(if page.grand { PALE } else { OR }), portee(), Node { margin: UiRect { left: u(7), bottom: u(if page.grand { 8 } else { 5 }), ..default() }, flex_shrink: 0.0, ..default() }));
        let mut n = 0;
        for (i, l) in page.lignes.iter().enumerate() {
            let tenue = l.geste.is_some() && n == page.ici;
            if l.geste.is_some() { n += 1; }
            let encre = if l.petit { PALE } else if tenue { OR } else { CREME };
            let mots = if tenue && l.regle() { format!("< {} >", l.mots) } else { l.mots.clone() };
            let (marge, main) = if page.grand && !l.petit { (4, lettre(&p.grande, 2.0)) } else { (2, lettre(&p.police, 1.0)) };
            let mut e = c.spawn((Node { padding: UiRect { left: u(7), right: u(8), top: u(marge), bottom: u(marge) }, align_self: AlignSelf::Start, max_width: percent(100), flex_shrink: 0.0, ..default() }, children![(Text::new(mots), main, TextColor(encre), portee())]));
            if l.geste.is_some() { e.insert(Rang(i)); }
            if tenue { e.insert(cadre(&p.case, [3; 4], p.grain)); }
        }
        c.spawn(Node { flex_grow: 1.0, ..default() });
        if let Some((mots, qui)) = page.fiche {
            c.spawn((cadre(&p.filet, [5; 4], p.grain), Node { width: percent(100), min_height: u(58), padding: UiRect::axes(u(8), u(4)), margin: UiRect::bottom(u(5)), column_gap: u(7), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() })).with_children(|c| {
                if let Some(k) = qui { c.spawn((Figure(k, None), image(&Handle::default(), FIGURE.0 as i32, FIGURE.1 as i32))); }
                c.spawn((Text::new(mots), lettre(&p.police, 1.0), TextColor(CREME), portee(), Node { flex_shrink: 1.0, ..default() }));
            });
        }
        c.spawn((Text::new("Flèches et Entrée, souris ou manette."), lettre(&p.police, 1.0), TextColor(PALE), portee(), Node { margin: UiRect::left(u(7)), flex_shrink: 0.0, ..default() }));
    });
}

/// Celui qu'on pourrait devenir, peint comme le jeu le peindra. Il respire, et regarde autour de lui.
#[derive(Component)]
pub struct Figure(Mise, Option<Pose>);
const FIGURE: (u32, u32) = (34, 50);
pub fn respirer(temps: Res<Time>, mut images: ResMut<Assets<Image>>, mut figures: Query<(&mut Figure, &mut ImageNode)>) {
    let t = temps.elapsed_secs();
    let pose = Pose { cote: [0, 0, 1, 1, 0, 0, 0, 15][(t * 0.8) as usize % 8], pas: ((t * 0.42).fract() < 0.42) as u8 * 4, ..default() };
    for (mut f, mut i) in &mut figures {
        if f.1 == Some(pose) { continue; }
        f.1 = Some(pose);
        let (l, _, points) = corps::peindre(&f.0, &pose).pixels();
        i.image = images.add(peindre(FIGURE, |x, y| points[((y + 15) * l as u32 + x + 36 - FIGURE.0 / 2) as usize].map_or([0; 4], |[r, v, b]| [r, v, b, 255])));
    }
}

/// Le titre : une lettrine de manuscrit, son rubis serti, puis la suite à la plume large.
pub const TITRE: &[&str] = &[
    ".KKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK..................................................................................................................................................",
    "KGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGK.................................................................................................................................................",
    "KGgggggggggggggggggggggggggggggggggggggggggggggggggggggggghK.................................................................................................................................................",
    "KGgKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKghK...KKKK..........................................................................................................................................",
    "KGgKEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEKKghK..KKSGKK.........................................................................................................................................",
    "KGgKEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEKKKKghK.KKSjjGKK........................................................................................................................................",
    "KGgKEEEeeeeeEEEEEEEEEEEEKKKKKKKKKKKKEEEEEEEEEEEEEEEKKKSSKghKKKSjjjjGKK.......................................................................................................................................",
    "KGgKEEeeEEEeeEEEEEEEEKKKKSSSSSSSSSGKKKKEEEEEEEEEEKKKSSggKghKKSjjjjjhKK...................................................................KKK.................................................................",
    "KGgKEeeEEeEEeeEEEEEKKKSSSggggggggggSSGKKKEEEEKKKKKSSggggKghKSjjjjjjhKK..................................................................KKGKK................................................................",
    "KGgKEeEEeeeEEeEEEKKKSSggggggggggggggggSGKKKKKKSSSSggggggKghKGjjjjjjhKK.................................................................KKSjGKK...............................................................",
    "KGgKEeEEeEEEeeEEKKSSggggggggggggggggggggSSSSSSggggggggggKghKKGjjjjjhKK................................................................KKSjjjGKK..............................................................",
    "KGgKEeEEeeEeeEEKKSggggggggggggggggghggggggggggggggggggggKghKKKGjjjjhKK................................................................KSjjjjjGKK.............................................................",
    "KGgKEeeEEeeeEEKKSgggghGGgggggggghhhKGhggggggggggggggggggKghKKKGjjjjhKK................................................................KGjjjjjhKK.............................................................",
    "KGgKEEeEEEEEEKKSgggghGGggggggghhKKKKKKGhhgggggggggggggggKghKKKGjjjjhKK................................................................KKGjjjhKKK.............................................................",
    "KGgKEEEeEEEEKKSgggghGGgggggghhKKKqqqqKKKKGhhggggggggggggKghK.KGjjjjhKK................................................................KKKGjhKKKK.............................................................",
    "KGgKEEEEEEEKKSgggghGGgggggghKKKqqqqqqqqqKKKKGhhgggggggggKghK.KGjjjjhKK................................................................KKKKGKKKKK.............................................................",
    "KGgKEEEEEEEKSgggghGGgggggghKKqrrrrqqqqqqqqqKKKKGhhggggggKghK.KGjjjjhKK.................................................................KKKKKKKK..............................................................",
    "KGgKEEEEEEKKGggghGGgggggghKKrrrqqrrrqqqqqqqqqqKKKKGgggggKghK.KGjjjjhKK..KKKK.......KKKK.....KKK.........KKKKK.....KKKK.....KKKK.........KKKKKK............KKKK......KKKK.......KKKK..............KKKK........",
    "KGgKEEEEEKKSgggghGgggggghKKrrqqqqqqrrqqqqqqqqqqqqKKGggggKghK.KGjjjjhKK.KKSGKK.....KKSGKK...KKGKK.......KKSSGKK...KKSGKK...KKSGKK......KKKGKKK............KKSGKK....KKSGKK.....KKSGKK............KKSGKK.......",
    "KGgKEEEEEKSgggghGGggggghKKqrqqrrrrqqrqqqqqqqqqqqqqKGggghKghK.KGjjjjhKKKKSjjGKK...KKSjjGKKKKKSjGKK.....KKSjjjGKK.KKSjjGKK.KKSjjGKK....KKSSjGKK..........KKKSjjGKK..KKSjjGKK...KKSjjGKK..........KKSjjGKK......",
    "KGgKEEEEEKGgggghGggggghKKqqrqqrqqrqqrqqqqqqqqqqqqqKKGhhKKghK.KGjjjjhKKKSjjjjGKK.KKSjjjjGKKSSjjjGKK...KKSjjjjjGKKKSjjjjGKKKSjjjjGKK..KKSjjjjGKK........KKSSjjjjGKKKKSjjjhKK..KKSjjjhKK.........KKSjjjjGKK.....",
    "KGgKEEEEKKGggghGGggggghKqqrqqrrqrrqqrqqqqqqqqqqqqqqKKKKKKghK.KGjjjjhKKSjjjjjjGKKKSjjjjjhKSjjjjjhKK..KKSjjjjjjjGKSjjjjjhKKSjjjjjjGKKKKSjjjjjhKK.......KKSjjjjjjjGKKSjjjjhKKKKKSjjjjhKK........KKSjjjjjjGKK....",
    "KGgKEEEEKSgggghGggggghKKqqrrqrrqrrqqrqqqqqqqqqqqqqqqqqqqKghK.KGjjjjhKSjjjjjjjjGKSjjjjjjjSjjjjjhKKK.KKGjjjjjjjjjSjjjjjjhKSjjjjjjjjGKKSjjjjjjhKK......KKGjjjjjjjjjSSjjjjjhKKKSSjjjjjhKK......KKKSjjjjjjjjGKK...",
    "KGgKEEEEKGgggghGggggghKqqqqrqqrqqqqrrqqqqqqqqqqqqqqqqqqqKghK.KGjjjjjGjjjjjjjjjhKGjjjjjjjhjjjjhKKKKKKGKGjjjjjjjjjjjjjjjjGjjjjjjjjjhKKGjjjjjjhKK.....KKGKGjjjjjjjjjjjjjjjhKKKGjjjjjjhKK.....KKSShjjjjjjjjhKK...",
    "KGgKEEEKKGggghGGgggghKKqqqqrqqrrrrrrqqqqqqqqqqqqqqqqqqqqKghK.KGjjjjhKGjjjjjjjjhKKGjjjjjhKGjjhKKKKKKShKKGjjjjjjjjhjjjjjhKGjjjjjjjjhKKKGjjjjjhKK....KKShKKGjjjjjjjjhjjjjjhKKKKGjjjjjhKK....KKSjhKGjjjjjjjhKK...",
    "KGgKEEEKSggggggggggghKqqqqqrrqqqqqqqqqqqqqqqqqKKqqqqqqqqKghK.KGgggghKKGggggggghKKKGgggghKKGhKKKKKKSghKKKGgggggghKGgggghKKGggggggghKKKKGgggghKK...KKSghKKKGgggggghKGgggghKKKKKGgggghKK...KKSgghKKGggggghKKK...",
    "KGgKEEEKGggggKKKgggghKqqqqqqrrqqqqqqqqqqqqqqqKSgKqqqqqqqKghK.KGgggghKKKGgggggghKKKGgggghKKKKKKKKKSgghKKKKGggggghKGgggghKKKGgggggghKKKKGgggghKK..KKSgghKKKKGggggghKGgggghKKKKKGgggghKK..KKSggghKKKGggghKKKK...",
    "KGgKEEEKGgggKhhhKggghKqqqqqqqrrrrrqqqqqqqqqqqKghKqqqqqqqKghK.KGgggghKKKKGggggghKKKGgggghKKKKKKKKSggghKKKKKGgggghKGgggghKKKKGggggghKKKKGgggghKK.KKSggghKKKKKGgggghKGgggghKK.KKGgggghKK..KSgggghKKKKGghKKKKK...",
    "KGgKEEEKGggKhrRrgKgghKqqqqqqqqqqqqqqqqqqqqqqqqKKqqqqKKqqKghK.KGgggghKKKKKGgggghKKKGgggghKKKKKKKSgggghKKKKKGgggghKGgggghKKKKKGgggghKK.KGgggghKK.KSgggghKKKKKGgggghKGgggghKK..KGgggghKK.KKGgggghKKKKGggSGKK....",
    "KGgKEEEKGggKhRrrgKgghKqqqqqqqqqqqqqqqqqqqqqqqqqqqqqKSgKqKghK.KGgggghKKKKKGgggghKKKGgggghKK....KGgggghKK.KKGgggghKGgggghKKKKKGgggghKK.KGgggghKK.KGgggghKK.KKGgggghKGgggghKK..KGgggghKK.KSggggghKKKKGgghhKK....",
    "KGgKEEEKGggKhrrqgKgghKqqqqqqqqqqqqqqqqqqqqqqqqqqqqqKghKqKghK.KGgggghKK.KKGgggghKKKGgggghKK....KGgggghKK..KGgggghKGgggghKK.KKGgggghKK.KGgggghKK.KGgggghKK..KGgggghKGgggghKK..KGgggghKK.KGggggghKKKSgghKKKK....",
    "KGgKEEEKGgggKgggKggghKqqqqqqqqqqqqqqqqqqqqqqqqKKqqqqKKqqKghK.KGgggghKK..KGgggghKKKGgggghKK....KGgggghKK..KGgggghKGgggghKK..KGgggghKK.KGgggghKK.KGgggghKK..KGgggghKGgggghKK..KGgggghKK.KGggggghKKSghhKKKKK....",
    "KGgKEEEKGggggKKKgggghKqqqqqqqqqqqqqqqqqqqqqqqKSgKqqqqqqqKghK.KGgggghKK..KGgggghKKKGgggghKK....KGgggghKK..KGgggghKGgggghKK..KGgggghKK.KGgggghKK.KGgggghKK..KGgggghKGgggghKK..KGgggghKK.KGggggggSSghKKKKKKK....",
    "KGgKEEEKGggggggggggghKqqqqqqqrrrrrqqqqqqqqqqqKghKqqqqqqqKghK.KGgggghKK..KGgggghKKKGgggghKK....KGgggghKK..KGgggghKGgggghKK..KGgggghKK.KGgggghKK.KGgggghKK..KGgggghKGgggghKK..KGgggghKK.KGggggggghhKKKKKK......",
    "KGgKEEEKGggggggggggghKqqqqqqrrqqqqqqqqqqqqqqqqKKqqqqqqqqKghK.KGgggghKK..KGgggghKKKGgggghKK....KGgggghKK..KGgggghKGgggghKK..KGgggghKK.KGgggghKK.KGgggghKK..KGgggghKGgggghKK..KGgggghKK.KGgggggghKKKKKKK.......",
    "KGgKEEEKKGggghhGgggghKKqqqqrrqqqqqqqqqqqqqqqqqqqqqqqqqqqKghK.KGgggghKK..KGgggghKKKGgggghKK....KGgggghKK..KGggghhKGgggghKK..KGgggghKK.KGgggghKK.KGgggghKK..KGgggghKGgggghKK..KGgggghKK.KGggggghKKKKKK.........",
    "KGgKEEEEKGgggghGgggggGKqqqqrqqrrrrrrqqqqqqqqqqqqqqqqqqqqKghK.KGgggghKK..KGgggghKKKGgggghKK....KGgggggGKK.KGgghKKKGgggghKK..KGgggghKK.KGgggghKK.KGgggggGKK.KGgggghKGgggggGKK.KGgggghKK.KGggggggGKKKK..........",
    "KGgKEEEEKGgggghGggggghKKqqqrqqrqqqqrrqqqqqqqqqqqqqqqqqqqKghK.KGgggghKKK.KGgggghKKKGgggghKK....KGggggggGKKKGghKKKKGgggghKKK.KGgggghKKKKGgggggGKKKGggggggGKKKGgggghKGggggggGKKKGgggggGKKKGgggggggGKK...........",
    "KGgKEEEEKGgggghhGgggggGKqqrrqrrqrrqqrqqqqqqqqqqqqqqKKKKqKghK.KGgggggSGKKKGgggghKKKGgggggGKK...KGgggggggGKKGhKKKKKGgggggSGKKKGgggggSGKKGggggggGKKGgggggggGKKGgggghKGgggggggGKKGggggggGKKGggggggggGKK..........",
    "KGgKEEEEKKGgggghGggggghKKqrqqrrqrrqqrqqqqqqqqqqqqqqKSGKKKghK.KGgggggggGKKGggghKKKKGggggggGKK..KGggggggggGKGKKKKKKGgggggggGKKGgggggggGKGgggggggGKGggggggggGKGgggghKGggggggggGKGgggggggGKGgggggggggGKK.........",
    "KGgKEEEEEKGgggghhGgggggGKKqrqqrqqrqqrqqqqqqqqqqqqqKKGgSGKghK.KGgggggghKKKGggghKKKKGgggggghKK..KGgggggggggGKKKKK.KGgggggghKKKGgggggghKKGgggggghKKGgggggggggGggggghKGgggggggghKGggggggghKKGgggggggghKK.........",
    "KGgKEEEEEKKGgggghGggggggGKKrqqrrrrqqrqqqqqqqqqqqqKKSggggKghK.KGggggghKKKKGggghKKKKGggggghKKK..KKGggggggghKKKKK..KGggggghKKKKGggggghKKKGggggghKKKKGggggggghKGgggghKKGgggggghKKGgggggghKKKGggggggghKKK.........",
    "KGgKEEEEEEKGgggghhGggggggGKKrqqqqqqrrqqqqqqqqqKKKKSgggggKghK.KGgggghKKKKKGgghKKK.KGgggghKKKK..KKKGggggghKKKKK...KGgggghKKKKKGgggghKKKKGgggghKKKKKKGggggghKKGgggghKKKGgggghKKKKGggghhKKKKKGggggghKKKK.........",
    "KGgKEEEEEEKKGgggghhGggggggGKKrrqqrrrqqqqqqqKKKKSSSggggggKghK.KKGgghKKKKKKGgghKKK.KKGgghKKKKK..KKKKGgghhKKKKK....KKGgghKKKKKKKGgghKKKKKKGgghKKKKKKKKGggghKKKGgggghKKKKGgghKKKKKGhghKKKKKKKKGggghKKKKK.........",
    "KGgKEEEEEEEKKGgggghhGggggggGKKKrrrqqqqqqKKKKSSSgggggggggKghK.KKKGhKKKKKKKGghKKKK.KKKGhKKKKK....KKKKGhKKKKKK.....KKKGhKKKKK.KKKGhKKKKKKKKGhKKKKK.KKKKGhhKKKKGgggghKKKKKGhKKKKKKKKGKKKKKKKKKKGhhKKKKK..........",
    "KGgKEEEeEEEEKKGgggghhGggggggSGKKKqqqqKKKKSSSggggggggggggKghK.KKKKKKKKK.KSgghKKK..KKKKKKKKK......KKKKKKKKKK......KKKKKKKKK..KKKKKKKKK.KKKKKKKKK...KKKKKKKKKKGgggghKKKKKKKKKKK.KKKKKKKKK..KKKKKKKKKK...........",
    "KGgKEEeEEEEEEKKGgggghhGgggggggSGKKKKKKSSSgggggggggggggggKghK..KKKKKKK.KKGghKKKK...KKKKKKK........KKKKKKKK........KKKKKKK....KKKKKKK...KKKKKKK.....KKKKKKKKKGgggghKK.KKKKKKK..KKKKKKK.....KKKKKKKK............",
    "KGgKEeeEEeeeEEKKGgggghhGggggggggSSGKSSggggggggggggggggggKghK...KKKKK..KSghKKKK.....KKKKK..........KKKKK...........KKKKK......KKKKK.....KKKKK.......KKKKKK.KGgggghKK..KKKKK.....KKKK.......KKKKKK.............",
    "KGgKEeEEeeEeeEEKKGgggggggggggggggggSggggggggggggggggggggKghK.........KKGhKKKKK............................................................................KGgggghKK..........................................",
    "KGgKEeEEeEEEeeEEKKGhgggggggggggggggggggghhhhhhggggggggggKghK.........KShKKKKK.............................................................................KGggghKKK..........................................",
    "KGgKEeEEeeeEEeEEEKKKGhgggggggggggggggghhKKKKKKGhhhggggggKghK.........KGKKKKK..............................................................................KGggghKKK..........................................",
    "KGgKEeeEEeEEeeEEEEEKKKGhhgggggggggghhhKKKEEEEKKKKKGgggggKghK.........KKKKKK...............................................................................KGghhKKKK..........................................",
    "KGgKEEeeEEEeeEEEEEEEEKKKKGhhhhhhhhhKKKKEEEEEEEEEEKKGhgggKghK.........KKKKK................................................................................KGhKKKKK...........................................",
    "KGgKEEEeeeeeEEEEEEEEEEEEKKKKKKKKKKKKEEEEEEEEEEEEEEKKKGhgKghK.........KKKK.................................................................................KGKKKKKK...........................................",
    "KGgKEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEKKKGKghK..............................................................................................KKKKKKK............................................",
    "KGgKEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEKKKghK..............................................................................................KKKKK..............................................",
    "KGgKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKghK..............................................................................................KKKK...............................................",
    "KGgggggggggggggggggggggggggggggggggggggggggggggggggggggggghK.................................................................................................................................................",
    "KGhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhK.................................................................................................................................................",
    ".KKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK..................................................................................................................................................",
];
/// Le rinceau de la marge, qui se répète de haut en bas.
pub const RINCEAU: &[&str] = &[
    "..........KKgKK..........",
    "...........KggK..........",
    "...........KKgK..........",
    ".KKK........KhKK....KKK..",
    "KKSKK.......KKGK....KEKKK",
    "KSgSK........KgKK...KExEK",
    "KKSKK........KggK...KKExK",
    ".KKK.........KKgK....KKKK",
    "..............KgKK.......",
    ".......KKKKKKKKggK.......",
    ".......KGggggKKKgK.......",
    ".......KKKKKgggKgK.......",
    "...........KKKgggKK......",
    "......KKKKKKKKKgggK......",
    ".....KKGgqggKKKgggK......",
    "....KKGhqrqggKKKggK......",
    "....KGqKqrqKqK.KggK......",
    "....KgqrqrqrqK.KggK......",
    "....KgqrrSrrqK.KggK......",
    "....KgKqrrrqKK.KggK......",
    "....KgKKqrqKK.KKggK......",
    "....KgKKKqKK.KKGggK......",
    "....KggKKKK.KKGhKgK......",
    "....KKggKKKKKGhKGhK......",
    ".....KKgggggghKKgKK......",
    "......KKKKKKKKKKgK.......",
    "..............KKgK.......",
    "..............KGhK.......",
    "..............KgKK.......",
    ".............KKgK........",
    ".KKK.........KGhK........",
    "KKSKK........KgKK....KKK.",
    "KSgSK.......KKhK...KKKEK.",
    "KKSKK.......KGKK...KExEK.",
    ".KKK.......KKgK....KxEKK.",
    "...KKK.....KGhK....KKKK..",
    ".KKKqK....KKgKK..........",
    ".KqrqK....KGhK...........",
    ".KrqKK....KgKK...........",
    ".KKKK....KKhK........KKK.",
    ".........KGKK.......KKSKK",
    "........KKgK........KSgSK",
    "........KGhK........KKSKK",
    "........KgKK.........KKK.",
    ".......KKgK..............",
    ".......KGhKKKKKKKK.......",
    ".......KgKKKGggghK.......",
    ".......KgKGghKKKKK.......",
    "......KKgghKKK...........",
    "......KGggKKKKKKKKK......",
    "......KgghKKKGgEggKK.....",
    "......KggKKKGhExEggKK....",
    "......KggK.KgExxxEggK....",
    "......KggK.KExxSxxEgK....",
    "......KggK.KExExExEgK....",
    "......KggK.KEKExEKEgK....",
    "......KggKKKKKExEKKgK....",
    "......KgggKK.KKEKKKgK....",
    "......KgKggKK.KKKKGhK....",
    "......KggKggKKKKKGhKK....",
    "......KKgKKgggggghKK.....",
    ".......KgKKKKKKKKKK......",
    ".......KgKK..............",
    ".......KggK..............",
    ".......KKgK..............",
    "........KgKK.............",
    ".KKK....KggK.........KKK.",
    ".KqKKK..KKgK........KKSKK",
    ".KqrqK...KhKK.......KSgSK",
    ".KKqrK...KKGK.......KKSKK",
    "..KKKK....KgKK.......KKK.",
    "..........KggK...........",
];
