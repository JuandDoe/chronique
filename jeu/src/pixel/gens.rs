//! Les gens et les bêtes en volume. On ne décide rien ici : place, regard, gestes viennent des silhouettes que le rendu simple tient déjà à jour.

use super::{glaise::{eclairer, avec, rvb, Glaise, Teinte}, *};

const PEAUX: [Teinte; 4] = [rvb(0xc99b78), rvb(0xb98862), rvb(0x9a6d4c), rvb(0x744d35)];
const CHEVEUX: [Teinte; 6] = [rvb(0x2a1c16), rvb(0x4a2f1c), rvb(0x6b4424), rvb(0x96662f), rvb(0xb98a4a), rvb(0x7a3a1c)];

/// Ce qui double une silhouette ; `pas` avance quand elle marche.
#[derive(Component)]
pub struct Pantin { de: Entity, pas: f32, ici: Vec2 }
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Membre { Corps, Tete, Bras(f32), Jambe(f32), Arme(usize), Bois(f32, bool), Arc, Arbalete, Seau, Ballots }

/// Ce que tout le monde porte pareil : modelé une fois, partagé ensuite.
#[derive(Resource)]
pub struct Rayon { armes: [Handle<Mesh>; 7], bras: Handle<Mesh>, jambe: Handle<Mesh>, arc: Handle<Mesh>, arbalete: Handle<Mesh>, seau: Handle<Mesh>, ballots: Handle<Mesh> }

/// Les couleurs des habits, un peu passées : le soleil d'ici est plus fort que celui du rendu simple.
pub fn teinte(c: Color) -> Teinte { let s = c.to_srgba(); let g = 0.3 * s.red + 0.6 * s.green + 0.1 * s.blue; let k = |v: f32| (g + (v - g) * 0.74) * 0.80; [k(s.red), k(s.green), k(s.blue), 1.0] }

struct Mise { habit: Teinte, peau: Teinte, poil: Teinte, metier: Metier, femme: bool, noble: bool, garde: bool, robe: bool, pelerin: bool, barbe: bool, balafre: bool, ans: i32, canne: bool, vielle: bool, echarpe: Option<Teinte>,
    /// Torse, tête, bras, jambes.
    armure: [Armure; 4] }

/// Le gilet, ou la cotte et ses rangs d'anneaux.
fn plastron(g: &mut Glaise, a: Armure) {
    let t = if a == Armure::Mailles { rvb(0x7f7b82) } else { rvb(0x724b30) };
    g.fut_ovale(Vec3::Y * 0.80, Vec2::new(0.40, 0.34), Vec2::new(0.31, 0.26), 0.24, 9, eclairer(t, 0.85));
    g.fut_ovale(Vec3::Y * 1.02, Vec2::new(0.31, 0.26), Vec2::new(0.38, 0.27), 0.40, 9, t);
    for x in [-0.36, 0.36] { g.boule(Vec3::new(x, 1.42, 0.0), Vec3::new(0.17, 0.12, 0.17), eclairer(t, 1.1)); }
    if a == Armure::Mailles { for r in 0..4 { g.fut_ovale(Vec3::Y * (0.86 + 0.15 * r as f32), Vec2::new(0.395, 0.325), Vec2::new(0.395, 0.325), 0.035, 9, rvb(0xbdb7b0)); } }
}

