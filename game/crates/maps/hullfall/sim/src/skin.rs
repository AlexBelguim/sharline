//! The shaped hull's collision (DIRECTION_LOG 77, SHIP.md 6): the skin the Tail and the two holds have round the
//! insides that are built, and the pieces the fall threw clear. The art for all of it is the Blender-made mesh
//! (`art/blender/build_wreck.py`, `wreck.glb`), so every solid here has the role [`Role::Skin`], which the art does
//! not draw.
//!
//! - The skin is panels: the ship's cross-sections ([`super::rings`]) cut into spans along the hull and into girth
//!   steps round it, each cell a thin box lying on the skin.
//! - What the routes need is left open: the holds' hatches where the leaves are gone, the Tail's crown over its roof
//!   (bare hoops stand there), and a tunnel through the wing space at every side breach ([`tunnels`]: its walls and
//!   roof are built and drawn like the rest of the insides).
//! - The space between the skin and the built walls is closed: bulkheads at the ends of each built box, a deck from
//!   each hold's top deck out to the skin, the tunnels' own walls.
//!
//! The Blender build cuts the same openings: it reads the tunnels and the bells from `art/blender/skin_openings.json`,
//! which [`openings_json`] writes (an ignored test), and the hatches and the crown from the constants here.

use super::geom::{Frame, Shape};
use super::hulls::{AFT_S, BELLS, FORE_S, PLATE, Section, TAIL_S};
use super::kit::{Kit, Piece, Role};
use super::rings::{GIRTH, Ring, outline, ring_at};
use glam::{Vec2, Vec3};

/// The collision skin's thickness (m).
pub const THICK: f32 = 0.6;
/// The longest span along the hull and the longest girth step (m).
const SPAN_M: f32 = 6.0;
const GIRTH_M: f32 = 2.8;

/// Ship X of each piece's local x = 0 (`build_wreck.py`'s `o`).
pub const TAIL_X: f32 = 20.0;
pub const AFT_X: f32 = 150.0;
pub const FORE_X: f32 = 249.0;
pub const NECK_X: f32 = 354.0;
pub const FOREBODY_X: f32 = 372.0;
/// The coupling ring's middle.
pub const RING_X: f32 = 242.0;

/// The hatches' open runs along the holds (ship X; the leaves are gone there) and the opening's half width.
pub const OPEN_TOP: [(f32, f32); 4] = [(172.0, 205.0), (220.0, 233.0), (251.0, 267.0), (284.0, 332.0)];
pub const HATCH_HALF: f32 = 9.0;
/// The Tail's crown is stripped to its hoops over the roof: the run (local x), where the hoops stand (none over the
/// roof stair's head) and their depth.
pub const CROWN: (f32, f32) = (0.6, 75.0);
pub const HOOPS: [f32; 7] = [8.5, 17.0, 25.5, 34.0, 42.5, 63.75, 72.0];
pub const HOOP_DEPTH: f32 = 1.4;
/// The drive fin's stump on the Tail's roof: its root (local x), its half thickness, and its two steps
/// (x0, x1, top).
pub const FIN_HALF: f32 = 0.8;
pub const FIN: [(f32, f32, f32); 2] = [(30.0, 54.0, 37.0), (33.0, 48.0, 44.0)];

/// The collidable run of each hull's skin (local x): the piece's ends, less most of what is torn back.
pub const TAIL_RUN: (f32, f32) = (-12.0, 80.0);
pub const AFT_RUN: (f32, f32) = (-5.0, 90.5);
pub const FORE_RUN: (f32, f32) = (1.0, 90.0);

/// A side breach of a built hull: the side (-1 the high north side, +1 the low south-east side), its run along the
/// hull (local x) and its height.
pub type Breach = (f32, f32, f32, f32);

/// The point of section `r` at girth `g`: the whole part is the outline's point, the rest the way to the next.
pub fn girth_point(r: &Ring, g: f32) -> Vec2 {
    let o = outline(r);
    let g = g.rem_euclid(GIRTH as f32);
    let i = (g.floor() as usize).min(GIRTH - 1);
    o[i].lerp(o[(i + 1) % GIRTH], g - g.floor())
}

/// The half beam of section `r` at height `z` (0 below the keel and above the top).
pub fn half_at(r: &Ring, z: f32) -> f32 {
    let o = outline(r);
    if z < o[0].y || z > o[10].y {
        return 0.0;
    }
    for i in 0..10 {
        let (a, b) = (o[i], o[i + 1]);
        if z <= b.y {
            return a.x + (b.x - a.x) * ((z - a.y) / (b.y - a.y).max(1e-4)).clamp(0.0, 1.0);
        }
    }
    o[10].x
}

/// A piece of the ship as it lies: its frame, the ship X of its local x = 0.
#[derive(Debug, Clone, Copy)]
pub struct Run {
    pub frame: Frame,
    pub x_off: f32,
}

