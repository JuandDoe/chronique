//! Ce qui s'écrit par-dessus l'image, dans le style de l'image : la police en pixels, les cadres, les pancartes, les noms, le corps qu'on mène.
//! Les mots restent ceux du rendu simple. Ses textes continuent de vivre, cachés, et chacun a ici son double.

use super::{gros, heure, police};
use crate::{ecrans, *};
use bevy::{image::ImageSampler, render::render_resource::{Extent3d, TextureDimension, TextureFormat}, sprite::{BorderRect, SliceScaleMode, TextureSlicer}, text::{FontSmoothing, LineHeight}, ui::{widget::NodeImageMode, UiScale, VisualBox}, window::{CursorIcon, CustomCursor, CustomCursorImage}};

/// Un gros pixel de l'image, dans les unités de l'interface.
pub const PIXEL: f32 = 2.0;
/// Nos lettres sont plus larges que celles du rendu simple : les colonnes aussi.
const AMPLEUR: f32 = 1.35;

pub const OR: Color = Color::srgb(0.94, 0.80, 0.45);
pub const CREME: Color = Color::srgb(0.91, 0.87, 0.78);
pub const PALE: Color = Color::srgb(0.62, 0.58, 0.53);
const BRONZE: Color = Color::srgb(0.72, 0.58, 0.34);
const PARCHEMIN: Color = Color::srgb(0.98, 0.93, 0.80);
const NOIR: Color = Color::srgba(0.045, 0.03, 0.045, 0.95);

/// Les encres des dessins ci-dessous, une lettre chacune.
const ENCRES: &[(char, u32, u8)] = &[
    ('K', 0x120c12, 255), ('i', 0x17141e, 255), ('I', 0x0e0b13, 255),
    ('W', 0xa56c3b, 255), ('w', 0x7a4a28, 255), ('v', 0x55301c, 255), ('G', 0xf4dc92, 255), ('g', 0xc9963f, 255), ('h', 0x855726, 255),
    ('R', 0xf08a74, 255), ('r', 0xb12c33, 255), ('q', 0x651622, 255), ('a', 0x2c2734, 255), ('b', 0x3a3444, 255), ('c', 0x1f1b26, 255),
    ('m', 0x5a1c28, 255), ('n', 0x7a2730, 255), ('o', 0x42141f, 255), ('t', 0x4c3423, 255), ('u', 0x66482f, 255), ('s', 0x332217, 255),
    ('S', 0xffe9a0, 255), ('y', 0xf2b544, 255), ('z', 0xc9762c, 255), ('M', 0xeef0f4, 255), ('l', 0xb4bccb, 255), ('L', 0x7d879c, 255), ('d', 0x565e74, 255),
    ('B', 0x86c0e8, 255), ('x', 0x4d86bd, 255), ('P', 0xf6ead0, 255), ('p', 0xcfae80, 255), ('j', 0xdfb25a, 255), ('E', 0x1f2b55, 255), ('e', 0x4d6fae, 255), ('1', 0xffffff, 255), ('2', 0xd2d2d6, 255), ('3', 0x9c9ca6, 255), ('0', 0x120c12, 150),
];

/// Une image tirée d'un dessin ; le point laisse voir ce qui est derrière.
pub fn tirer<L: AsRef<str>>(lignes: &[L], fois: usize) -> Image {
    let l = lignes.iter().map(|l| l.as_ref().chars().count()).max().unwrap_or(1);
    let mut octets = vec![0u8; l * lignes.len() * fois * fois * 4];
    for (y, ligne) in lignes.iter().enumerate() { for (x, c) in ligne.as_ref().chars().enumerate() {
        let Some(&(_, k, a)) = ENCRES.iter().find(|e| e.0 == c) else { continue };
        for (dx, dy) in (0..fois * fois).map(|n| (n % fois, n / fois)) { let o = ((y * fois + dy) * l * fois + x * fois + dx) * 4; octets[o..o + 4].copy_from_slice(&[(k >> 16) as u8, (k >> 8) as u8, k as u8, a]); }
    } }
    let mut i = Image::new(Extent3d { width: (l * fois) as u32, height: (lignes.len() * fois) as u32, depth_or_array_layers: 1 }, TextureDimension::D2, octets, TextureFormat::Rgba8UnormSrgb, default());
    i.sampler = ImageSampler::nearest();
    i
}

