"""SC2 "claw", the first scrap robot (art/briefs/player_robots/scrap/SC2_claw_*, _S_scrap.jpg; DIRECTION_LOG 30).

A junk frame pulled off the salvage pile: tall and lanky, faded teal-green paint gone to rust at every edge and in
runs down the plates, mismatched salvaged parts (a tan knee guard, a bare rusted patch welded on the chest, a lighter
teal right forearm), weld beads and dangling cables. A bucket head with one lit, cracked optic and one dead one. Its
LEFT arm is an orange-red crane arm ending in a grabber claw instead of a hand: a hydraulic ram along the upper arm,
hoses looping over the elbow, a wrist rotator and two big jaws. The jaws ride the left hand's finger bones (the upper
jaw on `middle_metacarpal_l`, the lower on `thumb_01_l`), so the game opens and closes them by turning those bones
(`render::rain` and `render::fp_arms`, the claw rig). The right arm is a thin teal arm with a five-finger hand: the
frame holds one-handed guns only.

Bone edits: the clavicles 6.5 cm longer (the shoulders sit under the broad chest's corners as drawn) and the arms
7 cm longer (lanky, the claw hangs to about knee height).

Every coordinate is in metres on the frame's rest skeleton (Rain's T-pose with those edits, 1.70 m, facing -Y, the
robot's RIGHT at -X). `front` coordinates in the WX/WZ frames point to -Y.
"""
import math

from mathutils import Matrix, Vector

import robot_lib as R
from robot_lib import WX, WY, WZ, Frame, bolt, box, crect, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y

PREFIX = "SC2"
LOD1_TRIS = 8000
EMIT_STRENGTH = 4.0
SKELETON = {"clavicle": 0.065, "upperarm": 0.035, "lowerarm": 0.035}
CONCEPT = str(R.REPO / "art" / "briefs" / "player_robots" / "scrap" / "SC2_claw_turnaround_s11.jpg")
# The hero: Rain's jog from the front on its left (the claw reads).
HERO = ("Jog_F", 0.3, (0.8, -1.0, 0.22))
UV_WEIGHTS = {"head": 2.0, "spine_03": 1.2, "hand_r": 1.3, "hand_l": 1.2, "middle_metacarpal_l": 1.2,
              "thumb_01_l": 1.2}
# The claw's jaws: (bone, which side of the hand: +1 the back of the hand, -1 the palm). Each has a socket on its
# bone, `SC2_SOCKET_JawA` / `JawB`, whose X axis is its hinge: turning the bone about it by a positive angle opens
# the jaw (the game's claw rig, `render::rain`).
JAWS = (("middle_metacarpal_l", 1.0, "JawA"), ("thumb_01_l", -1.0, "JawB"))

PALETTE = {
    "teal": dict(color=(0.068, 0.18, 0.128), rough=0.64, metal=0.05, wear=0.62, vary=0.07),
    "teal_lt": dict(color=(0.1, 0.22, 0.16), rough=0.62, metal=0.05, wear=0.55, vary=0.05),
    "orange": dict(color=(0.42, 0.078, 0.028), rough=0.6, metal=0.05, wear=0.6, vary=0.05),
    "rust": dict(color=(0.19, 0.06, 0.022), rough=0.86, metal=0.15, wear=0.15, vary=0.1),
    "tan": dict(color=(0.36, 0.27, 0.15), rough=0.66, metal=0.05, wear=0.6, vary=0.04),
    "iron": dict(color=(0.05, 0.042, 0.037), rough=0.62, metal=0.55, wear=0.3, vary=0.08),
    "graphite": dict(color=(0.02, 0.02, 0.022), rough=0.62, metal=0.3, wear=0.12, vary=0.06),
    "rubber": dict(color=(0.02, 0.02, 0.021), rough=0.86, metal=0.0, wear=0.0, vary=0.0),
    "lens": dict(color=(0.9, 0.74, 0.2), rough=0.2, metal=0.0, wear=0.0, vary=0.0, emit=(1.0, 0.76, 0.16)),
    "lens_dead": dict(color=(0.02, 0.024, 0.028), rough=0.14, metal=0.2, wear=0.0, vary=0.0),
}
LOOK = dict(
    edge=0.7, edge_lift=1.75, edge_power=1.1, chip_color=(0.15, 0.05, 0.018, 1.0), chip_rim=0.3, chip_scale=13.0,
    chip_metal=0.12, chip_rough=0.18, rust=0.9, stain_color=(0.29, 0.1, 0.035, 1.0), stain_max=0.7,
    rust_edge=0.05, rust_gain=8.0, rust_scale=8.0, rust_breakup=1.4, rust_low=0.3, rust_blot=0.45,
    rust_dark=(0.085, 0.03, 0.012, 1.0), rust_light=(0.3, 0.1, 0.03, 1.0),
    dirt_height=0.62, brush=0.8, brush_scale=2.6, blot=0.2, ao_floor=0.42, ao_distance=0.07, lit_base=0.88,
    lit_gain=0.08, stripes=False,
)
SOCKETS = {
    # The back plate's middle (the jetpack mount).
    "Back": ("spine_03", (0.0, 0.118, 1.32)),
}
PANEL = dict(min_area=0.0045, w=0.006, d=0.002)
PANEL_S = dict(min_area=0.0025, w=0.005, d=0.0018)


