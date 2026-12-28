//! Les gens et les bêtes. On ne décide rien ici : place, regard, gestes viennent des silhouettes que le rendu simple tient déjà à jour.
//!
//! Les corps sont en volume, les têtes sont peintes par `visages.rs` ; `matiere.wesl` les ombre comme un dessin, en quatre tons, la lumière toujours en haut à gauche.

use super::{glaise::{avec, eclairer, meler, rvb, sort, Glaise, Teinte}, visages, *};
use std::f32::consts::{FRAC_PI_2, TAU};

const PEAUX: [Teinte; 4] = [rvb(0xe2b08c), rvb(0xd0976e), rvb(0xa87450), rvb(0x7c5238)];
const CHEVEUX: [Teinte; 6] = [rvb(0x3a2a26), rvb(0x5c3a26), rvb(0x80502c), rvb(0xb07c3c), rvb(0xd0a458), rvb(0x9a4a26)];
/// Ce dont on teint la laine au village : garance, guède, gaude, mousse, brou de noix, rien.
const TEINTURES: [Teinte; 6] = [rvb(0x9c4c3c), rvb(0x4c6a88), rvb(0xb8924a), rvb(0x687c48), rvb(0x7c5a42), rvb(0xb0a088)];
const LIN: Teinte = rvb(0xd8cfbb);
const CUIR: Teinte = rvb(0x4d3122);
const FER: Teinte = rvb(0xa39e9f);

/// Ce qui double une silhouette ; `pas` avance quand elle marche.
#[derive(Component)]
pub struct Pantin { de: Entity, pas: f32, ici: Vec2 }
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Membre { Corps, Tete, Bras(f32), Jambe(f32), Arme(usize), Bois(f32, bool), Arc, Arbalete, Seau, Ballots, Ombre }
/// Une tête, et les côtés d'où on l'a déjà peinte. Les autres le seront quand elle se tournera.
#[derive(Component)]
pub struct Visage { mise: Mise, vues: HashMap<(i32, visages::Etat), Handle<Mesh>> }

/// Ce que tout le monde porte pareil : modelé une fois, partagé ensuite.
#[derive(Resource)]
pub struct Rayon { armes: [Handle<Mesh>; 7], bras: Handle<Mesh>, jambe: Handle<Mesh>, arc: Handle<Mesh>, arbalete: Handle<Mesh>, seau: Handle<Mesh>, ballots: Handle<Mesh>, ombre: Handle<Mesh> }

/// Les couleurs des habits, un peu passées : le soleil d'ici est plus fort que celui du rendu simple.
pub fn teinte(c: Color) -> Teinte { let s = c.to_srgba(); let g = 0.3 * s.red + 0.6 * s.green + 0.1 * s.blue; let k = |v: f32| (g + (v - g) * 0.80) * 0.84; [k(s.red), k(s.green), k(s.blue), 1.0] }

/// Tout ce qu'il faut savoir de quelqu'un pour le dessiner.
pub struct Mise { pub habit: Teinte, pub peau: Teinte, pub poil: Teinte, pub metier: Metier, pub femme: bool, pub noble: bool, pub garde: bool, pub robe: bool, pub pelerin: bool, pub barbe: bool, pub balafre: bool, pub ans: i32, pub age: i32, pub canne: bool, pub vielle: bool, pub hiver: bool,
    pub manteau: bool, pub echarpe: Option<Teinte>,
    /// Torse, tête, bras, jambes.
    pub armure: [Armure; 4] }

/// Le gilet, ou la cotte et ses rangs d'anneaux.
fn plastron(g: &mut Glaise, a: Armure) {
    let t = if a == Armure::Mailles { rvb(0x7f7b82) } else { rvb(0x724b30) };
    g.fut_ovale(Vec3::Y * 0.80, Vec2::new(0.41, 0.35), Vec2::new(0.32, 0.27), 0.24, 10, eclairer(t, 0.88));
    g.fut_ovale(Vec3::Y * 1.02, Vec2::new(0.32, 0.27), Vec2::new(0.39, 0.28), 0.42, 10, t);
    for x in [-0.36, 0.36] { g.boule(Vec3::new(x, 1.42, 0.0), Vec3::new(0.17, 0.12, 0.17), eclairer(t, 1.1)); }
    // Des lacets sur le cuir, le bord de la maille sur l'acier.
    if a == Armure::Mailles { g.fut_ovale(Vec3::Y * 0.76, Vec2::new(0.425, 0.365), Vec2::new(0.42, 0.36), 0.07, 10, rvb(0xa8a3a4)); } else { for y in [1.14, 1.28] { g.boite(Vec3::new(0.0, y, 0.285), Vec3::new(0.16, 0.05, 0.03), rvb(0xb08a5a)); } }
}
/// Une jupe à plis : un pan sur deux est dans l'ombre de l'autre.
fn jupe(g: &mut Glaise, bas: f32, r0: Vec2, r1: Vec2, h: f32, c: Teinte) {
    const N: i32 = 14;
    let v = |k: i32, r: Vec2, y: f32| { let a = k as f32 / N as f32 * TAU; Vec3::new(a.sin() * r.x, y, a.cos() * r.y) };
    for k in 0..N {
        let c = if k % 2 == 0 { c } else { eclairer(c, 0.88) };
        let n = |k: i32| { let a = k as f32 / N as f32 * TAU; Vec3::new(a.sin(), 0.30, a.cos()) };
        let (a, b, d, e) = (v(k, r0, bas), v(k + 1, r0, bas), v(k + 1, r1, bas + h), v(k, r1, bas + h));
        for (t, m) in [([a, b, d], k), ([a, d, e], k)] { g.feuille(t[0], t[1], t[2], (n(m) + n(m + 1)) / 2.0, [c; 3]); }
    }
}