fn modeler(k: &Mise) -> [Mesh; 4] {
    let sombre = eclairer(k.habit, 0.62);
    let (cuir, fer) = (rvb(0x4d3122), rvb(0xa8a29e));
    let mut c = Glaise::default();
    if k.armure[0] != Armure::Rien { plastron(&mut c, k.armure[0]); }
    if k.robe {
        c.fut_ovale(Vec3::Y * 0.12, Vec2::new(0.46, 0.40), Vec2::new(0.27, 0.22), 0.92, 9, k.habit);
        c.fut_ovale(Vec3::Y * 0.10, Vec2::new(0.48, 0.42), Vec2::new(0.45, 0.39), 0.14, 9, sombre);
    } else {
        c.fut_ovale(Vec3::Y * 0.66, Vec2::new(0.38, 0.32), Vec2::new(0.28, 0.22), 0.38, 9, k.habit);
        c.fut_ovale(Vec3::Y * 0.62, Vec2::new(0.39, 0.33), Vec2::new(0.38, 0.32), 0.08, 9, sombre);
    }
    c.fut_ovale(Vec3::Y * 1.02, Vec2::new(0.27, 0.22), Vec2::new(0.35, 0.24), 0.42, 9, if k.garde { rvb(0x837f85) } else { k.habit });
    c.fut_ovale(Vec3::Y * 1.44, Vec2::new(0.35, 0.24), Vec2::new(0.15, 0.13), 0.13, 9, if k.garde { rvb(0x837f85) } else { eclairer(k.habit, 1.12) });
    c.fut_ovale(Vec3::Y * 0.99, Vec2::new(0.30, 0.245), Vec2::new(0.29, 0.24), 0.09, 9, cuir);
    c.boite(Vec3::new(0.0, 1.03, 0.25), Vec3::new(0.10, 0.10, 0.05), rvb(0xe0c58a));
    if k.garde { c.boite(Vec3::new(0.0, 1.0, 0.24), Vec3::new(0.36, 0.72, 0.05), k.habit); }
    if k.noble || k.pelerin {
        // La cape, sur les épaules et dans le dos.
        let cape = if k.noble { eclairer(k.habit, 0.80) } else { rvb(0x4b4038) };
        c.fut_ovale(Vec3::Y * 1.36, Vec2::new(0.41, 0.30), Vec2::new(0.18, 0.16), 0.22, 9, cape);
        for j in 0..4 { c.boite(Vec3::new(0.0, 1.30 - 0.27 * j as f32, -0.27 - 0.035 * j as f32), Vec3::new(0.62 + 0.05 * j as f32, 0.28, 0.06), avec(cape, 0.99 - 0.02 * j as f32)); }
        if k.noble { c.boite(Vec3::new(0.0, 1.45, 0.26), Vec3::splat(0.12), rvb(0xf9c25c)); }
    }
    if k.metier == Metier::Artisan && !k.garde { c.boite(Vec3::new(0.0, 0.92, 0.29), Vec3::new(0.42, 0.62, 0.05), rvb(0x8a6038)); }
    if k.metier == Metier::Marchand { c.boite(Vec3::new(0.27, 0.90, 0.10), Vec3::new(0.18, 0.24, 0.20), rvb(0xa97f4b)); }

    if k.canne { c.fut(Vec3::new(-0.52, 0.0, 0.30), 0.045, 0.045, 1.15, 5, rvb(0x724b30)); c.boite(Vec3::new(-0.52, 1.17, 0.24), Vec3::new(0.08, 0.08, 0.22), rvb(0x724b30)); }
    if k.vielle {
        c.aller(Vec3::new(0.0, 1.12, -0.34), Quat::from_rotation_z(0.6));
        c.boule(Vec3::ZERO, Vec3::new(0.21, 0.29, 0.10), rvb(0x8f643d));
        c.boite(Vec3::Y * 0.42, Vec3::new(0.08, 0.40, 0.07), rvb(0x573826));
    }
    if let Some(e) = k.echarpe { c.aller(Vec3::new(0.0, 1.20, 0.0), Quat::from_rotation_z(0.75)); c.boite(Vec3::ZERO, Vec3::new(0.78, 0.13, 0.56), e); }

    let mut t = Glaise::default();
    t.boule(Vec3::Y * 0.25, Vec3::new(0.27, 0.29, 0.27), k.peau);
    for x in [-0.105, 0.105] { t.boite(Vec3::new(x, 0.25, 0.255), Vec3::new(0.07, 0.10, 0.06), rvb(0x17141f)); }
    t.boite(Vec3::new(0.0, 0.18, 0.28), Vec3::new(0.07, 0.07, 0.06), eclairer(k.peau, 0.85));
    if k.balafre { t.aller(Vec3::new(0.11, 0.24, 0.27), Quat::from_rotation_z(0.4)); t.boite(Vec3::ZERO, Vec3::new(0.05, 0.30, 0.05), rvb(0x9a4038)); t.aller(Vec3::ZERO, Quat::IDENTITY); }
    if k.barbe { t.boule(Vec3::new(0.0, 0.10, 0.12), Vec3::new(0.21, 0.17, 0.18), k.poil); }
    let coiffe = if k.armure[1] != Armure::Rien { None } else if k.garde { Some(rvb(0xa8a29e)) } else if k.pelerin { Some(rvb(0x4b4038)) } else if k.metier == Metier::Pretre { Some(rvb(0x33201a)) } else { None };
    match coiffe {
        Some(c) if k.garde => { t.boule(Vec3::new(0.0, 0.33, -0.01), Vec3::new(0.31, 0.27, 0.31), c); t.fut(Vec3::Y * 0.30, 0.35, 0.32, 0.07, 10, eclairer(c, 0.75)); }
        Some(c) => { t.boule(Vec3::new(0.0, 0.30, -0.07), Vec3::new(0.32, 0.33, 0.29), c); t.boule(Vec3::new(0.0, 0.10, -0.12), Vec3::new(0.30, 0.18, 0.24), c); }
        // Un casque à nasal et sa coiffe de mailles, ou un bonnet de cuir noué sous le menton.
        None if k.armure[1] == Armure::Mailles => {
            t.boule(Vec3::new(0.0, 0.08, -0.08), Vec3::new(0.30, 0.22, 0.25), sombre);
            t.boule(Vec3::new(0.0, 0.33, -0.01), Vec3::new(0.32, 0.30, 0.32), fer); t.fut(Vec3::Y * 0.30, 0.345, 0.325, 0.07, 10, sombre);
            t.boite(Vec3::new(0.0, 0.22, 0.31), Vec3::new(0.07, 0.20, 0.05), fer);
        }
        None if k.armure[1] == Armure::Cuir => {
            t.boule(Vec3::new(0.0, 0.32, -0.04), Vec3::new(0.31, 0.27, 0.30), cuir); t.fut(Vec3::Y * 0.28, 0.32, 0.31, 0.06, 10, eclairer(cuir, 0.7));
            for x in [-0.27, 0.27] { t.boite(Vec3::new(x, 0.10, 0.02), Vec3::new(0.06, 0.30, 0.16), eclairer(cuir, 0.85)); }
        }
        None => {
            t.boule(Vec3::new(0.0, 0.33, -0.05), Vec3::new(0.30, 0.27, 0.28), k.poil);
            if k.femme { t.boule(Vec3::new(0.0, 0.10, -0.17), Vec3::new(0.24, 0.34, 0.15), k.poil); }
            if k.noble { t.fut(Vec3::new(0.0, 0.385, -0.05), 0.305, 0.29, 0.04, 12, rvb(0xb58a3c)); t.boite(Vec3::new(0.0, 0.43, 0.24), Vec3::new(0.08, 0.10, 0.05), rvb(0xe0b050)); }
            else if !k.femme && matches!(k.metier, Metier::Paysan) && k.ans % 3 != 0 { t.fut(Vec3::Y * 0.40, 0.47, 0.42, 0.06, 10, rvb(0xc7a166)); t.fut(Vec3::Y * 0.44, 0.28, 0.20, 0.20, 9, rvb(0xb08a4e)); t.fut(Vec3::Y * 0.45, 0.285, 0.275, 0.06, 9, rvb(0x6b2f24)); }
            else if k.femme && !k.noble && k.ans % 2 == 0 { t.boule(Vec3::new(0.0, 0.35, -0.06), Vec3::new(0.315, 0.27, 0.295), rvb(0xcbc4b4)); }
            else if k.metier == Metier::Marchand { t.fut(Vec3::Y * 0.44, 0.36, 0.33, 0.14, 9, eclairer(k.habit, 0.8)); t.boite(Vec3::new(0.25, 0.62, -0.1), Vec3::new(0.05, 0.30, 0.16), rvb(0xebe3cc)); }
        }
    }
    let mut b = Glaise::default();
    b.fut_ovale(Vec3::Y * -0.42, Vec2::splat(0.095), Vec2::splat(0.115), 0.47, 7, if k.garde { rvb(0x625f6c) } else { eclairer(k.habit, 0.88) });
    b.boule(Vec3::Y * -0.50, Vec3::splat(0.105), k.peau);
    // Une spallière et un canon de fer, ou une manche de cuir lacée ; une plaque de genou et une grève.
    if k.armure[2] != Armure::Rien {
        let t = if k.armure[2] == Armure::Mailles { fer } else { cuir };
        b.fut_ovale(Vec3::Y * -0.40, Vec2::splat(0.115), Vec2::splat(0.125), 0.24, 7, t); b.boule(Vec3::Y * -0.02, Vec3::new(0.16, 0.12, 0.16), eclairer(t, 1.1)); b.fut_ovale(Vec3::Y * -0.42, Vec2::splat(0.13), Vec2::splat(0.13), 0.05, 7, eclairer(t, 0.7));
    }
    let mut j = Glaise::default();
    if k.armure[3] != Armure::Rien {
        let t = if k.armure[3] == Armure::Mailles { fer } else { cuir };
        j.fut(Vec3::Y * -0.50, 0.125, 0.145, 0.30, 7, t); j.boule(Vec3::new(0.0, -0.20, 0.06), Vec3::new(0.14, 0.11, 0.13), eclairer(t, 1.1)); j.boite(Vec3::new(0.0, -0.36, 0.13), Vec3::new(0.05, 0.28, 0.04), eclairer(t, 0.75));
    }
    j.fut(Vec3::Y * -0.52, 0.105, 0.13, 0.54, 7, if k.garde { rvb(0x474456) } else { rvb(0x574330) });
    j.boite(Vec3::new(0.0, -0.60, 0.05), Vec3::new(0.21, 0.20, 0.34), rvb(0x33201a));
    [c.maille(), t.maille(), b.maille(), j.maille()]
}

