//! The port's fittings ([`Fit`]): what its offices, workshops, stores and ships are filled with. Each is built with its
//! front on -y, inside its collision box, and set down turned by quarter turns.

use super::pieces::placed_mesh;
use crate::harbour::Paint::{self, *};
use crate::harbour::mesh::{ArtMesh, hash01};
use bevy::math::{Vec2, Vec3};
use vetf_map_harbour_front::layout::Fit;

/// Draws `f` in the design box `a..b`, its front turned `turn` quarter turns from south.
pub fn draw(m: &mut ArtMesh, f: Fit, turn: u8, a: Vec3, b: Vec3) {
    let mid = Vec2::new(a.x + b.x, a.y + b.y) / 2.0;
    placed_mesh(m, &mesh(f, hash01(mid.x, mid.y, 5)), mid, turn as f32 * std::f32::consts::FRAC_PI_2, a.z);
}

type P = [f32; 3];

/// A pen in the fitting's own frame: x along its front from its left, y from its front to its back, z up.
struct Pen {
    m: ArtMesh,
    o: Vec3,
}

impl Pen {
    fn v(&self, p: P) -> Vec3 {
        Vec3::from(p) - self.o
    }

    /// A box from corner to corner.
    fn b(&mut self, paint: Paint, a: P, b: P) {
        let (a, b) = (self.v(a), self.v(b));
        self.m.cuboid(paint, a, b);
    }

    fn bar(&mut self, paint: Paint, a: P, b: P, w: f32) {
        let (a, b) = (self.v(a), self.v(b));
        self.m.bar(paint, a, b, w);
    }

    fn cyl(&mut self, paint: Paint, a: P, b: P, r: f32) {
        let (a, b) = (self.v(a), self.v(b));
        let sides = if r < 0.08 {
            6
        } else if r < 0.3 {
            10
        } else {
            16
        };
        self.m.prism(paint, a, b, r, sides);
    }

    fn cone(&mut self, paint: Paint, a: P, b: P, r0: f32, r1: f32) {
        let (a, b) = (self.v(a), self.v(b));
        self.m.frustum(paint, a, b, r0, r1, 10);
    }

    /// Four legs under `z`, inset from a box's corners.
    fn legs(&mut self, paint: Paint, l: f32, w: f32, z: f32, t: f32) {
        for x in [0.03, l - 0.03 - t] {
            for y in [0.03, w - 0.03 - t] {
                self.b(paint, [x, y, 0.0], [x + t, y + t, z]);
            }
        }
    }

    /// Sheets of paper lying at `z`.
    fn sheets(&mut self, n: u32, x: (f32, f32), y: (f32, f32), z: f32) {
        for i in 0..n {
            let (u, v) = (hash01(i as f32, x.1, 3), hash01(y.1, i as f32, 4));
            let (px, py) = (x.0 + (x.1 - x.0 - 0.3) * u, y.0 + (y.1 - y.0 - 0.3) * v);
            let (w, d) = if hash01(u, v, 8) < 0.5 { (0.3, 0.21) } else { (0.21, 0.3) };
            let paint = if i % 5 == 4 { SignTeal } else { CabWhite };
            self.b(paint, [px, py, z], [px + w, py + d, z + 0.0012 * (i + 1) as f32]);
        }
    }

    /// A screen on a foot, facing the front.
    fn screen(&mut self, x: f32, y: f32, z: f32, w: f32) {
        self.b(SteelDark, [x + w / 2.0 - 0.08, y, z], [x + w / 2.0 + 0.08, y + 0.14, z + 0.1]);
        self.b(SteelDark, [x, y + 0.04, z + 0.1], [x + w, y + 0.1, z + 0.44]);
        self.b(Glass, [x + 0.03, y + 0.03, z + 0.13], [x + w - 0.03, y + 0.04, z + 0.41]);
    }

    /// Cartons along a shelf: up to `n` of them between `x0` and `x1`.
    fn cartons(&mut self, n: u32, x: (f32, f32), y: (f32, f32), z: f32, h: f32, salt: u32) {
        let w = (x.1 - x.0) / n as f32;
        for i in 0..n {
            let k = hash01(i as f32, z, salt);
            if k < 0.16 {
                continue;
            }
            let x = x.0 + w * i as f32;
            let paint = [Cardboard, Cardboard, SignTeal, Wood, RackBlue, Cardboard][(k * 5.99) as usize];
            self.b(paint, [x + 0.02, y.0, z], [x + w - 0.03, y.1, z + h * (0.55 + 0.45 * k)]);
            self.b(CabWhite, [x + w * 0.3, y.0 - 0.006, z + 0.06], [x + w * 0.6, y.0, z + 0.14]);
        }
    }
}

/// `f` about the middle of its footprint; `k` (0 to 1) picks between like things.
pub fn mesh(f: Fit, k: f32) -> ArtMesh {
    let (l, w, _) = f.size();
    let mut p = Pen { m: ArtMesh::default(), o: Vec3::new(l / 2.0, w / 2.0, 0.0) };
    use Fit as F;
    match f {
        F::Desk
        | F::Chair
        | F::Cabinets
        | F::Shelves
        | F::Lockers
        | F::Board
        | F::MapBoard
        | F::Safe
        | F::Sofa
        | F::Plant
        | F::Papers
        | F::Kitbag => office(&mut p, f, k),
        F::Workbench
        | F::Lathe
        | F::Drill
        | F::ToolTrolley
        | F::Welder
        | F::SparesRack
        | F::Engine
        | F::Press
        | F::HookBlock
        | F::CraneBogie
        | F::SpareSpreader => workshop(&mut p, f),
        F::Conveyor | F::SortHead | F::PackTable | F::Wrapper | F::RollCage => freight(&mut p, f, k),
        F::MessTable | F::Counter | F::Range | F::Fridge | F::Sink | F::Showers | F::Washer | F::CoatRack => {
            canteen(&mut p, f, k)
        }
        F::Switchgear | F::Transformer | F::Batteries => power(&mut p, f),
        F::MainEngine
        | F::Boiler
        | F::Pump
        | F::ControlDesk
        | F::RadioRack
        | F::ChartTable
        | F::Radar
        | F::Bed
        | F::Windlass
        | F::Winch
        | F::Bitts
        | F::Vent => ship(&mut p, f),
        F::ColdShelf | F::MedCrates | F::Condenser | F::XRay | F::Seized | F::Turnstile | F::Unmarked => {
            stores(&mut p, f, k)
        }
    }
    p.m
}