impl Run {
    fn ring(&self, x: f32) -> Ring {
        ring_at(x + self.x_off)
    }
    /// The skin's point at local `x`, girth `g` (local).
    pub fn at(&self, x: f32, g: f32) -> Vec3 {
        let p = girth_point(&self.ring(x), g);
        Vec3::new(x, p.x, p.y)
    }
    fn mid(&self, x: f32) -> Vec3 {
        let r = self.ring(x);
        Vec3::new(x, 0.0, (r.zk + r.zt) * 0.5)
    }
}

/// What is left out of a skin.
#[derive(Debug, Clone, Copy)]
enum Cut {
    /// The top between ±half over a run.
    Top { x: (f32, f32), half: f32 },
    /// The crown from shoulder to shoulder over a run.
    Crown { x: (f32, f32) },
    /// A tunnel's mouth: the skin on the tunnel's side, under its roof.
    Mouth(Tunnel),
    /// An engine bell passes through.
    Bell(Bell),
    /// A bay torn out: the skin inside a box (local `(x0, x1, y0, y1, z0, z1)`).
    Gash(Gash),
}

/// A bay torn out of a skin: a box in the hull's frame, `(x0, x1, y0, y1, z0, z1)`.
pub type Gash = (f32, f32, f32, f32, f32, f32);

/// Hold Aft's north shoulder is torn away over one bay, where the ropeway from the spur (Z4) comes in to the top
/// deck.
pub const AFT_GASHES: [Gash; 1] = [(50.0, 66.0, -40.0, -11.49, 14.49, 40.0)];

/// A box lying on the quad `a b` (at one station) `c d` (at the next), `thick` deep toward `inside`.
fn panel(out: &mut Vec<Piece>, f: &Frame, [a, b, c, d]: [Vec3; 4], inside: Vec3, thick: f32) {
    let e1 = ((c - a) + (d - b)).normalize_or_zero();
    let o = (a + b + c + d) * 0.25;
    let mut n = e1.cross((b - a) + (d - c)).normalize_or_zero();
    if e1 == Vec3::ZERO || n == Vec3::ZERO {
        return;
    }
    if n.dot(o - inside) < 0.0 {
        n = -n;
    }
    let e2 = n.cross(e1);
    let (mut lo, mut hi, mut top) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN), f32::MIN);
    for p in [a, b, c, d] {
        let q = Vec2::new((p - o).dot(e1), (p - o).dot(e2));
        lo = lo.min(q);
        hi = hi.max(q);
        top = top.max((p - o).dot(n));
    }
    let frame = Frame { o: f.p(o), u: f.dir(e1), v: f.dir(e2), w: f.dir(n) };
    Kit::new(out, frame).cuboid(Vec3::new(lo.x, lo.y, top - thick), Vec3::new(hi.x, hi.y, top), Role::Skin);
}

/// The girth steps of a section: the outline's points, the long sides between them cut to [`GIRTH_M`].
fn girths(r: &Ring) -> Vec<f32> {
    let o = outline(r);
    let mut out = Vec::new();
    for i in 0..GIRTH {
        let n = (o[i].distance(o[(i + 1) % GIRTH]) / GIRTH_M).ceil().max(1.0) as usize;
        for k in 0..n {
            out.push(i as f32 + k as f32 / n as f32);
        }
    }
    out
}

