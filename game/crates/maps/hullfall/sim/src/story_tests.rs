//! The story layout's own tests (design/maps/colony_wreck/STORY_LAYOUT.md 3, 4, 7 and 12): the places and how far
//! apart they stand, what the nests see, where the fall threw its wreckage, the trees off the ropeways, and the level
//! with its dressing (the kit layer of `game/assets/maps/hullfall/dressing/`). Their numbers are in `story.ron`.

use super::geom::bevy;
use super::layout::{scar_w, st};
use super::places::TreeKind;
use super::story::{Big, Story, inside, line, v};
use super::terrain::ground;
use super::*;
use glam::{Vec2, Vec3};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;
use vetf_sim::build_mode::layer::{self, AppliedLayer};

fn assets_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../assets")
}

/// The level with its dressing applied, as the game loads it, and what the layer placed.
pub(crate) fn dressed_layer() -> &'static (Level, AppliedLayer) {
    static L: OnceLock<(Level, AppliedLayer)> = OnceLock::new();
    L.get_or_init(|| {
        let root = assets_root();
        let mut level = build().expect("HULLFALL builds");
        let doc = layer::load_base(&root, MAP_ID).expect("the dressing loads").expect("HULLFALL has a dressing");
        let data = vetf_sim::build_mode::BuilderData::embedded();
        let applied = layer::apply_to_level(&mut level, &doc, &data, &root).expect("the dressing applies");
        (level, applied)
    })
}

/// How far `p` is from a big place's edge.
fn to_big(p: Vec2, b: &Big) -> f32 {
    (p.distance(v(b.at)) - b.radius_m).max(0.0)
}

/// How far `p` is from the nearest place (a big one's edge, a small one's middle).
fn to_any_place(s: &Story, p: Vec2) -> f32 {
    let big = s.big.iter().map(|b| to_big(p, b)).fold(f32::INFINITY, f32::min);
    s.small.iter().map(|q| p.distance(v(q.at))).fold(big, f32::min)
}

/// Points along a line every metre or so.
fn samples(pts: &[Vec2]) -> Vec<Vec2> {
    let mut out = Vec::new();
    for w in pts.windows(2) {
        let n = w[0].distance(w[1]).ceil().max(1.0) as usize;
        out.extend((0..n).map(|k| w[0].lerp(w[1], k as f32 / n as f32)));
    }
    out.extend(pts.last());
    out
}

/// The distance from `p` to the segment `a`-`b`.
fn to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}

