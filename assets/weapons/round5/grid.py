"""Labelled image grid (system Python + PIL): python grid.py out.png cols cell_w img1 img2 ... [--title "..."]
Each image is scaled to cell_w wide and labelled with its file name (or label=path)."""
import os
import sys

from PIL import Image, ImageDraw, ImageFont


def font(sz):
    for f in ("C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/arial.ttf"):
        if os.path.exists(f):
            return ImageFont.truetype(f, sz)
    return ImageFont.load_default()


def grid(out, cols, cw, items, title=None, bg=(24, 25, 28), fg=(235, 235, 235), label_h=30):
    ims = []
    for it in items:
        lab, path = (it.split("=", 1) if "=" in it and not os.path.exists(it) else (os.path.splitext(
            os.path.basename(it))[0], it))
        im = Image.open(path).convert("RGB")
        h = int(im.height * cw / im.width)
        ims.append((lab, im.resize((cw, h), Image.LANCZOS)))
    rows = (len(ims) + cols - 1) // cols
    rh = [max(im.height for _, im in ims[r * cols:(r + 1) * cols]) + label_h for r in range(rows)]
    th = 48 if title else 0
    W, H = cols * cw, sum(rh) + th
    sheet = Image.new("RGB", (W, H), bg)
    d = ImageDraw.Draw(sheet)
    if title:
        d.text((12, 10), title, fill=fg, font=font(26))
    y = th
    for r in range(rows):
        for c, (lab, im) in enumerate(ims[r * cols:(r + 1) * cols]):
            x = c * cw
            d.rectangle([x, y, x + cw, y + label_h], fill=(14, 15, 18))
            d.text((x + 8, y + 5), lab, fill=fg, font=font(17))
            sheet.paste(im, (x, y + label_h))
        y += rh[r]
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    sheet.save(out)
    print("sheet", out, sheet.size)


if __name__ == "__main__":
    a = sys.argv[1:]
    title = None
    if "--title" in a:
        i = a.index("--title")
        title = a[i + 1]
        a = a[:i] + a[i + 2:]
    grid(a[0], int(a[1]), int(a[2]), a[3:], title)
