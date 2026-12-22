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
import docker_vest as V_
import frame_a1 as A
import robot_lib as R
from frame_a1 import cable, cut, fwd, keep, org, over, oct_, piston, plate, recess, se, side, skin, wbox, webbing
from robot_lib import WX, WY, WZ, Frame, box, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y
SKELETON = dict(A.SKELETON, shoulder_lift=0.055, clavicle=A.SKELETON["clavicle"] + S_.WIDER["lasher"], upperarm=0.030, lowerarm=0.070,
                thigh=0.026, calf=-0.026)  # the knees sit lower in the picture

# The machine enemies' port-machinery look (shared with `assets/machines/build_hound.py`): blackened steel, faded crane
# yellow on the outer plates only. `dark`, `grey` and `yellow` take the marks sheets, so they carry no tone change.
PALETTE = {
    "dark": dict(color=(0.047, 0.043, 0.042), rough=0.46, metal=0.40, wear=0.5, vary=0.0),
    "grey": dict(color=(0.098, 0.093, 0.088), rough=0.52, metal=0.2, wear=0.6, vary=0.0),
    "yellow": dict(color=(0.70, 0.315, 0.012), rough=0.52, metal=0.0, wear=0.8, vary=0.0),
    "rust": dict(color=(0.42, 0.085, 0.018), rough=0.7, metal=0.0, wear=0.6, vary=0.08),
    "graphite": dict(color=(0.022, 0.021, 0.022), rough=0.5, metal=0.3, wear=0.05, vary=0.1),
    "gunmetal": dict(color=(0.085, 0.078, 0.076), rough=0.42, metal=0.35, wear=0.15, vary=0.06),
    "steel": dict(color=(0.30, 0.27, 0.25), rough=0.36, metal=0.75, wear=0.1, vary=0.05),
    "chain": dict(color=(0.105, 0.062, 0.042), rough=0.62, metal=0.4, wear=0.3, vary=0.18),
    "vest": dict(color=(0.50, 0.66, 0.035), rough=0.88, metal=0.0, wear=0.0, vary=0.0, pattern=2),
    "bind": dict(color=(0.33, 0.45, 0.035), rough=0.85, metal=0.0, wear=0.0, vary=0.0, pattern=3),
    "canvas": dict(color=(0.40, 0.55, 0.040), rough=0.88, metal=0.0, wear=0.0, vary=0.03, pattern=3),
    "reflect": dict(color=(0.36, 0.37, 0.37), rough=0.45, metal=0.0, wear=0.1, vary=0.03),
    "hat": dict(color=(0.78, 0.43, 0.022), rough=0.42, metal=0.0, wear=0.8, vary=0.0),
    "leather": dict(color=(0.082, 0.040, 0.024), rough=0.68, metal=0.0, wear=0.0, vary=0.08, pattern=4),
    "cell": dict(color=(0.60, 0.17, 0.012), rough=0.5, metal=0.0, wear=0.5, vary=0.02),
    "visor": dict(color=(0.010, 0.011, 0.013), rough=0.14, metal=0.0, wear=0.55, vary=0.0),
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
        chip_metal=0.2, chip_rough=0.15, rust=0.16, rust_edge=0.007, rust_low=0.15, rust_breakup=2.0,
        stain_color=(0.22, 0.085, 0.03, 1.0), stain_max=0.5, dirt_height=0.6, brush=0.2, brush_rough=0.12, brush_scale=2.0,
        blot=0.18, ao_floor=0.42, ao_distance=0.07, lit_base=0.93, lit_gain=0.04, stripes=False, tex=4096, ink=0.8,
        ink_width=0.007, plate_red=((0.045, 0.049), (0.096, 0.100), (0.68, 0.72)),
        sheets=[sheet("marks_side", "side", (-0.26, 0.26), (0.0, 1.76)), sheet("marks_side_l", "side_l", (-0.26, 0.26), (0.0, 1.76)),
                sheet("marks_back", "back", (-0.84, 0.84), (0.0, 1.76)), sheet("marks_front", "front", (-0.84, 0.84), (0.0, 1.76)),
                sheet("marks_top", "top", (-0.84, 0.84), (-0.26, 0.26)),
                sheet("vest_front", "front", (-S_.vest_x(kind), S_.vest_x(kind)), S_.VEST_Z, "cloth", 0.012),
                sheet("vest_side", "side", (-S_.vest_f(kind), S_.vest_f(kind)), S_.VEST_Z, "cloth", 0.012)])


SOCKETS = {"Back": ("spine_03", (0.0, 0.245, 1.24))}


# ------------------------------------------------------------------------------------------------ helpers
# What sets the kinds apart on the shared body: which plates are painted (left, right), and how thick the limbs are.
PAINT = {
    "lasher": dict(thigh=("yellow", "yellow"), thigh_side=("dark", "yellow"), calf=("grey", "grey"), hump=("dark", "dark")),
    "tallyman": dict(thigh=("grey", "grey"), thigh_side=("dark", "grey"), calf=("yellow", "yellow"), hump=("grey", "grey"),
                     fore=("grey", "grey"), fore_top=("grey", "grey"), elbow=("grey", "grey")),
    "winchman": dict(thigh=("grey", "grey"), thigh_side=("dark", "grey"), calf=("yellow", "yellow"), hump=("grey", "grey"),
                     fore_top=("yellow", "yellow")),
}
FAT = {"lasher": 1.27, "tallyman": 1.27, "winchman": 1.60}
BOOT = {"lasher": (1.0, 1.0), "tallyman": (1.0, 1.0), "winchman": (1.30, 1.14)}  # the feet, wider and longer
SLIM = {"lasher": 0.84, "tallyman": 0.84, "winchman": 0.90}  # forearms against the rest of the limbs
THIGH = {"lasher": 0.98, "tallyman": 0.98, "winchman": 0.97}  # and the legs, measured off the picture
SHIN = {"lasher": 0.95, "tallyman": 0.95, "winchman": 1.02}
OUT = {"lasher": 0.046, "tallyman": 0.046, "winchman": 0.078}  # how far the legs are set out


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


def swell(k, n0, sx, sy, bones, back=0.0):
    """The parts from `n0` on that hang on `bones`, made `sx` times as wide and `sy` times as deep, `back` further back."""
    for i in range(n0, len(k.parts)):
        v, f, c, bone, *rest = k.parts[i]
        if bone in bones:
            k.parts[i] = ([(x * sx, y * sy + back, z) for x, y, z in v], f, c, bone, *rest)


def build(k, kind="lasher"):
    global CHEST
    k.kind = kind
    w = 1.22 if kind == "winchman" else 1.0
    CHEST = [(z, a * w, b * w, c, x, f) for z, a, b, c, x, f in CHEST_]
    # The picture's chest is broad and deep, broader than Rain's shoulders: the trunk is drawn slim and swelled to it.
    sx, sy = S_.SWELL[kind]
    n0 = len(k.parts)
    torso(k)
    if kind == "lasher":
        sling(k)
    swell(k, n0, sx, sy, ("spine_03",))
    shoulders(k, 0.144 * w * sx - 0.056)
    n0 = len(k.parts)
    waist(k)
    swell(k, n0, (1.0 + (w * sx - 1.0) * 0.9) * 1.2, 1.30, ("spine_02", "spine_01"))
    kx = 1.14 + (w * sx - 1.27) * 0.45
    swell(k, n0, kx, 1.10, ("pelvis",))
    head(k)
    arms(k)
    n0 = len(k.parts)
    legs(k)
    m0 = len(k.parts)
    steel_feet(k)
    fx, bw, bl = k.head("foot_l").x, *BOOT[kind]
    for i in range(m0, len(k.parts)):
        v, f, c, bone, *rest = k.parts[i]
        q = -fx if bone.endswith("_r") else fx
        k.parts[i] = ([(q + (x - q) * bw, y * bl, z) for x, y, z in v], f, c, bone, *rest)
    ankles(k, bw)
    # Set wider: the hips, knees and ankles turn about the X axis, so a step sideways leaves the joints true.
    thigh_rig(k)
    out = OUT[kind]
    for i in range(n0, len(k.parts)):
        v, f, c, bone, *rest = k.parts[i]
        q = -out if bone.endswith("_r") else out
        k.parts[i] = ([(x + q, y, z) for x, y, z in v], f, c, bone, *rest)
    pouch_strap(k, kx, 1.10)
    n0 = len(k.parts)
    {"lasher": lasher, "tallyman": tallyman, "winchman": winchman}[kind](k)
    swell(k, n0, 1.12, 1.0, ("spine_03",), 0.128 * w * (sy - 1.0))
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
# The head, measured off the approved picture (its lasher, seen 30 degrees from the front). Seen from the front it is
# widest at the brow and runs down to a small square chin. Every row: z, then the corners of one side in (x, front): the
# front pane's edge, the cheek's front and rear, the back. HEAD is the dark housing, JAWS the volume the jaw is cut from.
HEAD = [(1.532, (0.0205, 0.0830), (0.036, 0.050), (0.042, 0.000), (0.032, -0.030)),
        (1.545, (0.0215, 0.0880), (0.044, 0.050), (0.050, -0.004), (0.036, -0.040)),
        (1.616, (0.0400, 0.1036), (0.074, 0.036), (0.079, -0.030), (0.052, -0.090)),
        (1.645, (0.0476, 0.1100), (0.081, 0.034), (0.084, -0.050), (0.056, -0.106)),
        (1.662, (0.0400, 0.0800), (0.076, 0.030), (0.080, -0.050), (0.052, -0.102))]
