//! Le poids des coups : le corps qui part avec le bras, celui qui recule, celui qui tombe, et le bref arrêt quand cela frappe fort.
//! Rien que de l'image : la bulle ne sait pas qu'on la regarde. Les deux rendus s'en servent, le pixel à travers les silhouettes du simple.
//!
//! Repères : Le poids des coups à l'écran : élan, recul, chute, arrêt bref ; lu par les deux rendus (`Coup.par` dit d'où vient le coup).

use super::*;

/// Où en est un corps. `ecart` : son décalage à l'écran, en mètres ; `penche` : vers l'avant (1) ou l'arrière (-1) ; `chute` : 0 debout, 1 étendu ; `bras` : où en est le geste, une fois le coup parti.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Etat { pub ecart: Vec2, pub penche: f32, pub chute: f32, pub bras: Option<f32> }
const CALME: Etat = Etat { ecart: Vec2::ZERO, penche: 0.0, chute: 1.0, bras: None };

/// En tics : le bras reste au bout de son coup, puis revient ; celui qui l'a pris recule, puis se reprend ; on tombe.
const TENU: f32 = 3.0;
const REVENU: f32 = 8.0;
const SECOUE: f32 = 9.0;
const TOMBE: f32 = 7.0;

#[derive(Resource, Default)]
pub struct Poids { etats: HashMap<Pid, Etat>,
    /// Quand chacun est tombé, et ceux qu'on a vus debout.
    tombes: HashMap<Pid, u64>, debout: std::collections::HashSet<Pid>, scene: u32,
    /// Les pas de temps qu'on retient encore.
    arret: u32, pub fige: bool, vu: u64 }

impl Poids {
    pub fn de(&self, q: Pid) -> Etat { self.etats.get(&q).copied().unwrap_or(CALME) }
    /// La part du tic en cours. Le monde arrêté, le geste reste où il est.
    pub fn fraction(&self, t: &Time<Fixed>) -> f32 { if self.fige { 1.0 } else { t.overstep_fraction() } }
    pub fn retenir(&mut self) -> bool { let r = self.arret > 0; self.arret = self.arret.saturating_sub(1); r }
    /// Un vingtième de seconde pour un bon coup que donne ou que prend celui qu'on mène, deux pour un coup terrible.
    pub fn arreter(&mut self, b: &Bulle) {
        let fort = b.coups.iter().filter(|k| k.tic > self.vu && (k.sur == b.mene || k.par.is_some_and(|p| p.0 == b.mene))).map(|k| k.degats).max().unwrap_or(0);
        self.vu = b.tic;
        self.arret = match fort { ..=9 => 0, 10..=24 => 1, _ => 2 };
    }
}

/// Le corps de celui qui frappe : il se ramasse, puis part avec le bras. `reste` : les tics avant que le coup porte.
fn elan(reste: f32) -> f32 { let f = 1.0 - (reste / ELAN as f32).clamp(0.0, 1.0); if f < 0.55 { -(f / 0.55).max(if reste > ELAN as f32 { 1.0 } else { 0.0 }) } else { -1.0 + 2.0 * ((f - 0.55) / 0.45).powi(2) } }
/// Celui qui prend le coup part d'un bloc, et revient doucement.
fn secousse(age: f32) -> f32 { if age < 1.0 { age.max(0.0) } else { (1.0 - (age - 1.0) / (SECOUE - 1.0)).clamp(0.0, 1.0).powi(2) } }

pub fn peser(p: Res<Partie>, temps: Res<Time<Fixed>>, mut poids: ResMut<Poids>) {
    let b = &p.b;
    let poids = &mut *poids;
    if poids.scene != b.scene { (poids.scene, poids.vu) = (b.scene, b.tic); poids.tombes.clear(); poids.debout.clear(); }
    let t = b.tic as f32 + poids.fraction(&temps) - 1.0;
    // On ne montre la chute que de ceux qu'on a vus debout.
    for c in &b.corps {
        if b.a_terre(c.qui) { if poids.debout.remove(&c.qui) { poids.tombes.insert(c.qui, b.tic); } } else { poids.debout.insert(c.qui); poids.tombes.remove(&c.qui); }
    }
    for d in &b.depouilles { if poids.debout.remove(&d.qui) { poids.tombes.insert(d.qui, b.tic); } }
    poids.etats.clear();
    let vers = |de: (i32, i32), a: (i32, i32)| (ecran(a.0, a.1) - ecran(de.0, de.1)).normalize_or_zero();
    for c in b.corps.iter().filter(|c| c.dedans.is_none()) {
        if let Some(x) = c.elan() {
            let k = elan(x as f32 - 1.0 - t);
            let cap = Vec2::new(c.cap.0 as f32, -c.cap.1 as f32).normalize_or_zero();
            poids.etats.insert(c.qui, Etat { ecart: cap * if k < 0.0 { 0.12 } else { 0.30 } * k, penche: k, ..CALME });
        }
    }
    for k in &b.coups {
        let age = t - k.tic as f32 + 1.0;
        if age > SECOUE { continue; }
        // Celui qui a frappé de près : au bout de son geste, un instant.
        if let Some((q, x, y)) = k.par && age < REVENU && (k.x - x).abs().max((k.y - y).abs()) < 3 * CASE && b.corps_de(q).is_some_and(|c| c.elan().is_none()) && !b.a_terre(q) {
            let reste = 1.0 - ((age - TENU) / (REVENU - TENU)).clamp(0.0, 1.0);
            let e = poids.etats.entry(q).or_insert(CALME);
            (e.ecart, e.penche) = (e.ecart + vers((x, y), (k.x, k.y)) * 0.30 * reste, reste);
            // Au repos, le bras est à mi-course.
            e.bras = Some(0.577 + 0.423 * reste);
        }
        if k.sur == usize::MAX { continue; }
        let force = match k.degats { ..0 => 0.12, 0 => 0.0, n => (0.10 + n as f32 / 55.0).min(0.55) };
        let Some((_, x, y)) = k.par else { continue };
        let e = poids.etats.entry(k.sur).or_insert(CALME);
        let (dir, s) = (vers((x, y), (k.x, k.y)), secousse(age));
        e.ecart += dir * force * s;
        // Frappé de face, on part en arrière ; dans le dos, en avant.
        let face = b.corps_de(k.sur).map_or(-1.0, |c| Vec2::new(c.cap.0 as f32, -c.cap.1 as f32).normalize_or_zero().dot(dir));
        e.penche = (e.penche + face * s * (force * 2.4).min(1.0)).clamp(-1.0, 1.0);
    }
    for (&q, &d) in &poids.tombes {
        // De plus en plus vite, et d'un coup à la fin.
        let k = ((t - d as f32 + 1.0) / TOMBE).clamp(0.0, 1.0);
        poids.etats.entry(q).or_insert(CALME).chute = k * k;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_coup_a_un_avant_et_un_apres() {
        // On se ramasse, puis on part ; un coup appuyé se retient plus longtemps.
        assert!(elan(ELAN as f32).abs() < 0.01 && elan(18.0) == -1.0 && elan(3.5) < -0.8 && elan(0.0) > 0.99);
        assert!(secousse(0.0) == 0.0 && secousse(1.0) == 1.0 && secousse(4.0) < 0.5 && secousse(SECOUE) == 0.0);
    }
}
