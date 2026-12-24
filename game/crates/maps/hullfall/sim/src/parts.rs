//! The LONG PATIENCE's parts: the passenger ship as the scripts in `assets/maps/hullfall` model her. Each script
//! writes its model and, by the same calls, what of it is solid (`<part>.ron`), so what you see is what you bump into.
//!
//! A part's frame: metres, x toward the nose, y to port, z up from its main deck. They are not in the level yet: they go
//! in with the ground that the 640 m ship needs.

use super::geom::{Frame, Rise, Shape};
use super::kit::{Kit, Piece, Role};
use glam::Vec3;
use serde::Deserialize;
use std::sync::OnceLock;

/// How long the crew decks are, up to the cockpit's bulkhead (m).
pub const CREW: f32 = 92.8;

/// A part of the ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Part {
    /// The concourse: shops, wards and cabins round a hall. Its break is at low x.
    Hub,
    /// The sleepers' hall, leaning 5 degrees to starboard, in three blocks from aft to the break: the quiet one, with
    /// stacks that roll together; the middle, with the Well; and the salvagers' yard.
    CryoB,
    CryoC,
    CryoD,
    /// Boarding and Waking, on the deck under all three.
    CryoLow,
    /// The store under the hub: three hundred cargo boxes. A stair goes up from it through a hatch.
    Storage,
    /// The nose: three rows of desks stepping down to the great window, and the rooms behind them.
    Cockpit,
    /// Her outside, with the torn cabins fore of the hub.
    SkinHub,
    /// The same over the cryo hall, with the torn cabins aft of it.
    SkinCryo,
    /// The same round the cockpit.
    SkinNose,
    /// The crew decks, aft of the cockpit and joined to it: a street, and two floors of cabins over it.
    Crew,
    /// Their outside, with the torn cabins aft.
    SkinCrew,
    /// The three drives and the room behind them that fed them.
    Tail,
    /// Its outside, with the torn cabins fore.
    SkinTail,
}

/// The roles the scripts know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum Of {
    Hull,
    Deck,
    Catwalk,
    Rib,
    Stair,
    Machinery,
    Bulkhead,
    Pod,
    Mullion,
    Rail,
    Scaffold,
}

