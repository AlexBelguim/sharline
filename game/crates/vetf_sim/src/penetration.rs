//! Bullet penetration by material (DESIGN_DELTAS 69; DIRECTION_LOG 18 and 21; `art/briefs/MAP_MATERIALS_SPEC.md`).
//!
//! Every collision volume is made of a physical material ([`Phys`], the `phys` the art exports). A bullet carries a
//! penetration power ([`Round`]: its calibre's, scaled by its ammo type and tier) and flies on through what it can pay
//! for. Each surface it crosses costs `surface + per_m x metres inside it` (the thickness is measured along the ray,
//! from where it enters to where it leaves) and cuts its damage by the material's `exit_mult` (and `loss_per_m` per
//! metre). AP rounds have more power and lose less (`Round::loss` scales the loss). The bullet stops at a material
//! that stops everything (concrete, brick, a house's outer wall, heavy metal, the ground), inside a material where its
//! power runs out, or at the surface past `max_surfaces`. Volumes that touch or overlap along the ray (a wall built of
//! several pieces) are one surface. The shield is not a surface: it keeps its own rules (`combat`).
//!
//! The host re-traces every claimed hit with the same rules and the same collision (`hitbox::validate_claim`), so a
//! client cannot claim a hit through something its bullet could not pass, and the damage multiplier is the host's.
//! Numbers: `assets/data/penetration.ron`.

use crate::data::{AmmoChoice, AmmoFile, AmmoKind, Ballistics, WeaponsFile};
use crate::movement::collision::{CollisionWorld, Look, Span};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A physical material: what a surface is made of, not how it looks (`art/briefs/MAP_MATERIALS_SPEC.md`, the ids
/// `collision.json` volumes carry).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phys {
    Glass,
    /// Pressure glass (Lantern Reef's windows, domes and tubes; DESIGN_DELTAS 106): it cracks and holes but never
    /// falls out, and stops the lighter rounds.
    GlassTough,
    WoodThin,
    WoodThick,
    SheetMetal,
    MetalHeavy,
    Drywall,
    Concrete,
    Brick,
    Cladding,
    FoliageThin,
    FoliageDense,
    Fabric,
    Plastic,
    Soil,
    Grass,
    Gravel,
    Sand,
    Asphalt,
    Paving,
    Water,
    /// Packed snow (the fjord range, DIRECTION_LOG 36).
    Snow,
    /// Ice.
    Ice,
}

impl Phys {
    pub const ALL: [Phys; 23] = [
        Phys::Glass,
        Phys::GlassTough,
        Phys::WoodThin,
        Phys::WoodThick,
        Phys::SheetMetal,
        Phys::MetalHeavy,
        Phys::Drywall,
        Phys::Concrete,
        Phys::Brick,
        Phys::Cladding,
        Phys::FoliageThin,
        Phys::FoliageDense,
        Phys::Fabric,
        Phys::Plastic,
        Phys::Soil,
        Phys::Grass,
        Phys::Gravel,
        Phys::Sand,
        Phys::Asphalt,
        Phys::Paving,
        Phys::Water,
        Phys::Snow,
        Phys::Ice,
    ];

