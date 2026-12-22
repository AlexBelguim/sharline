//! The drop (DIRECTION_LOG 40): every player picks a landing spot on the map, and a pod brings their frame down from
//! the ship (`design/LORE.md`). Pods land on open ground only: not in water, not on or under a roof, not under a
//! tree's canopy, not on a steep slope, with room around them. Picks that fall too close together are spread apart.
//!
//! - [`landing_at`]: whether a pod can land at a point of the map, and the ground it lands on;
//! - [`place_pods`]: every player's landing from their picks (the nearest good spot to each pick, in order, keeping
//!   the spacing; a random open spot for whoever picked none);
//! - [`PodFall`]: the pod's fall from the sky, the same on the host and every client.

use super::{DropSpec, LandingRules};
use crate::movement::collision::CollisionWorld;
use crate::rng::SplitMix;
use crate::royale::circle::Area;
use glam::{Vec2, Vec3};

/// Whether a pod can land at `p` (map plane: Bevy x, z), and if so the point on the ground it lands on. `water` says
/// whether a ground point is in water (the river). The ground is the terrain: a spot whose first surface from above
/// is anything else (a roof, a deck, a car, a canopy) is refused, and so is one without terrain.
pub fn landing_at(world: &CollisionWorld, water: &dyn Fn(Vec3) -> bool, rules: &LandingRules, p: Vec2) -> Option<Vec3> {
    let terrain = world.terrain.as_ref()?;
    let probe = Vec3::new(p.x, 0.0, p.y);
    let y = terrain.height_at(probe)?;
    let ground = Vec3::new(p.x, y, p.y);
    if water(ground) {
        return None;
    }
    let n = terrain.normal_at(probe)?;
    if n.y < rules.max_slope_deg.to_radians().cos() {
        return None;
    }
    let r = rules.pod_radius_m;
    // The pod's square footprint over a slope: its uphill corner stands this much higher than its middle.
    let rise = r * std::f32::consts::SQRT_2 * (1.0 - n.y * n.y).sqrt() / n.y.max(0.2);
    let top = y + rules.open_sky_m;
    let base = y + rise + 0.15;
    // Open sky: nothing that stops a falling pod (a player) or a bullet (a canopy, a wire) above the footprint.
    let thin = Vec3::new(r, 0.05, r);
    if world.trace_box(Vec3::new(p.x, top, p.y), Vec3::new(p.x, base, p.y), thin).hit() {
        return None;
    }
    let corners = [Vec2::ZERO, Vec2::new(r, 0.0), Vec2::new(-r, 0.0), Vec2::new(0.0, r), Vec2::new(0.0, -r)];
    for c in corners {
        let from = Vec3::new(p.x + c.x, top, p.y + c.y);
        if world.raycast(from, Vec3::NEG_Y, top - base).is_some() {
            return None;
        }
    }
    // Room for the pod itself.
    let half = Vec3::new(r, rules.pod_height_m * 0.5, r);
    if !world.box_free(Vec3::new(p.x, base + half.y, p.y), half) {
        return None;
    }
    Some(ground)
}

/// Landfall Valley's land cover at a point (its class name: `meadow`, `forest`, `road_bed`, `riverbed`, ...; the
/// terrain's cover grid, `terrain.json` `classes`). Off the grid: none.
pub fn cover_at(map: &crate::maps::extraction::ExtractionMap, p: Vec3) -> Option<&str> {
    let h = &map.terrain_header;
    let (x, y) = ((p.x - h.origin[0]) / h.cell_m, (-p.z - h.origin[1]) / h.cell_m);
    if x < 0.0 || y < 0.0 {
        return None;
    }
    let (i, j) = (x as usize, y as usize);
    if i + 1 >= h.nx || j + 1 >= h.ny {
        return None;
    }
    let cover = map.cover.get(j * (h.nx - 1) + i)?;
    h.class(*cover).map(|c| c.name.as_str())
}

/// Landfall Valley's water at a ground point: the river's bed and its riprap (land-cover classes `riverbed` and
/// `riprap`). Off the cover grid: no water.
pub fn river_at(map: &crate::maps::extraction::ExtractionMap, p: Vec3) -> bool {
    matches!(cover_at(map, p), Some("riverbed" | "riprap"))
}

