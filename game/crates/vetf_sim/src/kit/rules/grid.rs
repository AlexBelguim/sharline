//! `grid`: rows and columns (MAP_KIT.md 4.1): racks, a stack yard along a berm, parked vehicles, a mirror field.
//! Things people set out in rows, so it takes any piece; `missing` leaves some cells empty and `jitter_m` and
//! `yaw_jitter_deg` keep it from looking ruled. `origin` is the middle of the first cell, columns run along the
//! grid's `yaw_deg`, rows to its left. `stack: (low, high)` piles that many of the piece on each cell. Ids
//! `<rule>#<col>_<row>` (and `_<level>` above the first).

use super::geom;
use super::{Ctx, Out, RuleReport, Yaw, draw};
use crate::kit::rng::wrap_deg;

pub fn expand(cx: &Ctx, report: &mut RuleReport, out: &mut Out) {
    let rule = cx.rule;
    let choices = rule.choices();
    let (Some(origin), Some((dx, dy)), false) = (rule.origin, rule.pitch_m, choices.is_empty()) else {
        out.problems.push(("rule_invalid", "a grid needs `origin`, `pitch_m` and a `piece` or `pieces`".into()));
        return;
    };
    let (cols, rows) = (cx.num("cols") as i64, cx.num("rows") as i64);
    let turn = rule.yaw_deg.unwrap_or(0.0);
    let (missing, jitter) = (cx.num("missing"), cx.num("jitter_m"));
    let cell = |c: f64, r: f64| geom::add(origin, geom::turn([c * dx, r * dy], turn));
    report.anchor = Some(origin);
    report.closed = true;
    report.outline = vec![
        cell(-0.5, -0.5),
        cell(cols as f64 - 0.5, -0.5),
        cell(cols as f64 - 0.5, rows as f64 - 0.5),
        cell(-0.5, rows as f64 - 0.5),
    ];
    let along = geom::turn([1.0, 0.0], turn);
    let default_yaw = Yaw::Fixed(turn);
    for r in 0..rows {
        for c in 0..cols {
            let key = (c, r);
            report.candidates += 1;
            if missing > 0.0 && cx.rng.unit(c, r, draw::MISSING) < missing {
                report.reject("missing");
                continue;
            }
            report.wanted += 1;
            let slip = if jitter > 0.0 {
                [cx.rng.signed(c, r, draw::JITTER_X) * jitter, cx.rng.signed(c, r, draw::JITTER_Y) * jitter]
            } else {
                [0.0, 0.0]
            };
            let pos = geom::add(cell(c as f64, r as f64), geom::turn(slip, turn));
            let (rp, size, own) = cx.choose(&choices, key);
            let yaw_deg = match &rule.yaw {
                // a grid's own turn is under whatever the rule asks of each piece
                Some(Yaw::Fixed(d)) => cx.yaw(&Yaw::Fixed(wrap_deg(turn + d)), key, pos, Some(along), Some(origin)),
                Some(Yaw::Steps(s)) => wrap_deg(turn + cx.yaw(&Yaw::Steps(*s), key, pos, Some(along), Some(origin))),
                Some(other) => cx.yaw(other, key, pos, Some(along), Some(origin)),
                None => cx.yaw(&default_yaw, key, pos, Some(along), Some(origin)),
            };
            match cx.admit(pos, size, yaw_deg, true) {
                Ok(tilt) => {
                    let (lo, hi) = rule.stack.unwrap_or((1, 1));
                    let levels = cx.rng.int(c, r, draw::STACK, lo, hi);
                    for level in 0..levels {
                        let suffix = if level == 0 { format!("{c}_{r}") } else { format!("{c}_{r}_{level}") };
                        let lift = level as f64 * size[2];
                        out.pieces.push(cx.piece(&suffix, rp, pos, lift, own.then_some(size), yaw_deg, tilt, None));
                    }
                }
                Err(why) => report.reject(why.name()),
            }
        }
    }
}
