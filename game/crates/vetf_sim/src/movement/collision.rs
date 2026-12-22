//! Static collision world: convex brushes (boxes, ramps), an optional height-field terrain, and a swept-box trace
//! against them.
//!
//! Players collide as an axis-aligned box (half-width = capsule radius), the classic FPS approach:
//! exact, cheap and deterministic, which matters because the same trace runs on the host and inside
//! client prediction rollback. Brushes are plane sets, so ramps and wedges work like boxes.
//!
//! Large outdoor maps add a [`Heightfield`] ground (`terrain`) and build a grid over their brushes
//! ([`CollisionWorld::build_index`]); small maps keep the plain scan.

use super::broadphase::BrushGrid;
pub use super::terrain::{Heightfield, TerrainRef};
pub use crate::penetration::Phys;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Small gap kept between the player box and surfaces so traces never start inside a brush.
pub const SKIN: f32 = 0.002;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Plane {
    pub normal: Vec3,
    /// Plane: dot(normal, p) = dist. Solid side is where dot(normal, p) < dist.
    pub dist: f32,
}

/// Which gameplay surfaces a brush belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BrushKind {
    /// Blocks players and bullets.
    Solid,
    /// Blocks movement/bullets but its surface cannot become standing ground.
    /// Authored v3 roofs use this without replacing their exact convex planes.
    SolidNonWalkable,
    /// Blocks players only (invisible map bounds, ceilings).
    PlayerClip,
    /// Blocks bullets and sight only (glass would go here).
    BulletOnly,
}

/// How a brush is drawn (the simulation ignores it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Look {
    #[default]
    Ground,
    Floor,
    Wall,
    Roof,
    Trim,
    Prop,
    Hedge,
    Fence,
    Glass,
    Vehicle,
    Metal,
    Concrete,
    Water,
    TeamA,
    TeamB,
    Accent,
    Target,
    /// Street and car-park surface.
    Asphalt,
    /// Pavements, front paths, patios.
    Paving,
    Gravel,
    /// Fibre-cement cladding in the west (Sage) and east (Clay) house colours.
    CladSage,
    CladClay,
    /// Packed snow (the fjord range's ground, berms and drifts).
    Snow,
    /// Shore and puddle ice.
    Ice,
    /// Bare granite (the fjord range's cliffs and the tunnel).
    Rock,
    /// Not drawn (player clips, invisible bounds).
    Invisible,
    /// Shipping containers (Harbour Yard): steel, they stop bullets like vehicles.
    ContainerRed,
    ContainerBlue,
    ContainerTeal,
    ContainerOrange,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Brush {
    pub planes: Vec<Plane>,
    pub min: Vec3,
    pub max: Vec3,
    pub kind: BrushKind,
    pub look: Look,
    /// For ramps: the horizontal direction the top surface rises toward.
    pub ramp: Option<Vec3>,
    /// What it is made of (bullet penetration): an authored volume's `phys`; `None` falls back to its look
    /// ([`Phys::for_look`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phys: Option<Phys>,
}

impl Brush {
    pub fn cuboid(min: Vec3, max: Vec3, kind: BrushKind) -> Self {
        let planes = vec![
            Plane { normal: Vec3::X, dist: max.x },
            Plane { normal: Vec3::NEG_X, dist: -min.x },
            Plane { normal: Vec3::Y, dist: max.y },
            Plane { normal: Vec3::NEG_Y, dist: -min.y },
            Plane { normal: Vec3::Z, dist: max.z },
            Plane { normal: Vec3::NEG_Z, dist: -min.z },
        ];
        let look = if kind == BrushKind::PlayerClip { Look::Invisible } else { Look::default() };
        Self { planes, min, max, kind, look, ramp: None, phys: None }
    }

    pub fn with_look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn with_phys(mut self, phys: Phys) -> Self {
        self.phys = Some(phys);
        self
    }

    /// Its physical material: the authored one, else what its look says.
    pub fn material(&self) -> Phys {
        self.phys.unwrap_or_else(|| Phys::for_look(self.look))
    }

    /// Where a ray from `origin` along `dir` (unit) is inside this brush: the distances where it enters and leaves
    /// (negative when behind `origin`) and the normals of the faces it enters and leaves through. `None` if it misses.
    pub fn ray_span(&self, origin: Vec3, dir: Vec3) -> Option<(f32, f32, Vec3, Vec3)> {
        let (mut t0, mut t1) = (f32::NEG_INFINITY, f32::INFINITY);
        let (mut n0, mut n1) = (Vec3::ZERO, Vec3::ZERO);
        for p in &self.planes {
            let denom = p.normal.dot(dir);
            // Inside a plane: dot(normal, x) <= dist, so along the ray t * denom <= gap.
            let gap = p.dist - p.normal.dot(origin);
            if denom.abs() < 1e-9 {
                if gap < 0.0 {
                    return None;
                }
                continue;
            }
            let t = gap / denom;
            if denom < 0.0 {
                if t > t0 {
                    t0 = t;
                    n0 = p.normal;
                }
            } else if t < t1 {
                t1 = t;
                n1 = p.normal;
            }
            if t0 > t1 {
                return None;
            }
        }
        (t0.is_finite() && t1.is_finite()).then_some((t0, t1, n0, n1))
    }

