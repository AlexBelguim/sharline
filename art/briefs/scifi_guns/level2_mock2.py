"""Second mock-ups of the level 2 guns (Alex on the first: too simple, not refined). Long lean guns: several flat shells with crisp chamfers in two tones over a dark frame and
fine mechanics in the gaps. Three makers, two guns each, with their own lines, accent and sights (level2_NOTES.md). The generator finishes them (level2_prompts.py).
  python level2_mock2.py [pistol smg rifle shotgun sniper heavy sight_dot sight_2x sight_4x sight_8x] [--sheet out.jpg]  -> raw/level2b_<name>.jpg"""
import os
import sys
import numpy as np
from scipy.ndimage import gaussian_filter
ARGS = sys.argv[1:]
H = os.path.dirname(os.path.abspath(__file__))
_s = open(os.path.join(H, "level2_mock.py"), encoding="utf-8").read()                      # the canvas, rnd() and flow() of the first round
exec(compile(_s[:_s.index("def stripe(")], "level2_mock.py", "exec"), globals())
Q = 3                                                                                       # drawn at three times the size
WHITE, WARM, STONE = (212, 208, 198), (174, 169, 157), (128, 126, 119)                      # upper shells, second shells, small covers
FRAME, DARK, SLATE, STEEL, PALE, HOLE = (72, 75, 81), (50, 52, 57), (80, 84, 91), (112, 115, 121), (160, 162, 166), (15, 16, 19)
NORTH, VESPER, GRANITE = (208, 60, 34), (212, 170, 44), (84, 104, 60)                       # the makers' accents: vermilion, mustard, moss
TONE_X, TONE_Y = [-1, -.86, -.62, -.40, -.15, .30, .72, .90, 1], [.42, .72, 1.10, 1.62, 1.12, .74, .48, .56, .70]      # light across a round tube, top to bottom
class Disc(list): pass                                                                      # stays round when the gun around it is stretched


def ring_(x, y, q, n=20, a=0.0):
    d = Disc((x + q * np.cos(t + a), y + q * np.sin(t + a)) for t in np.linspace(0, 2 * np.pi, n, endpoint=False)); d.c = x, y; return d


def warp(keys):
    """A map through (from, to) points: straight pieces between them, shifted as a whole outside."""
    if not keys: return lambda v: v
    a, b = np.array(keys, float).T; return lambda v: np.interp(v, a, b) + np.minimum(np.asarray(v) - a[0], 0) + np.maximum(np.asarray(v) - a[-1], 0)


def ground():
    yy, xx = np.mgrid[0:HH * Q, 0:W * Q].astype(np.float32); g = np.exp(-(((xx / Q - W / 2) / 620) ** 2 + ((yy / Q - HH / 2) / 330) ** 2))[..., None]
    return np.array((7, 12, 26), np.float32) * (1 - g) + np.array((27, 35, 55), np.float32) * g


