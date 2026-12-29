//! Le bateau des gens de la mer : il remonte le fleuve, accoste, et repart.

use super::*;
use chronique::bulle::{plan::{Plan, Sol}, TICS_PAR_SECONDE};
use std::f32::consts::{FRAC_PI_2, PI};

/// La coque, et tout ce qu'elle porte.
#[derive(Component)]
pub struct Bateau;
/// Une rame qui pivote sur la coque : son côté, et où en est sa pale, de -1 levée à 1 plongée.
#[derive(Component)]
pub struct Rame(f32, pub f32);
/// L'eau qu'il ouvre : un V qui part de l'étrave, d'autant plus large qu'il va vite.
#[derive(Component)]
pub struct Sillage;

const BOIS: Color = Color::srgb(0.30, 0.19, 0.11);

pub fn preparer(mut c: Commands, mut formes: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>) {
    let rond = formes.add(Circle::new(0.5));
    let mut teinte = |r: f32, v: f32, b: f32| teintes.add(Color::srgb(r, v, b));
    let (coque, pont, rouge, clair) = (teinte(0.22, 0.14, 0.08), teinte(0.42, 0.29, 0.17), teinte(0.56, 0.17, 0.13), teinte(0.80, 0.74, 0.58));
    c.spawn((Bateau, Transform::from_xyz(0.0, 0.0, 8.0), Visibility::Hidden)).with_children(|c| {
        // Longue et fine, la proue haute : dessinée vers le haut de l'écran.
        c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(coque), Transform::from_scale(Vec3::new(4.0 * METRE, 17.0 * METRE, 1.0))));
        c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(pont), Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::new(3.0 * METRE, 14.8 * METRE, 1.0))));
        for k in -4..=4 { c.spawn((Sprite::from_color(BOIS, Vec2::new(2.7, 0.28) * METRE), Transform::from_xyz(0.0, k as f32 * 1.35 * METRE, 0.2))); }
        // Un bouclier par rame, une couleur sur deux.
        for k in -4..=4 {
            for s in [-1.0, 1.0] {
                let large = 1.95 * (1.0 - (k as f32 / 7.4).powi(2)).sqrt();
                c.spawn((Rame(s, 0.0), Sprite::from_color(BOIS, Vec2::new(3.0, 0.12) * METRE), Anchor::CENTER_LEFT, Transform::from_xyz(s * (large - 0.1) * METRE, (k as f32 * 1.35 - 0.6) * METRE, 0.05)));
                c.spawn((Mesh2d(rond.clone()), MeshMaterial2d(if (k + (s > 0.0) as i32).rem_euclid(2) == 0 { rouge.clone() } else { clair.clone() }), Transform::from_xyz(s * large * METRE, k as f32 * 1.35 * METRE, 0.3).with_scale(Vec3::splat(0.95 * METRE))));
            }
        }
        // La voile, à demi carguée, et sa vergue.
        for k in -3..=3 { c.spawn((Sprite::from_color(if k % 2 == 0 { Color::srgb(0.84, 0.78, 0.62) } else { Color::srgb(0.60, 0.19, 0.15) }, Vec2::new(0.98, 1.7) * METRE), Transform::from_xyz(k as f32 * 0.96 * METRE, 0.6 * METRE, 0.4))); }
        c.spawn((Sprite::from_color(BOIS, Vec2::new(7.4, 0.26) * METRE), Transform::from_xyz(0.0, -0.25 * METRE, 0.5)));
        c.spawn((Sillage, Transform::from_xyz(0.0, 0.0, -0.1), Visibility::Hidden)).with_children(|c| for n in 0..6 { for s in [-1.0, 1.0] {
            let (n, blanc) = (n as f32, Color::srgba(0.74, 0.86, 0.88, 0.50 - 0.07 * n as f32));
            c.spawn((Sprite::from_color(blanc, Vec2::new(0.16 + 0.05 * n, 2.1) * METRE), Transform::from_xyz(s * (0.8 + 0.62 * n) * METRE, -(1.4 + 2.5 * n) * METRE, 0.0).with_rotation(Quat::from_rotation_z(s * 0.24))));
            // Et ce que la poupe laisse derrière elle.
            c.spawn((Sprite::from_color(blanc, Vec2::new(0.35, 0.9) * METRE), Transform::from_xyz(s * 0.4 * METRE, -(16.0 + 1.4 * n + 0.35 * s) * METRE, 0.0)));
        } });
    });
}

