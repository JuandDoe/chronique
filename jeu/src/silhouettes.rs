//! Les gens à l'écran : leur habit, leurs gestes, ce qu'ils ont en main.

use super::*;

pub fn habit(w: &Monde, p: Pid, moi: Pid, maisons: &[Color]) -> Color {
    let q = &w.personnes[p];
    if w.pelerins.iter().any(|k| k.qui == p) { return Color::srgb(0.36, 0.31, 0.27); }
    // Un masque cache l'habit de tous les jours.
    match w.masque_de(p).map(|m| m.tenue) { Some(Tenue::Pelerin) => return Color::srgb(0.36, 0.31, 0.27), Some(Tenue::Couleurs(m)) => return maisons.get(m).copied().unwrap_or(Color::WHITE), None => {} }
    if p != moi && w.est_menestrel(p) { return Color::srgb(0.70, 0.40, 0.16); }
    let base = if p == moi { Color::srgb(0.88, 0.84, 0.74) } else if let Some(m) = q.maison { maisons.get(m).copied().unwrap_or(Color::WHITE) } else {
        match q.metier {
            _ if w.est_garde(p) => Color::srgb(0.42, 0.50, 0.58),
            Metier::Chevalier => Color::srgb(0.55, 0.58, 0.64), Metier::Pretre => Color::srgb(0.86, 0.83, 0.76), Metier::Marchand => Color::srgb(0.48, 0.27, 0.42),
            Metier::Artisan => Color::srgb(0.38, 0.33, 0.44), _ => Color::srgb(0.47, 0.36, 0.23),
        }
    };
    if p == moi || q.maison.is_some() { base } else { base.lighter((p % 5) as f32 * 0.025) }
}

/// Le prénom, ou celui qu'on nous a donné.
fn nom_affiche(b: &Bulle, q: Pid) -> String { if q == b.moi || !b.w.dupe(b.moi, q) { b.w.personnes[q].prenom.clone() } else { b.nom_vu(q).split(' ').next().unwrap_or_default().into() } }

/// Ce qu'il a sur le dos, pièce par pièce, dans l'ordre de `Morceau::TOUS` : torse, tête, bras, jambes.
pub fn armure(b: &Bulle, q: Pid) -> [Armure; 4] { b.corps_de(q).map_or([Armure::Rien; 4], |c| Morceau::TOUS.map(|m| c.harnois.piece(m))) }