    /// The id the art and `collision.json` use.
    pub fn id(self) -> &'static str {
        match self {
            Phys::Glass => "glass",
            Phys::GlassTough => "glass_tough",
            Phys::WoodThin => "wood_thin",
            Phys::WoodThick => "wood_thick",
            Phys::SheetMetal => "sheet_metal",
            Phys::MetalHeavy => "metal_heavy",
            Phys::Drywall => "drywall",
            Phys::Concrete => "concrete",
            Phys::Brick => "brick",
            Phys::Cladding => "cladding",
            Phys::FoliageThin => "foliage_thin",
            Phys::FoliageDense => "foliage_dense",
            Phys::Fabric => "fabric",
            Phys::Plastic => "plastic",
            Phys::Soil => "soil",
            Phys::Grass => "grass",
            Phys::Gravel => "gravel",
            Phys::Sand => "sand",
            Phys::Asphalt => "asphalt",
            Phys::Paving => "paving",
            Phys::Water => "water",
            Phys::Snow => "snow",
            Phys::Ice => "ice",
        }
    }

    pub fn from_id(id: &str) -> Option<Phys> {
        Phys::ALL.into_iter().find(|p| p.id() == id)
    }

    /// The material of a brush that has no authored one (the maps built in code): glass, hedges, fences, water and
    /// metal are what they look like; everything else (floors, walls, roofs, props, the ground) stops bullets as
    /// before penetration.
    pub fn for_look(look: Look) -> Phys {
        match look {
            Look::Glass => Phys::Glass,
            Look::Hedge => Phys::FoliageDense,
            Look::Fence => Phys::WoodThin,
            Look::Water => Phys::Water,
            Look::Vehicle
            | Look::Metal
            | Look::Target
            | Look::ContainerRed
            | Look::ContainerBlue
            | Look::ContainerTeal
            | Look::ContainerOrange => Phys::MetalHeavy,
            Look::Ground => Phys::Soil,
            Look::Snow => Phys::Snow,
            Look::Gravel => Phys::Gravel,
            Look::Ice => Phys::Ice,
            Look::Rock => Phys::Concrete,
            Look::Asphalt => Phys::Asphalt,
            Look::Paving => Phys::Paving,
            Look::CladSage | Look::CladClay => Phys::Cladding,
            Look::Floor
            | Look::Wall
            | Look::Roof
            | Look::Trim
            | Look::Prop
            | Look::Concrete
            | Look::TeamA
            | Look::TeamB
            | Look::Accent
            | Look::Invisible => Phys::Concrete,
        }
    }
}

/// How a material treats a bullet. Omitted fields: passes for free, no loss.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MaterialSpec {
    /// No bullet passes it, whatever its power.
    pub stops: bool,
    /// Power it costs to break the surface (once per surface).
    pub surface: f32,
    /// Power it costs per metre travelled inside it.
    pub per_m: f32,
    /// Damage kept after crossing it (1 = no loss), before the round's `loss` scaling.
    pub exit_mult: f32,
    /// Extra damage lost per metre inside it (a thick bush loses more than its corner).
    pub loss_per_m: f32,
}

impl Default for MaterialSpec {
    fn default() -> Self {
        Self { stops: false, surface: 0.0, per_m: 0.0, exit_mult: 1.0, loss_per_m: 0.0 }
    }
}

impl MaterialSpec {
    /// What a material missing from the table does: stop the bullet.
    pub const STOP: MaterialSpec =
        MaterialSpec { stops: true, surface: 0.0, per_m: 0.0, exit_mult: 1.0, loss_per_m: 0.0 };
}

/// A calibre's penetration power with standard ammo.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CaliberSpec {
    pub power: f32,
}

/// An ammo type and tier's change to its calibre's penetration. Omitted fields: 1.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoundMods {
    /// Multiplies the calibre's power.
    pub power_mult: f32,
    /// Multiplies the damage each material takes off (AP: under 1, it loses less).
    pub loss_mult: f32,
}

impl Default for RoundMods {
    fn default() -> Self {
        Self { power_mult: 1.0, loss_mult: 1.0 }
    }
}

/// `assets/data/penetration.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PenetrationFile {
    /// The most surfaces a bullet passes; it stops at the next one.
    pub max_surfaces: u8,
    /// Volumes closer than this along a ray are one surface (a wall of overlapping pieces, a pane in its frame).
    pub join_gap_m: f32,
    /// The host takes a claimed hit up to this far past where its own re-trace says the bullet stopped (float
    /// noise between the client's and the host's trace, never a wall's worth).
    pub claim_slack_m: f32,
    /// Every material's rules.
    pub materials: BTreeMap<Phys, MaterialSpec>,
    /// Calibre id -> its power with standard ammo.
    pub calibers: BTreeMap<String, CaliberSpec>,
    /// Weapon id -> the calibre it fires. Every gun that fires bullets has one; a launcher none.
    pub guns: BTreeMap<String, String>,
    /// Each ammo type's changes, per tier (as many as `ammo.ron` gives the type).
    pub ammo: BTreeMap<AmmoKind, Vec<RoundMods>>,
}

/// What a bullet brings to a wall: its penetration power and how much of each material's damage loss it suffers
/// (1 = all of it).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Round {
    pub power: f32,
    pub loss: f32,
}

impl Round {
    /// A bullet that passes nothing that costs power.
    pub const NONE: Round = Round { power: 0.0, loss: 1.0 };
}

impl Default for Round {
    fn default() -> Self {
        Round::NONE
    }
}