JAWS = [(1.499, (0.0235, 0.0890), (0.036, 0.066), (0.050, 0.020), (0.042, -0.030)),
        (1.541, (0.0240, 0.0925), (0.048, 0.060), (0.066, 0.000), (0.050, -0.040)),
        (1.612, (0.0405, 0.1050), (0.0815, 0.038), (0.086, -0.030), (0.055, -0.090))]
# (front, z) outlines from the side: the front pane is let in between the corner posts, the side pane is stepped.
PANE = [(-0.0456, 1.6420), (0.0456, 1.6420), (0.0202, 1.5475), (-0.0202, 1.5475)]  # (x, z)
SIDE_PANE = [(0.1050, 1.6415), (0.0385, 1.6415), (0.0385, 1.6170), (0.0670, 1.6025), (0.0735, 1.5550), (0.0850, 1.5490)]
JAW = [(0.2, 1.5405), (0.0880, 1.5405), (0.0670, 1.5520), (0.0560, 1.5680), (0.0513, 1.5920), (0.0465, 1.6040), (0.0380, 1.6080),
       (0.0160, 1.6080), (0.0060, 1.5960), (0.0005, 1.5520), (0.0060, 1.5430), (0.0311, 1.5372), (0.0826, 1.5010), (0.0826, 1.40),
       (0.2, 1.40)]


def shell(grow=0.0, bevel=0.0016, rows=None):
    """The head's volume in flat facets, `grow` bigger all round."""
    g, secs = grow, []
    rows = rows or HEAD
    for i, (z, *q) in enumerate(rows):
        z += -g if i == 0 else g if i == len(rows) - 1 else 0.0
        (a, f), (w, s0), (w1, s1), (r, bk) = q
        half = [(a + g * 0.5, f + g), (w + g, s0 + g * 0.4), (w1 + g, s1 - g * 0.4), (r + g * 0.5, bk - g)]
        secs.append((z, half + [(-x, y) for x, y in reversed(half)]))
    sh = loft(WZ(), secs)
    return sh.bevel(bevel, 1, 9.0) if bevel else sh


# The skull cap: front, half width at its lower edge, the crease's half width and height, the crown's height, the lower edge.
CAPS = [(0.1125, 0.0490, 0.0478, 1.6505, 1.6515, 1.6440), (0.076, 0.066, 0.0505, 1.6770, 1.6815, 1.6440), (0.036, 0.0835, 0.0515, 1.6960, 1.7040, 1.6440),
        (-0.012, 0.0880, 0.0510, 1.7050, 1.7150, 1.6330), (-0.060, 0.0870, 0.0500, 1.7060, 1.7160, 1.6250), (-0.098, 0.0780, 0.0450, 1.6980, 1.7070, 1.6200),
        (-0.128, 0.0600, 0.0380, 1.6780, 1.6850, 1.6200), (-0.138, 0.0500, 0.0330, 1.6500, 1.6530, 1.6200)]


def cap():
    P = Frame((0, 0, 0), FRONT_, X, Z)
    return loft(P, [(f, [(w - 0.002, zb), (w, zb + 0.004), (e, ze), (0.0, zc), (-e, ze), (-w, zb + 0.004), (-w + 0.002, zb)])
                    for f, w, e, ze, zc, zb in CAPS])


def crown():
    """The broad top facet between the cap's creases, a plate of its own colour."""
    P = Frame((0, 0, 0), FRONT_, X, Z)
    return loft(P, [(f, [(e - 0.001, ze - 0.004), (e - 0.001, ze + 0.0008), (0.0, zc + 0.0010), (-e + 0.001, ze + 0.0008), (-e + 0.001, ze - 0.004)])
                    for f, w, e, ze, zc, zb in CAPS])


def shrink(k, n0, s=0.95, at=(0.0, -0.005, 1.700)):
    """The head's parts from `n0` on, a little smaller, its top where it was."""
    for i in range(n0, len(k.parts)):
        v, *rest = k.parts[i]
        k.parts[i] = ([tuple(a + (c - a) * s for c, a in zip(p, at)) for p in v], *rest)


def head(k):
    b, n0 = "head", len(k.parts)
    # The panes: a core of black glass, seen through the windows cut in the housing over it.
    k.add(shell(-0.0024, 0.0), b, "visor", mirror=False)
    W = Frame((0, 0, 0), FRONT_, X, Z)
    frame = cut(cut(shell(0.0), prism(W, PANE, 0.040, 0.2)), side(SIDE_PANE))
    k.add(frame, b, "dark", mirror=False)
    k.add(cap().bevel(0.0010, 1, 14.0), b, "dark", mirror=False)
    k.add(crown(), b, "grey", mirror=False)
    # Worn edges: the brow's lip, the corner posts beside the pane, the cap's creases.
    for sx in (1, -1):
        k.add(rod(fwd(sx * 0.0470, 0.1097, 1.6430), fwd(sx * 0.0215, 0.0878, 1.5460), 0.0017, 6), b, "steel", lod1=False, mirror=False)
        for (f0, _, e0, z0, *_), (f1, _, e1, z1, *_) in zip(CAPS[:3], CAPS[1:4]):
            k.add(rod(fwd(sx * e0, f0, z0 - 0.0004), fwd(sx * e1, f1, z1 - 0.0004), 0.0011, 6), b, "steel", lod1=False, mirror=False)
    k.add(rod(fwd(-0.0478, 0.1125, 1.6475), fwd(0.0478, 0.1125, 1.6475), 0.0016, 6), b, "steel", lod1=False, mirror=False)
    # The jaw: one deep yellow band, a tall cheek under each ear, down and round into a square chin.
    k.add(keep(shell(0.0, 0.0, JAWS), side(JAW)).bevel(0.0020, 1, 22.0), b, "yellow", mirror=False)
    for f, z, x, r_ in ((0.0273, 1.5944, 0.0755, 0.0046), (0.0140, 1.5650, 0.0705, 0.0034), (0.0779, 1.5300, 0.0338, 0.0022)):
        k.add_sym(R.bolt((x, -f, z), Vector((1, -0.35, -0.30)), r=r_, h=0.003), b, "gunmetal", lod1=False)
    k.add_sym(rod(fwd(0.0455, 0.0615, 1.5325), fwd(0.0395, 0.0695, 1.5290), 0.0026, 6), b, "graphite", lod1=False)
    k.add_sym(rod(fwd(0.0612, 0.0453, 1.5650), fwd(0.0545, 0.0349, 1.5390), 0.0012, 5), b, "graphite", lod1=False)
    k.add_sym(R.bolt((0.0765, -0.030, 1.6640), Vector((1, 0, 0.75)), r=0.0050, h=0.003), b, "gunmetal", lod1=False)
    # The ears: a stepped yellow drum on the right, a dark one on the left.
    E = Frame(fwd(0.0, -0.046, 1.621), X + FRONT_ * 0.16, FRONT_ - X * 0.16, Z)  # turned a little to the front
    for sx in (1, -1):
        z = "dark" if sx > 0 or k.kind == "tallyman" else "yellow"
        for s, zone in ((cyl(E, 0.050, 0.072, 0.036, 24, bevel=0.003), "graphite"), (cyl(E, 0.070, 0.0880, 0.0455, 30, bevel=0.004), z),
                        (tube(E, 0.086, 0.1050, 0.0415, 0.0270, 30), z), (tube(E, 0.090, 0.1025, 0.0273, 0.0228, 28), "dark"),
                        (cyl(E, 0.086, 0.1005, 0.0229, 24, bevel=0.002), "graphite")):
            k.add(s if sx > 0 else s.mirrored(), b, zone, mirror=False)
    if k.kind != "tallyman":
        # The amber work lamp, sunk in the brow a little off centre, its housing running back into the cap.
        L = Frame(fwd(0.013, 0.0, 1.6930), FRONT_, X, Z)
        k.add(loft(L, [(-0.040, R.circle(0.008, 24)), (0.010, R.circle(0.0195, 24)), (0.044, se(0.0240, 0.0240, 24, 2.8)), (0.090, se(0.0255, 0.0250, 24, 4.2))])
              .bevel(0.0015, 1, 40.0), b, "dark", mirror=False)
        k.add(tube(L, 0.082, 0.0935, 0.0212, 0.0172, 26), b, "gunmetal", mirror=False)
        k.add(cyl(L, 0.080, 0.0915, 0.0170, 24, bevel=0.003), b, "amber", mirror=False)
    shrink(k, n0, 1.03 if k.kind == "winchman" else 0.99)
    # The neck: a dark column, rams and two rust-red hoses, on `neck_01`.
    nb = "neck_01"
    N = Frame(fwd(0.0, 0.0, 1.38), Vector((0, 0.06, 1)), X, FRONT_)
    k.add(cyl(N, 0.0, 0.20, 0.041, 18), nb, "graphite", mirror=False)
    for h in (0.100, 0.116, 0.132, 0.148):
        k.add(tube(N, h, h + 0.010, 0.0445, 0.03, 18), nb, "gunmetal", lod1=False, mirror=False)
    for s_ in (1, -1):
        piston(k, fwd(s_ * 0.050, -0.016, 1.445), fwd(s_ * 0.036, -0.030, 1.580), 0.0085, nb, mirror=False)
        # A thick hose from behind the jaw down into the collar, half of it in a rust-red sleeve, and one under the chin.
        for z, q in (("graphite", [(0.050, -0.012, 1.575), (0.055, 0.000, 1.545), (0.057, 0.014, 1.515)]),
                     ("rust", [(0.057, 0.012, 1.520), (0.058, 0.026, 1.485), (0.056, 0.036, 1.440)]),
                     ("graphite", [(0.044, -0.036, 1.590), (0.058, -0.028, 1.530), (0.070, -0.020, 1.450)]),
                     ("rust", [(0.012, 0.056, 1.535), (0.013, 0.064, 1.500), (0.014, 0.064, 1.440)])):
            cable(k, [fwd(s_ * x, f, h) for x, f, h in q], 0.0115 if q[0][0] == 0.044 else 0.0078 if q[0][0] > 0.03 else 0.0062, nb, z)