/// Une silhouette par personne présente, ni plus ni moins.
pub fn peupler(mut c: Commands, p: Res<Partie>, mut f: ResMut<Formes>, mut la: ResMut<Presents>, mut teintes: ResMut<Assets<ColorMaterial>>, mut masques: Local<HashMap<Pid, (Option<Tenue>, Option<usize>, String, (u8, bool, bool), [Armure; 4])>>) {
    // Les cheveux gris puis blancs, la balafre, la canne : ce que les années font à une silhouette.
    let ans = |q: Pid| { let a = p.b.w.poids_des_ans(q) + (q % 7) as i32; (match a { ..=47 => 0, 48..=60 => 1, _ => 2 }, p.b.w.personnes[q].balafres[0], p.b.w.declin(q) >= 18) };
    // Qui change d'habit, de nom ou d'âge se redessine.
    let change = |q: Pid| { let neuf = (p.b.tenue_de(q), p.b.w.employeur(q), nom_affiche(&p.b, q), ans(q), armure(&p.b, q)); masques.insert(q, neuf.clone()).is_some_and(|v| v != neuf) };
    let changes: Vec<Pid> = la.0.keys().copied().filter({ let mut change = change; move |&q| change(q) }).collect();
    for q in changes { if let Some(e) = la.0.remove(&q) { c.entity(e).despawn(); } }
    let ici = |q: Pid| p.b.corps_de(q).is_some() || p.b.depouilles.iter().any(|d| d.qui == q);
    la.0.retain(|&q, e| { let reste = ici(q); if !reste { c.entity(*e).despawn(); } reste });
    for (qui, x, y) in p.b.corps.iter().map(|k| (k.qui, k.x, k.y)).chain(p.b.depouilles.iter().map(|d| (d.qui, d.x, d.y))) {
        if la.0.contains_key(&qui) { continue; }
        let couleur = habit(&p.b.w, qui, p.b.moi, &f.maisons);
        let cle = u32::from_le_bytes(couleur.to_srgba().to_u8_array());
        let tissu = f.habits.entry(cle).or_insert_with(|| teintes.add(couleur)).clone();
        let v = ecran(x, y);
        let e = c.spawn((Silhouette { qui, avant: v, apres: v }, Transform::from_translation(v.extend(10.0)), Visibility::Inherited, children![
            (Mesh2d(f.ombre.clone()), MeshMaterial2d(f.noir.clone()), Transform::from_xyz(1.5, -2.0, -0.2)),
            (Piece::Jambes, Mesh2d(f.jambes.clone()), MeshMaterial2d(tissu.clone()), Transform::from_xyz(0.0, -0.5 * METRE, -0.1), Visibility::Hidden),
            (Mesh2d(f.corps.clone()), MeshMaterial2d(tissu)),
            (Piece::Arme, Mesh2d(f.lame.clone()), MeshMaterial2d(f.acier.clone()), Transform::default(), Visibility::Hidden),
            // Une lame qui a un nom se reconnaît à sa garde.
            (Piece::Garde, Mesh2d(f.lame.clone()), MeshMaterial2d(f.dorure.clone()), Transform::default(), Visibility::Hidden),
            (Piece::Poing, Mesh2d(f.tete.clone()), MeshMaterial2d(f.peaux[qui % f.peaux.len()].clone()), Transform::default(), Visibility::Hidden),
            (Piece::Arc, Transform::default(), Visibility::Hidden, children![
                (Mesh2d(f.lame.clone()), MeshMaterial2d(f.bois.clone()), Transform::from_xyz(-0.21 * METRE, 0.06 * METRE, 0.0).with_rotation(Quat::from_rotation_z(0.42)).with_scale(Vec3::new(0.46 * METRE, 0.07 * METRE, 1.0))),
                (Mesh2d(f.lame.clone()), MeshMaterial2d(f.bois.clone()), Transform::from_xyz(0.21 * METRE, 0.06 * METRE, 0.0).with_rotation(Quat::from_rotation_z(-0.42)).with_scale(Vec3::new(0.46 * METRE, 0.07 * METRE, 1.0))),
                (Mesh2d(f.lame.clone()), MeshMaterial2d(f.acier.clone()), Transform::from_xyz(0.0, -0.03 * METRE, 0.0).with_scale(Vec3::new(0.82 * METRE, 0.025 * METRE, 1.0)))
            ]),
            (Piece::Crosse, Mesh2d(f.lame.clone()), MeshMaterial2d(f.bois.clone()), Transform::default(), Visibility::Hidden),
            (Piece::Seau, Mesh2d(f.tete.clone()), MeshMaterial2d(f.bois.clone()), Transform::from_xyz(0.44 * METRE, 0.10 * METRE, 0.15), Visibility::Hidden),
            (Piece::Seau, Mesh2d(f.tete.clone()), MeshMaterial2d(f.bois.clone()), Transform::from_xyz(-0.44 * METRE, 0.10 * METRE, 0.15), Visibility::Hidden),
            (Piece::Douleur, Mesh2d(f.corps.clone()), MeshMaterial2d(f.rouge.clone()), Transform::from_xyz(0.0, 0.0, 0.3), Visibility::Hidden),
            (Piece::Tete, Mesh2d(f.tete.clone()), MeshMaterial2d(f.peaux[qui % f.peaux.len()].clone()), Transform::from_xyz(0.0, 0.6, 0.2)),
            (Nom, Text2d::new(nom_affiche(&p.b, qui)), TextFont { font: f.police.clone().into(), font_size: FontSize::Px(28.0), ..default() }, TextColor(Color::WHITE), Anchor::BOTTOM_CENTER, Transform::from_xyz(0.0, 9.0, 60.0).with_scale(Vec3::splat(0.25)), Visibility::Hidden)
        ])).id();
        let (gris, balafre, canne) = ans(qui);
        let mut teinte = |r: f32, v: f32, b: f32| { let t = Color::srgb(r, v, b); f.habits.entry(u32::from_le_bytes(t.to_srgba().to_u8_array())).or_insert_with(|| teintes.add(t)).clone() };
        let (cheveux, plaie) = (if gris == 1 { teinte(0.55, 0.54, 0.52) } else { teinte(0.93, 0.92, 0.90) }, teinte(0.62, 0.16, 0.14));
        if gris > 0 { c.entity(e).with_child((Piece::Coiffe, Mesh2d(f.tete.clone()), MeshMaterial2d(cheveux), Transform::from_xyz(0.0, 0.0, 0.22).with_scale(Vec3::new(0.95, 0.72, 1.0)))); }
        if balafre { c.entity(e).with_child((Piece::Coiffe, Mesh2d(f.lame.clone()), MeshMaterial2d(plaie), Transform::from_xyz(0.05 * METRE, 0.0, 0.24).with_rotation(Quat::from_rotation_z(0.5)).with_scale(Vec3::new(0.05 * METRE, 0.26 * METRE, 1.0)))); }
        if canne { c.entity(e).with_child((Mesh2d(f.lame.clone()), MeshMaterial2d(f.bois.clone()), Transform::from_xyz(0.36 * METRE, 0.22 * METRE, 0.1).with_scale(Vec3::new(0.06 * METRE, 0.52 * METRE, 1.0)))); }
        // Le cuir est brun, le fer est gris. Vu d'en haut : des épaules, un casque, deux manches ; les jambes, si l'on est couché.
        let [torse, tete, bras, jambes] = armure(&p.b, qui).map(|a| match a { Armure::Rien => None, Armure::Cuir => Some(f.bois.clone()), Armure::Mailles => Some(f.acier.clone()) });
        if let Some(t) = torse { c.entity(e).with_child((Mesh2d(f.corps.clone()), MeshMaterial2d(t), Transform::from_xyz(0.0, 0.0, 0.04).with_scale(Vec3::new(0.74, 0.80, 1.0)))); }
        if let Some(t) = tete { c.entity(e).with_child((Piece::Casque, Mesh2d(f.tete.clone()), MeshMaterial2d(t), Transform::from_xyz(0.0, 0.0, 0.23).with_scale(Vec3::new(1.02, 0.86, 1.0)))); }
        if let Some(t) = bras { for x in [-0.34, 0.34] { c.entity(e).with_child((Mesh2d(f.tete.clone()), MeshMaterial2d(t.clone()), Transform::from_xyz(x * METRE, 0.02 * METRE, 0.06).with_scale(Vec3::new(0.52, 0.80, 1.0)))); } }
        if let Some(t) = jambes { c.entity(e).with_child((Piece::Jambieres, Mesh2d(f.jambes.clone()), MeshMaterial2d(t), Transform::from_xyz(0.0, -0.62 * METRE, -0.05).with_scale(Vec3::new(0.86, 0.62, 1.0)), Visibility::Hidden)); }
        // Une vielle dans le dos.
        if p.b.w.est_menestrel(qui) {
            c.entity(e).with_children(|c| {
                c.spawn((Mesh2d(f.tete.clone()), MeshMaterial2d(f.bois.clone()), Transform::from_xyz(-0.08 * METRE, -0.16 * METRE, 0.12).with_scale(Vec3::new(1.0, 1.25, 1.0))));
                c.spawn((Mesh2d(f.lame.clone()), MeshMaterial2d(f.bois.clone()), Transform::from_xyz(0.14 * METRE, 0.12 * METRE, 0.13).with_rotation(Quat::from_rotation_z(-0.66)).with_scale(Vec3::new(0.07 * METRE, 0.5 * METRE, 1.0))));
            });
        }
        // Ceux qu'une maison paie portent son écharpe.
        if let Some(m) = p.b.w.employeur(qui) {
            let teinte = f.maisons.get(m).copied().unwrap_or(Color::WHITE);
            let cle = u32::from_le_bytes(teinte.to_srgba().to_u8_array());
            let tissu = f.habits.entry(cle).or_insert_with(|| teintes.add(teinte)).clone();
            c.entity(e).with_child((Mesh2d(f.lame.clone()), MeshMaterial2d(tissu), Transform::from_xyz(0.0, 0.0, 0.05).with_rotation(Quat::from_rotation_z(0.7)).with_scale(Vec3::new(0.72 * METRE, 0.13 * METRE, 1.0))));
        }
        la.0.insert(qui, e);
    }
}

