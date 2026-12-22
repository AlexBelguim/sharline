"""The A1's painted detail sheets, and the shape of its backpack's cloth.

    python assets/characters/robots/a1_sheets.py        (needs numpy, scipy and Pillow; writes a1/sheets/*.png)

Two kinds of sheet, both laid on the model by `robot_lib.paint_nodes` during the bake:

- `pack_back` / `pack_side`: the backpack's whole cloth (colour, and a height map for the relief): panels, piping,
  stitching, zips, folds, the weave. `puff_back` / `puff_side` give the same panels as real shape; `frame_a1.py`
  builds the bag's mesh with them, so the seams in the paint sit in the seams of the mesh.
- `marks_side`, `marks_back`, `marks_front`, `marks_top`: panel lines, fasteners and stencils on the ivory plates, in
  whole-body views of the rest pose (T-pose arms: their outside is the top view). The alpha is the paint; the height
  engraves the lines.

Coordinates are metres: x to the robot's left, front = -Y, z up.
"""
from pathlib import Path

import numpy as np

OUT = Path(__file__).resolve().parent / "a1" / "sheets"
# The pack: its centre plane (front coordinate) and the area its sheets cover.
PACK_F = -0.166
PACK_Z = (0.95, 1.49)
PACK_X = 0.16
PACK_D = 0.12
KNEE_UP = 0.060  # how much higher the knees are than Rain's
PX = 3400  # pack sheet pixels per metre


def leg_z(z):
    """The marks were drawn on Rain's leg lengths; the A1's knees sit KNEE_UP higher (`frame_a1.fit_legs`)."""
    k = KNEE_UP
    if z > 0.866 or z < 0.14:
        return z
    if z > 0.596:
        return 0.866 - (0.866 - z) * (0.270 - k) / 0.270
    if z > 0.430:
        return z + k
    return 0.081 + (z - 0.081) * (0.349 + k) / 0.349


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def rrect(u, v, u0, u1, v0, v1, r):
    """Signed distance to a rounded rectangle (negative inside)."""
    cu, cv = (u0 + u1) / 2, (v0 + v1) / 2
    qx = np.abs(u - cu) - ((u1 - u0) / 2 - r)
    qy = np.abs(v - cv) - ((v1 - v0) / 2 - r)
    return np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - r


# The panels: (u0, u1, z0, z1, corner radius, how far they stand out, how soft the edge is)
LID = (-0.114, 0.114, 1.262, 1.60, 0.034, 0.0125, 0.010)
LID_TOP = (-0.094, 0.094, 1.366, 1.60, 0.028, 0.003, 0.006)
CENTRE = (-0.084, 0.084, 1.078, 1.30, 0.010, 0.006, 0.010)
LOW = (-0.090, 0.090, 1.010, 1.070, 0.012, 0.005, 0.010)
S_TOP = (-0.052, 0.054, 1.248, 1.408, 0.024, 0.007, 0.010)
S_POUCH = (-0.058, 0.060, 1.000, 1.212, 0.026, 0.019, 0.016)


def oval(u, z):
    """The lighter tongue on the side pouch, narrowing downward."""
    t = np.clip((z - 1.03) / 0.13, 0, 1)
    return np.maximum(np.abs(u - 0.0) - (0.013 + 0.018 * np.sqrt(t)), np.maximum(z - 1.176, 1.026 - z))


def raised(u, z, p):
    d = rrect(u, z, *p[:5])
    return p[5] * smooth(0.0, -p[6], d) + 0.35 * p[5] * smooth(0.0, -0.05, d)


def puff_back(x, z):
    h = np.maximum(raised(x, z, LID) + raised(x, z, LID_TOP), 0)
    return np.maximum(h, np.maximum(raised(x, z, CENTRE), raised(x, z, LOW)))


def puff_side(f, z):
    return np.maximum(raised(f, z, S_TOP), raised(f, z, S_POUCH))


