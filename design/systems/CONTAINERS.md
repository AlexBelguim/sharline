# Lootable containers (ink and cel)

A proposal for the user to approve. The models are built and tested in code
(`game/crates/val_etf/src/harbour/containers.rs`), but the game does not draw them yet. The contact sheets are
`art/mocks/containers/containers_general.png` and `art/mocks/containers/containers_maps.png`.

## What they are

- **35 containers:** a general set of 14 for every map, and three of its own for each of the seven maps.
  - They are original designs, built procedurally in the harbour's ink-and-cel kit (DIRECTION_LOG 46-49). They use
    flat paint, chunky bevelled parts and the props' detail level, from 244 to 2,204 triangles a state.
  - They replace the old textured and TRELLIS glbs in `game/assets/props/containers/` (DIRECTION_LOG 47: no more TRELLIS art).
- **Each is built twice, closed and open.**
  - Open, the lid, doors or drawers are posed apart.
  - The inside is lined in one paint, `Inside` (a dark blue-grey), on every box, so an opened box reads at a glance.
  - Most open boxes show a few leftovers (straps, packing, shelves, the odd tool or bundle of cash). The real loot is
    only in the inventory screen.
- **Footprint:** each sits in a box of `size` (length × width × height, metres), with its front (the side a player
  opens) toward +x.
  - Both states fit in that box.
  - The closed mesh's bounds are its collision box. The open pose may reach further, for example a swung door or a
    lifted lid.

## The catalogue

How to read the table:
- **Grid** is the box's inventory grid (`loot_boxes.ron` `grid`).
- **Bag** is its ticket bag in `loot_boxes.ron` terms. *New* marks a ticket profile that does not exist yet (proposed below).
- **Rarity** is how often a map places it:
  - common: many per map;
  - uncommon: a few per area;
  - rare: one to three per map;
  - very rare: an event or a hot zone.
- **Replaces** names today's box type it would stand in for. Every number is a placeholder to tune.

### The general set (every map)

| # | id | Name | Size (m) | Grid | Box type and bag | Rarity |
|---|---|---|---|---|---|---|
| 1 | `supply_crate` | Supply crate | 1.0 × 1.2 × 1.55 | 5×4 | SUPPLY CRATE: `plain` 5, `good` 1 (replaces `crate`, `br_supply`) | common |
| 2 | `ammo_box` | Ammo box | 0.55 × 0.8 × 0.85 | 3×3 | AMMO BOX: `ammo` 3, `ammo_good` 1 (replaces `ammo_box`, `br_ammo`) | common |
| 3 | `med_case` | Medical case | 0.56 × 0.66 × 0.6 | 4×3 | MEDICAL BOX: `meds` 4, `meds_good` 1 (replaces `medical_box`, `br_medical`) | common |
| 4 | `weapon_case` | Weapon case | 0.62 × 1.3 × 0.6 | 6×3 | WEAPON CASE: `weapon` 3, `weapon_good` 1 (replaces `weapon_case`, `br_weapon`) | uncommon |
| 5 | `secure_safe` | Secure safe | 1.4 × 0.8 × 1.0 | 3×3 | SECURE BOX: `secure` 3 (replaces `secure_box`) | rare |
| 6 | `gang_box` | Tool chest (gang box) | 0.9 × 1.3 × 1.45 | 5×3 | TOOL CHEST: `plain` 2, *`parts`* 2 | common |
| 7 | `duffel` | Duffel bag | 0.55 × 1.0 × 0.45 | 6×3 | DUFFEL BAG: `plain` 4, `good` 2 (replaces `duffel`) | uncommon |
| 8 | `frame_canister` | Frame-parts canister | 1.05 × 1.2 × 1.3 | 4×4 | FRAME CACHE: *`frame`* 2, `good` 1 | rare |
| 9 | `drop_cache` | Orbital drop cache | 1.45 × 1.3 × 1.9 | 7×4 | HIGH-TIER CASE: `secure` 3, or `br_cache` 3 in the BR (replaces `br_cache`) | very rare |
| 10 | `filing_cabinet` | Filing cabinet | 1.15 × 0.52 × 1.36 | 4×4 | OFFICE: `plain` 3 | common |
| 11 | `locker` | Locker | 0.98 × 0.86 × 1.92 | 4×5 | LOCKER: `plain` 3, `good` 1 | common |
| 12 | `cooler` | Cooler | 0.62 × 0.95 × 1.0 | 4×3 | COOLER: `meds` 2, `plain` 1 | common |
| 13 | `ewaste_cage` | E-waste cage | 1.65 × 1.25 × 1.78 | 6×4 | E-WASTE: *`parts`* 3, `plain` 1 | uncommon |
| 14 | `backpack` | Dropped backpack | 0.8 × 0.56 × 0.38 | 5×4 | DROPPED PACK: `plain` 3, `good` 1 | uncommon |

