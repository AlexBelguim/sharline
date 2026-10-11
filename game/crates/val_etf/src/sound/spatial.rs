//! Hearing where a sound is: panning, distance, front and back, height and walls, rendered here instead of by
//! Bevy's spatial audio.
//!
//! Bevy's spatial audio is rodio's `Spatial` source (rodio 0.22.2, `source/spatial.rs`). It sets each ear to
//! `((d_this - d_other) / ear_gap + 1) / 4 + 0.5`, so the ear *farther* from the sound gets the full level and the
//! nearer one half: left and right come out swapped. It never pans more than 6 dB, and front, back, above and below
//! sound the same. So every spatial sound plays through a [`SpatialClip`] instead: its file decoded once to mono
//! ([`Pcm`]) and rendered to two ears here ([`SpatialVoice`]). The ears get:
//! - a level difference: the far ear up to `ild_db` quieter, at constant power;
//! - a time difference: the far ear hears it up to `itd_ms` later, a strong cue for sharp sounds like gunshots;
//! - the head's shadow: the far ear loses its highs;
//! - front and back: behind you a little quieter and duller; height: below you duller;
//! - air: far sounds lose their highs; walls (occlusion): quieter and much duller.
//!
//! All of it comes from [`ListenerModel`] in `sounds.ron`. The game writes each playing voice's [`Ears`] every
//! frame ([`VoiceCtl`]), and the audio thread glides to them, so turning your head moves a sound smoothly.

use bevy::audio::{AudioSource, ChannelCount, Decodable, Sample, SampleRate, Source};
use bevy::prelude::*;
use serde::Deserialize;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use vetf_sim::movement::collision::CollisionWorld;

/// Highs fully open: no filtering.
pub const OPEN_HZ: f32 = 20_000.0;

/// A level in dB as a linear gain.
pub fn db(x: f32) -> f32 {
    10f32.powf(x / 20.0)
}

/// A linear gain in dB (very quiet is -200).
#[cfg(test)]
pub fn to_db(g: f32) -> f32 {
    20.0 * g.max(1e-10).log10()
}

// ---------------------------------------------------------------------------------------------- the listener

/// The listener: where the view camera is and which way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Listener {
    pub pos: Vec3,
    pub rot: Quat,
}

impl Listener {
    pub fn of(t: &GlobalTransform) -> Self {
        let (_, rot, pos) = t.to_scale_rotation_translation();
        Self { pos, rot }
    }

    /// Where `at` is, seen from the listener: the unit direction in its own frame (+X right, +Y up, -Z ahead, a
    /// Bevy camera's axes) and the distance.
    pub fn locate(&self, at: Vec3) -> (Vec3, f32) {
        let to = at - self.pos;
        let d = to.length();
        let dir = if d > 1e-4 { (self.rot.inverse() * (to / d)).normalize_or(Vec3::NEG_Z) } else { Vec3::NEG_Z };
        (dir, d)
    }
}

/// How a class of sounds fades with distance (`sounds.ron` `falloff`). Full volume up to `min_m`, then
/// `rolloff_db` quieter per doubling of the distance (6 dB is open air's inverse-distance law; less carries
/// further). From three quarters of the way to `max_m` it fades to silence at `max_m`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Falloff {
    pub min_m: f32,
    pub max_m: f32,
    pub rolloff_db: f32,
}

impl Falloff {
    /// The gain at `d` metres.
    pub fn gain(&self, d: f32) -> f32 {
        if d.is_nan() || d >= self.max_m {
            return 0.0;
        }
        let law = if d <= self.min_m { 1.0 } else { db(-self.rolloff_db * (d / self.min_m).log2()) };
        let from = (self.max_m * 0.75).max(self.min_m);
        let t = ((d - from) / (self.max_m - from).max(1e-3)).clamp(0.0, 1.0);
        law * (1.0 - t * t * (3.0 - 2.0 * t))
    }

    pub fn problem(&self) -> Option<String> {
        let ok = 0.0 < self.min_m && self.min_m < self.max_m && (0.0..=24.0).contains(&self.rolloff_db);
        (!ok).then(|| format!("{self:?}: 0 < min_m < max_m and rolloff_db in 0..=24"))
    }
}

