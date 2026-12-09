# Kit and tool requests

The list of kit pieces, settings and placement tools that map builders have asked for (DIRECTION_LOG 63;
`design/systems/MAP_KIT.md` section 6). **The user approves every request** (DIRECTION_LOG 64): pieces, tools,
settings, merges and fallbacks. The pipeline agent batches and recommends, and builds only what the user approved.
A map uses a stand-in meanwhile (the `fallback`, or the striped box).

**How the user approves (DIRECTION_LOG 71-72):** every request below has the status `awaiting picture`. The user
approves each request after seeing a **thumbnail picture** of it (a blockout sketch or a kit sheet of the nearest
piece, in `art/mocks/maps/kit_requests/KR-<nnn>.png`), request by request. The seven story layouts were approved
without their kit requests; those wait for the pictures. Nothing here is built before the user's yes.

## The merged list (2026-12-09)

The seven maps' story layouts each ended with a list of kit pieces the kit does not plan. This file merges them into
one de-duplicated list, `KR-001` to `KR-085`. A request that two or more maps asked for under different names is one
request here (the **Merged from** line says which). Where two maps wanted different shapes under one name, the
**Conflict** line says what was chosen; the user can overrule it.

Map codes (the folder under `design/maps/` is in brackets):

| Code | Map | Folder |
|---|---|---|
| RIM | RIMEWELL | `ice_station` |
| HOL | HOLLOW SUN | `canyon_reactor` |
| HUL | HULLFALL | `colony_wreck` |
| SKY | SKYFOOT (`plumb_line`) | `tether_base` |
| LAN | LANTERN REEF | `deep_city` |
| OPA | OPALINE | `cruise_liner` |
| HAR | Harbour Front | `harbour_front` |

**Order:** by how many of the seven maps asked for it (most first), then whether it blocks a map's build, then how
many other maps (also CHARTER CROSS, Harbour Yard) named it as a user. **Blocks a build** means the map's own layout
says it cannot be built without it; every other request has a stand-in. **Maps (N)** counts the maps that asked
for it in their own layout; **Also named by** lists maps another layout named as likely users.

## Summary

**85 requests**, all `awaiting picture`: 54 new pieces, 25 new settings on existing pieces (or tools), 6 map-only set pieces. 19 are shared by two or more maps (4 by four, 6 by three, 9 by two); 66 are asked by one map. 4 block a build (all HULLFALL: KR-001, KR-011, KR-020, KR-021).

| Kind | Requests |
|---|---|
| new piece | 54 |
| new setting | 25 |
| map-only set piece | 6 |

| Map | Requests it asked for | New pieces | New settings | Set pieces | Shared with another map | Requests that block its build |
|---|---|---|---|---|---|---|
| RIMEWELL (RIM) | 20 | 15 | 5 | 0 | 9 | 0 |
| HOLLOW SUN (HOL) | 17 | 11 | 6 | 0 | 13 | 0 |
| HULLFALL (HUL) | 17 | 6 | 11 | 0 | 9 | 4 |
| SKYFOOT (SKY) | 25 | 11 | 9 | 5 | 13 | 0 |
| LANTERN REEF (LAN) | 15 | 12 | 3 | 0 | 4 | 0 |
| OPALINE (OPA) | 15 | 12 | 3 | 0 | 1 | 0 |
| Harbour Front (HAR) | 9 | 4 | 4 | 1 | 3 | 0 |

A request asked for by several maps counts once in the kind table and once for each asking map in the map table.

The ten most shared, in order: KR-001 `flag_line` settings: lamp stakes, tape, guide line, capped markers, KR-002 `machine_wreck`, KR-003 `luggage_pile`, KR-004 `fallen` on `fence_chain_link`, `fence_post_rail` and `pole_line`, KR-005 `watchtower`, KR-006 `frame_wreck`, KR-007 `truck` kinds and loads, KR-008 `tent` setting `kind: tarp`, KR-009 turnstile, KR-010 map-wide wind value in the map header.

## How to ask (map agents)

1. Look in the list below first. If your piece is there, add your map to its **Maps** line and carry on; do not file
   it again. If it is new, add it at the end under "Later requests" with the next number (`KR-086`) and the format
   below. Never renumber or reorder the merged list.
2. In your map's data use the piece by the id you propose, with a `fallback` (an existing kit id) so the map keeps
   loading and pictures keep coming. With no fallback it draws as a striped box.
3. Carry on. Do not wait for an answer, and do not write the piece yourself in your map's crate.

Ask for a **setting** on an existing piece before a new piece, and a shared piece before a map-only one. Original
designs only: describe the thing, never another game's asset.

## The format

```
### KR-<nnn>: <proposed id> (<what it is>)
- **Kind:** new piece | new setting on an existing piece | map-only set piece
- **What:** one or two sentences: what it draws, how it is placed (Box, Path, Area), what collides, the settings.
- **Size / materials:** the default and the range; a material id per part (ids in `game/assets/data/penetration.ron`).
- **Maps (N):** the maps that asked, by their own names. **Also named by:** maps another layout named.
- **Blocks a build:** yes (which map) | no
- **Fallback:** `<kit id>` (or striped box), used until it lands.
- **Status:** awaiting picture
```

The pipeline agent adds, as it goes:

```
- **Status:** batched into `<shared id>` (batch B-<nn>) | approved by the user <date> | building | landed in
  <commit>, kit_rev <rev> | declined: <why>, use `<kit id>` with `<settings>`
```

States: `awaiting picture` → `batched` → `approved` → `building` → `landed`, or `declined` at any point. When a
request lands, the map's data needs no change; the agent removes the `fallback` field, looks at the picture again and
tunes the settings it guessed.

## Batches (the pipeline agent)

One line per batch: the shared ids it builds, the requests it answers, the user's approval, the commit.

| Batch | Builds | Answers | Approved | Landed |
|---|---|---|---|---|
| (none yet) | | | | |

## Requests

### KR-001: `flag_line` settings: lamp stakes, tape, guide line, capped markers
- **Kind:** new setting on an existing piece
- **What:** one setting family on `flag_line`: `kind` stakes (a yellow stake with a small lamp head and a stake-id tag, tape optional), tape (barrier tape between posts or cones), guide (a line on stakes with a lamp now and then), marker (stakes with a `cap`: hard_hat, flag, none). Settings: `tape`, `lamp`, `lamp_every_m` 8..40, `lit`, `numbers_from` (ids, never counters), `cap`. Path, no collision except a thin stake box.
- **Size / materials:** stake 0.9-1.6 m high, runs 5-400 m. Stakes `plastic`, tape `fabric`, lamp heads `plastic`.
- **Maps (4):** HUL (`stake_lamp`), SKY (R11 `kind: tape`), LAN (`guide_line`), HOL (`marker_stakes`, asked as a piece). **Also named by:** RIM (crevasse line, black flags), HAR.
- **Blocks a build:** yes, HULLFALL (its question 13 lists the lamp stakes among four without which the claim line cannot be built).
- **Fallback:** plain `flag_line` (SKY: `cones`).
- **Merged from:** four requests under four names; HOL wanted a piece, the others a setting. Folded into one setting family.
- **Status:** approved with changes 2026-12-09 (batch 2; the change: bigger marks that read from 30-50 m: larger pennants, brighter and wider tape, bigger caps, lamps that glow, thin stakes; the change is in and approved 2026-12-09, no longer a draft: art/mocks/kit/requests/batch_3/`flag_line.png` to `flag_line_v5.png`): `art/mocks/kit/requests/batch_2/flag_line.png` (pennants), `flag_line_v2.png` (lamps), `_v3` (tape), `_v4` (guide line), `_v5` (capped markers); all of the batch in `art/mocks/kit/requests/batch_2/contact.png`. Kit id `flag_line`, setting `kind` (a draft in `game/assets/data/kit/site.ron`). A straight run; a line with bends is several pieces or an `along_path` rule.

### KR-002: `machine_wreck` (dead Caretaker machines, crashed lookout drones)
- **Kind:** new piece
- **What:** a wrecked Caretaker by `kind`: lookout (crashed drone with a furrow, `scorch_ring`), hound, picket, trestle; optional `chain`, `lying`. Low box collision; the furrow is a ground patch.
- **Size / materials:** hound 1.2 x 0.6 x 0.7 m, picket 0.8 x 0.8 x 1.8 m, lookout 2 x 2 x 0.8 m with a 6 m furrow. Body `metal_heavy`, panels `sheet_metal`, furrow ground patch (no collision).
- **Maps (4):** RIM (`drone_wreck`), HOL (`drone_wreck`), SKY (R8 `machine_carcass`), HAR (`machine_wreck`). **Also named by:** every raid map.
- **Blocks a build:** no.
- **Fallback:** `scrap_heap`.
- **Merged from:** `drone_wreck` (RIM, HOL) is the same thing as HAR's kind lookout, so it is folded in here. The user may split lookouts back out.
- **Status:** approved 2026-12-09, with the change in (the furrow a gouge with spoil banks, the scorch a soft stain): `art/mocks/kit/requests/batch_2/machine_wreck.png`; batch 1's pictures are in `art/mocks/kit/requests/batch_1/`. Kit id `machine_wreck`. Drafted: `lookout` and `hound`; `picket` and `trestle` wait for the live machines' art.

### KR-003: `luggage_pile` (suitcases and bags in a heap or a row)
- **Kind:** new piece
- **What:** a bank of suitcases and bags; settings `count` 3..60, `spill` 0..1, `h` 0.3..1.2, `layout` heap or row. Collides as a low box up to 0.6 m (vaultable), nothing above.
- **Size / materials:** 1 x 1 x 0.5 m default, rows to 6 m. Bags `fabric`, hard cases `plastic`.
- **Maps (4):** HOL (`luggage`), SKY (R9 `luggage_pile`), LAN (`luggage_row`), OPA (KR-opaline-01). **Also named by:** CHARTER CROSS, HAR.
- **Blocks a build:** no.
- **Fallback:** `crate_stack` (HOL `crates`, LAN `lashed_crates`).
- **Merged from:** four requests. Collision differed slightly (HOL none above 0.6 m, SKY low box); one rule chosen.
- **Status:** approved 2026-12-09 (batch 5): `art/mocks/kit/requests/batch_5/luggage_pile.png` (6 in a heap), `_v2` (30, spilled), `_v3` (a row of 12), `_v4` (40 in rows, stacked). The pile's height is the piece's (no `h` setting). A draft in `game/assets/data/kit/works.ron`.

