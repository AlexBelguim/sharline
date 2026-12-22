# Enemies and AI: bot players, machines and bosses

**Status: a proposal.** Nothing here is decided until it is in `art/DIRECTION_LOG.md`. The user asked (2026-12-07):
"if possible make the ai players act more like real enemies and maybe add some robots like the boston dogs, take inspo
from arc raiders, and the bots should be great to play against, and maybe some bosses like in escape from tarkov with
spawnpoints and behaviours".

- The technical plan (architecture, navigation, budgets, netcode, build order) is `design/systems/AI_TECH.md`.
- The concept-art prompts for every machine and boss are `design/systems/ENEMY_CONCEPT_PROMPTS.md`.
- Missions that use these enemies are `design/systems/CAMPAIGN.md` and its lore in `CAMPAIGN_LORE_BIBLE.md` (written in
  parallel). This file defines the units and the spawn rules; the campaign defines what players do with them. C11 lists
  what the campaign asks of this file.
- The new maps' own proposals are in `design/maps/<id>/` (plan drawings now, `MAP.md` later). Section C11 lists what was
  taken from them and what is still to reconcile.

**Mood references only.** Arc Raiders (heavy, loud, readable machines that every raider fears), Escape from Tarkov
(bosses with guards, known haunts and a spawn chance) and Boston Dynamics' quadrupeds (how a legged robot moves) are
mood. No name, shape, design, ability set or map is taken from them. Every unit below is our own.

## Contents

- **0.** In short
- **1.** Principles: what "great to play against" means here
- **Part A.** Bot players that feel like real enemies (A1-A16)
- **Part B.** The machine roster (B0-B12)
- **Part C.** Bosses and the spawn system (C0-C11)
- **D.** Decisions for the user

---

## 0. In short

- **Bot players** today stand still, see all round, aim at your head and turn at a fixed rate. The proposal gives them
  a human aim model (reaction, flick and settle, tracking lag, partial recoil control, flinch), real senses (a view
  cone, a detection meter, hearing from the noise radii already in `movement.ron`, a memory of where you were), legs in
  every mode (a navigation grid for code-first maps, cover, peeking, reloading and healing behind cover), a decision
  layer (push, retreat, investigate, flank), squad play (callouts, trades, crossfires) and a set of deliberate
  mistakes. Four skill levels and five personalities, all in RON.
- **Machines**: the colony's own automation, still running after everyone left (a lore proposal: **the Caretakers**).
  Nine types: **HOUND** (quadruped hunter), **SKITTER** (swarm), **LOOKOUT** (spotter drone), **PICKET** (sentry),
  **TRESTLE** (heavy walker), **PLOW** (shielded pusher), **LONGSIGHT** (sniper), **CRADLE** (nest) and **LAMPREY**
  (aquatic). Each has breakable parts that change its behaviour, a tell before every attack, and salvage.
- **Bosses**: one per map, eight in all, half of them rogue robot frames with guards (**the Unlinked**, a lore
  proposal) and half big Caretaker machines with escorts. Each has known spawn points, a spawn chance, a behaviour,
  phases, tells and signature loot.
- **Spawn system**: spawn zones, groups rolled per raid, roaming patrols, an alarm that escalates, despawning out of
  sight, and hard caps per map so the host's CPU and upload hold.
- **First step (a week):** the new aim model, senses and memory, combat strafing in every mode and a BOT SKILL setting
  in the lobby, on today's bots, with tests (AI_TECH section 9).

---

## 1. Principles: what "great to play against" means here

1. **Same rules as players.** A bot player presses the same buttons a player does (`InputFrame`): same movement,
   recoil, magazines, reloads, heals and damage. It never moves faster, never fires faster and never skips a reload.
   Today's bots already work this way, and that stays.
2. **Fair information.** A bot knows only what it saw, heard, was hit by or was told by a squadmate. It never sees
   through walls, never reads health it could not see (it sees the shield flash and hears a heal, like a player), and
   never knows what is in a box before it opens it.
3. **Readable.** Every enemy shows what it is about to do: bots call out with audible robot chirps; machines change
   their sensor colour as they notice you and wind up before they attack. Players should be able to say why they
   died.
4. **Beatable through skill.** Strafing, flanking, sound discipline, smoke, baiting a peek, shooting weak points,
   breaking line of sight: each must work, and work for a reason the player can learn.
5. **Varied.** Skill level times personality times squad role for bots; nine machine types with different counters;
   eight bosses with different fights.
6. **Data first.** Every number is in RON (`bots.ron`, `machines.ron`, `bosses.ron`, per-map spawn files), so it can be
   tuned without a rebuild (CLAUDE.md).
7. **Original.** Our names, shapes and fights. References are mood only.

---

# Part A. Bot players that feel like real enemies

These are the bots that sit in player seats (TDM, FFA, FRONTLINE, the battle royale) and, later, the NPC frames of
extraction raids and the boss guards. One brain serves all of them; the mode changes their goals.

## A1. What bots do today

Read from the code (2026-12-07):

| Part | What it does | Where |
|---|---|---|
| **Seat** | A bot is a player the host simulates: no client, no link. It takes a seat, joins the smaller team, gives its seat to a joiner, respawns at once. | `val_etf/src/bots.rs` |
| **Gun** | Bots carry the round-5 guns in turn (Mako, Bison, Hornet, Heron, Warden) and engage only within each gun's range (`bots.ron` `guns`: Bison 12 m, Hornet 30 m, rifles 60 m). A sidearm comes out when the main gun runs dry in a fight. | `bots.ron`, `vetf_sim/src/bot.rs` |
| **Sight** | Every tick it checks every enemy **head** within `range_m` (60 m) with a line-of-sight ray. **No view cone**: it sees all round. Smoke hides heads; an EMP stun blinds it. It keeps the enemy it is on, else takes the nearest. | `bot::pick_target_through` |
| **Reaction** | A head must stay in sight for `reaction_s` (0.45 s) before it turns. Out of sight for `forget_s` (1 s), the target is forgotten. | `BotBrain::think_armed` |
| **Aim** | It turns toward the head plus a random offset of up to `aim_error_deg` (0.6 degrees, rolled per burst) at a constant `turn_deg_per_s` (240). It fires once within `fire_cone_deg` (1.5 degrees), in bursts of 5 with a 0.6 s pause, always aiming down sights. | `BotBrain::think_armed` |
| **Recoil** | Each shot's kick moves its view; it pulls back at its turn rate, so it controls recoil almost perfectly. | `BotBrain::on_shot` |
| **Through walls** | The enemy it is on stays its target behind cover its bullets go through, and it keeps shooting at the enemy's **true** head position. | `pick_target_through` |
| **Legs: TDM, FFA** | None. It stands where it spawned. | |
| **Legs: FRONTLINE** | Out of a fight it walks **in a straight line** to the live post (no paths round walls). | `BotBrain::head_for` |
| **Legs: battle royale** | A 3 m walkable grid with A* (`royale/nav.rs`). It walks into the circle, visits 2-5 loot places (taking scripted "finds", not the real boxes), wanders, jumps or steps aside when stuck, and in a fight strafes at about 18 m. It never goes indoors, climbs, jets or uses ziplines. | `vetf_sim/src/royale/{nav,bot}.rs`, `val_etf/src/royale/bots.rs` |
| **Hazards** | It walks out of gas by the nearest way. | `bots::gas_way_out` |
| **Grenade launcher** | In the LAUNCHERS variant it lobs onto your feet with the right arc. | `bot::Lob` |
| **Cost** | A full lobby of 8 bots and a client costs the host about 0.93 ms per tick at 120 Hz (all of the simulation, not only the bots; DESIGN_DELTAS, frame stats). | |

## A2. Its weaknesses

1. **It is a turret.** In TDM and FFA it never moves, so it is an aim trainer, not an opponent.
2. **It sees behind itself.** No view cone and no detection time beyond the flat 0.45 s, so sneaking up on it does
   not work, and flanking is pointless.
3. **It only sees heads.** A body in the open with the head behind a box is invisible to it; a head peeking over cover
   is a full target. Both feel wrong.
4. **Head-only, near-perfect aim.** 0.6 degrees of error is 16 cm at 15 m: it lands headshots on a still player up
   close almost every burst, and its recoil control is nearly perfect. At range it is weaker than a player only
   because of the 60 m cap.
5. **Robotic turning.** A constant 240 degrees per second, no overshoot, no settle: it looks like an aimbot slowed
   down.
6. **Strafing does not beat it.** It aims at where your head is this tick, so moving does not make it miss (its only
   lag is the turn rate).
7. **It knows where you are through drywall.** While it keeps its target behind thin cover it aims at your true
   position: a wallhack for as long as you stay its target.
8. **No ears and no memory.** It ignores gunfire and footsteps, and after 1 s it forgets you entirely: it never checks
   where you went.
9. **No sense of its own health or ammo.** It reloads in the open when empty, never heals, never retreats, never
   pushes a weak enemy.
10. **No team.** Bots never share what they see, trade a kill or set up a crossfire.
11. **No throwables or movement tech** (apart from the launcher variant): no slide, jetpack or zipline.
12. **One fixed rhythm.** Five-round bursts and 0.6 s pauses at every range with every gun.
13. **One difficulty.** The host cannot make bots easier or harder.
14. **Navigation needs terrain.** The battle royale grid only works on maps with a height field (`ground_at` returns
    nothing without `world.terrain`), and it has one floor per cell, so code-first maps like Harbour Yard and
    Showhome get no grid, and no bot goes upstairs.

## A3. The new bot, in layers

```
 SENSES            sight (view cone, detection meter) · hearing (noise radii, shots) · damage taken · callouts
    ↓
 MEMORY            contacts: last known position, when, how sure, threat · danger spots · own state
    ↓
 MIND              utility choice, a few times a second: FIGHT · TAKE COVER · PEEK · RELOAD · HEAL · PUSH ·
                   RETREAT · INVESTIGATE · HUNT · FLANK · HOLD ANGLE · THROW · OBJECTIVE · LOOT · EXTRACT
    ↓
 BODY              aim model (where the crosshair goes) + legs (path, cover, strafe, slide, jet, zipline)
    ↓
 INPUT FRAME       the same buttons a player presses
```

The squad layer (A8) sits beside MEMORY: squadmates share contacts and take roles. The machine brains in Part B use
the same SENSES and MEMORY with their own MIND.

## A4. Senses

### Sight

- **View cone.** A bot sees inside `fov_deg` (110 by default) around where it looks, with full speed inside the
  central `focus_deg` (40) and slower detection out to the cone's edge. Nothing behind it.
- **Detection meter, per enemy.** A contact is not known at once. A meter fills from 0 to 1, and the bot reacts when it
  is full. It fills faster for:
  - more of the body visible (rays to the head, the chest and the hips: each visible point counts a third);
  - nearer (full rate within `near_m` 10, a quarter at `far_m` 80, nothing past `max_m`, which is the gun's range plus
    a margin);
  - moving (sprinting x1.6, walking x1.0, still x0.6, crouched and still x0.4);
  - firing (a muzzle in view fills the meter at once within 40 m);
  - in the focus (x1.0) or the edge of the cone (x0.35);
  - lit (inside a dark interior volume x0.6; DIRECTION_LOG 31 made interiors dark).
  The meter drains when the contact is out of sight. A full meter that drains past `lose_at` turns the contact into a
  memory (below), not a live target.
- **What counts as visible.** Any of the three points, not only the head (fixes A2.3). The bot aims at what it can see
  (A5).
- **Smoke, gas, EMP**: as today. Smoke blocks sight rays (`ThrowWorld::sight_blocked`), the gas haze does not
  (DIRECTION_LOG 32), an EMP stun empties every meter and blinds it for the stun.

### Hearing

The noise radii already exist in `movement.ron` `noise_radius_m` but nothing reads them yet. Bots use them:

| Sound | Radius (m) | Source |
|---|---|---|
| Walk, crouch | 0 (silent) | `movement.ron` |
| Jog / sprint / slide / landing | 18 / 28 / 24 / 22 | `movement.ron` |
| Jetpack start / loop, zipline | 45 / 40 / 30 | `movement.ron` |
| Mantle, reload, mag check | 12 / 8 / 5 | `movement.ron` |
| Heal item in use | 6 (proposed) | new, `items.ron` |
| Gunshot | rifles 120, DMR 140, Warden 220, shotgun 100, SMG 90, pistol 70 (proposed) | new, `weapons.ron` `noise_m` |
| Grenade burst, launcher | 150 | new, `throwables.ron` |
| Bullet snapping past within 3 m | instant awareness of the shooter's rough direction | new |

- A bot within the radius (times its `hearing_mult`) hears the event. It does not learn the exact spot: it gets a
  position with an error of `hear_error_frac` (0.15) of the distance, plus a smaller error for loud sounds.
- Walking is silent, as for players. Sneaking works against bots for the same reason it works against people.
- Heavy halos are louder (`heavy_mult` 1.2, already in the data).

### Damage

- Being hit gives the rough direction of the shooter (as the player's damage indicator does) and fills that contact's
  meter by 0.5.
- A hit on the bot's shield is seen as a shield flash, like a player sees it; a broken shield it can read from the
  break effect.

### Callouts

A squadmate's contact arrives after `callout_delay_s` (0.6-1.4 s, rolled) and plays an audible chirp from the caller
(A8): enemies hear it too, so a player learns the bot has spotted them.

## A5. The aim model

The core of "feels like a person". The bot no longer turns at a constant rate to the head. It behaves like a hand on a
mouse: a reaction, a fast flick that misses a little, a settle, then tracking that lags a moving target.

### How it works

1. **Reaction.** Once the detection meter is full, the bot waits a reaction time before its hand moves. It is rolled
   per sighting: `reaction_s` ± `reaction_spread_s`, plus `off_angle_s_per_45` for each 45 degrees the target sits off
   its view (a target behind it takes longer), plus `busy_s` if it is already fighting someone else.
2. **Flick.** The view moves toward the aim point with a speed profile that accelerates and brakes (`max_turn_deg_s`,
   `turn_accel_deg_s2`). It ends short of or past the point by `flick_error_frac` of the angle it travelled (a 60
   degree flick at 0.15 lands up to 9 degrees off).
3. **Settle.** A correction pulls the view onto the aim point over `settle_s`, slowing as it closes. The bot may fire
   during the settle once within its fire cone, so the first shot of a fast flick often misses. A short `confirm_s`
   (0.05-0.12 s) passes before the first shot.
4. **Tracking.** While on target it follows a delayed view of the target: where the target was `perception_lag_s`
   ago, extrapolated by `lead_frac` of its velocity. A target that changes direction (an A-D strafe) makes it overshoot
   in the old direction. On top, a smooth wander (`track_noise_deg`, a slow random drift) that grows with the target's
   angular speed across its view (`noise_per_rad_s`) and with its own movement (`self_move_noise_deg`).
5. **Aim point.** By default **centre mass** (the chest). It moves up toward the head by `head_bias` (more when the
   target is still and close, less at range), and it aims at whatever is visible: only a head over a box, it aims at
   the head; only legs under a car, the legs.
6. **Recoil.** It counters `recoil_comp` of each shot's kick, applied `recoil_comp_lag_s` later. The rest piles up, so
   long sprays climb. It picks its burst by distance (below) to stay inside what it can control.
7. **Flinch.** A hit taken kicks its view by `flinch_deg` (more on HP than on shield, as `combat.ron` `aim_punch`
   does for players) and multiplies its tracking noise by `flinch_noise_mult` for `flinch_s`. Bullets snapping past
   within 2 m add `suppress_noise_deg` for 0.5 s.
8. **Fire discipline by distance and gun:**

   | Range | Automatic gun | DMR / pistol | Bolt / pump |
   |---|---|---|---|
   | Under 12 m | full auto, re-aim every 6-10 rounds | fast taps | fire when in the cone |
   | 12-35 m | bursts of 3-6, 0.15-0.3 s pauses | taps at 0.25-0.4 s | in the cone and settled |
   | Over 35 m | bursts of 2-3 or taps, 0.3-0.5 s pauses | taps at 0.4-0.6 s | settled for `long_settle_s` |

   Hip fire only within 6 m and while moving fast (as players do); otherwise it aims down sights.
9. **Through walls.** It may keep firing at a target that just went behind cover its bullets pierce, for at most
   `wallbang_s` (0.8 s), aimed at the **last seen point plus the target's last velocity**, never at the true position
   (fixes A2.7).

### Skill levels

The host picks BOT SKILL in the lobby (new setting; default REGULAR). Each level is one block in `bots.ron`.

| Knob | RECRUIT | REGULAR | VETERAN | ELITE |
|---|---:|---:|---:|---:|
| `reaction_s` (median) | 0.55 | 0.40 | 0.30 | 0.22 |
| `reaction_spread_s` | 0.15 | 0.10 | 0.07 | 0.05 |
| `off_angle_s_per_45` | 0.15 | 0.12 | 0.08 | 0.05 |
| `max_turn_deg_s` | 300 | 450 | 600 | 720 |
| `flick_error_frac` | 0.25 | 0.18 | 0.12 | 0.08 |
| `settle_s` | 0.45 | 0.32 | 0.22 | 0.15 |
| `perception_lag_s` | 0.20 | 0.15 | 0.11 | 0.08 |
| `lead_frac` | 0.0 | 0.3 | 0.6 | 0.8 |
| `track_noise_deg` (still target) | 1.4 | 0.9 | 0.6 | 0.4 |
| `noise_per_rad_s` (deg per rad/s of target motion) | 2.0 | 1.4 | 1.0 | 0.6 |
| `recoil_comp` | 0.45 | 0.65 | 0.80 | 0.90 |
| `head_bias` | 0.05 | 0.15 | 0.30 | 0.45 |
| `flinch_deg` / `flinch_s` | 3.0 / 0.6 | 2.5 / 0.5 | 1.8 / 0.4 | 1.2 / 0.3 |
| `fov_deg` | 100 | 110 | 120 | 120 |
| Detection at 20 m, whole body, walking (s) | 0.8 | 0.6 | 0.45 | 0.35 |
| `hearing_mult` | 0.7 | 0.9 | 1.0 | 1.1 |
| Mistake rate (A13) | x1.5 | x1.0 | x0.6 | x0.3 |
| Uses throwables, slides, jets | rarely | sometimes | yes | yes, well |

Human reference: a simple visual reaction is about 0.25 s; finding a target on screen and moving onto it takes
0.3-0.6 s for most players. ELITE sits at a strong player, not at a cheater.

### Targets for tuning (the duel harness, A16)

These are what the numbers above should produce, measured in the headless harness against a scripted target with
the Mako. They are design targets, not promises.

| Situation | RECRUIT | REGULAR | VETERAN | ELITE |
|---|---:|---:|---:|---:|
| First shot after a target appears in its focus at 20 m (s) | 0.9-1.2 | 0.65-0.85 | 0.45-0.6 | 0.32-0.45 |
| Body hits per round fired, still target, 20 m | 35 % | 50 % | 62 % | 72 % |
| Same, target strafing A-D at 7 m | 15 % | 28 % | 40 % | 50 % |
| Share of hits on the head, still target, 15 m | 5 % | 15 % | 28 % | 40 % |
| A REGULAR player-like script beats it 1v1 from an even start, Mako vs Mako | 75 % | 50 % | 30 % | 15 % |

## A6. Fight craft: cover, peeking, reloading, pre-aiming

### Cover

- **Cover points** come from the map's navigation grid (AI_TECH section 3): every walkable cell next to something that
  stops bullets, with what it hides (a body standing: **full cover**; a body crouched only: **half cover**) and which
  directions it hides from. They are generated per map and cached.
- **Choosing one.** A bot scores cover points within `cover_search_m` (12) by: hidden from every known enemy's last
  position; how exposed the walk there is; its distance to the target against its gun's preferred range (Bison 8 m,
  Hornet 15 m, Mako 25 m, Heron 40 m, Warden 60 m); an angle on the target different from its squadmates' (A8); not
  the cover it just lost a fight from; not within 4 m of a squadmate.
- **It moves cover to cover**, sprinting or sliding across open ground, and never stands still in the open for longer
  than `max_open_s` (1.5 s) unless it is winning the fight.

### Peeking

From full cover it chooses a peek by personality and situation:

| Peek | What | Used when |
|---|---|---|
| **Wide swing** | Steps or slides well out, gun up, already aimed at the expected spot. | Aggressor; shotguns and SMGs; enemy known to be reloading or hurt. |
| **Shoulder peek** | Shows a shoulder for 0.2-0.3 s and pulls back, to draw a shot and learn where the enemy is. | Enemy position unsure. |
| **Jiggle** | 2-4 fast in-out steps of 0.15-0.3 s, firing only if it lands on target. | Long angles; against a scoped player. |
| **Crouch peek** | Rises from half cover, fires a burst, drops. | Half cover; DMR. |
| **Re-peek elsewhere** | Moves to the other side or another cover before showing again. | After being seen or hit at a spot; chance `repeek_other_side` (0.6-0.9 by skill). |

Knobs: `peek_hold_s` (0.6-1.5), `jiggle_steps` (2-4), `repeek_other_side`, `swing_wide_chance` per personality.

### Reloading and healing behind cover

- It reloads when its magazine is low (a `reload_at_frac` of 0.3, out of a fight 0.7) **and** it is in cover or has
  not seen an enemy for `calm_s` (2 s). Running dry in a fight it draws the sidearm (as today) or breaks line of sight
  first.
- It heals when a vital zone (head or torso) is under `heal_at_frac` (0.5) or its shield is broken and it is calm. It
  breaks line of sight first, picks the heal that fits (shield cell for a broken shield, repair patch for a zone), and
  does not heal with an enemy pushing it within 10 m (it fights instead).
- Reload and heal sounds are heard by enemies (A4): a player who hears a bot reload can push it.

### Pre-aiming and holding angles

