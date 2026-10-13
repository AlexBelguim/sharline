"""Downsample the supersampled icon renders into the game's icons. Plain Python 3 with numpy and Pillow.

  python assets/items/src/post_icons.py <jobs.json>

For every icon job (registry.py) it reads the raw render (`out`), downsamples it to `final_w` x `final_h` in
premultiplied alpha (so edges get no dark fringe), and writes `final` (game/assets/ui/items/...).
"""
import json
import os
import sys

import numpy as np
from PIL import Image


def downsample(src, w, h):
    im = np.asarray(Image.open(src).convert("RGBA"), np.float32) / 255.0
    a = im[..., 3:4]
    pre = np.concatenate([im[..., :3] * a, a], axis=-1)
    small = Image.fromarray((pre * 255 + 0.5).astype(np.uint8), "RGBA")
    # Pillow treats the channels independently; premultiplied in, so resampling never bleeds black into edges.
    small = np.asarray(small.resize((w, h), Image.LANCZOS), np.float32) / 255.0
    a2 = small[..., 3:4]
    rgb = np.where(a2 > 1e-4, small[..., :3] / np.maximum(a2, 1e-4), 0.0)
    out = np.concatenate([np.clip(rgb, 0, 1), np.clip(a2, 0, 1)], axis=-1)
    return Image.fromarray((out * 255 + 0.5).astype(np.uint8), "RGBA")


def main():
    jobs = json.load(open(sys.argv[1], encoding="utf-8"))["jobs"]
    n = 0
    for j in jobs:
        if not j.get("final"):
            continue
        if not os.path.isfile(j["out"]):
            print("missing render", j["out"])
            continue
        os.makedirs(os.path.dirname(j["final"]), exist_ok=True)
        downsample(j["out"], j["final_w"], j["final_h"]).save(j["final"], optimize=True)
        n += 1
    print(f"wrote {n} icons")


if __name__ == "__main__":
    main()
