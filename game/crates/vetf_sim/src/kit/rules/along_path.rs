//! `along_path`: things that follow a named path (MAP_KIT.md 4.1). Three ways, alone or together:
//!
//! - `span`: one continuous Path piece along the path (a fence, a road, a flag line, a pole line), cut at the
//!   `gaps`. Its points are a post every `span_m` and every corner of the path: **a Path piece's points are its
//!   posts**, each dropped onto the ground by itself. Ids `<rule>#span_<n>`.
//! - `piece` / `pieces`: one every `every_m` (lamps, pylons, bollards), `offset_m` to the left of the direction of
//!   travel (`sides: Right` or `Both` for the other side; `stagger` shifts the right side half a step). Ids
//!   `<rule>#<n>`, with `_l` and `_r` when both sides are placed.
//! - `link`: a Path piece from each placed piece to the next (a wire between pylons). Ids `<rule>#link_<n>`.

use super::geom::{self, Line, P};
use super::{Ctx, Facing, Out, RuleReport, Sides, Yaw, draw};

/// The stretches of `from..to` that no gap covers.
fn runs(from: f64, to: f64, gaps: &[super::Gap]) -> Vec<(f64, f64)> {
    let mut cuts: Vec<(f64, f64)> = gaps.iter().map(|g| (g.at_m, g.at_m + g.width_m)).collect();
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut at = from;
    for (a, b) in cuts {
        if a > at {
            out.push((at, a.min(to)));
        }
        at = at.max(b);
        if at >= to {
            break;
        }
    }
    if at < to {
        out.push((at, to));
    }
    out.retain(|(a, b)| b - a > 1e-6);
    out
}