### The maps' own

| Map | id | Name | Size (m) | Grid | Box type and bag | Rarity |
|---|---|---|---|---|---|---|
| Harbour Yard and Front | `reefer_locker` | Reefer parts locker | 1.08 × 1.0 × 1.55 | 4×5 | PARTS LOCKER: *`parts`* 2, `plain` 2 | common |
| Harbour Yard and Front | `customs_crate` | Customs seizure crate | 1.3 × 1.45 × 1.15 | 6×4 | SEIZED CARGO: `weapon` 2, `good` 2 | uncommon |
| Harbour Yard and Front | `stores_drum` | Ship's stores drum | 1.0 × 0.85 × 1.05 | 3×4 | SHIP'S STORES: `ammo` 2, `meds` 1, `plain` 1 | common |
| Canyon Reactor | `fuel_cask` | Fuel-rod cask | 2.5 × 1.15 × 1.22 | 4×4 | REACTOR CASK: *`frame`* 2, `secure` 1 | rare |
| Canyon Reactor | `survey_case` | Survey case | 0.62 × 0.95 × 0.62 | 5×3 | SURVEY CASE: *`parts`* 1, `meds` 1, `plain` 1 | uncommon |
| Canyon Reactor | `blasting_box` | Blasting magazine | 0.85 × 1.15 × 1.35 | 4×3 | BLASTING BOX: *`explosive`* 3, `ammo` 1 | uncommon |
| Tether Base | `climber_pod` | Climber cargo pod | 1.65 × 1.15 × 1.65 | 6×5 | CARGO POD: `plain` 4, `good` 2 | uncommon |
| Tether Base | `tether_kit` | Tether maintenance kit | 0.95 × 1.35 × 0.95 | 5×3 | MAINTENANCE KIT: *`parts`* 2, `plain` 1 | common |
| Tether Base | `cell_locker` | Climber cell locker | 0.85 × 1.2 × 1.45 | 4×4 | CELL LOCKER: `meds_good` 2, *`frame`* 1 | uncommon |
| Colony Wreck | `cargo_pod` | Cargo bay pod | 1.4 × 1.9 × 1.45 | 6×5 | CARGO POD: `plain` 4, `good` 1, `weapon` 1 | common |
| Colony Wreck | `capsule_locker` | Escape capsule locker | 1.15 × 1.2 × 1.98 | 4×5 | SURVIVAL LOCKER: `meds` 2, `plain` 1, *`explosive`* 1 | uncommon |
| Colony Wreck | `seed_vault` | Colony seed vault | 1.1 × 1.1 × 0.8 | 3×3 | SEED VAULT: `secure` 2 | rare |
| Ice Station | `core_freezer` | Ice-core freezer | 0.8 × 1.7 × 1.02 | 5×3 | SAMPLE FREEZER: `meds` 2, `plain` 1 | common |
| Ice Station | `sled_crate` | Sled crate | 2.1 × 0.85 × 1.55 | 6×4 | SLED CRATE: `plain` 4, `good` 1 | common |
| Ice Station | `expedition_box` | Expedition box | 0.85 × 1.05 × 1.75 | 4×3 | DEPOT BOX: `plain` 2, `meds` 1 | common |
| Cruise Liner | `pursers_safe` | Purser's safe | 1.4 × 1.0 × 1.2 | 4×3 | PURSER'S SAFE: `secure` 3 | rare |
| Cruise Liner | `luggage_trolley` | Luggage trolley | 1.25 × 0.75 × 1.95 | 6×4 | LUGGAGE: `plain` 4, `good` 1 | common |
| Cruise Liner | `cash_cart` | Casino cash cart | 1.2 × 0.95 × 1.15 | 4×4 | CASH CART: `good` 2, `secure` 1 | rare |
| Deep City | `pressure_canister` | Pressure-sealed canister | 1.05 × 0.8 × 1.15 | 3×4 | SEALED CANISTER: `good` 1, `meds_good` 1, `plain` 1 | uncommon |
| Deep City | `hydro_bin` | Hydroponics bin | 1.05 × 1.3 × 1.55 | 4×3 | HYDROPONICS BIN: `meds` 2, `plain` 1 | common |
| Deep City | `dive_locker` | Dive locker | 1.2 × 0.7 × 1.95 | 4×5 | DIVE LOCKER: `plain` 2, `good` 1 | uncommon |

