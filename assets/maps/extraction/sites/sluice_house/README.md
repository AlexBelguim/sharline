# The Sluice House · Landfall Valley

The lock-keeper's house at the dike sluice on the east bank and its quay into the river
(`design/maps/extraction/LAYOUT.md`). Art only, on the collision `build_map_data.py` already emits; the jetty, the
X3 call post and the sluice itself (piers, gates, bridge, gatehouse) are untouched and still the map's own.

| Art | Collision it covers |
|---|---|
| the house: two brick floors under a stone band and coping, the office door on the jetty side | `sluice_bldg_103` |
| the quay: a concrete block with a steel edge, bollards, a ladder, the level staff on two faces | `sluice_low_104` |

The house is a closed solid with a flat top, as the greybox was. Decorative only (no collision): the door hood and
bench, the lifebuoy, the bollards (0.4 m), the ladder, tyre fenders and mooring rings on the quay faces.

## What the place says

The river is shut. The keeper's slate by the door lists the level at the sill rising over four mornings (2.1, 2.3,
2.8, 3.4) and ends "ALL GATES SHUT · BY ORDER". In the pigeonhole marked "WORD FOR THE FORESTER" a paper reads "NO
BARGE THIS WEEK · RIVER SHUT": the hut's notice sends callers here.

## Rebuild and review

As the gas station (`../gas_station/README.md`): `sluice_house.py` writes `sluice_house.blend` here and
`game/assets/maps/extraction/kit/sluice_house.glb` (15 000 triangles); `sluice_house.ron` holds seven cameras.

Not done or not checked: play, high quality and the show estate loaded, other lighting styles, lights (the lamps are
unlit fixtures), the waterline against the real river level in play (the green band stops 1.9 m under the quay top).