pub fn ranger(mut c: Commands, mut mailles: ResMut<Assets<Mesh>>) {
    let (bois, fer, cuir) = (rvb(0x724b30), rvb(0xbdb7b0), rvb(0x573826));
    // Les armes se tiennent par l'origine, et pointent vers le haut.
    // La dernière est une lame qui a un nom : elle se reconnaît à sa garde dorée, les autres sont de fer.
    let armes = [(Arme::Poings, false), (Arme::Gourdin, false), (Arme::Couteau, false), (Arme::Marteau, false), (Arme::Fourche, false), (Arme::Epee, false), (Arme::Epee, true)].map(|(a, celebre)| {
        let garde = if celebre { rvb(0xf7b14f) } else { rvb(0x4a4657) };
        let mut g = Glaise::default();
        match a {
            Arme::Poings => {}
            Arme::Gourdin => { g.fut(Vec3::Y * -0.1, 0.05, 0.09, 0.6, 6, bois); g.fut(Vec3::Y * 0.5, 0.09, 0.12, 0.28, 6, eclairer(bois, 0.85)); }
            Arme::Couteau => { g.boite(Vec3::ZERO, Vec3::new(0.07, 0.18, 0.07), cuir); g.boite(Vec3::Y * 0.27, Vec3::new(0.05, 0.36, 0.10), fer); }
            Arme::Marteau => { g.fut(Vec3::Y * -0.1, 0.045, 0.045, 0.75, 5, bois); g.boite(Vec3::Y * 0.65, Vec3::new(0.20, 0.20, 0.38), rvb(0x7f7b82)); }
            Arme::Fourche => { g.fut(Vec3::Y * -0.5, 0.04, 0.04, 1.6, 5, bois); g.boite(Vec3::Y * 1.1, Vec3::new(0.07, 0.07, 0.42), fer); for z in [-0.18, 0.0, 0.18] { g.boite(Vec3::new(0.0, 1.32, z), Vec3::new(0.05, 0.44, 0.05), fer); } }
            Arme::Epee => { g.boite(Vec3::ZERO, Vec3::new(0.07, 0.24, 0.07), cuir); g.boite(Vec3::Y * 0.15, Vec3::new(0.09, if celebre { 0.10 } else { 0.07 }, if celebre { 0.44 } else { 0.36 }), garde);
                g.boite(Vec3::Y * 0.64, Vec3::new(0.05, 0.92, 0.12), fer); g.boite(Vec3::Y * -0.15, Vec3::splat(if celebre { 0.14 } else { 0.10 }), garde); }
        }
        if a == Arme::Poings { g.boite(Vec3::ZERO, Vec3::splat(0.01), cuir); }
        mailles.add(g.maille())
    });
    // Des moignons de bois, là où il manque un bras ou une jambe.
    let (mut bras, mut jambe) = (Glaise::default(), Glaise::default());
    bras.fut(Vec3::Y * -0.40, 0.06, 0.10, 0.44, 6, bois); bras.boite(Vec3::Y * -0.46, Vec3::new(0.05, 0.16, 0.16), fer);
    jambe.fut(Vec3::Y * -0.70, 0.05, 0.11, 0.70, 6, bois);
    // L'arc et l'arbalète se tiennent debout, la corde vers soi.
    let mut arc = Glaise::default();
    for k in 0..8 { let a = (k as f32 - 3.5) * 0.24; arc.aller(Vec3::new(0.0, a.sin() * 0.95, a.cos() * 0.75 - 0.62), Quat::from_rotation_x(a)); arc.boite(Vec3::ZERO, Vec3::new(0.06, 0.25, 0.07), bois); }
    arc.aller(Vec3::ZERO, Quat::IDENTITY);
    arc.boite(Vec3::new(0.0, 0.0, -0.13), Vec3::new(0.025, 1.40, 0.025), rvb(0xf4ecd8));
    let mut arbalete = Glaise::default();
    arbalete.boite(Vec3::Z * -0.10, Vec3::new(0.10, 0.12, 0.85), bois);
    for k in 0..6 { let a = (k as f32 - 2.5) * 0.28; arbalete.aller(Vec3::new(a.sin() * 0.62, 0.05, a.cos() * 0.5 - 0.22), Quat::from_rotation_y(a)); arbalete.boite(Vec3::ZERO, Vec3::new(0.19, 0.07, 0.07), rvb(0x4a4657)); }
    arbalete.aller(Vec3::ZERO, Quat::IDENTITY);
    arbalete.boite(Vec3::new(0.0, 0.06, 0.02), Vec3::new(1.0, 0.025, 0.025), rvb(0xf4ecd8));
    let mut seau = Glaise::default();
    for x in [-0.46, 0.46] { seau.fut(Vec3::new(x, 0.42, 0.06), 0.13, 0.17, 0.30, 8, rvb(0x8f643d)); seau.fut(Vec3::new(x, 0.50, 0.06), 0.175, 0.175, 0.05, 8, rvb(0x4a4657)); seau.fut(Vec3::new(x, 0.70, 0.06), 0.14, 0.14, 0.03, 8, rvb(0x6286ab)); seau.boite(Vec3::new(x, 0.86, 0.06),
        Vec3::new(0.03, 0.26, 0.03), rvb(0x4a4657)); }
    let mut ballots = Glaise::default();
    for x in [-0.46, 0.46] { ballots.boule(Vec3::new(x, 1.10, -0.10), Vec3::new(0.27, 0.36, 0.48), rvb(0xc9a168)); for z in [-0.32, 0.12] { ballots.boite(Vec3::new(x, 1.10, z), Vec3::new(0.56, 0.70, 0.06), cuir); } }
    let mut poser = |g: Glaise| mailles.add(g.maille());
    c.insert_resource(Rayon { armes, bras: poser(bras), jambe: poser(jambe), arc: poser(arc), arbalete: poser(arbalete), seau: poser(seau), ballots: poser(ballots) });
}

