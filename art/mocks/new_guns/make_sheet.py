"""Labelled preview sheet of the new guns (system Python + PIL): python art/mocks/new_guns/make_sheet.py
Reads the renders of render_new_guns.py in this folder, trims the empty background and writes new_guns_preview.png:
both guns side by side, right side view on top, three-quarter view below, default parts on."""
import os

from PIL import Image, ImageChops, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
BG = (231, 233, 237)
CW = 900            # cell width


def font(sz, bold=False):
    names = ("segoeuib.ttf", "arialbd.ttf") if bold else ("segoeui.ttf", "arial.ttf")
    for n in names:
        p = os.path.join("C:/Windows/Fonts", n)
        if os.path.exists(p):
            return ImageFont.truetype(p, sz)
    return ImageFont.load_default()


def trimmed(path, pad=24):
    im = Image.open(path).convert("RGB")
    bg = Image.new("RGB", im.size, im.getpixel((2, 2)))
    box = ImageChops.difference(im, bg).convert("L").point(lambda v: 255 if v > 12 else 0).getbbox()
    if box:
        im = im.crop((max(0, box[0] - pad), max(0, box[1] - pad), min(im.width, box[2] + pad),
                      min(im.height, box[3] + pad)))
    return im


def fit(im, w, h):
    k = min(w / im.width, h / im.height)
    return im.resize((int(im.width * k), int(im.height * k)), Image.LANCZOS)


def main():
    global BG
    guns = [("LF-3 Lanternfish", "energy beam rifle  -  base + cell_std + stock_std  -  0.99 m", "lanternfish"),
            ("WR-8 Walrus", "8 gauge heavy pump shotgun  -  base + tube_5 + stock_std  -  0.91 m", "walrus")]
    length = {"lanternfish": 0.990, "walrus": 0.914}     # muzzle to butt (the builds' BOUNDS), for a common scale
    BG = Image.open(os.path.join(HERE, "lanternfish_right.png")).convert("RGB").getpixel((2, 2))
    rows = [("right", 380), ("three_quarter", 460)]
    head, title_h, gap = 92, 56, 16
    H = title_h + head + sum(h for _, h in rows) + gap * (len(rows) + 1)
    W = CW * len(guns) + gap * (len(guns) + 1)
    sheet = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(sheet)
    d.rectangle([0, 0, W, title_h], fill=(22, 23, 27))
    d.text((gap, 10), "New guns - ink and cel preview (flat colours, Freestyle ink; CPU Cycles)",
           fill=(240, 240, 240), font=font(26, True))
    for c, (name, sub, key) in enumerate(guns):
        x = gap + c * (CW + gap)
        y = title_h + 10
        d.text((x + 6, y), name, fill=(15, 15, 18), font=font(38, True))
        d.text((x + 8, y + 48), sub, fill=(70, 72, 80), font=font(19))
        y = title_h + head
        for v, h in rows:
            p = os.path.join(HERE, f"{key}_{v}.png")
            if os.path.exists(p):
                im = trimmed(p)
                if v == "right":     # the side views share one scale (pixels per metre)
                    im = fit(im, CW * length[key] / max(length.values()), h)
                else:
                    im = fit(im, CW, h)
                sheet.paste(im, (x + (CW - im.width) // 2, y + (h - im.height) // 2))
            y += h + gap
    out = os.path.join(HERE, "new_guns_preview.png")
    sheet.save(out)
    print("sheet", out, sheet.size)


if __name__ == "__main__":
    main()
