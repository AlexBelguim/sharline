"""The HOUND's shape: a heavy four-legged hunter built like port machinery (a blackened steel hull with welded straps, thick
rams, a winch and a chain, crane-yellow paint on the outer plates only), DIRECTION_LOG 85.

Every piece is drawn about its own pivot (as the game poses it) in the robots' axes: front = -Y, z up, and the left leg
(+X); the game mirrors it for the right one. `build(k)` adds the shells to a `robot_lib.Kit`, each piece being a "bone"
at its place in the bake layout. Zone `sensor` is the state light: its faces leave the atlas and get their own material.
"""
import math

import robot_lib as R
from frame_a1 import cable, cut, fwd, keep, lay, oct_, org, over, pin, piston, plate, recess, side, wbox
from mathutils import Vector
from robot_lib import WX, WY, WZ, Frame, box, cyl, prism, rod, sphere, tube

X, Z = R.X, R.Z
FRONT = -R.Y
THIGH = SHIN = 0.27
# How the shins lean when it stands (degrees the ground is turned in the shin's own frame): the feet are flat then.
LEAN_F, LEAN_R = 29.0, -26.5
# Where each piece lies in the bake (x left, front, z): apart, so no piece shades another it moves against.
LAYOUT = {
    "HoundBody": (0.0, 0.0, 0.50), "HoundHead": (0.0, 1.10, 0.58), "HoundBattery": (0.0, -0.22, 1.35),
    "HoundPod": (0.0, 0.30, 1.35), "HoundThigh": (0.75, 0.36, 0.46), "HoundShin": (1.10, 0.36, 0.27),
    "HoundHaunch": (0.75, -0.36, 0.46), "HoundHock": (1.10, -0.36, 0.27),
}
LIMBS = {"HoundThigh": THIGH, "HoundShin": SHIN, "HoundHaunch": THIGH, "HoundHock": SHIN}
SIZE = 4096
LIGHT_GROW = 0.012  # how far the state light swells in the distant mesh (m)
WEIGHTS = {"HoundHead": 1.35}  # more of the atlas for what is seen closest
# How the game stands it (machines.ron), in the machines' axes (x right, y forward): the rigid pieces, and each leg as (its two
# pieces, hip, foot, the way the knee bends).
RIGID = {"HoundBody": (0, 0, 0.5), "HoundHead": (0, 0.64, 0.58), "HoundBattery": (0, -0.22, 0.75), "HoundPod": (0, 0.2, 0.76)}
LOOK = {"HoundHead": -18.0}
LEGS = [(a, (0.22 * sx, y, 0.46), (0.24 * sx, y + df, 0.0), (0, way, 0)) for sx in (1, -1) for a, y, df, way in (
    (("HoundThigh", "HoundShin"), 0.36, 0.02, 1), (("HoundHaunch", "HoundHock"), -0.36, -0.04, -1))]
VIEW = dict(centre=(0, 0.06, 0.47), height=1.12, hero=((0.62, 1, 0.02), (0, 0.14, 0.47), 1.06))


class Local:
    """The kit seen from a piece's pivot."""

    def __init__(self, kit, bone):
        self.k, self.b, self.o = kit, bone, kit.rest[bone][0]

    def add(self, sh, zone, sym=False):
        self.k.add(sh.moved(self.o), self.b, zone, mirror=False)
        if sym:
            self.k.add(sh.mirrored().moved(self.o), self.b, zone, mirror=False)
        return sh

    # what the shared helpers of `frame_a1` call
    class _Sink:
        def __init__(self, own, sym):
            self.own, self.sym = own, sym

        def add(self, sh, bone, zone, lod1=True, mirror=False):
            return self.own.add(sh, zone, self.sym)

    def cable(self, pts, r, zone="graphite", sym=False, **kw):
        cable(self._Sink(self, sym), pts, r, None, zone, **kw)

    def piston(self, p0, p1, r, sym=False, **kw):
        piston(self._Sink(self, sym), p0, p1, r, None, mirror=False, **kw)

    def pin(self, c, n, r=0.0035, sym=False):
        self.bolt(c, n, r, 0.0012, "graphite", sym)

    def bolt(self, c, n, r=0.006, h=0.003, zone="steel", sym=False):
        a = Vector(n).normalized()
        b = (Z if abs(a.dot(Z)) < 0.9 else X).cross(a).normalized()
        self.add(cyl(Frame(Vector(c) - a * 0.002, a, b, a.cross(b)), 0.0, h + 0.002, r, 6, rb=r * 0.86), zone, sym)


def chain(p, pts, zone="steel", r=0.0036, w=0.0095, l=0.0135):
    """A chain hung along `pts`, one link at each step, every other one turned."""
    for i, (a, b) in enumerate(zip(pts, pts[1:], strict=False)):
        d = (b - a).normalized()
        s = X.cross(d).normalized()
        s = s if i % 2 else d.cross(s)
        c = (a + b) / 2
        ring = [c + d * l * math.cos(t) + s * w * math.sin(t) for t in (2 * math.pi * j / 9 for j in range(10))]
        p.cable(ring, r, zone, n=4, steps=1)


def build(k):
    body(Local(k, "HoundBody"))
    head(Local(k, "HoundHead"))
    battery(Local(k, "HoundBattery"))
    pod(Local(k, "HoundPod"))
    fore_thigh(Local(k, "HoundThigh"))
    fore_shin(Local(k, "HoundShin"))
    haunch(Local(k, "HoundHaunch"))
    hock(Local(k, "HoundHock"))


# ------------------------------------------------------------------------------------------------ the body
CHEST = [(0.030, 0.118, 0.105, 0.045, 0.0, 0.030), (0.085, 0.152, 0.150, 0.055, 0.0, 0.000),
         (0.250, 0.164, 0.172, 0.060, 0.0, -0.018), (0.385, 0.158, 0.158, 0.058, 0.0, -0.010),
         (0.462, 0.118, 0.110, 0.045, 0.0, 0.020)]
HIPS = [(-0.452, 0.082, 0.062, 0.026, 0.0, 0.040), (-0.400, 0.126, 0.098, 0.040, 0.0, 0.028),
        (-0.290, 0.150, 0.112, 0.046, 0.0, 0.020), (-0.205, 0.122, 0.092, 0.040, 0.0, 0.030)]
