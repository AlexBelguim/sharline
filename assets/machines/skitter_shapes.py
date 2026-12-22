"""The SKITTER's shape: a small harbour mine on six legs, in the machines' port-machinery look (DIRECTION_LOG 85). A riveted black
drum with crane-yellow plates on its top, contact horns, a caged lamp at the front and a ring of light round its middle, so its
state shows from every side; the red-orange charge hangs under it.

Drawn as `hound_shapes` draws: about each piece's own pivot, front = -Y, z up, the left leg (+X is its outer, upper side).
"""
import math

import robot_lib as R
from frame_a1 import cut, fwd, keep, lay, over, plate, wbox
from hound_shapes import FRONT, Local, X, Z
from mathutils import Vector
from robot_lib import WX, WY, WZ, Frame, box, cyl, loft, prism, rod, sphere, tube

THIGH, SHIN = 0.13, 0.15
LAYOUT = {"SkitterBody": (0.0, 0.0, 0.30), "SkitterThigh": (0.50, 0.0, 0.30), "SkitterShin": (0.75, 0.0, 0.30)}
LIMBS = {"SkitterThigh": THIGH, "SkitterShin": SHIN}
WEIGHTS = {}
SIZE = 2048
LIGHT_GROW = 0.007
FINISH = dict(rust_edge=0.005, stripe_m=0.034)  # finer than the HOUND's, for its size
RIGID = {"SkitterBody": (0, 0, 0.21)}
LOOK = {}
LEGS = [(("SkitterThigh", "SkitterShin"), (hx * sx, y, 0.16), ((hx + 0.15) * sx, y * 1.7, 0.0), (sx, 0, 0.8))
        for sx in (1, -1) for hx, y in ((0.13, 0.12), (0.16, 0.0), (0.13, -0.12))]
VIEW = dict(centre=(0, 0, 0.17), height=0.50, hero=((0.62, 1, 0.38), (0, 0, 0.16), 0.48))
# The drum, from below up: (z, radius); it is a little longer than wide.
DRUM = [(-0.088, 0.070), (-0.066, 0.108), (-0.030, 0.130), (0.012, 0.132), (0.048, 0.116), (0.078, 0.082), (0.094, 0.044)]
LONG = 1.10
N = 24


def round_(r, n=N):
    return [(r * math.cos(t), LONG * r * math.sin(t)) for t in (2 * math.pi * (j + 0.5) / n for j in range(n))]


def drum(grow=0.0, rows=DRUM):
    return loft(WZ(), [(z + grow * z / 0.09, round_(r + grow)) for z, r in rows])


def build(k):
    body(Local(k, "SkitterBody"))
    thigh(Local(k, "SkitterThigh"))
    shin(Local(k, "SkitterShin"))


def ring(z, r, h, zone, p, inner=0.012):
    """A band round the drum's middle."""
    p.add(cut(loft(WZ(), [(z - h, round_(r)), (z + h, round_(r))]), loft(WZ(), [(z - 2 * h, round_(r - inner)), (z + 2 * h, round_(r - inner))])),
          zone)


