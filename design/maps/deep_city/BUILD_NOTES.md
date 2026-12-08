# LANTERN REEF: build notes

The build of LANTERN REEF (MAP_ID `lantern_reef`; old name TIDEGLASS) from MAP.md, plan.png and section.png, following
`design/maps/BUILD_BRIEF.md`. Running notes first, the final report at the end.

## Files

- Simulation: `game/crates/vetf_sim/src/maps/new_maps/lantern_reef.rs` and `lantern_reef/` (`layout`, `geom`, `data`,
  `city`, `seabed`, `movers`, `breach`, `water`, `raid`, `tests`).
- Data: `game/assets/data/new_maps/lantern_reef.ron` (every gameplay number); `game/assets/maps/lantern_reef/loot.ron`
  (the container and loose-loot spots, LOOT_SPAWNS.md format).
- Art: `game/crates/val_etf/src/new_maps/lantern_reef/` (`mod.rs`, `kit.rs`).
- Pictures: `art/mocks/maps/lantern_reef/`.

## Step 1: layout and collision

How it is built: the map is round where Harbour Yard is square, so every brush is a general convex prism (a convex
footprint between a bottom and a top plane, either sloped), with the bounding box's six planes as bevels for the swept
box trace (`geom.rs`). A `Kit` records every brush with its role and district, and the art draws exactly those prisms.

- **Domes** are "lanterns": stepped tiers of upright pressure-glass panels, each with a glass roof ring, the last tier a
  cap (the Commons: 5 tiers to z 30; the Greenhouse: 4 to z 22; nodes and bubbles: 2). Pressure glass is drawn see-through
  and stops bullets like heavy steel (MAP.md: see but don't shoot).
- **Tubes** (spokes 6 m wide, galleries 5 m, links 4 m) run on stilts at floor z 4; their ends cut doors in the domes'
  glass and the buildings' walls.
- **The Commons**: the pond (water 3.8, wading) with the island and the Glass Lift's pit, four bridges, the Arcade
  (24 shops with doors, 8 passages), the solid promenade at z 12 with four stairs and a railing, two ziplines from the
  promenade to the island, four wet porches from the sand up through the plinth (a pool at the floor, under the glass).
- **The Undercroft** is buried (a build change: its roof is the sand, so the seabed runs over it): the Ballast Ring
  (40 segments, floor -4.5), the Pump Hall (floor -6.5, ramps down from the ring), four sea-gate passages ramping up to
  the sand, and a stair from each junction node (down through the node's plinth, a hood over the open part, then along
  the ring).
- **The Greenhouse**: the west aisle's partition (two seal doors: a breach site), six carousel racks (posts; the trays are
  movers), the gantry at z 14, a grow-bed terrace (mantle steps) toward its cross-link.
- **Buildings**: the Wet Dock (moon pool and well, the sub channel out under the south wall, the exit ramp, mezzanine,
  workshop counter, cargo pods), the Dry Dock (flooded to 15, the pump room dry at z 8 with a stair up from the hangar
  link, the Pelican on cradles, a sea door), the Archive (floor 6, the vault down to the seabed with a bridge and two
  stairs, ramps up from both tube doors, a wet porch from the west), the Ventworks (turbines, catwalk ring at z 10 and
  stair, two wet porches), the Capsule Bay.
