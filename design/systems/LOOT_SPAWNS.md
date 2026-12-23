# Loot spawn points (DIRECTION_LOG 53)

Spawn points for lootable containers and loose loot, with chances, in a map's placements. The host rolls them once
per match from the match seed. Builders place them in the game's builder mode (F8 on a code-built map: the LOOT BUILDER), and Claude can
place them by writing the RON. Containers are `design/systems/CONTAINERS.md`'s 35 (`harbour/containers.rs`).

## Where the points live

- **A code-built map** (Harbour Yard, the new maps): `game/assets/maps/<map_id>/loot.ron`. This is a build-mode
  placements document (`vetf_sim::build_mode::Placements`, schema 1) that holds only `loot_spots` and `loot_groups`.
  The host loads it for any map that has one.
- **An authored map** (Landfall Valley, Showhome v3, Wervik): its own placements' `loot_spots`, as today.
- **Frame:** design metres, with x = east, y = north and z = up, from the map's design origin. This is the same frame as
  the map's `design(x, y, z)` code. `origin` stays `[0, 0, 0]` for a code-built map.
- **Old files still load.** Every new field is optional, and a spot without them behaves exactly as before.

## A spot (`loot_spots`)

| field | meaning |
|---|---|
| `id` | unique, stable. It keys the spot's rolls with the match seed. |
| `position` | `[x, y, z]`. For a container, the floor point under the middle of its footprint. For loose loot, the point on the shelf or desk top. |
| `yaw_deg` | *new, optional:* the way the container's **front** (the side a player opens) faces, in degrees: 0 = east (+x), 90 = north, counter-clockwise from above. Without it, the yaw comes from the id, as before. |
| `loot_table` | one box type of `loot_boxes.ron` (or an old `loot.ron` tier table). Leave it `""` when `choices` is given. |
| `choices` | *new, optional:* `{ "<container or box type>": weight, ... }`, with `"none"` for an empty spot. One is picked by weight each match. |
| `spawn_chance` | 0..1: the chance the spot is there at all, rolled before `choices` (default 1). |
| `group` | *new, optional:* a `loot_groups` id. The group decides which of its spots are there, so `spawn_chance` then weights the pick. |
| `part_empty_chance` | *new, optional:* 0..1, per compartment (a drawer, a shelf level, a door's space). It is the chance that compartment is empty this match. Without it, the default comes from `loot_boxes.ron` `cabinets.part_empty_chance`. |
| `count` | *new, optional, loose loot:* `(min, max)` items lying there (default: the box type's own pulls). |
| `spread_m` | *new, optional, loose loot:* how far the items spread round the point (default 0.5; 0.15-0.25 on a shelf or desk). |
| `fits` | *new, optional, loose loot:* the largest item with room here, `(width, height)` in inventory squares, either way round (default: any). |
| `fixture` | *new, optional:* the container is furniture the map itself draws. `(name: "DESK", parts: [(name: "drawer 1", lo: [x, y, z], hi: [x, y, z]), ...])`: each part is a box in the map's design frame and a compartment of its own. The spot needs a `yaw_deg` (the front) and its `position` is the clear floor in front. What it holds comes from `loot_table` or `choices`; the game draws no box. |
| `max_count`, `tier`, `container_id` | as before, for the old tier tables. |
| `mode` | `"all"` (default), or a mode's own points: `"extraction"`, `"br"`, `"tdm"`. |

**Names in `choices` and `loot_table`:**
- **Containers** are named by their CONTAINERS id. Each id is also a `loot_boxes.ron` box type of the same name, holding
  the box type and bag from CONTAINERS.md: `supply_crate`, `ammo_box`, `med_case`, `weapon_case`, `secure_safe`,
  `gang_box`, `duffel`, `frame_canister`, `drop_cache`, `filing_cabinet`, `locker`, `cooler`, `ewaste_cage`, `backpack`,
  and the maps' own (`reefer_locker`, `customs_crate`, `stores_drum`, `fuel_cask`, ... `dive_locker`).
  - Any map may use any container. The maps' own are meant for their map.
- **Loose loot** names a Ground box type:
  - `shelf`: one or two odds and ends on a shelf;
  - `desk`: papers-and-pockets loot (meds, ammo, the odd part);
  - `ground`: floor loot, as today;
  - `br_ground` and `br_ground_gun`: the battle royale's floor loot.
- The older box types (`crate`, `medical_box`, `secure_box` and the `br_` ones) still work. They now draw a procedural
  container too.

## Groups (`loot_groups`, beside `loot_spots`)

`(id: "cabin_lockers", min: 2, max: 4)`: each match the group picks a count from `min..=max` (capped at its members). It
then picks that many of its spots, weighted by each spot's `spawn_chance`. The picked spots roll their `choices`
**without** `"none"`. A spot of a group whose mode is not in play is not a member.

## The roll (host, once per match)

1. A grouped spot is there if its group picked it. Any other spot is there at its `spawn_chance`.
2. Pick from `choices` by weight; `"none"` leaves the spot empty. Without `choices`, the spot uses `loot_table`.
3. A container is placed on the floor under `position`, turned to `yaw_deg`. Each of its compartments is empty at
   `part_empty_chance`. The rest share the box's tickets (drawn from its bag as today). Each compartment's items are
   rolled when a player first opens it.
4. Loose loot is rolled now: `count` items (or the box's pulls), spread `spread_m` round the point, each resting on
   whatever is under it.

All of it comes from the match seed and the ids, so a seed always lays the same map.

## The loot scanner (raids; DIRECTION_LOG 89)

In a raid from the menu the furniture is always there, and only the host knows what can be opened this match.

- **The roll:** the same rolls as above decide what is *in play*. A container that is not in play still stands, shut and
  empty, as one of its `choices` (never `"none"`). Loose loot that is not in play is not there. In a container that is in
  play, a compartment without a ticket is not in play either (`Container::live`).
- **F** works only on parts in play. The host tells each client what is in play within `near_m`, so the prompt shows
  without a scan. On anything else there is no prompt.
- **The scan** (Z, "Loot scanner"): a ring rolls out to `range_m`; parts in play glow amber and loose loot white, through
  the wall as a faint outline, for `glow_s`. Then it rests until `cooldown_s` is over. It never shows players. Players,
  bots and machines within `heard_m` hear it.
- **What a player emptied** does not glow for them again. What someone else emptied and shut still does. No prompt says
  "(empty)" (a car wreck's still does).
- **Anti-cheat:** a client is sent only what its own scan reached or what is near it. The host's own player has it all,
  as with everything on a listen server. Loose items within 80 m are on every client, as before.
- **Loose loot** lies still on the floor, without the turning and the glow ring.
- **Numbers and look:** `game/assets/data/loot_scanner.ron`.
- The battle royale, the quests and `--loot` are as they were.

## Example (`game/assets/maps/harbour_yard/loot.ron`)

```ron
(
    schema: 1,
    map_id: "harbour_yard",
    loot_spots: [
        // the warehouse's west mezzanine: two to three of these four get a locker or a filing cabinet
        (id: "hy_mezz_w_1", position: [28.9, 4.7, 3.3], yaw_deg: 90, loot_table: "",
         choices: {"locker": 3, "filing_cabinet": 2}, group: "hy_mezz_w"),
        (id: "hy_mezz_w_2", position: [30.0, 4.7, 3.3], yaw_deg: 90, loot_table: "",
         choices: {"locker": 3, "filing_cabinet": 2}, group: "hy_mezz_w", part_empty_chance: 0.4),
        // a port container in a yard alley, there two matches in three
        (id: "hy_yard_reefer", position: [23.0, 33.0, 0.0], yaw_deg: 270, loot_table: "",
         choices: {"reefer_locker": 4, "stores_drum": 2, "none": 1}, spawn_chance: 0.66),
        // one fixed box, the old way
        (id: "hy_gate_ammo", position: [8.5, 51.5, 0.0], yaw_deg: 0, loot_table: "ammo_box"),
        // loose loot on a rack shelf: one or two items
        (id: "hy_rack_w_1", position: [40.0, 7.9, 1.2], loot_table: "shelf", count: (1, 2), spread_m: 0.2),
    ],
    loot_groups: [
        (id: "hy_mezz_w", min: 2, max: 3),
    ],
)
```

## Containers and their parts

Each container's parts are what moves: a lid, a door leaf, a drawer, a hatch. Each part opens and closes on its own,
and any player can close it again. The host keeps the open state per part as a bitmask, and every client animates it.
A **compartment** is a space with its own contents, opened by one or more parts. For example, a double door opens one
space, and a filing cabinet has four drawers that are four spaces.

- **In play:** aim at a part and press F. A shut part opens and so does the compartment behind it (its loot is
  rolled the first time anyone opens it). An open part shuts, whoever opened it, and anyone looking into a compartment
  with no part left open has it closed. To look into a part someone else left open, shut it and open it again.
  The prompt names the part: "Open drawer 2", "Close left door", or the box's name when it has one part
  ("Open SUPPLY CRATE", "(empty)" once every compartment is).
- **Data:** `loot_boxes.ron` `cabinets`: `open_s` and `close_s` (how long a part takes), `part_empty_chance` (the
  default), and `parts`, each container's parts in order with the compartment each opens. A container not listed has
  one part on one compartment. Every container is also a box type of its own id in `loot_boxes.ron` `boxes`, its
  `prop` that id; the new ticket profiles are `parts` (weapon parts), `frame` (the frames' cores and kit) and
  `explosive`.
- **Collision:** the shut body's box, turned with the container. An open door does not block.
- **The art:** `harbour/containers.rs` builds each part with its motion (a hinge's pivot, axis and angle, a drawer's
  slide, or a change of look for a bag's zip or a roll shutter); `world_loot/cabinet.rs` draws and turns them.

### Parts

| container | parts (compartment) |
|---|---|
| filing_cabinet | drawer 1, drawer 2, drawer 3, drawer 4 (one each) |
| cash_cart | drawer 1, drawer 2, drawer 3 (one each) |
| locker | left door (0), right door (1): a divider between |
| reefer_locker, climber_pod | left door, right door (one space) |
| tether_kit | front lid, back lid (one space) |
| every other | its lid, door, hatch, flap, pane, cap, zip or shutter (one space) |

## The LOOT BUILDER (in the game)

The host opens it with **F8** on a code-built map (Harbour Yard, the new maps), or **Loot builder** in the ESC
menu. The match stands still while it is open. It edits `game/assets/maps/<map id>/loot.ron`.

| key | does |
|---|---|
| hold right mouse + WASD, Space, C, Shift | fly |
| left click | select the point under the cursor |
| `[` / `]` | pick the brush: SUPPLIES, OFFICE, WORKSHOP, BAG, WEAPONS, HIGH TIER, PORT, SHELF, DESK, FLOOR |
| P | place the brush's point at the cursor |
| G | move the selected point to the cursor |
| R / Shift+R | turn it (15° steps with snap) |
| arrows, PgUp / PgDn | nudge it 0.1 m (Shift: 0.5 m) |
| Delete | remove it |
| J / K, then - / = | pick a row of the chances panel, change it |
| N | add the next container to its choices |
| T / Shift+T | move it to the next group / to a new group of its own |
| X | snap on or off (`build_mode.ron`: 0.25 m, 15°) |
| Ctrl+Z / Ctrl+Y | undo / redo |
| Ctrl+S | save (atomic; the old file goes to `.build_mode_backups`) |
| F8 / Esc | close |

Each point shows as a marker (orange: a container, cyan: loose loot, white: selected) with a see-through ghost of the
container its heaviest choice would put there.

## Progress

- [x] 1. This format.
- [x] 2. Containers split into moving parts (pivots, hinge axes, slide vectors, part ids, compartments).
- [x] 3. Per-part open state and per-compartment contents on the host, replicated (`WorldContainer::parts_open`).
- [x] 4. Drawn and animated in the world, prompts per part, glow, box profiles.
- [x] 5. The spawn-point roll (groups, choices, per-part empty chance).
- [x] 6. Harbour Yard's points (`game/assets/maps/harbour_yard/loot.ron`, 37 points, mirrored halves).
- [x] 7. The builder mode (F8 on a code-built map).
- [x] 8. The loot scanner (2026-12-23): in the game, not yet playtested. Harbour Front's cold room has the first
  `fixture` spots; its other rooms, the opening animations of fixtures and the REARVIEW's always-on scanner come later.
- Tests (2026-12-08): `val_etf` world_loot, harbour::containers and esc_menu 43 passed; `vetf_sim` loot, build_mode,
  inventory and movement::collision 107 passed; `vetf_net` 47 passed. Not yet playtested.