pub fn expand(cx: &Ctx, report: &mut RuleReport, out: &mut Out) {
    let rule = cx.rule;
    let Some(path) = rule.path.as_ref().and_then(|id| cx.doc.paths.iter().find(|p| &p.id == id)) else {
        out.problems.push(("rule_no_target", format!("no path {:?} in the document", rule.path)));
        return;
    };
    let choices = rule.choices();
    if choices.is_empty() && rule.span.is_none() {
        out.problems.push(("rule_invalid", "an along_path needs a `piece`, `pieces` or a `span`".into()));
        return;
    }
    let line = Line::new(&path.points);
    report.outline = line.flat();
    if line.is_empty() {
        return;
    }
    let (from, to) = (cx.num("start_m").max(0.0), line.len() - cx.num("end_m").max(0.0));
    let offset = cx.num("offset_m");
    let left = |dir: P| [-dir[1], dir[0]];
    let lift = |z: f64| if rule.on_ground { 0.0 } else { z };

    // the continuous piece
    if let Some(rp) = &rule.span {
        let step = cx.num("span_m");
        for (n, (a, b)) in runs(from, to, &rule.gaps).into_iter().enumerate() {
            report.candidates += 1;
            report.wanted += 1;
            // a post every step, and one on each corner of the path inside the run
            let count = ((b - a) / step).ceil().max(1.0) as usize;
            let mut at: Vec<f64> = (0..=count).map(|i| a + (b - a) * i as f64 / count as f64).collect();
            for corner in &line.cum[1..line.cum.len() - 1] {
                if *corner > a && *corner < b {
                    match at.iter().position(|s| (s - corner).abs() < step * 0.25) {
                        Some(i) if i != 0 && i != at.len() - 1 => at[i] = *corner,
                        Some(_) => {}
                        None => at.push(*corner),
                    }
                }
            }
            at.sort_by(f64::total_cmp);
            let mut p = cx.piece(&format!("span_{n}"), rp, [0.0, 0.0], 0.0, None, 0.0, None, None);
            p.points = at
                .iter()
                .map(|s| {
                    let (q, z, dir) = line.at(*s);
                    let q = geom::add(q, geom::scale(left(dir), offset));
                    [q[0], q[1], lift(z) + rp.lift_m.unwrap_or(0.0)].map(crate::kit::rng::round3)
                })
                .collect();
            p.position = [0.0; 3];
            if let Some(span) = rp.size {
                let size = span.at(0.0);
                p.width_m = Some(size[1]);
                p.dimensions_m = Some(size);
            }
            out.pieces.push(p);
        }
    }

    // a piece every so often
    if choices.is_empty() {
        return;
    }
    let every = cx.num("every_m");
    let jitter = cx.num("jitter_m");
    let sides: &[(f64, &str)] = match (rule.sides.unwrap_or_default(), offset != 0.0) {
        (_, false) => &[(0.0, "")],
        (Sides::Left, _) => &[(1.0, "")],
        (Sides::Right, _) => &[(-1.0, "")],
        (Sides::Both, _) => &[(1.0, "_l"), (-1.0, "_r")],
    };
    let default_yaw = Yaw::Face(Facing::Along);
    let yaw = rule.yaw.as_ref().unwrap_or(&default_yaw);
    let in_gap = |s: f64| rule.gaps.iter().any(|g| s >= g.at_m && s <= g.at_m + g.width_m);
    for (side_n, (side, tag)) in sides.iter().enumerate() {
        let shift = if rule.stagger && *side < 0.0 { every / 2.0 } else { 0.0 };
        // the last placed piece of this side, for the link
        let mut last: Option<(u32, [f64; 3])> = None;
        let mut n = 0u32;
        loop {
            let station = from + shift + n as f64 * every;
            if station > to + 1e-9 || report.candidates >= cx.tools.max_pieces * 4 {
                break;
            }
            let key = (n as i64, side_n as i64);
            report.candidates += 1;
            let number = n;
            n += 1;
            if in_gap(station) {
                report.reject("gap");
                last = None;
                continue;
            }
            report.wanted += 1;
            let slip = if jitter > 0.0 { cx.rng.signed(key.0, key.1, draw::JITTER_X) * jitter } else { 0.0 };
            let sway = if jitter > 0.0 { cx.rng.signed(key.0, key.1, draw::JITTER_Y) * jitter } else { 0.0 };
            let (on_line, z, dir) = line.at(station + slip);
            let pos = geom::add(on_line, geom::scale(left(dir), side * offset + sway));
            let (rp, size, own) = cx.choose(&choices, key);
            // `Centre` faces the line, `Out` away from it; on the line itself both look along it
            let centre = (offset != 0.0).then_some(on_line);
            let yaw_deg = cx.yaw(yaw, key, pos, Some(dir), centre);
            match cx.admit(pos, size, yaw_deg, true) {
                Ok(tilt) => {
                    let suffix = format!("{number}{tag}");
                    let extra = rule.each.get(&number);
                    let p = cx.piece(&suffix, rp, pos, lift(z), own.then_some(size), yaw_deg, tilt, extra);
                    let here = [p.position[0], p.position[1], p.position[2]];
                    if let (Some(link), Some((from_n, a))) = (&rule.link, last) {
                        let mut l =
                            cx.piece(&format!("link_{from_n}{tag}"), link, [0.0, 0.0], 0.0, None, 0.0, None, None);
                        let up = link.lift_m.unwrap_or(0.0);
                        l.position = [0.0; 3];
                        l.points = vec![[a[0], a[1], a[2] + up], [here[0], here[1], here[2] + up]];
                        if let Some(span) = link.size {
                            let size = span.at(0.0);
                            l.width_m = Some(size[1]);
                            l.dimensions_m = Some(size);
                        }
                        out.pieces.push(l);
                    }
                    last = Some((number, here));
                    out.pieces.push(p);
                }
                Err(why) => report.reject(why.name()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_cut_a_stretch_into_runs() {
        let gap = |at_m: f64, width_m: f64| super::super::Gap { at_m, width_m };
        assert_eq!(runs(0.0, 100.0, &[]), vec![(0.0, 100.0)]);
        assert_eq!(runs(0.0, 100.0, &[gap(42.0, 6.0)]), vec![(0.0, 42.0), (48.0, 100.0)]);
        assert_eq!(runs(10.0, 100.0, &[gap(90.0, 30.0), gap(0.0, 20.0)]), vec![(20.0, 90.0)]);
        assert_eq!(runs(0.0, 10.0, &[gap(-5.0, 30.0)]), vec![]);
    }
}
