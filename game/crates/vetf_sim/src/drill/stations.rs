//! `range_stations.ron`: each map's range stations (`design/systems/RANGE_MODES.md` section 1), and a station's
//! geometry in the game's frame ([`StationGeo`]).
//!
//! The file is in the design / Blender frame (metres, x east, y north, z up; yaws in degrees, 0 = +x, 90 = +y); the
//! game's frame is Bevy's (`bevy = (x, z, -y)`), as for the map builders and build mode.

use super::data::RangeModesFile;
use crate::rng::SplitMix;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a station is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StationKind {
    /// A firing bay of the main range.
    Lane,
    /// The main range's whole field (the range round).
    Arena,
    /// A small range for the aim drills.
    SideRange,
    /// The throwables' test yard.
    GrenadeYard,
}

impl StationKind {
    pub fn label(self) -> &'static str {
        match self {
            StationKind::Lane => "LANE",
            StationKind::Arena => "MAIN RANGE",
            StationKind::SideRange => "SIDE RANGE",
            StationKind::GrenadeYard => "GRENADE YARD",
        }
    }
}

/// `range_stations.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StationsFile {
    /// Each map's stations, by map id (`maps.ron` ids: "range", ...).
    pub maps: BTreeMap<String, MapStations>,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct MapStations {
    pub stations: Vec<StationDef>,
}

/// One station, as the file has it (design frame).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StationDef {
    pub id: String,
    pub name: String,
    pub kind: StationKind,
    /// Where the shooter stands (drill distances are measured from it).
    pub stand: (f32, f32, f32),
    /// Downrange (design yaw, degrees).
    pub facing_deg: f32,
    /// The console's interact point.
    pub console: (f32, f32, f32),
    pub board: BoardDef,
    pub area: Area,
    /// The drills it offers (range_modes.ron ids), the first its default; empty: every drill its kind offers.
    #[serde(default)]
    pub drills: Vec<String>,
}

/// A holo board: its centre, the way its face looks (design yaw, degrees), its size (m).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct BoardDef {
    pub centre: (f32, f32, f32),
    pub facing_deg: f32,
    pub width_m: f32,
    pub height_m: f32,
}

/// Where a station's targets appear (design frame).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Area {
    /// A rectangle on the ground (design x / y): bots stand on the floor under it. With `pads` (design x, y, z) they
    /// appear only on those: fixed spots such as pop-up pads, a platform or a tower top (a bot's feet on the pad's
    /// surface; it strafes no further than `run.pad_room_m` either side).
    Field {
        min: (f32, f32),
        max: (f32, f32),
        #[serde(default)]
        pads: Vec<(f32, f32, f32)>,
    },
    /// An upright rectangle facing the stand: the orbs' wall.
    Wall { centre: (f32, f32, f32), width_m: f32, height_m: f32 },
    /// The grenade yard: throwables refill inside the rectangle; the dummies' feet.
    Yard { min: (f32, f32), max: (f32, f32), dummies: Vec<(f32, f32, f32)> },
}

/// A design-frame point in the game's frame.
pub fn design(p: (f32, f32, f32)) -> Vec3 {
    Vec3::new(p.0, p.2, -p.1)
}

/// A design yaw (degrees, 0 = +x, 90 = +y) as a horizontal direction in the game's frame.
pub fn design_dir(deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec3::new(c, 0.0, -s)
}

const EMBEDDED: &str = include_str!("../../../../assets/data/range_stations.ron");

impl StationsFile {
    /// The copy compiled into the binary (checked by tests).
    pub fn embedded() -> Self {
        Self::parse(EMBEDDED).expect("game/assets/data/range_stations.ron is valid")
    }

    /// Parse and check `range_stations.ron`'s text (the drills it names are checked against the modes by
    /// [`StationsFile::check_drills`]).
    pub fn parse(text: &str) -> Result<Self, String> {
        let f: StationsFile = ron::from_str(text).map_err(|e| format!("range_stations.ron: {e}"))?;
        f.validate()?;
        Ok(f)
    }

    /// The stations of map `map` (any case; none: no range modes there).
    pub fn for_map(&self, map: &str) -> &[StationDef] {
        let key = map.trim().to_ascii_lowercase();
        self.maps.get(&key).map_or(&[], |m| m.stations.as_slice())
    }