/// La route du grand bateau : le bout des planches, puis vers le large et vers d'où il vient ; et à combien de ce bout il s'arrête. Sur le plan, le sud est en bas.
#[derive(Clone, Copy)]
struct Route { bout: Vec2, large: Vec2, aval: Vec2, arret: f32 }
/// À quelle distance du bout du quai passe sa quille : la coque a deux mètres de chaque côté.
const ACCOSTE: f32 = 2.9;

impl Route {
    fn de(plan: &Plan) -> Option<Route> {
        let ((x, y), (dx, dy)) = plan.quai?;
        let large = Vec2::new(dx as f32, dy as f32).normalize();
        let r = Route { bout: Vec2::new(x as f32 + 0.5, y as f32 + 0.5), large, aval: large.perp(), arret: 0.0 };
        // Un pont, ou une route sur des planches, barre l'eau : il vient de l'autre côté, et s'arrête avant.
        let pont = |s: i32| (3..70).find(|&k| r.milieu(plan, s * k).is_some_and(|m| matches!(r.sol(plan, s * k, m), Sol::Pont | Sol::Ponton)));
        let arret = |k: i32| (9.4 - k as f32).max(0.0);
        Some(match (pont(1), pont(-1)) { (Some(k), _) => Route { aval: -r.aval, arret: arret(k), ..r }, (_, Some(k)) => Route { arret: arret(k), ..r }, _ => r })
    }
    fn sol(&self, plan: &Plan, long: i32, travers: f32) -> Sol { let c = self.bout + self.aval * long as f32 + self.large * travers; plan.sol((c.x.floor() as i32, c.y.floor() as i32)) }
    /// Le milieu de l'eau à tant de cases en aval : de combien il s'écarte du bout du quai.
    fn milieu(&self, plan: &Plan, long: i32) -> Option<f32> {
        let (n, s) = (-18..=18).map(|t| t as f32 * 0.5).filter(|&t| matches!(self.sol(plan, long, t), Sol::Eau | Sol::Ponton | Sol::Pont)).fold((0.0, 0.0), |(n, s), t| (n + 1.0, s + t));
        (n > 0.0).then_some(s / n)
    }
    /// Où passe sa quille : au milieu de l'eau, puis contre les planches, dans le sens où va le fleuve.
    fn ecart(&self, plan: &Plan, long: f32) -> f32 {
        /// On prend le milieu sur plus long que la coque : sinon le bateau suivrait chaque case.
        const LISSE: i32 = 11;
        let courant = |mut long: f32| loop {
            let ici = long.floor() as i32;
            let (p, s) = (ici - LISSE..=ici + LISSE + 1).filter_map(|k| Some(((LISSE as f32 - (k as f32 - long).abs()).max(0.0), self.milieu(plan, k)?))).fold((0.0, 0.0), |(p, s), (q, m)| (p + q, s + q * m));
            if p > 0.0 || long < 1.0 { break s / p.max(1.0); }
            // Passé le bord du pays, le fleuve continue tout droit.
            long -= 1.0;
        };
        let t = 1.0 - ((long - 6.0) / 16.0).clamp(0.0, 1.0);
        courant(long) + (ACCOSTE - courant(0.0)) * t * t * (3.0 - 2.0 * t)
    }
    /// Où il est, à tant de cases de l'arrêt.
    fn ici(&self, plan: &Plan, loin: f32) -> Vec2 { let long = loin + self.arret; self.bout + self.aval * long + self.large * self.ecart(plan, long) }
}