/// Chaque silhouette a son pantin, refait avec elle : changer d'habit ou vieillir se voit aussitôt.
pub fn dresser(mut c: Commands, p: Res<Partie>, f: Res<Formes>, a: Res<Atelier>, r: Res<Rayon>, mut mailles: ResMut<Assets<Mesh>>, neuves: Query<(Entity, &Silhouette), Added<Silhouette>>, pantins: Query<(Entity, &Pantin)>, la: Query<(), Or<(With<Silhouette>, With<betes::Fauve>,
    With<animaux::Bestial>, With<Mule>)>>) {
    for (e, k) in &pantins { if !la.contains(k.de) { c.entity(e).despawn(); } }
    for (de, s) in &neuves {
        let (w, q) = (&p.b.w, &p.b.w.personnes[s.qui]);
        let ans = w.poids_des_ans(s.qui) + (s.qui % 7) as i32;
        let garde = w.est_garde(s.qui) || q.metier == Metier::Chevalier && q.maison.is_none();
        let masque = w.masque_de(s.qui).map(|m| m.tenue);
        let k = Mise {
            habit: teinte(silhouettes::habit(w, s.qui, p.b.moi, &f.maisons)), peau: PEAUX[s.qui % 4],
            poil: match ans { ..=47 => CHEVEUX[s.qui * 7 % 6], 48..=60 => rvb(0x8d8986), _ => rvb(0xe4e0d8) },
            metier: q.metier, femme: q.sexe == Sexe::F, noble: q.maison.is_some() && masque.is_none(), garde, robe: q.sexe == Sexe::F && !garde || q.metier == Metier::Pretre,
            pelerin: masque == Some(Tenue::Pelerin) || w.pelerins.iter().any(|k| k.qui == s.qui), barbe: q.sexe == Sexe::H && w.age(s.qui) > 24 && s.qui % 5 < 3, balafre: q.balafres[0], ans: s.qui as i32,
            canne: w.declin(s.qui) >= 18, vielle: w.est_menestrel(s.qui), echarpe: w.employeur(s.qui).and_then(|m| f.maisons.get(m)).map(|c| teinte(*c)),
            armure: silhouettes::armure(&p.b, s.qui),
        };
        let [corps, tete, bras, jambe] = modeler(&k).map(|m| mailles.add(m));
        let m = || MeshMaterial3d(a.gens.clone());
        c.spawn((Pantin { de, pas: s.qui as f32, ici: s.apres }, Transform::default(), Visibility::Hidden)).with_children(|c| {
            c.spawn((Membre::Corps, Mesh3d(corps), m(), Transform::default()));
            c.spawn((Membre::Tete, Mesh3d(tete), m(), Transform::from_xyz(0.0, 1.52, 0.0)));
            for x in [-1.0, 1.0] {
                c.spawn((Membre::Jambe(x), Mesh3d(jambe.clone()), m(), Transform::from_xyz(x * 0.15, 0.70, 0.0)));
                c.spawn((Membre::Bras(x), Mesh3d(bras.clone()), m(), Transform::from_xyz(x * 0.39, 1.44, 0.0)));
            }
            for x in [-1.0, 1.0] {
                c.spawn((Membre::Bois(x, true), Mesh3d(r.bras.clone()), m(), Transform::from_xyz(x * 0.39, 1.44, 0.0), Visibility::Hidden));
                c.spawn((Membre::Bois(x, false), Mesh3d(r.jambe.clone()), m(), Transform::from_xyz(x * 0.15, 0.70, 0.0), Visibility::Hidden));
            }
            for (n, l) in r.armes.iter().enumerate().skip(1) { c.spawn((Membre::Arme(n), Mesh3d(l.clone()), m(), Transform::default(), Visibility::Hidden)); }
            for (k, g) in [(Membre::Arc, &r.arc), (Membre::Arbalete, &r.arbalete), (Membre::Seau, &r.seau)] { c.spawn((k, Mesh3d(g.clone()), m(), Transform::default(), Visibility::Hidden)); }
        });
    }
}

