//! HULLFALL's story layout as data (design/maps/colony_wreck/STORY_LAYOUT.md): the forest's stands, the roads and
//! their state, the yards, the places big and small, the nests, the long lanes, the claim line, the thrown wreckage
//! and the spawn routes. `game/assets/maps/hullfall/story.ron`, written by `gen_dressing.py` with the dressing.

use glam::Vec2;
use serde::Deserialize;
use std::sync::OnceLock;

pub type P = (f32, f32);

/// A stand drawn as an outline: rows run along `bearing_deg` (design degrees, x east, counter-clockwise); a cut
/// block's slash rows lie along its felling direction.
#[derive(Debug, Clone, Deserialize)]
pub struct Stand {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub bearing_deg: f32,
    pub outline: Vec<P>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Road {
    pub name: String,
    /// In use by the claim (gravel, ruts) or eleven winters unused (grass).
    pub used: bool,
    pub width_m: f32,
    pub line: Vec<P>,
}

/// A built place's level yard: no rolls in its ground, no tree on it.
#[derive(Debug, Clone, Deserialize)]
pub struct Yard {
    pub id: String,
    pub at: P,
    pub half: P,
    pub yaw_deg: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Big {
    pub id: String,
    pub name: String,
    pub at: P,
    pub radius_m: f32,
    pub tier: String,
    pub inside_claim: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Small {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub at: P,
    /// Who left it: D the district, F the fall, C the claim, U the Unlinked.
    pub layer: String,
    /// How far its cluster reaches (no tree inside).
    pub clear_m: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Nest {
    pub id: String,
    pub name: String,
    pub at: P,
    pub facing_deg: f32,
    pub half_deg: f32,
    pub range_m: f32,
    /// The floor the eye stands on (design z; over the ground there if `over_ground`).
    pub floor_z: f32,
    pub over_ground: bool,
}

/// A piece the fall threw: where it lies and the trace that ties it to the scar if it lies outside the throw.
#[derive(Debug, Clone, Deserialize)]
pub struct Wreck {
    pub id: String,
    pub kind: String,
    pub at: P,
    pub yaw_deg: f32,
    pub lift_m: f32,
    pub trace: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Story {
    pub burn: Vec<P>,
    pub screen: Vec<P>,
    pub rows: Vec<Stand>,
    pub thickets: Vec<Stand>,
    pub cuts: Vec<Stand>,
    pub roads: Vec<Road>,
    pub yards: Vec<Yard>,
    pub big: Vec<Big>,
    pub small: Vec<Small>,
    pub nests: Vec<Nest>,
    pub lanes: Vec<(P, P)>,
    pub routes: Vec<Vec<P>>,
    pub claim: Vec<P>,
    pub patrol: Vec<P>,
    pub gates: Vec<(String, P)>,
    pub wreckage: Vec<Wreck>,
    pub fin_gouges: Vec<P>,
    pub pod_trace: Vec<P>,
    pub deadman: P,
    pub unlinked: Vec<P>,
    pub close_pairs: Vec<(String, String)>,
    /// Every road, track and spawn route passes a place at least this often (m).
    pub route_place_m: f32,
    pub small_apart_m: f32,
    pub lane_clear_m: f32,
    /// No tree this near a ropeway's ground track.
    pub ropeway_clear_m: f32,
    /// At most this share of the walkable ground seen from a nest's eye in clear weather.
    pub view_budget: f32,
    pub view_grid_m: f32,
    /// Thrown wreckage lies this near the scar (or along its bearing), or has a trace.
    pub throw_m: f32,
    pub nest_max_places: usize,
    pub nest_max_inside: usize,
    pub max_stranded: usize,
    pub max_per_kind: usize,
    pub old_cell_m: f32,
    pub row_along_m: f32,
    pub row_across_m: f32,
    pub burn_cell_m: f32,
}

impl Story {
    pub fn get() -> &'static Story {
        static S: OnceLock<Story> = OnceLock::new();
        S.get_or_init(|| {
            ron::from_str(include_str!("../../../../../assets/maps/hullfall/story.ron")).expect("story.ron parses")
        })
    }

    pub fn road(&self, name: &str) -> Option<&Road> {
        self.roads.iter().find(|r| r.name == name)
    }
}

pub fn v(p: P) -> Vec2 {
    Vec2::new(p.0, p.1)
}

pub fn line(pts: &[P]) -> Vec<Vec2> {
    pts.iter().map(|&p| v(p)).collect()
}

/// Whether `p` is inside the outline.
pub fn inside(p: Vec2, outline: &[P]) -> bool {
    let mut c = false;
    let n = outline.len();
    for i in 0..n {
        let (a, b) = (v(outline[i]), v(outline[(i + n - 1) % n]));
        if (a.y > p.y) != (b.y > p.y) {
            let x = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
            if p.x < x {
                c = !c;
            }
        }
    }
    c
}

impl Yard {
    /// How far `p` is outside the yard (0 inside).
    pub fn outside(&self, p: Vec2) -> f32 {
        let r = Vec2::from_angle(-self.yaw_deg.to_radians()).rotate(p - v(self.at));
        (r.abs() - v(self.half)).max(Vec2::ZERO).length()
    }
}
