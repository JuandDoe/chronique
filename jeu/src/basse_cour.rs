//! Ce qui fait qu'un village a l'air habité : le bois contre les murs, le linge, les potagers, les charrettes, les poules, les étals du marché.
//! Rien que de l'image, la même pour les deux rendus : rien n'y barre le passage, et personne ne s'en sert.

use super::*;
use chronique::bulle::plan::{Case, Plan, Sol, Zone};
use foire::hasard;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Quoi { Charrette, Bois, Tonneaux, Linge, Potager, Meule, Banc }
/// Une chose posée là : son milieu en cases, et le quart de tour. L'axe long va d'est en ouest quand il est nul.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Objet { pub quoi: Quoi, pub ou: Vec2, pub tour: bool, pub n: u32 }

fn grain(a: i32, b: i32, n: i32) -> f32 { hasard((a as u32).wrapping_mul(7919) ^ (b as u32).wrapping_mul(104_729) ^ (n as u32).wrapping_mul(1_299_709)) }

/// Tout ce qui traîne dans un village, toujours aux mêmes places.
pub fn objets(plan: &Plan) -> Vec<Objet> {
    let mut v: Vec<Objet> = vec![];
    let mut pris: Vec<Zone> = vec![];
    // On ne pose rien sur un chemin, ni sur ce qui est déjà là.
    let mut poser = |quoi: Quoi, x: i32, y: i32, l: i32, h: i32| -> bool {
        let z = Zone { x, y, l, h };
        let libre = z.cases().all(|c| plan.sol(c) == Sol::Herbe && plan.dans(c).is_none() && pris.iter().all(|p| !p.contient(c)));
        if libre { pris.push(z); v.push(Objet { quoi, ou: Vec2::new(x as f32 + l as f32 / 2.0, y as f32 + h as f32 / 2.0), tour: h > l, n: (x * 131 + y * 17) as u32 }); }
        libre
    };
    for (n, b) in plan.batiments.iter().enumerate() {
        let (z, g) = (b.zone, |k: i32| grain(b.zone.x, b.zone.y, k));
        // Contre un mur : une chose longue de `l`, épaisse de `e`, à `d` pas du mur, du côté `s`.
        let contre = |s: i32, l: i32, e: i32, d: i32| match s % 4 {
            0 => (z.x + 1, z.y + z.h + d, l, e), 1 => (z.x + z.l + d, z.y + 1, e, l), 2 => (z.x + z.l - l - 1, z.y + z.h + d, l, e), _ => (z.x - d - e, z.y + z.h - l - 1, e, l),
        };
        let mut essayer = |quoi: Quoi, l: i32, e: i32, d: i32| { let s = (g(n as i32 + quoi as i32) * 4.0) as i32; (0..4).any(|k| { let (x, y, l, h) = contre(s + k, l, e, d); poser(quoi, x, y, l, h) }) };
        match b.usage {
            Usage::Logis => {
                essayer(Quoi::Potager, 4, 3, 1);
                if g(1) < 0.75 { essayer(Quoi::Bois, 2, 1, 0); }
                if g(2) < 0.45 { essayer(Quoi::Linge, 4, 1, 2); }
                if g(3) < 0.40 { essayer(Quoi::Banc, 2, 1, 0); }
                if g(4) < 0.30 { essayer(Quoi::Tonneaux, 2, 1, 0); }
            }
            Usage::Taverne => { essayer(Quoi::Tonneaux, 2, 1, 0); essayer(Quoi::Banc, 2, 1, 0); essayer(Quoi::Charrette, 3, 2, 1); }
            Usage::Forge => { essayer(Quoi::Bois, 2, 1, 0); essayer(Quoi::Charrette, 3, 2, 1); }
            Usage::Atelier | Usage::Grenier | Usage::Port | Usage::Mine => { essayer(Quoi::Charrette, 3, 2, 1); essayer(Quoi::Tonneaux, 2, 1, 0); }
            Usage::Chapelle => { essayer(Quoi::Banc, 2, 1, 0); }
            _ => {}
        }
    }
    for z in &plan.champs { for (x, y) in [(z.x - 3, z.y + 1), (z.x + z.l, z.y + z.h - 4), (z.x + 2, z.y - 3)] { if grain(x, y, 5) < 0.6 { poser(Quoi::Meule, x, y, 3, 3); } } }
    v
}

// ---------- Vues d'aplomb ----------

