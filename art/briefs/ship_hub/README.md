# Ship hub: concept art

These are concepts for the new menu hub, Rain's spaceship (DIRECTION_LOG item 22). The room layout, the
console stations and the boot camera are in [`LAYOUT.md`](LAYOUT.md).

## 0. Status

- **Round 1** is done: one cockpit in each of three art directions, two seeds each.
- **The user picked direction A, "lived-in explorer"**, as it is, with no A+B mix.
- **Round 1b** (everything else in A, the planet set with the range moon, the exteriors) has its prompts
  ready in `_src/jobs.py`.
- **Round 1b is blocked.** ComfyUI crashed at 04:24:52 (`Fatal Python error: Aborted` in the Krea2 sampler,
  step 6/8). The old process still held port 8188 at 05:20 and answered nothing, and the coordinator is
  restarting it.

## 1. What is here

| File | What |
|---|---|
| `_A_lived_in.jpg`, `_B_sleek_modern.jpg`, `_C_rugged_hauler.jpg` | Round 1 contact sheets: the cockpit in each direction, both seeds. |
| `_ALL.jpg` | All round 1 images on one sheet. (It is a JPG, not a PNG, to stay under 1 MB like every image here.) |
| `A_lived_in/`, `B_sleek_modern/`, `C_rugged_hauler/` | The images, as JPGs under 300 KB each. |
| `layout/` | The top-down room layout (`ship_layout.png` / `.svg` and the script that draws it). |
| `_src/jobs.py` | Every prompt and seed. |
| `_src/generated_log.jsonl` | The exact prompt, seed, size and time of every image generated so far. |
| `_src/run_batch.py`, `_src/gpu_run.py`, `_src/make_sheets.py` | The generation runner (it tolerates ComfyUI stalls), the atomic GPU-flag claim, and the JPG and contact-sheet builder. |

## 2. Round 1 picks: the cockpit in three directions

| Direction | Pick | Notes |
|---|---|---|
| **A: lived-in explorer** (chosen) | `A_lived_in/01_cockpit_s11.jpg` | All three moons are visible, and the cosy seating sits beside the pilot seat. |
| B: sleek modern | `B_sleek_modern/01_cockpit_s12.jpg` | The only image with every body in it. |
| C: rugged hauler | `C_rugged_hauler/01_cockpit_s12.jpg` | |

**Known problem in round 1: the big planet is real Earth** (North America is visible). It is fixed in the
round 1b prompts with invented geography: "one long hook-shaped green-and-tan supercontinent … scattered
chains of small islands … no recognisable Earth continents".

## 3. Round 1b: direction A, ready to run

Each command claims the GPU flag atomically, runs at most 10 images, and releases the flag:

```
python art/briefs/ship_hub/_src/gpu_run.py b2 A1b_cockpit_boot A1b_console_ui A1b_lounge_bunk A1b_galley A1b_workbench
python art/briefs/ship_hub/_src/gpu_run.py b3 A1b_hydro A1b_hold P_sky_v2 P_planet_earthlike P_moon_range
python art/briefs/ship_hub/_src/gpu_run.py b4 P_moon_ocean P_moon_ice P_moon_desert P_twin_suns_v2 X_drop_launch_v2
python art/briefs/ship_hub/_src/gpu_run.py b5 A1b_ext1 A1b_ext2 A1b_ext3
```

| Job | What |
|---|---|
| `A1b_cockpit_boot` | **The boot camera**, the shot the game opens on: a first-person view out of the canopy, with the planet, four moons and twin suns. Only a strip of console and the canopy frame show at the edges. No UI. |
| `A1b_console_ui` | **The ship console UI** on the flight console screen: a six-tab navbar, a star map, cards and a button, with placeholder blocks only and no text. |
| `A1b_lounge_bunk`, `A1b_galley` | The resting space: sofa, porthole, bunk alcove; galley counter, cooktop, kettle, shelves, fold-down table. |
| `A1b_workbench`, `A1b_hydro` | The reserved hideout bays: an empty workbench bay and a hydroponics farm bay. |
| `A1b_hold` | The cargo hold as storage, with **one improvised practice lane** between the crate stacks: a folding table and one target before sandbags. |
| `P_sky_v2` | The sky view: the planet, four moons (ocean, ice, desert, range), and a big white sun with a small orange companion. |
| `P_planet_earthlike`, `P_moon_ocean`, `P_moon_ice`, `P_moon_desert`, `P_moon_range` | Clean "planet on black" references for the planet shader, 1024², lit from the upper left. The range moon is slate-grey rock with mesas and canyons. |
| `P_twin_suns_v2` | The two suns alone: the big white sun and the small orange companion. |
| `A1b_ext1..3` | Three exterior silhouettes in A's paint (cream and sage, clay-red stripes, slate underside): a stout rounded hull with a bubble canopy, a greenhouse dome and a ring engine; a tug-like explorer with a greenhouse strip and two engine pods; a broad flying wing with a cargo belly. |
| `X_drop_launch_v2` | A drop pod leaving the belly of the A-style ship toward the planet (the match-start shot). |

## 4. Prompts and settings

**Model and settings (all images):**
- Krea2 Turbo text-to-image through ComfyUI at `http://127.0.0.1:8188`, with **no LoRAs**.
- Models: `krea2_turbo_fp8_scaled` (UNet), `qwen3vl_4b_fp8_scaled` (CLIP type `krea2`), `qwen_image_vae`.
- Sampling: KSampler with 8 steps, cfg 1.0, euler / simple, and ConditioningZeroOut as the negative. This is
  the same graph as `tools/comfy_gen.py`.
- Size 1536 × 864 (planets on black: 1024 × 1024).
- Seeds **11** and **12** for every job.
- About 15–35 s per image.

**How a prompt is built:** room text + direction line + style suffix. The full text is in `_src/jobs.py`,
and `_src/generated_log.jsonl` has it word for word. The parts:

- **Style suffix** (from the Showhome and extraction concepts): "Stylized 3D game environment concept art in
  the style of a modern hero shooter: clean planar hard-surface shapes, generous bevels, chunky readable
  silhouettes, painted slightly flat materials, soft colour gradients, minimal grime, grounded near-future
  design, not cyberpunk, no neon. No people, no text, no letters, no logos."
- **Direction A line:** "warm honey-toned wood panels and woven fabric in sage green and clay terracotta over
  slate-grey painted metal frames, cream ceiling panels, simple rounded fittings, potted plants and hanging
  greenery, soft warm lamp light, cosy and well cared for."
- **B and C, round 1 only:**
  - B: "smooth cream and warm white rounded panels, soft indirect cove lighting, pale sage upholstery,
    slate-grey floor, a few small soft violet accent lights…"
  - C: "heavy industrial slate-grey steel with chunky ribs and bolted plates, safety-orange painted frames
    and handrails, cream utility panels, grated metal floors…"

## 5. Open questions for the user

1. **Names** for the planet and the four moons (ocean, ice, desert, range).
2. **Body assignments:** extraction on the big planet and Showhome TDM / FFA on the ocean moon; the ice and
   desert moons kept for new maps. OK?
3. **Party members in your ship:** while friends sit in your lobby, should their Rains appear in the
   co-pilot seat or the lounge?
4. **Drop-pod launch at match start:** OK to use a 3–4 s exterior shot to hide the map load?
5. **The boot view:** should a faint "ESC" hint fade in after a few idle seconds, or show nothing at all?
