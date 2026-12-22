//! The throw, worked out before your eyes (Alex, 2026-12-22: "it should look like a robot making calculations ... draw
//! on the floor and show some math ... like how on shows they do those live calculations animations", "like the screen is
//! being used as a sketch paper"). With a grenade in hand you look at a spot, and this draws the throw that ends up
//! there all over the view, which turns into a cheap picture meanwhile ([`super::sketch`]): its path, bounce, ring and
//! distance in the world; down the left the same flight from the side and its sums, a first try struck out. Each piece
//! draws itself in, in turn, in a slightly unsteady line. All of it is the simulation's own answer ([`solve_throw`]), so
//! the ring is where it really ends; amber when something keeps it from the spot you look at.
//!
//! Off a wall: a frame with `bank_shots` (`frames.ron`; REARVIEW) sees the wall gridded, the angles in and out, and
//! where the thing ends up; the others see the throw as far as the wall.
//!
//! A link spike flies straight where you look and gets only its line, with THROW LINE on (Settings > Gameplay). The
//! soft underhand lob (RMB) and a quick throw get nothing.
//!
//! Cheap: thin gizmo lines and stroke text, no meshes, lights or textures; the throw is worked out again only when the
//! view moved (or a few times a second, for doors).

use super::sketch::{SketchPage, pen};
use super::{ViewCamera, vfov_of};
use crate::client::{LocalControl, Smoothed};
use crate::config::{CurrentLevel, Data};
use crate::settings::Settings;
use bevy::prelude::*;
use lightyear::prelude::*;
use std::f32::consts::TAU;
use vetf_net::*;
use vetf_sim::throwable::aim::{Solved, solve_throw};
use vetf_sim::throwable::{Kick, ThrowHand, ThrowKind, ThrowStyle, predict_path};

/// Worked out again at least this often (s), for what moved while the view did not.
const REFRESH_S: f32 = 0.15;
/// The pen's hand: its lines are redrawn this many times a second, each a little differently.
const REDRAWS_PER_S: f32 = 7.0;
/// A plain line's colour, for the spike's.
const SPIKE: Color = Color::srgba(0.35, 1.0, 0.85, 0.95);

fn mint() -> Color {
    pen(0.16, 1.0, 0.73)
}
fn paper() -> Color {
    pen(0.85, 0.96, 1.0)
}
fn faint() -> Color {
    pen(0.32, 0.42, 0.48)
}
fn amber() -> Color {
    pen(1.0, 0.45, 0.06)
}

/// Everything on the page: drawn over the world.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct Page;

/// The throw itself and what matters most: the same, thicker.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct PageBold;

pub struct ThrowLinePlugin;

impl Plugin for ThrowLinePlugin {
    fn build(&self, app: &mut App) {
        let line = |width: f32| GizmoConfig {
            depth_bias: -1.0,
            line: GizmoLineConfig { width, joints: GizmoLineJoint::Round(2), ..default() },
            ..default()
        };
        app.insert_gizmo_config(Page, line(2.6)).insert_gizmo_config(PageBold, line(4.5));
    }
}

/// The throw to draw for a hand, if any: what the robot is working out (in hand, or winding up).
pub fn throw_to_draw(hand: &ThrowHand) -> Option<ThrowKind> {
    match hand.windup {
        Some(w) => (w.kind == ThrowKind::Knife || w.style == ThrowStyle::Aimed).then_some(w.kind),
        None => hand.selected,
    }
}

/// The throw on show: since when, what it was worked out for, and when.
#[derive(Default)]
pub(crate) struct Shown {
    kind: Option<ThrowKind>,
    since: f32,
    at: (Vec3, f32, f32),
    worked_out: f32,
    throw: Solved,
}

/// How far a piece that starts `from` seconds in and takes `takes` has drawn itself.
fn drawn(t: f32, from: f32, takes: f32) -> f32 {
    let x = ((t - from) / takes).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The first `k` (0..1) of a line's points.
fn part(points: &[Vec3], k: f32) -> impl Iterator<Item = Vec3> + '_ {
    points.iter().copied().take((points.len() as f32 * k).ceil() as usize)
}