/// Ce qui reste d'un nom quand un autre tient la place : il prend sa couleur.
const LOSANGE: &[&str] = &["..K..", ".K1K.", "K113K", ".K3K.", "..K.."];
/// Le cadre des panneaux qu'on a toujours sous les yeux : un filet de bronze, coins coupés.
pub const FILET: &[&str] = &["..KKKKKKK..", ".KGGggggGK.", "KGKKKKKKKhK", "KGKIIIIIKhK", "KgKIiiiiKhK", "KgKIiiiiKhK", "KgKIiiiiKhK", "KgKIiiiiKhK", "KgKKKKKKKhK", ".KGhhhhhhK.", "..KKKKKKK.."];
/// Celui des grandes pages : du bois, un filet d'or, un rubis à chaque coin.
const RUBIS: &[&str] = &[
    ".KKKKKK.....KKKKKK.",
    "KGGGGGgKKKKKGGGGGgK",
    "KGqrrqgWWWWWGqrrqgK",
    "KGrRrrgGGGGGGrRrrgK",
    "KGrrrrhKKKKKGrrrrhK",
    "KgqrrqhIIIIIgqrrqhK",
    "KgggghhiiiiigggghhK",
    ".KWGKIiiiiiiiIKgwK.",
    ".KWGKIiiiiiiiIKgwK.",
    ".KWGKIiiiiiiiIKgwK.",
    ".KWGKIiiiiiiiIKgwK.",
    ".KWGKIiiiiiiiIKgwK.",
    "KGGGGGgiiiiiGGGGGgK",
    "KGqrrqgIIIIIGqrrqgK",
    "KGrRrrgKKKKKGrRrrgK",
    "KGrrrrhgggggGrrrrhK",
    "KgqrrqhwwwwwgqrrqhK",
    "KgggghhKKKKKgggghhK",
    ".KKKKKK.....KKKKKK.",
];
/// Une case qui se tient : au repos, choisie, sous la main.
pub const CASES: [&[&str]; 3] = [
    &["iKKKKKi", "KbbbbaK", "KbaaacK", "KbaaacK", "KbaaacK", "KacccIK", "iKKKKKi"],
    &["iKKKKKi", "KggggwK", "KguuuwK", "KguttwK", "KgtttwK", "KwwwwvK", "iKKKKKi"],
    &["iKKKKKi", "KGGGGgK", "KGnnmgK", "KGnmmgK", "KgmmohK", "KgghhhK", "iKKKKKi"],
];
/// Une pancarte : une planche clouée sur deux pattes.
const PANCARTE: &[&str] = &[".KKKKKKKKKKK.", "KWWWWWWWWWWWK", "KWGwwwwwwwGvK", "KWwwwwwwwwwvK", "KWwwwwwwwwwvK", "KWwwwwwwwwwvK", "KWwwwwwwwwwvK", "KvvvvvvvvvvvK", ".KKKKKKKKKKK.", "...KvK.KvK...", "...KvK.KvK..."];
/// Un poteau indicateur, qui pointe à droite.
const FLECHE: &[&str] = &["KKKKKKKKKK....", "KWWWWWWWWWK...", "KWwwwwwwwwWK..", "KWwwwwwwwwwWK.", "KWGwwwwwwwwwvK", "KWwwwwwwwwwvK.", "KWwwwwwwwwvK..", "KvvvvvvvvvK...", "KKKKKKKKKK...."];
const POTEAU: &[&str] = &["KWwvK", "KWwvK", "KWwvK", "KWwvK", "KWwvK", "KWwvK", "KWwvK", "KWwvK", "KWwvK", "KvvvK", "0KKK0"];
/// Derrière un nom, juste assez d'ombre pour le lire sur la neige.
pub const OMBRE: &[&str] = &[".000.", "00000", "00000", "00000", ".000."];
/// Ce que vise la manette : quatre arcs, comme aux pieds de celui qu'on mène.
const VISEUR: &[&str] = &["...KKK.KKK...", "..KGGK.KGGK..", ".KGGKK.KKGgK.", "KGGK.....KggK", "KGK.......KgK", "KKK.......KKK", ".............", "KKK.......KKK", "KGK.......KgK", "KGgK.....KghK", ".KggKK.KKghK.", "..KggK.KhhK..", "...KKK.KKK..."];
/// Sous un titre : un filet, et son joyau au milieu.
pub const TRAIT: &[&str] = &["g", "h"];
pub const JOYAU: &[&str] = &["....K....", "...KGK...", ".KKGrgKK.", "KGgrRrghK", ".KKgrhKK.", "...KhK...", "....K...."];

const CIELS: [&[&str]; 7] = [
    &[
        ".......y.......",
        "..y....y....y..",
        "...y.......y...",
        ".....yyyyy.....",
        "....ySSSSyz....",
        "...ySSMSSSyz...",
        "...ySMSSSSyz...",
        "yy.ySSSSSSyz.yy",
        "...ySSSSSyyz...",
        "...yySSSyyyz...",
        "....zyyyyyz....",
        ".....zzzzz.....",
        "...y.......y...",
        "..y....y....y..",
        ".......y.......",
    ],
    &[
        "...............",
        ".....Mll.......",
        "...MMlL........",
        "..MMlL......S..",
        "..MMl......SMS.",
        ".MMlL.......S..",
        ".MMlL..........",
        ".MMlL....S.....",
        ".MMllL.........",
        ".MMMllL.......l",
        "..MMMllLL...lL.",
        "..lMMMMllllllL.",
        "...lMMMMMlllL..",
        ".....lllllL....",
        "...............",
    ],
    &[
        "...............",
        "......lll......",
        "....llMMMl.....",
        "...lMMMMMMlll..",
        "..lMMMMMMMMMMl.",
        ".lMMMMMMMMMMMlL",
        ".lMMMMlllMMMllL",
        ".LllllllllllLL.",
        "..LLLLLLLLLL...",
        "...B...B...B...",
        "..x...x...x....",
        ".....B...B...B.",
        "....x...x...x..",
        "..B...B...B....",
        ".x...x...x.....",
    ],
    &[
        "...............",
        "......lll......",
        "....llMMMl.....",
        "...lMMMMMMlll..",
        "..lMMMMMMMMMMl.",
        ".lMMMMMMMMMMMlL",
        ".lMMMMlllMMMllL",
        ".LllllllllllLL.",
        "..LLLLLLLLLL...",
        "...M.......M...",
        "..M.M..M..M.M..",
        "...M..M.M..M...",
        ".......M.......",
        "..M........M...",
        ".....M..M......",
    ],
    &[
        "...............",
        "...............",
        "...lMMMMMl.....",
        "...............",
        ".....lMMMMMMMl.",
        "..L............",
        "lMMMMMMMMl.....",
        "............L..",
        "...lMMMMMMMMMl.",
        "...............",
        ".lMMMMMMl......",
        "..........lMMl.",
        "...LMMMMMMl....",
        "...............",
        "...............",
    ],
    &[
        "...............",
        "......LLL......",
        "....LLlllL.....",
        "...LllllllLLL..",
        "..LllllllllllL.",
        ".LllllllllllLLd",
        ".LlllLLLLlllLLd",
        ".dLLLLLLLLLLdd.",
        "..dddddddddd...",
        "...l.M....l.M..",
        ".MM...lMM...l..",
        "l...lM...lMM...",
        "..MM...l....lM.",
        "lM..lMM..l.M...",
        "...l....MM.....",
    ],
    &[
        "...............",
        "...............",
        "...............",
        "......yyyy.....",
        "....yySSSSyy...",
        "...ySSSSSSSSz..",
        "...ySSSSSSSSz..",
        "..yySSSSSSSSyz.",
        "zzzzzzzzzzzzzzz",
        "...............",
        "..zzzyyyyyzzz..",
        "...............",
        ".....zyyyz.....",
        "...............",
        "...............",
    ],
];