/// Air takes the highs off far sounds: open up to `from_m`, `hz` at `at_m`, evenly in octaves per doubling of the
/// distance, never below `min_hz`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Air {
    pub from_m: f32,
    pub at_m: f32,
    pub hz: f32,
    pub min_hz: f32,
}

impl Air {
    pub fn cutoff_hz(&self, d: f32) -> f32 {
        if d <= self.from_m {
            return OPEN_HZ;
        }
        let t = (d / self.from_m).ln() / (self.at_m / self.from_m).ln().max(1e-3);
        (OPEN_HZ * (self.hz / OPEN_HZ).clamp(1e-3, 1.0).powf(t)).clamp(self.min_hz, OPEN_HZ)
    }
}

/// Walls between you and a sound (the level's bullet-blocking collision): `rays` lines from your ear, each one a
/// wall cuts blocks a share of the sound. Fully blocked, it is `db` quieter and low-passed to `hz`. A playing sound
/// looks again every `recheck_s`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Occlusion {
    pub rays: u32,
    pub spread_m: f32,
    pub lift_m: f32,
    pub db: f32,
    pub hz: f32,
    pub recheck_s: f32,
}

impl Occlusion {
    /// How much of a sound at `at` the level blocks from the ear: 0 open to 1 behind a wall. It is the share of
    /// the lines from the ear that a wall cuts. One goes to the sound, raised `lift_m` so a footstep's own floor
    /// does not count. The others go `spread_m` to either side of it and above it, so a corner blocks part of it.
    pub fn of(&self, world: &CollisionWorld, ear: Vec3, at: Vec3) -> f32 {
        let at = at + Vec3::Y * self.lift_m;
        let to = at - ear;
        let n = (self.rays as usize).min(4);
        if n == 0 || to.length() < 1.0 {
            return 0.0;
        }
        let side = to.cross(Vec3::Y).normalize_or(Vec3::X);
        let targets = [at, at + side * self.spread_m, at - side * self.spread_m, at + Vec3::Y * self.spread_m];
        let blocked = targets[..n].iter().filter(|t| wall_between(world, ear, **t)).count();
        blocked as f32 / n as f32
    }
}

/// A wall stands between `a` and `b`. A hit in the last 0.3 m is the surface the sound is on, not in the way.
pub fn wall_between(world: &CollisionWorld, a: Vec3, b: Vec3) -> bool {
    let to = b - a;
    let len = to.length();
    len > 0.3 && world.raycast(a, to / len, len).is_some_and(|(t, _)| t < len - 0.3)
}

/// How the listener hears direction, distance and walls (`sounds.ron` `listener`).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ListenerModel {
    /// Straight to the side, the far ear is this much quieter (dB).
    pub ild_db: f32,
    /// ...and hears it this much later (ms): the path around the head.
    pub itd_ms: f32,
    /// ...and low-passed to this (the head's shadow).
    pub shadow_hz: f32,
    /// Straight behind you: this much quieter (dB, negative) and low-passed to `behind_hz`.
    pub behind_db: f32,
    pub behind_hz: f32,
    /// Straight below you: low-passed to this (above you sounds as ahead).
    pub below_hz: f32,
    pub air: Air,
    pub occlusion: Occlusion,
}

/// What each ear hears of one sound, `[left, right]`: a gain, a delay and a low-pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ears {
    pub gain: [f32; 2],
    pub delay_s: [f32; 2],
    pub cutoff_hz: [f32; 2],
}

#[cfg(test)]
impl Ears {
    /// Straight ahead, near and in the open.
    pub const AHEAD: Ears = Ears { gain: [1.0; 2], delay_s: [0.0; 2], cutoff_hz: [OPEN_HZ; 2] };

    /// Right ear over left in dB (positive: heard on the right).
    pub fn balance_db(&self) -> f32 {
        to_db(self.gain[1]) - to_db(self.gain[0])
    }
}

