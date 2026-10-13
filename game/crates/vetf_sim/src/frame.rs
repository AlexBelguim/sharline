//! Frames (DIRECTION_LOG 24): the robot body a player picks in the loadout. Each frame carries its own passive and
//! ultimate and a few stat modifiers (max HP, move speed, hitbox profile). Frames are not role classes: a new one is
//! added whenever there is a good idea for a gimmick.
//!
//! Adding a frame:
//! 1. An entry in `game/assets/data/frames.ron`: id, name, model, modifiers, passive, ultimate and description. A
//!    frame built from passives and ultimates that exist needs nothing else.
//! 2. A new gimmick: a variant of [`Passive`] or [`UltimateKind`] with its numbers (checked in [`FramesFile::validate`]),
//!    and its behaviour in one small module: in this crate when it changes gameplay (deterministic, run by the host;
//!    the hooks are [`AbilityState`] for the ultimate's charge and the host's `frames` systems in `val_etf`), or in
//!    `val_etf/src/frames/` when only its player sees it (REARVIEW's mirror, `frames/mirror.rs`).
//!
//! The halo stays the armor (DIRECTION_LOG 24): a frame never changes the halo, only the body under it.
//!
//! A frame may hold one-handed guns only ([`FrameSpec::one_handed`]): its every weapon slot takes pistols and hand
//! cannons, and nothing else ([`FrameSpec::check_gun`], the host's and the loadout's check). A frame may carry no guns
//! at all ([`FrameSpec::melee_only`]: SCRAP CLAW, DIRECTION_LOG 34): its claw is its weapon, every gun is refused, and
//! the loadout's PRIMARY rides along stowed for good (never drawn, never fired). SCRAP CLAW's claw itself (the swipe,
//! the energy, the speed burst and the guard, prying crates) is [`crate::claw`].

use crate::data::{GameData, HitboxFile, ONE_HANDED_GUNS, WeaponSpec, WeaponsFile};
use crate::weapon::WeaponSlot;
use crate::zone::ZoneTable;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------------------------- data

/// The baseline frame's id: no passive, no ultimate. Test bots wear it.
pub const STANDARD: &str = "standard";

/// `frames.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FramesFile {
    /// The frame of a loadout that names none (saved before frames) or one this build does not know.
    pub default: String,
    pub frames: Vec<FrameSpec>,
}

/// One frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrameSpec {
    /// The stable key a loadout saves and the host checks.
    pub id: String,
    /// What the loadout shows (`REARVIEW`).
    pub name: String,
    /// The body it wears (`rain`: every frame wears Rain until the robot models exist).
    pub model: String,
    /// Every zone's max HP is `armor.ron` `zone_hp` times this.
    pub hp_mult: f32,
    /// Walk, jog, sprint and crouch speed times this.
    pub move_speed_mult: f32,
    /// The hitbox profile: `standard`, or a `hitboxes.ron` `profiles` id.
    pub hitbox: String,
    pub passive: Option<Passive>,
    pub ultimate: Option<UltimateSpec>,
    /// One line for the loadout.
    pub description: String,
    /// Kept out of the loadout, and refused by the host, until the frame's art exists (HOVER).
    #[serde(default)]
    pub hidden: bool,
    /// Where the third-person gun sits for this body, added to the shoulder pocket (m, in the gun's axes: +X to
    /// the frame's right, +Y up, +Z back): a broad chest pushes the stock out to the shoulder plate. Rain: zero.
    /// Only how the gun looks to others; first person and the shot are unchanged.
    #[serde(default)]
    pub gun_offset: (f32, f32, f32),
    /// A frame with one hand for guns: one-handed guns only, in every weapon slot ([`FrameSpec::check_gun`]). None: two
    /// hands, every gun in its own kind of slot.
    #[serde(default)]
    pub one_handed: Option<OneHandedSpec>,
    /// A frame that carries no guns (SCRAP CLAW, DIRECTION_LOG 34): its claw passive is its weapon (primary fire and
    /// the Melee key swipe, the aim button raises the guard). Every gun is refused; the loadout's PRIMARY is stowed.
    #[serde(default)]
    pub melee_only: bool,
    /// The hitbox profile while the claw's guard is up (`hitboxes.ron`; its `guard` boxes block bullets from the
    /// front: [`crate::hitbox::guard_blocks`]). Needed by a claw with abilities.
    #[serde(default)]
    pub guard_hitbox: Option<String>,
}

