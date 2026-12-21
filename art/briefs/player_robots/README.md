# Player robots: concept art

Concepts for SHARD/LINE's player model as a robot (the lore: players are androids, which explains respawning,
levelling and upgrades). Today every player is Blender Studio's Rain on Quaternius's UAL animations (DIRECTION_LOG
20); the user found human models "too hard to model" and asked whether robots would be easier.

KAY/O, Chappie, Pathfinder and a consumer humanoid were **mood references only**. No prompt names them, every
prompt describes original shapes, and seeds that drifted toward them were rejected (C v1, see below).

## Decisions so far (relayed from the user, 2026-10-11)
- **Fully mechanical.** Direction B (cyborg, partial human face) was dropped before it ran. No human parts or faces.
- **The halo stays in the game, but not in concept art.** Round 1 drew a halo; it is painted out of every round-1
  image (`_src/dehalo.py`). Later prompts keep the space above the head empty. **Antennas or crests on top of a
  head must go** (several seeds drew a small antenna; the halo sits there, 0.22 m over the scalp).
- **Frames instead of agents.** Bodies are added over time, each built around a gimmick (an ultimate or a passive);
  there are no fixed role classes. The user's first idea: a **rear-view camera** frame.
- **Picked:** the hover frame **H2** (egg core, tapered thruster, exhaust) and the work-frame **C3** (slate and
  safety yellow, caged twin-lamp head).
- **The hover frame may be smaller** than the others. It balances with less HP (decided later), not a matching
  hitbox; its size is noted below so HP can be tuned against it. It moves like everyone else and is **as loud as
  footsteps** (its thruster sound stands in for them).
- **Faces vary across frames**: a full screen face on only one or two frames.
- **The finish is the game's painted style**, with a signature colourway and alternates per frame, and skins made
  of socketed props plus texture swaps.
- **Build rules (DIRECTION_LOG 24):** legged frames are **about 1.70 m** to the top of the head (today's hitboxes
  fit), hands are **full five-finger** rigid hands, **upgrades may add bulk**, and the **halo is raised per head
  prop** (a tall hat lifts it by its own height).
- **Kept as they are: A, F1, H2 and C3.** F2 and R "looked too similar to the others; body style and shape can
  change", so round 5 gives each its own body plan (section 5): **F2 two-tone charcoal and pale ice blue** (the only
  blue frame) and **R olive drab** (the only green one), so colour separates them too.