CAP = [(0.185, 0.034, 0.022, 0.012, 0.236, 0.136), (0.250, 0.062, 0.050, 0.020, 0.256, 0.122),
       (0.400, 0.066, 0.052, 0.020, 0.258, 0.106), (0.492, 0.040, 0.030, 0.012, 0.236, 0.076)]


def body(p):
    F = WY()
    # ---- the chest: a deep black steel hull, split at the breastbone and round its waist edge
    sh = plate(F, CHEST, bevel=0.006)
    sh = cut(sh, wbox(0.0, 0.25, -0.15, 0.0012, 0.4, 0.10))
    sh = cut(sh, side([(0.150, -0.3), (0.1525, -0.3), (0.1125, 0.3), (0.110, 0.3)]))
    # a dark throat the neck comes out of
    sh = cut(sh, prism(F, R.crect(0.064, 0.056, 0.024, 0.0, 0.034), 0.415, 0.6))
    # long side vents behind the shoulder, and a keel pocket under the chest
    vent = [(0.158, -0.085), (0.205, -0.098), (0.205, -0.012), (0.158, 0.020)]
    for sg in (1, -1):
        sh = recess(sh, F, CHEST, [(z, f) for f, z in vent], 1, 0.012, sg)
    p.add(sh, "hull")
    # welded straps right round it
    for f in (0.128, 0.352):
        p.add(keep(plate(F, CHEST, bevel=0.0, grow=0.0085), box(F, (f, 0.0, 0.0), (0.0085, 0.4, 0.4))), "gunmetal")
    # a bull bar over the breast
    for z in (-0.066, -0.104):
        p.add(rod(fwd(-0.104, 0.480, z), fwd(0.104, 0.480, z), 0.0085, 12), "gunmetal")
    for sg in (1, -1):
        p.add(prism(WX(), [(0.400, -0.052), (0.482, -0.052), (0.494, -0.066), (0.494, -0.106), (0.482, -0.118), (0.400, -0.128)],
                    *sorted((sg * 0.084, sg * 0.094))).bevel(0.0015, 1, 30.0), "hull")
    p.add(plate(F, [(a, h - 0.010, v - 0.010, c, o, q) for a, h, v, c, o, q in CHEST], bevel=0.0), "graphite")
    for i in range(6):
        f = 0.164 + i * 0.0075
        p.add(box(WX(), (0.155, f, -0.045 - 0.004 * i), (0.006, 0.0022, 0.046), bevel=0.0008), "gunmetal", True)
    p.add(prism(F, R.crect(0.066, 0.058, 0.024, 0.0, 0.034), 0.36, 0.428), "graphite")
    p.add(tube(Frame(fwd(0, 0.425, 0.034), FRONT, X, Z), -0.02, 0.040, 0.060, 0.045, 22), "gunmetal")
    for i in range(5):  # slats under the neck, hoses out of the chest beside it
        p.add(wbox(0.0, 0.4315, -0.016 - i * 0.0085, 0.050 - 0.004 * i, 0.006, 0.0026, bevel=0.0008), "gunmetal")
    p.cable([fwd(0.044, 0.420, 0.072), fwd(0.052, 0.462, 0.080), fwd(0.050, 0.505, 0.066)], 0.0065, "leather", sym=True)
    # raised plates: the breast, two on the back beside the spine, a belly keel
    for sg in (1, -1):
        p.add(keep(plate(F, CHEST, bevel=0.004, grow=0.005),
                   prism(WZ(), [(sg * 0.030, 0.185), (sg * 0.106, 0.185), (sg * 0.108, 0.330), (sg * 0.080, 0.420),
                                (sg * 0.030, 0.420)], 0.03, 0.3)).bevel(0.0018, 1, 40.0), "paint")
        p.add(keep(plate(F, CHEST, bevel=0.004, grow=0.0055),
                   prism(WY(), [(sg * 0.014, -0.045), (sg * 0.060, -0.030), (sg * 0.106, 0.010), (sg * 0.112, -0.060),
                                (sg * 0.070, -0.118), (sg * 0.014, -0.128)], 0.38, 0.6)).bevel(0.0018, 1, 40.0), "hazard")
        p.add(keep(plate(F, CHEST, bevel=0.004, grow=0.006),
                   prism(WZ(), oct_(*sorted((sg * 0.014, sg * 0.086)), 0.170, 0.345, 0.014), -0.3, -0.05)).bevel(0.0018, 1, 40.0),
              "gunmetal")
    p.add(wbox(0.0, 0.300, 0.150, 0.022, 0.120, 0.014, ch=0.005, bevel=0.003), "gunmetal")
    for i in range(4):
        p.add(wbox(0.0, 0.325 + i * 0.020, 0.166, 0.014, 0.0055, 0.003, bevel=0.001), "graphite")
    # turret deck between the shoulders
    p.add(cyl(WZ(fwd(0, 0.2, 0.140)), 0.0, 0.026, 0.098, 30, bevel=0.004), "graphite")
    p.add(tube(WZ(fwd(0, 0.2, 0.158)), 0.0, 0.012, 0.106, 0.088, 26), "gunmetal")
    for i in range(8):
        a = 2 * math.pi * i / 8
        p.bolt(fwd(0.097 * math.cos(a), 0.2 + 0.097 * math.sin(a), 0.170), Z, 0.0042, 0.0022)

    # ---- the shoulder caps: square, high and wide over the front legs
    cap = plate(F, CAP, bevel=0.005)
    cap = cut(cap, box(F, (0.31, 0.258, 0.140), (0.0012, 0.2, 0.2)))
    cap = cut(cap, box(WX(), (0.330, 0.330, 0.122), (0.012, 0.062, 0.0150), bevel=0.0))
    # pressed ribs along the top, like a container's
    for x in (0.232, 0.258, 0.284):
        cap = cut(cap, prism(WX(), [(0.262, 0.250), (0.262, 0.1655), (0.290, 0.1590), (0.418, 0.1465), (0.446, 0.1475), (0.446, 0.250)],
                             x - 0.0055, x + 0.0055))
    p.add(cap, "paint", True)
    p.add(plate(F, [(a, h - 0.004, v - 0.009, c, o, q) for a, h, v, c, o, q in CAP], bevel=0.0), "hull", True)
    p.add(box(WX(), (0.311, 0.330, 0.122), (0.006, 0.060, 0.0145)), "graphite", True)
    p.add(box(WX(), (0.318, 0.330, 0.122), (0.004, 0.057, 0.0115), bevel=0.0012), "sensor", True)
    p.add(wbox(0.205, 0.315, 0.095, 0.060, 0.095, 0.026, ch=0.008), "graphite", True)
    p.add(wbox(0.258, 0.485, 0.080, 0.018, 0.012, 0.010, ch=0.003, bevel=0.0015), "cell", True)
    for f, z in ((0.262, 0.1625), (0.408, 0.1530)):
        p.bolt(fwd(0.296, f, z), Z, 0.0046, 0.0024, sym=True)
    # the shoulder joints
    for f, r in ((0.36, 0.062), (-0.36, 0.060)):
        S = WX(fwd(0, f, -0.04))
        p.add(cyl(S, 0.10, 0.176, r, 22, bevel=0.004), "graphite", True)
        p.add(tube(S, 0.150, 0.170, r + 0.010, r - 0.006, 22), "gunmetal", True)
        for i in range(6):
            a = 2 * math.pi * (i + 0.5) / 6
            p.bolt(S.p(0.169, (r + 0.002) * math.cos(a), (r + 0.002) * math.sin(a)), X, 0.0042, 0.0022, sym=True)

    # ---- the waist: bare structure, a segmented spine, rams and hoses
    p.add(org(F, [(-0.25, 0.092, 0.066, 0.0, 0.020), (-0.10, 0.076, 0.058, 0.0, 0.034), (0.06, 0.100, 0.080, 0.0, 0.020)],
              n=22, p=3.0), "graphite")
    for i in range(7):
        f = -0.178 + i * 0.033
        w = 0.083 + 0.010 * abs(i - 3) / 3
        p.add(R.loft(F, [(f + d, R.crect(w + e, 0.062 + e + 0.006 * abs(i - 3) / 3, 0.030, 0.0, 0.032))
                         for d, e in ((-0.009, -0.002), (-0.006, 0.003), (0.006, 0.003), (0.009, -0.002))]), "gunmetal")
    for i in range(6):
        f = -0.165 + i * 0.036
        p.add(plate(F, [(f - 0.015, 0.030, 0.014, 0.008, 0.0, 0.098), (f + 0.015, 0.036, 0.016, 0.008, 0.0, 0.101)],
                    bevel=0.002, slant=(0.4, 0.4)), "taupe" if i % 2 else "gunmetal")
    # rams along the belly and the flanks
    p.piston(fwd(0.066, 0.085, -0.052), fwd(0.072, -0.235, -0.026), 0.0145, sym=True)
    p.piston(fwd(0.112, 0.060, 0.070), fwd(0.106, -0.225, 0.078), 0.0105, sym=True, split=0.45)
    for s, r, z in ((0.0, 0.0065, 0.0), (0.014, 0.0055, -0.014)):
        p.cable([fwd(0.112, 0.055, 0.030 + z), fwd(0.128 - s, -0.03, -0.018 + z), fwd(0.124 - s, -0.13, -0.006 + z),
                 fwd(0.108, -0.225, 0.035 + z)], r, "leather" if s else "graphite", sym=True)
    # the battery's cradle
    p.add(wbox(0.072, -0.22, 0.150, 0.012, 0.150, 0.016, ch=0.004, bevel=0.002), "gunmetal", True)
    for f in (-0.33, -0.11):
        p.add(wbox(0.0, f, 0.146, 0.092, 0.014, 0.012, ch=0.003, bevel=0.002), "graphite")
    # uneven sides: an armour plate over the waist on the left, a winch and a slung chain on the right
    G = WX()
    fl = [(0.100, 0.060), (0.068, 0.104), (-0.150, 0.112), (-0.196, 0.076), (-0.150, 0.034), (0.020, 0.020), (0.092, 0.024)]
    pl = prism(G, fl, 0.118, 0.129).bevel(0.003, 1, 30.0)
    pl = cut(pl, box(G, (0.13, -0.050, 0.068), (0.02, 0.055, 0.010)))
    p.add(pl, "paint")
    p.add(box(G, (0.119, -0.050, 0.068), (0.004, 0.056, 0.011)), "graphite")
    for i in range(7):
        p.add(box(G, (0.125, -0.092 + i * 0.014, 0.068), (0.003, 0.0028, 0.010), bevel=0.0007), "gunmetal")
    for f, z in ((0.074, 0.052), (-0.168, 0.078), (0.050, 0.092)):
        p.bolt(fwd(0.129, f, z), X, 0.005, 0.0024)
    D = Frame(fwd(-0.142, -0.055, 0.066), FRONT, X, Z)
    p.add(cyl(D, -0.075, 0.075, 0.024, 18), "graphite")
    turns = [(-0.058 + i * 0.0105 + d, 0.0318 if d else 0.0275) for i in range(11) for d in (0.0, 0.0052)]
    p.add(R.loft(D, [(a, [(r * math.cos(t), r * math.sin(t)) for t in (2 * math.pi * j / 10 for j in range(10))]) for a, r in turns]), "steel")
    for a in (-0.070, 0.062):
        p.add(cyl(D, a, a + 0.009, 0.041, 20, bevel=0.0015), "paint")
    p.add(wbox(-0.138, 0.032, 0.066, 0.026, 0.022, 0.028, ch=0.006, bevel=0.002), "gunmetal")
    p.add(wbox(-0.124, -0.055, 0.032, 0.010, 0.100, 0.008, ch=0.002, bevel=0.0015), "hull")
    chain(p, [fwd(-0.150 - 0.012 * math.sin(math.pi * i / 11), 0.110 - 0.340 * i / 11, 0.010 - 0.075 * math.sin(math.pi * i / 11))
              for i in range(12)], l=0.0190, w=0.0105)

    # ---- the hips
    hp = plate(F, HIPS, bevel=0.006)
    hp = cut(hp, box(F, (-0.300, 0.0, 0.0), (0.0012, 0.3, 0.3)))
    hp = cut(hp, wbox(0.0, -0.40, -0.05, 0.034, 0.10, 0.036))
    p.add(hp, "hull")
    p.add(keep(plate(F, HIPS, bevel=0.0, grow=0.008), box(F, (-0.243, 0.0, 0.0), (0.008, 0.4, 0.4))), "gunmetal")
    p.add(plate(F, [(a, h - 0.008, v - 0.008, c, o, q) for a, h, v, c, o, q in HIPS], bevel=0.0), "graphite")
    p.add(keep(plate(F, HIPS, bevel=0.004, grow=0.005),
               prism(WZ(), [(0.080, -0.225), (0.092, -0.290), (0.070, -0.405), (-0.070, -0.405), (-0.092, -0.290),
                            (-0.080, -0.225)], 0.06, 0.3)).bevel(0.0018, 1, 40.0), "paint")
    # the tail: a dark light box with two upright bars, a short armoured stub over it
    p.add(plate(F, [(-0.478, 0.060, 0.040, 0.012, 0.0, 0.034), (-0.440, 0.070, 0.050, 0.014, 0.0, 0.036)], bevel=0.003),
          "graphite")
    p.add(wbox(0.046, -0.479, 0.034, 0.0090, 0.005, 0.031, bevel=0.0015), "sensor", True)
    for i in range(4):
        p.add(wbox(0.0, -0.479, 0.014 + i * 0.013, 0.026, 0.004, 0.0032, bevel=0.0008), "gunmetal")
    p.add(plate(F, [(-0.508, 0.030, 0.010, 0.006, 0.0, 0.094), (-0.440, 0.058, 0.016, 0.010, 0.0, 0.104),
                    (-0.390, 0.062, 0.018, 0.010, 0.0, 0.118)], bevel=0.003), "gunmetal")
    p.add(wbox(0.0, -0.492, 0.095, 0.016, 0.014, 0.0116, ch=0.003, bevel=0.0015), "cell")
    # a light down the spine, seen from above
    p.add(wbox(0.0, -0.415, 0.1335, 0.017, 0.030, 0.004, bevel=0.001), "graphite")
    p.add(wbox(0.0, -0.415, 0.1365, 0.0120, 0.026, 0.003, bevel=0.0008), "sensor")
    # belly: hoses and a skid
    p.add(wbox(0.0, 0.215, -0.196, 0.046, 0.100, 0.010, ch=0.004, bevel=0.003), "graphite")
    for i in range(5):
        p.add(wbox(0.0, 0.140 + i * 0.037, -0.205, 0.040, 0.010, 0.005, bevel=0.0015), "tread")


