"""The dockers: THE STEVEDORE's gang at Lisle Port (design/systems/ENEMIES.md C2). The look is
art/briefs/harbour_boss/dockers.jpg, which the user likes; enemies match the white frame's quality, not its style.

One body, three kits: `lasher` (chain and lashing bars), `tallyman` (hard hat, tally marks), `winchman` (cable winch,
heavier). Dark steel robots in yellow and rust paint under a hi-vis vest, left and right not the same.

They stand on A1's skeleton (Rain's bones with A1's lengths), so they share its clips. Drawn in the T-pose, metres,
facing -Y, the robot's RIGHT at -X; the shape helpers come from `frame_a1.py`. Built by `build_robot.py` through the
small `frame_dk1.py` files.
"""
import math

import bmesh
from mathutils import Vector

import docker_sheets as S_
import frame_a1 as A
import robot_lib as R
from frame_a1 import cable, cut, fwd, keep, org, over, oct_, piston, plate, recess, se, side, skin, wbox, webbing
from robot_lib import WX, WY, WZ, Frame, box, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y
SKELETON = dict(A.SKELETON)

# The machine enemies' port-machinery look (shared with `assets/machines/build_hound.py`): blackened steel, faded crane
# yellow on the outer plates only. `dark`, `grey` and `yellow` take the marks sheets, so they carry no tone change.
PALETTE = {
    "dark": dict(color=(0.047, 0.043, 0.042), rough=0.46, metal=0.40, wear=0.5, vary=0.0),
    "grey": dict(color=(0.092, 0.085, 0.081), rough=0.52, metal=0.2, wear=0.6, vary=0.0),
    "yellow": dict(color=(0.62, 0.265, 0.014), rough=0.52, metal=0.0, wear=0.8, vary=0.0),
    "rust": dict(color=(0.42, 0.085, 0.018), rough=0.7, metal=0.0, wear=0.6, vary=0.08),
    "graphite": dict(color=(0.022, 0.021, 0.022), rough=0.5, metal=0.3, wear=0.05, vary=0.1),
    "gunmetal": dict(color=(0.085, 0.078, 0.076), rough=0.42, metal=0.35, wear=0.15, vary=0.06),
    "steel": dict(color=(0.30, 0.27, 0.25), rough=0.36, metal=0.75, wear=0.1, vary=0.05),
    "chain": dict(color=(0.105, 0.062, 0.042), rough=0.62, metal=0.4, wear=0.3, vary=0.18),
    "vest": dict(color=(0.50, 0.66, 0.035), rough=0.88, metal=0.0, wear=0.0, vary=0.0, pattern=2),
    "reflect": dict(color=(0.36, 0.37, 0.37), rough=0.45, metal=0.0, wear=0.1, vary=0.03),
    "leather": dict(color=(0.115, 0.048, 0.024), rough=0.68, metal=0.0, wear=0.0, vary=0.08, pattern=4),
    "visor": dict(color=(0.010, 0.011, 0.013), rough=0.14, metal=0.0, wear=0.0, vary=0.0),
    "amber": dict(color=(0.95, 0.36, 0.03), rough=0.3, metal=0.0, wear=0.0, vary=0.0, emit=(1.0, 0.36, 0.03)),
}
EMIT_STRENGTH = 3.0
LOD1_TRIS = 9000
UV_WEIGHTS = {"head": 2.2, "spine_03": 1.8, "hand_l": 1.3, "hand_r": 1.3}
HERO = ("Jog_F", 0.3, (-0.8, -1.0, 0.22))


def look(kind):
    """The painted finish of one docker, with its own sheets (`docker_sheets.py`)."""
    d = S_.OUT / kind

    def sheet(name, face, u, v, on="plate", depth=0.0012):
        return dict(image=str(d / f"{name}.png"), height=str(d / f"{name}_h.png"), face=face, u=u, v=v, on=on, depth=depth)

    return dict(
        edge=0.35, edge_lift=1.25, edge_power=1.2, chip_color=(0.085, 0.052, 0.036, 1.0), chip_rim=0.25, chip_scale=22.0,
        chip_metal=0.2, chip_rough=0.15, rust=0.35, rust_edge=0.012, rust_low=0.25, rust_breakup=2.0,
        stain_color=(0.22, 0.085, 0.03, 1.0), stain_max=0.5, dirt_height=0.6, brush=0.2, brush_rough=0.12, brush_scale=2.0,
        blot=0.18, ao_floor=0.42, ao_distance=0.07, lit_base=0.93, lit_gain=0.04, stripes=False, tex=4096, ink=0.8,
        ink_width=0.007, plate_red=((0.045, 0.049), (0.090, 0.094), (0.60, 0.64)),
        sheets=[sheet("marks_side", "side", (-0.26, 0.26), (0.0, 1.76)), sheet("marks_side_l", "side_l", (-0.26, 0.26), (0.0, 1.76)),
                sheet("marks_back", "back", (-0.84, 0.84), (0.0, 1.76)), sheet("marks_front", "front", (-0.84, 0.84), (0.0, 1.76)),
                sheet("marks_top", "top", (-0.84, 0.84), (-0.26, 0.26)),
                sheet("vest_front", "front", (-S_.VEST_X, S_.VEST_X), S_.VEST_Z, "cloth", 0.012),
                sheet("vest_side", "side", (-S_.VEST_F, S_.VEST_F), S_.VEST_Z, "cloth", 0.012)])


SOCKETS = {"Back": ("spine_03", (0.0, 0.245, 1.24))}


# ------------------------------------------------------------------------------------------------ helpers
# What sets the kinds apart on the shared body: which plates are painted (left, right), and how thick the limbs are.
PAINT = {
    "tallyman": dict(thigh=("dark", "dark"), thigh_front=("grey", "dark"), thigh_side=("grey", "grey"), calf=("yellow", "yellow"),
                     calf_front=("yellow", "yellow"), fore=("grey", "grey"), fore_top=("dark", "dark"), elbow=("grey", "grey"),
                     upper=("dark", "grey")),
    "winchman": dict(thigh=("dark", "dark"), thigh_front=("dark", "grey"), thigh_side=("grey", "grey"), calf=("yellow", "yellow"),
                     calf_front=("yellow", "yellow"), fore_top=("yellow", "yellow"), upper=("dark", "dark")),
}
FAT = {"winchman": 1.12}


def hue(k, part, left, right):
    return PAINT.get(k.kind, {}).get(part, (left, right))


def fat(k):
    return FAT.get(k.kind, 1.0)


def bulk(F, s):
    """The bone frame `F` with its two cross axes `s` times as long: all that is drawn in it gets that much thicker."""
    F.a[1], F.a[2] = F.a[1] * s, F.a[2] * s
    return F


def two(k, shape, bone, left, right, lod1=True):
    """A left-side part and its mirror, painted differently: the gang's plates never match."""
    k.add(shape, bone, left, lod1, mirror=False)
    k.add_r(shape, bone, right, lod1)


def one(k, shape_left, bone, right, zone, lod1=True):
    """A part drawn on the left, on one side only."""
    k.add_r(shape_left, bone, zone, lod1) if right else k.add(shape_left, bone, zone, lod1, mirror=False)


def bolts(k, F, pts, dirn, bone, c, r=0.0042, right=None):
    """Hex bolts at (axis 0, other axis) points on the side of F facing `dirn` (1 or 2), `c` out from it."""
    for c0, o in pts:
        at = F.p(c0, o, c) if dirn == 2 else F.p(c0, c, o)
        s = R.bolt(at, F.a[dirn] * (1 if c > 0 else -1), r=r, h=0.0026, n=6)
        k.add(s, bone, "gunmetal", lod1=False) if right is None else one(k, s, bone, right, "gunmetal", False)