impl From<Of> for Role {
    fn from(o: Of) -> Role {
        match o {
            Of::Hull => Role::Hull,
            Of::Deck => Role::Deck,
            Of::Catwalk => Role::Catwalk,
            Of::Rib => Role::Rib,
            Of::Stair => Role::Stair,
            Of::Machinery => Role::Machinery,
            Of::Bulkhead => Role::Bulkhead,
            Of::Pod => Role::Pod,
            Of::Mullion => Role::Mullion,
            Of::Rail => Role::Rail,
            Of::Scaffold => Role::Scaffold,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
enum Up {
    PosX,
    NegX,
    PosY,
    NegY,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
struct Slab {
    rise: Up,
    thick: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Block {
    role: Of,
    lo: Vec3,
    hi: Vec3,
    slab: Option<Slab>,
    #[serde(default)]
    o: Vec3,
    u: Option<Vec3>,
    v: Option<Vec3>,
}

/// Somewhere to search, or (`loose`) somewhere a thing can lie.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Find {
    pub kind: String,
    pub at: Vec3,
    pub yaw_deg: f32,
}

/// A light: what kind, and how far it reaches (m).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Lamp {
    pub kind: String,
    pub at: Vec3,
    pub reach_m: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PartData {
    solids: Vec<Block>,
    pub loot: Vec<Find>,
    pub lamps: Vec<Lamp>,
}

impl Find {
    /// Something lying in the open (`loose`, or one bigger thing: `open_gun`, `open_gear`, `open_part`), not a box.
    pub fn lies(&self) -> bool {
        self.kind == "loose" || self.kind.starts_with("open_")
    }
}

impl Part {
    pub const ALL: [Part; 14] = [
        Part::Hub,
        Part::CryoB,
        Part::CryoC,
        Part::CryoD,
        Part::CryoLow,
        Part::Storage,
        Part::Cockpit,
        Part::SkinHub,
        Part::SkinCryo,
        Part::SkinNose,
        Part::Crew,
        Part::SkinCrew,
        Part::Tail,
        Part::SkinTail,
    ];
    /// The sleepers' hall, which only makes sense together: the way from one block to the next is by the deck below.
    pub const CRYO: [Part; 4] = [Part::CryoB, Part::CryoC, Part::CryoD, Part::CryoLow];

    /// Its name, which its files have too.
    pub fn name(self) -> &'static str {
        match self {
            Part::Hub => "hub",
            Part::CryoB => "cryo_b",
            Part::CryoC => "cryo_block",
            Part::CryoD => "cryo_d",
            Part::CryoLow => "cryo_low",
            Part::Storage => "storage",
            Part::Cockpit => "cockpit",
            Part::SkinHub => "skin_hub",
            Part::SkinCryo => "skin_cryo",
            Part::SkinNose => "skin_nose",
            Part::Crew => "crew",
            Part::SkinCrew => "skin_crew",
            Part::Tail => "tail",
            Part::SkinTail => "skin_tail",
        }
    }

    /// The heights of its decks.
    pub fn decks(self) -> &'static [f32] {
        match self {
            Part::Hub => &[0.0, 5.2, 10.4],
            Part::CryoB | Part::CryoC => &[0.0, 4.44, 8.7],
            Part::CryoD => &[0.0, 4.4, 8.7],
            Part::CryoLow => &[-4.6, 0.0, 4.4],
            // the deck, and the tops of the first and the second boxes
            Part::Storage => &[-10.6, -8.0, -5.4],
            // three rows of desks going down, the captain's deck, the gallery
            Part::Cockpit => &[-3.15, -2.1, -1.05, 0.0, 5.2],
            // the torn cabins fore of the hub, and aft of the cryo hall
            Part::SkinHub => &[0.0, 5.2, 8.7, 12.2, 15.7, 19.2],
            Part::SkinCryo => &[0.0, 3.5, 7.0, 10.5, 14.0],
            Part::SkinNose => &[0.0],
            // the baths' floor, the street, two floors of cabins and the loft
            Part::Crew => &[-1.7, 0.0, 5.2, 8.7, 12.2],
            Part::SkinCrew => &[0.0, 5.2, 8.7, 12.2, 15.7, 19.2],
            // the pipe trench, the drive room and its gallery
            Part::Tail => &[-2.1, 0.0, 4.2],
            Part::SkinTail => &[0.0, 4.2, 7.7],
        }
    }

    /// Where it begins along its hall (cryo_block.py's `STEP`).
    pub fn along(self) -> f32 {
        match self {
            Part::CryoC => 35.5,
            Part::CryoD => 71.0,
            Part::Crew | Part::SkinCrew => -CREW,
            _ => 0.0,
        }
    }

    /// The embedded copy of what its script wrote, parsed once.
    pub fn data(self) -> &'static PartData {
        static DATA: [OnceLock<PartData>; 14] = [const { OnceLock::new() }; 14];
        #[cfg(not(test))]
        let text = match self {
            Part::Hub => include_str!("../../../../../assets/maps/hullfall/hub.ron"),
            Part::CryoB => include_str!("../../../../../assets/maps/hullfall/cryo_b.ron"),
            Part::CryoC => include_str!("../../../../../assets/maps/hullfall/cryo_block.ron"),
            Part::CryoD => include_str!("../../../../../assets/maps/hullfall/cryo_d.ron"),
            Part::CryoLow => include_str!("../../../../../assets/maps/hullfall/cryo_low.ron"),
            Part::Storage => include_str!("../../../../../assets/maps/hullfall/storage.ron"),
            Part::Cockpit => include_str!("../../../../../assets/maps/hullfall/cockpit.ron"),
            Part::SkinHub => include_str!("../../../../../assets/maps/hullfall/skin_hub.ron"),
            Part::SkinCryo => include_str!("../../../../../assets/maps/hullfall/skin_cryo.ron"),
            Part::SkinNose => include_str!("../../../../../assets/maps/hullfall/skin_nose.ron"),
            Part::Crew => include_str!("../../../../../assets/maps/hullfall/crew.ron"),
            Part::SkinCrew => include_str!("../../../../../assets/maps/hullfall/skin_crew.ron"),
            Part::Tail => include_str!("../../../../../assets/maps/hullfall/tail.ron"),
            Part::SkinTail => include_str!("../../../../../assets/maps/hullfall/skin_tail.ron"),
        };
        // a test reads what the script wrote last, so a changed model is tested without a build
        #[cfg(test)]
        let text = {
            let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../assets/maps/hullfall");
            &std::fs::read_to_string(dir.join(format!("{}.ron", self.name()))).expect("the part's .ron")
        };
        DATA[self as usize].get_or_init(|| {
            ron::Options::default()
                .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
                .from_str(text)
                .expect("the part's .ron is what its script writes")
        })
    }
}

/// The solids of `part`, lying in `at`.
pub fn pieces(part: Part, at: Frame, out: &mut Vec<Piece>) {
    solids(part.data(), at, out);
}

/// The solids a script wrote, lying in `at`.
pub fn solids(data: &PartData, at: Frame, out: &mut Vec<Piece>) {
    for b in &data.solids {
        let (u, v) = (b.u.unwrap_or(Vec3::X), b.v.unwrap_or(Vec3::Y));
        // the script rounds a turned solid's axes
        let u = u.normalize();
        let v = (v - u * v.dot(u)).normalize();
        let frame = Frame { o: at.p(b.o), u: at.dir(u), v: at.dir(v), w: at.dir(u.cross(v)) };
        let mut k = Kit::new(out, frame);
        match b.slab {
            None => k.cuboid(b.lo, b.hi, b.role.into()),
            Some(s) => {
                let rise = match s.rise {
                    Up::PosX => Rise::PosX,
                    Up::NegX => Rise::NegX,
                    Up::PosY => Rise::PosY,
                    Up::NegY => Rise::NegY,
                };
                k.shape(Shape::Slab { lo: b.lo, hi: b.hi, rise, thick: s.thick }, b.role.into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foot::Foot;
    use crate::geom::bevy;
    use crate::movement::collision::CollisionWorld;
    use std::collections::{HashMap, VecDeque};

    /// A hall to walk about in: its solids, and every (column, floor) a player reaches on foot from its start.
    struct Tour {
        parts: &'static [Part],
        w: CollisionWorld,
        walked: HashMap<(i32, i32), Vec<Vec3>>,
    }

    const CELL: f32 = 0.5;
    /// How far up a full tank carries a player, with some to spare.
    const JET: f32 = 4.6;

    fn mid(c: (i32, i32)) -> (f32, f32) {
        ((c.0 as f32 + 0.5) * CELL, (c.1 as f32 + 0.5) * CELL)
    }

    /// The frame that stands a part up straight in its hall, so its floors are where its script drew them.
    fn upright(part: Part) -> Frame {
        let (s, c) = 5f32.to_radians().sin_cos();
        Frame { o: Vec3::X * part.along(), v: Vec3::new(0.0, c, -s), w: Vec3::new(0.0, s, c), ..Frame::WORLD }
    }

    fn tour(parts: &'static [Part], x: f32, y: f32) -> Tour {
        let mut w = CollisionWorld::default();
        let mut ps = Vec::new();
        parts.iter().for_each(|p| pieces(*p, upright(*p), &mut ps));
        ps.iter().for_each(|p| w.push(p.brush()));
        w.build_index();
        let mut t = Tour { parts, w, walked: HashMap::new() };
        t.walk(((x / CELL) as i32, (y / CELL) as i32));
        t
    }

    /// With the store under it: the hatch between them is one of the ways through.
    fn hub() -> &'static Tour {
        static T: OnceLock<Tour> = OnceLock::new();
        T.get_or_init(|| tour(&[Part::Hub, Part::Storage], 20.0, 0.0))
    }

    /// The nose: from where she tore, up through the crew decks to the cockpit.
    fn cockpit() -> &'static Tour {
        static T: OnceLock<Tour> = OnceLock::new();
        T.get_or_init(|| {
            let mut t = tour(&[Part::Cockpit, Part::Crew, Part::SkinCrew], -CREW - 3.0, 0.0);
            // from the second gallery through the hole in the street's ceiling, into the loft
            // over the gallery's rail, up through the hole, and in over its edge
            let way = [(5.2, 8.75), (5.2, 9.95), (3.6, 9.95), (3.6, 12.5), (5.4, 12.5), (5.4, 12.25)];
            t.jet(&way.map(|(y, z)| Vec3::new(54.5 - CREW, y, z)));
            t
        })
    }

    /// From the break, as somebody who climbs in would.
    fn cryo() -> &'static Tour {
        static T: OnceLock<Tour> = OnceLock::new();
        T.get_or_init(|| tour(&Part::CRYO, 71.0 + 23.6, 0.0))
    }

    /// The tail, from inside the throat of its middle drive: the way in from the bells.
    fn tail() -> &'static Tour {
        static T: OnceLock<Tour> = OnceLock::new();
        T.get_or_init(|| tour(&[Part::Tail, Part::SkinTail], 42.0, 0.0))
    }

    /// The torn cabins at the hub's fore end and at the cryo hall's aft end, each from the ground before it.
    fn stumps() -> [&'static Tour; 2] {
        static T: OnceLock<[Tour; 2]> = OnceLock::new();
        let t = T.get_or_init(|| [tour(&[Part::SkinHub], 119.0, 0.0), tour(&[Part::SkinCryo], -3.0, 1.0)]);
        [&t[0], &t[1]]
    }

    impl Tour {
        /// Where a player can stand in a column, top down: in its middle, or a little beside it where a narrow way runs.
        fn floors(&self, c: (i32, i32)) -> Vec<Vec3> {
            let (x, y) = mid(c);
            let (mut out, shut) = self.floors_at(x, y);
            if shut {
                for (dx, dy) in [(0.18, 0.0), (-0.18, 0.0), (0.0, 0.18), (0.0, -0.18)] {
                    for p in self.floors_at(x + dx, y + dy).0 {
                        if !out.iter().any(|o: &Vec3| (o.z - p.z).abs() < 0.3) {
                            out.push(p);
                        }
                    }
                }
            }
            out
        }

        /// The floors under one point, and whether something stood in the way of any.
        fn floors_at(&self, x: f32, y: f32) -> (Vec<Vec3>, bool) {
            let (mut out, mut top, mut shut) = (Vec::new(), 23.0, false);
            for _ in 0..100 {
                if top < -11.2 {
                    break;
                }
                let (a, b) = (bevy(Vec3::new(x, y, top)), bevy(Vec3::new(x, y, -12.0)));
                let t = self.w.trace_box(a, b, Vec3::new(0.2, 0.05, 0.2));
                if t.start_solid {
                    (top, shut) = (top - 0.4, true);
                    continue;
                }
                if !t.hit() {
                    break;
                }
                let h = t.end.y - 0.05;
                // standing, or crouched under a jammed door
                let stands = [(1.1, 0.75), (0.85, 0.48)].iter().any(|&(up, half)| {
                    let c = bevy(Vec3::new(x, y, h + up));
                    !self.w.trace_box(c, c + Vec3::Y * 0.02, Vec3::new(0.28, half, 0.28)).start_solid
                });
                if t.normal.y > 0.69 && stands {
                    out.push(Vec3::new(x, y, h));
                } else {
                    shut = true;
                }
                top = h - 0.3;
            }
            (out, shut)
        }

        fn walk(&mut self, start: (i32, i32)) {
            let (x, y) = mid(start);
            let q = VecDeque::from([(start, Vec3::new(x, y, 0.0))]);
            self.walked.insert(start, vec![Vec3::new(x, y, 0.0)]);
            self.go_on(q);
        }

        /// A jet along `way`, from a floor the tour has walked to another; and the walk on from there.
        fn jet(&mut self, way: &[Vec3]) {
            let (a, b) = (way[0], way[way.len() - 1]);
            assert!(self.near(a, 1.0, 0.5), "the jet starts at {a}, where nobody gets to");
            assert!(way.iter().all(|p| p.z - a.z < JET));
            way.windows(2).for_each(|w| assert!(self.open(w[0], w[1]), "no way from {} to {}", w[0], w[1]));
            let k = ((b.x / CELL).floor() as i32, (b.y / CELL).floor() as i32);
            let on = self.floors(k).into_iter().find(|p| (p.z - b.z).abs() < 0.5).expect("a floor to land on");
            self.walked.entry(k).or_default().push(on);
            self.go_on(VecDeque::from([(k, on)]));
        }

        fn go_on(&mut self, mut q: VecDeque<((i32, i32), Vec3)>) {
            let mut cols: HashMap<(i32, i32), Vec<Vec3>> = HashMap::new();
            while let Some((c, a)) = q.pop_front() {
                for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let n = (c.0 + d.0, c.1 + d.1);
                    let floors = cols.entry(n).or_insert_with(|| self.floors(n)).clone();
                    for b in floors {
                        if (b.z - a.z).abs() > 0.62 || self.walked.get(&n).is_some_and(|v| v.contains(&b)) {
                            continue;
                        }
                        if self.open(a, b) {
                            self.walked.entry(n).or_default().push(b);
                            q.push_back((n, b));
                        }
                    }
                }
            }
        }

        /// Whether a player gets from `a` to `b` in a line, upright or crouched.
        fn open(&self, a: Vec3, b: Vec3) -> bool {
            [(1.1, 0.7), (0.85, 0.45)].iter().any(|&(up, half)| {
                let up = Vec3::Y * up;
                let t = self.w.trace_box(bevy(a) + up, bevy(b) + up, Vec3::new(0.25, half, 0.25));
                !t.hit() && !t.start_solid
            })
        }

        /// The columns with their middle within `r` of `p`.
        fn columns(p: Vec3, r: f32) -> impl Iterator<Item = (i32, i32)> {
            let n = (r / CELL).ceil() as i32;
            let c = ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
            (-n..=n).flat_map(move |i| (-n..=n).map(move |j| (c.0 + i, c.1 + j))).filter(move |&k| {
                let (x, y) = mid(k);
                (x - p.x).hypot(y - p.y) <= r
            })
        }

        /// Whether a player on foot gets within `r` of `p`, on that floor.
        fn near(&self, p: Vec3, r: f32, dz: f32) -> bool {
            Self::columns(p, r).any(|k| self.walked.get(&k).is_some_and(|v| v.iter().any(|h| (h.z - p.z).abs() < dz)))
        }

        /// Whether somebody standing at `at` has `p` within F's reach of their height, and in sight.
        fn in_sight(&self, at: Vec3, p: Vec3) -> bool {
            let t = self.w.trace_box(bevy(at + Vec3::Z * 1.55), bevy(p), Vec3::splat(0.02));
            (-0.2..1.8).contains(&(p.z - at.z)) && !t.start_solid && t.end.distance(bevy(p)) < 0.35
        }

        /// Whether a player on foot stands within `r` of `p`, on any floor F reaches it from, with it in sight.
        fn sees(&self, p: Vec3, r: f32) -> bool {
            Self::columns(p, r).any(|k| self.walked.get(&k).is_some_and(|v| v.iter().any(|&h| self.in_sight(h, p))))
        }

        /// The same through a way too narrow for the tour's columns.
        fn squeezes_to(&self, p: Vec3) -> bool {
            self.foot(p, 6.0).iter().any(|h| h.truncate().distance(p.truncate()) < 1.6 && self.in_sight(*h, p))
        }

        /// Where somebody gets to on foot round `p`, from where the tour walked.
        fn foot(&self, p: Vec3, r: f32) -> Vec<Vec3> {
            let from = Self::columns(p, r).filter_map(|k| self.walked.get(&k)).flatten().copied();
            Foot { w: &self.w, top: 23.0, low: -12.0, ground: false }.walk(from, p, r)
        }

        /// The same for somebody who jets up there: from a floor that can be walked to, straight up through clear air
        /// and over.
        fn sees_by_jet(&self, p: Vec3, r: f32) -> bool {
            let to = |s: Vec3, f: Vec3| {
                let over = f.with_z(s.z + 0.3);
                (0.5..JET).contains(&(s.z - f.z)) && self.open(f, over) && self.open(over, s + Vec3::Z * 0.3)
            };
            let from_walked =
                |s: Vec3| Self::columns(s, 3.0).filter_map(|k| self.walked.get(&k)).flatten().any(|&f| to(s, f));
            // in one go, or with a rest on something on the way up
            Self::columns(p, r).flat_map(|k| self.floors(k)).filter(|&s| self.in_sight(s, p)).any(|s| {
                from_walked(s) || Self::columns(s, 3.0).flat_map(|k| self.floors(k)).any(|f| to(s, f) && from_walked(f))
            })
        }

        /// Whether it lies outside on the ground, which the tour does not have: open air down past the deck, right by it.
        fn lies_outside(&self, p: Vec3, r: f32) -> bool {
            p.z < 1.2
                && Self::columns(p, r).any(|k| {
                    let (x, y) = mid(k);
                    let a = bevy(Vec3::new(x, y, p.z.max(0.1) + 0.6));
                    let down = self.w.trace_box(a, a - Vec3::Y * 3.0, Vec3::new(0.28, 0.4, 0.28));
                    let t = self.w.trace_box(a, bevy(p), Vec3::splat(0.02));
                    !down.start_solid && !down.hit() && !t.start_solid && t.end.distance(bevy(p)) < 0.35
                })
        }

        /// The places of `all` that cannot be walked to.
        fn cut(&self, all: &[(&str, Vec3)]) -> Vec<String> {
            all.iter().filter(|(_, p)| !self.near(*p, 1.6, 0.7)).map(|(n, p)| format!("{n} at {p}")).collect()
        }
    }

