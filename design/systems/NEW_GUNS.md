# New guns: LF-3 Lanternfish and WR-8 Walrus (2026-12-07)

The user picked two guns in `art/DIRECTION_LOG.md` 52 (not picked: LMG, battle rifle, machine pistol):

- **an energy beam rifle**: strong against halos, weak against bare frames. It is the players' own colony tech, its
  ammo is an energy cell, and its heat or charge reads as an estimate, never a number;
- **a heavy pump shotgun**: slower and harder-hitting than the BK-12 Bison, pump action, a tight spread, and
  shell-by-shell reloads.

Both designs are original. The numbers live in `game/assets/data/` (`weapons.ron`, `ammo.ron`, `attachments.ron`,
`recoil_patterns.ron`, `penetration.ron`, loot tables), and the design JSON `design/systems/data/weapons.slice.json`
carries the same values (the `design_sync` test fails if they drift). The models and their sockets are in
`assets/weapons/new_guns_NOTES.md`. The preview is `art/mocks/new_guns/new_guns_preview.png`.

## Roster

| id | name | class | prefix | slot | in one line |
|---|---|---|---|---|---|
| `lf3_lanternfish` | LF-3 Lanternfish | energy (new class) | `LANTERN` | primary | a steady beam of pulses that halos drink up; it overheats |
| `wr8_walrus` | WR-8 Walrus | shotgun | `WALRUS` | primary | a slow, heavy 8 gauge pump with a tight pattern |

The names follow the roster's pattern: a two-letter maker code, a number, and an animal (Mako, Hornet, Heron, Bison,
Wren, Mastiff). A lanternfish carries its own light; the walrus is the heavy one on the ice (RIMEWELL, Calve).

## LF-3 Lanternfish: the energy beam

### Lore
The colony copied the Listener's beam receivers. Every receiver needs a rime-glass coil
(CAMPAIGN_LORE_BIBLE.md 3), and every halo core is a grown piece of the same glass. The Lanternfish is a colony
workshop prototype: a receiver coil run backwards, focused through a faceted rime-glass lens. A halo is rime glass,
so it soaks up the beam like a sponge and breaks fast. Flesh and plating are not glass, so the pulses only warm
them. This is why the gun is great against shields and poor against bare frames. The cell is a colony power cell
(the same family as the station cells on RIMEWELL), not a cartridge.

### The mechanic: a continuous beam with heat (not a charge-up)
Two candidates were considered:

1. **A charge-up shot** (hold to charge, release to fire one bolt). Each bolt would have to do a lot of damage to be
   worth the wait. But the halo multiplier means a big bolt breaks any arc in one hit, so in practice it would be a
   railgun: a one-hit shield delete followed by a weak follow-up. It also overlaps the Warden's job (one big hit per
   second), and it hides the "estimate" in a charge bar that wants to show a percentage.
2. **A continuous beam with heat** (hold to fire a steady stream of pulses; heat builds; overheat locks the gun while
   it vents). **Chosen.** Each pulse is a hitscan shot (20 a second) through the existing shot pipeline. That reuses
   the host's lag-compensated claims, the halo arcs, the zones and the penetration, with no new netcode. Heat is a
   per-gun float in the sim, replicated like the magazine. The player reads it the same way as the mag check: the
   gun's coil and lens glow brighter, the HUD shows one word (HOT, then OVERHEATED / VENTING), and the sound
   changes. The exact heat value is never shown (CLAUDE.md: no exact counters).

The beam wins because it is a different skill from every gun we have. It is a tracking gun (hold the beam on the
target, no recoil spikes, no head bonus), so it rewards smooth aim instead of flicks or burst timing. It also gives
the gun two clocks to manage: the heat (about 1.4 s of trigger) and the cell (60 pulses, about two heat bars).

### Numbers (`weapons.ron` `lf3_lanternfish`)