/// Le corps vu de face, une lettre par membre : tête, torse, bras et jambes, à gauche ce qui est à gauche.
const CORPS: &[&str] = &[
    "........TTTTT........",
    ".......TTTTTTT.......",
    ".......TTTTTTT.......",
    ".......TTTTTTT.......",
    ".......TTTTTTT.......",
    "........TTTTT........",
    ".........TTT.........",
    ".....OOOOOOOOOOO.....",
    "..gg.OOOOOOOOOOO.dd..",
    ".ggg.OOOOOOOOOOO.ddd.",
    ".ggg.OOOOOOOOOOO.ddd.",
    ".ggg.OOOOOOOOOOO.ddd.",
    ".ggg..OOOOOOOOO..ddd.",
    ".ggg..OOOOOOOOO..ddd.",
    ".ggg..OOOOOOOOO..ddd.",
    ".ggg..OOOOOOOOO..ddd.",
    ".gg...OOOOOOOOO...dd.",
    ".gg...OOOOOOOOO...dd.",
    ".gg..OOOOOOOOOOO..dd.",
    ".gg..OOOOOOOOOOO..dd.",
    ".ggg.............ddd.",
    ".ggg.GGGGG.DDDDD.ddd.",
    "..gg.GGGGG.DDDDD.dd..",
    ".....GGGGG.DDDDD.....",
    ".....GGGGG.DDDDD.....",
    ".....GGGG...DDDD.....",
    ".....GGGG...DDDD.....",
    ".....GGGG...DDDD.....",
    ".....GGG.....DDD.....",
    ".....GGG.....DDD.....",
    ".....GGG.....DDD.....",
    ".....GGG.....DDD.....",
    "....GGGG.....DDDD....",
    "...GGGGG.....DDDDD...",
];
const GOUTTE: &[&str] = &["...q...", "..qrq..", "..qrq..", ".qrrrq.", ".qRrrq.", "qRrrrrq", "qRrrrrq", "qrrrrrq", ".qrrrq.", "..qqq.."];
const HALEINE: &[&str] = &["....ll...", "...l..M..", "......M..", "MMMMMM...", ".........", "lMMMMMMM.", "........M", ".....l..M", "......MM.", "........."];
pub const CURSEUR: &[&str] = &["K...........", "KK..........", "KPK.........", "KPPK........", "KPPPK.......", "KPPPPK......", "KPPPPPK.....", "KPPPPPPK....", "KPPPPPPPK...", "KPPPPPKKKK..", "KPPKPpK.....", "KPK.KPpK....", "KK..KPpK....", "K....KPpK...", ".....KppK...", "......KK...."];

/// Les images de l'interface, prêtes à poser.
#[derive(Resource)]
pub struct Gravures { grande: Handle<Font>, filet: Handle<Image>, rubis: Handle<Image>, cases: [Handle<Image>; 3], pancarte: Handle<Image>, fleches: [Handle<Image>; 2], poteau: Handle<Image>,
    ombre: Handle<Image>, losange: Handle<Image>, filets: [Handle<Image>; 2], viseur: Handle<Image>, ciels: Vec<Handle<Image>>,
    /// Combien de pixels de la fenêtre fait un gros pixel, en ce moment.
    grain: f32 }

/// Le double d'un texte du rendu simple : il en suit les mots, avec ses couleurs à lui.
#[derive(Component)]
pub struct Double(Entity);
/// Ce qui flotte dans le monde : un nom, une pancarte, un coup. À quelle distance de ce qu'il suit, et par où il y tient.
#[derive(Component)]
pub struct Etiquette { de: Entity, ecart: Vec2, ancre: Vec2 }
/// Un membre du petit corps.
#[derive(Component)]
pub struct Membre(usize);
/// Le temps qu'il fait, en image.
#[derive(Component)]
pub struct Girouette;