# ------------------------------------------------------------------------------------------------ torso
# z, half width, half depth, chamfer, x, front
CHEST = CHEST_ = [(1.120, 0.098, 0.074, 0.026, 0.0, 0.014), (1.190, 0.116, 0.088, 0.032, 0.0, 0.020),
                  (1.270, 0.136, 0.104, 0.036, 0.0, 0.024), (1.370, 0.144, 0.106, 0.036, 0.0, 0.022),
                  (1.435, 0.130, 0.092, 0.034, 0.0, 0.012), (1.475, 0.092, 0.066, 0.026, 0.0, 0.004)]
SHZ = 1.360  # the shoulders' height
PLATE = ((1.09, 0.054), (1.22, 0.058), (1.30, 0.070), (1.42, 0.074), (1.52, 0.070))  # the vest held open by the chest plate
TAPE = S_.TAPE


def armholes(sh, r):
    for sx in (1, -1):
        S = Frame((sx * 0.092, 0.004, SHZ), X * sx, FRONT_, Z)
        sh = cut(sh, cyl(S, 0.0, 0.2, r, 28))
    return sh


def chest(grow):
    return plate(WZ(), CHEST, bevel=0.007, grow=grow)


def torso(k):
    b = "spine_03"
    add = lambda s, z, lod1=True: k.add(s, b, z, lod1, mirror=False)  # noqa: E731
    add(armholes(chest(0.0), 0.080), "dark")
    if k.kind == "lasher":
        # A steel collar plate over a dark front; the vest is nearly shut.
        add(keep(chest(0.012), prism(WY(), [(0.046, 1.470), (0.050, 1.448), (0.034, 1.402), (-0.034, 1.402), (-0.050, 1.448),
                                            (-0.046, 1.470)], 0.0, 0.3)).bevel(0.003, 2, 40.0), "grey")
    else:
        # A square yellow plate that stands off the chest, cut out at the bottom, a steel collar over it.
        big = [(0.050, 1.440), (0.066, 1.405), (0.062, 1.275), (0.046, 1.222), (0.026, 1.222), (0.020, 1.246), (-0.020, 1.246),
               (-0.026, 1.222), (-0.046, 1.222), (-0.062, 1.275), (-0.066, 1.405), (-0.050, 1.440)]
        wide = 1.04 if k.kind == "winchman" else 0.84
        big = [(x * wide, z) for x, z in big]
        add(keep(chest(0.030), prism(WY(), big, 0.0, 0.3)).bevel(0.004, 2, 40.0), "yellow")
        add(keep(chest(0.020), prism(WY(), [(0.040, 1.474), (0.044, 1.444), (-0.044, 1.444), (-0.040, 1.474)], 0.0, 0.3))
            .bevel(0.003, 2, 40.0), "grey")
        for z, x in ((1.416, 0.050), (1.262, 0.048)):
            f = V_.lerp([(c[0], c[2] + c[5]) for c in CHEST], z)[0] + 0.030
            k.add_sym(R.bolt(fwd(x * wide, f - 0.001, z), FRONT_, r=0.0050, h=0.004), b, "steel", lod1=False)
    # The abdomen under the vest's hem.
    add(wbox(0.0, 0.070, 1.150, 0.030, 0.026, 0.046, ch=0.006, bevel=0.003), "grey")
    add(org(WZ(), [(1.455, 0.098, 0.070, 0.0, 0.004), (1.476, 0.078, 0.060, 0.0, 0.002), (1.492, 0.056, 0.050, 0.0, 0.0)], n=24, p=2.6), "graphite")
    vest(k)
    add(tube(WZ(), 1.456, 1.484, 0.062, 0.044, 28), "gunmetal")


def shoulders(k, x):
    """The dark sockets in the vest's armholes, `x` out from the middle."""
    b = "spine_03"
    S = Frame((x, 0.004, SHZ), X, FRONT_, Z)
    k.add_sym(cyl(S, -0.05, 0.042, 0.064, 28, bevel=0.004), b, "graphite")
    for i in range(3):
        k.add_sym(tube(S, 0.016 + i * 0.012, 0.024 + i * 0.012, 0.0715 - i * 0.004, 0.05, 28), b, "gunmetal" if i != 1 else "rust",
                  lod1=False)


def vest(k):
    """The hi-vis vest: loose cloth with bound edges, reflective tape sewn on, a pocket or patches."""
    b = "spine_03"
    add = lambda s, z, lod1=True: k.add(s, b, z, lod1, mirror=False)  # noqa: E731
    seed = ("lasher", "tallyman", "winchman").index(k.kind)
    v = k.vest = V_.Vest(seed, 1.20 if k.kind == "winchman" else 1.0, *(() if k.kind == "lasher" else ([(z, x * (0.90 if k.kind == "winchman" else 0.88)) for z, x in PLATE],)))
    add(v.sheet(), "vest")
    add(v.sheet([V_.tape(*TAPE)], off=0.0014, thick=0.0012), "vest", False)
    for s in v.binding():
        add(s, "bind", False)

    def pocket(x0, x1, z0, z1, h, zone):
        def puff(p):
            e = min(p.x - x0, x1 - p.x, p.z - z0, z1 - p.z)
            return 0.002 + h * V_.step(-0.004, 0.012, e)
        add(v.sheet([V_.rect(x0, x1, z0, z1, True)], off=puff, thick=0.004), zone)
    if k.kind == "lasher":
        pocket(0.066, 0.122, 1.226, 1.300, 0.015, "canvas")
        pocket(0.062, 0.126, 1.282, 1.310, 0.021, "canvas")
        p = v.on(0.094, 1.291, 0.024)
        add(R.bolt(p, FRONT_, r=0.0045, h=0.003, n=10), "graphite", False)
    for sx in (1, -1):
        x0, x1 = sorted((sx * 0.072, sx * 0.118))
        if k.kind == "winchman":
            pocket(x0, x1, 1.372, 1.424, 0.005, "graphite")
        else:
            pocket(x0, x1, 1.380, 1.418, 0.005, "graphite")
            for i in range(3):
                pocket(x0 + 0.005, x1 - 0.005, 1.384 + i * 0.012, 1.391 + i * 0.012, 0.0115, "gunmetal")
    if k.kind != "lasher":  # a flat pocket under the tape on the right
        pocket(-0.128, -0.078, 1.210, 1.272, 0.006, "canvas")


