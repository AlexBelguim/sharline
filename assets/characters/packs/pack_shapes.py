"""The packs that plug into the port every frame has on its back (`../robots/frame_kin.py` `port`): the field backpack, the
medium and the large data module (the user's pick from art/briefs/player_robots/_P_packs.jpg: numbers 1, 2 and 3).

Drawn where they hang on a frame at rest. `P` starts at the middle of the port's face; its axes are out of the back, x, up.
"""
import math

import bmesh
from mathutils import Vector

import frame_a1 as A
from frame_a1 import cable, cut, keep, oct_, se, skin, webbing
from robot_lib import Frame, X, Y, Z, bolt, box, cyl, prism, rod, sphere, tube

P = Frame(Vector((0.0, 0.090, 1.285)), Y, X, Z)
B = "pack"


class Kit:
    """The kit with everything on the one bone."""

    def __init__(self, k):
        self.k = k

    def add(self, shape, zone, far=True):
        return self.k.add(shape, B, zone, lod1=far, mirror=False)

    def sym(self, shape, zone, far=True):
        self.k.add_sym(shape, B, zone, lod1=far)


def at(o, x, z, a0=Y, a1=X, a2=Z):
    return Frame(P.p(o, x, z), a0, a1, a2)


def b_(o, x, z, ho, hx, hz, ch=0.0, bevel=0.0015):
    return box(P, (o, x, z), (ho, hx, hz), ch=ch, bevel=bevel)


def slab(o0, o1, hx, z0, z1, c, bevel=0.004, segs=2):
    """A plate facing out of the back with cut corners."""
    return prism(P, oct_(-hx, hx, z0, z1, c), o0, o1, bevel=bevel, segs=segs)


def screw(k, o, x, z, r=0.0042, n=None, zone="steel"):
    k.add(bolt(P.p(o, x, z), n or Y, r=r, h=0.0022, n=6), zone, far=False)


def mount(k):
    """The half of the twist lock the pack brings: a collar over the port's ring, its lever and the plate behind it."""
    k.add(tube(at(0, 0, 0), 0.0065, 0.034, 0.070, 0.050, 40).bevel(0.0014, 1, 40.0), "steel")
    k.add(tube(at(0, 0, 0), 0.012, 0.020, 0.0735, 0.066, 40), "graphite", far=False)
    for i in range(12):
        t = math.radians(30 * i + 15)
        k.add(box(Frame(P.p(0.027, 0.0705 * math.cos(t), 0.0705 * math.sin(t)), Y, X * math.cos(t) + Z * math.sin(t),
                        Z * math.cos(t) - X * math.sin(t)), (0, 0, 0), (0.0045, 0.0022, 0.0070), bevel=0.0008), "gunmetal", far=False)
    k.add(b_(0.020, 0.086, -0.012, 0.0045, 0.018, 0.0075, bevel=0.0016), "orange")


def handle(k, o, z, hx, rise, r=0.0075, grip="graphite"):
    """A bent steel carry handle with a grip, standing on two feet."""
    pts = [P.p(o, -hx, z - 0.006), P.p(o, -hx, z + rise * 0.55), P.p(o, -hx + 0.012, z + rise * 0.93), P.p(o, -hx + 0.030, z + rise),
           P.p(o, hx - 0.030, z + rise), P.p(o, hx - 0.012, z + rise * 0.93), P.p(o, hx, z + rise * 0.55), P.p(o, hx, z - 0.006)]
    ck = _Cable(k)
    cable(ck, pts, r, B, "gunmetal", lod1=True, n=12, steps=4)
    k.add(rod(P.p(o, -hx + 0.032, z + rise), P.p(o, hx - 0.032, z + rise), r * 1.45, 14, bevel=0.0016), grip)
    for i in range(7):
        x = (hx - 0.040) * (i / 3 - 1)
        k.add(tube(Frame(P.p(o, x, z + rise), X, Y, Z), -0.0012, 0.0012, r * 1.60, r * 1.2, 14), "gunmetal", far=False)
    for sx in (1, -1):
        k.add(b_(o, sx * hx, z + 0.002, 0.0135, 0.0145, 0.0060, ch=0.003, bevel=0.0014), "gunmetal")
        for do in (0.009, -0.009):
            k.add(bolt(P.p(o + do, sx * hx + sx * 0.0105, z + 0.0075), Z, r=0.0030, h=0.0018, n=6), "steel", far=False)