# ------------------------------------------------------------------------------------------------ the head
SKULL = [(-0.150, 0.080, 0.054, 0.014, 0.0, 0.030), (-0.075, 0.112, 0.076, 0.018, 0.0, 0.026),
         (0.030, 0.112, 0.071, 0.018, 0.0, 0.012), (0.112, 0.096, 0.058, 0.015, 0.0, -0.005),
         (0.180, 0.072, 0.043, 0.010, 0.0, -0.022)]
JAW = [(-0.110, 0.060, 0.030, 0.014, 0.0, -0.066), (-0.030, 0.088, 0.040, 0.018, 0.0, -0.074),
       (0.090, 0.074, 0.034, 0.015, 0.0, -0.080), (0.168, 0.048, 0.024, 0.011, 0.0, -0.080)]


def head(p):
    F, G = WY(), WX()
    full = plate(F, SKULL, bevel=0.0045)
    # The skull over the light, the cheeks under it; a black band between them holds the light, right round the face.
    band = [(0.30, -0.044), (0.120, -0.026), (0.030, 0.006), (-0.046, 0.026), (-0.058, 0.046), (0.030, 0.040),
            (0.120, 0.012), (0.30, -0.012)]
    sk = cut(full, side(band))
    # the brow stops short of the muzzle: it leans over the light
    sk = cut(sk, side([(-0.066, 0.2), (-0.069, 0.2), (-0.099, -0.2), (-0.096, -0.2)]))
    sk = cut(sk, wbox(0.0, 0.0, 0.10, 0.0012, 0.4, 0.05))
    sk = cut(sk, side([(-0.20, -0.012), (0.02, -0.040), (0.30, -0.060), (0.30, -0.2), (-0.2, -0.2)]))
    p.add(sk, "hull")
    p.add(plate(F, [(a, h - 0.007, v - 0.007, c, o, q) for a, h, v, c, o, q in SKULL], bevel=0.002), "graphite")
    # a cage of bars over the light
    for f, w, z in ((-0.004, 0.1125, 0.027), (0.062, 0.1065, 0.013), (0.126, 0.0925, -0.012)):
        p.add(rod(fwd(w + 0.003, f + 0.010, z - 0.026), fwd(w + 0.003, f - 0.006, z + 0.026), 0.0036, 8), "steel", True)
    for x in (0.022, 0.056):
        p.add(rod(fwd(x, 0.1835, -0.052), fwd(x, 0.1835, 0.006), 0.0036, 8), "steel", True)
    lit = [(0.30, -0.036), (0.120, -0.018), (0.030, 0.014), (-0.036, 0.032), (-0.036, 0.040), (0.030, 0.029),
           (0.120, 0.000), (0.30, -0.021)]
    p.add(keep(plate(F, SKULL, bevel=0.002, grow=-0.0035), side(lit)), "sensor")
    # brow plates, raised, sharp toward the front
    for sg in (1, -1):
        p.add(keep(plate(F, SKULL, bevel=0.003, grow=0.0065),
                   prism(WZ(), [(sg * 0.010, -0.050), (sg * 0.086, -0.050), (sg * 0.094, 0.020), (sg * 0.052, 0.132),
                                (sg * 0.014, 0.150)], 0.018, 0.3)).bevel(0.002, 1, 40.0), "paint")
    p.add(wbox(0.0, -0.115, 0.082, 0.034, 0.026, 0.008, ch=0.004, bevel=0.002), "gunmetal")
    # swept blades at the back of the skull (its ears), low and sharp
    bl = [(-0.010, 0.050), (-0.064, 0.078), (-0.196, 0.124), (-0.206, 0.120), (-0.138, 0.064), (-0.100, 0.034), (-0.030, 0.026)]
    B = Frame(fwd(0.106, 0, 0), X, FRONT, Z).tilt(1, 0).tilt(2, 8)
    p.add(prism(B, bl, -0.004, 0.010).bevel(0.0025, 1, 30.0), "gunmetal", True)
    p.add(prism(B, [(-0.040, 0.050), (-0.068, 0.066), (-0.118, 0.084), (-0.106, 0.060), (-0.050, 0.038)], 0.008, 0.014
                ).bevel(0.0015, 1, 30.0), "hull", True)
    # the ear hub: jaw hinge and hearing sensor
    E = WX(fwd(0, -0.062, -0.026))
    p.add(cyl(E, 0.070, 0.112, 0.036, 26, bevel=0.003), "graphite", True)
    p.add(tube(E, 0.104, 0.118, 0.036, 0.024, 30), "gunmetal", True)
    p.add(cyl(E, 0.100, 0.115, 0.018, 22, bevel=0.002), "hull", True)
    p.add(cyl(E, 0.112, 0.1185, 0.007, 6), "steel", True)
    # the jaw: a demolition shear, steel cutters above and below
    p.add(plate(F, JAW, bevel=0.004), "gunmetal")
    for sg in (1, -1):
        p.add(keep(plate(F, JAW, bevel=0.003, grow=0.005),
                   prism(lay(F, 1), [(-0.102, -0.030), (-0.060, -0.030), (-0.056, 0.080), (-0.062, 0.172), (-0.086, 0.172),
                                     (-0.100, 0.070)], *((0.004, 0.3) if sg > 0 else (-0.3, -0.004)))).bevel(0.0018, 1, 40.0),
              "hull")
    for i in range(6):
        f = 0.026 + i * 0.0265
        w = 0.0945 - 0.0068 * i
        z = -0.034 - i * 0.0034
        p.add(prism(WX(), [(f - 0.0125, z), (f + 0.0125, z - 0.002), (f + 0.004, z - 0.040)], w - 0.007, w + 0.002), "steel", True)
    for x in (0.014, 0.044):
        p.add(prism(WY(), [(x - 0.0125, -0.054), (x + 0.0125, -0.054), (x + 0.001, -0.093)], 0.172, 0.181), "steel", True)
    p.add(wbox(0.0, 0.172, -0.100, 0.040, 0.010, 0.010, ch=0.003, bevel=0.002), "hazard")
    # nostril slots
    p.add(wbox(0.024, 0.179, -0.047, 0.0080, 0.0045, 0.0032), "graphite", True)
    # throat hoses and rams, the neck
    p.piston(fwd(0.046, -0.045, -0.094), fwd(0.040, -0.190, -0.040), 0.0085, sym=True)
    p.cable([fwd(0.070, -0.110, 0.040), fwd(0.078, -0.160, 0.010), fwd(0.056, -0.205, -0.030)], 0.0055, "leather", sym=True)
    N = Frame(fwd(0, -0.12, 0.000), (fwd(0, -0.215, -0.046) - fwd(0, -0.12, 0.000)), X, Z)
    p.add(cyl(N, -0.03, 0.105, 0.043, 22), "graphite")
    for i in range(4):
        p.add(cyl(N, 0.010 + i * 0.022, 0.024 + i * 0.022, 0.0495, 26, bevel=0.002), "gunmetal")
    for c, n in ((fwd(0.066, 0.02, 0.071), Z), (fwd(0.030, 0.105, 0.0385), Z)):
        p.pin(c + Vector((0, 0, 0.004)), n, 0.0036, True)


