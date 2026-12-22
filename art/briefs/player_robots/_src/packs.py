"""Concept pictures of the packs that plug into the port on every frame's back, edited from the frames' own back renders (ComfyUI
must be running): python packs.py [KEY:SEED ...]   Writes ../painted/pack_<key>_s<seed>.png"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../../../../tools"))
from comfy_gen import generate  # noqa: E402

KEEP = "Keep this exact robot, its pose, its colors, the camera angle from behind and the plain grey studio. "
ON = "Cover the round port on its upper back with "
END = (" It is mounted straight onto the port on the back, centered between the shoulder blades, with no shoulder straps. Crisp "
       "hard-surface game model render, detailed bolts, seams and scratched paint. Original design, no text, no watermark.")
MODULE = "a data storage module: a hard-shell armored case with cut corners, {} It has a thick steel lock ring at its base,"
JOBS = {
    "field": ("a1port", ON + "a medium olive green canvas field pack strapped into a visible dark steel tube frame: the steel frame runs around "
              "the whole pack with corner guards and orange latches, a bedroll is clamped on top, the canvas has side pouches and brown "
              "leather buckles. The bare white shoulders are uncovered."),
    "module": ("a1port", ON + MODULE.format("olive green painted metal with a dark steel frame.") + " three glowing teal memory cells in a "
               "vertical window down the middle, cooling fins on both sides and a carry handle on top."),
    "module_l": ("a1port", ON + MODULE.format("large and tall, olive green painted metal with a dark steel frame.") + " two columns of glowing "
                 "teal memory cylinders behind a cage, cooling fins, orange release levers and a carry handle on top."),
    "slim": ("r6", ON + MODULE.format("small, flat and light, deep teal painted metal with a graphite frame.") + " one glowing teal memory cell "
             "in a round window and a small carry handle."),
    "hauler": ("c3", ON + "a big square olive green cargo pack: a steel tube frame holding a hard green crate below and a rolled green canvas bag "
               "on top, with cargo webbing, brown leather straps and orange latches."),
    "jet": ("c3", ON + "a compact heavy-duty jetpack: a central dark steel body with an orange cover plate and two short fat thruster nozzles "
            "pointing down on either side, fuel lines, heat-stained steel nozzle rims and small steering fins."),
}

if __name__ == "__main__":
    for a in sys.argv[1:] or [f"{k}:7" for k in JOBS]:
        key, _, seed = a.partition(":")
        ref, prompt = JOBS[key]
        out = os.path.join(HERE, f"../painted/pack_{key}_s{seed or 7}.png")
        generate(KEEP + prompt + END, out, 1024, 1280, int(seed or 7), steps=10, refs=[os.path.join(HERE, f"../models/{ref}_back34.png")])
        print(out, flush=True)
