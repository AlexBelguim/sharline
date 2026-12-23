//! One player's full fixed-tick step (movement + weapon), shared by the host and predicting clients.

use crate::combat::{Bleeding, Health};
use crate::data::{AmmoChoice, Ballistics, GameData, Mode, Ruleset, WeightClass};
use crate::grenade;
use crate::input::InputFrame;
use crate::items::{ItemEvents, ItemState, KitSlot, SwitchEvents};
use crate::level::Level;
use crate::movement::{self, MoveEvents, MoveMode, MoveModifiers, MoveState, Stance};
use crate::shield::{CELLS, Tank};
use crate::throwable::{self, Launch, ThrowKind, ThrowKit, ThrowStyle};
use crate::weapon::{WeaponAction, WeaponEnv, WeaponEvents, WeaponLoadout, WeaponSlot, WeaponState};
use crate::zone::ZoneSet;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Everything fixed for one life: guns, magazines, attachments, the shield tank and the mode's healing kit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Loadout {
    /// The PRIMARY: every loadout carries one, and each life starts with it in hand.
    pub weapon: WeaponLoadout,
    /// A second main gun (PRIMARY 2), where the mode allows one (`rules.ron` `weapon_slots`).
    #[serde(default)]
    pub primary2: Option<WeaponLoadout>,
    /// The SIDEARM, where the mode allows one.
    #[serde(default)]
    pub sidearm: Option<WeaponLoadout>,
    /// The shield tank in the forearms ([`crate::shield`]).
    pub tank: Tank,
    /// The spare shields, worn in a raid ([`Tank::NONE`]: an empty place).
    #[serde(default)]
    pub spares: [Tank; CELLS - 1],
    /// A raid's rules for vials, repairs and spares hold (the host sets it; deathmatch never has them).
    #[serde(default)]
    pub raid: bool,
    /// Durability upgrades (`items.ron` `wear`): repairs wear the robot out less.
    #[serde(default)]
    pub durability: u8,
    pub weight: WeightClass,
    /// Healing items in heal-ring order.
    pub kit: Vec<KitSlot>,
    /// Throwables each life starts with (the mode's, `rules.ron` `throwables`).
    #[serde(default)]
    pub throws: ThrowKit,
    /// The frame (the body: `frames.ron`, see [`crate::frame`]) the host checked; empty: the default frame.
    #[serde(default)]
    pub frame: String,
    /// The backpack on their back (an `inventory.ron` bag id; [`NO_PACK`]: an empty port). Empty: a mode without
    /// backpacks, the frame shows its own usual pack. Only what others see: the pack's contents stay the inventory's.
    #[serde(default)]
    pub pack: String,
}

/// [`Loadout::pack`] of a player with nothing on their back's port.
pub const NO_PACK: &str = "none";

impl Loadout {
    /// Every shield carried, the main one first.
    pub fn tanks(&self) -> [Tank; CELLS] {
        let [a, b] = self.spares;
        [self.tank, a, b]
    }

    pub fn has_spare(&self) -> bool {
        self.spares.iter().any(|t| t.grade > 0)
    }

    /// What a repair costs this robot.
    pub fn wear(&self, data: &GameData) -> crate::items::Wear {
        data.items.wear.of(self.raid, self.durability)
    }

    /// A gun and a shield tank of `grade` (0: none), with `mode`'s healing kit for it.
    pub fn new(data: &GameData, weapon: WeaponLoadout, grade: u8, mode: Mode) -> Self {
        Self {
            weapon,
            primary2: None,
            sidearm: None,
            tank: data.shield.tank(grade),
            spares: Default::default(),
            raid: false,
            durability: 0,
            weight: data.shield.weight(grade),
            kit: data.items.kit(mode, grade),
            throws: ThrowKit::default(),
            frame: String::new(),
            pack: String::new(),
        }
    }

    /// The same loadout carrying `throws` each life.
    pub fn with_throws(self, throws: ThrowKit) -> Self {
        Self { throws, ..self }
    }

    /// The same loadout on frame `frame` (an id the host checked: [`crate::frame::check_pick`]).
    pub fn with_frame(self, frame: impl Into<String>) -> Self {
        Self { frame: frame.into(), ..self }
    }

    /// The same loadout on frame `frame` if that frame can hold every gun it carries, else on the default frame: a
    /// variant's fixed guns (SKYSHOT's Warden) win over a one-handed frame (SCRAP CLAW), not the other way round.
    pub fn wearing(self, data: &GameData, frame: &str) -> Self {
        let guns: Vec<&crate::data::WeaponSpec> =
            self.slots().filter_map(|s| self.gun(s)).map(|g| g.spec(data)).collect();
        let id = data.frames.holding(frame, guns).to_string();
        self.with_frame(id)
    }