    pub fn validate(&self) -> Result<(), String> {
        for (map, m) in &self.maps {
            if m.stations.len() > u16::MAX as usize {
                return Err(format!("range_stations.ron: {map}: too many stations"));
            }
            for s in &m.stations {
                let e = |w: &str| Err(format!("range_stations.ron: {map} / {}: {w}", s.id));
                if s.id.trim().is_empty() || s.name.trim().is_empty() {
                    return e("id and name must not be empty");
                }
                if m.stations.iter().filter(|x| x.id == s.id).count() > 1 {
                    return e("id listed twice");
                }
                let finite = [s.stand.0, s.stand.1, s.stand.2, s.facing_deg, s.console.0, s.console.1, s.console.2];
                if finite.iter().any(|v| !v.is_finite()) {
                    return e("numbers must be finite");
                }
                if !(s.board.width_m > 0.0 && s.board.height_m > 0.0) {
                    return e("board width_m and height_m above 0");
                }
                let rect_ok = |min: (f32, f32), max: (f32, f32)| min.0 < max.0 && min.1 < max.1;
                let fits = match (&s.area, s.kind) {
                    (Area::Field { min, max, pads }, StationKind::Lane | StationKind::Arena) => {
                        rect_ok(*min, *max)
                            && pads.len() <= 256
                            && pads.iter().all(|p| p.0.is_finite() && p.1.is_finite() && p.2.is_finite())
                    }
                    (Area::Wall { width_m, height_m, .. }, StationKind::SideRange) => *width_m > 0.0 && *height_m > 0.0,
                    (Area::Yard { min, max, dummies }, StationKind::GrenadeYard) => {
                        rect_ok(*min, *max) && dummies.len() <= 32
                    }
                    _ => false,
                };
                if !fits {
                    return e(
                        "its area does not fit its kind (Lane / Arena: Field, SideRange: Wall, GrenadeYard: Yard), or is empty",
                    );
                }
            }
        }
        Ok(())
    }

    /// Every drill a station names exists and is offered on its kind; a station with no drills of its own has one
    /// its kind offers (the yard has none).
    pub fn check_drills(&self, modes: &RangeModesFile) -> Result<(), String> {
        for (map, m) in &self.maps {
            for s in &m.stations {
                for d in &s.drills {
                    if !modes.drill(d).is_some_and(|d| d.offered_on(s.kind)) {
                        return Err(format!(
                            "range_stations.ron: {map} / {}: drill {d} unknown or not for a {:?}",
                            s.id, s.kind
                        ));
                    }
                }
                if s.kind != StationKind::GrenadeYard && s.drills.is_empty() && modes.drills_on(s.kind).next().is_none()
                {
                    return Err(format!("range_stations.ron: {map} / {}: no drill offered", s.id));
                }
            }
        }
        Ok(())
    }
}

impl StationDef {
    /// The drills it offers (range_modes.ron ids), its default first.
    pub fn drill_ids<'a>(&'a self, modes: &'a RangeModesFile) -> Vec<&'a str> {
        if self.drills.is_empty() {
            modes.drills_on(self.kind).map(|d| d.id.as_str()).collect()
        } else {
            self.drills.iter().map(String::as_str).filter(|id| modes.drill(id).is_some()).collect()
        }
    }

    /// Its geometry in the game's frame.
    pub fn geo(&self) -> StationGeo {
        let forward = design_dir(self.facing_deg);
        let b = &self.board;
        let area = match &self.area {
            Area::Field { min, max, pads } => AreaGeo::Field {
                min: Vec2::new(min.0, min.1),
                max: Vec2::new(max.0, max.1),
                pads: pads.iter().map(|p| Vec3::new(p.0, p.1, p.2)).collect(),
            },
            Area::Wall { centre, width_m, height_m } => {
                let c = design(*centre);
                let stand = design(self.stand);
                // It faces the stand: its normal points back at it, level.
                let to_stand = (stand - c).with_y(0.0);
                let normal = if to_stand.length_squared() > 1e-6 { to_stand.normalize() } else { -forward };
                let right = Vec3::Y.cross(normal).normalize();
                AreaGeo::Wall { centre: c, right, normal, half: Vec2::new(width_m * 0.5, height_m * 0.5) }
            }
            Area::Yard { min, max, dummies } => AreaGeo::Yard {
                min: Vec2::new(min.0, min.1),
                max: Vec2::new(max.0, max.1),
                dummies: dummies.iter().map(|d| design(*d)).collect(),
            },
        };
        StationGeo {
            stand: design(self.stand),
            stand2: Vec2::new(self.stand.0, self.stand.1),
            facing_deg: self.facing_deg,
            forward,
            right: forward.cross(Vec3::Y),
            console: design(self.console),
            board_centre: design(b.centre),
            board_normal: design_dir(b.facing_deg),
            board_size: Vec2::new(b.width_m, b.height_m),
            area,
        }
    }
}

