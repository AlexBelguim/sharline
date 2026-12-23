"""The approved sniper with a flat rest under the front for the second hand (Alex, 2026-12-23): painted onto high_sniper.jpg,
nothing else changed. Writes high_sniper_flat.jpg."""
import os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
H = os.path.dirname(os.path.abspath(__file__)); S = 4
im = Image.open(os.path.join(H, "high_sniper.jpg")).convert("RGB"); W, HH = im.size
rng = np.random.default_rng(4)
def shape(pts, top, bot, y0, y1, r=2.0, edge=None):
    m = Image.new("L", (W * S, HH * S), 0); ImageDraw.Draw(m).polygon([(x * S, y * S) for x, y in pts], fill=255)
    m = m.filter(ImageFilter.GaussianBlur(r * S * .5)).point(lambda v: 255 if v > 127 else 0)
    t = np.clip((np.arange(HH * S) / S - y0) / (y1 - y0), 0, 1)[:, None, None]; a = (np.array(top) * (1 - t) + np.array(bot) * t) * np.ones((1, W * S, 1))
    if edge:       # a lit top edge and a dark lower one
        k = np.asarray(m).astype(float) / 255; up = np.clip(k - np.roll(k, int(1.6 * S), 0), 0, 1)[..., None]; dn = np.clip(k - np.roll(k, -int(1.8 * S), 0), 0, 1)[..., None]
        a = a * (1 - up * .8) + np.array(edge) * up * .8; a = a * (1 - dn * .45)
    a = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)).resize((W, HH), Image.LANCZOS); m = m.resize((W, HH), Image.LANCZOS)
    n = np.asarray(a).astype(float) + rng.normal(0, 2.2, (HH, W, 1)); im.paste(Image.fromarray(np.clip(n, 0, 255).astype(np.uint8)), (0, 0), m)
# posts that carry it, the dark core, then the white shell with its soft pad on the underside
for x in (600, 792): shape([(x, 400), (x + 22, 399), (x + 18, 416), (x - 4, 416)], (46, 47, 52), (24, 25, 29), 398, 416)
shape([(560, 412), (852, 407), (868, 413), (846, 432), (606, 440), (560, 430)], (40, 41, 46), (17, 18, 22), 406, 440)
shape([(566, 411), (846, 406), (858, 412), (840, 424), (604, 431), (566, 422)], (206, 203, 196), (158, 155, 150), 406, 431, edge=(238, 235, 228))
for x in (640, 700, 760): shape([(x, 415.5 - (x - 640) * .017), (x + 34, 415 - (x - 640) * .017), (x + 34, 419.5 - (x - 640) * .017), (x, 420 - (x - 640) * .017)], (24, 25, 29), (44, 45, 50), 414, 421)
for x, y in ((582, 417), (832, 413)): shape([(x - 3, y - 3), (x + 3, y - 3), (x + 3, y + 3), (x - 3, y + 3)], (50, 50, 54), (24, 24, 28), y - 3, y + 3, r=3)
im.save(os.path.join(H, "high_sniper_flat.jpg"), quality=93); im.crop((430, 320, 900, 470)).resize((1410, 450), Image.LANCZOS).save("C:/vetf-target/guns/shots/flat.png")