    /// The frame this loadout's body is (the default for an empty or unknown id).
    pub fn frame<'a>(&self, data: &'a GameData) -> &'a crate::frame::FrameSpec {
        data.frame(&self.frame)
    }

    /// This loadout's hitbox profile ([`crate::hitbox::Pose::body`]).
    pub fn body(&self, data: &GameData) -> u8 {
        data.body_of(&self.frame)
    }

    /// This loadout's hitbox profile now: its claw guard's while it is up (SCRAP CLAW, [`GameData::body_now`]).
    pub fn body_now(&self, data: &GameData, items: &ItemState) -> u8 {
        data.body_now(&self.frame, &items.claw)
    }

    /// The same loadout with these extra guns (PRIMARY 2 and the SIDEARM).
    pub fn with_arms(self, primary2: Option<WeaponLoadout>, sidearm: Option<WeaponLoadout>) -> Self {
        Self { primary2, sidearm, ..self }
    }

    /// The same loadout with a tank of `grade`.
    pub fn with_tank(self, data: &GameData, grade: u8) -> Self {
        Self { tank: data.shield.tank(grade), weight: data.shield.weight(grade), ..self }
    }

    /// The default loadout of `mode`: `rules.ron`'s, with its sidearm where the mode carries one.
    pub fn default_for(data: &GameData, mode: Mode) -> Self {
        let l = &data.rules.default_loadout;
        let sidearm = l
            .sidearm
            .as_deref()
            .filter(|_| data.rules.weapon_slots.get(mode).sidearm)
            .and_then(|id| extra_gun(data, id, &[], &[AmmoChoice::STANDARD], data.rules.weapon_slots.sidearm_mags));
        Self::new(data, WeaponLoadout::default_for(data), l.tank, mode)
            .with_throws(data.rules.throw_kit(mode))
            .with_arms(None, sidearm)
    }

    /// The gun in weapon slot `slot`, if the loadout carries one there.
    pub fn gun(&self, slot: WeaponSlot) -> Option<&WeaponLoadout> {
        match slot {
            WeaponSlot::Primary => Some(&self.weapon),
            WeaponSlot::Primary2 => self.primary2.as_ref(),
            WeaponSlot::Sidearm => self.sidearm.as_ref(),
        }
    }

    /// The gun in hand (the slot the weapon state is on; the PRIMARY if that slot is empty).
    pub fn held(&self, ws: &WeaponState) -> &WeaponLoadout {
        self.gun(ws.slot).unwrap_or(&self.weapon)
    }

    /// The slots this loadout carries a gun in, in order (the PRIMARY always).
    pub fn slots(&self) -> impl Iterator<Item = WeaponSlot> + '_ {
        WeaponSlot::ALL.into_iter().filter(|s| self.gun(*s).is_some())
    }

    /// The next carried slot after `from`, wrapping (`back`: the one before): the scroll wheel's cycle.
    pub fn cycle(&self, from: WeaponSlot, back: bool) -> WeaponSlot {
        let slots: Vec<WeaponSlot> = self.slots().collect();
        let i = slots.iter().position(|s| *s == from).unwrap_or(0);
        let n = slots.len().max(1);
        slots[if back { (i + n - 1) % n } else { (i + 1) % n }]
    }
}

/// An extra gun (PRIMARY 2, the SIDEARM) with `mags` magazines of `ammo` (its first entry: the loadout's one ammo type
/// where the gun can load it, else standard). `None` for an unknown gun.
pub fn extra_gun(
    data: &GameData,
    id: &str,
    attachments: &[String],
    ammo: &[AmmoChoice],
    mags: u8,
) -> Option<WeaponLoadout> {
    let spec = data.weapon(id)?;
    let want = ammo.first().copied().unwrap_or(AmmoChoice::STANDARD);
    let choice = if data.ammo_for(spec, want).is_some_and(|a| a.player_loadout) { want } else { AmmoChoice::STANDARD };
    WeaponLoadout::resolve(data, id, &vec![choice; mags.max(1) as usize], attachments)
}

/// Conditions from the host's damage model (and a kill streak's bounty) that change how a player moves and
/// shoots. The host sets them; the owner predicts with the replicated copy, so both move alike.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Wounds {
    pub broken: ZoneSet,
    /// Seconds of "tagging" slow left (after taking HP damage).
    pub tag_slow_s: f32,
    /// Extra movement speed from a kill streak's bounty (0.05 = +5 %; `rules.ron` `streaks.bounty`, free-for-all
    /// only). The host sets it on each kill and clears it on death.
    pub bounty_speed: f32,
    /// Seconds of EMP stun left ([`crate::emp`]): the jetpack jammed, slower, the view swaying, the HUD scrambled.
    #[serde(default)]
    pub emp_s: f32,
    /// The stun's strength (0..1), while it lasts.
    #[serde(default)]
    pub emp_power: f32,
    /// Carrying a campaign item (CARRY, `campaign/objectives.ron` `carry`): the share of its speed the carrier keeps
    /// (0: carrying nothing). A carrier has no jetpack and its sidearm in hand (both hands on the item). The host sets
    /// it on a pick-up and clears it on a drop, a delivery or a death.
    #[serde(default)]
    pub carry_speed: f32,
    /// The velocity a boss's hook drags them at ([`crate::boss::hook`]; zero: not on it). The host sets it while the
    /// wire pulls (off the ground, so their legs and jetpack are no help).
    #[serde(default)]
    pub drag: Vec3,
}

impl Wounds {
    /// Whether it carries a campaign item.
    pub fn carrying(&self) -> bool {
        self.carry_speed > 0.0
    }
}

impl Wounds {
    /// An EMP pulse of `power` that stuns for `stun_s`: a stronger pulse refreshes the stun, a weaker one never
    /// shortens or weakens it.
    pub fn jam(&mut self, power: f32, stun_s: f32) {
        if power <= 0.0 || stun_s <= 0.0 {
            return;
        }
        self.emp_s = self.emp_s.max(stun_s);
        self.emp_power = self.emp_power.max(power.min(1.0));
    }

    /// Whether an EMP stun is on.
    pub fn jammed(&self) -> bool {
        self.emp_s > 0.0
    }

