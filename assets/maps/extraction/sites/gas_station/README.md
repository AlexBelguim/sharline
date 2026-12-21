# The gas station · Old Road, Landfall Valley

The abandoned station of `design/maps/extraction/LAYOUT.md` ("Abandoned gas station"), at x 1193..1279, y 580..648 on
the flat pad at z 2.9. It was the last POI drawn as greyboxes with the substation, farm, hut, sluice house and chapel.
This pass replaces the greybox art only. Every solid stands on a collision volume `build_map_data.py` already emits,
and `collision.json`, loot, spawns and routes are untouched:

| Art | Collision it covers |
|---|---|
| canopy: felt roof, 0.84 m enamel fascia, plank soffit, four columns on plinths | `gas_canopy_87_roof`, `_post0..3` |
| three pump islands: kerb, two crash blocks, dispenser, bin, fire-sand box | `gas_island_0..2` (4.0 x 1.2 x 1.0 each) |
| shop: plinth, rendered walls, enamel band, shopfront, staff door | `gas_bldg_88` |
| car wash: sheet cladding, two portals with the shutters down | `gas_bldg_89`, `gas_wash_*` |
| price pylon: mast, head frame, name panel, four price panels (one fallen) | `gas_price_pylon` |

Decorative only (no collision): the forecourt slab 20 mm over the pad, stains, lines, the relaid bay, cones, the
tamper and bucket, fill-point lids, the vent stack, drains, downpipes, conduit, weeds, the fallen price panel.

The shop and the car wash are still closed solids, as the greybox was. LAYOUT.md wants tills, a stockroom and a back
office in the shop and an open "shooting tube" through the wash. That is a collision and loot change and was not part
of this pass.

## What the place says

Nobody sells fuel here: the notice by the door sends drivers to the highway services over the overpass, the pylon's
price panels are blank and one has fallen, a hose is torn off pump 3. But one bay under the canopy has new tarmac, a
fresh lane arrow, cones round it and survey crosses on the next slabs: the ROADCREW (ENEMIES C3 lists the gas station
as a stop on their loop) still maintain a forecourt nobody uses. The station's name is `OLD ROAD SERVICES`, after the
road it stands on; no company is invented.

## Rebuild

From the repository root, Blender 5.2 or newer (or `python` with the `bpy` module and Pillow):

```
blender -b --factory-startup --python-exit-code 1 -P assets/maps/extraction/sites/gas_station/gas_station.py
```

It rewrites `gas_station.blend` here and `game/assets/maps/extraction/kit/gas_station.glb` (colour, normal and
roughness/metallic sheets packed in the GLB, one cut-out sign sheet, one soft stain sheet, contact shading as a vertex
colour). Change the generator to keep edits.

`../site_kit.py` holds the helpers every site script shares. The map loads the GLB as a kit scene
(`map_manifest.json` `kit_scenes`). `build_map_data.py` (`ART_SITES`) keeps the
station's collision and no longer draws its greyboxes, so **`static.glb` has to be rebuilt once** (NOTES.md steps 5
and 6). Until then `python assets/maps/extraction/sites/strip_greybox.py` takes the 240 greybox triangles
out of the existing `static.glb` and lists the scene in the manifest; the pictures below were taken that way.

## Review

`gas_station.ron` holds 13 cameras (the forecourt from the road corner and from the road, each building, the pylon,
close-ups of a dispenser, the door, the relaid bay and a shutter, the roofs from above):

```
node tools/dev.mjs run --capture ../assets/maps/extraction/sites/gas_station/gas_station.ron
```

Not done or not checked: play (walking, cover, bullets against the new shapes), the look at high quality and with the
show estate loaded (the cloud captures ran at low quality without it, for memory), night and other lighting styles,
LODs for the scene (23 000 triangles, drawn whole), and no lights were added (the station has no power).
