//! What smoke grenades and molotovs look like (item 10b; the game side is `throwables.rs`).
//!
//! The user asked for smoke that uses "the same system like the foliage": so a cloud is built the way a hedge is
//! (`foliage.rs`), a cluster of soft cards filling the volume, merged into ONE mesh per cloud and lit with
//! light wrap, and a fire is the same with flame and ember cards plus a little light. The cards and their motion
//! live in `assets/shaders/throwables.wgsl` (a StandardMaterial extension like the hedges'):
//!
//! - **Smoke** is a low dome on the ground (playtest round 4: "down on the ground, not an orb floating above it"),
//!   the same dome the simulation hides sight with: it creeps out along the ground, then rises a little, thickest
//!   at its base, each puff keeping to the ground under its own place (a slope, a dip) and fading out where it
//!   meets it. The puffs are drawn procedurally in the shader ("fluffy"): a soft falloff broken by noise that turns
//!   and breathes slowly, no hard edge, lighter on the sun's side and darker underneath, at the rim and on the far
//!   side of a thick middle; rim and top puffs are thinner, so the silhouette is ragged. They are
//!   lit per puff for the cloud (wrap, light through the smoke toward the sun, the ambient), with a sun visibility
//!   per puff baked here against the level, so a cloud in a house's shadow is in shadow. Puffs right at the camera
//!   vanish, so standing in a cloud fills the screen with the puffs ahead and the GPU work stays bounded (a fixed
//!   number of cards per cloud). The puffs are sorted back to front when the view of the cloud turns. Each puff is
//!   drawn as several puffs' worth of smoke (`thickness`, DIRECTION_LOG 32: "the smokes should look more dense"): a
//!   wall of cover that nothing shows through in the middle, soft at its edges. The tests hold a CPU model of the
//!   look (`smoke_transmittance`) to the simulation's sight rule.
//! - **Bullet tunnels**: every shot this client sees through a cloud is kept in the cloud's small ring of recent
//!   lines (`vetf_sim::throwable::Tunnels`); the fragment stage fades the puffs near those lines, so a see-through
//!   tube opens along the bullet's path and fills back in.
//! - **Fire** (playtest: "the flames look kind of bad still"): stylized painted fire. Flame tongues spread evenly
//!   over the whole damage area, tall in the middle and low, licking at the edge, each drawn in the shader as a
//!   teardrop whose noise climbs it (sway, licks breaking off its tip) in crisp painted bands from a white-yellow
//!   core through yellow and orange to a deep red rim; they flare up, settle and die down over the burn
//!   ([`fire_intensity`]) and flicker. Embers rise, some riding the wind; thin dark smoke wisps rise and drift. The
//!   ground under it is scorched: a ragged char with glowing cracks and embers that spreads with the fire, cools
//!   after it and stays a while as a burnt mark ([`ScorchFx`]). Every card keeps to the ground under its own place
//!   ([`fire_ground`]: the very range whose feet burn), so on a slope, a step or a ledge what burns is what shows. A
//!   warm point light (no shadows) flickers with it.
//! - **Grenades** in hand and in flight: each kind's item model (item_visuals.ron, DIRECTION_LOG 41) tumbling
//!   about its middle (the molotov's rag burns); a 40 mm round flies nose first with a faint glowing base, so its
//!   arc reads. Without a model the old canister, bottle and capsule shapes stand in.
//! - **Blasts** (40 mm grenades): the same cards, short-lived. A fireball of flame tongues in a ball that
//!   flashes out and burns off in under half a second with sparks, a small dark cloud of puffs that billows out and
//!   thins away over a couple of seconds, and a bright point light that dies with the fire.
//!
//! Every card is drawn procedurally in the shader (no texture). Every look number is in
//! `assets/data/throwable_fx.ron`.

use super::ViewCamera;
use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::settings::Settings;
use crate::throwables::ThrowView;
use bevy::asset::RenderAssetUsages;
use bevy::camera::Exposure;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use lightyear::prelude::Controlled;
use serde::Deserialize;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use vetf_net::{PlayerId, Vitals};
use vetf_sim::gas::{Cell as GasCell, cell_centre};
use vetf_sim::item_visuals::ItemVisuals;
use vetf_sim::level::Team;
use vetf_sim::movement::collision::{Brush, CollisionWorld};
use vetf_sim::rng::SplitMix;
use vetf_sim::throwable::{MolotovSpec, SmokeSpec, TUNNELS, ThrowId, ThrowKind};

pub struct ThrowFxPlugin;

impl Plugin for ThrowFxPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<ThrowFxMaterial>::default())
            .insert_resource(ThrowFxData::load())
            .add_systems(Startup, setup_assets)
            .add_systems(
                Update,
                (
                    sync_clouds,
                    sync_fires,
                    sync_grenades,
                    sync_held_grenade,
                    sync_blasts,
                    sync_emps,
                    sync_robot_static,
                    sync_hand_static,
                    sync_gases,
                )
                    .after(crate::throwables::ThrowViewSystems)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

const SHADER: &str = "shaders/throwables.wgsl";
/// The preset whose card count the data's card sizes are for (HIGH).
const SIZE_PRESET: usize = 2;

// ---------------------------------------------------------------------------------------------- data

/// `game/assets/data/throwable_fx.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct ThrowFxData {
    pub smoke: SmokeLook,
    pub fire: FireLook,
    pub grenade: GrenadeLook,
    pub blast: BlastLook,
    pub knife: KnifeLook,
    /// What the EMP and the gas do to our own view (`status_fx`).
    pub status: super::status_fx::StatusLook,
    /// The EMP's pulse in the world.
    pub emp: EmpLook,
    /// The corrosive gas in the world.
    pub gas: GasLook,
}

/// The EMP's pulse (`throwable_fx.ron` `emp`): a cel-banded shell shooting out to the stun's reach (`throwables.ron`
/// `emp.radius_m`), a hard white-blue flash and a point light, a shock ring on the ground running out to the reach,
/// lightning arcs re-striking from the blast, sparks thrown outward, and zaps lingering on the ground after it. The
/// static on a stunned robot is [`StaticLook`].
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EmpLook {
    /// The shell grows to the reach over `expand_s` and fades by `shell_s`: its colour and glow, its rim's cel steps,
    /// its front band's brightness and how many field lines run up it.
    pub expand_s: f32,
    pub shell_s: f32,
    pub shell_tint: (f32, f32, f32),
    pub shell_glow: f32,
    pub shell_bands: f32,
    pub shell_front: f32,
    pub shell_lines: f32,
    /// How dark the ink line on its silhouette is (0 none).
    pub shell_ink: f32,
    /// The flash: a star this big across at its peak, gone after `flash_s`; and a point light (no shadows) of this
    /// colour and lumens, over this range, gone after `light_s`.
    pub flash_s: f32,
    pub flash_size_m: f32,
    pub flash_tint: (f32, f32, f32),
    pub flash_glow: f32,
    pub light_color: (f32, f32, f32),
    pub light_lumens: f32,
    pub light_range_m: f32,
    pub light_s: f32,
    /// The shock ring on the ground: its front reaches the reach after `ring_s`, then it fades over `ring_fade_s`;
    /// a band this wide, in this colour and glow; the ground is looked for within `ring_drop_m` under the blast and
    /// the ring drawn `ring_lift_m` over it.
    pub ring_s: f32,
    pub ring_fade_s: f32,
    pub ring_width_m: f32,
    pub ring_tint: (f32, f32, f32),
    pub ring_glow: f32,
    pub ring_drop_m: f32,
    pub ring_lift_m: f32,
    /// How dark the ink line just ahead of its front is (0 none).
    pub ring_ink: f32,
    /// The arcs' (hotter) colour and glow; arcs per VIDEO preset and their width (m); how often each strikes anew
    /// (Hz) and how long they strike (s).
    pub arc_tint: (f32, f32, f32),
    pub arc_glow: f32,
    pub arcs: [usize; 4],
    pub arc_width_m: f32,
    pub arc_strike_hz: f32,
    pub arc_s: f32,
    /// Sparks per preset, their speed (m/s), size (m), gravity, life (s) and glow.
    pub sparks: [usize; 4],
    pub spark_speed: f32,
    pub spark_size: f32,
    pub spark_gravity: f32,
    pub spark_life_s: f32,
    pub spark_glow: f32,
    /// The zaps lingering on the ground in the reach: per preset, their length and width (m), how often each strikes
    /// anew (Hz), the share of strikes that light, and when the last is gone (s).
    pub zaps: [usize; 4],
    pub zap_len_m: f32,
    pub zap_width_m: f32,
    pub zap_hz: f32,
    pub zap_duty: f32,
    pub zap_s: f32,
    /// The static on a stunned robot.
    #[serde(rename = "static")]
    pub robot: StaticLook,
}

impl EmpLook {
    /// The shell's size (0..1 of the reach) `age_s` after the blast.
    pub fn growth(&self, age_s: f32) -> f32 {
        ease_out(age_s / self.expand_s.max(1e-3))
    }

    /// The shell's fade (1 bright .. 0 gone).
    pub fn alpha(&self, age_s: f32) -> f32 {
        (1.0 - age_s / self.shell_s.max(1e-3)).clamp(0.0, 1.0).powf(1.5)
    }

    /// The flash's lumens.
    pub fn light(&self, age_s: f32) -> f32 {
        let k = (1.0 - age_s / self.light_s.max(1e-3)).clamp(0.0, 1.0);
        self.light_lumens * k * k
    }

    /// The flash star: its size (m) and brightness (its glow at the peak) `age_s` after the blast. It pops to full
    /// size in the first fifth of `flash_s` and shrinks and dims away over the rest.
    pub fn flash(&self, age_s: f32) -> (f32, f32) {
        let s = self.flash_s.max(1e-3);
        if age_s >= s {
            return (0.0, 0.0);
        }
        let k = age_s / s;
        let size = if k < 0.2 { 0.6 + 2.0 * k } else { 1.0 - 0.5 * (k - 0.2) / 0.8 };
        let bright = if k < 0.2 { 1.0 } else { (1.0 - (k - 0.2) / 0.8).powi(2) };
        (self.flash_size_m * size, self.flash_glow * bright)
    }

    /// The shock ring: its front's distance from the blast (m, of `reach`) and its brightness (0..1).
    pub fn ring(&self, reach: f32, age_s: f32) -> (f32, f32) {
        let r = reach * ease_out(age_s / self.ring_s.max(1e-3));
        let fade = 1.0 - ((age_s - self.ring_s) / self.ring_fade_s.max(1e-3)).clamp(0.0, 1.0);
        (r, fade * fade)
    }

    /// The arcs' brightness (0..1): full at first, gone by `arc_s`.
    pub fn arc_alpha(&self, age_s: f32) -> f32 {
        (1.0 - age_s / self.arc_s.max(1e-3)).clamp(0.0, 1.0).sqrt()
    }

    /// The zaps' brightness (0..1): they hold, then fade over the last half of `zap_s`.
    pub fn zap_alpha(&self, age_s: f32) -> f32 {
        let half = self.zap_s * 0.5;
        (1.0 - (age_s - half) / half.max(1e-3)).clamp(0.0, 1.0)
    }

    /// The pulse's look is over by then (s).
    pub fn life_s(&self) -> f32 {
        [self.shell_s, self.flash_s, self.light_s, self.ring_s + self.ring_fade_s, self.arc_s, self.spark_life_s, self.zap_s]
            .into_iter()
            .fold(0.0, f32::max)
    }
}

/// The static crawling over a stunned robot and its gear (`throwable_fx.ron` `emp.static`), and over our own gun in
/// first person (`hand_*`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StaticLook {
    /// Arcs and sparks per VIDEO preset.
    pub arcs: [usize; 4],
    pub sparks: [usize; 4],
    /// The body: a cylinder this round and tall from the feet; this share of the arcs around the gun hand (player
    /// space).
    pub radius_m: f32,
    pub height_m: f32,
    pub gear_share: f32,
    pub gear_at: (f32, f32, f32),
    /// An arc's length and width (m); each jumps to a new place this often (Hz), and this share of jumps light.
    pub arc_len_m: f32,
    pub arc_width_m: f32,
    pub strike_hz: f32,
    pub duty: f32,
    /// The sparks' speed (m/s), size (m) and gravity.
    pub spark_speed: f32,
    pub spark_size: f32,
    pub spark_gravity: f32,
    /// The arcs' colour and glow, the sparks' glow.
    pub tint: (f32, f32, f32),
    pub glow: f32,
    pub spark_glow: f32,
    /// A weak stun crackles at least this much (0..1); it fades out over the stun's last `fade_s`.
    pub min_alpha: f32,
    pub fade_s: f32,
    /// On our own gun: so many arcs and sparks within `hand_spread_m` of `hand_center` (view space, `hand_depth_m`
    /// ahead), at `hand_scale` of the body's sizes and speeds.
    pub hand_arcs: usize,
    pub hand_sparks: usize,
    pub hand_center: (f32, f32),
    pub hand_depth_m: f32,
    pub hand_spread_m: f32,
    pub hand_scale: f32,
}

impl StaticLook {
    /// How bright the static is (0..1) on a robot stunned at `power` with `left_s` of it to go: as strong as the
    /// stun but at least `min_alpha`, fading out over the last `fade_s`; none without a stun.
    pub fn alpha(&self, power: f32, left_s: f32) -> f32 {
        if left_s <= 0.0 || power <= 0.0 {
            return 0.0;
        }
        power.clamp(self.min_alpha, 1.0) * (left_s / self.fade_s.max(1e-3)).min(1.0)
    }
}

/// The gas (`throwable_fx.ron` `gas`): toxic puffs over its cells (the smoke's puff in its own colour), and motes.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GasLook {
    /// Puff cards per VIDEO preset at most; their size (smallest, largest): a puff is as big as its cell's room
    /// allows (twice its distance to the gas's edge, so it stays clear of the walls), within these.
    pub cards: [usize; 4],
    pub card_size: (f32, f32),
    /// Two puffs are at least this share of their sizes apart.
    pub spacing: f32,
    /// The puffs' colour, opacity, shade jitter; the motes' colour and opacity, and how many per preset.
    pub tint: (f32, f32, f32),
    pub opacity: f32,
    pub value_jitter: f32,
    pub mote_tint: (f32, f32, f32),
    pub mote_alpha: f32,
    pub motes: [usize; 4],
    /// A puff fades in over this much of the spread (m), wanders `drift_m` about its place at `swirl` rad/s, and its
    /// fluff turns at `spin`; noise and edge as the smoke's.
    pub fade_in_m: f32,
    pub drift_m: f32,
    pub swirl: f32,
    pub spin: f32,
    pub noise_scale: f32,
    pub edge_noise: f32,
    /// Puffs this close to the camera fade out (from near_fade.1 to near_fade.0 m) and vanish.
    pub near_fade: (f32, f32),
}

/// A pose of the knife in first person (`assets/weapons/knife_throw/poses.json`): its grip at `pos` in view space
/// (+X right, +Y up, -Z ahead), turned `yaw` (Y), `pitch` (X) and `roll` (Z) degrees after the model is turned to face
/// ahead.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct KnifePose {
    pub pos: (f32, f32, f32),
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

impl KnifePose {
    pub fn transform(&self, scale: f32) -> Transform {
        let (x, y, z) = self.pos;
        let turn = Quat::from_rotation_y(self.yaw.to_radians())
            * Quat::from_rotation_x(self.pitch.to_radians())
            * Quat::from_rotation_z(self.roll.to_radians());
        Transform::from_xyz(x, y, z).with_rotation(turn * Quat::from_rotation_y(PI)).with_scale(Vec3::splat(scale))
    }

    /// Between this pose and `to` (`t` 0..1).
    pub fn lerp(&self, to: &KnifePose, t: f32) -> KnifePose {
        let t = t.clamp(0.0, 1.0);
        let m = |a: f32, b: f32| a + (b - a) * t;
        KnifePose {
            pos: (m(self.pos.0, to.pos.0), m(self.pos.1, to.pos.1), m(self.pos.2, to.pos.2)),
            yaw: m(self.yaw, to.yaw),
            pitch: m(self.pitch, to.pitch),
            roll: m(self.roll, to.roll),
        }
    }
}

/// The throwing knife's look (weapon slots round): its first-person poses (held, raised to throw, the slash's swing)
/// and its models' scale.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct KnifeLook {
    pub held: KnifePose,
    pub windup: KnifePose,
    pub slash_start: KnifePose,
    pub slash_end: KnifePose,
    pub scale: f32,
}

/// The knife's first-person pose now: raised while it winds up, swinging through a slash (`slash` 0..1 of it), else
/// held.
pub fn knife_pose(look: &KnifeLook, winding: bool, slash: Option<f32>) -> KnifePose {
    match slash {
        Some(t) => look.slash_start.lerp(&look.slash_end, t),
        None if winding => look.windup,
        None => look.held,
    }
}

