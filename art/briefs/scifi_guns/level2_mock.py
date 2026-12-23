"""Mock-ups of the level 2 guns, right above today's guns: off-white hull shells over dark frames, one painted vermilion waterline, ordinary gun outlines (level2_NOTES.md).
Every part is a small height map lit from above, so the shells have real volume before the generator (level2_prompts.py) finishes them.
  python level2_mock.py [pistol smg rifle shotgun sniper heavy] [--sheet out.jpg]  -> raw/level2_<type>.jpg; the sheet adds all outlines at small size"""
import os
import sys
import numpy as np
from scipy.ndimage import distance_transform_edt, gaussian_filter
ARGS = sys.argv[1:]
H = os.path.dirname(os.path.abspath(__file__))
_s = open(os.path.join(H, "smg_mock2.py"), encoding="utf-8").read()                       # canvas size, background and flow() of the orb mock-ups
exec(compile(_s[:_s.index("THUMB2 =")], "smg_mock2.py", "exec"), globals())
Q = 2                                                                                      # drawn at twice the size
SHELL, FRAME, GRIP, STEEL, DEEP, RED = (226, 222, 212), (84, 87, 94), (62, 64, 70), (122, 125, 131), (17, 18, 21), (212, 64, 36)
LIGHT = np.array([-0.22, -0.72, 0.66]); LIGHT /= np.linalg.norm(LIGHT)
HALF = LIGHT + (0, 0, 1); HALF /= np.linalg.norm(HALF)


def rnd(p, r=8, closed=True):
    """Points (x, y) or (x, y, radius): straight edges with every corner turned into a curve; a big radius gives a long sweep."""
    o, n = [], len(p)
    for i, q in enumerate(p):
        b = np.array(q[:2], float); k = q[2] if len(q) > 2 else r
        if not closed and i in (0, n - 1): o.append(tuple(b)); continue
        a, c = np.array(p[i - 1][:2], float), np.array(p[(i + 1) % n][:2], float); la, lc = np.linalg.norm(a - b), np.linalg.norm(c - b)
        s, e = b + (a - b) / la * min(k, la * .5), b + (c - b) / lc * min(k, lc * .5)
        o += [tuple((1 - t) ** 2 * s + 2 * t * (1 - t) * b + t * t * e) for t in np.linspace(0, 1, 2 if k < 1 else 12)]
    return o


def ribbon(p, w0, w1, r=30):
    """A band along a line, from width w0 to w1."""
    c = np.array(rnd(p, r, False)); d = np.gradient(c, axis=0); d /= np.linalg.norm(d, axis=1)[:, None] + 1e-9
    n = np.stack([-d[:, 1], d[:, 0]], 1); s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))]; w = (w0 + (w1 - w0) * s / s[-1])[:, None] / 2
    return [tuple(q) for q in np.r_[c + n * w, (c - n * w)[::-1]]]


def stripe(p, w0, w1, r=30):
    """The painted waterline: just above the lower edge of a hull, thinner toward the front."""
    return ribbon([(x, y - 6) for x, y in p], w0, w1, r), RED