pub fn u(n: i32) -> Val { px(n as f32 * PIXEL) }
pub fn lettre(police: &Handle<Font>, fois: f32) -> (TextFont, LineHeight) {
    (TextFont { font: police.clone().into(), font_size: FontSize::Px(police::CORPS as f32 * PIXEL * fois), font_smoothing: FontSmoothing::None, ..default() }, LineHeight::RelativeToFont(police::HAUTE as f32 / police::CORPS as f32))
}
pub fn portee() -> TextShadow { TextShadow { offset: Vec2::splat(PIXEL), color: NOIR } }
/// Une image en neuf morceaux : les coins gardent leurs pixels, le reste s'étire. Les bords vont de gauche à droite, puis de haut en bas.
pub fn cadre(image: &Handle<Image>, [g, d, h, b]: [i32; 4], grain: f32) -> ImageNode {
    let border = BorderRect { min_inset: Vec2::new(g as f32, h as f32), max_inset: Vec2::new(d as f32, b as f32) };
    ImageNode { image: image.clone(), image_mode: NodeImageMode::Sliced(TextureSlicer { border, center_scale_mode: SliceScaleMode::Stretch, sides_scale_mode: SliceScaleMode::Stretch, max_corner_scale: grain }), visual_box: VisualBox::BorderBox, ..default() }
}
pub fn image(i: &Handle<Image>, l: i32, h: i32) -> (ImageNode, Node) { (ImageNode { image: i.clone(), image_mode: NodeImageMode::Stretch, visual_box: VisualBox::BorderBox, ..default() }, Node { width: u(l), height: u(h), flex_shrink: 0.0, ..default() }) }

/// Grave les images, change la police, habille les panneaux. Tout ce qui s'écrit avec la police du rendu simple prend la nôtre du même coup.
pub fn graver(mut c: Commands, mut f: ResMut<Formes>, mut polices: ResMut<Assets<Font>>, mut images: ResMut<Assets<Image>>, fenetre: Single<(Entity, &Window), With<PrimaryWindow>>, panneaux: Query<(Entity, &Panneau, &mut Node, &Children)>) {
    let _ = polices.insert(&f.police, Font::from_bytes(police::ttf(false)));
    f.ampleur = AMPLEUR;
    let grain = gros(fenetre.1);
    let curseur = images.add(tirer(CURSEUR, grain as usize));
    c.entity(fenetre.0).insert(CursorIcon::Custom(CustomCursor::Image(CustomCursorImage { handle: curseur, ..default() })));
    let membres: Vec<_> = "TOgdGD".chars().map(|m| images.add(tirer(&isoler(m), 1))).collect();
    let (contour, a_gauche) = (images.add(tirer(&cerner(), 1)), images.add(tirer(&FLECHE.iter().map(|l| l.chars().rev().collect()).collect::<Vec<String>>(), 1)));
    let mut g = |l: &[&str]| images.add(tirer(l, 1));
    let k = Gravures { grande: polices.add(Font::from_bytes(police::ttf(true))), filet: g(FILET), rubis: g(RUBIS), cases: CASES.map(&mut g), pancarte: g(PANCARTE),
        fleches: [a_gauche, g(FLECHE)], poteau: g(POTEAU), ombre: g(OMBRE), losange: g(LOSANGE), filets: [g(TRAIT), g(JOYAU)], viseur: g(VISEUR), ciels: CIELS.iter().map(|l| g(l)).collect(), grain };
    let (goutte, haleine) = (g(GOUTTE), g(HALEINE));
    for (e, genre, mut n, enfants) in panneaux {
        n.border_radius = BorderRadius::ZERO;
        let page = *genre == Panneau::Page;
        n.max_width = match genre { Panneau::Page => px(1180), Panneau::Voix => percent(33), Panneau::Journal => percent(32), Panneau::Fiche => percent(30), _ => auto() };
        n.padding = if page { UiRect::axes(u(14), u(12)) } else { UiRect::axes(u(8), u(6)) };
        c.entity(e).remove::<BackgroundColor>().insert(if page { cadre(&k.rubis, [8; 4], grain) } else { cadre(&k.filet, [5; 4], grain) });
        if *genre == Panneau::Temps { (n.column_gap, n.align_items) = (u(6), AlignItems::Start); let i = c.spawn((Girouette, image(&k.ciels[0], 15, 15))).id(); c.entity(e).insert_children(0, &[i]); }
        if *genre != Panneau::Corps { continue; }
        // À la place des huit lignes, le corps lui-même, et deux fioles.
        (n.flex_direction, n.column_gap, n.align_items) = (FlexDirection::Row, u(8), AlignItems::Center);
        for x in enfants.iter() { c.entity(x).entry::<Node>().and_modify(|mut n| n.display = Display::None); }
        c.entity(e).with_children(|c| {
            let (l, h) = (CORPS[0].len() as i32 + 2, CORPS.len() as i32 + 2);
            c.spawn(Node { width: u(l), height: u(h), ..default() }).with_children(|c| {
                let pose = |i: &Handle<Image>| { let (i, n) = image(i, l, h); (i, Node { position_type: PositionType::Absolute, left: px(0), top: px(0), ..n }) };
                c.spawn(pose(&contour));
                for (n, m) in membres.iter().enumerate() { c.spawn((Membre(n), pose(m))); }
            });
            c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: u(5), ..default() }).with_children(|c| {
                for (n, i, (l, h), nom) in [(MEMBRES.len(), &goutte, (7, 10), "sang"), (MEMBRES.len() + 1, &haleine, (9, 10), "souffle")] {
                    c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: u(2), ..default() }).with_children(|c| {
                        c.spawn(Node { column_gap: u(3), align_items: AlignItems::Center, height: u(10), ..default() }).with_children(|c| { c.spawn(image(i, l, h)); c.spawn((Text::new(nom), lettre(&f.police, 1.0), TextColor(PALE), portee())); });
                        c.spawn((cadre(&k.cases[0], [3; 4], grain), Node { width: u(56), height: u(7), padding: UiRect::all(u(2)), ..default() })).with_children(|c| {
                            let reflet = (Node { width: percent(100), height: u(1), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.30)));
                            c.spawn((Jauge(n), Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(Color::WHITE), children![reflet]));
                        });
                    });
                }
            });
        });
    }
    c.insert_resource(k);
}

