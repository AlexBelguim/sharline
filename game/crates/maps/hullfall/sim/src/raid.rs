//! HULLFALL's raid features as data the extraction code can read (MAP.md sections 6.4, 8 and 10): the ziplines, the
//! team spawns for TDM and FFA, the drop-pod points, the extracts, the boss's lairs and patrol, the machine groups'
//! zones and the AI players' starts. The rules (timers, chances, items) are in `hullfall.ron` ([`HullfallData`]).

use super::bow;
use super::data::{ExtractKind, HullfallData, Side};
use super::geom::bevy;
use super::hulls::{self, AFT_S, DERRICK_TOP, TAIL_S};
use super::layout::*;
use super::places::{LOOKOUT_TOP, lookout_frame};
use super::terrain::ground;
use crate::build_mode::{ExtractMarker, ExtractParameters, Placements, SpawnMarker};
use crate::level::{SpawnPoint, Team, Zipline};
use glam::{Vec2, Vec3};

/// A zipline's cable hangs this far over the floor at its ends.
pub const CABLE_OVER: f32 = 2.3;

/// The four ziplines (design frame): name, top end, bottom end.
pub fn zipline_ends() -> Vec<(&'static str, Vec3, Vec3)> {
    let up = Vec3::Z * CABLE_OVER;
    let lk = lookout_frame();
    // each top end just past its platform's edge, so the hanging rider leaves the platform at once
    let z1a = lk.p(Vec3::new(6.2, 0.0, LOOKOUT_TOP - lk.o.z)) + up;
    // inside Recovery Camp's fence (the watch line's foot, STORY_LAYOUT 6)
    let z1b = Vec2::new(528.0, 630.0);
    let z2a = hulls::derrick_at() + d() * 6.3;
    let z2b = Vec2::new(258.0, 395.0);
    let z3a = TAIL_S.frame().p(Vec3::new(40.0, TAIL_S.half_w + 0.2, TAIL_S.top)) + up;
    // the ropeway foot by the Fire Road (small place 2)
    let z3b = Vec2::new(902.0, 512.0);
    let z4a = Z4_SPUR;
    // on the wing deck in the bay where the shaped hull's north shoulder is torn away (`skin::AFT_GASHES`); a little
    // higher at the deck end, so the rider coming up clears the hull side's top
    let z4b = AFT_S.frame().p(Vec3::new(60.0, -21.5, AFT_S.top)) + up + Vec3::Z * 0.6;
    let g = |p: Vec2| p.extend(ground(p.x, p.y)) + up;
    vec![("Z1", z1a, g(z1b)), ("Z2", z2a.extend(DERRICK_TOP) + up, g(z2b)), ("Z3", z3a, g(z3b)), ("Z4", g(z4a), z4b)]
}

pub fn ziplines() -> Vec<Zipline> {
    zipline_ends().into_iter().map(|(_, a, b)| Zipline { a: bevy(a), b: bevy(b) }).collect()
}

/// A drop zone's pod points: three along its long side.
pub fn insertion_points(rect: (f32, f32, f32, f32)) -> [Vec2; 3] {
    let (x0, y0, x1, y1) = rect;
    let c = Vec2::new((x0 + x1) * 0.5, (y0 + y1) * 0.5);
    let along = if x1 - x0 > y1 - y0 { Vec2::X * (x1 - x0) * 0.35 } else { Vec2::Y * (y1 - y0) * 0.35 };
    [c - along, c, c + along]
}

/// The yaw (design degrees) from `p` toward the middle of the map.
fn facing_middle(p: Vec2) -> f32 {
    let d = Vec2::new(500.0, 400.0) - p;
    d.y.atan2(d.x).to_degrees()
}