/// STORY_LAYOUT 3 (test 1): every sample of every road (in use or old) and every route is within `route_place_m` of
/// a place.
#[test]
fn every_road_and_route_passes_a_place() {
    let s = Story::get();
    let mut bad = Vec::new();
    let lines = s
        .roads
        .iter()
        .map(|r| (r.name.clone(), line(&r.line)))
        .chain(s.routes.iter().enumerate().map(|(i, r)| (format!("route {i}"), line(r))));
    for (name, pts) in lines {
        for p in samples(&pts) {
            let near = to_any_place(s, p);
            if near > s.route_place_m {
                bad.push(format!("{name} at ({:.0}, {:.0}): {near:.0} m from any place", p.x, p.y));
                break;
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// STORY_LAYOUT 7: the 21 small places stand `small_apart_m` apart (but the pairs put together on purpose), none in
/// a deliberate long lane, no kind more than `max_per_kind` times (stranded vehicles `max_stranded`), and each on
/// ground it can stand on (not in the scar's floor or the river).
#[test]
fn the_small_places_keep_the_spacing_table() {
    let s = Story::get();
    assert_eq!(s.small.len(), 21);
    let mut bad = Vec::new();
    for (i, a) in s.small.iter().enumerate() {
        for b in &s.small[i + 1..] {
            let pair = s.close_pairs.iter().any(|(p, q)| (*p == a.id && *q == b.id) || (*p == b.id && *q == a.id));
            let gap = v(a.at).distance(v(b.at));
            if gap < s.small_apart_m && !pair {
                bad.push(format!("{} is {gap:.0} m from {}", a.name, b.name));
            }
        }
        for (p, q) in &s.lanes {
            let off = to_segment(v(a.at), v(*p), v(*q));
            if off < s.lane_clear_m {
                bad.push(format!("{} stands {off:.0} m off the lane {p:?} to {q:?}", a.name));
            }
        }
    }
    let mut kinds = std::collections::BTreeMap::new();
    for p in &s.small {
        *kinds.entry(p.kind.as_str()).or_insert(0usize) += 1;
    }
    for (k, n) in kinds {
        let most = if k == "stranded_vehicle" { s.max_stranded } else { s.max_per_kind };
        if n > most {
            bad.push(format!("{n} places of the kind \"{k}\" (at most {most})"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Whether `p` is in a nest's cone and reach.
fn in_cone(n: &super::story::Nest, p: Vec2) -> bool {
    let d = p - v(n.at);
    let facing = Vec2::from_angle(n.facing_deg.to_radians());
    d.length() <= n.range_m && d.normalize_or_zero().dot(facing) >= n.half_deg.to_radians().cos()
}

/// A nest's eye (design): 1.6 m over its floor.
fn eye(n: &super::story::Nest) -> Vec3 {
    let at = v(n.at);
    let floor = if n.over_ground { ground(at.x, at.y) + n.floor_z } else { n.floor_z };
    at.extend(floor + 1.6)
}

/// STORY_LAYOUT 4 (rule 2): no nest's cone holds more than `nest_max_places` big places (but the one it stands in),
/// nor more than `nest_max_inside` inside the claim line; and none sees E1 or E5.
#[test]
fn the_nests_see_a_slice_and_never_the_side_extracts() {
    let s = Story::get();
    let l = &dressed_layer().0;
    assert_eq!(s.nests.len(), 5);
    let mut bad = Vec::new();
    for n in &s.nests {
        let held: Vec<&Big> =
            s.big.iter().filter(|b| v(n.at).distance(v(b.at)) > b.radius_m && in_cone(n, v(b.at))).collect();
        let inside = held.iter().filter(|b| b.inside_claim).count();
        if held.len() > s.nest_max_places || inside > s.nest_max_inside {
            let names: Vec<&str> = held.iter().map(|b| b.name.as_str()).collect();
            bad.push(format!(
                "{} {} holds {} big places ({inside} inside the claim): {names:?}",
                n.id,
                n.name,
                held.len()
            ));
        }
        for id in ["E1", "E5"] {
            let x = raid::extract_at(id).expect("the extract");
            if in_cone(n, x.truncate()) && l.world.line_of_sight(bevy(eye(n)), bevy(x + Vec3::Z * 1.2)) {
                bad.push(format!("{} {} sees {id}", n.id, n.name));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// STORY_LAYOUT 3 (rule 14): everything the fall threw lies inside the throw (within `throw_m` of the scar on its
/// south-east side, where the holds rolled, or in the scar's own strip along its bearing), or has a trace back to the
/// scar: marks between it and the scar, each nearer the scar than the last, none more than 60 m from the next; or
/// the fire it lit, burnt ground all the way from it to the scar's edge.
#[test]
fn thrown_wreckage_lies_in_the_throw_or_has_a_trace() {
    let s = Story::get();
    let mut bad = Vec::new();
    let off_scar = |p: Vec2| {
        let (sa, t) = st(p);
        // how far out of the scar's strip, signed by its side (+ south-east)
        (sa, t.signum() * (t.abs() - scar_w(sa.clamp(0.0, 650.0))).max(0.0))
    };
    for w in &s.wreckage {
        let p = v(w.at);
        let (sa, out) = off_scar(p);
        let along = (-40.0..=700.0).contains(&sa);
        if along && (0.0..=s.throw_m).contains(&out) {
            continue;
        }
        let marks: &[(f32, f32)] = match w.trace.as_str() {
            "gouges" => &s.fin_gouges,
            "topped" => &s.pod_trace,
            "burn" => {
                // straight to the scar's edge (across the scar's frame), every metre of it in the Burn
                let (sa, t) = st(p);
                let edge = super::layout::q(sa, t.signum() * scar_w(sa.clamp(0.0, 650.0)));
                let n = p.distance(edge).ceil() as usize;
                if let Some(k) = (0..=n).find(|k| !inside(p.lerp(edge, *k as f32 / n as f32), &s.burn)) {
                    bad.push(format!("{}: its burn stops {k} m short of the scar", w.id));
                }
                continue;
            }
            "" => {
                bad.push(format!("{} at {p} is outside the throw ({out:.0} m off the scar) with no trace", w.id));
                continue;
            }
            other => panic!("{}: an unknown trace {other}", w.id),
        };
        let mut prev = (p, out.abs());
        for m in marks.iter().map(|m| v(*m)) {
            let o = off_scar(m).1.abs();
            if o >= prev.1 || m.distance(prev.0) > 60.0 {
                bad.push(format!("{}: the mark {m} does not lead back to the scar ({o:.0} m off it)", w.id));
            }
            prev = (m, o);
        }
        if prev.1 > s.throw_m {
            bad.push(format!("{}: its trace ends {:.0} m off the scar", w.id, prev.1));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// STORY_LAYOUT 4: no tree (they collide) stands within `ropeway_clear_m` of a ropeway's line.
#[test]
fn no_tree_stands_by_a_ropeway() {
    let s = Story::get();
    let lines = raid::zipline_ends();
    assert_eq!(lines.len(), 4);
    let mut bad = Vec::new();
    for t in trees() {
        for (name, a, b) in &lines {
            let d = to_segment(t.at.truncate(), a.truncate(), b.truncate());
            if d < s.ropeway_clear_m {
                bad.push(format!("a tree at ({:.0}, {:.0}) is {d:.1} m from {name}", t.at.x, t.at.y));
            }
        }
    }
    assert!(bad.is_empty(), "{} trees:\n{}", bad.len(), bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}

/// The trees' crowns (the level has only their trunks), by 8 m cell: where, from what height to what, how wide.
fn crowns() -> &'static HashMap<(i32, i32), Vec<(Vec2, f32, f32, f32)>> {
    static C: OnceLock<HashMap<(i32, i32), Vec<(Vec2, f32, f32, f32)>>> = OnceLock::new();
    C.get_or_init(|| {
        let mut out: HashMap<(i32, i32), Vec<(Vec2, f32, f32, f32)>> = HashMap::new();
        for t in trees() {
            let (lo, hi, r) = match t.kind {
                TreeKind::Old => (3.0, 10.0, 2.4),
                TreeKind::Row => (3.9, 9.6, 1.4),
                TreeKind::Snag => continue,
            };
            // (a snapped tree has no crown left standing)
            if t.snap_m > 0.0 {
                continue;
            }
            let p = t.at.truncate();
            out.entry(((p.x / 8.0).floor() as i32, (p.y / 8.0).floor() as i32)).or_default().push((
                p,
                t.at.z + lo,
                t.at.z + hi,
                r,
            ));
        }
        out
    })
}

/// Whether a crown stands across the sight line from `a` to `b` (design), but the last few metres at each end, or a
/// thicket (4 m of young conifers) does, but at the eye's end.
fn crown_between(a: Vec3, b: Vec3) -> bool {
    let c = crowns();
    let th = &Story::get().thickets;
    let len = a.truncate().distance(b.truncate());
    let steps = (len / 1.5).ceil() as usize;
    (1..steps).any(|k| {
        let p = a.lerp(b, k as f32 / steps as f32);
        let along = k as f32 / steps as f32 * len;
        if along < 4.0 {
            return false;
        }
        if p.z < ground(p.x, p.y) + 4.0 && th.iter().any(|t| inside(p.truncate(), &t.outline)) {
            return true;
        }
        if len - along < 4.0 {
            return false;
        }
        let (ci, cj) = ((p.x / 8.0).floor() as i32, (p.y / 8.0).floor() as i32);
        (ci - 1..=ci + 1).any(|i| {
            (cj - 1..=cj + 1).any(|j| {
                c.get(&(i, j)).is_some_and(|v| {
                    v.iter().any(|(q, lo, hi, r)| p.z >= *lo && p.z <= *hi && p.truncate().distance(*q) < *r)
                })
            })
        })
    })
}

/// STORY_LAYOUT 12 (the view budget): from each nest's eye, sight lines to a `view_grid_m` grid of the walkable ground
/// within the clear weather's 520 m (to a body's chest, 1.2 m up): at most `view_budget` of the walkable ground is
/// seen. The trunks, the terrain and everything built stop a sight line; so do the crowns and the thickets.
#[test]
fn every_nest_keeps_to_its_view_budget() {
    let s = Story::get();
    let l = &dressed_layer().0;
    let g = s.view_grid_m;
    let mut ground_pts = Vec::new();
    let mut y = g * 0.5;
    while y < 800.0 {
        let mut x = g * 0.5;
        while x < 1000.0 {
            let z = ground(x, y);
            // walkable: no steeper than the controller climbs (46 degrees over a metre either way)
            let slope =
                Vec2::new(ground(x + 1.0, y) - ground(x - 1.0, y), ground(x, y + 1.0) - ground(x, y - 1.0)) * 0.5;
            if slope.length() < 46f32.to_radians().tan() {
                ground_pts.push(Vec3::new(x, y, z));
            }
            x += g;
        }
        y += g;
    }
    let mut bad = Vec::new();
    for n in &s.nests {
        let e = eye(n);
        let seen = ground_pts
            .iter()
            .filter(|p| e.truncate().distance(p.truncate()) <= 520.0)
            .filter(|p| {
                let to = **p + Vec3::Z * 1.2;
                !crown_between(e, to) && l.world.line_of_sight(bevy(e), bevy(to))
            })
            .count();
        let share = seen as f32 / ground_pts.len() as f32;
        eprintln!("{} {}: sees {:.2} % of the walkable ground", n.id, n.name, share * 100.0);
        if share > s.view_budget {
            bad.push(format!(
                "{} {} sees {:.1} % (at most {:.1} %)",
                n.id,
                n.name,
                share * 100.0,
                s.view_budget * 100.0
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The dressing itself: nothing the check refuses (no draft piece, no blocked route, no fake cover), no piece the
/// placing had a problem with, and every small place has its cluster (`pNN_...`) with a purpose and at least two
/// things in it.
#[test]
fn the_dressing_is_clean_and_every_small_place_is_built() {
    vetf_sim::maps::registry::register(&DEF);
    let report = vetf_sim::kit::check::check_map(&assets_root(), MAP_ID).expect("the check runs");
    let errors: Vec<String> =
        report.diagnostics.iter().map(|d| format!("{} {:?}: {}", d.code, d.item_id, d.message)).collect();
    assert!(report.ok && errors.is_empty(), "{}", errors.join("\n"));
    let (_, applied) = dressed_layer();
    assert!(applied.kit_problems.is_empty(), "{:?}", applied.kit_problems);
    for p in &Story::get().small {
        let r = applied
            .rules
            .iter()
            .find(|r| r.id.starts_with(&format!("{}_", p.id)))
            .unwrap_or_else(|| panic!("{} ({}) has no cluster", p.name, p.id));
        assert!(r.tool == "cluster" && r.purpose.is_some() && r.placed >= 2, "{}: {r:?}", p.name);
    }
}