/// A knife in flight: end over end about the axis across its flight (`spin` radians), its blade along it (the flight
/// model spins about its glTF X at its balance point; its tip lies along -Y).
pub fn knife_rotation(vel: Vec3, spin: f32) -> Quat {
    let dir = vel.try_normalize().unwrap_or(Vec3::NEG_Z);
    let across = dir.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
    let up = across.cross(-dir);
    Quat::from_mat3(&Mat3::from_cols(across, -dir, up)) * Quat::from_rotation_x(spin)
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SmokeLook {
    pub cards: [usize; 4],
    pub card_size: (f32, f32),
    pub fill: f32,
    pub min_card_scale: f32,
    pub tint: (f32, f32, f32),
    pub value_jitter: f32,
    pub ao_bottom: f32,
    pub ao_core: f32,
    pub wrap: f32,
    pub translucency: f32,
    pub translucency_power: f32,
    pub ambient: f32,
    pub sun_shade: f32,
    pub opacity: f32,
    pub drift_m: f32,
    pub swirl: f32,
    pub spin: f32,
    pub fade_spread: f32,
    pub near_fade: (f32, f32),
    pub soft_depth_m: f32,
    pub resort_deg: f32,
    /// How dark a puff's rim is against its middle (1: no rim).
    pub rim_dark: f32,
    /// Puff heights over the dome: the share of height to the power of this (above 1: more puffs low, a thick base).
    pub base_bias: f32,
    /// Puffs are this much thinner at the dome's top and at its rim (0: as thick as the base's middle).
    pub top_thin: f32,
    pub rim_thin: f32,
    /// The shader's puff: the noise's frequency over a puff (it turns at `spin`), how much it breaks the puff's
    /// round edge, the self-shadow on a puff's far side from the sun, and how dark its underside is.
    pub noise_scale: f32,
    pub edge_noise: f32,
    pub self_shadow: f32,
    pub under_shade: f32,
    /// Each puff fades out over this height above the ground under it: no hard line where it meets the ground,
    /// with or without a depth prepass.
    pub ground_fade_m: f32,
    /// A team's (or the neutral) tint goes this far toward `tint`, a natural smoke grey-white.
    pub desaturate: f32,
    /// Each puff is drawn as this many puffs' worth of smoke (its alpha `a` becomes `1 - (1 - a)^thickness`,
    /// `thicken`; 1: as painted): a dense cloud whose puffs keep their soft edges (DIRECTION_LOG 32).
    pub thickness: f32,
    pub tunnel: TunnelLook,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct TunnelLook {
    pub radius_m: f32,
    pub soft_m: f32,
    pub life_s: f32,
    pub refill_s: f32,
    pub reach: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FireLook {
    /// Flame tongues per VIDEO preset, spread evenly over the whole burning disc.
    pub flames: [usize; 4],
    /// Flame width (smallest, largest; with `flames[HIGH]`) and height over width. A flame at the fire's edge is
    /// `edge_height` of a middle one's height (and heat), a middle one `middle_width` times as wide.
    pub flame_size: (f32, f32),
    pub flame_aspect: f32,
    pub edge_height: f32,
    pub middle_width: f32,
    /// Each flame's height varies by this share (0.6: from 0.7 to 1.3 times).
    pub height_jitter: f32,
    /// Flicker (a share of the height) and its rate (Hz, smallest and largest).
    pub flicker: f32,
    pub flicker_hz: (f32, f32),
    /// The painted bands, hottest to coolest: `core_tint` (low in a flame's middle), `tint`, an orange between it
    /// and `edge_tint`, the rim (`edge_alpha` opaque); all times `glow`.
    pub core_tint: (f32, f32, f32),
    pub tint: (f32, f32, f32),
    pub edge_tint: (f32, f32, f32),
    pub edge_alpha: f32,
    pub glow: f32,
    /// Where (in a flame's heat, about 0..1) the red rim gives way to orange, orange to the flame's tint and that to
    /// the core.
    pub bands: (f32, f32, f32),
    /// The licks: the noise climbs a flame at `lick_speed` (flame heights a second) and breaks its upper part this
    /// much (`lick`).
    pub lick_speed: f32,
    pub lick: f32,
    /// The burn ([`fire_intensity`]): the flames flare up to `flare` times their size (peaking at a third of
    /// `flare_s`), settle by `flare_s`, sag to `sag` until `die_s` before the end, then die down to `die_size`. They
    /// fade out over the last `fade_s`, and as fast once smoke puts them out.
    pub flare: f32,
    pub flare_s: f32,
    pub sag: f32,
    pub die_s: f32,
    pub die_size: f32,
    pub fade_s: f32,
    /// Embers per preset: they rise `ember_rise_m` over `ember_rise_s` and burn out; `drifters` of them (a share)
    /// ride the wind farther and longer.
    pub embers: [usize; 4],
    pub ember_tint: (f32, f32, f32),
    pub ember_glow: f32,
    pub ember_size: f32,
    pub ember_rise_m: f32,
    pub ember_rise_s: f32,
    pub drifters: f32,
    /// The wind the embers and the smoke drift with, and the flames lean into (m/s along the level's x and z).
    pub wind: (f32, f32),
    /// Smoke wisps per preset (the smoke's puff, small and dark): size (smallest, largest), colour, opacity; each
    /// rises `wisp_rise_m` over `wisp_rise_s` from just over the flames, growing by `wisp_grow`, and thins out.
    pub wisps: [usize; 4],
    pub wisp_size: (f32, f32),
    pub wisp_tint: (f32, f32, f32),
    pub wisp_opacity: f32,
    pub wisp_rise_m: f32,
    pub wisp_rise_s: f32,
    pub wisp_grow: f32,
    /// A warm point light over the flames (no shadows): colour, lumens at full size, range and flicker share.
    pub light_color: (f32, f32, f32),
    pub light_lumens: f32,
    pub light_range_m: f32,
    pub light_flicker: f32,
    /// The scorch: cards per preset lying on the ground under the whole burning disc, their size (smallest,
    /// largest; with `ground_cards[HIGH]`): a char of `char_tint` (`char_opacity`) with cracks and embers glowing
    /// `ground_tint` times `ground_glow` while it burns. After the fire the glow cools over `cool_s` and the burnt
    /// mark stays `scorch_hold_s`, then fades over `scorch_fade_s`; at most `scorch_max` marks at once.
    pub ground_cards: [usize; 4],
    pub ground_size: (f32, f32),
    pub ground_tint: (f32, f32, f32),
    pub ground_glow: f32,
    pub char_tint: (f32, f32, f32),
    pub char_opacity: f32,
    pub cool_s: f32,
    pub scorch_hold_s: f32,
    pub scorch_fade_s: f32,
    pub scorch_max: usize,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GrenadeLook {
    pub smoke_color: (f32, f32, f32),
    pub molotov_color: (f32, f32, f32),
    pub held_scale: f32,
    pub held_charge_offset: (f32, f32, f32),
    pub held_tilt_deg: f32,
    pub rag_glow: f32,
    pub tumble_rps: f32,
    /// A 40 mm round: its colour, and its base's glow (emissive times this, amber).
    pub round_color: (f32, f32, f32),
    pub round_glow: f32,
    /// The EMP canister's colour and its electric-blue glow; the gas canister's colour and its toxic-green glow.
    pub emp_color: (f32, f32, f32),
    pub emp_glow: f32,
    pub gas_color: (f32, f32, f32),
    pub gas_glow: f32,
}

/// A 40 mm grenade's blast (see the module docs).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BlastLook {
    /// The fireball: flame cards and sparks per blast, per VIDEO preset.
    pub flames: [usize; 4],
    pub embers: [usize; 4],
    /// The ball the flames start in, at full size (m).
    pub fire_radius_m: f32,
    /// Flame width (smallest, largest; with `flames[HIGH]`), height over width, flicker and its rate (Hz).
    pub flame_size: (f32, f32),
    pub flame_aspect: f32,
    pub flicker: f32,
    pub flicker_hz: (f32, f32),
    /// It reaches full size in `grow_s` and burns away to nothing by `burn_s`.
    pub grow_s: f32,
    pub burn_s: f32,
    /// Painted like a molotov's flames (its core and rim colours) with this tint times glow; the sparks the same.
    pub tint: (f32, f32, f32),
    pub glow: f32,
    pub ember_tint: (f32, f32, f32),
    pub ember_glow: f32,
    pub ember_size: f32,
    pub ember_rise_m: f32,
    pub ember_rise_s: f32,
    /// The smoke: puff cards per VIDEO preset and their size (smallest, largest), the cloud's radius, colour and
    /// opacity; it billows out over `smoke_grow_s`, holds `smoke_hold_s` and thins away over `smoke_fade_s`.
    pub smoke_cards: [usize; 4],
    pub smoke_card_size: (f32, f32),
    pub smoke_radius_m: f32,
    pub smoke_tint: (f32, f32, f32),
    pub smoke_opacity: f32,
    pub smoke_grow_s: f32,
    pub smoke_hold_s: f32,
    pub smoke_fade_s: f32,
    /// The flash: a point light (no shadows) of this colour, lumens and range, gone after `light_s`.
    pub light_color: (f32, f32, f32),
    pub light_lumens: f32,
    pub light_range_m: f32,
    pub light_s: f32,
}

impl BlastLook {
    /// The fireball's size (0..1) at `age_s`: it flashes out, easing.
    pub fn fire_growth(&self, age_s: f32) -> f32 {
        ease_out(age_s / self.grow_s.max(1e-3))
    }

    /// The fireball's alpha at `age_s`: full at once, burning away to nothing at `burn_s`.
    pub fn fire_alpha(&self, age_s: f32) -> f32 {
        (1.0 - age_s / self.burn_s.max(1e-3)).clamp(0.0, 1.0).powf(1.5)
    }

    /// The smoke's (size 0..1, density 0..1) at `age_s`.
    pub fn smoke(&self, age_s: f32) -> (f32, f32) {
        let growth = ease_out(age_s / self.smoke_grow_s.max(1e-3));
        let thin = (age_s - self.smoke_grow_s - self.smoke_hold_s) / self.smoke_fade_s.max(1e-3);
        (growth, (1.0 - thin).clamp(0.0, 1.0))
    }

    /// The flash's lumens at `age_s`.
    pub fn light(&self, age_s: f32) -> f32 {
        let k = (1.0 - age_s / self.light_s.max(1e-3)).clamp(0.0, 1.0);
        self.light_lumens * k * k
    }

    /// How long a blast shows (its longest part).
    pub fn life_s(&self) -> f32 {
        self.burn_s.max(self.smoke_grow_s + self.smoke_hold_s + self.smoke_fade_s).max(self.light_s)
    }
}

fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x) * (1.0 - x)
}

const EMBEDDED: &str = include_str!("../../../../assets/data/throwable_fx.ron");

impl ThrowFxData {
    pub fn embedded() -> Self {
        ron::from_str(EMBEDDED).expect("game/assets/data/throwable_fx.ron is valid")
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data").join("throwable_fx.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str::<ThrowFxData>(&t)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }
}

fn rgb(c: (f32, f32, f32)) -> Vec3 {
    Vec3::new(c.0, c.1, c.2)
}

// ---------------------------------------------------------------------------------------------- material

pub type ThrowFxMaterial = ExtendedMaterial<StandardMaterial, ThrowFxExt>;

/// The shader's `ThrowFx` uniform (see throwables.wgsl for each lane).
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct FxUniform {
    pub state: Vec4,
    pub motion: Vec4,
    pub shape: Vec4,
    pub tint: Vec4,
    pub tint2: Vec4,
    pub sun_dir: Vec4,
    pub sun: Vec4,
    pub ambient: Vec4,
    pub fade: Vec4,
    pub tunnel: Vec4,
    /// Smoke: x the dome's rise (0..1), y the ground fade (m), z the noise's frequency, w its turning (rad/s).
    pub smoke: Vec4,
    /// Smoke: x the rim's darkness, y the self-shadow, z the underside's shade, w the edge's noise.
    pub smoke2: Vec4,
    /// Fire: rgb the smoke wisps' colour, w how fast the licks climb.
    pub tint3: Vec4,
    pub tunnel_a: [Vec4; TUNNELS],
    pub tunnel_b: [Vec4; TUNNELS],
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct ThrowFxExt {
    #[uniform(100)]
    pub params: FxUniform,
}

impl MaterialExtension for ThrowFxExt {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// The light the clouds are lit with (the shader cannot read the scene's lights in its vertex stage).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SceneLight {
    /// Toward the sun (unit), if there is one.
    pub to_sun: Option<Vec3>,
    /// The sun's diffuse light over PI, exposed.
    pub sun: Vec3,
    /// The ambient light, exposed.
    pub ambient: Vec3,
}

/// A cloud's uniform at `age_s`: its size and density now, its look and light, and its live bullet tunnels.
pub fn smoke_uniform(
    look: &SmokeLook,
    growth: f32,
    density: f32,
    age_s: f32,
    light: &SceneLight,
    tunnels: &[(Vec3, Vec3, f32)],
) -> FxUniform {
    let mut u = FxUniform {
        state: Vec4::new(0.0, growth, density, age_s),
        motion: Vec4::new(look.min_card_scale, look.drift_m, look.swirl, look.spin),
        shape: Vec4::new(look.wrap, look.translucency, look.translucency_power, look.fade_spread),
        tint: rgb(look.tint).extend(look.opacity),
        sun_dir: light.to_sun.map_or(Vec4::new(0.0, 1.0, 0.0, 0.0), |d| d.extend(1.0)),
        sun: light.sun.extend(0.0),
        ambient: (light.ambient * look.ambient).extend(0.0),
        fade: Vec4::new(look.near_fade.0, look.near_fade.1, look.soft_depth_m, 0.0),
        tunnel: Vec4::new(look.tunnel.radius_m, look.tunnel.soft_m, look.thickness.max(1.0), 0.0),
        // The dome rises with its growth unless the caller says otherwise (a cloud rises slower than it spreads).
        smoke: Vec4::new(growth, look.ground_fade_m, look.noise_scale, look.spin),
        smoke2: Vec4::new(look.rim_dark, look.self_shadow, look.under_shade, look.edge_noise),
        ..default()
    };
    let n = tunnels.len().min(TUNNELS);
    for (i, (a, b, open)) in tunnels.iter().take(n).enumerate() {
        u.tunnel_a[i] = a.extend(*open);
        u.tunnel_b[i] = b.extend(0.0);
    }
    u.fade.w = n as f32;
    u
}

/// A cloud's uniform through the thermal sight: the heat reads through it, so it shows at `smoke_opacity` of its
/// alpha (only the picture), its puffs as painted (no thickness): the thermal picture of a cloud is as it always was.
pub fn thermal_smoke(u: &mut FxUniform, smoke_opacity: f32) {
    u.tint.w *= smoke_opacity;
    u.tunnel.z = 1.0;
}

/// Stable owner-team colours. FFA uses the own accent and neutral colour for other owners.
pub fn smoke_team_tint(
    team: Option<Team>,
    owner: u64,
    viewer: Option<u64>,
    settings: Option<&Settings>,
    neutral: Vec3,
) -> Vec3 {
    let (a, b) = settings.map_or((crate::ui_kit::ALLY, crate::ui_kit::ENEMY), Settings::team_colors);
    let color = match team {
        Some(Team::A) => a,
        Some(Team::B | Team::C) => b,
        None if viewer == Some(owner) => a,
        None => return neutral,
    };
    Vec3::from_slice(&color.to_linear().to_f32_array()[..3])
}

/// A fire's uniform (the shader's fire lanes): its spread (0..1), burn-out alpha and age, the flames' size
/// ([`fire_intensity`]) and how hot the scorch glows (`heat`, 0..1).
pub fn fire_uniform(look: &FireLook, spread: f32, alpha: f32, age_s: f32, size: f32, heat: f32) -> FxUniform {
    FxUniform {
        state: Vec4::new(1.0, spread, alpha, age_s),
        motion: Vec4::new(look.flicker, look.flicker_hz.0, look.flicker_hz.1, look.ember_size),
        shape: Vec4::new(look.ember_rise_m, look.ember_rise_s, look.glow, look.ember_glow),
        tint: rgb(look.tint).extend(look.edge_alpha),
        tint2: rgb(look.ember_tint).extend(look.drifters),
        sun_dir: rgb(look.core_tint).extend(0.0),
        sun: rgb(look.edge_tint).extend(look.lick),
        ambient: rgb(look.ground_tint).extend(look.ground_glow),
        tunnel: rgb(look.char_tint).extend(look.char_opacity),
        fade: Vec4::new(look.bands.0, look.bands.1, 0.0, look.bands.2),
        smoke: Vec4::new(size, look.wind.0, look.wind.1, heat),
        smoke2: Vec4::new(look.wisp_rise_m, look.wisp_rise_s, look.wisp_grow, look.wisp_opacity),
        tint3: rgb(look.wisp_tint).extend(look.lick_speed),
        ..default()
    }
}

/// How big the flames are `age_s` into the burn (1: as the data's sizes): they flare up from a third of their
/// size to `flare` (at a third of `flare_s`), settle back to 1 by `flare_s`, sag slowly to `sag` until `die_s`
/// before the end and die down to `die_size` at it. The light follows.
pub fn fire_intensity(look: &FireLook, sim: &MolotovSpec, age_s: f32) -> f32 {
    let peak = (look.flare_s / 3.0).max(1e-3);
    let up = if age_s < peak {
        0.35 + (look.flare - 0.35) * ease_out(age_s / peak)
    } else {
        look.flare + (1.0 - look.flare) * smoothstep(peak, look.flare_s.max(peak + 1e-3), age_s)
    };
    let die_at = (sim.burn_s - look.die_s).max(0.0);
    let late = if age_s < die_at {
        1.0 + (look.sag - 1.0) * smoothstep(look.flare_s, die_at.max(look.flare_s + 1e-3), age_s)
    } else {
        look.sag + (look.die_size - look.sag) * smoothstep(die_at, sim.burn_s.max(die_at + 1e-3), age_s)
    };
    up * late
}

/// A burnt mark `since_s` after its fire went out: (the share of its glow left, its opacity). The glow cools over
/// `cool_s`; the mark stays `scorch_hold_s`, then fades over `scorch_fade_s`.
pub fn scorch_after(look: &FireLook, since_s: f32) -> (f32, f32) {
    let heat = (1.0 - since_s / look.cool_s.max(1e-3)).clamp(0.0, 1.0);
    let hold = look.scorch_hold_s.max(0.0);
    let alpha = 1.0 - smoothstep(hold, hold + look.scorch_fade_s.max(1e-3), since_s);
    (heat * heat, alpha)
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// -1, 0 or 1 by the sign of `v` (0 stays 0: a flame's foot).
fn unit(v: f32) -> f32 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// The four corners (bottom-left, bottom-right, top-right, top-left) of a square card `h` from its middle.
fn square(h: f32) -> [Vec2; 4] {
    [Vec2::new(-h, -h), Vec2::new(h, -h), Vec2::new(h, h), Vec2::new(-h, h)]
}

// ---------------------------------------------------------------------------------------------- the cards

/// Raw vertex arrays of a card mesh, and each card's centre.
#[derive(Default, Debug, Clone)]
pub struct Cards {
    pub centres: Vec<Vec3>,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uv0: Vec<[f32; 2]>,
    pub uv1: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
}

impl Cards {
    /// How many cards.
    pub fn count(&self) -> usize {
        self.centres.len()
    }

    /// Four corners (bottom-left, bottom-right, top-right, top-left as `offsets`) of one card. UV_0 carries each
    /// corner's unit offset (-1..1; a flame's foot 0), UV_1 its offset in metres.
    fn push(&mut self, centre: Vec3, normal: Vec3, offsets: [Vec2; 4], color: [f32; 4]) {
        let uvs = offsets.map(|o| [unit(o.x), unit(o.y)]);
        self.centres.push(centre);
        for (o, uv) in offsets.iter().zip(uvs) {
            self.positions.push(centre.to_array());
            self.normals.push(normal.to_array());
            self.uv0.push(uv);
            self.uv1.push(o.to_array());
            self.colors.push(color);
        }
    }

    fn into_mesh(self, indices: Vec<u32>) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv0)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.uv1)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(indices))
    }
}

/// Card indices in `order` (two triangles per card).
pub fn card_indices(order: impl IntoIterator<Item = usize>) -> Vec<u32> {
    order
        .into_iter()
        .flat_map(|c| {
            let b = c as u32 * 4;
            [b, b + 1, b + 2, b, b + 2, b + 3]
        })
        .collect()
}

/// The cards from the farthest to the nearest to `eye` (mesh space): the blending order.
pub fn back_to_front(centres: &[Vec3], eye: Vec3) -> Vec<usize> {
    let mut order: Vec<usize> = (0..centres.len()).collect();
    order.sort_by(|a, b| centres[*b].distance_squared(eye).total_cmp(&centres[*a].distance_squared(eye)));
    order
}

/// The puffs of one cloud at full size, from the ground point it sits on (mesh space: that ground at y 0): a low
/// dome `radius_m` across at the ground and `height_m` tall, the very one [`vetf_sim::throwable::Smoke::clip`]
/// hides sight with. `look.cards[q]` puffs fill it, more of them low (`base_bias`: thick at the base), each over the
/// ground under its own place (`ground(xz)`: that ground's height over the base, kept within the dome's skirt below
/// and a quarter of its height above) and resting on it. Per puff: its outward normal, whose length is its opacity
/// (thinner at the top and the rim, so the silhouette is ragged), a shade (darker toward the bottom and the core,
/// jittered), its sun visibility (`sunlit(p)`), and in COLOR b the ground under it. The shader spreads the dome out
/// from the base and raises it, as the simulation does.
pub fn smoke_cards(
    look: &SmokeLook,
    sim: &SmokeSpec,
    q: usize,
    seed: u64,
    sunlit: impl Fn(Vec3) -> bool,
    ground: impl Fn(Vec2) -> f32,
) -> Cards {
    let n = look.cards[q.min(3)].max(1);
    let scale = (look.cards[SIZE_PRESET] as f32 / n as f32).sqrt();
    let (rad, top) = (sim.radius_m, sim.height_m);
    let mut rng = SplitMix::from_parts(&[seed, 0x534d_4f4b]);
    // Places from a Halton sequence (shifted by a random offset per cloud): spread evenly through the dome, no
    // clumps and no holes, on every preset alike.
    let shift: [f32; 3] = std::array::from_fn(|_| rng.next_f32());
    let mut out = Cards::default();
    for i in 0..n {
        let r: [f32; 8] = std::array::from_fn(|_| rng.next_f32());
        let even = |k: usize, base: u32| (halton(i as u32 + 1, base) + shift[k]).fract();
        // Its height share in the dome (more low ones), then a place on the dome's slice at that height.
        let yf = even(0, 2).powf(look.base_bias.max(0.1)) * look.fill;
        let slice = (1.0 - yf * yf).max(0.0).sqrt();
        let share = even(1, 3).sqrt();
        let across = share * slice * look.fill;
        let a = even(2, 5) * TAU;
        // Smaller toward the top and the rim: the silhouette is many small lumps, the base a few big ones.
        let small = 1.0 - 0.25 * (yf / look.fill.max(1e-3)).max(share);
        let size = (look.card_size.0 + (look.card_size.1 - look.card_size.0) * r[3]) * scale * small;
        let xz = Vec2::new(a.cos(), a.sin()) * across * rad;
        let under = ground(xz).clamp(-sim.skirt_m.max(0.0), top * 0.25);
        // Resting on the ground under it at the least.
        let p = Vec3::new(xz.x, under + (yf * top).max(size * 0.3), xz.y);
        let rel = Vec3::new(xz.x / rad, yf, xz.y / rad);
        let rim = (across / slice.max(1e-3)).clamp(0.0, 1.0);
        let opacity =
            ((1.0 - look.top_thin * yf) * (1.0 - look.rim_thin * smoothstep(0.55, 1.0, rim))).clamp(0.05, 1.0);
        let normal = (rel + Vec3::Y * 0.15).try_normalize().unwrap_or(Vec3::Y) * opacity;
        let shade = (look.ao_bottom + (1.0 - look.ao_bottom) * smoothstep(0.0, 0.8, yf))
            * (look.ao_core + (1.0 - look.ao_core) * smoothstep(0.1, 0.9, rel.length()))
            * (1.0 + (r[4] * 2.0 - 1.0) * look.value_jitter);
        let sun = if sunlit(p) { 1.0 } else { look.sun_shade };
        out.push(p, normal, square(size * 0.5), [sun, shade, under, r[7]]);
    }
    out
}

/// The shader's puff (`puff` in throwables.wgsl) without its noise: its density at `r` (0 its middle .. 1 its card's
/// edge), its fluff at the mean.
#[cfg(test)]
pub fn puff_density(r: f32) -> f32 {
    (1.0 - smoothstep(0.45, 0.95, r)) * (1.0 - smoothstep(0.8, 1.0, r)) * 0.875
}

/// A puff's alpha `a` drawn as `k` puffs' worth of smoke (the smoke's `thickness`; the shader does the same):
/// `1 - (1 - a)^k`, so a thin edge stays soft while the middle closes up.
#[cfg(test)]
pub fn thicken(a: f32, k: f32) -> f32 {
    1.0 - (1.0 - a.clamp(0.0, 1.0)).powf(k.max(1.0))
}

/// How much of what lies behind a cloud's puffs shows through them (1 all .. 0 nothing) along `eye..target`, both in
/// the cloud's mesh space, seen from `eye` looking along the line, the cloud at full size: each card whose square
/// the line crosses lets through 1 minus `alpha(card, r, crossing, eye distance)`, `r` being where it
/// crosses (0 the puff's middle .. 1 its card's edge). Cards face the view, so a card is crossed where the line
/// passes its middle, within its half size. Cards behind `target` or behind the eye hide nothing.
#[cfg(test)]
fn transmittance(cards: &Cards, eye: Vec3, target: Vec3, alpha: impl Fn(usize, f32, Vec3, f32) -> f32) -> f32 {
    let line = target - eye;
    let Some(dir) = line.try_normalize() else { return 1.0 };
    let len = line.length();
    let mut through = 1.0;
    for i in 0..cards.count() {
        let c = cards.centres[i];
        let depth = (c - eye).dot(dir);
        if depth <= 0.0 || depth >= len {
            continue;
        }
        let half = cards.uv1[i * 4 + 2][0].abs().max(1e-3);
        let at = eye + dir * depth;
        let r = at.distance(c) / half;
        if r < 1.0 {
            through *= 1.0 - alpha(i, r, at, eye.distance(c)).clamp(0.0, 1.0);
        }
    }
    through
}

/// The CPU model of a smoke cloud's look (see `transmittance`): how much shows through its puffs along
/// `eye..target` (mesh space: its ground point at the origin) at full size and at `density` (0..1, the
/// simulation's `Smoke::density`). A puff's alpha is the shader's: the look's opacity times the puff's own (its
/// NORMAL's length) and its near fade, the noise-free puff there, thickened (`thicken`), times the density, faded
/// toward the ground under it. So the look can be held to the simulation's sight rule
/// (`vetf_sim::throwable::Smoke::hides`).
#[cfg(test)]
pub fn smoke_transmittance(look: &SmokeLook, cards: &Cards, density: f32, eye: Vec3, target: Vec3) -> f32 {
    transmittance(cards, eye, target, |i, r, at, dist| {
        if dist <= look.near_fade.0 {
            return 0.0;
        }
        let own = Vec3::from(cards.normals[i * 4]).length();
        let near = smoothstep(look.near_fade.0, look.near_fade.1, dist);
        let a = thicken(look.opacity * own * near * puff_density(r), look.thickness) * density.clamp(0.0, 1.0);
        let ground = if look.ground_fade_m > 0.0 {
            smoothstep(0.0, look.ground_fade_m, at.y - cards.colors[i * 4][2])
        } else {
            1.0
        };
        a * ground
    })
}

/// The `i`th point (from 1) of the Halton sequence in `base` (0..1).
fn halton(mut i: u32, base: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= base as f32;
        r += f * (i % base) as f32;
        i /= base;
    }
    r
}