    #[test]
    fn every_deck_and_every_room_of_the_hub_can_be_walked_into() {
        let t = hub();
        let mut cut = t.cut(&[
            ("the port service way", Vec3::new(60.0, 32.5, 0.0)),
            ("the starboard service way", Vec3::new(60.0, -32.5, 0.0)),
            ("the low bridge", Vec3::new(36.0, 0.0, 5.2)),
            ("the high bridge", Vec3::new(45.5, 0.0, 10.4)),
            ("the fallen bridge", Vec3::new(78.0, 6.0, 2.5)),
            ("the grand landing", Vec3::new(110.0, 0.0, 5.2)),
            ("the crew door", Vec3::new(115.0, 0.0, 5.2)),
            ("the scaffold", Vec3::new(15.0, -9.6, 5.2)),
            ("the store: under the hatch", Vec3::new(100.0, -6.0, -10.6)),
            ("the store: the middle way", Vec3::new(50.0, 2.4, -10.6)),
            ("the store: the spill, aft", Vec3::new(16.0, 0.0, -10.6)),
            ("the store: the box tops, fore", Vec3::new(94.0, -10.0, -5.3)),
            ("the store: the cold store", Vec3::new(105.0, -20.3, -10.6)),
            ("the store: the loadmaster's lever", Vec3::new(110.4, 2.6, -10.6)),
            ("the store: the cage", Vec3::new(106.0, 18.0, -10.6)),
            ("the port luggage hall", Vec3::new(107.0, 18.0, 0.0)),
        ]);
        for (level, z) in Part::Hub.decks().iter().enumerate() {
            for side in [1.0, -1.0] {
                for room in 0..6 {
                    let x = 23.0 + room as f32 * 14.0;
                    // its front and its back: a stair's rail once cut a room in two
                    for y in [21.5, 27.0] {
                        let p = Vec3::new(x, side * y, *z);
                        if !t.near(p, 2.5, 0.6) {
                            cut.push(format!("level {level}, room at {p}"));
                        }
                    }
                }
            }
        }
        assert!(cut.is_empty(), "cut off on foot:\n{}", cut.join("\n"));
    }

