"""Base drawings of the LEVEL 3 guns (just below the orb guns: calm bone shells over visible working parts, no orb), for the generator to finish (level3_prompts.py).
Side view, front to the right, our own shapes.  python level3_mock.py [name ...] -> raw/level3_<name>.jpg   (ideas and moving parts: level3_NOTES.md)"""
import math
import os
import sys
import numpy as np
from scipy.ndimage import distance_transform_edt, gaussian_filter
_a = sys.argv[1:]
_s = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "smg_mock2.py"), encoding="utf-8").read()
exec(compile(_s[:_s.index("THUMB2 =")], "smg_mock2.py", "exec"), globals())      # W, HH, H, BACK and flow()

SS = 2                                                                            # drawn at twice the size
BONE, IVORY = (206, 199, 183), (222, 217, 204)                                    # the calm shells
GUN, DARK, STEEL, BRIGHT = (84, 88, 96), (44, 47, 53), (138, 141, 146), (184, 186, 188)   # frame, deep frame, working steel, polished steel
BRASS, COPPER, PETROL, AMBER = (184, 142, 74), (176, 104, 66), (27, 58, 61), (255, 176, 64)   # belt and gears, coils, everything a hand holds, the one lamp
OFFW, SNOW, BLUE, COAL, ORANGE, SUEDE = (204, 201, 190), (222, 224, 224), (104, 126, 140), (52, 54, 58), (222, 112, 36), (40, 74, 76)      # painted metal: worn off-white, white, harbour blue; dark parts; the sniper's accents
LIGHT = np.array([-0.30, -0.72, 0.62]); LIGHT /= np.linalg.norm(LIGHT)
HALF = LIGHT + np.array([0, 0, 1.0]); HALF /= np.linalg.norm(HALF)
_r = np.random.default_rng(5)
NOISE = sum(gaussian_filter(_r.standard_normal((HH * SS, W * SS)).astype(np.float32), s) * s for s in (1.2, 5, 18)); NOISE /= NOISE.std()
E_ = lambda cx, cy, rx, ry, a0, a1, n=24: [(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]
_arc = E_


class Oval(list):
    """A full circle or oval that remembers its middle, so Long can move it without stretching it."""


def E_(cx, cy, rx, ry, a0, a1, n=24):
    p = _arc(cx, cy, rx, ry, a0, a1, n)
    if abs(a1 - a0) < 360: return p
    p = Oval(p); p.at = (cx, cy, rx, ry); return p


class Gun:
    def __init__(s):
        s.a = np.asarray(BACK.resize((W * SS, HH * SS)), np.float32).copy()

    # ---- painting
    def _box(s, pts, pad):
        x, y = [p[0] for p in pts], [p[1] for p in pts]
        return max(int((min(x) - pad) * SS), 0), max(int((min(y) - pad) * SS), 0), min(int((max(x) + pad) * SS), W * SS), min(int((max(y) + pad) * SS), HH * SS)

    def _mask(s, poly, holes, soft, box):
        x0, y0, x1, y1 = box; m = Image.new("L", (x1 - x0, y1 - y0)); d = ImageDraw.Draw(m)
        d.polygon([(x * SS - x0, y * SS - y0) for x, y in poly], fill=255)
        for h in holes: d.polygon([(x * SS - x0, y * SS - y0) for x, y in h], fill=0)
        g = gaussian_filter(np.asarray(m, np.float32) / 255, max(soft * SS, 0.7))
        return np.clip((g - 0.5) * max(soft * SS, 0.7) * 2.2 + 0.5, 0, 1)

    def _put(s, box, m, rgb):
        x0, y0, x1, y1 = box; v = s.a[y0:y1, x0:x1]; v += (np.clip(rgb, 0, 255) - v) * m[..., None]

    def _shadow(s, box, m, k=0.6, dy=5, blur=5):
        x0, y0, x1, y1 = box; g = gaussian_filter(np.roll(m, int(dy * SS), 0), blur * SS); s.a[y0:y1, x0:x1] *= (1 - k * g * (1 - m))[..., None]

    def shell(s, poly, col, r=9, crown=26, holes=(), soft=2.5, gloss=0.22, wear=1.0, shadow=0.6, step=None):
        """A sculpted part: rounded edge of radius r, the whole face domed by crown, lit from above; step = how far in from the edge a raised second level begins."""
        box = s._box(poly, 26); m = s._mask(poly, holes, soft, box); x0, y0, x1, y1 = box
        if shadow: s._shadow(box, m, shadow)
        if col is BONE: r, crown = r * 0.8, crown * 0.62                          # calm but firm, not blown up
        d = gaussian_filter(distance_transform_edt(m > 0.5), 1.4); R_ = r * SS
        h = R_ * 0.9 * np.sqrt(np.clip(1 - (1 - np.clip(d / R_, 0, 1)) ** 2, 0, 1))
        if step is None: step = 9 if col is BONE else 0
        if step: h += 1.5 * SS * np.clip((d - step * SS) / (1.6 * SS), 0, 1)
        h = gaussian_filter(h, 1.5) + crown * SS * gaussian_filter((m > 0.5).astype(np.float32), 15 * SS) * 0.9
        gy, gx = np.gradient(h); n = np.stack([-gx, -gy, np.ones_like(gx)], -1); n /= np.linalg.norm(n, axis=-1, keepdims=True)
        dif = np.clip(n @ LIGHT, 0, 1); sp = np.clip(n @ HALF, 0, 1) ** 26
        nz = NOISE[y0:y1, x0:x1]
        c = np.array(col, np.float32) * (0.30 + 1.02 * dif)[..., None] * (1 + 0.018 * wear * nz)[..., None]
        chip = np.clip((nz - 1.5) * 2.2, 0, 1) * np.clip(1 - d / (3.2 * SS), 0, 1) * wear          # paint gone at the edges
        c = c * (1 - 0.45 * chip[..., None]) + 255 * gloss * sp[..., None]
        s._put(box, m, c); s.last = (box, m); return s

    def crease(s, pts, k=0.21, lam=26):
        """A sharp fold across the last shell: lit above the line, in shade below it, both fading out."""
        (x0, y0, x1, y1), m = s.last; T = lambda x, y: (x * SS - x0, y * SS - y0); p = [T(*q) for q in pts]
        a = Image.new("L", (x1 - x0, y1 - y0), 255); ImageDraw.Draw(a).line(p, fill=0, width=1); d = distance_transform_edt(np.asarray(a) > 0) / SS
        b = Image.new("L", a.size); ImageDraw.Draw(b).polygon(p + [(p[-1][0], 9999), (p[0][0], 9999)], fill=1); lo = gaussian_filter(np.asarray(b, np.float32), 0.8)
        xs = (np.arange(x1 - x0) - p[0][0]) / max(p[-1][0] - p[0][0], 1); e = np.clip(np.minimum(xs, 1 - xs) * 7, 0, 1)[None]
        s.a[y0:y1, x0:x1] *= (1 + m * e * np.exp(-d / lam) * k * (1 - 2.1 * lo))[..., None]; return s

    def lathe(s, p0, p1, prof, col, gloss=0.5, shadow=0.55, dark=0.0):
        """A turned part from p0 to p1; prof = [(how far along 0..1, radius)], the same place twice is a step."""
        L = math.hypot(p1[0] - p0[0], p1[1] - p0[1]); ux, uy = (p1[0] - p0[0]) / L, (p1[1] - p0[1]) / L; rm = max(r for _t, r in prof)
        c4 = [(p[0] + a * rm, p[1] + b * rm) for p in (p0, p1) for a in (-1, 1) for b in (-1, 1)]; box = s._box(c4, 14); x0, y0, x1, y1 = box
        yy, xx = np.mgrid[y0:y1, x0:x1].astype(np.float32) / SS; dx, dy = xx - p0[0], yy - p0[1]; u = dx * ux + dy * uy; v = -dx * uy + dy * ux
        ts = np.array([t * L for t, _r in prof]) + np.arange(len(prof)) * 1e-3; rs = np.array([r for _t, r in prof], np.float32); rad = np.maximum(np.interp(u, ts, rs), 0.5)
        m = np.clip((rad - np.abs(v)) * SS + 0.5, 0, 1) * np.clip((u) * SS + 0.5, 0, 1) * np.clip((L - u) * SS + 0.5, 0, 1)
        if shadow: s._shadow(box, m, shadow)
        k = np.clip(v / rad, -1, 1); nz = np.sqrt(1 - k * k * 0.98); n = np.stack([-uy * k, ux * k, nz], -1)
        dif = np.clip(n @ LIGHT, 0, 1); sp = np.clip(n @ HALF, 0, 1) ** 22; back = np.clip(n[..., 1] - 0.55, 0, 1) * 0.35
        slope = np.abs(np.interp(u + 0.8, ts, rs) - np.interp(u - 0.8, ts, rs)); line = np.clip(slope * 0.25, 0, 0.55)
        c = np.array(col, np.float32) * (0.22 + 1.05 * dif + back)[..., None] * (1 - line)[..., None] * (1 + 0.02 * NOISE[y0:y1, x0:x1])[..., None] + 255 * gloss * 0.55 * sp[..., None]
        s._put(box, m, c * (1 - dark)); return s

    def draw(s, fn, *pts, pad=8, a=1.0, clip=False):
        """Flat strokes: fn(ImageDraw, T) with T(x, y) to local pixels, drawn on what is there."""
        box = s._box(pts, pad); x0, y0, x1, y1 = box; t = Image.fromarray(np.clip(s.a[y0:y1, x0:x1], 0, 255).astype(np.uint8)); old = s.a[y0:y1, x0:x1].copy()
        fn(ImageDraw.Draw(t), lambda x, y: (x * SS - x0, y * SS - y0))
        if clip:                                                                  # only on the last shell
            f = np.zeros((HH * SS, W * SS), np.float32); (u0, v0, u1, v1), m = s.last; f[v0:v1, u0:u1] = m; a = a * f[y0:y1, x0:x1, None]
        s.a[y0:y1, x0:x1] = old + (np.asarray(t, np.float32) - old) * a; return s

    def plate(s, poly, col, c=7, slope=0.75, holes=(), soft=0.7, gloss=0.14, wear=1.0, shadow=0.6, sink=False):
        """Painted sheet metal: a flat face with a wide crisp chamfer of width c, paint rubbed off to bare metal along the edges; sink = a recess."""
        box = s._box(poly, 26); m = s._mask(poly, holes, soft, box); x0, y0, x1, y1 = box
        if shadow and not sink: s._shadow(box, m, shadow)
        L = [(q[i - 1], q[i]) for q in (poly, *holes) for i in range(len(q)) if q[i - 1] != q[i]]
        if len(L) <= 60:                                                          # the true distance to the edge keeps the chamfers of straight plates clean
            yy, xx = np.mgrid[y0:y1, x0:x1].astype(np.float32) / SS; d = np.full(m.shape, 1e9, np.float32)
            for (ax, ay), (bx, by) in L: ux, uy = bx - ax, by - ay; t = np.clip(((xx - ax) * ux + (yy - ay) * uy) / (ux * ux + uy * uy), 0, 1); d = np.minimum(d, np.hypot(xx - ax - t * ux, yy - ay - t * uy))
            d *= m > 0.02
        else: d = gaussian_filter(distance_transform_edt(m > 0.5), 2.2) / SS
        h = gaussian_filter(np.clip(d, 0, c) * slope * SS * (-1 if sink else 1), 0.9)
        gy, gx = np.gradient(h); n = np.stack([-gx, -gy, np.ones_like(gx)], -1); n /= np.linalg.norm(n, axis=-1, keepdims=True)
        dif = np.clip(n @ LIGHT, 0, 1); sp = np.clip(n @ HALF, 0, 1) ** 30; nz = NOISE[y0:y1, x0:x1]
        ys = np.linspace(1.05, 0.90, y1 - y0)[:, None]; f = (0.32 + 0.98 * dif) * ys * (1 + 0.018 * wear * nz) * (1 - 0.055 * wear * np.clip(-nz - 0.8, 0, 1.5))
        q = np.array(col, np.float32) * f[..., None]
        rub = np.clip(np.clip(1.5 - np.abs(d - 0.8), 0, 1) * np.clip((nz - 0.15) * 2, 0, 1) + np.clip(1.2 - np.abs(d - c), 0, 1) * np.clip((nz - 0.7) * 2, 0, 1), 0, 1) * min(wear, 1.4) * 0.6
        q = q * (1 - rub[..., None]) + np.array((176, 172, 164), np.float32) * f[..., None] * rub[..., None] + 255 * gloss * sp[..., None]
        s._put(box, m, q); s.last = (box, m); return s

    def pack(s, x0, y0, x1, y1, seed, n=26):
        """A bay full of small working parts: blocks, pipes and pins, for the places between the shells."""
        s.plate([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], (24, 25, 29), c=4, sink=True, wear=0); q = np.random.default_rng(seed)
        for i in range(n):
            w, h = q.uniform(14, 46), q.uniform(8, 20); x, y = q.uniform(x0 + 4, max(x1 - w - 4, x0 + 5)), q.uniform(y0 + 4, max(y1 - h - 4, y0 + 5)); c = [GUN, COAL, STEEL, GUN, COAL, BRASS if i % 9 == 0 else GUN][i % 6]
            if q.random() < 0.45: s.lathe((x, y + h / 2), (x + w, y + h / 2), [(0, h * 0.42), (0.3, h * 0.42), (0.3, h * 0.28), (0.75, h * 0.28), (0.75, h * 0.40), (1, h * 0.40)], c, 0.5)
            else: s.plate(cut([(x, y), (x + w, y), (x + w, y + h), (x, y + h)], 3), c, c=3, wear=0.6, gloss=0.25)
        return s

    # ---- small parts
    def line(s, pts, col, w=1.4, a=1.0, clip=False):
        return s.draw(lambda d, T: d.line([T(*p) for p in pts], fill=col, width=max(int(w * SS), 1), joint="curve"), *pts, a=a, clip=clip)

    def seam(s, pts):
        """A gap between two plates: a dark line with a lit lower lip."""
        s.line([(x + 0.6, y + 1.7) for x, y in pts], (240, 236, 226), 1.1, 0.45); return s.line(pts, (34, 34, 36), 1.8, 0.85)

    def slot(s, poly, soft=1.5):
        """A hole in a shell with depth."""
        s.shell([(x, y + 1.8) for x, y in poly], (238, 233, 220), r=1, crown=0, soft=soft, shadow=0, wear=0); return s.shell(poly, (16, 17, 20), r=5, crown=-14, soft=soft, gloss=0, shadow=0, wear=0)

    def bolt(s, x, y, r=6, col=GUN):
        s.shell(E_(x, y, r + 1.6, r + 1.6, 0, 360), (26, 27, 30), r=2, crown=0, soft=0.6, shadow=0, wear=0); s.shell(E_(x, y, r, r, 0, 360), col, r=3, crown=2, soft=0.6, shadow=0, gloss=0.4, wear=0)
        return s.shell([(x + r * 0.5 * math.cos(math.radians(30 + 60 * i)), y + r * 0.5 * math.sin(math.radians(30 + 60 * i))) for i in range(6)], (18, 18, 20), r=1, crown=0, soft=0.4, shadow=0, wear=0)

    def bolts(s, *pts, r=6, col=GUN):
        for x, y in pts: s.bolt(x, y, r, col)
        return s

    def spring(s, p0, p1, r, turns, col=BRIGHT, w=4.2):
        L = math.hypot(p1[0] - p0[0], p1[1] - p0[1]); ux, uy = (p1[0] - p0[0]) / L, (p1[1] - p0[1]) / L
        s.lathe(p0, p1, [(0, r * 0.45), (1, r * 0.45)], STEEL, 0.6)
        for i in range(turns):
            a, b = L * i / turns, L * (i + 0.62) / turns
            A = (p0[0] + ux * a + uy * r, p0[1] + uy * a - ux * r); B = (p0[0] + ux * b - uy * r, p0[1] + uy * b + ux * r)
            s.line([A, B], (22, 23, 26), w + 2.2); s.line([A, B], tuple(int(c * 0.75) for c in col), w); s.line([(A[0], A[1]), ((A[0] * 2 + B[0]) / 3, (A[1] * 2 + B[1]) / 3)], tuple(min(255, int(c * 1.25)) for c in col), w * 0.5)
        return s

    def hose(s, pts, r=9, col=(46, 49, 54), rib=0, ends=True):
        p = pts if len(pts) > 40 else curve(pts); s.line([(x, y + 4) for x, y in p], (4, 5, 9), r * 2 + 3, 0.55)
        for k, f in ((1.0, 0.45), (0.78, 0.8), (0.52, 1.15), (0.22, 1.75)):
            s.line([(x - (1 - k) * r * 0.25, y - (1 - k) * r * 0.55) for x, y in p], tuple(min(255, int(c * f)) for c in col), r * 2 * k)
        if rib:
            q = 0.0
            for i in range(1, len(p)):
                dx, dy = p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]; l = math.hypot(dx, dy) or 1; q += l
                if q >= rib: q = 0; s.line([(p[i][0] - dy / l * r * 0.95, p[i][1] + dx / l * r * 0.95), (p[i][0] + dy / l * r * 0.95, p[i][1] - dx / l * r * 0.95)], (14, 15, 18), 2, 0.8)
            for a, b in ((p[0], p[7]), (p[-1], p[-8])) if ends else ():
                l = math.hypot(b[0] - a[0], b[1] - a[1]); u = ((b[0] - a[0]) / l, (b[1] - a[1]) / l); s.lathe((a[0] - u[0] * 5, a[1] - u[1] * 5), (a[0] + u[0] * 16, a[1] + u[1] * 16), [(0, r * 1.2), (0.4, r * 1.2), (0.4, r * 1.45), (0.75, r * 1.45), (0.75, r * 1.15), (1, r * 1.15)], STEEL)
        return s

    def guard(s, x0, x1, top, low, tx, w=13):
        """Trigger guard and trigger, drawn before the grip that hides its back end."""
        out = flow([(x0, top), (x0, top), (x1 - 6, top), (x1 - 6, top), (x1 + 4, top + (low - top) * 0.45), (x1 - 16, low - 6), (x1 - 46, low + 3), (x0, low - 10), (x0, low - 10)])
        inn = flow([(x0 + 4, top + 6), (x0 + 4, top + 6), (x1 - w - 8, top + 8), (x1 - w - 1, top + (low - top) * 0.45), (x1 - w - 16, low - w - 5), (x1 - 50, low - w), (x0 + 4, low - w - 9), (x0 + 4, low - w - 9)])
        s.shell(out, GUN, r=5, crown=6, holes=(inn,), soft=1.5, gloss=0.35)
        return s.shell(flow([(tx, top + 2), (tx + 17, top + 2), (tx + 18, top + 18), (tx + 5, top + 42), (tx - 3, top + 38), (tx + 4, top + 20)]), BRIGHT, r=4, crown=6, gloss=0.4)

    def gear(s, cx, cy, r, teeth, col=BRASS, hub=0.3):
        p = []
        for i in range(teeth):
            for da, k in ((-0.30, 0.86), (-0.17, 1), (0.17, 1), (0.30, 0.86)): t = 2 * math.pi * (i + da) / teeth; p.append((cx + r * k * math.cos(t), cy + r * k * math.sin(t)))
        s.shell(p, col, r=3, crown=3, soft=1.2, gloss=0.35); s.shell(E_(cx, cy, r * 0.74, r * 0.74, 0, 360), tuple(int(c * 0.62) for c in col), r=4, crown=6, soft=0.8, shadow=0.5)
        for i in range(3):
            t = 120 * i - 70; s.shell(E_(cx, cy, r * 0.62, r * 0.62, t, t + 62, 10) + E_(cx, cy, r * 0.44, r * 0.44, t + 80, t + 18, 10), (16, 17, 20), r=2, crown=0, soft=1.2, shadow=0, wear=0)
        return s.shell(E_(cx, cy, r * hub, r * hub, 0, 360), tuple(int(c * 0.9) for c in col), r=6, crown=5, soft=0.6, gloss=0.5).bolt(cx, cy, r * hub * 0.45, STEEL)

    def fins(s, x0, x1, top, low, n, col=GUN, w=0.55, lean=0):
        """Upright cooling fins between two curves top(x) and low(x)."""
        q = (x1 - x0) / n
        for i in range(n):
            a = x0 + q * i; b = a + q * w; s.shell([(a + lean, top(a)), (b + lean, top(b)), (b, low(b)), (a, low(a))], col, r=2.5, crown=0, soft=0.7, gloss=0.3, shadow=0.35, wear=0.4)
        return s

    def rail(s, x0, x1, y, h=13, y1=None):
        """A short sight rail (y at x0, y1 at x1)."""
        y1 = y if y1 is None else y1; f = lambda x: y + (y1 - y) * (x - x0) / (x1 - x0)
        s.shell([(x0 - 6, f(x0) + h), (x0, f(x0) + 5), (x1, f(x1) + 5), (x1 + 6, f(x1) + h)], DARK, r=2, crown=0, soft=0.8); x = x0
        while x < x1 - 8: s.shell([(x, f(x)), (x + 9, f(x + 9)), (x + 9, f(x + 9) + 7), (x, f(x) + 7)], GUN, r=2, crown=0, soft=0.7, shadow=0, gloss=0.35); x += 15
        return s

    def lamp(s, x, y, r=5):
        yy, xx = np.mgrid[0:HH * SS, 0:W * SS]; g = np.exp(-((xx / SS - x) ** 2 + (yy / SS - y) ** 2) / (2 * (r * 2.4) ** 2)); s.a += g[..., None] * np.array(AMBER, np.float32) * 0.42
        s.shell(E_(x, y, r + 2, r + 2, 0, 360), (22, 22, 25), r=2, crown=0, soft=0.6, shadow=0, wear=0); return s.shell(E_(x, y, r, r, 0, 360), AMBER, r=3, crown=4, soft=0.6, gloss=0.6, shadow=0, wear=0)

    def belt(s, path, length, step, shade=lambda t: 1.0, flip=1, case=BRASS, tip=(112, 104, 98)):
        """An open belt: closed metal capsules side by side along path(t), t 0..1 -> (x, y, squeeze); each lies across the path, tip to the front."""
        n = 400; P = [path(i / n) for i in range(n + 1)]; acc, t = 0.0, []
        for i in range(1, n + 1):
            acc += math.hypot(P[i][0] - P[i - 1][0], P[i][1] - P[i - 1][1])
            if acc >= step * P[i][2]: t.append(i); acc = 0.0
        for i in t:
            x, y, q = P[i]; a, b = P[max(i - 3, 0)], P[min(i + 3, n)]; tx, ty = b[0] - a[0], b[1] - a[1]; l = math.hypot(tx, ty) or 1; nx, ny = ty / l * flip, -tx / l * flip
            f = shade(i / n); r = step * q * 0.47; p0, p1 = (x - nx * length / 2, y - ny * length / 2), (x + nx * length / 2, y + ny * length / 2)
            k = lambda c: tuple(v * f for v in c); at = lambda u: (p0[0] + (p1[0] - p0[0]) * u, p0[1] + (p1[1] - p0[1]) * u)
            s.lathe(p0, at(0.70), [(0, r), (0.06, r), (0.06, r * 0.72), (0.11, r * 0.72), (0.11, r), (1, r)], k(case), 0.6 * f, shadow=0.4)
            s.lathe(at(0.70), p1, [(0, r * 0.95), (0.25, r * 0.86), (0.7, r * 0.66), (1, r * 0.36)], k(tip), 0.6 * f, shadow=0)
            for u in (0.22, 0.46): s.lathe(at(u), at(u + 0.085), [(0, r * 1.04), (1, r * 1.04)], k((62, 64, 70)), 0.4 * f, shadow=0)
        return s

    def save(s, name):
        im = Image.fromarray(np.clip(s.a, 0, 255).astype(np.uint8)).resize((W, HH), Image.LANCZOS); im.save(os.path.join(H, "raw", f"level3_{name}.jpg"), quality=95); return im


