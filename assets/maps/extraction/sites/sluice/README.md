# The dike sluice · Landfall Valley

Where the river leaves through the dike: the channel's wing walls, six piers, five lifting gates, the gate bridge
with its parapets, and the gatehouse on the crest (`build_map_data.py` `sluice()`). Art only. `sluice.py` reads
`game/assets/maps/extraction/collision.json` and stands every solid on the hull of the same name, so the art cannot
drift from the collision; it builds square in the bridge's frame and the GLB's node carries the bridge's 8 degree turn.

| Art | Collision it covers |
|---|---|
| the wing walls, segment by segment, green to the waterline | `sluice_wall_-1_0..8`, `sluice_wall_1_0..8` |
| six concrete piers with the gates' guide channels and a corbel under the deck | `sluice_pier_0..5` |
| five riveted steel gates, stiffened on one face, rusting towards the water | `sluice_gate_0..4` |
| the deck slab and its jointed walkway | `sluice_bridge` |
| two steel-plate parapets (solid, as the collision is) | `sluice_rail_-1`, `sluice_rail_1` |
| the gatehouse: render, one door, windows over the gates | `sluice_gatehouse` |

Decorative only (no collision): each gate's two winding pedestals with handwheels on the parapet over the gates
(0.4 m deep, so 0.15 m into the walkway), the cross shafts outside it, the gate numbers, the gatehouse's supply box,
lamp and downpipe.

## What the place says

The gatehouse door carries the order the sluice house's slate records: "GATES SHUT · BY ORDER · DO NOT OPERATE". All
five gates are down.

## Rebuild and review

As the gas station (`../gas_station/README.md`): `sluice.py` writes `sluice.blend` here and
`game/assets/maps/extraction/kit/sluice.glb` (11 600 triangles); `sluice.ron` holds seven cameras. It needs
`collision.json` in place first (NOTES.md step 5), and `build_map_data.py` lists it as `SLUICE_GATES` in `ART_SITES`.

Not done or not checked: play, high quality and the show estate loaded, other lighting styles, the look from the
water below the gates, the waterline against the real level in play. The weir upstream (C3) is the same kind of
structure and is still greybox.