/// One surface a bullet went through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    /// Where it entered and left (distances along the ray); `exit` is the trace's end when it ended inside.
    pub enter: f32,
    pub exit: f32,
    pub enter_normal: Vec3,
    pub exit_normal: Vec3,
    /// The surface's hardest material (the most power per metre).
    pub phys: Phys,
    /// The damage it left (1 = nothing lost).
    pub damage: f32,
}

/// A bullet's flight through the level ([`PenetrationFile::trace`]).
#[derive(Debug, Clone, PartialEq)]
pub struct PenTrace {
    /// Where its flight ends along the ray: inside the material that stopped it, at the ground, or at the trace's
    /// length. A body up to here can be hit.
    pub end: f32,
    /// The face where it stopped (its hole: the entry of the surface that stopped it, or the ground) and that face's
    /// normal; `None` when it flew the whole length.
    pub stop: Option<(f32, Vec3)>,
    /// The surfaces it went through, in order.
    pub through: Vec<Crossing>,
    /// The damage left after them all (1 = nothing lost).
    pub damage: f32,
    /// The static brushes it struck (went into or stopped on the face of) and how far along the ray it reached each:
    /// the panes it shatters (DESIGN_DELTAS 106) are those its flight reached before it ended on a body.
    pub struck: Vec<(u32, f32)>,
}

impl PenTrace {
    /// Whether the bullet is still flying `d` along the ray.
    pub fn alive_at(&self, d: f32) -> bool {
        d <= self.end
    }

    /// Whether it went through anything (a hit "through the wall").
    pub fn through_wall(&self) -> bool {
        !self.through.is_empty()
    }
}

/// A mark a shot leaves on a surface ([`PenetrationFile::marks`]): its hole where it went in or came out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    pub point: Vec3,
    /// Out of the face (towards the shooter for an entry, away from them for an exit).
    pub normal: Vec3,
    /// The far side of a surface the bullet went through.
    pub exit: bool,
}

/// Touching or overlapping spans along a ray: one surface.
#[derive(Debug, Clone, PartialEq)]
struct Run {
    start: f32,
    end: f32,
    enter_normal: Vec3,
    exit_normal: Vec3,
    members: std::ops::Range<usize>,
}

/// Group sorted spans into surfaces: a span entering within `gap` of where the ones before it end joins them.
fn runs(spans: &[Span], gap: f32) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for (i, s) in spans.iter().enumerate() {
        match out.last_mut() {
            Some(r) if s.enter <= r.end + gap => {
                if s.exit > r.end {
                    r.end = s.exit;
                    r.exit_normal = s.exit_normal;
                }
                r.members.end = i + 1;
            }
            _ => out.push(Run {
                start: s.enter,
                end: s.exit,
                enter_normal: s.enter_normal,
                exit_normal: s.exit_normal,
                members: i..i + 1,
            }),
        }
    }
    out
}

impl PenetrationFile {
    pub fn material(&self, p: Phys) -> MaterialSpec {
        self.materials.get(&p).copied().unwrap_or(MaterialSpec::STOP)
    }

    /// The round a gun fires with an ammo choice: its calibre's power scaled by the ammo's tier. A gun without a
    /// calibre (a launcher) passes nothing.
    pub fn round(&self, gun: &str, ammo: AmmoChoice) -> Round {
        let power = self.guns.get(gun).and_then(|c| self.calibers.get(c)).map_or(0.0, |c| c.power);
        let mods = self
            .ammo
            .get(&ammo.kind)
            .and_then(|tiers| tiers.get((ammo.tier as usize).saturating_sub(1)))
            .copied()
            .unwrap_or_default();
        Round { power: power * mods.power_mult, loss: mods.loss_mult }
    }

    /// A bullet's flight from `origin` along `dir` (unit), at most `max` metres: what it went through, where it
    /// ended and the damage it kept. Deterministic: the host re-traces a claim with exactly this. Then the map's water
    /// along the flight (`CollisionWorld::water_along`, [`crate::map_env::WaterRay`]): the bullet loses its share a
    /// metre of water and stops after the map's limit of it (no face: it peters out).
    pub fn trace(&self, world: &CollisionWorld, origin: Vec3, dir: Vec3, max: f32, round: Round) -> PenTrace {
        self.trace_as_of(world, origin, dir, max, round, crate::movement::collision::NOW)
    }