/// D'une silhouette à plat au monde : sa place, et vers où elle regarde.
pub fn debout(t: &Transform) -> (Vec3, f32) {
    let v = t.rotation * Vec3::Y;
    (Vec3::new(t.translation.x, 0.0, -t.translation.y) / METRE, v.x.atan2(-v.y))
}

pub fn animer(
    p: Res<Partie>, poids: Res<crate::poids::Poids>, temps: Res<Time>, a: Res<Atelier>, mut pantins: Query<(&mut Pantin, &mut Transform, &mut Visibility, &Children), (Without<Membre>, Without<Piece>)>,
    silhouettes: Query<(&Transform, &Visibility, Option<&Silhouette>, &Children, Has<Mule>), (Without<Pantin>, Without<Membre>)>, pieces: Query<(&Piece, &Transform, &Visibility), (Without<Pantin>, Without<Membre>)>,
    plaies: Query<&Visibility, (Or<(With<betes::Plaie>, With<animaux::Meurtri>)>, Without<Pantin>, Without<Membre>)>,
    mut membres: Query<(&Membre, &mut Transform, &mut Visibility, &mut MeshMaterial3d<Matiere>), (Without<Pantin>, Without<Piece>)>,
) {
    let dt = temps.delta_secs();
    let montrer = |v: bool| if v { Visibility::Inherited } else { Visibility::Hidden };
    for (mut k, mut t, mut v, enfants) in &mut pantins {
        let Ok((s, vue, qui, morceaux, mule)) = silhouettes.get(k.de) else { continue };
        v.set_if_neq(*vue);
        if *vue == Visibility::Hidden { continue; }
        let (ou, tour) = debout(s);
        let bouge = s.translation.truncate().distance(k.ici) / METRE;
        k.ici = s.translation.truncate();
        let allure = if dt > 0.0 && bouge < 3.0 { bouge / dt } else { 0.0 };
        k.pas += bouge.min(1.0) * 2.4;
        // Seize directions et des gestes par à-coups : c'est ce qui fait le dessin animé plutôt que la marionnette.
        let cran = std::f32::consts::TAU / 16.0;
        let tour = (tour / cran).round() * cran;
        let phase = (k.pas * 1.6).floor() / 1.6;
        let foulee = if allure > 0.15 { (phase * 1.5).sin() * 0.75 } else { 0.0 };
        let souffle = if allure > 0.15 { (phase * 3.0).cos().abs() * 0.06 } else { ((temps.elapsed_secs() * 1.6 + k.de.index_u32() as f32).sin() * 1.5).round() * 0.012 };
        let morceau = |m: Piece| morceaux.iter().find_map(|e| pieces.get(e).ok().filter(|(k, _, v)| **k == m && **v == Visibility::Inherited).map(|(_, t, _)| *t));
        let blesse = morceau(Piece::Douleur).is_some() || morceaux.iter().any(|e| plaies.get(e).is_ok_and(|v| *v == Visibility::Inherited));
        let peau = if blesse { &a.rouge } else { &a.gens };
        let Some(qui) = qui.map(|s| s.qui) else {
            // Une bête : elle trotte en tanguant un peu.
            let mort = !mule && s.translation.z < 9.0;
            *t = Transform::from_translation(ou + Vec3::Y * if mort { 0.30 } else { souffle }).with_rotation(Quat::from_rotation_y(tour));
            // Couchée sur le flanc, elle tourne autour de son milieu, pas de ses sabots.
            if mort { t.rotation *= Quat::from_rotation_z(1.5); }
            for e in enfants.iter() {
                let Ok((m, mut mt, mut mv, mut mm)) = membres.get_mut(e) else { continue };
                if mm.0 != *peau { mm.0 = peau.clone(); }
                match m { Membre::Jambe(x) => mt.rotation = Quat::from_rotation_x(foulee * 0.7 * x), Membre::Ballots => { mv.set_if_neq(montrer(p.b.commerce.charge() > 0)); } _ => {} }
            }
            continue;
        };
        let q = &p.b.w.personnes[qui];
        let corps = p.b.corps_de(qui);
        let taille = 1.18 * (0.55 + 0.45 * (p.b.w.age(qui).min(17) as f32 / 17.0));
        let couche = morceau(Piece::Jambes).is_some();
        let a_cheval = p.b.troupeau.iter().any(|b| b.monte && b.maitre == qui);
        let case = corps.map(|c| (c.x.div_euclid(CASE), c.y.div_euclid(CASE)));
        let lit = case.and_then(|c| p.b.plan.dans(c).and_then(|b| p.b.plan.batiments[b].piece.as_ref()).map(|b| b.lits.contains(&c))).unwrap_or(false);
        let nage = p.b.dans_l_eau(qui);
        let (epaule, titube) = (p.b.porteur(qui).is_some(), p.b.titube(qui) && !couche);
        // On tombe en quelques images, pas en glissant.
        let chute = (poids.de(qui).chute * 5.0).round() / 5.0;
        let haut = if nage { -1.70 } else if epaule { 1.25 } else if couche { if lit { 0.75 } else { 0.28 * chute } } else if a_cheval { 0.85 } else { souffle };
        *t = Transform::from_translation(ou + Vec3::Y * haut).with_scale(Vec3::splat(taille)).with_rotation(Quat::from_rotation_y(tour) * if couche && !nage { Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2 * chute) } else if titube { Quat::from_rotation_x(-0.30) } else { Quat::from_rotation_x((poids.de(qui).penche * 8.0).round() / 8.0 * 0.40) });
        if couche && !nage { t.translation += Quat::from_rotation_y(tour) * Vec3::Z * 0.9 * taille * chute; }
        // L'arme et le geste : le rendu simple sait déjà où en est le coup.
        let geste = morceau(Piece::Arme).map(|t| t.rotation.to_euler(EulerRot::ZYX).0);
        let arme = geste.and(corps).map_or(Arme::Poings, |c| p.b.outil(c).filter(|_| allure < 0.15).unwrap_or(c.arme)) as usize + morceau(Piece::Garde).is_some() as usize;
        let poings = morceau(Piece::Poing).map(|t| t.rotation.to_euler(EulerRot::ZYX).0);
        let (tend, jet) = (p.b.vise(qui), if couche { Jet::Rien } else { q.jet });
        let seau = morceau(Piece::Seau).is_some();
        let garde = corps.is_some_and(|c| c.garde);
        // Du coup armé derrière l'épaule au coup porté, bras tendu.
        let frappe = |g: f32| Quat::from_rotation_x(-1.55 + (g + 0.5) * 0.95);
        let droit = if tend { Quat::from_rotation_x(-1.45) } else if let Some(g) = geste.or(poings) { frappe(g) } else if a_cheval { Quat::from_rotation_x(-0.8) } else { Quat::from_rotation_x(foulee * 0.8) * Quat::from_rotation_z(-0.14) };
        let gauche = if nage { Quat::from_rotation_x(-2.6 + 0.3 * (temps.elapsed_secs() * 5.0).sin().round()) } else if tend { Quat::from_rotation_x(-1.55) } else if garde || poings.is_some() && geste.is_none() { Quat::from_rotation_x(-1.3) }
            else if a_cheval { Quat::from_rotation_x(-0.8) } else { Quat::from_rotation_x(-foulee * 0.8) * Quat::from_rotation_z(0.14) };
        for e in enfants.iter() {
            let Ok((m, mut mt, mut mv, mut mm)) = membres.get_mut(e) else { continue };
            if mm.0 != *peau { mm.0 = peau.clone(); }
            let membre = |x: f32, bras: bool| q.membres[if bras { 0 } else { 2 } + (x < 0.0) as usize];
            match *m {
                Membre::Jambe(x) | Membre::Bois(x, false) => {
                    mt.rotation = if a_cheval { Quat::from_rotation_z(x * 0.7) * Quat::from_rotation_x(-0.5) } else { Quat::from_rotation_x(foulee * x) };
                    mv.set_if_neq(montrer(membre(x, false) == if matches!(m, Membre::Jambe(_)) { Moignon::Entier } else { Moignon::Remplace }));
                }
                Membre::Bras(x) | Membre::Bois(x, true) => {
                    mt.rotation = if x < 0.0 { droit } else { gauche };
                    mv.set_if_neq(montrer(membre(x, true) == if matches!(m, Membre::Bras(_)) { Moignon::Entier } else { Moignon::Remplace }));
                }
                Membre::Arme(n) => {
                    mv.set_if_neq(montrer(n == arme && !couche && !nage));
                    *mt = Transform::from_translation(Vec3::new(-0.39, 1.44, 0.0) + droit * Vec3::Y * -0.50).with_rotation(droit * Quat::from_rotation_x(1.75));
                }

                Membre::Arc | Membre::Arbalete => {
                    let sien = if *m == Membre::Arc { Jet::Arc } else { Jet::Arbalete };
                    mv.set_if_neq(montrer(jet == sien && !nage && corps.is_some_and(|c| c.dedans.is_none())));
                    // Tendu devant soi, ou en travers du dos.
                    *mt = if tend { Transform::from_xyz(0.18, 1.42, 0.62) } else if sien == Jet::Arc { Transform::from_xyz(0.0, 1.12, -0.32).with_rotation(Quat::from_rotation_z(0.6) * Quat::from_rotation_y(std::f32::consts::PI)) } else { Transform::from_xyz(0.0, 1.15,
                        -0.36).with_rotation(Quat::from_rotation_z(0.5) * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)) };
                }
                Membre::Seau => { mv.set_if_neq(montrer(seau)); }
                Membre::Tete => mt.translation.y = 1.52 + souffle * 0.5,
                Membre::Corps | Membre::Ballots => {}
            }
        }
    }
}

