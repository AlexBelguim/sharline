"""A1, the android: the slim white frame of the user's harbour picture (2026-12-21, DIRECTION_LOG 78 and 79), built to
the standard of the Lisle uplink pod (`assets/props/house_pods`): smooth curved shells of glazed bone white over dark
joints, a painted, glossy finish instead of flat colours.

A low rounded helmet over a black glass visor, an orange ear puck each side. A slim chest shell with a small lit core,
round shoulder caps with a teal dot, a dark ribbed waist, white hip shells. Slender limbs: white shells over dark
cores, exposed dark knees with an orange disc, a dark strut down the back of each shin, white trainers on orange
soles. A big soft olive field pack on the back: a main bag, a lid, a rear pocket, side pouches, tan straps and a
teal strip light.

The clavicles are 4.5 cm longer than Rain's and the arms 7 cm longer, so the arms hang clear of the chest and both
hands reach a rifle held a little out from it (frames.ron `gun_offset`).

Every coordinate is in metres on the frame's rest skeleton (Rain's T-pose with those edits, 1.70 m, facing -Y, the
robot's RIGHT at -X); the left side is drawn and mirrored. `front` coordinates in the WX/WZ frames point to -Y.
"""
import math

from mathutils import Vector

import robot_lib as R
from robot_lib import WX, WY, WZ, Frame, box, crect, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y

PREFIX = "A1"
LOD1_TRIS = 9000
EMIT_STRENGTH = 2.5
SKELETON = {"clavicle": 0.045, "upperarm": 0.03, "lowerarm": 0.04}
CONCEPT = str(R.REPO / "art" / "briefs" / "player_robots" / "painted" / "A_android_turnaround_s13.jpg")
HERO = ("Jog_F", 0.3, (-0.8, -1.0, 0.22))
UV_WEIGHTS = {"head": 2.2, "spine_03": 1.3, "hand_l": 1.3, "hand_r": 1.3}

PALETTE = {
    # glazed bone white: smooth, a little shine, few chips
    "white": dict(color=(0.74, 0.71, 0.64), rough=0.34, metal=0.0, wear=0.16, vary=0.015),
    "white_dk": dict(color=(0.5, 0.48, 0.44), rough=0.4, metal=0.0, wear=0.16, vary=0.02),
    # the visor: black glass
    "visor": dict(color=(0.012, 0.014, 0.018), rough=0.1, metal=0.0, wear=0.0, vary=0.0),
    "orange": dict(color=(0.8, 0.17, 0.012), rough=0.42, metal=0.0, wear=0.12, vary=0.02),
    "sole": dict(color=(0.52, 0.17, 0.03), rough=0.7, metal=0.0, wear=0.2, vary=0.03),
    "olive": dict(color=(0.2, 0.235, 0.075), rough=0.86, metal=0.0, wear=0.1, vary=0.05),
    "olive_dk": dict(color=(0.115, 0.14, 0.045), rough=0.88, metal=0.0, wear=0.1, vary=0.05),
    "strap": dict(color=(0.3, 0.17, 0.07), rough=0.75, metal=0.0, wear=0.12, vary=0.05),
    "graphite": dict(color=(0.024, 0.026, 0.03), rough=0.5, metal=0.3, wear=0.04, vary=0.06),
    "gunmetal": dict(color=(0.12, 0.123, 0.13), rough=0.34, metal=0.45, wear=0.06, vary=0.06),
    "rubber": dict(color=(0.022, 0.022, 0.024), rough=0.88, metal=0.0, wear=0.0, vary=0.0),
    "glow": dict(color=(0.2, 0.85, 0.78), rough=0.2, metal=0.0, wear=0.0, vary=0.0, emit=(0.25, 1.0, 0.86)),
}
# A clean glaze: no brush strokes, soft tone, thin edge lights, a few dark chips, dust toward the feet.
LOOK = dict(
    edge=0.22, edge_lift=1.15, edge_power=1.2, chip_color=(0.06, 0.055, 0.05, 1.0), chip_rim=0.3, chip_scale=46.0,
    rust=0.1, stain_color=(0.42, 0.3, 0.19, 1.0), stain_max=0.34, dirt_height=0.42, brush=0.0, brush_rough=0.03, brush_scale=2.0,
    blot=0.07, ao_floor=0.6, ao_distance=0.09, lit_base=0.93, lit_gain=0.04, stripes=False,
)
SOCKETS = {
    # The pack's back face (the jetpack mount).
    "Back": ("spine_03", (0.0, 0.225, 1.28)),
}


