# Ship hub: concept art (round 1, PARTIAL)

These are concepts for the new menu hub, Rain's spaceship (DIRECTION_LOG item 22). The room layout is in
[`LAYOUT.md`](LAYOUT.md).

> **Status: partial.** Only the three cockpit views exist so far (3 directions × 2 seeds). ComfyUI crashed
> at 04:24:52 during the 7th image (`A_lounge`, seed 11). Its log shows `Fatal Python error: Aborted`
> inside the Krea2 sampler at step 6/8. The process still holds port 8188 but answers nothing. The
> permission system blocked this session from restarting the shared ComfyUI, so generation stopped here.
> Every remaining prompt is ready to run (section 5): about 52 more images, 5 batches of 12.

## 1. What is here

| File | What |
|---|---|
| `_A_lived_in.jpg`, `_B_sleek_modern.jpg`, `_C_rugged_hauler.jpg` | One contact sheet per direction. For now each has only the cockpit, with both seeds. |
| `_ALL.jpg` | All six cockpit images. (It is a JPG, not a PNG, to stay under 1 MB like every image here.) |
| `A_lived_in/`, `B_sleek_modern/`, `C_rugged_hauler/` | The images, as JPGs under 300 KB each. Both cockpit seeds are kept so the user can choose the menu backdrop. |
| `layout/` | The top-down room layout (`ship_layout.png` / `.svg` and the script that draws it). |
| `_src/jobs.py` | Every prompt (style suffix, direction lines, rooms, planets, exteriors) and the seeds. |
| `_src/generated_log.jsonl` | The exact prompt, seed, size and time of every image generated so far. |
| `_src/run_batch.py`, `_src/gpu_run.py`, `_src/make_sheets.py` | The generation runner, the GPU-flag claim, and the JPG and contact-sheet builder. |

## 2. Picks so far

| Direction | Cockpit pick | Why | Alternative |
|---|---|---|---|
| **A: lived-in explorer** (wood, sage and clay fabric, plants, warm light) | `A_lived_in/01_cockpit_s11.jpg` | All three moons are visible (ocean, ice, desert), and the cosy seating frames the pilot seat. It reads as a home. | `01_cockpit_s12.jpg`: busier, and one moon is missing. |
| **B: sleek modern** (cream panels, cove light, pale sage, small violet accents) | `B_sleek_modern/01_cockpit_s12.jpg` | The only image with every body: both suns (white and orange), plus the ocean, ice and desert moons. The view is calm and bright, with lots of clear space for a menu overlay. | `01_cockpit_s11.jpg`: one moon is missing. |
| **C: rugged hauler** (slate steel, safety-orange frames, grating) | `C_rugged_hauler/01_cockpit_s12.jpg` | Its cream panels give a cleaner palette. | `01_cockpit_s11.jpg`: heavier orange framing. |

**Known problem in all six images: the big planet is real Earth.** You can see North America and the Gulf
of Mexico. The planet must be an original world, so treat these images as mood and interior references
only. The v2 prompt (section 4) describes invented geography instead: one long hook-shaped supercontinent
and scattered island chains. It is written but not yet run.

The second sun and the desert moon also both come out as small orange discs, and they are hard to tell
apart. The planet shader must separate them: the sun gets a bloom halo, the moon gets a lit and shadowed
side.

## 3. Recommended direction

**A, lived-in explorer, with B's restraint in the cockpit.**
- A is the only direction that says "this is Rain's home", which is the point of a resting space. It also
  carries the hideout the user wants later: wood, fabric and plants lead straight into a hydroponics bay
  and a workbench.
- It uses the game's palette (sage, clay, cream, slate) the most directly. That ties the ship to the
  Showhome map, whose houses are sage and clay.
- B reads best behind a UI overlay, because it is calm and bright with little clutter. Keep its calm
  composition in the cockpit: fewer props in the left third, where the menu sits.
- C reads the most like generic industrial sci-fi. It is the furthest from the game's identity and the
  closest to familiar franchise looks.

This choice is provisional until the lounge, the bays and the range exist for all three directions.

## 4. Prompts and settings

**Model and settings (all images):**
- Krea2 Turbo text-to-image through ComfyUI at `http://127.0.0.1:8188`, with **no LoRAs**.
- Models: `krea2_turbo_fp8_scaled` (UNet), `qwen3vl_4b_fp8_scaled` (CLIP type `krea2`), `qwen_image_vae`.
- Sampling: KSampler with 8 steps, cfg 1.0, euler / simple, and ConditioningZeroOut as the negative. This is
  the same graph as `tools/comfy_gen.py`.
- Size 1536 × 864 (planet-on-black references: 1024 × 1024).
- Seeds **11** and **12** for every job.
- About 15–35 s per image.

**How a prompt is built:** room text + direction line + style suffix. The full text is in `_src/jobs.py`,
and `_src/generated_log.jsonl` has it word for word. The parts:

- **Style suffix** (from the Showhome and extraction concepts): "Stylized 3D game environment concept art in
  the style of a modern hero shooter: clean planar hard-surface shapes, generous bevels, chunky readable
  silhouettes, painted slightly flat materials, soft colour gradients, minimal grime, grounded near-future
  design, not cyberpunk, no neon. No people, no text, no letters, no logos."
