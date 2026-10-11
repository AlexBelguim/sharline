"""Procedural textures for Rain's ship interior (style A, "lived-in explorer"). No GPU, no ComfyUI.

Run:  python assets/maps/ship/make_ship_textures.py
Writes PNGs into assets/maps/ship/textures/ (the Blender build embeds them in ship_interior.glb).

Every screen is a placeholder made of glyphs only: pills, bars, circles and simple pictograms. There is no real
text anywhere. The game draws the real console UI in screen space (LAYOUT.md section 3).
"""
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = Path(__file__).resolve().parent / "textures"

# Game palette (sRGB 0-255): cream, sage, clay, slate, honey, violet accent.
CREAM = (240, 232, 212)
CREAM_D = (222, 211, 186)
WHITE = (252, 248, 238)
SAGE = (176, 192, 162)
SAGE_D = (122, 144, 112)
SAGE_DD = (86, 106, 80)
CLAY = (198, 112, 82)
CLAY_L = (226, 166, 136)
SLATE = (70, 78, 90)
SLATE_L = (132, 140, 150)
HONEY = (210, 146, 78)
VIOLET = (124, 82, 226)
VIOLET_L = (176, 150, 240)


# ============================================================================================== noise
def tile_noise(size, cells, seed, octaves=4, persistence=0.5):
    """Tileable fractal value noise in [0, 1], shape (size, size). `cells` = (cx, cy) lattice of the first octave."""
    rng = np.random.default_rng(seed)
    out = np.zeros((size, size))
    amp, total = 1.0, 0.0
    cx, cy = cells
    for _ in range(octaves):
        grid = rng.random((cy, cx))
        ys = np.arange(size) * cy / size
        xs = np.arange(size) * cx / size
        y0 = np.floor(ys).astype(int)
        x0 = np.floor(xs).astype(int)
        fy = ys - y0
        fx = xs - x0
        fy = fy * fy * (3 - 2 * fy)
        fx = fx * fx * (3 - 2 * fx)
        y1 = (y0 + 1) % cy
        x1 = (x0 + 1) % cx
        a = grid[np.ix_(y0, x0)]
        b = grid[np.ix_(y0, x1)]
        c = grid[np.ix_(y1, x0)]
        d = grid[np.ix_(y1, x1)]
        top = a + (b - a) * fx[None, :]
        bot = c + (d - c) * fx[None, :]
        out += amp * (top + (bot - top) * fy[:, None])
        total += amp
        amp *= persistence
        cx *= 2
        cy *= 2
    return out / total


def save(img, name):
    OUT.mkdir(parents=True, exist_ok=True)
    img.save(OUT / name, optimize=True)
    print("wrote", name, img.size)


# ============================================================================================== wood
def wood_grain(size=1024):
    """Stylized honey wood: soft long grain along V (image Y), painted-flat, tileable. Colour, mean about honey."""
    warp = tile_noise(size, (3, 1), 11, 3)
    fine = tile_noise(size, (48, 4), 12, 3)
    streak = tile_noise(size, (96, 3), 13, 2)
    x = np.arange(size)[None, :] / size
    rings = (x * 9.0 + warp * 2.4 + fine * 0.10) % 1.0
    band = np.abs(rings - 0.5) * 2.0                      # 0 at the ring centre, 1 at the edge
    band = band ** 2.2
    tone = 0.62 + 0.30 * band + 0.10 * (streak - 0.5) + 0.06 * (tile_noise(size, (6, 2), 14, 3) - 0.5)
    tone = np.clip(tone, 0, 1)
    light = np.array([226, 172, 112]) / 255.0
    dark = np.array([164, 104, 62]) / 255.0
    rgb = dark[None, None, :] + (light - dark)[None, None, :] * tone[:, :, None]
    img = Image.fromarray((np.clip(rgb, 0, 1) * 255).astype(np.uint8), "RGB")
    save(img, "wood_honey.png")