/// A one-handed frame's guns (`frames.ron` `one_handed`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OneHandedSpec {
    /// The one-handed gun its PRIMARY gets when the frame is picked with a gun it cannot hold there (an offered pistol
    /// or hand cannon: checked on load).
    pub gun: String,
}

/// Why a frame does not take a gun in a weapon slot ([`FrameSpec::check_gun`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GunRefusal {
    /// A gun of the other kind of slot: a sidearm as a main gun, a rifle as the sidearm.
    WrongSlot,
    /// A two-handed gun on a one-handed frame.
    TwoHanded,
    /// Any gun on a frame that carries none (SCRAP CLAW).
    MeleeOnly,
}

/// The largest `gun_offset` along any axis (m): further and the hands no longer reach the gun.
pub const MAX_GUN_OFFSET_M: f32 = 0.25;

/// A frame's passive: always on, nothing to press. Each variant is one gimmick with its numbers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Passive {
    /// REARVIEW: a back-facing camera at the head, shown as a small mirror at the top centre of the HUD
    /// (`val_etf/src/frames/mirror.rs`). It only shows its own player what their eye would see turned round.
    RearView(RearViewSpec),
    /// SCRAP CLAW: a crane claw for a left arm ([`crate::claw`]): a fast, long, heavy swipe on the Melee key, and
    /// crates pried open faster.
    Claw(crate::claw::ClawSpec),
}

impl Passive {
    /// The passive's id (logs, the loadout's tag).
    pub fn id(&self) -> &'static str {
        match self {
            Passive::RearView(_) => "rear_view",
            Passive::Claw(_) => "claw",
        }
    }

    /// What the loadout calls it.
    pub fn label(&self) -> &'static str {
        match self {
            Passive::RearView(_) => "REAR-VIEW MIRROR",
            Passive::Claw(_) => "CRANE CLAW",
        }
    }

    fn validate(&self) -> Result<(), String> {
        match self {
            Passive::RearView(r) => r.validate(),
            Passive::Claw(c) => c.validate(),
        }
    }
}

/// REARVIEW's mirror (`frames.ron`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RearViewSpec {
    /// The back camera's picture (px).
    pub width_px: u32,
    pub height_px: u32,
    /// How often the picture is redrawn (a second).
    pub hz: f32,
    /// Horizontal field of view (deg); the vertical follows the picture's aspect ([`RearViewSpec::vfov_deg`]).
    pub hfov_deg: f32,
    /// Nothing past this is drawn in the mirror (m).
    pub far_m: f32,
    /// The HUD inset's size (px at 1080p, before HUD SCALE) and its top below the screen's top edge.
    pub inset_w: f32,
    pub inset_h: f32,
    pub top_px: f32,
    /// Hidden once the aim-down-sights blend passes this (0 hip .. 1 aimed).
    pub hide_ads: f32,
    /// Flipped left to right like a car's mirror.
    pub mirror: bool,
    /// The sun's shadows in the mirror (off: no shadow cascades are rendered for its camera, the biggest cost).
    #[serde(default)]
    pub shadows: bool,
    /// Texture LOD bias of the mirror's camera (mip levels; 0: none): blurrier, cheaper textures in the small picture.
    #[serde(default)]
    pub mip_bias: f32,
}

/// What decides whether REARVIEW's mirror shows this frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MirrorView {
    /// Settings > HUD > REAR-VIEW MIRROR.
    pub setting_on: bool,
    pub alive: bool,
    /// The aim-down-sights blend (0 hip .. 1 aimed).
    pub ads: f32,
    /// A hub screen (the ESC menu, the loadout, the death screen) covers the match.
    pub covered: bool,
}

