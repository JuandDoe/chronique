//! Ce qui arrive : flèches, sang, feux, peste. Chaque chose double celle du rendu simple, et part avec elle.

use super::{glaise::{avec, eclairer, rvb, sort, Glaise}, *};

/// Le double en volume d'une chose du rendu simple.
#[derive(Component)]
pub struct Double { de: Entity, quoi: Quoi }
#[derive(Clone, Copy, PartialEq)]
enum Quoi { Fleche, Tache, Eclat, Bateau, Rame, Sillage, Pose, Endroit, Tronc, Verre }
/// Une croix à la chaux sur cette porte ; la charrette en travers de la route.
#[derive(Component)]
pub struct Croix(pub usize);
#[derive(Component)]
pub struct Barriere;
/// La lueur du énième toit qui brûle.
#[derive(Component)]
pub struct Incendie(usize);

#[derive(Resource)]
pub struct Stock {
    ombres: [Handle<Mesh>; 3], trace: Handle<Mesh>, endroits: Vec<Handle<Mesh>>,
    fleche: Handle<Mesh>, sang: Vec<Handle<Mesh>>, cendre: Handle<Mesh>, eclat: Handle<Mesh>, croix: Handle<Mesh>, charrette: Handle<Mesh>, attelage: Handle<Mesh>, belier: Handle<Mesh>, tronc: Handle<Mesh>, echelle: Handle<Mesh>, verre: Handle<Mesh>,
    bateau: Handle<Mesh>, rame: Handle<Mesh>, sillage: Handle<Mesh>,
    fanions: [Handle<Mesh>; 2] }

pub fn preparer(mut c: Commands, mut mailles: ResMut<Assets<Mesh>>) {
    let mut f = Glaise::default();
    f.boite(Vec3::ZERO, Vec3::new(0.06, 0.06, 0.95), rvb(0x8f643d));
    f.boite(Vec3::Z * 0.50, Vec3::new(0.11, 0.09, 0.16), rvb(0xbdb7b0));
    f.boite(Vec3::Z * -0.40, Vec3::new(0.18, 0.04, 0.24), rvb(0xf4ecd8));
    // Une flaque irrégulière et ses gouttes, posées à plat.
    let mut flaque = |n: i32, c: [f32; 4]| {
        let mut g = Glaise::default();
        let v = |k: i32| { let a = k as f32 / 11.0 * std::f32::consts::TAU; let r = 0.30 + 0.20 * sort(k % 11, n, 1); Vec3::new(a.sin() * r, 0.0, a.cos() * r * 0.8) };
        for k in 0..11 { g.feuille(Vec3::ZERO, v(k), v(k + 1), Vec3::Y, [c; 3]); }
        for k in 0..5 { let a = sort(k, n, 2) * 6.3; let d = 0.55 + 0.35 * sort(k, n, 3); g.boite(Vec3::new(a.sin() * d, 0.0, a.cos() * d), Vec3::new(0.11, 0.01, 0.09), c); }
        mailles.add(g.maille())
    };
    let sang = (0..4).map(|n| flaque(n, rvb(0x7d2b24))).collect();
    let cendre = flaque(9, rvb(0x1b1824));
    // Des langues de feu en couronne, les plus hautes au milieu.
    let mut e = Glaise::default();
    for k in 0..15 { let (a, r) = (k as f32 * 2.4, 0.22 + 0.62 * (k as f32 / 15.0).sqrt()); e.langue(Vec3::new(a.sin() * r, 0.0, a.cos() * r), (10 + k % 3 * 2, 17 - k / 2 + k % 2 * 3), 6.0, sort(k, 1, 4)); }
    // La croix à la chaux, tracée en deux coups de brosse, et ce qui en a coulé.
    let mut x = Glaise::default();
    let chaux = avec(rvb(0xf4ecd8), 1.12);
    x.dessin(Vec3::new(0.0, 0.42, 0.10), (15, 20), |i, j| {
        let (d, m) = ((i - 7).abs(), (j * 14 + 7) / 17);
        let trait_ = j < 17 && ((i - m).abs() < 2 || (14 - i - m).abs() < 2);
        let coule = [(1, 19), (5, 14), (13, 20), (9, 13)].iter().any(|&(c, bas)| i == c && j > 9 && j < bas);
        if trait_ { Some(if (i + j * 3) % 11 == 0 && d > 1 { eclairer(chaux, 0.80) } else { chaux }) } else if coule { Some(eclairer(chaux, 0.86)) } else { None }
    });
    let [bateau, rame, sillage] = [passages::bateau(), passages::rame(), passages::sillage()].map(|g| mailles.add(g.maille()));
    let [attelage, belier, tronc, echelle, verre, charrette] = [passages::attelage(), passages::belier(), passages::tronc(), passages::echelle(), merveilles::eclat(), passages::charrette()].map(|g| mailles.add(g.maille()));
    c.insert_resource(Stock { ombres: [0, 1, 2].map(|n| mailles.add(passages::ombre(n).maille())), trace: mailles.add(passages::trace().maille()),
        endroits: (0..6).map(|n| mailles.add(merveilles::endroit(n).maille())).collect(),
        fanions: [false, true].map(|n| mailles.add(passages::fanion(n).maille())),
        bateau, rame, sillage, attelage, belier, tronc, echelle, verre, fleche: mailles.add(f.maille()), sang, cendre, eclat: mailles.add(e.maille()), croix: mailles.add(x.maille()), charrette });
    for n in 0..6 { c.spawn((Incendie(n), PointLight { color: Color::srgb(1.0, 0.55, 0.25), range: 34.0, intensity: 0.0, ..default() }, Transform::default(), Visibility::Hidden)); }
}