/// Le corps, un bras, une jambe.
fn modeler(k: &Mise) -> [Mesh; 3] {
    let s = |n: i32| sort(k.ans, n, 71);
    let sombre = eclairer(k.habit, 0.74);
    let pretre = k.metier == Metier::Pretre;
    let village = !k.garde && !k.noble && !pretre && !k.pelerin;
    let accent = TEINTURES[(s(1) * 5.99) as usize];
    let v = Vec3::new;
    let mut c = Glaise::default();
    if k.armure[0] != Armure::Rien { plastron(&mut c, k.armure[0]); }
    // Une dame en robe longue, un clerc en bure, un homme en tunique à mi-cuisse.
    if k.robe || k.noble && s(2) > 0.5 {
        jupe(&mut c, 0.10, Vec2::new(0.50, 0.44), Vec2::new(0.27, 0.22), 0.92, k.habit);
        jupe(&mut c, 0.06, Vec2::new(0.52, 0.46), Vec2::new(0.495, 0.435), 0.09, if k.noble { rvb(0xc9973e) } else { sombre });
        // Le tablier des femmes du village.
        if village && k.femme && s(3) > 0.35 {
            let t = if s(4) > 0.5 { LIN } else { eclairer(accent, 1.12) }; c.feuille(v(-0.21, 0.24, 0.47), v(0.21, 0.24, 0.47), v(0.15, 1.02, 0.255), v(0.0, 0.3, 1.0), [t; 3]); c.feuille(v(-0.21, 0.24, 0.47), v(0.15, 1.02, 0.255), v(-0.15, 1.02, 0.255), v(0.0, 0.3, 1.0), [t; 3]);
        }
    } else {
        jupe(&mut c, 0.62, Vec2::new(0.40, 0.34), Vec2::new(0.28, 0.23), 0.40, k.habit);
        jupe(&mut c, 0.57, Vec2::new(0.415, 0.355), Vec2::new(0.40, 0.34), 0.08, if k.noble { rvb(0xc9973e) } else { sombre });
    }
    let buste = if k.garde { rvb(0x7d7a82) } else if village && k.femme && s(5) > 0.5 { eclairer(k.habit, 0.80) } else { k.habit };
    c.fut_ovale(Vec3::Y * 1.02, Vec2::new(0.28, 0.23), Vec2::new(0.35, 0.25), 0.42, 12, buste);
    c.fut_ovale(Vec3::Y * 1.44, Vec2::new(0.35, 0.25), Vec2::new(0.17, 0.15), 0.12, 12, buste);
    // Le col de la chemise, et le cou.
    c.fut_ovale(Vec3::Y * 1.51, Vec2::new(0.19, 0.17), Vec2::new(0.16, 0.14), 0.07, 10, if k.garde { rvb(0x676570) } else { LIN });
    if village { c.boite(v(0.0, 1.40, 0.235), v(0.07, 0.18, 0.05), LIN); }
    c.fut_ovale(Vec3::Y * 0.98, Vec2::new(0.305, 0.255), Vec2::new(0.295, 0.245), 0.09, 12, if pretre { rvb(0xc7b48c) } else { CUIR });
    if !pretre { c.boite(v(0.0, 1.025, 0.255), v(0.09, 0.09, 0.05), rvb(0xe0c58a)); } else { c.boite(v(0.10, 0.80, 0.33), v(0.05, 0.40, 0.05), rvb(0xc7b48c)); }
    if k.garde {
        // Le tabard aux couleurs de la maison, sur la maille ; son chevron clair.
        for (z, n) in [(0.285, 1.0f32), (-0.285, -1.0)] {
            c.sous(v(0.0, 0.0, z), Quat::from_rotation_x(-0.10 * n), |c| { c.boite(v(0.0, 0.98, 0.0), v(0.40, 0.92, 0.05), k.habit); c.boite(v(0.0, 0.55, 0.0), v(0.40, 0.08, 0.06), eclairer(k.habit, 0.72)); c.boite(v(0.0, 1.20, 0.012 * n), v(0.14, 0.14, 0.05), eclairer(k.habit, 1.5)); });
        }
        for x in [-0.37, 0.37] { c.boule(v(x, 1.44, 0.0), v(0.17, 0.12, 0.18), FER); }
    }
    if pretre { c.fut_ovale(Vec3::Y * 1.38, Vec2::new(0.40, 0.31), Vec2::new(0.20, 0.18), 0.17, 12, sombre); c.boite(v(0.0, 1.20, 0.27), v(0.055, 0.20, 0.04), rvb(0xd9a441)); c.boite(v(0.0, 1.23, 0.27), v(0.15, 0.055, 0.04), rvb(0xd9a441)); }
    if k.noble || k.pelerin || k.manteau {
        // La cape, sur les épaules et dans le dos ; un col de fourrure pour les maisons, de grosse laine l'hiver au village.
        let cape = if k.noble { eclairer(k.habit, 0.72) } else if k.pelerin { rvb(0x5a4c40) } else { [rvb(0x6a5a4c), rvb(0x5a4a42), rvb(0x76654c), rvb(0x4f5560)][(s(7) * 3.99) as usize] };
        for j in 0..4 { let j = j as f32; c.boite(v(0.0, 1.30 - 0.27 * j, -0.27 - 0.035 * j), v(0.64 + 0.06 * j, 0.28, 0.06), avec(cape, 0.99 - 0.02 * j)); }
        c.fut_ovale(Vec3::Y * 1.37, Vec2::new(0.43, 0.32), Vec2::new(0.20, 0.18), 0.20, 12, if k.noble { rvb(0xe0d8c8) } else { cape });
        if k.noble { for j in 0..7 { let a = j as f32 * 0.9; c.boite(v(a.sin() * 0.36, 1.44, a.cos() * 0.27), v(0.06, 0.07, 0.06), rvb(0x3a3036)); } c.boite(v(0.0, 1.42, 0.31), Vec3::splat(0.10), rvb(0xf0b84a)); }
    }
    if k.metier == Metier::Artisan && !k.garde && !k.noble && !k.robe { c.boite(v(0.0, 0.92, 0.33), v(0.36, 0.56, 0.05), rvb(0x8a6038)); c.boite(v(0.0, 1.25, 0.26), v(0.24, 0.22, 0.05), rvb(0x8a6038)); }
    if k.metier == Metier::Marchand { c.boite(v(0.30, 0.90, 0.12), v(0.18, 0.24, 0.20), rvb(0xa97f4b)); c.boite(v(0.30, 0.99, 0.13), v(0.20, 0.07, 0.22), rvb(0x6b452c)); }

    if k.canne { c.fut(v(-0.52, 0.0, 0.30), 0.045, 0.045, 1.15, 5, rvb(0x724b30)); c.boite(v(-0.52, 1.17, 0.24), v(0.08, 0.08, 0.22), rvb(0x724b30)); }
    if k.vielle { c.sous(v(0.0, 1.12, -0.34), Quat::from_rotation_z(0.6), |c| { c.boule(Vec3::ZERO, v(0.21, 0.29, 0.10), rvb(0xa8713e)); c.boite(Vec3::Y * 0.42, v(0.08, 0.40, 0.07), rvb(0x573826)); }); }
    if let Some(e) = k.echarpe { c.sous(v(0.0, 1.22, 0.0), Quat::from_rotation_z(0.75), |c| c.boite(Vec3::ZERO, v(0.80, 0.14, 0.58), e)); }

    // La manche, le poignet, la main.
    let manche = if k.garde { rvb(0x676570) } else if village && s(5) > 0.5 { LIN } else { eclairer(k.habit, 0.94) };
    let mut b = Glaise::default();
    b.fut_ovale(Vec3::Y * -0.40, Vec2::splat(0.092), Vec2::splat(0.122), 0.45, 8, manche);
    b.fut_ovale(Vec3::Y * -0.42, Vec2::splat(0.108), Vec2::splat(0.108), 0.07, 8, if k.noble { rvb(0xe0d8c8) } else { eclairer(manche, 0.76) });
    b.boule(Vec3::Y * -0.50, Vec3::splat(0.098), k.peau);
    // Une spallière et un canon de fer, ou une manche de cuir lacée ; une plaque de genou et une grève.
    if k.armure[2] != Armure::Rien {
        let t = if k.armure[2] == Armure::Mailles { FER } else { CUIR };
        b.fut_ovale(Vec3::Y * -0.40, Vec2::splat(0.115), Vec2::splat(0.125), 0.24, 8, t); b.boule(Vec3::Y * -0.02, v(0.16, 0.12, 0.16), eclairer(t, 1.1)); b.fut_ovale(Vec3::Y * -0.42, Vec2::splat(0.13), Vec2::splat(0.13), 0.05, 8, eclairer(t, 0.7));
    }
    // Les chausses, et la botte.
    let mut j = Glaise::default();
    if k.armure[3] != Armure::Rien {
        let t = if k.armure[3] == Armure::Mailles { FER } else { CUIR };
        j.fut(Vec3::Y * -0.50, 0.125, 0.145, 0.30, 8, t); j.boule(v(0.0, -0.20, 0.06), v(0.14, 0.11, 0.13), eclairer(t, 1.1)); j.boite(v(0.0, -0.36, 0.13), v(0.05, 0.28, 0.04), eclairer(t, 0.75));
    }
    j.fut(Vec3::Y * -0.52, 0.105, 0.135, 0.54, 8, if k.garde { rvb(0x4a4652) } else { [rvb(0x6a5540), rvb(0x57483c), rvb(0x5a5f56), rvb(0x7a6a52)][(s(6) * 3.99) as usize] });
    j.fut(Vec3::Y * -0.66, 0.115, 0.130, 0.26, 8, rvb(0x3f2a20));
    j.boite(v(0.0, -0.65, 0.07), v(0.20, 0.11, 0.32), rvb(0x33201a));
    [c.maille(), b.maille(), j.maille()]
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
    // L'ombre qu'on a sous les pieds, même quand le soleil est caché.
    let mut sous = Glaise::default();
    for (n, r) in [0.46, 0.34].into_iter().enumerate() { let v = |k: i32| { let a = k as f32 / 16.0 * TAU; Vec3::new(a.sin() * r, 0.004 * n as f32, a.cos() * r * 0.86) }; for k in 0..16 { sous.feuille(Vec3::Y * 0.004 * n as f32, v(k), v(k + 1), Vec3::Y, [rvb(0xd8d0dc); 3]); } }
    let mut poser = |g: Glaise| mailles.add(g.maille());
    c.insert_resource(Rayon { ombre: poser(sous), armes, bras: poser(bras), jambe: poser(jambe), arc: poser(arc), arbalete: poser(arbalete), seau: poser(seau), ballots: poser(ballots) });
}

