"""Copy the picked raw PNGs into the brief folder as JPGs (< 1 MB) and build the contact sheets.

python make_sheets.py <base_dir> <brief_dir> <picks.json>
<base_dir> holds raw/ (generator output) and nohalo/ (round-1 images after dehalo.py); item specs name a PNG
relative to it without the extension, e.g. "nohalo/A_turn_s11" or "raw/F1_turn_s11".
picks.json: {"sheets": [{"out": "_A_android", "title": "...", "folder": "A_android",
                         "rows": [[["nohalo/A_turn_s11", "turnaround_s11", "caption"], ...], ...]}]}
Each row is scaled to one height so it fills the sheet width (a justified layout), so wide turnarounds and
portrait views can share a sheet. Every item is also saved as <brief_dir>/<folder>/<name>.jpg.
An item may crop its raw image: ["raw/H_turn_s11@0,0,0.33,1", ...] takes x0,y0,x1,y1 as fractions.
"""
import json
import os
import sys

from PIL import Image, ImageDraw, ImageFont

base_dir, brief_dir, picks_path = sys.argv[1:4]
picks = json.load(open(picks_path, encoding="utf8"))
FONT = "C:/Windows/Fonts/arial.ttf"
FONT_B = "C:/Windows/Fonts/arialbd.ttf"


def save_jpg(img, out, max_bytes=1_000_000):
    for q in (90, 86, 82, 78, 74, 70, 66, 62):
        img.save(out, "JPEG", quality=q, optimize=True, progressive=True)
        if os.path.getsize(out) < max_bytes:
            return q
    raise RuntimeError(f"{out} still over budget")


def font(size, bold=False):
    return ImageFont.truetype(FONT_B if bold else FONT, size)


def load(spec):
    raw, _, crop = spec.partition("@")
    img = Image.open(os.path.join(base_dir, raw + ".png")).convert("RGB")
    if crop:
        x0, y0, x1, y1 = (float(v) for v in crop.split(","))
        w, h = img.size
        img = img.crop((round(x0 * w), round(y0 * h), round(x1 * w), round(y1 * h)))
    return img


def sheet(title, rows, out, width=2400, pad=14, cap_h=30, title_h=58):
    laid = []
    for row in rows:
        avail = width - pad * (len(row) + 1)
        h = round(avail / sum(im.width / im.height for im, _ in row))
        laid.append([(im.resize((max(1, round(im.width * h / im.height)), h), Image.LANCZOS), cap) for im, cap in row])
    H = title_h + sum(r[0][0].height + cap_h + pad for r in laid) + pad
    S = Image.new("RGB", (width, H), (34, 38, 44))
    d = ImageDraw.Draw(S)
    d.text((pad, 16), title, fill=(245, 238, 220), font=font(26, True))
    y = title_h
    for r in laid:
        x = pad
        for im, cap in r:
            S.paste(im, (x, y))
            d.text((x + 2, y + im.height + 5), cap, fill=(225, 220, 205), font=font(17))
            x += im.width + pad
        y += r[0][0].height + cap_h + pad
    q = save_jpg(S, os.path.join(brief_dir, out + ".jpg"))
    print("sheet", out, S.size, os.path.getsize(os.path.join(brief_dir, out + ".jpg")) // 1024, "KB q", q)


for sh in picks["sheets"]:
    folder = os.path.join(brief_dir, sh["folder"]) if sh.get("folder") else None
    if folder:
        os.makedirs(folder, exist_ok=True)
    rows = []
    for row in sh["rows"]:
        r = []
        for spec, name, cap in row:
            img = load(spec)
            if folder and name:
                out = os.path.join(folder, name + ".jpg")
                q = save_jpg(img, out)
                print("  pick", out, os.path.getsize(out) // 1024, "KB q", q)
            r.append((img, cap))
        rows.append(r)
    sheet(sh["title"], rows, sh["out"], width=sh.get("width", 2400))
