//! Sound: what plays when, through Bevy's audio (OGG Vorbis files under `game/assets/audio/`).
//!
//! `game/assets/data/sounds.ron` maps each sound id to its files (one to three variations), category, volume,
//! pitch jitter and range ([`SoundData`]). Files are named `<category>/<name>.ogg` or `<category>/<name>_<n>.ogg`
//! after the id, so real sounds go in by copying the files over and listing them in `files`. This module
//! decides when each id plays:
//!
//! - **Your own player** (never spatial): each simulation tick's events ([`LocalPlayerEvents`]: shots, reloads,
//!   mag checks, fire mode, jumps, landings, slides, mantles, items) and the trigger after the tick
//!   ([`TriggerTick`]: the dry click, once per trigger pull, [`DryFire`]); plus footsteps, the jetpack and
//!   zipline loops and the equip sound from the movement and weapon state.
//! - **Other players** (spatial, where they are): the same sounds read from their replicated state as it
//!   changes (shot counter, weapon action, fire mode, trigger, movement mode, item in use). A gunshot is heard
//!   from the shooter's muzzle ([`muzzle_at`]). Far away its distant tail fades in as the shot itself fades out
//!   ([`FarSound::weights`]). Their bullets crack where one passes your head, and their impacts are heard near
//!   you, always under the shot itself ([`bullet_cues`]).
//! - **Where a sound is** ([`spatial`]): every spatial sound is rendered to two ears here, not by Bevy's spatial
//!   audio (it swaps left and right). Each ear gets its own level, delay and low-pass from the view camera's
//!   facing: left and right, front and back (behind is duller), height, distance (a fall-off per sound class,
//!   `falloff`, and air dulling far sounds) and walls between (occlusion rays through the level's collision).
//! - **Footsteps** follow how fast a player actually moves on the ground ([`Footsteps`]), never the keys:
//!   walking and crouching are silent, running is louder the faster it goes.
//! - **Hits** you land and take ([`FeedbackSound`], from the host's `HitConfirm` and `DamageTaken`).
//! - **Menus**: any `Button` hovered or pressed, hub screens closing, and a sample of the category when a
//!   Settings ▸ AUDIO volume slider comes to rest.
//! - **Ambience**: one loop per map while in a match.
//!
//! The AUDIO tab drives the mix: MASTER is [`GlobalVolume`], each category slider scales its sounds, SHIELD-HIT
//! and HEADSHOT switch those cues, LOW-MAG CUE adds a lighter click under shots once the magazine is about
//! ALMOST EMPTY (from a start that differs per magazine, [`LowMagCue`], so never a count), and PLAY IN
//! BACKGROUND mutes the game while the window is not focused. Sliders map to gain as (value / 100)², so 50 sounds about half as loud.
//!
//! Scripted runs (`--screenshot`, `--demo-ui`, `--exit-after`) play every sound muted, so tests on the user's
//! desktop stay quiet, and log each sound at info level (`sound: <id> ...`); `VETF_SOUND=1` makes them audible
//! (also while the test window is in the background). `--host ... --bot --demo-ui dry-fire` empties the host's
//! magazine now and then, so the log shows shots, dry clicks, reloads and steps (`dry-fire-sprint`: the bot
//! sprints and only taps the trigger).

pub mod spatial;

use crate::AppState;
use crate::config::{Cli, CurrentLevel, Data};
use crate::render::ViewCamera;
use crate::render::dry_fire::DryPull;
use crate::screens::{Screen, Screens};
use crate::settings::{AudioSettings, Settings};
use crate::shared::LocalPlayerEvents;
use crate::ui_kit::{BTN_ALLY, BTN_PRIMARY, Disabled, Looks};
use bevy::asset::LoadState;
use bevy::audio::{
    AddAudioSource, AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, GlobalVolume, PlaybackMode,
    PlaybackSettings, Volume,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on};
use bevy::transform::TransformSystems;
use bevy::window::PrimaryWindow;
use lightyear::prelude::Controlled;
use serde::Deserialize;
use spatial::{Falloff, Listener, ListenerModel, Pcm, SpatialClip, VoiceCtl};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::f32::consts::FRAC_PI_2;
use std::sync::{Arc, OnceLock};
use vetf_net::{
    DamageTaken, HitConfirm, HitKind, PlayerId, PlayerItems, PlayerLoadout, PlayerLook, PlayerMove, PlayerWeapon,
    Vitals,
};
use vetf_sim::Zone;
use vetf_sim::data::{FireMode, ShotSignature};
use vetf_sim::input::Buttons;
use vetf_sim::movement::MoveMode;
use vetf_sim::movement::collision::{CollisionWorld, Look};
use vetf_sim::player::PlayerEvents;
use vetf_sim::weapon::{ADS_AIMED, ReloadKind, WeaponAction, WeaponEvents, WeaponState};

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        let data = SoundData::load();
        for problem in data.problems() {
            warn!("sounds.ron: {problem}");
        }
        app.add_audio_source::<SpatialClip>()
            .insert_resource(SoundBank { data, handles: HashMap::new() })
            .init_resource::<SoundMix>()
            .init_resource::<Ear>()
            .init_resource::<Voices>()
            .init_resource::<Delayed>()
            .init_resource::<PcmCache>()
            .add_message::<FeedbackSound>()
            .add_message::<crate::glass::GlassShattered>()
            .add_message::<DryPull>()
            .add_systems(Startup, (load_sounds, setup_mix))
            .add_systems(
                Update,
                (
                    (apply_mix, decode_sounds),
                    (
                        player_sounds,
                        bullet_sounds,
                        glass_sounds,
                        feedback_sounds,
                        ui_sounds,
                        preview_volume,
                        ambience,
                        play_delayed,
                    ),
                )
                    .chain(),
            )
            // The listener is the camera as it is drawn this frame (moved in `Update`, the builder's free camera
            // too), and every playing voice follows it before the audio thread next looks.
            .add_systems(PostUpdate, (follow_listener, update_voices).chain().after(TransformSystems::Propagate))
            .add_systems(Update, demo_dry_fire.run_if(in_state(AppState::InGame)).run_if(demo_is_dry_fire));
    }
}

// ---------------------------------------------------------------------------------------------- data

/// Which AUDIO tab slider scales a sound. `Ambient` has none (the mockup has no ambience slider): MASTER only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Category {
    Weapons,
    Movement,
    Abilities,
    Hits,
    Interface,
    Music,
    Ambient,
}

fn one() -> f32 {
    1.0
}

/// One sound id in `sounds.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SoundSpec {
    /// Variations, relative to `game/assets/audio/`.
    pub files: Vec<String>,
    pub category: Category,
    #[serde(default = "one")]
    pub volume: f32,
    #[serde(default = "one")]
    pub pitch: f32,
    #[serde(default)]
    pub pitch_jitter: f32,
    /// Heard from where it happens (other players, grenades), fading with distance as this class does
    /// (`SoundData::falloff`). Empty: never spatial (your own sounds, hits, the announcer, menus).
    #[serde(default)]
    pub class: String,
    #[serde(default)]
    pub looped: bool,
    #[serde(default)]
    pub far: Option<FarSound>,
}

impl SoundSpec {
    pub fn spatial(&self) -> bool {
        !self.class.is_empty()
    }
}

/// A distant layer (a gunshot's tail: dull, echoing). From `from_m` the `sound` fades in as this one fades out,
/// at equal power, until only it plays from `full_m`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FarSound {
    pub sound: String,
    pub from_m: f32,
    pub full_m: f32,
}

impl FarSound {
    /// The (near, far) layers' gains at `d` metres.
    pub fn weights(&self, d: f32) -> (f32, f32) {
        let t = ((d - self.from_m) / (self.full_m - self.from_m).max(1e-3)).clamp(0.0, 1.0);
        let a = t * t * (3.0 - 2.0 * t) * FRAC_PI_2;
        (a.cos(), a.sin())
    }
}

/// Other players' bullets near you ([`bullet_cues`]).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BulletSounds {
    /// The supersonic crack where a bullet passes within `crack_radius_m` of your head.
    pub crack: String,
    pub crack_radius_m: f32,
    /// A bullet stopping on the level near you.
    pub impact: String,
    /// A glass pane shattering (DESIGN_DELTAS 106). None yet: the impact plays in its place, pitched up.
    #[serde(default)]
    pub glass: Option<String>,
    /// A crack or an impact plays at least this much under the shot it came from (dB), unless it is within
    /// `next_to_you_m` of you.
    pub below_shot_db: f32,
    pub next_to_you_m: f32,
}

/// The sounds of one gun.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WeaponSounds {
    pub shot: String,
    /// Worked `bolt_delay_s` after each shot (bolt guns).
    #[serde(default)]
    pub bolt: Option<String>,
    #[serde(default)]
    pub bolt_delay_s: f32,
    /// The bolt is also worked after a reload from empty (the round has to be chambered).
    #[serde(default)]
    pub bolt_after_empty_reload: bool,
    /// A pump-action's pump (round 5, the Bison), worked as the gun's `pump.delay_s` (weapons.ron) after each shot:
    /// the same moment the simulation works it, so the sound and the pump in the hands agree.
    #[serde(default)]
    pub pump: Option<String>,
    /// A shell going into a tube (round 5): one per shell of a shell-by-shell reload.
    #[serde(default)]
    pub shell: Option<String>,
    /// The charging handle, worked after a reload from empty (round 5: the Hornet, the Heron).
    #[serde(default)]
    pub charge: Option<String>,
    /// Its shot through a suppressor (round 5): a sound of its own in the `suppressed` class, which carries half as
    /// far as a gunshot and has no distant tail.
    #[serde(default)]
    pub suppressed: Option<String>,
    /// A beam overheating (new guns: the Lanternfish's `heat`): the vents open, no fire until it is over.
    #[serde(default)]
    pub overheat: Option<String>,
    /// The vent is over: the beam is ready again.
    #[serde(default)]
    pub vented: Option<String>,
    /// The shot's volume from the gun's parts (a T3 compensator's louder shot): never in the data, set by
    /// [`WeaponSounds::worn`].
    #[serde(skip, default = "unit")]
    pub loudness: f32,
}

fn unit() -> f32 {
    1.0
}

impl WeaponSounds {
    /// The gun's sounds as its parts make them (round 5, [`ShotSignature`]): behind a suppressor the suppressed shot
    /// (the loud one if the gun has none, at the parts' loudness), otherwise the shot at the parts' loudness.
    pub fn worn(&self, sig: ShotSignature) -> WeaponSounds {
        match (&self.suppressed, sig.suppressed) {
            (Some(quiet), true) => WeaponSounds { shot: quiet.clone(), loudness: 1.0, ..self.clone() },
            _ => WeaponSounds { loudness: sig.loudness, ..self.clone() },
        }
    }
}

/// Footstep sounds per surface, and how fast and loud steps come at a ground speed.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Footsteps {
    pub concrete: String,
    pub grass: String,
    pub gravel: String,
    pub wood: String,
    /// The fjord range's packed snow and ice (DIRECTION_LOG 36).
    pub snow: String,
    pub ice: String,
    /// Slower than this on the ground makes no steps: walking and crouching are silent.
    pub silent_below_mps: f32,
    pub cadence_base_hz: f32,
    pub cadence_per_mps: f32,
    pub cadence_max_hz: f32,
    /// Starting to run: the first step comes after (1 - this) of a step.
    pub first_step_phase: f32,
    /// Step volume: `quiet_volume` just above the silent speed, rising to `loud_volume` at `loud_mps`.
    pub quiet_volume: f32,
    pub loud_volume: f32,
    pub loud_mps: f32,
    /// Your own steps are this much quieter than another player's right next to you.
    pub own_volume: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Moves {
    pub jump_min_up_mps: f32,
    pub land_min_air_s: f32,
    pub mantle_volume: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UiSounds {
    pub hover_gap_s: f32,
    pub back_words: Vec<String>,
    pub confirm_words: Vec<String>,
    /// Settings ▸ AUDIO: once a volume slider has rested this long after a change, its sample plays.
    pub preview_rest_s: f32,
    /// The sample per volume slider, in the tab's order: master, weapons, movement, abilities, hits, interface,
    /// music.
    pub previews: [Option<String>; 7],
}

/// `game/assets/data/sounds.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SoundData {
    pub sounds: BTreeMap<String, SoundSpec>,
    pub weapons: BTreeMap<String, WeaponSounds>,
    pub default_weapon: WeaponSounds,
    /// Another player's shots heard in one frame play at most this many times (spaced by the fire interval).
    pub max_heard_shots_per_frame: u32,
    pub footsteps: Footsteps,
    pub moves: Moves,
    pub ambience: BTreeMap<String, String>,
    pub shield_hit_pitch: [f32; 4],
    /// The shield tink of your own arc under the damage sound, this much quieter than the shooter hears it.
    pub own_shield_hit_volume: f32,
    pub ui: UiSounds,
    /// How each spatial sound class fades with distance (a sound names its class in `class`).
    pub falloff: BTreeMap<String, Falloff>,
    /// How you hear direction, distance and walls.
    pub listener: ListenerModel,
    pub bullets: BulletSounds,
    /// Another player's gunshot is heard from their muzzle: this far from their eye in their view (right, up,
    /// back; ahead is negative).
    pub muzzle_offset_m: [f32; 3],
    pub low_mag_cue: LowMagCue,
}

/// AUDIO ▸ LOW-MAG CUE: where in a magazine the lighter click under each shot starts. Each magazine gets its own
/// start, somewhere between these fractions of its capacity, drawn when it is first fired from full; so the
/// first click says "about this low", like a mag check, and never how many rounds are left.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct LowMagCue {
    pub from_frac: f32,
    pub to_frac: f32,
}

impl LowMagCue {
    /// A magazine's start (a fraction of its capacity) for a random number `r` in 0..1.
    pub fn start(&self, r: f32) -> f32 {
        self.from_frac + (self.to_frac - self.from_frac) * r.clamp(0.0, 1.0)
    }
}

const EMBEDDED: &str = include_str!("../../../assets/data/sounds.ron");

impl SoundData {
    /// The copy compiled into the binary.
    pub fn embedded() -> &'static SoundData {
        static DATA: OnceLock<SoundData> = OnceLock::new();
        DATA.get_or_init(|| ron::from_str(EMBEDDED).expect("game/assets/data/sounds.ron is valid"))
    }

    /// From the data folder (so it can be tuned without a rebuild), else the built-in copy.
    pub fn load() -> SoundData {
        let path = crate::config::assets_root().join("data").join("sounds.ron");
        match std::fs::read_to_string(&path).map(|text| ron::from_str(&text)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded().clone()
            }
            Err(_) => Self::embedded().clone(),
        }
    }

    /// The sounds of a weapon id.
    pub fn weapon(&self, id: &str) -> &WeaponSounds {
        self.weapons.get(id).unwrap_or(&self.default_weapon)
    }

    /// Every sound id the data or the code refers to.
    pub fn references(&self) -> Vec<&str> {
        let f = &self.footsteps;
        let mut ids: Vec<&str> = cue::ALL.to_vec();
        ids.extend([f.concrete.as_str(), &f.grass, &f.gravel, &f.wood]);
        for w in self.weapons.values().chain([&self.default_weapon]) {
            ids.push(&w.shot);
            ids.extend(w.bolt.as_deref());
            ids.extend(w.pump.as_deref());
            ids.extend(w.shell.as_deref());
            ids.extend(w.charge.as_deref());
            ids.extend(w.suppressed.as_deref());
        }
        ids.extend(self.ambience.values().map(String::as_str));
        ids.extend(self.sounds.values().filter_map(|s| s.far.as_ref().map(|f| f.sound.as_str())));
        ids.extend(self.ui.previews.iter().flatten().map(String::as_str));
        ids.extend([self.bullets.crack.as_str(), &self.bullets.impact]);
        ids
    }

    /// How a sound fades with distance; `None` when it is not spatial (or its class is missing).
    pub fn falloff_of(&self, s: &SoundSpec) -> Option<Falloff> {
        self.falloff.get(&s.class).copied()
    }

    /// A spatial sound's level at `d` metres before the mix: its volume and its class's fall-off (0 for an unknown
    /// or non-spatial sound, or past its range).
    pub fn level_at(&self, id: &str, d: f32) -> f32 {
        self.sounds.get(id).and_then(|s| Some(s.volume * self.falloff_of(s)?.gain(d))).unwrap_or(0.0)
    }

    /// What is wrong with the data: ids referred to but not defined, sounds without files, bad ranges.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for id in self.references() {
            if !self.sounds.contains_key(id) {
                out.push(format!("no sound \"{id}\""));
            }
        }
        for (name, f) in &self.falloff {
            if let Some(p) = f.problem() {
                out.push(format!("falloff \"{name}\": {p}"));
            }
        }
        for (id, s) in &self.sounds {
            if s.files.is_empty() {
                out.push(format!("\"{id}\" has no files"));
            }
            if s.spatial() && !self.falloff.contains_key(&s.class) {
                out.push(format!("\"{id}\": no falloff class \"{}\"", s.class));
            }
            if let Some(far) = &s.far {
                if self.sounds.get(&far.sound).is_some_and(|f| f.far.is_some()) {
                    out.push(format!("\"{id}\": its far sound \"{}\" has a far sound itself", far.sound));
                }
                if !s.spatial() || self.sounds.get(&far.sound).is_some_and(|f| !f.spatial()) {
                    out.push(format!("\"{id}\" and its far sound \"{}\" are both spatial", far.sound));
                }
                if far.full_m <= far.from_m {
                    out.push(format!("\"{id}\": far.full_m must be past far.from_m"));
                }
            }
        }
        for id in [&self.bullets.crack, &self.bullets.impact] {
            if self.sounds.get(id).is_some_and(|s| !s.spatial()) {
                out.push(format!("\"{id}\" is heard where the bullet is: give it a class"));
            }
        }
        if let (Some(low), Some(dry)) = (self.sounds.get(cue::LOW_MAG), self.sounds.get(cue::DRY_FIRE))
            && low.files != dry.files
        {
            out.push(format!("\"{}\" must list the same files as \"{}\"", cue::LOW_MAG, cue::DRY_FIRE));
        }
        let c = self.low_mag_cue;
        if !(0.0 < c.from_frac && c.from_frac <= c.to_frac && c.to_frac < 1.0) {
            out.push("low_mag_cue: 0 < from_frac <= to_frac < 1".to_string());
        }
        out
    }

    /// The sound id of footsteps on a surface.
    pub fn step(&self, s: Surface) -> &str {
        let f = &self.footsteps;
        match s {
            Surface::Concrete => &f.concrete,
            Surface::Grass => &f.grass,
            Surface::Gravel => &f.gravel,
            Surface::Wood => &f.wood,
            Surface::Snow => &f.snow,
            Surface::Ice => &f.ice,
        }
    }
}