/// Dessine les choses dans le rendu simple : des rectangles et des ronds, posés sur la terre.
pub fn poser(c: &mut Commands, b: &Bulle, f: &Formes, neige: bool) {
    let blanc = |r: f32, v: f32, k: f32| { let c = Color::srgb(r, v, k); if neige { c.mix(&Color::srgb(0.90, 0.93, 0.97), 0.55) } else { c } };
    for o in objets(&b.plan) {
        let ou = ecran((o.ou.x * CASE as f32) as i32, (o.ou.y * CASE as f32) as i32);
        let tour = Quat::from_rotation_z(if o.tour { std::f32::consts::FRAC_PI_2 } else { 0.0 });
        let mut trait_ = |x: f32, y: f32, l: f32, h: f32, z: f32, k: Color| { c.spawn((Decor, Sprite::from_color(k, Vec2::new(l, h) * METRE), Transform::from_translation((ou + (tour * (Vec2::new(x, y) * METRE).extend(0.0)).truncate()).extend(2.0 + z)).with_rotation(tour))); };
        let nuit = Color::srgba(0.0, 0.0, 0.0, 0.28);
        let h = |k: u32| hasard(o.n * 13 + k);
        match o.quoi {
            Quoi::Potager => {
                trait_(0.0, 0.0, 3.6, 2.6, 0.0, blanc(0.34, 0.25, 0.16));
                for r in 0..4 { for k in 0..7 { let (a, y) = (h(r * 7 + k), -0.93 + 0.62 * r as f32); if a > 0.12 { trait_(-1.5 + 0.5 * k as f32, y, 0.26 + 0.14 * a, 0.24, 0.1, if r % 2 == 0 { blanc(0.30, 0.50 + 0.12 * a, 0.20) } else { blanc(0.46, 0.55 + 0.1 * a, 0.24) }); } } }
                for (x, y, l, e) in [(0.0, 1.38, 3.8, 0.08), (0.0, -1.38, 3.8, 0.08), (1.86, 0.0, 0.08, 2.8), (-1.86, 0.0, 0.08, 2.8)] { trait_(x, y, l, e, 0.2, blanc(0.44, 0.33, 0.21)); }
            }
            Quoi::Bois => { trait_(0.1, -0.1, 1.9, 0.8, 0.0, nuit); for r in 0..3 { for k in 0..6 { trait_(-0.78 + 0.31 * k as f32, -0.25 + 0.25 * r as f32, 0.28, 0.22, 0.1, blanc(0.46 + 0.16 * h(k + 6 * r), 0.33 + 0.10 * h(k + 6 * r), 0.20)); } } }
            Quoi::Banc => { trait_(0.08, -0.1, 1.7, 0.45, 0.0, nuit); trait_(0.0, 0.0, 1.7, 0.40, 0.1, blanc(0.52, 0.39, 0.25)); }
            Quoi::Linge => {
                for k in 0..4 { let l = 0.55 + 0.3 * h(k); let (r, v, bl) = [(0.90, 0.87, 0.80), (0.62, 0.36, 0.30), (0.86, 0.82, 0.70), (0.40, 0.48, 0.60)][(h(k + 9) * 3.99) as usize]; trait_(-1.25 + 0.85 * k as f32, -0.12, l, 0.30, 0.2, Color::srgb(r, v, bl)); }
                trait_(0.0, 0.02, 3.7, 0.05, 0.3, Color::srgb(0.75, 0.70, 0.58));
                for x in [-1.85, 1.85] { trait_(x, 0.0, 0.16, 0.16, 0.3, Color::srgb(0.32, 0.22, 0.13)); }
            }
            Quoi::Charrette => {
                trait_(0.15, -0.2, 2.2, 1.4, 0.0, nuit);
                for y in [-0.68, 0.68] { trait_(-0.2, y, 0.95, 0.14, 0.05, Color::srgb(0.24, 0.17, 0.11)); }
                trait_(-0.2, 0.0, 1.9, 1.15, 0.1, blanc(0.47, 0.34, 0.21));
                for k in 0..4 { trait_(-0.2, -0.40 + 0.27 * k as f32, 1.75, 0.03, 0.15, Color::srgb(0.30, 0.21, 0.13)); }
                for y in [-0.36, 0.36] { trait_(1.15, y, 0.95, 0.09, 0.1, Color::srgb(0.40, 0.28, 0.17)); }
                if o.n.is_multiple_of(2) { trait_(-0.35, 0.05, 1.2, 0.85, 0.2, blanc(0.78, 0.66, 0.34)); }
            }
            Quoi::Tonneaux | Quoi::Meule => {
                let ronds: Vec<(f32, f32, f32, Color)> = if o.quoi == Quoi::Meule { vec![(0.2, -0.25, 1.35, nuit), (0.0, 0.0, 1.30, blanc(0.70, 0.57, 0.28)), (-0.06, 0.08, 0.85, blanc(0.80, 0.67, 0.36)), (-0.10, 0.14, 0.30, blanc(0.60, 0.47, 0.22))] }
                    else { [-0.45, 0.42].into_iter().flat_map(|x| [(x + 0.08, -0.12, 0.42, nuit), (x, 0.0, 0.40, Color::srgb(0.26, 0.19, 0.13)), (x, 0.0, 0.34, blanc(0.55, 0.41, 0.26))]).collect() };
                for (k, (x, y, r, t)) in ronds.into_iter().enumerate() {
                    let r = r * METRE;
                    let v = ou + (tour * (Vec2::new(x, y) * METRE).extend(0.0)).truncate();
                    c.spawn((Decor, Sprite { image: f.rond.clone(), color: t, custom_size: Some(Vec2::splat(r * 2.0)), ..default() }, Transform::from_translation(v.extend(2.0 + k as f32 * 0.05))));
                }
            }
        }
    }
}

