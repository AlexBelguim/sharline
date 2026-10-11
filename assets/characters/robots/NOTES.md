# Robot player frames: build notes

The first two playable robot bodies (DIRECTION_LOG 24, `art/briefs/player_robots/README.md`): **R6** (the V-frame,
REARVIEW's body) and **C3** (the work-frame, WORKFRAME's body). Original designs, built procedurally in Blender; no
TRELLIS, nothing copied.

## Rebuild
```
B="C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"
$B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/build_robot.py -- r6   # ~2.5 min
$B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/build_robot.py -- c3
```
Flags: `--quick` (flat zone colours, no bake, no export), `--no-export`, `--no-render`, `--views turnaround`,
`--tex 2048`, `--samples 24`. Everything renders and bakes on the CPU (Cycles).

Writes `game/assets/characters/<id>/<id>.glb` and `<id>_arms.glb`, `<id>/<id>.blend`, `<id>/stats.json` (triangles
per LOD and per bone, sockets, bounds) and `art/briefs/player_robots/models/<id>_turnaround.jpg` and
`<id>_vs_concept.jpg`. The renders with a gun come from the saved .blend, held the way the game holds it:
```
$B -b --factory-startup --python-exit-code 1 assets/characters/robots/r6/r6.blend \
   -P assets/characters/robots/render_hold.py -- r6 [--views hero,poses,arms,guns,compare] [--before old.blend]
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
  stripes on `hazard` zones (C3's forearm bands). Maps: base colour and ORM (AO, roughness, metallic) 2048,
  emissive 1024 (R6's teal optics, C3's warm lamps; glTF emissive strength 4).
- **Sockets**: `<P>_SOCKET_Halo` 0.22 m over the head top (1.924 m on both), `<P>_SOCKET_HeadTop` (for head props;
  the halo rises by a prop's height), `<P>_SOCKET_HandR/HandL` (where Rain's are relative to the hand bones, so every
  gun's grip and the IK fit), `<P>_SOCKET_Back` (the jetpack mount), R6's `R6_SOCKET_RearCam` (the mirror's lens).
- **First-person arms** (`<id>_arms.glb`): the arm, hand and finger shells on the same skeleton, with their own
  2048 atlas (the hands favoured), no clips, the hand sockets.
- Nothing rises above the head top: the build stops if anything does (the halo goes there). R6's shoulder stalk tops
  out at 1.62 m.

## Numbers
| | R6 | C3 |
|---|---|---|
| LOD0 / LOD1 / arms triangles | 35,704 / 8,000 / 9,032 | 32,412 / 8,000 / 8,432 |
| head top, halo socket | 1.704 m, 1.924 m | 1.700 m, 1.920 m |
| widest (head, shoulders) | hammerhead 0.43 m, pauldrons 0.75 m | head 0.30 m, caps 0.56 m |

## Hitboxes
The shells are bulkier than Rain. C3 keeps the standard boxes. **REARVIEW (R6) wears the `hammerhead` profile**
(`hitboxes.ron`; user, 2026-10-11: "widen head box, like this could be trade off for the vision"): the standard boxes
with the head in two, the neck and the bar's mount at the standard head's width (1.405-1.585 m) and the hammerhead bar
over it, 0.44 m across, up to 1.70 m, from 0.175 m ahead to 0.14 m behind. The rear-view mirror is paid for with a
bigger head to hit. Tests hold R6's head-bone vertices inside those boxes (`render::rain`) and check a rewound shot on
the bar's end (`vetf_sim` `frame_tests`). The pauldrons still reach past the arm boxes.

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
up, run, crouch and reload, with the slide, the hands' misses and the stock points inside the torso) and
`<id>_hold_compare.jpg` (before and after the offset, front and three-quarter).
