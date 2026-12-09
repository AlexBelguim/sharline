# MAP_KIT: maps as data (DIRECTION_LOG 63)

A kit of detailed pieces lives in code. Maps live in data. Pictures need no build. Agents, the user and later players
build a map by placing kit pieces and setting them; a live-reloading capture server shows the result in seconds. A
build is needed only for a new kind of piece or a new placement tool.

This doc is the plan the implementation starts from once the crate split lands. It is written against the layout
after the split:

| Crate | Path | Holds |
|---|---|---|
| `vetf_sim` | `game/crates/vetf_sim` | the engine-free core: `build_mode/` (the builder's documents), the map registry, and the new `kit/` (schemas, collision, rules) |
| `vetf_art` | `game/crates/vetf_art` | the shared art library: `harbour/` (`ArtMesh`, `Paint`, `kit`, `props`), and the new `kit/` (the pieces' build code) |
| `vetf_map_<map>` | `game/crates/maps/<map>/sim` | a map's own sim code (terrain, set pieces' collision, movers) |
| `vetf_map_<map>_art` | `game/crates/maps/<map>/art` | a map's own art (set pieces only, once this plan is done) |
| `vetf_maps` | `game/crates/vetf_maps` | the aggregator: every map's registry entry and its own kit pieces |
| `val_etf` | `game/crates/val_etf` | the game: the builder (`build_*.rs`), capture, `dev_reload/` |

Map ids are the code ids (`plumb_line` is SKYFOOT until the rename of DIRECTION_LOG 60 lands; then `skyfoot`).

Read with: `design/systems/BUILDER_MODE.md` (the layer files, proposals, the check), `design/systems/CAPTURE_MODE.md`
(capture, live reload, the capture server), `design/systems/FLEET.md` 9 (procedural worlds), and the request list
`design/maps/KIT_REQUESTS.md`.

## 0. In short

- **A kit piece** is an id, a settings schema and a build function. It draws itself inside a box (or along a path,
  or over an area) and says what collides. About 75 shared pieces come from Harbour and the paused art passes
  (section 2), plus Harbour's 55 props as they are.
- **A map's dressing** is a placements document with two new lists: `pieces` (kit pieces with settings) and `rules`
  (placement tools: scatter, along a path, facade a street, cluster, grid). Rules are expanded at load, the same on
  every machine.
- **Three files per map:** the map's base layer `dressing.ron` (agents write it), the user's layer `placements.ron`
  (the user's edits always win), and `placements.proposal.ron` (agents propose changes to what the user owns).
- **The loop:** edit data, run the check (no build), ask the shared capture server for pictures. Target: under 5 s
  from save to picture for a dressing edit.
- **Requests:** an agent that needs a piece or a tool that does not exist writes a request, uses a `fallback` piece
  meanwhile, and carries on. The piece appears by itself when it lands.
- **No code for map makers:** the builder (F8) gets a KIT tab generated from the same schemas. A map with no code at
  all is a folder of files; FLEET's chunks and prefabs are the same files.

## 1. The kit piece

### 1.1 What a piece is

A piece has two halves, because collision must exist without Bevy (the host, the check, tests) and art must not be in
the sim.

| Half | Where | What |
|---|---|---|
| **The schema** | data: `game/assets/data/kit/<group>.ron`, read by `vetf_sim::kit::Catalog` | id, group, name, how it is placed, size limits, every setting with its default and range, the kind of collision, budgets |
| **The solids** (only for pieces whose collision is not a box) | `vetf_sim::kit::solids` | `fn(&KitCtx) -> Vec<Solid>`: the same `build_mode::blockout::Solid` the blockout pieces use |
| **The art** | `vetf_art::kit` (shared) or a map's art crate (set pieces) | `fn(&mut KitOut, &KitCtx)`: fills an `ArtMesh`, and may add lights and anchors |

```rust
// vetf_sim::kit (engine-free)
pub struct KitCtx<'a> {
    pub size: [f32; 3],            // the piece's box: length (s), width (t), height (z), metres
    pub settings: &'a Settings,    // checked against the schema: every key present, every value in range
    pub seed: u32,                 // from the piece's id and the map's seed: the same on every machine
    pub env: &'a Env,              // the map's wind, snow depth, wetness, biome (map.ron `env`)
    pub detail: Detail,            // Full | Near | Far (Harbour's `kit::Detail`)
    pub path: &'a [[f32; 3]],      // Path pieces: the polyline in the piece's own frame; Area pieces: the outline
}
pub type SolidsFn = fn(&KitCtx) -> Vec<Solid>;
pub static SOLIDS: &[(&str, SolidsFn)] = &[("stair", solids::stair), ("building_shell", solids::building_shell)];

// vetf_art::kit
pub struct KitOut { pub mesh: ArtMesh, pub lights: Vec<LightSpot>, pub anchors: Vec<Anchor> }
pub struct KitArt { pub id: &'static str, pub build: fn(&mut KitOut, &KitCtx, &Local) }
pub static KIT: &[KitArt] = &[ KitArt { id: "snow_drift", build: nature::snow_drift }, /* .. */ ];
```

- A piece builds in its **own frame**: `s` along its length (local +X, its front at `s = len`), `t` across, `z` up
  from its bottom, exactly Harbour's `props` and `kit::Local`. The placement (position, yaw, tilt) is applied
  afterwards, the way HULLFALL's `dress::bake` and LANTERN REEF's `dress::place` do. So every function of the paused
  passes that takes a box (`fn drift(m, a, b)`) becomes a piece with almost no change.
- (The glTF rule "front faces -Y" in `art/STYLE_GUIDE.md` is for Blender assets. Kit pieces follow the builder's
  blockout convention: local +X is the length.)
- A map crate adds its own pieces the same way (`vetf_map_hullfall_art::KIT`); `vetf_maps::all_kit()` joins them.
  Shared ids are bare (`cabin_plank`). Map-only ids carry the map (`hullfall.hull_section`).
- A test in `vetf_maps` holds the halves together: every catalog id has art; every `Solids` piece has a solids
  function; no art without a schema; every setting the art reads is in the schema (the build runs once with a
  recording `Settings`).

### 1.2 The schema, in data

`game/assets/data/kit/nature.ron` (one file per group; `kit.ron` holds the kit-wide numbers):

```ron
(
    pieces: [
        (
            id: "snow_drift",
            name: "Snow drift",
            group: "nature",
            about: "A wind-shaped drift: steep on the lee side, a long tail down wind.",
            place: Box,                                   // Box | Path | Area
            size: (default: (7.0, 3.0, 0.9), min: (2.0, 1.0, 0.3), max: (30.0, 10.0, 3.0)),
            settings: [
                (key: "tail",   kind: Num(default: 0.6, min: 0.0, max: 1.0, step: 0.05), about: "how far the lee tail runs"),
                (key: "crest",  kind: Num(default: 0.35, min: 0.1, max: 0.9, step: 0.05), about: "where the crest sits along the length"),
                (key: "facets", kind: Int(default: 7, min: 4, max: 14), about: "segments along the crest"),
                (key: "paint",  kind: Paint(default: "snow"), about: "the drift's colour"),
                (key: "wind",   kind: Choice(default: "map", of: ["map", "own"]), about: "follow the map's wind or its own yaw"),
            ],
            collision: Box,                               // Box | Solids | Trunk(radius_m: 0.3) | None
            phys: "snow",                                 // what bullets meet (penetration.ron)
            budget_tris: 220,                             // at the default size and Full detail; a test holds it
            wants: ["rimewell", "fleet:crystal_flats"],
        ),
    ],
)
```

Setting kinds: `Num`, `Int`, `Bool`, `Paint` (a palette name), `Choice`, `Text` (a sign's words, a registry mark;
`max_len`), `Range` (a low and a high, for pieces that vary inside themselves) and `List(of: <kind>, max: n)` (a
building's openings). That is all; a new kind is code (builder inspector, check) and so needs a request.

**Every number lives in data.** When a function of the art passes becomes a piece, each hard-coded number in it that
shapes the look (plank course height, rib pitch, window bay, pour height) becomes a setting whose default is the
present constant. The look does not change; the number becomes tunable. Pure construction constants (a 2 cm proud
offset that stops z-fighting) may stay in code, and go to `kit.ron` `trim` when two pieces share them.

### 1.3 Settings in a map's data

A placed piece is a blockout piece with a `kit` id (so position, size, yaw, tilt, lock and mode mean what they mean
in `BUILDER_MODE.md`):

```ron
(id: "rw_yard_drift_04", kit: "snow_drift", position: [412.0, 655.5, 0.0], dimensions_m: [9.0, 3.5, 1.1],
 yaw_deg: 12.0, on_ground: true, settings: { "tail": 0.8, "paint": "snow_blue" }),
```

| Field | Meaning |
|---|---|
| `id` | Stable, unique in the map. Proposals and overrides compare by it. |
| `kit` | The piece's id. An unknown id draws the `fallback` (below) and the check warns. |
| `position`, `dimensions_m`, `yaw_deg`, `tilt_deg`, `collides`, `locked`, `mode` | As for a blockout piece. `dimensions_m` may be left out: the schema's default size. |
| `on_ground` | Default `false`. `true`: `position.z` is an offset from the ground under the pivot, taken again at every load. Terrain changes then never leave pieces floating. |
| `settings` | Only what differs from the schema's defaults. Unknown keys and out-of-range values are errors in the check; at load a bad value falls back to the default and logs. |
| `seed` | Optional. Default: a hash of the map's `seed` and the `id`. Give one to keep a look when the id changes. |
| `fallback` | Optional kit id to draw while `kit` does not exist yet (section 6). |
| `points` / `outline` | Path pieces: `points: [[x, y, z], ..]` and `width_m`. Area pieces: `outline: [[x, y], ..]`. They replace `position` and `dimensions_m`. |

`settings` is a map of text to value (number, bool, text, or a list). The parser is `vetf_sim::kit::Settings`; a
round-trip test holds RON's handling of the mixed values.

### 1.4 Drawing: merged by paint per chunk

As Harbour does (`harbour/mesh.rs`: one mesh per `Paint` for the whole yard), per chunk:

- The map is cut into chunks of `kit.ron` `chunk_m` (start: **64 m**, RIMEWELL's ground chunk and FLEET's world
  chunk). A piece belongs to the chunk of its pivot. Each chunk has one `ArtMesh`, so one Bevy mesh per paint.
- **The piece cache.** A piece's local mesh depends only on (kit id, size, settings, seed, detail, env). That key is
  hashed; equal keys share one built mesh (a hundred jersey barriers build once). The cache lives across reloads.
- **Baking.** The local mesh is transformed into the chunk's `ArtMesh` (positions and face normals; flat shading
  survives a rotation). See-through paints (`GlassClear`) and paints with their own layer keep their own meshes, as
  now.
- **Things stay flat, surfaces take patterns** (DIRECTION_LOG 75; `surface_look.ron`). The surface look's paint table
  names kit paints too (`kit.wood` boards, `kit.rock_sand` rock, `kit.sand` sand, `kit.snow`, `kit.concrete`,
  `kit.render`). A piece that is a thing (a prop, a vehicle, a crate, furniture, a tree's or a pole's wood) is built
  as an object (`ArtMesh::set_flat`): its faces keep their paints' plain colours and no ground cover grows on them.
  The pieces that are surfaces are listed in `vetf_art::kit::SURFACES`: ground pieces (dunes, drifts, rock, heaps,
  road, track), fences and walls, sheds and buildings. Every other piece is an object, so a new piece is flat unless
  it is added to that list; the harbour's props (`yard.ron`) are objects by the harbour's own rule. The flag rides on the vertices and `bake` carries it into the chunk's mesh.
- **Two detail levels per chunk:** `Full` near, `Far` beyond `kit.ron` `far_m` (start: 160 m), switched by Bevy's
  visibility ranges. A piece's `Far` build drops small parts (Harbour's containers already do this). A piece with no
  `Far` code is drawn `Full` at both.
- **Budgets** (`kit.ron`): `chunk_tris_max` (start: 150 000, SKYFOOT's present test), `map_tris_max` per map in its
  header. Every piece's `budget_tris` is checked by a test at its default size, and the check adds up a map's pieces
  per chunk from the schema's cost (`budget_tris` scaled by area for pieces that grow with size) without building a
  mesh. Over budget is a warning in the check and an error in the map's test.
- **A piece's detail and its budget.** Kit pieces are modelled to Harbour's props' standard (`harbour::kit::forklift`,
  `harbour::props`; the shared parts are in `vetf_art::kit::detail`). The detail pass of 2026-12-09 raised these
  budgets, with the user's agreement: `truck` and `plant_vehicle` 3000, `snowcat` 2400, `hive_row` 1800,
  `cargo_sledge` and `ropeway_tower` 1500, `tank` 1300, `hut_skid` and `lifeboat` 1100, `aircraft_tug` 1000,
  `culvert` 900, `pipe_run` 700, `tent` 600. Batch 7 (approved 2026-12-09): `hoist_mast` 2400 (was 1500),
  `furniture_heap` 1600, `cargo_net` 1500, `lift_bag` 1300. Batches 8 to 10 (approved 2026-12-09):
  `pylon_lattice` 3000, `rail_wagon` 2600, `wall_precast` 1800, `rail_track` 1400, `car` 1300, `shade_net` and
  `weighbridge` 1200, `jerrycan_row` and `handcart` 1000, `dune`, `sign_board` and `bicycle` 900, `goal_post` 700,
  `buffer_stop` and `wheelbarrow` 500, `camp_chair` 400, `survey_pillar` 300, `hard_hat` 250. Harbour's own vehicles run 680 to
  1668 triangles.
- **Lights.** A piece returns `LightSpot`s (position, a colour token, a range, `kind: Street | Wall | HighBay |
  Beacon`). They are lit paint first. The map's light pass turns the nearest few into real lights (Harbour's
  `shed_lamp_spots` way); the caps are in `lighting.ron`.
