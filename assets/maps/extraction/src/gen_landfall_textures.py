"""Krea2 textures for Landfall Valley's finish (DIRECTION_LOG 40): paths, tracks, the riverbank's mud, stubble, and the
maize and reed cards, via tools/comfy_gen.py (Krea2 Turbo, no LoRA, 8 steps).

    python gen_landfall_textures.py [name ...]      (ComfyUI on 127.0.0.1:8188; existing sources are skipped)

Writes the raw generations to ../_work/landfall_src/<name>@<seed>.png (gitignored: the prompts and seeds rebuild them);
landfall_textures.py turns the picked ones into game textures (no mirror quilt: a minimum-error cut, as the fjord's).
Every one is generated plain; the word "tileable" is never in a prompt (Krea2 draws literal tiles).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import comfy_gen  # noqa: E402

OUT = os.path.join(HERE, "..", "_work", "landfall_src")
SURF = ("Stylized hand-painted video game texture, a flat ground surface seen straight from above, orthographic, even "
        "flat lighting with no shadows and no perspective, fills the whole frame edge to edge, clean painterly brush "
        "detail, saturated warm clean colours like a colourful cartoon hero shooter, crisp readable shapes, no objects, "
        "no text, no letters, no logos, no border.")
CARD = ("Stylized hand-painted video game foliage sprite, seen straight from the side at eye level, orthographic, even "
        "soft lighting, saturated clean colours like a colourful cartoon hero shooter, painterly brush detail, isolated "
        "on a plain pure white background, nothing else, no ground, no shadow, no text, no border.")

# name, prompt, (w, h), seeds
JOBS = [
    ("path_dirt", "A trodden earth footpath surface: packed warm ochre and light brown soil worn smooth by feet, small "
     "scattered pebbles, a few tiny cracks, faint tyre-free trodden texture, little dry grass bits at random, gentle "
     "light and dark patches. " + SURF, (1024, 1024), [401, 402, 403]),
    ("track_lane", "A straight farm field track running vertically from the top edge to the bottom edge of the image, "
     "seen straight from above: two parallel worn ochre dirt wheel ruts with a strip of bright green grass and clover "
     "between them, and bright green meadow grass on both outer sides, the ruts' edges soft and ragged where grass "
     "grows into them, a few pebbles and puddle-free dry earth. The track is straight and centered, its ruts parallel "
     "to the image sides. " + SURF, (1024, 1024), [411, 412, 413, 414]),
    ("gravel_track", "A crushed gravel farm track surface: small rounded and angular pale beige, warm grey and light "
     "ochre stones packed into light earth, a few slightly bigger stones, gentle variation, clean and bright. " + SURF,
     (1024, 1024), [421, 422, 423]),
    ("bank_mud", "Wet riverbank mud at the water's edge: smooth dark olive-brown silt with small rounded pebbles, a few "
     "glossy wet patches and little ripples of dried silt, tiny green weed sprigs, rich saturated earthy colours. "
     + SURF, (1024, 1024), [431, 432, 433]),
    ("stubble", "A harvested wheat field seen straight from above: short golden straw stubble standing in neat parallel "
     "rows running vertically, loose bright yellow straw lying between the rows, a little light soil showing, warm "
     "sunny golden colours. " + SURF, (1024, 1024), [441, 442, 443]),
    ("maize_card", "A long straight row of tall green maize corn plants, side by side filling the whole width of the "
     "image from the left edge to the right edge, tall stalks with long arching broad green leaves, pale golden tassels "
     "at the tops and a few green corn cobs with silk, lush saturated greens with yellow-green highlights, the stalks' "
     "feet at the bottom edge. " + CARD, (1536, 768), [451, 452, 453]),
    ("reeds_card", "A dense clump of tall river reeds and bulrushes, straight slender green and yellow-green reed "
     "stems and long thin blades, several brown cattail seed heads, a few drooping leaves, filling the whole width of "
     "the image, the stems' feet at the bottom edge. " + CARD, (1536, 768), [461, 462, 463]),
]


def main():
    only = set(sys.argv[1:])
    os.makedirs(OUT, exist_ok=True)
    for name, prompt, (w, h), seeds in JOBS:
        if only and name not in only:
            continue
        for seed in seeds:
            out = os.path.join(OUT, f"{name}@{seed}.png")
            if os.path.exists(out):
                continue
            comfy_gen.generate(prompt, out, w, h, seed, 8)
            print("wrote", out, flush=True)


if __name__ == "__main__":
    main()
