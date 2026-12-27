//! Ta carte, avec M : blanche, sauf là où tu es passé et là où l'on t'a dit qu'il y avait quelque chose.

use crate::{sauvegarde::Coffre, Formes, Partie};
use bevy::prelude::*;
use chronique::{modele::{an, Merveille, Nature, Terrain}, sim::sauvage::{centre, PAN}};

const LARGE: f32 = 1000.0;
const HAUT: f32 = 640.0;
const MARGE: f32 = 80.0;

#[derive(Component)]
pub struct Carte;

pub fn ouvrir(mut c: Commands, p: Res<Partie>, manette: Res<crate::Manette>, f: Res<Formes>, coffre: Res<Coffre>, t: Res<ButtonInput<KeyCode>>, la: Query<Entity, With<Carte>>, mut vue: Local<Option<(u32, i32)>>) {
    let b = &p.b;
    let ouverte = !la.is_empty();
    // Le M d'un clavier français est à la place du point-virgule américain.
    let bascule = t.any_just_pressed([KeyCode::KeyM, KeyCode::Semicolon]) && coffre.menu.is_none();
    let ferme = coffre.menu.is_some() || t.just_pressed(KeyCode::Escape) || bascule && ouverte;
    // Le monde bouge pendant qu'on regarde : on la refait quand on change de lieu, ou chaque mois.
    let perimee = *vue != Some((b.scene, b.w.date));
    if ouverte && (ferme || perimee) { for e in &la { c.entity(e).despawn(); } }
    if ferme || !(bascule || ouverte && perimee) { return; }
    *vue = Some((b.scene, b.w.date));

    let lieux = &b.w.lieux;
    let bornes = |v: fn(&chronique::modele::Lieu) -> i32| (lieux.iter().map(v).min().unwrap_or(0) as f32, lieux.iter().map(v).max().unwrap_or(1) as f32);
    let ((x0, x1), (y0, y1)) = (bornes(|l| l.x), bornes(|l| l.y));
    // Là où nous croyons que c'est. Une erreur peut sortir du parchemin : on la ramène au bord.
    let ou = |l: usize| { let (x, y) = b.carte.get(&l).map_or((lieux[l].x, lieux[l].y), |r| (r.x, r.y));
        Vec2::new((MARGE + (x as f32 - x0) / (x1 - x0).max(1.0) * (LARGE - 2.0 * MARGE)).clamp(24.0, LARGE - 24.0), (MARGE + (y as f32 - y0) / (y1 - y0).max(1.0) * (HAUT - 2.0 * MARGE)).clamp(44.0, HAUT - 40.0)) };
    let vu = |l: usize| b.carte.get(&l).is_some_and(|r| r.vu);
    let rond = |v: Vec2, r: f32| Node { position_type: PositionType::Absolute, left: px(v.x - r), top: px(v.y - r), width: px(2.0 * r), height: px(2.0 * r), border_radius: BorderRadius::MAX, ..default() };
    let lettre = |t: f32| TextFont { font: f.police.clone().into(), font_size: FontSize::Px(t), ..default() };
    let encre = |k: f32| TextColor(Color::srgba(0.16, 0.11, 0.07, k));

    c.spawn((Carte, GlobalZIndex(4), Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })).with_children(|c| {
        c.spawn((Node { width: px(LARGE), height: px(HAUT), border_radius: BorderRadius::all(px(8)), ..default() }, BackgroundColor(Color::srgb(0.83, 0.76, 0.61)))).with_children(|c| {
            // Le fleuve, plus large vers la mer. Il ne sort pas de la carte.
            let place = |(x, y): (i32, i32)| Vec2::new((MARGE + (x as f32 - x0) / (x1 - x0).max(1.0) * (LARGE - 2.0 * MARGE)).max(8.0), (MARGE + (y as f32 - y0) / (y1 - y0).max(1.0) * (HAUT - 2.0 * MARGE)).clamp(0.0, HAUT));
            let trace: Vec<Vec2> = b.w.trace_du_fleuve().into_iter().map(place).collect();
            // On ne dessine l'eau que près des villages où on l'a vue couler.
            let berges: Vec<Vec2> = (0..lieux.len()).filter(|&l| vu(l)).map(ou).collect();
            for (k, d) in trace.windows(2).enumerate().filter(|(_, d)| berges.iter().any(|v| v.distance(d[0]) < 95.0)) {
                let (m, long, gros) = ((d[0] + d[1]) / 2.0, d[0].distance(d[1]) + 3.0, 5.0 + 8.0 * k as f32 / trace.len() as f32);
                c.spawn((Node { position_type: PositionType::Absolute, left: px(m.x - long / 2.0), top: px(m.y - gros / 2.0), width: px(long), height: px(gros), border_radius: BorderRadius::MAX, ..default() },
                    BackgroundColor(Color::srgb(0.47, 0.63, 0.70)), UiTransform::from_rotation(Rot2::radians((d[1].y - d[0].y).atan2(d[1].x - d[0].x)))));
            }
            // Le pays traversé hors des routes : des arbres, de l'eau, des dents. Les endroits qui ont un nom, et les croix de ceux qu'on cherche.
            let pas = PAN as f32 / (x1 - x0).max(1.0) * (LARGE - 2.0 * MARGE);
            for &o in &b.explores {
                let v = place(centre(o));
                let (teinte, l, h) = match b.w.nature(o) { Nature::Bois => (Color::srgba(0.24, 0.33, 0.17, 0.75), 7.0, 7.0),
                    Nature::Marais => (Color::srgba(0.33, 0.48, 0.52, 0.70), 11.0, 2.5), Nature::Col => (Color::srgba(0.40, 0.36, 0.33, 0.85), 6.0, 9.0), Nature::Lande => (Color::srgba(0.60, 0.52, 0.28, 0.65), 4.0, 4.0) };
                for k in 0..7 {
                    let s = |n: i32| crate::peinture::hachage(o.0 * 11 + k, o.1 * 5 + n) - 0.5;
                    let q = v + Vec2::new(s(1), s(2)) * pas;
                    c.spawn((Node { position_type: PositionType::Absolute, left: px(q.x - l / 2.0), top: px(q.y - h / 2.0), width: px(l), height: px(h), border_radius: if b.w.nature(o) == Nature::Col { BorderRadius::top(px(4)) } else { BorderRadius::MAX }, ..default() }, BackgroundColor(teinte)));
                }
                if let Some(t) = b.w.trouvaille(o) {
                    c.spawn((rond(v, 5.0), BackgroundColor(match t.quoi { Merveille::Source => Color::srgb(0.20, 0.42, 0.55), Merveille::Arbre => Color::srgb(0.16, 0.27, 0.10), _ => Color::srgb(0.25, 0.20, 0.17) })));
                    c.spawn((Node { position_type: PositionType::Absolute, left: px(v.x + 8.0), top: px(v.y - 7.0), width: px(110), ..default() }, children![(Text::new(t.nom.clone()), lettre(10.0), encre(0.85))]));
                }
            }
            for v in b.pistes.iter().filter(|o| b.w.perdus.iter().any(|x| x.ou == **o && x.trouve.is_none())).map(|&o| place(centre(o))) {
                for a in [0.8, -0.8] { c.spawn((Node { position_type: PositionType::Absolute, left: px(v.x - 8.0), top: px(v.y - 1.5), width: px(16), height: px(3), ..default() }, BackgroundColor(Color::srgba(0.35, 0.28, 0.20, 0.8)), UiTransform::from_rotation(Rot2::radians(a)))); }
            }
            for &(l, v) in b.chemins.iter().filter(|k| b.carte.contains_key(&k.0) && b.carte.contains_key(&k.1)) {
                let (a, z) = (ou(l), ou(v));
                let (m, long) = ((a + z) / 2.0, a.distance(z));
                let suivie = b.hors.is_none() && b.route.is_some_and(|(x, y)| { let r = (b.w.au_dela(y, x), b.w.au_dela(x, y)); [(x, y), r].iter().any(|&r| r == (l, v) || r == (v, l)) });
                c.spawn((Node { position_type: PositionType::Absolute, left: px(m.x - long / 2.0), top: px(m.y - 1.5), width: px(long), height: px(3), ..default() },
                    BackgroundColor(if suivie { Color::srgb(0.72, 0.20, 0.12) } else { Color::srgba(0.35, 0.25, 0.15, 0.55) }), UiTransform::from_rotation(Rot2::radians((z.y - a.y).atan2(z.x - a.x)))));
            }
            for (&l, r) in &b.carte {
                let (v, x) = (ou(l), &lieux[l]);
                // Un hameau n'est qu'un point sur sa route.
                let k = if x.hameau.is_some() { 0.5 } else { 1.0 };
                // À l'encre, ce qu'on a vu ; au crayon, ce qu'on nous a dit.
                c.spawn((rond(v, 13.0 * k), BackgroundColor(if r.vu { Color::srgb(0.20, 0.14, 0.09) } else { Color::srgba(0.35, 0.28, 0.20, 0.45) })));
                c.spawn((rond(v, 10.5 * k), BackgroundColor(if r.vu { f.maisons[r.maitre] } else { f.maisons[r.maitre].mix(&Color::srgb(0.83, 0.76, 0.61), 0.62) })));
                // Ce qu'on y a vu de ses yeux, ce jour-là : le marché, les murs.
                let alors = |e: Option<usize>| r.vu && e.is_some_and(|e| b.w.evts[e].date <= r.date);
                if alors(b.w.emmure(l)) { c.spawn((Node { border: UiRect::all(px(3)), ..rond(v, 13.0 * k + 5.0) }, BorderColor::all(Color::srgb(0.36, 0.33, 0.31)))); }
                if alors(x.visage.bourg) { for (dx, dy) in [(-13.0, -13.0), (13.0, -13.0), (0.0, -18.0)] {
                    c.spawn((Node { position_type: PositionType::Absolute, left: px(v.x + dx - 4.0), top: px(v.y + dy - 4.0), width: px(8), height: px(8), ..default() }, BackgroundColor(Color::srgb(0.36, 0.17, 0.11))));
                } }
                let vieux = (b.w.date - r.date) / 12;
                let terrain = match x.terrain { Terrain::Plaine => "plaine", Terrain::Vallee => "vallée", Terrain::Cote => "côte", Terrain::Montagne => "montagne", Terrain::Foret => "forêt" };
                let terrain = if alors(x.visage.bourg) { "bourg" } else { terrain };
                c.spawn((Node { position_type: PositionType::Absolute, left: px(v.x - 80.0), top: px(if x.hameau.is_some() { v.y - 30.0 } else { v.y + 13.0 }), width: px(160), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() },
                    children![(Text::new(if r.vu { x.nom.clone() } else { format!("{} ?", x.nom) }), lettre(16.0), encre(if r.vu { 1.0 } else { 0.55 })),
                        (Text::new(if !r.vu { "on m'a dit".into() } else if vieux >= 2 { format!("vu en {}", an(r.date)) } else if x.hameau.is_some() { String::new() } else { terrain.to_string() }), lettre(11.0), encre(0.7))]));
            }
            // Les ruines qu'on a vues : trois pierres au bord d'une route.
            for (n, r) in b.w.ruines.iter().enumerate().filter(|(_, r)| b.ruines_vues.contains(&r.evt)) {
                let (a, z) = (ou(r.entre.0), ou(r.entre.1));
                let v = a.lerp(z, 0.5) + (z - a).perp().normalize_or_zero() * 18.0;
                for (dx, dy) in [(-6.0, 3.0), (5.0, 4.0), (0.0, -5.0)] { c.spawn((rond(v + Vec2::new(dx, dy), 4.0), BackgroundColor(Color::srgb(0.42, 0.38, 0.33)))); }
                let nom = chronique::export::Plume::new(&b.w).texte(&b.w.nom_de_ruine(n), false);
                c.spawn((Node { position_type: PositionType::Absolute, left: px(v.x + 13.0), top: px(v.y - 7.0), width: px(96), ..default() }, children![(Text::new(nom), lettre(11.0), encre(if r.vide.is_some() { 0.45 } else { 0.8 }))]));
            }
            // Les terres mortes qu'on a traversées : une tache noire en travers.
            for (n, x) in b.w.friches.iter().enumerate().filter(|(_, x)| b.friches_vues.contains(&x.evt)) {
                let v = ou(x.entre.0).lerp(ou(x.entre.1), 0.5);
                for (dx, dy, t) in [(0.0, 0.0, 9.0), (-6.0, 4.0, 5.0), (7.0, -3.0, 6.0)] { c.spawn((rond(v + Vec2::new(dx, dy), t), BackgroundColor(Color::srgb(0.08, 0.10, 0.14)))); }
                let nom = chronique::export::Plume::new(&b.w).texte(&b.w.nom_de_friche(n), false);
                c.spawn((Node { position_type: PositionType::Absolute, left: px(v.x + 13.0), top: px(v.y - 7.0), width: px(96), ..default() }, children![(Text::new(nom), lettre(11.0), encre(0.8))]));
            }
            // Qui est perdu ne trouve pas non plus où il est sur sa carte.
            let perdu = b.hors.is_some_and(|h| h.perdu);
            let moi = match (b.hors, b.route) { (Some(h), _) => place(centre(h.ou)), (_, Some((a, z))) => (ou(a) + ou(z)) / 2.0, _ => ou(b.lieu) };
            if !perdu { c.spawn((Node { border: UiRect::all(px(4)), ..rond(moi, 20.0) }, BorderColor::all(Color::srgb(0.72, 0.20, 0.12)))); }
            c.spawn((Node { position_type: PositionType::Absolute, left: px(20), top: px(14), ..default() },
                children![(Text::new(format!("{} La couleur dit à quelle maison était le village, la dernière fois.   {} : fermer", if perdu { "Tu ne sais plus où tu es.".into() } else { format!("Tu es ici : {}.", b.endroit()) }, if manette.active { "B" } else { "M" })), lettre(15.0), encre(1.0))]));
        });
    });
}