- **Anchors.** A piece may name points on itself (`"wire_l"`, `"wire_r"` on a pylon; `"door"` on a cabin). Path
  rules use them to hang wires between pieces; the builder snaps to them.

### 1.5 Collision

| `collision` | Meaning | Used by |
|---|---|---|
| `Box` | The piece's own box, turned and tilted: the blockout box. No sim code. | props, rocks, drifts, crates, vehicles, containers |
| `Solids` | The piece's solids function gives convex solids (the same settings, so walls have their door holes). | `building_shell`, `stair`, `ramp`, `hull_section`, galleries |
| `Trunk(radius_m)` | An upright cylinder at the pivot; the crown does not collide. | trees |
| `None` | Art only. | trim, wires, ground paint, ferns, lamps overhead |

The art passes' rule becomes a check (`fake_cover`): a `None` piece must be low (under `kit.ron`
`art_only.max_rise_m`, start 0.5), thin (under `max_thick_m`, start 0.3), or overhead (its bottom above
`head_clear_m`, start 2.4). Otherwise it looks like cover that isn't. A `Box` piece's art must stay inside its box
plus `trim_m` (start 0.25): a test measures each piece's mesh bounds at three sizes.

**A material per part (DIRECTION_LOG 65).** A piece's schema lists its `parts`, each with the physical material
bullets meet (`penetration.ron`'s ids): `parts: [(name: "walls", phys: "wood_thin"), (name: "windows", phys:
"glass"), (name: "roof", phys: "sheet_metal")]`. A `Box` or `Trunk` piece is its first part; a `Solids` piece's
function says which part each solid belongs to. Every solid carries its part's material into the level
(penetration and impacts read it). A colliding piece with no part, or a part with no material or an unknown one, is
an error in the check (`invalid_catalog`, `part_no_material`). Every solid has a stable id, `<map>/<piece id>/<part
index>` (and `/<n>` for the part's second solid on), listed with its material and brush in
`AppliedLayer.kit_solids` (the game's `MapLayer.kit_solids`): a glass part is its own solid, so the breakable glass
finds a pane by that id.

## 2. The catalog: the first kit

Sources: Harbour (`vetf_art/src/harbour/`) and the paused passes in `refs/wip/2026-12-08-pre-split`
(`new_maps/<map>/*.rs` there; `game/crates/maps/<map>/art/src/` after the split). Maps: HY Harbour Yard, HF Harbour
Front, HS HOLLOW SUN, SK SKYFOOT, HU HULLFALL, RW RIMEWELL, LR LANTERN REEF, OP OPALINE, CC CHARTER CROSS, FL FLEET
worlds and bases. All shared pieces go to `vetf_art::kit::<group>`.

### 2.1 Buildings (`kit/buildings.ron`, `vetf_art::kit::building`)

| Id | Draws | Settings | Collision | From | Maps |
|---|---|---|---|---|---|
| `building_shell` | An enterable building in its box (DIRECTION_LOG 76): one or more blocks joined at their walls, each with its storeys and its own roof with eaves, gutters and downpipes; walls by style with a plinth, courses at the floors, sills, lintels, frames and shutters; doors with a porch or a canopy, shop fronts with a fascia and an awning, roller doors with bollards, a loading dock, a steel stair outside, chimneys, a parapet's coping and roof plant; floors, flights in a well and a guard inside; a works hall, a shed and any block under a sawtooth roof are open to the roof, on beams or trusses | `footprint` (plot: everything inside the box; walls: the box is the walls), `form` (box, l, t, u, annex, lean_to, setback), `use` (house, terrace, shop, works, office, shed: places the openings by bay when `openings` is empty), `style` (render, brick, plank, ribbed, precast), `colour`, `floors` (0: as many as fit), `floor_h_m`, `wall_m`, `roof` and `wing_roof` (flat, pitched, hipped, mono, sawtooth), `roof_colour`, `wing_floors`, `wing_share`, `depth_share`, `flip`, `pitch_deg`, `eave_m`, `parapet_m`, `bay_m`, `door_side`, `openings` (list: side, at_m, floor, kind, w, h, sill; kinds window, door, big_door, shop, dock), `stairs`, `outside_stair`, `porch`, `chimneys`, `plant`, `vary` and `seed` (a row of the same piece varies in storeys, depth, roof and door bay) | Solids: walls with their openings cut, floors with the stairs' holes, the flights, roof slopes or deck, the stair outside, docks, steps, chimneys, plant | SK `town::fill_buildings` + `dress_building`, HS `dress::wall` + `openings`, RW `station::wall` + `opening` | all |
| `massing_block` | A block nobody enters, with a facade by kind on each face | `facade` (punched, ribbon, shop, blank), `bay_m`, `floor_h_m`, `colour`, `shop_ratio`, `balconies`, `shutters`, `cornice` | Box | SK `town::massing_block` | SK, CC, HF |
| `facade_punched` | Window rows on one face of an existing wall: frames, sills, shutters, window boxes | `bay_m`, `floor_h_m`, `win_w`, `win_h`, `shutters`, `boxes`, `frame` | None | SK `town::punched`, `window`, `shutters`, `window_box` | SK, CC, HS |
| `facade_ribbon` | Ribbon windows with mullions | `floor_h_m`, `band_h`, `mullion_m` | None | SK `town::ribbon` | SK, CC, OP |
| `shop_front` | Glazing, a sign board, a striped awning, a roller shutter | `sign_text`, `board`, `stripe`, `awning`, `shut` | None | SK `town::shop`, `awning`, `sign`, `roller` | SK, CC, HF |
| `door_set` | A framed door: leaf, canopy, lamp | `kind` (plain, canopy, hazard, bulkhead), `open_deg`, `beacon` | None | SK `town::door`, RW `station::opening`, HU `hull::opening` | all |
| `roller_door` | Drum, guide rails, slats | `shut` 0..1, `paint` | None | SK `town::roller`, RW `station::opening` | RW, SK, HS, HY |
| `window_set` | One framed window: mullions, sill, glass | `mullions`, `sill_snow`, `shutters`, `lit` | None | RW `station::opening`, HU `sites::cabin_wall` | all |
| `porthole` | A round lit window with its ring | `r`, `glass` | None | LR `dress::porthole` | LR, OP, HU |
| `roof_flat` | Deck, coping, snow cap | `coping`, `snow`, `paint` | Box | RW `station::flat_roof`, HS `dress::roof` | RW, HS, SK |
| `roof_pitched` | Fascia, standing seams, gutter, ridge | `pitch`, `seam_m`, `overhang_m`, `paint` | Solids | HU `sites::roof`, RW `station::hangar_roof` | HU, RW, SK |
| `roof_kit` | AC units, vents, skylights, air handlers, stacks, a guard rail | `density`, `skylights`, `rail`, `stacks` | None (low) | RW `station::roof_kit`, SK `town::roof_kit`, HS `dress::ac_unit`, LR `dress::skylight`, `stack` | all |
| `cabin_plank` | A whole plank cabin: coursed walls, corner posts, porch, chimney, shutters | `porch`, `chimney`, `door_side`, `course_m`, `wall`, `roof` paints | Solids | HU `sites::cabin_wall`, `cabin_extras` | HU, FL |
| `hut_skid` | A field hut on skids | `body`, `door_side`, `snow` | Box | RW `props::hut` | RW, HS, FL |
| `shed` | A small sheet-metal shed | `paint`, `door` | Box | HS `fill::shed` | HS, SK, HU |
| `reef_house` | A pressure house: ribs, panel seams, a fascia stripe, lit window bands, growth at its foot | `district`, `ribs_m`, `growth` | Box | LR `dress::outer`, `inner`, `roof` | LR |
| `sign_board` | A board with block-letter text | `text`, `board`, `ink`, `w` | None | HS `dress::sign_board`, HU `dress::text`, RW `station::signs` | all |
| `stilt_frame` | Stilts with footings and knee braces, floor girders | `bay_m`, `brace` | Solids | RW `station::stilt`, `landing`, `floor_girders` | RW, LR |

### 2.2 Halls and plant (`kit/halls.ron`, `vetf_art::kit::hall`)

| Id | Draws | Settings | Collision | From | Maps |
|---|---|---|---|---|---|
| `hall_shell` | A big shed: plinth, ribbed cladding or precast panels, a clerestory, a fascia stripe, big doors with sliding leaves | `cladding`, `clerestory_h`, `stripe`, `openings` | Solids | SK `halls::walls`, `sliding_leaves`, HY warehouse | SK, HS, RW, HY |
| `truss_row` | Roof trusses across the span with purlins | `pitch_m`, `depth_m`, `purlins` | None (overhead) | HS `halls::truss`, RW `station::hall_trusses`, SK `halls::inside` | HS, RW, SK, HU |
| `lamp_high_bay` | A lamp hung on its cable (a light) | `drop_m`, `r` | None | HS `halls::hung_lamp` | halls |
| `lamp_wall` | A bulkhead wall lamp (a light) | `tone` (sodium, white, red) | None | HS `halls::wall_lamp`, HU hull lamps | all |
| `gantry_crane` | A standing overhead crane: end trucks, cab, hazard bands | `span_m`, `cab_side` | None (overhead) | HS `halls::crane` | HS, RW, SK |
| `pipe_run` (Path) | Pipes on brackets or saddles, flanges, a valve now and then | `count`, `r`, `paint`, `saddle_m`, `valves` | None, or Box when `r` > 0.3 | HS `fill::pipe`, `valve`, SK `halls`, HU `hull::inside`, LR | all |
| `cable_tray` (Path) | A tray with cables, drops at brackets | `w`, `cables` | None | RW `station::services`, `halls::walls` | RW, HU, HS |
| `wall_fittings` | Fire points, tool boards, switch panels, hose reels along a wall, a dado band and bump rail | `every_m`, `kinds` | None | RW `halls::walls`, `fitting` | RW, HS, SK |
| `chain_hoist` | A hoist hung from a truss | `drop_m` | None | RW `halls::hoists` | RW, HS |
| `floor_marks` (Area) | Lane lines, walkways, zebra, stains, drain channels | `kind`, `paint`, `w` | None | RW `station::floor_lines`, `halls::floor`, SK `town::dashes`, `zebra` | all |
| `rack_bay` | Pallet racking with boxes and wrapped loads | `levels`, `bays`, `fill`, `paint` | Box | HY `kit::piece` (racks), HU cell racks | HY, HF, HU, RW |
| `machine_housing` | A cased machine: ribs, hatches, a ladder | `body`, `ribs_m`, `hatch` | Box | HS `dress::housing`, HU `hull::machine`, `sites::machinery` | HS, HU, RW |
| `turbine_set` | A turbine with flanges and a hatch | `r`, `paint` | Box | HS `halls::turbine` | HS, SK |
| `transformer` | Tank, fins and bushings | `bushings` | Box | HS `fill::transformer`, `bushings` | HS, SK, HF |
| `tank` | A steel or staved tank on legs or lying | `kind` (steel, staved), `lying`, `paint` | Box | HS `fill::tank`, HU `sites::tank`, LR `dress::tank` | HS, HU, LR |
| `console_desk` | A control desk with screens and buttons (no counters of any kind on them) | `screens`, `glow` | Box | HU `hull::console`, HS control gallery | HU, HS, LR |
| `stair` | Stairs with stringers, treads and rails | `style` (steel, concrete, wood), `steps`, `rails` | Solids | RW `steel_stair`, `concrete_stair`, HU `hull::stair`, `sites::wood_stair`, HS `dress::stair` | all |
| `gallery` | A steel or timber deck on posts with bracing and a rail | `style`, `grate`, `rail`, `posts_m` | Solids | HS `dress::grate`, `steel`, HU `sites::timber`, RW `landing` | all |
| `railing` (Path) | Posts, top rail, mid rail | `h`, `paint`, `post_m` | None (thin) | HS `dress::rail`, LR `railing`, HU `sites::rail` | all |
| `conveyor` | A belt on legs with rollers | `incline`, `legs_m` | Box | HU `sites::conveyor`, HS `fill::conveyor` | HU, HS |

### 2.3 Hull and wreck (`kit/hull.ron`, `vetf_art::kit::hull`)

| Id | Draws | Settings | Collision | From | Maps |
|---|---|---|---|---|---|
| `hull_plating` | Plates in staggered courses on a face, seams, a colour band, a registry mark, soot toward a burn | `course_m`, `plate_m`, `band`, `mark`, `burn`, `burn_at` | None (on a wall) | HU `hull::panels`, `tone`, `courses` | HU, LR, OP, FL |
| `hull_breach` | A torn opening: plate teeth, hanging cables, broken frame stubs | `teeth`, `bent_out`, `cables` | None | HU `hull::breach`, RW `station::breach` | HU, RW, LR |
| `hull_ribs` | Frames every few metres inside, red foot-level strips | `pitch_m`, `strip` | None | HU `hull::inside`, RW `station::hold_frames` | HU, RW, OP |
| `hull_plate_torn` | A loose torn plate standing or lying as cover | `band`, `bend` | Box | HU `sites::hull_plate` | HU, FL |
| `cargo_pod` | A cargo pod | `paint`, `open` | Box | HU `hull::pod` | HU, SK |
| `lashed_crates` | Crates under lashing straps | `rows`, `straps` | Box | HU `hull::lashed_crates`, `crate_box` | HU, OP, RW |
| `locker_bank` | A row of lockers | `doors`, `paint` | Box | HU hull interior | HU, RW, OP |
| `lifeboat` | A lifeboat shell | `paint`, `open` | Solids | HU `sites::lifeboat` | HU, OP |
| `boat_hull` | A small beached boat | `paint`, `list_deg` | Box | HS `fill::boat` | HS, HF, LR |

### 2.4 Nature and ground (`kit/nature.ron`, `vetf_art::kit::nature`)

| Id | Draws | Settings | Collision | From | Maps |
|---|---|---|---|---|---|
| `tree_forest_pine`, `tree_forest_spruce`, `tree_forest_broadleaf` | A stocky forest tree round its trunk | `crown`, `tiers`, `lean`, `paint` | Trunk | HU `forest::tree` (`Kind`) | HU, FL |
| `tree_snag` | A burnt trunk with stubs | `stubs`, `soot` | Trunk | HU `forest::snag` | HU, FL |
| `bush` | A low lumpy bush | `lumps`, `top`, `foot` paints | Box (low) | HU `forest::bush`, `sites::bush`, HS `fill::bush`, `lump` | HU, HS, SK |
| `fern`, `stump`, `log_fallen`, `log_pile`, `woodpile` | The forest floor | `r`, `moss`, `count` | None, None, Box, Box, Box | HU `forest::fern`, `stump`, `log`, `sites::fallen_trunk`, `log_pile`, `woodpile` | HU, FL |
| `boulder` | A faceted rock; hoodoo, ridge and outcrop by shape | `shape`, `facets`, `beds` (strata colours), `snow`, `moss` | Box | HS `fill::boulder`, RW `props::boulder`, HU `sites::boulder` | all outdoor |
| `stones` | Ankle-high loose stones round a point | `count`, `r`, `moss` | None (low) | SK `desert::stones`, HU `forest::stone` | SK, HU, HS |
| `snow_drift` | A wind-shaped drift | section 1.2 | Box | RW `props::drift` | RW, FL |
| `ice_block` | A faceted ice block with snow on it | `clarity`, `snow` | Box | RW `props::ice_block` | RW, FL |
| `dune` | A sand dune with a slip face | `slip`, `paint` | Box | SK fill `pl_desert_*_dune` | SK, HS, FL |
| `ground_patch` (Area) | Flat paint on the ground with a soft noisy edge: gravel, blue ice, brine skin, drift, oil | `paint`, `edge_m`, `noise_m`, `rim` | None | RW `surface::fill`, `blue_ice`, `brine`, SK `desert::blob`, HS `fill::wash` | all outdoor |
| `road_ribbon` (Path) | A road or track on the ground: bed, ruts, edge windrows | `half_m`, `ruts`, `windrow`, `paint` | None | RW `surface::ribbon`, `road_bed`, `windrows`, SK `desert::ruts`, `track` | RW, SK, HU, HS |
| `coral` | A branching or brain coral | `kind`, `r`, `paint` | Box (low) | LR `kit::coral` | LR, FL |
| `kelp`, `sea_weed`, `barnacles` | Tall kelp, low weed, growth on a wall's foot | `h`, `blades`, `seed` | None | LR `kit::kelp`, `dress::weed`, `barnacles` | LR, OP |
| `bubble_plume` | A column of bubbles | `spread`, `n` | None | LR `dress::plume` | LR |
| `fire_small`, `glass_shards` | A small fire's logs and glow; shards on the ground | `r`, `count` | None | HU `forest::fire`, `shard` | HU |

### 2.5 Lines and services (`kit/lines.ron`, `vetf_art::kit::lines`)

| Id | Draws | Settings | Collision | From | Maps |
|---|---|---|---|---|---|
| `pylon_lattice` | A lattice pylon with arms and insulators; `fallen` lays it down | `arms`, `fallen`, `paint` | Box (legs) | HS `fill::pylons`, `lattice_up`, `lattice_lying` | HS, SK, HU |
| `power_line` (Path) | Sagging wires between anchors | `wires`, `sag` | None | HS `fill::pylons`, SK `desert::wire`, RW `station::sag`, SK `base::guys` | HS, SK, RW |
| `pole_line` (Path) | Poles with a line and a lamp now and then | `pole_m`, `lamps` | Trunk per pole | RW `station::services` | RW, HU, HS |
| `mast_lattice` | A banded mast with guys | `bands`, `lamp` | Box | HU `sites::lattice`, HS `fill::mast`, LR `dress::mast` | HU, HS, LR, SK |
| `dish` | A dish on a mount | `r`, `tilt` | Box | HU `sites::dish`, HS `fill::dish` | HU, HS, SK |
| `cable_sag` (Path) | One drooping cable | `droop`, `w` | None | HU `dress::cable` | all |
| `fence_chain_link` (Path) | Posts and mesh | `h`, `post_m`, `barbed` | Box per span | HS `fill::chain_link`, HY fence | HY, HF, HS, SK |
| `fence_post_rail` (Path) | Posts and rails | `rails`, `h` | Box per span | HS `fill::post_and_rail` | HS, HU |
| `snow_fence` (Path) | Slatted fence with a drift behind it | `slats`, `drift` | Box per span | RW `props::snow_fence` | RW |
| `lamp_post` | A post with a lamp head (a light) | `h`, `arm`, `tone` | Trunk | HS `dam::lamp_post`, HY `street_lamp` | all |
| `floodlight` | A floodlight mast (a light) | `h`, `heads` | Trunk | RW `station::floodlights` | RW, HS, HY |
| `flag_line` (Path) | Marker flags on poles | `every_m`, `paint` | None (thin) | RW `surface::flag_line` | RW |
| `pavement` (Area) | A raised pavement with kerbs | `kerb_m`, `paint` | Box (low) | SK `town::streets` | SK, CC, HF |
| `bridge_deck` | A deck with joists and rails | `rail`, `planks` | Solids | HU `sites::bridge_deck` | HU, HS |

### 2.6 Yard, cover and vehicles (`kit/yard.ron`, `vetf_art::kit::yard`)

- **Harbour's 55 props, as they are** (`harbour/props.rs` `CATALOG`): a schema entry is generated for each, with
  the prop's own size as default, `collision: Box` and no settings at first. Their ids stay: `reach_stacker`,
  `terminal_tractor`, `service_van`, `light_tower`, `scissor_lift`, `pallet_jack`, `fuel_bowser`, `flatrack`,
  `reefer`, `lashing_cage`, `twistlock_bin`, `tyre_stack`, `life_ring`, `hydrant`, `hose_cabinet`, `water_barrier`,
  `jersey_barrier`, `cones`, `gate_booth`, `boom_barrier`, `bus_shelter`, `street_lamp`, `traffic_light`, `bench`,
  `litter_bin`, `vending`, `ev_charger`, `planter`, `pallets`, `crates`, `drums`, `ibc`, `cable_reel`, `gas_cage`,
  `skip`, `wheelie_bins`, `substation`, `genset`, `site_cabin`, `compressor`, `pipes`, `hvac`, `toilet`,
  `tree_round`, `tree_poplar`, `tree_pine`, `tree_palm`, `tree_blossom`, `tree_young`, `bush_round`,
  `bush_flowering`, `hedge`, `grass`, `agave`, `rock`. This is SKYFOOT's "the id ends in a prop id" trick made a
  field.
- New pieces:

| Id | Draws | Settings | Collision | From | Maps |
|---|---|---|---|---|---|
| `container` | A shipping container | `colour`, `doors_open`, `snow` (drifted in) | Box | HY `kit::container`, RW `props::drifted_container` | all |
| `crate_stack` | Crates on a pallet | `rows`, `tiers`, `snow`, `tarp` | Box | RW `props::crates`, `pallet`, HU `hull::crate_box` | all |
| `drum_group` | Fuel drums on a pallet, one colour per group | `count`, `paint`, `fallen` | Box | RW `props::drum`, HS `fill::drum` | RW, HS, HU |
| `cargo_sledge` | A sledge with a load under a tarp | `load`, `tarp` | Box | RW `props::sledge` | RW |
| `tent` | A ridge tent with guy lines | `paint`, `open` | Box | HU `sites::tent` | HU, HS, FL |
| `scrap_heap` | Bent plate and bars | `count` | Box | HU `sites::scrap` | HU, HS |
| `car` | A small car; `wrecked` removes wheels and glass | `body`, `wrecked` | Box | HS `dress::car`, HU `sites::wrecked_car` | HS, HU, SK, CC |
| `truck` | A cab and a bed or tank | `cab`, `bed`, `kind` (flat, tank, box) | Box | HS `dress::truck`, HU `sites::truck` | HS, HU, SK |
| `snowcat` | A tracked snow vehicle | `body` | Box | RW `props::snowcat` | RW |
| `solar_mirror` | A mirror panel on a post | `tilt`, `vane` | Box | HS `fill::mirror`, `vane` | HS, SK |
| `saw_bench` | The sawmill's bench and blade | - | Box | HU `sites::saw_bench` | HU |

### 2.7 Set pieces (map-only, in the map's art crate, settings in the map's data)

One of a kind. They stay code, but every shaping number moves to the map's data so they reload live:

| Id | What | Settings to move to data | From |
|---|---|---|---|
| `hullfall.hull_section` | A hull section dressed whole: plating outside, frames inside, openings found from the wall pieces | `kind`, `mark`, `rim`, `floors`, `broken`, burn centre and radius, plate pitch | `hullfall/hull.rs` `section`, `Sec` |
| `hullfall.scar_debris`, `hullfall.crater_shards`, `hullfall.listener` | The scar, the crater, the relay | densities, radii | `hullfall/forest.rs`, `listener.rs` |
| `hollow_sun.dam` | The arch dam: pours, joints, streaks, crest road, spillway, stacks, towers | lift 2.5 m, joint 15 m, streak count, crest numbers | `hollow_sun/dam.rs` |
| `hollow_sun.turbine_hall`, `hollow_sun.core_hall` | The two halls' insides (until they are plain `hall_shell` + pieces) | truss pitch, lamp rows | `hollow_sun/halls.rs` |
| `hollow_sun.haul_truck` | The haul trucks | sizes, paints | `hollow_sun/fill.rs` `haul_trucks` |
| `skyfoot.collar`, `skyfoot.lamp_house`, `skyfoot.processional` | The tether base | ring beam heights, guy count, paving pitch | `plumb_line/base.rs` |
| `rimewell.plane` | The ski cargo plane | fuselage stations, wing sweep, snow banks | `rimewell/wreck.rs` |
| `lantern_reef.kittiwake`, `lantern_reef.sea_door` | The wreck and the sea door | plating pitch, list | `lantern_reef/dress.rs` `wreck`, `sea_door` |
| `harbour.quay_wall`, `harbour.crane_rail` | Harbour's quay | already in `harbour_art.ron` | `harbour/kit.rs` |

A set piece that a second map asks for is promoted to a shared piece (section 6.2). Moving things (cranes, the Bow,
the climber, doors) stay code through `scripted_at`; they are not kit pieces in this plan.

**Count:** about 75 shared pieces (some rows hold a small family), 55 props, about 14 set pieces.

## 3. The map data

### 3.1 The files of a map

All under `game/assets/maps/<map>/`, beside `loot.ron`:

| File | Who writes it | Holds |
|---|---|---|
| `dressing.ron`, or a folder `dressing/<zone>.ron` (merged in name order; ids unique across them) | The map's agents, directly. Generators too (`gen_fill.py` writes `dressing/fill.ron`). | The map's **base layer**: pieces, rules, paths, areas, markers. In git. |
| `placements.ron` | The builder (F8) saves here | The builder's own items, as before the kit (`BUILDER_MODE.md`). |
| `placements.proposal.ron` | Agents | A proposal against the builder's file, as in `BUILDER_MODE.md`. |
| `../data/maps/<map>/comments.ron` | The user (pins dropped in the builder), the map's agent (replies) | **Comment pins**, section 5.5. |

**One base layer per map, the agents' (DIRECTION_LOG 64).** There is no user layer on top of it: no overrides, no
`removed` list. The user says what is wrong with a **comment pin** (section 5.5) and the map's agent changes the
base layer. Order at load: the base layer (rules expanded, from phase 4), then the builder's `placements.ron`
beside it as before (its blockout pieces, spawns and props keep working).

All three are the same document type (`vetf_sim::build_mode::Placements`, `schema: 2`), which gains:

```ron
(
    schema: 2,
    map_id: "rimewell",
    seed: 4107,                                  // the map's seed: every piece seed and rule derives from it
    env: (wind_from_deg: 160, snow_m: 0.3),      // the map's weather: one wind every piece and tool reads (optional)
    pieces: [ /* kit pieces, section 1.3 */ ],
    paths: [ (id: "rw_traverse", points: [[120, 80, 0], [400, 300, 0], [760, 520, 0]], width_m: 9.0, tags: ["route", "road"]) ],
    areas: [ (id: "rw_open_snow_n", outline: [[300, 500], [700, 500], [700, 760], [300, 760]], tags: ["open"]) ],
    rules: [ /* placement tools, section 4: from phase 4; a document with rules is refused until then */ ],
    // and everything a schema 1 document holds: blockouts, spawns, extracts, loot_spots, player_clips, instances..
)
```

Schema 1 files load unchanged. `instances` (the 483 glTF props of `props/catalog.json`) keep working for the Showhome
and Wervik maps; they are the old look and are not offered on ink-and-cel maps.

**Who may write the base layer.** While a map is being built (`status: "building"` in its header), its agents write
`dressing/` freely: nobody approves a thousand rocks one by one. When the user marks it `released`, agents switch to
proposals for everything (question 2).

### 3.2 The map's header and its generated parts

`game/assets/data/new_maps/<map>.ron` stays the map's numbers (timers, movers, water, extract rules). It gains a
header and the settings of everything code generates:

```ron
(
    map: (name: "RIMEWELL", size_m: (1000, 800), status: "building", sky: "polar_low_sun", lighting: "rimewell",
          biome: "polar", tris_max: 2_400_000,
          env: (wind_from_deg: 90, snow_m: 0.15, wet: 0.0)),
    terrain: (cell_m: 2.0, seed: 77, base_z: 0.0,
              layers: [ (kind: "noise", scale_m: 180, height_m: 6.0), (kind: "noise", scale_m: 40, height_m: 1.2) ],
              flats: [ (area: "rw_station_pad", z: 1.5, blend_m: 8.0) ],
              cuts: [ (path: "rw_lead_1", depth_m: 2.2, width_m: 6.0) ]),
    set_pieces: [ (id: "rw_plane", kit: "rimewell.plane", position: [540, 410, 0], yaw_deg: 24,
                   settings: { "tail_high_m": 6.5, "snow_bank": 0.8 }) ],
    // .. the map's gameplay numbers as today
)
```

- **Terrain** stays generated by the map's sim code, from this block. Flats and cuts name areas and paths of the
  dressing, so a building's pad moves with it. (Terrain tools for people come later: section 7.)
- **Set pieces** are kit pieces with map-only ids. HULLFALL's crashed hull takes `kind`, `mark`, `rim`, `floors` and
  the burn from here instead of from `hull.rs`'s `sections()` constants.
- A map with no code at all (a user's map, a FLEET chunk) has only this header and its dressing. The registry's
  generic loader builds it: `terrain` + pieces. Its header lives at `maps/<map>/map.ron`.

### 3.3 SKYFOOT's `fill` migrates in three small steps

1. **Move:** `plumb_line.ron` `fill.pieces` becomes `maps/plumb_line/dressing/fill.ron` `blockouts`, byte for byte.
   `gen_fill.py` writes there. Nothing looks different. `fill.hollow` stays in the header.
2. **Name the props:** a piece whose id ends in a prop id (`pl_cov_12_jersey_barrier`, `kit::fill_prop`) is written
   as `(id: "pl_cov_12", kit: "jersey_barrier", ..)` in `pieces`. The suffix rule is deleted from the art.
3. **Fold the walls:** the dozens of wall pieces per building (`pl_sp_hostel_wall_s0`..`e10`, which `town::
   fill_buildings` reads back into holes) become one piece:

```ron
(id: "pl_sp_hostel", kit: "building_shell", position: [217.0, 173.0, -14.0], dimensions_m: [18.0, 14.0, 8.0],
 settings: { "floors": 2, "floor_h_m": 3.5, "wall_m": 0.3, "style": "render", "wall": "teal",
   "openings": [ ("s", 2.9, 0, "window", 1.4, 1.2, 1.0), ("s", 2.9, 1, "window", 1.4, 1.2, 1.0),
                 ("w", 8.6, 0, "door", 1.6, 2.4, 0.0), ("e", 10.9, 0, "big_door", 5.6, 4.5, 0.0) ] }),
