//! What there is to find on HULLFALL's bigger ground: writes `game/assets/maps/hullfall_new/loot.ron` from what the
//! scripts drew (every drawer, locker, pod, trunk and tool chest is the room's own furniture, so each is a `fixture`: the
//! game draws no box of its own) and tests that nothing hangs in the air. Groups say how much of it a match fills.
//!
//! `HULLFALL_LOOT=1 cargo test -p vetf_map_hullfall write_the_lands_loot -- --ignored`

use super::geom::{Frame, bevy};
use super::land::{Busy, frame as ship_frame, ground, land};
use super::parts::{Find, Part, PartData, solids};
use super::power::{Section, mark, section_of};
use super::spots::placed;
use crate::movement::collision::CollisionWorld;
use glam::Vec3;

/// An area, how many of its boxes and loose finds a match fills, and what of it was drawn.
struct Area {
    id: String,
    boxes: (u32, u32),
    loose: (u32, u32),
    parts: Vec<(&'static PartData, Frame, Option<&'static Section>)>,
}

/// How many a small spot, a middle place and one of the four big ones fill.
const SMALL: ((u32, u32), (u32, u32)) = ((0, 1), (0, 1));
const MIDDLE: ((u32, u32), (u32, u32)) = ((4, 6), (2, 4));
const HUB: ((u32, u32), (u32, u32)) = ((14, 18), (8, 11));
const NOSE: ((u32, u32), (u32, u32)) = ((9, 12), (5, 8));
const TAIL: ((u32, u32), (u32, u32)) = ((8, 11), (4, 6));
const LISTENER: ((u32, u32), (u32, u32)) = ((3, 4), (2, 4));

fn areas() -> Vec<Area> {
    let ship = |id: &str, n: ((u32, u32), (u32, u32)), of: &[Part]| Area {
        id: id.into(),
        boxes: n.0,
        loose: n.1,
        parts: of.iter().map(|&p| (p.data(), ship_frame(p), section_of(p).map(|s| s.1))).collect(),
    };
    use Part::*;
    let mut out = vec![
        ship("hub", HUB, &[Hub, CryoB, CryoC, CryoD, CryoLow, Storage, SkinHub, SkinCryo]),
        ship("nose", NOSE, &[Cockpit, Crew, SkinNose, SkinCrew]),
        ship("tail", TAIL, &[Tail, SkinTail]),
    ];
    for (s, f) in placed() {
        let kind = land().places.iter().find(|p| p.name == s.name).map(|p| p.kind);
        let n = match kind {
            Some(Busy::Hot) => LISTENER,
            Some(Busy::Middle) => MIDDLE,
            _ => SMALL,
        };
        out.push(Area { id: s.id.clone(), boxes: n.0, loose: n.1, parts: vec![(&s.part, *f, None)] });
    }
    out
}

/// What the loot screen calls a box and its part, and how wide and high the part is (m).
fn called(kind: &str) -> (&'static str, &'static str, f32, f32) {
    match kind {
        "pod" => ("SLEEPER'S POD", "pod", 0.8, 0.8),
        "luggage" => ("TRUNK", "trunk", 0.9, 0.5),
        "case" => ("RIFLE CASE", "case", 1.0, 0.3),
        "toolbox" => ("TOOL CHEST", "chest", 0.8, 0.7),
        "drawers" => ("DRAWERS", "drawers", 0.7, 0.6),
        "cabinet" => ("CABINET", "door", 0.8, 0.9),
        "locker" => ("LOCKER", "door", 0.7, 1.0),
        "shelf_box" => ("BOX", "lid", 0.5, 0.25),
        "shelf_box_parts" => ("PARTS BOX", "lid", 0.5, 0.25),
        "shelf_box_meds" => ("FIRST AID BOX", "lid", 0.5, 0.25),
        "seed_vault" => ("ARK CACHE", "shell", 0.9, 0.9),
        "pw_pod_sealed" => ("SEALED POD", "pod", 0.8, 0.8),
        "pw_safe" => ("ELECTRIC SAFE", "door", 0.9, 0.9),
        other => panic!("no name for a {other}"),
    }
}