impl RearViewSpec {
    /// The vertical field of view (deg) for the picture's aspect.
    pub fn vfov_deg(&self) -> f32 {
        let aspect = self.width_px as f32 / self.height_px.max(1) as f32;
        let half = (self.hfov_deg.to_radians() * 0.5).tan() / aspect.max(1e-3);
        (2.0 * half.atan()).to_degrees()
    }

    /// Seconds between two redraws.
    pub fn interval_s(&self) -> f32 {
        1.0 / self.hz.max(1e-3)
    }

    /// The mirror shows: switched on, alive, nothing over the match, and not aiming down sights (it would sit over
    /// the sight picture; the user's rule).
    pub fn shown(&self, v: MirrorView) -> bool {
        v.setting_on && v.alive && !v.covered && v.ads <= self.hide_ads
    }

    fn validate(&self) -> Result<(), String> {
        let sizes = self.width_px > 0 && self.height_px > 0 && self.width_px <= 2048 && self.height_px <= 2048;
        let nums = [self.hz, self.hfov_deg, self.far_m, self.inset_w, self.inset_h, self.top_px, self.hide_ads];
        if !sizes || nums.iter().any(|n| !n.is_finite() || *n < 0.0) {
            return Err("rear_view: a picture of 1-2048 px each way, and every number finite and 0 or more".into());
        }
        if self.hz <= 0.0 || self.far_m <= 0.0 || !(10.0..170.0).contains(&self.hfov_deg) || self.hide_ads > 1.0 {
            return Err("rear_view: hz and far_m above 0, hfov_deg within 10-170, hide_ads within 0-1".into());
        }
        if !(self.mip_bias.is_finite() && (0.0..=4.0).contains(&self.mip_bias)) {
            return Err("rear_view: mip_bias within 0-4".into());
        }
        Ok(())
    }
}

/// A frame's ultimate: what it does and how it charges.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UltimateSpec {
    pub kind: UltimateKind,
    pub charge: ChargeSpec,
}

/// What an ultimate does when fired (the host runs it). Each variant is one gimmick with its numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UltimateKind {
    /// No ultimate yet: it charges and fires, and does nothing. A slot to fill with the real one.
    Placeholder,
}

impl UltimateKind {
    /// The ultimate's id (logs).
    pub fn id(&self) -> &'static str {
        match self {
            UltimateKind::Placeholder => "placeholder",
        }
    }

    /// What the loadout and the HUD call it.
    pub fn label(&self) -> &'static str {
        match self {
            UltimateKind::Placeholder => "NO ULTIMATE YET",
        }
    }

    /// It does something when fired (a placeholder does not: the HUD says so instead).
    pub fn has_effect(&self) -> bool {
        match self {
            UltimateKind::Placeholder => false,
        }
    }
}

/// How an ultimate charges (`frames.ron`; see [`AbilityState`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChargeSpec {
    /// Points that fill it.
    pub full: f32,
    /// Points a second alive.
    pub per_s: f32,
    /// Points per point of damage dealt to enemies (halo and health).
    pub per_damage: f32,
    /// Points per kill.
    pub per_kill: f32,
    /// Seconds it runs once fired (0: at once). It does not charge meanwhile.
    pub duration_s: f32,
    /// The charge survives a death (else each life starts empty).
    pub keep_on_death: bool,
}

impl ChargeSpec {
    fn validate(&self) -> Result<(), String> {
        let n = [self.full, self.per_s, self.per_damage, self.per_kill, self.duration_s];
        if n.iter().any(|x| !x.is_finite() || *x < 0.0) || self.full <= 0.0 {
            return Err("charge: full above 0, and every rate and the duration finite and 0 or more".into());
        }
        Ok(())
    }
}

impl FrameSpec {
    /// Max HP per zone on this frame (`base`: `armor.ron` `zone_hp`).
    pub fn zone_hp(&self, base: ZoneTable<f32>) -> ZoneTable<f32> {
        base.map(|_, hp| hp * self.hp_mult)
    }