/// The skin's panels over the run `x` (local), with `cuts` left out and nothing where the whole panel is deep under
/// the ground.
fn skin(out: &mut Vec<Piece>, run: &Run, x: (f32, f32), cuts: &[Cut], buried: bool) {
    // the stations: even spans, and the cuts' edges
    let mut xs = vec![x.0, x.1];
    for c in cuts {
        let (a, b) = match c {
            Cut::Top { x, .. } | Cut::Crown { x } => *x,
            Cut::Mouth(t) => t.x,
            Cut::Gash(g) => (g.0, g.1),
            Cut::Bell(_) => continue,
        };
        xs.extend([a, b].into_iter().filter(|v| *v > x.0 + 0.3 && *v < x.1 - 0.3));
    }
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    let mut stations = Vec::new();
    for w in xs.windows(2) {
        // (finer where the bells pass through, so the skin ends near them)
        let step = if cuts.iter().any(|c| matches!(c, Cut::Bell(_))) && w[0] < 0.0 { SPAN_M * 0.5 } else { SPAN_M };
        let n = ((w[1] - w[0]) / step).ceil().max(1.0) as usize;
        stations.extend(
            (0..n).map(|k| {
                (w[0] + (w[1] - w[0]) * k as f32 / n as f32, w[0] + (w[1] - w[0]) * (k + 1) as f32 / n as f32)
            }),
        );
    }
    for (xa, xb) in stations {
        let xm = (xa + xb) * 0.5;
        let rm = run.ring(xm);
        let here = |c: &&Cut| match c {
            Cut::Top { x, .. } | Cut::Crown { x } => x.0 < xm && xm < x.1,
            Cut::Mouth(t) => t.x.0 < xm && xm < t.x.1,
            Cut::Gash(g) => g.0 < xm && xm < g.1,
            Cut::Bell(_) => true,
        };
        let cuts: Vec<&Cut> = cuts.iter().filter(here).collect();
        let mut gs = girths(&rm);
        for c in &cuts {
            match c {
                Cut::Top { half, .. } if rm.th > *half + 0.2 => {
                    gs.push(10.0 + (rm.th - half) / rm.th);
                    gs.push(11.0 + half / rm.th);
                }
                Cut::Mouth(t) => {
                    // where the skin crosses the roof's plane on the tunnel's side
                    let f = |g: f32| t.frame.local(run.frame.p(run.at(xm, g))).z - t.h;
                    let base = gs.clone();
                    for w in base.windows(2) {
                        let (fa, fb) = (f(w[0]), f(w[1]));
                        if fa * fb < 0.0 && run.at(xm, w[0]).y * t.side > 0.0 {
                            gs.push(w[0] + (w[1] - w[0]) * fa / (fa - fb));
                        }
                    }
                }
                _ => {}
            }
        }
        gs.sort_by(f32::total_cmp);
        gs.dedup_by(|a, b| (*a - *b).abs() < 0.02);
        gs.push(gs[0] + GIRTH as f32);
        for w in gs.windows(2) {
            let gm = (w[0] + w[1]) * 0.5;
            let m = run.at(xm, gm);
            let gone = cuts.iter().any(|c| match c {
                Cut::Top { half, .. } => gm > 10.0 && gm < 12.0 && m.y.abs() < *half,
                Cut::Crown { .. } => gm > 6.0 && gm < 16.0,
                Cut::Mouth(t) => {
                    let l = t.frame.local(run.frame.p(m));
                    m.y * t.side > 0.0 && l.z < t.h && l.z > -7.0
                }
                Cut::Gash(g) => m.y > g.2 && m.y < g.3 && m.z > g.4 && m.z < g.5,
                Cut::Bell(b) => {
                    let l = b.frame.local(run.frame.p(m));
                    l.x > -1.0 && l.x < BELL_LEN + 0.5 && Vec2::new(l.y, l.z).length() < b.r(l.x) + 0.9
                }
            });
            if gone {
                continue;
            }
            let quad = [run.at(xa, w[0]), run.at(xa, w[1]), run.at(xb, w[0]), run.at(xb, w[1])];
            // nothing deep under the ground
            if !buried
                && quad.iter().all(|p| {
                    let q = run.frame.p(*p);
                    q.z < super::terrain::ground(q.x, q.y) - 2.5
                })
            {
                continue;
            }
            panel(out, &run.frame, quad, run.mid(xm), THICK);
        }
    }
}

/// The Bow's run (its own frame's `a`), and what is torn out of its skin (the skin's frame: `z` is the Bow's
/// `c` - 3): the lip breach low on the north side, the window on the south.
pub const BOW_RUN: (f32, f32) = (0.0, 108.0);
pub const BOW_GASHES: [Gash; 2] = [(58.0, 84.0, -40.0, -15.0, -2.6, 3.4), (60.0, 63.0, 15.0, 40.0, 5.0, 8.0)];

/// The Bow's skin in the Bow's own frame (it moves with the Settle, so nothing of it is left out for the ground): the
/// panels, the plate round the box at the torn stern, the plate behind the bridge.
pub fn bow(out: &mut Vec<Piece>) {
    let run = Run { frame: Frame::WORLD.at(Vec3::new(0.0, 0.0, 3.0)), x_off: FOREBODY_X };
    let cuts: Vec<Cut> = BOW_GASHES.iter().map(|g| Cut::Gash(*g)).collect();
    skin(out, &run, BOW_RUN, &cuts, true);
    let (w, h) = (super::bow::HALF_W, super::bow::HEIGHT - 3.0);
    end_plate(out, &run, (0.0, 0.6), &[(-w, w, -3.0, h)]);
    let n = super::bow::NOSE;
    end_plate(out, &run, (n - 0.6, n), &[(-w, w, -3.0, h), (-40.0, -w, -2.6, 3.4)]);
}