/// The ground under `xz` (mesh space around `base`) as a height over `base`: the level's surface (brushes and
/// height-field terrain alike) found by a ray down from `up` over the base to `down` under it. `Some(0.0)` when the
/// ray starts inside something (a wall: keep the base's height), `None` when there is nothing there.
pub fn ground_under(world: &CollisionWorld, base: Vec3, xz: Vec2, up: f32, down: f32) -> Option<f32> {
    let from = base + Vec3::new(xz.x, up, xz.y);
    match world.raycast(from, Vec3::NEG_Y, up + down) {
        Some((d, _)) if d < 1e-3 => Some(0.0),
        Some((d, _)) => Some(up - d),
        None => None,
    }
}

/// A blast's fireball at full size, around its centre: flame tongues whose feet fill a ball (the lower half
/// flattened, so the fire hugs the ground it hit), hotter toward the middle, and sparks among them.
pub fn blast_cards(look: &BlastLook, q: usize, seed: u64) -> Cards {
    let flames = look.flames[q.min(3)].max(1);
    let scale = (look.flames[SIZE_PRESET] as f32 / flames as f32).sqrt();
    let r = look.fire_radius_m;
    let mut rng = SplitMix::from_parts(&[seed, 0x0042_4c41_5354]);
    let mut out = Cards::default();
    for _ in 0..flames {
        let n: [f32; 7] = std::array::from_fn(|_| rng.next_f32());
        let z = n[0] * 2.0 - 1.0;
        let a = n[1] * TAU;
        let s = (1.0 - z * z).max(0.0).sqrt();
        let unit = Vec3::new(s * a.cos(), z, s * a.sin()) * n[2].cbrt();
        let p = Vec3::new(unit.x * r, unit.y * r * if unit.y < 0.0 { 0.3 } else { 0.6 }, unit.z * r);
        let d = unit.length();
        let w = (look.flame_size.0 + (look.flame_size.1 - look.flame_size.0) * n[3]) * scale;
        let h = w * look.flame_aspect * (1.0 - 0.4 * d);
        let corners =
            [Vec2::new(-w * 0.5, 0.0), Vec2::new(w * 0.5, 0.0), Vec2::new(w * 0.5, h), Vec2::new(-w * 0.5, h)];
        out.push(p, Vec3::Y, corners, [1.0 - 0.5 * d, 1.0, 0.0, n[6]]);
    }
    for _ in 0..look.embers[q.min(3)] {
        let n: [f32; 4] = std::array::from_fn(|_| rng.next_f32());
        let a = n[0] * TAU;
        let d = n[1].sqrt() * r * 0.8;
        let p = Vec3::new(a.cos() * d, 0.1 + n[2] * r * 0.4, a.sin() * d);
        out.push(p, Vec3::Y, square(0.5), [1.0, 1.0, 1.0, n[3]]);
    }
    out
}

/// A blast's fireball uniform at `age_s` (the fire lanes of the shader): painted like a molotov's flames (`fire`:
/// its core and rim colours, its licks) in the blast's own tint, at full size.
pub fn blast_fire_uniform(look: &BlastLook, fire: &FireLook, age_s: f32) -> FxUniform {
    FxUniform {
        state: Vec4::new(1.0, look.fire_growth(age_s), look.fire_alpha(age_s), age_s),
        motion: Vec4::new(look.flicker, look.flicker_hz.0, look.flicker_hz.1, look.ember_size),
        shape: Vec4::new(look.ember_rise_m, look.ember_rise_s, look.glow, look.ember_glow),
        tint: rgb(look.tint).extend(fire.edge_alpha),
        tint2: rgb(look.ember_tint).extend(0.0),
        sun_dir: rgb(fire.core_tint).extend(0.0),
        sun: rgb(fire.edge_tint).extend(fire.lick),
        fade: Vec4::new(fire.bands.0, fire.bands.1, 0.0, fire.bands.2),
        smoke: Vec4::new(1.0, 0.0, 0.0, 0.0),
        tint3: Vec4::new(0.0, 0.0, 0.0, fire.lick_speed),
        ..default()
    }
}

/// The smoke look and cloud size a blast's smoke is made with: the clouds' own look with the blast's cards, sizes
/// and colour, in a ball of `smoke_radius_m` sitting on the ground.
pub fn blast_smoke_specs(look: &BlastLook, smoke: &SmokeLook, sim: &SmokeSpec) -> (SmokeLook, SmokeSpec) {
    let r = look.smoke_radius_m;
    // A blast may be in the air (a round on a wall): no fade toward a ground under it. Its puffs are as painted (the
    // smoke grenade's thickness is for a wall of cover, not a blast's passing puff).
    let l = SmokeLook {
        cards: look.smoke_cards,
        card_size: look.smoke_card_size,
        tint: look.smoke_tint,
        opacity: look.smoke_opacity,
        ground_fade_m: 0.0,
        thickness: 1.0,
        ..smoke.clone()
    };
    let s = SmokeSpec { radius_m: r, height_m: r * 1.2, lift_m: r * 0.5, skirt_m: 0.0, ..*sim };
    (l, s)
}

/// The golden angle (radians): consecutive points of a sunflower spiral, spread evenly over a disc.
const GOLDEN_ANGLE: f32 = 2.399_963;

/// Point `i` of `n` spread evenly over a disc of radius `r` (a sunflower spiral, jittered by `jitter` 0..1 of the
/// spacing): the middle and the edge alike.
fn disc_point(i: usize, n: usize, r: f32, turn: f32, jitter: (f32, f32)) -> Vec3 {
    let spacing = r / (n.max(1) as f32).sqrt();
    let d = (r * ((i as f32 + 0.5) / n.max(1) as f32).sqrt() + (jitter.0 - 0.5) * spacing * 0.6).clamp(0.0, r);
    let a = i as f32 * GOLDEN_ANGLE + turn + (jitter.1 - 0.5) * 0.6;
    Vec3::new(a.cos() * d, 0.0, a.sin() * d)
}

/// One fire's cards at full spread: `flames` (flame tongues, embers and smoke wisps, one mesh sorted back to front)
/// and `scorch` (the burnt, glowing ground under them, its own mesh drawn first and kept after the fire).
#[derive(Default, Debug, Clone)]
pub struct FireCards {
    pub flames: Cards,
    pub scorch: Cards,
}

/// The flames, embers, smoke wisps and scorch of one fire at full spread, around its ground point. The scorch
/// covers the whole burning disc to its edge (a ring of cards just inside it and the rest spread evenly), each card
/// tilted with the ground under it. Flames stand evenly over the disc, the edge as well as the middle: tall and wide
/// in the middle, low at the edge (`edge_height`), their foot on the ground; embers and wisps start among them.
/// Every card sits on the ground under its own place (`under(xz)`: that ground's height over the fire's ground
/// point, [`fire_ground`]); where there is none (a drop, inside a wall) nothing burns, on screen or for feet.
pub fn fire_cards(
    look: &FireLook,
    sim: &MolotovSpec,
    q: usize,
    seed: u64,
    under: impl Fn(Vec2) -> Option<f32>,
) -> FireCards {
    let q = q.min(3);
    let at = |p: Vec3| under(Vec2::new(p.x, p.z)).map(|h| p + Vec3::Y * h);
    let mut rng = SplitMix::from_parts(&[seed, 0x4649_5245]);
    let mut out = FireCards::default();
    let r = sim.radius_m;
    // The scorch.
    let grounds = look.ground_cards[q];
    let gscale = (look.ground_cards[SIZE_PRESET] as f32 / grounds.max(1) as f32).sqrt();
    let edge_size = look.ground_size.0 * gscale;
    let ring_r = (r - edge_size * 0.3).max(0.0);
    let ring = ((TAU * ring_r) / (edge_size * 0.5).max(0.05)).ceil() as usize;
    let turn = rng.next_f32() * TAU;
    let mut scorch = |p: Vec3, size: f32, n: [f32; 2]| {
        let Some(c) = at(p) else { return };
        // Tilted with the ground under it (flat where a neighbour has none).
        let e = 0.4;
        let h = |d: Vec2| under(Vec2::new(p.x, p.z) + d);
        let normal = match (h(Vec2::X * e), h(-Vec2::X * e), h(Vec2::Y * e), h(-Vec2::Y * e)) {
            (Some(xp), Some(xn), Some(zp), Some(zn)) => {
                Vec3::new((xn - xp) / (2.0 * e), 1.0, (zn - zp) / (2.0 * e)).normalize()
            }
            _ => Vec3::Y,
        };
        let heat = (1.0 - 0.35 * p.length() / r.max(1e-3)) * (0.8 + 0.2 * n[0]);
        out.scorch.push(c, normal, square(size * 0.5), [heat, 1.0, 2.0, n[1]]);
    };
    for k in 0..ring {
        let n: [f32; 3] = std::array::from_fn(|_| rng.next_f32());
        let a = turn + k as f32 / ring as f32 * TAU;
        scorch(Vec3::new(a.cos(), 0.0, a.sin()) * ring_r, edge_size * (1.0 + 0.2 * n[0]), [n[1], n[2]]);
    }
    for i in 0..grounds {
        let n: [f32; 5] = std::array::from_fn(|_| rng.next_f32());
        let size = (look.ground_size.0 + (look.ground_size.1 - look.ground_size.0) * n[0]) * gscale;
        let p = disc_point(i, grounds, (r - size * 0.5).max(0.0), turn, (0.5 + (n[1] - 0.5) * 0.3, n[2]));
        scorch(p, size, [n[3], n[4]]);
    }
    // The flames.
    let flames = look.flames[q].max(1);
    let scale = (look.flames[SIZE_PRESET] as f32 / flames as f32).sqrt();
    let turn = rng.next_f32() * TAU;
    for i in 0..flames {
        let n: [f32; 5] = std::array::from_fn(|_| rng.next_f32());
        let p = disc_point(i, flames, r * 0.95, turn, (n[0], n[1]));
        let edge = p.length() / r.max(1e-3);
        let tall = 1.0 - (1.0 - look.edge_height) * edge.powf(1.5);
        let wide = look.middle_width + (1.0 - look.middle_width) * edge;
        let w = (look.flame_size.0 + (look.flame_size.1 - look.flame_size.0) * n[2]) * scale * wide;
        let h = w * look.flame_aspect * tall * (1.0 + look.height_jitter * (n[4] - 0.5));
        let Some(foot) = at(p) else { continue };
        let corners =
            [Vec2::new(-w * 0.5, 0.0), Vec2::new(w * 0.5, 0.0), Vec2::new(w * 0.5, h), Vec2::new(-w * 0.5, h)];
        out.flames.push(foot, Vec3::Y, corners, [tall, 1.0, 0.0, n[3]]);
    }
    for _ in 0..look.embers[q] {
        let n: [f32; 3] = std::array::from_fn(|_| rng.next_f32());
        let (d, a) = (n[0].sqrt() * r * 0.85, n[1] * TAU);
        let Some(c) = at(Vec3::new(a.cos() * d, 0.0, a.sin() * d)) else { continue };
        out.flames.push(c + Vec3::Y * 0.1, Vec3::Y, square(0.5), [1.0, 1.0, 1.0, n[2]]);
    }
    for _ in 0..look.wisps[q] {
        let n: [f32; 4] = std::array::from_fn(|_| rng.next_f32());
        let (d, a) = (n[0].sqrt() * r * 0.6, n[1] * TAU);
        let size = look.wisp_size.0 + (look.wisp_size.1 - look.wisp_size.0) * n[2];
        let Some(c) = at(Vec3::new(a.cos() * d, 0.0, a.sin() * d)) else { continue };
        out.flames.push(c, Vec3::Y, square(size * 0.5), [1.0, 1.0, 3.0, n[3]]);
    }
    out
}

/// The ground a fire burns on under `xz` (around its ground point `at`), as a height over `at`: the level's surface
/// found by a ray down from `height_m` over it to `follow_m` under it, the very range in which feet burn
/// ([`vetf_sim::throwable::Fire::burns`]). None where there is no ground in that range (a drop) or the ray starts
/// inside something (a wall).
pub fn fire_ground(world: &CollisionWorld, at: Vec3, xz: Vec2, sim: &MolotovSpec) -> Option<f32> {
    let up = sim.height_m;
    let from = at + Vec3::new(xz.x, up, xz.y);
    let buried = world.any_aabb_contains(from, Brush::blocks_bullets)
        || world.terrain.as_ref().and_then(|t| t.0.height_at(from)).is_some_and(|h| h > from.y);
    if buried {
        return None;
    }
    match world.raycast(from, Vec3::NEG_Y, up + sim.follow_m) {
        Some((d, _)) if d > 1e-3 => Some(up - d),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------- systems

/// The grenades' meshes and materials.
#[derive(Resource)]
struct FxAssets {
    can: Handle<Mesh>,
    bottle: Handle<Mesh>,
    rag: Handle<Mesh>,
    round: Handle<Mesh>,
    frag: Handle<Mesh>,
    can_material: Handle<StandardMaterial>,
    bottle_material: Handle<StandardMaterial>,
    rag_material: Handle<StandardMaterial>,
    round_material: Handle<StandardMaterial>,
    emp_material: Handle<StandardMaterial>,
    gas_material: Handle<StandardMaterial>,
}

fn setup_assets(
    mut commands: Commands,
    fx: Res<ThrowFxData>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let g = &fx.grenade;
    let solid = |c: (f32, f32, f32), rough: f32| StandardMaterial {
        base_color: Color::linear_rgb(c.0, c.1, c.2),
        perceptual_roughness: rough,
        ..default()
    };
    let glow = Color::linear_rgb(1.0, 0.5, 0.15);
    let (rc, amber) = (g.round_color, Color::linear_rgb(1.0, 0.62, 0.25));
    commands.insert_resource(FxAssets {
        can: meshes.add(Cylinder::new(0.035, 0.13)),
        bottle: meshes.add(Cylinder::new(0.037, 0.2)),
        rag: meshes.add(Sphere::new(0.03).mesh().ico(1).expect("a small ico sphere")),
        // A 40 mm round: a short capsule along its flight (drawn a little big, so it reads at speed).
        round: meshes.add(Capsule3d::new(0.03, 0.08)),
        frag: meshes.add(Sphere::new(0.04).mesh().ico(2).expect("a small ico sphere")),
        round_material: materials.add(StandardMaterial {
            base_color: Color::linear_rgb(rc.0, rc.1, rc.2),
            emissive: amber.to_linear() * g.round_glow,
            perceptual_roughness: 0.5,
            ..default()
        }),
        can_material: materials.add(solid(g.smoke_color, 0.6)),
        emp_material: materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(0.25, 0.6, 1.0) * g.emp_glow,
            metallic: 0.6,
            ..solid(g.emp_color, 0.35)
        }),
        gas_material: materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(0.35, 1.0, 0.15) * g.gas_glow * 0.25,
            ..solid(g.gas_color, 0.5)
        }),
        bottle_material: materials.add(solid(g.molotov_color, 0.15)),
        rag_material: materials.add(StandardMaterial {
            base_color: glow,
            emissive: glow.to_linear() * g.rag_glow,
            unlit: true,
            ..default()
        }),
    });
}

/// The scene's sun and ambient, exposed for the camera, for the clouds' own lighting.
fn scene_light(
    suns: &Query<(&DirectionalLight, &GlobalTransform)>,
    ambient: Option<&GlobalAmbientLight>,
    exposure: f32,
) -> SceneLight {
    // the brightest light is the sun (a map's lighting may add weak fill lights: `lighting.rs`)
    let sun = suns.iter().max_by(|a, b| a.0.illuminance.total_cmp(&b.0.illuminance));
    SceneLight {
        to_sun: sun.map(|(_, t)| t.back().as_vec3()),
        sun: sun.map_or(Vec3::ZERO, |(l, _)| {
            Vec3::from_slice(&l.color.to_linear().to_f32_array()[..3]) * l.illuminance * exposure / PI
        }),
        ambient: ambient.map_or(Vec3::ZERO, |a| {
            Vec3::from_slice(&a.color.to_linear().to_f32_array()[..3]) * a.brightness * exposure
        }),
    }
}

/// A cloud on screen.
#[derive(Component)]
struct CloudFx {
    id: ThrowId,
    centres: Vec<Vec3>,
    mesh: Handle<Mesh>,
    material: Handle<ThrowFxMaterial>,
    /// The direction (mesh space) the cards were last sorted for.
    sorted_for: Vec3,
}

/// A fire on screen, its light and its scorch.
#[derive(Component)]
struct FireFx {
    id: ThrowId,
    material: Handle<ThrowFxMaterial>,
    mesh: Handle<Mesh>,
    centres: Vec<Vec3>,
    /// The direction (mesh space) the cards were last sorted for.
    sorted_for: Vec3,
    light: Entity,
    scorch: Entity,
}

/// The scorched ground under a fire: it glows while the fire burns, then cools into a burnt mark that stays a while.
#[derive(Component)]
pub struct ScorchFx {
    material: Handle<ThrowFxMaterial>,
    /// Its fire's spread and the glow's heat, last seen while it burned.
    spread: f32,
    heat: f32,
    /// When its fire went out (`Time::elapsed_secs`).
    out_at: Option<f32>,
}

/// A grenade in flight on screen.
#[derive(Component)]
struct GrenadeFx(ThrowId);

fn base_material(alpha_mode: AlphaMode) -> StandardMaterial {
    StandardMaterial { alpha_mode, unlit: true, cull_mode: None, double_sided: true, ..default() }
}

fn preset_index(settings: Option<&Settings>) -> usize {
    settings.map_or(2, |s| s.video.preset.index()).min(3)
}

#[allow(clippy::too_many_arguments)]
fn sync_clouds(
    mut commands: Commands,
    data: Res<Data>,
    fx: Res<ThrowFxData>,
    view: Res<ThrowView>,
    level: Option<Res<CurrentLevel>>,
    settings: Option<Res<Settings>>,
    me: Query<&PlayerId, With<Controlled>>,
    suns: Query<(&DirectionalLight, &GlobalTransform)>,
    ambient: Option<Res<GlobalAmbientLight>>,
    camera: Query<(&GlobalTransform, Option<&Exposure>), With<ViewCamera>>,
    mut clouds: Query<(Entity, &mut CloudFx)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ThrowFxMaterial>>,
    (thermal, feel): (Option<Res<super::thermal::ThermalView>>, Option<Res<super::feel::FeelData>>),
) {
    let Some(level) = level else { return };
    let sim = &data.throwables.smoke;
    let dt = data.tick_dt();
    let look = &fx.smoke;
    let (eye, exposure) = camera.iter().next().map_or((Vec3::ZERO, Exposure::default().exposure()), |(t, e)| {
        (t.translation(), e.copied().unwrap_or_default().exposure())
    });
    let light = scene_light(&suns, ambient.as_deref(), exposure);
    for (e, c) in &clouds {
        if !view.smokes.iter().any(|s| s.smoke.id == c.id) {
            commands.entity(e).despawn();
        }
    }
    let blend = view.blend(dt);
    for s in &view.smokes {
        // The mesh sits on the cloud's ground point; its middle (full size) is the sorting reference.
        let base = s.smoke.at;
        let centre = base + Vec3::Y * sim.height_m * 0.5;
        let age_s = (s.smoke.age as f32 + blend) * dt;
        let tunnels: Vec<(Vec3, Vec3, f32)> = s
            .tunnels
            .live(view.now_s, look.tunnel.life_s, look.tunnel.refill_s)
            .map(|(t, open)| (t.a, t.b, open))
            .collect();
        let mut params =
            smoke_uniform(look, s.smoke.growth(sim, dt), s.smoke.density(sim, dt), age_s, &light, &tunnels);
        // It spreads first and rises slower (the simulation's dome).
        params.smoke.x = s.smoke.rise(sim, dt);
        let team = smoke_team_tint(
            s.team,
            s.smoke.id.owner,
            me.iter().next().map(|id| id.0),
            settings.as_deref(),
            rgb(look.tint),
        );
        // A team's colour, toned toward a natural smoke grey-white.
        params.tint = team.lerp(rgb(look.tint), look.desaturate.clamp(0.0, 1.0)).extend(params.tint.w);
        if let (Some(t), Some(f)) = (&thermal, &feel)
            && t.on
        {
            thermal_smoke(&mut params, f.thermal.smoke_opacity);
        }
        match clouds.iter_mut().find(|(_, c)| c.id == s.smoke.id) {
            Some((_, mut c)) => {
                if let Some(mut m) = materials.get_mut(&c.material) {
                    m.extension.params = params;
                }
                // Back to front again once the view of the cloud has turned far enough.
                let dir = (eye - centre).normalize_or_zero();
                if dir.angle_between(c.sorted_for) > look.resort_deg.to_radians()
                    && let Some(mut mesh) = meshes.get_mut(&c.mesh)
                {
                    mesh.insert_indices(Indices::U32(card_indices(back_to_front(&c.centres, eye - base))));
                    c.sorted_for = dir;
                }
            }
            None => {
                let seed = s.smoke.id.owner ^ ((s.smoke.id.seq as u64) << 48);
                let world = &level.world;
                let to_sun = light.to_sun;
                let sunlit = |p: Vec3| to_sun.is_none_or(|d| world.raycast(base + p, d, 80.0).is_none());
                // Each puff keeps to the ground under its place (terrain included); over a drop, down its skirt.
                let up = sim.height_m * 0.5 + 0.5;
                let ground = |xz: Vec2| ground_under(world, base, xz, up, sim.skirt_m).unwrap_or(-sim.skirt_m);
                let cards = smoke_cards(look, sim, preset_index(settings.as_deref()), seed, sunlit, ground);
                let centres = cards.centres.clone();
                let indices = card_indices(back_to_front(&centres, eye - base));
                let mesh = meshes.add(cards.into_mesh(indices));
                let material = materials
                    .add(ThrowFxMaterial { base: base_material(AlphaMode::Blend), extension: ThrowFxExt { params } });
                commands.spawn((
                    Name::new("Smoke cloud"),
                    CloudFx {
                        id: s.smoke.id,
                        centres,
                        mesh: mesh.clone(),
                        material: material.clone(),
                        sorted_for: (eye - centre).normalize_or_zero(),
                    },
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::from_translation(base),
                    NotShadowCaster,
                    NotShadowReceiver,
                    NoFrustumCulling,
                    DespawnOnExit(AppState::InGame),
                ));
            }
        }
    }
}