# ------------------------------------------------------------------------------------------------ the battery
def battery(p):
    F = WY()
    # a sled, two red-orange cells side by side, bands round them, a guard over the top
    p.add(wbox(0.0, 0.0, -0.066, 0.112, 0.168, 0.013, ch=0.006, bevel=0.003), "graphite")
    for sg in (1, -1):
        C = Frame(fwd(sg * 0.056, 0, -0.004), FRONT, X, Z)
        p.add(cyl(C, -0.132, 0.132, 0.050, 28, bevel=0.007), "cell")
        for f in (-0.150, 0.128):
            p.add(cyl(C, f, f + 0.022, 0.053, 28, bevel=0.003), "gunmetal")
        for f in (-0.075, 0.0, 0.075):
            p.add(tube(C, f - 0.006, f + 0.006, 0.0535, 0.046, 30), "graphite")
        p.add(cyl(C, -0.162, -0.148, 0.026, 20, bevel=0.002), "graphite")
        p.add(cyl(C, -0.166, -0.160, 0.012, 6), "steel")
        p.cable([fwd(sg * 0.056, 0.148, 0.004), fwd(sg * 0.060, 0.172, -0.014), fwd(sg * 0.074, 0.166, -0.052),
                 fwd(sg * 0.078, 0.140, -0.070)], 0.007, "leather")
    GUARD = [(-0.120, 0.036, 0.010, 0.006, 0.0, 0.052), (-0.080, 0.050, 0.013, 0.007, 0.0, 0.056),
             (0.080, 0.050, 0.013, 0.007, 0.0, 0.056), (0.130, 0.032, 0.009, 0.005, 0.0, 0.050)]
    g = plate(F, GUARD, bevel=0.0035)
    for i in range(4):
        g = cut(g, wbox(0.0, -0.045 + i * 0.030, 0.07, 0.030, 0.0055, 0.02))
    p.add(g, "paint")
    p.add(plate(F, [(a, h - 0.006, v - 0.004, c - 0.002, o, q - 0.003) for a, h, v, c, o, q in GUARD], bevel=0.0), "graphite")
    # side bars of the cage
    for z in (-0.028, 0.022):
        p.add(rod(fwd(0.112 - abs(z) * 0.1, -0.146, z), fwd(0.112 - abs(z) * 0.1, 0.146, z), 0.0055, 10), "steel", True)
    for f in (-0.146, 0.146):
        p.add(wbox(0.106, f, -0.008, 0.012, 0.010, 0.050, ch=0.004, bevel=0.002), "gunmetal", True)
        p.bolt(fwd(0.118, f, 0.022), X, 0.0046, 0.002, sym=True)
        p.bolt(fwd(0.118, f, -0.040), X, 0.0046, 0.002, sym=True)
    # the whip antenna, short and raked
    p.add(cyl(WZ(fwd(0.088, -0.140, 0.030)), 0.0, 0.034, 0.010, 14, bevel=0.002), "graphite")
    p.add(rod(fwd(0.088, -0.140, 0.060), fwd(0.092, -0.222, 0.180), 0.0028, 8), "graphite")
    p.add(rod(fwd(0.0915, -0.212, 0.1655), fwd(0.0921, -0.2245, 0.184), 0.0046, 8), "cell")