/// TDM and FFA spawns: the drop zones' pod points, west side team A, east side team B.
pub fn spawns() -> Vec<SpawnPoint> {
    let mut out = Vec::new();
    for ins in &HullfallData::get().insertions {
        let team = match ins.side {
            Side::West => Team::A,
            Side::East => Team::B,
        };
        for p in insertion_points(ins.rect) {
            // the feet where a dropped box lands: the highest ground under its footprint
            let z = [(0.0, 0.0), (0.33, 0.33), (-0.33, 0.33), (0.33, -0.33), (-0.33, -0.33)]
                .iter()
                .map(|&(dx, dy)| ground(p.x + dx, p.y + dy))
                .fold(f32::MIN, f32::max);
            out.push(SpawnPoint {
                pos: bevy(p.extend(z + 0.01)),
                yaw: crate::maps::design_yaw(facing_middle(p)),
                team: Some(team),
            });
        }
    }
    out
}

/// The drop zones' rects, for keeping trees off them.
pub fn clear_rects() -> Vec<(Vec2, Vec2)> {
    HullfallData::get()
        .insertions
        .iter()
        .map(|i| (Vec2::new(i.rect.0, i.rect.1), Vec2::new(i.rect.2, i.rect.3)))
        .collect()
}

/// Where an extract is (design frame, on its floor). The crew pad's is where the Bow is at the start.
pub fn extract_at(id: &str) -> Option<Vec3> {
    let e = HullfallData::get().extracts.iter().find(|e| e.id == id)?;
    Some(match e.kind {
        ExtractKind::CrewPad { .. } => bow::pad_at(bow::stage_pose(0)),
        _ => Vec2::new(e.at.0, e.at.1).extend(ground(e.at.0, e.at.1)),
    })
}

/// The extraction placements: drop-pod points and extracts. (Container and loot spots are in
/// `game/assets/maps/hullfall/loot.ron`.)
pub fn placements() -> Placements {
    let data = HullfallData::get();
    let mut p = Placements::empty(MAP_ID_FOR_PLACEMENTS);
    for ins in &data.insertions {
        for (k, q) in insertion_points(ins.rect).iter().enumerate() {
            p.spawns.push(SpawnMarker {
                id: format!("{}_{}", ins.id, k + 1),
                position: [q.x as f64, q.y as f64, ground(q.x, q.y) as f64],
                yaw_deg: facing_middle(*q) as f64,
                mode: "extraction".into(),
                team: Some(match ins.side {
                    Side::West => "west".into(),
                    Side::East => "east".into(),
                }),
                group: Some(if ins.sixteen { format!("{}_sixteen", ins.id) } else { ins.id.clone() }),
                locked: true,
            });
        }
    }
    for e in &data.extracts {
        let at = extract_at(&e.id).expect("every extract has a place");
        let (kind, parameters) = match &e.kind {
            ExtractKind::Always => ("always", ExtractParameters::default()),
            ExtractKind::Item { item, open_s, .. } => (
                "item",
                ExtractParameters {
                    required_item: Some(item.clone()),
                    duration_seconds: Some(*open_s as f64),
                    ..Default::default()
                },
            ),
            ExtractKind::Event { open_s, .. } => (
                "event",
                ExtractParameters {
                    condition: Some("listener_awake".into()),
                    duration_seconds: Some(*open_s as f64),
                    ..Default::default()
                },
            ),
            ExtractKind::CrewPad { .. } => {
                ("condition", ExtractParameters { condition: Some("bow_crew_pad".into()), ..Default::default() })
            }
        };
        p.extracts.push(ExtractMarker {
            id: e.id.clone(),
            name: e.name.clone(),
            position: [at.x as f64, at.y as f64, at.z as f64],
            yaw_deg: 0.0,
            shape: "sphere".into(),
            radius_m: e.radius_m as f64,
            size_m: None,
            kind: kind.into(),
            parameters,
            mode: "extraction".into(),
            locked: true,
        });
    }
    p
}

const MAP_ID_FOR_PLACEMENTS: &str = super::MAP_ID;