    /// The passive's id (`none` without one).
    pub fn passive_id(&self) -> &'static str {
        self.passive.as_ref().map_or("none", Passive::id)
    }

    /// The ultimate's id (`none` without one).
    pub fn ultimate_id(&self) -> &'static str {
        self.ultimate.as_ref().map_or("none", |u| u.kind.id())
    }

    /// REARVIEW's mirror, if this frame has it.
    pub fn rear_view(&self) -> Option<&RearViewSpec> {
        match &self.passive {
            Some(Passive::RearView(r)) => Some(r),
            _ => None,
        }
    }

    /// SCRAP CLAW's claw (the swipe and the pry), if this frame has it.
    pub fn claw(&self) -> Option<&crate::claw::ClawSpec> {
        match &self.passive {
            Some(Passive::Claw(c)) => Some(c),
            _ => None,
        }
    }

    /// This frame holds one-handed guns only: pistols and hand cannons, in every weapon slot.
    pub fn one_handed(&self) -> bool {
        self.one_handed.is_some()
    }

    /// This frame carries no guns (SCRAP CLAW): the presentation shows no gun and leaves its hands free, the sim never
    /// draws or fires the stowed PRIMARY.
    pub fn melee_only(&self) -> bool {
        self.melee_only
    }

    /// The frame's left arm is a claw (SCRAP CLAW): never on a gun. What the presentation reads to pose the claw.
    pub fn claw_arm(&self) -> bool {
        self.claw().is_some()
    }

    /// The claw's energy, speed burst and guard, if this frame has them (switched on in its data).
    pub fn claw_abilities(&self) -> Option<&crate::claw::ClawAbilities> {
        self.claw().and_then(|c| c.abilities.as_ref())
    }

    /// Whether this frame can hold `gun` at all (a one-handed frame: a one-handed gun; a melee-only frame: none).
    pub fn holds(&self, gun: &WeaponSpec) -> bool {
        !self.melee_only && (!self.one_handed() || gun.cls.one_handed())
    }

    /// Whether `gun` may go in weapon slot `slot` on this frame. Two hands: a main gun in the PRIMARY and PRIMARY 2, a
    /// sidearm in the SIDEARM. One hand: a one-handed gun in any slot (its PRIMARY is a pistol or a hand cannon too),
    /// and nothing else. Melee only (SCRAP CLAW): nothing.
    pub fn check_gun(&self, slot: WeaponSlot, gun: &WeaponSpec) -> Result<(), GunRefusal> {
        if self.melee_only {
            return Err(GunRefusal::MeleeOnly);
        }
        if self.one_handed() {
            return if gun.cls.one_handed() { Ok(()) } else { Err(GunRefusal::TwoHanded) };
        }
        if gun.is_sidearm() == (slot == WeaponSlot::Sidearm) { Ok(()) } else { Err(GunRefusal::WrongSlot) }
    }

    /// [`FrameSpec::check_gun`] as a yes or no.
    pub fn fits(&self, slot: WeaponSlot, gun: &WeaponSpec) -> bool {
        self.check_gun(slot, gun).is_ok()
    }

    /// The rule a frame puts on the guns, for the loadout ("SCRAP CLAW carries no guns: the claw is its weapon"; "X
    /// holds one-handed guns only: pistols and hand cannons"); None for a frame with two hands.
    pub fn gun_rule(&self) -> Option<String> {
        if self.melee_only {
            return Some(format!("{} carries no guns: the claw is its weapon", self.name));
        }
        self.one_handed().then(|| format!("{} holds one-handed guns only: {ONE_HANDED_GUNS}", self.name))
    }
}

/// How long a container's search takes on `frame` (s), from its base time `base_s`: SCRAP CLAW pries locked loot crates
/// open faster (its claw's `pry_speed_mult`); every other frame takes the base time.
///
/// The hook for the inventory's container search (DIRECTION_LOG 30: "containers reveal their items with a short scan";
/// `design/systems/INVENTORY.md`), which does not exist yet: when it does, its scan time comes from here with the
/// searcher's frame (`crate::loot`, where the containers' contents are rolled, says so too).
pub fn search_time_s(base_s: f32, frame: &FrameSpec) -> f32 {
    match frame.claw() {
        Some(c) => base_s / c.pry_speed_mult.max(1e-3),
        None => base_s,
    }
}

