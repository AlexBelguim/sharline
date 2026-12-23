//! Local player: input, camera, recoil, client-side hit detection (shot claims) and host feedback.
//! Works the same for the host's own player and for a remote client.

use crate::AppState;
use crate::config::{Cli, CurrentLevel, Data};
use crate::net::{NetRequest, Role, Session};
use crate::radial::{
    HealMenu, HealOption, REGION_ORDER, Radial, WeaponOption, Wheel, WheelKeys, WheelOutcome, heal_options, throw_tap,
    weapon_options, weapon_tap,
};
use crate::render::hit_fx::ClaimedHit;
use crate::render::muzzle_flash::MuzzleFlash;
use crate::render::{ViewmodelRig, ads_zoom, camera_fov, own_tracer_start, viewmodel_lens};
use crate::scope_zoom::ScopeZoom;
use crate::screens::{EscPress, EscSystems, Screens};
use crate::settings::{
    Action, BindInput, HoldToggle, Keybinds, RadialPick, RadialTuning, Settings, SettingsData, rad_per_count,
};
use crate::shared::LocalShot;
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowFocused;
use lightyear::prelude::client::input::InputSystems;
use lightyear::prelude::input::native::{ActionState, InputMarker};
use lightyear::prelude::*;
use std::sync::Arc;
use vetf_net::*;
use vetf_sim::data::{AttachmentCategory, ShotSignature};
use vetf_sim::hitbox::{HitClaim, PelletHit, Pose};
use vetf_sim::input::{Buttons, MAX_PITCH};
use vetf_sim::items::{ItemScope, encode_pick};
use vetf_sim::recoil::ViewRecoil;
use vetf_sim::weapon::{WeaponLoadout, shot_direction, shot_dirs, shot_seed};

pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LocalControl>()
            .init_resource::<Feedback>()
            .add_observer(on_match_state)
            .add_systems(
                RunFixedMainLoop,
                (crate::scope_zoom::update, gather_input)
                    .chain()
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(FixedPreUpdate, write_inputs.in_set(InputSystems::WriteClientInputs))
            .add_systems(FixedPostUpdate, record_smoothing)
            .add_systems(Update, wait_for_player.run_if(in_state(AppState::Connecting)))
            .add_systems(OnEnter(AppState::InGame), reset_control)
            .add_systems(
                Update,
                (
                    block_mouse_on_focus,
                    // The base under the screen stack: it only gets Esc while no screen is open.
                    esc_in_match.in_set(EscSystems::Base),
                    fire_claims,
                    ugl_kick,
                    recoil_recovery,
                    receive_feedback,
                    crate::streaks::receive_streaks,
                    tick_feedback,
                )
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(Update, automation);
    }
}

/// The local player's controls. Look angles live here (client-authoritative) and go out with each input.
#[derive(Resource)]
pub struct LocalControl {
    pub yaw: f32,
    pub pitch: f32,
    pub movement: Vec2,
    pub held: u16,
    /// Presses since the last fixed tick, so a short tap is never lost between ticks.
    pub latched: u16,
    /// Sprint, crouch and aim while they are set to TOGGLE.
    pub toggles: Toggles,
    pub recoil: ViewRecoil,
    pub paused: bool,
    /// Short visual camera kick (degrees), decays quickly.
    pub punch: f32,
    /// Seconds reload has been held (`None` when it is up).
    pub reload_held_s: Option<f32>,
    /// The magazine radial, while reload is held long enough.
    pub reload_radial: Option<Radial>,
    /// A magazine picked on the radial (1..=6), sent with the next tick's input.
    pub reload_pick: u8,
    /// The heal ring, while open (the Heal key, B by default).
    pub heal: Option<HealMenu>,
    /// An item picked on the heal ring (kit slot 1..=8, region 0..=4), sent with the next tick's input.
    pub item_pick: (u8, u8),
    /// After a ring menu closes, the mouse buttons stay off until released (the click that picked must
    /// not fire the gun or cancel the item).
    pub mouse_block: bool,
    /// The same for the throw keys: a number key that picked on a ring (the reload radial's 1-6) throws nothing
    /// until it is released.
    pub throw_block: bool,
    /// The variable scope in hand and its live zoom (`scope_zoom`).
    pub scope: ScopeZoom,
    /// The weapon wheel (Q by default; weapon slots round): hold, steer, release to pick; a tap: the last weapon.
    pub weapon_wheel: Wheel,
    /// The throwable wheel (4 by default): hold, steer, release to take one in hand; a tap throws the last one picked.
    pub throw_wheel: Wheel,
    /// A weapon slot picked (1..=3), sent with the next tick's input.
    pub slot_pick: u8,
    /// A throwable picked on a wheel ([`vetf_sim::throwable::encode_throw_pick`]), sent with the next tick's input.
    pub throw_pick: u8,
    /// The kind last picked on the throwable wheel: its tap throws it.
    pub last_throw: Option<vetf_sim::throwable::ThrowKind>,
    /// The Melee key was pressed (SCRAP CLAW's claw swipe), sent with the next tick's input.
    pub melee: bool,
    /// The Switch shield key was pressed, sent with the next tick's input.
    pub switch_shield: bool,
    /// The frame's ability key (Signature) is held: SCRAP CLAW's speed burst. Sent while held.
    pub ability: bool,
}

impl Default for LocalControl {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            movement: Vec2::ZERO,
            held: 0,
            latched: 0,
            toggles: Toggles::default(),
            recoil: ViewRecoil::default(),
            paused: false,
            punch: 0.0,
            reload_held_s: None,
            reload_radial: None,
            reload_pick: 0,
            heal: None,
            item_pick: (0, 0),
            mouse_block: false,
            throw_block: false,
            scope: ScopeZoom::default(),
            weapon_wheel: Wheel::default(),
            throw_wheel: Wheel::default(),
            slot_pick: 0,
            throw_pick: 0,
            last_throw: None,
            melee: false,
            switch_shield: false,
            ability: false,
        }
    }
}

impl LocalControl {
    /// Any ring menu is open (the heal ring, the reload radial, a wheel).
    pub fn ring_open(&self) -> bool {
        self.heal.is_some() || self.reload_radial.is_some() || self.weapon_wheel.is_open() || self.throw_wheel.is_open()
    }
}

/// Things the HUD shows briefly.
#[derive(Resource, Default)]
pub struct Feedback {
    /// New hit confirms from the host; `render::hit_fx` turns them into markers on the player hit.
    pub hits: Vec<HitConfirm>,
    /// Our new shot claims (where on the player our shot hit); `render::hit_fx` keeps them for the confirms.
    pub claims: Vec<ClaimedHit>,
    /// (world position the damage came from, seconds left)
    pub damage: Vec<(Vec3, f32)>,
    /// The kill feed's recent lines, oldest first.
    pub kills: Vec<FeedEntry>,
    /// The ASSIST popup's seconds left (0: hidden); an assist of yours sets it.
    pub assist_s: f32,
    /// The map-wide kill streak banner (an announced tier), while it shows.
    pub streak_banner: Option<crate::streaks::Banner>,
    /// Your own streak reward toast, while it shows.
    pub streak_toast: Option<crate::streaks::Toast>,
    /// New tracers: (from, to, seconds since the shot, own shot, brightness: 1, or a suppressor's dimmer, an energy
    /// beam's pulse); `render::tracer_fx` flies them (a beam shows whole at once).
    pub tracers: Vec<(Vec3, Vec3, f32, bool, f32, bool)>,
    /// New muzzle flashes (round 5); `render::muzzle_flash` shows them.
    pub flashes: Vec<crate::render::muzzle_flash::MuzzleFlash>,
    /// New bullet impacts on the level (point, surface normal); `impacts` turns them into marks and debris.
    pub impacts: Vec<(Vec3, Vec3)>,
    /// New holes a shot left (`shot_marks`): impacts that know whether they are an exit hole and where the hole's
    /// other end is (see-through holes, DESIGN_DELTAS 106).
    pub holes: Vec<crate::impacts::Hole>,
    /// New bullet lines (from, to), every shot seen; `throwables` cuts see-through tunnels in smoke along them.
    pub bullet_paths: Vec<(Vec3, Vec3)>,
    /// Other players' new bullets; `sound` cracks the ones passing your head and plays their impacts near you.
    pub heard_bullets: Vec<crate::sound::HeardBullet>,
    /// Other players' new shots (who, from where, suppressed or not); `minimap` pings an enemy's unsuppressed
    /// shot close by.
    pub gunfire: Vec<vetf_sim::minimap::Gunshot>,
    /// Bullets SCRAP CLAW's raised guard blocked (where, and where the shot came from); `frames::claw_fx` throws
    /// sparks off the claw and rings it.
    pub guard_sparks: Vec<(Vec3, Vec3)>,
    /// Where an energy beam's pulses landed (point, facing back along the beam; NEW_GUNS.md): `impacts` throws its
    /// EMP-like sparks there instead of a bullet hole.
    pub beam_sparks: Vec<(Vec3, Vec3)>,
}

impl Feedback {
    /// A shot's marks on the level (in and out of every surface, where it stopped): bullet holes, or for an energy
    /// beam its sparks (a beam burns no holes).
    pub fn mark_shot(&mut self, marks: Vec<crate::impacts::Hole>, beam: bool) {
        if beam { self.beam_sparks.extend(marks.iter().map(|h| (h.point, h.normal))) } else { self.holes.extend(marks) }
    }
}

/// One kill feed line: "KILLER + HELPER +N > VICTIM", or for a death no player caused,
/// "HELPER + FALL > VICTIM", or a kill streak's ("WREN: 3 STREAK", "ORCA ended WREN's 5 STREAK", see
/// [`crate::streaks::StreakLine`]) (`hud::feed_text` writes it).
#[derive(Debug, Clone, PartialEq)]
pub struct FeedEntry {
    pub killer: Option<String>,
    /// The players credited with an assist, the most damage first.
    pub helpers: Vec<String>,
    pub cause: DeathCause,
    pub victim: String,
    pub headshot: bool,
    /// The killing shot came through a wall (bullet penetration): the line's THROUGH WALL tag.
    pub through: bool,
    /// Seconds left on screen.
    pub left_s: f32,
    /// A kill streak line instead of a kill.
    pub streak: Option<crate::streaks::StreakLine>,
}

impl FeedEntry {
    /// A line with no helpers and no cause (the HUD demo).
    pub fn kill(killer: &str, victim: &str, headshot: bool) -> Self {
        FeedEntry {
            killer: Some(killer.into()),
            helpers: Vec::new(),
            cause: DeathCause::Shot,
            victim: victim.into(),
            headshot,
            through: false,
            left_s: FEED_LINE_S,
            streak: None,
        }
    }
}

/// How long a kill feed line stays.
pub const FEED_LINE_S: f32 = 6.0;
/// How long the ASSIST popup stays (short, like a kill confirm).
pub const ASSIST_POPUP_S: f32 = 1.1;

/// Visual smoothing of the predicted position between fixed ticks.
#[derive(Component, Default)]
pub struct Smoothed {
    pub prev: Vec3,
    pub curr: Vec3,
}

fn on_match_state(
    trigger: On<Add, MatchState>,
    states: Query<&MatchState>,
    level: Option<Res<CurrentLevel>>,
    loaded: Option<Res<crate::showhome_v3::LoadedMap>>,
    mut commands: Commands,
    mut requests: MessageWriter<NetRequest>,
) {
    let Ok(m) = states.get(trigger.entity) else { return };
    let have = crate::showhome_v3::is_loaded_as(level.as_ref().map(|l| &*l.0), loaded.as_deref(), &m.map);
    if !have {
        match crate::showhome_v3::load(&m.map, &mut commands) {
            Ok(level) => {
                commands.insert_resource(CurrentLevel(Arc::new(level)));
            }
            Err(error) => {
                requests.write(NetRequest::Leave { reason: Some(format!("Cannot load host map: {error}")) });
            }
        }
    }
}

fn wait_for_player(
    me: Query<(), (With<PlayerId>, With<Controlled>)>,
    level: Option<Res<CurrentLevel>>,
    mut next: ResMut<NextState<AppState>>,
    mut waited: Local<f32>,
    mut link: Local<Option<Entity>>,
    session: Res<Session>,
    time: Res<Time>,
    mut requests: MessageWriter<NetRequest>,
) {
    // A new connection (joining again at the host's tick rate) gets the whole wait again.
    if *link != session.client {
        *link = session.client;
        *waited = 0.0;
    }
    *waited += time.delta_secs();
    if level.is_some() && !me.is_empty() {
        *waited = 0.0;
        next.set(AppState::InGame);
    } else if *waited > 15.0 {
        *waited = 0.0;
        requests.write(NetRequest::Leave { reason: Some("timed out waiting for the host".into()) });
    }
}

