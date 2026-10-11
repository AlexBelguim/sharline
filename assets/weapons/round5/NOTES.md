# Round 5 guns, attachments and sidearms: build notes

Contract: `design/systems/ROUND5_GUNS.md` (ids, prefixes, families, tiers, "Sidearms"). Everything here is original:
no real gun, part or brand outline was traced. Axes everywhere: metres, Blender Z up, muzzle −Y, shooter's RIGHT = −X.

## Rebuild
Each builder runs from an empty scene and writes its `.glb` (+ `.fbx`), `.blend`, `sockets.json`, `tri_counts.json`,
`textures/` and the game copies (`game/assets/models/weapons/<folder>/`):

```
B="C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"
$B -b --factory-startup --python-exit-code 1 -P assets/weapons/hx9_hornet/build_hornet.py
$B -b --factory-startup --python-exit-code 1 -P assets/weapons/bk12_bison/build_bison.py
$B -b --factory-startup --python-exit-code 1 -P assets/weapons/dm4_heron/build_heron.py
$B -b --factory-startup --python-exit-code 1 -P assets/weapons/attachments/round5/build_round5_att.py
$B -b --factory-startup --python-exit-code 1 -P assets/weapons/sidearms/build_pistol.py -- --gun=mastiff
$B -b --factory-startup --python-exit-code 1 -P assets/weapons/sidearms/build_pistol.py -- --gun=wren
$B -b --factory-startup --python-exit-code 1 -P assets/weapons/knife_throw/build_knife.py
$B -b --factory-startup --python-exit-code 1 -P assets/weapons/round5/render_round5.py      # fits + sheets
```
Flags: `--no-export`, `--render` (quick iteration views in `_work/iter/`). The builds stop with exit 1 if a mesh
check fails (empty material slot, no UVs, zero-area triangles, emissive outside an optic reticle).

Shared code: `round5/r5lib.py` (palette and tier materials, rails, the tube-stock standard, the clamp section, the box
magazine with mag-check nodes, exports, LOD1) on top of the Mako's toolkit `ar7_mako/mako_lib.py` (exact booleans,
per-edge bevels with the spike guard, the normal-preserving cleanup, glTF-safe baked albedo). `round5/r5render.py`
renders on the CPU (Cycles) so the shared GPU stays free; `round5/grid.py` makes the labelled sheets.

## Revision 2 (2026-10-11, user: "the guns look very similar, and the shotgun has no top receiver?")
Checked first as a silhouette lineup (`renders/sheets/silhouettes_before.png`, all guns incl. the Mako and Warden as
solid black shapes), then fixed what read alike; result in `silhouettes_after.png`, `silhouettes_before_after.png`
and the colour `round5_before_after.png`.
- **Hornet:** the lower became the signature: a flat chin under the nose (now carrying the under rail) that rakes
  down in one long face to a deeper magazine well (bottom z −0.064, was −0.050); a chunky teal folding-hinge block at
  the stock join. Short and tall.
- **Bison:** a real receiver: a tall olive UPPER (bolt, big ejection port, top rail, tang safety) on a separate
  charcoal LOWER (trigger group, flared loading port with its gate, tube seat); the tang sweeps down into a solid
  olive WRIST round the stock tube, which now sits 20 mm under the bore (the classic shotgun drop); a longer barrel
  with a raised sighting rib and a bead; a chunky grooved walnut pump and a walnut grip. Long and heavy.
