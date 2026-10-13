# Showhome v3 extension (ShowhomeFull)

Source revision `2026-10-11_finished_homes_footed_fence_paved_courtyards`. Design frame: metres, X east, Y north,
Z up; glTF is `(x, z, -y)`. Built by `build_extension.py` and the modules beside it; staged into the game with
`deploy_extension.py` (extension and its props only; the core's `deploy.py` is left to the core session).

## What is where

| Module | Owns |
|---|---|
| `residential.py` | The three homes: clones from `kit/houses.blend`, party walls finished as a second gable facade (mirrored cladding, trims, frames, a side door and windows, cut through the wall and its collision), contiguous plots, hedges, trees, interior furniture with the window/door check, garden layouts and garden props. |
| `site_ground.py` | Zoned terrain (garden kinds, park, worksite gravel pads, sand, dry dirt) with RGBA blend masks at three scales, edging and kerbs, the brick front wall, the hot-tub deck, the park (stone-clad planter wall, playground on bark, hedges), polygon slabs, deck surfaces (pavers, lawn islands, concrete pour bays, edging strips between them), paver wear (lifted stones cut to the texture's own stone outlines, weed clumps) and decals. |
| `site_fence.py` | The site fence placed panel by panel: mesh panels in concrete or rubber feet, clamped, zig-zag and gaps, blown-over panels, blue tarp runs (torn on some). |
| `apartments.py` | Building stages: 0 finished (brick ground floor, rendered upper floors, glazed windows, parapet, interior walls and floors), 1 part done (first upper floor finished, brick courses half laid above, plinth started), 2 skeleton, 3 open foundation. Scaffolding and edge protection per stage. |
| `worksite.py` | Truck route (lanes the ruts follow), equipment where its work stopped, deck paving zones, the half-poured footing, basement dressing, decal spots. |
| `basement_structure.py` | The garage's one column grid (bays 6.2-9.2 m) with beams under the whole ceiling, services between the beams (duct, cable tray, sprinkler main, conduit), batten rows with real lights (dense and working along the aisles, sparse and mostly dead in the bays, a few tagged `flicker`), exit signs, bay numbers on the columns, wheel stops, wall kerbs, drains, water streaks. |
| `ramp_zone.py` | The vehicle ramp at both ends: portal with canopy and height bar, pay station and swung-open barrier, ribbed ramp, wheel guards, handrails, arrows, bulkhead lights, speed hump; at the foot a sign gantry, a locked fire exit, extinguishers. Everything stays out of the vehicle lanes' 2.4 m proxies. |
| `basement_camps.py` | Cars (alternate bays, burnt, open, on blocks, loose parts), five squatter camps and the raider camp in the open foundation of building 3 (sky above, so the scrap watchtower fits; three ways in) from the props agent's camp kit, with fire and string-light point lights. |
| `apartment_interiors.py` | The finished block: at most three enterable flats per floor (`ENTERABLE`), furnished with sets A/B/C (kitchens on the 60 cm grid, bathrooms, living rooms, bedrooms, lights, loot); every other flat shut (locked door, some boarded, no rooms behind, blinds/curtains/blackout with a solid panel behind its windows); corridor lights, lift doors with call panels, floor plates, mailboxes. |
| `material_yards.py` | The laydown yard (west) and the rebar yard (east) as fight spaces: staggered clusters, lanes with jogs, full/crouch/low cover, container roofs as raised spots, two or three entries; `review_yards.py` draws their cover diagrams. |
| `earthworks.py` | Five pits, each different (benches, shored walls, a machine ramp, pooled water, a collapsed edge; the footing pit unchanged) and seven spoil heaps (dirt, rubble, gravel, topsoil, clay; windrow, cone, hill, tip), rocks and rubble, ladders and pumps. |
| `estate.py` | Estate V2 (DIRECTION_LOG 25/26): seven closed street homes round the core, P1/P2 on the pads facing the street and S1-S5 in a row across the south facing the Old Road, on 26 m plots with gardens that differ (family, let go, landscaped, veg, elderly), picket fronts with gates (a low hedge on the landscaped plots), hedges between the plots, a car on each drive; the green by the Old Road with young trees, benches and lamps. The roads and footpaths are the extraction builder's; `report()['v3_rects_for_the_terrain']` gives it the plots. |
| `build_closed_homes.py` | The closed homes as catalog props (`closed_home_sage`, `_clay`, `_cedar`): the extension's street home with no inside, windows backed by blinds, curtains or blackout (broken ones boarded), locked doors, one convex fill; LOD1 a 4k shell from the home's own collision walls with the cladding, trims, panels and doors. Writes `closed_homes_report.json` (the openings in the prop frame). |
| `render_estate.py` | Review renders of the estate in the extraction map (its kit, terrain and trees through the extraction builder's loaders, both far-field grounds dropped). |
| `build_kit_trees.py` | The terrain agent's tree kit wrapped as catalog props (`kit_tree_*`), its own LOD1 and collision; rebuild when the kit changes. |
| `parking_basement.py` | The shared basement: a matte sealed floor (one continuous UV, a smooth tone drift) and polished even lanes, board-formed walls, dark soffit, formwork columns with hazard bands, line paint, ramp and cores. |
| `build_ext_props.py` | New library props (fence bays and feet, tarp variants, brick pallets, mortar tub, wheelbarrows, cement mixer, formwork stack, generator, light tower, debris, loose pipes, boards and offcuts; garden life under the extension's own ids: `bbq_kettle_grill`, `patio_set_parasol`, `patio_chair_slatted(_tipped)`, `washing_line`, `paddling_pool_ring`, `trampoline_round`, `wheelie_bin_lidded(_tipped)`, `suitcase_roller(_open)`, `compost_bin_cone`; the shared ids belong to the core agent's versions). |
| `_trellis/` | TRELLIS placeholders: an abandoned hatchback with its boot open, excavator, site dumper, mixer truck, telehandler (Krea2 input, TRELLIS.2, the shared vehicle budget pass). |
| `textures/` | The extension's own painted texture families (albedo, normal, ORM, 16-bit height), built by `textures/_src/build_textures.py` from Krea2 raws (`textures/_src/generate_raws.py`, prompts and seeds in `textures/PROVENANCE.json`). |

## 2026-10-13 seam fixes (playtest)

- **Homes standing alone** (the three street homes and the estate's closed homes): `residential.finish_party_wall` now
  also mirrors the gable's corners onto the party side (the printed corner's gable side and its 5 cm round: without them
  the second gable stopped 0.3 m short of both corners, an open slit through the house), and step 3b finishes the
  roof's party end: the gable end's 0.4 m overhang strip (shingles, ridge cap, eave soffits, fascia, gutters) is cut at
  the party line's mirror and mirrored onto the party end, with a matching collision strip
  (`PartyRoof_Overhang*`); the gable's own loft wall, mirrored (`PartyGable_Mirrored`), fills the 15 cm the
  thickened party wall added behind the second gable's cladding. The core's own fixes (joint floors behind the
  cladding, closed barge boards, gutters, the chimney's party face) come with the cloned kit. `../check_shell_leaks.py`
  on a closed home: 68,960 leaking rays of 2.6 M before, 231 after (shingle course edges, corner ends) plus about 5,100
  on the ground slab's sides below z 0, which the terrain covers; the three street homes: 739 of 20.2 M.
- **Basement floor.** The bare floor is one continuous world UV with a smooth tone drift in its vertex colour
  (`parking_basement.floor_tone`) instead of 12 m fields in three shades with their own UV offsets and turns, whose
  edges were straight texture seams and read as a patchwork of lighter and darker blocks. It uses
  `ext_sealed_concrete_matte` (roughness 0.80 mean instead of 0.42); the driving lanes keep their polish on
  `ext_sealed_lane_even` (the lane's broad cloudy tone flattened to about a third, wheel paths and drips kept). Both are
  derived families (`textures/_src/derive_variants.py`, called by build_textures.py); the even lane's vibrant copy is
  made from the lane's vibrant copy by the same function (`derive_variants.vibrant_copy`) under the deployed albedo's
  name. No ORM in maps/showhome_v3/textures_vibrant: the roughness is the same in both TEXTURE STYLEs.
- **Ramp.** The cabin yard's shelving stands beside the workbench (it stood over the ramp's pit). The build asserts
  that no prop at grade stands over the ramp's roof opening or the open foundation (`worksite.props_over_openings`, by
  the props' ground-level collision), and the game test `full_map_props_at_grade_stand_clear_of_the_deck_openings`
  checks the deployed placements the same way.

## Rebuild and check (from the repository root)

```
blender -b --factory-startup -P assets/maps/showhome_v3/extension/build_extension.py -- --skip-props
blender -b --factory-startup -P assets/maps/showhome_v3/extension/build_closed_homes.py
python assets/maps/showhome_v3/extension/verify_extension.py
python assets/maps/showhome_v3/extension/verify_cabin_routes.py
python assets/maps/showhome_v3/extension/deploy_extension.py
cd game && cargo run -p vetf_sim --example build_mode_check -- showhome_v3
```

New props: `-- --only-props id,id` (writes their catalog rows). Review renders:
`render_review.py -- --blend <extension.blend> --out <dir> --views houses,worksite,basement`, sheets with
`review_sheet.py pair <before> <after> <out.jpg>`.

## Pavers

One pattern per zone, all real relief (bevelled stones, recessed dark joints, per-stone tone and tilt, 16-bit height):

| Zone | Kind | Texture |
|---|---|---|
| Apartment courtyard (deck strip x 373.6..394.6) | tumbling-block diamonds; the north end is the worn variant | `ext_paver_diamond`, `ext_paver_diamond_worn` |
| Park paths, cross plaza on the deck | irregular stone slabs; the far park paths and the plaza by the unfinished block are worn | `ext_paver_polygon`, `ext_paver_polygon_worn` |
| Park entrance from the street, the finished block's front door | basket weave | `ext_paver_basket` |
| Garden paths and patios | the core's concrete slab family (blend shader) | `paving_slabs`, `paving_slabs_moss` |
| Construction deck, roads | plain concrete pour bays and gravel only | `ext_concrete_*`, ground blend |

The worn variants share the world-space UVs of their clean pattern, so the stones run on across the change; they add
dirt and moss in the joints, a few missing and cracked stones and stains. Edging strips sit on every boundary
between two surface families. `paver_wear()` lifts a few stones (outlines computed from the same lattice and seeds
as the texture, so they sit exactly on their own bed) and adds weed clumps; stain decals come from
`worksite.paver_decals()`.

## Trees

Garden, park and deck trees are `residential.tree()` (tapered trunk and limbs, runtime foliage lumps). Every
position and species is in data (`residential.TREES`, `site_ground.PARK_TREES`, `worksite.DECK_TREES`), so swapping
them for the shared tree kit means replacing that one function; the lists stay.

## Notes

- Prop ownership: `playground_set` and `raised_green_bed` belong to the props library now
  (`build_communal_props.py` builds only the bench). The park also places the library's see-saw, roundabout, spring
  riders and sandpit. Vehicles are TRELLIS placeholders only.
- No player clips in the extension: the site fence keeps players out with a thin solid sheet in the mesh plane
  (phys `fabric`), so the extraction map's Showhome slot has no invisible walls.

- Interiors are the core's own: `residential.furniture_rows()` reads the furnished rooms from
  `kit/houses_report.json` and moves them with each clone, and the room lights come along. The core builds each home's
  half of a party wall (0.15 m); a standalone clone thickens it outward to 0.30 m before the gable facade is mirrored
  onto it. A mirrored window that would open behind the core's kitchen run or furniture stays closed (solid wall,
  weathered board outside), so no piece of the core's rooms is dropped.
- The houses are cloned from the core's `kit/houses.blend` at build time. When the core session changes the houses
  (interiors, facades), rebuild the extension: the party-wall finish reads the gable wall's own collision to find its
  openings, and the furniture check rejects (and reports) anything that would stand in a new wall or window.
- Krea2 raws are generated without comfy_gen's `--tileable` mirror quilting (it reads as a kaleidoscope on stains and
  tarps); `build_textures.py` makes each raw wrap with a minimum-error quilting cut instead.
- No ambient occlusion is baked yet. `game/assets/data/interiors.ron` sets the basement's indoor ambient to 0.12 now
  that the lamps are in.
- Movable objects stay catalog instances (`placements.generated.json` / `placements.proposed.ron`); the user-owned
  `placements.ron` is never overwritten.
