"""Krea2 textures for the fjord range kit (design/maps/range/FJORD_RANGE.md section 6.2), via tools/comfy_gen.py.

Run:  python gen_textures.py [name ...]      (ComfyUI on 127.0.0.1:8188; existing sources are skipped)
Writes the raw generations to ../_work/textures_src/<name>.png (gitignored: prompts and seeds rebuild them);
process_textures.py makes the game's albedo and normal maps.

Phase 3 (DIRECTION_LOG 37, the art pass): the rock and the snow redone from scratch (painted stylized rock with
strata, cool blue-grey with lighter edges; soft clean snow with gentle blue shading, a little sparkle, no swirls or
blotches), the facility's cream and graphite, concrete, ice, a lit window interior and sandbag fabric. Every one is
generated plain (no mirror quilt, never the word "tileable"); process_textures.py makes them wrap by a minimum-error
cut across each axis. A few seeds per hero texture (`name@k`), the chosen one listed in PICK.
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
FLAT = ("Stylized hand-painted video game texture, a flat surface seen straight on, orthographic, even soft "
        "lighting, no cast shadows, no perspective, fills the whole frame edge to edge, no border, no frame, no "
        "objects, no text, no letters, no logos.")

# name, prompt, (w, h), seeds, tiling (process_textures makes tiling ones wrap)
JOBS = [
    # --- phase 3: rock and snow first (the user's addendum to DIRECTION_LOG 37)
    # (the first rock prompt, "bold strata bands of big flat angular planes and blocky facets", came out as masonry:
    # coursed stone blocks with mortar lines; the rock is described as a natural cliff instead)
    ("fj_rock2", "A natural mountain cliff face of layered slate rock seen straight on: long uneven horizontal rock "
     "layers of varying thickness that wave, thin out and pinch, broken by irregular angular fractures and slanted "
     "cracks, big flat fractured faces, cool blue-grey and slate colours, the upper edge of each layer catches a pale "
     "cool highlight, deep navy shadow lines under the overhanging layers, painted with broad flat brush strokes, "
     "simple and readable, stylized hand-painted environment art like a modern hero shooter. Natural irregular rock, "
     "not a wall, no bricks, no masonry, no mortar, no snow, no plants, no sky. " + FLAT,
     (1024, 1024), [705, 706, 707, 708], True),
    ("fj_snow2", "Fresh clean snow surface: smooth soft pure white snow with very gentle broad pale blue shading, "
     "calm and even, almost featureless, a sprinkle of tiny scattered glints of sparkle, soft painterly texture. "
     "No ripples, no swirls, no waves, no footprints, no patterns, no stripes, no blotches, no shadows. " + SURF,
     (1024, 1024), [711, 712, 713, 714], True),
    # (a trodden-snow texture came out as cartoon boot prints, far too literal at 4 m: the paths are trodden by the
    # snow ground's vertex colours instead. The first ice prompt gave big round cells; this one asks for lake ice.)
    ("fj_ice2", "Flat frozen lake ice seen from above: smooth glossy deep teal and dark cyan ice with long thin white "
     "crack lines running across it at different angles, faint frosty white streaks and patches, a few tiny trapped "
     "bubbles, calm and clean, painterly. No circles, no cells, no tiles. " + SURF, (1024, 1024), [733, 734, 735],
     True),
    # --- the facility's surfaces (the panels' seams and frames are geometry; the textures carry paint and wear)
    ("fj_cream2", "Smooth painted cream-white composite panel surface, warm off-white with very soft subtle "
     "mottling and faint painterly brush variation, a few tiny soft scuffs, clean and new, no seams, no lines, no "
     "rivets. " + FLAT, (1024, 1024), [741, 742], True),
    ("fj_graphite2", "Dark graphite powder-coated metal surface, deep charcoal blue-grey with soft painterly "
     "lighter wear and faint fine brushed grain, clean, no seams, no rivets, no lines. " + FLAT,
     (1024, 1024), [751, 752], True),
    ("fj_concrete2", "Smooth cool pale grey poured concrete floor surface with soft gentle mottling and faint "
     "painterly variation, a few tiny pores, clean, no seams, no lines, no stains. " + SURF,
     (1024, 1024), [761, 762], True),
    ("fj_fabric", "Olive drab woven canvas sandbag fabric, coarse visible weave, soft painterly folds and slight "
     "wear, muted green-brown. " + FLAT, (1024, 1024), [771], True),
    # --- a lit interior for the windows (emissive, not tiling): a warm facility room seen through glass
    ("fj_window_interior", "The inside of a warmly lit near-future arctic research station room seen straight "
     "through a wide window: pale cream walls, dark grey equipment racks and lockers, a desk with glowing teal "
     "screens, warm white ceiling light panels, a few crates and shelves, soft glow. Stylized hand-painted video "
     "game art, flat orthographic front view, no people, no text, no letters, no logos, no window frame.",
     (1024, 512), [781, 782], False),
]
# phase 2 (DIRECTION_LOG 36): still used where phase 3 has no replacement (deck, gravel, tunnel, rubber, slate,
# target steel, the sky); these were made with the wrapper's mirror quilt (tiling=True)
PHASE2 = [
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
# the seed kept for each hero texture (its source is copied to <name>.png); filled in after a review of the seeds
PICK = {"fj_rock2": "fj_rock2@2", "fj_snow2": "fj_snow2@2", "fj_ice2": "fj_ice2@2", "fj_cream2": "fj_cream2@0",
        "fj_graphite2": "fj_graphite2@0", "fj_concrete2": "fj_concrete2@0"}


def jobs_for(names):
    for name, prompt, size, seeds, tiling in JOBS:
        if names and name not in names:
            continue
        for k, seed in enumerate(seeds):
            yield name, f"{name}@{k}" if len(seeds) > 1 else name, prompt, size, seed, False
    for name, prompt, size, seed, tiling in PHASE2:
        if name in names:  # only on request: their sources exist
            yield name, name, prompt, size, seed, tiling


def main(names):
    os.makedirs(OUT, exist_ok=True)
    for name, tag, prompt, (w, h), seed, quilt in jobs_for(names):
        out = os.path.join(OUT, tag + ".png")
        if os.path.exists(out):
            print("exists", out)
            continue
        try:
            comfy_gen.generate(prompt, out, w, h, seed, 8, tileable=quilt)
        except Exception as e:  # keep going; the log says which failed
            print("FAILED", tag, e)
    print("ALLDONE")


if __name__ == "__main__":
    main(sys.argv[1:])
