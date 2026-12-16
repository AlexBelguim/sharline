# Map data: sectors, prefabs, lights, markers, data maps

A map's editable content is RON data read at run time: editing it rebuilds no Rust. The code-built part of a map (its
terrain, scripted machinery, raid logic) stays in Rust (`game/crates/maps/<map>/`); the data goes on top of it.

## Files of a map (`game/assets/maps/<map>/`)

| File | What | Who writes it |
|---|---|---|
| `dressing/*.ron` | **sector files**: the map's base layer, merged in name order | agents |
| `dressing.ron` | a single-file base layer (older maps); merged before `dressing/` | agents |
| `placements.ron` | the user's builder edits (F8), on top of the base layer | the builder |
| `placements.proposal.ron` | an agent's proposed builder edits, for the user to accept | agents |
| `prefabs/*.ron` | this map's own prefabs (override shared ones with the same id) | agents |
| `lighting.ron` | the map's own lighting, a partial override (`MATERIALS.md`) | agents |
| `map.ron` | a **data map**'s header (no Rust at all) | agents |
| `viewer_cameras.ron` | the viewer's bookmarks (Ctrl+B) | the viewer |

Named cameras: `game/assets/data/capture/<map>.ron`.

A deathmatch section map (`base: Some("harbour_front")` in its `MapDef`) reads its base map's sectors first.

## A sector file

One area per file (`warehouse.ron`, `yard.ron`, `ship.ron`). Every id must be unique across the whole map (the check
names both files when one is not). Coordinates are the map's **design frame**: x east, y north, z up, metres.
`yaw_deg` is counter-clockwise from east (0 faces east, 90 north).

```ron
(
    schema: 2,
    map_id: "dev_yard",
    sector: (name: "Warehouse", about: "The hall and what is in it."),   // optional header: viewer, index, checks
    pieces: [      // kit pieces (assets/data/kit/, see game/index/kit.json for ids and sizes)
        (id: "wh_hall", kit: "building_shell", position: [50, 45, 0], dimensions_m: [32, 20, 8.5],
         settings: {"roof": "mono", "openings": [("s", 8, 0, "big_door", 5.0, 4.5, 0)]}),
    ],
    blockouts: [   // painted shapes: box, wall, ramp, stairs (steps: n), wedge, cylinder; paints in data/builder.ron
        (id: "wh_ledge", shape: "box", position: [40, 40, 0], dimensions_m: [2, 1, 1], paint: "concrete"),
    ],
    prefabs: [     // prefab instances (below)
        (id: "wh_office", prefab: "office_small", position: [38.2, 51.6, 0], yaw_deg: 0),
    ],
    lights: [      // point or spot lamps; visual only
        (id: "wh_bay_1", position: [42, 40, 7.4], color_hex: "#fff1d6", intensity: 160000, range_m: 16),
        (id: "wh_flood", kind: "spot", position: [60, 40, 7], yaw_deg: 148, pitch_deg: -20, angle_deg: 60, shadows: true),
    ],
    markers: [     // named points: quest, interact, note, cover, sightline ... (reachable: true is walk-checked)
        (id: "wh_quest", kind: "quest", position: [37, 52.8, 0.9], label: "Find the manifest", reachable: true),
    ],
    zones: [       // boxes with settings for systems that read them (interior, no_build, weather ...)
        (id: "wh_inside", kind: "interior", min: [34, 35, 0], max: [66, 55, 8.5], settings: {"ambient": 0.4}),
    ],
    machines: [    // where Rust-driven machinery stands (its mover id), so checks and the viewer know of it
        (id: "crane_a", mover: "crane_a", label: "Dock crane", position: [80, 20, 0]),
    ],
    spawns: [(id: "B1", position: [44, 38, 0], yaw_deg: 90, team: "b")],
    extracts: [(id: "gate", name: "Gate", position: [5, 35, 0], radius_m: 4)],
    // also: instances (glTF props), player_clips, loot_spots, loot_groups, decals, rules, paths, areas, env, seed
)
```

Collision and visuals come from the same entries: a kit piece's solids are its catalog's (`collision:`), a blockout's
are its shape (`collides: false` for decoration), a prop's its catalog's. Lights, markers, zones and machine refs have
no collision.

Only one sector: `node tools/dev.mjs view <map> --sector warehouse --only-sector` (the other sector files are not
loaded; the map's code-built geometry still is).

## Prefabs

A prefab is a reusable group: a room, a rack run, a workstation, a stair. Shared ones live in
`game/assets/prefabs/<category>/<id>.ron`, a map's own in `assets/maps/<map>/prefabs/`. The file name is the id.

```ron
(
    id: "office_small", name: "Small site office", category: "rooms",
    tags: ["office", "interior"], about: "5 x 4 m, door at -y.", size_m: (5.0, 4.0, 2.6),
    // then any sector lists, in the prefab's own frame (origin = where the instance stands, +x = its yaw 0)
    blockouts: [...], pieces: [...], lights: [...], markers: [...], prefabs: [...],   // prefabs may nest (depth 8)
)
```

An instance moves and turns every child, and gives it the id `<instance>/<child>` (nested: `run/bay_2/deck_1`):

```ron
prefabs: [
    (id: "racks_n", prefab: "rack_run", position: [49.5, 53.6, 0], yaw_deg: 90,
     hide: ["bay_2/crates"],                                          // leave children out (by id in the prefab)
     overrides: {"bay_1/deck_1_crates": {"dimensions_m": [1.2, 1.0, 0.8]}},   // change any field of a child
     mode: "extraction"),                                             // match mode for children with none
]
```

A kit piece with `on_ground: true` keeps its height above the ground wherever the prefab stands. Rules, foliage
volumes and loot groups are not allowed inside a prefab yet. Errors (unknown prefab, a loop, hiding or overriding a
child that is not there) name the instance and the prefab.

Find prefabs: `game/index/prefabs.json` (`node tools/dev.mjs index`). Make one from a selection in the builder:
select, then **Ctrl+Shift+P** (`BUILDER_MODE.md`), or write the file by hand.

## Data maps

A map with no Rust: `assets/maps/<id>/map.ron` plus its sector files. It is registered at start-up (game, capture,
viewer, kit_check, map_check), up to 16 of them.

```ron
(
    name: "DEV YARD", about: "...", status: "dev",
    ground: (min: [0, 0], max: [100, 70], z: 0.0, look: Asphalt),   // a flat slab; edge walls round it
    fallback_spawn: [20, 12, 0], fallback_yaw_deg: 45,
)
```

`dev_yard` (a warehouse and a yard, every kind of entry) and `lookdev` (materials and lighting) are the examples.
A data map is not in the PLAY menu; it is for building, previews and tests until a map crate takes it on.

## Live reload, and what it does not do

With a `dev` build (`node tools/dev.mjs build`), the viewer and capture sessions watch the map files. A sector,
prefab or kit change re-applies the layer in place (about a second, the camera stays); `map.ron` and the builder's
files rebuild the level; `lighting.ron` re-reads the lighting only. A file that does not load leaves the last good
layer on screen and logs the file and the error.

A played match (host or client) never swaps its geometry mid-match: a changed file shows from the next match. The
handshake does not compare level geometry between host and client (only the data fingerprint, as a warning), so
everyone in a session must run the same checkout: this is a known limit, not something the reload adds.