/// Un seul membre, en trois tons clairs qu'on teindra : la lumière vient de la gauche.
fn isoler(m: char) -> Vec<String> {
    let est = |x: i32, y: i32| point(x, y) == m;
    (-1..CORPS.len() as i32 + 1).map(|y| (-1..CORPS[0].len() as i32 + 1).map(|x| if !est(x, y) { '.' } else if !est(x + 1, y) || !est(x, y + 1) { '3' } else if !est(x - 1, y) || !est(x, y - 1) { '1' } else { '2' }).collect()).collect()
}
/// Le trait noir qui court autour du corps, et entre ses membres.
fn cerner() -> Vec<String> { (-1..CORPS.len() as i32 + 1).map(|y| (-1..CORPS[0].len() as i32 + 1).map(|x| if (-1..2).any(|a| point(x + a, y) != '.' || point(x, y + a) != '.') { 'K' } else { '.' }).collect()).collect() }
fn point(x: i32, y: i32) -> char { usize::try_from(y).ok().and_then(|y| CORPS.get(y)).and_then(|l| usize::try_from(x).ok().and_then(|x| l.as_bytes().get(x))).map_or('.', |c| *c as char) }

/// L'anneau de la manette, dans le style du reste.
pub fn viser(mut c: Commands, g: Res<Gravures>, mut neufs: Query<(Entity, &mut Node), Added<manette::Viseur>>) {
    for (e, mut n) in &mut neufs { (n.border, n.border_radius) = (UiRect::ZERO, BorderRadius::ZERO); c.entity(e).insert(image(&g.viseur, 13, 13).0); }
}

/// L'interface grandit avec l'image : un pixel de lettre fait toujours un gros pixel.
pub fn ajuster(mut g: ResMut<Gravures>, mut echelle: ResMut<UiScale>, fenetre: Single<&Window, With<PrimaryWindow>>, mut cadres: Query<&mut ImageNode>) {
    let grain = gros(&fenetre);
    let juste = grain / (PIXEL * fenetre.scale_factor());
    if echelle.0 != juste { echelle.0 = juste; }
    if g.grain != grain { g.grain = grain; for mut i in &mut cadres { if let NodeImageMode::Sliced(s) = &mut i.image_mode { s.max_corner_scale = grain; } } }
}

/// Des mots, coupés en morceaux d'une seule encre : ce qui se nomme avant un deux-points, touche ou personne, est en or.
fn dorer(mots: &str, encre: Color, court: usize) -> Vec<(String, Color)> {
    let mut v: Vec<(String, Color)> = vec![];
    let mut ecrire = |mots: &str, k: Color| match v.last_mut() { _ if mots.is_empty() => {}, Some(x) if x.1 == k => x.0.push_str(mots), _ => v.push((mots.into(), k)) };
    for bout in mots.split_inclusive("   ").flat_map(|b| b.split_inclusive("— ")) { match bout.find(" : ").filter(|&k| bout[..k].chars().count() < court) {
        Some(k) => { ecrire(&bout[..k], if encre == PALE { BRONZE } else { OR }); ecrire(&bout[k..], encre); }
        None => ecrire(bout, encre),
    } }
    v
}
/// Un texte entier : la première ligne en titre, sauf au journal, qui baisse la voix après une ligne vide.
fn enluminer(mots: &str, quoi: Ecrit) -> Vec<(String, Color)> {
    let (mut v, mut encre): (Vec<(String, Color)>, _) = (vec![], CREME);
    for (n, ligne) in mots.split_inclusive('\n').enumerate() {
        if ligne == "\n" && quoi == Ecrit::Journal { encre = PALE; }
        for (mots, k) in if n == 0 && quoi != Ecrit::Journal { vec![(ligne.into(), OR)] } else { dorer(ligne, encre, 24) } { match v.last_mut() { Some(x) if x.1 == k => x.0.push_str(&mots), _ => v.push((mots, k)) } }
    }
    v
}

/// Une question s'ouvre en bas : le journal lui laisse la place.
pub fn ceder(e: Res<ecrans::Ecran>, mut panneaux: Query<(&Panneau, &mut Node)>, mut avant: Local<bool>) {
    let demande = e.demande();
    if std::mem::replace(&mut *avant, demande) == demande { return; }
    for (_, mut n) in panneaux.iter_mut().filter(|x| *x.0 == Panneau::Journal) { n.display = if demande { Display::None } else { Display::Flex }; }
}

/// Chaque texte du rendu simple a son double, écrit à côté de lui.
pub fn copier(mut c: Commands, f: Res<Formes>, mut sources: Query<(Entity, &Ecrit, &Text, &ChildOf, &mut Node), Changed<Text>>, doubles: Query<(Entity, &Double)>) {
    for (e, quoi, t, parent, mut n) in &mut sources {
        let double = doubles.iter().find(|d| d.1.0 == e).map(|d| d.0).unwrap_or_else(|| { n.display = Display::None; c.spawn((Double(e), Text::default(), lettre(&f.police, 1.0), portee(), ChildOf(parent.parent()))).id() });
        c.entity(double).despawn_related::<Children>().with_children(|c| for (mots, k) in enluminer(&t.0, *quoi) { c.spawn((TextSpan(mots), lettre(&f.police, 1.0), TextColor(k))); });
    }
}