/// A plate across the hull at local `x` (its run), filling section `r` but for the rectangles `open`
/// (`(y0, y1, z0, z1)`).
fn end_plate(out: &mut Vec<Piece>, run: &Run, x: (f32, f32), open: &[(f32, f32, f32, f32)]) {
    let r = run.ring((x.0 + x.1) * 0.5);
    let mut zs: Vec<f32> = Vec::new();
    let mut z = r.zk;
    while z < r.zt {
        zs.push(z);
        z += 2.0;
    }
    zs.push(r.zt);
    for o in open {
        zs.extend([o.2, o.3].into_iter().filter(|v| *v > r.zk && *v < r.zt));
    }
    zs.sort_by(f32::total_cmp);
    zs.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    let mut k = Kit::new(out, run.frame);
    for w in zs.windows(2) {
        let hw = half_at(&r, w[0]).min(half_at(&r, w[1])) - 0.3;
        if hw < 0.5 {
            continue;
        }
        let zm = (w[0] + w[1]) * 0.5;
        let mut gaps: Vec<(f32, f32)> =
            open.iter().filter(|o| o.2 < zm && zm < o.3).map(|o| (o.0.max(-hw), o.1.min(hw))).collect();
        gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut y = -hw;
        for (g0, g1) in gaps {
            if g0 > y {
                k.bx(x, (y, g0), (w[0], w[1]), Role::Skin);
            }
            y = y.max(g1);
        }
        if y < hw {
            k.bx(x, (y, hw), (w[0], w[1]), Role::Skin);
        }
    }
}

// ------------------------------------------------------------------------------------------------ the breach tunnels

/// A way in through the wing space: from a side breach of the built wall out through the skin, level with the
/// ground. Its frame stands at the wall's foot in the breach's middle: x along the hull, y out, z up (level).
#[derive(Debug, Clone, Copy)]
pub struct Tunnel {
    pub frame: Frame,
    /// Its side of the hull (-1 north, +1 south-east) and its run along the hull (local x of the hull).
    pub side: f32,
    pub x: (f32, f32),
    /// Its clear height and its length, out past the skin.
    pub h: f32,
    pub len: f32,
}

impl Tunnel {
    fn half(&self) -> f32 {
        (self.x.1 - self.x.0) * 0.5
    }
}

fn tunnel(sec: &Section, x_off: f32, b: Breach) -> Tunnel {
    let f = sec.frame();
    let (side, x, h) = (b.0, (b.1, b.2), b.3);
    let o = f.p(Vec3::new((x.0 + x.1) * 0.5, side * sec.half_w, 0.0));
    // (y out on either side: the frame looks back along the hull on the north side)
    let frame = Frame::level(o, f.u * side);
    let r = ring_at((x.0 + x.1) * 0.5 + x_off);
    let mut len = 0.0;
    while len < 40.0 {
        let l = f.local(frame.p(Vec3::new(0.0, len, 1.0)));
        if l.y.abs() > half_at(&r, l.z) {
            break;
        }
        len += 0.25;
    }
    Tunnel { frame, side, x, h, len: len + 1.0 }
}

/// Every breach tunnel: the Tail's two, Hold Aft's two, Hold Fore's three.
pub fn tunnels() -> Vec<(&'static str, Tunnel)> {
    let mut out = Vec::new();
    for (name, sec, off, breaches) in [
        ("tail", &TAIL_S, TAIL_X, &super::hulls::TAIL_BREACHES[..]),
        ("hold_aft", &AFT_S, AFT_X, &super::hulls::AFT_BREACHES[..]),
        ("hold_fore", &FORE_S, FORE_X, &super::hulls::FORE_BREACHES[..]),
    ] {
        out.extend(breaches.iter().map(|b| (name, tunnel(sec, off, *b))));
    }
    out
}

/// Whether ground point `p` is under a hull's skin or in a tunnel's way, with `margin` to spare: no tree stands and
/// no debris lies there (the skin's belly, and the walk out of each tunnel's mouth).
pub fn covers(p: Vec2, margin: f32) -> bool {
    let at = p.extend(super::terrain::ground(p.x, p.y));
    for (sec, off, run) in [(&TAIL_S, TAIL_X, TAIL_RUN), (&AFT_S, AFT_X, AFT_RUN), (&FORE_S, FORE_X, FORE_RUN)] {
        let l = sec.frame().local(at);
        if l.x > run.0 - margin && l.x < run.1 + margin {
            let r = ring_at(l.x.clamp(run.0, run.1) + off);
            let o = outline(&r);
            // the widest of the skin from the ground up
            let wide = o[..11].iter().filter(|g| g.y > l.z - 1.0).map(|g| g.x).fold(0.0f32, f32::max);
            if l.y.abs() < wide + margin {
                return true;
            }
        }
    }
    tunnels().iter().any(|(_, t)| {
        let l = t.frame.local(at);
        l.x.abs() < t.half() + margin && l.y > -1.0 && l.y < t.len + 6.0 + margin
    })
}

/// A tunnel's walls and roof (the wing space's frames and a tank's flat): built, and drawn like the insides.
fn tunnel_solids(out: &mut Vec<Piece>, t: &Tunnel) {
    let mut k = Kit::new(out, t.frame);
    // (the walls stand a little clear of the breach's edges, so no face of theirs lies in the wall's own dressing)
    let (hx, top) = (t.half() + 0.05, t.h + 0.4);
    // (the high side's wall leans away from the tunnel: its walls start inside the wall's foot)
    let y0 = if t.side < 0.0 { -0.9 } else { 0.0 };
    k.bx((-hx - 0.4, -hx), (y0, t.len), (-5.0, t.h), Role::Bulkhead);
    k.bx((hx, hx + 0.4), (y0, t.len), (-5.0, t.h), Role::Bulkhead);
    k.bx((-hx - 0.4, hx + 0.4), (y0.max(0.0), t.len), (t.h, top), Role::Deck);
}

