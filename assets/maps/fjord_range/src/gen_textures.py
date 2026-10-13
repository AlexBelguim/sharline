"""Krea2 textures for the fjord range kit (design/maps/range/FJORD_RANGE.md section 6.2), via tools/comfy_gen.py.

Run:  python gen_textures.py [name ...]      (ComfyUI on 127.0.0.1:8188; existing sources are skipped)
Writes the raw generations to ../_work/textures_src/<name>.png (gitignored: prompts and seeds rebuild them); process_textures.py makes the game's albedo and normal maps.
Text-to-image, no LoRA; tiling textures use the wrapper's --tileable (mirror quilt), never the word in the prompt.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import comfy_gen  # noqa: E402

OUT = os.path.join(HERE, "..", "_work", "textures_src")
SURF = ("Stylized hand-painted video game texture, a flat surface seen straight from above, orthographic, even flat "
        "lighting with no shadows and no perspective, clean painterly brush detail, saturated clean colours, crisp "
        "readable shapes, no objects, no text, no letters, no logos.")

# name, prompt, (w, h), seed, tiling
JOBS = [
    ("fj_snow_packed", "Packed wind-blown snow ground: smooth bright blue-white snow with very soft shallow ripples and "
     "faint cool blue hollows, a few tiny ice glints. " + SURF, (1024, 1024), 301, True),
    ("fj_snow_drift", "Soft deep snow surface: gentle broad wind-smoothed undulations, bright white with pale cool "
     "blue-grey shading in the shallow hollows, calm and subtle. " + SURF, (1024, 1024), 322, True),
    ("fj_granite", "Dark blue-grey granite rock face with chunky angular fractures and facets, small white snow "
     "ledges caught in the cracks, cool highlights on the facet edges. " + SURF, (1024, 1024), 303, True),
    ("fj_ice", "Frozen sea ice: translucent teal and cyan ice with white crack lines, pale frost patches and soft "
     "bubbles. " + SURF, (1024, 1024), 304, True),
    ("fj_gravel", "Frozen dark slate gravel and grit with white frost and a few specks of snow between the stones. "
     + SURF, (1024, 1024), 305, True),
    ("fj_panel_cream", "Clean cream-white composite wall cladding: large rectangular panels with thin dark seams and "
     "small rivets, very soft wear, near-future facility. " + SURF, (1024, 1024), 306, True),
    ("fj_metal_graphite", "Dark graphite powder-coated metal with soft worn lighter edges and a fine brushed grain. "
     + SURF, (1024, 1024), 307, True),
    ("fj_deck", "Dark grey anti-slip composite floor plates with a fine raised diamond tread pattern and thin seams. "
     + SURF, (1024, 1024), 308, True),
    ("fj_concrete", "Cool pale grey cast concrete with soft mottling, faint form lines and small round tie holes. "
     + SURF, (1024, 1024), 309, True),
    ("fj_tunnel_ribbed", "Dark steel tunnel lining: vertical ribbed panels with bolted seams and a faint blue sheen. "
     + SURF, (1024, 1024), 310, True),
    ("fj_rubber", "Teal rubber safety flooring with a fine pebbled surface and thin darker seams. " + SURF,
     (1024, 1024), 311, True),
    ("fj_slate_floor", "Dark slate-blue smooth floor tiles in a square grid with thin pale grout lines. " + SURF,
     (1024, 1024), 312, True),
    ("fj_target_steel", "Bone-white painted steel plate with chipped paint showing dark metal, a few dents. " + SURF,
     (1024, 1024), 313, True),
    ("fj_mountains", "A long wide panoramic band of jagged snowy mountains across a fjord at polar night: dark "
     "blue-grey rock, moonlit pale blue snow fields and glaciers, deep navy night sky above the peaks fading to near "
     "black, soft mist at the foot. Stylized hand-painted video game background matte painting, horizontal strip, no "
     "moon, no planet, no aurora, no buildings, no text.", (2048, 512), 314, False),
    ("fj_sky", "Full spherical equirectangular panorama of only a clear polar night sky, horizontal 2 to 1 panorama: "
     "a smooth deep navy blue sky, darker toward the top, scattered with many small crisp stars of different sizes, "
     "a faint soft straight band of the milky way crossing diagonally, and near the bottom edge a low soft warm amber "
     "and teal twilight glow along part of the horizon. Stylized painted video game sky, calm and even. No rings, no "
     "circles, no spiral, no moon, no planet, no aurora, no clouds, no land, no mountains, no buildings, no text. The "
     "left and right ends continue the same sky.", (2048, 1024), 316, False),
]


def main(names):
    os.makedirs(OUT, exist_ok=True)
    for name, prompt, (w, h), seed, tiling in JOBS:
        if names and name not in names:
            continue
        out = os.path.join(OUT, name + ".png")
        if os.path.exists(out):
            print("exists", out)
            continue
        try:
            comfy_gen.generate(prompt, out, w, h, seed, 8, tileable=tiling)
        except Exception as e:  # keep going; the log says which failed
            print("FAILED", name, e)
    print("ALLDONE")


if __name__ == "__main__":
    main(sys.argv[1:])