# ------------------------------------------------------------------------------------------------ the sheets
def main():
    from PIL import Image, ImageDraw, ImageFont
    from scipy.ndimage import gaussian_filter, map_coordinates

    OUT.mkdir(parents=True, exist_ok=True)
    rng = np.random.default_rng(11)

    def noise(shape, cell, stretch=(1.0, 1.0)):
        """Smooth noise 0..1 with features `cell` pixels across (stretched per axis)."""
        n = gaussian_filter(rng.standard_normal((shape[0] // 4 + 2, shape[1] // 4 + 2)),
                            (cell * stretch[0] / 8, cell * stretch[1] / 8), mode="wrap")
        n = (n - n.mean()) / (n.std() + 1e-9)
        yy, xx = np.meshgrid(np.arange(shape[0]) / 4, np.arange(shape[1]) / 4, indexing="ij")
        return np.clip(0.5 + 0.22 * map_coordinates(n, (yy, xx), order=1, mode="nearest"), 0, 1)

    def fold(z, u, z0, u0, ang, length, width, amp):
        """One cloth fold: a soft ridge from (u0, z0) running `ang` degrees, dying away."""
        a = np.radians(ang)
        s = (u - u0) * np.cos(a) + (z - z0) * np.sin(a)
        t = -(u - u0) * np.sin(a) + (z - z0) * np.cos(a)
        t = t + 0.12 * length * np.sin(s / length * 2.2) * 0.35
        w = width * (0.55 + 0.9 * np.clip(s / length, 0, 1))
        fade = smooth(-0.15 * length, 0.12 * length, s) * smooth(length, 0.25 * length, s)
        return amp * fade * (np.exp(-(t / w) ** 2) - 0.6 * np.exp(-((t - 1.7 * w) / w) ** 2))

    def cloth(half, panels, base, extra):
        w, h = int(2 * half * PX), int((PACK_Z[1] - PACK_Z[0]) * PX)
        u = (np.arange(w) + 0.5) / PX - half
        z = PACK_Z[1] - (np.arange(h) + 0.5) / PX
        U, V = np.meshgrid(u, z)
        col = np.ones((h, w, 3)) * np.array(base)
        hgt = np.zeros((h, w))
        ink = np.zeros((h, w))
        light = np.zeros((h, w))
        for p, tint, stitch in panels:
            d = rrect(U, V, *p[:5])
            m = smooth(0.0004, -0.0004, d)[..., None]
            col = col * (1 - m) + np.array(tint) * m
            # the panel hides what is under it
            for a in (ink, light, hgt):
                a *= 1 - m[..., 0]
            ink += np.exp(-(d / 0.0011) ** 2) * 0.95 + 0.38 * smooth(0.010, 0.0, d) * (d > 0)
            # piping just inside the edge, two rows of stitches inside that
            pipe = np.exp(-((d + 0.0036) / 0.0016) ** 2)
            hgt += 0.0011 * pipe
            light += 0.55 * pipe
            ink += 0.5 * np.exp(-((d + 0.0062) / 0.0007) ** 2)
            if stitch:
                along = np.where(np.abs(np.gradient(d, axis=1)) > np.abs(np.gradient(d, axis=0)), V, U)
                dash = (np.mod(along, 0.0046) < 0.0030)
                row = np.exp(-((d + 0.0095) / 0.00062) ** 2)
                light += 0.75 * row * dash
                hgt += 0.0004 * row * dash - 0.0003 * row * ~dash
                ink += 0.25 * row * ~dash
        env = dict(U=U, V=V, col=col, hgt=hgt, ink=ink, light=light)
        extra(env)
        col, hgt, ink, light = env["col"], env["hgt"], env["ink"], env["light"]
        # Large folds and a crumpled surface.
        crump = noise((h, w), 110, (1.6, 0.8)) - 0.5
        crump2 = noise((h, w), 42, (1.2, 0.8)) - 0.5
        relief = env.get("folds", 0) + 0.0022 * crump + 0.0007 * crump2
        hgt = hgt + relief
        # Painted light: the folds' upper sides lighter, their undersides darker (a hand-painted look).
        gy = gaussian_filter(np.gradient(relief, axis=0), 5) * PX
        gx = gaussian_filter(np.gradient(relief, axis=1), 5) * PX
        shade = np.clip(1.0 + 1.15 * gy + 0.45 * gx, 0.68, 1.35)
        # The weave: a plain canvas, threads about 2 mm wide: any finer and the atlas turns it into stripes.
        k = 2 * np.pi / 0.0042
        weave = np.sin(U * k) * np.sin(V * k)
        hgt = hgt + 0.00010 * weave
        tone = 0.86 + 0.28 * noise((h, w), 300) + 0.14 * (noise((h, w), 60) - 0.5) + 0.035 * weave
        out = col * (shade * tone)[..., None]
        # Faded where it stands out, dusty toward the bottom, a few scuffs.
        out = out * (1 + 0.55 * np.clip(light, 0, 1))[..., None]
        dust = (0.34 * smooth(1.12, 0.98, V) * noise((h, w), 70))[..., None]
        out = out * (1 - dust) + np.array((0.60, 0.50, 0.34)) * dust
        scuff = (smooth(0.74, 0.86, noise((h, w), 26, (0.6, 2.2))) * 0.22)[..., None]
        out = out * (1 - scuff) + np.array((0.62, 0.55, 0.32)) * scuff
        dk = np.clip(ink, 0, 1)[..., None]
        out = out * (1 - 0.86 * dk) + np.array((0.085, 0.07, 0.03)) * 0.86 * dk
        return np.clip(out, 0, 1), hgt

    def save(name, rgb, hgt, scale=0.012):
        Image.fromarray((rgb * 255).astype("uint8")).save(OUT / f"{name}.png", optimize=True)
        g = np.clip(0.5 + hgt / (2 * scale), 0, 1)
        Image.fromarray((g * 65535).astype("uint16")).save(OUT / f"{name}_h.png")

    def text(img, xy, s, size, fill, bold=True):
        try:
            f = ImageFont.truetype("arialbd.ttf" if bold else "arial.ttf", size)
        except OSError:
            f = ImageFont.load_default(size)
        img.text(xy, s, font=f, fill=fill, anchor="mm")

    # sRGB colours
    OL, OD, OLT, OY = (0.385, 0.345, 0.185), (0.318, 0.285, 0.155), (0.465, 0.410, 0.215), (0.540, 0.462, 0.232)

    def back_extra(e):
        U, V = e["U"], e["V"]
        a = np.abs(U)
        # gusset seams outside the centre panel
        for x0 in (0.0985,):
            s = np.exp(-((a - x0) / 0.0009) ** 2) * (V < 1.262)
            e["ink"] += 0.8 * s
            e["light"] += 0.5 * np.exp(-((a - x0 - 0.003) / 0.001) ** 2) * (V < 1.262)
            e["hgt"] -= 0.0012 * s
        # a webbing ladder across the lower centre panel
        for z0 in (1.118, 1.170):
            band = (np.abs(V - z0) < 0.0085) & (a < 0.078)
            soft = smooth(0.0085, 0.0075, np.abs(V - z0)) * smooth(0.078, 0.077, a)
            rib = 0.5 + 0.5 * np.sin(V * 2 * np.pi / 0.0021)
            e["col"][band] = np.array(OD) * 0.86
            e["hgt"] += soft * (0.0016 + 0.00025 * rib)
            e["ink"] += 0.7 * np.exp(-((np.abs(V - z0) - 0.0088) / 0.0009) ** 2) * (a < 0.079)
            for c in np.linspace(-0.078, 0.078, 7):
                t = np.exp(-((U - c) / 0.0011) ** 2) * band
                e["ink"] += 0.55 * t
                e["hgt"] -= 0.0009 * t
        # folds: hanging from the lid's edge and the strap points, gathering at the bottom corners
        F = 0
        for x0, z0, an, L, w, am in ((-0.07, 1.255, -80, .09, .006, .0030), (-0.03, 1.25, -96, .07, .005, .0022),
                                     (0.065, 1.255, -102, .10, .006, .0030), (0.02, 1.25, -84, .06, .005, .0018),
                                     (-0.11, 1.03, 38, .09, .007, .0030), (0.11, 1.03, 142, .09, .007, .0030),
                                     (-0.10, 1.22, -62, .08, .005, .0024), (0.10, 1.21, -118, .08, .005, .0024),
                                     (-0.105, 1.35, 12, .09, .006, .0022), (0.105, 1.345, 170, .08, .006, .0022),
                                     (-0.08, 1.275, 60, .06, .005, .0022), (0.08, 1.275, 118, .07, .005, .0024),
                                     (0.0, 1.02, 80, .05, .006, .0014)):
            F = F + fold(V, U, z0, x0, an, L, w, am)
        e["folds"] = F

    def side_extra(e):
        U, V = e["U"], e["V"]
        # the zip up the top panel
        zp = (V > 1.262) & (V < 1.388)
        tape = (np.abs(U - 0.006) < 0.0052) & zp
        e["col"][tape] = np.array(OD) * 0.62
        teeth = (np.abs(U - 0.006) < 0.0021) & zp
        bite = 0.5 + 0.5 * np.sign(np.sin(V * 2 * np.pi / 0.0024))
        e["hgt"] += teeth * (0.0008 + 0.0006 * bite)
        e["light"] += teeth * bite * 0.9
        e["ink"] += 0.8 * np.exp(-((np.abs(U - 0.006) - 0.0056) / 0.0007) ** 2) * zp
        # the pouch's gathered hem
        d = rrect(U, V, *S_POUCH[:5])
        hem = smooth(1.190, 1.192, V) * smooth(0.0, -0.001, d)
        e["col"] = e["col"] * (1 - hem[..., None]) + np.array(OD) * 0.8 * hem[..., None]
        e["hgt"] += hem * (0.0012 + 0.0009 * np.sin(U * 2 * np.pi / 0.0068))
        e["ink"] += hem * 0.35 * (0.5 - 0.5 * np.sin(U * 2 * np.pi / 0.0068))
        e["ink"] += 0.9 * np.exp(-((V - 1.190) / 0.0009) ** 2) * (d < 0)
        # the lighter tongue on it
        o = oval(U, V)
        m = smooth(0.0004, -0.0004, o)[..., None]
        e["col"] = e["col"] * (1 - m) + np.array(OY) * m
        e["ink"] += 0.85 * np.exp(-(o / 0.0009) ** 2)
        dash = np.mod(V + U * 0.7, 0.0046) < 0.003
        e["light"] += 0.8 * np.exp(-((o + 0.0042) / 0.0007) ** 2) * dash
        e["hgt"] += 0.0012 * smooth(0.0, -0.002, o)
        # the long seam where the side meets the back
        for u0 in (-0.069, 0.069):
            e["ink"] += 0.75 * np.exp(-((U - u0) / 0.0009) ** 2)
            e["light"] += 0.55 * np.exp(-((U - u0 - np.sign(u0) * 0.0032) / 0.0011) ** 2)
        F = 0
        for x0, z0, an, L, w, am in ((-0.05, 1.18, -70, .08, .005, .0028), (0.05, 1.18, -110, .08, .005, .0028),
                                     (-0.045, 1.04, 35, .06, .005, .0024), (0.05, 1.04, 140, .06, .005, .0024),
                                     (-0.04, 1.385, -50, .07, .005, .0022), (0.045, 1.375, -125, .07, .005, .0022),
                                     (-0.045, 1.27, 40, .05, .004, .0018), (0.0, 1.225, -88, .03, .005, .0014)):
            F = F + fold(V, U, z0, x0, an, L, w, am)
        e["folds"] = F

    rgb, hgt = cloth(PACK_X, [(CENTRE, OL, True), (LOW, OL, True), (LID, OD, True), (LID_TOP, tuple(
        0.90 * c for c in OD), True)], OLT, back_extra)
    im = Image.fromarray((rgb * 255).astype("uint8"))
    dr = ImageDraw.Draw(im)
    at = lambda x, z: ((x + PACK_X) * PX, (PACK_Z[1] - z) * PX)  # noqa: E731
    # the sewn patch and the small print
    cx, cz = at(0.0, 1.410)
    dr.rounded_rectangle((cx - 118, cz - 34, cx + 118, cz + 34), 12, fill=(58, 52, 26), outline=(168, 156, 104), width=4)
    text(dr, (cx, cz), "SHARD/LINE", 34, (206, 196, 146))
    text(dr, at(0.0, 1.318), "FIELD 40", 30, (184, 172, 120))
    save("pack_back", np.asarray(im, float) / 255, hgt)
    rgb, hgt = cloth(PACK_D, [(S_TOP, OLT, True), (S_POUCH, OL, True)], OY, side_extra)
    save("pack_side", rgb, hgt)

    # -------------------------------------------------------------------------------------------- body marks
    M = 2600  # px per metre
    DARK = (52, 34, 26)

    class View:
        """A whole-body view: u from u0 to u1, v from v0 to v1 (metres)."""

        def __init__(self, name, u0, u1, v0, v1, flip=False):
            self.name, self.b, self.flip = name, (u0, u1, v0, v1), flip
            self.arm = (0.0, 0.0)  # how far the arms' marks move out and up (the shoulders were widened later)
            size = (int((u1 - u0) * M), int((v1 - v0) * M))
            self.col = Image.new("RGBA", size, (*DARK, 0))
            self.h = Image.new("L", size, 128)
            self.c, self.g = ImageDraw.Draw(self.col), ImageDraw.Draw(self.h)

        def p(self, pts):
            du, dv = self.arm
            up = leg_z if self.b[2] == 0.0 else (lambda v: v)
            return [((u + np.copysign(du, u) - self.b[0]) * M, (self.b[3] - up(v) - dv) * M) for u, v in pts]

        def line(self, *pts, w=0.0013, a=235):
            q = self.p(pts)
            self.c.line(q, fill=(*DARK, a), width=max(2, round(w * M)), joint="curve")
            self.g.line(q, fill=40, width=max(2, round(w * M)), joint="curve")
            # a worn lighter lip beside the line
            off = [(x + 2.6, y + 2.6) for x, y in q]
            self.c.line(off, fill=(255, 246, 228, 120), width=2, joint="curve")

        def dot(self, u, v, r=0.0032):
            (x, y), R = self.p([(u, v)])[0], r * M
            self.c.ellipse((x - R, y - R, x + R, y + R), fill=(120, 100, 86, 255), outline=(*DARK, 255), width=2)
            self.c.line((x - R * .55, y - R * .35, x + R * .55, y + R * .35), fill=(*DARK, 255), width=2)
            self.g.ellipse((x - R, y - R, x + R, y + R), fill=80)

        def slot(self, u, v, hu, hv):
            (x0, y0), (x1, y1) = self.p([(u - hu, v + hv), (u + hu, v - hv)])
            r = min(x1 - x0, y1 - y0) / 2
            self.c.rounded_rectangle((x0, y0, x1, y1), r, fill=(*DARK, 255))
            self.g.rounded_rectangle((x0, y0, x1, y1), r, fill=10)

        def fill(self, pts, rgb, a=255):
            self.c.polygon(self.p(pts), fill=(*rgb, a))

        def write(self, u, v, s, h, rgb=DARK, rot=0):
            t = Image.new("L", (int(len(s) * h * M) + 20, int(h * M * 1.6)), 0)
            text(ImageDraw.Draw(t), (t.width / 2, t.height / 2), s, int(h * M * 1.25), 255)
            t = t.rotate(rot, expand=True)
            if self.flip:  # laid on mirrored: the letters are drawn mirrored
                t = t.transpose(Image.FLIP_LEFT_RIGHT)
            x, y = self.p([(u, v)])[0]
            self.col.paste(Image.new("RGBA", t.size, (*rgb, 255)), (int(x - t.width / 2), int(y - t.height / 2)), t)

        def save(self):
            a = np.asarray(self.col, float)
            n = noise(a.shape[:2], 26) * 0.6 + noise(a.shape[:2], 9) * 0.4
            # the marks wear away in places
            al = a[..., 3] * np.clip((0.80 - n) * 9, 0.12, 1)
            out = np.dstack([a[..., :3], al]).astype("uint8")
            Image.fromarray(out).save(OUT / f"{self.name}.png", optimize=True)
            self.h.save(OUT / f"{self.name}_h.png", optimize=True)

    OR = (226, 112, 30)
    # The side view (front, up): head, belly, thigh, calf, boot.
    for nm in ("marks_side", "marks_side_l"):
        s = View(nm, -0.26, 0.26, 0.0, 1.75, flip=nm.endswith("_l"))
        s.line((0.118, 1.700), (0.060, 1.678), (-0.020, 1.672), (-0.098, 1.650))
        s.line((0.060, 1.678), (0.052, 1.628))
        s.line((-0.020, 1.672), (-0.030, 1.620))
        s.line((0.135, 1.512), (0.092, 1.528), (0.080, 1.566))
        s.dot(0.100, 1.545); s.dot(-0.075, 1.634); s.dot(0.030, 1.655, .0026)
        s.slot(0.104, 1.560, 0.0022, 0.0075); s.slot(0.096, 1.560, 0.0022, 0.0075)
        s.write(-0.052, 1.660, "A1-04", 0.009)
        s.line((0.075, 0.905), (0.060, 0.800), (0.060, 0.640), (0.040, 0.600))
        s.line((-0.040, 0.86), (-0.034, 0.74), (-0.048, 0.70), (-0.046, 0.62))
        s.line((-0.034, 0.74), (0.000, 0.725), w=.001)
        s.dot(-0.052, 0.83); s.dot(-0.055, 0.66); s.dot(0.018, 0.592); s.dot(0.066, 0.60)
        s.write(-0.018, 0.655, "04", 0.026)
        s.write(-0.018, 0.628, "LIFT HERE", 0.0052)
        for i in range(4):
            x = -0.036 + i * 0.009
            s.fill([(x, 0.612), (x + .005, 0.612), (x + .009, 0.602), (x + .004, 0.602)], OR)
        s.line((0.050, 0.430), (0.030, 0.360), (0.036, 0.290), (0.020, 0.262))
        s.line((-0.048, 0.425), (-0.020, 0.392), (-0.012, 0.320), (-0.022, 0.290))
        s.line((-0.020, 0.392), (0.032, 0.372), w=.001)
        s.dot(-0.030, 0.345); s.dot(0.010, 0.300); s.dot(0.042, 0.395)
        s.slot(0.012, 0.342, 0.0024, 0.012); s.slot(0.004, 0.342, 0.0024, 0.012)
        s.write(0.004, 0.404, "R-7", 0.010)
        s.line((0.130, 0.090), (0.118, 0.060), (0.100, 0.040))
        s.line((-0.010, 0.128), (0.000, 0.085), (0.030, 0.070), (0.044, 0.045))
        s.dot(0.012, 0.100, .0028); s.dot(0.018, 0.058, .0024)
        s.save()
    # The back view (x to the robot's left, up). Legs, the tail plate, the shoulder blades, the back of the head.
    b = View("marks_back", -0.82, 0.82, 0.0, 1.75)
    for k in (1, -1):
        b.line((k * .020, 1.690), (k * .052, 1.660), (k * .058, 1.625))
        b.dot(k * .070, 1.640, .0026)
        b.line((k * .048, 0.80), (k * .052, 0.70), (k * .070, 0.675), (k * .108, 0.675))
        b.line((k * .070, 0.675), (k * .072, 0.59), w=.001)
        b.dot(k * .060, 0.755); b.dot(k * .102, 0.70); b.dot(k * .100, 0.61)
        b.slot(k * .088, 0.640, 0.011, 0.0022); b.slot(k * .088, 0.632, 0.011, 0.0022)
        b.line((k * .046, 0.40), (k * .060, 0.37), (k * .092, 0.37), (k * .104, 0.40))
        b.dot(k * .055, 0.345); b.dot(k * .096, 0.345)
        b.slot(k * .076, 0.348, 0.009, 0.0020)
        b.line((k * .058, 0.23), (k * .058, 0.17), w=.001); b.dot(k * .074, 0.215, .0026); b.dot(k * .074, 0.16, .0026)
        b.line((k * .022, 0.955), (k * .030, 0.915), (k * .024, 0.875))
        b.dot(k * .042, 0.945, .0026)
        b.line((k * .100, 1.36), (k * .088, 1.26), (k * .070, 1.20), (k * .066, 1.15))
        b.dot(k * .095, 1.235); b.dot(k * .060, 1.16)
        b.dot(k * .070, 1.035, .003); b.line((k * .055, 1.05), (k * .055, 1.0), w=.001)
    b.write(0.0, 0.930, "LS-04", 0.0085)
    b.write(0.0, 1.668, "04", 0.014)
    b.save()
    # The front view.
    f = View("marks_front", -0.82, 0.82, 0.0, 1.75)
    for k in (1, -1):
        f.line((k * .118, 1.345), (k * .082, 1.318), (k * .040, 1.325), (k * .010, 1.345))
        f.line((k * .100, 1.222), (k * .064, 1.202), (k * .058, 1.150))
        f.dot(k * .100, 1.300); f.dot(k * .022, 1.240); f.dot(k * .080, 1.185, .0028)
        for i in range(3):
            f.slot(k * .034, 1.192 - i * .0075, 0.012, 0.0018)
        f.line((k * .070, 1.052), (k * .062, 1.02), (k * .062, 0.992))
        f.dot(k * .080, 1.03, .0028)
        f.line((k * .044, 0.955), (k * .034, 0.90), (k * .012, 0.862))
        f.dot(k * .044, 0.94, .0026)
        f.line((k * .060, 0.845), (k * .068, 0.75), (k * .060, 0.64), (k * .046, 0.60))
        f.line((k * .068, 0.75), (k * .112, 0.735), w=.001)
        f.dot(k * .078, 0.80); f.dot(k * .096, 0.61); f.dot(k * .062, 0.61)
        f.line((k * .046, 0.42), (k * .062, 0.385), (k * .092, 0.385), (k * .108, 0.42))
        f.line((k * .062, 0.385), (k * .066, 0.27), (k * .054, 0.24))
        f.dot(k * .078, 0.35); f.dot(k * .090, 0.27); f.dot(k * .072, 0.18, .0026)
        f.slot(k * .084, 0.325, 0.0022, 0.012)
        # the chin and the cheeks
        f.line((k * .022, 1.520), (k * .030, 1.505), (k * .026, 1.488))
        f.dot(k * .046, 1.517, .0024)
        # T-pose arms: the front of the plates
        f.arm = (0.015, 0.020)
        f.line((k * .255, 1.330), (k * .300, 1.318), (k * .345, 1.325))
        f.dot(k * .325, 1.300, .0028)
        f.line((k * .440, 1.318), (k * .490, 1.296), (k * .575, 1.300))
        f.dot(k * .470, 1.280, .0028); f.slot(k * .53, 1.283, 0.010, 0.0018)
        f.arm = (0.0, 0.0)
    f.write(0.080, 1.247, "A1", 0.013)
    f.write(-0.078, 1.249, "UNIT 04", 0.0065)
    f.fill([(-0.098, 1.240), (-0.058, 1.240), (-0.058, 1.237), (-0.098, 1.237)], OR)
    f.save()
    # The top view (x to the robot's left, front): the outside of the T-pose arms, the cap.
    t = View("marks_top", -0.82, 0.82, -0.26, 0.26)
    t.arm = (0.015, 0.0)
    for k in (1, -1):
        t.line((k * .140, 0.052), (k * .165, 0.028), (k * .232, 0.024), (k * .252, 0.044))
        t.line((k * .165, 0.028), (k * .160, -0.040), w=.001)
        t.dot(k * .222, 0.034, .0028); t.dot(k * .222, -0.046, .0028); t.dot(k * .150, -0.050, .0028)
        t.line((k * .268, 0.012), (k * .300, 0.000), (k * .336, 0.004), (k * .350, 0.016))
        t.dot(k * .345, -0.032, .0026)
        t.line((k * .430, 0.022), (k * .462, 0.002), (k * .540, 0.000), (k * .580, 0.012))
        t.line((k * .462, 0.002), (k * .456, -0.036), w=.001)
        t.dot(k * .470, 0.022, .003); t.dot(k * .575, -0.012, .0026); t.dot(k * .54, 0.016, .0026)
        for i in range(3):
            t.slot(k * (.492 + i * .009), -0.022, 0.0020, 0.008)
        t.write(k * .205, -0.010, "04", 0.022, OR, rot=90 * k)
        t.write(k * .520, 0.010, "GRIP", 0.0055, rot=90 * k)
        for i in range(3):
            x = .300 + i * .010
            t.fill([(k * x, -0.012), (k * (x + .005), -0.012), (k * (x + .005), -0.030), (k * x, -0.030)], OR)
    t.save()
    print("wrote", sorted(p.name for p in OUT.glob("*.png")))


if __name__ == "__main__":
    main()