    /// Bring wounds and bleeding in line with health and the mode's rules. The host calls this after
    /// anything changes health: without injuries no limb counts as broken (spill still applies), and
    /// without bleeding no bleed is kept.
    pub fn sync(&mut self, health: &mut Health, rules: &Ruleset) {
        self.broken = if rules.injuries { health.broken() } else { ZoneSet::EMPTY };
        if !rules.bleeding {
            health.bleeding = Bleeding::default();
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlayerEvents {
    pub movement: MoveEvents,
    pub weapon: WeaponEvents,
    pub items: ItemEvents,
    /// The switch to a spare shield: the host turns it on when it is finished.
    pub switch: SwitchEvents,
    pub throw: ThrowEvents,
    pub grenade: GrenadeEvents,
    /// F (Interact) was pressed this tick and grabbed no zipline: the host looks for a door or a pick-up
    /// ([`crate::interact::target`]).
    pub interact: bool,
    /// SCRAP CLAW's claw: a swipe started (the hiss) or lands this tick (the host looks for what it meets).
    pub claw: crate::claw::ClawEvents,
    /// SCRAP CLAW's energy: the speed burst started, the guard rose or dropped.
    pub abilities: crate::claw::AbilityEvents,
    /// What the map's environment did to them this tick ([`crate::map_env`]: steam, a surge, the seal's short): the host
    /// applies it ([`crate::map_env::apply_hurt`]).
    pub hazard: crate::map_env::HazardHurt,
}

/// What the player's 40 mm grenades did this tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GrenadeEvents {
    /// A grenade left a launcher (the host flies it; the shooter's client flies its own at once).
    pub fired: Option<Launch>,
    /// It came from the UGL (its own sound and kick; a launcher gun's shot sounds and kicks as the gun's).
    pub ugl: bool,
    /// One of their own grenades went off near them: the knock they took (predicted, see [`crate::grenade`]).
    pub self_knock: Option<Vec3>,
}

/// What the throwing hand did this tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ThrowEvents {
    /// A throw key started a wind-up.
    pub started: Option<ThrowKind>,
    /// A grenade left the hand (the host flies it; the thrower's client flies its own at once).
    pub launched: Option<Launch>,
    /// A knife slash began (its sound and swing).
    pub slash_started: bool,
    /// A knife slash lands this tick: the host looks for what it meets ([`crate::interact`]'s neighbour
    /// `slash_target` on the host).
    pub slashed: bool,
}

/// What changes a player's speed: the gun they carry, an item in use, wounds, a streak's bounty, the shield tank's
/// weight and the frame (its `move_speed_mult`; SCRAP CLAW's speed burst and raised guard). Aiming and firing never
/// do (user direction 2026-10-08).
pub fn move_modifiers(
    data: &GameData,
    loadout: &Loadout,
    ws: &WeaponState,
    items: &ItemState,
    wounds: &Wounds,
) -> MoveModifiers {
    let frame = loadout.frame(data);
    let held = loadout.held(ws);
    let spec = held.spec(data);
    // A melee-only frame (SCRAP CLAW) carries no gun: its stowed PRIMARY weighs nothing.
    let gear = if frame.melee_only() { 1.0 } else { spec.move_mult_held * held.mods.move_mult };
    let mut speed = gear * frame.move_speed_mult;
    if let Some(a) = frame.claw_abilities() {
        speed *= items.claw.speed_mult(a);
    }
    if items.using.is_some() {
        speed *= data.items.use_move_mult;
    }
    let legs_broken = wounds.broken.contains(crate::Zone::Legs);
    if legs_broken {
        speed *= data.combat.broken_legs.move_mult;
    }
    if wounds.tag_slow_s > 0.0 {
        speed *= 1.0 - data.combat.wounded.tag_slow_frac;
    }
    // An EMP stun slows in proportion to its strength (nothing resists it).
    if wounds.jammed() {
        let e = &data.throwables.emp;
        speed *= 1.0 - e.slow * wounds.emp_power.clamp(0.0, 1.0);
    }
    speed *= 1.0 + wounds.bounty_speed.max(0.0);
    if wounds.carrying() {
        speed *= wounds.carry_speed.min(1.0);
    }
    MoveModifiers {
        weight: loadout.weight,
        fx: data.armor.effects(loadout.weight),
        speed_mult: speed,
        gear_mult: gear,
        legs_broken,
        no_jetpack: wounds.jammed() || wounds.carrying(),
        env: crate::map_env::MoveEffect::NONE,
    }
}

pub fn weapon_env(data: &GameData, ms: &MoveState, wounds: &Wounds) -> WeaponEnv {
    WeaponEnv {
        mode: ms.mode,
        sprinting: ms.sprinting,
        crouched: ms.stance != Stance::Stand && ms.mode == MoveMode::Ground,
        speed_frac: ms.horizontal_speed() / data.movement.speed.jog,
        broken_arms: wounds.broken.contains(crate::Zone::Arms),
        hands_busy: false,
        raise: false,
    }
}

/// Advance one player by one tick: movement first, then items and the weapon (which see the new movement
/// state). An item in use keeps the gun down.
#[allow(clippy::too_many_arguments)]
pub fn step(
    data: &GameData,
    level: &Level,
    loadout: &Loadout,
    ms: &mut MoveState,
    ws: &mut WeaponState,
    items: &mut ItemState,
    wounds: &mut Wounds,
    input: &InputFrame,
) -> PlayerEvents {
    let dt = data.tick_dt();
    let input = input.sanitized();
    let frame = loadout.frame(data);
    let melee_only = frame.melee_only();
    let ads = crate::input::Buttons::ADS;
    // SCRAP CLAW's energy first (the burst and the guard change this tick's speed): the burst on the frame's ability
    // key, the guard on the aim button (a melee-only frame has no sights), each while the claw is free (no item in
    // use, not mantling, no throwable in hand).
    let abilities = match frame.claw_abilities() {
        Some(a) => {
            let free = !items.hands_busy()
                && ms.mode != MoveMode::Mantle
                && items.throw.selected.is_none()
                && !items.throw.busy();
            let guard_held = melee_only && input.buttons.held(ads);
            items.claw.step_abilities(a, input.ability, guard_held, free, data.net.tick_hz)
        }
        None => Default::default(),
    };
    // A melee-only frame never draws, fires, aims, reloads or checks its stowed PRIMARY: the gun's keys reach no
    // gun (primary fire and the aim button are the claw's, below and above).
    let mut gun_input = input;
    if melee_only {
        use crate::input::Buttons as B;
        let gun_keys = B::FIRE | B::ADS | B::RELOAD | B::MAG_CHECK | B::FIRE_MODE | B::UGL | B::LASER;
        gun_input.buttons.set(gun_keys, false);
        gun_input.reload_slot = 0;
        gun_input.slot = 0;
    }
    // A campaign carrier holds its sidearm (both hands on the item, `Wounds::carry_speed`): it goes to the sidearm and
    // picks no other gun until it lets go. Without a sidearm it keeps the gun it has.
    if wounds.carrying() && loadout.gun(crate::weapon::WeaponSlot::Sidearm).is_some() {
        let held = match ws.action {
            WeaponAction::Holstering { to, .. } => to,
            _ => ws.slot,
        };
        gun_input.slot =
            if held == crate::weapon::WeaponSlot::Sidearm { 0 } else { crate::weapon::WeaponSlot::Sidearm.number() };
    }
    // The map's environment at the feet (water, a current, steam: `crate::map_env`), at the raid moment the level was
    // posed at: into the controller, and its damage and the seal below.
    let env_here = level.world.env_at(ms.pos);
    let mods = move_modifiers(data, loadout, ws, items, wounds).with_env(&env_here.movement);
    let interact_press = input.buttons.pressed(ws.prev_buttons, crate::input::Buttons::INTERACT);
    movement::drag(ms, wounds.drag);
    let movement = movement::step(data, level, ms, &input, &mods, dt);
    let mut env = weapon_env(data, ms, wounds);
    let lowered = env.sprinting || env.mode == MoveMode::Mantle;
    // A weapon slot picked (1/2/3, the wheel): a throwable in hand (not yet thrown) is put away for it, and the gun
    // goes away for the new one unless an item or a throw keeps the hands busy, or a mantle.
    let mut holster_started = None;
    if let Some(to) = gun_input.slot_pick().filter(|s| loadout.gun(*s).is_some()) {
        if items.throw.selected.is_some() && items.throw.windup.is_none() && items.throw.slash == 0 {
            items.throw.selected = None;
            items.throw.charge_ticks = 0;
        }
        if !items.hands_busy() && !items.throw.busy() && ms.mode != MoveMode::Mantle {
            let was = ws.action;
            ws.request_switch(data, loadout.held(ws), to);
            if !matches!(was, WeaponAction::Holstering { .. }) && ws.swapping() {
                holster_started = Some(to);
            }
        }
    }
    let hands_free = matches!(ws.action, WeaponAction::Ready | WeaponAction::MagChecking { .. });
    // No item while a throw is in hand.
    let throwing = items.throw.busy();
    // The switch to a spare shield (a run does not matter). It and an item in use keep each other out.
    let can_switch = loadout.has_spare()
        && hands_free
        && !throwing
        && items.throw.selected.is_none()
        && items.using.is_none()
        && ms.mode != MoveMode::Mantle;
    let switch_ev = items.switch.step(&data.shield.spare, &gun_input, can_switch, data.net.tick_hz);
    let free = hands_free && !throwing && !items.switch.busy() && !switch_ev.finished;
    let item_ev =
        items.step(&data.items, &loadout.kit, &gun_input, free, lowered, loadout.raid, data.net.tick_hz);
    // The gun stays down while an item is in hand and on the tick it is put away, except when a reload
    // cancelled it: that one-tick request must reach the weapon, or it would be lost.
    let reload_request = gun_input.buttons.held(crate::input::Buttons::RELOAD) || gun_input.reload_slot != 0;
    // A throw: with the gun idle (not reloading), no item in hand, and not mantling (a sprint is fine).
    let can_throw = hands_free
        && !items.hands_busy()
        && item_ev.finished.is_none()
        && !reload_request
        && ms.mode != MoveMode::Mantle;
    let t = &data.throwables;
    let hand =
        items.throw.step_with(&t.throw, Some(&t.knife), input.buttons, input.throw_pick, can_throw, data.net.tick_hz);
    let launched = hand.released.map(|(kind, seq, style, charge)| {
        let (eye, vel, (yaw, pitch)) = (ms.eye_pos(), ms.vel, (input.yaw, input.pitch));
        if style == throwable::ThrowStyle::Aimed {
            let s = throwable::aim::solve_throw(t, level, kind, eye, yaw, pitch, dt);
            return Launch { kind, seq, origin: s.origin, vel: s.vel, style, charge: s.charge, team: None };
        }
        let (origin, vel) = if kind == ThrowKind::Knife {
            throwable::launch_knife(t, &level.world, eye, vel, yaw, pitch)
        } else {
            throwable::launch_charged(&t.throw, &level.world, eye, vel, yaw, pitch, style, charge)
        };
        Launch { kind, seq, origin, vel, style, charge, team: None }
    });
    env.hands_busy = items.hands_busy()
        || switch_ev.finished
        || (switch_ev.cancelled && !reload_request)
        || item_ev.finished.is_some()
        || (item_ev.cancelled && !reload_request)
        || items.throw.busy();
    let mut weapon_input = gun_input;
    if items.throw.busy() || items.throw.block_mouse || hand.released.is_some() {
        weapon_input.buttons.set(crate::input::Buttons::FIRE | crate::input::Buttons::ADS, false);
    }
    // The UGL: a press waits for the gun to come up (it raises the gun from a sprint as a trigger pull does).
    env.raise = items.gl.press(gun_input.buttons);
    let held = loadout.held(ws).clone();
    let mut weapon = ws.step(data, &held, &weapon_input, &env);
    weapon.holster_started = holster_started;
    // The gun is away: the one picked comes out.
    if let Some(to) = weapon.holstered
        && let Some(gun) = loadout.gun(to)
    {
        ws.draw(data, gun, to);
        weapon.drawn = Some(to);
    }
    let held = loadout.held(ws);
    let mut grenade = GrenadeEvents::default();
    // It fires with the gun up and idle and the hands free; a reload, a mantle or anything in hand drops the press.
    let ugl_busy = env.hands_busy || matches!(ws.action, WeaponAction::Reloading { .. }) || ms.mode == MoveMode::Mantle;
    let g = &data.throwables.grenade;
    // A launcher gun's shot is a 40 mm grenade, along the shot's aim.
    if held.spec(data).ballistics == Ballistics::Grenade
        && let Some(shot) = weapon.shot
    {
        let (yaw, pitch) = shot.aim(input.yaw, input.pitch);
        let (origin, vel) = grenade::launch(g, &level.world, ms.eye_pos(), ms.vel, yaw, pitch);
        items.throw.seq = items.throw.seq.wrapping_add(1);
        let seq = items.throw.seq;
        grenade.fired = Some(Launch {
            kind: ThrowKind::Grenade,
            seq,
            origin,
            vel,
            style: ThrowStyle::Launched,
            ..Default::default()
        });
    }
    // Only the gun that carries the UGL fires it (a sidearm in hand does not).
    let ugl_ready = ws.is_ready() && !ws.lowered() && grenade.fired.is_none() && held.ugl_rounds > 0;
    if items.gl.fire(&g.ugl, ugl_ready, ugl_busy, data.net.tick_hz) {
        grenade.ugl = true;
        let (origin, vel) = grenade::launch(g, &level.world, ms.eye_pos(), ms.vel, input.yaw, input.pitch);
        items.throw.seq = items.throw.seq.wrapping_add(1);
        let seq = items.throw.seq;
        grenade.fired = Some(Launch {
            kind: ThrowKind::Grenade,
            seq,
            origin,
            vel,
            style: ThrowStyle::Launched,
            ..Default::default()
        });
    }
    // Our own grenades: where and when each goes off, flown now as the host will fly it; their knock comes on that
    // tick, here and on the host alike.
    for l in [launched, grenade.fired].into_iter().flatten().filter(|l| l.kind == ThrowKind::Grenade) {
        if let Some((ticks, at)) = throwable::predict_blast(&data.throwables, level, &l, dt) {
            items.gl.expect(l.seq, ticks, at);
        }
    }
    for at in items.gl.due() {
        if let Some(dv) = grenade::self_knock(data, level, ms, at) {
            movement::knock(ms, dv);
            grenade.self_knock = Some(dv);
        }
    }
    wounds.tag_slow_s = (wounds.tag_slow_s - dt).max(0.0);
    wounds.emp_s = (wounds.emp_s - dt).max(0.0);
    if wounds.emp_s <= 0.0 {
        wounds.emp_power = 0.0;
    }
    let throw =
        ThrowEvents { started: hand.started, launched, slash_started: hand.slash_started, slashed: hand.slashed };
    let interact = interact_press && !movement.zip_attached;
    // SCRAP CLAW's swipe (Melee; on a melee-only frame primary fire too, held: again as soon as it can, unless a
    // throwable is in hand): the claw is its own arm, so a gun stays up and keeps firing; it waits while the hands
    // climb (a mantle), hold an item, or the guard is up. Other frames have no claw: the key does nothing.
    let claw = match frame.claw() {
        Some(c) => {
            let free = !items.hands_busy() && ms.mode != MoveMode::Mantle && items.claw.guard.is_none();
            let fire = melee_only
                && input.buttons.held(crate::input::Buttons::FIRE)
                && items.throw.selected.is_none()
                && !items.throw.busy()
                && hand.released.is_none();
            items.claw.step(&c.swipe, input.melee || fire, free, data.net.tick_hz)
        }
        None => Default::default(),
    };
    let hazard = crate::map_env::tick(&env_here, level.world.seal_spec().as_ref(), &mut ms.seal_spent_s, dt);
    PlayerEvents { movement, weapon, items: item_ev, switch: switch_ev, throw, grenade, interact, claw, abilities, hazard }
}

#[cfg(test)]
#[path = "player_slot_tests.rs"]
mod slot_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Buttons;
    use crate::movement::collision::{Brush, BrushKind};
    use glam::{Vec2, Vec3};