class _Cable:
    def __init__(self, k):
        self.k = k

    def add(self, shape, bone, zone, lod1, mirror):
        return self.k.add(shape, zone, lod1)


def clasp(k, o, x, z, up=1, zone="gunmetal"):
    """A toggle latch over a lid's joint: the plate, the wire bail and the hook."""
    k.add(b_(o + 0.003, x, z - up * 0.017, 0.0035, 0.0165, 0.0120, ch=0.003, bevel=0.0012), zone)
    k.add(b_(o + 0.0078, x, z - up * 0.015, 0.0022, 0.0115, 0.0085, ch=0.002, bevel=0.0010), "steel", far=False)
    k.add(b_(o + 0.0035, x, z + up * 0.018, 0.0040, 0.0165, 0.0055, bevel=0.0012), zone)
    for sx in (1, -1):
        k.add(rod(P.p(o + 0.0072, x + sx * 0.0135, z - up * 0.014), P.p(o + 0.0072, x + sx * 0.0135, z + up * 0.021), 0.0021, 8), "steel", far=False)
    k.add(rod(P.p(o + 0.0072, x - 0.0145, z + up * 0.021), P.p(o + 0.0072, x + 0.0145, z + up * 0.021), 0.0021, 8), "steel", far=False)


def lever(k, o, x, z):
    """A big orange release lever, hinged at its top."""
    k.add(b_(o + 0.0035, x, z + 0.004, 0.0040, 0.0235, 0.0300, ch=0.004, bevel=0.0014), "gunmetal")
    F = at(o + 0.0125, x, z, Y, X, Z).tilt(1, -9)
    k.add(box(F, (0.0, 0.0, -0.004), (0.0048, 0.0165, 0.0290), ch=0.004, bevel=0.0018), "orange")
    for i in range(3):
        k.add(box(F, (0.0056, 0.0, -0.018 + 0.0062 * i), (0.0014, 0.0120, 0.0016), bevel=0.0006), "orange", far=False)
    k.add(rod(P.p(o + 0.0125, x - 0.0215, z + 0.027), P.p(o + 0.0125, x + 0.0215, z + 0.027), 0.0042, 12), "steel")