fn office(q: &mut Pen, f: Fit, k: f32) {
    let (l, w, h) = f.size();
    match f {
        Fit::Desk => {
            q.b(Wood, [0.0, 0.0, h - 0.05], [l, w, h]);
            q.legs(SteelDark, l, w, h - 0.05, 0.05);
            q.b(Steel, [l - 0.48, 0.06, 0.12], [l - 0.06, w - 0.06, h - 0.05]);
            for z in [0.16, 0.37, 0.56] {
                q.b(CabWhite, [l - 0.46, 0.04, z], [l - 0.08, 0.06, z + 0.14]);
            }
            q.screen(0.3, 0.46, h, 0.62);
            q.b(SteelDark, [0.34, 0.18, h], [0.82, 0.34, h + 0.025]);
            q.sheets(4, (0.9, 1.56), (0.08, 0.76), h);
            q.cyl(SignCoral, [1.14, 0.66, h], [1.14, 0.66, h + 0.11], 0.04);
        }
        Fit::Chair => {
            q.cyl(SteelDark, [0.3, 0.3, 0.04], [0.3, 0.3, 0.44], 0.035);
            for (x, y) in [(0.06, 0.06), (0.54, 0.06), (0.06, 0.54), (0.54, 0.54)] {
                q.bar(SteelDark, [0.3, 0.3, 0.1], [x, y, 0.04], 0.05);
            }
            let c = if k < 0.5 { SignTeal } else { SteelDark };
            q.b(c, [0.07, 0.07, 0.44], [0.53, 0.53, 0.52]);
            q.b(c, [0.1, 0.5, 0.58], [0.5, 0.56, h]);
            q.bar(SteelDark, [0.3, 0.5, 0.48], [0.3, 0.55, 0.64], 0.05);
        }
        Fit::Cabinets => {
            q.b(Steel, [0.0, 0.03, 0.0], [l, w, h]);
            for i in 0..3 {
                let x = 0.02 + i as f32 * 0.46;
                for d in 0..4 {
                    let z = 0.06 + d as f32 * 0.32;
                    q.b(if d % 2 == 0 { CabWhite } else { HouseCream }, [x, 0.0, z], [x + 0.43, 0.03, z + 0.29]);
                    q.b(SteelDark, [x + 0.14, -0.015, z + 0.2], [x + 0.3, 0.0, z + 0.23]);
                }
            }
            q.b(Cardboard, [0.1, 0.1, h], [0.5, 0.42, h + 0.28]);
        }
        Fit::Shelves => {
            for x in [0.0, l / 2.0 - 0.02, l - 0.04] {
                q.b(SteelDark, [x, 0.0, 0.0], [x + 0.04, w, h]);
            }
            for i in 0..5u32 {
                let z = 0.08 + i as f32 * 0.46;
                q.b(Steel, [0.004, 0.004, z], [l - 0.004, w - 0.004, z + 0.03]);
                if i < 4 {
                    q.cartons(6, (0.05, l - 0.05), (0.05, w - 0.04), z + 0.03, 0.36, 20 + i + (k * 90.0) as u32);
                }
            }
        }
        Fit::Lockers => {
            let c = [SignTeal, StsBlue, Olive][(k * 2.99) as usize];
            q.b(SteelDark, [0.0, 0.05, 0.0], [l, w, 0.1]);
            q.b(SteelDark, [0.0, 0.05, 0.1], [l, w, h]);
            for i in 0..6 {
                let x = 0.3 * i as f32;
                // one door never shut, something still in it
                if i == 2 {
                    q.b(Inside, [x + 0.035, 0.04, 0.14], [x + 0.28, 0.056, h - 0.04]);
                    q.b(SignCoral, [x + 0.05, 0.02, 0.16], [x + 0.24, 0.05, 0.6]);
                    q.b(c, [x + 0.01, 0.0, 0.12], [x + 0.03, 0.05, h - 0.02]);
                    continue;
                }
                q.b(c, [x + 0.01, 0.01, 0.12], [x + 0.29, 0.05, h - 0.02]);
                for z in [1.52, 1.6, 1.68] {
                    q.b(SteelDark, [x + 0.07, 0.0, z], [x + 0.22, 0.01, z + 0.025]);
                }
                q.b(LineWhite, [x + 0.1, 0.0, 1.38], [x + 0.19, 0.01, 1.44]);
                q.b(Steel, [x + 0.23, -0.01, 0.95], [x + 0.26, 0.01, 1.08]);
            }
        }
        Fit::Board => {
            q.b(WoodDark, [0.0, 0.03, 0.0], [l, w, h]);
            q.b(Cardboard, [0.05, 0.022, 0.05], [l - 0.05, 0.03, h - 0.05]);
            for i in 0..8u32 {
                let (u, v) = (hash01(i as f32, k, 6), hash01(k, i as f32, 7));
                let (x, z) = (0.1 + u * (l - 0.45), 0.1 + v * (h - 0.48));
                let c = [CabWhite, CabWhite, LineYellow, SignCoral, CabWhite, SignTeal][i as usize % 6];
                let y = 0.018 - 0.004 * i as f32;
                q.b(c, [x, y, z], [x + 0.2, y + 0.003, z + 0.27]);
                for j in 0..3 {
                    let zz = z + 0.06 + 0.06 * j as f32;
                    q.b(SteelDark, [x + 0.03, y - 0.001, zz], [x + 0.16, y, zz + 0.012]);
                }
            }
        }
        Fit::MapBoard => {
            // the berths from above: the sea, the quay, the yards, the way in
            q.b(WoodDark, [0.0, 0.03, 0.0], [l, w, h]);
            q.b(StsBlue, [0.05, 0.02, h * 0.55], [l - 0.05, 0.03, h - 0.05]);
            q.b(Sand, [0.05, 0.02, 0.05], [l - 0.05, 0.03, h * 0.55]);
            q.b(Asphalt, [0.05, 0.015, h * 0.2], [l - 0.05, 0.02, h * 0.26]);
            q.b(HullBlue, [l * 0.5, 0.015, h * 0.58], [l * 0.9, 0.02, h * 0.68]);
            for (i, c) in [SignCoral, SignTeal, LineYellow, HouseCream, SignCoral].into_iter().enumerate() {
                let x = 0.2 + i as f32 * 0.42;
                q.b(c, [x, 0.013, h * 0.32], [x + 0.3, 0.02, h * 0.48]);
            }
            q.bar(HullRed, [0.3, 0.008, h * 0.85], [l * 0.55, 0.008, h * 0.72], 0.016);
            q.bar(HullRed, [l * 0.55, 0.008, h * 0.72], [l - 0.12, 0.008, h * 0.6], 0.016);
        }
        Fit::Safe => {
            q.b(SteelDark, [0.0, 0.06, 0.0], [l, w, h]);
            q.b(Inside, [0.08, 0.05, 0.1], [l - 0.08, 0.065, h - 0.1]);
            // its door stands open
            q.b(Steel, [0.0, 0.0, 0.08], [0.08, 0.06, h - 0.08]);
            q.b(Steel, [l - 0.09, 0.02, 0.08], [l, 0.06, h - 0.08]);
            q.cyl(Brass, [0.04, 0.0, h * 0.5], [0.04, -0.02, h * 0.5], 0.07);
            q.sheets(3, (0.1, l - 0.1), (0.1, 0.6), h);
        }
        Fit::Sofa => {
            let c = if k < 0.5 { SignTeal } else { SignCoral };
            q.b(SteelDark, [0.06, 0.06, 0.0], [l - 0.06, w - 0.06, 0.12]);
            q.b(c, [0.0, 0.0, 0.12], [l, w, 0.36]);
            q.b(c, [0.0, w - 0.22, 0.36], [l, w, h]);
            for x in [0.0, l - 0.18] {
                q.b(c, [x, 0.0, 0.36], [x + 0.18, w - 0.22, 0.58]);
            }
            for x in [0.2, l / 2.0 + 0.01] {
                q.b(HouseCream, [x, 0.02, 0.36], [x + l / 2.0 - 0.21, w - 0.24, 0.45]);
            }
        }
        Fit::Plant => {
            q.cone(SignCoral, [0.3, 0.3, 0.0], [0.3, 0.3, 0.4], 0.17, 0.23);
            q.cyl(Trunk, [0.3, 0.3, 0.36], [0.3, 0.3, 0.6], 0.04);
            for i in 0..7 {
                let a = i as f32 * 0.9;
                let (x, y) = (0.3 + a.cos() * 0.22, 0.3 + a.sin() * 0.22);
                let z = 0.85 + 0.1 * (i % 3) as f32;
                let c = if i % 2 == 0 { Leaf } else { LeafLight };
                q.bar(c, [0.3, 0.3, 0.5], [x, y, z], 0.09);
                q.bar(c, [x, y, z], [0.3 + a.cos() * 0.28, 0.3 + a.sin() * 0.28, z - 0.12], 0.07);
            }
        }
        Fit::Papers => q.sheets(9, (0.0, l), (0.0, w), 0.002),
        _ => {
            let c = if k < 0.5 { Olive } else { SignCoral };
            q.b(c, [0.08, 0.04, 0.0], [l - 0.08, w - 0.04, h * 0.8]);
            for x in [0.0, l - 0.08] {
                q.b(c, [x, 0.08, 0.04], [x + 0.08, w - 0.08, h * 0.66]);
            }
            q.b(SteelDark, [0.1, w / 2.0 - 0.015, h * 0.8], [l - 0.1, w / 2.0 + 0.015, h * 0.82]);
            for y in [0.12, w - 0.16] {
                q.bar(SteelDark, [0.22, y, h * 0.78], [0.32, y, h], 0.035);
                q.bar(SteelDark, [0.32, y, h], [0.5, y, h], 0.035);
                q.bar(SteelDark, [0.5, y, h], [0.6, y, h * 0.78], 0.035);
            }
        }
    }
}