/// Les écrans où l'on choisit : leur cadre, leurs cases, leurs lettres.
pub fn habiller(mut c: Commands, f: Res<Formes>, g: Res<Gravures>, mut textes: Query<(Entity, &mut Text, &mut TextFont, &mut LineHeight, &mut TextColor), (Added<Text>, Without<Ecrit>, Without<Double>)>, mut cadres: Query<(Entity, &mut Node), (Added<ecrans::Cadre>, Without<ecrans::Place>)>,
    mut places: Query<(Entity, &mut Node), (Added<ecrans::Place>, Without<ecrans::Cadre>)>) {
    for (e, mut mots, mut police, mut ligne, mut encre) in &mut textes {
        let FontSize::Px(t) = police.font_size else { continue };
        if police.font_smoothing == FontSmoothing::None { continue; }
        (*police, *ligne) = lettre(&f.police, 1.0);
        // À l'encre sombre, on est sur du parchemin.
        if encre.0.to_linear().red < 0.3 { continue; }
        c.entity(e).insert(portee());
        if t > 20.0 { encre.0 = OR; }
        else if mots.0.chars().any(char::is_alphabetic) && !mots.0.chars().any(char::is_lowercase) { encre.0 = BRONZE; }
        // La touche qui fait un choix se voit d'abord.
        else if mots.0.split("   ").any(|b| b.find(" : ").is_some_and(|k| k < 3)) {
            let morceaux = dorer(&mots.0, encre.0, 3);
            mots.0.clear();
            c.entity(e).with_children(|c| for (mots, k) in morceaux { c.spawn((TextSpan(mots), lettre(&f.police, 1.0), TextColor(k))); });
        }
    }
    for (e, mut n) in &mut cadres {
        (n.border_radius, n.padding, n.row_gap) = (BorderRadius::ZERO, UiRect::axes(u(13), u(10)), u(2));
        let sous = c.spawn(Node { width: percent(100), align_items: AlignItems::Center, margin: UiRect::bottom(u(1)), ..default() }).with_children(|c| for n in [0, 1, 0] {
            let (i, taille) = if n == 0 { image(&g.filets[0], 1, 2) } else { image(&g.filets[1], 9, 7) };
            c.spawn((i, Node { flex_grow: 1.0 - n as f32, ..taille }));
        }).id();
        c.entity(e).remove::<BackgroundColor>().insert(cadre(&g.rubis, [8; 4], g.grain)).insert_children(1, &[sous]);
    }
    for (e, mut n) in &mut places { (n.border_radius, n.padding) = (BorderRadius::ZERO, UiRect::axes(u(6), u(2))); c.entity(e).insert(cadre(&g.cases[0], [3; 4], g.grain)); }
}

/// La case choisie, celle qu'on tient : le rendu simple les teint, nous changeons leur bois.
pub fn tenir(g: Res<Gravures>, mut places: Query<(&BackgroundColor, &mut ImageNode), (With<ecrans::Place>, Changed<BackgroundColor>)>) {
    for (fond, mut i) in &mut places { i.image = g.cases[if fond.0 == ecrans::teinte(true, false) { 2 } else if fond.0 == ecrans::teinte(false, true) { 1 } else { 0 }].clone(); }
}

