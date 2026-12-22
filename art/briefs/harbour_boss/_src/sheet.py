"""Contact sheet: python sheet.py OUT HEIGHT IMG[=LABEL] ..."""
import sys
from PIL import Image, ImageDraw, ImageFont
out, h = sys.argv[1], int(sys.argv[2])
ims = []
for a in sys.argv[3:]:
    p, _, label = a.partition("=")
    im = Image.open(p).convert("RGB")
    im = im.resize((round(im.width * h / im.height), h), Image.LANCZOS)
    if label:
        d = ImageDraw.Draw(im)
        f = ImageFont.truetype("C:/Windows/Fonts/arialbd.ttf", h // 22)
        d.rectangle((0, 0, d.textlength(label, f) + h // 25, h // 15), fill=(20, 22, 26))
        d.text((h // 50, h // 120), label, font=f, fill="white")
    ims.append(im)
W = sum(i.width for i in ims) + 8 * (len(ims) - 1)
s = Image.new("RGB", (W, h), "white")
x = 0
for i in ims:
    s.paste(i, (x, 0))
    x += i.width + 8
s.save(out, quality=90)