def body(p):
    p.add(drum(), "hull")
    # the seam: two flanges with the light between them, held by lugs with a bolt in each
    ring(0.020, 0.1420, 0.0045, "gunmetal", p)
    ring(-0.016, 0.1420, 0.0045, "gunmetal", p)
    ring(0.002, 0.1370, 0.0105, "sensor", p, 0.010)
    for i in range(10):
        a = 2 * math.pi * (i + 0.5) / 10
        o = Vector((math.cos(a), -LONG * math.sin(a), 0.0))
        n = Vector((math.cos(a) * LONG, -math.sin(a), 0.0)).normalized()
        L = Frame(o * 0.1385 + Vector((0, 0, 0.002)), n, Z, n.cross(Z))
        p.add(box(L, (0.0, 0.0, 0.0), (0.0065, 0.0215, 0.0065), bevel=0.0012), "gunmetal")
        p.bolt(L.p(0.0065, 0.018, 0), n, 0.0036, 0.0018)
        p.bolt(L.p(0.0065, -0.018, 0), n, 0.0036, 0.0018)
    # yellow plates over the top, a gap at every seam, the front one striped
    for i in range(6):
        a0, a1 = math.radians(60 * i + 4.5), math.radians(60 * i + 55.5)
        am = (a0 + a1) / 2
        wedge = [(0.056 * math.cos(a0), 0.056 * math.sin(a0)), (0.3 * math.cos(a0), 0.3 * math.sin(a0)),
                 (0.36 * math.cos(am), 0.36 * math.sin(am)), (0.3 * math.cos(a1), 0.3 * math.sin(a1)),
                 (0.056 * math.cos(a1), 0.056 * math.sin(a1))]
        pl = keep(drum(0.0055), prism(WZ(), wedge, 0.031, 0.2)).bevel(0.0016, 1, 40.0)
        p.add(pl, "hazard" if i in (1, 4) else "paint" if i in (0, 2) else "hull" if i == 3 else "paint")
    # straps with rivets over the seams between the plates
    for i in range(6):
        a = math.radians(60 * i)
        o = Vector((math.cos(a), -LONG * math.sin(a), 0.0))
        for r, z in ((0.121, 0.0445), (0.104, 0.0625), (0.083, 0.0800)):
            p.bolt(o * r + Vector((0, 0, z)), o + Z * 1.1, 0.0040, 0.0044, "steel")
    # hoses from the drum into the front and back mounts
    for sg in (1, -1):
        p.cable([fwd(0.098, sg * 0.062, -0.040), fwd(0.128, sg * 0.066, -0.052), fwd(0.136, sg * 0.090, -0.062), fwd(0.112, sg * 0.104, -0.060)],
                0.0050, "leather", sym=True, n=7, steps=3)
    # the hatch on top, a small light in it
    p.add(cyl(WZ(), 0.080, 0.1020, 0.043, 20, bevel=0.003), "gunmetal")
    p.add(cyl(WZ(), 0.100, 0.1055, 0.026, 18), "graphite")
    p.add(cyl(WZ(), 0.1045, 0.1085, 0.0185, 16, bevel=0.0012), "sensor")
    for i in range(6):
        a = 2 * math.pi * i / 6
        p.bolt(fwd(0.035 * math.cos(a), 0.035 * math.sin(a), 0.102), Z, 0.0036, 0.002)
    # the contact horns: a collar, a bare rod, a red-orange cap
    for x, f, tilt, l in ((0.066, 0.066, 34, 0.070), (0.078, -0.044, 40, 0.076), (0.0, -0.100, 38, 0.084)):
        for sg in ((1, -1) if x else (1,)):
            d = Vector((sg * x, -f, 0.0)).normalized()
            t = math.radians(tilt)
            n = (Z * math.cos(t) + d * math.sin(t)).normalized()
            s = n.cross(X if abs(n.x) < 0.8 else Z).normalized()
            H = Frame(fwd(sg * x, f, 0.066), n, s, n.cross(s))
            p.add(cyl(H, -0.010, 0.022, 0.0200, 14, rb=0.0165, bevel=0.002), "gunmetal")
            p.add(cyl(H, 0.015, l - 0.022, 0.0095, 10), "steel")
            p.add(tube(H, 0.028, 0.034, 0.0120, 0.0080, 12), "graphite")
            p.add(cyl(H, l - 0.030, l - 0.012, 0.0150, 14, bevel=0.0012), "cell")
            p.add(sphere(H.p(l - 0.012, 0, 0), 0.0135, 12, 6), "cell")
    # the eye: a welded housing, the lamp, a cage of bars over it
    E = Frame(fwd(0, 0.115, 0.006), FRONT, X, Z)
    p.add(tube(E, 0.0, 0.062, 0.0520, 0.0400, 24), "hull")
    p.add(tube(E, 0.050, 0.069, 0.0550, 0.0390, 24), "gunmetal")
    p.add(cyl(E, 0.030, 0.0560, 0.0405, 20), "graphite")
    p.add(cyl(E, 0.054, 0.0625, 0.0330, 20, rb=0.0260), "sensor")
    for v in (-0.017, 0.017):
        p.add(rod(E.p(0.0700, -0.046, v), E.p(0.0700, 0.046, v), 0.0034, 8), "steel")
    p.add(rod(E.p(0.0715, 0.0, -0.046), E.p(0.0715, 0.0, 0.046), 0.0034, 8), "steel")
    # clamps under the eye: what it latches on with
    jaw = [(0.120, -0.052), (0.178, -0.058), (0.226, -0.082), (0.236, -0.104), (0.214, -0.092), (0.176, -0.084), (0.124, -0.082)]
    p.add(prism(WX(), jaw, 0.020, 0.031).bevel(0.0018, 1, 30.0), "steel", True)
    p.add(wbox(0.0, 0.122, -0.066, 0.040, 0.018, 0.015, ch=0.004, bevel=0.002), "gunmetal")
    # the charge under it, in its cradle
    p.add(cyl(WZ(), -0.112, -0.080, 0.064, 22, rb=0.074, bevel=0.004), "cell")
    p.add(tube(WZ(), -0.094, -0.082, 0.0800, 0.066, 24), "gunmetal")
    for x in (-0.030, 0.030):
        p.add(wbox(x, 0.0, -0.1135, 0.0055, 0.070, 0.0045, bevel=0.0012), "gunmetal")
    # the leg mounts: two cheeks each, a hose into the drum
    for x, f in ((0.13, 0.12), (0.16, 0.0), (0.13, -0.12)):
        c = fwd(x, f, -0.05)
        for d in (-0.0215, 0.0215):
            p.add(prism(WY(fwd(0, f + d, 0)), [(0.070, -0.066), (x + 0.004, -0.070), (x + 0.018, -0.058), (x + 0.018, -0.042),
                                              (x + 0.004, -0.030), (0.070, -0.012)], -0.0038, 0.0038).bevel(0.0012, 1, 30.0), "hull", True)
            p.bolt(c + Vector((0, -d - (0.0038 if d > 0 else -0.0038), 0)), FRONT * (1 if d > 0 else -1), 0.0068, 0.0024, sym=True)
        p.add(wbox(x - 0.040, f, -0.047, 0.024, 0.020, 0.013, ch=0.003, bevel=0.0015), "gunmetal", True)
    # the back: a vent and two feelers
    for i in range(3):
        p.add(wbox(0.0, -0.1405 + 0.0060 * i, -0.036 - 0.0125 * i, 0.034, 0.010, 0.0026, bevel=0.0008), "gunmetal")
    p.add(rod(fwd(0.052, 0.110, 0.060), fwd(0.082, 0.205, 0.112), 0.0030, 7), "steel", True)
    p.add(rod(fwd(0.0785, 0.194, 0.106), fwd(0.0835, 0.210, 0.1145), 0.0055, 8), "cell", True)


