# AI rework: bot players and machines

**Status: in progress (2026-12-08).** This file holds the diagnosis of the current bots, the architecture the rework
uses, the target numbers and the measured ones. It follows `ENEMIES.md` (the design) and `AI_TECH.md` (the technical
plan) and narrows them to what the playtests asked for. The previous bot session's notes are in `BOT_HANDOVER.md`.

The references the user named (the scavengers of one extraction shooter, the robots of another) are mood only: what
makes them good is that they are readable, alive, dangerous and a little unpredictable. Nothing here copies their
code, names, lines or exact behaviours.

## Contents

1. The diagnosis: why bots stand still and then wiggle
2. The architecture
3. Navigation
4. Senses, sound and memory
5. Fight craft: cover, peeks, pushes, retreats, grenades
6. Squads and callouts
7. Personalities and skill
8. Machines
9. The test plan and the target numbers
10. Measured numbers, before and after
11. What is left

---

## 1. The diagnosis: why bots stand still and then wiggle

The user's two notes: "they still feel like bots with constantly strafing" and "they almost dont move and just start
running left and right when getting shot at". Both come straight from the code as it stood on 2026-12-08.

### 1.1 They almost don't move: there are no legs out of a fight

- `val_etf/src/bots.rs` `drive_bots` gives a bot movement from exactly two places: `BotBrain::fight_legs` and, in
  FRONTLINE only, `BotBrain::head_for` (a straight line to the live post).
- `fight_legs` returns `None` unless this tick's act is `Fight` or `Suppress`, or the footwork is in the middle of a
  walk to cover, a peek or a relocate. So in TDM and FFA a bot with nobody in sight has **no movement input at all**.
  It stands on its spawn and glances inside a 70 degree arc round its spawn facing (`bots.ron` `idle.arc_deg`).
- There is nothing to walk on either. The only navigation grid (`vetf_sim::royale::nav::NavGrid`) needs a terrain
  height field (`ground_at` returns nothing without `world.terrain`), so the code-first maps (Harbour Yard, Showhome,
  the new maps) have no grid and no bot there can have a route.
- A sound, a half-spotted shape or a hit from behind only becomes `Act::Turn`: the head turns, the feet stay.
- A target that walks out of sight ends the fight on the next tick (`decide` is a stateless table read every tick):
  the act falls back to `Turn` or `Look`, the legs return `None`, and the bot stands where it was. It never follows,
  searches or checks the corner.

### 1.2 They run left and right when shot: the only fight move is a sideways strafe

- A hit fills the shooter's detection meter by `sight.hit_fill` (0.5) and gives its rough direction. The bot turns
  (`Act::Turn`), sees the shooter, and the act becomes `Fight`.
- In `Fight` the legs are `ai/legs.rs` `Footwork::step`, which knows two moves: `Hold` (stand) and `Burst` (strafe
  along the perpendicular to the line to the target, flipping side at random moments). That is the "running left and
  right".
- Moving along the line (closing in or backing off) only happens when the target is further than `keep_m * far_frac`
  (18 x 1.3 = 23.4 m) or nearer than `keep_m * close_frac` (9 m), and in a `Hold` only while the bot is not shooting.
  Between 9 and 23 m, where most yard fights happen, the bot never advances and never falls back.
- Breaking for cover is a dice roll at the moment of a health hit (`hurt_cover_chance`: 0.2 to 0.75 by skill), and the
  cover search (`find_cover`) only tries 12 directions at two fixed distances (2.5 m and 5 m) reachable in a straight
  line. In an open yard it usually finds nothing, so the answer to being shot is, again, the strafe.
- There is no push, no retreat to heal, no search, no squad, no throwables, and no commitment: every tick the table is
  read afresh, so a target flickering at a cover edge flips the bot between `Fight`, `Turn` and `Look`, restarting its
  legs each time.

### 1.3 In one sentence

The bots have a good pair of eyes and a human hand (the senses, memory and aim model from the previous step are
sound and stay), but their legs are a duel-strafe routine that only runs while an enemy is in sight, and nothing sits
above the legs to give them a reason to go anywhere.

### 1.4 What stays

