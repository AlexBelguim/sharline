# Robot player frames: build notes

The playable robot bodies (DIRECTION_LOG 24, `art/briefs/player_robots/README.md`): **R6** (REARVIEW's
body), **C3** (WORKFRAME's body) and **SC2** (the first scrap robot, SCRAP CLAW's body; DIRECTION_LOG
30). Original designs, built procedurally in Blender; no TRELLIS, nothing copied.

## Rebuild
```
B="C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"
$B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/build_robot.py -- r6   # ~2.5 min
$B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/build_robot.py -- c3
$B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/build_robot.py -- sc2
```
Flags: `--quick` (flat zone colours, no bake, no export), `--no-export`, `--no-render`, `--views turnaround`,
`--tex 2048`, `--samples 24`. Everything renders and bakes on the CPU (Cycles). The bakes and render tiles go to
`_work/` (never committed), or to `$VALETF_ROBOT_WORK` to keep them off the repo's drive.

Writes `game/assets/characters/<id>/<id>.glb` and `<id>_arms.glb`, `<id>/<id>.blend`, `<id>/stats.json` (triangles
per LOD and per bone, sockets, bounds) and `art/briefs/player_robots/models/<id>_turnaround.jpg` and
`<id>_vs_concept.jpg`. The renders with a gun come from the saved .blend, held the way the game holds it:
```
$B -b --factory-startup --python-exit-code 1 assets/characters/robots/r6/r6.blend \
   -P assets/characters/robots/render_hold.py -- r6 [--views hero,poses,arms,guns,compare,claw,portrait] \
   [--before old.blend]
```
`robot_hold.py` is the game's third-person hold ported to Blender (`render::rain` `pose_rain`): the butt at the right
shoulder joint plus `hold.pocket` plus the frame's `gun_offset`, the slide back when the left hand cannot reach, the
two-bone IK onto the grip and the support, the grip kinds' finger poses.

## How a frame is built
- **Rain's skeleton** (`assets/characters/rain/rain.blend`: 78 bones, UE5 mannequin names, her 16 clips): her meshes
  are dropped, the rig renamed `<P>_Rig`. Every part is a closed rigid shell bound 100 % to one bone, so her clips, the
  hand IK, the finger poses and the springs drive the robot with no skin weighting.
- **Skeleton edits** (`SKELETON` in the frame file): only bone lengths, never names. The concepts hang the arms from
  under the shoulder armour, far wider than Rain's shoulders, so the clavicles grow (R6 +7.5 cm, C3 +5 cm), and the
  arms are long (R6 +13.5 cm: upper arm +5.5, forearm +8; C3 +12.5 cm: +5, +7.5) so both hands reach a rifle whose
  stock sits outside the deep chest (see "Holding a gun"). The clips are rotations, so they play the same.
- **The kit** (`robot_lib.py`): frames (an origin and three axes), lofts of chamfered sections, prisms, cylinders,
  tubes, spheres, hex bolts; convex-edge bevels whose crest vertices become the painted edge highlight; panel seams
  (V-grooves) on the big faces. Left parts mirror to the right bones. Joint drums, ball joints and socket housings
  sit at every pivot so no gap opens through the clips.