# ================================================================================================ the data modules
def medium(k):
    """A square steel box in two halves with bare caps, cooling slats down both sides and four memory cells behind glass."""
    mount(k)
    z0, z1, hx, o0, o1 = -0.222, 0.142, 0.128, 0.032, 0.158
    body = slab(o0, o1, hx, z0 + 0.03, z1 - 0.02, 0.010, bevel=0.0035)
    wx, wz0, wz1 = 0.0420, -0.122, 0.062
    body = cut(body, prism(P, oct_(-wx, wx, wz0, wz1, 0.012), o1 - 0.044, o1 + 0.05))
    for sx in (1, -1):
        body = cut(body, b_(0.095, sx * (hx + 0.004), -0.045, 0.046, 0.016, 0.092, ch=0.006, bevel=0.0))
    k.add(body, "case")
    # The slats in the pockets.
    for sx in (1, -1):
        k.add(b_(0.095, sx * (hx - 0.0145), -0.045, 0.0455, 0.003, 0.0915), "graphite")
        for i in range(12):
            F = at(0.095, sx * (hx - 0.0065), -0.045 - 0.0825 + 0.015 * i, Y, X, Z).tilt(0, sx * 28)
            k.add(box(F, (0, 0, 0), (0.0445, 0.0075, 0.0017), bevel=0.0006), "gunmetal")
    # The caps: thicker, bare, with cut corners; the joint is a dark gap.
    for a, b, lid in ((z1 - 0.045, z1, 1), (z0, z0 + 0.058, -1)):
        hz, zc = (b - a) / 2, (a + b) / 2
        S = Frame(P.p(0.095, 0, zc), Z, X, Y)
        out = [(-0.139, -0.069), (0.139, -0.069), (0.139, 0.048), (0.116, 0.071), (-0.116, 0.071), (-0.139, 0.048)]
        cap = prism(S, out, -hz, hz, bevel=0.0050)
        k.add(cap, "gunmetal")
        k.add(b_(0.095, 0, a - 0.002 if lid > 0 else b + 0.002, 0.0600, hx - 0.004, 0.0030), "graphite", far=False)
        for sx in (1, -1):  # ribs over the corners
            for d in (0.0, 0.016):
                k.add(box(at(0.1555, sx * (0.1275 - d * 0.75), zc, (Y + X * sx).normalized(), (X - Y * sx).normalized(), Z), (0.0045 + d * 0.32, 0, 0),
                          (0.0035, 0.0036, hz * 0.80), bevel=0.0012), "graphite", far=False)
            clasp(k, o1 + 0.008, sx * 0.086, a - 0.002 if lid > 0 else b + 0.002, up=lid)
            clasp_side(k, sx, 0.139, 0.060, a - 0.002 if lid > 0 else b + 0.002, lid)
    # The window: a rim with bolts, the well, the cells on their rail, a light pipe and the glass.
    rim = cut(prism(P, oct_(-wx - 0.012, wx + 0.012, wz0 - 0.012, wz1 + 0.012, 0.016), o1 - 0.004, o1 + 0.0075, bevel=0.0022),
              prism(P, oct_(-wx + 0.002, wx - 0.002, wz0 + 0.002, wz1 - 0.002, 0.011), o1 - 0.05, o1 + 0.05))
    k.add(rim, "gunmetal")
    k.add(prism(P, oct_(-wx - 0.004, wx + 0.004, wz0 - 0.004, wz1 + 0.004, 0.012), o1 - 0.050, o1 - 0.040), "graphite")
    for x, z in ((-wx - 0.005, wz0 + 0.02), (wx + 0.005, wz0 + 0.02), (-wx - 0.005, wz1 - 0.02), (wx + 0.005, wz1 - 0.02), (0, wz0 - 0.0055), (0, wz1 + 0.0055)):
        screw(k, o1 + 0.0072, x, z, r=0.0034)
    for i in range(4):
        z = wz0 + 0.025 + 0.0445 * i
        k.add(b_(o1 - 0.022, -0.008, z, 0.0125, 0.0250, 0.0145, ch=0.004, bevel=0.0026), "cell")
        for sx in (-1, 1):
            k.add(b_(o1 - 0.022, -0.008 + sx * 0.0225, z, 0.0142, 0.0045, 0.0165, ch=0.003, bevel=0.0012), "graphite", far=False)
        k.add(b_(o1 - 0.024, -0.008, z + 0.0222, 0.014, 0.0290, 0.0022), "gunmetal", far=False)
    k.add(rod(P.p(o1 - 0.018, 0.030, wz0 + 0.010), P.p(o1 - 0.018, 0.030, wz1 - 0.010), 0.0034, 10), "cell")
    for z in (wz0 + 0.03, -0.03, wz1 - 0.03):
        k.add(tube(Frame(P.p(o1 - 0.018, 0.030, z), Z, X, Y), -0.004, 0.004, 0.0062, 0.003, 12), "gunmetal", far=False)
    # The brass lock on the foot, and hoses from the slats to the mount.
    k.add(cyl(at(o1 + 0.0065, 0, z0 + 0.030), 0.0, 0.0050, 0.0190, 24, bevel=0.0014), "gunmetal")
    k.add(cyl(at(o1 + 0.0065, 0, z0 + 0.030), 0.0, 0.0100, 0.0135, 24, bevel=0.0016), "brass")
    k.add(b_(o1 + 0.0165, 0, z0 + 0.029, 0.0006, 0.0018, 0.0055, bevel=0.0), "graphite", far=False)
    for sx in (1, -1):
        for x, z in ((0.110, z1 - 0.066), (0.110, z0 + 0.082), (0.066, z1 - 0.062), (0.066, z0 + 0.078)):
            screw(k, o1 - 0.0005, sx * x, z, r=0.0036)
        cable(_Cable(k), [P.p(0.034, sx * 0.112, 0.060), P.p(0.024, sx * 0.108, 0.030), P.p(0.022, sx * 0.090, 0.016), P.p(0.022, sx * 0.070, 0.022)],
              0.0055, B, "graphite", n=10)
    # A ribbed badge over the window (raised bars) and the carry handle.
    k.add(b_(o1 + 0.001, 0, 0.0855, 0.0022, 0.030, 0.0050, bevel=0.0010), "orange", far=False)
    handle(k, 0.095, z1, 0.062, 0.046)