class Gun:
    def __init__(s, acc, k=1.0, left=0.0, mid=384.0, xs=(), ys=(), x0=38.0):
        """k = size; left = the gun's back end, set at x0 on the picture; mid = the height that comes to the middle. xs, ys = where the drawing is stretched or pressed: the outline follows, round parts keep their shape."""
        s.im = ground(); s.al = np.zeros((HH * Q, W * Q), np.float32); s.acc = acc; s.wx, s.wy, s.tr = warp(xs), warp(ys), 1.0
        s.k, s.o = k, (x0 - s.wx(left) * k if left else 0.0, 384 - s.wy(mid) * k); s.ext, s.tag = {}, "gun"

    def at(s, fn, x, y, k):
        """Draws fn (a sight) smaller, with its own point (0, 0) at x, y."""
        old = s.k, s.o, s.acc, s.wx, s.wy, s.tr, s.tag; s.o = s.wx(x) * s.k + s.o[0], s.wy(y) * s.k + s.o[1]; s.k *= k; s.wx = s.wy = warp(()); s.tr = 1.0; s.tag = "sight"
        fn(s); s.k, s.o, s.acc, s.wx, s.wy, s.tr, s.tag = old; return s

    def solid(s, x, y, fn, *a, **k):
        """Runs fn with everything moved as one piece along with the point x, y."""
        old = s.wx, s.wy; dx, dy = s.wx(x) - x, s.wy(y) - y; s.wx, s.wy = (lambda v: v + dx), (lambda v: v + dy); fn(*a, **k); s.wx, s.wy = old; return s

    def px(s, p):
        if isinstance(p, Disc): (cx, cy), t = p.c, s.tr; X, Y = s.wx(cx), s.wy(cy); q = [(X + (x - cx) * t, Y + (y - cy) * t) for x, y in p]
        else: q = [(s.wx(x), s.wy(y)) for x, y in p]
        return [((x * s.k + s.o[0]) * Q, (y * s.k + s.o[1]) * Q) for x, y in q]

    def ratio(s, *tags):
        e = np.array([s.ext[t] for t in tags if t in s.ext]); return (e[:, 2].max() - e[:, 0].min()) / (e[:, 3].max() - e[:, 1].min())

    def box(s, p, pad=14):
        q = s.px(p); x, y = [a for a, _ in q], [a for _, a in q]; pad *= Q
        return max(int(min(x) - pad), 0), max(int(min(y) - pad), 0), min(int(max(x) + pad), W * Q), min(int(max(y) + pad), HH * Q)

    def m(s, p, b, holes=()):
        i = Image.new("L", (b[2] - b[0], b[3] - b[1])); d = ImageDraw.Draw(i); f = lambda q: [(x - b[0], y - b[1]) for x, y in s.px(q)]
        d.polygon(f(p), fill=1)
        for h in holes: d.polygon(f(h), fill=0)
        return np.asarray(i, np.float32)

    def under(s, m, b, drop=.5, ink=.85):
        """The thin dark contour of a part and its shadow on what lies below."""
        x0, y0, x1, y1 = b; v = s.im[y0:y1, x0:x1]; a = s.al[y0:y1, x0:x1]; xx, yy = np.flatnonzero(m.any(0)), np.flatnonzero(m.any(1))
        if len(xx): e = s.ext.get(s.tag, (9e9, 9e9, 0, 0)); s.ext[s.tag] = min(e[0], x0 + xx[0]), min(e[1], y0 + yy[0]), max(e[2], x0 + xx[-1]), max(e[3], y0 + yy[-1])
        k = ink * np.clip(gaussian_filter(m, .55 * Q) * 2.4, 0, 1)
        if drop: k = np.maximum(k, drop * gaussian_filter(np.roll(m, (4 * Q, Q), (0, 1)), 2.6 * Q) * a)
        v *= (1 - k * (1 - m))[..., None]; a[:] = np.maximum(a, m)

    def plate(s, p, col, r=3, fold=None, low=None, up=1.19, dn=.78, holes=(), paint=(), edge=1.0, drop=.5, grad=.10):
        """A flat part with crisp chamfers. fold = a line: everything above it is a face that looks up; low = a line: everything below it looks down. paint = [(outline, colour)]."""
        p = p if isinstance(p, Disc) else rnd(p, r); holes = [rnd(h, 8) for h in holes]; b = s.box(p); m = s.m(p, b, holes); x0, y0, x1, y1 = b; s.under(m, b, drop)
        yy = np.linspace(0, 1, y1 - y0, dtype=np.float32)[:, None]; c = np.ones(m.shape + (3,), np.float32) * np.array(col, np.float32)
        for q, k in paint: t = s.m(q, b)[..., None]; c = c * (1 - t) + np.array(k, np.float32) * t
        t = 1 + grad * (.5 - yy) * np.ones_like(m); far = [(9999, -9999), (-9999, -9999)]
        if fold: f = s.m([(-999, fold[0][1])] + list(fold) + [(9999, fold[-1][1])] + far, b); t = t * (1 + (up - 1) * f)
        if low: f = s.m([(-999, low[0][1])] + list(low) + [(9999, low[-1][1])] + far, b); t = t * (dn + (1 - dn) * f)
        t *= 1 - .20 * np.clip(1 - 1.0 * (gaussian_filter(m, 5 * Q * max(s.k, .3)) * 2 - 1), 0, 1)
        c *= t[..., None]; w = max(int(1.1 * Q), 1); lum = sum(col) / 765
        hi = m * (1 - np.roll(m, w, 0)) + .35 * m * (1 - np.roll(m, w, 1)) + .25 * m * (1 - np.roll(m, -w, 1)); lo = m * (1 - np.roll(m, -w - 1, 0))
        c += (np.clip(hi, 0, 1) * edge * (.62 if lum > .5 else .36))[..., None] * (np.array((255, 254, 250), np.float32) - c); c *= (1 - .34 * lo * edge)[..., None]
        v = s.im[y0:y1, x0:x1]; v += (np.clip(c, 0, 255) - v) * m[..., None]; s.last = (b, m)
        if fold: s.line(fold, (255, 254, 250), .8, .5 if lum > .5 else .22, True)
        if low: s.line(low, (255, 254, 250), .7, .30 if lum > .5 else .15, True)
        return s

    def tube(s, y, prof, col=STEEL, drop=.5, ink=True):
        """A turned part along the gun: prof = [(x, radius)]; the same x twice is a step."""
        prof = [(float(s.wx(a)), c * s.tr) for a, c in prof]; y = float(s.wy(y)); old = s.wx, s.wy; s.wx = s.wy = warp(()); rm = max(q[1] for q in prof); b = s.box([(prof[0][0], y - rm), (prof[-1][0], y + rm)]); s.wx, s.wy = old; x0, y0, x1, y1 = b
        xs = (np.arange(x0, x1) / Q - s.o[0]) / s.k; ra = np.interp(xs, np.array([q[0] for q in prof]) + np.arange(len(prof)) * 1e-3, [q[1] for q in prof]); ys = (np.arange(y0, y1)[:, None] / Q - s.o[1]) / s.k - y
        m = ((np.abs(ys) <= ra) & (xs >= prof[0][0]) & (xs <= prof[-1][0])).astype(np.float32); s.under(m, b, drop); t = np.interp(ys / ra, TONE_X, TONE_Y).astype(np.float32)
        if ink: t = t * (1 - .55 * (np.abs(np.roll(ra, 2) - np.roll(ra, -2)) > .8))
        c = np.array(col, np.float32) * t[..., None]; v = s.im[y0:y1, x0:x1]; v += (np.clip(c, 0, 255) - v) * m[..., None]; s.last = (b, m); return s

    def line(s, p, col, w=1.0, a=1.0, clip=False):
        b = s.box(p, 5); i = Image.new("L", (b[2] - b[0], b[3] - b[1])); w = w if w < 1.6 else max(w * s.k, .8)
        ImageDraw.Draw(i).line([(x - b[0], y - b[1]) for x, y in s.px(p)], fill=255, width=max(int(round(w * Q * max(s.k, .6) ** .5)), 1), joint="curve")
        k = np.asarray(i, np.float32) / 255 * a; x0, y0, x1, y1 = b
        if clip:                                                                             # only on the last part
            (u0, v0, u1, v1), m = s.last; f = np.zeros_like(k); i0, i1, j0, j1 = max(x0, u0), min(x1, u1), max(y0, v0), min(y1, v1)
            if i1 > i0 and j1 > j0: f[j0 - y0:j1 - y0, i0 - x0:i1 - x0] = m[j0 - v0:j1 - v0, i0 - u0:i1 - u0]
            k = k * f
        v = s.im[y0:y1, x0:x1]; v += (np.array(col, np.float32) - v) * k[..., None]; return s

    # ---- details
    def seam(s, *p, r=6, w=1.0, on=False):
        q = rnd(p, r, False); s.line([(x + .3, y + 1.1 / s.k) for x, y in q], (255, 252, 244), .8, .30, on); return s.line(q, (20, 20, 23), w, .80, on)

    def cut(s, p, col=HOLE, r=3, lip=.55):
        """A recess: dark inside, shaded under its top edge, with a lit lower lip."""
        p = p if isinstance(p, Disc) else rnd(p, r); b = s.box(p); m = s.m(p, b); x0, y0, x1, y1 = b; v = s.im[y0:y1, x0:x1]; w = int(1.1 * Q)
        l = np.clip(np.roll(m, w, 0) - m, 0, 1) * lip; v += (np.array((255, 253, 246), np.float32) - v) * l[..., None]
        d = np.clip(1 - np.roll(m, 2 * w, 0), 0, 1) * .55 + .25 * np.clip(1 - np.roll(m, w, 1), 0, 1); c = np.array(col, np.float32) * (1 - np.clip(d, 0, .8))[..., None]
        v += (c - v) * m[..., None]; s.last = (b, m); return s

    def pill(s, x0, x1, y, h=6, y1=None, col=HOLE):
        """A slot with round ends."""
        y1 = s.wy(y if y1 is None else y1); x0, x1, y = s.wx(x0), s.wx(x1), s.wy(y); a = np.arctan2(y1 - y, x1 - x0); e = h / 2; T = lambda x, yy, t: (x + e * np.cos(a + t), yy + e * np.sin(a + t)); old = s.wx, s.wy; s.wx = s.wy = warp(())
        s.cut([T(x1, y1, t) for t in np.linspace(-np.pi / 2, np.pi / 2, 9)] + [T(x0, y, t) for t in np.linspace(np.pi / 2, 3 * np.pi / 2, 9)], col, 0); s.wx, s.wy = old; return s

    def screw(s, *at, r=3.6, col=PALE, hexa=False):
        for i, (x, y) in enumerate(at):
            s.cut(ring_(x, y, r + 1.1), HOLE, 0, .4); s.plate(ring_(x, y, r), col, 0, drop=0, grad=.5); t = .6 + i * 1.1
            if hexa: s.cut(ring_(x, y, r * .52, 6, .3), HOLE, 0, .3)
            else: q = r * .7 * s.tr; s.solid(x, y, s.line, [(x - q * np.cos(t), y - q * np.sin(t)), (x + q * np.cos(t), y + q * np.sin(t))], (22, 22, 25), 1.2, .95)
        return s

    def ticks(s, x, y, a, b, n):
        """The ribbed edge of a knob."""
        a, b = a * s.tr, b * s.tr
        for t in np.linspace(0, 2 * np.pi, n, endpoint=False): s.solid(x, y, s.line, [(x + a * np.cos(t), y + a * np.sin(t)), (x + b * np.cos(t), y + b * np.sin(t))], (140, 143, 148), 2.2, .8)
        return s

    def pin(s, *at, r=3):
        for x, y in at: s.plate(ring_(x, y, r), STEEL, 0, drop=.2, grad=.6)
        return s

    def teeth(s, x0, x1, y, h=5, pitch=9, y1=None, col=DARK):
        """The serrated strip along a top edge; y = its foot."""
        y1 = y if y1 is None else y1; f = lambda x: y + (y1 - y) * (x - x0) / (x1 - x0); o = [(x0 - 5, f(x0))]; x = x0
        while x + pitch <= x1: o += [(x, f(x) - h * .45), (x + 1, f(x) - h), (x + pitch * .55, f(x) - h), (x + pitch * .55 + 1, f(x) - h * .45)]; x += pitch
        return s.plate(o + [(x1, f(x1) - h * .45), (x1 + 5, f(x1))], col, 0, drop=.2)

    def vents(s, x, y, n, h=14, w=4, gap=9, lean=.5, dy=0.0):
        for i in range(n): X, Y = x + i * gap, y + i * dy; s.solid(x, y, s.cut, [(X + lean * h / 2, Y - h / 2), (X + w + lean * h / 2, Y - h / 2), (X + w - lean * h / 2, Y + h / 2), (X - lean * h / 2, Y + h / 2)], HOLE, 1.6)
        return s

    def badge(s, x, y, *a, **k): return s.solid(x, y, s.badge_, x, y, *a, **k)

    def badge_(s, x, y, w=34, h=13):
        """A small blank plate: room for the maker's mark on the 3D model."""
        s.cut([(x + 1, y - 1.5), (x + w + 2, y - 1.5), (x + w - 1, y + h + 1.5), (x - 2, y + h + 1.5)], HOLE, 2); return s.plate([(x + 3, y), (x + w, y), (x + w - 3, y + h), (x, y + h)], STONE, 2, drop=0)

    def lever(s, x, y, *a, **k): return s.solid(x, y, s.lever_, x, y, *a, **k)

    def lever_(s, x, y, k=1.0):
        s.plate([(x - 5 * k, y - 5 * k), (x + 24 * k, y - 3 * k), (x + 26 * k, y + 2 * k), (x - 5 * k, y + 5 * k)], STEEL, 2); s.screw((x, y), r=4.4 * k)
        return s.plate([(x + 17 * k, y - 2.4 * k), (x + 23 * k, y - 2 * k), (x + 23 * k, y + 1.4 * k), (x + 17 * k, y + 1.8 * k)], s.acc, 1, drop=0)

    def trigger(s, x, y, *a, **k): return s.solid(x, y, s.trigger_, x, y, *a, **k)

    def trigger_(s, x, y, k=1.0):
        return s.plate(flow([(x - 6 * k, y), (x - 6 * k, y), (x + 8 * k, y), (x + 8 * k, y), (x + 4 * k, y + 16 * k), (x + 9 * k, y + 34 * k), (x + 4 * k, y + 37 * k), (x - 4 * k, y + 20 * k)]), PALE, 0)

    def save(s, n):
        print(f"{n:10} length to height {s.ratio('gun') if 'gun' in s.ext else 0:.1f}, with its sight {s.ratio('gun', 'sight'):.1f}")
        im = Image.fromarray(np.clip(s.im, 0, 255).astype("uint8")).resize((W, HH), Image.LANCZOS); os.makedirs(os.path.join(H, "raw"), exist_ok=True); im.save(os.path.join(H, "raw", f"level2b_{n}.jpg"), quality=96)
        return im, Image.fromarray((s.al * 255).astype("uint8")).resize((W, HH), Image.LANCZOS)


