# Ship hub: concept art

These are concepts for the new menu hub, Rain's spaceship (DIRECTION_LOG item 22). The room layout, the boot
camera and the console stations are in [`LAYOUT.md`](LAYOUT.md).

**The user picked direction A, "lived-in explorer"**, as it is. Round 1 compared three directions on the
cockpit. Round 1b made everything else in A.

## 1. Contact sheets

| Sheet | What |
|---|---|
| **`_ALL.jpg`** | Every round 1b pick on one sheet. (It is a JPG, not a PNG, to stay under 1 MB like every image here.) |
| `_A_lived_in.jpg` | The rooms: boot view, console UI, lounge and bunk, galley, workbench bay, hydroponics bay, cargo hold. |
| `_planets.jpg` | The planet set: sky view, big planet, ocean / ice / desert / range moons, twin suns. |
| `_exterior.jpg` | Three ship silhouettes and the drop-pod launch. |
| `_round1_cockpits.jpg`, `_round1_{A,B,C}_*.jpg` | Round 1: the cockpit in three directions (A, B, C). |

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
| `04_drop_pod_launch.jpg` | 11 (12) | The match-start shot: the pod drops from the belly hatch toward the planet, the mothership is in A's paint, and the twin suns are in the sky. |

**Recommended exterior: 02, the tug with the greenhouse strip, with 01's bubble canopy on the nose.**
- Its long body matches LAYOUT's 32 m interior. The greenhouse strip sits over the lounge and the
  hydroponics bay, and there is room for the ramp at the tail.
- It already shows the belly drop pod.
- Taking 01's bubble canopy matches the wrap-around cockpit inside.
- All three images show small gun barrels on the nose or belly. Leave them out when modelling, because this
  is a home, not a gunship.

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
(job ids `A1b_*`, `P_*`, `X_drop_launch_v2`), and `_src/generated_log.jsonl` has every prompt as it was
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

1. **Exterior:** 02 with 01's bubble canopy (recommended), or another mix?
2. **Names** for the planet and the four moons (ocean, ice, desert, range).
3. **Body assignments:** extraction on the big planet and Showhome TDM / FFA on the ocean moon; the ice and
   desert moons kept for new maps. OK?
4. **Party members in your ship:** while friends sit in your lobby, should their Rains appear in the
   co-pilot seat or the lounge?
5. **Drop-pod launch at match start:** OK to use a 3–4 s exterior shot to hide the map load?
6. **The boot view:** should a faint "ESC" hint fade in after a few idle seconds, or show nothing at all?