    /// Every floor of the crew decks, and their rooms, from the tear.
    #[test]
    fn the_crew_decks_can_be_walked() {
        let spots: [(&str, Vec3); 15] = [
            ("street", Vec3::new(46.0, 1.0, 0.0)),
            ("mess", Vec3::new(14.0, 9.0, 0.0)),
            ("galley", Vec3::new(34.0, 12.5, 0.0)),
            ("baths", Vec3::new(52.0, 15.0, -1.7)),
            ("sickbay", Vec3::new(76.0, 17.5, 0.0)),
            ("pictures", Vec3::new(5.0, -12.0, 0.0)),
            ("laundry", Vec3::new(28.0, -10.0, 0.0)),
            ("suits", Vec3::new(46.0, -13.0, 0.0)),
            ("workshop", Vec3::new(65.0, -20.0, 0.0)),
            ("stores", Vec3::new(79.0, -9.0, 0.0)),
            ("first gallery", Vec3::new(30.0, 5.6, 5.2)),
            ("first lane", Vec3::new(40.0, -14.1, 5.2)),
            ("second gallery", Vec3::new(60.0, 5.6, 8.7)),
            ("second lane", Vec3::new(40.0, 14.1, 8.7)),
            ("the cockpit's gallery", Vec3::new(CREW + 3.0, 18.8, 5.2)),
        ];
        let cut: Vec<_> =
            spots.into_iter().filter(|(_, p)| !cockpit().near(*p - Vec3::X * CREW, 1.5, 0.6)).map(|(n, _)| n).collect();
        assert!(cut.is_empty(), "cut off on foot: {}", cut.join(", "));
    }