def link(c, d, nrm, ln, w, r, n=14, m=6):
    """One chain link: a wire bent to a stadium in the plane of `d` (its length) and `nrm`."""
    d, nrm = Vector(d).normalized(), Vector(nrm)
    nrm = (nrm - d * nrm.dot(d)).normalized()
    up = d.cross(nrm)
    bm = bmesh.new()
    rings = []
    for i in range(n):
        t = 2 * math.pi * i / n
        ca, sa = math.cos(t), math.sin(t)
        o = d * (math.copysign(ln / 2 - w / 2, ca) + ca * w / 2) + nrm * sa * w / 2
        out = d * ca + nrm * sa
        rings.append([bm.verts.new(Vector(c) + o + out * r * math.cos(q) + up * r * math.sin(q))
                      for q in (2 * math.pi * j / m for j in range(m))])
    for a, b in zip(rings, rings[1:] + rings[:1]):
        for j in range(m):
            bm.faces.new((a[j], a[(j + 1) % m], b[(j + 1) % m], b[j]))
    return R._closed(bm)


def chain(k, pts, bone, ln=0.034, w=0.021, r=0.0036, zone="chain", lod1=False):
    """Links along a smooth curve through world points, every second one turned a quarter."""
    path = [Vector(p) for p in A.spline(pts, 10)]
    step, left, i = ln - 2.1 * r, 0.0, 0
    for a, b in zip(path, path[1:]):
        d = b - a
        while left <= d.length:
            c = a + d.normalized() * left
            ref = X if abs(d.normalized().x) < 0.8 else Z
            n0 = d.cross(ref).normalized()
            q = math.radians(45 + 90 * (i % 2))
            k.add(link(c, d, n0 * math.cos(q) + d.normalized().cross(n0) * math.sin(q), ln, w, r), bone, zone, lod1,
                  mirror=False)
            left += step
            i += 1
        left -= d.length


def build(k, kind="lasher"):
    global CHEST
    k.kind = kind
    w = 1.08 if kind == "winchman" else 1.0
    CHEST = [(z, a * w, b * w, c, x, f) for z, a, b, c, x, f in CHEST_]
    torso(k)
    waist(k)
    head(k)
    arms(k)
    legs(k)
    feet(k)
    {"lasher": lasher, "tallyman": tallyman, "winchman": winchman}[kind](k)
    k.hand(z_palm="graphite", z_back="gunmetal", z_finger="graphite", z_knuckle="gunmetal", width=1.04)
    F = k.bone_frame("hand_l")
    rows = [(-0.010, 0.030, 0.008, 0.004, 0.0, 0.021), (0.022, 0.044, 0.009, 0.006, 0.0, 0.023),
            (0.064, 0.041, 0.007, 0.005, 0.0, 0.022)]
    two(k, plate(F, rows, bevel=0.003), "hand_l", "grey", "yellow")
    bolts(k, F, [(0.004, -0.018), (0.004, 0.018), (0.052, -0.026), (0.052, 0.026)], 2, "hand_l", 0.0305, 0.0034)
    # A cut can leave a face doubled on the same corners: keep one of each.
    for i, (verts, faces, *rest) in enumerate(k.parts):
        seen = {frozenset(f): f for f in faces if len(set(f)) > 2}
        k.parts[i] = (verts, list(seen.values()), *rest)


# ------------------------------------------------------------------------------------------------ head
# The head's side outline in (front, up): brow, flat cap, square rear, jaw, chin, a visor that slopes in to the chin.
OUTLINE = [(0.106, 1.664), (0.088, 1.694), (0.020, 1.708), (-0.070, 1.698), (-0.104, 1.664), (-0.102, 1.606),
           (-0.062, 1.572), (-0.012, 1.560), (0.014, 1.516), (0.058, 1.503), (0.080, 1.522), (0.084, 1.560)]
VISOR = [(0.2, 1.660), (0.094, 1.660), (0.030, 1.654), (0.018, 1.628), (0.036, 1.590), (0.060, 1.566), (0.2, 1.560)]
JAW = [(0.2, 1.560), (0.060, 1.566), (0.036, 1.590), (0.010, 1.600), (-0.022, 1.580), (-0.03, 1.48), (0.2, 1.48)]
CAP = [(0.2, 1.660), (0.094, 1.660), (0.030, 1.654), (0.018, 1.628), (-0.2, 1.616), (-0.2, 1.8), (0.2, 1.8)]


def shell(grow=0.0, w=0.082):
    """The head's volume: the outline carried across in flat facets, narrower at the chin."""
    cx, cz = 0.0, 1.612
    secs = []
    across = [(0.42, 1.0), (0.78, 0.95), (1.0, 0.76)]
    for s, q in [(-a, b) for a, b in reversed(across)] + across:
        secs.append((s * (w + grow), [(cx + (f - cx) * q * (1 + grow * 10), cz + (z - cz) * q * (1 + grow * 10))
                                      for f, z in OUTLINE]))
    sh = loft(WX(), secs)
    bmesh.ops.bisect_plane(sh.bm, geom=sh.bm.verts[:] + sh.bm.edges[:] + sh.bm.faces[:], plane_co=(0, 0, 1.60),
                           plane_no=(0, 0, 1))
    for v in sh.bm.verts:
        low = max(0.0, min(1.0, (1.60 - v.co.z) / 0.10))
        v.co.x *= 1 - 0.42 * low
    bmesh.ops.triangulate(sh.bm, faces=[f for f in sh.bm.faces if len(f.verts) > 4])
    return sh.bevel(0.003, 2, 14.0)


def head(k):
    b = "head"
    k.add(shell(-0.003), b, "graphite", mirror=False)
    cap = cut(keep(shell(), side(CAP)), wbox(0.0, 0.0, 1.70, 0.0011, 0.2, 0.05))
    k.add(cap, b, "dark", mirror=False)
    k.add(keep(shell(-0.0012), side(VISOR)), b, "visor", mirror=False)
    k.add(keep(shell(0.0008), side(JAW)), b, "yellow", mirror=False)
    # A heavy brow plate over the visor, side plates on the cap, a chin block with breather slots.
    k.add(keep(shell(0.005), side([(0.2, 1.656), (0.060, 1.664), (0.040, 1.692), (0.040, 1.8), (0.2, 1.8)])), b, "grey",
          mirror=False)
    sides = keep(shell(0.004), side([(0.010, 1.640), (0.026, 1.676), (-0.070, 1.684), (-0.088, 1.660), (-0.080, 1.630)]))
    for sx in (1, -1):
        k.add(keep(sides, wbox(sx * 0.14, 0, 1.65, 0.1, 0.3, 0.2)).bevel(0.0014, 1, 40.0), b, "grey" if sx > 0 else "rust",
              mirror=False)
    k.add(keep(shell(0.0045), prism(WY(), [(0.020, 1.549), (0.014, 1.45), (-0.014, 1.45), (-0.020, 1.549)], 0.03, 0.3))
          .bevel(0.0014, 1, 40.0), b, "yellow", mirror=False)
    for i in range(3):
        k.add_sym(wbox(0.047 - 0.003 * i, 0.044, 1.566 - 0.010 * i, 0.010, 0.010, 0.0022, bevel=0.0008), b, "graphite",
                  lod1=False)
    # The ears: a yellow drum on the right, a dark one on the left.
    E = Frame(fwd(0.0, -0.012, 1.612), X, FRONT_, Z)
    for sx in (1, -1):
        z = "gunmetal" if sx > 0 else "yellow"
        for s, zone in ((cyl(E, 0.05, 0.092, 0.031, 24, bevel=0.004), "gunmetal"),
                        (tube(E, 0.088, 0.100, 0.0285, 0.018, 24), z), (cyl(E, 0.088, 0.096, 0.015, 18, bevel=0.002), "graphite"),
                        (cyl(E, 0.094, 0.0985, 0.0065, 6), "steel")):
            k.add(s if sx > 0 else s.mirrored(), b, zone, mirror=False)
    if k.kind != "tallyman":
        # The amber work lamp on the brow, off centre, in a guarded housing.
        L = Frame(fwd(-0.030, 0.0, 1.700), FRONT_, X, Z)
        k.add(cyl(L, 0.030, 0.092, 0.0205, 20, bevel=0.003), b, "dark", mirror=False)
        k.add(tube(L, 0.084, 0.104, 0.0225, 0.0172, 20), b, "gunmetal", mirror=False)
        k.add(cyl(L, 0.088, 0.099, 0.0168, 20, bevel=0.003), b, "amber", mirror=False)
        k.add(wbox(-0.030, 0.060, 1.680, 0.014, 0.024, 0.010, bevel=0.002), b, "gunmetal", mirror=False)
    # The neck: a dark column, rams and two rust-red hoses, on `neck_01`.
    nb = "neck_01"
    N = Frame(fwd(0.0, 0.0, 1.38), Vector((0, 0.06, 1)), X, FRONT_)
    k.add(cyl(N, 0.0, 0.20, 0.036, 18), nb, "graphite", mirror=False)
    for h in (0.05, 0.072, 0.094, 0.116):
        k.add(tube(N, h, h + 0.010, 0.0395, 0.03, 18), nb, "gunmetal", lod1=False, mirror=False)
    for s_ in (1, -1):
        piston(k, fwd(s_ * 0.050, -0.016, 1.405), fwd(s_ * 0.036, -0.030, 1.575), 0.0085, nb, mirror=False)
        cable(k, [fwd(s_ * 0.036, 0.050, 1.405), fwd(s_ * 0.040, 0.054, 1.44), fwd(s_ * 0.032, 0.046, 1.49),
                  fwd(s_ * 0.022, 0.030, 1.545)], 0.0058, nb, "rust")