/// The sound ids the code plays by name (the data maps each to files).
pub mod cue {
    pub const DRY_FIRE: &str = "weapons/dry_fire";
    pub const LOW_MAG: &str = "weapons/low_mag_click";
    pub const MAG_OUT: &str = "weapons/mag_out";
    pub const MAG_IN: &str = "weapons/mag_in";
    pub const FIRE_MODE: &str = "weapons/fire_mode";
    pub const MAG_CHECK: &str = "weapons/mag_check";
    pub const EQUIP: &str = "weapons/equip";
    pub const JUMP: &str = "movement/jump";
    pub const LAND: &str = "movement/land";
    pub const SLIDE: &str = "movement/slide";
    pub const JETPACK: &str = "movement/jetpack";
    pub const ZIPLINE: &str = "movement/zipline";
    pub const HIT_FLESH: &str = "combat/hit_flesh";
    pub const HIT_HEAD: &str = "combat/hit_head";
    pub const SHIELD_HIT: &str = "combat/shield_hit";
    pub const SHIELD_BREAK: &str = "combat/shield_break";
    pub const KILL: &str = "combat/kill";
    pub const DAMAGE_TAKEN: &str = "combat/damage_taken";
    /// You helped with someone else's kill.
    pub const ASSIST: &str = "combat/assist";
    /// The announcer's assist line: a placeholder stinger until a voice line drops in (data only).
    pub const ANNOUNCER_ASSIST: &str = "announcer/assist";
    pub const HEAL: &str = "items/heal";
    pub const UI_CLICK: &str = "ui/click";
    pub const UI_HOVER: &str = "ui/hover";
    pub const UI_CONFIRM: &str = "ui/confirm";
    pub const UI_BACK: &str = "ui/back";
    /// Smoke grenades and molotovs (`throwables.rs`).
    pub const THROW: &str = "throw/throw";
    pub const THROW_BOUNCE: &str = "throw/bounce";
    pub const SMOKE_POP: &str = "throw/smoke_pop";
    pub const MOLOTOV_BURST: &str = "throw/molotov_burst";
    pub const FIRE_LOOP: &str = "throw/fire_loop";
    pub const DOUSE: &str = "throw/douse";
    /// 40 mm grenades: the UGL's shot (a launcher gun's is its weapon row) and the blast.
    pub const UGL_LAUNCH: &str = "weapons/ugl_launch";
    pub const GRENADE_BLAST: &str = "throw/grenade_blast";
    /// The throwing knife (weapon slots round): the throw (and, quieter, the slash) and a hit on a player.
    pub const KNIFE_THROW: &str = "weapons/knife_throw";
    pub const KNIFE_HIT: &str = "weapons/knife_hit";
    /// The EMP grenade (throwables round): its pulse, heard where it goes off, and the sting a stunned robot hears.
    pub const EMP_BURST: &str = "throw/emp_burst";
    pub const EMP_JAMMED: &str = "combat/emp_jammed";
    /// The corrosive gas canister's release.
    pub const GAS_RELEASE: &str = "throw/gas_release";
    /// SCRAP CLAW's claw (`frames/swipe.rs`): the hydraulic hiss of a swipe's wind-up (heard where the robot stands)
    /// and the whoosh when it lands.
    pub const CLAW_HISS: &str = "combat/claw_hiss";
    pub const CLAW_SWIPE: &str = "combat/claw_swipe";
    /// SCRAP CLAW's energy (DIRECTION_LOG 34, `frames/claw_fx.rs`): the speed burst's hydraulic hiss and steam, the
    /// guard's clank as it rises, and a bullet ringing off the raised claw.
    pub const CLAW_BURST: &str = "combat/claw_burst";
    pub const CLAW_GUARD: &str = "combat/claw_guard";
    pub const CLAW_BLOCK: &str = "combat/claw_block";

    pub const ALL: [&str; 43] = [
        DRY_FIRE,
        LOW_MAG,
        MAG_OUT,
        MAG_IN,
        FIRE_MODE,
        MAG_CHECK,
        EQUIP,
        JUMP,
        LAND,
        SLIDE,
        JETPACK,
        ZIPLINE,
        HIT_FLESH,
        HIT_HEAD,
        SHIELD_HIT,
        SHIELD_BREAK,
        KILL,
        DAMAGE_TAKEN,
        ASSIST,
        ANNOUNCER_ASSIST,
        HEAL,
        UI_CLICK,
        UI_HOVER,
        UI_CONFIRM,
        UI_BACK,
        THROW,
        THROW_BOUNCE,
        SMOKE_POP,
        MOLOTOV_BURST,
        FIRE_LOOP,
        DOUSE,
        UGL_LAUNCH,
        GRENADE_BLAST,
        KNIFE_THROW,
        KNIFE_HIT,
        EMP_BURST,
        EMP_JAMMED,
        GAS_RELEASE,
        CLAW_HISS,
        CLAW_SWIPE,
        CLAW_BURST,
        CLAW_GUARD,
        CLAW_BLOCK,
    ];
}

// ---------------------------------------------------------------------------------------------- maths

/// What footsteps sound like underfoot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Concrete,
    Grass,
    Gravel,
    Wood,
    Snow,
    Ice,
}

/// The surface of a floor look: Ground is grass, Gravel gravel, Floor (indoor boards) wood, Snow snow, Ice ice, the
/// rest concrete.
pub fn surface_of(look: Look) -> Surface {
    match look {
        Look::Ground => Surface::Grass,
        Look::Gravel => Surface::Gravel,
        Look::Floor => Surface::Wood,
        Look::Snow => Surface::Snow,
        Look::Ice => Surface::Ice,
        _ => Surface::Concrete,
    }
}

/// The look of the walkable brush under a player's feet (the highest one containing a point just below
/// them), if any. Invisible clips are skipped, so a player on one hears the floor's default.
pub fn look_under(world: &CollisionWorld, feet: Vec3) -> Option<Look> {
    const EPS: f32 = 0.02;
    let p = feet - Vec3::Y * 0.05;
    world
        .brushes
        .iter()
        .filter(|b| b.blocks_players() && b.look != Look::Invisible)
        .filter(|b| p.cmpge(b.min - EPS).all() && p.cmple(b.max + EPS).all())
        .filter(|b| b.planes.iter().all(|pl| pl.normal.dot(p) <= pl.dist + EPS))
        .max_by(|a, b| a.max.y.total_cmp(&b.max.y))
        .map(|b| b.look)
}

impl Footsteps {
    /// Steps per second at a horizontal ground speed: none below the silent speed (standing, walking,
    /// crouching), then faster with speed up to a cap.
    pub fn cadence_hz(&self, speed: f32) -> f32 {
        if speed < self.silent_below_mps {
            return 0.0;
        }
        (self.cadence_base_hz + self.cadence_per_mps * speed).min(self.cadence_max_hz)
    }

    /// A step's volume factor at a ground speed (above the silent speed): louder the faster you run.
    pub fn volume(&self, speed: f32) -> f32 {
        let span = (self.loud_mps - self.silent_below_mps).max(1e-3);
        let t = ((speed - self.silent_below_mps) / span).clamp(0.0, 1.0);
        self.quiet_volume + (self.loud_volume - self.quiet_volume) * t
    }
}

/// Advance a footstep clock (one step per whole phase) by `dt` at `hz` steps per second. True when a foot
/// lands. While no steps come the clock rests at `first`, so the first step comes `1 - first` steps in.
pub fn step_clock(phase: &mut f32, hz: f32, dt: f32, first: f32) -> bool {
    if hz <= 0.0 {
        *phase = first;
        return false;
    }
    *phase += hz * dt;
    if *phase >= 1.0 {
        *phase = phase.fract();
        return true;
    }
    false
}

/// The trigger and the gun after one simulation tick (or one look at another player's replicated state).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TriggerTick {
    /// FIRE is held.
    pub held: bool,
    /// The gun fires while FIRE is held (an automatic), rather than once per press (semi, bolt).
    pub auto: bool,
    /// The magazine in the gun is empty.
    pub empty: bool,
    /// The gun takes a trigger pull now: ready (not equipping, reloading or checking the magazine) and cooled
    /// down. A gun still coming up from a sprint takes it too once only the raise is in the way (what is left of
    /// a bolt cycle is no longer than the raise; an earlier pull is dropped, as standing still): an empty one
    /// clicks on the pull.
    pub takes_pull: bool,
    /// The gun is up, ready and cooled down, so it would fire now, but the magazine in it is empty.
    pub empty_ready: bool,
}

impl TriggerTick {
    pub fn of(w: &WeaponState) -> Self {
        let empty = w.mag() == 0;
        // Standing, `sprint_lock` is 0, so this is "cooled down".
        let takes_pull = w.is_ready() && w.cooldown <= w.sprint_lock;
        TriggerTick {
            held: w.prev_buttons.held(Buttons::FIRE),
            auto: w.fire_mode == FireMode::Auto,
            empty,
            takes_pull,
            empty_ready: empty && takes_pull && w.sprint_lock == 0,
        }
    }
}

/// The dry click: once per trigger pull with nothing to fire, never once per tick while FIRE is held. A pull
/// clicks when it is made on an empty magazine, or when an automatic held on into an empty one (it ran dry
/// mid-burst) would fire again. A shot starts the count again, so an automatic held through a reload that
/// runs dry a second time clicks a second time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DryFire {
    /// This pull has clicked (cleared when FIRE is let go or a shot goes off).
    clicked: bool,
    /// FIRE was held at the last look: another player's pull is FIRE going down between two looks.
    was_held: bool,
}

impl DryFire {
    /// Start from a player's trigger as it is (first sight, respawn): a trigger already held is no new pull.
    pub fn seen(t: TriggerTick) -> Self {
        Self { clicked: t.held, was_held: t.held }
    }

    /// One look at the trigger: true when it clicks. `shot`: a shot went off since the last look; `dry_pull`:
    /// a pull was made on an empty magazine (whatever FIRE does now: a tap can be over by then).
    fn look(&mut self, shot: bool, dry_pull: bool, t: TriggerTick) -> bool {
        if shot {
            self.clicked = false;
        }
        let click = !self.clicked && (dry_pull || (t.held && t.auto && t.empty_ready));
        self.clicked = t.held && (self.clicked || click);
        self.was_held = t.held;
        click
    }

    /// Your own gun after one tick: the simulation's `dry_fire` (a pull on an empty magazine), or an automatic
    /// held on into an empty one once it would fire again.
    pub fn local(&mut self, ev: &WeaponEvents, t: TriggerTick) -> bool {
        self.look(ev.shot.is_some(), ev.dry_fire, t)
    }

    /// Another player's gun, read from their replicated state once a frame, by the shooter's own rules: FIRE
    /// going down on an empty gun that takes the pull, unless their hands are busy (`busy`: an item in hand, a
    /// mantle), or an automatic held on into an empty one. `shot`: their shot counter moved since the last look
    /// (the pull that fired it is no dry pull). Only what the state shows can be heard: a tap shorter than the
    /// gap between two updates of their state is missed.
    pub fn remote(&mut self, t: TriggerTick, shot: bool, busy: bool) -> bool {
        let pull = t.held && !self.was_held;
        self.look(shot, pull && !shot && !busy && t.empty && t.takes_pull, t)
    }
}

/// Where another player's gunshot is heard from: their muzzle, `offset` (right, up, back) from their eye in their
/// view.
pub fn muzzle_at(eye: Vec3, yaw: f32, pitch: f32, offset: [f32; 3]) -> Vec3 {
    eye + vetf_sim::input::view_rotation(yaw, pitch) * Vec3::from(offset)
}

/// Another player's bullet as this machine saw it: from the muzzle to where it stopped, on the level (`impact`)
/// or on a body. A joined client gets them from the host's shot effects (`client::receive_feedback`); the host
/// from its own shot loop (`server`). Your own bullets are never in here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeardBullet {
    pub shooter: u64,
    pub from: Vec3,
    pub to: Vec3,
    pub impact: bool,
}

/// A bullet sound to play: the id, where, and its play volume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BulletCue<'a> {
    pub id: &'a str,
    pub at: Vec3,
    pub volume: f32,
}

/// What another player's bullet sounds like at `ear`, whose gunshot is `shot` (a sound id). A supersonic crack
/// plays where it passed within `crack_radius_m` of your head; not for one that stopped short of you or ended
/// in a body by your head (it hit you: the damage sound says so). Its impact plays where it stopped on the level
/// near you. Neither is ever louder than `below_shot_db` under the gunshot itself as you hear it, unless it is
/// within `next_to_you_m`, so the shot, not the bullet, tells where the shooter is.
pub fn bullet_cues<'a>(data: &'a SoundData, ear: Vec3, b: &HeardBullet, shot: &str) -> Vec<BulletCue<'a>> {
    let s = &data.bullets;
    let shot_level = data.level_at(shot, ear.distance(b.from));
    let capped = |id: &str, d: f32| {
        let own = data.level_at(id, d);
        if d <= s.next_to_you_m || own <= 0.0 {
            1.0
        } else {
            (shot_level * spatial::db(-s.below_shot_db) / own).min(1.0)
        }
    };
    let mut out = Vec::new();
    let (near, dist, t) = spatial::nearest_on_line(b.from, b.to, ear);
    let hit_you = !b.impact && b.to.distance(ear) <= s.crack_radius_m;
    if dist <= s.crack_radius_m && t < 0.999 && !hit_you {
        out.push(BulletCue { id: &s.crack, at: near, volume: capped(&s.crack, dist) });
    }
    let d = ear.distance(b.to);
    if b.impact && data.level_at(&s.impact, d) > 0.0 {
        out.push(BulletCue { id: &s.impact, at: b.to, volume: capped(&s.impact, d) });
    }
    out
}

/// How many of `new_shots` shots heard in one frame play (the rest would only stack up on the same instant).
pub fn heard_shots(new_shots: u32, cap: u32) -> u32 {
    // A counter that went backwards (a respawn) or jumped far (a missed update) plays nothing.
    if new_shots >= 64 { 0 } else { new_shots.min(cap) }
}

/// The shield tink's pitch for the tier (1..=4) of the arc that was hit.
pub fn shield_pitch(table: &[f32; 4], tier: u8) -> f32 {
    table[(tier.clamp(1, 4) - 1) as usize]
}

/// A 0..100 slider as a gain: (v / 100)², roughly even steps in loudness.
pub fn slider_gain(v: f32) -> f32 {
    let x = (v / 100.0).clamp(0.0, 1.0);
    x * x
}

/// The volume sliders in the AUDIO tab's order: master, weapons, movement, abilities, hits, interface, music.
pub fn sliders(a: &AudioSettings) -> [f32; 7] {
    [a.master, a.weapons, a.movement, a.abilities, a.hits, a.interface, a.music]
}

/// The category slider's gain.
pub fn category_gain(c: Category, a: &AudioSettings) -> f32 {
    match c {
        Category::Weapons => slider_gain(a.weapons),
        Category::Movement => slider_gain(a.movement),
        Category::Abilities => slider_gain(a.abilities),
        Category::Hits => slider_gain(a.hits),
        Category::Interface => slider_gain(a.interface),
        Category::Music => slider_gain(a.music),
        Category::Ambient => 1.0,
    }
}

/// MASTER as a gain, or nothing while the window is in the background and PLAY IN BACKGROUND is off.
pub fn master_gain(a: &AudioSettings, focused: bool) -> f32 {
    if focused || a.play_in_background { slider_gain(a.master) } else { 0.0 }
}

/// A variation index (`r` is a random number): never the last one again when there is a choice.
pub fn pick_variation(n: usize, last: Option<usize>, r: u64) -> usize {
    match (n, last) {
        (0 | 1, _) => 0,
        (n, Some(l)) if l < n => (l + 1 + (r % (n as u64 - 1)) as usize) % n,
        (n, _) => (r % n as u64) as usize,
    }
}

/// The interface sound of a button press, from its label and whether it is a primary button.
pub fn press_cue(label: &str, primary: bool, ui: &UiSounds) -> &'static str {
    let first = label.split_whitespace().next().unwrap_or("").to_ascii_uppercase();
    if ui.back_words.contains(&first) {
        cue::UI_BACK
    } else if primary || ui.confirm_words.contains(&first) {
        cue::UI_CONFIRM
    } else {
        cue::UI_CLICK
    }
}

/// What the shooter hears for a confirmed hit: a kill confirm, a headshot or flesh hit, the shield tink and
/// break. SHIELD-HIT SOUND off drops the tink, HEADSHOT SOUND off plays a head hit as a flesh hit.
pub fn hit_cues(h: &HitConfirm, shield_tink: bool, headshot: bool) -> Vec<&'static str> {
    let head = h.zone == Zone::Head && headshot;
    let mut out = Vec::new();
    match h.kind {
        HitKind::Kill => {
            out.push(cue::KILL);
            if head {
                out.push(cue::HIT_HEAD);
            }
        }
        HitKind::Shield => {
            if shield_tink {
                out.push(cue::SHIELD_HIT);
            }
        }
        HitKind::Health => out.push(if head { cue::HIT_HEAD } else { cue::HIT_FLESH }),
    }
    if h.shield_broke {
        out.push(cue::SHIELD_BREAK);
    }
    out
}

/// What a helper hears for an assist: the short blip and the announcer's line.
pub fn assist_cues() -> [&'static str; 2] {
    [cue::ASSIST, cue::ANNOUNCER_ASSIST]
}

/// LOW-MAG CUE after a shot: on once fewer than `start` (a fraction, [`LowMagCue::start`]) of the magazine's
/// rounds are left, or the shot just emptied it. The start differs per magazine, so where the cue begins is
/// approximate, like a mag check's ALMOST EMPTY, and never an exact count to count down from.
pub fn low_mag(rounds: u16, capacity: u16, start: f32) -> bool {
    rounds == 0 || (rounds as f32) < start * capacity as f32
}

/// A jump: off the ground (or a slide) and going up.
pub fn jumped(prev: MoveMode, now: MoveMode, up_speed: f32, moves: &Moves) -> bool {
    matches!(prev, MoveMode::Ground | MoveMode::Slide) && now == MoveMode::Air && up_speed >= moves.jump_min_up_mps
}

/// A landing: back on the ground (or straight into a slide) after long enough in the air.
pub fn landed(prev: MoveMode, now: MoveMode, air_s: f32, moves: &Moves) -> bool {
    matches!(prev, MoveMode::Air | MoveMode::Jetpack)
        && matches!(now, MoveMode::Ground | MoveMode::Slide)
        && air_s >= moves.land_min_air_s
}