# ------------------------------------------------------------------------------------------------ smooth shells
def se(a, b, n=20, p=2.6, o1=0.0, o2=0.0, bneg=None):
    """A superellipse section (half sizes a, b; `bneg` for the negative side of axis 2), counter-clockwise. p = 2
    is an ellipse; higher is boxier."""
    bneg = b if bneg is None else bneg
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        c, s = math.cos(t), math.sin(t)
        u = math.copysign(abs(c) ** (2.0 / p), c)
        v = math.copysign(abs(s) ** (2.0 / p), s)
        pts.append((o1 + a * u, o2 + (b if s >= 0 else bneg) * v))
    return pts


def spline(stations, steps=4):
    """Stations (rows of numbers) made dense with a Catmull-Rom curve through them."""
    v = [tuple(float(x) for x in s) for s in stations]
    out = []
    for i in range(len(v) - 1):
        a, b, c, d = v[max(0, i - 1)], v[i], v[i + 1], v[min(i + 2, len(v) - 1)]
        for j in range(steps):
            t = j / steps
            out.append(tuple(
                bb + 0.5 * t * (cc - aa + t * (2 * aa - 5 * bb + 4 * cc - dd + t * (3 * (bb - cc) + dd - aa)))
                for aa, bb, cc, dd in zip(a, b, c, d)))
    out.append(v[-1])
    return out


def norm(st):
    """A station (c0, a, b[, o1, o2[, bneg]]) with every number given."""
    st = tuple(st)
    c0, a, b = st[0], st[1], st[2]
    o1 = st[3] if len(st) > 3 else 0.0
    o2 = st[4] if len(st) > 4 else 0.0
    bneg = st[5] if len(st) > 5 else b
    return (c0, a, b, o1, o2, bneg)


def dense(stations, steps=4):
    rows = spline([norm(s) for s in stations], steps)
    # a curve through shrinking stations can dip under zero at a tip
    return [(c0, max(a, 0.002), max(b, 0.002), o1, o2, max(bn, 0.002)) for c0, a, b, o1, o2, bn in rows]


def org(F, stations, n=20, p=2.6, steps=4):
    """A smooth shell through stations (c0, a, b[, o1, o2[, bneg]]) along the frame's axis 0."""
    return loft(F, [(c0, se(a, b, n, p, o1, o2, bn)) for c0, a, b, o1, o2, bn in dense(stations, steps)])


def at(stations, c0, steps=4):
    """A shell's station at `c0` along it."""
    rows = dense(stations, steps)
    if c0 <= rows[0][0]:
        return rows[0]
    for r0, r1 in zip(rows, rows[1:]):
        if r0[0] <= c0 <= r1[0]:
            t = (c0 - r0[0]) / max(r1[0] - r0[0], 1e-9)
            return tuple(u + (v - u) * t for u, v in zip(r0, r1))
    return rows[-1]


def lens(c, r, scale, n=16, rings=8):
    """A flattened sphere at a world point: a painted mark, a lamp, a pad."""
    return sphere(c, r, n, rings, scale=scale)


def wbox(x, f, z, hx, hf, hz, ch=0.0, bevel=0.0, segs=2):
    """A world box: centre (x, front, z), half sizes; `front` points to -Y."""
    return box(WX(), (x, f, z), (hx, hf, hz), ch=ch, bevel=bevel, segs=segs)


