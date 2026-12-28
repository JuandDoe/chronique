//! Les gens et les bêtes, à l'écran. On ne décide rien ici : place, regard, gestes viennent des silhouettes que le rendu simple tient déjà à jour.
//!
//! Chacun n'est qu'une image, celle de la pose qu'il tient, peinte par `corps.rs` ou `betail.rs` la première fois qu'on le voit ainsi. Elle tombe toujours juste sur la grille des gros pixels.

use super::{betail::{self, Bete, Sorte}, corps::{self, Geste, Mise, Outil, Pose, Tenue, TEINTURES}, glaise::{meler, rvb, sort, Glaise, Teinte, PX}, toile::Toile, *};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const PEAUX: [Teinte; 4] = [rvb(0xecbd96), rvb(0xd9a074), rvb(0xb07a52), rvb(0x82553a)];
pub const CHEVEUX: [Teinte; 6] = [rvb(0x33231f), rvb(0x54321f), rvb(0x7a4824), rvb(0xb47c36), rvb(0xd9ae5c), rvb(0x9c4622)];

/// Ce qu'on peint : quelqu'un, ou une bête.
pub enum Sujet { Quelquun(Box<Mise>), Bete(Bete) }
impl Sujet { fn peindre(&self, p: &Pose) -> Toile { match self { Sujet::Quelquun(k) => corps::peindre(k, p), Sujet::Bete(k) => betail::peindre(k, p) } } }
/// Combien de poses on garde sous la main pour chacun : de quoi marcher dans cinq directions.
const GARDEES: usize = 44;

/// Ce qui double une silhouette ; `pas` compte les tours de jambes quand elle avance.
#[derive(Component)]
pub struct Pantin { de: Entity, pas: f32, ici: Vec2, quoi: Sujet, montre: Option<Pose>, vues: HashMap<Pose, (Handle<Mesh>, u32)>, compte: u32 }
/// L'image ; l'ombre qu'on a sous les pieds, même quand le soleil est caché ; et une masse que seul le soleil voit, pour l'ombre qu'on jette.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Part { Image, Pied, Masse }
/// Ce que voit le soleil, et pas nous.
pub const COULISSE: usize = 5;

#[derive(Resource)]
pub struct Rayon { pied: Handle<Mesh>, quelquun: Handle<Mesh>, bete: Handle<Mesh> }

/// Les couleurs des habits, un peu passées : le soleil d'ici est plus fort que celui du rendu simple.
pub fn teinte(c: Color) -> Teinte { let s = c.to_srgba(); let g = 0.3 * s.red + 0.6 * s.green + 0.1 * s.blue; let k = |v: f32| (g + (v - g) * 0.86) * 0.88; [k(s.red), k(s.green), k(s.blue), 1.0] }

pub fn ranger(mut c: Commands, mut mailles: ResMut<Assets<Mesh>>) {
    let mut pied = Glaise::default();
    for (n, r) in [0.46, 0.34].into_iter().enumerate() { let v = |k: i32| { let a = k as f32 / 16.0 * TAU; Vec3::new(a.sin() * r, 0.004 * n as f32, a.cos() * r * 0.86) }; for k in 0..16 { pied.feuille(Vec3::Y * 0.004 * n as f32, v(k), v(k + 1), Vec3::Y, [rvb(0xcbc0d2); 3]); } }
    // Deux jambes, un buste, deux bras, une tête : assez pour l'ombre du soir.
    let mut q = Glaise::default();
    let c1 = rvb(0xffffff);
    for x in [-0.15, 0.15] { q.fut(Vec3::X * x, 0.12, 0.16, 0.95, 6, c1); q.fut(Vec3::new(x * 2.7, 0.72, 0.0), 0.09, 0.12, 0.78, 6, c1); }
    q.fut_ovale(Vec3::Y * 0.55, Vec2::new(0.38, 0.30), Vec2::new(0.25, 0.20), 0.45, 8, c1);
    q.fut_ovale(Vec3::Y * 0.95, Vec2::new(0.27, 0.22), Vec2::new(0.34, 0.24), 0.62, 8, c1);
    q.boule(Vec3::Y * 1.92, Vec3::splat(0.35), c1);
    // Une bête d'un mètre de long, qu'on étire à ses mesures.
    let mut b = Glaise::default();
    b.boule(Vec3::Y * 0.72, Vec3::new(0.42, 0.26, 0.46), c1);
    b.boule(Vec3::new(0.0, 1.0, 0.56), Vec3::new(0.22, 0.20, 0.20), c1);
    for x in [-0.22, 0.22] { for z in [-0.32, 0.32] { b.fut(Vec3::new(x, 0.0, z), 0.07, 0.11, 0.62, 5, c1); } }
    let mut poser = |g: Glaise| mailles.add(g.maille());
    c.insert_resource(Rayon { pied: poser(pied), quelquun: poser(q), bete: poser(b) });
}