/// The playable area of Landfall Valley on the map plane (its terrain header's playable rect, design metres, in
/// Bevy x, z).
pub fn extraction_area(map: &crate::maps::extraction::ExtractionMap) -> Area {
    let r = map.terrain_header.playable;
    Area::new(Vec2::new(r[0], -r[1]), Vec2::new(r[2], -r[3]))
}

/// A player's landing pick: their id and the spot they clicked (none: anywhere).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pick {
    pub id: u64,
    pub at: Option<Vec2>,
}

/// Every player's landing: for each pick in order, the nearest spot to it that `land` accepts (it returns the ground
/// point there), inside `area` less the edge margin and at least `min_spacing_m` from every pod placed before; whoever
/// picked nothing gets a random such spot. The search runs out in rings `search_step_m` apart to `search_radius_m`, each
/// ring's starting angle drawn from `seed`; past that a random spot of the area. A player for whom nothing at all is
/// found is left out (the caller drops them where it can).
pub fn place_pods(
    picks: &[Pick],
    area: &Area,
    rules: &LandingRules,
    seed: u64,
    land: &dyn Fn(Vec2) -> Option<Vec3>,
) -> Vec<(u64, Vec3)> {
    let inner = area.inset(rules.edge_margin_m);
    let mut placed: Vec<(u64, Vec3)> = Vec::with_capacity(picks.len());
    for pick in picks {
        let mut rng = SplitMix::from_parts(&[seed, pick.id, 0x504f_4453]);
        let spaced = |q: Vec2, placed: &[(u64, Vec3)]| {
            placed.iter().all(|(_, o)| Vec2::new(o.x, o.z).distance(q) >= rules.min_spacing_m)
        };
        let try_at =
            |q: Vec2, placed: &[(u64, Vec3)]| (inner.contains(q) && spaced(q, placed)).then(|| land(q)).flatten();
        let mut found = None;
        if let Some(at) = pick.at {
            let target = inner.clamp(at);
            let rings = (rules.search_radius_m / rules.search_step_m).floor() as u32;
            'rings: for k in 0..=rings {
                let radius = k as f32 * rules.search_step_m;
                let n = if k == 0 { 1 } else { (std::f32::consts::TAU * radius / rules.search_step_m).ceil() as u32 };
                let start = rng.next_f32() * std::f32::consts::TAU;
                for i in 0..n {
                    let a = start + i as f32 / n as f32 * std::f32::consts::TAU;
                    if let Some(g) = try_at(target + Vec2::new(a.cos(), a.sin()) * radius, &placed) {
                        found = Some(g);
                        break 'rings;
                    }
                }
            }
        }
        if found.is_none() {
            for _ in 0..400 {
                if let Some(g) = try_at(inner.random(&mut rng), &placed) {
                    found = Some(g);
                    break;
                }
            }
        }
        if let Some(g) = found {
            placed.push((pick.id, g));
        }
    }
    placed
}

/// The pod's fall: from `start_height_m` above its landing spot at a constant speed, then braking evenly over the last
/// `brake_height_m` to hit at `impact_speed_mps`, all in `fall_s`. It comes in on a slant from the ship's side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PodFall {
    height: f32,
    brake: f32,
    /// The cruise speed (m/s) and the impact speed.
    cruise: f32,
    impact: f32,
    /// Seconds at cruise, then braking.
    cruise_s: f32,
    brake_s: f32,
    slant: f32,
    /// The horizontal direction (map plane) the pod comes in from, unit.
    from: Vec2,
}

