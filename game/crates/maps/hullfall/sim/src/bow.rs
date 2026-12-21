//! The Bow (MAP.md 5.6) and MV1, the Settle: the hauler's front section, 90 m long, 32 m wide and 20 m deep, resting
//! on the gorge's east rim with its broken stern propped on the keel spar. Three times a raid it slides 4 m along its
//! keel toward the gorge and tips further nose-down about the rim lip (10°, then 14°, 18°, 22°), eased over a few
//! seconds. Its collision is posed from the tick ([`brushes_at`]), so host and clients agree to the tick, and while it
//! moves, phantom carrier cells over its footprint tell the movement code how far whoever stands on it moved.
//!
//! Hull-local frame: `a` along the keel from the stern (0) to the nose (90), `b` across it (positive to the
//! south-east, as the scar's t), `c` up from the bottom (0) to the roof (20).

use super::data::HullfallData;
use super::geom::{Frame, Rise, bevy};
use super::kit::{Kit, Piece, Role, hole};
use super::layout::{q3, scar};
use crate::movement::collision::{Brush, BrushKind, Look, Plane};
use glam::{Vec2, Vec3};
use std::sync::OnceLock;

pub const LEN: f32 = 90.0;
pub const HALF_W: f32 = 16.0;
pub const HEIGHT: f32 = 20.0;
/// Where along the keel it rests on the lip at the start (before any slide).
pub const PIVOT_A: f32 = 86.0;

/// Deck heights (c).
pub const KEEL_WALK: f32 = 1.5;
pub const CREW_DECK: f32 = 7.5;
pub const BRIDGE_DECK: f32 = 14.5;

/// The crew pad (E4) on the crew deck: its middle (a, b) and half size.
pub const PAD: (f32, f32) = (63.0, 0.0);
pub const PAD_HALF: f32 = 3.0;
pub const PAD_TOP: f32 = CREW_DECK + 0.2;

/// The bulkheads that can jam, by name: (a, door half width).
pub const BULKHEADS: [(&str, f32, f32); 3] = [("crew_1", 24.0, 1.0), ("crew_2", 46.0, 1.0), ("bridge", 70.0, 1.5)];
const DOOR_TOP: f32 = CREW_DECK + 2.2;

/// The Bow's pose: pitch nose-down and how far it has slid toward the gorge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub pitch_deg: f32,
    pub slide_m: f32,
}

/// The Bow's hull-local frame in the design frame for a pose.
pub fn frame(p: Pose) -> Frame {
    let s = &HullfallData::get().settle;
    let base = Frame { o: q3(s.pivot_s, 0.0, s.pivot_z), ..scar() };
    base.pitched(p.pitch_deg).at(Vec3::new(-(PIVOT_A - p.slide_m), 0.0, 0.0))
}

/// The Bow's pieces in its own frame (doors open).
pub fn pieces() -> &'static [Piece] {
    static P: OnceLock<Vec<Piece>> = OnceLock::new();
    P.get_or_init(|| {
        let mut out = Vec::new();
        build(&mut out);
        out
    })
}

/// The leaf of a jammed-shut bulkhead's door, in the Bow's frame.
pub fn door_leaf(name: &str) -> Option<Piece> {
    let (_, a, hw) = BULKHEADS.iter().copied().find(|(n, _, _)| *n == name)?;
    let mut out = Vec::new();
    Kit::new(&mut out, Frame::WORLD).bx((a, a + 0.3), (-hw, hw), (CREW_DECK, DOOR_TOP), Role::Door);
    out.pop()
}

/// Aft of here the Bow's insides are a box inside the shaped skin; forward of it the hull tapers, and the decks and
/// walls step in with it (the bridge reaches out to the skin itself).
pub const NOSE: f32 = 70.0;
const NOSE_STEP: f32 = 4.0;

/// The nose's steps: (a0, a1, the walls' outer half width).
fn nose_steps() -> Vec<(f32, f32, f32)> {
    use super::skin::{FOREBODY_X, half_at};
    let n = ((LEN - NOSE) / NOSE_STEP).round() as usize;
    (0..n)
        .map(|i| {
            let (a0, a1) = (NOSE + NOSE_STEP * i as f32, NOSE + NOSE_STEP * (i + 1) as f32);
            let r = super::rings::ring_at(FOREBODY_X + a1);
            // (ship z is c - 3)
            let at = |c: f32| half_at(&r, c - 3.0);
            let wall = [KEEL_WALK, CREW_DECK, BRIDGE_DECK].into_iter().map(at).fold(HALF_W + 0.5, f32::min) - 0.5;
            (a0, a1.min(LEN - 0.6), wall)
        })
        .collect()
}