fn workshop(q: &mut Pen, f: Fit) {
    let (l, w, h) = f.size();
    match f {
        Fit::Workbench => {
            q.b(Wood, [0.0, 0.0, 0.88], [l, w, 0.96]);
            q.legs(StsBlue, l, w, 0.88, 0.08);
            q.b(Steel, [0.12, 0.08, 0.3], [l - 0.65, w - 0.06, 0.34]);
            q.b(StsBlue, [l - 0.6, 0.04, 0.46], [l - 0.12, w - 0.12, 0.88]);
            for z in [0.5, 0.63, 0.76] {
                q.b(Steel, [l - 0.56, 0.02, z], [l - 0.16, 0.04, z + 0.1]);
            }
            // the board behind it, its tools on their hooks
            q.b(Steel, [0.0, w - 0.05, 0.96], [l, w, 1.9]);
            for i in 0..7 {
                let x = 0.16 + i as f32 * 0.31;
                let c = [SteelDark, SignCoral, SteelDark, LineYellow][i % 4];
                q.b(c, [x, w - 0.08, 1.2], [x + 0.05, w - 0.05, 1.56]);
                q.b(SteelDark, [x - 0.05, w - 0.08, 1.56], [x + 0.1, w - 0.05, 1.68]);
            }
            // the vice with a part in it, a tool box, a can
            q.b(SteelDark, [0.3, 0.02, 0.96], [0.56, 0.3, 1.1]);
            for y in [0.04, 0.2] {
                q.b(SteelDark, [0.34, y, 1.1], [0.52, y + 0.08, 1.22]);
            }
            q.b(Brass, [0.26, 0.12, 1.12], [0.6, 0.2, 1.2]);
            q.b(SignCoral, [1.2, 0.2, 0.96], [1.62, 0.44, 1.16]);
            q.bar(SteelDark, [1.24, 0.32, 1.22], [1.58, 0.32, 1.22], 0.03);
            q.cyl(LineYellow, [1.9, 0.3, 0.96], [1.9, 0.3, 1.2], 0.07);
        }
        Fit::Lathe => {
            q.b(Olive, [0.0, 0.1, 0.0], [0.7, w, 0.8]);
            q.b(Olive, [l - 0.6, 0.1, 0.0], [l, w, 0.8]);
            q.b(SteelDark, [0.7, 0.3, 0.3], [l - 0.6, w - 0.1, 0.46]);
            q.b(Steel, [0.0, 0.2, 0.8], [l, w - 0.15, 0.92]);
            q.b(Olive, [0.0, 0.15, 0.92], [0.72, w - 0.1, h]);
            q.cyl(SteelDark, [0.72, 0.5, 1.2], [0.86, 0.5, 1.2], 0.2);
            q.cyl(Steel, [0.86, 0.5, 1.2], [2.1, 0.5, 1.2], 0.06);
            q.b(Olive, [2.1, 0.3, 0.92], [2.5, 0.7, 1.32]);
            q.b(Steel, [1.2, 0.1, 0.92], [1.6, 0.75, 1.06]);
            q.cyl(Steel, [1.4, 0.1, 0.94], [1.4, 0.04, 0.94], 0.12);
            for (i, c) in [SignCoral, LineYellow, SignTeal].into_iter().enumerate() {
                let x = 0.14 + i as f32 * 0.18;
                q.cyl(c, [x, 0.15, 1.26], [x, 0.12, 1.26], 0.05);
            }
        }
        Fit::Drill => {
            q.b(SteelDark, [0.08, 0.05, 0.0], [l - 0.08, w - 0.02, 0.1]);
            q.cyl(Steel, [0.4, 0.62, 0.1], [0.4, 0.62, 1.4], 0.08);
            q.b(StsBlue, [0.18, 0.12, 1.4], [0.62, 0.76, h - 0.1]);
            q.b(SteelDark, [0.24, 0.5, h - 0.1], [0.56, 0.74, h]);
            q.b(SteelDark, [0.16, 0.08, 0.82], [0.64, 0.54, 0.9]);
            q.cyl(Steel, [0.4, 0.28, 1.1], [0.4, 0.28, 1.4], 0.04);
            for a in 0..3 {
                let t = a as f32 * 2.1;
                q.bar(Steel, [0.62, 0.34, 1.6], [0.7, 0.34 + 0.18 * t.cos(), 1.6 + 0.18 * t.sin()], 0.025);
            }
        }
        Fit::ToolTrolley => {
            q.b(SignCoral, [0.04, 0.02, 0.14], [l - 0.04, w, 0.86]);
            for i in 0..5 {
                let z = 0.18 + i as f32 * 0.135;
                q.b(Steel, [0.08, 0.0, z], [l - 0.08, 0.02, z + 0.115]);
            }
            q.b(SteelDark, [0.04, 0.02, 0.86], [l - 0.04, w, 0.9]);
            q.b(Steel, [0.16, 0.12, 0.9], [0.5, 0.18, 0.93]);
            q.b(LineYellow, [0.56, 0.1, 0.9], [0.78, 0.36, h]);
            for x in [0.12, l - 0.12] {
                for y in [0.1, w - 0.1] {
                    q.cyl(Rubber, [x - 0.02, y, 0.07], [x + 0.02, y, 0.07], 0.07);
                }
            }
        }
        Fit::Welder => {
            q.b(SteelDark, [0.0, 0.1, 0.1], [l, w, 0.18]);
            q.b(LineYellow, [0.05, 0.12, 0.18], [0.6, w - 0.04, 0.8]);
            q.b(SteelDark, [0.1, 0.1, 0.5], [0.55, 0.12, 0.74]);
            for x in [0.22, 0.42] {
                q.cyl(CabWhite, [x, 0.1, 0.62], [x, 0.08, 0.62], 0.06);
            }
            q.cyl(SignTeal, [0.76, 0.34, 0.18], [0.76, 0.34, 0.96], 0.12);
            q.cyl(Brass, [0.76, 0.34, 0.96], [0.76, 0.34, h], 0.04);
            for x in [0.12, 0.78] {
                q.cyl(Rubber, [x, 0.03, 0.11], [x, 0.1, 0.11], 0.11);
            }
            q.bar(Rubber, [0.5, 0.08, 0.4], [0.6, 0.02, 0.12], 0.03);
        }
        Fit::SparesRack => {
            for x in [0.0, l - 0.07] {
                for y in [0.0, w - 0.07] {
                    q.b(RackBlue, [x, y, 0.0], [x + 0.07, y + 0.07, h]);
                }
            }
            for (i, z) in [0.12, 0.8, 1.45, 2.06].into_iter().enumerate() {
                for y in [0.004, w - 0.054] {
                    q.b(RackOrange, [0.07, y, z], [l - 0.07, y + 0.05, z + 0.09]);
                }
                q.b(Steel, [0.07, 0.054, z + 0.04], [l - 0.07, w - 0.054, z + 0.085]);
                if i == 1 {
                    q.cartons(5, (0.1, l - 0.1), (0.08, 0.6), z + 0.09, 0.42, 41);
                }
            }
            for (x, r) in [(0.4, 0.24), (1.0, 0.28), (1.66, 0.22)] {
                q.cyl(SteelDark, [x, 0.1, 0.21 + r], [x, 0.6, 0.21 + r], r);
                q.cyl(Steel, [x, 0.08, 0.21 + r], [x, 0.1, 0.21 + r], r * 0.45);
            }
            for x in [0.2, 0.75, 1.3, 1.85] {
                q.b(CraneYellow, [x, 0.12, 1.54], [x + 0.36, 0.66, 1.8]);
            }
        }
        Fit::Engine => {
            for x in [0.2, l - 0.3] {
                q.b(CraneYellow, [x, 0.0, 0.0], [x + 0.1, w, 0.4]);
            }
            q.b(SteelDark, [0.1, 0.25, 0.4], [l - 0.1, w - 0.25, 0.95]);
            q.b(Steel, [0.2, 0.3, 0.95], [l - 0.2, w - 0.3, 1.25]);
            for i in 0..4 {
                let x = 0.34 + i as f32 * 0.42;
                q.b(SignTeal, [x, 0.36, 1.25], [x + 0.28, w - 0.36, 1.42]);
                q.cyl(Brass, [x + 0.14, 0.3, 1.08], [x + 0.14, 0.18, 0.92], 0.05);
            }
            q.cyl(Steel, [0.1, 0.7, 0.75], [0.0, 0.7, 0.75], 0.34);
            q.cyl(SteelDark, [l - 0.1, 0.5, 0.76], [l, 0.5, 0.76], 0.16);
            q.bar(SteelDark, [0.3, 0.16, 1.1], [l - 0.4, 0.16, 1.1], 0.12);
            q.cyl(CabWhite, [0.5, 0.7, 1.5], [1.2, 0.7, 1.5], 0.1);
        }
        Fit::Press => {
            for x in [0.0, l - 0.2] {
                q.b(StsBlue, [x, 0.2, 0.0], [x + 0.2, w - 0.2, h]);
            }
            q.b(StsBlue, [0.2, 0.25, h - 0.4], [l - 0.2, w - 0.25, h]);
            q.b(SteelDark, [0.2, 0.1, 0.7], [l - 0.2, w - 0.1, 0.86]);
            q.cyl(Steel, [0.8, 0.5, 1.2], [0.8, 0.5, h - 0.4], 0.12);
            q.b(Hazard, [0.55, 0.3, 1.08], [1.05, 0.7, 1.2]);
            q.b(SteelDark, [l - 0.16, 0.02, 1.0], [l, 0.2, 1.4]);
            q.cyl(SignCoral, [l - 0.08, 0.02, 1.3], [l - 0.08, 0.0, 1.3], 0.05);
        }
        Fit::HookBlock => {
            for x in [0.0, l - 0.15] {
                q.b(Wood, [x, 0.0, 0.0], [x + 0.15, w, 0.12]);
            }
            for x in [0.06, l - 0.12] {
                q.b(Steel, [x, 0.42, 0.12], [x + 0.06, 0.58, 0.9]);
            }
            q.b(CraneYellow, [0.1, 0.1, 0.9], [l - 0.1, w - 0.1, h - 0.4]);
            q.b(Hazard, [0.08, 0.08, 1.0], [l - 0.08, w - 0.08, 1.12]);
            for y in [0.22, 0.5, 0.78] {
                q.cyl(SteelDark, [0.7, y - 0.07, 1.42], [0.7, y + 0.07, 1.42], 0.38);
            }
            q.cyl(SteelDark, [0.7, 0.5, 0.6], [0.7, 0.5, 0.9], 0.12);
            let hook = [[0.7, 0.5, 0.62], [0.42, 0.5, 0.44], [0.46, 0.5, 0.18], [0.74, 0.5, 0.09], [0.98, 0.5, 0.3]];
            for s in hook.windows(2) {
                q.bar(SteelDark, s[0], s[1], 0.15);
            }
        }
        Fit::CraneBogie => {
            q.b(CraneYellow, [0.1, 0.2, 0.5], [l - 0.1, w - 0.2, 0.95]);
            q.b(CraneYellow, [1.2, 0.1, 0.95], [2.0, w - 0.1, h]);
            for x in [0.45, 1.15, 2.05, 2.75] {
                q.cyl(SteelDark, [x, 0.36, 0.34], [x, w - 0.36, 0.34], 0.34);
                q.cyl(Steel, [x, 0.3, 0.34], [x, 0.36, 0.34], 0.14);
                q.b(CraneYellow, [x - 0.1, 0.21, 0.3], [x + 0.1, 0.3, 0.5]);
            }
            q.b(StsBlue, [0.3, 0.0, 0.5], [0.9, 0.2, 0.86]);
            for x in [0.0, l - 0.1] {
                q.b(Hazard, [x, 0.2, 0.5], [x + 0.1, w - 0.2, 0.9]);
            }
        }
        _ => {
            // a spare spreader on its trestles
            for x in [0.6, l - 1.0] {
                q.b(WoodDark, [x, 0.1, 0.0], [x + 0.4, w - 0.1, 0.35]);
            }
            for y in [0.3, w - 0.6] {
                q.b(CraneYellow, [0.2, y, 0.35], [l - 0.2, y + 0.3, 0.7]);
            }
            for x in [0.0, l - 0.35] {
                q.b(CraneYellow, [x, 0.0, 0.4], [x + 0.35, w, 0.75]);
                for y in [0.0, w - 0.2] {
                    q.b(SteelDark, [x + 0.08, y, 0.2], [x + 0.28, y + 0.2, 0.4]);
                }
            }
            q.b(CraneYellow, [l / 2.0 - 0.8, 0.31, 0.7], [l / 2.0 + 0.8, w - 0.31, 0.85]);
            for y in [0.6, 1.25, 1.9] {
                q.cyl(SteelDark, [l / 2.0 - 0.08, y, 0.92], [l / 2.0 + 0.08, y, 0.92], 0.18);
            }
            q.b(Hazard, [l / 2.0 - 1.0, 0.31, 0.7], [l / 2.0 - 0.8, w - 0.31, 0.84]);
        }
    }
}