    /// [`Self::trace`] through the level as it stood at tick `as_of`: a glass pane that broke on or after it is still
    /// there and costs what glass costs (the host's re-trace of a shot fired on `as_of`, the one that broke it included:
    /// DESIGN_DELTAS 106).
    pub fn trace_as_of(
        &self,
        world: &CollisionWorld,
        origin: Vec3,
        dir: Vec3,
        max: f32,
        round: Round,
        as_of: u32,
    ) -> PenTrace {
        let mut out = self.trace_solid(world, origin, dir, max, round, as_of);
        if let Some(water) = world.water_along(origin, dir, out.end) {
            let (stop, left) = water.effect(out.end);
            if let Some(at) = stop {
                out.end = at;
                out.stop = None;
                out.through.retain(|c| c.enter < at);
                out.struck.retain(|s| s.1 < at);
                out.damage = out.through.iter().map(|c| c.damage).product();
            }
            out.damage *= left;
        }
        out
    }

    /// [`Self::trace`] through the level's solids alone.
    fn trace_solid(
        &self,
        world: &CollisionWorld,
        origin: Vec3,
        dir: Vec3,
        max: f32,
        round: Round,
        as_of: u32,
    ) -> PenTrace {
        let (spans, ground) = world.bullet_spans_as_of(origin, dir, max, |p| self.material(p).stops, as_of);
        let mut out = PenTrace {
            end: ground.map_or(max, |g| g.0),
            stop: ground,
            through: Vec::new(),
            damage: 1.0,
            struck: Vec::new(),
        };
        let mut power = round.power;
        for (k, run) in runs(&spans, self.join_gap_m).into_iter().enumerate() {
            let members = &spans[run.members.clone()];
            // What it reaches of this surface: the pieces entered before where it ends inside (or at the face).
            let struck = |out: &mut PenTrace| {
                let reach = out.end.min(run.end);
                out.struck.extend(
                    members.iter().filter(|s| s.enter <= reach + 1e-4).filter_map(|s| Some((s.brush?, s.enter))),
                );
            };
            let face = Some((run.start, run.enter_normal));
            let stop = |end: f32, out: &mut PenTrace| {
                out.end = end;
                out.stop = face;
            };
            if k >= self.max_surfaces as usize {
                stop(run.start, &mut out);
                struck(&mut out);
                return out;
            }
            let surface = members.iter().map(|s| self.material(s.phys).surface).fold(0.0, f32::max);
            if power < surface {
                stop(run.start, &mut out);
                struck(&mut out);
                return out;
            }
            power -= surface;
            let mut loss = members.iter().map(|s| 1.0 - self.material(s.phys).exit_mult).fold(0.0, f32::max);
            let mut hardest: Option<(Phys, MaterialSpec)> = None;
            // Walk the surface piece by piece; where pieces overlap, the hardest one there counts.
            let mut cuts: Vec<f32> = members.iter().flat_map(|s| [s.enter, s.exit]).collect();
            cuts.sort_by(f32::total_cmp);
            cuts.dedup();
            for w in cuts.windows(2) {
                let (a, b) = (w[0], w[1]);
                let mid = 0.5 * (a + b);
                let here = members
                    .iter()
                    .filter(|s| s.enter <= mid && s.exit >= mid)
                    .map(|s| (s.phys, self.material(s.phys)))
                    .max_by(|x, y| x.1.stops.cmp(&y.1.stops).then(x.1.per_m.total_cmp(&y.1.per_m)));
                let Some((phys, m)) = here else { continue };
                if m.stops {
                    stop(a, &mut out);
                    struck(&mut out);
                    return out;
                }
                let cost = m.per_m * (b - a);
                if cost > power {
                    stop(a + power / m.per_m, &mut out);
                    struck(&mut out);
                    return out;
                }
                power -= cost;
                loss += m.loss_per_m * (b - a);
                if hardest.is_none_or(|h| m.per_m > h.1.per_m) {
                    hardest = Some((phys, m));
                }
            }
            struck(&mut out);
            let damage = (1.0 - loss * round.loss).clamp(0.0, 1.0);
            out.damage *= damage;
            out.through.push(Crossing {
                enter: run.start,
                exit: run.end,
                enter_normal: run.enter_normal,
                exit_normal: run.exit_normal,
                phys: hardest.map_or(members[0].phys, |h| h.0),
                damage,
            });
        }
        out
    }