# ------------------------------------------------------------------------------------------------ torso
# z, half width, half depth, chamfer, x, front
CHEST = CHEST_ = [(1.140, 0.090, 0.066, 0.024, 0.0, 0.016), (1.190, 0.112, 0.082, 0.030, 0.0, 0.020),
         (1.262, 0.134, 0.098, 0.034, 0.0, 0.024), (1.345, 0.140, 0.098, 0.034, 0.0, 0.022),
         (1.402, 0.122, 0.082, 0.030, 0.0, 0.014), (1.430, 0.086, 0.060, 0.024, 0.0, 0.006)]


def armholes(sh, r):
    for sx in (1, -1):
        S = Frame((sx * 0.092, 0.004, 1.325), X * sx, FRONT_, Z)
        sh = cut(sh, cyl(S, 0.0, 0.2, r, 28))
    return sh


def chest(grow):
    """The chest's volume; the vest and what lies on it follow it a few millimetres further out."""
    return plate(WZ(), CHEST, bevel=0.007, grow=grow)


def torso(k):
    b = "spine_03"
    k.add(armholes(chest(0.0), 0.074), b, "dark", mirror=False)
    # The breastbone: a yellow plate between the vest's edges, a lamp slot over it.
    brow = [(0.034, 1.392), (0.044, 1.36), (0.040, 1.24), (0.024, 1.20), (-0.024, 1.20), (-0.040, 1.24), (-0.044, 1.36),
            (-0.034, 1.392)]
    k.add(keep(chest(0.008), prism(WY(), brow, 0.0, 0.3)).bevel(0.003, 2, 40.0), b,
          "grey" if k.kind == "lasher" else "yellow", mirror=False)
    deep = CHEST[3][2] - CHEST_[3][2]
    k.add(wbox(0.0, 0.118 + deep, 1.405, 0.026, 0.010, 0.010, ch=0.004, bevel=0.002), b, "gunmetal", mirror=False)
    for z in (1.226, 1.366):
        k.add_sym(R.bolt(fwd(0.028, 0.0, z) + FRONT_ * ((0.1305 if z > 1.3 else 0.119) + deep), FRONT_, r=0.0045, h=0.003), b,
                  "steel", lod1=False)
    # The hi-vis vest: cloth a finger off the shell, open in front, short, with a hem and grey reflective bands.
    front = [(0.040, 1.5), (0.050, 1.36), (0.046, 1.24), (0.034, 1.0), (-0.034, 1.0), (-0.046, 1.24), (-0.050, 1.36),
             (-0.040, 1.5)]

    def vest(g, inner):
        v = cut(chest(g), chest(inner))
        v = keep(v, wbox(0, 0, 1.30, 0.4, 0.4, 0.122))
        v = cut(v, prism(WY(), front, 0.0, 0.4))
        v = cut(v, prism(WZ(), R.circle(0.066, 24, 0.0, 0.004), 1.38, 1.6))
        return armholes(v, 0.083)

    k.add(vest(0.0125, 0.004), b, "vest", mirror=False)
    band = vest(0.0142, 0.010)
    for z0, z1 in ((1.222, 1.250),):
        k.add(keep(band, wbox(0, 0, (z0 + z1) / 2, 0.4, 0.4, (z1 - z0) / 2)), b, "reflect", mirror=False)
    for sx in (1, -1):
        k.add(keep(band, wbox(sx * 0.080, 0, 1.345, 0.0125, 0.4, 0.094)), b, "reflect", mirror=False)
    # Its hem, and the edges down the front.
    k.add(keep(vest(0.0155, 0.003), wbox(0, 0, 1.1835, 0.4, 0.4, 0.0055)), b, "vest", mirror=False)
    # A pocket on the left breast, a slatted vent on both.
    k.add(keep(chest(0.024), prism(WY(), oct_(0.066, 0.112, 1.256, 1.306, 0.004), 0.0, 0.3)).bevel(0.003, 2, 40.0), b,
          "vest", mirror=False)
    k.add(keep(chest(0.027), prism(WY(), oct_(0.064, 0.114, 1.288, 1.310, 0.003), 0.0, 0.3)).bevel(0.002, 1, 40.0), b,
          "vest", mirror=False)
    for sx in (1, -1):
        for i in range(3):
            k.add(keep(chest(0.018), wbox(sx * 0.080, 0.2, 1.368 - i * 0.011, 0.018, 0.2, 0.0034)), b, "graphite", lod1=False,
                  mirror=False)
    # The collar ring and the shoulder sockets.
    k.add(tube(WZ(), 1.412, 1.440, 0.064, 0.044, 28), b, "gunmetal", mirror=False)
    S = Frame((0.088, 0.004, 1.325), X, FRONT_, Z)
    k.add_sym(cyl(S, -0.01, 0.040, 0.062, 28, bevel=0.004), b, "graphite")
    for i in range(3):
        k.add_sym(tube(S, 0.016 + i * 0.011, 0.023 + i * 0.011, 0.0685 - i * 0.004, 0.05, 28), b, "gunmetal", lod1=False)


