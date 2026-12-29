//! Le vernis, la toute dernière passe : chaque pixel de la fenêtre y prend la teinte la plus proche de la palette. Les panneaux, la carte, un voile, une fumée : tout y passe, et le pays, qui y est déjà, en ressort tel quel.
//! Rien ne se dessine après lui. Une couleur étrangère à la palette n'arrive donc pas à l'écran, d'où qu'elle vienne.

use super::{mesure, palette};
use bevy::{asset::embedded_asset, core_pipeline::{upscaling::upscaling, Core2d, FullscreenShader}, prelude::*, ui::{UiGlobalTransform, UiSystems}, ui_render::ui_pass, window::PrimaryWindow, render::{extract_component::{ExtractComponent, ExtractComponentPlugin}, extract_resource::{ExtractResource, ExtractResourcePlugin}, render_asset::RenderAssets,
    render_resource::{binding_types::{texture_2d, texture_3d}, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState, ColorWrites, FragmentState, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, ShaderStages, TextureFormat, TextureSampleType},
    renderer::{RenderContext, ViewQuery}, texture::GpuImage, view::{ExtractedView, ViewTarget}, RenderApp}};

/// À poser sur la caméra dont l'image part à la fenêtre.
#[derive(Component, Clone, Copy, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct Vernis;

/// À chaque couleur, sa teinte.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct Table(Handle<Image>);

pub struct Vernissage;
impl Plugin for Vernissage {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "vernis.wesl");
        let table = app.world_mut().resource_mut::<Assets<Image>>().add(palette::vernis());
        app.insert_resource(Table(table)).init_resource::<super::controle::Grille>().add_plugins((ExtractResourcePlugin::<Table>::default(), ExtractComponentPlugin::<Vernis>::default()));
        app.add_systems(PostUpdate, poser.after(UiSystems::Layout).before(UiSystems::PostLayout).run_if(any_with_component::<Vernis>));
        if let Some(rendu) = app.get_sub_app_mut(RenderApp) { rendu.add_systems(Core2d, vernir.after(ui_pass).before(upscaling)); }
    }
}

/// Pose les panneaux sur la grille des gros pixels, comptée du coin de la fenêtre. Un centrage ou une largeur en pour cent tombent entre deux : chaque bord va au plus proche. Un texte garde sa taille, sinon il se recouperait.
fn poser(fenetre: Single<&Window, With<PrimaryWindow>>, mut places: Query<(&mut ComputedNode, &mut UiGlobalTransform, Has<Text>)>) {
    let pas = mesure::gros(fenetre.physical_height());
    let cale = |v: Vec2| Vec2::new(mesure::pres(v.x, pas), mesure::pres(v.y, pas));
    for (mut place, mut ou, ecrit) in &mut places {
        let mut ici = ou.affine();
        let (coin, taille) = (cale(ici.translation - place.size / 2.0), place.size);
        let taille = if ecrit { taille } else { cale(ici.translation + taille / 2.0) - coin };
        ici.translation = coin + taille / 2.0;
        if place.size != taille { place.size = taille; }
        if ou.affine() != ici { *ou = ici.into(); }
    }
}

fn vernir(vue: ViewQuery<(&ViewTarget, &ExtractedView), With<Vernis>>, table: Res<Table>, images: Res<RenderAssets<GpuImage>>, fichiers: Res<AssetServer>, plein: Res<FullscreenShader>, recettes: Res<PipelineCache>, mut prete: Local<Option<(TextureFormat, BindGroupLayoutDescriptor, CachedRenderPipelineId)>>, mut ctx: RenderContext) {
    let (cible, vue) = vue.into_inner();
    // La recette ne dépend que du format de la fenêtre.
    if prete.as_ref().is_none_or(|p| p.0 != vue.target_format) {
        let lu = TextureSampleType::Float { filterable: false };
        let plan = BindGroupLayoutDescriptor::new("vernis", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (texture_2d(lu), texture_3d(lu))));
        let recette = recettes.queue_render_pipeline(RenderPipelineDescriptor { label: Some("vernis".into()), layout: vec![plan.clone()], vertex: plein.to_vertex_state(),
            fragment: Some(FragmentState { shader: fichiers.load("embedded://jeu/pixel/vernis.wesl"), targets: vec![Some(ColorTargetState { format: vue.target_format, blend: None, write_mask: ColorWrites::ALL })], ..default() }), ..default() });
        *prete = Some((vue.target_format, plan, recette));
    }
    let Some((_, plan, recette)) = &*prete else { return };
    let (Some(recette), Some(table)) = (recettes.get_render_pipeline(*recette), images.get(&table.0)) else { return };
    let ecrit = cible.post_process_write();
    let lies = ctx.render_device().create_bind_group("vernis", &recettes.get_bind_group_layout(plan), &BindGroupEntries::sequential((ecrit.source, &table.texture_view)));
    let mut passe = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor { label: Some("vernis"), color_attachments: &[Some(RenderPassColorAttachment { view: ecrit.destination, depth_slice: None, resolve_target: None, ops: Operations::default() })],
        depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None });
    passe.set_pipeline(recette);
    passe.set_bind_group(0, &lies, &[]);
    passe.draw(0..3, 0..1);
}
