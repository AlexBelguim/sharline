# Bot AI: handover (2026-12-08)

From the session that built AI step 1 (DIRECTION_LOG 52; `ENEMIES.md` part A; `AI_TECH.md` section 9 step 1) to the
dedicated AI agent. Nothing is committed. Its aim, senses and skill-level work is meant to stay as the base.

## 1. What was built

### Files
| Where | What |
|---|---|
| `game/crates/vetf_sim/src/ai/mod.rs` | `BotSkill` (RECRUIT, REGULAR, VETERAN, ELITE), `Gait`, `Body` (head, chest and hips points, velocity, gait, firing, dark), `Noise`, `move_noise`, angle helpers |
| `ai/senses.rs` | `Perception`: a view cone with a focus, and a detection meter over head, chest and hips (a body shows even with its head hidden). Speed depends on distance, gait, cone position and darkness; a muzzle in view fills it at once. Looks are staggered (`update_hz` busy, `idle_hz` idle). Hearing reads noise radii with a position error. `on_hit` turns it toward the attacker. `track` re-checks one to three rays a tick |
| `ai/memory.rs` | `Memory` / `Contact`: last seen spot and velocity, heard spots, forgetting, target choice, "lead" (where to look next) |
| `ai/aim.rs` | `Aim`, the human hand: reaction time that grows with how far off-centre the target is; a flick limited by turn rate and acceleration that lands off by a share of the distance and settles; tracking with perception lag, partial lead and a smooth noise; partial recoil control; a flinch when hit |
| `ai/mind.rs` | `decide(&Situation) -> Act`: Fight > Suppress (through cover it can pierce, at the last seen spot, at most `wallbang_s`) > Reload when empty > Turn toward a lead > calm top-up > Look |
| `ai/legs.rs` | `Footwork`, the legs (see section 2), and the `clear` wall and ledge probe |
| `ai/tests.rs`, `ai/legs_tests.rs` | Senses, hearing, memory, aim distributions, the decision table, the probe, fairness (300 seeded scenes: it never fires at what it has not perceived), and footwork measurements |
| `ai/duel.rs` | The duel harness: a bot with the real Mako against a scripted target, using real hitboxes. `duel_table` is `#[ignore]`d; it reads `bots.ron` from disk or `VETF_BOTS_RON`, with `VETF_DUEL_N` duels per cell |
| `ai/bench.rs` | The `#[ignore]`d tick-cost bench: 11 bots on Harbour Yard, new code against the old head scan |
| `game/crates/vetf_sim/src/bot.rs` | `BotTuning` (parses `bots.ron`), `BotBrain::think` (senses, memory, decide, aim, trigger and reload) and `fight_legs`, `aim_point`, `Lob` (grenade launcher), `BotSees` / `BotWorld` / `Hit` |
| `game/assets/data/bots.ron` | Every number. Shared: `sight`, `hearing`, `memory`, `aim_point`, `fire` (bursts by distance band), `legs`, `idle`. Per skill: `senses`, `aim`, `footwork` |
| `game/crates/val_etf/src/bots.rs` | `drive_bots`, the host side (section 3) |
| `game/crates/val_etf/src/royale/bots.rs` | Battle royale legs: roaming on the nav grid, which waits while `BotBrain::legs_on` |

Shared files touched, small edits only: `vetf_sim/src/data.rs` (`MatchSettings::bot_skill`, `WeaponSpec::noise_m`);
`assets/data/weapons.ron` (one `noise_m` per gun); `vetf_net/src/protocol.rs` (`LobbyAction::SetBotSkill`,
PROTOCOL_VERSION 44, which also covers the machines session's `machines` setting); `val_etf/src/server.rs` (the
`SetBotSkill` handler); `val_etf/src/lobby.rs` (the BOT SKILL toggle and summary rows; REGULAR by default).

### Measured
Duel harness (300 duels per cell; ENEMIES A5 targets in brackets):

| | RECRUIT | REGULAR | VETERAN | ELITE |
|---|---:|---:|---:|---:|
| First shot after a target appears in its focus at 20 m (s) | 1.53 | 1.14 | 0.86 | 0.67 |
| Hits per round, still target, 20 m | 37 % (35) | 53 % (50) | 62 % (62) | 78 % (72) |
| Hits per round, A-D strafing target, 7 m | 19 % (15) | 31 % (28) | 39 % (40) | 55 % (50) |
| Head share of hits, 15 m | 10 % (5) | 14 % (15) | 27 % (28) | 35 % (40) |

Tick cost (Harbour Yard, 12 players, 11 bots, 120 Hz, release build): 0.008-0.009 ms a tick and 28 rays, against 0.011 ms
and 66 rays for the old per-tick head scan. This times the bot code only.

## 2. Half done

**The footwork rewrite** (`ai/legs.rs` `Footwork`, `bots.ron` `legs` plus each skill's `footwork`, and the tests in
`ai/legs_tests.rs`) is code-complete. It answers the first playtest note ("constantly strafing"):
- In a fight it mostly holds and shoots, with its feet still. Strafe bursts happen mainly within `duel_m` and are always
  followed by a hold.
- Direction changes come at uneven moments.
- Beyond `stop_to_shoot_m` it stands still to shoot.
- Hurt on its health, it may walk to the nearest spot its attacker cannot see, wait crouched, and peek back out the way it
  came.
- After its target drops, it may move a few metres.