/// A fire's burn-out alpha: full while it burns, shrinking over the last `fade_s` and once doused.
pub fn fire_alpha(look: &FireLook, sim: &MolotovSpec, age_s: f32, doused_s: Option<f32>) -> f32 {
    let fade = look.fade_s.max(1e-3);
    let end = ((sim.burn_s - age_s) / fade).clamp(0.0, 1.0);
    let out = doused_s.map_or(1.0, |d| (1.0 - d / fade).clamp(0.0, 1.0));
    end.min(out)
}

#[allow(clippy::too_many_arguments)]
fn sync_fires(
    mut commands: Commands,
    data: Res<Data>,
    fx: Res<ThrowFxData>,
    view: Res<ThrowView>,
    level: Option<Res<CurrentLevel>>,
    settings: Option<Res<Settings>>,
    time: Res<Time>,
    camera: Query<&GlobalTransform, With<ViewCamera>>,
    mut fires: Query<(Entity, &mut FireFx)>,
    mut scorches: Query<(Entity, &mut ScorchFx)>,
    mut lights: Query<&mut PointLight>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ThrowFxMaterial>>,
) {
    let sim = &data.throwables.molotov;
    let dt = data.tick_dt();
    let look = &fx.fire;
    let now = time.elapsed_secs();
    let eye = camera.iter().next().map_or(Vec3::ZERO, |t| t.translation());
    for (e, f) in &fires {
        if !view.fires.iter().any(|v| v.fire.id == f.id) {
            commands.entity(e).despawn();
            if let Ok((_, mut s)) = scorches.get_mut(f.scorch) {
                s.out_at.get_or_insert(now);
            }
        }
    }
    let blend = view.blend(dt);
    for v in &view.fires {
        let age_s = (v.fire.age as f32 + blend) * dt;
        let spread = (v.fire.radius(sim, dt) / sim.radius_m.max(1e-3)).clamp(0.0, 1.0);
        let alpha = fire_alpha(look, sim, age_s, v.doused_s);
        let size = fire_intensity(look, sim, age_s);
        let heat = size.min(1.0);
        let params = fire_uniform(look, spread, alpha, age_s, size, heat);
        let flicker = 1.0
            + look.light_flicker
                * (0.5 * (age_s * 11.0).sin() + 0.3 * (age_s * 23.0 + 1.3).sin() + 0.2 * (age_s * 37.0 + 2.1).sin());
        let lumens = look.light_lumens * alpha * size * spread.max(0.3) * flicker;
        let at = v.fire.at;
        match fires.iter_mut().find(|(_, f)| f.id == v.fire.id) {
            Some((_, mut f)) => {
                if let Some(mut m) = materials.get_mut(&f.material) {
                    m.extension.params = params;
                }
                if let Ok(mut l) = lights.get_mut(f.light) {
                    l.intensity = lumens;
                }
                if let Ok((_, mut s)) = scorches.get_mut(f.scorch) {
                    (s.spread, s.heat) = (spread, heat);
                }
                // Back to front again once the view of the fire has turned far enough.
                let dir = (eye - at).normalize_or_zero();
                if dir.angle_between(f.sorted_for) > fx.smoke.resort_deg.to_radians()
                    && let Some(mut mesh) = meshes.get_mut(&f.mesh)
                {
                    mesh.insert_indices(Indices::U32(card_indices(back_to_front(&f.centres, eye - at))));
                    f.sorted_for = dir;
                }
            }
            None => {
                let seed = v.fire.id.owner ^ ((v.fire.id.seq as u64) << 48);
                // Every card keeps to the ground under it (a slope, a step, a ledge; terrain too), as far as feet
                // burn; no level: flat.
                let under = |xz: Vec2| match level.as_ref() {
                    Some(l) => fire_ground(&l.world, at, xz, sim),
                    None => Some(0.0),
                };
                let cards = fire_cards(look, sim, preset_index(settings.as_deref()), seed, under);
                let centres = cards.flames.centres.clone();
                let mesh = meshes.add(cards.flames.into_mesh(card_indices(back_to_front(&centres, eye - at))));
                let material = materials.add(ThrowFxMaterial {
                    base: base_material(AlphaMode::Premultiplied),
                    extension: ThrowFxExt { params },
                });
                // The scorch draws before the flames (sorted as a metre farther; it lies under them).
                let n = cards.scorch.count();
                let scorch_mesh = meshes.add(cards.scorch.into_mesh(card_indices(0..n)));
                let scorch_material = materials.add(ThrowFxMaterial {
                    base: StandardMaterial { depth_bias: -1.0, ..base_material(AlphaMode::Premultiplied) },
                    extension: ThrowFxExt { params },
                });
                let scorch = commands
                    .spawn((
                        Name::new("Scorch"),
                        ScorchFx { material: scorch_material.clone(), spread, heat, out_at: None },
                        Mesh3d(scorch_mesh),
                        MeshMaterial3d(scorch_material),
                        Transform::from_translation(at),
                        NotShadowCaster,
                        NotShadowReceiver,
                        NoFrustumCulling,
                        DespawnOnExit(AppState::InGame),
                    ))
                    .id();
                let c = look.light_color;
                let fire = commands
                    .spawn((
                        Name::new("Fire"),
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::from_translation(at),
                        NotShadowCaster,
                        NotShadowReceiver,
                        NoFrustumCulling,
                        DespawnOnExit(AppState::InGame),
                    ))
                    .id();
                // A warm light over the flames (no shadows).
                let light = commands
                    .spawn((
                        PointLight {
                            color: Color::linear_rgb(c.0, c.1, c.2),
                            intensity: 0.0,
                            range: look.light_range_m,
                            radius: 0.4,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_translation(Vec3::Y * 0.7),
                        ChildOf(fire),
                    ))
                    .id();
                let sorted_for = (eye - at).normalize_or_zero();
                commands.entity(fire).insert(FireFx {
                    id: v.fire.id,
                    material,
                    mesh,
                    centres,
                    sorted_for,
                    light,
                    scorch,
                });
            }
        }
    }
    // The scorches: glowing while their fire burns, then cooling into a burnt mark that fades away; the oldest
    // marks go first past `scorch_max`.
    let mut marks: Vec<(Entity, f32)> = Vec::new();
    for (e, s) in &scorches {
        let since = s.out_at.map_or(0.0, |t| now - t);
        let (cool, alpha) = if s.out_at.is_some() { scorch_after(look, since) } else { (1.0, 1.0) };
        if alpha <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        marks.push((e, if s.out_at.is_some() { since } else { -1.0 }));
        if let Some(mut m) = materials.get_mut(&s.material) {
            m.extension.params = fire_uniform(look, s.spread, alpha, now, 0.0, s.heat * cool);
        }
    }
    marks.sort_by(|a, b| b.1.total_cmp(&a.1));
    let extra = marks.len().saturating_sub(look.scorch_max.max(1));
    for (e, since) in marks.into_iter().take(extra) {
        if since >= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

#[derive(Component)]
struct HeldGrenade(ThrowKind);

#[allow(clippy::too_many_arguments)]
fn sync_held_grenade(
    mut commands: Commands,
    data: Res<Data>,
    fx: Res<ThrowFxData>,
    assets: Option<Res<FxAssets>>,
    server: Res<AssetServer>,
    me: Query<(&vetf_net::PlayerItems, &vetf_net::Vitals), With<Controlled>>,
    camera: Query<Entity, With<ViewCamera>>,
    mut held: Query<(Entity, &HeldGrenade, &mut Transform)>,
) {
    let Some(assets) = assets else { return };
    let hand = me.iter().next().filter(|(_, v)| !v.health.dead).map(|(it, _)| it.0.throw);
    // The knife stays in hand through a slash.
    let kind = hand.and_then(|h| h.selected.or(h.windup.map(|w| w.kind)).or((h.slash > 0).then_some(ThrowKind::Knife)));
    let camera = camera.iter().next();
    for (entity, current, _) in &held {
        if kind != Some(current.0) || camera.is_none() {
            commands.entity(entity).despawn();
        }
    }
    let (Some(kind), Some(camera), Some(hand)) = (kind, camera, hand) else { return };
    if kind == ThrowKind::Knife {
        let k = &data.throwables.knife;
        let total = vetf_sim::weapon::secs_to_ticks(k.slash.total_s, data.net.tick_hz).max(1) as f32;
        let slash = (hand.slash > 0).then(|| 1.0 - hand.slash as f32 / total);
        let pose = knife_pose(&fx.knife, hand.windup.is_some(), slash).transform(fx.knife.scale);
        if let Some((_, _, mut transform)) = held.iter_mut().find(|(_, h, _)| h.0 == kind) {
            *transform = pose;
            return;
        }
        commands.spawn((
            Name::new("Knife in hand"),
            HeldGrenade(kind),
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("models/weapons/knife/knife_throw.glb"))),
            pose,
            Visibility::Inherited,
            ChildOf(camera),
            NotShadowCaster,
            DespawnOnExit(AppState::InGame),
        ));
        return;
    }
    let charge = hand.charge_fraction(&data.throwables.throw, data.net.tick_hz);
    let (r, u, f) = data.throwables.throw.hand;
    let pose = Transform::from_translation(Vec3::new(r, u, -f) + rgb(fx.grenade.held_charge_offset) * charge)
        .with_rotation(Quat::from_rotation_z(-fx.grenade.held_tilt_deg.to_radians() * charge))
        .with_scale(Vec3::splat(fx.grenade.held_scale));
    if let Some((_, _, mut transform)) = held.iter_mut().find(|(_, h, _)| h.0 == kind) {
        *transform = pose;
        return;
    }
    // The item's own model (item_visuals.ron, DIRECTION_LOG 41), turned about its middle; the molotov's lit rag is
    // part of it.
    if let Some((path, centre)) = ItemVisuals::embedded().throw_model(kind, false) {
        commands
            .spawn((
                Name::new("Grenade in hand"),
                HeldGrenade(kind),
                pose,
                Visibility::Inherited,
                ChildOf(camera),
                NotShadowCaster,
                DespawnOnExit(AppState::InGame),
            ))
            .with_child(model_scene(&server, path, centre));
        return;
    }
    let (mesh, material) = grenade_mesh(&assets, kind, false);
    let mut entity = commands.spawn((
        Name::new("Grenade in hand"),
        HeldGrenade(kind),
        Mesh3d(mesh),
        MeshMaterial3d(material),
        pose,
        ChildOf(camera),
        NotShadowCaster,
        DespawnOnExit(AppState::InGame),
    ));
    if kind == ThrowKind::Molotov {
        entity.with_child((
            Mesh3d(assets.rag.clone()),
            MeshMaterial3d(assets.rag_material.clone()),
            Transform::from_xyz(0., 0.12, 0.),
            NotShadowCaster,
        ));
    }
}

/// An item model's scene under a parent, lowered by its centre so the parent turns it about its middle.
fn model_scene(server: &AssetServer, path: &str, centre: f32) -> impl Bundle {
    (
        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path.to_string()))),
        Transform::from_xyz(0.0, -centre, 0.0),
        Visibility::Inherited,
    )
}

/// What a grenade of `kind` is drawn with when it has no item model (item_visuals.ron).
fn grenade_mesh(assets: &FxAssets, kind: ThrowKind, launched: bool) -> (Handle<Mesh>, Handle<StandardMaterial>) {
    match kind {
        ThrowKind::Smoke => (assets.can.clone(), assets.can_material.clone()),
        ThrowKind::Molotov => (assets.bottle.clone(), assets.bottle_material.clone()),
        ThrowKind::Grenade if launched => (assets.round.clone(), assets.round_material.clone()),
        // The streak's hand grenade: a small round body.
        ThrowKind::Grenade => (assets.frag.clone(), assets.round_material.clone()),
        // A knife is its model (`sync_grenades`); this is never drawn.
        ThrowKind::Knife => (assets.frag.clone(), assets.round_material.clone()),
        // The EMP and the gas: canisters like the smoke's, in their own colours.
        ThrowKind::Emp => (assets.can.clone(), assets.emp_material.clone()),
        ThrowKind::Gas => (assets.can.clone(), assets.gas_material.clone()),
    }
}

/// A grenade's turn in flight: a 40 mm round flies nose first (on its side once it lies still), the rest tumble end
/// over end about an axis across the flight (on their side at rest).
pub fn grenade_rotation(launched: bool, vel: Vec3, still: bool, turns: f32) -> Quat {
    if launched {
        return match vel.try_normalize() {
            Some(dir) if !still => Quat::from_rotation_arc(Vec3::Y, dir),
            _ => Quat::from_rotation_z(FRAC_PI_2),
        };
    }
    let across = vel.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
    Quat::from_axis_angle(across, turns * TAU)
}

fn sync_grenades(
    mut commands: Commands,
    data: Res<Data>,
    fx: Res<ThrowFxData>,
    view: Res<ThrowView>,
    assets: Option<Res<FxAssets>>,
    server: Res<AssetServer>,
    mut grenades: Query<(Entity, &GrenadeFx, &mut Transform)>,
) {
    let Some(assets) = assets else { return };
    let dt = data.tick_dt();
    let blend = view.blend(dt);
    for (e, g, _) in &grenades {
        if !view.flying.iter().any(|f| f.p.id == g.0) {
            commands.entity(e).despawn();
        }
    }
    for f in &view.flying {
        let pos = f.prev.lerp(f.p.pos, if f.landed || f.p.resting { 1.0 } else { blend });
        // Tumbling end over end about an axis across its flight; lying on its side once it rests.
        let still = f.p.resting || f.landed;
        let turns = if still { 0.25 } else { (f.p.age as f32 + blend) * dt * fx.grenade.tumble_rps };
        let rot = if f.p.kind == ThrowKind::Knife {
            let spin = if still { 0.0 } else { (f.p.age as f32 + blend) * dt * data.throwables.knife.spin_rps * TAU };
            knife_rotation(if still { f.launch.vel } else { f.p.vel }, spin)
        } else {
            grenade_rotation(f.p.launched, f.p.vel, still, turns)
        };
        match grenades.iter_mut().find(|(_, g, _)| g.0 == f.p.id) {
            Some((_, _, mut t)) => {
                t.translation = pos;
                t.rotation = rot;
            }
            None if f.p.kind == ThrowKind::Knife => {
                let path = "models/weapons/knife/knife_throw_flight.glb";
                commands.spawn((
                    Name::new("Knife"),
                    GrenadeFx(f.p.id),
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::from_translation(pos).with_rotation(rot).with_scale(Vec3::splat(fx.knife.scale)),
                    Visibility::Inherited,
                    NotShadowCaster,
                    DespawnOnExit(AppState::InGame),
                ));
            }
            None => {
                if let Some((path, centre)) = ItemVisuals::embedded().throw_model(f.p.kind, f.p.launched) {
                    commands
                        .spawn((
                            Name::new("Grenade"),
                            GrenadeFx(f.p.id),
                            Transform::from_translation(pos).with_rotation(rot),
                            Visibility::Inherited,
                            NotShadowCaster,
                            DespawnOnExit(AppState::InGame),
                        ))
                        .with_child(model_scene(&server, path, centre));
                    continue;
                }
                let (mesh, material) = grenade_mesh(&assets, f.p.kind, f.p.launched);
                let mut entity = commands.spawn((
                    Name::new("Grenade"),
                    GrenadeFx(f.p.id),
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::from_translation(pos).with_rotation(rot),
                    NotShadowCaster,
                    DespawnOnExit(AppState::InGame),
                ));
                if f.p.kind == ThrowKind::Molotov {
                    entity.with_child((
                        Mesh3d(assets.rag.clone()),
                        MeshMaterial3d(assets.rag_material.clone()),
                        Transform::from_xyz(0.0, 0.12, 0.0),
                        NotShadowCaster,
                    ));
                }
            }
        }
    }
}

/// A blast on screen: its fireball and smoke materials and its flash.
#[derive(Component)]
struct BlastFx {
    id: ThrowId,
    fire: Handle<ThrowFxMaterial>,
    smoke: Handle<ThrowFxMaterial>,
    light: Entity,
}

