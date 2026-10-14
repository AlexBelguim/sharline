"""Krea2 reference images for the batch-17 TRELLIS placeholders (2026-10-11): the farm tractor and the touring caravan
of the extraction fill (DIRECTION_LOG 26). Same recipe as the vehicle set and the camper van (gen_camper.py): no
LoRA, 8 steps, the shared STYLE suffix, a chunky toy-like 2060s design, clean paint, no brands, logos or text.

  python assets/props/rebuilds/_trellis/gen_refs.py --out-dir <dir> [--only tractor,caravan] [--seeds 11,23,37,51]

Writes <out-dir>/<id>_s<seed>.png and <out-dir>/_prompts.json; picks are copied to inputs/PICK_<id>_s<seed>.png.
Take the shared gpu_busy flag around this script.

The batch-17 run (2026-10-11), from the repo root, $WORK outside the repo; sheets in art/props_audit/vehicles/:
  1. python assets/props/rebuilds/_trellis/gen_refs.py --out-dir $WORK          (picks: tractor s11, caravan s37)
  2. python tools/trellis_gen.py --image assets/props/rebuilds/_trellis/inputs/PICK_<pick>.png --out $WORK/<id>_full.glb \
       --seed 42 --faces 700000 --tex 4096 --upsample 1536                       (the game was not running)
  3. tractor: BAKE_RES=4096 VEH_CPU_BAKE=1 VEH_TAGS=farm,extraction VEH_HULLS=assets/props/rebuilds/_trellis/hulls/tractor.json \
       blender -b --factory-startup -P assets/props/vehicles/_trellis/process_vehicle.py -- \
       tractor $WORK/tractor_full.glb 0 z2.85 14000 --catalog                    (2.53 x 4.05 x 2.85 m)
     caravan: blender -b --factory-startup -P assets/props/rebuilds/_trellis/ground_fix.py -- \
       $WORK/caravan_full.glb $WORK/caravan_level.glb 0.53 0.83                  (level the underside on the main wheels)
       BAKE_RES=4096 VEH_CPU_BAKE=1 VEH_TAGS=camp,extraction VEH_NO_TYRE_SHIFT=1 VEH_HULLS=.../hulls/caravan.json \
       blender -b --factory-startup -P assets/props/rebuilds/_trellis/run_vehicle.py -- \
       caravan $WORK/caravan_level.glb 0 z2.6 13000 --catalog                    (2.38 x 5.28 x 2.60 m)
     Stats: stats/<id>_stats.json.
  4. python assets/maps/showhome_v3/deploy_props.py --ids tractor,caravan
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
from gen_inputs import STYLE, TOY  # noqa: E402

# The machine recipe (as the vehicle set's bulldozer): near-future, electric, original, clean flat paint.
MACHINE = ("a chunky stylized game vehicle, simplified toy-like shapes with big soft bevels like a hand-painted 3D game "
           "prop, a grounded near-future 2060s electric design of original design, smooth monolithic panels with "
           "generous chamfers and a few crisp panel lines, painted slightly flat matte colours, clean, no grime, no "
           "rust, no logos, no brand, no text, no number plate, not a present-day production model, not neon cyberpunk, "
           "not photoreal")
SUBJECTS = {
    "tractor": MACHINE + ", a compact electric farm tractor with two big rear wheels on chunky lugged tyres and two "
               "smaller front wheels, a short smooth battery bonnet with no grille and one slim light bar, a glazed "
               "four-post cab with a flat cream roof and dark tinted glass, wide rear mudguards, a rear drawbar hitch "
               "and three-point linkage, a sage green body with cream wheel hubs and a graphite chassis, seen from a "
               "high front three-quarter angle above so the cab, the wheels and the whole length are visible.",
    "caravan": TOY + "a near-future single-axle touring caravan trailer of original design, a smooth rounded boxy "
               "body with generous chamfers and a few crisp panel lines, a cream body with a sage green lower half and "
               "one thin clay-orange stripe between them, a wide dark tinted front window, small square dark side "
               "windows, a side entrance door with a step, a low roof vent, an A-frame drawbar at the front with a "
               "jockey wheel and a small gas-bottle box, two chunky wheels with simple light grey covers, painted "
               "slightly flat matte colours, clean, no grime, no logos, no text, no number plate, seen from a high front "
               "three-quarter angle above so the drawbar, the side and the whole length are visible.",
    # Landfall Valley's finish (DIRECTION_LOG 40): the highway's lorries and coach, the fields' machines
    "semi_truck": MACHINE + ", a long near-future electric articulated lorry: a flat-fronted cab-over tractor unit "
                  "with a wide dark windscreen and a slim light bar, a slate blue cab, coupled to a long tall box "
                  "semi-trailer in cream with one broad muted teal band along its side, the trailer on three rear "
                  "axles, chunky dark tyres with light grey hub covers, side skirts between the axles, seen from a "
                  "high front three-quarter angle above so the cab, the whole trailer and its full length are visible.",
    "coach": MACHINE + ", a near-future electric long-distance coach bus, a long smooth rounded box body with a big "
             "curved dark windscreen and a continuous band of dark tinted side windows, a cream upper body and a "
             "clay-orange lower skirt with a thin sage stripe, luggage bay doors along the lower side, two axles with "
             "chunky tyres and light grey hub covers, seen from a high front three-quarter angle above so the front, "
             "the side and the whole length are visible.",
    "tipping_trailer": TOY + "a farm tipping trailer of original design: a deep open steel box body with flared sides, "
                       "painted clay-orange with a graphite chassis, a tandem axle with two pairs of big chunky "
                       "lugged tyres on light grey hubs, an A-frame drawbar with a hitch eye and a small jack stand at "
                       "the front, a ladder on the front panel, empty, painted slightly flat matte colours, clean, no "
                       "grime, no logos, no text, seen from a high front three-quarter angle above so the drawbar, the "
                       "box and the whole length are visible.",
    "combine_harvester": MACHINE + ", a near-future electric combine harvester of original design: a big chunky body "
                         "on two huge front drive wheels and two small rear steering wheels, a glazed cab high at the "
                         "front, a wide low cutting header with a reel at the very front, a folded unloading auger "
                         "along the side, a grain tank on top, a sage green and cream body with graphite details, "
                         "seen from a high front three-quarter angle above so the header, the cab and the whole length "
                         "are visible.",
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default="")
    ap.add_argument("--seeds", default="11,23,37,51")
    ap.add_argument("--size", default="1024x1024")
    ap.add_argument("--out-dir", required=True)
    a = ap.parse_args()
    only = set(filter(None, a.only.split(",")))
    os.makedirs(a.out_dir, exist_ok=True)
    log_path = os.path.join(a.out_dir, "_prompts.json")
    log = json.load(open(log_path)) if os.path.exists(log_path) else {}
    w, h = (int(v) for v in a.size.split("x"))
    for pid, subject in SUBJECTS.items():
        if only and pid not in only:
            continue
        prompt = subject + " " + STYLE
        for seed in [int(s) for s in a.seeds.split(",")]:
            name = f"{pid}_s{seed}" + ("" if (w, h) == (1024, 1024) else f"_{w}x{h}")
            out = os.path.join(a.out_dir, name + ".png")
            t0 = time.time()
            cg.generate(prompt, out, w, h, seed, 8)
            log[name] = {"prompt": prompt, "seed": seed, "secs": round(time.time() - t0, 1),
                         "model": "krea2_turbo_fp8_scaled, no LoRA, 8 steps, cfg 1"}
            json.dump(log, open(log_path, "w"), indent=1)
            print("wrote", out, flush=True)


if __name__ == "__main__":
    main()