# ==== NORTHLIGHT: long precise wedges, one bold band that leans forward across all layers
def rifle():
    """A dart: the undersides of stock, body and front lie on one line that climbs to the nose."""
    g = Gun(NORTH, .885, 62, 372, [(716, 716), (1012, 1112), (1116, 1216), (1214, 1400)], [(264, 276), (320, 320), (410, 398), (540, 506)]); Y = 320; L = lambda x: 430 - .080 * (x - 80)
    # barrel, sockets at its root, gas rod
    g.tube(Y, [(900, 19), (1008, 19), (1008, 14), (1018, 14), (1018, 18), (1030, 18), (1030, 12), (1084, 12), (1084, 9), (1160, 9), (1160, 8), (1214, 8), (1214, 12), (1224, 12), (1224, 9), (1230, 9), (1230, 12), (1306, 12)])
    for x in (1238, 1258, 1278): g.pill(x, x + 9, Y - 1, 7)
    g.tube(Y, [(1217, 12.5), (1221, 12.5)], g.acc, 0)
    [g.pill(x, x + 8, Y - 1, 8) for x in (1037, 1060)]; g.tube(350, [(900, 5.5), (1090, 5.5), (1090, 4), (1112, 4)], STEEL); g.plate([(1084, 303), (1110, 303), (1118, 312), (1116, 358), (1078, 362), (1078, 310)], FRAME); g.screw((1097, 350), r=3.4); g.seam((1080, 334), (1116, 334)); g.plate([(1088, 303), (1094, 286), (1101, 286), (1107, 303)], DARK)
    # inner frame that shows in the gap
    g.plate([(690, 300), (1000, 304), (1006, 366), (690, 380)], DARK); g.tube(338, [(700, 8), (760, 8), (760, 5), (868, 5), (868, 8), (884, 8), (884, 5), (986, 5)], STEEL); g.tube(338, [(764, 6), (768, 6)], g.acc, 0)
    g.plate([(904, 322), (976, 322), (984, 334), (984, 360), (912, 362)], FRAME); g.pill(920, 944, 336, 6); g.screw((966, 338), r=3.4); g.seam((912, 350), (980, 348)); g.plate([(800, 324), (836, 324), (836, 354), (806, 354)], FRAME); g.seam((818, 326), (818, 352)); g.pin((828, 338), r=2.6); [g.seam((x, 326), (x, 352)) for x in range(846, 866, 6)]
    # stock
    hole = [(138, 336, 10), (330, 330, 8), (352, 341, 8), (326, 364, 10), (146, 384, 10)]
    g.plate([(74, 296, 4), (404, 290), (404, L(404) - 2), (92, L(92), 6)], FRAME, holes=[hole])
    g.plate([(106, 318, 6), (352, 312, 6), (384, 336, 8), (342, 382, 10), (112, 408, 6)], WARM, holes=[hole], fold=[(110, 324), (356, 318)], low=[(118, 394), (338, 372), (376, 338)])
    g.plate([(98, 280, 6), (120, 272, 6), (372, 270, 4), (384, 278, 4), (352, 318, 5), (112, 324, 5)], WHITE, fold=[(96, 288), (384, 284)])
    g.seam((166, 273), (160, 321)); g.seam((176, 312), (250, 310), (262, 298), (350, 297)); g.pill(280, 330, 306, 5); g.screw((128, 308), (144, 398), (348, 361)); g.plate([(196, 270), (204, 264), (300, 264), (308, 270)], DARK, 2)
    g.plate([(62, 280, 5), (92, 274, 4), (97, 330), (93, 422, 4), (68, 430, 6), (72, 350)], DARK); [g.seam((70, y), (93, y - 4)) for y in range(300, 424, 13)]; g.seam((200, 410), (330, 398), (384, 372)); g.pill(214, 300, 414, 4, 407)
    # grip
    g.plate([(408, 398), (478, 396), (470, 430, 14), (446, 520, 6), (450, 538, 4), (386, 530, 4), (384, 516, 5), (414, 440, 12)], FRAME); g.plate([(424, 416, 6), (458, 414, 6), (432, 512, 5), (400, 508, 5)], SLATE)
    [g.seam((419 - i * 4, 440 + i * 12), (446 - i * 4, 436 + i * 12), on=True) for i in range(6)]; g.plate([(388, 398), (410, 396), (418, 432, 10), (388, 520, 6), (376, 516, 4), (396, 440, 14)], WARM, fold=[(380, 410), (420, 408)]); g.screw((438, 524), r=3)
    # magazine
    g.tag = "magazine"
    g.plate([(592, 396), (674, 390), (686, 470, 60), (720, 556, 3), (640, 582, 3), (606, 490, 60)], SLATE); g.seam((610, 400), (622, 490), (654, 574), r=60); g.seam((658, 396), (670, 474), (704, 560), r=60)
    g.seam((628, 500), (672, 488)); g.screw((664, 560), r=3); g.plate([(634, 578), (724, 548), (730, 562), (640, 594)], DARK); g.plate([(640, 588), (730, 558), (731, 562), (641, 593)], g.acc, 1, drop=0)
    g.tag = "gun"
    # lower body and trigger guard
    guard = [(480, 408, 6), (560, 404, 6), (556, 436, 10), (546, 444, 10), (494, 446, 14)]
    g.plate([(388, 296), (760, 300), (760, 362), (716, 370), (700, 402), (580, 414), (568, 446, 10), (554, 456, 12), (488, 456, 16), (468, 412, 10), (398, 410)], FRAME, holes=[guard], low=[(390, 396), (470, 392), (700, 380)])
    g.trigger(522, 404); g.plate([(424, 344), (540, 344), (552, 356), (552, 380), (440, 384), (424, 370)], DARK); g.lever(448, 364); g.seam((490, 352), (490, 376)); g.pill(502, 540, 366, 5); g.seam((396, 336), (420, 338), (420, 392), (470, 398), r=4); g.seam((560, 346), (566, 380), (590, 404), r=4); g.seam((400, 400), (466, 398)); g.pin((410, 352), (410, 388), (560, 392)); g.plate([(566, 384), (582, 383), (582, 398), (568, 400)], STEEL, 2)
    # magazine well cover, front shell, upper shell
    band = [(796, 240), (842, 240), (757, 410), (711, 410)]
    g.plate([(566, 344), (700, 344), (724, 362), (706, 402, 4), (596, 411, 4), (584, 380)], WARM, low=[(560, 390), (720, 380)]); g.cut([(616, 356), (690, 354), (698, 362), (690, 374), (610, 380)], STONE); g.seam((640, 356), (636, 378)); g.screw((600, 354), (700, 384), r=3.2)
    g.plate([(714, 374, 5), (752, 354, 4), (884, 350, 3), (896, 356, 3), (1012, 352, 4), (1020, 358, 3), (1006, 369, 5), (900, L(900) + 14, 20), (740, L(740) + 16, 6)], WARM, fold=[(716, 367), (756, 361), (884, 357), (896, 363), (1020, 359)], low=[(716, 382), (900, 370), (1012, 363)], paint=[(band, g.acc)])
    g.cut([(818, 368), (930, 366), (938, 370), (922, 375), (826, 384), (812, 381)], DARK); [g.seam((832 + i * 12, 368 - i * .2), (827 + i * 12, 382 - i * 1.0)) for i in range(8)]; g.screw((772, 377), (986, 361), r=3.2)
    g.plate([(388, 304, 5), (428, 272, 6), (470, 264, 8), (600, 264, 8), (880, 278, 40), (1000, 302, 4), (1012, 312, 4), (984, 324, 5), (812, 326, 4), (778, 340, 6), (566, 342, 5), (538, 330, 4), (398, 330, 5)], WHITE,
            fold=[(388, 300), (440, 288), (600, 286), (880, 296), (1014, 312)], low=[(380, 324), (540, 322), (570, 334), (776, 332), (808, 319), (1000, 318)], paint=[(band, g.acc)])
    g.seam((446, 266), (436, 290), (442, 328)); g.seam((726, 270), (700, 324), (692, 340)); g.seam((880, 279), (862, 324)); g.seam((590, 330), (680, 330), (692, 318)); g.seam((900, 302), (980, 312))
    g.cut([(476, 298), (574, 298), (566, 320), (470, 320)], HOLE); g.plate([(480, 301), (569, 301), (563, 317), (475, 317)], STEEL, 2); g.seam((500, 302), (497, 316)); g.seam((506, 309), (560, 309))
    g.pill(592, 676, 308, 6); g.plate([(596, 301), (614, 301), (610, 315), (592, 315)], DARK, 2); g.vents(888, 309, 5, 11, 3.4, 9, .5, .8); g.screw((412, 314), (456, 314), (710, 320), (846, 316), (968, 311)); g.pill(824, 850, 304, 4)
    g.teeth(730, 866, 274, 5, 9, 281); g.teeth(470, 700, 265, 5, 10)
    return g.at(sight_4x, 580, 262, .23)