def fwd(p):
    """A world point given as (x, front, z)."""
    return Vector((p[0], -p[1], p[2]))


def build(k):
    torso(k)
    pack(k)
    waist(k)
    pelvis(k)
    head(k)
    arms(k)
    legs(k)
    k.hand(z_palm="graphite", z_back="gunmetal", z_finger="graphite", z_knuckle="gunmetal", width=1.0)


# ------------------------------------------------------------------------------------------------ torso
# z, half width, front radius, x offset, forward offset, back radius
CHEST = [
    (1.150, 0.070, 0.050, 0.0, 0.018, 0.046),
    (1.185, 0.106, 0.078, 0.0, 0.022, 0.066),
    (1.240, 0.130, 0.100, 0.0, 0.026, 0.078),
    (1.300, 0.144, 0.108, 0.0, 0.028, 0.086),
    (1.350, 0.148, 0.102, 0.0, 0.026, 0.088),
    (1.395, 0.128, 0.082, 0.0, 0.020, 0.078),
    (1.422, 0.090, 0.056, 0.0, 0.016, 0.056),
    (1.432, 0.050, 0.030, 0.0, 0.014, 0.030),
]


def cf(z):
    """The chest's front face at height z (front coordinate)."""
    s = at(CHEST, z)
    return s[4] + s[2]


def cb(z):
    """The chest's back face at height z (front coordinate, negative)."""
    s = at(CHEST, z)
    return s[4] - s[5]


def torso(k):
    b = "spine_03"
    k.add(org(WZ(), CHEST, n=24, p=3.0), b, "white", mirror=False)
    # The collar the neck stands in.
    k.add(tube(WZ(), 1.415, 1.445, 0.062, 0.03, 18, 0.0, 0.014), b, "graphite", mirror=False)
    # The core light: a dark window in the chest with a lit lens in it.
    k.add(lens(fwd((0.0, cf(1.33) - 0.006, 1.33)), 0.034, (1.0, 0.3, 0.72)), b, "graphite", mirror=False)
    k.add(lens(fwd((0.0, cf(1.33) + 0.001, 1.33)), 0.013, (1.0, 0.35, 1.0), 12, 6), b, "glow", mirror=False)
    # A dark seam across the chest under it and a small orange tag on the left breast.
    s = at(CHEST, 1.262)
    k.add(loft(WZ(), [(z, se(s[1] + 0.0016, s[2] + 0.0016, 24, 3.0, s[3], s[4], s[5] + 0.0016))
                      for z in (1.259, 1.265)]), b, "graphite", mirror=False)
    k.add(wbox(0.078, cf(1.375) - 0.002, 1.372, 0.02, 0.004, 0.007, bevel=0.0012), b, "orange", lod1=False,
          mirror=False)
    # Two small vents low on the right side of the chest.
    for i in range(3):
        k.add(wbox(-0.07, cf(1.215) - 0.003, 1.205 + i * 0.012, 0.02, 0.004, 0.003, bevel=0.001), b, "graphite",
              lod1=False, mirror=False)