class Gun:
    def __init__(self):
        self.rgb = np.array(BACK.resize((W * Q, HH * Q)), float); self.a = np.zeros((HH * Q, W * Q))

    def raster(self, poly, box, f=2):
        x0, y0, x1, y1 = box; m = Image.new("L", ((x1 - x0) * f, (y1 - y0) * f))
        ImageDraw.Draw(m).polygon([((x * Q - x0) * f, (y * Q - y0) * f) for x, y in poly], fill=255)
        return np.asarray(m.resize((x1 - x0, y1 - y0), Image.BOX), float) / 255

    def part(self, poly, col, bevel=9, round_=0.0, crease=None, up=0.0, down=0.0, holes=(), raised=(), cuts=(), seams=(), paint=(), axis=None, gloss=.25, shadow=.6):
        """crease = a line of points: the side of the shell leans back above it (up) and under below it (down). axis = (y, r) or (y0, r0, y1, r1): a round tube.
        raised = (outline, height); cuts = dark recesses; seams = thin grooves; paint = (outline, colour)."""
        p = np.array(poly) * Q; pad = 30
        box = (max(int(p[:, 0].min()) - pad, 0), max(int(p[:, 1].min()) - pad, 0), min(int(p[:, 0].max()) + pad, W * Q), min(int(p[:, 1].max()) + pad, HH * Q))
        x0, y0, x1, y1 = box; m = self.raster(poly, box)
        for h in holes: m *= 1 - self.raster(h, box)
        yy, xx = np.mgrid[y0:y1, x0:x1].astype(float)
        if axis:
            ya, ra, yb, rb = axis if len(axis) == 4 else axis * 2; t = np.clip((xx / Q - np.array(poly)[:, 0].min()) / np.ptp(np.array(poly)[:, 0]), 0, 1)
            h = np.sqrt(np.clip(((ra + (rb - ra) * t) * Q) ** 2 - (yy - (ya + (yb - ya) * t) * Q) ** 2, 4, None))
        else:
            d = gaussian_filter(distance_transform_edt(m > .5), 2.2); b = bevel * Q; u = np.clip(d / b, 0, 1); h = b * (u * (1 - round_) + np.sin(u * np.pi / 2) * round_) * .9
        if crease:
            c = np.array(rnd(crease, 40, False)) * Q; yc = np.interp(xx[0], c[:, 0], c[:, 1])[None, :]; h = h - up * np.clip(yc - yy, 0, None) - down * np.clip(yy - yc, 0, None)
        for r, z in raised: h = h + np.sign(z) * np.clip(distance_transform_edt(self.raster(r, box) > .5), 0, abs(z) * Q)
        alb = np.ones(m.shape + (3,)) * np.array(col, float)
        for r, c in paint: k = self.raster(r, box)[..., None]; alb = alb * (1 - k) + np.array(c, float) * k
        for r in cuts: k = self.raster(r, box); h = h - 3 * Q * gaussian_filter(k, 1.2); alb = alb * (1 - k[..., None]) + np.array(DEEP, float) * k[..., None]
        for s in seams: k = self.raster(ribbon(s, 2.2, 2.2, 14), box); h = h - 2.2 * gaussian_filter(k, .8); alb = alb * (1 - .62 * k[..., None])
        h = gaussian_filter(h, 1.3); gy, gx = np.gradient(h); n = np.stack([-gx, -gy, np.ones_like(h)], -1); n /= np.linalg.norm(n, axis=-1, keepdims=True)
        lit = .34 + .80 * np.clip(n @ LIGHT, 0, None) + .10 * np.clip(n[..., 1], 0, None); fall = 1.05 - .20 * np.clip((yy - p[:, 1].min()) / max(np.ptp(p[:, 1]), 1), 0, 1)
        out = alb * (lit * fall)[..., None] + 255 * gloss * (np.clip(n @ HALF, 0, None) ** 42)[..., None] * np.array([.42, .44, .48])
        out = out + 26 * np.clip(1 - n[..., 2:], 0, 1) * np.array([.8, .95, 1.25])                       # a cool rim, so dark parts stand off the background
        R_, A = self.rgb[y0:y1, x0:x1], self.a[y0:y1, x0:x1]
        s = np.clip(shadow * gaussian_filter(np.roll(m, (5 * Q, 1 * Q), (0, 1)), 5 * Q) + .55 * gaussian_filter(m, 1.6 * Q), 0, .9) * A
        R_ *= (1 - s)[..., None]; R_[:] = R_ * (1 - m[..., None]) + out * m[..., None]; A[:] = np.maximum(A, m)

    # -- small shared parts
    def tube(self, x0, x1, y, r, col=STEEL, r1=None, **k):
        r1 = r if r1 is None else r1; self.part([(x0, y - r), (x1, y - r1), (x1, y + r1), (x0, y + r)], col, axis=(y, r, y, r1), gloss=.35, **k)

    def screw(self, *at, r=5.5):
        for x, y in at:
            c = lambda q: [(x + q * np.cos(t), y + q * np.sin(t)) for t in np.linspace(0, 2 * np.pi, 24, endpoint=False)]
            self.part(c(r), (96, 97, 101), 2, shadow=.2, cuts=([(x + r * .5 * np.cos(t), y + r * .5 * np.sin(t)) for t in np.linspace(0, 2 * np.pi, 6, endpoint=False)],))

    def lever(self, x, y, k=1.0):
        """The safety, where the thumb finds it."""
        self.part(rnd([(x - 9 * k, y - 7 * k), (x + 30 * k, y - 3 * k), (x + 30 * k, y + 4 * k), (x - 9 * k, y + 7 * k)], 5), STEEL, 4, .6, shadow=.4); self.screw((x, y), r=8 * k)

    def rail(self, x0, x1, y, tooth=17, hgt=9):
        """A short toothed mount for sights; y = its foot."""
        o = [(x0, y), (x0 + 4, y - hgt * .5)]; x = x0 + 8
        while x + tooth * .6 < x1 - 6: o += [(x, y - hgt * .5), (x + 1, y - hgt), (x + tooth * .55, y - hgt), (x + tooth * .55 + 1, y - hgt * .5)]; x += tooth
        self.part(o + [(x1 - 4, y - hgt * .5), (x1, y)], GRIP, 2, shadow=.3)

    def trigger(self, x, y, k=1.0):
        self.part(flow([(x - 7 * k, y), (x - 7 * k, y), (x + 8 * k, y), (x + 8 * k, y), (x + 5 * k, y + 20 * k), (x + 12 * k, y + 42 * k), (x + 5 * k, y + 45 * k), (x - 5 * k, y + 24 * k)]), (150, 151, 155), 3)

    def gills(self, x, y, n=3, h=34, w=11, gap=25, lean=.55, shrink=.80):
        """Raked cooling cuts, each shorter than the last."""
        o = []
        for _ in range(n): o.append(rnd([(x + lean * h / 2, y - h / 2), (x + w + lean * h / 2, y - h / 2), (x + w - lean * h / 2, y + h / 2), (x - lean * h / 2, y + h / 2)], 4)); x += gap; h *= shrink
        return o

    def dot_sight(self, x, y, k=1.0):
        """A small aiming sight, own shape: a low foot, a raked window at the front and a wall that dips between the ends. x = its middle, y = its foot."""
        f = lambda *p: rnd([(x + a * k, y - b * k, r * k) for a, b, r in p])
        self.part(f((-6, 16, 3), (34, 16, 3), (54, 58, 5), (40, 62, 5), (-2, 30, 20)), (70, 92, 104), 3, gloss=.5)
        self.part(f((-60, 0, 4), (-64, 18, 6), (-52, 30, 8), (-20, 30, 24), (18, 24, 30), (36, 64, 6), (62, 64, 6), (46, 16, 8), (56, 0, 4)), FRAME, 6, .5)
        self.part(f((-54, 14, 4), (30, 14, 4), (27, 3, 4), (-52, 3, 4)), GRIP, 4); self.screw((x - 40 * k, y - 20 * k), r=6 * k)

    def grip(self, x, y, k=1.0):
        """The family's grip: a hook for the web of the hand, a palm swell, a flared foot. x, y = the middle of its top."""
        f = lambda q: [(x + a * k, y + b * k) for a, b in q]
        self.part(flow(f([(-56, 0), (-56, 0), (-50, 22), (-40, 44), (-46, 84), (-60, 130), (-74, 172), (-74, 172), (-70, 188), (-70, 188), (16, 200), (16, 200), (22, 186), (22, 186), (20, 150), (32, 112), (28, 76), (44, 40), (62, 0), (62, 0)])), GRIP, 13 * k, .8)
        self.part(flow(f([(-18, 50), (14, 48), (14, 82), (14, 120), (4, 152), (2, 176), (2, 176), (-48, 169), (-48, 169), (-36, 130), (-24, 88)])), FRAME, 5, .6, shadow=.3, seams=[f([(-30 - i * 5, 86 + i * 22), (16 - i * 4, 80 + i * 22)]) for i in range(4)])
        self.part(rnd([(a, b, 5) for a, b in f([(-78, 170), (24, 184), (20, 204), (-80, 190)])]), FRAME, 6, .5, shadow=.3)

    def butt(self, x, y, h, k=1.0):
        """The shoulder pad: tall, hollowed to fit the shoulder."""
        self.part(rnd([(x + 8, y + 10, 10), (x + 34 * k, y, 8), (x + 44 * k, y + h * .45, 50), (x + 38 * k, y + h - 4, 10), (x + 6, y + h, 12), (x + 14, y + h * .5, 70)]), GRIP, 9, .6, seams=([(x + 28 * k, y + 14), (x + 33 * k, y + h * .5), (x + 28 * k, y + h - 14)],))

    def save(self, name):
        im = Image.fromarray(np.clip(self.rgb, 0, 255).astype("uint8")).resize((W, HH), Image.LANCZOS); os.makedirs(os.path.join(H, "raw"), exist_ok=True)
        im.save(os.path.join(H, "raw", f"level2_{name}.jpg"), quality=95); return im, Image.fromarray((self.a * 255).astype("uint8")).resize((W, HH), Image.LANCZOS)