    /// A ramp inside the box `min..max` that rises from `y = min.y` at the `low` edge to `max.y` at the
    /// opposite edge. `rise_dir` is the horizontal unit axis the ramp climbs along (+/-X or +/-Z).
    pub fn ramp(min: Vec3, max: Vec3, rise_dir: Vec3, kind: BrushKind) -> Self {
        let mut b = Self::cuboid(min, max, kind);
        let h = max.y - min.y;
        let run = if rise_dir.x.abs() > 0.5 { max.x - min.x } else { max.z - min.z };
        // Top surface: passes through the low edge at min.y and the high edge at max.y.
        let n = Vec3::new(-rise_dir.x * h, run, -rise_dir.z * h).normalize();
        let low_edge = Vec3::new(
            if rise_dir.x > 0.5 {
                min.x
            } else if rise_dir.x < -0.5 {
                max.x
            } else {
                min.x
            },
            min.y,
            if rise_dir.z > 0.5 {
                min.z
            } else if rise_dir.z < -0.5 {
                max.z
            } else {
                min.z
            },
        );
        // The +Y plane stays as an axial bevel: without it a box passing over the high edge would
        // collide early (the plane-offset trick needs bevels at edges between non-axial faces).
        b.planes.push(Plane { normal: n, dist: n.dot(low_edge) });
        b.ramp = Some(rise_dir);
        b
    }

    pub fn blocks_players(&self) -> bool {
        matches!(self.kind, BrushKind::Solid | BrushKind::SolidNonWalkable | BrushKind::PlayerClip)
    }

    pub fn blocks_bullets(&self) -> bool {
        matches!(self.kind, BrushKind::Solid | BrushKind::SolidNonWalkable | BrushKind::BulletOnly)
    }

    /// Grenades, smokes and molotovs: everything solid and the glass, but never a player clip (invisible map bounds
    /// and ceilings stop players only).
    pub fn blocks_throwables(&self) -> bool {
        self.blocks_bullets()
    }

    /// Its thinnest side: the outward normal of the face whose opposite face is nearest, and the thickness between
    /// them (a box's or a prism's walls come in such pairs). A brush without opposite faces: its box's thinnest axis.
    pub fn thin_side(&self) -> (Vec3, f32) {
        let mut best: Option<(Vec3, f32)> = None;
        for (i, p) in self.planes.iter().enumerate() {
            for q in &self.planes[i + 1..] {
                if p.normal.dot(q.normal) < -0.999 {
                    let t = p.dist + q.dist;
                    if best.is_none_or(|b| t < b.1) {
                        best = Some((p.normal, t));
                    }
                }
            }
        }
        best.unwrap_or_else(|| {
            let s = self.max - self.min;
            if s.x <= s.y && s.x <= s.z {
                (Vec3::X, s.x)
            } else if s.y <= s.z {
                (Vec3::Y, s.y)
            } else {
                (Vec3::Z, s.z)
            }
        })
    }

    /// Whether it is a pane one hit shatters (DESIGN_DELTAS 106, breakable glass): plain glass (never tough glass,
    /// [`Phys::GlassTough`]) that stops bullets and stands upright, its thin side facing sideways. Glass lying flat or
    /// steeply sloped (a glass floor or walkway, a skylight, a step) never breaks: a player may stand on it.
    pub fn breakable_pane(&self) -> bool {
        self.blocks_bullets() && self.material() == Phys::Glass && self.thin_side().0.y.abs() < 0.5
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trace {
    /// Fraction of the move completed, 0..=1.
    pub fraction: f32,
    pub end: Vec3,
    /// Surface normal of what was hit (zero if nothing).
    pub normal: Vec3,
    pub start_solid: bool,
    /// Whether the authored hit surface may be used as standing ground.
    pub walkable: bool,
}

impl Trace {
    pub fn hit(&self) -> bool {
        self.fraction < 1.0
    }
}

/// One bullet-blocking volume a ray passes through ([`CollisionWorld::bullet_spans`]): where it enters and leaves
/// (distances along the ray), the faces there, and what it is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub enter: f32,
    pub exit: f32,
    pub enter_normal: Vec3,
    pub exit_normal: Vec3,
    pub phys: Phys,
    /// The static brush it is (its index in [`CollisionWorld::brushes`], a pane's id); `None` for a moving one.
    pub brush: Option<u32>,
}

/// Which of the level's glass panes are broken (DESIGN_DELTAS 106, breakable glass), and on which tick each broke: one
/// entry per static brush once the first breaks ([`NOT_BROKEN`] for the rest), empty while none is. A broken pane is
/// gone for players, sight, throwables and bullets ([`CollisionWorld::break_pane`]). Unlike the movers it is not shared
/// by clones of the world: a clone takes a copy (a map's cached level never sees a match's broken panes, and tests on a
/// shared level do not see each other's); the host and its own client share one level behind an `Arc` anyway.
#[derive(Debug, Default)]
pub struct Panes(std::sync::RwLock<Vec<u32>>);

/// [`Panes`]' entry for a brush that is not broken.
pub const NOT_BROKEN: u32 = u32::MAX;

/// "Now" for [`CollisionWorld::bullet_spans_as_of`]: every broken pane is gone.
pub const NOW: u32 = u32::MAX;

impl Clone for Panes {
    fn clone(&self) -> Self {
        Panes(std::sync::RwLock::new(self.0.read().map(|v| v.clone()).unwrap_or_default()))
    }
}

/// A read of [`Panes`] for one trace.
struct PaneView<'a>(Option<std::sync::RwLockReadGuard<'a, Vec<u32>>>);

impl PaneView<'_> {
    /// Whether static brush `i` is a pane that broke before tick `as_of` (gone for a trace as of then).
    fn gone(&self, i: usize, as_of: u32) -> bool {
        self.0.as_ref().and_then(|v| v.get(i)).is_some_and(|&at| at != NOT_BROKEN && at < as_of)
    }
}