/// Draws our throw while one is in hand.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn draw_throw_line(
    settings: Res<Settings>,
    data: Res<Data>,
    control: Res<LocalControl>,
    (time, fixed): (Res<Time>, Res<Time<Fixed>>),
    level: Option<Res<CurrentLevel>>,
    editor: Option<Res<crate::build_editor::EditorActive>>,
    me: Query<(&PlayerItems, &PlayerMove, Option<&Smoothed>, &Vitals, &PlayerLoadout), With<Controlled>>,
    camera: Query<(&Transform, &Projection), With<ViewCamera>>,
    mut shown: Local<Shown>,
    mut page: ResMut<SketchPage>,
    mut spike: Gizmos,
    (thin, bold): (Gizmos<Page>, Gizmos<PageBold>),
) {
    let now = time.elapsed_secs();
    let own = me.iter().next().filter(|(.., v, _)| !v.health.dead && !editor.is_some_and(|e| e.0));
    let kind = own.and_then(|(items, ..)| throw_to_draw(&items.0.throw));
    let up = own.is_some() && level.is_some() && !camera.is_empty() && kind.is_some_and(|k| k != ThrowKind::Knife);
    if page.want != up {
        page.want = up;
    }
    let (Some(level), Some((_, mv, smoothed, _, loadout)), Some(kind), Some((cam, projection))) =
        (level, own, kind, camera.iter().next())
    else {
        shown.kind = None;
        return;
    };
    // From where the view is this frame (the eye blended between ticks, as the camera is).
    let feet = smoothed.map_or(mv.0.pos, |s| s.prev.lerp(s.curr, fixed.overstep_fraction()));
    let eye = feet + Vec3::Y * mv.0.eye;
    let dt = data.tick_dt();
    if kind == ThrowKind::Knife {
        shown.kind = None;
        if settings.gameplay.throw_line {
            let t = &data.throwables;
            let (o, v) = vetf_sim::throwable::launch_knife(t, &level.world, eye, mv.0.vel, control.yaw, control.pitch);
            let max = (t.projectile.max_flight_s / dt).ceil() as u32 + 2;
            spike.linestrip(predict_path(t, &level, kind, o, v, u16::MAX, dt, max).points, SPIKE);
        }
        return;
    }
    if shown.kind != Some(kind) {
        *shown = Shown { kind: Some(kind), since: now, worked_out: f32::MIN, ..default() };
    }
    let at = (eye, control.yaw, control.pitch);
    if at != shown.at || now - shown.worked_out > REFRESH_S {
        shown.throw = solve_throw(&data.throwables, &level, kind, eye, control.yaw, control.pitch, dt);
        (shown.at, shown.worked_out) = (at, now);
    }
    let banks = loadout.0.frame(&data).bank_shots;
    let sheet = Sheet {
        s: seen_by(&shown.throw, banks),
        ok: shown.throw.miss_m <= data.throwables.throw.aim.blocked_m,
        t: now - shown.since,
        half: (vfov_of(projection) * 0.5).tan(),
        cam: *cam,
        redraw: (now * REDRAWS_PER_S) as u32,
        gravity: data.throwables.projectile.gravity,
        keeps: data.throwables.projectile.restitution,
    };
    let mut pens = Pens { thin, bold, sheet: &sheet, strokes: 0 };
    draw_in_the_world(&mut pens);
    draw_the_sums(&mut pens);
}

/// The throw as a frame sees it: whole, or up to the first wall it bounces off.
pub fn seen_by(s: &Solved, banks: bool) -> Solved {
    let mut s = s.clone();
    if !banks && let Some(i) = s.path.kicks.iter().position(Kick::wall) {
        let k = s.path.kicks[i];
        s.path.points.truncate(k.point);
        s.path.points.push(k.at);
        s.path.kicks.truncate(i);
        s.path.bounces.truncate(i);
        s.path.burst = None;
    }
    s
}

/// What this frame's page shows.
struct Sheet {
    s: Solved,
    ok: bool,
    /// Since it began (s).
    t: f32,
    /// The tangent of half the vertical field of view.
    half: f32,
    cam: Transform,
    redraw: u32,
    gravity: f32,
    keeps: f32,
}

impl Sheet {
    /// A place on the page: from the middle of the screen, 1 is half its height.
    fn on(&self, p: Vec2) -> Vec3 {
        self.cam.translation + self.cam.rotation * (p * self.half).extend(-1.0)
    }

    /// Where the page has a point of the world (None: behind the eye).
    fn of(&self, p: Vec3) -> Option<Vec2> {
        let v = self.cam.rotation.inverse() * (p - self.cam.translation);
        (v.z < -0.1).then(|| v.truncate() / (-v.z * self.half))
    }
}