### KR-004: `fallen` on `fence_chain_link`, `fence_post_rail` and `pole_line`
- **Kind:** new setting on existing pieces
- **What:** a run, or a list of spans, laid flat or leaning: posts bent, mesh down. Flat runs are walkable (no collision).
- **Size / materials:** spans 3-60 m. Same parts as the standing piece: mesh `sheet_metal`, posts `wood_thick` or `metal_heavy`.
- **Maps (4):** RIM (`fence_fallen`), HOL (`fallen`), SKY (R3 `pushed_down`, a span list), HUL (assumes `pole_line` already has `fallen`, three poles). **Also named by:** none.
- **Blocks a build:** no (HULLFALL needs it on `pole_line`; a gap stands in).
- **Fallback:** a gap.
- **Merged from:** `pushed_down` is the same as `fallen` with spans.
- **Conflict:** HULLFALL's roads file uses `pole_line` `fallen` as if it existed; HOLLOW SUN asks for it. It does not exist yet.
- **Status:** approved with changes 2026-12-09 (batch 2; the change: the mesh see-through, as wire you see a player through; the change is in and approved 2026-12-09, no longer a draft: art/mocks/kit/requests/batch_3/`fence_chain_link_v3.png`, `_v4.png`) for `fence_chain_link`: `art/mocks/kit/requests/batch_2/fence_chain_link_v3.png` (`state: leaning`) and `_v4` (`state: flat`, no collision). Not drafted yet: the same on `fence_post_rail` and `pole_line`, and a list of spans within one run. `pole_line` (batch 3) has `state: leaning | down`: approved 2026-12-09, `art/mocks/kit/requests/batch_3/pole_line_v2.png`, `_v3.png`.

### KR-005: `watchtower`
- **Kind:** new piece
- **What:** a braced steel tower with a small cab, a ladder inside the legs and a storm wall or shutters on chosen sides. Settings `h` 6..14 (9), `blind_sides` (which cab walls are shuttered), `windows`, `lamp`. Legs, cab floor and walls solid.
- **Size / materials:** 3 x 3 m footprint, cab 2.5 x 2.5 x 2.2 m. Legs and braces `metal_heavy`, cab walls `sheet_metal`, windows `glass`, floor `wood_thick`, roof `sheet_metal`.
- **Maps (3):** RIM (two guard towers, the user said yes), HOL (six nests, the East Gate dust tower), SKY (R4, a guard cabin on four legs). **Also named by:** HAR.
- **Blocks a build:** no.
- **Fallback:** `gallery` + `site_cabin` (RIM, HOL); `hut_skid` on a `gallery` (SKY).
- **Merged from:** `blind_sides` (HOL), `wall_side` (RIM) and `windows` (SKY) are one setting.
- **Status:** approved 2026-12-09 (batch 1): `art/mocks/kit/requests/batch_1/watchtower.png` and `watchtower_v2.png`, all of the batch in `art/mocks/kit/requests/batch_1/contact.png`. Kit id `watchtower` (a draft in `game/assets/data/kit/drafts.ron`).

### KR-006: `frame_wreck` (a dead robot frame, with a pack)
- **Kind:** new piece
- **What:** a dead frame sitting, slumped or lying, with a pack beside it. No collision. May carry a loot spot (SKY).
- **Size / materials:** 1.9 m lying, 1.2 m sitting. No collision, so no bullet material; if a box is ever added, `sheet_metal`.
- **Maps (3):** RIM, HOL, SKY (R8). **Also named by:** every raid map; LAN (two story wrecks of Claimant frames in its question 13).
- **Blocks a build:** no.
- **Fallback:** none (RIM, HOL); `scrap_heap` (SKY).
- **Conflict:** RIM and HOL say no collision, SKY says a low box. Chosen: none.
- **Status:** approved 2026-12-09 (batch 1): `art/mocks/kit/requests/batch_1/frame_wreck.png` and `frame_wreck_v2.png`, all of the batch in `art/mocks/kit/requests/batch_1/contact.png`. Kit id `frame_wreck` (a draft in `game/assets/data/kit/drafts.ron`).

### KR-007: `truck` kinds and loads (bus, coach, low-loader, mixer, pickup, log truck, bucket truck)
- **Kind:** new setting on an existing piece
- **What:** `kind` bus, coach, lowloader, mixer, pickup, log (bunks and stakes), bucket (a raised `boom` 0..1); `load` none, logs, hull_ribs, bags, spilled; `roof_bags`.
- **Size / materials:** bus 12 x 2.5 x 3.2 m, pickup 5 x 2 x 1.8 m, log truck 10 x 2.5 x 3.4 m, boom up to 8 m. Body `metal_heavy`, windows `glass`, logs `wood_thick`, ribs `metal_heavy`, bags `fabric`.
- **Maps (3):** SKY (R1), HOL (`bus`, `boom`), HUL (`kind: log`, `load`). **Also named by:** every map with roads.
- **Blocks a build:** no.
- **Fallback:** `truck` box kinds or `service_van` (HUL: `truck` flat + `log_pile`).
- **Merged from:** the kinds of R1, HOL 14 and HUL 9. The damage states of R1 and HAR are KR-012.
- **Conflict:** `load` is a 0..1 amount in HAR and a list in HUL. Chosen: `load` is the list, `load_amt` 0..1 is shared with KR-012.
- **Status:** approved 2026-12-09 (batch 5): the kit had no `truck`, so it is a new piece with `kind` flat, bus, coach, lowloader, mixer, pickup, log, bucket; `load` none, logs, hull_ribs, bags, spilled; `load_amt`; `roof_bags`; `boom`; `colour`. `art/mocks/kit/requests/batch_5/truck.png` to `truck_v14.png` (each kind; the loads on the flat bed, the log truck and the pickup). Windows are their own `glass` solids. A draft in `works.ron`. The bus, coach, low-loader and flatbed approved again 2026-12-09 at the detail pass's level (`art/mocks/kit/requests/detail_pass/before_after_2.png`). The mixer, pickup, log and bucket trucks approved again 2026-12-09 at the detail pass's level (`art/mocks/kit/requests/detail_pass/before_after_3.png`).

### KR-008: `tent` setting `kind: tarp` (a tarp lean-to)
- **Kind:** new setting on an existing piece
- **What:** a tarp strung between two anchors (poles, trunks, a truck, a wall) as a lean-to or roof, open sides. Settings `lean`, `h` 1.6..2.6. Only the poles collide.
- **Size / materials:** 3 x 3 m default, 2-6 m. Tarp `fabric`, poles `wood_thick`.
- **Maps (3):** HOL (`tarp`), HUL (`tarp_lean`), SKY (R9 `tarp_shelter`, asked as a piece). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `tent` (open).
- **Merged from:** three requests; SKY's piece became a setting.
- **Status:** approved 2026-12-09 (batch 5): `kind: tarp` on the new `tent` (KR-087), with `lean` (a lean-to, or a roof on four poles). `art/mocks/kit/requests/batch_5/tent.png`, `tent_v2.png`. Only the poles collide. The piece's height is the high edge (no `h` setting).

### KR-009: turnstile (a setting on `fence_chain_link`)
- **Kind:** new setting on an existing piece
- **What:** a full-height rotating turnstile in a fence span, a caged foot gate. Bars collide.
- **Size / materials:** 1.2 x 1.2 x 2.2 m. Posts `metal_heavy`, bars `sheet_metal`.
- **Maps (3):** HAR (KR-harbour_front-06, with `cage`), RIM (`turnstile_gate`, a piece), SKY (R12 `turnstile`, a prop on a kerb). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `door_set` in a fence gap (RIM); plain `fence_chain_link` (HAR).
- **Conflict:** three shapes under one name: setting, piece and prop. Chosen: one setting on a fence span. The `cage` setting is KR-032.
- **Status:** approved with changes 2026-12-09 (batch 2; the change: the mesh see-through, as wire you see a player through; the change is in and approved 2026-12-09, no longer a draft: art/mocks/kit/requests/batch_3/`fence_chain_link_v2.png`): `art/mocks/kit/requests/batch_2/fence_chain_link_v2.png` (`turnstile: true` on `fence_chain_link`).

### KR-010: map-wide wind value in the map header
- **Kind:** new setting (map header; the design is already in MAP_KIT 3.2 as `env.wind_from_deg`)
- **What:** one direction that `yaw: Wind`, `lee_of`, `windsock`, sastrugi, drift banks, dust and smoke all read. Needs confirming and every piece wired to it, not a new build.
- **Size / materials:** none.
- **Maps (3):** RIM, HOL, HUL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** each piece's own `yaw`.
- **Status:** wired 2026-12-09, no picture needed. The header value is `env.wind_from_deg` (`map.ron`), read by the rules (`yaw: Wind`, `lee_of`). New: a piece whose `wind` setting is `map` gets the wind in its own frame (`KitCtx::wind_deg`) and turns a part of itself to it however it is placed; `windsock` has the setting (default `own`, so placed socks do not change). Drifts and dunes are turned by their rule or their author. A test covers it (`a_windsock_that_follows_the_map_streams_down_its_wind`).

### KR-011: `scatter` setting `pattern: Rows`
- **Kind:** new setting (on the placement tool `scatter`)
- **What:** candidates on straight rows (`row_m`, `along_m`, `bearing_deg`, `missing`) inside any drawn area, not only `grid`'s rectangle. For planted blocks of trees and kelp.
- **Size / materials:** none (the pieces keep their own). HUL rows 3-6 m for trees, LAN rows 12 m apart.
- **Maps (2):** HUL (Blocks 4, 8, 11), LAN (kelp rows, called the ROW tool). **Also named by:** none.
- **Blocks a build:** yes, HULLFALL (without it the planted blocks cannot be built).
- **Fallback:** `grid` over the block's bounding box with an `avoid`.
- **Merged from:** `pattern: Rows` (HUL) and the ROW tool (LAN).
- **Status:** built (tool)