def deck_plate(size=512):
    """Painted slate deck plate: a faint diamond tread and soft paint mottling, neutral grey (tinted in Blender)."""
    n = tile_noise(size, (4, 4), 21, 4)
    yy, xx = np.mgrid[0:size, 0:size] / size
    k = 16
    u = (xx + yy) * k % 1.0
    v = (xx - yy) * k % 1.0
    lug = ((np.abs(u - 0.5) < 0.09) & (np.abs(v - 0.5) < 0.32)) | ((np.abs(v - 0.5) < 0.09) & (np.abs(u - 0.5) < 0.32))
    g = 0.62 + 0.10 * (n - 0.5) + 0.10 * lug
    img = Image.fromarray((np.clip(g, 0, 1) * 255).astype(np.uint8), "L").convert("RGB")
    save(img, "deck_plate.png")


# ============================================================================================== drawing helpers
class Canvas:
    """Draw at 2x and downsample, so edges are smooth."""

    def __init__(self, w, h, bg):
        self.s = 2
        self.w, self.h = w, h
        self.img = Image.new("RGB", (w * 2, h * 2), bg)
        self.d = ImageDraw.Draw(self.img)

    def S(self, *v):
        return [int(round(a * self.s)) for a in v]

    def rr(self, x0, y0, x1, y1, r, fill, outline=None, width=0):
        self.d.rounded_rectangle(self.S(x0, y0, x1, y1), radius=r * self.s, fill=fill, outline=outline,
                                 width=int(width * self.s))

    def circ(self, cx, cy, r, fill=None, outline=None, width=0):
        self.d.ellipse(self.S(cx - r, cy - r, cx + r, cy + r), fill=fill, outline=outline, width=int(width * self.s))

    def ell(self, cx, cy, rx, ry, outline, width):
        self.d.ellipse(self.S(cx - rx, cy - ry, cx + rx, cy + ry), outline=outline, width=int(width * self.s))

    def poly(self, pts, fill):
        self.d.polygon([tuple(self.S(*p)) for p in pts], fill=fill)

    def line(self, pts, fill, width):
        self.d.line([tuple(self.S(*p)) for p in pts], fill=fill, width=int(width * self.s), joint="curve")

    def done(self):
        return self.img.resize((self.w, self.h), Image.LANCZOS)


