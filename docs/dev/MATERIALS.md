# Materials and lighting

The look stays ink and cel (`art/STYLE_GUIDE.md`). This page is where each part of it is set, so it can be tuned as
data with the viewer open.

## Lighting

| What | File | Live? |
|---|---|---|
| every map's sun, sky light, fog, sky, grade per LIGHTING STYLE | `game/assets/data/lighting.ron` (shared) | yes (dev build) |
| **one map's own lighting** (a partial override) | `game/assets/maps/<map>/lighting.ron` | yes, next frame |
| lamps of a map | `lights:` in its sector files or prefabs (`MAP_DATA.md`) | yes |
| interior volumes' ambient | `game/assets/data/interiors.ron` | yes (level rebuilt) |

A map's own file changes only what it names, over `base` (its entry in the shared file, else `default`):

```ron
(
    base: "default",
    vibrant: (
        sun: (azimuth_deg: 215.0, elevation_deg: 42.0),     // azimuth clockwise from north
        fog: (start_m: 60.0, end_m: 300.0),
        grade: (exposure_ev100: 10.2, tonemapping: "AgX"),  // enum values as strings
    ),
    bright: (ambient: (brightness: 1400.0)),                  // no bright in the base: starts from its vibrant
)
```

Values out of range are refused (the file is skipped and named in the log; the map keeps the shared lighting). Units:
the comment at the top of `data/lighting.ron`. In the viewer, L cycles the styles and `,` `.` `-` `=` move the sun to
try a direction before writing it down.

Data lights (`lights:`): `kind` point or spot, `intensity` in lumens (the cel maps' lamps: 20 000 to 200 000),
`range_m`, `color_hex` sRGB or `color` linear, spot `yaw_deg` / `pitch_deg` / `angle_deg`, `shadows` (keep a few per
room: the check warns over `shadow_lights`).

## Materials

| What | File |
|---|---|
| blockout paints (colour, roughness, bullet material) | `game/assets/data/builder.ron` `paints` |
| kit pieces' parts and bullet materials | `game/assets/data/kit/*.ron` (`parts: [(name, phys)]`) |
| ground and surface looks | `game/assets/data/surface_look.ron`, `look.ron`, `map_materials` |
| bullet penetration per material | `game/assets/data/penetration.ron` |
| ink outlines | `game/assets/data/ink.ron` |
| decals | `game/assets/decals/decals.ron` |

`game/index/materials.json` lists the ids.

## The test map

`lookdev` (`game/assets/maps/lookdev/`): every paint on a cube and a pillar, every blockout shape, a row of kit pieces,
an open shed and a closed room lit by a shadowed lamp and a spot. `node tools/dev.mjs view lookdev` (cameras
`swatches`, `shapes`, `kit`, `room`, `shed`) or `capture lookdev`.

Not done yet (needs a renderer change, not data): per-material PBR maps (normal, roughness, metallic, AO textures) on
blockouts and kit parts, and a named-material file the kit and the blockouts share. Today a paint is a colour and a
roughness; the kit's own art code chooses its materials.