| stat | value | why |
|---|---|---|
| damage per pulse | 19 (falloff 19 to 40 m, 16 at 80 m, 13 at 120 m, min 13) | a long, flat range: the beam does not drop |
| rate | 1200 RPM (one pulse per 0.05 s = 6 ticks at 120 Hz, 3 at 60 Hz); `ads_rpm_mult` 1.0 | a steady stream |
| zone multipliers | head 1.0, torso 1.0, arms 0.8, legs 0.85 | **no head bonus**: a tracking gun, not a flick gun |
| halo pen (ammo class `energy`) | x2.6 T1, x2.8 T2, x3.0 T3, x3.2 T4 | the glass drinks the beam; fuller halos bite harder |
| cell | `lantern_cell_std` 60 pulses (3 s of beam); `lantern_cell_hc` 90 pulses (reload x1.12, ADS x1.05, move x0.99) | one cell is about two heat bars |
| heat | overheat after **28 pulses** (1.35 s of trigger); cools at 0.8 per second after 0.25 s off the trigger; an overheat **vents for 1.6 s** (no fire) and then the heat is 0 | about 3.5 T4 kills' worth of pulses per bar, and an overheat mid-fight is a death sentence |
| handling | equip 0.8 s, ADS 0.2 s, move x0.96, sprint-to-fire 0.16 s | as heavy as a DMR: it is long and front-heavy |
| reload | 2.0 s tactical, 2.4 s empty | the cell swaps in one motion |
| spread | hip 0.9 deg max, walking 1.0, full move 2.2; aimed 0.05 on the move; tiny bloom | the beam is accurate; the work is in tracking |
| recoil | `lanternfish_recoil_pattern`: a gentle climb for 12 pulses (0.14 deg falling to 0.065), then a slow ±0.06 deg weave with no net drift | a wobble you track, not a kick you pull down |
| ammo types | Standard only (`AmmoTypeSpec::except: [energy]` on AP and Shrapnel) | a cell is not a cartridge |
| penetration | calibre `cell`, power 2.0 | thin cover only |

The heat state machine (`vetf_sim::weapon::WeaponState::step`):

- every pulse adds `1 / shots_to_overheat` heat;
- reaching full heat sets the vent timer (`vent_s`), and `WeaponEvents::overheated` fires;
- while venting the gun does not fire (pressing FIRE sets `vent_blocked`, which plays a dry click), and the heat
  drains to 0 over the vent; at the end `vented` fires;
- otherwise heat cools by `cool_per_s` once the trigger has been off for `cool_delay_s`;
- all timings are whole ticks at 60 and 120 Hz.

`HeatLevel` turns the heat into a coarse look: COOL below 0.35, WARM to 0.7, HOT above, and OVERHEATED while venting.
That level is all the client shows: the glow strength (`weapon_models.ron` `heat_glow`), the HUD word and the vent
hood opening (`MoveWhen::Vent`).

Swapping guns resets the heat. A swap takes about 1.3 s (holster plus equip), close to the 1.6 s vent, so it is
not an exploit. This is documented here so nobody "fixes" it by accident.

### TTK per halo tier (torso, every pulse hits, aimed)
Torso HP 120. Torso arc shield T1 40, T2 60, T3 80, T4 100. Shots, then time from first to last shot:

| range | bare | T1 | T2 | T3 | T4 |
|---|---|---|---|---|---|
| 0-40 m | 7 (0.30 s) | 8 (0.35 s) | 8 (0.35 s) | 8 (0.35 s) | 8 (0.35 s) |
| 60 m | 7 (0.30 s) | 8 (0.35 s) | 9 (0.40 s) | 9 (0.40 s) | 9 (0.40 s) |
| 100 m | 9 (0.40 s) | 10 (0.45 s) | 10 (0.45 s) | 11 (0.50 s) | 11 (0.50 s) |

The halo barely changes the beam's TTK: a T4 arc of 100 costs it **two pulses** (19 x 3.2 = 60.8 each). Against a
bare frame it is the slowest primary.

### Balance maths against the other guns
Aimed torso TTK at 15 m (and 60 m where it matters). Pellets: every pellet hits.

| gun | bare | T1 | T2 | T3 | T4 |
|---|---|---|---|---|---|
| AR-7 Mako | **0.20** | 0.30 | 0.30 | 0.40 | 0.40 |
| HX-9 Hornet | **0.20** | **0.27** | **0.27** | **0.33** | 0.40 |
| DM-4 Heron | **0.20** | 0.40 | 0.40 | 0.60 | 0.60 |
| FP-57 Wren | 0.53 | 0.67 | 0.80 | 0.93 | 0.93 |
| HC-50 Mastiff | 0.40 | 0.40 | 0.80 | 0.80 | 0.80 |
| VK-50 Warden | one shot | one shot | 1.25 | 1.25 | 1.25 |
| BK-12 Bison (15 m) | 1.20 | 1.20 | 1.20 | 2.40 | 2.40 |
| **WR-8 Walrus** (15 m) | one shot | one shot | one shot | 1.60 | 1.60 |
| **LF-3 Lanternfish** | 0.30 | 0.35 | 0.35 | 0.35 | **0.35** |
| at 60 m: Mako | 0.20 | 0.30 | 0.40 | 0.40 | 0.50 |
| at 60 m: **Lanternfish** | 0.30 | 0.35 | 0.40 | 0.40 | **0.40** |