pub fn croiser(c: &mut Commands, s: &Stock, a: &Atelier, n: usize, porte: Transform) { c.spawn((Croix(n), Mesh3d(s.croix.clone()), MeshMaterial3d(a.solide.clone()), porte, Visibility::Hidden)); }
/// En travers de la route, un peu avant le bout du plan.
pub fn barrer(c: &mut Commands, s: &Stock, a: &Atelier, bout: Vec3) {
    let travers = if bout.x.abs() > bout.z.abs() { 1.75 } else { 0.2 };
    c.spawn((Barriere, Mesh3d(s.charrette.clone()), MeshMaterial3d(a.solide.clone()), Transform::from_translation(bout * 0.90).with_rotation(Quat::from_rotation_y(travers)), Visibility::Hidden));
}

/// Les grandes choses du rendu simple ne naissent qu'une fois, et se montrent quand il le faut : leur double aussi.
pub fn accompagner(mut c: Commands, s: Res<Stock>, a: Res<Atelier>, bateaux: Query<Entity, Added<mer::Bateau>>, rames: Query<Entity, Added<mer::Rame>>, sillages: Query<Entity, Added<mer::Sillage>>,
    charrettes: Query<Entity, Added<guilde::Charrette>>, beliers: Query<Entity, Added<murs::Belier>>, troncs: Query<Entity, Added<murs::Tronc>>,
    echelles: Query<Entity, Added<murs::Echelle>>, verres: Query<Entity, Added<verre::Eclat>>, fanions: Query<(Entity, &fanions::Fanion), Added<fanions::Fanion>>) {
    let mut poser = |de: Entity, quoi: Quoi, m: &Handle<Mesh>, lampes: &[(Vec3, Color, f32, f32)]| {
        c.spawn((Double { de, quoi }, Mesh3d(m.clone()), MeshMaterial3d(a.solide.clone()), Transform::default(), Visibility::Hidden)).with_children(|c| {
            for &(ou, color, intensity, range) in lampes { c.spawn((PointLight { color, intensity, range, ..default() }, Transform::from_translation(ou))); }
        });
    };
    // Ce qui luit éclaire autour : les deux lanternes de la charrette, et le froid des éclats.
    let lanternes = [-1.4, 1.4].map(|x| (Vec3::new(x, 1.8, 2.2), Color::srgb(1.0, 0.72, 0.42), 130_000.0, 11.0));
    let froid = [(Vec3::Y * 0.7, Color::srgb(0.45, 0.95, 0.90), 30_000.0, 5.0)];
    for e in &bateaux { poser(e, Quoi::Bateau, &s.bateau, &[]); }
    for e in &rames { poser(e, Quoi::Rame, &s.rame, &[]); }
    for e in &sillages { poser(e, Quoi::Sillage, &s.sillage, &[]); }
    for e in &charrettes { poser(e, Quoi::Pose, &s.attelage, &lanternes); }
    for (q, m) in [(beliers.iter().collect::<Vec<_>>(), &s.belier), (echelles.iter().collect(), &s.echelle)] { for e in q { poser(e, Quoi::Pose, m, &[]); } }
    for e in &troncs { poser(e, Quoi::Tronc, &s.tronc, &[]); }
    for e in &verres { poser(e, Quoi::Verre, &s.verre, &froid); }
    // Les gens se dessinent par-dessus le décor : un chiffon planté devant eux doit faire comme eux.
    for (e, f) in &fanions { c.spawn((Double { de: e, quoi: Quoi::Pose }, Mesh3d(s.fanions[f.1 as usize].clone()), MeshMaterial3d(a.gens.clone()), Transform::default(), Visibility::Hidden)); }
}

