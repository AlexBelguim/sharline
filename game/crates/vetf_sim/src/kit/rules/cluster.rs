//! `cluster`: a small place with a story (DIRECTION_LOG 66-69): a camp, a stranded truck with its load half
//! taken, a work site. Its pieces stand round one anchor and it says what it is for (`purpose`), which the checks
//! read. Three kinds of member:
//!
//! - `centre`: the piece on the anchor (`<rule>#centre`);
//! - `parts`: named pieces where the author put them, `at` metres from the anchor in the cluster's own frame
//!   (turn the cluster with `yaw_deg` and the whole place turns). Ids `<rule>#<part id>`. They are authored, so
//!   `avoid` does not move or drop them;
//! - `ring`: loose things round it, so many of each, so far out, between such angles. Each tries a few spots
//!   until it fits (clear of the `avoid`s and of the cluster's own members by `gap_m`). Ids `<rule>#r<entry>_<n>`.

use super::geom::{self, Shape};
use super::{Ctx, Facing, Out, RuleReport, Yaw, draw};
use crate::kit::rng::{sin_cos_deg, wrap_deg};

/// The draws of a ring member's spot (each try has its own two).
const SPOT: u32 = 16;

pub fn expand(cx: &Ctx, report: &mut RuleReport, out: &mut Out) {
    let rule = cx.rule;
    let Some(at) = rule.at else {
        out.problems.push(("rule_invalid", "a cluster needs `at`".into()));
        return;
    };
    if rule.centre.is_none() && rule.parts.is_empty() && rule.ring.is_empty() {
        out.problems.push(("rule_invalid", "a cluster needs a `centre`, `parts` or a `ring`".into()));
        return;
    }
    let turn = rule.yaw_deg.unwrap_or(0.0);
    let gap = cx.num("gap_m");
    // how far it reaches: given, or its farthest member
    let far_part = rule.parts.iter().filter_map(|p| p.at).map(geom::len).fold(0.0, f64::max);
    let far_ring = rule.ring.iter().filter_map(|p| p.radius_m).map(|r| r.1).fold(0.0, f64::max);
    let reach = rule.radius_m.unwrap_or(far_part.max(far_ring).max(1.0));
    report.anchor = Some(at);
    report.closed = true;
    report.outline = (0..24)
        .map(|i| {
            let (s, c) = sin_cos_deg(i as f64 * 15.0);
            [at[0] + c * reach, at[1] + s * reach]
        })
        .collect();
    if far_part.max(far_ring) > reach + 1e-9 {
        out.problems.push((
            "rule_invalid",
            format!(
                "a part or a ring stands {:.1} m out, beyond the cluster's radius_m {reach}",
                far_part.max(far_ring)
            ),
        ));
        return;
    }
    // the members so far, to keep the ring off them
    let mut own: Vec<Shape> = Vec::new();
    let default_yaw = Yaw::Random;

    if let Some(rp) = &rule.centre {
        report.candidates += 1;
        report.wanted += 1;
        let key = (-1, 0);
        let (size, sized) = cx.size(rp, key);
        let yaw_deg = wrap_deg(turn + rp.yaw_deg.unwrap_or(0.0));
        match cx.admit(at, size, yaw_deg, false) {
            Ok(tilt) => {
                own.push(Shape::Fill(geom::footprint(at, [size[0] / 2.0, size[1] / 2.0], yaw_deg).to_vec()));
                out.pieces.push(cx.piece("centre", rp, at, 0.0, sized.then_some(size), yaw_deg, tilt, None));
            }
            Err(why) => report.reject(why.name()),
        }
    }
    for (n, rp) in rule.parts.iter().enumerate() {
        report.candidates += 1;
        report.wanted += 1;
        let key = (-2, n as i64);
        let (size, sized) = cx.size(rp, key);
        let pos = geom::add(at, geom::turn(rp.at.unwrap_or([0.0, 0.0]), turn));
        let yaw_deg = match &rp.face {
            Some(f) => cx.yaw(&Yaw::Face(f.clone()), key, pos, None, Some(at)),
            None => wrap_deg(turn + rp.yaw_deg.unwrap_or(0.0)),
        };
        match cx.admit(pos, size, yaw_deg, false) {
            Ok(tilt) => {
                own.push(Shape::Fill(geom::footprint(pos, [size[0] / 2.0, size[1] / 2.0], yaw_deg).to_vec()));
                let name = rp.id.as_deref().unwrap_or("part");
                out.pieces.push(cx.piece(name, rp, pos, 0.0, sized.then_some(size), yaw_deg, tilt, None));
            }
            Err(why) => report.reject(why.name()),
        }
    }
    for (entry, rp) in rule.ring.iter().enumerate() {
        let (lo, hi) = rp.count.unwrap_or((1, 1));
        let count = cx.rng.int(entry as i64, -1, draw::COUNT, lo, hi);
        let (r0, r1) = rp.radius_m.unwrap_or((reach * 0.4, reach));
        let (a0, a1) = rp.arc_deg.unwrap_or((0.0, 360.0));
        for n in 0..count {
            report.candidates += 1;
            report.wanted += 1;
            let key = (entry as i64, n as i64);
            let (size, sized) = cx.size(rp, key);
            let mut why = "crowded";
            let mut placed = false;
            for attempt in 0..cx.tools.cluster_tries {
                let angle = turn + cx.rng.range(key.0, key.1, SPOT + attempt * 2, a0, a1);
                let radius = cx.rng.range(key.0, key.1, SPOT + attempt * 2 + 1, r0, r1);
                let (s, c) = sin_cos_deg(angle);
                let pos = [at[0] + c * radius, at[1] + s * radius];
                let yaw = match &rp.face {
                    Some(f) => Yaw::Face(f.clone()),
                    None => rule.yaw.clone().unwrap_or(default_yaw.clone()),
                };
                let yaw_deg = match (&yaw, rp.yaw_deg) {
                    (Yaw::Face(Facing::Along), _) => wrap_deg(turn),
                    (_, Some(own)) if rp.face.is_none() => wrap_deg(turn + own),
                    _ => cx.yaw(&yaw, key, pos, None, Some(at)),
                };
                let foot = geom::footprint(pos, [size[0] / 2.0, size[1] / 2.0], yaw_deg);
                if own.iter().any(|o| o.clearance(&foot) < gap) {
                    why = "crowded";
                    continue;
                }
                match cx.admit(pos, size, yaw_deg, true) {
                    Ok(tilt) => {
                        own.push(Shape::Fill(foot.to_vec()));
                        let suffix = format!("r{entry}_{n}");
                        out.pieces.push(cx.piece(&suffix, rp, pos, 0.0, sized.then_some(size), yaw_deg, tilt, None));
                        placed = true;
                        break;
                    }
                    Err(refuse) => why = refuse.name(),
                }
            }
            if !placed {
                report.reject(why);
            }
        }
    }
}
