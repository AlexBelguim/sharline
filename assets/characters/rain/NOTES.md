# Rain: the player model

Every player the camera sees (other players and bots) is Blender Studio's **Rain**, her looks unedited, animated
with Quaternius's **Universal Animation Library** (UAL). User decision: "Rain, unedited, with the Quaternius
animations mapped onto her." Our own first-person view keeps its viewmodel.

## Sources and licences
- **Rain v2.2**: Rain Rig © Blender Foundation | cloud.blender.org, https://studio.blender.org/characters/rain/v2/,
  **CC BY 4.0** (attribution required; credited in `assets/CREDITS.md`, `game/assets/characters/rain/CREDITS.txt`
  shipped next to the model, and the `dist\README.txt` that `make_dist.cmd` writes). Downloaded 2026-10-08 as
  `rain_v22.zip`; the build reads `assets/characters/_shared/_source/rain/bundle/rain_rig.blend` (see its SOURCE.md).
- **UAL Standard (free)**: by Quaternius, **CC0**. From the official itch.io page
  (https://quaternius.itch.io/universal-animation-library, $0, no account) on 2026-10-11:
  `Universal Animation Library[Standard].zip`, 15,904,933 bytes, SHA-256
  `cc73fc4e495b82958207316596317a3f40b9fa38065bde1027937452da537724`. Kept in
  `assets/characters/_shared/_source/quaternius_ual/` (gitignored, with its SOURCE.md); the build reads the GLBs in
  `extracted/`. Both downloads are only opened as data by our own Blender scripts; `--factory-startup` keeps Rain's
  rig scripts from running.

## Rebuild
```
blender -b --factory-startup -P assets/characters/rain/build_rain.py         # ~1 min, CPU bake
blender -b --factory-startup -P assets/characters/rain/build_rain_anims.py   # ~1 min with the renders
blender -b --factory-startup -P assets/characters/rain/build_rain_arms.py    # ~30 s, CPU bake
blender -b --factory-startup -P assets/characters/rain/render_fp_hands.py    # review renders, ~5 min a sheet
```
- Stage 1 writes `_work/rain_base.blend` (gitignored) and the baked maps.
- Stage 2 writes `rain.blend`, `game/assets/characters/rain/rain.glb` and `renders/`.
- Stage 3 writes the first-person arms (see "First-person arms") and `_work/rain_arms.blend`, which
  `render_fp_hands.py` poses.
- Shared names, the bone map and paths are in `rain_common.py`. `ron_lite.py` reads the game's RON data for the
  review renders.
The sources are looked up in this checkout's `_source` folder first, then in the main checkout's.

## What changed for the game, and what did not
Unedited: her meshes, outfit, hair, face, proportions and colours. The game build:
- freezes each mesh as it renders (shape-key mix, mirror, clothing mask, lattice, solidify, auto smooth) at her rest
  pose, without the armature and subdivision (the game draws her cage), and scales her so her scalp is at 1.70 m
  (1.73 m with her hair; her own file has 1.62 m). Feet at 0, facing -Y, her right at -X;
- leaves out the clear cornea shells (refraction glTF cannot draw like Cycles), the viewport-only eyes, the eye dots
  and the unmasked body copy, all hidden at render in her file;
- decimates only parts that are hidden or tiny: the mouth interior, the shoe laces and eyelets (55 %), the hairband;
- bakes her node materials (Cycles, CPU) into one 2048 atlas: base colour (JPEG), tangent normal (PNG, her jeans'
  normal map and the top's, socks' and eyes' bump) and ORM (R ambient occlusion over 12 cm, kept soft; G roughness;
  B metallic). Her view-dependent hair sheen (fake anisotropy, tinted specular) cannot bake, so in the game her hair
  reads a little greyer than in her Cycles renders (`renders/rain_source_vs_game.jpg`);
- one material, one skinned mesh per LOD: **LOD0 60,920 triangles**, **LOD1 17,000** (mouth interior dropped, the
  rest collapsed; same atlas). Her own meshes total 76,974 triangles at rest.

## Skeleton (78 bones, UE5 mannequin names)
`root`, `pelvis`, `spine_01..03` (Rain has three spine bones: no `spine_04/05`), `neck_01`, `head`;
per side `clavicle`, `upperarm` (+`upperarm_twist_01`), `lowerarm` (+`lowerarm_twist_01`), `hand`, the
`index/middle/ring/pinky` `_metacarpal`, `_01.._03`, `thumb_01..03`, `thigh` (+`thigh_twist_01`), `calf`
(+`calf_twist_01`), `foot`, `ball`; and her extras `scarf_01..03`, `hair_ponytail_01..04`, `hair_strand_01..02`.
Bones are built from her deform bones' rest positions (T-pose). Her 380 deform bones' weights are summed onto these
(every face, eye, teeth, tongue and ear bone onto `head`: there is no facial animation; correctives onto their limb),
four influences per vertex, normalised. Vertices her armature never moved (carried by her head lattice) go to `head`.

## Sockets (empties on bones, exported as glTF nodes)
- `RAIN_SOCKET_Halo` on `head`: 0.22 m over her scalp (1.92 m at rest), world-aligned. The game keeps the halo level
  and only follows its position.
- `RAIN_SOCKET_HandR` on `hand_r`: the web of the right hand on a pistol grip, in weapon axes (muzzle -Y, up +Z, the
  gun's left +X; the hand angled 40° down the grip, palm to the gun's left). A gun's origin (its grip) goes here.
- `RAIN_SOCKET_HandL` on `hand_l`: the support palm under a handguard (palm up, fingers 50° across). The game's IK
  puts it on each gun's `*_SOCKET_LeftHand`.

## In the game (`game/crates/val_etf/src/render/`)
- `rain.rs` drives the clips; the gun points along the look with its stock's butt at her right shoulder, and two-bone
  IK (`rain_ik.rs`) puts her right hand's socket on the gun's grip and her left hand's on its `*_SOCKET_LeftHand`. The
  grip, support socket, magazine socket and butt are measured from each gun's own nodes, so every gun, stock and
  foregrip fits, and new guns with the same socket names too.
- `rain_springs.rs`: her ponytail, hair strand and scarf tail swing on damped springs, bounded to a cone around the
  animated direction and kept above her feet (a dead body's ponytail lies on the floor).
- `fp_arms.rs`: our own first-person hands, `rain_arms.glb` on the viewmodel gun with the same IK.
- Both hold each gun by grip kinds (`player_anim.ron` `hands`).
  - Right hand: a pistol-grip hold per gun (`rifle_raked` for the Mako, `rifle_forward` for the Warden, `rifle` for
    the rest, `pistol` for the sidearms to come).
  - Support hand: by the deepest `*_SOCKET_LeftHand`'s name: `handguard`, `vertical` (grips t1-t3), `angled`, `ugl`,
    `pump` (the Bison, riding its pump), `pistol_cup`.
  - Each kind gives the hand socket's place from the gun socket and a finger pose (per-joint curls, thumb opposition,
    palm cup, spread).
  - The arms roll so the elbow is a hinge. The wrist's twist is spread over the forearm (0.3) and its twist bone
    (0.7), and kept continuous from frame to frame.

## First-person arms (`build_rain_arms.py`, `rain_arms.glb`)
- The faces her arm bones move, on the same skeleton with the hand sockets, with no clips.
- **Fuller forearms**: a radial scale about each forearm (1.03 at the elbow, 1.25 at the wrist, none past the palm),
  weighted by each vertex's share on the arm bones. Median wrist radius goes from 20 to 25 mm and mid-forearm from 27
  to 31 mm. Her slim wrists read as sticks from inches away.
- **Cuffs**: a knit cuff on each wrist, charcoal cloth with a teal stripe (STYLE_GUIDE colours). It is fitted to the
  skin by ray casts, its ends are walls that meet the skin in a clean ring, and it is skinned from the skin beneath it.
  It exists only in first person: the third-person `rain.glb` stays unedited.
- **Own maps** (2048): base colour from her atlas with a little tone (warmer knuckles and fingertips, paler palms,
  a touch darker toward the elbow) and baked AO in the creases; a tangent normal map from a twice-subdivided copy with
  fine skin grain and a knit grain on the cuffs; ORM. Own UVs: her atlas islands packed to fill the map, plus the cuffs.
- 10,388 triangles, one material, 5.5 MB.

## Review renders of the first-person hands (`render_fp_hands.py`)
- It poses `_work/rain_arms.blend` exactly as the game does: the same data (`player_anim.ron`,
  `weapon_models.ron`, `attachments.ron`), the same IK, arm roll and finger posing, ported to Blender's space.
- Each primary is assembled from its GLBs with every underbarrel part that fits it. Its default optic is used; a
  magnified optic is swapped for the holo when aimed, as the scope view hides the arms.
- Each is posed at the hip and aimed (raised from the hip in steps, as the game blends it).
- Sheets in `renders/`:
  - `fp_hands_hip.jpg` and `fp_hands_ads.jpg`: the game's view, 68 degrees tall, 16:9;
  - `fp_hands_detail_hip.jpg`: the player's view zoomed on each hand, plus each hand from the gun's side;
  - `fp_hands_detail_ads.jpg`: the sight picture zoomed, plus each hand from the side.
- `--only`, `--cams` (for example `R+x`: the right hand seen from the gun's +X) and `--set pose.field=...` help
  tuning. A tagged run goes to `_work/review/`.

## Animations (in `rain.glb`, 30 fps, one skeleton)
| Clip | From UAL Standard | Notes |
|---|---|---|
| Idle | Idle_Loop | rifle ready hold |
| Walk_F / Walk_B | Walk_Loop (B played backwards) | 0.959 m/s own speed |
| Jog_F / Jog_B | Jog_Fwd_Loop (B backwards) | 5.269 m/s |
| Sprint_F | Sprint_Loop | lowered "port" hold, 8.115 m/s |
| Crouch_Idle | Crouch_Idle_Loop + 20 % Idle_Loop | raised to the game's crouch height |
| Crouch_F / Crouch_B | Crouch_Fwd_Loop + 20 % Walk_Loop (phase-aligned) | 0.718 m/s |
| Jump_Start | Jump_Start, from 4 frames before take-off | |
| Fall | Jump_Loop | also jetpack and zipline |
| Land | Jump_Land | |
| Slide | Crouch_Idle_Loop frame 0, leaned back, front leg out | a pose |
| Death | Death01 | no gun hold |
| Reload | authored (IK keys over Idle_Loop's body) | the pack's is a pistol reload |
| Hit | Hit_Chest | upper-body flinch |

The free pack has no strafe or rifle clips. Strafing is the forward or backward cycle with her hips turned toward the
move direction and her upper body turned back to the aim (`game/.../render/rain.rs`). The rifle hold is solved once
with Blender IK (right hand's socket on a grip frame 20 cm in front of her right shoulder at chest height, gun level;
left hand 26 cm up the handguard, as far as her short arms reach; elbows down) and laid over the arms of every clip
except Death; the sprint uses a lowered "port" hold. The reload: the gun cants 28° and dips, the left hand goes from
the handguard to the magazine, to a pouch at her left hip and back.

**Retargeting** (per frame, world space): the torso bones (pelvis, spine, neck, head) take the source bone's turn
from its rest, so her own spine curve stays; every limb, hand, finger and foot bone points where the source bone
points (rest directions aligned first) and twists as it twists. The pelvis moves as the source's, scaled by leg length
(0.984). Each grounded clip is lifted so its lowest foot stands where her rest foot does. Twist, metacarpal, scarf
and hair bones follow their parents; the ponytail keeps part of its rest attitude (stiff hair), so a bowed head does
not flick it up.

**Foot sliding:** each loop's own speed comes from the pack's root-motion copy (`UAL1_Standard_RM.glb`, root travel
per cycle, scaled by leg length) and goes to `game/assets/data/player_anim.ron`. The game advances one shared cycle at
run speed over the blended loops' stride, so a planted foot stays put at any speed (walk 2.6, jog 4.8, sprint 7.0,
crouch 2.4 m/s, and the slower heavy loadouts).

**Contact sheet:** `renders/rain_poses_sheet.jpg` (16 key poses with a Mako in her hand socket). It shows the clips as
exported: in the game the aim lock turns her upper body so the gun points along the look, which straightens the jog's
and crouch's forward lean of the arms. Turnaround: `renders/rain_turnaround.jpg`; LOD0 next to LOD1:
`renders/rain_lod0_lod1_three_quarter.jpg`; her own file next to the game build: `renders/rain_source_vs_game.jpg`.

## Known limitations
- Hair sheen: see above. Facial expressions, eye and jaw motion are gone (all on `head`).
- The springs know her feet but not her body: a strong swing can brush the scarf tail into her chest or the
  ponytail past her neck (each is held within a cone of its animated direction).
- Grip poses are per kind, not per gun: a new gun with an odd grip needs its own kind (one rule and one entry in
  `player_anim.ron`). The right index lies on the trigger; on the Mako its tip shows just through the left side of the
  trigger guard. The Heron's support fingertips can touch the bottom edge of the holo window when aimed.
- Raising the gun turns the right wrist about 180 degrees relative to its hinged forearm, because the elbow follows a
  fixed pole by the shoulder. The roll is spread and continuous (no pop), but a target-relative pole would turn it
  less.
- The slide is a leaned crouch pose, not a true slide; there are no mantle, zipline or jetpack clips (the take-off
  and fall poses stand in).
- Strafes are hip-turned forward and backward cycles: the free pack has no strafe clips (its paid tiers were not
  checked).
- Bone rolls come from Rain's deform bones, not the UE5 mannequin's axes: UE5 names, Rain's orientations. Retargeting
  an Unreal animation onto her needs a retarget step, not a straight copy.