def clasp_side(k, sx, x, o, z, up):
    """A strap hinge on a side, over the joint."""
    for d in (-1, 1):
        k.add(b_(o, sx * (x - 0.004), z + d * up * 0.016, 0.0135, 0.0040, 0.0100, ch=0.002, bevel=0.0012), "gunmetal", far=False)
    k.add(rod(P.p(o - 0.014, sx * (x + 0.0005), z), P.p(o + 0.014, sx * (x + 0.0005), z), 0.0048, 10), "steel", far=False)


def large(k):
    """A tall round-cornered case with ribs, two columns of ribbed memory drums behind a cage and two orange levers."""
    mount(k)
    z0, z1, hx, o0, o1 = -0.335, 0.150, 0.146, 0.032, 0.172
    zc, hz = (z0 + z1) / 2, (z1 - z0) / 2

    def shell(hx, o0, o1, z0, z1, r, n=5, bevel=0.012):
        pts = []
        for cx, cz, a0 in ((hx - r, z1 - r, 0), (-hx + r, z1 - r, 90), (-hx + r, z0 + r, 180), (hx - r, z0 + r, 270)):
            for i in range(n + 1):
                t = math.radians(a0 + 90 * i / n)
                pts.append((cx + r * math.cos(t), cz + r * math.sin(t)))
        return prism(P, pts, o0, o1, bevel=bevel, segs=3, angle=45.0)

    wx, wz0, wz1 = 0.094, -0.212, 0.096
    body = shell(hx, o0, o1, z0, z1, 0.045)
    body = cut(body, prism(P, oct_(-wx, wx, wz0, wz1, 0.022), o1 - 0.078, o1 + 0.05))
    for sx in (1, -1):  # a grip pocket in each side
        body = cut(body, b_(0.102, sx * (hx + 0.002), -0.030, 0.030, 0.014, 0.064, ch=0.010, bevel=0.0))
    k.add(body, "case")
    # The joint round the middle of the depth, and the ribs that wrap the top and the foot.
    k.add(cut(shell(hx + 0.0045, 0.094, 0.108, z0 - 0.0045, z1 + 0.0045, 0.0475, bevel=0.0030),
              shell(hx - 0.010, 0.0, 0.3, z0 + 0.010, z1 - 0.010, 0.036, bevel=0.0)), "gunmetal")
    for x in (-0.092, 0.0, 0.092):
        for zz, s in ((z1, 1), (z0, -1)):
            if x == 0.0 and s > 0:
                continue
            rib = prism(Frame(P.p(0, x, zz), X, Y, Z), [(0.040, -0.010 * s), (0.040, 0.013 * s), (0.168, 0.013 * s), (0.185, -0.008 * s), (0.185, -0.040 * s),
                                                       (0.165, -0.040 * s), (0.160, -0.010 * s)][::s], -0.0120, 0.0120, bevel=0.0030)
            k.add(rib, "case")
            screw(k, o1 + 0.0128, x, zz - s * 0.030, r=0.0038)
    # The lower steel band the levers sit on.
    k.add(cut(slab(0.040, o1 + 0.0070, hx + 0.0075, -0.258, -0.222, 0.004, bevel=0.0030), slab(0.0, o1 - 0.004, hx - 0.006, -0.3, -0.2, 0.002, bevel=0.0)), "gunmetal")
    for sx in (1, -1):
        lever(k, o1 + 0.0065, sx * 0.058, -0.247)
        for x in (0.020, 0.102, 0.130):
            screw(k, o1 + 0.0066, sx * x, -0.240, r=0.0036)
        k.add(b_(0.105, sx * (hx + 0.0085), -0.240, 0.020, 0.0030, 0.0110, ch=0.003, bevel=0.0012), "graphite", far=False)
    # The window's rim, the well and the drums: a dark core, ribs, and the lit bands between them.
    rim = cut(prism(P, oct_(-wx - 0.013, wx + 0.013, wz0 - 0.008, wz1 + 0.013, 0.027), o1 - 0.006, o1 + 0.0085, bevel=0.0026),
              prism(P, oct_(-wx + 0.002, wx - 0.002, wz0 + 0.002, wz1 - 0.002, 0.021), o1 - 0.05, o1 + 0.05))
    k.add(rim, "gunmetal")
    k.add(prism(P, oct_(-wx - 0.004, wx + 0.004, wz0 - 0.004, wz1 + 0.004, 0.022), o1 - 0.086, o1 - 0.075), "graphite")
    od = o1 - 0.040
    for x in (-0.045, 0.045):
        for za in (wz0 + 0.012, -0.050):
            F = Frame(P.p(od, x, za), Z, X, Y)
            k.add(cyl(F, 0.0, 0.134, 0.0265, 24), "graphite")
            for i in range(5):
                k.add(cyl(F, 0.0150 + 0.0220 * i, 0.0300 + 0.0220 * i, 0.0302, 28, bevel=0.0020), "cell")
            for i in range(6):
                k.add(cyl(F, 0.0085 + 0.0220 * i, 0.0140 + 0.0220 * i, 0.0335, 28, bevel=0.0012), "gunmetal")
            for a, b in ((-0.004, 0.0085), (0.1255, 0.138)):
                k.add(cyl(F, a, b, 0.0290, 20, bevel=0.0020), "gunmetal", far=False)
    for z in (wz0 + 0.072, -0.058, 0.022):
        w = 0.0060 if z == -0.058 else 0.0038
        k.add(b_(o1 + 0.002, 0, z, 0.0048, wx + 0.003, w, bevel=0.0014), "gunmetal")
    for x in (-0.045, 0.0, 0.045):
        k.add(b_(o1 + 0.002, x, (wz0 + wz1) / 2, 0.0042, 0.0062 if x == 0.0 else 0.0032, (wz1 - wz0) / 2 + 0.003, bevel=0.0014), "gunmetal")
    for sx in (1, -1):
        for z in (wz0 + 0.030, -0.058, wz1 - 0.026):
            screw(k, o1 + 0.0082, sx * (wx + 0.0062), z, r=0.0036)
        # The side grips.
        k.add(rod(P.p(0.102, sx * (hx - 0.0005), -0.030 - 0.052), P.p(0.102, sx * (hx - 0.0005), -0.030 + 0.052), 0.0072, 12), "gunmetal")
        k.add(rod(P.p(0.102, sx * (hx - 0.0005), -0.030 - 0.030), P.p(0.102, sx * (hx - 0.0005), -0.030 + 0.030), 0.0100, 14, bevel=0.0014), "graphite")
        k.add(b_(0.102, sx * (hx - 0.0095), -0.030, 0.0295, 0.0020, 0.0630), "graphite", far=False)
        for z in (0.075, -0.155):
            k.add(b_(0.128, sx * (hx + 0.001), z, 0.0150, 0.0022, 0.020, ch=0.004, bevel=0.0010), "gunmetal", far=False)
            k.add(bolt(P.p(0.128, sx * (hx + 0.0032), z), X * sx, r=0.0040, h=0.0020, n=6), "steel", far=False)
    handle(k, 0.102, z1 + 0.003, 0.058, 0.044)