/// How many inventory squares have room where a bigger thing was drawn lying: a table or a crate's lid.
fn fits(kind: &str) -> &'static str {
    match kind {
        "open_gun" => ", fits: Some((6, 3))",
        "open_gear" => ", fits: Some((3, 3))",
        "open_part" => ", fits: Some((3, 2))",
        _ => "",
    }
}

fn out_of(f: &Find) -> Vec3 {
    let a = f.yaw_deg.to_radians();
    Vec3::new(a.cos(), a.sin(), 0.0)
}

/// All that is solid, for finding the floor under things.
fn world() -> CollisionWorld {
    let mut ps = Vec::new();
    for a in areas() {
        for (d, f, _) in a.parts {
            solids(d, f, &mut ps);
        }
    }
    let mut w = CollisionWorld::default();
    ps.iter().for_each(|p| w.push(p.brush()));
    w.build_index();
    w
}

/// The floor under `p`: something solid, or the ground.
fn floor(w: &CollisionWorld, p: Vec3) -> f32 {
    let g = ground(p.truncate());
    // from just above it, or a little higher where it was drawn sunk into what it lies on
    let mut inside = false;
    [0.05, 0.15, 0.3, 0.5]
        .iter()
        .find_map(|&up| {
            let from = bevy(p + Vec3::Z * up);
            let t = w.trace_box(from, from - Vec3::Y * 4.0, Vec3::ZERO);
            inside |= t.start_solid;
            (t.hit() && !t.start_solid).then(|| t.end.y.max(g))
        })
        // on a shelf: the unit is one solid block, so it lies where it was drawn
        .unwrap_or(if inside { p.z - 0.02 } else { g })
}

/// Where a thing drawn lying at `p` really comes to lie: on what is under it.
fn settled(w: &CollisionWorld, p: Vec3) -> Vec3 {
    p.with_z(floor(w, p) + 0.02)
}

fn three(p: Vec3) -> String {
    format!("[{:.2}, {:.2}, {:.2}]", p.x, p.y, p.z)
}