/// Un pantin tout neuf : ses trois parts, encore cachées. `ombre` : les blêmes n'en ont pas.
fn eveiller(c: &mut Commands, a: &Atelier, r: &Rayon, de: Entity, quoi: Sujet, graine: f32, ombre: bool) {
    let masse = if matches!(quoi, Sujet::Quelquun(_)) { r.quelquun.clone() } else { r.bete.clone() };
    c.spawn((Pantin { de, pas: graine, ici: Vec2::ZERO, quoi, montre: None, vues: HashMap::default(), compte: 0 }, Transform::default(), Visibility::Hidden)).with_children(|c| {
        c.spawn((Part::Image, Mesh3d(r.pied.clone()), MeshMaterial3d(a.gens.clone()), NotShadowCaster, NoFrustumCulling, Transform::default(), Visibility::Hidden));
        c.spawn((Part::Pied, Mesh3d(r.pied.clone()), MeshMaterial3d(a.ombre.clone()), NotShadowCaster, Transform::default()));
        if ombre { c.spawn((Part::Masse, Mesh3d(masse), MeshMaterial3d(a.gens.clone()), RenderLayers::layer(COULISSE), Transform::default())); }
    });
}

/// Comment est mis quelqu'un, d'après ce qu'il est. `moi` : celui qu'on mène s'habille toujours pareil, pour qu'on le retrouve.
pub fn mise(w: &Monde, qui: Pid, moi: Option<Pid>, maisons: &[Color], hiver: bool, armure: [Armure; 4]) -> Mise {
    let q = &w.personnes[qui];
    let ans = w.poids_des_ans(qui) + (qui % 7) as i32;
    let garde = w.est_garde(qui) || q.metier == Metier::Chevalier && q.maison.is_none();
    let masque = w.masque_de(qui).map(|m| m.tenue);
    let (pelerin, vielle) = (masque == Some(super::Tenue::Pelerin) || w.pelerins.iter().any(|k| k.qui == qui), w.est_menestrel(qui));
    let habit = teinte(silhouettes::habit(w, qui, moi.unwrap_or(Pid::MAX), maisons));
    // Au village, chacun a sa laine : la couleur du métier, passée dans une teinture.
    let commun = moi != Some(qui) && !garde && !pelerin && !vielle && masque.is_none() && q.maison.is_none() && matches!(q.metier, Metier::Paysan | Metier::Artisan);
    Mise {
        habit: if commun { meler(habit, TEINTURES[(sort(qui as i32, 3, 70) * 5.99) as usize], 0.78) } else { habit }, peau: PEAUX[qui % 4],
        poil: match ans { ..=47 => CHEVEUX[qui * 7 % 6], 48..=60 => rvb(0x9a9592), _ => rvb(0xe0dbd2) },
        metier: q.metier, femme: q.sexe == Sexe::F, noble: q.maison.is_some() && masque.is_none(), garde, robe: q.sexe == Sexe::F && !garde || q.metier == Metier::Pretre,
        pelerin, barbe: q.sexe == Sexe::H && w.age(qui) > 24 && qui % 5 < 3, balafre: q.balafres[0], ans: qui as i32, age: w.age(qui),
        canne: w.declin(qui) >= 18, vielle, hiver, manteau: hiver && q.manteau && !garde && q.maison.is_none(), echarpe: w.employeur(qui).and_then(|m| maisons.get(m)).map(|c| teinte(*c)), armure,
    }
}

/// Chaque silhouette a son pantin, refait avec elle : changer d'habit ou vieillir se voit aussitôt.
pub fn dresser(mut c: Commands, p: Res<Partie>, f: Res<Formes>, a: Res<Atelier>, r: Res<Rayon>, neuves: Query<(Entity, &Silhouette), Added<Silhouette>>, pantins: Query<(Entity, &Pantin)>,
    la: Query<(), Or<(With<Silhouette>, With<betes::Fauve>, With<animaux::Bestial>, With<Mule>, With<basse_cour::Volaille>)>>) {
    for (e, k) in &pantins { if !la.contains(k.de) { c.entity(e).despawn(); } }
    let hiver = saison::Saison::de(&p.b).hiver();
    for (de, s) in &neuves { eveiller(&mut c, &a, &r, de, Sujet::Quelquun(Box::new(mise(&p.b.w, s.qui, Some(p.b.moi), &f.maisons, hiver, silhouettes::armure(&p.b, s.qui)))), s.qui as f32 * 0.37, true); }
}