- **Direction lines:**
  - A: "warm honey-toned wood panels and woven fabric in sage green and clay terracotta over slate-grey
    painted metal frames, cream ceiling panels, … potted plants and hanging greenery, soft warm lamp light,
    cosy and well cared for."
  - B: "smooth cream and warm white rounded panels, soft indirect cove lighting, pale sage upholstery,
    slate-grey floor, a few small soft violet accent lights used sparingly, calm, airy and minimal, gently
    curved walls."
  - C: "heavy industrial slate-grey steel with chunky ribs and bolted plates, safety-orange painted frames
    and handrails, cream utility panels, grated metal floors, clear bright work lighting, … clean and well
    maintained, not dirty."
- **Cockpit (v1, used for the six images):** "Interior of a small starship cockpit, viewed from behind and
  slightly above an empty pilot seat. A wide wrap-around panoramic canopy window … Outside in space: a huge
  Earth-like planet with blue oceans, green and tan continents and white cloud swirls; three moons … two
  suns, a large warm white sun and a smaller orange sun … The left third of the view is calm open space."
- **Cockpit v2 (not run yet):** it replaces the planet with "a huge lush ocean world, Earth-like but clearly
  alien: deep blue oceans, one long hook-shaped green-and-tan supercontinent curving across it and scattered
  chains of small islands, white cloud swirls, a glowing blue atmosphere rim, no recognisable Earth
  continents". The planet-on-black reference and the sky view use the same wording.

## 5. Still to generate

The prompts are all ready in `_src/jobs.py`. Each batch holds the GPU flag for 12 images:

```
python art/briefs/ship_hub/_src/gpu_run.py b2 A_cockpit_v2 B_cockpit_v2 C_cockpit_v2 A_lounge_v2 B_lounge_v2 C_lounge_v2
python art/briefs/ship_hub/_src/gpu_run.py b3 A_workbench B_workbench C_workbench A_hydro B_hydro C_hydro
python art/briefs/ship_hub/_src/gpu_run.py b4 A_range B_range C_range A_exterior B_exterior C_exterior
python art/briefs/ship_hub/_src/gpu_run.py b5 P_sky P_planet_earthlike P_moon_ocean P_moon_ice P_moon_desert P_twin_suns
python art/briefs/ship_hub/_src/gpu_run.py b6 X_drop_launch
```

Then list the picks in a picks JSON (`_src/make_sheets.py` describes the format) and rebuild the sheets:
`python art/briefs/ship_hub/_src/make_sheets.py <raw_dir> art/briefs/ship_hub picks.json`.

| Set | Jobs | Notes |
|---|---|---|
| Lounge and rest | `{A,B,C}_lounge_v2` | Sofa bench and table, galley counter, bunk alcove, porthole onto the planet. |
| Hideout bays | `{A,B,C}_workbench`, `{A,B,C}_hydro` | An empty workbench bay ("ready to be furnished later") and a hydroponics bay. |
| Cargo-hold range | `{A,B,C}_range` | Counter, painted lanes, targets at different distances, crates, closed ramp. |
| Planet set | `P_sky`, `P_planet_earthlike`, `P_moon_ocean`, `P_moon_ice`, `P_moon_desert`, `P_twin_suns` | One sky view with every body, plus clean "planet on black" references (lit from the upper left) for the planet shader. |
| Ship exterior | `{A,B,C}_exterior`, `X_drop_launch` | A: a stout rounded hull, a bubble canopy, a greenhouse dome and a ring engine. B: a flat lens or "river stone" hull with a slit canopy. C: a truck-cab hauler with a slung cargo module and four engine pods. Plus the drop-pod launch shot. |

## 6. Open questions for the user

1. **Direction:** A (recommended), B, C, or a mix (for example, A's materials with B's calm cockpit)?
2. **The range in a 10 m hold:**
   - Option 1: the hold has short lanes (5–8 m), and the ramp opens behind a shield membrane onto drone
     targets out in space at 25 / 50 / 100 m.
   - Option 2: the full existing range (the Yard) stays as its own "place", for example on a moon.
3. **Which body holds which mode?** The proposal: extraction on the big planet (the countryside map reads as
   Earth-like), TDM / FFA on Showhome on the ocean moon (a young colony suburb), and the ice and desert moons
   kept for new maps. Also: names for the planet and the moons.
4. **Twin suns:** one big white sun with a small orange companion (proposed), or two similar suns?
5. **Main menu start:** Rain seated in the pilot seat with the camera behind her (proposed), or standing in
   the ship?
6. **Party members in your ship:** while friends sit in your lobby, should their Rains appear in the
   co-pilot seat or the lounge?
7. **Drop-pod launch at match start:** OK to use a 3–4 s exterior shot to hide the map load?
8. **ComfyUI needs a restart** (by the user or the local session) before the remaining ~52 images can be
   made: `./venv/Scripts/python.exe main.py --listen 127.0.0.1 --port 8188` from the StabilityMatrix ComfyUI
   folder. Note that `val_etf.exe` was running at 04:30, so the game and Krea2 (about 12.5 GB staged) may be
   competing for the 16 GB of VRAM.