def sniper():
    """Two long wedges that slide past each other: the upper hull points forward, the lower one runs back under it."""
    g = Gun(NORTH, .815, 66, 376, [(560, 560), (1010, 1150), (1020, 1160), (1226, 1520)], [(290, 306), (346, 346), (414, 406), (544, 492)]); Y = 346; band = [(824, 200), (872, 200), (760, 440), (712, 440)]
    g.tube(Y, [(840, 17), (972, 17), (972, 13), (984, 13), (984, 17), (996, 17), (996, 11), (1226, 9), (1226, 13), (1234, 13), (1234, 11), (1240, 11), (1240, 16), (1318, 16), (1318, 13), (1322, 13)])
    for y in (Y - 4, Y + 3): g.pill(1010, 1190, y, 2.6, col=(52, 54, 59))
    for x in (1250, 1272, 1294): g.cut([(x + 4, Y - 9), (x + 14, Y - 9), (x + 10, Y + 9), (x, Y + 9)], HOLE, 2)
    g.tube(Y, [(1229, 13.5), (1232, 13.5)], g.acc, 0)
    # stock: one beam, a tall shoulder piece, a hook for the other hand; open below
    g.plate([(330, 334), (330, 392), (250, 384, 20), (170, 388, 12), (158, 424, 14), (196, 440, 10), (200, 456, 6), (150, 466, 8), (92, 470, 6), (84, 336, 6)], FRAME)
    g.plate([(66, 326, 5), (92, 322, 4), (97, 390), (93, 474, 4), (70, 480, 6), (74, 392)], DARK); [g.seam((72, y), (94, y - 3)) for y in range(342, 474, 13)]
    g.plate([(100, 346, 5), (300, 346, 5), (318, 358, 5), (300, 374, 6), (166, 378, 14), (148, 420, 14), (150, 446, 6), (108, 454, 5)], WARM, fold=[(100, 353), (318, 353)], low=[(100, 440), (150, 432), (160, 372), (310, 366)])
    g.pill(196, 276, 362, 6); g.screw((122, 362), (122, 436), (294, 360)); g.seam((156, 347), (142, 400), (110, 404)); g.pin((180, 436), (110, 420))
    for x in (150, 236): g.tube(330, [(x, 3), (x + 10, 3)], STEEL); g.plate([(x, 316), (x + 10, 316), (x + 10, 346), (x, 346)], STEEL, 1); g.seam((x, 336), (x + 10, 336))
    g.plate([(96, 300, 6), (118, 290, 6), (286, 290, 6), (308, 304, 6), (296, 318, 5), (112, 322, 5)], WHITE, fold=[(96, 303), (308, 303)]); g.seam((148, 291), (142, 320)); g.pill(200, 262, 310, 5); g.screw((112, 311), (284, 310), r=3)
    # grip, magazine
    g.plate([(398, 402), (466, 400), (456, 436, 14), (428, 526, 6), (432, 544, 4), (366, 536, 4), (366, 522, 5), (398, 446, 12)], FRAME); g.plate([(412, 420, 6), (446, 418, 6), (416, 518, 5), (384, 514, 5)], SLATE); [g.seam((406 - i * 4, 444 + i * 12), (434 - i * 4, 440 + i * 12), on=True) for i in range(6)]
    g.plate([(378, 402), (400, 400), (404, 436, 10), (370, 526, 6), (358, 522, 4), (380, 444, 14)], WARM, fold=[(360, 412), (410, 410)]); g.screw((418, 530), r=3)
    g.tag = "magazine"
    g.plate([(566, 400), (650, 398), (654, 474, 3), (578, 482, 3)], SLATE); g.seam((588, 410), (596, 478)); g.seam((632, 408), (636, 474)); g.seam((594, 452), (634, 448)); g.plate([(574, 474), (658, 466), (660, 478), (576, 488)], DARK); g.plate([(576, 484), (660, 474), (660, 478), (576, 488)], g.acc, 1, drop=0)
    g.tag = "gun"
    # action body
    guard = [(470, 410, 6), (548, 408, 6), (542, 438, 10), (532, 446, 10), (484, 448, 14)]
    g.plate([(322, 330), (860, 330), (980, 344), (980, 366), (700, 392), (668, 414), (560, 420), (554, 448, 10), (540, 458, 12), (476, 458, 16), (456, 414, 10), (374, 412), (322, 398)], FRAME, holes=[guard], low=[(330, 396), (460, 402), (660, 402), (980, 360)])
    g.trigger(512, 408, .95); g.seam((330, 372), (352, 398)); g.tube(334, [(318, 9), (332, 9), (332, 7), (420, 7)], STEEL); g.tube(334, [(322, 9.5), (326, 9.5)], g.acc, 0); g.plate([(350, 352), (440, 352), (452, 362), (452, 390), (366, 390), (350, 378)], DARK); g.lever(468, 380, .9); g.pin((342, 390), (560, 398), (690, 380)); g.pill(374, 430, 380, 5); g.seam((560, 392), (580, 370), (690, 370))
    # lower hull and the flat rest
    g.plate([(560, 390, 5), (606, 366, 5), (990, 358, 4), (1010, 364, 3), (994, 374, 4), (900, 392, 14), (690, 402, 8), (664, 412, 6), (580, 414, 5)], WARM, fold=[(560, 382), (610, 373), (1010, 365)], low=[(560, 402), (680, 394), (1000, 372)], paint=[(band, g.acc)])
    g.plate([(716, 398, 4), (948, 380, 4), (962, 384, 4), (950, 396, 5), (740, 414, 6)], DARK); [g.seam((750 + i * 14, 403 - i * 1.1), (746 + i * 14, 411 - i * 1.1)) for i in range(13)]; g.screw((612, 392), (672, 388), (900, 377), (978, 367), r=3.2); g.pill(800, 866, 384, 5, 381)
    # gap: rod and blocks between the hulls
    g.tube(356, [(700, 5), (760, 5), (760, 7), (792, 7), (792, 4), (960, 4)], STEEL); g.plate([(880, 344), (930, 344), (930, 364), (886, 364)], FRAME); g.pill(892, 914, 354, 5); g.pin((922, 354), r=2.4)
    # upper hull
    g.plate([(378, 336, 5), (414, 308, 6), (460, 302, 6), (720, 302, 10), (900, 318, 40), (994, 338, 4), (1004, 346, 3), (980, 352, 4), (800, 350, 5), (764, 360, 6), (604, 362, 5), (584, 352, 4), (386, 354, 5)], WHITE,
            fold=[(378, 330), (424, 320), (720, 318), (900, 330), (1004, 346)], low=[(380, 348), (584, 346), (606, 355), (762, 353), (800, 344), (990, 346)], paint=[(band, g.acc)])
    g.cut([(470, 324), (596, 324), (588, 344), (464, 344)], HOLE); g.tube(334, [(474, 7), (586, 7)], PALE, 0); g.seam((500, 328), (500, 341)); g.pill(520, 566, 334, 4); g.vents(890, 335, 5, 9, 3, 9, .5, 1.2); g.screw((402, 340), (450, 340), (612, 338), (742, 342), (852, 342), r=3.3)
    g.seam((440, 303), (432, 322), (438, 353)); g.seam((690, 303), (670, 340), (664, 361)); g.seam((620, 350), (650, 350)); g.seam((790, 309), (770, 356)); g.badge(690, 324, 40, 11); g.teeth(700, 790, 302, 4, 8, 309); g.teeth(462, 690, 303, 5, 10)
    # bolt handle
    g.plate([(438, 330, 4), (454, 330, 4), (446, 362, 8), (424, 396, 6), (412, 392, 6), (430, 358, 8)], PALE); g.plate(ring_(416, 398, 12), PALE, 0, grad=.6); g.line([(410, 392), (420, 390)], (200, 204, 210), 2, .6)
    return g.at(sight_8x, 590, 299, .27)


# ==== VESPER: light and low, everything swept back; one long thin flash of colour along the flank
def smg():
    """The magazine sits behind the grip, so the gun is short although the barrel is not."""
    g = Gun(VESPER, 1.20, 224, 372, [(500, 484), (966, 976), (972, 982), (1040, 1066)], [(250, 260), (314, 314), (400, 390), (600, 540)], x0=88); Y = 314
    g.tube(Y, [(900, 18), (948, 18), (948, 13), (958, 13), (958, 17), (970, 17), (970, 11), (1040, 11), (1040, 16), (1050, 16), (1050, 14), (1056, 14), (1056, 18), (1140, 18), (1140, 14), (1146, 14)]); [g.pill(x, x + 14, Y - 2, 9) for x in (1066, 1092, 1118)]; g.tube(Y, [(1043, 16.5), (1048, 16.5)], g.acc, 0)
    # magazine behind the grip
    g.tag = "magazine"
    g.plate([(400, 392), (478, 390), (452, 596, 3), (376, 590, 3)], SLATE); g.seam((418, 400), (394, 590)); g.seam((460, 400), (436, 592)); g.seam((409, 480), (449, 484)); g.screw((416, 572), r=3); g.plate([(370, 584), (458, 592), (456, 608), (366, 600)], DARK); g.plate([(367, 596), (457, 604), (456, 608), (366, 600)], g.acc, 1, drop=0)
    g.tag = "gun"
    # grip
    g.plate([(588, 378), (668, 376), (652, 420, 14), (616, 520, 6), (620, 538, 4), (548, 528, 4), (548, 514, 5), (584, 424, 12)], FRAME); g.plate([(600, 400, 6), (640, 398, 6), (604, 510, 5), (568, 506, 5)], SLATE); [g.seam((592 - i * 5, 428 + i * 12), (626 - i * 5, 424 + i * 12), on=True) for i in range(6)]; g.screw((606, 524), r=3)
    # body with a cut-out at the back
    guard = [(676, 384, 6), (764, 374, 6), (752, 412, 12), (738, 420, 10), (694, 424, 16)]; hole = [(286, 340, 8), (380, 334, 8), (362, 390, 8), (274, 396, 8)]
    g.plate([(244, 300), (900, 296), (930, 312), (930, 340), (800, 362), (778, 372), (766, 416, 12), (748, 430, 12), (686, 434, 18), (664, 392, 12), (590, 392), (560, 400), (494, 404), (484, 424, 5), (388, 430, 5), (380, 408), (252, 422, 5)], FRAME, holes=[guard, hole], low=[(250, 408), (480, 398), (660, 384), (900, 346)])
    g.trigger(722, 380); g.plate([(226, 292, 5), (252, 286, 4), (256, 350), (250, 432, 4), (224, 438, 6), (230, 360)], DARK); [g.seam((230, y), (253, y - 3)) for y in range(306, 432, 13)]
    g.plate([(260, 326, 5), (396, 318, 5), (404, 326, 4), (380, 402, 6), (262, 412, 5)], WARM, holes=[hole], fold=[(258, 333), (404, 326)], low=[(262, 402), (384, 392)]); g.screw((272, 402), (392, 330), (276, 332))
    g.plate([(500, 346), (650, 346), (664, 356), (656, 380), (520, 390), (500, 378)], DARK); g.lever(596, 368); g.pill(526, 572, 368, 5); g.seam((580, 350), (580, 384)); g.plate([(484, 392), (500, 391), (498, 408), (482, 410)], STEEL, 2); g.pin((484, 360), (672, 366), (510, 396)); g.seam((410, 340), (490, 338), (490, 396)); g.seam((400, 412), (482, 408))
    # gap at the front
    g.tube(338, [(700, 7), (756, 7), (756, 5), (840, 5), (840, 7), (856, 7), (856, 5), (938, 5)], STEEL); g.plate([(864, 328), (926, 328), (926, 348), (870, 350)], FRAME); g.pill(878, 900, 338, 5); g.screw((914, 338), r=3)
    # front lower shell with a swept hand stop
    g.plate([(700, 366, 5), (746, 352, 4), (948, 344, 4), (956, 350, 3), (930, 364, 6), (880, 374, 14), (842, 440, 10), (808, 452, 6), (800, 442, 8), (814, 392, 12), (770, 374, 8), (720, 378, 5)], WARM, fold=[(700, 362), (750, 359), (956, 351)], low=[(700, 372), (820, 378), (836, 384), (806, 444)])
    g.plate([(832, 386, 6), (866, 378, 6), (836, 432, 6), (816, 438, 5)], DARK); [g.seam((830 - i * 3, 398 + i * 9), (854 - i * 5, 392 + i * 9)) for i in range(4)]; g.screw((752, 366), (912, 358), r=3.2); g.pill(784, 850, 364, 5, 361)
    # upper shell: a long low blade; side cover below it
    g.plate([(500, 330), (700, 330), (720, 340), (690, 358, 6), (520, 362, 6), (490, 346)], WARM, low=[(490, 350), (710, 346)]); g.pill(530, 600, 347, 5); g.screw((676, 346), (510, 348), r=3)
    g.plate([(232, 294, 5), (268, 268, 6), (420, 252, 30), (640, 250, 40), (800, 266, 40), (956, 302, 4), (966, 311, 3), (940, 322, 5), (770, 326, 5), (736, 338, 6), (500, 338, 5), (470, 318, 5), (244, 320, 5)], WHITE,
            fold=[(232, 288), (430, 270), (640, 268), (800, 284), (966, 311)], low=[(240, 313), (472, 311), (504, 330), (732, 330), (766, 318), (950, 316)], paint=[([(980, 308), (980, 322), (820, 316), (560, 288), (820, 302)], g.acc)])
    g.cut([(552, 300), (664, 300), (650, 322), (544, 322)], HOLE); g.plate([(556, 303), (658, 303), (647, 319), (549, 319)], STEEL, 2); g.seam((580, 304), (576, 318)); g.seam((586, 311), (640, 311)); g.pill(400, 500, 294, 6); g.plate([(406, 287), (424, 287), (420, 301), (402, 301)], DARK, 2)
    g.vents(296, 300, 5, 13, 3.6, 10, -.5); g.seam((370, 257), (384, 280), (376, 318)); g.seam((520, 251), (534, 274), (524, 337)); g.seam((700, 254), (716, 280), (700, 336)); g.screw((258, 303), (384, 306), (514, 320), (692, 320), (760, 312), (930, 312), r=3.3); g.teeth(700, 800, 256, 4, 8, 265); g.teeth(470, 690, 251, 5, 10)
    g.badge(286, 279, 40, 11); return g.at(sight_dot, 580, 247, .20)