# ------------------------------------------------------------------------------------------------ the pack
def pack(k):
    b = "spine_03"
    pc = cb(1.3) - 0.082  # the bag's centre, behind the back
    # Shoulder straps down the chest's front, a buckle on each.
    zs = (1.205, 1.25, 1.3, 1.35, 1.395, 1.418)
    k.add_sym(loft(WZ(), [(z, crect(0.015, 0.0045, 0.0, 0.092 - (z - 1.205) * 0.16, cf(z) + 0.0015)) for z in zs]),
              b, "olive_dk")
    k.add_sym(wbox(0.088, cf(1.23) + 0.004, 1.232, 0.018, 0.005, 0.009, bevel=0.002), b, "gunmetal", lod1=False)
    # A waist strap round the lower chest.
    s = at(CHEST, 1.196)
    k.add(loft(WZ(), [(z, se(s[1] + 0.003, s[2] + 0.003, 24, 3.0, s[3], s[4], s[5] + 0.003))
                      for z in (1.186, 1.206)]), b, "olive_dk", mirror=False)
    # The frame plate against the back.
    k.add(wbox(0.0, cb(1.3) - 0.008, 1.285, 0.09, 0.014, 0.13, ch=0.02, bevel=0.004), b, "graphite", mirror=False)
    # The main bag: soft, round-cornered, a little fuller low down.
    bag = [(1.060, 0.060, 0.034, 0.0, pc), (1.085, 0.104, 0.066, 0.0, pc), (1.160, 0.122, 0.080, 0.0, pc),
           (1.300, 0.120, 0.078, 0.0, pc), (1.400, 0.112, 0.072, 0.0, pc), (1.445, 0.090, 0.056, 0.0, pc),
           (1.458, 0.050, 0.030, 0.0, pc)]
    k.add(org(WZ(), bag, n=24, p=3.4), b, "olive", mirror=False)
    # The lid over its top, a little wider than the bag.
    lid = [(1.392, 0.118, 0.076, 0.0, pc), (1.404, 0.125, 0.083, 0.0, pc), (1.44, 0.12, 0.08, 0.0, pc),
           (1.468, 0.094, 0.06, 0.0, pc), (1.478, 0.05, 0.03, 0.0, pc)]
    k.add(org(WZ(), lid, n=24, p=3.4), b, "olive_dk", mirror=False)
    rear = pc - 0.08
    # The rear pocket and its flap.
    pocket = [(1.098, 0.05, 0.016, 0.0, rear), (1.115, 0.084, 0.036, 0.0, rear), (1.2, 0.09, 0.04, 0.0, rear),
              (1.275, 0.086, 0.036, 0.0, rear), (1.292, 0.05, 0.016, 0.0, rear)]
    k.add(org(WZ(), pocket, n=20, p=3.4), b, "olive_dk", mirror=False)
    flap = [(1.236, 0.086, 0.041, 0.0, rear), (1.248, 0.092, 0.044, 0.0, rear), (1.286, 0.09, 0.04, 0.0, rear),
            (1.298, 0.05, 0.018, 0.0, rear)]
    k.add(org(WZ(), flap, n=20, p=3.4), b, "olive", mirror=False)
    # Two tan straps down the back with buckles, and loops along the bag's sides.
    for x in (0.052, -0.052):
        k.add(wbox(x, rear - 0.04, 1.345, 0.011, 0.004, 0.1, bevel=0.0015), b, "strap", lod1=False, mirror=False)
        k.add(wbox(x, rear - 0.045, 1.292, 0.015, 0.004, 0.011, bevel=0.002), b, "gunmetal", lod1=False,
              mirror=False)
        k.add(wbox(x, rear - 0.045, 1.168, 0.011, 0.0035, 0.05, bevel=0.0015), b, "strap", lod1=False,
              mirror=False)
    # The teal strip light on the lid's back.
    k.add(wbox(0.0, pc - 0.079, 1.428, 0.032, 0.006, 0.011, bevel=0.002), b, "graphite", mirror=False)
    k.add(wbox(0.0, pc - 0.084, 1.428, 0.026, 0.003, 0.006, bevel=0.001), b, "glow", mirror=False)
    # Side pouches, a compression strap over each.
    pouch = [(1.105, 0.016, 0.026, 0.128, pc), (1.122, 0.032, 0.048, 0.128, pc), (1.22, 0.034, 0.05, 0.128, pc),
             (1.262, 0.03, 0.044, 0.128, pc), (1.276, 0.014, 0.022, 0.128, pc)]
    k.add_sym(org(WZ(), pouch, n=16, p=3.2), b, "olive_dk")
    k.add_sym(wbox(0.163, pc, 1.2, 0.003, 0.046, 0.008, bevel=0.001), b, "strap", lod1=False)
    # A grab handle on top.
    k.add(tube(Frame((0.0, -pc, 1.474), Y, X, Z), -0.006, 0.006, 0.03, 0.022, 14), b, "strap", lod1=False,
          mirror=False)