/// Un disque blanc aux bords nets, qu'on teinte.
pub fn rond() -> Image {
    const N: i32 = 48;
    let data = (0..N * N).flat_map(|i| { let (x, y) = ((i % N) as f32 + 0.5 - N as f32 / 2.0, (i / N) as f32 + 0.5 - N as f32 / 2.0); [255, 255, 255, ((N as f32 / 2.0 - x.hypot(y)).clamp(0.0, 1.0) * 255.0) as u8] }).collect();
    Image::new(bevy::render::render_resource::Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, data, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::RENDER_WORLD)
}

// ---------- Les poules et les cochons ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plume { Rousse, Blanche, Noire, Cochon }
#[derive(Component, Clone, Copy)]
pub struct Volaille { pub sorte: Plume, chez: Vec2, n: u32,
    /// Où elle est, en cases ; vers où elle regarde ; ce qu'elle a couru ; et si elle picore.
    pub ou: Vec2, pub vers: f32, pub pas: f32, pub picore: bool }

/// Combien de tics entre deux envies.
const ENVIE: u64 = 70;

/// Une cour sur deux a ses poules, une sur quatre son cochon.
fn cheptel(plan: &Plan) -> Vec<Volaille> {
    let mut v = vec![];
    for b in plan.batiments.iter().filter(|b| b.usage == Usage::Logis) {
        let g = |k: i32| grain(b.zone.x, b.zone.y, 40 + k);
        let chez = Vec2::new(b.porte.0 as f32 + 0.5, b.porte.1 as f32 + 0.5);
        let mut une = |sorte| { let n = v.len() as u32 * 97 + b.zone.x as u32; v.push(Volaille { sorte, chez, n, ou: chez, vers: 0.0, pas: 0.0, picore: false }); };
        if g(0) < 0.55 { for k in 0..3 + (g(1) * 3.0) as i32 { une(match (g(2 + k) * 6.0) as i32 { 0 => Plume::Noire, 1 | 2 => Plume::Blanche, _ => Plume::Rousse }); } }
        if g(9) < 0.25 { une(Plume::Cochon); }
    }
    v
}

fn passe(plan: &Plan, v: Vec2) -> bool { let c: Case = (v.x.floor() as i32, v.y.floor() as i32); plan.dans(c).is_none() && matches!(plan.sol(c), Sol::Herbe | Sol::Chemin | Sol::Place) }

pub fn elever(mut c: Commands, p: Res<Partie>, f: Res<Formes>, vieux: Query<Entity, With<Volaille>>, mut vue: Local<Option<u32>>) {
    if *vue == Some(p.b.scene) { return; }
    *vue = Some(p.b.scene);
    for e in &vieux { c.entity(e).despawn(); }
    if p.b.route.is_some() || p.b.desert() { return; }
    for k in cheptel(&p.b.plan) {
        let (corps, tete, l) = match k.sorte {
            Plume::Rousse => (Color::srgb(0.62, 0.34, 0.16), Color::srgb(0.70, 0.42, 0.20), 0.42),
            Plume::Blanche => (Color::srgb(0.90, 0.87, 0.80), Color::srgb(0.93, 0.91, 0.86), 0.42),
            Plume::Noire => (Color::srgb(0.17, 0.16, 0.20), Color::srgb(0.24, 0.22, 0.27), 0.42),
            Plume::Cochon => (Color::srgb(0.80, 0.58, 0.50), Color::srgb(0.84, 0.63, 0.55), 1.05),
        };
        let bec = if k.sorte == Plume::Cochon { Color::srgb(0.68, 0.45, 0.40) } else { Color::srgb(0.75, 0.16, 0.12) };
        let m = l * METRE;
        c.spawn((k, Transform::default(), Visibility::Hidden)).with_children(|c| {
            for (x, y, l, h, z, t) in [(0.06, -0.10, 0.75, 1.05, -0.1, Color::srgba(0.0, 0.0, 0.0, 0.30)), (0.0, 0.0, 0.66, 1.0, 0.0, corps), (0.0, 0.52, 0.36, 0.40, 0.1, tete), (0.0, 0.70, 0.13, 0.20, 0.2, bec), (0.0, -0.55, 0.30, 0.34, 0.05, tete)] {
                c.spawn((Sprite { image: f.rond.clone(), color: t, custom_size: Some(Vec2::new(l, h) * m), ..default() }, Transform::from_xyz(x * m, y * m, z)));
            }
        });
    }
}

