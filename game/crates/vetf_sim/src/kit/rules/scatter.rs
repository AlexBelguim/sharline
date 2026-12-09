//! `scatter`: natural detail over a named area (MAP_KIT.md 4.1; DIRECTION_LOG 66: rocks, drifts, trees and scrub,
//! never a map's man-made things or its cover plan).
//!
//! Candidates come from a grid fixed to the map, one per cell, placed and chosen by the hash of the cell: changing
//! the area, a clearance or the fill adds or removes candidates and never moves the others. The cell is
//! `spacing_m / (1 - jitter)` wide and a candidate stays in its cell's middle `jitter` share, so no two are closer
//! than `spacing_m`. `pattern: Rows` takes them from planted rows instead (KIT_REQUESTS KR-011). Ids are
//! `<rule>#<cell x>_<cell y>` (`<rule>#<row>_<place in the row>`).

use super::geom::{self, P};
use super::{Ctx, Falloff, FalloffFrom, Out, Pattern, RulePiece, RuleReport, Yaw, draw};
use crate::kit::catalog::Collision;
use crate::kit::piece::KitPiece;
use crate::kit::rng::sin_cos_deg;

struct Candidate {
    key: (i64, i64),
    pos: P,
}

/// The candidates inside the outline's bounds, in a fixed order (rows of cells from the south, each from the west).
fn candidates(cx: &Ctx, outline: &[P]) -> (Vec<Candidate>, Option<P>, usize) {
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in outline {
        (x0, y0, x1, y1) = (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1]));
    }
    let mut out = Vec::new();
    let mut gone = 0;
    match cx.rule.pattern.unwrap_or(Pattern::Jitter) {
        Pattern::Jitter => {
            let jitter = cx.num("jitter");
            let cell = cx.num("spacing_m") / (1.0 - jitter);
            let range = |lo: f64, hi: f64| (lo / cell).floor() as i64..=(hi / cell).floor() as i64;
            for j in range(y0, y1) {
                for i in range(x0, x1) {
                    let dx = cx.rng.signed(i, j, draw::JITTER_X) * jitter * cell / 2.0;
                    let dy = cx.rng.signed(i, j, draw::JITTER_Y) * jitter * cell / 2.0;
                    out.push(Candidate {
                        key: (i, j),
                        pos: [(i as f64 + 0.5) * cell + dx, (j as f64 + 0.5) * cell + dy],
                    });
                }
            }
            (out, None, gone)
        }
        Pattern::Rows { row_m, along_m, bearing_deg, missing, jitter_m, stagger } => {
            // a compass bearing: the rows run along `u`; `v` is across them
            let (s, c) = sin_cos_deg(bearing_deg);
            let (u, v) = ([s, c], [c, -s]);
            let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
            let span = |axis: P, step: f64| {
                let on: Vec<f64> = corners.iter().map(|q| geom::dot(*q, axis) / step).collect();
                let lo = on.iter().copied().fold(f64::INFINITY, f64::min).floor() as i64 - 1;
                let hi = on.iter().copied().fold(f64::NEG_INFINITY, f64::max).ceil() as i64 + 1;
                lo..=hi
            };
            for row in span(v, row_m) {
                for k in span(u, along_m) {
                    let half = if stagger && row.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
                    if missing > 0.0 && cx.rng.unit(row, k, draw::MISSING) < missing {
                        // counted as a candidate only where it would have stood inside the area
                        let bare =
                            geom::add(geom::scale(v, row as f64 * row_m), geom::scale(u, (k as f64 + half) * along_m));
                        if geom::in_polygon(bare, outline) {
                            gone += 1;
                        }
                        continue;
                    }
                    let slip = if jitter_m > 0.0 { cx.rng.signed(row, k, draw::JITTER_X) * jitter_m } else { 0.0 };
                    let side = if jitter_m > 0.0 { cx.rng.signed(row, k, draw::JITTER_Y) * jitter_m } else { 0.0 };
                    let along = (k as f64 + half) * along_m + slip;
                    let pos = geom::add(geom::scale(v, row as f64 * row_m + side), geom::scale(u, along));
                    out.push(Candidate { key: (row, k), pos });
                }
            }
            (out, Some(u), gone)
        }
    }
}

