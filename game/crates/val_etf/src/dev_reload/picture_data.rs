//! The data a picture depends on, opted into live reload ([`super::DataReloadAppExt`]): the maps' lighting, the
//! interior light, the cel material's numbers and the new maps' art data.
//!
//! - `data/lighting.ron`: the [`Lighting`] resource is replaced; `lighting::apply_lighting` puts it on every frame.
//! - `data/interiors.ron`: [`InteriorData`] is replaced and the current map's volumes are taken again; the level is
//!   rebuilt in a capture session (the sun occluders).
//! - `data/harbour_art.ron`: every cel material still on the file's old numbers takes the new ones at once (the
//!   harbour and the new maps share them); the level is rebuilt in a capture session (water, sky and lamps).
//! - `data/new_maps/`: the new maps read their art data when the level is spawned: the level is rebuilt in a
//!   capture session.
//!
//! Not opted in: `data/ui_theme.ron` is read once into a global (`ui_kit::theme`); it needs a hook there before it
//! can follow a change.

use super::DataReloadAppExt;
use crate::harbour::{CelMaterial, CelUniform, HarbourArtData};
use crate::lighting::Lighting;
use crate::render::interior::{ActiveInteriors, InteriorData};
use bevy::prelude::*;

/// The cel numbers the materials were last given from `harbour_art.ron`.
#[derive(Resource, Debug, Clone, Copy)]
struct LastCel(CelUniform);

pub fn opt_in(app: &mut App) {
    app.reload_resource_on_change("data/lighting.ron", Lighting::load);

    app.on_data_change("data/interiors.ron", |world: &mut World| {
        world.insert_resource(InteriorData::load());
        world.insert_resource(ActiveInteriors::default());
    })
    .respawn_level_on_change("data/interiors.ron");

    app.insert_resource(LastCel(HarbourArtData::load().cel.uniform()));
    app.on_data_change("data/harbour_art.ron", |world: &mut World| {
        let new = HarbourArtData::load().cel.uniform();
        let old = std::mem::replace(&mut world.resource_mut::<LastCel>().0, new);
        let Some(mut materials) = world.get_resource_mut::<Assets<CelMaterial>>() else { return };
        let ids: Vec<_> = materials.iter().filter(|(_, m)| m.extension.cel == old).map(|(id, _)| id).collect();
        for id in ids {
            if let Some(mut m) = materials.get_mut(id) {
                m.extension.cel = new;
            }
        }
    })
    .respawn_level_on_change("data/harbour_art.ron");

    // The ground's and the big surfaces' look (DIRECTION_LOG 73-75): the level's materials carry its numbers, so the
    // level is rebuilt with the new ones.
    app.on_data_change("data/surface_look.ron", |_world: &mut World| {
        vetf_art::harbour::surface::SurfaceLook::reload();
    })
    .respawn_level_on_change("data/surface_look.ron");

    app.respawn_level_on_change("data/new_maps/");
    // The builder's placements layers (design/systems/BUILDER_MODE.md): a saved layer or proposal shows in the next
    // picture.
    app.respawn_level_on_change("maps/").respawn_level_on_change("data/builder.ron");
}