fn reset_control(mut control: ResMut<LocalControl>, me: Query<&PlayerLook, With<Controlled>>, cli: Res<Cli>) {
    let look = me.iter().next().copied().unwrap_or_default();
    let yaw = cli.yaw.map_or(look.yaw, f32::to_radians);
    // A mouse button still held from the menu click that started the match (GUN RANGE, CREATE LOBBY) must
    // not fire the first shot: buttons stay off until released.
    // The last throwable picked is kept from match to match.
    let last_throw = control.last_throw;
    *control = LocalControl { yaw, pitch: look.pitch, mouse_block: true, last_throw, ..default() };
}

/// The click that focuses the window again must not fire or aim: mouse buttons stay off until released.
fn block_mouse_on_focus(mut focus: MessageReader<WindowFocused>, mut control: ResMut<LocalControl>) {
    if focus.read().any(|f| f.focused) {
        control.mouse_block = true;
    }
}

/// Esc in the match, when no hub screen is open (`screens::EscSystems::Base`): it closes an open ring menu,
/// else opens the ESC menu (`esc_menu.rs`). The match keeps running; the cursor follows the screen stack
/// (`screens::apply_cursor`).
fn esc_in_match(
    mut esc: ResMut<EscPress>,
    mut control: ResMut<LocalControl>,
    mut screens: ResMut<Screens>,
    me: Query<&PlayerItems, With<Controlled>>,
    editor: Option<Res<crate::build_editor::EditorActive>>,
    ship: Option<Res<crate::hub::ShipView>>,
) {
    if editor.is_some_and(|e| e.0) {
        return;
    }
    // In the lobby's ship Esc opens the lobby (the host's console), not the match's ESC menu.
    if ship.is_some_and(|s| s.lobby) {
        if esc.take() {
            screens.push(crate::screens::Screen::Lobby);
        }
        return;
    }
    if esc.take() {
        // Esc closes an open ring menu first (and forgets a reload hold, so it does not reopen).
        let heal = control.heal.take().is_some();
        let radial = control.reload_radial.take().is_some();
        let wheels = control.weapon_wheel.is_open() || control.throw_wheel.is_open();
        control.weapon_wheel.reset();
        control.throw_wheel.reset();
        if heal || radial || wheels {
            control.reload_held_s = None;
            control.mouse_block = true;
            return;
        }
        if me.iter().any(|it| it.0.throw.selected.is_some()) {
            control.latched |= Buttons::THROW_CANCEL;
            control.mouse_block = true;
            control.toggles.ads = false;
            return;
        }
        screens.push(crate::screens::Screen::Esc);
    }
}

/// The input devices as the key map reads them ([`BindInput`]). Screenshot and demo runs ignore the desktop's
/// wheel here (`demo_mode` already clears their keys and mouse buttons).
#[derive(SystemParam)]
pub struct BindDevices<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    scroll: Res<'w, AccumulatedMouseScroll>,
    cli: Res<'w, Cli>,
    wheel_prev: Local<'s, f32>,
}

impl BindDevices<'_, '_> {
    /// This frame's input. Read it once per frame: it remembers the wheel for the next frame's presses.
    pub fn read(&mut self) -> BindInput<'_> {
        let wheel = if self.cli.ignores_desktop_input() { 0.0 } else { self.scroll.delta.y };
        let wheel_prev = std::mem::replace(&mut *self.wheel_prev, wheel);
        BindInput { keys: &self.keys, mouse: &self.mouse, wheel, wheel_prev, taken: Vec::new() }
    }
}

/// Sprint, crouch and aim while set to TOGGLE: each stays on until pressed again (see [`hold_buttons`]).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Toggles {
    pub sprint: bool,
    pub crouch: bool,
    pub ads: bool,
    /// Forward input on the last frame (a toggled sprint ends when it stops).
    pub forward: bool,
}

/// A button in HOLD or TOGGLE mode: HOLD follows the key, TOGGLE flips `on` with each press.
pub fn hold_or_toggle(mode: HoldToggle, on: &mut bool, held: bool, pressed: bool) -> bool {
    match mode {
        HoldToggle::Hold => {
            *on = false;
            held
        }
        HoldToggle::Toggle => {
            if pressed {
                *on = !*on;
            }
            *on
        }
    }
}

/// This frame's sprint, crouch, walk and aim keys as (held, just pressed), and whether there is forward input.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HoldKeys {
    pub sprint: (bool, bool),
    pub crouch: (bool, bool),
    pub ads: (bool, bool),
    pub walk: bool,
    pub forward: bool,
    /// An item is in hand, or picked on the heal ring and about to be: sprinting would cancel it, so
    /// auto-sprint waits (the Sprint key still sprints, and cancels the item on purpose).
    pub item: bool,
}

/// Sprint, crouch and aim for this frame, with sprint and crouch in `stance` mode (HUD tab) and aim in `aim`
/// mode (Mouse & Aim tab). A toggled sprint ends when forward input stops or crouch is pressed (a slide);
/// pressing sprint stands a toggled crouch up. Auto-sprint (the default) sprints on any forward input unless
/// walk is held or an item is in hand; the sim keeps the angle, stance and leg rules.
///
/// Firing, aiming and mag checks never end a sprint (user direction 2026-10-08): the sim brings the gun up from
/// the sprint pose in the gun's `sprint_to_fire_s` while the player keeps their speed.
pub fn hold_buttons(stance: HoldToggle, aim: HoldToggle, auto_sprint: bool, t: &mut Toggles, k: HoldKeys) -> [bool; 3] {
    if (t.forward && !k.forward) || k.crouch.1 {
        t.sprint = false;
    }
    if k.sprint.1 {
        t.crouch = false;
    }
    t.forward = k.forward;
    let ads = hold_or_toggle(aim, &mut t.ads, k.ads.0, k.ads.1);
    let sprint = hold_or_toggle(stance, &mut t.sprint, k.sprint.0, k.sprint.1)
        || (auto_sprint && k.forward && !k.walk && !k.item);
    let crouch = hold_or_toggle(stance, &mut t.crouch, k.crouch.0, k.crouch.1);
    [sprint, crouch, ads]
}

/// The optic on a weapon, if it has one.
pub fn optic_of<'a>(data: &vetf_sim::GameData, weapon: &'a WeaponLoadout) -> Option<&'a str> {
    weapon
        .attachments
        .iter()
        .find(|a| data.attachment(a).is_some_and(|s| s.cat == AttachmentCategory::Optic))
        .map(String::as_str)
}

/// View rotation (radians) per mouse count: the turn distance at the mouse's DPI, moving to the optic's ADS
/// sensitivity as the gun comes up (`ads` 0 hip .. 1 aimed). The focal-length part follows the camera's zoom
/// through the blend (`render::camera_fov`); the per-optic multiplier blends in linearly.
pub fn look_per_count(settings: &Settings, optic: Option<&str>, zoom: f32, ads: f32) -> f32 {
    let ads = ads.clamp(0.0, 1.0);
    let mult = optic.map_or(1.0, |o| settings.optic_mult(o));
    rad_per_count(settings.mouse.cm_per_360, settings.mouse.dpi)
        * settings.ads_factor(None, ads_zoom(zoom, ads))
        * (1.0 + (mult - 1.0) * ads)
}

/// Keyboard + mouse into [`LocalControl`] through the player's key map and settings (every frame, before the
/// fixed ticks, so a changed setting applies at once). Nothing reaches the match while it is paused or a hub
/// screen is open over it.
fn gather_input(
    mut devices: BindDevices,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    cli: Res<Cli>,
    data: Res<Data>,
    settings: Res<Settings>,
    tables: Res<SettingsData>,
    screens: Res<Screens>,
    editor: Option<Res<crate::build_editor::EditorActive>>,
    me: Query<(&PlayerLoadout, &PlayerItems, Option<&Vitals>, Option<&PlayerWeapon>), With<Controlled>>,
    mut control: ResMut<LocalControl>,
    ship: Option<Res<crate::hub::ShipView>>,
    mut logged: Local<Option<(f32, u32)>>,
    mut grenade_demo_entered: Local<Option<f32>>,
    bench: Option<Res<crate::world_loot::bench::Bench>>,
) {
    let editing = editor.as_ref().is_some_and(|e| e.0);
    if cli.bot && !editing {
        return;
    }
    let mut input = devices.read();
    let (kb, m, g) = (&settings.keybinds, &settings.mouse, &settings.gameplay);
    // Aimed through a variable scope the zoom binds have the wheel (and their keys): nothing else reads them.
    if control.scope.active {
        input.take(kb, &crate::settings::ZOOM);
    }
    if *logged != Some((m.cm_per_360, m.dpi)) {
        *logged = Some((m.cm_per_360, m.dpi));
        let deg = rad_per_count(m.cm_per_360, m.dpi).to_degrees();
        info!("look: {} cm/360 at {} DPI = {deg:.4} deg per count", m.cm_per_360, m.dpi);
    }
    // The ship on screen (the lobby in the host's ship, or the hatch climb before a launch): the hub has the input.
    let in_ship = ship.is_some_and(|s| s.shown);
    if control.paused || !screens.is_empty() || editing || in_ship {
        control.movement = Vec2::ZERO;
        control.held = 0;
        control.latched = Buttons::THROW_CANCEL;
        control.item_pick = (0, 0);
        control.reload_pick = 0;
        control.toggles = Toggles::default();
        control.reload_held_s = None;
        control.reload_radial = None;
        control.heal = None;
        control.weapon_wheel.reset();
        control.throw_wheel.reset();
        control.slot_pick = 0;
        control.throw_pick = 0;
        control.melee = false;
        control.switch_shield = false;
        control.ability = false;
        // The click on RESUME (or on a screen's CONFIRM) is still down when play resumes: not a shot.
        control.mouse_block = true;
        // The inventory open over a looting match (design/systems/INVENTORY.md section 9): the player walks (the WALK
        // pace, slower and silent) and does nothing else.
        use crate::screens::Screen::{GunParts, Inventory};
        let inventory_only = !screens.is_empty() && screens.iter().all(|s| matches!(s, Inventory | GunParts));
        // (but not while a gun build gets its name)
        let naming = bench.is_some_and(|b| b.naming());
        if inventory_only && !naming && !control.paused && !editing && !in_ship {
            let held = |a: Action| kb.pressed(a, &input);
            let axis = |neg: Action, pos: Action| (held(pos) as i32 - held(neg) as i32) as f32;
            control.movement =
                Vec2::new(axis(Action::MoveLeft, Action::MoveRight), axis(Action::MoveBack, Action::MoveForward));
            control.held = Buttons::WALK;
        }
        return;
    }
    let me = me.iter().next();
    let item_in_hand = me.is_some_and(|(_, it, ..)| it.0.using.is_some());
    let grenade_in_hand = me.is_some_and(|(_, it, ..)| it.0.throw.busy());
    if grenade_in_hand {
        control.toggles.ads = false;
    }
    // No ring menus while dead, and toggles come back off.
    if me.is_some_and(|(_, _, v, _)| v.is_some_and(|v| v.health.dead)) {
        control.heal = None;
        control.reload_radial = None;
        control.reload_held_s = None;
        control.weapon_wheel.reset();
        control.throw_wheel.reset();
        control.toggles = Toggles::default();
    }
    // The gun in hand (its magazines on the reload radial; none with loose rounds, DESIGN_DELTAS 98: no radial).
    let held = me.map(|(l, _, _, w)| w.map_or(&l.0.weapon, |w| l.0.held(&w.0)));
    let mags = held.map_or(1, |g| if g.loose_rounds { 0 } else { g.mags.len() });
    let kit: Vec<HealOption> = me.map(|(l, it, v, _)| heal_options(&data, &l.0, &it.0, v)).unwrap_or_default();
    // Screenshot and demo runs ignore the desktop's mouse: it must not turn the view.
    let mouse_delta = if cli.ignores_desktop_input() { Vec2::ZERO } else { motion.delta };
    // The ring menus steer an on-screen cursor in pixels, the same hand distance at any DPI.
    let tuning = tables.radial;
    let ring_delta = mouse_delta * crate::radial::px_per_count(m.dpi, &tuning);
    let ring_before = control.ring_open();
    let wheels_open = control.weapon_wheel.is_open() || control.throw_wheel.is_open();
    // The heal ring or the reload radial was open at the start of the frame: its keys (1-6, Fire) are its own.
    let other_before = control.heal.is_some() || control.reload_radial.is_some();
    if !wheels_open {
        heal_input(&mut control, kb, &input, ring_delta, &kit, &tuning);
    }
    let dt = time.delta_secs();
    let ring = RingSettings { hold_s: g.radial_hold_s, pick: g.radial_pick, tuning };
    let tap_reload =
        control.heal.is_none() && !wheels_open && reload_input(&mut control, kb, &input, ring_delta, dt, mags, ring);
    if let Some((l, it, _, w)) = me {
        weapon_input(&mut control, kb, &input, ring_delta, dt, ring, other_before, (&l.0, &it.0, w.map(|w| &w.0)));
    }
    let ring_open = control.ring_open();
    if ring_open || ring_before {
        control.mouse_block = true;
        control.toggles.ads = false;
    } else if !kb.pressed(Action::Fire, &input) && !kb.pressed(Action::Ads, &input) {
        control.mouse_block = false;
    }
    if ring_open || ring_before {
        control.throw_block = true;
    } else if !kb.pressed(Action::ThrowSmoke, &input)
        && !kb.pressed(Action::ThrowMolotov, &input)
        && !kb.pressed(Action::ThrowGrenade, &input)
    {
        control.throw_block = false;
    }
    if !ring_open {
        let (optic, zoom) = held.map_or((None, 1.0), |g| (optic_of(&data, g), control.scope.of(g)));
        let ads = me.and_then(|(.., w)| w).map_or(0.0, |w| w.0.ads);
        let s = look_per_count(&settings, optic, zoom, ads);
        let dy = if m.invert_y { -mouse_delta.y } else { mouse_delta.y };
        control.yaw = (control.yaw - mouse_delta.x * s).rem_euclid(std::f32::consts::TAU);
        control.pitch = (control.pitch - dy * s).clamp(-MAX_PITCH, MAX_PITCH);
    }

    let held = |a: Action| kb.pressed(a, &input);
    let pressed = |a: Action| kb.just_pressed(a, &input);
    let axis = |neg: Action, pos: Action| (held(pos) as i32 - held(neg) as i32) as f32;
    control.movement =
        Vec2::new(axis(Action::MoveLeft, Action::MoveRight), axis(Action::MoveBack, Action::MoveForward));
    // Fire and aim stay off after a ring menu or a focus click until they are released.
    let free = !control.mouse_block;
    let keys = HoldKeys {
        sprint: (held(Action::Sprint), pressed(Action::Sprint)),
        crouch: (held(Action::Crouch), pressed(Action::Crouch)),
        ads: (!grenade_in_hand && free && held(Action::Ads), !grenade_in_hand && free && pressed(Action::Ads)),
        walk: held(Action::Walk),
        forward: control.movement.y > 0.0,
        item: item_in_hand || control.item_pick.0 != 0,
    };
    let [sprint, crouch, ads] =
        hold_buttons(settings.hud.hold_toggle, m.ads_input, g.auto_sprint, &mut control.toggles, keys);

    let mut bits = demo_held(&cli);
    if let Some(demo) = cli.demo_ui.as_deref().filter(|d| d.starts_with("grenade-")) {
        let entered = grenade_demo_entered.get_or_insert(time.elapsed_secs());
        bits = grenade_demo_buttons(demo, time.elapsed_secs() - *entered);
    }
    for (bit, on) in [
        (Buttons::JUMP, held(Action::Jump)),
        (Buttons::CROUCH, crouch),
        (Buttons::SPRINT, sprint),
        (Buttons::WALK, held(Action::Walk)),
        (Buttons::FIRE, free && held(Action::Fire)),
        // While holding a grenade RMB is a raw soft-throw press, regardless of ADS toggle settings.
        (Buttons::ADS, if grenade_in_hand { free && held(Action::Ads) } else { ads }),
        (Buttons::MAG_CHECK, held(Action::MagCheck)),
        (Buttons::FIRE_MODE, held(Action::FireMode)),
        (Buttons::LASER, held(Action::Laser)),
        (Buttons::INTERACT, held(Action::Interact)),
        (Buttons::THROW_SMOKE, !control.throw_block && held(Action::ThrowSmoke)),
        (Buttons::THROW_MOLOTOV, !control.throw_block && held(Action::ThrowMolotov)),
        (Buttons::THROW_GRENADE, !control.throw_block && held(Action::ThrowGrenade)),
        // The UGL (G): not while a ring menu has the keys.
        (Buttons::UGL, !ring_open && held(Action::Underbarrel)),
        // Hiding mouse input for a ring must cancel a charge, not turn the hidden LMB into a release/throw.
        (Buttons::THROW_CANCEL, grenade_in_hand && (ring_open || ring_before || held(Action::Reload))),
    ] {
        if on {
            bits |= bit;
        }
    }
    control.latched |= bits & !control.held;
    control.held = bits;
    // The frame's ability key, held (SCRAP CLAW's speed burst; other frames ignore it): not while a ring has the keys.
    control.ability = !ring_open && held(Action::Signature);
    if tap_reload {
        control.latched |= Buttons::RELOAD;
    }
}

