# The field structures · Landfall Valley

The six small structures of `layout_build.json` `field_structures` that were still greybox, in one kit scene
(`kit/field.glb`, 13 000 triangles, origin at the map's). Art only, on the collision `build_map_data.py` already
emits; nothing is opened.

| Art | Where | Collision it covers |
|---|---|---|
| the south hide: a boarded tower with watching slits, a hatch and its ladder | (268, 228) | `field_bldg_107` |
| the pump shed: brick, two risers with their valves | (512, 300) | `field_bldg_109` |
| the machine shed: ribbed sheet, one wide sliding door, a wicket | (1000, 790) | `field_bldg_118` |
| the pumping station: render, double doors, a starter cabinet, two risers | (1222, 214) | `field_bldg_119` |
| the sheepfold: a tin roof on four timber posts | (80, 240) | `field_canopy_115_*` |
| the hay barn: a tin roof on four steel posts | (200, 292) | `field_canopy_35_*` |

The hide is a solid 3 x 3 x 5 m block in the collision, so it is drawn closed to the ground, not on legs.
Decorative only (no collision): ladders, risers and valves (0.7 m out), the sliding door's rail, knee braces under
the canopies, downpipes, weeds. `build_map_data.py` names these six by rectangle in `ART_RECTS`.

## What the place says

The pump shed's notice reads "LAND DRAIN · PUMP TO THE DIKE · OFF BY ORDER": the same order that shut the sluice
gates (`../sluice_house/README.md`).

## Rebuild and review

As the gas station (`../gas_station/README.md`): `field.py` writes `field.blend` here and
`game/assets/maps/extraction/kit/field.glb`; `field.ron` holds ten cameras.

Not done or not checked: play, high quality and the show estate loaded, other lighting styles, lights (the lamps are
unlit fixtures). The hay barn's ground falls 0.6 m under it; only its post footings follow that.