def waist(k):
    s2, s1, b = "spine_02", "spine_01", "pelvis"
    k.add(org(WZ(), [(1.02, 0.066, 0.052, 0.0, 0.012), (1.1, 0.062, 0.050, 0.0, 0.014), (1.2, 0.084, 0.064, 0.0, 0.016)],
              n=20, p=2.8), s2, "graphite", mirror=False)
    # Bare vertebrae behind, rams in front, hoses between them.
    for i in range(5):
        z = 1.050 + i * 0.027
        k.add(wbox(0.0, -0.046, z, 0.022, 0.016, 0.0095, ch=0.004, bevel=0.002), s2, "gunmetal", mirror=False)
    for i in range(4):
        z = 1.060 + i * 0.024
        k.add(loft(WZ(), [(z + dz, se(0.067 + e, 0.053 + e, 20, 2.8, 0.0, 0.013)) for dz, e in
                          ((-0.005, -0.002), (0.0, 0.003), (0.005, -0.002))]), s2, "gunmetal", lod1=False, mirror=False)
    for s_ in (1, -1):
        piston(k, fwd(s_ * 0.050, 0.060, 1.035), fwd(s_ * 0.072, 0.074, 1.165), 0.0098, s2, mirror=False)
        cable(k, [fwd(s_ * 0.074, 0.030, 1.03), fwd(s_ * 0.092, 0.034, 1.08), fwd(s_ * 0.092, 0.030, 1.13),
                  fwd(s_ * 0.080, 0.03, 1.18)], 0.0065, s2, "graphite" if s_ > 0 else "rust")
    # The abdomen's armour strip.
    k.add(plate(WZ((0, 0, 0)), [(1.052, 0.020, 0.008, 0.004, 0.0, 0.070), (1.110, 0.027, 0.009, 0.004, 0.0, 0.074),
                                (1.160, 0.034, 0.009, 0.004, 0.0, 0.084)], bevel=0.003), s2, "grey", mirror=False)
    # The hip girdle: a yellow collar, worn, open at the sides.
    k.add(org(WZ(), [(0.9, 0.078, 0.058, 0.0, 0.014), (1.0, 0.080, 0.062, 0.0, 0.014)], n=20, p=2.8), s1, "graphite",
          mirror=False)
    G = [(0.988, 0.100, 0.078, 0.030, 0.0, 0.014), (1.040, 0.092, 0.072, 0.028, 0.0, 0.014)]
    gird = cut(plate(WZ(), G, bevel=0.005), prism(WY(), [(0.024, 1.1), (0.012, 0.95), (-0.012, 0.95), (-0.024, 1.1)], 0.0, 0.3))
    k.add(gird, s1, "yellow", mirror=False)
    for f in (-0.018, 0.044):
        k.add_sym(R.bolt(fwd(0.0965, f, 1.012), X, r=0.005, h=0.003), s1, "steel", lod1=False)
    k.add_sym(wbox(0.055, 0.092, 1.014, 0.020, 0.006, 0.013, ch=0.003, bevel=0.002), s1, "dark")
    # The pelvis: a dark body, a narrow yellow codpiece, a grey plate behind.
    PV = [(0.800, 0.020, 0.032, 0.0, 0.010), (0.830, 0.038, 0.052, 0.0, 0.012), (0.875, 0.066, 0.064, 0.0, 0.014),
          (0.925, 0.090, 0.070, 0.0, 0.016), (0.990, 0.088, 0.068, 0.0, 0.016)]
    k.add(org(WZ(), PV, n=24, p=3.0), b, "graphite", mirror=False)
    vol = org(WZ(), PV, n=24, p=3.4, grow=0.012)
    for poly, f0, f1, zone in (([(0.054, 0.976), (0.050, 0.936), (0.026, 0.872), (0.020, 0.815), (-0.020, 0.815),
                                 (-0.026, 0.872), (-0.050, 0.936), (-0.054, 0.976)], 0.0, 0.4, "yellow"),
                               ([(0.050, 0.976), (0.044, 0.915), (0.020, 0.860), (-0.020, 0.860), (-0.044, 0.915),
                                 (-0.050, 0.976)], -0.4, 0.0, "grey")):
        k.add(keep(vol, prism(WY(), poly, f0, f1)).bevel(0.003, 2, 40.0), b, zone, mirror=False)
    k.add(keep(org(WZ(), PV, n=24, p=3.4, grow=0.017),
               prism(WY(), [(0.034, 0.966), (0.030, 0.938), (-0.030, 0.938), (-0.034, 0.966)], 0.0, 0.4)).bevel(0.002, 1, 40.0),
          b, "dark", mirror=False)
    k.add_sym(R.bolt(fwd(0.016, 0.088, 0.895), FRONT_, r=0.0045, h=0.004), b, "steel", lod1=False)
    k.add_sym(sphere(k.head("thigh_l") + Vector((-0.004, 0, 0.010)), 0.055, 22, 14), b, "gunmetal")