- **Moving**, it aims at the most likely threat: the last known position of an enemy, else the nearest open corner,
  doorway or stair top along its path (the grid's **watch points**, AI_TECH section 3), at head height.
- **Holding**, it aims at the angle an enemy would come from, and switches between two angles every few seconds if it
  holds two.
- **Entering a room**, it checks the corners in turn (`clear_corners`; RECRUIT often skips them, A13).

## A7. Decisions

### The choice

A few times a second (`think_hz` 8) the bot scores each action and takes the best, with a bonus for the action it is
already doing (`stick` 0.15) so it does not dither. Each score is a product of a few curves over facts the bot knows
(its health, ammo, distance, the contact's freshness, squad state). The curves are in RON (AI_TECH section 2).

| Action | Rises with | Falls with |
|---|---|---|
| **FIGHT** (shoot from here) | a fresh, visible contact; good cover here; in its gun's range | low health; outnumbered; empty gun |
| **TAKE COVER** | being shot at; low health; reloading needed; standing in the open | no cover near; enemy weak (push instead) |
| **PEEK** | in cover; contact known but not visible; healthy; loaded | low health; long since the contact was seen |
| **RELOAD** | low magazine; calm or in cover | enemy visible and close |
| **HEAL** | a hurt vital zone; broken shield; calm; heals carried | enemy close or pushing |
| **PUSH** | enemy weak (its shield broke, it is reloading, it fled, it is alone against two); own health high | own health low; enemy holds a good angle |
| **RETREAT** | own health low; outnumbered; no heals; out of ammo | cornered (no way back); enemy weak |
| **INVESTIGATE** | a sound heard and not explained; calm | already fighting |
| **HUNT** | a contact lost a few seconds ago (search its last position and the ways out) | contact stale (`hunt_give_up_s` 20) |
| **FLANK** | a squadmate pins the enemy; a route out of the enemy's sight exists | alone; enemy pushing |
| **HOLD ANGLE** | defending an objective; Anchor personality; a choke in front | |
| **THROW** | enemy known behind cover (frag, molotov); open ground to cross (smoke); enemy pushing (molotov) | cooldown; friends in the blast |
| **OBJECTIVE** | the mode's goal (post, circle, extract) | in a fight |
| **LOOT** | a container or wreck near; bag space; calm | in a fight |
| **EXTRACT** | bag value; raid time left; hurt and no heals | |

### Pushing when the enemy is weak

A bot knows a target is weak only from what a player would see or hear: the target's shield broke (the break effect),
it heard the target reload or heal, the target stopped shooting and backed off, or its squad outnumbers the enemy in
that fight. Then PUSH scores high: it swings wide, slides in, or throws first.

### Retreating and healing when hurt

Under `retreat_at_frac` (0.35) of a vital zone, or two zones broken, it backs off along a path away from the threat's
sight (AI_TECH: the threat-aware path cost), heals, and comes back or holds. ELITE bots retreat early and come back from
another angle; RECRUIT bots often fight on and die (A13).

### Investigating and hunting

- **INVESTIGATE**: it walks (silent, as players do) toward the heard position, pre-aiming it, stopping at cover on
  the way, for up to `investigate_s` (12). It gives up and goes back to its goal if it finds nothing.
- **HUNT**: after losing a contact it searches the last known position, then the likely ways out of it (the grid's
  routes from that spot), within `hunt_radius_m` (25), for `hunt_give_up_s` (20).

### Flanking

FLANK needs a squadmate on the same contact. The flanker asks for a path to a spot beside the enemy (60-120 degrees off
the pinning bot's angle), with the cost of every cell the enemy could see from its last position raised
(`flank_exposure_cost`). It moves quietly when within hearing range, then attacks when the pinner opens fire or when it
gets there (whichever comes first). Squads only flank with one bot at a time.

## A8. Squad coordination

Bots of one team (TDM, FRONTLINE) or one squad (extraction NPCs, boss guards) share a **blackboard**:

- **Callouts.** A bot that spots, hears or is hit by an enemy posts the contact after `callout_delay_s` (0.6-1.4 s).
  The others treat it as a memory, not a sighting: they pre-aim and move, but still have to see the enemy to shoot.
  Each callout plays a short **robot chirp** from the caller, different for "spotted", "hit", "reloading", "pushing"
  and "down": players hear what the bot squad is doing. (Our own voice set; no words needed.)
- **Roles.** When a squad fights one contact it gives out roles: one **pinner** (fights from cover, suppresses),
  at most one **flanker**, the rest **support** (crossfire positions). Roles are rechosen when someone dies.
- **The trade.** When a squadmate is fighting, the nearest free bot moves to a spot with sight of the attacker's last
  position within `trade_window_s` (2.5). When a squadmate dies, the nearest bot pre-aims where the killer was and
  either holds that angle or pushes it if the killer is likely hurt.
- **Crossfire.** Support picks cover whose angle on the target differs by at least `crossfire_min_deg` (60) from the
  pinner's.
- **Suppression.** The pinner keeps firing short bursts at the last known position (with no sight) for up to
  `suppress_s` (3) while the flanker moves. Suppression costs ammo, so it is only done with a flanker on the move.
- **Spacing.** Bots keep `spacing_m` (4) apart and never stack in one doorway, so one grenade cannot take them all.
- **Revive and drag**: not in today's rules. If downed states come later, the support role gets a REVIVE action.

## A9. Throwables

Bots carry what the mode gives (TDM/FFA loadouts, loot in the BR and extraction). They use the existing flight
prediction (`throwable::predict_launch`) to pick a throw: a few pitches are tried and the one that lands nearest the
target is used.

| Throwable | Used to |
|---|---|
| Frag / launcher | flush an enemy known to be behind cover; punish a camper who has not moved for 6 s |
| Smoke | cross open ground; cover a retreat or a heal; block a sniper's lane |
| Molotov | deny a push through a door; flush a room; never into smoke (smoke puts it out) |
| EMP | before a push on a group; against machines (B1) |
| Gas | fill a room it will not enter |
| Knife | a finishing throw at a fleeing, hurt enemy within 12 m (VETERAN and up) |

Per throwable a cooldown (`throw_cooldown_s` 15) and a "never into a friend" check. Bots treat incoming throwables as
players do: they move out of the blast circle of a grenade they see land, and out of fire and gas (already).

## A10. Movement tech, used sensibly

| Tech | When a bot uses it | Knob |
|---|---|---|
| **Strafe** | In every fight in the open: A-D at a random period of 0.25-0.7 s, a crouch now and then (not spam). | `strafe_period_s`, `crouch_spam_max` |
| **Slide** | Crossing open ground between covers; a wide swing round a corner; escaping. Only from a run, as for players. | `slide_chance` |
| **Jump** | Over low obstacles (grid links); a jump-peek over a crate (ELITE only, rare). | `jump_peek_chance` |
| **Jetpack** | Grid **jet links** to high ground and gaps (AI_TECH section 3); a quick escape upward; never to hover in the open. Fuel is the same as a player's. | `jet_use` |
| **Zipline** | Grid **zipline links** when the path is shorter; it lets go at the end like a player. | `zip_use` |
| **Mantle** | Grid mantle links (ledges that `movement.ron` `mantle` allows). | |
| **Walk** | When near a known enemy and not yet seen: silent, as for players. | `sneak_m` |

The rule: tech serves a goal (reach cover, high ground, escape, a flank). Bots never bunny-hop for its own sake, and
RECRUIT bots barely use it.

## A11. Goals per mode

| Mode | What bots go for |
|---|---|
| **TDM** | Map control by lanes (a per-map hint of lanes and key spots, e.g. Harbour Yard's quay, yard and warehouse, and the crane as high ground). The squad picks one or two lanes, holds or pushes them, rotates to where the last fight was. |
| **FFA** | Solo hunters: they move between key spots, investigate gunfire (FFA is loud), third-party fights, avoid getting caught between two. |
| **FRONTLINE** | The live post: attack it with a path (not a straight line), hold it with anchors at its edges, retake it when lost. Spawn-move aware. |
| **Battle royale** | As today (circle, loot, wander) plus: real boxes and wrecks (A12), buildings and upper floors (layered grid), rotating early when hurt, third-partying fights they hear, holding a building in late circles. |
| **Extraction** (when the mode exists) | Loot and extract like a player (A12), or NPC roles (Unlinked drifters, boss guards; Part C). |
| **Campaign / PvE** | Squad allies or enemy NPCs; their goals come from the mission (CAMPAIGN.md). |
| **Range** | Unchanged: the range's target bots are their own thing (`range_modes.ron`). |

## A12. Looting and extracting

For bots that play a raid like a player (battle royale bots now, extraction fill bots later):

- **Looting.** A bot knows a container's type from its look (as a player does), not its contents. It opens boxes for
  real (the same interact time and the same host roll), so it never empties a box before a player could. It values
  items by rarity and type (`items.ron`), keeps the best within its bag's grid, and fits better gear when calm (a
  better gun, halo cores, a bigger bag).
- **Its route.** Personality decides it: a **Rat** goes for quiet places and edges, an **Aggressor** goes for the hot
  zone. Every bot avoids a place where it heard a fight in the last 30 s unless it is an Aggressor.
- **Extracting.** EXTRACT rises with its bag's value (`extract_value`), with raid time left under `extract_time_s`
  (6 minutes), and when it is hurt with no heals. It paths to the nearest extract its side can use (LAYOUT section 6),
  approaches carefully (extract campers exist), and stands in the zone for the timer like a player, watching the ways
  in.
- **It gives up loot to live.** A bot will drop a fight to keep a full bag (Rats more than others).
- **What it carries is real**: its wreck holds what it looted, as players' do (already true for the battle royale's
  finds).

## A13. Mistakes that make them fun to beat

Every bot makes some of these, more at lower skill (the mistake-rate row in A5). Each is a chance in RON, so they can
be tuned or turned off.

| Mistake | What a player can exploit | Knob (REGULAR) |
|---|---|---|
| **Reloads in the open** sometimes, instead of in cover | Push on the reload sound | `open_reload_chance` 0.25 |
| **Re-peeks the same angle** after losing a trade | Pre-aim and wait | `repeek_same_chance` 0.3 |
| **Tunnel vision**: locked on one target, slower to notice a second | Flank while your friend holds it | `tunnel_detect_mult` 0.5 |
| **Overcommits**: chases a retreating enemy too far, into a trap | Bait and fall back to your squad | `chase_too_far_chance` 0.3 |
| **Searches the wrong side** after losing you in smoke or round a corner | Reposition and catch it from behind | `hunt_wrong_way_chance` 0.35 |
| **Skips corners** entering a room | Hold a corner | `skip_corner_chance` 0.3 |
| **Misses the first shot** of a fast flick (built into the aim model) | Strafe on contact | `flick_error_frac` |
| **Hesitates** between two targets | Peek with a friend at once | `split_hesitate_s` 0.3 |
| **Gives itself away**: chirps its callouts, sprints near enemies | Listen | always on (chirps), `careless_sprint_chance` 0.2 |
| **Wastes a grenade** on a spot you already left | Move after being seen | `stale_throw_chance` 0.3 |
| **Panics at low health**: runs in the open instead of to cover | Finish it | `panic_run_chance` 0.25 |
| **Forgets its ammo**: occasionally runs dry mid-spray | Push on the click | `count_slip_chance` 0.1 |

## A14. Personalities

Orthogonal to skill: a personality weights the actions in A7. Each bot gets one at spawn (rolled from a per-mode mix in
`bots.ron`).

| Personality | Plays like | Biggest weights |
|---|---|---|
| **Aggressor** | Pushes, swings wide, chases | PUSH, wide swing, short range guns |
| **Anchor** | Holds angles and objectives, rarely moves | HOLD ANGLE, FIGHT, crouch peeks |
| **Flanker** | Goes round, comes from behind | FLANK, sneak, quiet routes |
| **Marksman** | Long angles, relocates after shots | DMR/Warden, jiggle peeks, high ground |
| **Rat** (raids only) | Loots quietly, avoids fights, extracts early | LOOT, EXTRACT, RETREAT |

## A15. Data (RON)

Today's `bots.ron` grows; its current keys stay valid (the guns list and ranges keep working). A sketch:

```ron
(
    name: "BOT",
    default_skill: Regular,
    guns: [ /* as today */ ],
    sidearm_range_m: 25.0,
    skills: {
        Regular: (
            senses: (fov_deg: 110.0, focus_deg: 40.0, near_m: 10.0, far_m: 80.0, hearing_mult: 0.9,
                     hear_error_frac: 0.15, detect_rate: 1.6),
            aim: (reaction_s: 0.40, reaction_spread_s: 0.10, off_angle_s_per_45: 0.12, max_turn_deg_s: 450.0,
                  turn_accel_deg_s2: 5000.0, flick_error_frac: 0.18, settle_s: 0.32, confirm_s: 0.08,
                  perception_lag_s: 0.15, lead_frac: 0.3, track_noise_deg: 0.9, noise_per_rad_s: 1.4,
                  self_move_noise_deg: 0.6, recoil_comp: 0.65, recoil_comp_lag_s: 0.06, head_bias: 0.15,
                  flinch_deg: 2.5, flinch_s: 0.5, flinch_noise_mult: 2.0, wallbang_s: 0.8),
            mistakes: (open_reload_chance: 0.25, repeek_same_chance: 0.3, tunnel_detect_mult: 0.5, /* ... */),
        ),
        // Recruit, Veteran, Elite ...
    },
    tactics: (think_hz: 8.0, stick: 0.15, cover_search_m: 12.0, max_open_s: 1.5, reload_at_frac: 0.3,
              heal_at_frac: 0.5, retreat_at_frac: 0.35, investigate_s: 12.0, hunt_radius_m: 25.0,
              hunt_give_up_s: 20.0, throw_cooldown_s: 15.0),
    squad: (callout_delay_s: (0.6, 1.4), trade_window_s: 2.5, crossfire_min_deg: 60.0, suppress_s: 3.0,
            spacing_m: 4.0),
    personalities: { Aggressor: ( /* action weights */ ), Anchor: (), Flanker: (), Marksman: (), Rat: () },
    mix: { Tdm: [(Aggressor, 3), (Anchor, 2), (Flanker, 2), (Marksman, 1)], /* per mode */ },
)
```

The utility curves themselves (A7) live in `bots.ron` `utility` (AI_TECH section 2 has the format).

## A16. Testing

### Unit tests (engine-free, in `vetf_sim`)

The brain stays engine-free and deterministic for a seed, as today. New tests, each a small scene of boxes:

- **Senses:** no detection outside the cone; detection slower at range and at the cone's edge; faster for a sprinting
  target; walking is silent and sprinting is heard at its radius; a heard position has an error within its bound; no
  sight through a solid wall; smoke blocks, gas does not.
- **Fairness (the most important set):** over thousands of random scenes, a bot never aims at, fires at or paths
  toward an enemy it has neither seen nor heard nor been told about; through-wall fire never follows the true position
  past `wallbang_s`.
- **Aim:** reaction-time distribution within its band; never turns faster than `max_turn_deg_s`; first shot after a
  flick lands within `flick_error_frac`; an A-D strafing target is hit less than a still one; flinch raises the
  error; recoil compensation leaves the planned share of climb.
- **Decisions (table-driven):** given a situation (health, ammo, contacts, cover), the chosen action. For example:
  empty magazine and an enemy in sight at 20 m with cover 3 m away: TAKE COVER, not RELOAD; target's shield broken
  and own health full: PUSH; heard a sprint behind and calm: INVESTIGATE.
- **Cover and peeks:** a chosen cover hides the body from the enemy's last position; a re-peek uses the other side at
  the planned rate.
- **Squad:** a callout arrives after its delay; a trader reaches sight of the killer's spot in the trade window;
  crossfire angles at least 60 degrees apart.
- **Navigation** (AI_TECH section 3): every spawn reaches every key spot; paths never pass through solids; jet links
  are climbable with a Heavy halo's rise.

### The duel harness

A headless `#[ignore]` test (run on purpose, through the host agent's `--cpu` slot) that plays thousands of seeded
1v1 fights in small box arenas, bot against a scripted "player" (strafes, peeks, holds) and bot against bot, and
prints the A5 tuning table. It is how the skill numbers are set, and it catches a change that makes bots too strong.

### What the user should look for in playtests

The user does the playtesting (agents do not run the game). A checklist per round:

1. **Does it feel like a person?** No snap onto your head; a visible flick and settle; misses when you strafe.
2. **Can you sneak up on one?** Walking behind it should work; sprinting behind it should not.
3. **Did it ever see you when it should not have?** Note the spot (a fairness bug).
4. **Does it use cover?** It should duck to reload and heal, peek from different sides, and not stand in the open.
5. **Does it push you when you are weak and back off when it is?**
6. **Do bot squads trade and flank?** Do you hear their chirps and can you use them?
7. **Are the skill levels different enough?** RECRUIT should be easy for a new player; ELITE should beat you sometimes.
8. **Which mistake felt fair, which felt stupid?** Name it; each one is a single knob.
9. **Does any bot get stuck?** Note the map and spot.
10. **Frame rate** with a full lobby of bots (the PERFORMANCE OVERLAY's SERVER line).

---

# Part B. The machine roster

## B0. Who they are (lore proposal)

**The Caretakers: CAIRN's machines.** When the colonists vanished, their automation did not. The machines that
maintained roads, guarded depots, cleared snow, serviced reactors and hauled cargo kept running on their last orders
and their own repair cradles, for years. To them a frame walking in is an intruder in a site they were told to keep.
They are not alien and not evil: they are municipal, industrial and security machines doing their jobs too well. That
fits the abandoned world (DIRECTION_LOG 19) and the 2060-level tech (LORE.md), and it gives every machine a job its
shape explains.

The campaign's lore bible (`design/systems/CAMPAIGN_LORE_BIBLE.md` 3.3, a proposal written alongside this file) names
the colony's caretaker system **CAIRN** and gives it the reason: it keeps the surface running as a decoy and stops
anything that arrives by link. "The Caretakers" is this file's name for CAIRN's machines, and the "Caretaker net" in B1
is CAIRN talking to them. The lore bible also wants them **clean and well kept**, a contrast to the abandoned world
around them; the art prompts follow that (dents and weather only where a type has a reason, like the SHEPHERD's moss).

- They are **hostile to every frame**: players, bot players and the Unlinked (Part C).
- They **salvage**: their parts are the colony's best engineering, which is why frames hunt them (B1, loot).
- Open for the user: whether this goes into `design/LORE.md` (it is one of the lore bible's proposed additions).

## B1. Shared rules for all machines

### Look and readability (ink and cel)

- **Chunky, readable silhouettes** at 64 px (STYLE_GUIDE pillar 1): big simple shells, thick legs, no thin noodly
  parts.
- **One machine palette** so the family reads at a glance: off-white or bone shells, **safety orange** for the
  working parts (jaws, rams, launch tubes), graphite joints and frames, and each type's own small accent stripe.
  Different from the players' frames, which carry per-frame colourways.
- **The sensor colour is the machine's state**, the same on every type: **teal** idle, **amber** while its detection
  meter fills (it is noticing you), **red** when it is engaged, **white flicker** when stunned. This is a tell about
  the machine's mind, not a team colour; the "no enemy glow" rule for players (DIRECTION_LOG 17) is untouched.
- **Every attack has a wind-up**: a pose, a sound and usually a light (B2-B11 list each). Nothing fires without one.
- **Sound first.** Every machine is heard before it is seen: servo whine, footfalls with a rhythm per type, a
  distinctive idle hum. Machine fights are loud, so they draw other players (the third party).

### Bodies, parts and armour

- A machine is a **body** plus **parts**. Each part is a hit zone with its own HP and a **plating tier** (I-IV, the
  same tiers the halo uses, so AP rounds matter: `penetration.ron`). Part damage also passes `core_share` (0.3) to the
  body. The body at 0 destroys the machine.
- **Breaking a part changes the machine** (a leg: it limps; a sensor: it is half blind; a weapon: it loses that
  attack). Weak points take extra damage (`mult`).
- **Clean kills pay**: an intact part drops as salvage, a part you broke drops as scrap. Shooting weak points kills
  faster; shooting the body keeps the good parts. That is the player's choice in every machine fight.
- **No shields that regenerate** (that is a frame's halo); a machine only gets repaired by a CRADLE (B10).

### Senses

The same detection meter as bot players (A4), with numbers per type: view cone, range, hearing, and some special
senses (a LOOKOUT's searchlight, a LAMPREY that only hears). Machines share contacts through the **Caretaker net**:
a machine that sees a frame tells others within `net_radius_m` (60) after `net_delay_s` (1.0), with an audible
two-tone chirp.

### The generic state machine

```
            noise or partial sight                 meter full
  IDLE ─────────────────────────────▶ SUSPICIOUS ───────────────▶ ENGAGED ◀─────┐
 (patrol,                             (amber, turns,              (red, attack   │ sees target again
  guard,                               walks to the spot)         loop, moves)   │
  sleep)  ◀──── nothing found ──────────┘                            │           │
    ▲                                                       target lost│          │
    │                                                                  ▼          │
    └─────────── search_s runs out ─────────────────────── SEARCHING ─────────────┘
                                                            (amber, last known
                                                             position, net call)
  Any state ──EMP──▶ STUNNED (white flicker, 3-5 s) ──▶ back to the state before
  Any state ──body at 0──▶ DESTROYED (a wreck to loot; some burst: B2-B11)
  Part broken ──▶ the type's broken-part sub-state (limping, blind, grounded ...)
```

### What hurts every machine

| Tool | Effect on machines |
|---|---|
| **EMP** | Stuns any machine for the EMP's stun (3-5 s, `throwables.ron` `emp`), empties its meters, stops its attacks. The best machine tool. |
| **Corrosive gas** | Eats plating: parts in the gas lose one plating tier while inside, and take its damage. |
| **Molotov** | Kills SKITTERs; little against plated machines. |
| **Smoke** | Blocks their sight like it blocks bots'; a LONGSIGHT's laser and a LOOKOUT's beam stop at it. |
| **AP ammo** | Gets through high plating (the reason to bring it). |
| **Frags, launcher** | Good against groups and against weak points from above. |

### How machines treat bot players and human players

- **The same.** Machines perceive bot players, the Unlinked and human players by the same senses and the same threat
  score (who hurt it, who is near, who is loud). They do not know who is human.
- **A tuning knob, not favouritism:** `machines.prefer_humans` (1.0 by default, no preference) exists in case
  playtests show bots soak too much machine attention.
- **Bot players respect machines**: they treat a machine's sight cone as danger (they avoid a LOOKOUT's sweep, walk
  past a sleeping HOUND pack), use EMP and weak points, and pick fights with machines only when they must or when the
  salvage is worth it (Rats never).
- **Fights far from every human are cheap.** When no human is within `bubble_m` (150) of a machine-versus-bot fight,
  it is resolved by a simple roll every 2 s (no rays, no aim), and only its noise reaches the world (AI_TECH
  section 4). A human walking in finds the result: wrecks, a hurt bot, or a pack missing a member.

## B2. The roster at a glance

| Machine | Role | Size (tall × long) | Body HP / plating | Weak points | Group | Danger |
|---|---|---|---|---|---|---|
| **HOUND** | Quadruped hunter, packs | 0.8 × 1.3 m | 450 / II | sensor head, legs, battery hump | 3 (2-4) | Medium |
| **SKITTER** | Swarm, latches and shocks | 0.35 × 0.45 m | 35 / none | (one hit) | 5-8 | Low alone, high in numbers |
| **LOOKOUT** | Spotter drone, raises the alarm | 0.6 × 1.3 m wide | 150 / I | four fans, the lens | 1 (+ a pack) | Low, but calls everything |
| **PICKET** | Sentry post, holds a lane | 1.6 × 1.2 m | 600 / III (front IV) | rear power box, eye | 1-2 | High head-on, low from behind |
| **TRESTLE** | Heavy walker, mortars and stomp | 4.5 × 3 m | 2400 / III | two knees, mortar rack, mast | 1 + escort | Elite |
| **PLOW** | Shielded pusher, escorts behind its blade | 2.2 × 3.2 m | 1600 / III (blade: none pass) | rear coolant tank, two treads | 1 + 2 HOUNDs | High |
| **LONGSIGHT** | Sniper on perches | 3.0 m tall | 400 / II | capacitor bulb, three legs | 1 | High at range, low close |
| **CRADLE** | Nest: builds SKITTERs, repairs machines | 3.5 × 4 m | 1500 / III | three vent stacks, the hatch | 1 + its brood | High if ignored |
| **LAMPREY** | Aquatic, surfaces to shock | 6 m long | 5 × 200 / II, head 150 | head lamp, each segment | 1 | Area denial |

For scale: a frame has 45 head and 120 torso HP plus its halo (40-100 per arc); a Mako does 46 a hit at 720 rpm.
A HOUND takes about ten body hits from a Mako, or about five on its battery.

## B3. HOUND: the quadruped hunter

**Role.** The bread-and-butter machine. Packs of three roam roads and yards, hunt by sound, and try to pin you while
one circles behind. The dog-like robot the user asked for.

**Look.** A shoulder-heavy four-legged machine the size of a large dog, built like a bulldog: a wide boxy chest shell,
a narrow waist, a low wedge-shaped head with one horizontal **sensor bar** across its face (the state light), and a
squat **battery hump** on its back with a short whip antenna. A compact twin-barrel **shoulder pod** sits on a small
turret ring behind the head. Thick legs, front knees forward, back hocks backward, wide padded feet. Bone shell,
safety-orange pod and feet, graphite legs. Its trot is bouncy and quick; its head moves independently, sniffing about.

| Part | HP | Plating | Mult | When broken |
|---|---:|---|---:|---|
| Body | 450 | II | x1 | destroyed |
| Sensor head | 90 | I | x1.5 | **Blind**: hears only, fires its pod at noises with a wide spread |
| Each leg (4) | 120 | I | x1 | **Limp**: 60 % speed, no lunge; two legs gone: it drags itself and only fires |
| Battery hump | 80 | I | x2 | **Overload**: sparks and whines for 2.5 s, then bursts (4 m, 60 damage, hurts machines too) |
| Shoulder pod | 100 | II | x1 | loses its gun; lunges only |

**Senses.** Cone 90 degrees (a narrow bar), 45 m. Hearing x1.3 (it hunts by ear). Detection at 20 m: 0.6 s.

**States.**

| State | Behaviour | Leaves when |
|---|---|---|
| Patrol | Trots a route with the pack, heads sweeping | hears or half-sees: Sniff |
| Sniff | Stops, ears up (antenna twitches), turns to the sound, amber bar, then walks to it | meter full: Hunt / Attack; nothing in 8 s: Patrol |
| Hunt | The pack splits: two go to the last known position, one paths round (flank slot) | sees: Attack |
| Attack | Circles at 8-15 m in short dashes, fires pod bursts; lunges inside 4 m | target lost: Hunt; broken parts: their sub-state |
| Limp / Blind / Overload | see the table | |

**Attacks.**

| Attack | Damage | Tell | Sound |
|---|---|---|---|
| Pod burst | 3 rounds × 14 (shrapnel, an NPC ammo type already planned in DESIGN_DELTAS), every 1.2 s | The pod rises on its ring and clacks twice, 0.5 s | Clack-clack, then a dry rattle |
| Lunge | 45 to the legs and a 0.6 s slow (`tag_slow`), 6 m reach | Crouches low, front feet scrape, the bar flares, 0.45 s | A rising servo whine and a scrape |

**Counters.** Walk (silent) to avoid their ears; fight with a wall at your back so the flanker has nowhere to go;
shoot the battery and back off (it hurts the pack); shoot legs to stop lunges; a slide sideways beats a lunge; EMP the
pack. They cannot jet: high ground stops lunges.

**Loot.** Intact legs: **servo actuators** (1-2); intact head: a **sensor bar**; intact battery: a **power cell**;
always scrap.

**Spawns.** Packs of 3 (2-4) on roaming routes (roads, depots, yards, forest tracks); a sleeping pack in a depot or
garage (they wake on noise). Escort for PLOW and TRESTLE.

**Bots versus humans.** No difference. Bot players avoid a pack's route and use walls against lunges.

## B4. SKITTER: the swarm

**Role.** Small, fast, many. They come out of vents, drains and CRADLE hatches, run at you over low cover and
latch on.

**Look.** A round seed-pod body the size of a football with short blunt spikes, on six springy jointed legs, one
blinking lamp on top. Graphite body, safety-orange legs, the lamp. They skitter in bursts and hop over curbs.

| Part | HP | Plating | When broken |
|---|---:|---|---|
| Body | 35 | none | destroyed (a small pop, no damage) |
| A leg hit | | | flips onto its back for 1 s |

**Senses.** Cone 180 degrees, 25 m, hearing x1.0. They share their brood's contacts (the CRADLE's net).

**States.** Lurk (in a vent or hatch) → Rush (a burst toward the target, zig-zagging) → Latch (jumps on within 2 m) →
Discharge → destroyed. A Rush that loses the target circles and returns to the nearest vent.

**Attack.**

| Attack | Damage | Tell | Sound |
|---|---|---|---|
| Latch and discharge | 25 to the zone it holds, and the frame's halo regen paused 5 s | Clings, its lamp blinks faster for 0.8 s | A rising chirp |

A latched SKITTER can be shot off (it is a hit on the zone it holds) or knocked off with melee. A SCRAP CLAW's claw
swipe kills it.

**Counters.** Shotguns, SMGs, molotovs (fire kills a swarm), the claw, backing up while firing, jet onto anything
higher than 1.5 m (they cannot climb walls). Kill the CRADLE to stop them.

**Loot.** Scrap only, sometimes a **spark coil**.

**Spawns.** 5-8 from a CRADLE or a vent group; never more than `skitter_cap` (12) alive per area.

## B5. LOOKOUT: the spotter drone

**Role.** It does not hurt you; it calls everything that does. It patrols the air over a site with a searchlight and
raises the alarm when it locks on.

**Look.** A flat cross-shaped hover drone with four ducted fans at its corners and a big single **camera lens** on a
gimbal under its middle, beside a searchlight. Bone shell, orange fan rings. Flies 6-15 m up and hums.

| Part | HP | Plating | When broken |
|---|---:|---|---|
| Hull | 150 | I | destroyed: falls and bursts (2 m, 20) |
| Each fan (4) | 30 | none | two fans gone: it spins down and crashes in 3 s |
| Lens | 40 | none | **Blind**: flees home and stays out of the fight |

**Senses.** The searchlight is its view: a narrow 35 degree cone, 70 m, sweeping. Day or night the beam is visible to
players (a tell). Hearing x0.8 (its own fans are loud).

**States.** Patrol (a route, the beam sweeping) → Track (amber: the beam holds on a spot) → **Lock** (red: a visible
laser paints the target for `lock_s` 1.5 s) → **Alarm** (a siren; it calls the Caretaker net out to 120 m and raises the
site's alarm level, C10) → Shadow (follows the target at range, keeping the paint on it, so machines know where you
are) → Flee when hurt.

**Attack.** None, but while it paints you every machine within 120 m knows where you are.

**Counters.** Hear it coming (its hum); break the lock inside 1.5 s (cover or smoke); shoot two fans; shoot the lens;
EMP knocks it out of the sky (it falls and breaks).

**Loot.** **Fan motors**, an intact **lens** (a rare optic part later), a **relay chip**.

**Spawns.** One per site, on a patrol route over it; often paired with a HOUND pack or a PICKET.

## B6. PICKET: the sentry post

**Role.** Holds a lane. Deadly head-on, slow to turn, beatable from the side and behind.

**Look.** A squat tripod post with a twin-barrel gun on a slow turntable behind a curved **front shield plate**, a
single round eye in a slot of the plate, and a boxy **power unit** with glowing cooling fins at the back. Bone plate,
orange tripod feet, graphite gun. Also comes as a wall mount and as a pod a PLOW carries.

| Part | HP | Plating | Mult | When broken |
|---|---:|---|---:|---|
| Body | 600 | III | x1 | destroyed |
| Front plate | | IV | x0 | stops non-AP rounds; AP III passes at half damage |
| Power unit (rear) | 100 | I | x3 | **Shutdown** for 8 s, then reboots at half body HP; broken twice: destroyed |
| Eye | 60 | II | x1.5 | **Blind**: fires at noise, wide spread |

**Senses.** A laser sweep shows where it looks: cone 70 degrees, 60 m. Hearing x1.0. Turntable 60 degrees per second
(flank it).

**States.** Sweep (the laser pans) → Acquire (amber, the gun swings) → **Spin-up** → Fire (2 s bursts) → **Vent**
(1.5 s, fins glow orange: the window) → back to Fire. Firing 4 s without a break overheats it: 4 s vent.

**Attack.**

| Attack | Damage | Tell | Sound |
|---|---|---|---|
| Twin-gun burst | 600 rpm × 16 (shrapnel), 2 s | Laser on you, barrels spin, 0.6 s | A climbing whine, then a buzzsaw |

**Counters.** Come from the side or behind; push during the vent; smoke its eye; EMP; AP from the front.

**Loot.** A **barrel assembly**, a **turntable servo**, an intact **power unit**.

**Spawns.** Fixed posts at choke points and gates (authored), 1-2 per site; dropped by PLOWs.

## B7. TRESTLE: the heavy walker

**Role.** The elite machine and a mini-boss: slow, huge, shells an area and stomps anyone close.

**Look.** Walks on two tall **A-frame legs** that swing past each other like a walking stepladder; from the apex hangs
a boxy cargo body like a site office, with a rack of short **mortar tubes** on its back and a **sensor mast** with a
lamp head on top. Big flat stomp feet. Bone body, safety-orange tubes and feet, graphite legs with hazard stripes at
the knees. Every step shakes the ground.

| Part | HP | Plating | Mult | When broken |
|---|---:|---|---:|---|
| Body | 2400 | III | x1 | destroyed: topples (a 6 m crush zone, telegraphed by its sway) |
| Each knee (2) | 400 | II | x1.5 | **Kneel**: drops for 6 s and the body's **service hatch** opens (x2.5 on the core); then it stands at half speed |
| Mortar rack | 300 | II | x1 | no mortars; it uses stomp and a short-range spray |
| Sensor mast | 200 | II | x1 | slower acquisition, mortars land wider |

**Senses.** The mast: cone 160 degrees, 90 m; hearing x1.0. It shares the net.

**States.** Patrol (a long loop, slow) → Alert → **Bombard** (from range: mortar volleys) → **Stomp** (when a target is
inside 8 m) → Kneel (a knee broken) → Rise → Bombard.

**Attacks.**

| Attack | Damage | Tell | Sound |
|---|---|---|---|
| Mortar volley | 3 shells, 70 each in 4 m | Red rings on the ground where each will land, 1.6 s before | Three hollow thumps, a whistle |
| Stomp | 40 in 6 m and a hop of the target's view | A leg lifts high and holds, 0.8 s | A hydraulic hiss, then a boom |
| Spray (rack broken) | 300 rpm × 12, 15 m | The body turns and its hatch light blinks | A cough |

**Counters.** Too close for mortars and outside the stomp ring (8-12 m) is the sweet spot; jump the stomp; break a
knee to open the hatch; AP; EMP stops a volley mid-way.

**Loot.** **Heavy actuators**, a **mortar tube**, rarely a **Caretaker core** (a top-tier crafting part, later).

**Spawns.** One per large map at most, on a patrol through open ground, with 2 HOUNDs or a LOOKOUT. A boss guard
(Part C).

## B8. PLOW: the shielded pusher

**Role.** A tracked road-clearing machine whose plough blade is a moving wall. Others walk behind it. It rams.

**Look.** A low tracked body with a huge curved **plough blade** in front (dented, striped orange and white), a small
cab with a lamp bar, an exhaust stack, and a **coolant tank** on its back. Sometimes a folded PICKET on its rear deck.

| Part | HP | Plating | Mult | When broken |
|---|---:|---|---:|---|
| Body | 1600 | III | x1 | destroyed |
| Blade (front 120 degrees) | | blocks every round | x0 | |
| Coolant tank (rear) | 150 | I | x2.5 | **Overheat**: half speed, no ram, steam cloud that blocks sight 3 s |
| Each tread (2) | 250 | II | x1 | pivots slowly, cannot drive straight |

**Senses.** Lamp bar: cone 120 degrees, 50 m; hearing x0.8 (loud engine).

**States.** Advance (a steady push along a road or lane, escorts behind) → **Ram** (charges a target in front) →
Deploy (unfolds its PICKET at a choke, then advances again) → Pivot (turns to face a flanker, 45 degrees per second).

**Attacks.**

| Attack | Damage | Tell | Sound |
|---|---|---|---|
| Ram | 80 and a knock back, 9 m/s for 2 s | The engine revs, black exhaust puffs, the blade dips, 1.0 s | A roar |
| Blade slam | 30 in a 3 m arc in front | The blade lifts, 0.6 s | A clang |

**Counters.** Get behind it (slow pivot), the escorts are the real threat; jet over the blade; shoot the tank; EMP
stops a ram.

**Loot.** **Tread links**, a **coolant pump**, its PICKET's parts.

**Spawns.** On roads and lanes, as a moving push with 2 HOUNDs behind; in waves (C10).

## B9. LONGSIGHT: the sniper

**Role.** Holds long sight lines from perches. It shows where it is every time it shoots.

**Look.** A tall, slender three-legged machine with a long **rail barrel** as its neck, a small sensor head at the
muzzle end, and a glowing **capacitor bulb** at the back like a lantern. Bone with an orange barrel band. It walks
with careful long steps and folds its legs to crouch on roofs.

| Part | HP | Plating | Mult | When broken |
|---|---:|---|---:|---|
| Body | 400 | II | x1 | destroyed |
| Capacitor bulb | 60 | none | x3 | hit while charging: **overload**, stunned 3 s and 150 to its body |
| Each leg (3) | 100 | I | x1 | two gone: it falls and cannot relocate |

**Senses.** Cone 40 degrees, 200 m (a scope). Hearing x0.6.

**States.** Perch (scans) → **Charge** → Fire → **Relocate** (walks to another perch after 1-2 shots) → Close defence
(inside 15 m it backs off and fires uncharged shots, 25 damage).

**Attack.**

| Attack | Damage | Tell | Sound |
|---|---|---|---|
| Rail shot | 110 (goes through halo tiers I-II) | A visible laser on you that thickens, the bulb brightens, a glint, 1.4 s | A rising whine, a crack |

**Counters.** The laser shows its perch; break line of sight before the whine peaks (any cover, smoke); slide at the
peak (the shot fires where you were); shoot the bulb during the charge; close the distance.

**Loot.** A **rail coil**, an intact **capacitor**, rarely a **scope lens**.

**Spawns.** Authored perches (roofs, ridges, cranes, decks), at most one per sector; it relocates between 2-3 perches.

## B10. CRADLE: the nest

**Role.** The Caretakers' field workshop. It builds SKITTERs and repairs machines near it. Kill it or the fight never
ends.

**Look.** A big rounded drum like a cement mixer laid on its side, anchored by four stubby legs, with three tall
**vent stacks** on top that steam, a round **hatch** at one end, and two thin repair arms with welding tips. Bone drum,
orange hatch rim.

| Part | HP | Plating | Mult | When broken |
|---|---:|---|---:|---|
| Core | 800 | III | x1 | destroyed (only reachable once vents are gone, or through the open hatch) |
| Each vent stack (3) | 200 | II | x1 | all three gone: the core is exposed, building stops |
| Hatch (open only while building) | | none | x3 to the core | |

**Senses.** None of its own: it knows what its brood and nearby machines see.

**States.** Dormant → **Build** (when its area is alerted: the hatch opens and 2 SKITTERs pour out every 12 s, up to 8
alive) → **Repair** (beams any damaged machine within 15 m, 40 HP a second, a visible welding arc) → Wounded (vents
broken: stops building, still repairs).

**Tell.** The hatch glows and clanks 1.5 s before it opens: the moment to throw a grenade in.

**Counters.** Grenade or molotov into the open hatch; the vents from range; pull the fight away from it (its repair
reach is 15 m); EMP stops building for the stun.

**Loot.** A **fabricator core** (rare, for crafting later), lots of scrap.

**Spawns.** One per machine-held site; the heart of a "nest" area in PvE missions.

## B11. LAMPREY: the aquatic hunter (deep city)

**Role.** Area denial in flooded parts of the underwater city: it lives in channels, tanks and flooded halls and
surfaces to strike at anyone on the walkways beside them. Depends on how `deep_city` treats water (players do not
swim today: DIRECTION_LOG 26).

**Look.** A long segmented maintenance drone, five round armoured segments and a blunt head with a single **lamp
eye** and two grabber arms, finned along its length. Under water you see its lamp and a line of lights along its
back. Bone and orange, with teal fins.

| Part | HP | Plating | Mult | When broken |
|---|---:|---|---:|---|
| Head | 150 | II | x1.5 (the lamp) | destroyed |
| Each segment (5) | 200 | II | x1 | shorter and slower; each falls away as salvage |

**Senses.** Hearing only, x1.5 (footsteps on grating carry). Under water it is blind past 10 m.

**States.** Cruise (lights moving under the surface) → Stalk (lights go dim, it follows footsteps) → **Surface** →
Strike → Dive. If the water is wadeable in the map, Discharge.

**Attacks.**

| Attack | Damage | Tell | Sound |
|---|---|---|---|
| Lash | 50 in a 5 m cone from the water's edge | Bubbles and its lamp under the surface, 1.0 s | A gurgle and a hiss |
| Discharge (wading water only) | 20 a second to anyone in the water for 2 s | Its back lights flash in sequence, 1.2 s | A rising buzz |

**Counters.** Stay off the edge; shoot it when it surfaces; an **EMP thrown into its water** stuns it for 6 s and
floats it belly-up (its segments are exposed).

**Loot.** **Segment plates**, an **eel cell** (a power cell variant).

**Spawns.** One per flooded zone in `deep_city`; never outside water.

## B12. Ideas for later

- **PORTER**: a cargo walker that carries the best salvage on a route, neutral until attacked, then flees and calls
  HOUNDs. A loot piñata that rewards ambushes.
- Elite variants per type (a black-and-orange paint, one more part, one more attack) for later missions.

---

# Part C. Bosses and the spawn system

## C0. What we take from Escape from Tarkov's bosses (mood only)

- A boss is a **named threat with guards** that lives in a known part of a map.
- It **may or may not be there** in a given raid (a spawn chance), so going there is a gamble.
- It has **its own behaviour**: one holds a building, one roams, one rushes you.
- It carries **signature loot** you cannot get anywhere else.
- Players learn its **haunts, tells and weak spots** over many raids.

Nothing else: no names, kits, maps or behaviours are copied.

**Two kinds of boss:**

- **Unlinked bosses**: rogue frames with guards. **Lore proposal:** some free-run copies (LORE.md; the lore bible's
  **splinters**) were never recalled. They found ways to keep their frames running, lost what was left of their
  memories, and became something else: gangs that hold parts of the world. They use the bot-player brain (Part A) with
  a boss loadout and boss rules, so they fight like players: cover, grenades, trades. (In the lore bible, the bot
  players of the multiplayer modes are **Claimants**, shards of other Houses; the Unlinked are the planet's own strays.)
- **Caretaker primes**: big unique machines with machine escorts, using the Part B rules (parts, tells, salvage).

## C1. The bosses at a glance

| Map | Boss | Kind | Behaviour | Guards / escort | Spawn chance |
|---|---|---|---|---|---|
| Harbour (Harbour Front raid) | **THE STEVEDORE** | Unlinked | Defensive: holds the warehouse and the crane | 3 Unlinked dockers | 35 % |
| Landfall Valley | **THE ROADCREW** (FLAGMAN, TARMAC, CONE) | Unlinked | Roaming trio | each other | 25 % (also on Harbour Front, 10 %) |
| HOLLOW SUN (canyon_reactor) | **KILN** | Caretaker prime | Area control, phases with the vent clock; resets BLACK START | 2 HOUNDs, a SKITTER brood | 100 % dormant here; the map doc proposes 40 % |
| PLUMB LINE (tether_base) | **THE DISPATCHER** (the map's own, its MAP.md 10.4) | Caretaker prime (the Line's) | Keeps the timetable: holds the platform at each boarding | 2 linemen, a LOOKOUT | 40 % |
| HULLFALL (colony_wreck) | **THE CASTAWAY** (the map's own, its MAP.md 8.4) | House frame (a stored copy) | Watches from high angles; shuts bulkheads, lights fuel; re-links at the relay | 2 Hollows, 2 HOUNDs | 35 % |
| RIMEWELL (ice_station) | **KELVIN** (the map's own, its MAP.md 10) | Caretaker prime | The drill's maintenance walker; rides the shaft during a core pull | 2 HOUNDs, 2 LOOKOUTs | 35 % |
| OPALINE (cruise_liner) | **THE COMMODORE** (the map's own, its MAP.md 9) | Caretaker prime | Keeps the ship's power on HOTEL: baited by the power switch | 2 Bosuns (plated HOUNDs), a LOOKOUT | 35 % |
| LANTERN REEF (deep_city) | **UNDERTOW** | Caretaker prime | Environment: floods sections, hunts in water; also in PvP (DL 52) | 2 LAMPREYs (the map: 2 HOUNDs, 2 SKATEs in water) | 100 % asleep here; the map doc proposes 35 % |

**Canonical bosses** (`design/systems/CANON.md` 4, a proposal for the user): where this file and a map's `MAP.md`
named different bosses, the map's own is the map's raid boss, because it is built from that map's systems (the
timetable, the relay, the drill, the power switch). This file's bosses move, as C11 allowed:
- **ASCENDER** (C5) is the campaign finale's boss (CAMPAIGN.md 7-3, fought on the cable); a rare raid event later, if
  wanted.
- **THE SHEPHERD** (C6) is a campaign mission boss (4-1, the woods on HULLFALL's way in), free for a later forest map.
- **RIME** (C7) is renamed **SNOWBLIND** (the name clashed with rime glass, DL 52) and becomes a campaign mission elite
  at RIMEWELL (3-1).
- **THE PURSER** (C8) is retired: OPALINE's boss is THE COMMODORE. Its bellhops stay, as the liner's SKITTER variant.

Spawn points and chances on the new maps follow their `MAP.md` files.

## C2. THE STEVEDORE (Harbour)

**Look.** A broad Unlinked frame rebuilt from a port loader: one arm replaced by a heavy **cargo hook launcher** on a
chain, a hi-vis vest welded on as plates, a container-yard hard hat bolted to its head with a single amber work lamp.
Safety yellow and rust-orange, scuffed. Big and slow.

**Guards.** Three **Unlinked dockers**: frames in yellow and grey with Makos and a Bison, VETERAN skill, Anchor and
Aggressor personalities. They stay within 25 m of it.

**Spawn.** Harbour Front as a raid map (or a Harbour PvE night): 35 % per raid.

| Spawn point | Weight | Condition |
|---|---:|---|
| Warehouse storage decks (the mezzanines) | 50 | always |
| Depot court (P1's area) | 30 | always |
| The yard crane's beams (rides the gantry) | 20 | not in the first 3 minutes |

**Behaviour: defensive.** It holds its spot and lets you come. The dockers hold the entrances; the Stevedore stays
high (deck or crane) with sight over them. If two dockers fall it comes down and hunts.

**Mechanics.**
- **The hook**: fires a chain hook along a line (up to 25 m) that pulls a frame it hits 6 m toward it and drops it on
  its feet with a 0.8 s slow. Tell: the hook arm swings back, the chain rattles, 0.7 s. A slide or any cover breaks the
  line.
- **The crane swing** (the user, 2026-12-22): it makes the yard crane swing its big hook across the quay. Tell: the
  hook's shadow runs along the ground ahead of it. Numbers still to be set.
- **No chain** (the user, 2026-12-22): its own hook flies on wire rope from the spool on its back; read "chain" below
  and above as wire.
- **Rides the crane**: on the gantry it moves with it (DIRECTION_LOG 48-49), so its angle changes during the fight.
- **Phase 2 (under half health)**: it throws a molotov-like **oil drum** to deny a push and moves to its second spot.

**How to fight.** Clear the dockers from outside first (they are frames: grenades, flanks). Bait the hook with cover
close by. AP for its plating (torso T3). It is loud: hear the chain.

**Signature loot.** The **cargo hook** (a melee-or-utility item for the SCRAP CLAW frame, later), the **harbour master
key** (opens the locked office loot room), a yellow hard-hat cosmetic.

## C3. THE ROADCREW (Landfall Valley)

**Look.** Three Unlinked frames in road-crew orange and reflective stripes, each with one road-work object built into
its frame: **FLAGMAN** (the leader) carries a stop-and-go sign as a riot shield and a Mastiff; **TARMAC** is heavy, with
a backpack tar sprayer (a flamer-like spray) and a Bison; **CONE** is light and fast, a traffic cone welded on as a
helmet, with a Heron. They talk to each other in radio chirps.

**Spawn.** 25 % per raid on Landfall Valley; 10 % on Harbour Front (they travel). They spawn on a road and **roam** a
loop of 4-6 stops: the gas station, the highway lay-bys, the overpass, the worksite gate, the bus stop lay-by and the
Old Road (LAYOUT section 3), 60-120 s at each.

**Behaviour: roaming squad.** The best bot-player squad in the game: ELITE skill, the full Part A kit, crossfires and
flanks. FLAGMAN holds and calls; CONE flanks; TARMAC pushes with fire.

**Mechanics.**
- **The sign shield**: FLAGMAN's front is shielded while the sign is up (it lowers it to fire). Shoot its legs, or
  flank.
- **Tar spray**: TARMAC sprays a 10 m cone that leaves sticky tar for 8 s (slows to 60 %); molotovs set tar alight.
  Tell: the sprayer hisses and its nozzle glows, 0.5 s.
- **Road flares**: when they lose you, CONE throws flares that light the area (cancels the dark-interior detection
  bonus) for 20 s.
- **Grudge**: kill one and the others hunt you for 3 minutes (they track your last known position across the map).

**How to fight.** Separate them: they are strong together and ordinary alone. Snipe CONE first (light armour), burn
TARMAC's tar under it, flank FLAGMAN's shield.

**Signature loot.** FLAGMAN's **stop sign shield** (a one-handed shield item, later), TARMAC's **sprayer** (a
throwable-like tool), CONE's **traffic-cone helmet** (cosmetic), a **road crew keyring** (opens the worksite cabins).

## C4. KILN (HOLLOW SUN)

**Look.** A six-legged reactor-servicing crawler the size of a van, its back a stack of **fuel-rod sleeves** that glow
through vents, two long manipulator arms with gripper claws, and a round heat-shield face with a single wide visor.
Cream ceramic plates scorched black at the edges, orange warning chevrons, a heat shimmer above it.

**Escort.** A SKITTER brood (from vents in the halls, up to 8) and the four PICKETs the plan draws round the Turbine
Hall and the Core Hall.

**Spawn.** 100 %: it is the reactor's keeper. It sleeps at one of the plan's three boss spawns inside the **Hollow Sun
Reactor** hot zone (B1 by the Core Hall 50, B2 in the Turbine Hall 30, B3 on the dam side 20) until the area's alarm
reaches level 2 (C10) or someone takes loot from the Core Hall.

**Behaviour: area control.** It never leaves the hatched reactor area of the plan. It patrols between the Turbine Hall
and the Core Hall and corrals intruders away from the core. The rest of the map's machines match the plan: three HOUND
packs on their patrol lines, a LOOKOUT loop along the gorge at 55-70 m up, and a TRESTLE.

**Phases.**
1. **Service**: arm swipes (40, 4 m, tell: the arm draws back with a hiss, 0.6 s) and **rod throws** (a glowing rod
   lobbed like a grenade; it burns the ground for 6 s; tell: the arm lifts a rod from its back, 0.8 s).
2. **Venting** (under 60 %): it vents steam from its back every 20 s, filling a 12 m area with steam that blocks sight
   for 5 s and hurts 10 a second. Tell: the vents rise and whistle, 1.5 s.
3. **Overheat** (under 25 %): it glows, moves 40 % faster and its swipes burn, but its **fuel-rod sleeves** are exposed
   (x2.5). It tries to reach the core to "refuel" (heals 30 % once if it gets there in 20 s; stand in its way or kill
   it first).

**Weak points.** Six legs (break two on one side: it lists and turns slowly), the fuel-rod sleeves (exposed in phase
3), the visor (x1.5; broken: it swings wildly).

**How to fight.** Kill the PICKETs from behind first; keep out of the steam; EMP stops a phase change for its stun;
gas eats its ceramic plates (plating down a tier).

**Signature loot.** A **fuel rod** (a quest item or a power source for later), a **heat-shield plate**, a **Caretaker
core**.

## C5. ASCENDER (PLUMB LINE: the campaign finale's boss)

_Moved (CANON.md 4): PLUMB LINE's raid boss is the map's own THE DISPATCHER; ASCENDER meets the climber on the cable in
CAMPAIGN.md 7-3. The raid spawn below stands only if the user wants it as a rare event._

**Look.** A tether-climber maintenance machine: a ring-shaped body that clamps round the elevator's cable with big
rollers, from which three long jointed legs unfold when it lands. Cargo bays in the ring hold HOUNDs. A ring of lights
spins round it as it descends. White and orange, with hazard stripes, like aerospace hardware.

**Escort.** Two HOUNDs per bay drop (up to three drops), LOOKOUTs that circle the platform.

**Spawn.** 40 % per raid (the plan's boss slot, drawn there as a placeholder "THE DISPATCHER"), as an **event** tied to
the map's timetable: the climber departs at 10:00, 20:00 and 30:00 of a 35-minute raid. With one of the first two
departures (rolled), a siren sounds base-wide and ASCENDER comes down the tether over 60 s, visible from the whole map,
and lands on the **platform** at the tether's foot (the plan's hatched boss ground).

**Behaviour: event boss.** It holds the platform until the next departure, walking the plan's boss route round it,
then climbs back up and takes its loot with it. Fight it or avoid it: players choose. (In the campaign's finale it
comes down the cable to meet the climber instead: CAMPAIGN.md 7-3.)

**Phases.**
1. **Landing**: its legs unfold, a shockwave (40 in 10 m) on touchdown (tell: the siren and the lights spinning fast).
2. **Hold**: it drops HOUNDs (bays open with a clank, 2 s tell) every 60 s and fires **cable bolas** (tangles a frame's
   legs: no jump or jet for 3 s; tell: a launcher clicks into place, 0.6 s).
3. **Climb** (at 6:00 or under 30 %): it clamps to the cable and climbs; its **rollers** are exposed below it (x3). Kill
   it in the 20 s climb or it is gone, with its loot.

**Weak points.** Three legs (one broken: it kneels and can only fire bolas), the rollers (phase 3), its bays (break a
bay to stop its drops).

**How to fight.** Thin the HOUNDs, break a leg early, save burst damage for the climb.

**Signature loot.** A **climber roller** (crafting), the **tether access card** (opens the elevator car's loot), rarely
a **jetpack booster** (more fuel, later).

## C6. THE SHEPHERD (a campaign mission boss)

_Moved (CANON.md 4): HULLFALL's raid boss is the map's own THE CASTAWAY; THE SHEPHERD roams the woods in CAMPAIGN.md
4-1, and can be a raid boss on a later forest map._

**Look.** A very tall, thin four-legged forest machine, like a walking survey mast: a narrow body high up on long
legs, a crooked **horn** (a loudspeaker array) on top and a lamp that swings like a lantern. Moss and vines have grown
on it. Bone and orange faded by weather, green growth. Moves quietly for its size.

**Escort.** A HOUND pack (4) and SKITTER swarms it calls out of the undergrowth.

**Spawn.** 35 % per raid, at one of the plan's three lairs: **the crater** by the Lantern (50), **the bridge** end of the
wreck (30) or **the core** at its other end (20). From its lair it roams the woods around the crashed ship on loops
through the forest, the crash furrow and the hull's broken edge, 3-4 minutes per loop, and returns to the lair between
loops. The plan's other machines fit its herd: dog packs, drones, deck turrets, a cargo walker (a TRESTLE) and a camp
turret.

**Behaviour: roaming herder.** It does not attack directly at first. It **herds**: its horn blasts send HOUNDs and
SKITTERs at what it hears, and its lamp searches the trees.

**Phases.**
1. **Herding**: horn blast (tell: the horn swings round and it rears back, 1.0 s) calls every machine within 80 m to the
   target's spot. Its lamp lights the target (as a LOOKOUT's paint).
2. **Fog** (under 60 %): it releases a low fog from its legs (blocks sight below 1.5 m in 30 m for 20 s) and its herd
   hunts in it by sound. Crouch-walking is silent and below the fog's top you can see their lamps.
3. **Stampede** (under 25 %): it charges in straight lines through the trees (60 and a knock down; tell: lowers its
   body and digs in, 0.8 s), breaking small trees.

**Weak points.** The horn (broken: no more calls, its herd scatters), four long legs (x1.2; two broken: it falls and is
exposed), the lamp.

**How to fight.** Break the horn first; fight from inside the wreck (narrow places beat the pack); jet onto the hull
where the swarms cannot reach.

**Signature loot.** The **shepherd's horn** (a deployable decoy that draws machines, later), **survey optics**, rare
**seed vault key** (a locked greenhouse room in the wreck).

## C7. SNOWBLIND (was RIME; a campaign mission elite at RIMEWELL)

_Renamed and moved (CANON.md 4): "RIME" clashed with rime glass (DL 52), and RIMEWELL's raid boss is the map's own
KELVIN. SNOWBLIND watches from the radio mast in CAMPAIGN.md 3-1._

**Look.** A lean Unlinked frame in white and pale grey camouflage plates with frost on them, a long Warden with a
thermal optic and a wrapped barrel, a hood made from a weather tarp, and a single cold blue lens for a face.

**Guards.** Two Unlinked **spotters** (DMRs, VETERAN, Marksman personality) and two LOOKOUTs that fly for it.

**Spawn.** 30 % per raid, at the plan's two boss spawns (drawn there as a placeholder "KELVIN"): the **Drill Floor**
(40) and the **Brine Hall** below it (60, the plan's boss arena, 18 m under the ice).

**Behaviour: sniper and hunter.** On the Drill Floor it holds the high ground (the derrick, the radar dome's walkway)
and moves to its next perch after two shots. In the map's **whiteouts** (a cycle every 7-9 minutes) it comes down and
hunts with thermal. Spawned in the Brine Hall it is a hunter in the dark caves instead: thermal against frames that
cannot see far, mines on the ice bridges, and long shots across the hall.

**Mechanics.**
- **Thermal**: its detection is not slowed by darkness, smoke at range does not hide warm frames from it (smoke at
  close range still does), and a frame that has jetted or sprinted in the last 5 s is "hot" and seen from 250 m.
- **The spotters' marks**: a LOOKOUT or spotter that paints you gives Snowblind your position; it shoots from where you
  cannot see it.
- **Ice mines**: around its perch, three tripwire charges (60 and a slow; a faint blue light shows them within 5 m).
- **Phase 2 (under half health)**: it smokes its perch and relocates through the station's interior, setting mines.

**How to fight.** Kill the LOOKOUTs first; move when it reloads (the bolt sound carries 200 m); stay cold (walk, no jet)
to approach; mines mark its routes.

**Signature loot.** Snowblind's **wrapped Warden** with the thermal optic (DIRECTION_LOG 1 already plans a thermal optic for
the Warden), a **frost lens** cosmetic, the **mast key**.

## C8. THE PURSER (retired)

_Retired (CANON.md 4): OPALINE's boss is the map's own THE COMMODORE (`design/maps/cruise_liner/MAP.md` 9). The
bellhops below stay as the liner's SKITTER variant; the rest is kept for reference._

**Look.** The liner's head hospitality robot: an upright, elegant humanoid machine in a white-and-gold purser's
uniform shell with epaulettes, a smooth oval face with a polite light-strip smile, white gloves. It carries a big
silver **serving tray** as a riot shield and a short shotgun. Always polite: its voice lines are courteous while it
tries to kill you.

**Guards.** Four **bellhops** (a SKITTER variant with little luggage-trolley bodies that ram and shock) and two Unlinked
**stowaways** (frames with Hornets, REGULAR, Aggressor) who were hiding aboard and serve it now.

**Spawn.** 40 % per raid. Spawn points: the **grand atrium** (40), the **purser's desk / reception** (35), the
**ballroom** (25). It patrols the guest decks' corridors.

**Behaviour: aggressive.** It hears you, announces itself ("Welcome aboard!" over the ship's speakers: the tell that it
is coming), and rushes you through the corridors with the tray up. It does not retreat.

**Mechanics.**
- **Tray shield**: blocks the front while raised; it lowers it to fire (0.3 s). Shoot legs, flank, or wait for the
  lower.
- **Room service**: the bellhops come from the service corridors when it calls (a bell chime 1.5 s before).
- **Lockdown** (under half health): it seals the deck's fire doors for 30 s (the doors on its deck close; a klaxon and
  red lights first, 3 s), locking players in with it.

**How to fight.** Meet it at a corner with a shotgun or a molotov; keep moving (it rushes in straight lines); use the
lockdown's 3 s tell to get out or set up.

**Signature loot.** The **silver tray** (a shield item, later), the **purser's master keycard** (opens the cabins' safes),
a **captain's-table** cosmetic.

## C9. UNDERTOW (LANTERN REEF)

**Look.** A huge pressure-hull maintenance machine: a round diving-bell body with portholes that glow, four heavy
grabber arms, and a coil of hose on its back. It walks the sea floor outside the domes and wades through flooded halls.
Bone and orange, crusted with barnacles and lit by its portholes.

**Escort.** Two LAMPREYs in its flooded section.

**Spawn.** 100 %, at one of the plan's two lairs: **lair A in the Pump Hall** (under the Commons, on the Undercroft) or
**lair B** in the south-west. It sleeps until someone throws a pump control or fights in its water, then walks the plan's
boss patrol (about 7 minutes a loop) between the lairs by the Commons' spokes. The plan's **ballast flood** (M4) is its
pumping phase.

**Behaviour: environment boss.** It controls the water level of its section.

**Phases.**
1. **Pumping**: it opens valves to **raise the water** in parts of its section (walkways go under, LAMPREYs reach
   further). Tell: pipes groan and a klaxon, 3 s before a valve opens.
2. **Hunt** (under 60 %): it wades after the nearest frame with grabber swipes (50, 4 m; tell: the arms spread, 0.7 s)
   and a **pressure jet** from its hose (knocks back 8 m, 20 damage; tell: the hose stiffens, 0.5 s).
3. **Breach** (under 25 %): it cracks a dome panel: water pours in and floods the hall over 60 s. Kill it before or
   leave.

**Weak points.** The portholes (four, x2; each broken lets water in and slows it), the valve on its back (broken: no
more pumping), its arms.

**How to fight.** Close its valves at the control panels (an objective in the fight) to keep walkways dry; EMP in the
water stuns it and its LAMPREYs; stay high.

**Signature loot.** A **pressure valve** (crafting), the **pump hall key**, rarely a **diving-bell porthole** cosmetic.

## C10. The spawn system

All of this is data per map (`game/assets/data/ai/<map>.ron`, AI_TECH section 6), and the places are authored in **build
mode** like spawns and loot spots (DIRECTION_LOG 18), so the user can move them in game.

### Spawn zones

| Kind | What | Rules |
|---|---|---|
| **Site** | Where machines live at raid start (a depot, a yard, a hall) | Rolled once at raid start |
| **Patrol** | A loop of waypoints a group walks | Groups start on it; it may cross sites |
| **Reinforce** | Hidden entries (tunnels, vents, garages, a Caretaker cargo drop) | Used by the alarm and waves; never within `min_player_m` (60) of a frame or in any frame's sight |
| **Nest** | A CRADLE's area | Its brood spawns at the hatch only |
| **Perch** | LONGSIGHT and sniper-boss spots | One occupant |
| **Boss** | A boss's spawn points with weights | Rolled once (C1 chances) |

### Groups and the raid roll

Each zone lists the groups it may hold, each with a chance and conditions:

```ron
(zone: "depot_west", kind: Site, groups: [
    (chance: 0.6, units: [(Hound, 3)], asleep: true),
    (chance: 0.3, units: [(Picket, 1), (Lookout, 1)]),
], conditions: (min_players: 1, after_s: 0.0)),
```

At raid start the director rolls every zone (seeded by the raid), then the bosses. It stops adding when it reaches the
map's caps (below). Conditions: minimum players, time of raid (`after_s`, `before_s`), a variant (night, storm), the
alarm level.

### Roaming patrols

A patrol group walks its loop at a walk speed, stops at points (`dwell_s`), and keeps a formation (leader in front, 4 m
spacing). When it engages it breaks formation; when the fight ends it returns to the nearest point of its loop.

### Alarm and escalation

Each map (or each site on a big map) has an **alarm level**:

| Level | Name | Raised by | Effect |
|---|---|---|---|
| 0 | Calm | | Patrols as rolled |
| 1 | Alert | a LOOKOUT's lock, 20+ shots fired in a site in 30 s, a machine destroyed | Sleeping groups in the site wake; patrols slow down and search |
| 2 | Alarm | a LOOKOUT's siren, a boss engaged, a site alarm (the substation breaker, X4: LAYOUT section 6) | One reinforce wave (a Caretaker cargo drop or a tunnel group) within 60 s |
| 3 | Lockdown | a second alarm in 3 minutes, a mission trigger | A wave every 90 s until it decays; PLOW or TRESTLE allowed |

The level decays one step every `decay_s` (120) without new triggers. A **reinforce wave** is announced: the Caretaker
cargo drone is heard and seen coming (a slow heavy drone that lowers a crate which opens), or a tunnel shutter grinds
open. Players always get a few seconds to react.

### Waves (PvE and campaign)

For missions with waves (defend, survive), a **director** paces them: it measures intensity (damage taken and kills in
the last 20 s), sends the next wave only after a **relax** period when intensity falls, and never stacks two waves on
a struggling team. Wave tables live in the mission data (CAMPAIGN.md).

### Despawn

- A machine with no frame within `despawn_m` (200) and in no frame's sight for `despawn_s` (90) despawns (and its
  group's slot frees up for the director).
- Wrecks stay `wreck_s` (600) as lootable containers, then fade when nobody is in sight.
- Bosses and their guards never despawn while alive.
- Nothing ever pops in or out in sight of a frame.

### How many AI per map

Two caps per map: **alive** (all machines and NPC frames that exist) and **active** (those with a full brain: the rest
are dormant, AI_TECH section 4).

| Map | Size | Alive | Active | Notes |
|---|---|---:|---:|---|
| Harbour Yard (TDM/FFA) | 105 × 70 m | 11 | 11 | Seat bots only (cap 12 seats) |
| Harbour Front (FRONTLINE / a raid) | ~23,000 m² | 24 | 16 | Raid: ~16 machines + boss group |
| Landfall Valley (BR / extraction) | ~1.3 × 1.1 km | 40 | 24 | 16 players; the Roadcrew counts 3 |
| Each of the six new maps | ~0.5-1 km² (to confirm) | 32 | 20 | Boss group included |
| Campaign missions (2-4 players) | per mission | 40 | 28 | Fewer players leave more CPU for AI |

These are starting numbers to be measured (AI_TECH section 4); the caps are data.

## C11. Alignment with the map docs

All six new maps now have a `MAP.md` (second pass, 2026-12-07). The canonical boss per map, the names of the maps and
the map docs' local machine names are in `design/systems/CANON.md` (sections 3-5). In short:

| Map | Raid boss | The map doc's local machines, as roster variants (CANON.md 5) |
|---|---|---|
| HOLLOW SUN (canyon_reactor) | KILN | the roster's own names (HOUND, LOOKOUT, PICKET, TRESTLE, CRADLE, LONGSIGHT) |
| PLUMB LINE (tether_base) | THE DISPATCHER | linemen (boss guards), ribbon crawlers (SKITTER), sentries (PICKET), drones (LOOKOUT) |
| HULLFALL (colony_wreck) | THE CASTAWAY | Hollows (boss guards), salvage dogs (HOUND), deck turrets (PICKET) |
| RIMEWELL (ice_station) | KELVIN | plough dogs (HOUND), survey drones (LOOKOUT), station turrets (PICKET), a walker (TRESTLE) |
| OPALINE (cruise_liner) | THE COMMODORE | deck dogs (HOUND), Bosuns (plated HOUNDs, boss guards), gull drones (LOOKOUT), bollard turrets (PICKET), bellhops (SKITTER) |
| LANTERN REEF (deep_city) | UNDERTOW | RATTER (HOUND), LIMPET (PICKET on a rail), BULKHEAD (PLOW), SKATE (a proposed aquatic drone), LAMPREY |

Harbour (THE STEVEDORE) and Landfall Valley (THE ROADCREW) are placed on the existing layouts.

**The campaign** (`design/systems/CAMPAIGN.md` 5) uses these units and bosses as they are, with spawn chances of 100 %
and haunts set per mission, and asks for a few additions, which fit here:

- **A lead frame** (the "docker foreman" of mission 1-1): a bot player with more health, a better gun and two guards
  that follow it: the boss-guard pattern of C0 at a small scale.
- **Variants**: the map docs' local machines (C11) are skins and small stat changes on the roster's kinds; the data
  supports variants per kind (AI_TECH section 7).
- **Objective goals** for every unit: go to a zone, a carrier, a station or an escorted mover and fight there; attack
  a station or payload that has health. These are OBJECTIVE targets for bots (A7) and an "objective" target type for
  machines.
- **Bots on movers**: riding a crane or the climber, boarding a moving car with the jetpack (nav links on movers,
  AI_TECH section 3).
- **Mission bosses**: THE ASSESSOR (campaign only: an ELITE command frame on the bot-player brain with boss rules),
  SNOWBLIND (3-1), THE SHEPHERD (4-1) and ASCENDER (7-3).
- **Allied machines** after the campaign's chapter 6: a faction table in data (AI_TECH section 2) lets CAIRN's machines
  fight beside a squad.

---

## D. Decisions for the user

1. **The first step**: the aim model, senses, memory, combat strafing and a BOT SKILL setting in the lobby, on today's
   bots, in about a week (AI_TECH section 9). Go?
2. **Default skill**: REGULAR? And should the host pick one skill for all bots, or a mix (for example "MIXED": some of
   each)?
3. **Lore**: the machines are **the Caretakers**, the colony's own automation still at work (CAIRN's machines in the
   campaign's lore bible); the rogue frames are **the Unlinked**, free-run copies never recalled (the lore bible's
   splinters). Into `LORE.md`, together with the lore bible's proposals?
4. **The roster**: the nine machines (HOUND, SKITTER, LOOKOUT, PICKET, TRESTLE, PLOW, LONGSIGHT, CRADLE, LAMPREY). Cut,
   rename or add any? Which first? (The proposal: HOUND, PICKET and LOOKOUT.)
5. **The sensor colour as a state tell** (teal, amber, red): fine, or should machines give nothing away?
6. **Clean kills pay** (intact parts drop as salvage, broken parts as scrap): yes?
7. **Where machines appear**: extraction raids and PvE missions only, or also a TDM/FFA variant (machines as a third
   side)?
8. **The bosses**: superseded by `design/systems/CANON.md` 4 and its questions (one canonical boss per map, the map docs'
   own picked where they disagreed).
9. **Bot chirps** (audible robot callouts that players can hear): yes?
10. **Machines hostile to bot players too** (with cheap fights away from humans): yes?
11. **Extraction NPCs** (Unlinked drifters, like the raid's own scavengers) should not take player seats. Agree? (It
    needs the "NPC frame" entity, AI_TECH section 5.)