Why the beam cannot be both "weak against bare" and "dominant against shields" by much: the biggest halo arc (100)
is smaller than the torso's HP (120). So even a gun that deletes shields instantly still has to chew through 120 HP,
and if it is weak against flesh it cannot be much faster overall. The design therefore goes for **flat** instead:

- **Against T3/T4 it is the best primary**: 0.35 s against the Mako's 0.40 s up close. At 60 m it ties the Mako into
  T3 (0.40 s each) and beats it into T4 (0.40 s against 0.50 s). It is the only gun whose TTK against T4 is within one pulse of its TTK against T1.
- **Against bare frames it is the worst primary**: 0.30 s against 0.20 s for the Mako, Hornet and Heron, and no head
  bonus (a Mako headshot does 69; a beam pulse to the head is still 19).
- **Its burst is capped**: 28 pulses per heat bar is 3.5 kills on T4 in theory, but one missed second of tracking
  and the gun locks for 1.6 s.

So it is a pick for teams that expect armour (BR late game, TDM with a big gear budget) and a liability in cheap
loadouts. Its gear-budget cost is the gun's, with no ammo upgrades available.

### Counters
- **Go bare or light.** It needs 7 pulses on a bare torso. Agents with no halo cores out-trade it.
- **Break line of sight.** It needs 0.35 s of steady tracking. Slides, jetpack hops and ziplines make it miss pulses.
  A missed pulse costs time *and* heat.
- **Bait the overheat.** Its HOT glow and the rising buzz are visible and audible to everyone, and the vent hood
  pops open on an overheat (a 1.6 s window).
- **It gives you away.** The beam draws a steady line from the muzzle to the target for everyone (`feel.ron`
  `tracers.beam`), and it has no suppressor.
- **Range and cover.** The 120 m falloff floor is 13 per pulse (11 pulses on bare); calibre `cell` power 2.0 stops in
  thin cover the Mako passes.
- **The Warden still out-ranges it**: one body shot on bare or T1 to 60 m.

## WR-8 Walrus: the heavy pump

### Role
The Bison's big brother: slower, harder-hitting and tighter. The Bison is a doorway gun (lethal to 8 m, two pumps to
15 m). The Walrus is a hallway gun: one pump kills a T2 torso at 15 m, and it kills **through a full T4 torso
point blank**. The trade is a 1.6 s pump, five shells, and a slow, heavy body.

### Numbers (`weapons.ron` `wr8_walrus`)

| stat | Walrus | Bison | why |
|---|---|---|---|
| pellets | 7 x 32 (224) | 8 x 25 (200) | fewer, heavier pellets |
| cone | 1.6 deg | 2.6 deg | a tight pattern that still hits at 15-20 m |
| falloff per pellet | 32 to 12 m, 22 at 18 m, 13 at 26 m, 8 at 35 m (min 8) | 25 to 8 m, 14 at 13 m, 8 at 18 m, 5 at 26 m | about 1.5x the Bison's reach |
| pump | 1.6 s per shot (37.5 RPM), pump worked 0.4 s after the shot | 1.2 s, worked at 0.3 s | slower; a miss is costly |
| tube | `walrus_tube_5` 5 shells (default); `walrus_tube_7` 7 (ADS x1.05, move x0.98) | 6 / 8 | fewer shells |
| shell reload | gate opens 0.4 s, then 0.55 s per shell; FIRE stops it | 0.35 s + 0.45 s | slower to feed |
| handling | equip 0.85 s, ADS 0.2 s, move x0.96 | equip 0.7 s, ADS 0.16 s, move x0.98 | heavy |
| kick | 6.0 deg up, 0.5 right, 75 % back in 0.6 s | 4.5 deg, 0.4 right, back in 0.45 s | it hits the shoulder |
| head | x1.25 per pellet | x1.25 | as the Bison |
| penetration | calibre `12g magnum`, power 4.5 | 12g | passes thin cover like the Mako |
| ammo | shotgun class: Standard, AP, and the slugs | same | shared shells; the slugs hit harder from its tube (Slug I 128 one-shots a bare torso to 30 m) |
| attachments | red dot, holo, rail grips T1-T3, laser, flashlight, tube stocks T1-T3, chokes tight/wide | | the shotgun family |