def icon(c, kind, cx, cy, r, col):
    """Small pictograms (no letters): the console tabs and the door plates."""
    if kind == "play":       # a planet with a ring
        c.circ(cx, cy, r * 0.55, fill=col)
        c.ell(cx, cy, r * 1.0, r * 0.38, col, r * 0.16)
    elif kind == "loadout":  # a halo over a head
        c.ell(cx, cy - r * 0.62, r * 0.62, r * 0.22, col, r * 0.16)
        c.circ(cx, cy + r * 0.05, r * 0.32, fill=col)
        c.rr(cx - r * 0.62, cy + r * 0.42, cx + r * 0.62, cy + r * 0.95, r * 0.3, col)
    elif kind == "friends":  # two heads
        for dx in (-0.38, 0.38):
            c.circ(cx + dx * r, cy - r * 0.2, r * 0.28, fill=col)
            c.rr(cx + dx * r - r * 0.42, cy + r * 0.22, cx + dx * r + r * 0.42, cy + r * 0.8, r * 0.25, col)
    elif kind == "history":  # a clock
        c.circ(cx, cy, r * 0.85, outline=col, width=r * 0.16)
        c.line([(cx, cy - r * 0.5), (cx, cy), (cx + r * 0.4, cy + r * 0.2)], col, r * 0.16)
    elif kind == "settings":  # a cog
        for k in range(8):
            a = k * math.pi / 4
            c.circ(cx + math.cos(a) * r * 0.72, cy + math.sin(a) * r * 0.72, r * 0.2, fill=col)
        c.circ(cx, cy, r * 0.62, fill=col)
        c.circ(cx, cy, r * 0.26, fill=CREAM)
    elif kind == "quit":     # a power symbol
        c.d.arc(c.S(cx - r * 0.8, cy - r * 0.75, cx + r * 0.8, cy + r * 0.85), 300, 240, fill=col, width=int(r * 0.32))
        c.line([(cx, cy - r * 0.95), (cx, cy - r * 0.05)], col, r * 0.18)
    elif kind == "bed":
        c.rr(cx - r, cy, cx + r, cy + r * 0.45, r * 0.12, col)
        c.rr(cx - r, cy - r * 0.55, cx - r * 0.75, cy + r * 0.8, r * 0.1, col)
        c.circ(cx - r * 0.42, cy - r * 0.2, r * 0.22, fill=col)
        c.rr(cx - r * 0.15, cy - r * 0.36, cx + r, cy + r * 0.05, r * 0.15, col)
    elif kind == "cup":
        c.rr(cx - r * 0.6, cy - r * 0.5, cx + r * 0.35, cy + r * 0.7, r * 0.18, col)
        c.d.arc(c.S(cx + r * 0.1, cy - r * 0.3, cx + r * 0.85, cy + r * 0.35), 270, 90, fill=col, width=int(r * 0.2))
        for dx in (-0.35, 0.05):
            c.line([(cx + dx * r, cy - r * 0.7), (cx + dx * r + r * 0.12, cy - r * 0.95)], col, r * 0.12)
    elif kind == "leaf":
        c.poly([(cx - r * 0.8, cy + r * 0.8), (cx - r * 0.6, cy - r * 0.2), (cx, cy - r * 0.85), (cx + r * 0.8, cy - r * 0.8),
                (cx + r * 0.6, cy), (cx, cy + r * 0.6)], col)
        c.line([(cx - r * 0.85, cy + r * 0.85), (cx + r * 0.5, cy - r * 0.5)], CREAM, r * 0.1)
    elif kind == "wrench":
        c.line([(cx - r * 0.6, cy + r * 0.6), (cx + r * 0.25, cy - r * 0.25)], col, r * 0.3)
        c.circ(cx + r * 0.42, cy - r * 0.42, r * 0.42, fill=col)
        c.circ(cx + r * 0.6, cy - r * 0.6, r * 0.2, fill=CREAM)
    elif kind == "hanger":
        c.line([(cx - r * 0.9, cy + r * 0.5), (cx, cy - r * 0.2), (cx + r * 0.9, cy + r * 0.5), (cx - r * 0.9, cy + r * 0.5)],
               col, r * 0.16)
        c.d.arc(c.S(cx - r * 0.25, cy - r * 0.85, cx + r * 0.25, cy - r * 0.2), 180, 90, fill=col, width=int(r * 0.15))
    elif kind == "drop":     # a capsule under an arrow (the hatch)
        c.rr(cx - r * 0.4, cy, cx + r * 0.4, cy + r * 0.95, r * 0.4, col)
        c.poly([(cx - r * 0.5, cy - r * 0.55), (cx + r * 0.5, cy - r * 0.55), (cx, cy - r * 0.05)], col)
        c.line([(cx, cy - r * 0.95), (cx, cy - r * 0.45)], col, r * 0.18)
    elif kind == "target":
        for rr_, w in ((0.9, 0.14), (0.55, 0.14)):
            c.circ(cx, cy, r * rr_, outline=col, width=r * w)
        c.circ(cx, cy, r * 0.2, fill=col)
    elif kind == "star":
        pts = []
        for k in range(10):
            a = -math.pi / 2 + k * math.pi / 5
            rad = r * (0.95 if k % 2 == 0 else 0.42)
            pts.append((cx + math.cos(a) * rad, cy + math.sin(a) * rad))
        c.poly(pts, col)
    elif kind == "wash":     # a droplet
        c.circ(cx, cy + r * 0.25, r * 0.55, fill=col)
        c.poly([(cx - r * 0.5, cy + r * 0.05), (cx + r * 0.5, cy + r * 0.05), (cx, cy - r * 0.9)], col)


def bar(c, x, y, w, h=None, col=SLATE_L):
    h = h or 14
    c.rr(x, y, x + w, y + h, h / 2, col)


def navbar(c, W, active, y=26, h=74):
    tabs = ["play", "loadout", "friends", "history", "settings", "quit"]
    pad = 26
    gap = 14
    tw = (W - 2 * pad - gap * 5) / 6
    for i, t in enumerate(tabs):
        x0 = pad + i * (tw + gap)
        on = i == active
        c.rr(x0, y, x0 + tw, y + h, 22, WHITE if on else CREAM_D)
        icon(c, t, x0 + 46, y + h / 2, 20, VIOLET if on else SLATE_L)
        bar(c, x0 + 82, y + h / 2 - 8, tw - 120, 16, VIOLET_L if on else SLATE_L)
        if on:
            c.rr(x0 + 26, y + h - 12, x0 + tw - 26, y + h - 4, 4, VIOLET)
    return y + h


