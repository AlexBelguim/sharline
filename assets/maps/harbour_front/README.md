# Berth 01 · West quay

The material study covers five existing paving bays in the combined Harbour Front map. The apron runs from x 0 to 37.5 and y 50 to 62 in design metres. The facing, fenders and coping continue just beyond the north edge. The deck finish sits 14 mm above the collision plane to cover the existing painted lines. Grates, rope and reflectors are decorative.

Four iron bollards, the teal container, the jersey barrier, the pallet stack, the forklift and its load use the existing nine collision volumes. The map's art module in `game/crates/maps/harbour_front/art/src/berth.rs` checks their dimensions and positions and the gatehouse door and window against the simulation. It keeps the original kit if any of them have changed or the new artwork has not loaded. The standalone Harbour Yard uses the original kit throughout.

The dispatch office fits over the existing gatehouse shell. Its ceiling lights live in `game/assets/maps/harbour_front/dressing/west_gate_light.ron`. The paperwork, marked freight and route board tell the story of SCTU 1837 without adding a quest or changing the loot.

## Rebuild the materials

Run this from the repository root with Blender 5.2. It rewrites the packed `berth_one.blend` and the game's `game/assets/maps/harbour_front/berth_one.glb`. Change the generator to keep edits through future rebuilds.

```powershell
& 'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe' -b --factory-startup --python-exit-code 1 -P assets/maps/harbour_front/berth_one.py
```

The GLB contains painted colour with local contact shading, normal maps and packed roughness and metallic maps. The flat signs use a single colour atlas. The local light probe shares the fixed sky capture from the Lisle uplink. The sun, cast shadows and camera angle still affect the real-time result.

## Review

Open `art/mocks/harbour_views/berth_one/index.html` for the matched camera comparison. The west quay views start from the original paving. The gatehouse views start after the first quay pass. The impact views show the subsequent fracture study. These are playtest captures with the separate Lisle uplink and Harbour lighting changes present. The Berth 01 map package includes the ground cracks and reflection textures. The shared uplink model and its rubble belong to the House pod work. A branch with only the Berth 01 package will display its existing extraction prop.

See [the map art brief](ART_BRIEF.md) for a reusable prompt and a guide to the reference shots. The first run after changing the Rust loader needs a development build. Later material edits only need the Blender export and a fresh capture.

```powershell
node tools/dev.mjs test vetf_map_harbour_front_art
node tools/dev.mjs check harbour_front
node tools/dev.mjs build
node tools/dev.mjs run --capture ../assets/maps/harbour_front/berth_one.ron
node tools/dev.mjs run --capture ../assets/maps/harbour_front/west_gate.ron
node tools/dev.mjs run --capture ../assets/maps/harbour_front/impact.ron
```

## Sanderling · C-03

The cold transfer room on the Sanderling's first hatch cover runs from (170, 70) to (179.4, 76.4) at deck height 12.7 m. Approach from the east stairs or follow the cross-deck aisle. The cold store and the desk carry the same SCTU 1837 diversion as the west quay. The sample case on the desk is set dressing. The original pickup beside the desk remains in the simulation.

`cold_chain.py` imports the geometry and material helpers in `berth_one.py`. Run the following from the repository root to regenerate the packed Blender file and `game/assets/maps/harbour_front/cold_chain.glb`. The two overhead lights and the counter lights live in `game/assets/maps/harbour_front/dressing/cold_chain_light.ron`. The four lights share the map's day and night settings.

```powershell
& 'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe' -b --factory-startup --python-exit-code 1 -P assets/maps/harbour_front/cold_chain.py
node tools/dev.mjs check harbour_front
node tools/dev.mjs run --capture ../assets/maps/harbour_front/cold_chain.ron
```

The loader in `game/crates/maps/harbour_front/art/src/transfer.rs` checks the three doorways, two windows and nine original pieces before swapping the artwork. If you move a fitting, update its matching footprint, the Blender source and the capture views together. Run the art tests and build above after changing Rust. Open `art/mocks/harbour_views/cold_chain/index.html` to compare four matched in-game views, including the location on deck.

## Containers, cranes and the ship

Four generators share one way of working: parts in metres built by `Build` (`boxes.py`) and `Rig` (`cranes.py`), painted from one repeating sheet with worn paint, rust, tread plate and hazard stripes. Each writes its `.blend` here and its `.glb` to `game/assets/maps/harbour_front/`. Until a model has loaded, the game shows the kit's drawing of the same thing.

| Script | Holds | Placed by (`game/crates/maps/harbour_front/art/src/`) |
|---|---|---|
| `boxes.py` | 40 and 20 ft containers in eight liveries, near and far versions | `boxes.rs`, wherever the kit would draw a container |
| `cranes.py` | the block's two gantries, the west yard's smaller one, the two quay cranes, spreaders and ropes | `steelwork.rs`, on the moving parts the simulation already has |
| `ship.py` | the Sanderling: hull, decks, holds, crew house, gangways and deck gear | `ship.rs` |
| `trucks.py` | the cab-over tractor (its shell separate, tinted with the truck's colour) and the container trailer | `lorries.rs`, on the port's trucks and the parked trailers |

`ship.py` builds from `ship.json`, the list of every solid, rail and doorway the game has aboard. After a change to the ship's layout the test `the_model_was_built_from_the_ship_the_game_has` fails and writes `ship.json.new`. Put it in the place of `ship.json` and run `ship.py` again. The bow and stern beyond the rails collide as steps under the model's curves (`ends` in `sim/src/layout/sanderling.rs`); change both together. The Cold Chain room, the boxes and what stands in the rooms and holds keep their own art.

```powershell
& 'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe' -b --factory-startup --python-exit-code 1 -P assets/maps/harbour_front/ship.py
node tools/dev.mjs run --capture ../assets/maps/harbour_front/ship.ron
```