pub fn lacher(mut c: Commands, p: Res<Partie>, a: Res<Atelier>, r: Res<Rayon>, fauves: Query<(Entity, &betes::Fauve), Added<betes::Fauve>>,
    betail: Query<(Entity, &animaux::Bestial), Added<animaux::Bestial>>, mule: Query<Entity, Added<Mule>>, cour: Query<(Entity, &basse_cour::Volaille), Added<basse_cour::Volaille>>) {
    let mut neuves = vec![];
    for (e, k) in &fauves {
        if let Some(b) = p.b.betes.iter().find(|b| b.id == k.id) { neuves.push((e, Bete::de(match b.espece { Espece::Loup => Sorte::Loup, Espece::Ours => Sorte::Ours, Espece::Cerf => Sorte::Cerf(b.id % 2 == 0), Espece::Bleme => Sorte::Bleme }))); }
    }
    for (e, k) in &betail {
        let q = &p.b.w.animaux[k.animal];
        let (poil, crin) = [(rvb(0x8a5232), rvb(0x2f211c)), (rvb(0x4a434c), rvb(0x26212c)), (rvb(0xa8a6a6), rvb(0x5e5e66)), (rvb(0xb86e36), rvb(0xe0bd7a)), (rvb(0xe4dccc), rvb(0xb0a290))][q.robe as usize % 5];
        neuves.push((e, Bete::de(if q.espece == Betail::Cheval { Sorte::Cheval } else { Sorte::Chien }).robe(poil, crin)));
    }
    for e in &mule { neuves.push((e, Bete::de(Sorte::Mule))); }
    for (e, k) in &cour {
        use basse_cour::Plume;
        neuves.push((e, match k.sorte { Plume::Cochon => Bete::de(Sorte::Cochon), Plume::Rousse => Bete::de(Sorte::Poule), Plume::Blanche => Bete::de(Sorte::Poule).robe(rvb(0xe8e0d0), rvb(0xc4b8a8)), Plume::Noire => Bete::de(Sorte::Poule).robe(rvb(0x4a4450), rvb(0x2f2c3a)) }));
    }
    for (e, k) in neuves { eveiller(&mut c, &a, &r, e, Sujet::Bete(k), 0.0, k.sorte != Sorte::Bleme); }
}

/// D'une silhouette à plat au monde : sa place, et vers où elle regarde.
pub fn debout(t: &Transform) -> (Vec3, f32) {
    let v = t.rotation * Vec3::Y;
    (Vec3::new(t.translation.x, 0.0, -t.translation.y) / METRE, v.x.atan2(-v.y))
}
/// Un des seize côtés d'où l'on voit quelqu'un.
fn cote(tour: f32) -> u8 { (tour / TAU * 16.0).round().rem_euclid(16.0) as u8 }
/// Pose une image juste sur la grille : ses pixels sont alors ceux du tableau, un pour un.
pub fn caler(v: Vec3) -> Vec3 {
    let haut = ((v.y * HAUT - v.z * SOL) / PX).round() * PX;
    Vec3::new(((v.x / PX - 0.5).round() + 0.5) * PX, v.y, (v.y * HAUT - haut) / SOL)
}
/// Où en est un coup, d'après l'angle que lui donne le rendu simple : il part de derrière l'épaule, et finit bras tendu.
fn coup(angle: f32) -> Geste { if (angle + 0.5).abs() < 1e-3 { Geste::Tient } else { Geste::Frappe((((angle + 1.3) / 2.4).max(0.0).sqrt() * 7.0).round() as u8) } }

/// Ce que tient et fait quelqu'un, et de combien il est au-dessus du sol.
struct Scene { pose: Pose, haut: f32, pied: bool, tour: f32, couche: f32, ou: Vec3 }