/// A station's geometry in the game's frame (`Field` and `Yard` rectangles stay in the design plane: x east, y
/// north).
#[derive(Debug, Clone, PartialEq)]
pub struct StationGeo {
    pub stand: Vec3,
    /// The stand point in the design plane.
    pub stand2: Vec2,
    pub facing_deg: f32,
    /// Downrange, level.
    pub forward: Vec3,
    /// To the right of downrange, level.
    pub right: Vec3,
    pub console: Vec3,
    pub board_centre: Vec3,
    /// The way the board's face looks, level.
    pub board_normal: Vec3,
    pub board_size: Vec2,
    pub area: AreaGeo,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AreaGeo {
    /// The ground rectangle, and its pads (if any) in the design frame (x east, y north, z up).
    Field {
        min: Vec2,
        max: Vec2,
        pads: Vec<Vec3>,
    },
    /// The wall's centre, its right and its normal (toward the stand, level), and half its width and height.
    Wall {
        centre: Vec3,
        right: Vec3,
        normal: Vec3,
        half: Vec2,
    },
    Yard {
        min: Vec2,
        max: Vec2,
        dummies: Vec<Vec3>,
    },
}

/// A spot a bot may stand on: its distance from the stand along downrange, its sideways offset, and the sideways
/// room around it inside the area at that distance (offsets from the spot: `room.0` <= 0 <= `room.1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldSpot {
    pub distance: f32,
    pub across: f32,
    pub room: (f32, f32),
    /// The spot in the design plane.
    pub at: Vec2,
    /// A pad's height (design z): the bot stands on the pad (`None`: on the floor under the spot).
    pub z: Option<f32>,
}

impl StationGeo {
    /// Downrange and right in the design plane.
    fn axes2(&self) -> (Vec2, Vec2) {
        let (s, c) = self.facing_deg.to_radians().sin_cos();
        (Vec2::new(c, s), Vec2::new(s, -c))
    }

    /// A pad's distance downrange from the stand and its sideways offset (design frame pad).
    fn pad_place(&self, pad: Vec3) -> (f32, f32) {
        let (f, r) = self.axes2();
        let d = pad.truncate() - self.stand2;
        (d.dot(f), d.dot(r))
    }

    /// The field's pads (none: bots stand anywhere on its rectangle).
    pub fn pads(&self) -> &[Vec3] {
        match &self.area {
            AreaGeo::Field { pads, .. } => pads,
            _ => &[],
        }
    }

    /// How far downrange a field area reaches from the stand: (nearest, furthest), the nearest no closer than 0 (with
    /// pads: the nearest and furthest pad).
    pub fn field_reach(&self) -> Option<(f32, f32)> {
        let AreaGeo::Field { min, max, pads } = &self.area else { return None };
        if !pads.is_empty() {
            let ds = pads.iter().map(|p| self.pad_place(*p).0);
            let lo = ds.clone().fold(f32::INFINITY, f32::min);
            return Some((lo, ds.fold(f32::NEG_INFINITY, f32::max)));
        }
        let (min, max) = (*min, *max);
        let (f, _) = self.axes2();
        let ds = [min, Vec2::new(max.x, min.y), max, Vec2::new(min.x, max.y)].map(|c| (c - self.stand2).dot(f));
        let lo = ds.iter().copied().fold(f32::INFINITY, f32::min).max(0.0);
        let hi = ds.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        (hi > lo).then_some((lo, hi))
    }

    /// The part of a distance band (m) this station's field reaches; `None` when none of it does (with pads: the
    /// nearest and furthest pad within the band, `None` when no pad is in it).
    pub fn band_fits(&self, min_m: f32, max_m: f32) -> Option<(f32, f32)> {
        if !self.pads().is_empty() {
            let ds: Vec<f32> =
                self.pads().iter().map(|p| self.pad_place(*p).0).filter(|d| (min_m..=max_m).contains(d)).collect();
            let lo = ds.iter().copied().fold(f32::INFINITY, f32::min);
            return (!ds.is_empty()).then(|| (lo, ds.iter().copied().fold(f32::NEG_INFINITY, f32::max)));
        }
        let (lo, hi) = self.field_reach()?;
        let (a, b) = (min_m.max(lo), max_m.min(hi));
        (b >= a).then_some((a, b))
    }