def waist(k):
    s2, s1, b = "spine_02", "spine_01", "pelvis"
    k.add(org(WZ(), [(0.985, 0.076, 0.060, 0.0, 0.013), (1.02, 0.073, 0.058, 0.0, 0.012), (1.1, 0.074, 0.058, 0.0, 0.014), (1.2, 0.090, 0.068, 0.0, 0.016)],
              n=20, p=2.8), s2, "graphite", mirror=False)
    # Bare vertebrae behind, rams in front, hoses between them.
    for i in range(5):
        z = 1.050 + i * 0.027
        k.add(wbox(0.0, -0.046, z, 0.022, 0.016, 0.0095, ch=0.004, bevel=0.002), s2, "gunmetal", mirror=False)
    for i in range(7):  # ribs, wider toward the chest and the hips
        z = 0.982 + i * 0.024
        w_ = 0.087 + 1.1 * (z - 1.045) ** 2 + 0.004 * (i % 2)
        k.add(loft(WZ(), [(z + dz, se(w_ + e, w_ * 0.79 + e, 22, 2.8, 0.0, 0.013)) for dz, e in
                          ((-0.0085, -0.003), (-0.005, 0.003), (0.005, 0.003), (0.0085, -0.003))]), s2 if i > 2 else s1, ("gunmetal", "graphite")[i % 2], lod1=i % 2 == 0, mirror=False)
    for s_ in (1, -1):
        piston(k, fwd(s_ * 0.054, 0.072, 1.030), fwd(s_ * 0.074, 0.080, 1.165), 0.0098, s2, mirror=False)
        cable(k, [fwd(s_ * 0.074, 0.030, 1.03), fwd(s_ * 0.092, 0.034, 1.08), fwd(s_ * 0.092, 0.030, 1.13),
                  fwd(s_ * 0.080, 0.03, 1.18)], 0.0065, s2, "graphite" if s_ > 0 else "rust")
    # The abdomen's armour strip.
    k.add(plate(WZ((0, 0, 0)), [(1.040, 0.020, 0.008, 0.004, 0.0, 0.082), (1.110, 0.027, 0.009, 0.004, 0.0, 0.083),
                                (1.160, 0.034, 0.009, 0.004, 0.0, 0.084)], bevel=0.003), s2, "grey", mirror=False)
    k.add(org(WZ(), [(0.9, 0.078, 0.058, 0.0, 0.014), (1.03, 0.074, 0.060, 0.0, 0.014)], n=20, p=2.8), s1, "graphite", mirror=False)
    # A thin leather strap, slung low over the hips and down to the pouch on the right.
    m0 = len(k.parts)
    ST = [(0.982, 0.095, 0.073, 0.0, 0.014), (1.000, 0.094, 0.072, 0.0, 0.014)]
    k.add(cut(org(WZ(), ST, n=28, p=2.8, steps=1), org(WZ(), [(0.9, *ST[0][1:]), (1.1, *ST[1][1:])], n=28, p=2.8, steps=1, grow=-0.004)),
          s1, "leather", mirror=False)
    k.add(wbox(0.018, 0.0875, 0.991, 0.014, 0.004, 0.013, ch=0.003, bevel=0.0015), s1, "steel", mirror=False)
    for i in range(m0, len(k.parts)):
        v, *rest = k.parts[i]
        k.parts[i] = ([(x, y, z + x * 0.32) for x, y, z in v], *rest)
    # The pelvis: a dark body, a narrow yellow codpiece, a grey plate behind.
    PV = [(0.806, 0.026, 0.036, 0.0, 0.010), (0.830, 0.042, 0.054, 0.0, 0.012), (0.875, 0.062, 0.066, 0.0, 0.014),
          (0.925, 0.074, 0.072, 0.0, 0.016), (0.990, 0.080, 0.070, 0.0, 0.016)]
    k.add(org(WZ(), PV, n=24, p=3.0), b, "graphite", mirror=False)
    vol = org(WZ(), PV, n=24, p=3.4, grow=0.012)
    for poly, f0, f1, zone in (([(0.046, 0.984), (0.046, 0.940), (0.040, 0.886), (0.031, 0.838), (0.019, 0.806), (-0.019, 0.806),
                                 (-0.031, 0.838), (-0.040, 0.886), (-0.046, 0.940), (-0.046, 0.984)], 0.0, 0.4,
                                "dark" if k.kind in ("lasher", "winchman") else "yellow"),
                               ([(0.050, 0.976), (0.044, 0.915), (0.020, 0.860), (-0.020, 0.860), (-0.044, 0.915),
                                 (-0.050, 0.976)], -0.4, 0.0, "grey")):
        k.add(keep(vol, prism(WY(), poly, f0, f1)).bevel(0.003, 2, 40.0), b, zone, mirror=False)
    k.add_sym(R.bolt(fwd(0.034, 0.090, 0.950), FRONT_, r=0.0045, h=0.004), b, "steel", lod1=False)
    # The hips: thick ribbed joints that fill the space from the shield out into the thighs.
    h, o = k.head("thigh_l"), OUT.get(k.kind, 0.0)
    g = 1.0 + (fat(k) - 1.0) * 0.35
    H = Frame(h + Vector((0, 0.002, 0.020)), X, FRONT_, Z)
    k.add_sym(cyl(H, -0.056, 0.030 + 0.9 * o, 0.052 * g, 26, bevel=0.004), b, "graphite")
    n = 7
    for i in range(n):
        x0 = -0.052 + (0.074 + 0.9 * o) * i / (n - 1)
        rr = (0.057 + 0.009 * math.sin(math.pi * (i + 0.6) / n)) * g
        k.add_sym(loft(H, [(x0 + dx, R.circle(rr + e, 28)) for dx, e in ((-0.0065, -0.005), (-0.0035, 0.0), (0.0035, 0.0), (0.0065, -0.005))]), b,
                  ("graphite", "dark")[i % 2], lod1=i % 2 == 0)