fn build(out: &mut Vec<Piece>) {
    let mut k = Kit::new(out, Frame::WORLD);
    let (l, w, h) = (LEN, HALF_W, HEIGHT);
    let iw = w - 0.6;
    let steps = nose_steps();
    // the box inside the shaped skin (`skin::bow`; DIRECTION_LOG 77): bottom (the first piece: `frame_of` reads it),
    // sides (the lip breach on the north side, a window on the south), roof and stern, as far as the nose
    k.bx((0.0, NOSE), (-w, w), (0.0, KEEL_WALK), Role::Deck);
    k.wall_x((0.0, NOSE), (-w, -iw), (KEEL_WALK, h), &[hole(58.0, 84.0, KEEL_WALK, 5.5)], Role::Hull);
    k.wall_x((0.0, NOSE), (iw, w), (KEEL_WALK, h), &[hole(60.0, 63.0, 8.5, 10.5)], Role::Hull);
    // (the roof lies between the solid upper decks and the skin's crown: nobody sees it, so it is not drawn)
    k.bx((0.0, NOSE), (-iw, iw), (h - 0.6, h), Role::Skin);
    k.wall_y((-iw, iw), (0.0, 0.6), (KEEL_WALK, h - 0.6), &[hole(-2.0, 2.0, KEEL_WALK, 5.5)], Role::Hull);
    // the nose: the bottom, the walls up to the bridge deck and the two decks step in as the hull tapers
    let bridge =
        |a: f32| super::skin::half_at(&super::rings::ring_at(super::skin::FOREBODY_X + a), BRIDGE_DECK - 3.0) - 0.3;
    for &(a0, a1, sw) in &steps {
        let si = sw - 0.6;
        k.bx((a0, a1), (-sw, sw), (0.0, KEEL_WALK), Role::Deck);
        let breach = [hole(58.0, 84.0, KEEL_WALK, 5.5)];
        k.wall_x(
            (a0, a1),
            (-sw, -si),
            (KEEL_WALK, BRIDGE_DECK - 0.5),
            if a0 < 84.0 { &breach } else { &[] },
            Role::Bulkhead,
        );
        k.wall_x((a0, a1), (si, sw), (KEEL_WALK, BRIDGE_DECK - 0.5), &[], Role::Bulkhead);
        k.bx((a0, a1), (2.0, si), (KEEL_WALK, CREW_DECK - 0.5), Role::Machinery);
        k.floor((a0, a1), (-si, si), (CREW_DECK - 0.5, CREW_DECK), &[], Role::Deck);
        // the bridge deck reaches to the skin, metre by metre
        // (finer where the nose closes fastest, so no gap by the skin is wide enough to fall through)
        let n = ((a1 - a0) / if a0 < 82.0 { 2.0 } else { 1.0 }).ceil() as usize;
        for j in 0..n {
            let (b0, b1) = (a0 + (a1 - a0) * j as f32 / n as f32, a0 + (a1 - a0) * (j + 1) as f32 / n as f32);
            let half = bridge(b1);
            k.floor((b0, b1), (-half, half), (BRIDGE_DECK - 0.5, BRIDGE_DECK), &[(74.0, 86.0, -1.5, 1.5)], Role::Deck);
        }
    }
    // the bridge's front frames: a door to the nose at the keel walk, the bridge's windows
    let fw = steps.last().map_or(iw, |s| s.2);
    k.wall_y(
        (-fw, fw),
        (l - 0.6, l),
        (KEEL_WALK, h - 0.6),
        &[hole(-2.0, 2.0, KEEL_WALK, 5.5), hole(-10.0, 10.0, 15.5, 18.5)],
        Role::Bulkhead,
    );
    let (a0, a1) = (0.6, NOSE);
    // the keel walk (b -2..2) runs the whole length under a low ceiling; machinery either side; the lower hold opens
    // on its north side from a 50
    k.bx((a0, 50.0), (-2.0, 2.0), (5.5, CREW_DECK - 0.5), Role::Machinery);
    k.floor((a0, a1), (2.0, iw), (KEEL_WALK, CREW_DECK - 0.5), &[(6.0, 16.0, 2.0, 5.0)], Role::Machinery);
    k.bx((a0, 50.0), (-iw, -2.0), (KEEL_WALK, CREW_DECK - 0.5), Role::Machinery);
    // stairs up to the crew deck: from a notch off the keel walk aft, and in the lower hold; both rise toward the
    // nose, the only way a stair stays walkable as the Bow tips
    k.slab((6.0, 16.0), (2.0, 5.0), KEEL_WALK, CREW_DECK, Rise::PosX, 0.4, Role::Stair);
    k.slab((52.0, 62.0), (-14.0, -11.0), KEEL_WALK, CREW_DECK, Rise::PosX, 0.4, Role::Stair);
    k.floor(
        (a0, a1),
        (-iw, iw),
        (CREW_DECK - 0.5, CREW_DECK),
        &[(6.0, 16.0, 2.0, 5.0), (52.0, 62.0, -14.0, -11.0)],
        Role::Deck,
    );
    // above the crew deck aft of the bridge: the upper decks, solid in the blockout
    k.bx((a0, 70.0), (-iw, iw), (12.5, h - 0.6), Role::Machinery);
    // bulkheads across the crew deck, their doors open (jams add the leaves)
    for (_, a, hw) in BULKHEADS {
        let top = if a >= 70.0 { BRIDGE_DECK - 0.5 } else { 12.5 };
        k.wall_y((-iw, iw), (a, a + 0.3), (CREW_DECK, top), &[hole(-hw, hw, CREW_DECK, DOOR_TOP)], Role::Bulkhead);
    }
    // three cabins on the south side between the crew bulkheads
    k.wall_x(
        (24.3, 46.0),
        (7.7, 8.0),
        (CREW_DECK, 12.5),
        &[
            hole(28.0, 29.2, CREW_DECK, DOOR_TOP),
            hole(35.0, 36.2, CREW_DECK, DOOR_TOP),
            hole(41.5, 42.7, CREW_DECK, DOOR_TOP),
        ],
        Role::Bulkhead,
    );
    for a in [31.5, 38.5] {
        k.bx((a, a + 0.2), (8.0, iw), (CREW_DECK, 12.5), Role::Bulkhead);
    }
    // the stair up to the bridge deck
    k.slab((74.0, 86.0), (-1.5, 1.5), CREW_DECK, BRIDGE_DECK, Rise::PosX, 0.4, Role::Stair);
    // consoles under the bridge windows
    k.bx((86.5, 88.0), (-10.0, 10.0), (BRIDGE_DECK, BRIDGE_DECK + 1.0), Role::Machinery);
    // the crew pad
    k.bx((PAD.0 - PAD_HALF, PAD.0 + PAD_HALF), (PAD.1 - PAD_HALF, PAD.1 + PAD_HALF), (CREW_DECK, PAD_TOP), Role::Pad);
    // the shaped skin round it all
    super::skin::bow(out);
}