/// How wide a letter of the line font is, in its units (a capital is 21 high); `~` is a theta and `^` a degree sign.
fn letter_width(c: char) -> f32 {
    match c {
        '.' | ',' | 'i' | 'l' => 9.0,
        ' ' | '^' => 14.0,
        't' => 12.0,
        '=' | '+' => 26.0,
        'm' | 'w' => 28.0,
        _ => 20.0,
    }
}

/// The two pens, and the hand that holds them.
struct Pens<'w, 's, 'a> {
    thin: Gizmos<'w, 's, Page>,
    bold: Gizmos<'w, 's, PageBold>,
    sheet: &'a Sheet,
    strokes: u32,
}

impl Pens<'_, '_, '_> {
    /// The hand's tremble for the next point (-1..1 each way).
    fn tremble(&mut self) -> Vec2 {
        self.strokes = self.strokes.wrapping_add(1);
        let h = |k: u32| {
            let x = (self.strokes.wrapping_mul(0x9E37_79B9) ^ self.sheet.redraw.wrapping_mul(0x85EB_CA6B) ^ k)
                .wrapping_mul(0xC2B2_AE35);
            ((x ^ (x >> 15)) & 0xFFFF) as f32 / 32767.5 - 1.0
        };
        Vec2::new(h(1), h(77))
    }

    /// A line on the page, the first `k` of it.
    fn line(&mut self, points: &[Vec2], c: Color, k: f32) {
        let n = (points.len() as f32 * k).ceil() as usize;
        let sheet = self.sheet;
        let shaky: Vec<Vec3> = points.iter().take(n).map(|p| sheet.on(*p + self.tremble() * 0.0016)).collect();
        self.thin.linestrip(shaky, c);
    }

    fn stroke(&mut self, a: Vec2, b: Vec2, c: Color, k: f32) {
        let points: Vec<Vec2> = (0..=6).map(|i| a.lerp(b, i as f32 / 6.0)).collect();
        self.line(&points, c, k);
    }

    /// A line in the world, drawn over whatever is in front of it.
    fn world(&mut self, points: &[Vec3], c: Color, k: f32) {
        self.thin.linestrip(part(points, k), c);
    }

    /// Words on the page from their left end, `size` high, the first `k` of them; where they end.
    fn words(&mut self, at: Vec2, size: f32, words: &str, c: Color, k: f32) -> Vec2 {
        let n = (words.chars().count() as f32 * k).ceil() as usize;
        let unit = size / 21.0;
        let mut x = at.x;
        for ch in words.chars().take(n) {
            let w = letter_width(ch) * unit;
            let middle = Vec2::new(x + w * 0.5, at.y);
            let put = |g: &mut Gizmos<Page>, sheet: &Sheet, p: Vec2, size: f32, s: &str| {
                g.text(Isometry3d::new(sheet.on(p), sheet.cam.rotation), s, size * sheet.half, Vec2::ZERO, c);
            };
            match ch {
                ' ' => {}
                '~' => {
                    put(&mut self.thin, self.sheet, middle, size, "0");
                    self.stroke(middle - Vec2::X * w * 0.25, middle + Vec2::X * w * 0.25, c, 1.0);
                }
                '^' => put(&mut self.thin, self.sheet, middle + Vec2::Y * size * 0.4, size * 0.4, "o"),
                _ => put(&mut self.thin, self.sheet, middle, size, ch.encode_utf8(&mut [0; 4])),
            }
            x += w;
        }
        Vec2::new(x, at.y)
    }
}

fn ring(at: Vec3, normal: Vec3, r: f32) -> Vec<Vec3> {
    let q = Quat::from_rotation_arc(Vec3::Y, normal);
    (0..=40).map(|i| at + q * (Quat::from_rotation_y(TAU * i as f32 / 40.0) * Vec3::X * r)).collect()
}

