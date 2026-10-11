"""Copy the picked raw PNGs into the brief folder as JPGs (< 1 MB) and build the contact sheets.

python make_sheets.py <raw_dir> <brief_dir> <picks.json>
picks.json: {"groups": [{"name": "A_lived_in", "title": "...", "items": [["A_cockpit_s12", "01_cockpit", "caption"], ...]}],
             "all_title": "..."}
"""
import json
import os
import sys

from PIL import Image, ImageDraw, ImageFont

raw_dir, brief_dir, picks_path = sys.argv[1:4]
picks = json.load(open(picks_path, encoding="utf8"))
FONT = "C:/Windows/Fonts/arial.ttf"
FONT_B = "C:/Windows/Fonts/arialbd.ttf"


def save_jpg(img, out, max_bytes=1_000_000):
    for q in (90, 86, 82, 78, 74, 70):
        img.save(out, "JPEG", quality=q, optimize=True, progressive=True)
        if os.path.getsize(out) < max_bytes:
            return q
    raise RuntimeError(f"{out} still over budget")


def font(size, bold=False):
    return ImageFont.truetype(FONT_B if bold else FONT, size)


def sheet(title, entries, out, cols=3, cell_w=620, max_bytes=1_000_000):
    """entries: list of (PIL image, caption)."""
    pad, cap_h, title_h = 16, 34, 64
    cells = []
    for im, cap in entries:
        h = round(im.height * cell_w / im.width)
        cells.append((im.resize((cell_w, h), Image.LANCZOS), cap))
    rows = [cells[i:i + cols] for i in range(0, len(cells), cols)]
    row_h = [max(c[0].height for c in r) + cap_h for r in rows]
    W = pad + cols * (cell_w + pad)
    H = title_h + sum(row_h) + pad * (len(rows) + 1)
    S = Image.new("RGB", (W, H), (34, 38, 44))
    d = ImageDraw.Draw(S)
    d.text((pad, 18), title, fill=(245, 238, 220), font=font(28, True))
    y = title_h + pad
    for r, rh in zip(rows, row_h):
        x = pad
        for im, cap in r:
            S.paste(im, (x, y))
            d.text((x + 2, y + im.height + 7), cap, fill=(225, 220, 205), font=font(17))
            x += cell_w + pad
        y += rh + pad
    q = save_jpg(S, out, max_bytes)
    print("sheet", out, S.size, os.path.getsize(out) // 1024, "KB q", q)
    return S


all_entries = []
for g in picks["groups"]:
    gdir = os.path.join(brief_dir, g["name"])
    os.makedirs(gdir, exist_ok=True)
    entries = []
    for raw, name, cap in g["items"]:
        img = Image.open(os.path.join(raw_dir, raw + ".png")).convert("RGB")
        out = os.path.join(gdir, name + ".jpg")
        q = save_jpg(img, out)
        print("pick", out, os.path.getsize(out) // 1024, "KB q", q)
        entries.append((img, cap))
        all_entries.append((img, f"{g['short']} {cap}"))
    sheet(g["title"], entries, os.path.join(brief_dir, f"_{g['name']}.jpg"), cols=g.get("cols", 3))

if picks.get("all_title"):
    sheet(picks["all_title"], all_entries, os.path.join(brief_dir, "_ALL.jpg"), cols=6, cell_w=420)