def rifle():
    g = Gun(); Y = 316
    g.tube(700, 1216, Y, 11); g.part(rnd([(690, 262), (770, 262), (770, 360), (690, 360)], 4), GRIP, 6); g.tube(1010, 1072, Y, 18, FRAME); g.tube(1192, 1270, Y, 17, FRAME, 16, cuts=[rnd([(x, Y - 6), (x + 17, Y - 6), (x + 13, Y + 6), (x - 4, Y + 6)], 4) for x in (1214, 1240)])
    # stock: one arm that leaves the receiver, sweeps round the butt and comes back as a thin strut
    g.part(rnd([(420, 286, 10), (250, 290, 60), (112, 284, 14), (98, 298, 10), (92, 428, 14), (120, 444, 16), (190, 418, 50), (330, 368, 50), (420, 372, 10)]), FRAME, 10, .4,
           holes=(rnd([(146, 336, 24), (304, 332, 18), (318, 344, 12), (212, 384, 60), (146, 408, 22)]),))
    g.butt(72, 274, 184)
    g.part(rnd([(124, 270, 12), (236, 262, 50), (330, 276, 10), (318, 308, 12), (236, 314, 30), (118, 320, 12)]), SHELL, 9, .3, crease=[(110, 300), (236, 292), (340, 296)], up=.24, down=.12, seams=([(164, 268), (152, 318)],))
    g.grip(448, 372)
    g.part(rnd([(346, 282, 10), (420, 268, 10), (760, 272, 10), (752, 372, 12), (712, 386, 12), (704, 418, 12), (588, 424, 12), (574, 446, 16), (504, 446, 18), (486, 404, 14), (430, 392, 16), (350, 362, 16)]), FRAME, 9, .3,
           holes=(rnd([(502, 392, 10), (578, 390, 8), (570, 430, 12), (514, 430, 14)]),), seams=([(440, 374), (570, 372), (590, 384), (700, 380)],))
    g.trigger(538, 386, .84)
    g.part(rnd([(596, 416, 4), (692, 412, 4), (700, 490, 60), (734, 590, 8), (636, 616, 8), (604, 510, 70)]), GRIP, 9, .4, raised=((rnd([(616, 438, 8), (676, 435, 8), (684, 496, 60), (712, 578, 8), (648, 594, 8), (624, 512, 60)]), 3),))
    g.part(rnd([(626, 602, 6), (738, 572, 6), (746, 596, 8), (632, 626, 8)]), FRAME, 6); g.part(rnd([(580, 390, 10), (708, 386, 10), (702, 428, 10), (588, 432, 10)]), FRAME, 7, .3)
    # dark belly under the front hull, then the two white hulls, all ends leaning the same way
    g.part(rnd([(716, 330, 8), (996, 322, 8), (980, 366, 16), (900, 388, 40), (742, 394, 12), (708, 376, 10)]), FRAME, 11, .5, cuts=[rnd([(780, 374), (890, 370), (882, 379), (776, 384)], 4)])
    g.part(rnd([(402, 258, 16), (450, 246, 20), (728, 246, 6), (700, 352, 6), (590, 352, 10), (568, 342, 12), (374, 340, 8), (370, 328, 8)]), SHELL, 10, .25, crease=[(360, 292), (450, 284), (740, 288)], up=.28, down=.12,
           cuts=[rnd([(572, 294), (664, 294), (655, 324), (570, 324)], 6)], paint=(stripe([(366, 332), (570, 334), (592, 344), (720, 344)], 15, 13, 12),), seams=([(520, 246), (497, 340)],))
    g.part(rnd([(738, 250, 6), (900, 254, 60), (1010, 270, 12), (1024, 282, 8), (1004, 334, 10), (900, 354, 40), (716, 372, 6), (708, 362, 6)]), SHELL, 10, .25, crease=[(700, 292), (900, 294), (1030, 302)], up=.28, down=.14,
           cuts=g.gills(890, 306, 3, 40, 12, 27), paint=(stripe([(700, 363), (900, 345), (1016, 324)], 13, 5),), raised=((rnd([(760, 298, 4), (860, 300, 4), (850, 328, 4), (752, 332, 4)]), -3),), seams=([(978, 262), (954, 344)],))
    g.part(rnd([(579, 299), (654, 299), (648, 319), (578, 319)], 4), STEEL, 4); g.part(rnd([(424, 276, 5), (472, 272, 5), (466, 292, 5), (420, 294, 5)]), GRIP, 6)
    g.lever(452, 362, .8); g.screw((392, 312), (684, 312), (986, 294), (664, 404), (400, 366)); g.part(rnd([(600, 396), (622, 395), (622, 411), (601, 412)], 4), GRIP, 4); g.rail(462, 716, 247); g.dot_sight(580, 240)
    return g