/// Chaque silhouette a son pantin, refait avec elle : changer d'habit ou vieillir se voit aussitôt.
pub fn dresser(mut c: Commands, p: Res<Partie>, f: Res<Formes>, a: Res<Atelier>, r: Res<Rayon>, mut mailles: ResMut<Assets<Mesh>>, neuves: Query<(Entity, &Silhouette), Added<Silhouette>>, pantins: Query<(Entity, &Pantin)>, la: Query<(), Or<(With<Silhouette>, With<betes::Fauve>,
    With<animaux::Bestial>, With<Mule>)>>) {
    for (e, k) in &pantins { if !la.contains(k.de) { c.entity(e).despawn(); } }
    let hiver = saison::Saison::de(&p.b).hiver();
    for (de, s) in &neuves {
        let (w, q) = (&p.b.w, &p.b.w.personnes[s.qui]);
        let ans = w.poids_des_ans(s.qui) + (s.qui % 7) as i32;
        let garde = w.est_garde(s.qui) || q.metier == Metier::Chevalier && q.maison.is_none();
        let masque = w.masque_de(s.qui).map(|m| m.tenue);
        let (moi, pelerin, vielle) = (s.qui == p.b.moi, masque == Some(Tenue::Pelerin) || w.pelerins.iter().any(|k| k.qui == s.qui), w.est_menestrel(s.qui));
        let habit = teinte(silhouettes::habit(w, s.qui, p.b.moi, &f.maisons));
        // Au village, chacun a sa laine : la couleur du métier, passée dans une teinture.
        let commun = !moi && !garde && !pelerin && !vielle && masque.is_none() && q.maison.is_none() && matches!(q.metier, Metier::Paysan | Metier::Artisan);
        let k = Mise {
            habit: if commun { meler(habit, TEINTURES[(sort(s.qui as i32, 3, 70) * 5.99) as usize], 0.62) } else { habit }, peau: PEAUX[s.qui % 4],
            poil: match ans { ..=47 => CHEVEUX[s.qui * 7 % 6], 48..=60 => rvb(0x9a9592), _ => rvb(0xe0dbd2) },
            metier: q.metier, femme: q.sexe == Sexe::F, noble: q.maison.is_some() && masque.is_none(), garde, robe: q.sexe == Sexe::F && !garde || q.metier == Metier::Pretre,
            pelerin, barbe: q.sexe == Sexe::H && w.age(s.qui) > 24 && s.qui % 5 < 3, balafre: q.balafres[0], ans: s.qui as i32, age: w.age(s.qui),
            canne: w.declin(s.qui) >= 18, vielle, hiver, manteau: hiver && q.manteau && !garde && q.maison.is_none(), echarpe: w.employeur(s.qui).and_then(|m| f.maisons.get(m)).map(|c| teinte(*c)),
            armure: silhouettes::armure(&p.b, s.qui),
        };
        let [corps, bras, jambe] = modeler(&k).map(|m| mailles.add(m));
        let m = || MeshMaterial3d(a.gens.clone());
        c.spawn((Pantin { de, pas: s.qui as f32, ici: s.apres }, Transform::default(), Visibility::Hidden)).with_children(|c| {
            c.spawn((Membre::Corps, Mesh3d(corps), m(), Transform::default()));
            c.spawn((Membre::Tete, Visage { mise: k, vues: HashMap::default() }, Mesh3d(r.ombre.clone()), m(), Transform::default()));
            c.spawn((Membre::Ombre, Mesh3d(r.ombre.clone()), MeshMaterial3d(a.ombre.clone()), NotShadowCaster, Transform::default()));
            for x in [-1.0, 1.0] {
                c.spawn((Membre::Jambe(x), Mesh3d(jambe.clone()), m(), Transform::from_xyz(x * 0.15, 0.70, 0.0)));
                c.spawn((Membre::Bras(x), Mesh3d(bras.clone()), m(), Transform::from_xyz(x * 0.40, 1.44, 0.0)));
            }
            for x in [-1.0, 1.0] {
                c.spawn((Membre::Bois(x, true), Mesh3d(r.bras.clone()), m(), Transform::from_xyz(x * 0.40, 1.44, 0.0), Visibility::Hidden));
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

/// Un des seize côtés d'où l'on voit quelqu'un, et l'angle qui va avec.
fn lever(x: f32, z: f32) -> (f32, f32) { let c = (x.atan2(z) / TAU * 16.0).round(); (c, c / 16.0 * TAU) }

impl Visage {
    /// La tête vue de ce côté : peinte la première fois, gardée ensuite.
    fn vue(&mut self, cote: f32, tour: f32, etat: visages::Etat, mailles: &mut Assets<Mesh>) -> Handle<Mesh> {
        let (mise, vues) = (&self.mise, &mut self.vues);
        let debout = etat == visages::Etat::Debout;
        vues.entry((cote.rem_euclid(16.0) as i32, etat)).or_insert_with(|| mailles.add(visages::peindre(mise, Quat::from_rotation_y(tour) * Quat::from_rotation_x(if debout { 0.0 } else { -FRAC_PI_2 }), etat))).clone()
    }
}

pub fn animer(
    p: Res<Partie>, poids: Res<crate::poids::Poids>, temps: Res<Time>, a: Res<Atelier>, mut pantins: Query<(&mut Pantin, &mut Transform, &mut Visibility, &Children), (Without<Membre>, Without<Piece>)>,
    silhouettes: Query<(&Transform, &Visibility, Option<&Silhouette>, &Children, Has<Mule>), (Without<Pantin>, Without<Membre>)>, pieces: Query<(&Piece, &Transform, &Visibility), (Without<Pantin>, Without<Membre>)>,
    plaies: Query<&Visibility, (Or<(With<betes::Plaie>, With<animaux::Meurtri>)>, Without<Pantin>, Without<Membre>)>,
    mut membres: Query<(&Membre, &mut Transform, &mut Visibility, &mut MeshMaterial3d<Matiere>, Option<(&mut Visage, &mut Mesh3d)>), (Without<Pantin>, Without<Piece>)>, mut mailles: ResMut<Assets<Mesh>>,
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
        let (cote, tour) = lever(tour.sin(), tour.cos());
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
                let Ok((m, mut mt, mut mv, mut mm, _)) = membres.get_mut(e) else { continue };
                if *m == Membre::Ombre { mv.set_if_neq(montrer(!mort)); mt.translation.y = 0.03 - souffle; continue; }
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
        // Au lit : la case, et vers où est l'oreiller.
        let lit = case.and_then(|c| p.b.plan.dans(c).and_then(|b| p.b.plan.batiments[b].piece.as_ref()).filter(|b| b.lits.contains(&c)).map(|b| (c, b.vers)));
        let nage = p.b.dans_l_eau(qui);
        let (epaule, titube) = (p.b.porteur(qui).is_some(), p.b.titube(qui) && !couche);
        // On tombe en quelques images, pas en glissant.
        let chute = (poids.de(qui).chute * 5.0).round() / 5.0;
        let borde = lit.filter(|_| couche && chute > 0.9 && p.b.porteur(qui).is_none());
        if let Some((c, vers)) = borde {
            // Il n'a que la tête hors des draps.
            let la = decor::lieu(c.0 as f32 + 0.5 + 0.20 * vers.0 as f32, c.1 as f32 + 0.5 + 0.20 * vers.1 as f32) + Vec3::Y * 0.60;
            let (cote, tour) = lever(-vers.0 as f32, -vers.1 as f32);
            *t = Transform::from_translation(la);
            for e in enfants.iter() {
                let Ok((m, mut mt, mut mv, _, visage)) = membres.get_mut(e) else { continue };
                mv.set_if_neq(montrer(*m == Membre::Tete));
                let Some((mut v, mut maille)) = visage else { continue };
                *mt = Transform::from_xyz(0.0, ((temps.elapsed_secs() * 1.2 + k.de.index_u32() as f32).sin() * 0.6).round() * 0.03, 0.0);
                let vue = v.vue(cote, tour, visages::Etat::Borde, &mut mailles);
                if maille.0 != vue { maille.0 = vue; }
            }
            continue;
        }
        let haut = if nage { -1.70 } else if epaule { 1.25 } else if couche { if lit.is_some() { 0.75 } else { 0.28 * chute } } else if a_cheval { 0.85 } else { souffle };
        *t = Transform::from_translation(ou + Vec3::Y * haut).with_scale(Vec3::splat(taille)).with_rotation(Quat::from_rotation_y(tour) * if couche && !nage { Quat::from_rotation_x(-FRAC_PI_2 * chute) } else if titube { Quat::from_rotation_x(-0.30) }
            else { Quat::from_rotation_x((poids.de(qui).penche * 8.0).round() / 8.0 * 0.40) });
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
            let Ok((m, mut mt, mut mv, mut mm, visage)) = membres.get_mut(e) else { continue };
            if *m == Membre::Ombre { mv.set_if_neq(montrer(!couche && !nage && !epaule && !a_cheval)); *mt = Transform::from_xyz(0.0, (0.03 - haut) / taille, 0.0).with_rotation(t.rotation.inverse()); continue; }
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
                    *mt = Transform::from_translation(Vec3::new(-0.40, 1.44, 0.0) + droit * Vec3::Y * -0.50).with_rotation(droit * Quat::from_rotation_x(1.75));
                }

                Membre::Arc | Membre::Arbalete => {
                    let sien = if *m == Membre::Arc { Jet::Arc } else { Jet::Arbalete };
                    mv.set_if_neq(montrer(jet == sien && !nage && corps.is_some_and(|c| c.dedans.is_none())));
                    // Tendu devant soi, ou en travers du dos.
                    *mt = if tend { Transform::from_xyz(0.18, 1.42, 0.62) } else if sien == Jet::Arc { Transform::from_xyz(0.0, 1.12, -0.32).with_rotation(Quat::from_rotation_z(0.6) * Quat::from_rotation_y(std::f32::consts::PI)) } else { Transform::from_xyz(0.0, 1.15,
                        -0.36).with_rotation(Quat::from_rotation_z(0.5) * Quat::from_rotation_x(-FRAC_PI_2)) };
                }
                Membre::Seau => { mv.set_if_neq(montrer(seau)); }
                Membre::Tete => {
                    let Some((mut v, mut maille)) = visage else { continue };
                    // Une tête est un dessin : elle reste droite face à nous, à sa taille, et c'est l'image qui tourne.
                    *mt = Transform::from_xyz(0.0, 1.79 + souffle * 0.5, 0.0).with_rotation(t.rotation.inverse()).with_scale(Vec3::splat(1.0 / taille));
                    let vue = v.vue(cote, tour, if couche && !nage && chute > 0.5 { visages::Etat::Etendu } else { visages::Etat::Debout }, &mut mailles);
                    if maille.0 != vue { maille.0 = vue; }
                }
                // Une robe balance avec le pas.
                Membre::Corps => mt.rotation = Quat::from_rotation_z(foulee * 0.07),
                Membre::Ballots | Membre::Ombre => {}
            }
        }
    }
}

/// Une bête à quatre pattes, par ses mesures : la moitié de sa longueur, la hauteur des pattes, le tour du ventre, où monte le cou, la tête, le museau.
#[derive(Clone, Copy)]
struct Bete { l: f32, h: f32, r: f32, cou: Vec2, tete: f32, museau: f32, poil: Teinte, crin: Teinte }
const CHIEN: Bete = Bete { l: 0.36, h: 0.42, r: 0.17, cou: Vec2::new(0.25, 0.14), tete: 0.165, museau: 0.14, poil: LIN, crin: LIN };
const LOUP: Bete = Bete { l: 0.56, h: 0.62, r: 0.24, cou: Vec2::new(0.26, 0.24), tete: 0.21, museau: 0.21, poil: rvb(0x6b6c76), crin: rvb(0x44444e) };
const OURS: Bete = Bete { l: 0.88, h: 0.66, r: 0.52, cou: Vec2::new(0.06, 0.44), tete: 0.36, museau: 0.27, poil: rvb(0x5c3d28), crin: rvb(0x3f281c) };
const CERF: Bete = Bete { l: 0.64, h: 0.98, r: 0.27, cou: Vec2::new(0.72, 0.30), tete: 0.18, museau: 0.20, poil: rvb(0x9a6438), crin: rvb(0x6a4428) };
/// Trop maigre et trop haute sur pattes, couleur d'os.
const BLEME: Bete = Bete { l: 0.76, h: 1.02, r: 0.21, cou: Vec2::new(0.42, 0.34), tete: 0.20, museau: 0.28, poil: rvb(0xc0d3da), crin: rvb(0x8eadc4) };
const CHEVAL: Bete = Bete { l: 0.94, h: 1.10, r: 0.42, cou: Vec2::new(0.84, 0.48), tete: 0.21, museau: 0.34, poil: rvb(0x73432a), crin: rvb(0x231a16) };

/// Le corps, puis les pattes par paires croisées. `queue` : elle tombe, ou elle se dresse.
fn quadrupede([c, a, b]: [&mut Glaise; 3], q: Bete, cheval: bool, queue: f32) {
    let Bete { l, h, r, cou, tete, museau, poil, crin } = q;
    let v = Vec3::new;
    let ventre = eclairer(poil, 0.84);
    c.boule(v(0.0, h + r * 0.45, -l * 0.05), v(r * 0.94, r, l * 0.78), poil);
    c.boule(v(0.0, h + r * 0.55, l * 0.52), v(r * 0.92, r * 1.12, l * 0.42), poil);
    c.boule(v(0.0, h + r * 0.55, -l * 0.60), v(r * 0.96, r * 1.06, l * 0.42), poil);
    c.boule(v(0.0, h + r * 0.05, 0.0), v(r * 0.74, r * 0.72, l * 0.70), ventre);
    // Le cou, la tête, le museau.
    let (epaule, nuque) = (v(0.0, h + r * 0.95, l * 0.72), v(0.0, h + r + cou.x, l * 0.80 + cou.y));
    for k in 0..6 { let t = k as f32 / 5.0; let m = epaule.lerp(nuque, t); c.boule(m, Vec3::splat((r * 0.74) * (1.0 - t) + tete * 0.86 * t), poil); if cheval && k > 0 { c.boite(m + v(0.0, tete * 0.62, -tete * 0.95), v(0.09, 0.30, 0.20), crin); } }
    c.boule(nuque + v(0.0, 0.0, tete * 0.35), v(tete * 0.88, tete * 0.90, tete), poil);
    let bout = nuque + v(0.0, -museau * 0.42, tete * 0.70 + museau * 0.70);
    c.boule(bout, v(tete * 0.55, tete * 0.52, museau * 0.80), if cheval { eclairer(poil, 0.86) } else { meler(poil, crin, 0.35) });
    c.boite(bout + v(0.0, tete * 0.20, museau * 0.72), v(tete * 0.46, tete * 0.36, tete * 0.30), rvb(0x241a1e));
    for x in [-1.0, 1.0] {
        c.fut(nuque + v(x * tete * 0.55, tete * 0.45, -tete * 0.05), tete * 0.34, 0.01, tete * if cheval { 1.0 } else { 0.95 }, 5, crin);
        c.boite(nuque + v(x * tete * 0.74, tete * 0.18, tete * 0.80), Vec3::splat(0.07), rvb(0x1a1418));
    }
    // La queue : trois touffes, de plus en plus fines.
    let n = if cheval { 5 } else { 4 };
    for k in 0..n {
        let t = k as f32; let pas = r * if cheval { 0.62 } else { 0.72 };
        c.boule(v(0.0, h + r * 0.9 + pas * t * queue, -l * 0.98 - pas * t * (1.0 - queue.abs()).max(0.12) - 0.03), Vec3::splat(r * if cheval { 0.30 } else { 0.40 } * (1.0 - 0.13 * t)), if k + 1 == n && !cheval { eclairer(crin, 1.2) } else { crin });
    }
    for (g, d) in [(a, 1.0f32), (b, -1.0)] { for x in [-1.0, 1.0] {
        let m = v(x * r * 0.56, 0.0, x * d * l * 0.66);
        g.fut(m - Vec3::Y * h, r * 0.17, r * 0.24, h * 0.55, 6, ventre); g.fut(m - Vec3::Y * h * 0.46, r * 0.23, r * 0.36, h * 0.62, 6, eclairer(poil, 0.92));
        g.boite(m + v(0.0, -h + r * 0.14, r * 0.08), v(r * 0.46, r * 0.28, r * 0.60), if cheval { rvb(0x2a2024) } else { eclairer(crin, 0.80) });
    } }
}

pub fn lacher(mut c: Commands, p: Res<Partie>, a: Res<Atelier>, r: Res<Rayon>, mut mailles: ResMut<Assets<Mesh>>, fauves: Query<(Entity, &betes::Fauve), Added<betes::Fauve>>, betail: Query<(Entity, &animaux::Bestial), Added<animaux::Bestial>>, mule: Query<Entity, Added<Mule>>) {
    // La bête, si elle a du cheval, sa queue, sa ramure, sa selle.
    let mut neuves = vec![];
    for (e, k) in &fauves {
        if let Some(b) = p.b.betes.iter().find(|b| b.id == k.id) {
            let (q, cheval, queue) = match b.espece { Espece::Loup => (LOUP, false, -0.55), Espece::Ours => (OURS, false, 0.0), Espece::Cerf => (CERF, false, 0.2), Espece::Bleme => (BLEME, false, -0.8) }; neuves.push((e, q, cheval, queue, b.espece == Espece::Cerf && b.id % 2 == 0, false));
        }
    }
    for (e, k) in &betail {
        let q = &p.b.w.animaux[k.animal];
        let (poil, crin) = [(rvb(0x7d4a2e), rvb(0x2a1e1a)), (rvb(0x413c46), rvb(0x211d28)), (rvb(0x9a9a9c), rvb(0x5e5e66)), (rvb(0xab6431), rvb(0xd0ab70)), (rvb(0xdcd5c6), rvb(0xa99c88))][q.robe as usize % 5];
        let cheval = q.espece == Betail::Cheval;
        neuves.push((e, Bete { poil, crin, ..if cheval { CHEVAL } else { CHIEN } }, cheval, if cheval { -0.9 } else { 0.75 }, false, cheval));
    }
    for e in &mule { neuves.push((e, Bete { l: 0.82, h: 0.96, r: 0.37, cou: Vec2::new(0.62, 0.42), poil: rvb(0x755c49), crin: rvb(0x3a2c24), ..CHEVAL }, true, -0.9, false, true)); }
    let la_mule: Vec<Entity> = mule.iter().collect();
    for (de, q, cheval, queue, ramure, selle) in neuves {
        let (mut corps, mut x, mut y) = (Glaise::default(), Glaise::default(), Glaise::default());
        quadrupede([&mut corps, &mut x, &mut y], q, cheval, queue);
        let Bete { l, h, r: gros, .. } = q;
        if selle { corps.boule(Vec3::new(0.0, h + gros * 0.62, -0.05), Vec3::new(gros * 1.02, gros * 0.90, 0.42), rvb(0x8f3a2c)); corps.boule(Vec3::new(0.0, h + gros * 1.05, -0.05), Vec3::new(gros * 0.62, gros * 0.55, 0.32), CUIR); }
        // Des bois qui s'ouvrent, et trois andouillers chacun.
        if ramure {
            let pied = Vec3::new(0.0, h + gros + q.cou.x + 0.12, l * 0.80 + q.cou.y);
            for s in [-1.0, 1.0] {
                for (x, y, z, tour, e) in [(0.12, 0.0, 0.0, 0.75, 0.42), (0.40, 0.26, 0.0, 0.10, 0.46), (0.22, 0.12, 0.05, -0.25, 0.30), (0.40, 0.44, 0.02, 0.95, 0.24)] {
                    corps.sous(pied + Vec3::new(s * x, y, z), Quat::from_rotation_z(-s * tour), |g| g.fut(Vec3::ZERO, 0.045, 0.03, e, 5, rvb(0xe0c58a)));
                }
            }
        }
        // Les blêmes n'ont pas d'ombre.
        let bleme = fauves.get(de).is_ok_and(|(_, k)| p.b.betes.iter().any(|b| b.id == k.id && b.espece == Espece::Bleme));
        c.spawn((Pantin { de, pas: 0.0, ici: Vec2::ZERO }, Transform::default(), Visibility::Hidden)).with_children(|c| {
            let mut tronc = c.spawn((Membre::Corps, Mesh3d(mailles.add(corps.maille())), MeshMaterial3d(a.gens.clone()), Transform::default()));
            if bleme { tronc.insert(NotShadowCaster); }
            c.spawn((Membre::Ombre, Mesh3d(r.ombre.clone()), MeshMaterial3d(a.ombre.clone()), NotShadowCaster, Transform::from_scale(Vec3::new(gros * 2.2, 1.0, l * 2.6))));
            if la_mule.contains(&de) { c.spawn((Membre::Ballots, Mesh3d(r.ballots.clone()), MeshMaterial3d(a.gens.clone()), Transform::default(), Visibility::Hidden)); }
            for (g, s) in [(x, 1.0), (y, -1.0)] {
                let mut patte = c.spawn((Membre::Jambe(s), Mesh3d(mailles.add(g.maille())), MeshMaterial3d(a.gens.clone()), Transform::from_xyz(0.0, h, 0.0)));
                if bleme { patte.insert(NotShadowCaster); }
            }
        });
    }
}