/// `OPEN_HZ` at `t` = 0 down to `hz` at `t` = 1, evenly in octaves.
fn toward(hz: f32, t: f32) -> f32 {
    OPEN_HZ * (hz / OPEN_HZ).clamp(1e-3, 1.0).powf(t.clamp(0.0, 1.0))
}

impl ListenerModel {
    /// What each ear hears of a sound in direction `dir` (unit, listener frame: [`Listener::locate`]),
    /// `distance` metres away, `occlusion` of the way blocked (0 open .. 1 behind a wall).
    pub fn ears(&self, dir: Vec3, distance: f32, occlusion: f32) -> Ears {
        // Right on top of the listener a direction means little: the cues come in over the first metre.
        let near = distance.clamp(0.0, 1.0);
        let side = dir.x.clamp(-1.0, 1.0) * near;
        let behind = dir.z.max(0.0) * near;
        let below = (-dir.y).max(0.0) * near;
        let lat = side.abs();
        let occ = occlusion.clamp(0.0, 1.0);
        // Level: the far ear quieter, as loud overall as straight ahead (both ears at 1). Behind you and through
        // walls quieter.
        let far = db(-self.ild_db * lat);
        let norm = (2.0 / (1.0 + far * far)).sqrt();
        let level = db(self.behind_db * behind + self.occlusion.db * occ);
        let (near_gain, far_gain) = (norm * level, far * norm * level);
        // Time: the far ear later, by the path around a round head (Woodworth: asin s + s, 1 straight to the side).
        let itd = self.itd_ms.max(0.0) * 1e-3 * (lat.asin() + lat) / (FRAC_PI_2 + 1.0);
        // Highs: both ears lose them behind, below, far away and through walls; the far ear also in the head's
        // shadow.
        let both = toward(self.behind_hz, behind)
            .min(toward(self.below_hz, below))
            .min(self.air.cutoff_hz(distance))
            .min(toward(self.occlusion.hz, occ));
        let shadowed = both.min(toward(self.shadow_hz, lat));
        // The right ear is the near one for a sound on the right.
        if side >= 0.0 {
            Ears { gain: [far_gain, near_gain], delay_s: [itd, 0.0], cutoff_hz: [shadowed, both] }
        } else {
            Ears { gain: [near_gain, far_gain], delay_s: [0.0, itd], cutoff_hz: [both, shadowed] }
        }
    }

    /// [`Self::ears`] for a sound at `at` heard by `l`, with the walls between them (`occlusion`).
    pub fn hear(&self, l: &Listener, at: Vec3, occlusion: f32) -> Ears {
        let (dir, d) = l.locate(at);
        self.ears(dir, d, occlusion)
    }
}

/// The point on a bullet's line `from`..`to` nearest `ear`, how far from the ear it is, and how far along the line
/// (0 at `from`, 1 at `to`).
pub fn nearest_on_line(from: Vec3, to: Vec3, ear: Vec3) -> (Vec3, f32, f32) {
    let line = to - from;
    let len2 = line.length_squared();
    let t = if len2 > 1e-8 { ((ear - from).dot(line) / len2).clamp(0.0, 1.0) } else { 0.0 };
    let p = from + line * t;
    (p, p.distance(ear), t)
}

// ---------------------------------------------------------------------------------------------- the voice

/// A decoded sound: mono samples and their rate.
#[derive(Debug)]
pub struct Pcm {
    pub samples: Arc<[f32]>,
    pub rate: u32,
}

impl Pcm {
    /// Decode a loaded file, mixed down to mono. `None` when it does not decode (a Git LFS pointer, a broken file).
    pub fn decode(src: &AudioSource) -> Option<Pcm> {
        let src = src.clone();
        std::panic::catch_unwind(move || {
            let dec = src.decoder();
            let ch = dec.channels().get() as usize;
            let rate = dec.sample_rate().get();
            let mut out = Vec::new();
            let (mut acc, mut k) = (0.0f32, 0);
            for s in dec {
                acc += s;
                k += 1;
                if k == ch {
                    out.push(acc / ch as f32);
                    (acc, k) = (0.0, 0);
                }
            }
            Pcm { samples: out.into(), rate }
        })
        .ok()
        .filter(|p| !p.samples.is_empty())
    }
}

