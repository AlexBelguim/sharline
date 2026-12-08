# Battle royale (a test mode for Landfall Valley)

DIRECTION_LOG 40 and 41. The user: "lets just make a battle royal mode to test the map out, palyers choose frame and
pistol ... a cirlce that closes that does dm outside the cirlce alot, maybe some spawn places it just spawn on the floor".
Every number is in `game/assets/data/battle_royale.ron`; the boxes and their odds are `loot_boxes.ron`'s `br_*`; the
loot spots are `br_landfall_loot.ron`. Code: `vetf_sim::royale` (rules, tested), `val_etf::royale` (the game).

## The match

- **Solo** (squads later). Last robot standing wins; nobody respawns once the match is live.
- **The lobby** (HOST GAME > Landfall Valley > Battle royale, or MODE in the lobby): MAX PLAYERS (up to 24), BOTS (the
  host keeps that many bots; they give their seats to players who join), CIRCLE SPEED (Slow ×1.35, Normal, Fast ×0.6),
  and MAG CHECK (EXACT is the one allowed exact counter, as in the deathmatches).
- **Loadout:** your frame and your pistol (the Loadout screen's SIDEARM; the FP-57 Wren if none), two magazines of
  standard rounds, no halo, no heals, no throwables. SCRAP CLAW drops with its claw only.
- **START:**
  1. **Pick (20 s):** the whole map fills the screen; click a landing spot (the last click counts). No click: a random
     open spot. Bots pick at once.
  2. **Drop (10 s + 1.4 s):** every pod falls at once from 650 m on a slant from the ship's side, cruises, brakes over
     the last 70 m with its thrusters, hits at 16 m/s with a puff of dust, and the hatch blows open toward the side
     the pod came from. Your camera chases your pod, then sits at its door.
  3. **Fight:** the frames step out. The circle runs (below).
  4. **Over:** once one robot stands (or none: a draw). The end board shows the winner, your place, kills and time
     survived, and the placings; after 12 s everyone is back in the lobby.
- **Landing rules:** open ground only: not water (the river's bed and riprap), not on or under a roof, not under a
  canopy, not on a slope over 22°, room for the pod (1.4 m round, 3.2 m high), and 14 m from every other pod. A pick
  that breaks a rule moves to the nearest spot that keeps them all (rings 4 m apart out to 120 m), else a random open
  spot. Players' picks are placed before the bots'.
- **Out:** the death screen (the recap as usual) says "OUT · #7 OF 16"; its button is SPECTATE: the camera follows
  the robots still standing (your killer first), left and right click switch. A player who joins during a match watches
  until the next one.
- **Placements:** a robot that falls takes the place after those still standing; robots that fall in the same tick
  share it.

## The circle

Six phases, about 14 minutes at Normal (840 s) plus the pick and the drop: about 15 minutes in all, **for a lobby that
fills the map**. A smaller lobby plays a smaller, shorter match:

- **The start circle fits the lobby** (`circle.fit`; DIRECTION_LOG 47: a few robots on the whole map hardly meet).
  Its radius is 140 m times the square root of the robots in the match (bots count), so each robot gets the same
  ground whatever the lobby: 2 robots 260 m (the least), 8 about 400 m, 16 560 m, 24 about 690 m; from 38 robots on it
  is the whole map (860 m).
- It sits around some of the loot, in **a different part of the map each match**, and shows on the pick screen. A
  pick outside it moves to its edge; whoever picks nothing lands at a random spot inside it; bots land near its loot.
- **The first phases that would not shrink it for real are left out** (a phase whose radius is 85 % of the start's or
  more), always keeping the last two. The phases keep their numbers and damage: 8 robots start at phase 2 (about
  10.5 minutes), 2 robots at phase 3 (about 8). The HUD then starts at "PHASE 2 / 6".
- `fit: None` puts the whole map back for every lobby.

| Phase | Wait | Shrink | Radius | Outside |
|---|---|---|---|---|
| start | | | the whole map (its centre to a corner + 10 m) | |
| 1 | 150 s | 60 s | 520 m | 5 /s |
| 2 | 100 s | 55 s | 330 m | 8 /s |
| 3 | 90 s | 50 s | 200 m | 12 /s |
| 4 | 80 s | 45 s | 110 m | 16 /s |
| 5 | 70 s | 40 s | 50 m | 20 /s |
| 6 | 60 s | 40 s | 0 m | 25 /s |

- While a phase waits, the next circle shows on the minimap and the full map (white); then the circle shrinks to it,
  centre and radius moving straight. Each next circle sits at random **wholly inside** the one before, its centre on
  the playable area and on open land (not the river) when a few dozen tries find one.
- **Outside, the damage bypasses the halo** (decided: the circle is a field that cooks the frame itself, so a halo
  neither soaks nor slows it; heals still buy time). It hits the torso, a vital zone, so it kills without breaking
  limbs, in pulses every 0.5 s. A death to it is "CIRCLE" in the kill feed; whoever hurt the robot recently assists.
- **Seen:** a banded see-through wall at the circle's edge, 700 m tall and fading up; a red edge on the screen while
  you stand outside, with "OUTSIDE THE CIRCLE · -8 HP/S · W 30 M" under the crosshair; the top of the HUD reads
  "CIRCLE CLOSES IN 1:20" or "CIRCLE CLOSING 0:35" over "7 / 16 LEFT · PHASE 2 / 6". The minimap and the full map
  tint outside the circle red and draw its edge.

## Rules of the fight

- **No bleeding** (DIRECTION_LOG 41: `rules.ron` `rulesets.br`); broken parts and the part-by-part heals stay.
- **Heals** are the four robot heals: REPAIR PATCH (`field_dressing`), SHIELD PATCH (`arc_patch`), REPAIR KIT
  (`trauma_kit`), SHIELD CELL (`halo_cell`). No SEALANT (gauze) in the battle royale's boxes.
- Kills count; no kill refill, no streak rewards: everything comes from loot.
- A dead robot's gear stays where it fell as its wreck (everything but the link pocket): what you take off others is
  the reward for fighting.

## Loot

- **Boxes** (`loot_boxes.ron` `br_*`, the inventory's ticket engine): SUPPLY CRATE, WEAPON CASE, MEDICAL BOX, AMMO
  BOX and the rare HIGH-TIER CASE, rolled when first opened (only whoever has a box open gets its contents); and two
  ground spots (loose items around the point: GROUND, and GROUND with a gun and its rounds). The BR tickets set the
  heals' rarity so they never roll Common (gauze, SEALANT), and keep HALO CORE stacks small (mostly 1-2 cores: the
  bigger halos come off other robots). The real odds per pull are listed at the top of
  `loot_boxes.ron`.
- **MAG EXTENDERS** (DIRECTION_LOG 53; `design/systems/BR_MAG_UPGRADE.md`): with no magazines, the one way to make a
  gun hold more. Some boxes and ground spots hold one (`battle_royale.ron` `extenders`); it fits onto a gun in the
  inventory like a part.
- **Where** (`battle_royale.ron` `loot`, written into `br_landfall_loot.ron` by `make_br_loot`): around each of the
  map's points of interest by kind (hot zone 41 each, sites 21, small places 10), and scattered on roads, in the
  woods and in the fields. A test checks that every spot still stands on open floor (not in a car, a bale or a
  fence) whenever the map changes.
- **Loot lies where someone would have put it** (`loot.placing`; DIRECTION_LOG 47: it was any open floor at random).
  The generator looks at every floor it finds (the ground, a building's ground floor and its upper floors; never a
  roof top or the top of a cabinet or a car) and at what stands there:
  - **Containers stand against something, their back to it**: indoors against a wall first, then upstairs, then
    outdoors against a wall, a car or a crate; in the open only where a place has nothing else.
  - **The prized containers** (HIGH-TIER CASE, WEAPON CASE) take the upper floors first, then the rooms: the best
    loot is the hardest to reach.
  - **Loose loot** lies under a roof first, then beside something, then in the open.
  - **The scatter** (road stops, the woods, the fields) stays outdoors, beside something: a car, a shelter, a bale, a
    trunk.
  - Spots keep 4 m apart; two under a roof may be 2.2 m apart (rooms are small).
  - On the map as it is (354 spots): of 162 containers, 86 stand indoors, 19 upstairs, 57 outdoors against
    something, none in the open; of 192 loose spots, 106 lie under a roof, 83 beside something, 3 in the open. The
    generator prints this, and per place.
- **Only the loot a match can reach is laid**: the spots inside the start circle and 40 m past it (below).

## Bots

Bots are easy enough to make move (DIRECTION_LOG 40: "if its is easy ... otherwise no bots"), so they are in:

- **The grid** (`vetf_sim::royale::nav`): the host builds a 3 m walkable grid of the open map at the start of a match on
  worker threads (cells: the first floor a few metres under the terrain's top, not too steep, not water, room for a
  body; links: a body-sized box swept between cells meets nothing). Bridges join the banks; walls, hedges, fences, cars
  and the river's clips cut links. A* with straightened paths; islands (roofs, closed yards) are known.
- **The legs** (`vetf_sim::royale::bot`): into the circle first (or the next one 35 s before the shrink); then 2-5 loot
  places, nearest first; then a wander about the middle of the circle. Stuck: a jump, then a step aside. In a fight
  they strafe at about 18 m, unless the circle calls.
- **The aim** is the test bot's (`bots.ron`).
- **Loot:** bots do not empty the players' boxes; at each loot place they take `battle_royale.ron` `bots.finds` (a gun
  from `bots.ron`, a halo tier's cores, heals). Their loadout changes, so their inventory is rebuilt from it: what they
  found is in their wreck when they fall.
- **Limits:** bots stay on the ground: they do not go inside buildings, climb, use ziplines or the jetpack.

## Netcode

Protocol 41 (after the inventory 38 and 40 and the scan 39): `Mode::Br`, `RoyaleState` (on the match: stage, clocks, the circle now and
next, robots left, winner), `RoyaleSeat` (per player: in the drop, landing, place, time survived), `LandingPick`
(client to host), `DeathCause::Circle`, `MatchSettings` circle_speed and bots, `MatchSetting::Bots`,
`LobbyAction::SetCircleSpeed`. Pods, the wall and the cameras are drawn by every client from these.

## Not in yet

- Squads.
- Bots inside buildings; bots looting the real boxes.
- Pods are scenery: nothing collides with them.