// ------------------------------------------------------------------------------------------------- the Settle

fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Where the Settle is at a moment of the raid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SettleState {
    pub pose: Pose,
    /// How many settles have finished.
    pub stage: u32,
    /// A settle is under way.
    pub moving: bool,
    /// Seconds until the next settle starts, while its warning (the groan, the dust) is on.
    pub warning: Option<f32>,
}

/// The raid clock (seconds) at a tick.
pub fn raid_time(tick: u32, hz: f32) -> f32 {
    (tick as f64 / hz as f64).rem_euclid(HullfallData::get().raid_s as f64) as f32
}

/// The Settle at raid time `r` (seconds).
pub fn settle_at(r: f32) -> SettleState {
    let s = &HullfallData::get().settle;
    let mut pose = Pose { pitch_deg: s.pitch_deg[0], slide_m: 0.0 };
    let (mut stage, mut moving, mut warning) = (0, false, None);
    for (i, &t) in s.times_s.iter().enumerate() {
        let k = ease((r - t) / s.move_s);
        pose.pitch_deg += k * (s.pitch_deg[i + 1] - s.pitch_deg[i]);
        pose.slide_m += k * s.slide_m;
        if r >= t + s.move_s {
            stage = i as u32 + 1;
        } else if r > t {
            moving = true;
        } else if r > t - s.warn_s && warning.is_none() {
            warning = Some(t - r);
        }
    }
    SettleState { pose, stage, moving, warning }
}

/// The pose at the end of each stage (0 = the start).
pub fn stage_pose(stage: u32) -> Pose {
    let s = &HullfallData::get().settle;
    let i = (stage as usize).min(s.pitch_deg.len() - 1);
    Pose { pitch_deg: s.pitch_deg[i], slide_m: s.slide_m * i as f32 }
}