# ------------------------------------------------------------------------------------------------ arms
def arms(k):
    """Bone frames on the T-pose arm: axis 0 along it, axis 1 front, axis 2 up (the outside when it hangs)."""
    b = "upperarm_l"
    U = bulk(k.bone_frame(b), 1.12 * fat(k))
    Lu = k.length(b)
    k.add(sphere(k.head(b), 0.050, 20, 14), b, "gunmetal")
    J = Frame(k.head(b), U.a[1], U.a[0], U.a[2])
    k.add(cyl(J, -0.060, 0.060, 0.033, 24, bevel=0.004), b, "dark")
    for sg in (1, -1):
        k.add(tube(J, min(sg * 0.056, sg * 0.064), max(sg * 0.056, sg * 0.064), 0.030, 0.019, 24), b, "gunmetal", lod1=False)
        k.add(cyl(J, min(sg * 0.054, sg * 0.062), max(sg * 0.054, sg * 0.062), 0.013, 6), b, "steel", lod1=False)
    # The square shoulder slab, a hand off the joint on two brackets.
    SL = [(-0.052, 0.058, 0.010, 0.004, 0.0, 0.076), (0.020, 0.068, 0.014, 0.006, 0.0, 0.080),
          (0.098, 0.062, 0.011, 0.005, 0.0, 0.076)]
    slab = plate(U, SL, bevel=0.005, slant=(0.4, 0.0))
    two(k, slab, b, "yellow", "yellow")
    k.add(over(U, SL, oct_(-0.034, 0.080, -0.044, 0.044, 0.010)[::1] and [(-0.034, -0.040), (0.074, -0.046), (0.082, -0.036),
               (0.082, 0.036), (0.074, 0.046), (-0.034, 0.040)], 2, 0.0035, slant=(0.4, 0.0)), b, "yellow")
    for sg in (1, -1):
        k.add(plate(U, [(-0.046, 0.008, 0.020, 0.003, sg * 0.057, 0.066), (0.086, 0.008, 0.017, 0.003, sg * 0.060, 0.064)],
                    bevel=0.002), b, "yellow")
        k.add(box(U, (0.030, sg * 0.036, 0.055), (0.012, 0.008, 0.022), bevel=0.002), b, "gunmetal")
    bolts(k, U, [(-0.036, -0.050), (-0.036, 0.050), (0.086, -0.052), (0.086, 0.052)], 2, b, 0.089, 0.0046)
    # The upper arm: a slim core, a grey block, a ram on its underside.
    k.add(cyl(U, 0.02, Lu, 0.027, 16), b, "graphite")
    UP = [(0.070, 0.040, 0.034, 0.010, 0.0, 0.006), (0.110, 0.046, 0.040, 0.012, 0.0, 0.006),
          (Lu - 0.062, 0.041, 0.036, 0.011, 0.0, 0.004), (Lu - 0.046, 0.034, 0.030, 0.009, 0.0, 0.004)]
    up = recess(plate(U, UP, bevel=0.004), U, UP, oct_(-0.014, 0.018, 0.118, Lu - 0.082, 0.004), 1, 0.005)
    two(k, up, b, *hue(k, "upper", "grey", "dark"))
    k.add(over(U, UP, oct_(0.108, Lu - 0.074, -0.026, 0.026, 0.008), 2, 0.0032), b, "grey")
    k.add(box(U, (0.128, 0.044, -0.002), (0.010, 0.003, 0.012), bevel=0.001), b, "rust", lod1=False)
    piston(k, U.p(0.075, -0.014, -0.046), U.p(Lu - 0.008, -0.012, -0.036), 0.0078, b)
    cable(k, [U.p(0.05, 0.030, -0.036), U.p(0.12, 0.038, -0.046), U.p(Lu - 0.05, 0.034, -0.044), U.p(Lu + 0.02, 0.022, -0.034)],
          0.005, b, "graphite", mirror=True)
    # The elbow: a bare double hinge.
    lb = "lowerarm_l"
    L = bulk(k.bone_frame(lb), 1.14 * fat(k))
    Ll = k.length(lb)
    E = Frame(k.head(lb), L.a[2], L.a[0], L.a[1])
    k.add(cyl(E, -0.036, 0.036, 0.030, 22, bevel=0.004), lb, "graphite")
    for x0, x1 in ((-0.045, -0.026), (0.026, 0.045)):
        k.add(cyl(E, x0, x1, 0.035, 24, bevel=0.004), lb, "gunmetal")
    k.add(tube(E, 0.043, 0.050, 0.027, 0.016, 24), lb, "dark", lod1=False)
    k.add(cyl(E, 0.043, 0.052, 0.009, 6), lb, "steel", lod1=False)
    # The forearm: a dark frame under a long angular guard with a square elbow end.
    k.add(plate(L, [(0.02, 0.030, 0.028, 0.010, 0.0, 0.0), (Ll - 0.02, 0.023, 0.022, 0.008, 0.0, 0.0)], bevel=0.003), lb,
          "graphite")
    FO = [(0.034, 0.044, 0.038, 0.012, -0.004, 0.004), (0.070, 0.054, 0.047, 0.016, -0.004, 0.006),
          (0.130, 0.049, 0.043, 0.015, -0.002, 0.005), (Ll - 0.052, 0.036, 0.032, 0.011, 0.0, 0.002),
          (Ll - 0.030, 0.032, 0.029, 0.009, 0.0, 0.001)]
    fore = plate(L, FO, bevel=0.0045)
    fore = cut(fore, box(L, (0.13, 0.0, -0.06), (0.30, 0.020, 0.045)))  # open along the underside
    fore = recess(fore, L, FO, oct_(-0.010, 0.012, 0.090, Ll - 0.085, 0.004), 1, 0.005, -1)
    two(k, fore, lb, *hue(k, "fore", "yellow", "yellow"))
    two(k, over(L, FO, [(0.056, -0.032), (0.130, -0.034), (Ll - 0.060, -0.020), (Ll - 0.060, 0.010), (0.140, 0.022),
                        (0.056, 0.022)], 2, 0.0038), lb, *hue(k, "fore_top", "yellow", "grey"))
    for i in range(4):
        k.add(box(L, (0.098 + i * (Ll - 0.19) / 3, -0.046 + 0.0025 * i, 0.001), (0.0024, 0.004, 0.0085), bevel=0.0007), lb,
              "gunmetal", lod1=False)
    bolts(k, L, [(0.066, 0.036), (0.112, 0.036)], 2, lb, 0.0495, 0.0040)
    bolts(k, L, [(Ll - 0.064, 0.016)], 2, lb, 0.0365, 0.0040)
    # The guard's square end that stands off behind the elbow.
    EG = [(-0.052, 0.030, 0.008, 0.004, -0.004, 0.056), (0.030, 0.036, 0.010, 0.005, -0.004, 0.058)]
    one(k, plate(L, EG, bevel=0.003), lb, True, hue(k, "elbow", "yellow", "yellow")[1])
    bolts(k, L, [(-0.036, -0.020), (-0.036, 0.014)], 2, lb, 0.064, 0.0044, right=True)
    piston(k, L.p(0.040, 0.014, -0.040), L.p(Ll - 0.016, 0.012, -0.026), 0.0072, lb)
    piston(k, L.p(0.040, -0.014, -0.040), L.p(Ll - 0.016, -0.012, -0.026), 0.0072, lb)
    tb = "lowerarm_twist_01_l"
    k.add(cyl(L, Ll - 0.040, Ll + 0.004, 0.022, 16), tb, "graphite")
    for c in (Ll - 0.026, Ll - 0.012):
        k.add(tube(L, c, c + 0.008, 0.028, 0.02, 18), tb, "gunmetal", lod1=False)


