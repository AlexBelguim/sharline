"""Make the builder's decals and ground-paint brushes with the local Krea2 (no LoRA), into game/assets/decals/.

  python tools/make_decals.py [--only id,id] [--game F:/git/val etf/game]

Decals (oil stains, cracks, tyre marks, ...) are painted on a plain background and cut out by their distance from
that colour. Ground brushes (gravel, mud, sand, ...) are textures with a soft, ragged round edge, so stamped paint blends. Writes <id>.png (RGBA, 512 px) and decals.ron (the catalog the builder reads). Takes the GPU flag
(scratchpad/slots/gpu_busy) while ComfyUI works. No text, logos or red crosses in any prompt.
"""
import argparse
import math
import os
import random
import sys
import time

sys.path.insert(0, os.path.dirname(__file__))
import comfy_gen as cg  # noqa: E402
from PIL import Image, ImageFilter  # noqa: E402

GPU_FLAG = r"C:/Users/alexw/AppData/Local/Temp/claude/F--git-val-etf/2097aa01-5216-40bf-b3f2-abfa2a86e2fa/scratchpad/slots/gpu_busy"
STYLE = ("hand-painted stylized game texture, Valorant-like painted look, soft painted detail, clean readable shapes, "
         "no text, no letters, no logo, no symbols")

# (id, name, kind, background, phys, default size m, prompt)
DECALS = [
    ("oil_stain", "OIL STAIN", "decal", "white", None, 1.6,
     "a single dark oil stain puddle with a slight rainbow sheen, irregular soft blotchy shape"),
    ("crack", "CRACKS", "decal", "white", None, 1.8,
     "a branching network of thin dark cracks in concrete, one cluster"),
    ("tyre_marks", "TYRE MARKS", "decal", "white", None, 3.0,
     "two parallel dark rubber tyre skid marks, straight, with tread pattern, fading at the ends"),
    ("mud_splash", "MUD SPLASH", "decal", "white", None, 1.4,
     "a brown wet mud splash with splatter droplets around it"),
    ("paint_drips", "PAINT DRIPS", "decal", "white", None, 1.0,
     "spilled pale yellow paint drips and a small spill puddle"),
    ("puddle", "PUDDLE", "decal", "white", None, 2.0,
     "a shallow rain water puddle, dark wet edge, glossy grey-blue reflection, irregular round shape"),
    ("leaves", "FALLEN LEAVES", "decal", "white", None, 1.6,
     "a loose scatter of fallen autumn leaves, orange, brown and yellow, seen from above"),
    ("road_line", "ROAD LINE", "decal", "black", None, 3.0,
     "a worn straight white painted road marking line, chipped edges, one stripe"),
    ("road_arrow", "ROAD ARROW", "decal", "black", None, 3.0,
     "a worn white painted straight-ahead road arrow marking, chipped paint"),
    ("rust_streak", "RUST STREAK", "decal", "white", None, 1.2,
     "orange-brown rust runoff streaks running down, vertical drips"),
    ("soot", "SOOT", "decal", "white", None, 1.6,
     "a solid filled black sooty scorch blotch, burnt patch, darkest in the middle, soft smoky edges"),
    ("moss", "MOSS PATCH", "decal", "white", None, 1.2,
     "a small patch of green moss growing in cracks, soft clumps"),
    # Ground paint brushes (seamless, soft round edge).
    ("g_gravel", "GRAVEL", "ground", None, "gravel", 3.0,
     "top-down texture of loose grey gravel, small rounded stones"),
    ("g_mud", "MUD", "ground", None, "dirt", 3.0,
     "top-down texture of wet brown construction site mud with tyre ruts"),
    ("g_sand", "SAND", "ground", None, "dirt", 3.0,
     "top-down texture of pale construction sand, slightly rippled"),
    ("g_soil", "GARDEN SOIL", "ground", None, "dirt", 3.0,
     "top-down texture of dark crumbly garden soil"),
    ("g_dirt", "PACKED DIRT", "ground", None, "dirt", 3.0,
     "top-down texture of dry packed light brown dirt with small pebbles"),
    ("g_asphalt", "ASPHALT PATCH", "ground", None, "asphalt", 3.0,
     "top-down texture of worn dark grey asphalt"),
    ("g_paving", "PAVING", "ground", None, "concrete", 3.0,
     "top-down texture of grey square concrete paving slabs with thin joints"),
    ("g_lawn", "LAWN", "ground", None, "grass", 3.0,
     "top-down texture of short trimmed green lawn grass"),
    ("g_weeds", "VERGE WEEDS", "ground", None, "grass", 3.0,
     "top-down texture of rough verge grass with weeds and small yellow flowers"),
    ("g_leaves", "LEAF LITTER", "ground", None, "grass", 3.0,
     "top-down texture of forest floor leaf litter, brown leaves and twigs"),
]