#[test]
#[ignore = "HULLFALL_LOOT=1 cargo test -p vetf_map_hullfall write_the_lands_loot -- --ignored"]
fn write_the_lands_loot() {
    assert!(std::env::var("HULLFALL_LOOT").is_ok(), "HULLFALL_LOOT=1 writes game/assets/maps/hullfall_new/loot.ron");
    let w = world();
    let (mut s, mut groups) = (String::new(), String::new());
    s += "// HULLFALL's places to search on its bigger ground. Written by vetf_map_hullfall's land_loot from what the scripts\n";
    s += "// in assets/maps/hullfall drew: do not edit. Metres, x east, y north, z up. A box is the room's own furniture.\n";
    s += "(\n    schema: 1,\n    map_id: \"hullfall_new\",\n    loot_spots: [\n";
    for a in areas() {
        s += &format!("        // ---- {}\n", a.id);
        let (mut boxes, mut loose, mut open) = (0, 0, 0);
        let mut locked: Vec<(&Section, u32)> = Vec::new();
        for (d, f, section) in &a.parts {
            for l in d.loot.iter().filter(|l| !l.is_lever()) {
                let at = f.p(l.at);
                if l.lies() {
                    // small things by the loose group; one bigger thing in the open by its own, at most one an area
                    let big = l.kind != "loose";
                    let (n, group, table) = if big {
                        open += 1;
                        (format!("open_{open}"), "open", l.kind.as_str())
                    } else {
                        loose += 1;
                        (format!("loose_{loose}"), "loose", "ground")
                    };
                    s += &format!(
                        "        (id: \"hl_{0}_{n}\", place: \"hl_{0}\", position: {1}, loot_table: \"{table}\", count: (1, 1), spread_m: 0.1, group: \"hl_{0}_{group}\"{2}),\n",
                        a.id,
                        three(settled(&w, at)),
                        fits(table)
                    );
                    continue;
                }
                // behind an electric lock: its own number and its section's own group
                let (n, group, table) = if let Some(kind) = l.behind_lock() {
                    let s = section.unwrap_or_else(|| panic!("{}: a {} with no lever to open it", a.id, l.kind));
                    if !locked.iter().any(|(o, _)| o.id == s.id) {
                        locked.push((s, 0));
                    }
                    let c = locked.iter_mut().find(|(o, _)| o.id == s.id).unwrap();
                    c.1 += 1;
                    let table = if kind == "safe" { "pursers_safe" } else { kind };
                    (format!("{}{}", mark(s).trim_start_matches('_'), c.1), format!("_pw_{}", s.id), table)
                } else {
                    boxes += 1;
                    (boxes.to_string(), String::new(), l.kind.as_str())
                };
                let (name, part, wide, high) = called(&l.kind);
                let front = f.dir(out_of(l));
                let side = Vec3::new(-front.y, front.x, 0.0).normalize_or(Vec3::X);
                let ahead = at + front * 0.45;
                let mid = at - front * 0.12;
                let half = (side * wide * 0.5).abs() + (front * 0.14).abs().with_z(0.0) + Vec3::Z * high * 0.5;
                s += &format!(
                    "        (id: \"hl_{0}_{n}\", place: \"hl_{0}\", position: {1}, yaw_deg: {2:.0}, loot_table: \"{table}\", group: \"hl_{0}{group}\",\n            fixture: (name: \"{name}\", parts: [(name: \"{part}\", lo: {3}, hi: {4})])),\n",
                    a.id,
                    three(ahead.with_z(floor(&w, ahead))),
                    front.y.atan2(front.x).to_degrees().rem_euclid(360.0),
                    three(mid - half),
                    three(mid + half),
                );
            }
        }
        for (s, n) in locked {
            groups += &format!(
                "        (id: \"hl_{}_pw_{}\", min: {}, max: {}),\n",
                a.id,
                s.id,
                s.locked.0.min(n),
                s.locked.1.min(n)
            );
        }
        let one = (0, 1);
        for (id, n, (min, max)) in [("", boxes, a.boxes), ("_loose", loose, a.loose), ("_open", open, one)] {
            if n > 0 {
                groups += &format!("        (id: \"hl_{}{id}\", min: {}, max: {}),\n", a.id, min.min(n), max.min(n));
            }
        }
    }
    s += &format!("    ],\n    loot_groups: [\n{groups}    ],\n)\n");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../assets/maps/hullfall_new/loot.ron");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, s).unwrap();
}

/// Nothing to pick up hangs in the air, and nothing to search hangs in front of nothing.
#[test]
fn nothing_to_find_floats() {
    let w = world();
    let mut bad = Vec::new();
    for a in areas() {
        for (d, f, _) in &a.parts {
            for l in d.loot.iter().filter(|l| !l.is_lever()) {
                let at = f.p(l.at);
                let ok = if l.lies() {
                    // the writer lets it down onto what is under it: that must be what it was drawn on
                    {
                        // what spilled out of her tears comes to lie on the earth before them
                        let down = at.z - settled(&w, at).z;
                        let spilled = ["nose", "tail"].contains(&a.id.as_str())
                            && (at.z - down - ground(at.truncate())).abs() < 0.1;
                        down.abs() < 0.6 || (spilled && (0.0..2.2).contains(&down))
                    }
                } else {
                    // something solid close behind its front
                    let back = at - f.dir(out_of(l)) * 0.6;
                    let t = w.trace_box(bevy(at + f.dir(out_of(l)) * 0.2), bevy(back), Vec3::splat(0.05));
                    t.hit() || t.start_solid
                };
                if !ok {
                    bad.push(format!("{} {} at {} ({at}), {:.2} up", a.id, l.kind, l.at, at.z - floor(&w, at)));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} float:\n{}", bad.len(), bad.join("\n"));
}