/// One playing voice's [`Ears`]: written by the game each frame, read by the audio thread.
#[derive(Debug, Default)]
pub struct VoiceCtl([AtomicU32; 6]);

impl VoiceCtl {
    pub fn new(e: &Ears) -> Self {
        let c = Self::default();
        c.set(e);
        c
    }

    pub fn set(&self, e: &Ears) {
        let v = [e.gain[0], e.gain[1], e.delay_s[0], e.delay_s[1], e.cutoff_hz[0], e.cutoff_hz[1]];
        for (a, x) in self.0.iter().zip(v) {
            a.store(x.to_bits(), Ordering::Relaxed);
        }
    }

    pub fn get(&self) -> Ears {
        let v: [f32; 6] = std::array::from_fn(|i| f32::from_bits(self.0[i].load(Ordering::Relaxed)));
        Ears { gain: [v[0], v[1]], delay_s: [v[2], v[3]], cutoff_hz: [v[4], v[5]] }
    }
}

/// A spatial sound to play: its decoded file and its ears. Each play is its own asset (cheap: both are shared),
/// dropped with the voice. A looped one loops by itself (Bevy's looping would replay the first pass's output,
/// panned as it was then), so it always plays with `PlaybackMode::Despawn` and stops when its entity goes.
#[derive(Asset, TypePath, Clone)]
pub struct SpatialClip {
    pub pcm: Arc<Pcm>,
    pub ctl: Arc<VoiceCtl>,
    pub looped: bool,
}

impl Decodable for SpatialClip {
    type Decoder = SpatialVoice;

    fn decoder(&self) -> SpatialVoice {
        SpatialVoice::new(self.pcm.clone(), self.ctl.clone(), self.looped)
    }
}

/// Input history for the ear delays: a power of two, past the longest delay (0.65 ms is 125 samples at 192 kHz).
const HIST: usize = 256;
/// The voice looks at its [`VoiceCtl`] every this many frames.
const POLL: u32 = 64;

/// One ear's state: where it is and where it is gliding to.
#[derive(Debug, Default, Clone, Copy)]
struct EarDsp {
    gain: f32,
    /// Samples (fractional).
    delay: f32,
    /// One-pole low-pass coefficient (1: open).
    coef: f32,
    z1: f32,
    z2: f32,
    to_gain: f32,
    to_delay: f32,
    to_coef: f32,
}

/// A one-pole low-pass's coefficient for a cut-off at a sample rate (1: open, passes everything).
pub fn lowpass_coef(hz: f32, rate: f32) -> f32 {
    if hz.is_nan() || hz >= OPEN_HZ || hz >= 0.45 * rate { 1.0 } else { 1.0 - (-TAU * hz.max(10.0) / rate).exp() }
}

/// A mono file played to two ears (interleaved stereo): each ear's delay (a fractional delay line), then two
/// one-pole low-passes (12 dB per octave), then its gain. Changes glide: 10 ms for gains and filters, 40 ms for
/// delays (a delay that jumps clicks, one that glides bends the pitch a hair).
pub struct SpatialVoice {
    pcm: Arc<Pcm>,
    ctl: Arc<VoiceCtl>,
    looped: bool,
    pos: usize,
    /// Silent frames still to play once the file is done (the delays and filters ring out).
    ring_out: usize,
    hist: Box<[f32; HIST]>,
    w: usize,
    ears: [EarDsp; 2],
    poll: u32,
    right: Option<Sample>,
    k_gain: f32,
    k_delay: f32,
}