`ai/senses.rs`, `ai/memory.rs` and `ai/aim.rs` (view cone, detection meter, hearing with an error, last-seen memory,
reaction, flick, settle, tracking lag, recoil, flinch, fire discipline) are kept as they are, with small additions
(neutral sounds, shared contacts). The fairness test (`fairness_a_bot_never_fires_at_what_it_has_not_perceived`) and
the duel harness stay green and are the guard against making bots unfair while making them smarter.

---

## 2. The architecture

### 2.1 The choice: a state machine with commitment timers, whose transitions are scored

| Option | Verdict here |
|---|---|
| Pure utility, re-scored every think | Smooth and tunable, but it is exactly how to get dithering. The current fault is zero commitment; a flat utility layer would need stickiness hacks to hide the same fault. |
| Behaviour trees | No editor in a code-first project, and "go to cover, wait, peek, come back" is a sequence with timers, which a tree expresses as verbosely as a state machine does. |
| GOAP / HTN | Plans of one or two steps do not need a planner; planning cost per agent on the host tick; hard to test. |
| **State machine with commitment, scored transitions** | **Chosen.** |

How it works:

- A bot is always in one **plan** (`ai/plan.rs`): `Patrol`, `Loot`, `Investigate`, `Hold` (stand and shoot),
  `Duel` (the close-range footwork), `ToCover`, `InCover`, `Peek`, `Push`, `Flank`, `Retreat`, `Search`, `Dodge`
  (a grenade). Each plan is a small state with its own data (a path, a cover spot, a timer).
- Every plan has a **commitment**: a minimum time (rolled from a range in `bots.ron`) during which only an
  **interrupt** can end it. Interrupts are few and named: hurt on health, the target dropped, a grenade landed near,
  the plan became impossible (the path is blocked, the cover is flanked), the squad gave a new role.
- When the commitment runs out, or on an interrupt, the bot picks the next plan by **score**: each candidate plan
  gets a number from the facts the bot knows (its health and magazine, the distance, how fresh the contact is, cover
  near, squad state), multiplied by its **personality** weights and a little seeded noise. Scores are computed only
  at these decision points (about once a second per bot), not every tick, so the mind costs almost nothing.
- The **hands** (the existing `BotBrain::think`: who to aim at, the trigger, reloads, the sidearm) keep running
  every tick under the plan. The plan can ask the hands for things: hold fire, suppress a spot, throw, heal, crouch.

Why this answers the two playtest notes: commitment means a bot that has decided to cross to cover runs there and
does not wiggle on the way; a bot that pushes keeps pushing for its commitment; and out of a fight there is always
a plan with legs (`Patrol`, `Loot`, `Investigate`, `Search`).

### 2.2 Layers and files

```
 host tick (FixedUpdate, before simulate_authoritative)
   gather            bodies, sounds, hits, live throwables, squad boards          val_etf/src/bots.rs
   squads            merge posts, deliver callouts after their delay, roles       vetf_sim/src/ai/squad.rs
   per bot
     senses, memory  sight cone, meters, hearing, shared contacts                 ai/senses.rs, ai/memory.rs
     hands           target, aim model, trigger, reload, sidearm, throw           bot.rs, ai/aim.rs
     plan            the state machine with commitment and scored transitions     ai/plan.rs
     legs            path following, cover walk, peek, duel footwork, probes      ai/legs.rs, ai/nav.rs
   -> InputFrame     the same buttons a player presses
   callouts          BotCallout to clients in earshot                             vetf_net/src/bots.rs
```

Everything in `vetf_sim` stays engine-free and deterministic for a seed. Path queries are synchronous (a budgeted
A*), so a replay of the same snapshot gives the same inputs.

### 2.3 The host tick budget

AI_TECH section 4 sets 0.4 ms a tick at 60 Hz for 11 bots on Harbour Yard. The plan layer adds, per bot: a decision
about once a second (tens of microseconds), a path query every few seconds (a budgeted A* over the walk grid), and a
cover query on demand (at most `cover.max_rays` sight rays). The bench (`ai/bench.rs` `bot_tick_cost`) measures the
whole thing against the same budget.

---

## 3. Navigation