/// The path, the bounce, the measure along the floor and the ring; off a wall, the wall and its angles.
fn draw_in_the_world(p: &mut Pens) {
    let sheet = p.sheet;
    let (s, t) = (&sheet.s, sheet.t);
    let Some(last) = s.path.points.last().copied() else { return };
    let end = s.path.burst.unwrap_or(last);
    let c = if sheet.ok { mint() } else { amber() };
    p.bold.linestrip(part(&s.path.points, drawn(t, 0.0, 0.3)), c);
    let up = Vec3::Y * 0.02;
    let whole = s.path.burst.is_some();
    let normal = if whole { Vec3::Y } else { (sheet.cam.translation - end).normalize_or(Vec3::Y) };
    p.bold.linestrip(part(&ring(end + up, normal, if whole { 0.5 } else { 0.2 }), drawn(t, 0.15, 0.2)), c);
    let long = (end - s.origin).with_y(0.0).length();
    let n = (end - s.origin).with_y(0.0).normalize_or(Vec3::NEG_Z);
    let side = n.cross(Vec3::Y);
    let wall = s.path.kicks.iter().find(|k| k.wall()).copied();
    // How far: beside the ring; off a wall on its other side, clear of the angles.
    let (from, off) = if wall.is_some() {
        (end - side * 0.6, Vec2::new(-0.26, 0.0))
    } else {
        (end + side * 0.6, Vec2::new(0.03, 0.05))
    };
    if let Some(at) = sheet.of(from) {
        p.words(at + off, 0.062, &format!("{long:.1} m"), paper(), drawn(t, 0.25, 0.2));
    }
    let Some(k) = wall else {
        // The measure: along the floor beside the flight, an arrow at the ring.
        let level = s.path.points.iter().all(|q| q.y > end.y - 0.1);
        if whole && level && long > 3.0 {
            let k = drawn(t, 0.3, 0.3);
            let foot = s.origin.with_y(end.y) + side * 0.9 + up;
            let (a, b) = (foot + n * 2.0, foot + n * long);
            p.world(&(0..=16).map(|i| a.lerp(b, i as f32 / 16.0)).collect::<Vec<_>>(), paper(), k);
            if k >= 1.0 {
                p.world(&[b - side * 0.3, b + side * 0.25], paper(), 1.0);
                p.world(&[b - n * 0.35 - side * 0.14, b, b - n * 0.35 + side * 0.14], paper(), 1.0);
                for m in 3..(long as u32 + 1) {
                    let at = foot + n * m as f32;
                    p.world(&[at, at + side * if m % 5 == 0 { 0.3 } else { 0.12 }], faint(), 1.0);
                }
            }
        }
        if let Some(b) = s.path.kicks.first() {
            p.world(&ring(b.at - Vec3::Y * 0.04, Vec3::Y, 0.22), paper(), drawn(t, 0.35, 0.2));
            let on = (end - b.at).with_y(0.0).length();
            if let Some(at) = sheet.of(b.at).filter(|_| on > 0.3) {
                let q = at + Vec2::new(-0.5, -0.09);
                let e = p.words(q, 0.04, &format!("bounce +{on:.1} m"), paper(), drawn(t, 0.55, 0.25));
                p.stroke(e + Vec2::new(0.015, 0.01), at + Vec2::new(-0.03, -0.015), paper(), drawn(t, 0.55, 0.3));
            }
        }
        return;
    };
    // The wall as the robot sees it: gridded round the bounce, the angle in, the angle out, what it keeps.
    let along = k.normal.cross(Vec3::Y).normalize_or(Vec3::X);
    let skin = k.normal * 0.02;
    let g = drawn(t, 0.2, 0.3);
    for i in -2..=2 {
        let (x, y) = (along * i as f32 * 0.7, Vec3::Y * i as f32 * 0.5);
        p.world(&[k.at + skin + x - Vec3::Y, k.at + skin + x - Vec3::Y + Vec3::Y * 2.0 * g], faint(), 1.0);
        p.world(&[k.at + skin + y - along * 1.4, k.at + skin + y - along * 1.4 + along * 2.8 * g], faint(), 1.0);
    }
    p.bold.linestrip(part(&ring(k.at + skin, k.normal, 0.22), drawn(t, 0.3, 0.2)), c);
    let g = drawn(t, 0.4, 0.3);
    // Seen from above, on the level of the floor it goes on to.
    let foot = k.at.with_y(end.y.min(k.at.y)) + up;
    p.world(&[k.at, foot], faint(), g);
    p.world(&[foot, foot + k.normal * 1.9 * g], paper(), 1.0);
    let flat = |v: Vec3| v.with_y(0.0).normalize_or(k.normal);
    for (v, word, down) in [(-flat(k.came), "in", 0.12), (flat(k.went), "out", 0.05)] {
        let a = k.normal.angle_between(v);
        let turn = Quat::from_axis_angle(k.normal.cross(v).normalize_or(Vec3::Y), a / 14.0);
        let mut arm = k.normal * 1.2;
        let arc: Vec<Vec3> = (0..15)
            .map(|_| {
                let q = foot + arm;
                arm = turn * arm;
                q
            })
            .collect();
        p.world(&arc, amber(), g);
        if let Some(at) = sheet.of(arc[7]) {
            let words = format!("{word} {:.0}^", a.to_degrees());
            p.words(at + Vec2::new(0.03, -down), 0.05, &words, amber(), drawn(t, 0.55, 0.2));
        }
    }
    if let Some(at) = sheet.of(k.at) {
        let q = at + Vec2::new(-0.5, -0.14);
        let e = p.words(q, 0.04, &format!("keeps {:.0}%", sheet.keeps * 100.0), paper(), drawn(t, 0.7, 0.2));
        p.stroke(e + Vec2::new(0.015, 0.01), at + Vec2::new(-0.04, -0.02), paper(), drawn(t, 0.7, 0.25));
    }
}

