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

## Requests for the coordinator

Things this map needs outside its own files:

1. **Lighting profile** (`lighting.ron`): a `lantern_reef` profile, bright aqua: fog bands at about 20, 45 and 75 m
   (MAP.md 9), a cool blue-green fog colour, the sun high and soft from above (caustics if the shader has them).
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