- **Heron:** a long, slim octagonal handguard (36 × 56 mm, was 43 × 66) whose top rail stops at y −0.330 so the
  front stays bare and thin; a longer fluted barrel (muzzle −0.775, was −0.660); `HERON_stock_std` is now a
  straight-line rectangular skeleton loop with a dropped toe (unlike the Warden's triangle and cheek plate), and
  `HERON_stock_cheek` a solid thumbhole stock with a tall comb.
- **Mastiff:** a massive slab-sided steel slide (50 mm tall, 288 mm long) with a deep nose block over a full-length
  dust cover, a huge hooked two-hand guard, a big brass spur hammer, a chunky near-vertical grip with brass inlays.
- **Wren:** a slim white polymer pistol: a short slide behind a frame shroud that runs forward and wraps the muzzle,
  a rounded guard flowing out of the shroud, a long steeply raked grip with finger grooves and a sharp beavertail.
- **Colourways** (palette surfaces in `r5lib.SURFACES`; the attachments keep their tier look on every gun):

| gun | main | second | accent | magazines |
|---|---|---|---|---|
| Hornet | bone | charcoal (grip, rails, tube) | teal (hinge block, inset, charging handle, mag base) | charcoal, teal base |
| Bison | olive (upper, wrist) | charcoal (lower, shield, band) + walnut (pump, grip; procedural grain) | brass bead | gunmetal tube, olive cap |
| Heron | slate | charcoal (lower, grip, rails) | signal orange (trigger, charging handle, mag base, stock spacer) | slate, orange base |
| Mastiff | steel slide | charcoal frame | brass (hammer, trigger, controls, grip inlays, mag base) | steel, brass base |
| Wren | white (frame, slide) | charcoal details | coral (slide stripe, trigger, mag base) | charcoal, coral base |

The silhouette lineup shows each gun with a suggested default stock: Hornet `stock_tube_t1` (open frame), Bison
`stock_tube_t2` (solid), Heron `heron_stock_std` (skeleton loop): giving the two tube-stock guns different default
tiers keeps their rear ends apart too.

### Socket moves in revision 2 (names unchanged; the gun code and Rain's hand placement read these)
| socket | before | now |
|---|---|---|
| `HORNET_SOCKET_Under`, `_LeftHand` | (0, −0.197, 0.0105) | (0, −0.203, −0.0095) (the rail moved to the chin) |
| `BISON_SOCKET_Optic` | (0, −0.062, 0.0975) | (0, −0.0695, 0.1095) |
| `BISON_SOCKET_Stock` | (0, 0.215, 0.055) | (0, 0.243, 0.044) (20 mm drop under the bore) |
| `BISON_SOCKET_Mag` | (0, −0.175, 0.015) | (0, −0.195, 0.022) |
| `BISON_SOCKET_Under`, `_LeftHand` (children of `BISON_Pump`) | (0, −0.361, −0.016) | (0, −0.400, −0.0155) |
| `BISON_SOCKET_Side_R` / `_L` | (∓0.0267, −0.598, 0.035) | (∓0.027, −0.646, 0.043) |
| `BISON_SOCKET_Muzzle` | (0, −0.620, 0.055) | (0, −0.692, 0.064) |
| `HERON_SOCKET_Optic` | (0, −0.0705, 0.0915) | (0, −0.077, 0.0915) (the shorter rail moved the slot grid) |
| `HERON_SOCKET_Under`, `_LeftHand` | (0, −0.357, 0.0065) | (0, −0.397, 0.0165) |
| `HERON_SOCKET_Side_R` / `_L` | (∓0.031, −0.450, 0.052) | (∓0.0275, −0.502, 0.052) |
| `HERON_SOCKET_Muzzle` | (0, −0.660, 0.052) | (0, −0.775, 0.052) |
| `MASTIFF_SOCKET_Optic` (child of the slide) | (0, 0.006, 0.0555) | (0, 0.006, 0.0665) |
| `MASTIFF_SOCKET_Side_R` / `_L` | (∓0.0245, −0.147, −0.0005) | (∓0.0253, −0.158, 0.0) |
| `MASTIFF_SOCKET_Muzzle` | (0, −0.214, 0.034) | (0, −0.252, 0.040) |
| `MASTIFF_SOCKET_LeftHand` | (0.0208, 0.004, −0.050) | (0.022, 0.004, −0.050) |
| `WREN_SOCKET_Optic` (child of the slide) | (0, 0.0025, 0.0405) | (0, 0.0025, 0.0385) |
| `WREN_SOCKET_Side_R` / `_L` | (∓0.0213, −0.127, 0.0) | (∓0.0213, −0.173, 0.001) |
| `WREN_SOCKET_Muzzle` | (0, −0.184, 0.026) | (0, −0.200, 0.028) |
| `WREN_SOCKET_LeftHand` | (0.0178, 0.004, −0.050) | (0.017, 0.004, −0.050) |

Unchanged: every Mag socket except the Bison's, the Hornet's Optic / Stock / Side / Muzzle, the Heron's Stock and
Mag. Moving-node changes: `BISON_Pump` `stroke_m` 0.085 → 0.090 and `BISON_Bolt` `travel_m` 0.085 → 0.090;
`MASTIFF_Slide` `travel_m` 0.055 → 0.060; the Mastiff's trigger pivot is now (0, −0.047, 0.006).

## Guns
| | HX-9 Hornet (SMG) | BK-12 Bison (pump) | DM-4 Heron (DMR) |
|---|---|---|---|
| folder | `hx9_hornet/` | `bk12_bison/` | `dm4_heron/` |
| base | `hornet_base.glb` | `bison_base.glb` | `heron_base.glb` |
| LOD1 | `hornet_base_lod1.glb` (3,236 tris) | `bison_base_lod1.glb` (4,738) | `heron_base_lod1.glb` (3,982) |
| base tris | 7,258 | 10,334 | 8,868 |
| mags | `HORNET_mag_30` 1,324 / `_mag_45` 1,828 | `BISON_tube_6` 1,776 / `_tube_8` 2,124 | `HERON_mag_10` 994 / `_mag_20` 1,320 |
| own stocks | shared tube stocks | shared tube stocks | `HERON_stock_std` 1,966 / `_stock_cheek` 1,688 |
| default build | 8.6k (base + mag_30) | 12.1k (base + tube_6) | 11.8k (base + mag_10 + stock_std) |
| bore z | 0.045 | 0.064 (magazine tube 0.022, stock tube 0.044) | 0.052 |
| length | muzzle y −0.262, tube end +0.230 (0.57 m with a tube stock) | muzzle −0.692, tube end +0.243 (1.01 m with a stock) | muzzle −0.775, butt +0.342 (1.12 m) |

Design notes:
- **Hornet:** the "Vector-style" idea only (see revision 2 above).
- **Bison:** the magazine tube IS the swappable Mag part (its origin is the receiver face on the tube axis); the
  pump rides it on two action bars; a barrel band near the muzzle carries the side rails; a hinged loading gate sits
  in the port under the lower. Shell windows between the pump and the band show the front shells.
- **Heron:** a long octagonal handguard with pill-shaped recesses (no see-through slots), a fluted barrel with a
  plain crown (muzzle devices are attachments), a side charging handle, a bolt carrier seen in the port, and a
  chassis hinge block for its own stocks.

### Sockets (empties, zero rotation; `sockets.json` = the same values at rest)
| socket | Hornet | Bison | Heron |
|---|---|---|---|
| Optic | (0, −0.046, 0.0895) | (0, −0.0695, 0.1095) | (0, −0.077, 0.0915) |
| Stock | (0, 0.230, 0.045) tube end | (0, 0.243, 0.044) tube end (dropped) | (0, 0.064, 0.052) hinge face |
| Mag | (0, −0.116, 0.022) lip | (0, −0.195, 0.022) tube seat | (0, −0.152, 0.012) lip |
| Under | (0, −0.203, −0.0095) chin rail | (0, −0.400, −0.0155) **child of BISON_Pump** | (0, −0.397, 0.0165) |
| Side_R / Side_L | (∓0.032, −0.175, 0.045) | (∓0.027, −0.646, 0.043) | (∓0.0275, −0.502, 0.052) |
| Muzzle | (0, −0.262, 0.045) barrel face | (0, −0.692, 0.064) | (0, −0.775, 0.052) |
| LeftHand | = Under | = Under, **child of BISON_Pump** | = Under |

### Moving nodes (`<PREFIX>_<node>`, origin on the pivot; values are glTF extras)
| node | motion (Blender axes; glTF = −Z for +Y) | extras |
|---|---|---|
| `HORNET_Trigger`, `BISON_Trigger`, `HERON_Trigger` | rotate about X | `pull_deg` 12 / 12 / 10 |
| `HORNET_ChargingHandle` | +Y (charge; locks back with the bolt) | `stroke_m` 0.060 |
| `HORNET_Bolt` | +Y, held open on empty | `travel_m` 0.030 |
| `BISON_Pump` | +Y and back to cycle; carries the action bars, the pump rail and the Under / LeftHand sockets | `stroke_m` 0.090 |
| `BISON_Bolt` | +Y with the pump | `travel_m` 0.090 |
| `BISON_LoadingGate` | rotate about X, rear edge up into the receiver, while a shell goes in | `open_deg` 32 |
| `HERON_ChargingHandle` | +Y (non-reciprocating) | `stroke_m` 0.060 |
| `HERON_Bolt` | +Y on each shot, held open on empty | `travel_m` 0.075 |

### Magazine windows (mag check)
Mako convention, read by `weapon_models.rs` MagWindow: `<P>_<mag>_Round` (top round, `min_rounds` 1) and one node per
visible cartridge `<P>_<mag>_Stack_NN` under `<P>_<mag>_Stack` (`capacity`, `visible_rounds`, `rule`), each with
`min_rounds`. The Bison's tubes carry one node per shell (`BISON_tube_6_Stack_00..05`, 00 nearest the receiver, so the
front shells vanish first). The pistol magazines are raked with their grips (geometry, not node rotation).

