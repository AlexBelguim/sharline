//! Expanding a document's placement rules into kit pieces (MAP_KIT.md 4.2), at load, the same on every machine:
//! the host, the clients, the check and the tests all call [`expand`].
//!
//! - **Order:** rules expand in file order; a later rule sees the pieces of the earlier ones (`avoid: [Pieces(..)]`).
//! - **Stable ids:** `<rule id>#<n>`, from the candidate (a scatter's cell, a path's station), not from a count.
//! - **Explicit beats expanded:** a piece in `pieces` with an expanded piece's id replaces it (a pin). `except`
//!   drops one.
//! - **Scatter is for natural detail** (DIRECTION_LOG 66): a tool marked `natural_only` in `tools.ron` refuses a
//!   rule with a man-made piece (`scatter_man_made`) and places nothing. A tool marked `needs_purpose` (`cluster`)
//!   wants the rule's `purpose` (`cluster_no_purpose`).
//! - **Versioned:** `kit.ron` `rules_version` is bumped when a result would change; `tests::snapshots` holds a hash
//!   of each tool's expansion of a fixed document.

use super::catalog::Catalog;
use super::piece::{KitPiece, PlaceProblem, PlacedPiece};
use super::rules::{self, Ctx, Out, RuleReport, Scene, Tools};
use crate::build_mode::Placements;
use std::collections::BTreeSet;

/// A document's kit pieces with its rules expanded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Expansion {
    /// The document's own pieces, then each rule's in file order.
    pub pieces: Vec<KitPiece>,
    pub rules: Vec<RuleReport>,
    pub problems: Vec<PlaceProblem>,
}

/// The rule an expanded piece comes from (`None`: an explicit piece).
pub fn rule_of(piece_id: &str) -> Option<&str> {
    piece_id.split_once('#').map(|(rule, _)| rule)
}

/// The level a document's rules expand on.
#[derive(Clone, Copy)]
pub struct Site<'a> {
    /// The height of the top surface at design `(x, y)` (design z): what a piece is dropped onto. `None` off the
    /// map.
    pub ground: &'a dyn Fn(f64, f64) -> Option<f64>,
    /// How high what is built there stands over the ground itself (a roof over the terrain under the building);
    /// 0 on bare ground ([`crate::build_mode::layer::built_height`]).
    pub built: &'a dyn Fn(f64, f64) -> f64,
}

/// Expand `doc`'s rules on bare ground. `ground(x, y)`: its height there (design z), `None` off the map.
pub fn expand(
    doc: &Placements,
    catalog: &Catalog,
    tools: &Tools,
    ground: &dyn Fn(f64, f64) -> Option<f64>,
) -> Expansion {
    expand_on(doc, catalog, tools, Site { ground, built: &|_, _| 0.0 })
}

