//! Weapon slots (DESIGN_DELTAS.md section 63): swapping guns through the player's step.

use super::*;
use crate::input::Buttons;
use crate::movement::collision::{Brush, BrushKind};
use crate::weapon::{MagEstimate, secs_to_ticks};
use glam::Vec3;

fn flat() -> Level {
    let mut level = Level::default();
    level.world.push(Brush::cuboid(Vec3::splat(-100.0).with_y(-1.0), Vec3::splat(100.0).with_y(0.0), BrushKind::Solid));
    level
}

struct Rig {
    d: GameData,
    level: Level,
    l: Loadout,
    ms: MoveState,
    ws: WeaponState,
    items: ItemState,
    wounds: Wounds,
}

impl Rig {
    fn new(mode: Mode) -> Self {
        let d = GameData::embedded();
        let l = Loadout::default_for(&d, mode);
        let mut r = Rig {
            ms: MoveState::spawn(Vec3::ZERO, 1.6),
            ws: WeaponState::new(&d, &l.weapon),
            items: ItemState::for_loadout(&l),
            wounds: Wounds::default(),
            level: flat(),
            l,
            d,
        };
        // Let the gun come up.
        r.idle(120);
        r
    }

    fn tick(&mut self, f: InputFrame) -> PlayerEvents {
        step(&self.d, &self.level, &self.l, &mut self.ms, &mut self.ws, &mut self.items, &mut self.wounds, &f)
    }

    fn idle(&mut self, n: u32) {
        for _ in 0..n {
            self.tick(InputFrame::default());
        }
    }

    fn pick(&mut self, slot: WeaponSlot) -> PlayerEvents {
        self.tick(InputFrame { slot: slot.number(), ..Default::default() })
    }

    /// Ticks from a pick of `slot` until the new gun is up and ready.
    fn swap(&mut self, slot: WeaponSlot) -> u32 {
        let ev = self.pick(slot);
        assert!(ev.weapon.holster_started.is_none() || ev.weapon.holster_started == Some(slot));
        let mut n = 1;
        while !(self.ws.slot == slot && self.ws.is_ready()) {
            self.tick(InputFrame::default());
            n += 1;
            assert!(n < 600, "the swap to {slot:?} never ends: {:?}", self.ws.action);
        }
        n
    }

    fn fire(&mut self, shots: u32) -> u32 {
        let mut fired = 0;
        for t in 0..shots * 60 {
            let held = if t % 2 == 0 { Buttons::FIRE } else { 0 };
            fired +=
                self.tick(InputFrame { buttons: Buttons(held), ..Default::default() }).weapon.shot.is_some() as u32;
            if fired == shots {
                break;
            }
        }
        self.idle(30);
        fired
    }
}

/// The modes' slots (`rules.ron` `weapon_slots`): team deathmatch and free-for-all carry one main gun and a sidearm (the
/// default Wren), the gun range two main guns and a sidearm; the default loadout has no second main gun.
#[test]
fn the_modes_carry_their_slots() {
    let d = GameData::embedded();
    for mode in [Mode::Tdm, Mode::Ffa] {
        let r = d.rules.weapon_slots.get(mode);
        assert!(r.sidearm && !r.primary2, "{mode:?}");
        let l = Loadout::default_for(&d, mode);
        assert_eq!(l.slots().collect::<Vec<_>>(), [WeaponSlot::Primary, WeaponSlot::Sidearm], "{mode:?}");
        let side = l.sidearm.as_ref().unwrap();
        assert_eq!(side.spec(&d).id, "fp57_wren");
        assert_eq!(side.mags.len(), d.rules.weapon_slots.sidearm_mags as usize);
        assert!(side.spec(&d).is_sidearm());
    }
    let r = d.rules.weapon_slots.range;
    assert!(r.primary2 && r.sidearm);
    assert!(d.rules.weapon_slots.extraction.primary2, "the extraction mode: two main guns");
}