/// The bulkhead doors jammed shut at a stage.
pub fn jammed_shut(stage: u32) -> Vec<&'static str> {
    let s = &HullfallData::get().settle;
    if stage < s.jam_stage {
        return vec![];
    }
    BULKHEADS.iter().map(|b| b.0).filter(|n| s.jam_shut.iter().any(|j| j == n)).collect()
}

/// Whether the crew pad (E4) works at a stage.
pub fn pad_works(stage: u32) -> bool {
    stage < HullfallData::get().settle.pad_off_stage
}

/// The crew pad's middle (design frame, on its top) in a pose.
pub fn pad_at(p: Pose) -> Vec3 {
    frame(p).p(Vec3::new(PAD.0, PAD.1, PAD_TOP))
}

/// Whether design point `p` lies inside the Bow's hull box in the pose of `stage`.
pub fn holds(p: Vec3, stage: u32) -> bool {
    let l = frame(stage_pose(stage)).local(p);
    (0.0..=LEN).contains(&l.x) && l.y.abs() <= HALF_W && (0.0..=HEIGHT).contains(&l.z)
}

/// A point fixed to the Bow, given in its starting pose (loot.ron's `hf_bow_*` spots), where it is once `stage`
/// settles have happened. The Bow only pitches about its own cross axis, so a spot's yaw does not change.
pub fn carried_from_start(p: Vec3, stage: u32) -> Vec3 {
    frame(stage_pose(stage)).p(frame(stage_pose(0)).local(p))
}

/// The Bow's solid pieces posed (design frame), with the leaves of the doors jammed at `stage`.
pub fn posed(p: Pose, stage: u32) -> Vec<Piece> {
    let f = frame(p);
    let mut v: Vec<Piece> = pieces().iter().map(|s| s.in_frame(&f)).collect();
    for name in jammed_shut(stage) {
        if let Some(leaf) = door_leaf(name) {
            v.push(leaf.in_frame(&f));
        }
    }
    v
}

fn posed_brushes(p: Pose, stage: u32) -> Vec<Brush> {
    posed(p, stage).iter().map(|s| s.brush()).collect()
}

/// The brushes of a pose at rest, cached per stage.
fn rest_brushes(stage: u32) -> Vec<Brush> {
    static CACHE: OnceLock<Vec<Vec<Brush>>> = OnceLock::new();
    let c = CACHE.get_or_init(|| (0..=3).map(|i| posed_brushes(stage_pose(i), i)).collect());
    c[(stage as usize).min(c.len() - 1)].clone()
}

/// A carrier: a cell of the Bow's footprint that tells [`crate::movement::collision::CollisionWorld::carry`] how
/// far whoever stands in it moved this tick. It never collides (its planes contradict each other); its box is the
/// cell's column from the Bow's bottom to its roof, and the carry's `moved.y` is that column's height, so anyone
/// standing on any deck of the column rides. Only the horizontal part of the move is a move; rising and dropping
/// come from the decks themselves.
fn carrier(min: Vec3, max: Vec3) -> Brush {
    let planes = vec![Plane { normal: Vec3::Y, dist: -1.0e6 }, Plane { normal: Vec3::NEG_Y, dist: -1.0e6 }];
    Brush { planes, min, max, kind: BrushKind::Solid, look: Look::Invisible, ramp: None, phys: None }
}

/// The shaped skin's bounds in the Bow's frame (its keel hangs under the box, its crown and shoulders stand over and
/// outside it, its nose runs on): whoever stands anywhere on it rides.
pub const SKIN: (Vec3, Vec3) = (Vec3::new(-1.0, -21.5, -5.5), Vec3::new(109.0, 21.5, 24.0));