- **The seabed**: sand, the reef's slope to the plateau at z 8 in the north, bommies, vent pillars, pen anchors, the Pipe
  Road (pipe, saddles, valves), the wreck (stern block, open hold, bow), the two snorkel bells (air pocket on a platform),
  bounds clips (x 0-578, y 0-480) and a ceiling clip at z 31 (open over the lift's shaft).
- **Spawns**: TDM team A in the north insertion zones (S1-S3), team B in the south (S4-S6), four a zone (12 a side).
- **Extraction features as data** (`lantern_reef.ron` `raid`): insertions, extracts X1-X6 with kinds, UNDERTOW's lairs
  and patrol, machine groups E1-E9; the container spots in `loot.ron`.

Build changes from the plan (all in `layout.rs`'s header too): B1 moved 2 m south to (420, 298); the Gallery node at
(392, 410); the Ventworks reach south to y 85 (the Pipe Gallery runs straight); the pump room floor at z 8 (MAP.md 12);
the reef's plateau at z 8 inside the bounds (18 at the crest is scenery past the clip); the ring buried; the Mule's hull
widened north to the quay (a 0.4 m gap, no jump).

### Layout in data (the 2026-12-08 step): skipped for now

The layout is built and its tests pass, so this map skips the move of its layout into `lantern_reef.ron` for now
(the step allows that for a map whose layout is near final). LANTERN REEF is not a list of placed pieces: about 40
numbers in `layout.rs` (the domes' rings and tiers, the tubes' ends, the ring's radii, the building boxes) generate
some 1,400 prisms (rings of glass panels, cuts for every door, wedges between the ring and the sand), and most numbers
feed others (a tube's door is cut where its line meets a dome's ring). A flat `Placements`-style list would be the
generator's output, not something to tune by hand. What would move first if it is still wanted: the building boxes,
the dome centres and radii, the stair and ramp spans, and the spawn zones, as named entries in the RON read through
`ReefData` (which is embedded and cached today: a live reload also needs `ReefData::get` and the built level to re-read
the file, and the level's `OnceLock` to be rebuilt). The gameplay numbers (flood, lift, Mule, carousels, breach,
water) are already in `lantern_reef.ron`.

## Step 2: art (ink-and-cel)

`val_etf/src/new_maps/lantern_reef/`: `draws_own_art(name)` is `name == MAP_ID`, so the collision boxes are not drawn.

- **The kit is the collision**: the sim's `Kit` records every static brush as a `Piece` (role, district, prism) and
  `kit::prism` draws exactly that prism (top, sides, the bottom unless it sits on the sand; a wedge's thin edge gets no
  side). Paint by role and district (`kit::paint`): pressure glass `GlassClear` (see-through), the Commons' plinth and
  promenade `QuayCap`, the Archive cream, the Ventworks and Dry Dock cladding, the Undercroft plinth-grey, the wreck
  hull-red, the Mule hull-blue, the Pelican and capsules ship-white, seals, valves, cradles and bells crane-yellow.
- **Props** (no collision, kept clear of the city's buildings, tubes and the wreck): kelp forests dense in the west
  strip and thin elsewhere, coral heads on the reef's plateau and round each bommie.
- **Beyond the bounds** (`kit::beyond`, no shadows): the sand running on past the clips, the drop-off, the reef's crest
  to 18 m in the north, far rock stacks, and the sea's surface overhead as a big down-facing water plane.
- **Movers** are drawn once each (in a pose where they are out) and moved every frame to the sim's pure pose at the
  match's tick (`movers::pieces_at`); a stowed piece is hidden.
- The sea's tint, fog bands and caustics are the lighting profile's (request 1).

## Step 3: the breach (M13, DL 52)

`breach.rs`, all its numbers in `lantern_reef.ron` `breach`. A `Schedule` is the whole breach as a pure function of time:
the site and the warning's start, what triggered it (`Scripted` from the raid seed: a site and a time in 9:00-15:00;
`Player` when a weak panel's damage reaches `panel_hp`, explosives counting double, `PanelDamage`; `Campaign`), and when
the patch went on. From it: the phase (quiet, warning 10 s, filling 20 s to chest height 1.4 m, flooded, draining 40 s,
drained), the street's water line, the seal doors (shut 25 s after the burst over 1.5 s, open again when drained, or
90 s after shutting if nobody patches it: Claude's call, one number), the hole (open from the burst to the patch), the
jet (pushes 9 m/s along the street for 1.5 s, 9 m long, 1.6 m either side), the eel wave (PvP 3 at once; PvE 4-6 in
two pulses 20 s apart) with spawn points outside the hole and in the street, the patch spot and the salvage locker
(pops when drained), the patch rig's spawn in the Wet Dock's workshop corner. The three sites are geometry the city
leaves room for: `pipe_road` (the Pipe Gallery), `greenhouse_west` (the aisle behind the partition), `bubbles_lane`
(B1 to B3). The seals and weak panels are movers posed from the schedule; the street is a water cell whose line comes
from it. Players cannot work the seals (DL 52): they are scripted movers, not doors.

## The fill pass (2026-12-08: "the map must not feel empty")

**As data, in the builder's format.** `lantern_reef.ron` `pieces` holds the fill as builder blockout pieces (DL 55:
exactly `id`, `shape`, `position`, `dimensions_m`, `yaw_deg`, `steps`, `sides`, `paint` from the builder palette,
`collides`; stable `lr`-prefixed-by-place ids such as `cm_shop01_counter`, `vw_pump_0`, `sb_rock_12`). `fill.rs` turns
each piece into the same prisms the builder draws (box/wall, ramp rising along local +X, stairs as one solid a step,
cylinder as an upright ellipse prism, wedge as two halves) and adds them to the `Kit` (district `Fill`, role `Fill`):
one brush each unless `collides: false`, and one piece of art each, painted from the builder paint
(`kit::builder_paint`: wood, white, dark, sage, coral, accent... to the nearest shared paint). Moving them into the
builder's layer later is a copy into `placements.proposal.ron` (not written: the coordinator said not yet). The
generator scripts are kept in my scratch folder (`gen_fill.py`, `gen_outer.py`), but the RON is the source now. The
user's builder layer (`placements.ron`) is never written; the fill loads with the map without anyone accepting it.

What was filled (183 pieces, 49 more loot spots):

- **The Commons**: a counter and a back shelf in each of the Arcade's 24 shops; four kiosks and eight low terrace walls
  round the park; eight trees (trunk and crown); the café's tables south-west of the pond. Loot: the Exchange (secure
  cases), the clinic (medical), the security shop (a weapon case), loose ground loot in the park.
- **The tubes**: cargo crates staggered along the S, N, E and W spokes, the Pipe Gallery, the hangar link and the Reef
  Gallery, so no straight run inside is longer than about 20 m without something to duck behind.
- **The Undercroft**: crates against the Ballast Ring's outer wall at seven angles, clear of the node stairs' feet,
  the sea gates and the Pump Hall's ramps; ring loot (group `lr_ring`, 2-4 of 6); the Pump
  Hall's safe.
- **The Wet Dock**: cargo on the quay (three stacks). **The Archive**: six reading benches, record shelves in the
  west and east wings, two display cases, a reading table; the security desk's cases and the lab's medical case.
  **The seed vault** (the pit under the Archive): twelve seed racks in three rows either side of the aisle under the
  bridge, four cold chests along the north wall. **The Dry Dock's floor**: six crate stacks along the walls, gas
  bottles, two parts racks, a bench, a stack of hull plates (the Pelican on its cradles in the middle). **The Ventworks**: two pump housings, two pipe runs, three membrane racks, a crate,
  ground loot and an ammo spot. **The bubbles**: homes in each (kitchen island, sofa, bed, a partition; the Snug's bar in
  B1; placed clear of the doors, the stairs and the loot), a medical spot in B1, the penthouse safe in B6.
- **The seabed**: 37 rocks (dark cylinders, 1-3 m) spread over the open sand between the insertions and the city so
  no main route crosses more than about 25 m of open sand, four cargo boxes; drift pods (group `lr_drift_pods`,
  4-7 of 10) and eight loose ground spots; the wreck's hold: pods, cases and ground loot.
- **The outer field** (the second fill pass, after the coordinator's "a small cluster in a huge empty sand field"):
  376 more pieces on a jittered 24 m grid over the whole seabed, each cell one of: a rock outcrop (two or three
  boulders, 1.3-3 m), a coral head and a little one, one or two dropped cargo pods, a pipe run on saddles (10-16 m),
  or a dune (a walkable 10 degree sand ridge, 0.9 m); and four small outposts (a sheet-metal hut 6 x 5 m with a door,
  a roof, a bench and a crate, a loose loot spot inside): Kelpwatch (128, 30), Beacon (395, 28), Shelf (470, 170) and
  Drift (560, 200). Kept clear (by `gen_outer.py` against the dumped pieces): 4 m round every city piece, the
  Commons to r 96, the spawn zones by 5 m, the loot spots, extracts, machine groups and lairs, the route graph's links
  and the tests' straight walks by 3.5 m, SKATE's lanes, the Commons' wet porches' diagonals, the sub channel. Every
  route between the insertion zones and the city now has cover about every 20-30 m.
- **Extracts and spawns** were already wired (`raid` in the RON, the level's spawns); the reachability test now walks
  them.

Still empty (next pass): the Greenhouse's seed shed; the Wet Dock's control room;
the movers M3 (crane), M6 (vault door), M7 (purge), M10 (drain), M12 (capsules); the Crown Walk's dressing; the vent
lifts; curtains; the wreck's interior below the hold.

**Tests for the fill** (`fill.rs`, `tests.rs`): every piece is a valid builder piece (unique id, a palette paint, no
tilt, solid prisms); a ramp rises along local +X as the builder's does; every loot spot stands on a walkable floor and
inside nothing (`every_loot_spot_is_on_a_floor_and_inside_nothing`); and `every_extract_can_be_reached_from_every_spawn`
walks a 70-waypoint route graph with the real controller (turning toward the next waypoint every tick, never inside
anything, the feet at the waypoint's height), then checks that every spawn zone reaches every extract (falls one way;
X1 and X2 count at their doors, the lift's car and the Mule being movers; the bells at their doorways, the air
pocket's platform needs a jump).

## Art polish (2026-12-08, the coordinator's picture feedback)

- **Under water**: a `lantern_reef` profile in `lighting.ron` (the coordinator asked for the tint and fog; it is a new
  entry, nothing else in the file changed): an aqua-white sun high overhead, a blue-green sky light, cool fills, and
  the fog as the water, aqua (0.27, 0.70, 0.76), from 15 m to 110 m (the map doc's 75 m stretched so the reef wall
  shows as a silhouette). Overview shots (bird, `plan`, `plan_city`) have no fog; the eye-height shots keep it.
- **Caustics** on the sand: the sea's water material (`harbour_water.wgsl`'s moving Voronoi cell lines) as a thin
  aqua veil over every sand and reef top, 5 cm up (`mod.rs` `caustic_light`): an aqua tint and bright drifting lines.
- **Seabed relief and life**: kelp stands of 6-14 strands every 30 m or so over the whole field (the west strip stays
  a forest); dunes and rock outcrops in the outer field (above); a **reef wall** of ragged rock stacks 26-44 m tall
  behind the crest in the north and past the kelp in the west, coral on their tops. No trench yet: the drop-off east of
  the bounds is the deep edge.
- **Coral** with real shapes (`kit::coral`): staghorn (forking branches), brain (a low dome), table (a plate on a
  stalk), tube sponges; on the plateau, round the bommies and on the reef wall (they were pastel cones).
- **The snorkel bells** dressed (`kit::bells`): a stepped brass dome cap, dark bands, lit portholes, a snorkel pipe up
  to a yellow and red float near the surface, guy lines to three anchor blocks (the yellow 12-sided block read as a
  placeholder).
- **Pressure glass frames** (`kit::glass_frame`): a dark mullion at each panel's ends, a rib every 4 m along long
  panels and a rail along the top, so the domes and tubes read as structures, not as nothing.
- **Room lights** (`mod.rs` `ROOM_LIGHTS`, point lights without shadows), each interior its own key: a warm
  Greenhouse, a cold-white seed vault, a sodium-orange Dry Dock and pump room, a cream Archive, a sea-white Wet Dock
  with a warm workshop, a green-white Ventworks, white in the Capsule Bay and the nodes, amber emergency lamps round
  the Ballast Ring and in the Pump Hall, warm lamps in the bubble homes.
- **Dry air inside** (`mod.rs` `dry_air`): while the view camera is in air (over the water line where it is, from the
  sim's own water cells: a dome, a tube, a building, a bell's pocket), the water's fog moves out to 70-260 m and the
  sky light turns neutral, easing over a third of a second. A breached street, the flooded Dry Dock below its water
  line and the Undercroft while flooded stay teal, so the breach states stay distinct; the sea through the glass keeps
  its tint (it is past the fog's new start). It runs in `PostUpdate` before the interior systems; no `interiors.ron`
  volumes (the domes are round and the tubes run at angles; the water cells already know where the air is).
- **No hard edge to the map**: past the west and south bounds the seabed falls away (a darkening sand slope 35 m
  long to 5 m down, a rock slope to 14 m down, then the deep floor, dark blue), the east drops off its lip to 80 m,
  and a ring of kelp and boulders runs over the west, south and east bounds and down the slopes; the reef wall's
  stacks stand on the deep floor.
- **POI cameras** (`capture/lantern_reef.ron` `poi_*`): each eye 1.7 m over an open floor, looking down the room's
  long axis at its main feature; `plan` (whole map) and `plan_city` ortho overviews.

## SKATE, the aquatic drone (DIRECTION_LOG 58): the hooks

SKATE is built with this map; its code is a separate job. The map's side is data, in `lantern_reef.ron` `raid.skate`
(read as `ReefData::get().raid.skate`, structs `Skate`, `SkateLane`, `SkateSpawn` in `data.rs`):

- `glide_m` 1.0 (its height over the ground), `speed_mps` 4.0, `on_breach` 2.
- **Lanes** (design points, z its height there, `loops` closes them): `kelp_west` (group E7), `pipe_road_south` (E8,
  between the Pipe Gallery and the Pipe Road's pipe), `wreck_shelf` (E9, west of the Kittiwake), `south_sand` (a roam
  over the south insertion's sand), and one round each breach hole, outside the glass at the hole's height:
  `breach_pipe_road`, `breach_greenhouse_west`, `breach_bubbles_lane`.
- **Spawns** (13), each naming its lane: two for each group lane, one for the south sand, two out on the sand beyond
  each breach lane (they come in at the burst).
- Test `skate_lanes_and_spawns_are_in_open_water`: every lane leg (sampled each metre) and every spawn has room for
  a 1.6 x 0.6 m drone with ground within 6 m under it; every SKATE group (E7-E9) and every breach site has a lane.

What the machine needs (for its job):

- **SKATE** glides low (about 1 m over the sand), follows its lane, leaves it to chase a frame it sees, returns to it.
  It is a sea creature: water does not slow or short it, and it does not walk, so the frame's water rules do not
  apply to it. It should avoid the glass (lanes stay outside the domes and tubes) and may pass over low cover.
- At a breach's burst (`breach::Schedule`), `on_breach` SKATEs start from that site's lane spawns and fly its lane
  (round the hole, outside), alongside the LAMPREY wave inside.
- **The frames** on this map (players and land machines): on the seabed they walk with floaty jumps (gravity x 0.4,
  terminal 5 m/s, no fall damage) and no jetpack, slide off, speed x 0.6 (`water.deep` in the RON; request 2 below
  wires it into movement). DL 58 also says **deep water shorts a frame**: `water.deep.deep_shorts_hp_per_s` is the
  number, but it is **0 on this map for now**, since the whole outside is deep water and the map doc has frames walk
  it freely; a non-zero rate would make every seabed route a damage zone. The coordinator or the user should say
  whether the short applies here (and at what rate), or only on maps where deep water is a hazard.

## State at hand-back (2026-12-08)

- **Tests**: `cargo test -p vetf_sim --lib new_maps::lantern_reef`: 30 passed (the walks, the reachability graph, the
  loot floors, SKATE's lanes, water, breach, movers, the fill's builder pieces). `cargo test -p val_etf --lib
  new_maps::lantern_reef`: 3 passed (`every_mover_is_drawn`, `triangle_budget`, `no_faces_flicker`), 1 ignored (the
  preview export). `cargo build -p val_etf --features dev-reload`: clean, no warnings from this map's files.
- **Pictures** (capture mode only, `art/mocks/maps/lantern_reef/capture/`): 33 shots, `contact.png` (all) and
  `contact_poi.png` (the 18 POI shots at eye height); `pipe_gallery_sealed` / `pipe_gallery_breached` show the breach
  states; `plan`, `plan_city`, `bird`, `bird_city` without fog.
- **Weak spots**: `poi_wreck` reads as hull slabs (the Kittiwake is still blocky); the Dry Dock is flooded to its
  water line (z 15) by design, so `poi_dry_dock` is teal under water (its pump room is dry); the room lights' colours
  are subtle at the default exposure; no trench; the outer edge reads as a ring and a slope but is still square from
  the bird view.
- **Not committed**: the coordinator asked for a commit at each loadable step, but this job's brief says never to
  commit, stage or `git add` (the user decides). Everything is left as working-tree changes.
- **builder_check**: not run; the map has no builder layer file (its fill is in `lantern_reef.ron`), and
  `placements.ron` / `placements.proposal.ron` were not written.
- **Outside my files**: one new `lantern_reef` entry in `game/assets/data/lighting.ron` (asked for by the coordinator);
  a duplicate `plan` shot line in `capture/lantern_reef.ron` (added by someone else) was removed.

## Requests for the coordinator

Things this map needs outside its own files:

1. ~~**Lighting profile**~~: done, by this map's session at the coordinator's request (a new `lantern_reef` entry
   in `lighting.ron`, see Art polish). Still open: MAP.md 9's banded fog (20, 45, 75 m) needs a fog with bands; the
   profile uses one linear fog from 15 m to 110 m.
2. **Water in movement** (`movement` / `client` / `server`): each tick, read
   `lantern_reef::water::effect_at(design feet, seconds into the raid, breach::schedule().as_ref())` for players on this
   map and apply it: `Effect::apply(mods)` (speed, no jetpack), plus `gravity_mult` (0.4 under water: floaty jumps),
   `terminal_mps` (5), `no_slide` and `fall_damage` (none under water), which the controller has no inputs for yet.
   `shorts_hp_per_s` is 0 here. The tests in `lantern_reef/water.rs` and `tests.rs` show the effect on the controller.
3. **Bullets in water**: `bullet_loss_per_m` (1.5 % a metre) and `bullet_stop_m` (60 m) in `lantern_reef.ron`; the shot
   code would ask `water::surface_at` along the ray.
4. **The breach's hookup**: at the raid's start the host calls `breach::set_schedule(Some(Schedule::from_seed(seed)))`
   (and clients the same from the replicated seed); bullet and explosive hits on a weak panel (`PanelDamage::site_at`
   on the hit point) go to `PanelDamage::hit`, and a crack before the scripted time replaces the schedule with
   `Schedule::player_made(site, t)` (one breach a raid); the patch rig (an item: spawn `breach::PATCH_RIG_SPAWN`, used
   at `site.patch_at` for `patch_s`) calls `schedule.patch_started(t)`; the jet (`Schedule::jet_push`) adds to player
   velocity; a seal should wait while a player stands in its doorway (it is a guillotine that drops from the roof).
   The HUD's warning (creaking, strobes) and the salvage pop (`salvage_open`) are UI and loot.
5. **LAMPREY** (the eel machine, a new `machines::Kind`): the wave's spawn points and times are
   `Schedule::eels(pve, seed)`. SKATE (an aquatic drone in E7-E9) waits too; RATTER = HOUND, LIMPET = PICKET on a rail,
   BULKHEAD = PLOW (the roster names in the map doc).
6. **The raid seed in the scripted movers**: `scripted_at(tick, hz)` has no seed, so the flood loop's phase
   (`flood.phase_s`) and the breach use fixed values or the global schedule. A seed argument (or a set-at-start global
   like the breach's) would let the flood shift per raid.
7. **Extract kinds**: X1 rides the lift's car (the volume moves with it), X2 is the Mule's hold while it is docked
   (`movers::mule_at`), X3 is the dry dock's drain switch (later: the dock's water line is fixed at 15 for now), X4 is
   single-use and no-backpack, X5/X6 always (the bells). Capacities are in the data.
8. **Paints**: the shared palette has no sea aqua, kelp or coral; the kit uses the nearest (Sand, Shoal, LeafDark,
   Blossom, Brass). New paints (`ReefSand`, `Kelp`, `CoralPink`, `CoralOrange`, `SeaGlass`) would help.
9. **Map card** (`maps.ron`, the lobby): LANTERN REEF, `lantern_reef`.
10. **Loot**: `assets/maps/lantern_reef/loot.ron` uses the new fields (`yaw_deg`, `choices`, `group`, `part_empty_chance`,
    `count`, `spread_m`, `loot_groups`); `build_mode::LootSpot` (with `deny_unknown_fields`) and `Placements` do not
    read them yet, so my test parses it with its own struct. The containers are drawn by the loot roll (no static ones
    in the map's art).