/// Buttons a demo run holds: `--demo-ui ads` aims down sights, for a player and a `--bot` alike (scripted ADS
/// tests over the network); `sprint` and `sprint-ads` hold sprint (and aim) for a `--bot` running forward (with
/// `--yaw`, its first seconds), and so does `dry-fire-sprint` (`sound::demo_dry_fire`, with quick trigger
/// taps). Held, not a one-tick pulse: a frame can run two ticks.
fn demo_held(cli: &Cli) -> u16 {
    match cli.demo_ui.as_deref() {
        Some("ads") => Buttons::ADS,
        Some("sprint" | "dry-fire-sprint") => Buttons::SPRINT,
        Some("sprint-ads") => Buttons::SPRINT | Buttons::ADS,
        _ => 0,
    }
}

/// Capture hooks use the real equip/throw input path: hold modes show the full bar,
/// soft modes release a nearby smoke/fire for the existing screenshot clock.
fn grenade_demo_buttons(demo: &str, elapsed: f32) -> u16 {
    let select = if demo.contains("molotov") { Buttons::THROW_MOLOTOV } else { Buttons::THROW_SMOKE };
    if (1.0..1.15).contains(&elapsed) {
        select
    } else if elapsed >= 1.25 {
        if demo.ends_with("-soft") { if elapsed < 1.4 { Buttons::ADS } else { 0 } } else { Buttons::FIRE }
    } else {
        0
    }
}

/// Heal ring (the Heal key toggles it). Fire on an item: a whole-body item is used at once; a region item
/// opens a second ring of regions around it, where Fire picks the region. Aim steps back; Esc or Heal
/// closes. Dimmed options (none left, or nothing to treat) ignore Fire. A pick turns a toggled sprint off:
/// sprinting would stop the item from starting (the Sprint key pressed again sprints, and cancels it).
fn heal_input(
    control: &mut LocalControl,
    kb: &Keybinds,
    input: &BindInput,
    mouse_delta: Vec2,
    kit: &[HealOption],
    tuning: &RadialTuning,
) {
    if kb.just_pressed(Action::Heal, input) {
        control.heal = match control.heal {
            Some(_) => None,
            None if !kit.is_empty() => Some(HealMenu::new(kit.len(), tuning)),
            None => None,
        };
        control.reload_radial = None;
        control.reload_held_s = None;
    }
    let Some(menu) = &mut control.heal else { return };
    match menu.item {
        None => menu.ring.steer(mouse_delta),
        Some(_) => menu.regions.steer(mouse_delta),
    }
    if kb.just_pressed(Action::Ads, input) {
        if menu.item.take().is_none() {
            control.heal = None;
        }
        return;
    }
    if !kb.just_pressed(Action::Fire, input) {
        return;
    }
    match menu.item {
        None => {
            let Some(i) = menu.ring.selected() else { return };
            let Some(opt) = kit.get(i).filter(|o| o.enabled) else { return };
            match opt.scope {
                ItemScope::Body => {
                    control.item_pick = encode_pick(i as u8, None);
                    control.heal = None;
                    control.toggles.sprint = false;
                }
                ItemScope::Region => {
                    menu.item = Some(i);
                    menu.regions = Radial::regions(tuning);
                }
            }
        }
        Some(i) => {
            let Some(r) = menu.regions.selected() else { return };
            if !kit.get(i).is_some_and(|o| o.regions[r]) {
                return;
            }
            control.item_pick = encode_pick(i as u8, Some(REGION_ORDER[r]));
            control.heal = None;
            control.toggles.sprint = false;
        }
    }
}

/// The weapon keys and the two wheels (weapon slots round): 1 / 2 / 3 draw a slot, Next / Previous weapon (unbound by
/// default: the mouse wheel is the scope's zoom) cycle the carried slots, the Knife key takes a knife in hand; the weapon wheel picks a slot or the knife (a tap: the
/// last weapon) and the throwable wheel a kind to take in hand (a tap throws the last one picked at once). None of it
/// while another ring has the mouse; a wheel opening closes the heal ring and the reload radial.
#[allow(clippy::type_complexity)]
fn weapon_input(
    control: &mut LocalControl,
    kb: &Keybinds,
    input: &BindInput,
    mouse_delta: Vec2,
    dt: f32,
    ring: RingSettings,
    other_before: bool,
    (loadout, items, ws): (
        &vetf_sim::player::Loadout,
        &vetf_sim::items::ItemState,
        Option<&vetf_sim::weapon::WeaponState>,
    ),
) {
    use vetf_sim::throwable::{ThrowKind, encode_throw_pick};
    use vetf_sim::weapon::{WeaponAction, WeaponSlot};
    let other_ring = other_before || control.heal.is_some() || control.reload_radial.is_some();
    let keys = |a: Action| WheelKeys {
        down: kb.just_pressed(a, input),
        held: kb.pressed(a, input),
        up: kb.just_released(a, input),
        fire: kb.just_pressed(Action::Fire, input),
        ads: kb.just_pressed(Action::Ads, input),
    };
    // Where the weapon is going (a pick mid-swap counts from it).
    let at = ws.map_or(WeaponSlot::Primary, |w| match w.action {
        WeaponAction::Holstering { to, .. } => to,
        _ => w.slot,
    });
    if !other_ring && !control.throw_wheel.is_open() {
        let opts = weapon_options(loadout, items);
        let k = keys(Action::WeaponWheel);
        let RingSettings { hold_s, pick, tuning } = ring;
        match control.weapon_wheel.step(k, mouse_delta, dt, opts.len(), hold_s, pick, &tuning) {
            WheelOutcome::Tap => {
                if let Some(s) = ws.and_then(|w| weapon_tap(loadout, w)) {
                    control.slot_pick = s.number();
                }
            }
            WheelOutcome::Pick(i) => match opts.get(i) {
                Some(WeaponOption::Slot(s)) => control.slot_pick = s.number(),
                Some(WeaponOption::Knife) => control.throw_pick = encode_throw_pick(ThrowKind::Knife, false),
                None => {}
            },
            WheelOutcome::Nothing | WheelOutcome::Closed => {}
        }
    }
    if !other_ring && !control.weapon_wheel.is_open() {
        let k = keys(Action::ThrowWheel);
        let RingSettings { hold_s, pick, tuning } = ring;
        let kinds = ThrowKind::ALL;
        match control.throw_wheel.step(k, mouse_delta, dt, kinds.len(), hold_s, pick, &tuning) {
            WheelOutcome::Tap => {
                if let Some(kind) = throw_tap(control.last_throw, &items.throw.left) {
                    control.throw_pick = encode_throw_pick(kind, true);
                }
            }
            WheelOutcome::Pick(i) => {
                if let Some(kind) = kinds.get(i).copied().filter(|k| items.throw.left.get(*k) > 0) {
                    control.throw_pick = encode_throw_pick(kind, false);
                    control.last_throw = Some(kind);
                }
            }
            WheelOutcome::Nothing | WheelOutcome::Closed => {}
        }
    }
    if control.weapon_wheel.is_open() || control.throw_wheel.is_open() {
        control.heal = None;
        control.reload_radial = None;
        control.reload_held_s = None;
        return;
    }
    if other_ring {
        return;
    }
    for (a, s) in [
        (Action::WeaponPrimary, WeaponSlot::Primary),
        (Action::WeaponPrimary2, WeaponSlot::Primary2),
        (Action::WeaponSidearm, WeaponSlot::Sidearm),
    ] {
        if kb.just_pressed(a, input) && loadout.gun(s).is_some() {
            control.slot_pick = s.number();
        }
    }
    for (a, back) in [(Action::WeaponNext, false), (Action::WeaponPrev, true)] {
        if kb.just_pressed(a, input) {
            let next = loadout.cycle(at, back);
            if next != at {
                control.slot_pick = next.number();
            }
        }
    }
    if kb.just_pressed(Action::ThrowKnife, input) && items.throw.left.knife > 0 {
        control.throw_pick = encode_throw_pick(ThrowKind::Knife, false);
    }
    // Melee: SCRAP CLAW's claw swipe (the sim ignores it on other frames). Not while a ring has the keys.
    if kb.just_pressed(Action::Melee, input) {
        control.melee = true;
    }
    if kb.just_pressed(Action::SwitchShield, input) {
        control.switch_shield = true;
    }
}

/// How the ring menus open and pick: the Gameplay tab's radial hold time and pick mode, and the cursor's tuning
/// (settings.ron).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingSettings {
    pub hold_s: f32,
    pub pick: RadialPick,
    pub tuning: RadialTuning,
}

