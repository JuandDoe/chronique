//! Les loups et les ours, vus de dessus.

use super::*;

#[derive(Component)]
pub struct Fauve { pub id: usize, avant: Vec2, pub apres: Vec2, morte: bool }
/// Rouge, le temps d'un coup reçu.
#[derive(Component)]
pub struct Plaie;

#[derive(Resource)]
pub struct Peaux {
    rond: Handle<Mesh>,
    loup: Handle<ColorMaterial>,
    dos: Handle<ColorMaterial>,
    ours: Handle<ColorMaterial>,
    echine: Handle<ColorMaterial>,
    cerf: Handle<ColorMaterial>,
    croupe: Handle<ColorMaterial>,
    bois: Handle<ColorMaterial>,
    bleme: Handle<ColorMaterial>,
    os: Handle<ColorMaterial>,
    rouge: Handle<ColorMaterial>,
    noir: Handle<ColorMaterial>,
}

pub fn preparer(mut c: Commands, mut mailles: ResMut<Assets<Mesh>>, mut teintes: ResMut<Assets<ColorMaterial>>) {
    let mut t = |r, v, b, a| teintes.add(Color::srgba(r, v, b, a));
    c.insert_resource(Peaux {
        rond: mailles.add(Circle::new(0.5)),
        loup: t(0.40, 0.41, 0.43, 1.0),
        dos: t(0.24, 0.25, 0.28, 1.0),
        ours: t(0.30, 0.20, 0.13, 1.0),
        echine: t(0.20, 0.13, 0.08, 1.0),
        cerf: t(0.55, 0.36, 0.20, 1.0),
        croupe: t(0.90, 0.84, 0.72, 1.0),
        bois: t(0.80, 0.70, 0.52, 1.0),
        bleme: t(0.86, 0.90, 0.90, 0.92),
        os: t(0.55, 0.68, 0.70, 1.0),
        rouge: t(0.85, 0.10, 0.08, 0.6),
        noir: t(0.0, 0.0, 0.0, 0.30),
    });
}

/// Une silhouette par bête, dressée et retirée avec elle.
pub fn lacher(mut c: Commands, p: Res<Partie>, f: Res<Peaux>, la: Query<(Entity, &Fauve)>, mut scene: Local<u32>) {
    let neuve = *scene != p.b.scene;
    *scene = p.b.scene;
    for (e, k) in &la { if neuve || !p.b.betes.iter().any(|b| b.id == k.id && b.morte == k.morte) { c.entity(e).despawn(); } }
    for b in &p.b.betes {
        if !neuve && la.iter().any(|(_, k)| k.id == b.id && k.morte == b.morte) { continue; }
        let v = ecran(b.x, b.y);
        let ours = b.espece == Espece::Ours;
        let cerf = b.espece == Espece::Cerf;
        let bleme = b.espece == Espece::Bleme;
        let (poil, dos, m) = if bleme { (&f.bleme, &f.os, 1.75 * METRE) } else if cerf { (&f.cerf, &f.ours, 1.6 * METRE) } else if ours { (&f.ours, &f.echine, 2.1 * METRE) } else { (&f.loup, &f.dos, 1.35 * METRE) };
        // Le museau vers le haut : largeur, longueur, position, couleur.
        let mut corps = vec![(0.46, 1.05, 0.0, -0.05, 0.0, poil), (0.24, 0.85, 0.0, -0.10, 0.1, dos), (0.34, 0.40, 0.0, 0.55, 0.2, poil), (0.17, 0.30, 0.0, 0.74, 0.25, dos), (0.13, 0.18, -0.13, 0.48, 0.3, dos), (0.13, 0.18, 0.13, 0.48, 0.3, dos)];
        if ours { corps[0].0 = 0.66; corps[1].0 = 0.36; } else if cerf {
            // Un trait clair à la croupe, et une ramure pour un sur deux.
            corps[0].0 = 0.36; corps[1].0 = 0.14;
            corps.push((0.20, 0.16, 0.0, -0.56, 0.2, &f.croupe));
            if b.id % 2 == 0 { for s in [-1.0, 1.0] { for (l, h, x, y) in [(0.05, 0.42, 0.20, 0.72), (0.26, 0.05, 0.27, 0.70), (0.22, 0.05, 0.26, 0.86)] { corps.push((l, h, s * x, y, 0.4, &f.bois)); } } }
        } else if bleme {
            // Trop maigre, trop longue, et des pattes qui dépassent.
            corps[0].0 = 0.30; corps[1].0 = 0.07;
            for (x, y) in [(0.26, 0.34), (-0.26, 0.30), (0.25, -0.36), (-0.25, -0.40)] { corps.push((0.30, 0.07, x, y, -0.1, poil)); }
        } else { corps.push((0.13, 0.55, 0.05, -0.78, -0.1, dos)); }
        // Couchée, elle montre ses pattes.
        if b.morte { for y in [-0.38, 0.28] { corps.push((0.42, 0.11, 0.36, y, -0.1, poil)); } }
        c.spawn((Fauve { id: b.id, avant: v, apres: v, morte: b.morte }, Transform::from_translation(v.extend(if b.morte { 8.5 } else { 9.8 })), Visibility::Inherited)).with_children(|c| {
            // Les blêmes n'ont pas d'ombre.
            if !bleme { c.spawn((Mesh2d(f.rond.clone()), MeshMaterial2d(f.noir.clone()), Transform::from_xyz(1.5, -2.5, -0.3).with_scale(Vec3::new(0.62 * m, 1.35 * m, 1.0)))); }
            for (l, h, x, y, z, t) in corps { c.spawn((Mesh2d(f.rond.clone()), MeshMaterial2d(t.clone()), Transform::from_xyz(x * m, y * m, z).with_scale(Vec3::new(l * m, h * m, 1.0)))); }
            c.spawn((Plaie, Mesh2d(f.rond.clone()), MeshMaterial2d(f.rouge.clone()), Transform::from_xyz(0.0, 0.0, 0.4).with_scale(Vec3::new(0.5 * m, 1.1 * m, 1.0)), Visibility::Hidden));
        });
    }
}

/// Les positions au nouveau tic.
pub fn suivre(p: Res<Partie>, mut la: Query<&mut Fauve>) {
    for mut k in &mut la { k.avant = k.apres; if let Some(b) = p.b.betes.iter().find(|b| b.id == k.id) { k.apres = ecran(b.x, b.y); } }
}

pub fn courir(p: Res<Partie>, temps: Res<Time<Fixed>>, mut la: Query<(&Fauve, &mut Transform, &Children)>, mut plaies: Query<&mut Visibility, With<Plaie>>) {
    for (k, mut t, enfants) in &mut la {
        let Some(b) = p.b.betes.iter().find(|b| b.id == k.id) else { continue };
        let mut ici = k.avant.lerp(k.apres, temps.overstep_fraction());
        let cap = Vec2::new(b.cap.0 as f32, -b.cap.1 as f32);
        // Elle se ramasse, puis se jette en avant.
        if let Some(e) = b.elan { ici += cap.normalize_or_zero() * METRE * (0.45 - 0.09 * e.saturating_sub(p.b.tic) as f32); }
        t.translation = ici.extend(t.translation.z);
        if cap != Vec2::ZERO { t.rotation = t.rotation.slerp(Quat::from_rotation_z(cap.y.atan2(cap.x) - std::f32::consts::FRAC_PI_2), 0.25); }
        for e in enfants.iter() { if let Ok(mut v) = plaies.get_mut(e) { *v = if b.touche > 0 && p.b.tic - b.touche < 4 { Visibility::Inherited } else { Visibility::Hidden }; } }
    }
}
