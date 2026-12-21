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