### KR-012: `truck` damage states (stranded, bonnet up, wheel off, doors open, buried)
- **Kind:** new setting on an existing piece
- **What:** `stranded` (bonnet up, one wheel off on a jack, cab door open), or `bonnet_up`, `wheel_off`, `doors_open`, `buried` 0..1 (sand or snow); `load_amt` 0..1 for how much is left in the box. Also on Harbour's tractor and trailer.
- **Size / materials:** as the truck: body `metal_heavy`, windows `glass`, doors `sheet_metal`.
- **Maps (2):** HAR (KR-harbour_front-03), SKY (R1). **Also named by:** all maps with roads.
- **Blocks a build:** no.
- **Fallback:** plain `truck`.
- **Status:** awaiting picture

### KR-013: `lift_platform` (freight lift, man-lift cage, inclined cage hoist)
- **Kind:** new piece (a mover's part; the motion stays in code)
- **What:** a lift's car with its guides: `kind` freight (open deck, side rails, end gates), cage (mesh sides, roof), incline (an open cage on an inclined rail with a winch house at the top; `rise_m`, `loop_s`).
- **Size / materials:** freight 12 x 6 m, man-lift 3 x 3 m, cage 2.5 x 2.5 x 2.4 m. Deck `metal_heavy`, rails and mesh `sheet_metal`, roof `sheet_metal`, winch house `sheet_metal`.
- **Maps (2):** RIM (`lift_platform`, the Pier Lift and the man-lift), LAN (`reef_hoist`, asked as a set piece). **Also named by:** HOL (Cliff Lift), SKY (incline and camp hoist cars are code movers), OPA (stores lift), HAR (BERTH 0 lift).
- **Blocks a build:** no (the lifts are user-approved; a `gallery` stands in).
- **Fallback:** `gallery` (RIM), `stair` (LAN).
- **Merged from:** RIM's `lift_platform` and LAN's `reef_hoist`. RIM's own note says the other lifts could share it.
- **Status:** approved 2026-12-09 (batch 3): `art/mocks/kit/requests/batch_3/lift_platform.png` (freight), `lift_platform_v2.png` (`kind: cage`), `lift_incline.png` (the incline: its rails and winch house as their own piece `lift_incline`; its car is a `lift_platform`). Drafts in `game/assets/data/kit/works.ron`. Still parts only: the car carries a `mover` id for the map's sim code.

### KR-014: `ropeway_tower` (A-frame with a sheave and a winch)
- **Kind:** new piece
- **What:** a timber or steel A-frame anchor or head with a sheave, a winch drum or hut and a cargo sling. Settings `style` timber or steel, `h` 6..14, `winch`, `buckets`, `end` head or anchor.
- **Size / materials:** 6 x 4 x 10 m. Legs `wood_thick` or `metal_heavy`, hut `wood_thin` or `sheet_metal`.
- **Maps (2):** HOL (`cableway_head` x5), HUL (`ropeway_tower`, a zipline's ends). **Also named by:** RIM (the Z1 ropeway), SKY.
- **Blocks a build:** no.
- **Fallback:** `mast_lattice` + `shed` (HOL), `mast_lattice` + `cable_reel` (HUL).
- **Merged from:** two names for one A-frame.
- **Status:** approved 2026-12-09 after the detail pass (`art/mocks/kit/requests/detail_pass/before_after.png`; batch 6 was below the standard of the harbour props); raised again (braces, cleats, hut window, drum flanges) and approved the same day. Kit id `ropeway_tower`.

### KR-015: `hoist_mast` (a lattice mast hoist with a landing gantry or a caged platform)
- **Kind:** new piece (the moving platform is code)
- **What:** a lattice mast with a rack, ties to a wall or scaffold, a landing gantry, and a caged platform. Settings `h` 8..30, `landing_side`, `cage`.
- **Size / materials:** 1.5 x 1.5 m footprint, 10-24 m. Lattice members `sheet_metal` (thin), cage mesh `sheet_metal`, gantry floor `metal_heavy`.
- **Maps (2):** RIM (mast-climber mast), HUL (the Anvil hoist, a builder's hoist). **Also named by:** SKY (`camp_hoist`, a map-only set piece, KR-084).
- **Blocks a build:** no.
- **Fallback:** `mast_lattice` (+ `gallery`).
- **Status:** approved 2026-12-09 (batch 3): `art/mocks/kit/requests/batch_3/hoist_mast.png`, `hoist_mast_v2.png` (9 m, `landing_side: e`, no cage). A draft in `game/assets/data/kit/works.ron`; the platform is drawn at the mast's foot, its lifting is the map's mover code (`mover` id). Raised to the props' standard (rack rungs, base frame, hazard collars, ties, cable bin, control box, toe boards, drop bars, the drive on the cage): picture `art/mocks/kit/requests/batch_7/hoist_mast.png`, approved 2026-12-09; the wall ties stay.

### KR-016: `windsock`
- **Kind:** new piece
- **What:** a pole and a sock turned to the map's wind (KR-010). Settings `h` 4..8, `torn`, `lit`. No collision.
- **Size / materials:** 0.2 m pole base, 4-8 m. Pole `metal_heavy`, sock `fabric`.
- **Maps (2):** RIM, HOL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `flag_line`.
- **Status:** approved 2026-12-09 (batch 1): `art/mocks/kit/requests/batch_1/windsock.png` and `windsock_v2.png`, all of the batch in `art/mocks/kit/requests/batch_1/contact.png`. Kit id `windsock` (a draft in `game/assets/data/kit/drafts.ron`).

### KR-017: `plant_vehicle` (dozer, excavator, mobile crane, roller, forestry harvester)
- **Kind:** new piece
- **What:** site plant by `kind`: dozer, excavator, mobile_crane (`jib_deg`), roller, harvester (a felling machine on tracks with a boom; `trunk_in_head`). Box.
- **Size / materials:** dozer 5 x 3.2 x 3.2 m, excavator 8 x 3 x 3.2 m, crane 12 x 3 x 4 m (jib to 15 m), harvester 8 x 3 x 3.5 m. Body `metal_heavy`, cab `glass`.
- **Maps (2):** SKY (R5), HUL (`harvester`). **Also named by:** HOL, RIM.
- **Blocks a build:** no.
- **Fallback:** `terminal_tractor` (SKY), `truck` flat (HUL).
- **Merged from:** HUL's harvester is folded in as a kind. The user may split it out.
- **Status:** approved 2026-12-09 after the detail pass (`art/mocks/kit/requests/detail_pass/before_after.png`; batch 6 was below the standard of the harbour props). Kit id `plant_vehicle`.

### KR-018: rail set (`rail_track`, `rail_wagon`, `buffer_stop`)
- **Kind:** new piece
- **What:** a rail track (Path), wagons by `kind` flat, ballast, pod, muck (a narrow-gauge tipping skip, upright or on its side), `derailed` 0..1, and a buffer stop.
- **Size / materials:** wagon 8 x 2.6 x 1.2 m, muck car 2.4 x 1.1 x 1.0 m. Wagon sides `metal_heavy`, flat deck `wood_thick`, buffer `concrete`.
- **Maps (2):** SKY (R7), HOL (`muck_car`). **Also named by:** HAR.
- **Blocks a build:** no.
- **Fallback:** the map's own wagons or `flatrack` (SKY), `skip` (HOL).
- **Merged from:** `muck_car` is a wagon kind.
- **Status:** approved 2026-12-09 (batch 8): `art/mocks/kit/requests/batch_8/contact.png`. Kit ids `rail_track`, `rail_wagon`, `buffer_stop`.

### KR-019: `spoil_heap` (a cone or ridge of broken rock or earth)
- **Kind:** new piece (a Box, or a Path for a long bank)
- **What:** a cone or ridge of spoil with a lighter tip. Settings `h` 1.5..8, `tip`, `len_m`. Collides; flanks walkable.
- **Size / materials:** 12 x 12 x 4 m cone; SKY's bank 6 m high, 160 m long. Rock spoil `gravel`, earth spoil `soil` (both stop bullets).
- **Maps (2):** HOL (`spoil_heap` x3), SKY (`skyfoot.spoil_bank`, today a map-only set piece). **Also named by:** RIM (spoil berms, terrain for now).
- **Blocks a build:** no.
- **Fallback:** `dune`.
- **Merged from:** the Path form would make SKY's set piece unnecessary.
- **Status:** awaiting picture

### KR-020: `thicket` (a block of young conifers)
- **Kind:** new piece (an Area)
- **What:** young conifers as one merged mesh per chunk: crowns to the ground, a ragged top and edge. Blocks sight, not bullets. A thin trunk collision every 3 m, or none. Settings `h`, `density`, `edge_m`.
- **Size / materials:** 20-150 m across, 3-5 m tall. Crowns `foliage_dense`, trunks `wood_thick`.
- **Maps (1):** HUL. **Also named by:** none.
- **Blocks a build:** yes, HULLFALL.
- **Fallback:** `bush` scatter at 2.5 m (heavy).
- **Note:** HULLFALL's question 4 asks whether this is fake cover (DIRECTION_LOG 64).
- **Status:** approved 2026-12-09 (batch 2): `art/mocks/kit/requests/batch_2/thicket.png` (20 x 20 m) and `thicket_v2.png` (40 x 30 m, thinner, a 10 m ragged edge). Kit id `thicket` (a draft in `game/assets/data/kit/forest.ron`), an Area piece with no collision: it hides a player and stops no bullet. That is the user's choice (2026-12-09: foliage hides you but stops no bullets), so the `fake_cover` check leaves it alone (`sight_cover: true` in its schema).

### KR-021: `log_fallen` settings `root_plate`, `branches`
- **Kind:** new setting on an existing piece
- **What:** a whole fallen tree: a root plate (hard cover) at one end and branch stubs along the trunk. About 45 on the crater ring.
- **Size / materials:** 12-22 m long, plate 3-4 m. Trunk `wood_thick`, plate `soil`, branches `foliage_thin`.
- **Maps (1):** HUL. **Also named by:** none.
- **Blocks a build:** yes, HULLFALL.
- **Fallback:** plain `log_fallen` + `boulder`.
- **Status:** approved 2026-12-09 (batch 2): `art/mocks/kit/requests/batch_2/log_fallen.png`, `log_fallen_v2.png` (a plain trunk), `log_fallen_v3.png` (20 m, plate, no branches). Kit id `log_fallen` (a draft in `game/assets/data/kit/forest.ron`); the piece is new with these settings.

### KR-022: `wall_precast` (a precast security wall)
- **Kind:** new piece (Path)
- **What:** panels with posts and a coping. Settings `h` 2.5..4 (3), `panel_m`, `breach` (a span list with rubble). Collides.
- **Size / materials:** panels 2.5 m long. `concrete`.
- **Maps (1):** SKY (R2). **Also named by:** CHARTER CROSS, HOL, HAR.
- **Blocks a build:** no.
- **Fallback:** `fence_chain_link`.
- **Status:** approved 2026-12-09 (batch 8): `art/mocks/kit/requests/batch_8/contact.png`. `breach` is a list of stretches, each (from_m, to_m).

### KR-023: `small_props` family
- **Kind:** new piece (ten props; the user can approve each)
- **What:** `camp_chair`, `jerrycan_row`, `bicycle`, `handcart`, `wheelbarrow`, `survey_pillar`, `hard_hat`, `goal_post`, `shade_net`, `weighbridge`. They make a story readable at 10 m. No collision except `shade_net` posts and `weighbridge` kerbs (Box).
- **Size / materials:** 0.3-3 m each. `plastic`, `wood_thin`, `sheet_metal`; the posts `metal_heavy`.
- **Maps (1):** SKY (R12; its `turnstile` is KR-009). **Also named by:** all.
- **Blocks a build:** no.
- **Fallback:** left out.
- **Status:** approved 2026-12-09 (batch 10): `art/mocks/kit/requests/batch_10/contact.png`, one picture per prop beside it. In `game/assets/data/kit/small.ron`. Change asked and in: the worn patch of the goal is bare scuffed ground, ragged worn patches with gravel at the rim (`art/mocks/kit/requests/batch_11/goal_post.png`), approved 2026-12-09 (batch 11).

### KR-024: `car` setting `abandoned`
- **Kind:** new setting on an existing piece
- **What:** dust, flat tyres, glass whole; `boot_open`. (`wrecked` is too much.)
- **Size / materials:** a car. Body `metal_heavy`, windows `glass`.
- **Maps (1):** HAR (KR-harbour_front-04). **Also named by:** CHARTER CROSS, SKY, HOL.
- **Blocks a build:** no.
- **Fallback:** `car`.
- **Status:** awaiting picture

### KR-025: `fence_chain_link` settings `gate` and `buried`
- **Kind:** new setting on an existing piece
- **What:** real gates (`at`, `width`, `swing` or `slide`, `open` 0..1, `chained`) and spans buried in sand (`buried` span list). The pushed-down breaches are KR-004.
- **Size / materials:** gate 3-8 m wide, 2.2 m high. Leaf `sheet_metal` mesh, posts `metal_heavy`, sand `sand`.
- **Maps (1):** SKY (R3). **Also named by:** all.
- **Blocks a build:** no.
- **Fallback:** a `gaps` entry.
- **Status:** approved 2026-12-09 (batch 8): `art/mocks/kit/requests/batch_8/contact.png`. Settings `gate` (swing, slide), `gate_at`, `gate_m`, `gate_open`, `chained`; `buried`, a list of stretches, each (from_m, to_m). Change asked and in: the drift is a wind-cut shape with ripples (a new picture follows).

### KR-026: `scrap_heap` setting `kind: masonry`
- **Kind:** new setting on an existing piece
- **What:** a crushed row of brick and render rubble.
- **Size / materials:** 6-20 m. `concrete` (stops).
- **Maps (1):** SKY (R10). **Also named by:** CHARTER CROSS, Old Haven.
- **Blocks a build:** no.
- **Fallback:** `scrap_heap`.
- **Status:** approved 2026-12-09 (batch 8): `art/mocks/kit/requests/batch_8/contact.png`.

### KR-027: `building_shell` setting `collapse`
- **Kind:** new setting on an existing piece
- **What:** a shell fallen on one `side` to a `depth`, with a standing gable.
- **Size / materials:** as the shell. Walls as the shell, rubble `concrete`.
- **Maps (1):** SKY (R10). **Also named by:** CHARTER CROSS.
- **Blocks a build:** no.
- **Fallback:** `building_shell` (a `massing_block` left out).
- **Status:** awaiting picture

### KR-028: `reefer_rack`
- **Kind:** new piece
- **What:** a steel service frame for reefer containers, 1-3 tiers, a walkway and plug panels per tier and a stair at one end. Walkways and stair collide.
- **Size / materials:** 13 x 3.2 m, 3-9 m high. Frame `metal_heavy`, walkways `sheet_metal`, panels `plastic`.
- **Maps (1):** HAR (KR-harbour_front-01). **Also named by:** OPA (stores), CHARTER CROSS.
- **Blocks a build:** no.
- **Fallback:** `gallery`.
- **Status:** awaiting picture

### KR-029: `lane_portal`
- **Kind:** new piece
- **What:** a steel portal over a road with cameras and a sign board. Only its legs collide.
- **Size / materials:** 10 x 1 x 6 m. Legs `metal_heavy`, sign `sheet_metal`, cameras `plastic`.
- **Maps (1):** HAR (KR-harbour_front-07). **Also named by:** CHARTER CROSS, SKY.
- **Blocks a build:** no.
- **Fallback:** `lamp_post`.
- **Status:** awaiting picture

### KR-030: `security_arch` (walk-through arch and belt scanner)
- **Kind:** new piece
- **What:** a walk-through arch and a belt scanner. Solid.
- **Size / materials:** arch 1 x 1 x 2.2 m, scanner 2.5 x 0.8 x 1.2 m. Arch `plastic`, scanner `sheet_metal`.
- **Maps (1):** OPA (KR-opaline-10). **Also named by:** CHARTER CROSS, SKY.
- **Blocks a build:** no.
- **Fallback:** `gate_booth`.
- **Status:** awaiting picture

### KR-031: `culvert`
- **Kind:** new piece
- **What:** two headwalls and a pipe that a frame can crouch through. Settings `span_m` 1.5..3, `r` 0.9..1.4. Solids.
- **Size / materials:** 8 x 4 x 2.5 m. Headwalls `concrete`, pipe `sheet_metal`.
- **Maps (1):** SKY (R6). **Also named by:** HOL, HUL.
- **Blocks a build:** no.
- **Fallback:** a `bridge_deck` over the wash.
- **Status:** approved 2026-12-09 (batch 6): `culvert`, `art/mocks/kit/requests/batch_6/contact.png` Raised in the detail pass and approved 2026-12-09.

### KR-032: `fence_chain_link` setting `cage`
- **Kind:** new setting on an existing piece
- **What:** a roofed mesh cage with a gate leaf (the turnstile is KR-009).
- **Size / materials:** 4 x 4 x 2.8 m. Mesh `sheet_metal`, posts `metal_heavy`.
- **Maps (1):** HAR (KR-harbour_front-06). **Also named by:** RIM, HOL.
- **Blocks a build:** no.
- **Fallback:** `fence_chain_link`.
- **Status:** awaiting picture

### KR-033: `mooring_block`
- **Kind:** new piece
- **What:** a concrete block with a ring and a chain rising to a float or to nothing. `chain_m`.
- **Size / materials:** 1.5 x 1.5 x 1 m. `concrete`; chain and float no collision.
- **Maps (1):** LAN. **Also named by:** HAR, OPA.
- **Blocks a build:** no.
- **Fallback:** `boulder`.
- **Status:** awaiting picture

### KR-034: `scour_berm`
- **Kind:** new piece (Path)
- **What:** a line of rock bags or concrete mattresses under the tubes. Settings `kind`, `h` 0.6..2.5. Collides.
- **Size / materials:** 2-4 m wide, runs of 10-80 m. `concrete` (mattresses), `gravel` (rock bags).
- **Maps (1):** LAN. **Also named by:** OPA, HAR.
- **Blocks a build:** no.
- **Fallback:** `snow_drift`.
- **Status:** awaiting picture

### KR-035: `liferaft_rack`
- **Kind:** new piece
- **What:** raft canisters on a cradle. Setting `empty`.
- **Size / materials:** 3 x 1.2 x 1.4 m. Canisters `plastic`, cradle `sheet_metal`.
- **Maps (1):** OPA (KR-opaline-07). **Also named by:** HAR, LAN.
- **Blocks a build:** no.
- **Fallback:** `drum_group`.
- **Status:** awaiting picture

### KR-036: `furniture_heap`
- **Kind:** new piece
- **What:** chairs, tables, loungers or mattresses slid into a heap against a wall. Settings `kind`, `count`, `lean`. Collides as stepped boxes.
- **Size / materials:** 3 x 2 x 1.4 m. `wood_thin`, `fabric`, `plastic`.
- **Maps (1):** OPA (KR-opaline-03). **Also named by:** CHARTER CROSS, HUL.
- **Blocks a build:** no.
- **Fallback:** `scrap_heap`.
- **Status:** approved 2026-12-09 (batch 7): `art/mocks/kit/requests/batch_7/contact.png`; furniture_heap.png, _v2, _v3. With the change in: the chairs lie on their sides and backs, none upright. The tumbled heap approved 2026-12-09 (batch 8).

### KR-037: `shade_sail`
- **Kind:** new piece
- **What:** a fabric sail on four posts, overhead. Blocks sight, not bullets.
- **Size / materials:** 6 x 6 m, 3 m high. Sail `fabric`, posts `metal_heavy`.
- **Maps (1):** OPA (KR-opaline-08). **Also named by:** CHARTER CROSS, HOL.
- **Blocks a build:** no.
- **Fallback:** `tent` (`open`).
- **Note:** close to KR-008 (a tarp); the user may merge them.
- **Status:** awaiting picture

### KR-038: `cargo_net`
- **Kind:** new piece (hung on a face)
- **What:** a net hung down a wall or over a rail.
- **Size / materials:** 4 x 6 m. `fabric`, no collision.
- **Maps (1):** OPA (KR-opaline-11). **Also named by:** HUL, HAR.
- **Blocks a build:** no.
- **Fallback:** `cable_sag`.
- **Status:** approved 2026-12-09 (batch 7): `art/mocks/kit/requests/batch_7/contact.png`; cargo_net.png, _v2.

### KR-039: `way_bell` (an open-bottom air shelter)
- **Kind:** new piece
- **What:** an open-bottom air shelter on legs: a hood, a bench and a lamp. `style` bell, hood or shelter; `seats`. Carries a dry pocket (air logic is code).
- **Size / materials:** 3 x 3 x 2.5 m. Hood `glass_tough` or `sheet_metal`, bench `wood_thin`, legs `metal_heavy`.
- **Maps (1):** LAN. **Also named by:** OPA (flooded decks).
- **Blocks a build:** no.
- **Fallback:** `tank`.
- **Status:** awaiting picture

### KR-040: `net_barrier` and `net_pen`
- **Kind:** new piece (a Path, and a round form)
- **What:** net on floats with anchors. Settings `h`, `torn_at`. Hides, does not stop bullets; the anchors do.
- **Size / materials:** 3-6 m high, runs to 60 m. Net `fabric`, anchors `concrete`.
- **Maps (1):** LAN. **Also named by:** OPA.
- **Blocks a build:** no.
- **Fallback:** `fence_chain_link`.
- **Status:** awaiting picture

### KR-041: `camp_bed`
- **Kind:** new piece
- **What:** a folding bed. No collision.
- **Size / materials:** 1.9 x 0.7 x 0.4 m. `fabric`, `plastic`.
- **Maps (1):** SKY (R9). **Also named by:** every raid map (squats and camps).
- **Blocks a build:** no.
- **Fallback:** none.
- **Status:** awaiting picture

### KR-042: `lifeboat` setting `hang`
- **Kind:** new setting on an existing piece
- **What:** `stowed`, `at_rail`, `one_fall`, with the davit and falls.
- **Size / materials:** as the lifeboat. `metal_heavy` hull.
- **Maps (1):** OPA (KR-opaline-05). **Also named by:** HUL.
- **Blocks a build:** no.
- **Fallback:** `lifeboat` as it is.
- **Status:** approved 2026-12-09 (batch 7): `art/mocks/kit/requests/batch_7/contact.png`; lifeboat.png (stowed), _v2 (at_rail), _v3 (one_fall).

### KR-043: `hatch_cover`
- **Kind:** new piece
- **What:** a ship's hatch cover, stacked 1-3 on timber (`stack`, `dunnage`). Box. Today it is drawn in the map's own crate.
- **Size / materials:** 10 x 6 x 0.5 m each. Cover `metal_heavy`, dunnage `wood_thick`.
- **Maps (1):** HAR (KR-harbour_front-02). **Also named by:** OPA.
- **Blocks a build:** no.
- **Fallback:** `container`.
- **Status:** awaiting picture

### KR-044: `davit`
- **Kind:** new piece
- **What:** a davit frame with its winch house and muster board.
- **Size / materials:** 3 x 2 x 6 m. Frame `metal_heavy`, winch house `sheet_metal`.
- **Maps (1):** OPA (KR-opaline-06). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `stilt_frame`.
- **Status:** awaiting picture

### KR-045: `drill_rig`
- **Kind:** new piece
- **What:** a truck-mounted bore rig with its mast up.
- **Size / materials:** 8 x 2.5 x 12 m. `metal_heavy`.
- **Maps (1):** HOL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `compressor` + `mast_lattice`.
- **Status:** awaiting picture

### KR-046: `wind_pump`
- **Kind:** new piece
- **What:** a farm wind pump on a lattice tower. `vane` whole or gone.
- **Size / materials:** 8-12 m high. Blades `sheet_metal`, lattice `sheet_metal` (thin).
- **Maps (1):** HOL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `mast_lattice`.
- **Status:** awaiting picture

### KR-047: `plane_light`
- **Kind:** new piece
- **What:** a small prop plane. `wrecked`, `gear_folded`.
- **Size / materials:** 9 x 11 x 3 m. Skin `sheet_metal`, engine `metal_heavy`.
- **Maps (1):** HOL. **Also named by:** RIM (its ski plane stays a set piece).
- **Blocks a build:** no.
- **Fallback:** today's five `plane_*` boxes.
- **Status:** awaiting picture

### KR-048: `floodlight` setting `horn`
- **Kind:** new setting on an existing piece
- **What:** a horn cluster in place of lamp heads: the vent horn mast.
- **Size / materials:** 6-10 m mast. `sheet_metal` horns.
- **Maps (1):** HOL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `floodlight`.
- **Status:** awaiting picture

### KR-049: `aircraft_tug`
- **Kind:** new piece (or a `kind` on `terminal_tractor`)
- **What:** a low tow tractor with a tow bar. `bogged`.
- **Size / materials:** 4 x 2 x 1.8 m. `metal_heavy`.
- **Maps (1):** RIM (Early Bird, the recovery tug). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `terminal_tractor`.
- **Status:** approved 2026-12-09 (batch 4): `art/mocks/kit/requests/batch_4/aircraft_tug.png`, `aircraft_tug_v2.png` (`bogged`). Its own piece, 4 x 2 x 1.6 m; a draft in `game/assets/data/kit/field.ron`.

### KR-050: `fence_drift_board`
- **Kind:** new piece (a Path), or a `boards` setting on `fence_chain_link`
- **What:** a fence with solid drift boards and a snow bank on one side. Blocks views and bullets as thin wood.
- **Size / materials:** 2.2 m high, runs to 100 m. Boards `wood_thin`, bank `snow`.
- **Maps (1):** RIM. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `snow_fence`.
- **Status:** approved 2026-12-09 (batch 1): `art/mocks/kit/requests/batch_1/fence_drift_board.png` and `fence_drift_board_v2.png`, all of the batch in `art/mocks/kit/requests/batch_1/contact.png`. Kit id `fence_drift_board` (a draft in `game/assets/data/kit/drafts.ron`).

### KR-051: `fuel_bladder`
- **Kind:** new piece
- **What:** a black pillow tank in a shallow pit with a pump and hoses.
- **Size / materials:** 6 x 3 x 1.2 m. Bladder `plastic`, pump `sheet_metal`.
- **Maps (1):** RIM. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `tank` (lying).
- **Status:** approved 2026-12-09 (batch 1): `art/mocks/kit/requests/batch_1/fuel_bladder.png` and `fuel_bladder_v2.png`, all of the batch in `art/mocks/kit/requests/batch_1/contact.png`. Kit id `fuel_bladder` (a draft in `game/assets/data/kit/drafts.ron`).

### KR-052: `air_drop_pallet`
- **Kind:** new piece
- **What:** a pallet on a crushed pad with a frozen parachute. `burst`, `chute`.
- **Size / materials:** 1.5 x 1.2 x 1 m. Boxes `wood_thin`, chute `fabric`.
- **Maps (1):** RIM. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `crate_stack` (tarp).
- **Status:** approved 2026-12-09 (batch 4): `art/mocks/kit/requests/batch_4/air_drop_pallet.png` (with its parachute), `air_drop_pallet_v2.png` (`burst`, no parachute). 2 x 2 x 1.4 m; a draft in `field.ron`.

### KR-053: `snow_pit`
- **Kind:** new piece (needs a small terrain cut or a sunken box)
- **What:** a dug pit with a tarp windbreak and a ladder.
- **Size / materials:** 3 x 3 x 1.5 m deep. Walls `snow`, tarp `fabric`.
- **Maps (1):** RIM. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `tent`.
- **Status:** approved 2026-12-09 (batch 1): `art/mocks/kit/requests/batch_1/snow_pit.png` and `snow_pit_v2.png`, all of the batch in `art/mocks/kit/requests/batch_1/contact.png`. Kit id `snow_pit` (a draft in `game/assets/data/kit/drafts.ron`). The pit is drawn below the ground, so it needs a terrain cut; `depth: 0` is the variant without a hole.

### KR-054: `survey_tripod`
- **Kind:** new piece
- **What:** a steel tripod with a winch, a drill or a level. `kind` winch, drill, level.
- **Size / materials:** 2 x 2 x 3 m. `metal_heavy` (thin legs).
- **Maps (1):** RIM. **Also named by:** none (SKY's `survey_pillar` is in KR-023).
- **Blocks a build:** no.
- **Fallback:** `mast_lattice`.
- **Status:** approved 2026-12-09 (batch 1): `art/mocks/kit/requests/batch_1/survey_tripod.png` and `survey_tripod_v2.png`, all of the batch in `art/mocks/kit/requests/batch_1/contact.png`. Kit id `survey_tripod` (a draft in `game/assets/data/kit/drafts.ron`).

### KR-055: `snowcat` setting `track_thrown`
- **Kind:** new setting on an existing piece
- **What:** one track off and laid out behind.
- **Size / materials:** as the snowcat. `metal_heavy`.
- **Maps (1):** RIM. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** plain `snowcat`.
- **Status:** approved 2026-12-09 (batch 2): `art/mocks/kit/requests/batch_2/snowcat.png` (`track_thrown: true`), beside the lifted `snowcat` as it was (`snowcat_v2.png`).

### KR-056: `snow_drift` setting `lee_of`
- **Kind:** new setting on an existing piece
- **What:** shape a drift tail from a named piece's box and the map's wind (KR-010).
- **Size / materials:** tails of 4-20 m. `snow`.
- **Maps (1):** RIM. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** a hand-placed `snow_drift` per building.
- **Status:** built (tool). Not a piece setting: the placement tool `lee_of` (`data/kit/tools.ron`) places a `snow_drift` (lee side at +t) behind each named piece, turned to the map's wind and sized from the piece's box.

### KR-057: `brine_hummock`
- **Kind:** new piece (or an `ice_block` setting `stain`)
- **What:** a rounded mound of rust-stained frozen brine.
- **Size / materials:** 3-8 m. `ice`.
- **Maps (1):** RIM. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `ice_block`.
- **Status:** approved 2026-12-09, with the change in (a paler, rustier stain): `art/mocks/kit/requests/batch_2/brine_hummock.png` and `brine_hummock_v2.png`. Kit id `brine_hummock`.

### KR-058: `headframe`
- **Kind:** new piece
- **What:** two braced legs, a cross-beam with sheaves, cables and counterweight guides down a face. `span_m`, `h`, `drop_m`, `counterweights`.
- **Size / materials:** 8 x 3 x 14 m. Legs and beam `metal_heavy`.
- **Maps (1):** RIM. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `gantry_crane` + `mast_lattice`.
- **Status:** approved with changes 2026-12-09 (batch 4; the change: heavier, so it reads as a big lift from across the ice: lattice legs and braces, a bigger sheave deck with a walkway and handrail, heavier cables, counterweights that show above the rim, a `height_m` setting; the change is in, no longer a draft: `art/mocks/kit/requests/batch_6/headframe.png` (on a 12 m rim, `height_m` 10), `headframe_v2.png` (`height_m` 16), `headframe_v3.png` (on the flat)): `art/mocks/kit/requests/batch_4/headframe.png`. 18 x 3 x 10 m by default: the span is the piece's length and the beam's top its height (no `span_m`, `h` settings); `drop_m`, `counterweights`. The rim's edge is the piece's -t side. The counterweights stand still high under the rim, so the flat bench hides them. A draft in `field.ron`. Approved 2026-12-09 with the change in. The user chose `height_m: 16` for RIMEWELL; the default stays 10 for other maps.

### KR-059: `call_post`
- **Kind:** new piece
- **What:** a post with a call box, a lamp (lit on power) and a horn or bell.
- **Size / materials:** 0.3 x 0.3 x 2 m. Post `metal_heavy`, box `plastic`.
- **Maps (1):** RIM. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `lamp_post`.
- **Status:** approved 2026-12-09 (batch 4): `art/mocks/kit/requests/batch_4/call_post.png`, `call_post_v2.png` (`sound: bell`, `lit: false`). 0.3 x 0.3 x 2.4 m; a draft in `field.ron`.

### KR-060: `tree_forest_*` setting `topped_at_m`
- **Kind:** new setting on an existing piece
- **What:** the trunk snapped at a height, a splintered end, no crown; the top lying beside it.
- **Size / materials:** 3-12 m. `wood_thick`.
- **Maps (1):** HUL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `tree_snag`.
- **Status:** approved 2026-12-09 (batch 6): `tree_snag` (a piece of its own, not a setting), `art/mocks/kit/requests/batch_6/contact.png`

### KR-061: `log_pile` settings `kind: slash` and `kind: cribbing`
- **Kind:** new setting on an existing piece
- **What:** a long low row of branches (slash), or a stack of squared timbers in crossed layers (cribbing).
- **Size / materials:** 8 x 2 x 0.8 m. Slash `foliage_thin`, cribbing `wood_thick`.
- **Maps (1):** HUL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `log_pile`, `pallets`.
- **Status:** approved 2026-12-09 (batch 6): `log_pile`, `art/mocks/kit/requests/batch_6/contact.png`

### KR-062: `fence_chain_link` setting `on_blocks`
- **Kind:** new setting on an existing piece
- **What:** temporary mesh panels standing in concrete feet (the camp, the gates).
- **Size / materials:** 3.5 x 2 m panels. Mesh `sheet_metal`, feet `concrete`.
- **Maps (1):** HUL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** plain `fence_chain_link`.
- **Status:** approved 2026-12-09 (batch 7): `art/mocks/kit/requests/batch_7/contact.png`; fence_chain_link.png.

### KR-063: `fence_post_rail` settings `wire`, `h` (a deer fence)
- **Kind:** new setting on an existing piece
- **What:** a 2 m deer fence: tall posts, wire mesh, a ladder stile now and then.
- **Size / materials:** 2 m high. Posts `wood_thick`, mesh `sheet_metal` (thin), stile `wood_thin`.
- **Maps (1):** HUL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `fence_post_rail`.
- **Status:** approved 2026-12-09 (batch 6): `fence_deer` (a piece of its own), `art/mocks/kit/requests/batch_6/contact.png`

### KR-064: `chute_canopy`
- **Kind:** new piece
- **What:** an orange drogue canopy draped over tree crowns, its lines hanging. No collision.
- **Size / materials:** 8 x 8 m. `fabric`.
- **Maps (1):** HUL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** none.
- **Status:** approved 2026-12-09 (batch 6): `chute_canopy`, `art/mocks/kit/requests/batch_6/contact.png` A picture of it up in real tree crowns (6-10 m, lines hanging) is owed before any map uses it. The crown-height picture (`art/mocks/kit/requests/detail_pass/pass_3/chute_canopy.png`, foot at 6.6 m) is approved 2026-12-09: maps may use it.

### KR-065: `hive_row`
- **Kind:** new piece
- **What:** a row of box hives on a stand. `count`, `tipped`. Small; only the bee yard uses it.
- **Size / materials:** 4 x 0.6 x 1 m. `wood_thin`.
- **Maps (1):** HUL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `crate_stack`.
- **Status:** approved 2026-12-09 (batch 6): `hive_row`, `art/mocks/kit/requests/batch_6/contact.png` Raised in the detail pass and approved 2026-12-09.

### KR-066: `seabed_crawler`
- **Kind:** new piece
- **What:** a tracked seabed tractor. `kind` flatbed, harvester, dredger; `bogged`, `track_off`, `load`, `dry_cab` (air for one).
- **Size / materials:** 7 x 3 x 3 m. `metal_heavy`, cab `glass_tough`.
- **Maps (1):** LAN. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `truck`.
- **Note:** a tracked vehicle like KR-017; the user may merge the two.
- **Status:** awaiting picture

### KR-067: `dome_rib`
- **Kind:** new piece
- **What:** a curved dome rib or a tube ring section. `kind`, `stacked`, `lying`. Collides.
- **Size / materials:** 8-14 m arc. `metal_heavy`.
- **Maps (1):** LAN. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `hull_plate_torn`.
- **Status:** awaiting picture

### KR-068: `habitat_can` (First Camp)
- **Kind:** new piece
- **What:** a steel cylinder on legs, enterable, with a porch hole in its floor. `length_m`, `portholes`.
- **Size / materials:** 8 x 3.5 x 3.5 m. Shell `metal_heavy`, portholes `glass_tough`.
- **Maps (1):** LAN. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `reef_house`.
- **Status:** awaiting picture

### KR-069: `lashed_crates` setting `load: bale`
- **Kind:** new setting on an existing piece
- **What:** kelp bales in a cargo net.
- **Size / materials:** as the crates. Bales `fabric`.
- **Maps (1):** LAN. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `lashed_crates`.
- **Status:** awaiting picture

### KR-070: `lift_bag`
- **Kind:** new piece
- **What:** a salvage lift bag on a tether. `inflated`, `staked` (as a tent).
- **Size / materials:** 2 x 2 x 2.5 m. `fabric`.
- **Maps (1):** LAN. **Also named by:** HUL.
- **Blocks a build:** no.
- **Fallback:** `tent`.
- **Status:** approved 2026-12-09 (batch 7): `art/mocks/kit/requests/batch_7/contact.png`; lift_bag.png, _v2 (staked), _v3 (flat). The anchor and tether stay without collision.

### KR-071: `coral_table`
- **Kind:** new piece
- **What:** a low frame with coral cuttings and tags.
- **Size / materials:** 3 x 1 x 0.9 m. Frame `plastic`.
- **Maps (1):** LAN. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `rack_bay`.
- **Status:** awaiting picture

### KR-072: `pane_rack`
- **Kind:** new piece
- **What:** dome panes racked on edge on a sled or a trolley. `count`, `broken`. Tough glass: cover.
- **Size / materials:** 3 x 1.5 x 2.4 m. Panes `glass_tough`, frame `metal_heavy`.
- **Maps (1):** LAN. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `rack_bay`.
- **Status:** awaiting picture

### KR-073: `queue_stanchions`
- **Kind:** new piece (Path)
- **What:** posts and belts along a path. Setting `fallen` 0..1.
- **Size / materials:** 1 m high, runs to 30 m. Posts `metal_heavy`, belts `fabric`.
- **Maps (1):** OPA (KR-opaline-02). **Also named by:** CHARTER CROSS.
- **Blocks a build:** no.
- **Fallback:** `railing`.
- **Status:** awaiting picture

### KR-074: `service_cart`
- **Kind:** new piece
- **What:** one cart by `kind`: bell, housekeeping, linen, room service, drinks, tray trolley.
- **Size / materials:** 1.2 x 0.6 x 1.1 m. `plastic`, `sheet_metal`.
- **Maps (1):** OPA (KR-opaline-04). **Also named by:** CHARTER CROSS.
- **Blocks a build:** no.
- **Fallback:** `pallet_jack`.
- **Status:** awaiting picture

### KR-075: `screen_gantry`
- **Kind:** new piece
- **What:** a big outdoor screen on a frame. Setting `glow`. Solid.
- **Size / materials:** 8 x 1 x 5 m. Frame `metal_heavy`, screen `glass`.
- **Maps (1):** OPA (KR-opaline-09). **Also named by:** CHARTER CROSS.
- **Blocks a build:** no.
- **Fallback:** `sign_board` on a `gallery`.
- **Status:** awaiting picture

### KR-076: `cable_sag` setting `chain`
- **Kind:** new setting on an existing piece
- **What:** heavy chain links, taut.
- **Size / materials:** runs of 5-40 m. `metal_heavy`, no collision.
- **Maps (1):** OPA (KR-opaline-12). **Also named by:** Harbour Yard.
- **Blocks a build:** no.
- **Fallback:** `cable_sag`.
- **Status:** awaiting picture

### KR-077: `dish` setting `radome`
- **Kind:** new setting on an existing piece
- **What:** a closed ball, or split open.
- **Size / materials:** 6-12 m ball. `plastic` shell.
- **Maps (1):** OPA (KR-opaline-13). **Also named by:** RIM, SKY.
- **Blocks a build:** no.
- **Fallback:** `dish`.
- **Status:** awaiting picture

### KR-078: `galley_line`
- **Kind:** new piece
- **What:** a run of steel counters, ranges and a hood. `kind` hot, cold, dish, bakery.
- **Size / materials:** 6 x 1 x 2.2 m. `sheet_metal`.
- **Maps (1):** OPA (KR-opaline-14). **Also named by:** CHARTER CROSS.
- **Blocks a build:** no.
- **Fallback:** `console_desk`.
- **Status:** awaiting picture

### KR-079: `banner_drape`
- **Kind:** new piece
- **What:** a hanging fabric banner with text. Blocks sight, not bullets.
- **Size / materials:** 2 x 6 m. `fabric`.
- **Maps (1):** OPA (KR-opaline-15). **Also named by:** CHARTER CROSS.
- **Blocks a build:** no.
- **Fallback:** `sign_board`.
- **Status:** awaiting picture

### KR-080: `skyfoot.fallen_ribbon`
- **Kind:** map-only set piece
- **What:** the lower length of the parted Ribbon 4 lying across the south wall, over the Rim and through Spindle.
- **Size / materials:** hundreds of metres; not sized in the layout. `metal_heavy` spine, `fabric` cladding.
- **Maps (1):** SKY. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** striped box.
- **Status:** awaiting picture

### KR-081: `skyfoot.car_six`
- **Kind:** map-only set piece
- **What:** Car Six, on the fallen ribbon.
- **Size / materials:** a cable car, about 8 x 3 x 3 m. `metal_heavy`, windows `glass`.
- **Maps (1):** SKY. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** striped box.
- **Status:** awaiting picture

### KR-082: `skyfoot.memorial`
- **Kind:** map-only set piece
- **What:** hard hats on the rim rail with a strip of ribbon tied round it, where Ribbon 4 went over the edge. Loose offerings, no cover.
- **Size / materials:** 8 m long. `plastic`, `fabric`; no collision.
- **Maps (1):** SKY. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** striped box.
- **Status:** awaiting picture

### KR-083: `skyfoot.incline`
- **Kind:** map-only set piece
- **What:** rails, a winch house and a shelter on the Rim's slope. Its car is a code mover (`scripted_at`).
- **Size / materials:** about 60 m of rail. Rails `metal_heavy`, house `sheet_metal`, shelter `sheet_metal`.
- **Maps (1):** SKY. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** striped box.
- **Note:** could use KR-013's incline kind.
- **Status:** awaiting picture

### KR-084: `skyfoot.camp_hoist`
- **Kind:** map-only set piece
- **What:** a stuck hoist beside the camp, with a stair.
- **Size / materials:** about 12 m high. `metal_heavy`, `sheet_metal`.
- **Maps (1):** SKY. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** striped box.
- **Note:** could use KR-015.
- **Status:** awaiting picture

### KR-085: `harbour_front.berth0`
- **Kind:** map-only set piece
- **What:** the pen at the quay's east end: a shed, a water slot and the lift's frame. The lift itself is a scripted mover in code.
- **Size / materials:** about 30 x 15 m. Shed `sheet_metal`, frame `metal_heavy`, quay `concrete`.
- **Maps (1):** HAR (KR-harbour_front-08). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `hall_shell`.
- **Status:** awaiting picture

### Later requests

New requests from any map (also CHARTER CROSS, Harbour Yard, FLEET) go here, from `KR-086`.

(none yet)

### KR-086: `cargo_sledge`
- **Kind:** new piece
- **What:** a sledge on two runners with a tow bar and a load (`load`: none, crates, drums, bags, tubes), bare or under a lashed `tarp`; `tipped` on its side with a bare load on the ground beside it. About 14 uses: the Cargo Lines, the pier, the Air Gate's luggage train, the small places.
- **Size / materials:** 5 x 2.2 x 1.6 m. Sledge `sheet_metal`, load `wood_thin`.
- **Maps (1):** RIM (the rebuild, `design/maps/ice_station/STORY_LAYOUT.md` 7 and 14). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `flatrack`.
- **Status:** approved 2026-12-09 (batch 4): `art/mocks/kit/requests/batch_4/cargo_sledge.png` (tarped crates), `_v2` (drums), `_v3` (bags), `_v4` (tubes, tipped), `_v5` (tarped, tipped). A draft in `game/assets/data/kit/field.ron`. The tipped sledge lies further over and spills more of its load since batch 6 (approved 2026-12-09): `art/mocks/kit/requests/batch_6/cargo_sledge.png` to `_v4`. Raised in the detail pass and approved 2026-12-09.

### KR-087: `tent`
- **Kind:** new piece
- **What:** a field tent, `kind` ridge or pyramid, `paint`. Strain Camp. (The tarp lean-to of KR-008 is asked as a setting on this piece; it comes with batch 5.)
- **Size / materials:** 3 x 2.4 x 1.8 m. `fabric`.
- **Maps (1):** RIM (the rebuild, `design/maps/ice_station/STORY_LAYOUT.md` 7 and 14). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `hut_skid`.
- **Status:** approved 2026-12-09 (batch 4): `art/mocks/kit/requests/batch_4/tent.png`, `tent_v2.png` (`kind: pyramid`). A draft in `field.ron`. Raised in the detail pass and approved 2026-12-09 (`detail_pass/before_after_3.png`).

### KR-088: `lifeboat`
- **Kind:** new piece
- **What:** a ship's lifeboat on chocks, under a lashed cover (`tarp`) or open. The lifeboat camp.
- **Size / materials:** 7 x 2.6 x 1.6 m. Hull `plastic`.
- **Maps (1):** RIM (the rebuild, `design/maps/ice_station/STORY_LAYOUT.md` 7 and 14). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `skip`.
- **Status:** approved 2026-12-09 (batch 4): `art/mocks/kit/requests/batch_4/lifeboat.png`, `lifeboat_v2.png` (open). A draft in `field.ron`. Raised in the detail pass and approved 2026-12-09 (`detail_pass/before_after_3.png`).

### KR-089: `scrap_heap`
- **Kind:** new piece
- **What:** a heap of scrap: bent plate, beams, crushed drums, tyres. The Retro Yard.
- **Size / materials:** 4 x 3 x 1.4 m. `sheet_metal`.
- **Maps (1):** RIM (the rebuild, `design/maps/ice_station/STORY_LAYOUT.md` 7 and 14). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `skip`.
- **Status:** approved 2026-12-09 (batch 4): `art/mocks/kit/requests/batch_4/scrap_heap.png`. A draft in `field.ron`.

### KR-090: `scanner_arch`
- **Kind:** new piece
- **What:** a walk-through scanner arch for a checkpoint gate: a frame a player walks through, with a light bar. KR-030 `security_arch` (OPALINE) asks for the same arch with a belt scanner; build them as one piece if that fits.
- **Size / materials:** about 1.2 x 0.6 x 2.3 m. `sheet_metal`.
- **Maps (1):** RIM (the rebuild). **Also named by:** OPA (KR-030).
- **Blocks a build:** no.
- **Fallback:** `skip`.
- **Status:** approved 2026-12-09: `art/mocks/kit/requests/detail_pass/before_after_2.png`.

### KR-091: `notice_board`
- **Kind:** new piece
- **What:** a notice board on two legs, with pinned sheets.
- **Size / materials:** about 1.6 x 0.3 x 2.0 m. `wood_thin`.
- **Maps (1):** RIM (the rebuild). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `skip`.
- **Status:** approved 2026-12-09: `art/mocks/kit/requests/detail_pass/before_after_2.png`.

### KR-092: `boot_brush_rack`
- **Kind:** new piece
- **What:** a boot-brush rack beside a door: a low frame with brushes and a scraper bar.
- **Size / materials:** about 0.9 x 0.5 x 1.0 m. `sheet_metal`.
- **Maps (1):** RIM (the rebuild). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `skip`.
- **Status:** approved 2026-12-09: `art/mocks/kit/requests/detail_pass/before_after_2.png`.

### KR-093: `pylon_lattice` with a `power_line` link
- **Kind:** new piece, with a setting for its line
- **What:** a high-voltage lattice pylon, 25 to 30 m tall, with cross-arms and insulator strings; `wires_m`: catenary conductors to the next pylon on spans of 150 to 250 m; `state` `down` for a crush line (the pylon folded over, its wires on the ground).
- **Size / materials:** about 8 x 8 x 28 m. Legs `metal_heavy`; the lattice passes bullets between its legs; wires no collision.
- **Maps (1):** SKY (lines A, B, D). **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `pole_line`.
- **Status:** approved 2026-12-09 (batch 9): `art/mocks/kit/requests/batch_9/contact.png`; `pylon_lattice.png`, `_v2` (down), `_v3` (wires). Settings `state` (standing, down), `wires_m`, `sag_m`.

### KR-094: `dune`
- **Kind:** new piece
- **What:** a desert sand dune or drift by `kind`: a barchan (a crescent, its slip face in the lee), a drift tail against a wall. Low collision as slopes.
- **Size / materials:** barchan about 14 x 10 x 2.5 m, drift tail about 8 x 4 x 1.6 m. `sand`.
- **Maps (1):** SKY. **Also named by:** KR-025's and other requests' fallbacks.
- **Blocks a build:** no.
- **Fallback:** the map's own ground.
- **Status:** approved 2026-12-09 (batch 9): `art/mocks/kit/requests/batch_9/contact.png`; `dune.png` (barchan), `_v2` (drift).

### KR-095: `sign_board`
- **Kind:** new piece
- **What:** a road and site sign on posts by `kind`: a block number, a district map board, a direction sign. Its `text` comes from the seed; no real brands.
- **Size / materials:** block number about 1.2 x 0.2 x 2.6 m, map board about 2.4 x 0.3 x 2.4 m, direction sign about 3 x 0.3 x 4 m. `sheet_metal` on `metal_heavy` posts.
- **Maps (1):** SKY. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `notice_board`.
- **Status:** approved 2026-12-09 (batch 9): `art/mocks/kit/requests/batch_9/contact.png`; `sign_board.png`, `_v2` (map board), `_v3` (direction). Its words are bars from a seven-bar glyph set (digits, A C E F H L P U, a dash).

### KR-096: `car`
- **Kind:** new piece
- **What:** a small car by `kind` sedan or hatch, with `wrecked`, `doors_open`, `buried` (in sand). The pickup and the service van do not cover it.
- **Size / materials:** about 4.3 x 1.8 x 1.45 m. Body `sheet_metal`, glass `glass`.
- **Maps (1):** SKY. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** `truck` kind pickup.
- **Status:** approved 2026-12-09 (batch 9): `art/mocks/kit/requests/batch_9/contact.png`; `car.png`, `_v2` (hatch, doors open), `_v3` (wrecked), `_v4` (buried). Change asked and in: the sand of the buried car is the same wind-cut, rippled drift (`art/mocks/kit/requests/batch_11/car.png`, `car_v2.png`, and the fence's `buried` stretch in `fence_chain_link.png`), approved 2026-12-09 (batch 11).

### KR-097: `building_shell` (MAP_KIT 3.3 step 3)
- **Kind:** new piece
- **What:** the enterable shell: walls with door and window holes from an `openings` list, a plinth, string courses, a coping. SKYFOOT's Spindle keeps its own buildings until it exists.
- **Size / materials:** a building's box. Walls by `style`.
- **Maps (1):** SKY (the Spindle). **Also named by:** HULLFALL, HOLLOW SUN (their `fill`).
- **Blocks a build:** no.
- **Fallback:** the map's own buildings.
- **Status:** **approved 2026-12-10** (batch 13: `art/mocks/kit/requests/batch_13/contact.png`, `contact_row.png`); out of draft, so maps may place it. `building_shell` (`game/assets/data/kit/buildings.ron`, `vetf_sim::kit::building` for the shell and its collision, `vetf_art::kit::building` for the drawing), under DIRECTION_LOG 76. It grew past the first ask: joined blocks (`form`: box, l, t, u, annex, lean_to, setback), a roof per block (flat with parapet and plant, pitched, hipped, mono, sawtooth, all with eaves), walls by `style`, openings from the `openings` list or placed by `use`, stairs inside and a steel stair outside, `vary` and `seed` so a row differs. Collision is what is drawn: walls with their openings cut, floors, flights, roof slopes. Tested: SKYFOOT's hostel built as one piece (its 25 holes as `openings`, `footprint: "walls"`) collides like its 56 wall pieces; every form, roof and use stays inside its box, in budget, with no fighting faces and no fake cover. SKYFOOT's Spindle and HULLFALL's yards move onto it next

### KR-098: `ropeway_span` (a rope between two towers, with a car on it)
- **Kind:** new piece
- **What:** a ropeway's rope across a gap from a `ropeway_tower` to the far end (an anchor or a second tower), sagging by `sag_m`, with an optional small hand cable-car (`car`: none or hand) hung from it at `car_at` (a share of the span), stuck there. HULLFALL's gauging hut (small place 21): the car hangs about 12 m out over the gorge; it is not a crossing, so the car does not collide with players.
- **Size / materials:** spans 20-80 m; the car about 1.6 x 1.2 x 1.8 m, an open steel basket with a rail, `sheet_metal`; the rope does not collide.
- **Maps (1):** HUL. **Also named by:** none.
- **Blocks a build:** no.
- **Fallback:** none: the gauging hut stands with its tower alone until it exists.
- **Status:** approved 2026-12-09 (batch 11): `art/mocks/kit/requests/batch_11/contact.png`; `ropeway_tower.png` (the span on a tower), `ropeway_span.png` (alone), `ropeway_span_v2.png` (the hand car close). `ropeway_span` (`sag_m`, `far_m`, `car`, `car_at`), in `game/assets/data/kit/woods.ron`. It does not collide and is `see_through`: ropes and an open basket of rails.

### KR-099: `hack_console` (the campaign's console)
- **Kind:** new piece
- **What:** the console a frame hacks in a mission (CAMPAIGN.md 7.1), until now a stand-in of four boxes drawn by the game: a pedestal desk between two cheeks with a sloped control deck (keys, a jog wheel, two levers, a key switch, a stop button, three status lamps), a vent and a hazard band on its front, cooling fins and a conduit behind, a hooded lit screen on its back half. No counter anywhere on it: the screen shows a lock and lines of blocks.
- **Size / materials:** fixed, 0.6 x 1.2 x 1.6 m: the mission prop's own collision boxes (`vetf_sim::campaign::props`: the desk 1.2 x 0.6 x 1.05 m, the screen block on its back half), which the piece's solids are built from. `sheet_metal`.
- **Maps:** every campaign mission (the game draws the mission's consoles from this piece's mesh); any map as dressing. **Asked by:** the coordinator, 2026-12-09.
- **Blocks a build:** no.
- **Fallback:** none needed: the mission prop keeps its id and collision.
- **Status:** approved (the user, 2026-12-09, batch 12): `hack_console` (`game/assets/data/kit/mission.ron`, `vetf_art::kit::mission`), out of draft; the game's mission console is drawn from it (`val_etf/src/campaign/props.rs`)

### KR-100: `beam_pad` (the campaign's beam-up pad)
- **Kind:** new piece
- **What:** the pad a squad beams up from, until now a stand-in drawn by the game: a concrete step with anchor plates and marker studs in its corners, a round steel deck with a hazard ring, six emitter studs and a lit core, a cable ramp back to the post, and the post with a hazard foot, a yellow band, a switch box, rungs, a braced arm and the emitter head that looks down at the pad's middle.
- **Size / materials:** fixed, 4.725 x 4.0 x 2.8 m: the mission prop's collision (the step 4 x 4 x 0.12 m a frame walks onto, the post 0.45 m square and 2.8 m high, 2.5 m behind the pad's middle). Step `concrete`, post `metal_heavy`.
- **Maps:** every campaign mission; any map as dressing. **Asked by:** the coordinator, 2026-12-09.
- **Blocks a build:** no.
- **Fallback:** none needed.
- **Status:** approved (the user, 2026-12-09, batch 12): `beam_pad`, out of draft; the game's mission pad is drawn from it

### KR-101: `drop_pod` (the campaign's drop and respawn pod)
- **Kind:** new piece
- **What:** the pod a frame drops in, until now five Bevy shapes: a scorched heat shield, an octagonal can with a seam and a yellow band, a hatch with a porthole on its frame and step, thruster blocks, grab rails and slit windows on the quarter faces, access panels with vents on its sides, a radiator and a retro pack behind, shock struts down to the shield's rim, a cap with its pack lid, an aerial and a beacon. `hatch` (0 to 1) swings the hatch on its hinge; the game swings the same hatch when the frame steps out.
- **Size / materials:** fixed, 2.3 x 2.3 x 2.9 m (the can a metre in radius, as the stand-in was). In a mission the pods stay scenery that collides with nothing; placed in a map the piece collides as its shield and its can. Shield `metal_heavy`, can `sheet_metal`.
- **Maps:** every campaign mission (the falling pods); any map as a landed pod. **Asked by:** the coordinator, 2026-12-09.
- **Blocks a build:** no.
- **Fallback:** none needed.
- **Status:** approved (the user, 2026-12-09, batch 12): `drop_pod` (`hatch`), out of draft; the game's pods are drawn from it in the cel paints (`val_etf/src/campaign/pods.rs`)

### Note: `rock_bare` (SKYFOOT, 2026-12-09)
SKYFOOT asked for a bare, mossless desert `rock` up to 4 m for outcrops. `rock` is a harbour prop (its schema is written from the prop list), so the variant is its own piece: `rock_bare`, `kind` boulder or outcrop, up to 10 x 6 x 4 m, `concrete`. The boulder (its beds as ledge lines round the rock) is approved 2026-12-09 (batch 11): `art/mocks/kit/requests/batch_11/rock_bare.png`, `_v3` (a 4 m boulder); the piece is out of draft. Change asked on the outcrop (`_v2`, four lumps in a row): one slab-like ridge of layered rock with a clear bedding direction, a steeper face on one side and a dip slope on the other, broken blocks at its foot. Rebuilt so (a cuesta: the beds dip toward -s, the face at +s); its picture is on batch 12 (`art/mocks/kit/requests/batch_12/outcrop_strip.png`). **The outcrop is approved 2026-12-10**; maps may place both kinds.

### Note: the detail pass (2026-12-09)
The user asked for every kit piece at the harbour props' level of detail. Three sheets, all approved 2026-12-09: `art/mocks/kit/requests/detail_pass/before_after.png` (plant vehicles, snowcat, tug, ropeway tower), `before_after_2.png` (bus, coach, low-loader, flatbed, cargo sledge, hive row, culvert, KR-090 to 092) and `before_after_3.png` (mixer, pickup, log and bucket trucks, `tank`, `pipe_run`, `hut_skid`, `lifeboat`, `tent`). New pieces are built to that level from the start.

### Note: `lamp_post` and `floodlight` (RIMEWELL's rebuild)
No new piece: `street_lamp` (8 m by default, sizes from 4 m) is the lamp post, and `light_tower` (a mobile mast, 8.6 m) is the floodlight.

### Note: `road_ribbon` (RIMEWELL's list)
Approved with changes 2026-12-09 (batch 3): it must read as a road. The rework (flush with the ground, worn lanes and tyre tracks, dark asphalt, marker poles as `poles_every_m`, low windrows that taper at its ends) is in; approved 2026-12-09 (batch 4): `art/mocks/kit/requests/batch_4/road_ribbon.png` (12 m, close), `_v2` (40 m), `_v3` (gravel), `_v4` (asphalt, close), `_v5` (asphalt, 40 m). No longer a draft.