### Proposed new ticket profiles

- **`parts`**: mostly attachments, with some gear and cores. Example:
  `types: {Attachment: 4, Gear: 1, Core: 1, Ammo: 1}`.
- **`frame`**: the frames' own kit, mostly halo cores and shield cells. Example:
  `types: {Core: 3, Gear: 1, Meds: 1}`, with `raise: (epic: 0.10, rare: 0.15)` and Meds `set` to start at Rare.
- **`explosive`**: mostly throwables. Example: `types: {Throwable: 3, Ammo: 1}`, with `raise: (rare: 0.15)`.

In the battle royale, each map-specific box takes its `br_` twin (`plain` becomes `br_plain`, and so on), as today.

## Wiring them into the game (after approval; not done)

How the game draws a container today:
- A loot spot's box type names a `prop` (`loot_boxes.ron`).
- The host copies the box type's `prop` into the replicated `WorldContainer` (`vetf_net/src/protocol.rs`), unless the
  map places the container itself (`ContainerLook::Prop`). See `world_loot/host.rs` (the containers planned from
  `loot_spots`) and `info`.
- Every client then draws `props/containers/<prop>/<prop>.glb` in `world_loot/draw.rs` `draw_containers`, in the
  `(ContainerLook::Crate, Some(prop))` arm, placed at `pos` and turned by `yaw`.
- Nothing tells a client that a box has been opened. `WorldContainer::empty` means "opened and emptied".

The smallest change:

1. **Draw the procedural model when `prop` names one.**
   - In `draw_containers`, before loading the glb, look `prop` up in `harbour::containers::CONTAINERS`.
   - If it is there, build `containers::mesh(c, state)` and spawn one child per paint from `ArtMesh::into_meshes()`,
     with the harbour's cel material.
   - `harbour::material` is private now: make it `pub(crate)`. Keep the material handles and built meshes in a
     resource keyed by `(id, state)`, so each is built once per match.
   - The mesh's origin is its footprint's corner, already in Bevy axes. Put the children under the box's root,
     offset by `(-len / 2, 0, wid / 2)` so the box sits centred on `pos`.
   - Its front is +x. Add a fixed quarter turn, if the spots expect the front on another axis.
   - Any other `prop` still loads its glb, so household boxes keep working until they are rebuilt.
2. **Show the open state.**
   - Add `opened: bool` to `WorldContainer`, set in `info` as `c.pending.is_none()`. A box is rolled the moment
     someone first opens it, so this means "someone has opened it".
   - In `draw_containers`, also watch `Changed<WorldContainer>`. When `opened` flips, swap the children for the open
     mesh.
   - A quicker stopgap with no protocol change is to show the open mesh when `empty` is true. That shows looted
     boxes only, not opened ones that still have loot in them.
3. **Point the box types at them** in `loot_boxes.ron`, for example `"crate": (..., prop: "supply_crate", ...)`.
   - Add the new box types and ticket profiles above.
   - Point the maps' `loot_spots` at the map-specific ones.
   - No format change is needed, because `prop` stays a string.

**Collision:** there is no change, because loot boxes have no collision brush today. If they get one later, the
closed mesh's bounds are the box to use.

## Paints added

These are new `Paint`s in `harbour/mod.rs`, all layer 0:
- `Inside`: the opened-box lining;
- `Foam`: case foam;
- `Olive` and `OliveDark`;
- `Shell`, `ShellTrim` and `LinkGlow`: the frames' civilisation, pale lilac with violet light;
- `CoreGlow`: reactor blue;
- `Cash`, `Brass`, `Ice` and `Mahogany`;
- `GrowLight`: hydroponics pink.

None of them glow in the game yet. `Paint::emissive` would need a line for `LinkGlow`, `CoreGlow` and `GrowLight`
for that.
