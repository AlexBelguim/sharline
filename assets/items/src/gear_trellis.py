"""TRELLIS.2 meshes for the rigs and bags from their picked Krea2 references (DIRECTION_LOG 41: soft gear only).

  python assets/items/src/gear_trellis.py --work <dir> [--only bag_satchel] [--upsample 1024]

For every assets/items/gear/inputs/PICK_<id>.png it runs tools/trellis_gen.py (seed 42, 400k faces, 2048 texture)
into <work>/<id>_full.glb; build_gear.py then turns that into the small game model. Take the shared gpu_busy flag
first; one TRELLIS job at a time. The picks (2026-10-14): rig_sling s11, rig_patrol s11, rig_assault s11,
bag_satchel s23, bag_daypack s11, bag_field s11, bag_hauler s23 (gear_inputs.py seeds). The first field pack (s23)
baked with dark blotches (the rebake met its inside through its standing-off straps); s11 bakes clean.
"""
import argparse
import glob
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
INPUTS = os.path.join(ROOT, "assets", "items", "gear", "inputs")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", required=True)
    ap.add_argument("--only", default="")
    ap.add_argument("--upsample", default="")
    ap.add_argument("--faces", default="400000")
    a = ap.parse_args()
    only = set(filter(None, a.only.split(",")))
    os.makedirs(a.work, exist_ok=True)
    for pick in sorted(glob.glob(os.path.join(INPUTS, "PICK_*.png"))):
        gid = os.path.basename(pick)[5:-4]
        if only and gid not in only:
            continue
        out = os.path.join(a.work, f"{gid}_full.glb")
        cmd = [sys.executable, os.path.join(ROOT, "tools", "trellis_gen.py"), "--image", pick, "--out", out,
               "--seed", "42", "--faces", a.faces, "--tex", "2048"]
        if a.upsample:
            cmd += ["--upsample", a.upsample]
        t0 = time.time()
        r = subprocess.run(cmd)
        print(f"{gid}: exit {r.returncode} in {time.time() - t0:.0f} s -> {out}", flush=True)


if __name__ == "__main__":
    main()