/// Les quatre pattes, les mêmes pour toutes : seules changent la taille, la robe et la tête.
fn quadrupede(g: [&mut Glaise; 3], poil: Teinte, crin: Teinte, l: f32, h: f32, gros: f32, cheval: bool) {
    let [c, a, b] = g;
    c.boule(Vec3::new(0.0, h, 0.0), Vec3::new(gros, gros * 0.95, l * 0.52), poil);
    c.boule(Vec3::new(0.0, h + gros * 0.25, l * 0.28), Vec3::new(gros * 0.85, gros, l * 0.26), poil);
    c.boule(Vec3::new(0.0, h + gros * 0.35, -l * 0.05), Vec3::new(gros * 0.7, gros * 0.75, l * 0.42), if cheval { poil } else { crin });
    let cou = if cheval { 0.75 } else { 0.22 };
    for k in 0..4 { let t = k as f32 / 3.0; c.boule(Vec3::new(0.0, h + gros * 0.4 + cou * t, l * (0.42 + 0.14 * t)), Vec3::splat(gros * (0.62 - 0.16 * t)), poil); if cheval { c.boite(Vec3::new(0.0, h + gros * 0.75 + cou * t, l * (0.36 + 0.13 * t)), Vec3::new(0.09, 0.30, 0.20), crin); } }
    let t = Vec3::new(0.0, h + gros * 0.45 + cou, l * 0.60);
    c.boule(t, Vec3::new(gros * 0.46, gros * 0.46, gros * 0.55), poil);
    c.boule(t + Vec3::new(0.0, -gros * 0.18, gros * 0.65), Vec3::new(gros * 0.28, gros * 0.26, gros * 0.55), if cheval { poil } else { crin });
    for x in [-1.0, 1.0] { c.boite(t + Vec3::new(x * gros * 0.28, gros * 0.52, -gros * 0.1), Vec3::new(gros * 0.20, gros * 0.42, gros * 0.14), crin); c.boite(t + Vec3::new(x * gros * 0.36, gros * 0.12, gros * 0.36), Vec3::splat(gros * 0.16), rvb(0x0d0b12)); }
    c.boite(Vec3::new(0.0, h - gros * 0.1, -l * 0.60), Vec3::new(gros * 0.28, gros * if cheval { 1.7 } else { 0.5 }, gros * 0.35), crin);
    for (g, d) in [(a, 1.0f32), (b, -1.0)] { for x in [-1.0, 1.0] { g.fut(Vec3::new(x * gros * 0.55, -h, x * d * l * 0.34), gros * 0.20, gros * 0.30, h, 6, eclairer(poil, 0.82)); } }
}