def pistol():
    """Low slide, long nose, a grip that leans far back."""
    g = Gun(VESPER, 1.02, 280, 400, [(560, 560), (880, 970), (1004, 1094), (1014, 1144)], [(208, 216), (258, 258), (410, 398), (684, 600)], x0=230); Y = 258
    g.tube(Y, [(900, 17), (1014, 17), (1014, 20), (1026, 20), (1026, 16), (1032, 16)])
    # frame and grip
    guard = [(572, 338, 12), (712, 334, 10), (694, 392, 20), (676, 404, 14), (600, 408, 24)]
    g.plate([(330, 296), (352, 312, 20), (388, 340, 40), (376, 420, 60), (300, 616, 6), (296, 640, 5), (428, 660, 6), (440, 634, 10), (470, 540, 40), (520, 440, 30), (560, 414, 16), (592, 426, 18), (690, 422, 20), (718, 396, 20), (738, 352, 10), (934, 332, 5), (944, 296)], FRAME, 8, holes=[guard], low=[(330, 600), (470, 400), (720, 392), (940, 322)])
    g.plate([(402, 366, 14), (510, 360, 14), (516, 396, 20), (470, 480, 40), (424, 630, 6), (330, 616, 6), (404, 430, 40)], SLATE, fold=[(300, 374), (520, 368)]); [g.seam((380 - i * 11, 424 + i * 15), (540 - i * 9, 406 + i * 15), on=True) for i in range(12)]; g.badge(414, 382, 62, 20); g.screw((494, 378), (354, 604), r=5)
    g.plate([(322, 300, 4), (356, 306, 20), (394, 338, 40), (386, 420, 60), (318, 602, 6), (296, 600, 5), (364, 410, 60), (368, 350, 30), (334, 318, 10)], WARM, fold=[(300, 316), (400, 330)]); g.seam((352, 480), (376, 488))
    g.plate([(286, 634, 5), (430, 656, 5), (438, 672, 4), (426, 684, 5), (280, 662, 5)], DARK); g.plate([(281, 654), (428, 677), (426, 684), (280, 662)], g.acc, 1, drop=0); g.pill(320, 390, 650, 5, 661)
    g.trigger(634, 334, 1.35); g.lever(438, 326, 1.35); g.plate([(560, 312, 4), (610, 312, 4), (620, 326, 4), (566, 328, 4)], STEEL); [g.seam((572 + i * 8, 315), (574 + i * 8, 325)) for i in range(5)]; g.pin((520, 326), (548, 398), (724, 340), r=4)
    # lower nose shell
    g.plate([(700, 336, 6), (740, 306, 5), (944, 300, 4), (960, 308, 4), (944, 338, 6), (760, 356, 8), (728, 360, 6)], WARM, fold=[(700, 322), (745, 315), (960, 308)], low=[(710, 350), (760, 344), (950, 328)]); g.pill(790, 880, 328, 7, 324); g.screw((754, 330), (926, 318), r=4); g.seam((770, 306), (760, 354))
    # fixed front block and slide
    g.plate([(886, 224, 4), (962, 236, 8), (1004, 250, 5), (996, 288, 5), (880, 298, 4)], WARM, fold=[(880, 240), (1004, 256)], low=[(880, 288), (996, 280)]); [g.cut([(x + 5, 242 + d), (x + 15, 243 + d), (x + 7, 272 + d), (x - 3, 272 + d)], HOLE, 3) for x, d in ((910, 0), (936, 3), (962, 7))]; g.screw((984, 276), (894, 284), r=3.4)
    g.plate([(314, 268, 6), (344, 224, 8), (400, 212, 10), (700, 208, 40), (872, 220, 5), (884, 230, 4), (868, 296, 5), (716, 302, 6), (330, 302, 6)], WHITE, fold=[(314, 246), (400, 234), (700, 230), (884, 240)], low=[(314, 290), (716, 290), (880, 284)], paint=[([(900, 262), (900, 280), (720, 278), (440, 256), (720, 262)], g.acc)])
    g.cut([(600, 216, 4), (764, 217, 4), (742, 250, 5), (586, 250, 5)], HOLE); g.tube(233, [(592, 13), (654, 13), (654, 11), (750, 11)], STEEL, 0); g.seam((654, 222), (654, 245)); g.pill(676, 720, 233, 4); g.plate([(586, 219), (606, 219), (596, 249), (580, 249)], DARK, 2)
    for i in range(7): g.cut([(366 + i * 13 - 7, 246), (371 + i * 13 - 7, 246), (371 + i * 13 + 7, 288), (366 + i * 13 + 7, 288)], (120, 117, 109), 1.5)
    g.seam((470, 212), (490, 240), (474, 301)); g.seam((560, 210), (574, 246), (556, 280), (500, 280)); g.seam((790, 215), (806, 246), (792, 299)); g.screw((342, 282), (534, 266), (828, 288), (780, 232), r=4); g.pill(610, 700, 290, 5); g.plate([(938, 236), (946, 212), (956, 212), (966, 240)], DARK, 2); g.plate([(306, 284, 4), (322, 262, 4), (332, 300, 4), (316, 304, 4)], STEEL); g.teeth(700, 860, 210, 4, 9, 219)
    return g.at(sight_dot, 474, 211, .22)


# ==== GRANITE: thick blocks with cut corners, six-sided bolts, a broad upright band
def octo(x0, y0, x1, y1, c=14, r=3): return [(x0 + c, y0, r), (x1 - c, y0, r), (x1, y0 + c, r), (x1, y1 - c, r), (x1 - c, y1, r), (x0 + c, y1, r), (x0, y1 - c, r), (x0, y0 + c, r)]