impl PodFall {
    /// The fall for `d`, or `None` when the pod cannot cover the height in `fall_s` while braking (it would have to
    /// cruise slower than it lands).
    pub fn new(d: &DropSpec) -> Option<Self> {
        let (h, hb, vi, t) = (d.start_height_m, d.brake_height_m, d.impact_speed_mps.max(0.0), d.fall_s);
        if !(h > hb && hb > 0.0 && t > 0.0) {
            return None;
        }
        let total = |v: f32| (h - hb) / v + 2.0 * hb / (v + vi);
        // Slower cruise, longer fall: the slowest that still brakes (v = vi) is the longest fall.
        let slowest = vi.max(1e-3);
        if total(slowest) < t {
            return None;
        }
        let (mut lo, mut hi) = (slowest, 1.0e5_f32);
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if total(mid) > t { lo = mid } else { hi = mid }
        }
        let v = 0.5 * (lo + hi);
        // Compass bearing: 0 north (-z), 90 east (+x).
        let b = d.from_deg.to_radians();
        Some(Self {
            height: h,
            brake: hb,
            cruise: v,
            impact: vi,
            cruise_s: (h - hb) / v,
            brake_s: 2.0 * hb / (v + vi),
            slant: d.slant_m.max(0.0),
            from: Vec2::new(b.sin(), -b.cos()),
        })
    }

    /// Seconds from the launch to the impact.
    pub fn fall_s(&self) -> f32 {
        self.cruise_s + self.brake_s
    }

    /// Height over the landing spot `t` seconds after the launch (0 from the impact on).
    pub fn height(&self, t: f32) -> f32 {
        if t <= 0.0 {
            return self.height;
        }
        if t < self.cruise_s {
            return self.height - self.cruise * t;
        }
        let u = (t - self.cruise_s).min(self.brake_s);
        let decel = (self.cruise - self.impact) / self.brake_s.max(1e-6);
        (self.brake - (self.cruise * u - 0.5 * decel * u * u)).max(0.0)
    }

    /// Falling speed (m/s) at `t` (0 after the impact).
    pub fn speed(&self, t: f32) -> f32 {
        if t < 0.0 || t >= self.fall_s() {
            return 0.0;
        }
        if t < self.cruise_s {
            return self.cruise;
        }
        let u = t - self.cruise_s;
        self.cruise - (self.cruise - self.impact) / self.brake_s.max(1e-6) * u
    }

    /// The retro thrusters are firing.
    pub fn braking(&self, t: f32) -> bool {
        t >= self.cruise_s && t < self.fall_s()
    }

    /// Where the pod is `t` seconds after the launch, for a pod landing at `landing`: on the straight slant line in
    /// from the ship's side, its height off [`Self::height`].
    pub fn position(&self, landing: Vec3, t: f32) -> Vec3 {
        let h = self.height(t);
        let across = self.from * self.slant * (h / self.height);
        landing + Vec3::new(across.x, h, across.y)
    }

    pub fn door_dir(&self) -> Vec3 {
        Vec3::new(self.from.x, 0.0, self.from.y)
    }

    /// The direction the pod travels (unit), for its nose.
    pub fn heading(&self) -> Vec3 {
        Vec3::new(-self.from.x * self.slant, -self.height, -self.from.y * self.slant).normalize_or(Vec3::NEG_Y)
    }
}

/// Octagonal heat shield and hull. Keep the step-out and swinging hatch clear.
pub fn pod_solids(at: Vec3, front: Vec3) -> [crate::movement::collision::Brush; 2] {
    use crate::kit::solids::mission_m::{POD_BODY_R, POD_H, POD_R, POD_SHIELD_H};
    use crate::movement::collision::{Brush, BrushKind, Plane};
    let section = |r: f32, bottom: f32, top: f32| {
        let mut b = Brush::cuboid(at + Vec3::new(-r, bottom, -r), at + Vec3::new(r, top, r), BrushKind::Solid);
        b.planes.retain(|p| p.normal.y != 0.0);
        for k in 0..8 {
            let normal = glam::Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_4) * front;
            b.planes.push(Plane { normal, dist: at.dot(normal) + r * std::f32::consts::FRAC_PI_8.cos() });
        }
        b
    };
    [section(POD_R, 0.0, POD_SHIELD_H), section(POD_BODY_R, POD_SHIELD_H, POD_H)]
}

#[test]
fn landed_pod_blocks_movement_and_clears_on_reset() {
    let w = CollisionWorld::default();
    let at = Vec3::new(22.0, 3.0, -17.0);
    let front = Vec3::new(0.6, 0.0, -0.8);
    let mid = at + Vec3::Y;
    let exit = mid + front * 1.6;
    let half = Vec3::new(0.32, 0.9, 0.32);
    w.set_pods(pod_solids(at, front).into());
    assert!(w.clone().trace_box(exit, mid, half).hit());
    assert!(!w.trace_box(exit, exit, half).start_solid);
    assert!(w.solid_at(mid) && !w.solid_at(at + Vec3::Y * 3.1));
    w.set_pods(vec![]);
    assert!(!w.trace_box(exit, mid, half).hit());
}

