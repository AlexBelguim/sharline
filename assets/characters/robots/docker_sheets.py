"""The dockers' painted detail sheets: panel lines, bolts and stencils on their plates, and the hi-vis vest's cloth.

    python assets/characters/robots/docker_sheets.py [lasher tallyman winchman]   (writes docker/sheets/<kind>/*.png)

`frame_docker.py` lays them on through `robot_lib.sheet_layers`. Coordinates are metres in the rest pose (T-pose arms:
their outside is the top view): x to the robot's left, front = -Y, z up. The `_h` pictures engrave the lines.
"""
import math
import sys
from pathlib import Path

import numpy as np

OUT = Path(__file__).resolve().parent / "docker" / "sheets"
KINDS = ("lasher", "tallyman", "winchman", "stevedore")
KNEE_UP = 0.060
VEST_X, VEST_Z, VEST_F = 0.19, (1.07, 1.52), 0.165
TAPE = (0.082, 0.124, 1.136, 1.180)  # the reflective tape: |x| of the upright bands, z of the one round the body
# How much broader and deeper than drawn each trunk is made, and how far out that moves the shoulders (m).
SWELL = {"lasher": (1.38, 1.27), "tallyman": (1.38, 1.27), "winchman": (1.47, 1.34)}
WIDER = {"lasher": 0.061, "tallyman": 0.061, "winchman": 0.134}


def vest_x(kind):
    return VEST_X * SWELL[kind][0] * (1.2 if kind == "winchman" else 1.0)


def vest_f(kind):
    return VEST_F * SWELL[kind][1] * (1.2 if kind == "winchman" else 1.0)


INK, PALE, RUST = (24, 17, 14), (206, 198, 176), (128, 58, 26)
M = 2600  # pixels per metre on the body
PX = 3400  # and on the vest


