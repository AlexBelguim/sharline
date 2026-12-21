# The substation · Landfall Valley

The substation of `design/maps/extraction/LAYOUT.md`, inside its palisade at x 1113..1201, y 151..235 on the flat yard
at z 3.35. Art only, on the collision `build_map_data.py` already emits; `collision.json`, loot, spawns, the fence and
its two gaps, and extract X4 are untouched.

| Art | Collision it covers |
|---|---|
| twelve precast cells with a roof slab: four transformer cells (T1-T4, louvred double doors, side louvres, a bund drain), eight switchgear cells (F1-F7, AUX: a personnel door and an equipment door) | `substation_low_90..101` (10 x 10 x 2.8 each) |
| the control building: one door under a rain hood, the site's name, the switching log, the alarm sounder and beacon, cable entry, wall condensers | `substation_bldg_102` |

Decorative only (no collision): the covered cable trenches (30 mm over the yard), the open trench and stacked covers
at F3, cones, tape, the extinguisher, earth straps, conduit, downpipes, the low roof vents, stains, weeds.

Every cell is a closed solid, as the greybox was, so each has its bay name on a plate by the doors and painted a
metre high on the other three walls: twelve alike boxes need callouts.

## What the place says

Feeder F3 to Line Junction (the fill's switching station under the power line, NOTES.md zone 6) tripped on a cell
fire. Cell F3's doors are scorched and taped off, a spent extinguisher lies by them, the trench covers in front are
up with the cables bare, and the switching log by the control room door reads "F3 LINE JUNCTION · TRIPPED · CELL FIRE
· ISOLATED AND EARTHED · DO NOT CLOSE · LINE CREW ON THE CIRCUIT". The alarm on the control building's corner is the
one X4's breaker sets off. No company is named: the site is `LANDFALL VALLEY SUBSTATION`.

## Rebuild and review

As the gas station (`../gas_station/README.md`): `substation.py` writes `substation.blend` here and
`game/assets/maps/extraction/kit/substation.glb`; `../site_kit.py` holds the helpers both scripts share;
`substation.ron` holds ten cameras. `build_map_data.py` lists the site in `ART_SITES`, and
`../strip_greybox.py` takes its 552 greybox triangles out of an existing `static.glb`.

Not done or not checked: play, high quality and the show estate loaded, other lighting styles, LODs (24 000
triangles, drawn whole), lights (the site is dead; the lamps are unlit fixtures).