fn freight(q: &mut Pen, f: Fit, k: f32) {
    let (l, w, h) = f.size();
    match f {
        Fit::Conveyor => {
            for x in [0.2, 1.9, l - 0.3] {
                for y in [0.07, w - 0.15] {
                    q.b(SteelDark, [x, y, 0.0], [x + 0.08, y + 0.08, 0.66]);
                }
                q.b(SteelDark, [x + 0.01, 0.15, 0.2], [x + 0.07, w - 0.15, 0.26]);
            }
            for y in [0.0, w - 0.07] {
                q.b(CraneYellow, [0.0, y, 0.6], [l, y + 0.07, h - 0.05]);
            }
            q.b(Rubber, [0.02, 0.07, 0.66], [l - 0.02, w - 0.07, 0.74]);
            for i in 0..16 {
                let x = 0.13 + i as f32 * 0.25;
                q.b(Steel, [x - 0.02, 0.07, 0.74], [x + 0.02, w - 0.07, 0.755]);
            }
            // what was on it when it stopped
            for i in 0..3u32 {
                let u = hash01(k, i as f32, 12);
                let x = 0.3 + i as f32 * 1.2 + u * 0.4;
                let s = 0.3 + 0.2 * hash01(i as f32, k, 13);
                q.b(
                    if i == 1 { SignTeal } else { Cardboard },
                    [x, 0.22, 0.755],
                    [x + s + 0.15, 0.22 + s, 0.755 + s * 0.7],
                );
                q.b(Wrap, [x + s * 0.5, 0.215, 0.76], [x + s * 0.5 + 0.06, 0.225 + s, 0.765 + s * 0.7]);
            }
        }
        Fit::SortHead => {
            for x in [0.0, l - 0.2] {
                for y in [0.0, w - 0.28] {
                    q.b(CabWhite, [x, y, 0.0], [x + 0.2, y + 0.28, h - 0.3]);
                    q.b(Hazard, [x - 0.005, y - 0.005, 0.1], [x + 0.205, y + 0.285, 0.5]);
                }
            }
            q.b(CabWhite, [0.0, 0.0, h - 0.3], [l, w, h]);
            q.b(SignTeal, [0.02, -0.01, h - 0.24], [l - 0.02, 0.0, h - 0.08]);
            q.b(Rubber, [0.0, 0.37, 0.66], [l, w - 0.37, 0.74]);
            for x in [0.1, l - 0.2] {
                q.b(SteelDark, [x, 0.4, 0.0], [x + 0.1, w - 0.4, 0.66]);
            }
            q.b(SteelDark, [0.3, 0.6, 1.5], [l - 0.3, 1.0, h - 0.3]);
            q.b(Lamp, [0.4, 0.66, 1.46], [l - 0.4, 0.94, 1.5]);
            for (i, c) in [TailRed, LineYellow, SignTeal].into_iter().enumerate() {
                q.cyl(c, [0.1, 0.14, h + 0.1 * i as f32], [0.1, 0.14, h + 0.1 * (i + 1) as f32], 0.06);
            }
        }
        Fit::PackTable => {
            q.b(Wood, [0.0, 0.0, h - 0.06], [l, w, h]);
            q.legs(Steel, l, w, h - 0.06, 0.07);
            q.b(Steel, [0.1, 0.1, 0.14], [l - 0.1, w - 0.1, 0.2]);
            q.b(Cardboard, [0.14, 0.14, 0.2], [l - 0.3, w - 0.14, 0.5]);
            q.b(Cardboard, [0.2, 0.3, h], [0.8, 0.8, h + 0.36]);
            q.b(Cardboard, [0.2, 0.1, h + 0.3], [0.8, 0.3, h + 0.34]);
            q.cyl(Wrap, [1.1, 0.84, h + 0.14], [1.7, 0.84, h + 0.14], 0.13);
            for x in [1.05, 1.7] {
                q.b(SteelDark, [x, 0.78, h], [x + 0.05, 0.9, h + 0.2]);
            }
            q.b(SignCoral, [1.9, 0.2, h], [2.1, 0.32, h + 0.1]);
            q.sheets(3, (1.0, 1.7), (0.1, 0.7), h);
        }
        Fit::Wrapper => {
            q.cyl(SteelDark, [0.8, 0.8, 0.0], [0.8, 0.8, 0.12], 0.78);
            q.b(Wood, [0.3, 0.3, 0.12], [1.3, 1.3, 0.24]);
            q.b(Cardboard, [0.35, 0.35, 0.24], [1.25, 1.25, 1.3]);
            q.b(Wrap, [0.33, 0.33, 0.3], [1.27, 1.27, 0.95]);
            q.b(LineYellow, [1.8, 0.5, 0.0], [2.1, 1.1, h]);
            q.b(SteelDark, [1.62, 0.6, 0.8], [1.8, 1.0, 1.3]);
            q.cyl(Wrap, [1.66, 0.8, 1.3], [1.66, 0.8, 1.7], 0.08);
            q.b(SteelDark, [1.82, 0.3, 1.1], [2.08, 0.5, 1.5]);
            q.b(Glass, [1.86, 0.29, 1.28], [2.04, 0.3, 1.44]);
        }
        _ => {
            q.b(SteelDark, [0.0, 0.0, 0.16], [l, w, 0.22]);
            for x in [0.1, l - 0.1] {
                for y in [0.1, w - 0.1] {
                    q.cyl(Rubber, [x - 0.03, y, 0.08], [x + 0.03, y, 0.08], 0.08);
                }
            }
            for x in [0.0, l - 0.03] {
                for i in 0..5 {
                    let y = i as f32 * (w - 0.03) / 4.0;
                    q.b(Steel, [x, y, 0.22], [x + 0.03, y + 0.03, h]);
                }
                for z in [0.7, 1.2, h - 0.04] {
                    q.b(Steel, [x + 0.004, 0.004, z], [x + 0.026, w - 0.004, z + 0.03]);
                }
            }
            for i in 1..6 {
                let x = i as f32 * l / 6.0;
                q.b(Steel, [x, w - 0.03, 0.22], [x + 0.03, w, h - 0.05]);
            }
            q.b(Cardboard, [0.08, 0.1, 0.22], [0.66, 0.8, 0.7]);
            q.b(SignTeal, [0.7, 0.16, 0.22], [1.1, 0.7, 0.56]);
            q.b(Cardboard, [0.2, 0.16, 0.7], [1.0, 0.76, 0.7 + 0.5 * k.max(0.3)]);
        }
    }
}