/// The weapon action without its timers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ActionKind {
    #[default]
    Ready,
    Equipping,
    Reloading(ReloadKind),
    MagChecking,
    /// Putting the gun away for another (weapon slots round).
    Holstering,
}

impl ActionKind {
    fn of(a: &WeaponAction) -> Self {
        match a {
            WeaponAction::Ready => Self::Ready,
            WeaponAction::Equipping { .. } => Self::Equipping,
            WeaponAction::Reloading { kind, .. } => Self::Reloading(*kind),
            WeaponAction::MagChecking { .. } => Self::MagChecking,
            WeaponAction::Holstering { .. } => Self::Holstering,
        }
    }
}

/// The sound of another player's weapon action changing: the magazine out when a reload starts, in when it
/// ends (and the bolt after an empty one, for guns that need it), the mag check.
fn action_cues(was: ActionKind, now: ActionKind, ws: &WeaponSounds) -> Vec<&str> {
    match (was, now) {
        (a, b) if a == b => vec![],
        // A tube has no magazine to pull: each shell going in is its own sound (`WeaponSounds::shell`).
        (_, ActionKind::Reloading(ReloadKind::Shell)) => vec![],
        (_, ActionKind::Reloading(_)) => vec![cue::MAG_OUT],
        (_, ActionKind::MagChecking) => vec![cue::MAG_CHECK],
        // A swap: the next gun comes out.
        (ActionKind::Holstering, ActionKind::Equipping) => vec![cue::EQUIP],
        (ActionKind::Reloading(kind), ActionKind::Ready) => reload_done_cues(kind, ws),
        _ => vec![],
    }
}

/// A reload finishing: the magazine seated, then the bolt worked (or the charging handle) when the gun ran empty
/// and needs it. A tube's shells were heard one by one: nothing more.
fn reload_done_cues(kind: ReloadKind, ws: &WeaponSounds) -> Vec<&str> {
    if kind == ReloadKind::Shell {
        return vec![];
    }
    let mut out = vec![cue::MAG_IN];
    if kind == ReloadKind::Empty {
        if ws.bolt_after_empty_reload
            && let Some(bolt) = &ws.bolt
        {
            out.push(bolt);
        }
        out.extend(ws.charge.as_deref());
    }
    out
}

// ---------------------------------------------------------------------------------------------- playing

/// The data and the loaded files per sound id.
#[derive(Resource)]
pub struct SoundBank {
    pub data: SoundData,
    handles: HashMap<String, Vec<Handle<AudioSource>>>,
}

/// The mix this frame, from the AUDIO settings and the window focus.
#[derive(Resource, Debug, Clone)]
pub struct SoundMix {
    pub master: f32,
    category: HashMap<Category, f32>,
    /// Scripted runs: every sound is muted (see the module docs).
    pub muted: bool,
    /// Scripted runs with `VETF_SOUND=1`: heard although the test window has no focus.
    pub ignore_focus: bool,
    /// A film plays (`film`): everything but the film's own sound is silent.
    pub hushed: bool,
    /// Log each sound at info level (scripted runs), else at debug.
    pub log: bool,
    pub shield_tink: bool,
    pub headshot: bool,
    pub low_mag_cue: bool,
}

impl Default for SoundMix {
    fn default() -> Self {
        Self {
            master: 1.0,
            category: HashMap::new(),
            muted: false,
            ignore_focus: false,
            hushed: false,
            log: false,
            shield_tink: true,
            headshot: true,
            low_mag_cue: false,
        }
    }
}

impl SoundMix {
    pub fn category(&self, c: Category) -> f32 {
        self.category.get(&c).copied().unwrap_or(1.0)
    }
}

/// Where the listener (the view camera) is and which way it faces, once there is one.
#[derive(Resource, Default)]
pub struct Ear {
    pub listener: Option<Listener>,
}

/// The decoded files of the spatial sounds, by asset: a spatial sound plays through its two ears
/// ([`SpatialClip`]) once its file is here. Files are decoded off the main thread as they load
/// ([`decode_sounds`]); until then a spatial sound plays centred, at its distance's volume.
#[derive(Resource, Default)]
pub struct PcmCache {
    pcm: HashMap<AssetId<AudioSource>, Arc<Pcm>>,
    asked: HashSet<AssetId<AudioSource>>,
    tasks: Vec<(AssetId<AudioSource>, Task<Option<Pcm>>)>,
}

impl PcmCache {
    pub fn get(&self, id: AssetId<AudioSource>) -> Option<Arc<Pcm>> {
        self.pcm.get(&id).cloned()
    }

    #[cfg(test)]
    pub fn insert(&mut self, id: AssetId<AudioSource>, pcm: Pcm) {
        self.pcm.insert(id, Arc::new(pcm));
    }
}

/// Random numbers and the last variation per id.
#[derive(Resource)]
pub struct Voices {
    seed: u64,
    last: HashMap<String, usize>,
    warned: HashSet<String>,
}

impl Default for Voices {
    fn default() -> Self {
        Self { seed: 0x9E37_79B9_7F4A_7C15, last: HashMap::new(), warned: HashSet::new() }
    }
}

impl Voices {
    /// xorshift64*.
    fn next(&mut self) -> u64 {
        let mut x = self.seed;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.seed = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in 0..1.
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform in -1..1.
    fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

/// A playing sound.
#[derive(Component, Debug)]
pub struct Voice {
    pub id: String,
    category: Category,
    /// The data's volume times the play's (and its layer's share, for a gunshot and its distant tail).
    gain: f32,
    /// Heard from where it is (its `Transform`).
    pub placed: Option<Placed>,
    /// Kept at this player's feet plus a height (loops on other players).
    follow: Option<(Entity, f32)>,
    /// The volume last given to the sink.
    applied: f32,
    looped: bool,
    age: f32,
}

/// A spatial voice: how it fades with distance, and once its file is decoded, its two ears.
#[derive(Debug)]
pub struct Placed {
    pub falloff: Falloff,
    /// `None` until its file is decoded: then it plays centred, at its distance's volume.
    pub ears: Option<Arc<VoiceCtl>>,
    /// How much the level blocks it (0..1), and how long since the last look.
    pub occlusion: f32,
    since_look: f32,
}

/// A sound to play: the id and where.
#[derive(Debug, Clone, Copy)]
pub struct Play<'a> {
    pub id: &'a str,
    /// `None` plays it as your own (never spatial).
    pub at: Option<Vec3>,
    pub volume: f32,
    pub pitch: f32,
    pub follow: Option<(Entity, f32)>,
}

impl<'a> Play<'a> {
    pub fn new(id: &'a str) -> Self {
        Self { id, at: None, volume: 1.0, pitch: 1.0, follow: None }
    }

    pub fn at(self, at: Option<Vec3>) -> Self {
        Self { at, ..self }
    }

    pub fn volume(self, volume: f32) -> Self {
        Self { volume, ..self }
    }

    pub fn pitch(self, pitch: f32) -> Self {
        Self { pitch, ..self }
    }

    pub fn follow(self, follow: Option<(Entity, f32)>) -> Self {
        Self { follow, ..self }
    }
}

/// Plays sounds (see [`Sfx::play`]).
#[derive(SystemParam)]
pub struct Sfx<'w, 's> {
    commands: Commands<'w, 's>,
    bank: Res<'w, SoundBank>,
    mix: Res<'w, SoundMix>,
    ear: Res<'w, Ear>,
    voices: ResMut<'w, Voices>,
    server: Res<'w, AssetServer>,
    pcm: Res<'w, PcmCache>,
    clips: ResMut<'w, Assets<SpatialClip>>,
    level: Option<Res<'w, CurrentLevel>>,
}

impl<'w, 's> Sfx<'w, 's> {
    pub fn data(&self) -> &SoundData {
        &self.bank.data
    }

    /// The view camera as last drawn.
    pub fn listener(&self) -> Option<Listener> {
        self.ear.listener
    }

    pub fn mix(&self) -> &SoundMix {
        &self.mix
    }

    pub fn commands(&mut self) -> &mut Commands<'w, 's> {
        &mut self.commands
    }

    /// A random number in 0..1 (for choices that need not be the same on every machine).
    pub fn random(&mut self) -> f32 {
        self.voices.unit()
    }

    /// Stop a playing sound.
    pub fn stop(&mut self, voice: Option<Entity>) {
        if let Some(e) = voice {
            self.commands.entity(e).try_despawn();
        }
    }

    /// Play a sound: a random variation with the data's volume and pitch jitter. A spatial sound is heard from
    /// `at`: its two ears from the listener's facing, its class's fall-off, the walls between. Far away, a
    /// gunshot's distant tail takes over from it ([`FarSound::weights`]). `None` when it is too far to hear,
    /// unknown, or its file did not load. A sound with a far layer returns the near layer's voice, else the tail's.
    pub fn play(&mut self, p: Play) -> Option<Entity> {
        let Some(spec) = self.bank.data.sounds.get(p.id) else {
            if self.voices.warned.insert(p.id.to_string()) {
                warn!("no sound \"{}\" in sounds.ron", p.id);
            }
            return None;
        };
        let layers = match (spec.spatial(), &spec.far, p.at, self.ear.listener) {
            (true, Some(far), Some(at), Some(l)) => Some((far.sound.clone(), far.weights(l.pos.distance(at)))),
            _ => None,
        };
        let Some((tail, (near_share, tail_share))) = layers else {
            return self.voice(p.id, p, 1.0);
        };
        let tail = if tail_share > 0.02 { self.voice(&tail, p, tail_share) } else { None };
        let near = if near_share > 0.02 { self.voice(p.id, p, near_share) } else { None };
        near.or(tail)
    }

    /// One voice of `id`: `p` at `share` of its volume (a layer of a gunshot and its tail).
    fn voice(&mut self, id: &str, p: Play, share: f32) -> Option<Entity> {
        let data = &self.bank.data;
        let spec = data.sounds.get(id)?;
        // Spatial when the sound is, it happens somewhere (not as your own) and there is a listener.
        let placed = match (data.falloff_of(spec), p.at, self.ear.listener) {
            (Some(f), Some(at), Some(l)) => Some((f, at, l)),
            _ => None,
        };
        let distance = placed.map(|(_, at, l)| l.pos.distance(at));
        let att = placed.map_or(1.0, |(f, at, l)| f.gain(l.pos.distance(at)));
        if att <= 0.0 {
            return None;
        }
        let handles = self.bank.handles.get(id).filter(|h| !h.is_empty())?;
        let last = self.voices.last.get(id).copied();
        let i = pick_variation(handles.len(), last, self.voices.next());
        let handle = handles[i].clone();
        if matches!(self.server.load_state(&handle), LoadState::Failed(_)) {
            if self.voices.warned.insert(format!("{id}#{i}")) {
                warn!("sound \"{id}\": file {} did not load", spec.files.get(i).map_or("?", String::as_str));
            }
            return None;
        }
        self.voices.last.insert(id.to_string(), i);
        let (category, looped) = (spec.category, spec.looped);
        let gain = spec.volume * p.volume * share;
        let speed = (spec.pitch * p.pitch * (1.0 + spec.pitch_jitter * self.voices.signed())).max(0.05);
        let volume = gain * self.mix.category(category) * att;
        // Its two ears (once its file is decoded), with the walls between it and the listener.
        let model = data.listener;
        let rendered = placed.and_then(|(_, at, l)| {
            let pcm = self.pcm.get(handle.id())?;
            let occlusion = self.level.as_ref().map_or(0.0, |lv| model.occlusion.of(&lv.world, l.pos, at));
            Some((pcm, occlusion, Arc::new(VoiceCtl::new(&model.hear(&l, at, occlusion)))))
        });
        let file = spec.files.get(i).map_or("?", String::as_str);
        let msg = format!(
            "sound: {id} ({file}) vol {volume:.2} pitch {speed:.2}{}{}{}",
            distance.map_or(String::new(), |d| format!(" at {d:.1} m")),
            match (&rendered, placed) {
                (Some((_, occ, ctl)), _) => {
                    let e = ctl.get();
                    format!(" (ears {:.2}/{:.2}, walls {occ:.2})", e.gain[0], e.gain[1])
                }
                (None, Some(_)) => " (centred: not decoded yet)".to_string(),
                _ => String::new(),
            },
            if self.mix.muted { " (muted)" } else { "" },
        );
        if self.mix.log {
            info!("{msg}");
        } else {
            debug!("{msg}");
        }
        let settings = PlaybackSettings {
            // A rendered loop loops by itself (`SpatialClip`).
            mode: if looped && rendered.is_none() { PlaybackMode::Loop } else { PlaybackMode::Despawn },
            volume: Volume::Linear(volume),
            speed,
            muted: self.mix.muted,
            ..PlaybackSettings::ONCE
        };
        let voice = Voice {
            id: id.to_string(),
            category,
            gain,
            placed: placed.map(|(falloff, ..)| Placed {
                falloff,
                ears: rendered.as_ref().map(|r| r.2.clone()),
                occlusion: rendered.as_ref().map_or(0.0, |r| r.1),
                since_look: 0.0,
            }),
            follow: p.follow,
            applied: volume * self.mix.master,
            looped,
            age: 0.0,
        };
        let at = Transform::from_translation(p.at.unwrap_or_default());
        let mut e = match rendered {
            Some((pcm, _, ctl)) => {
                let clip = self.clips.add(SpatialClip { pcm, ctl, looped });
                self.commands.spawn((AudioPlayer(clip), settings, at, voice))
            }
            None => self.commands.spawn((AudioPlayer(handle), settings, at, voice)),
        };
        if category != Category::Interface {
            e.insert(DespawnOnExit(AppState::InGame));
        }
        Some(e.id())
    }
}

/// The game's sounds (Bevy's audio resolves them under the asset folder).
fn load_sounds(mut bank: ResMut<SoundBank>, server: Res<AssetServer>) {
    let handles: HashMap<String, Vec<Handle<AudioSource>>> = bank
        .data
        .sounds
        .iter()
        .map(|(id, s)| (id.clone(), s.files.iter().map(|f| server.load(format!("audio/{f}"))).collect()))
        .collect();
    info!("sounds: {} ids, {} files", handles.len(), handles.values().map(Vec::len).sum::<usize>());
    bank.handles = handles;
}

/// `VETF_SOUND=1` (or anything but empty and `0`).
fn sound_env() -> bool {
    std::env::var("VETF_SOUND").is_ok_and(|v| !v.is_empty() && v != "0")
}

fn setup_mix(cli: Res<Cli>, mut mix: ResMut<SoundMix>) {
    let audible = sound_env();
    mix.muted = cli.automated() && !audible;
    mix.ignore_focus = cli.automated() && audible;
    mix.log = cli.automated();
    if mix.muted {
        info!("sounds are muted in scripted runs (VETF_SOUND=1 plays them)");
    }
}

/// The view camera is the listener: [`Ear`] follows it as it is drawn this frame (your view, the death cam, the
/// builder's free camera).
fn follow_listener(cameras: Query<&GlobalTransform, With<ViewCamera>>, mut ear: ResMut<Ear>) {
    ear.listener = cameras.iter().next().map(Listener::of);
}

/// Decode the spatial sounds' files off the main thread as they load ([`PcmCache`]).
fn decode_sounds(bank: Res<SoundBank>, sources: Res<Assets<AudioSource>>, mut cache: ResMut<PcmCache>) {
    let cache = &mut *cache;
    let mut i = 0;
    while i < cache.tasks.len() {
        if !cache.tasks[i].1.is_finished() {
            i += 1;
            continue;
        }
        let (id, task) = cache.tasks.swap_remove(i);
        match block_on(task) {
            Some(pcm) => {
                cache.pcm.insert(id, Arc::new(pcm));
            }
            None => warn!("a spatial sound's file did not decode ({id:?}): it plays centred"),
        }
    }
    for (name, handles) in &bank.handles {
        if !bank.data.sounds.get(name).is_some_and(SoundSpec::spatial) {
            continue;
        }
        for h in handles {
            let id = h.id();
            if cache.asked.contains(&id) {
                continue;
            }
            let Some(src) = sources.get(id) else { continue };
            cache.asked.insert(id);
            let src = src.clone();
            cache.tasks.push((id, AsyncComputeTaskPool::get().spawn(async move { Pcm::decode(&src) })));
        }
    }
}

/// The AUDIO settings and the window focus into [`SoundMix`] and [`GlobalVolume`].
fn apply_mix(
    settings: Res<Settings>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut mix: ResMut<SoundMix>,
    mut global: ResMut<GlobalVolume>,
) {
    let a = &settings.audio;
    let focused = mix.ignore_focus || windows.iter().next().is_none_or(|w| w.focused);
    let master = if mix.hushed { 0.0 } else { master_gain(a, focused) };
    if (global.volume.to_linear() - master).abs() > 1e-4 {
        global.volume = Volume::Linear(master);
    }
    let categories = [
        Category::Weapons,
        Category::Movement,
        Category::Abilities,
        Category::Hits,
        Category::Interface,
        Category::Music,
        Category::Ambient,
    ];
    let m = mix.bypass_change_detection();
    m.master = master;
    for c in categories {
        m.category.insert(c, category_gain(c, a));
    }
    m.shield_tink = a.shield_hit;
    m.headshot = a.headshot;
    m.low_mag_cue = a.low_mag_cue;
}

/// Keep every playing sound at the mix (sliders and the focus move it at once: Bevy applies [`GlobalVolume`]
/// only when a sound starts), at the player it follows, and at its distance and direction from the listener as
/// either moves or turns (the walls between looked at again every `recheck_s`); drop loops whose player left
/// and sounds that never started.
fn update_voices(
    time: Res<Time>,
    mix: Res<SoundMix>,
    ear: Res<Ear>,
    bank: Res<SoundBank>,
    level: Option<Res<CurrentLevel>>,
    players: Query<&PlayerMove>,
    mut voices: Query<(Entity, &mut Voice, &mut Transform, Option<&mut AudioSink>)>,
    mut warned: Local<bool>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let model = bank.data.listener;
    for (e, mut v, mut t, sink) in &mut voices {
        v.age += dt;
        if let Some((player, height)) = v.follow {
            let Ok(mv) = players.get(player) else {
                commands.entity(e).try_despawn();
                continue;
            };
            t.translation = mv.0.pos + Vec3::Y * height;
        }
        let Some(mut sink) = sink else {
            // Still loading, or no audio device: give up on a one-shot that never started.
            if !v.looped && v.age > 5.0 {
                if !std::mem::replace(&mut *warned, true) {
                    warn!("sound \"{}\" never started playing (no audio device?)", v.id);
                }
                commands.entity(e).try_despawn();
            }
            continue;
        };
        let att = match (v.placed.as_mut(), ear.listener) {
            (Some(p), Some(l)) => {
                let att = p.falloff.gain(l.pos.distance(t.translation));
                // (Out of earshot, no rays: it is silent anyway.)
                if let Some(ctl) = p.ears.as_ref().filter(|_| att > 0.0) {
                    p.since_look += dt;
                    if p.since_look >= model.occlusion.recheck_s {
                        p.since_look = 0.0;
                        p.occlusion =
                            level.as_ref().map_or(0.0, |lv| model.occlusion.of(&lv.world, l.pos, t.translation));
                    }
                    ctl.set(&model.hear(&l, t.translation, p.occlusion));
                }
                att
            }
            _ => 1.0,
        };
        let volume = v.gain * mix.category(v.category) * att * mix.master;
        if (volume - v.applied).abs() < 1e-3 {
            continue;
        }
        v.applied = volume;
        sink.set_volume(Volume::Linear(volume));
    }
}

/// A sound that comes a moment after another: a bolt worked after the shot, the next of several shots heard
/// in one frame.
#[derive(Debug, Clone)]
struct Later {
    left_s: f32,
    id: String,
    at: Option<Vec3>,
    follow: Option<(Entity, f32)>,
    volume: f32,
}

#[derive(Resource, Default)]
struct Delayed(Vec<Later>);

impl Delayed {
    fn push(&mut self, left_s: f32, id: &str, at: Option<Vec3>, follow: Option<(Entity, f32)>) {
        self.push_at(left_s, id, at, follow, 1.0);
    }