### TTK per halo tier (torso, every pellet hits)

| range | per shot | bare | T1 | T2 | T3 | T4 |
|---|---|---|---|---|---|---|
| 0-12 m | 224 | one shot | one shot | one shot | one shot | **one shot** |
| 15 m | 189 | one shot | one shot | one shot | 1.60 s | 1.60 s |
| 18 m | 154 | 1.60 s | 1.60 s | 1.60 s | 1.60 s | 1.60 s |
| 30 m | 75 | 1.60 s | 3.20 s | 3.20 s | 3.20 s | 3.20 s |

Against the Bison: the Bison kills a T3 torso point blank (200 = 80 + 120) and needs a second pump against T4. The
Walrus kills T4 point blank, is one shot to a T2 at 15 m where the Bison needs two pumps, and stays a two-pump kill on
bare out to 30 m. In return it pumps 0.4 s slower, holds one fewer shell, aims and moves slower, and its tight cone
punishes a miss that the Bison's wide cone would have forgiven.

### Counters
- **Distance.** Past 20 m it is a 1.6 s two-pump gun. Any automatic wins.
- **Make it miss.** A 1.6 s pump after a miss is long enough for the Mako to kill a T4 target four times over.
- **Count its shells.** Five shells and a slow feed: a Walrus that just fought three people is loading.
- **Side angles.** A tight cone needs a centred aim; strafing at close range spoils it more than it spoils the
  Bison.

## Loot and the loadout
- **Loadout and range**: both guns are not hidden, so they show in the loadout armory (PRIMARY and PRIMARY 2) and at
  the range.
- **Loot boxes** (`loot_boxes.ron`, box odds unchanged, only the pools):
  - weapons: the Walrus in Rare (weight 2), the Lanternfish in Epic (weight 2);
  - ammo: energy Standard cells in Uncommon (weight 2, 30-60);
  - magazines: walrus_tube_5 Uncommon, walrus_tube_7 and lantern_cell_std Rare, lantern_cell_hc Epic.
- **Storage loot** (`loot.ron`): the Walrus in `storage_weapons` at L3; the Lanternfish, energy cells and the HC cell
  in `storage_locked` at L4.
- **BR inventory** (`inventory.ron`): Lanternfish 5x2, Walrus 4x2; cells stack to 180.

## What the code does
- `vetf_sim::data`: `WeaponClass::Energy`, `HeatSpec`, `WeaponSpec::heat`, `AmmoTypeSpec::except` and `loads()`.
- `vetf_sim::weapon`: the heat in `WeaponState` (`heat`, `vent`), `HeatLevel`, and the `overheated`, `vented` and
  `vent_blocked` events.
- `ShotSignature::beam` (a gun with heat): the client draws each pulse as a beam (`render::tracer_fx`, `feel.ron`
  `tracers.beam`), with no bullet hole and no smoke. Where it lands, the impact system throws EMP-like blue-white
  sparks (`impacts.rs` `Debris::zap`, `impacts.ron` `debris.beam`), on walls and on bodies.
- `weapon_models.ron`: the Walrus works like the Bison (pump, bolt, loading gate). The Lanternfish's vent hood opens
  while it vents (`MoveWhen::Vent`), and its coil and lens glow with its `HeatLevel` (`heat_glow`). Its cell's 8
  charge segments show the mag check's estimate, like a magazine window.
- HUD: HOT, then OVERHEATED / VENTING with the vent's time on the bar (a time, not a count).
- Sounds: the Lanternfish's pulse, tail, overheat and vent placeholders are made by `game/tools/make_new_gun_sounds.py`
  until MiniMax H3 versions replace them. The Walrus uses the Bison's recordings played lower, plus its pump and
  shell sounds.

## Open items
- Inventory icons for both guns and their parts (`item_visuals.ron` `pending`), and a proper energy-cell ammo box
  model (it borrows the pistol ammo box).
- H3 sounds for the beam.
- Bots do not pick the new guns yet.
- Poses are the Bison's and the Heron's: tune them in game.