// ------------------------------------------------------------------------------------------------ the engine bells

/// A bell's length along its axis (m) and how far it is swung up (degrees): the three bells were hard over when the
/// ship struck, and each throat climbs to the drive room.
pub const BELL_LEN: f32 = 21.5;
pub const BELL_UP: f32 = 16.7;
/// The radius at the lip and at the throat.
pub const BELL_R: (f32, f32) = (8.0, 3.7);

/// An engine bell: its frame at the lip's middle, x up its axis.
#[derive(Debug, Clone, Copy)]
pub struct Bell {
    pub frame: Frame,
}

impl Bell {
    pub fn r(&self, x: f32) -> f32 {
        BELL_R.0 + (BELL_R.1 - BELL_R.0) * (x / BELL_LEN).clamp(0.0, 1.0)
    }
}

pub fn bells() -> [Bell; 3] {
    BELLS.map(|y| Bell { frame: TAIL_S.frame().at(Vec3::new(-20.0, y, 3.0)).pitched(-BELL_UP) })
}

/// A bell's wall: eight panels round its axis.
fn bell_solids(out: &mut Vec<Piece>, b: &Bell) {
    let n = 8;
    let k = 1.0 / (std::f32::consts::PI / n as f32).cos();
    let at = |x: f32, i: usize| {
        let a = std::f32::consts::TAU * (i as f32 + 0.5) / n as f32;
        let r = (b.r(x) + 0.3) * k;
        Vec3::new(x, a.cos() * r, a.sin() * r)
    };
    for s in 0..3 {
        let (xa, xb) = (BELL_LEN * s as f32 / 3.0, BELL_LEN * (s + 1) as f32 / 3.0);
        for i in 0..n {
            let quad = [at(xa, i), at(xa, i + 1), at(xb, i), at(xb, i + 1)];
            // (out is away from the axis: `inside` is on it)
            panel(out, &b.frame, quad, Vec3::new((xa + xb) * 0.5, 0.0, 0.0), THICK);
        }
    }
}

// ------------------------------------------------------------------------------------------------ the hulls

fn run_of(sec: &Section, x_off: f32) -> Run {
    Run { frame: sec.frame(), x_off }
}

/// The hatches' open runs over a hold (local x).
fn hatch_cuts(x_off: f32, len: f32) -> Vec<Cut> {
    OPEN_TOP
        .iter()
        .map(|&(a, b)| ((a - x_off).max(PLATE), (b - x_off).min(len - PLATE)))
        .filter(|x| x.1 - x.0 > 2.0)
        .map(|x| Cut::Top { x, half: HATCH_HALF })
        .collect()
}

/// A hold's skin, the bulkheads that close its wing spaces at the built box's ends, the deck from its top deck out
/// to the skin, its tunnels.
fn hold(out: &mut Vec<Piece>, sec: &Section, x_off: f32, x: (f32, f32), breaches: &[Breach], gashes: &[Gash]) {
    let run = run_of(sec, x_off);
    let ts: Vec<Tunnel> = breaches.iter().map(|b| tunnel(sec, x_off, *b)).collect();
    let mut cuts = hatch_cuts(x_off, sec.len);
    cuts.extend(ts.iter().map(|t| Cut::Mouth(*t)));
    cuts.extend(gashes.iter().map(|g| Cut::Gash(*g)));
    skin(out, &run, x, &cuts, false);
    let w = sec.half_w;
    // (shut below the top deck only: the galleries under the shoulders are open at their ends)
    for x in [(0.0, PLATE), (sec.len - PLATE, sec.len)] {
        end_plate(out, &run, x, &[(-w, w, 0.0, 99.0), (-99.0, 99.0, sec.top, 99.0)]);
    }
    // the wing tanks' tops: the top deck runs out to the skin under the shoulders
    let mut k = Kit::new(out, sec.frame());
    let n = (sec.len / 8.5).ceil() as usize;
    for i in 0..n {
        let (xa, xb) = (sec.len * i as f32 / n as f32, sec.len * (i + 1) as f32 / n as f32);
        let reach =
            [xa, (xa + xb) * 0.5, xb].iter().map(|x| half_at(&ring_at(x + x_off), sec.top)).fold(f32::MAX, f32::min);
        for side in [-1.0, 1.0] {
            let (a, b) = (side * w, side * (reach - 0.25));
            // (a catwalk's plate: the art lashes cargo on a deck, and there is no head room for it here)
            k.bx((xa, xb), (a.min(b), a.max(b)), (sec.top - 0.4, sec.top), Role::Catwalk);
        }
    }
    for t in &ts {
        tunnel_solids(out, t);
    }
}