def blob(c, cx, cy, r, seed, col):
    """An invented continent: a lumpy closed blob (never a real coastline)."""
    rng = np.random.default_rng(seed)
    k = rng.random(5) * 2 * math.pi
    a = rng.random(5) * 0.35
    pts = []
    for i in range(48):
        t = i / 48 * 2 * math.pi
        rad = r * (1 + sum(a[j] * math.sin((j + 2) * t + k[j]) for j in range(5)) * 0.5)
        pts.append((cx + math.cos(t) * rad, cy + math.sin(t) * rad * 0.8))
    c.poly(pts, col)


def starmap(c, x0, y0, x1, y1, seed=3):
    c.rr(x0, y0, x1, y1, 36, SAGE)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    R = min(x1 - x0, y1 - y0) * 0.24
    for k, s in enumerate((1.45, 1.9, 2.4)):
        c.ell(cx, cy, R * s, R * s * 0.92, CREAM_D, 3)
    c.circ(cx, cy, R, fill=(96, 124, 150))
    c.circ(cx, cy, R, outline=WHITE, width=5)
    blob(c, cx - R * 0.25, cy - R * 0.2, R * 0.45, seed, CREAM)
    blob(c, cx + R * 0.35, cy + R * 0.35, R * 0.25, seed + 1, CREAM)
    blob(c, cx + R * 0.45, cy - R * 0.45, R * 0.12, seed + 2, CREAM)
    rng = np.random.default_rng(seed)
    for k, (s, ang, rad, col) in enumerate(((1.45, 200, 0.16, WHITE), (1.9, 330, 0.22, (230, 236, 244)),
                                              (2.4, 40, 0.18, (226, 196, 140)), (1.9, 120, 0.14, (150, 156, 150)))):
        a = math.radians(ang)
        c.circ(cx + math.cos(a) * R * s, cy + math.sin(a) * R * s * 0.92, R * rad, fill=col, outline=SLATE, width=3)
    for _ in range(26):
        sx = x0 + 30 + rng.random() * (x1 - x0 - 60)
        sy = y0 + 30 + rng.random() * (y1 - y0 - 60)
        if math.hypot(sx - cx, sy - cy) < R * 1.1:
            continue
        r = 3 + rng.random() * 4
        c.poly([(sx, sy - r * 2), (sx + r * 0.5, sy - r * 0.5), (sx + r * 2, sy), (sx + r * 0.5, sy + r * 0.5), (sx, sy + r * 2),
                (sx - r * 0.5, sy + r * 0.5), (sx - r * 2, sy), (sx - r * 0.5, sy - r * 0.5)], WHITE)
    # the selected destination marker (violet)
    a = math.radians(330)
    mx, my = cx + math.cos(a) * R * 1.9, cy + math.sin(a) * R * 1.9 * 0.92
    c.circ(mx, my, R * 0.36, outline=VIOLET, width=6)


def card_column(c, x0, y0, x1, y1, rows=3, button=CLAY):
    h = (y1 - y0 - 24 * rows) / (rows + 1.4)
    y = y0
    for i in range(rows):
        c.rr(x0, y, x1, y + h, 26, CREAM_D)
        c.circ(x0 + 40, y + h / 2, 18, fill=SLATE_L)
        bar(c, x0 + 76, y + h / 2 - 9, (x1 - x0) * (0.55 - 0.08 * i), 18)
        y += h + 24
    c.rr(x0, y, x1, y1, 30, button)
    bar(c, x0 + (x1 - x0) * 0.3, (y + y1) / 2 - 10, (x1 - x0) * 0.4, 20, CLAY_L)


def screen_flight():
    W, H = 1600, 900
    c = Canvas(W, H, CREAM)
    y = navbar(c, W, 0) + 26
    starmap(c, 26, y, W * 0.62, H - 26)
    card_column(c, W * 0.62 + 26, y, W - 26, H - 26)
    save(c.done(), "screen_flight.png")


