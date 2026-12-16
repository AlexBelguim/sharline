# Prefabs: reusable groups of map items

A prefab is a file of map items (blockouts, kit pieces, props, lights, markers, zones, spawns, loot spots, decals,
other prefabs) in its own frame, placed in a map's dressing by an instance. Format and rules:
`docs/dev/MAP_DATA.md` ("Prefabs"); the engine-free code is `vetf_sim::build_mode::prefab`.

- Shared prefabs: `assets/prefabs/<category>/<id>.ron` (the id is the file name; ids are unique across folders).
- A map's own: `assets/maps/<map>/prefabs/<id>.ron` (replaces a shared prefab with the same id for that map).
- The frame: x along the prefab's length, y across, z up, metres. The origin is where an instance's `position`
  puts it; `yaw_deg` turns it counter-clockwise seen from above. Put the origin at floor level, in the middle of
  the footprint, and say where the front is in `about`.
- Place one: `prefabs: [(id: "wh_office", prefab: "office_small", position: [12, 4, 0], yaw_deg: 90)]`.
  Its children get ids `wh_office/<child>`. `hide: ["plant"]` leaves a child out; `overrides: { "desk":
  (dimensions_m: [1.8, 0.8, 0.75]) }` replaces fields of one.
- Discover them: `game/assets/index/prefabs.json` (`node tools/dev.mjs index`), or the catalog page
  `game/assets/index/catalog.html`.