def cut_out(path, bg):
    """Alpha from the distance to the plain background colour, softened and trimmed at the border."""
    im = Image.open(path).convert("RGB")
    w, h = im.size
    px = im.load()
    # The background as painted (never quite pure white or black): the median of the border pixels.
    border = [px[x, y] for x in range(0, w, 8) for y in (0, 1, h - 2, h - 1)] + [
        px[x, y] for y in range(0, h, 8) for x in (0, 1, w - 2, w - 1)
    ]
    ref = tuple(sorted(c[k] for c in border)[len(border) // 2] for k in range(3))
    alpha = Image.new("L", im.size)
    ap = alpha.load()
    for y in range(h):
        for x in range(w):
            r, g, b = px[x, y]
            d = math.sqrt((r - ref[0]) ** 2 + (g - ref[1]) ** 2 + (b - ref[2]) ** 2) / 441.7
            a = max(0.0, min(1.0, (d - 0.08) * 2.8))
            # Fade out near the image border, so nothing ends in a hard edge.
            edge = min(x, y, w - 1 - x, h - 1 - y) / (w * 0.08)
            ap[x, y] = int(255 * a * max(0.0, min(1.0, edge)))
    alpha = alpha.filter(ImageFilter.GaussianBlur(1.2))
    out = im.convert("RGBA")
    out.putalpha(alpha)
    return out


def soft_round(path, seed):
    """A seamless texture with a soft, slightly ragged round edge: one stamp of ground paint."""
    im = Image.open(path).convert("RGBA")
    w, h = im.size
    rng = random.Random(seed)
    lobes = [(rng.uniform(0, 2 * math.pi), rng.uniform(0.04, 0.09), rng.randint(3, 7)) for _ in range(3)]
    alpha = Image.new("L", im.size)
    ap = alpha.load()
    for y in range(h):
        for x in range(w):
            dx, dy = (x - w / 2) / (w / 2), (y - h / 2) / (h / 2)
            r = math.hypot(dx, dy)
            ang = math.atan2(dy, dx)
            edge = 0.86 + sum(a * math.sin(n * ang + p) for p, a, n in lobes)
            t = (edge - r) / 0.28
            ap[x, y] = int(255 * max(0.0, min(1.0, t)))
    alpha = alpha.filter(ImageFilter.GaussianBlur(2))
    im.putalpha(alpha)
    return im


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default="")
    ap.add_argument("--game", default=r"F:/git/val etf/game")
    ap.add_argument("--recut", action="store_true", help="only cut the raw images again (no GPU)")
    a = ap.parse_args()
    only = set(filter(None, a.only.split(",")))
    out_dir = os.path.join(a.game, "assets", "decals")
    raw_dir = os.path.join(out_dir, "_raw")
    os.makedirs(raw_dir, exist_ok=True)
    while not a.recut and os.path.exists(GPU_FLAG):
        print("waiting for the GPU flag", flush=True)
        time.sleep(15)
    if not a.recut:
        open(GPU_FLAG, "w").write("make_decals")
    try:
        for i, (did, name, kind, bg, phys, size, prompt) in enumerate(DECALS):
            if only and did not in only:
                continue
            raw = os.path.join(raw_dir, did + ".png")
            if a.recut:
                if not os.path.exists(raw):
                    continue
                img = cut_out(raw, bg) if kind == "decal" else soft_round(raw, i)
            elif kind == "decal":
                full = (f"{prompt}, top-down orthographic view, isolated on a plain pure {bg} background, centered, "
                        f"the whole shape inside the frame with an empty margin, {STYLE}")
                cg.generate(full, raw, 1024, 1024, seed=11 + i, steps=8)
                img = cut_out(raw, bg)
            else:
                # A round stamp needs no seamless tiling (mirror tiling makes a kaleidoscope pattern).
                cg.generate(f"{prompt}, even flat lighting, filling the whole frame, {STYLE}", raw, 1024, 1024, seed=11 + i, steps=8)
                img = soft_round(raw, i)
            img.resize((512, 512), Image.LANCZOS).save(os.path.join(out_dir, did + ".png"))
            print(f"decal {did}", flush=True)
    finally:
        if not a.recut and os.path.exists(GPU_FLAG):
            os.remove(GPU_FLAG)
    # The catalog the builder reads.
    lines = ["// The builder's decals and ground-paint brushes (tools/make_decals.py). kind: decal or ground; phys:",
             "// the ground material a brush stands for (map_materials); size_m: the default width.", "(", "    decals: ["]
    for did, name, kind, bg, phys, size, prompt in DECALS:
        if os.path.exists(os.path.join(out_dir, did + ".png")):
            p = f'Some("{phys}")' if phys else "None"
            lines.append(f'        (id: "{did}", name: "{name}", kind: "{kind}", phys: {p}, size_m: {size}),')
    lines += ["    ],", ")", ""]
    open(os.path.join(out_dir, "decals.ron"), "w", encoding="utf-8", newline="\n").write("\n".join(lines))
    print("catalog written", flush=True)


if __name__ == "__main__":
    main()