def smg():
    g = Gun(); Y = 298
    g.part(rnd([(780, 240), (880, 240), (880, 372), (780, 372)], 4), GRIP, 6); g.tube(1010, 1120, Y, 15); g.tube(1016, 1050, Y, 22, FRAME); g.tube(1090, 1172, Y, 23, FRAME, 21, cuts=[rnd([(x, Y - 7), (x + 15, Y - 7), (x + 11, Y + 7), (x - 4, Y + 7)], 4) for x in (1110, 1138)])
    g.part(rnd([(470, 270, 6), (320, 262, 60), (212, 262, 30), (196, 290, 20), (196, 410, 14), (228, 414, 12), (238, 330, 40), (320, 306, 50), (470, 316, 6)]), FRAME, 10, .6, seams=([(250, 282), (400, 286)],))
    g.butt(170, 246, 186); g.part(rnd([(404, 256, 8), (470, 250, 8), (470, 340, 8), (396, 334, 8)]), GRIP, 9, .4)                                                             # hinge of the folding stock
    g.grip(484, 356, 1.05)
    g.part(rnd([(664, 420, 4), (742, 416, 4), (756, 636, 8), (682, 644, 8)]), GRIP, 9, .5, raised=((rnd([(682, 446, 8), (726, 444, 8), (738, 616, 8), (696, 620, 8)]), 3),)); g.part(rnd([(674, 626, 6), (762, 618, 6), (768, 644, 10), (680, 654, 10)]), FRAME, 6)
    g.part(rnd([(430, 276, 10), (860, 290, 10), (1016, 310, 10), (1000, 344, 14), (966, 362, 14), (930, 446, 12), (884, 452, 14), (868, 394, 20), (780, 388, 14), (764, 438, 14), (654, 444, 14), (622, 456, 18), (540, 456, 18), (518, 400, 16), (452, 386, 16), (426, 356, 14)]), FRAME, 11, .45,
           holes=(rnd([(538, 390, 12), (640, 390, 10), (632, 436, 14), (552, 436, 16)]),), seams=([(662, 392), (756, 388)], [(890, 392), (904, 436)]))
    g.trigger(584, 386, .9)
    g.part(rnd([(472, 240, 18), (530, 226, 24), (826, 226, 6), (788, 376, 8), (664, 376, 14), (634, 350, 14), (440, 346, 8), (436, 330, 8)]), SHELL, 11, .3, crease=[(420, 288), (530, 270), (840, 276)], up=.28, down=.13,
           cuts=[rnd([(652, 286), (752, 286), (742, 320), (650, 320)], 7)], paint=(stripe([(430, 337), (636, 341), (666, 367), (800, 367)], 16, 14, 14),), seams=([(596, 226), (564, 346)],))
    g.part(rnd([(838, 230, 6), (966, 240, 24), (1046, 260, 10), (1056, 272, 8), (1030, 332, 12), (930, 350, 40), (806, 374, 6), (800, 366, 6)]), SHELL, 11, .3, crease=[(790, 280), (960, 286), (1060, 300)], up=.28, down=.14,
           cuts=g.gills(896, 294, 3, 42, 13, 29), paint=(stripe([(792, 368), (930, 342), (1044, 319)], 14, 6),))
    g.part(rnd([(660, 291), (741, 291), (734, 315), (658, 315)], 5), STEEL, 4); g.part(rnd([(500, 262, 6), (556, 256, 6), (549, 280, 6), (496, 284, 6)]), GRIP, 7)
    g.lever(476, 366, .8); g.part(rnd([(668, 408), (692, 407), (692, 425), (669, 426)], 4), GRIP, 4); g.screw((468, 310), (786, 300), (1010, 290), (730, 412), (848, 326)); g.rail(556, 806, 227); g.dot_sight(664, 220, .95)
    return g