# ------------------------------------------------------------------------------------------------ arms
def arms(k):
    """Bone frames on the T-pose arm: axis 0 along it, axis 1 front, axis 2 up (the outside when it hangs)."""
    b = "upperarm_l"
    U = bulk(k.bone_frame(b), 1.05 * fat(k))
    Lu = k.length(b)
    k.add(sphere(k.head(b), 0.050, 20, 14), b, "gunmetal")
    g = 1.0 + (fat(k) - 1.0) * 0.7
    J = Frame(k.head(b), FRONT_ * g, X * g, Z * g)
    k.add(cyl(J, -0.066, 0.066, 0.040, 24, bevel=0.005), b, "gunmetal")
    for sg in (1, -1):
        k.add(tube(J, min(sg * 0.064, sg * 0.071), max(sg * 0.064, sg * 0.071), 0.034, 0.024, 24), b, "dark", lod1=False)
        k.add(cyl(J, min(sg * 0.064, sg * 0.076), max(sg * 0.064, sg * 0.076), 0.021, 8, bevel=0.002), b, "gunmetal", lod1=False)
    # The square shoulder slab: a box open toward the arm, hung close over the joint.
    SL = [(-0.086, 0.054, 0.028, 0.006, 0.0, 0.054), (-0.076, 0.060, 0.034, 0.007, 0.0, 0.054), (0.068, 0.060, 0.033, 0.007, 0.0, 0.054),
          (0.078, 0.054, 0.027, 0.006, 0.0, 0.054)]
    slab = cut(plate(U, SL, bevel=0.0035), box(U, (-0.004, 0.0, 0.040), (0.071, 0.050, 0.036)))
    two(k, slab, b, "yellow", "yellow")
    k.add(box(U, (-0.004, 0.0, 0.0745), (0.070, 0.049, 0.002)), b, "graphite")
    for sg in (1, -1):
        k.add(box(U, (0.010, sg * 0.030, 0.055), (0.013, 0.009, 0.021), bevel=0.002), b, "gunmetal")
    bolts(k, U, [(-0.066, -0.045), (-0.066, 0.045), (0.058, -0.045), (0.058, 0.045)], 2, b, 0.0875, 0.0052)
    bolts(k, U, [(-0.062, 0.056), (0.054, 0.056)], 1, b, 0.0600, 0.0046)
    # The upper arm: a slim core, a grey block, a ram on its underside.
    k.add(cyl(U, 0.02, Lu, 0.027, 16), b, "graphite")
    UP = [(0.070, 0.041, 0.037, 0.007, 0.0, 0.005), (0.080, 0.047, 0.043, 0.008, 0.0, 0.005), (Lu - 0.048, 0.046, 0.042, 0.008, 0.0, 0.004),
          (Lu - 0.038, 0.039, 0.036, 0.007, 0.0, 0.003)]
    up = recess(plate(U, UP, bevel=0.0035), U, UP, oct_(-0.016, 0.020, 0.112, Lu - 0.088, 0.003), 1, 0.005)
    two(k, up, b, *hue(k, "upper", "grey", "grey"))
    k.add(box(U, (0.126, 0.0405, 0.002), (0.012, 0.004, 0.015), bevel=0.001), b, "cell", lod1=False)
    bolts(k, U, [(0.106, -0.030), (Lu - 0.058, 0.028)], 2, b, 0.0475, 0.0038)
    piston(k, U.p(0.075, -0.014, -0.046), U.p(Lu - 0.008, -0.012, -0.036), 0.0078, b)
    cable(k, [U.p(0.05, 0.030, -0.036), U.p(0.12, 0.038, -0.046), U.p(Lu - 0.05, 0.034, -0.044), U.p(Lu + 0.02, 0.022, -0.034)],
          0.005, b, "graphite", mirror=True)
    # The elbow: a bare double hinge.
    lb = "lowerarm_l"
    L = bulk(k.bone_frame(lb), SLIM.get(k.kind, 1.0) * fat(k))
    Ll = k.length(lb)
    E = Frame(k.head(lb), L.a[2] * 1.12, L.a[0] * fat(k) ** 0.7, L.a[1])
    k.add(cyl(E, -0.036, 0.036, 0.030, 22, bevel=0.004), lb, "graphite")
    for x0, x1 in ((-0.045, -0.026), (0.026, 0.045)):
        k.add(cyl(E, x0, x1, 0.041, 26, bevel=0.005), lb, "gunmetal")
    k.add(tube(E, 0.043, 0.049, 0.031, 0.022, 26), lb, "dark", lod1=False)
    k.add(cyl(E, 0.043, 0.052, 0.009, 6), lb, "steel", lod1=False)
    # The forearm: a dark frame under a long angular guard with a square elbow end.
    k.add(plate(L, [(0.02, 0.030, 0.028, 0.010, 0.0, 0.0), (Ll - 0.02, 0.023, 0.022, 0.008, 0.0, 0.0)], bevel=0.003), lb,
          "graphite")
    FO = [(0.034, 0.040, 0.036, 0.013, -0.004, 0.004), (0.066, 0.051, 0.045, 0.017, -0.004, 0.006),
          (0.130, 0.046, 0.041, 0.016, -0.002, 0.005), (Ll - 0.030, 0.034, 0.031, 0.011, 0.0, 0.002),
          (Ll - 0.016, 0.030, 0.027, 0.010, 0.0, 0.001)]
    fore = plate(L, FO, bevel=0.0045)
    fore = cut(fore, box(L, (0.13, 0.0, -0.06), (0.30, 0.020, 0.045)))  # open along the underside
    fore = recess(fore, L, FO, oct_(-0.010, 0.012, 0.090, Ll - 0.085, 0.004), 1, 0.005, -1)
    two(k, fore, lb, *hue(k, "fore", "yellow", "yellow"))
    if k.kind == "winchman":  # black bands on the guard
        for c in (0.092, 0.150):
            k.add(over(L, FO, [(c, -0.060), (c + 0.018, -0.060), (c + 0.040, 0.060), (c + 0.022, 0.060)], 2, 0.0012, bevel=0.0005), lb, "dark")
    for i in range(4):
        k.add(box(L, (0.098 + i * (Ll - 0.19) / 3, -0.046 + 0.0025 * i, 0.001), (0.0024, 0.004, 0.0085), bevel=0.0007), lb,
              "gunmetal", lod1=False)
    bolts(k, L, [(0.066, 0.026), (0.112, 0.026)], 2, lb, 0.0480, 0.0040)
    bolts(k, L, [(Ll - 0.064, 0.016)], 2, lb, 0.0365, 0.0040)
    # The guard's square end that stands off behind the elbow.
    EG = [(-0.070, 0.036, 0.011, 0.004, -0.004, 0.056), (0.034, 0.042, 0.013, 0.005, -0.004, 0.058)]
    one(k, plate(L, EG, bevel=0.003), lb, True, hue(k, "elbow", "yellow", "yellow")[1])
    bolts(k, L, [(-0.052, -0.026), (-0.052, 0.018), (0.014, -0.028), (0.014, 0.020)], 2, lb, 0.0695, 0.0044, right=True)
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
    T = bulk(k.bone_frame(b), 1.12 * fat(k) * THIGH.get(k.kind, 1.0))
    Lt = k.length(b)
    q = Lt / 0.36
    k.add(cyl(T, 0.02, Lt - 0.01, 0.034, 16), b, "graphite")
    # A square-edged box, wider toward the knee, its front corners cut away, open over the knee.
    fc = lambda a, b: (a, b, b, a)  # noqa: E731  (chamfers: the front corners, the back ones)
    TH = [(0.010 * q, 0.060, 0.032, fc(0.010, 0.007), 0.004, 0.020), (0.070 * q, 0.060, 0.038, fc(0.011, 0.008), 0.005, 0.019),
          (0.092 * q, 0.062, 0.056, fc(0.012, 0.009), 0.007, 0.010), (0.190 * q, 0.065, 0.057, fc(0.013, 0.009), 0.008, 0.008),
          (0.276 * q, 0.064, 0.056, fc(0.013, 0.009), 0.008, 0.007), (0.320 * q, 0.056, 0.053, fc(0.012, 0.008), 0.008, 0.006)]
    tk = dict(slant=(-0.2, 0.0))
    th = plate(T, TH, bevel=0.004, **tk)
    F2 = Frame(T.p(), T.a[2], T.a[0], T.a[1])
    th = cut(th, prism(F2, [(0.225 * q, -0.2), (0.240 * q, -0.030), (0.29 * q, -0.004), (0.5, 0.0), (0.5, -0.2)], -0.034, 0.034))
    th = cut(th, prism(A.lay(T, 1), [(-0.033, 0.258 * q), (0.047, 0.258 * q), (0.056, 0.5), (-0.042, 0.5)], 0.0, 0.3))
    two(k, th, b, *hue(k, "thigh", "dark", "yellow"))
    # The outer panel, stepped; a seam across, bolts at the corners.
    k_side = over(T, TH, [(0.040 * q, -0.040), (0.040 * q, 0.030), (0.150 * q, 0.036), (0.150 * q, 0.010), (0.176 * q, -0.006),
                          (0.176 * q, -0.040)], 2, 0.0035, **tk)
    two(k, k_side, b, *hue(k, "thigh_side", "grey", "yellow"))
    k.add(over(T, TH, oct_(-0.024, 0.024, 0.090 * q, 0.200 * q, 0.004), 1, 0.0036, -1, **tk), b, "dark")
    # The dark panel on the inside, stepped at its front corner.
    k.add(over(T, TH, [(0.100 * q, -0.060), (0.100 * q, 0.022), (0.158 * q, 0.022), (0.176 * q, 0.004), (0.214 * q, 0.004), (0.226 * q, -0.010),
                       (0.226 * q, -0.060)], 2, 0.0036, -1, **tk), b, "dark")
    bolts(k, T, [(0.226 * q, -0.020), (0.226 * q, 0.034), (0.066 * q, 0.012)], 1, b, 0.0735, 0.0046)
    bolts(k, T, [(0.056 * q, 0.018), (0.056 * q, -0.028), (0.214 * q, 0.022), (0.214 * q, -0.030)], 2, b, 0.0640, 0.0044)
    k.add(box(T, (0.232 * q, -0.022, 0.0640), (0.013, 0.008, 0.002), bevel=0.001), b, "cell", lod1=False)
    for c2 in (0.018, -0.016):
        k.add(rod(T.p(0.205 * q, -0.030, c2), T.p(Lt + 0.010, -0.030, c2), 0.0115, 12), b, "gunmetal")
    k.add(box(T, (0.292 * q, 0.026, 0.007), (0.036, 0.018, 0.026), ch=0.004, bevel=0.002), b, "graphite")  # the joint in the arch
    # The knee: bare drums and a square yellow cap standing off in front.
    C = bulk(k.bone_frame(cb), 1.15 * fat(k) * SHIN.get(k.kind, 1.0))
    kn = {"lasher": 0.90, "tallyman": 0.90, "winchman": 0.80}.get(k.kind, 1.0)
    Lc = k.length(cb)
    kf = max(1.0, fat(k) * 0.9) if k.kind in BOOT else 1.0
    K = Frame(k.head(cb), X, FRONT_, Z)
    K.a = [a * kf for a in K.a]
    k.add(cyl(K, -0.044, 0.044, 0.038, 24, bevel=0.004), cb, "graphite")
    for x0, x1, r in ((0.038, 0.066, 0.041), (-0.066, -0.038, 0.041)):
        k.add(cyl(K, x0, x1, r, 26, bevel=0.005), cb, "gunmetal")
    for i, r in enumerate((0.032, 0.021)):
        k.add(tube(K, 0.065, 0.0685 + 0.003 * i, r, r - 0.006, 26), cb, "dark", lod1=False)
        k.add(tube(K, -0.0685 - 0.003 * i, -0.065, r, r - 0.006, 26), cb, "dark", lod1=False)
    k.add(cyl(K, 0.064, 0.074, 0.010, 6), cb, "steel", lod1=False)
    KC = [(-0.072, 0.015, 0.040 * kn, fc(0.006, 0.002), 0.056, 0.0), (-0.056, 0.022, 0.047 * kn, fc(0.009, 0.002), 0.058, 0.0),
          (0.016, 0.026, 0.049 * kn, fc(0.010, 0.002), 0.060, 0.0), (0.050, 0.022, 0.047 * kn, fc(0.009, 0.002), 0.054, 0.0),
          (0.088, 0.011, 0.040 * kn, fc(0.006, 0.002), 0.046, 0.0)]
    cap = cut(plate(C, KC, bevel=0.0030), prism(A.lay(C, 1), [(-0.031 * kn, -0.2), (0.031 * kn, -0.2), (0.025 * kn, -0.044), (-0.025 * kn, -0.044)], 0.0, 0.3))
    cap = cut(cap, prism(A.lay(C, 1), [(-0.023 * kn, 0.054), (0.023 * kn, 0.054), (0.030 * kn, 0.2), (-0.030 * kn, 0.2)], 0.0, 0.3))
    k.add(box(C, (0.086, 0.046, 0.0), (0.034, 0.010, 0.017 * kn), ch=0.003, bevel=0.002), cb, "graphite")
    two(k, cap, cb, "yellow", "yellow")
    for sg in (1, -1):
        k.add(box(C, (0.010, 0.030, sg * 0.030), (0.014, 0.022, 0.006), bevel=0.0015), cb, "gunmetal", lod1=False)
        bolts(k, C, [(-0.034, sg * 0.031 * kn), (0.040, sg * 0.031 * kn)], 1, cb, 0.0815, 0.0040)
    # The calf: a hard wedge, widest under the knee, over a bare lower strut.
    c = Lc / 0.46
    CA = [(0.060 * c, 0.044, 0.044, fc(0.012, 0.008), -0.008, 0.0), (0.084 * c, 0.060, 0.056, fc(0.020, 0.012), -0.010, 0.0),
          (0.168 * c, 0.060, 0.057, fc(0.022, 0.012), -0.009, 0.0), (0.236 * c, 0.050, 0.044, fc(0.016, 0.010), -0.004, 0.0),
          (0.360 * c, 0.042, 0.037, fc(0.011, 0.008), 0.002, 0.0), (0.380 * c, 0.038, 0.035, fc(0.010, 0.008), 0.002, 0.0)]
    ca = plate(C, CA, bevel=0.004)
    S = Frame(C.p(), C.a[2], C.a[0], C.a[1])
    ca = cut(ca, prism(S, [(0.5, -0.2), (0.282 * c, -0.2), (0.295 * c, -0.022), (0.345 * c, 0.002), (0.5, 0.006)], -0.2, 0.2))
    ca = cut(ca, prism(A.lay(C, 1), [(-0.016, 0.352 * c), (0.016, 0.352 * c), (0.020, 0.6), (-0.020, 0.6)], 0.0, 0.3))
    ca = cut(ca, prism(A.lay(C, 1), [(-0.014, 0.0), (0.014, 0.0), (0.011, 0.086 * c), (-0.011, 0.086 * c)], 0.0, 0.3))
    two(k, ca, cb, *hue(k, "calf", "yellow", "grey"))
    # The six-sided plate on the outside, set back.
    hx = [(0.052 * c, -0.048), (0.074 * c, 0.008), (0.150 * c, 0.024), (0.218 * c, -0.006), (0.226 * c, -0.056), (0.110 * c, -0.080)]
    two(k, over(C, CA, hx, 2, 0.0130, bevel=0.0025), cb, *hue(k, "hump", "grey", "grey"))
    k.add(over(C, CA, hx, 2, 0.0060, -1, bevel=0.003), cb, "dark")
    bolts(k, C, [(0.126 * c, 0.022)], 2, cb, 0.0490, 0.0042)
    bolts(k, C, [(0.300 * c, 0.014)], 2, cb, 0.0380, 0.0042)
    bolts(k, C, [(0.124 * c, 0.016), (0.124 * c, -0.016)], 1, cb, 0.0490, 0.0042)
    bolts(k, C, [(0.318 * c, 0.012), (0.318 * c, -0.012)], 1, cb, 0.0415, 0.0042)
    k.add(plate(C, [(0.05, 0.032, 0.030, 0.010, -0.004, 0.0), (0.40 * c, 0.024, 0.024, 0.008, -0.008, 0.0)], bevel=0.003), cb,
          "graphite")
    # The shank down into the ankle, with a collar.
    k.add(plate(C, [(0.340 * c, 0.027, 0.028, 0.008, -0.002, 0.0), (Lc - 0.012, 0.024, 0.026, 0.008, 0.0, 0.0)], bevel=0.003), cb, "dark")
    k.add(plate(C, [(0.402 * c, 0.031, 0.032, 0.009, -0.002, 0.0), (0.424 * c, 0.031, 0.032, 0.009, -0.002, 0.0)], bevel=0.003), cb, "gunmetal")
    for c2 in (0.013, -0.013):
        piston(k, C.p(0.235 * c, -0.048, c2), C.p(Lc - 0.020, -0.044, c2), 0.0080, cb)
    for sx in (1, -1):
        pts = [C.p(0.190 * c, -0.040, -0.022), C.p(0.215 * c, -0.066, -0.026), C.p(0.27 * c, -0.074, -0.030),
               C.p(0.35 * c, -0.056, -0.030), C.p(Lc - 0.03, -0.010, -0.026)]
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
    # Blocks: a heel, a wedge down from the ankle, a broad toe split in two claws.
    P = Frame((cx, 0.0, 0.0), FRONT_, X, Z)
    k.add(plate(P, [(-0.090, 0.024, 0.018, 0.008, 0.0, 0.048), (-0.066, 0.039, 0.028, 0.011, 0.0, 0.056), (0.024, 0.043, 0.030, 0.012, 0.0, 0.058)],
                bevel=0.003), fb, "dark")
    IN = [(-0.012, 0.037, 0.042, 0.012, 0.0, 0.070), (0.040, 0.043, 0.036, 0.013, 0.0, 0.062), (0.108, 0.047, 0.021, 0.010, 0.0, 0.044)]
    k.add(plate(P, IN, bevel=0.003), fb, "grey")
    k.add(over(P, IN, oct_(0.030, 0.100, -0.026, 0.026, 0.006), 2, 0.004), fb, "grey")
    k.add(plate(P, [(-0.082, 0.045, 0.012, 0.004, 0.0, 0.043), (-0.030, 0.048, 0.013, 0.004, 0.0, 0.045)], bevel=0.0025), fb, "grey")
    TO = [(0.108, 0.048, 0.020, 0.009, 0.0, 0.043), (0.150, 0.047, 0.017, 0.008, 0.0, 0.038), (0.186, 0.040, 0.011, 0.006, 0.0, 0.031),
          (0.200, 0.036, 0.006, 0.004, 0.0, 0.027)]
    toe = cut(plate(P, TO, bevel=0.003), wbox(cx, 0.198, 0.05, 0.0105, 0.030, 0.06))
    k.add(cut(toe, wbox(cx, 0.120, 0.072, 0.1, 0.0016, 0.014)), bb, "dark")
    k.add(cut(over(P, TO, oct_(0.122, 0.180, -0.040, 0.040, 0.006), 2, 0.0035), wbox(cx, 0.198, 0.05, 0.0125, 0.032, 0.06)), bb, "grey")
    k.add(wbox(cx + 0.0455, 0.050, 0.056, 0.003, 0.013, 0.009, bevel=0.001), fb, "cell", lod1=False)
    for f in (0.018, 0.084):
        k.add(R.bolt(fwd(cx + 0.0445, f, 0.050), X, r=0.0042, h=0.003), fb, "steel", lod1=False)
    # The tread: steel cleats, up at the toe.
    Zf = WZ()
    k.add(prism(Zf, A.plan(cx, -0.086, 0.108, 0.002), 0.016, 0.031, bevel=0.002), fb, "graphite")
    k.add(prism(Zf, A.plan(cx, 0.108, 0.188, 0.002), 0.016, 0.031, bevel=0.002), bb, "graphite")
    for f0, f1, bone in ((-0.088, -0.054, fb), (-0.046, -0.016, fb), (0.050, 0.074, fb), (0.082, 0.106, fb),
                         (0.112, 0.136, bb), (0.142, 0.166, bb)):
        k.add(prism(Zf, A.plan(cx, f0, f1, 0.003), 0.0, 0.018, bevel=0.002), bone, "gunmetal")


