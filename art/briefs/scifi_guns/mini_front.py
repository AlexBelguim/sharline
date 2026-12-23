"""New fronts for the approved minigun body (orb_minigun_1.jpg; Alex, 2026-12-23: the body looks great, the barrels are not the energy gathering kind).
Paints the barrels out and draws a front where the energy gathers in open gaps, as on the orb rifle.  python mini_front.py -> raw/mini_front_<a|b|c>.jpg
  a: one cage of thick white arms around one open middle; the cage turns, one beam comes out of the middle
  b: three pairs of arms, each with its own gap: one fills while the next one fires, so it can fire fast
  c: like a, much shorter and fatter"""
import math
import os
from PIL import Image, ImageChops, ImageDraw, ImageFilter
H = os.path.dirname(os.path.abspath(__file__)); S = 3
SRC = Image.open(os.path.join(H, "raw", "r8_mini_a_b2.0_s11.png")).convert("RGB")
W, HH = SRC.size
WHITE, SHADE, DARK, STEEL = (226, 222, 212), (140, 138, 136), (30, 31, 36), (132, 132, 134)


def clean():
    """The body without its barrels: floor and wall colour from the empty right side, and the far leg mended roughly (the generator redraws it)."""
    im = SRC.copy(); d = ImageDraw.Draw(im)
    for x0, y0, x1, y1 in ((735, 500, 1210, 700),):
        bg = Image.new("RGB", (1, y1 - y0))
        for y in range(y1 - y0): bg.putpixel((0, y), SRC.getpixel((1290, y0 + y)))
        im.paste(bg.resize((x1 - x0, y1 - y0)), (x0, y0))
    d.polygon([(700, 470), (752, 505), (800, 560), (852, 660), (862, 704), (770, 700), (735, 660), (700, 600)], fill=(196, 193, 188))      # thigh and knee
    d.polygon([(745, 540), (800, 566), (842, 660), (790, 668), (756, 620)], fill=(222, 219, 211))
    return im


def layer(im, poly, top, low, blur=2):
    big = Image.new("L", (W * 2, HH * 2)); ImageDraw.Draw(big).polygon([(x * 2, y * 2) for x, y in poly], fill=255)
    m = big.filter(ImageFilter.GaussianBlur(blur * 2)).point(lambda v: 255 if v > 127 else 0).resize((W, HH), Image.LANCZOS)
    ys = [p[1] for p in poly]; a, b = min(ys), max(ys); g = Image.new("RGB", (1, HH))
    for y in range(HH):
        k = min(max((y - a) / max(b - a, 1), 0), 1); g.putpixel((0, y), tuple(int(t + (l - t) * k) for t, l in zip(top, low)))
    im.paste((8, 9, 12), (0, 0), m.filter(ImageFilter.MaxFilter(5)))
    im.paste(g.resize((W, HH)), (0, 0), m)


# the gun points right and a little towards us and down: a point at depth t (0 = body, 1 = muzzle), on a circle of radius r at angle q
def at(t, r, q, L=1.0):
    cx, cy, k = 690 + 430 * L * t, 590 + 12 * t, 1 + 0.10 * t
    return cx + 0.36 * r * k * math.cos(q), cy - r * k * math.sin(q)


def ring(im, t, r, L, col=STEEL, th=0.05, hole=0.0):
    """A solid steel band around everything at depth t; hole: the share of its front face that is open."""
    f = [at(t + th, r, i / 60 * 2 * math.pi, L) for i in range(60)]; k = [at(t - th, r, i / 60 * 2 * math.pi, L) for i in range(60)]
    m = Image.new("L", (W, HH)); d = ImageDraw.Draw(m); d.polygon(f, fill=255); d.polygon(k, fill=255)
    top, bot = at(t - th, r, math.pi / 2, L), at(t + th, r, math.pi / 2, L); lo, lb = at(t - th, r, -math.pi / 2, L), at(t + th, r, -math.pi / 2, L); d.polygon([top, bot, lb, lo], fill=255)
    g = Image.new("RGB", (1, HH))
    for y in range(HH):
        u = min(max((y - (at(t, r, math.pi / 2, L)[1])) / (2 * r), 0), 1); v = 0.55 + 0.75 * math.exp(-((u - 0.24) / 0.16) ** 2) - 0.25 * u; g.putpixel((0, y), tuple(min(255, int(c * v)) for c in col))
    im.paste((8, 9, 12), (0, 0), m.filter(ImageFilter.MaxFilter(5))); im.paste(g.resize((W, HH)), (0, 0), m)
    d = ImageDraw.Draw(im); d.polygon(f, fill=tuple(int(c * 0.72) for c in col)); d.line(f + f[:1], fill=tuple(min(255, int(c * 1.35)) for c in col), width=2)
    if hole: d.polygon([at(t + th, r * hole, i / 60 * 2 * math.pi, L) for i in range(60)], fill=(9, 12, 22))