def shotgun():
    g = Gun(); Y = 304
    g.part(rnd([(700, 258), (790, 258), (790, 340), (700, 340)], 4), GRIP, 6); g.tube(640, 1262, Y, 21); g.tube(1222, 1284, Y, 27, FRAME, 31); g.tube(640, 1170, 354, 18, FRAME); g.tube(1152, 1186, 354, 22, GRIP); g.part(rnd([(1126, 284), (1150, 284), (1142, 376), (1118, 376)], 6), FRAME, 6)
    # stock and grip in one long sweep
    g.part(rnd([(470, 288, 10), (400, 300, 60), (100, 326, 20), (92, 480, 14), (150, 486, 20), (262, 436, 80), (356, 408, 40), (366, 468, 14), (418, 480, 14), (470, 410, 40)]), FRAME, 14, .7, seams=([(190, 446), (300, 408), (372, 382), (404, 440)],))
    g.butt(70, 310, 186)
    g.part(rnd([(122, 316, 12), (300, 294, 80), (404, 292, 12), (388, 326, 14), (300, 348, 70), (190, 402, 40), (116, 420, 14)]), SHELL, 12, .4, crease=[(110, 362), (300, 326), (430, 314)], up=.26, down=.14, seams=([(180, 308), (166, 412)],))
    g.part(rnd([(410, 278, 10), (730, 280, 10), (726, 374, 12), (690, 392, 16), (590, 396, 12), (570, 436, 18), (474, 436, 18), (452, 392, 20), (410, 372, 16)]), FRAME, 10, .4, holes=(rnd([(482, 386, 14), (566, 386, 10), (552, 420, 14), (494, 420, 14)]),), seams=([(600, 384), (690, 380)],))
    g.trigger(522, 382, .82)
    g.part(rnd([(446, 254, 18), (500, 242, 24), (744, 242, 6), (712, 366, 8), (570, 366, 14), (546, 346, 14), (418, 342, 8), (416, 328, 8)]), SHELL, 11, .3, crease=[(400, 298), (500, 284), (750, 288)], up=.28, down=.13,
           cuts=[rnd([(580, 292), (690, 292), (679, 328), (576, 328)], 7)], paint=(stripe([(410, 333), (546, 336), (574, 357), (730, 357)], 15, 13, 12),), seams=([(540, 242), (512, 340)],))
    g.part(rnd([(756, 248, 6), (900, 256, 40), (984, 266, 10), (992, 276, 8), (974, 318, 10), (880, 326, 30), (730, 344, 6), (728, 334, 6)]), SHELL, 10, .3, crease=[(720, 286), (1000, 288)], up=.28, down=.14,
           cuts=g.gills(840, 286, 3, 36, 11, 25), paint=(stripe([(720, 338), (880, 320), (986, 311)], 12, 6),), seams=([(940, 258), (916, 324)],))
    g.part(rnd([(588, 297), (680, 297), (672, 323), (585, 323)], 5), STEEL, 4)
    # the sliding front grip, shaped like a small boat
    g.part(rnd([(806, 332, 10), (1070, 330, 10), (1052, 382, 16), (1010, 406, 20), (840, 410, 24), (800, 384, 14)]), SHELL, 12, .4, crease=[(790, 362), (1070, 358)], up=.14, down=.26,
           raised=[(rnd([(838 - i * 3, 366 + i * 13), (1024 - i * 6, 364 + i * 13), (1021 - i * 6, 371 + i * 13), (836 - i * 3, 373 + i * 13)], 3), -3) for i in range(3)])
    g.screw((444, 310), (710, 306), (478, 408), (954, 290), (822, 350), (1050, 346)); g.rail(510, 730, 243); g.part(rnd([(1232, 278), (1238, 258), (1252, 258), (1258, 278)], 3), RED, 3)
    g.part(rnd([(524, 234, 4), (536, 206, 5), (558, 206, 5), (562, 234, 4)]), FRAME, 5)
    return g