# ================================================================================================ the field backpack
def pillow(o0, o1, hx, z0, z1, p=4.6, puff=0.0, rows=12, n=44, x=0.0, seed=0.0, crown=0.86):
    """A filled cloth bag: superellipse sections up its height, fuller in the middle, its walls never quite even."""
    oc, ho = (o0 + o1) / 2, (o1 - o0) / 2
    bm = bmesh.new()
    rings = []
    ts = [0.0, 0.018, 0.05, 0.1] + [0.1 + 0.8 * i / rows for i in range(1, rows)] + [0.9, 0.95, 0.982, 1.0]
    for t in ts:
        e = min(t, 1 - t) / 0.1
        k = crown + (1 - crown) * math.sqrt(max(0.0, 1 - (1 - min(1.0, e)) ** 2))
        g = puff * math.sin(math.pi * t) ** 0.6
        z = z0 + (z1 - z0) * t
        ring = []
        for u, v in se(hx * k + g, ho * k + g, n, p):
            w = 0.0016 * math.sin(41 * u + 29 * z + seed) + 0.0013 * math.sin(67 * z - 31 * v + 2 * seed)
            s = 1 + w / max(0.02, math.hypot(u, v)) * 2
            ring.append(bm.verts.new(P.p(max(oc + v * s, o0 - 0.002), x + u * s, z)))
        rings.append(ring)
    return skin(bm, rings)