/// Reload key: a tap (released before `hold_s`, the Gameplay tab's radial hold time) reloads the next
/// magazine in slot order; holding opens the magazine radial. With RELEASE pick, releasing over a slot picks
/// it; with CLICK pick the ring stays open after the release until Fire picks the slot under the pointer (Aim
/// or another reload press closes it). Number keys 1-6 pick directly while it is open. Returns true on a tap.
fn reload_input(
    control: &mut LocalControl,
    kb: &Keybinds,
    input: &BindInput,
    mouse_delta: Vec2,
    dt: f32,
    mags: usize,
    ring: RingSettings,
) -> bool {
    let RingSettings { hold_s, pick, tuning } = ring;
    const DIGITS: [KeyCode; 6] =
        [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6];
    if kb.just_pressed(Action::Reload, input) {
        // A ring that CLICK pick left open: the next press closes it.
        if control.reload_radial.take().is_some() {
            control.reload_held_s = None;
            return false;
        }
        control.reload_held_s = Some(0.0);
    }
    if kb.pressed(Action::Reload, input)
        && let Some(held) = &mut control.reload_held_s
    {
        *held += dt;
        // No magazines to pick (loose rounds): a hold is a tap.
        if *held >= hold_s && control.reload_radial.is_none() && mags > 0 {
            control.reload_radial = Some(Radial::new(mags, &tuning));
        }
    }
    if let Some(radial) = &mut control.reload_radial {
        radial.steer(mouse_delta);
        let click = pick == RadialPick::Click;
        let digit = DIGITS.iter().take(mags).position(|k| input.keys.just_pressed(*k));
        let slot = digit.or(radial.selected().filter(|_| click && kb.just_pressed(Action::Fire, input)));
        if slot.is_some() || (click && kb.just_pressed(Action::Ads, input)) {
            control.reload_pick = slot.map_or(0, |i| i as u8 + 1);
            control.reload_radial = None;
            control.reload_held_s = None;
        }
    }
    if !kb.just_released(Action::Reload, input) {
        return false;
    }
    let was_held = control.reload_held_s.take().is_some();
    match (pick, control.reload_radial) {
        (_, None) => was_held,
        (RadialPick::Click, Some(_)) => false,
        (RadialPick::Release, Some(radial)) => {
            if let Some(i) = radial.selected() {
                control.reload_pick = i as u8 + 1;
            }
            control.reload_radial = None;
            false
        }
    }
}

/// Hand the latest controls to lightyear for this tick. Not during rollback replays: they read inputs from
/// lightyear's buffer, and consuming the one-tick pulses (tap reload, radial and heal picks) there would
/// lose them.
fn write_inputs(
    rollback: Option<Res<Rollback>>,
    mut control: ResMut<LocalControl>,
    mut inputs: Query<&mut ActionState<PlayerInput>, With<InputMarker<PlayerInput>>>,
    me: Query<(&Vitals, &PlayerLoadout), With<Controlled>>,
) {
    if rollback.is_some() {
        return;
    }
    // Only a switch that has a shield to turn on (the sim does not know the fuel) lowers the gun.
    let spare_ready = me.iter().next().is_some_and(|(v, l)| v.shield.next_on(&l.0.tanks()).is_some());
    for mut a in &mut inputs {
        a.0 = PlayerInput {
            move_x: control.movement.x,
            move_y: control.movement.y,
            yaw: control.yaw,
            pitch: control.pitch,
            buttons: control.held | control.latched,
            reload_slot: control.reload_pick,
            use_item: control.item_pick.0,
            use_zone: control.item_pick.1,
            slot: control.slot_pick,
            throw_pick: control.throw_pick,
            melee: control.melee,
            ability: control.ability,
            switch_shield: control.switch_shield && spare_ready,
        };
    }
    control.latched = 0;
    control.reload_pick = 0;
    control.item_pick = (0, 0);
    control.slot_pick = 0;
    control.throw_pick = 0;
    control.melee = false;
    control.switch_shield = false;
}

fn record_smoothing(
    mut commands: Commands,
    mut me: Query<(Entity, &PlayerMove, Option<&mut Smoothed>), With<Controlled>>,
) {
    for (e, mv, smoothed) in &mut me {
        match smoothed {
            Some(mut s) => {
                s.prev = s.curr;
                s.curr = mv.0.pos;
                if s.prev.distance_squared(s.curr) > 4.0 {
                    s.prev = s.curr; // teleport (respawn): do not smear
                }
            }
            None => {
                commands.entity(e).insert(Smoothed { prev: mv.0.pos, curr: mv.0.pos });
            }
        }
    }
}

/// Our shots: recoil, tracer, and (if a player was hit on our screen) a claim to the host.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn fire_claims(
    mut shots: MessageReader<LocalShot>,
    data: Res<Data>,
    settings: Res<Settings>,
    rig: Res<ViewmodelRig>,
    level: Option<Res<CurrentLevel>>,
    session: Res<Session>,
    timeline: Res<LocalTimeline>,
    interp: Option<Res<InterpolationTimeline>>,
    me: Query<(&PlayerLoadout, &PlayerInfo, Option<&PlayerWeapon>), With<Controlled>>,
    others: Query<
        (
            Entity,
            &PlayerId,
            &PlayerInfo,
            &PlayerMove,
            &PlayerLook,
            &Vitals,
            Option<&PlayerLoadout>,
            Option<&PlayerItems>,
        ),
        Without<Controlled>,
    >,
    drawn: crate::render::hit_bones::DrawnBodies,
    mut senders: Query<&mut MessageSender<ShotClaim>, With<Client>>,
    mut control: ResMut<LocalControl>,
    mut feedback: ResMut<Feedback>,
    (my_id, targets, machines): (
        Query<&PlayerId, With<Controlled>>,
        Query<&DrillTarget>,
        crate::machines::shots::MachineShots,
    ),
) {
    let Some(level) = level else { return };
    let Some((loadout, my_info, weapon)) = me.iter().next() else { return };
    let my_id = my_id.iter().next().map(|p| p.0);
    let ads = weapon.map_or(0.0, |w| w.0.ads);
    let view_tick = match (&session.role, interp) {
        (Role::Client, Some(i)) if i.is_synced() => i.tick().0 as f32 + i.overstep().to_f32(),
        _ => timeline.tick().0 as f32,
    };
    for s in shots.read() {
        // The gun that fired it (its slot rides on the shot).
        let gun = loadout.0.gun(s.shot.slot).unwrap_or(&loadout.0.weapon);
        let spec = gun.spec(&data);
        // Recoil: the kick rotates our view (yaw right = negative yaw).
        let pitch_deg = control.pitch.to_degrees();
        control.recoil.on_shot(spec, pitch_deg, s.shot.kick_pitch);
        control.pitch = (control.pitch + s.shot.kick_pitch.to_radians()).clamp(-MAX_PITCH, MAX_PITCH);
        control.yaw -= s.shot.kick_yaw.to_radians();
        // The punch is a vertical kick: a stock calms it like the climb (attachments.ron `recoil_v`).
        control.punch = vetf_sim::recoil::view_punch(spec) * gun.mods.recoil_v;

        // A launcher's shot is a grenade (`throwables.rs` flies it): the recoil only.
        if spec.ballistics == vetf_sim::data::Ballistics::Grenade {
            continue;
        }
        let (aim_yaw, aim_pitch) = s.shot.aim(s.yaw, s.pitch);
        let seed = shot_seed(s.player, s.shot.seq);
        let dir = shot_direction(aim_yaw, aim_pitch, s.shot.spread_deg, seed);
        // A bullet flies along `dir`; a shotgun's pellets around it, each where the shot's seed puts it (round 5).
        let dirs = shot_dirs(&data, gun, s.shot.ammo_slot, dir, seed);
        let range = spec.max_range_m;
        // From the viewmodel's muzzle (lower right on screen), not from under the eye: a tracer from a point
        // straight below the camera drew a vertical line hanging under the crosshair (playtest 2026-10-07).
        // Through a scope the gun is hidden, so it leaves the scope's centre instead.
        let lens =
            viewmodel_lens(camera_fov(&settings.mouse, control.scope.of(gun), ads), settings.mouse.viewmodel_fov);
        let start = s.origin + vetf_sim::input::view_rotation(s.yaw, s.pitch) * own_tracer_start(&rig, ads, lens);
        // The gun's parts (round 5): a suppressor hides the flash and dims the tracer, a T3 compensator flashes
        // bigger. Through a magnified scope the gun is hidden, and so is its flash.
        let sig = gun.signature(&data);
        if !crate::weapon_models::scoped(&rig, ads) {
            feedback.flashes.push(MuzzleFlash { at: start, dir, size: sig.flash, own: true });
        }
        // What each bullet or pellet hit: (pellet, victim, zone, point, their pose).
        let mut hits: Vec<(u8, u64, vetf_sim::Zone, Vec3, Pose)> = Vec::new();
        // What its bullets bring to a wall (DESIGN_DELTAS 69): they fly on through what they can pass, and a body
        // anywhere before they stop can be hit. The host re-traces each claim with the same round and rules.
        let round = data.round(spec, gun.ammo(s.shot.ammo_slot));
        for (i, &dir) in dirs.iter().enumerate() {
            let flight = data.penetration.trace(&level.world, s.origin, dir, range, round);
            let world_t = flight.end;
            let mut best: Option<(u64, vetf_sim::Zone, f32, Pose)> = None;
            for (them, id, info, mv, look, vitals, lo, it) in &others {
                if vitals.health.dead || (my_info.team.is_some() && info.team == my_info.team) {
                    continue;
                }
                // Their frame's body (a smaller frame has smaller hitboxes; SCRAP CLAW's raised guard its own), as the
                // host checks it.
                let body = match (lo, it) {
                    (Some(l), Some(i)) => l.0.body_now(&data, &i.0),
                    (Some(l), None) => l.0.body(&data),
                    _ => 0,
                };
                let pose = Pose::new(mv.0.pos, look.yaw, mv.0.stance).with_body(body);
                if let Some((zone, t)) = drawn.raycast(&data, them, &pose, s.origin, dir, world_t)
                    && best.is_none_or(|b| t < b.2)
                {
                    best = Some((id.0, zone, t, pose));
                }
            }
            // The gun range's drill targets that are ours to hit (DIRECTION_LOG 35, `range`), where we see them: a
            // claim like a player's, with the target's id as the victim.
            for target in targets.iter().filter(|t| my_id.is_some_and(|me| t.0.hittable_by(me))) {
                let t = &target.0;
                if let Some((zone, at)) = t.ray(&data, view_tick, data.net.tick_hz, s.origin, dir, world_t)
                    && best.is_none_or(|b| at < b.2)
                {
                    let pose = t.pose_at(view_tick, data.net.tick_hz);
                    best = Some((t.id, zone, at, Pose::new(pose.pos, pose.yaw, vetf_sim::movement::Stance::Stand)));
                }
            }
            // The Caretakers' machines (DIRECTION_LOG 52, `machines::shots`): the same, with the machine's id.
            if let Some(m) = machines.ray(s.origin, dir, best.map_or(world_t, |b| b.2)) {
                best = Some(m);
            }
            debug!(
                "local shot {} spread {:.2} hit {:?} (world at {world_t:.1} m)",
                s.shot.seq, s.shot.spread_deg, best
            );
            // The tracer ends on the body, else on the face where the bullet stopped (its hole), else at its range.
            let end_t = best.map_or_else(|| flight.stop.map_or(range, |(d, _)| d), |b| b.2);
            feedback.tracers.push((start, s.origin + dir * end_t, 0.0, true, sig.tracer, sig.beam));
            // From the eye: the line you look along is the one cleared through smoke.
            feedback.bullet_paths.push((s.origin, s.origin + dir * end_t));
            // A hole in and out of every surface it went through, and where it stopped.
            let (marks, _) = shot_marks(&data, &level.world, s.origin, s.origin + dir * end_t);
            feedback.mark_shot(marks, sig.beam);
            if let (true, Some(b)) = (sig.beam, best) {
                // A beam crackles on the body it hits too.
                feedback.beam_sparks.push((s.origin + dir * b.2, -dir));
            }
            if let Some((victim, zone, t, pose)) = best {
                hits.push((i as u8, victim, zone, s.origin + dir * t, pose));
            }
        }
        for claim in shot_claims(s.shot.seq, (s.origin, dir, view_tick), dirs.len() > 1, &hits) {
            // Where on them it hit (the first pellet), for the hit marker once the host confirms it.
            let pose = hits.iter().find(|h| h.1 == claim.victim).map(|h| h.4).expect("a hit for each claim");
            // A range target's marker stays where the shot landed (the confirm's point); a player's rides on them.
            if !vetf_sim::drill::is_target_id(claim.victim) && !vetf_sim::machines::is_machine_id(claim.victim) {
                feedback.claims.push(ClaimedHit::new(s.shot.seq, claim.victim, claim.hit.point, pose.pos, pose.yaw));
            }
            for mut sender in &mut senders {
                sender.send::<ClaimChannel>(claim.clone());
            }
        }
    }
}

