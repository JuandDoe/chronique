//! Les chevaux et les chiens, vus de dessus. Le cavalier se dessine par-dessus, comme tout le monde.

use super::*;

#[derive(Component)]
pub struct Bestial { pub animal: usize, avant: Vec2, apres: Vec2, morte: bool }
/// La selle, qu'on ne voit que lorsqu'on est à pied à côté.
#[derive(Component)]
pub struct Selle;
#[derive(Component)]
pub struct Meurtri;

#[derive(Resource)]
pub struct Robes { rond: Handle<Mesh>, chevaux: Vec<[Handle<ColorMaterial>; 2]>, chiens: Vec<[Handle<ColorMaterial>; 2]>, cuir: Handle<ColorMaterial>, rouge: Handle<ColorMaterial>, noir: Handle<ColorMaterial> }

pub fn preparer(mut c: Commands, mut mailles: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>) {
    let mut t = |r, v, b, a| teintes.add(Color::srgba(r, v, b, a));
    c.insert_resource(Robes {
        rond: mailles.add(Circle::new(0.5)),
        // Dans l'ordre des robes de la chronique : le poil, puis le crin.
        chevaux: vec![[t(0.45, 0.26, 0.14, 1.0), t(0.12, 0.09, 0.07, 1.0)], [t(0.17, 0.16, 0.17, 1.0), t(0.07, 0.07, 0.08, 1.0)], [t(0.56, 0.57, 0.58, 1.0), t(0.32, 0.33, 0.35, 1.0)], [t(0.64, 0.36, 0.17, 1.0), t(0.76, 0.52, 0.28, 1.0)], [t(0.88, 0.86, 0.81, 1.0), t(0.72, 0.69, 0.62, 1.0)]],
        chiens: vec![[t(0.42, 0.29, 0.18, 1.0), t(0.25, 0.17, 0.10, 1.0)], [t(0.16, 0.15, 0.15, 1.0), t(0.44, 0.31, 0.19, 1.0)], [t(0.52, 0.52, 0.52, 1.0), t(0.33, 0.33, 0.34, 1.0)], [t(0.66, 0.40, 0.20, 1.0), t(0.44, 0.25, 0.12, 1.0)], [t(0.87, 0.84, 0.77, 1.0), t(0.50, 0.36, 0.24, 1.0)]],
        cuir: t(0.34, 0.17, 0.09, 1.0),
        rouge: t(0.85, 0.10, 0.08, 0.6),
        noir: t(0.0, 0.0, 0.0, 0.30),
    });
}