    fn push_at(&mut self, left_s: f32, id: &str, at: Option<Vec3>, follow: Option<(Entity, f32)>, volume: f32) {
        self.0.push(Later { left_s, id: id.to_string(), at, follow, volume });
    }
}

fn play_delayed(time: Res<Time>, mut delayed: ResMut<Delayed>, mut sfx: Sfx) {
    let dt = time.delta_secs();
    let mut due = Vec::new();
    delayed.0.retain_mut(|l| {
        l.left_s -= dt;
        if l.left_s <= 0.0 {
            due.push(l.clone());
            return false;
        }
        true
    });
    for l in due {
        // A followed player who left takes the sound with them (`update_voices`).
        sfx.play(Play::new(&l.id).at(l.at).follow(l.follow).volume(l.volume));
    }
}

// ---------------------------------------------------------------------------------------------- players

/// What we last heard of a player (their state a frame ago) and their running sounds.
#[derive(Component, Default)]
struct Heard {
    alive: bool,
    /// Their beam was venting (new guns: its overheat and ready cues on the change).
    venting: bool,
    mode: MoveMode,
    air_s: f32,
    /// Footstep clock: a step on each whole phase.
    phase: f32,
    shot_seq: u32,
    action: ActionKind,
    /// The reload in progress (your own: from the tick events).
    reload: Option<ReloadKind>,
    fire_mode: Option<FireMode>,
    dry: DryFire,
    /// Your own magazines, by slot: where the LOW-MAG CUE starts in each (drawn when it is first fired from full).
    low_mag_start: Vec<Option<f32>>,
    /// The weapon slot whose magazines `low_mag_start` are (a swap starts afresh).
    gun_slot: vetf_sim::weapon::WeaponSlot,
    using: bool,
    items_left: u32,
    /// UGL grenades left (another player's shot is heard when it drops).
    ugl_left: u8,
    /// Rounds in the gun's magazine or tube (another player's shell going in is heard when it rises).
    tube: u16,
    jet: Option<Entity>,
    zip: Option<Entity>,
    slide: Option<Entity>,
    heal: Option<Entity>,
}

impl Heard {
    /// Take the state as it is now, without sounds (first sight, respawn). The gun counts as not yet
    /// raised, so a fresh spawn's equip is heard.
    fn snapshot(&mut self, mv: &PlayerMove, w: &PlayerWeapon, items: Option<&PlayerItems>, first: f32) {
        self.alive = true;
        self.mode = mv.0.mode;
        self.air_s = 0.0;
        self.phase = first;
        self.shot_seq = w.0.shot_seq;
        self.action = ActionKind::Ready;
        self.reload = None;
        self.fire_mode = Some(w.0.fire_mode);
        self.dry = DryFire::seen(TriggerTick::of(&w.0));
        self.low_mag_start = vec![None; w.0.rounds.len()];
        self.using = items.is_some_and(|i| i.0.using.is_some());
        self.items_left = items_left(items);
        self.ugl_left = items.map_or(0, |i| i.0.gl.ugl);
        self.tube = w.0.mag();
    }