## Built so far
- **R6** (REARVIEW's body) and **C3** (WORKFRAME's body), 2026-10-11: rigid parts on Rain's skeleton, painted maps
  baked in Blender. Build and numbers: `assets/characters/robots/NOTES.md`; game files `game/assets/characters/r6/`
  and `c3/`; renders in `models/` (`*_vs_concept.jpg` puts each next to its concept at the concept's three views).
  Both have longer clavicles than Rain so the arms hang from under the shoulder armour as drawn.
- **A1** (the ANDROID's body, frame A in the white colourway of DIRECTION_LOG 78), 2026-12-21: the same build
  (`assets/characters/robots/frame_a1.py`), bone white with orange stripes, an olive field pack and teal lights;
  game files `game/assets/characters/a1/`, renders `models/a1_*.jpg`.

## 1. Sheets (all JPG, under 1 MB)

| Sheet | What |
|---|---|
| **`_P_lineup.jpg`** | **The frame family now:** A, F1, F2a, R6, H2 and C3 side by side in the painted style at their design heights, with their silhouettes below (assembled from each frame's own turnaround). F2a and R6 are my picks among the round-5 options. |
| **`_S_scrap.jpg`** | **Scrap robots for free runs** (section 7): SC1 spring-leg, SC2 claw, SC3 sparky, SC4 cyclops, SC5 shield-side, a turnaround and a hero shot each. |
| **`_S_scrap_lineup.jpg`** | The five scrap robots beside the frame family (A, F1, F2a, R6, H2, C3) for scale, with silhouettes. |
| `_S_scrap_alts.jpg` | The scrap robots' second seeds, and the peg-leg tries that kept drawing two legs. |
| **`_P_lineup_options.jpg`** | The same, with all three round-5 options for F2 (a, b, c) and for R (5, 6, 7) between the kept frames. |
| **`_P5_rearview.jpg`** | Round 5: R redesigned, three body plans (R6 V-frame, R5 periscope, R7 crouched sprinter), turnarounds and back three-quarter heroes. |
| **`_P5_lantern.jpg`** | Round 5: F2 redesigned, three body plans (F2a stocky, F2b slender, F2c heavy-shouldered), turnarounds and heroes. |
| `_P_lineup_round4.jpg` | The round-4 lineup with its silhouettes, for comparison: A, F2 and R share one silhouette. |
| **`_P_frames.jpg`** | Round 4: each frame in the painted game style and its signature colourway, as a turnaround (front 3/4, side, back). F2 and R here are the round-4 designs, now replaced. |
| **`_P_colourways.jpg`** | Round 4: A, F1, F2, R, H2 and C3, each in its signature colourway plus three alternates. |
| **`_P_skins.jpg`** | Round 4: the skin sheet on F1 (8 skins: paint jobs plus socketed props). |
| **`_P_heads_upgrade.jpg`** | Round 4: the six face types as swappable heads, and the upgrade levels on A (plain frame to upgraded frame). |
| `_H_hover_hitbox.jpg` | The game's hitboxes over a legged frame and the first hover frame. |
| `_F1_expressions.jpg` | F1's screen-face expressions (glyph eyes only). |
| `_H2_hover.jpg` | Round 3: the hover frame rebuilt to fly (H2 picked, H3 teardrop) and the ball-roller fallback (H4). |
| `_C2_workframe.jpg` | Round 3: the work-frame redesign, C3 (picked) and C4 (clay). |
| `_R_rearview.jpg` | Rounds 2-3: the rear-view camera frame, up to R3 where the rear camera finally reads from behind. |
| `_F_screenface.jpg` | Round 2: friendly screen-face frames F1, F1b (hooded, sand and coral) and F2 (lantern head). |
| `_A_android.jpg` | Round 1: A, the android (the user: "that first batch looks great"). |
| `_C_workframe.jpg` | Round 1: C v1, **rejected**: its chunky olive-and-sand body with orange read too close to a known hero-shooter robot. |
| `_H_hover.jpg` | Round 2: H v1, **superseded** ("a normal one with its legs chopped off"). |
| `_lineup_generated.jpg` | Round 2 lineups straight from the generator: mood only (cartoon heads, fins over the head, no rear camera). |

Single images are in `scrap/` (scrap robots), `painted/` (rounds 4-5), `frames/` (rounds 2-3), `A_android/` and `C_workframe/` (rounds 1 and
3), named `<frame>_<view>_s<seed>.jpg`.

## 2. Why robots are easier to make than humans

- **Rigid parts parented to bones.** Each shell (upper arm, forearm, thigh, shin, ...) is a rigid mesh bound 100 %
  to one bone. There is no skin weighting, no corrective shapes, no muscle bulge and no candy-wrapper twist. A joint
  is a ball or hinge piece at the pivot that the neighbouring shells overlap, so it never opens a gap.
- **No cloth, hair or face.** No hair cards, no spring-driven scarf or ponytail, no facial rig, no eyes, no skin
  shader. A screen face is one emissive texture swapped per expression (see `_F1_expressions.jpg`).
- **It is the same modelling as the guns.** Bevelled hard-surface blocks with `bc.box` / `profile_extrude` /
  `add_bevel` in headless Blender, the palette materials and the painted trim textures we already use for the
  weapons (`assets/weapons/round5/`). A frame is closer to a gun than to Rain.
- **Variants are cheap.** Heads, colourways and skins are swaps on a shared skeleton: a different head mesh on the
  `head` bone, a different texture atlas, a prop on a socket. A new frame mostly reuses the limbs.
- **The UAL animations still work** because every legged frame keeps the mannequin bone names and a humanoid
  joint layout (the same retarget path Rain uses today, `assets/characters/rain/build_rain_anims.py`). Frames with
  other proportions (F2a's short legs and long arms, R6's wide shoulders) only change bone lengths.

## 3. Mapping a frame to the game skeleton

The game skeleton is Rain's (78 bones, UE5 mannequin names, `assets/characters/rain/rain_common.py`). A legged frame
puts one rigid part on each bone:

| Bone | Rigid part(s) |
|---|---|
| `root` | nothing |
| `pelvis` | pelvis block, hip plates with the hip rails (`<P>_SOCKET_HipL/R`) |
| `spine_01` | lower abdomen ring (overlaps the pelvis block) |
| `spine_02` | upper abdomen ring (graphite inner frame, so the bend shows through gaps) |
| `spine_03` | chest shell, back plate with the jetpack mount (`<P>_SOCKET_Back`), collar; R's rear camera |
| `neck_01` | neck joint |
| `head` | head shell and face (`<P>_SOCKET_Halo` 0.22 m over the scalp, world-aligned, as on Rain; `<P>_SOCKET_HeadTop`, `<P>_SOCKET_Face` for skins) |
| `clavicle_l/r` | shoulder yoke cap (`<P>_SOCKET_ShoulderL/R`) |
| `upperarm_l/r` | upper-arm shell (`upperarm_twist_01`: a ring near the elbow, optional) |
| `lowerarm_l/r` | forearm shell (`lowerarm_twist_01`: the wrist cuff, so wrist twist reads) |
| `hand_l/r` | palm block (`<P>_SOCKET_HandR/L` as on Rain: the gun IK needs no change) |
| `index/middle/ring/pinky_01..03_l/r`, `thumb_01..03_l/r` | one rigid segment per phalanx (metacarpals stay inside the palm) |
| `thigh_l/r` | thigh shell (`thigh_twist_01` unused) |
| `calf_l/r` | shin shell (`calf_twist_01` unused) |
| `foot_l/r`, `ball_l/r` | foot block, toe cap |

Export it like Rain: one skinned mesh per LOD with 1.0 weights (each vertex on one bone), so `rain.rs`, the IK,
the sockets and the clip set work as they are. Swappable parts (heads, props) are separate meshes bound the same
way, shown or hidden per loadout.

**Height (decided):** the hitboxes (`game/assets/data/hitboxes.ron`) were fitted to Rain at 1.70 m (head box
1.405-1.665 m), so legged frames are built to **about 1.70 m to the top of the head**.

### Round-5 body plans on the same skeleton
- **F2a (stocky):** short legs and long arms are only different bone lengths; the UAL clips retarget to them as they
  do for Rain. Check the rifle hold: long forearms push the hands past the grip, so the hand IK must pull them in.
- **F2b (slender):** thin shells leave visible gaps at the joints; the joint pieces fill them.
- **F2c (heavy shoulders, low head):** the head sits low on a short `neck_01`; the head box must follow it down or
  the frame gets a free head-shot advantage. Keep the head top at ~1.70 m by making the head taller.
- **R6 (V-frame):** the big shoulder shells ride on the clavicles and must be cut away under the arm so aim poses
  do not clip. The hammerhead is wide, so the head box grows sideways (or the hammerhead counts as torso).
- **R5 (periscope):** the tall box head is ~0.35 m tall; the head hitbox has to cover it, which makes R5 easier to
  head-shot. That is a balance cost of the design.
- **R7 (crouched sprinter):** the crouch is a posture offset (a layer on the spine and knees over every clip).
  Real digitigrade (reverse-knee) legs were asked for twice and never drawn; they would also need an extra leg bone
  per side, which the UAL clips do not drive.

### Hover and roller frames
- **H2 (hover):** no legs. The upper body uses the same bones (`spine_*`, `neck_01`, `head`, arms, hands); the core,
  the cone and the gyro ring hang on `pelvis` / `spine_01`. Leg bones stay in the skeleton but carry no mesh, so
  the clips still play. Movement needs a little code instead of leg clips: a forward lean from velocity, a bob, the
  gyro ring spinning, the exhaust plume scaling with thrust; crouch = sink lower, slide = skim.
- **H4 (roller fallback):** the ball spins from ground speed (one procedural bone), the torso leans into
  acceleration.

## 4. What is still hard
- **Hands (five-finger, decided).** 15 rigid phalanges per hand that must not clip in a grip. The game already
  poses fingers per grip kind (`player_anim.ron` `hands`), so the poses exist; the work is shaping the segments so
  a closed fist does not intersect. Model one hand kit and rescale it per frame (F2a's big hands, F2b's thin ones).
- **Shoulders and hips.** Rigid shells collide with the chest in aim and reload poses and with the pelvis in
  crouch and slide. Keep the shoulder cap on the clavicle, cut the chest shell away under the arm, and keep hip
  plates short. Bulky frames (C3's lifting housing) need checking against the rifle hold.
- **The waist.** Three spine bones bend; overlapping abdomen rings (one per spine bone) hide it.
- **Hover/roller motion** is procedural code, not clips (above). **Footsteps:** the hover frame has none, so its
  thruster sound plays on the footstep cadence and at footstep loudness (decided: as loud as footsteps).
- **The rear-view mirror** (R's gimmick) is a second camera rendered to a small texture each frame (Bevy
  render-to-texture, about 320x180), which costs one extra low-res render.
- **Generated sheets are not exact model sheets.** Turnaround views agree closely but not perfectly; details like
  rear lenses or bar faces needed several rewrites. A modeller should take silhouettes and parts from them, not
  measurements.
- **The painted finish is texture work.** Panels, trim, worn edges, stripes and chevrons are a base-colour atlas
  per colourway on shared UVs plus a trim sheet, the way the guns are done; colourways and skins swap the atlas.

## 5. The frames

| Frame | Body | Face type | Signature colourway | Alternates (`_P_colourways.jpg`) | Possible gimmick (user decides) |
|---|---|---|---|---|---|
| **A android** | slim, athletic, legged | **visor slit** (one horizontal light strip) + a side sensor ring | bone-white, graphite trim, teal | graphite/coral, sand/olive/teal, charcoal/ice | the baseline frame; a short sprint overclock |
| **F1 screen-face** | rounder, friendly, legged | **full screen** with glyph eyes (`_F1_expressions.jpg`) | sand, charcoal trim, coral | bone/teal, olive/coral, charcoal/ice | its face shows a team-visible ping or the direction of the last enemy it hit |
| **F2 lantern** (round 5) | **F2a stocky** (my pick): barrel chest, short legs, long arms, boxy head low on the shoulders. Options: F2b slender, F2c heavy shoulders | **eye bars + mouth bar** (reads on F2a's heroes: two bar eyes and a mouth line) | charcoal torso, pale ice-blue limb plates, bone trim, ice-blue face | round 4's alternates no longer apply (new body); colourways to follow once a body is picked | "audio meter": its bar face pulses with nearby footsteps; footstep pips on the HUD within ~15 m |
| **R rear-view** (round 5) | **R6 V-frame** (my pick): huge shoulders, wasp waist, low hammerhead sensor bar. Options: R5 periscope (tall box head), R7 crouched sprinter (wedge head) | **three optics** spread along the hammerhead (R5 and R7: a three-optic cluster) | olive drab, sand trim, gunmetal joints, teal | to follow once a body is picked | a rear-view mirror window in the HUD (the user's idea). The rear camera is a bold teal-ringed lens on the upper back (R6 s11 drew two) |
| **H2 hover** | egg core, tapered thruster, no legs, **compact** | **full screen** (as picked); a **single aperture lens** head also fits (`_P_frames.jpg`, last row) | ivory, sand trim, coral | graphite/teal, sand/coral, charcoal/ice | hovers over gaps, slow fall; as loud as footsteps; less HP |
| **C3 work-frame** | salvaged, legged, asymmetric lifting shoulder | **caged twin lamps** | slate, graphite trim, safety yellow | clay/graphite, bone/coral, charcoal/teal | carries more (extra loot capacity) and lifts heavy loot crates; slower |

**Why F2a and R6:** in the silhouette row of `_P_lineup_options.jpg`, F2a (a wide block with long arms) and R6
(an inverted triangle under a flat bar head) are the two shapes no other frame comes near. F2b reads close to A
(both slim and upright), F2c close to F2a, R5 close to A apart from its head, and R7's crouch is a posture more than
a body. The round-4 lineup (`_P_lineup_round4.jpg`) shows the problem they fix: A, F2 and R had one silhouette.

Notes on the picks:
- **R6:** its back view shows the rear camera on s11 (two teal lenses) but not on s12; the back three-quarter heroes
  show it on both. Its shoulder sensor stalk must stay below the head top (the hero s12 stalk reaches head height).
- **F2:** the neckless dome (F2c) was asked for twice and both times grew a head on a short neck; it is shown as the
  heavy-shouldered, low-head option instead. F2b's swept fins rose above the head and are trimmed to the head top.
- **H2, gyro ring:** the round-3 hero **s12** (`frames/H2_hover_hero_s12.jpg`) shows the gyro ring at the nozzle best;
  s11 has none. The painted round-4 sheets lean toward a fuller pod again; when building, keep round 3's taper.
- **C3:** most seeds add a small antenna on the head. It is painted out (`_src/deantenna.py`) where the images are
  used; build C3 without it. A short stub where it met the head may remain in a few images.
- **The skins came out squatter** (bigger heads, shorter legs) than F1's own turnarounds. Build skins on F1's real
  proportions; the sheet shows the props and paint, not the body.
- **Fins and antennas over a head** also show on some head-sheet and colourway seeds; the rule is the same: nothing
  rises above the top of the head except a skin prop under ~0.18 m.

### The hover frame's size (for HP tuning)
Design target, not a measurement of the images: head top about **1.35 m**, thruster nozzle about 0.35 m off the
floor. Hitbox proposal:

| Zone | Box (w x h x d, m) | Height band | Front area |
|---|---|---|---|
| head | 0.24 x 0.26 x 0.24 | 1.09-1.35 | 0.062 m² |
| core (torso zone) | 0.46 x 0.42 x 0.34 | 0.67-1.09 | 0.193 m² |
| cone (legs zone) | 0.30 x 0.32 x 0.28 | 0.35-0.67 | 0.096 m² |
| arms (2) | 0.12 x 0.55 x 0.14 each | | 0.132 m² |
| **total** | volume **0.126 m³** | | **0.48 m²** |

A legged frame (`hitboxes.ron`) has 0.151 m³ and 0.71 m² of front area, so the hover frame shows **about 68 % of
the target area** (83 % of the volume). Its head sits at another player's chest height. `_H_hover_hitbox.jpg`
shows how the first hover frame's pod would map to the legs zone.

## 6. Skins: socketed props and texture swaps (`_P_skins.jpg`)

| Skin | Prop (socket) | Texture swap |
|---|---|---|
| Outlaw | cowboy hat (`HeadTop`), bandana over the lower screen (`Face`) | dusty sand |
| Punk | mohawk crest of cable fins (`HeadTop`) | graffiti tags (abstract, no letters) |
| Hot rod | none | flame print on charcoal |
| Roadworks | traffic-cone hat (`HeadTop`) | hazard-tape bands on forearms and shins |
| Woodland | knitted scarf (`neck_01` / `spine_03`; stiff, or on springs like Rain's scarf) | camo |
| Racer | none | racing-stripe livery, a blank number disc |
| Sticker bomb | antenna bobbles (`EarL/R`, small springs) | sticker-bombed plating |
| Trinkets | backpack with dangling trinkets (`Back`, trinkets on springs) | teal |

- **The halo rises per head prop (decided).** It sits 0.22 m over the scalp; a head-top prop taller than ~0.18 m
  lifts it by the difference through a per-prop offset on `<P>_SOCKET_Halo`. The cone hat and the cowboy hat need it.
- **The back socket is the jetpack mount.** A backpack skin has to sit on the jetpack or replace its housing.
- **Texture swaps** reuse the frame's UVs: one base-colour atlas per skin, or a decal layer over the colourway.
- **Cheap to make:** each prop is a small rigid mesh on one socket; no prop deforms.

## 7. Scrap robots (free runs) (`_S_scrap.jpg`, `_S_scrap_lineup.jpg`)

The lore (`design/LORE.md`, DIRECTION_LOG 29): in a free run a partly erased copy of the mind runs a junk frame the
ship pulled off the salvage pile. The user: "really rusty and maybe half broken, maybe some lost a leg or arm, that
have some gameplay gimmick". Five body plans, each damaged where its gimmick comes from:

| Scrap robot | Body and damage | Upside | Cost | Tell (how others read it) | Hitbox |
|---|---|---|---|---|---|
| **SC1 spring-leg** | stocky, hunched dock labourer, ochre; left shin a truck coil spring; one lamp eye, one empty socket; ~1.60 m | **Hop:** a spring hop, higher than a jump (~1.2 m), ~3 s cooldown; clears waist-high cover | **no slide**; sprint −15 % | a clank-and-squeak on every left step; the hop's spring sound | standard: the spring is as wide as a shin, so the left leg box stays |
| **SC2 claw** | tall, lanky, teal-green; left arm a crane grabber claw with hoses; bucket head, one cracked optic; ~1.72 m | **Claw:** a fast (~0.4 s), long (~2 m), heavy melee swipe; also pries locked loot crates open faster | **one-handed guns only** (pistols, machine pistols, throwables) | the big orange claw; a hydraulic hiss before a swipe | proposal: the left arm box grows to the claw (wider, reaches lower): a bigger target is the price of a bigger weapon |
| **SC3 sparky** | squat barrel body, coral-red; a cracked battery pack on its back leaking teal; ~1.50 m | **Immune to EMP and scrambler effects** (when that gear exists); until then its spare charge **refills the jetpack faster** | **spark bursts:** every 30-45 s its own HUD scrambles for ~1.5 s (minimap, compass, halo readout), warned by a crackle 0.5 s before; the burst lights it up for enemies | visible sparks and a teal drip | proposal: a `squat` profile, ~0.88 height and ~1.1 width and depth (shorter, wider) |
| **SC4 cyclops** | gaunt, bone-white; open ribcage of struts and cables; one big cracked camera lens; mismatched olive arm; ~1.70 m | **Thermal flicker:** every ~6 s the crack flickers to thermal for ~0.4 s, outlining powered robots within ~30 m in its view (reuses the thermal optic's render, `design/systems/ROUND5_GUNS.md`) | **narrower view:** field of view −15°, a crack overlay at one edge of the screen | its lens glows amber when the flicker fires | standard: the open ribcage still counts as torso |
| **SC5 shield-side** | heavy, olive drab; a bare-steel car-door slab welded to its left forearm; slit-visor box head; ~1.68 m | **The plate:** hits on it take −60 %; held low, it covers the left half of the torso from the front-left | **heavy:** move speed −8 %, aiming down sights ~15 % slower; the plate cannot be dropped | the big bare-steel slab | proposal: the left arm box widens to the plate and is tagged as plate (the −60 % applies there) |

- **All numbers are placeholders** for data (`frames.ron`: `hp_mult`, `move_speed_mult`, `hitbox`, `passive`). A
  proposal for all five: **`hp_mult` 0.9 and no ultimate**, so a free robot stays weaker than a built frame; the
  gimmick is its passive.
- **Every gimmick is visible on the body** (spring, claw, sparks, lens glow, plate), so an enemy can read it at a
  glance, and each upside has a cost of the same size.
- **Rig:** all five keep Rain's skeleton. SC1's spring is a rigid mesh on `calf_l` that squashes procedurally on
  landing and hop; SC2's claw rides `lowerarm_l`/`hand_l` (the finger bones drive the three prongs) and its
  first-person arm needs one-handed holds; SC5's plate is rigid on `lowerarm_l`.
- **Extraction (the open question in LORE.md):** if a free-run robot comes back "in part", its junk parts (the
  claw, the spring leg, the door plate, the cracked lens) could become **skin props for real frames** on the same
  sockets as the skins in section 6: a cheap reward that shows where it came from.
- **What the generator would not draw:** a thin pipe peg leg (three tries; it always drew two legs, at most in
  different paint), so SC1 has a coil spring instead, which it draws in hero shots but rarely in turnarounds. The
  rust stays painted-style (orange-brown patches and streaks over faded paint) rather than photo-real corrosion;
  heavier rust is a texture decision when they are built.
- **My picks to build first:** **SC2 claw** (the clearest read and the simplest gimmick), **SC1 spring-leg** (a
  movement gimmick no frame has), then **SC4 cyclops** (its thermal reuses the thermal sight). SC5 needs plate-hit
  code; SC3's main upside waits for an EMP to exist.

## 8. Recommendation
**Build the frames as one family of rigid robots on Rain's skeleton, starting with A (the android) as the base
frame.** It has human proportions, so the UAL clips, the rifle IK and the hitboxes work unchanged. Its slim
build keeps rigid shells from clipping in the rifle hold, it reads as a neutral silhouette, so the halo still
carries the weight class, and its shell language is the guns'. Every other legged frame (F1, F2a, R6, C3) is A's
skeleton and joint set with new shells, a new head, new bone lengths where its proportions differ, and a new
colourway. H2 comes last, because it needs procedural motion code.

Order: A in its painted signature colourway, then the six-face head kit (`_P_heads_upgrade.jpg`) to prove head
swaps, then F1 and C3 (human proportions, new shells), then R6 and F2a (new proportions: check the rifle hold and
the hitboxes), then H2.

## 9. Questions for the user
Answered already: height (~1.70 m), hands (five-finger), upgrades (may add bulk), tall head props (the halo rises).

Scrap robots:
- **Which scrap robots to build:** SC2 claw, SC1 spring-leg and SC4 cyclops first (my picks), or others?
- **Spring instead of a peg leg** for SC1: fine, or should a modeller make the pipe peg leg the generator would not
  draw?
- **Hitboxes:** grow SC2's arm box to its claw and SC5's to its plate, and give SC3 a squat profile (proposals), or
  keep all five on the standard set?

Frames:

1. **F2's body:** F2a stocky (my pick), F2b slender or F2c heavy-shouldered? (`_P5_lantern.jpg`)
2. **R's body:** R6 V-frame (my pick), R5 periscope or R7 crouched sprinter? (`_P5_rearview.jpg`)
3. **Face for H2:** keep the picked screen face, or the single aperture lens from the painted sheets?
4. **C3:** two round lamp eyes side by side is a common robot trope (several famous robots have binocular eyes); keep
   the caged pair, or try a single wide caged lamp bar to make it more its own?
5. **R5's tall head** would be an easy head shot. If R5 is picked, accept that as its cost, or count the upper part
   of the periscope as a non-crit zone?

## 10. Prompts, seeds and settings
- **Generator:** local ComfyUI, Krea2 Turbo (`krea2_turbo_fp8_scaled`, Qwen3-VL 4B text encoder, Qwen image VAE),
  **no LoRAs**, text-to-image only. 8 steps, CFG 1.0, euler / simple. Turnarounds and sheets 1792x1024, single
  views 896x1344. Seeds 11 and 12 for everything (13 for an extra C turnaround; 13 and 14 for re-rolls).
- **Every prompt, exactly as run, with its seed and time:** `_src/generated_log.jsonl` (the same model, prompt and
  seed give the same image). The prompt building blocks are in `_src/jobs.py` (round 1 `BODY_V1`, rounds 2-3
  `BODY` / `BODY_HOVER2` / `BODY_ROLLER`, round 4 `STYLE2`, `FRAMES`, `COLOURS`, `SKINS`, `M2`).
- **Scripts (`_src/`):** `gpu_run.py` claims the shared GPU flag and runs `run_batch.py`; `make_sheets.py` builds
  every JPG and contact sheet from `picks.json` (sources: `raw/` generator output, `nohalo/` after `dehalo.py`,
  `clean/` after `deantenna.py`, all in the session scratch folder); `dehalo.py` paints the halo out of round-1
  images; `deantenna.py` paints thin antennas out of the space above a head; `hitbox_overlay.py` draws
  `_H_hover_hitbox.jpg`; `make_lineup.py` assembles `_P_lineup.jpg` from the frames' turnarounds.
- **Re-rolls:** A's painted turnarounds s11/s12 drew digits on the plates (dropped; s13/s14 used after the style
  text banned them); F2 s13/s14 retried the bar face; `PHs_*` is the H2 hover with its picked screen face.
- **Round 5** (`R5`/`R6`/`R7`, `F2a`/`F2b`/`F2c` in `jobs.py`, built on `BODY_RIG`, which drops `BODY`'s "normal adult
  human proportions"): v1 ran first and was reviewed but is not on the sheets (no bar faces, all-black F2, R6's mast
  over the head, the lens on R5's head back never drawn). The sheets use **v2** (`*v2`), which pushes each shape
  harder, takes the head sheet's wording for the bar face and makes F2 two-tone. Turnarounds and R heroes are
  antenna-cleaned (`clean/`); the F2 heroes are raw because `deantenna.py` clips a raised waving hand.
- **Scrap robots** (`SCRAP`, `SCRAP2`, `SCRAP_LEAD`, `SC1_SPRING` in `jobs.py`, style `STYLE_SCRAP2`): v1 then v2
  (more rust, missing panels, the peg leg and open ribcage spelled out), v3 opens each prompt with the damage, v4
  is SC1's coil spring. The sheets use SC1 v4, SC2 v3 (turnaround) and v2 (hero), and v2 for SC3-SC5.
- **Lineups:** `make_lineup.py <scratch> <out> family|options|round4|scrap`; the silhouette row is the cut-out mask with
  the floor shadow removed.
- **Prompt lessons:** the model draws a halo, antennas and digits unless told not to, and still adds a small
  antenna on some seeds; "number plates" become real digits (round-4 v2 style bans them); a camera "on the back of
  the head" never showed in a turnaround until it moved to the upper back; "no legs" in a turnaround can still give
  legs with jet boots (H3), while single hero shots obey better.