def sniper():
    g = Gun(); Y = 364
    g.part(rnd([(640, 324), (700, 324), (690, 394), (630, 394)], 4), GRIP, 6); g.tube(840, 1216, Y, 11, STEEL, 9); g.tube(930, 1000, Y, 16, FRAME, 13); g.tube(1202, 1292, Y, 18, FRAME, 18, cuts=[rnd([(x, Y - 9), (x + 16, Y - 9), (x + 11, Y + 9), (x - 5, Y + 9)], 4) for x in (1224, 1254)])
    g.part(rnd([(400, 344, 8), (90, 352, 14), (84, 490, 12), (130, 494, 16), (190, 448, 50), (330, 414, 50), (400, 420, 8)]), FRAME, 10, .5, holes=(rnd([(146, 396, 16), (304, 384, 16), (312, 394, 10), (190, 430, 40), (146, 456, 14)]),))
    g.butt(56, 338, 168)
    g.part(rnd([(160, 340), (176, 340), (176, 376), (160, 376)], 3), STEEL, 3); g.part(rnd([(264, 340), (280, 340), (280, 372), (264, 372)], 3), STEEL, 3)
    g.part(rnd([(120, 312, 14), (240, 304, 40), (322, 314, 10), (310, 346, 12), (240, 352, 30), (112, 358, 12)]), SHELL, 9, .35, crease=[(100, 338), (330, 330)], up=.24, down=.12)
    g.grip(396, 408, .82)
    g.part(rnd([(500, 420, 6), (596, 420, 6), (590, 498, 8), (506, 504, 8)]), GRIP, 8, .4, raised=((rnd([(520, 446, 6), (576, 445, 6), (573, 484, 6), (524, 488, 6)]), 3),))
    g.part(rnd([(330, 344, 10), (900, 350, 10), (890, 392, 14), (660, 418, 20), (606, 422, 10), (598, 442, 10), (494, 446, 10), (482, 460, 14), (424, 460, 16), (404, 426, 16), (336, 412, 16)]), FRAME, 8, .4, holes=(rnd([(422, 418, 10), (486, 418, 8), (478, 446, 10), (432, 446, 12)]),))
    g.trigger(454, 414, .68)
    g.part(rnd([(670, 392, 8), (930, 380, 8), (946, 390, 8), (928, 409, 10), (690, 425, 14)]), GRIP, 7, .4, seams=([(700, 409), (916, 397)],))                                   # the flat rest for the second hand
    g.tube(330, 412, 338, 11); g.part(rnd([(356, 332, 4), (374, 332, 4), (350, 396, 6), (334, 392, 6)]), (150, 152, 157), 4, .8); g.part([(338 + 15 * np.cos(t), 402 + 15 * np.sin(t)) for t in np.linspace(0, 6.2, 28)], (150, 152, 157), 13, 1)      # bolt
    g.part(rnd([(410, 320, 14), (450, 310, 16), (664, 310, 5), (640, 396, 6), (540, 396, 10), (520, 384, 12), (388, 382, 6), (386, 370, 6)]), SHELL, 8, .25, crease=[(380, 346), (450, 340), (680, 342)], up=.28, down=.13,
           cuts=[rnd([(520, 346), (610, 346), (603, 370), (518, 370)], 5)], paint=(stripe([(380, 375), (520, 376), (542, 388), (660, 388)], 11, 10, 10),), seams=([(490, 310), (470, 384)],))
    g.part(rnd([(674, 314, 5), (840, 322, 50), (966, 336, 8), (974, 345, 6), (958, 380, 8), (820, 389, 30), (652, 401, 5), (650, 393, 5)]), SHELL, 8, .25, crease=[(640, 346), (820, 349), (980, 356)], up=.28, down=.14,
           cuts=g.gills(846, 353, 3, 32, 10, 22), paint=(stripe([(644, 395), (820, 383), (966, 374)], 10, 5),), seams=([(930, 330), (910, 386)],))
    g.part(rnd([(526, 350), (603, 350), (598, 366), (524, 366)], 4), STEEL, 3); g.rail(436, 656, 311, 15, 8)
    for x in (476, 592): g.part(rnd([(x - 16, 304), (x - 10, 256), (x + 14, 256), (x + 12, 304)], 5), GRIP, 5)
    S_ = 254; g.tube(396, 476, S_, 25, FRAME, 23); g.tube(388, 402, S_, 28, GRIP); g.tube(468, 612, S_, 17, FRAME); g.tube(600, 664, S_, 18, FRAME, 34); g.tube(660, 738, S_, 34, FRAME, 35)
    g.part(rnd([(722, 216), (750, 216), (736, 292), (722, 292)], 5), GRIP, axis=(S_, 38), gloss=.3)
    g.part(rnd([(514, 244, 4), (518, 212, 5), (552, 212, 5), (556, 244, 4)]), GRIP, 5); g.part([(535 + 16 * np.cos(t), S_ + 16 * np.sin(t)) for t in np.linspace(0, 6.2, 28)], GRIP, 6); g.tube(684, 692, S_, 35, RED)
    g.lever(428, 400, .62); g.screw((410, 354), (634, 358), (940, 352), (590, 412), r=4.5)
    return g