/// Elles vont d'une envie à l'autre, et détalent quand on passe. Tout vient du tic : la même minute, les mêmes poules.
pub fn picorer(p: Res<Partie>, temps: Res<Time>, mut la: Query<(&mut Volaille, &mut Transform, &mut Visibility)>) {
    if la.is_empty() { return; }
    let (b, dt) = (&p.b, if p.pause || p.page.is_some() { 0.0 } else { temps.delta_secs().min(0.1) });
    let dehors = (6..20).contains(&b.heure().0) && !matches!(b.ciel(), Ciel::Tempete | Ciel::Neige);
    let gens: Vec<Vec2> = b.corps.iter().filter(|c| c.dedans.is_none()).map(|c| Vec2::new(c.x as f32, c.y as f32) / CASE as f32).collect();
    for (mut k, mut t, mut v) in &mut la {
        v.set_if_neq(if dehors { Visibility::Inherited } else { Visibility::Hidden });
        if !dehors || dt == 0.0 { continue; }
        let cochon = k.sorte == Plume::Cochon;
        let envie = ((b.tic + k.n as u64 * 11) / ENVIE) as u32;
        let (a, r) = (hasard(envie.wrapping_mul(31) ^ k.n.wrapping_mul(7)), hasard(envie.wrapping_mul(17) ^ k.n.wrapping_mul(13)));
        let mut but = k.chez + Vec2::from_angle(a * std::f32::consts::TAU) * (0.8 + 2.6 * r);
        let mut allure = if cochon { 0.5 } else { 0.9 };
        if let Some(&q) = gens.iter().filter(|q| q.distance(k.ou) < 1.4).min_by(|a, b| a.distance(k.ou).total_cmp(&b.distance(k.ou))) { but = k.ou + (k.ou - q).try_normalize().unwrap_or(Vec2::X) * 2.0; allure = if cochon { 1.2 } else { 3.2 }; }
        let d = but - k.ou;
        let pas = d.normalize_or_zero() * allure * dt;
        let marche = d.length() > 0.12 && passe(&b.plan, k.ou + pas);
        if marche { k.ou += pas; k.pas += allure * dt; k.vers = (-d.y).atan2(d.x) - std::f32::consts::FRAC_PI_2; }
        k.picore = !marche && (b.tic + k.n as u64 * 5) % 26 < 9;
        let v = ecran((k.ou.x * CASE as f32) as i32, (k.ou.y * CASE as f32) as i32);
        t.translation = v.extend(9.2);
        t.rotation = t.rotation.slerp(Quat::from_rotation_z(k.vers), 0.25);
        t.scale = Vec3::new(1.0, if k.picore { 0.86 } else { 1.0 }, 1.0);
    }
}

// ---------- Le marché ----------

/// Un étal qu'on ne sort que les jours de marché.
#[derive(Component)]
pub struct Marche;
/// Les étals sortis : une poignée, le long des bords.
pub fn etals(b: &Bulle) -> Vec<(usize, (f32, f32, f32))> {
    if b.route.is_some() || b.desert() || b.foire_ouverte() { return vec![]; }
    foire::etals(b.plan.place).into_iter().enumerate().filter(|(n, e)| matches!(n, 0 | 1 | 2 | 4 | 5 | 9) && b.plan.sol((e.0 as i32, e.1 as i32)) == Sol::Place).collect()
}
pub fn marcher(p: Res<Partie>, mut la: Query<&mut Visibility, With<Marche>>) {
    let ouvert = (7..14).contains(&p.b.heure().0) && p.b.jour_de_marche();
    for mut v in &mut la { v.set_if_neq(if ouvert { Visibility::Inherited } else { Visibility::Hidden }); }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rien ne traîne sur un chemin, un seuil ou un toit, et chaque village a de quoi regarder.
    #[test]
    fn rien_ne_barre_le_passage() {
        for graine in 1..=3 {
            let w = partie::Depart::monde(graine, 5);
            for l in 0..w.lieux.len() {
                let plan = Plan::new(&w, l);
                let v = objets(&plan);
                assert_eq!(v, objets(&plan));
                assert!(w.lieux[l].hameau.is_some() || v.len() >= 12, "{} : {}", w.lieux[l].nom, v.len());
                for o in &v { let c = (o.ou.x as i32, o.ou.y as i32); assert!(plan.sol(c) == Sol::Herbe && plan.dans(c).is_none() && !plan.batiments.iter().any(|b| b.porte == c), "{o:?}"); }
            }
        }
    }
}