/// A shot's claims from what its bullet or pellets hit on our screen (`hits`: pellet, victim, zone, point, pose):
/// a bullet's one claim; a shotgun's (`pellets`) one per victim, with the shot's own direction (the host derives
/// each pellet's from it and the seed) and every pellet that hit them (round 5).
pub fn shot_claims(
    seq: u32,
    (origin, dir, view_tick): (Vec3, Vec3, f32),
    pellets: bool,
    hits: &[(u8, u64, vetf_sim::Zone, Vec3, Pose)],
) -> Vec<ShotClaim> {
    let mut out: Vec<ShotClaim> = Vec::new();
    for &(pellet, victim, zone, point, _) in hits {
        let hit = PelletHit { pellet, zone, point };
        match out.iter_mut().find(|c| c.victim == victim) {
            Some(c) => c.pellets.push(hit),
            None => out.push(ShotClaim {
                seq,
                victim,
                hit: HitClaim { origin, dir, view_tick, zone, point },
                pellets: if pellets { vec![hit] } else { vec![] },
            }),
        }
    }
    out
}

/// The holes a bullet left between `origin` and `end` (where its tracer ends), as (point, normal) for the impact
/// marks: in and out of every surface it went through (bullet penetration, DESIGN_DELTAS 69: the far side gets an
/// exit hole and its debris), and where it stopped. Whether it stopped on a surface (its impact sound). Geometry only,
/// so any client draws another player's shot from its two ends. An entry and its exit know each other (the hole
/// through: see-through holes) and the exit is marked as one (its own look).
pub fn shot_marks(
    data: &vetf_sim::GameData,
    world: &vetf_sim::movement::collision::CollisionWorld,
    origin: Vec3,
    end: Vec3,
) -> (Vec<crate::impacts::Hole>, bool) {
    let len = origin.distance(end);
    if len <= 0.01 {
        return (Vec::new(), false);
    }
    let marks = data.penetration.marks(world, origin, (end - origin) / len, len);
    let stopped = marks.last().is_some_and(|m| !m.exit && m.point.distance(end) < 0.06);
    let holes = marks
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let other = if m.exit { i.checked_sub(1) } else { Some(i + 1) };
            let through = other.and_then(|k| marks.get(k)).filter(|o| o.exit != m.exit).map(|o| o.point);
            crate::impacts::Hole { point: m.point, normal: m.normal, exit: m.exit, through }
        })
        .collect();
    (holes, stopped)
}

/// Our UGL's shot kicks the view up (`throwables.ron` `grenade.ugl.kick_deg`), as a gun's recoil does.
fn ugl_kick(
    mut events: MessageReader<crate::shared::LocalPlayerEvents>,
    data: Res<Data>,
    me: Query<&PlayerId, With<Controlled>>,
    mut control: ResMut<LocalControl>,
) {
    let me = me.iter().next().map(|p| p.0);
    for e in events.read() {
        if e.events.grenade.ugl && Some(e.player) == me {
            let kick = data.throwables.grenade.ugl.kick_deg.to_radians();
            control.pitch = (control.pitch + kick).clamp(-MAX_PITCH, MAX_PITCH);
        }
    }
}

fn recoil_recovery(
    time: Res<Time>,
    data: Res<Data>,
    me: Query<(&PlayerLoadout, Option<&PlayerWeapon>), With<Controlled>>,
    mut control: ResMut<LocalControl>,
) {
    let Some((loadout, w)) = me.iter().next() else { return };
    let spec = w.map_or(&loadout.0.weapon, |w| loadout.0.held(&w.0)).spec(&data);
    let dt = time.delta_secs();
    let pitch_deg = control.pitch.to_degrees();
    let down = control.recoil.tick(spec, pitch_deg, dt);
    control.pitch -= down.to_radians();
    control.punch = vetf_sim::recoil::settle_punch(spec, control.punch, dt);
}

/// Host feedback. Each receiver gets its own query: lightyear inserts a `MessageReceiver<M>` only once the
/// first `M` arrives, so one query over all four would match nothing until every type had been received.
#[allow(clippy::too_many_arguments)]
fn receive_feedback(
    mut hits: Query<&mut MessageReceiver<HitConfirm>, With<Client>>,
    mut damage: Query<&mut MessageReceiver<DamageTaken>, With<Client>>,
    mut kills: Query<&mut MessageReceiver<KillFeed>, With<Client>>,
    mut fx: Query<&mut MessageReceiver<ShotFx>, With<Client>>,
    mut sparks: Query<&mut MessageReceiver<GuardSpark>, With<Client>>,
    players: Query<(&PlayerId, &PlayerInfo)>,
    loadouts: Query<(&PlayerId, &PlayerLoadout, Option<&PlayerWeapon>)>,
    me: Query<&PlayerId, With<Controlled>>,
    level: Option<Res<CurrentLevel>>,
    data: Res<Data>,
    mut feedback: ResMut<Feedback>,
    mut sounds: MessageWriter<crate::sound::FeedbackSound>,
) {
    let me = me.iter().next().map(|p| p.0);
    let name = |id: u64| {
        players.iter().find(|(p, _)| p.0 == id).map(|(_, i)| i.name.clone()).unwrap_or_else(|| format!("{id:x}"))
    };
    for mut rx in &mut hits {
        for h in rx.receive() {
            debug!("hit confirmed: {:?} {:?}", h.zone, h.kind);
            sounds.write(crate::sound::FeedbackSound::Hit(h));
            feedback.hits.push(h);
        }
    }
    for mut rx in &mut damage {
        for d in rx.receive() {
            feedback.damage.push((d.from, 1.2));
            sounds.write(crate::sound::FeedbackSound::Damage(d));
        }
    }
    for mut rx in &mut kills {
        for k in rx.receive() {
            let entry = FeedEntry {
                killer: k.killer.map(name),
                helpers: k.assists.iter().copied().map(name).collect(),
                cause: k.cause,
                victim: name(k.victim),
                headshot: k.zone == Some(vetf_sim::Zone::Head) && !k.cause.is_environmental(),
                through: k.through,
                left_s: FEED_LINE_S,
                streak: None,
            };
            info!("kill feed: {}", crate::hud::feed_text(&entry).line());
            feedback.kills.push(entry);
            // Only a helper gets the popup and the sound.
            if me.is_some_and(|m| k.assisted_by(m)) {
                feedback.assist_s = ASSIST_POPUP_S;
                sounds.write(crate::sound::FeedbackSound::Assist);
            }
        }
    }
    for mut rx in &mut sparks {
        for s in rx.receive() {
            feedback.guard_sparks.push((s.at, s.from));
        }
    }
    for mut rx in &mut fx {
        for s in rx.receive() {
            // How the shooter's gun shows (round 5): a suppressor hides the flash and dims the tracer.
            let gun = loadouts
                .iter()
                .find(|(id, ..)| id.0 == s.shooter)
                .map(|(_, lo, w)| w.map_or(&lo.0.weapon, |w| lo.0.held(&w.0)));
            let sig = gun.map_or_else(ShotSignature::default, |g| g.signature(&data));
            // How far the gun reaches (an energy beam ending short of it, not on a wall, ended on a body).
            let reach = gun.map_or(f32::MAX, |g| g.spec(&data).max_range_m);
            feedback.flashes.push(MuzzleFlash::of_other(s.origin, s.end, sig.flash));
            feedback.gunfire.push(vetf_sim::minimap::Gunshot {
                shooter: s.shooter,
                at: s.origin,
                suppressed: sig.suppressed,
            });
            // A shotgun shot's pellets each draw their tracer and hole; one crack per shot (the first pellet's).
            for (i, end) in std::iter::once(s.end).chain(s.pellets.iter().copied()).enumerate() {
                feedback.tracers.push((s.origin, end, 0.0, false, sig.tracer, sig.beam));
                feedback.bullet_paths.push((s.origin, end));
                // The host sends where the shot ended; the holes it left on the way (in and out of every surface it
                // went through, and where it stopped) follow from the level.
                let mut impact = false;
                if let Some(level) = &level {
                    let (marks, stopped) = shot_marks(&data, &level.world, s.origin, end);
                    feedback.mark_shot(marks, sig.beam);
                    impact = stopped;
                }
                if sig.beam && !impact && end.distance(s.origin) < reach - 0.5 {
                    // A beam that ended short of its range and not on a wall ended on a body: it crackles there.
                    feedback.beam_sparks.push((end, (s.origin - end).normalize_or_zero()));
                }
                if i == 0 {
                    let heard = crate::sound::HeardBullet { shooter: s.shooter, from: s.origin, to: end, impact };
                    feedback.heard_bullets.push(heard);
                }
            }
        }
    }
}

fn tick_feedback(time: Res<Time>, mut feedback: ResMut<Feedback>) {
    let dt = time.delta_secs();
    feedback.damage.retain_mut(|(_, t)| {
        *t -= dt;
        *t > 0.0
    });
    feedback.kills.retain_mut(|k| {
        k.left_s -= dt;
        k.left_s > 0.0
    });
    feedback.assist_s = (feedback.assist_s - dt).max(0.0);
    if let Some(b) = &mut feedback.streak_banner {
        b.left_s -= dt;
        if b.left_s <= 0.0 {
            feedback.streak_banner = None;
        }
    }
    if let Some(t) = &mut feedback.streak_toast {
        t.left_s -= dt;
        if t.left_s <= 0.0 {
            feedback.streak_toast = None;
        }
    }
    // As many as the longest KILL FEED LINES choice; the HUD shows the player's number of them.
    let keep = crate::settings::KillFeed::ALL.iter().map(|k| k.lines()).max().unwrap_or(5);
    if feedback.kills.len() > keep {
        let n = feedback.kills.len() - keep;
        feedback.kills.drain(..n);
    }
}

/// `--bot` drives the controls instead of the keyboard and mouse (`t` seconds since start-up, `since` in the
/// match): wander, look around and fire short bursts, plus what a demo run holds (`--demo-ui ads` aims).
fn bot_controls(cli: &Cli, t: f32, since: f32, control: &mut LocalControl) {
    let phase = (t * 0.5) as i32 % 4;
    control.movement = match phase {
        0 => Vec2::Y,
        1 => Vec2::new(1.0, 0.3),
        2 => Vec2::NEG_Y,
        _ => Vec2::new(-1.0, 0.3),
    };
    match cli.yaw {
        // Hold a heading and strafe (aim tests): only side-to-side movement.
        Some(yaw) => {
            // Close in for the first few seconds, then hold position and strafe a little.
            control.movement = if since < 3.5 { Vec2::Y } else { Vec2::new((t * 1.5).sin() * 0.15, 0.0) };
            control.yaw = yaw.to_radians();
            control.pitch = -0.01;
        }
        None => {
            control.yaw = (t * 0.6).sin() * 1.2 + std::f32::consts::FRAC_PI_2 * if phase < 2 { 1.0 } else { -1.0 };
            control.pitch = (t * 1.3).sin() * 0.08;
        }
    }
    // Bursts of half a second every 1.5 s; `dry-fire-sprint` runs forward only (so it sprints) and taps the
    // trigger for a tenth of a second instead (a hip tap on the run, the gun still coming up from the sprint).
    let firing = if cli.demo_ui.as_deref() == Some("dry-fire-sprint") {
        control.movement = Vec2::Y;
        (t * 10.0) as i32 % 15 == 0
    } else {
        (t * 2.0) as i32 % 3 == 0 && (cli.yaw.is_none() || since > 3.5)
    };
    control.held = demo_held(cli) | if firing { Buttons::FIRE } else { 0 };
    if (t as i32) % 7 == 3 && cli.yaw.is_none() {
        control.held |= Buttons::JUMP;
    }
    // Tap reload now and then (a full magazine ignores it).
    if (t as i32) % 5 == 4 {
        control.latched |= Buttons::RELOAD;
    }
}

