//! LOD crossfades under a depth-only prepass (the "blue ghost trees").
//!
//! Every LOD switch fades with a dither over a short band (`VisibilityRange` margins, `view_distance.rs`): the trees'
//! LOD0, LOD1 and impostors, the extraction terrain's chunks, WERVIK TOWN's houses. Bevy 0.19 applies that dither
//! in the prepass only on its full fragment path (`PREPASS_FRAGMENT`: a normal, motion-vector or deferred
//! prepass). A depth-only prepass (contact shadows without TAA, or the decals, which keep one on) writes the full
//! depth of both crossfading LODs; the main pass then drops each one's dithered pixels, and wherever the dropped LOD
//! was the nearer one nothing else can draw there (it is behind that depth), not even the sky: the camera's clear
//! colour (pale blue) shows through in the dither pattern. So a camera with a depth prepass and no other prepass
//! gets a normal prepass too (no CPU cost; the prepass runs Bevy's own cheap fragment with the dither), and loses
//! it again when the depth prepass goes or a motion-vector, deferred or someone else's normal prepass takes over.

use bevy::core_pipeline::prepass::{DeferredPrepass, DepthPrepass, MotionVectorPrepass, NormalPrepass};
use bevy::prelude::*;

pub struct CrossfadePlugin;

impl Plugin for CrossfadePlugin {
    fn build(&self, app: &mut App) {
        // PostUpdate: after the settings (video.rs) and the decals put or take a depth prepass this frame.
        app.add_systems(PostUpdate, keep_prepass_dither);
    }
}

/// The normal prepass this module added (so it only ever takes away its own).
#[derive(Component)]
struct DitherNormals;

/// Whether a camera needs a normal prepass for the crossfade dither: it has a depth prepass whose fragment would
/// skip the dither (no motion-vector, deferred or other normal prepass).
pub fn needs_dither_normals(depth: bool, motion: bool, deferred: bool, other_normal: bool) -> bool {
    depth && !motion && !deferred && !other_normal
}

#[allow(clippy::type_complexity)]
fn keep_prepass_dither(
    mut commands: Commands,
    cameras: Query<
        (
            Entity,
            Has<DepthPrepass>,
            Has<MotionVectorPrepass>,
            Has<DeferredPrepass>,
            Has<NormalPrepass>,
            Has<DitherNormals>,
        ),
        With<Camera3d>,
    >,
) {
    for (e, depth, motion, deferred, normal, ours) in &cameras {
        let want = needs_dither_normals(depth, motion, deferred, normal && !ours);
        if want && !normal {
            commands.entity(e).insert((NormalPrepass, DitherNormals));
        } else if !want && ours {
            commands.entity(e).remove::<(NormalPrepass, DitherNormals)>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A depth-only prepass gets the normal prepass; any prepass that already runs the full fragment does not.
    #[test]
    fn only_a_depth_only_prepass_needs_the_normals() {
        assert!(needs_dither_normals(true, false, false, false), "contact shadows or decals without TAA");
        assert!(!needs_dither_normals(true, true, false, false), "TAA: the motion vectors run the dither");
        assert!(!needs_dither_normals(true, false, true, false), "deferred");
        assert!(!needs_dither_normals(true, false, false, true), "someone else's normal prepass");
        assert!(!needs_dither_normals(false, false, false, false), "no prepass: the main pass dithers alone");
    }

    /// The system puts the normals on a depth-only camera, keeps them while needed, and takes away only its own.
    #[test]
    fn the_camera_gets_and_loses_its_normals() {
        let mut app = App::new();
        app.add_systems(Update, keep_prepass_dither);
        let cam = app.world_mut().spawn((Camera3d::default(), DepthPrepass)).id();
        app.update();
        assert!(app.world().entity(cam).contains::<NormalPrepass>(), "a depth-only prepass gets normals");
        app.world_mut().entity_mut(cam).insert(MotionVectorPrepass);
        app.update();
        assert!(!app.world().entity(cam).contains::<NormalPrepass>(), "TAA's motion vectors take over");
        app.world_mut().entity_mut(cam).remove::<MotionVectorPrepass>();
        app.update();
        assert!(app.world().entity(cam).contains::<NormalPrepass>());
        app.world_mut().entity_mut(cam).remove::<DepthPrepass>();
        app.update();
        assert!(!app.world().entity(cam).contains::<NormalPrepass>(), "no depth prepass, no normals");
        // someone else's normal prepass stays
        let other = app.world_mut().spawn((Camera3d::default(), NormalPrepass)).id();
        app.update();
        assert!(app.world().entity(other).contains::<NormalPrepass>());
    }
}