## Sidearms
| | HC-50 Mastiff | FP-57 Wren | throwing knife |
|---|---|---|---|
| folder | `hc50_mastiff/` | `fp57_wren/` | `knife_throw/` |
| files | `mastiff_base.glb` (4,636), `_lod1` (2,316), `MASTIFF_mag_7` (800) / `_mag_9` (872) | `wren_base.glb` (4,222), `_lod1` (2,136), `WREN_mag_20` (1,204) / `_mag_30` (1,664) | `knife_throw.glb` (2,796), `knife_throw_flight.glb` (1,522), `knife_throw_ground.glb` (2,796) |
| sockets | Optic (0, 0.006, 0.0665) child of the slide; Mag (0, −0.005, 0.003); Side_R/L (∓0.0253, −0.158, 0.0); Muzzle (0, −0.252, 0.040); LeftHand (0.022, 0.004, −0.050) | Optic (0, 0.0025, 0.0385) child of the slide; Mag (0, −0.005, 0.003); Side_R/L (∓0.0213, −0.173, 0.001); Muzzle (0, −0.200, 0.028); LeftHand (0.017, 0.004, −0.050) | `KNIFE_SOCKET_Hand` (0,0,0), `_Tip` (0, −0.168, 0), `_Balance` (0, −0.0497, 0) |
| moving | `MASTIFF_Slide` +Y `travel_m` 0.060 (carries the iron sights), `MASTIFF_Hammer` rotate about X back by `cock_deg` 55, `MASTIFF_Trigger` | `WREN_Slide` +Y `travel_m` 0.042, `WREN_Trigger` (striker) | the flight mesh spins about glTF X (`spin_rps` 2.5); poses in `poses.json` |