def steel_feet(k):
    """The dockers' feet, from the approved picture: bare steel standing on its own edges, no tread. A faceted toe block
    split at the front, a sloped instep cover that hooks over it, a stepped heel. The ankle's drums are `ankles`."""
    fb, bb = "foot_l", "ball_l"
    cx = k.head(fb).x
    P = Frame((cx, 0.0, 0.0), FRONT_, X, Z)
    H = Frame((cx, 0.0, 0.0), X, FRONT_, Z)

    def block(rows):
        """Along the foot: front, half width at the ground, at the shoulder and its height, at the top and its height."""
        return loft(P, [(f, [(w0, z0), (w, zs), (t, zt), (-t, zt), (-w, zs), (-w0, z0)]) for f, w0, z0, w, zs, t, zt in rows])

    # The toe: a wedge with a flat top and raked cheeks, a square bay cut in its front with a dark block set back in it.
    bay = lambda g: wbox(cx, 0.232, 0.010, 0.0205 + g, 0.040, 0.060)  # noqa: E731
    toe = block([(0.092, 0.050, 0.006, 0.056, 0.046, 0.038, 0.080), (0.128, 0.058, 0.004, 0.064, 0.044, 0.044, 0.072),
                 (0.188, 0.060, 0.003, 0.065, 0.032, 0.047, 0.050), (0.214, 0.054, 0.003, 0.058, 0.022, 0.045, 0.036)])
    k.add(cut(toe, bay(0.0)).bevel(0.0022, 1, 25.0), bb, "grey")
    k.add(wbox(cx, 0.184, 0.020, 0.0195, 0.012, 0.015, bevel=0.002), bb, "graphite")
    k.add(wbox(cx, 0.198, 0.012, 0.0195, 0.006, 0.006, bevel=0.001), bb, "gunmetal", lod1=False)
    # Its shoes: worn plates along the ground, a long one down each cheek and a square one on each claw.
    shoe = block([(0.100, 0.060, 0.0, 0.0645, 0.016, 0.052, 0.024), (0.134, 0.066, 0.0, 0.0705, 0.017, 0.056, 0.026),
                  (0.168, 0.068, 0.0, 0.0715, 0.016, 0.056, 0.024)])
    k.add(cut(shoe, wbox(cx, 0.134, 0.0, 0.050, 0.20, 0.2)).bevel(0.0016, 1, 25.0), bb, "dark")
    tip = block([(0.174, 0.066, 0.0, 0.0700, 0.018, 0.054, 0.027), (0.212, 0.058, 0.0, 0.0620, 0.017, 0.050, 0.025),
                 (0.223, 0.052, 0.0, 0.0550, 0.012, 0.047, 0.018)])
    k.add(cut(tip, bay(0.002)).bevel(0.0018, 1, 25.0), bb, "gunmetal")
    # The instep cover: a sloped box from the ankle down over the toe, its lower edge cut back between two hooks.
    a, b = Vector(fwd(cx, 0.036, 0.122)), Vector(fwd(cx, 0.122, 0.064))
    d = (b - a).normalized()
    L = (b - a).length
    I = Frame(a, d, X, X.cross(d) if X.cross(d).z > 0 else d.cross(X))
    IN = [(0.0, 0.034, 0.024, 0.007, 0.0, -0.008), (L * 0.45, 0.047, 0.026, 0.011, 0.0, -0.008), (L, 0.053, 0.022, 0.012, 0.0, -0.008)]
    cover = plate(I, IN, bevel=0.003)
    cover = cut(cover, box(I, (L, 0.0, 0.020), (0.018, 0.029, 0.020)))
    k.add(cover, fb, "dark")
    panel = over(I, IN, [(0.006, -0.026), (0.006, 0.026), (L - 0.002, 0.040), (L - 0.002, 0.030), (L - 0.022, 0.030),
                         (L - 0.022, -0.030), (L - 0.002, -0.030), (L - 0.002, -0.040)], 2, 0.0040, bevel=0.0012)
    k.add(panel, fb, "grey")
    bolts(k, I, [(0.036, 0.020), (0.036, -0.020)], 2, fb, 0.0218, 0.0034)
    k.add(box(I, (L - 0.021, 0.0, 0.004), (0.004, 0.029, 0.010), bevel=0.001), fb, "graphite", lod1=False)
    for sg in (1, -1):
        k.add(box(I, (L - 0.014, sg * 0.0525, -0.006), (0.012, 0.0028, 0.011), bevel=0.0015), fb, "cell")
        k.add(R.bolt(I.p(L * 0.42, sg * 0.0475, -0.012), X * sg, r=0.0050, h=0.003), fb, "steel", lod1=False)
    # The bare frame under it, from the heel to the toe.
    k.add(prism(H, [(-0.070, 0.014), (-0.060, 0.046), (-0.030, 0.092), (0.040, 0.100), (0.100, 0.052), (0.112, 0.020)], -0.027, 0.027,
                bevel=0.003), fb, "graphite")
    # The heel: an upright wedge behind the ankle over two angular blocks on the ground.
    k.add(prism(H, [(-0.100, 0.022), (-0.096, 0.066), (-0.078, 0.082), (-0.058, 0.078), (-0.034, 0.044), (-0.034, 0.022)], -0.033, 0.033,
                bevel=0.0035), fb, "dark")
    for f0, w, poly in ((0, 0.044, [(-0.116, 0.0), (-0.116, 0.022), (-0.104, 0.034), (-0.084, 0.034), (-0.079, 0.018), (-0.079, 0.0)]),
                        (1, 0.049, [(-0.075, 0.0), (-0.075, 0.020), (-0.052, 0.046), (-0.022, 0.030), (-0.008, 0.012), (-0.008, 0.0)])):
        k.add(prism(H, poly, -w, w, bevel=0.0030), fb, "grey" if f0 else "gunmetal")