/// The brushes of a map that move (its doors, `crate::interact`): few, checked by every trace next to the static ones,
/// and replaced whenever a door turns. Shared by every clone of the world (the host and its own client run one level),
/// behind a lock so a door can turn while the level stays shared and read-only otherwise.
#[derive(Debug, Clone, Default)]
pub struct Movers(std::sync::Arc<std::sync::RwLock<Vec<Brush>>>);

/// All static geometry of a map, and its moving doors.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CollisionWorld {
    pub brushes: Vec<Brush>,
    /// Height-field ground, solid below its surface for players, bullets and throwables alike.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terrain: Option<TerrainRef>,
    /// Broad phase over `brushes`, built on demand by [`Self::build_index`]; ignored once `brushes` changes length.
    #[serde(skip)]
    index: Option<BrushGrid>,
    /// The doors' brushes in their current poses ([`Self::set_movers`]).
    #[serde(skip)]
    movers: Movers,
    /// Brushes a map moves on the match clock (Harbour Yard's crane, [`Self::set_scripted`]), apart from the doors
    /// so neither replaces the other.
    #[serde(skip)]
    scripted: Movers,
    /// How far each scripted brush moved over the last tick (Bevy frame), in the same order: what a player standing
    /// on one rides with ([`Self::carry`]).
    #[serde(skip)]
    scripted_moved: std::sync::Arc<std::sync::RwLock<Vec<Vec3>>>,
    /// The loot containers standing in the match (DIRECTION_LOG 53, [`Self::set_props`]): laid each match, apart from
    /// the doors and the machinery.
    #[serde(skip)]
    props: Movers,
    /// Landed drops, independent of doors and loot.
    #[serde(skip)]
    pods: Movers,
    /// The raid moment the level was last posed at (`Level::pose_raid`) and the map's environment hooks, shared by
    /// every clone like the movers: what the map's environment (water, steam, bullets in water) is evaluated at.
    #[serde(skip)]
    env: std::sync::Arc<std::sync::RwLock<crate::map_env::EnvStamp>>,
    /// The broken glass panes ([`Self::break_pane`]).
    #[serde(skip)]
    panes: Panes,
}

impl PartialEq for CollisionWorld {
    /// The geometry, not whether a broad phase was built for it.
    fn eq(&self, other: &Self) -> bool {
        self.brushes == other.brushes && self.terrain == other.terrain
    }
}

impl CollisionWorld {
    pub fn push(&mut self, b: Brush) {
        self.brushes.push(b);
        self.index = None;
    }

    /// Builds the grid broad phase over the current brushes (large maps; call once after loading). Brushes pushed
    /// later drop it again, so a stale grid is never used.
    pub fn build_index(&mut self) {
        self.index = Some(BrushGrid::build(&self.brushes));
    }

    /// Put the moving brushes (every door in its current pose) in place of the last ones.
    pub fn set_movers(&self, brushes: Vec<Brush>) {
        if let Ok(mut m) = self.movers.0.write() {
            *m = brushes;
        }
    }

    /// Put the scripted moving brushes (a map's machinery, posed from the tick) in place of the last ones, with how
    /// far each moved over the last tick (empty: none moved).
    pub fn set_scripted(&self, brushes: Vec<Brush>, moved: Vec<Vec3>) {
        if let Ok(mut m) = self.scripted.0.write() {
            *m = brushes;
        }
        if let Ok(mut m) = self.scripted_moved.write() {
            *m = moved;
        }
    }

    /// Stamp the raid moment the world is posed at (`Level::pose_raid` does, every tick before the simulation).
    pub fn set_raid_time(&self, raid: crate::raid_clock::RaidTime) {
        if let Ok(mut r) = self.env.write() {
            r.raid = raid;
        }
    }

    /// The raid moment the world was last posed at (the raid's start at 60 Hz before any pose).
    pub fn raid_time(&self) -> crate::raid_clock::RaidTime {
        self.env_stamp().raid
    }

    /// Install the map's environment hooks (`crate::maps::env_hooks`; `Level::pose_raid` does).
    pub fn set_env_hooks(&self, hooks: crate::map_env::EnvHooks) {
        if let Ok(mut r) = self.env.write() {
            r.hooks = hooks;
        }
    }

    /// The raid moment and the map's hooks as last stamped.
    pub fn env_stamp(&self) -> crate::map_env::EnvStamp {
        self.env.read().map(|r| *r).unwrap_or_default()
    }

    /// The map's environment at a player's feet (Bevy frame) at the stamped raid moment ([`crate::map_env`]); neutral
    /// on a map without hooks or before any pose.
    pub fn env_at(&self, feet: Vec3) -> crate::map_env::MapEnv {
        let s = self.env_stamp();
        s.hooks.env_at(feet, &s.raid)
    }

    /// The map's seal rules, if it has any ([`crate::map_env::SealSpec`]).
    pub fn seal_spec(&self) -> Option<crate::map_env::SealSpec> {
        self.env_stamp().hooks.seal
    }

    /// The water along a bullet's ray from `origin` along `dir` (unit), `len` metres, at the stamped raid moment.
    pub fn water_along(&self, origin: Vec3, dir: Vec3, len: f32) -> Option<crate::map_env::WaterRay> {
        let s = self.env_stamp();
        s.hooks.water(origin, dir, len, &s.raid)
    }

    /// Put the match's loot containers' brushes (their shut bodies) in place of the last ones.
    pub fn set_props(&self, brushes: Vec<Brush>) {
        if let Ok(mut m) = self.props.0.write() {
            *m = brushes;
        }
    }