impl FramesFile {
    /// Every frame id once, a default players may pick, sane modifiers, hitbox profiles that exist, and every passive's
    /// and ultimate's numbers within their ranges. (A passive or ultimate the code does not know fails to parse.)
    pub fn validate(&self, hitboxes: &HitboxFile) -> Result<(), String> {
        if self.frames.is_empty() {
            return Err("frames.ron: at least one frame".into());
        }
        for (i, f) in self.frames.iter().enumerate() {
            let named = !f.id.is_empty() && !f.name.is_empty() && !f.model.is_empty();
            if !named || self.frames[..i].iter().any(|o| o.id == f.id) {
                return Err(format!("frames.ron: frame {i} needs an id of its own, a name and a model"));
            }
            let mult_ok = |m: f32| m.is_finite() && m > 0.0 && m <= 2.0;
            if !mult_ok(f.hp_mult) || !mult_ok(f.move_speed_mult) {
                return Err(format!("frames.ron {}: hp_mult and move_speed_mult within (0, 2]", f.id));
            }
            if hitboxes.body_index(&f.hitbox).is_none() {
                return Err(format!("frames.ron {}: unknown hitbox profile {}", f.id, f.hitbox));
            }
            let (x, y, z) = f.gun_offset;
            if ![x, y, z].iter().all(|v| v.is_finite() && v.abs() <= MAX_GUN_OFFSET_M) {
                return Err(format!("frames.ron {}: gun_offset within {MAX_GUN_OFFSET_M} m on each axis", f.id));
            }
            if let Some(p) = &f.passive {
                p.validate().map_err(|e| format!("frames.ron {}: {e}", f.id))?;
            }
            if let Some(u) = &f.ultimate {
                u.charge.validate().map_err(|e| format!("frames.ron {}: {e}", f.id))?;
            }
            if f.melee_only && (f.claw().is_none() || f.one_handed()) {
                return Err(format!(
                    "frames.ron {}: a melee_only frame needs a claw (its weapon) and no one_handed",
                    f.id
                ));
            }
            // The guard's hitbox profile exists and has boxes that block.
            if f.claw_abilities().is_some() {
                let guard = f.guard_hitbox.as_deref().and_then(|h| hitboxes.body_index(h));
                if !guard.is_some_and(|b| hitboxes.body(b).0.iter().any(|x| x.guard)) {
                    return Err(format!("frames.ron {}: the claw's guard needs a guard_hitbox with guard boxes", f.id));
                }
            }
        }
        match self.frames.iter().find(|f| f.id == self.default) {
            Some(f) if !f.hidden => Ok(()),
            Some(_) => Err(format!("frames.ron: the default frame {} is hidden", self.default)),
            None => Err(format!("frames.ron: the default frame {} does not exist", self.default)),
        }
    }

    pub fn get(&self, id: &str) -> Option<&FrameSpec> {
        self.frames.iter().find(|f| f.id == id)
    }

    /// The default frame (it exists: checked on load).
    pub fn default_frame(&self) -> &FrameSpec {
        self.get(&self.default).unwrap_or(&self.frames[0])
    }

    /// Frame `id`, or the default for an empty or unknown id (a loadout saved before frames).
    pub fn of(&self, id: &str) -> &FrameSpec {
        self.get(id).unwrap_or_else(|| self.default_frame())
    }

    /// A frame players may pick: it exists and is not hidden.
    pub fn offered(&self, id: &str) -> Option<&FrameSpec> {
        self.get(id).filter(|f| !f.hidden)
    }

    /// The frames players may pick, in `frames.ron` order.
    pub fn offered_frames(&self) -> impl Iterator<Item = &FrameSpec> {
        self.frames.iter().filter(|f| !f.hidden)
    }

    /// `id` if players may pick it, else the default (what the loadout screen opens an old or odd pick as).
    pub fn offered_or_default<'a>(&'a self, id: &'a str) -> &'a str {
        if self.offered(id).is_some() { id } else { &self.default }
    }