#[allow(clippy::too_many_arguments)]
fn sync_blasts(
    mut commands: Commands,
    data: Res<Data>,
    fx: Res<ThrowFxData>,
    view: Res<ThrowView>,
    settings: Option<Res<Settings>>,
    suns: Query<(&DirectionalLight, &GlobalTransform)>,
    ambient: Option<Res<GlobalAmbientLight>>,
    camera: Query<(&GlobalTransform, Option<&Exposure>), With<ViewCamera>>,
    blasts: Query<(Entity, &BlastFx)>,
    mut lights: Query<&mut PointLight>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ThrowFxMaterial>>,
) {
    let look = &fx.blast;
    let (smoke_look, smoke_sim) = blast_smoke_specs(look, &fx.smoke, &data.throwables.smoke);
    for (e, b) in &blasts {
        let age = view.blasts.iter().find(|v| v.id == b.id).map(|v| v.age_s);
        if age.is_none_or(|a| a >= look.life_s()) {
            commands.entity(e).despawn();
        }
    }
    let (eye, exposure) = camera.iter().next().map_or((Vec3::ZERO, Exposure::default().exposure()), |(t, e)| {
        (t.translation(), e.copied().unwrap_or_default().exposure())
    });
    let light = scene_light(&suns, ambient.as_deref(), exposure);
    for v in view.blasts.iter().filter(|v| v.age_s < look.life_s()) {
        let age = v.age_s;
        let fire = blast_fire_uniform(look, &fx.fire, age);
        let (growth, density) = look.smoke(age);
        let mut smoke = smoke_uniform(&smoke_look, growth, density, age, &light, &[]);
        smoke.tint = rgb(look.smoke_tint).extend(look.smoke_opacity);
        match blasts.iter().find(|(_, b)| b.id == v.id) {
            Some((_, b)) => {
                if let Some(mut m) = materials.get_mut(&b.fire) {
                    m.extension.params = fire;
                }
                if let Some(mut m) = materials.get_mut(&b.smoke) {
                    m.extension.params = smoke;
                }
                if let Ok(mut l) = lights.get_mut(b.light) {
                    l.intensity = look.light(age);
                }
            }
            None => {
                let q = preset_index(settings.as_deref());
                let seed = v.id.owner ^ ((v.id.seq as u64) << 48) ^ 0xb1a5;
                let fire_cards = blast_cards(look, q, seed);
                let n = fire_cards.count();
                let fire_mesh = meshes.add(fire_cards.into_mesh(card_indices(0..n)));
                let fire_material = materials.add(ThrowFxMaterial {
                    base: base_material(AlphaMode::Premultiplied),
                    extension: ThrowFxExt { params: fire },
                });
                let puffs = smoke_cards(&smoke_look, &smoke_sim, q, seed, |_| true, |_| 0.0);
                let order = back_to_front(&puffs.centres, eye - v.at);
                let smoke_mesh = meshes.add(puffs.into_mesh(card_indices(order)));
                let smoke_material = materials.add(ThrowFxMaterial {
                    base: base_material(AlphaMode::Blend),
                    extension: ThrowFxExt { params: smoke },
                });
                let c = look.light_color;
                let root = commands
                    .spawn((
                        Name::new("Blast"),
                        Transform::from_translation(v.at),
                        Visibility::default(),
                        DespawnOnExit(AppState::InGame),
                    ))
                    .id();
                commands.spawn((
                    Mesh3d(smoke_mesh),
                    MeshMaterial3d(smoke_material.clone()),
                    Transform::default(),
                    NotShadowCaster,
                    NotShadowReceiver,
                    NoFrustumCulling,
                    ChildOf(root),
                ));
                commands.spawn((
                    Mesh3d(fire_mesh),
                    MeshMaterial3d(fire_material.clone()),
                    Transform::default(),
                    NotShadowCaster,
                    NotShadowReceiver,
                    NoFrustumCulling,
                    ChildOf(root),
                ));
                let flash = commands
                    .spawn((
                        PointLight {
                            color: Color::linear_rgb(c.0, c.1, c.2),
                            intensity: look.light(age),
                            range: look.light_range_m,
                            radius: 0.5,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_translation(Vec3::Y * 0.5),
                        ChildOf(root),
                    ))
                    .id();
                commands.entity(root).insert(BlastFx {
                    id: v.id,
                    fire: fire_material,
                    smoke: smoke_material,
                    light: flash,
                });
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- the EMP and the gas

/// The EMP lane's card kinds (COLOR b; the shader's EMP branch reads them).
pub mod emp_kind {
    /// A spark thrown out from the blast (NORMAL unused; POSITION its unit direction).
    pub const SPARK: f32 = 0.0;
    /// A lightning arc from the blast out (POSITION its end, a share of the reach).
    pub const ARC: f32 = 1.0;
    /// The dome (the unit sphere).
    pub const SHELL: f32 = 4.0;
    /// The flash star at the blast.
    pub const FLASH: f32 = 5.0;
    /// The shock ring on the ground (POSITION the ground under the blast, metres).
    pub const RING: f32 = 6.0;
    /// A short arc crawling from POSITION (metres) along a new direction NORMAL-length long at every strike, jumping
    /// within COLOR r metres of its place (and round the body's axis by COLOR g of the hop).
    pub const CRAWL: f32 = 7.0;
    /// A spark popping off POSITION at NORMAL-length metres a second, again and again, jumping like a crawl.
    pub const POP: f32 = 8.0;
}

/// An EMP pulse's uniform `age_s` after the blast, for a stun reaching `radius_m`. Lanes (throwables.wgsl, EMP):
/// state (2, the shell's growth, its alpha, age), motion (reach, arc width, spark speed, spark size), shape (spark
/// gravity, spark life, spark glow, the arcs' alpha), tint the shell, tint2 the arcs, sun_dir the flash (rgb, its
/// brightness), sun the ring (rgb, its brightness), ambient (the ring's radius, its width, the flash's size, the
/// shell's cel steps), smoke (crawl strike rate, the arcs' strike rate, crawl width, crawl alpha), smoke2 (the
/// shell's front, crawl duty, crawl hop, the shell's field lines), tint3 (pop glow, pop size, pop gravity), fade (the
/// shell's ink, the ring's ink; z stays 0: no soft depth, the ring lies on the ground).
pub fn emp_uniform(look: &EmpLook, radius_m: f32, age_s: f32) -> FxUniform {
    let (flash_m, flash) = look.flash(age_s);
    let (ring_m, ring) = look.ring(radius_m, age_s);
    FxUniform {
        state: Vec4::new(2.0, look.growth(age_s), look.alpha(age_s), age_s),
        motion: Vec4::new(radius_m, look.arc_width_m, look.spark_speed, look.spark_size),
        shape: Vec4::new(look.spark_gravity, look.spark_life_s, look.spark_glow, look.arc_alpha(age_s)),
        tint: rgb(look.shell_tint).extend(look.shell_glow),
        tint2: rgb(look.arc_tint).extend(look.arc_glow),
        sun_dir: rgb(look.flash_tint).extend(flash),
        sun: rgb(look.ring_tint).extend(look.ring_glow * ring),
        ambient: Vec4::new(ring_m, look.ring_width_m, flash_m, look.shell_bands.max(1.0)),
        smoke: Vec4::new(look.zap_hz, look.arc_strike_hz, look.zap_width_m, look.zap_alpha(age_s)),
        smoke2: Vec4::new(look.shell_front, look.zap_duty, 0.0, look.shell_lines),
        tint3: Vec4::new(look.spark_glow, look.spark_size, look.spark_gravity, 0.0),
        fade: Vec4::new(look.shell_ink, look.ring_ink, 0.0, 0.0),
        ..default()
    }
}

/// The static on a stunned robot (or, at `scale` of its sizes with no hop round an axis, on our own gun), `alpha`
/// bright, `t` seconds into its crackle. The EMP lane's crawl and pop lanes (see [`emp_uniform`]).
pub fn static_uniform(look: &StaticLook, alpha: f32, t: f32, scale: f32) -> FxUniform {
    let tint = rgb(look.tint).extend(look.glow);
    FxUniform {
        state: Vec4::new(2.0, 0.0, 0.0, t),
        tint,
        tint2: tint,
        smoke: Vec4::new(look.strike_hz, 0.0, look.arc_width_m * scale, alpha),
        smoke2: Vec4::new(0.0, look.duty, TAU, 0.0),
        tint3: Vec4::new(look.spark_glow, look.spark_size * scale, look.spark_gravity * scale, 0.0),
        ..default()
    }
}

/// The corners of an arc ribbon: across -1..1, along 0 (its start) to 1 (its end).
const ARC_CORNERS: [Vec2; 4] = [Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)];

/// An EMP pulse's cards (mesh space: the blast at the origin). Arcs: ribbons out along a direction (more of them
/// upward and across than down), a share of the reach long; sparks: a direction each is thrown along; the flash
/// star; the shock ring on the ground under the blast (`ground(xz)`: the ground's height over the blast there, or
/// `None` with nothing under it: no ring); and zaps scattered on the ground within `reach_m`, each with a spark.
pub fn emp_cards(
    look: &EmpLook,
    reach_m: f32,
    q: usize,
    seed: u64,
    ground: impl Fn(Vec2) -> Option<f32>,
) -> Cards {
    use emp_kind::*;
    let q = q.min(3);
    let mut rng = SplitMix::from_parts(&[seed, 0x0045_4d50]);
    let mut out = Cards::default();
    let dir = |rng: &mut SplitMix, low: f32| {
        let y = low + (1.0 - low) * rng.next_f32();
        let a = rng.next_f32() * TAU;
        let s = (1.0 - y * y).max(0.0).sqrt();
        Vec3::new(s * a.cos(), y, s * a.sin())
    };
    for _ in 0..look.arcs[q] {
        let d = dir(&mut rng, -0.25) * (0.5 + 0.5 * rng.next_f32());
        out.push(d, Vec3::Y, ARC_CORNERS, [0.0, 0.0, ARC, rng.next_f32()]);
    }
    for _ in 0..look.sparks[q] {
        let d = dir(&mut rng, -0.1);
        out.push(d, Vec3::Y, square(0.5), [0.0, 0.0, SPARK, rng.next_f32()]);
    }
    out.push(Vec3::ZERO, Vec3::Y, square(1.0), [0.0, 0.0, FLASH, rng.next_f32()]);
    if let Some(dy) = ground(Vec2::ZERO) {
        out.push(Vec3::Y * (dy + look.ring_lift_m), Vec3::Y, square(1.0), [0.0, 0.0, RING, rng.next_f32()]);
    }
    for _ in 0..look.zaps[q] {
        let r = reach_m * 0.9 * rng.next_f32().sqrt();
        let a = rng.next_f32() * TAU;
        let (phase, pop_phase) = (rng.next_f32(), rng.next_f32());
        let xz = Vec2::new(r * a.cos(), r * a.sin());
        let Some(dy) = ground(xz) else { continue };
        let p = Vec3::new(xz.x, dy + look.ring_lift_m, xz.y);
        let hop = look.zap_len_m * 0.5;
        out.push(p, Vec3::Y * look.zap_len_m, ARC_CORNERS, [hop, 0.0, CRAWL, phase]);
        out.push(p, Vec3::Y * look.spark_speed * 0.3, square(0.5), [hop, 0.0, POP, pop_phase]);
    }
    out
}

/// The static on a stunned robot (player space, the feet at the origin): arcs crawling over its body (a cylinder,
/// hopping round it) and `gear_share` of them around the gun hand (staying there), and sparks popping off the body.
pub fn static_cards(look: &StaticLook, q: usize, seed: u64) -> Cards {
    use emp_kind::*;
    let q = q.min(3);
    let mut rng = SplitMix::from_parts(&[seed, 0x0053_5443]);
    let mut out = Cards::default();
    let n = look.arcs[q];
    let on_body = |rng: &mut SplitMix| {
        let a = rng.next_f32() * TAU;
        let y = look.height_m * (0.08 + 0.9 * rng.next_f32());
        Vec3::new(look.radius_m * a.cos(), y, look.radius_m * a.sin())
    };
    for i in 0..n {
        let gear = (i as f32 + 0.5) / n.max(1) as f32 <= look.gear_share;
        let (p, color) = if gear {
            let (x, y, z) = look.gear_at;
            (Vec3::new(x, y, z), [look.arc_len_m * 0.5, 0.0, CRAWL, rng.next_f32()])
        } else {
            (on_body(&mut rng), [look.height_m * 0.2, 1.0, CRAWL, rng.next_f32()])
        };
        out.push(p, Vec3::Y * look.arc_len_m, ARC_CORNERS, color);
    }
    for _ in 0..look.sparks[q] {
        let p = on_body(&mut rng);
        out.push(p, Vec3::Y * look.spark_speed, square(0.5), [look.height_m * 0.2, 1.0, POP, rng.next_f32()]);
    }
    out
}

/// The static on our own gun (view space around the hand: the mesh sits at `hand_center`, `hand_depth_m` ahead):
/// `hand_arcs` arcs and `hand_sparks` sparks within `hand_spread_m`, at `hand_scale` of the body's sizes.
pub fn hand_static_cards(look: &StaticLook, seed: u64) -> Cards {
    use emp_kind::*;
    let mut rng = SplitMix::from_parts(&[seed, 0x0048_414e]);
    let mut out = Cards::default();
    let s = look.hand_spread_m;
    let near = |rng: &mut SplitMix| {
        Vec3::new((rng.next_f32() - 0.5) * s, (rng.next_f32() - 0.5) * s, (rng.next_f32() - 0.5) * s * 0.5)
    };
    for _ in 0..look.hand_arcs {
        let p = near(&mut rng);
        out.push(p, Vec3::Y * look.arc_len_m * look.hand_scale, ARC_CORNERS, [s * 0.5, 0.0, CRAWL, rng.next_f32()]);
    }
    for _ in 0..look.hand_sparks {
        let p = near(&mut rng);
        out.push(p, Vec3::Y * look.spark_speed * look.hand_scale, square(0.5), [s * 0.5, 0.0, POP, rng.next_f32()]);
    }
    out
}

/// The EMP's shell: a unit sphere the shader scales to the pulse's reach (COLOR b 4: the shell).
pub fn emp_shell_mesh() -> Mesh {
    let mut m = Sphere::new(1.0).mesh().uv(32, 16);
    let n = m.count_vertices();
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32, 0.0, emp_kind::SHELL, 0.0]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0f32, 0.0]; n]);
    m
}

/// A gas cloud's uniform: how far it has spread (m of squashed distance), how thick it is, its age, and the light.
pub fn gas_uniform(look: &GasLook, spread_m: f32, density: f32, age_s: f32, light: &SceneLight) -> FxUniform {
    FxUniform {
        state: Vec4::new(3.0, spread_m, density, age_s),
        motion: Vec4::new(look.fade_in_m, look.drift_m, look.swirl, look.spin),
        tint: rgb(look.tint).extend(look.opacity),
        tint2: rgb(look.mote_tint).extend(look.mote_alpha),
        sun_dir: light.to_sun.map_or(Vec4::new(0.0, 1.0, 0.0, 0.0), |d| d.extend(1.0)),
        sun: light.sun.extend(0.0),
        ambient: light.ambient.extend(0.0),
        fade: Vec4::new(look.near_fade.0, look.near_fade.1, 0.3, 0.0),
        smoke: Vec4::new(0.0, 0.0, look.noise_scale, look.spin),
        smoke2: Vec4::new(0.0, 0.0, 0.0, look.edge_noise),
        ..default()
    }
}

/// The six neighbours of a gas cell.
fn gas_neighbours(c: GasCell) -> impl Iterator<Item = GasCell> {
    [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]]
        .into_iter()
        .map(move |d: [i8; 3]| [c[0].saturating_add(d[0]), c[1].saturating_add(d[1]), c[2].saturating_add(d[2])])
}

/// How much room each cell of the gas has, in cells: (to the nearest wall, to the gas's edge). A wall is a neighbour
/// outside the gas that `walled(cell, neighbour)` says is behind something solid (a wall, a shut door, the ground);
/// the edge is any neighbour outside the gas (the open air past the cloud too). 1 next to it; a cell no wall bounds
/// has a wall room past any cloud's size.
pub fn gas_room(
    cells: &[GasCell],
    walled: impl Fn(GasCell, GasCell) -> bool,
) -> std::collections::HashMap<GasCell, (u32, u32)> {
    use std::collections::{HashMap, HashSet, VecDeque};
    let set: HashSet<GasCell> = cells.iter().copied().collect();
    let spread = |seeds: Vec<GasCell>| {
        let mut room: HashMap<GasCell, u32> = seeds.iter().map(|c| (*c, 1)).collect();
        let mut queue: VecDeque<GasCell> = seeds.into();
        while let Some(c) = queue.pop_front() {
            let d = room[&c];
            for n in gas_neighbours(c) {
                if set.contains(&n) && !room.contains_key(&n) {
                    room.insert(n, d + 1);
                    queue.push_back(n);
                }
            }
        }
        room
    };
    let outside = |c: &GasCell| gas_neighbours(*c).filter(|n| !set.contains(n)).collect::<Vec<_>>();
    let edge = spread(cells.iter().copied().filter(|c| !outside(c).is_empty()).collect());
    let wall = spread(cells.iter().copied().filter(|c| outside(c).iter().any(|n| walled(*c, *n))).collect());
    cells
        .iter()
        .map(|c| (*c, (wall.get(c).copied().unwrap_or(u32::MAX / 4), edge.get(c).copied().unwrap_or(1))))
        .collect()
}

/// The puffs and motes of a gas cloud (mesh space: its pop point at the origin), over the cells it fills. A puff is as
/// big as its cell's room allows ([`gas_room`]: `2 x room - 1` cells across to the nearest wall, so it stays clear of
/// walls and shut doors, and at most `2 x room + 1` to the open edge, so it ends softly there), within `card_size`;
/// the biggest go first (the middle), then smaller ones fill in toward the walls, each at least `spacing` of their
/// sizes from the rest, up to `cards[q]`. Per puff: COLOR g a shade (jittered), b its cell's distance from the pop (the
/// spread reveals it), a a phase; a mote has r 1. Deterministic.
pub fn gas_cards(
    look: &GasLook,
    spec: &vetf_sim::gas::GasSpec,
    cells: &[GasCell],
    q: usize,
    seed: u64,
    walled: impl Fn(GasCell, GasCell) -> bool,
) -> Cards {
    use std::collections::HashMap;
    let q = q.min(3);
    let c = spec.cell_m;
    let rooms = gas_room(cells, walled);
    let room: HashMap<GasCell, u32> =
        rooms.iter().map(|(k, (wall, edge))| (*k, (2 * wall - 1).min(2 * edge + 1))).collect();
    let size_of = |cell: &GasCell| (room[cell] as f32 * c).clamp(look.card_size.0, look.card_size.1);
    let key = |cell: &GasCell| SplitMix::from_parts(&[seed, cell[0] as u64, cell[1] as u64, cell[2] as u64]).next_f32();
    let mut order: Vec<GasCell> = cells.to_vec();
    order.sort_by(|a, b| room[b].cmp(&room[a]).then(key(a).total_cmp(&key(b))));
    let bucket = look.card_size.1.max(0.1) * 2.0;
    let mut grid: HashMap<(i32, i32, i32), Vec<(Vec3, f32)>> = HashMap::new();
    let cell_of =
        |p: Vec3| ((p.x / bucket).floor() as i32, (p.y / bucket).floor() as i32, (p.z / bucket).floor() as i32);
    let mut out = Cards::default();
    let mut rng = SplitMix::from_parts(&[seed, 0x0047_4153]);
    for cell in &order {
        if out.count() >= look.cards[q] {
            break;
        }
        let size = size_of(cell);
        let jitter = Vec3::new(rng.next_f32() - 0.5, rng.next_f32() - 0.5, rng.next_f32() - 0.5) * c * 0.3;
        let p = vetf_sim::gas::cell_centre(Vec3::ZERO, c, *cell) + jitter;
        let (gx, gy, gz) = cell_of(p);
        let crowded = (-1..=1).any(|dx| {
            (-1..=1).any(|dy| {
                (-1..=1).any(|dz| {
                    grid.get(&(gx + dx, gy + dy, gz + dz))
                        .is_some_and(|v| v.iter().any(|(o, s)| o.distance(p) < look.spacing * (s + size) * 0.5))
                })
            })
        });
        if crowded {
            continue;
        }
        grid.entry((gx, gy, gz)).or_default().push((p, size));
        let shade = 1.0 + (rng.next_f32() * 2.0 - 1.0) * look.value_jitter;
        let dist = vetf_sim::gas::cell_distance(spec, *cell);
        out.push(p, Vec3::Y, square(size * 0.5), [0.0, shade, dist, rng.next_f32()]);
    }
    for _ in 0..look.motes[q] {
        let Some(cell) = cells.get((rng.next_f32() * cells.len() as f32) as usize % cells.len().max(1)) else { break };
        let p = vetf_sim::gas::cell_centre(Vec3::ZERO, c, *cell);
        let dist = vetf_sim::gas::cell_distance(spec, *cell);
        out.push(p, Vec3::Y, square(0.03), [1.0, 1.0, dist, rng.next_f32()]);
    }
    out
}

/// The CPU model of a gas cloud's look (see `transmittance`): how much shows through its puffs along `eye..target`
/// (mesh space: its pop point at the origin), spread out and at full density. A puff's alpha is the shader's: the
/// look's opacity, its near fade and the noise-free puff there, a little thinner toward its edge. The motes are specks
/// and hide nothing.
#[cfg(test)]
pub fn gas_transmittance(look: &GasLook, cards: &Cards, eye: Vec3, target: Vec3) -> f32 {
    transmittance(cards, eye, target, |i, r, _, dist| {
        if cards.colors[i * 4][0] > 0.5 || dist <= look.near_fade.0 {
            return 0.0;
        }
        look.opacity * smoothstep(look.near_fade.0, look.near_fade.1, dist) * puff_density(r) * (1.0 - 0.15 * r)
    })
}

/// An EMP pulse on screen: its shell and arcs, and its flash.
#[derive(Component)]
struct EmpFx {
    id: ThrowId,
    materials: [Handle<ThrowFxMaterial>; 2],
    light: Entity,
}

/// A gas cloud on screen.
#[derive(Component)]
struct GasFx {
    id: ThrowId,
    centres: Vec<Vec3>,
    mesh: Handle<Mesh>,
    material: Handle<ThrowFxMaterial>,
    sorted_for: Vec3,
}

#[allow(clippy::too_many_arguments)]
fn sync_emps(
    mut commands: Commands,
    data: Res<Data>,
    fx: Res<ThrowFxData>,
    view: Res<ThrowView>,
    level: Option<Res<CurrentLevel>>,
    settings: Option<Res<Settings>>,
    emps: Query<(Entity, &EmpFx)>,
    mut lights: Query<&mut PointLight>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ThrowFxMaterial>>,
) {
    let look = &fx.emp;
    let life = look.life_s();
    let reach = data.throwables.emp.radius_m;
    for (e, f) in &emps {
        if !view.emps.iter().any(|v| v.id == f.id && v.age_s < life) {
            commands.entity(e).despawn();
        }
    }
    for v in view.emps.iter().filter(|v| v.age_s < life) {
        let params = emp_uniform(look, reach, v.age_s);
        match emps.iter().find(|(_, f)| f.id == v.id) {
            Some((_, f)) => {
                for m in &f.materials {
                    if let Some(mut m) = materials.get_mut(m) {
                        m.extension.params = params;
                    }
                }
                if let Ok(mut l) = lights.get_mut(f.light) {
                    l.intensity = look.light(v.age_s);
                }
            }
            None => {
                let seed = v.id.owner ^ ((v.id.seq as u64) << 48) ^ 0x0e3b;
                // The ring and the zaps lie on the ground under the blast (none over a drop).
                let ground =
                    |xz: Vec2| level.as_ref().and_then(|l| ground_under(&l.world, v.at, xz, 1.0, look.ring_drop_m));
                let cards = emp_cards(look, reach, preset_index(settings.as_deref()), seed, ground);
                let n = cards.count();
                let card_mesh = meshes.add(cards.into_mesh(card_indices(0..n)));
                let shell_mesh = meshes.add(emp_shell_mesh());
                let material = || ThrowFxMaterial {
                    base: base_material(AlphaMode::Premultiplied),
                    extension: ThrowFxExt { params },
                };
                let (shell_mat, card_mat) = (materials.add(material()), materials.add(material()));
                let root = commands
                    .spawn((
                        Name::new("EMP pulse"),
                        Transform::from_translation(v.at),
                        Visibility::default(),
                        DespawnOnExit(AppState::InGame),
                    ))
                    .id();
                for (mesh, mat) in [(shell_mesh, shell_mat.clone()), (card_mesh, card_mat.clone())] {
                    commands.spawn((
                        Mesh3d(mesh),
                        MeshMaterial3d(mat),
                        Transform::default(),
                        NotShadowCaster,
                        NotShadowReceiver,
                        NoFrustumCulling,
                        ChildOf(root),
                    ));
                }
                let c = look.light_color;
                let light = commands
                    .spawn((
                        PointLight {
                            color: Color::linear_rgb(c.0, c.1, c.2),
                            intensity: look.light(v.age_s),
                            range: look.light_range_m,
                            radius: 0.3,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_translation(Vec3::Y * 0.5),
                        ChildOf(root),
                    ))
                    .id();
                commands.entity(root).insert(EmpFx { id: v.id, materials: [shell_mat, card_mat], light });
            }
        }
    }
}

/// Static crawling over a stunned robot (under its visual root: it follows the body and hides with it).
#[derive(Component)]
struct RobotStatic(Handle<ThrowFxMaterial>);

/// Static crawling over our own gun while we are stunned (under the view camera).
#[derive(Component)]
struct HandStatic(Handle<ThrowFxMaterial>);

/// One crackle of static: its card mesh, in its own material (it carries the stun's strength).
fn static_bundle(
    cards: Cards,
    params: FxUniform,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ThrowFxMaterial>,
) -> (Handle<ThrowFxMaterial>, impl Bundle) {
    let n = cards.count();
    let mesh = meshes.add(cards.into_mesh(card_indices(0..n)));
    let material =
        materials.add(ThrowFxMaterial { base: base_material(AlphaMode::Premultiplied), extension: ThrowFxExt { params } });
    let bundle = (Mesh3d(mesh), MeshMaterial3d(material.clone()), NotShadowCaster, NotShadowReceiver, NoFrustumCulling);
    (material, bundle)
}

/// Static on every stunned robot others see (its replicated stun, `Wounds::emp_s` / `emp_power`): on while the stun
/// lasts, as strong as it, gone when it is over or the robot is down. Our own body is not drawn: we get
/// [`sync_hand_static`] instead.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_robot_static(
    mut commands: Commands,
    fx: Res<ThrowFxData>,
    time: Res<Time>,
    settings: Option<Res<Settings>>,
    players: Query<(Entity, &Vitals, Option<&Children>), (With<super::PlayerVisual>, Without<Controlled>)>,
    statics: Query<&RobotStatic>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ThrowFxMaterial>>,
) {
    let look = &fx.emp.robot;
    let t = time.elapsed_secs();
    for (e, v, children) in &players {
        let alpha = if v.health.dead { 0.0 } else { look.alpha(v.wounds.emp_power, v.wounds.emp_s) };
        let lit = children.into_iter().flatten().copied().find(|c| statics.contains(*c));
        let params = static_uniform(look, alpha, t, 1.0);
        match (alpha > 0.0, lit) {
            (true, Some(c)) => {
                if let Ok(s) = statics.get(c)
                    && let Some(mut m) = materials.get_mut(&s.0)
                {
                    m.extension.params = params;
                }
            }
            (true, None) => {
                let cards = static_cards(look, preset_index(settings.as_deref()), e.to_bits());
                let (material, bundle) = static_bundle(cards, params, &mut meshes, &mut materials);
                commands.spawn((Name::new("EMP static"), RobotStatic(material), bundle, Transform::default(), ChildOf(e)));
            }
            (false, Some(c)) => commands.entity(c).despawn(),
            _ => {}
        }
    }
}

