"""A mock of the console screen's UI (range::console::lay_out), for the look-dev render only: same layout fractions."""
import sys
from PIL import Image, ImageDraw, ImageFont

W, H = 682, 418
out = sys.argv[1]
GLASS, INK, DIM, FILL = (6, 20, 22), (69, 242, 228), (42, 154, 146), (243, 240, 233)
im = Image.new("RGB", (W, H), GLASS)
d = ImageDraw.Draw(im)
font = lambda k: ImageFont.truetype("C:/Windows/Fonts/bahnschrift.ttf", int(H * k))
d.rectangle([1, 1, W - 2, H - 2], outline=DIM, width=3)
d.text((W * 0.05, H * 0.03), "MAIN RANGE", fill=INK, font=font(0.075))
d.text((W * 0.95, H * 0.04), "READY", fill=DIM, font=font(0.06), anchor="ra")


def cell(r, text, k, hovered=False, on=True):
    x0, y0, x1, y1 = W * r[0], H * r[1], W * r[2], H * r[3]
    bg, fg, br = (FILL, GLASS, FILL) if hovered else (None, INK if on else DIM, DIM)
    d.rectangle([x0, y0, x1, y1], fill=bg, outline=br, width=3)
    d.text(((x0 + x1) / 2, (y0 + y1) / 2), text, fill=fg, font=font(k), anchor="mm")


cell((0.25, 0.17, 0.75, 0.34), "START", 0.1, hovered=True)
rows = [("DRILL", "FREE LANE"), ("DISTANCE", "MID"), ("BEHAVIOUR", "STANDING"), ("DIFFICULTY", "NORMAL")]
for i, (label, value) in enumerate(rows):
    y0 = 0.45 + 0.11 * i
    y1 = y0 + 0.095
    d.text((W * 0.05, H * (y0 + y1) / 2), label, fill=DIM, font=font(0.055), anchor="lm")
    cell((0.37, y0, 0.47, y1), "-", 0.08)
    cell((0.48, y0, 0.84, y1), value, 0.065)
    cell((0.85, y0, 0.95, y1), "+", 0.08)
cell((0.05, 0.9, 0.45, 0.98), "ALL OPTIONS", 0.05)
d.text((W * 0.95, H * 0.94), "LOOK + F", fill=DIM, font=font(0.045), anchor="rm")
for y in range(3, H, 4):
    d.line([(0, y), (W, y)], fill=(0, 6, 8), width=1)
im.save(out)
print("wrote", out)