/// The boss's lairs (design frame; the bridge's is where the Bow is at the start: it rides with the Bow) with their
/// weights, and the patrol it walks between them.
pub fn boss_lairs() -> Vec<(&'static str, Vec3, f32)> {
    let w = |id: &str| HullfallData::get().boss.lairs.iter().find(|l| l.0 == id).map_or(0.0, |l| l.1);
    let c = crater();
    vec![
        ("crater", c.extend(CRATER_FLOOR_Z), w("crater")),
        ("bridge", bow::frame(bow::stage_pose(0)).p(Vec3::new(80.0, 0.0, bow::BRIDGE_DECK)), w("bridge")),
        ("drive_room", TAIL_S.frame().p(Vec3::new(22.0, 0.0, 7.0)), w("drive_room")),
    ]
}

/// The Castaway's patrol: crater, the cut, Hold Fore, the Furrow, the lip breach.
pub fn boss_patrol() -> Vec<Vec3> {
    let c = crater();
    let g = |p: Vec2| p.extend(ground(p.x, p.y));
    vec![
        c.extend(CRATER_FLOOR_Z),
        g(c - Vec2::Y * 50.0),
        g(q(390.0, 40.0)),
        hulls::FORE_S.frame().p(Vec3::new(40.0, 0.0, 0.0)),
        q3(500.0, 0.0, scar_floor(500.0)),
        g(q(636.0, -19.0)),
    ]
}

/// Each machine group's zone: id, middle (design frame).
pub fn machine_zones() -> Vec<(&'static str, Vec3)> {
    let g = |p: Vec2| p.extend(ground(p.x, p.y));
    let (t, a, f) = (TAIL_S.frame(), AFT_S.frame(), hulls::FORE_S.frame());
    vec![
        ("ember_pack", q3(180.0, 0.0, scar_floor(180.0))),
        ("ember_drones", q3(180.0, 0.0, 20.0)),
        ("tail_walker", t.p(Vec3::new(30.0, 0.0, 0.0))),
        ("tail_dogs", t.p(Vec3::new(20.0, 0.0, 7.0))),
        ("aft_turret", a.p(Vec3::new(42.0, -12.0, AFT_S.top))),
        ("fore_turret", f.p(Vec3::new(42.0, 11.5, hulls::FORE_S.top))),
        ("hold_pair", f.p(Vec3::new(30.0, 0.0, 0.0))),
        ("bow_pair", bow::frame(bow::stage_pose(0)).p(Vec3::new(36.0, -6.0, bow::CREW_DECK))),
        ("camp_walker", g(CAMP + Vec2::new(30.0, -22.0))),
        ("camp_turret", g(CAMP + Vec2::new(-14.0, 19.0)) + Vec3::Z * 5.8),
        // the two HOUND pairs walk the claim line's patrol path (STORY_LAYOUT 8.2), one each side of the scar
        ("north_patrol", g(patrol_half(true)[0])),
        ("south_patrol", g(patrol_half(false)[0])),
    ]
}

/// The claim line's patrol path (`story.ron` `patrol`, 4 m inside the lamps), the north half or the south half: the
/// line from the gorge round the first touch splits at its far end (the cap round the Tail).
pub fn patrol_half(north: bool) -> Vec<Vec2> {
    let p = crate::story::line(&crate::story::Story::get().patrol);
    // the cap's middle: the point furthest up the scar (least s)
    let k = (0..p.len()).min_by(|&a, &b| st(p[a]).0.total_cmp(&st(p[b]).0)).unwrap_or(0);
    if north { p[k..].to_vec() } else { p[..=k].iter().rev().copied().collect() }
}

/// The machines' patrols (the HOUND pairs on the claim line): group id, the path it walks there and back.
pub fn machine_patrols() -> Vec<(&'static str, Vec<Vec3>)> {
    let g = |p: Vec2| p.extend(ground(p.x, p.y));
    vec![
        ("north_patrol", patrol_half(true).into_iter().map(g).collect()),
        ("south_patrol", patrol_half(false).into_iter().map(g).collect()),
    ]
}

/// The AI players' starts (design frame).
pub fn ai_starts() -> Vec<Vec3> {
    HullfallData::get().ai_starts.iter().map(|&(x, y)| Vec3::new(x, y, ground(x, y))).collect()
}