def ankles(k, s=1.0):
    """The big steel drums either side of the ankle, and the roller in front of it."""
    fb = "foot_l"
    h = k.head(fb)
    s = 1.12 + (s - 1.0) * 0.6
    J = Frame(h, X, FRONT_, Z)
    k.add(cyl(J, -0.042 * s, 0.042 * s, 0.027 * s, 22, bevel=0.003), fb, "graphite")
    k.add(cyl(Frame(fwd(h.x, 0.030 * s - h.y, h.z + 0.020), X, FRONT_, Z), -0.024 * s, 0.024 * s, 0.021 * s, 22, bevel=0.003), "calf_l", "gunmetal")
    for a, b in ((0.034, 0.057), (-0.057, -0.034)):
        k.add(cyl(J, a * s, b * s, 0.039 * s, 28, bevel=0.005), fb, "gunmetal")
        e = b if a > 0 else a
        g = 1 if a > 0 else -1
        lo, hi = sorted((e * s - g * 0.001, e * s + g * 0.003))
        k.add(tube(J, lo, hi, 0.0300 * s, 0.0225 * s, 28), fb, "dark", lod1=False)
        k.add(cyl(J, *sorted((e * s - g * 0.001, e * s + g * 0.0045)), 0.0205 * s, 24, bevel=0.0015), fb, "steel", lod1=False)


# ------------------------------------------------------------------------------------------------ the kits
def pouch(k, bone, c, h, axes, right=True):
    """A leather pouch with a flap, a strap and a stud. `axes` = (out, up)."""
    out, up = Vector(axes[0]).normalized(), Vector(axes[1]).normalized()
    F = Frame(c, up, up.cross(out), out)
    one(k, box(F, (0, 0, 0), h, ch=0.007, bevel=0.005), bone, right, "leather")
    # The flap: over the top and down the face, its lower corners rounded.
    a, w, r_ = h[0], h[1] + 0.003, h[1] * 0.55
    face = [(a + 0.003, -w), (a + 0.003, w), (-a * 0.02, w), (-a * 0.02 - r_ * 0.6, w - r_ * 0.25), (-a * 0.02 - r_, w - r_),
            (-a * 0.02 - r_, r_ - w), (-a * 0.02 - r_ * 0.6, r_ * 0.25 - w), (-a * 0.02, -w)]
    G = Frame(c, out, F.a[0], F.a[1])
    one(k, prism(G, face, h[2] - 0.002, h[2] + 0.005, bevel=0.002), bone, right, "leather")
    one(k, box(F, (a + 0.001, 0, 0.002), (0.004, w, h[2] + 0.002), bevel=0.002), bone, right, "leather")
    one(k, box(F, (-h[0] * 0.18, 0, h[2] + 0.007), (h[0] * 0.34, 0.0065, 0.0022), bevel=0.001), bone, right, "leather", False)
    one(k, R.bolt(F.p(-h[0] * 0.40, 0, h[2] + 0.009), out, r=0.0045, h=0.002, n=10), bone, right, "steel", False)


def thigh_rig(k):
    """The leather pouch on the right thigh with its strap round the leg."""
    T = bulk(k.bone_frame("thigh_l"), 1.12 * fat(k) * THIGH.get(k.kind, 1.0))
    q = k.length("thigh_l") / 0.36
    pouch(k, "thigh_l", T.p(0.064 * q, 0.004, 0.088), (0.100, 0.047, 0.036), (T.a[1].normalized() + T.a[2].normalized() * 0.25, -T.a[0]))
    s = plate(T, [(0.098 * q, 0.0685, 0.0610, (0.014, 0.010, 0.010, 0.014), 0.008, 0.008), (0.124 * q, 0.0695, 0.0620, (0.014, 0.010, 0.010, 0.014), 0.008, 0.008)], bevel=0.0015)
    one(k, s, "thigh_l", True, "leather")
    one(k, box(T, (0.111 * q, 0.030, 0.0705), (0.012, 0.010, 0.0025), bevel=0.001), "thigh_l", True, "steel", False)


def pouch_strap(k, kx, ky):
    """The strap the pouch hangs from: over the hip's rings to the belt. Drawn where the parts ended up (`kx`, `ky`: how
    much the pelvis was swelled)."""
    T = bulk(k.bone_frame("thigh_l"), 1.12 * fat(k) * THIGH.get(k.kind, 1.0))
    q, o = k.length("thigh_l") / 0.36, OUT[k.kind]
    g = 1.0 + (fat(k) - 1.0) * 0.35
    h = k.head("thigh_l")
    a, rr = math.radians(42.0), 0.068 * g + 0.003  # it lies on the rings, forward of their top
    on = lambda x: Vector((-(h.x + x) * kx, (h.y + 0.002 - rr * math.sin(a)) * ky, h.z + 0.020 + rr * math.cos(a)))  # noqa: E731
    p = T.p(-0.030 * q, 0.030, 0.076)
    k.add(webbing([Vector((-p.x - o, p.y, p.z)), on(0.032 + 0.9 * o), on(0.010 + 0.6 * o), on(-0.015 + 0.3 * o), on(-0.045)], 0.014, 0.004,
                  side=Vector((0.0, -math.cos(a), -math.sin(a)))), "pelvis", "leather", mirror=False)