fn canteen(q: &mut Pen, f: Fit, k: f32) {
    let (l, w, h) = f.size();
    match f {
        Fit::MessTable => {
            q.b(CabWhite, [0.0, 0.45, h - 0.05], [l, w - 0.45, h]);
            let c = if k < 0.5 { SignCoral } else { SignTeal };
            for x in [0.3, l - 0.4] {
                q.b(Steel, [x, 0.78, 0.06], [x + 0.1, 0.92, h - 0.05]);
                q.b(Steel, [x, 0.1, 0.0], [x + 0.1, w - 0.1, 0.06]);
            }
            for y in [0.0, w - 0.34] {
                q.b(c, [0.05, y, 0.42], [l - 0.05, y + 0.34, 0.47]);
                for x in [0.32, l - 0.38] {
                    q.b(Steel, [x, y + 0.13, 0.06], [x + 0.06, y + 0.2, 0.42]);
                }
            }
            for (i, x) in [0.4, 1.0, 1.55].into_iter().enumerate() {
                let y = if i % 2 == 0 { 0.66 } else { 1.04 };
                q.cyl(Steel, [x, y, h], [x, y, h + 0.02], 0.13);
                q.cyl(if i == 1 { SignCoral } else { SignTeal }, [x + 0.22, y, h], [x + 0.22, y, h + 0.1], 0.04);
            }
        }
        Fit::Counter => {
            q.b(SteelDark, [0.02, 0.1, 0.0], [l - 0.02, w - 0.1, 0.12]);
            q.b(SignTeal, [0.02, 0.06, 0.12], [l - 0.02, w - 0.06, h - 0.08]);
            for i in 0..6 {
                let x = i as f32 * l / 6.0;
                q.b(CabWhite, [x + 0.04, 0.04, 0.2], [x + l / 6.0 - 0.04, 0.06, h - 0.16]);
            }
            q.b(Steel, [0.0, 0.0, h - 0.08], [l, w, h]);
            q.b(SteelDark, [0.3, 0.24, h], [0.9, 0.6, h + 0.06]);
            q.b(Brass, [0.34, 0.28, h + 0.05], [0.6, 0.56, h + 0.07]);
            q.b(SteelDark, [2.2, 0.2, h], [2.6, 0.6, h + 0.24]);
            q.b(Glass, [2.24, 0.19, h + 0.1], [2.56, 0.2, h + 0.22]);
            for x in [1.3, 1.45, 1.6] {
                q.cyl(CabWhite, [x, 0.5, h], [x, 0.5, h + 0.14], 0.06);
            }
        }
        Fit::Range => {
            q.b(SteelDark, [0.02, 0.08, 0.0], [l - 0.02, w, 0.1]);
            q.b(Steel, [0.0, 0.04, 0.1], [l, w, h]);
            for x in [0.06, l / 2.0 + 0.03] {
                q.b(SteelDark, [x, 0.02, 0.16], [x + l / 2.0 - 0.09, 0.04, 0.68]);
                q.b(Glass, [x + 0.12, 0.01, 0.28], [x + l / 2.0 - 0.21, 0.02, 0.52]);
                q.b(CabWhite, [x + 0.06, 0.0, 0.6], [x + l / 2.0 - 0.15, 0.02, 0.63]);
            }
            for i in 0..4 {
                let (x, y) = (0.3 + (i % 2) as f32 * 1.1, 0.24 + (i / 2) as f32 * 0.34);
                q.cyl(SteelDark, [x, y, h], [x, y, h + 0.025], 0.14);
            }
            q.cyl(Steel, [0.3, 0.58, h + 0.025], [0.3, 0.58, h + 0.27], 0.15);
            q.cyl(SignCoral, [1.4, 0.24, h + 0.025], [1.4, 0.24, h + 0.1], 0.17);
            // the splash plate and the hood over it
            q.b(Steel, [0.0, w - 0.03, h], [l, w, 1.95]);
            q.b(Steel, [0.0, 0.1, 1.95], [l, w, 2.15]);
            q.b(Steel, [0.5, 0.4, 2.15], [l - 0.5, w, 2.6]);
        }
        Fit::Fridge => {
            q.b(SteelDark, [0.03, 0.08, 0.0], [l - 0.03, w - 0.03, 0.06]);
            q.b(CabWhite, [0.0, 0.05, 0.06], [l, w, h]);
            q.b(Steel, [0.01, 0.0, 0.08], [l - 0.01, 0.05, 1.25]);
            q.b(Steel, [0.01, 0.0, 1.28], [l - 0.01, 0.05, h - 0.01]);
            for (a, b) in [(0.8, 1.18), (1.34, 1.6)] {
                q.b(SteelDark, [0.06, -0.03, a], [0.09, 0.0, b]);
            }
            q.b(LineYellow, [0.36, -0.005, 1.5], [0.5, 0.0, 1.64]);
            q.b(SignCoral, [0.56, -0.005, 1.42], [0.72, 0.0, 1.66]);
        }
        Fit::Sink => {
            q.b(Steel, [0.0, 0.0, h - 0.06], [l, w, h]);
            q.b(CabWhite, [0.04, 0.06, 0.0], [l - 0.04, w, h - 0.06]);
            for i in 0..3 {
                let x = 0.06 + i as f32 * 0.5;
                q.b(Steel, [x, 0.03, 0.12], [x + 0.47, 0.06, h - 0.1]);
                q.b(SteelDark, [x + 0.38, 0.015, 0.5], [x + 0.41, 0.03, 0.66]);
            }
            for x in [0.16, 0.86] {
                q.b(SteelDark, [x, 0.12, h], [x + 0.56, 0.52, h + 0.006]);
                q.bar(Steel, [x + 0.28, 0.62, h], [x + 0.28, 0.62, h + 0.3], 0.04);
                q.bar(Steel, [x + 0.28, 0.62, h + 0.3], [x + 0.28, 0.38, h + 0.26], 0.04);
            }
        }
        Fit::Showers => {
            q.b(CabWhite, [0.0, w - 0.06, 0.0], [l, w, h]);
            for i in 0..4 {
                let x = i as f32 * (l - 0.05) / 3.0;
                q.b(SignTeal, [x, 0.0, 0.2], [x + 0.05, w - 0.06, h - 0.1]);
                q.b(Steel, [x, 0.0, 0.0], [x + 0.05, 0.05, 0.2]);
            }
            for i in 0..3 {
                let x = 0.5 + i as f32 * 0.99;
                q.bar(Steel, [x, w - 0.1, 1.0], [x, w - 0.1, 2.0], 0.04);
                q.bar(Steel, [x, w - 0.1, 2.0], [x, w - 0.36, 1.98], 0.04);
                q.cyl(Steel, [x, w - 0.36, 1.9], [x, w - 0.36, 1.97], 0.09);
                q.cyl(SteelDark, [x, 0.5, 0.004], [x, 0.5, 0.01], 0.09);
            }
            q.b(Steel, [0.0, 0.02, h - 0.1], [l, 0.06, h - 0.06]);
            q.b(CabWhite, [0.1, 0.02, 0.4], [0.34, 0.05, h - 0.1]);
        }
        Fit::Washer => {
            for x in [0.0, 0.71] {
                q.b(CabWhite, [x, 0.04, 0.0], [x + 0.68, w, h]);
                q.cyl(Steel, [x + 0.34, 0.04, 0.46], [x + 0.34, 0.01, 0.46], 0.25);
                q.cyl(Glass, [x + 0.34, 0.01, 0.46], [x + 0.34, 0.0, 0.46], 0.19);
                q.b(SteelDark, [x + 0.06, 0.03, 0.82], [x + 0.62, 0.04, 0.94]);
                q.cyl(LineYellow, [x + 0.5, 0.03, 0.88], [x + 0.5, 0.0, 0.88], 0.04);
            }
            q.b(Cardboard, [0.1, 0.2, h], [0.35, 0.4, h + 0.28]);
        }
        _ => {
            // a coat rack: hi-vis, helmets, boots under it
            q.b(Wood, [0.0, w - 0.05, 1.5], [l, w, 1.66]);
            for i in 0..6 {
                let x = 0.15 + i as f32 * 0.3;
                q.b(SteelDark, [x - 0.015, w - 0.16, 1.56], [x + 0.015, w - 0.05, 1.59]);
                if i % 3 != 2 {
                    let c = [LineYellow, SignalOrange, LineYellow, SignTeal][i % 4];
                    q.b(c, [x - 0.12, w - 0.22, 0.7], [x + 0.12, w - 0.07, 1.54]);
                    q.b(CabWhite, [x - 0.122, w - 0.225, 1.0], [x + 0.122, w - 0.065, 1.06]);
                } else {
                    q.cone(CabWhite, [x, w - 0.2, 1.6], [x, w - 0.2, 1.74], 0.14, 0.08);
                }
            }
            for x in [0.2, 0.8, 1.4] {
                for d in [0.0, 0.16] {
                    q.b(Rubber, [x + d, w - 0.36, 0.0], [x + d + 0.11, w - 0.08, 0.1]);
                    q.b(Rubber, [x + d, w - 0.2, 0.1], [x + d + 0.11, w - 0.08, 0.34]);
                }
            }
        }
    }
}