# ------------------------------------------------------------------------------------------------ waist
def waist(k):
    # spine_02: a dark ribbed core.
    core2 = [(1.02, 0.078, 0.058, 0.0, 0.018), (1.08, 0.084, 0.064, 0.0, 0.02), (1.15, 0.09, 0.068, 0.0, 0.02),
             (1.2, 0.094, 0.07, 0.0, 0.02)]
    k.add(org(WZ(), core2, n=20, p=2.6), "spine_02", "graphite", mirror=False)
    for z in (1.062, 1.098, 1.134):
        s = at(core2, z)
        k.add(loft(WZ(), [(zz, se(s[1] + 0.006, s[2] + 0.006, 20, 2.6, s[3], s[4])) for zz in (z - 0.008, z + 0.008)]),
              "spine_02", "rubber", lod1=False, mirror=False)
    # spine_01: the core down into the hips, two pistons at its sides.
    core1 = [(0.9, 0.076, 0.058, 0.0, 0.018), (0.97, 0.08, 0.06, 0.0, 0.018), (1.05, 0.08, 0.06, 0.0, 0.018)]
    k.add(org(WZ(), core1, n=20, p=2.6), "spine_01", "graphite", mirror=False)
    k.add_sym(rod((0.07, 0.0, 0.965), (0.076, 0.0, 1.06), 0.009, 10), "spine_01", "gunmetal", lod1=False)


# ------------------------------------------------------------------------------------------------ pelvis
def pelvis(k):
    b = "pelvis"
    hips = [(0.80, 0.046, 0.05, 0.0, 0.018), (0.83, 0.086, 0.078, 0.0, 0.02), (0.88, 0.116, 0.09, 0.0, 0.022),
            (0.93, 0.124, 0.09, 0.0, 0.022), (0.965, 0.108, 0.078, 0.0, 0.02), (0.98, 0.07, 0.05, 0.0, 0.018)]
    k.add(org(WZ(), hips, n=24, p=2.8), b, "white", mirror=False)
    # A dark belt line, a codpiece plate and a small orange tag.
    s = at(hips, 0.945)
    k.add(loft(WZ(), [(z, se(s[1] + 0.0016, s[2] + 0.0016, 24, 2.8, s[3], s[4])) for z in (0.94, 0.95)]), b,
          "graphite", mirror=False)
    k.add(lens(fwd((0.0, 0.094, 0.855)), 0.04, (0.8, 0.4, 1.0), 14, 8), b, "graphite", mirror=False)
    k.add(wbox(0.062, 0.105, 0.905, 0.014, 0.004, 0.006, bevel=0.001), b, "orange", lod1=False, mirror=False)


# ------------------------------------------------------------------------------------------------ head
# z, half width, front radius, x offset, forward offset, back radius: the helmet shell (a low cap, its brim over the
# visor, its back down to the nape)
HELMET = [
    (1.500, 0.050, 0.004, 0.0, 0.004, 0.070),
    (1.530, 0.080, 0.016, 0.0, 0.006, 0.100),
    (1.570, 0.096, 0.040, 0.0, 0.010, 0.114),
    (1.604, 0.102, 0.086, 0.0, 0.014, 0.118),
    (1.628, 0.103, 0.118, 0.0, 0.016, 0.118),
    (1.660, 0.097, 0.114, 0.0, 0.016, 0.110),
    (1.686, 0.076, 0.088, 0.0, 0.014, 0.086),
    (1.700, 0.036, 0.042, 0.0, 0.012, 0.042),
]