/// Où le passeur amarre sa barque, vers où elle regarde, et de quel côté du quai : contre le flanc des planches, là où il y a le plus d'eau. Le bout reste libre pour plus grand qu'elle.
pub fn amarre(plan: &Plan) -> Option<(Vec2, Vec2, f32)> {
    let ((x, y), (dx, dy)) = plan.quai?;
    let large = Vec2::new(dx as f32, dy as f32).normalize();
    // Deux planches de front ; en biais, un seul plancher tout droit.
    let (axe, demi) = if dx != 0 && dy != 0 { (Vec2::X * dx as f32 * 0.5, 0.85) } else {
        let (px, py) = (dy.abs(), dx.abs());
        [-1, 1].into_iter().find(|s| plan.sol((x + s * px, y + s * py)) == Sol::Ponton).map_or((Vec2::ZERO, 0.5), |s| (Vec2::new(px as f32, py as f32) * s as f32 * 0.5, 1.0))
    };
    let flanc = |(s, recul): (f32, f32)| Vec2::new(x as f32 + 0.5, y as f32 + 0.5) + axe - large * recul + large.perp() * s * (demi + 1.0);
    let mouille = |p: &(f32, f32)| (0..15).filter(|k| { let c = flanc(*p) + large * (k / 3 - 2) as f32 * 1.1 + large.perp() * (k % 3 - 1) as f32 * 0.6; plan.sol((c.x as i32, c.y as i32)) == Sol::Eau }).count();
    let la = [0.9, 1.4, 1.9].into_iter().flat_map(|r| [(-1.0, r), (1.0, r)]).max_by_key(mouille)?;
    Some((flanc(la), large, la.0))
}

/// Est-ce la place d'un bateau : du grand, au bout du quai, ou de la barque, à son flanc ? Rien n'y pousse, l'herbe passerait à travers leur pont.
pub fn mouillage(plan: &Plan, c: Vec2) -> bool {
    if plan.quai.is_none_or(|((x, y), _)| c.distance(Vec2::new(x as f32, y as f32)) > 14.0) { return false; }
    let Some(r) = Route::de(plan) else { return false };
    let long = (c - r.bout).dot(r.aval);
    (long - r.arret).abs() < 9.0 && ((c - r.bout).dot(r.large) - r.ecart(plan, long)).abs() < 2.5
        || amarre(plan).is_some_and(|(ou, cap, _)| (c - ou).dot(cap).abs() < 2.9 && (c - ou).perp_dot(cap).abs() < 1.3)
}

/// D'où il vient, et jusqu'où il s'en retourne : à tant de cases du quai, on ne le voit plus.
const LOIN: f32 = 72.0;