def shotgun():
    g = Gun(GRANITE, .874, 54, 340, [(738, 738), (1068, 1168), (1138, 1238), (1214, 1414)], [(244, 264), (300, 300), (394, 378), (542, 480)]); Y = 300; T = 352; band = [(652, 200), (712, 200), (712, 420), (652, 420)]
    # tubes, clamp, wide mouth
    g.tube(T, [(720, 18), (1150, 18), (1150, 22), (1176, 22), (1176, 17), (1184, 17)], FRAME); g.tube(Y, [(720, 23), (1214, 23), (1214, 30), (1228, 30), (1228, 26), (1238, 26), (1238, 32), (1296, 34), (1296, 30), (1302, 30)]); g.tube(Y, [(1229, 27), (1237, 27)], g.acc, 0); g.pill(1250, 1280, Y - 3, 11)
    g.plate(octo(1090, 270, 1138, 380, 10), FRAME, fold=[(1090, 284), (1138, 284)]); g.screw((1114, 326), r=7, hexa=True); g.seam((1092, 340), (1136, 340)); g.pin((1102, 368), (1126, 368)); g.plate([(1246, 268), (1252, 248), (1266, 248), (1272, 268)], g.acc, 2)
    # stock: a deep block with a cut-through
    hole = [(168, 356, 12), (300, 344, 10), (314, 356, 8), (300, 388, 12), (184, 416, 12), (168, 402, 10)]
    g.plate([(76, 300), (430, 276), (430, 392), (416, 408, 14), (384, 524, 8), (376, 542, 6), (296, 532, 6), (292, 514, 8), (324, 430, 16), (250, 440, 20), (120, 478, 8), (80, 478, 4)], FRAME, holes=[hole], low=[(80, 462), (322, 408), (400, 392)])
    g.plate([(110, 338, 8), (330, 318, 8), (350, 336, 8), (344, 384, 10), (318, 404, 10), (180, 444, 10), (112, 452, 8)], WARM, holes=[hole], fold=[(110, 348), (350, 328)], low=[(112, 440), (180, 432), (344, 386)])
    g.plate([(98, 296, 8), (120, 282, 8), (376, 262, 8), (400, 276, 8), (400, 300, 8), (376, 318, 8), (116, 340, 8), (98, 330, 8)], WHITE, fold=[(98, 302), (400, 281)], low=[(98, 328), (400, 304)]); g.screw((122, 312), (374, 292), r=7, hexa=True); g.screw((130, 432), (326, 340), r=5.5, hexa=True); g.pill(176, 262, 308, 8, 302); g.seam((156, 280), (156, 336)); g.seam((300, 268), (300, 325))
    g.plate([(54, 294, 8), (86, 288, 5), (90, 486, 5), (58, 490, 8)], DARK); [g.plate([(58, y), (86, y - 2), (86, y + 8), (58, y + 10)], SLATE, 2, drop=0) for y in range(308, 480, 21)]
    g.plate([(342, 428, 6), (396, 418, 6), (368, 522, 5), (314, 516, 5)], SLATE); [g.seam((320 - i * 4, 446 + i * 12), (400 - i * 4, 438 + i * 12), on=True) for i in range(6)]; g.screw((364, 532), r=4, hexa=True)
    # body
    guard = [(424, 398, 8), (530, 398, 8), (530, 424, 10), (516, 438, 8), (438, 438, 8), (424, 424, 8)]
    g.plate([(396, 262, 6), (760, 262, 6), (760, 372, 8), (740, 388, 8), (552, 394, 6), (548, 436, 10), (530, 454, 8), (426, 454, 10), (404, 432, 10), (396, 390, 6)], FRAME, holes=[guard], low=[(396, 378), (760, 372)]); g.trigger(478, 396, .95)
    g.plate([(566, 380, 4), (724, 376, 4), (716, 390, 4), (576, 394, 4)], DARK); g.pill(590, 696, 385, 5); g.lever(424, 374, .95); g.pin((414, 414), (546, 384), (748, 372), r=4)
    # guard over the barrel, seen as a second layer with square ports
    g.plate([(738, 268, 6), (1052, 268, 8), (1068, 284, 6), (1068, 310, 6), (1048, 322, 6), (738, 326, 6)], WARM, fold=[(738, 280), (1068, 284)], low=[(738, 314), (1068, 308)])
    for i in range(5): g.cut(octo(788 + i * 50, 288, 822 + i * 50, 306, 5, 2), HOLE, 2)
    g.screw((758, 298), (1052, 298), r=5.5, hexa=True); g.teeth(780, 1040, 268, 6, 13)
    # body shells
    g.plate([(416, 332, 6), (740, 332, 6), (752, 344, 5), (740, 370, 8), (566, 374, 6), (548, 384, 6), (430, 384, 6), (416, 370, 6)], WARM, low=[(416, 372), (552, 372), (740, 360)], paint=[(band, g.acc)]); g.pill(576, 636, 352, 7); g.badge(456, 346, 38, 14); g.screw((440, 366), (728, 350), r=5.5, hexa=True); g.seam((500, 334), (500, 382))
    g.plate([(404, 288, 6), (428, 252, 6), (456, 244, 8), (728, 244, 8), (756, 266, 6), (756, 322, 6), (736, 340, 6), (584, 340, 6), (568, 330, 5), (430, 330, 6), (404, 314, 6)], WHITE, fold=[(404, 280), (440, 264), (756, 268)], low=[(404, 318), (570, 318), (586, 328), (756, 328)], paint=[(band, g.acc)])
    g.cut(octo(500, 278, 634, 312, 8), HOLE); g.plate(octo(505, 282, 629, 308, 6), STEEL, 2); g.seam((530, 283), (530, 307)); g.pill(546, 612, 295, 5); g.screw((430, 296), (736, 298), (474, 316), r=7, hexa=True); g.seam((652, 245), (652, 338)); g.seam((712, 245), (712, 338)); g.seam((484, 246), (484, 328)); g.vents(438, 274, 3, 11, 5, 10, 0)
    # the pump, a thick block with cut corners
    g.plate([(812, 336, 6), (1050, 336, 6), (1072, 352, 6), (1060, 392, 8), (1030, 408, 8), (836, 408, 8), (806, 388, 8), (800, 352, 6)], WHITE, fold=[(800, 350), (1072, 350)], low=[(800, 388), (1066, 386)]); g.plate([(846, 360, 6), (1022, 360, 6), (1034, 372, 5), (1018, 402, 6), (850, 402, 6), (836, 386, 5)], SLATE); [g.pill(864 + i * 3, 1010 - i * 5, 371 + i * 10.5, 5, col=(30, 32, 36)) for i in range(3)]; g.screw((822, 364), (1048, 364), r=6, hexa=True)
    g.teeth(462, 700, 244, 6, 13)
    return g.at(sight_2x, 566, 238, .23)


def heavy():
    g = Gun(GRANITE, .861, 42, 366, [(860, 860), (1040, 1120), (1112, 1192), (1200, 1400)], [(238, 258), (300, 300), (402, 384), (556, 498)]); Y = 300; band = [(700, 150), (762, 150), (762, 600), (700, 600)]
    # barrel in a slotted jacket, gas tube, two legs
    g.tube(Y, [(860, 20), (1200, 18), (1200, 24), (1212, 24), (1212, 20), (1222, 20), (1222, 27), (1304, 27), (1304, 23), (1312, 23)]); [g.cut(octo(1234 + i * 24, Y - 12, 1248 + i * 24, Y + 10, 4, 2), HOLE, 2) for i in range(3)]; g.tube(Y, [(1213, 21), (1221, 21)], g.acc, 0); g.tube(352, [(860, 13), (1096, 13), (1096, 9), (1130, 9)], FRAME)
    g.tag = "legs"
    for a, b in ((1070, 1016), (1088, 1072)): g.plate([(a - 9, 372), (a + 9, 372), (b + 8, 572), (b - 8, 572)], FRAME); g.plate([(a - 5 - (a - b) * .42, 450), (a + 5 - (a - b) * .42, 450), (b + 5, 560), (b - 5, 560)], STEEL, 2); g.plate([(b - 24, 566, 4), (b + 20, 566, 4), (b + 28, 582, 4), (b - 30, 582, 4)], DARK)
    g.tag = "gun"
    g.plate(octo(1040, 268, 1112, 388, 12), FRAME, fold=[(1040, 284), (1112, 284)]); g.screw((1076, 300), r=9, hexa=True); g.screw((1076, 368), r=7, hexa=True); g.seam((1042, 334), (1110, 334)); g.plate([(1080, 268), (1086, 236), (1098, 236), (1104, 270)], DARK, 2)
    g.plate(octo(820, 270, 1040, 330, 10), FRAME); [g.cut(octo(850 + i * 46, 288, 884 + i * 46, 312, 6, 2), HOLE, 2) for i in range(4)]
    # stock
    hole = [(150, 340, 12), (280, 332, 10), (292, 344, 8), (276, 376, 12), (166, 398, 12), (150, 386, 10)]
    g.plate([(66, 288), (380, 276), (380, 398), (306, 404, 16), (120, 446, 8), (70, 446, 4)], FRAME, holes=[hole], low=[(70, 432), (300, 392), (380, 384)])
    g.plate([(98, 322, 8), (310, 308, 8), (332, 326, 8), (322, 376, 10), (300, 392, 10), (160, 424, 10), (100, 428, 8)], WARM, holes=[hole], fold=[(98, 332), (332, 318)], low=[(100, 418), (160, 412), (326, 374)])
    g.plate([(86, 284, 8), (108, 270, 8), (346, 256, 8), (370, 270, 8), (370, 290, 8), (346, 308, 8), (104, 324, 8), (86, 314, 8)], WHITE, fold=[(86, 290), (370, 274)], low=[(86, 312), (370, 294)]); g.screw((110, 298), (346, 284), r=7, hexa=True); g.screw((118, 410), (310, 330), r=5.5, hexa=True); g.pill(160, 250, 294, 8, 289); g.seam((140, 268), (140, 321)); g.seam((280, 260), (280, 312))
    g.plate([(42, 282, 8), (74, 276, 5), (78, 454, 5), (46, 458, 8)], DARK); [g.plate([(46, y), (74, y - 2), (74, y + 8), (46, y + 10)], SLATE, 2, drop=0) for y in range(296, 446, 21)]
    # grip and the closed ammunition box
    g.plate([(366, 404), (446, 402), (436, 440, 14), (404, 536, 6), (408, 556, 4), (330, 546, 4), (330, 530, 5), (366, 448, 12)], FRAME); g.plate([(380, 422, 6), (424, 420, 6), (390, 526, 5), (350, 522, 5)], SLATE); [g.seam((374 - i * 5, 446 + i * 12), (410 - i * 5, 442 + i * 12), on=True) for i in range(6)]; g.screw((394, 542), r=4, hexa=True)
    g.tag = "magazine"
    g.plate([(548, 392), (772, 392), (784, 420, 8), (784, 520, 8), (752, 566, 10), (590, 566, 10), (556, 532, 8), (548, 440)], SLATE, fold=[(548, 412), (784, 412)]); g.plate([(572, 424, 8), (754, 424, 8), (766, 438, 6), (766, 508, 8), (738, 548, 8), (606, 548, 8), (572, 514, 8)], WARM, fold=[(572, 438), (766, 438)], low=[(572, 508), (766, 504)], paint=[(band, g.acc)])
    g.screw((592, 446), (748, 450), (612, 528), (730, 528), r=7, hexa=True); g.seam((572, 482), (700, 482)); g.pill(606, 676, 462, 8); g.seam((700, 426), (700, 546)); g.plate([(628, 382), (700, 382), (694, 416, 5), (634, 416, 5)], DARK); g.screw((664, 400), r=6, hexa=True); g.plate([(620, 560), (724, 560), (716, 574), (628, 574)], DARK)
    g.tag = "gun"
    # body
    guard = [(454, 412, 8), (540, 412, 8), (540, 438, 10), (526, 450, 8), (468, 450, 8), (454, 438, 8)]
    g.plate([(352, 262, 6), (880, 262, 6), (880, 372, 8), (850, 392, 8), (556, 402, 6), (556, 448, 10), (538, 466, 8), (456, 466, 10), (436, 446, 10), (430, 412, 8), (352, 408, 6)], FRAME, holes=[guard], low=[(352, 394), (560, 392), (880, 372)]); g.trigger(500, 410, .95)
    g.plate([(372, 360), (520, 360), (532, 372), (532, 396), (390, 398), (372, 386)], DARK); g.lever(400, 380); g.pill(450, 514, 380, 6); g.pin((364, 398), (548, 384), (866, 366), r=4)
    # lower front shell, body shells, hinged top cover
    g.plate([(770, 366, 6), (800, 348, 6), (1012, 342, 6), (1030, 354, 5), (1012, 378, 8), (900, 398, 8), (800, 402, 8), (776, 390, 6)], WARM, fold=[(770, 358), (1030, 353)], low=[(770, 390), (1020, 368)]); g.plate([(836, 366, 5), (972, 360, 5), (980, 368, 4), (962, 382, 5), (844, 392, 5)], DARK); [g.seam((856 + i * 14, 367 - i * .6), (852 + i * 14, 389 - i * 1.0)) for i in range(8)]; g.screw((800, 378), (1000, 358), r=6, hexa=True)
    g.plate([(540, 336, 6), (836, 336, 6), (850, 346, 5), (826, 366, 6), (780, 392, 6), (566, 396, 6), (540, 372, 6)], WARM, low=[(540, 380), (800, 372), (846, 350)], paint=[(band, g.acc)]); g.pill(584, 680, 362, 8); g.screw((562, 356), (786, 356), r=6, hexa=True); g.seam((700, 338), (700, 392)); g.seam((762, 338), (762, 392))
    g.plate([(360, 292, 6), (384, 250, 8), (412, 238, 8), (812, 238, 8), (872, 262, 6), (886, 278, 6), (886, 318, 6), (862, 338, 6), (560, 344, 6), (540, 334, 5), (384, 334, 6), (360, 316, 6)], WHITE, fold=[(360, 284), (396, 262), (816, 262), (886, 284)], low=[(360, 322), (542, 322), (562, 332), (886, 322)], paint=[(band, g.acc)])
    g.cut(octo(560, 278, 684, 318, 8), HOLE); g.plate(octo(565, 282, 679, 314, 6), STEEL, 2); g.seam((590, 283), (590, 313)); g.pill(606, 664, 298, 6); g.pill(440, 530, 300, 7); g.plate(octo(444, 290, 466, 310, 4, 2), DARK, 2)
    g.seam((544, 239), (544, 333)); g.seam((700, 239), (700, 340)); g.seam((762, 239), (762, 339)); g.screw((384, 304), (424, 318), (784, 318), (866, 304), r=7.5, hexa=True); g.vents(800, 292, 4, 26, 6, 14, .0); g.vents(392, 276, 3, 11, 5, 10, 0)
    # carry handle, top cover hinge
    g.plate([(556, 240, 4), (572, 224, 5), (700, 224, 5), (716, 240, 4)], FRAME, fold=[(556, 230), (716, 230)]); g.screw((580, 233), (694, 233), r=3.6, hexa=True)
    g.plate([(828, 250), (866, 262), (886, 238, 8), (1016, 238, 8), (1040, 270), (1070, 270), (1044, 216, 10), (868, 214, 12)], DARK, fold=[(828, 223), (1070, 224)]); g.plate([(890, 211, 6), (1012, 212, 6), (1016, 241, 6), (888, 241, 6)], SLATE, fold=[(888, 219), (1016, 219)]); [g.seam((904 + i * 12, 222), (904 + i * 12, 240)) for i in range(9)]; g.screw((856, 244), (1046, 252), r=5, hexa=True)
    g.badge(446, 262, 46, 14); g.teeth(404, 548, 238, 6, 13)
    return g.at(sight_2x, 476, 232, .24)