fn power(q: &mut Pen, f: Fit) {
    let (l, w, h) = f.size();
    match f {
        Fit::Switchgear => {
            q.b(SteelDark, [0.0, 0.06, 0.0], [l, w, 0.12]);
            for i in 0..4 {
                let x = i as f32 * 0.8;
                q.b(CabWhite, [x + 0.01, 0.04, 0.12], [x + 0.79, w, h]);
                q.b(Steel, [x + 0.05, 0.01, 0.2], [x + 0.75, 0.04, h - 0.1]);
                q.b(SteelDark, [x + 0.64, -0.02, 0.9], [x + 0.69, 0.01, 1.2]);
                q.b(Hazard, [x + 0.1, 0.003, 1.02], [x + 0.36, 0.01, 1.16]);
                for (j, c) in [SignTeal, TailRed, LineYellow].into_iter().enumerate() {
                    let px = x + 0.16 + 0.16 * j as f32;
                    q.cyl(if i == 2 { c } else { SteelDark }, [px, 0.01, 1.72], [px, -0.01, 1.72], 0.04);
                }
                for z in [0.34, 0.42, 0.5] {
                    q.b(SteelDark, [x + 0.14, 0.004, z], [x + 0.6, 0.01, z + 0.03]);
                }
            }
        }
        Fit::Transformer => {
            q.b(Concrete, [0.0, 0.0, 0.0], [l, w, 0.2]);
            q.b(Olive, [0.7, 0.6, 0.2], [l - 0.7, w - 0.6, 1.9]);
            for i in 0..9 {
                let x = 0.78 + i as f32 * 0.22;
                for (y0, y1) in [(0.2, 0.6), (w - 0.6, w - 0.2)] {
                    q.b(OliveDark, [x, y0, 0.45], [x + 0.08, y1, 1.75]);
                }
            }
            for i in 0..3 {
                let x = 1.0 + i as f32 * 0.7;
                q.cone(Wood, [x, 1.2, 1.9], [x, 1.2, 2.55], 0.14, 0.07);
                for z in [2.05, 2.2, 2.35] {
                    q.cyl(WoodDark, [x, 1.2, z], [x, 1.2, z + 0.05], 0.17);
                }
                q.cyl(Brass, [x, 1.2, 2.55], [x, 1.2, 2.72], 0.04);
                q.bar(SteelDark, [x, 1.2, 2.72], [x, w - 0.1, h - 0.05], 0.05);
            }
            q.cyl(Olive, [0.3, 1.2, 2.2], [0.82, 1.2, 2.2], 0.28);
            q.b(CabWhite, [0.1, 0.8, 0.2], [0.6, 1.5, 1.5]);
            q.b(Hazard, [0.09, 0.95, 0.9], [0.1, 1.35, 1.25]);
        }
        _ => {
            for x in [0.0, l - 0.06] {
                q.b(SteelDark, [x, 0.0, 0.0], [x + 0.06, w, h]);
            }
            for z in [0.12, 0.64, 1.16] {
                q.b(Steel, [0.06, 0.01, z], [l - 0.06, w - 0.01, z + 0.05]);
                for i in 0..6 {
                    let x = 0.12 + i as f32 * 0.3;
                    q.b(SteelDark, [x, 0.06, z + 0.05], [x + 0.26, w - 0.08, z + 0.37]);
                    q.b(SignTeal, [x + 0.03, 0.05, z + 0.12], [x + 0.23, 0.06, z + 0.2]);
                    q.cyl(TailRed, [x + 0.07, 0.2, z + 0.37], [x + 0.07, 0.2, z + 0.42], 0.03);
                }
                q.bar(TailRed, [0.19, 0.2, z + 0.43], [l - 0.15, 0.2, z + 0.43], 0.02);
            }
        }
    }
}