/// Double ce qui vient d'apparaître, retire ce qui n'est plus.
pub fn doubler(mut c: Commands, s: Res<Stock>, a: Res<Atelier>, fleches: Query<Entity, Added<tir::Trait>>, taches: Query<(Entity, &Tache), Added<Tache>>, eclats: Query<(Entity, &Transform), Added<Eclat>>, la: Query<(Entity, &Double)>, restent: Query<(), Or<(With<tir::Trait>,
    With<Tache>, With<Eclat>, With<mer::Bateau>, With<mer::Rame>, With<mer::Sillage>, With<guilde::Charrette>, With<murs::Belier>, With<murs::Tronc>, With<murs::Echelle>, With<verre::Eclat>, With<enquete::Trace>, With<ombres::Ombre>, With<lointain::Endroit>, With<fanions::Fanion>)>>,
    traces: Query<Entity, Added<enquete::Trace>>, morts: Query<Entity, Added<ombres::Ombre>>, endroits: Query<(Entity, &lointain::Endroit), Added<lointain::Endroit>>) {
    for (e, d) in &la { if !restent.contains(d.de) { c.entity(e).despawn(); } }
    let mut poser = |de: Entity, quoi: Quoi, m: &Handle<Mesh>, en: &Handle<Matiere>| c.spawn((Double { de, quoi }, Mesh3d(m.clone()), MeshMaterial3d(en.clone()), NotShadowCaster, Transform::default(), Visibility::Hidden)).id();
    for e in &fleches { poser(e, Quoi::Fleche, &s.fleche, &a.dedans); }
    // Ceux qui n'ont pas vécu ont la taille et le trait des vivants ; ils nous font face, et l'herbe bleuit autour d'eux.
    let pales: Vec<Entity> = morts.iter().enumerate().map(|(n, e)| poser(e, Quoi::Endroit, &s.ombres[[0, 1, 0, 2, 1][n % 5]], &a.gens)).collect();
    for (e, x) in &endroits { poser(e, Quoi::Endroit, &s.endroits[lointain::rang(x.0)], &a.solide); }
    let bougies: Vec<Entity> = traces.iter().map(|e| poser(e, Quoi::Pose, &s.trace, &a.dedans)).collect();
    for (e, t) in &taches { poser(e, Quoi::Tache, if t.0 { &s.sang[e.index_u32() as usize % 4] } else { &s.cendre }, &a.dedans); }
    let feux: Vec<Entity> = eclats.iter().map(|(e, _)| poser(e, Quoi::Eclat, &s.eclat, &a.dedans)).collect();
    for e in bougies { c.entity(e).with_children(|c| { c.spawn((PointLight { color: Color::srgb(1.0, 0.70, 0.38), range: 7.0, intensity: 60_000.0, ..default() }, Transform::from_xyz(0.74, 0.7, 0.32))); }); }
    for e in pales { c.entity(e).with_children(|c| { c.spawn((PointLight { color: Color::srgb(0.42, 0.62, 1.0), range: 5.0, intensity: 26_000.0, ..default() }, Transform::from_xyz(0.0, 1.2, 0.4))); }); }
    for e in feux { c.entity(e).insert(PointLight { color: Color::srgb(1.0, 0.62, 0.30), range: 26.0, intensity: 0.0, ..default() }); }
}