    /// Up the middle drive's throat, through the drive room, to the main breaker and out of the tear.
    #[test]
    fn the_tail_can_be_walked() {
        let spots: [(&str, Vec3); 7] = [
            ("drive room", Vec3::new(60.0, 1.0, 0.0)),
            ("trench", Vec3::new(75.0, 0.0, -2.1)),
            ("catwalk to port", Vec3::new(55.0, 8.1, 4.2)),
            ("catwalk to starboard", Vec3::new(55.0, -8.1, 4.2)),
            ("switchgear", Vec3::new(95.0, 10.8, 0.0)),
            ("main breaker", Vec3::new(101.0, 0.0, 4.2)),
            ("tear", Vec3::new(105.6, 0.0, 0.0)),
        ];
        let cut: Vec<_> = spots.into_iter().filter(|(_, p)| !tail().near(*p, 1.5, 0.6)).map(|(n, _)| n).collect();
        assert!(cut.is_empty(), "cut off on foot: {}", cut.join(", "));
    }

    /// The stair in each stump goes up to its top deck, and off it you get to the cabins on both sides.
    #[test]
    fn the_torn_cabins_can_be_climbed() {
        let mut cut = Vec::new();
        for (t, x, tops) in [(stumps()[0], 118.5, 4), (stumps()[1], -2.5, 4)] {
            for z in t.parts[0].decks().iter().take(tops) {
                for y in [-8.0f32, 3.0] {
                    let p = Vec3::new(x, if x > 0.0 { y } else { -y }, *z);
                    if !t.near(p, 2.0, 0.6) {
                        cut.push(format!("{} at {p}", t.parts[0].name()));
                    }
                }
            }
        }
        assert!(cut.is_empty(), "cut off on foot:\n{}", cut.join("\n"));
    }