    /// Whether static brush `i` (a pane's id) is a pane one hit shatters ([`Brush::breakable_pane`]).
    pub fn breakable(&self, i: usize) -> bool {
        self.brushes.get(i).is_some_and(Brush::breakable_pane)
    }

    /// Shatter pane `i` (its static brush index) on `tick`: from then on it is gone for players, sight, throwables
    /// and bullets, except for a bullet traced as of an earlier tick ([`Self::bullet_spans_as_of`]: the host's re-trace
    /// of a claim fired before it broke, the shot that broke it included). True if it broke now; false if it is not a
    /// breakable pane or was broken already (its first tick stays).
    pub fn break_pane(&self, i: usize, tick: u32) -> bool {
        if !self.breakable(i) {
            return false;
        }
        let Ok(mut v) = self.panes.0.write() else { return false };
        if v.is_empty() {
            *v = vec![NOT_BROKEN; self.brushes.len()];
        }
        match v.get_mut(i) {
            Some(at) if *at == NOT_BROKEN => {
                *at = tick.min(NOT_BROKEN - 1);
                true
            }
            _ => false,
        }
    }

    /// A fingerprint of static brush `i` (its box to the centimetre), sent with a broken pane's id so a client whose
    /// level differs from the host's (another build, a stale layer) leaves a pane alone rather than break another
    /// brush. 0 for no such brush.
    pub fn pane_print(&self, i: usize) -> u32 {
        let Some(b) = self.brushes.get(i) else { return 0 };
        let mut h: u32 = 0x811c_9dc5;
        for v in b.min.to_array().into_iter().chain(b.max.to_array()) {
            for byte in ((v * 100.0).round() as i32).to_le_bytes() {
                h = (h ^ byte as u32).wrapping_mul(0x0100_0193);
            }
        }
        h.max(1)
    }

    /// Whether pane `i` is broken.
    pub fn pane_broken(&self, i: usize) -> bool {
        self.panes.0.read().is_ok_and(|v| v.get(i).is_some_and(|&at| at != NOT_BROKEN))
    }

    /// Every broken pane and the tick it broke, by id.
    pub fn broken_panes(&self) -> Vec<(u32, u32)> {
        let Ok(v) = self.panes.0.read() else { return Vec::new() };
        v.iter().enumerate().filter(|(_, at)| **at != NOT_BROKEN).map(|(i, at)| (i as u32, *at)).collect()
    }

    /// Put pane `i` back.
    pub fn mend_pane(&self, i: usize) {
        if let Ok(mut v) = self.panes.0.write()
            && let Some(at) = v.get_mut(i)
        {
            *at = NOT_BROKEN;
        }
    }

    /// Put every pane back (a new match).
    pub fn mend_panes(&self) {
        if let Ok(mut v) = self.panes.0.write() {
            v.clear();
        }
    }