/// Une silhouette par bête. Celle qui meurt ici y reste, couchée, tant qu'on ne s'en va pas.
pub fn amener(mut c: Commands, p: Res<Partie>, f: Res<Robes>, la: Query<(Entity, &Bestial)>, mut scene: Local<u32>) {
    let neuve = *scene != p.b.scene;
    *scene = p.b.scene;
    let mut couchees = vec![];
    for (e, k) in &la {
        let la = p.b.troupeau.iter().any(|b| b.animal == k.animal);
        let mort = p.b.w.animaux.get(k.animal).is_some_and(|a| a.mort.is_some());
        if neuve || !la && !k.morte { c.entity(e).despawn(); }
        if !neuve && !la && !k.morte && mort { couchees.push((k.animal, k.apres)); }
    }
    let debout = p.b.troupeau.iter().filter(|b| neuve || !la.iter().any(|(_, k)| k.animal == b.animal)).map(|b| (b.animal, ecran(b.x, b.y), false));
    for (a, v, morte) in debout.chain(couchees.into_iter().map(|(a, v)| (a, v, true))).collect::<Vec<_>>() {
        let q = &p.b.w.animaux[a];
        let cheval = q.espece == Betail::Cheval;
        let ([poil, crin], m) = if cheval { (&f.chevaux[q.robe as usize], 2.35 * METRE) } else { (&f.chiens[q.robe as usize], 1.05 * METRE) };
        // Le museau vers le haut : largeur, longueur, position, couleur.
        let mut corps = if cheval {
            vec![(0.34, 0.92, 0.0, -0.08, 0.0, poil), (0.38, 0.40, 0.0, -0.34, 0.05, poil), (0.20, 0.46, 0.0, 0.42, 0.10, poil), (0.07, 0.52, 0.0, 0.38, 0.15, crin), (0.15, 0.30, 0.0, 0.68, 0.20, poil), (0.10, 0.12, 0.0, 0.80, 0.22, crin),
                (0.05, 0.11, -0.07, 0.58, 0.25, crin), (0.05, 0.11, 0.07, 0.58, 0.25, crin), (0.11, 0.42, 0.03, -0.70, -0.1, crin)]
        } else {
            vec![(0.40, 0.95, 0.0, -0.05, 0.0, poil), (0.22, 0.60, 0.0, -0.10, 0.1, crin), (0.34, 0.36, 0.0, 0.50, 0.2, poil), (0.16, 0.26, 0.0, 0.68, 0.25, crin), (0.15, 0.22, -0.17, 0.46, 0.3, crin), (0.15, 0.22, 0.17, 0.46, 0.3, crin), (0.09, 0.45, 0.10, -0.65, -0.1, poil)]
        };
        if morte { for y in [-0.36, 0.24] { corps.push((0.44, 0.08, 0.34, y, -0.1, poil)); corps.push((0.40, 0.08, 0.32, y + 0.10, -0.1, crin)); } }
        c.spawn((Bestial { animal: a, avant: v, apres: v, morte }, Transform::from_translation(v.extend(if morte { 8.4 } else { 9.4 })), Visibility::Inherited)).with_children(|c| {
            c.spawn((Mesh2d(f.rond.clone()), MeshMaterial2d(f.noir.clone()), Transform::from_xyz(1.5, -2.5, -0.3).with_scale(Vec3::new(0.50 * m, 1.30 * m, 1.0))));
            for (l, h, x, y, z, t) in corps { c.spawn((Mesh2d(f.rond.clone()), MeshMaterial2d(t.clone()), Transform::from_xyz(x * m, y * m, z).with_scale(Vec3::new(l * m, h * m, 1.0)))); }
            if cheval && !morte { for (l, h, z, t) in [(0.40, 0.24, 0.12, crin), (0.26, 0.26, 0.16, &f.cuir)] { c.spawn((Selle, Mesh2d(f.rond.clone()), MeshMaterial2d(t.clone()), Transform::from_xyz(0.0, -0.06 * m, z).with_scale(Vec3::new(l * m, h * m, 1.0)))); } }
            c.spawn((Meurtri, Mesh2d(f.rond.clone()), MeshMaterial2d(f.rouge.clone()), Transform::from_xyz(0.0, 0.0, 0.4).with_scale(Vec3::new(0.4 * m, 1.0 * m, 1.0)), Visibility::Hidden));
        });
    }
}

pub fn suivre(p: Res<Partie>, mut la: Query<&mut Bestial>) {
    for mut k in &mut la { k.avant = k.apres; if let Some(b) = p.b.troupeau.iter().find(|b| b.animal == k.animal) { k.apres = ecran(b.x, b.y); } }
}

pub fn trotter(p: Res<Partie>, temps: Res<Time<Fixed>>, mut la: Query<(&Bestial, &mut Transform, &Children)>, mut plaies: Query<&mut Visibility, With<Meurtri>>) {
    for (k, mut t, enfants) in &mut la {
        if k.morte { continue; }
        let Some(b) = p.b.troupeau.iter().find(|b| b.animal == k.animal) else { continue };
        let mut ici = if k.avant.distance(k.apres) > 4.0 * METRE { k.apres } else { k.avant.lerp(k.apres, temps.overstep_fraction()) };
        let cap = Vec2::new(b.cap.0 as f32, -b.cap.1 as f32);
        if let Some(e) = b.elan { ici += cap.normalize_or_zero() * METRE * (0.40 - 0.08 * e.saturating_sub(p.b.tic) as f32); }
        t.translation = ici.extend(t.translation.z);
        if cap != Vec2::ZERO { t.rotation = t.rotation.slerp(Quat::from_rotation_z(cap.y.atan2(cap.x) - std::f32::consts::FRAC_PI_2), 0.25); }
        for e in enfants.iter() { if let Ok(mut v) = plaies.get_mut(e) { *v = if b.touche > 0 && p.b.tic - b.touche < 4 { Visibility::Inherited } else { Visibility::Hidden }; } }
    }
}
