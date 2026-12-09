//! The builder's view of the placement rules (MAP_KIT.md phase 4): each rule's outline on the ground (its area,
//! its path, its grid's corners, a cluster's reach with its anchor) and a tick on every piece a rule placed.
//! Read-only: a rule is changed in its dressing file until the editor's own tools (phase 6).

use crate::build_editor::EditorActive;
use crate::build_layer::MapLayer;
use bevy::prelude::*;
use vetf_sim::build_mode::{collision::design_to_bevy, layer};
use vetf_sim::kit::rules::RuleReport;
use vetf_sim::level::Level;

/// A rule's outline as the builder draws it: Bevy points on the ground, a point every few metres.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RuleOutline {
    pub id: String,
    pub tool: String,
    pub points: Vec<Vec3>,
    pub closed: bool,
    pub anchor: Option<Vec3>,
}

/// How far apart an outline's points are at most, so it follows the ground (m).
const STEP_M: f64 = 4.0;
/// How far over the ground an outline is drawn, so it does not flicker in it (m).
const LIFT_M: f64 = 0.15;
const RULE: Color = Color::srgb(0.25, 0.85, 0.8);
const PLACE: Color = Color::srgb(1.0, 0.75, 0.3);

/// The outlines of `rules` on `level`'s ground. `origin`: the layer's; `probe`: `kit.ron` `ground_probe_m`.
pub fn outlines(level: &Level, origin: [f64; 3], rules: &[RuleReport], probe: (f64, f64)) -> Vec<RuleOutline> {
    let on_ground = |p: [f64; 2]| {
        let z = layer::ground_z(&level.world, origin, p[0], p[1], probe).unwrap_or(origin[2]);
        Vec3::from_array(design_to_bevy([p[0], p[1], z + LIFT_M], origin).map(|v| v as f32))
    };
    rules
        .iter()
        .filter(|r| !r.outline.is_empty())
        .map(|r| {
            let n = r.outline.len();
            let mut points = Vec::new();
            for i in 0..if r.closed { n } else { n - 1 } {
                let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
                let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
                let steps = (len / STEP_M).ceil().max(1.0) as usize;
                for k in 0..steps {
                    let t = k as f64 / steps as f64;
                    points.push(on_ground([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]));
                }
            }
            if !r.closed {
                points.push(on_ground(r.outline[n - 1]));
            }
            RuleOutline {
                id: r.id.clone(),
                tool: r.tool.clone(),
                points,
                closed: r.closed,
                anchor: r.anchor.map(on_ground),
            }
        })
        .collect()
}

/// Draw the rules' outlines and a tick on each piece a rule placed, while the builder is open.
pub fn draw_rules(active: Res<EditorActive>, layer: Res<MapLayer>, mut gizmos: Gizmos) {
    if !active.0 || layer.rule_outlines.is_empty() {
        return;
    }
    for o in &layer.rule_outlines {
        // a place with a story (a cluster, a grid) reads apart from natural detail
        let colour = if o.anchor.is_some() || o.tool == "grid" { PLACE } else { RULE };
        if o.closed {
            gizmos.linestrip(o.points.iter().copied().chain(o.points.first().copied()), colour);
        } else {
            gizmos.linestrip(o.points.iter().copied(), colour);
        }
        if let Some(a) = o.anchor {
            gizmos.line(a, a + Vec3::Y * 3.0, colour);
        }
    }
    let origin = layer.base.as_ref().map_or([0.0; 3], |d| d.origin);
    for p in layer.kit.iter().filter(|p| vetf_sim::kit::expand::rule_of(&p.id).is_some()) {
        let at = Vec3::from_array(design_to_bevy(p.pivot(), origin).map(|v| v as f32));
        let top = at + Vec3::Y * (p.size[2] + 0.4);
        gizmos.line(top, top + Vec3::Y * 0.5, RULE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outline_follows_the_ground_in_short_steps() {
        let mut level = Level::default();
        level.world.push(vetf_sim::movement::collision::Brush::cuboid(
            Vec3::new(-50.0, -1.0, -50.0),
            Vec3::new(50.0, 2.0, 50.0),
            vetf_sim::movement::collision::BrushKind::Solid,
        ));
        let rules = [
            RuleReport {
                id: "yard".into(),
                tool: "scatter".into(),
                outline: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
                closed: true,
                ..Default::default()
            },
            RuleReport {
                id: "camp".into(),
                tool: "cluster".into(),
                outline: vec![[0.0, 0.0], [9.0, 0.0]],
                anchor: Some([3.0, 4.0]),
                ..Default::default()
            },
            RuleReport { id: "refused".into(), ..Default::default() },
        ];
        let out = outlines(&level, [0.0; 3], &rules, (50.0, 200.0));
        assert_eq!(out.len(), 2);
        assert_eq!((out[0].points.len(), out[0].closed), (12, true));
        assert_eq!(out[1].points.len(), 4);
        // on the floor's top (Bevy y 2), lifted; design north is Bevy -z
        assert!(out[0].points.iter().all(|p| (p.y - 2.15).abs() < 0.01), "{:?}", out[0].points);
        assert_eq!(out[1].anchor.map(|a| (a.x, a.z)), Some((3.0, -4.0)));
    }
}