    /// Frame `id` if it can hold every one of `guns`, else the default frame: a variant that fixes the guns (SKYSHOT's
    /// Warden) keeps the player's frame unless that frame cannot hold them (SCRAP CLAW and a rifle), since the
    /// variant's guns win.
    pub fn holding<'a, 'w>(&'a self, id: &'a str, guns: impl IntoIterator<Item = &'w WeaponSpec>) -> &'a str {
        let frame = self.of(id);
        if guns.into_iter().all(|g| frame.holds(g)) { id } else { &self.default }
    }

    /// The checks that need the guns (`weapons.ron`): a one-handed frame's `gun` is a gun players may pick, and one it
    /// can hold.
    pub fn validate_guns(&self, weapons: &WeaponsFile) -> Result<(), String> {
        for f in &self.frames {
            let Some(one) = &f.one_handed else { continue };
            let gun = weapons.weapons.iter().find(|w| w.id == one.gun && !w.hidden);
            if !gun.is_some_and(|g| g.cls.one_handed()) {
                return Err(format!("frames.ron {}: one_handed gun {} is no offered one-handed gun", f.id, one.gun));
            }
        }
        Ok(())
    }
}

/// Why the host refuses a loadout's frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameRefusal {
    Unknown,
    /// Not in the loadout yet (its art does not exist: HOVER).
    Hidden,
}

/// The host's check of a picked frame: an empty id is a loadout from before frames (the default); otherwise the frame
/// must exist and be offered. Returns the frame's id. (The guns it can hold are checked gun by gun with
/// [`FrameSpec::check_gun`].)
pub fn check_pick<'a>(frames: &'a FramesFile, id: &'a str) -> Result<&'a str, FrameRefusal> {
    if id.is_empty() {
        return Ok(&frames.default);
    }
    match frames.get(id) {
        None => Err(FrameRefusal::Unknown),
        Some(f) if f.hidden => Err(FrameRefusal::Hidden),
        Some(f) => Ok(&f.id),
    }
}

impl GameData {
    /// Frame `id`, or the default for an empty or unknown one.
    pub fn frame(&self, id: &str) -> &FrameSpec {
        self.frames.of(id)
    }

    /// The hitbox profile frame `id` wears ([`crate::hitbox::Pose::body`]; 0: the standard boxes).
    pub fn body_of(&self, frame: &str) -> u8 {
        self.hitboxes.body_index(&self.frame(frame).hitbox).unwrap_or(0)
    }

    /// The hitbox profile frame `id` wears now: its guard's while the claw's guard is up (SCRAP CLAW), else its own.
    pub fn body_now(&self, frame: &str, claw: &crate::claw::ClawState) -> u8 {
        let f = self.frame(frame);
        match (&claw.guard, &f.guard_hitbox) {
            (Some(_), Some(h)) if f.claw_abilities().is_some() => {
                self.hitboxes.body_index(h).unwrap_or_else(|| self.body_of(frame))
            }
            _ => self.body_of(frame),
        }
    }

    /// Max HP per zone on frame `id`.
    pub fn frame_zone_hp(&self, frame: &str) -> ZoneTable<f32> {
        self.frame(frame).zone_hp(self.armor.zone_hp)
    }
}

// ---------------------------------------------------------------------------------------------- ultimate charge

/// A player's ultimate: its charge, whether it runs, and how often it fired. The host owns it (deterministic: it
/// changes only on the host's tick, from what the host decided); every client sees it replicated (the HUD meter).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct AbilityState {
    /// Charge points, 0 up to the frame's `charge.full`.
    pub charge: f32,
    /// Seconds the fired ultimate still runs (0: none running).
    pub active_s: f32,
    /// Ultimates fired so far (the HUD's cue when it goes up).
    pub fired: u16,
}

impl AbilityState {
    /// The charge as a share of full (0..1).
    pub fn frac(&self, c: &ChargeSpec) -> f32 {
        (self.charge / c.full.max(1e-6)).clamp(0.0, 1.0)
    }

    pub fn running(&self) -> bool {
        self.active_s > 0.0
    }

    /// Full and not running: X fires it.
    pub fn ready(&self, c: &ChargeSpec) -> bool {
        !self.running() && self.charge >= c.full
    }

    fn gain(&mut self, c: &ChargeSpec, points: f32) {
        if !self.running() && points.is_finite() && points > 0.0 {
            self.charge = (self.charge + points).min(c.full);
        }
    }

