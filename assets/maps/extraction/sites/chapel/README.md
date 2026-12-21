# The chapel · Landfall Valley

The roadside chapel at the farm-lane junction on the Old Road (`design/maps/extraction/LAYOUT.md`). Art only, on the
collision `build_map_data.py` already emits there: a 6 x 6 x 5 m field block (`field_bldg_105`) with the generator's
smaller `chapel` box inside it and `chapel_roof`'s ridge standing 0.6 m out of its top. The chapel is drawn to that
whole block, so it is square with a flat lead roof behind a cornice and the ridge down the middle.

Decorative only (no collision): the two steps (0.6 m, the generator's ground falls 0.2 m here), the bench on the
west wall, the bell-cote on the front parapet (0.95 m above the top), downpipes, candles.

`build_map_data.py` gains `ART_RECTS` for this: the field block is not a POI, so it is named by its rectangle.

## What the place says

The tablet over the door reads "FOR ALL WHO TRAVEL THE OLD ROAD". The notice beside it, "VALLEY MEETING · HERE AT SIX
· ABOUT THE ROAD", is where the farm's household went ("AT THE CHAPEL · BACK FOR MILKING"); candles have burnt down
on the step.

## Rebuild and review

As the gas station (`../gas_station/README.md`): `chapel.py` writes `chapel.blend` here and
`game/assets/maps/extraction/kit/chapel.glb` (4 600 triangles); `chapel.ron` holds six cameras.

Not done or not checked: play, high quality and the show estate loaded, other lighting styles.
