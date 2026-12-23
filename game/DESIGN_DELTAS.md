# Design deltas: where the game deliberately differs from `design/`

`design/systems/data/*.json` is the source of truth for gameplay numbers, and
`crates/vetf_sim/tests/design_sync.rs` fails when `game/assets/data/*.ron` drifts from it. The user has since given
direction that changes some of those numbers and systems. Cloud sessions cannot edit `design/` (it belongs to the
local session), so each change is listed here and skipped by the sync test (`superseded()` in `design_sync.rs`).
Once the design docs and JSON are updated, delete the entry here and in `superseded()`.

## 1. Shields are a buffer; pen is a shield-damage multiplier (ammo = class × type × tier)
- **Design:** a flat `shield_pierce` fraction per weapon bled through the shield to HP (Mako 0.0, Warden 0.3).
- **Now (user direction):**
  - **The shield is a buffer.** While a halo arc holds, it takes the whole bullet, and zone HP takes nothing.
    The bullet that breaks the arc carries its leftover on to HP.
  - **`pen` multiplies shield damage, per halo tier.** pen 2 means the shield takes twice the bullet's damage;
    below 1 means that tier resists the round. Leftover is converted back as `(shield damage − absorbed) / pen`.
- **Ammo** is a **type and a tier** (e.g. AP II) in `assets/data/ammo.ron`, picked **per magazine** (see 5).
  Nothing to sort per round.
  - **Weapon class** sets the baseline pen per halo tier. SMG Standard only slightly beats T1 and nothing above.
  - **Type and tier** scale pen, damage, flesh damage and limb spill:
    - Standard.
    - **AP I-III:** arcs take x1.2 / x1.5 / x1.8 and the round hits 2 / 4 / 6 % harder (kept under the Mako's
      3-shot bare torso).
    - **RIP I-III:** SMG only. Arcs take only 35 %, flesh takes +10 / 15 / 20 %, and a broken limb passes more
      on to the torso (legs 0.84 / 0.95 / 1.0). Spray bare legs, never shields.
    - **Slug I-II:** shotgun only; one heavy projectile (x1.8 / x2.1 damage), shields resist it (x0.8).
    - **Shrapnel:** NPC-only, for bots and bosses later. Low damage, low pen, a seeded chance to slip past
      the shield, and fragments that bleed until treated, after which a 0.1 HP/s trickle per stack stays
      until respawn.
  - **Points:** in team deathmatch and free-for-all, AP and RIP are paid for with loadout points (section 13):
    the ammo type's `gear_cost` (AP and RIP I / II / III: 1 / 2 / 4) is paid **once**, next to the armor tier
    and the magazine type, against a total of 8. T4 armor never carries a tier III round. In the extraction
    mode, AP will be expensive or craftable instead.
- **Mako:** Standard has pen 1.0 everywhere, so it still matches the design's numbers exactly (tested against the
  design's Python model).
- **Warden:** loses the 30% bleed-through. Its pen is a flat 1.0: 160 damage already breaks any arc up to 160 in
  one shot, so every design kill breakpoint holds (a torso hit at 30 m on a Volt Line still leaves 60 HP).
  With AP it one-shots light halos (AP II a T2 Mender torso, AP III a T3 one); the gear budget is the brake.
- **SK-9 Skink (new SMG, no design entry yet):** 1200 rpm (900 aimed), 24 damage to 10 m falling to 13 at 30 m,
  40-round magazine, recoil = the Mako's pattern x0.6. It beats the Mako up close against most halos and loses
  clearly past 15 m. The design sync test skips weapons the design does not have.
  - Pinned by `crates/vetf_sim/tests/balance.rs`: RIP leg spraying beats any SMG round to the torso on
    bare-legged Medium / Heavy halos, a T2 leg arc blunts it, Standard and AP stay torso-first.
  - Needs a model with optic and side-rail sockets (art, local session).
- **Pending:** the shotgun's pellets and the light / heavy assault guns.

## 2. Armor tier per halo section
- **Design:** one halo has one tier, a list of covered zones and one shared shield pool.
- **Now:** `assets/data/armor.ron`. Every arc has its own tier and its own shield pool, so a torso arc can break
  while the head or leg arc holds.
  - **Arc capacity** = core capacity for that tier × `zone_capacity_share` (head 0.6, torso 1.0, arms 0.6, legs 0.6).
  - **Weight class** comes from the sum of the arc tiers. With uniform tiers this equals the design's
    tier × zones, so the design presets keep their weight class, cells, move and energy numbers (still tested).
  - **Loadout caps** (`loadout_tier_caps`) keep leg arcs at T2 or below. Higher leg protection is meant to be rare
    loot, so spraying legs stays a real option.
- **Balance note:** with the design's spill factors (legs ×0.85, 70% spill to torso), spraying the legs of a T4-torso
  target takes about as many rifle shots as going through the torso (10 vs 8). The global spill stays as
  designed (user direction); only RIP rounds in the SMG raise it, which makes leg spraying the faster answer to
  bare-legged Medium / Heavy halos (section 1).
- **Visual impact (art):** each halo arc should show its own tier colour, not one colour for the whole ring.
  `art/HALO_SHIELD_SPEC.md` needs an update by the local session.

## 3. Aiming: slower fire, lighter recoil, accurate first shot
- `ads_rpm_mult` (Mako 0.85): automatic fire is slower while aimed (720 → 600 RPM at the 60 Hz tick).
- Mako `recoil.ads_mult` is 0.7 (design: 0.85).
- `ads_first_shot` (Mako on, Warden off): an aimed first shot ignores the airborne penalty, and on the ground it
  ignores movement up to 35% of jog speed. A shot counts as "first" when the recoil pattern has reset.

## 4. Learnable recoil when still, bloom when moving
- The per-shot bloom values are the design's, but bloom now scales with movement: 0 below the movement threshold,
  full at full speed or in the air. Standing still, the only things moving your aim are the fixed recoil pattern
  and the small base spread. **Superseded by section 12:** standing still there is no base spread either.

## 5. Ordered magazines, each with its own ammo
- **Design:** one magazine type per loadout, and the HUD shows spare magazines in the pouch.
- **Since 2026-10-08** this is the gun range's: in team deathmatch and free-for-all everyone carries six
  magazines of one picked type, all with one ammo type (see 12).
- **Now (user direction):**
  - A loadout carries **up to six magazines in slot order**, each loaded with its own ammo (`mags` in
    `rules.ron`'s default loadout, `LoadoutChoice.mags` on the wire). Slot 1 starts in the gun.
  - A magazine always goes back to **its own slot**, so players learn where their good rounds sit.
  - **Tap R:** the next slot in order (wrapping) that still holds rounds. A full magazine ignores a tap.
  - **Hold R:** the magazine radial opens. Release over a slot (or press 1-6) to load it, even from a full
    magazine. Spent magazines are dimmed; nothing shows how many rounds the others hold.
  - The mag check card names the magazine in the gun and its ammo next to the estimate.
  - The HUD no longer shows a spare-magazine count.
  - Each shot remembers its magazine slot, so damage uses that magazine's ammo.

## 6. Rulesets per mode
- **Now (user direction):** `rulesets` in `rules.ron`, replicated in `MatchState.rules`.
  - **Team deathmatch** (gunplay and netcode test bed): per-region shields and health, but **no status
    effects**. There is no bleeding, and a limb at 0 HP carries no broken-limb penalty; it still spills damage
    into the torso. Healing uses only what will be high-end items in the extraction mode: items that heal
    every region or restore every arc at once.
  - **Gun range:** the full extraction rules (bleeding, broken limbs, regional items).
- **Visual impact (UI):** the HUD shows status icons only when the ruleset has them.

## 7. Healing items and the heal ring
- **Design:** no item numbers yet (the HUD mockups show heal states only).
- **Now (user direction):** `assets/data/items.ron`. Every number there is a placeholder.
  - **Whole-body items** treat every region or every arc at once: the trauma kit (HP + bleeding) and the halo
    cell (all arcs). They are high-end in the extraction mode and are **the only items in team deathmatch**.
  - **Region items** treat one region: gauze (bleeding), field dressing (HP + bleeding), arc patch (one arc).
  - **Each mode hands out a kit** (`kits` in `items.ron`). Validation refuses a region item in a mode whose
    rules forbid them.
  - **Heal ring (H):** click an item. A whole-body item is used at once. A region item opens a second ring of
    regions around it (head up, torso right, legs down, arms left); click the region. Right click steps
    back. Options that would do nothing are dimmed.
  - **Using an item:**
    - It lowers the gun for `use_s` and slows you (`use_move_mult`).
    - Firing, aiming, reloading or sprinting cancels it and keeps the item.
    - The gun then takes as long to come up as after a sprint.
    - The use is predicted like the weapon; the host applies the effect when it finishes.

## 8. Small things that are not changes, but worth knowing
- **Port:** the host-game mockup (`design/ui/mockups/png/04b_main_menu_host.png`) shows UDP port 7777, while the
  network diagram uses 47820. The game uses **47820** (`assets/data/net.ron`). The mockup should be updated.
- **Placeholders:** the TDM time limit and spawn protection length have no design value yet. Both are marked as
  placeholders in `assets/data/rules.ron`.

## 9. Gun tuning after playtest round 1 (recoil, time to kill, ADS speed, SMG range)
User direction (2026-10-08): recoil is much stronger, the AR's most of all, and recoil control is the skill check;
the AR kills faster; the SMG is weak at range; aiming down sights is much faster. Skipped in the sync test by
`gun_tuning_round_1()` in `design_sync.rs`; pinned in `tests/balance.rs`, `recoil.rs` and `weapon.rs`.

- **Mako damage** 37 → **46** (falloff kept in shape: 46 to 25 m, 38.5 at 50 m, 33.5 from 80 m), **head x1.3 → x1.5**.
  - Lever: the base damage. Death is per zone (head or torso at 0), and limb hits only reach the torso once the
    limb breaks (spill stays as designed), so a body spray kills when enough torso hits land. Through the default
    halo (Mender Scout, 60 shield + 120 HP) that is 5 hits at 37 and 4 from 45 up. Nothing below 45 changes a
    body spray, and the zone, spill and halo rules stay untouched.
  - Bare torso: 4 → 3 hits (AP still never makes it 2; the AP note in section 1 now reads "3-shot").
  - Head x1.5: two head hits through any loadout head arc up to T3 Bulwark within 25 m (was 3), one on a bare
    head at any range (was not past 70 m).
- **Mako time to kill, through the default halo** (10 m, the same out to 25 m; aimed fire is 600 rpm, hip 720):

  | Hit mix | Before: hits, hip / aimed s | After: hits, hip / aimed s | Faster |
  | --- | --- | --- | --- |
  | All torso | 5, 0.33 / 0.40 | 4, 0.25 / 0.30 | 25 % |
  | Body spray (60 % torso, 20 % arms, 20 % legs) | 8, 0.58 / 0.70 | 6, 0.42 / 0.50 | 29 % |
  | Head and torso (every third hit on the head) | 6, 0.42 / 0.50 | 5, 0.33 / 0.40 | 20 % |
  | All head | 2, 0.08 / 0.10 | 2, 0.08 / 0.10 | – |
  | All torso, no halo | 4, 0.25 / 0.30 | 3, 0.17 / 0.20 | 33 % |
  | All torso / body spray at 40 m | 6 / 10 hits | 5 / 8 hits | 20-22 % |

- **Skink (SMG)**: close damage 24 → **36** to 10 m, then a steep drop to **16 at 25 m** and **10 from 40 m** (was
  24 → 13 from 30 m), **head x1.3 → x1.0**.
  - Why the close buff: the harder Mako would otherwise out-kill it up close (it already tied it before). It now
    kills a Scout's torso in 5 hits (0.20 s hip, 0.27 s aimed against the Mako's 0.25 / 0.30) and a body spray in
    8 (0.35 / 0.47 against 0.42 / 0.50) out to 10 m; the Mako wins from 15 m (Skink 0.30 / 0.40 s torso), and from
    25 m the Skink takes at least 1.5x as long, about twice as long through a halo (Scout torso at 25 m: 12 hits,
    0.55 s).
  - Head x1.0 keeps the balance-pass rule that no Skink round one-taps a bare head (RIP III: 36 x 1.2 = 43.2 < 45).
    The SMG sprays bodies; the AR rewards heads.
  - RIP leg-spraying keeps its shape (only RIP is leg-first on bare-legged Medium / Heavy halos, a T2 leg arc still
    blunts it); every count in those pins dropped.
  - Aimed fire stays at 900 rpm.
- **Damage per second by range** (hip fire rate; before → after):

  | Range | Mako | Skink | Warden | Skink / Mako |
  | --- | --- | --- | --- | --- |
  | 5 m | 444 → 552 | 480 → 720 | 128 | 108 % → 130 % |
  | 15 m | 444 → 552 | 425 → 587 | 128 | 96 % → 106 % |
  | 25 m | 444 → 552 | 315 → 320 | 128 | 71 % → 58 % |
  | 40 m | 401 → 498 | 260 → 200 | 128 | 65 % → 40 % |
  | 60 m | 356 → 442 | 260 → 200 | 128 | 73 % → 45 % |

  The Warden is unchanged and stays the long-range pick: two torso hits or one head hit kill through anything up
  to T3, at any range.
- **Recoil** (`recoil_patterns.ron`; the Skink's stays the Mako's x0.6):
  - Mako climb after 10 rounds 4.37 → **8.87°**, after 20 rounds 4.89 → **12.64°** (aimed x0.7: 6.21° / 8.85°). The
    design's pattern went flat after round 10; the new one keeps climbing 0.35° a round, drifts right over the
    first 10, swings left over the next 10, and its loop sways with zero net yaw.
  - Still controllable: pulling down hard to round 8 and gently to round 15, with no sideways correction, keeps
    a 15-round aimed spray on a torso at 15 m (tested with the real hitboxes). Without pulling down the spray
    leaves the torso by round 3.
  - **No recovery mid-spray**: `recover_delay_s` 0.1 → 0.15 (longer than aimed 600 rpm's 0.1 s plus frame
    jitter, so the pattern is the same every time), `recover_frac` 0.6 → 0.5, `recover_deg_per_s` 15 → 20.
  - **Visible view punch**: `view_punch_visual_deg` 0.15 → 0.5 (Skink 0.12 → 0.3), settling over the new
    `view_punch_return_s` (0.07 s; Skink 0.045 s) instead of a hard-coded 2°/s, so every shot reads as its own kick
    and the screen centre is back on the aim before the next shot. Still scaled by the screen-shake setting.
  - The Warden's kick is unchanged (3.5° up, 70 % back in 0.35 s): about a quarter of the 6x scope picture.
- **ADS time** (`ads_s`): Mako 0.22 → **0.13**, Skink 0.18 → **0.11**, Warden 0.38 → **0.22** (8 / 7 / 14 ticks with
  the default optics). Everything on screen follows the sim's ADS blend: camera zoom, viewmodel pose, scope picture,
  crosshair. The projector sight had its own clock: flaps 0.12 → 0.08 s, hologram fade 0.08 → 0.03 s
  (`weapon_models.ron`; it still shows from 80 % ADS), tested to keep up with the fastest build of each gun.

## 10. Aim on the move: auto-sprint, aiming never slows you, slides from a run
- **Design:** aiming slows you (`move_mult_ads`: Mako 0.6, Warden 0.45) and ends a sprint; aimed spread still grows
  with movement (`spread_deg.move_full_ads`), the Warden's scope is unsettled while moving (`ads_unsettled` 3.0), the
  jetpack forbids aiming (`jetpack.ads_allowed` false), and a slide needs 5.5 m/s (`slide.min_entry_speed`, a full
  sprint).
- **Now (user direction 2026-10-08):**
  - **Auto-sprint is the default:** moving forward sprints, Shift held walks (Sprint moved to Alt, for players who
    turn auto-sprint off). Walk and Hold breath share Shift.
  - **Aiming and firing never slow you or end a sprint.** `move_mult_ads` is gone (attachments' `ads_move` no longer
    applies either). A sprinting player can fire, aim and mag-check: the gun comes up from the sprint pose in the
    gun's `sprint_to_fire_s` and the player keeps their speed. A trigger pull while it comes up fires once it is
    up, and after a shot the gun stays up `speed.sprint_gun_hold_s` (0.6 s) before a sprint lowers it again.
  - **Aimed shots are accurate in every movement state:** fully aimed (from 90 % ADS progress), every gun has its
    `ads_still` spread running, sprinting, sliding, in the air, on a zipline or a jetpack. `move_full_ads` and
    `ads_unsettled` are gone; the movement, air, slide, zipline and jetpack spreads are hip-fire penalties only.
    This replaces the `ads_first_shot` rule of section 3. ADS bloom while moving stays. **Section 12** refines
    this: aimed and standing still there is no spread at all, and on the move a small aimed bloom (at most 0.2° on
    the Mako and Skink, 0.1° on the Warden) keeps every aimed shot on a head at 25 m (Warden: 50 m).
  - **ADS works in every movement state** but a mantle (the hands are on the ledge): `jetpack.ads_allowed` is true.
  - **Slides start from a normal run:** `slide.min_entry_speed` 4.0 (jog 4.8, walk 2.6), moving within
    `slide.entry_max_angle_deg` (60°) of the facing, so a crouch while strafing or backpedalling only crouches.
    Section 12 scales the 4.0 with the halo weight and the gear, so every loadout slides from its own run.
  - **Keys:** Heal is B and Fire mode H (section 7's "Heal ring (H)" is now B). The default crosshair is a small plus
    (2 × 4 px arms, 2 px gap). Saved settings files move to the new defaults once, where they still hold the old
    ones (`settings.ron` version 1).
- **Design follow-up (local session):** `weapons.slice.json` (drop `move_mult_ads`, `move_full_ads`,
  `ads_unsettled`) and `movement.slice.json` (`min_entry_speed` 4.0, `ads_allowed` true), then delete the
  matching lines in `superseded()`.

## 11. Free-for-all deathmatch (2026-10-08)
- **Design:** the slice has team deathmatch only.
- **Now (user direction: "i want a free for all deathmatch"):** a second match mode on Showhome, through the same
  host / lobby flow (HOST GAME's MODE, the lobby's match settings, `--mode ffa`).
  - Everyone against everyone: no teams, damage between all players, every other player drawn as an enemy.
  - `ffa` in `rules.ron`: first to **25 kills**, 10 min, **3 s respawn**, 1.5 s spawn protection, **8 players**,
    one magazine refilled per kill, the TDM gear budget. All placeholders, like the TDM ones. Its ruleset has the
    same switches as team deathmatch (no bleeding, no broken limbs, whole-body items only), and it hands out the
    deathmatch healing kit.
  - Spawns (Harbour Yard playtest: "different spawns and check for line of site before spawning"): free-for-all has
    its own points spread over the whole map (Harbour Yard's own 24; any other map: its spawns plus points found on
    its walkable ground). Never a point a living enemy sees (eye to head and chest) or within 12 m of one while
    another exists; of the rest, far from enemies and from where you died, one of the best four at random; if every
    point is seen, the least-seen, farthest one. Team deathmatch keeps the team's farthest spawn but skips the ones
    enemies see. All numbers: `rules.ron` `spawn_pick` (`vetf_sim::spawn_pick`).
  - The winner has the most kills; a tie goes to fewer deaths, then to whoever reached that score first.
- No design JSON covers match rules, so the sync test has nothing to skip.

## 12. Recoil and bloom after playtest round 2 (2026-10-08)
User direction (DIRECTION_LOG 17, with 16's "aimed shots are accurate in every state"): a fixed pattern with no
randomness standing still, Apex-style random bloom on the move, and moving never better than standing still.
Skipped in the sync test by `recoil_and_bloom_round_2()`; pinned by the tests in `weapon.rs` and `tests/balance.rs`.

- **Standing still** (on the ground under `spread_deg.move_threshold_frac` 0.1 of jog speed = 0.48 m/s, any stance):
  **no random spread, hip or aimed.** Every shot goes where the view points, and only the gun's fixed recoil moves
  the aim, so two sprays are identical for every player, seed and time. The first aimed shot is exact.
  - Gone: `hip_still` (Mako 0.7°, Warden 6°), `ads_still` (0.08°, 0°), `bloom_per_shot_ads`, the design's 0.3 / 0.2
    threshold. The Warden's kick is fixed: `kick_yaw_rand_deg` 0.4 (random) → `kick_yaw_deg` 0.2 (always right).
  - The Mako and Skink patterns are unchanged (section 9). A crouch lightens the pattern (x0.9) only standing still.
- **Moving** adds a random cone on top of the same pattern, seeded by player and shot number (client and host agree).

  | Hip cone (°) | walk | jog | sprint | slide | zipline | jetpack | air | sustained fire |
  | --- | --- | --- | --- | --- | --- | --- | --- | --- |
  | Mako | 1.2 | 2.6 | 3.0 | 3.0 | 3.0 | 3.0 | 4.0 | +0.12 a shot, up to +1.6 |
  | Skink | 1.0 | 2.6 | 3.0 | 3.0 | 3.0 | 3.0 | 4.0 | +0.072 a shot, up to +1.6 |
  | Warden | 4.0 | 8.0 | 9.0 | 9.0 | 9.0 | 10.0 | 9.0 | – |

  - Linear in speed between `walk_hip` (new), `move_full_hip` and `sprint_hip` (new); the slide, air, zipline and
    jetpack values are floors, at least a sprint's (design: Mako slide 1.8, zipline 2.0; Warden air 8, slide 6,
    zipline 6). Crouched x0.85. Sustained fire adds `bloom_per_shot_hip` x how much you move; it settles at 3°/s after
    `bloom_decay_delay_s` 0.15 s (design 0.08, shorter than the Mako's fire interval, so it barely built).
  - Aimed: the cone x `ads_move_mult` (new: 0.04, Warden 0.01) plus the bloom x `bloom_max_ads / bloom_max_hip`
    (`bloom_max_ads` 0.8 → 0.04). At most 0.2° (8.7 cm at 25 m) on the Mako and Skink, 0.1° (8.7 cm at 50 m) on the
    Warden: aimed shots on the move stay on a head.
  - The data check rejects any tuning where moving could beat standing still or a faster state is tighter: hip cones
    0 < walk ≤ jog ≤ sprint ≤ every floor, `ads_move_mult` in [0, 1], `bloom_max_ads` ≤ `bloom_max_hip`.
- **Crosshair:** opens by the live random cone: the plain cross for every gun standing still (they are exact there),
  the real cone on the move (the Warden's hip cone widest). This replaces "over the resting hip spread".
- **Raise from a sprint:** with aim held the raise takes no longer than the ADS, so an aimed shot never waits once
  aimed. `sprint_to_fire_s` Mako 0.2 → 0.12, Skink 0.15 → 0.10, Warden 0.32 → 0.20. A raise shortened by aim stays
  short if aim is let go (at most 1-2 ticks sooner for a hip shot with the fastest-aiming parts; accepted).
- **Trigger on the run:** an empty gun clicks on the pull itself; a pull during a bolt cycle is dropped, as standing
  still. **Slides:** `slide.min_entry_speed` 4.0 scales with the halo weight and the gear (not items or wounds), so
  every loadout slides from its own jog. **ADS MOVE** (`ads_move`) is gone from attachments and the loadout;
  protocol 7, together with section 13's agent.
- **Balance tests:** the aimed Mako spray at 15 m used the 0.08° `ads_still` cone; it is now exact standing still.
  New: `aimed_shots_on_the_move_hit_a_head` (real hitboxes, 512 seeds, every moving state, full bloom).
- **Design follow-up (local session):** in `weapons.slice.json` drop `hip_still`, `ads_still`, `bloom_per_shot_ads`,
  `kick_yaw_rand_deg`; add `walk_hip`, `sprint_hip`, `ads_move_mult`, `kick_yaw_deg`; take the new threshold, floors,
  bloom and `sprint_to_fire_s` values. In `attachments_stats.slice.json` drop `ads_move`. Then delete
  `recoil_and_bloom_round_2()` and the `ads_move` line in `superseded()`.

## 13. Deathmatch loadout: picks and points, a random agent (2026-10-08)
- **Design:** the Loadout screen (mockups 05 / 05b) picks an agent, a halo core and a tier per arc, and ammo per
  magazine for up to six magazines, priced magazine by magazine against the budget.
- **Now (user direction, DIRECTION_LOG 17):** team deathmatch and free-for-all share one loadout rule,
  `deathmatch_loadout` in `rules.ron`. A player picks the gun, its attachments and its **magazine type**, then
  **one armor tier** and **one ammo type**, and pays points for the three against the mode's `gear_budget`.
  - **One armor tier (T1-T4)** for the whole halo. A tier is a fixed combination of the existing arc tiers (no
    new armor, no new art; the halo shows the arcs as before):

    | Tier | Head / torso / arms / legs | Tier points | Weight class | Points |
    |------|----------------------------|-------------|--------------|--------|
    | T1   | 1 / 1 / 1 / 1              | 4           | Light        | 1      |
    | T2   | 2 / 2 / 2 / 2              | 8           | Medium       | 2      |
    | T3   | 3 / 3 / 1 / 1              | 8           | Medium       | 3      |
    | T4   | 4 / 4 / 3 / 2              | 13          | Heavy        | 5      |

    T4 is every arc at its `loadout_tier_caps`, the best combination a loadout allows. Validation keeps every
    tier within the caps, a new combination, and no cheaper than the tier below.
  - **One halo for everyone:** `halo_core: Mender`, no core pick. Of the four cores its special is only numbers (its
    regen table); Volt's break pulse slows, Phase is immune to slows and Bulwark cuts flinch, ability-like effects
    these modes leave out. It is also the default loadout's core, so time-to-kill stays where playtest round 1
    tuned it.
  - **Six magazines of the picked type** (`mags: 6`), all loaded with the **one ammo type**. The magazine type is
    the gun's `mag` attachment: Mako `mag_30` / `mag_45` / `mag_drum60`, Warden `mag_5` / `mag_8`, Skink
    `skink_mag_40` / `skink_mag_60`.
  - **No agent pick:** these modes have no abilities (everyone keeps the jetpack). The host deals every player a
    random agent from `agents.ron` when the match goes live: one roll per player from the match's seed (the tick
    it went live) and the player id, kept for the whole match, dealt to late joiners on arrival, dealt again on
    RESTART MATCH and taken back in the lobby. `PlayerAgent` is replicated (`PROTOCOL_VERSION` 7, together with
    section 12's ADS MOVE removal). The agent is cosmetic today: it shows on the scoreboard's and the lobby's badge
    (`?` until dealt) and on the ESC card (`Random agent` before the start). The gun range keeps the agent pick.
- **The point table** (all in data: armor in `deathmatch_loadout.armor`, magazines in `mag_points`, ammo is
  `gear_cost` in `ammo.ron`, the total is `gear_budget`):
  - Total **8** in both modes.
  - Armor T1 / T2 / T3 / T4: **1 / 2 / 3 / 5**.
  - Ammo, paid **once** for all six magazines: Standard **0**, AP I / II / III **1 / 2 / 4**, RIP I / II / III
    **1 / 2 / 4** (Skink only).
  - Magazine: each gun's standard magazine **0**, extended (`mag_45`, `mag_8`, `skink_mag_60`) **1**, drum
    (`mag_drum60`) **2**.
  - What it buys: T1 and T2 fit any ammo with any magazine (T2 + AP III + drum is exactly 8). T3 fits any ammo
    with a standard or extended magazine, and the drum up to a tier II round. T4 never fits a tier III round
    (5 + 4 = 9); it fits a tier II round with a standard or extended magazine, and the drum with Standard or a
    tier I round. Every gun fits every tier with Standard ammo and any magazine. The best gun does not change
    this: guns cost nothing, so no gun, T4 and the best ammo fit together.
  - Why these numbers: the notes started from a total of 9 with armor 1 / 2 / 4 / 6. T3 is 3 / 3 / 1 / 1, the
    same tier points and weight class as T2, so its price sits one point above T2 rather than two. Taking one
    point off T3, T4 and the total keeps exactly the same set of loadouts that fit, with smaller numbers.
  - Pinned by tests: `vetf_sim::gear` (every gun, magazine and round), `tests/balance.rs` (`deathmatch_points`)
    and the host's checks in `server.rs`.
- **The host** shapes every loadout it receives (`LoadoutChoice::shaped`): its halo becomes an armor tier on the
  one core (its own tier, else the highest tier whose torso is no higher than its best head or torso arc), and
  it gets six magazines of slot 1's ammo. It refuses an unknown gun, no magazine or more than six, a halo arc
  above its cap, ammo the gun cannot load, misfit or doubled attachments, and anything over the points. The
  `LoadoutChoice` message keeps its fields.
- **The screen:** the gun and its attachments, where the MAG card is the magazine pick (it reads `MAG ×6`; its
  popover says "YOU CARRY 6 · ALL WITH YOUR AMMO"; no separate MAGAZINE row, user: "the one you select is just
  what you get"); then ONE ARMOR row (NO HALO, T1-T4 with weight class, arcs and points), ONE AMMO row, and the
  points used / total split into armor, ammo and magazine. Every pick shows its points all the time: each
  attachment card shows what it holds (`2 PTS`; a muted `FREE` for anything that costs nothing), every option in
  the popovers, every armor and ammo card; the top bar always shows `POINTS n / 8` (red when over, CONFIRM off).
  A card's points turn red when picking it would push the loadout over the total. Q / E and the arrows walk gun
  -> attachments (MAG among them) -> armor -> ammo -> BACK / CONFIRM. The main menu has no LOADOUT entry for now; the
  lobby's LOADOUT and the ESC menu open the screen. A loadout confirmed in the lobby is worn at once.
- The HUD's vitals header reads `HALO / MEDIUM` (the weight class tells halos apart); the lobby's match settings
  list the mode's loadout rule and that agents are random.
- **The gun range** keeps the full screen (agent, core, a tier per arc, ammo per magazine, no budget).
- Presets saved before (`loadouts.ron`) load unchanged and open in these modes as their nearest picks (an armor
  tier, slot 1's ammo in six magazines, the gun's magazine type); a preset this build cannot read is replaced by
  the built-in one in its letter.

## 14. Low gaps: a slide that stops under one stays low (2026-10-08)

- The design has three stances (stand, crouch, slide) and a slide that ends drops to a crouch. Some gaps are
  lower than a crouch (1.25 m): the jammed garage rollers and the office shutters are 1.1 m. A slide that stopped
  under one put the player in a crouch that did not fit, and the controller pushed them up through the lintel.
- Now every stance change picks the tallest stance, up to the wanted one, that fits: stand, then crouch, then
  the slide's low stance (1.0 m). A slide that stops under a low gap leaves the player low on the floor there,
  moving at crouch speed, until there is room to crouch or stand. No new numbers.
- The step-up for small ledges tries its full `step_height` first, then halves of it. Under the roller's lintel
  the full lift ran the head into the lintel and stopped the slide dead on the 2.8 cm doorway threshold; a
  smaller lift clears the threshold and the slide carries on.
- Pinned by `vetf_sim::movement` tests (a lintel, crouch released or held, a slide off a ledge under a low
  ceiling) and `maps::showhome` (`slide_stopped_under_the_garage_roller_stays_low`: slides into both rollers that
  stop at every point along the way).

## 15. The AR's recoil is a T; stocks take the climb, grips the sweep (2026-10-08)
User direction (DIRECTION_LOG 18): "recoil of ar should be more like a T with no special stocks", and "stocks and
front grips will then each lower the vertical or horizontal recoil". Skipped in the sync test by
`recoil_roles_round_3()`; pinned by `recoil.rs` (`the_mako_pattern_is_a_t`), `weapon.rs`
(`mako_attachments_scale_the_t_per_axis`, `the_mako_climb_is_pinned`) and `data.rs`
(`stocks_lower_the_climb_and_grips_the_sweep`).

- **The user's tune after testing it (2026-10-09, standard stock, no grip):**
  - a 15-round stem: kicks 1-14 go straight up, 15.65° in all;
  - about 70 % more total climb: 17.6° over a 30-round mag, against 10.3° before;
  - a 60 % wider bar: right +4.16° over kicks 15-20, then sweeps of ±8.32° looping from kick 21.

  The first version below is kept for the record.
- **Tapping: the pattern rewinds gradually (item 9c, 2026-10-09).** It used to jump back to the first bullet after
  0.3 s without a shot, all or nothing. The user asked for a shorter reset that does not make macro tapping a laser,
  and chose a gradual one. Now, after a shot:
  - within the gun's aimed fire interval (Mako 0.1 s, Skink 0.067 s) nothing rewinds, so a held spray, or taps as
    fast as one, follows the pattern exactly;
  - after that the pattern rewinds in proportion to the pause and is back at bullet 1 `reset_after_s` after the
    last shot (weapons.ron: Mako 0.25 s, Skink 0.22 s, was 0.3 s for both). Half the rewind takes the place about
    halfway back, rounded up: a 15-round Mako stem paused 0.15 s continues at bullet 11, 0.2 s at bullet 6;
  - so taps `reset_after_s` or more apart (about 4 a second on the Mako) always fire the first bullet, which is
    exact standing still; faster taps settle near the start (Mako tapped 0.2 s apart: bullet 2, 0.15 s: bullet 3,
    0.12 s: bullet 9) and never get further than a held spray of as many shots;
  - it is counted in whole ticks and integers (`WeaponState::pattern_pos`), so the predicting client and the host
    agree exactly. The Warden has no pattern; its bolt (1.25 s) is slower than any rewind anyway.

  Pinned by `weapon.rs` (`the_pattern_rewinds_by_elapsed_time`, `slow_taps_are_always_bullet_1`,
  `fast_taps_never_get_further_than_a_held_spray`, `a_pause_mid_spray_rewinds_part_of_the_pattern`,
  `the_rewind_is_deterministic`); the data check wants `reset_after_s` longer than the aimed fire interval.
  Skipped in the sync test (`reset_after_s`); design follow-up: port the 0.25 / 0.22 s and the rule.
- **Mako pattern, first version** (`recoil_patterns.ron`, standard stock, no grip; hip degrees, aimed x0.7):
  - The stem: kicks 1-9 go straight up (no yaw), 8.8° in all, so rounds 1-10 stack in one column. After 10 rounds
    the climb is 9.1° (round 2: 8.87° with a small wiggle).
  - The bar: the climb flattens (0.3° a round falling to 0.05°) and the gun sweeps right over rounds 11-16
    (+2.6°), left across over 17-24 (−5.2°), right again over 25-32 (+5.2°). Past kick 31 it loops the two full
    sweeps (`loop_from_index` 20 → 15), so a 45 or the 60 drum keeps sweeping the same ±2.6° bar, centred on the
    stem. The bar rises 1.5° over a 30 and 3° over a drum (round 2 kept climbing 0.35° a round: 15.8° at 30
    rounds, now 10.3°). The total climb is lower; the skill check moves to the sideways control.
  - The Skink keeps the round-2 column x0.6 (the T is the AR's alone), so it is no longer "the Mako's x0.6".
- **Recoil roles** (`attachments.ron`): a stock only sets `recoil_v`, an under-rail part only `recoil_h`; the data
  check rejects anything else. Every stock and grip lowers its axis by its own amount and pays elsewhere:

  | Part | design | now |
  | --- | --- | --- |
  | Mako PRECISION stock | V 0.9, H 0.9 | V 0.6 (ADS x1.1, sway 0.8, move 0.98) |
  | Mako LIGHT stock | V 1.12, H 1.12 | V 0.78 (ADS x0.88, sway 1.15, sprint-to-fire 0.85) |
  | Warden FOLDING stock | V 1.1 | V 0.85 (ADS x0.9, sway 1.25, move 1.03) |
  | VERTICAL GRIP, now **BRACE GRIP** | V 0.88 | H 0.55 (ADS x1.03, new sway 0.95) |
  | ANGLED GRIP | H 0.94 | H 0.7 (ADS x0.92) |
  | STUB GRIP | H 0.95 | H 0.82 (hip spread 0.88, sprint-to-fire 0.9) |

  The "now" column is the 2026-10-10 strength (section 39); round 3 shipped V 0.8 / 0.92 / 0.95 and H 0.78 / 0.88 / 0.94.
  `grip_vertical` keeps its id (its model and saved loadouts); only its name and blurb changed. The front shield
  keeps its H 0.95 (it is not a grip). The Skink has no stocks or grips. The bipod's deployed bonus is unchanged.
- **Balance tests:** the learned-pull test now runs 20 aimed rounds at 15 m and pulls against the sweep too (in
  straight lines between the turning points); pulling down only, the sweep leaves the torso, so the bar needs real
  sideways control. The stat text test reads RECOIL H for the grips and RECOIL V for the stocks.
- **Design follow-up (local session):** port the T pattern and `loop_from_index` 15 into
  `mako_recoil_pattern.json`, the recoil roles into `attachments_stats.slice.json` (and the Skink's note in the
  weapons doc), then delete `recoil_roles_round_3()`.

## 16. A NO HALO armor pick in team deathmatch and free-for-all (2026-10-08)
User direction (DIRECTION_LOG 18): "A NO HALO armor option for 0 points." Section 13's armor pick gains a first
option before T1.
- **Data** (`rules.ron` `deathmatch_loadout.no_halo_points: 0`): NO HALO is armor tier 0. Every arc is 0, so the
  weight class is None and movement uses armor.ron's fastest `weight_effects` row (move 1.0, slide boost 2.0, no
  power drain). The data check rejects a NO HALO that costs more than T1.
- **Host:** a halo with every arc 0 stays NO HALO when it is shaped (`tier_for`). Before this change it became T1.
  A halo with arcs but no head or torso arc still becomes T1. Older saved loadouts that had no halo now open as
  NO HALO.
- **Look:** no arcs are drawn over the head (the gun range's `arm_none` also no longer draws four dark arcs). The
  HUD's shield strip is empty and its header reads NO HALO. The Loadout card reads NO HALO / FREE / NONE / no
  shield. The ESC card and player tag read "No halo".

- **Impacts: no bullet marks on lawns.** Shots into the mown lawn (`M_GND_Grass`, listed in `no_mark` in
  `impacts.ron`) throw their soil debris but leave no mark: the grass hid marks up close and they popped in
  beyond its fade distance. The user: "no bullet marks on lawns is fine".

## 17. Walls while sliding: the eye and a stuck body stay out of them (2026-10-08)

- The eye eased down toward a slide's height (0.85 m) over `eye_height.transition_s`, slower than a slide carries
  the head under a garage roller (1.1 m), so the view (and the shots, which leave from the eye) came from inside
  the lintel for a moment. The eye now stays `eye_height.clearance` (new, 0.08 m) from walls and ceilings: under a
  low gap it is held down to the open space there. Data validation checks every stance's eye sits that far inside
  its box.
- A body that was somehow inside something used to be nudged up 1 cm a tick, which carried a player stuck under a
  lintel up through it. Now it first goes lower (crouch, then the slide's low stance), else it steps out the
  shortest way, rising or dropping at most a `step_height` (out of a floor, never through a lintel or a floor).
- A mantle's move over the ledge starts while the body is still rising; it is now traced, so it no longer cuts
  through the ledge's edge (it catches up as the body rises; the mantle's time and end point are unchanged).
- The camera's render-only offsets (the step ease, bob, landing dip, a shot's push back, between ticks) only move
  the view as far as the eye's clearance box fits. The near plane is 2 cm (was 3 cm), so its corners stay inside
  that box at the widest FOV on a 32:9 screen.
- Pinned by `vetf_sim::movement` tests (slides into a wall head-on, at shallow angles, along it and into a corner;
  the eye under a lintel; a body inside a ceiling), `collision::push_out_*`, and `render` tests (the camera on
  Showhome's garage rollers with exaggerated offsets; the near plane's reach).

## 18. Ziplines end clear of the pylons (2026-10-08)
The user: "you no clip in the pillar of the zip if you don't jump off". Showhome's cable is anchored in the middle
of each pylon mast, and a ride to the end used to stop with the rider hanging inside the mast.
- A ride now ends `capsule.radius + zipline.end_clearance` (new, 0.35 m: 0.67 m in all) short of each anchor. The
  hanging body is also swept along the cable each tick, so a ride ends just short of anything solid on the line
  (a wider pylon, a wall). The rider then hops off as before, onto the pylon's pad on Showhome.
- A grab hangs the rider at the nearest clear point within that span (up to 2 m away). With no clear point, the
  grab fails.
- Pinned by `vetf_sim::movement` tests (a cable between two pylons, a beam across the line, jumping off near the
  end) and map tests that ride Showhome's cable to both pylons and the range's S5 line both ways.

## 19. The sensitivity import box applies when committed (2026-10-08)
The user asked whether the sensitivity setting works. The whole path checks out (cm/360 and DPI to the in-match
look, every frame with no smoothing or frame-time scaling; per-optic ADS multipliers; invert Y; saved to
`settings.ron`; a change from the match's Esc menu applies on resume). One trap: a sensitivity typed into
MOUSE & AIM's "Import from another game" box only took effect after APPLY, and was dropped when the screen closed.
- Enter, or a click away from the box (DONE, BACK, another control), now converts it to cm/360 at once. APPLY
  still works the same.
- Pinned by `settings::controls` test `a_typed_import_sensitivity_sets_the_turn_without_apply`.

## 20. A death screen, and RESPAWN instead of an automatic respawn (2026-10-09)
The user: "a death screen you can see where you get shot from (death cam but dont replay your death) a loadout
button and an respawn button with the timer and it show how much dm you take where and how much dm you gave and
where". After `design/ui/mockups/death.html` (mockup 10), with these differences:
- **Respawn rule:** the host used to respawn a dead player as soon as `respawn_s` ran out. In a live match it now
  waits for the death screen's RESPAWN (active once the timer is out); a player who never presses it is
  respawned anyway `auto_respawn_s` later (new in `rules.ron`, 10 s in team deathmatch and free-for-all; the
  gun range follows team deathmatch). Resets (RESTART MATCH, back to the lobby, a team switch), deaths in the
  lobby and the end of a match still respawn on the timer alone.
- **Death cam, no replay:** the view stays at your eye where you died and turns smoothly to your killer's live
  position while you can see them, else the last spot you saw them at, else where the killing shot came from,
  and zooms in to frame them (`death_screen.ron`).
- **Killer card:** name, gun, the killing shot's distance, and their health and halo as pips and a word
  (Healthy / Hurt / Critical; Full / Cracked / Low / Broken) plus the halo's tier and weight class. The mockup's
  exact shield and HP numbers are left out on purpose.
- **Recap:** one row per player and direction (damage you took, damage you dealt) for the life that ended:
  hits per zone, damage to the halo and to health, the distance of the last hit. The mockup's per-hit timeline
  is folded into these rows (a recap, not a log). The host records every accepted hit and sends the recap to the
  player who died (`LifeRecap`, protocol 8; again if a shot they fired before dying lands while they are dead). Replaced by section 24.
- Pinned by `vetf_net::recap` tests (per zone, shield apart from health, several attackers, a new life), the
  server's `respawn_waits_for_the_player_then_falls_back`,
  `a_death_waits_for_respawn_with_a_recap_then_starts_a_new_life` and
  `a_life_recap_reaches_the_host_and_only_the_dead_player`, and `death` tests (the death cam's target, turn and
  zoom, line of sight, the rough reads, the layout).

## 21. Loadout edits apply without CONFIRM (2026-10-09)
The user: "after loadout changes you should not have to press confirm, this can be replaced with the respawn
button with timer if dead, just confirm when still alive is fine but just esc should also work if not above
point limit".
- **Alive** (menu, lobby, a match where it applies at the next spawn): CONFIRM still applies; Esc and BACK now
  apply too when the picks are within the points (they used to discard). Over the points the first Esc shows
  "Over the points: fix it, or press Esc again to discard" and a second Esc on the same picks discards them.
- **Dead** (the Loadout screen over the death screen): no CONFIRM. Each valid edit is saved and sent to the host
  as it is made, so the host's fallback respawn takes it too; CONFIRM's place is RESPAWN with its timer, which
  also respawns. Over the points RESPAWN reads OVER THE POINTS and is blocked until fixed (rather than spawning
  you with the last valid loadout, which would not be what the screen shows); the fallback respawn still comes
  with the last valid one. The host's check of every loadout is unchanged.
- Pinned by `loadout::apply` tests (Esc within / over the points, the double-Esc discard, edits applied as made
  while dead, the RESPAWN button's states).

## 22. Test bots for solo testing (2026-10-09)
The user: "after death screen could you add a simple and quick bot so i can solo test, maybe add bot button in the
lobby screen, just a stationary that aims at my head when in sight is fine". Not in the design docs (they plan no
AI players in the slice); a testing aid:
- **What a bot is:** a player the host simulates like its own, with no client, link or process (`src/bots.rs`; the
  `--bot` client mode is unchanged). It takes a seat (bots count against MAX PLAYERS; ADD BOT needs a free one),
  but gives it up to a joiner (see "Bots give up their seat" below), joins the team with fewer players in team deathmatch, is named BOT 1, BOT 2,
  ..., plays `rules.ron`'s default loadout, is always READY, and presses RESPAWN as soon as the timer allows.
  The lobby, the scoreboard and the replicated `PlayerInfo` mark it as a bot (protocol 9).
- **What it does:** stands still where it spawned; once an enemy's head has been in its line of sight within
  `range_m` for `reaction_s`, it turns toward the head at `turn_deg_per_s` with an aim error of up to
  `aim_error_deg` (rolled per burst) and fires in bursts when its view is on the aim point, with the normal fire
  rate, recoil (the kick turns its view, it pulls back at its turn speed), magazines and reloads (when the
  magazine in the gun is empty). Never in the lobby or after the match has ended. Numbers: `assets/data/bots.ron`.
- **Its hits:** it has no client to claim them, so the host claims for it (the first enemy body on the shot's
  line, as the host sees everyone now) and the claim goes through the normal check and damage, so halos, kill
  credit, the kill feed and the death screen's killer and recap all work. Its hit confirms and its own recap have
  nowhere to go and are dropped.
- **Lobby:** the host gets ADD BOT (while a seat is free) and REMOVE BOT (the last one added, while there is a
  bot); `--bots N` adds N when the game is up.
- Pinned by `vetf_sim::bot` tests (in sight / out of sight / out of range, reaction, turn speed, bursts, recoil,
  semi-automatic pulls, reloads, the aim error), the server's
  `a_bot_shoots_through_the_normal_path_scores_the_kill_and_respawns` and
  `bots_take_seats_on_the_smaller_team_and_hold_fire_in_the_lobby`, and `bots::tests`.
- **Bots give up their seat (2026-10-09, the user: "make bot give up automatically"):** a player joining a full
  lobby or match in progress is never turned away while a bot holds a seat: the host removes a bot and the joiner
  takes its seat. In team deathmatch the bot comes from the team the joiner goes to (the smaller one, team A on a
  tie), else from the team with more bots, and the joiner then takes the smaller team, so the sides stay even; in
  free-for-all any bot. The most recently added bot goes first (a new `Bot::added` order; REMOVE BOT uses it too,
  since numbers are reused). The netcode's seat check counts players only, so it lets the joiner through; the
  removed bot leaves everyone's lobby list and scoreboard as a leaving player does. Only players in every seat
  still mean "server full". Rules: `bots::seat_joiner`; pinned by its tests and the server's
  `a_full_tdm_lobby_makes_room_by_dropping_a_bot` and `a_full_match_in_progress_drops_its_latest_bot`.

## 23. Variable scopes and a 1-3x optic (2026-10-09)
The user: "i would like the 6x 12x be for min 6 to 12 and scroll should be gradual from 6x to 12x and the scope
should remember per player and per different scope setting, lets also add 1x 3x and both should be a thin line
cross". The design's sniper scope toggles 6x / 12x (`attachments_stats.slice.json` optic_sniper `other`):
- **Variable zoom:** an optic's `zoom` in `attachments.ron` is a number (fixed) or `[min, max]` (variable). Aimed
  through a variable one, Zoom in / Zoom out (new binds, the wheel by default) move the wanted zoom evenly in
  ratio (`notches_per_range` wheel notches cross the range; a held key `key_notches_per_s`), and the view eases
  toward it (`ease_per_s`, frame-rate independent): gradual, never stepped. Tuning: `settings.ron` `scope_zoom`.
  The Warden's scope is now 6-12x (`6–12× SCOPE`), starting at `zoom_default` 6x.
- **New optic `optic_1_3x` (1–3× VARIABLE):** an extra pick on the guns the 3x fits; the fixed 3x stays. At 1x it is
  a 1x sight seen through its scope picture. In team deathmatch and free-for-all it costs 1 point
  (`rules.ron` `optic_points`, a new price list next to `mag_points`; the 3x and every other optic stay free). It
  wears the 3x's model with a brass body tint (`weapon_models.ron` `tint`) until the art side models a
  low-profile 1-3x (`assets/weapons/attachments/optics/build_optics.py`). Its ADS multiplier shares the 3x's row.
- **Memory:** each player's last zoom per variable optic is saved in their own `settings.ron` (`optic_zoom`) and
  restored when they aim with it again, also after a restart. RESET ALL keeps it.
- **Reticle:** both variable scopes draw a thin line cross (a 1 px dark line on a 3 px pale halo, screen pixels, so
  the same at every zoom); the posts and mil dots are gone.
- **Local only:** the live zoom narrows the aiming player's own camera (still blended by the ADS) and their
  sensitivity follows it (MATCH FOCAL; the per-optic ADS multiplier still applies). Shots, the simulation, the wire
  (no protocol change) and what others see are unchanged. Aimed through a variable scope the zoom binds take their
  inputs, so wheel down zooms out instead of jumping (Jump and the zoom binds may share the wheel).
- Pinned by `scope_zoom` tests (steps, clamps, easing, binds, the file round trip, sensitivity at 6x vs 12x, 1x
  view), `client::aimed_through_a_variable_scope_the_wheel_zooms`, `data::variable_optics_have_a_zoom_range`,
  `gear::the_variable_optic_costs_more_than_the_fixed_3x`, `loadout::model::the_variable_optic_is_a_priced_pick`
  and the `weapon_models` reticle and tint tests.

## 24. The death recap per opponent life, and assists and KDA (2026-10-09)
The user, on the first death screen: "so damage you dealt should not be across lives? should show total kills and
can we make it more visual like the kill per headshot or other, and then if you die the guy you dm in the last 5sec
... with a silhouette or something, total dm and shield dm not remaining health, and leave out the per body part
one, can the tab show assist and kda". The recap of section 20 changes:
- **Per opponent life:** the host numbers each player's lives; your damage to an opponent is one encounter per life
  of theirs, so an opponent who died and came back during your life is never summed into one row (the "BOT 1 ...
  1230 health" row).
- **No per-zone columns.** The recap now shows, for the life that ended: KILLS / HEADSHOT KILLS / DAMAGE DEALT
  tiles; KILLS THIS LIFE as one icon per kill (the headshot mark, or a body for any other kill, bleed-outs
  included) with the victim's name; YOUR LAST FIGHT, a card for each opponent you hit in the last `last_fight_s`
  (5 s, `death_screen.ron` `recap`) before you died and did not kill, with a silhouette lit where you hit them
  (brighter for more hits, no numbers), their name and gun, your total damage and the part of it their halo took
  (never what they have left); DAMAGE YOU TOOK per attacker as a bar (your halo's part first) with their gun,
  the total, the shield part and the distance. A shot or kill that lands after you died (a trade) re-sends it.
- **Assists (new rule):** when a player dies, every other player who dealt at least `assist_min_damage` (40,
  halo + health) to that life within `assist_window_s` (10 s) before the death gets an assist (`rules.ron`,
  placeholders). The killer never does; in team deathmatch only the victim's enemies; in free-for-all anyone. A
  fall right after a fight credits whoever hurt them. Only a live match counts, like kills. Assists reach every
  client in `Score` (replicated) and in the kill feed message (`KillFeed::assists`, sent to every client, the
  host's own included); the HUD kill feed itself is unchanged.
- **Tab scoreboard:** new A and KDA columns in team deathmatch and free-for-all; KDA = (K + A) / max(D, 1), one
  decimal. The sort is unchanged (kills, then deaths).
- Protocol 10 (`Score::assists`, `KillFeed::assists`, the new `LifeRecap`).
- Pinned by `vetf_net::recap` tests (per-life encounters, the last-fight window, headshot kills, the assist rule,
  a new life), `protocol` round trips and `kda_counts_assists_and_never_divides_by_zero`, the server's
  `assists_go_to_the_victims_enemies_who_hurt_them_enough`, `a_death_waits_for_respawn_with_a_recap_then_starts_a_new_life`
  (the killer's kill icon, the next life number), `a_life_recap_reaches_the_host_and_only_the_dead_player` and
  `every_kill_reaches_the_host_and_each_joined_player_once` (with assists), `death` tests (kill icons, the last
  fight, the silhouette, the bars, the layout) and `scoreboard::the_board_shows_assists_and_kda`.

## 25. The mag check turns the gun to its magazine window (2026-10-09)
The user: "can you add that the check magazine does an inspect magazine animation so the gun its magazine gets
turned to you slightly, so you can see how many bullets, and holding the button does the check with that popup".
- **Inspect (visual only, `feel.ron` gun.mag_inspect):** when the simulation starts a mag check the first-person gun
  turns its magazine window toward the eye (up and in, muzzle across, canted) over `in_s` 0.22 s. A tap turns it
  back over `out_s` 0.26 s so it is back as the check ends (`mag_check_s`, 0.9-1.2 s, unchanged): that is when the
  estimate card shows. Held past that point, the gun stays turned (and the card stays, as before) until the key
  comes up. Aiming, firing, a reload or a dropped check turns it back over `cancel_s` 0.12 s. Others see the gun in
  that player's hand turn too (from the replicated weapon state; no protocol change).
- **The magazine window shows a level, not a count:** the Mako's `<mag>_Stack_NN` cartridges and top round and the
  Warden's rounds and follower now follow the magazine in your own gun, but read as the mag check's estimate: the
  window shows a fixed share of a full magazine per estimate (`weapon_models.ron` `mag_window`, kept within the
  estimate's own range), so it changes only on an estimate step and never counts down. Only the first-person gun's
  window is driven; third-person magazines keep the export (full) look.
- The sim's mag check (its time, what cancels it, the card) is unchanged.
- Pinned by `render::inspect` tests (tap vs hold, cancel, the turn fits every gun's check, the pose faces the Mako's
  and Warden's windows to the eye, others' turn) and `weapon_models` tests (`the_mag_window_shows_a_level_never_a_count`,
  `magazine_windows_are_read_from_the_exports`).

## 26. MAG CHECK: EXACT, an optional round counter (2026-10-09)

The user's exception to the genre rule "no exact ammo counters". It is an option, off by default: the estimate stays
the default everywhere.
- **Team deathmatch and free-for-all:** a host match setting in the lobby, MAG CHECK: ESTIMATE / EXACT
  (`MatchState::mag_check`, set with `LobbyAction::SetMagCheck`). Only the host can change it, and only in the lobby.
  It goes to every player with the match state, so everyone in the match plays with the same setting. A newly hosted
  match starts on ESTIMATE, and a mode change keeps the setting. Protocol version 11.
- **Gun range:** the player's own setting, Settings > Gameplay > RANGE MAG CHECK (`range_mag_check` in
  `settings.ron`, default ESTIMATE). The range ignores the match setting.
- **With EXACT:** the HUD keeps a permanent counter in the bottom right, "23 / 30" with the magazine's slot and ammo
  (hidden while dead), under the mag check card. The card's headline is the exact rounds instead of the estimate
  (footnote "EXACT COUNT"), and the reload radial shows each magazine's rounds ("AP II  23/30").
- **Unchanged:** the gun model's magazine window keeps its coarse level, the sim's mag check is the same, and with
  ESTIMATE nothing new shows. The client has always held its own exact round counts (predicted weapon state), so
  the setting changes only what the HUD shows. The host does not hide the counts from clients.

## 27. Assists shown: kill feed, ASSIST popup, environmental deaths (2026-10-09)

Assists (item 9-pre: `assist_min_damage` within `assist_window_s` in `rules.ron`) now show, and every death has a cause.
- **Kill feed:** "KILLER + HELPER > VICTIM". With several helpers the one who dealt the most damage is named, then
  "+N" (`LifeLog::assisters` now orders by damage, ties by id). Every client gets the line, the host's own included.
- **Environmental deaths:** `KillFeed::cause` (`DeathCause`: Shot, Fall, Bleed, OutOfBounds, Fire) is new on the wire
  (protocol version 12). Any cause but a shot is a non-player source: those who hurt the victim within the window
  still get their assists (one rule, keyed on the cause, so molotov fire needs no new rule). The feed names the
  cause: "HELPER + FALL > VICTIM", "HELPER +1 + FIRE > VICTIM", or "FALL > VICTIM" with nobody to credit. Kill credit
  is unchanged: a bleed-out still gives the kill to the last attacker ("KILLER + HELPER + BLEED > VICTIM").
- **ASSIST popup:** only the helpers (never the killer, the victim or a bystander) see a short "ASSIST" under the
  crosshair (1.1 s, fading out over its last third) and hear `combat/assist` plus the announcer hook
  `announcer/assist`. The announcer line is a placeholder stinger: a recorded voice line drops in by listing its file
  under that id in `sounds.ron` (no code change).

## 28. Kill streaks in team deathmatch and free-for-all (2026-10-09)

New (item 9c2, user direction; the design docs have no streaks). All numbers in `rules.ron` `streaks`, rules in
`vetf_sim::streak`.
- **The count:** kills in a row within one life. A kill adds one only when it scores (an enemy, in a live match: a
  teamkill or a kill in the lobby or the intermission does not) and the killer is alive (a trade on the same tick
  ends that life). Any death resets it. Assists do not count. It is `Score::streak`, replicated to everyone
  (protocol version 13), so a late joiner sees the aura too.
- **Tiers** (placeholders): 3 = a feed line ("WREN: 3 STREAK") and full health on every region plus every halo arc
  full; 5 = announced map-wide ("WREN is on a 5 STREAK" in the feed, a centre banner "BOUNTY" / "WREN IS ON A 5
  STREAK" for 3 s for everyone, the `announcer/streak_5` stinger) and every magazine refilled, the one in the gun
  too (the "mag reset"); 10 = announced ("MOST WANTED"), no reward. Ending a streak of 3 or more is in the feed:
  "ORCA ended WREN's 5 STREAK", "FALL ended WREN's 4 STREAK". The host applies the rewards; the streaker sees a
  toast under the crosshair ("3 STREAK: FULL HEALTH + FULL SHIELD"). The news is a new host-to-everyone message
  (`StreakNews`), sent like the kill feed so the host's own client gets it.
- **Rewards** are data: `FullHealth`, `FullShield`, `RefillMags`, and `Grenade`, a stub for when throwables exist
  (it gives nothing, and the data check rejects it in a tier until then).
- **Announcer:** no voice model, so each announced tier plays a placeholder stinger. A tier's `voice` field (a
  `sounds.ron` id, none set) is the hook for a recorded line, played with the stinger.
- **Bounty aura** from a 5 streak: ten small warm-gold embers spiral up around the body from the feet to just over
  the halo (unlit, additive, no shadows; look in `streaks.aura`). It is a marker on the player, not an outline, so it
  reads apart from the teammate rim glow. The local player has no aura of their own (first person).
- **HUD:** a streak counter just left of the health block (team deathmatch and free-for-all; shown from 2). Its
  slot is kept in those modes, so the vitals block sits about 80 px further right there than in the gun range.

## 29. The Loadout preview shows the real gun in 3D (2026-10-09)
- **Design:** mockups 05 / 05b show a fixed render of the gun in the preview box, with hotspots at fixed places.
- **Now (user direction, item 9d):** the preview box shows the draft's gun built from its glTF model with the parts
  it carries, the same assembly the match uses (a gun always shows a stock and a magazine: its defaults when the
  slot names none). Hovering a popover row puts that part on at once. LMB drag turns the gun (all the way round, the
  tilt limited), the wheel zooms; it opens on a three-quarter view of the gun's right side, muzzle to the right,
  under three studio lights. The slot hotspots sit on the gun's sockets and follow it as it turns. The view, the
  controls and the lights are UI data (`loadout_ui.ron` `gun_preview`; each hotspot's `model_side`). It is drawn by
  its own camera into an image on its own render layer, and exists only while the screen is open. A gun without a
  model (the Skink) keeps its 2D picture. The same screen serves the deathmatch layout, the death screen's loadout
  and the gun range's.

## 30. The SK-9 Skink SMG is out for now (2026-10-09)
- **Before:** three guns, the Mako, the Warden and the Skink SMG (the only gun that loads RIP).
- **Now (user direction, item 9e: "lets remove the smg for now"):** players pick from the Mako and the Warden. The
  Skink keeps all its data (`weapons.ron`, attachments, recoil pattern, sounds, feel, UI preview) with a new flag,
  `hidden: true`, so it can come back by deleting that one line. A hidden gun has no tab on the Loadout screen (any
  mode), cannot be switched to, cannot be the default loadout's gun (the data check refuses it) and no scripted pick
  clicks it. A saved loadout or preset with the Skink opens on the Mako with its default parts (RIP magazines turn
  STANDARD, the halo stays); `--weapon sk9_skink` asks for the Mako. The host refuses a client that still sends the
  Skink (`LoadoutError::HiddenWeapon`) and keeps them on their current loadout. Bots already play the default Mako.
  RIP ammo stays in the data, but no offered gun loads it now. Weapon indices are unchanged (no wire change).

## 31. The laser draws its beam; the UGL says it is not in yet (2026-10-09)
- **Before:** the LASER only changed stats (`hip_spread` 0.8, `ads_time` 1.02) and drew nothing; the UGL-40 was a
  model and stats with a blurb promising grenades and a key to switch to them.
- **Now (item 10):** the laser shows a thin red beam from its emitter (the model's `ATT_laser_R_SOCKET_Beam` node)
  to where its holder aims, with a dot where that aim meets the level or a player: our own from the first-person
  gun (hip and aimed), everyone else's from their held gun along their replicated look. The beam shows for 25 m
  from the gun and fades out there; the dot shows up to 120 m (`feel.ron` `laser`, visual only, no wire change). It
  was always on then (V toggles it since section 38). Since standing still is exact (section 12), the laser's
  `hip_spread` only narrows the moving hip cone (not the bloom, not aimed fire); its blurb now says "Tighter hip
  fire on the move". The UGL's blurb says grenades are not in yet (no `{G}` key hint) until the grenade-launcher
  mode lands; its stats (slower ADS, sway, move) still apply.

## 32. Smoke grenades and molotovs (2026-10-09)
- **Design:** throwables were not in the slice yet (the UGL's grenades were promised for later).
- **Now (user direction, item 10b):** every life in team deathmatch and free-for-all starts with one smoke grenade
  and one molotov (`rules.ron` `throwables`; three of each in the gun range, `range_throwables`). Keys **4** smoke and
  **5** molotov (Settings > Keybinds; a settings file from before keeps its own keys, and a new action never takes a
  key already in use). The HUD lists them bottom right with their counts (grenades are counted; the no-counter rule
  is about rounds). The numbers are in `throwables.ron`, the look in `throwable_fx.ron`:
  - **Throw:** a 0.3 s wind-up (the gun goes down), then the grenade leaves the right hand along the aim lifted 8°,
    at 16 m/s plus 60 % of your own velocity; the gun comes back up 0.35 s later. Not while reloading, using an
    item or mantling; a sprint is fine. It ends spawn protection. Deterministic and host-authoritative: the host
    flies every grenade; the thrower sees their own at once on the same arc, everyone else from the host's message.
  - **Flight:** a small ball under 14 m/s² of gravity that bounces off walls, glass and the map's bounds (keeps 35 %
    of its speed into a surface, 65 % along it) and comes to rest on a floor. Grenades pass through players.
  - **Smoke** pops 2 s after the throw or as soon as it lies still. The cloud grows to 4.5 m across (2.6 m half
    height) over 1.5 s, holds 15 s and thins out over 3 s. While dense it hides what is behind it: the test bots
    do not see (or shoot at) a head behind it, and a teammate in or behind it gets their marker as behind a wall.
    Bullets still go through smoke. A shot through it leaves a see-through tunnel along its path for about
    2.6 s on every client that saw the shot (visual only; the host's sight test ignores tunnels).
  - **Molotov** bursts on its first impact (on a wall, on the ground below it). Fire spreads to 3 m over 0.6 s and
    burns 7 s. Anyone whose feet are in it burns, the thrower and teammates too: 40 dps in 0.25 s pulses on the
    legs, the legs' halo arc soaking half of each pulse while it holds, the rest to health (broken legs spill into
    the torso). A burn kill is the thrower's kill when the victim is their enemy (kill feed "THROWER + FIRE"),
    otherwise nobody's; burning counts for assists like any damage. No damage in the lobby or after a match.
  - **Smoke puts out fire:** a fire goes out once a cloud reaches 0.5 m past its edge (a smoke landing in fire, or
    a molotov bursting under smoke).
  - Grenades, clouds and fires are cleared when the map or the match phase changes. A player who joins mid-match
    does not see clouds or fires already burning (they last seconds).
  - Wire: `ThrowNews` (thrown, burst, doused, clear), the throw keys in the buttons, the hand in the predicted
    items, the loadout's share per life: protocol 14.


## 33. Sound round 2 and the empty gun (2026-10-09)
- **Sounds (user playtest):** the concrete, gravel and wood steps, the landing, the Warden's shot and its bolt are now
  MiniMax H3 picks (`assets/audio/h3_round2/listen.html` lists every candidate and the pick, to override by ear);
  the grass steps stay. Volumes keep the placeholders' balance (A-weighted, grass as the reference); the Warden's
  shot sits about 5 dB(A) over the Mako's.
- **Bolt timing:** the bolt sound ends exactly as the Warden can fire again: `bolt_delay_s` (0.35 s) + its length
  (0.90 s) = `bolt_cycle_s` (1.25 s), its lock click in the last 0.07 s, no pitch jitter (tested). A change to the
  cycle or the delay needs the sound re-cut.
- **Empty gun (no HUD text):** the dry click is loud and crisp (about 14 dB over the old placeholder; the low-mag
  cue, which borrows its file, stays as quiet as before). Each empty pull twitches the gun in the hands (no recoil,
  no camera kick); the third empty pull in a row (within 1.5 s of each other; a reload starts the count again)
  gives a 0.5 s frustrated shake of the gun, stopped by aiming, a reload or a swap (`feel.ron` gun.dry_fire). Others
  see the shake on the gun in that player's hand. The gun models' moving nodes now move: the trigger comes back
  while FIRE is held, and an empty gun shows its bolt held open (the Warden's bolt lifted and drawn back; the Mako
  has no bolt-carrier node, so its charging handle comes back instead) until the reload closes it
  (`weapon_models.ron` guns.moving). Visual only: nothing on the wire changed.


## 34. 120 Hz, and the tick and snapshot rates as host settings (2026-10-09)
- **Tick rate (HOST GAME):** 60 or 120 Hz, **120 by default** (the design's `tick_hz: 60` is superseded; `net.ron`
  `tick_hz` is only the default and `tick_rates` what HOST GAME offers). Everyone in a match runs at the host's
  rate: a joining client's netcode id carries its rate, the host gives a player only to a client at its own rate
  (no bot gives up its seat for the others) and tells every joiner its rate (`TickRate`); a client at the other
  rate reconnects at once at the host's ("The host plays at 60 Hz: joining at 60 Hz..." on the connecting
  screen). A host rate the build does not offer sends the client back to the menu with a message (last resort).
  The rate is set between sessions only (lightyear's tick, Bevy's fixed step and the session's data).
- **Snapshot rate (HOST GAME and the lobby's MATCH SETTINGS):** 30, 60 or 120 snapshots a second, **60 by default**
  (was 30), 120 only at 120 Hz. The lobby shows it with the host's upload for the players in it, in the warning
  colour past `net.ron` `upload.warn_mbit` (5 Mbit/s). The estimate, every player moving (about 120 bytes of state
  each per snapshot plus 64 of headers, sent to every player on the network):

  | players | 30/s | 60/s | 120/s |
  |---|---|---|---|
  | 2 | 0.07 | 0.15 | 0.29 Mbit/s |
  | 4 | 0.39 | 0.78 | 1.57 Mbit/s |
  | 6 | 0.94 | 1.88 | 3.76 Mbit/s |
  | 8 | 1.72 | 3.44 | 6.88 Mbit/s |
  | 10 | 2.73 | 5.46 | 10.92 Mbit/s |

  The host sends at most one snapshot per rendered frame (lightyear), so 120 a second needs the host above 120 fps.
  No per-client cap yet (lightyear has one replication timer for every client).
- **Interpolation delay:** other players are drawn `interpolation_snapshots` (2) snapshot intervals behind the newest
  snapshot, at least 25 ms, plus lightyear's jitter margin (4 x jitter + 1 tick): about 33 ms + margin at 60 a
  second, 67 at 30, 25 at 120. Before, lightyear drew them 1.2 intervals behind at 30 a second (40 ms + margin; the
  100 ms in `net.ron` was never used).
- **Seconds, not ticks:** `net.ron` `input_redundancy_s` (1/6 s: 10 ticks at 60 Hz, 20 at 120) and `max_rollback_s`
  (1/3 s: 20 and 40; now passed to lightyear, which used its own default of 20). The host's claim wait and the grace
  for a dead shooter's last shots moved from code (30 and 2 ticks) to `combat.ron` (`claim_wait_s` 0.5,
  `dead_shooter_grace_s` 0.034). `weapons.ron` loses its unused `tick_hz`.
- **The same game at both rates (tested, `vetf_sim/tests/tick_rate.rs`):** every fire interval is the same time
  (Mako 720 RPM: 5 or 10 ticks, 612 aimed: 6 or 12; Warden 48 RPM: 75 or 150, so the bolt sound still ends as it can
  fire), reloads and other actions within half a 60 Hz tick. Movement and grenades keep their semi-implicit step,
  whose error halves at 120 Hz: a jump peaks at 1.05 m at 60 Hz and 1.02 m at 120 (1.00 m exact), a sprint and stop
  goes 6 cm (0.8 %) further, a slide 10 cm (1.3 %), a 15 m molotov lands 10 cm further.
- **Projector sight:** its hologram fades in over 0.02 s (was 0.03), so at 120 Hz it is still in when the gun is up.
- **Cost:** the host simulates twice the ticks: a throwaway probe of 10 players' movement and weapons (no game run)
  took about 6 ms of CPU a second at 60 Hz and 8 ms at 120 (70-100 us a tick); the ESC menu shows the host's whole
  tick live. Clients send as many input packets as before (one a frame) with twice the ticks in each, and a rollback
  replays twice the ticks.
- Wire: `TickRate`, the rates on `MatchState`, `LobbyAction::SetSnapshotHz`, the rate in the client id: protocol 15.


## 35. The attachment list shows what each part does; the laser and the thermal add recoil (2026-10-09)
- **Before:** each row of the Loadout screen's attachment popover showed only the two biggest stat changes
  against the EQUIPPED part (so with the stub grip on, NONE read "HIP SPREAD +14 %" and the angled grip hid its
  own benefits), and the panel was PANEL_HI at .82, so the cards under it showed through.
- **Now (user, item B):**
  - Each row lists the part's OWN effect, against no part in that slot: EVERY stat it changes, in per cent
    (RECOIL V / H, ADS TIME, SWAY, MOBILITY, SPRINT-TO-FIRE, MOVING SPREAD, RELOAD; a magazine's CAPACITY), good
    first, green / red. NONE and a default stock read BASELINE. Under it a quieter "VS EQUIPPED" line lists what
    changes if you swap to it (rounds and zoom too); the equipped row has none. A test holds every stat field an
    attachment sets to a line.
  - Tags list what a part does that is not a stat: its zoom (`3× ZOOM`, `6–12× ZOOM · SCROLL`) and the data's new
    `effects` (`attachments.ron`). What a part promises but the game does not do yet is a warning-coloured tag
    saying NOT IN THE GAME YET: the bipod's deploy (and its blurb says so: there is no deploy yet), the UGL's
    grenades, the flashlight's light and glare, the front shield's bullet blocking, the scopes' glint and the
    thermal's heat view. The bipod, flashlight, shield and thermal blurbs stopped promising those effects.
  - `hip_spread` reads MOVING SPREAD (standing still is exact, aimed fire is not touched; section 12).
  - Popovers, context menus and modals are opaque, borders included (`POPOVER_SURFACE`); so is the dragged
    magazine card. A long list spreads over two or three columns (the Warden's seven optics take three).
  - The gun preview's "F: SHOW ON AGENT + HALO" hint is gone (nothing did that).
- **Recoil penalties (user: "some stuff can increase it again like laser or thermal"):** the LASER `recoil_h` 1.05
  (+5 % sweep), the THERMAL optic `recoil_v` 1.08 (+8 % climb). The rule stays: every non-default stock lowers only
  the climb, every grip only the sweep; other parts may raise either (tested: no stock or grip raises recoil).
  The 60-round drum and the UGL stay recoil-neutral: they already pay in reload, aim speed and move speed, and
  every magazine sprays the same T (section 15). No wire change.


## 36. The host edits the match settings in the lobby; bots make room on a mode switch (2026-10-09)
- **Before:** the lobby only showed the score limit, time limit, players, respawn, kill refill and points; they
  came from `rules.ron` per mode. A switch to a mode with fewer seats (team deathmatch 10 to free-for-all 8) was
  refused whenever the lobby held more than 8, bots included.
- **Now (user, item C):**
  - The host steps SCORE LIMIT, TIME (whole minutes), MAX PLAYERS, RESPAWN (whole seconds), KILL REFILL (0, 1 or
    2 magazines) and POINTS in the match settings; everyone else reads the values live in the rows below. Ranges
    and steps live in `rules.ron` `lobby_settings` (placeholders: score 5-200 by 5, time 2-30 min, respawn 1-15 s,
    refill 0-2, points 2-20; points never under 2 so the default loadout always fits). MAX PLAYERS goes from 2 to
    the mode's seats and HOST GAME's slots, by 2 in team deathmatch. The host clamps whatever it is sent.
  - A lobby opens with its mode's `rules.ron` values, and a mode switch goes back to the new mode's (the host's
    edits do not carry over; MAG CHECK and the snapshot rate stay).
  - The settings drive the match: the clock a match starts with, the respawn timer a death starts (and the death
    screen's bar), the magazines a kill refills, and the points budget of the host's loadout check and of the
    Loadout screen (and the ESC menu's points). Auto-respawn, spawn protection and assists stay per mode in data.
  - Bots on a switch to fewer seats, or a lower MAX PLAYERS (user: "remove automatically"): bots leave, the most
    recently added first (in team deathmatch first from a team over its half), until everyone fits. Only real
    players alone over the new limit refuse the change.
- **Not yet:** a player whose loadout no longer fits lower POINTS is not told in the lobby: the host refuses the
  loadout and they spawn with the default one until they pick a cheaper loadout.
- Wire: `MatchState::settings`, `LobbyAction::SetSetting`: protocol 16.

## 37. Your own streak aura, repeat announcements, and the free-for-all bounty (2026-10-09)
- **Before (section 28):** the bounty aura was for others only, 10 was the last announced streak, and a streak gave
  only its tier rewards, the same in team deathmatch and free-for-all.
- **Now (user, item D):**
  - **Your own aura:** from the aura's tier (5) the streaker sees a faint version in first person: a few dim gold
    embers rising around the gun hand and lightly at the left and right screen edges, never within 15 degrees of
    the crosshair (tested at every FOV and screen shape), gone when the streak resets. Look in `rules.ron`
    `streaks.own_aura` (counts, places, `intensity`, `glow`, `clear_deg`).
  - **Repeat announcements:** after the last tier (10, "MOST WANTED"), every `streaks.repeat_every` (5) kills more
    are announced again with that tier's banner and stinger, no rewards: 15, 20, 25 ... and nothing in between.
  - **The bounty (free-for-all only; team deathmatch keeps its streaks as they were):** `streaks.bounty`, with the
    modes listed per effect (`speed_modes`, `reveal_modes`: `[Ffa]`).
    - Speed: from a 5 streak every kill adds 5 % movement speed (5 kills +5 %, 6 +10 % ...), at most +25 %; it goes
      with the streak on death. The host sets it on the player's `Wounds::bounty_speed`, which goes into the
      movement speed multiplier, so the host and the owner's prediction move alike (protocol 17).
    - Reveal: from a 5 streak everyone else sees the streaker through walls (`reveal: Name`, the default: their
      name and a small bounty icon, a ring around a dot, above the head, in the bounty gold, never the ally
      colour; fades to 55 % far out but never hides). `reveal: Silhouette` draws a faint rounded outline around
      the body instead; `Off` turns it off. The streaker never sees their own. Look in `friend_foe.ron` `bounty`.
      **This is a deliberate exception to DIRECTION_LOG 17's "no enemy tells"** (the user's ask for a bounty), so
      it is limited to free-for-all and to a streak of 5 or more.

## 38. The laser switches on and off; the beam follows the barrel; the dot shows in the scope (2026-10-09)
- **Before:** the laser was always on and V did nothing; its beam always ran to the crosshair, even with the gun
  lowered in the sprint pose; fully scoped through a magnified optic the gun and its laser were hidden.
- **Now (item D2, user answers):**
  - **V toggles the laser** (`Buttons::LASER`, `WeaponState::laser_on`, on at spawn, a small click). The state is
    replicated, so other players see a beam only while it is on (protocol 18). It toggles at any time, gun up or not.
  - **The laser's `hip_spread` (0.8) counts only while it is on.** Its `ads_time` and `recoil_h` are the part's
    weight and always count (attachments.ron `laser: true`). Turning it off trades tighter moving hip fire for not
    being seen.
  - **The beam follows the barrel:** once the barrel points more than `feel.ron` `laser.follow_barrel_deg` (6 to 16
    degrees, eased) away from the aim (sprint pose, mag check, reload, an item, any pose with the gun down or busy),
    the beam leaves along the barrel and the dot lands where the barrel ray hits. This is measured from the gun as
    drawn, for our own viewmodel and for other players' third-person guns. With the gun up it is as before.
  - **Scoped:** fully aimed through a magnified optic, our own dot still shows in the scope view where the aim
    lands. There is no beam.

## 39. Stocks and grips bite harder; the visual kick follows them (2026-10-10)
User: "currently stocks and grips have too little impact on the spray".
- **Stronger multipliers** (`attachments.ron`, table in section 15): the Mako PRECISION stock takes the climb to 0.6
  (was 0.8), LIGHT 0.78 (0.92), the Warden FOLDING 0.85 (0.95); the BRACE grip takes the sweep to 0.55 (0.78),
  ANGLED 0.7 (0.88), STUB 0.82 (0.94). Their costs are unchanged. PRECISION + BRACE now sprays 60 % of the climb and
  55 % of the bar.
- **The visual kick follows them** (render only): the camera punch scales with `recoil_v`, and the per-shot shake
  (`feel.ron` shots) scales per axis, pitch / push-back / gun kick by `recoil_v`, yaw / roll by `recoil_h`
  (`ShotFeel::scaled`). Before, the screen shook the same with any stock or grip, so the change was hard to feel.
- Pinned by `data.rs` (`attachment_modifiers_multiply`, `stocks_lower_the_climb_and_grips_the_sweep`) and
  `render/feel.rs` (`the_shot_shake_follows_the_recoil_multipliers`).

## 40. A gentler Mako damage falloff (2026-10-10)
- **Before:** 46 to 25 m, 38.5 at 50 m, 33.5 from 80 m. A bare torso (120 HP) took 3 hits only while a hit did 40 or
  more, which ended around 45 m and felt like a cliff (user: "the damage drop from longer range is too severe on ar").
- **Now:** 46 to 35 m, 42 at 60 m, 38 from 90 m (`weapons.ron`, `min_damage` 38). Three bare-torso hits hold to
  about 75 m, and it never takes more than four. Headshot multipliers and the SMG's steep drop are unchanged. The
  design JSON's falloff was already superseded (design_sync `gun_tuning_round_1`).

## 41. A faster, longer slide (2026-10-10)
- **Before:** a slide boost of 2.0 on top of the entry speed (armor.ron `weight_effects` `slide_boost`: None and Light
  2.0, Medium 1.7, Heavy 1.3) and friction 4.5: from a 7.0 sprint about 9 m/s, 1.2 s and 7.6 m on flat ground (user:
  "slide feels a little slow and short").
- **Now:** `slide_boost` None and Light 3.0, Medium 2.6, Heavy 2.0 (the same ratios), friction 3.75, end speed 3.6
  unchanged: from a sprint a 10 m/s peak, then 1.7 s and about 11.6 m on flat ground; downhill still goes further.
  The boost cooldown, the low-gap stance and the strafe-jump cap are unchanged. `movement.ron` `slide.boost` now
  mirrors the no-halo value.

## 42. The Warden's hip fire sways on a fixed figure-eight (2026-10-10)
- **Before:** standing still every gun is exact, hip fire included, so a standing Warden no-scope was perfectly
  accurate (user: "warden can have penalty").
- **Now:** from the hip the Warden's shot leaves along a slow figure-eight off the view: 2 deg across and 1 deg up
  and down, once every 2.4 s (`weapons.ron` `hip_sway`; only the Warden has one). It is never random: the sim clock
  (`WeaponState::sway_tick`, replicated, protocol 20) drives it, so the host and the shooter's prediction agree. The
  crosshair is drawn where the shot will leave, so the player can read it and time the shot. Aiming takes it away
  (none from fully aimed). Moving adds the random bloom on top, so moving is still never better than standing. The
  host's hit-claim check uses the same swayed aim.

## 43. SKYSHOT: a low-gravity, Warden-only, one-shot variant (2026-10-10)
- **New (user: "low gravity, no armor, only sniper, no loadout settings and one shot one kill"):** the host picks a
  VARIANT in the lobby next to the mode, Standard or SKYSHOT, and it works in team deathmatch and free-for-all
  (`MatchSettings::variant`, `LobbyAction::SetVariant`, protocol 21). Switching it respawns everyone.
- **SKYSHOT** (`rules.ron` `variants`):
  - a third of the gravity (`gravity_mult` 0.33) with a 2.2 m jump and 1.5x air control;
  - no jetpack (no fuel at all) and no fall damage;
  - everyone carries the Warden with its 6-12x scope and standard ammo, no halo and no throwables, whatever
    they picked (the host gives it at every spawn, bots included); there is no LOADOUT button;
  - any hit kills, on every zone and at any range.
- **How the movement follows:** the match's copy of the data carries the variant (`GameData::with_variant`), and
  `shared::sync_variant_data` keeps it on the match's variant on the host and on every client, so prediction moves
  like the host.
- **Shown:** the lobby (VARIANT toggle and row, the title), the HUD subline ("SKYSHOT / TDM / FIRST TO 50") and the
  scoreboard header.

## 44. 40 mm grenades and a working UGL-40 (2026-10-10)
- **New (playtest round 4, item I, the base of LAUNCHERS):** the UGL-40 under the Mako is real. Its key
  (Underbarrel, G) fires a 40 mm grenade with the gun up and idle; a press on the run waits for the gun to come up
  from the sprint. Three a life (`throwables.ron` `grenade.ugl.rounds`), 1.5 s to load the next (`cycle_s`), a small
  view kick. Kill refills and streak refills do not reload it. The design's "UGL table" never existed, so every
  number here is new (`throwables.ron` `grenade`, placeholders until playtests tune them).
- **The flight:** a fast, flat arc (45 m/s, its own gravity of 10 m/s², 2.5° of lift: on the crosshair to about 20 m,
  a metre low at 30 m), flown in the throwables' world like smokes and molotovs (`ThrowKind::Grenade`,
  `ThrowStyle::Launched`), host-authoritative, the shooter's client flying its own at once.
- **Arming:** it goes off on its first impact once it has flown `arm_m` (1.5 m): a wall, the floor or a player's
  body (never the shooter's own). An impact before that makes it a dud: it bounces off (off a body it only drops)
  and never goes off. Short on purpose: a shot at your own feet while standing is a dud, but from a jump it arms.
- **The blast:** 130 damage within 0.9 m, falling linearly to 15 at 4.5 m (to the nearest point of the body), on the
  torso through the halo as a bullet's would (its arc first). A direct hit kills a bare torso; a T2 halo takes two.
  A wall between the blast and the body blocks it (the nearest point, the chest and the head all hidden). The
  shooter takes 20 % of it, teammates none (`self_mult`, `team_mult`). Hits show the shooter's hit marker and the
  victim's damage indicator; a kill is the shooter's with cause GRENADE in the feed (`DeathCause::Blast`).
- **Knockback:** everyone the blast reaches is pushed away from its centre and a little up (9 m/s at the centre down
  to 1.5 m/s at the edge), the shooter too: jump, look down and fire is a grenade jump (about 2 m more). A push up
  lifts a player off the ground; a mantle or a zipline ride is not pushed.
- **Prediction:** the shooter's own knock is predicted. When a grenade leaves a launcher, the shooter's step flies it
  against the level (exactly as the host will) and keeps where and after how many ticks it goes off
  (`ItemState::gl`, `grenade::Launcher::pending`); on that tick the step knocks them, on the host and in their own
  prediction alike, so a grenade jump needs no correction. A grenade that meets a body (which the level-only flight
  cannot know) is settled by the host: it forgets that predicted blast and knocks the shooter itself (a correction
  for a joined player). Everyone else's knock comes from the host (a correction for joined players).
- **Look and sound:** the round flies nose first with a faint amber base; the blast is the throwables' painted cards:
  a fireball of flame tongues that flashes out and burns off in half a second with sparks, a small dark cloud that
  billows out and thins away, and a flash of light (`throwable_fx.ron` `blast`). Placeholder sounds: the Warden's
  shot pitched down for the UGL, the molotov's burst pitched down for the blast (copies under their own names in
  `assets/audio`, `sounds.ron`).
- **HUD:** the throwables panel shows "G  UGL READY / LOADING / EMPTY". Never a count (they are rounds), except with
  MAG CHECK on EXACT ("×2").
- **Wire:** protocol 22 (`ItemState::gl`, `WeaponLoadout::ugl_rounds`, `ThrowKind::Grenade`, `ThrowStyle::Launched`,
  `Buttons::UGL`, `DeathCause::Blast`).

## 45. LAUNCHERS: grenade launchers only, no jetpack, faster (2026-10-10)
- **New (user: "lets add a grenade launcher only mode, no jetpack, you move faster"):** a third VARIANT next to
  Standard and SKYSHOT, for team deathmatch and free-for-all (`Variant::Launchers`, protocol 23). Switching to it
  respawns everyone, like SKYSHOT.
- **LAUNCHERS** (`rules.ron` `variants`):
  - everyone carries the **GL-6 Bullfrog**, whatever they picked (bots included, a bot added mid-match too): a short
    six-round revolver grenade launcher, a shot every 0.55 s, a long reload (3.4 s, 4 s from empty), six cylinders
    (the deathmatch magazine count; a kill refills one as usual). Every shot is a 40 mm grenade (section 44), along
    the aim. It is a new gun in `weapons.ron` (`cls: launcher`, `ballistics: grenade`, its cylinder `gl6_cylinder` in
    `attachments.ron`), `hidden`, so no loadout offers it and the host refuses it as a pick; only the variant hands it
    out. No halo, no throwables, no LOADOUT button;
  - no jetpack (no fuel at all);
  - **18 % faster** on foot: walking, jogging, sprinting and crouching (`move_speed_mult` 1.18, a new variant rule);
    the slide and the air follow from the faster run. Jumps, gravity and fall damage stay as loaded;
  - hits are not one-shot kills; the blast's numbers are the 40 mm grenade's.
- **Variant rules are now all optional** (`VariantRules`): a field left out changes nothing (gravity, air control and
  move speed 1.0, the loaded jump height, jetpack and fall damage on, no fixed loadout, no one-shot kills, no
  throwables). SKYSHOT's jump height is now written `Some(2.2)`.
- **How the speed follows:** like SKYSHOT's gravity, through the match's copy of the data (`GameData::with_variant`
  scales `movement.speed`), kept on the match's variant on the host and every client, so prediction runs as fast as
  the host.
- **Bots lob:** with a launcher a bot aims at the target's feet (a miss still blasts them) and lifts its view to the
  launch angle of the grenade's low arc for that distance and height (`bot::Lob`); it holds fire on a target closer
  than the grenade arms.
- **Shown:** the lobby (VARIANT toggle and row "LAUNCHERS · GRENADE LAUNCHERS ONLY · NO JETPACK · RUN +18 %", the
  LOADOUT row "THE VARIANT'S OWN: GL-6 BULLFROG · NO HALO · NO THROWABLES"), the HUD subline and the scoreboard
  header ("LAUNCHERS"). The GL-6 has no model yet: placeholder boxes in first person (a fat barrel over a cylinder),
  a box in third person; the UGL's thump is its shot sound.

## 46. The kill streak's grenade reward: a hand grenade (2026-10-10)
- **New (the stub in `rules.ron` `streaks` now works):** the 5 tier (BOUNTY) gives a hand grenade on top of the
  magazine refill: "5 STREAK: MAGAZINES REFILLED + GRENADE". It goes to the hand (`ItemState::throw.left.grenade`,
  `ThrowKit::grenade`) and lasts the life; several add up.
- **A hand grenade, not a UGL round:** a UGL round would only help a Mako that carries the UGL; a hand grenade works
  with every gun and in every variant (LAUNCHERS and SKYSHOT included), and needs no new rules: it is the 40 mm
  grenade (section 44) thrown by hand like a smoke (`ThrowKind::Grenade` without `ThrowStyle::Launched`): overhand
  with a charge or a soft underhand toss, it bounces and rolls (through bodies) and goes off `fuse_s` (2.2 s) after
  the throw wherever it is, with the same blast, falloff, self-damage and knockback. Its thrower's own knock is
  predicted like a launcher's.
- **Key 6** (`ThrowGrenade`, Settings > Keybinds "Grenade (throw; a kill streak reward)"), next to 4 smoke and 5
  molotov. The throwables panel shows "6  GRENADE ×1" only while there is one (grenades are counted: the no-counter
  rule is about rounds); a variant with no smokes or molotovs (LAUNCHERS) hides those lines. The THROW LINE draws its
  arc and the blast's reach.
- **Wire:** protocol 24 (`ThrowKit::grenade`, `Buttons::THROW_GRENADE`).

## 47. Throwables after playtest round 4: the view aims, smoke on the ground, molotov fire (2026-10-10)
- **The user:** "the nades feel off, like the trajectory should change at what angle you look; the holding is just
  for how hard, and short should be a lob. Also the smoke doesn't seem to be on the ground and should have smaller
  orbs, and maybe darker at the edge of the particles. Also the molotov looks bad and doesn't cover the full area
  visually that it damages, and it only breaks shield, it doesn't do damage."
- **The throw (supersedes section 32's charge model and `throwables.slice.json`'s charged lifts):** a throw leaves
  along the view tilted `lift_deg` (10°) above it, the same at any charge, so looking up throws high and looking
  down throws low. Holding LMB sets only the strength: a tap is a soft lob at `speed_mps` (9 m/s, about 5 m on a
  level look), a full 1.2 s hold `charged_speed_mult` (3x) as fast (about 30 m level, 50 m looking well up), in
  between in proportion. The per-kind charged lifts are gone; the RMB underhand toss is 0.7 of a tap (it was 0.4 of
  a faster tap, about as fast as before). A launcher's 40 mm grenade keeps its own fixed muzzle speed.
- **Smoke on the ground:** a cloud sits on the ground where the smoke popped and grows up and out from it (it used to
  grow around a centre 1.6 m up, so a young cloud floated); its centre rises to `height_m` (now 2.2 m: the cloud is
  4.4 m tall, about the old visible part). The simulation's sight-blocking ellipsoid is the very one the puffs fill
  (`Smoke::centre` grows with it), so what hides you is what you see. A smoke popping in the air settles onto
  ground within `lift_m` (now 2.5 m) below it.
- **Smaller puffs, darker rims:** 130 to 190 puffs of 1.2 to 2 m (were 56 to 104 of 2.2 to 3.6 m), covering less
  screen in all (bounded GPU work), each painted darker toward its rim (`rim_dark` 0.62 of its middle's value: a
  soft painted edge, not a flat disc).
- **Molotov look:** a glowing burning-ground patch (flat painted blobs, a ring of them just inside the edge and the
  rest spread evenly) now covers the whole damage radius to its edge, with more, smaller flame tongues spread evenly
  over it (a sunflower spiral, so the edge has as many as the middle; edge flames 75 % of the middle's height) and
  more embers. New look numbers in `throwable_fx.ron` `fire` (`edge_height`, `ground_*`).
- **Molotov damage:** the burn code did reach health (half of each pulse while the legs arc held), but the arc took
  the first half, nothing marked the hits and a halo'd player barely felt it. Now the zone's arc takes each pulse
  while it holds, exactly like a bullet (`shield_soak` 1.0), the pulse that empties it carries the rest on, and from
  then on every pulse burns health (10 HP a quarter second). Chosen over "fire ignores the halo" so halos keep
  their meaning against every damage source. The thrower now gets a hit marker for each pulse that hurts an enemy
  (shield, health or kill), as for a shot.

## 48. The ShowhomeFull basement gets interior light; the sun's shadows reach its far end (2026-10-10)
User: the basement parking "looks bad". The read-only diagnosis found it flat, bright and hazy: the outdoor ambient
(900) and the outdoor fog everywhere, and the far end in full sun past the shadow cascades. The code fixes are below.
The asset fixes (concrete materials, more and moved lamps, line paint) go to the map's next rebuild.
- **Interior volumes** (`assets/data/interiors.ron`, `render/interior.rs`): per map, boxes in the design frame with
  openings carved out. While the view camera is inside one, it gets its own `AmbientLight` at 0.15 of the outdoor one,
  tinted neutral-warm. Its linear fog starts at 220 m (the garage is 152 m long) and is 0.4 as bright. Toward an
  opening (the open foundation, the vehicle ramp) it blends back to the outdoor light over 2.5 m, and every change
  eases in with a 0.35 s time constant. It runs in `PostUpdate`. It reads the global ambient every frame and never
  writes it, and it takes the camera's fog, as other systems last wrote it, as the outdoor fog.
- **The sun's shadow reach is per map and per SHADOWS level** (`interiors.ron` `sun_shadows`, `video.rs`
  `sun_cascades`). Bevy's default ends the cascades at 150 m, and everything past that is sunlit. ShowhomeFull now
  uses 200 m on LOW (its single 1024 px cascade) and 240 m on MEDIUM and HIGH. The TDM core and the original Showhome
  use 220 m on MEDIUM and HIGH, and keep 150 m on LOW. Other maps keep Bevy's 150 m. The first cascade still ends at
  10 m.
- **Kit parallax skips sub-millimetre relief** (`surface_depth.ron` `kit_min_relief_mm`: 1.0). This covers the
  basement's 0.35 mm floor paint, the cladding faces and the truck paint. The basement's 3 mm concrete keeps its
  parallax.
- **The extension is its own kit part** (`ShowhomeKitPart::Extension`). Its flat meshes (3 cm or less) stop casting
  shadows only at ground level (top at y 0.1 m or lower): the far field, the yard surfaces, the floor paint. A thin
  raised roof sheet or canopy keeps its shadow. Before, every flat extension mesh was treated as ground.
- Pinned by `render/interior.rs` (`interior_*`), `video.rs` (`sun_shadow_cascades_come_from_the_map_data`) and
  `showhome_kit.rs` (`thin_relief_skips_kit_parallax`, `extension_is_its_own_part_and_keeps_raised_thin_casters`).

## 49. The Warden's hip fire is a random cone again, not a moving crosshair (2026-10-11)
- **Before (section 42):** the hip shot followed a fixed figure-eight sway, and the crosshair moved with it.
- **Now (user: "the crosshair should not move, just a bloom when shot, a little standing still and a lot when
  moving; 1 m pretty easy, 5 m not reliable"):**
  - `weapons.ron` `hip_sway` is off. The mechanism stays, in case data wants it.
  - The Warden gets `spread_deg.hip_still: 4.5`: a random 4.5° cone from the hip standing still (0.85× crouched).
  - Moving adds the movement cone on top: 8.5° walking, 12.5° jogging, 13.5° faster or in the air.
  - Aimed it is gone.
  - The crosshair opens by the cone, as for every gun on the move.
  - A standing no-scope always hits a torso at 1 m, mostly at 3 m, and about half the time at 5 m (a test pins it).
- **Other guns** keep `hip_still` 0, exact standing still (DIRECTION_LOG 17). The Warden is the user's exception.

## 50. Throwables pass player clips; SKYSHOT jumps higher (2026-10-11)
- **Player clips stop players only.** Grenades, smokes, molotovs and 40 mm rounds used the players' sweep, so they
  bounced off invisible map bounds and ceilings. Now they use `trace_throwable`: walls, solid roofs and glass stop
  them, player clips do not. Bullets already passed clips (`blocks_bullets`).
- **SKYSHOT** (user: "the jumping is too low, do 5x, and the gravity is still too high"):
  - gravity × 0.2, was 0.33;
  - an 11 m jump, was 2.2: about 4.8 s in the air;
  - air control × 2.0, was 1.5.

## 51. Every player is Rain, animated; the hitboxes follow her (2026-10-11)
User: "Rain, unedited, with the Quaternius animations mapped onto her." Other players and bots were a capsule and a
head. They are now Blender Studio's Rain (CC BY 4.0, `assets/characters/rain/NOTES.md`) moved by Quaternius's
Universal Animation Library clips (CC0) retargeted onto her (`render/rain.rs`, numbers in `player_anim.ron`). This
supersedes DIRECTION_LOG's "one player model for now: Solace" for the third-person body; first person keeps its
viewmodel. The capsule stays as the stand-in when `characters/rain/rain.glb` is missing (an unfetched LFS pointer).
- **Nothing new on the wire** (protocol stays 24): the clip comes from the replicated movement, look, vitals and
  weapon. Walk, jog and sprint blend by speed on one shared cycle that advances at run speed over the loops' own
  speeds (no foot sliding at any loadout's speed). Backing up plays the cycles backwards. Strafing turns the hips to
  the move direction with the upper body turned back to the aim (the free pack has no strafe clips). Standing still,
  the feet stay planted while the look turns, and past 70° of twist they step around. Crouch, slide, the jump's
  take-off, the fall (also the jetpack and zipline), the landing, death, a reload and a hit flinch each have a clip;
  the reload and the flinch are upper-body layers over whatever the legs do.
- **Aim:** the look's pitch bends her spine, neck and head, and her upper body is then turned (90 % of the way) so the
  gun in her hands points where she looks. The held gun sits in her right-hand socket, pointing along the look, or
  along her hand while it is lowered (sprint, reload). The halo follows her halo socket (0.22 m over her scalp) and
  stays level.
- **Death:** the body plays the death clip and lies `corpse_s` (3.5 s), without its gun or halo; it used to vanish at
  once. Hits, kills and respawns are unchanged.
- **Friend or foe:** her material is each player's own body material (the ally rim works on her as on the capsule).
  Everyone looks the same, as before (no team colour on bodies).
- **LOD:** past 18 m she draws her 17k-triangle mesh (61k close up). One material and one skinned mesh per LOD.
- **Hitboxes (`hitboxes.ron`):** checked against her. Her head in her idle stance spans about 1.39-1.67 m, so the head
  box moves down 6.5 cm (centre 1.60 -> 1.535 m, same size) and the torso's top comes down with it (1.47 -> 1.405 m);
  the arm boxes move in to hug her shoulders (x 0.29 -> 0.25). Legs unchanged. Her crouch clips are raised (blended
  20 % toward standing) so her crouched head (about 0.93-1.21 m) is where the crouched head box (0.98-1.16 m) and
  the crouched camera are: the pack's deep squat put her head 0.75 m up, under the box, while her camera saw from
  1.1 m. Balance tests pass unchanged; `hitbox.rs` `rotated_boxes` pins the new arm offset.
- **Credits:** `assets/CREDITS.md`, `game/assets/characters/rain/CREDITS.txt` (shipped with the assets) and the
  `dist\README.txt` that `make_dist.cmd` writes. The game has no credits screen yet.
- Pinned by `render/rain.rs` tests: the clip from the move state, the cycle keeping pace with the run, strafing and
  turning in place, the aim offset and gun lock maths, the gun and halo on her sockets after the animation, the mask
  group's node paths, and the GLB's clips, UE5 bones and sockets.

## 52. Directional sound: you hear the shooter, not the bullets (2026-10-11)
User (playtest): "The directional sound is still pretty bad, and I think you hear the bullets and not the shots."
- **What was wrong:**
  - Bevy's spatial audio (rodio 0.22's `Spatial`) gives the louder channel to the ear *farther* from the sound,
    so every sound was panned to the wrong side. It also pans at most 6 dB, and front and back sound the same.
  - Other players' gunshots played at their eye with a quadratic fall-off and no distance cue. Far away, the
    generic `shot_distant` crack replaced every gun.
  - Being hit played `combat/damage_taken` (a non-spatial bass thud) at 0.8. That is about 5 dB over a rifle shot
    from 30 m, so the hit drowned out the shot.
- **Now, every spatial sound is rendered to two ears in `sound/spatial.rs`, not by Bevy's spatial audio.** Each
  file is decoded once, off the main thread. The listener is the view camera as drawn each frame: your view, the
  death cam, the builder's free camera. All numbers are in `sounds.ron` `listener`:
  - left and right: the far ear is up to 12 dB quieter, 0.65 ms later and low-passed to 4.5 kHz (the head's
    shadow), at constant power;
  - behind you: 4 dB quieter and low-passed to 3.5 kHz; below you: low-passed to 8 kHz;
  - air: highs fade from 20 m (3 kHz at 200 m);
  - walls: four rays per sound through the level's bullet-blocking collision (to the sound, 0.7 m to each side
    and above). Fully blocked is 7 dB quieter and low-passed to 1 kHz. A playing sound checks again every 0.1 s.
- **Distance per sound class** (`sounds.ron` `falloff`; each spatial sound names its `class`). Each class is full
  volume up to `min_m`, then `rolloff_db` quieter per doubling, then fades to silence over the last quarter before
  `max_m`:

  | class | min_m | max_m | rolloff_db |
  |---|---|---|---|
  | gunshot | 10 | 320 | 3.5 |
  | launcher | 6 | 220 | 4.0 |
  | blast | 10 | 360 | 3.5 |
  | impact | 1 | 20 | 8.0 |
  | crack | 0.5 | 6 | 6.0 |
  | step | 3 | 26 | 4.5 |
  | movement | 2 | 32 | 5.0 |
  | gear_loop | 3 | 60 | 4.5 |
  | reload | 2 | 20 | 5.0 |
  | handling | 1 | 10 | 6.0 |
  | item | 1.5 | 15 | 6.0 |
  | throwable | 2 | 35 | 5.0 |
  | burst | 4 | 80 | 4.5 |

  A gunshot is -5.5 dB at 30 m, -12.5 dB at 120 m and -16 dB at 240 m. A running step is -10 dB at 15 m and gone
  by 26 m. Walking and crouching stay silent (`footsteps.silent_below_mps`, the design's "walk 2.6 m/s (silent)").
- **Gunshots:**
  - another player's shot is heard from their muzzle: 0.7 m ahead of their eye in their view
    (`muzzle_offset_m`);
  - from 45 m the gun's own distant tail fades in, at equal power, until only the tail plays from 130 m;
  - each tail is made from that gun's own shot by `tools/make_distant_tails.py`: highs off, three echoes, a low
    roll, as loud as the shot (`weapons/<gun>_tail_<n>.ogg`);
  - your own shots stay non-spatial and unchanged.
- **Bullets near you** (`sounds.ron` `bullets`):
  - a supersonic crack plays where another player's bullet passes within 2 m of your head, but not for one that
    hit you or stopped short of you;
  - an impact plays where one stops on the level near you;
  - both are kept at least 6 dB under the gunshot as you hear it, unless within 1 m of you;
  - the crack and the impacts are new placeholders (`tools/make_placeholder_sounds.py`);
  - `combat/damage_taken` is now 0.5 (was 0.8).
- **Unchanged:** your own sounds, hits, the announcer, menus and ambience stay non-spatial.
- Pinned by `sound::spatial` (`the_pan_follows_the_listener_orientation`,
  `the_voice_renders_level_time_and_filter`, `the_distance_curves_per_class`, `occlusion_on_and_off`) and `sound`
  (`remote_shots_play_a_spatial_gunshot_at_the_shooter`, `the_near_miss_crack_plays_only_within_its_radius`,
  `far_shots_fade_into_their_tail`, `the_listener_follows_the_view_camera`).

## 53. Rain's hands fit every gun; her hair and scarf swing; our own hands in first person (2026-10-11)
User, after section 51: "Can we make her ponytail and scarf swing?", "Can we place it on the right place for every
gun and stock?", "Also show hands in first person, please." Visual only; nothing new on the wire.
- **Hands on every gun** (`render/rain_ik.rs`): each assembled gun (held by another player or in our viewmodel) is
  measured once from its own nodes by the socket convention (art/WEAPON_MODULAR_SPEC.md): the grip is its origin,
  the support hand goes on `*_SOCKET_LeftHand` (an attached foregrip's or launcher's before the gun's own), the
  reload's hand on `*_SOCKET_Mag`, and the butt is the rear face of what hangs on `*_SOCKET_Stock` (its `*ButtPad`
  mesh when it has one). The coming Hornet, Bison, Heron and pistols need no code if they keep the names; a gun with
  no stock is held in the hand, the left hand cupping the right where it has no support socket.
- **Third person:** the gun points along the look with its butt against her right shoulder (`hold.pocket`), per stock
  length and tier. Her arms are short, so when her left hand cannot reach the support grip the gun slides back
  along its bore (at most `hold.max_slide_m`, 0.2 m). Two-bone IK then puts her right hand on the grip and her left
  hand on the support socket. Sprinting and reloading, the gun follows her animated hand as before; during a reload
  her left hand plays the reload instead of holding on.
- **Swing** (`render/rain_springs.rs`): her ponytail, the strand of hair by her face and her scarf's tail are damped
  springs (each bone's tip a point mass pulled to where the animation puts it, so it lags when her root accelerates
  or turns), kept within a cone of the animated direction and above her feet. Stepped at 120 Hz, so it behaves the
  same at any frame rate; a respawn restarts it at rest. A dead body's ponytail lies on the floor, not in it.
- **First-person arms** (`render/fp_arms.rs`, `characters/rain/rain_arms.glb`: her arms only, 9.6k triangles, wearing
  `rain.glb`'s material): they hang from two points below the view inside the viewmodel's lens squeeze (so they
  match the gun at any viewmodel FOV) and reach the viewmodel gun with the same IK, so they follow its hip and ADS
  poses, sway, kick, sprint pose, mag check, dry pulls and holster. The reload takes the left hand to the magazine,
  down out of view and back. They show only when the gun does: hidden through magnified optics (the scope view),
  with the gun holstered away, dead and in the editor. No body or legs. A shoulder too far for its hand moves toward
  it below the view instead of the arm stretching.
- Numbers: `player_anim.ron` `hold`, `springs`, `first_person`. Pinned by `render/rain_ik.rs` (two-bone IK, an arm
  of nodes reaching a frame, the butt, guns measured by their sockets), `render/rain.rs`
  (`her_hands_hold_a_measured_gun`, `the_seat_puts_the_butt_at_the_pocket`), `render/rain_springs.rs` (tips settle,
  stay in their cone and above the floor) and `render/fp_arms.rs` (the reload's hand path, shoulders reaching).

## 54. Round 5 attachments: families, tiers T1-T3 with points, a muzzle slot, no front shield (2026-10-11)
The contract is `design/systems/ROUND5_GUNS.md`. The user: "the current stats on the gun parts feel like low-end
gear; top gear should make the AR practically a laser", more parts per gun type ("some fit several guns but not
all"), and the front shield "makes no sense".
- **The front shield is gone:** `shield_front`, its category, its model row and its Loadout slot. Its slot is the
  new **MUZZLE** (optional; NONE is a bare muzzle). A saved loadout that still names the shield drops it.
- **Families** (`attachments.ron` `fits`): shared parts fit several guns, not all.
  - **Tube stocks** `stock_tube_t1/t2/t3` (shared by the guns with a tube receiver; today the Mako).
  - **Rail grips** `grip_t1/t2/t3` (shared). They replace the stub, angled and brace grips: `attachments.ron`
    `renamed` maps the old ids, so a saved loadout or preset opens with grip T1 / T2 / T3 (`GameData::attachment`
    follows it). They wear their own models (section 56).
  - **Muzzle:** a suppressor per caliber (`supp_556` Mako, `supp_338` Warden) and compensators per caliber
    (`comp_556_t1/t2/t3`, Mako). The Warden takes no compensator.
  - Gun-specific parts stay and are re-tiered: the Mako's LIGHT stock T2, PRECISION T3; the Warden's FOLDING T1.
  - The data check: every `fits` names a gun, a default fits its gun, tiers are 1-3, suppressors and chokes are
    muzzle parts, signature multipliers are sane, `renamed` leads from a retired id to a live part.
- **Tiers and points** (`rules.ron` `deathmatch_loadout`): `tier_points: [0, 1, 2]` (T1 free, T2 one, T3 two);
  `part_points` prices untiered parts (a suppressor: 1); every gun's default part stays free (checked). The points
  are a fifth part of the total, PARTS (`GearCost::parts`), next to armor, ammo, magazine and optic; every card and
  popover row shows them as before, the RESULT bar and the ESC menu split them out. The gun range prices no parts.
- **T3 is dramatic** (playtest-free numbers; tuned by the tests):

  | part | T1 | T2 | T3 |
  | --- | --- | --- | --- |
  | tube stock (climb) | −10 %, sway +4 % | −24 %, aim +3 %, move −1 % | −50 %, moving spread −10 %, aim +6 %, move −1.5 % |
  | rail grip (sweep) | −10 %, sprint-to-fire −8 %, sway +3 % | −24 %, sway −3 %, aim +3 % | −50 %, moving spread −15 %, aim +6 %, move −1 % |
  | compensator (both) | −5 % | −10 % / −12 %, aim +2 % | −20 %, aim +4 %, louder, a bigger flash |

  A full T3 Mako (T3 stock, grip and compensator) keeps 40 % of the climb and of the sweep (−60 %, inside the
  contract's −55 to −65 %), 23 % tighter on the move, for 17 % more aim time and 2.5 % less speed. Aimed, its whole
  30-round climb is under 5° and its sideways wander stays within a body's width (torso and arms) at 15 m: only
  the climb needs a pull. It costs 6 points: with a budget of 8 it fits NO HALO and AP II, T1 and AP I, or T2 and standard ammo, and
  never T3 or T4 armour with AP, nor T4 at all. LIGHT is now −20 % climb (was −22 %), PRECISION −45 % (was −40 %).
- **The popover shows every effect:** a new stat line PELLET SPREAD (`cone`, for the chokes); the suppressor's and
  the T3 compensator's effects are tags (marked NOT IN THE GAME YET until section 58 makes them real).
- **No muzzle icon yet:** the MUZZLE card wears the side rail's glyph until `icons.svg` gets `i-muzzle` (art).
- **Models:** every part has its model since the art landed (section 56: `weapon_models.ron`, `no_model` empty); the
  muzzle hotspot sits on `<PREFIX>_SOCKET_Muzzle`.
- Wire: `ModTotals::cone` (protocol 25, with section 57).
- Pinned by `gear` tests (`tiered_parts_pay_their_tier_and_a_full_t3_build_is_a_trade_off`,
  `families_fit_some_guns_and_the_shield_is_gone`), `data` (`t3_is_dramatic_and_every_tier_has_a_weight`,
  `stocks_lower_the_climb_and_grips_the_sweep`), `weapon` (`a_full_t3_mako_is_near_a_laser_at_mid_range`), the
  Loadout model, popover and text tests, and `design_sync` (the shield and the three grips are retired there).
- **Design follow-up (local session):** in `attachments_stats.slice.json` drop `shield_front` and the three grips,
  add the round 5 families; then delete `retired_round_5()` in `design_sync.rs`.

## 55. SKYSHOT: each player picks the Warden's optic; the LOADOUT button stops flickering (2026-10-11)
- **The user:** "flying scoutsman should allow you to choose a visor, and that's all in the loadout."
- **The pick:** a variant's own loadout may list slots players choose (`rules.ron` `fixed_loadout.choose`; SKYSHOT:
  `[optic]`). Everything else stays the variant's: the Warden, its stock and magazine, standard ammo, no halo, no
  throwables. A chosen slot must offer at least two parts (the data check).
  - **The Loadout screen** in SKYSHOT opens on the variant's Warden with the player's last optic for it (remembered
    with each gun's parts in `loadouts.ron`; the 6-12x until they pick). Only the optic card and hotspot open; the
    other slots show the variant's parts and stay shut; there are no other gun tabs, presets, points, armor or ammo
    rows, only a note "THE VARIANT'S OWN: NO HALO · STANDARD AMMO · NO THROWABLES". CONFIRM (or Esc, or each edit
    while dead) sends the pick; the player's own loadout and presets are left alone.
  - **The host** keeps the pick apart from the player's loadout (`ServerPlayer::variant_pick`) and takes from it only
    the chosen slots of the variant's gun (`VariantLoadout::attachments_with`): a pick for another gun or another
    slot changes nothing. In the lobby it is worn at once; in a match at the next spawn. No wire change.
  - LAUNCHERS chooses nothing, so it still has no Loadout screen.
- **The bug** ("in this mode the loadout button bugs in the menu"): in the lobby a variant's LOADOUT button had two
  owners. One system hid it every frame while `refresh` showed it again four times a second, so in SKYSHOT and
  LAUNCHERS it flickered and could be clicked into the full Loadout screen. Now one rule (`lobby_btn_shown`) decides
  every lobby button, and LOADOUT shows wherever the Loadout screen has something to pick
  (`RulesFile::loadout_screen`): Standard and SKYSHOT, not LAUNCHERS. The ESC menu dims LOADOUT in LAUNCHERS ("THE
  VARIANT'S OWN"), the death screen hides it there, and the screen itself refuses to open there.
- **Not yet:** the pick reaches the host when the player confirms it on the screen; a player who joins a SKYSHOT
  match carries the 6-12x until they open the screen once.
- Pinned by `data::skyshot_players_choose_the_optic_only`, `server::a_skyshot_pick_changes_only_the_optic`,
  `loadout::model::the_skyshot_draft_picks_the_optic_only`,
  `lobby::the_loadout_button_follows_the_variant_from_one_rule`, `esc_menu::loadout_follows_the_variant` and
  `death::the_loadout_button_follows_the_variant`.

## 56. The HX-9 Hornet SMG and the DM-4 Heron marksman rifle (2026-10-11)
The contract is `design/systems/ROUND5_GUNS.md` (the user: "a Vector-style SMG in our style" and "what else to
start out: a DMR"). Both are new rows in `weapons.ron`, offered on the Loadout screen; the Hornet takes the hidden
Skink's place (the Skink stays hidden, its data kept). Weapon indices are kept (the new guns are appended).
- **HX-9 Hornet** (`smg`, 9mm): 36 damage to 18 m, then a steep drop (18 at 26 m, 12 from 40 m), head x1.0;
  **1200 rpm** (the contract's ~1100: 1200 is the nearest rate on whole ticks at 60 and 120 Hz), 900 aimed;
  a 30-round magazine (`hornet_mag_30`, or `hornet_mag_45` for 1 point); the fastest aim in the game (0.10 s),
  0.09 s out of a sprint; tighter moving hip cones than the rifles (0.9 / 2.2 / 2.6 deg walking / jogging /
  sprinting). It kills at least as fast as the Mako at 5-10 m (aimed on a bare torso they tie at 0.2 s; through the
  default halo it wins), and takes at least 1.25x the Mako's time at 25 m and 1.5x at 40 m. RIP III never one-taps a
  bare head.
- **Its recoil** (`hornet_recoil_pattern`, fixed standing still): a short, gentle climb (0.4 deg a round easing to
  0.19), 5.6 deg over its first second (the Skink's 7.6), with a small fixed zigzag that never strays 0.3 deg from the
  column; from kick 16 it loops one full zigzag with no net drift.
- **DM-4 Heron** (`dmr`, a new weapon class, 5.56, neutral against halos like the Mako): semi-automatic, at most 300
  rpm (a shot every 0.2 s, hip or aimed); 62 damage to 35 m, 52 at 80 m, 46 from 120 m: **two bare-torso hits kill to
  about 40 m**, three past it and through the default halo; head x1.6 (one hit kills a bare head at any range and
  through a deathmatch T3 head arc, not through T4). A 10-round magazine (`heron_mag_20` for 1 point), 0.18 s aim.
- **Its recoil** (`heron_recoil_pattern`): a strong vertical kick on every shot (1.6 rising to 1.9 deg) with a fixed
  nudge that alternates right and left (net drift under 0.3 deg over ten shots); taps 0.2 s apart follow it, slower
  ones (0.45 s) are always the first kick. A slow tap lets half the uncompensated climb settle back; rapid fire never.
- **Parts:** the Hornet takes the red dot (its default), holo, projector and 1-3x; its own folded stock (default) and
  the tube stocks; the rail grips; laser and flashlight; `supp_9mm` and `comp_9mm_t1/t2/t3`. The Heron takes the rail
  optics, the 3x, the thermal and its own **4x DMR scope** (`optic_4x`, its default; id chosen here, the contract
  names none; its ADS sensitivity shares the thermal's row in `settings.ron`); its standard stock and a T2 cheek
  riser; the rail grips and the bipod; laser and flashlight; the 5.56 suppressor and compensators.
- **Look:** the art agent's models (revision 2, `assets/weapons/round5/NOTES.md`) in `weapon_models.ron`: the
  bases, the Hornet's 30 and 45-round magazines (the long one is `hornet_mag_45`, 45 rounds, after the art; it was
  sketched as a 50), the Heron's 10 and 20-round magazines and its two stocks, and every round 5 part: the shared tube
  stocks and rail grips T1-T3 (the grips no longer wear the old stub, angled and brace models), the suppressors,
  compensators, chokes and the 4x DMR scope (`scope: rifle`). The Hornet's own folded stock and the Bison's standard
  stock (both the plain pattern, free) wear the T1 and T2 tube stocks' models, as the art lines the guns up.
  `no_model` is empty. Moving nodes: the Hornet's bolt and charging handle and the Heron's bolt stay back on an empty
  magazine. Text-only weapon tabs (with five tabs the silhouettes go), shot shake rows in `feel.ron`.
- **Sound:** the art agent's H3 shots at its in-game balance (the Hornet 1.5 dB(A) under the Mako, the Heron 2.5
  over), distant tails remade from them by `tools/make_distant_tails.py`; after a reload from empty each works its
  charging handle (`sounds.ron` `charge`). The bolt-release sounds wait for a hold-open release in the code.
- Pinned by `weapon::the_dmr_and_smg_patterns_are_fixed_standing`, `balance` (`two_heron_body_shots_kill_a_bare_target_to_about_40_m`,
  `the_hornet_wins_close_and_fades_after_18_m`), `data` (the offered guns, the families), `gear` (fits) and the
  existing per-gun tests (fire intervals at 60 and 120 Hz, punch, recovery, sounds, feel).
- **Design follow-up (local session):** add the two guns to `weapons.slice.json` and their parts to
  `attachments_stats.slice.json` (the sync test compares the design's records by id, so new game records pass).

## 57. The BK-12 Bison pump shotgun: pellets claimed one by one, a pump, a tube loaded shell by shell (2026-10-11)
The contract is `design/systems/ROUND5_GUNS.md` ("12 gauge, 8 pellets in a cone, about 1.2 s per pump, a 6-shell
tube, reloaded shell by shell ..., lethal at 0-8 m, poor past 15 m"). A new row in `weapons.ron`, offered on the
Loadout screen (index 6; the indices of the other guns are kept).
- **Pellets** (`pellets: (count: 8, cone_deg: 2.6)`): every shot sends eight pellets around its own direction (the
  view with its spread on the move), laid out from the shot's seed (`weapon::pellet_dir`): pellet 0 near the middle
  (within a quarter of the cone), the other seven one per sector round a ring (0.55-1.0 of the cone), the ring turned
  by the seed. The shooter's client, the host and a bot all derive the same pattern (`weapon::shot_dirs`); no
  clumps, no holes, a new pattern per shot. Each pellet does the gun's damage at its own range: 25 to 8 m, 14 at
  13 m, 8 at 18 m, 5 from 26 m (head x1.25). Aimed at a bare torso one shot kills every time to 6 m and about half
  the time at 8 m, rarely at 10 m (about 100 damage), never at 15 m (about 25: a few pellets). The contract's 3.4 deg
  cone was 2.6 here: at 3.4 the ring missed the torso from 7 m on and 8 m almost never killed.
- **Chokes** scale the cone (`attachments.ron` `cone`, the popover's PELLET SPREAD): tight x0.7 (more pellets on
  target further out, aim +3 %), wide x1.35 (easy hits up close, sprint-to-fire -10 %). **Slugs** (`ammo.ron`
  `pellets: Some(1)`, `range_mult: 2.5`) are one heavy projectile instead: x4 / x4.6 a pellet's damage, the falloff
  stretched 2.5x (a slug at 25 m hits like pellets at 10 m); it flies straight along the shot (no cone). They were
  x1.8 / x2.1 of a bullet before (section 1).
- **Over the network:** the shooter's client sends ONE `ShotClaim` per shot and player hit, with the shot's own
  direction and `pellets: Vec<PelletHit>` (pellet number, zone, point; at most `MAX_PELLETS` 16, a full claim is
  under 200 bytes, one every 1.2 s). The host checks the direction like a bullet's, then each pellet where the
  shot's seed sends it from that direction (`hitbox::validate_pellets`): the client cannot steer a pellet, and a
  pellet the shot does not have, or one claimed before (in this claim or another: `FiredShot::claimed`, a bit per
  pellet) is refused. The same bitmask now refuses a bullet claimed twice (it could be before). The pellets that
  pass land one after another (`combat::resolve_pellets`: the first ones break an arc, the rest reach flesh) as ONE
  hit: one `HitConfirm` (with `pellets`: how many landed), one damage indicator, one line on the death recap. A bot's
  shot is claimed the same way (`server::bot_shot_claims`). `ShotFx` carries the other pellets' ends
  (`pellets: Vec<Vec3>`), so everyone draws all eight tracers and holes; one near-miss crack per shot (pellet
  0's). Protocol 25 (with section 54).
- **Hit markers** aggregate the pellets of a shot: one marker per player hit, a head marker if any pellet found the
  head, larger by `feel.ron` `hits.pellet_scale` (5 %) per pellet past the first.
- **The pump:** fire mode PUMP, one shot per pull, a whole `bolt_cycle_s` (1.2 s, whole ticks at 60 and 120 Hz)
  apart, aimed or not; the pump is worked `pump.delay_s` (0.3 s) after the shot (`WeaponEvents::pumped`, on the tick
  both the host and the prediction see), for its sound and animation.
- **The tube:** a tap of reload (or a pouch picked on the reload radial) opens the gate (0.35 s) and loads shells
  one by one (0.45 s each) from the pouches until the tube is full or the pouches are empty (`ReloadKind::Shell`,
  `WeaponEvents::shell_loaded`). A pull of the trigger with a shell in stops it; the shot goes off at once, or as
  soon as the pump is done (the pull is kept). An empty tube does not stop it. The HUD shows LOADING SHELLS / FIRE
  TO STOP with the shell's progress, never a count. The 8-shell tube (`bison_tube_8`) costs a point, aim +5 %,
  move -2 %.
- **Parts:** red dot (default) or holo; its own stock (default) and the tube stocks; the rail grips; laser and
  flashlight; `supp_12g` (section 58) and the two chokes; no compensator.
- **Sound:** `bk12_bison` in `sounds.ron`: the art agent's H3 shot (4 dB(A) over the Mako, its distant tail from
  `tools/make_distant_tails.py bison`), the pump at the simulation's own `pump.delay_s` (over before the next shot can
  go), `weapons/bison_shell_insert` per shell. Shot shake in `feel.ron`.
- **Look:** its model (revision 2: a real receiver) with the 6 and 8-shell tubes (one shell node per round in the
  window). New moving-node motions (`weapon_models.rs` `MoveWhen`): `pump` slides the pump and its bolt back 0.09 m
  when the simulation works the pump and forward after `hold_s`; `shell` swings the loading gate up while shells go
  in. The Under and LeftHand sockets ride the pump, so a grip (and the support hand) moves with it.
- Pinned by `weapon` (`the_bison_pumps_between_shots`, `the_tube_loads_shell_by_shell_and_the_trigger_stops_it`,
  `pellets_are_deterministic_and_fill_the_cone`, `the_chokes_and_the_slug_change_the_pattern`), `hitbox`
  (`pellet_claims_are_checked_pellet_by_pellet`), `combat::the_pellets_of_a_shot_land_as_one_hit`, `balance`
  (`the_bison_is_lethal_close_and_poor_past_15_m`), `server::a_bots_pellets_are_claimed_per_victim_and_pass_the_check`,
  `client::a_shotguns_pellets_make_one_claim_per_player`, the protocol roundtrips, the hit marker and sound tests.
- **Bots carry the round 5 guns** (`bots.ron` `guns`): BOT 1 the Mako, BOT 2 the Bison, BOT 3 the Hornet, BOT 4
  the Heron, BOT 5 the Warden, then round again, each on its default parts with the default loadout's halo and ammo
  (a variant's own gun still wins), from the first spawn. Each shoots only at heads within its gun's `range_m` (the
  Bison 12 m, the Hornet 30 m, the rifles 60 m, the bot's own range). A Bison bot's shot is claimed pellet by pellet
  like a player's. Pinned by `bot::bots_carry_the_guns_in_turn`, `server::bot_tests::bots_carry_their_guns_in_turn`
  and `server::bot_tests::a_bison_bot_kills_close_in_through_the_pellet_claims`.
- **Copy:** the slug's ammo row reads DAMAGE x4.00 / RANGE x2.50 (`loadout::text::ammo_deltas`).
- **Design follow-up (local session):** add the Bison and its parts to `weapons.slice.json` and
  `attachments_stats.slice.json`; the cone (2.6) and falloff differ from the contract's sketch as above.

## 58. The suppressor works: no flash, a quiet shot heard half as far, a dim tracer; muzzle flashes (2026-10-11)
The contract (`design/systems/ROUND5_GUNS.md`, "Suppressor"): no muzzle flash, quieter (about -12 dB, heard at half
the distance), a dimmer tracer, a slight cost; it never hides the hit sound or the kill feed. Visual and audio only:
nothing on the wire (everyone reads the shooter's parts from their replicated loadout, `ShotSignature`).
- **Muzzle flashes** (new, `render/muzzle_flash.rs`, `feel.ron` `muzzle_flash`): every shot flashes a hot star at
  the muzzle for 0.05 s with a short light (no shadows). Ours leaves the viewmodel's muzzle (none through a magnified
  scope, where the gun is hidden); another player's sits 0.75 m along their shot from their eye. Its size is the
  parts' `flash`: **none behind a suppressor**, x1.7 off a T3 compensator. One flash per shotgun shot.
- **Sound:** each gun names its suppressed shot (`sounds.ron` weapons `suppressed`): the art agent's H3 picks per
  calibre (`supp_556`, `supp_9mm`, `supp_12g`, `supp_338`), about 12 dB under the loud shot, in a new falloff class
  **`suppressed`: silent from 160 m, half a gunshot's 320 m**, with no distant tail. A T3 compensator plays the loud
  shot x1.3 (its `loudness`). `WeaponSounds::worn` picks the shot from the gun's parts, for our own shots and
  everyone else's. Hit sounds, the kill feed and other players' near-miss cracks are unchanged.
- **Tracer:** x0.3 (`tracer`): the streak and its smoke trail are drawn that much dimmer, for everyone.
- **Cost:** +4 % aim time and 1 point (`rules.ron` `part_points`), no damage cost.
- The popover's suppressor and T3 compensator effects are no longer marked NOT IN THE GAME YET.
- Pinned by `sound::a_suppressor_makes_a_quiet_shot_heard_half_as_far`, `render::tracer_fx::a_suppressed_tracer_is_dimmer`,
  `render::muzzle_flash::{a_flash_shrinks_dims_and_ends, flashes_come_and_go}`.
- **Art follow-up:** the flash leaves the gun's muzzle socket, not the end of a fitted compensator or choke
  (`ATT_<id>_SOCKET_Muzzle`, a few centimetres further out); the Mako's and the Warden's sockets sit on their
  built-in flash hider and brake (NOTES.md).

## 59. The thermal sight works: a cold world, hot bodies, smoke that hides less heat (2026-10-11)
The contract (`design/systems/ROUND5_GUNS.md`, "Thermal sight"): through the thermal optic the world renders a cold
monochrome (dark blue to grey) and living players and bots glow hot white to yellow; the halo and the smoke do not
block the heat read the way they block vision, and the code decides how smoke interacts. Visual only
(`render/thermal.rs`, `feel.ron` `thermal`); nothing on the wire.
- **When:** fully aimed through `optic_thermal` (the Warden's or the Heron's), exactly while its scope picture shows
  (`weapon_models::scoped`), and only while we live. It goes off the moment the sight comes down.
- **The world:** the view camera's colour grading: shadows and midtones lose their colour (saturation 0) and dim
  (gain 0.55) under a blue white balance (temperature -0.45); the highlights keep theirs. The video settings' exposure
  is left alone, and everything is put back when it ends.
- **Bodies:** every mesh under a player's `PlayerVisual` root wears one hot, unlit material (linear 6.0 / 5.2 / 2.6:
  white-yellow, glowing through the bloom), whatever the model is (Rain's body material or the stand-in capsule),
  keyed on the root and not on named meshes, so Rain's v2 model and any later one need nothing. The gun in their
  hands and a dead body show cold (near black). The halo's arcs keep their own look: they sit over the head and do not
  hide the body. Each mesh gets its own material back when the picture ends.
- **Smoke (decided here):** in the thermal picture a cloud shows at 20 % of its density, so the heat behind it reads
  through. Only the picture changes: smoke still blocks bots' sight (`ThrowWorld::sight_blocked`) and nothing about
  shots or claims changes, so a thermal user sees through smoke and can shoot what they see, at the price of the
  sight's +20 % aim time, sway and climb (section 54).
- The popover's HEAT VIEW tag is no longer NOT IN THE GAME YET, with a new tag: SMOKE HIDES LESS HEAT.
- Pinned by `render::thermal` (`the_thermal_picture_needs_the_thermal_sight_fully_aimed`,
  `the_world_goes_cold_and_comes_back`, `players_glow_hot_and_get_their_own_look_back`) and the popover tag test.
- **Not yet:** a hot barrel after firing, cooling bodies after death, a scope noise or a white-hot / black-hot toggle.

## 60. A peer-to-peer launcher keeps friends' installs up to date (2026-10-11)
User (DIRECTION_LOG 22): "a version to make builds and push them" for the user, and for friends "a version with
update that pulls it from mine or any other with the launcher open". New crate `crates/vetf_launcher` (exe
`shardline_launcher`, a small egui window); no game code changed. How to use it: `crates/vetf_launcher/README.md`.
- **One exe, two modes:** publisher only where `%APPDATA%\SHARDLINE\launcher\release_key` exists (created by
  Publish → Create release key; never in the repo, `.gitignore` blocks `release_key`). Start it from the repo with
  `game\Launcher - publisher.cmd`. Friends get `dist\SHARDLINE-Launcher.zip` once (Build friend launcher); after
  that the launcher updates the game and itself.
- **Trust:** the release public key and the publisher's endpoint id are built in from
  `crates/vetf_launcher/release/{release_pubkey,bootstrap_peers}` (written by the key step; commit them). A release
  is a manifest (version, notes, git commit, every file's BLAKE3 hash and size, minimum launcher version, the
  launcher exe) signed with ed25519. Launchers install only manifests that verify, check every file before the
  switch, and refuse older releases unless the player rolls back. Other launchers can pass data on but cannot forge
  a release.
- **Network:** iroh 1.3 like Host and Join, on its own ALPN `shardline/launcher/1`: pings swap status and known
  peers (peer exchange, plus a `peers.json` cache, so friends find each other while the publisher is offline);
  manifests and files (by hash, from an offset) come from any open launcher with the release, several at once.
- **Install:** `%LOCALAPPDATA%\SHARDLINE\versions\<version>\` = `SHARDLINE.exe` + `assets\` (the game finds
  `assets` next to its exe; PLAY also sets `VETF_ASSETS` and the working folder). A version is assembled in a
  staging folder and renamed into place; `current.json` switches atomically; the previous version stays for
  rollback. Only changed hashes are downloaded and interrupted downloads resume. Releases leave out `_*` folders,
  `test_props.ron`, `*.md` and source files, like `make_dist.cmd`, and refuse Git LFS pointer files.
- **UI:** while updating, progress, size, a smoothed speed (about 4 s), ETA, seeds (launchers with the whole
  release) and peers (launchers still downloading it); while sharing, upload speed and the session total; a
  per-launcher list with progress and the speed to and from each; the same counters in one status line.
- **Workspace:** the launcher is a member but not in `default-members`, so a bare `cargo build` / `cargo test`
  builds the game as before; use `-p vetf_launcher` or `--workspace`.
- Pinned by the crate's unit tests (signing and tampering, versions, delta, atomic switch, rollback, rate and ETA
  maths) and `tests/swarm.rs` (three launcher cores on localhost: A pulls from the publisher with a resumed and a
  delta download, the publisher goes offline, B installs from A; a peer with a corrupted file cannot get it
  installed). An opt-in internet test runs with `-- --ignored`.

## 61. Friends, a player profile and match history; WHO CAN JOIN gets Friends only (2026-10-11)
DIRECTION_LOG 22: a permanent player ID, friend codes, adding players from matches, online / in-lobby / in-match
status, one-click JOIN and INVITE ("no more pasted invite links"), reachable from the menu, the ESC menu and the lobby;
a local profile; match history per player. Code: `src/social/`. Protocol 26.
- **Profile:** the game makes an Iroh secret key on first launch (`identity.ron` in the config folder,
  `VETF_CONFIG_DIR` respected; a broken file is kept as `identity.ron.broken`). Its public key is the player ID; the
  **friend code** is `SLF-` and 54 Crockford base-32 characters (the 32 key bytes and a 10-bit check: case, dashes,
  spaces and the look-alikes O/0 and I/L/1 do not matter; a cut-off or mistyped code is refused). A code that carries
  the whole key cannot be much shorter (there is no server to look a short one up in), so screens show
  `SLF-7Q3M…K2PD` and COPY copies the whole code. The callsign stays in `profile.ron` (default `UNKNOWN`; the OS user
  name is never read).
- **Presence endpoint** (`social::service`): a second, always-on Iroh endpoint with the profile key, on its own ALPN
  `shardline/friends/1`; one small JSON request and answer per QUIC stream (`social::wire`), connections kept for
  reuse. Iroh proves who is asking, and the answer depends only on that (`wire::answer`):
  - friends get presence (name; menu, lobby or match with mode, map, players / seats), invites, and the way into our
    game;
  - strangers can only send a friend request; everything else gets `not_friends`;
  - blocked players get `not_friends`, and their requests look delivered but are dropped.

  Friends' games poll each other (`social.ron` `presence`): an online friend every 20 s; a silent one after 30 s,
  then doubling up to 5 min; ±20 % jitter. Opening FRIENDS asks again (at most every 8 s); a friend who asks us while
  we thought them offline is asked back at once. 100 friends at most.
- **Friend requests** (`social::book`, `friends.ron`): ADD FRIEND files an outgoing request and sends it (again, with
  the same backoff, until their game has it, so an offline friend gets it later). Their game shows a toast and keeps
  the request in FRIENDS: ACCEPT makes them a friend and sends our ACCEPT (again until it lands); DECLINE drops it
  without telling them; crossed requests make friends at once. REMOVE tells their game (best effort); a friend whose
  game answers `not_friends` shows as "not friends on their side". BLOCK takes them off every list.
- **JOIN** asks the friend's endpoint for the way in, with a fresh session key. It answers the session invite (or the
  LAN / direct address) its game was hosted or joined with, and our game joins by the existing path
  (`NetRequest::JoinFriend`; a client leaves its current game first; a host must stop hosting first). A host still
  preparing its invite answers `not_ready` and is asked again (every 2 s, 12 times). **INVITE** (from a game) pops up
  on an online friend's screen; its JOIN does the same.
- **WHO CAN JOIN = Friends only** (new, between Join code and LAN only): an internet session whose bridge only lets
  in the session keys a friend's JOIN announced (`iroh_transport::Gate`). Anyone else, even with the invite, is
  closed with "friends only" and told why. The invite is never shown (`invite::JoinInfo::FriendsOnly`).
- **Profile keys in matches** (protocol 25 -> 26): each client sends `ProfileHello { key }` as it connects; the host
  puts `PlayerKey` on its player, replicated to the match. Bots have none.
- **Match history** (`social::history`, `history.ron`, newest first, the last 200: `social.ron` `history`): when a
  team deathmatch or free-for-all ends, every player's game records the mode, map, end time, duration (the match
  clock), result (victory / defeat / draw; place of N in free-for-all), your K / D / A, and every other player with
  name, key, team and K / D / A, from the scoreboard it already has. Damage is not tracked by the match yet (shown as
  such). A match first seen already over (joined in the intermission) is not recorded.
- **Screens** (`social::ui`): COMMS (`Screen::Comms`: FRIENDS, HISTORY, PROFILE) opens with **F7** anywhere, from the
  main menu's new FRIENDS (with who is online) and HISTORY rows, and from a FRIENDS button the lobby and the ESC menu
  get when they open. Toasts (friend request: ACCEPT / DECLINE; invite: JOIN / DISMISS; news) show on the right edge
  over any screen for 8 s. Players of this match (or the last one) and of every history record can be added. The
  panels fill any parent node, so the spaceship hub's comms console can show the same ones.
- **Privacy:** only friends see what we are doing; our name and key go only to players we ask, accept or play with.
  The presence key is published to the n0 discovery service (as every session invite's key already is), never with
  the name. PROFILE > ONLINE off (and `VETF_FRIENDS=0`, and scripted runs) keeps the game off the friends network.
- Unchanged, and still the fallback: SL1 invites, JOIN GAME by invite or `ip:port`, LAN only and Direct IP.
- Pinned by `social::identity` (persistence, the code's round trip and refusals), `social::book` (request, accept,
  decline, crossed requests, block, limits, the file), `social::wire` (presence only answers friends; strangers and
  blocked players; the way in; message round trips), `social::presence` (backoff, join offers), `social::history`
  (records, place, limit, load and save), `social::service` (two local endpoints: request, accept, presence, a
  stranger refused, invite, a friends-only join through the gate), `iroh_transport`
  (`a_gated_host_only_admits_listed_keys`), `invite` (`a_friends_only_host_shows_no_invite`) and `vetf_net`
  (`profile_keys_roundtrip`).

## 62. Smoke is a low, fluffy dome on the ground; fire follows the ground (2026-10-11)
- **The user (playtest of section 47):** "smokes don't look fluffy still, and they should be down on the ground,
  not an orb floating above it". Their screenshot showed a mint blob with its bottom about 1.5 m over the grass,
  made of big flat discs with hard round edges, stacked like coins.
- **Why it floated:** the ground lookup was not the problem. A smoke's ground point comes from the same traces that
  clip the height-field terrain. A new test throws 40 smokes and molotovs over rolling terrain, and every cloud's
  base lands within 0.2 m of the terrain under the canister. The cloud was an orb: an ellipsoid that touched the
  ground at one point, with few puffs low down. Grass and the soft depth fade hid its thin bottom, and its puffs
  were painted discs with dark rims.
- **The shape (supersedes section 47's ellipsoid):** the cloud is half an ellipsoid standing on its ground point.
  It is `radius_m` 7.5 m across at the ground and `height_m` 3.5 m tall (it was 4.5 by 4.4 m). It creeps out along
  the ground over `grow_s` (2 s), rises more slowly over `rise_s` (4 s), so a young cloud is a low blanket, then
  holds and thins as before. It reaches `skirt_m` (1.5 m) below its base for lower ground around it. The
  simulation's sight blocker (`Smoke::clip`: bots, markers, bullet tunnels) and dousing use the same dome, so what
  hides you is still what you see.
- **On the ground:** each puff rests on the ground under its own place, found by a ray down per puff when the cloud
  appears (brushes and terrain alike, kept within the skirt below and a quarter of the height above). Puffs fade out
  over the last `ground_fade_m` (0.4 m) above that ground, so no hard line shows where the cloud meets it, with or
  without a depth prepass. The molotov's flames, embers and burning ground follow the ground under each card the
  same way (within 0.6 m), so a fire on a slope lies on it.
- **Fluffy:** the shader draws each puff procedurally, with no painted disc. It has a soft round falloff, its edge
  broken by 3-octave value noise that turns slowly (`spin`) and drifts. It is lit as a ball: its sun side is
  lighter, and its far side (`self_shadow`), underside (`under_shade`) and rim (`rim_dark` 0.8, softer than
  before) are darker. The cloud is lit too: light wraps over the dome, light shows through toward the sun, and
  level shadow is baked per puff. The puffs sit on a Halton sequence: evenly spread, with no clumps or holes. Most
  of them are low (`base_bias`), so the cloud is thickest at its base. They get smaller and thinner toward the top
  and rim (`top_thin`, `rim_thin`), which makes a ragged, lumpy silhouette. Each puff breathes a little and circles
  its place. Team and neutral tints go 45 % toward smoke grey-white (`desaturate`).
- **Cost:** 150, 190, 230 or 270 puffs (LOW to ULTRA), 1.2 to 2.1 m, smaller up top and at the rim. Their total area
  stays under the old 104 puffs of 3.6 m (the data test bounds it at about 1,000 m² against 1,350). Each fragment
  now runs 12 hashes plus about 60 ALU operations instead of one texture sample. That is about two to three times the
  old per-pixel cost on a similar overdraw, which matters mostly when the screen is full of smoke. Puffs at the
  camera still vanish. A cloud's creation casts two rays per puff, once.
- New numbers: `throwables.ron` `smoke` (`skirt_m`, `rise_s`; `radius_m` and `height_m` re-meant) and
  `throwable_fx.ron` `smoke` (`base_bias`, `top_thin`, `rim_thin`, `noise_scale`, `edge_noise`, `self_shadow`,
  `under_shade`, `ground_fade_m`, `desaturate`). A 40 mm blast's smoke is a small dome too, with no ground fade
  because it may burst in the air. Nothing changes on the wire.
- Pinned by `vetf_sim::throwable` (`the_blocker_is_a_low_dome_on_the_ground`,
  `smoke_and_fire_start_on_height_field_terrain`, the updated sight and douse tests) and `render::throw_fx`
  (`puffs_fill_the_cloud`, `the_puffs_follow_the_ground_under_them`,
  `the_cloud_sits_on_the_ground_and_matches_its_sight_blocking`, the fire-on-a-slope check, the uniform's new
  lanes and the shader compile check).

## 63. Weapon slots: PRIMARY, PRIMARY 2 and a SIDEARM; the HC-50 Mastiff and the FP-57 Wren (2026-10-11)
User: "do a deagle and five seven one", and "in the extraction shooter you can have 2 main weapons". Original designs
(`assets/weapons/round5/NOTES.md`). Protocol 27.
- **Slots** (`vetf_sim::weapon::WeaponSlot`): PRIMARY (the loadout's `weapon`), PRIMARY 2 and SIDEARM. Which a mode
  carries is data (`rules.ron` `weapon_slots`): team deathmatch and free-for-all a PRIMARY and a SIDEARM; the gun
  range and the coming extraction mode all three. A sidearm is `slot: sidearm` in `weapons.ron` (only pistols go there,
  and pistols go nowhere else); an extra gun carries the slot's magazines (`sidearm_mags` 3, `primary2_mags` 4), all
  with the loadout's ammo where it can load it (else standard). The extra guns' priced parts count against the points
  like the PRIMARY's; the guns themselves and their ammo are free (`gear::arms_cost`).
- **Swapping** (predicted, `WeaponState`): 1 / 2 / 3 draw PRIMARY / PRIMARY 2 / SIDEARM, the mouse wheel (up) cycles the
  carried slots (aimed through a variable scope it zooms instead), the weapon wheel picks one (section 64). A swap is
  the held gun's `holster_s`, then the new gun's `equip_s` (both per gun in `weapons.ron`; the sidearms 0.25 / 0.35 and
  0.2 / 0.3 s, the rifles 0.3-0.55 s to put away). No shot, reload or mag check mid-swap; a swap cancels a reload; a
  second pick mid-swap retargets it, and picking the gun being put away brings it back up. Each gun keeps its own
  rounds per magazine, loaded magazine, fire mode and laser while stowed, so ammo and the mag check stay per gun. Shots
  carry their slot, so the host claims and caps damage with the gun that fired. Picking a slot puts a selected
  throwable away. The held gun sets the move speed.
- **HC-50 Mastiff** (hand cannon): 78 damage to 20 m (60 at 40 m, 48 from 60 m), head x1.8, a shot every 0.4 s, a hard
  5.5 deg kick, 7 rounds (9 extended, 1 point). **FP-57 Wren** (pistol): 28 to 15 m (20 at 30 m, 16 from 45 m), head
  x1.6, a shot every 0.133 s, a small kick, 20 rounds (30 extended, 1 point). Parts: the pistol dot (optic; the optic
  slot may stay empty: `optional_parts`, iron sights), a suppressor per calibre (`supp_50`, `supp_57`, 1 point), the
  laser and the flashlight. Feel, shot and suppressed sounds, slide and hammer motion (`MoveWhen::Cycle`, `Cocked`),
  Rain's hand placement and the models are data (`feel.ron`, `sounds.ron`, `weapon_models.ron`).
- **Loadout screen:** PRIMARY / PRIMARY 2 / SIDEARM chips left of the gun tabs pick the slot being edited; the tabs show
  that slot's guns (and NONE for the extra slots), and the attachment cards, the 3D preview and the stats follow it.
  The magazines and ammo stay the PRIMARY's. The draft carries the extra guns into the loadout it sends and saves.
  A loadout saved before slots gets the default sidearm (`rules.ron` `default_loadout.sidearm`, the Wren).
- **HUD:** a swap shows the slot and the gun coming out (`SIDEARM  /  FP-57 WREN`) with its progress. Still no
  exact ammo counter (the MAG CHECK: EXACT setting, DIRECTION_LOG 18, applies to the gun in hand).
- **Bots** carry a sidearm (`bots.ron`: the Wren; the Mastiff with the Bison and the Warden) and draw it when the
  rifle runs dry with a target within `sidearm_range_m` (25 m), then go back to the rifle once the target is lost.
- On the wire (26 -> 27): `InputFrame` `slot`, `WeaponState` `slot` / `last_slot` / `stowed` / `Holstering`, `Shot`
  `slot`, `LoadoutChoice` `primary2` / `sidearm` (`GunChoice`; old saves default to the Wren), `Loadout` extra guns.
- Pinned by `vetf_sim::player::slot_tests` (modes and slots, holster then draw, no shot mid-swap, per-gun ammo and mag
  check, a swap cancelling a reload, wheel cycling, move speed), `bot::a_bot_draws_its_sidearm_when_the_rifle_runs_dry`,
  `loadout::model::{the_extra_slots_edit_their_own_guns, the_deathmatch_points_count_the_sidearms_parts}`,
  `loadout::focus::the_sidearm_row_has_the_pistols_and_none`, `server` loadout tests and `vetf_net`
  (`weapon_slots_knives_and_doors_roundtrip`, `old_loadouts_get_the_default_sidearm_and_modes_keep_their_slots`).
- **Not yet:** the pistols' distant shot tails, a third-person holster (the stowed gun is not drawn on the body).

## 64. One button per wheel: throwables on 4, weapons on Q (2026-10-11)
User: "lets also make the way you select nade be 1 button like the heal, same for how you switch weapon".
- **One shared wheel** (`radial::Wheel`): hold the key past the Gameplay tab's radial hold time and the ring opens;
  steer with the mouse; release to pick (or, with CLICK pick, Fire picks and Aim closes). A tap (released sooner) is
  the quick default. Esc, death and another ring opening close it.
- **Throwable wheel** (`ThrowWheel`, 4): smoke, molotov, frag grenade and the knife (section 65), the kinds you
  carry. A tap throws the last kind picked at `quick_charge` (`throwables.ron`). The old per-kind keys stay bindable
  (`ThrowSmoke` / `ThrowMolotov` / `ThrowGrenade` / `ThrowKnife`), unbound by default. While the reload radial is open,
  its 1-6 still pick a magazine.
- **Weapon wheel** (`WeaponWheel`, Q): PRIMARY, PRIMARY 2, SIDEARM (the slots you carry) and the knife. A tap swaps to
  the last weapon. Keys 1 / 2 / 3 and the mouse wheel still draw directly (section 63).
- **Settings** (version 2, `settings::model::migrate_v2`): Q (was Ability 1, parked) opens the weapon wheel; 1-3
  draw the slots (Melee left 3, unbound for now); 4 is the throwable wheel. An older file is moved over once; a key
  the player had bound elsewhere is left alone. Every new action is in the KEYBINDS table and can be rebound.
- On the wire: `InputFrame` `throw_pick` (a kind, or a quick throw).
- Pinned by `radial::{a_wheel_taps_or_opens_and_picks_on_the_release, the_wheels_options_and_their_taps}`,
  `client::the_number_keys_draw_weapons_and_4_is_the_throwable_wheel_unless_a_ring_has_them`,
  `throwable::knife_tests::a_quick_pick_throws_a_grenade_at_the_quick_charge` and the settings migration and table
  tests.

## 65. A throwing knife you throw, slash with and pick up again (2026-10-11)
User: "also a knife you can throw and pick up". Host-authoritative; numbers in `throwables.ron` `knife`.
- **In hand** (a throwable kind, `ThrowKind::Knife`): from the throwable wheel or the weapon wheel. LMB throws on the
  press (no charge) after a 0.15 s windup; RMB slashes (0.45 s, landing at 0.15 s on the first enemy within 2.2 m of
  the eye, on the view or 12 deg either side: 60 head, 50 torso, 40 limbs). Esc puts it away.
- **Flight:** straight along the view, lifted 2 deg, 26 m/s, light gravity (6 m/s²), spinning end over end at 2.5
  turns a second. The same trace as the grenades (`trace_throwable`), so it clips the world and doors.
- **Hits:** the first living body it meets (not its thrower; teammates take nothing) takes 88 head, 65 torso, 45 limbs
  on the zone at the height it struck (`hitbox::zone_at_height`), through that zone's halo arc first, then health (the
  grenade path, `DeathCause::Knife`, KNIFE in the kill feed). A bare head dies; a T3 / T4 head arc keeps its wearer
  alive; a bare torso takes two. It then drops.
- **Lying and picking up:** where it comes to rest the host lays a `WorldPickup` (section 66): anyone walks over it or
  presses F on it to take it, up to `carry_max` 2; first come, first served. It lies 120 s (`interact.ron`). Team
  deathmatch, free-for-all and the gun range give two (`rules.ron` `throwables`, `range_throwables`).
- **Look and sound:** the knife models (`models/weapons/knife`, poses in `throwable_fx.ron`) in the hand, in flight
  and lying; throw and hit sounds
  (`knife_throw_*`, `knife_hit_*`); the slash plays the throw's whoosh quieter until it has a sound of its own.
- On the wire: `ThrowKit` `knife`, `ThrowNews::KnifeHit`, `DeathCause::Knife`, `WorldPickup`.
- Pinned by `vetf_sim::throwable::knife_tests` (fast flat flight and landing, one body hit then the drop, bare-head kill
  and two to a bare torso, throw on press and slash, a slash meeting what is in reach) and
  `interact::tests::pickups_are_first_come_first_served`.
- **Not yet:** the knife in third-person hands, sticking in walls, lag compensation for the knife and the slash (the
  host checks against present positions).

## 66. F to interact: doors that swing, things you pick up (2026-10-11)
A generic, host-validated interaction: `vetf_sim::interact` holds the rules, `src/interact.rs` the host and the
clients. Numbers: `interact.ron`.
- **What F reaches:** a door piece on the view ray within `reach_m` (2.2 m) of the eye, or a pick-up within that reach
  and `aim_cone_deg` (25 deg) of the view, whichever is nearer. The HUD prompt ("F  Open door", "F  Close door",
  "F  Pick up knife") comes from the same function the host acts on. F does nothing while on a zipline.
- **Doors:** the collision pieces under an `OPEN_DOOR_*` pivot of a placed prop (site office, portable toilets, sheds,
  greenhouses, gates; not containers) on Showhome v3, turned about the vertical through the pivot (read from the prop
  GLB's node matrix). A door starts as authored (often ajar); F swings it to its far limit, or shut if it is more than
  half open, at 260 deg/s. It stops where its next pose would cut into a player. Its pieces block players, bullets and
  throwables in whatever pose it is in (`CollisionWorld` movers, shared by the host and its own client). The host
  replicates one `LevelDoor` per door; every client poses the collision and turns the drawn leaf from it, so
  prediction moves against the doors where the host has them.
- **Pick-ups:** `WorldPickup` (`GroundItem`): the thrown knife now, loot later. Walking over one (0.7 m across, 1 m up
  or down) or F takes it if there is room; F presses go first in arrival order, then walkers, so of two players on the
  same tick the first gets it. At most 64 lie at once (the oldest goes).
- On the wire: `WorldPickup`, `LevelDoor`, the INTERACT button (already in `Buttons`).
- Pinned by `vetf_sim::interact::tests` (numbers, hinge rotation, the door state machine and its stop for a player,
  door collision for players and bullets, F reaching the nearer target, first come first served, ageing out).
- **Not yet:** door sounds, doors on the other maps (only placed props with `OPEN_DOOR_*` pivots have them), loot.

## 67. A proper flame pass: painted molotov fire, embers, smoke wisps and a burnt mark (2026-10-11)
- **The user:** "the flames look kind of bad still". The fire was the old placeholder: additive atlas teardrops
  over flat glowing blobs. It is now stylized, painted fire in the game's style (`render/throw_fx.rs`,
  `throwables.wgsl`, `throwable_fx.ron` `fire`), all drawn in the shader. The card atlas is gone.
- **Flames:** layered flame tongues spread evenly over the burning disc. They are tall and wide in the middle, low
  and licking at the edge, and each is 0.7 to 1.3 times as tall as the next.
  - **Shape:** each tongue turns to the camera. Its noise climbs it, swaying it and breaking its tip into licks.
    Its foot is wide enough to merge with its neighbours and sinks a little into the ground, so the flames read as
    one fire, not a row of candles.
  - **Colour:** crisp painted bands run from a small white-yellow core, low in the middle, through yellow and
    orange to a deep red rim (`bands`). The flames blend premultiplied, so they cover what is behind them and the
    core still glows and blooms.
- **Over the burn** (`fire_intensity`): the flames catch small and flare up to 1.35 times their size by about
  0.5 s. They settle by 1.5 s, sag to 0.85 and die down to 0.3 over the last 1.6 s. The flicker rides on top.
- **Embers:** they rise and burn out, and 30 % of them ride the wind farther and longer. The wind (`wind`, about
  0.9 m/s) also drifts the smoke and leans the flames a little.
- **Smoke:** a few thin, dark smoke wisps (the smoke's own puff, small and dark) rise 3.5 m from just over the
  flames, growing and thinning out.
- **Scorch:** under the fire is a ragged char with glowing cracks and embers. It lies on the ground, tilted with
  it, and spreads with the fire. After the fire its glow cools over 4 s, and the burnt mark stays 20 s, then fades
  over 6 s. It has its own entity, drawn just before the flames, and at most 8 marks show at once.
- **Light:** the warm point light (no shadows) now follows the burn's size, with a three-frequency flicker.
- **Heat haze:** skipped. It needs a screen-copy pass we do not have, and the fire reads without it.
- **What burns is what shows:** the molotov gets `follow_m` (0.6 m, in `throwables.ron`).
  - **Gameplay:** feet burn within the radius, from `follow_m` below the burst point to `height_m` (1.2 m) above it
    (`Fire::burns`, which allowed 0.5 m below before).
  - **Look:** every flame, ember, wisp and scorch card sits on the ground under its own place in that same range
    (`fire_ground`, a ray per card). There is no fire off a drop or inside a wall, and there is fire down a small
    step and on a low ledge, exactly where feet burn there.
- **The 40 mm blast's fireball:** it uses the same painted flames, in its own hotter tint.
- **Cost:** 36 to 72 flame cards, 14 to 36 embers, 4 to 10 wisps and about 50 scorch cards per fire. Each flame
  fragment runs 2 noise lookups (about 16 hashes), each scorch fragment 3 (about 28). That is small next to a
  smoke cloud.
- Pinned by `render::throw_fx` (`flames_stand_on_the_fire_and_embers_rise_from_it`, `what_burns_is_what_shows`
  with a level of a drop, a step, a ledge and a wall, `the_flames_flare_up_settle_and_die_down` for the curve, the
  scorch's timeline and the uniform's fire lanes, and the shader compile check) and `vetf_sim::throwable`
  (`fire_spreads_and_burns_out`: down the slope it follows, not off a drop, on a low ledge).

## 68. Hands that hold: grip poses per gun and grip, fuller wrists with cuffs, no wrung wrists (2026-10-11)
User playtest: "hand placement is also kind of bad and the wrist is skinny" (a Mako with the UGL-40 and a holo, at
the hip). The left hand hung open under the UGL, the right was a flat splayed paddle off the trigger, the wrists and
forearms were thin and the skin flat. Visual only; nothing new on the wire.
- **Grip kinds** (`player_anim.ron` `hands`, `render/rain_ik.rs`), shared by first and third person.
  - Right hand, by the gun's prefix: `rifle_raked` (Mako), `rifle_forward` (Warden), `rifle` (Hornet, Bison, Heron and
    any new rifle), `pistol` (the Mastiff and the Wren, section 63).
  - Support hand, by the name of the deepest `*_SOCKET_LeftHand`: `handguard`, `vertical` (grips t1-t3), `angled`,
    `ugl`, `pump` (the Bison, following its pump as it moves), `pistol_cup` (the left hand cupping the right on a
    sidearm).
  - Each kind gives the hand socket's place from the gun socket (`offset`, `turn`) and a finger pose: per-joint curls,
    thumb opposition, palm cup, spread. The poses are computed from the rest pose of any rig with UE5 finger names.
  - The right hand: its web behind the grip's top, its fingers round the front strap, the index on the trigger, the
    thumb over the top.
  - The support hand: cradles a handguard or pump from the left and below (so its fingertips stay out of the sight
    picture when aimed) and wraps a foregrip or the launcher's grip.
  - A new gun or grip needs one rule and one entry, no code.
- **Wrists that do not wring** (`ArmRoll`). The IK turned each bone by the shortest arc, so all of the hand's turn
  about the forearm (up to 167 degrees on the hip pose) landed on the wrist and pinched it thin. Now:
  - the elbow is a hinge across the arm's bend;
  - the wrist's twist is spread along the forearm (`hands.forearm_twist`: 0.3 on the forearm, 0.7 on its twist bone,
    the rest at the wrist);
  - it is kept continuous from frame to frame (a palm-up hold passes half a turn as the gun comes up).
- **Fuller arms** (`characters/rain/rain_arms.glb`, first person only; the third-person Rain stays unedited).
  - Forearms and wrists scaled out about the forearm: wrist radius 20 to 25 mm, mid-forearm 27 to 31 mm.
  - A knit cuff on each wrist, charcoal with a teal stripe.
  - Own 2048 maps: warmer knuckles and fingertips, paler palms, AO in the creases, a normal map with skin grain.
  - The arms wear their own material, not `rain.glb`'s. 10.4k triangles.
- **Review without running the game:** `assets/characters/rain/render_fp_hands.py` poses the arms in Blender with the
  same data and maths for every modelled gun (the sidearms too) and every underbarrel part that fits it, at the hip
  and aimed. Sheets are in `assets/characters/rain/renders/fp_hands_*.jpg`.
- Pinned by:
  - `render/rain_ik.rs`:
    - `every_gun_and_grip_has_hands_on_its_sockets`: all 22 gun and grip combinations are assembled from their GLBs
      and measured; each hand has a kind with a pose; the support socket resolves under the bore, ahead of the grip
      on a long gun (the Bison's on its pump) and by the grip on a sidearm;
    - `the_hand_data_is_whole`;
    - `her_fingers_close_toward_the_palm` (on the real arms GLB);
    - `a_rolled_arm_hinges_its_elbow_and_shares_the_twist`;
    - `the_wrist_twist_goes_on_past_half_a_turn`;
  - `render/fp_arms.rs`: `the_arms_have_their_own_maps`.

## 69. Bullet penetration by material (2026-10-11)
User (DIRECTION_LOG 18 and 21): glass, fences and thin bushes let bullets through; interior drywall too, with a big
damage loss; walls, concrete, house outer walls and vehicles stay solid; AP loses less; guns stay hitscan. The material
ids are `art/briefs/MAP_MATERIALS_SPEC.md`'s. Numbers: `assets/data/penetration.ron` (that spec names the file
`materials.ron`; it is `penetration.ron` here). Rules in `vetf_sim::penetration`.
- **Materials.** Every collision brush has a `phys` material:
  - Showhome v3 volumes, props and doors carry their authored one;
  - extraction trees: trunks `wood_thick`, canopies their `canopy_phys`;
  - maps built in code fall back to their look: glass, hedges, fences, water and metal are what they look like, and
    everything else stops bullets as before.
- **Each material** has a cost to break its surface (`surface`), a cost per metre inside it (`per_m`) and the share of
  the damage it lets through (`exit_mult`, plus `loss_per_m`).

  | material | standard 5.56 gets through | damage kept |
  | --- | --- | --- |
  | glass, fabric | anything | 95 %, 97 % |
  | wood_thin (fence boards, doors, sheds) | about 19 cm (a 9 mm about 11 cm) | 85 % |
  | wood_thick (posts, beams) | about 15 cm | 70 % |
  | sheet_metal | about 1.5 cm (a car's cabin is a thick volume: it stops) | 75 % |
  | drywall (interior walls) | one 12 cm wall at any angle, not two | 60 % |
  | foliage_thin / foliage_dense | about 70 cm / 33 cm of leaves | 95 % / 85 %, less per metre |
  | plastic, water | about 8 cm, about 55 cm | 90 %, 60 % |
  | concrete, brick, cladding, metal_heavy, the ground (soil, grass, gravel, sand, asphalt, paving) | never, any round | - |

  The show homes' outer walls are printed concrete, so they stop everything.
- **Rounds.** A bullet's power is its calibre's times its ammo tier's `power_mult`:
  - calibres: .338 20, .50 14, 5.56 11, 5.7 9, 9 mm 7, 12 gauge pellet 3.5;
  - the guns: the Warden .338, the Mastiff .50, the Mako and the Heron 5.56, the Wren 5.7, the Hornet and the Skink
    9 mm, the Bison 12 gauge; the GL-6 fires grenades, not bullets;
  - ammo: AP I / II / III x1.3 / 1.5 / 1.7 power, and each surface takes 80 / 65 / 50 % of its usual damage loss;
    RIP x0.6 power, x1.3 loss; Shrapnel x0.5, x1.5; Slug I / II x2.5 / 2.8 power, x0.8 / 0.75 loss.
  - So interior drywall stops pellets but not a slug, the 9 mm passes one wall straight on, AP 5.56 or the .338 two.
- **The trace.** A shot flies on while it can pay. The thickness is measured along the ray, entry to exit, so a
  slanted shot pays more. Volumes that touch or overlap along the ray (within `join_gap_m`, 1 cm) are one surface,
  and where pieces overlap the hardest one counts. The bullet stops:
  - at a stopping material (at its face);
  - inside a material where its power runs out;
  - at the 4th surface: a bullet crosses at most `max_surfaces` 3 (the brief's number; the art spec says two).

  The damage multiplies by each surface's share. The halo is not a surface and keeps its own rules.
- **Network.**
  - The shooter's client traces each bullet and each Bison pellet with its round, and claims a body anywhere before
    the bullet stopped.
  - Each fired shot keeps its round on the host (`FiredShot::round`). The host re-traces every claim, pellet by
    pellet, with the same rules and collision up to the claimed point. Through what the round can pay for, the claim
    lands with the walls' share of the damage (`Verdict::Hit` `wall_mult`, `walls`; `PelletLanded::wall_mult`).
    Against concrete or too much material it is refused (`Reject::Blocked`).
  - `claim_slack_m` (5 cm) absorbs float noise between the two traces. Lag compensation is unchanged.
  - Bots' shots are claimed the same way.
  - Claims are unchanged on the wire. The kill feed line gains `through` (protocol 28).
- **Feedback.**
  - Tracers continue through what the shot passed.
  - Every client draws an entry and an exit hole for each surface a shot went through, from the shot's two ends
    alone (`PenetrationFile::marks`, `client::shot_marks`), plus the usual hole where it stopped. The exit hole is an
    ordinary impact on the far face, so it throws the surface's debris puff there.
  - Hit markers are unchanged.
  - A kill by a shot that came through a wall is tagged THROUGH WALL in the kill feed (HEADSHOT THROUGH WALL with a
    head hit).
- **Bots.** The enemy a bot is on stays its target behind cover its bullets go through, so it keeps shooting through
  an interior wall or a fence. It never does through concrete, and never picks up a new target through a wall
  (`bot::pick_target_through`).
- Pinned by:
  - `vetf_sim::penetration::tests`: every material passes or stops with its share; AP and the calibres; the thickness
    along the ray; the 3-surface cap; joined pieces and the hardest material; a shorter trace for a body inside a
    bush; the look fallback; marks; indexed worlds and doors trace the same; the table's loading and checks;
  - `maps::showhome_v3::tests::interior_walls_let_a_rifle_through_and_outer_walls_and_cars_stop_it` (the real map);
  - `hitbox::tests::a_claim_through_a_wall_is_re_traced_with_the_shots_round` (a forged claim through concrete is
    refused) and `pellets_are_re_traced_through_walls_one_by_one` (the Bison);
  - `combat::tests::a_hit_through_a_wall_does_the_share_the_wall_left`;
  - `server::shot_tests::a_bots_shot_through_an_interior_wall_is_claimed_and_lands_with_the_walls_share`;
  - `bot::tests::a_bot_keeps_shooting_its_target_through_thin_cover`;
  - `hud::tests::a_kill_through_a_wall_is_tagged`, the protocol roundtrips.
- **Not yet:**
  - see-through holes in glass and thin materials;
  - exit holes on doors (decals find faces on static brushes only);
  - a distinct exit-hole decal (it uses the surface's normal hole);
  - wallbang sounds;
  - the extraction mode's own numbers.
- **Design follow-up (local session):** add the penetration table to `design/systems`, and drop "a bullet crosses at
  most two volumes" from `MAP_MATERIALS_SPEC.md` or move this cap back to 2.

## 70. A minimap: map pictures drawn from map data, a turning HUD minimap, the full map on M, gunfire pings (2026-10-11)
User: "would like a minimap in the HUD, can be stylized". `vetf_sim::minimap` holds the data, the maths, the rules and
the renderer; `src/minimap.rs` the HUD. Numbers: `minimap.ron` (look, zoom, sizes, colours, the image style) and
`rules.ron` `minimap` (what each mode shows).
- **Pictures from map data, not drawn by hand:** `cd game && cargo run -p vetf_sim --example make_minimaps --release`
  draws every hostable map and writes `assets/maps/<map>/minimap.png` with its bounds file `minimap.ron` (the world
  rectangle, the playable area, the place names). Showhome v3's core and full variants share `maps/showhome_v3/`
  (`minimap`, `minimap_full`). The sources: every brush's footprint and the height of its top (all maps), the
  extraction terrain (heights and land cover), and the extraction layout (`design/maps/extraction/data/`: tracks and
  place names). The look: flat palette colours on the HUD's dark panel; buildings the lightest thing on the map
  (lighter the taller, roofs shaded by their slope, a soft outline, a drop shadow to the south-east); roads with an edge
  line; water with a bank line; hedges, canopies and forests merged into vegetation masses; hill shading, contour lines
  and an elevation tint on the terrain; a line where the ground steps (berms); a badge at each place; everything outside
  the playable area dimmed behind a dashed line. A structure's height counts from the local ground level (the median
  ground height over 8 m cells), so a deck over a basement reads as ground, not as a building. The generator also
  writes the marker icons (`assets/ui/minimap/`).
- **A map with no cached picture** (one added since) gets one drawn from its collision when the match starts
  (plainer: 2x supersampling, no place names), and the log names the command to run. A new map goes into the
  generator's `MAPS` list; any map `vetf_sim::maps::by_name` builds is drawn from its brushes as it is.
- **The HUD minimap:** top left (the HUD mockup's free corner), 232 px, a rounded square that fades into the panel
  colour with a thin rim, scaled and placed with the HUD (HUD SCALE, SAFE AREA). Player-centred; ROTATE by default
  (your facing up, an N riding the rim) or NORTH UP. Zoom per mode: 72 m across in team deathmatch and free-for-all,
  110 m in the range, 240 m on the extraction map. A footer names the map and ROTATING / NORTH UP.
- **Markers:** your arrow and a soft view cone; teammates as arrows in the ally colour (TEAM COLOURS), named within
  30 m; team deathmatch's spawn areas (yours in the ally colour, theirs in the enemy colour); the extracts (green when
  always open, amber otherwise: timed, paid, conditional); a free-for-all bounty (already shown through walls);
  objectives through `MinimapObjectives` (no mode has any yet). Extracts, pings and teammates beyond the edge ride the
  rim, pointing the way.
- **Enemies never show**, except as a red ping (a dot and a growing ring for 2 s) when one fires an unsuppressed gun
  within 50 m of you; a suppressor hides it (the host's shot fx already carry who fired; the client reads the shooter's
  parts). One ping per shooter: another shot moves it. Pings are on in team deathmatch and free-for-all, off in the
  range (no enemies) and on the extraction map (there, sound is the information).
- **The full map (M, a toggle; a new Map binding on the Keybinds tab):** the same picture north up, 860 px tall, the
  same markers a quarter larger, the place names, a legend for the rules in play and, with extracts, a list: how each
  opens (ALWAYS OPEN, TIMED · OPENS AT 20:00, PAID, CONDITIONAL), its condition, which spawns it serves and how far it
  is. A hub screen over the match closes it; the scoreboard and the death screen draw over it.
- **Per mode (`rules.ron` `minimap`):** team deathmatch, free-for-all and the range have the minimap. The extraction map
  always plays by the `extraction` rules, whatever mode it is hosted in. There the minimap is **on by default as a host
  setting** (`host_setting: true`; the row goes into the extraction lobby, which is not built yet): the map is 1.3 km of
  fields and woods and the extracts are the point of a raid, so a raid without a map would mostly be a raid spent lost.
  A host who wants the harder, EFT-like raid switches it off. Extracts on, pings off, spawn areas off.
- **The EMP hook:** `minimap::HudScramble`, a resource: `hit(strength, secs)` (a stronger or longer hit wins), it runs
  down by itself and eases off over its last 0.8 s. While it is on, the minimap and the full map tear into sideways
  bands and fill with static (the shader), their markers jump by up to 10 px and vanish above strength 0.55. The EMP
  grenade only has to call `hit`. `--demo-ui minimap-emp` scrambles 3 s in every 6; `--demo-ui map` holds the full map
  open.
- **Settings:** HUD & ACCESSIBILITY gets SHOW MINIMAP (on) and MINIMAP ROTATE / NORTH UP (no longer LATER). Spec 12
  had NORTH UP as the default; it is ROTATE now (the minimap brief). Settings file version 3 moves a saved NORTH UP to
  ROTATE once (the row was disabled, so a saved NORTH UP is the old default, never a choice).
- Pinned by `vetf_sim::minimap` tests (world-to-widget transforms with rotation and zoom, rim clamping, bounds files
  and their validation, the rules per mode, pings: hostile, unsuppressed, inside the radius, for their duration, one per
  shooter; the renderer: columns through brushes, masks, a building lighter than the lawn with its shadow to the
  south-east, dimming outside the playable area, the fallback for every built-in level) and `minimap::tests` (an enemy
  is never a marker; names when close; the rim; north and the arrow when turning; rules per mode; the scramble; every
  hostable map has a cached picture whose PNG matches its bounds, or a fallback; the shader validates; the systems'
  queries; the settings defaults and their migration).
- **Not yet:** the extraction lobby's MINIMAP row (no extraction lobby yet), extracts that really open (their colour is
  by kind), names on hover (the cursor is captured in a match; the full map always names teammates), the FPS overlay
  and the minimap share the top-left corner (they touch at HUD scale 100 %), the lobby's GUNFIRE ON MINIMAP row (hub
  spec 05; pings are a `rules.ron` rule per mode for now, so the row can come alive as a host match setting).
- **Design follow-up (local session):** hub spec 12 (`game/docs/hub_spec/12_...`) still has MINIMAP default NORTH UP and
  no SHOW MINIMAP row; the HUD mockup's minimap corner (top left, 240 px) is where it went.

## 71. WERVIK (TEST): a made-up town street from the Wervik kit, playable in TDM and FFA (2026-10-11)

The Wervik town kit (`assets/maps/wervik/kit/`) is in the game, with a first test map on it: **WERVIK (TEST)**,
map id `wervik` (`wervik_test` works too), team deathmatch and free-for-all, up to 10 players. It is an invented
street block assembled only from the kit, not real Wervik geography: no OSM or other downloaded data.

- **The block** (`assets/maps/wervik/test_map/build_test_map.py`, Blender headless, about 40 s; deterministic):
  - The main street runs east-west on the demo's cross-section: footpaths, granite kerbs (the carriageway is 0.12 m
    lower), gutters, patched and worn asphalt, a cobbled parking strip with parked SUVs, painted markings and a zebra
    crossing.
  - Terraces line both sides (red, yellow, painted, sooty and rendered skins; stepped, spout and pitched gables;
    cornices; boarded and broken windows).
  - A side street cuts each row. Back lanes run behind both rows with bins, skips and wrecks. A car park opens the
    south row near the east end.
  - The market square is the north-east corner: border-banded slabs, fan setts, a railed lost monument, lamps,
    benches, planters, bollards.
  - Closing terraces shut the west end, the east end and the square, so no street ends in the void.
  - About 119 x 67 m of play space (about 138 x 85 m with the closing terraces); 97 houses, 641k triangles, 3530
    collision volumes, 55 catalog props.
- **Two open shops.** The corner shops on the side street and on the square have a shop front whose door hangs open
  (the kit's broken state, without its built-in counter and wall shelving), and a second shop front on the side street
  or the square, so neither is a dead end. Inside: a `shop_counter`, `shop_shelf` gondolas and a `drinks_fridge`. A
  ceiling slab closes the ground floor. Each has an interior light volume (`interiors.ron`).
- **Every other house is shut.** A player clip fills it from its brick face to its back wall and up to the map's
  ceiling (18 m). Bullets still stop at the brick, glass, doors and boards of the kit's collision.
- **Spawns.** Team A has six at the west end, team B six in the square. FFA uses all twelve.
- **Collision** (`collision.json`, the build mode's convex-volume format) is every kit piece's `COL_` volumes placed in
  the world: brick walls with real openings, glass, door leaves, shop fronts, street iron. Added to it: ground slabs
  (the kerb step), the house clips, the shops' ceilings, the map bounds and the ceiling. Catalog props bring their own.
  Traces use the grid broad phase.
- **Game support for the kit's materials:**
  - The kit depth (`showhome_kit.rs`) compiles in both texture manifests: Showhome v2's and the Wervik kit's.
  - The Wervik road families are packed into their own ground arrays (`pack_ground_arrays.py --overlays`: 13 road
    families, the five overlay layers the shader blends, the macro mask; heights bit-exact). `showhome_ground.rs`
    loads the set of the current map.
  - `assets/maps/wervik/deploy.py` stages the GLBs, the family textures they use, the heights, arrays, collision,
    placements, layout report and thumbnail into `game/assets/maps/wervik/`.
- **Map registry.** The map is the ship hub's registry entry `wervik` (its slot on the planet): `data/maps_wervik.ron`,
  read after `maps.ron` (`hub/maps.rs`), replaces the slot in place with TDM and FFA, 10 players, the card
  `maps/wervik/thumbnail.jpg` (400 x 225, made by the deploy from a render of the main street) and `requires` the
  staged `maps/wervik/map_manifest.json`. HOST GAME's map list offers it too.
- Build mode (F8, solo) edits this map in its own `game/assets/maps/wervik/placements.editor.ron`. Placements files
  ending in `.json` load as JSON (`Placements::load`), so `build_mode_check wervik` reports the map valid.
- Pinned by:
  - `vetf_sim/src/maps/wervik_tests.rs`: the map loads with its scenes, collision and props; every spawn is inside the
    bounds, grounded and clear; the facades stop bullets and players at the brick face; the kerb step, bounds and
    ceiling hold; both shops are walkable through two entrances and have a ceiling and furniture; every other house
    is shut;
  - `showhome_kit.rs`: the kit depth reads both manifests and every deployed Wervik height resolves;
  - `showhome_ground.rs`: the Wervik arrays hold the road families and the overlays, and every ground-blend material
    resolves in them;
  - `menu/host.rs`: the registry's `wervik` card (TDM, FFA, 10 players, its thumbnail, available) is the one map,
    HOST GAME offers it, and every name of it loads WERVIK (TEST);
  - `render/interior.rs`: the shops are interiors.

## 72. Frames: the body you pick, each with its own passive and ultimate; REARVIEW's rear-view mirror (2026-10-11)
DIRECTION_LOG 24: players become robots, and you pick a **frame** (the body), which carries its own passive and
ultimate. Frames are not role classes: the user adds one whenever there is a good idea for a gimmick. So adding a frame
is a `frames.ron` entry, plus at most one small ability module. The sim side is `vetf_sim::frame`; the game side is
`src/frames/`. The halo stays the armour; a frame never changes it.
- **`frames.ron`:** each frame has an `id` (what a loadout saves and the host checks) and a `name`. It also has a
  `model`: `rain` for every frame until the robots are modelled. Then come the stat modifiers: `hp_mult` (every zone's
  `zone_hp` times it) and `move_speed_mult` (walk, jog, sprint and crouch). `hitbox` names a `hitboxes.ron` profile.
  Last come `passive` and `ultimate`, then `description` (the loadout's line) and `hidden` (out of the loadout, and
  refused by the host, until the art exists). The file also names the `default` frame: the one a loadout from before
  frames (with no frame) wears.
- **Passives and ultimates are typed:** `Passive::RearView(..)`, `UltimateKind::Placeholder`. A frame that names one
  the code lacks fails to load, naming it. Every number is checked when the data loads.
- **To add a new gimmick:**
  1. Add a variant with its numbers in `vetf_sim::frame`.
  2. Write one module for its behaviour. It goes in `src/frames/` when only its player sees it (like `mirror.rs`), or
     it is a host system that reads `frames::UltimateFired` when it changes the match.
- **Hitbox profiles (`hitboxes.ron` `profiles`):** a profile scales the standard boxes about the feet (width, height,
  depth), or brings boxes of its own. A `hitbox::Pose` now carries its body (`body`: 0 is the standard boxes). So
  everything that hits a body uses the frame's boxes:
  - the host's rewound claim check (the pose history);
  - the shooter's own hit test;
  - the host's own and its bots' shots;
  - bots aiming at a head;
  - knife slashes and thrown knives (`zone_at_height_on`).

  The laser's dot is cosmetic and uses the standard boxes.
- **The host** checks the picked frame:
  - An unknown frame is refused (`LoadoutError::UnknownFrame`), and so is a hidden one (`HiddenFrame`), in every mode.
  - An empty frame is the default.
  - A life starts at the frame's max HP (`fresh_vitals`).
  - A variant's own loadout (SKYSHOT) keeps the player's frame: a variant fixes the guns, not the body.
  - Test bots wear STANDARD.

  The frame rides in `LoadoutChoice::frame` and the life's `Loadout::frame`, so every client sees every player's
  frame. The move-speed modifier goes through `player::move_modifiers`, so prediction matches the host.
- **Ultimates (host-authoritative):**
  - Every player has a `PlayerAbility` (the charge, the seconds it still runs, how often it fired). The host inserts
    it, and every client sees it.
  - Each tick the host charges it by what changed in the life's recap totals: `per_s` per second alive, `per_damage`
    per point of halo and health damage dealt to enemies, and `per_kill` per kill. It charges only in a live match (the
    range is always live), never while the ultimate runs, and not past `full`. A death ends a running ultimate and
    keeps or clears the charge (`keep_on_death`). A new frame starts empty.
  - The host publishes a coarse copy (whole points; exactly full when ready), so the component changes a few times a
    second, not every tick.
  - The **Ultimate key (X)**, no longer LATER, sends `UltimateRequest`. The host fires the ultimate if the player is
    alive and it is full, then writes `UltimateFired`.
  - The HUD's meter sits at the bottom centre, only for a frame with an ultimate: the key cap, a bar,
    `ULTIMATE 62%` / `ULTIMATE READY` / `ULTIMATE RUNNING`, and a toast naming the ultimate when it fires.
  - The keybinds table splits the row into "Ability 1 · Signature" (still LATER) and "Ultimate (your frame's)".
- **The first frames:**
  - **STANDARD:** the baseline, with no passive and no ultimate. It is the default.
  - **REARVIEW (the user's idea):**
    - Passive: a small rear-view mirror at the top centre of the HUD, under the score and clock, flipped like a car
      mirror. It comes from a second camera at the head, facing back.
    - Ultimate: a **placeholder**. It charges (100 points: 0.5/s alive, 0.2 per damage point, 15 per kill; kept
      through a death) and fires, and does nothing. The toast says NO ULTIMATE YET. Replace `Placeholder` with the real
      kind when there is one.
  - **HOVER (stub, hidden):** 80 % HP and the `compact` hitbox profile (x 0.9, y 0.85, z 0.9). It has no passive or
    ultimate yet and wears Rain. It moves like everyone else. It stays out of the loadout until the hover robot exists;
    `hidden: false` brings it in.
- **The mirror is fair by construction:**
  - The camera sits at the eye itself: the point the view camera uses, which the simulation keeps clear of walls, with
    the same near plane. It faces straight back and level.
  - It draws the same world on the same render layers, with the view camera's fog, sky, ambient light and grading. So
    it sees what the eye would see if turned round: smoke and walls block it, and there is no wallhack.
  - Its fog closes in by its far plane (`far_m`, 60 m), so it never sees further than the eye.
  - It is hidden while aiming down sights (from 15 % of the ADS blend), while dead, under a screen or the pause, and
    with Settings > HUD > REAR-VIEW MIRROR off.

  **The mirror's cost:**
  - The picture is small (384 x 128) and redrawn 20 times a second, all numbers in `frames.ron`.
  - It has no MSAA, and its camera is off whenever the mirror is hidden. A frame without the passive has no camera.
  - One cost remains: each redraw also renders the sun's shadow cascades for the mirror's view (Bevy computes cascades
    per active camera). Lower `hz` if it shows in the frame time.
- **The loadout's FRAME row** is `frames::picker::frame_row`. It is self-contained, and the host screen gives each card
  its click action, so the ship console's LOADOUT tab can host the same row. It has one card per offered frame (name,
  passive, ultimate) and the picked frame's description.
  - Team deathmatch and free-for-all put it at the top of the right column, above ARMOR. The gun range puts it under
    the agents.
  - Keyboard focus reaches it.
  - The draft opens an unknown or hidden frame as the default.
  - The frame is saved in the preset with the rest of the loadout.
- **Protocol 29** (after bullet penetration's 28): `LoadoutChoice::frame`, `Loadout::frame`, `PlayerAbility`,
  `UltimateRequest`. Old saved loadouts load with no frame, which is the default.
- Pinned by tests:
  - `vetf_sim::frame` tests:
    - the frames load with known passives and ultimates;
    - unknown ids, profiles and numbers are refused;
    - the HP modifier, including a HOVER body dying at its own torso HP;
    - the host's pick check;
    - the charge maths and the host tracker (each damage point and kill counted once, life resets, the death edge, a
      new frame empty, fire only when full, the coarse copy);
    - the mirror hides while aiming;
    - the compact hitboxes (a ray over HOVER's head, the knife's zone);
    - the move-speed modifier.
  - `server` tests: the host checks the picked frame (and HOVER's 80 % vitals once offered); a variant keeps the
    player's frame; bots wear STANDARD.
  - Protocol round trips (`frames_roundtrip`; old saves get the default).
  - The loadout draft's frame pick, and the FRAME row's cards.
  - The keyboard focus columns.
  - The mirror's ADS rule from the player's state, and its fog.
  - The meter's text.
  - The HUD settings row.
- **Not yet:**
  - Robot models: every frame wears Rain, so HOVER's smaller hitbox would not match its body; it stays hidden.
  - A real ultimate.
  - The HUD's per-zone health bars keep `zone_hp`'s segment count, so a frame with less HP reads full at its own max.
  - The scoreboard and the lobby do not show frames yet.
  - The ship console's LOADOUT tab is to host `frame_row` once it exists.

## 73. The ship hub: the menu is Rain's ship, one console UI, PLAY rebuilt on a map registry, the drop-pod launch (2026-10-11)
DIRECTION_LOG 22 and 23, `art/briefs/ship_hub/LAYOUT.md` v3. Code: `src/hub/` (the ship) and `src/menu/` (the
console). Numbers: `data/hub.ron`; places: `data/maps.ron` (+ `maps_*.ron`).
- **The ship is the menu state.** Entering `AppState::MainMenu` spawns the art's `maps/ship/ship_interior.glb` with
  its `sockets.json` (every socket's Bevy position, facing, suggested field of view; the locker's interact spot) and
  `collision.json` (convex volumes, the showhome_v3 format) as the walking collision (`hub/art.rs`). If any of them is
  missing, `maps/ship/ship_greybox.ron` stands in: LAYOUT's rooms as boxes, the same socket names.
  - glTF lights come in as Blender watts (4π × W lumens): times `ship.glb_light_scale` (683 / 4π); shadows on the two
    `sockets.json` marks (`LIGHT_lounge_main`, `LIGHT_locker_key`); the reserved bays' lights off while their doors
    are shut (`ship.dark_lights`).
- **Space outside** (`hub/sky.rs`, `shaders/hub_sky.wgsl`): one procedural material for the big planet (invented
  continents, ice caps, drifting swirled clouds, an atmosphere rim and a glow shell), four moons (ocean, ice with
  cracks, desert with a canyon and craters, slate mesas), the two suns as glowing cards, and a hashed, twinkling
  starfield with a faint band. All on a sky layer drawn first by its own camera, which turns with the ship camera but
  never moves; nothing there casts or takes shadows. The planet turns slowly. The big white sun is the one shadowed
  directional light (2 cascades, 40 m); the orange companion is unshadowed.
- **Boot:** first person in the pilot seat (`BOOT_CAM`, 84° across and 2° more up than the socket, so the window
  fills the view), no UI. After `boot.esc_hint_delay_s` (8 s; 0 = never) without input a faint ESC hint fades in.
- **Walking:** a move key stands Rain up beside the seat (the first spot where a standing body fits); she walks
  (4 m/s) and sprints (7 m/s) with the match's controller (`vetf_sim::movement::step`), no jump, slide or jetpack, no
  weapon. F aims across the deck (the nearest station within `interact.ron`'s reach and cone, heights left out).
- **Stations** (`hub.ron` `stations`, the art's ids): pilot_seat → PLAY (sits), comms → FRIENDS, log → HISTORY,
  locker → LOADOUT (third person: Rain on the mirror pad, the console on the right 52 %), bunk → SETTINGS (sits);
  copilot_seat, sofa_0..3, galley_stool_0..1, range_stool only sit (the sofa and stools in first person from the
  seat: their art cameras are third-person idle views that need a seated body). The camera eases 0.4 s between the
  boot view, a station's `CAM_*` (with its field of view) and her eye.
- **One console UI** (`menu/mod.rs`), styled like the cockpit screens: honey-wood frame, slate bezel, a cream navbar
  with one violet accent: PLAY · LOADOUT · FRIENDS · HISTORY · SETTINGS · QUIT. ESC anywhere in the ship opens it on
  the last tab (in the pilot seat, framed on the flight console); ESC again closes it. In a match ESC keeps the
  in-match menu. LOADOUT shows the player card and opens the Loadout screen; SETTINGS opens the Settings screen on a
  tab; FRIENDS and HISTORY show COMMS' own panels in the tab; QUIT asks once.
- **PLAY, data-driven** (`hub/maps.rs`, `menu/play.rs`): a star map of the bodies, the map cards of the picked body
  (thumbnail, tags, modes, seats), a mode picker that only shows the map's modes, CREATE LOBBY (LAUNCH for a map
  without a lobby). HOST settings or JOIN in the side panel. `maps.ron` lists bodies (name, star-map place, colours),
  modes (match mode, lobby variant, lobby or not) and maps (body, thumbnail, modes, max players, tag, `requires`); every
  `maps_*.ron` is read after it and adds or replaces entries by id. Places: the planet holds EXTRACTION (WIP) and
  WERVIK (TEST); the ocean moon SHOWHOME, SHOWHOME v3 and its full map (TDM, FFA, SKYSHOT, LAUNCHERS); the range moon
  the GUN RANGE; the ice and desert moons are kept for later. SKYSHOT and LAUNCHERS open as team deathmatch and set
  their variant in the lobby once it is up. A map's `max_players` caps MAX PLAYERS within the mode's.
- **Drop-pod launch** (`hub/pod.rs`): leaving the ship for a match plays the shot from inside the pod, over every
  screen: the target body (the hosted map's; a join learns it from the match) grows below, then cloud layers stream
  past. At least `drop_pod.min_s` (3.4 s); while the map is still loading (the match not up, or its scenes still
  coming in) it keeps falling through clouds with a small progress mark; then it fades to the spawn. A failed join cuts
  back to the ship. Scripted runs skip it. After a match you are back in the pilot seat.
- **Visiting friends: not built** (`hub/visitors.rs` holds the plan): guests board at `HATCH_drop_pod` and take
  `SPAWN_PAD_0..7` (then a second wave), walk with the same controller and collision, and use their own local
  console; it needs a ship session before the match (today the lobby lives in the match's map). The pod then moves
  to the host's START.
- **Not yet:** the console is not fitted onto the in-world `SCREEN_*` rectangles (it is a fixed frame over a dimmed
  view); Rain on the mirror pad is her model in its rest pose; the practice lane in the hold has no gun.
- Pinned by: `hub::route` (ESC and station routing, the hint timer, the ease), `hub::data` (stations route to their
  tabs, one shadowed sun), `hub::maps` (every map has a body, a thumbnail and valid modes; the mode picker filters;
  add-on files merge by id), `hub::greybox` and `hub::art` (sockets for every station, the walls and doorways, the art's
  collision as a level), `hub::player` (stations open their tab or sit, the camera follows the console and the seat,
  standing up, walking at the ship's speed), `hub::sky` (sizes; the shader compiles), `hub::pod` (the minimum, the
  wait, the cloud loop), `hub::visitors` (pads in waves), `menu::play` (picks follow the registry) and `menu` (ESC
  opens the console, Q / E and the navbar route, screens return to it).

## 74. Throwables round: the far throw's aim UI, the EMP grenade and the corrosive gas grenade (2026-10-11)
- **The user:** "the UI doesn't show the landing zone, only strength and the line, for the far throw only, not for
  the lob throw". They also asked for an EMP grenade for the robots (DIRECTION_LOG 24) and a corrosive gas grenade
  that fills rooms.
- **Aim UI** (`render/throw_line.rs`, `hud.rs`): THROW LINE now draws only the far (overhand, LMB) throw's arc, at
  the charge held so far or for the committed throw. There is no landing ring, no bounce marks and no line for the
  soft underhand lob. The action bar's strength is the far throw's charge; it hides for the lob and the knife, since
  neither is charged. The fix from section 47 still holds: the view aims every throw and the hold sets only its
  strength (`the_view_aims_the_throw_and_the_hold_sets_its_strength`).
- **The EMP** (`vetf_sim/src/emp.rs`, `throwables.ron` `emp`):
  - **Throw and reach:** a canister that bounces and rolls like the hand grenade and goes off on a 1.8 s fuse. Its
    pulse reaches every robot whose chest is within 8 m, when the line from the blast passes through at most 0.35 m
    of solid in all. A thin wall or a door lets it through; a building does not.
  - **Strength and length:** full within 3 m, falling to 0.35 at the edge. The stun lasts 3 to 5 s with the
    strength. The thrower and their teammates take half.
  - **Halo and damage (decided here):** no damage, and the halo keeps its shield. The pulse holds the halo's regen
    until the stun is over (its regen wait is at least the stun). This fits the halo spec's arcs as energy pools: the
    EMP jams them rather than draining them.
  - **What the stun does (gameplay):**
    - The jetpack is jammed: it will not light, and a lit one cuts out (`MoveModifiers::no_jetpack`).
    - The robot moves up to 35 % slower with the strength. A Phase core takes half of that, matching the halo
      spec's "resistance to slow".
    - The ultimate is jammed: the host does not hear the key (`frames::ultimate_allowed`).
    - A stunned bot sees nobody.
    - The stun lives on `Wounds::emp_s` / `emp_power`, which the host sets and the owner predicts, so the slow and
      the jet jam are the same in the host's step and in prediction.
  - **What the stunned player sees and hears** (`render/status_fx.rs`, `throwable_fx.ron` `status`):
    - The HUD is scrambled with static, tearing glitch bars and a stuttering SYSTEMS JAMMED, all as strong as the
      stun and fading over its last half second.
    - The minimap scrambles through its own hook (`HudScramble`).
    - The view sways up to 2.5 degrees, added to the look angles, so shots go where the player looks.
    - A glitch sting plays.
  - **The look in the world:** an electric blue-white shell expands to the stun's reach (so you see how far it got),
    brightest along its front at the blast's height and crackling. Lightning arcs flicker out from the blast, sparks
    are thrown outward and fall, and a blue-white flash lights the area. A crack-and-power-down sting plays where it
    goes off.
  - **Not jammed yet:** REARVIEW's mirror (a passive) keeps working.
- **The corrosive gas** (`vetf_sim/src/gas.rs`, `throwables.ron` `gas`):
  - **The canister:** it pops like a smoke, once it lies still or after 1.4 s.
  - **How it fills:** the gas fills 420 m³ of open space in 0.75 m cells, nearest first. It goes up to walls and shut
    doors (the level's movers as they are at the pop), through doorways and down corridors, never through a wall.
    A step up counts three steps across, so in a building it fills the room and then spills out of its doors, and in
    the open it is a low, wide cloud of the same volume (about 17 m across and under 3 m tall).
  - **Deterministic:** the host fills it once and sends the cells as runs along x (`ThrowNews::Gas`; a room is a few
    hundred bytes), so the volume is the same on every client whatever a door does later.
  - **Over time:** it spreads over 3 s (nearest cells first), holds 10 s and thins out over 3 s.
  - **Damage (decided here):** a body whose middle is in it corrodes at 8 dps in 0.5 s pulses on the torso, straight
    to health. The halo is an energy field over the head and the nanites eat the plating under it, so the arcs
    neither soak the damage nor wait to regen for it. Everyone in it corrodes, the thrower and teammates too, as in
    fire. An enemy thrower gets the kill (cause GAS).
  - **Vision:** a view inside it gets a sickly green-yellow tint, grime blotched over the screen and a depth-of-field
    blur past 1.2 m, easing in and out.
  - **Bots:** they walk out of it by the nearest way out (`GasCloud::way_out`).
  - **The look:** the smoke's procedural puff in a toxic green-yellow over the cells. Each puff is sized to its
    cell's room: clear of walls and shut doors, and ending softly at the open edge. The biggest are in the middle,
    and each fades in as the spread reaches its cell. Motes drift and glint in it. A pop-and-hiss plays.
- **Wiring:**
  - `ThrowKind::Emp` and `Gas` are on the grenade wheel (hold 4); they have no key of their own.
  - Each life carries 5 EMPs and 5 gas grenades in TDM and FFA and 3 on the range (`rules.ron`).
  - Canister looks (gunmetal with a blue glow; hazard yellow-green).
  - Three synthesized placeholder sounds: `throw/emp_burst`, `combat/emp_jammed`, `throw/gas_release`.
  - PROTOCOL_VERSION 30 (`ThrowKind`, `ThrowKit`, `Wounds`, `ThrowNews::Gas`, `DeathCause::Gas`).
- **Cost:**
  - EMP: a 32 x 16 sphere and 14 to 58 cards for about a second.
  - Gas: 110 to 260 puffs per cloud (as the smoke's) plus motes. The fill costs about six line tests per cell (about
    6,000 for a full cloud), once, on the host only.
  - The blur is Bevy's Gaussian depth of field, only while the view is in gas.
- Pinned by:
  - `vetf_sim::emp`: falloff and duration; reach through thin walls but not buildings; the jet jam, slow and wear-off
    through `player::step`; the sway.
  - `vetf_sim::gas`: a room filled up to walls and shut doors and never into a sealed closet; the doorway; the volume
    cap; a low, wide cloud in the open; determinism; the runs; spread, hold and fade; the way out; corrosion to
    health only.
  - `server` host tests: gas corrosion and kill credit; the EMP stunning without damage and holding the regen; a
    stunned bot holding fire; a bot walking out of gas.
  - `throwables`: the view's EMP pulses and gas, and the in-gas toggle.
  - `render::throw_fx`: the pulse's look; gas puffs filling a room, staying within their room and keeping to the
    budget; the shader compiling every branch.
  - `render::status_fx`: the scramble, the gas look's easing and the overlay images.
  - `frames`: the ultimate jam.
  - `hud` and `throw_line`: the far-throw-only line and strength.
  - `vetf_net`: the roundtrips and the gas message's size.

## 75. The ship hub, round 2: the console on the ship's screens, the launch from outside, friends in the host's ship (2026-10-11)
Follows 73. Code: `src/hub/` (`screens.rs`, `launch.rs`, `visitors.rs`), `src/menu/surface.rs`; numbers in `data/hub.ron`.
- **The console on the in-world screens** (the user: no flat overlay, "like the cockpit would" bring up the menu).
  On the art's ship the console's UI renders through its own camera into a texture shown on the `SCREEN_*` rectangle
  of the station it is at (from the glb's extras: centre, size, axes): PLAY on the pilot console, FRIENDS on comms,
  HISTORY on the log, LOADOUT on the locker door, SETTINGS by the bunk. The texture follows the screen's shape
  (1840 px across a landscape screen, 1200 across the portrait locker door) and the window's UI scale (up to
  `console.screen_max_scale`).
  - The camera reads the screen: in front of it, leaning toward the art's camera, the screen across
    `console.screen_fill` (92 %) of the view; at the locker it stays the art's third-person view with Rain on the pad.
  - A navbar pick moves the camera to that tab's screen; ESC opens the console at the station Rain is at (within F's
    reach, or the seat she sits in), else on the last tab's screen (the pilot console the first time). Moves longer
    than `camera.fade_travel_m` (5 m) fade through black instead of flying through walls.
  - The mouse works through a ray from the camera onto the screen. Bevy's UI focus only knows window cursors, so
    `menu/surface.rs` sets the texture's `Interaction` (a press lasts one frame) and `RelativeCursorPosition` after it;
    text fields take focus on click, lists scroll with the wheel.
  - The greybox (no screens) keeps the framed console over the view.
- **The launch shot with the art** (`ship_exterior.glb` and its LOD1, `drop_pod.glb`, their sockets): outside first,
  the art's timed cameras `CAM_launch_*` follow the pod along `POD_DROP_*` out of the belly (engines glowing,
  retro-thrusters from `POD_DROP_1`), the art's first 2.6 s played in `drop_pod.exterior_s` (1.9 s); then a cut to
  `CAM_pod_inside` for the fall: the body grows through the nose window, clouds from 2.6 s. The same 3.4 s minimum and
  the cloud loop with its progress mark while the map loads. LOD1 beyond 22 m. Without the art: the fall only.
- **Friends in the host's ship.** A match's lobby (`MatchPhase::Lobby`) is the host's ship ([`ShipView`]): the ship
  shows instead of the map (loaded underneath; the ship has its own render layer, 26, its own lights and camera, and
  the match's camera sleeps), the match's UI (HUD, minimap, scoreboard) is hidden and the match takes no input.
  - The host sits in the pilot seat; each guest boards on a guest pad (`SPAWN_PAD_0..7` by player id, a second wave
    after). Everyone walks with the hub's controller.
  - Stations open the match's screens: the pilot console the lobby (START MATCH the host's, READY for everyone),
    comms FRIENDS, the log HISTORY, the locker the Loadout, the bunk Settings; ESC opens the lobby, and ESC on it
    closes it to walk. The pilot seat seats only the host.
  - Netcode, on the lobby's own connection (protocol 31): each client sends `ShipPoseUpdate` (feet, facing, seat) at
    `visitors.send_hz` (15 Hz) on the unreliable `PoseChannel`; the host puts it on that player as `ShipPose`,
    replicated to everyone; each client draws the others as Rain, easing toward it (`visitors.follow_rate`).
  - START MATCH: the ship goes and everyone launches together, each in their own pod, the map already loaded. The end
    of a match brings everyone back to the host's ship. CREATE LOBBY goes straight into the lobby's ship (no launch); a
    join into a lobby cuts its launch short when the ship shows.
- **Not yet:** the hatch climb and its sound, callsign tags over the guests, one player per sit spot, seated poses for
  guests (they stand at the seat), the practice lane's gun.
- Pinned by: `hub::screens` (a ray onto a screen, the quad, the reading view, texture sizes, a screen per tab),
  `menu::surface` (texture scale, the pointer on the texture, which screen), `hub::route` (ESC and navbar to each tab's
  screen), `hub::player` (the camera reads the screen; far moves fade; lobby stations), `hub::launch` (the art parses,
  keys ease, the pod's axes), `hub::pod` (outside then inside; when the launch plays), `hub` (when the ship shows),
  `hub::visitors` (pads in waves, our pose, bodies follow), `vetf_net` (ship poses round-trip; protocol 31).

## 76. Loot tables, keys and the locked storage units' roll-up doors; the storage block's and office's interior light (2026-10-11)
Follows the self-storage site (`assets/maps/extraction/sites/self_storage/PLAN.md`, phase B) and 66 (F to interact).
Code: `vetf_sim` `loot.rs`, `interact.rs`, `items.rs`, `maps/extraction.rs`; `val_etf` `interact.rs`; numbers in
`data/loot.ron`, `data/interact.ron` (`doors.lift_s`) and `data/interiors.ron`.
- **Loot tables** (`loot.ron`). Every table a map's loot spots name now exists. That covers the water treatment
  plant (`plant_*`), the container park (`cp_common`, `cp_tools`, `cp_electronics`) and the self-storage site
  (`storage_*`).
  - A table is a list of weighted entries. Each entry is an item from the game's own lists: a healing item, a gun
    (never a hidden one), a halo with a core, a part, rounds (`Ammo(class, type, tier)`, a type a loadout can load),
    a throwable or a key. It also has the lowest tier it turns up at and a count range.
  - A spot rolls the entries at its own tier or lower, so one table can serve an L2 spot and an L3 spot. How many
    picks a container makes comes from `rolls`, by tier (L1 1-2 up to L4 2-4).
  - `always` is what a container holds every raid.
  - A roll depends only on the raid's seed and the spot's id, so every machine gets the same result.
  - The data check refuses an item the game does not have.
  - Nothing carries looted guns, halos or rounds yet, because there is no inventory. The tables are rolled in tests;
    in the game, only the keys spawn.
- **Keys.** `loot.ron` `keys` holds four keys, one per locked storage unit: R1-E10, R3-E05, R4-W18 and the block's
  upstairs unit 2-14. Each key names the door it opens.
  - The storage office's key cabinet holds the first three every raid (`storage_keys` `always`). The floor safe holds
    the fourth (`storage_safe`).
  - On the extraction map the host lays them on their containers as pick-ups (`LootFile::rest_point`), and they
    never age out. F takes one, or walking over it does.
  - A player holds a key as a bit of `ItemState::keys`. When they die, it drops where they fell.
  - In the world a key is drawn as a small orange fob, with no model yet.
- **Roll-up doors.** A door now moves by a swing or a lift (`DoorMotion`).
  - A roll-up door's state is the percent raised. Its collision shrinks up into the drum and never goes below the
    8 cm coil.
  - Shut, it stops players and bullets. Half up, a crouching player gets under it. Fully up, players walk in and
    shots pass. Lowering stops above anyone standing under it.
  - It takes `doors.lift_s` (2 s) to go all the way.
  - The four locked units' doors are kit nodes of their own (`DOOR-<unit>_+00_+00_<material>` in `kit/static.glb`).
    Their collision volumes sit under those nodes and carry the motion, the door key and the lock's key. The map
    loads them as level doors. Every client scales the drawn curtain toward the drum by the same fraction as its
    collision.
- **Locks.** A door whose `lock` names a key moves, up or down, only for a player holding that key
  (`may_operate`).
  - The prompt says what F does: "Raise door" or "Lower door" for the key's holder, "Locked: UNIT R1-E10 KEY" for
    anyone else, "Pick up UNIT R1-E10 KEY" over a key.
  - Protocol 32: `PickupKind::Key` and `ItemState::keys` go over the wire.
- **Interior light** (`interiors.ron`, the extraction map's first volumes).
  - The storage block's ground floor and upper floor (0.16 of the outdoor ambient, cool tube light): the doors, the
    half-open unit onto the walkway and the roof stair are their openings.
  - The goods-in hall (0.3): the open dock door is its opening.
  - The office (0.4): its front door, shop window and back door are its openings.
  - The rows' units keep the outdoor light.
- **Not yet:**
  - an inventory, so looted guns, halos and rounds can be carried;
  - a crowbar or breaching tool for locked doors;
  - keys in other containers (rolled rather than `always`);
  - a key model;
  - a sound for a door that is locked or rising.
- Pinned by:
  - `loot` tests: every table a placement names exists and rolls only real items at its tier; rolls are
    deterministic; bad items are refused; the office holds the four keys;
  - `interact` tests: a roll-up door lifts into its drum and waits for a player under it; a locked door needs its
    key; keys are taken once and never age out;
  - `maps::extraction::storage_tests::storage_locked_units_open_with_their_keys`: shut, the doors stop a player and
    a shot; raised, the player walks in; the keys lie within F's reach;
  - `val_etf` `interact` (the game lays the four keys in the manager's office) and `render::interior` (the block and
    the office are interiors, the walkway and the yard are not);
  - `vetf_net` (a key pick-up, held keys and a half-raised door round-trip; protocol 32).

## 77. The ship hub, round 3: guests drawn seated and tagged, bots on the pads, the practice lane, the hatch climb (2026-10-11)
Follows 75. Code: `src/hub/` (`visitors.rs`, `practice.rs`, `hatch.rs`, `player.rs`, `mod.rs`); numbers in `data/hub.ron`
(`visitors`, `practice`, `hatch`). Protocol 33 (32 is the loot round's keys and doors).
- **Guests in the host's ship** are drawn as Rain playing one of her clips: standing, the jog loop while walking (at
  her feet's pace), the sprint past `visitors.sprint_anim_mps`; at a sit spot her crouch `visitors.seated_forward_m`
  in front of the seat's point, facing its way (rain.glb has no sit clip yet: an art ask). Only her full mesh shows.
  - A callsign tag floats over each one (`visitors.tag_height_m` over the feet): within `tag_max_m`, only with a clear
    line from the camera through the ship's collision, hidden while a screen is open.
  - **One player per sit spot:** the host gives a seat to the first who claims it; a spot someone holds shows no F
    prompt (a station with a screen, the bunk, still opens it without sitting); a player who sat down at the same
    moment as someone the host seated first stands up again.
- **Bots in the lobby ship** stand on the pads no guest stands on (in pad order, then round the pads again), facing
  the nose. The host sets their `ShipPose`.
- **The practice lane** (the hold's folding table, `GUN_practice`, and the board, `TARGET_range`): F at the table picks
  up `practice.weapon` (the AR-7 Mako, its default parts, three standard magazines) into first person and F there puts
  it back; so does walking `practice.leave_lane_m` (2 m) off the lane, sitting, or the hatch climb.
  - It fires as in a match (the match's weapon step at the match's tick: equip, fire rate and modes, spread and bloom,
    recoil kicking the view, hip sway, ADS, reloads; its sounds). The magazines refill when the last runs dry. No
    round count shows anywhere; a small aim dot shows from the hip.
  - Shots are cosmetic: one that reaches the board's face (0.4 m) with nothing of the ship in between leaves a mark
    there (the newest `practice.max_marks`); the marks are the shooter's own. The game had no range target code to
    reuse (the range's targets are data only), so the board test is the lane's own.
  - One shooter at a time: `ShipPose::gun` (protocol 33), given by the host to the first who takes it. While someone
    else holds it the table is empty, F shows nothing there, and they carry it (`practice.carry_m`).
- **The hatch climb:** leaving the ship for a launch (START MATCH from a lobby, or the host's own HOST or range), Rain
  climbs down the belly hatch first. The ship stays on screen (`ShipView` holds) while the view fades, cuts to above
  `HATCH_drop_pod` looking down as the art's grate (`HATCH_drop_pod_cover`) swings open with a hiss, goes `hatch.drop_m`
  down the well toward the docked pod with a thump at the bottom, and fades out as the launch shot fades in (about a
  second, `hatch`). Input is off; the match's HUD and input stay off while the ship is on screen. A join does not climb
  (it may land in a lobby). Placeholder sounds: `hub/hatch_hiss` (a copy of the gas canister's release) and
  `movement/land`.
- **CREATE LOBBY** no longer flashes the connecting screen: the host's own ship stays on screen while its server starts
  and the lobby's ship takes its place, the camera carrying on from where it was (a re-show keeps the camera's move).
- **Not yet:** guests boarding with a climb up through the hatch (they appear on their pads), a sit clip, others
  seeing the shooter's marks.
- Pinned by: `hub::visitors` (bots' pads, one per spot and one shooter, the stations the others hold, seated bodies,
  clips), `hub::player` (taken spots show no prompt, standing up, lobby stations), `hub::practice` (the gun, it fires,
  the lane, the board, a clear lane on the greybox), `hub::hatch` (the climb's timing, its view, who climbs, its
  sounds), `hub` (CREATE LOBBY keeps the ship), `vetf_net` (the lane's shooter on the wire; protocol 33).

## 78. The 3D ship hub is switched off; the old 2D menus are the menu again, with everything newer (2026-10-11)
DIRECTION_LOG 27. Code: `src/menu/` (the 2D menu), `src/hub/` (the hub, behind the switch), `src/main.rs`.
- **The switch:** `hub.ron` `enabled: false` (the default), `--hub` turns it on for a run (`hub::enabled`). Off, none of
  the hub's plugins are added: no ship scene, sky, walking, stations, in-world screens, lobby ship (friends walking it,
  bots on its pads), practice lane, hatch climb or drop pod. The hub's code stays, compiled and tested; its console
  moved to `hub/console/` (its own plugin, added only with the hub on). Its protocol messages stay (protocol 33).
- **The old 2D menu** (`menu/`, from before the hub, ac438ec0): the main menu with its look and nav (PLAY with HOST
  GAME and JOIN GAME, GUN RANGE, FRIENDS and HISTORY (COMMS), SETTINGS, QUIT), the JOIN GAME modal with its errors,
  the old lobby over the map, the CONNECTING screen. After a match: back to it; ESC in a match is the match's menu.
  LOADOUT opens from the lobby and the ESC menu, as before (DIRECTION_LOG 17).
- **What it keeps of the newer work:**
  - HOST GAME reads the map registry (`data/maps.ron` and every `maps_*.ron`): one card per map with its thumbnail and
    tag, in the registry's order (WERVIK (TEST) and any later map appear with no UI code); a map whose `requires` file
    is missing shows INCOMING and cannot be picked (←/→ skip it). MODE offers the map's own modes (team deathmatch,
    free-for-all, SKYSHOT, LAUNCHERS; the range only RANGE); SKYSHOT and LAUNCHERS open the lobby on their variant.
    MAX PLAYERS is capped by the mode and the map. WHO CAN JOIN keeps FRIENDS ONLY; TICK RATE and SNAPSHOTS stay.
  - A plain loading screen in place of the drop pod (`menu/loading.rs`): LOADING, the map's name, what the connection
    says and a progress mark, from leaving the menu until the match is up and its scenes are in.
  - Unchanged and reachable as before: the lobby's settings (MAG CHECK, the variants, rates) and bots; LOADOUT's FRAME
    row and the grenade wheel (EMP, gas); SETTINGS' minimap rows, REAR-VIEW MIRROR, HUD scale and safe area, the Map
    and Ultimate keys; COMMS (friends, requests, presence, invite and join, profile, history); the first-launch
    callsign prompt.
- Pinned by: `menu` (the nav's flows: HOST, JOIN, the range, COMMS, SETTINGS, QUIT; the hub is off unless asked for),
  `menu::host` (the registry's maps, INCOMING skipped, the map's own modes, per-map caps, the picks into HOST GAME and
  CREATE LOBBY on SKYSHOT, the range straight in), `menu::loading` (its fade, the map's name); the hub's own tests.

## 79. WERVIK TOWN, round 1: the real centre at 1:1, playable (2026-10-12)

Phase B of the full Wervik map starts with the centre (DIRECTION_LOG 26): **WERVIK TOWN (WIP)**, map id
`wervik_town`, TDM and FFA, on the planet in PLAY. It is the real town at 1:1 with real north, from the open data in
`art/briefs/wervik_full/` (GRB footprints with DSM heights, OSM streets with measured widths, the river, the
bridge, the DTM). It is recognisable, not a mirror: every sign, emblem and banner is original, and all callouts
are English.

- **The slice:**
  - Town Hall Square, Church Square and Market Square with their blocks;
  - Leiestraat, Ooievaarsstraat and Vlamingenstraat between them;
  - the north quay, and the road bridge with the Border Post pocket on the French bank.

  A temporary bounds wall closes it. Where it crosses a street, site fences stand in front of a player clip;
  on the water, the wall runs mid-river.
- **Planning** (`assets/maps/wervik/town/plan_town.py`, system Python): the public space is the street corridors,
  the squares, the quay, the deck and the pocket, minus every building.
  - **Built:** every footprint the slice touches (295), simplified. Its edges are classed street, party or yard,
    and its storeys and roof come from the DSM. 32 ground-floor shops are open, a few per block.
  - **Backdrop:** footprints up to 110 m outside the slice (295) get the far LODs only.
  - **Sealing:** garden walls seal the yards from the street, and rectangle player clips close everything behind
    the facades.
  - **Ground:** the terrain is the DTM, with the quay level along the river and the river floor in it.
- **Building** (`build_town.py`, Blender, about 30 s):
  - **Street facades:** kit wall bays scaled to each real edge, with light window and door inserts (about 60
    triangles, against 750-1240 for the kit's) and cornices.
  - **Other walls:** plain walls follow the roof line, with dark windows on yard walls.
  - **Roofs:** 45 degree slopes from the main street edge up to the DSM's rise.
  - **LODs:** three per 40 m cell, as `houses_lod0/1/2.glb`. LOD0 (the kit) shows to 75 m. LOD1 is one
    vertex-coloured mesh of walls, windows, cornice bands and roofs, to 240 m. LOD2 is walls and roofs. The game
    reads each mesh's range from its name (`LOD<k>_<from>_<to>_...`).
- **Landmarks** (`town_landmarks.py`, procedural, from LANDMARKS.md's measurements):
  - **The church:** pale stone. The west tower is 9.5 m square, its shaft runs to 42 m with pinnacles, then the
    octagonal stage and the spire rise to 80 m. It has a clerestoried nave with flying buttresses, aisles, the
    transept, the choir, the apse and its ambulatory, Gothic lights, and steep slate roofs.
  - **Inside the church:** you can walk in by the west portal and the transept doors. There are pews and an
    altar.
  - **The tower stair:** a square newel stair of ten flights climbs to **the belfry at 30 m**. It is the only
    high nest. Two firing slots per side let bullets out but not players. A solid ceiling closes the belfry, and
    nothing above it is walkable.
  - **The town hall:**
    - its long whitewashed classicist front has nine bays over two tall storeys, the central door and balcony,
      and an original medallion;
    - the corner wing over Leiestraat is one storey taller, with its own balcony;
    - it has window surrounds with keystones, string courses, quoins, a stepped cornice and hipped slate roofs;
    - flagpoles carry plain banners.
  - **The bridge:** white box-girder parapets, footways, markings, lamps, and two leaning masts with stays at the
    French end.
  - **Smaller landmarks:** the quay turret (Leiestraat 24), and the bell turret on the chapel on Market Square.
- **The ground:**
  - setts streets, with footpaths and flush granite kerbs along every facade;
  - fan setts on Town Hall Square round the dry fountain basin, with iron bollards and chains;
  - Market Square's setts and gravel beds with young trees, and the lawns;
  - the quay wall with blue-stone coping, mooring bollards and lamps.
- **The river:** you can wade in it (no swimming). The bounds wall runs mid-river, and stone steps up the quay
  wall lead out about every 120 m.
- **Spawns and extract:** TDM sets team A on Market Square and team B round Church Square. FFA draws from both and
  the middle. The Border Post extract (X3) is placed for later raids.
- **The game:**
  - `vetf_sim::maps::wervik` serves both Wervik maps, with the town's height field. Spawns are lifted a few cm
    on sloping ground.
  - The town's GLBs share the kit textures (`maps/wervik/textures`) and ground arrays.
  - The kit fog starts at 220 m on the town.
- **Budget** (layout.json `budget`): the worst view (Market Square) is about 340k triangles in houses, ground and
  landmarks, plus the props within 250 m. All LOD0 in the slice is 709k triangles, and the town has 6.4k collision
  volumes.
- **Next rounds:**
  - the town hall's interior;
  - the church's interior light;
  - the new families PLAN.md lists (church stone, gravel, riprap, white steel), which stand in from existing
    families;
  - the station and the other zones outward.
- **Pinned by** `vetf_sim/src/maps/wervik_town_tests.rs`:
  - loads;
  - spawns grounded by their squares;
  - the bounds hold to the ceiling;
  - nobody crosses the river, and the steps lead out;
  - shut houses closed, shops open with ceilings;
  - the bridge walk reaches the French end;
  - the church is walk-in;
  - the belfry is reached by the stair, with its slots, its ceiling and nothing walkable above;
  - `build_mode_check wervik_town` is valid.

  Also pinned by:
  - `showhome_kit.rs`: LOD ranges meet;
  - `menu/host.rs`: the registry card.

## 80. Playtest fixes: the range's loadout, a cheaper mirror, no wheel weapon switch, leaving a game (2026-10-12)
- **The gun range takes the deathmatch loadout.** The user: the range showed "the old one again" (the AGENT column,
  the big HALO ARMOR builder, the FRAME row at the bottom left). Now `RulesFile::fixed_loadout` gives every mode the
  same picks: the gun and its parts (the magazine type among them), the FRAME row at the top right, then ARMOR (NO HALO
  or one tier on the one halo core), AMMO (one type in all six magazines) and the RESULT. The range has **no points
  limit** (`gear_budget` is none there; the RESULT says NO LIMIT). The host shapes a range loadout the same way, so an
  old range preset (a custom halo, mixed magazines) opens as its nearest picks. The full-builder layout's code stays,
  unused.
  - **The range applies at once.** CONFIRM there puts the loadout on in place (the host swaps the gun, parts, halo
    and frame; a fresh life's health and kit; no respawn). The screen says "Gun range: you wear it as soon as you
    confirm", and the ESC menu's LOADOUT row says AT ONCE. Team deathmatch and free-for-all keep the next spawn.
- **REARVIEW's mirror is cheaper** (the user: "too many fps"). All of it is in `frames.ron`:
  - a 256 x 86 picture (was 384 x 128) at 12 Hz (was 20), cut at 50 m (was 60);
  - `shadows: false`: no shadow cascades for its camera. Bevy builds the sun's cascades for every active camera;
    `drop_mirror_cascades` empties the mirror's after they are built, so no shadow pass is rendered for it and its view
    samples no shadow map (lit). This was the largest cost. A body in the shade behind you is lit in the mirror; the
    occlusion stays the eye's.
  - `mip_bias: 1.0`, a texture LOD bias for its camera. Bevy has no per-camera geometry LOD bias (visibility ranges
    are measured from each camera's own position), so the far plane is the mirror's geometry cut.
  - no MSAA, no debanding.
  - **A key toggles it:** the new REAR-VIEW MIRROR action, N by default (N was free), next to Settings > HUD >
    REAR-VIEW MIRROR, the same switch (saved with the settings). It has a row on the Keybinds tab (COMBAT).
  - Not measured: no agent runs the game (the user plays it), and the disks were full while this was built. To
    measure: `VETF_PERF=1` with the mirror on, then off (N).
- **The mouse wheel no longer switches weapons** (the user: "the wheel gun switch should not be a thing, it messes up
  the zoom"). Next and previous weapon are unbound by default; the wheel is the scope's zoom (and jump, wheel down).
  1 / 2 / 3, the weapon wheel (Q) and the actions stay; the actions can be bound to keys. **Settings version 4** takes
  the wheel off next and previous weapon in an older file, from either slot; keys bound to them stay.
- **Leaving a game no longer closes the app** (the user: "stop hosting closes the game still"). STOP HOSTING (and a
  client's LEAVE MATCH) removed the level at once, but the state only changes on the next frame: the leave's own frame
  still ran the match's systems, and `showhome_kit::finish_kit_mips` (and the rest of that chain) read the missing
  level and panicked. The level now goes when the menu comes up (`net::drop_level`, on entering the main menu); a
  rejoin, which never leaves the connecting screen, drops it at once.
  - Pinned by a headless test of the whole app (`app_tests.rs`: every game plugin, as `main` adds them through
    `add_game`; no window, no GPU backend, real UDP on localhost). It stops hosting the range twice (hosting again in
    between), stops from a team deathmatch lobby, has a client leave a host's game while the host plays on, and stops
    with `--hub`. Each must land on the main menu, offline, with the app running. The test failed on the old code with
    exactly that panic.
- Pinned by tests: the range's layout, picks and no limit (`loadout`, `server`, `menu::copy`, `hud`); AT ONCE in the
  ESC menu; the mirror's cheap numbers and their check (`vetf_sim::frame`); the keybinds table holding every action
  once and fitting its card; the version 4 migration.

## 81. No sun under a roof: interior volumes shut out the sun; the plant, houses, church and shops get theirs (2026-10-13)
DIRECTION_LOG 31 ("the underground still feel lit by sunlight it should be darker"). The ShowhomeFull basement's deck
is flat surfaces at z 0 (pours, pavers, the park lawn) over a one-sided soffit at -0.25. The kit's flat-ground rule
(`showhome_kit::stops_casting`: an extension mesh at most 3 cm tall with its top at or below 0.1 m) stops all of them
casting, so only the 25 cm edge rings, the beams and the services under the deck did: the sun fell through the deck
onto the garage floor in stripes. The interior volume (section 48) only scaled the ambient. The extraction map's
Showhome slot (ShowhomeFull in the world frame) had no volume at all, so its basement had the outdoor ambient too.
- **Sun occluders** (`render/interior.rs`, `interiors.ron` `sun_occluders`): every volume that does not say
  `occlude_sun: false` gets a shadow-only shell: a 30 cm slab under its top face and a 30 cm wall inside each side
  face, 3 cm in from the faces, with its openings cut out (box subtraction). The boxes are on render layer 29, which no
  camera draws; the level's sun is on layers 0 and 29 (`level_sun`, at the three sun spawns), so they only cast its
  shadow. Daylight falls in through the openings (the ramp, the open foundation, a shop front, a door) and nowhere
  else, whatever the art's ceiling does. The deck's own surfaces still cast nothing (the flat-ground rule keeps its
  shadow-pass saving); the shell is the basement's ceiling for the sun.
- **The sun follows the camera** like the ambient: deep inside a volume the sun's illuminance is `sun` times its
  outdoor light (`LevelSun::outdoor_lux`, which a future time of day writes), blended back near the openings over
  `blend_m`. The basement: ambient 0.10, sun 0.25. Looking out of the garage, the daylight reads dimmer, never brighter.
- **More in the data:** a map can `include` others in the same design frame (extraction includes ShowhomeFull, which
  includes the Showhome v3 core); a volume can have a `frame` (a box turned about the vertical); `layout_rooms` makes
  one volume per room of a layout report (WERVIK TOWN's 32 open shops, the shop front each one's opening). The edge
  blend now comes in from the four side faces only (a crouched eye is no longer "near the floor face").
- **Every covered space checked:**
  - ShowhomeFull basement: shell, ambient 0.10, sun 0.25 (on ShowhomeFull and the extraction map).
  - Self-storage block (ground floor, hall, upper floor): shell, sun 0.25-0.4; the office (windows all round) lets
    the sun in through its windows (sun 0.7).
  - The water plant: the pump house's wet well is a basement (shell, ambient 0.10, sun 0.2); the blower house, the
    press shed, the workshop and the chemical store have no windows (shell, ambient 0.2-0.3); the control building,
    the pump hall, the gate house and the boiler house let the sun in through their windows (ambient 0.3-0.45, sun
    0.6-0.75). The screen annex is a roof on columns: outdoor light.
  - The container park: the covered bays under the ring deck (open on the courtyard side all along, so their back
    half gets ambient 0.45), the underpass (ambient 0.25, open at both ends) and the e-waste shed (open to the south).
    The deck slab and the fill are solid boxes and cast; the sun comes in from the open side, a little way.
  - Houses: the core's four homes and the two north garages (Showhome v3, so ShowhomeFull and the extraction map
    too), the extension's three homes and its finished apartment block. Homes blend in from every side
    (`edge_blend_m` 1.5), ambient 0.35-0.4, sun 0.7-0.75, windows let the sun in; the garages are shut (shell,
    ambient 0.2).
  - WERVIK (TEST)'s two shops: shell (the sun only through the shop fronts), sun 0.6. WERVIK TOWN: the church's
    tower (shell, ambient 0.18), nave, transept (its portals the openings) and choir (shell, ambient 0.3, sun 0.5) in
    the church frame, and the 32 shops. Its shut houses are player clips (no interior).
- Not changed: the shadow cascades' reach (section 48 already covers the garage), the sun's biases (Bevy's defaults;
  the shell's 3 cm inset keeps a deck or facade on a face out of its shadow).
- **Pinned by** `render/interior.rs`: the basement dims the sun (deep inside, at an opening, outdoors); every point
  under the deck is shut to the sun, by rays against the shell and against the map's own collision, while the open
  foundation, the ramp and the deck stay in the sun; the occluders are placed with the map on their own layer and go
  with it; includes, frames and box subtraction; the plant's buildings, the container park's covered spaces, the
  houses and the church sit on the maps' floors, and every town shop's back is interior light with its front and the
  street outdoors.

## 82. Dense smoke, thin gas, no decals on the viewmodel (2026-10-13)

The user, after a playtest (DIRECTION_LOG 32): "i test this with the decals on the garages but like when i move to close
they look like they show/render on my gun and arms", "the smokes should look more dense", "the gas less dense should not
be used as a smoke".

- **Decals never draw on the gun, the arms or a player** (`build_decals.rs`, `MapDecalMaterial`).
  - **The cause:** map decals were Bevy's forward decals. Bevy draws a forward decal's quad with the depth test off
    (`CompareFunction::Always`) and fades it only by how far, along the decal's normal, the surface seen through each
    pixel lies from the quad (`depth_fade_factor`, 0.6 m here). That reach goes out of the wall as far as into it. The
    viewmodel has no camera of its own: it is real geometry 0.1 to 0.9 m ahead of the eye, squeezed only across the
    view (`render::viewmodel_lens`). So within about a metre of a wall decal, the gun and the arms were within the
    decal's reach and took its paint, and so did anyone (or any prop) standing at a decal.
  - **The fix:** our own decal material (`MapDecalExt`) runs Bevy's forward-decal shader unchanged (fade, parallax)
    but keeps the depth test on (reverse-Z `GreaterEqual`, no depth write). A decal now paints only what lies at or
    behind its quad, which floats `DECAL_LIFT_M` (4 cm) off its surface: the surface and its relief up to that height
    still take it as before, and anything standing in front of the quad hides it, as it would hide any surface.
    Every map decal goes through `render_decals` (Showhome v3's garages and streets, the worksite, any map, and every
    decal placed in the build editor), so this holds everywhere. It costs nothing: fragments behind the gun are
    dropped by the depth test before they are shaded. The viewmodel's look and cost are untouched.
  - **What is left:** only what is pushed into the wall itself, within 4 cm of it (the last centimetres of a barrel
    poking into the wall), is still behind the quad. Relief standing more than 4 cm proud of where the decal was
    clicked no longer takes it (it used to be painted up to 0.6 m out).
  - **Pinned by** `build_decals` tests: the pipeline keeps the depth test and the forward-decal shader; the CPU mirror
    of the rule (`decal_coverage`) on the playtest case, walking up to a 1.2 m wall decal from as close as the capsule
    allows, straight on and at an angle, from the hip and aimed: no point of the gun or the arms more than 4 cm off
    the wall takes it (Bevy's decal painted more than 50 of them), while the wall and its shallow relief still do; a
    ground decal under a player never paints their legs or body.
- **A smoke grenade is a wall of cover** (`render/throw_fx.rs`, `throwables.wgsl`, `throwable_fx.ron` `smoke`).
  - **The look:** each puff is now drawn as `thickness` (4) puffs' worth of smoke: in the shader its alpha `a`
    becomes `1 - (1 - a)^4`, and then the cloud's density thins it (so a thinning cloud still fades out evenly). The
    middle of each puff closes up; its outer edge stays soft (the outer tenth of a puff stays under a tenth opaque).
    It costs nothing on the GPU: the same cards at the same sizes. The puffs also fill more of the dome (`fill` 0.95,
    was 0.9; `base_bias` 1.6, was 1.8, so two thirds of them are still in its lower half), its rim is less thin
    (`rim_thin` 0.3, was 0.45), and the clear bubble round the eye inside a cloud is smaller (`near_fade` 0.35 to
    1.0 m, was 0.5 to 1.4 m).
  - **How dense** (a CPU model of the shader, `smoke_transmittance`, on HIGH at full size): through the middle from
    outside at body height about 0.03 % shows through on average (was 3.4 %) and under 15 % in the rare chink (was up
    to 69 %); over the head about 2.5 % on average. Inside at eye height, 4 m out about 8 % shows (was 34 %) and 6 m out
    4 % (was 25 %). Through the thermal sight a cloud looks as before (its puffs as painted), and so does a 40 mm
    blast's passing smoke.
  - **The sight rule** (`throwables.ron` `smoke`; the bots and the markers use it): its dome and `sight_chord_m`
    (1.2 m) are unchanged. With the new look, a line the rule hides lets about 5 % through on average and about one
    line in 25 is more than half see-through, all at the soft rim (the old look: 20 %, and one in six). A graze it lets
    past (under 1.2 m inside the dome) shows 60 to 73 %: the rule lets go inside the look's soft edge. One number
    changed: `sight_min_density` 0.35 → 0.25. The denser look stays a wall longer as the cloud thins: at 0.35 its
    middle is still 92 % shut, and the bots would already see through it; at 0.25 it lets about a fifth through, as
    the old look did when the old rule let go. No replicated type changed.
  - **Pinned by** `render::throw_fx` tests: `a_smoke_is_a_wall_of_cover` (the middle on every preset, over the head,
    inside, against the old look), `the_look_agrees_with_the_sight_rule` (hidden lines, grazes and the thinning
    threshold on every preset, against the old look), `thickness_closes_the_middle_and_keeps_the_edge_soft` (and the
    thermal and blast exceptions); the shader-compile test; `vetf_sim` `smoke_blocks_sight` (the threshold).
- **The gas is a thin haze, not a smoke** (`throwable_fx.ron` `gas` and `status`).
  - **The look:** each gas puff is faint (`opacity` 0.08, was 0.7), in a brighter, more saturated toxic green-yellow
    (`tint` 0.42, 0.70, 0.10, was a dark olive 0.25, 0.33, 0.06) so even a thin layer reads as a danger zone, with
    twice the glinting motes (`motes` 40 to 120 per preset, `mote_alpha` 0.9). The same puffs, so no GPU cost; the
    motes are specks. Through the whole width of a cloud in the open (about 15 m) at body height, about half of
    what is behind it shows (the old gas showed nothing: it was a smoke); from inside, about three quarters 6 m out.
  - **In it** (`status`): you know you are in it (the tint, `gas_tint_alpha` 0.24, was 0.28), but a target stays
    readable: lighter grime (`gas_grime_alpha` 0.35, was 0.7) and a blur that only softens (`gas_f_stops` 4 focused
    at `gas_focus_m` 2 m, about a pixel at 20 m; it was f/0.6 at 1.2 m, a smear past arm's length).
  - **The rules:** unchanged. The gas never blocked sight in the simulation: `ThrowWorld::sight_blocked` (the
    bots) and `ThrowView::veiled` (the markers) only look at smoke. The damage, the fill and bots walking out of it
    are as before.
  - **Pinned by** `render::throw_fx` `the_gas_is_a_thin_haze_not_a_smoke` (on every preset, through it and from
    inside, against the old look, the colour and the in-gas view), `vetf_sim::gas` `gas_hides_nothing` (sight through
    a full cloud and out of it; a smoke in the same place hides) and `throwables` `markers_see_through_gas`.
- **Not verified here:** how it all looks and feels in a match (the user playtests): the decal at the gun on every
  gun, the smoke's look from outside and inside, the gas's colour against each map. The numbers above come from a
  CPU model of the shaders without their noise and drift, which move the chinks around.

## 83. Lighting pass: a LIGHTING STYLE switch, VIBRANT toward the concept art (2026-10-13)

DIRECTION_LOG 32: "yes do the lighting pass". After the texture pass the flat light, pale sky and grey haze kept the
maps from the concept art.

- **One source.** `lighting.rs` + `assets/data/lighting.ron` (written 2026-10-10, never wired) now light every map:
  the level's sun (colour, lux, direction, shadows), the sky light (`GlobalAmbientLight`), the distance fog, the sky
  box (brightness, image), the clear colour, the tonemapper, exposure, post saturation and a bloom factor, per map
  (range, Showhome, Showhome v3, ShowhomeFull, extraction, WERVIK (TEST), WERVIK TOWN) and per style, with a default.
  Gone: the hard-coded suns in `render.rs` and `showhome_v3.rs`, the fog in `render.rs` and `showhome_kit.rs`, the
  sky brightness const, the extraction manifest's sun (still in the manifest for the tools) and `view_distance.ron`'s
  extraction fog. `build_live.rs` never existed: the file no longer claims a live reload.
- **The switch.** Settings > Video > QUALITY, under TEXTURE STYLE: **LIGHTING STYLE (VIBRANT / ORIGINAL)**, default
  VIBRANT, saved with the settings. Live: `apply_lighting` writes only what differs (the level sun's
  `LevelSun::outdoor_lux`, colour, shadows and rotation; the ambient; the view camera's fog, sky brightness,
  tonemapper, exposure, post saturation, clear colour), the kit swaps the sky box once the new one is a cube map (the
  old stays until then), `video.rs` scales the bloom. The rear-view mirror copies the tonemapper, exposure and clear
  colour. ORIGINAL is each map's old look value for value (pinned by a test).
- **VIBRANT** (towns: Showhome, v3, full, Wervik): sun linear (1.0, 0.82, 0.62) at 10 500 lux (was (1.0, 0.84, 0.66),
  9000), elevation 48 (was 54), same azimuth 188; sky light sRGB (0.7, 0.8, 1.0) at 460 cd/m2 (480 on the Wervik maps;
  was (0.9, 0.92, 1.0) at 900): the shadow side drops from about 160 to about 70-110 sRGB on a cream wall, warm sun
  against cool shade, never black; fog sRGB (0.66, 0.82, 1.0) x1.6 (a light clear blue, was the grey-blue (0.66, 0.76,
  0.86)) from 150 to 700 m (was 80-420; full 160-800, Wervik 150-750, WERVIK TOWN 300-1300 (was 220-900)); a vibrant
  copy of the painted sky (`maps/showhome_v3/sky/sky_cube_strip_vibrant.png`, recipe in its PROMPT.md: a clear blue
  gradient behind the same clouds, made cream-white) at 1600 (the original at 650); post saturation 1.15.
  **Extraction:** sun (1.0, 0.84, 0.64) 10 500 lux (manifest: (1.0, 0.86, 0.7), 9500, 48 degrees), sky light 640 for
  the forest floors, fog the same blue from 260 to 1400 m (was 200-1400: the far end still hides the far LODs and the
  edges), post saturation 1.0 (its vibrant textures already carry the colour; 1.15 went past the concept art).
  **Range:** near neutral for aim training: sun (1.0, 0.96, 0.9) 9500 lux, same direction, sky light 700, a clear blue
  background (0.56, 0.74, 0.98) with the fog matched to it from 150 to 700 m, post saturation 1.08.
- **Kept on purpose:** Tony McMapface and EV100 9.7 in both styles (Tony's lifted toe keeps the deeper shadows off
  black; the halos, tracers and smoke are lit for that exposure), so contrast and warmth come from the light itself.
  Only grading that works at every quality setting is used: without bloom the camera has no HDR target, which skips
  Bevy's sectional grading and white balance. No new pass, no SSAO/SSR/volumetrics, the shadow settings unchanged.
- **Interiors stay dark.** The interior volumes' `ambient` fractions are now of the style's `interior_brightness`
  (`InteriorReference`, 900 in both styles; never brighter than outdoors), so the lower outdoor sky light leaves the
  basements, plant and houses as section 81 tuned them. The occluder tests (every point under the ShowhomeFull deck
  shut to the sun, by the shell and by the map's collision; the foundation and the ramp sunlit) run with both styles'
  suns.
- **Pinned by** `lighting.rs`: the file parses and every map has both styles; other names find a map's entry; a map
  without one falls back to the default; ORIGINAL is the old values (suns, ambient, fog, sky, grade, Bevy's camera
  defaults, the extraction manifest's sun); VIBRANT goes the concept's way on every map; switching applies live in an
  app (and keeps the interior light's fog on top); the setting saves and loads. `interior.rs`: the reference keeps an
  interior's light. `settings/tabs/video.rs`: one control per video value (19).

## 84. Showhome v3 (opt): the same map in a fifth of the draws, next to the original in HOST GAME (2026-10-13)

DIRECTION_LOG 33: "we could maybe try to optimize the showroom small map, and show both the unoptimized and optimized
in game". The user runs 270-320 fps on Showhome v3 and close to 500 in Valorant on the same PC (i9-14900KF, RTX 5080).

- **Two entries.** HOST GAME lists **SHOWHOME V3 (OPT)** (`showhome_v3_opt`, tag OPTIMIZED, the v3 thumbnail, TDM, FFA,
  SKYSHOT, LAUNCHERS) right after SHOWHOME V3. It is the same map: `canonical_id` gives it the core's placements,
  collision, doors, spawns, lighting (both styles), interiors, sun shadow reach and minimap, and `build_mode_check`
  inspects it as the core (the same map version hashes). Only its level name differs (`level_id`), so the client and
  the renderer can tell the two apart; the title reads "Showhome v3 Core (optimized)". `Play Showhome v3 opt.cmd` hosts
  it live like `Play Showhome v3.cmd`.
- **A per-map profile, as data.** `assets/data/map_perf.ron` (`map_perf.rs`): a listed map is drawn with its profile,
  every other map exactly as before (all switches off). Only `showhome_v3_opt` is listed:
  - `merge` (cell 32 m): once the kit and the 400 placed props have spawned and settled (every scene in, meshes,
    materials, ground blend and glTF normal strengths applied, 30 quiet frames; a 90 s timeout), their static opaque
    meshes are baked into one mesh per material, part, shadow setting and vertex layout per 32 m cell, off the main
    thread (`map_perf/merge.rs`), and swapped in in one frame. Members are baked as Bevy's mesh shader places them
    (positions through the world transform, normals through the inverse transpose and normalized, tangents through
    the 3x3 with their handedness flipped by a mirror, index order kept so the winding and culling stay). Equal
    standard materials from different prop files (the same glTF name, extras, normal strength and every value) become
    one first (724 -> 266). Kept as they are: doors that swing or roll (25), glass and other see-through meshes (146,
    sorted one by one), the hedge boxes the foliage hides and shows (58), the lawn the grass reads, and meshes alone in
    their cell and material (216). The merged meshes keep the components the kit's systems read (part, glTF material
    name and extras, normal strength, shadow flags), so bullet marks, the texture and lighting styles, the parallax
    preset and the flat-ground shadow rule treat them as before.
  - `drop_kit_lights`: the houses' 24 glTF lamp lights were exported at the scene origin, over 700 m from the houses
    with a 7 m range (pinned by a test): they lit nothing. They are left out.
  - `settled_scans`: the kit's per-frame systems stop rescanning what they have handled: the hedge check (every kit
    mesh's names, every frame), the glTF normal strengths, the parallax depth targets (every kit mesh, and each target's
    texture-style height path built as strings, every frame) and the 169 decals (cloned and re-posed every frame).
  - The build editor (F8) refuses the merged map: edit Showhome v3.
- **What it spawns** (`map_perf::census`, headless whole game, HIGH preset, VIBRANT; the test prints the table):

  | | Showhome v3 | (opt) |
  |---|---:|---:|
  | entities | 18 317 | 12 104 |
  | mesh entities / drawn | 7 668 / 7 526 | 1 479 / 1 337 |
  | unique meshes | 3 518 | 1 034 |
  | triangles drawn | 1 266 791 | 1 266 791 |
  | shadow casters (triangles) | 6 879 (889 210) | 979 (889 210) |
  | lights | 25 | 1 (the sun) |
  | standard materials in use (equal to another) | 777 (499) | 360 (82) |
  | ground / grass / foliage / decal materials | 47 / 2 / 1 / 16 | the same |
  | textures, estimated GPU memory | 186, 2 156 MiB | the same |
  | alpha-blended / alpha-masked meshes | 150 / 66 | the same |
  | parallax meshes (triangles) | 2 738 (283 862) | 181 (283 862) |
  | ground blend meshes | 621 | 67 |
  | hedge shells, cards; lawn chunks, layers, triangles; tufts | 58, 58 103; 8, 14, 7 696; 49 998 | the same |
  | decals | 169 | 169 |
  | main world per update (headless test build, median) | about 7.9 ms | about 2.8 ms |

  The main world's time (the host's simulation, the game's systems, Bevy's visibility passes; no render world in a
  headless run, and the test build's game code is opt-level 1, so release is several times faster) split by switch:
  the settled scans about 1 ms, the merge about 4.5 ms. The render world's per-entity work (binning, batching and
  drawing per view and per cascade) shrinks with the entity count but is not measured headless.
- **Where the frame goes** (for the Valorant gap): the frame is CPU-bound (`render/executor.rs`), and per mesh entity
  both worlds pay for each view and shadow cascade: 5 900 of the 7 500 came from 400 props of about 15 sub-meshes each.
  Inherent: Bevy's per-entity and per-system overhead, the host running the server in the same app, real-time sun
  shadows (2 cascades on MEDIUM, every caster in the far one), a depth prepass that is always on here (the decals need
  it). Left alone because they would change the look: parallax (283 862 triangles, 12 layers and 4 relief steps on
  HIGH, sampled at mip 0 at every distance), the alpha-tested hedge cards and the 14-layer lawn shell (overdraw), the
  shadow reach, uncompressed RGBA8 textures (2.2 GB estimated; the five 4096 px TRELLIS car textures alone 427 MiB),
  no prop LODs (the catalog's `lod1` files are unused) and no occlusion culling for the furnished interiors.
- **Pinned by** `map_perf/tests.rs`: the profile parses (the built-in copy, unknown switches rejected), only the
  optimized core has one; the entry sits next to the core with its thumbnail and modes and the core's lighting (both
  styles), interiors and shadow reach; the kit's lights are over ten times their range from every kit mesh; and, on the
  real map in the headless game, the optimized core spawns no more than the original on every census count, draws the
  same kit (per part, shadow setting, material name and values: the same triangle counts, areas and centres) in VIBRANT
  and again after both styles switch to ORIGINAL (no vibrant image left on either). `map_perf/merge.rs`: baking matches
  the shader's placement (non-uniform scale, a mirror, zero normals), only one layout merges, unindexed members.
  `vetf_sim`: the optimized core loads the core's collision, spawns, doors and kit under its own name; it inspects as
  the core. The perf probe's JSON (`VETF_PERF=1`) carries the census (in a real run it can count only what the main
  world keeps: textures and the foliage's meshes live in the render world only).

## 85. SCRAP CLAW: melee only, faster, energy for a speed burst and a claw guard (2026-10-13)

DIRECTION_LOG 30 built SC2, the first scrap robot (`frames.ron` `scrap_claw`: a crane claw for a left arm, a heavy
swipe on Melee, one-handed guns); DIRECTION_LOG 34 (the user: "melee only, maybe we make it a faster bot ... energy
... like how mana works in lol but fast ... like genji ... swing it claw in front of him to block bullets, but should
not be constantly ... later on we could disable these abilities and just make it more tanky for a zombie wave
shooter mode") makes it a melee frame.

- **Melee only** (`frames.ron` `melee_only: true`; `FrameSpec::melee_only`). No guns: `check_gun` refuses every gun
  in every slot (`GunRefusal::MeleeOnly`), and a variant that fixes guns puts the player on the default frame. The
  host turns guns away rather than refusing the loadout: the choice always names a PRIMARY, so that gun rides along
  stowed (never drawn, fired, aimed, reloaded or checked; it weighs nothing for the speed and costs nothing: the
  frame pays for its halo only), its parts are dropped and PRIMARY 2 and the sidearm are emptied. The loadout screen
  shows the claw (CRANE CLAW, MELEE ONLY · NO GUNS) where the gun tabs go, a panel of what the claw does where the gun
  preview goes, no attachment, magazine, stats or ammo cards and no gun slots, and counts the halo's points only. No
  gun shows in first or third person. **Throwables stay** (smoke, gas, molotov, EMP, knife, grenade: they are not
  guns; the user may veto this). **Primary fire swipes** (held: again as soon as the cooldown allows) as the Melee key
  does, unless a throwable is in hand.
- **Faster:** `move_speed_mult` 1.1 (10 % on the ground over its frame's base; no gun weighs on it, so it is faster
  still than a STANDARD frame carrying a rifle).
- **Energy** (`frames.ron` `Claw` `abilities`: `energy`, `burst`, `guard`; `None` switches all of it off, the hook
  for a later zombie-wave mode that wants a tankier claw instead): a 100-point pool, refilling 0.6 s after the last
  spend, empty to full in 3 s. State in `ClawState` (`spent`, `refill_wait`, `burst`, `guard`, `guard_rest`,
  `blocks`, `spent_out`), stepped first in the player's tick (`ClawState::step_abilities`) so the burst and the guard
  change that tick's speed; predicted by the owner, replicated to everyone in `PlayerItems`. Running the pool out
  stops an ability until its key is let go.
- **Speed burst** while the frame's ability key is held: **Signature (E)** (the frames' ability slot in the bindings;
  X stays the ultimate, a press; Signature was unused and leaves LATER), sent held as `InputFrame::ability`. +45 %
  ground speed, draining 66.7 a second (1.5 s from a full pool), from 10 points; not behind a raised guard. Its tell:
  a hydraulic hiss and a puff of steam from the robot's back; the body leans 16 degrees forward over the spine.
- **Claw guard** while the aim button is held (a melee-only frame has no sights; hold or toggle as the ADS setting
  says): the claw raised in front of the chest and chin, jaws shut; 25 energy a second, 6 per bullet it stops, 70 %
  speed, no swipe while it is up, up in 0.12 s, and 0.5 s of rest once it drops; it needs 10 points to rise. **The
  host decides the blocks:** with the guard up the pose history records the frame's `guard_hitbox` profile
  (`hitboxes.ron` `claw_guard`: the hanging claw's box gone, the raised forearm and claw one box tagged `guard`, fitted
  to sc2.glb's guard pose by a vertex test). Each bullet or pellet of a claim is checked on the victim's pose rewound
  to the shooter's view (`hitbox::guard_blocks`): if the first box its line meets is the guard box and the shooter is
  within 50 degrees of the robot's facing either side, it is blocked: no damage, the energy cost on the host's state
  (the owner's prediction rolls back to it), sparks and a metal ring for everyone (`GuardSpark`). From the side or
  behind the raised claw is an arm. Above 1.55 m the head is open. Explosions, fire, gas, knives and swipes are not
  blocked (bullets only).
- **HUD:** an energy bar where the ultimate meter sits (SCRAP CLAW has no ultimate): the Signature key's cap, the
  pool, ENERGY / BURST / GUARD, dimmed while too low to start either; no number.
- **Presentation** (`render::claw`, `player_anim.ron` `claw`): the guard pose blends up and back down; the free right
  arm (Rain's clips hold a rifle: her hand hardly moves) hangs beside the hip and swings opposite the right foot; in
  first person the right hand rests low on the right, bobbing with the stride, and the claw rises into view as the
  guard. Sheet: `art/briefs/player_robots/models/sc2_claw.jpg`.
- **Wire:** protocol 35 (the claw state's energy fields, `InputFrame` / `PlayerInput` `ability`, `GuardSpark`).
  Settings keep version 5 (Melee on 5, DESIGN_DELTAS 80's wheel change is version 4).
- **Pinned by** `vetf_sim` `claw_tests` (the numbers; the drain, the pause and the fast refill; the burst's +45 % and
  its 1.5 s limit and the spent-out key; the guard's rise, drain, block cost, drop and rest; the front arc against
  the side, behind and the legs; speed, burst and guard through the player's tick, the stowed gun never aiming or
  firing), `frame_tests` (melee only refuses every gun; the guard needs its hitbox), `vetf_net` (the energy, the input
  and the spark round-trip; a mispredicted guard rolls back), `server` (the host turns the guns away and charges the
  halo only; the guard's split of a claim: front blocked, side and behind not, rewound to when the shooter saw it,
  pellets each), `render::rain` (the guard box holds the raised claw's vertices; the burst leans the head forward; the
  free hand hangs), `render::claw`, `frames::claw_hud`, `frames::claw_fx`, `loadout::model` (the draft goes melee
  only).

## 86. Range modes: stations, target bots, the range round, aim drills, the grenade yard, holo boards (2026-10-13)

DIRECTION_LOG 35: "strafing bots, just standing still bots, maybe choose how far they can spawn, a mode for asualt
riffel and a mode for snipers"; a mode "like the gun range in valo just randomly spanwing bots that are only one shot
kill with headshot and should have a scoreing board and how many bots are left in this round"; "the smaller ranges can
maybe have more aimlab like shooting experinces"; "a place to test the nades"; the scoreboard "can be a hologram".
Layout direction: one main range (lanes, distance and strafe drills, AR and sniper modes, the round) with smaller side
ranges (the aim drills). Design: `design/systems/RANGE_MODES.md`. Code: `vetf_sim::drill` (the rules, engine-free) and
`val_etf/src/range/` (host, view, boards, menu). Data: `range_modes.ron`, `range_stations.ron`. Protocol 36 (34 is
main; 35 is the robots round's).

- **Stations, map-agnostic** (the fjord range, which replaces The Yard once it works, only adds its station data).
  `range_stations.ron` lists each map's stations under its map id, in the design / Blender
  frame (x east, y north, z up; `bevy = (x, z, -y)`): an id and name, a kind (`Lane`, `Arena`, `SideRange`,
  `GrenadeYard`), the shooter's `stand` and downrange `facing_deg`, the `console` (F within `interact.ron` reach), the
  holo `board` (centre, facing, size), the `area` (a ground rectangle for lanes and arenas, an upright wall for a side
  range, the yard's rectangle and dummy spots) and the drills it offers. A target's feet go on the floor the level has
  under its spot (a trace down), so stations work on terrain. The fjord range fills the same schema; no code changes.
- **The Yard's 20 stations.** LANE 1-8 (the Range Deck's bays: a console at each bay's monitor, bots within 3.5 m of
  the bay's line out to 300 m, a board floating over the lane at 8 m), THE FIELD (the round: the console in the Range
  Control alcove, bots anywhere on the field, a large board over it at 30 m), REACTION / PRECISION / TRACKING /
  GRIDSHOT A-B (the Aim Lab's eight booths: walls on the reaction panel, before the first precision rail, on the
  tracking band, on the gridshot backing wall) and RECOIL 1-2 (the Recoil Lab's two bays, a wall at 15 m) as side
  ranges, and the new GRENADE YARD north of the movement course (design x 46-90, y 26-66: a throwing pad with its
  console and a resupply crate, a wall corner, a low wall, seven dummies). `maps/range.rs` builds the consoles, the
  yard's walls and pad, and a GRENADE YARD minimap label.
- **Drills** (`range_modes.ron` `drills`): FREE LANE (one bot at a time at your distance and behaviour, endless or
  10 / 20, real damage), ASSAULT RIFLE (20 or 40 bots at NEAR / MID, mostly strafing, each up for the difficulty's
  time, real damage against T2 armor, hands you the Mako), SNIPER (10 or 20 at FAR / LONG, standing, peeking or
  popping up, up 1.6x longer, T2, the Warden), RANGE ROUND (30, 15 or 50 bots at random spots over the field, two at a
  time, each up briefly: **a headshot kills, body shots never do**: they count as hits, lower the headshot share and
  leave the bot up), GRIDSHOT (three orbs live on a 5 x 3 wall grid, a hit one replaced at once in another cell,
  30 / 60 s), TRACKING (an orb drifting across the wall on a smooth path, eight hits per orb, 30 / 60 s), MICROFLICK
  (30 / 50 small orbs, one at a time anywhere on the wall, each up half the difficulty's time), REACTION (15 / 30 orbs,
  each after a random 0.8-2.5 s wait, near the wall's middle: the board's AVG is the reaction time).
- **Behaviours:** STANDING; STRAFING (A-D legs of 0.8-3 m at up to 5 m/s with a smoothstep's accelerate and brake,
  0.05-0.35 s pauses, never more than 3 m from its spot or out of the area); PEEKING (behind a 1.3 x 2 m hard-light
  panel: hidden 0.5 m behind its edge, out 0.9 m past it; only what is past the edge can be hit); POP-UP (rises out of
  the ground in 0.25 s, holds, sinks 2 m; hit only while up); MIXED. All are deterministic curves of the time since
  the spawn and a seed (`vetf_sim::drill::motion`), so every client poses every target itself.
- **Distances:** NEAR 8-16, MID 16-32, FAR 32-56 (the fjord arena's pad rings, DIRECTION_LOG 36), ARENA 8-56, LONG
  56-150, EXTREME 150-300, TUNNEL 300-500 (the fjord's tunnel), WHOLE FIELD 8-500 m, or CUSTOM (MIN / MAX in 5 m
  steps). A spot: a distance even over the part of the band the station's field reaches, then a sideways offset even
  across the field there (0.8 m in from its sides). A field may list **pads** (`Field(min, max, pads: [(x, y, z)])`:
  the fjord arena's pop-up pads, platform and tower): then bots appear only on the pads in the band, on the pad's
  surface, strafing at most 1 m either side. A band a station does not reach is greyed in its menu.
- **Difficulty** (EASY / NORMAL / HARD): a target's time up (4.0 / 2.6 / 1.7 s, before the drill's `up_mult`), motion
  speed (x0.75 / 1 / 1.3), the gap before the next spawn, and orb size (x1.25 / 1 / 0.8).
- **Kill rules:** `AnyHit` (orbs), `Headshot` (the round), `Hits(n)` (tracking), `Player` (the gun's own damage with
  falloff, zone, ammo and what walls left of it, through the picked armor tier's halo into a player's zone health:
  real times to kill; ARMOR NONE / T1-T4 in the menu).
- **A run:** START (a 3 s countdown) → running → done (results stay) → START again or RESET; STOP ends it early (no
  best). A bot up past its time escapes (it counts against you). Every target downed refills a magazine
  (`run.kill_refill_mags`), as a kill does in a match. The owner walking 45 m from the station's mark for 6 s, or
  leaving, ends the run.
- **Scores:** points per kill, head kill, hit and escape, a fast-kill bonus, weighted by accuracy x (0.5 + 0.5 x
  accuracy) (all per drill in the data). Boards and the HUD show SCORE, BEST (the owner's best this session on the same
  drill, distance, behaviour, difficulty, round or time and armor), KILLS (x / N), BOTS LEFT, HS % (head hits / hits),
  ACC % (hits / shots fired during the run; a shotgun shot counts once), the clock and AVG (spawn to down). **No ammo
  anywhere** (pinned by tests on the board's and the HUD's text); MAG CHECK EXACT stays the only exception.
- **Controls:** looking at a console within reach shows `[F]  LANE 3  ·  FREE LANE` under the crosshair (the game had
  no interact prompt on screen; `interact.rs` computed one nobody drew). F opens the station menu (`Screen::Station`:
  cursor free, the game runs on, Esc closes): DRILL, DISTANCE (+ MIN · MAX for CUSTOM), BEHAVIOUR, DIFFICULTY, ROUND /
  TIME / ORBS, ARMOR, USE THE <GUN> (on by default), then START, STOP, RESET, CLOSE. Mouse only; the wheel is untouched.
  The yard's menu: DUMMY ARMOR and RESET DUMMIES.
- **The drill's gun:** START with USE THE MAKO / WARDEN on puts the player's own loadout with that gun (default parts;
  their ammo where it fits, else standard) on at once and keeps it as their loadout, as the range's CONFIRM does
  (section 80).
- **Multiplayer (host-authoritative):** one replicated `RangeStation` per station (setup, phase, clock, tally, best)
  and one `DrillTarget` per target (id, station, owner, shape, base, facing, sideways axis, motion and seed, spawn tick,
  state, armor, cover, a dummy's readout), sent only when they change. `StationRequest` (client to host: START with a
  setup, STOP, RESET, the yard's armor and reset). The host checks every request (a live run is its owner's or the
  host's to stop; a setup must fit the station). Each station runs one player's drill; several run at once; one run
  per player (starting another stops the first); others watch the boards. **Only the owner can hit a run's
  targets** (everyone else's bullets pass through, so nobody spoils a score); the yard's dummies are everyone's.
- **Hits:** a shot at a target is an ordinary `ShotClaim` with the target's id as the victim (`0xD211 << 48 | station
  << 32 | serial`). The client tests targets with players (`client::fire_claims`) at the tick it draws them;
  `range::host::resolve_target_claims` takes those claims out before the players' are resolved, waits for the shot
  like a player's claim, and checks them with the same rules: `hitbox::validate_claim` / `validate_pellets` now take
  anything that can be rewound (`hitbox::Rewind`: a player's `PoseHistory`, or a target posed from its motion), plus
  the cover check. The shooter gets the usual `HitConfirm` (marker and sound; a target's marker stays at the hit
  point).
- **The grenade yard:** throwables refill at once inside it (to `yard.kit`: 3 smoke, molotov, hand grenade, EMP,
  gas, 2 knives; never fewer than you carry). Dummies (armor T2 by default) take each throwable through the player
  rules: a frag's blast (its reach and line of sight), fire and gas pulses, a thrown knife (`HostThrows::dummies` makes
  them bodies the grenades and knives meet), the EMP's stun; and bullets. Each shows over it its halo and health left,
  the last four hits (`-40 SH -21 HP  FRAG TORSO`) and IN SMOKE (its chest in a dense cloud), IN GAS, BURNING,
  STUNNED, DOWN; a downed dummy stands again after 3 s. The thrower gets hit markers. The throw line works there as
  anywhere.
- **Holo boards:** each station's board is a UI tree drawn by its own camera into a texture, shown on an unlit,
  over-bright, alpha-blended quad (it blooms) with teal text on dark glass, tiled scanlines and a slight flicker
  (calmer while a run is live). The camera draws only on the frames after its station's numbers change (ten times a
  second at most), boards past `board.draw_m` hide. Idle boards say READY / F AT THE CONSOLE. A **HUD counter** (top
  centre) shows the owner's live numbers, and the result for 5 s after a run ends.
- **The targets' look:** a bot is its hitboxes drawn as hard-light blocks (what you see is what you hit), warm orange
  with a brighter head, a halo ring in its armor tier's colour; dummies bone-grey; orbs teal; peek panels teal glass.
  Downed or escaped ones shrink away over 0.45 s. No art yet: an art pass can replace them.
- **Not yet / not verified:** bests last for the host's session (not saved to the profile); no sounds of their own
  (the hit and kill cues play); the range minimap picture is the cached one (run `make_minimaps -- range` to draw the
  yard on it); nothing here was seen running (the user playtests): the boards' look, the text sizes on the textures,
  the flicker and the menu's layout are untested by eye.
- **Pinned by** `vetf_sim::drill::tests` (the data and The Yard's stations; the design frame; random spawns inside the
  band and the area, also on a tilted field; strafe room, top speed, pauses and determinism; faster difficulties;
  peeks and pop-ups; tracking inside the wall under its speed; a headshot kills in one and body shots never do; real
  damage through armor; only the exposed part can be hit; the host's rewind check on a moving target; the round's
  countdown, two-at-a-time spawns, bots-left counter, escapes and end; escapes by difficulty; stop, reset and walking
  away; an endless lane; gridshot's cells; tracking's hits and flick escapes; scores, the fast bonus and bests; setups
  checked against the station; the yard's dummies), `maps::range::tests::range_stations_fit_the_yard` (consoles where
  the data says, open floor under every spawn, the yard's dummies), `vetf_net` (`range_modes_roundtrip`, protocol 36),
  `range::host` (the yard's top-up, hit markers, the drill's gun, ids), `range::view` (readouts, fading, the cover's
  place), `range::board` (idle and round boards, no ammo words, clocks, texture sizes, the flicker's range),
  `range::menu` (the console in reach, the menu's rows and picks, the HUD's lines).

## 87. The fjord range: the gun range on the ice moon at deep polar night, replacing The Yard (2026-10-13)

DIRECTION_LOG 35 and 36 (the user's answers to the phase 1 plan, `design/maps/range/FJORD_RANGE.md`): deep polar
night, an animated aurora, a 300 m field plus a lit tunnel to 400 and 500 m, a 46 x 60 m arena, four indoor drill
rooms, the grenade yard by the cliff, the whole course on the shore, snow and ice as their own surfaces, and the fjord
range replacing The Yard.

- **The level** (`vetf_sim::maps::fjord_range`, `fjord_range()`): code-built like The Yard, in its design frame
  (origin the main firing line's centre, x east, y north, z up), with a grid index (1608 brushes).
  - Kept from The Yard: the Ready Room (10 spawns), the deck's 8 bays (3.5 m), the Recoil Lab, the 32 x 305 m field
    and its lane gear.
  - New:
    - the HQ shell round the Ready Room, with west and east halls;
    - snow berms with 12 flood masts;
    - the north cliff with the **tunnel** (18 x 8 m, its end wall at 512 m, the 400 and 500 m lines);
    - the **sniper nest** on the deck roof (z 4.3, a ramp up through the roof, spots over bays B2-B5 that each see
      every tunnel target);
    - the **side hall**: a corridor and four indoor rooms, 12 x 35 m, with two booths each;
    - the **arena** (46 x 60 m, a raised roofed stand, 24 pads at 8-56 m including a platform and a tower, 9 cover
      pieces);
    - the **grenade yard** (throw deck and balcony, open-top kill house, lob wall, blast pit, launcher plates);
    - the **course**, The Yard's whole loop moved 50 m east: its jet gap is a 3 m water inlet with steps out;
    - the mountainside and the fjord. Their collision steps every 2 m along the cliff foot and the waterline, so the
      art's smooth faces stay within a metre of it. The water is a bullet-only sheet under a player clip.
  - Static target positions: `fjord_targets()`. The 300 m line moved to the flanks so the tunnel's window stays
    clear. Minimap areas: `fjord_areas()`.
  - New looks: Snow, Ice and Rock.
- **Drawn** as an authored-map snapshot over the code-built level (`fjord_range::preview`, the `showhome_v3::load`
  path, `is_fjord` in `is_showhome`). It gets the kit systems: mips, the sky box, the `map_perf` merge (profile
  `fjord_range`: 32 m cells), interiors and lighting. It skips the Showhome's ground arrays. Bullet marks use the
  collision's looks (the kit stands on it).
- **The art kit** (`assets/maps/fjord_range/src`; procedural, no image-to-3D):
  - `export_brushes` writes the level's brushes.
  - `build_kit.py` (headless Blender 5.2) dresses every brush in place with world-planar UVs. It adds the cliff faces
    (noise relief, snow caps) with the tunnel portal, the tunnel's lining and ribs, the fjord, shore ice and the
    far-mountain ring (an alpha-cut painted band).
  - It also adds the emissive details: teal and amber strips, lit windows, graphite pilasters, holo lane lines to
    100 m, amber distance lines, flood heads, the scoreboard's frame on two pylons, and the grenade yard's distance
    arcs and blast rings.
  - Output: 248 meshes, about 15 k triangles and 24 `M_FJ_*` materials, each with its `phys`, merged per material in
    64 m cells, in one `kit.glb` whose images are named external files.
  - **Textures:** 13 tiling surfaces, the mountain band and the night sky, from Krea2 (`gen_textures.py`:
    text-to-image, no LoRA, the wrapper's `--tileable`). The raw images are gitignored in `_work`; prompts and seeds
    rebuild them.
  - `process_textures.py` makes the 1024 px albedo and normal maps, the band's skyline alpha, and the sky's cube strip.
    The sky gets a crescent planet and three moons painted in from the hub's body art; the suns' twilight sits on the
    NE horizon under the planet.
- **The night:**
  - **Lighting** (`lighting.ron` `fjord_range`):
    - VIBRANT is the chosen deep night: a faint cool NE glow (650 lux, the only shadow caster), sky light 90, a navy
      fog from 300 to 2200 m (the 500 m line keeps its contrast), saturation 1.12 and bloom x1.4.
    - ORIGINAL is a plainer, lighter night.
    - Exposure is 9.7 in both, as every map.
  - **Lamps and aurora** (`val_etf::fjord`, `data/fjord_range.ron`):
    - 52 unshadowed lamps, each given as lux at a distance (lumens = lux x d² x 4π): 12 field floods, the tunnel's
      lines, the bays' downlights, the arena, the yard, the course, the Ready Room, the side rooms and the Recoil Lab.
    - The **aurora** is three curtain bands on a sphere that follows the camera (880 m, inside the far plane),
      additive, unlit and without fog. Their texture slides and their brightness breathes: two material values per
      band per frame.
  - **Interiors** (`interiors.ron`): the Ready Room, the side hall, the deck under its roof, the Recoil Lab and the
    tunnel are lit rooms (shares of the 900 interior light) against the dark.
- **Stations** (`range_stations.ron` `fjord_range`, written by `design/maps/range/diagrams/make_fjord_stations.py`),
  25 in all:
  - 8 lanes;
  - the field, from the deck roof;
  - 4 nest spots with pads over the field (60-300 m) and in the tunnel (310-500 m: the TUNNEL band under the roof,
    where a plain field's 30 m trace would start in the rock);
  - the arena on its 24 pads, its board the scoreboard;
  - the 4 rooms' 8 booths (gridshot, flick, tracking, reaction) and the Recoil Lab's 2;
  - the grenade yard (11 dummies).
- **build_mode_check** passes: `map_manifest.json`, `collision.json` (the brushes as convex volumes) and
  `placements.json` (the spawns) are written from the code by `export_brushes`, and a test keeps them equal to it. The
  build editor refuses the map (it has a merge profile).
- **Snow and ice surfaces:**
  - physical ids `snow` and `ice`: they stop bullets; collision documents and the materials spec accept them;
  - impact kinds Snow (white powder off the soil's puff) and Ice (pale chips, the glass's star crack), as atlas
    aliases;
  - footsteps processed from the game's gravel and concrete steps with ffmpeg (`make_footsteps.sh`).
- **THE gun range** (`vetf_sim::maps::GUN_RANGE`):
  - The main menu's GUN RANGE hosts the fjord range.
  - It is the ice moon's map in the registry, with a thumbnail from concept 09.
  - `is_gun_range` keeps the RANGE mode with no lobby for it and for The Yard.
  - The Yard has left the registry (HOST GAME, the ship console); `--host range` still builds it until its code goes.
- **Pinned by:**
  - `maps::fjord_range::tests`: spawns; the tunnel's distances and walls; every target seen from the bays and the
    nest; the nest's ramp; doors; heights; the inlet's steps; shore and cliffs; the slide tunnel; the zipline;
    stations, pads and dummies on walkable ground; the deployed kit and its materials; the build-mode files; the
    brush budget.
  - `maps::fjord_range::stations`: the modes' own checks.
  - `fjord::tests`: data, lux to lumens, the aurora's geometry, snow and ice surfaces, and hosting the map headless.
  - `lighting::tests::the_fjord_range_is_deep_polar_night`; the registry, menu and console tests.
- **Not yet / not verified:**
  - Nothing ran in a window except the look-dev shots (the user playtests).
  - Lamp levels, the aurora's brightness (unlit, so its exposure response is a guess), the snow's brightness under
    the floods, the mirror-quilted textures' repetition on the cliffs, and the merge's draw count in a real frame are
    for the playtest.
  - Static targets (gallery, core line) still spawn only through the range modes.
  - The tutorial is a plan (FJORD_RANGE.md section 7).

## 88. The range after its first playtest: one main range, simple close boards, consoles you use in the world (2026-10-13)

DIRECTION_LOG 37: "the big range not each lane hast to be a range, it should just be one, the holo should be closer and
the consols dont show for half of them, concosle can be more like this and the point halo much simpler", with a
reference screenshot of another game's range console and score board (function and layout only; ours is our own,
in the fjord's style). Code: `vetf_sim::drill` (`console`, `run`), `val_etf/src/range` (`console`, `board`, `menu`,
`host`). Data: `range_modes.ron` (`console`), `range_stations.ron` (`fjord_range`, from
`design/maps/range/diagrams/make_fjord_stations.py`, which this round owns). Protocol 37.

- **One main range.** The fjord's 8 lane stations and the field station are now ONE station, MAIN RANGE (an Arena):
  one console on bay 5's bench, one board, the whole field from 8 to 298 m (so the deck offers no TUNNEL band; the
  nest does). Its owner shoots from any bay; the drill, distance, behaviour and difficulty are set once for the whole
  range. The nest's four spots are one SNIPER NEST station. The fjord now has 15 stations (was 25).
- **Several players: one run at a time, no queue** (the simplest rule that fits). Whoever starts a station's run owns
  it; while it counts down or runs nobody else can start it or change its options (`StationState::may_configure`),
  the console says IN USE with the owner and the clock, and only the owner (or the host) can stop it. Once it is done,
  stopped, or its owner leaves or walks off, anyone can set it up and start it. Others' shots still pass through the
  run's targets.
- **Why half the consoles did not show:** a console was only ever an interact point in the station data; the map had
  to build a body for it. The Yard's builder got console brushes (section 86), but the fjord's level was written from
  the older Yard code: only its side-room booths have a console box (`fjord_range.rs` builds one beside each pad), so 8
  of its 25 stations had a visible console and the other 17 (the lanes, the field, the nest, the arena, the Recoil Lab,
  the yard) pointed at empty air. Not a mesh, culling, interior or `map_perf` problem. **Fix:** the game draws every
  station's console itself, from the station data, on every map (`range::console`), so a console never depends on the
  map's geometry. The old booth boxes stay (the map's); the new consoles stand in front of the pads.
- **The console** (all sizes and colours `range_modes.ron` `console`): an angled screen (0.62 x 0.38 m, sloping 40
  degrees from flat) at bench height about 0.85 m in front of the shooter's mark, in a dark graphite frame with a cream
  hood over it, a cream back and a teal strip under it. Where a bench is under it (the main range, the Recoil Lab) it
  sits on the bench on a dark plinth; elsewhere on a cream column with a dark foot. Its screen is a UI drawn into a
  texture by its own camera (as the boards are): the station's name and state (READY, STARTS IN 3, the clock with the
  owner's name when it is someone else's run, DONE), one big button (START; STOP for the owner; IN USE; RESET DUMMIES
  in the grenade yard), a finished run's numbers (score, kills, HS %, ACC %, AVG), the option rows with − and +
  (DRILL, DISTANCE, BEHAVIOUR, DIFFICULTY; TIME or ORBS for the orb drills; DUMMY ARMOR in the yard;
  `vetf_sim::drill::console`), ALL OPTIONS and a LOOK + F hint. Teal on dark glass with scanlines; the item under the
  crosshair lights cream. It redraws only when it changes, within 30 m.
- **Using it:** the view ray meets the screen within `interact.ron` reach; the item under the crosshair lights up and
  the HUD prompt says what F does (`[F]  START`, `[F]  DISTANCE +`, `[F]  IN USE`). F works it: START with the setup
  the console shows, STOP, or an option stepped. A stepped option is the station's (`StationAction::Configure`, the
  host checks it and refuses it while a run is on), so everyone's console and the board show it. ALL OPTIONS, or F on
  the console off its items, opens the full menu (custom distances, round sizes, armor, the gun) as before. Stepping
  wraps round, skips the bands a station does not reach and the drills it cannot run (the nest has no AR mode now: no
  band of it reaches the nest's pads), and gives a new drill its defaults (the difficulty kept).
- **Boards, closer and much simpler.** Every board but the arena's (it stays on the scoreboard frame over the
  backstop) hangs a few metres ahead of its mark and over its eye: the main range's 7 m ahead over the lanes (4 x 1.2
  m), the nest's 6 m ahead, the booths' 4 m ahead, the Recoil Lab's 4 m, the yard's 3 m off the throw deck. A board
  shows **SCORE** and **REMAINING** (TIME for timed or endless drills, START IN during the countdown) as two big
  numbers, the drill's name and phase over them (READY, GET READY, DONE, STOPPED) and the best score small under them;
  the yard's DUMMIES and ARMOR. Nothing else: no owner, setup, HS % or ACC % on it.
- **The results card:** for 5 s after a run, the HUD's counter becomes a results card: the drill, DONE or STOPPED,
  SCORE and BEST, then KILLS (or HITS), HS %, ACC % and AVG. The console's screen keeps them until the next setup.
- **On the wire:** `StationAction::Configure(Setup)` (protocol 37; 36 was main's range modes).
- **Pinned by:**
  - `vetf_sim::drill::tests`: the main range runs one player's drill at a time (start, options and stop refused for
    others, free once done); console options step round, skip unreachable bands and drills, keep valid setups.
  - `maps::fjord_range::stations`: the fjord's stations (one main range, no lane stations); consoles in front of their
    marks at bench height, clear of what they stand on and in sight; boards a few metres ahead, over the eye, in sight.
  - `range::console`: the screen faces the shooter and rays find its items; every station's console is a whole prop
    standing on its floor (bench consoles on the main range and the Recoil Lab); the screen's words (START, STOP, IN
    USE, locked options, results, the yard); **every station gets a visible console** (the spawn system in an app).
  - `range::menu`: F on console items (start, step, stop, one run at a time) and the prompt's words; the results card.
  - `range::board`: the two numbers, the countdown, NEW BEST, a timed drill's clock, no other words.
  - `app_tests::the_main_range_runs_one_players_drill_at_a_time`: on the fjord range over the network, the host's run
    on the main range refuses a joined client's start, option and stop; the client runs the nest meanwhile; after the
    host's stop the client sets the main range up and takes it over.
- **Not verified:** nothing ran in a window (the user playtests). The console's look in the game, its screen's text
  sizes, the board's numbers at their distance, the crosshair-on-screen feel and the plinth on the bench are untested
  by eye; a Blender look-dev render of the console (the same parts and sizes, a mock of its screen) is the closest:
  `design/systems/range_console/console_three_quarter.jpg` and `console_shooter_view.jpg`.
  The consoles have no collision.

## 89. The fjord range's art pass: strata cliffs, painted rock and soft snow, a modular HQ and deck (2026-10-13)

DIRECTION_LOG 37: "the map feels kinda cheap". The quality bar is the theme B concepts, the fjord's night concepts
and the Showhome v3 kit's level of detail, within 700 k triangles. The user added: "like the mountain textures for
sure dont work and snow textures". So the rock and the snow were redone from scratch, alongside the HQ.

- **Rock and snow textures** (`assets/maps/fjord_range/src/gen_textures.py`, Krea2 text-to-image, no LoRA):
  - **rock** (`fj_rock2`): painted, stylized strata (big flat planes, cool blue-grey, lighter upper edges, navy cracks);
  - **snow** (`fj_snow2`): soft and clean, gentle blue shading, a few glints, no swirls or blotches;
  - also new: trodden snow, ice, cream panel, graphite, concrete, sandbag fabric and a lit room interior for the
    windows (every window shows a different slice of it);
  - procedural: hazard stripes, a signs atlas in the game's Barlow lettering, a steam plume.
  - **No mirror tiling:** the old wrapper's mirror quilt made the kaleidoscopes the user saw. Each texture is now
    generated plain, its large-scale light and dark taken out, and made to wrap by a **minimum-error cut** across
    each axis (`process_textures.py`). Its overlap is cut along the seam where the two sides agree best, so there is
    no mirror and no ghosting.
  - **Variation the texture cannot give comes from vertex colours,** which the game multiplies in (every kit mesh has
    COLOR_0):
    - the snow ground's tint drifts over 30-50 m, and paths are trodden blue-grey;
    - each strata band's rock is lighter at its top edge and darker under the ledge above;
    - the bands alternate cool and warm.
- **The landscape** (`kit_terrain.py`):
  - **Strata cliffs** along the art's cliff foot: a stack of rock bands (5-11 m, gently tilted) with big flat facets
    and snowy ledges between them. Buttresses and bays swing the face up to 13 m in or out, and tops vary from 45 to
    115 m.
  - A **snow drift** at the foot hides the collision's 2 m steps.
  - The **tunnel's mouth** is cut out and framed by a portal.
  - **One faceted heightfield** covers everything round the site: the mountainside behind the cliffs, the slopes
    south of the site where the cliffs fade, and the far shore across the fjord, rising to snow-capped mountains up to
    2 km out. It is clamped under the cliff faces and never crosses the tunnel. Its faces are snow or rock by slope.
  - **The site's snow ground** is every snow slab tessellated at 2 m, with:
    - soft lumps (at most 10 cm, never under the collision);
    - drifts against walls (22 cm at the wall);
    - trodden paths between the doors and areas;
    - flat ground where lines are painted and people shoot (the field, the arena, the yard, the course, the pad).
  - **Snow banks:** the berms, the field's ends and the arena's backstop are wind-shaped mounds, flat on top (people
    stand there), with a low drift toe.
  - **Water, shore and floes:** water out to the fjord's mouth, a snow bank over the shore's steps, shore ice and
    about 70 floes.
- **The built kit** (`kit_buildings.py`): every brush is dressed face by face, and faces another brush covers are left
  out.
  - **Exterior walls:** cream panels between chamfered dark pilasters, a dark plinth and cornice, recessed windows with
    lit interiors and teal strips. The HQ adds big corner blocks, a slatted hangar door over the landing pad (its ring,
    cross and edge lights), entrance portals, canopies, roof plant with fans, vents with steam, antennas with a
    beacon, a dish, rails and wind-drifted snow along the roofs' edges.
  - **Interiors:** a dark wainscot, cream panels, an acoustic upper band, a teal dado strip, and ceilings with light
    panels.
  - **The deck:** beams at every divider, a front beam on four columns, a light bar over each bench (the bay lamps
    moved under them), the amber firing line, and dividers (dark frame, cream panel, teal strip).
  - **The tunnel:** a chunky lit portal, a ribbed lining, teal strips, ceiling lights, and gantries with lamps over the
    400 and 500 m lines.
  - **The side rooms:** dark target walls with a holo frame, booth counters and corridor lockers.
  - **The arena:** chamfered cover with caps, teal lines and hazard ends; lit pads with dark rims and glowing corners;
    the stand's railing (posts, rail, glass) and downlights; the scoreboard's frame.
  - **The grenade yard:** concrete panel walls with joints and copings, dark door and window jambs, sandbags, jersey
    barriers, the blast pit's rim and rings, and the throw arcs.
- **Props** (`kit_props.py`): each box of the level's new prop list (`vetf_sim::maps::fjord_range::props`, exported
  beside the brushes) gets a piece built inside it, so the collision matches the art.
  - Benches, dividers, deck columns, flood masts (a tapered mast, a lamp head and a junction box), lane markers and
    distance posts with number signs.
  - In the Ready Room: the weapon and halo walls, loadout benches, mannequin pads, the holo ops table and wall screens.
  - On the HQ: roof parapets, plant units, vents and canopies.
  - Booth counters, lockers, cover, the arena's platform and tower, sandbags, jerseys and plate posts.
  - Crates and cases, and 24 small snowy pines at the cliff foot and by the shore.
  - The props that bring their own collision were added to the level for this pass: columns, roof units and vents,
    parapets, canopies, counters, lockers, sandbags, barriers, crates, cases and pine trunks.
  - Cable runs, area signs and steam have no collision.
- **The game:**
  - The fjord's camera culls at 2.5 km (`data/fjord_range.ron` `camera_far_m`; Bevy's projection is infinite
    reverse-Z, so the far plane only culls; other maps keep 1 km). The aurora moved to 2.3 km, behind the mountains.
  - Seven lamps were added: downlights under the two canopies, a wash over the hangar door and the pad, and four
    wall-washers at the HQ's south and side facades, for 59 in all.
  - The side rooms' old console boxes are gone (the game draws consoles from the station data, section 88).
- **Numbers:**
  - The kit is 264 k triangles in 332 meshes (phase 2: 16 k in 258).
    - Built: 55 k.
    - Land: 210 k (the snow ground 86 k, the mountainside and far mountains 63 k, and the cliffs, banks, shore and
      water 61 k).
  - It uses 39 `M_FJ_*` materials and 31 textures. Each mesh is one material in a 128 m cell (the far terrain uses
    256 m cells, and the runtime merge keeps them).
  - There are 1747 collision brushes and 59 lamps.
- **Pinned by:** `maps::fjord_range::tests::every_kit_prop_has_its_collision` (each prop's box is a brush) and
  `the_kit_is_deployed_and_dressed` (the art pass's materials), plus `fjord::tests` (the far plane on the hosted map,
  the aurora inside it).
- **Not verified in play:** apart from six fixed look-dev shots, nothing ran in a window (the user playtests). Blender
  review renders (Cycles, a night light close to the game's) and those shots are the closest:
  - `art/briefs/fjord_range/phase3/`: rock and snow before and after at close, 20 m and 200 m
    (`before_after_rock.jpg`, `before_after_snow.jpg`), the areas (`review_*.jpg`), the new textures, and the six
    in-game look-dev shots (`lookdev_*.jpg`, the game's own lighting).
  - In the game, the snow's brightness under the floods, the rock's tint under the deep-night light, the window
    glow, the merge's draw count, and how the 2.5 km cull feels are for the playtest.

## 90. Landfall Valley: the names, one version per map, and the ground pass (2026-10-13)

DIRECTION_LOG 38: "could we fix the terrain on the extraction map now? make sure we only how one version of the map
in the game, and give it a proper name ... lets pause [the POIs] just fix the terrains and like the bridges and so,
then we can already use the map". No POI was added or changed.

- **Names** (ids unchanged, so saves, tests and the build tools keep working):
  - `extraction` is **Landfall Valley** (still tagged WIP: the raid is not in yet). `showhome` (the v2 map) is **Model
    Row**, `wervik_town` is **Old Haven** (WIP).
  - **WERVIK (TEST)** and **Showhome v3 full** have no card in HOST GAME or on the ship console. `--host wervik` and
    `--host showhome_full` still load them, and Landfall Valley still loads `showhome_full`'s content in its hot zone.
    Showhome v3 and Showhome v3 (opt) both stay for the FPS comparison.
  - The Esc menu, the Tab scoreboard and the lobby's settings row showed the map's id ("EXTRACTION", "SHOWHOME"); they
    show its name now (`showhome_v3::map_title`), like the minimap, the loading screen and RECENT. HOST GAME's help no
    longer says "on Showhome" for every map.
- **The audit** (`assets/maps/extraction/src/audit_terrain.py`, `data/audit_report.json`) samples what the game draws
  and collides with, and names every problem with its position. Before this pass it found, among others:
  - **the highway's asphalt buried**: the 34 m ribbon sampled the ground only at its edges, which the 1 m grid had
    already bent down onto the slopes, so the terrain stood up to 17 cm over the asphalt along most of the deck;
  - **steps at the decks**: the Dirt Bridge's west end 32 cm down (the Showhome slot's flat ground reaches its
    bridgehead) and its east end 26 cm up; the Weir's 30 and 38 cm (more than the 35 cm step); the Road Bridge's 5 cm;
  - **the overpass**: its gravel drawn flat, up to 22 cm off its sloping collision, an end 12 cm under the ground,
    and the highway's mesh-fence clip standing across its west end, an invisible wall;
  - **the underpass**: a hedgerow and the same fence clip across its portals, the highway's median and barrier hulls
    diving into the cut and through the tunnel, its slab up to 33 cm under the drawn deck;
  - **hedgerows** running into the river (one right across it), across the Old Road at U1, the storage road, the
    lanes and the paths (18 crossings, with solid hedge collision); 35 shrubs and trees on roads and 21 in the river;
  - **roads and paths**: terrain through the paths by up to 49 cm (ditches and hedge banks), 22 junctions with two
    ribbons at the same height (z-fighting), kerbs as floating strips with no face, the plant road's bed burying the
    plant's gate apron (40 cm), a hedge bank's ridge through the container park's yard, hay on roads and banks.
- **The fixes, in the build** (`terrain.py`, `build_map_data.py`; `assets/maps/extraction/NOTES.md` "The ground pass"):
  - every road and path has a bed, level across and flat past its surface; paths cross ditches on culverts and cut
    hedge banks; a road meets a POI's yard and the Showhome slot at their levels;
  - the highway deck is flat to a gravel shoulder (a straight gravel strip over the land cover's 1 m steps);
  - **decks**: terrain.py sets each deck's ends (where its road crosses them, on the bank tops) and its level
    (`terrain.json` `crossings`: the river bridges at the bank tops, C1 at the Showhome slot's 0, the Weir at the
    plant's yard, the overpass at its road's own levels) and gives each end a landing; the road holds the level onto
    the deck. The Old Road's asphalt and markings now run across C2, and the Forest Track's gravel across O1;
  - ribbons are fitted over the ground (no point under it) and ranked in height (a main road over a street over a
    track over a path); kerbs and pavements have faces;
  - the highway's furniture stands on its deck profile (over the U1 cut too), U1's slab follows the deck, and the
    fence opens where a road crosses the corridor's edge (O1, U1);
  - hedgerows open for every road and path and stop short of the river and the highway; nothing is planted on a
    road, a deck or the river's riprap; hay keeps off roads and banks and reaches the ground on a slope; fence rails
    follow the ground; the greybox cars got wheels.
- **Cost:** the static kit went from 537 k to 551 k triangles (+2.6 %: the gravel tracks' extra row, the shoulders,
  kerb faces, wheels, fence rails); 5317 collision volumes (was 5412: hedge pieces gone); 11 200 plants (was 11 342).
- **Pinned by:** `maps::extraction::ground_tests`: `roads_paths_and_the_highway_lie_on_their_ground` (the kit's road
  surfaces against the terrain and what is under them), `the_decks_meet_their_roads_and_banks_level`,
  `a_runner_sprints_across_every_bridge` (the movement code over C1, C2 and O1, both ways: it found the overpass's
  fence clip) and `nothing_stands_on_a_road_a_deck_or_in_the_river`.
- **Left as found** (POI work is paused): paths that run up to the substation's fence, the forester's hut, the market
  garden's shed and the plant's gate house; a pylon leg on a farm path; the land cover's 1 m steps between classes
  (field and forest edges, seen mostly from above). The audit's other remaining `fix` lines are surfaces hidden under
  floors or in walls (the pump house, the U1 walls' tops in the embankment, the jetty's piles).
- **Not verified in play:** apart from six fixed look-dev shots (`lookdev_*.jpg`: the highway, C1, U1, O1, the Weir,
  C2, in the game's renderer), nothing ran in a window. Blender review renders (Cycles, the game's 1 m terrain,
  VIBRANT) are in `assets/maps/extraction/renders/landfall/`: `<view>_vibrant_before.jpg` and `_after.jpg` for 31
  spots, `sheet_crossings.jpg`, `sheet_highway.jpg`, `sheet_roads.jpg` and `overview_sheet.jpg`. How the crossings
  feel at a sprint and a jetpack's height, and the terrain LODs over the roads at range, are for the playtest.

## 91. The version line, accounts without a server, and the launcher's own look (2026-10-13)

DIRECTION_LOG 39: "can we make it ingame shows the same number like the launcher? can we make the laucher good
looking, have an account page where use can delete and watch their data, (are name chances possible? maybe we work
with id's and use a display name) can they move their account to other devices? how do we make sure it can only be
online one at a time?" Then, on the launcher: "dont use same art in launcher like in game pls". The design is
`design/systems/ACCOUNTS.md`. Code: `crates/vetf_account` (new, shared by the game and the launcher),
`val_etf/src/social/{account,service,wire,book,history,ui/profile,ui/friends}.rs`, `val_etf/src/config.rs`,
`vetf_launcher/src/{account,stage,core,settings}.rs` and `vetf_launcher/src/gui/`. Data: `social.ron` (`account`).
The game's match protocol is unchanged (still 37); the friends protocol keeps its ALPN.

- **The version line.** Every release gets a `version.txt` next to the game exe (hashed in the manifest), and the
  launcher also passes `SHARDLINE_VERSION` when it starts the game, so releases from before this change show their
  number too. The main menu reads "v0.1.5 · Bevy 0.19 · lightyear 0.30". A build that did not come from a release
  (`cargo run`, `make_dist.cmd`) says "v0.1.0-dev".
- **IDs and names.** The ID is the account key (today's `identity.ron`, so every player keeps their ID and friend
  code; nothing to migrate). The display name changes any time, in the game or on the launcher's ACCOUNT page, with
  the same rules (`vetf_account::names`, checked against `first_run::validate_name`). Friends see a new name on
  their next presence poll. Friend rows, request rows, blocked rows, "add from a match" rows and the friend request
  toast show the short ID (`SLF-7Q3M…K2PD`) next to the name.
- **Newest sign-in wins** (ACCOUNTS.md section 4).
  - Each PC has a random device id (`device.ron`). Starting the game is a sign-in: the presence endpoint reads the
    account's **beacon** first, then makes a record signed by the account key whose `seq` is one above everything it
    knows and at least the clock in ms (a hybrid logical clock). Ties break on time, then device id, the same way
    everywhere.
  - The beacon is a pkarr record on the n0 relay under a key derived from the account key, so only the account's
    PCs can find it. The running game reads it every 60 s and writes its record at sign-in and every 30 min. The
    pkarr timestamp is set above the stored one, so a PC with a slow clock can still replace it.
  - Friends pass records on: a presence question carries the asker's record and the newest one it holds for the
    player asked; the answer carries the answering PC's record and the newest one it holds for the asker. These are
    optional JSON fields: older builds ignore them, and tests check old and new messages both ways.
  - A valid newer record from another PC signs this PC out (`account.ron` `signed_out`): the presence endpoint stops,
    a toast says "Signed in on another PC", and COMMS > PROFILE > ACCOUNT shows it with **SIGN IN HERE**. A match in
    progress is untouched (it runs on its own session keys). Two copies of the game on one PC share a device id and
    never sign each other out.
- **Moving an account** (launcher > ACCOUNT).
  - **Pairing code:** SEND shows `XXXX-XXXX-XXXX` (50 random bits and a 10-bit check, 10 minutes, one use).
    Argon2id stretches it into a rendezvous Iroh key the old PC listens as (ALPN `shardline/transfer/1`), a proof key
    (the new PC proves it knows the code, so a relay that sees the rendezvous id gets nothing) and a seal key
    (XChaCha20-Poly1305 on top of QUIC's TLS). The new PC installs the bundle and signs in; the old PC marks itself
    "moved".
  - **Backup file:** Argon2id (64 MiB, 3 passes) with XChaCha20-Poly1305, the header as associated data; at least 8
    characters of password. Import replaces the PC's account after a confirm, and the PC becomes the active one.
  - The bundle holds the key, profile, friends, history, settings, loadouts, recent games, hotbar and the newest
    sign-in record. It never holds `device.ron`.
- **Delete my data.** Every player whose game knows you is sent a signed `forget` (friends, requests and the players
  in your history). An updated game takes you off every list, keeps a block but erases its name, and replaces you
  with FORGOTTEN in its history; an old build answers `bad`. Then the wipe runs: the whole game config folder, the
  launcher's personal files, and the install folder's log and caches. The release key and the installed game stay.
  The page says plainly that copies elsewhere can't be forced.
- **The launcher holds off while the game runs.** The game holds `game.lock` in its config folder, and the launcher
  changes no account file while it is held. A `--profile` launcher gives its game its own config folder
  (`VETF_CONFIG_DIR`), like a second PC.
- **The launcher's look** is its own, not the game's art, shapes or frames:
  - graphite surfaces with soft rounded corners;
  - one ember accent (`#FF6A2B`) for PLAY and main actions, with the game's teal only as an echo for online and ok;
  - Windows' Segoe UI, read from the system font folder at run time, never shipped;
  - a mark (a shard cut by a line) and a PLAY backdrop, both drawn in code (no image files, no Krea2).

  The layout is a header (wordmark, account, game version), a navigation rail (PLAY, NEWS, ACCOUNT, NETWORK, LOG,
  PUBLISH), a big PLAY, release notes on PLAY and NEWS, and a compact PLAY-only view when the window is small. The
  publisher's tools are unchanged: BUILD & PUBLISH, Build friend launcher, and the zip path with OPEN FOLDER and
  COPY PATH. Paths show as `%APPDATA%` and the like, never the Windows user name, and the default name stays
  UNKNOWN. The launcher is now version 1.1.0.
- **Installing** (the user: "can we isntall it on pc with shortcut? maybe an install.exe?"). The launcher installs
  itself; there is no separate installer (`vetf_launcher::setup`, the Windows shell through the `windows` crate's
  `IShellLinkW`).
  - **First run from anywhere else** (Downloads, the unzipped zip): a dialog offers INSTALL. It copies the launcher
    to `%LOCALAPPDATA%\SHARDLINE\launcher\`, writes its icon (`SHARDLINE.ico`, the mark drawn in code), makes a Start
    Menu shortcut "SHARD∕LINE" and, ticked by default, a Desktop one, then restarts from the installed copy.
    Self-update keeps updating that copy. RUN WITHOUT INSTALLING keeps working, and the choice is remembered.
  - **PLAY > This PC** shows the install with CREATE SHORTCUTS and UNINSTALL. UNINSTALL removes exactly what
    `install.json` lists (the shortcuts, the icon, the copy); the running copy is deleted a few seconds after it
    closes. Game files and the account stay: ACCOUNT > Delete my data removes them, now with a box for the installed
    game.
  - **Per user only:** the user's own Start Menu and Desktop (known folders, so a OneDrive Desktop works), never
    machine-wide, no admin rights. A `--profile` launcher installs into its own folder, with a shortcut named
    after the profile. A file name can't hold "/", so the names use "∕" (U+2215, a division slash).
  - **Publisher:** `Launcher - publisher.cmd` builds, copies to `%LOCALAPPDATA%\SHARDLINE\publisher\`, runs
    `--create-shortcuts --publisher` (Desktop and Start Menu "SHARD∕LINE Launcher (publisher)") and prints each step.
    `Launcher.cmd` starts the installed publisher launcher and builds it first if it is missing. PUBLISH has CREATE
    SHORTCUTS.
  - The window has the mark as its icon.
- **NEWS shows every release** (the user: "can the news show all notes?"). Newest first, as cards with the version,
  the date, the notes, and NEWEST and INSTALLED tags.
  - **Where the notes come from:** each new manifest carries a `history` list (version, date, notes) of the earlier
    releases, at most 100 of them with 16 KB of notes each (`manifest::history_for`). When the publisher publishes,
    the list is built from every manifest the launcher knows and the histories those manifests carry, so it chains
    from one release to the next.
  - **Backfill:** the publisher's PC still holds the 0.1.4 and 0.1.5 manifests (the store keeps two versions), so the
    next release carries their notes. The notes of 0.1.0–0.1.3 are not on the PC any more and are skipped.
  - **Compatibility:**
    - The manifest format stays 1.
    - The field is optional and left out when empty.
    - Launchers 1.0 and 1.1 verify the signature over the signed JSON text and then parse it without
      `deny_unknown_fields`, so they ignore the history.
    - Manifests without a history show the notes they have.
    - Tests cover both directions, using the old launcher's own parser.
- **Screenshots:** `shardline_launcher --shots <folder>` renders every page with made-up data (no network, no files
  touched). The 13 pictures are in `design/ui/launcher/`, including the INSTALL dialog.
- **Pinned by:**
  - `vetf_account` (24 tests): backup round trip, wrong password and edited file; transfer over loopback, wrong
    code, a dialer without the code; the takeover rule, the clock skew and the ties; beacon encoding and timestamps;
    forget signatures; wipe completeness; names; the catalogue.
  - `val_etf` social tests: old/new wire messages; a forget honoured only from the account itself; the book and
    history forgetting; gossip passing the newest record; two local presence endpoints signing the old PC out
    through the beacon and through a friend.
  - `config` and `menu::copy` for the version line.
  - `vetf_launcher::account` (export then import, the game lock, delete, paths) and `stage`/`swarm` for
    `version.txt`.
  - `vetf_launcher::setup` and `icon`:
    - install copies the launcher into a temp folder, and uninstall removes exactly that;
    - real `.lnk` files are written in temp Start Menu and Desktop folders and read back through the shell (target,
      `--publisher`, icon);
    - the known folders are the user's own, never all users';
    - the icon's PNGs sit where the `.ico` says.
- **Not verified in play:** nothing ran over the internet. The pkarr beacon and pairing codes through n0's relays,
  the takeover between two real PCs, and the forget reaching friends are for the playtest.
- **The checks' list grows by one crate:** `cargo clippy -p vetf_account` and `cargo test -p vetf_account` (it is
  also a default member, so a bare `cargo test` runs it).

## 92. Landfall Valley finished around its POIs: highway traffic, fields, paths, banks, bridges, woods (2026-10-14)

DIRECTION_LOG 40: "finish the map, like the path textures tree placement the riverbanks and the bridges the hay or
corn fiels tracktors in the field etc ... finish off the highways with cars etc, like fully, so its is play ready
just leaving out any poi that has to be build". No POI or site was built or changed. Also, no loot container was
placed: the battle royale keeps its loot in files of its own.

The build is `assets/maps/extraction/src/dress.py` (with `dress_mats.py`), called by `build_map_data.py`;
`assets/maps/extraction/NOTES.md` "The finish" has the details.

- **Highway:**
  - The greybox boxes are replaced by 138 catalog vehicles in a stalled-traffic queue behind a crash. An articulated
    lorry is slewed across the northbound carriageway with two burnt cars, a third car, debris and a cone taper
    behind it. The southbound carriageway has a rubberneck queue, and the rest of the highway has a few abandoned
    vehicles.
  - Every 36-52 m a 4.6 m walk-through gap crosses each dense carriageway. 27 of the cars have open doors or boots,
    some caravans are on tow, and luggage lies by the coach.
  - The greybox gantries, median and lamps are the catalog's sign gantries, 222 median barriers and 12 double lamps.
    The edge rails are galvanised beams on posts.
  - The queue is cover, not a wall. `the_stalled_traffic_leaves_ways_across_the_highway` traces a way across each
    carriageway at least every 60 m.
- **Fields:**
  - F_W and the east half of F_SE are cut (a new `stubble` land cover), with 41 round bales in windrows. The new
    combine stands at F_SE's harvest edge with a tractor and tipping trailer; in F_W a tractor and bale trailer
    gather bales.
  - The two maize fields stand as rows of 2.25 m alpha cards, with tramlines to walk. They hide a standing player but
    stop no bullet (no collision).
  - The 51 greybox hay stacks are catalog straw stacks, wrapped silage stacks or groups of round bales.
  - The pasture has troughs. Six field gates have post-and-rail fence either side.
  - The layout's greybox tractor, camper, stalled lorry and wreck are catalog vehicles.
- **Paths:** footpaths, towpaths, field tracks (two ruts with the meadow between) and gravel lanes are textured strips
  with a ragged alpha edge into whatever ground they cross. The bed classes under them, which drew a stepped 1 m band,
  are gone.
- **River:** the riprap stays only near the crossings, the sluice and the plant's outfall. Elsewhere a grass bank meets
  the water with a ragged mud strip and 208 reed clumps.
- **Bridges:**
  - C2 and O1 are in the plant's concrete. C2 has a coping, abutments and four lamps against its parapets (its
    footpaths stay open). Its two greybox wrecks are catalog cars with no open doors, so the walk across stays clear.
  - C1 has boards on stringers, a mid rail and stone piers and abutments.
  - Warning signs stand at the ends of C1, C2 and O1.
  - `a_runner_sprints_across_every_bridge` still passes.
- **Woods:** shrub belts in clumps along every wood's edge (no collision, like the hedgerows' shrubs). The West Woods
  plantation's grid is broken up (2.6x the jitter, 12 % thinned). No plant stands in a new prop.
- **Roadside:** 26 utility poles with wires along the Old Road, signposts at its junctions, benches with bins on the
  towpaths, cones at the underpass. The pylons are galvanised.
- **New props (TRELLIS.2 from original Krea2 references, placeholders per DIRECTION_LOG 11):** `semi_truck`,
  `coach`, `tipping_trailer` and `combine_harvester`. A front three-quarter reference made the long vehicles too
  wide, so they are fitted by height and narrowed (`process_vehicle.py` `VEH_XSCALE`). The lorry is 12.9 m long, not
  a real 16.5 m, and the coach 9.6 m.
- **New textures (Krea2, wrapped with a minimum-error cut):** the path, track, gravel and mud strips, the stubble, and
  the maize and reed cards. They are new files in `textures_vibrant/` and quieter copies in `textures/`; no existing
  texture changed.
- **Draw cost:**
  - Placed catalog props on this map now draw only to a distance by their size (`view_distance.ron` `props`: 70 m
    to 0.8 m, 160 m to 2 m, 380 m to 5.5 m, 500 m to 7 m, larger always). They swap to their LOD1 past 45 m from
    3,000 triangles up, and cast a shadow only from 2.5 m. Loot containers keep no range.
  - Before the finish, every one of the map's 1,209 props drew at LOD0 at any distance: 2.06 M triangles if all were
    in view.
  - Now there are 1,796 props, 587 of them the finish's. They draw 0.65 M triangles around the map's centre, 0.44 M in
    the south-west fields, 1.54 M on the storage road and 1.82 M at the highway crash (all directions, before
    frustum culling).
  - The static kit went from 551 k to 590 k triangles (+7 %: maize cards 16 k, the mud strip 9 k, reeds 4 k, rail
    posts 5 k). Its meshes went from 717 to 706, and its collision volumes from 5,317 to 5,114 (the greybox vehicles,
    gantries, median and hay are catalog props with their own hulls now).
  - Plants went from 11,200 to 12,976 (the edge belts, mostly without collision; 5,338 collide, was 5,264).
  - Distinct catalog props went from 193 to 212 (the instancing batches).
- **Audit:** `audit_terrain.py`'s `fix` lines are the 16 known hidden ones from 90, nothing new.
- **Not verified in play:** Blender review renders only (`assets/maps/extraction/renders/landfall/finish/`,
  `sheet_<area>.jpg`, before and after for each area). Frame time on the highway, the maize's look and overdraw, the
  cards' mip-mapped alpha at range and the mud strip on the bank are for the playtest.

## 93. Battle royale: a test mode for Landfall Valley (2026-10-14)

DIRECTION_LOG 40 and 41. The user: "lets just make a battle royal mode to test the map out, palyers choose frame and
pistol ... a cirlce that closes that does dm outside the cirlce alot, maybe some spawn places it just spawn on the
floor", then: solo first, a drop pod after picking a landing spot, about 15 minutes in 6 phases with heavy damage from
the start, and bots "if its is easy to make the bots move and a bit smarter otherwise no bots". The design is
`design/systems/BATTLE_ROYALE.md`. Code: `vetf_sim/src/royale/` (rules, engine-free and tested), `val_etf/src/royale/`
(the game). Data: `battle_royale.ron`, `br_landfall_loot.ron` (written by `make_br_loot`), the `br_*` boxes and tickets
in `loot_boxes.ron`, `rules.ron` `br` blocks, `maps.ron` mode `br`. Protocol 41 (the inventory 38 and 40, the scan 39).

- **The mode** (`Mode::Br`, `maps.ron` "Battle royale" on Landfall Valley, first in its list; the map seats 24 now,
  TDM and FFA keep their own caps): a lobby like the deathmatches' with MAX PLAYERS, a BOTS stepper (the host keeps
  that many bots; they still give their seats to joiners), CIRCLE SPEED (Slow, Normal, Fast) and MAG CHECK. Variant,
  score, clock, respawn, refill and points rows are hidden there; ADD / REMOVE BOT give way to the stepper.
- **The flow** (`val_etf::royale::host`): START → **pick** (20 s, the whole map on screen, a click picks the spot,
  bots pick near loot) → **drop** (the picks become landings on open ground, spread 14 m apart; every pod falls 10 s,
  brakes and lands; 1.4 s later the frames step out) → **fight** (the circle runs) → **over** once one robot stands
  (or none: a draw) → the end board 12 s → the lobby. Nobody respawns once it is live; robots that fall in one tick
  share their place. A player who joins during a match watches until the next.
- **The drop kit:** the frame and the pistol from the Loadout screen (its SIDEARM, or a pistol main gun; else the
  FP-57 Wren), two standard magazines, no halo, heals or throwables. SCRAP CLAW keeps its claw.
- **The circle** (`vetf_sim::royale::circle`): six phases (wait, then shrink): radii 520, 330, 200, 110, 50, 0 m,
  damage 5, 8, 12, 16, 20, 25 per second; 840 s at Normal, about 15 minutes with the pick and the drop. Each next
  circle lies wholly inside the one before, its centre in the playable area and off the river when it can be.
  **Outside, the damage bypasses the halo** (a field that cooks the frame itself; it goes to the torso, a vital zone,
  every 0.5 s); its kills are "CIRCLE" in the feed. A banded wall stands at its edge; the minimap and the full map draw
  the circle (outside red) and the next one (white) in `minimap.wgsl` (the uniform grew from six vec4s to nine); the
  header reads "CIRCLE CLOSES IN 1:20" over "7 / 16 LEFT · PHASE 2 / 6"; outside, a red screen edge and "OUTSIDE THE
  CIRCLE · -8 HP/S · W 30 M".
- **Pods** (`vetf_sim::royale::landing`): open ground only (not the river's bed or riprap, not on or under a roof, a
  deck or a canopy, not over 22°, room for the pod), the nearest good spot to a pick that breaks a rule (rings out to
  120 m), players before bots. Every client draws every pod from the replicated landings and the drop's clock on the
  host's fall curve (cruise, retro burn over the last 70 m, a 16 m/s impact, dust, the hatch); the dropping player's
  camera chases its pod and holds at the door. Pods are scenery (no collision).
- **Out:** the death screen's button becomes SPECTATE ("OUT · #7 OF 16"); the camera follows the robots still standing
  (the killer first; left and right click switch). The end board: VICTORY or the place, kills, time survived, the
  placings, the clock back to the lobby. The scoreboard no longer pins itself over it (Tab still shows it).
- **Rules:** no bleeding (`rulesets.br`, DIRECTION_LOG 41); kills count, no kill refill, no streak rewards.
- **Loot** through the inventory's world loot API: when the frames step out, the host turns looting on (`LootRules`:
  wrecks on, no map spots) and lays the 354 spots of `br_landfall_loot.ron` as `SpawnLoot` boxes keyed by their ids.
  The `br_*` boxes (SUPPLY CRATE, WEAPON CASE, MEDICAL BOX, AMMO BOX, the rare HIGH-TIER CASE, two ground spots) set
  the heals' rarity so they never roll gauze (Uncommon REPAIR PATCH, Rare SHIELD PATCH, Epic REPAIR KIT, Legendary
  SHIELD CELL) and keep HALO CORE stacks small; their real odds are at the top of `loot_boxes.ron`. The spots stand on floors in
  and around buildings around the map's points of interest (the hot zone 41 each, sites 20, small places 10) and on
  the roads, in the woods and in the fields, 4 m apart. A dead robot's gear stays as its wreck.
- **Bots:** in. The host builds a 3 m walkable grid of the map at the start of a match on worker threads
  (`vetf_sim::royale::nav`: cells on the first floor under the terrain's top, links a body-sized sweep allows; decks
  join the banks; islands known), and each bot walks it (`vetf_sim::royale::bot`): into the circle (the next one 35 s
  before its shrink), 2-5 loot places nearest first, a wander; a jump and a step aside when stuck; strafing at about
  18 m in a fight unless the circle calls. Their aim is the test bots'. At loot places they take `bots.finds` (a gun,
  a halo tier's cores, heals) instead of the players' boxes; it ends up in their wreck. They do not enter buildings, climb,
  zipline or jetpack.
- **Pinned by:** `vetf_sim::royale` (circle phases and containment, damage outside, landing validity and spread on a
  test map and on Landfall Valley, the pod's fall, standings and the last-alive win, the grid and paths on a test map
  and across Landfall Valley's river, bot decisions and walks, the loot planner, every loot spot on open floor of the
  current map, the data checks), `vetf_net` (the new types round-trip), `val_etf::royale` (the drop kit, the bot count,
  the circle's damage, the HUD lines, the outside warning, the map's circle uniforms, spectating, the end board, the
  pod cam, the drop clock, the wall mesh, the loot spots against `loot_boxes.ron`).
- **Not verified in play:** nothing ran in a window. The pick screen's clicks, the pods and their camera, the wall's
  look at range, spectating, bots on the real map (stuck spots, fights), the loot's density and the circle's timing are
  for the playtest.

## 94. The raid inventory, world loot, halo cores and the inventory screen (inventory rollout steps 2-3) (2026-10-14)
DIRECTION_LOG 40 (finish the inventory for the battle royale test, then extraction), 41 (halo cores) and 42 (no halo
over players). design/systems/INVENTORY.md sections 3-9 and 15. Protocol 38.
- **Items and the raid inventory** (`vetf_sim::inventory`, `inventory.ron`): guns (on their parts, a magazine in
  them), parts, magazines (ammo and rounds), loose rounds, healing items, throwables, HALO CORES, rigs, backpacks and
  keys, each with a size in cells and a stack size. A player's `RaidInv`: the gear ports (PRIMARY, PRIMARY 2, SIDEARM,
  RIG, BACKPACK), the halo's cores per body part, the rig's magazine pouches, MED and THROW sockets and pouch grid (the
  frame's hip kit without a rig), the bay, the link pocket and the backpack's grid. Every move is an `InvOp` the host
  runs with `RaidInv::apply` (move, split, quick move, drop, load and unload rounds, take all, unsocket cores, fit a
  part, close), all or nothing; a refusal says why (`Refusal::label`).
- **Part swaps:** a part or magazine dropped on a gun fits it (`InvOp::Fit`); the part it replaces goes to the cells
  the new one came from (the container's, the backpack's), else the player's first free place (rig grid, backpack,
  bay), else the ground. Outside a raid (no stash yet) GUN EDIT picks parts from the armory and swaps at once.
- **World loot** (`world_loot`, the API in its module doc): `LootRules` switches looting on (`--loot` for any match),
  picks the loot spots' modes and what a life starts with (its loadout, or `LootStart::Empty`: nothing but the frame,
  `--loot-empty`); loot spots in a map's placements name a `loot_boxes.ron` box type or a `loot.ron`
  tier table; `SpawnLoot` lays loot from code (airdrops, rewards). Loose items (F picks up into the best place) and
  containers (F opens; the items are searched one by one, `search_s` + `search_per_cell_s`) are replicated entities.
- **Loot boxes** (`vetf_sim::loot::boxes`, `loot_boxes.ron`): a ticket bag per box type (the tickets are the most
  items it can hold; a roll draws N without putting back); each ticket rolls the item type by weight, then the rarity
  top-down (LEGENDARY, EPIC, RARE, UNCOMMON at the type's chances, raised or set by the ticket, else COMMON), then the
  item in that pool, then the amount. `luck` (default 0) turns each chance p into 1 - (1 - p)^(1 + luck) (a "lucky
  box" event is a note in the file). `boxes::odds_report` prints the effective odds (`cargo test -p vetf_sim
  loot_box_odds -- --nocapture`).
- **Anti-ESP:** a container is rolled on the host when it is first opened (seeded from the match seed and its id);
  its items go only to the players who have it open (their `PlayerInventory`, replicated to its owner only); loose
  items are replicated only to players within `loot_relevance_m`. The host's own player has everything (a listen
  server's known limit).
- **Halo cores** (DIRECTION_LOG 41; `armor.ron` `sockets`, `cores_per_tier`): one stackable 1×1 HALO CORE item. HEAD and
  TORSO have 8 sockets at 2 cores a tier (an odd core counts at the tier it starts), ARMS and LEGS 4 at 1 core a
  tier; all reach T4. Every core adds capacity; the weight class is the sum of the tiers. Drag a core stack onto a
  body part to socket it, drag cores off to take them out; a dead player drops them. Loadouts pick cores (whole tiers
  in team deathmatch, free-for-all and the range, capped there by `loadout_tier_caps` 4/4/3/2); a looting match is
  limited by the sockets only. Old saved halos (a core type and tiers) read as whole tiers of cores. The core types,
  pieces and merging are gone, with Volt and Phase's effects.
- **No halo over players** (DIRECTION_LOG 42): the scan reads `Loadout::halo_readout(&HaloState)` (cores, tiers, shield,
  capacity, weight class per player, from the replicated `PlayerLoadout` and `Vitals`).
- **Heal names:** SEALANT, REPAIR PATCH, SHIELD PATCH, REPAIR KIT, SHIELD CELL (`items.ron` labels; the ids stay).
- **In-raid use** (`vetf_sim::inventory::gear`, `world_loot::host::sync_gear`): the inventory is the life's gear. A
  gear change derives the loadout (the worn guns on their parts, the halo from the cores, the heal ring from the MED
  sockets, the throwable wheel from the THROW sockets; with no PRIMARY the first worn gun is the PRIMARY) and puts it
  on in place: the gun in hand stays in hand, the shield stays within the new halo, nothing is refilled. Magazine
  pouches 1-6 are the reload wheel's slots: a gun's slot k is pouch k when it holds a magazine that fits it. What the
  weapon fires and reloads goes back into the magazine items; heals and throwables used come off their stacks.
- **The inventory screen** (`world_loot::screen`, `Screen::Inventory`): the Inventory key (I; Settings > Controls)
  toggles it and F on a container opens it. Left: the gear ports (each gun's magazine estimate) and the halo's body
  parts with their sockets, tiers and the weight class; middle: the pouches (the ammo chip and estimate words, IN
  PRIMARY under the loaded one), the MED and THROW sockets, the rig's pouch grid, the bay, the link pocket and the
  backpack; right: the open container (its name and tier, the search, TAKE ALL, CLOSE). LMB drag (R turns), ALT+drag
  splits, SHIFT+click quick-moves, RMB unloads a magazine or drops, dragging out of the panels drops. The target
  lights teal where it goes, amber where it merges, swaps, loads or fits onto a gun, red where it cannot (the host's
  rules run on a copy). A refusal flashes its reason. With it open the player can walk (the WALK pace) but not aim or
  fire.
- **No exact ammo counts:** magazines and loose rounds show estimate words everywhere on the screen.
- **Item models and icons** (`item_visuals.ron`, entry 96): loose loot is each item's model, dressed as the file says
  (an ammo box's band in the type's colour and as many pips as its tier, the molotov's rag hidden on the ground); an
  item with no model yet is a box in its footprint. The screen draws the item icons (a quarter turn for a turned item;
  a gun with or without its magazine) and the halo's sockets with the core socket glyphs.
- Pinned by the `vetf_sim::inventory` tests (sizes, stacks, grids, ports, pouches, rigs, nesting and the link pocket,
  containers searched only, splits and merges, loading, cores, part swaps on every path, the loadout from the
  inventory, rounds, heals and throwables coming back), `loot::boxes` (ticket bags, the rarity cascade, luck, fallback,
  reproducible rolls), the halo-core tests in `gear` and `data`, `world_loot::tests` (an app over UDP: nothing rolled
  before an open, contents only to the opener, loose loot only near), `host` (the gear put on in place) and `screen`
  (the highlight follows the host's rules; cores drag off one or all; estimates, never counts).
- **Not yet:** timed actions (searching is timed; fitting a part, socketing a core and loading rounds are instant), the
  NEARBY list, multi-select, double-click, the split popover, TIDY, the stash, free runs, extraction's raid flow,
  `open_move_mult` (the WALK pace stands in), rigs and backpacks drawn on the body.

## 96. Item models and inventory icons: every item in the world, one icon look (2026-10-14)

DIRECTION_LOG 41: every item that can lie in the world gets a small, stylized 3D model, and every item gets an
inventory icon rendered from that model, so the world look and the icon always match.

- **The models** (`game/assets/models/items/`, GLB, Z-up in Blender and Y-up in glTF, Git LFS). Each stands on the
  ground (lowest point at y = 0, centred on x = z = 0, real size in metres). Each is a root node `<NAME>` with
  `<NAME>_Body` plus the nodes the game drives:
  - **Heals** (robot maintenance gear; items.ron ids, 512-1244 triangles):
    - REPAIR PATCH `field_dressing`: a bone weld plate with a teal hex core;
    - SHIELD PATCH `arc_patch`: a curved halo-arc cell;
    - REPAIR KIT `trauma_kit`: a teal and ivory hard case with a repair cross;
    - SHIELD CELL `halo_cell`: a caged power cell;
    - SEALANT `gauze`: a squeeze tube.

    Repair is green-teal, shield electric blue, sealant amber.
  - **Ammo boxes** (1.0-1.5k triangles): one olive caddy per weapon class (all ten), whose visible rounds tell the
    class.
    - The ammo **type** tints the band material `M_Item_AmmoBand` with the UI's own ammo chip colours
      (`ui_kit/tokens.rs`: AMMO_STD bone, AMMO_AP ice, AMMO_SHR warn, AMMO_RIP coral, AMMO_SLUG sand).
    - The **tier** shows as 1-3 pips (`<NAME>_Pip_1..3`).
    - So 75 variants come from 10 meshes.
  - **Throwables** (416-784 triangles):
    - the smoke canister;
    - the molotov, whose lit rag is the node `_Flame`, hidden on the ground;
    - the streak's hand grenade, the EMP puck and the gas canister;
    - the launcher's 40 mm round, flight only.

    The knife keeps its own models.
  - **The halo core** (796 triangles; one item since the cores in DIRECTION_LOG 41; the SCAN of 42 changes nothing
    here): a cyan energy crystal in a gyroscope cage of halo rings. It is 1 x 1 and has no tier colour, because a
    part's tier comes from its core count. Two glyphs show a core socket from straight on (64 x 64):
    `ui/items/core_socket_empty.png` and `core_socket_full.png`.
  - **Keys:** one key fob (644 triangles) for every `loot.ron` key.
  - **Rigs and bags** (2.0-3.0k triangles, TRELLIS): SLING, PATROL and ASSAULT rigs lie on their backs; SATCHEL,
    DAYPACK, FIELD PACK and HAULER stand.
- **One look:**
  - Every hard-surface item paints its faces from one 256 px palette atlas (`assets/items/textures/`). Each swatch has
    a soft top-light gradient, and glows sit on an emissive map. So each item is one material, `M_Item_Atlas`.
  - The rigs and bags are TRELLIS.2 meshes from clean, flat-painted Krea2 references (`assets/items/gear/inputs/`).
    Each was voxel remeshed and collapsed, then got a CPU rebake of its base colour and a normal map (512 px, or 1024
    for the two big bags).
    - The first FIELD PACK baked with dark blotches (its straps stand off the body, and the rebake met its inside), so
      it was remade from the other reference seed.
    - The HAULER keeps a few dark specks on its sides.
- **The icons** (`game/assets/ui/items/`):
  - **What has one:** every item; every gun, part and magazine (from the weapon GLBs); and every ammo class x type x
    tier (`ui/items/rounds/<class>_<kind>_<tier>.png`).
  - **The camera** (the same for all):
    - orthographic, from the item's right side (-X, so a gun's muzzle points right);
    - turned 18 deg toward the front and 16 deg from above;
    - the item fills its footprint.
  - **Lights:** a warm key, a cool fill, a teal rim and a top light.
  - **Format:** transparent background, 64 px a cell (a 5 x 2 rifle is 320 x 128), rendered 4x and downsampled.
  - **Guns** get two icons: on their default parts with the default magazine (`icon`), and without the magazine
    (`icon_no_mag`). A runtime icon for other gun builds should copy this camera (`assets/items/src/render_icons.py`).
- **The manifest** `game/assets/data/item_visuals.ron` (generated by `assets/items/src/registry.py`) maps every id to
  its model, icon, footprint, centre height and node dressing. Its `pending` list holds what has no visual yet: the
  Skink, the GL-6 Bullfrog and their magazines, which have no models. **`vetf_sim::item_visuals`** loads it:
  - `ItemVisuals::embedded().look_kind(&item.kind)` (the inventory's `ItemKind`) or `look(ItemRef::...)` gives:
    - the model to spawn, and its icon and cells;
    - the node suffixes to hide on the ground;
    - an ammo box's band tint (`tint`: the material name and linear RGB) and its pips (`pips`: show
      `<suffix>1..tier`).
  - `throw_model(kind, launched)` gives a throwable's hand and flight model and its centre.
- **In the game today:** `render/throw_fx.rs` draws the throwables in the hand and in flight with these models,
  turned about their middle. The old canister, bottle and capsule shapes remain as the fallback. The loot screen and
  the loose loot (`world_loot/draw.rs`, which draws a category-coloured box for everything but guns) don't use the
  manifest yet. That is the inventory work's next step.
- **Pinned by** the `vetf_sim` `item_visuals` tests:
  - every item id in the game's lists has a visual or is pending, never both (heals, throwables, guns, parts, keys,
    ammo classes and types, and `inventory.ron`'s rigs and bags);
  - every file exists, and every icon is its footprint at 64 px a cell;
  - every ammo box carries its band material and three pips, and every `ground_hide` node exists;
  - every item model stands on the ground;
  - the throwables have hand and flight models;
  - `look_kind` resolves the inventory's items.
- **Rebuilding** (all under `assets/items/src/`):
  - The Blender builds: `build_heals.py`, `build_ammo.py`, `build_throwables.py`, `build_halo_keys.py` and
    `build_gear.py` (after `gear_inputs.py` and `gear_trellis.py`, which need the GPU flag), plus `make_atlas.py`.
  - Then `make_icons.py --only <groups>` (the jobs, the Blender render, the downsampling and the review sheets),
    then `registry.py ron`.
  - Review sheets: `art/briefs/items/contact_sheet.jpg` (the models, with triangle counts) and `icons_sheet.jpg`.
- **Not verified in play:** the models were never seen in the running game (the user playtests). To check:
  - the held and thrown grenades' size and pose in the hand (`throwable_fx.ron` `held_scale` still applies);
  - the glows' strength under the map lighting.

## 97. No halo above players: the SCAN, private shields, and REARVIEW without its mirror (2026-10-14)

DIRECTION_LOG 42. The user: "should we remove the halo above the players and just give each player the hacking skill?
with a cooldown that shows the shield of the player they are aiming at? ... only after keeping them around their
crossair for a bit? this way it cant be use in fights, you still get the hit animation but can be use form longer
range?", and for REARVIEW: "remove the rearview on that one frame it kinda weird to play with will give it a other
vision skill, later".

- **No halo above players**, in any mode, first or third person, remote players and bots alike: the arcs, their
  rebuild on a new loadout and the placement on a body's `_SOCKET_Halo` are gone (`render.rs`, `render::rain`; the
  bodies' halo socket is no longer read or required). The gun range's drill targets keep their armor ring: they are
  targets, not players.
- **The shield's hit flash and break stay**, moved onto the body: a shot of yours that a shield took lights a shell
  over the hit part's hitbox (the arm or leg hit, on that frame's hitbox profile) in the part's tier colour; it swells
  as it fades and sheds shards; the shot that breaks the part's shield shatters it with a ring (`render::hit_fx`,
  `feel.ron` `halo`: `flash_s`, `shell_scale` 1.25, `shell_alpha` 0.45, `shell_glow` 2.5, `pulse_scale`, the shards
  and the ring as before; `min_drop` and `flash_gain` are gone). It comes from the host's hit confirm, which now
  carries the hit part's tier (`HitConfirm::tier`, 0 when no shield took any of it): you see it on your own hits
  (bullets, pellets, knives, grenades, the claw, fire and gas on enemies, the range's targets). The shield tink's
  pitch takes the same tier. Your own HUD's per-part shield readout is unchanged.
- **The SCAN, on every frame** (`vetf_sim::scan`, `val_etf/src/frames/scan.rs`, its HUD `frames/scan_hud.rs`, the
  numbers in `frames.ron` `scan`):
  - Keep an enemy within **3 degrees** of the crosshair (`cone_deg`; a body's radius counts, so up close the body
    itself is the target), in a real line of sight (the level's walls and doors, smoke), at any range and through any
    scope, for **1 s** (`dwell_s`): the scan completes. Any of four points up the body (`body_points`: 0.2, 0.5, 0.75
    and 0.94 of its height in its stance) in the cone and in sight will do; of several enemies, the one nearest the
    crosshair.
  - **Off the target the dwell runs back down** at 1.5 s of dwell a second (`decay_per_s`: a full ring empties in
    2/3 s), and back on it goes on from there: a wobble costs a little. Another enemy is taken up only once the first
    one's dwell has drained, so flicking between two never adds up to a scan. Dead, it drops.
  - **Result:** for **5 s** (`show_s`) the scanner sees the target's shield per body part, head, torso, arms and legs:
    the tier (pips in the tier colour), the cores (0 until the halo-core model lands: then `vetf_sim::scan::readout`
    fills them) and the shield left (a percent, or BROKEN), and the weight class with its squares. It sits over the
    target's head, beside the crosshair while they are off screen.
  - **Cooldown: 10 s** (`cooldown_s`): no dwell meanwhile. The HUD: a ring of 24 dots round the crosshair fills with
    the dwell (also through a scope: it sits over the scope picture), and a chip right of it says SCAN while a dwell
    runs, `SCAN 7` while it cools down, SCAN READY for a moment when it is back.
  - **Passive by default:** Settings > Gameplay > **SCAN: AUTO / HOLD KEY**. AUTO runs it whenever it is ready; HOLD
    KEY only while the **Scan** key is held (Keybinds, N by default, rebindable). Never under a screen, paused or
    dead.
  - **Warning:** the scanned player sees **SCANNED** over the crosshair and a mark on a ring round it toward where the
    scan came from, for 2.5 s (`warn_s`). **Whether a scan warns is data:** the skill's `warns: true`, and per frame
    `scan_warns` (None: the skill's; `Some(false)`: a silent scan, for a frame or skill built round it later).
  - **Server-authoritative:** the client only says whether its scan may run (`ScanArm`, when that changes). The host
    runs every armed player's dwell each tick on its own positions (the cone, the line of sight, the decay, the
    cooldown), and on completion sends the target's readout to the scanner alone (`ScanResult`) and the warning to
    the target alone (`ScanWarn`); the scanner's HUD hears its progress in steps (`ScanProgress`: the dwell in 24ths,
    the whole seconds of cooldown, sent when they move on). Bots can be scanned; they never scan.
- **Shields stay private (the anti-cheat point):** no player's shield is on the wire any more. `PlayerLoadout` and
  `Vitals` replicate through `PublicLoadout` / `PublicVitals`: everything but the halo (no tiers, capacity or core,
  weight class or armor id, no shields left). Each joined player hears their own (`OwnShield`, host to owner, when it
  changes: at once on a hit, a new regen wait or a new halo, every 3 ticks while it only regenerates), and their
  client puts it back into its own loadout and vitals right after replication and before a rollback, so their HUD,
  heal ring and prediction read the real thing. The host's own client reads the host's world. So a client learns
  another player's shield only from its own scan of them, or the tier of a part it just hit.
  - What read other players' halos follows: the **scoreboard**'s and the **lobby**'s halo chips show your own only (a
    dash for others), and the **death screen** reads the killer's halo only from a scan of them still showing (else
    NOT SCANNED).
  - Not shown any more for others: a remote body's flinch now comes from health drops only (their shield drops are
    not on the wire).
- **REARVIEW loses its rear-view mirror:** the `RearView` passive, its camera, its HUD inset, Settings > HUD >
  REAR-VIEW MIRROR and its key are gone (`frames/mirror.rs` deleted). The frame keeps its R6 model, its stats, its
  hammerhead head and its name; its card says **VISION SKILL: LATER** (`frames.ron` `skill_note`, shown in place of
  NO PASSIVE). The mirror's key slot is the Scan key's: a settings file with the old `RearView` binding loads it as
  Scan (an unknown key would have failed the whole file), and the old HUD switch is ignored.
- **Wire:** protocol **41** (renumbered on merge): `HitConfirm::tier`; `ScanArm`, `ScanProgress`, `ScanResult`,
  `ScanWarn`; `PublicLoadout`, `PublicVitals`, `OwnShield`. Settings stay version 5 (`gameplay.scan` defaults to AUTO
  from the data; `Scan` takes `RearView`'s place).
- **Pinned by:** `vetf_sim` `scan_tests` (the numbers; the dwell adding up and completing, decaying off the target and
  picking up again, a new target starting from nothing so flicking never scans, the cooldown, the cone at any range
  and the body's radius, the line of sight, the readout), `frame_tests` (whether a scan warns is the frame's or the
  skill's data; REARVIEW has no mirror and an old file naming it does not load; its VISION SKILL: LATER note),
  `vetf_net` (the scan messages and the new confirm round-trip; the public loadout and vitals carry no halo and the
  owner's shield puts it back whole), `frames::scan` (the host's tick scans an enemy in the cone and in sight and
  never a teammate, a wall or a dead one; on a listen server the readout reaches the scanner alone, the warning the
  target alone, nothing a bystander, and a silent scan warns nobody; AUTO / HOLD KEY; the owner hears their shield
  when it changes), `frames::scan_hud` (the ring, the chip, the readout's lines, the SCANNED mark's direction),
  `render` (no halo is spawned over players, whatever they wear), `render::hit_fx` (a shield hit flashes on the part
  hit in its tier; the shell over the right hitbox), `render::rain`, `render::thermal`, `frames::picker`, `death`
  (NOT SCANNED, or the scan's read), `settings` (the SCAN row; an old `RearView` binding and HUD switch load).
- **Not verified in play:** everything on screen (the ring, the chip, the readout's placement, SCANNED and its mark,
  the shell flash), the feel of 3 degrees and 1 s against moving targets over a real connection (the host's cone uses
  its own positions, not the scanner's lag-compensated view), and the bandwidth of `OwnShield` while regenerating.

## 95. CPU pass: the overlay's '+ CPU/GPU', what hosting costs, the main thread's waste removed (2026-10-14)

The user: "i get almost the same fps on low as on ultra does this mean it my cpu that cant handle it? any way we could
do some cpu optimaziotn? or is it just because i am also hosting the server at 120tick 60 snapshots?" Showhome v3 ran
at 270-320 fps on an i9-14900KF with an RTX 5080, the same on LOW and ULTRA: the frame is CPU-bound (section 84).
Code: `val_etf/src/frame_stats.rs` (new, with `frame_stats/{gpu,tests,profile}.rs`), `new_names.rs` (new), `video.rs`,
`settings/{model,controls}.rs`, `map_perf.rs`, `showhome_ground.rs`, `showhome_kit.rs`, `render/{executor,laser_fx}.rs`,
`hud.rs`, `minimap/view.rs`, `impacts/kit_surface.rs`, `extraction.rs`, `interact.rs`. Data: `map_perf.ron`. New direct
dependencies (the versions already in the lock): `wgpu` (the GPU timestamps) and `bevy_replicon` (the snapshot clock).
No protocol change; nothing looks or plays differently.

- **Settings > Video > PERFORMANCE OVERLAY > + CPU/GPU**, a fourth level (it shows the ping too, so Gameplay's SHOW NET
  GRAPH reads on with it). Under the FPS line, three lines, averaged over each quarter second:
  - `CPU MAIN 1.80 MS · SERVER 0.07 (SIM 0.06 + SNAPSHOTS 0.01) · GAME 0.32 · NET+INPUT 0.15 · ENGINE 1.20`: the main
    thread's own work. SERVER (a host) is its fixed ticks (the authoritative simulation, the bots, hit detection, the
    match rules) and its snapshots (replicon collecting and serializing what changed, for every client); a client shows
    PREDICT (its fixed ticks) and ROLLBACK (the ticks it replays). GAME is Update; NET+INPUT is First and PreUpdate
    (the network's receive, input, picking) less the rollback; ENGINE is PostUpdate and Last less the snapshots
    (transforms, visibility for every view and shadow cascade, UI layout, the network's send). The total adds the extract.
  - `CPU RENDER 2.80 MS · EXTRACT 0.30 · PREPARE 1.50 · DRAW 1.00`: the render thread, which runs beside the main thread
    (Bevy's pipelined rendering). EXTRACT is the main thread copying the frame into the render world; PREPARE is the
    extract commands to the bind groups (every mesh for every view and cascade), less the wait for a swapchain image;
    DRAW is the render graph, the submit and present.
  - `GPU 1.50 MS · CPU-BOUND (RENDER THREAD)`: the GPU's time between two timestamps around the render graph (an adapter
    without timestamp queries inside encoders says NO TIMESTAMPS), and the verdict: the busiest of the three sets the
    frame. GPU-BOUND when the GPU is the busiest and fills three quarters of the frame (without timestamps: when the
    render thread waits a fifth of the frame for a swapchain image), CPU-BOUND (MAIN THREAD or RENDER THREAD), or
    CAPPED (FRAME LIMIT / V-SYNC) when nothing fills three quarters of the frame.
  - **Off costs nothing.** The main thread's clocks are marker schedules spliced into Bevy's schedule order only while
    the level is on, and taken out again; the render thread's are five marker systems and the GPU's three behind one
    atomic switch; the snapshot clock wraps each system of replicon's send set (until 2026-12-15 it was
    two run conditions, and counted whatever Bevy ran between the two sets). The query set and buffers exist only while on.
- **How it was measured** (`frame_stats/profile.rs`, `#[ignore]`, run on purpose in release; no window, no GPU): the
  whole game hosts a map headless, loads and settles it, then times 900 updates at a simulated 300 fps (0.4 fixed ticks a
  frame at 120 Hz, as in the game): the host alone, then with a client that joined over UDP on localhost (two apps in
  one process, each timed on its own), at each snapshot rate. The overlay's clocks split each update; with
  `--features bevy/trace` a tracing layer ranks every system; a churn census counts what change detection sees changed
  per update. Each run held the shared machine's `measuring` flag and waited for every build to end. The render thread
  and the GPU are not in a headless run: the overlay shows them in the game.
- **Before and after** (main thread per update, ms, tick 120, snapshots 60, the client standing still):

  | | host alone | host + 1 client | the client |
  |---|---:|---:|---:|
  | Showhome v3 | 4.82 -> 1.33 | 5.43 -> 1.74 | 5.35 -> 1.67 |
  | Showhome v3 (opt) | 1.87 -> 1.25 | 2.51 -> 1.87 | 2.38 -> 1.80 |
  | Landfall Valley (169 000 entities) | 23.00 -> 2.74 | 23.23 -> 3.12 | 23.04 -> 3.16 |
  | Fjord range | 1.66 -> 1.19 | 1.92 -> 1.74 | 1.85 -> 1.67 |

- **What hosting costs.** Next to everything else, almost nothing: on Showhome v3 the host with one client spends 0.07 ms
  a frame more than that client. Its fixed ticks cost 0.064 ms a frame at 120 Hz (0.16 ms a tick) and 0.040 ms at 60 Hz;
  its snapshots 0.004 ms a frame at 60 a second and 0.002 at 30. With a full lobby (eight bots and a client that runs and
  shoots, Showhome v3 (opt)) the ticks cost 0.37 ms a frame at 120 Hz (0.93 ms a tick) and 0.20 ms at 60 Hz: TICK RATE 60
  saves about 0.17 ms of a 3.3 ms frame there, SNAPSHOT RATE 30 nothing measurable. The defaults stay (HOST GAME offers
  both).
- **What was wrong, and the fixes** (the gains measured with each switch off and on in the same build):
  - **The ground blend parsed every kit mesh's glTF extras every frame** (`install_ground_materials`): the JSON of every
    mesh that is not ground, again each frame. About 2 ms of a Showhome v3 frame and 16.7 ms of a Landfall Valley one.
    Settled, it now looks at every primitive once when the ground arrays are ready, then only new ones and the ground
    ones still waiting for their material (no marker component: that moved most kit meshes to another archetype).
    **Not on the two maps that merge their kit** (Showhome v3 (opt), the fjord range): with the fast check there, some
    merged props of Showhome v3 (opt) kept their original images and colours in VIBRANT in `map_perf`'s two-cores test,
    while waiting longer after the settle made it pass only sometimes. The cause is not found; those maps scan as
    before (on Showhome v3 (opt) that is about 0.3 ms of the 1.25 ms in the table, which was measured with the fast
    check on). The test now also waits four real seconds after the settle.
  - **The settled scans are on for every map** (`map_perf.ron`: a map without a profile now gets them; a profile can
    still turn them off). With the ground check: Showhome v3 4.21 -> 1.33 ms, Landfall Valley 21.77 -> 2.74 ms.
  - **The fixed tick's schedules run single-threaded** (`render/executor.rs`, with `StateTransition` and `SpawnScene`):
    0.25 -> 0.13 ms a host tick, 0.16 -> 0.08 ms a client tick (so a rollback replays twice as fast); Showhome v3 1.58 ->
    1.33 ms. `VETF_EXECUTOR=before` puts the old setup back to compare.
  - **The laser mesh was rewritten every frame**, empty with no laser on: Bevy then looks through every mesh entity in the
    world for the modified mesh (0.59 ms on Landfall Valley's 103 000) and the render world uploads it again. It is
    written only when a beam is drawn or goes away.
  - **The HUD and the minimap wrote their nodes and texts every frame** (the health and shield bars, the score, the
    match clock, the action bar, every minimap glyph through a mutable borrow): 230 UI nodes and 7 texts were laid out,
    measured and shaped again every frame; now 12 and 5. About 0.1 ms.
  - **Smaller**: the four `Added<Name>` scans (door leaves, roll-up curtains, laser emitters, Landfall Valley's backdrop)
    run only when a name was added (`new_names.rs`; 0.16 ms on Landfall Valley); the kit scenes' load state is asked
    until each load ends (0.1 ms); the bullet marks' kit surfaces stop looking for houses on a map that has none (the
    fjord range, every frame of the match).
- **Prepared, switched off** (`map_perf.ron`; `VETF_GPU_CULLING=on` and `VETF_MAP_MERGE=on` try them for one run):
  - `gpu_culling`: the kit's static meshes skip Bevy's CPU frustum test and are culled on the GPU only (Bevy culls every
    mesh on the GPU already). The same meshes are drawn. Main thread: Showhome v3 1.33 -> 1.23 ms, Landfall Valley 2.74
    -> 2.35 ms; the render world keeps its per-frame visible lists for them too, but that is not measured yet.
  - The kit merge for **Landfall Valley** and **Old Haven** (`enabled: false`), as on Showhome v3 (opt). Landfall Valley:
    41 516 kit meshes into 3 523, 102 635 mesh entities -> 64 642, main thread 2.74 -> 2.18 ms. Old Haven: 7 317 into
    549, 9 820 -> 3 052 mesh entities, main thread unchanged (1.05 ms): its gain is the render thread's draws per view
    and cascade, as on Showhome v3 (opt).
- **Left as it is**: Bevy's per-entity passes (transforms, visibility per view and shadow cascade, one material change
  check per material type over every mesh) and its UI layout, which walks all 614 UI nodes every frame (about 0.4 ms);
  each other player costs 0.3-0.4 ms (an animated rig: bone transforms, skinned bounds, animation). The render thread
  and the GPU: read them on the overlay. Moving the server simulation to its own thread would save at most what it costs
  (0.06-0.37 ms a frame), for a second world; not worth it now.
- **Pinned by** `frame_stats/tests.rs` (the verdict, the averages and the lines; the marks spliced in and out; a bare app
  and a hosted game with a joined client: ticks, snapshots, who hosts), `render/executor.rs` (the schedules run on the
  frame's thread), `new_names.rs` (the gate), `settings/controls.rs` (the net graph switch with + CPU/GPU), `video.rs`,
  and `map_perf/tests.rs` (the default profile, the prepared merges, the switches).

## 98. The SCAN switched off; the battle royale without magazines (2026-10-22)

The user: "disable the player scanning for now", and "in the battle royal lets just skip magazines, just having the
bullets should be fine with no packing magazines just having to reload after the amount of bullets shot in a magazine".

- **The SCAN is off, in data** (`frames.ron` `scan.enabled: false`; `vetf_sim::scan::ScanSpec::enabled`, on when
  omitted). Nothing scans: the host's `run_scans` returns at once (no progress, readout or SCANNED is sent), clients
  never send `ScanArm`, the scan HUD layer (`frames/scan_hud.rs`: the dwell ring, the SCAN chip and its cooldown, the
  readout, SCANNED) stays hidden, Settings > Keybinds hides the Scan key's row, and Settings > Gameplay greys the SCAN
  row with "Switched off for now · a hit's shield flash shows the shield". The death screen's killer card says UNKNOWN
  (not NOT SCANNED) for the killer's shield, and the loadout's OTHERS ALWAYS SEE line says "a hit flashes the halo".
  The shield's hit flash and break are untouched: they are the only read of a shield now. Every SCAN number and all the
  code stay; `enabled: true` brings it all back.
- **The battle royale has no magazines** (`battle_royale.ron` `ammo: (loose_rounds: true, looted_gun_fill: (0.4,
  0.7))`; extraction, TDM, FFA and the range keep magazines).
  - **A gun holds its own magazine**: its default magazine (`weapons.ron` `mag_default`), so its capacity is the gun's.
    The magazine lives in the gun item, wherever the gun goes (a port, a grid, the ground, a wreck).
  - **Rounds are loose** in the inventory, stacked per calibre, ammo type and tier (`inventory.ron` `rounds_stack`).
    The inventory has no magazine pouches (nothing goes in them; the screen shows none), rounds are never loaded into
    or unloaded from a magazine, and no magazine fits a gun (`RaidInv::loose_rounds`, set from the host's
    `LootRules::loose` when the inventory is made: `Rules::loose`).
  - **The reload**: the weapon sees two slots (`WeaponLoadout::loose_rounds`): the gun's magazine (slot 0, always
    loaded) and the loose rounds of its calibre the player carries (slot 1, of the magazine's ammo while there are any;
    an empty magazine takes up whatever the gun can load). A reload (a tap; there is no reload radial) takes the gun's
    usual tactical or empty reload time and tops the magazine up to its capacity from them (`weapon::loose_reload`);
    with no rounds of its calibre there is no reload, and a full magazine takes none. Firing empties the gun's own
    magazine. A tube (the Bison) still loads shell by shell, from the loose shells. The host writes the magazine back
    into the gun, takes the rounds the reloads used from the stacks (the smallest first, the link pocket last) and puts
    the loadout on again whenever the inventory's rounds change (`inventory::gear::read_loose`,
    `world_loot::host::sync_gear`).
  - **The drop**: one magazine's worth (`start.start_mags`, 2) is in the pistol, the rest are loose rounds of its
    calibre. A bot's finds (`bots.finds` `gun_mags`) work the same way, so bots follow the same rule.
  - **Loot**: the `br_*` tickets of `loot_boxes.ron` weigh no Magazine any more; that weight went to Ammo (the same
    tickets, pulls and rarity chances; the odds table there is updated). As a safety net every item the host lays or
    rolls in the match is loosened (`inventory::loose::loosen`): a magazine becomes loose rounds of its calibre, and a
    gun with no magazine gets its own with `looted_gun_fill` (40-70 %) of its capacity in standard rounds, so a gun
    picked up from the ground (or out of a box) can fire.
  - **No exact counts**: the mag check still gives an estimate (MAG CHECK EXACT, the one exception, is unchanged); the
    gun port and the rounds stacks on the inventory screen show estimates.
- **Fixed on the way**: an inventory made from a loadout put a gun its frame cannot hold in its own slot into the bay.
  The battle royale's pistol is the loadout's PRIMARY, and a two-handed frame holds pistols only as a SIDEARM, so every
  drop started with its pistol in the bay. A gun now goes to another gun port that takes it before the bay
  (`RaidInv::from_loadout`).
- **Protocol 42** (`WeaponLoadout::loose_rounds`, `RaidInv::loose_rounds`).
- **Pinned by** `vetf_sim` `inventory/loose_tests.rs` (the drop, the reload's rounds out of the inventory, no pouches or
  loading, the loot swap, an empty magazine taking up another ammo), `weapon.rs` (the reload maths, a loose-rounds gun's
  reloads), `val_etf` `world_loot/host.rs` (the weapon put on and read back), `royale/loot.rs` (the BR rules),
  `client.rs` (no reload radial), `frames/scan.rs` (a switched-off scan runs nowhere), `death.rs` (UNKNOWN),
  `loadout/text.rs` (the hit flash line).
- **Open**: with no pouches, a rig in the battle royale gives only MED and THROW sockets (and a pouch grid on the
  bigger ones), and a frame without one carries loose rounds only in its 4 × 1 bay; tune `inventory.ron` or the rigs
  if that is too tight.

## 99. A flat, bright style test on Showhome v3; the big maps' kit merge switched on (2026-12-03)

The user (DIRECTION_LOG 46): "it curretnly find a little o dark and somber wanted like a valorant style escape form
tarkov but it getting like to real and dark", with two low-poly, flat-shaded references; then "yes, style test, and the
lag is on the big maps". Code: `texture_style.rs`, `lighting.rs`, `showhome_kit.rs`, `settings/{model,tabs/video}.rs`,
`map_perf.rs`. Data: `look.ron`, `lighting.ron`, `map_perf.ron`. Art: `tools/style_pass/flat.py`,
`maps/showhome_v3/textures_flat/`, `maps/showhome/ground_arrays_flat/`. No protocol change. VIBRANT and ORIGINAL are
unchanged, and stay the defaults.

- **Settings > Video > TEXTURE STYLE > FLAT** (a third option). A texture with a flat copy shows it; everything else is
  as VIBRANT.
  - **The flat set** (`tools/style_pass/flat.py`, re-runnable; the sheet is `art/briefs/style_pass/flat/sheet.jpg`):
    every image the Showhome v3 kit and the catalog props use from `maps/showhome_v3/textures`.
    - A surface's colour texture becomes its mean colour, graded in OKLab: lighter (darks the most), more chroma, a
      true grey takes a faint lavender. 16 px: one colour needs no texels.
    - A texture with several colours (a prop atlas, a trim sheet, stripes) keeps its layout as a few flat colours.
    - A cut-out keeps its alpha. ORM maps lose their baked occlusion and keep their mean roughness and metalness.
    - The ground blend's albedo array has a flat copy too (one colour per layer, the same size).
  - **`look.ron`**: a family's `flat` pairs (original folder, flat folder), and `flat_material_colours`: the kit's
    untextured near-black materials (frames, plastics, rubber, cables: 71 names) as dark navy, so nothing is black.
    Blackouts, screens and glass are left alone.
  - **Normal maps are set aside, not swapped.** Almost every kit normal map is a private image by then (the glTF
    normal strengths), with no path. When a material's colour goes flat its normal map is taken off and kept; when
    its colour leaves the flat set it gets the same image back.
  - **No parallax depth with FLAT** on the kit (`flat_depth`): there is nothing for it to move.
  - **Not flat yet**: the ground keeps its normal maps and relief (its colours are flat); signs lose their lettering;
    materials with a normal map and no colour texture keep it; maps other than the Showhome family have no flat set
    (they show VIBRANT).
- **Settings > Video > LIGHTING STYLE > BRIGHT** (a third option; `lighting.ron` `bright`, optional per map). The
  default, Showhome v3 and Showhome v3 full have one: the sun a little higher and whiter (11 000 lx, 52 degrees), the
  sky light doubled and blue-violet (460 -> 900, so shadows are light and coloured), interiors lighter (the
  reference 900 -> 1250), the fog further out, post saturation 1.15 -> 1.3. Same tonemapper and exposure, so the
  halos, tracers and smoke are lit as before. A map without a `bright` shows its VIBRANT (the fjord range stays its
  night).
- **BRIGHT has fill lights** (`lighting.ron` `fill`, `lighting.rs` `apply_fill_lights`; DIRECTION_LOG 47: "the inside
  walls all looking flat fucsk with depth"). The sky light is the same on every face, and under a roof it is all there
  is (`render/interior.rs`), so with flat colours every wall of a room was one shade and its corners could not be read.
  BRIGHT adds two weak directional lights without shadows, from other sides than the sun: a cool one from the
  north-west sky (700 lx, 30 degrees up) and a warm low one from the east (420 lx). Walls and roofs do not stop a
  shadowless light, so faces that point different ways differ in shade indoors too (roughly: floor and north walls
  the lightest, then east, west; south walls and ceilings take none). They exist only while a level's sun is up; the
  shadow settings leave them alone (`video.rs`), and the smoke's lighting takes the brightest light as the sun
  (`render/throw_fx.rs`: it took the first). VIBRANT and ORIGINAL have none. A basement is a little lighter with
  BRIGHT for it.
- **The big maps merge their kit** (`map_perf.ron`: Landfall Valley and Old Haven `enabled: true`; section 95 had
  prepared both and left them off). Landfall Valley: 41 516 kit meshes into 3 523, so far fewer draws for every view
  and shadow cascade.
  - **Not measured in the renderer.** Section 95's numbers are headless (the main thread only): the render thread and
    the GPU on these maps are for the user to read on the overlay ('+ CPU/GPU'), merged against `VETF_MAP_MERGE=off`.
  - **The cost:** the build editor (F8) refuses a map that merges, as it does Showhome v3 (opt). `enabled: false`
    puts a map back.
  - **The ground scan remembers what is no ground** (`showhome_ground.rs` `GroundScan::rejected`). A map that merges
    its kit keeps the old scan (section 95: every primitive, every frame, each one's extras parsed as JSON), which was
    16.7 ms of a Landfall Valley frame before the settled scans. Switching the merge on would have brought that scan
    back for every mesh left. Now a primitive that is no ground surface is parsed once, and again only when its name
    or extras change; nothing was ever done for such a primitive, so the frame is the same. The ground primitives
    still without their material are looked at every frame as before, which is the part the merged maps need.
- **Pinned by** `texture_style.rs` (the paths in all three forms, the fall-backs, the deployed flat set, the flat
  material colours, the normal map set aside and given back), `lighting.rs` (BRIGHT is lighter, falls back, is
  validated), `showhome_kit.rs` (`flat_takes_no_depth`), `lighting.rs` again (the fills: only BRIGHT, from other sides, shadowless,
  following the style and the level), `showhome_ground.rs` (`the_scan_remembers_what_is_no_ground`),
  `map_perf/tests.rs` (the big maps merge; `enabled: false` and `VETF_MAP_MERGE` still switch).

## 100. Battle royale: loot where it makes sense, a match that fits the lobby (2026-12-03)

The user (DIRECTION_LOG 47): "the placement of the drops in the battle royal need to make sense, and make it so the
battle royal is actualy fun and playble". The contract is `design/systems/BATTLE_ROYALE.md` (updated). Code:
`vetf_sim` `royale/{loot,circle,mod}.rs`, `examples/make_br_loot.rs`; `val_etf` `royale/{host,loot}.rs`. Data:
`battle_royale.ron` (`loot.placing`, `circle.fit`), `br_landfall_loot.ron` (regenerated). No protocol change.

- **Loot placement** (`royale::loot::plan_spots`). Before: each place's boxes went on any fitting floor at a random
  point within its radius, so most stood in the open around a place, facing any way. Now the generator collects
  every fitting floor over its sample points with what stands there ([`Standing`]: Upstairs, Indoors, Against, Open;
  `floors_at`, `roofed`, `beside`) and each box takes the best class it can:
  - a container: indoors against a wall, upstairs against a wall, outdoors against something, then the rest; it
    moves up to what it stands against (`wall_gap_m` off it) and turns its back to it;
  - a prized container (`br_cache`, `br_weapon`): upstairs first, then the rooms;
  - loose loot: under a roof, beside something, in the open;
  - the scatter rules: outdoors only (the first run put all 24 road spots inside the water plant and the self-storage,
    which stand on pad covers), beside something first.
  - A floor up high with nothing over it is a roof top (or a truck, a tank) and is never used; a floor must go on level
    half a pace each way (not a cabinet's top). Spots on floors over one another do not count as near.
  - The ids keep the plan's order (they key the rolls), whichever box chose first.
  - Result on Landfall Valley: 162 containers: 86 indoors, 19 upstairs, 57 against something, 0 in the open; 192 loose
    spots: 106 under a roof, 83 beside something, 3 in the open. `make_br_loot` prints it, and per place.
  - **Assumed, not seen in game:** a box's front is its local +Z (the art bible's front); if boxes face their walls,
    `yaw_away_from` is the one line to turn.
- **The start circle fits the lobby** (`royale::circle::fitted_start`, `CirclePlan::from_start`, `FitSpec`).
  - Radius 140 m x sqrt(robots), at least 260 m, at most the whole map; around a random loot spot (a different part of
    the map each match), its centre half a radius inside the area and not in the river.
  - The host makes it when the match starts (`RoyaleHost::start`), so the pick screen shows it (it already drew the
    start circle). Picks are kept inside it (`kept_pick`), unpicked robots land at random inside it, bots pick near its
    loot.
  - The plan leaves out the first phases whose radius is 85 % of the start's or more (`CirclePlan::first_phase`), always
    keeping the last two; `CircleNow::phase` keeps the file's numbering.
  - Only the spots inside the start circle and `loot_margin_m` (40 m) past it are laid (`royale::loot::spots_within`):
    less to spawn and to replicate on a map that is already heavy.
- **Not done** (the user has not said what else is wrong): bots still do not enter buildings, so most of the indoor
  loot is the players'; the default lobby is still 7 bots; nothing about the guns, the loot odds or the circle's
  damage changed.
- **Pinned by** `vetf_sim` `royale/loot.rs` (floors and standings; the prized upstairs, containers against walls with
  their backs to them, loose loot under the roof, never a roof top; a place without a building; the scatter outdoors;
  the placing's numbers), `royale/circle.rs` (the fit by lobby size, its anchors, seeds and land; the later first
  phase, the numbering, the nesting), `royale/map_tests.rs` (every regenerated spot stands on open floor of the real
  map), `val_etf` `royale/loot.rs` (the spots a start circle reaches).

## 101. FRONTLINE: the tug-of-war mode, in code before its map (2026-12-07)

DIRECTION_LOG 50. The contract is `design/systems/FRONTLINE.md`; its "As built" section lists where the code differs
from the proposal (the clock in `rules.ron`, the overtime rule, the posts held as team scores, no kill-feed line per
capture, straight-line bots). Code: `vetf_sim::frontline`, `vetf_net::FrontlineState`, `val_etf::frontline`; protocol
43. Data: `frontline.ron`, `rules.ron` `frontline`, `maps_frontline.ron`.

- **Waiting on Harbour Front:** the mode is offered only where a map's card lists `frontline` and `frontline.ron` has a
  chain for it; anywhere else `--mode frontline` logs an error and plays team deathmatch. The spawn rects and active
  areas in `frontline.ron` are provisional until the map is built.
- **Pinned by** `vetf_sim` `frontline/tests.rs` (the data validates; capture times; the front moves and locks;
  contested, decay and draining; the last-post win; the clock and overtime; spawns inside the area facing the post;
  catch-up points), `bot.rs` (a bot out of a fight walks to its goal), `vetf_net` `frontline.rs` (the state's size and
  round trip), `val_etf` `frontline/{host,hud,mod}.rs` (spawn picks, the end, the link, the header and banners).

## 102. Battle royale: the MAG EXTENDER, a magazine-size upgrade (2026-12-08)

DIRECTION_LOG 53: with no magazines in the battle royale (section 98), the user said yes to "maybe magazine size
upgrade". The contract is `design/systems/BR_MAG_UPGRADE.md`. Code: `vetf_sim` `inventory/{extender,gear,raid,world}.rs`,
`royale/{extenders,mod}.rs`, `data.rs`; `val_etf` `royale/{loot,host,mod}.rs`. Data: `attachments.ron` (`mag_ext_1..3`,
`extender_never`), `battle_royale.ron` (`extenders`), `inventory.ron` (`part_size`), `item_visuals.ron` (`pending`). No
protocol change.

- **The item**: MAG EXTENDER I, II, III (Uncommon, Rare, Epic): `attachments.ron` parts (`cat: mag`, `fits: []`,
  `extender`: 0.25, 0.5, 0.75). The gun's own magazine holds that share of its default magazine more, rounded to whole
  rounds (halves up), at least one (`inventory::extender::bonus_rounds`, `own_capacity`): a Mako 38 / 45 / 53, a Wren
  25 / 30 / 35, a Warden 6 / 8 / 9. One cell. No model or icon yet (`item_visuals.ron` `pending`).
- **On the gun, like a part**: the inventory's Fit move puts it on a gun (`RaidInv::fit`), one per gun, in the gun's
  `parts`, so it goes wherever the gun goes (dropped, in a wreck, picked up). With an empty `fits` no loadout, no
  deathmatch points and no `WeaponLoadout::resolve` see it; only the loose-rounds view does (`inventory::gear`
  `loose_view` raises `mag_capacity`), so a reload fills to the new capacity from loose rounds and the mag check
  estimates against it.
- **No round lost or made**: a smaller one swapped in (or one taken off: `extender::swap(None)`, for a future detach move;
  today a part comes off only when another replaces it) sends the rounds past the new capacity back as loose rounds of the
  gun's calibre and ammo (merged into the stacks, else the ground); the old extender goes back like a replaced part.
  `read_loose` now writes back what the weapon did since the last read on top of what the gun holds now (it wrote the
  weapon's count), within the gun's capacity now, so a worn gun's swap is not undone by the weapon's older count, and a
  reload's rounds past the capacity stay in the stacks. Without a swap it does what it did.
- **Which guns**: all but those with heat (the Lanternfish) and `attachments.ron` `extender_never` (the Bullfrog's
  cylinder, the Lanternfish). The claw holds no gun. Refused: "IT DOES NOT GO THERE".
- **Where it lies** (`battle_royale.ron` `extenders`; `royale::extenders::ExtenderDrops::roll`, the match seed and the
  spot's id): each spot laid has its box type's chance (WEAPON CASE 30 %, AMMO BOX 20 %, SUPPLY CRATE 10 %, HIGH-TIER
  CASE 50 %, GROUND 2 %, GROUND with a gun 8 %, MEDICAL BOX none), then a 6 : 3 : 1 pick: about 33 over Landfall Valley.
  A ground spot's lies beside its loot (a `SpawnLoot` of items); a container's waits (`royale::loot::PendingExtenders`)
  until the world loot has laid the box, then goes in it unrolled (`Container::stock`) and comes out with the roll, with
  a fresh id (`Container::open_roll` keeps items put in before the roll). Not through the `br_*` tickets: they roll no
  magazines since section 98, and `loot_boxes.ron` is the container work's.
- **No exact counts**: the names and blurbs are words; capacity reaches the HUD only as the mag check's estimate.
- **Outside the battle royale** it never drops (only the battle royale lays it), and a magazine inventory refuses to fit
  it.
- **Not done**: bots get none (they draw `bots.finds` onto their loadout, which carries no part that fits no gun); the
  inventory screen's estimate of a gun's magazine still reads the default capacity (`world_loot/screen.rs`, the container
  work's file), so an extended gun near full reads FULL early; the extender draws nothing on the gun.
- **Pinned by** `vetf_sim` `inventory/extender_tests.rs` (the capacity maths and tiers; which guns; no loadout sees it; a
  swap's spill; Fit and swap in the inventory keep every round, to the ground when full; refused on the Lanternfish and
  with magazines; the weapon's read-back after a swap; a stocked container's roll), `royale/extenders_tests.rs` (the odds
  and the 6 : 3 : 1 pick; the checks), `val_etf` `royale/loot.rs` (the shipped spots' extenders; a waiting one goes into
  its container).

## 103. The raid clock: movers and schedules count from the raid's start, with a seed (2026-12-08)

- **Why** (BUILD_NOTES requests: HULLFALL 1, HOLLOW SUN 5, LANTERN REEF 6, SKYFOOT's match-start offset): every map's
  scripted movers and schedules (`scripted_at`) counted from the level's tick 0, which runs through the lobby, so a
  raid started from the lobby found HULLFALL's Bow already settled and HOLLOW SUN's vents off their RON times. Nothing
  carried a per-raid seed.
- **The API** (`vetf_sim::raid_clock`):
  - `RaidClock { start_tick: u32, seed: u64 }`: when the raid started and its seed. `RaidClock::start(tick, entropy)`
    draws the seed; `clock.at(tick, hz) -> RaidTime`. The default (0, 0) is the old behaviour.
  - `RaidTime { tick, hz, seed }`: one moment of a raid, `tick` counted from its start (0 before it, so in the lobby the
    movers wait at the raid's start). `seconds()` is "seconds into the raid", what the maps' schedules count in;
    `prev()` the tick before (for "moved since"); `ahead(lead_s)` the same raid further on (SKYFOOT: a match that opens
    with the car docked poses its climber at `raid.ahead(its_lead_s)`, a number for its own RON); `new(tick, hz)` and
    `with_seed` for tests and tools.
  - `maps::scripted_at(name, &RaidTime)` and every map's `scripted_at(&RaidTime)` take it (they took `tick, hz`);
    `Level::pose_raid(RaidTime)` poses them and stamps the moment on the collision world
    (`CollisionWorld::raid_time()`, `Level::raid_time()`), which the map environment hooks read (section 104).
    `Level::pose_scripted(tick, hz)` stays for tests and tools: a raid from tick 0, seed 0.
- **The wire**: `vetf_net::MatchClock(RaidClock)`, a component on the match entity beside `MatchState`, replicated with
  it (late joiners get it with the match). Protocol 45.
- **The host** (`server.rs` `stamp_raid_clock`, in the Resolve chain after `deal_agents`): stamps a new clock (the tick
  and a seed from the tick and the wall clock) when the match goes live (the lobby's START, the next match after the end
  screen, the gun range's first tick) or is restarted while live (its clock jumps back up, as `deal_agents` and
  FRONTLINE read a restart). `spawn_match` puts a default clock on the match. Any mode that goes live gets one,
  including a future extraction mode, as long as it uses `MatchPhase::Live`.
- **Everyone** (`shared.rs` `pose_scripted_movers`, before the simulation, replays included): poses the level at
  `MatchClock.at(tick, hz)` (the default clock without a match).
- **Per map, still open** (the per-map sessions): LANTERN REEF's flood phase and breach schedule from the seed
  (`breach::set_schedule(Some(Schedule::from_seed(raid.seed)))`), HOLLOW SUN's PURGE presses in its schedule, SKYFOOT's
  docked-start lead. Their `scripted_at` already get the seed.
- **Pinned by** `vetf_sim` `raid_clock` tests (a late start poses every map's movers as a raid from tick 0 does at the
  same raid time, in the lobby they wait at the start; HULLFALL's first settle and HOLLOW SUN's first vent land at the
  RON's times after a late start), `vetf_net` `the_raid_clock_survives_the_wire`, `val_etf` `server`
  `the_raid_clock_is_stamped_when_the_raid_starts`.

## 104. The map environment: water, currents, steam and a frame's seal in movement, damage and bullets (2026-12-08)

- **Why** (BUILD_NOTES requests: LANTERN REEF 2 and 3, HOLLOW SUN 4; DIRECTION_LOG 58 "deep water shorts a frame" and
  60 "deep water slows and hurts"): the maps had pure functions for their water and hazards that nothing applied.
- **The API** (`vetf_sim::map_env`): a map answers through `EnvHooks` (by id: `maps::env_hooks(name)`; all `None` is a
  neutral map):
  - `at(feet: Vec3 (Bevy), &RaidTime) -> MapEnv`: a `MoveEffect` (`speed_mult`, `gravity_mult`, `terminal_mps`,
    `no_jetpack`, `no_slide`, `no_sprint`, `fall_damage`, `push` m/s), `shield_first_hp_s`, `health_only_hp_s` and
    `exposed` (the spot drains the frame's seal).
  - `seal: Option<SealSpec { seal_s, recover_s, hp_per_s }>`: the seal holds `seal_s` of exposure, then the short does
    `hp_per_s` to health only; out of exposure it refills from empty in `recover_s`.
  - `water_along(origin, dir, len, &RaidTime) -> Option<WaterRay { spans, rules: BulletWater { loss_per_m, stop_m } }>`;
    `map_env::sample_water` builds the spans from a point test.
  - Helpers: `map_env::tick(env, seal, &mut spent_s, dt) -> HazardHurt` (the seal and the tick's damage),
    `map_env::apply_hurt` (the host: shield first into the torso arc, as the battle royale's circle, the rest and the
    health-only part to torso health; shield taken delays its regen), `WaterRay::effect(end)`.
- **Where it runs** (host and client prediction alike): `Level::pose_raid` stamps the raid moment and the map's hooks
  on the collision world (`CollisionWorld::env_at`, `seal_spec`, `water_along`). `player::step` reads `MapEnv` at the
  feet, folds its `MoveEffect` into `MoveModifiers` (`with_env`: speed and no-jetpack into the old fields, the rest in
  the new `MoveModifiers::env`), advances the seal and reports `PlayerEvents::hazard`; the host applies it after fall
  damage (`server.rs`; a death is the new `DeathCause::Hazard`, "HAZARD" in the feed). Protocol 46.
- **The controller** (`movement`): `gravity_mult` scales gravity in the air and against the jetpack (floaty jumps);
  `terminal_mps` caps the sink (a fast fall entering the water is slowed at once); `no_slide` refuses a slide and ends
  one; `no_sprint`; `fall_damage: false` gives no landing damage and resets the fall's peak each tick (a fall through
  water counts only from where the water ended); `push` moves the player on top of their own movement (on the ground
  its level part, in the air all of it; walls stop it).
- **The seal** is `MoveState::seal_spent_s` (seconds used; 0 = full): sim state, predicted and replicated with the move
  (so its owner has it; others get it too, it is no secret like the halo), in `approx_eq` at 0.05 s. A respawn resets it.
  The HUD shows it as a bar with no number, only while it is not full (`hud_pieces/seal.rs`, `hud.ron` `seal`); spent,
  the well turns the warning colour.
- **Bullets in water** (`PenetrationFile::trace`, so the host's claim check, the client's shots and the bots' sight
  lines alike): after the solids, the map's water along the flight takes `loss_per_m` a metre of water off the damage and
  stops the bullet after `stop_m` of it (no face, no hole: it peters out; surfaces past it are dropped).
- **Wired**:
  - LANTERN REEF (`lantern_reef::env_hooks`): `water::effect_at` in movement (wading, the seabed rules: x0.6, gravity
    x0.4, terminal 5 m/s, no jetpack or slide, no fall damage); deep water is exposure; `lantern_reef.ron` `water.deep`
    now has `deep_seal_s: 8.0`, `deep_seal_recover_s: 4.0`, `deep_shorts_hp_per_s: 3.0` (it was 0); bullets in water
    from `water::surface_at` sampled every 0.5 m (`bullet_loss_per_m` 1.5 %, `bullet_stop_m` 60 m).
  - HOLLOW SUN (`hollow_sun::env_hooks`): `vent::hazard_at` with the plain vent schedule: deeper than `wade_depth_m`:
    `wade_speed_mult` (new in `hollow_sun.ron` `gallery_flood`, 0.5), no sprint, slide or jet; the current as the push;
    `hp_s` shield first.
- **Not done here** (per-map sessions or others): HOLLOW SUN's PURGE presses in the schedule its hooks and movers read
  (both use `Schedule::default()`), its steam blocking sight; LANTERN REEF's breach schedule from the raid seed (its
  hooks already read `breach::schedule()`), the breach jet's push; other maps' water (RIMEWELL's slush, SKYFOOT's gusts)
  add a `env_hooks()` and an arm in `new_maps::env_hooks`.
- **The carrier** (HULLFALL request 7): a player on a scripted mover takes its rise or drop first (when the moved box
  fits), then its level move; the deck that rises and slides at once no longer leaves them behind. The unstick's
  push-out now keeps the tallest stance up to theirs that fits, not always the slide's low stance.
- **Pinned by** `vetf_sim` `map_env_tests.rs` (the seal: 8 s free, then 3 hp/s to health, refilled in 4 s; per-second
  damage; shield first and health only; bullets losing damage and stopping in water; sampling; a shot through LANTERN
  REEF's sea; HOLLOW SUN's hazards reaching the controller), `movement/env_tests.rs` (slow, floaty jump, terminal speed,
  no fall damage under water, no slide / sprint / jetpack, the current's push, the deck that rises and slides, the whole
  path through `player::step` on LANTERN REEF's sea), `vetf_net` `the_seal_and_a_hazard_death_survive_the_wire`,
  `val_etf` `hud_pieces::seal` tests.

## 105. Crate layout: each map in its own crates (2026-12-08)

Not a gameplay change: where the code lives, so map work builds and tests fast and several maps can be worked on at
once (a map edit used to rebuild all of `val_etf`, or `vetf_sim` and everything above it, and its tests needed the
whole game's test binary).

- **`vetf_sim`** keeps the rules and the older maps (Showhome, Range, Fjord Range, Extraction, Wervik, Harbour Yard).
  It never names the new maps: `vetf_sim::maps::registry` holds a `MapDef` per map (`build`, `scripted_at`,
  `env_hooks`, `raid_plan`, `mover_of`, `extra_spots`), and `by_name`, `scripted_at`, `env_hooks`, the raid's plans
  and riders look the map up there. The trucks' route maths both Harbour maps drive is `vetf_sim::maps::truck_route`.
- **`game/crates/maps/<map>/sim`** (`vetf_map_<map>`): a map's simulation (what was
  `vetf_sim/src/maps/new_maps/<map>.rs` and `<map>/`; the old `<map>.rs` is the crate's `lib.rs`), its raid adapter
  (`raid_plan.rs`, from `vetf_sim::raid::maps`), its `DEF` and `register()`. Its tests register their own map.
- **`vetf_maps`**: registers every map crate (`register()`, which the game calls first in `main`), `IDS`, `by_name`,
  and the tests that need several real maps (the raid on the five extraction maps, the raid clock's late start).
- **`vetf_art`**: the shared art kit out of `val_etf`: `harbour` (mesh, `Paint`, the cel material, kit, props, sky,
  water, containers, cranes, traffic) and the few game types the maps' art uses (`AppState`, `CurrentLevel`,
  `assets_root`, `ViewCamera`, the interior light's set and `LevelSun`, the lighting data, capture mode's map
  states). `val_etf` re-exports each where it was. The art reads the LIGHTING STYLE from `StyleChoice`, which
  `val_etf` keeps in step with the settings.
- **`game/crates/maps/<map>/art`** (`vetf_map_<map>_art`): a map's art plugin (what was `val_etf/src/new_maps/<map>/`;
  `mod.rs` is the crate's `lib.rs`). `val_etf`'s `new_maps` adds the plugins.
- **A map's own paints**: `Paint::Own(&PaintDef { name: "<map>.<paint>", srgb, ..PaintDef::BASE })` in the map's art
  crate (roughness, layer, glow and alpha as fields), so a new colour edits only that map. Two paints are one material
  when their names match. The existing paints are unchanged.
- **Linking**: `game/.cargo/config.toml` links with `rust-lld.exe` (shipped with the toolchain) instead of `link.exe`:
  a one-map rebuild of the game went from about 16-18 s to 14 s and a map art crate's test build from 4 s to 2 s.
  The profiles are unchanged.
- **Data and asset paths are unchanged** (`game/assets/data/new_maps/<map>.ron`, `game/assets/maps/<map>/`).
- Map work: `cargo test -p vetf_map_<map>` (the sim) and `cargo test -p vetf_map_<map>_art` (the art), neither of
  which builds the game. The slow map tests (walks over the whole map, every extract from every spawn) are ignored
  unless the map crate's `slow-tests` feature is on: `--features slow-tests` on one map, or
  `cargo test --workspace --features vetf_maps/slow-tests` for every map.

## 106. Breakable glass, tough glass, through holes and the new maps' bullet holes (2026-12-09)

Breakable glass (DESIGN_DELTAS 69 "Not yet") and bullet holes for the new maps' materials.

- **A pane breaks on one hit.** A pane is a static brush of plain glass (`glass`, never `glass_tough`) that stops
  bullets and stands upright (its thin side faces sideways: `Brush::breakable_pane`). Glass lying flat or steeply
  sloped (a glass floor, a skylight, a step) never breaks, because a player may stand on it. Movers never break.
- **The host decides and every client follows.** The host breaks a pane when its authoritative shot crosses it
  (`server.rs`, after the shot is resolved). Every pane the flight struck breaks, and the bullet carries on through.
  The list of broken panes is the replicated `BrokenPanes` component (protocol 48): `BrokenPane { pane, print, tick,
  at, dir }`. Clients break their copy of the level and play the shatter. A late joiner gets the list and breaks the
  panes quietly (no shards, no sound). Every pane mends when the level or the match phase changes (a new round).
- **Pane id** (also for the kit's glass parts): the pane's index in the level's static brushes (`CollisionWorld::
  brushes`), with `print`, an FNV hash of its box to the centimetre (`pane_print`). A client whose level differs from
  the host's leaves a pane alone if the print does not match, rather than break another brush. A kit piece's glass
  part is a solid of its own, so it gets its own brush index once the kit is baked into the level. That index is
  stable as long as the host and the clients build the same level.
- **As of a tick.** A broken pane is gone for players, sight, throwables and bullets, except for the host's re-trace
  of a shot claimed before it broke (`bullet_spans_as_of`, `trace_as_of`, `check_hit` as of the shot's tick). A shot
  fired just before the pane broke hits as the shooter saw it.
- **The look** (`val_etf/src/glass.rs`, `impacts.ron` `shatter`): shards (as many as the pane's area calls for) fall
  from the pane along the shot. The glass's triangles inside the pane's volume are cut from its mesh. Glass meshes
  are matched by name: a `Name` or glTF material containing "glass", or the blockout's own brush. There is a glass
  sound, and the bullet holes in the pane go with it.
- **Tough glass** (`glass_tough`, `penetration.ron`): Lantern Reef's pressure windows and its moving glass. It never
  breaks. `surface: 4.0, per_m: 20.0, exit_mult: 0.5, loss_per_m: 0.5`: 30 cm of it costs 10 power. The 9 mm (7) and
  the 5.7 (9) stop. The 5.56 (11) passes square-on with about a third of its damage, up to about 30 degrees off
  square; at 45 degrees it stops. The .50 (14) and the .338 (20) pass. AP takes the 5.7 through, and the 9 mm at its
  top tiers. Its holes are a big star crack that stays for the match (`stay`).
- **What glass each map has** (`vetf_maps` `glass_survey`, an ignored test that prints it):

  | Map | Glass brushes | Breakable panes |
  |---|---|---|
  | Range | 4 dividers | 60: the 30 m x 3 m dividers at x = -66, -54, -42 and -30, 15 panes each (below) |
  | Fjord Range | 4 dividers | 68: the same dividers (34 m), 17 panes each |
  | Harbour Front | 2 | 2: 4 m x 2.4 m windows |
  | Plumb Line | 7 | 0: all flat or sloped |
  | Opaline | 3 | 0: all flat (its lift glass is a mover) |
  | Lantern Reef | 1342 | 0: all tough |
  | Showhome, Harbour Yard, Hollow Sun, Hullfall, Rimewell | 0 | 0 (Showhome's glass is in its art kit only) |

  Showhome v3, Extraction and Wervik were not surveyed: they need their LFS files.
- **The Range's dividers are window panes** (`assets/data/range_glass.ron`, `vetf_sim::maps::glass_wall`): each
  divider is split into the fewest equal panes no wider than `pane_m` (2 m: 1.93 m on the Range, 1.95 m on the Fjord
  Range), the full 3 m height (`rows: 1`), with 8 cm steel posts between them. The divider keeps its footprint (line,
  length, height and 10 cm thickness), so the lanes are unchanged. Each pane is its own breakable solid, so one shot
  breaks one pane and its neighbours stay. The panes are pushed before the posts, so a pane's id does not depend on
  the frame. The Fjord Range's build-mode `collision.json` is re-exported (`export_brushes`).
- **Glass drawn as one quad across many panes is cut per pane**: a glass mesh's triangles are split along a broken
  pane's faces and only the parts inside it are dropped (`glass::cut_mesh`; new corners take interpolated attributes).
  The Fjord Range's `kit.glb` is re-exported from the paned brushes (`build_kit.py`), so its art draws each pane and
  its graphite posts; the cut still covers any glass drawn across panes.
- **Exit holes** (69 "Not yet"): the far side of a thin surface a bullet went through takes the EXIT look (torn
  outward in petals) for the kinds in `exit_look` (plaster, cladding, wood, metal, plastic). Glass and cloth show
  their own hole on both sides.
- **See-through holes** (69 "Not yet"): a hole through a surface at most `see_through.max_m` (35 cm: fences and interior walls) thick shows, in
  its bore, an unlit disc of what lies behind: the look colour of the face that a ray through the hole meets within
  `far_m`, else the sky. This is an approximation, not a real view through. Glass needs none: its hole is clear in
  the atlas and the pane is see-through.
- **Holes on doors and other movers** (69 "Not yet"): a mark that finds no static face looks on the level's movers. It
  then follows its mover (re-posed by how the mover moved since the mark was made) and goes when the mover does.
- **New kinds** (atlas 8 x 8, `assets/fx/impacts/_src/build_atlas.py`, procedural; `impacts.ron` `kinds`):
  - Hull: hull plate and heavy steel. A dent scraped to bare steel, sparks.
  - Rock: an angular chipped pit, stone chips. Look `Rock` now marks as Rock (it was plaster).
  - Coral: a crumbly porous pit, pale chips.
  - Fabric: a small frayed tear, no debris.
  - Plastic: a clean hole in a milky halo, a few pale flecks.
  - Foliage: a puff of leaves, no mark (`debris_only`).
  - GlassTough: a crushed bullseye in a dense star crack that stays.
  - Exit: as above.
  - New sprites: `leaf` and `bore`.
- **Which kind a hole is**, the first found:
  1. the forced kind (demos);
  2. a brush's authored material (`impacts.ron` `phys`): tough glass, fabric, plastic and foliage; never on Showhome;
  3. the art under the mark: Showhome's kit materials (`kit`), or a new map's paint. The new maps' art meshes are
     named by their paint; `paints` maps name patterns to kinds, e.g. hull/steel/crane/box to Hull, coral/barnacle
     to Coral, rock/strata/slate to Rock, kelp/leaf/pine to Foliage, tarp/canvas to Fabric, wrap/radome/buoy to
     Plastic;
  4. the brush's look (`looks`).

  The new maps' art is gathered once it has settled, like Showhome's kit (`kit_surface::build_art_surfaces`), and
  again on a new level. The shared `Paint` enum is unchanged.
- **Pictures** (demo modes): `--demo-ui impacts` now shoots a .338 (power 20) through the penetration trace, so it
  leaves exit and see-through holes and stops where that round would. `--demo-ui glass[:x,y,z]` breaks the first
  breakable pane on the line from the camera (host only). `--demo-ui impacts-sheet` shows every kind and variant.
  Pictures are in `art/mocks/impacts/`:
  - `glass_range_before.png`, `glass_range_after.png`: a Range divider before and after one shot. One pane breaks
    between whole ones, and its shards fall.
  - `tough_glass_wide.png`, `tough_glass_close.png`: Lantern Reef's pressure window with star cracks.
  - `holes_sheet.png`, `holes_new_kinds.png`: every kind. The close-up shows, top to bottom, Hull, Rock, Coral,
    Fabric, Plastic, Foliage (no mark), GlassTough and Exit.
  - `see_through_fence.png`, `see_through_fence_zoom.png`: Showhome's fence with the light through its holes.
- **Playtest checklist:**
  1. Range: shoot a pane of a glass divider. That pane alone shatters at once, for you and for a friend who has joined.
     Shards fall away from you, a glass sound plays, and the gap no longer blocks shots, sight or walking. The panes
     either side and the steel posts stay. Check the same on the Fjord Range.
  2. Join late, after a pane broke. That pane is already gone (and only that one), with no shards or sound.
  3. A new round mends every pane.
  4. Harbour Front: break a window from inside and from outside.
  5. Lantern Reef: the pressure windows never break. A pistol or 9 mm leaves a star crack and stops. A 5.56 square-on
     goes through with reduced damage; at a steep angle it stops. A .50 goes through. The cracks stay all round.
  6. Shoot through thin walls, doors and fences. The exit side shows a torn-outward hole, and a thin board shows
     light through the hole.
  7. Shoot a door, then open it. The hole moves with the door.
  8. New maps: hull plate sparks and dents, rock and coral chip (coral pale), tarps tear with no debris, plastic
     punches clean, kelp and leaves puff leaves with no mark.
- **Not yet:**
  - A see-through hole shows a colour, not a view.
  - Holes on movers follow the mover's box frame, which is right for doors and lifts but not for a mover that changes
    shape.

## 107. The campaign's first slice: NIGHT SHIFT on Harbour Yard (2026-12-09)

CAMPAIGN.md 7.7 steps 1-5 (the mission machine, triggered movers, `Mode::Campaign`, the HUD, the lobby's mission
pick). How it differs from CAMPAIGN.md, or settles what it left open; the playtest notes are
`design/systems/CAMPAIGN_PLAYTEST_1.md`.

- **The mission machine is engine-free** (`vetf_sim::campaign`): `MissionRun::tick` takes the squad's frames (feet,
  eye, aim, alive, hurt, F pressed and held) and the enemies, and returns events. The game acts on them
  (`val_etf/src/campaign/host.rs`). Only `MissionState` (objective phases and meters as bytes, the stage, the mover
  runs, intel, beamed frames) is replicated, inside `vetf_net::CampaignState` on the match entity (protocol 49).
- **Radio, banners and intel go out as a numbered feed** on `CampaignState` (its last 8 items), not as reliable
  messages: a client shows the items numbered after the last one it showed, and a late joiner skips items older than
  12 s. One replicated component carries everything the HUD needs.
- **Movers are scripts started by the mission** (`vetf_sim::movers::MoverRuns`: a script, its start tick, its pauses;
  a mover's cycle can be switched off). They answer only for the present tick (no history), so a replay of an older
  tick poses the crane as now. Harbour Yard's crane plays one of three stop scripts once; with its cycle off it rests
  and the yard trucks stay away (their collision and their art). The crane's and the trucks' art now pose on the raid
  clock's ticks, as their collision does (`vetf_art::harbour::YardMovers`); before, the art ran on the simulation tick
  and could drift from the collision by the raid's start.
- **The mode** is `MatchMode::Campaign`: it has teams (the squad is team A, the enemies team B), a lobby, no gear
  points, no variant, no agents dealt, no streak rules, no score or clock end. Its seats are the squad's (1-4); the
  enemies take no seat, and a joiner never evicts one. A map offers it when its card lists "campaign" (`maps.ron`) and
  a mission plays there; otherwise `--mode campaign` falls back to team deathmatch.
- **The lobby's pick** is `MatchSettings::campaign` (`CampaignPick { mission: u8, difficulty }`, the mission as its
  index in campaign order because `LobbyAction` is `Copy`): `LobbyAction::SetMission`, `SetDifficulty`. Missions on
  another map are hidden; `--mission <id>` and `--difficulty` set it from the command line.
- **The drop** is the battle royale's pod fall made short (`campaign.ron` `drop.pod`: 240 m, 4 s to stepping out). A
  frame in its pod is "dead" without a death screen; the campaign's camera rides the pod, then watches a squad mate
  while the frame is down or beamed up. Respawn pods land `near_m` from a living squad member on open ground in their
  sight. The pod is the campaign's own shape (a squat octagonal can), not the royale's.
- **Enemies are seat bots** (CAMPAIGN.md 5) on team B, with a `BotGoal` (GUARD: their spawn point; ATTACK: the
  objective) that `bots::drive_bots` hands the brain as its goal. Their role's gun and health multiplier apply. Not yet:
  the role's own skill and the difficulty's enemy damage multiplier (they play at the lobby's BOT SKILL). At most
  `max_alive` (6) stand at once; the dead go after `corpse_s`.
- **The carrier** (CARRY) is `Wounds::carry_speed`: the move speed times `carry.move_mult`, no jetpack, and the
  sidearm in hand whatever slot it picks (in the shared player step, so prediction agrees).
- **Beaming up** takes a frame out of play: it is marked dead (no feed line, no death count) and held high over the pad
  until the mission ends.
- **The squad wears the mission's LOANER kit** (`campaign.ron` `loaner_kits`) for this slice, whatever its loadout.
  MAG CHECK stays the host's setting, ESTIMATE by default.
- **The end**: the match ends with the mission (`Ended { winner: A }` won, `B` failed), the debrief shows for
  `debrief_s`, then the lobby. Every squad member's game records the result in its own `campaign.ron` (config folder).
- **The time of day**: a mission's `lighting` key (`harbour_dusk`) lights the level in place of the map's own while it
  plays (`lighting::LightingKey`).
- **The props** (the console, the beam pad) are collision boxes in `vetf_sim::campaign::props`, posed with the movers
  every tick (`Level::pose_raid_runs`' extra brushes), and drawn from the harbour kit's parts on those boxes: stand-ins
  for the art session.
- **Dev keys** (host): Ctrl+Shift+C calls the crane, Ctrl+Shift+K downs every enemy.

## 108. Ground and surface look: blended borders, patterns in the cel shader (2026-12-09)

DIRECTION_LOG 73-75. Code: `vetf_art/src/harbour/surface.rs` (data, uniform, the blend edge's mirror), `pattern.rs`
(the patterns' mirror), `mesh.rs` (skirts), `assets/shaders/cel.wgsl` and `cel_blend_prepass.wgsl`. Every number:
`assets/data/surface_look.ron`.

- **One more uniform on the cel material** (`Cel::surface`, binding 101; `CelUniform` at 100 is as it was, so the
  water, the body look and the live reload of `harbour_art.ron` are untouched). `harbour::material(paint, cel)` fills
  it from the paint, so every map has it with no code of its own; RIMEWELL's private copy of `material` fills it too
  (with the map's own wind). `harbour::prop_material` is the flat one for movers (cranes, trucks, road traffic).
- **The blend between two ground paints** (74). Where paint A meets paint B, A is drawn again over B's border
  triangles as a skirt: a copy of each such triangle on B's very corners, with a weight per corner in the vertex
  colour's alpha (`ArtMesh::poly_w` / `tri_w`; `blend_tri`; `blend_ground` and `blend_ground_by` do a whole ground
  from its triangles and a rank per paint). The weight is 1 on the border and `1 - distance / width` away from it,
  on below 0. The shader drops a skirt pixel whose weight is under a world-space noise (`blend_edge`: lobes, smaller
  breaks and a slow swell, bent toward 0.03 and 0.97 and never clamped), so the edge is broken and lobed but hard,
  and fixed in the world. A paint's skirts are a second mesh of that paint, the only meshes with vertex colours;
  everything else draws as before.
  - **The same cut in every pass.** `Cel::specialize` gives a mesh with vertex colours the skirts' prepass
    (`cel_blend_prepass.wgsl`: Bevy 0.19.1's `pbr_prepass.wgsl` plus the cut) in its depth/normal prepass and its
    shadow passes (a depth-only pass gets a fragment stage with no targets). The main pass tests against the
    prepass's depth, so an uncut prepass would leave holes; the cut text is one block, the same in both files
    (a test compares them, and the Rust mirror's constants).
  - **Why a copy of the triangle and a bias, not a lifted strip.** The first version laid a narrow strip a few
    millimetres over the ground. Ground paints with a `Paint::layer` (Sand, Rock, packed snow: layer 1) carry a
    constant depth bias, which the GPU counts in steps of the triangle's nearest depth: a big sand triangle with
    the camera close was pulled centimetres toward the eye and covered a grass strip. A skirt on the ground
    triangle's own corners has the ground's depth to the last bit and counts a bias in the same steps, so
    `SKIRT_BIAS` (a step and a half, on every skirt pipeline, in place of the paint's own) wins over a ground of
    layer 0 or 1 wherever the camera is, and stays under what is painted on the ground (layer 2 and up). Two
    paints' skirts on one triangle lie a millimetre apart (`SKIRT_STEP`), the higher-ranked on top.
  - Limits: a skirt goes over ground of layer 0 or 1. RIMEWELL's material copy steps 500 a layer, so a skirt there
    needs its ground at layer 0. On a triangle of tens of metres under the camera the bias is centimetres at its
    far end, so walked ground under a skirt should be triangles of a few metres.
  - `blend.width_m` (0.8 m) is the default depth; `blend.pairs` gives a pair of paints its own (grass over sand
    2.5 m), which is what lets the swell show.
- **The patterns** (73, 75). A paint named in `paints` gets its kind's pattern, drawn by `cel.wgsl` from the place in
  the world and multiplied onto the lit, banded colour: a broad variation across 5-20 m in two or three tone steps,
  plus the kind's fine marks, each mark a mask with one antialiased pixel at its edge (brush marks, no gradients,
  no image textures). Ground kinds (grass, dirt, gravel, sand, snow, rock, hard) are read from above on flat ground
  and from the side on steep ground (nothing smears down a cliff; rock's strata follow the world height). Built
  kinds (strokes, boards, grain, roof) run along the wall and up it. Fine marks fade out by distance and where a
  pixel covers a mark; the broad variation fades later; a bird's-eye view is the flat colour.
  - `strength` (Off / Subtle / Strong) scales every tone through `levels`. A capture job shows another with the
    state `surface_look` (`"off" | "subtle" | "strong"`), registered for every map (`capture/states.rs` `EVERY_MAP`).
  - **The default is Subtle; the levels are 2.0 and 3.0, set by measuring.** The comparison sheet
    (`art/mocks/capture/ground_look/sheet.png`: RIMEWELL's snow yard and board fence, Harbour's gable wall, its quay
    from eye level and at the feet, the dyke's grass, a bird view; `sheet_cover.png` for the 3D cover) was made
    three times. At level 1.0 a mark changed its pixel by 0.03-0.08 stops (the log of the picture against the
    `off` picture: what the shader was asked for, so the tone mapping hides none of it) and nobody would see it; at
    1.9 it was gentle. At 2.0 the strokes read on a wall 5-10 m away and the ground reads at the feet; 3.0 stops
    short of noisy (grass turns busy first). Concrete and asphalt (Hard, Grain) were flat at any level: their
    pits were 2-3 cm and under 1 % of the area, so their `scale_m` went from 0.12 to 0.3 (pits of 3-5 cm, worn
    patches of 1-2 m). A view along a wall or far down a road still shows little: the marks fade where a pixel
    covers them, which is what keeps them from shimmering.
  - A paint not in the table is flat. Movers are flat whatever their paint (`prop_material`).
  - **Objects stay flat by a flag on the mesh, not by their paint.** Paints shared between big surfaces and small
    things are in the table (Concrete, Wood, WoodDark, Render, Plinth, Sand, Rock). A builder says "this part is an
    object" with `ArtMesh::object(|m| ...)` (what the closure builds, inside a shared mesh) or `ArtMesh::set_flat()`
    (a mesh of its own): the vertices are flagged (`Part::flat`), `into_meshes` writes the flag as UV_0 = (1, 0)
    (the art has no textures; every other vertex keeps (0, 0)), and `cel.wgsl` skips the pattern where the UV says
    so. One paint keeps one mesh and one material; nothing else changes for a mesh without objects. Harbour's
    props (`props::mesh`), loot containers (`containers`) and the yard's things (boxes, racks, crates, cranes,
    forklifts, bollards, barriers, pallets in `kit::piece`) are objects: the containers' sand-coloured straps and
    the mooring ropes are no sand. Ground cover does not stand on an object either. (The other choice, a second
    flat paint per shared colour, would have doubled meshes and left every map to pick the right alias.)
  - **Boards and strokes follow the surface, not the piece.** The shader knows a face's normal, not which way a
    plank was built: on a wall the grain runs along it (or up it, `grain: Up` per paint), on a flat top along the
    wind's line. A deck whose planks run the other way needs its paint set to `Up`.
  - **Not done: grime toward a wall's foot.** The cel material already darkens sides toward the ground
    (`cel.ground`); a second, patterned grime was not cheap to get right per building and was left out.
  - Wind: `wind_from_deg` in the file, or a map's own through `SurfaceUniform::in_wind` (RIMEWELL's story wind).
  - Cost: the pattern is skipped for a paint without one and when the strength is 0. With it, a pixel pays the
    broad variation (two value noises plus their bends) and its kind's marks (two or three hashed cells or noises),
    and nothing past the fade distances. No textures, no extra passes.
- `pattern.rs` and `surface.rs` are the shader's arithmetic in Rust, name for name; tests hold the two together (the
  same numbers function by function, the same kind ids) and say what a pattern does. `SURFACE_PREVIEW=<folder>
  cargo test -p vetf_art export_surface_preview -- --ignored` draws every kind without the game;
  `export_blend_preview` draws a border.
- **Tests and tools that see skirts.**
  - `ArtMesh::fighting_faces` (the maps' `no_faces_flicker` tests) leaves skirts out itself: they lie in their
    ground's plane by design and the bias decides. A map does not need to test `split_skirts().0`.
  - **A map's own chunk splitter must carry `Part::weights` and `Part::flat`** with the vertices it moves, as
    `Part::take_vertex` (one vertex at a time), `Part::append` and `Part::split_skirts` do. A skirt that loses its
    weights becomes a solid face in its ground's plane (SKYFOOT's did); an object that loses its flags takes its
    paints' patterns. There is no shared splitter in `vetf_art` yet.
- **3D ground cover near the camera** (73). Code: `val_etf/src/ground_cover.rs`, `assets/shaders/ground_cover.wgsl`;
  numbers: `surface_look.ron` `cover`, and `cover: Some(Grass | Meadow | Dry | Stones)` on a paint in `paints`.
  - What grows: clumps of three or four blades (one triangle each, in three tones of the ground's colour), low
    stones (a four-sided mound), a few flowers on the meadow kind. 0.15-0.33 m tall, 0.35 m at most (a test): under
    a crouched player's knee. The blades' tones are -0.32, -0.06 and +0.26 stops against the ground and a blade is
    4.5 cm wide at its root: at the first numbers (-0.22 / +0.16, 3.5 cm) the cover only read from a crouch.
  - **Art only.** No collision and nothing in the simulation (the sim never sees a render mesh; the cover mesh
    lives in the render world only). Out of the depth prepass, so no ink outline traces it, no decal lands on it
    and no screen-space effect reads it; out of the shadow maps. Bullet marks ignore it (`impacts` reads the cel
    material's meshes; cover has a material of its own). It does not block sight lines for the bots or the
    netcode, which never knew of it.
  - Where: on up-facing triangles (`min_up`, slopes to 37 degrees) of a paint with a cover, read from the level's
    cel meshes as they appear, for every map with no code of its own. Not on objects, not on skirts, and not where
    another up-facing face lies over the ground within `clear_m` (a road painted on the grass, a slab, a pallet) or
    in its plane and drawn on top (a higher `Paint::layer`). What a mesh gave goes when the mesh does, and only
    the cells it reached into are built again, in place.
  - How: the ground is binned into `cell_m` (8 m) cells; the cells within `range_m` (52 m) of the camera are built
    `builds_per_frame` (2) a frame, nearest first (all at once after a jump of the camera: a spawn, a capture
    shot), and dropped two cells past the range. A cell is one mesh and one draw; its items sit on a jittered grid
    fixed in the world, so a cell is the same whenever it is built. The vertex shader sways the tips on the view's
    clock and shrinks each item into its root at a distance of its own between `fade_m` (22 and 48 m), so the
    cover thins out and is gone before the range ends; nothing is updated per frame on the CPU. The fragment stage
    is `cel.wgsl` with the level's cel numbers and, on every corner of an item, the ground's own normal under its
    root (the ground mesh's corner normals, weighed by where the root lies in the triangle): cover is lit and
    banded as the ground it stands on, on a slope too.
  - **Cover lights by its own normal, never the prepass's.** A view with a normal prepass and no MSAA makes Bevy's
    main pass read every opaque pixel's normal from that prepass (`LOAD_PREPASS_NORMALS`), and the LOD crossfade
    keeps a normal prepass on beside any depth prepass (`crossfade.rs`: contact shadows, decals, TAA, the ink
    outlines), so from MEDIUM up that is every frame. Cover is not in the prepass: a blade took the normal of
    whatever lay behind it, and none at all in front of the sky or the sea, where it came out unlit (a row of dark
    teal hairs along every ridge line; fine at LOW). `CoverExt::specialize` takes the definition out of the cover's
    pipelines (`own_normals`, a test). Anything else kept out of the prepass and lit needs the same.
  - **Counts and budget** (a test holds them): grass is 4.5 clumps a m2, 3 blades each. A full cell is about 290
    clumps, 870 triangles. With open grass all round, about 50 000 clumps and 150 000 triangles are in range
    before the shader thins them; past 22 m a growing share is shrunk to nothing and costs its vertices only, and
    past 48 m all of it. About 170 cells and draw calls at the most; a cell out of view is culled by its box. Dry
    ground is a fifth of that. One build is the scatter (a few hundred points against the cell's triangles) and one
    mesh upload. The cover has no quality preset yet: `cover.enabled` and the capture state `ground_cover`
    (`"on" | "off"`) switch it; a preset should scale `per_m2` and `fade_m` if a low-end machine needs it.
  - Limits: a mover that parked on covered ground when it appeared keeps the cover under its first place away
    (movers' faces are read once, where they appear). A ground triangle more than 64 cells across grows nothing
    (far hills). Seabeds: a paint with a cover grows it under water too; give an underwater ground its own paint.

## 109. Sights: a collimated holo mark and a scope picture with its surroundings (2026-12-22)

DIRECTION_LOG 84. Code in `val_etf/src/weapon_models/optic_view.rs`, numbers in `weapon_models.ron`.

- **The holo's mark** (`reticles`, `shaders/reticle.wgsl`) is drawn on the sight's `_Reticle` pane at infinity along the
  gun's own axis, so a shift of the gun under the eye doesn't move it off the target. Line widths are in pixels. An
  optic without a `reticles` row keeps its exported mark.
- **The scope picture** (`scope_view`, `shaders/scope_view.wgsl`) covers the screen for every magnified optic but the
  thermal: a clear window onto the zoomed view, the ruled reticle, the eyepiece, and the surroundings out of focus. The
  reticle does not change size with the zoom.
- **The surroundings** come from a second camera, a child of the view camera, on only while a scope is up. It draws the
  whole scene again in a 360 px high picture; what that costs has not been measured. `surround: false` turns it off and
  leaves the outside dark. The gun moves to render layer 29 meanwhile, so the zoomed view never shows it.
- **Model textures**: the reworked Mako has baked maps (2K body, 1K parts), and the holo its own set. The models keep
  their node names, sockets and magazine window extras.

## 110. A game played alone: no network, and ESC pauses it (2026-12-22)

For the tutorial quests, which are played alone and offline. `NetRequest::HostOffline { map, lobby }` starts the same
game as `NetRequest::Host`, on the same server code, with these differences (`net.rs`):

- `Session::access` is `JoinAccess::Offline` and `Session::alone()` is true. The host's own WHO CAN JOIN setting is left
  as it was. No internet session, no LAN address, no invite, and friends see no game to join.
- The server's socket is on `127.0.0.1` at any free port, so a taken hosting port doesn't stop the game. The seat check
  has no free seats, so nothing else on the PC gets in either.
- **The ESC menu pauses it** (`pause_alone`): virtual time stops, and the fixed ticks with it, while the ESC menu or a
  screen opened from it is up. The network runs on real time, so a long pause drops nobody. The menu says "Paused", and
  its last row is LEAVE GAME. Settings still save while paused (`save_soon` counts real time).
- `val_etf --host <map> --live --offline` starts one from the command line.

## 111. Tutorial quests are missions: QUEST 1, NOBODY HOME (2026-12-22)

The first tutorial quest is a campaign mission on Harbour Front (`data/campaign/missions/q1_nobody_home.ron`), played
alone and offline. What the mission files gained for it:

- **`loot`**: a mission may loot. Looting is on while it is picked, `boxes` are containers with fixed items (`kind`: a
  CONTAINERS prop whose parts open one space, such as `duffel` or `ammo_box`), and with `empty_start` the squad lands
  with nothing but the frame. The map's own `extraction` loot spots are in play as well.
- **`Do(...)` objectives**: Jump, Sprint, Slide, Jet, Search(box), Arm (a gun with a round in it), Reload, MagCheck. A
  deed counts only once its objective is live, except Search: a box opened early counts later.
- **`hint`** on an objective: a line under the crosshair until it is done. `{Jump}` and the like become the player's own
  key. An INTERACT prompt in reach goes first.
- **`machine`** on a role: the wave spawns a HOUND or SKITTER with `health_mult` of its health in place of a seat bot. It
  hunts as it does anywhere; the wave's `behaviour` is not used.
- A required INTEL objective marks the first item still to find. `respawn_<stage>` places are also where a lone frame's
  new pod lands.

`NetRequest::Mission { id }` starts one from the menu: offline, no lobby, and back to the menu after the debrief.
HOST GAME's settings are not touched. The missions stand in a last chapter of `campaign.ron`, so the campaign's own
missions keep their places.

## 112. Every sight and gun baked, and a housing round the aimed view (2026-12-22)

DIRECTION_LOG 86. Builds on 109.

- **`scope_view.frames`** (`weapon_models.ron`) gives a kind of scope a picture of its housing, drawn round the window
  in place of the plain eyepiece: the 3x (`prism`) and the 1-3x (`variable`). The pictures are 3:2, as tall as the screen
  and clear in the window; `window` is its share of the height. The housing takes its brightness from the surroundings.
- **`Scope::Variable`** is the 1-3x's own reticle, a lit ring with four ticks round a dot at every zoom.
- **A `reticles` row with `ring_deg: 0`** is a plain dot (the red dot and the pistol dot).
- **The thermal sight** (`render/thermal.rs`) keeps no more colour in the highlights than in the rest, so sunlit walls
  turn grey instead of bright green. Bodies still glow white-hot.
- **Models**: `assets/weapons/<gun>/build_<gun>2.py` run the gun's old builder with extra parts and bake one atlas for each
  exported file (`round5/r5rework.py`, `gunlib`). `attachments/finish` does the same for the stocks, muzzles, grips and
  tactical parts, and writes only the game's copy. Node names, sockets, origins and extras are unchanged.
- The `_base_lod1` files of the guns are not remade: the game never loads them. Each gun now carries a 2K atlas, and
  what that costs in video memory and loading time has not been measured.

## 113. The liquid shield (2026-12-22, DIRECTION_LOG 83)

Replaces the halo (sections on halo cores, arcs, tier caps and worn plates no longer apply).

- **Rules** (`vetf_sim` `shield.rs`, `shield.ron`): `Tank { grade, capacity }` on the loadout, `ShieldState { fuel, grade }`
  on the life. A bullet burns `damage x pen[tank grade]`; the round that empties the tank carries the rest on to health.
  Energy weapons, fire, blasts and the claw go through the same pool; gas still goes round it. No recharge, so an EMP has
  nothing to hold any more.
- **Vials** (`items.ron` `vial_1..4`): fill the tank to the vial's own capacity, `TankTooWeak` in a lesser tank. Kits hand
  out the grade of the loadout's own tank. A life, a streak reward and a captured frontline zone fill it.
- **Loadout**: one tank costs 1 / 2 / 3 / 5 points and weighs Light / Medium / Medium / Heavy. Old saved loadouts and
  presets read as the tank of their best head or torso tier.
- **Raids**: a SHIELD port in place of the core sockets; shield ports (the grade, `ItemKind::Tank` in the code) and vials
  are loot. One found is empty.
- **Net** (protocol 53): the tank's grade is public; fuel goes to its owner only (`OwnShield`); a hit confirm carries the
  fuel's grade for its colour.
- **Balance** (`tests/balance.rs`): torso shots are unchanged. Heads no longer have a pool of their own, so a spray that
  climbs into the head kills sooner (Mako, grade II, two body one head: 3 rounds, was 5), and legs and arms are covered
  too. RIP can no longer be aimed at bare legs under a full shield.
- **Bots** take cover for a low shield only while they still carry a vial.
- **Look** (`render/port.rs`, `port_look.ron`): an infill port of the grade on the left forearm of the models listed there
  (the white frame). The refuel is posed in code over whatever the body does (`pose_refill`, both arms by IK), the same in
  first and third person: the gun goes away (first person) or hangs on its sling (third), the right hand brings the vial from
  the hip, jabs it straight in with the thumb on top, and it drains. `render/armor.rs` and its plates are gone.
- **For a HUD**: `render::port::ShieldReadout` (grade, capacity, fuel, fluid, refuel). The level it shows during a pour is
  what is coming; the shield has it only when the refuel is done.

## 114. A boss and his crew: THE STEVEDORE on Harbour Front, and the dockers as bots (2026-12-22)

design/systems/ENEMIES.md C2. Numbers in `data/bosses.ron`; code in `vetf_sim::boss`, `vetf_net::boss`, `val_etf::boss`.

- **Who**: the Stevedore and three dockers (LASHER, TALLYMAN, WINCHMAN). They are players the host simulates, like bots,
  on a side of their own (`Team::C`, hostile to everyone), and take no seat, no raid spawn and no team score. Their
  bodies are hidden frames of `frames.ron`: **another model is one `model` there** (`scale` is new, 1 for everyone else).
- **Bots wear the dockers** (`bots.ron` `bodies`, in turn; the user, 2026-12-22): every bot, and the campaign's human
  enemies. Only the look and the hitboxes; the gun, the health and the speed stay the bot's.
- **Their guns**: the MAKO, the WR-8 Walrus and the MG-60 PELICAN. The PELICAN is a `hidden` gun (no loadout offers it;
  `server::crew_loadout` lets a crew carry it). Its numbers are a first guess, and its shot is the Heron's for now.
- **When**: a raid on Harbour Front rolls for them (`chance`), then for one of three spots. `VETF_BOSS=<spot id>` brings
  them every raid at once (`freight_deck`, `depot_court`, `yard_crane`).
- **The hook**: a wound-up throw on a wire. It is dodged by a slide or by cover; caught, `Wounds.drag` pulls the victim
  toward him inside the movement step, so prediction and collision stay as they are.
- **The crane's swing**: any crane beam with a clear way to his target sweeps its hook by twice, the shadow first. It is
  worked out from the crane's own script at a tick, so only its start goes over the wire (`BossShow.swing`).
- **His fist** up close, **drums** (a molotov's fire) and a second spot under half his health; with two dockers down he
  leaves his place and hunts.
- **For a quest**: `boss::spawn::boss` / `docker`, `Entrance.unbeatable` (`Health.floor`), `Boss::finish(player)` and the
  message `BossFinished`.
- Deaths by them read as `DeathCause::Hook` and `DeathCause::Crane`; protocol 54.
- **Hitboxes** sit on the drawn bodies (122), the boss's hook arm in each of its places too.

## 115. The loot scanner (2026-12-22, DIRECTION_LOG 89)
The rules are in `design/systems/LOOT_SPAWNS.md` ("The loot scanner"). How it is built:
- **On in raids** (`LootRules::scanner`, `world_loot::scanner::has_scanner`); off everywhere else, where nothing changed.
- **`Container::live`**: which parts can be opened, host only. `WorldContainer::empty` is never set for a scanner match's
  furniture, or it would tell what had been in play.
- **`LootSpot::fixture`**: furniture the map draws. Its boxes are on `WorldContainer::boxes`; F ray-tests them from the front.
- **Net** (protocol 57): `vetf_net::loot_scan` (`LootScanAsk`, `LootScanFound`, `LootNear`, `LootScanHeard`), and
  `ContainerView::of`, the world container a compartment belongs to. The quests now follow a cabinet's second and later
  compartments too, which they missed before.
- **The look** (`render/scan_glow.rs`, `scan_glow.wgsl`): one fullscreen pass before TAA that reads the main pass's depth.
  It needs no prepass and no material changes, and does nothing between scans. At most 48 things glow, the nearest first.
- **Keys**: a new action, Loot scanner, on Z. The map ping, which does nothing yet, loses Z as its second key (settings
  version 7).
- **Sound**: `items/loot_scan`, a placeholder.

## 121. The link spike, its temporary cut, and the palm launch (2026-12-22)

DIRECTION_LOG 87. Network protocol 55.

- **The link spike** takes the throwing knife's place, with its numbers (`throwables.ron` `knife`; the code still says
  `ThrowKind::Knife`). It flies point first. A wall, floor or ceiling it meets squarely holds it by the point
  (`Projectile::tip`, `stuck_m`), a shallow one turns it aside, and it is picked up from there. RMB stabs.
- **The cut** (`knife.link_cut`): a spike that gets past the shield and hurts a body that lives on cuts its link: the
  EMP's stun (`Wounds::jam`: jetpack jammed, slower, swaying view, broken-up HUD) at `power`, for `thrown_s` (1.5 s) or
  `stab_s` (2.5 s). It always wears off, and is always shorter than the EMP grenade's shortest (3 s). A shield that
  takes the whole hit stops it. Teammates are not cut.
- A thrown spike that cut a link **stands in the body** for as long as the cut lasts (`ThrowWorld::stick`,
  `ThrowNews::KnifeHit::stuck_s`), goes where it goes, then drops. Any other drops at once. Range dummies are stunned the
  same, but the spike drops off them.
- **The palm launch** (`render/throw_arm.rs`, `player_anim.ron` `palm_throw`): every throwable hovers before the open
  right palm, a held throw draws the arm back while the ring in the palm brightens, and the release thrusts the palm
  out. The spike's stab is the same arm. Seen in first person and on everyone else's body (they had no throwing animation
  before). A gun stays tucked in the left hand meanwhile.
- **Captures**: a cast frame's `throw: (item: Knife, act: Charge)` holds a throw still, and `own: true` shows it on our
  own first-person arms.
- **Aiming** (`throwable/aim.rs`, `throwables.ron` `throw.aim`): LMB with a grenade in hand throws at the spot you look at
  (`ThrowStyle::Aimed`). `solve_throw` test-flies the throw a few times to allow for its bounce and roll, and tries
  lower ones under a roof; the charge follows from the speed. Host and client work it out alike. RMB's soft lob and
  the grenade wheel's quick throw (the bots' too) are unchanged. Holding LMB no longer sets the strength, so the
  strength bar is gone.
- **The sketch paper** (`render/throw_line.rs`, `render/sketch.rs`, `sketch.ron`): with a grenade in hand the flight, its
  end, the distance and the sums are drawn over the view, and one fullscreen pass turns the world into a coarse, tinted
  picture. Players keep their colours. It always shows; THROW LINE is only for the spike now.
- **`bank_shots`** (`frames.ron`): the drawing goes on past a wall bounce (REARVIEW); for others it stops at the wall.
- Known gaps: a spike in a door or a crane stays where it was when that moves; the forearm does not open (the robots'
  models have no moving plates there yet).

## 122. Hitboxes on the drawn body, and RAIN out of the game (2026-12-22)

The user: "could we make sure the hitboxes are the same like the models themself?", "remove the rain model form the game".
Network protocol 56 (with the worn packs).

- **Your own shots meet the body you see** (`render/hit_bones.rs`): each player robot has about 25 boxes that hang on its bones
  (`hitboxes.ron` `bones`), so they move with it in every pose. Your game tests your bullets against them.
- **The host** draws nobody. It checks a claimed hit against the stance's own boxes (`boxes`, `crouch`, `slide`) and the
  profile's `reach`, which holds every pose a body can take (looking up and down, striding, strafing). `reach` is wide:
  it keeps fair hits from being refused and stops only claims well off the body.
- **Bots, knives** and everything else on the host meet the stance's boxes, now fitted to the robot as the game poses it.
- The three dockers and THE STEVEDORE have boxes of their own too. A profile's `scale` is its frame's.
- A body that is not drawn, or whose profile has no `bones`, is hit on its upright boxes, as before.
- **A model gets its boxes** from `tools/hitboxes/fit_hitboxes.py` (its head comment has the steps). The test
  `the_bone_boxes_hold_the_robots_in_every_pose` checks them. To see them over the bodies: a capture job with
  `cast: (hitboxes: true)`, like `art/mocks/capture/robot_hitboxes/job.ron`.
- **RAIN is gone**: the white robot (`a1`) is the fallback body and arms, and what STANDARD and HOVER wear. Her source
  stays in `assets/characters/rain`, since the robots' skeleton and clips are made from it. Bots wear the dockers (114).

## 123. A fixed 2x sight, and a darker thermal (2026-12-23, DIRECTION_LOG 90)

- **`optic_2x`, "2x SCOPE"**, fits every gun that takes the 3x prism: zoom 2.0, a little slower to aim and steadier than a
  red dot, free in the loadout, 1 x 1 in the pack. It is loot (the L2 weapon tables, Uncommon boxes).
- Its aimed view is drawn like the other scopes (`Scope::Duplex`, `duplex()` in `scope_view.wgsl`): posts from three
  sides, open round a small lit chevron whose tip is the point of aim. Its look is the `duplex` frame in
  `weapon_models.ron`. The settings page scales it together with the 3x and the 1-3x.
- An optic counts as magnified from 2.0 up, not above it.
- **The thermal's world is darker**: `feel.ron` `thermal.world_gain` 0.4 (was 0.55), and the new `world_highlight_gain`
  (0.45) holds bright walls and the sky down. `hot` went up so bodies stay white.
- **The minimap is hidden while the thermal picture is on** (`minimap/view.rs`); it covered the picture's corner.
- **Fixed**: the game closed when a body was taken away in the same frame the thermal picture recoloured it (a respawn,
  a body loading). The recolouring now skips a body that is gone. Pinned by
  `a_body_gone_in_the_same_frame_is_no_error`.

## 124. Films over the menu: the intro plays in the game (2026-12-23)

The user, about the intro film "Good morning": "looks great so maybe the first quest is just watching the intro?"

- **`film`** (`crates/val_etf/src/film/`, `film.ron`, `film.wgsl`): the message `PlayFilm { id }` starts a film over the
  main menu, and exactly one `FilmEnded { id, how }` answers it: `Played`, `Skipped` or `Failed` (no such file, broken, or
  not in the menu). While it plays everything else is silent and nothing under it gets a key or a click.
- **Skipping**: hold SPACE (or ESC, ENTER, the left mouse button). The hint shows at the start and after any key.
- **The file**: 1080p AV1 without grain, about 29 MB for 81 s, plus the sound as an OGG. The game adds the grain. Made with
  `art/briefs/intro/_src/film/game.sh`.
- **The decoder** is `rav1d` 1.1.0 (BSD-2-Clause), without its assembly so that no build needs nasm. On the user's PC it
  decodes about 96 pictures a second on 4 threads; the film needs 24. Development builds switch its debug checks off
  (`Cargo.toml`), or it could not keep up. It runs on its own thread, a few pictures ahead, and the sound's position is
  the clock.
- **The film itself is not in git and not in releases** (`assets/_film/`, ignored; the release packer leaves out folders
  that start with `_`), because its voice is not cleared for release. Without it the film fails at once: its quest stays
  open and says so, and holds nothing up. Once the voice is cleared: rename the folder, drop the line in `.gitignore`,
  add `*.ivf` to Git LFS.

## 125. Spare shields, raid refuels and wearing repairs (2026-12-23, DIRECTION_LOG 93)

- **Where it holds**: `Loadout::raid`, set by the host on every loadout (`raid/host.rs` `mark_loadouts`) in a raid from the
  menu and in the campaign. Off, nothing below does anything.
- **The shields**: `Loadout::tank` is the main one and `Loadout::spares` the other two. `ShieldState` keeps the one that is
  on in `fuel` and `grade`, where all damage already looked, and the others in `off`. `ShieldState::tank_on` is the tank a
  hit meets. The numbers are `shield.ron` `spare`.
- **The switch** (`items::ShieldSwitch`): `InputFrame::switch_shield`, predicted by the owner, and the host turns the shield
  on when it is done. The gun is down meanwhile. Fire, aim and reload keep it from starting and break it off. The sim does
  not know the fuel, so the client sends the key only when a spare has some.
- **A vial** goes in the first shield that takes it, the main one first. If the shield that was on is empty, the one just
  filled comes on. `items.ron` `raid_use_s`: 5 s for every vial.
- **Repairs** (`Health::repair`): the zone's `max` drops by `items.ron` `wear.share` of what was gained, by
  `Loadout::durability` (0 to 3), never below `wear.floor` of `Health::full`. Nothing gives durability yet: the ship's
  workshop will, so everyone is at 0.
- **Gear**: two more ports, SHIELD 2 and SHIELD 3, take a shield port up to `spare.max_grade`. All worn shields start a
  raid's life full; one put on later is empty. Things saved with six ports still read.
- **Private**: others get the spares' grades (their ports show on the forearm), never the fuel; `OwnShield::spares` is the
  owner's.
- **Shown**: the HUD's big tube is the shield that is on, two short ones under it the others; a region's bar gets shorter by
  what repairs wore off. The inventory has both places under the shield.
- PROTOCOL_VERSION 62, settings version 8 (the new key).
