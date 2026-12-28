//! Le rideau : rien ne se montre à moitié bâti. L'écran reste dans la nuit tant que la carte graphique n'a pas toutes ses recettes ; puis l'image en sort par paliers, les lampes d'abord.

use bevy::{prelude::*, render::{render_resource::PipelineCache, Render, RenderApp, RenderSystems}, time::Real};
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Arc};

/// La nuit de l'image : ce que la palette donne au noir.
pub const NUIT: Color = Color::srgb(3.0 / 255.0, 13.0 / 255.0, 19.0 / 255.0);
/// Combien d'images de calme avant de lever : une recette ne se demande qu'un peu après ce qu'on a bâti.
const CALME: u32 = 6;
/// Passé tant de secondes, on lève quand même.
const PATIENCE: f32 = 15.0;
/// Combien de secondes il met à se lever ; à tomber, quand rien ne presse.
const LEVER: f32 = 0.9;
const TOMBER: f32 = 0.35;

#[derive(Resource)]
pub struct Rideau { ouvert: f32, tombe: bool, calme: u32, depuis: f32 }
impl Rideau {
    const BAISSE: Rideau = Rideau { ouvert: 0.0, tombe: false, calme: 0, depuis: 0.0 };
    pub const LEVE: Rideau = Rideau { ouvert: 1.0, ..Rideau::BAISSE };
    /// De zéro, la nuit, à un.
    pub fn ouvert(&self) -> f32 { self.ouvert }
    /// D'un coup. Vrai s'il était levé : ce qu'on va bâtir attend alors l'image d'après, pour ne pas figer l'ancienne sous les yeux.
    pub fn baisser(&mut self) -> bool { std::mem::replace(self, Rideau::BAISSE).ouvert > 0.0 }
    /// Doucement. Vrai quand il est tombé.
    pub fn fermer(&mut self) -> bool { self.tombe = true; self.ouvert == 0.0 }
}

/// Combien de recettes la carte graphique prépare encore : le monde du rendu l'écrit, le nôtre le lit.
#[derive(Resource, Clone, Default)]
struct Reste(Arc<AtomicUsize>);
/// Ce qui couvre tout l'écran, panneaux compris.
#[derive(Component)]
struct Drap;

pub struct Tringle;
impl Plugin for Tringle {
    fn build(&self, app: &mut App) {
        let reste = Reste::default();
        app.insert_resource(Rideau::BAISSE).insert_resource(reste.clone()).add_systems(Startup, |mut c: Commands| { c.spawn((Drap, GlobalZIndex(i32::MAX), BackgroundColor(NUIT), Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() })); })
            .add_systems(PostUpdate, tirer);
        if let Some(r) = app.get_sub_app_mut(RenderApp) { r.insert_resource(reste).add_systems(Render, (|r: Res<Reste>, k: Res<PipelineCache>| r.0.store(k.waiting_pipelines().count(), Relaxed)).in_set(RenderSystems::Cleanup)); }
    }
}

fn tirer(mut r: ResMut<Rideau>, reste: Res<Reste>, temps: Res<Time<Real>>, mut drap: Single<&mut BackgroundColor, With<Drap>>) {
    let dt = temps.delta_secs();
    if r.tombe { r.ouvert = (r.ouvert - dt / TOMBER).max(0.0); }
    r.calme = if reste.0.load(Relaxed) == 0 { r.calme + 1 } else { 0 };
    r.depuis += dt;
    if !r.tombe && r.ouvert < 1.0 && (r.ouvert > 0.0 || r.calme > CALME || r.depuis > PATIENCE) { r.ouvert = (r.ouvert + dt.min(0.05) / LEVER).min(1.0); }
    // En tombant, il assombrit tout ; en se levant, il rend d'abord les panneaux, et l'image fait le reste.
    let voile = if r.tombe { ((1.0 - r.ouvert) * 7.0).ceil() / 7.0 } else if r.ouvert > 0.0 { 0.0 } else { 1.0 };
    drap.set_if_neq(BackgroundColor(NUIT.with_alpha(voile)));
}
