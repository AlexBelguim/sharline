# Frontline: a moving-front mode (proposal)

**Status: the tug of war is built in code (2026-12-07), waiting for its map.** The user picked it (DIRECTION_LOG 50);
ASSAULT is not built. "As built" below lists where the code differs from this proposal. The answers to the other open questions below are Claude's calls for now, as DIRECTION_LOG 50 lists them.
"FRONTLINE" is a working name. The map it is drawn for is `design/maps/harbour_front/LAYOUT.md` (Harbour Front, also a
placeholder name).

The user (2026-12-07): "the extend map could maybe be made for a seige like gamemode or how ever the starwars battlefront
gamemode is called where you capture a point then move on to the next and the battle field keeps moving".

Today the game has four modes (`vetf_sim::data::Mode`, sent as `MatchMode`): team deathmatch, free-for-all, the gun
range and the battle royale (`BATTLE_ROYALE.md`). Team deathmatch and free-for-all also have variants (STANDARD,
SKYSHOT, LAUNCHERS). No mode has an objective yet; the minimap already has a hook for them (`MinimapObjectives`).

## As built (2026-12-07)

Code: `vetf_sim::frontline` (rules, the front's state and its tick), `vetf_net::FrontlineState` (replicated on the match
entity), `val_etf::frontline` (`host.rs`: captures, spawns, the link; `hud.rs`: the front bar, the zone line, LINK WEAK,
banners, minimap posts). Data: `game/assets/data/frontline.ron`, `rules.ron` `frontline`, `maps_frontline.ron` (the mode
entry). Protocol 43 (`Mode::Frontline`, `FrontlineState`, `DeathCause::LinkLost`). `--host <map> --mode frontline`.