/// Les textes du monde deviennent des pancartes, des poteaux, des noms.
pub fn etiqueter(mut c: Commands, p: Res<Partie>, f: Res<Formes>, g: Res<Gravures>, neufs: Query<(Entity, &Text2d, &TextFont, &Transform, &Anchor, Option<&Toit>, Has<Nom>, Has<Chiffre>), Added<Text2d>>) {
    let monte = |h: f32| h * METRE * super::HAUT / super::SOL;
    for (de, mots, police, ou, ancre, toit, nom, chiffre) in &neufs {
        let mots = mots.0.clone();
        let racine = |ecart: Vec2, ancre: Vec2| (Etiquette { de, ecart, ancre }, GlobalZIndex(-1), Visibility::Hidden, Node { position_type: PositionType::Absolute, flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() });
        let texte = |fois: f32, k: Color| (Text::new(mots.clone()), TextLayout::no_wrap(), lettre(if fois > 1.0 { &g.grande } else { &f.police }, fois), TextColor(k), portee());
        let planche = |i: &Handle<Image>, bords: [i32; 4], [g1, d, h, b]: [i32; 4]| (cadre(i, bords, g.grain), Node { padding: UiRect { left: u(g1), right: u(d), top: u(h), bottom: u(b) }, ..default() });
        if nom {
            c.spawn(racine(Vec2::Y * monte(2.35), Vec2::new(0.5, 1.0))).with_children(|c| {
                c.spawn(planche(&g.ombre, [2; 4], [3, 2, 0, 0])).with_child(texte(1.0, CREME));
                let (i, n) = image(&g.losange, 5, 5);
                c.spawn((i, Visibility::Hidden, Node { position_type: PositionType::Absolute, left: percent(50), bottom: u(2), margin: UiRect::left(u(-2)), ..n }));
            });
        } else if chiffre {
            let fort = matches!(police.font_size, FontSize::Px(t) if t > 30.0);
            c.spawn(racine(Vec2::Y * monte(1.6), Vec2::new(0.5, 0.5))).with_child(texte(if fort { 2.0 } else { 1.0 }, CREME));
        } else if toit.is_some() || *ancre == Anchor::CENTER {
            // Une enseigne se cloue au bas du toit, au-dessus de la porte ; un chantier plante la sienne au milieu.
            let ecart = toit.and_then(|t| p.b.plan.batiments.get(t.0)).map_or(0.0, |t| monte(super::batiments::dimensions(t).0 + 0.10) - t.zone.h as f32 / 2.0 * METRE);
            c.spawn(racine(Vec2::Y * ecart, Vec2::new(0.5, 1.0))).with_children(|c| { c.spawn(planche(&g.pancarte, [6, 6, 3, 4], [7, 6, 1, 3])).with_child(texte(1.0, PARCHEMIN)); });
        } else {
            // Au bord du plan, un poteau montre par où l'on sort.
            let v = ou.translation.truncate();
            let cote = v.x.abs() > v.y.abs();
            let x = if v.x > 0.0 { 1.0 } else { 0.0 };
            c.spawn(racine(Vec2::ZERO, Vec2::new(if cote { x } else { 0.0 }, 1.0))).with_children(|c| {
                if cote { c.spawn(planche(&g.fleches[(v.x > 0.0) as usize], if v.x > 0.0 { [4, 6, 1, 1] } else { [6, 4, 1, 1] }, if v.x > 0.0 { [8, 9, 1, 1] } else { [9, 7, 1, 1] })).with_child(texte(1.0, PARCHEMIN)); }
                else { c.spawn(planche(&g.pancarte, [6, 6, 3, 4], [7, 6, 1, 3])).with_child((Text::new(format!("{} {mots}", if v.y > 0.0 { "↑" } else { "↓" })), TextLayout::no_wrap(), lettre(&f.police, 1.0), TextColor(PARCHEMIN), portee())); }
                c.spawn(image(&g.poteau, 5, 11));
            });
        }
    }
}