def screen_comms():
    W, H = 1600, 960
    c = Canvas(W, H, CREAM)
    y = navbar(c, W, 2) + 26
    x1 = W * 0.58
    rows = 6
    rh = (H - 26 - y - 14 * (rows - 1)) / rows
    status = [SAGE_D, VIOLET, SAGE_D, SLATE_L, SLATE_L, SLATE_L]
    for i in range(rows):
        yy = y + i * (rh + 14)
        c.rr(26, yy, x1, yy + rh, 24, WHITE if i == 1 else CREAM_D)
        c.circ(26 + rh / 2 + 8, yy + rh / 2, rh * 0.32, fill=[SAGE, CLAY_L, HONEY, SAGE_D, SLATE_L, CLAY][i])
        bar(c, 26 + rh + 30, yy + rh * 0.3, 260 - i * 18, 18, SLATE)
        bar(c, 26 + rh + 30, yy + rh * 0.58, 180, 14, SLATE_L)
        c.circ(x1 - 40, yy + rh / 2, 12, fill=status[i])
    # the selected friend card
    c.rr(x1 + 26, y, W - 26, H - 26, 32, SAGE)
    cx = (x1 + W) / 2
    c.circ(cx, y + 150, 92, fill=CLAY_L)
    c.ell(cx, y + 42, 80, 22, VIOLET, 8)
    bar(c, cx - 150, y + 270, 300, 24, WHITE)
    bar(c, cx - 100, y + 312, 200, 16, SAGE_DD)
    for k in range(3):
        c.rr(x1 + 70, y + 370 + k * 70, W - 70, y + 420 + k * 70, 18, CREAM)
        bar(c, x1 + 100, y + 388 + k * 70, 220 - k * 40, 14, SLATE_L)
    c.rr(x1 + 70, H - 140, W - 70, H - 60, 28, CLAY)
    bar(c, cx - 90, H - 108, 180, 18, CLAY_L)
    save(c.done(), "screen_comms.png")


def screen_log():
    W, H = 1600, 960
    c = Canvas(W, H, CREAM)
    y = navbar(c, W, 3) + 26
    # a sparkline chart
    c.rr(26, y, W - 26, y + 230, 28, SAGE)
    rng = np.random.default_rng(5)
    pts = []
    for i in range(24):
        pts.append((70 + i * (W - 140) / 23, y + 190 - 120 * (0.3 + 0.6 * rng.random() * (0.4 + i / 40))))
    c.line(pts, WHITE, 6)
    for p in pts[::4]:
        c.circ(p[0], p[1], 9, fill=VIOLET)
    yy = y + 256
    rows = 5
    rh = (H - 26 - yy - 12 * (rows - 1)) / rows
    for i in range(rows):
        r0 = yy + i * (rh + 12)
        c.rr(26, r0, W - 26, r0 + rh, 22, CREAM_D)
        c.rr(46, r0 + 14, 46 + rh * 1.6, r0 + rh - 14, 14, [SAGE_D, CLAY, SAGE_D, SAGE_D, CLAY][i])
        bar(c, 90 + rh * 1.6, r0 + rh / 2 - 9, 320, 18, SLATE)
        for k in range(4):
            c.circ(W - 380 + k * 80, r0 + rh / 2, 14, fill=SLATE_L if (i + k) % 3 else VIOLET_L)
    save(c.done(), "screen_log.png")


def screen_settings():
    W, H = 800, 600
    c = Canvas(W, H, CREAM)
    c.rr(16, 16, W - 16, 86, 22, CREAM_D)
    icon(c, "settings", 60, 51, 22, VIOLET)
    bar(c, 100, 43, 200, 16, SLATE_L)
    for i in range(5):
        y = 116 + i * 92
        bar(c, 40, y + 20, 180, 16, SLATE)
        if i % 2 == 0:
            c.rr(300, y + 14, W - 50, y + 42, 14, CREAM_D)
            c.rr(300, y + 14, 300 + (W - 350) * (0.35 + 0.15 * i), y + 42, 14, SAGE_D)
            c.circ(300 + (W - 350) * (0.35 + 0.15 * i), y + 28, 20, fill=WHITE, outline=SAGE_DD, width=4)
        else:
            on = i == 1
            c.rr(W - 160, y + 6, W - 50, y + 50, 22, VIOLET if on else SLATE_L)
            c.circ(W - 72 if on else W - 138, y + 28, 18, fill=WHITE)
    save(c.done(), "screen_settings.png")


