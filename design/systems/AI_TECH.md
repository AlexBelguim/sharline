# AI technical plan

**Status: a proposal.** The design it serves is `design/systems/ENEMIES.md` (bot players, machines, bosses, the spawn
system). Nothing here is built yet; the first step (section 9) is sized to a week.

## Contents

1. Where we start
2. Architecture: how a brain decides
3. Navigation
4. Perception, line of sight and the performance budget
5. Locomotion and animation for machines
6. Netcode: what replicates
7. Data in RON
8. Testing
9. The build order
10. Risks

---

## 1. Where we start

| Piece | Today | Keep or change |
|---|---|---|
| `vetf_sim::bot` (`BotBrain`, `BotTuning`) | Engine-free, deterministic per seed, tested. Turns a seen head into an `InputFrame`: reaction, constant-rate turn, aim error per burst, bursts, recoil pull-down, sidearm, grenade-launcher lob. | **Keep the shape** (engine-free, seeded, `InputFrame` out). Split into senses, memory, aim and mind modules; the aim becomes the model in ENEMIES A5. |
| `val_etf::bots` | Seats, lobby, `--bots N`, and `drive_bots`: gathers enemy heads, runs the brain each fixed tick before `simulate_authoritative`. | Keep the seat logic. `drive_bots` becomes "build a read-only AI snapshot, run the brains, write their inputs". |
| `vetf_sim::royale::nav::NavGrid` | A one-floor 3 m grid over a height field, links by box sweeps against the `CollisionWorld`, A* with corner pulling, islands. Built on worker threads per map. | **Grow it** into the layered grid of section 3. It needs a terrain today (`ground_at` returns nothing without `world.terrain`), so code-first maps (Harbour Yard, Showhome) get no grid. |
| `vetf_sim::royale::bot::Roam` | The battle royale's legs: circle, loot places, wander, stuck handling. | Becomes one "goal provider" of the new mind (the BR's OBJECTIVE and LOOT actions). |
| `CollisionWorld` | `line_of_sight`, `raycast`, `trace_box`, `box_free`, `carry` (movers), a broadphase, terrain. | The only world query AI uses, so AI agrees with movement and bullets. |
| Penetration, smoke, gas, EMP | `penetration.trace`, `ThrowWorld::sight_blocked`, `gas_at`/`way_out`, `Wounds` EMP stun. | Reused as they are. |
| Noise | `movement.ron` `noise_radius_m` is in the data but nothing reads it. | Hearing reads it (ENEMIES A4). |
| Cost | A full lobby (8 bots and a client, Showhome v3 opt) costs 0.93 ms per fixed tick at 120 Hz for the whole simulation (DESIGN_DELTAS, frame stats). | The budget in section 4 is measured with the same tool (`frame_stats/profile.rs`). |

Rules that stay:

- **Bot players act only through `InputFrame`.** The simulation moves, aims, fires, reloads and heals them exactly as
  it does a player.
- **The host decides everything.** AI runs only on the host (`run_if(is_hosting)`), in `FixedUpdate`, in
  `SimSystems::Simulate`, before `simulate_authoritative`.
- **Engine-free and seeded.** Every brain lives in `vetf_sim` with no Bevy types, takes a seed, and is unit-testable.

## 2. Architecture: how a brain decides

### The options

| Option | Good | Bad for us |
|---|---|---|
| **Finite state machine** | Simple, readable, predictable | Grows into a tangle once a bot has 15 actions with many reasons to switch |
| **Behaviour tree** | Industry standard, modular | Shines with a visual editor; we are code-first with no editor; deep trees in Rust are verbose; "push when the enemy is weak but not if I am hurt" becomes nested priority hacks |
| **Utility AI** | Scores actions from curves over facts: smooth, data-tunable, handles many competing reasons well; personalities are weight sets | Harder to force a strict sequence; needs a debug view to understand |
| **HTN / GOAP planners** | Multi-step plans | Planning cost per agent, hard to debug, and our decisions are reactive (shoot, hide, push), not long plans |

### The recommendation: utility choice on top of small action state machines

- **Bot players and Unlinked NPCs: utility.** The mind scores the actions in ENEMIES A7 at `think_hz` (8), with a
  stickiness bonus for the current action, and runs the winner. Each **action** is a small state machine in code with
  a clear sequence (PEEK: walk to the edge, hold, fire or not, return; RELOAD: break sight, reload, resume). The action
  drives the **body** (aim model + legs), which writes the `InputFrame` every tick.