/// `--bot`, `--screenshot` and `--exit-after` for automated runs.
fn automation(
    cli: Res<Cli>,
    data: Res<Data>,
    time: Res<Time>,
    state: Res<State<AppState>>,
    tables: Option<Res<SettingsData>>,
    me: Query<(&PlayerLoadout, &PlayerItems), With<Controlled>>,
    mut control: ResMut<LocalControl>,
    mut commands: Commands,
    mut taken: Local<bool>,
    mut demo_checked: Local<bool>,
    mut in_game_since: Local<Option<f32>>,
    mut exit: MessageWriter<AppExit>,
) {
    let t = time.elapsed_secs();
    if *state.get() != AppState::InGame {
        *in_game_since = None;
    }
    if *state.get() == AppState::InGame {
        in_game_since.get_or_insert(t);
    }
    if cli.bot && *state.get() == AppState::InGame {
        bot_controls(&cli, t, t - in_game_since.unwrap_or(t), &mut control);
    }
    // Open a ring menu for screenshots, the cursor resting on the second option (the bottom region).
    let on_option = |r: &mut Radial, i: usize| r.steer(crate::radial::option_offset(i, r.options, r.reach));
    let tuning = tables.map_or_else(|| crate::settings::embedded().radial, |t| t.radial);
    if let Some(demo) = cli.demo_ui.as_deref()
        && in_game_since.is_some_and(|s| t - s > 1.0)
        && let Some((lo, _)) = me.iter().next()
    {
        match demo {
            "reload" => {
                let mut radial = Radial::new(lo.0.weapon.mags.len().max(1), &tuning);
                on_option(&mut radial, 1);
                control.reload_radial = Some(radial);
            }
            // A vial going into the forearm (server::demo_wounds burned the fuel): pick the moment with
            // --screenshot-after.
            "refill" if !*demo_checked && t - in_game_since.unwrap_or(t) > 1.5 => {
                *demo_checked = true;
                if let Some(i) = lo.0.kit.iter().position(|k| data.items.spec(k).vial > 0) {
                    control.item_pick = encode_pick(i as u8, None);
                }
            }
            // The HUD with wounds (see server::demo_wounds) and a mag check card.
            "hud" if !*demo_checked && t - in_game_since.unwrap_or(t) > 1.5 => {
                *demo_checked = true;
                control.latched |= Buttons::MAG_CHECK;
            }
            "heal" | "heal-region" => {
                let mut menu = HealMenu::new(lo.0.kit.len(), &tuning);
                on_option(&mut menu.ring, 1);
                if demo == "heal-region" {
                    menu.item = menu.ring.selected();
                    on_option(&mut menu.regions, 2);
                }
                control.heal = Some(menu);
            }
            _ => {}
        }
    }
    // With --host / --join the screenshot clock starts when the match view appears.
    let clock = if cli.host.is_some() || cli.join.is_some() { in_game_since.map_or(-1.0, |s| t - s) } else { t };
    if let Some(path) = &cli.screenshot
        && !*taken
        && clock >= cli.screenshot_after
    {
        *taken = true;
        info!("saving screenshot to {}", path.display());
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path.clone()));
    }
    if cli.exit_after.is_some_and(|e| t >= e) {
        exit.write(AppExit::Success);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{AdsScaling, Binding};
    use std::f32::consts::{PI, TAU};

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1e-5 * b.abs()
    }

    #[test]
    fn hold_follows_the_key_and_toggle_flips_on_each_press() {
        let mut on = false;
        assert!(hold_or_toggle(HoldToggle::Hold, &mut on, true, true));
        assert!(!hold_or_toggle(HoldToggle::Hold, &mut on, false, false));
        assert!(hold_or_toggle(HoldToggle::Toggle, &mut on, true, true), "pressed: on");
        assert!(hold_or_toggle(HoldToggle::Toggle, &mut on, false, false), "released: still on");
        assert!(!hold_or_toggle(HoldToggle::Toggle, &mut on, true, true), "pressed again: off");
        on = true;
        hold_or_toggle(HoldToggle::Hold, &mut on, false, false);
        assert!(!on, "switching to HOLD forgets a toggle");
    }

    #[test]
    fn toggled_sprint_crouch_and_aim() {
        use HoldToggle::{Hold, Toggle};
        let mut t = Toggles::default();
        let frame = |t: &mut Toggles, k: HoldKeys| hold_buttons(Toggle, Toggle, false, t, k);
        let fwd = HoldKeys { forward: true, ..default() };
        // sprint stays on after the key is let go, until forward input stops
        assert!(frame(&mut t, HoldKeys { sprint: (true, true), ..fwd })[0]);
        assert!(frame(&mut t, fwd)[0]);
        assert!(!frame(&mut t, HoldKeys::default())[0], "stopped: sprint ends");
        assert!(!frame(&mut t, fwd)[0], "and stays off when moving again");
        // crouch (a slide) ends a toggled sprint; sprint stands a toggled crouch up and keeps a toggled aim
        frame(&mut t, HoldKeys { sprint: (true, true), ..fwd });
        let [sprint, crouch, _] = frame(&mut t, HoldKeys { crouch: (true, true), ..fwd });
        assert!(!sprint && crouch);
        assert_eq!(frame(&mut t, fwd), [false, true, false], "crouch stays on");
        frame(&mut t, HoldKeys { ads: (true, true), ..fwd });
        assert_eq!(frame(&mut t, fwd), [false, true, true], "aim stays on");
        assert_eq!(frame(&mut t, HoldKeys { sprint: (true, true), ..fwd }), [true, false, true], "an aimed sprint");
        // HOLD follows the keys; auto-sprint runs on forward input unless walking
        let mut t = Toggles::default();
        let crouching = HoldKeys { crouch: (true, false), ..fwd };
        assert_eq!(hold_buttons(Hold, Hold, false, &mut t, crouching), [false, true, false]);
        assert!(hold_buttons(Hold, Hold, true, &mut t, fwd)[0], "auto-sprint");
        let walking = HoldKeys { walk: true, ..fwd };
        assert!(!hold_buttons(Hold, Hold, true, &mut t, walking)[0], "walk beats auto-sprint");
        assert!(!hold_buttons(Hold, Hold, true, &mut t, HoldKeys::default())[0], "standing still");
        // with auto-sprint on, holding the Sprint key just sprints as well (nothing odd)
        let both = HoldKeys { sprint: (true, true), ..fwd };
        assert!(hold_buttons(Hold, Hold, true, &mut t, both)[0]);
    }

    /// Aiming, firing and mag checks never end a sprint (user direction 2026-10-08): the sim brings the gun up
    /// from the sprint pose instead. They used to end it, so that the lowered gun could come up at all.
    #[test]
    fn aiming_firing_and_mag_checks_keep_the_sprint() {
        use HoldToggle::{Hold, Toggle};
        let fwd = HoldKeys { forward: true, ..default() };
        let mut t = Toggles::default();
        assert!(hold_buttons(Toggle, Hold, false, &mut t, HoldKeys { sprint: (true, true), ..fwd })[0]);
        let aim = HoldKeys { ads: (true, true), ..fwd };
        assert_eq!(hold_buttons(Toggle, Hold, false, &mut t, aim), [true, false, true], "a toggled sprint goes on");
        assert!(hold_buttons(Toggle, Hold, false, &mut t, fwd)[0], "and stays on");
        let mut t = Toggles::default();
        assert_eq!(hold_buttons(Hold, Hold, true, &mut t, aim), [true, false, true], "auto-sprint with aim");
        let mut t = Toggles::default();
        let held = HoldKeys { sprint: (true, false), ads: (true, true), ..fwd };
        assert_eq!(hold_buttons(Hold, Toggle, false, &mut t, held), [true, false, true], "held sprint, toggled aim");
    }

    /// Sprinting cancels an item, so auto-sprint waits while one is in hand or just picked; the Sprint key
    /// still sprints (and cancels it on purpose).
    #[test]
    fn auto_sprint_waits_for_an_item() {
        use HoldToggle::{Hold, Toggle};
        let mut t = Toggles::default();
        let healing = HoldKeys { forward: true, item: true, ..default() };
        assert!(!hold_buttons(Hold, Hold, true, &mut t, healing)[0]);
        assert!(hold_buttons(Hold, Hold, true, &mut t, HoldKeys { sprint: (true, true), ..healing })[0]);
        assert!(hold_buttons(Hold, Hold, true, &mut t, HoldKeys { item: false, ..healing })[0], "done: sprinting");
        // TOGGLE: a Sprint press while an item is in hand sprints and stays on (the frames until the fixed
        // tick still see the item in hand); the heal pick itself turns the toggle off (`heal_input`)
        for auto in [false, true] {
            let mut t = Toggles::default();
            assert!(!hold_buttons(Toggle, Hold, auto, &mut t, healing)[0], "auto-sprint {auto}: healing");
            assert!(hold_buttons(Toggle, Hold, auto, &mut t, HoldKeys { sprint: (true, true), ..healing })[0]);
            assert!(hold_buttons(Toggle, Hold, auto, &mut t, healing)[0], "auto-sprint {auto}: still toggled");
        }
    }

    #[test]
    fn look_speed_is_the_turn_distance_and_the_optics_ads_factor() {
        let mut s = Settings::default();
        s.mouse.cm_per_360 = 40.8;
        s.mouse.dpi = 800;
        s.mouse.ads_scaling = AdsScaling::MatchFocal;
        let hip = rad_per_count(40.8, 800);
        assert!(near(look_per_count(&s, Some("optic_3x"), 3.0, 0.0), hip), "hip fire ignores the optic");
        // one turn of the mouse (40.8 cm at 800 DPI) is one turn of the view
        let counts = 40.8 / 2.54 * 800.0;
        assert!((look_per_count(&s, None, 1.0, 0.0) * counts - TAU).abs() < 1e-3);
        s.mouse.optic_mult.insert("optic_3x".into(), 0.9);
        let aimed = look_per_count(&s, Some("optic_3x"), 3.0, 1.0);
        assert!(near(aimed, hip * s.ads_factor(Some("optic_3x"), 3.0)), "fully aimed: the ADS factor");
        assert!((aimed / hip - 0.3).abs() < 1e-3, "1/3 for the zoom times the 0.9 multiplier");
        let half = look_per_count(&s, Some("optic_3x"), 3.0, 0.5);
        assert!(half < hip && half > aimed, "slows down as the gun comes up");
        s.mouse.ads_scaling = AdsScaling::SameCm;
        assert!(near(look_per_count(&s, Some("optic_3x"), 3.0, 1.0), hip * 0.9));
        assert!(near(look_per_count(&s, None, 1.0, 1.0), hip), "iron sights at SAME CM/360");
        s.mouse.cm_per_360 = 20.4;
        assert!(near(look_per_count(&s, None, 1.0, 0.0), 2.0 * hip), "half the distance, twice the turn");
    }

    fn ring(hold_s: f32, pick: RadialPick) -> RingSettings {
        RingSettings { hold_s, pick, tuning: crate::settings::embedded().radial }
    }

    fn bind_input<'a>(keys: &'a ButtonInput<KeyCode>, mouse: &'a ButtonInput<MouseButton>) -> BindInput<'a> {
        BindInput { keys, mouse, wheel: 0.0, wheel_prev: 0.0, taken: Vec::new() }
    }

    /// Hold the reload key for `frames` frames of 50 ms (steering on the last one), then release it.
    fn hold_reload(c: &mut LocalControl, kb: &Keybinds, steer: Vec2, hold_s: f32, pick: RadialPick) -> bool {
        let (mut keys, mouse) = (ButtonInput::<KeyCode>::default(), ButtonInput::<MouseButton>::default());
        keys.press(KeyCode::KeyR);
        let frames = 6;
        for f in 0..frames {
            let delta = if f == frames - 1 { steer } else { Vec2::ZERO };
            reload_input(c, kb, &bind_input(&keys, &mouse), delta, 0.05, 6, ring(hold_s, pick));
            keys.clear();
        }
        keys.release(KeyCode::KeyR);
        reload_input(c, kb, &bind_input(&keys, &mouse), Vec2::ZERO, 0.05, 6, ring(hold_s, pick))
    }

    /// A gun with loose rounds (no magazines, DESIGN_DELTAS 98) has no reload radial: a hold is a tap.
    #[test]
    fn no_magazines_no_radial() {
        let kb = Settings::default().keybinds;
        let (mut keys, mouse) = (ButtonInput::<KeyCode>::default(), ButtonInput::<MouseButton>::default());
        let mut c = LocalControl::default();
        keys.press(KeyCode::KeyR);
        for _ in 0..12 {
            reload_input(&mut c, &kb, &bind_input(&keys, &mouse), Vec2::ZERO, 0.05, 0, ring(0.2, RadialPick::Release));
            keys.clear();
            assert!(c.reload_radial.is_none(), "no ring to open");
        }
        keys.release(KeyCode::KeyR);
        let tap =
            reload_input(&mut c, &kb, &bind_input(&keys, &mouse), Vec2::ZERO, 0.05, 0, ring(0.2, RadialPick::Release));
        assert!(tap && c.reload_pick == 0, "the release reloads");
    }

    #[test]
    fn the_radial_hold_time_and_pick_mode_come_from_the_settings() {
        let kb = Settings::default().keybinds;
        let up = Vec2::new(0.0, -50.0);
        // 0.3 s is a tap with a 0.5 s hold time, and opens the ring with 0.2 s (released over slot 1)
        let mut c = LocalControl::default();
        assert!(hold_reload(&mut c, &kb, up, 0.5, RadialPick::Release), "a tap reloads");
        assert!(c.reload_radial.is_none() && c.reload_pick == 0);
        let mut c = LocalControl::default();
        assert!(!hold_reload(&mut c, &kb, up, 0.2, RadialPick::Release));
        assert_eq!(c.reload_pick, 1, "released over the top slot");
        assert!(c.reload_radial.is_none());
        // CLICK: the ring stays open after the release and Fire picks
        let mut c = LocalControl::default();
        assert!(!hold_reload(&mut c, &kb, Vec2::new(50.0, 30.0), 0.2, RadialPick::Click));
        assert!(c.reload_radial.is_some() && c.reload_pick == 0, "still open, nothing picked");
        let (keys, mut mouse) = (ButtonInput::<KeyCode>::default(), ButtonInput::<MouseButton>::default());
        mouse.press(MouseButton::Left);
        reload_input(&mut c, &kb, &bind_input(&keys, &mouse), Vec2::ZERO, 0.05, 6, ring(0.2, RadialPick::Click));
        assert_eq!((c.reload_pick, c.reload_radial), (3, None), "Fire picks the slot under the pointer");
        // a rebound reload key: R does nothing any more
        let mut kb = kb;
        kb.set(Action::Reload, 0, Some(Binding::Key(KeyCode::KeyG)));
        let mut c = LocalControl::default();
        assert!(!hold_reload(&mut c, &kb, up, 0.2, RadialPick::Release));
        assert!(c.reload_pick == 0 && c.reload_held_s.is_none());
    }

    /// A test app around [`gather_input`], with no player.
    fn input_app() -> App {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .init_resource::<Time>()
            .init_resource::<Screens>()
            .init_resource::<LocalControl>()
            .insert_resource(Cli::default())
            .insert_resource(Data(Arc::new(vetf_sim::GameData::embedded())))
            .insert_resource(Settings::default())
            .insert_resource(crate::settings::embedded().clone())
            .add_systems(Update, (crate::scope_zoom::update, gather_input).chain());
        app
    }

    #[test]
    fn grenade_throw_input_rmb_is_raw_even_with_toggle_ads_and_editor_cancels_inputs() {
        let mut app = input_app();
        app.world_mut().resource_mut::<Settings>().mouse.ads_input = HoldToggle::Toggle;
        let d = vetf_sim::GameData::embedded();
        let lo = vetf_sim::player::Loadout::default_for(&d, vetf_sim::data::Mode::Tdm);
        let mut it = vetf_sim::items::ItemState::for_loadout(&lo);
        it.throw.selected = Some(vetf_sim::throwable::ThrowKind::Smoke);
        app.world_mut().spawn((PlayerLoadout(lo), PlayerItems(it), Controlled));
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
        app.update();
        assert!(app.world().resource::<LocalControl>().held & Buttons::ADS != 0);
        assert!(!app.world().resource::<LocalControl>().toggles.ads);
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().release_all();
        app.update();
        assert_eq!(app.world().resource::<LocalControl>().held & Buttons::ADS, 0);
        app.insert_resource(crate::build_editor::EditorActive(true));
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        let before = app.world().resource::<LocalControl>().yaw;
        let (bits, movement, yaw, pitch) = frame(&mut app, &[KeyCode::KeyW, KeyCode::Digit4], Vec2::splat(50.0));
        assert_eq!(bits, 0);
        assert_eq!(movement, Vec2::ZERO);
        assert_eq!((yaw, pitch), (before, 0.0));
        assert_eq!(app.world().resource::<LocalControl>().latched, Buttons::THROW_CANCEL);
    }

    #[test]
    fn grenade_throw_ring_masks_cancel_the_charge_instead_of_releasing_it() {
        let mut app = input_app();
        let d = vetf_sim::GameData::embedded();
        let lo = vetf_sim::player::Loadout::default_for(&d, vetf_sim::data::Mode::Tdm);
        let mut it = vetf_sim::items::ItemState::for_loadout(&lo);
        it.throw.selected = Some(vetf_sim::throwable::ThrowKind::Smoke);
        it.throw.charge_ticks = 30;
        app.world_mut().spawn((PlayerLoadout(lo), PlayerItems(it), Controlled));
        let tuning = app.world().resource::<SettingsData>().radial;
        app.world_mut().resource_mut::<LocalControl>().heal = Some(HealMenu::new(1, &tuning));
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.update();
        let c = app.world().resource::<LocalControl>();
        assert_eq!(c.held & (Buttons::FIRE | Buttons::ADS), 0);
        assert_ne!(c.held & Buttons::THROW_CANCEL, 0);
    }

    /// One frame with these keys down and this mouse motion: the held buttons, movement, and the yaw and
    /// pitch it turned.
    fn frame(app: &mut App, press: &[KeyCode], motion: Vec2) -> (u16, Vec2, f32, f32) {
        let (yaw, pitch) = {
            let c = app.world().resource::<LocalControl>();
            (c.yaw, c.pitch)
        };
        for k in press {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(*k);
        }
        app.world_mut().resource_mut::<AccumulatedMouseMotion>().delta = motion;
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release_all();
        keys.clear();
        let c = app.world().resource::<LocalControl>();
        (c.held, c.movement, (c.yaw - yaw + PI).rem_euclid(TAU) - PI, c.pitch - pitch)
    }

    /// The number keys draw the weapons (1 the primary, 3 the sidearm; 2 nothing without a PRIMARY 2), and 4 is the
    /// throwable wheel: a tap throws the first kind with any left at once. A number that picks a magazine on the open
    /// reload radial does nothing else, and its release is no tap.
    #[test]
    fn the_number_keys_draw_weapons_and_4_is_the_throwable_wheel_unless_a_ring_has_them() {
        use vetf_sim::throwable::{ThrowKind, encode_throw_pick};
        let mut app = input_app();
        let data = vetf_sim::GameData::embedded();
        let lo = vetf_sim::player::Loadout::default_for(&data, vetf_sim::data::Mode::Tdm);
        assert!(lo.weapon.mags.len() >= 4);
        let items = vetf_sim::items::ItemState::for_loadout(&lo);
        app.world_mut().spawn((PlayerLoadout(lo), PlayerItems(items), Controlled));
        // One frame with `k` going down or up; what it sent (slot, throwable, magazine), cleared as `write_inputs` does.
        let key = |app: &mut App, k: KeyCode, down: bool| {
            {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                if down { keys.press(k) } else { keys.release(k) }
            }
            app.update();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            let mut c = app.world_mut().resource_mut::<LocalControl>();
            let out = (c.slot_pick, c.throw_pick, c.reload_pick);
            (c.slot_pick, c.throw_pick, c.reload_pick) = (0, 0, 0);
            out
        };
        assert_eq!(key(&mut app, KeyCode::Digit3, true), (3, 0, 0), "3: the sidearm");
        key(&mut app, KeyCode::Digit3, false);
        assert_eq!(key(&mut app, KeyCode::Digit2, true), (0, 0, 0), "no PRIMARY 2 in team deathmatch");
        key(&mut app, KeyCode::Digit2, false);
        assert_eq!(key(&mut app, KeyCode::Digit1, true), (1, 0, 0));
        key(&mut app, KeyCode::Digit1, false);
        assert_eq!(key(&mut app, KeyCode::Digit4, true), (0, 0, 0), "nothing on the press");
        let quick_smoke = encode_throw_pick(ThrowKind::Smoke, true);
        assert_eq!(key(&mut app, KeyCode::Digit4, false), (0, quick_smoke, 0), "a tap throws");
        let tuning = app.world().resource::<SettingsData>().radial;
        app.world_mut().resource_mut::<LocalControl>().reload_radial = Some(Radial::new(4, &tuning));
        assert_eq!(key(&mut app, KeyCode::Digit4, true), (0, 0, 4), "4 picked magazine 4 and nothing else");
        assert_eq!(key(&mut app, KeyCode::Digit4, false), (0, 0, 0), "its release is no tap");
        assert_eq!(key(&mut app, KeyCode::Digit4, true), (0, 0, 0));
        assert_eq!(key(&mut app, KeyCode::Digit4, false), (0, quick_smoke, 0), "pressed again, it throws");
    }

    /// Item 8d in the running input: aimed through the Warden's 6-12x scope the wheel zooms (wheel down no longer
    /// jumps), the zoom is saved in the settings and turns the look slower; from the hip the wheel jumps again
    /// and the zoom stays.
    #[test]
    fn aimed_through_a_variable_scope_the_wheel_zooms() {
        let mut app = input_app();
        let data = vetf_sim::GameData::embedded();
        let mut lo = vetf_sim::player::Loadout::default_for(&data, vetf_sim::data::Mode::Range);
        lo.weapon = WeaponLoadout::resolve(&data, "vk50_warden", &[], &["optic_sniper".into()]).unwrap();
        let items = vetf_sim::items::ItemState::new(&lo.kit);
        app.world_mut().spawn((PlayerLoadout(lo), PlayerItems(items), Controlled));
        let wheel = |app: &mut App, notches: f32| {
            app.world_mut().resource_mut::<AccumulatedMouseScroll>().delta = Vec2::new(0.0, notches);
        };
        let aim = |app: &mut App, on: bool| {
            let mut m = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            if on { m.press(MouseButton::Right) } else { m.release(MouseButton::Right) }
        };
        let scope = |app: &App| app.world().resource::<LocalControl>().scope.clone();
        frame(&mut app, &[], Vec2::ZERO);
        assert_eq!((scope(&app).optic.as_deref(), scope(&app).target), (Some("optic_sniper"), 6.0));
        // hip: wheel down jumps, nothing zooms
        wheel(&mut app, -1.0);
        let (held, ..) = frame(&mut app, &[], Vec2::ZERO);
        assert_ne!(held & Buttons::JUMP, 0, "from the hip the wheel jumps");
        assert_eq!(scope(&app).target, 6.0);
        wheel(&mut app, 0.0);
        frame(&mut app, &[], Vec2::ZERO);
        // aim (the ADS button goes out this frame; the zoom binds take the wheel from the next)
        aim(&mut app, true);
        let (held, ..) = frame(&mut app, &[], Vec2::ZERO);
        assert_ne!(held & Buttons::ADS, 0);
        wheel(&mut app, 3.0);
        frame(&mut app, &[], Vec2::ZERO);
        let zoomed = scope(&app).target;
        assert!(zoomed > 6.0 && zoomed < 12.0 && scope(&app).active, "{zoomed}");
        let saved = app.world().resource::<Settings>().optic_zoom.get("optic_sniper").copied();
        assert_eq!(saved, Some((zoomed * 100.0).round() / 100.0), "remembered in the settings");
        wheel(&mut app, -1.0);
        let (held, ..) = frame(&mut app, &[], Vec2::ZERO);
        assert_eq!(held & Buttons::JUMP, 0, "aimed through the scope wheel down zooms out, no jump");
        assert!(scope(&app).target < zoomed);
        // the look follows the live zoom
        {
            let mut c = app.world_mut().resource_mut::<LocalControl>();
            c.scope.live = 12.0;
        }
        let s = app.world().resource::<Settings>().clone();
        let at12 = look_per_count(&s, Some("optic_sniper"), app.world().resource::<LocalControl>().scope.live, 1.0);
        assert!((at12 / look_per_count(&s, Some("optic_sniper"), 6.0, 1.0) - 0.5).abs() < 1e-3);
        // release: the wheel jumps again, the zoom stays where it was
        aim(&mut app, false);
        wheel(&mut app, 0.0);
        frame(&mut app, &[], Vec2::ZERO);
        let kept = scope(&app).target;
        wheel(&mut app, -1.0);
        frame(&mut app, &[], Vec2::ZERO);
        let (held, ..) = frame(&mut app, &[], Vec2::ZERO);
        assert_ne!(held & Buttons::JUMP, 0, "the wheel jumps again");
        assert_eq!(scope(&app).target, kept, "from the hip the wheel never zooms");
        assert!(!scope(&app).active);
    }

    #[test]
    fn the_key_map_and_look_settings_reach_the_input() {
        let mut app = input_app();
        let (held, movement, ..) = frame(&mut app, &[KeyCode::KeyW, KeyCode::Space], Vec2::ZERO);
        assert_eq!(movement, Vec2::Y);
        assert_ne!(held & Buttons::JUMP, 0, "Space jumps by default");
        // rebound keys: the old ones do nothing, the new ones work
        let mut s = app.world_mut().resource_mut::<Settings>();
        s.keybinds.set(Action::Jump, 0, Some(Binding::Key(KeyCode::KeyJ)));
        s.keybinds.set(Action::MoveForward, 0, Some(Binding::Key(KeyCode::ArrowUp)));
        let (held, movement, ..) = frame(&mut app, &[KeyCode::Space, KeyCode::KeyW], Vec2::ZERO);
        assert_eq!((held & Buttons::JUMP, movement), (0, Vec2::ZERO));
        let (held, movement, ..) = frame(&mut app, &[KeyCode::KeyJ, KeyCode::ArrowUp], Vec2::ZERO);
        assert_ne!(held & Buttons::JUMP, 0);
        assert_eq!(movement, Vec2::Y);
        // look: the turn distance and invert Y apply on the next frame (yaw wraps at a full turn, so it is
        // only good to f32 precision there)
        let per = rad_per_count(40.8, 800);
        let turned = |got: f32, want: f32| (got - want).abs() < 2e-6;
        let (.., yaw, pitch) = frame(&mut app, &[], Vec2::new(10.0, 5.0));
        assert!(turned(yaw, -10.0 * per) && turned(pitch, -5.0 * per), "{yaw} {pitch}");
        let mut s = app.world_mut().resource_mut::<Settings>();
        s.mouse.cm_per_360 = 20.4;
        s.mouse.invert_y = true;
        let (.., yaw, pitch) = frame(&mut app, &[], Vec2::new(10.0, 5.0));
        assert!(turned(yaw, -20.0 * per) && turned(pitch, 10.0 * per), "{yaw} {pitch}");
        // toggle crouch stays on after a tap, until the next tap (of either crouch key)
        app.world_mut().resource_mut::<Settings>().hud.hold_toggle = HoldToggle::Toggle;
        assert_ne!(frame(&mut app, &[KeyCode::ControlLeft], Vec2::ZERO).0 & Buttons::CROUCH, 0);
        assert_ne!(frame(&mut app, &[], Vec2::ZERO).0 & Buttons::CROUCH, 0, "still crouched");
        assert_eq!(frame(&mut app, &[KeyCode::KeyC], Vec2::ZERO).0 & Buttons::CROUCH, 0);
    }

    /// The defaults (user direction 2026-10-08): running forward sprints, Shift held walks, B heals and H switches
    /// the fire mode; with auto-sprint off, the Sprint key (Alt) sprints. End to end: the keys, then the sim.
    #[test]
    fn auto_sprint_and_shift_to_walk_by_default() {
        use vetf_sim::movement::{MoveModifiers, MoveState, step};
        let mut app = input_app();
        let data = vetf_sim::GameData::embedded();
        let mut level = vetf_sim::level::Level::default();
        level.world.push(vetf_sim::movement::collision::Brush::cuboid(
            Vec3::new(-100.0, -1.0, -100.0),
            Vec3::new(100.0, 0.0, 100.0),
            vetf_sim::movement::collision::BrushKind::Solid,
        ));
        // hold these keys for a second; the sim's speed and sprint state at the end
        let run = |app: &mut App, keys: &[KeyCode]| {
            let mut st = MoveState::spawn(Vec3::ZERO, 1.6);
            let mods = MoveModifiers::unarmored(&data);
            let mut bits = 0;
            for _ in 0..60 {
                let (held, movement, ..) = frame(app, keys, Vec2::ZERO);
                bits = held;
                let input = vetf_sim::input::InputFrame { movement, buttons: Buttons(held), ..default() };
                step(&data, &level, &mut st, &input, &mods, data.tick_dt());
            }
            (bits, st.sprinting, st.horizontal_speed())
        };
        let (bits, sprinting, speed) = run(&mut app, &[KeyCode::KeyW]);
        assert!(bits & Buttons::SPRINT != 0 && sprinting, "W alone sprints");
        assert!((speed - data.movement.speed.sprint).abs() < 1e-3, "{speed}");
        let (bits, sprinting, speed) = run(&mut app, &[KeyCode::KeyW, KeyCode::ShiftLeft]);
        assert!(bits & Buttons::WALK != 0 && bits & Buttons::SPRINT == 0 && !sprinting, "Shift walks");
        assert!((speed - data.movement.speed.walk).abs() < 1e-3, "{speed}");
        let (_, sprinting, _) = run(&mut app, &[KeyCode::KeyD]);
        assert!(!sprinting, "strafing does not sprint");
        let (bits, sprinting, _) = run(&mut app, &[KeyCode::KeyW, KeyCode::KeyT]);
        assert!(bits & Buttons::MAG_CHECK != 0 && sprinting, "a mag check keeps the sprint");
        app.world_mut().resource_mut::<Settings>().gameplay.auto_sprint = false;
        let (_, sprinting, speed) = run(&mut app, &[KeyCode::KeyW]);
        assert!(!sprinting && (speed - data.movement.speed.jog).abs() < 1e-3, "auto-sprint off: a jog");
        let (_, sprinting, _) = run(&mut app, &[KeyCode::KeyW, KeyCode::AltLeft]);
        assert!(sprinting, "and the Sprint key sprints");
        // H switches the fire mode now, B does not (it opens the heal ring)
        assert_ne!(frame(&mut app, &[KeyCode::KeyH], Vec2::ZERO).0 & Buttons::FIRE_MODE, 0);
        assert_eq!(frame(&mut app, &[KeyCode::KeyB], Vec2::ZERO).0 & Buttons::FIRE_MODE, 0);
        // V is the laser's switch (D2)
        assert_ne!(frame(&mut app, &[KeyCode::KeyV], Vec2::ZERO).0 & Buttons::LASER, 0);
        assert_eq!(frame(&mut app, &[KeyCode::KeyH], Vec2::ZERO).0 & Buttons::LASER, 0);
    }

    /// The review of round 1: with SPRINT set to TOGGLE, a sprint toggled on before the heal ring opened was
    /// still on when an item was picked, so SPRINT went out with the pick, the sim refused to start the item
    /// (sprinting lowers the gun) and the pick was lost. A pick now turns the toggle off; pressing Sprint during
    /// the item still sprints (cancelling it on purpose) and stays toggled. Auto-sprint on or off.
    #[test]
    fn a_heal_pick_turns_a_toggled_sprint_off() {
        use vetf_sim::items::{ItemState, ItemUse};
        for auto_sprint in [false, true] {
            let mut app = input_app();
            let data = vetf_sim::GameData::embedded();
            let lo = vetf_sim::player::Loadout::default_for(&data, vetf_sim::data::Mode::Tdm);
            let items = ItemState::new(&lo.kit);
            let kit = lo.kit.len();
            assert_eq!(data.items.spec(&lo.kit[0]).scope, ItemScope::Body, "the TDM kit's first item is whole-body");
            let me = app.world_mut().spawn((PlayerLoadout(lo), PlayerItems(items), Controlled)).id();
            {
                let mut s = app.world_mut().resource_mut::<Settings>();
                s.hud.hold_toggle = HoldToggle::Toggle;
                s.gameplay.auto_sprint = auto_sprint;
            }
            let sprint = |held: u16| held & Buttons::SPRINT != 0;
            // toggle sprint on (Alt) while running forward
            assert!(sprint(frame(&mut app, &[KeyCode::KeyW, KeyCode::AltLeft], Vec2::ZERO).0));
            assert!(sprint(frame(&mut app, &[KeyCode::KeyW], Vec2::ZERO).0), "toggled on");
            // B opens the heal ring; push the cursor up onto the first item
            let tuning = crate::settings::embedded().radial;
            let up = crate::radial::option_offset(0, kit, Radial::new(kit, &tuning).reach);
            assert!(sprint(frame(&mut app, &[KeyCode::KeyW, KeyCode::KeyB], up).0), "the ring is open, still running");
            assert!(app.world().resource::<LocalControl>().heal.is_some());
            // click: the pick goes out without SPRINT, and the toggle is off
            app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
            let (held, ..) = frame(&mut app, &[KeyCode::KeyW], Vec2::ZERO);
            {
                let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
                mouse.release_all();
                mouse.clear();
            }
            let c = app.world().resource::<LocalControl>();
            assert_eq!(c.item_pick, encode_pick(0, None), "auto-sprint {auto_sprint}: the item is picked");
            assert!(!sprint(held) && !c.toggles.sprint, "auto-sprint {auto_sprint}: no sprint with the pick");
            // the item starts (the next tick sends the pick): running on keeps it, as auto-sprint waits
            app.world_mut().resource_mut::<LocalControl>().item_pick = (0, 0);
            let using = ItemUse { slot: 0, zone: None, left: 100, total: 100 };
            app.world_mut().get_mut::<PlayerItems>(me).unwrap().0.using = Some(using);
            assert!(!sprint(frame(&mut app, &[KeyCode::KeyW], Vec2::ZERO).0), "auto-sprint {auto_sprint}: healing");
            // pressing Sprint sprints (and cancels the item on purpose), and stays toggled
            assert!(sprint(frame(&mut app, &[KeyCode::KeyW, KeyCode::AltLeft], Vec2::ZERO).0));
            assert!(sprint(frame(&mut app, &[KeyCode::KeyW], Vec2::ZERO).0), "auto-sprint {auto_sprint}: toggled");
        }
    }

    /// `--demo-ui ads` holds aim down sights every frame, for a player and for a `--bot` (review finding: the
    /// bot path skips the keyboard input, so a bot run stopped aiming).
    #[test]
    fn demo_ui_ads_holds_aim_for_players_and_bots() {
        let ads = || Some("ads".to_string());
        let mut app = input_app();
        app.insert_resource(Cli { demo_ui: ads(), ..Cli::default() });
        for _ in 0..3 {
            assert_ne!(frame(&mut app, &[], Vec2::ZERO).0 & Buttons::ADS, 0, "a player run aims");
        }
        app.insert_resource(Cli::default());
        assert_eq!(frame(&mut app, &[], Vec2::ZERO).0 & Buttons::ADS, 0, "no demo, no aim");

        let bot = Cli { bot: true, demo_ui: ads(), ..Cli::default() };
        let mut c = LocalControl::default();
        let mut fired = false;
        for i in 0..40 {
            let t = i as f32 * 0.25;
            bot_controls(&bot, t, t, &mut c);
            assert_ne!(c.held & Buttons::ADS, 0, "the bot aims at {t} s");
            fired |= c.held & Buttons::FIRE != 0;
        }
        assert!(fired, "and still fires its bursts");
        bot_controls(&Cli { bot: true, ..Cli::default() }, 1.0, 1.0, &mut c);
        assert_eq!(c.held & Buttons::ADS, 0, "a plain bot run does not aim");
        let sprint_ads = Cli { bot: true, demo_ui: Some("sprint-ads".into()), ..Cli::default() };
        bot_controls(&sprint_ads, 1.0, 1.0, &mut c);
        assert_eq!(c.held & (Buttons::SPRINT | Buttons::ADS), Buttons::SPRINT | Buttons::ADS, "an aimed sprint");
        // the sprinting dry-fire demo: sprint held, the trigger only tapped (a tenth of a second every 1.5 s)
        let taps =
            Cli { bot: true, host: Some("range".into()), demo_ui: Some("dry-fire-sprint".into()), ..Cli::default() };
        let firing: Vec<bool> = (0..300)
            .map(|i| {
                let t = i as f32 / 100.0;
                bot_controls(&taps, t, t, &mut c);
                assert_ne!(c.held & Buttons::SPRINT, 0, "sprinting at {t} s");
                c.held & Buttons::FIRE != 0
            })
            .collect();
        let pulls = firing.windows(2).filter(|w| w[1] && !w[0]).count() + firing[0] as usize;
        assert_eq!((pulls, firing.iter().filter(|f| **f).count()), (2, 20), "two taps of 0.1 s in 3 s");
    }

    /// Our shot's claims (round 5): a bullet's hit is one plain claim; a shotgun's pellets are one claim per player
    /// hit, carrying the shot's own direction and the first pellet's spot, with every pellet that hit them.
    #[test]
    fn a_shotguns_pellets_make_one_claim_per_player() {
        use vetf_sim::Zone;
        let pose = Pose::new(Vec3::ZERO, 0.0, vetf_sim::movement::Stance::Stand);
        let ray = (Vec3::Y, Vec3::NEG_Z, 40.5);
        let at = |x: f32| Vec3::new(x, 1.0, -5.0);
        let bullet = shot_claims(3, ray, false, &[(0, 7, Zone::Head, at(0.0), pose)]);
        assert_eq!(bullet.len(), 1);
        assert_eq!((bullet[0].hit.zone, bullet[0].hit.point, bullet[0].pellets.len()), (Zone::Head, at(0.0), 0));
        let hits = [
            (1, 7, Zone::Torso, at(0.1), pose),
            (2, 9, Zone::Arms, at(0.5), pose),
            (4, 7, Zone::Legs, at(0.2), pose),
            (6, 7, Zone::Torso, at(0.15), pose),
        ];
        let claims = shot_claims(5, ray, true, &hits);
        assert_eq!(claims.len(), 2);
        let seven = claims.iter().find(|c| c.victim == 7).unwrap();
        assert_eq!((seven.seq, seven.hit.dir, seven.hit.view_tick), (5, Vec3::NEG_Z, 40.5));
        assert_eq!((seven.hit.zone, seven.hit.point), (Zone::Torso, at(0.1)), "the first pellet's spot");
        assert_eq!(seven.pellets.iter().map(|p| p.pellet).collect::<Vec<_>>(), [1, 4, 6]);
        assert_eq!(claims.iter().find(|c| c.victim == 9).unwrap().pellets.len(), 1);
    }
}