def heavy():
    g = Gun(); Y = 316
    g.tube(900, 1226, Y, 20); g.tube(1192, 1282, Y, 28, FRAME, 30, cuts=[rnd([(x, Y - 13), (x + 19, Y - 13), (x + 12, Y + 13), (x - 7, Y + 13)], 5) for x in (1218, 1248)]); g.tube(900, 1084, 362, 12, FRAME)
    for a, b in (((1010, 366), (944, 596)), ((1022, 366), (1006, 604))): g.part(rnd([(a[0] - 11, a[1]), (a[0] + 11, a[1]), (b[0] + 9, b[1]), (b[0] - 9, b[1])], 4), FRAME, 6, .6); g.part(rnd([(b[0] - 24, b[1] - 6), (b[0] + 20, b[1] - 6), (b[0] + 26, b[1] + 10), (b[0] - 28, b[1] + 10)], 6), GRIP, 6)
    g.part(rnd([(1004, 284), (1052, 284), (1036, 388), (988, 388)], 10), GRIP, 9)
    g.part(rnd([(380, 270, 10), (110, 288, 14), (100, 450, 14), (150, 456, 20), (240, 408, 50), (380, 392, 10)]), FRAME, 12, .5, holes=(rnd([(158, 354, 20), (304, 346, 18), (306, 360, 16), (200, 400, 40), (158, 416, 14)]),))
    g.butt(74, 264, 208, 1.15)
    g.part(rnd([(136, 266, 12), (250, 252, 50), (344, 258, 10), (328, 308, 14), (250, 318, 30), (128, 332, 12)]), SHELL, 11, .35, crease=[(120, 304), (360, 290)], up=.24, down=.14, seams=([(180, 262), (164, 326)],))
    g.grip(404, 388, 1.02)
    # the ammo box: a deep rounded hull, closed all round, that hangs in the feed block
    g.part(rnd([(536, 400, 10), (744, 392, 10), (766, 470, 40), (728, 596, 40), (690, 628, 30), (574, 632, 30), (536, 594, 24)]), GRIP, 14, .5)
    g.part(rnd([(558, 446, 14), (724, 438, 14), (738, 478, 30), (704, 582, 30), (672, 606, 24), (592, 610, 24), (558, 578, 16)]), SHELL, 14, .4, crease=[(540, 520), (750, 504)], up=.10, down=.22, seams=([(584, 470), (690, 464), (706, 486)],))
    g.part(rnd([(330, 262, 12), (900, 262, 10), (910, 376, 14), (766, 404, 14), (744, 424, 10), (534, 430, 12), (518, 462, 18), (440, 462, 18), (420, 412, 18), (340, 388, 18)]), FRAME, 12, .4, holes=(rnd([(442, 404, 12), (520, 404, 10), (510, 444, 12), (454, 444, 14)]),))
    g.trigger(482, 400, .85)
    # the feed block between the two hulls: a dark hinged cover that runs down into the box
    g.part(rnd([(582, 214, 8), (726, 214, 8), (736, 300, 20), (722, 424, 12), (560, 428, 12), (556, 300, 20)]), GRIP, 11, .4, raised=((rnd([(602, 296, 12), (708, 296, 12), (696, 400, 14), (584, 404, 14)]), 4),), seams=([(570, 274), (730, 274)],))
    g.part(rnd([(378, 236, 18), (440, 218, 24), (592, 218, 6), (560, 388, 8), (450, 372, 24), (336, 348, 8), (334, 330, 8)]), SHELL, 13, .3, crease=[(320, 292), (440, 270), (610, 274)], up=.28, down=.12,
           paint=(stripe([(326, 335), (450, 360), (580, 379)], 17, 15),), seams=([(470, 218), (440, 368)],))
    g.part(rnd([(728, 216, 6), (800, 220, 40), (936, 250, 14), (950, 264, 8), (924, 340, 14), (850, 364, 30), (700, 396, 6), (696, 384, 6)]), SHELL, 13, .3, crease=[(690, 276), (800, 278), (960, 296)], up=.28, down=.14,
           cuts=g.gills(800, 300, 3, 58, 16, 36), paint=(stripe([(686, 387), (850, 353), (940, 330)], 15, 7),))
    g.part(rnd([(396, 284, 6), (460, 276, 6), (452, 304, 6), (392, 310, 6)]), GRIP, 7)
    g.part(rnd([(628, 224, 6), (668, 224, 6), (696, 180, 14), (872, 172, 10), (876, 142, 12), (690, 144, 18), (656, 166, 14)]), GRIP, 10, .8, seams=([(720, 146), (718, 178)], [(850, 144), (850, 172)])); g.rail(436, 584, 220, 18, 10)
    g.part(rnd([(1130, 300), (1140, 252), (1156, 252), (1164, 300)], 4), FRAME, 5)
    g.lever(424, 396, .9); g.screw((364, 310), (714, 340), (926, 284), (582, 476), (700, 560))
    return g