pub fn dessiner(
    p: Res<Partie>, temps: Res<Time<Fixed>>, mut gens: Query<(&Silhouette, &mut Transform, &mut Visibility, &Children)>,
    mut noms: Query<(&mut Transform, &mut Visibility, &mut TextColor), (With<Nom>, Without<Silhouette>, Without<Piece>)>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility), Without<Silhouette>>,
    mut anneau: Single<(&mut Transform, &mut Visibility), (With<Anneau>, Without<Silhouette>, Without<Nom>, Without<Piece>)>,
    vue: Single<&Projection, With<Camera2d>>, survol: Res<Survol>, poids: Res<poids::Poids>,
) {
    let fraction = poids.fraction(&temps);
    let zoom = if let Projection::Orthographic(o) = *vue { o.scale } else { 1.0 };
    let mut la = false;
    for (s, mut t, mut v, enfants) in &mut gens {
        let corps = p.b.corps_de(s.qui);
        let (cap, ou, dedans) = match corps { Some(c) => (c.cap, (c.x, c.y), c.dedans.is_some()), None => p.b.depouilles.iter().find(|d| d.qui == s.qui).map_or(((0, 0), (0, 0), false), |d| (d.cap, (d.x, d.y), false)) };
        let dedans = dedans || p.b.cache(ou);
        let couche = corps.is_none_or(|c| c.sante.jambes_perdues() == 2 || matches!(c.fait, Fait::Dort | Fait::SeRemet) && c.elan().is_none() && s.avant == s.apres && p.b.plan.dans((c.x / CASE, c.y / CASE)).is_some()) || p.b.a_terre(s.qui);
        let k = poids.de(s.qui);
        let ici = s.avant.lerp(s.apres, temps.overstep_fraction()) + k.ecart * METRE;
        let porte = p.b.porteur(s.qui).is_some();
        t.translation = ici.extend(if porte { 10.5 } else if couche { 9.0 } else { 10.0 });
        if cap != (0, 0) { t.rotation = t.rotation.slerp(Quat::from_rotation_z((-cap.1 as f32).atan2(cap.0 as f32) - std::f32::consts::FRAC_PI_2), 0.2); }
        // En travers du dos de celui qui le porte ; ou titubant, le temps de retrouver ses pieds.
        if porte {
            let vers = Vec2::new(cap.0 as f32, -cap.1 as f32);
            t.rotation = Quat::from_rotation_z(vers.to_angle());
            t.translation -= (vers.normalize_or_zero() * 0.45 * METRE).extend(0.0);
        }
        else if p.b.titube(s.qui) && !couche { t.rotation *= Quat::from_rotation_z(0.16 * (p.b.tic as f32 * 0.9 + s.qui as f32).sin()); }
        t.scale = Vec3::splat(CARRURE * (0.55 + 0.45 * (p.b.w.age(s.qui).min(17) as f32 / 17.0)));
        v.set_if_neq(if dedans { Visibility::Hidden } else { Visibility::Inherited });
        for e in enfants.iter() {
            if let Ok((piece, mut m, mut mv)) = pieces.get_mut(e) {
                let vu = match piece {
                    // La tête part en avant avec le coup qu'on donne, en arrière avec celui qu'on prend ; puis on s'allonge.
                    Piece::Tete => { m.translation.y = if couche { 0.6 + (0.36 * METRE - 0.6) * k.chute } else { 0.6 + k.penche * 0.16 * METRE }; true }
                    // Les cheveux tombent sur la nuque, la balafre barre le front.
                    Piece::Coiffe => { let base = if couche { 0.6 + (0.36 * METRE - 0.6) * k.chute } else { 0.6 + k.penche * 0.16 * METRE }; m.translation.y = base + if m.scale.x > 0.5 && m.scale.y < 1.0 { -0.06 * METRE } else { 0.05 * METRE }; true }
                    Piece::Casque => { m.translation.y = if couche { 0.2 + (0.38 * METRE - 0.2) * k.chute } else { 0.2 + k.penche * 0.16 * METRE }; true }
                    Piece::Jambes | Piece::Jambieres => { let l = if *piece == Piece::Jambes { 1.0 } else { 0.62 }; m.scale.y = l * (0.25 + 0.75 * k.chute); m.translation.y = (if *piece == Piece::Jambes { -0.5 } else { -0.62 }) * METRE * k.chute; couche }
                    Piece::Seau => !couche && p.b.au_seau(s.qui),
                    Piece::Douleur => corps.is_some_and(|c| c.touche > 0 && p.b.tic - c.touche < 4),
                    Piece::Arc | Piece::Crosse => corps.is_some_and(|c| {
                        let jet = p.b.w.personnes[s.qui].jet;
                        // Tendu devant soi, ou en travers du dos.
                        let tend = p.b.vise(s.qui);
                        let axe = Quat::from_rotation_z(if tend { 0.0 } else { 0.55 });
                        let y = if tend { 0.46 } else { -0.16 };
                        let croc = *piece == Piece::Crosse;
                        *m = Transform {
                            translation: Vec3::new(0.0, y * METRE, if tend { 0.25 } else { 0.12 })
                                + axe * Vec3::new(0.0, if croc { -0.12 * METRE } else { 0.0 }, 0.01),
                            rotation: axe,
                            scale: if croc {
                                Vec3::new(0.09 * METRE, 0.62 * METRE, 1.0)
                            } else if jet == Jet::Arbalete {
                                Vec3::new(0.72, 0.8, 1.0)
                            } else {
                                Vec3::ONE
                            },
                        };
                        !couche && c.dedans.is_none() && if croc { jet == Jet::Arbalete } else { jet != Jet::Rien }
                    }),
                    Piece::Poing | Piece::Arme | Piece::Garde => corps.is_some_and(|c| {
                        // Au travail, chacun a son outil, et le lève de temps en temps.
                        let outil = p.b.outil(c).filter(|_| s.avant == s.apres);
                        let geste = outil.and_then(|_| { let t = (p.b.tic + s.qui as u64 * 7) % 32; (t < 10).then_some(t as f32 / 10.0) });
                        // De droite à gauche, le temps d'un élan.
                        let fin = c.elan().map(|t| 1.0 - (t.saturating_sub(p.b.tic) as f32 - fraction).clamp(0.0, ELAN as f32) / ELAN as f32).or(k.bras).or(geste);
                        let arme = if let Some(o) = outil { o } else if c.degaine || s.qui == p.b.moi || p.b.bande.contains(&s.qui) { c.arme } else { Arme::Poings };
                        let (l, h) = match arme { Arme::Poings => (0.0, 0.0), Arme::Gourdin => (0.13, 0.65), Arme::Couteau => (0.08, 0.38), Arme::Marteau => (0.20, 0.55), Arme::Fourche => (0.09, 1.25), Arme::Epee => (0.10, 0.95) };
                        let angle = fin.map_or(-0.5, |f| -1.3 + 2.4 * f * f);
                        let bras = 0.30 + if fin.is_some() { 0.18 } else { 0.0 };
                        let axe = Quat::from_rotation_z(angle);
                        let (poing, garde) = (*piece == Piece::Poing, *piece == Piece::Garde);
                        let loin = if poing { bras } else if garde { bras + 0.10 } else { bras + h * 0.35 };
                        *m = Transform {
                            translation: (Vec3::new(0.20, 0.0, 0.0) + axe * Vec3::new(0.0, loin, 0.0)) * METRE
                                + Vec3::Z
                                    * if poing {
                                        0.16
                                    } else if garde {
                                        0.155
                                    } else {
                                        0.15
                                    },
                            rotation: axe,
                            scale: if poing {
                                Vec3::splat(0.5)
                            } else if garde {
                                Vec3::new(0.34 * METRE, 0.09 * METRE, 1.0)
                            } else {
                                Vec3::new(l * METRE, h * METRE, 1.0)
                            },
                        };
                        !couche && !p.b.vise(s.qui) && if poing { c.en_combat() || arme != Arme::Poings } else if garde { outil.is_none() && arme == Arme::Epee && p.b.w.relique_de(s.qui, Chose::Lame).is_some() } else { arme != Arme::Poings }
                    }),
                };
                mv.set_if_neq(if vu { Visibility::Inherited } else { Visibility::Hidden });
                continue;
            }
            let Ok((mut n, mut nv, mut encre)) = noms.get_mut(e) else { continue };
            // Le nom reste droit et lisible, quel que soit le zoom.
            let droit = t.rotation.inverse();
            n.rotation = droit;
            n.scale = Vec3::splat(zoom * 0.5 / t.scale.x);
            n.translation = (droit * Vec3::new(0.0, 11.0 / t.scale.x, 0.0)).with_z(60.0);
            let teinte = if p.b.hostile(s.qui) { Color::srgb(1.0, 0.45, 0.36) } else if p.b.bande.contains(&s.qui) { Color::srgb(0.62, 0.90, 0.58) } else if p.b.camp_adverse(s.qui) == Some(false) { Color::srgb(0.55, 0.78, 1.0) } else { Color::WHITE };
            if encre.0 != teinte { encre.0 = teinte; }
            nv.set_if_neq(if s.qui == p.b.moi || p.b.hostile(s.qui) || p.b.camp_adverse(s.qui).is_some() || p.b.bande.contains(&s.qui) || p.choisi == Some(s.qui) || survol.0 == Some(s.qui) { Visibility::Inherited } else { Visibility::Hidden });
        }
        if s.qui == p.choisi.unwrap_or(p.b.mene) && !dedans { anneau.0.translation = ici.extend(5.0); la = true; }
    }
    *anneau.1 = if la { Visibility::Inherited } else { Visibility::Hidden };
}
