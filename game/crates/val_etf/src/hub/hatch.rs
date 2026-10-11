//! The hatch climb (LAYOUT.md sections 4b and 6): leaving the ship for a launch, Rain climbs down the belly hatch
//! (`HATCH_drop_pod`) into her pod before the launch shot (`pod.rs`) begins.
//!
//! The ship stays on screen while she climbs ([`super::ShipView`] holds until the climb is done): the view fades to
//! black, cuts to above the hatch looking down as the grate (`hatch.cover`, the art's hinged node) swings open with a
//! hiss, goes down the well toward the docked pod and fades to black again, a thump at the bottom; then the ship goes
//! and the launch shot fades in. Input is off meanwhile. Numbers: `hub.ron` `hatch`.
//!
//! When: START MATCH from a lobby's ship (everyone climbs into their own pod), and the host leaving its own ship for a
//! match or the range. A join does not climb: where it lands is not known yet (a lobby is the host's ship again).

use super::data::{HatchSpec, HubData};
use super::greybox::{ShipSockets, Socket};
use super::route::ease;
use super::{ShipScene, ship_shown};
use crate::sound::{Play, Sfx};
use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (climb_sounds, swing_cover).in_set(super::HubSet::Camera).run_if(ship_shown));
}

/// The climb under way: seconds since it began, and which of its sounds have played.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct HatchClimb {
    pub t: f32,
    hissed: bool,
    landed: bool,
}

/// Does leaving the ship climb down the hatch first? From a lobby's ship (START MATCH), or the host leaving its own
/// ship (HOST, the range). A join does not: it may land in a lobby, which is the host's ship again.
pub fn climbs(was_lobby: bool, hosting: bool) -> bool {
    was_lobby || hosting
}

/// The climb at `t` seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClimbFrame {
    /// The view is at the hatch (else it holds where it was, fading out).
    pub at_hatch: bool,
    /// How open the grate is and how far down she is (0..1).
    pub cover: f32,
    pub down: f32,
    /// Black over the view (0..1).
    pub black: f32,
    /// The climb is over: the ship may go.
    pub done: bool,
}

/// How long the whole climb takes.
pub fn climb_length(spec: &HatchSpec) -> f32 {
    spec.fade_s + spec.open_s + spec.climb_s
}

pub fn climb_frame(spec: &HatchSpec, t: f32) -> ClimbFrame {
    let fade = spec.fade_s.max(1e-3);
    if t < spec.fade_s {
        return ClimbFrame { at_hatch: false, cover: 0.0, down: 0.0, black: t / fade, done: false };
    }
    let u = t - spec.fade_s;
    let rest = spec.open_s + spec.climb_s;
    // Clearing after the cut, darkening again over the end of the way down.
    let black = (1.0 - u / fade).max((u - (rest - spec.fade_s)) / fade).clamp(0.0, 1.0);
    ClimbFrame {
        at_hatch: true,
        cover: ease(u, spec.open_s),
        down: ease(u - spec.open_s, spec.climb_s),
        black,
        done: t >= climb_length(spec),
    }
}

/// The view down the hatch, `down` (0..1) of the way: behind the hatch's centre, looking down toward its facing.
pub fn climb_view(spec: &HatchSpec, hatch: &Socket, down: f32) -> Transform {
    let ahead = Vec3::new(hatch.forward.x, 0.0, hatch.forward.z).normalize_or(Vec3::Z);
    let floor = Vec3::new(hatch.pos.x, hatch.pos.y, hatch.pos.z);
    let eye = floor - ahead * spec.back_m + Vec3::Y * (spec.eye_m - spec.drop_m * down);
    let pitch = (spec.pitch_top_deg + (spec.pitch_bottom_deg - spec.pitch_top_deg) * down).to_radians();
    let look = ahead * pitch.cos() + Vec3::Y * pitch.sin();
    Transform::from_translation(eye).looking_to(look, ahead)
}

/// The camera during the climb (`player::place_camera`): the view at the hatch and the black over it.
pub fn climb_camera(hub: &HubData, sockets: &ShipSockets, climb: &HatchClimb) -> (Option<Transform>, f32) {
    let f = climb_frame(&hub.hatch, climb.t);
    let at = sockets.get("HATCH_drop_pod").filter(|_| f.at_hatch).map(|h| climb_view(&hub.hatch, &h, f.down));
    (at, f.black)
}

/// The hiss as the grate opens, the thump at the bottom.
fn climb_sounds(hub: Res<HubData>, climb: Option<ResMut<HatchClimb>>, mut sfx: Sfx) {
    let Some(mut climb) = climb else { return };
    let f = climb_frame(&hub.hatch, climb.t);
    if f.at_hatch && !climb.hissed {
        climb.hissed = true;
        sfx.play(Play::new(&hub.hatch.hiss_sound));
    }
    if f.down >= 1.0 && !climb.landed {
        climb.landed = true;
        sfx.play(Play::new(&hub.hatch.land_sound));
    }
}