def arm(im, q, r, w, L, t0=0.02, t1=1.0, lit=1.0):
    """One thick arm with a closed, chamfered front, seen from the side."""
    x0, y0 = at(t0, r, q, L); x1, y1 = at(t1, r, q, L); k = 1 + 0.10
    top, low = tuple(int(v * lit) for v in WHITE), tuple(int(v * lit) for v in SHADE)
    layer(im, [(x0, y0 - w), (x1 - 20, y1 - w * k), (x1 + 8, y1 - w * 0.55), (x1 + 8, y1 + w * 0.55), (x1 - 20, y1 + w * k), (x0, y0 + w)], top, low)
    d = ImageDraw.Draw(im); d.line([(x0 + 20, y0 - w * 0.25), (x1 - 24, y1 - w * 0.25)], fill=(150, 148, 144), width=2)
    d.rounded_rectangle((x1 - 74, y1 + w * 0.15, x1 - 34, y1 + w * 0.15 + 8), 4, fill=DARK) if t0 < 0.5 else None


def energy(im, pts, w):
    """The gathered energy: blue haze, bright veins."""
    glow = Image.new("RGB", (W, HH)); d = ImageDraw.Draw(glow); d.line(pts, fill=(10, 70, 255), width=int(w * 2.2)); glow = glow.filter(ImageFilter.GaussianBlur(w * 0.7))
    im.paste(ImageChops.screen(im, glow)); d = ImageDraw.Draw(im)
    core = Image.new("RGB", (W, HH)); c = ImageDraw.Draw(core); c.line(pts, fill=(90, 170, 255), width=int(w)); core = core.filter(ImageFilter.GaussianBlur(w * 0.22))
    im.paste(ImageChops.screen(im, core))
    d = ImageDraw.Draw(im); (xa, ya), (xb, yb) = pts[0], pts[-1]
    for j in range(5):
        d.line([(xa + (xb - xa) * i / 14, ya + (yb - ya) * i / 14 + w * 0.55 * math.sin(i * 2.1 + j * 1.7) * math.sin(math.pi * i / 14)) for i in range(15)], fill=(214, 236, 255), width=2)


def pair(im, a, r, L, t0, t1, lit, gap=17, w=15, fill=True):
    """Two arms with their own gap; the energy lies in the gap."""
    c, e = at(t0, r, a, L), at(t1, r, a, L)
    layer(im, [(c[0], c[1] - gap), (e[0] - 6, e[1] - gap), (e[0] - 6, e[1] + gap), (c[0], c[1] + gap)], (24, 26, 33), (12, 13, 16))
    if fill: energy(im, [(c[0] + 26, c[1]), (e[0] - 30, e[1])], 25 if lit > 0.95 else 12)
    for s in (-1, 1):
        o = s * (gap + w * 0.6)
        layer(im, [(c[0], c[1] + o - w), (e[0] - 16, e[1] + o - w), (e[0] + 8, e[1] + o - w * 0.5), (e[0] + 8, e[1] + o + w * 0.5), (e[0] - 16, e[1] + o + w), (c[0], c[1] + o + w)],
              tuple(int(v * lit) for v in WHITE), tuple(int(v * lit) for v in SHADE))


def build(q):
    im = clean(); L = {"a": 1.0, "b": 0.95, "c": 0.74}[q]; back = (104, 105, 110)
    if q == "b":
        P = ((165, 50, 0.55), (62, 62, 1.0), (-62, 62, 0.95))
        ring(im, 0.0, 104, L, back, 0.05)
        for a, r, lit in P: pair(im, math.radians(a), r, L, 0.05, 0.98, lit)
        ring(im, 0.80, 112, L, th=0.045)
        for a, r, lit in P: pair(im, math.radians(a), r, L, 0.845, 0.99, lit, fill=False)
    else:
        r, w, f = (72, 24, 40) if q == "a" else (90, 31, 52); arms = (118, 180, 242, 62, -62)
        ring(im, 0.0, r + w + 6, L, back, 0.05)
        for a in arms[:3]: arm(im, math.radians(a), r, w, L, lit=0.5)
        energy(im, [at(0.07, 0, 0, L), at(0.80, 0, 0, L)], 50 if q == "a" else 66)
        for a in arms[3:]: arm(im, math.radians(a), r, w, L)
        ring(im, 0.86, r + w + 8, L, th=0.05, hole=0.5)
        for a in arms: arm(im, math.radians(a), r, w * 0.9, L, 0.90, 1.0, 0.6 if a in arms[:3] else 1.0)
    im.save(os.path.join(H, "raw", f"mini_front_{q}.jpg"), quality=95)


for q in "abc": build(q)