The pistols have simple low iron sights (a rear notch and a front post on the slide, 4.5 mm high) so they aim with
no optic; the dot sits on a recessed plate in front of the rear sight.

## Attachments (`attachments/round5/`, catalog `catalog.json`; game copies by group)
| group (game folder) | ids | socket | fits | tris |
|---|---|---|---|---|
| muzzle (`muzzle/`) | `supp_9mm`, `supp_556`, `supp_12g`, `supp_338`, `supp_50`, `supp_57` | Muzzle | per calibre | 1.2k–1.7k |
| muzzle | `comp_556_t1/t2/t3` | Muzzle | Mako, Heron | 1,230 / 1,198 / 2,350 |
| muzzle | `comp_9mm_t1/t2/t3` | Muzzle | Hornet | 1,204 / 1,244 / 2,370 |
| muzzle | `choke_tight`, `choke_wide` | Muzzle | Bison | 2,600 / 1,614 |
| stocks (`stocks/`) | `stock_tube_t1/t2/t3` | Stock | Mako, Hornet, Bison | 1,400 / 1,808 / 2,044 |
| tactical (`tactical/`) | `grip_t1/t2/t3` | Under | Mako, Hornet, Bison, Heron | 288 / 388 / 488 |
| optics (`optics/`) | `optic_4x` (ADS (0, 0.100, 0.042), `eye_relief_m` 0.075, objective / ocular lens nodes) | Optic | Heron | 3,210 |
| optics | `optic_pistol_dot` (ADS (0, 0.014, 0.0175), `eye_relief_m` 0.30, `_Glass`, `_Reticle`) | Optic | Mastiff, Wren | 744 |

Every muzzle device has `ATT_<id>_SOCKET_Muzzle` at its exit (move the flash / tracer origin there) and a
`length_m` extra. Every grip has `ATT_<id>_SOCKET_LeftHand`.