    #[test]
    fn every_corner_of_the_cockpit_can_be_walked_into() {
        let cut = cockpit().cut(&[
            ("the captain's seat", Vec3::new(20.6, -1.2, 0.46)),
            ("the power board", Vec3::new(17.6, 3.4, 0.0)),
            ("the first row", Vec3::new(33.6, 5.0, -1.05)),
            ("the second row", Vec3::new(40.2, -5.0, -2.1)),
            ("the front row", Vec3::new(43.2, 0.0, -3.15)),
            ("the chart room", Vec3::new(12.0, -18.0, 0.0)),
            ("the captain's cabin", Vec3::new(8.0, -6.0, 0.0)),
            ("the core", Vec3::new(12.6, 9.0, 0.0)),
            ("the radio", Vec3::new(8.0, 21.0, 0.0)),
            ("the gallery, port", Vec3::new(12.0, 22.0, 5.2)),
            ("the gallery, middle", Vec3::new(13.6, 0.0, 5.2)),
            ("the gallery, starboard", Vec3::new(12.0, -22.0, 5.2)),
        ]);
        assert!(cut.is_empty(), "cut off on foot:\n{}", cut.join("\n"));
    }

    #[test]
    fn the_whole_cryo_hall_can_be_walked_from_the_break() {
        let (c, d) = (Part::CryoC.along(), Part::CryoD.along());
        let cut = cryo().cut(&[
            ("D: the nave, aft", Vec3::new(d + 2.0, 0.0, 0.0)),
            ("D: the cutters' stage", Vec3::new(d + 22.0, 2.7, 4.4)),
            ("D: the far port alley", Vec3::new(d + 20.0, 10.85, 0.0)),
            ("C: the nave, aft", Vec3::new(c + 2.0, 0.0, 0.0)),
            ("C: the nave, fore", Vec3::new(c + 32.0, 0.0, 0.0)),
            ("C: the port alley, aft", Vec3::new(c + 4.0, 10.85, 0.0)),
            ("C: the port alley, fore", Vec3::new(c + 31.0, 10.85, 0.0)),
            ("C: the second port alley", Vec3::new(c + 17.0, 19.5, 0.0)),
            ("C: the starboard alley, aft", Vec3::new(c + 5.0, -10.85, 0.0)),
            ("C: the starboard alley, fore", Vec3::new(c + 30.0, -10.85, 0.0)),
            ("C: the Well", Vec3::new(c + 20.5, -12.4, 0.0)),
            ("C: the power board", Vec3::new(c + 12.6, -2.9, 0.0)),
            ("low: Waking", Vec3::new(65.0, 3.9, -4.6)),
            ("low: Boarding", Vec3::new(45.0, 4.2, -4.6)),
            ("low: the lockers", Vec3::new(23.0, 4.0, -4.6)),
            ("low: the wall of goodbyes", Vec3::new(23.0, -4.6, -4.6)),
            ("low: under the aft stair", Vec3::new(8.0, 3.0, -4.6)),
            ("B: the watch", Vec3::new(5.0, 0.0, 0.0)),
            ("B: the nave, fore", Vec3::new(32.0, 0.0, 0.0)),
            ("B: the open port aisle", Vec3::new(20.7, 15.0, 0.0)),
            ("B: the open starboard aisle", Vec3::new(26.6, -15.0, 0.0)),
            ("B: the vessels", Vec3::new(1.0, 12.4, 0.0)),
        ]);
        assert!(cut.is_empty(), "cut off on foot:\n{}", cut.join("\n"));
    }