/// The carrier cells for a move from pose `prev` to pose `now`.
pub fn carriers(prev: Pose, now: Pose) -> Vec<(Brush, Vec3)> {
    let cell = HullfallData::get().settle.carry_cell_m;
    let (fp, fnow) = (frame(prev), frame(now));
    // the footprint's bounds (design x, y)
    let (mut lo, mut hi) = (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY));
    for a in [SKIN.0.x, SKIN.1.x] {
        for b in [SKIN.0.y, SKIN.1.y] {
            for c in [SKIN.0.z, SKIN.1.z] {
                let p = fnow.p(Vec3::new(a, b, c)).truncate();
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
    }
    let pad = cell * 0.71 * now.pitch_deg.to_radians().tan() + 0.3;
    let mut out = Vec::new();
    let (i0, i1) = ((lo.x / cell).floor() as i32, (hi.x / cell).ceil() as i32);
    let (j0, j1) = ((lo.y / cell).floor() as i32, (hi.y / cell).ceil() as i32);
    for j in j0..j1 {
        for i in i0..i1 {
            let p = Vec2::new((i as f32 + 0.5) * cell, (j as f32 + 0.5) * cell);
            // where the vertical line through the cell meets the hull-local planes c = 0 and c = HEIGHT
            let at = |c: f32| {
                let (o, w) = (fnow.o, fnow.w);
                let z = o.z + (c - (p.x - o.x) * w.x - (p.y - o.y) * w.y) / w.z;
                p.extend(z)
            };
            let (bot, top) = (at(SKIN.0.z), at(SKIN.1.z + 0.1));
            let mid = at(HEIGHT * 0.5);
            let l = fnow.local(mid);
            if l.x < SKIN.0.x - 0.5 || l.x > SKIN.1.x + 0.5 || l.y.abs() > SKIN.1.y + 0.5 {
                continue;
            }
            let moved = fnow.p(l) - fp.p(l);
            let (z0, z1) = (bot.z.min(top.z) - pad, bot.z.max(top.z) + pad);
            let h = cell * 0.5;
            let min = bevy(Vec3::new(p.x - h, p.y + h, z0));
            let max = bevy(Vec3::new(p.x + h, p.y - h, z1));
            let d = bevy(moved);
            out.push((carrier(min, max), Vec3::new(d.x, z1 - z0, d.z)));
        }
    }
    out
}

/// MV1 at a tick: the Bow's brushes (and, while it moves, its carriers) and how far each moved since the tick
/// before.
pub fn brushes_at(tick: u32, hz: f32) -> (Vec<Brush>, Vec<Vec3>) {
    let now = settle_at(raid_time(tick, hz));
    let prev = settle_at(raid_time(tick.saturating_sub(1), hz));
    let mut brushes = if now.moving || now.pose != stage_pose(now.stage) {
        posed_brushes(now.pose, now.stage)
    } else {
        rest_brushes(now.stage)
    };
    let mut moved = vec![Vec3::ZERO; brushes.len()];
    // a raid's wrap puts it back at the start: no carry across that
    let wrapped = prev.stage > now.stage;
    if (now.moving || prev.moving) && !wrapped && now.pose != prev.pose {
        // each piece moved as its middle did: a deck or a wall coming into a player shoves them along with it
        // (`CollisionWorld::mover_push`), which also carries them while the rising deck has them in it
        let (fp, fnow) = (frame(prev.pose), frame(now.pose));
        for (b, m) in brushes.iter().zip(moved.iter_mut()) {
            let c = (b.min + b.max) * 0.5;
            let l = fnow.local(Vec3::new(c.x, -c.z, c.y));
            *m = bevy(fnow.p(l) - fp.p(l));
        }
        for (b, d) in carriers(prev.pose, now.pose) {
            brushes.push(b);
            moved.push(d);
        }
    }
    (brushes, moved)
}

/// The Bow's frame read back from its posed brushes (the first is its bottom, a box from (0, -16, 0) to
/// (90, 16, 1.5)), for the art: it follows the collision without needing the tick.
pub fn frame_of(brushes: &[Brush]) -> Option<Frame> {
    let b = brushes.first()?;
    if b.planes.len() < 6 {
        return None;
    }
    let design = |p: Vec3| Vec3::new(p.x, -p.z, p.y);
    let (u, v, w) = (b.planes[0].normal, b.planes[2].normal, b.planes[4].normal);
    let o = u * -b.planes[1].dist + v * (HALF_W - b.planes[3].dist) + w * -b.planes[5].dist;
    Some(Frame { o: design(o), u: design(u), v: design(v), w: design(w) })
}

/// The settle stage a pose's pitch says it is at (0-3; mid-settle, the stage it left).
pub fn stage_of(f: &Frame) -> u32 {
    let pitch = (-f.u.z).asin().to_degrees();
    let s = &HullfallData::get().settle;
    s.pitch_deg.iter().skip(1).filter(|&&p| pitch >= p - 0.01).count() as u32
}

/// Whether a set of the Bow's brushes has its jammed doors in (the brush after its pieces is a door leaf).
pub fn doors_jammed(brushes: &[Brush]) -> bool {
    brushes.get(pieces().len()).is_some_and(|b| b.look != Look::Invisible)
}

#[cfg(test)]
pub(crate) fn rest(stage: u32) -> Vec<Brush> {
    rest_brushes(stage)
}