# ------------------------------------------------------------------------------------------------ legs
def legs(k):
    """Bone frames on the leg: axis 0 down it, axis 1 front, axis 2 outward."""
    b, cb = "thigh_l", "calf_l"
    T = bulk(k.bone_frame(b), 1.12 * fat(k))
    Lt = k.length(b)
    q = Lt / 0.36
    k.add(cyl(T, 0.02, Lt - 0.01, 0.034, 16), b, "graphite")
    TH = [(0.010 * q, 0.054, 0.040, 0.014, 0.004, 0.012), (0.050 * q, 0.070, 0.056, 0.020, 0.004, 0.012),
          (0.120 * q, 0.073, 0.061, 0.022, 0.006, 0.009), (0.230 * q, 0.061, 0.054, 0.019, 0.006, 0.006),
          (0.285 * q, 0.050, 0.047, 0.014, 0.008, 0.004)]
    tk = dict(slant=(-0.9, 0.0))
    th = plate(T, TH, bevel=0.005, **tk)
    F2 = Frame(T.p(), T.a[2], T.a[0], T.a[1])
    th = cut(th, prism(F2, [(0.225 * q, -0.2), (0.240 * q, -0.030), (0.29 * q, -0.004), (0.5, 0.0), (0.5, -0.2)], -0.034, 0.034))
    th = cut(th, box(T, (0.15 * q, -0.022, 0.08), (0.2, 0.0012, 0.028)))
    th = recess(th, T, TH, oct_(0.098 * q, 0.160 * q, -0.046, -0.024, 0.005), 2, 0.006, **tk)
    two(k, th, b, *hue(k, "thigh", "dark", "yellow"))
    for i in range(4):
        k.add(box(T, ((0.107 + i * 0.0145) * q, -0.035, 0.0655 - 0.0012 * i), (0.0034, 0.0095, 0.003), bevel=0.0008), b,
              "graphite", lod1=False)
    fr = over(T, TH, [(-0.028, 0.092 * q), (0.028, 0.092 * q), (0.032, 0.150 * q), (0.024, 0.262 * q), (-0.018, 0.262 * q),
                      (-0.030, 0.200 * q)], 1, 0.0045, **tk)
    two(k, fr, b, *hue(k, "thigh_front", "yellow", "yellow"))
    two(k, over(T, TH, [(0.070 * q, 0.004), (0.120 * q, -0.010), (0.215 * q, 0.002), (0.240 * q, 0.030), (0.110 * q, 0.044),
                        (0.070 * q, 0.036)], 2, 0.004, **tk), b, *hue(k, "thigh_side", "grey", "yellow"))
    k.add(over(T, TH, oct_(-0.024, 0.024, 0.090 * q, 0.200 * q, 0.008), 1, 0.0036, -1, **tk), b, "dark")
    bolts(k, T, [(0.250 * q, -0.018), (0.250 * q, 0.030)], 1, b, 0.0685, 0.0044)
    for c2 in (0.018, -0.016):
        k.add(rod(T.p(0.205 * q, -0.030, c2), T.p(Lt + 0.010, -0.030, c2), 0.0115, 12), b, "gunmetal")
    # The knee: bare drums and a square yellow cap standing off in front.
    C = bulk(k.bone_frame(cb), 1.15 * fat(k))
    Lc = k.length(cb)
    K = Frame(k.head(cb), X, FRONT_, Z)
    k.add(cyl(K, -0.044, 0.044, 0.038, 24, bevel=0.004), cb, "graphite")
    for x0, x1, r in ((0.036, 0.056, 0.044), (-0.056, -0.036, 0.044)):
        k.add(cyl(K, x0, x1, r, 26, bevel=0.005), cb, "gunmetal")
    for i, r in enumerate((0.036, 0.024)):
        k.add(tube(K, 0.055, 0.0585 + 0.003 * i, r, r - 0.006, 26), cb, "dark", lod1=False)
    k.add(cyl(K, 0.054, 0.064, 0.011, 6), cb, "steel", lod1=False)
    KC = [(-0.062, 0.010, 0.030, 0.003, 0.060, 0.0), (-0.020, 0.014, 0.043, 0.004, 0.066, 0.0),
          (0.036, 0.013, 0.041, 0.004, 0.062, 0.0), (0.066, 0.009, 0.028, 0.003, 0.054, 0.0)]
    cap = cut(plate(C, KC, bevel=0.0045), box(C, (-0.066, 0.07, 0.0), (0.026, 0.05, 0.012)))
    two(k, cap, cb, "yellow", "yellow")
    k.add(over(C, KC, oct_(-0.030, 0.030, -0.014, 0.042, 0.007), 1, 0.0036), cb, "yellow")
    for sg in (1, -1):
        k.add(box(C, (0.010, 0.046, sg * 0.036), (0.012, 0.016, 0.005), bevel=0.0015), cb, "gunmetal", lod1=False)
        bolts(k, C, [(-0.018, sg * 0.036), (0.034, sg * 0.034)], 1, cb, 0.080, 0.0042)
    # The calf: a hard wedge, widest under the knee, over a bare lower strut.
    c = Lc / 0.46
    CA = [(0.072 * c, 0.044, 0.038, 0.012, -0.008, 0.0), (0.130 * c, 0.062, 0.052, 0.020, -0.012, 0.0),
          (0.190 * c, 0.057, 0.048, 0.018, -0.009, 0.0), (0.320 * c, 0.038, 0.035, 0.012, 0.0, 0.0),
          (0.358 * c, 0.033, 0.031, 0.010, 0.002, 0.0)]
    ca = plate(C, CA, bevel=0.005)
    S = Frame(C.p(), C.a[2], C.a[0], C.a[1])
    ca = cut(ca, prism(S, [(0.5, -0.2), (0.262 * c, -0.2), (0.275 * c, -0.022), (0.330 * c, 0.002), (0.5, 0.006)], -0.2, 0.2))
    ca = cut(ca, box(C, (0.2 * c, -0.02, 0.07), (0.2, 0.0012, 0.032)))
    ca = recess(ca, C, CA, oct_(0.196 * c, 0.262 * c, -0.004, 0.012, 0.004), 2, 0.005)
    two(k, ca, cb, *hue(k, "calf", "yellow", "grey"))
    two(k, over(C, CA, [(-0.026, 0.108 * c), (0.026, 0.108 * c), (0.032, 0.150 * c), (0.020, 0.290 * c), (0.010, 0.335 * c),
                        (-0.010, 0.335 * c), (-0.020, 0.290 * c), (-0.032, 0.150 * c)], 1, 0.0045), cb, *hue(k, "calf_front", "yellow", "dark"))
    two(k, over(C, CA, [(0.106 * c, -0.058), (0.170 * c, -0.056), (0.230 * c, -0.036), (0.230 * c, -0.026),
                        (0.106 * c, -0.026)], 2, 0.004), cb, "grey", "grey")
    bolts(k, C, [(0.122 * c, 0.026), (0.176 * c, 0.028)], 2, cb, 0.0475, 0.0042)
    k.add(plate(C, [(0.05, 0.032, 0.030, 0.010, -0.004, 0.0), (0.40 * c, 0.024, 0.024, 0.008, -0.008, 0.0)], bevel=0.003), cb,
          "graphite")
    for c2 in (0.013, -0.013):
        piston(k, C.p(0.235 * c, -0.048, c2), C.p(Lc - 0.020, -0.044, c2), 0.0080, cb)
    for sx in (1, -1):
        pts = [C.p(0.02, -0.040, -0.036), C.p(0.10 * c, -0.052, -0.058), C.p(0.22 * c, -0.040, -0.052),
               C.p(0.34 * c, -0.020, -0.036), C.p(Lc - 0.03, -0.010, -0.026)]
        cable(k, [(p.x * sx, p.y, p.z) for p in pts], 0.0056, cb if sx > 0 else "calf_r", "graphite" if sx > 0 else "rust")


HEEL = [(-0.078, 0.022, 0.062), (-0.058, 0.034, 0.086), (0.000, 0.040, 0.092), (0.040, 0.042, 0.096), (0.076, 0.044, 0.080),
        (0.108, 0.045, 0.066)]
TOE = [(0.108, 0.045, 0.066), (0.150, 0.043, 0.052), (0.186, 0.034, 0.038)]


def feet(k):
    """Steel feet: an ankle drum, a stepped instep, a split toe."""
    fb, bb = "foot_l", "ball_l"
    h = k.head(fb)
    cx = h.x
    J = Frame(h, X, FRONT_, Z)
    k.add(cyl(J, -0.036, 0.036, 0.028, 22, bevel=0.004), fb, "graphite")
    for x0, x1 in ((-0.047, -0.030), (0.030, 0.047)):
        k.add(cyl(J, x0, x1, 0.034, 24, bevel=0.004), fb, "gunmetal")
    k.add(tube(J, 0.045, 0.051, 0.026, 0.016, 24), fb, "dark", lod1=False)
    k.add(cyl(J, 0.045, 0.053, 0.009, 6), fb, "steel", lod1=False)
    k.add(A.upper(cx, HEEL), fb, "dark")
    k.add(A.upper(cx, TOE), bb, "dark")

    def band(poly):
        return prism(WX(), poly, cx - 0.1, cx + 0.1)

    for f0, f1, g, zone in ((0.018, 0.054, 0.008, "grey"), (0.058, 0.096, 0.0055, "grey")):
        k.add(keep(A.upper(cx, HEEL, g), band([(f0, 0.026), (f1, 0.026), (f1 - 0.012, 0.2), (f0 - 0.012, 0.2)]))
              .bevel(0.0018, 1, 40.0), fb, zone)
    k.add(keep(A.upper(cx, HEEL, 0.005), band([(-0.2, 0.024), (-0.024, 0.024), (-0.040, 0.2), (-0.2, 0.2)]))
          .bevel(0.0018, 1, 40.0), fb, "grey")
    toe = keep(A.upper(cx, TOE, 0.0045), band([(0.122, 0.024), (0.3, 0.024), (0.3, 0.2), (0.114, 0.2)]))
    k.add(cut(toe, wbox(cx, 0.2, 0.05, 0.0035, 0.066, 0.06)).bevel(0.0018, 1, 40.0), bb, "grey")
    k.add(wbox(cx + 0.047, 0.036, 0.056, 0.003, 0.009, 0.007, bevel=0.001), fb, "rust", lod1=False)
    for f in (0.036, 0.077):
        k.add(R.bolt(fwd(cx + 0.049, f, 0.040), X, r=0.0042, h=0.003), fb, "steel", lod1=False)
    # The tread: steel cleats, up at the toe.
    Zf = WZ()
    k.add(prism(Zf, A.plan(cx, -0.086, 0.108, 0.002), 0.016, 0.031, bevel=0.002), fb, "graphite")
    k.add(prism(Zf, A.plan(cx, 0.108, 0.188, 0.002), 0.016, 0.031, bevel=0.002), bb, "graphite")
    for f0, f1, bone in ((-0.088, -0.054, fb), (-0.046, -0.016, fb), (0.050, 0.074, fb), (0.082, 0.106, fb),
                         (0.112, 0.136, bb), (0.142, 0.166, bb)):
        k.add(prism(Zf, A.plan(cx, f0, f1, 0.003), 0.0, 0.018, bevel=0.002), bone, "gunmetal")