- **Machines: a state table per type.** Machines must be predictable and readable (tells before every attack), so each
  type is a table-driven state machine (ENEMIES B1's generic machine plus the type's own states), with timings and
  transitions in `machines.ron`. A small utility check picks among a type's attacks.
- **Squads: a blackboard.** Shared contacts, roles (pinner, flanker, support) given out by a simple greedy assignment
  when the squad's situation changes, and "requests" (trade this spot, cover my flank). Squads exist for team bots,
  extraction NPC groups, boss guards and machine packs.
- **A director** above all of it for spawns, waves and the alarm (ENEMIES C10).
- **Factions in data.** Who is hostile to whom is a small table (`ai.ron` `factions`): each team, each squad of
  NPC frames, the machines. By default machines are hostile to every frame; the campaign can make them allies of a
  squad after its chapter 6 (CAMPAIGN.md 4.2). Every target pick goes through it.
- **Objective targets.** Besides frames and machines, a goal can be a zone (a post, an extract, a station), a carrier
  (a player holding a mission item), an escorted mover, or a station or payload with health (CAMPAIGN.md 6). Bots
  reach them through OBJECTIVE; machines get an "attack the objective" state where a mission asks for it.

```
           Director (spawns, waves, alarm, caps)           host, ~1 Hz
                │
       Squad blackboards (contacts, roles, requests)        host, on events + 2 Hz
                │
   Mind: utility choice ──▶ Action (small FSM)             per agent, 8 Hz, staggered
                │
   Body: aim model + legs (path follow, steering)          per agent, every tick
                │
           InputFrame (bots)  /  Machine move + attack (machines)
```

### Code layout (proposal)

```
vetf_sim/src/ai/
    mod.rs          AiSnapshot (read-only world facts for one tick), AgentId, factions
    senses.rs       view cone, detection meters, hearing events, damage direction
    memory.rs       contacts (last known position, time, confidence), danger spots
    aim.rs          the aim model (reaction, flick, settle, tracking, recoil, flinch)
    utility.rs      curves, considerations, action scores
    actions/        fight, cover, peek, reload, heal, push, retreat, investigate, hunt, flank, throw, objective, loot
    squad.rs        blackboard, roles, callouts
    nav/            layered grid, links, cover and watch points, path queries (grows from royale::nav)
    machine/        kinds, state tables, attacks, parts
    director.rs     spawn zones, groups, patrols, alarm, despawn, caps
vetf_sim/src/bot.rs stays as the thin "bot player" wrapper (BotTuning, guns, seats' needs), calling into ai/
val_etf/src/ai/     host systems: build AiSnapshot, run brains (Bevy par_iter), apply inputs, machine entities,
                    hearing events from movement and shots, debug overlay
```

### The tick, step by step (host)