/// The Tail: its skin with the crown stripped to hoops over the roof, the stern's plate round the bells, the
/// bulkheads at the built box's ends, the roof's edge out to the skin, the fin's stump, the bells.
fn tail(out: &mut Vec<Piece>) {
    let sec = &TAIL_S;
    let run = run_of(sec, TAIL_X);
    let ts: Vec<Tunnel> = super::hulls::TAIL_BREACHES.iter().map(|b| tunnel(sec, TAIL_X, *b)).collect();
    let bells = bells();
    let mut cuts = vec![Cut::Crown { x: CROWN }];
    cuts.extend(ts.iter().map(|t| Cut::Mouth(*t)));
    cuts.extend(bells.iter().map(|b| Cut::Bell(*b)));
    skin(out, &run, TAIL_RUN, &cuts, false);
    // the hoops over the roof
    for x in HOOPS {
        let gs: Vec<f32> = girths(&run.ring(x)).into_iter().filter(|g| *g >= 6.0 && *g <= 16.0).collect();
        for w in gs.windows(2) {
            let quad = [run.at(x - 0.3, w[0]), run.at(x - 0.3, w[1]), run.at(x + 0.3, w[0]), run.at(x + 0.3, w[1])];
            panel(out, &run.frame, quad, run.mid(x), HOOP_DEPTH);
        }
    }
    let w = sec.half_w;
    // the stern's plate, with an eight-sided hole for each bell (a square, and its corners filled)
    let cap_x = TAIL_RUN.0;
    let holes: Vec<(Vec3, f32)> = bells
        .iter()
        .map(|b| {
            // where the bell's axis crosses the plate
            let d = (cap_x + 20.0) / BELL_UP.to_radians().cos();
            (run.frame.local(b.frame.p(Vec3::new(d, 0.0, 0.0))), b.r(d) + 0.3)
        })
        .collect();
    let open: Vec<_> = holes.iter().map(|(c, h)| (c.y - h, c.y + h, c.z - h, c.z + h)).collect();
    end_plate(out, &run, (cap_x, cap_x + THICK), &open);
    let r = run.ring(cap_x);
    for (c, h) in &holes {
        let f = run.frame.at(Vec3::new(cap_x, c.y, c.z)).rolled(45.0);
        let mut k = Kit::new(out, f);
        for (y, z) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            // (only inside the section: the outer bells stand part out of the boat-tail)
            let mid = run.frame.local(f.p(Vec3::new(0.0, y * h * 1.2, z * h * 1.2)));
            if mid.y.abs() > half_at(&r, mid.z) - 0.5 {
                continue;
            }
            let (a, b) = (Vec2::new(y, z) * *h, Vec2::new(y, z) * *h * 1.42);
            let side = Vec2::new(z, y).abs() * *h * 0.42;
            let (lo, hi) = (a.min(b) - side, a.max(b) + side);
            k.bx((0.0, THICK), (lo.x, hi.x), (lo.y, hi.y), Role::Skin);
        }
    }
    // the bulkheads at the built box's ends: the stern's shuts the crown over the roof too
    end_plate(out, &run, (-PLATE, 0.0), &[(-w, w, 0.0, sec.top)]);
    end_plate(out, &run, (sec.len, sec.len + PLATE), &[(-w, w, 0.0, 99.0)]);
    // the roof's edge out to the skin's shoulder
    let mut k = Kit::new(out, sec.frame());
    let n = (sec.len / 12.5).ceil() as usize;
    for i in 0..n {
        let (xa, xb) = (sec.len * i as f32 / n as f32, sec.len * (i + 1) as f32 / n as f32);
        let reach = [xa, (xa + xb) * 0.5, xb].iter().map(|x| run.ring(*x).bs).fold(f32::MAX, f32::min);
        for side in [-1.0, 1.0] {
            let (a, b) = (side * w, side * (reach - 0.2));
            k.bx((xa, xb), (a.min(b), a.max(b)), (sec.top - 0.4, sec.top), Role::Hull);
        }
    }
    // the fin's stump
    for (xa, xb, top) in FIN {
        k.bx((xa, xb), (-FIN_HALF, FIN_HALF), (sec.top, top), Role::Skin);
    }
    for t in &ts {
        tunnel_solids(out, t);
    }
    for b in &bells {
        bell_solids(out, b);
    }
}

// ------------------------------------------------------------------------------------------------ the thrown pieces