# ==== the sights: (0, 0) is the middle of the foot on the rail, drawn large and put on the guns at about a quarter of the size
def sight_dot(g):
    """VESPER. An open window on a low foot: a fin swept back over the lens, cut out to save weight."""
    g.wx, g.wy, g.tr = warp([(-326, -380), (312, 366)]), warp([(-346, -232), (-92, -76), (0, 0)]), 0.86
    g.acc = VESPER
    g.plate([(-236, 24, 8), (-222, -10), (40, -10), (52, 24, 8)], DARK); g.screw((-180, 8), (0, 8), r=12, hexa=True); g.plate([(-262, 0, 6), (-250, -40, 8), (250, -40, 8), (268, 0, 6)], FRAME); g.pill(80, 200, -18, 12); g.seam((-240, -14), (60, -14))
    g.plate([(98, -92), (118, -92), (24, -318), (4, -318)], (96, 128, 140), 2); g.line([(104, -110), (24, -300)], (214, 232, 238), 4, .7)
    g.plate([(286, -56, 10), (150, -262, 60), (70, -338, 16), (-6, -346, 10), (-32, -322, 20), (-96, -168, 70), (-250, -112, 10), (-250, -56, 10)], DARK, holes=[[(6, -296, 14), (56, -290, 20), (204, -88, 14), (-30, -92, 16), (-56, -150, 40)]])
    g.plate([(312, -44, 6), (296, -74, 10), (164, -262, 60), (84, -334, 20), (30, -340, 8), (52, -304, 14), (140, -236, 60), (226, -96, 20), (140, -72, 14), (-210, -72, 10), (-262, -96, 8), (-318, -84, 10), (-326, -44, 8)], WHITE,
            fold=[(-330, -70), (120, -70), (240, -90), (150, -244), (30, -330)], paint=[([(196, -250), (216, -250), (300, -40), (280, -40)], VESPER), ([(168, -250), (180, -250), (264, -40), (252, -40)], VESPER)])
    g.plate([(-302, -84), (-288, -126, 8), (-244, -148, 10), (-158, -148, 8), (-134, -120), (-120, -84)], WARM, fold=[(-310, -126), (-120, -126)]); g.cut([(-136, -138), (-122, -114), (-116, -94), (-132, -94)], HOLE); g.vents(-262, -106, 4, 26, 8, 20)
    g.plate(ring_(-46, -62, 36), DARK, 0); g.plate(ring_(-46, -62, 28), SLATE, 0, grad=.5); g.ticks(-46, -62, 28, 35, 21); g.cut([(-59, -66), (-33, -66), (-33, -58), (-59, -58)], HOLE, 2)
    g.pill(30, 120, -56, 9); g.screw((-296, -62), (-150, -60), (178, -60), (74, -318), r=8); g.seam((-210, -70), (-196, -44)); g.seam((200, -80), (190, -44)); return g


def sight_2x(g):
    """GRANITE. A short thick block with cut corners round a wide tube; big bolts."""
    g.wx, g.wy, g.tr = warp([(-342, -450), (380, 490)]), warp([(-366, -272), (-300, -224), (-176, -140), (-72, -60), (0, 0)]), 0.74
    g.acc = GRANITE; Y = -176
    g.plate([(-210, 30, 8), (-196, -10), (206, -10), (220, 30, 8)], DARK); g.screw((-140, 10), (150, 10), r=19, hexa=True); g.pill(-60, 70, 12, 10)
    g.plate([(-250, 0, 6), (-240, -52, 12), (-190, -78, 12), (200, -78, 12), (250, -52, 12), (262, 0, 6)], FRAME, fold=[(-250, -58), (262, -58)]); g.seam((-120, -76), (-130, -4)); g.seam((130, -76), (140, -4)); g.pill(-90, 96, -34, 14)
    g.tube(Y, [(-342, 82), (-326, 90), (-308, 90), (-308, 76), (-292, 76), (-292, 86), (-268, 86), (-268, 72), (-200, 72)], DARK); [g.line([(x, Y - 74), (x, Y + 74)], (16, 17, 20), 3, .6) for x in (-258, -246, -234)]
    g.tube(Y, [(210, 86), (290, 86), (290, 98), (344, 98), (344, 92), (352, 92)], FRAME); g.line([(318, Y - 96), (318, Y + 96)], (16, 17, 20), 3, .6)
    g.plate([(-226, -128, 8), (-214, -262, 10), (-168, -300, 10), (196, -300, 10), (246, -262, 10), (262, -128, 8), (214, -72, 10), (-178, -72, 10)], WARM, low=[(-226, -112), (262, -112)], paint=[([(60, -400), (150, -400), (150, 0), (60, 0)], GRANITE)])
    g.plate([(-196, -196, 6), (-190, -268, 10), (-152, -306, 10), (176, -306, 10), (228, -266, 10), (236, -196, 6), (190, -164, 10), (40, -164, 8), (14, -190, 8), (-60, -190, 8), (-90, -164, 8), (-160, -164, 10)], WHITE, fold=[(-200, -262), (240, -262)], paint=[([(60, -400), (150, -400), (150, 0), (60, 0)], GRANITE)])
    g.plate([(-88, -300), (-76, -340, 8), (26, -340, 8), (40, -300)], DARK); g.plate([(-68, -338), (-62, -366, 6), (12, -366, 6), (18, -338)], SLATE); [g.seam((x, -362), (x, -342)) for x in range(-50, 12, 11)]
    g.plate(ring_(-24, -134, 50), DARK, 0); g.plate(ring_(-24, -134, 40, 8, .39), SLATE, 4, grad=.5); g.cut([(-40, -138), (-8, -138), (-8, -130), (-40, -130)], HOLE, 3)
    g.screw((-160, -226), (196, -226), (-176, -110), (216, -110), r=17, hexa=True); g.vents(-120, -232, 3, 34, 11, 26, .0); g.seam((60, -304), (60, -76)); g.seam((150, -304), (150, -76)); g.seam((-196, -150), (-90, -150)); g.plate([(172, -152), (232, -152), (226, -132), (172, -132)], STONE, 3)
    g.plate([(268, Y - 108, 8), (380, Y - 108, 6), (380, Y - 84, 6), (330, Y - 70, 8), (268, Y - 70, 8)], WHITE, fold=[(268, Y - 92), (380, Y - 92)]); g.screw((296, Y - 82), r=9, hexa=True); return g


