# Range modes: drills, target bots, the range round, aim drills, the grenade yard (2026-10-13)

The user (DIRECTION_LOG 35): "strafing bots, just standing still bots, maybe choose how far they can spawn, a mode for
asualt riffel and a mode for snipers"; one mode "like the gun range in valo just randomly spanwing bots that are only
one shot kill with headshot and should have a scoreing board and how many bots are left in this round"; "the smaller
ranges can maybe have more aimlab like shooting experinces"; "a place to test the nades"; the scoreboard "can be a
hologram". Layout direction (2026-10-13): **one main range with smaller side ranges.** The main range hosts the lanes,
the distance and strafe drills, the AR and sniper modes and the range round; the side ranges host the aim drills.

Everything here is **map-agnostic**. A map lists its stations in data (`game/assets/data/range_stations.ron`, keyed
by map id); the drills, behaviours, bands, difficulties and scoring are in `game/assets/data/range_modes.ron`. The
Yard (`range`) has its stations now; the fjord range (DIRECTION_LOG 36: it replaces The Yard once it works) plugs in
its own with no code change: it lists its stations under its map id (or under `range` when it takes that id).

Code: the rules are engine-free in `vetf_sim::drill` (tested there); the host, the menu, the targets' look, the holo
boards and the HUD counter are `val_etf/src/range/`. The wire types are in `vetf_net` (protocol 36).

## 1. Stations

A **station** is a place on the map where one player runs a drill. Every station has:

| field | meaning |
|---|---|
| `id`, `name` | unique id within the map; the name on its board and menu ("LANE 3") |
| `kind` | `Lane`, `Arena`, `SideRange` or `GrenadeYard` (below) |
| `stand` | where the shooter stands: drill distances are measured from it |
| `facing_deg` | downrange, as a design yaw (0 = +x east, 90 = +y north) |
| `console` | the console's screen centre (the game draws the console there: section 4): about 0.85 m in front of `stand`, at bench height (1.0 m over the floor, or 0.22 m over a bench top) |
| `board` | the holo scoreboard: centre, the way its face looks, width and height; a few metres ahead of `stand` and over its eye (DIRECTION_LOG 37) |
| `area` | where its targets may appear (by kind, below) |
| `drills` | the drills it offers, the first is its default (empty: every drill of its kind) |

Positions are in the **design / Blender frame**: metres, x east, y north (downrange on The Yard), z up. The game turns
them into its own frame (`bevy = (x, z, -y)`), the same rule as the map builders and build mode. A target's feet go
on the floor the level has under the spot (a trace down), so stations work on terrain.

Kinds:

- **Lane**: a firing spot of its own with a narrow field (the fjord's sniper nest). `area: Field(min, max)` is a
  rectangle on the ground (design x/y) where its bots stand. Its bots appear at the picked distance band, measured
  from `stand` along `facing_deg`.
- **Arena**: a whole field, for the range round and the field drills. `area: Field(...)` again, larger.
- **The main range is ONE station** (DIRECTION_LOG 37, "the big range not each lane hast to be a range, it should just
  be one"): one `Arena` station for all the deck's bays, with one console and one board. Its owner shoots from any
  bay; the drill, distance, behaviour and difficulty are set once for the whole range.
- **Pads** (optional, either kind): `Field(min, max, pads: [(x, y, z), ...])` lists fixed spots such as pop-up pads,
  a platform or a tower top (design x, y, z: the pad's surface). With pads, bots appear **only** on the pads whose
  distance (from `stand` along `facing_deg`) is in the picked band, one pad at random each time; a bot stands on the
  pad's surface (traced down from just over the given height; the height itself if nothing is there) and strafes no
  further than `run.pad_room_m` (1 m) either side. A band with no pad in it is greyed. Without pads, bots appear
  anywhere on the rectangle. (Added 2026-10-13 for the fjord arena; files without `pads` read as before.)
- **SideRange**: a small range for the aim drills. `area: Wall(centre, width_m, height_m)` is a vertical rectangle
  facing the stand; the drills' orbs sit on it (gridshot cells, flicks) or move across it (tracking).
- **GrenadeYard**: `area: Yard(min, max, dummies)`. Inside the rectangle a player's throwables are topped up at once;
  `dummies` are the dummies' feet. No drills: its menu sets the dummies' armor and resets them.

## 2. Drills

| id | name | kind | where | what |
|---|---|---|---|---|
| `lane` | FREE LANE | Targets | Lane, Arena | One bot at a time at the picked distance and behaviour. Endless (or 10 / 20). Bots stay up until they go down. Real damage. |
| `ar` | ASSAULT RIFLE | Targets | Lane, Arena | 20 bots at NEAR / MID, mostly strafing, each up for the difficulty's time. Real damage against T2 armor. Hands you the AR-7 Mako. |
| `sniper` | SNIPER | Targets | Lane, Arena | 10 bots at FAR / LONG, standing, peeking or popping up, up longer. Real damage against T2 armor. Hands you the VK-50 Warden. |
| `round` | RANGE ROUND | Targets | Arena, Lane | The Valorant-style round: 30 bots (15 / 30 / 50) appear at random spots across the field, two at a time, each for the difficulty's time. **A headshot kills; body shots never do.** |
| `gridshot` | GRIDSHOT | Grid | SideRange | Three orbs live on a 5 x 3 grid; a hit orb is replaced in a free cell. 30 s (or 60 s). |
| `tracking` | TRACKING | Track | SideRange | One orb drifts across the wall on a smooth path; it takes 8 hits, then a new one appears. 30 s (or 60 s). |
| `flick` | MICROFLICK | Flick | SideRange | 30 small orbs, one at a time, anywhere on the wall, each up only briefly. |
| `reaction` | REACTION | Flick | SideRange | 15 (or 30) orbs, each after a random 0.8-2.5 s wait, near the wall's middle; hit it as fast as you can (AVG is the reaction time). |

**Kill rules** (`kill` in the data):
- `AnyHit`: any hit downs it (the orbs).
- `Headshot`: a head hit downs it at once; **body hits never do**. A body hit still counts as a hit (it lowers the
  headshot share and shows a white marker), and the bot stays up. This is the range round's rule.
- `Hits(n)`: n hits anywhere (the tracking orb).
- `Player`: it takes damage like a player wearing the picked armor tier (NONE, T1 to T4, the deathmatch tiers):
  the gun's own damage with falloff, zone and ammo, through the halo, against the normal zone health. It goes down
  when a player would die. This shows real times to kill.

**Behaviours** (Targets drills; numbers in the data):
- STANDING: stands still, facing the shooter.
- STRAFING: A-D strafes along the line across the shooter's view: legs of 0.8 to 3 m, accelerating and braking
  (a smoothstep), with short random pauses, never more than 3 m from its spot (and never out of the station's area).
- PEEKING: hides behind a hard-light cover panel, slides out past its edge, holds, slides back. Only the part past the
  edge can be hit.
- POP-UP: rises from the ground, holds, sinks back down and waits; it can only be hit while risen.
- MIXED: each bot rolls one of the drill's other behaviours.

**Distances** (Targets drills): a band, or a custom min-max. Bands: NEAR 8-16 m, MID 16-32 m, FAR 32-56 m (the fjord
arena's three pad rings), ARENA 8-56 m, LONG 56-150 m, EXTREME 150-300 m, TUNNEL 300-500 m (the fjord's tunnel lines),
WHOLE FIELD 8-500 m. CUSTOM steps 5 m (5-300 m). A bot's spot: a distance drawn uniformly over the part of the band
the station reaches, a sideways offset drawn across the station's area at that distance (or a pad in the band); a band
a station does not reach is greyed. Defaults: the free lane MID, the AR mode MID, the sniper mode EXTREME, the round
ARENA.

**Difficulty** (EASY / NORMAL / HARD): how long a bot or a flick orb stays up (`up_s`; a drill can stretch it with
`up_mult`), the motion speeds (strafe, peek, tracking), the gap before the next spawn, and the orb size.

## 3. A run

`Idle` → **START** → `Countdown` (3 s, on the board and the HUD) → `Running` → `Done` (results stay on the board)
→ START again, or **RESET** (back to idle, results cleared). **STOP** ends a run early: it counts as done, without
a best score.

- A Targets round of N: bots appear up to `at_once`, with the difficulty's gap after each goes; a bot that is up
  past its time **escapes** (counts against you). The run is done when all N have gone (down or escaped). An endless
  run (N = 0) only stops on STOP.
- Gridshot and tracking are timed; microflick and reaction are rounds of N orbs (reaction waits a random while
  before each).
- Every target downed refills one of the shooter's magazines (as a kill does in a match), so a long drill never runs
  dry. The owner walking 45 m from the station's mark for 6 s, or leaving the game, ends the run.

**Scores** (all in the data, per drill): points per kill, per headshot kill, per hit, per escape, a bonus for a kill
within a short time of the spawn, and an accuracy weight (final = points x (0.5 + 0.5 x accuracy) when on). The
board and the HUD show:

| shown | what |
|---|---|
| SCORE / BEST | this run / the best this session on this station's setup (drill, distance, behaviour, difficulty, armor) for this player |
| KILLS | downs, out of N in a round |
| BOTS LEFT | in a round: N minus the bots gone (down or escaped) |
| HS % | head hits / hits |
| ACC % | hits / shots fired during the run (a shotgun shot counts once) |
| TIME | the run's clock (a timed drill counts down) |
| AVG | the average time from a target's spawn to its down (reaction, for flicks) |

**No exact ammo anywhere:** the boards and the HUD count hits, kills and accuracy, never rounds. (The MAG CHECK
EXACT setting stays the only exception, and it is the HUD's, not the range's.)

## 4. Controls

- **The console** (DIRECTION_LOG 37, laid out like the user's reference, our own design): the game draws one at every
  station's `console` point, on every map. An angled screen sloping back from the shooter at bench height, in a dark
  frame with a cream hood and a teal strip, on the bench where there is one, else on a cream column with a dark foot
  (`range_modes.ron` `console`). Its screen shows the station's name and state, one big button (START, STOP for the
  owner, IN USE while someone else's run is on, RESET DUMMIES in the grenade yard), a finished run's numbers, its
  option rows with − and +, and ALL OPTIONS:
  - main range and nest: DRILL, DISTANCE, BEHAVIOUR, DIFFICULTY; a timed orb drill: DRILL, TIME, DIFFICULTY; a round
    of orbs: DRILL, ORBS, DIFFICULTY; the grenade yard: DUMMY ARMOR.
  - **Look at an item and press F** (within `interact.ron` reach): the item under the crosshair lights up, the HUD
    says what F does (`[F]  START`, `[F]  DISTANCE +`). An option stepped is the station's for everyone to see (the
    host sets it; not while a run is on).
  - F on ALL OPTIONS, or on the console anywhere off its items, opens the full station menu.
  - Look-dev renders (Blender, the same parts and sizes, a mock of the screen): `range_console/console_three_quarter.jpg`
    (on a bench and on its stand) and `range_console/console_shooter_view.jpg` (from the shooter's mark), made by
    `range_console/render_console.py`.
- The full menu: DRILL, DISTANCE (bands, or CUSTOM with MIN and MAX steppers), BEHAVIOUR, DIFFICULTY, ROUND size,
  ARMOR (Player-rule drills), the drill's gun (USE MAKO / USE WARDEN, on by default), then **START**, **STOP**,
  **RESET**. Mouse only; Esc closes it. The mouse wheel never switches weapons (DIRECTION_LOG, DESIGN_DELTAS 80).
- The grenade yard's menu: DUMMY ARMOR, RESET DUMMIES. Throwables refill on their own inside the yard.
- A drill's gun is put on at once, as the range's loadout is (DESIGN_DELTAS 80: the deathmatch picks, applied at
  once): the player's own loadout with that gun on its default parts.

## 5. Multiplayer

Host and join, as always. **The host is authoritative** over every station's state, its targets, their spawns, hits
and scores.

- Each station runs **one player's drill at a time**: whoever started it owns it. **No queue** (the simplest rule
  that fits, chosen for the one main range): while a run counts down or runs nobody else can start it or change its
  options; its console says IN USE with the owner's name and clock; once it is done (or stopped, or its owner leaves
  or walks off) anyone can set it up and start it. Several stations run at once. A player runs one station at a time
  (starting another stops the first). Only the owner (or the host) can stop or reset a running station.
- **Only the owner can hit their drill's targets**; everyone else's bullets pass through them (so nobody can steal
  or spoil a score). The grenade yard's dummies are everyone's.
- Everyone sees every target move and the holo boards update: others watch.
- On the wire (protocol 37): `RangeStation` (one replicated entity per station: the setup, phase, clock and scores),
  `DrillTarget` (one per target: its id, its station, its owner, its spawn tick and motion, its state; a dummy's
  readout) and `StationRequest` (client to host: START with a setup, CONFIGURE a setup from the console, STOP,
  RESET, the yard's armor and reset). Targets move on a deterministic
  curve from their spawn tick and seed, so every client poses them itself: nothing streams positions. A shot at a
  target is an ordinary shot claim; the host poses the target at the claim's view tick and checks it with the same
  rewind rules as a player.

## 6. The holo scoreboards

At each station's `board`, a few metres ahead of the mark and over its eye (DIRECTION_LOG 37: "the holo should be
closer"): a hologram panel, teal emissive text on a dark glass, with faint scanlines and a slight flicker (calmer
while a run is live). **Much simpler** ("the point halo much simpler"): **SCORE** and **REMAINING** (TIME in a timed
or endless drill, START IN during the countdown) as two big numbers, the drill's name and phase (READY, GET READY,
DONE) over them, the best score small under them. Nothing else. The detailed numbers (kills, HS %, ACC %, AVG) are
on the console's screen when a run is done, and on the HUD's **results card** (top centre, for 5 s after a run). A
small **HUD counter** shows the live numbers to the owner while their run counts down or runs. The fjord arena keeps
its board on the scoreboard frame over its backstop.

## 7. The grenade yard

Dummies stand on the yard's spots, wearing the picked armor (default T2). Every throwable works on them through the
same rules as on players: a frag's blast, a molotov's fire, corrosive gas, a thrown knife, the EMP's stun, and bullets.
Each dummy shows, above it, what the last few hits did (`-42 SH`, `-31 HP`, the source) and its state: IN SMOKE when
its chest is in a smoke cloud, BURNING, IN GAS, STUNNED, DOWN. A downed dummy stands again after a few seconds. The
throw line (`render/throw_line.rs`) works there as everywhere.

## 8. Data

`game/assets/data/range_modes.ron`: `bands`, `custom` (the custom band's steps), `behaviours`, `difficulties`,
`drills` (kind, where, rounds or times, at once, kill rule, armor, bands, behaviours, escape and `up_mult`, gun, orb
size, grid, tracking speed, `delay_s` and `wall_share` for the reaction drill, scoring), `run` (`countdown_s`, `down_s`,
`abandon_m` / `abandon_s`, `max_targets`, `spawn_margin_m`, `pad_room_m`, `kill_refill_mags`: every target downed
refills a magazine, as a kill does in a match), `yard` (the refill kit, the dummies' default armor, their reset time,
the readout's lines and placement, the smoke / gas test height), `board` (texture pixels, colours, glass, scanlines,
flicker, glow, draw distance) and `hud` (its place, how long results stay). Read from disk at start-up (so it can be
tuned without a rebuild), else the built-in copy.

`game/assets/data/range_stations.ron`: `maps: { "<map id>": (stations: [...]) }`, as in section 1.

## 9. The fjord range's stations (and The Yard's)

The fjord range (`fjord_range`, written by `design/maps/range/diagrams/make_fjord_stations.py`, 2026-10-13 after the
first playtest):

| station | kind | where |
|---|---|---|
| MAIN RANGE | Arena | ONE station for the deck's 8 bays and the field (8-298 m, so no TUNNEL from the deck); its console on bay 5's bench, its board 7 m ahead over the lanes |
| SNIPER NEST | Lane | one mark on the deck roof between the old rest spots; its pads over the field (60-300 m) and in the tunnel (310-500 m) |
| THE ARENA | Arena | its stand; the 24 pop-up pads; its board the scoreboard frame over the backstop |
| GRIDSHOT / FLICK / TRACKING / REACTION A-B | SideRange | the four indoor rooms' booths; consoles in front of the pads, boards 4 m ahead |
| RECOIL 1-2 | SideRange | the Recoil Lab's bays; consoles on the benches |
| GRENADE YARD | GrenadeYard | the throw deck; its console in front of the middle throw spot |

The Yard (`range`, no longer in HOST GAME) keeps its old stations below.

| station | kind | where |
|---|---|---|
| LANE 1-8 | Lane | the Range Deck's eight bays; console at each bay's monitor (bay centre +1.35, -1.0); bots on the field within 3.5 m of the bay's line, 8-300 m; board floating over the lane at 8 m |
| THE FIELD | Arena | console in the Range Control alcove between bay 8 and the Recoil Lab; bots anywhere on the field, 10-300 m; a large board floating over the field at 30 m |
| AIM A1 ... AIM D2 | SideRange | the Aim Lab's eight booths (pads, consoles as built); the wall: the reaction panel, the precision bay in front of its first rail, the tracking band, the gridshot backing wall; boards over each booth's targets |
| RECOIL 1-2 | SideRange | the Recoil Lab's two bays (the spare bays), a wall at 15 m |
| GRENADE YARD | GrenadeYard | new: open ground north of the movement course (design x 46-90, y 26-66): a throwing pad, a console and a resupply crate, a corner and a low wall, seven dummies |

The fjord range (DIRECTION_LOG 36) defines its own in the same file, with no code change:

- the 300 m field's lanes (`Lane`), and a sniper nest (a `Lane` or `Arena` whose `stand` and `console` are in the
  nest; the SNIPER drill's TUNNEL band reaches the tunnel's 400 and 500 m lines when the station's field or pads go
  that far);
- the 46 x 60 m random-spawn arena (`Arena` with `pads`: the 24 pop-up pads at 8-16, 16-32 and 32-56 m, the platform
  and the tower, each pad's surface height; the board over the backstop);
- the 4 indoor side-range rooms, 2 booths each (8 `SideRange` stations, each with its booth's wall; the rooms'
  drills: GRIDSHOT, MICROFLICK, TRACKING, REACTION, the room's own first in its `drills`);
- the grenade yard (`GrenadeYard`: one console; `min` / `max` covering the 5 throw spots, the kill house, the lob wall
  and the blast pit, where throwables refill; `dummies` placed in and around them).

## 10. Not yet

- The consoles have no collision (a player can walk through one); they are drawn by the game, not part of the map.

- Bests last for the session on the host (not saved to the profile).
- No sounds of their own (targets use the hit and kill cues).
- The cover panels and targets are hard-light primitives drawn by the game (no art yet); an art pass can replace them.