fn ship(q: &mut Pen, f: Fit) {
    let (l, w, h) = f.size();
    match f {
        Fit::MainEngine => {
            q.b(SteelDark, [0.0, 0.62, 0.0], [l, w - 0.2, 0.5]);
            q.b(SignTeal, [0.4, 0.7, 0.5], [l - 1.2, w - 0.7, 1.9]);
            q.b(Steel, [0.5, 0.9, 1.9], [l - 1.3, w - 0.9, 2.5]);
            for i in 0..7 {
                let x = 0.95 + i as f32 * 1.12;
                q.b(CabWhite, [x - 0.36, 1.1, 2.5], [x + 0.36, w - 1.1, 2.95]);
                q.cyl(Steel, [x, 2.0, 2.95], [x, 2.0, h - 0.05], 0.22);
                q.cyl(Brass, [x, 1.0, 2.7], [x, 0.8, 2.3], 0.07);
                q.cyl(Brass, [x, 0.8, 2.3], [x, 0.8, 1.9], 0.07);
                // the crankcase doors
                for (y0, y1) in [(0.64, 0.7), (w - 0.7, w - 0.62)] {
                    q.b(Steel, [x - 0.4, y0, 0.96], [x + 0.4, y1, 1.7]);
                }
            }
            // the exhaust trunk along its back with the blowers on it, the shaft out of its end
            q.cyl(SteelDark, [0.5, w - 0.5, 2.75], [l - 1.0, w - 0.5, 2.75], 0.34);
            for x in [2.6, 6.2] {
                q.cyl(Steel, [x, w - 0.95, 2.75], [x, w - 0.05, 2.75], 0.5);
            }
            q.cyl(Steel, [l - 1.2, 2.0, 1.0], [l, 2.0, 1.0], 0.3);
            q.cyl(SteelDark, [l - 1.1, 2.0, 1.25], [l - 0.8, 2.0, 1.25], 0.75);
            // a walkway along its front
            q.b(SteelDark, [0.4, 0.0, 0.86], [l - 1.2, 0.62, 0.92]);
            for i in 0..5 {
                let x = 0.45 + i as f32 * 2.05;
                q.bar(CraneYellow, [x, 0.04, 0.0], [x, 0.04, 1.85], 0.05);
            }
            for z in [1.4, 1.85] {
                q.bar(CraneYellow, [0.45, 0.04, z], [8.65, 0.04, z], 0.045);
            }
        }
        Fit::Boiler => {
            q.cyl(SteelDark, [1.1, 1.1, 0.0], [1.1, 1.1, 0.25], 0.85);
            q.cyl(Steel, [1.1, 1.1, 0.25], [1.1, 1.1, 2.6], 1.0);
            q.cone(Steel, [1.1, 1.1, 2.6], [1.1, 1.1, 2.95], 1.0, 0.45);
            q.cyl(SteelDark, [1.1, 1.1, 2.95], [1.1, 1.1, h], 0.3);
            for z in [0.6, 1.5, 2.35] {
                q.cyl(SteelDark, [1.1, 1.1, z], [1.1, 1.1, z + 0.08], 1.03);
            }
            q.cyl(SignCoral, [1.1, 0.2, 1.0], [1.1, 0.02, 1.0], 0.34);
            for x in [0.75, 1.45] {
                q.cyl(CabWhite, [x, 0.25, 1.95], [x, 0.04, 1.95], 0.14);
                q.bar(TailRed, [x, 0.035, 1.95], [x + 0.08, 0.035, 2.02], 0.02);
            }
        }
        Fit::Pump => {
            q.b(SteelDark, [0.0, 0.0, 0.0], [l, w, 0.16]);
            q.b(SteelDark, [0.4, 0.3, 0.16], [l - 0.2, 0.6, 0.3]);
            q.cyl(SignCoral, [0.63, 0.45, 0.5], [l - 0.08, 0.45, 0.5], 0.27);
            for i in 0..5 {
                let x = 0.8 + i as f32 * 0.14;
                q.cyl(SteelDark, [x, 0.45, 0.5], [x + 0.03, 0.45, 0.5], 0.3);
            }
            q.cyl(Steel, [0.34, 0.2, 0.5], [0.34, 0.7, 0.5], 0.33);
            q.cyl(Steel, [0.34, 0.45, 0.8], [0.34, 0.45, h - 0.08], 0.12);
            q.cyl(SteelDark, [0.34, 0.45, h - 0.08], [0.34, 0.45, h], 0.2);
        }
        Fit::ControlDesk => {
            q.b(Steel, [0.0, 0.1, 0.0], [l, w, 0.78]);
            q.b(SteelDark, [0.0, 0.0, 0.78], [l, 0.5, 0.86]);
            q.b(Steel, [0.0, 0.5, 0.78], [l, w, h]);
            for i in 0..3 {
                let x = 0.1 + i as f32 * 0.9;
                q.b(Glass, [x, 0.48, 0.9], [x + 0.78, 0.5, h - 0.05]);
                q.b(SignTeal, [x + 0.08, 0.474, 0.95], [x + 0.4, 0.48, 1.0]);
                for j in 0..5 {
                    let c = [SignCoral, LineYellow, SignTeal, CabWhite, LineYellow][(i + j) % 5];
                    let bx = x + 0.06 + j as f32 * 0.15;
                    q.b(c, [bx, 0.14, 0.86], [bx + 0.08, 0.22, 0.89]);
                }
                q.cyl(SteelDark, [x + 0.4, 0.36, 0.86], [x + 0.4, 0.36, 0.98], 0.03);
            }
        }
        Fit::RadioRack => {
            for x in [0.0, 0.72] {
                q.b(SteelDark, [x, 0.03, 0.0], [x + 0.68, w, h]);
                for i in 0..6 {
                    let z = 0.12 + i as f32 * 0.29;
                    q.b(if i % 2 == 0 { Steel } else { CabWhite }, [x + 0.04, 0.01, z], [x + 0.64, 0.03, z + 0.26]);
                    q.cyl(SteelDark, [x + 0.16, 0.01, z + 0.13], [x + 0.16, -0.01, z + 0.13], 0.06);
                    // still listening to something
                    let lit = i == 3 || (i == 4 && x > 0.5);
                    q.b(if lit { Lamp } else { SteelDark }, [x + 0.3, 0.004, z + 0.1], [x + 0.56, 0.01, z + 0.18]);
                }
            }
            q.bar(Rubber, [0.5, 0.0, 0.8], [0.9, 0.0, 0.5], 0.02);
        }
        Fit::ChartTable => {
            q.b(WoodDark, [0.06, 0.06, 0.0], [l - 0.06, w - 0.06, h - 0.08]);
            for i in 0..5 {
                let z = 0.12 + i as f32 * 0.14;
                q.b(Wood, [0.1, 0.04, z], [l - 0.1, 0.06, z + 0.12]);
                q.b(Brass, [l / 2.0 - 0.1, 0.02, z + 0.05], [l / 2.0 + 0.1, 0.04, z + 0.07]);
            }
            q.b(Wood, [0.0, 0.0, h - 0.08], [l, w, h]);
            q.b(CabWhite, [0.16, 0.12, h], [1.4, 0.94, h + 0.008]);
            q.b(StsBlue, [0.24, 0.5, h + 0.008], [1.3, 0.86, h + 0.012]);
            q.bar(TailRed, [0.4, 0.3, h + 0.016], [1.2, 0.7, h + 0.016], 0.012);
            q.b(SteelDark, [1.5, 0.3, h], [1.54, 0.9, h + 0.02]);
            q.bar(Steel, [1.62, 0.95, h], [1.62, 0.95, h + 0.45], 0.03);
            q.cone(SignCoral, [1.56, 0.9, h + 0.38], [1.62, 0.95, h + 0.48], 0.11, 0.05);
        }
        Fit::Radar => {
            q.b(Steel, [0.1, 0.1, 0.0], [l - 0.1, w, 0.88]);
            q.b(SteelDark, [0.0, 0.0, 0.88], [l, w, 1.0]);
            q.cyl(SteelDark, [0.45, 0.38, 1.0], [0.45, 0.38, 1.16], 0.36);
            q.cyl(SignTeal, [0.45, 0.38, 1.16], [0.45, 0.38, 1.17], 0.3);
            q.bar(Lamp, [0.45, 0.38, 1.18], [0.6, 0.56, 1.18], 0.02);
            q.b(SteelDark, [0.1, 0.74, 1.0], [l - 0.1, w, h]);
        }
        Fit::Bed => {
            q.b(WoodDark, [0.0, 0.0, 0.0], [l, w, 0.36]);
            q.b(CabWhite, [0.04, 0.04, 0.36], [l - 0.04, w - 0.04, 0.52]);
            q.b(SignTeal, [0.7, 0.02, 0.4], [l - 0.02, w - 0.02, 0.56]);
            q.b(HouseCream, [0.1, 0.2, 0.52], [0.52, w - 0.2, h + 0.03]);
        }
        Fit::Windlass => {
            q.b(SteelDark, [0.1, 0.1, 0.0], [l - 0.1, w - 0.1, 0.14]);
            for x in [0.3, 1.5, 2.7] {
                q.b(SignTeal, [x, 0.6, 0.14], [x + 0.2, 1.8, 1.2]);
            }
            q.cyl(Steel, [0.0, 1.2, 0.85], [l, 1.2, 0.85], 0.12);
            q.cyl(SteelDark, [0.5, 1.2, 0.85], [1.5, 1.2, 0.85], 0.42);
            for x in [0.52, 1.38, 1.72, 2.58] {
                q.cyl(SignTeal, [x, 1.2, 0.85], [x + 0.1, 1.2, 0.85], 0.62);
            }
            q.cyl(Wood, [1.8, 1.2, 0.85], [2.6, 1.2, 0.85], 0.4);
            for x in [0.0, 2.95] {
                q.cyl(Steel, [x, 1.2, 0.85], [x + 0.25, 1.2, 0.85], 0.28);
            }
            // the chain down to its pipe
            for i in 0..5 {
                let y = 0.12 + i as f32 * 0.16;
                let z = 0.16 + 0.14 * i as f32;
                q.b(SteelDark, [0.9, y, z], [1.06, y + 0.14, z + 0.1]);
            }
            q.b(CabWhite, [1.1, 1.9, 0.14], [2.0, 2.28, 0.9]);
        }
        Fit::Winch => {
            q.b(SteelDark, [0.0, 0.0, 0.0], [l, w, 0.14]);
            for x in [0.2, 1.5] {
                q.b(CraneYellow, [x, 0.4, 0.14], [x + 0.14, 1.2, 1.05]);
            }
            q.cyl(Steel, [0.34, 0.8, 0.72], [1.5, 0.8, 0.72], 0.34);
            for i in 0..8 {
                let x = 0.4 + i as f32 * 0.135;
                q.cyl(SteelDark, [x, 0.8, 0.72], [x + 0.07, 0.8, 0.72], 0.37);
            }
            for x in [0.34, 1.42] {
                q.cyl(CraneYellow, [x, 0.8, 0.72], [x + 0.08, 0.8, 0.72], 0.52);
            }
            q.cyl(SignTeal, [1.64, 0.9, 0.72], [2.1, 0.9, 0.72], 0.26);
            q.b(CabWhite, [1.66, 0.22, 0.14], [2.1, 0.5, 1.1]);
            q.bar(SteelDark, [1.88, 0.3, 1.1], [1.88, 0.2, h], 0.03);
        }
        Fit::Bitts => {
            q.b(SteelDark, [0.0, 0.0, 0.0], [l, w, 0.1]);
            for x in [0.35, l - 0.35] {
                q.cyl(CraneYellow, [x, 0.3, 0.1], [x, 0.3, h - 0.08], 0.17);
                q.cyl(SteelDark, [x, 0.3, h - 0.08], [x, 0.3, h], 0.23);
            }
            for z in [0.2, 0.29, 0.38] {
                q.cyl(Wood, [0.35, 0.3, z], [0.35, 0.3, z + 0.07], 0.21);
            }
        }
        _ => {
            // a cowl vent, its mouth to the front
            q.cyl(SteelDark, [0.45, 0.5, 0.0], [0.45, 0.5, 0.1], 0.32);
            q.cyl(CabWhite, [0.45, 0.5, 0.1], [0.45, 0.5, 1.25], 0.22);
            q.cyl(CabWhite, [0.45, 0.85, 1.32], [0.45, 0.2, 1.32], 0.3);
            q.cone(CabWhite, [0.45, 0.2, 1.3], [0.45, 0.02, 1.3], 0.3, 0.39);
            q.cyl(SignCoral, [0.45, 0.02, 1.3], [0.45, 0.01, 1.3], 0.34);
        }
    }
}