# ------------------------------------------------------------------------------------------------ the pod
def pod(p):
    F = WY()
    p.add(cyl(WZ(), -0.092, -0.060, 0.082, 30, bevel=0.004), "graphite")
    p.add(cyl(WZ(), -0.066, -0.040, 0.060, 26, bevel=0.003), "gunmetal")
    H = [(-0.140, 0.046, 0.030, 0.014, 0.0, 0.010), (-0.095, 0.070, 0.050, 0.022, 0.0, 0.006),
         (0.040, 0.074, 0.050, 0.022, 0.0, 0.004), (0.098, 0.056, 0.036, 0.016, 0.0, -0.004)]
    sh = plate(F, H, bevel=0.0045)
    sh = cut(sh, box(F, (-0.045, 0.0, 0.0), (0.0011, 0.2, 0.2)))
    sh = recess(sh, F, H, [(f, x) for x, f in oct_(-0.024, 0.024, -0.026, 0.040, 0.006)], 2, 0.006)
    p.add(sh, "hull")
    p.add(plate(F, [(a, h - 0.006, v - 0.006, c, o, q) for a, h, v, c, o, q in H], bevel=0.0), "graphite")
    for i in range(4):
        p.add(wbox(0.0, -0.014 + i * 0.014, 0.0495, 0.020, 0.0035, 0.004, bevel=0.0008), "gunmetal")
    for sg in (1, -1):
        p.add(keep(plate(F, H, bevel=0.003, grow=0.004),
                   prism(lay(F, 1), [(-0.022, -0.034), (0.024, -0.034), (0.024, 0.030), (0.008, 0.052), (-0.022, 0.052)],
                         *((0.004, 0.3) if sg > 0 else (-0.3, -0.004)))).bevel(0.0016, 1, 40.0),
              "paint")
        # the ammunition box on each side, a feed into the gun
        p.add(wbox(sg * 0.088, -0.082, -0.004, 0.016, 0.040, 0.036, ch=0.006, bevel=0.0025), "gunmetal")
        p.add(wbox(sg * 0.1025, -0.082, -0.004, 0.0022, 0.026, 0.010, ch=0.002), "cell")
        # the barrels: a jacket with slots, a brake
        B = Frame(fwd(sg * 0.031, 0, -0.002), FRONT, X, Z)
        p.add(cyl(B, 0.085, 0.150, 0.0205, 20, bevel=0.002), "graphite")
        for i in range(3):
            p.add(tube(B, 0.104 + i * 0.015, 0.110 + i * 0.015, 0.0225, 0.017, 20), "gunmetal")
        p.add(cyl(B, 0.148, 0.176, 0.0125, 16), "steel")
        p.add(tube(B, 0.172, 0.208, 0.0185, 0.0095, 18), "gunmetal")
        p.add(cyl(B, 0.170, 0.200, 0.0096, 12), "graphite")
        for i in range(2):
            p.add(wbox(sg * 0.031, 0.183 + i * 0.012, -0.002, 0.0192, 0.0028, 0.006), "graphite")
    # the aiming camera over the barrels
    p.add(wbox(0.0, 0.070, 0.052, 0.022, 0.026, 0.013, ch=0.004, bevel=0.002), "graphite")
    p.add(cyl(Frame(fwd(0, 0.094, 0.052), FRONT, X, Z), 0.0, 0.007, 0.0095, 18, bevel=0.0015), "graphite")
    for x, f in ((0.056, -0.085), (0.056, 0.026)):
        p.bolt(fwd(x, f, 0.0475), Z, 0.0045, 0.0022, sym=True)