    /// The gaps between the cells' backs in block C are 0.9 m wide, too narrow for the tour's half-metre columns: a player
    /// of full width goes down the middle of each, from ground the tour does reach.
    #[test]
    fn the_service_gaps_in_the_cryo_hall_let_a_player_through() {
        let c = Part::CryoC.along();
        for (y, fore) in [(6.5f32, 9.6f32), (-6.5, 11.9)] {
            let p = |x: f32| bevy(Vec3::new(c + x, y, 0.95));
            let t = cryo().w.trace_box(p(fore), p(1.0), Vec3::new(0.3, 0.85, 0.3));
            assert!(!t.hit() && !t.start_solid, "y {y}: stopped at {}", t.end);
            let end = Vec3::new(c + fore, y, 0.0);
            let open = cryo().foot(end, 7.0).iter().any(|h| h.distance(end) < 0.8);
            assert!(open, "y {y}: its fore end is cut off");
        }
    }

    /// Whoever wants to open a container can stand in front of it.
    #[test]
    fn every_place_to_search_can_be_reached() {
        let mut cut = Vec::new();
        for (part, t) in [hub(), cryo(), cockpit(), tail()]
            .into_iter()
            .chain(stumps())
            .flat_map(|t| t.parts.iter().map(move |p| (*p, t)))
        {
            let all = &part.data().loot;
            let boxes = all.iter().filter(|f| !f.lies()).count();
            assert!(boxes > 10 && all.len() - boxes > 5, "{}: {boxes} of {}", part.name(), all.len());
            for f in all.iter().filter(|f| !f.lies()) {
                let (a, at) = (f.yaw_deg.to_radians(), upright(part).p(f.at));
                let deck = part.decks().iter().rev().copied().find(|d| at.z >= d - 0.05).unwrap_or(0.0);
                let p = (at.truncate() + glam::Vec2::new(a.cos(), a.sin()) * 0.7).extend(deck);
                let front = at + Vec3::new(a.cos(), a.sin(), 0.0) * 0.2;
                let on_foot = t.near(p, 1.1, 0.5) || t.sees(front, 1.9);
                if !on_foot && !t.squeezes_to(front) && !t.sees_by_jet(front, 1.9) && !t.lies_outside(front, 1.9) {
                    cut.push(format!("{}: {} at {} facing {}", part.name(), f.kind, at, f.yaw_deg));
                }
            }
        }
        assert!(cut.is_empty(), "{}:\n{}", cut.len(), cut.join("\n"));
    }