def limb():
    """Axis 0 down the limb, axis 1 front (the hinges lie along it), axis 2 out and up."""
    return Frame((0, 0, 0), -Z, FRONT, X)


def across(d=0.0, o=0.0):
    """Along the hinge, about a point `d` down the limb and `o` outward."""
    return WY(fwd(o, 0, -d))


def thigh(p):
    T = limb()
    p.add(cyl(across(), -0.0165, 0.0165, 0.0185, 18, bevel=0.002), "gunmetal")
    rows = [(0.012, 0.0125, 0.0120, 0.004, 0.0, 0.002), (0.045, 0.0165, 0.0165, 0.005, 0.0, 0.003), (0.100, 0.0140, 0.0130, 0.004, 0.0, 0.001),
            (0.116, 0.0120, 0.0110, 0.003, 0.0, 0.0)]
    sh = plate(T, rows, bevel=0.002)
    sh = cut(sh, prism(lay(T, 1), [(-0.004, 0.052), (0.008, 0.052), (0.007, 0.090), (-0.004, 0.090)], -0.1, 0.1))
    p.add(sh, "hull")
    p.add(over(T, rows, [(0.022, -0.009), (0.034, -0.012), (0.092, -0.009), (0.092, 0.009), (0.034, 0.012), (0.022, 0.009)], 2, 0.0040,
               bevel=0.0012), "paint")
    p.piston(T.p(0.022, 0.0, -0.0190), T.p(0.118, 0.0, -0.0150), 0.0062)
    p.add(cyl(across(THIGH), -0.0215, 0.0215, 0.0175, 18, bevel=0.002), "graphite")
    for s in (1, -1):
        p.add(tube(across(THIGH), *sorted((s * 0.0170, s * 0.0240)), 0.0200, 0.0110, 18), "hull")
        p.bolt(fwd(0, s * 0.0215, -THIGH), FRONT * s, 0.0068, 0.0040)


def shin(p):
    T = limb()
    rows = [(0.016, 0.0120, 0.0120, 0.004, 0.0, 0.003), (0.048, 0.0150, 0.0150, 0.005, 0.0, 0.005), (0.098, 0.0100, 0.0105, 0.003, 0.0, 0.002),
            (0.110, 0.0090, 0.0090, 0.003, 0.0, 0.0)]
    p.add(cyl(across(), -0.0160, 0.0160, 0.0125, 14), "graphite")
    sh = plate(T, rows, bevel=0.002)
    sh = cut(sh, box(T, (0.080, 0.0, 0.03), (0.0010, 0.05, 0.02)))
    p.add(sh, "hull")
    p.add(over(T, rows, [(0.026, -0.008), (0.044, -0.011), (0.074, -0.008), (0.074, 0.008), (0.044, 0.011), (0.026, 0.008)], 2, 0.0040,
               bevel=0.0012), "hazard")
    p.piston(T.p(0.014, 0.0, -0.0150), T.p(0.104, 0.0, -0.0085), 0.0050)
    # a bare steel spike in a socket
    p.add(cyl(T, 0.100, 0.116, 0.0135, 14, rb=0.0120, bevel=0.0015), "gunmetal")
    p.add(cyl(T, 0.112, SHIN, 0.0095, 10, rb=0.0012), "steel")