    /// The broken panes for one trace: nothing to look up while none is broken.
    fn pane_view(&self) -> PaneView<'_> {
        PaneView(self.panes.0.read().ok().filter(|v| !v.is_empty()))
    }

    /// The loot containers' brushes as they are now.
    pub fn props(&self) -> Vec<Brush> {
        self.props.0.read().map(|m| m.clone()).unwrap_or_default()
    }

    /// How far whatever a player stands on moved over the last tick, if it is a scripted mover that moved: the
    /// player whose feet are at `feet` (box `half` extents) stands on the moving brush whose top is at their feet
    /// (or just above them: it rose this tick) under the middle of their box. The highest such top wins.
    pub fn carry(&self, feet: Vec3, half: Vec3) -> Option<Vec3> {
        let moved = self.scripted_moved.read().ok()?;
        let brushes = self.scripted.0.read().ok()?;
        let mut best: Option<(f32, Vec3)> = None;
        for (b, d) in brushes.iter().zip(moved.iter()) {
            if d.length_squared() < 1e-12 || !b.blocks_players() {
                continue;
            }
            let over = feet.x + half.x > b.min.x
                && feet.x - half.x < b.max.x
                && feet.z + half.z > b.min.z
                && feet.z - half.z < b.max.z;
            let top = b.max.y;
            let on = feet.y > top - d.y.max(0.0) - 0.06 && feet.y < top + 0.08;
            if over && on && best.is_none_or(|(t, _)| top > t) {
                best = Some((top, *d));
            }
        }
        best.map(|(_, d)| d)
    }

    /// A moving piece of the map running into a player (a truck's cab, a gantry's leg, a spreader coming down): the
    /// move that gets their box (`half` extents, centred at `c`) out of every scripted brush that moved into it over
    /// the last tick. It shoves them ahead of the piece, the way it moves; if that is blocked (a wall behind them),
    /// out sideways through the piece's nearest side instead. It only moves them, never hurts them. `None` when no
    /// moving brush is in the box, or no free spot is found within `reach` (the shortest push-out takes over then).
    pub fn mover_push(&self, c: Vec3, half: Vec3, reach: f32) -> Option<Vec3> {
        let moved = self.scripted_moved.read().ok()?;
        let brushes = self.scripted.0.read().ok()?;
        let depth = |p: &Plane, c: Vec3| c.dot(p.normal) - (p.dist + half.dot(p.normal.abs()));
        let inside = |b: &Brush, c: Vec3| {
            let (lo, hi) = (c - half, c + half);
            b.blocks_players()
                && !b.max.cmplt(lo).any()
                && !b.min.cmpgt(hi).any()
                && b.planes.iter().all(|p| depth(p, c) <= 0.0)
        };
        let mut total = Vec3::ZERO;
        // a box can be in two moving pieces at once (a trailer and the box on it): out of each in turn
        for _ in 0..3 {
            let p = c + total;
            let Some((b, d)) =
                brushes.iter().zip(moved.iter()).find(|(b, d)| d.length_squared() > 1e-12 && inside(b, p))
            else {
                break;
            };
            let mut options: Vec<Vec3> = Vec::new();
            let dir = d.normalize_or_zero();
            // ahead of it: the nearest face it leaves through, going its way
            let ahead = b
                .planes
                .iter()
                .filter(|q| q.normal.dot(dir) > 1e-4)
                .map(|q| -depth(q, p) / q.normal.dot(dir))
                .fold(f32::MAX, f32::min);
            if ahead < f32::MAX && dir.y > -0.5 {
                options.push(dir * (ahead + SKIN * 2.0));
            }
            // its sides (never up through what is above, never down into the floor)
            let mut sides: Vec<Vec3> = b
                .planes
                .iter()
                .filter(|q| q.normal.y.abs() < 0.5)
                .map(|q| q.normal * (-depth(q, p) + SKIN * 2.0))
                .collect();
            sides.sort_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
            options.extend(sides);
            let pick = options
                .into_iter()
                .find(|o| o.length() <= reach && !inside(b, p + *o) && self.box_free(p + *o, half))?;
            total += pick;
        }
        (total.length_squared() > 0.0).then_some(total)
    }

    pub fn set_pods(&self, brushes: Vec<Brush>) {
        if let Ok(mut pods) = self.pods.0.write() {
            *pods = brushes;
        }
    }

    /// The scripted moving brushes as they are now.
    pub fn scripted(&self) -> Vec<Brush> {
        self.scripted.0.read().map(|m| m.clone()).unwrap_or_default()
    }

    /// Every moving brush (the doors, then the scripted ones, then loot containers and landed pods), numbered from 0.
    fn each_mover(&self, mut f: impl FnMut(usize, &Brush)) {
        let mut k = 0;
        for m in [&self.movers, &self.scripted, &self.props, &self.pods] {
            if let Ok(v) = m.0.read() {
                for b in v.iter() {
                    f(k, b);
                    k += 1;
                }
            }
        }
    }

    /// The moving brushes as they are now.
    pub fn movers(&self) -> Vec<Brush> {
        self.movers.0.read().map(|m| m.clone()).unwrap_or_default()
    }

    /// Whether traces currently use the grid broad phase.
    pub fn indexed(&self) -> bool {
        self.grid(Vec3::ZERO).is_some()
    }

    fn grid(&self, half: Vec3) -> Option<&BrushGrid> {
        self.index.as_ref().filter(|g| g.count == self.brushes.len() && g.serves(half))
    }

    /// Sweep an axis-aligned box (`half` extents, centred on the moving point) from `start` to `end`.
    pub fn trace_box(&self, start: Vec3, end: Vec3, half: Vec3) -> Trace {
        self.trace_filtered(start, end, half, Brush::blocks_players)
    }

    /// Ray against bullet-blocking geometry: returns the hit distance along `dir` (unit), if any.
    pub fn raycast(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(f32, Vec3)> {
        let t = self.trace_filtered(origin, origin + dir * max_dist, Vec3::ZERO, Brush::blocks_bullets);
        t.hit().then_some((t.fraction * max_dist, t.normal))
    }

    /// Sweep a box against everything that stops players or bullets (a thrown grenade: it bounces off walls,
    /// glass and the map's invisible bounds alike).
    pub fn trace_solid(&self, start: Vec3, end: Vec3, half: Vec3) -> Trace {
        self.trace_filtered(start, end, half, |b| b.blocks_players() || b.blocks_bullets())
    }

    /// A thrown or launched object's sweep: player clips do not stop it ([`Brush::blocks_throwables`]).
    pub fn trace_throwable(&self, start: Vec3, end: Vec3, half: Vec3) -> Trace {
        self.trace_filtered(start, end, half, Brush::blocks_throwables)
    }

    /// True when nothing that stops bullets lies between `a` and `b`.
    pub fn line_of_sight(&self, a: Vec3, b: Vec3) -> bool {
        let t = self.trace_filtered(a, b, Vec3::ZERO, Brush::blocks_bullets);
        !t.hit() || t.fraction >= 0.999
    }

    /// Whether `p` is inside anything that stops bullets: a wall, a door in its current pose, or under the terrain's
    /// surface (on a face counts as inside).
    pub fn solid_at(&self, p: Vec3) -> bool {
        self.trace_filtered(p, p, Vec3::ZERO, Brush::blocks_bullets).start_solid
            || self.terrain.as_ref().and_then(|t| t.0.height_at(p)).is_some_and(|h| p.y < h)
    }

    /// Every bullet-blocking volume a ray from `origin` along `dir` (unit) passes through within `max`, sorted by
    /// where it enters (bullet penetration, [`crate::penetration`]), and where the ray meets the terrain if it does
    /// within `max` (the spans end there). A volume the ray starts inside is skipped, as [`Self::raycast`] skips it.
    /// A span reaching past the end is cut there. `stops` names the materials no bullet passes: nothing past the
    /// first of them is gathered.
    pub fn bullet_spans(
        &self,
        origin: Vec3,
        dir: Vec3,
        max: f32,
        stops: impl Fn(Phys) -> bool,
    ) -> (Vec<Span>, Option<(f32, Vec3)>) {
        self.bullet_spans_as_of(origin, dir, max, stops, NOW)
    }

    /// [`Self::bullet_spans`] as the level stood at tick `as_of`: a pane that broke on or after it is still there
    /// ([`NOW`]: every broken pane is gone).
    pub fn bullet_spans_as_of(
        &self,
        origin: Vec3,
        dir: Vec3,
        max: f32,
        stops: impl Fn(Phys) -> bool,
        as_of: u32,
    ) -> (Vec<Span>, Option<(f32, Vec3)>) {
        let panes = self.pane_view();
        let mut limit = max;
        let mut ground = None;
        if let Some(t) = &self.terrain {
            let end = origin + dir * max;
            let mut best = Trace { fraction: 1.0, end, normal: Vec3::ZERO, start_solid: false, walkable: true };
            t.clip_trace(origin, end, Vec3::ZERO, &mut best);
            if best.fraction < 1.0 {
                limit = best.fraction * max;
                ground = Some((limit, best.normal));
            }
        }
        // (span, brush order for ties); `bound`: nothing entering past it can matter (the first stopper, the ground).
        struct Found {
            spans: Vec<(Span, usize)>,
            bound: f32,
        }
        let mut found = Found { spans: Vec::new(), bound: limit };
        let n = self.brushes.len();
        let test = |i: usize, b: &Brush, found: &mut Found| {
            if !b.blocks_bullets() || panes.gone(i, as_of) {
                return;
            }
            let Some((enter, exit, enter_normal, exit_normal)) = b.ray_span(origin, dir) else { return };
            if enter < 0.0 || enter > found.bound || exit <= enter {
                return;
            }
            let phys = b.material();
            if stops(phys) {
                found.bound = found.bound.min(enter);
            }
            let brush = (i < n).then_some(i as u32);
            found.spans.push((Span { enter, exit: exit.min(limit), enter_normal, exit_normal, phys, brush }, i));
        };
        let end = origin + dir * limit;
        match self.grid(Vec3::ZERO) {
            Some(grid) => grid.visit(
                origin,
                end,
                &mut found,
                |f| if limit > 0.0 { f.bound / limit } else { 0.0 },
                |i, found| test(i, &self.brushes[i], found),
            ),
            None => self.brushes.iter().enumerate().for_each(|(i, b)| test(i, b, &mut found)),
        }
        self.each_mover(|k, b| test(n + k, b, &mut found));
        let bound = found.bound;
        let mut spans: Vec<(Span, usize)> =
            found.spans.into_iter().filter(|(s, _)| s.enter <= bound && s.enter < limit).collect();
        spans.sort_by(|a, b| a.0.enter.total_cmp(&b.0.enter).then(a.1.cmp(&b.1)));
        (spans.into_iter().map(|(s, _)| s).collect(), ground)
    }

    /// Whether `p` lies strictly inside the AABB of a brush `keep` accepts. Uses the grid on large maps (the
    /// foliage builder asks this for every leaf card).
    pub fn any_aabb_contains(&self, p: Vec3, keep: impl Fn(&Brush) -> bool) -> bool {
        let panes = self.pane_view();
        let hit = |i: usize, b: &Brush| !panes.gone(i, NOW) && keep(b) && p.cmpgt(b.min).all() && p.cmplt(b.max).all();
        match self.grid(Vec3::ZERO) {
            Some(grid) => {
                let mut found = false;
                grid.visit(p, p, &mut found, |_| 1.0, |i, found| *found |= hit(i, &self.brushes[i]));
                found
            }
            None => self.brushes.iter().enumerate().any(|(i, b)| hit(i, b)),
        }
    }

    /// True when a box (`half` extents) centred at `c` is not inside anything that blocks players.
    pub fn box_free(&self, c: Vec3, half: Vec3) -> bool {
        !self.trace_box(c, c, half).start_solid
    }

    /// The shortest move that gets a box (`half` extents, centred at `c`) out of the player-blocking brushes it
    /// is inside, if any is found: out through one face of a brush, or of two in turn (a box wedged between a
    /// floor and a lintel). A move may rise or drop at most `max_y`, so a box is never pushed up through what is
    /// above it (only out of a floor or a step it sank into) or down through the floor, and goes no further than
    /// twice the box's own half-diagonal (out of a wall, not through a building). `None` when it is free already
    /// or no such move works.
    pub fn push_out(&self, c: Vec3, half: Vec3, max_y: f32) -> Option<Vec3> {
        if self.box_free(c, half) {
            return None;
        }
        let reach = half.length() * 2.0;
        let shorter = |push: Vec3, best: Option<Vec3>| {
            push.y.abs() <= max_y
                && push.length() <= reach
                && best.is_none_or(|b: Vec3| push.length_squared() < b.length_squared())
        };
        let mut best: Option<Vec3> = None;
        let mut wedged = Vec::new();
        for p in self.face_pushes(c, half) {
            if !shorter(p, best) {
                continue;
            }
            if self.box_free(c + p, half) {
                best = Some(p);
            } else {
                wedged.push(p);
            }
        }
        for p in wedged {
            for q in self.face_pushes(c + p, half) {
                if shorter(p + q, best) && self.box_free(c + p + q, half) {
                    best = Some(p + q);
                }
            }
        }
        best
    }

    /// For every player-blocking brush the box is inside: the move out through each of its faces (just past it).
    fn face_pushes(&self, c: Vec3, half: Vec3) -> Vec<Vec3> {
        let mut out = Vec::new();
        let (lo, hi) = (c - half, c + half);
        let panes = self.pane_view();
        let test = |i: Option<usize>, b: &Brush, out: &mut Vec<Vec3>| {
            if !b.blocks_players() || b.max.cmplt(lo).any() || b.min.cmpgt(hi).any() {
                return;
            }
            if i.is_some_and(|i| panes.gone(i, NOW)) {
                return;
            }
            // The same expanded planes as the trace: inside means behind (or on) every one of them.
            let depth = |p: &Plane| c.dot(p.normal) - (p.dist + half.dot(p.normal.abs()));
            if b.planes.iter().any(|p| depth(p) > 0.0) {
                return;
            }
            out.extend(b.planes.iter().map(|p| p.normal * (-depth(p) + SKIN * 2.0)));
        };
        match self.grid(half) {
            Some(grid) => grid.visit(c, c, &mut out, |_| 1.0, |i, out| test(Some(i), &self.brushes[i], out)),
            None => self.brushes.iter().enumerate().for_each(|(i, b)| test(Some(i), b, &mut out)),
        }
        self.each_mover(|_, b| test(None, b, &mut out));
        if let Some(t) = &self.terrain {
            t.face_pushes(c, half, &mut out);
        }
        out
    }

    fn trace_filtered(&self, start: Vec3, end: Vec3, half: Vec3, keep: impl Fn(&Brush) -> bool) -> Trace {
        let mut best = Trace { fraction: 1.0, end, normal: Vec3::ZERO, start_solid: false, walkable: true };
        let lo = start.min(end) - half - Vec3::splat(SKIN);
        let hi = start.max(end) + half + Vec3::splat(SKIN);
        let panes = self.pane_view();
        let test = |i: Option<usize>, b: &Brush, best: &mut Trace| {
            if keep(b) && !b.max.cmplt(lo).any() && !b.min.cmpgt(hi).any() && !i.is_some_and(|i| panes.gone(i, NOW)) {
                clip_to_brush(b, start, end, half, best);
            }
        };
        match self.grid(half) {
            Some(grid) => {
                grid.visit(start, end, &mut best, |t| t.fraction, |i, best| test(Some(i), &self.brushes[i], best))
            }
            None => self.brushes.iter().enumerate().for_each(|(i, b)| test(Some(i), b, &mut best)),
        }
        self.each_mover(|_, b| test(None, b, &mut best));
        if let Some(t) = &self.terrain {
            t.clip_trace(start, end, half, &mut best);
        }
        if best.fraction < 1.0 {
            best.end = start + (end - start) * best.fraction;
        }
        best
    }
}