    fn flat() -> Level {
        let mut level = Level::default();
        level.world.push(Brush::cuboid(
            Vec3::splat(-100.0).with_y(-1.0),
            Vec3::splat(100.0).with_y(0.0),
            BrushKind::Solid,
        ));
        level
    }

    /// Aiming and firing never slow you or end a sprint (user direction 2026-10-08): a run with the gun up is as
    /// fast as one without, for every gun, and an aimed sprint fires once the gun is up.
    #[test]
    fn aiming_and_firing_never_slow_movement() {
        let d = GameData::embedded();
        let level = flat();
        let l = Loadout::default_for(&d, Mode::Tdm);
        let weight = d.armor.effects(l.weight).move_mult;
        for gun in ["ar7_mako", "vk50_warden", "sk9_skink"] {
            let weapon = WeaponLoadout::resolve(&d, gun, &[crate::data::AmmoChoice::STANDARD], &[]).unwrap();
            let l = Loadout { weapon, ..l.clone() };
            let held = l.weapon.spec(&d).move_mult_held * l.weapon.mods.move_mult * weight;
            for (bits, speed) in [
                (0, d.movement.speed.jog),
                (Buttons::ADS, d.movement.speed.jog),
                (Buttons::ADS | Buttons::FIRE, d.movement.speed.jog),
                (Buttons::SPRINT, d.movement.speed.sprint),
                (Buttons::SPRINT | Buttons::ADS, d.movement.speed.sprint),
                (Buttons::SPRINT | Buttons::FIRE, d.movement.speed.sprint),
                (Buttons::SPRINT | Buttons::ADS | Buttons::FIRE, d.movement.speed.sprint),
            ] {
                let mut ms = MoveState::spawn(Vec3::ZERO, 1.6);
                let mut ws = WeaponState::new(&d, &l.weapon);
                let mut items = ItemState::new(&l.kit);
                let mut wounds = Wounds::default();
                let mut shots = 0;
                // two seconds of running
                for t in 0..2 * d.net.tick_hz {
                    // Fire is pressed every other tick, so the bolt gun fires too.
                    let held = if t % 2 == 1 { bits & !Buttons::FIRE } else { bits };
                    let run = InputFrame { movement: Vec2::Y, buttons: Buttons(held), ..Default::default() };
                    let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &run);
                    shots += ev.weapon.shot.is_some() as u32;
                }
                let want = speed * held;
                assert!(
                    (ms.horizontal_speed() - want).abs() < 0.05,
                    "{gun} {bits:#x}: {} vs {want}",
                    ms.horizontal_speed()
                );
                assert_eq!(ms.sprinting, bits & Buttons::SPRINT != 0, "{gun} {bits:#x}");
                if bits & Buttons::ADS != 0 {
                    assert_eq!(ws.ads, 1.0, "{gun} {bits:#x}: aimed on the move");
                }
                if bits & Buttons::FIRE != 0 {
                    assert!(shots > 0, "{gun} {bits:#x}: fires on the move");
                }
            }
        }
    }

    /// A streak's bounty speed goes through the movement speed multiplier: a run with +15 % is 15 % faster, jog
    /// and sprint, as the host and the owner's prediction both step it.
    #[test]
    fn the_bounty_speed_makes_a_run_faster() {
        let d = GameData::embedded();
        let level = flat();
        let l = Loadout::default_for(&d, Mode::Ffa);
        let run = |bits: u16, bonus: f32| {
            let mut ms = MoveState::spawn(Vec3::ZERO, 1.6);
            let mut ws = WeaponState::new(&d, &l.weapon);
            let mut items = ItemState::new(&l.kit);
            let mut wounds = Wounds { bounty_speed: bonus, ..Default::default() };
            let input = InputFrame { movement: Vec2::Y, buttons: Buttons(bits), ..Default::default() };
            for _ in 0..2 * d.net.tick_hz {
                step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &input);
            }
            assert_eq!(wounds.bounty_speed, bonus, "a step keeps it (only the host changes it)");
            ms.horizontal_speed()
        };
        let streak = &d.rules.streaks;
        let bonus = streak.bounty_speed(Mode::Ffa, streak.bounty.min + 2);
        assert!(bonus > 0.0);
        for bits in [0, Buttons::SPRINT] {
            let (plain, fast) = (run(bits, 0.0), run(bits, bonus));
            assert!((fast / plain - (1.0 + bonus)).abs() < 0.01, "{bits:#x}: {plain} -> {fast}");
        }
    }

    /// A campaign carrier (`Wounds::carry_speed`) runs at its share of the speed, has no jetpack, and goes to its
    /// sidearm and stays on it whatever slot it picks.
    #[test]
    fn a_carrier_is_slow_jetless_and_keeps_its_sidearm() {
        let d = GameData::embedded();
        let level = flat();
        let l = Loadout::default_for(&d, Mode::Campaign);
        assert!(l.gun(WeaponSlot::Sidearm).is_some(), "the default loadout has a sidearm");
        let run = |carry: f32, pick: u8| {
            let mut ms = MoveState::spawn(Vec3::ZERO, 1.6);
            let mut ws = WeaponState::new(&d, &l.weapon);
            let mut items = ItemState::new(&l.kit);
            let mut wounds = Wounds { carry_speed: carry, ..Default::default() };
            let input = InputFrame { movement: Vec2::Y, slot: pick, ..Default::default() };
            for _ in 0..3 * d.net.tick_hz {
                step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &input);
            }
            (ms.horizontal_speed(), ws.slot, move_modifiers(&d, &l, &ws, &items, &wounds).no_jetpack)
        };
        let (free, slot, jetless) = run(0.0, 0);
        assert_eq!((slot, jetless), (WeaponSlot::Primary, false));
        let (slow, slot, jetless) = run(0.8, WeaponSlot::Primary.number());
        assert_eq!(slot, WeaponSlot::Sidearm, "to the sidearm, and it stays there");
        assert!(jetless);
        // the carry share, on the sidearm's own (a little quicker than the rifle's)
        assert!(slow / free > 0.7 && slow / free < 0.9, "{free} -> {slow}");
    }

    /// Every loadout slides from its own run (review: a Heavy tank with the Warden jogged at 3.93 m/s, under the old
    /// fixed 4.0 m/s threshold): every weight class with every gun, bare and with its slowest part in each
    /// category, slides from a forward jog without sprint; a walk never slides.
    #[test]
    fn every_loadout_slides_from_its_own_run() {
        let d = GameData::embedded();
        let level = flat();
        let base = Loadout::default_for(&d, Mode::Tdm);
        for gun in &d.weapons.weapons {
            let mut slowest: Vec<&crate::data::AttachmentSpec> = vec![];
            for a in d.attachments.attachments.iter().filter(|a| a.fits.contains(&gun.id)) {
                let slower = |s: &&crate::data::AttachmentSpec| a.move_mult.unwrap_or(1.0) < s.move_mult.unwrap_or(1.0);
                match slowest.iter().position(|s| s.cat == a.cat) {
                    Some(i) if slower(&slowest[i]) => slowest[i] = a,
                    Some(_) => {}
                    None => slowest.push(a),
                }
            }
            let slow: Vec<String> = slowest.iter().map(|a| a.id.clone()).collect();
            for parts in [vec![], slow] {
                let weapon = WeaponLoadout::resolve(&d, &gun.id, &[crate::data::AmmoChoice::STANDARD], &parts).unwrap();
                for weight in [WeightClass::None, WeightClass::Light, WeightClass::Medium, WeightClass::Heavy] {
                    let l = Loadout { weapon: weapon.clone(), weight, ..base.clone() };
                    for (bits, want) in [(0, true), (Buttons::WALK, false)] {
                        let mut ms = MoveState::spawn(Vec3::ZERO, 1.6);
                        let mut ws = WeaponState::new(&d, &l.weapon);
                        let mut items = ItemState::new(&l.kit);
                        let mut wounds = Wounds::default();
                        let run = InputFrame { movement: Vec2::Y, buttons: Buttons(bits), ..Default::default() };
                        for _ in 0..60 {
                            step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &run);
                        }
                        let speed = ms.horizontal_speed();
                        let crouch = InputFrame { buttons: Buttons(bits | Buttons::CROUCH), ..run };
                        let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &crouch);
                        let why = format!("{} {parts:?} {weight:?} {bits:#x} at {speed} m/s", gun.id);
                        assert_eq!(ev.movement.slide_started, want, "{why}");
                    }
                }
            }
        }
    }

    #[test]
    fn using_an_item_keeps_the_gun_down_and_slows_you() {
        let d = GameData::embedded();
        let mut level = Level::default();
        level.world.push(Brush::cuboid(
            Vec3::splat(-100.0).with_y(-1.0),
            Vec3::splat(100.0).with_y(0.0),
            BrushKind::Solid,
        ));
        let l = Loadout::default_for(&d, Mode::Tdm);
        let mut ms = MoveState::spawn(Vec3::ZERO, 1.6);
        let mut ws = WeaponState::new(&d, &l.weapon);
        ws.action = WeaponAction::Ready;
        let mut items = ItemState::new(&l.kit);
        let mut wounds = Wounds::default();
        let walk = InputFrame { movement: Vec2::Y, ..Default::default() };
        let (use_item, use_zone) = crate::items::encode_pick(0, None);
        let ev =
            step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &InputFrame { use_item, use_zone, ..walk });
        assert!(ev.items.started.is_some());
        for _ in 0..90 {
            step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &walk);
        }
        assert!(items.using.is_some(), "a trauma kit takes longer than 1.5 s");
        let mako = d.weapon("ar7_mako").unwrap();
        let want =
            d.movement.speed.jog * mako.move_mult_held * d.items.use_move_mult * d.armor.effects(l.weight).move_mult;
        assert!((ms.horizontal_speed() - want).abs() < 0.05, "{} vs {want}", ms.horizontal_speed());
        // pulling the trigger cancels the item (it is kept), and the gun takes as long to come up as after a sprint
        let fire = InputFrame { buttons: Buttons(Buttons::FIRE), ..walk };
        let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &fire);
        assert!(ev.items.cancelled && ev.weapon.shot.is_none());
        assert_eq!(items.count(0), l.kit[0].count, "a cancelled item is kept");
        let up = crate::weapon::secs_to_ticks(mako.sprint_to_fire_s * l.weapon.mods.sprint_to_fire, d.net.tick_hz);
        let first = (1..60)
            .find(|_| step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &fire).weapon.shot.is_some());
        assert_eq!(first, Some(up as i32));
    }

    #[test]
    fn a_reload_during_an_item_cancels_it_and_reloads() {
        let d = GameData::embedded();
        let mut level = Level::default();
        level.world.push(Brush::cuboid(
            Vec3::splat(-100.0).with_y(-1.0),
            Vec3::splat(100.0).with_y(0.0),
            BrushKind::Solid,
        ));
        let l = Loadout::default_for(&d, Mode::Tdm);
        for (bits, slot, want_slot) in [(0, 3, 2), (Buttons::RELOAD, 0, 1)] {
            let mut ms = MoveState::spawn(Vec3::ZERO, 1.6);
            let mut ws = WeaponState::new(&d, &l.weapon);
            ws.action = WeaponAction::Ready;
            ws.rounds[0] = 10;
            let mut items = ItemState::new(&l.kit);
            let mut wounds = Wounds::default();
            let idle = InputFrame::default();
            let (use_item, use_zone) = crate::items::encode_pick(0, None);
            step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &InputFrame { use_item, use_zone, ..idle });
            for _ in 0..30 {
                step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &idle);
            }
            let reload = InputFrame { buttons: Buttons(bits), reload_slot: slot, ..idle };
            let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &reload);
            assert!(ev.items.cancelled, "{bits} {slot}");
            assert!(ev.weapon.reload_started.is_some(), "the reload is not lost ({bits} {slot})");
            assert!(matches!(ws.action, WeaponAction::Reloading { slot, .. } if slot == want_slot), "{:?}", ws.action);
        }
    }

    #[test]
    fn team_deathmatch_has_no_injuries_or_bleeding_but_keeps_spill() {
        let d = GameData::embedded();
        let shr = d.ammo.resolve(
            crate::data::WeaponClass::AssaultRifle,
            crate::data::AmmoChoice { kind: crate::data::AmmoKind::Shrapnel, tier: 1 },
        );
        let bleed = shr.unwrap().bleed.unwrap();
        let spill = &d.weapons.spill_to_torso;
        for rules in [d.rules.rulesets.tdm, d.rules.rulesets.range] {
            let mut hp = Health::new(d.armor.zone_hp);
            let mut wounds = Wounds::default();
            hp.bleeding.add_stack(crate::Zone::Arms, &bleed);
            hp.apply(crate::Zone::Legs, 200.0, spill);
            wounds.sync(&mut hp, &rules);
            assert!(hp.hp[crate::Zone::Torso] < hp.max[crate::Zone::Torso], "spill applies in every mode");
            assert_eq!(wounds.broken.contains(crate::Zone::Legs), rules.injuries);
            assert_eq!(hp.bleeding.is_bleeding(), rules.bleeding);
        }
        assert_eq!(d.rules.rulesets.range, Ruleset::FULL, "the range runs the full extraction rules");
        assert!(!d.rules.rulesets.tdm.regional_items);
    }

    /// Every life in team deathmatch and free-for-all starts with the rules' smokes and molotovs (10 and 10 while
    /// testing), the gun
    /// range with its practice share; a fresh life's hand holds them.
    #[test]
    fn each_life_starts_with_the_modes_throwables() {
        let d = GameData::embedded();
        for mode in [Mode::Tdm, Mode::Ffa] {
            let l = Loadout::default_for(&d, mode);
            assert_eq!(l.throws, ThrowKit { smoke: 10, molotov: 10, grenade: 0, knife: 2, emp: 5, gas: 5 }, "{mode:?}");
            assert_eq!(l.throws, d.rules.throw_kit(mode));
            let items = ItemState::for_loadout(&l);
            assert_eq!(items.throw.left, l.throws);
            assert!(!items.throw.busy());
        }
        let range = Loadout::default_for(&d, Mode::Range);
        assert_eq!(range.throws, d.rules.range_throwables);
        assert!(range.throws.total() > 0);
        // The plain kit constructor carries none (old saves, tests).
        assert_eq!(ItemState::new(&range.kit).throw.left, ThrowKit::default());
    }

    /// A throw through the player step: the key starts the wind-up and takes one, the gun is down (no shot)
    /// until the recovery is over, the grenade leaves after the wind-up from ahead of the eye with the next
    /// number, and with none left the key does nothing.
    #[test]
    fn throwing_lowers_the_gun_and_launches_once() {
        let d = GameData::embedded();
        let level = flat();
        // One of each, whatever the mode carries (10 and 10 while testing).
        let l = Loadout {
            throws: ThrowKit { smoke: 1, molotov: 1, grenade: 0, knife: 0, ..Default::default() },
            ..Loadout::default_for(&d, Mode::Tdm)
        };
        let mut ms = MoveState::spawn(Vec3::ZERO, 1.6);
        let mut ws = WeaponState::new(&d, &l.weapon);
        let mut items = ItemState::for_loadout(&l);
        let mut wounds = Wounds::default();
        // Let the gun come up first.
        for _ in 0..120 {
            step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &InputFrame::default());
        }
        let select = InputFrame { buttons: Buttons(Buttons::THROW_SMOKE | Buttons::FIRE), ..Default::default() };
        let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &select);
        assert!(ev.throw.launched.is_none() && ev.weapon.shot.is_none());
        assert_eq!(items.throw.left.smoke, 1);
        let none = InputFrame::default();
        step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &none);
        let fire = InputFrame { buttons: Buttons(Buttons::FIRE), ..Default::default() };
        for _ in 0..crate::weapon::secs_to_ticks(d.throwables.throw.charge_s, d.net.tick_hz) + 5 {
            let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &fire);
            assert!(ev.weapon.shot.is_none() && ev.throw.launched.is_none());
            assert_eq!(ws.ads, 0.0);
        }
        step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &none);
        let mut launched = vec![];
        for _ in 0..90 {
            let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &none);
            assert!(ev.weapon.shot.is_none());
            launched.extend(ev.throw.launched);
        }
        assert_eq!(launched.len(), 1);
        // Worked out for the spot it looks at, however long it was held.
        assert_eq!(launched[0].style, crate::throwable::ThrowStyle::Aimed);
        let thrown = launched[0];
        let s = crate::throwable::aim::solve_throw(
            &d.throwables,
            &level,
            thrown.kind,
            ms.eye_pos(),
            0.0,
            0.0,
            1.0 / d.net.tick_hz as f32,
        );
        assert_eq!((thrown.vel, thrown.charge), (s.vel, s.charge));
        assert_eq!(items.throw.left.smoke, 0);
        let mol = InputFrame { buttons: Buttons(Buttons::THROW_MOLOTOV), ..Default::default() };
        step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &mol);
        let soft = InputFrame { buttons: Buttons(Buttons::ADS | Buttons::FIRE), ..Default::default() };
        let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &soft);
        assert_eq!(ev.throw.launched.unwrap().style, crate::throwable::ThrowStyle::Underhand);
        assert!(ev.weapon.shot.is_none());
        for _ in 0..120 {
            let ev = step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &soft);
            assert!(ev.weapon.shot.is_none(), "held grenade click must not shoot restored gun");
            assert_eq!(ws.ads, 0.0);
        }
        step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &none);
        let mut shot = false;
        for _ in 0..120 {
            shot |= step(&d, &level, &l, &mut ms, &mut ws, &mut items, &mut wounds, &fire).weapon.shot.is_some();
        }
        assert!(shot, "fresh click fires restored weapon");
    }

    /// A spare shield goes on at a run, the gun down meanwhile; an item cannot be used then; without a spare (or outside a
    /// raid) the key does nothing.
    #[test]
    fn a_spare_shield_goes_on_while_running() {
        let d = GameData::embedded();
        let level = Level::new(
            "flat",
            vec![Brush::block(Vec3::new(0.0, -0.5, 0.0), Vec3::new(400.0, 0.5, 400.0), BrushKind::Solid)],
        );
        let mut l = Loadout::default_for(&d, Mode::Tdm);
        l.raid = true;
        let mut run = |l: &Loadout| {
            let mut ms = MoveState::spawn(Vec3::ZERO, 1.0);
            let mut ws = WeaponState::new(&d, &l.weapon);
            let mut items = ItemState::for_loadout(l);
            let mut wounds = Wounds::default();
            let ahead = InputFrame {
                movement: Vec2::new(0.0, 1.0),
                buttons: Buttons(Buttons::SPRINT),
                ..Default::default()
            };
            for _ in 0..120 {
                step(&d, &level, l, &mut ms, &mut ws, &mut items, &mut wounds, &ahead);
            }
            assert!(ms.sprinting);
            let press = InputFrame { switch_shield: true, ..ahead };
            let started = step(&d, &level, l, &mut ms, &mut ws, &mut items, &mut wounds, &press).switch.started;
            let (use_item, use_zone) = crate::items::encode_pick(0, None);
            let heal = InputFrame { use_item, use_zone, ..ahead };
            let mut done = None;
            for k in 1..200 {
                let ev = step(&d, &level, l, &mut ms, &mut ws, &mut items, &mut wounds, &heal);
                assert!(ev.items.started.is_none() && ms.sprinting, "no repair at a run");
                if ev.switch.finished {
                    done = Some(k);
                    break;
                }
            }
            (started, done)
        };
        assert_eq!(run(&l), (false, None), "no spare");
        l.spares[0] = d.shield.tank(1);
        let ticks = crate::weapon::secs_to_ticks(d.shield.spare.switch_s, d.net.tick_hz);
        assert_eq!(run(&l), (true, Some(ticks as u32)));
    }
}