pub fn animer(
    p: Res<Partie>, poids: Res<crate::poids::Poids>, temps: Res<Time>, a: Res<Atelier>, mut pantins: Query<(&mut Pantin, &mut Visibility, &Children), Without<Part>>,
    silhouettes: Query<(&Transform, &Visibility, Option<&Silhouette>, Option<&Children>, Option<&basse_cour::Volaille>), (Without<Pantin>, Without<Part>)>, pieces: Query<(&Piece, &Transform, &Visibility), (Without<Pantin>, Without<Part>)>,
    plaies: Query<&Visibility, (Or<(With<betes::Plaie>, With<animaux::Meurtri>)>, Without<Pantin>, Without<Part>)>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility, &mut MeshMaterial3d<Matiere>, &mut Mesh3d), Without<Pantin>>, mut mailles: ResMut<Assets<Mesh>>, vue: Single<(&Transform, &Projection), (With<Vue>, Without<Part>)>,
    fenetre: Single<&Window, With<PrimaryWindow>>,
) {
    let dt = temps.delta_secs();
    let montrer = |v: bool| if v { Visibility::Inherited } else { Visibility::Hidden };
    let Projection::Orthographic(o) = vue.1 else { return };
    // Hors de l'image, à quelques pas près, on ne peint rien.
    let (centre, demi) = (Vec2::new(vue.0.translation.x, -vue.0.translation.y) / METRE, Vec2::new(fenetre.width(), fenetre.height() / SOL) * o.scale / METRE / 2.0 + Vec2::new(2.0, 4.0));
    for (mut k, mut v, enfants) in &mut pantins {
        let Ok((s, vu, qui, morceaux, volaille)) = silhouettes.get(k.de) else { continue };
        let (mut ou, tour) = debout(s);
        if let Some(h) = volaille { ou = decor::lieu(h.ou.x, h.ou.y); }
        // À gué, on a de l'eau aux chevilles.
        if p.b.plan.sol(((ou.x + COTE as f32 / 2.0).floor() as i32, (ou.z + COTE as f32 / 2.0).floor() as i32)) == chronique::bulle::plan::Sol::Gue { ou.y -= 0.24; }
        let ici = Vec2::new(ou.x, ou.z);
        let bouge = ici.distance(k.ici);
        let peint = *vu != Visibility::Hidden && (ici - centre).abs().cmple(demi).all();
        k.ici = ici;
        v.set_if_neq(montrer(peint));
        if !peint { continue; }
        // En accéléré, on ne court pas pour autant.
        let vite = if dt > 0.0 && bouge < 3.0 { bouge / dt / VITESSES[p.vitesse] as f32 } else { 0.0 };
        let morceaux = morceaux.map(|m| m.iter().collect::<Vec<_>>()).unwrap_or_default();
        let morceau = |m: Piece| morceaux.iter().find_map(|e| pieces.get(*e).ok().filter(|(k, _, v)| **k == m && **v == Visibility::Inherited).map(|(_, t, _)| *t));
        let blesse = morceau(Piece::Douleur).is_some() || morceaux.iter().any(|e| plaies.get(*e).is_ok_and(|v| *v == Visibility::Inherited));
        let graine = k.de.index_u32() as f32;
        let souffle = (((temps.elapsed_secs() * 0.42 + graine * 0.37).fract() < 0.42) as u8) * 4;
        let bete = if let Sujet::Bete(b) = k.quoi { Some(b) } else { None };
        let scene = match bete {
            Some(b) => {
                let mort = volaille.is_none() && !matches!(b.sorte, Sorte::Mule) && s.translation.z < 9.0;
                let allure = if vite < 0.12 { 0 } else if vite > if matches!(b.sorte, Sorte::Cheval | Sorte::Mule) { 4.2 } else if volaille.is_some() { 9.0 } else { 2.8 } { 2 } else { 1 };
                k.pas = (k.pas + bouge.min(1.0) / b.foulee(allure).max(0.2)).fract();
                let k_ = volaille.map_or(tour, |h| h.vers + PI);
                let pas = if allure == 0 { souffle } else { (k.pas * 8.0) as u8 };
                let pose = Pose { cote: cote(k_), tenue: if mort { Tenue::Tombe(5) } else { Tenue::Debout }, pas, allure, penche: volaille.is_some_and(|h| h.picore) as i8, seaux: p.b.commerce.charge() > 0 && b.sorte == Sorte::Mule, ..default() };
                Scene { pose, haut: 0.0, pied: true, tour: k_, couche: mort as i32 as f32, ou }
            }
            None => {
                let Some(qui) = qui.map(|s| s.qui) else { continue };
                // Un pas de marche, une foulée de course : les pieds ne glissent pas.
                let allure = if vite < 0.15 { 0 } else if vite > 2.75 { 2 } else { 1 };
                k.pas = (k.pas + bouge.min(1.0) / if allure == 2 { 2.15 } else { 1.36 }).fract();
                jouer(&p, &poids, &temps, qui, k.pas, allure, souffle, graine, ou, tour, &morceau)
            }
        };
        let echelle = match &k.quoi { Sujet::Quelquun(m) => 1.18 * (0.55 + 0.45 * (m.age.min(17) as f32 / 17.0)), _ => 1.0 };
        let place = match &k.quoi { Sujet::Bete(b) => b.place(), _ => Vec2::ONE };
        let image = if k.montre == Some(scene.pose) { None } else { Some(k.vue(scene.pose, &mut mailles)) };
        for e in enfants.iter() {
            let Ok((part, mut mt, mut mv, mut mm, mut maille)) = parts.get_mut(e) else { continue };
            match part {
                Part::Image => {
                    mv.set_if_neq(Visibility::Inherited);
                    if let Some(i) = &image { maille.0 = i.clone(); }
                    let peau = if blesse { &a.rouge } else if bete.is_some_and(|b| b.sorte == Sorte::Bleme) { &a.pale } else { &a.gens };
                    if mm.0 != *peau { mm.0 = peau.clone(); }
                    mt.set_if_neq(Transform::from_translation(caler(scene.ou + Vec3::Y * scene.haut)));
                }
                Part::Pied => {
                    mv.set_if_neq(montrer(scene.pied));
                    // Couché, on couvre plus de terre.
                    let large = if place == Vec2::ONE { Vec3::new(1.0, 1.0, 1.0 + 1.4 * scene.couche) } else { Vec3::new(place.x * (1.0 + scene.couche) * 1.15, 1.0, place.y * 1.05) };
                    *mt = Transform::from_translation(scene.ou + Vec3::Y * 0.03).with_rotation(Quat::from_rotation_y(scene.tour)).with_scale(large);
                }
                Part::Masse => {
                    mv.set_if_neq(montrer(scene.pose.tenue != Tenue::Nage && scene.pose.tenue != Tenue::Lit));
                    let etire = if place == Vec2::ONE { Vec3::splat(echelle) } else { Vec3::new(place.x, place.y * 0.72, place.y * 0.78) };
                    let chute = if place == Vec2::ONE { Quat::from_rotation_x(-FRAC_PI_2 * scene.couche) } else { Quat::from_rotation_z(1.4 * scene.couche) };
                    *mt = Transform::from_translation(scene.ou + Vec3::Y * (scene.haut + 0.22 * scene.couche) + Quat::from_rotation_y(scene.tour) * Vec3::Z * if place == Vec2::ONE { scene.couche * echelle } else { 0.0 }).with_rotation(Quat::from_rotation_y(scene.tour) * chute).with_scale(etire);
                }
            }
        }
    }
}

