"""The ground review's sheets (DIRECTION_LOG 38): before / after pairs of review_views.py's renders, and an overview
map of the valley with every reviewed spot numbered.

    python review_sheet.py          (after blender_build.py -- --render landfall --tag before / --tag after --vibrant)

Writes ../renders/landfall/sheet_<group>.jpg (the pairs, by group) and ../renders/landfall/overview_sheet.jpg.
"""
import os

from PIL import Image, ImageDraw, ImageFont

import review_views

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "renders", "landfall")
PREVIEW = os.path.join(HERE, "..", "data", "terrain_preview.png")

# What each spot shows (the audit's problem there, and its fix).
NOTES = {
    "lf_c2_west": "C2 Road Bridge, west: the road and its markings run on across the deck, flush",
    "lf_c2_east": "C2 Road Bridge, east: flush with the Old Road (the checkpoint's chicane beyond)",
    "lf_c2_bank": "C2 from the west bank: deck at the bank tops",
    "lf_c2_air": "C2 from above",
    "lf_c1_west": "C1 Dirt Bridge, west: was a 32 cm drop and a buried deck end",
    "lf_c1_east": "C1 Dirt Bridge, east: was a 26 cm step up",
    "lf_c1_air": "C1 from above",
    "lf_c3_west": "C3 Weir, west: was a 30 cm step up; the path junction z-fight",
    "lf_c3_east": "C3 Weir, the plant's end: was 38 cm (over the step height)",
    "lf_c3_air": "C3 from above",
    "lf_o1_west": "O1 overpass, west: gravel drawn 22 cm off the deck; a fence clip across it",
    "lf_o1_east": "O1 overpass, east: deck end 12 cm under the ground",
    "lf_o1_air": "O1 from above",
    "lf_o1_under": "O1 from the highway deck",
    "lf_u1_west": "U1, west portal: a hedgerow and the fence clip across it",
    "lf_u1_air": "U1 from above: the slab over the deck, barriers into the cut",
    "lf_highway_deck": "Highway: the asphalt was buried under the terrain",
    "lf_junction_plant": "Old Road / plant road / container park: kerbs, z-fight",
    "lf_junction_storage": "Old Road / storage road",
    "lf_path_southwoods": "South Woods path over a ditch: terrain through the path",
    "lf_towpath_e5": "East towpath by the outfall",
    "lf_river_bank": "West bank, downstream",
    "lf_hedge_river": "Hedgerow and a tree standing in the river",
    "lf_cp_edge": "Container park, south-east: a hedge bank ridge in the yard",
    "lf_plant_gate": "Plant gate: the road's bed over the gate apron",
    "lf_showhome_east": "Showhome slot, east edge",
    "lf_showhome_south": "Showhome slot, south edge",
    "lf_edge_south": "The south dike",
    "lf_edge_east": "The east edge: roadblock and palisade",
    "lf_edge_north": "The North Woods edge",
    "lf_edge_west": "The West Woods edge",
}
GROUPS = {
    "crossings": ["lf_c2_west", "lf_c1_west", "lf_c1_east", "lf_c3_west", "lf_c3_east", "lf_o1_west", "lf_o1_east",
                  "lf_c1_air", "lf_c3_air", "lf_c2_air"],
    "highway": ["lf_highway_deck", "lf_u1_west", "lf_u1_air", "lf_o1_air", "lf_o1_under"],
    "roads": ["lf_junction_plant", "lf_junction_storage", "lf_path_southwoods", "lf_hedge_river", "lf_cp_edge",
              "lf_plant_gate", "lf_towpath_e5", "lf_river_bank"],
}


def font(size):
    for name in ("arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default()


def path(view, tag):
    p = os.path.join(OUT, f"{view}_vibrant_{tag}.jpg")
    return p if os.path.exists(p) else None


def pair_sheet(name, views, w=640):
    h = w * 9 // 16
    rows = [v for v in views if path(v, "before") and path(v, "after")]
    sheet = Image.new("RGB", (w * 2 + 30, 40 + len(rows) * (h + 34)), (24, 26, 30))
    d = ImageDraw.Draw(sheet)
    f, fb = font(15), font(18)
    d.text((10, 10), f"Landfall Valley ground review: {name} (before | after)", fill=(240, 240, 240), font=fb)
    for k, v in enumerate(rows):
        y = 40 + k * (h + 34)
        d.text((10, y), NOTES.get(v, v), fill=(230, 220, 180), font=f)
        for j, tag in enumerate(("before", "after")):
            im = Image.open(path(v, tag)).convert("RGB").resize((w, h), Image.LANCZOS)
            sheet.paste(im, (10 + j * (w + 10), y + 22))
    out = os.path.join(OUT, f"sheet_{name}.jpg")
    sheet.save(out, quality=86)
    print(out, len(rows), "pairs")


def overview():
    """The valley (terrain.py's shaded preview, north up) with every review spot numbered and listed."""
    base = Image.open(PREVIEW).convert("RGB")
    W, H = base.size
    # the preview spans the terrain grid: x -118..1418, y -90..1190
    x0, y0, x1, y1 = -118.0, -90.0, 1418.0, 1190.0

    def px(x, y):
        return (x - x0) / (x1 - x0) * W, (y1 - y) / (y1 - y0) * H

    panel = 560
    sheet = Image.new("RGB", (W + panel, max(H, 40 + 22 * len(review_views.VIEWS))), (24, 26, 30))
    sheet.paste(base, (0, 0))
    d = ImageDraw.Draw(sheet)
    f, fb = font(14), font(18)
    d.rectangle([px(0, 1100), px(1300, 0)], outline=(255, 255, 255), width=1)
    d.text((W + 10, 10), "Landfall Valley: the reviewed spots", fill=(240, 240, 240), font=fb)
    for k, (v, spec) in enumerate(review_views.VIEWS.items(), 1):
        eye, tgt = spec[0], spec[1]
        ex, ey = px(eye[0], eye[1])
        tx, ty = px(tgt[0], tgt[1])
        d.line([ex, ey, tx, ty], fill=(255, 210, 60), width=2)
        d.ellipse([ex - 9, ey - 9, ex + 9, ey + 9], fill=(20, 20, 20), outline=(255, 210, 60), width=2)
        d.text((ex - 6 if k < 10 else ex - 9, ey - 8), str(k), fill=(255, 255, 255), font=f)
        d.text((W + 10, 40 + (k - 1) * 22), f"{k:2d}  {NOTES.get(v, v)}", fill=(220, 220, 220), font=f)
    out = os.path.join(OUT, "overview_sheet.jpg")
    sheet.save(out, quality=88)
    print(out)


if __name__ == "__main__":
    for name, views in GROUPS.items():
        pair_sheet(name, views)
    overview()
