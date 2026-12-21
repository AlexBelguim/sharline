# The farm · Landfall Valley

The square farm of `design/maps/extraction/LAYOUT.md`, x 190..270, y 320..388 round its yard on the flat dirt at
z -1.4, and the silo beside it. Art only, on the collision `build_map_data.py` already emits; `collision.json`, loot,
spawns and the yard's three ways in are untouched.

| Art | Collision it covers |
|---|---|
| the south range: the farmhouse (two floors of sashes, front and back doors) and the limewashed dairy | `farm_bldg_31` |
| the west range: five numbered stable doors under a hayloft hatch with its hoist | `farm_bldg_32` |
| the north range: the barn, brick to 4.2 m and weatherboard above, cart doors both sides, hayloft hatches and hoists | `farm_bldg_33` |
| the east range: the machine shed, three sliding doors on one rail (the middle one left ajar) | `farm_bldg_34` |
| the stave silo: steel bands, caged ladder, unloading chute, blower pipe, tin cone | `farm_silo`, `farm_silo_top` |

Every range is a closed solid with a flat top, as the greybox was, so the roofs are tin laid flat behind a coping,
not pitched. Decorative only (no collision): the concrete aprons (20 mm over the yard), the churns, the bench, tap and
bucket, the hoist beams (0.95 m out from the wall at loft height), the silo's ladder, chute and pipe (up to 0.9 m
out), guard stones, downpipes, stains, weeds.

## What the place says

The milk was not collected. Seven full churns stand outside the dairy and two lie tipped; the slate by the door
keeps the tally: "MILK NOT COLLECTED", eleven strokes, "LORRY DID NOT COME · ROAD SHUT" (the closed Old Road of the
gas station's notice). Stable door 1 is chalked "STOCK TURNED OUT", and the note pinned to the farmhouse door reads
"AT THE CHAPEL · BACK FOR MILKING": the chapel at the lane junction is where the household went. No farm or family
is named.

## Rebuild and review

As the gas station (`../gas_station/README.md`): `farm.py` writes `farm.blend` here and
`game/assets/maps/extraction/kit/farm.glb` (55 000 triangles); `farm.ron` holds ten cameras. `build_map_data.py` lists
the site in `ART_SITES` (the silo's two visuals included), and `../strip_greybox.py` takes its greybox triangles out
of an existing `static.glb`.

The brick is drawn large (333 x 113 mm) with a quiet joint on purpose: the game samples these sheets without mip
levels, and true-size courses with pale mortar shimmered into arcs at 30 m in the captures.

Not done or not checked: play, high quality and the show estate loaded, other lighting styles, LODs (drawn whole),
lights (the lamps are unlit fixtures), the open hay barn to the south (`field_canopy_35`, still greybox).