/// Quake-style trace of a box against one convex brush (planes pushed out by the box extents).
fn clip_to_brush(b: &Brush, start: Vec3, end: Vec3, half: Vec3, best: &mut Trace) {
    clip_convex(&b.planes, b.kind != BrushKind::SolidNonWalkable, start, end, half, best);
}

/// Clips a box sweep against one convex solid given as outward planes (`dot(normal, p) <= dist` inside).
/// `walkable`: whether a hit on it may count as standing ground.
pub(crate) fn clip_convex(planes: &[Plane], walkable: bool, start: Vec3, end: Vec3, half: Vec3, best: &mut Trace) {
    let mut enter = -1.0_f32;
    let mut leave = 1.0_f32;
    let mut enter_normal = Vec3::ZERO;
    let mut starts_out = false;
    let mut ends_out = false;
    for p in planes {
        // Distance the box reaches past its centre along this normal.
        let offset = half.dot(p.normal.abs());
        let dist = p.dist + offset;
        let d1 = start.dot(p.normal) - dist;
        let d2 = end.dot(p.normal) - dist;
        if d1 > 0.0 {
            starts_out = true;
        }
        if d2 > 0.0 {
            ends_out = true;
        }
        // Completely in front of a face: no hit with this brush.
        if d1 > 0.0 && (d2 >= SKIN || d2 >= d1) {
            return;
        }
        if d1 <= 0.0 && d2 <= 0.0 {
            continue;
        }
        if d1 > d2 {
            // Entering the brush.
            let f = (d1 - SKIN) / (d1 - d2);
            if f > enter {
                enter = f;
                enter_normal = p.normal;
            }
        } else {
            // Leaving.
            let f = (d1 + SKIN) / (d1 - d2);
            leave = leave.min(f);
        }
    }
    if !starts_out {
        // Started inside: report it so the mover can push out, but allow moves that get out.
        best.start_solid = true;
        if !ends_out {
            best.fraction = 0.0;
            best.normal = Vec3::ZERO;
        }
        return;
    }
    if enter < leave && enter > -1.0 && enter < best.fraction {
        best.fraction = enter.max(0.0);
        best.normal = enter_normal;
        best.walkable = walkable;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Invisible map bounds stop players only: grenades, smokes and molotovs pass them (playtest round 4: "they
    /// should only work on the players, not the nades or bullets"), while walls and glass still stop them.
    #[test]
    fn throwables_pass_player_clips_but_not_walls_or_glass() {
        let mut w = CollisionWorld::default();
        w.push(Brush::cuboid(Vec3::new(2.0, -5.0, -5.0), Vec3::new(2.5, 5.0, 5.0), BrushKind::PlayerClip));
        let (from, to) = (Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0));
        assert!(!w.trace_throwable(from, to, Vec3::splat(0.05)).hit(), "a clip lets a grenade through");
        assert!(w.trace_solid(from, to, Vec3::splat(0.05)).hit(), "a player still stops at it");
        assert!(w.raycast(from, Vec3::X, 4.0).is_none(), "and a bullet passes it");
        for kind in [BrushKind::Solid, BrushKind::SolidNonWalkable, BrushKind::BulletOnly] {
            let mut w = CollisionWorld::default();
            w.push(Brush::cuboid(Vec3::new(2.0, -5.0, -5.0), Vec3::new(2.5, 5.0, 5.0), kind));
            assert!(w.trace_throwable(from, to, Vec3::splat(0.05)).hit(), "{kind:?} stops a grenade");
        }
    }

    fn floor_world() -> CollisionWorld {
        let mut w = CollisionWorld::default();
        w.push(Brush::cuboid(Vec3::new(-50.0, -1.0, -50.0), Vec3::new(50.0, 0.0, 50.0), BrushKind::Solid));
        w.push(Brush::cuboid(Vec3::new(2.0, 0.0, -5.0), Vec3::new(3.0, 3.0, 5.0), BrushKind::Solid));
        w
    }

    #[test]
    fn falls_onto_floor() {
        let w = floor_world();
        let half = Vec3::new(0.32, 0.9, 0.32);
        let t = w.trace_box(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -5.0, 0.0), half);
        assert!(t.hit());
        assert!((t.end.y - 0.9).abs() < 0.01, "{:?}", t.end);
        assert_eq!(t.normal, Vec3::Y);
    }

    #[test]
    fn stops_at_wall() {
        let w = floor_world();
        let half = Vec3::new(0.32, 0.9, 0.32);
        let t = w.trace_box(Vec3::new(0.0, 1.0, 0.0), Vec3::new(5.0, 1.0, 0.0), half);
        assert!(t.hit());
        assert!((t.end.x - (2.0 - 0.32)).abs() < 0.01, "{:?}", t.end);
        assert_eq!(t.normal, Vec3::NEG_X);
    }

    #[test]
    fn misses_when_clear() {
        let w = floor_world();
        let t = w.trace_box(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, -10.0), Vec3::new(0.3, 0.9, 0.3));
        assert!(!t.hit());
    }

    #[test]
    fn ramp_surface_height() {
        let mut w = CollisionWorld::default();
        // rises 2 m over 6 m toward -Z
        w.push(Brush::ramp(Vec3::new(-5.0, 0.0, -6.0), Vec3::new(5.0, 2.0, 0.0), Vec3::NEG_Z, BrushKind::Solid));
        let t = w.trace_box(Vec3::new(0.0, 5.0, -3.0), Vec3::new(0.0, -1.0, -3.0), Vec3::ZERO);
        assert!((t.end.y - 1.0).abs() < 0.01, "{:?}", t.end);
        assert!(t.normal.y > 0.9 && t.normal.z > 0.0, "slope faces the low (+Z) side");
    }

    #[test]
    fn raycast_and_los() {
        let w = floor_world();
        let (d, n) = w.raycast(Vec3::new(0.0, 1.0, 0.0), Vec3::X, 100.0).unwrap();
        assert!((d - 2.0).abs() < 0.01);
        assert_eq!(n, Vec3::NEG_X);
        assert!(!w.line_of_sight(Vec3::new(0.0, 1.0, 0.0), Vec3::new(10.0, 1.0, 0.0)));
        assert!(w.line_of_sight(Vec3::new(0.0, 4.0, 0.0), Vec3::new(10.0, 4.0, 0.0)));
    }

    /// Out of a floor it sank into: up. Wedged between a floor and a lintel: out sideways, the nearer way, never
    /// up through the lintel. Free already: no move.
    #[test]
    fn push_out_takes_the_shortest_way_but_never_up_through_a_ceiling() {
        let mut w = floor_world();
        let half = Vec3::new(0.32, 0.625, 0.32);
        assert_eq!(w.push_out(Vec3::new(0.0, 0.7, 0.0), half, 0.3), None, "free");
        let sunk = w.push_out(Vec3::new(0.0, 0.6, 0.0), half, 0.3).unwrap();
        assert!(sunk.x == 0.0 && sunk.z == 0.0 && (sunk.y - 0.025).abs() < 0.01, "{sunk}");
        // A thin lintel, 1.1..1.3 m, its south face at z 0.2: the head (1.25 m) is in it.
        w.push(Brush::cuboid(Vec3::new(-5.0, 1.1, -0.5), Vec3::new(1.5, 1.3, 0.2), BrushKind::Solid));
        let c = Vec3::new(0.0, 0.625 + SKIN, 0.0);
        let out = w.push_out(c, half, 0.3).unwrap();
        assert!(out.y <= 0.0 && (out.z - (0.2 + 0.32)).abs() < 0.01 && out.x == 0.0, "{out}");
        assert!(w.box_free(c + out, half));
        // Nothing within reach but up through it: no move at all.
        assert_eq!(w.push_out(c, half, 0.3).map(|p| p.y > 0.3), Some(false));
        let mut boxed = CollisionWorld::default();
        boxed.push(Brush::cuboid(Vec3::new(-50.0, 1.1, -50.0), Vec3::new(50.0, 1.3, 50.0), BrushKind::Solid));
        boxed.push(Brush::cuboid(Vec3::new(-50.0, -1.0, -50.0), Vec3::new(50.0, 0.0, 50.0), BrushKind::Solid));
        assert_eq!(boxed.push_out(c, half, 0.3), None, "only through the slab, the floor or far away");
    }

    #[test]
    fn player_clip_does_not_stop_bullets() {
        let mut w = CollisionWorld::default();
        w.push(Brush::cuboid(Vec3::new(1.0, 0.0, -1.0), Vec3::new(2.0, 3.0, 1.0), BrushKind::PlayerClip));
        assert!(w.raycast(Vec3::new(0.0, 1.0, 0.0), Vec3::X, 10.0).is_none());
        assert!(w.trace_box(Vec3::new(0.0, 1.0, 0.0), Vec3::new(5.0, 1.0, 0.0), Vec3::splat(0.3)).hit());
    }
}