impl SpatialVoice {
    pub fn new(pcm: Arc<Pcm>, ctl: Arc<VoiceCtl>, looped: bool) -> Self {
        let rate = pcm.rate.max(1) as f32;
        let mut v = Self {
            pcm,
            ctl,
            looped,
            pos: 0,
            ring_out: HIST + (rate * 0.02) as usize,
            hist: Box::new([0.0; HIST]),
            w: 0,
            ears: [EarDsp::default(); 2],
            poll: POLL,
            right: None,
            k_gain: 1.0 - (-1.0 / (0.010 * rate)).exp(),
            k_delay: 1.0 - (-1.0 / (0.040 * rate)).exp(),
        };
        v.poll_ctl();
        for e in &mut v.ears {
            (e.gain, e.delay, e.coef) = (e.to_gain, e.to_delay, e.to_coef);
        }
        v
    }

    fn poll_ctl(&mut self) {
        let t = self.ctl.get();
        let rate = self.pcm.rate.max(1) as f32;
        for (i, e) in self.ears.iter_mut().enumerate() {
            e.to_gain = t.gain[i].max(0.0);
            e.to_delay = (t.delay_s[i] * rate).clamp(0.0, (HIST - 2) as f32);
            e.to_coef = lowpass_coef(t.cutoff_hz[i], rate);
        }
    }
}

impl Iterator for SpatialVoice {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if let Some(r) = self.right.take() {
            return Some(r);
        }
        let n = self.pcm.samples.len();
        let x = if self.pos < n {
            self.pos += 1;
            self.pcm.samples[self.pos - 1]
        } else if self.looped && n > 0 {
            self.pos = 1;
            self.pcm.samples[0]
        } else if self.ring_out > 0 {
            self.ring_out -= 1;
            0.0
        } else {
            return None;
        };
        if self.poll == 0 {
            self.poll_ctl();
            self.poll = POLL;
        }
        self.poll -= 1;
        let newest = self.w;
        self.hist[newest] = x;
        self.w = (self.w + 1) & (HIST - 1);
        let mut out = [0.0f32; 2];
        for (e, o) in self.ears.iter_mut().zip(&mut out) {
            e.gain += (e.to_gain - e.gain) * self.k_gain;
            e.coef += (e.to_coef - e.coef) * self.k_gain;
            e.delay += (e.to_delay - e.delay) * self.k_delay;
            let whole = e.delay as usize;
            let frac = e.delay - whole as f32;
            let a = self.hist[(newest + HIST - whole) & (HIST - 1)];
            let b = self.hist[(newest + HIST - whole - 1) & (HIST - 1)];
            let y = a + (b - a) * frac;
            e.z1 += e.coef * (y - e.z1);
            e.z2 += e.coef * (e.z1 - e.z2);
            *o = e.z2 * e.gain;
        }
        self.right = Some(out[1]);
        Some(out[0])
    }
}