/// Expand `doc`'s rules on a level with things built on it.
pub fn expand_on(doc: &Placements, catalog: &Catalog, tools: &Tools, site: Site) -> Expansion {
    let ground = site.ground;
    let mut ex = Expansion { pieces: doc.pieces.clone(), ..Default::default() };
    if doc.rules.is_empty() {
        return ex;
    }
    let explicit: BTreeSet<&str> = doc.pieces.iter().map(|p| p.id.as_str()).collect();
    let mut scene = Scene::default();
    for p in &doc.pieces {
        scene.add(p, catalog, tools);
    }
    for rule in &doc.rules {
        let mut report = RuleReport {
            id: rule.id.clone(),
            tool: rule.tool.clone(),
            purpose: rule.purpose.clone(),
            mode: rule.mode.clone(),
            ..Default::default()
        };
        let mut problem = |code: &'static str, message: String| {
            ex.problems.push(PlaceProblem { code, item_id: rule.id.clone(), message })
        };
        let Some(tool) = tools.get(&rule.tool) else {
            problem("unknown_tool", format!("no placement tool {:?} (data/kit/tools.ron)", rule.tool));
            ex.rules.push(report);
            continue;
        };
        if let Some(why) = tools.check(rule, tool) {
            problem("rule_invalid", why);
            ex.rules.push(report);
            continue;
        }
        if tool.needs_purpose && rule.purpose.as_deref().is_none_or(|p| p.trim().is_empty()) {
            problem(
                "cluster_no_purpose",
                format!(
                    "a {} places things people put there: say what for (`purpose: \"camp\"`); nothing man-made \
                     stands on a map without a story",
                    tool.id
                ),
            );
        }
        if tool.natural_only {
            let man_made: Vec<&str> = rule
                .all_pieces()
                .into_iter()
                .filter(|rp| {
                    let schema = catalog.get(&rp.kit).or_else(|| rp.fallback.as_deref().and_then(|f| catalog.get(f)));
                    !schema.is_some_and(|s| catalog.is_natural(s))
                })
                .map(|rp| rp.kit.as_str())
                .collect();
            if !man_made.is_empty() {
                problem(
                    "scatter_man_made",
                    format!(
                        "a {} is for natural detail only (rocks, drifts, trees, scrub); {man_made:?} are not marked \
                         `natural` in the kit. Place man-made things with a story: a `cluster`, a `grid`, an \
                         `along_path` or by hand",
                        tool.id
                    ),
                );
                ex.rules.push(report);
                continue;
            }
        }
        let mut out = Out::default();
        {
            let cx = Ctx::new(doc, catalog, tools, tool, rule, ground, site.built, &scene);
            match tool.id.as_str() {
                "scatter" => rules::scatter::expand(&cx, &mut report, &mut out),
                "along_path" => rules::along_path::expand(&cx, &mut report, &mut out),
                "cluster" => rules::cluster::expand(&cx, &mut report, &mut out),
                "grid" => rules::grid::expand(&cx, &mut report, &mut out),
                "patch" => rules::patch(&cx, &mut report, &mut out),
                "lee_of" => rules::lee::expand(&cx, &mut report, &mut out),
                other => out.problems.push(("unknown_tool", format!("the tool {other} is in tools.ron but not built"))),
            }
        }
        let failed = !out.problems.is_empty();
        for (code, message) in out.problems {
            problem(code, message);
        }
        let mut made: BTreeSet<String> = BTreeSet::new();
        let mut dropped = 0usize;
        for p in out.pieces {
            made.insert(p.id.clone());
            if rule.except.contains(&p.id) {
                report.excepted += 1;
            } else if explicit.contains(p.id.as_str()) {
                report.pinned += 1;
            } else if report.placed >= tools.max_pieces {
                dropped += 1;
            } else {
                report.placed += 1;
                *report.by_kit.entry(p.kit.clone()).or_default() += 1;
                report.ids.push(p.id.clone());
                scene.add(&p, catalog, tools);
                ex.pieces.push(p);
            }
        }
        if dropped > 0 {
            problem(
                "rule_too_many",
                format!(
                    "{dropped} pieces over the cap of {} a rule (tools.ron `max_pieces`) were left out",
                    tools.max_pieces
                ),
            );
        }
        for id in rule.except.iter().filter(|id| !made.contains(*id)) {
            problem("except_unused", format!("`except` names {id}, which the rule does not place"));
        }
        let got = report.placed + report.pinned + report.excepted;
        if !failed {
            if got == 0 {
                problem(
                    "rule_empty",
                    format!("placed nothing ({} candidates; left empty: {:?})", report.candidates, report.rejected),
                );
            } else if (got as f64) < report.wanted as f64 * tools.starved_share {
                problem(
                    "rule_starved",
                    format!(
                        "placed {got} of the {} it wanted (under {:.0} %): its `avoid` or `slope_deg` is too strict \
                         (left empty: {:?})",
                        report.wanted,
                        tools.starved_share * 100.0,
                        report.rejected
                    ),
                );
            }
        }
        ex.rules.push(report);
    }
    ex
}

/// [`expand`], then [`super::piece::place`]: the document's pieces ready to draw and collide. The problems of pieces
/// a rule placed are told once a rule, not once a piece.
pub fn placed(
    doc: &Placements,
    catalog: &Catalog,
    tools: &Tools,
    ground: &dyn Fn(f64, f64) -> Option<f64>,
) -> (Vec<PlacedPiece>, Vec<PlaceProblem>, Vec<RuleReport>) {
    placed_on(doc, catalog, tools, Site { ground, built: &|_, _| 0.0 })
}

/// [`placed`] on a level with things built on it.
pub fn placed_on(
    doc: &Placements,
    catalog: &Catalog,
    tools: &Tools,
    site: Site,
) -> (Vec<PlacedPiece>, Vec<PlaceProblem>, Vec<RuleReport>) {
    let ex = expand_on(doc, catalog, tools, site);
    let (placed, problems) = super::piece::place(&ex.pieces, doc.seed, catalog, site.ground);
    let mut all = ex.problems;
    all.extend(collapse(problems));
    (placed, all, ex.rules)
}

/// One problem per rule and code for the pieces rules placed (a scatter of a kit id that does not exist yet is one
/// line, not four hundred).
pub fn collapse(problems: Vec<PlaceProblem>) -> Vec<PlaceProblem> {
    let mut out: Vec<PlaceProblem> = Vec::new();
    let mut counts: Vec<usize> = Vec::new();
    for p in problems {
        let Some(rule) = rule_of(&p.item_id).map(str::to_string) else {
            out.push(p);
            counts.push(0);
            continue;
        };
        let same = (0..out.len())
            .find(|i| counts[*i] > 0 && out[*i].code == p.code && rule_of(&out[*i].item_id) == Some(rule.as_str()));
        match same {
            Some(i) => counts[i] += 1,
            None => {
                out.push(p);
                counts.push(1);
            }
        }
    }
    for (p, n) in out.iter_mut().zip(counts) {
        if n > 1 {
            p.message = format!("{} (and {} more pieces of this rule)", p.message, n - 1);
        }
    }
    out
}