/// Chaque étiquette suit ce qu'elle nomme, calée sur les pixels de la fenêtre. La nuit les éteint un peu.
pub fn suivre(mut c: Commands, p: Res<Partie>, echelle: Res<UiScale>, fenetre: Single<&Window, With<PrimaryWindow>>, cam: Single<(&Camera, &Transform), With<Vue>>, sources: Query<(&Transform, &InheritedVisibility, &TextColor, Option<&ChildOf>, Has<Nom>, Has<Chiffre>), With<Text2d>>,
    gens: Query<(&Transform, &Silhouette)>, survol: Res<Survol>,
    mut etiquettes: Query<(Entity, &Etiquette, &ComputedNode, &mut Node, &mut Visibility, &Children)>, mut encres: Query<&mut TextColor, Without<Text2d>>, mut bois: Query<(&mut ImageNode, &mut Visibility), Without<Etiquette>>, enfants: Query<&Children>,
    mut avant: Local<f32>, mut lus: Local<Vec<Entity>>) {
    let vue = GlobalTransform::from(*cam.1);
    let noir = (heure(&p).1 * 8.0).round() / 8.0;
    let change = std::mem::replace(&mut *avant, noir) != noir;
    let terne = |k: f32| 1.0 - k * noir;
    // Le coin d'une étiquette, en pixels de la fenêtre.
    let coin = |x: &Etiquette, ici: &Transform, taille: Vec2| {
        let o = cam.0.world_to_viewport(&vue, (ici.translation.truncate() + x.ecart).extend(0.0)).ok()?;
        (o.x > -200.0 && o.y > -40.0 && o.x < fenetre.width() + 200.0 && o.y < fenetre.height() + 60.0).then(|| (o * fenetre.scale_factor() - taille * x.ancre).round())
    };
    let ecriteaux: Vec<Rect> = etiquettes.iter().filter_map(|(_, x, t, ..)| {
        let (ici, vu, _, _, nom, chiffre) = sources.get(x.de).ok()?;
        coin(x, ici, t.size()).filter(|_| vu.get() && !nom && !chiffre).map(|o| Rect::from_corners(o, o + t.size()))
    }).collect();
    // Un nom passe au-dessus des écriteaux, et n'en recouvre pas un autre. D'abord celui qu'on mène ou qu'on montre, puis ceux qu'on lisait déjà, puis les plus proches ; des autres, on ne voit qu'un losange de leur couleur.
    let mut noms: Vec<(Entity, Rect, u8)> = etiquettes.iter().filter_map(|(e, x, t, ..)| {
        let (_, vu, _, parent, nom, _) = sources.get(x.de).ok()?;
        let (ici, s) = gens.get(parent?.parent()).ok()?;
        let mut o = coin(x, ici, t.size()).filter(|_| vu.get() && nom)?;
        for _ in 0..3 {
            let Some(r) = ecriteaux.iter().find(|r| !r.intersect(Rect::from_corners(o, o + t.size())).is_empty()) else { break };
            o.y = r.min.y - t.size().y - 2.0;
        }
        Some((e, Rect::from_corners(o, o + t.size()), if [Some(p.b.mene), p.choisi, survol.0].contains(&Some(s.qui)) { 0 } else { 2 - lus.contains(&e) as u8 }))
    }).collect();
    noms.sort_by(|a, b| a.2.cmp(&b.2).then(b.1.max.y.total_cmp(&a.1.max.y)));
    let mut pris: Vec<Rect> = vec![];
    lus.clear();
    for (e, r, _) in &noms { if pris.iter().all(|q| q.intersect(*r).is_empty()) { pris.push(*r); lus.push(*e); } }
    for (e, x, taille, mut n, mut v, dedans) in &mut etiquettes {
        let Ok((ici, vu, encre, parent, nom, chiffre)) = sources.get(x.de) else { c.entity(e).despawn(); continue };
        let ou = if nom { noms.iter().find(|n| n.0 == e).map(|n| n.1.min) } else { coin(x, parent.and_then(|q| gens.get(q.parent()).ok()).map_or(ici, |g| g.0), taille.size()) };
        // Tant qu'on ne connaît pas sa taille, on ne sait pas où la poser.
        v.set_if_neq(if vu.get() && ou.is_some() && taille.size().x > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(o) = ou.filter(|_| vu.get()) {
            let coin = o / fenetre.scale_factor() / echelle.0;
            if n.left != px(coin.x) { n.left = px(coin.x); }
            if n.top != px(coin.y) { n.top = px(coin.y); }
        }
        if nom && let [plaque, losange] = dedans[..] {
            let lu = lus.contains(&e);
            let gene = |r: &Rect| { let h = r.height() * 0.4; let la = Rect::from_center_size(Vec2::new(r.center().x, r.max.y - h), Vec2::splat(h)); pris.iter().any(|q| !q.intersect(la).is_empty()) };
            for (d, oui) in [(plaque, lu), (losange, !lu && !noms.iter().any(|n| n.0 == e && gene(&n.1)))] { if let Ok((_, mut v)) = bois.get_mut(d) { v.set_if_neq(if oui { Visibility::Inherited } else { Visibility::Hidden }); } }
            if let Ok((mut i, _)) = bois.get_mut(losange) && i.color != encre.0 { i.color = encre.0; }
        }
        if nom || chiffre {
            for t in dedans.iter().flat_map(|d| enfants.get(d).into_iter().flat_map(|d| d.iter()).chain([d])) { if let Ok(mut k) = encres.get_mut(t) && k.0 != encre.0 { k.0 = encre.0; } }
        } else if change || taille.size().x == 0.0 {
            for d in dedans.iter() { if let Ok((mut i, _)) = bois.get_mut(d) { i.color = Color::srgb(terne(0.42), terne(0.40), terne(0.24)); } }
        }
    }
}

/// Le petit corps se colore où l'on a mal, et le ciel du panneau suit celui du monde.
pub fn montrer(p: Res<Partie>, g: Res<Gravures>, mut membres: Query<(&Membre, &mut ImageNode), Without<Girouette>>, mut ciel: Single<&mut ImageNode, With<Girouette>>) {
    let sante = p.b.corps_de(p.b.mene).map(|c| &c.sante);
    for (m, mut i) in &mut membres {
        let part = sante.map_or(0.0, |s| s.vie(MEMBRES[m.0]) as f32 / MEMBRES[m.0].plein() as f32);
        let k = TONS[TONS.iter().position(|t| part >= t.0).unwrap_or(TONS.len() - 1)].1;
        let k = Color::srgb_u8((k >> 16) as u8, (k >> 8) as u8, k as u8);
        if i.color != k { i.color = k; }
    }
    let h = heure(&p).0;
    let n = match p.b.ciel() { Ciel::Pluie => 2, Ciel::Neige => 3, Ciel::Brouillard => 4, Ciel::Tempete => 5, _ if (5.5..7.5).contains(&h) || (18.5..20.5).contains(&h) => 6, _ if (7.5..18.5).contains(&h) => 0, _ => 1 };
    if ciel.image != g.ciels[n] { ciel.image = g.ciels[n].clone(); }
}
/// D'un membre sain à un membre perdu.
const TONS: [(f32, u32); 6] = [(0.90, 0x9fbf5e), (0.65, 0xd2c057), (0.40, 0xe09a40), (0.18, 0xd45a35), (0.01, 0xa3262e), (-1.0, 0x3c343f)];

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque dessin a ses lignes d'une seule largeur, et n'emploie que des encres connues.
    #[test]
    fn les_gravures_sont_droites() {
        let toutes = [super::super::frontispice::TITRE, super::super::frontispice::RINCEAU, FILET, RUBIS, PANCARTE, FLECHE, POTEAU, OMBRE, LOSANGE, TRAIT, JOYAU, VISEUR, GOUTTE, HALEINE, CURSEUR].into_iter().chain(CASES).chain(CIELS);
        for g in toutes { for l in g { assert_eq!(l.len(), g[0].len(), "« {l} »"); assert!(l.chars().all(|c| c == '.' || ENCRES.iter().any(|e| e.0 == c)), "« {l} »"); } }
        assert!(CORPS.iter().all(|l| l.len() == CORPS[0].len()));
    }

    #[test]
    fn les_touches_sont_en_or() {
        let v = enluminer("LES TOUCHES\n\nF : attaquer.   G : garde.\nUne maison vide s'achète.", Ecrit::Menu);
        let dit: Vec<_> = v.iter().map(|x| (x.0.as_str(), x.1 == OR)).collect();
        assert_eq!(dit, [("LES TOUCHES\n", true), ("\n", false), ("F", true), (" : attaquer.   ", false), ("G", true), (" : garde.\nUne maison vide s'achète.", false)]);
        assert_eq!(v.iter().map(|x| x.0.as_str()).collect::<String>().lines().count(), 4);
    }
}