impl Source for SpatialVoice {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).expect("two ears")
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(self.pcm.rate.max(1)).expect("a positive rate")
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::SoundData;
    use vetf_sim::movement::collision::{Brush, BrushKind};

    fn model() -> ListenerModel {
        SoundData::embedded().listener
    }

    /// A camera at `pos` turned `yaw` (radians, positive turns left) and `pitch`, as `render::update_camera` sets it.
    fn camera(pos: Vec3, yaw: f32, pitch: f32) -> Listener {
        Listener { pos, rot: Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0) }
    }

    /// The pan comes from where the camera faces: a sound on its right is louder and earlier in the right ear, and
    /// the left ear is in the head's shadow; on its left the other way round. Ahead and behind are centred, but
    /// behind is quieter and duller. Turning the camera turns the sound: what was ahead is on your right after a
    /// quarter turn left.
    #[test]
    fn the_pan_follows_the_listener_orientation() {
        let m = model();
        let at = |l: &Listener, p: Vec3| m.hear(l, p, 0.0);
        let still = camera(Vec3::ZERO, 0.0, 0.0);
        // facing -Z: +X is right
        let right = at(&still, Vec3::new(20.0, 0.0, 0.0));
        let left = at(&still, Vec3::new(-20.0, 0.0, 0.0));
        let ahead = at(&still, Vec3::new(0.0, 0.0, -20.0));
        let behind = at(&still, Vec3::new(0.0, 0.0, 20.0));
        assert!(right.balance_db() >= m.ild_db - 0.01, "right: {right:?}");
        assert!(left.balance_db() <= -m.ild_db + 0.01, "left: {left:?}");
        assert!(right.delay_s[0] > 0.0005 && right.delay_s[1] == 0.0, "the right ear hears it first: {right:?}");
        assert!(left.delay_s[1] > 0.0005 && left.delay_s[0] == 0.0, "the left ear hears it first: {left:?}");
        assert!(right.cutoff_hz[0] <= m.shadow_hz + 1.0 && right.cutoff_hz[1] > 2.0 * m.shadow_hz, "{right:?}");
        // constant power: as loud overall from the side as from ahead
        let power = |e: &Ears| e.gain[0].powi(2) + e.gain[1].powi(2);
        assert!((power(&right) - power(&ahead)).abs() < 1e-3, "{right:?} {ahead:?}");
        // ahead and behind: centred, behind quieter and duller
        for e in [ahead, behind] {
            assert!(e.balance_db().abs() < 0.01 && e.delay_s == [0.0, 0.0], "{e:?}");
        }
        assert_eq!(ahead.cutoff_hz, [OPEN_HZ; 2], "ahead in the open, 20 m: nothing taken off");
        assert!((to_db(behind.gain[0]) - to_db(ahead.gain[0]) - m.behind_db).abs() < 0.01);
        assert!(behind.cutoff_hz[0] <= m.behind_hz + 1.0, "{behind:?}");
        // below you is duller than above you; above is as ahead
        let above = at(&still, Vec3::new(0.0, 20.0, 0.0));
        let below = at(&still, Vec3::new(0.0, -20.0, 0.0));
        assert_eq!(above.cutoff_hz, [OPEN_HZ; 2]);
        assert!(below.cutoff_hz[0] <= m.below_hz + 1.0);
        // a quarter turn left: what was ahead is now on the right, what was on the left is now ahead
        let turned = camera(Vec3::ZERO, FRAC_PI_2, 0.0);
        assert!(at(&turned, Vec3::new(0.0, 0.0, -20.0)).balance_db() >= m.ild_db - 0.01);
        assert!(at(&turned, Vec3::new(-20.0, 0.0, 0.0)).balance_db().abs() < 0.01);
        assert!(at(&turned, Vec3::new(20.0, 0.0, 0.0)).cutoff_hz[0] <= m.behind_hz + 1.0, "now behind");
        // a half turn: front and back swap, left and right swap
        let back = camera(Vec3::new(5.0, 1.6, 5.0), std::f32::consts::PI, 0.0);
        assert!(at(&back, Vec3::new(25.0, 1.6, 5.0)).balance_db() <= -m.ild_db + 0.01);
        assert!(at(&back, Vec3::new(5.0, 1.6, 25.0)).cutoff_hz[0] > 19_000.0, "ahead of the turned camera");
        // looking up at the sky: a sound level ahead is now below the view's centre, not to a side
        let up = camera(Vec3::ZERO, 0.0, 1.2);
        assert!(at(&up, Vec3::new(0.0, 0.0, -20.0)).balance_db().abs() < 0.01);
        // half way round to the right: between centre and full
        let half = at(&still, Vec3::new(10.0, 0.0, -10.0)).balance_db();
        assert!(2.0 < half && half < m.ild_db, "{half}");
        // on top of the listener: no direction
        assert_eq!(at(&still, Vec3::new(0.0, 0.0, 0.0)), Ears::AHEAD);
    }

    /// The voice really renders the ears: a click on the right comes out louder and earlier on the right channel,
    /// and a sound behind a wall loses its highs.
    #[test]
    fn the_voice_renders_level_time_and_filter() {
        let rate = 48_000;
        let mut x = vec![0.0f32; 4800];
        x[100] = 1.0;
        let pcm = Arc::new(Pcm { samples: x.into(), rate });
        let render = |e: Ears| {
            let v = SpatialVoice::new(pcm.clone(), Arc::new(VoiceCtl::new(&e)), false);
            let s: Vec<f32> = v.collect();
            let l: Vec<f32> = s.iter().step_by(2).copied().collect();
            let r: Vec<f32> = s.iter().skip(1).step_by(2).copied().collect();
            (l, r)
        };
        let m = model();
        let (l, r) = render(m.ears(Vec3::X, 20.0, 0.0));
        assert_eq!(l.len(), r.len());
        assert!(l.len() >= 4800, "the whole file and the ring-out");
        let energy = |c: &[f32]| c.iter().map(|v| v * v).sum::<f32>();
        assert!(to_db(energy(&r).sqrt()) - to_db(energy(&l).sqrt()) > 6.0, "the right ear is louder");
        let peak = |c: &[f32]| c.iter().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).unwrap().0;
        let lead = peak(&l) as f32 - peak(&r) as f32;
        assert!(lead >= 0.0005 * rate as f32, "the right ear hears it first, by {lead} samples");
        assert_eq!(peak(&r), 100, "the near ear: no delay");
        // ahead: both ears alike
        let (l, r) = render(Ears::AHEAD);
        assert_eq!(l, r);
        assert!((l[100] - 1.0).abs() < 1e-6, "open and at unity: the click itself");
        // occluded: the highs go, so the click's peak is spread out (lower) for the same energy at low frequencies
        let open = render(m.ears(Vec3::NEG_Z, 20.0, 0.0)).0;
        let walled = render(m.ears(Vec3::NEG_Z, 20.0, 1.0)).0;
        let top = |c: &[f32]| c.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        assert!(top(&walled) < 0.2 * top(&open), "{} {}", top(&walled), top(&open));
        // a loop keeps going
        let mut v = SpatialVoice::new(pcm.clone(), Arc::new(VoiceCtl::new(&Ears::AHEAD)), true);
        assert!(v.by_ref().take(48_000).count() == 48_000 && v.next().is_some());
    }

    /// Distance per class: full up to its minimum, falling all the way, silent from its maximum. A gunshot carries
    /// 150 to 300 m, a running step 15 to 25 m, and the rest sits between.
    #[test]
    fn the_distance_curves_per_class() {
        let d = SoundData::embedded();
        for (name, f) in &d.falloff {
            assert!(f.problem().is_none(), "{name}: {f:?}");
            assert_eq!(f.gain(0.0), 1.0, "{name}");
            assert_eq!(f.gain(f.min_m), 1.0, "{name}");
            assert_eq!(f.gain(f.max_m), 0.0, "{name}");
            let g: Vec<f32> = (0..=400).map(|i| f.gain(f.max_m * i as f32 / 400.0)).collect();
            assert!(g.windows(2).all(|w| w[1] <= w[0]), "{name} only falls");
            assert!(g[399] < 0.01, "{name} fades out smoothly");
        }
        let class = |id: &str| d.falloff[&d.sounds[id].class];
        let level = |id: &str, m: f32| to_db(d.sounds[id].volume * class(id).gain(m));
        // gunshots: still clear at 150 m and heard to 300 m, silent past their range
        for gun in ["weapons/mako_shot", "weapons/warden_shot", "weapons/skink_shot"] {
            let g = class(gun);
            assert!(to_db(g.gain(150.0)) > -18.0 && to_db(g.gain(250.0)) > -24.0, "{gun}");
            assert!(g.gain(300.0) > 0.0 && g.max_m <= 400.0, "{gun}");
            assert!(level(gun, 20.0) > level(cue_step(), 2.0), "{gun} at 20 m over a step at your feet");
        }
        // steps: a run is heard at 15 to 20 m, nothing past 26 m
        let step = class(cue_step());
        assert!(to_db(step.gain(15.0)) > -15.0 && to_db(step.gain(20.0)) > -18.0, "{step:?}");
        assert!(step.max_m >= 22.0 && step.max_m <= 30.0, "{step:?}");
        // the grenade blast carries furthest; reloads, the dry click and impacts are close-range
        let blast = class(crate::sound::cue::GRENADE_BLAST);
        assert!(blast.max_m >= class("weapons/mako_shot").max_m && blast.gain(200.0) > 0.0);
        for id in [crate::sound::cue::MAG_IN, crate::sound::cue::DRY_FIRE, "combat/bullet_impact"] {
            assert!(class(id).max_m <= 25.0, "{id}");
        }
        for id in [crate::sound::cue::THROW_BOUNCE, crate::sound::cue::SMOKE_POP] {
            assert!(class(id).max_m >= 30.0 && class(id).max_m <= 100.0, "{id}");
        }
        // air dulls far sounds, more the further
        let air = d.listener.air;
        assert_eq!(air.cutoff_hz(air.from_m), OPEN_HZ);
        assert!(air.cutoff_hz(100.0) < 8000.0 && air.cutoff_hz(300.0) < air.cutoff_hz(100.0));
        assert!(air.cutoff_hz(1e6) >= air.min_hz);
    }

    fn cue_step() -> &'static str {
        "movement/step_concrete"
    }

    /// A wall between you and a sound blocks it (quieter and duller), open air does not, a corner part of it.
    #[test]
    fn occlusion_on_and_off() {
        let m = model();
        let o = m.occlusion;
        let mut w = CollisionWorld::default();
        // the ground, and a 4 m wall at z = -10 from x = -5 to x = 5
        w.push(Brush::cuboid(Vec3::new(-100.0, -1.0, -100.0), Vec3::new(100.0, 0.0, 100.0), BrushKind::Solid));
        w.push(Brush::cuboid(Vec3::new(-5.0, 0.0, -10.5), Vec3::new(5.0, 4.0, -10.0), BrushKind::Solid));
        // a player clip stops players only: no wall for sound
        w.push(Brush::cuboid(Vec3::new(6.0, 0.0, -10.5), Vec3::new(30.0, 4.0, -10.0), BrushKind::PlayerClip));
        let ear = Vec3::new(0.0, 1.6, 0.0);
        assert_eq!(o.of(&w, ear, Vec3::new(0.0, 1.5, -20.0)), 1.0, "behind the wall");
        assert_eq!(o.of(&w, ear, Vec3::new(0.0, 1.5, 8.0)), 0.0, "open air");
        assert_eq!(o.of(&w, ear, Vec3::new(15.0, 1.5, -20.0)), 0.0, "behind a player clip");
        // a step on the open ground: its own floor does not count
        assert_eq!(o.of(&w, ear, Vec3::new(3.0, 0.0, 6.0)), 0.0, "a footstep on the floor");
        // just past the wall's end: some lines pass, some do not
        let corner = o.of(&w, ear, Vec3::new(10.4, 1.5, -20.0));
        assert!(0.0 < corner && corner < 1.0, "{corner}");
        // what it does: quieter by `db` and low-passed to `hz`
        let open = m.ears(Vec3::NEG_Z, 20.0, 0.0);
        let shut = m.ears(Vec3::NEG_Z, 20.0, 1.0);
        assert!((to_db(shut.gain[0]) - to_db(open.gain[0]) - o.db).abs() < 0.01);
        assert!(shut.cutoff_hz[0] <= o.hz + 1.0 && open.cutoff_hz[0] == OPEN_HZ);
        let part = m.ears(Vec3::NEG_Z, 20.0, corner);
        assert!(shut.gain[0] < part.gain[0] && part.gain[0] < open.gain[0]);
    }

    #[test]
    fn the_nearest_point_on_a_bullet_line() {
        let (p, d, t) =
            nearest_on_line(Vec3::new(-50.0, 1.0, -1.0), Vec3::new(50.0, 1.0, -1.0), Vec3::new(0.0, 1.0, 0.0));
        assert!(p.distance(Vec3::new(0.0, 1.0, -1.0)) < 1e-4 && (d - 1.0).abs() < 1e-4 && (t - 0.5).abs() < 1e-4);
        let (_, d, t) = nearest_on_line(Vec3::new(-50.0, 1.0, 0.0), Vec3::new(-10.0, 1.0, 0.0), Vec3::ZERO);
        assert!(t == 1.0 && (d - 10.05).abs() < 0.01, "it stopped short");
    }
}