# ------------------------------------------------------------------------------------------------ the kits
def pouch(k, bone, c, h, axes, right=True):
    """A leather pouch with a flap, a strap and a stud. `axes` = (out, up)."""
    out, up = Vector(axes[0]).normalized(), Vector(axes[1]).normalized()
    F = Frame(c, up, up.cross(out), out)
    one(k, box(F, (0, 0, 0), h, ch=0.007, bevel=0.005), bone, right, "leather")
    one(k, box(F, (h[0] * 0.42, 0, 0.004), (h[0] * 0.62, h[1] + 0.0025, h[2] + 0.0015), ch=0.006, bevel=0.004), bone, right,
        "leather")
    one(k, box(F, (-h[0] * 0.05, 0, h[2] + 0.004), (h[0] * 0.55, 0.0065, 0.0022), bevel=0.001), bone, right, "leather", False)
    one(k, R.bolt(F.p(-h[0] * 0.42, 0, h[2] + 0.006), out, r=0.0045, h=0.002, n=10), bone, right, "steel", False)


def thigh_rig(k):
    """The leather pouch on the right thigh with its strap round the leg."""
    T = bulk(k.bone_frame("thigh_l"), 1.12 * fat(k))
    q = k.length("thigh_l") / 0.36
    pouch(k, "thigh_l", T.p(0.085 * q, -0.012, 0.092), (0.058, 0.036, 0.018), (T.a[2].normalized(), -T.a[0]))
    s = plate(T, [(0.186 * q, 0.0725, 0.0655, 0.022, 0.006, 0.008), (0.206 * q, 0.0705, 0.0635, 0.022, 0.006, 0.008)], bevel=0.0015)
    one(k, s, "thigh_l", True, "leather")
    one(k, box(T, (0.196 * q, 0.030, 0.0735), (0.012, 0.010, 0.0025), bevel=0.001), "thigh_l", True, "steel", False)


def sling(k):
    """A leather strap across the vest from the right shoulder to the left hip."""
    pts = []
    for i in range(25):
        t = i / 24
        x, z = -0.070 + 0.182 * t, 1.418 - 0.226 * t
        lim = A.chest_at(z)
        # The front of the vest at (x, z): the plate's section with its cut corner.
        for a, b in zip(CHEST, CHEST[1:]):
            if a[0] <= z <= b[0]:
                u = (z - a[0]) / (b[0] - a[0])
                lim = [p + (r - p) * u for p, r in zip(a, b)]
        w, d, c = lim[1] + 0.017, lim[2] + 0.017, lim[3]
        f = lim[5] + d - max(0.0, abs(x) - (w - c))
        pts.append(fwd(x, f + 0.002, z))
    pts = [fwd(-0.078, -0.01, 1.436), fwd(-0.075, 0.045, 1.432)] + pts
    k.add(webbing(pts, 0.0125, 0.004, side=Vector((0.78, 0, 0.62))), "spine_03", "leather", mirror=False)
    m = pts[13]
    k.add(box(Frame(m + FRONT_ * 0.002, FRONT_, Vector((0.62, 0, -0.78)), Vector((0.78, 0, 0.62))), (0.0, 0, 0),
              (0.004, 0.011, 0.016), bevel=0.0015), "spine_03", "steel", mirror=False)


def lasher(k):
    """Coils of chain on a steel back frame, two lashing bars, a loose end of chain at the hip."""
    b = "spine_03"
    back = lambda x, d, z: Vector((x, d, z))  # noqa: E731  (d: how far behind the spine)
    # The back frame: a plate, two rails, brackets.
    k.add(box(WZ((0, 0.118, 1.285)), (0, 0, 0), (0.108, 0.078, 0.012), ch=0.010, bevel=0.003), b, "dark", mirror=False)
    for sx in (1, -1):
        k.add(rod(back(sx * 0.070, 0.140, 1.165), back(sx * 0.070, 0.140, 1.415), 0.0085, 12), b, "gunmetal", mirror=False)
        for z in (1.185, 1.390):
            k.add(box(WZ((sx * 0.070, 0.132, z)), (0, 0, 0), (0.011, 0.014, 0.016), bevel=0.002), b, "yellow", mirror=False)
    # The chain: three turns hung over a drum hook.
    D = Frame(back(0, 0.138, 1.318), Y, X, Z)
    k.add(cyl(D, 0.0, 0.082, 0.030, 20, bevel=0.003), b, "gunmetal", mirror=False)
    k.add(cyl(D, 0.080, 0.092, 0.046, 24, bevel=0.003), b, "yellow", mirror=False)
    k.add(cyl(D, 0.090, 0.100, 0.014, 6), b, "steel", lod1=False, mirror=False)
    for i, (d, rx, rz) in enumerate(((0.022, 0.062, 0.088), (0.043, 0.070, 0.098), (0.064, 0.060, 0.092))):
        ring = [D.p(d, rx * math.sin(t), 0.040 - rz + rz * math.cos(t)) for t in (2 * math.pi * j / 14 for j in range(15))]
        chain(k, ring, b, lod1=(i == 1))
    # Two lashing bars stand behind the right shoulder; their tops stay under the head's.
    for x, lean, top in ((-0.098, -0.030, 1.655), (-0.124, -0.048, 1.632)):
        p0, p1 = back(x + 0.03, 0.150, 1.150), back(x + lean, 0.142, top)
        k.add(rod(p0, p1, 0.0078, 12), b, "gunmetal", mirror=False)
        d = (p1 - p0).normalized()
        k.add(rod(p1 - d * 0.074, p1, 0.0195, 16, bevel=0.004), b, "dark", mirror=False)
        k.add(rod(p1 - d * 0.082, p1 - d * 0.070, 0.0135, 14), b, "steel", lod1=False, mirror=False)
        k.add(rod(p1 - d * 0.034, p1 - d * 0.022, 0.0208, 16), b, "yellow", lod1=False, mirror=False)
    k.add(box(WZ((-0.092, 0.146, 1.300)), (0, 0, 0), (0.012, 0.044, 0.016), bevel=0.002), b, "gunmetal", mirror=False)
    # The loose chain at the right hip, on the pelvis.
    h = "pelvis"
    chain(k, [(-0.100, 0.052, 0.985), (-0.128, 0.072, 0.900), (-0.120, 0.090, 0.820), (-0.090, 0.098, 0.780),
              (-0.066, 0.094, 0.830), (-0.060, 0.080, 0.920), (-0.062, 0.070, 0.985)], h, lod1=True)
    k.add(wbox(-0.080, -0.064, 0.990, 0.028, 0.008, 0.012, bevel=0.002), h, "gunmetal", mirror=False)
    sling(k)
    thigh_rig(k)