pub fn placer(p: Res<Partie>, mut doubles: Query<(&Double, &mut Transform, &mut Visibility, Option<&mut PointLight>)>, la: Query<(&Transform, &Visibility, Option<&Eclat>, Option<&mer::Rame>), Without<Double>>, parents: Query<&ChildOf>) {
    for (d, mut t, mut v, lampe) in &mut doubles {
        let Ok((s, vu, eclat, rame)) = la.get(d.de) else { continue };
        // Le tronc pend à son chariot, les rames et l'écume tiennent à la coque : ils vont où elle va.
        let porteur = matches!(d.quoi, Quoi::Tronc | Quoi::Rame | Quoi::Sillage).then(|| parents.get(d.de).ok().and_then(|p| la.get(p.parent()).ok())).flatten();
        v.set_if_neq(porteur.map(|p| *p.1).filter(|v| *v == Visibility::Hidden).unwrap_or(*vu));
        let (ou, tour) = gens::debout(&porteur.map_or(*s, |p| p.0.mul_transform(*s)));
        *t = match d.quoi {
            // En vol à hauteur d'homme ; plantée, la pointe en terre.
            Quoi::Fleche => { let plantee = s.translation.z < 9.0; Transform::from_translation(ou + Vec3::Y * if plantee { 0.28 } else { 1.5 }).with_rotation(Quat::from_rotation_y(tour) * Quat::from_rotation_x(if plantee { 0.85 } else { 0.0 })) }
            Quoi::Tache => Transform::from_translation(ou + Vec3::Y * (0.03 + s.translation.z.fract() * 0.1)).with_rotation(Quat::from_rotation_y(tour)).with_scale(Vec3::new(s.scale.x, 1.0, s.scale.x)),
            Quoi::Bateau => Transform::from_translation(ou + Vec3::Y * decor::niveau(&p.b.plan)).with_rotation(Quat::from_rotation_y(tour)),
            // La pale plonge, se lève, ou traîne sur l'eau.
            Quoi::Rame => Transform::from_translation(ou + Vec3::Y * (decor::niveau(&p.b.plan) + 0.62)).with_rotation(Quat::from_rotation_y(tour) * Quat::from_rotation_z(0.21 + 0.11 * rame.map_or(0.0, |r| r.1))),
            Quoi::Sillage => Transform::from_translation(ou + Vec3::Y * (decor::niveau(&p.b.plan) + 0.012)).with_rotation(Quat::from_rotation_y(tour)).with_scale(Vec3::new(s.scale.x, 1.0, s.scale.y)),
            Quoi::Pose | Quoi::Tronc => Transform::from_translation(ou).with_rotation(Quat::from_rotation_y(tour)),
            // Une grotte se montre toujours par sa bouche.
            Quoi::Endroit => Transform::from_translation(ou),
            Quoi::Verre => Transform::from_translation(ou).with_rotation(Quat::from_rotation_y(tour)).with_scale(Vec3::splat(s.scale.x)),
            Quoi::Eclat => { let k = eclat.map_or(0.0, |e| e.0.clamp(0.0, 0.8)); if let Some(mut l) = lampe { l.intensity = 2_500_000.0 * k; } Transform::from_translation(ou).with_scale(Vec3::new(1.0, 1.6, 1.0) * s.scale.x * (0.4 + 2.0 * k)) }
        };
    }
}

/// Les croix, les barrières, les toits qui noircissent, et la clarté des incendies.
pub fn marquer(p: Res<Partie>, a: Res<Atelier>, temps: Res<Time>, mut croix: Query<(&Croix, &mut Visibility)>, mut barrieres: Query<&mut Visibility, (With<Barriere>, Without<Croix>)>,
    mut hauts: Query<(&Haut, &mut MeshMaterial3d<Matiere>)>, mut lueurs: Query<(&Incendie, &mut PointLight, &mut Transform, &mut Visibility), (Without<Croix>, Without<Barriere>)>) {
    let montrer = |v: bool| if v { Visibility::Inherited } else { Visibility::Hidden };
    for (k, mut v) in &mut croix { v.set_if_neq(montrer(k.0 < p.b.plan.batiments.len() && !p.b.pieces.contains(&k.0) && p.b.marquee(k.0))); }
    for mut v in &mut barrieres { v.set_if_neq(montrer(p.b.barree())); }
    let vetir = |m: &mut Mut<MeshMaterial3d<Matiere>>, voulu: &Handle<Matiere>| if m.0 != *voulu { m.0 = voulu.clone(); };
    for (h, mut m) in &mut hauts { let f = p.b.brasiers.iter().find(|f| f.toit == h.0).map_or(0, |f| f.force); vetir(&mut m, if f > 550 { &a.charbon } else if f > 200 { &a.roussi } else { &a.solide }); }
    let s = (temps.elapsed_secs() * 10.0).floor();
    for (n, mut l, mut t, mut v) in &mut lueurs {
        let feu = p.b.brasiers.get(n.0).and_then(|f| p.b.plan.batiments.get(f.toit).map(|b| (f.force, b.zone)));
        v.set_if_neq(montrer(feu.is_some()));
        if let Some((force, z)) = feu { l.intensity = 9_000.0 * force as f32 * (1.0 + 0.12 * (s * 1.7).sin()); t.translation = decor::lieu(z.x as f32 + z.l as f32 / 2.0, z.y as f32 + z.h as f32 / 2.0) + Vec3::Y * 7.0; }
    }
}