def head(k):
    # The neck: a slim dark column with two pistons.
    k.add(cyl(Frame((0.0, 0.012, 1.36), Z, X, FRONT_), 0.0, 0.13, 0.027, 14, bevel=0.003), "neck_01", "graphite",
          mirror=False)
    k.add(tube(WZ(), 1.44, 1.452, 0.036, 0.02, 14, 0.0, 0.012), "neck_01", "gunmetal", lod1=False, mirror=False)
    k.add_sym(rod((0.03, 0.02, 1.4), (0.04, 0.03, 1.5), 0.007, 8), "neck_01", "gunmetal", lod1=False)
    b = "head"
    # The dark inner head under the shell, and the jaw.
    inner = [(1.478, 0.03, 0.03, 0.0, 0.03), (1.5, 0.062, 0.062, 0.0, 0.03), (1.56, 0.086, 0.088, 0.0, 0.024),
             (1.62, 0.09, 0.09, 0.0, 0.02), (1.66, 0.07, 0.07, 0.0, 0.018)]
    k.add(org(WZ(), inner, n=20, p=2.3), b, "graphite", mirror=False)
    # The visor: black glass round the face, a thin lit line across it.
    k.add(sphere(fwd((0.0, 0.05, 1.566)), 0.092, 24, 14, scale=(0.96, 0.82, 0.62)), b, "visor", mirror=False)
    k.add(wbox(0.0, 0.1235, 1.572, 0.03, 0.003, 0.0032, bevel=0.001), b, "glow", lod1=True, mirror=False)
    # The helmet shell.
    k.add(org(WZ(), HELMET, n=28, p=2.3, steps=5), b, "white", mirror=False)
    # A dark seam round the crown and a small orange tag on the brow.
    s = at(HELMET, 1.652, 5)
    k.add(loft(WZ(), [(z, se(s[1] + 0.0014, s[2] + 0.0014, 28, 2.3, s[3], s[4], s[5] + 0.0014))
                      for z in (1.6495, 1.6545)]), b, "graphite", lod1=False, mirror=False)
    k.add(wbox(0.046, 0.124, 1.64, 0.014, 0.004, 0.005, bevel=0.001), b, "orange", lod1=False, mirror=False)
    # The ear pucks: a dark housing, an orange cap, a bolt.
    Ef = Frame((0.09, -0.012, 1.572), X, FRONT_, Z)
    k.add_sym(cyl(Ef, 0.0, 0.022, 0.036, 20, bevel=0.004), b, "graphite")
    k.add_sym(cyl(Ef, 0.02, 0.027, 0.022, 18, bevel=0.002), b, "orange")
    k.add_sym(cyl(Ef, 0.026, 0.03, 0.008, 10), b, "gunmetal", lod1=False)
    # A short aerial behind the left ear.
    k.add(rod((0.09, 0.05, 1.6), (0.096, 0.065, 1.71), 0.004, 8), b, "graphite", lod1=False, mirror=False)