def main(kind):
    from PIL import Image, ImageDraw, ImageFont
    from scipy.ndimage import gaussian_filter, zoom

    out = OUT / kind
    out.mkdir(parents=True, exist_ok=True)
    seed = KINDS.index(kind)
    rng = np.random.default_rng(31 + seed)
    unit = ("17", "03", "22", "01")[seed]

    def noise(shape, cell):
        s = max(1, int(cell // 4))
        n = gaussian_filter(rng.standard_normal((shape[0] // s + 3, shape[1] // s + 3)), cell / s / 2, mode="wrap")
        n = zoom((n - n.mean()) / n.std(), s, order=1)[:shape[0], :shape[1]]
        return np.clip(0.5 + 0.22 * n, 0, 1)

    def font(px, bold=True):
        return ImageFont.truetype("arialbd.ttf" if bold else "arial.ttf", px)

    class View:
        """A whole-body view: u from u0 to u1, v from v0 to v1. `flip`: laid on mirrored."""

        def __init__(self, name, u0, u1, v0, v1, flip=False):
            self.name, self.b, self.flip = name, (u0, u1, v0, v1), flip
            size = (int((u1 - u0) * M), int((v1 - v0) * M))
            self.col, self.h = Image.new("RGBA", size, (*INK, 0)), Image.new("L", size, 128)
            self.c, self.g = ImageDraw.Draw(self.col), ImageDraw.Draw(self.h)

        def p(self, pts):
            if self.name in ("marks_front", "marks_back", "marks_top"):  # the arms' marks go out with the arms
                pts = [(u + math.copysign(WIDER.get(kind, 0.0) * 0.95, u) if abs(u) > 0.15 else u, v) for u, v in pts]
            return [((u - self.b[0]) * M, (self.b[3] - v) * M) for u, v in pts]

        def line(self, *pts, w=0.0014, a=235):
            q = self.p(pts)
            self.c.line(q, fill=(*INK, a), width=max(2, round(w * M)), joint="curve")
            self.g.line(q, fill=30, width=max(2, round(w * M)), joint="curve")
            self.c.line([(x + 2.8, y + 2.8) for x, y in q], fill=(178, 160, 138, 105), width=2, joint="curve")

        def weld(self, *pts):
            """A bead of weld along a line: small raised ripples."""
            q = self.p(pts)
            for (x0, y0), (x1, y1) in zip(q, q[1:]):
                n = max(2, int(np.hypot(x1 - x0, y1 - y0) / 6))
                for i in range(n + 1):
                    x, y = x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n + rng.uniform(-1.2, 1.2)
                    self.c.ellipse((x - 6, y - 6, x + 6, y + 6), fill=(78, 62, 54, 255), outline=(*INK, 255))
                    self.g.ellipse((x - 6, y - 6, x + 6, y + 6), fill=205)

        def dot(self, u, v, r=0.0032):
            (x, y), q = self.p([(u, v)])[0], r * M
            self.c.ellipse((x - q, y - q, x + q, y + q), fill=(88, 76, 68, 255), outline=(*INK, 255), width=2)
            self.c.line((x - q * .55, y - q * .35, x + q * .55, y + q * .35), fill=(*INK, 255), width=2)
            self.g.ellipse((x - q, y - q, x + q, y + q), fill=80)
            # a run of rust under it
            ln = rng.uniform(8, 34)
            self.c.polygon([(x - q * .6, y + q), (x + q * .6, y + q), (x + 1, y + q + ln), (x - 1, y + q + ln)], fill=(*RUST, 120))

        def slot(self, u, v, hu, hv):
            (x0, y0), (x1, y1) = self.p([(u - hu, v + hv), (u + hu, v - hv)])
            r = min(x1 - x0, y1 - y0) / 2
            self.c.rounded_rectangle((x0, y0, x1, y1), r, fill=(*INK, 255))
            self.g.rounded_rectangle((x0, y0, x1, y1), r, fill=10)

        def fill(self, pts, rgb, a=255):
            self.c.polygon(self.p(pts), fill=(*rgb, a))

        def hazard(self, u0, u1, v0, v1, step=0.013):
            """Black slanted stripes on yellow paint."""
            k = v1 - v0
            u = u0 - k
            while u < u1:
                a = [(u, v0), (u + step * .55, v0), (u + step * .55 + k, v1), (u + k, v1)]
                self.fill([(min(max(x, u0), u1), v) for x, v in a], INK, 245)
                u += step

        def bands(self, poly, rgb, wide=0.022, step=0.044, slope=1.0, a=250):
            """Slanted bands inside an outline."""
            mask, lines = Image.new("L", self.col.size, 0), Image.new("L", self.col.size, 0)
            ImageDraw.Draw(mask).polygon(self.p(poly), fill=a)
            us, vs = [q[0] for q in poly], [q[1] for q in poly]
            dv = max(vs) - min(vs)
            u, dr = min(us) - dv, ImageDraw.Draw(lines)
            while u < max(us) + dv:
                x0, x1 = (u, u + dv) if slope > 0 else (u + dv, u)
                dr.polygon(self.p([(x0, min(vs)), (x0 + wide, min(vs)), (x1 + wide, max(vs)), (x1, max(vs))]), fill=255)
                u += step
            self.col.paste(Image.new("RGBA", self.col.size, (*rgb, a)), (0, 0), Image.fromarray(np.minimum(np.asarray(mask), np.asarray(lines))))

        def write(self, u, v, s, h, rgb=INK, rot=0):
            t = Image.new("L", (int(len(s) * h * M) + 24, int(h * M * 1.7)), 0)
            ImageDraw.Draw(t).text((t.width / 2, t.height / 2), s, font=font(int(h * M * 1.25)), fill=255, anchor="mm")
            t = t.rotate(rot, expand=True)
            if self.flip:
                t = t.transpose(Image.FLIP_LEFT_RIGHT)
            x, y = self.p([(u, v)])[0]
            self.col.paste(Image.new("RGBA", t.size, (*rgb, 255)), (int(x - t.width / 2), int(y - t.height / 2)), t)

        def save(self):
            a = np.asarray(self.col, float)
            n = noise(a.shape[:2], 26) * 0.6 + noise(a.shape[:2], 9) * 0.4
            al = a[..., 3] * np.clip((0.76 - n) * 9, 0.10, 1)  # worn away in places
            Image.fromarray(np.dstack([a[..., :3], al]).astype("uint8")).save(out / f"{self.name}.png")
            self.h.save(out / f"{self.name}_h.png")

    if kind == "stevedore":
        stevedore(View)
        print("wrote", out)
        return
    # ---------------------------------------------------------------------------------------- side views (front, up)
    for nm in ("marks_side", "marks_side_l"):  # side: seen on the robot's right; side_l: on its left
        s = View(nm, -0.26, 0.26, 0.0, 1.76, flip=nm == "marks_side_l")
        s.line((0.052, 1.690), (0.040, 1.664), (-0.090, 1.652)); s.line((-0.030, 1.655), (-0.036, 1.612), w=.001)
        s.dot(-0.078, 1.640, .0026); s.dot(0.060, 1.545, .0024); s.dot(0.030, 1.548, .0024)
        s.write(-0.030, 1.672, f"LP-{unit}", 0.0090, PALE)
        # thigh
        s.line((0.062, 0.850), (0.044, 0.790), (0.050, 0.690), (0.036, 0.640))
        s.line((-0.050, 0.700), (-0.018, 0.690), (0.000, 0.660)); s.weld((-0.046, 0.668), (0.006, 0.640))
        for u, v in ((0.056, 0.830), (-0.052, 0.840), (0.050, 0.655), (-0.044, 0.650), (0.010, 0.846)):
            s.dot(u, v)
        s.write(0.010, 0.742, unit, 0.030, PALE if nm == "marks_side_l" or kind != "lasher" else INK)
        s.write(0.010, 0.712, "BERTH 1", 0.0062, PALE if nm == "marks_side_l" or kind != "lasher" else INK)
        # calf
        s.line((0.046, 0.440), (0.030, 0.380), (0.034, 0.280), (0.018, 0.230))
        s.line((-0.060, 0.410), (-0.030, 0.396), (-0.022, 0.330), (-0.034, 0.300))
        s.weld((-0.020, 0.372), (0.026, 0.352))
        for u, v in ((0.040, 0.420), (-0.050, 0.440), (0.022, 0.250), (-0.028, 0.318), (0.002, 0.428)):
            s.dot(u, v)
        s.slot(0.004, 0.268, 0.0024, 0.013); s.slot(0.012, 0.268, 0.0024, 0.013)
        s.write(0.000, 0.398, "R-2" if nm == "marks_side" else "L-2", 0.010, INK if nm == "marks_side_l" or kind != "lasher" else PALE)
        # foot
        s.line((-0.064, 0.060), (-0.030, 0.052), (0.010, 0.056)); s.line((0.120, 0.052), (0.170, 0.040))
        s.dot(-0.050, 0.044, .0026); s.dot(0.150, 0.036, .0024)
        s.save()
    # ---------------------------------------------------------------------------------------- back (x to the left, up)
    b = View("marks_back", -0.84, 0.84, 0.0, 1.76)
    for k in (1, -1):
        b.line((k * .020, 1.690), (k * .048, 1.668), (k * .056, 1.615)); b.dot(k * .062, 1.655, .0026)
        b.line((k * .062, 0.80), (k * .068, 0.70), (k * .116, 0.690)); b.dot(k * .066, 0.82); b.dot(k * .120, 0.665)
        b.line((k * .056, 0.445), (k * .070, 0.405), (k * .102, 0.405), (k * .114, 0.445))
        b.dot(k * .060, 0.390); b.dot(k * .110, 0.390); b.slot(k * .085, 0.366, 0.010, 0.002); b.slot(k * .085, 0.358, 0.010, 0.002)
        b.line((k * .040, 0.955), (k * .034, 0.915), (k * .014, 0.880)); b.dot(k * .036, 0.962, .0028)
        b.line((k * .040, 1.030), (k * .040, 0.995)); b.dot(k * .060, 1.016)
        b.line((k * .52, 1.318), (k * .56, 1.300), (k * .640, 1.304)); b.dot(k * .515, 1.292); b.dot(k * .640, 1.292, .0026)
    b.write(0.0, 0.940, "LISLE PORT", 0.0070, PALE)
    b.write(0.0, 1.660, unit, 0.016, PALE)
    b.save()
    # ---------------------------------------------------------------------------------------- front (x to the left, up)
    f = View("marks_front", -0.84, 0.84, 0.0, 1.76)
    for k in (1, -1):
        f.line((k * .062, 0.830), (k * .072, 0.755), (k * .064, 0.660), (k * .076, 0.640)); f.dot(k * .070, 0.812); f.dot(k * .108, 0.806)
        f.weld((k * .070, 0.720), (k * .112, 0.708))
        f.line((k * .062, 0.560), (k * .072, 0.546), (k * .098, 0.546), (k * .108, 0.560)); f.dot(k * .085, 0.590, .0028)
        f.line((k * .064, 0.440), (k * .070, 0.330), (k * .078, 0.250)); f.line((k * .070, 0.330), (k * .098, 0.322), w=.001)
        f.dot(k * .068, 0.450); f.dot(k * .102, 0.450); f.dot(k * .085, 0.222, .0028)
        f.slot(k * .092, 0.292, 0.0022, 0.013)
        f.line((k * .036, 0.960), (k * .030, 0.905), (k * .012, 0.862)); f.dot(k * .040, 0.950, .0028)
        f.line((k * .074, 1.034), (k * .066, 1.018), (k * .066, 0.994)); f.dot(k * .084, 1.012, .0028)
        f.line((k * .034, 1.520), (k * .030, 1.545)); f.line((k * .020, 1.690), (k * .046, 1.676))
        f.line((k * .520, 1.322), (k * .570, 1.300), (k * .640, 1.304)); f.dot(k * .515, 1.294); f.dot(k * .600, 1.288, .0026)
        f.line((k * .340, 1.322), (k * .400, 1.312)); f.dot(k * .345, 1.296, .0028)
    # The breastbone: scratches kept as a count of shifts; the tallyman's go all the way down.
    chalk = (222, 216, 198, 245) if kind == "lasher" else (*INK, 245)
    rows = 7 if kind == "tallyman" else 2
    for r in range(rows):
        v = 1.366 - r * 0.0205
        for g in range(2):
            u0 = -0.032 + g * 0.034
            for i in range(4):
                u = u0 + i * 0.0060 + rng.uniform(-.0008, .0008)
                f.c.line(f.p([(u, v), (u + rng.uniform(-.0012, .0012), v - 0.0150)]), fill=chalk, width=5)
            if rng.random() > 0.12:
                f.c.line(f.p([(u0 - .003, v - .013), (u0 + .021, v - .002)]), fill=chalk, width=5)
    f.save()
    # ---------------------------------------------------------------------------------------- top (x to the left, front)
    t = View("marks_top", -0.84, 0.84, -0.26, 0.26)
    for k in (1, -1):
        # the shoulder slabs: x 0.16-0.31
        t.line((k * .152, 0.036), (k * .170, 0.046), (k * .260, 0.046)); t.line((k * .152, -0.036), (k * .170, -0.048), (k * .260, -0.048))
        # A port stencil: a solid square with a hook left out of it, the number under it.
        o = -0.026  # the slab hangs lower than drawn
        t.fill([(k * (.178 + o), -.030), (k * (.216 + o), -.030), (k * (.216 + o), .022), (k * (.178 + o), .022)], INK)
        for q in ([(.183, -.006), (.200, -.006), (.200, .002), (.183, .002)], [(.196, -.020), (.211, -.020), (.211, .002), (.204, .002), (.204, -.012), (.196, -.012)]):
            t.fill([(k * (u + o), v) for u, v in q], (188, 122, 38))
        t.write(k * (.240 + o), -.004, unit, 0.040, rot=90 * k)
        t.write(k * (.262 + o), -.004, "LISLE", 0.0105, rot=90 * k)
        t.fill([(k * .252, -.036), (k * .257, -.036), (k * .257, .036), (k * .252, .036)], INK)
        # the upper arm, the forearm
        t.line((k * .345, 0.020), (k * .395, 0.014), (k * .418, 0.022)); t.dot(k * .350, -0.024, .0028); t.dot(k * .420, -0.020, .0026)
        t.line((k * .500, 0.030), (k * .530, 0.008), (k * .620, 0.004), (k * .650, 0.014)); t.dot(k * .505, -0.030); t.dot(k * .625, 0.018, .0028)
        t.weld((k * .560, -0.028), (k * .560, 0.004))
        t.write(k * .600, -0.010, "HOOK" if k > 0 else "HAUL", 0.0070, PALE if (k < 0 and kind == "lasher") or kind == "tallyman" else INK, rot=90 * k)
    # Hazard stripes over the end of the right forearm's guard.
    t.hazard(-0.660, -0.622, -0.030, 0.030)
    t.save()

    # ---------------------------------------------------------------------------------------- the vest's cloth
    def cloth(name, u0, u1, front):
        w, h = int((u1 - u0) * PX), int((VEST_Z[1] - VEST_Z[0]) * PX)
        u = u0 + (np.arange(w) + .5) / PX
        z = VEST_Z[1] - (np.arange(h) + .5) / PX
        U, V = np.meshgrid(u, z)
        col = np.ones((h, w, 3)) * np.array((0.745, 0.790, 0.235))
        hgt, ink, light = np.zeros((h, w)), np.zeros((h, w)), np.zeros((h, w))

        def seam(d, where, stitch=True):
            nonlocal hgt, ink, light
            along = V if np.abs(np.gradient(d, axis=1)).mean() > np.abs(np.gradient(d, axis=0)).mean() else U
            e = np.exp(-(d / .0009) ** 2) * where
            ink += .85 * e
            hgt -= .0009 * e
            if stitch:
                for off in (-.0042, .0042):
                    row = np.exp(-((d - off) / .0006) ** 2) * where * (np.mod(along, .0046) < .003)
                    light += .6 * row
                    hgt += .0004 * row

        a = np.abs(U)
        t0, t1, tz0, tz1 = TAPE
        if front:
            seam(a - 0.072, V > 1.18)        # the facing beside the front edge
            seam(V - 1.330 + 0.10 * (a - 0.09), a > 0.03)  # the yoke
        else:
            seam(U + 0.012, V < 1.30)
        seam(V - 1.102, 1.0)
        # The tape: glass-bead cloth sewn on along both edges, crazed and rubbed where it bends.
        dz = np.maximum(tz0 - V, V - tz1)
        d = np.minimum(np.maximum(np.maximum(t0 - a, a - t1), tz0 - V), dz) if front else dz
        on = np.clip(.5 - d / .0004, 0, 1)
        q = 2 * np.pi / .0030
        bead = .5 + .5 * np.cos(U * q) * np.cos((V + U * .58) * q)
        craze = np.clip((np.abs(noise((h, w), 30) - .5) < .012) * 1.0, 0, 1) * (noise((h, w), 120) > .5)
        rub = np.clip((noise((h, w), 70) * .6 + noise((h, w), 18) * .4 - .60) * 9, 0, 1)
        silver = np.array((.600, .610, .605))[None, None] * (.90 + .12 * bead + .16 * (noise((h, w), 200) - .5))[..., None]
        silver = silver * (1 - .55 * rub[..., None]) + np.array((.42, .43, .30)) * .55 * rub[..., None]
        silver = silver * (1 - .45 * craze[..., None])
        col = col * (1 - on[..., None]) + silver * on[..., None]
        ink += .75 * np.exp(-(d / .0008) ** 2)
        along = np.where(np.abs(d - dz) < 1e-9, U, V)
        light += .8 * np.exp(-((d + .0026) / .0006) ** 2) * (np.mod(along, .0046) < .003)
        hgt -= .0005 * np.exp(-((d + .0026) / .0008) ** 2)
        # Fine crumples; the big folds are in the mesh.
        rel = 0.0026 * (noise((h, w), 150) - .5) + 0.0012 * (noise((h, w), 46) - .5)
        for i in range(34):
            x0, z0 = rng.uniform(-VEST_X, VEST_X), rng.uniform(1.09, 1.42)
            q, L, wd, am = np.radians(rng.uniform(40, 140) + (90 if rng.random() < .3 else 0)), rng.uniform(.03, .08), rng.uniform(.0025, .0050), rng.uniform(.0008, .0018)
            s_ = (U - x0) * np.cos(q) + (V - z0) * np.sin(q)
            n_ = -(U - x0) * np.sin(q) + (V - z0) * np.cos(q) + .003 * np.sin(s_ * 60 + i)
            fade = np.clip((s_ + .1 * L) / (.3 * L), 0, 1) * np.clip((L - s_) / (.6 * L), 0, 1)
            rel += am * fade * (np.exp(-(n_ / wd) ** 2) - .6 * np.exp(-((n_ - 1.7 * wd) / wd) ** 2))
        gy, gx = (gaussian_filter(np.gradient(rel, axis=i), 5) * PX for i in (0, 1))
        shade = np.clip(1 + 1.1 * gy + .45 * gx, .62, 1.28)
        q = 2 * np.pi / .0042
        weave = np.sin(U * q) * np.sin(V * q)
        o = col * (shade * (.86 + .26 * noise((h, w), 260) + .03 * weave))[..., None] * (1 + .4 * np.clip(light, 0, 1))[..., None]
        # Grease and soot: heavy at the hem, hand marks, streaks; sun-bleached on the shoulders.
        n1, n2 = noise((h, w), 90), noise((h, w), 24)
        g = np.clip((1.190 - V) / .10, 0, 1) * (.25 + .8 * n1) * .62 + np.clip((n1 * .65 + n2 * .35 - .66) * 5, 0, 1) * .42
        streak = gaussian_filter(rng.standard_normal((h // 4 + 1, w // 4 + 1)), (40, 1.6))
        streak = zoom(streak / streak.std(), 4, order=1)[:h, :w]
        g = np.clip(g + np.clip(streak - 1.1, 0, 1) * .4, 0, .82)[..., None]
        o = o * (1 - g) + np.array((.215, .180, .095)) * g
        bl = (np.clip((V - 1.42) / .07, 0, 1) * .22)[..., None]
        o = o * (1 - bl) + np.array((.86, .90, .52)) * bl
        dk = np.clip(ink, 0, 1)[..., None] * .82
        o = np.clip(o * (1 - dk) + np.array((.13, .12, .035)) * dk, 0, 1)
        Image.fromarray((o * 255).astype("uint8")).save(out / f"{name}.png")
        g16 = np.clip(.5 + (hgt + rel + .0001 * weave) / .024, 0, 1)
        Image.fromarray((g16 * 65535).astype("uint16")).save(out / f"{name}_h.png")

    cloth("vest_front", -VEST_X, VEST_X, True)
    cloth("vest_side", -VEST_F, VEST_F, False)
    print("wrote", out, len(list(out.glob("*.png"))))


def broad(x):
    """The boss's chest, drawn at a docker's width: from 6 cm out, 1.42 times as wide."""
    return x if abs(x) < 0.06 else math.copysign(0.06 + (abs(x) - 0.06) * 1.42, x)


def stevedore(View):
    """The boss's marks: hazard bands on the hook arm, red and white on the chest, seams, bolts, stencils."""
    RED = (168, 62, 34)
    for nm in ("marks_side", "marks_side_l"):
        lf = nm == "marks_side_l"
        s = View(nm, -0.26, 0.26, 0.0, 1.76, flip=lf)
        s.line((0.076, 0.850), (0.056, 0.790), (0.062, 0.690), (0.046, 0.640)); s.weld((-0.060, 0.668), (0.010, 0.640))
        s.line((-0.064, 0.720), (-0.020, 0.700), (0.000, 0.668))
        for u, v in ((0.068, 0.830), (-0.066, 0.840), (0.060, 0.655), (-0.056, 0.650), (0.010, 0.850)):
            s.dot(u, v, .0040)
        s.write(0.008, 0.745, "01", 0.036, PALE if lf else INK); s.write(0.008, 0.708, "LISLE PORT", 0.0070, PALE if lf else INK)
        s.line((0.056, 0.440), (0.038, 0.380), (0.042, 0.280), (0.022, 0.230)); s.line((-0.076, 0.410), (-0.038, 0.396), (-0.028, 0.320))
        s.weld((-0.026, 0.372), (0.034, 0.350))
        for u, v in ((0.050, 0.420), (-0.062, 0.440), (0.028, 0.250), (-0.036, 0.318), (0.004, 0.430)):
            s.dot(u, v, .0038)
        s.slot(0.006, 0.268, 0.003, 0.015); s.slot(0.016, 0.268, 0.003, 0.015); s.write(0.0, 0.398, "SWL 2T", 0.0095, PALE)
        s.line((-0.078, 0.060), (-0.036, 0.052), (0.012, 0.056)); s.dot(-0.060, 0.044); s.dot(0.180, 0.036, .0028)
        s.line((0.030, 1.290), (0.010, 1.240), (0.020, 1.190)); s.dot(0.050, 1.220)
        s.save()
    b = View("marks_back", -0.84, 0.84, 0.0, 1.76)
    f = View("marks_front", -0.84, 0.84, 0.0, 1.76)
    for k in (1, -1):
        b.line((broad(k * .040), 1.395), (broad(k * .120), 1.395), (broad(k * .165), 1.350), (broad(k * .165), 1.240)); b.weld((broad(k * .050), 1.200), (broad(k * .150), 1.215))
        b.dot(broad(k * .050), 1.140, .004); b.dot(broad(k * .150), 1.380, .004); b.dot(broad(k * .172), 1.225, .004)
        b.line((k * .080, 0.80), (k * .088, 0.70), (k * .150, 0.690)); b.dot(k * .086, 0.82); b.dot(k * .150, 0.665)
        b.line((k * .076, 0.445), (k * .094, 0.405), (k * .138, 0.405), (k * .150, 0.445)); b.dot(k * .080, 0.390); b.dot(k * .148, 0.390)
        b.slot(k * .115, 0.366, 0.012, 0.0024); b.slot(k * .115, 0.356, 0.012, 0.0024)
        b.line((k * .052, 0.955), (k * .044, 0.915), (k * .018, 0.880)); b.dot(k * .080, 1.016, .0036)
        f.bands([(broad(k * x), z) for x, z in ((.082, 1.200), (.150, 1.190), (.206, 1.255), (.206, 1.365), (.150, 1.425), (.082, 1.410))],
                RED, 0.052, 0.104, slope=k)
        f.line((broad(k * .066), 1.420), (broad(k * .060), 1.375), (broad(k * .064), 1.262)); f.dot(broad(k * .064), 1.405, .004); f.dot(broad(k * .058), 1.236, .004)
        f.line((broad(k * .110), 1.120), (broad(k * .124), 1.160), (broad(k * .180), 1.196)); f.dot(broad(k * .088), 1.180, .0038); f.dot(broad(k * .170), 1.170, .0038)
        f.line((k * .092, 0.830), (k * .104, 0.755), (k * .094, 0.660), (k * .108, 0.640)); f.dot(k * .100, 0.812, .004); f.dot(k * .150, 0.806, .004)
        f.weld((k * .098, 0.720), (k * .154, 0.706))
        f.line((k * .094, 0.440), (k * .102, 0.330), (k * .112, 0.250)); f.line((k * .102, 0.330), (k * .140, 0.322), w=.001)
        f.dot(k * .096, 0.450, .004); f.dot(k * .140, 0.450, .004); f.slot(k * .130, 0.292, 0.003, 0.015)
        f.line((k * .048, 0.960), (k * .040, 0.905), (k * .016, 0.862)); f.dot(k * .054, 0.950, .0036)
    b.write(0.0, 0.940, "LISLE PORT", 0.0090, PALE)
    f.write(0.0, 1.376, "STEVEDORE", 0.0095)
    # The hook arm: the block's front.
    f.bands([(-.740, 1.24), (-.595, 1.24), (-.595, 1.43), (-.740, 1.43)], INK, 0.026, 0.054)
    f.line((.600, 1.350), (.650, 1.330), (.730, 1.334)); f.dot(.610, 1.300); f.dot(.720, 1.300)
    b.save()
    f.save()
    # Seen from above, u runs to its right: the hook arm is on the + side.
    t = View("marks_top", -0.84, 0.84, -0.26, 0.26)
    t.bands([(.442, -.150), (.195, -.150), (.195, .070), (.442, .070)], INK, 0.030, 0.064)
    t.bands([(.752, -.165), (.555, -.165), (.555, .085), (.752, .085)], INK, 0.028, 0.058)
    t.line((-.220, .030), (-.245, .044), (-.370, .044)); t.line((-.220, -.100), (-.245, -.118), (-.370, -.118))
    t.write(-.302, -.040, "01", 0.050, PALE, rot=-90); t.fill([(-.352, -.09), (-.360, -.09), (-.360, .014), (-.352, .014)], PALE)
    t.line((-.610, .000), (-.640, -.020), (-.740, -.020)); t.weld((-.680, -.075), (-.680, -.030)); t.write(-.650, -.050, "PORT", 0.010, PALE, rot=-90)
    t.save()


if __name__ == "__main__":
    for kd in sys.argv[1:] or KINDS:
        main(kd)
