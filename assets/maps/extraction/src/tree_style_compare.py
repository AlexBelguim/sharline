"""ORIGINAL vs VIBRANT side by side (the TEXTURE STYLE's trees), from the renders the builders write (system Python,
Pillow):

    python tree_style_compare.py

- renders/tree_style_lineup.jpg: the tree kit's lineup (LOD0 and LOD1 rows of every variant), ORIGINAL above
  VIBRANT (build_tree_kit.py, with and without --vibrant);
- renders/tree_style_hedges.jpg: the trees and shrubs beside a game hedge (the Showhome hedge cards, built as the
  game builds a hedge), looking up into an oak, and a cover oak: ORIGINAL left, VIBRANT right;
- renders/tree_style_woods.jpg: the map's woods by the Showhome campus's north hedges (blender_build.py views
  `woods_hedge` and `forest`, with and without --vibrant), ORIGINAL left, VIBRANT right.
- renders/tree_birch_trunks.jpg: the birches' trunks before and after they were made sturdy (tree_compare_render.py
  with the old and the new vibrant kit, the same camera).
A pair whose renders are missing is skipped.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RENDERS = Path(__file__).resolve().parent.parent / "renders"


def font(px):
    for name in ("arialbd.ttf", "DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(name, px)
        except OSError:
            continue
    return ImageFont.load_default()


def label(im, text, px=34):
    d = ImageDraw.Draw(im)
    f = font(px)
    x0, y0, x1, y1 = d.textbbox((0, 0), text, font=f)
    d.rectangle((10, 10, 10 + x1 - x0 + 24, 10 + y1 - y0 + 18), fill=(20, 20, 24))
    d.text((22, 16 - y0), text, font=f, fill=(255, 255, 255))
    return im


def pairs(names, scale, files=lambda base: (f"{base}.jpg", f"{base}_vibrant.jpg"), names_ab=("ORIGINAL", "VIBRANT")):
    """Rows of (ORIGINAL | VIBRANT) for each base name that has both renders (or any other pair of `files`)."""
    rows = []
    for base in names:
        a, b = (RENDERS / f for f in files(base))
        if not (a.exists() and b.exists()):
            print("skip", base)
            continue
        ims = [Image.open(p).convert("RGB") for p in (a, b)]
        ims = [im.resize((int(im.width * scale), int(im.height * scale)), Image.LANCZOS) for im in ims]
        label(ims[0], names_ab[0])
        label(ims[1], names_ab[1])
        row = Image.new("RGB", (ims[0].width * 2 + 8, ims[0].height), (20, 20, 24))
        row.paste(ims[0], (0, 0))
        row.paste(ims[1], (ims[0].width + 8, 0))
        rows.append(row)
    return rows


def stack(rows, out):
    if not rows:
        return
    w = max(r.width for r in rows)
    sheet = Image.new("RGB", (w, sum(r.height for r in rows) + 8 * (len(rows) - 1)), (20, 20, 24))
    y = 0
    for r in rows:
        sheet.paste(r, (0, y))
        y += r.height + 8
    sheet.save(out, quality=90)
    print("wrote", out)


def lineup():
    a, b = RENDERS / "tree_kit_lineup.jpg", RENDERS / "tree_kit_lineup_vibrant.jpg"
    if not (a.exists() and b.exists()):
        return
    rows = []
    for p, name in ((a, "ORIGINAL"), (b, "VIBRANT")):
        im = Image.open(p).convert("RGB")
        im = im.crop((0, 190, im.width, 760))           # the LOD0 and LOD1 rows
        rows.append(label(im, name))
    stack(rows, RENDERS / "tree_style_lineup.jpg")


if __name__ == "__main__":
    lineup()
    stack(pairs(["tree_kit_hedge_compare", "tree_kit_oak_up", "tree_kit_cover_oak"], 0.5),
          RENDERS / "tree_style_hedges.jpg")
    stack(pairs(["extraction_woods_hedge", "extraction_forest"], 0.5), RENDERS / "tree_style_woods.jpg")
    # the birches' trunks, thin (before) and sturdy (after): tree_compare_render.py, the same camera, vibrant kit
    stack(pairs(["tree_birch"], 0.5, lambda b: (f"{b}_thin.jpg", f"{b}_thick.jpg"), ("BEFORE: 0.66 / 0.54 m",
                                                                               "AFTER: 1.23 / 1.12 m")),
          RENDERS / "tree_birch_trunks.jpg")