    /// The hull keeps a jetpack in: nothing but the break and the hole in the roof leads out (seen from the axis:
    /// `x` along the hall, `a` round it from port).
    #[test]
    fn each_hull_is_closed_but_for_its_holes() {
        for (name, t, x0, long, high, hole_x, hole_a) in [
            ("the hub", hub(), 18.0, 46, 17.5, 33.0..75.0, 0.15..2.2),
            ("block B", cryo(), 2.0, 16, 16.5, 0.0..0.0, 0.0..0.0),
            ("block C", cryo(), 37.5, 16, 16.5, 40.0..66.0, 0.5..3.05),
        ] {
            let w = &t.w;
            let (mut out, mut n) = (0, 0);
            for i in 0..long {
                for k in 1..60 {
                    let (x, a) = (x0 + 2.0 * i as f32, std::f32::consts::PI * k as f32 / 60.0);
                    let from = Vec3::new(x, 0.0, high);
                    let to = from + Vec3::new(0.0, a.cos(), a.sin() * 0.9) * 70.0;
                    n += 1;
                    if !w.trace_box(bevy(from), bevy(to), Vec3::splat(0.2)).hit() {
                        out += 1;
                        assert!(hole_x.contains(&x) && hole_a.contains(&a), "{name}: a gap at x {x}, angle {a}");
                    }
                }
            }
            assert!(hole_x.is_empty() || out > n / 60, "{name}: the roof's hole is gone: {out} of {n}");
        }
    }
}