def sling(k):
    """A leather strap across the vest from the right shoulder to the left hip."""
    v = k.vest
    pts = [v.on(-0.078 + 0.200 * i / 24, 1.462 - 0.300 * i / 24, 0.0075) for i in range(25)]
    # Laid on the cloth all the way: over the shoulder from behind, and round the left side under the arm.
    lie = lambda deg, z: v.at(math.radians(deg), z, 0.0060)  # noqa: E731
    pts = [lie(-d, z) for d, z in ((152, 1.440), (138, 1.460), (120, 1.474), (100, 1.483), (78, 1.483), (60, 1.475))] + pts
    pts += [lie(d, z) for d, z in ((72, 1.140), (88, 1.124), (106, 1.112))]
    k.add(webbing(pts, 0.0145, 0.004, side=Vector((0.83, 0, 0.55))), "spine_03", "leather", mirror=False)
    m = pts[16]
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
    D = Frame(back(-0.020, 0.138, 1.395), Y, X, Z)
    k.add(cyl(D, 0.0, 0.082, 0.030, 20, bevel=0.003), b, "gunmetal", mirror=False)
    k.add(cyl(D, 0.080, 0.092, 0.046, 24, bevel=0.003), b, "yellow", mirror=False)
    k.add(cyl(D, 0.090, 0.100, 0.014, 6), b, "steel", lod1=False, mirror=False)
    for i, (d, rx, rz) in enumerate(((0.022, 0.062, 0.088), (0.043, 0.070, 0.098), (0.064, 0.060, 0.092))):
        ring = [D.p(d, rx * math.sin(t), 0.040 - rz + rz * math.cos(t)) for t in (2 * math.pi * j / 14 for j in range(15))]
        chain(k, ring, b, lod1=(i == 1))
    # Two lashing bars stand behind the right shoulder; their tops stay under the head's.
    for x, lean, top in ((-0.112, -0.034, 1.700), (-0.158, -0.056, 1.672)):
        p0, p1 = back(x + 0.045, 0.150, 1.150), back(x + lean, 0.142, top)
        k.add(rod(p0, p1, 0.0092, 12), b, "gunmetal", mirror=False)
        d = (p1 - p0).normalized()
        k.add(rod(p1 - d * 0.088, p1, 0.0265, 8, bevel=0.004), b, "grey", mirror=False)
        k.add(rod(p1 - d * 0.100, p1 - d * 0.084, 0.0165, 14), b, "steel", lod1=False, mirror=False)
    k.add(box(WZ((-0.092, 0.146, 1.300)), (0, 0, 0), (0.012, 0.044, 0.016), bevel=0.002), b, "gunmetal", mirror=False)
    # The loose chain at the right hip, on the pelvis.
    h = "pelvis"
    for pts in ([(-0.130, 0.110, 1.070), (-0.215, 0.140, 1.030), (-0.268, 0.152, 0.940), (-0.278, 0.154, 0.850), (-0.248, 0.154, 0.800),
                 (-0.212, 0.150, 0.850), (-0.190, 0.140, 0.950), (-0.130, 0.112, 1.050)],
                [(-0.120, 0.116, 1.075), (-0.200, 0.152, 1.050), (-0.222, 0.158, 0.985), (-0.186, 0.152, 0.970), (-0.120, 0.120, 1.030)]):
        chain(k, pts, h, ln=0.048, w=0.031, r=0.0056, lod1=True)
    k.add(box(WZ((-0.112, 0.098, 1.050)), (0, 0, 0), (0.030, 0.034, 0.014), bevel=0.003), h, "gunmetal", mirror=False)


def tallyman(k):
    """The gang's clerk: a yellow hard hat, a tool case with two rods on the back, a tally board at the left hip."""
    h, b = "head", "spine_03"
    # The hat: a shell with a brim that is longer in front, a ridge over the crown, two ribs beside it.
    n0 = len(k.parts)
    DOME = [(1.668, 0.100, 0.126, 0.0, -0.004), (1.700, 0.098, 0.122, 0.0, -0.006), (1.735, 0.084, 0.104, 0.0, -0.008),
            (1.760, 0.058, 0.070, 0.0, -0.010), (1.770, 0.024, 0.030, 0.0, -0.012)]
    k.add(org(WZ(), DOME, n=28, p=2.2), h, "hat", mirror=False)
    k.add(loft(WZ(), [(1.660, se(0.122, 0.150, 32, 2.1, 0.0, 0.016)), (1.666, se(0.123, 0.151, 32, 2.1, 0.0, 0.016)),
                      (1.674, se(0.106, 0.128, 32, 2.1, 0.0, 0.006))]), h, "hat", mirror=False)
    ribs = org(WZ(), DOME, n=28, p=2.2, grow=0.013)
    k.add(keep(ribs, wbox(0.0, -0.030, 1.735, 0.019, 0.125, 0.055)).bevel(0.0025, 1, 40.0), h, "hat", mirror=False)
    # The square block on the front, under the ridge.
    block = loft(Frame((0, 0, 0), FRONT_, X, Z), [(0.040, [(0.031, 1.672), (0.031, 1.738), (-0.031, 1.738), (-0.031, 1.672)]),
                                                   (0.104, [(0.031, 1.672), (0.031, 1.738), (-0.031, 1.738), (-0.031, 1.672)]),
                                                   (0.128, [(0.028, 1.672), (0.028, 1.716), (-0.028, 1.716), (-0.028, 1.672)])])
    k.add(block.bevel(0.0025, 1, 25.0), h, "hat", mirror=False)
    ribs = org(WZ(), DOME, n=28, p=2.2, grow=0.0035)
    for sx in (1, -1):
        k.add(keep(ribs, wbox(sx * 0.052, -0.01, 1.73, 0.0055, 0.100, 0.045)).bevel(0.0012, 1, 40.0), h, "hat", mirror=False)
    for i in range(n0, len(k.parts)):  # down over the brow
        v, *rest = k.parts[i]
        k.parts[i] = ([(x * 1.04, y * 1.04, z - 0.012 - (0.9 * x * x if z < 1.676 else 0.0)) for x, y, z in v], *rest)  # the brim dips at the sides
    # The case on the back, its lid, straps and two rods.
    k.add(box(WZ((0, 0.146, 1.325)), (0, 0, 0), (0.098, 0.088, 0.040), ch=0.012, bevel=0.005), b, "dark", mirror=False)
    k.add(box(WZ((0, 0.150, 1.412)), (0, 0, 0), (0.018, 0.092, 0.044), ch=0.012, bevel=0.004), b, "grey", mirror=False)
    k.add(box(WZ((0, 0.189, 1.302)), (0, 0, 0), (0.046, 0.060, 0.004), ch=0.006, bevel=0.002), b, "grey", mirror=False)
    for sx in (1, -1):
        k.add(box(WZ((sx * 0.050, 0.152, 1.328)), (0, 0, 0), (0.106, 0.010, 0.044), bevel=0.002), b, "leather", mirror=False)
        k.add(box(WZ((sx * 0.050, 0.198, 1.376)), (0, 0, 0), (0.012, 0.013, 0.004), bevel=0.0015), b, "steel", lod1=False, mirror=False)
    for x, top in ((-0.058, 1.735), (-0.086, 1.705)):
        p0, p1 = Vector((x, 0.148, 1.39)), Vector((x - 0.055, 0.166, top))
        k.add(rod(p0, p1, 0.0085, 12), b, "gunmetal", mirror=False)
        k.add(rod(p1 - Vector((0, 0, 0.022)), p1, 0.0115, 12, bevel=0.002), b, "dark", mirror=False)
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


def winchman(k):
    """The heavy: a cable winch across the shoulders, its motor under it, the cable's hook parked at the hip."""
    b = "spine_03"
    AX, AY, AZ = -0.030, 0.215, 1.590  # the drum's axis; its flanges stay under the head's top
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
        k.add(cyl(D, a, c, 0.118, 8, bevel=0.004), b, "dark", mirror=False)
        a, c = sorted((sx * 0.131, sx * 0.140))
        k.add(tube(D, a, c, 0.070, 0.050, 28), b, "gunmetal", mirror=False)
        a, c = sorted((sx * 0.130, sx * 0.152))
        k.add(cyl(D, a, c, 0.032, 24, bevel=0.004), b, "gunmetal", mirror=False)
        a, c = sorted((sx * 0.150, sx * 0.160))
        k.add(cyl(D, a, c, 0.014, 6), b, "steel", lod1=False, mirror=False)
        for i in range(8):
            t = math.pi * (i / 4 + 0.125)
            k.add(R.bolt(D.p(sx * 0.132, 0.086 * math.cos(t), 0.086 * math.sin(t)), X * sx, r=0.0052, h=0.004), b, "steel",
                  lod1=False, mirror=False)
        # The cradle: an arm from the back plate to each end of the axle.
        k.add(box(Frame((sx * 0.098 - 0.030, 0.178, 1.440), Vector((0, 0.24, 1)), X, Vector((0, 1, -0.24))), (0, 0, 0),
                  (0.135, 0.009, 0.022), bevel=0.003), b, "yellow", mirror=False)
    # The carrying handle on the right flange.
    cable(k, [D.p(-0.136, 0.020, 0.094), D.p(-0.176, 0.020, 0.090), D.p(-0.190, 0.012, 0.050), D.p(-0.190, 0.0, -0.040),
              D.p(-0.176, 0.0, -0.082), D.p(-0.136, 0.0, -0.088)], 0.0085, b, "gunmetal")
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
    cable(k, [(0.082, 0.180, 1.262), (0.128, 0.190, 1.275), (0.146, 0.200, 1.380), (0.142, 0.214, 1.520), (0.118, 0.215, 1.588)],
          0.0065, b, "rust")
    cable(k, [(-0.076, 0.176, 1.262), (-0.122, 0.176, 1.240), (-0.130, 0.150, 1.200), (-0.096, 0.090, 1.180)], 0.0065, b, "graphite")
    # The hook, parked on the girdle behind.
    h = "pelvis"
    pts = [(-0.050, 0.096, 0.985), (-0.050, 0.104, 0.940), (-0.050, 0.106, 0.905), (-0.072, 0.108, 0.880), (-0.066, 0.108, 0.852),
           (-0.040, 0.108, 0.846), (-0.022, 0.108, 0.864), (-0.024, 0.108, 0.884)]
    cable(k, pts, 0.0088, h, "yellow")
    k.add(box(WZ((-0.050, 0.100, 0.975)), (0, 0, 0), (0.020, 0.018, 0.012), bevel=0.003), h, "gunmetal", mirror=False)