    fn loops(&mut self) -> [&mut Option<Entity>; 4] {
        [&mut self.jet, &mut self.zip, &mut self.slide, &mut self.heal]
    }
}

fn items_left(items: Option<&PlayerItems>) -> u32 {
    items.map_or(0, |i| i.0.counts.iter().map(|c| *c as u32).sum())
}

/// Every player's sounds: yours from the simulation's events, others' from their state as it changes; and
/// for everyone footsteps, the jetpack and zipline loops, and the gun being raised.
#[allow(clippy::type_complexity)]
fn player_sounds(
    mut sfx: Sfx,
    time: Res<Time>,
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    mut events: MessageReader<LocalPlayerEvents>,
    mut delayed: ResMut<Delayed>,
    mut dry_pulls: MessageWriter<DryPull>,
    mut players: Query<(
        Entity,
        &PlayerId,
        &PlayerMove,
        &PlayerWeapon,
        &PlayerLoadout,
        Option<&PlayerItems>,
        Option<&Vitals>,
        Option<&PlayerLook>,
        Has<Controlled>,
        Option<&mut Heard>,
    )>,
) {
    let dt = time.delta_secs();
    let local_events: Vec<LocalPlayerEvents> = events.read().copied().collect();
    let first = sfx.data().footsteps.first_step_phase;
    for (entity, id, mv, w, lo, items, vitals, look, local, heard) in &mut players {
        let Some(mut heard) = heard else {
            let mut h = Heard::default();
            h.snapshot(mv, w, items, first);
            sfx.commands().entity(entity).insert(h);
            continue;
        };
        let h = &mut *heard;
        let alive = vitals.is_none_or(|v| !v.health.dead);
        if !alive {
            if h.alive {
                for l in h.loops() {
                    let e = l.take();
                    sfx.stop(e);
                }
            }
            h.alive = false;
            continue;
        }
        if !h.alive {
            h.snapshot(mv, w, items, first);
        }
        let m = &mv.0;
        // Your own sounds play as yours; everyone else's from where they are.
        let feet = (!local).then_some(m.pos);
        let body = (!local).then_some(m.pos + Vec3::Y * 1.0);
        let follow = (!local).then_some((entity, 1.0));
        // The gun in hand (weapon slots round).
        let gun = lo.0.held(&w.0);
        let spec = gun.spec(&data);
        // As the gun's parts make it: a suppressor's quiet shot, a T3 compensator's louder one.
        let ws = sfx.data().weapon(&spec.id).worn(gun.signature(&data));

        // Footsteps: from the speed over the ground, whatever keys made it.
        let speed = Vec2::new(m.vel.x, m.vel.z).length();
        let f = &sfx.data().footsteps;
        let hz = if m.mode == MoveMode::Ground { f.cadence_hz(speed) } else { 0.0 };
        let vol = f.volume(speed) * if local { f.own_volume } else { 1.0 };
        if step_clock(&mut h.phase, hz, dt, first) {
            let look = level.as_ref().and_then(|l| look_under(&l.world, m.pos));
            let id = sfx.data().step(look.map_or(Surface::Concrete, surface_of)).to_string();
            sfx.play(Play::new(&id).at(feet).volume(vol));
        }

        // One-shots: yours from the events, theirs from the state.
        if local {
            // A magazine seen full (fresh, or refilled) gets a new LOW-MAG CUE start when it is fired from.
            let cap = gun.mag_capacity;
            // Another gun drawn: its magazines start their own cues.
            if h.gun_slot != w.0.slot {
                h.gun_slot = w.0.slot;
                h.low_mag_start.clear();
            }
            h.low_mag_start.resize(w.0.rounds.len(), None);
            for (start, rounds) in h.low_mag_start.iter_mut().zip(&w.0.rounds) {
                if *rounds >= cap {
                    *start = None;
                }
            }
            for ev in local_events.iter().filter(|e| e.player == id.0) {
                let pump_s = spec.pump.map(|p| p.delay_s);
                if local_one_shots(&mut sfx, h, &ev.events, ev.trigger, w, lo, (&ws, pump_s), &mut delayed) {
                    // The gun twitches with each dry click (`render::dry_fire`).
                    dry_pulls.write(DryPull { player: entity });
                }
            }
        } else {
            let moves = sfx.data().moves.clone();
            if jumped(h.mode, m.mode, m.vel.y, &moves) {
                sfx.play(Play::new(cue::JUMP).at(body));
            }
            if landed(h.mode, m.mode, h.air_s, &moves) {
                sfx.play(Play::new(cue::LAND).at(feet));
            }
            if m.mode == MoveMode::Slide && h.mode != MoveMode::Slide {
                h.slide = sfx.play(Play::new(cue::SLIDE).at(feet).follow(Some((entity, 0.2))));
            }
            if m.mode == MoveMode::Mantle && h.mode != MoveMode::Mantle {
                sfx.play(Play::new(cue::JUMP).at(body).volume(moves.mantle_volume));
            }
            for id in action_cues(h.action, ActionKind::of(&w.0.action), &ws) {
                sfx.play(Play::new(id).at(body));
            }
            if h.fire_mode.is_some_and(|f| f != w.0.fire_mode) {
                sfx.play(Play::new(cue::FIRE_MODE).at(body));
            }
            // Shots since last frame: the first now, the rest spaced by the gun's fire interval.
            let n = heard_shots(w.0.shot_seq.wrapping_sub(h.shot_seq), sfx.data().max_heard_shots_per_frame);
            let tick_hz = data.net.tick_hz;
            let gap =
                vetf_sim::weapon::fire_interval_ticks(spec, tick_hz, w.0.ads >= ADS_AIMED) as f32 / tick_hz as f32;
            // Heard from their muzzle, where they are drawn (their interpolated move and look).
            let (yaw, pitch) = look.map_or((0.0, 0.0), |l| (l.yaw, l.pitch));
            let muzzle = Some(muzzle_at(m.eye_pos(), yaw, pitch, sfx.data().muzzle_offset_m));
            let pump_s = spec.pump.map(|p| p.delay_s);
            for k in 0..n {
                shot(&mut sfx, &ws, muzzle, follow, k as f32 * gap, pump_s, &mut delayed);
            }
            // Their tube took a shell (a shell-by-shell reload).
            let tube = w.0.mag();
            if let Some(shell) =
                ws.shell.as_deref().filter(|_| tube > h.tube && h.action == ActionKind::Reloading(ReloadKind::Shell))
            {
                sfx.play(Play::new(shell).at(body));
            }
            // Their beam overheated, or its vent ended (new guns).
            let venting = w.0.venting();
            let heat_cue = match (venting, h.venting) {
                (true, false) => ws.overheat.as_deref(),
                (false, true) => ws.vented.as_deref(),
                _ => None,
            };
            if let Some(id) = heat_cue {
                sfx.play(Play::new(id).at(body).follow(follow));
            }
            h.venting = venting;
            let using = items.is_some_and(|i| i.0.using.is_some());
            let busy = using || m.mode == MoveMode::Mantle;
            if h.dry.remote(TriggerTick::of(&w.0), w.0.shot_seq != h.shot_seq, busy) {
                sfx.play(Play::new(cue::DRY_FIRE).at(body));
                dry_pulls.write(DryPull { player: entity });
            }
            let left = items_left(items);
            if using && !h.using {
                h.heal = sfx.play(Play::new(cue::HEAL).at(body).follow(follow));
            } else if !using && h.using && left == h.items_left {
                // Put away before it was used up: cancelled.
                let e = h.heal.take();
                sfx.stop(e);
            }
            h.using = using;
            h.items_left = left;
            // Their UGL fired: a grenade fewer.
            let ugl = items.map_or(0, |i| i.0.gl.ugl);
            if ugl < h.ugl_left {
                sfx.play(Play::new(cue::UGL_LAUNCH).at(muzzle));
            }
            h.ugl_left = ugl;
        }
        // The gun coming up (a fresh spawn), for everyone.
        let action = ActionKind::of(&w.0.action);
        if action == ActionKind::Equipping && h.action != ActionKind::Equipping {
            sfx.play(Play::new(cue::EQUIP).at(body));
        }

        // Loops while thrusting or riding; a slide stops when it ends.
        let jet_on = m.mode == MoveMode::Jetpack;
        let zip_on = m.mode == MoveMode::Zipline;
        for (on, id, slot) in [(jet_on, cue::JETPACK, &mut h.jet), (zip_on, cue::ZIPLINE, &mut h.zip)] {
            if on && slot.is_none() {
                *slot = sfx.play(Play::new(id).at(body).follow(follow));
            } else if !on && slot.is_some() {
                let e = slot.take();
                sfx.stop(e);
            }
        }
        if m.mode != MoveMode::Slide && h.slide.is_some() {
            let e = h.slide.take();
            sfx.stop(e);
        }

        if matches!(m.mode, MoveMode::Air | MoveMode::Jetpack) {
            h.air_s += dt;
        } else {
            h.air_s = 0.0;
        }
        h.mode = m.mode;
        h.shot_seq = w.0.shot_seq;
        h.action = action;
        h.fire_mode = Some(w.0.fire_mode);
        h.tube = w.0.mag();
    }
}

/// A gunshot of this weapon `after_s` from now, and its bolt or pump being worked after it (the pump `pump_s` after
/// the shot: the gun's `pump.delay_s`). The shot stays where it was fired (`at`, the muzzle); the bolt and the pump
/// follow the shooter.
#[allow(clippy::too_many_arguments)]
fn shot(
    sfx: &mut Sfx,
    ws: &WeaponSounds,
    at: Option<Vec3>,
    follow: Option<(Entity, f32)>,
    after_s: f32,
    pump_s: Option<f32>,
    delayed: &mut Delayed,
) {
    if after_s > 0.0 {
        delayed.push_at(after_s, &ws.shot, at, None, ws.loudness);
    } else {
        sfx.play(Play::new(&ws.shot).at(at).volume(ws.loudness));
    }
    if let Some(bolt) = &ws.bolt {
        delayed.push(after_s + ws.bolt_delay_s, bolt, at, follow);
    }
    if let (Some(pump), Some(delay)) = (&ws.pump, pump_s) {
        delayed.push(after_s + delay, pump, at, follow);
    }
}

/// Your own sounds from one tick's simulation events and the trigger after it. Returns whether the dry click
/// played.
#[allow(clippy::too_many_arguments)]
fn local_one_shots(
    sfx: &mut Sfx,
    h: &mut Heard,
    ev: &PlayerEvents,
    trigger: TriggerTick,
    w: &PlayerWeapon,
    lo: &PlayerLoadout,
    (ws, pump_s): (&WeaponSounds, Option<f32>),
    delayed: &mut Delayed,
) -> bool {
    // In the order the tick does them: a reload ends, then the fire mode, a new reload or mag check, the shot.
    let wev = &ev.weapon;
    if wev.reload_finished {
        let kind = h.reload.take().unwrap_or(ReloadKind::Tactical);
        for id in reload_done_cues(kind, ws) {
            sfx.play(Play::new(id));
        }
    }
    if let Some(kind) = wev.reload_started {
        h.reload = Some(kind);
    }
    for (on, id) in [
        (wev.fire_mode_changed, cue::FIRE_MODE),
        // The laser's switch: the same small click as the selector.
        (wev.laser_toggled, cue::FIRE_MODE),
        (wev.reload_started.is_some_and(|k| k != ReloadKind::Shell), cue::MAG_OUT),
        (wev.mag_check_started, cue::MAG_CHECK),
        // A swap: the next gun comes out.
        (wev.drawn.is_some(), cue::EQUIP),
        (ev.movement.jumped, cue::JUMP),
        (ev.movement.landed, cue::LAND),
        (ev.grenade.ugl, cue::UGL_LAUNCH),
    ] {
        if on {
            sfx.play(Play::new(id));
        }
    }
    if let (true, Some(shell)) = (wev.shell_loaded, &ws.shell) {
        sfx.play(Play::new(shell));
    }
    // A beam's heat (new guns): it overheats and vents, then it is ready again; a pull while it vents only clicks.
    for (on, id) in [(wev.overheated, &ws.overheat), (wev.vented, &ws.vented)] {
        if let (true, Some(id)) = (on, id) {
            sfx.play(Play::new(id));
        }
    }
    if wev.vent_blocked {
        sfx.play(Play::new(cue::DRY_FIRE));
    }
    if let Some(fired) = wev.shot {
        shot(sfx, ws, None, None, 0.0, pump_s, delayed);
        let slot = fired.ammo_slot as usize;
        if sfx.mix().low_mag_cue && slot < h.low_mag_start.len() {
            let jitter = sfx.data().low_mag_cue;
            let start = *h.low_mag_start[slot].get_or_insert_with(|| jitter.start(sfx.random()));
            let rounds = w.0.rounds.get(slot).copied().unwrap_or(0);
            if low_mag(rounds, lo.0.held(&w.0).mag_capacity, start) {
                sfx.play(Play::new(cue::LOW_MAG));
            }
        }
    }
    let dry = h.dry.local(wev, trigger);
    if dry {
        sfx.play(Play::new(cue::DRY_FIRE));
    }
    if ev.movement.mantle_started {
        let v = sfx.data().moves.mantle_volume;
        sfx.play(Play::new(cue::JUMP).volume(v));
    }
    if ev.movement.slide_started {
        let e = h.slide.take();
        sfx.stop(e);
        h.slide = sfx.play(Play::new(cue::SLIDE));
    }
    if ev.items.started.is_some() {
        let e = h.heal.take();
        sfx.stop(e);
        h.heal = sfx.play(Play::new(cue::HEAL));
    }
    if ev.items.cancelled {
        let e = h.heal.take();
        sfx.stop(e);
    }
    dry
}

// ---------------------------------------------------------------------------------------------- bullets

/// Other players' bullets near you: the crack of one passing your head and the impacts around you
/// ([`bullet_cues`]), never louder than the gunshot they came from unless they are right by you.
fn bullet_sounds(
    mut sfx: Sfx,
    data: Res<Data>,
    feedback: Option<ResMut<crate::client::Feedback>>,
    players: Query<(&PlayerId, &PlayerLoadout, Option<&PlayerWeapon>)>,
) {
    let Some(mut feedback) = feedback else { return };
    if feedback.heard_bullets.is_empty() {
        return;
    }
    let bullets = std::mem::take(&mut feedback.heard_bullets);
    let Some(l) = sfx.listener() else { return };
    for b in bullets {
        let gun = players
            .iter()
            .find(|(p, ..)| p.0 == b.shooter)
            .map(|(_, lo, w)| w.map_or(&lo.0.weapon, |w| lo.0.held(&w.0)).spec(&data).id.clone());
        let shot = sfx.data().weapon(gun.as_deref().unwrap_or_default()).shot.clone();
        let cues: Vec<(String, Vec3, f32)> =
            bullet_cues(sfx.data(), l.pos, &b, &shot).into_iter().map(|c| (c.id.to_string(), c.at, c.volume)).collect();
        for (id, at, volume) in cues {
            sfx.play(Play::new(&id).at(Some(at)).volume(volume));
        }
    }
}

/// A pane shattering (breakable glass, `glass.rs`): its own cue once `sounds.ron` has one (`bullets.glass`), till then
/// the bullet impact at the shatter's volume and pitch (`impacts.ron` `shatter`).
fn glass_sounds(mut sfx: Sfx, mut rings: MessageReader<crate::glass::GlassShattered>) {
    for r in rings.read() {
        let b = &sfx.data().bullets;
        let id = b.glass.clone().unwrap_or_else(|| b.impact.clone());
        sfx.play(Play::new(&id).at(Some(r.at)).volume(r.volume).pitch(r.pitch));
    }
}

// ---------------------------------------------------------------------------------------------- hits

/// The host's word on a hit you landed or took (`client::receive_feedback` forwards them).
#[derive(Message, Debug, Clone, Copy)]
pub enum FeedbackSound {
    Hit(HitConfirm),
    Damage(DamageTaken),
    /// You were credited with an assist on someone else's kill.
    Assist,
    /// A player reached an announced kill streak tier of `kills` (`rules.ron` `streaks`): everyone hears its
    /// stinger and, once one is set, its voice line.
    Streak {
        kills: u16,
    },
}

/// Your hits: the kill confirm, head or flesh hit, and the shield tink pitched by the tier of the part's shield the
/// host's confirm names (other players' shields are not on the wire, DIRECTION_LOG 42). Hits you take: the impact,
/// and the tink of your own shield when the shield took it.
fn feedback_sounds(
    mut sfx: Sfx,
    data: Res<Data>,
    mut heard: MessageReader<FeedbackSound>,
    me: Query<(&Vitals, &PlayerLoadout), With<Controlled>>,
) {
    // Our own fuel's grade (our tank's once it is empty).
    let own = me
        .iter()
        .next()
        .map_or(1, |(v, l)| if v.shield.is_up() { v.shield.grade } else { v.shield.tank_on(&l.0.tanks()).grade });
    for f in heard.read() {
        match f {
            FeedbackSound::Hit(h) => {
                let (tink, head) = (sfx.mix().shield_tink, sfx.mix().headshot);
                for id in hit_cues(h, tink, head) {
                    let pitch = if id == cue::SHIELD_HIT {
                        shield_pitch(&sfx.data().shield_hit_pitch, h.tier.max(1))
                    } else {
                        1.0
                    };
                    sfx.play(Play::new(id).pitch(pitch));
                }
            }
            FeedbackSound::Assist => {
                for id in assist_cues() {
                    sfx.play(Play::new(id));
                }
            }
            FeedbackSound::Streak { kills } => {
                let news = vetf_net::StreakNews::Reached { player: 0, kills: *kills };
                for id in crate::streaks::announce_sounds(&news, &data.rules.streaks) {
                    sfx.play(Play::new(&id));
                }
            }
            FeedbackSound::Damage(d) => {
                sfx.play(Play::new(cue::DAMAGE_TAKEN));
                if d.shield && sfx.mix().shield_tink {
                    let pitch = shield_pitch(&sfx.data().shield_hit_pitch, own.max(1));
                    let v = sfx.data().own_shield_hit_volume;
                    sfx.play(Play::new(cue::SHIELD_HIT).pitch(pitch).volume(v));
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- interface

/// Menu and hub-screen buttons: a tick on hover, a click (or confirm / back) on press; a hub screen opening
/// or closing without a button (Esc) clicks or goes back too.
#[allow(clippy::too_many_arguments)]
fn ui_sounds(
    mut sfx: Sfx,
    time: Res<Time>,
    buttons: Query<(Entity, &Interaction, Option<&Looks>, Has<Disabled>), (Changed<Interaction>, With<Button>)>,
    children: Query<&Children>,
    texts: Query<&Text>,
    screens: Res<Screens>,
    mut prev: Local<HashMap<Entity, Interaction>>,
    mut last_hover: Local<f32>,
    mut last_press: Local<f32>,
    mut prev_screens: Local<Option<Screens>>,
) {
    let now = time.elapsed_secs();
    let gap = sfx.data().ui.hover_gap_s;
    if prev.len() > 512 {
        prev.clear();
    }
    for (e, interaction, looks, disabled) in &buttons {
        let before = prev.insert(e, *interaction).unwrap_or(Interaction::None);
        if disabled {
            continue;
        }
        match interaction {
            Interaction::Hovered if before == Interaction::None && now - *last_hover >= gap => {
                *last_hover = now;
                sfx.play(Play::new(cue::UI_HOVER));
            }
            Interaction::Pressed => {
                let label = children.iter_descendants(e).find_map(|c| texts.get(c).ok()).map_or("", |t| t.0.as_str());
                let primary = looks.is_some_and(|l| *l == BTN_PRIMARY || *l == BTN_ALLY);
                let id = press_cue(label, primary, &sfx.data().ui);
                *last_press = now;
                sfx.play(Play::new(id));
            }
            Interaction::None => {
                prev.remove(&e);
            }
            _ => {}
        }
    }
    // Screens opened or closed with a key (Esc) rather than a button. The lobby closing is the match starting.
    let before = prev_screens.replace(screens.clone());
    if let Some(before) = before
        && before != *screens
        && now - *last_press > 0.2
    {
        let (was, is) = (before.iter().count(), screens.iter().count());
        let lobby_closed = before.contains(Screen::Lobby) && !screens.contains(Screen::Lobby);
        if is < was && !lobby_closed {
            sfx.play(Play::new(cue::UI_BACK));
        } else if is > was && !screens.contains(Screen::Lobby) {
            sfx.play(Play::new(cue::UI_CLICK));
        }
    }
}

/// Which volume slider changed between two looks at the settings (the first, if several did).
pub fn changed_slider(before: &[f32; 7], now: &[f32; 7]) -> Option<usize> {
    (0..7).find(|&i| (before[i] - now[i]).abs() > 1e-4)
}

/// Settings ▸ AUDIO: once a volume slider rests after a change, a sample of its category plays at the new
/// level (the hub spec's proposal), while a Settings screen is open.
fn preview_volume(
    mut sfx: Sfx,
    time: Res<Time>,
    settings: Res<Settings>,
    screens: Res<Screens>,
    mut last: Local<Option<[f32; 7]>>,
    mut pending: Local<Option<(usize, f32)>>,
) {
    let now = sliders(&settings.audio);
    let t = time.elapsed_secs();
    if let Some(before) = last.replace(now)
        && let Some(i) = changed_slider(&before, &now)
    {
        *pending = Some((i, t));
    }
    let Some((i, since)) = *pending else { return };
    if t - since < sfx.data().ui.preview_rest_s {
        return;
    }
    *pending = None;
    let open = screens.iter().any(|s| matches!(s, Screen::Settings(_)));
    if let (true, Some(id)) = (open, sfx.data().ui.previews[i].clone()) {
        sfx.play(Play::new(&id));
    }
}

// ---------------------------------------------------------------------------------------------- ambience

/// The map's ambience loop while in a match.
fn ambience(
    mut sfx: Sfx,
    state: Res<State<AppState>>,
    level: Option<Res<CurrentLevel>>,
    voices: Query<(), With<Voice>>,
    mut playing: Local<Option<(String, Entity)>>,
) {
    let want = match (state.get(), &level) {
        (AppState::InGame, Some(l)) => sfx.data().ambience.get(&l.name.to_ascii_lowercase()).cloned(),
        _ => None,
    };
    let current = playing.as_ref().filter(|(_, e)| voices.contains(*e)).map(|(id, _)| id.clone());
    if current == want {
        return;
    }
    if let Some((_, e)) = playing.take() {
        sfx.stop(Some(e));
    }
    if let Some(id) = want
        && let Some(e) = sfx.play(Play::new(&id))
    {
        *playing = Some((id, e));
    }
}

// ---------------------------------------------------------------------------------------------- demo

fn demo_is_dry_fire(cli: Res<Cli>) -> bool {
    cli.host.is_some() && matches!(cli.demo_ui.as_deref(), Some("dry-fire" | "dry-fire-sprint"))
}

/// `--host ... --bot --demo-ui dry-fire`: a second into the match, and then at most every 5 s, empty the
/// magazine in the host's own gun once it has fired from it, so the bot's next trigger pulls click (once each)
/// until its reload tap swaps magazines. A test of the dry click and the reload sounds. `dry-fire-sprint` does
/// the same while the bot holds sprint and only taps the trigger (`client::bot_controls`): quick pulls on the
/// run, the gun still coming up.
fn demo_dry_fire(
    time: Res<Time>,
    mut me: Query<(&mut PlayerWeapon, &PlayerLoadout), With<Controlled>>,
    mut entered: Local<Option<f32>>,
    mut last: Local<Option<f32>>,
    mut pulled: Local<bool>,
) {
    // Each trigger pull in the log, with whether the gun was still coming up from a sprint or busy (a reload
    // takes no pull, so it does not click) (a test log only).
    for (w, _) in &me {
        let held = w.0.prev_buttons.held(Buttons::FIRE);
        if held && !*pulled {
            let gun = match (w.0.is_ready(), w.0.lowered()) {
                (false, _) => "busy: reloading, equipping or checking the magazine",
                (true, true) => "still coming up",
                (true, false) => "up",
            };
            let mag = if w.0.mag() == 0 { "empty" } else { "loaded" };
            info!("demo: trigger pulled (gun {gun}, magazine {mag})");
        }
        *pulled = held;
    }
    let t = time.elapsed_secs();
    let since = t - *entered.get_or_insert(t);
    if since < 1.0 || last.is_some_and(|l| t - l < 5.0) {
        return;
    }
    for (mut w, lo) in &mut me {
        let rounds = w.0.mag();
        if w.0.is_ready() && rounds > 0 && rounds < lo.0.held(&w.0).mag_capacity {
            let slot = w.0.loaded as usize;
            w.0.rounds[slot] = 0;
            *last = Some(t);
            info!("demo: emptied the magazine in the gun (slot {})", slot + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use spatial::Ears;
    use vetf_sim::GameData;
    use vetf_sim::data::AmmoChoice;
    use vetf_sim::input::InputFrame;
    use vetf_sim::level::Level;
    use vetf_sim::movement::collision::{Brush, BrushKind};
    use vetf_sim::weapon::{MagEstimate, WeaponEnv, WeaponLoadout};

    fn data() -> &'static SoundData {
        SoundData::embedded()
    }

    /// The game data, parsed once for all tests.
    fn game() -> &'static GameData {
        static GAME: OnceLock<GameData> = OnceLock::new();
        GAME.get_or_init(GameData::embedded)
    }

    /// The ids the game plays and the H3 batch generates (`assets/audio/h3_test/<category>/<name>_<n>.ogg`).
    const IDS: [&str; 34] = [
        "weapons/mako_shot",
        "weapons/warden_shot",
        "weapons/skink_shot",
        "weapons/shot_distant",
        "weapons/dry_fire",
        "weapons/mag_out",
        "weapons/mag_in",
        "weapons/bolt_cycle",
        "weapons/fire_mode",
        "weapons/mag_check",
        "weapons/equip",
        "movement/step_concrete",
        "movement/step_grass",
        "movement/step_gravel",
        "movement/step_wood",
        "movement/jump",
        "movement/land",
        "movement/slide",
        "movement/jetpack",
        "movement/zipline",
        "combat/hit_flesh",
        "combat/hit_head",
        "combat/shield_hit",
        "combat/shield_break",
        "combat/kill",
        "combat/damage_taken",
        "items/heal",
        "ui/click",
        "ui/hover",
        "ui/confirm",
        "ui/back",
        "ambient/showhome_loop",
        "ambient/range_loop",
        // AUDIO > LOW-MAG CUE (it borrows the dry click's file)
        "weapons/low_mag_click",
    ];

    #[test]
    fn the_data_file_parses_and_every_id_and_file_exists() {
        let d = data();
        assert!(d.problems().is_empty(), "{:?}", d.problems());
        let audio = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio");
        for id in IDS {
            assert!(d.sounds.contains_key(id), "sounds.ron has \"{id}\"");
        }
        // The low-mag click plays the dry click's own files (a real dry click dropped in changes both).
        assert_eq!(d.sounds[cue::LOW_MAG].files, d.sounds[cue::DRY_FIRE].files, "the low-mag cue mirrors dry fire");
        let dry: HashSet<&str> = d.sounds[cue::DRY_FIRE].files.iter().map(String::as_str).collect();
        for (id, s) in &d.sounds {
            assert!((1..=3).contains(&s.files.len()), "{id}: one to three variations, not {}", s.files.len());
            for f in &s.files {
                assert!(f.ends_with(".ogg"), "{id}: {f} is OGG Vorbis like the rest");
                assert!(audio.join(f).is_file(), "{id}: game/assets/audio/{f} exists");
                // `<id>.ogg` or `<id>_<n>.ogg`, so a real sound goes in under the id's own name (the low-mag
                // click plays the dry fire's files).
                let stem = f.trim_end_matches(".ogg");
                let named = stem == id
                    || stem
                        .strip_prefix(id.as_str())
                        .and_then(|r| r.strip_prefix('_'))
                        .is_some_and(|n| n.parse::<u8>().is_ok());
                assert!(named || (id == cue::LOW_MAG && dry.contains(f.as_str())), "{id}: {f} is named after it");
            }
        }
        for gun in &GameData::embedded().weapons.weapons {
            assert!(d.weapons.contains_key(&gun.id), "{} has shot sounds", gun.id);
        }
        assert_eq!(d.weapon("vk50_warden").bolt.as_deref(), Some("weapons/bolt_cycle"));
        assert_eq!(d.weapon("nope").shot, "weapons/mako_shot", "a gun without a row uses the default");
        for map in ["showhome", "range"] {
            assert!(vetf_maps::by_name(map).is_some(), "{map} is a map");
            assert!(d.ambience.contains_key(map), "{map} has ambience");
        }
        // Loops loop, own and hit sounds are not spatial, other players' gunshots are and have a far variant.
        for id in [cue::JETPACK, cue::ZIPLINE, "ambient/showhome_loop", "ambient/range_loop"] {
            assert!(d.sounds[id].looped, "{id} loops");
        }
        for id in [cue::HIT_FLESH, cue::KILL, cue::DAMAGE_TAKEN, cue::UI_CLICK, cue::LOW_MAG, cue::ANNOUNCER_ASSIST] {
            assert!(!d.sounds[id].spatial(), "{id}");
        }
        for gun in d.weapons.values() {
            let s = &d.sounds[&gun.shot];
            assert!(s.spatial() && s.far.is_some(), "{} is heard from the shooter and has a distant layer", gun.shot);
        }
        // a rifle's distant layer is its own tail (made from its own shot: make_distant_tails.py)
        for gun in ["mako", "warden", "skink", "hornet", "heron", "bison"] {
            let far = d.sounds[&format!("weapons/{gun}_shot")].far.clone().unwrap();
            assert_eq!(far.sound, format!("weapons/{gun}_tail"));
            let (shot, tail) = (&d.sounds[&format!("weapons/{gun}_shot")], &d.sounds[&far.sound]);
            assert_eq!((tail.class.as_str(), tail.files.len()), (shot.class.as_str(), shot.files.len()), "{gun}");
        }
        assert!(d.sounds[cue::DRY_FIRE].spatial(), "other players' dry clicks are heard nearby");
        for id in [&d.bullets.crack, &d.bullets.impact] {
            assert!(d.sounds[id].spatial(), "{id}");
        }
    }

    /// A sound file decoded (lewton, the decoder Bevy's audio plays OGG Vorbis with): mono samples in -1..1 and
    /// the sample rate.
    fn decode(file: &str) -> (Vec<f32>, f32) {
        let (x, rate, _) = decode_with_length(file);
        (x, rate)
    }

    /// [`decode`], and the stream's own length in samples (its last granule position): the decoder can hand out a
    /// few ms of the last block's padding past it.
    fn decode_with_length(file: &str) -> (Vec<f32>, f32, usize) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio").join(file);
        let f = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut ogg = lewton::inside_ogg::OggStreamReader::new(std::io::BufReader::new(f))
            .unwrap_or_else(|e| panic!("{file} is OGG Vorbis (a Git LFS pointer?): {e}"));
        let ch = ogg.ident_hdr.audio_channels.max(1) as usize;
        let rate = ogg.ident_hdr.audio_sample_rate as f32;
        let mut out = Vec::new();
        while let Some(p) = ogg.read_dec_packet_itl().expect("decodes") {
            out.extend(p.chunks(ch).map(|c| c.iter().map(|v| *v as f32 / 32768.0).sum::<f32>() / ch as f32));
        }
        let len = ogg.get_last_absgp().map_or(out.len(), |g| g as usize);
        (out, rate, len)
    }

    /// RMS level (dBFS) of `x[from..to]`.
    fn rms_db(x: &[f32]) -> f32 {
        let ms = x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32;
        10.0 * ms.max(1e-12).log10()
    }

    /// The bolt is worked `bolt_delay_s` after the shot and its sound ends exactly as the gun can fire again
    /// (user: "when it is done you should be able to shoot again so should be as long as the time between
    /// bullets"): delay + length = the simulation's cycle (weapons.ron bolt_cycle_s, in whole ticks) within a few
    /// ms, at the sound's pitch and with no pitch jitter to stretch it. Its last loud click (the bolt locking) is
    /// at the very end, so "ready" is heard on the tick the next shot can go. A pump (round 5, the Bison) is worked
    /// at the simulation's own `pump.delay_s` and is over by the time the next shot can go (a quick rack).
    #[test]
    fn the_bolt_sound_ends_as_the_gun_can_fire_again() {
        let (d, g) = (data(), game());
        let mut bolt_guns = 0;
        for (id, ws) in &d.weapons {
            let spec = g.weapon(id).unwrap_or_else(|| panic!("{id} is a gun"));
            let (bolt, bolt_delay_s, pump) = match (&ws.bolt, &ws.pump) {
                (Some(bolt), _) => (bolt, ws.bolt_delay_s, false),
                (None, Some(pump)) => (pump, spec.pump.expect("a pump sound on a pump gun").delay_s, true),
                (None, None) => continue,
            };
            bolt_guns += 1;
            let hz = g.net.tick_hz as f32;
            let cycle = vetf_sim::weapon::fire_interval_ticks(spec, g.net.tick_hz, false) as f32 / hz;
            assert_eq!(
                cycle,
                vetf_sim::weapon::fire_interval_ticks(spec, g.net.tick_hz, true) as f32 / hz,
                "{id}: a bolt cycles as fast aimed"
            );
            let s = &d.sounds[bolt];
            assert_eq!(s.pitch_jitter, 0.0, "{bolt}: a jitter would stretch it off the cycle");
            assert!(!s.looped);
            assert!(bolt_delay_s > 0.0 && bolt_delay_s < cycle, "{id}: the bolt is worked inside the cycle");
            for f in &s.files {
                let (x, rate, samples) = decode_with_length(f);
                assert!(
                    x.len() >= samples && x.len() - samples < (rate * 0.02) as usize,
                    "{f}: at most padding past it"
                );
                let x = &x[..samples];
                let len = samples as f32 / rate / s.pitch;
                let end = bolt_delay_s + len;
                let fits = if pump { end <= cycle + 0.005 } else { (end - cycle).abs() <= 0.005 };
                assert!(fits, "{id}: {f} ends {end:.3} s after the shot, the cycle is {cycle} s");
                if pump {
                    continue;
                }
                // The lock click: the last 5 ms window within 12 dB of the loudest is in the last 0.1 s.
                let w = (rate * 0.005) as usize;
                let levels: Vec<f32> = x.chunks(w).map(rms_db).collect();
                let top = levels.iter().copied().fold(f32::MIN, f32::max);
                let last = levels.iter().rposition(|l| *l > top - 12.0).unwrap();
                let at = (last * w) as f32 / rate / s.pitch;
                assert!(len - at <= 0.1, "{f}: the last click is {:.3} s before the end", len - at);
            }
        }
        assert!(bolt_guns > 1, "the Warden works its bolt, the Bison its pump");
    }

    /// The loudest 30 ms of a sound (dBFS RMS) as it plays, at its data volume.
    fn played_level_db(id: &str) -> f32 {
        let s = &data().sounds[id];
        s.files
            .iter()
            .map(|f| {
                let (x, rate) = decode(f);
                let w = ((rate * 0.03) as usize).min(x.len());
                (0..=x.len() - w).step_by(48).map(|i| rms_db(&x[i..i + w])).fold(f32::MIN, f32::max)
            })
            .fold(f32::MAX, f32::min)
            + 20.0 * s.volume.log10()
    }

    /// The empty click is loud and crisp (user: "the clicking because of no bullets can be really hard"): a short,
    /// dense click near full scale with a hard attack, that plays clearly louder than any other handling sound
    /// of the gun.
    #[test]
    fn the_dry_click_is_loud_and_crisp() {
        let d = data();
        let dry = &d.sounds[cue::DRY_FIRE];
        assert!(d.falloff_of(dry).unwrap().max_m >= 8.0, "others hear it nearby");
        for f in &dry.files {
            let (x, rate) = decode(f);
            let len = x.len() as f32 / rate;
            assert!(len <= 0.2, "{f}: a click, not {len:.2} s");
            let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(20.0 * peak.log10() >= -1.5, "{f}: near full scale ({:.1} dBFS)", 20.0 * peak.log10());
            let at = x.iter().position(|v| v.abs() >= peak * 0.9).unwrap() as f32 / rate;
            assert!(at <= 0.02, "{f}: hard attack (peak {at:.3} s in)");
            // Dense, not a thin tick: its first 30 ms are within 14 dB of the peak.
            let body = rms_db(&x[..(rate * 0.03) as usize]);
            assert!(body >= 20.0 * peak.log10() - 14.0, "{f}: loud body ({body:.1} dBFS)");
        }
        let click = played_level_db(cue::DRY_FIRE);
        for id in [cue::MAG_OUT, cue::MAG_IN, cue::FIRE_MODE, cue::MAG_CHECK, cue::EQUIP] {
            let other = played_level_db(id);
            assert!(click >= other + 3.0, "the dry click ({click:.1} dB) is clearly louder than {id} ({other:.1} dB)");
        }
        // The low-mag cue borrows the file, much quieter and higher.
        let low = &d.sounds[cue::LOW_MAG];
        assert!(low.volume < 0.25 * dry.volume && low.pitch > 1.0);
    }

    #[test]
    fn a_broken_data_file_reports_its_problems() {
        let mut d = data().clone();
        d.sounds.remove(cue::KILL);
        d.weapons.get_mut("ar7_mako").unwrap().shot = "weapons/laser".into();
        d.sounds.get_mut(cue::HEAL).unwrap().files.clear();
        d.sounds.get_mut("weapons/shot_distant").unwrap().far =
            Some(FarSound { sound: "weapons/mako_shot".into(), from_m: 10.0, full_m: 20.0 });
        d.sounds.get_mut(cue::SLIDE).unwrap().class = "skating".into();
        d.falloff.get_mut("step").unwrap().max_m = 1.0;
        // real dry clicks dropped in without the low-mag cue following
        d.sounds.get_mut(cue::DRY_FIRE).unwrap().files = vec!["weapons/dry_fire_1.ogg".into()];
        d.low_mag_cue.to_frac = 1.5;
        let p = d.problems();
        assert!(p.iter().any(|s| s.contains("must list the same files")), "{p:?}");
        assert!(p.iter().any(|s| s.contains("low_mag_cue")), "{p:?}");
        assert!(p.iter().any(|s| s.contains("combat/kill")), "{p:?}");
        assert!(p.iter().any(|s| s.contains("weapons/laser")), "{p:?}");
        assert!(p.iter().any(|s| s.contains("items/heal") && s.contains("no files")), "{p:?}");
        assert!(p.iter().any(|s| s.contains("has a far sound itself")), "far sounds never chain: {p:?}");
        assert!(p.iter().any(|s| s.contains("no falloff class \"skating\"")), "{p:?}");
        assert!(p.iter().any(|s| s.contains("falloff \"step\"")), "{p:?}");
        assert!(ron::from_str::<SoundData>("(sounds: {})").is_err(), "a partial file falls back to the built-in");
    }

    fn env(sprinting: bool) -> WeaponEnv {
        WeaponEnv {
            mode: MoveMode::Ground,
            sprinting,
            crouched: false,
            speed_frac: if sprinting { 1.5 } else { 0.0 },
            broken_arms: false,
            hands_busy: false,
            raise: false,
        }
    }

    /// A trigger script step: for this many ticks, FIRE held or not, sprinting or not, and reload tapped on its
    /// first tick.
    type Step = (u32, bool, bool, bool);

    /// What a trigger script did: shots, the simulation's dry pulls, and the dry clicks as the shooter hears them
    /// (each tick's events) and as everyone else does (the shooter's state, looked at every `every` ticks).
    #[derive(Debug, Default, Clone, Copy, PartialEq)]
    struct Pulls {
        shots: u32,
        sim_dry: u32,
        own: u32,
        theirs: u32,
    }

    /// Play a trigger script on a gun in a fire mode, its magazines holding `rounds` and the gun up and ready.
    fn play(gun: &str, mode: FireMode, rounds: &[u16], script: &[Step], every: u32) -> Pulls {
        let d = game();
        let lo = WeaponLoadout::resolve(d, gun, &vec![AmmoChoice::STANDARD; rounds.len()], &[]).unwrap();
        let mut ws = WeaponState::new(d, &lo);
        ws.action = WeaponAction::Ready;
        ws.fire_mode = mode;
        ws.rounds = rounds.to_vec();
        let (mut own, mut theirs) = (DryFire::seen(TriggerTick::of(&ws)), DryFire::seen(TriggerTick::of(&ws)));
        let mut seen_seq = ws.shot_seq;
        let mut out = Pulls::default();
        let mut tick = 0;
        for &(n, fire, sprinting, reload) in script {
            for i in 0..n {
                let mut b = if fire { Buttons::FIRE } else { 0 };
                if reload && i == 0 {
                    b |= Buttons::RELOAD;
                }
                let ev = ws.step(d, &lo, &InputFrame { buttons: Buttons(b), ..Default::default() }, &env(sprinting));
                out.shots += ev.shot.is_some() as u32;
                out.sim_dry += ev.dry_fire as u32;
                out.own += own.local(&ev, TriggerTick::of(&ws)) as u32;
                tick += 1;
                if tick % every == 0 {
                    out.theirs += theirs.remote(TriggerTick::of(&ws), ws.shot_seq != seen_seq, false) as u32;
                    seen_seq = ws.shot_seq;
                }
            }
        }
        out
    }

    /// Every gun in every fire mode it has.
    fn guns_and_modes() -> Vec<(String, FireMode, u16)> {
        let d = game();
        let mut out = Vec::new();
        for gun in &d.weapons.weapons {
            let lo = WeaponLoadout::resolve(d, &gun.id, &[AmmoChoice::STANDARD], &[]).unwrap();
            for mode in &gun.fire_modes {
                out.push((gun.id.clone(), *mode, lo.mag_capacity));
            }
        }
        out
    }

    /// Pull the trigger on every gun until it is empty and on, standing and on the run: each pull of an empty
    /// gun clicks once, however long FIRE is held, and a gun with rounds never clicks.
    #[test]
    fn an_empty_gun_clicks_once_per_trigger_pull() {
        for env in [env(false), env(true)] {
            empty_gun_pulls(game(), &env);
        }
    }

    fn empty_gun_pulls(d: &GameData, env: &WeaponEnv) {
        for gun in &d.weapons.weapons {
            let lo = WeaponLoadout::resolve(d, &gun.id, &[AmmoChoice::STANDARD], &[]).unwrap();
            let mut ws = WeaponState::new(d, &lo);
            ws.action = WeaponAction::Ready;
            let mut dry = DryFire::default();
            let mut tick = |ws: &mut WeaponState, fire: bool| {
                let b = if fire { Buttons::FIRE } else { 0 };
                let ev = ws.step(d, &lo, &InputFrame { buttons: Buttons(b), ..Default::default() }, env);
                let click = dry.local(&ev, TriggerTick::of(ws));
                (ev.shot.is_some(), click)
            };
            // Each pull: FIRE held for 2 s, then let go for half a second. Count shots and clicks per pull.
            let mut pulls = Vec::new();
            for _ in 0..(lo.mag_capacity as usize + 10) {
                let (mut shots, mut clicks) = (0, 0);
                for _ in 0..120 {
                    let (s, c) = tick(&mut ws, true);
                    shots += s as u32;
                    clicks += c as u32;
                }
                for _ in 0..30 {
                    let (s, c) = tick(&mut ws, false);
                    assert!(!s && !c, "{}: nothing with the trigger let go", gun.id);
                }
                pulls.push((shots, clicks));
                if pulls.iter().filter(|p| p.1 > 0).count() >= 3 {
                    break;
                }
            }
            let total: u32 = pulls.iter().map(|p| p.0).sum();
            assert_eq!(total, lo.mag_capacity as u32, "{}: the magazine empties ({pulls:?})", gun.id);
            let first_dry = pulls.iter().position(|p| p.1 > 0).unwrap();
            for (i, &(shots, clicks)) in pulls.iter().enumerate() {
                assert!(clicks <= 1, "{}: pull {i} clicked {clicks} times", gun.id);
                if i > first_dry {
                    assert_eq!((shots, clicks), (0, 1), "{}: an empty pull clicks once", gun.id);
                }
            }
            // An automatic that runs dry with FIRE held clicks on that same pull, once.
            if gun.fire_modes.first() == Some(&FireMode::Auto) {
                let mut ws = WeaponState::new(d, &lo);
                ws.action = WeaponAction::Ready;
                let mut dry = DryFire::default();
                let (mut shots, mut clicks) = (0, 0);
                // Long enough for a beam's vents too (it overheats twice in a cell, new guns).
                for _ in 0..(lo.mag_capacity as usize * 10 + 120 + 1200) {
                    let b = InputFrame { buttons: Buttons(Buttons::FIRE), ..Default::default() };
                    let ev = ws.step(d, &lo, &b, env);
                    shots += ev.shot.is_some() as u16;
                    clicks += dry.local(&ev, TriggerTick::of(&ws)) as u16;
                }
                assert_eq!((shots, clicks), (lo.mag_capacity, 1), "{}: held through the last round", gun.id);
            }
        }
    }

    #[test]
    fn the_dry_fire_latch_and_other_players_triggers() {
        let mut dry = DryFire::default();
        // a semi-automatic pressed three times: three clicks; held: one
        let press = WeaponEvents { dry_fire: true, ..Default::default() };
        let empty = TriggerTick { held: true, auto: false, empty: true, takes_pull: true, empty_ready: true };
        let held = empty;
        let up = TriggerTick { held: false, ..empty };
        let mut clicks = 0;
        for _ in 0..3 {
            clicks += dry.local(&press, held) as u32;
            for _ in 0..10 {
                clicks += dry.local(&WeaponEvents::default(), held) as u32;
            }
            clicks += dry.local(&WeaponEvents::default(), up) as u32;
        }
        assert_eq!(clicks, 3);
        // a semi-automatic held on after its last shot does not click by itself: only a press tries to fire
        let mut dry = DryFire::default();
        assert!(!(0..60).any(|_| dry.local(&WeaponEvents::default(), held)));
        // the simulation's dry pull clicks whatever the trigger does by then (a tap on the run, let go before
        // the gun was up), once
        let mut dry = DryFire::default();
        assert!(dry.local(&press, up), "a tap already let go");
        assert!(dry.local(&press, up), "the next tap");
        // an automatic held on into an empty magazine clicks once, and again after a shot (a reload went in and
        // ran dry too)
        let auto = TriggerTick { auto: true, ..held };
        let mut dry = DryFire::default();
        assert!(dry.local(&WeaponEvents::default(), auto));
        assert!(!(0..30).any(|_| dry.local(&WeaponEvents::default(), auto)));
        let fired = vetf_sim::weapon::Shot { seq: 1, ..Default::default() };
        let shot = WeaponEvents { shot: Some(fired), ..Default::default() };
        assert!(!dry.local(&shot, TriggerTick { empty_ready: false, ..auto }));
        assert!(dry.local(&WeaponEvents::default(), auto), "the second dry-out of the same pull");

        // another player's state, seen once a frame: FIRE going down on an empty gun clicks once
        let mut dry = DryFire::default();
        let cooling = TriggerTick { takes_pull: false, empty_ready: false, ..held };
        assert!(!dry.remote(cooling, false, false), "a pull while it cools down or reloads");
        assert!(!dry.remote(held, false, false), "still the same pull");
        assert!(!dry.remote(up, false, false));
        assert!(dry.remote(held, false, false), "a new pull");
        assert!(!dry.remote(held, false, false) && !dry.remote(held, false, false));
        assert!(!dry.remote(up, false, false));
        assert!(!dry.remote(held, true, false), "the pull that fired their last round");
        assert!(!dry.remote(up, false, false));
        assert!(!dry.remote(held, false, true), "an item in hand: the gun is down");
        assert!(!dry.remote(up, false, false));
        let coming_up = TriggerTick { empty_ready: false, ..held };
        assert!(dry.remote(coming_up, false, false), "the gun still coming up from a sprint");
        // first sight of a player already holding FIRE: no click until a new pull
        let mut dry = DryFire::seen(held);
        assert!(!dry.remote(held, false, false));

        // The simulation may flag a pull made while the gun is still coming up on that pull's own tick (rather
        // than once the gun is up): one click then, and none when the gun comes up with an automatic's FIRE still
        // held; everyone near hears that pull as it is made too.
        let rising = TriggerTick { auto: true, empty_ready: false, ..held };
        let raised = TriggerTick { auto: true, ..held };
        let mut dry = DryFire::default();
        assert!(dry.local(&press, rising), "the pull, the gun still coming up");
        assert!(!(0..20).any(|_| dry.local(&WeaponEvents::default(), rising)));
        assert!(!(0..20).any(|_| dry.local(&WeaponEvents::default(), raised)), "the gun up, the same pull");
        assert!(!dry.local(&WeaponEvents::default(), TriggerTick { held: false, ..raised }));
        assert!(dry.local(&press, rising), "the next pull");
        let mut theirs = DryFire::default();
        assert!(!theirs.remote(TriggerTick { held: false, ..rising }, false, false));
        assert!(theirs.remote(rising, false, false), "their pull, the gun still coming up");
        assert!(!(0..20).any(|_| theirs.remote(raised, false, false)), "the gun up, the same pull");
    }

    /// The finding of the review of round 1: a quick trigger tap while running, the gun still down from the
    /// sprint and the magazine empty, clicked for nobody (the simulation flagged the dry pull once the gun was up,
    /// by when the tap was over). Every gun, every mode, taps of one tick up to half a second: one click each, for
    /// the shooter and for everyone near them, whether the simulation flags the pull then or on the pull itself.
    #[test]
    fn a_quick_pull_on_the_run_clicks_once() {
        for (gun, mode, cap) in guns_and_modes() {
            for tap in [1, 2, 3, 6, 9, 15, 20, 30] {
                // sprinting with the gun down, then five taps a second apart, sprinting on
                let mut script = vec![(30, false, true, false)];
                for _ in 0..5 {
                    script.extend([(tap, true, true, false), (60, false, true, false)]);
                }
                let p = play(&gun, mode, &[0, cap], &script, 1);
                assert_eq!((p.shots, p.own, p.theirs), (0, 5, 5), "{gun} {mode:?}: taps of {tap} ticks ({p:?})");
                assert_eq!(p.sim_dry, 5, "{gun} {mode:?}: the simulation pulls five times");
                if tap >= 2 {
                    // a client sees the state 30 times a second: taps of two ticks or more are seen
                    let p = play(&gun, mode, &[0, cap], &script, 2);
                    assert_eq!(p.theirs, 5, "{gun} {mode:?}: taps of {tap} ticks at 30 Hz ({p:?})");
                }
            }
        }
    }

    /// Other players hear a dry click exactly when the shooter does: no phantom click when a semi-automatic is
    /// held on after its last round (that told enemies the magazine had just run dry), and the same clicks for
    /// pulls of every length, standing or running, and for an automatic held through a reload.
    #[test]
    fn others_hear_the_dry_clicks_the_shooter_hears() {
        for (gun, mode, cap) in guns_and_modes() {
            for every in [1, 2] {
                for sprinting in [false, true] {
                    // the last round, FIRE held on for a while
                    for hold in [2, 3, 4, 6, 8, 10, 15, 20, 40, 90] {
                        let script = [(hold, true, sprinting, false), (90, false, sprinting, false)];
                        let p = play(&gun, mode, &[1, cap], &script, every);
                        assert_eq!(p.shots, 1, "{gun} {mode:?}");
                        // Seen less often (a client), a click on the very last tick of a hold can be missed.
                        let heard = if every == 1 { p.own == p.theirs } else { p.theirs <= p.own };
                        assert!(heard, "{gun} {mode:?}: last round held {hold} ticks, every {every} ({p:?})");
                        if mode != FireMode::Auto {
                            assert_eq!(p.own, 0, "{gun} {mode:?}: a held semi does not click by itself");
                        }
                    }
                    // empty pulls of every length
                    for hold in [2, 3, 5, 8, 12, 20, 60] {
                        let mut script = vec![];
                        for _ in 0..4 {
                            script.extend([(hold, true, sprinting, false), (40, false, sprinting, false)]);
                        }
                        let p = play(&gun, mode, &[0, cap], &script, every);
                        assert_eq!((p.own, p.theirs), (4, 4), "{gun} {mode:?}: pulls of {hold} ticks ({p:?})");
                    }
                }
            }
            // an automatic held through a reload runs dry twice: two clicks, for everyone
            if mode == FireMode::Auto {
                let script = [(30, true, false, false), (800, true, false, true), (30, false, false, false)];
                let p = play(&gun, mode, &[2, 2], &script, 1);
                assert_eq!((p.shots, p.own, p.theirs), (4, 2, 2), "{gun}: held through a reload ({p:?})");
            }
        }
    }

    /// The last round, then a sprint lowers the gun before its bolt cycle is over, then one quick pull on the
    /// run. Late in the cycle, when the raise outlasts what is left of it, the simulation takes the pull and it
    /// clicks for the shooter and for everyone near. Earlier the pull is dropped, as it is standing still (the
    /// sim lane's rule), so nobody else hears it.
    #[test]
    fn a_pull_on_the_run_late_in_a_bolt_cycle_clicks_for_everyone() {
        let d = game();
        let mut tried = 0;
        for (gun, mode, _) in guns_and_modes() {
            for late in [true, false] {
                let lo = WeaponLoadout::resolve(d, &gun, &[AmmoChoice::STANDARD], &[]).unwrap();
                let mut ws = WeaponState::new(d, &lo);
                ws.action = WeaponAction::Ready;
                ws.fire_mode = mode;
                ws.rounds = vec![1];
                let (mut own, mut theirs) = (DryFire::seen(TriggerTick::of(&ws)), DryFire::seen(TriggerTick::of(&ws)));
                let mut seen_seq = ws.shot_seq;
                let (mut shots, mut heard_own, mut heard_theirs, mut pulled) = (0, 0, 0, false);
                for _ in 0..240 {
                    // In the coming tick the cooldown and the raise each count down one, so the simulation
                    // compares them as they are now.
                    let when = if late { ws.cooldown <= ws.sprint_lock } else { ws.cooldown > ws.sprint_lock + 5 };
                    let pull = !pulled && ws.shot_seq > 0 && ws.lowered() && ws.cooldown > 0 && when;
                    pulled |= pull;
                    let fire = ws.shot_seq == 0 || pull;
                    let b = if fire { Buttons::FIRE } else { 0 };
                    let input = InputFrame { buttons: Buttons(b), ..Default::default() };
                    let ev = ws.step(d, &lo, &input, &env(true));
                    shots += ev.shot.is_some() as u32;
                    heard_own += own.local(&ev, TriggerTick::of(&ws)) as u32;
                    heard_theirs += theirs.remote(TriggerTick::of(&ws), ws.shot_seq != seen_seq, false) as u32;
                    seen_seq = ws.shot_seq;
                }
                assert_eq!(shots, 1, "{gun} {mode:?}");
                if !pulled {
                    // A gun that cycles faster than it is lowered never meets this case.
                    continue;
                }
                tried += 1;
                if late {
                    assert_eq!((heard_own, heard_theirs), (1, 1), "{gun} {mode:?}: a pull late in the cycle");
                } else {
                    // (The shooter's own click follows the simulation, which drops this pull from the sim
                    // lane's change on.)
                    assert_eq!(heard_theirs, 0, "{gun} {mode:?}: a pull early in the cycle is dropped");
                }
            }
        }
        assert!(tried >= 2, "the Warden's bolt cycle outlasts the time its gun stays up after a shot");
    }

    #[test]
    fn footstep_surfaces_follow_the_floor_look() {
        assert_eq!(surface_of(Look::Ground), Surface::Grass);
        assert_eq!(surface_of(Look::Gravel), Surface::Gravel);
        assert_eq!(surface_of(Look::Floor), Surface::Wood);
        for l in [Look::Paving, Look::Asphalt, Look::Concrete, Look::Metal, Look::Roof] {
            assert_eq!(surface_of(l), Surface::Concrete, "{l:?}");
        }
        assert_eq!(data().step(Surface::Wood), "movement/step_wood");
        // A gravel patch on grass, a floor slab above, a ramp and an invisible clip over everything.
        let mut w = CollisionWorld::default();
        let cube = |a: Vec3, b: Vec3, look| Brush::cuboid(a, b, BrushKind::Solid).with_look(look);
        w.push(cube(Vec3::new(-10.0, -1.0, -10.0), Vec3::new(10.0, 0.0, 10.0), Look::Ground));
        w.push(cube(Vec3::new(2.0, -0.5, 2.0), Vec3::new(4.0, 0.0, 4.0), Look::Gravel));
        w.push(cube(Vec3::new(-4.0, 2.7, -4.0), Vec3::new(-2.0, 3.0, -2.0), Look::Floor));
        w.push(
            Brush::ramp(Vec3::new(5.0, 0.0, -4.0), Vec3::new(8.0, 1.5, -2.0), Vec3::X, BrushKind::Solid)
                .with_look(Look::Paving),
        );
        w.push(Brush::cuboid(Vec3::new(-20.0, 0.0, -20.0), Vec3::new(20.0, 5.0, 20.0), BrushKind::PlayerClip));
        assert_eq!(look_under(&w, Vec3::new(0.0, 0.0, 0.0)), Some(Look::Ground));
        assert_eq!(look_under(&w, Vec3::new(3.0, 0.002, 3.0)), Some(Look::Gravel), "the patch, not the ground");
        assert_eq!(look_under(&w, Vec3::new(-3.0, 3.0, -3.0)), Some(Look::Floor), "upstairs");
        assert_eq!(look_under(&w, Vec3::new(-3.0, 0.0, -3.0)), Some(Look::Ground), "under the slab");
        // halfway up the ramp (it rises toward +X from 0 to 1.5 m)
        assert_eq!(look_under(&w, Vec3::new(6.5, 0.75, -3.0)), Some(Look::Paving));
        assert_eq!(look_under(&w, Vec3::new(50.0, 0.0, 0.0)), None, "off the map");
    }

    /// Steps come from the speed over the ground: walking and crouching (also with the lightest shield) are
    /// silent, running at any weight, backwards or aiming is heard, and faster is louder and quicker.
    #[test]
    fn footsteps_follow_the_ground_speed() {
        let f = &data().footsteps;
        let g = GameData::embedded();
        let s = &g.movement.speed;
        let fx = |w| g.armor.effects(w).move_mult;
        use vetf_sim::data::WeightClass as W;
        let (lightest, heaviest) = (fx(W::None).max(fx(W::Light)), fx(W::Heavy).min(fx(W::Medium)));
        let slowest_gun = g.weapons.weapons.iter().map(|w| w.move_mult_held).fold(1.0, f32::min);
        for quiet in [s.walk * lightest, s.crouch * lightest, 0.0, 0.5] {
            assert_eq!(f.cadence_hz(quiet), 0.0, "{quiet} m/s is silent");
        }
        let slow_run = s.jog * heaviest * s.backpedal_mult * slowest_gun;
        assert!(f.cadence_hz(slow_run) > 0.0, "a heavy tank running backwards ({slow_run} m/s) is heard");
        let (jog, sprint) = (f.cadence_hz(s.jog), f.cadence_hz(s.sprint));
        assert!(jog < sprint, "{jog} {sprint}");
        assert!((jog - 2.64).abs() < 1e-4 && (sprint - 3.3).abs() < 1e-4, "{jog} {sprint}");
        assert_eq!(f.cadence_hz(40.0), f.cadence_max_hz);
        assert!(f.volume(s.jog) < f.volume(s.sprint), "sprinting is louder");
        assert_eq!(f.volume(f.silent_below_mps), f.quiet_volume);
        assert_eq!(f.volume(40.0), f.loud_volume);
        assert!(f.own_volume < 1.0, "your own steps sit under other players'");
        // two seconds of jogging at 60 fps is five steps, the first after (1 - first_step_phase) of a step
        let mut phase = 0.0;
        step_clock(&mut phase, 0.0, 0.016, f.first_step_phase);
        assert_eq!(phase, f.first_step_phase, "standing still rests the clock");
        let ticks: Vec<usize> =
            (0..120).filter(|_| step_clock(&mut phase, jog, 1.0 / 60.0, f.first_step_phase)).collect();
        assert_eq!(ticks.len(), 5, "{ticks:?}");
        assert_eq!(ticks[0], ((1.0 - f.first_step_phase) / jog * 60.0).ceil() as usize - 1);
    }

    /// A gunshot far away fades into its own distant tail: only the shot up close, both across the crossfade
    /// (at equal power), only the tail far away. The tail is as loud as the shot (no jump in level) and duller,
    /// and far away the SMG is still the lightest gun.
    #[test]
    fn far_shots_fade_into_their_tail() {
        let d = data();
        let mut far_levels = Vec::new();
        let guns = ["skink", "mako", "warden", "hornet", "heron", "bison"].map(|g| format!("weapons/{g}_shot"));
        for gun in guns.iter().map(String::as_str) {
            let far = d.sounds[gun].far.clone().unwrap();
            assert!(20.0 <= far.from_m && far.from_m < far.full_m && far.full_m <= 200.0, "{gun}: {far:?}");
            assert_eq!(far.weights(5.0), (1.0, 0.0), "{gun} up close: the shot alone");
            assert_eq!(far.weights(far.from_m), (1.0, 0.0));
            let (near, tail) = far.weights(far.full_m);
            assert!(near.abs() < 1e-6 && (tail - 1.0).abs() < 1e-6, "{gun} far away: the tail alone");
            for m in (0..400).map(|i| i as f32) {
                let (a, b) = far.weights(m);
                assert!((a * a + b * b - 1.0).abs() < 1e-4, "{gun}: equal power at {m} m");
            }
            let (a, b) = far.weights((far.from_m + far.full_m) / 2.0);
            assert!(a > 0.5 && b > 0.5, "{gun}: both in the middle");
            // the files: as loud as the shot, and duller
            let (shot, tail) = (played_level_db(gun), played_level_db(&far.sound));
            assert!((shot - tail).abs() < 1.5, "{gun}: shot {shot:.1} dB, tail {tail:.1} dB");
            // highs: the first difference's level against the sound's own
            let highs = |id: &str| {
                let (x, _) = decode(&d.sounds[id].files[0]);
                let hp: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
                rms_db(&hp) - rms_db(&x)
            };
            assert!(highs(&far.sound) < highs(gun) - 6.0, "{gun}: the tail has lost its highs");
            far_levels.push(tail + spatial::to_db(d.falloff_of(&d.sounds[&far.sound]).unwrap().gain(150.0)));
        }
        // the SMGs (the Skink, the Hornet) are lighter far away than the rifles (the Mako, the Warden)
        for smg in [0, 3] {
            assert!(far_levels[smg] < far_levels[1] && far_levels[smg] < far_levels[2], "far away: {far_levels:?}");
        }
        // several shots of another player in one frame: a few play, a counter reset plays none
        let cap = d.max_heard_shots_per_frame;
        assert_eq!(heard_shots(0, cap), 0);
        assert_eq!(heard_shots(1, cap), 1);
        assert_eq!(heard_shots(20, cap), cap);
        assert_eq!(heard_shots(0u32.wrapping_sub(5), cap), 0);
    }

    #[test]
    fn reloads_mag_checks_and_the_bolt() {
        let d = data();
        let (mako, warden) = (d.weapon("ar7_mako"), d.weapon("vk50_warden"));
        use ActionKind as A;
        let (tac, empty) = (A::Reloading(ReloadKind::Tactical), A::Reloading(ReloadKind::Empty));
        assert_eq!(action_cues(A::Ready, tac, mako), [cue::MAG_OUT]);
        assert_eq!(action_cues(tac, tac, mako), Vec::<&str>::new());
        assert_eq!(action_cues(tac, A::Ready, mako), [cue::MAG_IN]);
        assert_eq!(action_cues(empty, A::Ready, mako), [cue::MAG_IN], "the Mako has no bolt to work");
        assert_eq!(action_cues(empty, A::Ready, warden), [cue::MAG_IN, "weapons/bolt_cycle"]);
        assert_eq!(action_cues(tac, A::Ready, warden), [cue::MAG_IN], "a round is still chambered");
        assert_eq!(action_cues(A::Ready, A::MagChecking, mako), [cue::MAG_CHECK]);
        assert_eq!(action_cues(A::MagChecking, A::Ready, mako), Vec::<&str>::new());
        assert_eq!(action_cues(A::Equipping, A::Ready, mako), Vec::<&str>::new());
        // Round 5: the Hornet works its charging handle after a reload from empty; the Bison's tube was heard shell
        // by shell, so its reload ends with nothing more.
        let (hornet, bison) = (d.weapon("hx9_hornet"), d.weapon("bk12_bison"));
        assert_eq!(action_cues(empty, A::Ready, hornet), [cue::MAG_IN, "weapons/hornet_charge"]);
        assert_eq!(action_cues(tac, A::Ready, hornet), [cue::MAG_IN]);
        assert!(reload_done_cues(ReloadKind::Shell, bison).is_empty());
    }

    /// Round 5, the suppressor: every gun a suppressor fits has its own quiet shot, in a class heard at half a
    /// gunshot's distance with no distant tail, well under the loud shot; the gun's parts pick it (`worn`). A T3
    /// compensator plays the loud shot louder; a gun with neither plays it as it is.
    #[test]
    fn a_suppressor_makes_a_quiet_shot_heard_half_as_far() {
        let (d, g) = (data(), game());
        let gunshot = d.falloff_of(&d.sounds["weapons/mako_shot"]).unwrap();
        let mut guns = 0;
        for a in g.attachments.attachments.iter().filter(|a| a.suppressor) {
            for gun in &a.fits {
                guns += 1;
                let ws = d.weapon(gun);
                let quiet = ws.suppressed.as_deref().unwrap_or_else(|| panic!("{gun}: a suppressed shot"));
                let s = &d.sounds[quiet];
                assert!(s.spatial() && s.far.is_none(), "{quiet}: heard from the shooter, no distant tail");
                let f = d.falloff_of(s).unwrap();
                assert!(f.max_m <= gunshot.max_m * 0.5 + 1e-3, "{quiet}: heard half as far ({} m)", f.max_m);
                let (q, l) = (played_level_db(quiet), played_level_db(&ws.shot));
                assert!(q < l - 8.0, "{gun}: suppressed {q:.1} dB, the shot {l:.1} dB");
                let worn = ws.worn(ShotSignature::of([a]));
                assert_eq!((worn.shot.as_str(), worn.loudness), (quiet, 1.0), "{gun}");
            }
        }
        assert!(guns >= 5, "every gun takes a suppressor");
        let mako = d.weapon("ar7_mako");
        let loud = mako.worn(ShotSignature::of([g.attachment("comp_556_t3").unwrap()]));
        assert!(loud.shot == mako.shot && loud.loudness > 1.0, "{loud:?}");
        assert_eq!(mako.worn(ShotSignature::default()), *mako);
    }

    #[test]
    fn shield_tinks_rise_with_the_tier() {
        let t = &data().shield_hit_pitch;
        let p: Vec<f32> = (1..=4).map(|tier| shield_pitch(t, tier)).collect();
        assert_eq!(p[0], 1.0, "T1 at the file's own pitch");
        assert!(p.windows(2).all(|w| w[1] > w[0]), "{p:?}");
        assert_eq!(shield_pitch(t, 0), p[0]);
        assert_eq!(shield_pitch(t, 9), p[3]);
    }

    #[test]
    fn volume_maths() {
        assert_eq!(slider_gain(100.0), 1.0);
        assert_eq!(slider_gain(50.0), 0.25);
        assert_eq!(slider_gain(0.0), 0.0);
        assert_eq!(slider_gain(150.0), 1.0);
        let mut a = crate::settings::Settings::default().audio;
        a.master = 80.0;
        a.weapons = 50.0;
        a.interface = 0.0;
        assert!((master_gain(&a, true) - 0.64).abs() < 1e-6);
        assert_eq!(category_gain(Category::Weapons, &a), 0.25);
        assert_eq!(category_gain(Category::Interface, &a), 0.0);
        assert_eq!(category_gain(Category::Ambient, &a), 1.0, "no ambience slider: master only");
        // PLAY IN BACKGROUND
        a.play_in_background = false;
        assert_eq!(master_gain(&a, false), 0.0, "muted in the background");
        a.play_in_background = true;
        assert!((master_gain(&a, false) - 0.64).abs() < 1e-6);
        // (distance: `spatial::tests::the_distance_curves_per_class`)
        // the sliders in the tab's order, and which one moved
        let s = sliders(&a);
        assert_eq!(s, [80.0, 50.0, a.movement, a.abilities, a.hits, 0.0, a.music]);
        let mut b = s;
        assert_eq!(changed_slider(&s, &b), None);
        b[4] = 12.0;
        assert_eq!(changed_slider(&s, &b), Some(4));
        // each category slider's sample is a sound of that category (MUSIC has none yet), MASTER has one
        let d = data();
        let category = |i: usize| d.ui.previews[i].as_deref().map(|id| d.sounds[id].category);
        let want = [Category::Weapons, Category::Movement, Category::Abilities, Category::Hits, Category::Interface];
        for (i, c) in want.into_iter().enumerate() {
            assert_eq!(category(i + 1), Some(c), "slider {}", i + 1);
        }
        assert!(d.ui.previews[0].is_some() && d.ui.previews[6].is_none());
    }

    #[test]
    fn variations_never_repeat_back_to_back() {
        assert_eq!(pick_variation(1, Some(0), 7), 0);
        assert_eq!(pick_variation(0, None, 7), 0);
        for r in 0..50 {
            for last in 0..3 {
                let i = pick_variation(3, Some(last), r);
                assert!(i < 3 && i != last);
            }
            assert!(pick_variation(3, None, r) < 3);
        }
        let mut v = Voices::default();
        let xs: Vec<f32> = (0..1000).map(|_| v.signed()).collect();
        assert!(xs.iter().all(|x| (-1.0..1.0).contains(x)));
        assert!(xs.iter().any(|x| *x < -0.9) && xs.iter().any(|x| *x > 0.9));
    }

    #[test]
    fn button_presses_pick_click_confirm_or_back() {
        let ui = &data().ui;
        assert_eq!(press_cue("BACK", false, ui), cue::UI_BACK);
        assert_eq!(press_cue("Cancel", true, ui), cue::UI_BACK, "back wins over primary");
        assert_eq!(press_cue("READY", false, ui), cue::UI_CONFIRM);
        assert_eq!(press_cue("START MATCH", false, ui), cue::UI_CONFIRM);
        assert_eq!(press_cue("LOADOUT", true, ui), cue::UI_CONFIRM, "a primary button");
        assert_eq!(press_cue("LOADOUT", false, ui), cue::UI_CLICK);
        assert_eq!(press_cue("NORTH UP", false, ui), cue::UI_CLICK, "whole words only");
        assert_eq!(press_cue("", false, ui), cue::UI_CLICK);
    }

    /// An assist: the short blip and the announcer's line (a placeholder stinger, in the data like the rest).
    #[test]
    fn an_assist_plays_its_blip_and_the_announcer_line() {
        assert_eq!(assist_cues(), [cue::ASSIST, cue::ANNOUNCER_ASSIST]);
        let d = data();
        for id in assist_cues() {
            assert!(d.sounds.contains_key(id), "{id} is in sounds.ron");
        }
    }

    /// Kill streaks: every tier's stinger and voice line (when one is set) is a sound in sounds.ron.
    #[test]
    fn every_streak_sound_is_in_the_data() {
        let d = data();
        let tiers = &game().rules.streaks.tiers;
        assert!(tiers.iter().any(|t| t.stinger.is_some()), "an announced tier has its stinger");
        for t in tiers {
            for id in t.stinger.iter().chain(&t.voice) {
                assert!(d.sounds.contains_key(id.as_str()), "{id} (the {}-kill tier) is in sounds.ron", t.kills);
            }
        }
    }

    #[test]
    fn hits_kills_and_their_settings() {
        let hit = |kind, zone, shield_broke| HitConfirm {
            victim: 1,
            zone,
            kind,
            shield_broke,
            seq: 0,
            point: Vec3::ZERO,
            pellets: 1,
            tier: 2,
        };
        assert_eq!(hit_cues(&hit(HitKind::Health, Zone::Torso, false), true, true), [cue::HIT_FLESH]);
        assert_eq!(hit_cues(&hit(HitKind::Health, Zone::Head, false), true, true), [cue::HIT_HEAD]);
        assert_eq!(hit_cues(&hit(HitKind::Health, Zone::Head, false), true, false), [cue::HIT_FLESH], "HEADSHOT off");
        assert_eq!(hit_cues(&hit(HitKind::Shield, Zone::Arms, false), true, true), [cue::SHIELD_HIT]);
        assert!(hit_cues(&hit(HitKind::Shield, Zone::Arms, false), false, true).is_empty(), "SHIELD-HIT off");
        assert_eq!(
            hit_cues(&hit(HitKind::Health, Zone::Legs, true), true, true),
            [cue::HIT_FLESH, cue::SHIELD_BREAK],
            "the arc broke and the rest went through"
        );
        assert_eq!(
            hit_cues(&hit(HitKind::Kill, Zone::Head, true), true, true),
            [cue::KILL, cue::HIT_HEAD, cue::SHIELD_BREAK]
        );
        assert_eq!(hit_cues(&hit(HitKind::Kill, Zone::Torso, false), true, true), [cue::KILL]);
    }

    /// The review of round 1: the cue started at a fixed count (always 4 rounds left in a 30-round Mako), so
    /// the clicks after it counted down exactly. Now each magazine starts it somewhere around the mag check's
    /// ALMOST EMPTY band, so neither the first click nor the ones after it tell a count.
    #[test]
    fn the_low_mag_cue_starts_somewhere_new_in_each_magazine() {
        let jitter = data().low_mag_cue;
        assert!(0.0 < jitter.from_frac && jitter.from_frac < jitter.to_frac && jitter.to_frac < 0.5, "{jitter:?}");
        assert_eq!(jitter.start(0.0), jitter.from_frac);
        assert_eq!(jitter.start(1.0), jitter.to_frac);
        // the mag check's ALMOST EMPTY band lies inside the range the cue starts in
        let edge = (1..=100u16).find(|r| MagEstimate::from_rounds(*r, 100) != MagEstimate::AlmostEmpty).unwrap();
        let band = edge as f32 / 100.0;
        assert!(jitter.from_frac < band && band < jitter.to_frac, "{band} in {jitter:?}");
        // where the cue first sounds, over many magazines of each gun: never one fixed count, never above the
        // range, and always on the shot that empties the magazine
        let mut v = Voices::default();
        for gun in &game().weapons.weapons {
            let cap = WeaponLoadout::resolve(game(), &gun.id, &[AmmoChoice::STANDARD], &[]).unwrap().mag_capacity;
            let mut onsets = std::collections::BTreeSet::new();
            for _ in 0..200 {
                let start = jitter.start(v.unit());
                let onset = (0..cap).rev().find(|r| low_mag(*r, cap, start)).unwrap();
                assert!(onset as f32 <= jitter.to_frac * cap as f32, "{}: {onset} of {cap}", gun.id);
                assert!(low_mag(0, cap, start), "{}: the emptying shot", gun.id);
                assert!(!low_mag(cap - 1, cap, start) || cap < 4, "{}: not from the first shot", gun.id);
                onsets.insert(onset);
            }
            // (a magazine too small for the range to span a round, the Warden's five, only cues the last shot; the
            // Heron's ten spans exactly one, 1 to 2 rounds left, so it always starts with one left)
            if (jitter.from_frac * cap as f32 + 1e-3).ceil() < (jitter.to_frac * cap as f32).ceil() {
                assert!(onsets.len() >= 2, "{} ({cap} rounds): the cue starts at {onsets:?}", gun.id);
            }
        }
        // a 30-round magazine: the cue starts anywhere from 2 to 5 rounds left at the data's 10-20 %
        let starts: std::collections::BTreeSet<u16> =
            (0..=10).map(|i| (0..30).rev().find(|r| low_mag(*r, 30, jitter.start(i as f32 / 10.0))).unwrap()).collect();
        assert!(starts.len() >= 3, "{starts:?}");
    }

    /// Another player's bullet cracks only where it passes within its radius of your head: not further out, not
    /// one that stopped short of you, not one that hit you. Its impact plays near you. Neither is ever louder than
    /// `below_shot_db` under the gunshot as you hear it, unless it is right next to you.
    #[test]
    fn the_near_miss_crack_plays_only_within_its_radius() {
        let d = data();
        let s = &d.bullets;
        let ear = Vec3::new(0.0, 1.6, 0.0);
        let shot = "weapons/mako_shot";
        // a bullet flying along +Z, `side` metres to your right, from 60 m ahead to `end_z`
        let bullet = |side: f32, end_z: f32, impact: bool| HeardBullet {
            shooter: 7,
            from: Vec3::new(side, 1.6, -60.0),
            to: Vec3::new(side, 1.6, end_z),
            impact,
        };
        let ids = |b: HeardBullet| bullet_cues(d, ear, &b, shot).iter().map(|c| c.id).collect::<Vec<_>>();
        assert!(s.crack_radius_m >= 1.5 && s.crack_radius_m <= 3.0, "about 2 m");
        // past your head and on into a wall far behind you: the crack only (the impact is too far to hear)
        let past = bullet_cues(d, ear, &bullet(1.0, 40.0, true), shot);
        assert_eq!(past.iter().map(|c| c.id).collect::<Vec<_>>(), [s.crack.as_str()]);
        assert!(past[0].at.distance(Vec3::new(1.0, 1.6, 0.0)) < 1e-3, "where it passed you: {:?}", past[0].at);
        assert_eq!(ids(bullet(s.crack_radius_m - 0.1, 40.0, true)), [s.crack.as_str()], "just inside");
        assert!(ids(bullet(s.crack_radius_m + 0.5, 40.0, true)).is_empty(), "just outside: nothing");
        assert!(ids(bullet(-1.0, 40.0, false)).contains(&s.crack.as_str()), "on your left, into a body behind you");
        // stopped short in the wall 3 m ahead of you: its impact, no crack
        assert_eq!(ids(bullet(0.5, -3.0, true)), [s.impact.as_str()]);
        // it hit you: the damage sound says so, no crack
        assert!(
            ids(HeardBullet { shooter: 7, from: Vec3::new(0.0, 1.6, -60.0), to: ear - Vec3::Y * 0.4, impact: false })
                .is_empty()
        );
        // never over the shot, unless right next to you; and far shots get capped (it does something)
        let mut capped = 0;
        for shooter in [10.0, 30.0, 60.0, 120.0, 250.0] {
            for (side, end_z) in [(0.5, 0.3), (0.8, -1.0), (1.5, 0.0), (3.0, -2.0), (6.0, 0.0), (12.0, -4.0)] {
                let b = HeardBullet {
                    shooter: 7,
                    from: Vec3::new(0.0, 1.6, -shooter),
                    to: Vec3::new(side, 1.6, end_z),
                    impact: true,
                };
                let heard_shot = d.level_at(shot, ear.distance(b.from));
                for c in bullet_cues(d, ear, &b, shot) {
                    let at = ear.distance(c.at);
                    let level = d.level_at(c.id, at) * c.volume;
                    assert!(c.volume <= 1.0 && c.volume > 0.0, "{c:?}");
                    if at > s.next_to_you_m {
                        let under = spatial::to_db(heard_shot) - spatial::to_db(level);
                        assert!(
                            under >= s.below_shot_db - 1e-3,
                            "{} at {at:.1} m, shooter {shooter} m: {under:.1}",
                            c.id
                        );
                    }
                    capped += (c.volume < 1.0) as u32;
                }
            }
        }
        assert!(capped > 0, "a bullet from far away is turned down under its shot");
    }

    /// The App that plays other players' sounds (`player_sounds`), with every sound one decoded file and a
    /// listener at the origin facing -Z, in a level with a wall.
    fn sound_app(level: Level) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .init_asset::<SpatialClip>()
            .add_message::<LocalPlayerEvents>()
            .add_message::<DryPull>()
            .insert_resource(Data(Arc::new(game().clone())))
            .insert_resource(CurrentLevel(Arc::new(level)))
            .init_resource::<SoundMix>()
            .init_resource::<Voices>()
            .init_resource::<Delayed>()
            .insert_resource(Ear { listener: Some(Listener { pos: Vec3::new(0.0, 1.6, 0.0), rot: Quat::IDENTITY }) })
            .add_systems(Update, player_sounds);
        let file =
            app.world_mut().resource_mut::<Assets<AudioSource>>().add(AudioSource { bytes: Arc::from([0u8; 4]) });
        let mut pcm = PcmCache::default();
        let mut click = vec![0.0; 4800];
        click[10] = 1.0;
        pcm.insert(file.id(), Pcm { samples: click.into(), rate: 48_000 });
        let handles = data().sounds.keys().map(|id| (id.clone(), vec![file.clone()])).collect();
        app.insert_resource(pcm).insert_resource(SoundBank { data: data().clone(), handles });
        app
    }

    /// Spawn another player at `feet`, looking along `yaw`, with the default loadout.
    fn spawn_other(app: &mut App, id: u64, feet: Vec3, yaw: f32) -> Entity {
        let lo = vetf_sim::player::Loadout::default_for(game(), vetf_sim::data::Mode::Tdm);
        let w = WeaponState::new(game(), &lo.weapon);
        let mv = vetf_sim::movement::MoveState::spawn(feet, 0.0);
        let look = PlayerLook { yaw, pitch: 0.0 };
        app.world_mut().spawn((PlayerId(id), PlayerMove(mv), look, PlayerWeapon(w), PlayerLoadout(lo))).id()
    }

    /// The gunshot voices playing: (voice, where).
    fn gunshots(app: &mut App, shot: &str) -> Vec<(Option<Ears>, Option<f32>, Vec3, bool)> {
        let mut q = app.world_mut().query::<(&Voice, &Transform, Has<AudioPlayer<SpatialClip>>)>();
        q.iter(app.world())
            .filter(|(v, ..)| v.id == shot)
            .map(|(v, t, rendered)| {
                let p = v.placed.as_ref();
                (p.and_then(|p| p.ears.as_ref().map(|e| e.get())), p.map(|p| p.occlusion), t.translation, rendered)
            })
            .collect()
    }

    /// Another player's shot (their replicated shot counter moving) plays a spatial gunshot at their muzzle,
    /// rendered to two ears: a shooter on your left is heard on your left, first by the left ear. One behind a
    /// wall is heard through it: quieter and duller.
    #[test]
    fn remote_shots_play_a_spatial_gunshot_at_the_shooter() {
        use vetf_sim::movement::collision::{Brush, BrushKind};
        let mut level = Level::default();
        // a wall 10 m to the right of the listener, between it and the second shooter
        level.world.push(Brush::cuboid(Vec3::new(10.0, 0.0, -20.0), Vec3::new(10.5, 5.0, 20.0), BrushKind::Solid));
        let mut app = sound_app(level);
        // 30 m to the left and a little ahead, facing the listener (+X: yaw -90 degrees)
        let left = spawn_other(&mut app, 7, Vec3::new(-30.0, 0.0, -5.0), -FRAC_PI_2);
        let walled = spawn_other(&mut app, 8, Vec3::new(30.0, 0.0, -5.0), FRAC_PI_2);
        app.update();
        app.update();
        let shot = data().weapon(&data_default_gun()).shot.clone();
        assert!(gunshots(&mut app, &shot).is_empty(), "no shot yet");
        app.world_mut().get_mut::<PlayerWeapon>(left).unwrap().0.shot_seq += 1;
        app.update();
        let heard = gunshots(&mut app, &shot);
        assert_eq!(heard.len(), 1, "one shot, one gunshot: {heard:?}");
        let (ears, occlusion, at, rendered) = heard[0];
        let mv = app.world().get::<PlayerMove>(left).unwrap().0;
        let muzzle = muzzle_at(mv.eye_pos(), -FRAC_PI_2, 0.0, data().muzzle_offset_m);
        assert!(at.distance(muzzle) < 1e-4, "at the muzzle {muzzle}, not {at}");
        assert!(at.distance(mv.eye_pos()) > 0.5, "the muzzle is ahead of the eye");
        assert!(rendered, "rendered to two ears");
        let ears = ears.expect("ears");
        assert!(ears.gain[0] > 2.0 * ears.gain[1], "on the left: {ears:?}");
        assert!(ears.delay_s[1] > 0.0004 && ears.delay_s[0] == 0.0, "the left ear first: {ears:?}");
        assert_eq!(occlusion, Some(0.0), "in the open");
        // the one behind the wall
        app.world_mut().get_mut::<PlayerWeapon>(walled).unwrap().0.shot_seq += 1;
        app.update();
        let heard = gunshots(&mut app, &shot);
        let (ears, occlusion, ..) = *heard.iter().find(|h| h.2.x > 0.0).expect("the second gunshot");
        let ears = ears.unwrap();
        assert_eq!(occlusion, Some(1.0), "through the wall");
        assert!(ears.gain[1] > ears.gain[0], "on the right: {ears:?}");
        assert!(ears.cutoff_hz[1] <= data().listener.occlusion.hz + 1.0, "duller: {ears:?}");
    }

    /// The default loadout's gun.
    fn data_default_gun() -> String {
        vetf_sim::player::Loadout::default_for(game(), vetf_sim::data::Mode::Tdm).weapon.spec(game()).id.clone()
    }

    /// The listener is the view camera, wherever it is drawn this frame: it moves and turns with it (the
    /// builder's free camera too), and a sound on the camera's right is heard on the right.
    #[test]
    fn the_listener_follows_the_view_camera() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin))
            .init_resource::<Ear>()
            .add_systems(PostUpdate, follow_listener.after(TransformSystems::Propagate));
        app.update();
        assert!(app.world().resource::<Ear>().listener.is_none(), "no camera yet");
        let cam = app.world_mut().spawn((ViewCamera, Transform::from_xyz(1.0, 2.0, 3.0))).id();
        app.update();
        let l = app.world().resource::<Ear>().listener.expect("the camera");
        assert!(l.pos.distance(Vec3::new(1.0, 2.0, 3.0)) < 1e-5 && l.rot.angle_between(Quat::IDENTITY) < 1e-5);
        // flown somewhere else and turned to face +X: the listener is there on the same frame
        let flown = Transform::from_xyz(-40.0, 12.0, 7.0).looking_to(Vec3::X, Vec3::Y);
        *app.world_mut().get_mut::<Transform>(cam).unwrap() = flown;
        app.update();
        let l = app.world().resource::<Ear>().listener.unwrap();
        assert!(l.pos.distance(flown.translation) < 1e-5);
        let model = data().listener;
        let right_of_camera = flown.translation + flown.right() * 10.0;
        assert!(model.hear(&l, right_of_camera, 0.0).gain[1] > model.hear(&l, right_of_camera, 0.0).gain[0]);
        let ahead = model.hear(&l, flown.translation + Vec3::X * 10.0, 0.0);
        assert!((ahead.gain[0] - ahead.gain[1]).abs() < 1e-4 && ahead.cutoff_hz[0] > 19_000.0, "{ahead:?}");
        let behind = model.hear(&l, flown.translation - Vec3::X * 10.0, 0.0);
        assert!(behind.cutoff_hz[0] < ahead.cutoff_hz[0], "behind it, duller");
    }

    #[test]
    fn jumps_and_landings_from_the_movement_mode() {
        let m = &data().moves;
        assert!(jumped(MoveMode::Ground, MoveMode::Air, 5.0, m));
        assert!(jumped(MoveMode::Slide, MoveMode::Air, 5.0, m), "a slide jump");
        assert!(!jumped(MoveMode::Ground, MoveMode::Air, 0.0, m), "walking off a ledge");
        assert!(!jumped(MoveMode::Air, MoveMode::Jetpack, 5.0, m));
        assert!(landed(MoveMode::Air, MoveMode::Ground, 0.6, m));
        assert!(landed(MoveMode::Jetpack, MoveMode::Slide, 0.6, m));
        assert!(!landed(MoveMode::Air, MoveMode::Ground, 0.05, m), "a step down");
        assert!(!landed(MoveMode::Zipline, MoveMode::Ground, 2.0, m));
    }
}