1. **Gather** (sequential): an `AiSnapshot` of the facts brains may use this tick: every frame's position, view,
   stance and movement noise; shots fired this tick (with each weapon's `noise_m`); hits taken; throwables; the alarm
   level. Only what a sense could deliver; brains never query ECS directly.
2. **Senses and minds** (parallel, `par_iter_mut`): each agent updates its meters and memory from the snapshot, and on
   its think tick (staggered: agent `i` thinks when `tick % period == i % period`) re-scores its actions.
3. **Squads** (sequential): merge callouts posted this tick, reassign roles if needed.
4. **Bodies** (parallel): aim and legs produce the `InputFrame` (bots) or the move and attack (machines).
5. **Apply** (sequential): write inputs to `BotControl` as today; machines step their movers and attacks.

Determinism: with path queries answered synchronously (tests) the whole step is a pure function of the snapshot and the
seeds. In the game, long path queries run on worker threads and arrive a tick or two later, which is fine on the host.

### Utility curves in RON

```ron
utility: {
    Retreat: (weight: 1.0, considerations: [
        (fact: OwnVitalHealthFrac, curve: Logistic(mid: 0.35, slope: -12.0)),   // rises as health falls
        (fact: EnemiesEngagedMinusAllies, curve: Linear(from: (0.0, 0.6), to: (2.0, 1.0))),
        (fact: HasEscapePath, curve: Step(at: 0.5, below: 0.1, above: 1.0)),
    ]),
    Push: (weight: 1.0, considerations: [
        (fact: TargetWeakness, curve: Linear(from: (0.0, 0.1), to: (1.0, 1.0))),  // shield broke, reload heard ...
        (fact: OwnVitalHealthFrac, curve: Logistic(mid: 0.5, slope: 10.0)),
    ]),
    // ...
},
```

Facts are an enum computed once per think from memory and self state; curves are a few shapes (linear, logistic,
step, quadratic). A personality multiplies weights. A debug view shows every score (section 8).

## 3. Navigation

### The options

| Option | Good | Bad for us |
|---|---|---|
| **Navmesh** (Recast-style, e.g. the `oxidized_navigation` crate) | Best paths, small memory, multi-floor | Needs our brushes converted into its collider types; another dependency to keep in step with Bevy; its idea of "walkable" can drift from our own movement code; moving geometry (the yard crane) needs tile rebuilds |
| **Hand-placed waypoint graphs** | Simple, total control | Every code-first map change breaks them; the user edits maps in build mode often; six new maps are coming |
| **A grid built from our own collision** (what the battle royale has) | Uses `CollisionWorld`'s own sweeps, so "walkable" is exactly what the movement code lets a body do; rebuilt automatically when a map changes; tested; no dependency | One floor per cell today, needs a terrain, coarse; memory grows with resolution |

### The recommendation: a layered, tiled grid built from `CollisionWorld`

Grow `royale::nav::NavGrid` instead of adding a navmesh:

- **Layers (spans).** Each column keeps a list of walkable floors, not one: a probe falls from the map's ceiling
  (`ceiling clip`) down, and every surface a standing body fits on becomes a span (ground floor, mezzanine, roof, the
  crane's beams, a ship's deck). This removes the terrain requirement and gives buildings, stairs and decks.
- **Tiles with their own resolution.** The map is cut into 32 m tiles; each tile picks its cell size: 0.5 m inside
  buildings and tight yards, 1 m around them, 3 m in open fields (Landfall Valley's farmland). Links across tile edges
  join cells of different sizes.
- **Links** between neighbouring spans, from box sweeps as today (steps, stairs, slopes), plus **special links** found
  by sampling:

  | Link | Found by | Taken by |
  |---|---|---|
  | Jump | a gap or rise within jump reach (`movement.ron` jump_height 1.0 m) | JUMP at the edge |
  | Mantle | a ledge `movement.ron` `mantle` accepts | JUMP into it |
  | Drop | a fall under the safe height (7 m free, rules.ron) | walk off |
  | Jet | a rise within the Heavy halo's `max_rise_m` (4.65 m) and a gap within reach | JUMP then hold JUMP (jet) until over, as players do |
  | Zipline | the map's zipline anchors | interact at the start, ride, release |
  | Door | an interactable door, if a map has them | interact |

  A link carries its cost and who can use it (bot players all; machines per type: HOUNDs no jet, LOOKOUTs fly).
- **Cover and watch points** computed per span after the links (section 3, below).
- **Flyer layer** for drones: the same columns, but a cell is open if a 1 m box fits at 4-15 m over the floor; links
  ignore obstacles lower than that, so a LOOKOUT flies over walls and stacks.
- **Water flags** for the LAMPREY (water spans only) and to keep frames out of deep water.
- **Moving geometry.** The yard crane's swept footprint (its legs and boxes over a whole loop) is flagged **dynamic**:
  paths through it cost more, the legs check `box_free` against the moving world each tick before stepping, and a
  blocked path repaths. The crane's beams are spans of their own, linked by the jet link from the red stack
  (`harbour_yard` LAYOUT) and carried by `CollisionWorld::carry` like a player.
- **Riding movers** (the campaign's cranes, trams, lifts and the climber; CAMPAIGN.md 6.2). A mover whose pose is a
  function of the tick (as the yard crane's is) gets spans in its own frame, and links to and from it that are open
  only while it is at a stop (or, for a moving car, a jet link the bot times against the mover's known path). A bot
  riding it stands on its spans and is carried by `CollisionWorld::carry`.
- **Path queries**: A* over spans and links with costs: distance, climbs, **danger** (fire, gas, a grenade's circle,
  a PICKET's lane, a LONGSIGHT's perch view), and **threat exposure** (cells visible from a contact's last known
  position, sampled with a few rays along the candidate path; used for FLANK and RETREAT). Long queries run on the
  `AsyncComputeTaskPool` with a per-query cell budget (as `path_budget` today) and a global cap of queries per tick.
  The agent keeps walking its old path until the new one arrives.
- **Islands** as today, per agent class, so goals are always reachable.

### Cover and watch points

- **Cover point**: a span next to a solid within 1 m, tested from 16 directions at standing eye height (1.6 m) and
  crouched eye height (1.1 m). It stores which directions it hides a standing or crouched body from (a 16-bit mask
  each), and its **peek spots**: the neighbouring cells 0.6-1.2 m to the side from which the hidden directions can be
  seen. Only solids that stop rifle rounds count (`penetration.ron`: concrete, heavy metal; not glass, fences or
  hedges).
- **Watch point**: a doorway, stair top or corner that opens onto a span area (found where the visible area from a cell
  jumps), with the direction to watch. Used for pre-aiming and holding angles.
- **Lane and key-spot hints** (ENEMIES A11): a few named areas per map in its AI data file, authored in build mode
  (for example Harbour Yard's quay, yard, warehouse and the crane).

### Building, caching and memory

- Built on worker threads when a host loads a map (as the battle royale grid is today), and **cached** in the user's
  local data folder keyed by a hash of the map's collision, so a second host of the same map loads in milliseconds.
- Estimated memory (to be measured): Harbour Yard at 0.5 m is about 30 000 columns, about 0.5 MB; Landfall Valley with
  fine tiles only round its places about 10-20 MB; Old Haven (1.55 km² at 1:1) about 20-30 MB.
- Estimated build: Harbour Yard well under a second; Landfall Valley tens of seconds on 8 threads (then cached). The
  first host of a big map shows "PREPARING BOTS" in the lobby until it is ready, as the battle royale grid already
  builds before the pods land.

## 4. Perception, line of sight and the performance budget

### Perception cost

- **Candidates** first, cheap: frames within the agent's max range and inside its view cone (vector maths only).
- **Rays** only for candidates: up to three points per target (head, chest, hips), stopping at the first visible one;
  smoke (`sight_blocked`) only on rays that are clear of walls.
- **Hearing** needs no rays: an event is heard if within radius; a wall between does not muffle it in version one (a
  later step can halve the radius through solids).
- **Staggered**: perception runs at 10 Hz per agent for those with candidates, 2 Hz for those without; the meters
  integrate over the real time between updates.
- **A global ray budget** per tick (`max_rays_per_tick`, start 96 at 60 Hz). Agents over the budget keep last tick's
  answers and go first next tick.

### LOD tiers

| Tier | Who | What runs |
|---|---|---|
| **Active** | Within `active_m` (120) of a human, or engaged, or a boss | Everything: senses at 10 Hz, mind at 8 Hz, body every tick |
| **Near** | 120-250 m from every human | Senses at 2 Hz (hearing only, no rays), mind at 2 Hz, path following, no aim |
| **Dormant** | Further, or asleep | Patrol moves along its route every 0.5 s (no collision checks on open routes), wakes on a loud event in its area |
| **Offscreen fight** | Two hostile AIs that meet with no human within `bubble_m` (150) | A roll every 2 s from both sides' strength; damage, deaths and noise applied; no rays |

### The budget

Targets for the host's AI work per fixed tick, at 60 Hz, on the user's PC (the overlay's SERVER line will show it):

| Item | Per agent | Notes |
|---|---|---|
| Body (aim + steering) | ≤ 5 µs | Every tick, active agents |
| Senses | ≤ 30 µs per update | 0-9 rays (a ray is assumed 2-10 µs on these maps; measure in step 1) |
| Mind (utility) | ≤ 20 µs per think | Pure maths over memory |
| Path query | off the main thread | 1-5 ms each on a worker for long paths; at most 4 started per tick |

| Map class | Active | Alive | Target AI cost per tick at 60 Hz |
|---|---:|---:|---|
| Harbour Yard TDM | 11 | 11 | ≤ 0.4 ms |
| Harbour Front / new maps | 16-20 | 24-32 | ≤ 0.8 ms |
| Landfall Valley raid | 24 | 40 | ≤ 1.2 ms, peaks ≤ 2 ms |

Big AI modes should default the host to TICK RATE 60 (HOST GAME offers 60 and 120 today), and the caps (ENEMIES C10) are
data. The first step measures real numbers with the existing headless profile (`frame_stats/profile.rs`) at 0, 8 and 24
agents, and the caps are set from them.

## 5. Locomotion and animation for machines

### Bot players and NPC frames

Unchanged: they are frames, moved by the player movement code from their `InputFrame`, and animated on clients like
any player (Rain's skeleton and the UAL animations, or the robot frames on the same skeleton).

### Machines on the host: kinematic movers

Machines do not run the player movement code. Each kind has a **mover**: it follows its path over the nav spans at its
speeds and turn rate, stays on the span's floor height, checks `box_free` for its body box before each step against
the world and movers, and is pushed out of players the way players push each other. No physics, no falling except
scripted (a toppling TRESTLE, a crashing LOOKOUT). Flyers follow the flyer layer with a smoothed height.

The host keeps for each machine only what gameplay needs: position, yaw, a body pitch for slopes, its state and attack
timers, per-part HP, and an **aim** (head or turret yaw and pitch). Legs, feet and swaying are not simulated on the
host.

### Machines on clients: procedural animation

Built from rigid parts (no skinning), which suits the chunky robot look and the art pipeline (rigid parts modelled in
Blender, each a named node `MCH_<KIND>_<Part>`, exported as one `.glb` per kind; sockets for weapons and lights as
`*_SOCKET_*`, like the guns).

| Kind | Method |
|---|---|
| **Legged** (HOUND, TRESTLE, LONGSIGHT, PLOW's escort, bosses with legs) | A gait clock per leg with phase offsets per gait (HOUND trot: diagonal pairs; TRESTLE: alternating A-frames; LONGSIGHT: one leg at a time). Each foot plants at a target ahead of its hip by `stride × speed`, found by a client-side ray down onto the collision; swing arcs between plants; two-bone analytic IK per leg; the body bobs and tilts from the feet's heights. Footstep sounds and the TRESTLE's ground shake fire at each plant. |
| **Hover** (LOOKOUT) | A spring holds height; the body banks into its acceleration; fans spin with thrust; the gimbal follows the replicated aim. |
| **Tracked** (PLOW) | Tread texture scroll from speed, body pitch from the slope, the blade on a hinge pose. |
| **Segmented** (LAMPREY) | Follow-the-leader: each segment follows the one before along the head's recorded path. |
| **Small swarms** (SKITTER) | Six legs on a fast fixed cycle, no IK (a hop over steps), so 12 of them cost almost nothing. |
| **Static** (PICKET, CRADLE) | The turntable and arms posed from the replicated aim and state. |

Every telegraph (ENEMIES B and C: a crouch, a pod rising, a blade dipping, a bulb brightening) is a **pose plus a
light plus a sound**, played from the replicated state and its start tick, so every client shows the same tell at the
same moment.

Gait, stride and pose numbers live in `machines.ron` (`anim` per kind) so they can be tuned without code.

### Hitboxes

A machine's parts are **boxes rigid to its body** (and for legs, a coarse box per leg in a fixed pose per state:
standing, crouched, kneeling). They are a function of the replicated position, yaw and state only, so the host and
every client agree, and the host can rewind them for shot checks (section 6). The animated legs are cosmetic: a leg box
covers where the leg swings.

## 6. Netcode: what replicates

### Bot players

As today: a bot is a player entity (`PlayerInfo { bot: true }`), replicated like any player and interpolated on every
client. New:

- `MatchSettings` gains `bot_skill` (and a `LobbyAction` to set it), shown in the lobby; a protocol bump.
- **Callout chirps**: a small event (`BotCallout { from, kind }`) sent to clients within hearing range, which play the
  chirp at the bot. No callout content (positions) is sent.

### NPC frames (extraction drifters, boss guards, Unlinked bosses)

A new entity class: the player components a frame needs (move, look, weapon, vitals, loadout look) **without** a seat,
a `PlayerInfo` row, the scoreboard or the kill-feed name rules of players. Many server paths assume "every frame holds a
seat" (`free_seats`, `seat_joiner`, teams); NPC frames must not count against MAX PLAYERS. Their kills and deaths show
in the kill feed under their NPC name ("UNLINKED", "FLAGMAN"). They replicate only to relevant clients (below).

### Machines

| Component | Sent | Size (approx.) |
|---|---|---|
| `Machine { kind, variant }` | on spawn | 2 B |
| `MachineMove { pos (quantised, 4 cm), yaw, body pitch }` | each machine snapshot | 10 B |
| `MachineAim { yaw, pitch }` | when it changes | 4 B |
| `MachineState { state, started_tick, attack }` | on change | 6 B |
| `MachineParts(u16)` (which parts are broken) | on change | 2 B |

Body HP is **not** sent (Tarkov-style: you read a machine from its broken parts and its behaviour). Bosses likewise.

Events (unreliable unless noted): `MachineShot { from, dir, kind }` for tracers and muzzle flashes;
`MachineImpact { at, kind }` for mortar rings (sent at the windup so the red rings show 1.6 s early); `MachineBurst`
(reliable) for explosions and part breaks.

- **Interest management.** Machines and NPC frames replicate only to clients within `relevant_m` (250) or with a line
  of sight cached by the host's perception; lightyear's per-client relevance (rooms) is the tool (to be checked against
  the version in `Cargo.lock`). Players today are sent to everyone; that stays.
- **Rates.** Machine snapshots at 30 Hz (every second snapshot at 60), interpolated like remote players
  (`net.ron` interpolation settings).
- **Bandwidth estimate.** 16 relevant machines × about 16 B × 30 Hz is about 60 kbit/s per client; with 15 clients about
  0.9 Mbit/s of host upload, under the lobby's `warn_mbit` (5) together with the players. The lobby's upload estimate
  (`net.ron` `upload`) gains a per-machine term.
- **Shots at machines.** Players' shot claims are checked against the machine's hitboxes as they were at the shooter's
  view time: the host keeps a short history (`combat.ron` `shot_validation.history_s`, 0.5 s) of each machine's
  position, yaw and state, as it does for players.
- **Machines' own shots** are host-side hitscan or projectiles through the same damage path as players' (the halo,
  zones, penetration), using the shrapnel ammo type planned for NPCs (DESIGN_DELTAS, ammo types).
- **Determinism** is host-only: clients never run AI. Nothing about machines is predicted on clients, except
  cosmetic animation.

## 7. Data in RON

All in `game/assets/data/`, loaded like `bots.ron` today: the data folder first, the embedded copy as a fallback, a
`validate()` with clear errors, and a test that the embedded copy parses.

| File | Holds |
|---|---|
| `bots.ron` | Grows: `default_skill`, `skills` (senses, aim, mistakes per level), `tactics`, `squad`, `personalities`, `mix` per mode, `utility` curves. Today's keys stay valid. |
| `machines.ron` | Per kind: size, mover (speeds, turn, step, flyer height), parts (box, HP, plating, mult, core share, on-break effect), senses, state table timings, attacks (damage, range, windup, cooldown, telegraph ids), anim (gait, stride), salvage table, sounds, and **variants** (a kind with a different model and a few changed
numbers: the bellhop and the maintenance crawler are SKITTER variants; elite paints later). Shared: the Caretaker net, the sensor colours, EMP and gas effects, `prefer_humans`, `bubble_m`. |
| `bosses.ron` | Per boss: base (an NPC frame loadout or a machine kind), extra parts and mechanics, phases (health thresholds and what changes), guards, signature loot table, voice and sound ids. |
| `ai/<map>.ron` | Per map: spawn zones (or references to build-mode placements), groups with chances and conditions, patrol routes, perches, boss spawn points and chances, lane hints, caps (alive, active), alarm thresholds. |
| `weapons.ron` | Gains `noise_m` per gun (gunshot hearing radius). |
| `items.ron` | Gains `noise_m` per usable (heal sounds). |
| `throwables.ron` | Gains how each affects machines (EMP stun on machines, gas plating drop). |
| `loot_boxes.ron` | Gains salvage tables for wrecks (`mch_*`), using the existing ticket engine. |
| `ai.ron` | Global: tick-rate default for AI modes, LOD distances, ray budget, path query caps, debug overlay switch. |

Build mode (`placements.ron`) gains placement kinds for spawn zones, patrol points, perches and boss spawns, so the
user can move them in game (as spawns, loot spots and extracts already are, DIRECTION_LOG 18). The AI file refers to
them by name.

## 8. Testing

1. **Unit tests in `vetf_sim`** for every rule: senses, aim, memory, utility scoring (table-driven: a situation in, the
   chosen action out), each action's state machine, squads, each machine type's state table, the director's rolls and
   caps, nav (layers, links, cover masks). ENEMIES A16 lists the bot cases.
2. **Fairness property tests.** Random scenes by the thousand (seeded): an agent never targets, fires at or paths to an
   enemy it has not sensed; through-wall fire never tracks a true position past `wallbang_s`. These guard the most
   important promise.
3. **Scenario tests**: small arenas built from boxes, a few agents, a scripted target, run for N seconds: "the HOUND pack
   flanks", "the PICKET vents after 2 s", "a bot reloads behind cover", "the LOOKOUT raises the alarm after 1.5 s of
   lock", "a smoke breaks the LONGSIGHT's charge".
4. **The duel harness** (`#[ignore]`, run on purpose): thousands of seeded duels that print the hit-rate and win-rate
   tables of ENEMIES A5; the skill numbers are tuned against it. Run through the host agent:
   `node F:/git/host-agent/tools/with-slot.mjs --cpu --label "bot duel harness" -- cargo test -p vetf_sim --release -- --ignored duel`.
5. **Navigation tests per map**: the grid builds; every spawn reaches every key spot, extract and objective; no path
   leg crosses a solid; jet links are climbable with a Heavy halo; cover points stand on open floor and hide what they
   claim (rays). Like `royale::map_tests` today.
6. **Data tests**: every RON file parses and validates; every machine's parts sit inside its body box; every boss's
   guards and loot exist.
7. **Netcode tests**: the new components and events round-trip (as `vetf_net` tests do today) and their wire sizes stay
   under the estimates in section 6.
8. **Performance tests** (`#[ignore]`, release, through the host agent's slot): the headless profile with 0, 8, 24 and 40
   agents on Harbour Yard and Landfall Valley, reporting the AI share of the fixed tick.
9. **A debug overlay** (host only, a dev setting): each agent's view cone and meters, its current action and the top
   three scores, its path, chosen cover and contacts; machines' states and timers. It makes playtest reports concrete
   ("the bot chose PEEK at 0.62 over RELOAD at 0.58").
10. **The user's playtests**: the checklist in ENEMIES A16, run by the user; agents do not run the game.

## 9. The build order

Each step is playable and keeps `cargo build` and `cargo test` green. Steps 1-4 improve the bots everyone already
plays against; machines start at step 5. Machine and boss models are `art/` work for the local session (Blender, rigid
parts; no image-to-3D, DIRECTION_LOG 47); code steps use placeholder boxes in the range targets' hard-light look until
models arrive, and say so in their PRs.

### Step 1 (one week): better bots today, no new navigation

Goal: today's bots stop feeling like turrets with aimbots, in every mode, with no map work.

1. **Split** `vetf_sim/src/bot.rs` into `ai/{senses, memory, aim}` with `bot.rs` as the wrapper; existing tests keep
   passing.
2. **Senses**: view cone, detection meter over three body points (head, chest, hips) instead of heads only; hearing
   from `movement.ron` `noise_radius_m` (first readers of that data) and from gunshots (`weapons.ron` gains `noise_m`);
   damage direction; last-known-position memory with decay (replaces `forget_s`).
3. **Aim model**: reaction rolls (with off-angle and busy penalties), flick with an acceleration-limited turn and an
   error, settle, tracking with perception lag and a smooth noise that grows with target motion, aim point at what is
   visible with `head_bias`, partial recoil compensation, flinch on hits, bursts by distance and gun, through-wall fire
   only at the last seen point for `wallbang_s`.
4. **Skill presets** in `bots.ron` (RECRUIT, REGULAR, VETERAN, ELITE) and a **BOT SKILL** row in the lobby
   (`MatchSettings.bot_skill`, a `LobbyAction`, a protocol bump), plus `--bot-skill` on the command line.
5. **Legs in a fight, everywhere**: the battle royale's fight strafing generalised to every mode, with a local probe
   (`trace_box` before each step, a ground probe so it never walks off a ledge), random strafe periods, an occasional
   crouch. **Stretch**: a "step into cover" from a local search (16 points within 6 m, `box_free` and hidden from the
   target's last position by `line_of_sight`) to reload and heal. Bots that can heal use heals when calm.
6. **Tests**: the senses, fairness, aim and burst tests of ENEMIES A16; a first duel harness printing the A5 table;
   the headless profile with 11 bots on Harbour Yard.
7. **Hand-over**: a DESIGN_DELTAS entry and the playtest checklist for the user.

Done when: bots no longer see behind them, react slower to off-angle targets, miss strafing players, aim at the body by
default, flinch, hear sprinting and gunfire and turn toward it, strafe in fights on every map, and the skill levels
differ; the host's tick cost with 11 bots on Harbour Yard rises by no more than 0.2 ms.

Files touched (expected): `vetf_sim/src/bot.rs`, new `vetf_sim/src/ai/*`, `val_etf/src/bots.rs`,
`val_etf/src/royale/bots.rs` (strafe moved to shared code), `val_etf/src/lobby.rs` and the lobby screen,
`vetf_net` (settings, protocol), `game/assets/data/{bots,weapons}.ron`.

### Step 2 (2-3 weeks): navigation for every map and the utility mind

- The layered, tiled grid (section 3) without the terrain requirement; jump, drop and mantle links; cover and watch
  points; the cache; per-map nav tests (Harbour Yard, Showhome v3, Landfall Valley, the fjord range).
- The utility mind with FIGHT, TAKE COVER, PEEK, RELOAD, HEAL, INVESTIGATE, HUNT, ROAM/OBJECTIVE; lane hints for
  Harbour Yard and Showhome; FRONTLINE bots path to the post instead of walking straight.
- The debug overlay.

### Step 3 (2 weeks): squads, throwables and movement tech

- Squad blackboards, callouts with delay and chirps (sounds from the local audio session), roles, trades, crossfires,
  one flanker, suppression, PUSH and RETREAT, personalities, the mistakes table.
- Throwables with `predict_launch`; jet and zipline links; slides between covers.

### Step 4 (2 weeks): raids

- Battle royale bots indoors and upstairs (layered grid), opening real boxes and wrecks, fitting better gear.
- The NPC frame entity (no seat), ready for extraction drifters and boss guards.
- Extraction behaviours (LOOT, EXTRACT, Rat personality) when the extraction mode exists.

### Step 5 (3 weeks): the machine framework and the first three machines

- `Machine` entities, `machines.ron`, kinematic movers, the flyer layer, part hitboxes with plating tiers through the
  damage and penetration code, rewinding for shot checks, replication with relevance, procedural animation, telegraph
  events, salvage into wrecks (the loot ticket engine), EMP and gas effects on machines.
- **HOUND, PICKET and LOOKOUT** with placeholder boxes, in a **machine pen** for the user to test (a station on the
  fjord range, next to its drills).

### Step 6 (2 weeks): the spawn director

- Spawn zones, groups, patrols and perches from `ai/<map>.ron` and build mode; the raid roll; the alarm and reinforce
  waves; despawning; LOD tiers and offscreen fights; caps. First on Harbour Front (a PvE night) and Landfall Valley.

### Step 7 (3-4 weeks): the rest of the roster

- SKITTER and CRADLE together, then PLOW, LONGSIGHT, TRESTLE; LAMPREY with `deep_city`.

### Step 8 (with the maps): bosses

- THE STEVEDORE and THE ROADCREW first (existing maps, and they reuse the bot-player brain with NPC frames), then each
  new map's boss as its map is built.

### Step 9 (ongoing): performance and polish

- Measure, tune the caps and budgets, the offscreen fights, interest management; voice and sound passes.

## 10. Risks

| Risk | Why it matters | Mitigation |
|---|---|---|
| **Host CPU** | The host renders and plays as well; AI cost grows with agents and rays | LOD tiers, staggered thinking, a global ray budget, offscreen fights, data caps, TICK RATE 60 for AI modes, measured with the existing profile from step 1 |
| **Host upload** | 16-player raids with many AI | Relevance per client, 30 Hz machine snapshots, compact components, no HP sent; the lobby's upload estimate includes AI |
| **Navigation on code-first maps** | Thin collision, slab stairs, movers (the crane), roofs, decks | The grid uses the same `CollisionWorld` sweeps as movement; per-map nav tests; dynamic cells for movers; build-mode hints for the odd spot |
| **"Aimbot" or "dumb"** | Players forgive neither | The aim model, fairness tests, the duel harness tables, every knob in RON, the user's checklist |
| **Scope** | Nine machines, eight bosses, and the extraction mode is not built yet | Steps 1-4 pay off on their own; machines from step 5; bosses arrive with their maps |
| **Seats vs NPCs** | Server code assumes every frame holds a seat | The NPC frame entity in step 4, before any extraction NPC |
| **Procedural animation quality** | Foot sliding, jitter | Rigid chunky parts hide a lot; gait numbers in data; the machine pen for quick looks |
| **Art and audio pipeline** | 17 concepts, 9 machine models, boss models, chirps and machine sounds | Concept prompts are ready (ENEMY_CONCEPT_PROMPTS.md); rigid parts are quick to model; placeholders keep code moving; sounds from the local audio model |
| **Lag compensation for parts** | Hitting a moving machine's weak point must feel right | Rigid part boxes from replicated state only, rewound like players' |
| **Determinism in tests** | Async path results arrive at varying ticks | A synchronous path mode for tests and the duel harness |
