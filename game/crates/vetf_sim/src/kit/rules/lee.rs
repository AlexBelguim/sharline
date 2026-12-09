//! `lee_of`: a snow drift in the lee of other pieces (KR-056): a hut, a vehicle, a fence. The wind is the map's
//! (`env.wind_from_deg`, the compass bearing it comes from). Behind each piece the rule's `lee_of` names (a piece
//! id, a rule id for all that rule's pieces, or a kit id) lies one drift: as wide as the piece is across the wind
//! (`width_share`), `length_per_m` metres down the wind for each metre the piece is high (inside `min_length_m` ..
//! `max_length_m`), `height_share` of its height, and reaching `overlap_m` in under its lee face. Every size stays
//! inside the drift piece's own range.
//!
//! A drift's lee side is its +t (its left). One that is wider than long lies **across** the wind with +t downwind;
//! a longer one is a **tail**: its length runs down the wind. A fence (a Path piece) gets a drift per span.
//! Ids `<rule>#<piece id>` (a `#` in the piece's id written `.`; `.<n>` for a fence's span).

use super::geom::{self, P, Shape};
use super::{Ctx, Out, RuleReport, draw};
use crate::kit::rng::{sin_cos_deg, wrap_deg};

pub fn expand(cx: &Ctx, report: &mut RuleReport, out: &mut Out) {
    let rule = cx.rule;
    let (Some(rp), false) = (rule.piece.as_ref(), rule.lee_of.is_empty()) else {
        out.problems
            .push(("rule_invalid", "a lee_of needs `lee_of` (piece ids, rule ids or kit ids) and a `piece`".into()));
        return;
    };
    // the way the wind blows, counter-clockwise from east, and the way across it (to its left)
    let down_deg = 270.0 - cx.env.wind_from_deg as f64;
    let (s, c) = sin_cos_deg(down_deg);
    let (down, left): (P, P) = ([c, s], [-s, c]);
    let range =
        cx.catalog.get(&rp.kit).or_else(|| rp.fallback.as_deref().and_then(|f| cx.catalog.get(f))).map(|s| s.size);
    let fit = |v: f64, k: usize| match range {
        Some(r) => v.clamp([r.min.0, r.min.1, r.min.2][k], [r.max.0, r.max.1, r.max.2][k]),
        None => v,
    };
    let (per_m, width_share, height_share) = (cx.num("length_per_m"), cx.num("width_share"), cx.num("height_share"));
    let (lo, hi) = (cx.num("min_length_m"), cx.num("max_length_m").max(cx.num("min_length_m")));
    let (overlap, min_height) = (cx.num("overlap_m"), cx.num("min_height_m"));
    let jitter = rule.yaw_jitter_deg.unwrap_or(0.0);
    let mut matched = false;
    for (n, o) in cx.standing.iter().enumerate() {
        let named = rule.lee_of.iter().any(|w| {
            *w == o.id || *w == o.kit || o.id.strip_prefix(w.as_str()).is_some_and(|rest| rest.starts_with('#'))
        });
        if !named || o.kit == rp.kit {
            continue;
        }
        matched = true;
        // the outlines a drift gathers behind: a box's footprint, or each span of a fence
        let outlines: Vec<Vec<P>> = match &o.shape {
            Shape::Fill(pts) => vec![pts.clone()],
            Shape::Line(pts, half) => pts
                .windows(2)
                .filter(|w| geom::dist(w[0], w[1]) > 1e-6)
                .map(|w| {
                    let d = geom::scale(geom::sub(w[1], w[0]), 1.0 / geom::dist(w[0], w[1]));
                    let side = [-d[1] * half, d[0] * half];
                    vec![geom::sub(w[0], side), geom::sub(w[1], side), geom::add(w[1], side), geom::add(w[0], side)]
                })
                .collect(),
            Shape::Disc(..) => Vec::new(),
        };
        let spans = outlines.len();
        for (k, outline) in outlines.iter().enumerate() {
            report.candidates += 1;
            if o.height < min_height {
                report.reject("low");
                continue;
            }
            report.wanted += 1;
            let along = |q: &P| geom::dot(*q, down);
            let across = |q: &P| geom::dot(*q, left);
            let far = outline.iter().map(along).fold(f64::NEG_INFINITY, f64::max);
            let (a0, a1) = outline
                .iter()
                .map(across)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
            let wide = (a1 - a0) * width_share;
            let long = (o.height * per_m).clamp(lo, hi);
            let high = fit(o.height * height_share, 2);
            let key = (n as i64, k as i64);
            let turn = if jitter > 0.0 { cx.rng.signed(key.0, key.1, draw::YAW_JITTER) * jitter } else { 0.0 };
            // across the wind (its width down the wind, +t downwind), or a tail (its length down the wind)
            let (size, yaw_deg, depth) = if wide >= long {
                let size = [fit(wide, 0), fit(long, 1), high];
                (size, wrap_deg(down_deg - 90.0 + turn), size[1])
            } else {
                let size = [fit(long, 0), fit(wide, 1), high];
                (size, wrap_deg(down_deg + turn), size[0])
            };
            let mid = geom::add(geom::scale(down, far - overlap + depth / 2.0), geom::scale(left, (a0 + a1) / 2.0));
            let suffix = if spans > 1 { format!("{}.{k}", o.id.replace('#', ".")) } else { o.id.replace('#', ".") };
            match cx.admit(mid, size, yaw_deg, true) {
                Ok(tilt) => out.pieces.push(cx.piece(&suffix, rp, mid, 0.0, Some(size), yaw_deg, tilt, None)),
                Err(why) => report.reject(why.name()),
            }
        }
    }
    if !matched {
        out.problems.push(("rule_no_target", format!("no piece before this rule is one of {:?}", rule.lee_of)));
    }
}