def screen_locker():
    W, H = 720, 1080
    c = Canvas(W, H, CREAM)
    c.rr(20, 20, W - 20, 100, 24, CREAM_D)
    icon(c, "loadout", 70, 60, 26, VIOLET)
    bar(c, 120, 52, 240, 18, SLATE_L)
    # a halo ring and three weight pips
    c.rr(20, 120, W - 20, 400, 30, SAGE)
    c.ell(W / 2, 220, 190, 56, WHITE, 14)
    c.ell(W / 2, 220, 190, 56, VIOLET, 5)
    for k in range(3):
        c.rr(W / 2 - 150 + k * 110, 320, W / 2 - 70 + k * 110, 350, 12, WHITE if k < 2 else SAGE_D)
    # slots
    for k in range(4):
        y = 424 + k * 150
        c.rr(20, y, W - 20, y + 130, 26, CREAM_D)
        c.rr(44, y + 22, 264, y + 108, 18, SLATE_L if k else SLATE)
        bar(c, 290, y + 44, 260 - k * 30, 18, SLATE)
        bar(c, 290, y + 76, 180, 14, SLATE_L)
    c.rr(20, H - 70, W - 20, H - 20, 24, CLAY)
    save(c.done(), "screen_locker.png")


def screen_gauges():
    W, H = 1024, 512
    c = Canvas(W, H, (52, 60, 70))
    for k in range(3):
        cx, cy = 150 + k * 260, 190
        c.circ(cx, cy, 104, fill=(40, 46, 54))
        c.d.arc(c.S(cx - 90, cy - 90, cx + 90, cy + 90), 135, 405, fill=SLATE_L, width=14 * 2)
        c.d.arc(c.S(cx - 90, cy - 90, cx + 90, cy + 90), 135, 135 + [160, 220, 90][k], fill=[SAGE, HONEY, VIOLET_L][k],
                width=14 * 2)
        c.circ(cx, cy, 20, fill=CREAM)
    for k in range(6):
        x = 860 + (k % 2) * 70
        y = 70 + (k // 2) * 100
        c.rr(x, y, x + 50, y + 70, 14, [SAGE, CLAY, HONEY, SAGE_D, VIOLET_L, CREAM][k])
    for k in range(5):
        y = 360 + k * 26
        c.rr(40, y, W - 40, y + 14, 7, (40, 46, 54))
        c.rr(40, y, 40 + (W - 80) * [0.7, 0.45, 0.85, 0.3, 0.6][k], y + 14, 7, [SAGE, SAGE_D, HONEY, CLAY_L, SAGE][k])
    save(c.done(), "screen_gauges.png")


def door_signs():
    """A 4 x 3 atlas of door plates: cream pictograms on slate, no letters."""
    kinds = ["star", "cup", "bed", "wash", "hanger", "wrench", "leaf", "drop", "target", "play", "friends", "history"]
    cell = 256
    c = Canvas(cell * 4, cell * 3, SLATE)
    for i, k in enumerate(kinds):
        x0 = (i % 4) * cell
        y0 = (i // 4) * cell
        c.rr(x0 + 10, y0 + 10, x0 + cell - 10, y0 + cell - 10, 40, SLATE)
        c.rr(x0 + 22, y0 + 22, x0 + cell - 22, y0 + cell - 22, 32, (84, 94, 106))
        icon(c, k, x0 + cell / 2, y0 + cell / 2, 70, CREAM)
    save(c.done(), "door_signs.png")


def target_face():
    W = 768
    c = Canvas(W, W, CREAM)
    cx = W / 2
    rings = [(0.49, CREAM), (0.47, SLATE), (0.42, CREAM), (0.34, CLAY), (0.27, CREAM), (0.19, SLATE), (0.12, CREAM),
             (0.06, CLAY)]
    for r, col in rings:
        c.circ(cx, cx, W * r, fill=col)
    for r in (0.40, 0.30, 0.23, 0.155):
        c.circ(cx, cx, W * r, outline=(120, 110, 96), width=2)
    # a few cosmetic shot marks from earlier sessions
    rng = np.random.default_rng(7)
    for _ in range(9):
        a = rng.random() * 2 * math.pi
        r = W * (0.04 + rng.random() * 0.25)
        c.circ(cx + math.cos(a) * r, cx + math.sin(a) * r, 6, fill=(40, 36, 32))
    save(c.done(), "target_face.png")


def rug_runner():
    """A woven runner: sage, clay and cream bands with a fine weave, tileable along V."""
    W, H = 512, 1024
    img = np.zeros((H, W, 3))
    bands = [(0.00, CREAM), (0.10, SAGE_D), (0.16, CREAM), (0.22, CLAY), (0.36, CREAM_D), (0.64, CLAY), (0.78, CREAM),
             (0.84, SAGE_D), (0.90, CREAM)]
    xs = np.arange(W) / W
    for x0, col in bands:
        img[:, xs >= x0] = np.array(col) / 255.0
    # cross bands every 1/4 of the length (tileable)
    ys = np.arange(H) / H
    cross = (np.abs(((ys * 4) % 1.0) - 0.5) < 0.035)
    img[cross, :] = img[cross, :] * 0.55 + np.array(HONEY) / 255.0 * 0.45
    yy, xx = np.mgrid[0:H, 0:W]
    weave = 0.92 + 0.08 * (((xx // 3) + (yy // 3)) % 2)
    n = tile_noise(512, (8, 8), 31, 3)
    n = np.tile(n, (2, 1))
    img = img * weave[:, :, None] * (0.94 + 0.12 * n[:, :, None])
    save(Image.fromarray((np.clip(img, 0, 1) * 255).astype(np.uint8), "RGB"), "rug_runner.png")


def pegboard():
    W = 512
    base = np.array(Image.open(OUT / "wood_honey.png").convert("RGB").resize((W, W))) / 255.0
    yy, xx = np.mgrid[0:W, 0:W]
    pitch = W / 16
    d = np.hypot((xx % pitch) - pitch / 2, (yy % pitch) - pitch / 2)
    hole = np.clip((d - 5.5) / 1.5, 0, 1)
    rim = 1 - 0.12 * np.exp(-((d - 7.5) ** 2) / 3.0)
    img = base * rim[:, :, None]
    img = img * hole[:, :, None] + (1 - hole[:, :, None]) * np.array([0.10, 0.07, 0.05])
    save(Image.fromarray((np.clip(img, 0, 1) * 255).astype(np.uint8), "RGB"), "pegboard.png")


def keepsakes_photo():
    """A framed snapshot for the log shelf: an abstract landscape with two figures, no text."""
    W, H = 384, 288
    c = Canvas(W, H, (150, 186, 214))
    c.rr(0, H * 0.55, W, H, 0, (122, 150, 104))
    c.poly([(0, H * 0.6), (W * 0.3, H * 0.32), (W * 0.55, H * 0.58)], (110, 120, 132))
    c.poly([(W * 0.4, H * 0.6), (W * 0.72, H * 0.25), (W, H * 0.6)], (96, 106, 118))
    c.circ(W * 0.82, H * 0.2, 26, fill=(252, 244, 220))
    for x, col in ((0.38, CLAY), (0.52, SAGE_D)):
        c.circ(W * x, H * 0.6, 16, fill=col)
        c.rr(W * x - 20, H * 0.66, W * x + 20, H * 0.92, 12, col)
    save(c.done(), "photo_snapshot.png")


def soft_details():
    """Softer copies of the shared art/textures detail images (same mean, less contrast): the ship's fabrics and paint
    read as painted-flat at room scale instead of grainy."""
    src = OUT.parents[3] / "art" / "textures"
    for name, keep in (("fabric_soft", .35), ("fabric_ripstop", .45), ("worn_paint", .45), ("polymer_stipple", .4),
                       ("brushed_metal", .6)):
        im = np.asarray(Image.open(src / (name + ".png")).convert("RGB")).astype(np.float64)
        mean = im.reshape(-1, 3).mean(0)
        out = mean + (im - mean) * keep
        save(Image.fromarray(np.clip(out, 0, 255).astype(np.uint8), "RGB").resize((512, 512), Image.LANCZOS),
             name + "_s.png")


if __name__ == "__main__":
    soft_details()
    wood_grain()
    deck_plate()
    screen_flight()
    screen_comms()
    screen_log()
    screen_settings()
    screen_locker()
    screen_gauges()
    door_signs()
    target_face()
    rug_runner()
    pegboard()
    keepsakes_photo()