/// A swap takes the held gun's `holster_s` and then the new one's `equip_s` (the sidearm is fast both ways), whole
/// ticks; the gun in hand is the slot's, and the previous slot is remembered for the wheel's tap.
#[test]
fn a_swap_takes_the_holster_then_the_draw() {
    let mut r = Rig::new(Mode::Tdm);
    let (mako, wren) = (r.d.weapon("ar7_mako").unwrap().clone(), r.d.weapon("fp57_wren").unwrap().clone());
    let hz = r.d.net.tick_hz;
    let to_pistol = r.swap(WeaponSlot::Sidearm);
    assert_eq!(to_pistol as u16, secs_to_ticks(mako.holster_s, hz) + secs_to_ticks(wren.equip_s, hz));
    assert_eq!(r.l.held(&r.ws).spec(&r.d).id, "fp57_wren");
    assert_eq!(r.ws.last_slot, WeaponSlot::Primary);
    let back = r.swap(WeaponSlot::Primary);
    assert_eq!(back as u16, secs_to_ticks(wren.holster_s, hz) + secs_to_ticks(mako.equip_s, hz));
    assert!(to_pistol < back, "out to the sidearm is quicker than back to the rifle");
    assert_eq!(r.ws.last_slot, WeaponSlot::Sidearm);
    // The swap's events: it starts going away, it is away (the swap), the new one comes out.
    let ev = r.pick(WeaponSlot::Sidearm);
    assert!(matches!(r.ws.action, WeaponAction::Holstering { to: WeaponSlot::Sidearm, .. }), "{ev:?}");
    let mut drawn = None;
    for _ in 0..60 {
        let ev = r.tick(InputFrame::default());
        if ev.weapon.drawn.is_some() {
            assert_eq!(ev.weapon.holstered, Some(WeaponSlot::Sidearm));
            drawn = ev.weapon.drawn;
            break;
        }
    }
    assert_eq!(drawn, Some(WeaponSlot::Sidearm));
}

/// Nothing fires while a gun goes away or comes out, and a pick of a slot the loadout lacks (PRIMARY 2 in team
/// deathmatch) or of the gun in hand does nothing.
#[test]
fn no_shot_mid_swap_and_empty_slots_do_nothing() {
    let mut r = Rig::new(Mode::Tdm);
    let ev = r.pick(WeaponSlot::Primary2);
    assert!(ev.weapon.holster_started.is_none() && r.ws.is_ready() && r.ws.slot == WeaponSlot::Primary);
    r.pick(WeaponSlot::Primary);
    assert!(r.ws.is_ready(), "the gun in hand: nothing to do");
    r.pick(WeaponSlot::Sidearm);
    let fire = InputFrame { buttons: Buttons(Buttons::FIRE), ..Default::default() };
    for _ in 0..20 {
        assert!(r.tick(fire).weapon.shot.is_none(), "{:?}", r.ws.action);
        r.tick(InputFrame::default());
    }
}

/// Ammo stays per gun: each gun keeps its rounds per magazine, the magazine in it and its fire mode while it is put
/// away (a gun drawn for the first time this life starts full); the mag check reads the gun in hand. The shot counter
/// (it names shot claims) carries on across swaps.
#[test]
fn ammo_and_the_mag_check_stay_per_gun() {
    let mut r = Rig::new(Mode::Tdm);
    let (mako_cap, wren_cap) = (r.l.weapon.mag_capacity, r.l.sidearm.as_ref().unwrap().mag_capacity);
    assert_eq!(r.fire(5), 5);
    assert_eq!(r.ws.mag(), mako_cap - 5);
    // The fire mode on the Mako goes to semi and must come back with it.
    r.tick(InputFrame { buttons: Buttons(Buttons::FIRE_MODE), ..Default::default() });
    r.idle(2);
    let mode = r.ws.fire_mode;
    let seq = r.ws.shot_seq;
    r.swap(WeaponSlot::Sidearm);
    assert_eq!(r.ws.mag(), wren_cap, "the sidearm comes out full the first time");
    assert_eq!(r.ws.rounds.len(), r.l.sidearm.as_ref().unwrap().mags.len());
    assert_eq!(r.fire(2), 2);
    assert_eq!(r.ws.shot_seq, seq + 2, "one shot counter for every gun");
    assert_eq!(r.ws.stowed(WeaponSlot::Primary).map(|s| s.rounds[0]), Some(mako_cap - 5));
    r.swap(WeaponSlot::Primary);
    assert_eq!(r.ws.mag(), mako_cap - 5, "the rifle's rounds came back");
    assert_eq!(r.ws.fire_mode, mode);
    assert_eq!(r.ws.stowed(WeaponSlot::Sidearm).map(|s| s.rounds[0]), Some(wren_cap - 2));
    // The mag check reads the gun in hand.
    r.swap(WeaponSlot::Sidearm);
    r.tick(InputFrame { buttons: Buttons(Buttons::MAG_CHECK), ..Default::default() });
    let mut est = None;
    for _ in 0..120 {
        est = est.or(r.tick(InputFrame::default()).weapon.mag_checked);
    }
    assert_eq!(est, Some(MagEstimate::from_rounds(wren_cap - 2, wren_cap)));
    assert!(r.ws.card.is_some());
    r.pick(WeaponSlot::Primary);
    assert!(r.ws.card.is_none(), "the card goes with the gun");
}