def sight_4x(g):
    """NORTHLIGHT. A straight tube with a slim wedge housing; a zoom ring with a thumb lever at the back."""
    g.wx, g.wy, g.tr = warp([(-500, -590), (510, 600)]), warp([(-334, -238), (-258, -188), (-168, -124), (-112, -82), (0, 0)]), 0.74
    g.acc = NORTH; Y = -168
    for x in (-150, 130): g.plate([(x - 60, 26, 6), (x - 52, -8), (x + 52, -8), (x + 60, 26, 6)], DARK); g.screw((x, 9), r=13, hexa=True)
    g.plate([(-250, 0, 5), (-238, -30, 8), (236, -30, 8), (252, 0, 5)], FRAME); g.pill(-60, 40, -14, 10)
    for x in (-150, 130): g.plate([(x - 46, -26), (x - 34, -130, 10), (x + 40, -130, 10), (x + 52, -26)], FRAME, 4); g.seam((x - 38, -70), (x + 46, -70)); g.screw((x + 2, -50), r=11, hexa=True)
    g.tube(Y, [(-500, 60), (-488, 68), (-462, 68), (-462, 58), (-440, 58), (-440, 64), (-388, 64), (-388, 54), (-372, 54), (-372, 66), (-300, 66), (-300, 50), (190, 50), (270, 74), (382, 74), (382, 80), (396, 80), (396, 76), (492, 76), (492, 82), (510, 82)], FRAME)
    for x in range(-364, -304, 9): g.line([(x, Y - 62), (x, Y + 62)], (18, 19, 22), 3, .7)
    g.tube(Y, [(-384, 55), (-377, 55)], NORTH, 0); g.plate([(-352, Y - 60), (-346, Y - 112, 8), (-326, Y - 116, 8), (-312, Y - 60)], STEEL); g.line([(420, Y - 74), (420, Y + 74)], (18, 19, 22), 3, .7); g.line([(470, Y - 74), (470, Y + 74)], (18, 19, 22), 3, .7)
    band = [(214, -400), (276, -400), (120, 0), (58, 0)]
    g.plate([(-286, -150, 6), (-236, -122, 8), (60, -112, 8), (250, -140, 8), (300, -156, 5), (300, -180), (-286, -180)], WARM, low=[(-286, -138), (60, -126), (300, -156)], paint=[(band, NORTH)])
    g.plate([(-300, -176, 8), (-252, -232, 12), (-120, -246, 12), (180, -258, 14), (356, -246, 8), (386, -226, 6), (352, -196, 8), (190, -170, 10), (-60, -160, 10), (-96, -148, 6), (-250, -152, 8)], WHITE, fold=[(-300, -206), (-120, -216), (180, -228), (386, -224)], low=[(-300, -166), (-60, -172), (190, -184), (360, -204)], paint=[(band, NORTH)])
    g.plate([(-66, -250), (-58, -274, 6), (66, -276, 6), (78, -254)], DARK); g.plate([(-44, -274), (-38, -322, 8), (46, -322, 8), (54, -274)], SLATE); [g.seam((x, -318), (x, -278)) for x in range(-28, 48, 9)]; g.plate([(-34, -320), (-28, -334, 5), (38, -334, 5), (44, -320)], DARK)
    g.plate(ring_(4, -196, 42), DARK, 0); g.plate(ring_(4, -196, 33), SLATE, 0, grad=.5); g.plate(ring_(4, -196, 17), STEEL, 0, grad=.5); g.ticks(4, -196, 34, 41, 25)
    g.pill(-220, -110, -192, 11); g.vents(258, -216, 4, 24, 8, 19); g.screw((-262, -184), (-76, -178), (92, -188), (334, -224), (-200, -138), r=8.5); g.seam((-130, -245), (-150, -200), (-140, -152)); g.seam((190, -257), (166, -176)); g.seam((-60, -176), (-46, -156)); return g


def sight_8x(g):
    """NORTHLIGHT. Long and slim: one shell round the eye end, one round the big front lens, the bare tube and tall knobs between them."""
    g.wx, g.wy, g.tr = warp([(-604, -720), (604, 720)]), warp([(-330, -232), (-282, -206), (-186, -136), (-96, -70), (0, 0)]), 0.74
    g.acc = NORTH; Y = -186
    for x in (-196, 150): g.plate([(x - 56, 26, 6), (x - 48, -8), (x + 48, -8), (x + 56, 26, 6)], DARK); g.screw((x, 9), r=12, hexa=True); g.plate([(x - 60, 0, 5), (x - 54, -26, 6), (x + 54, -26, 6), (x + 60, 0, 5)], FRAME)
    for x in (-196, 150): g.plate([(x - 40, -24), (x - 28, -150, 10), (x + 28, -150, 10), (x + 40, -24)], FRAME, 4, holes=[[(x - 14, -110, 8), (x + 14, -110, 8), (x + 18, -52, 8), (x - 18, -52, 8)]])
    g.tube(Y, [(-596, 58), (-584, 66), (-560, 66), (-560, 56), (-536, 56), (-536, 62), (-470, 62), (-470, 52), (-300, 52), (-280, 38), (236, 38), (340, 80), (430, 80), (430, 86), (444, 86), (444, 80), (586, 80), (586, 87), (604, 87)], FRAME)
    for x in (470, 500, 530, 560): g.line([(x, Y - 80), (x, Y + 80)], (18, 19, 22), 3, .7)
    for x in range(-528, -474, 9): g.line([(x, Y - 60), (x, Y + 60)], (18, 19, 22), 3, .7)
    g.tube(Y, [(434, 87), (441, 87)], NORTH, 0); [g.tube(Y, [(x - 26, 44), (x + 26, 44)], DARK) for x in (-196, 150)]; [g.screw((x, Y + 22), (x, Y - 22), r=8, hexa=True) for x in (-196, 150)]
    g.plate([(-470, -196, 8), (-420, -250, 12), (-300, -258, 10), (-236, -232, 8), (-256, -206, 8), (-300, -160, 10), (-330, -126, 8), (-430, -126, 8)], WHITE, fold=[(-470, -222), (-236, -230)], low=[(-470, -150), (-290, -150)]); g.plate([(-452, -156), (-326, -156), (-344, -120, 6), (-430, -120, 6)], WARM)
    g.pill(-410, -320, -196, 10); g.screw((-436, -196), (-284, -212), (-390, -138), r=8); g.seam((-330, -256), (-352, -158))
    band = [(446, -400), (500, -400), (344, 0), (290, 0)]
    g.plate([(214, -160, 6), (300, -112, 10), (430, -96, 8), (520, -108, 6), (548, -140, 6), (548, -170), (214, -180)], WARM, low=[(214, -140), (300, -126), (548, -126)], paint=[(band, NORTH)])
    g.plate([(178, -200, 8), (232, -242, 10), (330, -282, 14), (520, -282, 10), (568, -262, 6), (548, -226, 8), (430, -186, 10), (250, -168, 8)], WHITE, fold=[(178, -214), (330, -252), (568, -254)], low=[(178, -186), (250, -178), (430, -198), (560, -238)], paint=[(band, NORTH)])
    g.vents(476, -238, 4, 22, 7, 17); g.screw((250, -200), (408, -236), (330, -130), (500, -130), r=8); g.seam((360, -281), (330, -180)); g.pill(262, 320, -218, 9)
    g.plate([(-90, -216), (-84, -244, 8), (74, -244, 8), (80, -216)], DARK); g.plate([(-52, -242), (-46, -316, 8), (36, -316, 8), (42, -242)], SLATE); [g.seam((x, -312), (x, -262)) for x in range(-36, 38, 8)]; g.seam((-50, -254), (40, -254)); g.plate([(-40, -314), (-34, -330, 5), (24, -330, 5), (30, -314)], NORTH, 3)
    g.plate(ring_(-6, Y, 54), DARK, 0); g.plate(ring_(-6, Y, 44), SLATE, 0, grad=.5); g.plate(ring_(-6, Y, 24), STEEL, 0, grad=.5); g.ticks(-6, Y, 45, 53, 29); g.cut([(-16, Y - 3), (4, Y - 3), (4, Y + 3), (-16, Y + 3)], HOLE, 2)
    return g


SIGHTS = {k: globals()[k] for k in ("sight_dot", "sight_2x", "sight_4x", "sight_8x")}
GUNS = {k: globals()[k] for k in ("pistol", "smg", "rifle", "shotgun", "sniper", "heavy") if k in globals()}
if __name__ == "__main__":
    out = None
    if "--sheet" in ARGS: i = ARGS.index("--sheet"); out = ARGS[i + 1]; del ARGS[i:i + 2]
    big = lambda f, k: (lambda: Gun(NORTH).at(f, W / 2, 384 + 115 * k, k))
    GUNS |= {n: big(SIGHTS[n], k) for n, k in (("sight_dot", 1.5), ("sight_2x", 1.24), ("sight_4x", 1.0), ("sight_8x", .85))}
    done = {n: GUNS[n]().save(n) for n in ARGS or GUNS}
    if out:
        s = Image.new("RGB", (W + 20, (len(done) + 1) // 2 * 392 + 150), (22, 28, 44))
        for i, (im, a) in enumerate(done.values()):
            s.paste(im.resize((672, 384), Image.LANCZOS), (6 + i % 2 * 680, 4 + i // 2 * 392)); s.paste((235, 235, 235), (10 + i * 222, s.height - 138), a.resize((216, 123), Image.LANCZOS))
        s.save(out, quality=93)