# ------------------------------------------------------------------------------------------------ the legs
def leg_frame():
    """Axis 0 down the limb, axis 1 front, axis 2 outward."""
    return Frame((0, 0, 0), -Z, FRONT, X)


def across(d=0.0, f=0.0):
    """Along X, about a point `d` down the limb and `f` to the front."""
    return WX(fwd(0, f, -d))


def hinge(p, d, r, half=0.044):
    A = across(d)
    p.add(cyl(A, -half, half, r, 24, bevel=0.003), "graphite")
    p.add(tube(A, half - 0.008, half + 0.010, r + 0.004, r - 0.013, 30), "hull")
    p.add(cyl(A, half - 0.004, half + 0.006, r - 0.016, 8, bevel=0.0018), "gunmetal")
    p.add(cyl(A, half + 0.004, half + 0.0105, r * 0.24, 6), "steel")
    for i in range(6):
        a = 2 * math.pi * i / 6
        p.pin(A.p(half + 0.0095, (r - 0.0045) * math.cos(a), (r - 0.0045) * math.sin(a)), X, 0.0024)
    p.add(tube(A, -half - 0.006, -half + 0.006, r + 0.002, r - 0.012, 24), "gunmetal")


def fore_thigh(p):
    T = leg_frame()
    p.add(cyl(across(), -0.046, 0.030, 0.050, 26, bevel=0.004), "graphite")
    p.add(plate(T, [(0.0, 0.040, 0.030, 0.012, 0.0, 0.0), (THIGH - 0.02, 0.030, 0.026, 0.010, 0.0, 0.0)], bevel=0.0), "graphite")
    rows = [(-0.050, 0.044, 0.034, 0.014, 0.006, 0.010), (-0.010, 0.078, 0.047, 0.022, 0.006, 0.012),
            (0.085, 0.082, 0.050, 0.024, 0.006, 0.012), (0.165, 0.062, 0.043, 0.020, 0.004, 0.008),
            (0.222, 0.045, 0.036, 0.014, 0.004, 0.005)]
    sh = plate(T, rows, bevel=0.005, slant=(-0.3, 0.0))
    sh = cut(sh, box(T, (0.10, -0.030, 0.06), (0.125, 0.0011, 0.03)))
    sh = cut(sh, cyl(across(THIGH), -0.1, 0.1, 0.058, 28))
    sh = recess(sh, T, rows, oct_(0.052, 0.128, -0.062, -0.040, 0.005), 2, 0.007)
    # the back is open: the ram works there
    sh = cut(sh, box(T, (0.17, -0.080, 0.0), (0.075, 0.045, 0.022)))
    p.add(sh, "hull")
    for i in range(6):
        p.add(box(T, (0.060 + i * 0.012, -0.051, 0.054), (0.003, 0.0095, 0.0035), bevel=0.0008), "gunmetal")
    pl = over(T, rows, [(0.000, -0.014), (0.016, -0.018), (0.105, -0.018), (0.150, 0.010), (0.150, 0.040), (0.095, 0.056),
                        (0.010, 0.056), (0.000, 0.040)], 2, 0.0065, slant=(-0.3, 0.0))
    for d, r in ((0.046, 0.0125), (0.080, 0.0105)):  # lightening holes
        pl = cut(pl, cyl(across(d, 0.022), 0.02, 0.2, r, 18))
    p.add(pl, "paint")
    p.add(over(T, rows, [(-0.024, 0.020), (0.026, 0.020), (0.030, 0.100), (0.020, 0.190), (-0.012, 0.190), (-0.020, 0.100)],
               1, 0.0045, slant=(-0.3, 0.0)), "gunmetal")
    p.piston(T.p(0.075, -0.056, 0.0), T.p(THIGH - 0.012, -0.048, 0.0), 0.0180)
    p.cable([T.p(0.04, -0.066, -0.026), T.p(0.13, -0.078, -0.022), T.p(0.21, -0.060, -0.026), T.p(0.255, -0.040, -0.034)], 0.0055,
            "leather")
    for d, f in ((0.016, 0.042), (0.090, 0.040), (0.132, 0.014)):
        p.bolt(T.p(d, f, 0.0655 if d < 0.1 else 0.0585), X, 0.0044, 0.0022, "gunmetal")
    hinge(p, THIGH, 0.044)