/// A swap cancels a reload (the magazine in the gun stays), a pick while the gun goes away changes where it goes, and
/// picking the gun in hand again brings it back up.
#[test]
fn a_swap_cancels_a_reload_and_can_change_its_mind() {
    let mut r = Rig::new(Mode::Tdm);
    let cap = r.l.weapon.mag_capacity;
    r.fire(3);
    r.tick(InputFrame { buttons: Buttons(Buttons::RELOAD), ..Default::default() });
    assert!(matches!(r.ws.action, WeaponAction::Reloading { .. }));
    r.idle(5);
    r.pick(WeaponSlot::Sidearm);
    assert!(r.ws.swapping());
    r.idle(4);
    r.pick(WeaponSlot::Primary);
    // Back up as far as it went down (five ticks in, four to go after this one).
    assert!(matches!(r.ws.action, WeaponAction::Equipping { left: 4 }), "back up: {:?}", r.ws.action);
    r.idle(120);
    assert_eq!((r.ws.slot, r.ws.mag(), r.ws.loaded), (WeaponSlot::Primary, cap - 3, 0), "no reload happened");
    // In the range (two main guns) a pick mid-swap retargets it.
    let mut r = Rig::new(Mode::Range);
    let d = GameData::embedded();
    r.l.primary2 = super::extra_gun(&d, "vk50_warden", &[], &[AmmoChoice::STANDARD], 4);
    r.pick(WeaponSlot::Sidearm);
    r.pick(WeaponSlot::Primary2);
    r.idle(240);
    assert_eq!(r.ws.slot, WeaponSlot::Primary2);
    assert_eq!(r.l.held(&r.ws).spec(&d).id, "vk50_warden");
    assert_eq!(r.ws.rounds.len(), 4);
}

/// The scroll wheel cycles the carried slots in order, wrapping; a loadout without a sidearm cycles the main guns.
#[test]
fn the_wheel_cycles_the_carried_slots() {
    let d = GameData::embedded();
    let mut l = Loadout::default_for(&d, Mode::Range);
    assert_eq!(l.cycle(WeaponSlot::Primary, false), WeaponSlot::Sidearm, "no PRIMARY 2: on to the sidearm");
    assert_eq!(l.cycle(WeaponSlot::Sidearm, false), WeaponSlot::Primary);
    assert_eq!(l.cycle(WeaponSlot::Primary, true), WeaponSlot::Sidearm);
    l.primary2 = l.sidearm.clone().map(|_| l.weapon.clone());
    assert_eq!(l.cycle(WeaponSlot::Primary, false), WeaponSlot::Primary2);
    assert_eq!(l.cycle(WeaponSlot::Primary2, false), WeaponSlot::Sidearm);
    l.sidearm = None;
    assert_eq!(l.cycle(WeaponSlot::Primary2, false), WeaponSlot::Primary);
    l.primary2 = None;
    assert_eq!(l.cycle(WeaponSlot::Primary, false), WeaponSlot::Primary, "one gun: it stays");
}

/// The gun in hand sets the move speed (the sidearm is the lightest), and a throwable taken in hand is put away by a
/// weapon pick.
#[test]
fn the_gun_in_hand_sets_the_speed_and_a_pick_puts_a_throwable_away() {
    let mut r = Rig::new(Mode::Range);
    r.l.weapon = WeaponLoadout::resolve(&r.d, "vk50_warden", &[AmmoChoice::STANDARD], &[]).unwrap();
    r.ws = WeaponState::new(&r.d, &r.l.weapon);
    r.idle(120);
    let speed = |r: &Rig| move_modifiers(&r.d, &r.l, &r.ws, &r.items, &r.wounds).gear_mult;
    let rifle = speed(&r);
    r.swap(WeaponSlot::Sidearm);
    assert!(speed(&r) > rifle, "{} vs {rifle}", speed(&r));
    // A smoke in hand: a pick of the main gun puts it away and swaps.
    r.tick(InputFrame { buttons: Buttons(Buttons::THROW_SMOKE), ..Default::default() });
    r.idle(1);
    assert!(r.items.throw.selected.is_some());
    r.pick(WeaponSlot::Primary);
    assert!(r.items.throw.selected.is_none());
    assert!(r.ws.swapping(), "{:?}", r.ws.action);
}