/// The share of the rule's `fill` kept at `pos`.
fn falloff(cx: &Ctx, f: &Falloff, pos: P, outline: &[P]) -> f64 {
    let lerp = |t: f64| f.to + (1.0 - f.to) * t.clamp(0.0, 1.0);
    match &f.from {
        // thin at the edge, full `over_m` inside it
        FalloffFrom::Edge => lerp(geom::dist_point_line(pos, outline, true) / f.over_m),
        // full at the point or the path, thin `over_m` away
        FalloffFrom::Point(q) => lerp(1.0 - geom::dist(pos, q.0) / f.over_m),
        FalloffFrom::Path(id) => match cx.doc.paths.iter().find(|p| &p.id == id) {
            Some(p) => {
                let flat: Vec<P> = p.points.iter().map(|q| [q[0], q[1]]).collect();
                lerp(1.0 - geom::dist_point_line(pos, &flat, false) / f.over_m)
            }
            None => 1.0,
        },
    }
}

/// Whether a piece of this entry would be cover: it collides as a box or solids and is big enough.
fn is_cover(cx: &Ctx, rp: &RulePiece) -> bool {
    let schema = cx.catalog.get(&rp.kit).or_else(|| rp.fallback.as_deref().and_then(|f| cx.catalog.get(f)));
    let solid = rp.collides && schema.is_none_or(|s| matches!(s.collision, Collision::Box | Collision::Solids));
    let size = rp.size.map_or_else(|| super::default_size(cx.catalog, &rp.kit, rp.fallback.as_deref()), |s| s.at(0.0));
    let c = &cx.tools.cover;
    solid && size[2] >= c.min_height_m && size[0].max(size[1]) >= c.min_width_m
}