def foot(p, lean, heel):
    """A broad paw, flat on the ground as it stands: three toes with steel claws over a rubber pad."""
    a = math.radians(lean)
    up = Vector((0, math.sin(a), math.cos(a)))
    ahead = up.cross(X) * 1.0
    if ahead.dot(FRONT) < 0:
        ahead = -ahead
    end = Vector((0, 0, -SHIN))
    A = Frame(end, ahead, X, up)
    p.add(plate(A, [(-0.052, 0.034, 0.007, 0.008, 0.0, 0.008), (-0.030, 0.046, 0.007, 0.010, 0.0, 0.008),
                    (0.040, 0.050, 0.007, 0.010, 0.0, 0.008), (0.060, 0.044, 0.007, 0.008, 0.0, 0.008)], bevel=0.002), "tread")
    p.add(plate(A, [(-0.050, 0.034, 0.0045, 0.008, 0.0, 0.0185), (-0.028, 0.046, 0.0045, 0.010, 0.0, 0.0185),
                    (0.052, 0.049, 0.0045, 0.008, 0.0, 0.0185)], bevel=0.0012), "gunmetal")
    ankle = [(-0.044, 0.028, 0.013, 0.010, 0.0, 0.034), (-0.016, 0.040, 0.021, 0.013, 0.0, 0.042),
             (0.026, 0.042, 0.016, 0.012, 0.0, 0.036), (0.052, 0.040, 0.010, 0.008, 0.0, 0.030)]
    p.add(plate(A, ankle, bevel=0.003), "hull")
    for x, y, w in ((-0.036, 14, 0.0135), (0.0, 0, 0.0155), (0.036, -14, 0.0135)):
        Q = A.at(0.036, x, 0.0).tilt(2, -y)
        toe = [(-0.012, w * 0.9, 0.012, 0.005, 0.0, 0.028), (0.020, w, 0.013, 0.006, 0.0, 0.0245),
               (0.050, w * 0.82, 0.009, 0.004, 0.0, 0.0165)]
        p.add(plate(Q, toe, bevel=0.0028), "hull")
        p.add(plate(Q, [(0.046, w * 0.60, 0.0085, 0.003, 0.0, 0.0145), (0.063, w * 0.42, 0.006, 0.002, 0.0, 0.0095),
                        (0.078, 0.0022, 0.0018, 0.0008, 0.0, 0.0022)], bevel=0.0), "steel")
        p.add(box(Q, (0.006, 0.0, 0.0385), (0.008, w * 0.55, 0.0024), bevel=0.0008), "graphite")
    p.add(cyl(Frame(A.p(-0.004, 0, 0.056), X, ahead, up), -0.036, 0.036, 0.019, 18, bevel=0.003), "graphite")
    for s in (1, -1):
        p.add(cyl(Frame(A.p(-0.004, 0, 0.056), X, ahead, up), s * 0.034, s * 0.040, 0.013, 16), "taupe")
    return A


def fore_shin(p):
    T = leg_frame()
    p.add(cyl(across(), -0.030, 0.030, 0.036, 22), "graphite")
    p.add(plate(T, [(0.0, 0.024, 0.022, 0.009, 0.0, 0.0), (SHIN - 0.045, 0.017, 0.017, 0.007, 0.0, 0.0)], bevel=0.002), "graphite")
    rows = [(0.034, 0.034, 0.034, 0.012, 0.010, 0.002), (0.075, 0.046, 0.038, 0.017, 0.010, 0.002),
            (0.130, 0.038, 0.034, 0.015, 0.009, 0.001), (0.196, 0.026, 0.027, 0.010, 0.006, 0.0)]
    sh = plate(T, rows, bevel=0.0042, slant=(0.35, 0.3))
    sh = cut(sh, cyl(across(), -0.1, 0.1, 0.054, 28))
    sh = cut(sh, box(T, (0.12, -0.036, 0.0), (0.10, 0.018, 0.018)))
    sh = cut(sh, box(T, (0.118, 0.0, 0.0), (0.0011, 0.1, 0.1)))
    p.add(sh, "hull")
    p.add(over(T, rows, [(-0.022, 0.062), (0.022, 0.062), (0.022, 0.108), (0.014, 0.112), (-0.014, 0.112), (-0.022, 0.108)],
               1, 0.0055, slant=(0.35, 0.3)), "paint")
    p.add(over(T, rows, oct_(0.066, 0.108, -0.010, 0.034, 0.008), 2, 0.0036, slant=(0.35, 0.3)), "gunmetal")
    p.add(over(T, rows, oct_(0.126, 0.180, -0.008, 0.024, 0.006), 2, 0.0034, slant=(0.35, 0.3)), "hazard")
    p.piston(T.p(0.020, -0.034, 0.0), T.p(0.215, -0.026, 0.0), 0.0135, split=0.5)
    for s in (1, -1):
        p.cable([T.p(0.020, -0.022, s * 0.026), T.p(0.10, -0.034, s * 0.022), T.p(0.17, -0.026, s * 0.020), T.p(0.225, -0.010, s * 0.024)],
                0.0042, "graphite")
    p.bolt(T.p(0.150, 0.008, 0.0375), X, 0.0042, 0.002)
    foot(p, LEAN_F, False)


