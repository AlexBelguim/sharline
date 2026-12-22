"""The painted detail sheet of the shield compartment's hatch (plain Python: numpy, Pillow):

    python assets/items/src/shield_sheets.py        writes assets/items/shield/sheets/hatch.png and hatch_h.png

The same two-map sheet as the white frame's (`assets/characters/robots/a1_sheets.py`): the picture's alpha is the paint,
the grey height map engraves the panel line and the screws. `build_shield_fuel.py` lays it on during the bake.
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

OUT = Path(__file__).resolve().parents[1] / "shield" / "sheets"
PX = 16  # pixels per millimetre
W, H = 44 * PX, 128 * PX
LINE, STENCIL = (52, 36, 30), (74, 60, 54)


def mm(*v):
    return [x * PX for x in v]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    ink, cut = Image.new("L", (W, H), 0), Image.new("L", (W, H), 0)
    mark = Image.new("L", (W, H), 0)
    a, c, m = ImageDraw.Draw(ink), ImageDraw.Draw(cut), ImageDraw.Draw(mark)
    # The panel line, its corners cut off, and a cross joint.
    i, k = 4.5, 5.0
    p = [(i + k, i), (44 - i - k, i), (44 - i, i + k), (44 - i, 128 - i - k), (44 - i - k, 128 - i), (i + k, 128 - i),
         (i, 128 - i - k), (i, i + k)]
    path = [tuple(mm(*q)) for q in p + p[:2]]
    for d, w in ((a, 0.42), (c, 0.75)):
        d.line(path, fill=255, width=round(w * PX), joint="curve")
        for y in (34.0, 98.0):
            d.line(mm(i, y, 11, y), fill=255, width=round(w * PX))
            d.line(mm(33, y, 44 - i, y), fill=255, width=round(w * PX))
    # Countersunk screws with a slot.
    for x, y, t in ((10, 10.5, 25), (34, 10.5, 70), (10, 117.5, 110), (34, 117.5, 150)):
        for d, r in ((a, 1.9), (c, 1.9)):
            d.ellipse(mm(x - r, y - r, x + r, y + r), outline=255, width=round(0.45 * PX))
        dx, dy = 1.3 * np.cos(np.radians(t)), 1.3 * np.sin(np.radians(t))
        for d in (a, c):
            d.line(mm(x - dx, y - dy, x + dx, y + dy), fill=255, width=round(0.5 * PX))
    # Stencils: what it is, along the arm, and a drop with an arrow at the dock's end.
    font = ImageFont.truetype("bahnschrift.ttf", round(6.6 * PX))
    small = ImageFont.truetype("bahnschrift.ttf", round(3.2 * PX))
    t = Image.new("L", (H, W), 0)
    d = ImageDraw.Draw(t)
    d.text(mm(64, 20.5), "SHIELD FLUID", font=font, fill=255, anchor="mm")
    d.text(mm(64, 26.5), "OPEN TO REFILL", font=small, fill=255, anchor="mm")
    for x in (40.0, 88.0):  # the stencil's bridges
        d.rectangle(mm(x, 16, x + 0.5, 24), fill=0)
    mark.paste(t.rotate(90, expand=True))
    m.polygon([tuple(mm(*q)) for q in ((22, 103), (25.2, 109), (18.8, 109))], fill=255)
    m.ellipse(mm(18.6, 106.6, 25.4, 113.4), fill=255)
    # The stencil is worn: eaten by blurred noise.
    rng = np.random.default_rng(83)
    n = Image.fromarray((rng.random((H // 8, W // 8)) * 255).astype(np.uint8)).resize((W, H), Image.BICUBIC)
    n = np.asarray(n.filter(ImageFilter.GaussianBlur(5)), np.float32) / 255
    keep = np.clip((n - 0.30) / 0.05, 0, 1)
    st = np.asarray(mark, np.float32) / 255 * keep * 0.80
    ln = np.asarray(ink, np.float32) / 255 * 0.85
    alpha = np.maximum(st, ln)
    rgb = np.where((ln > st)[..., None], LINE, STENCIL).astype(np.uint8)
    Image.fromarray(np.dstack([rgb, (alpha * 255).astype(np.uint8)]), "RGBA").save(OUT / "hatch.png")
    h = np.asarray(cut.filter(ImageFilter.GaussianBlur(1.6)), np.float32) / 255
    Image.fromarray((128 - 110 * h).astype(np.uint8), "L").save(OUT / "hatch_h.png")


if __name__ == "__main__":
    main()