pub fn expand(cx: &Ctx, report: &mut RuleReport, out: &mut Out) {
    let rule = cx.rule;
    let Some(area) = rule.area.as_ref().and_then(|id| cx.doc.areas.iter().find(|a| &a.id == id)) else {
        out.problems.push(("rule_no_target", format!("no area {:?} in the document", rule.area)));
        return;
    };
    let choices = rule.choices();
    if choices.is_empty() {
        out.problems.push(("rule_invalid", "a scatter needs `pieces`".into()));
        return;
    }
    report.outline = area.outline.clone();
    report.closed = true;
    let fill = cx.num("fill");
    let default_yaw = Yaw::Random;
    let yaw = rule.yaw.as_ref().unwrap_or(&default_yaw);
    let (all, rows_along, gone) = candidates(cx, &area.outline);
    for _ in 0..gone {
        report.candidates += 1;
        report.reject("missing");
    }
    let place = |c: &Candidate, choices: &[&RulePiece]| -> Result<KitPiece, super::Refuse> {
        let (rp, size, own) = cx.choose(choices, c.key);
        let yaw_deg = cx.yaw(yaw, c.key, c.pos, rows_along, None);
        let tilt = cx.admit(c.pos, size, yaw_deg, true)?;
        let suffix = format!("{}_{}", c.key.0, c.key.1);
        Ok(cx.piece(&suffix, rp, c.pos, 0.0, own.then_some(size), yaw_deg, tilt, None))
    };
    // the spots `fill` and `mask` left empty: where the cover pass may still put something
    let mut spare: Vec<&Candidate> = Vec::new();
    let mut placed: Vec<(P, bool)> = Vec::new();
    for c in &all {
        if !geom::in_polygon(c.pos, &area.outline) {
            continue;
        }
        report.candidates += 1;
        let share = fill * rule.falloff.as_ref().map_or(1.0, |f| falloff(cx, f, c.pos, &area.outline));
        if cx.rng.unit(c.key.0, c.key.1, draw::KEEP) >= share {
            report.reject("fill");
            spare.push(c);
            continue;
        }
        if let Some(m) = rule.mask
            && cx.rng.noise(c.pos[0], c.pos[1], m.scale_m) < m.cut
        {
            report.reject("mask");
            spare.push(c);
            continue;
        }
        report.wanted += 1;
        match place(c, &choices) {
            Ok(p) => {
                let cover = choices.iter().find(|rp| rp.kit == p.kit).is_some_and(|rp| is_cover(cx, rp));
                placed.push((c.pos, cover));
                out.pieces.push(p);
            }
            Err(why) => report.reject(why.name()),
        }
    }
    let Some(within) = rule.cover_within_m else { return };
    // cover: every open spot of the area (a grid fixed to the map) has cover within `within`, from what is there
    // already or from a spare candidate filled now
    let cover_choices: Vec<&RulePiece> = choices.iter().copied().filter(|rp| is_cover(cx, rp)).collect();
    let mut covers: Vec<P> = placed.iter().filter(|(_, cover)| *cover).map(|(p, _)| *p).collect();
    let standing = &cx.standing_cover;
    let step = within * cx.tools.cover.sample_share;
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in &area.outline {
        (x0, y0, x1, y1) = (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1]));
    }
    // what is built on the level and tall enough is cover too: looked for on a grid over the area and `within`
    // round it
    let b = &cx.tools.built;
    let high = cx.tools.cover.min_height_m.max(b.step_m);
    let mut standing_built: Vec<P> = Vec::new();
    let g = b.cover_probe_m;
    for j in ((y0 - within) / g).floor() as i64..=((y1 + within) / g).ceil() as i64 {
        for i in ((x0 - within) / g).floor() as i64..=((x1 + within) / g).ceil() as i64 {
            let p = [i as f64 * g, j as f64 * g];
            if (cx.built)(p[0], p[1]) >= high {
                standing_built.push(p);
            }
        }
    }
    let mut used = vec![false; spare.len()];
    for j in (y0 / step).ceil() as i64..=(y1 / step).floor() as i64 {
        for i in (x0 / step).ceil() as i64..=(x1 / step).floor() as i64 {
            let spot = [i as f64 * step, j as f64 * step];
            if !geom::in_polygon(spot, &area.outline) {
                continue;
            }
            let covered = covers.iter().any(|c| geom::dist(*c, spot) <= within)
                || standing.iter().any(|(c, r)| geom::dist(*c, spot) - r <= within)
                || standing_built.iter().any(|c| geom::dist(*c, spot) <= within);
            if covered {
                continue;
            }
            // the nearest spare candidates first (ties by their cell)
            let mut near: Vec<(f64, usize)> = spare
                .iter()
                .enumerate()
                .filter(|(k, c)| !used[*k] && geom::dist(c.pos, spot) <= within)
                .map(|(k, c)| (geom::dist(c.pos, spot), k))
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0).then(spare[a.1].key.cmp(&spare[b.1].key)));
            let mut done = false;
            if !cover_choices.is_empty() {
                for (_, k) in near {
                    if let Ok(p) = place(spare[k], &cover_choices) {
                        used[k] = true;
                        covers.push(spare[k].pos);
                        out.pieces.push(p);
                        report.cover_added += 1;
                        done = true;
                        break;
                    }
                }
            }
            if !done {
                report.cover_open += 1;
            }
        }
    }
    if report.cover_open > 0 {
        let why = if cover_choices.is_empty() {
            "none of its pieces is cover (colliding, tall and wide enough: tools.ron `cover`)"
        } else {
            "no candidate is left in reach of them, or `avoid` and `slope_deg` refuse those that are"
        };
        out.problems.push((
            "rule_starved",
            format!("cover_within_m {within}: {} open spots have no cover that near; {why}", report.cover_open),
        ));
    }
}