```

   The piece's solids function cuts the same wall spans (`town::spans`). A test builds every folded building both
   ways and compares the collision. About 1 000 lines of `fill` become about 40 pieces.

HULLFALL's `hf_fill_*` and HOLLOW SUN's `fill` (whose `fill::one` picks a drawing by the id's words) go the same
way: step 1, then step 2 with the id's word as the `kit` id.

### 3.4 Live reload for every new map

Today `respawn_level_on_change("data/new_maps/")` and `("maps/")` are registered, but the new maps cache their RON
and what they derive from it in `OnceLock`s (`HullfallData::get`, `HollowSunData`, the static pieces, the height
fields), so a capture session rebuilds the same level (HULLFALL BUILD_NOTES, request 10). The fix:

- **One data store.** `vetf_sim::maps::data`: `load::<T>(map) -> Arc<T>` reads `data/new_maps/<map>.ron` from the
  asset folder when one is set (the game, capture, the check) and the embedded copy otherwise (tests). It is cached
  behind an `RwLock`, and `invalidate(map)` drops it. The maps' `OnceLock` data caches are replaced by it.
- **Derived caches are keyed by content.** A height field is cached by the hash of the `terrain` block, the static
  pieces by the hash of what they are built from. A reload that did not touch `terrain` reuses the height field.
- **What a reload rebuilds:**

| Changed file | Rebuilt |
|---|---|
| `maps/<map>/dressing*.ron`, `placements*.ron` | Rules re-expanded; pieces compared by content hash; only the chunks with a changed piece rebuild their meshes; the layer's collision is rebuilt whole (cheap) |
| `data/new_maps/<map>.ron` | Per block: `terrain` (ground meshes and collision), `set_pieces` (those pieces), `env` (every piece that reads it), gameplay numbers (nothing drawn) |
| `data/kit/*.ron` | Every placed piece of a changed id (defaults or ranges changed) |
| `data/harbour_art.ron`, `lighting.ron`, `interiors.ron` | As today |

**As built in phase 2** (`val_etf::dev_reload::scope`): a dressing or kit-catalog change does not rebuild the level
at all. The files are read again and the layer is put on the level where it stands (its collision whole, its meshes
only in the chunks whose pieces changed), with no loading wait. A file that does not parse keeps the last dressing
and says so in the job's `warnings`. `data/new_maps/<map>.ron` invalidates that map's data in the store and
rebuilds the level. RIMEWELL reads its data through the store (`Data::embedded`); its own derived caches
(`raid_plan`, the height field) and the other maps' `OnceLock`s move to `data::derived` with their phase 3/5 lift.
The per-block rows of the table above are for then.

- In a capture session the level rebuilds at once. In a played match it shows from the next match, as today.
- Released builds read the asset folder too (the layer files already do). The embedded copy is for tests.

### 3.5 Everyone needs the same files

As now (`BUILDER_MODE.md`): no network message carries a layer. `build_mode::kit_placements_hash` gains the dressing
files, the kit catalog and `kit.ron` `rules_version`; a join with a different hash is refused with a plain message.
(The hash exists but is not in the handshake yet; this plan wires it.)

## 4. Placement tools

A rule is an item in `rules`. It is expanded into pieces at load by `vetf_sim::kit::expand` (engine-free, so the
host, the clients, the check and the tests agree).

### 4.1 The tools

**`scatter`: fill an area.**

```ron
(id: "rw_open_snow_n", tool: "scatter", area: "rw_open_snow_n", seed: 11,
 pieces: [ (kit: "snow_drift", weight: 5, size: ((4, 2, 0.5), (11, 4, 1.4))),
           (kit: "boulder", weight: 2, size: ((1.5, 1.5, 1.0), (4, 3, 2.6)), settings: { "snow": 0.6 }),
           (kit: "ice_block", weight: 1) ],
 spacing_m: 9.0,                              // the grid the candidates come from; nothing is closer than this
 fill: 0.45,                                  // the share of candidates kept
 falloff: (from: Edge, over_m: 60.0, to: 0.2),      // thin out toward the edge; or from: Point([x, y]) / Path("id")
 mask: (scale_m: 70.0, cut: 0.4),             // a slow noise: clumps and clearings instead of an even scatter
 yaw: Wind(spread_deg: 20.0),                 // Random | Fixed(deg) | Steps(90) | Wind(..) | Face(Point | Path)
 slope_deg: (0.0, 18.0), align: Slope(max_deg: 12.0),   // skip steep ground; tilt with gentle ground (or Upright)
 avoid: [ Routes(3.0), Spawns(8.0), Extracts(10.0), Loot(1.5), Pieces(1.0), Tags(["road"], 2.0) ],
 cover_within_m: 22.0),                       // after the scatter, add cover where an open spot has none this near
```

**`along_path`: lamps, fences, cables, flags.**

```ron
(id: "rw_road_flags", tool: "along_path", path: "rw_traverse", piece: (kit: "flag_line"),
 every_m: 25.0, offset_m: 5.5, sides: Both, stagger: true, face: Path, jitter_m: 0.4, avoid: [ Pieces(0.5) ]),
(id: "hs_mesa_pylons", tool: "along_path", path: "hs_power_line", piece: (kit: "pylon_lattice"), every_m: 80.0,
 link: (kit: "power_line", anchors: ["wire_l", "wire_r"], settings: { "sag": 2.4 }),   // a Path piece between each pair
 fallen: [3]),                                // per-index settings: the fourth pylon lies in the sand
(id: "hy_north_fence", tool: "along_path", path: "hy_fence_n", span: (kit: "fence_chain_link"), span_m: 3.0,
 gaps: [ (at_m: 42.0, width_m: 6.0) ]),       // one continuous Path piece, with a gate gap
```

**`facade_street`: a street of buildings from one line.**

```ron
(id: "pl_market_street", tool: "facade_street", path: [[208, 152], [318, 152]], side: Left, seed: 3,
 lot_m: (9.0, 18.0), depth_m: (12.0, 14.0), floors: (2, 4), floor_h_m: 3.2, gap_m: (0.0, 1.2), setback_m: 2.0,
 styles: [ ("shop", 5), ("punched", 3), ("ribbon", 1) ], colours: [0, 1, 2, 3],
 enterable: (every: 4, kit: "building_shell", doors_to: Street),       // the others are `massing_block`
 pavement: (kit: "pavement", width_m: 2.0), lamps: (kit: "street_lamp", every_m: 22.0)),
```

**`cluster`: a group round a point.**

```ron
(id: "hf_camp_meadow", tool: "cluster", at: [612.0, 340.0], seed: 5,
 centre: (kit: "fire_small"),
 ring: [ (kit: "tent", count: (2, 3), radius_m: (4.0, 6.0), face: Centre),
         (kit: "crate_stack", count: (2, 4), radius_m: (2.5, 7.0)),
         (kit: "stones", count: (3, 5), radius_m: (1.0, 3.0)) ],
 avoid: [ Routes(2.0) ]),
```

**`grid`: rows and columns** (racks, container stacks, parked cars, a mirror field):

```ron
(id: "hs_mirror_field", tool: "grid", origin: [880.0, 610.0], yaw_deg: 15.0, cols: 12, rows: 6, pitch_m: (6.0, 9.0),
 piece: (kit: "solar_mirror"), missing: 0.08, jitter_m: 0.2, stack: (1, 1)),
```

Shared by all tools: `seed`, `avoid`, `slope_deg`, `align`, `on_ground` (default true: every placed piece is dropped
onto the ground or the solid under it), `mode`, and `except: ["<expanded id>", ..]`.

`avoid` reads the document's own markers: `Routes(m)` keeps clear of every path tagged `route`; `Spawns`, `Extracts`,
`Loot` of those markers; `Pieces(m)` of explicit pieces and of rules earlier in the file; `Tags([..], m)` of paths
and areas with a tag; `Water` of the map's water. A map's routes must therefore be in its dressing as paths
(SKYFOOT's nav graph and RIMEWELL's hand lines move there).

### 4.2 Expansion: at load, the same everywhere

- **Order:** rules expand in file order (folder files in name order). Later rules see earlier results.
- **Random numbers:** `vetf_sim::kit::rng`, a small hash-based generator written out in the crate (no `rand`
  defaults, no hash-map order, no platform floats beyond `+ - * /` and `sqrt`). A draw is
  `hash(map seed, rule id, rule seed, candidate, n)`.
- **Stable under edits.** `scatter` takes its candidates from a grid of `spacing_m` cells: one candidate per cell,
  placed and chosen by the hash of the cell. Changing the area, a clearance or the fill adds or removes candidates
  but never moves the others. Expanded ids are `<rule id>#<cell x>_<cell y>` (`#<n>` for the other tools).
- **Explicit beats expanded.** A piece in `pieces` with an expanded piece's id replaces it: that is how one rock is
  moved or re-set without baking the rule ("pin" in the builder). `except` drops one.
- **Versioned.** `kit.ron` `rules_version` is bumped when an expansion's result would change. A snapshot test holds a
  hash of each tool's expansion of a fixed document, so a change cannot slip in unnoticed.
- **Cost:** expansion is arithmetic on a few thousand points; no meshes. `kit_check --expand <map>` prints the counts
  and writes the expanded document to `maps/<map>/.expanded.ron` (ignored by git) for reading.

### 4.3 In the builder

- A rule shows as its outline (an area), its line (a path) or its point, with handles to drag corners and points.
  Its pieces draw as ordinary pieces; selecting one selects the rule and tints its pieces.
- The inspector lists the rule's numbers from the tool's schema (`data/kit/tools.ron`: the same kinds as piece
  settings). Changing one re-expands at once. RESEED draws a new seed. PIN turns the selected expanded piece into an
  explicit one. EXCLUDE adds it to `except`. BAKE turns the whole rule into explicit pieces.
- In a proposal a rule is one item: its outline in green or yellow, and the pieces it would add or remove as ghosts
  (at most `builder.ron` `ghost.rule_max`, start 200; the panel gives the full count).

## 5. The agent loop

```
1. edit   game/assets/maps/<map>/dressing/<zone>.ron            (your map's files only)
2. check  C:/vetf-target/tools/kit_check.exe <map> --plan C:/vetf-target/cap/out/<agent>/<map>/plan.png
3. shoot  node tools/capture_job.mjs --agent <agent> --map <map> --shots yard_n,top
4. look   open the PNGs it prints; fix; go to 1
```

### 5.1 The check, without cargo

`builder_check` (now `cargo run -p vetf_sim --example builder_check`, a trip through the build queue) becomes a small
binary, `kit_check`, built once into `C:/vetf-target/tools/` and rebuilt only when the sim or the kit changes. It
runs in about a second and needs no GPU. It prints the JSON of `BUILDER_MODE.md` plus:

| New rule | Says |
|---|---|
| `unknown_kit` | A kit id that is not in the catalog (a warning when the piece has a `fallback` and an open request; else an error) |
| `setting_unknown`, `setting_range` | A setting key the schema does not have; a value outside its range |
| `size_range` | `dimensions_m` outside the schema's `size` |
| `fake_cover` | An art-only piece that looks like cover (section 1.5) |
| `route_blocked` | A colliding piece inside a path tagged `route` |
| `chunk_budget`, `map_budget` | Triangles over budget, from the schemas' costs |
| `rule_empty`, `rule_starved` | A rule that placed nothing, or under a quarter of its candidates (its `avoid` is too strict) |
| `user_override` | Your base-layer edit is hidden by the user's override |
| `duplicate_id` | The same id in two dressing files |

`--plan <png>` draws a top-down plan with no GPU: footprints coloured by group, paths, areas, spawns, extracts, the
chunk grid with each chunk's triangle estimate. It answers "is it where I meant" before any picture.

### 5.2 The shared capture server

**Built in phase 2** (2026-12-09). Start it once: `cd game && node F:/git/host-agent/tools/with-slot.mjs --gpu-light
--label "capture server" -- cargo run -p val_etf --features dev-reload -- --capture-serve` (no folder: `serve.folder`).
Agents then use `node tools/capture_job.mjs --map <map> --shots <names> --agent <name>` (`--rerun`, `--pins open`,
`--status`, `--stop`). What differs from the table below is marked in it.

One server already runs per machine (the lock in `%TEMP%\vetf_capture\`), takes job files oldest first, re-reads the
data before every job and can rerun a job on a change. For many agents on many maps it gains:

| Change | Why |
|---|---|
| **One known folder:** `C:/vetf-target/cap/jobs` (in `capture/settings.ron` `serve.folder`). | Agents stop guessing who serves where. |
| **`tools/capture_job.mjs`**: writes the job as `<agent>-<name>-<time>.ron`, waits for `done/<same>.result.json`, prints the PNG paths, warnings and times, exits with the capture's code. *As built: it does not start the server (it says how); one agent starts it once.* | One command instead of drop, poll, read. |
| **Per-agent output:** a job with `agent` and no `out` writes to `<settings out>/<agent>/` (`art/mocks/capture/<map>/<agent>/`). *As built: under the map's capture folder, not `C:/vetf-target`, so `map_pins` and the progress report find the pictures.* | No two agents write one file. The repo does not fill with test pictures. |
| **Map affinity:** the server takes the oldest job for the map it has loaded, up to `serve.same_map_streak` (start 4) in a row, then the oldest of all. | Switching maps is the slow part. Fair, and fewer switches. |
| **Kept levels:** up to `serve.keep_levels` (start 2) maps stay built in memory (hidden). *Not built: a level's entities are tied to entering the match state, so two levels cannot stand side by side yet. What is built instead: the level on screen is kept between jobs of one map, and a dressing or kit change is put on it in place (3.4).* | Two agents taking turns pay no rebuild. |
| **Scoped reruns:** a `rerun_on_change` job reruns only when a file of its own map changes (`maps/<map>/`, `data/new_maps/<map>.ron`) or a shared file (`data/kit/`, `lighting.ron`, shaders). At most `serve.reruns_per_agent` (start 2) rerun jobs per agent; a newer one replaces the oldest. | Today any data file reruns every such job. |
| **`status.json` gains** `kit_rev` (*as built: a number that changes with `data/kit/*.ron`, since the catalog reloads live*), `map` (the level loaded), `queue` (the waiting jobs' names) and `last` (the last job, its seconds, whether the level was kept). | Agents see whether a new piece is in the running server, and how long the wait is. |
| **A job for an unknown kit id** renders with the fallback and lists the id under `warnings`. | A missing piece never stops pictures. |
| **`kit_sheet` jobs** (*built: `node tools/capture_job.mjs --kit-sheet <id>,<id> --agent <name>`, or a job file with `map: "kit_bench"` and `kit_sheet: (ids: [..], variants: [{..}], size: .., env: ..)`. `items: [(id: .., settings: {..}, size: .., rim_m: .., lift_m: .., yaw_deg: .., with: [(id: .., at: .., settings: {..}, size: .., yaw_deg: ..)])]` shows pieces each with its own settings: on a block (`rim_m`), raised (`lift_m`), turned (`yaw_deg`: the camera stands behind the piece's left shoulder, so about 200 shows its front), with other pieces beside it (`with`). One picture per piece and variant, and `sheet.png` with the row; the scale figure is a striped 1.8 m post; each picture's note lists the piece's size, settings and its parts' materials. An id the kit does not have draws as the striped box. Not built: a colour key per material part (every piece so far has one part)*)**:** `(kit_sheet: (ids: ["snow_fence"], variants: [{ "drift": 0.2 }, { "drift": 0.9 }]))` renders pieces alone on a neutral bench with a 1.8 m figure for scale. | Request pictures, the builder's thumbnails (`game/assets/kit/thumbs/<id>.png`), the contact sheet in the progress report. |

**Measured (2026-12-09, RTX 5080, RIMEWELL at 1600x900, one shot per job, the server already running; the other
agents' builds were running at the same time):**

| What | Target | Measured |
|---|---|---|
| A dressing edit on the loaded map, from the file's save to the new picture's result (a `rerun_on_change` job) | under 5 s | **1.5 to 1.9 s** (five runs: 1.83, 1.50, 1.56, 1.89, 1.56). The job itself is 1.0 s; the rest is the watcher's poll and debounce (`reload: (poll_s: 0.4, debounce_s: 0.3)`). The level is kept; one chunk is rebuilt. |
| A job on another kept map | under 10 s | **2.8 to 3.0 s**, without kept levels: the other map is loaded cold (HULLFALL 2.79 s, back to RIMEWELL 2.79 s). Kept levels were not built and are not needed at this cost. |
| A cold map load | as a map load takes now | **2.8 s** for the first RIMEWELL job (2.0 s of it is `min_load_s`). |
| A new job on the map already loaded, nothing changed | - | **1.0 s** (waited 1.1 s). |
| A dressing file that does not parse | - | 1.6 s: the picture keeps the last dressing, the result's `warnings` give the parse error. |
| A kit sheet of six pieces (seven pictures) | - | 7.5 s. |
| A picture per open comment pin (two pins) | - | 1.8 s. |

Starting the server is the slow part: a build (3 to 5 minutes when `val_etf` changed) and about 4 s to the first
job. It only needs a restart for code changes, not for data.

Timing targets, as planned (not promises): a dressing edit on a loaded map to a picture in under 5 s;
a job on another kept map in under 10 s; a cold map load as long as a map load takes now.

### 5.3 What still needs a build

| Needs a build | Needs no build |
|---|---|
| A new kit piece or set piece (art code, maybe a solids function) | Placing, moving, sizing, setting any piece |
| A new placement tool, or a new option in one | Every rule and its numbers |
| A new setting on a piece (the code must read it) | A setting's default, range and steps; a piece's size limits; budgets |
| A new setting kind | Paints: a new colour in a map's `paints` or `data/kit/paints.ron` |
| Terrain generator code | Terrain numbers, flats, cuts; set pieces' settings |
| | A whole new map from existing pieces |

Kit builds are batched: the pipeline agent builds `val_etf --features dev-reload` and `kit_check` (through the build
queue), restarts the server, and notes the new `kit_rev` in `KIT_REQUESTS.md`. Map agents never build.

### 5.4 Working in parallel

- One agent per map, or per zone file of a big map (`dressing/north.ron`, `dressing/wreck.ron`): ids start with the
  zone's prefix (`hf_scar_`), and `duplicate_id` catches a slip.
- An agent touches only `maps/<its map>/`, `data/new_maps/<its map>.ron`, its capture file and its BUILD_NOTES. It
  never touches `data/kit/`, another map, or `placements.ron`.
- Shared files have one writer: `data/kit/*.ron` and `vetf_art::kit` belong to the pipeline agent;
  `KIT_REQUESTS.md` is append-only per map section.
- Commit each loadable step, by path (`git add game/assets/maps/hullfall/dressing/scar.ron`), never `git add -A`.

### 5.5 Comment pins (DIRECTION_LOG 64)

The user's way to say "this spot is wrong", in place of a user layer. In the builder (F8), **F9 on a spot** opens
the note box; Enter drops a pin where the cursor points (and still sends the note to Claude's inbox with its
screenshots). Pins are data, per map: `game/assets/data/maps/<map>/comments.ron` (`vetf_sim::kit::pins`): `id`,
`position`, `eye` (where the user stood), `note`, `time`, `status` (`Open` or `Done`) and the agent's `reply`. The
builder lists them (open first) with status and reply; a click flies to one, X deletes it; each stands in the world
as a marker (coral open, teal done). Their numbers are `kit.ron` `pins`.

The map's agent:

```
node tools/capture_job.mjs --map rimewell --pins open --agent rimewell-art     # a picture per open pin: pin_3.png
cd game && cargo run -p vetf_maps --bin map_pins -- rimewell                    # the open pins as JSON, with pictures
cargo run -p vetf_maps --bin map_pins -- rimewell --close pin_3 --reply "sunk the barrier 0.2 m"
```

A change of the comments file reruns that map's `rerun_on_change` jobs only, and rebuilds nothing.

## 6. Kit and tool requests

### 6.1 Asking

When a map needs a piece, a setting or a tool that does not exist, the agent does three things and carries on:

1. **Writes the request** in `design/maps/KIT_REQUESTS.md`, under its map (the format is in that file): who, the
   map, what, why, sample settings, a picture, the placeholder used meanwhile.
2. **Uses the piece by its proposed id, with a fallback:**

   ```ron
   (id: "rw_yard_fence_n", kit: "snow_fence", fallback: "fence_post_rail",
    points: [[400, 655, 0], [424, 660, 0]], settings: { "slats": 9, "drift": 0.7 }),
   ```

   The loader draws `fence_post_rail` (settings it does not know are ignored for a fallback). With no `fallback`
   the piece draws as its box in the `request` paint (hazard stripes), so it shows in every picture.
3. **Makes the picture:** a rough sketch as blockout pieces shot by the capture server, or a `kit_sheet` of the
   nearest existing piece with a note. No image-to-3D and nothing copied from another game: original designs only.

### 6.2 Batching

The pipeline agent reads the list at least twice a day, and at once when five are open:

- **Merge the alike.** RIMEWELL's `snow_fence` and SKYFOOT's `sand_fence` are one piece with a `drift` paint. The
  requests point at the shared id; the agents' data keeps working through `aliases` in the catalog.
- **Prefer a setting over a piece, and a piece over a set piece.** "A cabin with a flat roof" is a `roof` choice on
  `cabin_plank`.
- **Promote.** A set piece a second map asks for becomes a shared piece.
- **Say no with an answer:** "use `crate_stack` with `tarp: true`".
- Each batch gets one line per request in the progress report (`design/progress/index.html`) with its picture.

### 6.3 Approval

**The user approves every request (DIRECTION_LOG 64):** new pieces, new tools, new settings on existing pieces,
merges and fallbacks alike, from the batch line and its picture. The pipeline agent batches and recommends; it
builds nothing before the user's yes. Nothing blocks a map: it uses a stand-in (the `fallback`, or the striped box)
until the piece lands, and a declined request keeps its fallback or the suggested piece.

### 6.4 Landing

A request's states: `open` → `batched` (into which id) → `approved` → `building` → `landed` (commit, `kit_rev`) or
`declined` (why, and what to use). When the piece lands and the server restarts, every map that names the id shows
the real piece: **no map data changes**. The check then reports `fallback_unused` (info) so the agent deletes the
`fallback` field, looks at the picture again and tunes the settings it guessed.

## 7. Map making without code

### 7.1 The builder's KIT tab (first)

- The browser (TAB) gains **KIT** beside BLOCKOUT: groups down the side (Buildings, Halls, Hull, Nature, Lines,
  Yard, Vehicles, this map's set pieces), a grid of thumbnails with names, a search box. Recently used pieces sit on
  the hotbar.
- Placing: pick, point, click. Box pieces drop to the ground with the size handles blockouts have. Path and area
  pieces take clicks for points, Enter to finish.
- The inspector is **generated from the schema**: a slider for `Num` and `Int` (the range and step from data), a
  switch for `Bool`, swatches for `Paint`, a row of buttons for `Choice`, a text box for `Text`, a small list editor
  for `List`. No piece needs its own UI code. Every change rebuilds only that piece.
- A **TOOLS** tab holds the placement tools (section 4.3).
- Editing a base-layer item writes an override into the user's file; the item shows a small "edited" mark and RESET
  puts the map's own back.
- BUILD needs a solo host, as today.

### 7.2 The roadmap to a full map maker

| Step | What | Depends on |
|---|---|---|
| **New map** | NEW MAP in the console: a name, a template (size S 250 m, M 500 m, L 1 000 m; sky; biome; lighting preset). It writes `maps/<id>/map.ron` and an empty dressing; the registry lists data-only maps by scanning `maps/*/map.ron`. | The generic loader (3.2) |
| **Terrain tools** | Raise, lower, smooth, flatten to a height, ramp between two points, and paint (ground paints by brush; cliffs paint themselves by slope). Stored as `maps/<id>/terrain.r16` (a 16-bit height grid at `cell_m`) plus a paint grid; the generator block becomes "start from". | A heightfield that reloads by region |
| **Markers** | Spawns (there), extracts (in the document, not yet in the editor), loot (the LOOT tab), then switches, doors, key items, boss spawn and patrol points, machine zones, container spots, routes: placed as markers and linked by id ("this switch opens that door"). | The raid code reading markers instead of map code |
| **Lighting presets** | A list from `lighting.ron` (polar low sun, desert noon, night city, underwater, overcast) with sliders for fog distance and sun angle. The game has no time of day; a preset is a fixed look. | - |
| **Pre-play checks** | PLAY is offered when the check has no errors: today's rules, section 5.1's, and reachability (every spawn reaches every extract; FLEET 9.6's reach, way out, spawn safety, cover and sight-line rules). The panel lists each problem with a button that flies there. | The flood check, shared with FLEET |
| **Sharing** | A map is its folder. EXPORT writes `<id>.vetfmap` (a zip of the folder; data only, no code). IMPORT checks it strictly (unknown fields refused, every range checked, size caps) before anything loads. The header carries the `kit_rev` it was made with. Later: the host sends the map to joiners (question 8). | The hash in the handshake (3.5) |

**The compatibility promise that sharing needs:** a kit id is never removed or repurposed (a rename leaves an
alias); a new setting always has a default that draws the old look; `rules_version` keeps old expansions available
for maps that name an old version. Tests hold a small museum of old documents that must still load and hash the same.

### 7.3 FLEET uses the same pieces and the same files

- **A world chunk** (`game/assets/fleet/chunks/<biome>/<id>.ron`, FLEET 9.2) is a dressing document for a 64 m
  square (the kit's chunk size, on purpose) plus a height patch, edge sockets and tags. It is made on the chunk
  bench with the same builder.
- **Worldgen** (`vetf_sim::fleet::worldgen`) stitches chunk documents (a translation of every piece and rule), then
  runs the **biome's rules**: `scatter` and `cluster` rules in `fleet/worlds/biomes.ron`, expanded with the world
  seed by the same `vetf_sim::kit::expand`. "Cover within 15-25 m of any open cell" is `cover_within_m`. Only the
  seed and the versions cross the wire, as FLEET says.
- **Base buildings** (`game/assets/fleet/prefabs/`) are documents of kit pieces; `vetf_sim::fleet::layer` places
  them on the grid.
- **The six biomes' props** (crystal spires, mushroom caps, glass arches, bone ribs, root arches, basalt columns)
  are kit requests like any other, one batch per biome, in a `biome_<name>` group.

## 8. Implementation plan

Estimates are agent-hours of one capable agent, including waiting on builds (still about a third of the time after
the split) and the pictures. They are honest guesses, not promises; a range is given where the unknowns are real.

### Phase 0: land the paused work (not this plan's agent)

The four art passes' work (`refs/wip/2026-12-08-pre-split`, 40 files, about 14 600 lines) is re-applied on the split
layout (`new_maps/<map>/x.rs` → `game/crates/maps/<map>/art/src/x.rs`), the passes finish and commit. The pipeline
agent starts phase 1 in parallel and touches no map crate until that map's pass has committed.

### Phase 1: the kit core (16-22 h)

**Smallest first step:** one line `(id: "rw_test", kit: "jersey_barrier", position: [..])` in
`maps/rimewell/dressing.ron` shows in a capture and stops a player.

- `vetf_sim/src/kit/`: `mod.rs` (`Settings`, `Value`, `KitCtx`, `Env`), `catalog.rs` (the schema, loading
  `data/kit/*.ron`, validation), `piece.rs` (the placed piece), `solids.rs`, `check.rs` (the new rules).
- `vetf_sim/src/build_mode/`: `Placements` gains `pieces`, `paths`, `areas`, `rules`, `removed`, `seed` (schema 2);
  `layer.rs` loads the base layer and the user's on top; `EditableItem` gains the piece (move, size, settings,
  proposals, undo work as for blockouts).
- `vetf_art/src/kit/`: `mod.rs` (`KitArt`, `KitOut`, the registry), `draw.rs` (chunks, the piece cache, baking),
  `props.rs` (the 55 props as pieces). `vetf_maps`: `all_kit()`.
- `val_etf/src/build_layer.rs` draws kit pieces through `vetf_art::kit::draw`; the placeholder paint.
- Data: `data/kit/kit.ron`, `data/kit/yard.ron` (generated from `props::CATALOG` by a test, then kept by hand).
- Tests: settings round-trip (RON → `Settings` → RON, every kind); schema validation (defaults inside ranges, ids
  unique); the halves agree (1.1); each prop piece's mesh equals `props::mesh`; a `Box` piece's collision equals the
  blockout box; schema 1 documents load unchanged; the user's layer beats the base layer.

### Phase 2: live reload and the shared server (10-14 h)

**Smallest first step:** RIMEWELL's data goes through `maps::data::load`; saving `rimewell.ron` changes the next
capture.

- `vetf_sim/src/maps/data.rs` (the store); the five maps' `data.rs` and terrain caches move to it
  (`game/crates/maps/<map>/sim/src/`).
- `val_etf/src/dev_reload/picture_data.rs`: per-file rebuild scopes (3.4); `draw.rs` diffs pieces by hash.
- `val_etf/src/capture/serve.rs` and `capture.rs`: the known folder, map affinity, kept levels, scoped reruns,
  `status.json`, `kit_sheet`. `tools/capture_job.mjs`.
- `kit_check` as a binary (`game/crates/vetf_sim/src/bin/kit_check.rs`), with `--plan` and `--expand`.
- Tests: `invalidate` drops and reloads; an unchanged `terrain` block reuses the height field (a counter); a
  one-piece edit rebuilds one chunk; `next_job` honours affinity and age; reruns are scoped.
- Measure the three timings of 5.2 and write them here.

### Phase 3: the first lifted pieces, RIMEWELL's open ground (16-24 h)

**Smallest first step:** `snow_drift` as a piece, its mesh hash equal to `props::drift` for the same box.

- Lift, by `git mv` into `vetf_art/src/kit/<group>/` so history stays: RIMEWELL `props.rs` (drift, boulder,
  ice_block, crates, drum, sledge, hut, snow_fence, snowcat, drifted container), then `bush`, `stones`,
  `tree_forest_*`, `tree_snag`, `log_*`, `fence_*`, `container`, `car`, `truck`, `tent`. About 25 pieces.
- For each: constants → settings with the present value as default; a schema entry; a golden test (the old function
  and the piece give the same mesh for three boxes) until the old call sites are gone; a `kit_sheet` thumbnail.
- RIMEWELL's open-ground pieces move from code to `maps/rimewell/dressing/open.ron` (explicit pieces first).
  Standard shots before and after must match by eye and by a pixel difference under `capture/settings.ron`
  `compare.max_diff` (new).
- Tests: every piece within its `budget_tris`; bounds inside the box plus trim; `fake_cover` clean on RIMEWELL.

### Phase 4: placement tools (14-20 h)

**Smallest first step:** a `scatter` of boulders over one rectangle expands to the same ids and positions twice.

- `vetf_sim/src/kit/rules/{scatter,along_path,cluster,grid}.rs`, `rng.rs`, `expand.rs`; `data/kit/tools.ron`.
- `avoid` against markers, paths and pieces; `on_ground` and `align` against the level's ground.
- The builder draws rule outlines and expanded pieces (read-only at first; editing is phase 6).
- RIMEWELL's open snow becomes two or three `scatter` rules and the flag line an `along_path`, replacing phase 3's
  explicit list where a rule reads better.
- Tests: determinism (the same document expands to the same bytes on repeat and across threads); the snapshot hash
  per tool; stability (shrinking an area moves no surviving piece); `avoid` distances hold for 200 seeds; explicit
  beats expanded; `except`; `cover_within_m` reaches its target or reports `rule_starved`.

**As built (2026-12-09).** The code is `vetf_sim::kit::{rules, expand, rng, path_solids}`, the numbers are
`data/kit/tools.ron`, the tests are `kit/rules/tests.rs`. What differs from the plan above:

- **Six tools, not four.** `patch` is new: one Area piece over a named area (gravel, blue ice, a pavement).
  `lee_of` is new (KR-056): a snow drift behind each named piece (a piece id, a rule id, a kit id), downwind by
  `env.wind_from_deg`, as wide as the piece across the wind and longer the higher it stands. It reads kit pieces
  only, not the level's own buildings.
- **A scatter is for natural detail only** (DIRECTION_LOG 66). A piece is natural by its group (`kit.ron`
  `natural_groups: ["nature"]`) or its own `natural: true/false` (the hedge is `false`). A scatter of anything else
  places nothing and the check reports `scatter_man_made`.
- **`spacing_m` is the least distance between two pieces**, so the scatter's grid cell is `spacing_m / (1 - jitter)`:
  a spacing gives fewer pieces than one a square of that side. Ids are the cell (`<rule>#<cx>_<cy>`), which is why
  changing the area, `fill` or `avoid` moves no piece that stays. `pattern: Rows(...)` plants rows (KR-011).
- **A cluster is a place with a story.** It has a `centre` on its anchor, `parts` the author puts (metres from the
  anchor, turned with the cluster) and a rolled `ring`. It must give a `purpose`, or the check reports
  `cluster_no_purpose` (its pieces still show, so pictures still come).
- **`along_path`** places one Path piece per run (`span`: its points are its posts, a post every `span_m` and on
  every corner, `gaps` for gates), a piece every `every_m` (`piece`, with `sides`, `stagger`, `each` for one
  item's own settings) and a Path piece between each pair (`link`, hung at its `lift_m`).
- **`avoid`** takes `Routes`, `Spawns`, `Extracts`, `Loot`, `Pieces`, `Kits`, `Tags`, `Paths`, `Areas`. No `Water`.
  A rule sees the document's own pieces and the pieces of the rules before it in the file.
- **Built things.** A scatter places nothing on, in or within `clear_m` (default 0.5 m) of what is built on the
  level: the drop has to meet the ground itself over the whole footprint (probed every `tools.ron`
  `built.probe_m`; refused spots count as `built` in `--expand`). Built is a surface more than `built.step_m` over
  the terrain, or on a map without terrain over the lowest surface under the spot. The other tools do the same
  only when a rule gives `clear_m` (a camp may stand on a pad or in a hall). `on_built: true` lets a rule's pieces
  stand on built things after all. Kit pieces of the same document are not "built": use `avoid: [Pieces(m)]`.
- **Path and Area pieces.** With `on_ground` every point drops onto the ground under it. A Path piece collides as
  a box per span (or a trunk per point), an Area piece as its outline (cut into triangles when it is not convex).
  A fence across a route with no gap is `route_blocked`.
- **Pins and exceptions.** A piece in `pieces` with an expanded id replaces the rule's piece; `except` drops one;
  an `except` that names nothing is the warning `except_unused`.
- **The check.** `rule_invalid`, `unknown_tool`, `rule_no_target`, `rule_too_many` are errors; `rule_empty`,
  `rule_starved` and `except_unused` are warnings. `kit_check <map> --expand` prints what every rule did and writes
  `maps/<map>/.expanded.ron` (git ignores it); `--plan` draws the rules' outlines in teal.
- **`cover_within_m`** counts the document's cover pieces and standing buildings (anything built at least
  `cover.min_height_m` high, looked for every `built.cover_probe_m`).
- **The builder** draws each rule's outline on the ground and a tick over every expanded piece, read-only
  (`val_etf/src/build_rules.rs`).
- **Not done here:** RIMEWELL's open snow as rules (it waits for the story layout). `kit.ron` `rules_version`
  stays 1: no map used rules before. A snapshot test pins it with a hash per tool.

Still missing:

- The kit has no Path or Area pieces yet, so `span`, `link` and `patch` have nothing of their own to draw.
- An Area piece is on the ground only along its outline, not draped inside it.
- On a map without terrain a floor that lies on another floor counts as built (the ground is the lowest surface).
- A problem of the pieces' own check (`draft_piece`, `fake_cover`) is told once per expanded piece, not once per
  rule.
- `link` pieces hang at a fixed `lift_m`: the pieces' real anchor points are on the art side.
- `Avoid::Water`; `facade_street` (phase 5); editing a rule in the builder (phase 6).
- `tree_young` (a tree in a grate) is still natural by its group; the man-made pieces asked for in the `nature`
  group need `natural: false` when they are built.

### Phase 5: buildings and the other four maps (36-56 h)

**Smallest first step:** SKYFOOT's hostel as one `building_shell` whose collision equals its 60 wall pieces.

- `building_shell` (solids and art), `massing_block`, the facades, `door_set`, `window_set`, `roller_door`, the
  roofs, `hall_shell`, `truss_row`, `stair`, `gallery`, `railing`, `pipe_run`, `power_line`, `pylon_lattice`
  (12-16 h). `facade_street` (4-6 h).
- Converting the maps, in this order, each zone by zone with matching pictures:

| Order | Map | Why this order | Hours |
|---|---|---|---|
| 1 | RIMEWELL | Done in phases 3-4: its props are already box-fitted functions, and its open ground is the scatter case | (in 3-4) |
| 2 | SKYFOOT (`plumb_line`) | `fill` is already data with a generator; the three steps of 3.3; the town proves `building_shell` and `facade_street`, the desert proves `ground_patch` and `along_path` | 8-12 |
| 3 | HULLFALL | `hf_fill_*` to pieces; the forest to `scatter`; cabins to `cabin_plank`; the hull's numbers to `set_pieces` | 6-10 |
| 4 | HOLLOW SUN | `fill::one`'s id words to kit ids; pylons and pipe to path rules; the dam's numbers to data | 6-10 |
| 5 | LANTERN REEF | Mostly set pieces (houses, the wreck); coral and kelp to `scatter`; the least gain, so last | 4-8 |

- OPALINE and Harbour Front follow when their art passes are done; Harbour Yard last (it works and is the yardstick).
- Tests per map: the map's existing tests stay green; collision before and after is equal for folded buildings;
  budgets; the check is clean.

### Phase 6: the builder's KIT and TOOLS tabs (20-30 h)

**Smallest first step:** the KIT tab lists the catalog by group and places a prop.

- `val_etf/src/build_kit_tab.rs` (the palette, thumbnails), `build_editor_ui.rs` (the generated inspector),
  `build_gizmo.rs` (path and area points), `build_tools_tab.rs` (rules), overrides and RESET in `build_layer.rs`.
- The user playtests this; expect two or three rounds of changes on top of the estimate.

### Phase 7: the map maker (60-100 h, later, in the order of 7.2)

New map and the generic loader (8-12 h), markers for extracts and switches (12-20 h), lighting presets (4-6 h),
pre-play checks with the flood (10-16 h), sharing (8-14 h), terrain tools (20-30 h).

### Phase 8: FLEET (6-10 h here; the rest is FLEET's own plan)

The chunk bench, stitching documents, biome rules through `expand`.

**To "map work is data plus pictures" (phases 1-5): about 80-135 agent-hours.** Phases 1 and 2 can run while the art
passes finish; phase 3 needs RIMEWELL's pass committed; phase 5 needs each map's pass committed.

### 8.1 The paused passes' code becomes kit pieces without losing work

1. **Nothing is rewritten first.** The passes land in their map crates and draw their maps as they do now
   (phase 0). Their pictures are the reference.
2. **Lift by moving.** A function becomes a piece by `git mv` of its file (or the part of it) into
   `vetf_art::kit`, with a `pub use` left in the map crate so the map's existing call sites compile and draw the
   same. The golden test pins the mesh.
3. **Then switch call sites to data,** zone by zone: the map's code stops calling the function for a zone, and that
   zone's pieces appear in `dressing/`. Pictures must match. A zone can be switched back by reverting one commit.
4. **Helpers merge last.** The passes each grew a frame helper (`harbour::kit::Local`, HS `dress::Frame`, SK
   `town::FaceFrame`, HU `dress::Face`, LR `dress::Fr`). They are lifted as they are; one shared `kit::Frame` comes
   only when three pieces want the same thing. Merging them early would risk the look for no gain.
5. **What a pass drew by reading collision back** (holes found from wall pieces, in HU `hull::holes`, HS
   `dress::openings`, SK `town::fill_buildings`) keeps working for set pieces. For buildings it is replaced by
   `building_shell`, which knows its own openings.

## 9. Questions for the user

**Answered 2026-12-09: DIRECTION_LOG 64.** Where an answer differs from the recommendation below, the log wins: one
base layer (the agents'), the user comments with pins in the map; the user approves every kit request; players can
send maps to the user and share them through a workshop (host decided later); fake cover is an error for everyone.
The rest follow the recommendations.

1. **One file per map, or a base layer plus your layer?** Recommended: `dressing.ron` (the map's own, agents write
   it) plus your `placements.ron` on top, where your edits always win. One file would mean you approve every rock.
2. **May agents write a map's base layer without asking while it is being built?** Recommended: yes, until you mark
   the map `released`; after that every change is a proposal you accept or reject.
3. **Who approves kit requests?** Recommended: you approve new pieces and new tools from one line and a picture in
   the progress report; the pipeline agent approves new settings, merges and fallbacks by itself. A map never waits:
   it uses the fallback.
4. **Do players get the builder at release?** Recommended: yes, for hosted and solo matches (it is the same F8), on
   TDM, FFA and range maps first. No extraction loot or contract progress on player-made maps until there is a way
   to stop loot farming on them.
5. **Terrain tools now or later?** Recommended: later (phase 7). Until then terrain is numbers in the map's data
   (noise, flats, cuts), which already reload live.
6. **Should rules stay live or be baked?** Recommended: live (change a density, the scatter follows), with PIN for
   the single pieces you want just so, and BAKE when you want a whole rule frozen.
7. **Convert the five maps fully, or only new work?** Recommended: fully, zone by zone, each zone's pictures matching
   before and after. Half-converted maps keep needing builds.
8. **Sharing a map with friends:** copy the folder by hand first, or have the host send it on join? Recommended:
   export and import as one file first; host-sends-the-map (data only, a size cap) once the hash check is in the
   handshake.
9. **The old glTF props (the 483 of the Showhome kit) on the new maps?** Recommended: no. They stay for the Showhome
   and Wervik maps until those are restyled; the KIT tab on ink-and-cel maps shows kit pieces only.
10. **Art-only decoration that looks like cover:** an error for agents and a warning for you? Recommended: yes.
    Agents must not ship fake cover; you may choose to.
11. **Thumbnails and a kit contact sheet in the progress report,** rendered by the capture server whenever a piece
    lands? Recommended: yes; it is also how you see what exists before asking for something new.
12. **A map's seed:** shown in the builder with a REROLL ALL button? Recommended: shown, but REROLL only per rule;
    rerolling a whole finished map by accident would be a bad day (undo would still bring it back).
