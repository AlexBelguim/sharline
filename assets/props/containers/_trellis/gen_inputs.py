"""Krea2 input images for the TRELLIS-based soft bags (backpack, duffel_bag), 2026-10-11 prop rebuild.

  python assets/props/containers/_trellis/gen_inputs.py --out-dir <work>/inputs [--only backpack] [--seeds 11,23]

Krea2 Turbo, no LoRA, 1024 x 1024, 8 steps, the trellis2 test's style suffix (assets/props/_tests/trellis2). Both bags
are asked for CLOSED: build_<id>.py cuts the lid / top panel off the TRELLIS mesh and hinges it as OPEN_LID_Flap, so
the game can show the decor (closed), lootable (half open) and searched (open) poses from one mesh.
Civilian colour language (03_LOOT_CONTAINERS: muted, worn) and DIRECTION_LOG 19 (abandoned: dusty, faded).
Take the shared gpu_busy flag around this script. Writes <id>_s<seed>.png and _prompts.json.
"""
import argparse
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import comfy_gen as cg  # noqa: E402

STYLE = ("stylized 3D game prop render, single isolated object centered, three-quarter view from slightly above, the "
         "whole object fully in frame with empty margin around it, plain flat light grey studio background, soft even "
         "diffuse lighting, shadowless, hand-painted stylized texture, chunky simplified readable shapes, soft bevelled "
         "edges, clean color blocks, Valorant and Fortnite prop style, clean game asset")
SUBJECTS = {
    "backpack": "a civilian top-loading hiking backpack standing upright on its base, seen from the front three-quarter "
                "view, a plump rounded body of faded olive green canvas, a separate domed top lid flap in sand beige "
                "canvas closed over the top and fastened by two short dark straps with buckles, a large zipped front "
                "pocket, a sand beige bottom panel, a grab loop on top, slightly dusty and worn, soft slouched fabric, "
                "no logos, no text.",
    "duffel_bag": "a civilian travel duffel bag lying on the ground, a soft barrel shape twice as long as it is tall, "
                  "seen from the front three-quarter view, faded muted navy blue canvas body, sand beige round end "
                  "panels, a zipped top panel, two short sand beige carry handles stitched to the long sides, a chunky "
                  "zipper pull, no shoulder strap, slightly slouched and dusty, no logos, no text.",
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default="")
    ap.add_argument("--seeds", default="11,23")
    ap.add_argument("--out-dir", required=True)
    a = ap.parse_args()
    only = set(filter(None, a.only.split(",")))
    os.makedirs(a.out_dir, exist_ok=True)
    log_path = os.path.join(a.out_dir, "_prompts.json")
    log = json.load(open(log_path)) if os.path.exists(log_path) else {}
    for pid, subject in SUBJECTS.items():
        if only and pid not in only:
            continue
        for seed in [int(s) for s in a.seeds.split(",")]:
            name = f"{pid}_s{seed}"
            out = os.path.join(a.out_dir, name + ".png")
            prompt = subject + " " + STYLE
            t0 = time.time()
            cg.generate(prompt, out, 1024, 1024, seed, 8)
            log[name] = {"prompt": prompt, "seed": seed, "secs": round(time.time() - t0, 1),
                         "model": "krea2_turbo_fp8_scaled, no LoRA, 8 steps, cfg 1"}
            json.dump(log, open(log_path, "w"), indent=1)
            print("wrote", out, flush=True)


if __name__ == "__main__":
    main()