`ai/nav.rs`: a **walk grid** for any map, built from the same `CollisionWorld` sweeps the movement code uses, so
"walkable" means what a body can really do.

- **Flood fill from the spawns.** Starting at every spawn point, the builder steps to the eight neighbours of a cell
  (`nav.cell_m`, 0.5 m). A step is a link when a body-sized box swept across (raised by the step height) meets nothing
  and there is ground under the far end within the step-up and the allowed drop. Only ground a bot can actually reach
  becomes a cell, so there are no islands to filter and no terrain is needed.
- **Layers.** A column can hold several cells at different heights (a floor under a mezzanine): a neighbour's cell is
  found by height, not only by column.
- **Paths.** A* over the links with a cell budget, then corners a straight walk can skip are pulled out.
- **Edges.** A cell with a missing link is "by a wall". Cover candidates are those cells, which keeps a cover query
  to a few dozen sight rays instead of hundreds.
- **Built on a worker** when a host loads a map (as the battle royale's grid is). Until it is ready bots use the old
  local probes.
- **Doors and movers.** The grid is built with doors in their authored pose. A bot whose path is blocked by something
  that was not there at build time (a closed door, the crane) repaths, and taps INTERACT at a door.

Not in this step (AI_TECH section 3 has the full plan): jump, mantle, jet and zipline links, per-tile resolution, a
flyer layer, the on-disk cache.

---

## 4. Senses, sound and memory

- **Sight and the detection meter**: unchanged.
- **Sounds a bot reacts to.** Enemy footsteps, landings and gunshots already reach the senses. Added: **neutral
  sounds** whose maker is unknown (a door moving, a container opened, a throwable going off, a machine's burst). A
  neutral sound is a place to look at, never a contact: it cannot become a target.
- **Investigate.** A sound the bot cannot explain (no squadmate there, no contact in sight) starts `Investigate`: it
  walks toward the heard spot (the spot is off by the hearing error, as before), slowing to a silent walk when near,
  gun on the spot, then looks round there and goes back to what it was doing. Gunfire far away pulls it only part of
  the way, by personality.
- **Losing track.** When a target breaks line of sight the bot knows only the last seen point and velocity. It may
  shoot at that point for `wallbang_s` if its bullets pierce the cover (as before), then it decides by score: hold the
  angle, push the point, flank it, or throw at it. Arriving at an empty last-seen point starts `Search`: it checks
  the nearest cover cells out of sight from there, in an order rolled from its seed (so it sometimes searches the
  wrong side), and gives up after `search.give_up_s`. Giving up is called out ("lost him").
- **Shared contacts** arrive from squadmates after the callout delay, as a heard position with an error: something to
  walk toward and pre-aim, never something to shoot through a wall.

---

## 5. Fight craft

The plans as built (`vetf_sim/src/ai/plan.rs`, `Plan`; every number in `bots.ron` `tactics`):

| Plan | What the bot does | Ends |
|---|---|---|
| **Stand** | Stands and shoots. Inside the skill's `duel_m` the footwork adds short irregular strafe bursts between holds (the first footwork, kept only here); beyond it the bot holds still, often crouched. | its commitment runs out (it chooses again), it is hurt, its target is out of sight for `lost_s` |
| **ToCover** | Walks a path to the best cover cell: hidden from the threat with `cover_margin_m` to spare either side, near, not a squadmate's, not one that failed in this fight, not right by the threat. A walk longer than `sprint_m` (or unseen) is sprinted with the back turned; a short one is backed into, still shooting. | arrives within `cover_arrive_m`; the path fails (then Stand) |
| **InCover** | Hidden, crouched if the cover is low. Reloads, heals or recharges, waits `cover_wait_s`. Seen there for `cover_exposed_s`, or hit: the spot is struck off and it chooses again. | then Peek; after `peeks` peeks Push or HoldAngle, or a new cover |
| **Peek** | Steps out to the nearest cell within `cover_peek_m` from which the threat's spot shows, shoots for `peek_s`, steps back. | the hold is over, the magazine is empty, nobody shows for `peek_blind_s` |
| **Push** | Advances on the last known position along a path, sprinting while unseen until `push_stop_m`, gun up when near. Scored up on a weakened target (shield broken or under half health), beyond the gun's range, and per squadmate in the fight. | sees the target close (then Stand); arrives and nobody is there (then Search) |
| **Flank** | The squad's flanker: a path to a point `flank_m` to the side of the threat, sprinted while unseen. | arrives (then Push), sees the target |
| **HoldAngle** | Its target went out of sight and it does not push: it watches where the target went for `hold_angle_s`, mends, may throw. | the target shows (Stand); time over (Search) |
| **Fall back** | Not a plan of its own: under `retreat_health` the cover search reaches further (`retreat_radius_m`), cover scores `retreat` higher, and the stay in cover is long enough to heal. | as ToCover and InCover |
| **Panic** | Hurt within `panic_m` at the skill's `panic_chance`: backpedals with the trigger down for `panic_s`. | time over (it chooses again) |
| **Dodge** | A grenade or fire about to go off within `dodge_m`: sprints away from it for `dodge_s`. | time over |
| **Search**, **Investigate**, **Watch**, **Patrol**, **Pause** | Section 4. | |
| **A throw** (the hands) | Its target has been out of sight between `throw_after_s`, `throw_m` away, a throwable in the kit: at the skill's `throw_chance` (times the personality's `throws`) it lifts its view onto the arc (`Lob::of_throw`) and quick-throws at where it last saw the target. Called out first. | thrown; no more often than `throw_cooldown_s` |

How a plan is chosen (`Tactics::choose_fight`): stand, cover, push and flank are each scored (`tactics.scores`),
times the personality's weight, times 1 +- `noise`; the highest wins and is kept for `commit_s` unless an interrupt
ends it. Cover is worth less the longer the walk to it (`cover_far`) and more the more health is lost, on a low
magazine and on a low shield.

Accuracy and movement: the aim model already widens its wander while the bot moves (`self_move_noise_deg`). The plans
make use of it: at range a bot stands or crouches to fire; only inside `duel_m` does it shoot on the move.

---

## 6. Squads and callouts

As built (`vetf_sim/src/ai/squad.rs`, `bots.ron` `squads` and `callouts`):

- **Fireteams.** A team's bots go about in fireteams of up to `size` (3). A bot joins the nearest fireteam of its
  team with room when it spawns. A fireteam shares one patrol goal (`leg_m` away on the walk grid); each member stops
  a few metres from it in its own place (`tactics.spacing_m`), and the next leg starts `regroup_s` after half of them
  arrived. At `hunt_chance` the next leg goes to where the team last knew of an enemy. In free-for-all every bot
  walks alone.
- **Shared contacts.** An enemy one member sees is known to the others `share_delay_s` later (the time a callout
  takes), as a place off by up to `share_error_m`: it enters their memory as something heard, so they go and look or
  watch that way, and never shoot at it through a wall.
- **Roles** (for `role_s` while a contact is fresh and the fireteam has two or more): the one who saw it pins, the one
  farthest from it may flank (the Flank plan is only open to it), the rest support. Pinning and supporting are the
  ordinary fight plans; only the flanker's choice changes.
- **Callouts** (DIRECTION_LOG 52: readable enemies). Kinds: Spotted, Heard, Reloading, Hurt, Pushing, Flanking,
  Grenade, Throwing, Lost, Down, Healing. Each has a few lines of our own in data. One voice at a time in a fireteam
  (`voice_s`), the same kind no sooner than `repeat_s`; a grenade warning is never held back. Players within
  `shout_m` hear it, friend or foe: a player who listens learns what the bots are about to do.
- **On the wire.** `vetf_net::bots::BotCallout { from, kind, line }` (server to the clients in earshot, on the
  unreliable effects channel, 12 bytes at most). The client (`val_etf/src/bots/voice.rs`) shows "NAME: line" for a
  few seconds and plays `sounds.ron` `bots/<kind>` at the speaker when that sound exists, else a placeholder blip.

The "Unlinked" NPC frames (CANON question 26) are not built. Nothing above needs a player seat: a fireteam and the
plans only need bodies, a team and an `InputFrame`, so they carry over when that frame exists.

---

## 7. Personalities and skill

- **Personalities** (`bots.ron` `personalities`, dealt per bot from `mix` by its id, kept across respawns):
  **Cautious** (cover first, falls back early, slow to check a sound), **Aggressive** (pushes and flanks, goes to
  every sound, short waits) and **Rat** (walks quietly, watches and waits in corners, lets you come to it). Each is a
  set of weights on the plan scores (`hold`, `cover`, `push`, `flank`, `retreat`, `investigate`, `watch`), the
  chance a patrol leg is walked silently (`quiet`), how long it pauses and waits (`pause`), and how readily it
  throws (`throws`).
- **Skill** (the host's BOT SKILL) keeps the aim and senses blocks and gains a `tactics` block: the chance it reacts
  with its legs at all when hurt (`react_chance`: a recruit often just stands and shoots back), the chance it
  **panics** when hurt close in (`panic_chance`), the chance it searches the wrong side first (`wrong_side_chance`),
  how readily it throws (`throw_chance`), and how slowly it reacts to a sound (`notice_mult`).

---

## 8. Machines

HOUND and SKITTER were built and data-driven before this rework (`machines.ron`, `vetf_sim/src/machines/`). The rework
keeps their state machine and adds what the brief asks:

- **States the sensor light shows** (`val_etf/src/machines/view.rs`): idle or patrol (teal), suspicious and searching
  (amber), attacking (red), stunned (a white flicker), and the **attack tell** as its own readable moment: while a
  burst or a lunge winds up the light strobes hot white-orange against the red, on top of the pod rising or the
  crouch. A latched SKITTER still blinks faster and faster toward its discharge.
- **Patrols and sweeps**: a HOUND walks legs round its post and at the end of each stands `patrol_pause_s` (rolled),
  its head sweeping, before the next. A SKITTER waits at its vent.
- **Who it hunts in a three-way fight** (`machines.ron` `threat`): every hit a machine takes adds `hit` to its grudge
  against the shooter, and grudges fade by `decay_per_s`. It turns on an attacker whose grudge reaches
  `switch_margin` times its target's plus one hit, so one stray round does not turn it and a second squad pouring
  fire in does. A frame it sees closer than `closer_frac` of the distance to its target takes over once it holds no
  grudge against the target. It never turns in the middle of an attack: that tell was for someone else.
  DIRECTION_LOG 52 did not choose machines attacking bot players, so `attack_bots` stays `false`; with it on, bots
  are hunted by the same rule.
- **Packs** (`machines.ron` `pack`): the HOUNDs of one group start their circles opposite ways, so their target
  stands between them, and they lunge one at a time: while one crouches or lunges, and for `lunge_gap_s` after, the
  others keep circling and shooting.
- **Fair by rule** (`machines.ron` `fair`): `min_tell_s` is the shortest tell any attack may have. The file is refused
  when a wind-up is shorter (the pod rising, the crouch before a lunge or a leap, the blinking of a latched SKITTER,
  the battery's whine). A test runs seeded fights at several distances for both kinds and asserts that every round,
  strike and burst came at least its tell's length, and at least `min_tell_s`, after that tell began.

---

## 9. The test plan and the target numbers

All headless, in `vetf_sim` (`cargo test -p vetf_sim`); the user does the playtesting.

1. **Unit tests** per piece: the walk grid (links stop at walls and ledges, paths go round, layers), cover queries
   (a chosen cell is hidden from the threat), each plan's sequence (to cover, wait, peek, back), commitment (no plan
   ends before its minimum without an interrupt), squads (a callout arrives after its delay, one voice at a time,
   roles), personalities (the same situation, different choices), neutral sounds never become targets.
2. **Fairness** (kept and extended): a bot never fires at, or walks straight to the true position of, an enemy it has
   not perceived or been told about.
3. **The arena** (`ai/arena.rs`, test-only): a headless match with the real movement (`movement::step`), the real guns
   and hit boxes and the real damage flow, bots against bots and against scripted players, on a box arena with cover
   and on Harbour Yard. It produces the measured table below.
4. **Machine fairness**: section 8.
5. **Wire**: `BotCallout` round-trips and stays under its size.
6. **Cost**: `bot_tick_cost` on Harbour Yard.

| Measure | Target |
|---|---|
| Share of fight time spent strafing sideways, a duel begun at 12 m, REGULAR | at most 20 % |
| Same, while the target is more than 20 m away | at most 5 % |
| Distance walked out of combat, team match, per bot per minute | at least 60 m |
| Share of out-of-combat time within 2 m of the spawn | at most 10 % |
| First health hit to out of the attacker's sight, cover within 12 m | median at most 2.5 s |
| Bot still believes you within 2 m of where you are, 6 s after you broke sight, turned and walked on quietly | at most 10 % |
| Bot walks to where it last saw you (or searches round it), or is on you again, within 20 s | at least 60 % |
| First shot to the kill on a still player at 20 m, median per skill | ordered by skill, RECRUIT at least 1.5 x ELITE |
| Machine attacks that come sooner after their tell than `min_tell_s` | 0 |
| Host cost of 10 bots on Harbour Yard | at most 0.4 ms a tick |

---

## 10. Measured numbers, before and after

Measured 2026-12-08 in the arena (`cargo test -p vetf_sim arena_table -- --ignored --nocapture`; a dev build). "Before"
is the same harness driving the bots the way the host did before the rework (`think` + `fight_legs`: the arena's
`legacy` switch), "after" the whole brain (`BotBrain::drive`) on a walk grid.

| Measure | Before | After | Target |
|---|---|---|---|
| Strafing, duel begun at 12 m, REGULAR (share of fight time) | 12 % | 12 % | at most 20 % |
| Same, VETERAN / ELITE | 11 % / 17 % | 16 % / 18 % | |
| Moving at all in that duel, REGULAR / ELITE | 27 % / 64 % | 30 % / 28 % | |
| Strafing while the target is beyond 20 m, any skill | 0 to 2 % | 0 to 1 % | at most 5 % |
| Walked out of combat, per bot per minute: yard 4v4 / Harbour Yard 5v5 | 0 m / 0 m | 86 m / 133 m | at least 60 m |
| Out-of-combat time within 2 m of the spawn | 100 % | 6 % / 5 % | at most 10 % |
| Share of a team match spent fighting | 0 % (the teams never meet) | 53 % / 32 % | |
| First health hit to out of sight, cover 5 m away (VETERAN, 10 runs) | never within 8 s | median 0.6 s | median at most 2.5 s |
| Same, every health hit of a team match, cover near or not: yard / Harbour Yard | no fights | median 1.2 s / 1.0 s; 76 % / 58 % within 2.5 s | |
| Believes you within 2 m of the truth 6 s after you broke sight and walked on | 0 % | 0 % | at most 10 % |
| Walks to where it last saw you or searches round it within 20 s: RECRUIT / REGULAR / VETERAN / ELITE | 0 % | 75 / 100 / 92 / 83 % | at least 60 % |
| Is on you again (sees you, has you for a target) within 20 s | 0 % | 100 % | |
| First shot to the kill, still player at 20 m, median: RECRUIT / REGULAR / VETERAN / ELITE | 3.53 / 0.89 / 0.60 / 0.30 s | 1.13 / 0.78 / 0.50 / 0.40 s | ordered, RECRUIT 2.8 x ELITE |
| Kills in 270 s of 1v1 duels begun at 12 m, REGULAR / ELITE | 131 / 151 | 33 / 100 | |
| Grenades thrown, heals finished, lines spoken in a 180 s team match (yard / Harbour Yard) | 0 | 5 / 17, 28 / 30, 205 / 232 | |
| Machine attacks sooner after their tell than `min_tell_s` (0.2 s) | not checked | 0 (a test, and the file is refused) | 0 |
| The brains' cost a tick, dev build: 8 bots yard / 10 bots Harbour Yard | 0.002 to 0.003 ms | 0.011 ms / 0.016 ms | at most 0.4 ms |
| Harbour Yard's walk grid | none | 20,320 cells, built in 0.07 s on a worker thread; a path 0.21 ms | |

What the numbers say:

- **"They almost don't move"** was literal: in a team match the old bots stood on their spawns for the whole
  match (0 m, no fights, because the teams spawn out of each other's sight and nothing walked them). Now they patrol
  in fireteams, 86 to 133 m a minute each, and are in a fight a third to a half of the time.
- **"Running left and right when shot"**: the old bot's only answer to a hit was the sideways strafe (ELITE moved 64 %
  of a duel, all of it across the line). Now a hit on its health sends it to cover when cover is near (out of sight
  in a median 0.6 to 1.2 s), and in the open it stands and shoots back; strafing is left to close duels (12 % for
  REGULAR, 16 to 18 % for VETERAN and ELITE, in short bursts: `footwork.burst_chance` and `burst_s` per skill) and is
  gone beyond 20 m. In a team match, where there is cover, it is 0 to 1 % of fight time.
- **Fights take longer.** 1v1 duels in the open end three to four times less often than before for REGULAR, because
  both sides use cover, hold angles and search and no longer stand in the lane trading shots. Their gun hands are
  not slower (first shot to kill is unchanged or faster). If the playtest finds them too passive, raise
  `tactics.scores.stand` and `push`, or shorten `hold_angle_s` and `cover_wait_s`.
- **Losing track.** By the belief measure neither the old nor the new bot cheats: 6 s after a silent walk away it
  does not know where you are. The difference is what it does about it: the old bot stood where it was, the new one
  goes to look or searches, and finds you.
- **Cover needed a margin.** The first cover search accepted spots the threat saw past by a hair (a bot stopped half
  a metre off and stood in the open "in cover"): hit to out of sight was 12.7 s on Harbour Yard. A spot now has to be
  hidden with `cover_margin_m` to spare either side, a spot where the bot is seen or hit is struck off for that
  fight, and cover far away counts for less (`scores.cover_far`).

---

## 11. What is left

Built and under test, but only the user's playtest can judge the feel:

- **Voices.** Callouts show as text and play a placeholder blip. The audio session records `bots/spotted`,
  `bots/heard`, `bots/reloading`, `bots/hurt`, `bots/pushing`, `bots/flanking`, `bots/grenade`, `bots/throwing`,
  `bots/lost`, `bots/down`, `bots/healing` in `sounds.ron`; the client plays them as soon as they exist.
- **Tuning by play.** Every score, time and chance is in `bots.ron` (`tactics`, `squads`, `personalities`, each
  skill's `tactics`) and `machines.ron` (`fair`, `threat`, `pack`, `patrol_pause_s`).

Not built, or thin:

- **Looting** is a crouched pause at the end of a patrol leg: bots open no containers and pick nothing up.
- **Flanking is rare** (under 1 % of a team match): only the fireteam's flanker may choose it, and only while its
  target is out of sight. Pinning and supporting are the ordinary fight plans. Raising `scores.flank` is the first
  knob; a real pincer (the pinner suppressing on purpose while the flanker moves) is not built.
- **Throws** go to where the target was last seen, with no check for friends near the spot. The arena does not fly
  grenades, so their effect is untested there; bots run from a grenade that lies still within `dodge_m`, not yet from
  fire or gas on the ground beyond the existing "walk out of gas".
- **Out of ammunition** a bot stands in the fight with nothing to shoot. It should fall back or close in.
- **Doors and machinery.** The walk grid is built from the level's static brushes and loot containers, without
  doors (bots press F at a door they are stuck by) and without moving machinery, ziplines, the jetpack or drops
  over `nav.max_drop_m`. A map that needs those to get around is only partly walked.
- **Battle royale** bots use the fight plans only; the mode still walks them out of a fight (`royale/bots.rs`,
  another agent's file).
- **FRONTLINE** bots walk to the live post and hold it; nothing in the arena measures it.
- **Machines.** No machine navigation beyond what they had (straight walks with probing). `attack_bots` stays off:
  a bot's grenade on a machine makes it look at the blast and lose interest. The battery overload and the SKITTER's
  latch keep their earlier tells; only the sensor's strobe is new on screen.
- **Senses** are as the previous session left them (`BOT_HANDOVER.md`): darkness, suppressors and reload sounds are
  not modelled further.
- **Benches.** `ai/bench.rs` `bot_tick_cost` (a release build) still times the first footwork. The arena table prints
  the new brain's cost in a dev build, which is an upper bound.
- **The "Unlinked" NPC frame** is not built (as instructed).