def pistol():
    g = Gun(); Y = 232
    g.part(rnd([(780, 194), (880, 194), (880, 316), (780, 316)], 4), GRIP, 6); g.tube(800, 1058, Y, 21); g.tube(1034, 1062, Y, 24, FRAME)
    g.part(flow([(330, 262), (330, 262), (312, 284), (344, 306), (372, 340), (366, 400), (340, 480), (312, 560), (290, 640), (290, 640), (470, 668), (470, 668), (482, 610), (500, 560), (504, 520), (526, 470), (534, 430), (560, 420),
                 (560, 420), (690, 420), (690, 420), (722, 402), (738, 368), (738, 368), (930, 352), (930, 352), (968, 270), (968, 270)]), FRAME, 16, .6,
           holes=(rnd([(566, 346, 20), (696, 344, 14), (682, 396, 22), (574, 398, 26)]),), seams=([(560, 322), (942, 316)], [(760, 352), (772, 322)]))
    g.part(flow([(408, 372), (470, 362), (516, 372), (520, 420), (496, 490), (482, 540), (460, 622), (460, 622), (362, 608), (362, 608), (374, 540), (402, 460)]), GRIP, 9, .7, seams=[[(400 - i * 9, 452 + i * 36), (506 - i * 12, 440 + i * 36)] for i in range(5)])
    g.part(flow([(326, 300), (352, 330), (356, 392), (330, 478), (302, 560), (282, 640), (282, 640), (318, 646), (318, 646), (340, 560), (374, 470), (394, 396), (384, 330), (352, 296)]), SHELL, 9, .7)                                    # white spine down the back of the grip
    g.part(rnd([(276, 638, 8), (486, 670, 8), (482, 702, 10), (270, 670, 10)]), GRIP, 8, .4); g.trigger(622, 338, 1.25)
    g.part(rnd([(356, 196, 16), (400, 182, 16), (832, 182, 6), (796, 306, 8), (330, 304, 8), (328, 286, 8)]), SHELL, 12, .3, crease=[(310, 240), (840, 234)], up=.28, down=.13,
           cuts=[rnd([(600, 188), (738, 188), (726, 228), (598, 228)], 7)], paint=(stripe([(322, 292), (820, 294)], 15, 13),), raised=[(q, -4) for q in g.gills(384, 246, 5, 66, 11, 23, .55, 1)], seams=([(560, 184), (526, 302)],))
    g.part(rnd([(844, 184, 6), (980, 188, 24), (1016, 208, 10), (1022, 222, 8), (994, 292, 12), (812, 306, 6), (808, 298, 6)]), SHELL, 12, .3, crease=[(800, 234), (1040, 238)], up=.28, down=.14,
           cuts=g.gills(880, 244, 3, 46, 13, 30), paint=(stripe([(800, 295), (1000, 281)], 13, 6),))
    g.part(rnd([(608, 193), (727, 193), (718, 222), (604, 222)], 5), STEEL, 5); g.part(rnd([(372, 190), (384, 160), (420, 160), (426, 188)], 4), GRIP, 5); g.part(rnd([(940, 190), (956, 164), (974, 164), (978, 194)], 4), GRIP, 4)
    g.part(rnd([(440, 176, 4), (566, 176, 4), (572, 186, 3), (434, 186, 3)]), GRIP, 3); g.part(rnd([(700, 318, 8), (770, 316, 8), (764, 334, 8), (704, 336, 8)]), GRIP, 6); g.lever(446, 332, 1.2); g.screw((890, 334), (418, 590), r=7)
    return g


GUNS = {"pistol": pistol, "smg": smg, "rifle": rifle, "shotgun": shotgun, "sniper": sniper, "heavy": heavy}
if __name__ == "__main__":
    out = None
    if "--sheet" in ARGS: i = ARGS.index("--sheet"); out = ARGS[i + 1]; del ARGS[i:i + 2]
    done = {n: GUNS[n]().save(n) for n in ARGS or GUNS}
    if out:
        s = Image.new("RGB", (W + 20, (len(done) + 1) // 2 * 392 + 150), (22, 28, 44))
        for i, (im, a) in enumerate(done.values()):
            s.paste(im.resize((672, 384), Image.LANCZOS), (6 + i % 2 * 680, 4 + i // 2 * 392))
            s.paste((235, 235, 235), (10 + i * 222, s.height - 138), a.resize((216, 123), Image.LANCZOS))
        s.save(out, quality=93)