Measured: it strafes 12 / 22 / 32 / 38 % of a 7 m duel (the old legs: about 80 %); direction-change intervals have a CV of
about 1.0 (the old legs: 0.27); it does not move at 25 m. The vetf_sim tests and the bench pass, but **only in an isolated
copy**. The real tree has not compiled since, because `maps/new_maps/lantern_reef.rs` (the new-maps session) declares
modules whose files are not there yet. The `val_etf` side of the change (the `fight_legs(t, skill, ...)` call,
`t.legs.keep_for`, the royale's `legs_on`) has not been compiled, and none of it has been playtested.

**Not started** (the second playtest note, "they almost don't move and just start running left and right when getting shot
at"):
- movement before a fight: roaming toward fights and sounds, checking corners, taking angles, pushing a weak enemy,
  repositioning when an angle is burned;
- one committed response to being shot: cover, crouch or peek, push and duel, or retreat and heal (bots never use heal
  items);
- tests for speed and distance covered out of a fight, and for the share of strafing after a hit.

## 3. Why bots stand still, then strafe when shot

The code paths:

```text
FixedUpdate, host only (SimSystems::Simulate, before simulate_authoritative)
  val_etf bots::drive_bots
    gather: every living player's Body (Body::of_pose), footsteps (move_noise), gunshots (weapon.since_shot within
            1/idle_hz, radius weapons.ron noise_m), landings (held 1/idle_hz), hits on each bot (health or shield total
            dropped; attacker from ServerPlayer.last_attacker)
    BotBrain::think(t, skill, &BotSees, &mut BotWorld, weapon, lob, sidearm, dt)  -> InputFrame (view, buttons)
       Perception::tick / on_hit  ->  Memory  ->  mind::decide -> Act  ->  Aim::engage / observe / step  ->  trigger
    movement, the first of these that applies:
       BotBrain::fight_legs(...) -> Footwork::step        (in a fight, or walking to cover or a new spot)
       else FRONTLINE only: BotBrain::head_for(post)       (computed before think, only while it has no target)
       then gas: gas_way_out overrides
    ctl.frame.movement = view_move(frame.yaw, dir)  (movement is relative to the view)
  val_etf royale::bots::drive_royale_bots (battle royale only, after drive_bots)
    when !brain.legs_on: Roam::think on the NavGrid (into the circle, loot spots, wander), the view along the walk
    (look_along), SPRINT on long legs, JUMP when stuck; an urgent circle overrides the fight legs.
```

Why it plays as "stands still, then wiggles when shot":
1. **There is no movement out of a fight in TDM and FFA.** With `Act::Look`, `think` only glances round within
   `idle.arc_deg` of the spawn facing, and `drive_bots` adds no walk except FRONTLINE's post and gas escape. Only the
   battle royale roams, because only it has a nav grid (`royale/nav.rs`, built in `royale::bots::build_nav` for royale
   maps only). So a bot stands at its spawn until it spots or hears someone.
2. **A hit is what starts the fight.** A bot facing away doesn't see you (it has a cone). Hearing only turns it
   (`Act::Turn`) and never moves it. Your shot (`Hit`) makes `Perception::on_hit` point its memory at you and it flinches;
   it turns, spots you, and gets `Act::Fight`.
3. **Then the legs only strafe.** In the build that was playtested, the step-1 legs ran on every fight tick and strafed
   about 80 % of the time, flipping side every 0.5-1.4 s with one global block for every skill. That is the left-right
   run. The footwork rewrite (section 2) cuts this, but still only acts in a fight, after a hit, or after a kill. Point 1
   is untouched.

Where to work:
- **Movement before a fight:** a new walking goal in `drive_bots` (a FRONTLINE-like `head_for`) or, better, the royale's
  `Roam` plus `NavGrid` built for TDM and FFA maps too. `head_for` walks straight with no paths; `Roam` has paths.
- **The response to a hit:** `BotBrain::think` sets `hurt_by` when hit on health; `fight_legs` hands it to
  `Footwork::on_hurt`. That is where to pick and commit one response.
- **Strafing:** `Footwork::step` (`Move::Burst`) and the per-skill `footwork` numbers.

## 4. Known issues
- **First-shot times are slower than ENEMIES A5's targets.** ENEMIES' own detection times at 20 m (0.8 / 0.6 / 0.45 /
  0.35 s) plus its reaction times already exceed its first-shot targets. The spec values were kept; this needs a design
  call.
- **Protocol:** 44 = BOT SKILL plus the machines setting. The guns session's `WeaponState::heat` / `vent` change the
  network format too and need 45. `vetf_net`'s `the_upload_estimate_covers_a_moving_players_state` fails on them
  (120 < 122 bytes; `net.ron` `upload.player_bytes`).
- **Unused settings:** `battle_royale.ron` `bots.strafe_s` and `fight_range_m` are no longer read; royale fights use
  `bots.ron` `legs.keep_m` (times `keep_gun_frac` of the gun's range).
- **Hit detection is a drop in health or shield total**, credited to `ServerPlayer.last_attacker`. Bleeding or gas
  damage can flinch a bot and send it for cover from an old attacker.
- **Cover search is straight lines only:** `legs.cover_dirs` directions at two `cover_m` distances, a straight walk, no
  paths. The peek walks back to where it was hurt.
- **Not modelled yet:** darkness (`Body::dark` is always false; the host has no light query); suppressors don't lower
  `noise_m`; reload and mag-check sounds are not heard; bots never heal.
- **No `--bot-skill` command-line flag** and no DESIGN_DELTAS entry.
- **The duel harness bot never moves** (`BotSees::moving` false), so it measures aim, not footwork.
- **The lobby's BOT SKILL row** (a fourth control row) has not been checked for fit in the panel.
- **Playtest checklist:** the session notes have one (bot senses, aim, BOT SKILL row, footwork):
  `side-session-notes/.../bot-upgrade-step1.md`.