def haunch(p):
    T = leg_frame()
    p.add(cyl(across(), -0.046, 0.030, 0.050, 26, bevel=0.004), "graphite")
    p.add(plate(T, [(0.0, 0.044, 0.030, 0.012, 0.0, 0.0), (THIGH - 0.02, 0.030, 0.026, 0.010, 0.0, 0.0)], bevel=0.0), "graphite")
    rows = [(-0.058, 0.052, 0.036, 0.016, -0.004, 0.010), (-0.014, 0.096, 0.050, 0.026, -0.002, 0.013),
            (0.080, 0.104, 0.054, 0.028, 0.004, 0.014), (0.165, 0.074, 0.045, 0.022, 0.004, 0.009),
            (0.224, 0.048, 0.037, 0.014, 0.0, 0.005)]
    sl = dict(slant=(0.25, 0.0))
    sh = plate(T, rows, bevel=0.0055, **sl)
    sh = cut(sh, cyl(across(THIGH), -0.1, 0.1, 0.058, 28))
    sh = cut(sh, box(T, (0.07, 0.044, 0.06), (0.14, 0.0011, 0.03)))
    sh = cut(sh, box(T, (0.17, 0.090, 0.0), (0.075, 0.045, 0.022)))
    sh = recess(sh, T, rows, oct_(0.030, 0.110, 0.056, 0.078, 0.005), 2, 0.007, **sl)
    p.add(sh, "hull")
    for i in range(6):
        p.add(box(T, (0.039 + i * 0.0124, 0.067, 0.0555), (0.003, 0.0095, 0.0035), bevel=0.0008), "gunmetal")
    pl = over(T, rows, [(-0.006, -0.052), (0.014, -0.066), (0.082, -0.070), (0.126, -0.046), (0.150, -0.020), (0.150, 0.010),
                        (0.124, 0.030), (0.004, 0.030), (-0.006, 0.020)], 2, 0.0065, **sl)
    for d, f, r in ((0.044, -0.022, 0.0170), (0.090, -0.018, 0.0125)):
        pl = cut(pl, cyl(across(d, f), 0.02, 0.2, r, 20))
    p.add(pl, "paint")
    p.add(over(T, rows, [(-0.024, 0.010), (0.024, 0.010), (0.026, 0.110), (0.016, 0.190), (-0.014, 0.190), (-0.024, 0.110)],
               1, 0.0045, -1, **sl), "gunmetal")
    p.piston(T.p(0.075, 0.060, 0.0), T.p(THIGH - 0.012, 0.048, 0.0), 0.0185)
    p.cable([T.p(0.04, 0.078, -0.026), T.p(0.13, 0.086, -0.022), T.p(0.21, 0.064, -0.026), T.p(0.255, 0.042, -0.034)], 0.0055, "leather")
    for d, f in ((0.012, -0.044), (0.088, -0.050), (0.012, 0.018), (0.128, 0.012)):
        p.bolt(T.p(d, f, 0.0695 if d < 0.1 else 0.0625), X, 0.0044, 0.0024, "gunmetal")
    hinge(p, THIGH, 0.043)


def hock(p):
    T = leg_frame()
    p.add(cyl(across(), -0.030, 0.030, 0.035, 22), "graphite")
    p.add(plate(T, [(0.0, 0.024, 0.021, 0.009, 0.0, 0.0), (SHIN - 0.045, 0.016, 0.016, 0.007, 0.0, 0.0)], bevel=0.002), "graphite")
    rows = [(0.030, 0.032, 0.032, 0.012, -0.012, 0.002), (0.070, 0.042, 0.035, 0.016, -0.012, 0.002),
            (0.130, 0.032, 0.030, 0.013, -0.008, 0.001), (0.200, 0.023, 0.025, 0.009, -0.004, 0.0)]
    sl = dict(slant=(-0.35, -0.3))
    sh = plate(T, rows, bevel=0.0042, **sl)
    sh = cut(sh, cyl(across(), -0.1, 0.1, 0.053, 28))
    sh = cut(sh, box(T, (0.12, 0.034, 0.0), (0.10, 0.018, 0.017)))
    sh = cut(sh, box(T, (0.122, 0.0, 0.0), (0.0011, 0.1, 0.1)))
    p.add(sh, "hull")
    p.add(over(T, rows, [(-0.020, 0.058), (0.020, 0.058), (0.018, 0.112), (-0.018, 0.112)], 1, 0.0055, -1, **sl), "paint")
    p.add(over(T, rows, oct_(0.064, 0.110, -0.036, 0.006, 0.008), 2, 0.0036, **sl), "gunmetal")
    p.add(over(T, rows, oct_(0.130, 0.184, -0.024, 0.008, 0.006), 2, 0.0034, **sl), "hazard")
    # a coil spring round the ram in front
    p.piston(T.p(0.018, 0.032, 0.0), T.p(0.215, 0.024, 0.0), 0.0085, split=0.5)
    a, b = T.p(0.045, 0.030, 0.0), T.p(0.165, 0.026, 0.0)
    C = Frame(a, b - a, X, FRONT)
    L = (b - a).length
    pts = [C.p(L * i / 72, 0.0135 * math.cos(i * math.pi / 4), 0.0135 * math.sin(i * math.pi / 4)) for i in range(73)]
    p.cable(pts, 0.0026, "steel", n=6, steps=1)
    p.bolt(T.p(0.155, -0.008, 0.0345), X, 0.0042, 0.002)
    foot(p, LEAN_R, True)
