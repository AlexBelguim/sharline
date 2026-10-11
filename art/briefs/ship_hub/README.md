# Ship hub: concept art

These are concepts for the new menu hub, Rain's spaceship (DIRECTION_LOG item 22). The room layout, the boot
camera and the console stations are in [`LAYOUT.md`](LAYOUT.md).

**The user picked direction A, "lived-in explorer"**, as it is. Round 1 compared three directions on the
cockpit. Round 1b made everything else in A. Round 1c made the chosen exterior.

**The user's decisions (2026-10-11):**
- **Exterior:** 02's tug body with 01's bubble canopy, **unarmed** (`exterior/05_*`, `06_*`).
- **Bodies:**
  - extraction on the big planet;
  - Showhome TDM / FFA on the ocean moon;
  - the full gun range on the range moon;
  - the ice and desert moons kept for new maps.
- **Friends in your lobby appear in your ship**, walking around as Rain. They board through the belly hatch
  onto 8 spawn pads in the aisle (LAYOUT section 4b).
- **The 3–4 s drop-pod launch replaces the loading screen.** If the map isn't ready, it loops on the pod
  falling through clouds (LAYOUT section 6).
- **Boot view ESC hint:** by default, a faint hint after 8 s idle, which the user can change.

## 1. Contact sheets

| Sheet | What |
|---|---|
| **`_ALL.jpg`** | Every round 1b pick on one sheet. (It is a JPG, not a PNG, to stay under 1 MB like every image here.) |
| `_A_lived_in.jpg` | The rooms: boot view, console UI, lounge and bunk, galley, workbench bay, hydroponics bay, cargo hold. |
| `_planets.jpg` | The planet set: sky view, big planet, ocean / ice / desert / range moons, twin suns. |
| `_exterior.jpg` | Three ship silhouettes and the drop-pod launch. |
| `_round1_cockpits.jpg`, `_round1_{A,B,C}_*.jpg` | Round 1: the cockpit in three directions (A, B, C). |
| `_built_vs_concept.jpg` | The built interior (`assets/maps/ship/`, procedural Blender) beside each style-A concept. |

## 2. Round 1b picks (direction A)

Every job ran with seeds 11 and 12, and the better seed is kept. The alternate seeds are not committed, but
`_src/generated_log.jsonl` has the exact prompts, so they can be regenerated (same model, same seed, same
image).

### Rooms: `A_lived_in/`

| File | Seed (alt.) | Notes |
|---|---|---|
| `01_boot_view.jpg` | 12 (11) | **The shot the game opens on.** It is a first-person view out of the canopy with no UI: the planet with its invented hook continent in the lower right; the ocean, ice, rocky range and desert moons across the middle; the big white sun and small orange companion in the upper left. A strip of console and canopy frame, plus plants, show at the edges. Seed 11 drew the range moon as a floating rock chunk. |
| `02_console_ui.jpg` | 11 (12) | **The ship console UI** on the flight console, in a honey-wood bezel. It has a six-tab navbar with the first tab underlined in violet, a star map with orbit rings and moons, a card column and a clay action button. It uses placeholder bars only. The star-map globe drifts toward real Earth shapes; in the game it shows the real planet. |
| `03_lounge_bunk.jpg` | 11 (12) | A sofa bench with cushions, a low table, a porthole onto the planet, and the bunk alcove with its curtain, blanket and reading light. |
| `04_galley.jpg` | 12 (11) | A counter with a cooktop and oven, a kettle, open shelves with jars and mugs, a fold-down table with two stools, and a porthole. |
| `05_workbench_bay.jpg` | 11 (12) | The empty hideout bay: a workbench, an empty pegboard and shelves, a crane rail with a hook, painted floor stripes and a closed bay door. |
| `06_hydroponics_bay.jpg` | 11 (12) | Tiered grow racks with greens and tomatoes, warm white grow lights, a walkway, tanks and pipes. |
| `07_cargo_hold_lane.jpg` | 12 (11) | **The cargo hold as storage:** cases strapped under cargo nets on both sides, and one improvised lane between them, with a folding table and mat and one round target before sandbags. |
| `r1_cockpit_s11.jpg`, `r1_cockpit_s12.jpg` | — | Round 1 cockpits. **Their planet is real Earth**; use them only for the cockpit interior. |

### Planet set: `planets/`

These are the references for the planet shader. Each one is a planet on black, lit from the upper left.

| File | Seed (alt.) | Notes |
|---|---|---|
| `01_sky_view.jpg` | 11 (12) | The whole system: the big planet below, the ocean / ice / desert / range moons, and the big white sun with its small orange companion. |
| `02_planet_earthlike.jpg` | 12 (11) | **An invented hook-shaped supercontinent** with island chains, polar ice, cloud bands and a blue rim. Seed 11 drew the Americas, so the v2 prompt works only about half the time. Always check new seeds for real Earth. |
| `03_moon_ocean.jpg` | 11 (12) | Turquoise shallows, green island chains and thin clouds. The proposed home of Showhome TDM / FFA. |
| `04_moon_ice.jpg` | 11 (12) | White and pale-blue ice sheets, cyan fracture lines and frosted craters. |
| `05_moon_desert.jpg` | 11 (12) | Ochre and rust dune seas, a canyon, pale flats, craters and a dusty rim. |
| `06_moon_range.jpg` | 12 (11) | **The range moon:** slate-grey and sage rock with flat mesas and craters. Both seeds draw the mesas as relief that breaks the round silhouette. The shader keeps a clean sphere, and the mesas become albedo and normal detail. |
| `07_twin_suns.jpg` | 11 (12) | A big white sun with a wide glow, and a much smaller deep orange companion to its lower right. |