- **LOD1**: the small details dropped, the rest collapsed to 8k triangles, on the same atlas.
- **Paint** (baked, Cycles): zone colours with a per-panel tone, the brush-stroke multiply (`art/textures/
  worn_paint.png`, box-projected), soft value blotches, top light, AO in the creases, light edges along the bevel
  crests, chipped paint showing dark metal with a lighter rim, rust streaks and dirt toward the feet, diagonal hazard
  stripes on `hazard` zones (C3's forearm bands); on SC2 also rust spreading in from every edge (`rust_edge`: the
  Bevel node's rounded normal, broken up by noise) and rust-coloured chips. Maps: base colour and ORM (occlusion,
  roughness, metallic) 2048, emissive 1024 (R6's teal optics, C3's warm lamps, SC2's one lit lens).
- **In the maps' light** (DIRECTION_LOG 33, from the in-world review `_in_world_tweak.jpg`): R6 and C3 read too dark,
  so their paint is 1.5x lighter (`LOOK` `paint_gain`, linear), their AO is soft (`ao_floor` 0.75) and their painted
  edges softer (`edge` 0.5, `edge_lift` 1.6), their emissive strength 2.5 (was 4). For every robot the AO is baked
  once, into the base colour: the ORM's occlusion is white (`orm_ao` (1, 0)), since Bevy would darken the sky light
  in the creases a second time; and the metallic is capped at 0.45 (`metal_max`; the gunmetal zones went dark under
  the sky light). SC2 keeps its dark, rusty paint (no gain, its own AO floor 0.42 and edges, emissive 4 on its one
  small lens).
- **Sockets**: `<P>_SOCKET_Halo` 0.22 m over the head top (1.924 m on R6 and C3, 1.94 m on SC2),
  `<P>_SOCKET_HeadTop` (for head props; the halo rises by a prop's height), `<P>_SOCKET_HandR/HandL` (where Rain's
  are relative to the hand bones, so every gun's grip and the IK fit), `<P>_SOCKET_Back` (the jetpack mount), R6's
  `R6_SOCKET_RearCam` (the mirror's lens), SC2's `SC2_SOCKET_JawA/JawB` (the claw's jaw hinges, below).
- **First-person arms** (`<id>_arms.glb`): the arm, hand and finger shells on the same skeleton, with their own
  2048 atlas (the hands favoured), no clips, the hand sockets and any other socket on an arm bone (SC2's jaws).
- Nothing rises above the head top: the build stops if anything does (the halo goes there). R6's shoulder stalk tops
  out at 1.62 m.

## SC2, the scrap claw (`frame_sc2.py`)
Tall and lanky (the clavicles +6.5 cm, the arms +7 cm), faded teal paint rusted at every edge, salvaged mismatched
parts (a tan knee guard, a lighter right forearm, a welded rust patch), a bucket head with one lit cracked optic. The
left arm is an orange crane arm: a box beam with a hydraulic ram, hoses over the elbow, a wrist rotator and a two-jaw
grabber instead of a hand. The upper jaw rides `middle_metacarpal_l`, the lower `thumb_01_l`; each has a hinge socket
(`SC2_SOCKET_JawA`, `JawB`, its X axis the hinge, a positive turn opens it), which `render::claw` turns to open and
shut the jaws (`player_anim.ron` `claw`: 8 degrees at rest, 34 drawn back for a swipe, -4 clamped as it lands). The
right arm has a five-finger hand. SCRAP CLAW is melee only (DIRECTION_LOG 34, game/DESIGN_DELTAS.md 85): no gun shows,
the right arm hangs free and swings opposite the right foot (Rain's clips hold a rifle), and the energy raises the claw
in front as a guard (jaws shut) or leans the body into a speed burst. In the game the claw hangs at the left side, draws
back during the swipe's hydraulic wind-up and sweeps across the front (third person from the left shoulder, first person
low on the left of the view); `<id>_claw.jpg` shows the keys, the guard and the moves. The guard has its own hitbox
profile (`hitboxes.ron` `claw_guard`), fitted to the raised claw by `render::rain`'s vertex test.

## Numbers
| | R6 | C3 | SC2 |
|---|---|---|---|
| LOD0 / LOD1 / arms triangles | 35,704 / 8,000 / 9,032 | 32,412 / 8,000 / 8,432 | 31,240 / 7,998 / 10,356 |
| head top, halo socket | 1.704 m, 1.924 m | 1.700 m, 1.920 m | 1.720 m, 1.940 m |
| widest (head, shoulders) | hammerhead 0.43 m, pauldrons 0.75 m | head 0.30 m, caps 0.56 m | head 0.23 m, shoulders 0.52 m |

## Hitboxes
The shells are bulkier than Rain. C3 keeps the standard boxes. **REARVIEW (R6) wears the `hammerhead` profile**
(`hitboxes.ron`; user, 2026-10-11: "widen head box, like this could be trade off for the vision"): the standard boxes
with the head in two, the neck and the bar's mount at the standard head's width (1.405-1.585 m) and the hammerhead bar
over it, 0.44 m across, up to 1.70 m, from 0.175 m ahead to 0.14 m behind. The rear-view mirror is paid for with a
bigger head to hit. Tests hold R6's head-bone vertices inside those boxes (`render::rain`) and check a rewound shot on
the bar's end (`vetf_sim` `frame_tests`). The pauldrons still reach past the arm boxes.

**SCRAP CLAW (SC2) wears the `claw` profile**: the standard boxes, but the left arm is two arm boxes fitted to the
hanging crane arm and claw (DIRECTION_LOG 30: "the hitboxes match the shapes"): the arm from the shoulder to the
wrist (x -0.40 to -0.19, 0.80-1.42 m, z -0.11 to 0.13 with the hoses behind) and the claw (x -0.345 to -0.045,
0.50-0.85 m, a little ahead of the thigh). `render::rain` `the_claw_profile_holds_the_claw` poses sc2.glb as the game
does and checks every forearm and claw vertex is inside them (and prints the bounds to tune by).

## Holding a gun
The game seats a stocked gun's butt at the right shoulder joint plus Rain's pocket (`player_anim.ron` `hold.pocket`).
On the robots that put the stock inside the chest shell (user, 2026-10-12, on `c3_poses.jpg`: "the stock is inside
the frame"). Each frame now moves its gun with `frames.ron` `gun_offset` (the gun's axes: +X right, +Y up, +Z back):
**R6 (0.16, -0.10, 0.06)**, **C3 (0.16, -0.10, 0.05)**: out past the chest to the shoulder plate, down under its lip,
and a little back. Back, not forward: the clips stand bladed with the left shoulder forward, so a gun further forward
leaves the left hand 5-9 cm short of the long guns' handguards (Warden, Heron, Bison) even after the 0.2 m slide. A
lowered gun (sprint, reload) moves by the same offset and the right hand follows it, else the reload clip's gun sinks
into the chest. Rain keeps zero, and so does a frame whose robot is missing and stands in with Rain. With Rain's arms
the left hand could not reach the handguard of a gun held that far out, so the arms grew (above).

Result (`render_hold.py` `guns`, `<id>_hold_guns.txt`): every gun with a stock clears the chest, waist and shoulder
shells in idle, aim (look 20 degrees up), jog, crouch and reload on both robots (C3: one sample point grazes in aim
up for the Hornet and the Heron), with both hands on the gun. `render::rain`
`robot_frames_hold_their_stocks_outside_the_chest` checks the aim pose on the exported GLBs through `pose_rain` itself
(the stock's whole bounds against each closed torso shell), and that Rain's pocket still sinks the Mako into the
chest; `a_robot_frame_moves_the_gun_by_its_offset` checks the shouldered and lowered offset and the fallback. A pistol
has no stock and stays in the hand. First person is a separate rig (the arms hang from points by the camera, no
torso), so it has no offset.

## Renders (`art/briefs/player_robots/models/`)
`<id>_vs_concept.jpg` (the concept turnaround above ours at its three views), `<id>_turnaround.jpg`, and from
`render_hold.py`: `<id>_hero.jpg` (Rain's jog), `<id>_poses.jpg` (run, aim, crouch, reload from the front and from
behind), `<id>_arms.jpg` (the first-person arms on the gun), `<id>_hold_guns.jpg` and `.txt` (every gun in idle, aim
up, run, crouch and reload, with the slide, the hands' misses and the stock points inside the torso; SC2 only its
pistols), `<id>_hold_compare.jpg` (before and after the offset, front and three-quarter), SC2's `sc2_claw.jpg` (the
claw through a swipe) and the menus' portraits (`game/assets/ui/frames/<frame id>.png`).

**In the maps** (`render_in_world.py`): all three robots in Showhome v3, the extraction map's container park and
WERVIK (TEST), lit by `lighting.ron` (LIGHTING STYLE VIBRANT by default, the game's default) with the TEXTURE STYLE
VIBRANT textures, fogged, bloomed, tonemapped and graded like the game, with measurements. `_in_world.jpg` is every
shot; `_in_world_before.jpg` pairs each shot with the robots as they were before the material tweak (DIRECTION_LOG
33), with the robots' and the ground's lightness (CIE L*) under each. After the tweak, under VIBRANT: the albedo's
linear luminance went from 0.08 to 0.13 on R6 and C3 (SC2 stays 0.10), below the ground's 0.135-0.22 in every map;
rendered, every robot stays darker than the ground it stands on (L* 22-49 against 28-64; R6 and C3 gained 2-7 L*,
most in the sun) and reads as its colours. VIBRANT's lower sky light (460-640, was 900) makes the shaded sides darker
than under ORIGINAL; the lighter paint roughly makes up for it. `render_in_world.py -- sheet --compare
before` builds the pair sheet after a `--variant before` render of the old builds (pose them first).

## A1, the ANDROID (2026-12-21, DIRECTION_LOG 78)

`frame_a1.py`: frame A of the concept sheet (`painted/A_android_turnaround_s13.jpg`) in the white colourway of the
user's quay picture: bone white shells, orange stripes (chest, crown, twin thigh bands, shin and forearm bands), an
olive field pack with a bedroll and a teal strip light, a lit visor slit, lit rings on the ears and hip drums. Built
like R6 and C3 (rigid shells on Rain's skeleton, her 16 clips), about 33,300 triangles at LOD0, head top 1.70 m.
Clavicles 4.5 cm, upper arms 3 cm and forearms 4 cm longer than Rain's.

- Bands and stripes carry no bevel: a bevel on a thin strip marks every vertex as a crest and the bake lightens
  it, which turned the orange to peach.
- In the game: frame id `android` (frames.ron, STANDARD's numbers, `gun_offset (0.15, -0.10, 0.07)` found with
  `robot_frames_hold_their_stocks_outside_the_chest`), the flat look (`tools/frames_flat/palettes.json` `a1`),
  the worn armor fit (`armor_look.ron` `a1`, from `tools/armor_fit/fit.mjs a1`), the portrait
  (`ui/frames/android.png`) and the inventory picture (`ui/inventory/frames/android.png`, from
  `art/briefs/inventory/_src/render_items.py ... frame_a1`).
- In-game pictures: `art/mocks/capture/frames_cast/` (capture mode's `cast`).

### Rebuilt to the uplink pod's standard (2026-12-21, DIRECTION_LOG 79)

The first build (bevelled boxes, bold orange stripes, flat palette colours) was rejected: "same quality like the
uplink pod", and it did not look like the picture. `frame_a1.py` is now built from smooth shells:

- `se` (superellipse sections), `spline`/`dense` (a Catmull-Rom curve through a few stations) and `org` (a shell
  lofted through them) give round, unbevelled shells; `at` reads a shell's station at a height, to seat seams,
  straps and marks on it. Other frames can copy these when they are rebuilt.
- LOOK is a clean glaze: `brush=0`, `brush_rough=0.03` (new key: how much the brush texture moves the roughness),
  low `blot`, no stripes, a few chips, dust toward the feet.
- `bake_maps` hides every other mesh for the occlusion bake. A curved shell's decimated LOD1 stands a hair outside
  it in places and baked grey patches into the white.
- In the game it is in `frame_look.ron` `painted`, not `models`: no flat look, its baked maps always show. Its
  flat PNGs are gone (`tools/frames_flat/palettes.json` still has an unused `a1`).
- Hold check with `gun_offset (0.15, -0.10, 0.07)`: no stock point in the chest on any gun, hands on their grips
  (worst miss 0.025 m, the WARDEN's left hand). In-game pictures: `art/mocks/capture/frames_uplink/`.
- Not redone yet: the worn armor fit (`armor_look.ron` `a1`) against the new chest and helmet.

### Copied from the picture (2026-12-21, DIRECTION_LOG 80)

This replaces the smooth-shell build above. `frame_a1.py`:

- `H(px, py)` turns a point of the enlarged picture (`a1/reference.png` shows the same crop) into (front, up), so the
  helmet, visor and underside outlines are traced. `helmet()` carries the outline across the head; `cut` / `keep`
  (exact booleans) make the visor, seams, armholes, knee and calf notches, pack flaps and pouches.
- `plate` is a faceted armour plate with a small bevel (`slant` / `rake` cut its ends at an angle).
- LOOK `decals` (new in `paint_nodes`): pictures with alpha painted on the outside of both sides, on light paint only
  (`a1/thigh_mark.png`).
- `render_reference.py` writes `a1_vs_reference.jpg`: the picture, the same view, the front.
- Arms are now 1 and 1.5 cm longer than Rain's (were 3 and 4), as the picture's arms are short; `gun_offset` is
  (0.10, -0.07, 0.07). Worst hand miss: the WARDEN's left hand, about 3 cm.
- Known differences: the knees sit about 5 cm lower than the picture's, because the legs are Rain's skeleton (shared
  clips and hitboxes). Blender's exporter warns that one face of LOD0 is not valid; it draws fine.

### Detail pass (2026-12-22, DIRECTION_LOG 81)

- `a1_sheets.py` (plain Python: numpy, scipy, Pillow) paints `a1/sheets/*.png`: the pack's cloth and the plates' panel
  lines, screws and stencils, each with a height map. Run it before the build when a sheet changes. The pack's mesh
  uses the same panel outlines (`LID`, `CENTRE`, `S_POUCH`...), so paint and shape stay in register.
- LOOK `sheets` lays them on (`robot_lib.sheet_layers`); `surface_detail` adds the fine finish and the relief. A frame
  with `sheets` gets a normal map and tangents in its GLB; the other frames bake as before. LOOK `tex=4096` is the
  body; the arms stay at 2048.
- New zones by `pattern`: 2 sheet cloth, 3 webbing, 4 leather. New shape helpers in `frame_a1.py`: `over` (a raised
  plate that follows the one below), `recess`, `cable`, `piston`, `buckle`, `bag`.
- `--draft` bakes the body only, into `<work>/a1/a1_draft.blend` (about 30 s with `VALETF_ROBOT_GPU=1` in a GPU slot).
- LOOK `ink_skip`: the shoulder blocks touch the chest in the T-pose; without it that contact bakes in as a brown ring.
- Edge wear uses the Bevel node: inside-out occlusion fails here because the shells sit inside one another.
- LOD0 is 76.8k triangles (was 43.7k), LOD1 9k, the body GLB about 13 MB.

### Imposing pass (2026-12-22, DIRECTION_LOG 82)

- Skeleton: shoulders 6 cm further out than Rain's and 2 cm higher (`shoulder_lift`), forearms 2.5 cm longer, knees
  6 cm higher (`thigh` / `calf`, `a1_sheets.KNEE_UP`). `fit_legs` carries the leg plates (drawn on Rain's lengths)
  over; `a1_sheets.leg_z` does the same for their marks.
- With new leg lengths Rain's clips would lift or sink the feet: `robot_lib.record_legs` / `replant_legs` solve both
  legs again in every frame of every clip, so ankles and feet stay where the clip put them (worst miss 7.5 mm).
- Square shoulder caps ride on the clavicles, so they stay level however the arm hangs. They are baked apart from the
  arms (`BAKE_SHIFT`), as they only touch in the T-pose.
- The helmet is flat facets (`ACROSS`) with a brow and a chin guard, and narrows from the ears to the visor and chin
  (`taper`); the pelvis is one ivory shell from back to front;
  the grey seen between the legs is a panel on the inside of each thigh.
- The worn armor (`armor_look.ron` `a1`) is still fitted to the older body: run `tools/armor_fit/fit.mjs a1` when the
  look is approved.

## R6 and C3 rebuilt as upgrades of A1 (2026-12-22, DIRECTION_LOG 82)

What the older sections say about R6's and C3's shapes, skeletons, paint and gun offsets describes the first builds, which
are gone (git history has them). Now:

- `frame_kin.py` holds what the kin share: A1's skeleton, hands, finish and sockets, the darker limb paint, `Dress` (builds
  A1's parts with zones repainted or left out) and `port` (the back port: 17 x 18 cm plate, twist-lock ring, centre 1.285 m
  up). `<P>_SOCKET_Back` sits on the port's face; packs will plug in there.
- `frame_r6.py`: a sensor bar across the head (inside the `hammerhead` hitbox), shoulder cameras, antennas.
  `frame_c3.py`: orange shoulders, breastplate, drum gauntlets, lifting beams on the arms and legs, a roll bar.
- A1 has the bare port too. Its packs are models of their own: `../packs/` (`pack_shapes.py`, `pack_sheets.py`,
  `build_packs.py`, `render_packs.py`), exported to `game/assets/characters/packs/` with their origin on the port's face; the
  game hangs them on `<P>_SOCKET_Back` (`val_etf/src/render/pack.rs`, `pack_look.ron`). `VALETF_BACK=pack` builds A1 with the
  pack of its reference picture, for a side-by-side only. `--views backs` renders the back from three-quarters.
- A pack keeps in front of y = 0.122 at the port (its back plate); nothing on a frame may stand further out behind the neck
  (C3's roll bar was pulled in for this).
- They use A1's `gun_offset`, are in `frame_look.ron` `painted` (no flat look), and `armor_look.ron` has their measured fits.
- About 65,000 (R6) and 69,000 (C3) triangles at LOD0, 9,000 at LOD1. Frame rate with a full match of them is unmeasured.