pub fn lacher(mut c: Commands, p: Res<Partie>, a: Res<Atelier>, r: Res<Rayon>, mut mailles: ResMut<Assets<Mesh>>, fauves: Query<(Entity, &betes::Fauve), Added<betes::Fauve>>, betail: Query<(Entity, &animaux::Bestial), Added<animaux::Bestial>>, mule: Query<Entity, Added<Mule>>) {
    let mut neuves = vec![];
    for (e, k) in &fauves { if let Some(b) = p.b.betes.iter().find(|b| b.id == k.id) { neuves.push((e, match b.espece {
        Espece::Loup => (rvb(0x5f616b), rvb(0x35363f), 1.25, 0.72, 0.27, false), Espece::Ours => (rvb(0x4d3322), rvb(0x33201a), 1.9, 0.95, 0.58, false), Espece::Cerf => (rvb(0x8a5a34), rvb(0x5a3a22), 1.5, 1.05, 0.30, true),
        // Trop maigre et trop haute sur pattes, couleur d'os.
        Espece::Bleme => (rvb(0xc0d3da), rvb(0x8eadc4), 1.7, 1.05, 0.20, false),
    }, b.espece == Espece::Cerf && b.id % 2 == 0, false)); } }
    for (e, k) in &betail {
        let q = &p.b.w.animaux[k.animal];
        let robes = [(rvb(0x73432a), rvb(0x231a16)), (rvb(0x35313a), rvb(0x17141f)), (rvb(0x8f9094), rvb(0x55555c)), (rvb(0xa35c2c), rvb(0xc7a166)), (rvb(0xdfdacd), rvb(0xb5ad9c))][q.robe as usize % 5];
        neuves.push((e, if q.espece == Betail::Cheval { (robes.0, robes.1, 2.2, 1.25, 0.42, true) } else { (robes.0, robes.1, 0.85, 0.48, 0.19, false) }, false, q.espece == Betail::Cheval));
    }
    for e in &mule { neuves.push((e, (rvb(0x6b5442), rvb(0x33261e), 1.8, 1.05, 0.36, true), false, true)); }
    let la_mule: Vec<Entity> = mule.iter().collect();
    for (de, (poil, crin, l, h, gros, cheval), ramure, selle) in neuves {
        let (mut corps, mut x, mut y) = (Glaise::default(), Glaise::default(), Glaise::default());
        quadrupede([&mut corps, &mut x, &mut y], poil, crin, l, h, gros, cheval);
        if selle { corps.boule(Vec3::new(0.0, h + gros * 0.45, -0.05), Vec3::new(gros * 1.02, gros * 0.72, 0.42), rvb(0x872f24)); corps.boule(Vec3::new(0.0, h + gros * 0.75, -0.05), Vec3::new(gros * 0.62, gros * 0.50, 0.32), rvb(0x4d3122)); }
        if ramure { for s in [-1.0, 1.0] { for (a, b, e) in [(0.18, 0.20, 0.45), (0.34, 0.48, 0.40), (0.24, 0.62, 0.35)] { corps.boite(Vec3::new(s * a, h + 1.2 + b, l * 0.55), Vec3::new(0.07, e, 0.07), rvb(0xe0c58a)); } } }
        // Les blêmes n'ont pas d'ombre.
        let bleme = fauves.get(de).is_ok_and(|(_, k)| p.b.betes.iter().any(|b| b.id == k.id && b.espece == Espece::Bleme));
        c.spawn((Pantin { de, pas: 0.0, ici: Vec2::ZERO }, Transform::default(), Visibility::Hidden)).with_children(|c| {
            let mut tronc = c.spawn((Membre::Corps, Mesh3d(mailles.add(corps.maille())), MeshMaterial3d(a.gens.clone()), Transform::default()));
            if bleme { tronc.insert(NotShadowCaster); }
            if la_mule.contains(&de) { c.spawn((Membre::Ballots, Mesh3d(r.ballots.clone()), MeshMaterial3d(a.gens.clone()), Transform::default(), Visibility::Hidden)); }
            for (g, s) in [(x, 1.0), (y, -1.0)] {
                let mut patte = c.spawn((Membre::Jambe(s), Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.gens.clone()), Transform::from_xyz(0.0, h, 0.0)));
                if bleme { patte.insert(NotShadowCaster); }
            }
        });
    }
}
