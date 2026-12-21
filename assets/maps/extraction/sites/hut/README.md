# The Forester's Hut · Landfall Valley

The cabin in the North Woods clearing at (260, 975) and the hunter's high seat at the clearing's edge
(`design/maps/extraction/LAYOUT.md`). Art only, on the collision `build_map_data.py` already emits.

| Art | Collision it covers |
|---|---|
| the cabin: tarred upright boards on a stone footing, a felt roof, the door under its hood, shutters | `hut_bldg_37` |
| the high seat: four poles, the plank floor at 3.4 m | `hut_seat_leg_0..3`, `hut_seat_floor` |

The cabin is a closed solid with a flat top, as the greybox was. Decorative only (no collision): the door hood and
bench, the wood store on the east wall (0.5 m out), the flue, the water butt, the chopping block, and on the seat the
braces, rails, ladder and tin roof (the greybox roof had no collision either).

## What the place says

The forester is out. The board by the door reads "FORESTER OUT ON THE NORTH TRACK · LEAVE WORD AT THE SLUICE
HOUSE"; the axe is still in the block and one window's shutters are folded back. The sluice house has the answer
waiting in its pigeonhole.

## Rebuild and review

As the gas station (`../gas_station/README.md`): `hut.py` writes `hut.blend` here and
`game/assets/maps/extraction/kit/hut.glb` (8 000 triangles); `hut.ron` holds six cameras.

Not done or not checked: play, high quality and the show estate loaded, other lighting styles, lights (the lamp is an
unlit fixture).