**Tier language** (reads at a glance): **T1** stamped dark parkerised steel, plain shapes, pressed ribs and spot-weld
dimples; **T2** clean cerakote or bone polymer with generous chamfers; **T3** chunky machined bright metal with
pockets and one **violet** anodised accent (the halo's T3 colour, not emissive).

**Tube-stock standard:** the receiver-extension tube is R 0.016; the Stock socket is its rear end; a tube stock's
channel (R 0.0165 + a key slot underneath for the Mako's tube key) runs 0.105 m forward of the socket.

## Fit check (`round5/fit_check.json`, from the exported files, socket nodes read from the gun .glb)
86 part-on-gun pairs (every family row plus the existing optics, laser, flashlight and bipod on the new rails, and the
new shared parts on the Mako and the Warden): **no penetration over 0.5 mm** (inside test = nearest-face normal AND
ray parity). Expected, hidden overlaps: the Bison tubes seat 4 mm into the receiver face and the long tube passes
through the barrel band. Sweeps: the Mako's charging handle pulled 0.05 m is clear of all three tube stocks; the
Bison's pump at full stroke with every grip is clear of the receiver.

## Sheets (`round5/renders/sheets/`)
`round5_guns.png` (each gun bare and in two kits), `round5_tiers.png` (T1/T2/T3 side by side + the Hornet in each
tier), `round5_parts.png` (suppressors, chokes, optics, every magazine, Heron stocks), `round5_crossfit.png` (new
parts on the Mako and the Warden), `round5_sidearms.png` (pistols bare and kitted, knife held / flight / ground),
`round5_viewmodel.png` (hip, aimed bare, aimed with an optic at the game's 68° view-model FOV; knife poses),
`round5_overview.png`, and for revision 2 `silhouettes_before.png` / `silhouettes_after.png` /
`silhouettes_before_after.png` (black on white, `round5/silhouettes.py`) and `round5_before_after.png` (colour).

## Suggested `weapon_models.ron` rows (the code agent owns the file; glTF axes: Blender +Y = glTF −Z)
```ron
(weapon: "hx9_hornet", prefix: "HORNET", base: "models/weapons/hornet/hornet_base.glb",
    hip: (pos: (0.16, -0.205, -0.32), yaw: 4.0, pitch: 2.0, roll: -5.0), no_optic_eye: (height: 0.07, behind: 0.16),
    hand: (0.2, 1.28, -0.24),
    moving: [(node: "Trigger", when: trigger, axis: (1.0, 0.0, 0.0), turn_deg: 12.0, move_s: 0.04),
             (node: "Bolt", when: hold_open, slide: (0.0, 0.0, -0.030), move_s: 0.05),
             (node: "ChargingHandle", when: hold_open, slide: (0.0, 0.0, -0.060), move_s: 0.05)]),
(weapon: "bk12_bison", prefix: "BISON", base: "models/weapons/bison/bison_base.glb",
    hip: (pos: (0.16, -0.205, -0.32), yaw: 4.0, pitch: 2.0, roll: -5.0), no_optic_eye: (height: 0.07, behind: 0.16),
    hand: (0.2, 1.28, -0.24),
    moving: [(node: "Trigger", when: trigger, axis: (1.0, 0.0, 0.0), turn_deg: 12.0, move_s: 0.04)]),
    // new motions for the code: Pump + Bolt slide (0, 0, -0.090) and back per pump; LoadingGate turns +32 deg about
    // (1, 0, 0) per inserted shell
(weapon: "dm4_heron", prefix: "HERON", base: "models/weapons/heron/heron_base.glb",
    hip: (pos: (0.16, -0.215, -0.30), yaw: 2.5, pitch: 1.5, roll: -5.0), no_optic_eye: (height: 0.07, behind: 0.16),
    hand: (0.2, 1.28, -0.22),
    moving: [(node: "Trigger", when: trigger, axis: (1.0, 0.0, 0.0), turn_deg: 10.0, move_s: 0.04),
             (node: "Bolt", when: hold_open, slide: (0.0, 0.0, -0.075), move_s: 0.05)]),
(weapon: "hc50_mastiff", prefix: "MASTIFF", base: "models/weapons/mastiff/mastiff_base.glb",
    hip: (pos: (0.12, -0.165, -0.36), yaw: 3.0, pitch: 1.0, roll: -3.0), no_optic_eye: (height: 0.0072, behind: 0.30),
    hand: (0.2, 1.28, -0.24),
    moving: [(node: "Trigger", when: trigger, axis: (1.0, 0.0, 0.0), turn_deg: 12.0, move_s: 0.04),
             (node: "Slide", when: hold_open, slide: (0.0, 0.0, -0.060), move_s: 0.05)]),
    // Hammer: cocked = -55 deg about (1, 0, 0), falls to 0 on the shot
(weapon: "fp57_wren", prefix: "WREN", base: "models/weapons/wren/wren_base.glb",
    hip: (pos: (0.12, -0.165, -0.36), yaw: 3.0, pitch: 1.0, roll: -3.0), no_optic_eye: (height: 0.0072, behind: 0.30),
    hand: (0.2, 1.28, -0.24),
    moving: [(node: "Trigger", when: trigger, axis: (1.0, 0.0, 0.0), turn_deg: 8.0, move_s: 0.03),
             (node: "Slide", when: hold_open, slide: (0.0, 0.0, -0.042), move_s: 0.04)]),
```
Parts: `(id: "<id>", file: "models/weapons/<group>/ATT_<id>.glb", socket: "<Socket>")` with the groups and sockets in
the attachment table; the per-gun magazines and stocks live in the gun's folder (`models/weapons/hornet/HORNET_mag_30.glb`,
`models/weapons/heron/HERON_stock_std.glb`, ...); `optic_4x` takes `scope: Some(rifle)`. The pistols' no-optic eye
sits 0.30 m behind the optic plate, 7.2 mm over it (the iron sights' line).

## Sounds (`assets/audio/h3_round5/`, picks in `game/assets/audio/weapons/`)
Local MiniMax H3, turbo 4-step LoRA only (`gen_round5.py` → `tools/comfy_audio.py`), 4 seeds per prompt.
`pick_round5.py` measures every candidate and the shipped sounds the same way (loudest 100 ms, A-weighted), picks the
variations from one prompt, cuts the pump / charging-handle actions whole, trims late transients, copies the picks
and writes `listen.html` (plays everything at its in-game balance) and `picks.json`. Not wired into `sounds.ron`.

| sound id (proposed) | files | volume | in-game level |
|---|---|---|---|
| `weapons/hornet_shot` | `hornet_shot_1..3.ogg` | 0.43 | Mako −1.5 dB(A) |
| `weapons/bison_shot` | `bison_shot_1..3.ogg` | 0.65 | Mako +4 |
| `weapons/heron_shot` | `heron_shot_1..3.ogg` | 0.68 | Mako +2.5 |
| `weapons/mastiff_shot` | `mastiff_shot_1..3.ogg` | 0.69 | Mako +3 |
| `weapons/wren_shot` | `wren_shot_1..3.ogg` | 0.30 | Mako −2.5 |
| `weapons/supp_556_shot` / `supp_9mm_shot` / `supp_12g_shot` / `supp_338_shot` / `supp_50_shot` / `supp_57_shot` | `<id>_1..2.ogg` | 0.10 / 0.08 / 0.16 / 0.21 / 0.12 / 0.07 | 12 dB under the unsuppressed shot of the calibre (Mako, Hornet, Bison, Warden, Mastiff, Wren) |
| `weapons/bison_pump` | `bison_pump_1..2.ogg` (0.53 / 0.81 s) | 0.52 | = the Warden's bolt |
| `weapons/bison_shell_insert` | `bison_shell_insert_1..2.ogg` | 0.56 | mag_in −3 |
| `weapons/hornet_charge`, `weapons/heron_charge` | `<id>_1..2.ogg` | 0.55, 0.61 | bolt −1, bolt |
| `weapons/hornet_bolt_release`, `weapons/heron_bolt_release` | `<id>_1..2.ogg` | 0.97, 0.63 | bolt −2, bolt −1 |
| `weapons/knife_throw`, `weapons/knife_hit` (extras) | `<id>_1..2.ogg` | 0.15, 0.39 | mag_out −3, mag_in |

Suppressed shots are "heard at half the distance" (ROUND5_GUNS.md): half the unsuppressed `max_distance_m`, no far sound.

## Known limitations
- The Mako's flash hider (`MAKO_FlashHider`) and the Warden's brake (`WARDEN_Brake`, `WARDEN_BrakeCollar`) are part
  of their base models, and their Muzzle sockets are the device faces, so a suppressor or compensator mounts in front
  of them (it reads as a brake-mount can). Hiding those nodes while a muzzle part is on would need the sockets moved
  back to the barrel ends (a Mako / Warden re-export).
- The view poses for the sidearms and the knife are proposals (see the view-model sheet), not tuned in game.
- The knife's spin-blur disc is optional VFX geometry (alpha 0.16).
- No collision meshes (the engine can use boxes), like the existing guns.
