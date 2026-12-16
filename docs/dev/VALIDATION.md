# Map validation

```
node tools/dev.mjs check <map>          # or --all; --json f.json --md f.md for files; --no-walk to skip the walk test
```

No game build, no GPU: `map_check` (`game/crates/vetf_maps/src/bin/map_check.rs`) loads the map's code-built level and
its data the same way the game does and runs two sets of checks. Exit code 0: no errors (warnings allowed), 1: errors,
2: it could not run. Measured: dev_yard 0.1 s, harbour_front 0.9 s, rimewell 2.4 s, hullfall 4.3 s.

Every finding has a severity, a code, the **sector file** and the **item id**:

```
| error   | spawn_in_solid    | yard.ron      | B2       | spawn B2 at [50.0, 35.05, 0.0] is inside geometry |
| warning | marker_unreachable| warehouse.ron | wh_quest | marker wh_quest (quest) at [...] cannot be walked to |
```

## Kit checks (`vetf_sim/src/kit/check.rs`, also `kit_check`)

Unknown kit ids, settings out of range, sizes out of range, pieces not on the ground, fake cover (art that looks like
cover but does not collide), blocked routes, parts with no material, triangle budgets per chunk and per map, duplicate
ids across sector files, invalid documents (with the file).

## Scene checks (`vetf_sim/src/build_mode/scene_check.rs`)

| Code | Severity | Means |
|---|---|---|
| `spawn_in_solid` | error | a spawn's body is inside geometry |
| `extract_unreachable` | error | no spawn can walk to the extract (bots' walk grid) |
| `light_bad`, `zone_bad` | error | a light's numbers out of range; a zone with no size |
| `spawn_floating` | warning | no ground within `max_float_m` under a spawn |
| `spawn_unreachable` | warning | a spawn is not on the walk grid (boxed in or on a ledge) |
| `marker_unreachable` | warning | a marker with `reachable: true` cannot be walked to |
| `marker_in_solid`, `light_in_solid` | warning | inside geometry (a light there lights nothing) |
| `machine_in_geometry` | warning | a machine ref stands inside static geometry |
| `light_budget` | warning | too many lights in the map, a sector, or casting shadows |
| `density` | warning | too many items in one square of the map |

The walk test is a heuristic: a jump pad, zipline, door or lift the grid does not know of can make a place reachable
that it calls unreachable. Thresholds and which codes fail the check: `game/assets/data/map_check.ron` (read at run
time).

The map crates' own tests (`cargo test -p vetf_map_<map>`, slow ones with `--features slow-tests`) and
`cargo test -p vetf_maps` still cover each code-built map's routes and layout; `map_check` is the fast first pass on
data edits.