    /// The sideways extent of the field area at `distance` downrange: (leftmost, rightmost) offsets.
    pub fn across_at(&self, distance: f32) -> Option<(f32, f32)> {
        let AreaGeo::Field { min, max, .. } = self.area else { return None };
        let (f, r) = self.axes2();
        let p = self.stand2 + f * distance;
        // min.x <= p.x + r.x u <= max.x, and the same for y.
        let (mut lo, mut hi) = (f32::NEG_INFINITY, f32::INFINITY);
        for (pc, rc, a, b) in [(p.x, r.x, min.x, max.x), (p.y, r.y, min.y, max.y)] {
            if rc.abs() < 1e-6 {
                if pc < a - 1e-4 || pc > b + 1e-4 {
                    return None;
                }
            } else {
                let (u0, u1) = ((a - pc) / rc, (b - pc) / rc);
                lo = lo.max(u0.min(u1));
                hi = hi.min(u0.max(u1));
            }
        }
        (hi >= lo).then_some((lo, hi))
    }

    /// A random spot within the band (m) on the field, `margin` (m) in from its sides where it can: a distance drawn
    /// evenly over the part of the band the field reaches, then an offset drawn evenly across the field there. A field
    /// with pads: one of its pads within the band, at random, with `pad_room` (m) to strafe either side (within the
    /// rectangle where the pad is in it).
    pub fn field_spot(
        &self,
        rng: &mut SplitMix,
        (min_m, max_m): (f32, f32),
        margin: f32,
        pad_room: f32,
    ) -> Option<FieldSpot> {
        if !self.pads().is_empty() {
            let inside: Vec<Vec3> =
                self.pads().iter().copied().filter(|p| (min_m..=max_m).contains(&self.pad_place(*p).0)).collect();
            let pad = *inside.get((rng.next_u64() % inside.len().max(1) as u64) as usize)?;
            let (distance, across) = self.pad_place(pad);
            let (lo, hi) = self
                .across_at(distance)
                .filter(|(lo, hi)| (*lo..=*hi).contains(&across))
                .unwrap_or((across - pad_room, across + pad_room));
            let room = ((lo - across).max(-pad_room).min(0.0), (hi - across).min(pad_room).max(0.0));
            return Some(FieldSpot { distance, across, room, at: pad.truncate(), z: Some(pad.z) });
        }
        let (a, b) = self.band_fits(min_m, max_m)?;
        let distance = a + (b - a) * rng.next_f32();
        let (lo, hi) = self.across_at(distance)?;
        let m = margin.min((hi - lo) * 0.5).max(0.0);
        let across = (lo + m) + (hi - lo - 2.0 * m) * rng.next_f32();
        let (f, r) = self.axes2();
        let at = self.stand2 + f * distance + r * across;
        Some(FieldSpot { distance, across, room: (lo - across, hi - across), at, z: None })
    }

    /// A point on a side range's wall: `x` right and `y` up of its centre (m).
    pub fn on_wall(&self, x: f32, y: f32) -> Option<Vec3> {
        let AreaGeo::Wall { centre, right, .. } = self.area else { return None };
        Some(centre + right * x + Vec3::Y * y)
    }

    /// Whether a design-plane point (x east, y north) is in the yard's rectangle.
    pub fn in_yard(&self, p: Vec3) -> bool {
        let AreaGeo::Yard { min, max, .. } = &self.area else { return false };
        let (x, y) = (p.x, -p.z);
        x >= min.x && x <= max.x && y >= min.y && y <= max.y
    }

    /// The yaw (the sim's: 0 looks down -Z, turning left) that faces from `from` toward the stand.
    pub fn yaw_to_stand(&self, from: Vec3) -> f32 {
        yaw_toward(from, self.stand).unwrap_or_else(|| yaw_toward(Vec3::ZERO, -self.forward).unwrap_or(0.0))
    }
}

/// The sim's yaw that looks from `from` toward `to` (level), if they are apart.
pub fn yaw_toward(from: Vec3, to: Vec3) -> Option<f32> {
    let d = (to - from).with_y(0.0);
    (d.length_squared() > 1e-8).then(|| (-d.x).atan2(-d.z))
}