/// The grate's rest rotation (it swings from there).
#[derive(Component)]
struct CoverRest(Quat);

/// The art's grate swings open while she climbs (shut otherwise).
fn swing_cover(
    hub: Res<HubData>,
    climb: Option<Res<HatchClimb>>,
    names: Query<(Entity, &Name, Option<&CoverRest>), With<Transform>>,
    scene: Query<(), With<ShipScene>>,
    parents: Query<&ChildOf>,
    mut transforms: Query<&mut Transform>,
    mut commands: Commands,
    mut found: Local<Option<Entity>>,
) {
    let spec = &hub.hatch;
    let open = climb.map(|c| climb_frame(spec, c.t).cover);
    // The node, looked for when a climb begins (each showing of the ship spawns its own; the greybox has none).
    if open.is_some() && found.is_none_or(|e| names.get(e).is_err()) {
        *found = names
            .iter()
            .find(|(e, n, _)| n.as_str() == spec.cover && parents.iter_ancestors(*e).any(|a| scene.contains(a)))
            .map(|(e, ..)| e);
    }
    let Some(cover) = *found else { return };
    let Ok((_, _, rest)) = names.get(cover) else {
        *found = None;
        return;
    };
    let Ok(mut t) = transforms.get_mut(cover) else { return };
    let Some(rest) = rest.map(|r| r.0) else {
        commands.entity(cover).insert(CoverRest(t.rotation));
        return;
    };
    let axis = Vec3::from(spec.cover_axis).normalize_or(Vec3::NEG_Z);
    let want = Quat::from_axis_angle(axis, spec.cover_open_deg.to_radians() * open.unwrap_or(0.0)) * rest;
    if t.rotation != want {
        t.rotation = want;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::greybox::Greybox;

    /// The climb: fade out, cut to the hatch, the grate opens, down the well, black at the end; about a second.
    #[test]
    fn the_climb_fades_opens_and_goes_down() {
        let spec = HubData::embedded().hatch;
        let len = climb_length(&spec);
        assert!((0.6..=1.6).contains(&len), "a short climb: {len} s");
        let start = climb_frame(&spec, 0.0);
        assert!(!start.at_hatch && start.black == 0.0 && !start.done);
        let cut = climb_frame(&spec, spec.fade_s);
        assert!(cut.at_hatch && cut.black > 0.99 && cut.cover == 0.0, "the cut is at black: {cut:?}");
        let open = climb_frame(&spec, spec.fade_s + spec.open_s);
        assert!(open.cover > 0.99 && open.down == 0.0 && open.black == 0.0, "{open:?}");
        let end = climb_frame(&spec, len);
        assert!(end.done && end.down > 0.99 && end.black > 0.99, "black at the bottom: {end:?}");
        assert!(!climb_frame(&spec, len - 0.01).done);
    }

    /// She looks down into the hatch from above it and ends below the deck, still over the hatch.
    #[test]
    fn the_view_goes_down_the_well() {
        let hub = HubData::embedded();
        let hatch = Greybox::embedded().sockets().get("HATCH_drop_pod").expect("the greybox has the hatch");
        let top = climb_view(&hub.hatch, &hatch, 0.0);
        let bottom = climb_view(&hub.hatch, &hatch, 1.0);
        assert!(top.translation.y > 1.0 && bottom.translation.y < hatch.pos.y, "{top:?} {bottom:?}");
        assert!(top.forward().y < -0.5 && bottom.forward().y < top.forward().y, "looking down, more at the bottom");
        let flat = |p: Vec3| Vec2::new(p.x - hatch.pos.x, p.z - hatch.pos.z).length();
        assert!(flat(top.translation) < 0.75 && flat(bottom.translation) < 0.75, "inside the 1.5 m hatch");
    }

    /// The climb plays from a lobby (START MATCH) and for the host's own launch; not for a join.
    #[test]
    fn who_climbs() {
        assert!(climbs(true, false) && climbs(false, true) && climbs(true, true));
        assert!(!climbs(false, false), "a join may land in a lobby");
    }

    /// Its sounds are in `sounds.ron`.
    #[test]
    fn the_climb_sounds_exist() {
        let hub = HubData::embedded();
        let sounds = crate::sound::SoundData::embedded();
        assert!(sounds.sounds.contains_key(&hub.hatch.hiss_sound) && sounds.sounds.contains_key(&hub.hatch.land_sound));
    }
}
