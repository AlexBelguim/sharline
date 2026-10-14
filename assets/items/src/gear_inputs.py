"""Krea2 reference images for the rigs and bags (DIRECTION_LOG 41: soft gear may use TRELLIS).

  python assets/items/src/gear_inputs.py --out-dir <work>/gear_inputs [--only rig_sling] [--seeds 11,23]

Krea2 Turbo, no LoRA, 1024 x 1024, 8 steps (tools/comfy_gen.py). Clean, stylized, flat-painted references: TRELLIS is
only as good as its picture. Rigs lie flat on their backs (how they lie on the ground); bags stand upright.
Each rig and bag has its own colour so the grid tells them apart at a glance. Take the shared gpu_busy flag first.
Writes <id>_s<seed>.png and _prompts.json; the picks are copied to assets/items/gear/inputs/PICK_<id>.png.
"""
import argparse
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import comfy_gen as cg  # noqa: E402

STYLE = ("stylized 3D game asset render, a single isolated object centered, the whole object fully in frame with wide "
         "empty margin around it, plain flat light grey studio background, soft even diffuse lighting, shadowless, "
         "flat painted colors, clean color blocks, chunky simplified readable shapes, soft rounded bevelled edges, "
         "neat stitching lines, near-future tactical gear, Valorant and Overwatch prop style, clean game asset, no "
         "logos, no text, no people")
SUBJECTS = {
    "rig_sling": "a minimal tactical chest rig lying flat on its back on the floor, seen from above at a front "
                 "three-quarter angle: one wide sand beige fabric panel with three tall rifle magazine pouches side by "
                 "side across its front, teal fabric trim along the edges, one teal webbing sling strap looped from "
                 "corner to corner, two small dark buckles on the sides.",
    "rig_patrol": "a tactical chest rig vest lying flat on its back on the floor, seen from above at a front "
                  "three-quarter angle: an olive green front panel with four rifle magazine pouches in a row, two "
                  "small rounded utility pouches above them, padded sand beige shoulder straps folded back, a bone "
                  "white plastic buckle at each side.",
    "rig_assault": "a heavy tactical assault vest lying flat on its back on the floor, seen from above at a front "
                   "three-quarter angle: a dark charcoal grey padded front panel with six magazine pouches in two "
                   "rows, a wide flat admin pouch on top, bright orange pull tabs on every pouch, wide padded shoulder "
                   "straps and a thick padded waist belt.",
    "bag_satchel": "a small tactical shoulder satchel standing upright on its base, front three-quarter view: a boxy "
                   "sand beige canvas body, a big front flap closed by two teal buckled straps, a small zipped side "
                   "pocket, a short carry handle on top and the shoulder strap folded flat on the back.",
    "bag_daypack": "a compact daypack backpack standing upright on its base, front three-quarter view: a rounded "
                   "deep navy blue body, a curved teal zipper line around the top, a charcoal grey front pocket, two "
                   "short teal compression straps, a grab loop on top, the padded shoulder straps hidden at the back.",
    "bag_field": "a medium military field backpack standing upright on its base, front three-quarter view: an olive "
                 "green body with a domed top lid flap, a front pouch with two sand beige buckled straps, two plump "
                 "side pouches, rows of webbing loops, sturdy and simple.",
    "bag_hauler": "a large expedition frame backpack standing upright on its base, front three-quarter view: a tall "
                  "dark charcoal grey body, a bright orange top lid, a rolled orange sleeping mat strapped across the "
                  "bottom, two big zipped side pockets, compression straps in orange, a dark grey frame rail visible "
                  "at the back edge.",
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
    for gid, subject in SUBJECTS.items():
        if only and gid not in only:
            continue
        for seed in [int(s) for s in a.seeds.split(",")]:
            name = f"{gid}_s{seed}"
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