/// Where a frame steps out of its pod at `landing`: `step_out_m` toward the side the pod came from (the door faces
/// the way it came), on the ground there if `ground` finds it.
pub fn step_out(d: &DropSpec, landing: Vec3, ground: &dyn Fn(Vec2) -> Option<f32>) -> (Vec3, f32) {
    let b = d.from_deg.to_radians();
    let dir = Vec2::new(b.sin(), -b.cos());
    let p = Vec2::new(landing.x, landing.z) + dir * d.step_out_m;
    let y = ground(p).unwrap_or(landing.y);
    // Facing away from the pod (the sim's yaw: 0 looks down -z).
    let yaw = (-dir.x).atan2(-dir.y);
    (Vec3::new(p.x, y, p.y), yaw.rem_euclid(std::f32::consts::TAU))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::collision::{Brush, BrushKind, Heightfield, TerrainRef};
    use crate::royale::RoyaleFile;
    use std::sync::Arc;

    /// A 200 x 200 m test map (Bevy x 0..200, z -200..0): flat at 0, a slope rising steeply along the east edge, a
    /// pond in one corner (the `water` test), a house with a roof, and a tree canopy (bullets only).
    fn world() -> CollisionWorld {
        let n = 201;
        let heights: Vec<f32> = (0..n * n)
            .map(|k| {
                let x = (k % n) as f32;
                if x > 170.0 { (x - 170.0) * 0.9 } else { 0.0 }
            })
            .collect();
        let hf = Heightfield::new([0.0, 0.0], 1.0, n, n, heights, |_| false).unwrap();
        let mut w = CollisionWorld::default();
        w.terrain = Some(TerrainRef(Arc::new(hf)));
        // The house: walls and a roof over x 100..110, z -110..-100 (a roof slab at 6 m).
        w.push(Brush::cuboid(Vec3::new(100.0, 5.8, -110.0), Vec3::new(110.0, 6.2, -100.0), BrushKind::Solid));
        // A crate standing in the open at (60, -60).
        w.push(Brush::cuboid(Vec3::new(59.5, 0.0, -60.5), Vec3::new(60.5, 1.0, -59.5), BrushKind::Solid));
        // A canopy (stops bullets, not players) at (40, -150).
        w.push(Brush::cuboid(Vec3::new(36.0, 6.0, -154.0), Vec3::new(44.0, 10.0, -146.0), BrushKind::BulletOnly));
        w.build_index();
        w
    }

    fn pond(p: Vec3) -> bool {
        p.x < 30.0 && p.z > -30.0
    }

    fn rules() -> LandingRules {
        RoyaleFile::embedded().landing
    }

    /// Open flat ground takes a pod; water, a roof, the space under it, a canopy, a steep slope and a crate in the way
    /// do not.
    #[test]
    fn pods_land_on_open_ground_only() {
        let w = world();
        let r = rules();
        let at = |x: f32, z: f32| landing_at(&w, &pond, &r, Vec2::new(x, z));
        let g = at(80.0, -80.0).expect("open flat ground");
        assert!((g.y - 0.0).abs() < 1e-3 && g.x == 80.0 && g.z == -80.0);
        assert!(at(10.0, -10.0).is_none(), "the pond");
        assert!(at(105.0, -105.0).is_none(), "under the roof");
        assert!(at(40.0, -150.0).is_none(), "under the canopy");
        assert!(at(185.0, -100.0).is_none(), "a 42 degree slope");
        assert!(at(60.0, -60.0).is_none(), "the crate is in the way");
        assert!(at(60.0, -61.5).is_none(), "too close to the crate for the pod's radius");
        assert!(at(60.0, -70.0).is_some(), "clear of the crate");
        assert!(at(500.0, -100.0).is_none(), "off the map");
        let flat = CollisionWorld::default();
        assert!(landing_at(&flat, &pond, &r, Vec2::new(5.0, 5.0)).is_none(), "no terrain, no landing");
    }

    /// Picks on the same spot spread at least the spacing apart; a pick in water or under the roof moves to the nearest
    /// good ground; whoever picked nothing still lands somewhere good; the result is the same for the same seed.
    #[test]
    fn picks_spread_and_move_to_good_ground() {
        let w = world();
        let r = rules();
        let area = Area::new(Vec2::new(0.0, -200.0), Vec2::new(200.0, 0.0));
        let land = |q: Vec2| landing_at(&w, &pond, &r, q);
        let same = Vec2::new(80.0, -80.0);
        let mut picks: Vec<Pick> = (0..6).map(|id| Pick { id, at: Some(same) }).collect();
        picks.push(Pick { id: 10, at: Some(Vec2::new(25.0, -25.0)) });
        picks.push(Pick { id: 11, at: Some(Vec2::new(105.0, -105.0)) });
        picks.push(Pick { id: 12, at: None });
        picks.push(Pick { id: 13, at: None });
        let placed = place_pods(&picks, &area, &r, 42, &land);
        assert_eq!(placed.len(), picks.len(), "everyone lands");
        for (i, (a, pa)) in placed.iter().enumerate() {
            assert!(land(Vec2::new(pa.x, pa.z)).is_some(), "{a} on good ground at {pa}");
            assert!(area.inset(r.edge_margin_m).contains(Vec2::new(pa.x, pa.z)));
            for (b, pb) in &placed[i + 1..] {
                let d = Vec2::new(pa.x, pa.z).distance(Vec2::new(pb.x, pb.z));
                assert!(d >= r.min_spacing_m - 1e-3, "{a} and {b} only {d} m apart");
            }
        }
        // The first pick keeps its spot exactly; the others stay close by.
        assert_eq!(placed[0].1, Vec3::new(80.0, 0.0, -80.0));
        for (id, p) in &placed[1..6] {
            let d = Vec2::new(p.x, p.z).distance(same);
            assert!(d <= r.search_radius_m, "{id}: {d} m from its pick");
        }
        let pond_pick = placed.iter().find(|(id, _)| *id == 10).unwrap().1;
        assert!(!pond(pond_pick) && Vec2::new(pond_pick.x, pond_pick.z).distance(Vec2::new(25.0, -25.0)) < 30.0);
        let roof_pick = placed.iter().find(|(id, _)| *id == 11).unwrap().1;
        assert!(Vec2::new(roof_pick.x, roof_pick.z).distance(Vec2::new(105.0, -105.0)) < 20.0, "next to the house");
        assert_eq!(placed, place_pods(&picks, &area, &r, 42, &land), "deterministic");
        // Nowhere to land: nobody is placed.
        assert!(place_pods(&picks, &area, &r, 1, &|_| None).is_empty());
    }

    /// The pod falls from its height to the ground in `fall_s`, never rising, braking at the end to its impact speed,
    /// on a slant that ends on the landing spot.
    #[test]
    fn the_pod_falls_in_time_and_brakes() {
        let d = RoyaleFile::embedded().drop;
        let f = PodFall::new(&d).expect("the shipped drop works");
        assert!((f.fall_s() - d.fall_s).abs() < 1e-3, "{} vs {}", f.fall_s(), d.fall_s);
        assert_eq!(f.height(0.0), d.start_height_m);
        assert!(f.height(d.fall_s).abs() < 0.05);
        assert_eq!(f.height(d.fall_s + 3.0), 0.0);
        let mut last = f32::INFINITY;
        for k in 0..=1000 {
            let t = d.fall_s * k as f32 / 1000.0;
            let h = f.height(t);
            assert!(h <= last + 1e-3, "rose at {t}");
            last = h;
        }
        assert!(!f.braking(0.5) && f.braking(d.fall_s - 0.1));
        assert!((f.speed(d.fall_s - 1e-3) - d.impact_speed_mps).abs() < 0.5, "hits at the impact speed");
        assert!(f.speed(0.1) > d.impact_speed_mps * 2.0, "much faster on the way down");
        let landing = Vec3::new(10.0, 2.0, -30.0);
        assert!(f.position(landing, d.fall_s).distance(landing) < 0.05);
        let start = f.position(landing, 0.0);
        assert!((start.y - landing.y - d.start_height_m).abs() < 1e-3);
        let across = Vec2::new(start.x - landing.x, start.z - landing.z).length();
        assert!((across - d.slant_m).abs() < 1e-2);
        // Impossible numbers are refused.
        assert!(PodFall::new(&DropSpec { fall_s: 1000.0, ..d }).is_none(), "cannot fall that slowly and still brake");
        assert!(PodFall::new(&DropSpec { brake_height_m: d.start_height_m, ..d }).is_none());
        // The frame steps out in front of the pod, facing away from it.
        let (out, yaw) = step_out(&d, landing, &|_| Some(2.5));
        let flat = Vec2::new(out.x - landing.x, out.z - landing.z);
        assert!((flat.length() - d.step_out_m).abs() < 1e-3 && out.y == 2.5);
        let facing = Vec2::new(-yaw.sin(), -yaw.cos());
        assert!(facing.dot(flat.normalize()) > 0.99, "facing away from the pod");
    }
}