def wbox(x, f, z, hx, hf, hz, ch=0.0, bevel=0.0, segs=2, panel=None):
    """A world box: centre (x, front, z), half sizes; `front` points to -Y."""
    return box(WX(), (x, f, z), (hx, hf, hz), ch=ch, bevel=bevel, segs=segs, panel=panel)


def fwd(p):
    """A world point given as (x, front, z)."""
    return Vector((p[0], -p[1], p[2]))


def hose(points, r, n=8, steps=5):
    """A hose through world points (a Catmull-Rom curve), round, capped."""
    pts = [Vector(p) for p in points]
    path = []
    for i in range(len(pts) - 1):
        p0, p1, p2, p3 = pts[max(i - 1, 0)], pts[i], pts[i + 1], pts[min(i + 2, len(pts) - 1)]
        for s in range(steps):
            t = s / steps
            t2, t3 = t * t, t * t * t
            path.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2
                               + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    path.append(pts[-1])
    import bmesh
    bm = bmesh.new()
    tangent = (path[1] - path[0]).normalized()
    ref = Z if abs(tangent.dot(Z)) < 0.9 else X
    u = (ref - tangent * ref.dot(tangent)).normalized()
    rings = []
    for i, p in enumerate(path):
        t = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        u = (u - t * u.dot(t)).normalized()  # parallel transport
        v = t.cross(u)
        rings.append([bm.verts.new(p + (u * math.cos(2 * math.pi * k / n) + v * math.sin(2 * math.pi * k / n)) * r)
                      for k in range(n)])
    for r0, r1 in zip(rings, rings[1:]):
        for k in range(n):
            j = (k + 1) % n
            bm.faces.new((r0[k], r0[j], r1[j], r1[k]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    return R._closed(bm)


def welds(k, bone, p0, p1, n=7, r=0.0042):
    """A weld seam: a row of flattened beads between two world points."""
    p0, p1 = Vector(p0), Vector(p1)
    for i in range(n):
        c = p0 + (p1 - p0) * (i / max(n - 1, 1))
        k.add(sphere(c, r, 6, 4, scale=(1.0, 1.0, 1.0)), bone, "iron", lod1=False, mirror=False)


def build(k):
    torso(k)
    waist(k)
    pelvis(k)
    head(k)
    shoulders(k)
    right_arm(k)
    crane_arm(k)
    legs(k)
    # The right hand only: the left is the claw.
    before = len(k.parts)
    k.hand(z_palm="iron", z_back="teal", z_finger="graphite", z_knuckle="iron", width=1.0)
    k.parts[before:] = [p for p in k.parts[before:] if p[3].endswith("_r")]


# ------------------------------------------------------------------------------------------------ torso
CHEST = [  # z, half width, half depth, chamfer, forward offset
    (1.185, 0.118, 0.082, 0.03, 0.008),
    (1.27, 0.168, 0.1, 0.042, 0.012),
    (1.385, 0.198, 0.108, 0.05, 0.01),
    (1.445, 0.172, 0.094, 0.05, 0.0),
]


def chest_front(z):
    pts = [(c[0], c[2] + c[4]) for c in CHEST]
    for (z0, f0), (z1, f1) in zip(pts, pts[1:]):
        if z0 <= z <= z1:
            return f0 + (f1 - f0) * (z - z0) / (z1 - z0)
    return pts[0][1] if z < pts[0][0] else pts[-1][1]


def torso(k):
    b = "spine_03"
    cf = chest_front
    k.add(loft(WZ(), [(z, crect(hx, hd, c, 0.0, of)) for z, hx, hd, c, of in CHEST], bevel=0.012, panel=PANEL),
          b, "teal", mirror=False)
    # Two angular pec plates either side of a centre seam, standing proud of the chest.
    for s in (1, -1):
        sec = lambda z, hw, o: crect(hw, 0.012, (0.0, 0.006, 0.006, 0.0) if s > 0 else (0.006, 0.0, 0.0, 0.006),
                                     s * (hw + 0.008), cf(z) + o)
        k.add(loft(WZ(), [(1.25, sec(1.25, 0.072, 0.004)), (1.33, sec(1.33, 0.1, 0.008)),
                          (1.425, sec(1.425, 0.098, 0.006))], bevel=0.006, panel=PANEL_S), b,
              "teal" if s > 0 else "teal_lt", mirror=False)
    # A bare rusted patch welded over the right pec, its seams beaded.
    k.add(wbox(-0.075, cf(1.36) + 0.026, 1.36, 0.042, 0.004, 0.032, bevel=0.003), b, "rust", mirror=False)
    welds(k, b, fwd((-0.118, cf(1.36) + 0.03, 1.33)), fwd((-0.118, cf(1.36) + 0.03, 1.39)), 6)
    welds(k, b, fwd((-0.11, cf(1.36) + 0.03, 1.395)), fwd((-0.04, cf(1.36) + 0.03, 1.395)), 7)
    for x, z in ((-0.11, 1.33), (-0.04, 1.39)):
        k.add(bolt(fwd((x, cf(1.36) + 0.03, z)), FRONT_, 0.006), b, "iron", lod1=False, mirror=False)
    # Collar round the neck.
    k.add(tube(WZ(), 1.43, 1.468, 0.078, 0.034, 18, 0.0, 0.004), b, "iron", mirror=False)
    # The back: a raised plate with two grilles and a salvage patch.
    k.add(wbox(0.0, -0.105, 1.33, 0.12, 0.012, 0.085, ch=0.02, bevel=0.005, panel=PANEL_S), b, "teal",
          mirror=False)
    for x in (0.06, -0.06):
        k.add(wbox(x, -0.12, 1.385, 0.03, 0.006, 0.018, bevel=0.002), b, "graphite", mirror=False)
        for i in range(3):
            k.add(wbox(x, -0.127, 1.373 + i * 0.012, 0.026, 0.003, 0.0025, bevel=0.001), b, "iron", lod1=False,
                  mirror=False)
    k.add(wbox(0.05, -0.12, 1.28, 0.04, 0.004, 0.03, bevel=0.002), b, "rust", mirror=False)
    welds(k, b, fwd((0.012, -0.125, 1.255)), fwd((0.088, -0.125, 1.255)), 7)
    # Side vents under the arms.
    for s in (1, -1):
        k.add(wbox(s * 0.172, 0.0, 1.3, 0.008, 0.05, 0.03, bevel=0.002), b, "graphite", lod1=False, mirror=False)


# ------------------------------------------------------------------------------------------------ waist
def waist(k):
    # The belly plate hangs from the chest over the exposed spine.
    k.add(wbox(0.0, 0.085, 1.155, 0.07, 0.014, 0.05, ch=0.012, bevel=0.004, panel=PANEL_S), "spine_03", "teal",
          mirror=False)
    k.add(wbox(0.0, 0.1, 1.17, 0.03, 0.004, 0.012, bevel=0.0015), "spine_03", "graphite", lod1=False, mirror=False)
    # spine_02 / spine_01: a dark column with stacked vertebra rings and cables down the sides.
    Cz = Frame((0.0, -0.02, 0.0), Z, X, FRONT_)
    k.add(cyl(Cz, 1.06, 1.2, 0.042, 14, bevel=0.003), "spine_02", "graphite", mirror=False)
    k.add(cyl(Cz, 0.92, 1.07, 0.042, 14, bevel=0.003), "spine_01", "graphite", mirror=False)
    for z, bone in ((1.17, "spine_02"), (1.11, "spine_02"), (1.04, "spine_01"), (0.98, "spine_01")):
        k.add(cyl(Cz, z - 0.016, z + 0.016, 0.07, 16, bevel=0.005), bone, "iron", mirror=False)
    for s in (1, -1):
        k.add(hose([(s * 0.06, 0.02, 1.2), (s * 0.075, 0.03, 1.13), (s * 0.07, 0.02, 1.05), (s * 0.08, 0.0, 0.96)],
                   0.009, 8, 4), "spine_02", "rubber", mirror=False)


# ------------------------------------------------------------------------------------------------ pelvis
def pelvis(k):
    b = "pelvis"
    k.add(loft(WZ(), [(0.82, crect(0.085, 0.07, 0.024, 0.0, 0.008)),
                      (0.89, crect(0.122, 0.085, 0.03, 0.0, 0.008)),
                      (0.95, crect(0.112, 0.08, 0.03, 0.0, 0.008))], bevel=0.01, panel=PANEL), b, "teal",
          mirror=False)
    k.add(loft(WZ(), [(0.83, crect(0.045, 0.01, 0.008, 0.0, 0.086)),
                      (0.935, crect(0.08, 0.01, 0.008, 0.0, 0.098))], bevel=0.004), b, "teal_lt", mirror=False)
    for x, z in ((0.06, 0.915), (-0.06, 0.915)):
        k.add(bolt(fwd((x, 0.108, z)), FRONT_, 0.007), b, "iron", lod1=False, mirror=False)
    k.add(tube(WZ(), 0.945, 0.965, 0.065, 0.04, 16, 0.0, 0.01), b, "iron", mirror=False)


# ------------------------------------------------------------------------------------------------ head
def head(k):
    # A thin neck post with a cable.
    N = Frame((0.0, -0.012, 1.42), Z, X, FRONT_)
    k.add(cyl(N, 0.0, 0.13, 0.022, 12, bevel=0.003), "neck_01", "graphite", mirror=False)
    k.add(cyl(N, 0.05, 0.08, 0.032, 12, bevel=0.003), "neck_01", "iron", mirror=False)
    k.add(hose([(0.02, -0.03, 1.44), (0.04, -0.045, 1.5), (0.03, -0.03, 1.56)], 0.006, 6, 3), "neck_01", "rubber",
          mirror=False)
    b = "head"
    # The bucket: wide at the bottom, narrower at the flat top, a rolled rim at the bottom.
    k.add(loft(WZ(), [(1.53, crect(0.104, 0.092, 0.04, 0.0, 0.012)), (1.705, crect(0.08, 0.072, 0.032, 0.0, 0.008)),
                      (1.72, crect(0.074, 0.066, 0.03, 0.0, 0.008))], bevel=0.008,
               panel=dict(min_area=0.006, w=0.006, d=0.002)), b, "teal", mirror=False)
    k.add(loft(WZ(), [(1.522, crect(0.11, 0.098, 0.042, 0.0, 0.012)), (1.545, crect(0.11, 0.098, 0.042, 0.0,
                                                                                   0.012))],
               bevel=0.005), b, "iron", mirror=False)
    # A dent patch on the top-left of the bucket.
    dent = wbox(0.0, 0.0, 0.0, 0.004, 0.035, 0.022, bevel=0.002).transformed(Matrix.Rotation(math.radians(-6), 4, "Y"))
    k.add(dent.moved((0.092, -0.02, 1.625)), b, "rust", lod1=False, mirror=False)
    # The optics: the robot's left lit and cracked, the right dead.
    for x, lit in ((0.036, True), (-0.04, False)):
        F = Frame((x, 0.0, 1.635), FRONT_, X, Z)
        front = 0.092 + 0.008
        k.add(cyl(F, front - 0.012, front + 0.022, 0.029 if lit else 0.033, 18, bevel=0.003), b, "iron",
              mirror=False)
        k.add(cyl(F, front + 0.012, front + 0.02, 0.021 if lit else 0.025, 18), b, "lens" if lit else "lens_dead",
              mirror=False)
        k.add(tube(F, front + 0.018, front + 0.026, 0.03 if lit else 0.034, 0.022 if lit else 0.026, 18), b,
              "graphite", mirror=False)
    # The crack across the lit lens: two thin dark slivers.
    for a, l in ((35, 0.04), (-50, 0.022)):
        M = Matrix.Rotation(math.radians(a), 4, "Y")
        crack = wbox(0.0, 0.0, 0.0, l / 2, 0.0015, 0.0016).transformed(M).moved(fwd((0.036, 0.121, 1.635)))
        k.add(crack, b, "graphite", lod1=False, mirror=False)
    # The mouth slot and a side ear can on the right.
    k.add(wbox(0.0, 0.095, 1.575, 0.034, 0.008, 0.007, bevel=0.002), b, "graphite", mirror=False)
    E = Frame((-0.088, 0.004, 1.63), -X, FRONT_, Z)
    k.add(cyl(E, 0.0, 0.03, 0.022, 14, bevel=0.003), b, "iron", mirror=False)
    k.add(cyl(E, 0.028, 0.034, 0.014, 12), b, "lens_dead", lod1=False, mirror=False)


# ------------------------------------------------------------------------------------------------ shoulders
def shoulders(k):
    # Right: a teal pad over a dark socket.
    S = k.head("upperarm_l")
    k.add_r(cyl(Frame(S, X, FRONT_, Z), -0.04, 0.035, 0.048, 16, bevel=0.004), "clavicle_l", "iron")
    pad = [(S.x - 0.07, S.z + 0.03), (S.x - 0.03, S.z + 0.075), (S.x + 0.06, S.z + 0.072), (S.x + 0.085, S.z + 0.03),
           (S.x + 0.08, S.z - 0.02), (S.x + 0.04, S.z - 0.03), (S.x - 0.04, S.z - 0.005)]
    k.add_r(prism(WY(), pad, -0.07, 0.07, bevel=0.012, panel=PANEL_S), "clavicle_l", "teal")
    # Left: the crane's shoulder housing, a big orange drum on the joint with a dark hub.
    D = Frame(S, X, FRONT_, Z)
    k.add(cyl(D, -0.05, 0.05, 0.072, 22, bevel=0.008), "clavicle_l", "orange", mirror=False)
    k.add(cyl(D, 0.048, 0.06, 0.05, 20, bevel=0.003), "clavicle_l", "iron", mirror=False)
    k.add(cyl(D, 0.058, 0.066, 0.022, 12), "clavicle_l", "graphite", lod1=False, mirror=False)
    for a in range(6):
        t = 2 * math.pi * a / 6
        k.add(bolt(D.p(0.06, 0.036 * math.cos(t), 0.036 * math.sin(t)), X, 0.005, 0.004), "clavicle_l", "iron",
              lod1=False, mirror=False)
    # The shroud over the drum, open underneath.
    shroud = [(S.x - 0.05, S.z + 0.02), (S.x - 0.02, S.z + 0.088), (S.x + 0.05, S.z + 0.092), (S.x + 0.075, S.z + 0.05),
              (S.x + 0.07, S.z + 0.0), (S.x + 0.04, S.z + 0.055), (S.x - 0.01, S.z + 0.06)]
    k.add(prism(WY(), shroud, -0.082, 0.082, bevel=0.01), "clavicle_l", "orange", mirror=False)


# ------------------------------------------------------------------------------------------------ the right arm
def right_arm(k):
    """Drawn on the left bones and mirrored onto the right."""
    U = k.bone_frame("upperarm_l")
    Lu = k.length("upperarm_l")
    k.add_r(sphere(k.head("upperarm_l"), 0.04, 14, 8), "upperarm_l", "iron")
    k.add_r(loft(U, [(0.04, crect(0.033, 0.035, 0.012)), (Lu - 0.04, crect(0.03, 0.032, 0.011))], bevel=0.007),
            "upperarm_l", "teal")
    k.add_r(cyl(U, Lu - 0.06, Lu - 0.035, 0.038, 14, bevel=0.003), "upperarm_l", "iron")
    L = k.bone_frame("lowerarm_l")
    Ll = k.length("lowerarm_l")
    k.add_r(sphere(k.head("lowerarm_l"), 0.036, 14, 8), "lowerarm_l", "iron")
    k.add_r(cyl(Frame(k.head("lowerarm_l"), L.a[2], L.a[0], L.a[1]), -0.042, 0.042, 0.04, 16, bevel=0.004),
            "lowerarm_l", "iron")
    # A lighter, mismatched forearm shell, wider at the wrist.
    k.add_r(loft(L, [(0.045, crect(0.032, 0.034, 0.012)), (Ll - 0.03, crect(0.038, 0.04, 0.014))], bevel=0.008,
                 panel=PANEL_S), "lowerarm_l", "teal_lt")
    k.add_r(loft(L, [(Ll - 0.03, crect(0.034, 0.036, 0.012)), (Ll + 0.002, crect(0.03, 0.032, 0.01))], bevel=0.004),
            "lowerarm_twist_01_l", "iron")


# ------------------------------------------------------------------------------------------------ the crane arm
def crane_arm(k):
    U = k.bone_frame("upperarm_l")
    Lu = k.length("upperarm_l")
    b = "upperarm_l"
    # A box beam with a dark channel on its front and a hydraulic ram along its top.
    k.add(loft(U, [(0.05, crect(0.05, 0.048, 0.014)), (Lu - 0.03, crect(0.046, 0.045, 0.013))], bevel=0.008,
               panel=PANEL_S), b, "orange", mirror=False)
    k.add(loft(U, [(0.07, crect(0.03, 0.006, 0.0, 0.0, 0.0)), (Lu - 0.05, crect(0.028, 0.006, 0.0, 0.0, 0.0))]
               ).moved(U.a[1] * 0.043), b, "graphite", mirror=False)
    k.add(cyl(U.at(0, 0, 0.062), 0.05, Lu * 0.75, 0.017, 12, bevel=0.003), b, "iron", mirror=False)
    k.add(box(U, (0.06, 0.0, 0.05), (0.022, 0.016, 0.014), bevel=0.003), b, "orange", mirror=False)
    for a in (0.09, Lu - 0.06):
        k.add(bolt(U.p(a, 0.044, 0.02), U.a[1], 0.006, 0.004), b, "iron", lod1=False, mirror=False)
    # Hoses from the back of the upper arm, looping over the elbow (their lower halves ride the forearm).
    E = k.head("lowerarm_l")
    k.add(hose([U.p(0.08, -0.05, 0.02), U.p(Lu * 0.55, -0.075, -0.01), U.p(Lu - 0.01, -0.09, -0.03),
                U.p(Lu + 0.03, -0.085, -0.04)], 0.011, 8, 4), b, "rubber", mirror=False)
    k.add(hose([U.p(0.1, -0.045, 0.045), U.p(Lu * 0.6, -0.06, 0.06), U.p(Lu + 0.02, -0.07, 0.05)], 0.008, 8, 4), b,
          "rubber", mirror=False)
    # The elbow: a dark drum between two orange hinge plates with a big bolt disc.
    L = k.bone_frame("lowerarm_l")
    Ll = k.length("lowerarm_l")
    b = "lowerarm_l"
    H = Frame(E, L.a[1], L.a[0], L.a[2])
    k.add(cyl(H, -0.05, 0.05, 0.046, 18, bevel=0.004), b, "iron", mirror=False)
    for s in (1, -1):
        plate = [(-0.045, -0.04), (0.02, -0.05), (0.09, -0.04), (0.09, 0.04), (0.02, 0.05), (-0.045, 0.04)]
        k.add(prism(Frame(E, L.a[1], L.a[0], L.a[2]), plate, s * 0.05 - 0.012, s * 0.05 + 0.012, bevel=0.005), b,
              "orange", mirror=False)
        k.add(cyl(H, s * 0.062, s * 0.072, 0.03, 16, bevel=0.003), b, "iron", mirror=False)
        k.add(bolt(H.p(s * 0.072, 0.0, 0.0), L.a[1] * s, 0.012, 0.006), b, "graphite", lod1=False, mirror=False)
    # The forearm: an open U-channel with the ram's piston inside, a cap plate at the wrist end.
    k.add(loft(L, [(0.07, crect(0.052, 0.052, 0.013)), (Ll - 0.04, crect(0.056, 0.056, 0.014))], bevel=0.008,
               panel=PANEL_S), b, "orange", mirror=False)
    k.add(loft(L, [(0.09, crect(0.032, 0.006)), (Ll - 0.06, crect(0.034, 0.006))]).moved(L.a[1] * 0.047), b,
          "graphite", mirror=False)
    k.add(cyl(L.at(0, 0, 0.062), -0.02, Ll * 0.45, 0.009, 10), b, "iron", mirror=False)
    k.add(box(L, (Ll * 0.47, 0.0, 0.058), (0.02, 0.016, 0.014), bevel=0.003), b, "orange", mirror=False)
    k.add(hose([L.p(-0.02, -0.085, -0.04), L.p(0.06, -0.075, -0.035), L.p(0.14, -0.052, -0.03),
                L.p(Ll * 0.8, -0.05, -0.02)], 0.011, 8, 4), b, "rubber", mirror=False)
    k.add(hose([L.p(-0.01, -0.07, 0.05), L.p(0.08, -0.06, 0.06), L.p(Ll * 0.7, -0.05, 0.04)], 0.008, 8, 4), b,
          "rubber", mirror=False)
    for a in (0.12, Ll - 0.07):
        k.add(bolt(L.p(a, 0.05, -0.025), L.a[1], 0.006, 0.004), b, "iron", lod1=False, mirror=False)
    welds(k, b, L.p(0.1, 0.0, 0.052), L.p(Ll - 0.08, 0.0, 0.052), 9)
    # The wrist rotator ring.
    Hd = k.bone_frame("hand_l")
    k.add(cyl(Hd, -0.035, 0.0, 0.05, 20, bevel=0.004), "lowerarm_twist_01_l", "iron", mirror=False)
    k.add(cyl(Hd, -0.006, 0.018, 0.044, 20, bevel=0.003), "hand_l", "graphite", mirror=False)
    claw(k, Hd)


def claw(k, Hd):
    """The grabber: a hub on the hand, a cross bar and two jaws on the finger bones (see `JAWS`)."""
    b = "hand_l"
    k.add(box(Hd, (0.045, 0.0, 0.0), (0.032, 0.06, 0.06), ch=0.014, bevel=0.005, panel=PANEL_S), b, "orange",
          mirror=False)
    k.add(box(Hd, (0.078, 0.0, 0.0), (0.006, 0.064, 0.074), bevel=0.003), b, "iron", mirror=False)
    for s in (1, -1):
        k.add(cyl(Frame(Hd.p(0.06, s * 0.066, 0.0), Hd.a[1] * s, Hd.a[0], Hd.a[2]), 0.0, 0.01, 0.02, 12,
                  bevel=0.003), b, "iron", mirror=False)
        k.add(bolt(Hd.p(0.045, s * 0.06, 0.035), Hd.a[1] * s, 0.006, 0.004), b, "iron", lod1=False, mirror=False)
    # Each jaw: a hooked plate (side profile in along / out), extruded across the front axis, with a dark grip
    # edge on the inside of its tip. Hinged at the cross bar.
    hook = [(0.07, 0.042), (0.118, 0.104), (0.27, 0.1), (0.316, 0.05), (0.306, 0.026), (0.27, 0.04),
            (0.25, 0.056), (0.14, 0.06), (0.098, 0.028)]
    teeth = [(0.272, 0.036), (0.304, 0.024), (0.31, 0.036), (0.28, 0.05)]
    for bone, side, sock in JAWS:
        # The hinge socket: X along the hinge (opening is a positive turn), Y along the hand, at the jaw's pin.
        hx = Hd.a[1] * side
        ya = Hd.a[0]
        m = Matrix((hx, ya, hx.cross(ya))).transposed().to_4x4()
        m.translation = Hd.p(0.08, 0.0, 0.035 * side)
        SOCKETS[sock] = (bone, m)
        F = Frame(Hd.o, Hd.a[1], Hd.a[0], Hd.a[2] * side)
        k.add(prism(F, hook, -0.05, 0.05, bevel=0.008, panel=PANEL_S), bone, "orange", mirror=False)
        k.add(prism(F, teeth, -0.052, 0.052, bevel=0.003), bone, "iron", mirror=False)
        k.add(cyl(Frame(Hd.p(0.08, 0.0, 0.035 * side), Hd.a[1], Hd.a[0], Hd.a[2]), -0.05, 0.05, 0.014, 12,
                  bevel=0.003), bone, "iron", mirror=False)
        for a in (0.15, 0.23):
            k.add(bolt(F.p(0.046, a, 0.083), Hd.a[1], 0.006, 0.004), bone, "iron", lod1=False, mirror=False)


# ------------------------------------------------------------------------------------------------ legs
def legs(k):
    T = k.bone_frame("thigh_l")
    Lt = k.length("thigh_l")
    k.add(sphere(k.head("thigh_l"), 0.046, 14, 8), "thigh_l", "iron")
    Hp = Frame(k.head("thigh_l"), X, FRONT_, Z)
    k.add(cyl(Hp, 0.025, 0.075, 0.058, 18, bevel=0.005), "thigh_l", "iron")
    k.add(cyl(Hp, 0.073, 0.082, 0.026, 12), "thigh_l", "graphite", lod1=False)
    # The thigh: a dark strut with a narrow teal plate on its front (lanky: the frame shows its bones).
    k.add(loft(T, [(0.05, crect(0.032, 0.034, 0.01)), (Lt - 0.05, crect(0.028, 0.03, 0.009))], bevel=0.006),
          "thigh_l", "iron")
    k.add(loft(T, [(0.08, crect(0.014, 0.04, 0.008, 0.036, 0.0)), (0.22, crect(0.016, 0.044, 0.008, 0.04, 0.0)),
                   (Lt - 0.08, crect(0.014, 0.036, 0.008, 0.034, 0.0))], bevel=0.005, panel=PANEL_S), "thigh_l",
          "teal")
    k.add(rod(T.p(0.07, -0.03, 0.0), T.p(Lt - 0.07, -0.03, 0.0), 0.009, 8), "thigh_l", "graphite", lod1=False)
    # Knee: dark drums either side.
    K = Frame(k.head("calf_l"), X, FRONT_, Z)
    C = k.bone_frame("calf_l")
    Lc = k.length("calf_l")
    k.add(cyl(K, -0.062, 0.062, 0.04, 16, bevel=0.004), "calf_l", "graphite")
    for s in (1, -1):
        k.add(cyl(K, s * 0.06, s * 0.078, 0.05, 20, bevel=0.004), "calf_l", "iron")
        k.add(cyl(K, s * 0.076, s * 0.084, 0.02, 10), "calf_l", "graphite", lod1=False)
    # The left knee wears a salvaged tan guard; the right a teal cap.
    guard = [(-0.06, 0.0), (0.06, 0.0), (0.075, 0.035), (0.05, 0.06), (-0.05, 0.06), (-0.075, 0.035)]
    G = Frame(k.head("calf_l") + FRONT_ * 0.05, Z, X, FRONT_)
    k.add(prism(Frame(G.o + Z * -0.06, Z, X, FRONT_), [(x * 0.8, y * 0.6) for x, y in guard], 0.0, 0.13,
                bevel=0.008), "calf_l", "tan", mirror=False)
    k.add_r(prism(Frame(G.o + Z * -0.04, Z, X, FRONT_), [(x * 0.7, y * 0.5) for x, y in guard], 0.0, 0.08,
                  bevel=0.007), "calf_l", "teal")
    # Shin: a long box flaring to the ankle, a darker strip behind.
    k.add(loft(C, [(0.06, crect(0.04, 0.042, 0.014, 0.0, 0.004)), (Lc * 0.55, crect(0.052, 0.054, 0.016, 0.004,
                                                                                   0.006)),
                   (Lc - 0.05, crect(0.074, 0.07, 0.02, 0.008, 0.008))], bevel=0.009, panel=PANEL_S), "calf_l",
          "teal")
    k.add(loft(C, [(0.1, crect(0.008, 0.03, 0.003, -0.06, 0.0)), (Lc - 0.08, crect(0.008, 0.04, 0.003, -0.07, 0.0))],
               bevel=0.003), "calf_l", "graphite")
    # Ankle drums and the boot.
    A = Frame(k.head("foot_l"), X, FRONT_, Z)
    k.add(cyl(A, -0.06, 0.07, 0.036, 16, bevel=0.004), "foot_l", "iron")
    k.add(cyl(A, 0.068, 0.078, 0.02, 10), "foot_l", "graphite", lod1=False)
    foot = [(-0.085, 0.0), (0.105, 0.0), (0.112, 0.026), (0.09, 0.064), (0.02, 0.086), (-0.055, 0.094),
            (-0.085, 0.082)]
    fx = k.head("foot_l").x
    k.add(prism(WX(), foot, fx - 0.062, fx + 0.062, bevel=0.009, panel=PANEL_S), "foot_l", "teal")
    k.add(prism(WX(), [(-0.09, 0.0), (0.11, 0.0), (0.11, 0.018), (-0.09, 0.018)], fx - 0.066, fx + 0.066,
                bevel=0.004), "foot_l", "rubber")
    toe = [(0.1, 0.0), (0.195, 0.0), (0.2, 0.018), (0.185, 0.048), (0.105, 0.058)]
    k.add(prism(WX(), toe, fx - 0.058, fx + 0.058, bevel=0.008), "ball_l", "teal")
    k.add(prism(WX(), [(0.098, 0.0), (0.2, 0.0), (0.2, 0.018), (0.098, 0.018)], fx - 0.062, fx + 0.062,
                bevel=0.004), "ball_l", "rubber")