/// Down the left of the page: the flight from the side, and the sums.
fn draw_the_sums(p: &mut Pens) {
    let sheet = p.sheet;
    let (s, t) = (&sheet.s, sheet.t);
    let Some(end) = s.path.points.last().copied() else { return };
    // Along the ground, however it turns.
    let mut run = 0.0;
    let mut flight = vec![Vec2::ZERO; s.path.points.len()];
    let floor = end.y.min(s.origin.y);
    for (i, q) in s.path.points.iter().enumerate() {
        if i > 0 {
            run += (*q - s.path.points[i - 1]).with_y(0.0).length();
        }
        flight[i] = Vec2::new(run, q.y - floor);
    }
    if run < 0.5 {
        return;
    }
    let c = if sheet.ok { mint() } else { amber() };
    let left = -1.62;
    let base = Vec2::new(left, 0.40);
    let top = flight.iter().copied().fold(Vec2::ZERO, |a, b| if b.y > a.y { b } else { a });
    let scale = (0.9 / run).min(0.42 / top.y.max(0.1));
    let k = drawn(t, 0.25, 0.4);
    p.stroke(base - Vec2::X * 0.02, base + Vec2::X * (run * scale + 0.04), paper(), k);
    let line: Vec<Vec2> = flight.iter().step_by(3).chain(flight.last()).map(|q| base + *q * scale).collect();
    p.line(&line, c, k);
    let speed = s.vel.length().max(1e-3);
    let angle = (s.vel.y / speed).asin();
    let k = drawn(t, 0.45, 0.2);
    let hand = base + flight[0] * scale;
    if k > 0.0 {
        p.stroke(hand, hand + Vec2::X * 0.24, faint(), k);
        let arc: Vec<Vec2> = (0..=10).map(|i| hand + Vec2::from_angle(angle * i as f32 / 10.0) * 0.14).collect();
        p.line(&arc, amber(), k);
        p.words(hand + Vec2::new(0.155, 0.03 * angle.signum()), 0.04, "~", amber(), k);
        let peak = base + top * scale;
        for i in (0..10).step_by(2) {
            let at = |i: usize| Vec2::new(peak.x, base.y).lerp(peak, i as f32 / 10.0 * k);
            p.stroke(at(i), at(i + 1), faint(), 1.0);
        }
        p.words(Vec2::new(peak.x + 0.02, base.y + 0.05), 0.042, &format!("h {:.1}", top.y), paper(), k);
        if let Some(w) = s.path.kicks.iter().find(|k| k.wall()) {
            let x = base.x + flight[w.point.min(flight.len() - 1)].x * scale;
            p.stroke(Vec2::new(x, base.y), Vec2::new(x, base.y + 0.26), amber(), k);
            p.words(Vec2::new(x - 0.05, base.y - 0.05), 0.036, "wall", amber(), k);
        }
    }
    // The sums: a first try struck out, the angle, how far it flies, the answer boxed.
    let row = |i: f32| Vec2::new(left, 0.24 - 0.105 * i);
    let first = s.path.kicks.first().map_or(run, |k| flight[k.point.min(flight.len() - 1)].x);
    let level = speed * angle.cos();
    let e = p.words(row(0.0), 0.05, &format!("v = {:.1}", speed * 1.08), faint(), drawn(t, 0.4, 0.15));
    p.stroke(row(0.0) - Vec2::new(0.02, 0.015), e + Vec2::new(0.02, 0.02), amber(), drawn(t, 0.6, 0.1));
    p.words(e + Vec2::X * 0.06, 0.056, &format!("{speed:.1} m/s"), paper(), drawn(t, 0.65, 0.2));
    let sums = format!("~ = {:.0}^  g = {:.0}", angle.to_degrees(), sheet.gravity);
    p.words(row(1.0), 0.05, &sums, paper(), drawn(t, 0.55, 0.2));
    p.words(row(2.0), 0.06, "x = v cos~ t", paper(), drawn(t, 0.7, 0.2));
    let sums = format!("= {speed:.1} * {:.2} * {:.2}", angle.cos(), first / level.max(1e-3));
    p.words(row(3.0) + Vec2::X * 0.05, 0.048, &sums, paper(), drawn(t, 0.8, 0.2));
    let k = drawn(t, 0.95, 0.15);
    let answer = if sheet.ok { format!("= {first:.1} m") } else { "BLOCKED".into() };
    let e = p.words(row(4.0) + Vec2::X * 0.05, 0.066, &answer, c, k);
    if k >= 1.0 {
        let (a, b) = (row(4.0) + Vec2::new(0.015, -0.055), e + Vec2::new(0.03, 0.055));
        let k = drawn(t, 1.1, 0.15);
        let corners = [a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y), a];
        for (i, q) in corners.windows(2).enumerate() {
            p.stroke(q[0], q[1], c, (k * 4.0 - i as f32).clamp(0.0, 1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::throwable::{ThrowKit, Windup};

    /// The worked-out throw shows from picking a grenade until it leaves the hand; the soft lob and a quick throw
    /// show nothing.
    #[test]
    fn the_sums_show_for_the_worked_out_throw() {
        let mut hand = ThrowHand::new(ThrowKit { smoke: 2, molotov: 1, ..Default::default() });
        assert_eq!(throw_to_draw(&hand), None, "nothing in hand");
        hand.selected = Some(ThrowKind::Molotov);
        assert_eq!(throw_to_draw(&hand), Some(ThrowKind::Molotov));
        hand.selected = None;
        let w = Windup { kind: ThrowKind::Smoke, left: 5, style: ThrowStyle::Aimed, charge: 0 };
        hand.windup = Some(w);
        assert_eq!(throw_to_draw(&hand), Some(ThrowKind::Smoke));
        for style in [ThrowStyle::Underhand, ThrowStyle::Overhand] {
            hand.windup = Some(Windup { style, ..w });
            assert_eq!(throw_to_draw(&hand), None, "{style:?}");
        }
    }

    /// REARVIEW sees its throw past a wall; the others see it as far as the wall, and never a ring at a made-up end.
    #[test]
    fn only_a_bank_shot_frame_sees_past_the_wall() {
        let kick = |normal, point| Kick { at: Vec3::Z * point as f32, normal, came: Vec3::Z, went: Vec3::NEG_Z, point };
        let mut s = Solved::default();
        s.path.points = (0..9).map(|i| Vec3::Z * i as f32).collect();
        s.path.kicks = vec![kick(Vec3::Y, 2), kick(Vec3::NEG_Z, 4), kick(Vec3::Y, 6)];
        s.path.bounces = s.path.kicks.iter().map(|k| k.at).collect();
        s.path.burst = Some(Vec3::Z * 8.0);
        assert_eq!(seen_by(&s, true), s);
        let to_wall = seen_by(&s, false);
        assert_eq!((to_wall.path.points.len(), to_wall.path.kicks.len()), (5, 1));
        assert_eq!((to_wall.path.points[4], to_wall.path.burst), (Vec3::Z * 4.0, None));
        let data = vetf_sim::GameData::embedded();
        let banks: Vec<&str> = data.frames.frames.iter().filter(|f| f.bank_shots).map(|f| f.id.as_str()).collect();
        assert_eq!(banks, ["rearview"]);
    }

    #[test]
    fn pieces_draw_themselves_in() {
        assert_eq!((drawn(0.1, 0.2, 0.3), drawn(0.6, 0.2, 0.3)), (0.0, 1.0));
        let line = [Vec3::ZERO; 10];
        assert_eq!((part(&line, 0.0).count(), part(&line, 0.5).count(), part(&line, 1.0).count()), (0, 5, 10));
    }
}