- **Needs its map.** The mode is offered only on a map with a chain in `frontline.ron` whose card lists `frontline`.
  Asked for on any other map, the host logs an error and plays team deathmatch. Harbour Front's spawn rects and active
  areas are **provisional** (from the layout's spawn table) until the map is built.
- **The clock** is `rules.ron` `frontline.time_limit_s` (900 s; the lobby's TIME LIMIT changes it), not `frontline.ron`.
- **Overtime, refined.** When the clock runs out, a team holding more posts wins at once unless the meter leans to the
  other team; then overtime runs (up to `overtime_max_s`). In overtime a capture wins; when it runs out, the side the
  meter leans to wins, and a meter at exactly 0 is a draw.
- **Contested always freezes** the meter, and a frame in spawn protection never counts (no `contested` or
  `protected_counts` switch). No `variant` and no `assault` block.
- **Scores:** kills give no team points. The team score boxes (the HUD, the ESC card, the scoreboard) show the posts each
  team holds; "POSTS HELD" stands where team deathmatch says FIRST TO.
- **Spawns:** eight points per team along each spawn rect's long side, facing the live post; a respawn takes a point
  away from the enemies, spread by a roll.
- **No kill-feed line per capture**: the banner only (3 s), and OVERTIME as a banner.
- **Not built yet:** the world marker over the live post, the active area's edge and the truck routes on the minimap,
  the death screen's spawn preview, and the "no spawn sees its zone" / walking-distance test (needs the map).
- **Bots** make for the live post in a straight line when they have no target and stop in the middle half of the zone.
  There is no pathfinding yet, so walls can stop them; the gangway onto the ship needs it.
- **Variants and streaks** work as in team deathmatch (FRONTLINE counts as a deathmatch for the gear budget, random
  agents, streaks and the intermission).

## What the user is probably thinking of

Three well-known modes fit "capture a point, then move on". Each is described here only to name the idea. Nothing is
copied from any of them.

| Mode | Shape | How the front moves | How it ends |
|---|---|---|---|
| **Star Wars Battlefront (2015): Supremacy** | Two equal teams, a line of five command posts. Each team holds its end of the line. | The fight is where the two teams' posts meet. Take the enemy's front post and the front moves toward them; lose yours and it moves back. **It moves both ways** (a tug of war). | One team takes every post, or the clock runs out and the team with more posts wins. |
| **Star Wars Battlefront II (2017): Galactic Assault** | Attackers against defenders, on a scripted story of phases (take a point, escort or stop a walker, break into a building). | **One way only**: each phase the attackers win opens the next, deeper in the defenders' ground. | The attackers finish the last phase, or the defenders hold one phase until its time runs out. |
| **Battlefield: Rush and Breakthrough** | Attackers against defenders, the map cut into sectors taken in order. Rush arms bomb stations; Breakthrough captures flags. | **One way only**: when a sector falls, the defenders fall back and the next sector opens. | The attackers take the last sector, or run out of tickets (a shared pool of respawns). |

The user's words ("seige like", "the battle field keeps moving") fit both families: a two-way tug of war (Supremacy)
and a one-way assault (Galactic Assault, Rush, Breakthrough). Their phrase "how ever the starwars battlefront gamemode
is called" most likely points to Supremacy or Galactic Assault.

## The recommendation: a tug of war over one live post

FRONTLINE is our own design. Two teams fight over a chain of five posts. **Only one post is live at a time, and it
starts neutral.** The team that captures it pushes the front one post toward the other team's end. The front moves
both ways. Push it through the enemy's last post and you win.

How it differs from all three: there is one contested post, not two; that post is neutral when it opens, so both teams
race for it; the playable area shrinks to the front (the active area); and the port's moving machinery passes through
the posts, changing their cover.

**Why a tug of war, not attack and defend:**
1. **Nobody is stuck on one side.** Every player attacks and defends in the same match. An assault makes one team wait
   for the other for a whole round.
2. **A fair start.** The match opens at P3, in the middle of Harbour Yard, which is mirrored about x = 52.5. For its
   first minutes it is the team deathmatch map everyone knows, with the same spawns.
3. **It suits small lobbies.** With one live post, ten players are always in one fight. In an assault, five attackers
   stall easily against five defenders on a 12 m ship deck.
4. **It ends on its own.** A team that keeps winning runs the chain. There are no tickets to tune.
5. **It is the closest match to the user's words.** "The battle field keeps moving" sounds like a front that can roll
   back, too.

**The cost:** Harbour Front's two ends are not alike (depots against a ship). That is balanced in data: spawn distances,
capture times per post, and each spawn's screen (see the layout's spawn table). It is the first thing to watch in
playtests. A front that keeps bouncing around the middle is the other risk; the catch-up numbers below are its knobs.

**The alternative, ASSAULT** (an attack/defend variant, one data switch away): the attackers start on the ship and push
inland, P5 to P1. Each post they take opens the next one and moves both teams' spawns. The attackers have a pool of
60 respawns, with 20 more for each post taken. The defenders have no pool, and 4 minutes per post. The attackers win by
taking P1; the defenders win when the pool runs out or a post's time runs out. Then the teams swap sides and play again,
and the faster attack wins. It is in the data file below so it can be tried, but it is not the recommendation.

## The match

**The chain.** On Harbour Front: P1 Depots (A's end), P2 Gate, P3 Yard, P4 Block, P5 Ship (B's end). Posts behind the
front belong to the side they are on. The live post is neutral when it opens.

**Capture.**
- **The zone** is a vertical cylinder, radius 6-7 m (per post), from the post's floor up to 4 m. Beams and stack tops
  above it do not count. A living frame counts once its spawn protection is over.
- **The meter** runs from -100 (B) to +100 (A) and starts at 0. Players of one team in the zone, with no living enemy
  in it, push the meter toward their side. One player takes **20 s** to go from 0 to full, two take **15 s**, and three or
  more take **12 s**. A team that finds the meter on the enemy's side drains it to 0 first, at the same rate.
- **Contested:** while both teams have a living frame in the zone, the meter freezes. Numbers do not matter, so you have
  to clear the zone.
- **Empty:** 5 s after the last player leaves, the meter falls back toward 0 at 4 points a second.
- **Captured** at ±100. The post goes to that team.

**The front moves.**
- On a capture, the front moves one post toward the losing team's end. The new live post shows at once but is
  **locked for 15 s**: nobody can capture it yet. That gives both teams time to move.
- Spawns move at once: each team spawns behind its side of the new live post (the layout's spawn table). The team the
  front moved toward spawns about 45 m from the new post, and the other team about 60-70 m away. That is the built-in
  catch-up: the team being pushed back gets there first.
- The **active area** follows the front: the live post's sector and its neighbours (the layout lists them). Outside
  it, the link weakens: "LINK WEAK: RETURN TO THE FRONT", then after 3 s, 25 damage a second (like the battle royale's
  circle; a new death cause, `LinkLost`, next to `Circle`). In the lore, the frames work through the colony's relay masts at the front, and the
  link fades away from them.
- Everyone in the zone when it is captured gets a full shield on every part and one magazine refilled.

**Winning.**
- **Take the enemy's last post** (P1 for B, P5 for A) and the match is won on the spot.
- **The clock: 15 minutes.** When it runs out, the team that has pushed the front onto the other side wins. If the
  front is at P3, or the trailing team is pushing the live meter its way, **overtime** runs: the next capture wins, for
  up to 3 minutes. After that, the side the meter is on wins, and exactly 0 is a draw.
- **No tickets** in the tug of war. Kills matter because they clear the zone. The scoreboard keeps kills, deaths and
  assists, plus captures and zone kills (kills on or in the live zone).

**Respawn.** 6 s (team deathmatch has 4 s), so a won fight in the zone lasts long enough to capture. Spawn protection is
1.5 s, as in team deathmatch. Spawns face the live post and are screened from it.

## How it fits the game's rules

- **No exact ammo counters.** FRONTLINE keeps magazines and the mag check, as team deathmatch does. The one allowed
  exception (DIRECTION_LOG 18) is offered the same way: MAG CHECK EXACT as a host match setting, off by default. The
  capture meter and the clock are the only exact numbers on the HUD.
- **Armor is halo cores** (DIRECTION_LOG 41). The loadout's armor tier sets the cores on HEAD, TORSO, ARMS and LEGS, as
  in team deathmatch. No halo shows above players (42). Players read a shield from its hit flash, and the SCAN stays
  off (45).
- **Gear, extraction-style: does it carry between phases?**
  - **Within a life, yes.** A front move resets nobody: your frame keeps its damage, its shield and what is left in its
    magazines and throwables.
  - **Across lives, no.** A death costs the frame and what it carried, as in the lore. The next life drops a fresh frame
    with the deathmatch loadout (`rules.ron` `deathmatch_loadout`: a gun and its parts, one armor tier, one ammo type,
    paid with points against a gear budget). The loadout can be changed on the death screen, as in team deathmatch.
  - **Catch-up in gear:** the team the front has been pushed toward gets +1 point of gear budget for each post it is
    behind the middle, up to +2. So a team defending its last post can afford better armor or ammo.
  - **No salvage in the first version.** Dead frames do not drop cores or magazines for others. That would be the
    extraction flavour (an open question).
- Every kill refills one magazine, as in team deathmatch. Streaks and their rewards work as in team deathmatch.
- **Throwables:** fewer than team deathmatch's test amounts (10 of each). The proposal is 2 smoke, 1 molotov, 1 knife,
  1 EMP and 1 gas a life; smoke is the tool for crossing to a post.

## HUD

- **The front bar** sits at the top centre, where team deathmatch shows its score: five pips in a chain, A's end on the
  left. Owned posts show in their team's colour (TEAM COLOURS). The live post is larger and has a ring that fills
  with the capturing team's colour, plus the post's name (THE GATE). The match clock sits under it, and OVERTIME
  replaces it in overtime.
- **In the zone:** a line under the crosshair: CAPTURING, CONTESTED, LOCKED 12 or LOSING.
- **In the world:** a marker over the live post with its name and distance in metres, riding the screen edge when it is
  off screen. Out of the active area: a red edge and the LINK WEAK line with its 3 s countdown.
- **Minimap and full map:** the posts through `MinimapObjectives`, the active area's edge, both spawn areas (as team
  deathmatch shows them), and on the full map the truck routes as dashed lines.
- **Banners:** "THE GATE TAKEN · FRONT MOVES", "LAST POST", "OVERTIME". The kill feed gets a line per capture.
- **The death screen** shows where you will spawn, and offers the loadout as in team deathmatch.
- **The lobby:** MODE FRONTLINE on maps whose card lists `frontline`, plus TIME LIMIT, MAG CHECK, BOTS and, if built,
  VARIANT (TUG OF WAR / ASSAULT).

## Bots

Bots go to the live post and fight on the ground, as in team deathmatch. Like everywhere else, they do not jet or
climb, so they stay off the beams. On Harbour Front they take the gangway onto the ship. They keep out of the truck
lanes when a truck's beacon is flashing.

## Netcode (high level)

- **A new mode:** `Mode::Frontline` in `vetf_sim::data` (the protocol's `MatchMode`), with a protocol version bump.
  `has_teams`, `has_lobby` and `scores_kills` are true for it. Every `match` on `Mode` gets an arm: rulesets, weapon
  slots, throwables, deathmatch rules. `rules.ron` gets a `frontline` entry with the shape team deathmatch's has
  (gear budget, respawn, players, kill refill, assists, throwables).
- **The host decides captures.** Each tick it counts the living players in the live zone, moves the meter, and decides
  captures, locks, the front and the end. It sends a small `FrontState` on the match entity: the live post, each post's
  owner, the meter, the lock and match clocks, and overtime. That is a few bytes, sent when it changes. Clients draw
  from it and predict none of it.
- **Spawns and the active area** are host-side, from `FrontState` and the map's data. Bounds damage works like the
  battle royale's circle.
- **The machinery** (trucks, gantries, STS spreaders, the yard crane) is a function of the tick, as the yard crane is
  today, so it sends nothing. Two things are new:
  1. **Pushing.** A mover that moves into a player has to move the player with it (along its travel, then sideways), in
     the shared simulation, so the client's prediction agrees with the host. Rollback already re-poses the movers at
     every replayed tick.
  2. **Shots against movers.** The host has to trace a shot against the movers as they were at the shooter's view
     tick, not at its own tick, or a truck at 6 m/s is off by about 0.6 m at 100 ms.
- **Players:** the netcode allows 10 today (`net.ron` `max_remote_clients: 9` plus the host). 8v8 needs 15 remote slots,
  and about 7 Mbit/s of host upload at 30 snapshots a second (14 at 60). See the open questions.

## Data: `game/assets/data/frontline.ron` (the proposal; the file now exists and differs as "As built" says)

```ron
// FRONTLINE (design/systems/FRONTLINE.md). Shared match rules (gear budget, respawn, players, kill refill,
// throwables) live in rules.ron `frontline`, as for the other modes. Positions are in the design frame, metres.
(
    variant: TugOfWar,                // TugOfWar | Assault
    time_limit_s: 900.0,
    overtime_max_s: 180.0,
    capture: (
        full_s: 20.0,                 // one player, from 0 to full
        rate_by_players: [1.0, 1.33, 1.67],  // 1, 2, 3+ players in the zone (20 s, 15 s, 12 s)
        contested: Freeze,            // Freeze | Majority
        decay_delay_s: 5.0,
        decay_per_s: 4.0,             // meter points a second back toward 0 (the meter runs -100..100)
        zone_height_m: 4.0,
        lock_s: 15.0,                 // a new live post cannot be captured for this long
        protected_counts: false,      // a frame in spawn protection does not count
    ),
    rewards: (capture_full_shield: true, capture_refill_mags: 1),
    catch_up: (gear_points_per_post: 1, max_gear_points: 2),
    active_area: (warn_s: 3.0, damage_per_s: 25.0),
    assault: (
        attacker_respawns: 60,
        respawns_per_post: 20,
        post_time_s: 240.0,
        swap_sides: true,
    ),
    maps: {
        "harbour_front": (
            start: 2,                 // index of the first live post (P3)
            posts: [
                (id: "depots", name: "THE DEPOTS", at: (52.5, -36.0, 0.0), radius: 7.0),
                (id: "gate", name: "THE GATE", at: (52.5, -6.0, 0.0), radius: 7.0),
                (id: "yard", name: "THE YARD", at: (52.5, 43.0, 0.0), radius: 6.0),
                (id: "block", name: "THE BLOCK", at: (121.0, 22.0, 0.0), radius: 6.0),
                (id: "ship", name: "THE SHIP", at: (175.0, 80.0, 12.7), radius: 7.0),
            ],
            // One entry per live post, in the posts' order: where each team spawns while that post is live (rects
            // x0, y0, x1, y1, floor z), the way spawns face, and the active area (a list of rects).
            fronts: [
                (a: [(5.0, -58.0, 100.0, -51.0, 0.0)], b: [(-12.0, -17.0, -2.0, -12.0, 0.0), (107.0, -17.0, 117.0, -12.0, 0.0)],
                 area: [(0.0, -60.0, 105.0, -18.0), (-15.0, -18.0, 120.0, 0.0)]),
                // ... P2 to P5 as in the layout's spawn table
            ],
        ),
    },
)
```

Each spawn rect holds eight points, as in Harbour Yard. A test checks that every spawn is inside its front's active
area, that no spawn can see its live zone, and that the walking distances keep the 45 m / 60-70 m rule within 10 m.

## What to watch in playtests

- Does the front move, or does it bounce at P3 or P4? If it bounces, the catch-up (spawn distances, gear points) is too
  strong. If one team runs the chain in five minutes, it is too weak.
- Are the 20 s / 15 s / 12 s captures and the 15 s lock right for 5v5?
- Is the ship a fair last post next to the depots?
- Does the active area feel like a fence? Do players hit LINK WEAK by accident?

## Open questions for the user

1. ~~**Which mode?**~~ **Decided: the tug of war** (DIRECTION_LOG 50). Questions 2-6 have Claude's answers for now (the
   recommended ones), until the user says otherwise.
2. **How many players?** Keep today's cap of 10 (5v5), or raise it to 16 (8v8) for this mode? 8v8 asks about 7 Mbit/s
   of upload from the host at 30 snapshots a second.
3. **Trucks:** push only (recommended), or can a moving truck hurt or kill a frame that stays in its way?
4. **Gear:** a fresh deathmatch loadout every life, with a catch-up point for the team being pushed (recommended)? Or
   more extraction-like, with dead frames dropping their halo cores and magazines for anyone to take?
5. **Leaving the front:** should the link weaken and hurt outside the active area (recommended), or can players roam the
   whole map?
6. **Match shape:** one 15-minute match from the middle (recommended), or two halves with the teams' ends swapped, so
   each team plays the ship end once?