/// Ce que quelqu'un est en train de faire, d'après sa silhouette.
#[allow(clippy::too_many_arguments)]
fn jouer(p: &Partie, poids: &crate::poids::Poids, temps: &Time, qui: Pid, pas: f32, allure: u8, souffle: u8, graine: f32, ou: Vec3, tour: f32, morceau: &impl Fn(Piece) -> Option<Transform>) -> Scene {
    let q = &p.b.w.personnes[qui];
    let corps = p.b.corps_de(qui);
    let couche = morceau(Piece::Jambes).is_some();
    let selle = p.b.troupeau.iter().find(|b| b.monte && b.maitre == qui).map(|b| Bete::de(if p.b.w.animaux[b.animal].espece == Betail::Cheval { Sorte::Cheval } else { Sorte::Mule }).selle());
    let case = corps.map(|c| (c.x.div_euclid(CASE), c.y.div_euclid(CASE)));
    // Au lit : la case, et vers où est l'oreiller.
    let lit = case.and_then(|c| p.b.plan.dans(c).and_then(|b| p.b.plan.batiments[b].piece.as_ref()).filter(|b| b.lits.contains(&c)).map(|b| (c, b.vers)));
    let nage = p.b.dans_l_eau(qui);
    let porte = p.b.porteur(qui).is_some();
    let etat = poids.de(qui);
    // On tombe en quelques images, pas en glissant.
    let chute = (etat.chute * 5.0).round();
    if let Some((c, vers)) = lit.filter(|_| couche && chute > 4.0 && !porte) {
        // Il n'a que la tête hors des draps.
        let la = decor::lieu(c.0 as f32 + 0.5 + 0.20 * vers.0 as f32, c.1 as f32 + 0.5 + 0.20 * vers.1 as f32);
        let vers = (-vers.0 as f32).atan2(-vers.1 as f32);
        return Scene { pose: Pose { cote: cote(vers), tenue: Tenue::Lit, ..default() }, haut: 0.60 + (souffle / 4) as f32 * 0.03, pied: false, tour: vers, couche: 0.0, ou: la };
    }
    let mut pose = Pose { cote: cote(tour), pas: if allure == 0 { souffle } else { (pas * 8.0) as u8 }, allure, ..default() };
    // Bras droit, bras gauche, jambe droite, jambe gauche : la chronique compte la gauche d'abord.
    pose.membres = [1, 0, 3, 2].map(|n| match q.membres[n] { Moignon::Entier => 0, Moignon::Remplace => 1, _ => 2 });
    if couche && !nage {
        let n = (chute as u8).max(1);
        return Scene { pose: Pose { pas: 0, allure: 0, tenue: super::corps::Tenue::Tombe(n), ..pose }, haut: if porte { 1.25 } else if lit.is_some() { 0.55 } else { 0.0 }, pied: !porte && lit.is_none(), tour, couche: n as f32 / 5.0, ou };
    }
    // L'arme et le geste : le rendu simple sait déjà où en est le coup.
    let angle = |m: Piece| morceau(m).map(|t| t.rotation.to_euler(EulerRot::ZYX).0);
    let (arme, poing) = (angle(Piece::Arme), angle(Piece::Poing));
    let (tend, dehors) = (p.b.vise(qui), corps.is_some_and(|c| c.dedans.is_none()));
    let garde = corps.is_some_and(|c| c.garde);
    pose.arme = arme.and(corps).and_then(|c| Outil::de(p.b.outil(c).filter(|_| allure == 0).unwrap_or(c.arme))).map(|o| (o, morceau(Piece::Garde).is_some()));
    pose.jet = Some(q.jet).filter(|j| *j != Jet::Rien && dehors && !nage);
    pose.seaux = morceau(Piece::Seau).is_some();
    pose.penche = if p.b.titube(qui) { -2 } else { (etat.penche * 3.0).round() as i8 };
    // Un clin d'œil de temps en temps, chacun à son heure.
    pose.cligne = ((temps.elapsed_secs() + graine * 1.7) % 4.3) < 0.13;
    (pose.droit, pose.gauche) = if nage { let h = (temps.elapsed_secs() * 2.2).fract() < 0.5; pose.tenue = Tenue::Nage; (Geste::Nage(h), Geste::Nage(!h)) } else if tend { (Geste::Tire, Geste::Vise) } else {
        let vif = arme.or(poing).map(coup);
        let droit = match vif { Some(Geste::Tient) if garde || arme.is_none() => Geste::Pare, Some(g) => g, None if selle.is_some() => Geste::Rene, None => Geste::Balance };
        (droit, if selle.is_some() { Geste::Rene } else if garde || arme.is_none() && poing.is_some() { Geste::Pare } else { Geste::Balance })
    };
    if selle.is_some() { (pose.tenue, pose.pas, pose.allure) = (Tenue::Selle, 0, 0); }
    Scene { pose, haut: if nage { -1.55 } else { selle.unwrap_or(0.0) }, pied: !nage && selle.is_none(), tour, couche: 0.0, ou }
}

impl Pantin {
    /// L'image de cette pose : peinte la première fois, gardée ensuite. On oublie celles qui n'ont pas servi depuis longtemps.
    fn vue(&mut self, p: Pose, mailles: &mut Assets<Mesh>) -> Handle<Mesh> {
        self.compte += 1;
        self.montre = Some(p);
        if self.vues.len() >= GARDEES && !self.vues.contains_key(&p) {
            let mut ages: Vec<u32> = self.vues.values().map(|v| v.1).collect();
            ages.sort_unstable();
            let seuil = ages[GARDEES / 2];
            self.vues.retain(|_, v| v.1 > seuil);
        }
        let (compte, quoi) = (self.compte, &self.quoi);
        let v = self.vues.entry(p).or_insert_with(|| (mailles.add(quoi.peindre(&p).maille()), 0));
        v.1 = compte;
        v.0.clone()
    }
}