/// Where each thrown piece lies (the Blender file's node names; the art lays the mesh by the same frames).
pub fn thrown_frames() -> Vec<(&'static str, Frame)> {
    use super::layout::{scar, scar_at, scar_floor};
    let ember = |s: f32, t: f32, dz: f32| scar_at(s).at(Vec3::new(0.0, t, scar_floor(s) + dz));
    vec![
        (
            "neck",
            scar_at(482.0).at(Vec3::new(0.0, 6.0, scar_floor(482.0) - 1.6)).turned(-37.0).pitched(7.0).rolled(34.0),
        ),
        ("lift_pod", scar().at(Vec3::new(372.0, 46.0, 2.6)).turned(-68.0).pitched(16.0)),
        ("tank_whole", ember(141.0, 15.0, 3.6)),
        ("tank_burst", ember(186.0, -12.0, 2.2)),
        ("tank_dome", ember(224.0, 11.0, -1.4)),
        ("cage", ember(164.0, 3.0, 0.2).turned(64.0).rolled(-12.0)),
        ("ring_arc", AFT_S.frame().at(Vec3::new(AFT_S.len + 7.0, 1.0, 0.0)).rolled(5.0)),
    ]
}

/// The neck's collidable run (local x): its torn ends are shut a little inside the tear.
pub const NECK_RUN: (f32, f32) = (-13.0, 12.5);
/// A ball tank's radius.
pub const TANK_R: f32 = 6.4;
/// The coupling ring's arc: its girth in two pieces (from above the south-east chine over the top to the middle;
/// the north leg from its shoulder down into the ground: the north shoulder between them is gone, and the jump across
/// the Spine Gap from top deck to top deck goes through there), its half width and depth.
pub const ARC_GIRTH: [(f32, f32); 2] = [(4.25, 11.3), (16.0, 19.5)];
pub const ARC_HALF: f32 = 1.1;
pub const ARC_DEPTH: f32 = 2.2;

fn prism(out: &mut Vec<Piece>, f: Frame, x0: f32, x1: f32, r: f32) {
    Kit::new(out, f).shape(Shape::Prism { x0, x1, r, sides: 8 }, Role::Skin);
}

/// A lift pod round its own middle, x along it (nose at -x).
fn lift_pod(out: &mut Vec<Piece>, f: Frame) {
    prism(out, f, -18.0, -13.0, 2.6);
    prism(out, f, -13.0, 15.0, 4.5);
    prism(out, f, 15.0, 17.0, 3.6);
}

fn thrown(out: &mut Vec<Piece>) {
    let frames = thrown_frames();
    let at = |name: &str| frames.iter().find(|f| f.0 == name).expect("a thrown piece").1;
    // the neck: a drum, shut at both ends
    let neck = Run { frame: at("neck"), x_off: NECK_X };
    skin(out, &neck, NECK_RUN, &[], false);
    end_plate(out, &neck, (NECK_RUN.0, NECK_RUN.0 + THICK), &[]);
    end_plate(out, &neck, (NECK_RUN.1 - THICK, NECK_RUN.1), &[]);
    lift_pod(out, at("lift_pod"));
    for name in ["tank_whole", "tank_burst", "tank_dome"] {
        let f = at(name);
        let r = TANK_R;
        prism(out, f, -r * 0.4, r * 0.4, r * 0.95);
        for s in [-1.0, 1.0] {
            prism(out, f, (s * r * 0.4).min(s * r * 0.76), (s * r * 0.4).max(s * r * 0.76), r * 0.74);
            prism(out, f, (s * r * 0.76).min(s * r * 0.96), (s * r * 0.76).max(s * r * 0.96), r * 0.42);
        }
    }
    // the cage: its longerons and the bars across them
    let mut k = Kit::new(out, at("cage"));
    for (y, z) in [(-7.0, 0.3), (7.0, 0.3)] {
        k.bx((-15.0, 15.0), (y - 0.6, y + 0.6), (z - 0.5, z + 0.6), Role::Skin);
    }
    k.bx((-15.0, 15.0), (-7.9, -6.6), (7.2, 9.6), Role::Skin);
    for x in [-14.0, -5.0, 4.0, 13.0] {
        k.bx((x - 0.3, x + 0.3), (-7.0, 7.0), (0.0, 0.6), Role::Skin);
    }
    // the coupling ring's arc over the Spine Gap
    let arc = Run { frame: at("ring_arc"), x_off: RING_X };
    let r = arc.ring(0.0);
    for (g0, g1) in ARC_GIRTH {
        let mut gs: Vec<f32> = girths(&r).into_iter().filter(|g| *g > g0 && *g < g1).collect();
        gs.insert(0, g0);
        gs.push(g1);
        for w in gs.windows(2) {
            let quad =
                [arc.at(-ARC_HALF, w[0]), arc.at(-ARC_HALF, w[1]), arc.at(ARC_HALF, w[0]), arc.at(ARC_HALF, w[1])];
            panel(out, &arc.frame, quad, arc.mid(0.0), ARC_DEPTH);
        }
    }
    // Hold Aft's port outrigger, wrenched up, its lift pod still on it
    let root = Vec3::new(RING_X - AFT_X - 3.0, -29.4, 8.0);
    let f = AFT_S.frame().at(root).rolled(24.0);
    let mut k = Kit::new(out, f);
    for dx in [-4.0, 4.0] {
        k.bx((dx - 1.0, dx + 1.0), (-15.0, 0.0), (-1.0, 1.0), Role::Skin);
    }
    lift_pod(out, Frame { o: f.p(Vec3::new(0.0, -19.0, 0.0)), ..AFT_S.frame() });
}

