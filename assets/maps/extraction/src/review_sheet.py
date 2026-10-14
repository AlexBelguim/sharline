"""The ground review's sheets (DIRECTION_LOG 38): before / after pairs of review_views.py's renders, and an overview
map of the valley with every reviewed spot numbered.

    python review_sheet.py          (after blender_build.py -- --render landfall --tag before / --tag after --vibrant)
    python review_sheet.py --finish (after blender_build.py -- --render finish --tag before / --tag after --vibrant)

Writes ../renders/landfall/sheet_<group>.jpg (the pairs, by group) and ../renders/landfall/overview_sheet.jpg; with
--finish, the finish's pairs per area (DIRECTION_LOG 40) into ../renders/landfall/finish/sheet_<area>.jpg.
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

import review_views

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "renders", "landfall")
OUT_FINISH = os.path.join(OUT, "finish")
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
# The finish (DIRECTION_LOG 40): what each spot shows, by area.
FIN_NOTES = {
    "fin_hw_queue": "Highway: the stalled northbound queue up to the crash (the lorry slewed across it)",
    "fin_hw_incident_air": "Highway: the crash from above (debris, cones closing two lanes, the queue behind it)",
    "fin_hw_gantry": "Highway: a catalog sign gantry, median barriers and lamps (were greybox)",
    "fin_hw_cutting": "Highway: the cutting under the overpass, abandoned cars on both carriageways",
    "fin_hw_tail": "Highway: the queue's tail, galvanised rails on posts",
    "fin_fld_stubble": "Fields: F_W cut, stubble and round bales, a tractor and bale trailer",
    "fin_fld_harvest": "Fields: F_SE half cut, the machines at the harvest's edge",
    "fin_fld_maize": "Fields: maize rows (2.35 m cards, tramlines to walk)",
    "fin_fld_maize_e": "Fields: the eastern maize",
    "fin_fld_pasture": "Fields: the pasture's troughs and bales",
    "fin_fld_tractor": "Fields: the layout's greybox tractor as a catalog one with its trailer",
    "fin_fld_air": "Fields from above: stubble, maize, bales and catalog bale stacks",
    "fin_path_lane": "Paths: a field track's two ruts in the grass",
    "fin_path_foot": "Paths: the South-East woods (the footpath is off to the left)",
    "fin_path_gravel": "Paths: a gravel lane",
    "fin_river_east": "River: a natural bank, mud at the water, reeds, grass up the slope; the towpath's ragged edge",
    "fin_river_west": "River: the west bank",
    "lf_river_bank": "River: the west bank downstream of C2",
    "lf_c1_west": "Bridges: C1 boards on stringers, a mid rail, stone piers and abutments, a sign",
    "lf_c2_west": "Bridges: C2 in the plant's concrete, coping, lamps, its wrecks as catalog cars",
    "lf_c2_east": "Bridges: C2 from the east",
    "lf_c3_west": "Bridges: the Weir (the plant's, unchanged)",
    "lf_o1_west": "Bridges: O1 in the plant's concrete, a sign at its end",
    "fin_woods_south": "Woods: the South Woods' edge, a shrub belt in clumps",
    "fin_woods_west": "Woods: the West Woods, the plantation's grid broken up",
    "fin_woods_riverside": "Woods: the Riverside Woods' edge",
    "fin_road_old": "Roadside: the Old Road's pole line and wires",
}
FIN_GROUPS = {
    "highway": ["fin_hw_queue", "fin_hw_incident_air", "fin_hw_gantry", "fin_hw_cutting", "fin_hw_tail"],
    "fields": ["fin_fld_stubble", "fin_fld_harvest", "fin_fld_maize", "fin_fld_maize_e", "fin_fld_pasture",
               "fin_fld_tractor", "fin_fld_air"],
    "paths": ["fin_path_lane", "fin_river_east", "fin_path_gravel", "fin_road_old"],
    "river": ["fin_river_east", "fin_river_west", "lf_river_bank"],
    "bridges": ["lf_c1_west", "lf_c2_west", "lf_c2_east", "lf_c3_west", "lf_o1_west"],
    "woods": ["fin_woods_south", "fin_woods_west", "fin_woods_riverside"],
}


def font(size):
    for name in ("arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default()


def path(view, tag, folder=OUT):
    p = os.path.join(folder, f"{view}_vibrant_{tag}.jpg")
    return p if os.path.exists(p) else None


def pair_sheet(name, views, w=640, folder=OUT, notes=NOTES, title="ground review"):
    h = w * 9 // 16
    rows = [v for v in views if path(v, "before", folder) and path(v, "after", folder)]
    sheet = Image.new("RGB", (w * 2 + 30, 40 + len(rows) * (h + 34)), (24, 26, 30))
    d = ImageDraw.Draw(sheet)
    f, fb = font(15), font(18)
    d.text((10, 10), f"Landfall Valley {title}: {name} (before | after)", fill=(240, 240, 240), font=fb)
    for k, v in enumerate(rows):
        y = 40 + k * (h + 34)
        d.text((10, y), notes.get(v, v), fill=(230, 220, 180), font=f)
        for j, tag in enumerate(("before", "after")):
            im = Image.open(path(v, tag, folder)).convert("RGB").resize((w, h), Image.LANCZOS)
            sheet.paste(im, (10 + j * (w + 10), y + 22))
    out = os.path.join(folder, f"sheet_{name}.jpg")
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
    if "--finish" in sys.argv:
        for name, views in FIN_GROUPS.items():
            pair_sheet(name, views, folder=OUT_FINISH, notes=FIN_NOTES, title="finish")
    else:
        for name, views in GROUPS.items():
            pair_sheet(name, views)
        overview()