# ------------------------------------------------------------------------------------------------ arms
def arms(k):
    b = "upperarm_l"
    U = k.bone_frame(b)
    Uh = k.head(b)
    Lu = k.length(b)
    # The shoulder: a dark ball in the socket, a round white cap that rides the arm, a teal dot on its outer face.
    k.add(sphere(Uh, 0.05, 16, 10), "clavicle_l", "graphite")
    k.add(sphere(Uh + Vector((0.008, 0.0, 0.006)), 0.066, 20, 12, scale=(1.0, 1.0, 0.94)), b, "white")
    k.add(lens(Uh + Vector((0.03, 0.0, 0.062)), 0.011, (1.0, 1.0, 0.35), 12, 6), b, "glow", lod1=False)
    # The upper arm: a dark core in a white shell.
    k.add(cyl(U, 0.02, Lu - 0.01, 0.03, 14), b, "graphite")
    up = [(0.045, 0.03, 0.03), (0.07, 0.05, 0.05), (0.13, 0.052, 0.051), (Lu - 0.09, 0.046, 0.045),
          (Lu - 0.048, 0.04, 0.039), (Lu - 0.036, 0.024, 0.024)]
    k.add(org(U, up, n=18, p=2.5), b, "white")
    # Elbow: a dark ball and a hinge with a grey cap each side.
    lb = "lowerarm_l"
    Lh = k.head(lb)
    L = k.bone_frame(lb)
    Ll = k.length(lb)
    k.add(sphere(Lh, 0.038, 16, 10), lb, "graphite")
    k.add(cyl(Frame(Lh, L.a[2], L.a[0], L.a[1]), -0.044, 0.044, 0.03, 18, bevel=0.004), lb, "graphite")
    k.add(cyl(Frame(Lh, L.a[2], L.a[0], L.a[1]), -0.048, 0.048, 0.016, 12, bevel=0.002), lb, "gunmetal", lod1=False)
    # The forearm shell, fuller below the elbow, and a dark channel along its underside.
    lo = [(0.034, 0.024, 0.024), (0.055, 0.044, 0.044), (0.11, 0.052, 0.05), (0.19, 0.047, 0.045),
          (Ll - 0.05, 0.04, 0.039), (Ll - 0.024, 0.036, 0.035), (Ll - 0.014, 0.022, 0.022)]
    k.add(org(L, lo, n=18, p=2.5), lb, "white")
    k.add(rod(L.p(0.06, 0.0, -0.047), L.p(Ll - 0.05, 0.0, -0.039), 0.008, 8), lb, "graphite", lod1=False)
    k.add(box(L, (0.13, 0.0, 0.049), (0.022, 0.012, 0.003), bevel=0.001), lb, "orange", lod1=False)
    # Wrist cuff on the twist bone.
    k.add(loft(L, [(Ll - 0.022, se(0.036, 0.036, 16, 2.5)), (Ll + 0.004, se(0.032, 0.032, 16, 2.5))]),
          "lowerarm_twist_01_l", "graphite")