def cut(p, k=8):
    """A polygon with every corner cut off straight; k = how much (one number, or one for each corner, 0 = sharp)."""
    o = []; K = k if isinstance(k, (list, tuple)) else [k] * len(p)
    for i, b in enumerate(p):
        if not K[i]: o.append(b); continue
        for q in (p[i - 1], p[(i + 1) % len(p)]): l = math.hypot(q[0] - b[0], q[1] - b[1]); t = min(K[i] / l, 0.45); o.append((b[0] + (q[0] - b[0]) * t, b[1] + (q[1] - b[1]) * t))
    return o


def curve(p, n=16):
    """A smooth open line through the points."""
    q = [p[0], *p, p[-1]]; o = []
    for i in range(1, len(q) - 2):
        a, b, c, d = q[i - 1:i + 3]
        for k in range(n):
            t = k / n; o.append(tuple(0.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return o + [p[-1]]


def ribs(g, pts, h, step=13, col=(16, 48, 50)):
    """Short grooves along a line, for the rubber where a hand holds."""
    p = curve(pts, 40); q = 0.0
    for i in range(1, len(p)):
        dx, dy = p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]; l = math.hypot(dx, dy) or 1; q += l
        if q >= step: q = 0; g.line([(p[i][0] - dy / l * h / 2, p[i][1] + dx / l * h / 2), (p[i][0] + dy / l * h / 2, p[i][1] - dx / l * h / 2)], col, 3.2, 0.9, True)


def smg_a():
    """The belt runs round the front of a round belly; the shell of the belly flows back into one loop, whose lower half curls up into a free standing tusk: the grip."""
    g = Gun()
    # ---- the short stacked front, from the back forward
    g.shell([(880, 262), (1010, 262), (1040, 300), (1040, 430), (1000, 452), (880, 480)], (24, 25, 29), r=6, crown=-10, gloss=0)
    g.lathe((880, 402), (1060, 402), [(0, 9), (1, 9)], STEEL); g.spring((892, 402), (1030, 402), 19, 9)
    g.lathe((1022, 402), (1100, 402), [(0, 24), (0.55, 24), (0.55, 16), (0.9, 16), (1, 12)], BRASS)
    g.lathe((880, 268), (1096, 268), [(0, 17), (0.78, 17), (0.78, 21), (0.9, 21), (0.9, 12), (1, 10)], STEEL)                             # gas tube
    g.lathe((870, 332), (1172, 332), [(0, 36), (0.16, 36), (0.16, 28), (0.60, 27), (0.60, 41), (0.68, 41), (0.68, 36), (0.95, 36), (1, 32)], GUN)               # barrel and its brake
    g.slot(flow([(1102, 312), (1146, 312), (1154, 319), (1146, 326), (1102, 326)])); g.slot(flow([(1102, 340), (1146, 340), (1154, 347), (1146, 354), (1102, 354)]))
    g.fins(922, 1046, lambda x: 294, lambda x: 370, 9, GUN, 0.55, 5)
    g.hose([(884, 470), (930, 486), (980, 462), (1022, 446), (1060, 424), (1066, 380)], 8, rib=9)
    g.shell(flow([(1040, 238), (1040, 238), (1078, 246), (1096, 280), (1088, 336), (1096, 392), (1084, 432), (1052, 446), (1030, 436), (1046, 396), (1044, 336), (1050, 284)]), GUN, r=7, crown=14, gloss=0.35)   # the bracket that holds them
    g.bolts((1072, 270), (1068, 418), r=6, col=STEEL)
    # ---- the frame: loop, belly
    hole = flow([(308, 330), (330, 284), (400, 266), (500, 270), (580, 302), (612, 372), (606, 456), (566, 520), (480, 536), (390, 506), (322, 444), (298, 386)])
    g.shell(flow([(232, 206), (232, 206), (330, 222), (440, 220), (560, 196), (700, 178), (820, 194), (902, 262), (934, 360), (928, 470), (880, 566), (796, 634), (690, 654), (590, 630), (470, 598), (350, 552), (262, 494), (206, 436),
                  (206, 436), (240, 384), (252, 310), (244, 250)]), DARK, r=12, crown=30, holes=(hole,), gloss=0.2)
    # ---- the hand rest: a saddle under the front with a hook that keeps the hand behind the muzzle
    g.shell(flow([(884, 536), (930, 512), (1010, 492), (1070, 468), (1108, 470), (1120, 506), (1104, 566), (1084, 566), (1056, 540), (990, 560), (920, 596), (850, 632), (816, 616)]), BONE, r=9, crown=20).crease(curve([(860, 584), (940, 540), (1030, 512), (1110, 486)]))
    g.shell(flow([(884, 590), (985, 540), (1056, 518), (1096, 522), (1100, 566), (1084, 566), (1056, 544), (990, 566), (920, 602), (862, 634)]), PETROL, r=7, crown=10, gloss=0.08); ribs(g, [(890, 604), (985, 554), (1056, 532)], 18)
    # ---- the belt, open, from under the top bridge down into the belly
    g.shell(flow([(742, 200), (820, 214), (900, 300), (920, 418), (880, 540), (790, 624), (726, 620), (760, 415)]), (24, 25, 29), r=8, crown=-20, gloss=0)
    ell = lambda t: (722 + 96 * math.sin(math.pi * t), 416 - 214 * math.cos(math.pi * t), 0.45 + 0.55 * math.sin(math.pi * t) ** 0.7)
    g.belt(ell, 82, 22, lambda t: 0.35 + 0.65 * math.sin(math.pi * t) ** 0.6)
    # ---- toothed collar in front of the belt
    for a in range(-66, 70, 6):
        x, y = 736 + 130 * math.cos(math.radians(a)), 416 + 214 * math.sin(math.radians(a)); g.shell([(x - 9, y - 5), (x + 6, y - 6), (x + 6, y + 6), (x - 9, y + 5)], STEEL, r=2, crown=0, soft=0.7, shadow=0.3)
    g.shell(E_(736, 416, 132, 218, -84, 82) + E_(736, 416, 194, 214, 80, -78), GUN, r=8, crown=30, gloss=0.35, step=10)
    g.bolts((888, 306), (912, 416), (886, 520), r=6, col=STEEL); g.lamp(908, 364, 5)
    # ---- the calm shell: heel, top bar, back half of the belly, with a bite at the belt where the feed wheel turns
    g.gear(752, 424, 62, 17, STEEL, 0.34)
    bite = [(p[0], p[1]) for p in E_(760, 424, 74, 72, 100, 262)]
    big = flow([(236, 212), (236, 212), (340, 228), (450, 226), (570, 202), (700, 186), (724, 190), (760, 250), (778, 330)], 14)[:-28] + [(772, 322), (782, 352)] + bite[::-1] + [(782, 496)] + flow([(782, 500), (764, 560), (732, 612),
          (690, 634), (640, 618), (606, 578), (634, 500), (642, 400), (612, 312), (540, 262), (430, 256), (330, 272), (276, 300), (276, 300), (250, 250)])[14:-28]
    g.shell(big, BONE, r=10, crown=34, soft=2).crease(curve([(262, 250), (400, 244), (540, 232), (640, 262), (708, 330)])).crease(curve([(640, 470), (668, 540), (740, 560)]), 0.14)
    g.seam(curve([(566, 204), (586, 236), (646, 246), (700, 232), (748, 236)])); g.slot(flow([(652, 284), (668, 274), (742, 284), (752, 294), (742, 302), (668, 294)]))
    g.bolts((286, 248), (738, 320), (738, 540), (676, 604), r=6)
    # ---- the lower half of the loop curls up into the tusk; the shoulder pad
    g.shell(flow([(590, 560), (640, 604), (690, 640), (650, 646), (590, 632), (500, 608), (470, 580), (520, 566)]), GUN, r=8, crown=16, gloss=0.3)
    g.shell(flow([(466, 330), (498, 322), (522, 344), (518, 386), (502, 420), (506, 456), (494, 494), (510, 530), (530, 570), (520, 606), (470, 600), (430, 560), (440, 460), (452, 380)]), PETROL, r=12, crown=26, gloss=0.1); ribs(g, [(494, 380), (482, 450), (492, 540)], 24, 15)
    g.shell(flow([(214, 440), (262, 462), (330, 510), (392, 528), (416, 490), (424, 420), (440, 356), (470, 324), (496, 324), (474, 370), (460, 430), (454, 500), (466, 556), (500, 604), (430, 588), (350, 556), (262, 498)]), BONE, r=9, crown=20)
    g.bolts((436, 566), (320, 528), r=6)
    g.shell(flow([(222, 204), (222, 204), (250, 210), (272, 280), (268, 352), (244, 416), (222, 446), (200, 440), (200, 440), (232, 384), (244, 312), (236, 250)]), PETROL, r=8, crown=12, gloss=0.08); ribs(g, [(238, 236), (256, 310), (240, 390), (218, 432)], 22, 15)
    g.shell(flow([(536, 262), (580, 270), (612, 306), (612, 340), (588, 318), (560, 306), (538, 296)]), GUN, r=7, crown=8, gloss=0.3)
    g.shell(flow([(556, 288), (578, 294), (580, 326), (570, 368), (554, 386), (548, 378), (558, 350), (558, 316)]), BRIGHT, r=5, crown=8, gloss=0.4)                                                                      # trigger
    # ---- top bridge that swallows the belt, nose shell, rail, belly keel
    g.shell(flow([(664, 182), (664, 182), (800, 176), (900, 188), (1000, 212), (1072, 240), (1086, 258), (1060, 268), (960, 254), (890, 252), (846, 250), (800, 222), (730, 206), (664, 200)]), BONE, r=8, crown=20).crease(curve([(760, 196), (880, 212), (1070, 254)]))
    g.seam(curve([(856, 182), (884, 214), (880, 250)])); g.bolts((920, 212), (1046, 246), r=5)
    g.shell(flow([(622, 192), (640, 172), (640, 172), (806, 172), (806, 172), (836, 186), (780, 184), (700, 188)]), GUN, r=4, crown=4, gloss=0.3); g.rail(640, 800, 162)
    g.shell(flow([(640, 632), (700, 612), (780, 606), (850, 574), (890, 552), (878, 596), (806, 650), (710, 672), (650, 654)]), GUN, r=9, crown=20, gloss=0.35, step=8); g.bolts((704, 644), (826, 610), r=6, col=STEEL)
    g.save("smg_a")


def smg_b():
    """A sea snail: the belt winds round the body in a spiral, between bone whorls that get smaller to the front."""
    g = Gun(); cy = 400
    hx = lambda x0, R, a=0.0, b=1.0, n=30, B=34, sl=112: [(x0 - sl * t + B * math.sin(math.pi * t), cy - R * math.cos(math.pi * t)) for t in (a + (b - a) * i / n for i in range(n + 1))]
    # ---- barrel, pilot tube, lip
    g.lathe((960, 330), (1112, 330), [(0, 15), (0.7, 15), (0.7, 20), (0.92, 20), (1, 14)], STEEL)
    g.lathe((960, 452), (1086, 440), [(0, 14), (0.55, 14), (0.55, 8), (0.85, 8), (0.85, 13), (1, 13)], BRASS)
    g.lathe((950, 392), (1196, 392), [(0, 40), (0.30, 38), (0.30, 30), (0.52, 30), (0.52, 44), (0.60, 44), (0.60, 38), (0.94, 38), (1, 33)], GUN)
    for x in (1116, 1152): g.slot(E_(x, 392, 11, 17, 0, 360))
    g.fins(1030, 1072, lambda x: 356, lambda x: 428, 4, STEEL, 0.5)
    # ---- the loop with its two openings
    h1 = flow([(300, 336), (322, 288), (396, 266), (458, 274), (468, 322), (446, 402), (418, 482), (386, 530), (336, 492), (304, 414)])
    h2 = flow([(556, 288), (612, 292), (640, 340), (634, 430), (604, 518), (556, 562), (500, 566), (486, 524), (506, 440), (530, 350)])
    g.shell(flow([(256, 212), (330, 214), (450, 208), (570, 192), (700, 186), (760, 210), (740, 400), (700, 596), (620, 628), (520, 626), (400, 598), (296, 540), (244, 474), (252, 400), (252, 300)]), DARK, r=12, crown=30, holes=(h1, h2), gloss=0.2)
    # ---- the claw for the front hand
    g.shell(flow([(846, 520), (900, 500), (962, 474), (986, 500), (984, 556), (962, 616), (916, 662), (880, 668), (872, 650), (896, 612), (900, 566), (872, 552)]), PETROL, r=12, crown=26, gloss=0.1); ribs(g, [(934, 520), (934, 580), (900, 650)], 30, 15)
    g.shell(flow([(930, 484), (972, 462), (1002, 480), (1006, 548), (984, 616), (934, 668), (884, 686), (870, 672), (908, 654), (950, 606), (968, 550), (962, 506)]), BONE, r=9, crown=18)
    # ---- the grooves, the belt in them, the whorls between
    g.shell(hx(720, 180) + hx(1010, 128, 1, 0), (24, 25, 29), r=8, crown=-10, gloss=0)
    for x0, R in ((790, 200), (926, 164)):
        g.belt(lambda t: (x0 - 112 * t + 34 * math.sin(math.pi * t), cy - R * math.cos(math.pi * t), 0.42 + 0.58 * math.sin(math.pi * t) ** 0.7), 66, 21, lambda t: 0.3 + 0.7 * math.sin(math.pi * t) ** 0.6)
    g.lathe((968, 392), (1034, 392), [(0, 96), (0.25, 92), (0.25, 80), (0.6, 76), (0.6, 60), (1, 52)], STEEL, 0.5)
    for a in range(-70, 75, 14): g.shell([(1008 + dx, 392 + 66 * math.sin(math.radians(a)) + dy) for dx, dy in ((-8, -3), (12, -3), (12, 3), (-8, 3))], DARK, r=2, crown=0, soft=0.7, shadow=0)
    g.shell(hx(960, 162) + E_(962, 392, 30, 100, 90, -90), BONE, r=10, crown=26, soft=2).crease(curve([(900, 440), (940, 452), (984, 440)]), 0.13)
    g.slot(flow([(964, 338), (984, 334), (988, 372), (978, 410), (958, 414), (966, 376)]))
    g.shell(hx(826, 196) + hx(890, 182, 1, 0), BONE, r=11, crown=26, soft=2)
    # ---- the biggest whorl runs back into the loop
    top = flow([(264, 218), (264, 218), (340, 222), (450, 216), (570, 200), (690, 188)], 14)[:-28]
    low = flow([(616, 606), (596, 590), (630, 500), (652, 410), (644, 326), (596, 276), (520, 256), (430, 250), (340, 262), (290, 294), (290, 294), (276, 254)], 14)[:-28]
    g.shell(top + hx(754, 208) + low, BONE, r=11, crown=34, soft=2).crease(curve([(290, 248), (420, 236), (560, 230), (650, 262), (690, 330)])).crease(curve([(640, 480), (664, 540), (716, 556)]), 0.13)
    g.seam(curve([(590, 200), (606, 232), (664, 244), (740, 236)])); g.slot(flow([(664, 370), (690, 362), (690, 430), (668, 500), (646, 500), (664, 430)])); g.bolts((306, 246), (690, 290), (640, 566), r=6)
    # ---- grip, lower bow, pad, trigger
    g.shell(flow([(470, 262), (520, 252), (560, 266), (548, 310), (524, 372), (516, 420), (504, 470), (490, 520), (504, 574), (440, 580), (380, 552), (396, 520), (428, 450), (456, 370), (474, 310)]), PETROL, r=12, crown=28, gloss=0.1); ribs(g, [(520, 320), (496, 410), (470, 520)], 26, 15)
    g.shell(flow([(462, 256), (500, 254), (488, 310), (464, 380), (436, 460), (410, 530), (430, 580), (384, 566), (372, 548), (400, 500), (430, 430), (458, 350), (472, 300)]), BONE, r=8, crown=16)
    g.shell(flow([(256, 484), (300, 508), (372, 556), (450, 584), (540, 586), (610, 566), (650, 602), (700, 620), (630, 640), (520, 630), (400, 602), (296, 544)]), GUN, r=8, crown=16, gloss=0.3, step=8); g.bolts((330, 548), r=6, col=STEEL)
    g.shell(flow([(232, 204), (232, 204), (264, 210), (284, 236), (288, 300), (286, 380), (296, 450), (314, 510), (270, 500), (238, 470), (236, 470), (246, 400), (246, 320), (242, 250)]), PETROL, r=9, crown=12, gloss=0.08); ribs(g, [(256, 230), (266, 320), (268, 400), (276, 480)], 22, 15)
    g.shell(flow([(560, 262), (610, 274), (640, 316), (636, 346), (612, 322), (584, 308), (556, 300)]), GUN, r=7, crown=8, gloss=0.3)
    g.shell(flow([(584, 290), (606, 298), (608, 330), (598, 372), (582, 390), (576, 382), (586, 354), (586, 320)]), BRIGHT, r=5, crown=8, gloss=0.4)
    # ---- saddle and rail over the grooves, lip, hose, lamp
    g.shell(flow([(640, 196), (690, 176), (690, 176), (900, 184), (1000, 216), (1070, 268), (1078, 290), (1050, 296), (990, 286), (940, 262), (880, 238), (780, 210), (700, 200)]), BONE, r=8, crown=18).crease(curve([(800, 196), (900, 216), (1064, 282)]))
    g.seam(curve([(888, 184), (908, 214), (900, 246)])); g.bolts((956, 232), (1040, 278), r=5)
    g.shell(flow([(664, 186), (684, 170), (684, 170), (852, 170), (852, 170), (884, 184), (820, 182), (740, 184)]), GUN, r=4, crown=4, gloss=0.3); g.rail(684, 846, 160)
    g.shell(flow([(600, 600), (660, 604), (720, 586), (800, 566), (860, 528), (900, 498), (926, 500), (904, 548), (840, 596), (750, 628), (660, 634)]), GUN, r=9, crown=18, gloss=0.35, step=8); g.bolts((700, 610), (838, 566), r=6, col=STEEL)
    g.hose([(1010, 300), (1050, 296), (1086, 318), (1100, 350)], 7, rib=8)
    g.lamp(1000, 330, 5)
    g.save("smg_b")


def heavy():
    """Two barrels that kick in turn, joined by a rocking arm; a spring wound drum below; a handle on top."""
    g = Gun()
    # ---- barrels, brakes, fins, the rocking arm between them
    g.shell(flow([(640, 236), (1010, 250), (1040, 300), (1030, 396), (940, 410), (640, 410)]), (24, 25, 29), r=8, crown=-10, gloss=0)
    g.lathe((640, 296), (1296, 296), [(0, 24), (0.66, 22), (0.66, 19), (0.86, 18), (0.86, 34), (0.89, 34), (0.89, 30), (0.98, 30), (1, 26)], GUN)
    g.lathe((640, 368), (1232, 368), [(0, 24), (0.72, 22), (0.72, 19), (0.84, 18), (0.84, 34), (0.87, 34), (0.87, 30), (0.98, 30), (1, 26)], GUN)
    for x, y in ((1236, 296), (1268, 296), (1174, 368), (1205, 368)): g.slot(E_(x, y, 9, 13, 0, 360))
    g.fins(884, 1040, lambda x: 262, lambda x: 402, 11, GUN, 0.5, 6)
    g.lathe((660, 296), (764, 296), [(0, 17), (0.7, 17), (0.7, 27), (1, 27)], BRIGHT, 0.7); g.lathe((660, 368), (836, 368), [(0, 17), (0.8, 17), (0.8, 27), (1, 27)], BRIGHT, 0.7)
    g.shell(flow([(738, 292), (756, 282), (776, 292), (806, 326), (838, 360), (836, 380), (816, 384), (784, 350), (752, 316)]), BRASS, r=6, crown=8, gloss=0.4); g.bolt(788, 333, 11, STEEL); g.bolts((757, 298), (822, 368), r=6, col=STEEL)
    # ---- folded two-legged stand, front bracket
    g.lathe((960, 424), (1186, 438), [(0, 9), (0.55, 9), (0.55, 7), (0.9, 7), (0.9, 12), (1, 10)], GUN); g.lathe((956, 442), (1160, 462), [(0, 9), (0.55, 9), (0.55, 7), (0.9, 7), (0.9, 12), (1, 10)], GUN)
    g.shell(flow([(1024, 240), (1064, 248), (1078, 300), (1066, 350), (1076, 392), (1054, 440), (1000, 452), (948, 444), (960, 414), (1016, 404), (1034, 350), (1028, 290)]), GUN, r=8, crown=14, gloss=0.35, step=8); g.bolts((1054, 274), (1050, 408), (976, 430), r=7, col=STEEL)
    # ---- frame
    g.shell(flow([(80, 238), (80, 238), (200, 240), (330, 226), (460, 206), (620, 206), (700, 220), (712, 300), (704, 392), (640, 420), (440, 416), (330, 392), (230, 410), (150, 450), (80, 452), (80, 452), (92, 340)]), DARK, r=12, crown=30, gloss=0.2,
            holes=(flow([(150, 336), (240, 330), (300, 340), (290, 362), (220, 380), (160, 408), (140, 380)]),))
    # ---- pump and coil in the side window
    g.shell(flow([(440, 286), (700, 280), (700, 372), (440, 372)]), (20, 21, 25), r=6, crown=-16, gloss=0)
    g.lathe((452, 308), (690, 308), [(0, 18), (0.30, 18), (0.30, 14), (0.74, 14), (0.74, 20), (1, 20)], STEEL)
    for x in range(528, 626, 9): g.lathe((x, 288), (x - 3, 328), [(0, 4), (1, 4)], COPPER, 0.6, 0.3)
    g.lathe((452, 350), (690, 350), [(0, 12), (0.5, 12), (0.5, 7), (0.8, 7), (0.8, 13), (1, 13)], BRIGHT, 0.6)
    # ---- drum: a disc with a comma shaped cap and a folding key to wind it
    g.shell(flow([(520, 392), (690, 388), (720, 430), (700, 470), (520, 470), (500, 430)]), GUN, r=8, crown=12, gloss=0.3)
    g.shell(E_(606, 520, 142, 142, 0, 360, 60), DARK, r=20, crown=40, gloss=0.35)
    g.seam(E_(606, 520, 122, 122, -50, 80)); g.shell(E_(606, 520, 108, 108, -40, 70) + E_(606, 520, 86, 86, 70, -40), GUN, r=5, crown=8, gloss=0.35); g.bolts((700, 552), (662, 602), r=6, col=STEEL)
    g.shell(E_(606, 520, 126, 126, 96, 300, 40) + E_(640, 470, 62, 62, -60, 90, 16) + E_(606, 580, 48, 48, -50, 100, 16)[::1], BONE, r=12, crown=30, soft=5).crease(curve([(500, 470), (560, 440), (630, 452)]))
    g.shell(E_(606, 520, 30, 30, 0, 360), GUN, r=8, crown=8, gloss=0.4); g.lathe((606, 520), (668, 572), [(0, 10), (0.6, 9), (0.6, 15), (1, 13)], STEEL); g.bolt(606, 520, 12, STEEL)
    # ---- the open belt from the drum up into the body
    g.shell(flow([(694, 372), (786, 376), (796, 420), (790, 486), (760, 520), (706, 510), (694, 440)]), (24, 25, 29), r=6, crown=-8, gloss=0)
    g.belt(lambda t: (738 + 9 * math.sin(math.pi * t), 516 - 146 * t, 0.95), 88, 21, lambda t: 0.6 + 0.4 * math.sin(math.pi * t), -1)
    g.shell(flow([(676, 484), (706, 506), (760, 508), (796, 494), (800, 516), (770, 540), (712, 542), (676, 520)]), GUN, r=7, crown=10, gloss=0.35); g.bolt(746, 524, 6, STEEL)
    g.shell(flow([(684, 350), (780, 352), (816, 372), (806, 400), (760, 394), (690, 398)]), GUN, r=8, crown=12, gloss=0.35, step=8); g.bolts((708, 374), (788, 376), r=6, col=STEEL)
    # ---- shells: the long cowl, the back shell round the grip
    g.shell(flow([(430, 212), (430, 212), (560, 190), (720, 190), (900, 204), (1020, 222), (1090, 250), (1104, 272), (1070, 280), (960, 268), (860, 266), (800, 276), (756, 268), (690, 276), (560, 284), (470, 284), (440, 250)]), BONE, r=11, crown=30).crease(curve([(450, 246), (620, 232), (820, 234), (1086, 266)]))
    g.seam(curve([(716, 192), (742, 228), (732, 272)])); g.slot(flow([(886, 238), (980, 246), (990, 254), (980, 260), (890, 252)])); g.bolts((500, 262), (690, 256), (1050, 258), r=7)
    g.shell(flow([(92, 246), (92, 246), (210, 250), (330, 238), (430, 232), (452, 280), (446, 330), (470, 372), (560, 378), (640, 380), (640, 400), (540, 420), (430, 424), (360, 414), (320, 370), (310, 326), (220, 312), (130, 322), (100, 330), (100, 330), (104, 290)]), BONE, r=11, crown=32).crease(curve([(110, 284), (240, 280), (360, 280), (430, 330)]))
    g.bolts((130, 272), (410, 262), (420, 398), (600, 396), r=7); g.seam(curve([(330, 240), (350, 290), (336, 340)]))
    g.shell(flow([(100, 420), (160, 414), (230, 384), (300, 368), (330, 392), (240, 410), (156, 452), (92, 456)]), GUN, r=8, crown=14, gloss=0.3)
    g.shell(flow([(62, 226), (62, 226), (92, 232), (106, 290), (108, 380), (98, 462), (62, 470), (62, 470), (72, 400), (74, 310)]), PETROL, r=8, crown=12, gloss=0.08); ribs(g, [(82, 252), (90, 340), (82, 450)], 22, 16)
    # ---- grip, trigger, front hold, carrying handle, hose
    mv = lambda q: [(x - 22, y) for x, y in q]; g.guard(384, 480, 404, 474, 434)
    g.shell(mv(flow([(364, 404), (430, 410), (446, 436), (428, 480), (420, 530), (412, 580), (372, 590), (330, 576), (338, 530), (352, 480)])), PETROL, r=12, crown=28, gloss=0.1); ribs(g, [(402, 452), (382, 510), (370, 572)], 28, 15)
    g.shell(mv(flow([(346, 396), (386, 404), (376, 460), (356, 520), (350, 572), (388, 590), (336, 590), (316, 570), (328, 500), (344, 440)])), BONE, r=8, crown=14)
    g.shell(flow([(842, 392), (930, 396), (948, 410), (920, 430), (904, 480), (892, 540), (858, 552), (826, 540), (840, 480), (850, 430)]), PETROL, r=12, crown=26, gloss=0.1); ribs(g, [(892, 430), (876, 480), (862, 540)], 30, 15)
    g.shell(flow([(804, 386), (880, 390), (960, 398), (964, 416), (900, 414), (856, 420), (846, 470), (828, 540), (850, 556), (816, 548), (818, 480), (826, 420)]), BONE, r=8, crown=14)
    g.shell(flow([(520, 206), (560, 206), (566, 176), (590, 150), (640, 140), (640, 118), (580, 122), (540, 146), (522, 180)]), GUN, r=7, crown=12, gloss=0.35, step=6); g.lathe((622, 129), (800, 129), [(0, 17), (0.06, 19), (0.9, 19), (0.96, 15), (1, 10)], PETROL, 0.15); ribs(g, [(640, 129), (790, 129)], 26, 13)
    g.hose([(716, 606), (770, 604), (808, 566), (812, 500), (818, 436)], 10, rib=11); g.rail(836, 980, 184, y1=202)
    g.lamp(640, 258, 6)
    g.save("heavy")


def sniper():
    """The whole barrel slides back on two dampers; a woven sleeve cools it; a straight pull bolt lies open; a round backed smart sight."""
    g = Gun(); y = 352
    # ---- barrel with the woven sleeve and the brake
    g.lathe((590, y), (1316, y), [(0, 17), (0.88, 13), (0.88, 25), (0.905, 25), (0.905, 21), (0.985, 21), (1, 17)], GUN)
    for x in (1262, 1290): g.slot(E_(x, y, 8, 10, 0, 360))
    g.lathe((820, y), (1180, y), [(0, 41), (0.03, 41), (0.03, 36), (0.97, 30), (0.97, 35), (1, 35)], DARK, 0.4)
    for k in range(-1, 14):
        for q in (1, -1):
            pts = [(832 + (k * 26 + 44 * i / 12), y + q * (34 - 0.017 * (k * 26 + 44 * i / 12)) * math.cos(math.pi * i / 12)) for i in range(13)]; pts = [p for p in pts if 832 <= p[0] <= 1166]
            if len(pts) > 2: g.line([(a, b + 2) for a, b in pts], (9, 10, 12), 6.6, 0.85); g.line(pts, (112, 117, 124), 4.6, 0.95); g.line([(a, b - 1) for a, b in pts], (170, 174, 180), 1.3, 0.6)
    # ---- dampers and their clamp
    for yy in (y - 36, y + 36): g.lathe((588, yy), (850, yy), [(0, 17), (0.08, 17), (0.08, 14), (0.50, 14), (0.50, 17), (0.56, 17), (0.56, 7), (0.93, 7), (0.93, 13), (1, 13)], BRIGHT if yy > y else STEEL, 0.6)
    g.shell(flow([(806, 296), (846, 296), (860, 326), (852, 352), (860, 380), (846, 412), (806, 412), (796, 352)]), GUN, r=7, crown=12, gloss=0.35, step=6); g.bolts((832, 318), (832, 388), r=6, col=STEEL)
    g.lathe((900, 414), (1152, 428), [(0, 8), (0.6, 8), (0.6, 6), (0.9, 6), (0.9, 11), (1, 9)], GUN); g.lathe((896, 430), (1130, 450), [(0, 8), (0.6, 8), (0.6, 6), (0.9, 6), (0.9, 11), (1, 9)], GUN)
    # ---- frame and the open bolt
    g.shell(flow([(400, 312), (480, 304), (600, 306), (640, 326), (640, 400), (560, 430), (440, 426), (400, 400)]), DARK, r=9, crown=16, gloss=0.25)
    g.lathe((410, 342), (636, 342), [(0, 14), (0.12, 14), (0.12, 21), (0.62, 21), (0.62, 24), (0.9, 24), (1, 20)], BRIGHT, 0.7)
    for x in range(560, 612, 10): g.line([(x, 320), (x - 7, 364)], (60, 62, 68), 2.4, 0.8)
    # ---- stock: one bone arch from the butt into the keel, with one long opening
    op = flow([(150, 372), (230, 358), (300, 366), (296, 392), (244, 420), (180, 436), (144, 420)])
    g.shell(flow([(76, 330), (76, 330), (180, 326), (300, 312), (400, 316), (430, 340), (420, 400), (380, 436), (330, 420), (280, 436), (190, 468), (90, 486), (90, 486), (96, 410)]), DARK, r=10, crown=24, holes=(op,), gloss=0.2)
    g.shell(flow([(86, 336), (86, 336), (190, 330), (310, 316), (410, 318), (424, 350), (420, 386), (470, 396), (560, 396), (660, 392), (760, 390), (860, 396), (940, 400), (980, 398), (980, 412), (900, 434), (780, 454), (650, 464), (520, 458), (430, 440), (380, 416), (344, 384), (300, 354), (230, 344), (150, 358), (100, 384), (100, 384), (98, 356)]),
            BONE, r=9, crown=26).crease(curve([(110, 352), (230, 338), (360, 346), (440, 414), (640, 428), (960, 406)]))
    g.lathe((476, 348), (452, 404), [(0, 9), (0.3, 7), (1, 7)], BRIGHT, 0.6); g.lathe((456, 396), (446, 420), [(0, 11), (0.3, 16), (0.7, 16), (1, 10)], PETROL, 0.25)
    g.seam(curve([(470, 402), (486, 424), (474, 448)])); g.slot(flow([(690, 424), (810, 412), (820, 419), (810, 426), (694, 440)])); g.bolts((132, 348), (400, 340), (560, 432), (900, 414), r=6)
    g.shell(flow([(90, 440), (150, 440), (220, 432), (296, 400), (330, 424), (240, 456), (160, 478), (92, 490)]), GUN, r=8, crown=14, gloss=0.3, step=7); g.lathe((180, 462), (176, 520), [(0, 9), (0.55, 9), (0.55, 6), (0.85, 6), (0.85, 10), (1, 9)], STEEL)
    g.shell(flow([(60, 318), (60, 318), (90, 322), (104, 370), (106, 440), (96, 498), (60, 506), (60, 506), (70, 440), (72, 370)]), PETROL, r=8, crown=12, gloss=0.08); ribs(g, [(80, 336), (88, 410), (80, 492)], 22, 15)
    for x in (190, 286): g.lathe((x, 300), (x, 332), [(0, 6), (1, 6)], BRIGHT, 0.6)
    g.shell(flow([(140, 296), (200, 282), (300, 276), (336, 286), (330, 304), (240, 310), (160, 316)]), PETROL, r=8, crown=14, gloss=0.1)
    # ---- grip, trigger, box
    g.guard(390, 490, 432, 492, 424)
    g.shell(flow([(352, 420), (410, 430), (416, 452), (396, 490), (384, 530), (370, 572), (330, 574), (298, 556), (314, 510), (336, 464)]), PETROL, r=11, crown=26, gloss=0.1); ribs(g, [(394, 462), (372, 512), (352, 562)], 26, 14)
    g.shell(flow([(330, 404), (376, 416), (356, 460), (330, 510), (316, 552), (346, 576), (298, 572), (284, 550), (304, 496), (326, 446)]), BONE, r=8, crown=14)
    g.shell(flow([(506, 444), (506, 444), (612, 446), (612, 446), (620, 490), (632, 530), (632, 530), (590, 544), (540, 550), (540, 550), (518, 500)]), GUN, r=8, crown=20, gloss=0.3)
    g.shell(flow([(520, 446), (576, 446), (576, 446), (584, 490), (600, 538), (574, 546), (540, 550), (540, 550), (528, 500)]), BONE, r=8, crown=16); g.shell(flow([(532, 542), (590, 536), (630, 522), (642, 538), (596, 556), (546, 564), (532, 556)]), PETROL, r=6, crown=8, gloss=0.1)
    # ---- the smart sight: a tube held by a round backed shell
    g.shell([(430, 292), (650, 292), (640, 312), (440, 312)], DARK, r=4, crown=2); g.shell(flow([(470, 262), (510, 262), (506, 298), (474, 298)]), GUN, r=5, crown=4); g.shell(flow([(590, 262), (626, 262), (630, 298), (594, 298)]), GUN, r=5, crown=4)
    g.lathe((372, 238), (716, 238), [(0, 28), (0.10, 31), (0.10, 25), (0.68, 25), (0.78, 39), (0.97, 41), (0.97, 37), (1, 37)], DARK, 0.45)
    g.lathe((352, 238), (384, 238), [(0, 33), (0.7, 31), (1, 28)], PETROL, 0.12)
    g.shell(flow([(410, 226), (452, 200), (520, 184), (590, 186), (640, 202), (668, 230), (650, 250), (610, 246), (580, 262), (540, 270), (480, 266), (430, 254)]), BONE, r=10, crown=26).crease(curve([(430, 236), (520, 220), (600, 222), (656, 238)]))
    g.lathe((544, 232), (544, 206), [(0, 20), (0.5, 20), (0.5, 15), (1, 15)], GUN); g.shell(E_(544, 240, 21, 21, 0, 360), GUN, r=7, crown=6, gloss=0.4); g.bolt(544, 240, 9, STEEL); g.lathe((596, 186), (648, 192), [(0, 9), (0.7, 9), (0.7, 12), (1, 12)], GUN)
    g.lamp(476, 244, 4); g.hose([(600, 262), (640, 280), (650, 304), (690, 312)], 6, rib=7)
    g.save("sniper")


def rifle():
    """A weight runs forward on two rods as the bolt runs back, in an open gallery under one long shell."""
    g = Gun(); y = 306
    # ---- barrel, gas tube, bellows
    g.lathe((900, y), (1256, y), [(0, 22), (0.5, 21), (0.5, 17), (0.72, 16), (0.72, 30), (0.77, 30), (0.77, 25), (0.97, 25), (1, 20)], GUN)
    for x in (1196, 1228): g.slot(E_(x, y, 9, 13, 0, 360))
    g.lathe((900, 262), (1080, 262), [(0, 11), (0.6, 11), (0.6, 14), (0.95, 14), (1, 11)], STEEL); g.fins(1010, 1064, lambda x: 278, lambda x: 334, 5, STEEL, 0.5, 3)
    g.shell(flow([(1062, 244), (1100, 250), (1110, 282), (1104, 330), (1082, 346), (1062, 336), (1070, 300), (1062, 270)]), GUN, r=7, crown=10, gloss=0.35); g.bolts((1088, 264), (1086, 328), r=5, col=STEEL)
    # ---- frame with the gallery
    g.shell(flow([(126, 234), (126, 234), (260, 232), (420, 218), (640, 206), (860, 214), (1000, 238), (1010, 330), (980, 400), (860, 410), (700, 418), (560, 420), (440, 424), (400, 384), (330, 352), (240, 350), (160, 372), (126, 400), (126, 400), (138, 340)]), DARK, r=12, crown=28, gloss=0.2)
    g.shell(flow([(520, 282), (520, 282), (1010, 280), (1010, 280), (1010, 350), (1010, 350), (560, 358), (520, 340)]), (19, 20, 24), r=6, crown=-14, gloss=0)
    for yy in (296, 336): g.lathe((530, yy), (1004, yy), [(0, 6), (1, 6)], BRIGHT, 0.6)
    g.lathe((560, 316), (700, 316), [(0, 26), (0.1, 28), (0.72, 28), (0.72, 20), (1, 17)], BRIGHT, 0.7); g.slot(flow([(584, 306), (640, 306), (646, 314), (640, 322), (584, 322)]))
    g.spring((700, 316), (800, 316), 17, 9)
    g.lathe((800, 316), (900, 316), [(0, 25), (0.06, 28), (0.44, 28), (0.44, 24), (0.56, 24), (0.56, 28), (0.94, 28), (1, 25)], BRASS, 0.5); g.spring((904, 316), (1000, 316), 15, 9, STEEL)
    # ---- shells: one long back, one lower swoosh from grip to front hand
    g.shell(flow([(130, 240), (130, 240), (270, 238), (430, 220), (640, 196), (800, 196), (930, 212), (1040, 240), (1062, 258), (1036, 270), (920, 262), (820, 264), (740, 282), (640, 282), (560, 276), (500, 288), (480, 330), (440, 350), (380, 338), (270, 326), (170, 340), (142, 352), (142, 352), (146, 300)]),
            BONE, r=11, crown=32).crease(curve([(150, 286), (300, 280), (460, 262), (640, 236), (840, 232), (1050, 258)]))
    g.seam(curve([(430, 222), (462, 256), (452, 344)])); g.slot(flow([(800, 230), (900, 236), (910, 243), (900, 249), (806, 243)])); g.bolts((180, 262), (420, 320), (600, 264), (1010, 256), r=6)
    g.shell(flow([(470, 378), (540, 360), (640, 358), (780, 356), (900, 350), (1000, 344), (1062, 332), (1072, 346), (1010, 388), (900, 398), (790, 402), (720, 420), (600, 430), (520, 424), (470, 410)]), BONE, r=10, crown=24).crease(curve([(500, 394), (640, 390), (820, 384), (1050, 346)]))
    g.shell(flow([(760, 406), (860, 394), (980, 380), (1040, 362), (1068, 360), (1078, 400), (1070, 452), (1052, 462), (1036, 446), (1018, 414), (920, 426), (800, 434), (764, 428)]), PETROL, r=9, crown=14, gloss=0.1); ribs(g, [(780, 418), (900, 410), (1020, 392)], 24, 15)
    g.shell(flow([(980, 372), (1040, 340), (1078, 336), (1096, 366), (1094, 420), (1076, 470), (1054, 474), (1050, 456), (1066, 430), (1064, 386), (1040, 376)]), BONE, r=8, crown=14); g.bolts((560, 404), (740, 386), r=6)
    # ---- shoulder: lower bow, pad
    # ---- grip, trigger, curved box
    g.guard(470, 606, 416, 484, 536)
    g.shell(flow([(424, 398), (500, 410), (512, 434), (490, 480), (480, 530), (470, 580), (424, 588), (384, 572), (396, 520), (414, 460)]), PETROL, r=12, crown=28, gloss=0.1); ribs(g, [(486, 446), (464, 510), (448, 574)], 28, 15)
    g.shell(flow([(130, 420), (200, 430), (280, 460), (340, 502), (370, 500), (388, 450), (400, 392), (452, 398), (442, 450), (420, 510), (412, 560), (448, 596), (392, 600), (330, 560), (270, 510), (200, 476), (130, 466)]), BONE, r=9, crown=18).crease(curve([(140, 446), (230, 456), (320, 510), (400, 580)]), 0.14); g.bolts((232, 464), (376, 556), r=6)
    g.shell(flow([(100, 224), (100, 224), (132, 228), (148, 290), (150, 380), (140, 470), (102, 484), (102, 484), (114, 400), (116, 300)]), PETROL, r=8, crown=12, gloss=0.08); ribs(g, [(122, 244), (132, 340), (122, 466)], 22, 16)
    g.shell(flow([(614, 414), (614, 414), (718, 410), (718, 410), (724, 470), (744, 530), (776, 592), (776, 592), (730, 620), (682, 636), (682, 636), (642, 560), (622, 480)]), GUN, r=10, crown=24, gloss=0.3, step=9);
    g.shell(flow([(612, 412), (612, 412), (672, 412), (672, 412), (680, 490), (706, 560), (730, 612), (706, 628), (684, 634), (684, 634), (644, 560), (620, 480)]), BONE, r=9, crown=18); g.seam(curve([(700, 440), (708, 500), (742, 584)]))
    g.shell(flow([(668, 618), (724, 600), (772, 572), (790, 594), (744, 626), (690, 648), (672, 640)]), PETROL, r=7, crown=10, gloss=0.1)
    g.rail(480, 760, 178, y1=172); g.shell(flow([(452, 212), (476, 190), (620, 184), (770, 184), (800, 198), (700, 200), (560, 206)]), GUN, r=5, crown=6, gloss=0.3); g.rail(480, 760, 178, y1=172)
    g.lamp(488, 366, 5)
    g.save("rifle")


def shotgun():
    """The pump pulls a toothed bar that turns a wheel in the body; the butt has its big buffer spring in the open."""
    g = Gun()
    # ---- fat barrel over fat tube, wide mouth, rib on top
    g.lathe((560, 294), (1262, 294), [(0, 40), (0.02, 40), (0.02, 36), (0.84, 35), (0.84, 41), (0.87, 41), (0.92, 41), (1, 54)], GUN); g.fins(790, 1040, lambda x: 252, lambda x: 336, 12, GUN, 0.4); g.lathe((560, 372), (1150, 372), [(0, 27), (0.93, 27), (0.93, 31), (0.98, 31), (1, 24)], STEEL)
    g.lathe((1096, 372), (1168, 372), [(0, 30), (0.6, 30), (0.6, 24), (1, 16)], BRASS)
    for x in range(640, 1190, 50): g.shell([(x, 246), (x + 12, 246), (x + 16, 266), (x - 4, 266)], GUN, r=2, crown=0, soft=0.7, wear=0)
    g.shell(flow([(600, 240), (600, 240), (740, 220), (920, 214), (1100, 224), (1196, 238), (1214, 248), (1190, 254), (1000, 252), (600, 254)]), BONE, r=8, crown=16).crease(curve([(740, 240), (920, 232), (1204, 248)]))
    g.shell(flow([(1056, 252), (1092, 254), (1100, 300), (1094, 350), (1100, 396), (1078, 410), (1052, 398), (1058, 350), (1050, 300)]), GUN, r=8, crown=14, gloss=0.35, step=7); g.bolts((1076, 272), (1076, 388), r=6, col=STEEL)
    # ---- toothed bar and wheel
    g.shell([(560, 416), (800, 416), (800, 430), (560, 430)], BRIGHT, r=3, crown=2, soft=0.8, gloss=0.5)
    for x in range(566, 780, 12): g.shell([(x, 430), (x + 7, 430), (x + 5, 440), (x + 2, 440)], BRIGHT, r=2, crown=0, soft=0.5, shadow=0, wear=0)
    # ---- stock with its spring
    g.guard(430, 566, 420, 492, 502)
    g.shell(flow([(110, 330), (110, 330), (230, 310), (360, 270), (470, 244), (600, 244), (620, 300), (612, 400), (560, 424), (470, 424), (436, 404), (430, 360), (300, 366), (180, 396), (118, 420), (118, 420), (120, 370)]), DARK, r=12, crown=24, gloss=0.2)
    g.lathe((120, 430), (300, 396), [(0, 25), (0.10, 25), (0.10, 10), (1, 10)], STEEL); g.spring((140, 426), (300, 396), 21, 11, BRIGHT, 5.5); g.lathe((292, 397), (450, 367), [(0, 27), (0.10, 27), (0.10, 22), (0.85, 22), (0.85, 27), (1, 27)], STEEL, 0.6); g.lathe((330, 390), (352, 386), [(0, 23), (1, 23)], BRASS)
    g.shell(flow([(116, 336), (116, 336), (240, 314), (370, 274), (460, 256), (480, 300), (462, 344), (390, 352), (280, 372), (180, 396), (126, 408), (126, 408), (130, 370)]), BONE, r=11, crown=30).crease(curve([(136, 372), (260, 342), (380, 310), (470, 296)]))
    g.slot(flow([(250, 344), (350, 320), (360, 326), (350, 333), (254, 356)])); g.bolts((156, 352), (420, 284), r=6)
    g.shell(flow([(396, 380), (450, 372), (490, 396), (476, 440), (452, 486), (430, 524), (394, 532), (362, 512), (378, 460)]), PETROL, r=12, crown=26, gloss=0.1); ribs(g, [(458, 410), (430, 460), (406, 520)], 30, 15)
    g.shell(flow([(124, 486), (200, 480), (280, 462), (330, 470), (356, 480), (372, 440), (388, 384), (430, 376), (412, 440), (396, 490), (410, 536), (372, 534), (330, 508), (270, 500), (190, 522), (124, 536)]), BONE, r=9, crown=18).crease(curve([(134, 510), (210, 500), (300, 484), (384, 520)]), 0.14); g.bolts((196, 500), (366, 506), r=6)
    g.shell(flow([(84, 322), (84, 322), (118, 326), (134, 400), (136, 470), (126, 546), (86, 556), (86, 556), (98, 480), (98, 400)]), PETROL, r=8, crown=12, gloss=0.08); ribs(g, [(106, 344), (116, 430), (106, 536)], 22, 16)
    # ---- body: the wheel under a round bite, the bolt in its window
    g.gear(600, 392, 50, 15, STEEL, 0.34)
    port = flow([(520, 282), (600, 276), (640, 284), (636, 312), (600, 322), (520, 324), (510, 302)])
    body = flow([(440, 262), (500, 232), (580, 222), (680, 226), (740, 246), (760, 268), (730, 300), (700, 330)], 14)[:-28] + E_(600, 392, 60, 60, -38, -196, 20) + flow([(536, 420), (500, 430), (450, 428), (424, 408), (430, 360), (434, 310)], 14)[:-28]
    g.shell(body, BONE, r=11, crown=30, holes=(port,), soft=3).crease(curve([(440, 300), (540, 262), (660, 254), (750, 268)]))
    g.shell(port, (19, 20, 24), r=6, crown=-12, gloss=0, shadow=0); g.lathe((520, 302), (632, 302), [(0, 17), (0.7, 17), (0.7, 14), (1, 14)], BRIGHT, 0.7); g.shell(body, BONE, r=11, crown=30, holes=(port,), soft=3, shadow=0.2).crease(curve([(440, 300), (540, 262), (660, 254), (750, 268)]))
    g.seam(curve([(476, 246), (490, 300), (478, 360), (494, 428)])); g.bolts((462, 330), (690, 256), (520, 392), r=6)
    # ---- the pump: a fat shell with a rubber belly
    g.shell(flow([(756, 356), (800, 338), (900, 336), (980, 342), (1030, 362), (1036, 392), (1010, 432), (950, 452), (860, 456), (790, 450), (750, 424), (744, 388)]), PETROL, r=14, crown=34, gloss=0.1); ribs(g, [(790, 440), (890, 442), (1000, 420)], 40, 17)
    g.shell(flow([(740, 366), (790, 336), (900, 328), (1000, 334), (1046, 356), (1054, 376), (1010, 386), (930, 392), (860, 410), (800, 430), (756, 424), (738, 396)]), BONE, r=10, crown=26).crease(curve([(752, 392), (860, 364), (1044, 366)]))
    g.bolts((786, 396), (1010, 362), r=6); g.slot(flow([(860, 350), (950, 346), (960, 352), (950, 358), (864, 364)]))
    g.lamp(724, 276, 5)
    g.save("shotgun")


def pistol():
    """A closed curved slide over a fixed barrel; under it a spring and two short arms that fold as it runs back."""
    g = Gun()
    # ---- barrel, brake, spring, folding arms
    g.shell(flow([(420, 268), (940, 268), (950, 380), (560, 392), (420, 372)]), (20, 21, 25), r=8, crown=-14, gloss=0)
    g.lathe((560, 254), (1040, 254), [(0, 34), (0.8, 34), (0.8, 50), (0.84, 50), (0.84, 45), (0.96, 45), (1, 38)], GUN)
    g.slot(flow([(978, 240), (1008, 240), (1018, 254), (1008, 268), (978, 268)]))
    g.lathe((560, 344), (948, 344), [(0, 12), (0.93, 12), (0.93, 22), (1, 20)], STEEL); g.spring((640, 344), (900, 344), 21, 15, BRIGHT, 5.5)
    # ---- frame, guard
    guard = flow([(566, 420), (640, 408), (716, 412), (742, 440), (724, 486), (660, 508), (590, 500), (556, 462)])
    g.shell(flow([(392, 330), (470, 330), (600, 372), (760, 378), (930, 362), (968, 376), (960, 410), (880, 424), (800, 430), (776, 470), (744, 516), (670, 540), (590, 536), (530, 520), (440, 500), (380, 420)]), GUN, r=13, crown=26, holes=(guard,), gloss=0.35, step=10)
    # ---- grip
    g.shell(flow([(392, 340), (470, 350), (560, 384), (566, 430), (544, 490), (526, 560), (516, 640), (440, 660), (344, 640), (352, 570), (378, 490), (396, 410)]), PETROL, r=18, crown=40, gloss=0.1); ribs(g, [(524, 440), (500, 540), (484, 640)], 40, 19)
    g.shell(flow([(318, 316), (350, 330), (430, 340), (470, 368), (468, 430), (440, 510), (420, 590), (450, 650), (380, 650), (330, 636), (336, 570), (366, 480), (384, 410), (360, 370), (322, 346)]), BONE, r=12, crown=28).crease(curve([(352, 350), (420, 390), (400, 500), (370, 640)]), 0.12)
    g.shell(flow([(320, 636), (420, 646), (524, 634), (540, 654), (520, 676), (420, 688), (322, 676), (308, 656)]), GUN, r=9, crown=12, gloss=0.35, step=7); g.bolts((424, 400), (396, 600), r=9)
    # ---- slide: a curved back with a long window
    win = flow([(650, 262), (690, 242), (800, 238), (890, 240), (926, 264), (934, 300), (900, 314), (720, 320), (654, 324), (636, 300)])
    sl = flow([(346, 268), (372, 204), (392, 192), (392, 192), (520, 188), (640, 176), (780, 176), (900, 184), (900, 184), (952, 216), (976, 270), (980, 308), (980, 308), (930, 326), (820, 326), (720, 334), (620, 350), (540, 350), (440, 336), (372, 330), (372, 330)])
    g.shell(sl, BONE, r=14, crown=40, holes=(win,)).crease(curve([(360, 262), (500, 244), (660, 222), (800, 222), (968, 262)]))
    g.shell(win, (19, 20, 24), r=6, crown=-12, gloss=0, shadow=0); g.lathe((620, 262), (960, 262), [(0, 26), (0.18, 26), (0.18, 20), (1, 20)], STEEL, 0.6); g.fins(700, 930, lambda x: 238, lambda x: 285, 13, GUN, 0.45); g.lathe((620, 306), (940, 306), [(0, 14), (0.4, 14), (0.4, 9), (1, 9)], BRIGHT, 0.7)
    g.shell(flow([(676, 292), (696, 282), (790, 256), (806, 262), (804, 278), (700, 308), (682, 306)]), BRASS, r=5, crown=6, gloss=0.45); g.shell(flow([(786, 268), (798, 256), (890, 288), (902, 300), (890, 308), (790, 282)]), BRASS, r=5, crown=6, gloss=0.45); g.bolts((690, 296), (796, 269), (890, 298), r=6, col=STEEL)
    g.shell(sl, BONE, r=14, crown=40, holes=(win,), shadow=0.15).crease(curve([(360, 262), (500, 244), (660, 222), (800, 222), (968, 262)]))
    g.seam(curve([(566, 184), (598, 236), (584, 348)])); g.slot(flow([(414, 286), (440, 272), (530, 262), (544, 272), (530, 282), (450, 296), (424, 316), (406, 312)])); g.bolts((636, 204), (926, 236), (560, 322), r=8)
    g.shell(flow([(740, 372), (820, 362), (940, 356), (988, 352), (1000, 372), (980, 410), (900, 428), (820, 432), (786, 452), (760, 420)]), BONE, r=10, crown=20).crease(curve([(750, 396), (860, 390), (996, 368)])); g.slot(flow([(830, 394), (930, 384), (940, 391), (930, 398), (834, 408)]))
    # ---- hammer, trigger, sights
    g.shell(flow([(330, 214), (356, 222), (380, 262), (372, 306), (346, 310), (350, 270), (336, 244), (314, 236)]), STEEL, r=7, crown=10, gloss=0.45); g.bolt(362, 294, 7, STEEL)
    g.shell(flow([(626, 414), (654, 416), (656, 446), (636, 490), (622, 486), (630, 452)]), BRIGHT, r=6, crown=10, gloss=0.4)
    g.shell(flow([(404, 192), (416, 172), (440, 170), (452, 190)]), GUN, r=4, crown=4); g.shell(flow([(866, 184), (890, 164), (904, 166), (914, 190)]), GUN, r=4, crown=4)
    g.lamp(604, 372, 6)
    g.save("pistol")


class Long(Gun):
    """A Gun drawn through a stretch: xs and ys are [(from, to), ...]. Outlines and tubes follow it; bolts, lamps and round holes only move and stay round. ky = what radii are multiplied by."""
    def __init__(s, xs, ys, ky=1.0):
        super().__init__(); s.xs, s.ys, s.ky, s.deep = xs, ys, ky, 0

    def at(s, p):
        f = lambda v, m: m[0][1] + v - m[0][0] if v <= m[0][0] else m[-1][1] + v - m[-1][0] if v >= m[-1][0] else float(np.interp(v, [a for a, _b in m], [b for _a, b in m]))
        return f(p[0], s.xs), f(p[1], s.ys)

    def way(s, pts):
        if isinstance(pts, Oval): x, y, a, b = pts.at; return E_(*s.at((x, y)), a * s.ky, b * s.ky, 0, 360)
        return [s.at(p) for p in pts]


def _long(name, move):
    base = getattr(Gun, name)
    def f(s, *a, **k):
        if not s.deep:
            a = list(a); move(s, a)
            if k.get("holes"): k["holes"] = tuple(s.way(h) for h in k["holes"])
        s.deep += 1
        try: return base(s, *a, **k)
        finally: s.deep -= 1
    setattr(Long, name, f)


def _m_poly(s, a): a[0] = s.way(a[0])
def _m_tube(s, a):
    l0 = math.dist(a[0], a[1]); a[0], a[1] = s.at(a[0]), s.at(a[1])
    if isinstance(a[2], list): a[2] = [(t, r * s.ky) for t, r in a[2]]
    else: a[2] *= s.ky; a[3] = max(3, round(a[3] * math.dist(a[0], a[1]) / l0))
def _m_dot(s, a): a[0], a[1] = s.at((a[0], a[1]))
def _m_dots(s, a): a[:] = [s.at(p) for p in a]
def _m_box(s, a): (a[0], a[1]), (a[2], a[3]) = s.at((a[0], a[1])), s.at((a[2], a[3]))
def _m_guard(s, a): (a[0], a[2]), (a[1], a[3]), a[4] = s.at((a[0], a[2])), s.at((a[1], a[3])), s.at((a[4], a[2]))[0]
def _m_belt(s, a): q = a[0]; a[0] = lambda t: (*s.at(q(t)[:2]), q(t)[2])
for _n in ("shell", "plate", "slot", "crease", "line", "seam", "hose"): _long(_n, _m_poly)
for _n in ("lathe", "spring"): _long(_n, _m_tube)
for _n, _f in (("bolt", _m_dot), ("lamp", _m_dot), ("bolts", _m_dots), ("pack", _m_box), ("guard", _m_guard), ("belt", _m_belt)): _long(_n, _f)


def smg_c():
    """The nearest to the belt gun picture: closed loop, slanted grip strut, tall belt, big side shell, busy stacked front, scope on a wing, long hand rest. All outlines our own."""
    g = Long([(194, 60), (640, 440), (880, 690), (1236, 1290)], [(60, 150), (200, 262), (676, 668)], 0.86)
    # ---- front: a slim long tube, a fat holed one, a short one with a bare spring, one yoke
    g.pack(820, 268, 1010, 520, 4, 40)
    g.lathe((820, 286), (1236, 286), [(0, 17), (0.62, 16), (0.62, 12), (0.86, 12), (0.86, 18), (0.90, 18), (0.90, 14), (1, 20)], STEEL)
    g.lathe((820, 356), (1200, 356), [(0, 42), (0.40, 42), (0.40, 36), (0.89, 36), (0.89, 43), (0.96, 43), (1, 36)], GUN)
    for k, x in enumerate(range(974, 1112, 27)):
        for y in ((340, 372) if k % 2 else (356,)): g.slot(E_(x, y, 8, 8, 0, 360))
    g.lathe((860, 436), (1108, 436), [(0, 9), (1, 9)], STEEL); g.spring((930, 436), (1050, 436), 20, 9); g.lathe((1046, 436), (1118, 436), [(0, 25), (0.4, 25), (0.4, 18), (0.85, 18), (1, 12)], BRASS)
    g.lathe((900, 402), (1086, 402), [(0, 6), (0.7, 6), (0.7, 9), (1, 9)], COPPER)
    g.plate(flow([(1028, 262), (1060, 258), (1078, 286), (1070, 320), (1082, 356), (1072, 396), (1078, 440), (1056, 470), (1030, 460), (1022, 420), (1032, 356), (1020, 300)]), GUN, c=6, gloss=0.3); g.bolts((1050, 284), (1050, 356), (1052, 440), r=6, col=STEEL)
    g.plate(cut([(1060, 304), (1112, 304), (1156, 330), (1160, 346), (1122, 378), (1064, 398), (1076, 352)], [6, 12, 10, 8, 14, 8, 4]), OFFW, c=7, wear=1.3).crease([(1074, 352), (1120, 346), (1160, 342)]); g.bolts((1084, 324), (1086, 382), r=5)
    for i in range(2): g.slot(flow([(1104 + 17 * i, 356), (1112 + 17 * i, 354), (1107 + 17 * i, 370), (1099 + 17 * i, 372)]))
    g.hose([(1070, 300), (1112, 316), (1126, 300), (1140, 288)], 5, rib=7)
    # ---- loop: frame, then off-white bars
    h0 = flow([(268, 344), (292, 290), (372, 266), (480, 262), (580, 276), (626, 330), (628, 420), (608, 510), (548, 566), (460, 562), (360, 520), (290, 446)])
    fr = flow([(204, 300), (226, 226), (300, 204), (440, 204), (600, 190), (760, 184), (860, 214), (900, 300), (900, 480), (860, 600), (760, 668), (640, 672), (520, 646), (380, 602), (270, 540), (206, 440)])
    g.plate(fr, COAL, c=10, holes=(h0,), gloss=0.25)
    # ---- the belt between two curved rails, with the feed parts in front of it
    bx = lambda t: 734 + 44 * t - 100 * math.sin(math.pi * t); by = lambda t: 424 - 226 * math.cos(math.pi * t)
    g.plate([(bx(i / 30) - 48, by(i / 30)) for i in range(1, 30)] + [(bx(1 - i / 30) + 130, by(1 - i / 30)) for i in range(1, 30)], (22, 23, 27), c=6, sink=True, wear=0)
    U = lambda t: 0.09 + 0.82 * t
    g.belt(lambda t: (bx(U(t)), by(U(t)), 0.45 + 0.55 * math.sin(math.pi * U(t)) ** 0.7), 84, 22, lambda t: 0.38 + 0.62 * math.sin(math.pi * U(t)) ** 0.6)
    band = lambda o, w, a=0.03, b=0.97: [(bx(a + (b - a) * i / 40) + o, by(a + (b - a) * i / 40)) for i in range(41)] + [(bx(b - (b - a) * i / 40) + o + w, by(b - (b - a) * i / 40)) for i in range(41)]
    g.plate(band(-50, 9), STEEL, c=3, wear=0.6, gloss=0.35); g.plate(band(48, 15), GUN, c=4, gloss=0.35)
    for i in range(3, 28): t = i / 30; g.plate([(bx(t) + 60, by(t) - 4), (bx(t) + 72, by(t) - 3), (bx(t) + 72, by(t) + 3), (bx(t) + 60, by(t) + 4)], STEEL, c=2, shadow=0.3, wear=0)
    for t, c in ((0.66, BRASS), (0.76, STEEL), (0.86, GUN)): g.lathe((bx(t) + 74, by(t)), (bx(t) + 150, by(t) - 14), [(0, 13), (0.45, 13), (0.45, 9), (0.8, 9), (0.8, 14), (1, 14)], c, 0.6)
    # ---- off-white: top bar and tail, lower bar, dark liner at the back
    g.plate(flow([(216, 326), (212, 280), (240, 226), (310, 210), (440, 210), (560, 198), (690, 188), (720, 200), (668, 262), (650, 330), (622, 300), (560, 268), (470, 254), (370, 258), (296, 280), (262, 330), (244, 352)]), OFFW, c=8, wear=1.4).crease(curve([(236, 300), (300, 246), (440, 236), (560, 232), (680, 226)]))
    g.plate(flow([(212, 342), (244, 366), (276, 440), (350, 514), (450, 562), (560, 570), (618, 520), (650, 480), (656, 540), (700, 620), (730, 660), (640, 664), (520, 640), (384, 596), (276, 534), (214, 436)]), OFFW, c=8, wear=1.4).crease(curve([(236, 420), (300, 500), (420, 570), (540, 600), (680, 630)]))
    g.plate(flow([(200, 296), (216, 296), (228, 350), (232, 430), (262, 510), (250, 520), (210, 460), (194, 380)]), SUEDE, c=6, gloss=0.05); ribs(g, [(210, 316), (214, 400), (240, 490)], 18, 14)
    g.slot(flow([(330, 228), (420, 226), (430, 233), (420, 240), (332, 242)])); g.bolts((276, 262), (600, 236), (252, 474), (440, 580), (640, 626), r=6)
    g.plate(cut([(436, 188), (560, 178), (574, 194), (560, 208), (440, 212)], 5), GUN, c=4); g.bolts((464, 200), (538, 193), r=5, col=STEEL)
    # ---- slanted grip strut, skeleton spine behind it, trigger
    g.plate(flow([(452, 250), (500, 248), (486, 316), (452, 400), (420, 480), (404, 540), (360, 520), (330, 494), (372, 440), (412, 360), (438, 300)]), OFFW, c=7, wear=1.2, holes=(flow([(446, 318), (456, 326), (420, 420), (388, 486), (374, 484), (406, 412)]),)); g.bolts((464, 280), (378, 508), r=5)
    g.shell(flow([(484, 246), (548, 250), (552, 290), (528, 340), (520, 384), (500, 420), (494, 462), (474, 500), (484, 560), (440, 566), (398, 548), (418, 480), (452, 400), (480, 320)]), SUEDE, r=11, crown=22, gloss=0.1); ribs(g, [(528, 330), (500, 410), (462, 520)], 26, 15)
    g.plate(flow([(556, 262), (610, 276), (634, 316), (630, 344), (606, 316), (578, 304), (554, 298)]), GUN, c=4); g.plate(flow([(578, 292), (600, 298), (602, 330), (594, 366), (576, 392), (568, 386), (580, 350), (580, 318)]), BRIGHT, c=4, gloss=0.4)
    # ---- the big side shell: our own cut, four louvres, a folded lower lip, small parts around it
    big = flow([(752, 218), (752, 218), (840, 214), (906, 236), (930, 274), (930, 274), (900, 300), (886, 336), (900, 374), (946, 392), (960, 420), (960, 420), (930, 478), (876, 548), (846, 610), (846, 610), (806, 600), (776, 566), (740, 500), (722, 420), (722, 330)])
    g.plate(big, OFFW, c=10, wear=1.5).crease(curve([(736, 470), (800, 440), (880, 430), (950, 420)]), 0.24, 34)
    for i, w in enumerate((92, 78, 62, 44)): x, y = 772 + 4 * i, 276 + 25 * i; g.slot(flow([(x, y), (x + w, y - 6), (x + w + 7, y + 1), (x + w, y + 8), (x, y + 12), (x - 5, y + 6)]))
    g.plate(flow([(770, 486), (830, 466), (900, 460), (918, 470), (880, 520), (846, 566), (824, 574), (796, 540)]), GUN, c=6, gloss=0.3); g.bolts((800, 500), (888, 474), (840, 552), r=6, col=STEEL); g.bolts((774, 240), (900, 256), (930, 410), (736, 400), r=6)
    g.seam(curve([(862, 218), (868, 262), (886, 300)]))
    g.lathe((876, 338), (1040, 318), [(0, 15), (0.12, 15), (0.12, 9), (0.6, 9), (0.6, 12), (0.9, 12), (1, 9)], BRIGHT, 0.6); g.bolt(884, 337, 9, STEEL)
    g.hose([(900, 262), (950, 250), (1000, 262), (1030, 276)], 6, rib=8); g.hose([(936, 486), (980, 500), (1010, 480), (1034, 456)], 7, rib=8); g.lamp(916, 440, 4)
    # ---- long hand rest, its post, the belly
    g.lathe((972, 480), (984, 556), [(0, 10), (0.5, 10), (0.5, 7), (1, 7)], STEEL)
    g.plate(flow([(690, 630), (780, 630), (860, 594), (960, 556), (1060, 532), (1120, 498), (1140, 500), (1144, 526), (1110, 562), (1030, 590), (940, 612), (860, 648), (780, 676), (700, 674)]), OFFW, c=8, wear=1.3).crease(curve([(780, 660), (900, 600), (1040, 560), (1136, 512)]))
    g.shell(flow([(850, 640), (940, 600), (1040, 576), (1106, 552), (1116, 562), (1090, 588), (1010, 610), (930, 636), (860, 668), (820, 672)]), SUEDE, r=7, crown=8, gloss=0.08); ribs(g, [(860, 652), (960, 612), (1100, 572)], 20, 13); g.bolts((744, 658), (1100, 530), r=6)
    # ---- the scope, high on a wing that sweeps up and back from its foot at the front
    g.plate(cut([(640, 184), (900, 186), (936, 202), (930, 216), (640, 206)], 6), GUN, c=4, gloss=0.3)
    wing = flow([(930, 208), (930, 208), (820, 200), (724, 190), (670, 160), (640, 116), (600, 84), (600, 84), (680, 88), (780, 96), (820, 126), (860, 166)])
    g.lathe((560, 104), (884, 104), [(0, 30), (0.05, 33), (0.16, 33), (0.16, 24), (0.30, 22), (0.66, 22), (0.78, 36), (0.96, 38), (0.96, 41), (1, 41)], DARK, 0.5); g.lathe((534, 104), (572, 104), [(0, 37), (0.6, 35), (1, 30)], SUEDE, 0.12)
    g.plate(wing, OFFW, c=8, wear=1.3, holes=(flow([(716, 150), (780, 142), (820, 160), (838, 182), (780, 184), (732, 172)]),)).crease(curve([(620, 96), (690, 130), (800, 130), (900, 198)]))
    g.lathe((720, 110), (720, 60), [(0, 22), (0.55, 22), (0.55, 16), (1, 15)], GUN); g.plate(E_(720, 116, 20, 20, 0, 360), GUN, c=5, gloss=0.35); g.bolt(720, 116, 8, STEEL); g.bolts((656, 108), (880, 196), r=5)
    g.save("smg_c")


def heavy_b():
    """Hard industrial metal: bolted blocks, slanted fins, a steel keg of ammo in two straps, one huge muzzle, dark grip and stock in one."""
    g = Long([(42, 24), (540, 400), (960, 850), (1300, 1322)], [(108, 196), (300, 344), (430, 446), (650, 610)], 0.8)
    # ---- front: huge muzzle, thinner tube under it
    g.lathe((900, 284), (1300, 284), [(0, 46), (0.52, 46), (0.52, 58), (0.60, 58), (0.60, 50), (0.90, 50), (0.90, 60), (1, 60)], GUN, 0.45)
    for x in (1160, 1200, 1240): g.plate(cut([(x, 262), (x + 22, 262), (x + 22, 306), (x, 306)], 6), (15, 16, 19), c=5, sink=True, wear=0)
    g.lathe((900, 384), (1186, 384), [(0, 22), (0.62, 22), (0.62, 16), (0.88, 16), (0.88, 24), (1, 22)], STEEL)
    # ---- bay and fins
    g.pack(470, 256, 1000, 400, 8, 30)
    g.lathe((536, 326), (800, 326), [(0, 30), (0.08, 30), (0.08, 24), (0.36, 24), (0.36, 30), (0.42, 30), (0.42, 20), (0.86, 20), (0.86, 27), (1, 27)], STEEL, 0.6); g.spring((650, 326), (752, 326), 27, 8, BRIGHT, 5)
    g.lathe((536, 372), (800, 372), [(0, 14), (0.30, 14), (0.30, 10), (0.62, 10), (0.62, 16), (0.78, 16), (0.78, 10), (1, 10)], GUN, 0.6); g.hose([(560, 290), (600, 306), (640, 300), (700, 290), (776, 300)], 6, COPPER, ends=False)
    g.plate(cut([(604, 292), (640, 292), (646, 330), (640, 388), (604, 388), (598, 330)], 7), GUN, c=6, gloss=0.3); g.bolts((621, 308), (621, 372), r=7, col=STEEL); g.plate(cut([(724, 356), (764, 356), (764, 388), (724, 388)], 6), BRASS, c=5)
    for i in range(9): x = 776 + 23 * i; g.plate([(x + 26, 236), (x + 40, 236), (x + 14, 404), (x, 404)], STEEL, c=3, gloss=0.35, shadow=0.7)
    g.plate(cut([(770, 392), (984, 392), (984, 424), (770, 424)], 8), GUN, c=6); g.bolts((790, 408), (964, 408), r=6, col=STEEL)
    # ---- dark rear: stock, grip and guard in one block
    rear = cut([(66, 232), (300, 206), (520, 214), (540, 262), (540, 420), (506, 430), (506, 478), (478, 506), (420, 502), (404, 584), (312, 584), (330, 470), (296, 424), (196, 440), (164, 512), (66, 512)], [14, 10, 12, 8, 10, 6, 10, 12, 8, 14, 14, 18, 22, 20, 14, 14])
    g.plate(rear, COAL, c=11, gloss=0.2, holes=(cut([(420, 432), (488, 432), (488, 470), (466, 488), (418, 484)], 7),))
    g.plate(cut([(120, 266), (286, 248), (300, 262), (290, 300), (128, 316)], 8), COAL, c=5, sink=True, wear=0.5); g.plate(cut([(150, 280), (262, 268), (258, 288), (152, 300)], 5), GUN, c=4)
    g.plate(cut([(108, 344), (290, 326), (346, 366), (320, 396), (190, 410), (150, 478), (108, 478)], 9), COAL, c=6, wear=0.8); g.plate(cut([(322, 330), (404, 322), (430, 344), (424, 384), (358, 390), (334, 368)], 9), BLUE, c=7); g.bolts((350, 350), (404, 364), (134, 368), (130, 452), r=7, col=STEEL)
    g.plate(cut([(344, 450), (404, 446), (390, 566), (330, 566)], 9), (34, 36, 40), c=6, gloss=0.08); ribs(g, [(376, 456), (362, 560)], 44, 14, (20, 21, 24))
    g.plate(cut([(42, 220), (76, 216), (84, 230), (84, 514), (76, 526), (42, 526)], 8), (34, 35, 38), c=8, gloss=0.08); ribs(g, [(62, 236), (62, 512)], 26, 18, (18, 18, 20))
    g.plate([(438, 432), (456, 432), (454, 452), (440, 476), (432, 472), (440, 452)], BRIGHT, c=3, gloss=0.4)
    # ---- painted blocks
    g.plate(cut([(404, 196), (452, 164), (742, 164), (776, 192), (776, 252), (724, 268), (700, 300), (560, 300), (536, 268), (404, 262)], 10), BLUE, c=11, wear=1.3)
    g.plate(cut([(480, 192), (640, 192), (640, 240), (560, 240), (544, 226), (480, 226)], 7), BLUE, c=5, sink=True); g.plate(cut([(664, 186), (744, 186), (744, 238), (664, 238)], 8), BLUE, c=6); g.bolts((432, 214), (432, 244), (680, 202), (728, 202), (680, 224), (728, 224), (590, 282), (670, 282), r=6)
    g.plate(cut([(762, 176), (980, 184), (1000, 206), (1000, 246), (762, 246)], 9), BLUE, c=9, wear=1.3); g.plate(cut([(800, 198), (930, 202), (930, 224), (800, 224)], 5), (18, 19, 22), c=4, sink=True, wear=0)
    for x in range(812, 922, 22): g.plate([(x + 6, 200), (x + 14, 200), (x + 8, 223), (x, 223)], GUN, c=2, shadow=0.2)
    g.plate(cut([(972, 190), (1084, 206), (1116, 240), (1116, 392), (1080, 430), (972, 438), (956, 400), (956, 220)], 14), BLUE, c=13, wear=1.4); g.plate(cut([(1000, 252), (1078, 256), (1078, 330), (1000, 334)], 10), BLUE, c=5, sink=True); g.plate(cut([(1012, 266), (1066, 269), (1066, 318), (1012, 321)], 8), GUN, c=5, gloss=0.3)
    g.bolts((988, 226), (1086, 246), (988, 402), (1086, 384), r=8); g.bolts((1039, 293), r=10, col=STEEL); g.plate(cut([(980, 352), (1096, 348), (1096, 368), (980, 374)], 5), GUN, c=4)
    # ---- the keg, its two straps, the hose
    g.plate(cut([(556, 380), (770, 380), (770, 414), (556, 414)], 7), COAL, c=6)
    g.lathe((530, 520), (806, 520), [(0, 62), (0.05, 84), (0.05, 96), (0.13, 122), (0.13, 128), (0.22, 128), (0.22, 118), (0.44, 118), (0.44, 122), (0.56, 122), (0.56, 118), (0.78, 118), (0.78, 128), (0.87, 128), (0.87, 122), (0.95, 96), (0.95, 84), (1, 62)], STEEL, 0.6)
    g.lathe((612, 520), (724, 520), [(0, 121), (1, 121)], (92, 110, 122), 0.3)
    g.lathe((650, 520), (686, 520), [(0, 125), (1, 125)], STEEL, 0.6)
    for x in (566, 740): g.plate(cut([(x, 392), (x + 34, 392), (x + 38, 470), (x + 30, 560), (x + 4, 560), (x - 4, 470)], 6), BLUE, c=6, wear=1.4); g.bolts((x + 17, 412), (x + 17, 540), r=7, col=STEEL)
    g.lathe((800, 520), (842, 520), [(0, 44), (0.5, 44), (0.5, 26), (1, 24)], GUN); g.hose([(842, 520), (900, 522), (934, 494), (930, 456), (900, 430), (880, 410)], 17, (62, 70, 62), rib=13)
    g.hose([(536, 474), (524, 452), (530, 420), (548, 396)], 9, rib=10)
    # ---- front handle, carrying handle, small box sight, lamp
    g.plate(cut([(1000, 432), (1070, 428), (1080, 450), (1062, 560), (1004, 560), (1010, 470)], 9), (34, 36, 40), c=8, gloss=0.08); ribs(g, [(1040, 446), (1034, 552)], 46, 14, (20, 21, 24)); g.plate(cut([(990, 424), (1090, 418), (1090, 440), (990, 446)], 6), GUN, c=5)
    g.plate(cut([(508, 170), (530, 118), (706, 118), (734, 170), (704, 170), (690, 142), (548, 142), (538, 170)], 6), GUN, c=6, gloss=0.3); g.plate(cut([(556, 110), (684, 110), (684, 148), (556, 148)], 9), (34, 36, 40), c=8, gloss=0.08); ribs(g, [(566, 129), (676, 129)], 34, 14, (20, 21, 24))
    g.plate(cut([(790, 176), (806, 134), (872, 130), (900, 146), (900, 180)], 7), BLUE, c=7); g.plate(cut([(884, 142), (912, 146), (912, 174), (884, 174)], 4), DARK, c=4); g.bolts((830, 158), r=6); g.plate(cut([(780, 150), (802, 146), (798, 174), (780, 174)], 4), DARK, c=4)
    g.lamp(1022, 392, 5)
    g.save("heavy_b")


def sniper_b():
    """Long, straight and hard edged: white plates, a deep dark barrel housing with raised arrows, box sight, truss stock, flat box, two legs."""
    g = Long([(36, 18), (460, 330), (660, 512), (1316, 1326)], [(100, 232), (260, 336), (400, 432), (656, 612)], 0.72)
    # ---- muzzle, housing with its arrows
    g.lathe((1180, 334), (1236, 334), [(0, 22), (1, 22)], STEEL); g.plate(cut([(1226, 304), (1300, 308), (1316, 320), (1316, 348), (1300, 360), (1226, 364)], 6), COAL, c=8, gloss=0.3)
    for x in (1240, 1272): g.plate(cut([(x + 5, 320), (x + 22, 321), (x + 17, 348), (x, 348)], 4), (13, 14, 16), c=4, sink=True, wear=0)
    g.plate(cut([(620, 278), (1190, 292), (1208, 304), (1208, 362), (1190, 374), (620, 392)], [8, 10, 8, 8, 10, 8]), COAL, c=9, gloss=0.3, wear=0.8)
    for i in range(12):
        x = 664 + 43 * i; k = 1 - 0.018 * i; a = 40 * k; y = 335
        g.plate([(x, y - a), (x + 17, y - a), (x + 40, y), (x + 17, y + a), (x, y + a), (x + 23, y)], (74, 78, 84), c=5, slope=1.0, gloss=0.35, wear=0.9, shadow=0.8); g.plate(cut([(x - 2, y - 7), (x + 9, y - 7), (x + 15, y), (x + 9, y + 7), (x - 2, y + 7)], 2), (14, 15, 17), c=3, sink=True, wear=0)
    g.plate(cut([(640, 268), (1196, 283), (1204, 294), (640, 284)], 4), GUN, c=4)
    for x in range(660, 1180, 26): y = 270 + (x - 640) * 0.027; g.plate([(x, y - 5), (x + 14, y - 5), (x + 14, y + 5), (x, y + 5)], GUN, c=3, shadow=0.3, wear=0.4)
    # ---- open breech: steel block, orange catch
    g.pack(500, 286, 660, 392, 21, 22); g.lathe((506, 322), (664, 322), [(0, 27), (0.16, 27), (0.16, 33), (0.52, 33), (0.52, 28), (0.88, 28), (0.88, 34), (1, 34)], BRIGHT, 0.7); g.lathe((520, 372), (660, 372), [(0, 13), (0.5, 13), (0.5, 8), (1, 8)], STEEL)
    g.plate(cut([(556, 330), (586, 330), (592, 344), (592, 390), (570, 398), (556, 386)], 5), GUN, c=5, gloss=0.35); g.plate(cut([(562, 352), (584, 352), (584, 380), (562, 380)], 4), ORANGE, c=4, wear=0.7)
    # ---- white: body and top beam, long under-plate, truss leg
    g.plate(cut([(96, 296), (350, 288), (384, 272), (512, 272), (526, 286), (526, 330), (512, 352), (512, 398), (470, 420), (430, 416), (402, 392), (380, 346), (96, 346)], [6, 10, 10, 8, 6, 6, 8, 10, 10, 12, 14, 12, 6]), SNOW, c=9, wear=0.6)
    g.plate([(96, 436), (150, 432), (318, 340), (362, 340), (366, 356), (176, 470), (96, 480)], SNOW, c=7, wear=0.6); g.plate(cut([(150, 312), (330, 306), (330, 326), (150, 330)], 5), SNOW, c=4, sink=True, wear=0.5); g.plate(cut([(400, 292), (490, 292), (490, 320), (462, 338), (400, 338)], 7), SNOW, c=5, wear=0.5)
    g.plate(cut([(456, 396), (664, 390), (700, 380), (1010, 372), (1032, 386), (980, 404), (760, 418), (724, 446), (456, 446)], [8, 6, 8, 8, 6, 12, 10, 12, 8]), SNOW, c=9, wear=0.6); g.plate(cut([(748, 392), (930, 385), (922, 396), (756, 406)], 4), (18, 19, 22), c=4, sink=True, wear=0)
    g.seam([(690, 384), (700, 412), (680, 444)]); g.bolts((122, 324), (352, 316), (424, 398), (480, 420), (640, 418), (984, 388), (126, 456), (336, 350), r=6); g.plate(cut([(196, 420), (220, 406), (230, 420), (206, 434)], 3), ORANGE, c=3)
    # ---- shoulder pad, cheek plate
    g.plate(cut([(76, 280), (104, 280), (104, 490), (76, 490)], 5), STEEL, c=5, gloss=0.35); g.plate(cut([(36, 268), (66, 262), (84, 272), (84, 498), (66, 510), (36, 504), (46, 390)], [8, 8, 8, 8, 8, 8, 0]), (32, 33, 36), c=10, gloss=0.08); ribs(g, [(62, 280), (64, 496)], 30, 20, (16, 16, 18))
    g.lathe((196, 262), (196, 300), [(0, 6), (1, 6)], BRIGHT); g.lathe((290, 262), (290, 300), [(0, 6), (1, 6)], BRIGHT); g.plate(cut([(150, 256), (330, 248), (346, 262), (330, 278), (150, 282)], 8), (34, 36, 40), c=7, gloss=0.1); g.plate(cut([(284, 286), (300, 286), (300, 298), (284, 298)], 3), ORANGE, c=3)
    # ---- grip, guard, flat box
    g.guard(400, 520, 432, 498, 456, 11)
    g.plate(cut([(384, 402), (452, 418), (446, 470), (420, 580), (346, 580), (340, 562), (372, 470)], [10, 8, 10, 12, 12, 6, 10]), (36, 38, 42), c=9, gloss=0.1); ribs(g, [(420, 446), (386, 566)], 52, 15, (20, 21, 24)); g.plate(cut([(366, 394), (402, 404), (398, 452), (356, 578), (330, 570), (330, 552), (366, 450)], 7), SNOW, c=6, wear=0.6)
    g.plate(cut([(536, 440), (704, 436), (726, 560), (706, 586), (570, 590), (548, 570)], [5, 5, 12, 12, 14, 12]), COAL, c=9, gloss=0.25); g.plate(cut([(566, 462), (680, 460), (692, 530), (652, 562), (584, 562)], 10), COAL, c=5, sink=True, wear=0.6); g.plate(cut([(584, 478), (664, 476), (672, 520), (640, 546), (598, 546)], 9), GUN, c=5, gloss=0.25); g.plate(cut([(594, 578), (690, 574), (690, 596), (600, 600)], 6), ORANGE, c=5)
    # ---- the two legs
    g.plate(cut([(900, 384), (986, 380), (980, 416), (912, 420)], 8), GUN, c=6); g.bolts((944, 400), r=9, col=STEEL)
    for (x0, y0), (x1, y1) in (((956, 410), (1080, 640)), ((930, 410), (1000, 654))):
        g.lathe((x0, y0), (x1, y1), [(0, 13), (0.5, 13), (0.5, 9), (0.92, 9), (0.92, 14), (1, 13)], GUN, 0.45); q = lambda t: (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t); g.lathe(q(0.47), q(0.54), [(0, 16), (1, 16)], ORANGE, 0.3); g.lathe(q(0.10), q(0.40), [(0, 15), (1, 15)], COAL, 0.4)
    # ---- the box sight: a stepped wedge, tall at the front
    g.plate(cut([(452, 246), (742, 244), (742, 262), (452, 270)], 4), GUN, c=4); g.plate(cut([(486, 222), (540, 222), (548, 252), (478, 252)], 5), COAL, c=5); g.plate(cut([(640, 222), (704, 222), (712, 252), (632, 252)], 5), COAL, c=5)
    g.plate(cut([(400, 162), (446, 154), (446, 218), (400, 210)], 6), (32, 33, 36), c=6, gloss=0.08); g.plate(cut([(752, 106), (792, 100), (792, 226), (752, 222)], 7), COAL, c=7, gloss=0.3)
    g.plate(cut([(436, 150), (596, 140), (640, 104), (764, 104), (764, 222), (736, 232), (452, 232), (436, 216)], [8, 10, 10, 8, 10, 8, 10, 8]), SNOW, c=10, wear=0.6); g.plate(cut([(470, 170), (590, 164), (590, 196), (470, 200)], 7), SNOW, c=5, sink=True, wear=0.5); g.plate(cut([(656, 126), (742, 126), (742, 160), (656, 160)], 7), GUN, c=5)
    g.plate(E_(690, 194, 22, 22, 0, 360), COAL, c=6, gloss=0.3); g.plate(E_(690, 194, 11, 11, 0, 360), ORANGE, c=4); g.bolts((456, 212), (616, 214), (740, 208), (672, 142), (726, 142), r=5); g.plate(cut([(500, 126), (570, 122), (578, 142), (496, 146)], 5), COAL, c=4)
    g.save("sniper_b")


GUNS = {k: v for k, v in list(globals().items()) if k in ("smg_a", "smg_b", "heavy", "sniper", "rifle", "shotgun", "pistol", "smg_c", "heavy_b", "sniper_b")}
if __name__ == "__main__":
    for n in _a or GUNS: GUNS[n]()