/// Static on our own gun while we are stunned (first person; our body is not drawn).
#[allow(clippy::too_many_arguments)]
fn sync_hand_static(
    mut commands: Commands,
    fx: Res<ThrowFxData>,
    time: Res<Time>,
    me: Query<&Vitals, With<Controlled>>,
    camera: Query<Entity, With<ViewCamera>>,
    own: Query<(Entity, &HandStatic)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ThrowFxMaterial>>,
) {
    let look = &fx.emp.robot;
    let alpha = me
        .iter()
        .next()
        .filter(|v| !v.health.dead)
        .map_or(0.0, |v| look.alpha(v.wounds.emp_power, v.wounds.emp_s));
    let mut params = static_uniform(look, alpha, time.elapsed_secs(), look.hand_scale);
    // Around the hand, it never hops round an axis.
    params.smoke2.z = 0.0;
    match (alpha > 0.0, own.iter().next(), camera.iter().next()) {
        (true, Some((_, s)), _) => {
            if let Some(mut m) = materials.get_mut(&s.0) {
                m.extension.params = params;
            }
        }
        (true, None, Some(cam)) => {
            let (material, bundle) = static_bundle(hand_static_cards(look, 0x4a4d), params, &mut meshes, &mut materials);
            let (x, y) = look.hand_center;
            commands.spawn((
                Name::new("EMP static (own gun)"),
                HandStatic(material),
                bundle,
                Transform::from_xyz(x, y, -look.hand_depth_m),
                ChildOf(cam),
            ));
        }
        (false, Some((e, _)), _) => commands.entity(e).despawn(),
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_gases(
    mut commands: Commands,
    data: Res<Data>,
    fx: Res<ThrowFxData>,
    view: Res<ThrowView>,
    level: Option<Res<CurrentLevel>>,
    settings: Option<Res<Settings>>,
    suns: Query<(&DirectionalLight, &GlobalTransform)>,
    ambient: Option<Res<GlobalAmbientLight>>,
    camera: Query<(&GlobalTransform, Option<&Exposure>), With<ViewCamera>>,
    mut gases: Query<(Entity, &mut GasFx)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ThrowFxMaterial>>,
) {
    let look = &fx.gas;
    let spec = &data.throwables.gas;
    let dt = data.tick_dt();
    let (eye, exposure) = camera.iter().next().map_or((Vec3::ZERO, Exposure::default().exposure()), |(t, e)| {
        (t.translation(), e.copied().unwrap_or_default().exposure())
    });
    let light = scene_light(&suns, ambient.as_deref(), exposure);
    for (e, g) in &gases {
        if !view.gases.iter().any(|v| v.cloud.id == g.id) {
            commands.entity(e).despawn();
        }
    }
    let blend = view.blend(dt);
    for v in &view.gases {
        let cloud = &v.cloud;
        let age_s = (cloud.age as f32 + blend) * dt;
        let params = gas_uniform(look, cloud.spread_m(spec, dt), cloud.density(spec, dt), age_s, &light);
        match gases.iter_mut().find(|(_, g)| g.id == cloud.id) {
            Some((_, mut g)) => {
                if let Some(mut m) = materials.get_mut(&g.material) {
                    m.extension.params = params;
                }
                let dir = (eye - cloud.at).normalize_or_zero();
                if dir.angle_between(g.sorted_for) > fx.smoke.resort_deg.to_radians()
                    && let Some(mut mesh) = meshes.get_mut(&g.mesh)
                {
                    mesh.insert_indices(Indices::U32(card_indices(back_to_front(&g.centres, eye - cloud.at))));
                    g.sorted_for = dir;
                }
            }
            None => {
                let seed = cloud.id.owner ^ ((cloud.id.seq as u64) << 48) ^ 0x6a5;
                // A wall between a cell and a neighbour outside the gas: something solid there, or in the way.
                let walled = |a: GasCell, b: GasCell| {
                    let (pa, pb) = (cell_centre(cloud.at, spec.cell_m, a), cell_centre(cloud.at, spec.cell_m, b));
                    level.as_ref().is_none_or(|l| l.world.solid_at(pb) || !l.world.line_of_sight(pa, pb))
                };
                let q = preset_index(settings.as_deref());
                let cards = gas_cards(look, spec, &cloud.cells, q, seed, walled);
                let centres = cards.centres.clone();
                let mesh = meshes.add(cards.into_mesh(card_indices(back_to_front(&centres, eye - cloud.at))));
                let material = materials
                    .add(ThrowFxMaterial { base: base_material(AlphaMode::Blend), extension: ThrowFxExt { params } });
                commands.spawn((
                    Name::new("Gas cloud"),
                    GasFx {
                        id: cloud.id,
                        centres,
                        mesh: mesh.clone(),
                        material: material.clone(),
                        sorted_for: (eye - cloud.at).normalize_or_zero(),
                    },
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::from_translation(cloud.at),
                    NotShadowCaster,
                    NotShadowReceiver,
                    NoFrustumCulling,
                    DespawnOnExit(AppState::InGame),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_keeps_owner_team_colour_for_every_viewer_and_ffa_is_neutral() {
        let neutral = Vec3::splat(0.5);
        for palette in crate::settings::TeamColours::ALL {
            let mut settings = Settings::default();
            settings.hud.team_colours = *palette;
            let a = smoke_team_tint(Some(Team::A), 7, Some(7), Some(&settings), neutral);
            let b = smoke_team_tint(Some(Team::B), 7, Some(8), Some(&settings), neutral);
            assert_ne!(a, b);
            assert_eq!(b, smoke_team_tint(Some(Team::B), 7, Some(7), Some(&settings), neutral));
            assert_eq!(a, smoke_team_tint(None, 7, Some(7), Some(&settings), neutral));
            assert_eq!(neutral, smoke_team_tint(None, 7, Some(8), Some(&settings), neutral));
        }
    }
    use vetf_sim::GameData;

    fn data() -> (ThrowFxData, GameData) {
        (ThrowFxData::embedded(), GameData::embedded())
    }

    #[test]
    fn the_data_file_parses_and_matches_the_one_on_disk() {
        let d = ThrowFxData::embedded();
        let on_disk =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data/throwable_fx.ron"))
                .unwrap();
        assert_eq!(ron::from_str::<ThrowFxData>(&on_disk).unwrap(), d);
        for q in 0..4 {
            assert!(d.smoke.cards[q] > 0 && d.fire.flames[q] > 0);
            // Bounded GPU work: at most 280 puffs (the dome is twice the old cloud's volume), small enough that
            // together they cover no more than the old big ones did (104 puffs up to 3.6 m on ULTRA).
            assert!(d.smoke.cards[q] <= 280, "bounded GPU work: {} puffs", d.smoke.cards[q]);
            let size = d.smoke.card_size.1 * (d.smoke.cards[SIZE_PRESET] as f32 / d.smoke.cards[q] as f32).sqrt();
            assert!(d.smoke.cards[q] as f32 * size * size <= 104.0 * 3.6 * 3.6, "{q}: {size} m puffs");
            if q > 0 {
                assert!(d.smoke.cards[q] >= d.smoke.cards[q - 1]);
            }
        }
        assert!(d.smoke.near_fade.0 < d.smoke.near_fade.1);
        // The procedural puff (playtest round 4: "fluffy"): a soft ground contact, a desaturated team tint, a
        // thick base, a ragged top and rim, lit as a ball.
        let s = &d.smoke;
        assert!(s.ground_fade_m > 0.1 && s.ground_fade_m < 1.0, "soft, but no gap under the cloud");
        assert!((0.2..=0.8).contains(&s.desaturate) && s.base_bias > 1.0);
        assert!((0.0..1.0).contains(&s.top_thin) && (0.0..1.0).contains(&s.rim_thin));
        assert!(s.noise_scale > 0.5 && s.edge_noise > 0.0 && s.edge_noise < 1.0);
        assert!((0.0..1.0).contains(&s.self_shadow) && (0.3..=1.0).contains(&s.under_shade));
        assert!((0.5..=1.0).contains(&s.rim_dark), "a soft rim, not a dark outline");
        let t = &d.smoke.tunnel;
        assert!(t.refill_s <= t.life_s && t.life_s <= 4.0, "a couple of seconds, then it refills");
        assert!(t.radius_m > 0.2 && t.radius_m < 1.5);
    }

    /// The puffs fill the cloud's dome: inside it (half an ellipsoid on the ground, `radius_m` across and
    /// `height_m` tall), none under the ground, about as many as the preset says; fewer puffs on LOW are bigger so
    /// the cloud stays as covered. Deterministic. Thick at the base: most puffs low, and the thickest (their normal's
    /// length is their opacity) low in the middle; thinner at the top and the rim (a ragged silhouette).
    #[test]
    fn puffs_fill_the_cloud() {
        let (fx, g) = data();
        let sim = &g.throwables.smoke;
        let flat = |_: Vec2| 0.0;
        let all = smoke_cards(&fx.smoke, sim, 2, 7, |_| true, flat);
        assert_eq!(all.count(), fx.smoke.cards[2]);
        assert_eq!(all.positions.len(), all.count() * 4);
        for c in &all.centres {
            let e = Vec3::new(c.x / sim.radius_m, c.y / sim.height_m, c.z / sim.radius_m).length();
            assert!(e <= 1.0 + 1e-4, "inside the dome: {c}");
            assert!(c.y > 0.0, "above its ground: {c}");
        }
        let covered = |cards: &Cards| cards.uv1.iter().step_by(4).map(|o| (o[0] * 2.0).powi(2)).sum::<f32>();
        let low = smoke_cards(&fx.smoke, sim, 0, 7, |_| true, flat);
        assert!(low.count() < all.count());
        let ratio = covered(&low) / covered(&all);
        assert!((0.75..1.33).contains(&ratio), "LOW covers about as much: {ratio}");
        assert_eq!(smoke_cards(&fx.smoke, sim, 2, 7, |_| true, flat).positions, all.positions, "deterministic");
        // Shaded puffs carry the sun share.
        let shaded = smoke_cards(&fx.smoke, sim, 2, 7, |_| false, flat);
        assert!(shaded.colors.iter().all(|c| (c[0] - fx.smoke.sun_shade).abs() < 1e-6));
        // Darker at the bottom than at the top, on average.
        let avg = |f: &dyn Fn(f32) -> bool, k: usize| {
            let v: Vec<f32> = all
                .colors
                .iter()
                .zip(&all.normals)
                .zip(&all.positions)
                .filter(|(_, p)| f(p[1]))
                .map(|((c, n), _)| if k < 4 { c[k] } else { Vec3::from(*n).length() })
                .collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        let h = sim.height_m;
        assert!(avg(&|y| y < 1.0, 1) < avg(&|y| y > h * 0.55, 1), "darker low");
        // Thick at the base.
        let below = all.centres.iter().filter(|c| c.y < h * 0.5).count();
        assert!(below as f32 > all.count() as f32 * 0.65, "most puffs low: {below} of {}", all.count());
        assert!(avg(&|y| y < 1.0, 4) > avg(&|y| y > h * 0.55, 4) + 0.15, "thinner at the top");
        let opacity = |c: &Vec3| all.normals[all.centres.iter().position(|d| d == c).unwrap() * 4];
        let (rim, mid): (Vec<&Vec3>, Vec<&Vec3>) =
            all.centres.iter().filter(|c| c.y < 1.0).partition(|c| Vec2::new(c.x, c.z).length() > sim.radius_m * 0.75);
        let mean = |v: &[&Vec3]| v.iter().map(|c| Vec3::from(opacity(c)).length()).sum::<f32>() / v.len().max(1) as f32;
        assert!(!rim.is_empty() && mean(&rim) < mean(&mid) - 0.1, "thinner at the rim: {} {}", mean(&rim), mean(&mid));
    }

    /// Playtest round 4 ("down on the ground, not an orb floating above it"): each puff keeps to the ground under its
    /// own place (a slope, a dip): it rests on that ground, carries it to the shader (COLOR b) for its soft fade there,
    /// and the ground is kept within the dome's skirt below the base (over a drop) and a quarter of its height above.
    #[test]
    fn the_puffs_follow_the_ground_under_them() {
        let (fx, g) = data();
        let sim = &g.throwables.smoke;
        let slope = |xz: Vec2| 0.12 * xz.x - 0.05 * xz.y;
        let on = smoke_cards(&fx.smoke, sim, 2, 4, |_| true, slope);
        let flat = smoke_cards(&fx.smoke, sim, 2, 4, |_| true, |_| 0.0);
        for (i, (c, f)) in on.centres.iter().zip(&flat.centres).enumerate() {
            let under = slope(Vec2::new(c.x, c.z)).clamp(-sim.skirt_m, sim.height_m * 0.25);
            assert!((c.y - f.y - under).abs() < 1e-4, "{c} keeps its height over the ground under it");
            assert_eq!(on.colors[i * 4][2], under);
            let half = on.uv1[i * 4 + 2][0];
            assert!(c.y - under >= half * 0.6 - 1e-4, "rests on it: {c}");
            assert!(c.y - under <= sim.height_m, "{c}");
        }
        // A drop: the puffs go down the skirt and no further.
        let cliff = smoke_cards(&fx.smoke, sim, 2, 4, |_| true, |xz: Vec2| if xz.x > 2.0 { -9.0 } else { 0.0 });
        assert!(cliff.colors.iter().all(|c| c[2] >= -sim.skirt_m));
        assert!(cliff.colors.iter().any(|c| c[2] == -sim.skirt_m));
    }

    /// Playtest round 4 ("down on the ground, not an orb floating above it"): the cloud is a low dome on its ground
    /// point, its lowest puffs resting on it and its widest part at the ground (puffs within a metre of it reach out
    /// to its rim); its puffs fill the very dome the simulation hides sight with (`vetf_sim::throwable::Smoke::clip`
    /// at full size), so what hides you is what you see, and a line just over the ground past the outermost low puffs
    /// is hidden too. Many small puffs, smaller than the old 2.2 to 3.6 m ones.
    #[test]
    fn the_cloud_sits_on_the_ground_and_matches_its_sight_blocking() {
        let (fx, g) = data();
        let sim = &g.throwables.smoke;
        let all = smoke_cards(&fx.smoke, sim, 2, 9, |_| true, |_| 0.0);
        let lowest = all.centres.iter().map(|c| c.y).fold(f32::MAX, f32::min);
        assert!(lowest <= fx.smoke.card_size.1 * 0.5, "the lowest puffs rest on the ground: {lowest}");
        assert!(fx.smoke.card_size.1 < 2.2 && fx.smoke.cards[2] > 88, "smaller orbs, more of them");
        let reach = all.centres.iter().filter(|c| c.y < 1.0).map(|c| Vec2::new(c.x, c.z).length()).fold(0.0, f32::max);
        assert!(reach > sim.radius_m * 0.8, "widest at the ground: {reach}");
        // The simulation's cloud at full size, on the same ground point.
        let base = Vec3::new(3.0, 1.0, -4.0);
        let smoke = vetf_sim::throwable::Smoke {
            id: vetf_sim::throwable::ThrowId { owner: 1, seq: 1 },
            at: base,
            age: (sim.rise_s.max(sim.grow_s) * 120.0) as u32 + 1,
        };
        let dt = 1.0 / 120.0;
        let centre = smoke.centre(sim, dt);
        assert!((centre - (base + Vec3::Y * sim.height_m * 0.5)).length() < 1e-3, "{centre}");
        for c in &all.centres {
            // A line through each puff's middle crosses the simulation's cloud.
            let p = base + *c;
            assert!(
                smoke.clip(sim, dt, p - Vec3::X * 0.01, p + Vec3::X * 0.01, 1.0).is_some(),
                "{c} outside the sight cloud"
            );
        }
        let ground_line = (base + Vec3::new(-20.0, 0.3, reach), base + Vec3::new(20.0, 0.3, reach));
        assert!(smoke.clip(sim, dt, ground_line.0, ground_line.1, 1.0).is_some(), "the low rim hides too");
        // Young, it is a low blanket: spread out before it rises.
        let young = vetf_sim::throwable::Smoke { age: (sim.grow_s * 60.0) as u32, ..smoke };
        let c = young.centre(sim, dt);
        assert!(c.y - base.y < sim.height_m * 0.4, "it starts low on the ground: {c}");
        assert!(young.rise(sim, dt) < young.growth(sim, dt));
    }

    /// The fire's cards (playtest round 4: "doesn't cover the full area visually that it damages"; then "the flames
    /// look kind of bad still"): flame tongues stand evenly over the whole burning disc to its edge, their foot on
    /// the ground, tall in the middle and low at the edge; embers and smoke wisps among them; the scorch covers every
    /// point of the disc. On a slope every card keeps to the ground under its place, the scorch tilted with it.
    #[test]
    fn flames_stand_on_the_fire_and_embers_rise_from_it() {
        let (fx, g) = data();
        let sim = &g.throwables.molotov;
        let look = &fx.fire;
        let c = fire_cards(look, sim, 2, 3, |_| Some(0.0));
        let kind = |cards: &Cards, i: usize| cards.colors[i * 4][2];
        let count = |k: f32| (0..c.flames.count()).filter(|i| kind(&c.flames, *i) == k).count();
        assert_eq!((count(0.0), count(1.0), count(3.0)), (look.flames[2], look.embers[2], look.wisps[2]));
        assert_eq!(c.flames.count(), look.flames[2] + look.embers[2] + look.wisps[2]);
        assert!(c.scorch.count() >= look.ground_cards[2]);
        assert!((0..c.scorch.count()).all(|i| kind(&c.scorch, i) == 2.0));
        let r = sim.radius_m;
        let mut flames = Vec::new();
        for (i, p) in c.flames.centres.iter().enumerate() {
            assert!(Vec2::new(p.x, p.z).length() <= r, "{p}");
            if kind(&c.flames, i) == 0.0 {
                // A flame's foot is on the ground: its lower corners at height 0; its UV 0 at the foot, 1 at the tip.
                assert_eq!(p.y, 0.0);
                assert_eq!(c.flames.uv1[i * 4][1], 0.0);
                assert!(c.flames.uv1[i * 4 + 2][1] > 0.3, "it stands up");
                assert_eq!((c.flames.uv0[i * 4][1], c.flames.uv0[i * 4 + 2][1]), (0.0, 1.0));
                flames.push((*p, c.flames.uv1[i * 4 + 2][1]));
            }
        }
        // To the edge of the burning disc and evenly over it (about half in its outer half by area).
        let far = flames.iter().map(|(p, _)| p.length()).fold(0.0, f32::max);
        assert!(far >= r * 0.9, "to the edge: {far} of {r}");
        let outer = flames.iter().filter(|(p, _)| p.length() > r / 2f32.sqrt()).count() as f32 / flames.len() as f32;
        assert!((0.4..=0.6).contains(&outer), "evenly: {outer} in the outer half");
        // Tall in the middle, low and licking at the edge.
        let mean = |inner: bool| {
            let v: Vec<f32> = flames.iter().filter(|(p, _)| (p.length() < r * 0.4) == inner).map(|(_, h)| *h).collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        assert!(mean(true) > mean(false) * 1.3, "taller in the middle: {} vs {}", mean(true), mean(false));
        // The scorch covers every point of the disc.
        let ground: Vec<(Vec3, f32)> =
            (0..c.scorch.count()).map(|i| (c.scorch.centres[i], c.scorch.uv1[i * 4 + 2][0])).collect();
        for i in -10..=10 {
            for j in -10..=10 {
                let q = Vec3::new(i as f32, 0.0, j as f32) * (r / 10.0);
                if q.length() <= r {
                    assert!(ground.iter().any(|(p, h)| (q - *p).length() <= *h * 0.8), "the scorch misses {q}");
                }
            }
        }
        // On a slope.
        let on = fire_cards(look, sim, 2, 3, |xz: Vec2| Some(0.2 * xz.x));
        let pairs =
            on.flames.centres.iter().zip(&c.flames.centres).chain(on.scorch.centres.iter().zip(&c.scorch.centres));
        for (a, b) in pairs {
            assert!((a.y - b.y - 0.2 * b.x).abs() < 1e-4, "{a} vs {b}");
        }
        let tilt = Vec3::new(-0.2, 1.0, 0.0).normalize();
        assert!(on.scorch.normals.iter().all(|n| (Vec3::from(*n) - tilt).length() < 1e-3), "the scorch lies on it");
        // Burn-out: full while burning, fading at the end and once doused.
        assert_eq!(fire_alpha(look, sim, 1.0, None), 1.0);
        assert!(fire_alpha(look, sim, sim.burn_s - look.fade_s * 0.5, None) < 0.6);
        assert_eq!(fire_alpha(look, sim, 1.0, Some(look.fade_s)), 0.0);
    }

    /// The damage area is what you see: fire shows exactly on ground where feet burn (`Fire::burns`: within the
    /// radius, from `follow_m` below the burst point to `height_m` above it). Off a drop past `follow_m`, or up a wall
    /// past `height_m`, there is no fire on screen and no burning; down a step within `follow_m` and on a low ledge
    /// there are both, on that ground. `fire_ground` finds it in the level.
    #[test]
    fn what_burns_is_what_shows() {
        use vetf_sim::movement::collision::BrushKind;
        use vetf_sim::throwable::Fire;
        let (fx, g) = data();
        let sim = &g.throwables.molotov;
        let dt = g.tick_dt();
        let r = sim.radius_m;
        // The fire burst at the origin (the trace stops a hair over a surface): x > 1 m drops 2 m away, z > 1 m is a 0.9 m ledge, z < -1 m a step 0.4 m down
        // (within follow_m), and a 3 m wall stands at x < -2 m.
        let mut world = CollisionWorld::default();
        let mut solid = |min: Vec3, max: Vec3| world.push(Brush::cuboid(min, max, BrushKind::Solid));
        solid(Vec3::new(-9.0, -3.0, -9.0), Vec3::new(9.0, -2.0, 9.0));
        solid(Vec3::new(-9.0, -2.0, -9.0), Vec3::new(1.0, -0.4, 9.0));
        solid(Vec3::new(-9.0, -0.4, -1.0), Vec3::new(1.0, 0.0, 9.0));
        solid(Vec3::new(-9.0, 0.0, 1.0), Vec3::new(1.0, 0.9, 9.0));
        solid(Vec3::new(-9.0, 0.0, -9.0), Vec3::new(-2.0, 3.0, 9.0));
        let truth = |xz: Vec2| -> Option<f32> {
            if xz.x < -2.0 {
                None
            } else if xz.x > 1.0 {
                Some(-2.0)
            } else if xz.y > 1.0 {
                Some(0.9)
            } else if xz.y < -1.0 {
                Some(-0.4)
            } else {
                Some(0.0)
            }
        };
        let fire = Fire { id: ThrowId { owner: 1, seq: 1 }, at: Vec3::ZERO, age: (sim.spread_s / dt) as u32 + 2 };
        for i in -12..=12 {
            for j in -12..=12 {
                let xz = Vec2::new(i as f32, j as f32) * 0.25 + Vec2::splat(0.01);
                let found = fire_ground(&world, Vec3::ZERO, xz, sim);
                match truth(xz) {
                    Some(h) if (-sim.follow_m..=sim.height_m).contains(&h) => {
                        let h2 = found.expect("ground in range");
                        assert!((h2 - h).abs() < 1e-2, "{xz}: {h2} vs {h}");
                        let inside = xz.length() <= r;
                        assert_eq!(fire.burns(sim, dt, Vec3::new(xz.x, h, xz.y)), inside, "{xz}: feet on it burn");
                    }
                    Some(h) => {
                        assert_eq!(found, None, "{xz}: too far down ({h})");
                        assert!(!fire.burns(sim, dt, Vec3::new(xz.x, h, xz.y)), "{xz}: feet down there do not burn");
                    }
                    None => assert_eq!(found, None, "{xz}: inside the wall"),
                }
            }
        }
        // The cards: only where feet burn, on that ground.
        let c = fire_cards(&fx.fire, sim, 2, 8, |xz| fire_ground(&world, Vec3::ZERO, xz, sim));
        for (i, p) in c.flames.centres.iter().enumerate() {
            let xz = Vec2::new(p.x, p.z);
            let h = truth(xz).unwrap();
            let lift = if c.flames.colors[i * 4][2] == 1.0 { 0.1 } else { 0.0 };
            assert!((p.y - lift - h).abs() < 1e-2, "{p} on its ground {h}");
            assert!(fire.burns(sim, dt, Vec3::new(p.x, h, p.z)), "{p} shows fire where feet burn");
        }
        for p in &c.scorch.centres {
            assert!(fire.burns(sim, dt, *p), "{p}: scorch where feet burn");
        }
        let shown = |f: &dyn Fn(&Vec3) -> bool| c.flames.centres.iter().any(f);
        assert!(shown(&|p| p.z > 1.2 && (p.y - 0.9).abs() < 1e-2), "flames on the low ledge");
        assert!(shown(&|p| p.z < -1.2 && (p.y + 0.4).abs() < 1e-2), "flames down the step");
        assert!(!shown(&|p| p.x > 1.0 || p.x < -2.0), "none off the drop or in the wall");
    }

    /// The burn's size curve: the flames flare up past their size early, settle back to it, sag a little and die
    /// down at the end; the scorch's glow cools after the fire and the burnt mark stays a while, then fades.
    #[test]
    fn the_flames_flare_up_settle_and_die_down() {
        let (fx, g) = data();
        let (look, sim) = (&fx.fire, &g.throwables.molotov);
        let at = |t: f32| fire_intensity(look, sim, t);
        assert!(at(0.0) < 0.5, "it catches small: {}", at(0.0));
        let peak = (0..30).map(|k| at(k as f32 * look.flare_s / 30.0)).fold(0.0, f32::max);
        assert!(peak > 1.2 && (peak - look.flare).abs() < 0.05, "it flares up: {peak}");
        assert!((at(look.flare_s) - 1.0).abs() < 0.02, "settled: {}", at(look.flare_s));
        let late = sim.burn_s - look.die_s;
        assert!((at(late) - look.sag).abs() < 0.02 && look.sag < 1.0, "sagged: {}", at(late));
        assert!((at(sim.burn_s) - look.die_size).abs() < 0.02, "died down: {}", at(sim.burn_s));
        for k in 1..100 {
            let t = k as f32 * sim.burn_s / 100.0;
            if t > look.flare_s {
                assert!(at(t) <= at(t - sim.burn_s / 100.0) + 1e-4, "never grows again after it settles: {t}");
            }
        }
        // The scorch.
        assert_eq!(scorch_after(look, 0.0), (1.0, 1.0));
        let (cool, a) = scorch_after(look, look.cool_s * 0.5);
        assert!(cool > 0.0 && cool < 1.0 && a == 1.0);
        assert_eq!(scorch_after(look, look.cool_s), (0.0, 1.0), "cold, still there");
        assert_eq!(scorch_after(look, look.scorch_hold_s).1, 1.0);
        assert_eq!(scorch_after(look, look.scorch_hold_s + look.scorch_fade_s).1, 0.0, "gone");
        assert!(look.cool_s < look.scorch_hold_s && look.scorch_max >= 2);
        // The uniform's fire lanes.
        let u = fire_uniform(look, 0.5, 0.8, 2.0, 1.1, 0.7);
        assert_eq!((u.state, u.smoke), (Vec4::new(1.0, 0.5, 0.8, 2.0), Vec4::new(1.1, look.wind.0, look.wind.1, 0.7)));
        assert_eq!(u.sun_dir.truncate(), rgb(look.core_tint));
        assert_eq!(u.sun, rgb(look.edge_tint).extend(look.lick));
        assert_eq!(u.tint3, rgb(look.wisp_tint).extend(look.lick_speed));
        assert_eq!(u.tunnel, rgb(look.char_tint).extend(look.char_opacity));
    }

    /// A 40 mm blast flashes out at once and burns away within its burn time, its smoke billows out and thins away,
    /// its flash dies; all of it within the time the view keeps a blast. The fireball's flames fill their ball and
    /// stand up; there are as many as the preset asks for.
    #[test]
    fn a_blast_flashes_burns_off_and_its_smoke_thins_away() {
        let (fx, g) = data();
        let b = &fx.blast;
        assert!(b.life_s() < crate::throwables::BLAST_KEEP_S, "the view keeps a blast long enough");
        assert!(b.fire_growth(0.0) == 0.0 && b.fire_growth(b.grow_s) == 1.0);
        assert_eq!(b.fire_alpha(0.0), 1.0);
        assert!(b.fire_alpha(b.burn_s * 0.5) < 1.0 && b.fire_alpha(b.burn_s * 0.5) > 0.0);
        assert_eq!(b.fire_alpha(b.burn_s), 0.0);
        assert_eq!(b.light(0.0), b.light_lumens);
        assert_eq!(b.light(b.light_s), 0.0);
        let (grown, thick) = b.smoke(b.smoke_grow_s);
        assert_eq!((grown, thick), (1.0, 1.0));
        assert_eq!(b.smoke(b.life_s()).1, 0.0, "thinned away");
        let u = blast_fire_uniform(b, &fx.fire, 0.1);
        assert_eq!(u.state.x, 1.0, "the fire lanes of the shader");
        for q in 0..4 {
            let c = blast_cards(b, q, 11);
            assert_eq!(c.count(), b.flames[q] + b.embers[q]);
            for (i, p) in c.centres.iter().enumerate() {
                assert!(p.length() <= b.fire_radius_m + 1e-3, "{p}");
                if c.colors[i * 4][2] < 0.5 {
                    assert!(c.uv1[i * 4 + 2][1] > 0.2, "a flame stands up");
                }
            }
        }
        // The smoke is the clouds' look made smaller, darker and fewer, sitting on what the blast hit.
        let (look, sim) = blast_smoke_specs(b, &fx.smoke, &g.throwables.smoke);
        assert_eq!((look.cards, look.tint), (b.smoke_cards, b.smoke_tint));
        assert!(sim.radius_m < g.throwables.smoke.radius_m && sim.lift_m > 0.0);
        let puffs = smoke_cards(&look, &sim, 2, 5, |_| true, |_| 0.0);
        assert!(puffs.centres.iter().all(|p| p.y >= -sim.lift_m), "never under the ground");
        assert_eq!(look.ground_fade_m, 0.0, "a blast in the air has no ground to fade toward");
        // A round flies nose first; at rest it lies on its side.
        let nose = grenade_rotation(true, Vec3::new(0.0, 0.0, -40.0), false, 0.0) * Vec3::Y;
        assert!((nose - Vec3::NEG_Z).length() < 1e-4, "{nose}");
        let lying = grenade_rotation(true, Vec3::ZERO, true, 0.0) * Vec3::Y;
        assert!(lying.y.abs() < 1e-4, "{lying}");
    }

    /// The cards draw back to front: the farthest first.
    #[test]
    fn cards_sort_back_to_front() {
        let centres = [Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, 1.0)];
        let order = back_to_front(&centres, Vec3::new(0.0, 0.0, 10.0));
        assert_eq!(order, vec![0, 2, 1]);
        assert_eq!(card_indices(order)[..6], [0, 1, 2, 0, 2, 3]);
    }

    /// The uniform carries the cloud's state and at most TUNNELS bullet lines, each with how open it is.
    #[test]
    fn the_uniform_carries_the_tunnels() {
        let (fx, _) = data();
        let light = SceneLight { to_sun: Some(Vec3::Y), sun: Vec3::ONE, ambient: Vec3::splat(0.5) };
        let lines: Vec<(Vec3, Vec3, f32)> = (0..12).map(|i| (Vec3::ZERO, Vec3::X * i as f32, 0.5)).collect();
        let u = smoke_uniform(&fx.smoke, 0.5, 1.0, 3.0, &light, &lines);
        assert_eq!(u.fade.w, TUNNELS as f32);
        assert_eq!(u.tunnel_a[1].w, 0.5);
        assert_eq!(u.tunnel_b[3].x, 3.0);
        assert_eq!((u.state.y, u.state.z, u.state.w), (0.5, 1.0, 3.0));
        assert_eq!(u.sun_dir, Vec4::new(0.0, 1.0, 0.0, 1.0));
        let none = smoke_uniform(&fx.smoke, 1.0, 1.0, 3.0, &SceneLight::default(), &[]);
        assert_eq!((none.fade.w, none.sun_dir.w), (0.0, 0.0));
        // The procedural puff's lanes.
        let s = &fx.smoke;
        assert_eq!(u.smoke, Vec4::new(0.5, s.ground_fade_m, s.noise_scale, s.spin));
        assert_eq!(u.smoke2, Vec4::new(s.rim_dark, s.self_shadow, s.under_shade, s.edge_noise));
    }

    /// The EMP's pulse (throwables round, "make the emp vfx good"): its shell grows to the stun's reach (so the look
    /// shows how far it got) and fades; the shock ring's front runs out to the same reach and fades; the flash pops
    /// and is gone; all of it, the lingering zaps too, over within the time the view keeps a pulse. The cards: the
    /// arcs reach out from the blast within the reach, the sparks are thrown every way, as many as the preset asks
    /// for; one flash; a ring on the ground when there is ground under the blast and none over a drop; the zaps lie
    /// on the ground within the reach. The shell mesh carries the shader's attributes.
    #[test]
    fn the_emp_pulse_grows_to_its_reach_and_fades() {
        let (fx, g) = data();
        let e = &fx.emp;
        let reach = g.throwables.emp.radius_m;
        assert!(e.life_s() < crate::throwables::EMP_KEEP_S, "the view keeps a pulse long enough");
        assert_eq!(e.growth(0.0), 0.0);
        assert_eq!(e.growth(e.expand_s), 1.0);
        assert_eq!(e.alpha(0.0), 1.0);
        assert_eq!(e.alpha(e.shell_s), 0.0);
        assert_eq!(e.light(e.light_s), 0.0);
        // The ring: out to the reach exactly, bright at first, gone once faded.
        assert_eq!(e.ring(reach, 0.0), (0.0, 1.0));
        assert!((e.ring(reach, e.ring_s).0 - reach).abs() < 1e-4 && e.ring(reach, e.ring_s).1 == 1.0);
        assert!((e.ring(reach, 5.0).0 - reach).abs() < 1e-4, "never past the reach");
        assert!(e.ring(reach, e.ring_s + e.ring_fade_s).1 < 1e-6, "faded out");
        // The flash: full size and brightness at its peak, gone after flash_s; short (under a quarter second).
        let (size, bright) = e.flash(e.flash_s * 0.2);
        assert!((size - e.flash_size_m).abs() < 1e-4 && (bright - e.flash_glow).abs() < 1e-4);
        assert_eq!(e.flash(e.flash_s), (0.0, 0.0));
        assert!(e.flash_s < 0.25);
        assert_eq!(e.arc_alpha(0.0), 1.0);
        assert_eq!(e.arc_alpha(e.arc_s), 0.0);
        assert_eq!(e.zap_alpha(0.0), 1.0);
        assert_eq!(e.zap_alpha(e.zap_s), 0.0);
        let u = emp_uniform(e, reach, 0.1);
        assert_eq!((u.state.x, u.motion.x), (2.0, reach), "the EMP lanes, the stun's reach");
        assert_eq!(u.fade.z, 0.0, "no soft depth: the ring lies on the ground");
        let kind = |c: &Cards, i: usize| c.colors[i * 4][2];
        let count = |c: &Cards, k: f32| (0..c.count()).filter(|i| kind(c, *i) == k).count();
        let flat = |_: Vec2| Some(-0.05);
        for q in 0..4 {
            let c = emp_cards(e, reach, q, 9, flat);
            assert_eq!(count(&c, emp_kind::ARC), e.arcs[q]);
            assert_eq!(count(&c, emp_kind::SPARK), e.sparks[q]);
            assert_eq!(count(&c, emp_kind::FLASH), 1);
            assert_eq!(count(&c, emp_kind::RING), 1);
            assert_eq!(count(&c, emp_kind::CRAWL), e.zaps[q]);
            assert_eq!(count(&c, emp_kind::POP), e.zaps[q]);
            for (i, p) in c.centres.iter().enumerate() {
                let k = kind(&c, i);
                if k == emp_kind::ARC || k == emp_kind::SPARK {
                    assert!(p.length() <= 1.0 + 1e-4, "{p}");
                }
                if k == emp_kind::ARC {
                    assert!(p.length() >= 0.5 - 1e-4, "an arc reaches out: {p}");
                    assert_eq!((c.uv0[i * 4][1], c.uv0[i * 4 + 2][1]), (0.0, 1.0), "from the blast out");
                }
                if k == emp_kind::RING || k == emp_kind::CRAWL {
                    assert!((p.y - (-0.05 + e.ring_lift_m)).abs() < 1e-5, "on the ground: {p}");
                    assert!(p.xz().length() <= reach, "within the reach: {p}");
                }
            }
        }
        let over_a_drop = emp_cards(e, reach, 2, 9, |_| None);
        assert_eq!(count(&over_a_drop, emp_kind::RING) + count(&over_a_drop, emp_kind::CRAWL), 0, "no ground");
        let shell = emp_shell_mesh();
        assert!(shell.attribute(Mesh::ATTRIBUTE_COLOR).is_some() && shell.attribute(Mesh::ATTRIBUTE_UV_1).is_some());
    }

    /// The static on a stunned robot: none without a stun, as strong as the stun (at least `min_alpha`), fading out
    /// over its last `fade_s`. Its arcs lie on the body (within its cylinder, from the feet up to its height) or
    /// around the gun hand (the gear share), its sparks on the body, as many as the preset asks for; our own gun's
    /// static stays within its spread of the hand. Deterministic.
    #[test]
    fn the_static_crawls_over_a_stunned_robot_and_its_gear() {
        let (fx, _) = data();
        let s = &fx.emp.robot;
        assert_eq!(s.alpha(1.0, 0.0), 0.0);
        assert_eq!(s.alpha(0.0, 3.0), 0.0);
        assert_eq!(s.alpha(1.0, 3.0), 1.0);
        assert_eq!(s.alpha(0.1, 3.0), s.min_alpha, "a weak stun still crackles");
        assert!((s.alpha(1.0, s.fade_s * 0.5) - 0.5).abs() < 1e-5, "fading out");
        let (gx, gy, gz) = s.gear_at;
        let gear = Vec3::new(gx, gy, gz);
        for q in 0..4 {
            let c = static_cards(s, q, 7);
            assert_eq!(c.centres, static_cards(s, q, 7).centres, "deterministic");
            let crawls: Vec<usize> = (0..c.count()).filter(|i| c.colors[i * 4][2] == emp_kind::CRAWL).collect();
            assert_eq!(crawls.len(), s.arcs[q]);
            assert_eq!(c.count() - crawls.len(), s.sparks[q]);
            let mut on_gear = 0;
            for (i, p) in c.centres.iter().enumerate() {
                if p.distance(gear) < 1e-5 {
                    on_gear += 1;
                    assert_eq!(c.colors[i * 4][1], 0.0, "gear static stays on the gun");
                } else {
                    assert!((p.xz().length() - s.radius_m).abs() < 1e-4, "on the body: {p}");
                    assert!(p.y > 0.0 && p.y <= s.height_m, "{p}");
                }
            }
            assert!(on_gear >= 1 && on_gear < s.arcs[q], "some on the gun, most on the body ({on_gear})");
        }
        let h = hand_static_cards(s, 3);
        assert_eq!(h.count(), s.hand_arcs + s.hand_sparks);
        assert!(h.centres.iter().all(|p| p.length() <= s.hand_spread_m), "around the hand");
        let u = static_uniform(s, 0.8, 1.0, s.hand_scale);
        assert_eq!((u.state.x, u.smoke.w), (2.0, 0.8), "the EMP lane, as strong as the stun");
        assert!((u.smoke.z - s.arc_width_m * s.hand_scale).abs() < 1e-6, "scaled to the hand");
    }

    /// throwables.wgsl compiles and validates (naga, as Bevy builds it, with every vertex attribute on): the smoke,
    /// fire, EMP (its dome, flash, ring, arcs, static) and gas lanes. Bevy's PBR imports are stood in for by stubs
    /// with the same names and shapes.
    #[test]
    fn the_throwables_shader_compiles() {
        use naga_oil::compose::{
            ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderDefValue, ShaderLanguage, ShaderType,
        };
        let stubs = [
            (
                "mesh_functions.wgsl",
                "#define_import_path bevy_pbr::mesh_functions
                fn get_world_from_local(instance_index: u32) -> mat4x4<f32> {
                    return mat4x4<f32>(vec4<f32>(1.0, 0.0, 0.0, 0.0), vec4<f32>(0.0, 1.0, 0.0, 0.0),
                        vec4<f32>(0.0, 0.0, 1.0, 0.0), vec4<f32>(f32(instance_index), 0.0, 0.0, 1.0));
                }",
            ),
            (
                "mesh_view_bindings.wgsl",
                "#define_import_path bevy_pbr::mesh_view_bindings
                struct View { world_from_view: mat4x4<f32>, world_position: vec3<f32> };
                @group(0) @binding(0) var<uniform> view: View;",
            ),
            (
                "view_transformations.wgsl",
                "#define_import_path bevy_pbr::view_transformations
                fn position_world_to_clip(p: vec3<f32>) -> vec4<f32> { return vec4<f32>(p, 1.0); }
                fn depth_ndc_to_view_z(z: f32) -> f32 { return -z; }",
            ),
            (
                "forward_io.wgsl",
                "#define_import_path bevy_pbr::forward_io
                struct Vertex {
                    @builtin(instance_index) instance_index: u32,
                    @location(0) position: vec3<f32>,
                    @location(1) normal: vec3<f32>,
                    @location(2) uv: vec2<f32>,
                    @location(3) uv_b: vec2<f32>,
                    @location(5) color: vec4<f32>,
                };
                struct VertexOutput {
                    @builtin(position) position: vec4<f32>,
                    @location(0) world_position: vec4<f32>,
                    @location(1) world_normal: vec3<f32>,
                    @location(2) uv: vec2<f32>,
                    @location(3) uv_b: vec2<f32>,
                    @location(5) color: vec4<f32>,
                    @location(6) @interpolate(flat) instance_index: u32,
                };
                struct FragmentOutput { @location(0) color: vec4<f32> };",
            ),
            (
                "pbr_types.wgsl",
                "#define_import_path bevy_pbr::pbr_types
                const STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT: u32 = 256u;
                struct StandardMaterial { flags: u32 };
                struct PbrInput { material: StandardMaterial, world_position: vec4<f32>, frag_coord: vec4<f32> };
                fn pbr_input_new() -> PbrInput {
                    return PbrInput(StandardMaterial(0u), vec4<f32>(0.0), vec4<f32>(0.0));
                }",
            ),
            (
                "pbr_functions.wgsl",
                "#define_import_path bevy_pbr::pbr_functions
                #import bevy_pbr::pbr_types::PbrInput
                fn main_pass_post_lighting_processing(pbr_input: PbrInput, c: vec4<f32>) -> vec4<f32> { return c; }",
            ),
        ];
        let mut composer = Composer::default();
        for (path, source) in stubs {
            let added = composer.add_composable_module(ComposableModuleDescriptor {
                source,
                file_path: path,
                language: ShaderLanguage::Wgsl,
                ..Default::default()
            });
            if let Err(e) = added {
                panic!("{path}: {}", e.emit_to_string(&composer));
            }
        }
        let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/shaders/throwables.wgsl"))
            .expect("throwables.wgsl");
        let defs = ["VERTEX_UVS_A", "VERTEX_UVS_B", "VERTEX_COLORS", "VERTEX_OUTPUT_INSTANCE_INDEX"]
            .into_iter()
            .map(|d| (d.to_string(), ShaderDefValue::Bool(true)))
            .chain([("MATERIAL_BIND_GROUP".to_string(), ShaderDefValue::UInt(2))])
            .collect();
        let module = composer
            .make_naga_module(NagaModuleDescriptor {
                source: &source,
                file_path: "shaders/throwables.wgsl",
                shader_type: ShaderType::Wgsl,
                shader_defs: defs,
                ..Default::default()
            })
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&composer)));
        let mut v = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
        v.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(module.entry_points.iter().any(|e| e.name == "vertex"));
        assert!(module.entry_points.iter().any(|e| e.name == "fragment"));
    }

    /// The gas's puffs (throwables round): in a room they fill the cloud with no big gaps, each small enough to stay
    /// clear of the walls (a puff near a wall is small, one in the middle big), within the preset's budget; the motes
    /// are in the gas; each puff carries its cell's distance so the spread reveals it; deterministic.
    #[test]
    fn the_gas_puffs_fill_the_cloud_and_stay_clear_of_the_walls() {
        use vetf_sim::gas::{cell_centre, flood_fill};
        use vetf_sim::movement::collision::BrushKind;
        let (fx, g) = data();
        let (look, spec) = (&fx.gas, &g.throwables.gas);
        // A 6 x 5 x 2.5 m room, its door shut.
        let mut w = CollisionWorld::default();
        let mut solid = |min: Vec3, max: Vec3| w.push(Brush::cuboid(min, max, BrushKind::Solid));
        solid(Vec3::new(-30.0, -1.0, -30.0), Vec3::new(30.0, 0.0, 30.0));
        solid(Vec3::new(-3.2, 0.0, -2.7), Vec3::new(-3.0, 2.5, 2.7));
        solid(Vec3::new(3.0, 0.0, -2.7), Vec3::new(3.2, 2.5, 2.7));
        solid(Vec3::new(-3.2, 0.0, -2.7), Vec3::new(3.2, 2.5, -2.5));
        solid(Vec3::new(-3.2, 0.0, 2.5), Vec3::new(3.2, 2.5, 2.7));
        solid(Vec3::new(-3.2, 2.5, -2.7), Vec3::new(3.2, 2.7, 2.7));
        let at = Vec3::new(-1.0, 0.0, 0.3);
        let cells = flood_fill(spec, &w, at);
        assert!(cells.len() > 100);
        let walled = |a: GasCell, b: GasCell| {
            let (pa, pb) = (cell_centre(at, spec.cell_m, a), cell_centre(at, spec.cell_m, b));
            w.solid_at(pb) || !w.line_of_sight(pa, pb)
        };
        let room: std::collections::HashMap<GasCell, u32> =
            gas_room(&cells, walled).into_iter().map(|(k, (wall, _))| (k, wall)).collect();
        let cards = gas_cards(look, spec, &cells, 2, 4, walled);
        assert_eq!(gas_cards(look, spec, &cells, 2, 4, walled).positions, cards.positions, "deterministic");
        let puffs: Vec<usize> = (0..cards.count()).filter(|i| cards.colors[i * 4][0] < 0.5).collect();
        assert!(!puffs.is_empty() && puffs.len() <= look.cards[2]);
        let c = spec.cell_m;
        for &i in &puffs {
            let p = at + cards.centres[i];
            let half = cards.uv1[i * 4 + 2][0];
            // Its cell, its room: the card reaches no further than the room it has (a little jitter allowed).
            let cell = vetf_sim::gas::cell_of(at, c, p).unwrap();
            let r = room.get(&cell).copied().unwrap_or(1) as f32;
            assert!(half <= ((r - 0.5) * c).max(look.card_size.0 * 0.5) + c * 0.2, "{p}: {half} m in a room of {r}");
            // Inside the room.
            assert!(p.x > -3.0 && p.x < 3.0 && p.z > -2.5 && p.z < 2.5 && p.y < 2.5, "{p}");
            assert!((cards.colors[i * 4][2] - vetf_sim::gas::cell_distance(spec, cell)).abs() < 1e-4);
        }
        // No big gaps: every cell is near a puff (within its size).
        for cell in &cells {
            let q = cell_centre(at, c, *cell);
            let near = puffs.iter().any(|&i| (at + cards.centres[i]).distance(q) <= cards.uv1[i * 4 + 2][0] * 2.0 + c);
            assert!(near, "a gap at {q}");
        }
        // Big in the middle, small at the walls.
        let biggest = puffs.iter().map(|&i| cards.uv1[i * 4 + 2][0]).fold(0.0, f32::max);
        let smallest = puffs.iter().map(|&i| cards.uv1[i * 4 + 2][0]).fold(f32::MAX, f32::min);
        assert!(biggest > smallest * 1.5, "{smallest} .. {biggest}");
        for i in (0..cards.count()).filter(|i| cards.colors[i * 4][0] > 0.5) {
            let p = at + cards.centres[i];
            assert!(cells.contains(&vetf_sim::gas::cell_of(at, c, p).unwrap()), "a mote in the gas: {p}");
        }
        let u = gas_uniform(look, 2.0, 0.5, 1.0, &SceneLight::default());
        assert_eq!((u.state.x, u.state.y, u.state.z), (3.0, 2.0, 0.5), "the gas lanes");
    }

    /// Full-size clouds on flat ground on preset `q` (a few seeds), for the look's tests.
    fn clouds(look: &SmokeLook, sim: &SmokeSpec, q: usize) -> Vec<Cards> {
        [9u64, 21, 33, 45].iter().map(|s| smoke_cards(look, sim, q, *s, |_| true, |_| 0.0)).collect()
    }

    /// The smoke's look before DIRECTION_LOG 32 (its puffs as painted, the old fill, height bias, rim and near fade).
    fn old_smoke(look: &SmokeLook) -> SmokeLook {
        SmokeLook {
            thickness: 1.0,
            card_size: (1.2, 2.1),
            fill: 0.9,
            base_bias: 1.8,
            rim_thin: 0.45,
            near_fade: (0.5, 1.4),
            ..look.clone()
        }
    }

    /// Heights over the ground from a player's knees to their head (m).
    const BODY: &[f32] = &[0.3, 0.6, 1.0, 1.3, 1.6, 2.0];

    /// How much shows through the middle of full-size clouds on preset `q` from outside (worst, mean): lines straight
    /// through and off-centre (up to 3 m) at `heights` over the ground, both ways across.
    fn through_the_middle(look: &SmokeLook, sim: &SmokeSpec, q: usize, density: f32, heights: &[f32]) -> (f32, f32) {
        let (mut worst, mut sum, mut n) = (0.0f32, 0.0, 0);
        for cards in clouds(look, sim, q) {
            for &y in heights {
                for z in [-3.0f32, -1.5, 0.0, 1.5, 3.0] {
                    for (a, b) in [
                        (Vec3::new(-25.0, y, z), Vec3::new(25.0, y, z)),
                        (Vec3::new(z, y, -25.0), Vec3::new(z, y, 25.0)),
                    ] {
                        let t = smoke_transmittance(look, &cards, density, a, b);
                        worst = worst.max(t);
                        sum += t;
                        n += 1;
                    }
                }
            }
        }
        (worst, sum / n as f32)
    }

    /// DIRECTION_LOG 32 ("the smokes should look more dense"): a smoke grenade is a wall of cover. Through its middle
    /// from outside nothing shows, from the knees to a standing player's head, straight through or off-centre, on
    /// every preset (the old look let up to three quarters through in places), and over the head next to nothing;
    /// inside, a few metres of it hide what is beyond (about a tenth shows 4 m out, the old look a third). Its edge
    /// stays soft (`the_look_agrees_with_the_sight_rule`).
    #[test]
    fn a_smoke_is_a_wall_of_cover() {
        let (fx, g) = data();
        let (look, sim) = (&fx.smoke, &g.throwables.smoke);
        for q in 0..4 {
            // From the knees to a standing player's head: shut.
            let (worst, mean) = through_the_middle(look, sim, q, 1.0, BODY);
            assert!(worst < 0.15 && mean < 0.002, "preset {q}: {worst} at worst, {mean} on average shows through");
            // Over the head, where it thins toward its top: still a wall, a chink here and there.
            let (_, mean) = through_the_middle(look, sim, q, 1.0, &[2.4]);
            assert!(mean < 0.03, "preset {q} over the head: {mean} on average");
        }
        let (old_worst, old_mean) = through_the_middle(&old_smoke(look), sim, 2, 1.0, BODY);
        assert!(old_worst > 0.3 && old_mean > 0.02, "the old look showed through: {old_worst}, {old_mean}");
        // Inside: from a few places in the cloud at eye height, every way round.
        let inside = |look: &SmokeLook, dist: f32| {
            let (mut sum, mut n) = (0.0, 0);
            for cards in clouds(look, sim, 2) {
                for eye in [Vec3::new(0.7, 1.6, -0.4), Vec3::new(-2.0, 1.6, 1.5), Vec3::new(1.0, 1.1, 3.0)] {
                    for k in 0..16 {
                        let a = k as f32 * TAU / 16.0;
                        sum +=
                            smoke_transmittance(look, &cards, 1.0, eye, eye + Vec3::new(a.cos(), 0.0, a.sin()) * dist);
                        n += 1;
                    }
                }
            }
            sum / n as f32
        };
        let (at_4, at_6) = (inside(look, 4.0), inside(look, 6.0));
        assert!(at_4 < 0.15 && at_6 < 0.1, "inside, 4 m: {at_4}, 6 m: {at_6}");
        assert!(inside(&old_smoke(look), 4.0) > 0.25, "the old look let a third through 4 m out");
    }

    /// The look agrees with the simulation's sight rule (`vetf_sim::throwable::Smoke::hides`, which the bots and the
    /// markers use): a line the simulation hides shows almost nothing (on average under a tenth, and fewer than one
    /// in ten more than half see-through, at the soft rim), where the old look let a fifth through on average and one
    /// in six lines more than half; a line through the cloud that it lets past (a graze, under `sight_chord_m` inside
    /// it) shows more than half of what is behind: the rule lets go inside the look's soft edge. As the cloud thins,
    /// the simulation stops hiding (`sight_min_density`) when the look's middle lets about a fifth through, not while
    /// it is still a wall; while it hides, the middle stays shut.
    #[test]
    fn the_look_agrees_with_the_sight_rule() {
        use vetf_sim::throwable::{Smoke, ThrowId};
        let (fx, g) = data();
        let (look, sim) = (&fx.smoke, &g.throwables.smoke);
        let dt = 1.0 / 60.0;
        let full = Smoke { id: ThrowId { owner: 1, seq: 1 }, at: Vec3::ZERO, age: ((sim.rise_s + 1.0) / dt) as u32 };
        assert_eq!(full.density(sim, dt), 1.0);
        let judge = |look: &SmokeLook, q: usize| {
            let (mut hidden, mut hidden_n, mut clear, mut open, mut open_n) = (0.0, 0, 0, 0.0, 0);
            for cards in clouds(look, sim, q) {
                for y in [0.3f32, 0.6, 1.0, 1.3, 1.6, 1.9, 2.2, 2.5, 2.8, 3.1] {
                    for k in 0..30 {
                        let z = k as f32 * 0.25;
                        for (a, b) in [
                            (Vec3::new(-25.0, y, z), Vec3::new(25.0, y, z)),
                            (Vec3::new(-z, y, -25.0), Vec3::new(-z, y, 25.0)),
                        ] {
                            let t = smoke_transmittance(look, &cards, 1.0, a, b);
                            if full.hides(sim, dt, a, b) {
                                hidden += t;
                                hidden_n += 1;
                                clear += usize::from(t > 0.5);
                            }
                        }
                    }
                    // Grazes: lines through the cloud's rim for less than `sight_chord_m`.
                    let r = sim.radius_m * (1.0 - (y / sim.height_m).powi(2)).sqrt();
                    for chord in [0.4, 0.8, 1.1] {
                        let z = (r * r - chord * chord / 4.0).sqrt();
                        for (a, b) in [
                            (Vec3::new(-25.0, y, z), Vec3::new(25.0, y, z)),
                            (Vec3::new(-z, y, -25.0), Vec3::new(-z, y, 25.0)),
                        ] {
                            assert!(!full.hides(sim, dt, a, b) && full.clip(sim, dt, a, b, 1.0).is_some());
                            open += smoke_transmittance(look, &cards, 1.0, a, b);
                            open_n += 1;
                        }
                    }
                }
            }
            (hidden / hidden_n as f32, clear as f32 / hidden_n as f32, open / open_n as f32)
        };
        for q in 0..4 {
            let (hidden, clear, open) = judge(look, q);
            assert!(hidden < 0.1 && clear < 0.1, "preset {q}: a hidden line shows {hidden} ({clear} see-through)");
            // The rule lets go inside the look's soft edge, where more than half of what is behind shows.
            assert!(open > 0.5, "preset {q}: a graze shows {open}");
        }
        let (old_hidden, old_clear, old_open) = judge(&old_smoke(look), 2);
        assert!(old_open > 0.9, "the old look's grazes: {old_open}");
        assert!(old_hidden > 0.15 && old_clear > 0.12, "the old look: {old_hidden} ({old_clear} see-through)");
        // Thinning out: the sight rule lets go when the middle shows about a fifth, not before.
        let (_, at_threshold) = through_the_middle(look, sim, 2, sim.sight_min_density, BODY);
        let (_, hiding) = through_the_middle(look, sim, 2, (sim.sight_min_density * 2.4).min(1.0), BODY);
        assert!((0.1..0.3).contains(&at_threshold), "as it lets go, the middle shows {at_threshold}");
        assert!(hiding < 0.03, "while it hides, the middle shows {hiding}");
    }

    /// The thickness closes a puff's middle and keeps its edge soft; the uniform carries it, and the blast's passing
    /// smoke and the thermal picture draw puffs as painted (the thermal picture of a cloud is as it always was).
    #[test]
    fn thickness_closes_the_middle_and_keeps_the_edge_soft() {
        let (fx, g) = data();
        let look = &fx.smoke;
        let k = look.thickness;
        assert!(k >= 3.0, "a wall of cover: {k}");
        assert!(
            (thicken(0.3, 1.0) - 0.3).abs() < 1e-6 && thicken(0.0, k) == 0.0 && (thicken(1.0, k) - 1.0).abs() < 1e-6
        );
        let mut last = 0.0;
        for i in 1..=20 {
            let a = thicken(i as f32 / 20.0, k);
            assert!(a >= last && a >= i as f32 / 20.0, "monotone, never thinner");
            last = a;
        }
        assert!(thicken(look.opacity * puff_density(0.0), k) > 0.99, "the middle is shut");
        assert!(thicken(look.opacity * puff_density(0.9), k) < 0.1, "the edge stays soft");
        let u = smoke_uniform(look, 1.0, 1.0, 3.0, &SceneLight::default(), &[]);
        assert_eq!(u.tunnel.z, k);
        let (blast, _) = blast_smoke_specs(&fx.blast, look, &g.throwables.smoke);
        assert_eq!(blast.thickness, 1.0, "a blast's passing puff is as painted");
        let mut t = u;
        thermal_smoke(&mut t, 0.2);
        assert_eq!(t.tunnel.z, 1.0);
        assert!((t.tint.w - u.tint.w * 0.2).abs() < 1e-6);
    }

    /// DIRECTION_LOG 32 ("the gas less dense should not be used as a smoke"): the gas is a thin, see-through haze.
    /// Filled in the open (its widest, about 15 m across), on every preset, about half of what is behind it still shows
    /// through its whole width at body height (it used to show nothing: a smoke), so a player is seen through it; yet
    /// it tints what is behind it (a danger zone, not invisible), and its motes glint in it. From inside it, 6 m out
    /// shows most of what is there.
    #[test]
    fn the_gas_is_a_thin_haze_not_a_smoke() {
        use vetf_sim::gas::{cell_centre, flood_fill};
        use vetf_sim::movement::collision::BrushKind;
        let (fx, g) = data();
        let (look, spec) = (&fx.gas, &g.throwables.gas);
        let mut w = CollisionWorld::default();
        w.push(Brush::cuboid(Vec3::new(-40.0, -1.0, -40.0), Vec3::new(40.0, 0.0, 40.0), BrushKind::Solid));
        let cells = flood_fill(spec, &w, Vec3::ZERO);
        let walled = |a: GasCell, b: GasCell| {
            let (pa, pb) = (cell_centre(Vec3::ZERO, spec.cell_m, a), cell_centre(Vec3::ZERO, spec.cell_m, b));
            w.solid_at(pb) || !w.line_of_sight(pa, pb)
        };
        let across = |look: &GasLook, cards: &Cards| {
            let (mut least, mut sum, mut n) = (1.0f32, 0.0, 0);
            for y in [0.5f32, 1.0, 1.6] {
                for z in [0.0f32, 2.0, 4.0] {
                    for (a, b) in [
                        (Vec3::new(-25.0, y, z), Vec3::new(25.0, y, z)),
                        (Vec3::new(z, y, -25.0), Vec3::new(z, y, 25.0)),
                    ] {
                        let t = gas_transmittance(look, cards, a, b);
                        least = least.min(t);
                        sum += t;
                        n += 1;
                    }
                }
            }
            (least, sum / n as f32)
        };
        for q in 0..4 {
            let cards = gas_cards(look, spec, &cells, q, 4, walled);
            let (least, mean) = across(look, &cards);
            assert!(least > 0.35 && mean > 0.45, "preset {q}: through it shows {mean} ({least} at least)");
            assert!(mean < 0.85, "preset {q}: a danger zone you can see, {mean} shows through");
            let motes = (0..cards.count()).filter(|i| cards.colors[i * 4][0] > 0.5).count();
            assert!(motes >= look.motes[q] / 2 && look.motes[q] >= 40, "preset {q}: {motes} motes");
            let eye = Vec3::new(0.3, 1.6, 0.2);
            let out = gas_transmittance(look, &cards, eye, eye + Vec3::X * 6.0);
            assert!(out > 0.6, "preset {q}: from inside, 6 m out shows {out}");
        }
        // The old gas was a smoke.
        let old = GasLook { opacity: 0.7, ..look.clone() };
        let (_, old_mean) = across(&old, &gas_cards(&old, spec, &cells, 2, 4, walled));
        assert!(old_mean < 0.05, "the old gas hid what was behind it: {old_mean}");
        // Thin, in a colour that reads: a toxic green-yellow, brighter than the old dark olive.
        let (r, gr, b) = look.tint;
        assert!(look.opacity <= 0.12 && gr > r && r > b && gr >= 0.5, "{:?} at {}", look.tint, look.opacity);
        // In it, the view is tinted but a target stays readable: a light blur that only softens (a slow lens focused
        // past arm's length), lighter grime.
        let st = &fx.status;
        assert!(st.gas_f_stops >= 2.0 && st.gas_focus_m >= 1.5 && st.gas_grime_alpha <= 0.5, "{st:?}");
        assert!(st.gas_tint_alpha > 0.1, "you know you are in it");
    }

    /// The shader compiles and validates (naga, as Bevy builds it), its vertex and fragment entry points both,
    /// with and without a depth prepass and under MSAA. Bevy's own modules are stood in for by stubs with the same
    /// signatures (`mesh_functions`, the view, `forward_io`, `pbr_types`, `pbr_functions`, `prepass_utils`).
    #[test]
    fn the_shader_compiles() {
        use naga_oil::compose::{
            ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderDefValue, ShaderLanguage, ShaderType,
        };
        use std::collections::HashMap;
        const STUBS: &[&str] = &[
            "#define_import_path bevy_pbr::mesh_functions
            @group(1) @binding(0) var<storage> meshes: array<mat4x4<f32>>;
            fn get_world_from_local(instance_index: u32) -> mat4x4<f32> { return meshes[instance_index]; }",
            "#define_import_path bevy_pbr::mesh_view_bindings
            struct View { world_position: vec3<f32>, world_from_view: mat4x4<f32>, clip_from_world: mat4x4<f32>, exposure: f32 }
            @group(0) @binding(0) var<uniform> view: View;",
            "#define_import_path bevy_pbr::view_transformations
            #import bevy_pbr::mesh_view_bindings::view
            fn position_world_to_clip(world_pos: vec3<f32>) -> vec4<f32> { return view.clip_from_world * vec4(world_pos, 1.0); }
            fn depth_ndc_to_view_z(ndc_depth: f32) -> f32 { return -0.1 / ndc_depth; }",
            "#define_import_path bevy_pbr::forward_io
            struct Vertex {
                @builtin(instance_index) instance_index: u32,
            #ifdef VERTEX_POSITIONS
                @location(0) position: vec3<f32>,
            #endif
            #ifdef VERTEX_NORMALS
                @location(1) normal: vec3<f32>,
            #endif
            #ifdef VERTEX_UVS_A
                @location(2) uv: vec2<f32>,
            #endif
            #ifdef VERTEX_UVS_B
                @location(3) uv_b: vec2<f32>,
            #endif
            #ifdef VERTEX_COLORS
                @location(5) color: vec4<f32>,
            #endif
            };
            struct VertexOutput {
                @builtin(position) position: vec4<f32>,
                @location(0) world_position: vec4<f32>,
                @location(1) world_normal: vec3<f32>,
            #ifdef VERTEX_UVS_A
                @location(2) uv: vec2<f32>,
            #endif
            #ifdef VERTEX_UVS_B
                @location(3) uv_b: vec2<f32>,
            #endif
            #ifdef VERTEX_COLORS
                @location(5) color: vec4<f32>,
            #endif
            #ifdef VERTEX_OUTPUT_INSTANCE_INDEX
                @location(6) @interpolate(flat) instance_index: u32,
            #endif
            }
            struct FragmentOutput { @location(0) color: vec4<f32>, }",
            "#define_import_path bevy_pbr::pbr_types
            struct StandardMaterial { base_color: vec4<f32>, flags: u32, }
            struct PbrInput { material: StandardMaterial, world_position: vec4<f32>, frag_coord: vec4<f32>, is_orthographic: bool, }
            const STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT: u32 = 1u << 8u;
            const STANDARD_MATERIAL_FLAGS_ALPHA_MODE_ADD: u32 = 4u << 29u;
            fn pbr_input_new() -> PbrInput {
                var p: PbrInput;
                p.material.base_color = vec4(1.0);
                p.material.flags = 0u;
                return p;
            }",
            "#define_import_path bevy_pbr::pbr_functions
            #import bevy_pbr::pbr_types
            fn main_pass_post_lighting_processing(pbr_input: pbr_types::PbrInput, input_color: vec4<f32>) -> vec4<f32> {
                return input_color * f32(pbr_input.material.flags & 1u);
            }",
            "#define_import_path bevy_pbr::prepass_utils
            @group(0) @binding(9) var depth_prepass_texture: texture_depth_2d;
            fn prepass_depth(frag_coord: vec4<f32>, sample_index: u32) -> f32 {
                return textureLoad(depth_prepass_texture, vec2<i32>(frag_coord.xy), 0);
            }",
        ];
        let source =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/shaders/throwables.wgsl"))
                .expect("throwables.wgsl");
        let base = ["VERTEX_POSITIONS", "VERTEX_NORMALS", "VERTEX_UVS_A", "VERTEX_UVS_B", "VERTEX_COLORS"];
        for extra in [&[][..], &["DEPTH_PREPASS"][..], &["DEPTH_PREPASS", "MULTISAMPLED"][..]] {
            let mut defs: HashMap<String, ShaderDefValue> =
                base.iter().chain(extra).map(|d| (d.to_string(), ShaderDefValue::Bool(true))).collect();
            defs.insert("MATERIAL_BIND_GROUP".into(), ShaderDefValue::UInt(3));
            let mut composer = Composer::default();
            for (i, stub) in STUBS.iter().enumerate() {
                composer
                    .add_composable_module(ComposableModuleDescriptor {
                        source: stub,
                        file_path: &format!("stub_{i}.wgsl"),
                        language: ShaderLanguage::Wgsl,
                        shader_defs: defs.clone(),
                        ..Default::default()
                    })
                    .unwrap_or_else(|e| panic!("stub {i}: {e:?}"));
            }
            let module = composer
                .make_naga_module(NagaModuleDescriptor {
                    source: &source,
                    file_path: "shaders/throwables.wgsl",
                    shader_type: ShaderType::Wgsl,
                    shader_defs: defs,
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("{extra:?}: {}", e.emit_to_string(&composer)));
            let mut v =
                naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
            v.validate(&module).unwrap_or_else(|e| panic!("{extra:?}: {e:?}"));
            let entries: Vec<&str> = module.entry_points.iter().map(|e| e.name.as_str()).collect();
            assert!(entries.contains(&"vertex") && entries.contains(&"fragment"), "{entries:?}");
        }
    }
}