/// Il vient de l'aval par le milieu du fleuve, tourne avec lui, puis se range et ralentit en touchant les planches. Il s'en va à reculons : ces coques-là ont deux avants, et l'on n'a pas la place de virer.
pub fn voguer(p: Res<Partie>, temps: Res<Time>, mut quitte: Local<Option<(f32, u64)>>, mut bateau: Single<(&mut Transform, &mut Visibility), With<Bateau>>,
    mut rames: Query<(&mut Rame, &mut Transform), Without<Bateau>>, mut sillage: Single<(&mut Transform, &mut Visibility), (With<Sillage>, Without<Bateau>, Without<Rame>)>) {
    let ((ou, vu), (trace, ouverte)) = (&mut *bateau, &mut *sillage);
    // À combien du quai, et à quelle allure : de 1, lancé, à 0, arrêté ; et moins que rien, à reculons.
    let la = match p.b.bateau() {
        Some((.., reste)) => { let loin = LOIN * reste * reste; *quitte = Some((loin, p.b.tic)); Some((loin, reste)) }
        None => quitte.filter(|_| p.b.route.is_none()).and_then(|(loin, tic)| { let t = p.b.tic.checked_sub(tic)? as f32 / (30 * TICS_PAR_SECONDE) as f32; Some((loin + LOIN * t * t, -t)) }).filter(|l| l.0 < LOIN),
    };
    let Some(((loin, allure), r)) = la.and_then(|l| Some((l, Route::de(&p.b.plan)?))) else { *quitte = None; vu.set_if_neq(Visibility::Hidden); return };
    vu.set_if_neq(Visibility::Inherited);
    let houle = (temps.elapsed_secs() * 1.3).sin();
    let but = r.ici(&p.b.plan, loin) + r.large * houle * 0.12;
    // À l'écran, le haut est en haut.
    let cap = (r.ici(&p.b.plan, loin - 0.5) - r.ici(&p.b.plan, loin + 0.5)) * Vec2::new(1.0, -1.0);
    ou.translation = ecran((but.x * CASE as f32) as i32, (but.y * CASE as f32) as i32).extend(8.0);
    ou.rotation = Quat::from_rotation_z(cap.to_angle() - FRAC_PI_2 + houle * 0.012);
    // On nage en mesure, huit poses par seconde. Les derniers mètres se font sur l'élan, les rames couchées le long de la coque.
    let mesure = pixel::mesure::cadence(temps.elapsed_secs(), 8.0) * 2.9 * allure.signum();
    let couche = if allure < 0.0 { 1.0 + 20.0 * allure } else { 10.0 * (0.34 - allure) }.clamp(0.0, 1.0);
    for (mut r, mut t) in &mut rames {
        let arriere = (0.16 - 0.42 * mesure.cos()).lerp(1.42, couche);
        r.1 = mesure.sin() * (1.0 - couche);
        t.rotation = Quat::from_rotation_z(if r.0 > 0.0 { -arriere } else { PI + arriere });
    }
    let v = allure.abs().min(1.0);
    ouverte.set_if_neq(if v > 0.12 { Visibility::Inherited } else { Visibility::Hidden });
    **trace = Transform::from_xyz(0.0, 7.4 * METRE * allure.signum(), -0.1).with_rotation(Quat::from_rotation_z(if allure < 0.0 { PI } else { 0.0 })).with_scale(Vec3::new(0.2 + 0.8 * v, 0.8 + 0.3 * v, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use chronique::bulle::partie::Depart;

    /// La barque flotte de tout son long, contre les planches et jamais dessus. Le grand bateau a de l'eau sous la quille d'un bout à l'autre, et ne passe ni sur la berge ni à travers un pont.
    #[test]
    fn ils_flottent() {
        let (mut droits, mut biais, mut ponts) = (0, 0, 0);
        for graine in 1..=12 {
            let w = Depart::monde(graine, 40);
            for l in 0..w.lieux.len() {
                let plan = Plan::new(&w, l);
                let (Some(r), Some((ou, cap, _))) = (Route::de(&plan), amarre(&plan)) else { continue };
                *if cap.x * cap.y != 0.0 { &mut biais } else { &mut droits } += 1;
                ponts += (r.arret > 0.0) as usize;
                let eau = |c: Vec2| plan.sol((c.x.floor() as i32, c.y.floor() as i32)) == Sol::Eau || c.min_element() < 1.0 || c.max_element() > COTE as f32 - 1.0;
                for u in [-2.2, -1.1, 0.0, 1.1, 2.2] { for v in [-0.6, 0.0, 0.6] { let c = ou + cap * u + cap.perp() * v; assert!(eau(c), "graine {graine}, {} : la barque en {c}", w.lieux[l].nom); } }
                for loin in 0..48 {
                    let ici = |loin: f32| r.ici(&plan, loin);
                    let (c, vers) = (ici(loin as f32), (ici(loin as f32 - 0.5) - ici(loin as f32 + 0.5)).normalize());
                    for u in [-7.0, -3.5, 0.0, 3.5, 7.0] { assert!(eau(c + vers * u), "graine {graine}, {} : à {loin} du quai, la quille en {}", w.lieux[l].nom, c + vers * u); }
                }
            }
        }
        assert!(droits > 2 && biais > 2 && ponts > 0, "{droits} quais droits, {biais} en biais, {ponts} près d'un pont");
    }
}