def buckle(k, c, w=0.0145, h=0.0105, zone="orange"):
    F = Frame(Vector(c), Y, X, Z)
    fr = cut(box(F, (0, 0, 0), (0.0022, w, h), bevel=0.0012), box(F, (0, 0, 0), (0.02, w - 0.0034, h - 0.0034)))
    k.add(fr, zone)
    k.add(rod(F.p(0.0012, 0, -h + 0.002), F.p(0.0022, 0, h - 0.001), 0.0012, 6), zone, far=False)


def seam(k, pts, zone="web_dk"):
    k.add(webbing(pts, 0.0035, 0.0022, side=Y), zone, far=False)


def field(k):
    """A canvas pack strapped into a steel tube frame with corner guards, a bedroll clamped on top."""
    mount(k)
    z0, z1, hx, o0, o1 = -0.235, 0.118, 0.146, 0.040, 0.156
    r = 0.0072
    # The frame: two hoops, one against the back and one outside, joined at the corners.
    for o in (o0, o1):
        for sx in (1, -1):
            k.add(rod(P.p(o, sx * hx, z0), P.p(o, sx * hx, z1), r, 12), "gunmetal")
        for z in (z0, z1):
            k.add(rod(P.p(o, -hx, z), P.p(o, hx, z), r, 12), "gunmetal")
    for sx in (1, -1):
        for z in (z0, z1):
            k.add(rod(P.p(o0, sx * hx, z), P.p(o1, sx * hx, z), r, 12), "gunmetal")
            for o, s in ((o0, -1), (o1, 1)):
                k.add(b_(o, sx * hx, z, 0.0125, 0.0125, 0.0165, ch=0.004, bevel=0.0024), "gunmetal")
                k.add(bolt(P.p(o + s * 0.0125, sx * hx, z), Y * s, r=0.0044, h=0.0022, n=6), "steel", far=False)
                k.add(bolt(P.p(o, sx * (hx + 0.0125), z), X * sx, r=0.0044, h=0.0022, n=6), "steel", far=False)
    k.add(slab(0.028, 0.038, 0.118, z0 + 0.02, z1 - 0.02, 0.020, bevel=0.0025), "graphite")
    for z in (-0.150, 0.075):
        k.add(b_(o0, 0, z, 0.0045, hx, 0.0120, bevel=0.0014), "gunmetal", far=False)
    # The bag, its lid, the front pocket with its own flap, and a pouch on each side outside the frame.
    k.add(pillow(0.036, 0.166, 0.128, z0 + 0.010, z1 - 0.004, puff=0.006, seed=0.4), "cloth")
    lid = keep(pillow(0.034, 0.180, 0.136, -0.040, z1 + 0.012, puff=0.005, seed=1.9), prism(Frame(P.p(), X, Y, Z), [
        (0.0, 0.070), (0.110, 0.070), (0.128, -0.026), (0.3, -0.026), (0.3, 0.3), (0.0, 0.3)], -0.3, 0.3))
    k.add(lid.bevel(0.0025, 1, 50.0), "cloth")
    k.add(pillow(0.120, 0.200, 0.098, z0 + 0.018, -0.070, puff=0.004, p=4.0, seed=3.1, rows=8), "cloth")
    flap = keep(pillow(0.118, 0.207, 0.102, -0.130, -0.062, puff=0.002, p=4.0, seed=2.2, rows=8), slab(0.150, 0.3, 0.2, -0.122, 0.0, 0.0, bevel=0.0))
    k.add(flap.bevel(0.0020, 1, 50.0), "cloth")
    for sx in (1, -1):
        k.add(pillow(0.058, 0.146, 0.026, z0 + 0.026, -0.070, puff=0.004, p=3.6, x=sx * 0.170, seed=4 + sx, rows=8, n=32), "cloth")
        fl = keep(pillow(0.055, 0.149, 0.029, -0.125, -0.062, puff=0.002, p=3.6, x=sx * 0.170, seed=6 + sx, rows=8, n=32),
                  prism(Frame(P.p(), X, Y, Z), [(0.0, -0.112), (0.3, -0.112), (0.3, 0.0), (0.0, 0.0)], -0.3, 0.3))
        k.add(fl.bevel(0.0018, 1, 50.0), "cloth")
        s = sx * 0.2045
        k.add(webbing([P.p(0.102, sx * 0.176, -0.0635), P.p(0.102, s - sx * 0.002, -0.074), P.p(0.102, s + sx * 0.0015, -0.112), P.p(0.102, s + sx * 0.001, -0.150)],
                      0.0085, 0.0032, side=Y), "strap")
        k.add(box(Frame(P.p(0.102, s + sx * 0.003, -0.128), X * sx, Y, Z), (0, 0, 0), (0.0030, 0.0125, 0.0105), ch=0.002, bevel=0.0012), "orange")
        for z in (-0.020, 0.060):  # lash straps that hold the bag to the frame's posts
            k.add(tube(Frame(P.p(o1, sx * hx, z), Z, X, Y), -0.0085, 0.0085, r + 0.0036, r + 0.0002, 16), "strap", far=False)
            k.add(b_(o1 + 0.004, sx * (hx - 0.020), z, 0.0030, 0.0150, 0.0080, bevel=0.0010), "strap", far=False)
    # Two leather straps over the lid and the pocket, with their buckles and loose tongues.
    for x in (0.062, -0.062):
        top = [P.p(o, x, z) for o, z in ((0.130, z1 + 0.0240), (0.152, z1 + 0.0160), (0.168, z1 + 0.0040), (0.177, z1 - 0.014), (0.183, 0.070),
                                         (0.1855, 0.030), (0.1855, -0.010), (0.1810, -0.036))]
        k.add(webbing([Vector(p) for p in A.spline(top, 3)], 0.0105, 0.0034).bevel(0.0008, 1, 40.0), "strap")
        buckle(k, P.p(0.1875, x, 0.004))
        k.add(webbing([P.p(0.1885, x, 0.016), P.p(0.1900, x, -0.018), P.p(0.1865, x + 0.002, -0.050), P.p(0.1900, x + 0.003, -0.062)], 0.0092, 0.0030)
              .bevel(0.0008, 1, 40.0), "strap")
        low = [P.p(o, x, z) for o, z in ((0.176, -0.0560), (0.200, -0.066), (0.2125, -0.092), (0.2135, -0.120), (0.2085, -0.160), (0.2065, -0.200))]
        k.add(webbing([Vector(p) for p in A.spline(low, 3)], 0.0100, 0.0034).bevel(0.0008, 1, 40.0), "strap")
        buckle(k, P.p(0.2165, x, -0.128))
        k.add(webbing([P.p(0.2170, x, -0.118), P.p(0.2180, x, -0.150), P.p(0.2140, x - 0.003, -0.186), P.p(0.2170, x - 0.004, -0.222)], 0.0088, 0.0030)
              .bevel(0.0008, 1, 40.0), "strap")
        for i in range(3):
            k.add(bolt(P.p(0.1900 - 0.0010 * i, x, -0.026 - 0.010 * i), Y, r=0.0014, h=0.0006, n=6), "graphite", far=False)
            k.add(bolt(P.p(0.2168 - 0.0008 * i, x - 0.002, -0.160 - 0.012 * i), Y, r=0.0014, h=0.0006, n=6), "graphite", far=False)
    bedroll(k, 0.118, z1 + 0.073)