fn stores(q: &mut Pen, f: Fit, k: f32) {
    let (l, w, h) = f.size();
    match f {
        Fit::ColdShelf => {
            for x in [0.0, l / 2.0 - 0.02, l - 0.05] {
                for y in [0.0, w - 0.05] {
                    q.b(CabWhite, [x, y, 0.0], [x + 0.05, y + 0.05, h]);
                }
            }
            for (i, z) in [0.15, 0.65, 1.15, 1.65].into_iter().enumerate() {
                q.b(Steel, [0.004, 0.004, z], [l - 0.004, w - 0.004, z + 0.03]);
                for j in 0..6u32 {
                    if hash01(j as f32, z, (k * 70.0) as u32) < 0.3 {
                        continue;
                    }
                    let x = 0.08 + j as f32 * 0.38;
                    let c = if (i + j as usize).is_multiple_of(3) { SignCoral } else { SignTeal };
                    q.b(Ice, [x, 0.08, z + 0.03], [x + 0.32, w - 0.1, z + 0.3]);
                    q.b(c, [x + 0.04, 0.074, z + 0.1], [x + 0.28, 0.08, z + 0.18]);
                }
            }
        }
        Fit::MedCrates => {
            q.b(Wood, [0.0, 0.0, 0.0], [l, w, 0.12]);
            for (x, y, z) in
                [(0.04, 0.04, 0.12), (0.82, 0.04, 0.12), (0.04, 0.62, 0.12), (0.82, 0.62, 0.12), (0.2, 0.2, 0.64)]
            {
                q.b(CabWhite, [x, y, z], [x + 0.74, y + 0.54, z + 0.42]);
                q.b(SignTeal, [x - 0.01, y - 0.01, z + 0.42], [x + 0.75, y + 0.55, z + 0.51]);
                q.b(SignCoral, [x + 0.31, y - 0.015, z + 0.08], [x + 0.43, y, z + 0.34]);
                q.b(SignCoral, [x + 0.24, y - 0.014, z + 0.15], [x + 0.5, y, z + 0.27]);
            }
        }
        Fit::Condenser => {
            q.b(SteelDark, [0.02, 0.1, 0.0], [l - 0.02, w - 0.1, 0.16]);
            q.b(CabWhite, [0.0, 0.04, 0.16], [l, w, h - 0.1]);
            for i in 0..12 {
                let z = 0.24 + i as f32 * 0.085;
                q.b(Steel, [0.06, 0.0, z], [l - 0.06, 0.04, z + 0.04]);
            }
            for x in [0.58, 1.62] {
                q.cyl(SteelDark, [x, 0.52, h - 0.1], [x, 0.52, h - 0.02], 0.42);
                q.bar(Steel, [x - 0.38, 0.52, h - 0.01], [x + 0.38, 0.52, h - 0.01], 0.05);
                q.bar(Steel, [x, 0.14, h - 0.01], [x, 0.9, h - 0.01], 0.05);
            }
        }
        Fit::XRay => {
            q.b(SteelDark, [0.95, 0.04, 0.0], [2.45, w - 0.04, 0.2]);
            q.b(CabWhite, [0.9, 0.0, 0.2], [2.5, w, h]);
            q.b(SignTeal, [0.92, -0.005, 1.2], [2.48, 0.0, 1.36]);
            for (a, b) in [(0.0, 0.9), (2.5, l)] {
                q.b(Rubber, [a, 0.3, 0.62], [b, w - 0.3, 0.72]);
                for y in [0.24, w - 0.3] {
                    q.b(Steel, [a, y, 0.56], [b, y + 0.06, 0.78]);
                }
            }
            for x in [0.1, l - 0.2] {
                q.b(SteelDark, [x, 0.3, 0.0], [x + 0.1, w - 0.3, 0.62]);
            }
            for x in [0.89, 2.5] {
                for i in 0..5 {
                    let y = 0.32 + i as f32 * 0.135;
                    q.b(SteelDark, [x, y, 0.72], [x + 0.01, y + 0.12, 1.12]);
                }
            }
            q.b(Cardboard, [2.6, 0.45, 0.72], [3.1, 0.85, 1.0]);
            q.screen(1.35, 0.1, h, 0.7);
        }
        Fit::Seized => {
            q.b(Wood, [0.0, 0.0, 0.0], [l, w, 0.13]);
            match (k * 2.99) as u32 {
                0 => {
                    q.b(WoodDark, [0.06, 0.06, 0.13], [l - 0.06, w - 0.06, 0.8]);
                    q.b(Wood, [0.04, 0.04, 0.36], [l - 0.04, w - 0.04, 0.46]);
                    q.b(Olive, [0.2, 0.15, 0.8], [1.0, 0.8, 1.1]);
                }
                1 => {
                    for (x, y) in [(0.34, 0.34), (0.95, 0.35), (0.62, 0.8)] {
                        q.cyl(SignCoral, [x, y, 0.13], [x, y, 0.95], 0.27);
                        q.cyl(SteelDark, [x, y, 0.5], [x, y, 0.55], 0.28);
                    }
                    q.b(Wood, [0.3, 0.2, 0.95], [1.0, 0.75, 1.18]);
                }
                _ => {
                    q.b(Cardboard, [0.06, 0.06, 0.13], [0.66, 0.6, 0.7]);
                    q.b(Mahogany, [0.7, 0.1, 0.13], [1.22, 1.0, 0.95]);
                    q.b(Brass, [0.72, 0.09, 0.5], [1.18, 0.1, 0.58]);
                    q.b(Cardboard, [0.1, 0.64, 0.13], [0.64, 1.02, 1.2]);
                }
            }
            // customs' tape round it, its tag
            q.b(LineYellow, [0.03, 0.03, 0.62], [l - 0.03, w - 0.03, 0.67]);
            q.b(CabWhite, [0.4, 0.015, 0.2], [0.72, 0.03, 0.42]);
            q.b(TailRed, [0.46, 0.008, 0.28], [0.66, 0.015, 0.34]);
        }
        Fit::Turnstile => {
            for y in [0.0, w - 0.22] {
                q.b(Steel, [0.1, y, 0.0], [l - 0.1, y + 0.22, 0.96]);
                q.b(SteelDark, [0.06, y, 0.96], [l - 0.06, y + 0.22, 1.02]);
            }
            for t in [0.0, 2.1, 4.2f32] {
                q.bar(Steel, [0.7, 0.24, 0.84], [0.7 + 0.4 * t.sin(), 0.62, 0.84 - 0.36 * t.cos().abs()], 0.05);
            }
            q.b(SignTeal, [0.3, 0.02, 1.02], [0.6, 0.2, h]);
            q.b(Lamp, [0.36, 0.015, 1.04], [0.54, 0.02, 1.08]);
        }
        _ => {
            // what Berth 0 ships: no marks, no doors, a seam of light nobody put there
            q.b(SteelDark, [0.02, 0.02, 0.0], [l - 0.02, w - 0.02, 0.12]);
            q.b(Steel, [0.04, 0.04, 0.12], [l - 0.04, w - 0.04, 0.95]);
            for x in [0.0, 0.76, 1.52, l - 0.12] {
                q.b(SteelDark, [x, 0.0, 0.12], [x + 0.12, w, h - 0.06]);
            }
            q.b(SteelDark, [0.03, 0.03, 0.95], [l - 0.03, w - 0.03, 1.08]);
            q.b(Steel, [0.1, 0.1, 1.08], [l - 0.1, w - 0.1, h]);
            for (y0, y1) in [(0.018, 0.04), (w - 0.04, w - 0.018)] {
                q.b(LinkGlow, [0.14, y0, 0.5], [l - 0.14, y1, 0.56]);
            }
        }
    }
}