/// Every solid of the shaped hull.
pub fn pieces(out: &mut Vec<Piece>) {
    tail(out);
    hold(out, &AFT_S, AFT_X, AFT_RUN, &super::hulls::AFT_BREACHES, &AFT_GASHES);
    hold(out, &FORE_S, FORE_X, FORE_RUN, &super::hulls::FORE_BREACHES, &[]);
    thrown(out);
}

/// What the Blender build cuts out of the shaped skin, as JSON: each tunnel as the eight corners of its cutter and
/// each bell as its lip's middle, its axis and its radii, all in their hull's own frame.
pub fn openings_json() -> String {
    let v = |p: Vec3| format!("[{:.3}, {:.3}, {:.3}]", p.x, p.y, p.z);
    let mut s = String::from("{\n  \"tunnels\": [\n");
    let ts = tunnels();
    for (i, (name, t)) in ts.iter().enumerate() {
        let f = match *name {
            "tail" => TAIL_S.frame(),
            "hold_aft" => AFT_S.frame(),
            _ => FORE_S.frame(),
        };
        let hx = t.half();
        let mut c = Vec::new();
        for z in [-8.0, t.h] {
            for (x, y) in [(-hx, 1.5), (hx, 1.5), (hx, t.len + 4.0), (-hx, t.len + 4.0)] {
                c.push(v(f.local(t.frame.p(Vec3::new(x, y, z)))));
            }
        }
        s += &format!(
            "    {{\"piece\": \"{name}\", \"corners\": [{}]}}{}\n",
            c.join(", "),
            if i + 1 < ts.len() { "," } else { "" }
        );
    }
    s += "  ],\n  \"bells\": [\n";
    let f = TAIL_S.frame();
    let bs = bells();
    for (i, b) in bs.iter().enumerate() {
        s += &format!(
            "    {{\"lip\": {}, \"axis\": {}, \"len\": {BELL_LEN}, \"r\": [{}, {}]}}{}\n",
            v(f.local(b.frame.o)),
            v(Vec3::new(b.frame.u.dot(f.u), b.frame.u.dot(f.v), b.frame.u.dot(f.w))),
            BELL_R.0,
            BELL_R.1,
            if i + 1 < bs.len() { "," } else { "" }
        );
    }
    s += "  ],\n  \"gashes\": [\n";
    let gs: Vec<(&str, &Gash)> =
        AFT_GASHES.iter().map(|g| ("hold_aft", g)).chain(BOW_GASHES.iter().map(|g| ("bow", g))).collect();
    for (i, (piece, g)) in gs.iter().enumerate() {
        s += &format!(
            "    {{\"piece\": \"{piece}\", \"lo\": {}, \"hi\": {}}}{}\n",
            v(Vec3::new(g.0, g.2, g.4)),
            v(Vec3::new(g.1, g.3, g.5)),
            if i + 1 < gs.len() { "," } else { "" }
        );
    }
    s += "  ]\n}\n";
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes what the Blender build reads.
    #[test]
    #[ignore = "HULLFALL_SKIN=1 cargo test -p vetf_map_hullfall write_skin_openings -- --ignored"]
    fn write_skin_openings() {
        assert!(std::env::var("HULLFALL_SKIN").is_ok());
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../art/blender/skin_openings.json");
        std::fs::write(path, openings_json()).unwrap();
    }

    /// The Blender build's copy is this code's.
    #[test]
    fn the_blender_builds_openings_are_this_codes() {
        let text = include_str!("../../art/blender/skin_openings.json");
        assert_eq!(text, openings_json(), "run write_skin_openings, then rebuild wreck.glb");
    }

    #[test]
    fn the_skin_wraps_the_built_boxes() {
        for (sec, off) in [(&TAIL_S, TAIL_X), (&AFT_S, AFT_X), (&FORE_S, FORE_X)] {
            for x in [0.0, sec.len * 0.5, sec.len] {
                let r = ring_at(x + off);
                for z in [0.0, sec.top * 0.5, sec.top] {
                    assert!(half_at(&r, z) > sec.half_w, "x {x} z {z}: {} > {}", half_at(&r, z), sec.half_w);
                }
            }
        }
    }

    #[test]
    fn every_tunnel_reaches_through_the_skin() {
        for (name, t) in tunnels() {
            assert!(t.len > 3.0 && t.len < 24.0, "{name}: {t:?}");
        }
    }
}
