//! The mission props' collision (CAMPAIGN.md 7.1): each prop is a few boxes, and the art draws inside them (Harbour
//! Yard's rule: the art and the collision cannot drift apart). Placed at the prop's foot, turned by its yaw in quarter
//! turns (the boxes are axis-aligned).
//!
//! - The console: a desk at waist height with a slanted screen block on its back half (a frame can stand at it and
//!   look down at the screen).
//! - The beam pad: a low round pad (a square slab under it: a step a frame walks onto) and a post behind it that
//!   carries the emitter.

use super::file::{MissionFile, Prop, PropKind, bevy};
use crate::movement::collision::{Brush, BrushKind};
use glam::Vec3;

/// The console's desk: width (across its front), depth, height (m).
pub const CONSOLE: (f32, f32, f32) = (1.2, 0.6, 1.05);
/// The screen block on the desk's back half: its depth and how far it stands above the desk.
pub const CONSOLE_SCREEN: (f32, f32) = (0.25, 0.55);
/// The beam pad: its radius, the slab's height, and the post (its side, height, and how far behind the pad's middle).
pub const PAD_R: f32 = 2.0;
pub const PAD_H: f32 = 0.12;
pub const PAD_POST: (f32, f32, f32) = (0.45, 2.8, 2.5);

/// A box in the prop's own frame: x across (to its right), y up, z forward (the way it faces); min and max.
type Local = (Vec3, Vec3);

/// The prop's boxes in its own frame.
pub fn local_boxes(kind: PropKind) -> Vec<Local> {
    match kind {
        PropKind::Console => {
            let (w, d, h) = CONSOLE;
            let (sd, sh) = CONSOLE_SCREEN;
            vec![
                (Vec3::new(-w / 2.0, 0.0, -d / 2.0), Vec3::new(w / 2.0, h, d / 2.0)),
                (Vec3::new(-w / 2.0 + 0.05, h, -d / 2.0), Vec3::new(w / 2.0 - 0.05, h + sh, -d / 2.0 + sd)),
            ]
        }
        PropKind::BeamPad => {
            let (side, h, back) = PAD_POST;
            vec![
                (Vec3::new(-PAD_R, 0.0, -PAD_R), Vec3::new(PAD_R, PAD_H, PAD_R)),
                (Vec3::new(-side / 2.0, 0.0, -back - side / 2.0), Vec3::new(side / 2.0, h, -back + side / 2.0)),
            ]
        }
    }
}

/// The prop's facing (the level's frame, horizontal unit): design yaw 0 faces east (+x), 90 north (-z).
pub fn facing(yaw_deg: f32) -> Vec3 {
    let a = yaw_deg.to_radians();
    Vec3::new(a.cos(), 0.0, -a.sin())
}

/// The prop's boxes in the level's frame (its yaw rounded to a quarter turn).
pub fn boxes(p: &Prop) -> Vec<(Vec3, Vec3)> {
    let at = bevy(p.at);
    let f = facing((p.yaw / 90.0).round() * 90.0);
    let f = Vec3::new(f.x.round(), 0.0, f.z.round());
    // its right: the facing turned a quarter clockwise seen from above
    let r = Vec3::new(-f.z, 0.0, f.x);
    local_boxes(p.prop)
        .into_iter()
        .map(|(a, b)| {
            let corners = [a, b, Vec3::new(a.x, a.y, b.z), Vec3::new(b.x, a.y, a.z)];
            let world: Vec<Vec3> = corners.iter().map(|c| at + r * c.x + Vec3::Y * c.y + f * c.z).collect();
            let min = world.iter().fold(Vec3::splat(f32::INFINITY), |m, p| m.min(*p));
            let max = world.iter().fold(Vec3::splat(f32::NEG_INFINITY), |m, p| m.max(*p));
            (Vec3::new(min.x, at.y + a.y, min.z), Vec3::new(max.x, at.y + b.y, max.z))
        })
        .collect()
}

/// Every prop of the mission as solid brushes (posed with the movers every tick: `Level::pose_raid_runs`). A console
/// is no ground to stand on (a frame on its top put its head through the gatehouse's roof, the 2026-12-10 playtest):
/// it blocks and stops bullets but cannot be stood or mantled on. The beam pad is a step a frame walks onto.
pub fn brushes(m: &MissionFile) -> Vec<Brush> {
    m.props
        .iter()
        .flat_map(|p| {
            let kind = match p.prop {
                PropKind::Console => BrushKind::SolidNonWalkable,
                PropKind::BeamPad => BrushKind::Solid,
            };
            boxes(p).into_iter().map(move |(a, b)| Brush::cuboid(a, b, kind))
        })
        .collect()
}

/// Where a frame uses the prop: a console's front (its screen at eye height), a pad's middle.
pub fn use_point(p: &Prop) -> Vec3 {
    let at = bevy(p.at);
    match p.prop {
        PropKind::Console => at + Vec3::Y * (CONSOLE.2 + 0.3),
        PropKind::BeamPad => at + Vec3::Y * PAD_H,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prop_turns_with_its_yaw_and_stands_on_its_foot() {
        let p = |yaw: f32| Prop { id: "c".into(), prop: PropKind::Console, at: (10.0, 20.0, 0.0), yaw };
        let east = boxes(&p(0.0));
        let south = boxes(&p(-90.0));
        // facing east: the desk is deep along x and wide along z; facing south the other way round
        let size = |b: &(Vec3, Vec3)| b.1 - b.0;
        assert!((size(&east[0]).x - CONSOLE.1).abs() < 1e-4 && (size(&east[0]).z - CONSOLE.0).abs() < 1e-4);
        assert!((size(&south[0]).z - CONSOLE.1).abs() < 1e-4 && (size(&south[0]).x - CONSOLE.0).abs() < 1e-4);
        assert!(east.iter().all(|b| b.0.y >= -1e-4));
        // the screen sits on the back half: facing south (+z in the level), behind is north (-z)
        let c = bevy((10.0, 20.0, 0.0));
        assert!(south[1].0.z < c.z && south[1].1.z <= c.z + 1e-4);
        assert_eq!(facing(90.0).round(), Vec3::new(0.0, 0.0, -1.0));
    }

    #[test]
    fn the_console_cannot_be_stood_on_and_the_pad_can() {
        let d = super::super::CampaignData::embedded();
        let m = d.mission("c1_night_shift").unwrap();
        let b = brushes(m);
        let n = |k: PropKind| m.props.iter().filter(|p| p.prop == k).map(|p| boxes(p).len()).sum::<usize>();
        let kinds = |k: BrushKind| b.iter().filter(|x| x.kind == k).count();
        assert_eq!(kinds(BrushKind::SolidNonWalkable), n(PropKind::Console));
        assert_eq!(kinds(BrushKind::Solid), n(PropKind::BeamPad));
    }

    #[test]
    fn the_pad_is_a_step_and_its_post_stands_behind_it() {
        let d = super::super::CampaignData::embedded();
        let m = d.mission("c1_night_shift").unwrap();
        let pad = m.prop("quay_pad").unwrap();
        let b = boxes(pad);
        assert!((b[0].1.y - b[0].0.y - PAD_H).abs() < 1e-4);
        let centre = bevy(pad.at);
        let post = (b[1].0 + b[1].1) / 2.0;
        assert!(Vec3::new(post.x - centre.x, 0.0, post.z - centre.z).length() > d.objectives.defend.pad_m);
        assert_eq!(brushes(m).len(), 4);
    }
}