def bedroll(k, o, z, r=0.052, hx=0.148):
    """A rolled blanket: a spiral of cloth, clamped to the frame by two straps with orange latches."""
    F = Frame(P.p(o, 0, z), X, Y, Z)
    turns, n = 3.6, 96
    outer, inner = [], []
    for i in range(n + 1):
        t = i / n
        a = 2 * math.pi * turns * t + 0.9
        q = 0.010 + (r - 0.010) * t
        outer.append((q * math.cos(a), q * math.sin(a)))
        inner.append(((q - 0.0080) * math.cos(a), (q - 0.0080) * math.sin(a)))
    bm = bmesh.new()
    rings = []
    for c, s in ((-hx, 0.93), (-hx + 0.006, 1.0), (-hx * 0.45, 1.012), (0.0, 0.992), (hx * 0.5, 1.012), (hx - 0.006, 1.0), (hx, 0.93)):
        rings.append([bm.verts.new(F.p(c, u * s, v * s)) for u, v in outer + inner[::-1]])
    k.add(skin(bm, rings), "roll")
    k.add(cyl(F, -hx + 0.012, hx - 0.012, r - 0.006, 28), "roll_dk")
    for sx in (1, -1):
        G = Frame(P.p(o, sx * 0.066, z), X, Y, Z)
        k.add(tube(G, -0.0105, 0.0105, r + 0.0048, r + 0.0010, 40), "strap")
        k.add(b_(o, sx * 0.066, z - r - 0.0085, 0.024, 0.0150, 0.0060, ch=0.002, bevel=0.0014), "gunmetal")
        t = math.radians(-28)
        L = Frame(G.p(0, (r + 0.0085) * math.cos(t), (r + 0.0085) * math.sin(t)), Y * math.cos(t) + Z * math.sin(t), X, Z * math.cos(t) - Y * math.sin(t))
        k.add(box(L, (0, 0, 0), (0.0045, 0.0150, 0.0170), ch=0.003, bevel=0.0016), "orange")
        k.add(box(L, (0.0052, 0, -0.004), (0.0016, 0.0095, 0.0085), bevel=0.0008), "orange", far=False)
        k.add(rod(L.p(0.0030, -0.0165, 0.0165), L.p(0.0030, 0.0165, 0.0165), 0.0028, 8), "steel", far=False)
    k.add(webbing([Vector(p) for p in A.spline([P.p(o, -0.050, z + r + 0.003), P.p(o, -0.036, z + r + 0.017), P.p(o, 0.0, z + r + 0.024), P.p(o, 0.036, z + r + 0.017),
                                                P.p(o, 0.050, z + r + 0.003)], 4)], 0.0095, 0.0046, side=Y).bevel(0.0010, 1, 40.0), "strap")


PACKS = {"field": field, "module_m": medium, "module_l": large}