def tallyman(k):
    """The gang's clerk: a yellow hard hat, a tool case with two rods on the back, a tally board at the left hip."""
    h, b = "head", "spine_03"
    # The hat: a shell with a brim that is longer in front, a ridge over the crown, two ribs beside it.
    DOME = [(1.668, 0.104, 0.124, 0.0, 0.004), (1.700, 0.101, 0.120, 0.0, 0.002), (1.735, 0.086, 0.102, 0.0, -0.002),
            (1.760, 0.058, 0.070, 0.0, -0.006), (1.770, 0.024, 0.030, 0.0, -0.008)]
    k.add(org(WZ(), DOME, n=28, p=2.2), h, "yellow", mirror=False)
    k.add(loft(WZ(), [(1.660, se(0.120, 0.150, 32, 2.1, 0.0, 0.016)), (1.666, se(0.121, 0.151, 32, 2.1, 0.0, 0.016)),
                      (1.674, se(0.106, 0.128, 32, 2.1, 0.0, 0.006))]), h, "yellow", mirror=False)
    ribs = org(WZ(), DOME, n=28, p=2.2, grow=0.006)
    k.add(keep(ribs, wbox(0.0, -0.01, 1.73, 0.013, 0.118, 0.050)).bevel(0.002, 1, 40.0), h, "yellow", mirror=False)
    ribs = org(WZ(), DOME, n=28, p=2.2, grow=0.0035)
    for sx in (1, -1):
        k.add(keep(ribs, wbox(sx * 0.040, -0.01, 1.73, 0.0055, 0.100, 0.045)).bevel(0.0012, 1, 40.0), h, "yellow", mirror=False)
    k.add_sym(wbox(0.104, -0.012, 1.655, 0.004, 0.013, 0.024, bevel=0.0015), h, "graphite", lod1=False)
    # The case on the back, its lid, straps and two rods.
    k.add(box(WZ((0, 0.146, 1.285)), (0, 0, 0), (0.098, 0.088, 0.040), ch=0.012, bevel=0.005), b, "dark", mirror=False)
    k.add(box(WZ((0, 0.150, 1.372)), (0, 0, 0), (0.018, 0.092, 0.044), ch=0.012, bevel=0.004), b, "grey", mirror=False)
    k.add(box(WZ((0, 0.189, 1.262)), (0, 0, 0), (0.046, 0.060, 0.004), ch=0.006, bevel=0.002), b, "grey", mirror=False)
    for sx in (1, -1):
        k.add(box(WZ((sx * 0.050, 0.152, 1.288)), (0, 0, 0), (0.106, 0.010, 0.044), bevel=0.002), b, "leather", mirror=False)
        k.add(box(WZ((sx * 0.050, 0.198, 1.336)), (0, 0, 0), (0.012, 0.013, 0.004), bevel=0.0015), b, "steel", lod1=False, mirror=False)
    for x, top in ((-0.050, 1.610), (-0.074, 1.585)):
        p0, p1 = Vector((x, 0.148, 1.36)), Vector((x - 0.022, 0.156, top))
        k.add(rod(p0, p1, 0.0072, 12), b, "gunmetal", mirror=False)
        k.add(rod(p1 - Vector((0, 0, 0.018)), p1, 0.0095, 12, bevel=0.002), b, "dark", mirror=False)
        k.add(rod(p0, p0 + Vector((0, 0, 0.030)), 0.0115, 14), b, "steel", lod1=False, mirror=False)
    # The tally board on a short chain at the left hip.
    g = "pelvis"
    B = Frame((0.128, 0.052, 0.905), Vector((0, 0, 1)), Vector((0.45, 1, 0)), Vector((1, -0.45, 0)))
    k.add(box(B, (0, 0, 0), (0.062, 0.044, 0.004), ch=0.004, bevel=0.0015), g, "leather", mirror=False)
    k.add(box(B, (-0.006, 0, 0.0052), (0.050, 0.038, 0.0014)), g, "reflect", mirror=False)
    k.add(box(B, (0.054, 0, 0.007), (0.008, 0.018, 0.005), bevel=0.0015), g, "steel", mirror=False)
    for i in range(5):
        k.add(box(B, (0.030 - i * 0.017, -0.004 * (i % 2), 0.0068), (0.0014, 0.028 - 0.005 * (i % 3), 0.0005)), g, "graphite",
              lod1=False, mirror=False)
    chain(k, [B.p(0.064, 0, 0.002), B.p(0.085, 0.002, -0.004), (0.092, 0.050, 1.004)], g, ln=0.024, w=0.015, r=0.0026)
    thigh_rig(k)


def winchman(k):
    """The heavy: a cable winch across the shoulders, its motor under it, the cable's hook parked at the hip."""
    b = "spine_03"
    AX, AY, AZ = 0.0, 0.222, 1.455  # the drum's axis; its flanges stay under the head's top
    D = Frame((AX, AY, AZ), X, Y, Z)
    k.add(cyl(D, -0.128, 0.128, 0.058, 24), b, "graphite", mirror=False)
    # The cable's turns, two layers, the upper one short of the left end.
    for layer, r, x0, n in ((0, 0.066, -0.110, 19), (1, 0.076, -0.110, 13)):
        for i in range(n):
            x = x0 + i * 0.0122 + layer * 0.0061
            k.add(loft(D, [(x + dx, R.circle(r + e, 26)) for dx, e in ((-0.006, -0.003), (-0.003, 0.002), (0.003, 0.002), (0.006, -0.003))]),
                  b, "gunmetal" if (i + layer) % 5 else "chain", lod1=(i % 2 == 0), mirror=False)
    for sx in (1, -1):
        a, c = sorted((sx * 0.116, sx * 0.132))
        k.add(cyl(D, a, c, 0.108, 8, bevel=0.004), b, "dark", mirror=False)
        a, c = sorted((sx * 0.131, sx * 0.140))
        k.add(tube(D, a, c, 0.070, 0.050, 28), b, "grey" if sx > 0 else "yellow", mirror=False)
        a, c = sorted((sx * 0.130, sx * 0.152))
        k.add(cyl(D, a, c, 0.032, 24, bevel=0.004), b, "gunmetal", mirror=False)
        a, c = sorted((sx * 0.150, sx * 0.160))
        k.add(cyl(D, a, c, 0.014, 6), b, "steel", lod1=False, mirror=False)
        for i in range(8):
            t = math.pi * (i / 4 + 0.125)
            k.add(R.bolt(D.p(sx * 0.132, 0.086 * math.cos(t), 0.086 * math.sin(t)), X * sx, r=0.0052, h=0.004), b, "steel",
                  lod1=False, mirror=False)
        # The cradle: an arm from the back plate to each end of the axle.
        k.add(box(Frame((sx * 0.098, 0.168, 1.345), Vector((0, 0.45, 1)), X, Vector((0, 1, -0.45))), (0, 0, 0),
                  (0.075, 0.009, 0.020), bevel=0.003), b, "yellow", mirror=False)
    # Two tie rods across the top, a guard over the front.
    for dy, dz in ((0.074, 0.056), (0.074, -0.056), (-0.064, 0.068)):
        k.add(cyl(D, -0.122, 0.122, 0.0075, 12, o1=dy * 1.15, o2=dz * 1.1), b, "gunmetal", mirror=False)
    # The back plate and the motor with its fins.
    k.add(box(WZ((0, 0.134, 1.285)), (0, 0, 0), (0.108, 0.092, 0.014), ch=0.012, bevel=0.003), b, "dark", mirror=False)
    M = Frame((0.0, 0.176, 1.262), X, Y, Z)
    k.add(cyl(M, -0.078, 0.060, 0.044, 24, bevel=0.005), b, "grey", mirror=False)
    k.add(cyl(M, 0.058, 0.086, 0.036, 24, bevel=0.004), b, "yellow", mirror=False)
    for i in range(6):
        k.add(tube(M, -0.066 + i * 0.019, -0.060 + i * 0.019, 0.049, 0.038, 24), b, "gunmetal", lod1=False, mirror=False)
    cable(k, [(0.082, 0.180, 1.262), (0.128, 0.190, 1.275), (0.146, 0.200, 1.340), (0.150, 0.214, 1.410), (0.146, 0.222, 1.452)],
          0.0065, b, "rust")
    cable(k, [(-0.076, 0.176, 1.262), (-0.122, 0.176, 1.240), (-0.130, 0.150, 1.200), (-0.096, 0.090, 1.180)], 0.0065, b, "graphite")
    # The hook, parked on the girdle behind.
    h = "pelvis"
    pts = [(-0.050, 0.096, 0.985), (-0.050, 0.104, 0.940), (-0.050, 0.106, 0.905), (-0.072, 0.108, 0.880), (-0.066, 0.108, 0.852),
           (-0.040, 0.108, 0.846), (-0.022, 0.108, 0.864), (-0.024, 0.108, 0.884)]
    cable(k, pts, 0.0088, h, "yellow")
    k.add(box(WZ((-0.050, 0.100, 0.975)), (0, 0, 0), (0.020, 0.018, 0.012), bevel=0.003), h, "gunmetal", mirror=False)
    thigh_rig(k)
