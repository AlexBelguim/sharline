"""Krea2 reference images for the self-storage stand-in camper van (2026-10-11, TRELLIS placeholder like the vehicle set).

  python assets/props/rebuilds/_trellis/gen_camper.py --out-dir <dir> [--seeds 11,23,37,51]

Uses the vehicle set's recipe (assets/props/vehicles/_trellis/gen_inputs.py: STYLE, EV, TOY, DARK): an original
near-future electric camper van, clean and stylized (no grime in the reference; wear comes later in the game). Writes
<out-dir>/camper_van_s<seed>.png and <out-dir>/_prompts.json. The pick is copied to inputs/PICK_camper_van_s<seed>.png.
Take the shared gpu_busy flag around this script.

The whole camper_van run (2026-10-11), from the repo root, $WORK outside the repo:
  1. python assets/props/rebuilds/_trellis/gen_camper.py --out-dir $WORK          (pick: s23; sheet in
     art/props_audit/vehicles/camper_van_refs.jpg: s11 and s51 carry an emblem on the nose)
  2. python tools/trellis_gen.py --image assets/props/rebuilds/_trellis/inputs/PICK_camper_van_s23.png \
       --out $WORK/camper_full.glb --seed 42 --faces 700000 --tex 4096 --upsample 1536   (the game was not running)
  3. BAKE_RES=4096 VEH_CPU_BAKE=1 VEH_WORK=$WORK/work VEH_TAGS=self_storage,extraction VEH_NOTE=... \
       blender -b --factory-startup -P assets/props/vehicles/_trellis/process_vehicle.py -- \
       camper_van $WORK/camper_full.glb 0 z3.1 13000 --catalog --collision=car --belt-zone=0.02,0.08
     Fitted to a 3.1 m height (a 5.4 m length made it 3.66 m tall and 2.76 m wide): 2.34 x 4.58 x 3.10 m.
     Stats: stats/camper_van_stats.json.
  4. python assets/maps/showhome_v3/deploy_props.py --ids camper_van
"""
import argparse
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
sys.path.insert(0, os.path.join(ROOT, "assets", "props", "vehicles", "_trellis"))
import comfy_gen as cg  # noqa: E402
from gen_inputs import DARK, EV, STYLE, TOY  # noqa: E402

SUBJECT = (TOY + "a near-future camper van motorhome of original design with a short sloped nose and a tall boxy "
           "living body with a high flat roof, two small square side windows, a roof rack carrying a rolled-up "
           "awning along one side, a short ladder on the back corner, " + EV + ", " + DARK + ", a cream body with a "
           "sage green lower half and one thin clay-orange stripe between them, seen from a high front three-quarter "
           "angle above so the roof and the whole length are visible.")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--seeds", default="11,23,37,51")
    ap.add_argument("--out-dir", required=True)
    a = ap.parse_args()
    os.makedirs(a.out_dir, exist_ok=True)
    log_path = os.path.join(a.out_dir, "_prompts.json")
    log = json.load(open(log_path)) if os.path.exists(log_path) else {}
    prompt = SUBJECT + " " + STYLE
    for seed in [int(s) for s in a.seeds.split(",")]:
        name = f"camper_van_s{seed}"
        out = os.path.join(a.out_dir, name + ".png")
        t0 = time.time()
        cg.generate(prompt, out, 1024, 1024, seed, 8)
        log[name] = {"prompt": prompt, "seed": seed, "secs": round(time.time() - t0, 1),
                     "model": "krea2_turbo_fp8_scaled, no LoRA, 8 steps, cfg 1"}
        json.dump(log, open(log_path, "w"), indent=1)
        print("wrote", out, flush=True)


if __name__ == "__main__":
    main()