### Exterior: `exterior/`

| File | Seed (alt.) | Notes |
|---|---|---|
| `01_silhouette_rounded_ring.jpg` | 11 (12) | A stout rounded hull with a bubble canopy, a greenhouse dome and one big ring engine. It reads instantly as a silhouette, but the ring engine leaves no room for the tail ramp in LAYOUT. |
| `02_silhouette_tug_greenhouse.jpg` | 11 (12) | A tug-like explorer: a raised cab, a long greenhouse strip along the back, two big engine pods, and **the drop pod docked under the belly**. |
| `03_silhouette_flying_wing.jpg` | 11 (12) | A broad, low flying-wing body with a long canopy and tail fins. It reads as a generic fighter. |
| `04_drop_pod_launch.jpg` | 11 (12) | The match-start shot, which replaces the loading screen: the pod drops from the belly hatch toward the planet, the mothership is in A's paint, and the twin suns are in the sky. |
| **`05_chosen_merged_side.jpg`** | 11 (12) | **The chosen design**, from the side: 02's tug body with 01's bubble canopy, the greenhouse strip, the engine pods, the belly pod and a flat tail with the ramp. |
| **`06_chosen_merged_three_quarter.jpg`** | 11 (12) | **The chosen design**, three-quarter front view under the twin suns. Seed 12 drew a letter-like glyph on the hull, so it was rejected. |

**The chosen exterior: 02's tug body with 01's bubble canopy, unarmed (the user's pick).**
- LAYOUT section 6b maps every exterior feature onto a room. The greenhouse strip sits over the lounge,
  galley and hydroponics bay; the belly hatch is the drop pod's and the guests'; the ramp is at the tail.
- Both merged images still show thin sensor rods at the nose and belly. The prompt said "unarmed … no
  weapons", but Krea2 has no negative prompt. Leave the rods out when modelling, or keep one short antenna,
  so nothing reads as a gun.

## 3. Prompts and settings

**Model and settings (all images):**
- Krea2 Turbo text-to-image through ComfyUI at `http://127.0.0.1:8188`, with **no LoRAs**.
- Models: `krea2_turbo_fp8_scaled` (UNet), `qwen3vl_4b_fp8_scaled` (CLIP type `krea2`), `qwen_image_vae`.
- Sampling: KSampler with 8 steps, cfg 1.0, euler / simple, and ConditioningZeroOut as the negative. This is
  the same graph as `tools/comfy_gen.py`.
- Size 1536 × 864 (planets on black: 1024 × 1024).
- Seeds 11 and 12.
- About 10–25 s per image.

**How a prompt is built:** scene text + direction-A line + style suffix. The full text is in `_src/jobs.py`
(job ids `A1b_*`, `A1c_ext_merged_*`, `P_*`, `X_drop_launch_v2`), and `_src/generated_log.jsonl` has every prompt as it was
sent. The parts:

- **Style suffix:** "Stylized 3D game environment concept art in the style of a modern hero shooter: clean
  planar hard-surface shapes, generous bevels, chunky readable silhouettes, painted slightly flat materials,
  soft colour gradients, minimal grime, grounded near-future design, not cyberpunk, no neon. No people, no
  text, no letters, no logos."
- **Direction A:** "warm honey-toned wood panels and woven fabric in sage green and clay terracotta over
  slate-grey painted metal frames, cream ceiling panels, simple rounded fittings, potted plants and hanging
  greenery, soft warm lamp light, cosy and well cared for."
- **Planet (v2, which fixes "real Earth"):** "a huge lush ocean world, Earth-like but clearly alien: deep
  blue oceans, one long hook-shaped green-and-tan supercontinent curving across it and scattered chains of
  small islands, white cloud swirls, a glowing blue atmosphere rim, no recognisable Earth continents".
- **Suns:** "one big bright white sun with a much smaller orange companion sun close beside it".
- **Planets on black:** "A single {body}, centred and fully visible …, lit from the upper left …, isolated
  on a pure flat black background, no stars …", followed by a painted-asset style line.
- **Exteriors:** "Side profile of a mid-sized personal starship about 35 metres long … {shape}; warm cream
  and sage hull panels with clay-red stripes and a slate-grey underside", followed by a vehicle style line.

**Tools in `_src/`:**
- `gpu_run.py <label> JOB…` claims the GPU flag atomically, runs the jobs and releases the flag.
- `run_batch.py` is the runner. It tolerates ComfyUI stalls.
- `make_sheets.py <raw> art/briefs/ship_hub _src/picks_r1b.json` writes the pick JPGs (under 1 MB) and every
  contact sheet.

## 4. Open questions for the user

1. **Names** for the big planet and the four moons (ocean, ice, desert, range).
2. **The boot-view ESC hint:** keep the default (a faint hint after 8 s idle), change the delay, or turn it
   off?