    /// One host tick of `dt` s: a running ultimate runs down; a living player charges by time (`charging`: a live
    /// match; never in the lobby).
    pub fn tick(&mut self, c: &ChargeSpec, alive: bool, charging: bool, dt: f32) {
        if self.running() {
            self.active_s = (self.active_s - dt).max(0.0);
        } else if alive && charging {
            self.gain(c, c.per_s * dt);
        }
    }

    /// This player dealt `damage` (halo and health) to enemies.
    pub fn dealt(&mut self, c: &ChargeSpec, damage: f32) {
        self.gain(c, c.per_damage * damage);
    }

    /// This player killed `kills` enemies.
    pub fn killed(&mut self, c: &ChargeSpec, kills: u32) {
        self.gain(c, c.per_kill * kills as f32);
    }

    /// This player died: a running ultimate ends, and the charge goes unless the frame keeps it.
    pub fn died(&mut self, c: &ChargeSpec) {
        self.active_s = 0.0;
        if !c.keep_on_death {
            self.charge = 0.0;
        }
    }

    /// X: fire it if it is ready (the charge is spent and it runs `duration_s`). True if it fired.
    pub fn fire(&mut self, c: &ChargeSpec) -> bool {
        if !self.ready(c) {
            return false;
        }
        self.charge = 0.0;
        self.active_s = c.duration_s;
        self.fired = self.fired.wrapping_add(1);
        true
    }
}

/// What the host knows of one player's life each tick: the death recap's totals for this life, and whether they live.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LifeTotals {
    /// The life's number (it counts up at each respawn).
    pub life: u32,
    /// Damage dealt to enemies this life (halo and health).
    pub dealt: f32,
    /// Kills this life.
    pub kills: u32,
    pub alive: bool,
}

/// The host's bookkeeping for one player's ultimate: the exact state, and what it last saw of their life, so each
/// tick charges by what changed since. A new frame starts empty.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UltimateTracker {
    pub state: AbilityState,
    frame: String,
    life: Option<u32>,
    dealt: f32,
    kills: u32,
    alive: bool,
}

impl UltimateTracker {
    /// One host tick of `dt` s on frame `frame` (`charging`: a live match).
    pub fn step(&mut self, frame: &FrameSpec, t: LifeTotals, charging: bool, dt: f32) {
        if self.frame != frame.id {
            self.state = AbilityState::default();
            self.frame = frame.id.clone();
        }
        if self.life != Some(t.life) {
            self.life = Some(t.life);
            self.dealt = 0.0;
            self.kills = 0;
        }
        let dealt = if t.dealt.is_finite() { (t.dealt - self.dealt).max(0.0) } else { 0.0 };
        let kills = t.kills.saturating_sub(self.kills);
        self.dealt = self.dealt.max(t.dealt);
        self.kills = self.kills.max(t.kills);
        let died = self.alive && !t.alive;
        self.alive = t.alive;
        let Some(ult) = &frame.ultimate else {
            self.state = AbilityState::default();
            return;
        };
        let c = &ult.charge;
        if charging {
            self.state.dealt(c, dealt);
            self.state.killed(c, kills);
        }
        if died {
            self.state.died(c);
        }
        self.state.tick(c, t.alive, charging, dt);
    }

    /// The Ultimate key on frame `frame`: its kind if it fired (full and not running).
    pub fn fire(&mut self, frame: &FrameSpec) -> Option<UltimateKind> {
        let u = frame.ultimate.as_ref()?;
        self.state.fire(&u.charge).then_some(u.kind)
    }

    /// What every client sees on frame `frame`: whole charge points and the running time in tenths of a second, so the
    /// replicated copy changes a few times a second instead of every tick. Full shows exactly full (ready).
    pub fn published(&self, frame: &FrameSpec) -> AbilityState {
        let s = self.state;
        let full = frame.ultimate.map(|u| u.charge.full).filter(|f| s.charge >= *f);
        let charge = full.unwrap_or(s.charge.floor());
        AbilityState { charge, active_s: (s.active_s * 10.0).ceil() / 10.0, fired: s.fired }
    }
}

#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