# ------------------------------------------------------------------------------------------------ legs
def legs(k):
    b = "thigh_l"
    T = k.bone_frame(b)
    Th = k.head(b)
    # The hip ball, then the thigh: a white shell, fuller toward the hip, tapering to the knee.
    k.add(sphere(Th, 0.056, 16, 10), b, "graphite")
    th = [(0.02, 0.04, 0.04, 0.0, 0.0), (0.06, 0.07, 0.066, 0.004, 0.004), (0.14, 0.076, 0.07, 0.006, 0.004),
          (0.24, 0.066, 0.06, 0.004, 0.002), (0.32, 0.054, 0.05, 0.002, 0.0), (0.352, 0.044, 0.042, 0.0, 0.0),
          (0.364, 0.026, 0.026, 0.0, 0.0)]
    k.add(org(T, th, n=20, p=2.5), b, "white")
    # The orange mark on the thigh's outer side.
    s = at(th, 0.17)
    k.add(lens(T.p(0.17, s[3], s[4] + s[2] - 0.0035), 0.05, (0.2, 0.52, 1.0), 14, 8), b, "orange")
    # Knee: an exposed dark hinge, an orange disc outside, a grey one inside, a small white cap in front.
    cb_ = "calf_l"
    C = k.bone_frame(cb_)
    Kh = k.head(cb_)
    K = Frame(Kh, X, FRONT_, Z)
    k.add(cyl(K, -0.046, 0.05, 0.04, 18, bevel=0.004), cb_, "graphite")
    k.add(cyl(K, 0.048, 0.058, 0.03, 18, bevel=0.003), cb_, "orange")
    k.add(cyl(K, 0.056, 0.062, 0.011, 10), cb_, "gunmetal", lod1=False)
    k.add(cyl(K, -0.054, -0.044, 0.03, 16, bevel=0.003), cb_, "gunmetal")
    k.add(lens(Kh + FRONT_ * 0.036, 0.04, (0.85, 0.5, 1.15), 14, 8), cb_, "white")
    # Two links from the thigh's back down to the knee.
    for dx in (0.022, -0.022):
        k.add(rod(T.p(0.3, -0.036, dx), T.p(0.375, -0.02, dx), 0.008, 8), b, "gunmetal", lod1=False)
    # The shin: a white shell over the front, a dark strut down the back of the calf.
    sh = [(0.04, 0.026, 0.026, 0.006, 0.0), (0.07, 0.05, 0.05, 0.01, 0.0), (0.13, 0.062, 0.058, 0.012, 0.002),
          (0.22, 0.054, 0.05, 0.01, 0.002), (0.31, 0.043, 0.041, 0.006, 0.0), (0.352, 0.038, 0.037, 0.004, 0.0),
          (0.366, 0.024, 0.024, 0.002, 0.0)]
    k.add(org(C, sh, n=20, p=2.5), cb_, "white")
    k.add(loft(C, [(0.05, se(0.02, 0.022, 12, 3.0, -0.034, 0.0)), (0.2, se(0.022, 0.024, 12, 3.0, -0.04, 0.0)),
                   (0.37, se(0.018, 0.02, 12, 3.0, -0.03, 0.0))]), cb_, "graphite")
    # Ankle: a dark ball and a hinge.
    fb = "foot_l"
    Ah = k.head(fb)
    A = Frame(Ah, X, FRONT_, Z)
    k.add(sphere(Ah, 0.036, 14, 8), fb, "graphite")
    k.add(cyl(A, -0.04, 0.04, 0.024, 14, bevel=0.003), fb, "gunmetal")
    # The trainer: a white upper in two parts (the toes bend on `ball_l`), an orange sole, a dark heel tab.
    cx = Ah.x
    Fy = WY((cx, 0.0, 0.0))
    upper = [(-0.094, 0.022, 0.02, 0.0, 0.046), (-0.08, 0.04, 0.036, 0.0, 0.052), (-0.04, 0.048, 0.046, 0.0, 0.058),
             (0.02, 0.05, 0.044, 0.0, 0.056), (0.07, 0.052, 0.036, 0.0, 0.05), (0.108, 0.053, 0.03, 0.0, 0.046)]
    k.add(org(Fy, upper, n=18, p=2.8), fb, "white")
    toe = [(0.108, 0.053, 0.03, 0.0, 0.046), (0.15, 0.051, 0.026, 0.0, 0.042), (0.185, 0.042, 0.021, 0.0, 0.037),
           (0.203, 0.026, 0.014, 0.0, 0.031), (0.208, 0.012, 0.008, 0.0, 0.028)]
    k.add(org(Fy, toe, n=18, p=2.8), "ball_l", "white")
    sole_a = [(-0.098, 0.0), (0.108, 0.0), (0.108, 0.02), (-0.098, 0.026)]
    k.add(prism(WX(), sole_a, cx - 0.052, cx + 0.052, bevel=0.007), fb, "sole")
    sole_b = [(0.108, 0.0), (0.206, 0.0), (0.211, 0.012), (0.198, 0.02), (0.108, 0.02)]
    k.add(prism(WX(), sole_b, cx - 0.052, cx + 0.052, bevel=0.007), "ball_l", "sole")
    k.add(wbox(cx, -0.092, 0.07, 0.022, 0.006, 0.026, bevel=0.003), fb, "graphite", lod1=False)
    # Laces: three dark bars over the instep.
    for i in range(3):
        k.add(wbox(cx, 0.045 + i * 0.022, 0.091 - i * 0.008, 0.022, 0.004, 0.003, bevel=0.001), fb, "graphite",
              lod1=False)