    /// The holes a shot left on the way to `end` (where its tracer ends, as the host reported it): an entry and an
    /// exit hole for every surface it went through, and the hole where it stopped if it stopped on a surface (within
    /// 5 cm of `end`). Geometry only, so any client draws them from the shot's two ends, whatever the round.
    pub fn marks(&self, world: &CollisionWorld, origin: Vec3, dir: Vec3, end: f32) -> Vec<Mark> {
        const TOL: f32 = 0.05;
        let (spans, ground) = world.bullet_spans(origin, dir, end + 2.0 * TOL, |_| false);
        let at = |t: f32, normal: Vec3, exit: bool| Mark { point: origin + dir * t, normal, exit };
        let mut out = Vec::new();
        for run in runs(&spans, self.join_gap_m) {
            if run.start >= end - TOL {
                if run.start <= end + TOL {
                    out.push(at(run.start, run.enter_normal, false));
                }
                return out;
            }
            out.push(at(run.start, run.enter_normal, false));
            if run.end > end + 1e-3 {
                // It ended inside this one (a body in a bush).
                return out;
            }
            out.push(at(run.end, run.exit_normal, true));
        }
        if let Some((t, normal)) = ground
            && (t - end).abs() <= TOL
        {
            out.push(at(t, normal, false));
        }
        out
    }

    /// What is wrong with the table, if anything: every material has a row with sane numbers, every gun that fires
    /// bullets has a calibre, and every ammo type has a change for each of its tiers.
    pub fn problem(&self, weapons: &WeaponsFile, ammo: &AmmoFile) -> Option<String> {
        if self.max_surfaces == 0 {
            return Some("penetration: max_surfaces must be at least 1".into());
        }
        let sane = |x: f32| x.is_finite() && x >= 0.0;
        if !sane(self.join_gap_m) || !sane(self.claim_slack_m) || self.claim_slack_m > 0.5 {
            return Some("penetration: join_gap_m and claim_slack_m (at most 0.5 m) must be distances".into());
        }
        for p in Phys::ALL {
            let Some(m) = self.materials.get(&p) else {
                return Some(format!("penetration: no row for the material {}", p.id()));
            };
            let numbers = sane(m.surface) && sane(m.per_m) && sane(m.loss_per_m);
            if !numbers || !(0.0..=1.0).contains(&m.exit_mult) {
                return Some(format!("penetration: {}: costs and losses >= 0, exit_mult within 0..1", p.id()));
            }
            if !m.stops && m.per_m <= 0.0 {
                return Some(format!("penetration: {}: a material bullets pass costs power per metre", p.id()));
            }
        }
        if let Some((id, c)) = self.calibers.iter().find(|(_, c)| !(c.power.is_finite() && c.power > 0.0)) {
            return Some(format!("penetration: calibre {id}: power {} must be positive", c.power));
        }
        for w in &weapons.weapons {
            let caliber = self.guns.get(&w.id);
            match (w.ballistics, caliber) {
                (Ballistics::Grenade, _) => {}
                (_, None) => return Some(format!("penetration: {} fires bullets but has no calibre", w.id)),
                (_, Some(c)) if !self.calibers.contains_key(c) => {
                    return Some(format!("penetration: {} fires an unknown calibre {c}", w.id));
                }
                _ => {}
            }
        }
        if let Some(gun) = self.guns.keys().find(|g| !weapons.weapons.iter().any(|w| &w.id == *g)) {
            return Some(format!("penetration: guns names an unknown weapon {gun}"));
        }
        for (kind, ty) in &ammo.types {
            let Some(tiers) = self.ammo.get(kind) else {
                return Some(format!("penetration: no ammo row for {kind:?}"));
            };
            if tiers.len() != ty.tiers.len() {
                return Some(format!("penetration: {kind:?} needs {} tiers like ammo.ron", ty.tiers.len()));
            }
            if tiers.iter().any(|t| !(sane(t.power_mult) && sane(t.loss_mult))) {
                return Some(format!("penetration: {kind:?}: power_mult and loss_mult must be >= 0"));
            }
        }
        None
    }
}

#[cfg(test)]
#[path = "penetration_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "glass_tests.rs"]
mod glass_tests;
