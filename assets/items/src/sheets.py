"""Contact sheets for review. Plain Python 3 with Pillow.

  python assets/items/src/sheets.py icons <jobs.json> <out.jpg|png> [--cols-px 1500] [--scale 2]
  python assets/items/src/sheets.py models <jobs.json> <out.jpg> [--cols 6]

`icons`: every icon job's final icon on a dark inventory-style grid, in its footprint's cells (drawn at --scale).
`models`: every review job's render, tiled with its id underneath.
"""
import json
import os
import sys

from PIL import Image, ImageDraw, ImageFont

BG = (17, 20, 25)
CELL_BG = (30, 35, 43)
CELL_LINE = (52, 60, 72)
TEXT = (190, 200, 210)


def font(size):
    for f in ("C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/arial.ttf"):
        if os.path.exists(f):
            return ImageFont.truetype(f, size)
    return ImageFont.load_default()


def icons(jobs, out, width=1500, scale=2):
    jobs = [j for j in jobs if j.get("final") and os.path.isfile(j["final"])]
    cell = 64 * scale
    gap = 10 * scale // 2
    label_h = 14 * scale // 2 + 6
    x = y = gap
    row_h = 0
    placed = []
    for j in jobs:
        w, h = j["final_w"] * scale, j["final_h"] * scale
        if x + w + gap > width:
            x = gap
            y += row_h + gap + label_h
            row_h = 0
        placed.append((j, x, y, w, h))
        x += w + gap
        row_h = max(row_h, h)
    height = y + row_h + gap + label_h
    sheet = Image.new("RGB", (width, height), BG)
    d = ImageDraw.Draw(sheet)
    f = font(10 * scale // 2 + 3)
    for j, x, y, w, h in placed:
        d.rectangle([x, y, x + w - 1, y + h - 1], fill=CELL_BG)
        for cx in range(0, w + 1, cell):
            d.line([x + cx, y, x + cx, y + h], fill=CELL_LINE)
        for cy in range(0, h + 1, cell):
            d.line([x, y + cy, x + w, y + cy], fill=CELL_LINE)
        ic = Image.open(j["final"]).convert("RGBA").resize((w, h), Image.LANCZOS)
        sheet.paste(ic, (x, y), ic)
        label = j["id"].split(":", 1)[-1].replace(":", " ")
        d.text((x, y + h + 2), label[: max(6, w // 7)], fill=TEXT, font=f)
    sheet.save(out, quality=92)
    print("wrote", out, sheet.size)


def glb_tris(path):
    """Triangles in a GLB (its indexed primitives)."""
    import struct
    try:
        data = open(path, "rb").read()
    except OSError:
        return None
    if data[:4] != b"glTF":
        return None
    n = struct.unpack_from("<I", data, 12)[0]
    js = json.loads(data[20:20 + n])
    t = 0
    for mesh in js.get("meshes", []):
        for prim in mesh.get("primitives", []):
            if "indices" in prim:
                t += js["accessors"][prim["indices"]]["count"] // 3
    return t


def models(jobs, out, cols=6):
    jobs = [j for j in jobs if j.get("mode") == "review" and os.path.isfile(j["out"])]
    tile = 360
    label_h = 30
    rows = (len(jobs) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * tile, rows * (tile + label_h)), BG)
    d = ImageDraw.Draw(sheet)
    f = font(18)
    for i, j in enumerate(jobs):
        r, c = divmod(i, cols)
        im = Image.open(j["out"]).convert("RGB").resize((tile, tile), Image.LANCZOS)
        sheet.paste(im, (c * tile, r * (tile + label_h)))
        label = j["id"].split(":", 1)[-1].replace(":", " ")
        tris = j.get("tris") or glb_tris(j["model"])
        if tris:
            label += f"  ({tris} tris)"
        d.text((c * tile + 8, r * (tile + label_h) + tile + 4), label, fill=TEXT, font=f)
    sheet.save(out, quality=90)
    print("wrote", out, sheet.size)


def main():
    mode, src, out = sys.argv[1], sys.argv[2], sys.argv[3]
    jobs = []
    for s in src.split(","):
        jobs += json.load(open(s, encoding="utf-8"))["jobs"]
    if mode == "icons":
        width = int(sys.argv[sys.argv.index("--cols-px") + 1]) if "--cols-px" in sys.argv else 1500
        scale = int(sys.argv[sys.argv.index("--scale") + 1]) if "--scale" in sys.argv else 2
        icons(jobs, out, width, scale)
    else:
        cols = int(sys.argv[sys.argv.index("--cols") + 1]) if "--cols" in sys.argv else 6
        models(jobs, out, cols)


if __name__ == "__main__":
    main()
