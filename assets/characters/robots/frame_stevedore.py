"""THE STEVEDORE, the harbour's boss (design/systems/ENEMIES.md C2): a port loader's body with a crane hook for a
right hand. The look is number 1 of art/briefs/harbour_boss/boss_grounded.jpg, with wire rope from the spool on its back
in place of the picture's chain (the user, 2026-12-22).

Drawn at a frame's height on Rain's skeleton, so the frames' clips play on it; the game shows it `SCALE` times bigger,
2.3 m tall. The legs, waist and feet are the dockers' own (`frame_docker.py`), made thicker.
"""
import math

import bmesh
from mathutils import Vector

import docker_sheets as S_
import frame_a1 as A
import frame_docker as D
import robot_lib as R
from frame_a1 import cable, cut, fwd, keep, org, over, oct_, piston, plate, se, wbox
from frame_docker import bolts, bulk, one, two
from robot_lib import WY, WZ, Frame, box, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y
PREFIX = "STV"
SCALE = 1.32
SKELETON = {"clavicle": 0.165, "upperarm": 0.045, "lowerarm": 0.030, "shoulder_lift": 0.030, "thigh": -S_.KNEE_UP, "calf": S_.KNEE_UP}
PALETTE = dict(D.PALETTE)
PALETTE.update(
    orange=dict(color=(0.370, 0.070, 0.018), rough=0.55, metal=0.0, wear=0.8, vary=0.0),
    cream=dict(color=(0.550, 0.520, 0.460), rough=0.55, metal=0.0, wear=0.8, vary=0.0),
    wire=dict(color=(0.115, 0.108, 0.104), rough=0.40, metal=0.7, wear=0.0, vary=0.10),
    cell=dict(color=(0.95, 0.30, 0.02), rough=0.25, metal=0.0, wear=0.0, vary=0.0, emit=(1.0, 0.30, 0.02)),
)
LOOK = D.look("stevedore")
LOOK["sheets"] = [s for s in LOOK["sheets"] if s["on"] == "plate"]
LOOK["plate_red"] += ((0.36, 0.38), (0.54, 0.56))
EMIT_STRENGTH = 3.0
LOD1_TRIS = 10000
UV_WEIGHTS = {"head": 2.0, "spine_03": 1.6, "hand_l": 1.2}
SOCKETS = {"Back": ("spine_03", (0.0, 0.245, 1.24))}
D.PAINT["stevedore"] = dict(thigh=("orange", "yellow"), thigh_front=("orange", "yellow"), thigh_side=("yellow", "yellow"),
                            calf=("orange", "orange"), calf_front=("orange", "orange"))
D.FAT["stevedore"] = 1.34


def build(k):
    k.kind = "stevedore"
    n = len(k.parts)
    D.legs(k)
    # Wide-set: the knees and hips turn about the X axis, so a step sideways leaves their joints true.
    move(k, n, lambda v, s: (v[0] + 0.046 * s, v[1], v[2]))
    n = len(k.parts)
    D.feet(k)
    repaint(k, n, {(f"{b}_{q}", "grey"): z for q in "lr" for b, z in (("foot", "yellow"), ("ball", "orange"))})
    move(k, n, lambda v, s: (s * (0.116 + (abs(v[0]) - 0.070) * 1.44), v[1] * 1.22, v[2] * 1.0))
    n = len(k.parts)
    D.waist(k)
    move(k, n, lambda v, s: (v[0] * 1.34, v[1] * 1.30, v[2]))
    repaint(k, n, {("spine_01", "yellow"): "orange"})
    n = len(k.parts)
    torso(k)
    # Far broader than drawn: the middle keeps its width, the flanks and shoulders move out.
    move(k, n, lambda v, s: (S_.broad(v[0]), v[1], v[2]))
    n = len(k.parts)
    head(k)
    move(k, n, lambda v, s: (v[0] * 0.93, v[1] * 0.93, 1.500 + (v[2] - 1.500) * 0.93 if v[2] > 1.5 else v[2]))
    arm_common(k)
    left_arm(k)
    hook_arm(k)
    spool(k)
    n = len(k.parts)
    k.hand(z_palm="graphite", z_back="gunmetal", z_finger="graphite", z_knuckle="gunmetal", width=1.22)
    k.parts[n:] = [p for p in k.parts[n:] if not p[3].endswith("_r")]  # the right hand is the hook
    F = k.bone_frame("hand_l")
    k.add(plate(F, [(-0.012, 0.036, 0.010, 0.005, 0.0, 0.026), (0.024, 0.053, 0.011, 0.007, 0.0, 0.028),
                    (0.074, 0.049, 0.008, 0.006, 0.0, 0.027)], bevel=0.0035), "hand_l", "yellow", mirror=False)
    for i, (verts, faces, *rest) in enumerate(k.parts):
        seen = {frozenset(f): f for f in faces if len(set(f)) > 2}
        k.parts[i] = (verts, list(seen.values()), *rest)


def move(k, n, f):
    """Moves the corners of the parts from `n` on; `f(corner, side)` with side 1 on the left, -1 on the right."""
    for i in range(n, len(k.parts)):
        verts, faces, crest, bone, *rest = k.parts[i]
        s = -1 if bone.endswith("_r") else 1
        k.parts[i] = ([tuple(f(v, s)) for v in verts], faces, crest, bone, *rest)


def repaint(k, n, table):
    for i in range(n, len(k.parts)):
        v, f, c, bone, zone, *rest = k.parts[i]
        k.parts[i] = (v, f, c, bone, table.get((bone, zone), zone), *rest)


def rope(k, pts, bone, r=0.0078, right=False):
    """Wire rope: three strands wound round each other along a smooth curve."""
    path = [Vector(p) for p in A.spline([tuple(p) for p in pts], 12)]
    run, d0 = 0.0, None
    centre, ref = [], Vector((0.31, 0.52, 0.79))
    for i, p in enumerate(path):
        d = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        run += (p - path[i - 1]).length if i else 0.0
        a = (ref - d * ref.dot(d)).normalized()
        centre.append((p, a, d.cross(a), run))
    for s in range(3):
        bm = bmesh.new()
        rings = []
        for p, a, b, u in centre:
            t = u / 0.052 * 2 * math.pi + s * 2 * math.pi / 3
            c = p + (a * math.cos(t) + b * math.sin(t)) * r * 0.52
            rings.append([bm.verts.new(c + (a * math.cos(q) + b * math.sin(q)) * r * 0.60)
                          for q in (2 * math.pi * j / 6 for j in range(6))])
        for q0, q1 in zip(rings, rings[1:]):
            for j in range(6):
                bm.faces.new((q0[j], q0[(j + 1) % 6], q1[(j + 1) % 6], q1[j]))
        bm.faces.new(rings[0][::-1])
        bm.faces.new(rings[-1])
        sh = R._closed(bm)
        k.add_r(sh, bone, "wire", s == 0) if right else k.add(sh, bone, "wire", s == 0, mirror=False)


# ------------------------------------------------------------------------------------------------ torso
CHEST = [(1.085, 0.108, 0.086, 0.030, 0.0, 0.016), (1.160, 0.168, 0.118, 0.042, 0.0, 0.020),
         (1.262, 0.206, 0.142, 0.050, 0.0, 0.022), (1.362, 0.206, 0.134, 0.048, 0.0, 0.016),
         (1.420, 0.168, 0.106, 0.040, 0.0, 0.006), (1.452, 0.104, 0.074, 0.030, 0.0, 0.000)]
SHOULDER = (0.150, 0.041, 1.342)
STRIPED = [(0.090, 1.222), (0.150, 1.206), (0.194, 1.262), (0.194, 1.356), (0.150, 1.408), (0.090, 1.398)]


def chest(grow):
    return plate(WZ(), CHEST, bevel=0.008, grow=grow)


def holes(sh, r):
    for sx in (1, -1):
        sh = cut(sh, cyl(Frame((sx * SHOULDER[0], *SHOULDER[1:]), X * sx, FRONT_, Z), 0.0, 0.2, r, 32))
    return sh


def torso(k):
    b = "spine_03"
    add = lambda s, z, lod1=True: k.add(s, b, z, lod1, mirror=False)  # noqa: E731
    add(holes(chest(0.0), 0.088), "dark")
    # The chest's front: a yellow keel, striped panels beside it, red flanks, a red yoke over the shoulders.
    keel = [(0.066, 1.446), (0.082, 1.40), (0.080, 1.262), (0.058, 1.210), (-0.058, 1.210), (-0.080, 1.262), (-0.082, 1.40),
            (-0.066, 1.446)]
    add(keep(chest(0.012), prism(WY(), keel, 0.0, 0.4)).bevel(0.004, 2, 40.0), "yellow")
    add(keep(chest(0.017), prism(WY(), [(0.044, 1.352), (0.050, 1.300), (0.036, 1.262), (-0.036, 1.262), (-0.050, 1.300),
                                        (-0.044, 1.352)], 0.0, 0.4)).bevel(0.003, 2, 40.0), "yellow")
    for z in (1.318, 1.298):
        add(keep(chest(0.0185), wbox(0.0, 0.2, z, 0.026, 0.2, 0.0045)), "graphite", False)
    for sx in (1, -1):
        def m(poly):
            return [(x * sx, z) for x, z in (poly if sx > 0 else poly[::-1])]
        add(holes(keep(chest(0.010), prism(WY(), m(STRIPED), 0.02, 0.4)), 0.090).bevel(0.0035, 2, 40.0), "cream")
        flank = [(0.062, 1.112), (0.112, 1.104), (0.2, 1.150), (0.24, 1.215), (0.200, 1.250), (0.152, 1.196), (0.088, 1.212),
                 (0.066, 1.200)]
        add(keep(chest(0.009), prism(WY(), m(flank), -0.02, 0.4)).bevel(0.0035, 2, 40.0), "yellow" if sx > 0 else "orange")
        back = [(0.030, 1.120), (0.110, 1.120), (0.2, 1.200), (0.2, 1.380), (0.150, 1.420), (0.030, 1.420)]
        add(holes(keep(chest(0.010), prism(WY(), m(back), -0.4, -0.06)), 0.092).bevel(0.0035, 2, 40.0), "orange")
        for x, z in ((0.104, 1.236), (0.104, 1.384), (0.180, 1.270)):
            f = 0.176 if x < 0.15 else 0.145
            add(R.bolt(fwd(x * sx, f - (0.012 if z > 1.3 else 0.0), z), FRONT_, r=0.0055, h=0.004), "steel", False)
        yoke = keep(chest(0.0095), wbox(sx * 0.150, 0.0, 1.450, 0.062, 0.3, 0.036))
        add(holes(yoke, 0.090).bevel(0.003, 1, 40.0), "orange")
        add(wbox(sx * 0.120, 0.040, 1.446, 0.022, 0.034, 0.010, bevel=0.003), "dark")
        S = Frame((sx * SHOULDER[0], *SHOULDER[1:]), X * sx, FRONT_, Z)
        add(cyl(S, -0.02, 0.058, 0.074, 30, bevel=0.005), "graphite")
        for i in range(3):
            add(tube(S, 0.026 + i * 0.013, 0.034 + i * 0.013, 0.0835 - i * 0.005, 0.06, 30), "gunmetal" if i != 1 else "rust", i == 0)
        add(tube(S, 0.018, 0.030, 0.096, 0.080, 32), "gunmetal")
    # The amber cell in its cage, low in the chest: the part players take.
    C = WZ((0.0, -0.146, 0.0))
    add(cyl(C, 1.096, 1.196, 0.0235, 20), "cell")
    for z0, z1, r in ((1.074, 1.100, 0.037), (1.190, 1.214, 0.037), (1.068, 1.076, 0.028)):
        add(cyl(C, z0, z1, r, 20, bevel=0.003), "gunmetal")
    for i in range(6):
        t = math.pi * (i / 3 + 1 / 6)
        add(rod((0.031 * math.cos(t), -0.146 + 0.031 * math.sin(t), 1.09), (0.031 * math.cos(t), -0.146 + 0.031 * math.sin(t), 1.20),
                0.0042, 8), "steel", False)
    add(tube(C, 1.143, 1.150, 0.034, 0.024, 20), "gunmetal", False)
    for sx in (1, -1):
        add(wbox(sx * 0.047, 0.128, 1.145, 0.010, 0.026, 0.060, ch=0.004, bevel=0.003), "dark")
    add(tube(WZ(), 1.430, 1.462, 0.072, 0.050, 28), "gunmetal")
    for s_, z in ((1, "graphite"), (-1, "rust"), (1, "graphite"), (-1, "graphite")):
        o = 0.0 if z == "rust" or s_ > 0 else 0.018
        cable(k, [fwd(s_ * (0.176 + o), 0.050, 1.200), fwd(s_ * (0.186 + o), 0.040, 1.130), fwd(s_ * (0.150 + o), 0.020, 1.070),
                  fwd(s_ * 0.110, 0.0, 1.050)], 0.0078, b, z)


# ------------------------------------------------------------------------------------------------ head
def head(k):
    b = "head"
    add = lambda s, z, lod1=True: k.add(s, b, z, lod1, mirror=False)  # noqa: E731
    SK = [(1.500, 0.030, 0.040, 0.012, 0.0, 0.044), (1.528, 0.046, 0.064, 0.018, 0.0, 0.030),
          (1.575, 0.062, 0.084, 0.024, 0.0, 0.014), (1.650, 0.066, 0.088, 0.026, 0.0, 0.010), (1.680, 0.056, 0.076, 0.022, 0.0, 0.008)]
    skull = lambda g: plate(WZ(), SK, bevel=0.004, grow=g)  # noqa: E731
    add(skull(-0.002), "graphite")
    add(keep(skull(0.003), prism(WY(), [(0.050, 1.70), (0.058, 1.60), (0.040, 1.545), (-0.040, 1.545), (-0.058, 1.60), (-0.050, 1.70)],
                                 0.0, 0.3)).bevel(0.003, 2, 40.0), "dark")
    add(keep(skull(0.006), prism(WY(), [(0.026, 1.552), (0.034, 1.530), (0.022, 1.45), (-0.022, 1.45), (-0.034, 1.530),
                                        (-0.026, 1.552)], 0.0, 0.3)).bevel(0.002, 1, 40.0), "orange")
    for i in range(3):
        add(keep(skull(0.0045), wbox(-0.004, 0.2, 1.584 - i * 0.0095, 0.020 - i * 0.002, 0.2, 0.0026)), "graphite", False)
    # The one lamp, on its left; a closed cover where the other was.
    L = Frame(fwd(0.024, 0.0, 1.622), FRONT_, X, Z)
    add(cyl(L, 0.070, 0.112, 0.0285, 26, bevel=0.003), "gunmetal")
    add(tube(L, 0.106, 0.120, 0.0275, 0.0205, 26), "dark")
    add(cyl(L, 0.100, 0.114, 0.0205, 26, bevel=0.004), "amber")
    add(wbox(-0.032, 0.096, 1.622, 0.017, 0.008, 0.013, ch=0.004, bevel=0.002), "gunmetal")
    # The ears.
    E = Frame(fwd(0.0, 0.004, 1.600), X, FRONT_, Z)
    for sx in (1, -1):
        for s, zone in ((cyl(E, 0.05, 0.080, 0.030, 24, bevel=0.004), "gunmetal"),
                        (tube(E, 0.076, 0.090, 0.0285, 0.017, 24), "yellow" if sx < 0 else "dark"),
                        (cyl(E, 0.078, 0.085, 0.0145, 18, bevel=0.002), "graphite")):
            add(s if sx > 0 else s.mirrored(), zone)
    # The hat.
    DOME = [(1.654, 0.088, 0.107, 0.0, 0.008), (1.682, 0.086, 0.104, 0.0, 0.006), (1.712, 0.074, 0.089, 0.0, 0.002),
            (1.734, 0.050, 0.061, 0.0, -0.002), (1.742, 0.020, 0.026, 0.0, -0.004)]
    add(org(WZ(), DOME, n=28, p=2.2), "yellow")
    add(loft(WZ(), [(1.647, se(0.103, 0.131, 32, 2.1, 0.0, 0.018)), (1.653, se(0.104, 0.132, 32, 2.1, 0.0, 0.018)),
                    (1.660, se(0.090, 0.110, 32, 2.1, 0.0, 0.010))]), "yellow")
    ribs = org(WZ(), DOME, n=28, p=2.2, grow=0.0055)
    add(keep(ribs, wbox(0.0, 0.0, 1.71, 0.012, 0.102, 0.044)).bevel(0.002, 1, 40.0), "yellow")
    for sx in (1, -1):
        add(keep(org(WZ(), DOME, n=28, p=2.2, grow=0.0035), wbox(sx * 0.036, 0.0, 1.71, 0.005, 0.088, 0.040)).bevel(0.0012, 1, 40.0),
            "yellow")
        add(wbox(sx * 0.084, 0.062, 1.668, 0.012, 0.014, 0.010, bevel=0.003), "yellow", False)
    nb = "neck_01"
    N = Frame(fwd(0.0, 0.0, 1.38), Vector((0, 0.05, 1)), X, FRONT_)
    k.add(cyl(N, 0.0, 0.17, 0.038, 18), nb, "graphite", mirror=False)
    for h in (0.082, 0.100, 0.118, 0.136):
        k.add(tube(N, h, h + 0.009, 0.0425, 0.03, 18), nb, "gunmetal", lod1=False, mirror=False)
    for s_ in (1, -1):
        cable(k, [fwd(s_ * 0.050, 0.046, 1.435), fwd(s_ * 0.052, 0.058, 1.47), fwd(s_ * 0.040, 0.056, 1.51),
                  fwd(s_ * 0.026, 0.050, 1.535)], 0.0062, nb, "rust")


# ------------------------------------------------------------------------------------------------ arms
def arm_common(k):
    """Shoulder, upper arm and elbow: alike on both sides."""
    b, lb = "upperarm_l", "lowerarm_l"
    U, Lu = k.bone_frame(b), k.length(b)
    k.add(sphere(k.head(b), 0.064, 22, 14), b, "gunmetal")
    J = Frame(k.head(b), U.a[1], U.a[0], U.a[2])
    k.add(cyl(J, -0.078, 0.078, 0.044, 26, bevel=0.005), b, "dark")
    for sg in (1, -1):
        a, c = sorted((sg * 0.074, sg * 0.086))
        k.add(tube(J, a, c, 0.040, 0.026, 26), b, "gunmetal", lod1=False)
        k.add(cyl(J, *sorted((sg * 0.072, sg * 0.084)), 0.017, 6), b, "steel", lod1=False)
    k.add(cyl(U, 0.02, Lu, 0.036, 16), b, "graphite")
    UP = [(0.082, 0.052, 0.046, 0.014, 0.0, 0.006), (0.116, 0.064, 0.056, 0.018, 0.0, 0.006), (0.186, 0.060, 0.052, 0.017, 0.0, 0.005),
          (0.208, 0.046, 0.042, 0.012, 0.0, 0.004)]
    k.add(plate(U, UP, bevel=0.005), b, "grey")
    k.add(over(U, UP, oct_(0.112, 0.190, -0.038, 0.038, 0.012), 2, 0.004), b, "grey")
    k.add(over(U, UP, oct_(-0.026, 0.030, 0.118, 0.184, 0.010), 1, 0.0045), b, "dark")
    bolts(k, U, [(0.122, -0.028), (0.122, 0.028), (0.180, -0.028), (0.180, 0.028)], 2, b, 0.0655, 0.0044)
    piston(k, U.p(0.075, -0.020, -0.058), U.p(Lu - 0.008, -0.016, -0.048), 0.0105, b)
    piston(k, U.p(0.075, 0.020, -0.058), U.p(Lu - 0.008, 0.016, -0.048), 0.0105, b)
    cable(k, [U.p(0.05, 0.050, -0.040), U.p(0.13, 0.062, -0.056), U.p(Lu - 0.04, 0.050, -0.052), U.p(Lu + 0.02, 0.030, -0.040)],
          0.0065, b, "graphite", mirror=True)
    L = k.bone_frame(lb)
    E = Frame(k.head(lb), L.a[2], L.a[0], L.a[1])
    k.add(cyl(E, -0.048, 0.048, 0.040, 24, bevel=0.005), lb, "graphite")
    for x0, x1 in ((-0.060, -0.034), (0.034, 0.060)):
        k.add(cyl(E, x0, x1, 0.047, 26, bevel=0.005), lb, "gunmetal")
    k.add(tube(E, 0.058, 0.067, 0.036, 0.022, 26), lb, "rust", lod1=False)
    k.add(cyl(E, 0.058, 0.068, 0.012, 6), lb, "steel", lod1=False)


def pad(U, s):
    return [(-0.080 * s, 0.070 * s, 0.013, 0.012, 0.0, 0.100), (-0.030, 0.098 * s, 0.020, 0.016, 0.0, 0.108),
            (0.080 * s, 0.098 * s, 0.020, 0.016, 0.0, 0.106), (0.140 * s, 0.074 * s, 0.013, 0.012, 0.0, 0.096)]


def shoulder_pad(k, right, s, zone):
    b = "upperarm_l"
    U = k.bone_frame(b)
    P = pad(U, s)
    one(k, plate(U, P, bevel=0.006), b, right, zone)
    one(k, over(U, P, oct_(-0.052 * s, 0.112 * s, -0.070 * s, 0.070 * s, 0.024), 2, 0.004), b, right, zone)
    for sg in (1, -1):
        one(k, plate(U, [(-0.040, 0.009, 0.026, 0.003, sg * 0.090 * s, 0.084), (0.090 * s, 0.009, 0.022, 0.003, sg * 0.090 * s, 0.082)],
                     bevel=0.003), b, right, zone)
        one(k, box(U, (0.030, sg * 0.052, 0.074), (0.016, 0.010, 0.030), bevel=0.003), b, right, "gunmetal")
    bolts(k, U, [(-0.060 * s, -0.048 * s), (-0.060 * s, 0.048 * s), (0.118 * s, -0.054 * s), (0.118 * s, 0.054 * s)], 2, b, 0.121,
          0.0060, right=right)


def left_arm(k):
    b, tb = "lowerarm_l", "lowerarm_twist_01_l"
    shoulder_pad(k, False, 1.08, "orange")
    L, Ll = k.bone_frame(b), k.length(b)
    core = plate(L, [(0.02, 0.036, 0.034, 0.012, 0.0, 0.0), (Ll - 0.02, 0.028, 0.026, 0.010, 0.0, 0.0)], bevel=0.003)
    one(k, core, b, False, "graphite")
    FO = [(0.040, 0.056, 0.050, 0.016, -0.004, 0.004), (0.078, 0.072, 0.062, 0.022, -0.004, 0.006),
          (0.150, 0.066, 0.056, 0.020, -0.002, 0.005), (Ll - 0.040, 0.046, 0.041, 0.014, 0.0, 0.002),
          (Ll - 0.022, 0.040, 0.036, 0.012, 0.0, 0.001)]
    fore = cut(plate(L, FO, bevel=0.0055), box(L, (0.14, 0.0, -0.08), (0.30, 0.026, 0.060)))
    one(k, fore, b, False, "orange")
    one(k, over(L, FO, oct_(0.070, Ll - 0.050, -0.040, 0.030, 0.012), 2, 0.0045), b, False, "orange")
    one(k, over(L, FO, oct_(-0.024, 0.030, 0.080, Ll - 0.060, 0.010), 1, 0.0045), b, False, "grey")
    bolts(k, L, [(0.082, -0.028), (0.082, 0.020), (0.150, -0.028)], 2, b, 0.0715, 0.0046, right=False)
    for c in (0.016, -0.016):
        one(k, rod(L.p(0.04, c, -0.052), L.p(Ll - 0.016, c * 0.8, -0.034), 0.0085, 12), b, False, "gunmetal")
    one(k, cyl(L, Ll - 0.040, Ll + 0.004, 0.028, 18), tb, False, "graphite")
    for c in (Ll - 0.026, Ll - 0.010):
        one(k, tube(L, c, c + 0.009, 0.034, 0.024, 20), tb, False, "gunmetal", False)


def hook(F):
    """The cargo hook: a forged, tapering sweep in the plane of F's axes 0 and 1, open behind."""
    c0, r0 = 0.262, 0.056
    path = [(0.150, 0.0, 0.017), (0.180, 0.0, 0.018), (0.196, 0.004, 0.020)]
    for i in range(19):
        t = math.radians(24 + i * 14.6)
        fat = 0.0225 + 0.0065 * math.sin(max(0.0, min(math.pi, t - 0.5)))
        path.append((c0 - r0 * math.cos(t), r0 * math.sin(t), fat * (1.0 if i < 11 else 1.0 - 0.72 * ((i - 11) / 7) ** 1.3)))
    bm = bmesh.new()
    rings = []
    for i, (u, v, r) in enumerate(path):
        a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
        d = (F.a[0] * (b[0] - a[0]) + F.a[1] * (b[1] - a[1])).normalized()
        n = d.cross(F.a[2])
        rings.append([bm.verts.new(F.p(u, v, 0.0) + n * x + F.a[2] * y) for x, y in se(r, r * 0.80, 14, 2.6)])
    for a, b in zip(rings, rings[1:]):
        for j in range(14):
            bm.faces.new((a[j], a[(j + 1) % 14], b[(j + 1) % 14], b[j]))
    bm.faces.new(rings[0][::-1])
    bm.faces.new(rings[-1])
    return R._closed(bm)


def hook_arm(k):
    """The right arm: a crane's hook block where the hand was, on wire rope that runs up the arm to the spool."""
    b, lb, hb = "upperarm_l", "lowerarm_l", "hand_l"
    shoulder_pad(k, True, 1.24, "yellow")
    L, Ll = k.bone_frame(lb), k.length(lb)
    r = lambda s, bone, z, lod1=True: one(k, s, bone, True, z, lod1)  # noqa: E731
    FO = [(0.030, 0.076, 0.066, 0.024, 0.0, 0.004), (0.064, 0.112, 0.092, 0.038, 0.0, 0.008),
          (0.166, 0.112, 0.092, 0.038, 0.0, 0.008), (0.212, 0.072, 0.064, 0.024, 0.0, 0.004)]
    r(plate(L, FO, bevel=0.007), lb, "yellow")
    r(over(L, FO, oct_(0.064, 0.166, -0.060, 0.060, 0.020), 2, 0.005), lb, "yellow")
    r(over(L, FO, oct_(-0.044, 0.056, 0.066, 0.160, 0.018), 1, 0.005), lb, "yellow")
    r(over(L, FO, oct_(-0.044, 0.056, 0.066, 0.160, 0.018), 1, 0.005, -1), lb, "grey")
    bolts(k, L, [(0.076, -0.044), (0.076, 0.044), (0.152, -0.044), (0.152, 0.044)], 2, lb, 0.1055, 0.0062, right=True)
    r(plate(L, [(0.19, 0.050, 0.044, 0.014, 0.0, 0.0), (Ll - 0.004, 0.042, 0.038, 0.012, 0.0, 0.0)], bevel=0.004), lb, "dark")
    for c1 in (0.040, -0.040):
        r(rod(L.p(0.18, c1, -0.034), L.p(Ll + 0.004, c1 * 0.8, -0.030), 0.0095, 12), lb, "steel", False)
    # The hook block: two cheeks, the sheave between them, the swivel, the hook.
    H = k.bone_frame(hb)
    r(sphere(k.head(hb), 0.040, 18, 12), hb, "gunmetal")
    CH = [(-0.030, 0.026, 0.0075, 0.004, 0.0), (0.020, 0.046, 0.0085, 0.005, 0.0), (0.094, 0.050, 0.0085, 0.005, 0.0),
          (0.134, 0.028, 0.0075, 0.004, 0.0)]
    for sg in (1, -1):
        rows = [(c, h1, h2, ch, 0.0, sg * 0.034) for c, h1, h2, ch, _ in CH]
        r(plate(H, rows, bevel=0.003), hb, "yellow" if sg > 0 else "grey")
        r(over(H, rows, oct_(0.022, 0.092, -0.028, 0.028, 0.010), 2, 0.004, sg), hb, "orange" if sg > 0 else "dark")
        S = Frame(H.p(0.058, 0.0, 0.0), H.a[2] * sg, H.a[0], H.a[1])
        r(cyl(S, 0.040, 0.054, 0.020, 22, bevel=0.003), hb, "gunmetal")
        r(cyl(S, 0.052, 0.060, 0.010, 6), hb, "steel", False)
    S = Frame(H.p(0.058, 0.0, 0.0), H.a[2], H.a[0], H.a[1])
    r(cyl(S, -0.018, 0.018, 0.036, 28), hb, "graphite")
    for x0, x1 in ((-0.024, -0.014), (0.014, 0.024)):
        r(cyl(S, x0, x1, 0.053, 30, bevel=0.003), hb, "gunmetal")
    r(box(H, (0.128, 0, 0), (0.018, 0.026, 0.024), ch=0.008, bevel=0.004), hb, "gunmetal")
    r(cyl(H, 0.142, 0.160, 0.025, 20, bevel=0.003), hb, "steel")
    r(hook(H), hb, "gunmetal")
    r(rod(H.p(0.203, -0.012, 0.0), H.p(0.250, -0.054, 0.0), 0.0052, 10), hb, "steel", False)  # the safety latch
    # The wire rope down the arm, through an eye on each part.
    # It crosses the elbow and the wrist on their own axles, over a small sheave, so a bend never pulls it apart.
    U, Lu = k.bone_frame(b), k.length(b)
    top, e0, e1 = U.p(0.010, -0.128, 0.050), k.head(lb) + L.a[2] * 0.088, k.head(hb) + H.a[2] * 0.066
    rope(k, [top, U.p(0.090, -0.122, 0.090), U.p(0.175, -0.060, 0.104), e0 + U.a[2] * 0.004, e0 + U.a[0] * 0.012], b, right=True)
    rope(k, [e0 - L.a[0] * 0.012, e0, L.p(0.060, -0.012, 0.118), L.p(0.166, -0.010, 0.116), e1 + L.a[2] * 0.004, e1 + L.a[0] * 0.010],
         lb, right=True)
    rope(k, [e1 - H.a[0] * 0.010, e1, H.p(0.034, -0.040, 0.044), H.p(0.058, -0.056, 0.012), H.p(0.085, -0.044, 0.0)], hb, right=True)
    for at, ax, bone, rr in ((e0, L.a[2], lb, 0.026), (e1, H.a[2], hb, 0.021)):
        for a, c in ((-0.030, -0.011), (0.011, 0.018)):
            r(cyl(Frame(at, ax, L.a[0], L.a[1]), a, c, rr, 22, bevel=0.002), bone, "gunmetal")
        r(cyl(Frame(at, ax, L.a[0], L.a[1]), 0.016, 0.024, 0.009, 6), bone, "steel", False)
    d = (U.p(0.090, -0.122, 0.090) - top).normalized()
    r(rod(top - d * 0.022, top + d * 0.022, 0.0135, 14), b, "graphite")
    for F, c, bone in ((U, (0.150, -0.080, 0.1015), b), (L, (0.112, -0.011, 0.1195), lb)):
        r(tube(F.at(*c), -0.010, 0.010, 0.0165, 0.0095, 18), bone, "steel")
        r(box(F, (c[0], c[1] * 0.8, c[2] - 0.026), (0.008, 0.008, 0.014), bevel=0.002), bone, "gunmetal", False)


# ------------------------------------------------------------------------------------------------ the spool
def spool(k):
    """The wire spool behind the right shoulder, in an open frame, with its motor; a sheave leads the rope to the arm."""
    b = "spine_03"
    add = lambda s, z, lod1=True: k.add(s, b, z, lod1, mirror=False)  # noqa: E731
    F = Frame((-0.128, 0.190, 1.512), X, Y, Z)
    add(cyl(F, -0.084, 0.084, 0.050, 24), "graphite")
    for layer, r, n in ((0, 0.058, 13), (1, 0.068, 13), (2, 0.078, 8)):
        for i in range(n):
            x = -0.074 + i * 0.0122 + (layer % 2) * 0.0061
            if abs(x) > 0.076:
                continue
            add(loft(F, [(x + dx, R.circle(r + e, 26)) for dx, e in ((-0.006, -0.004), (-0.003, 0.002), (0.003, 0.002), (0.006, -0.004))]),
                "wire", layer and i % 2 == 0)
    for sx in (1, -1):
        add(cyl(F, *sorted((sx * 0.080, sx * 0.093)), 0.102, 28, bevel=0.004), "dark")
        add(tube(F, *sorted((sx * 0.092, sx * 0.100)), 0.100, 0.084, 28), "grey")
        add(cyl(F, *sorted((sx * 0.090, sx * 0.114)), 0.030, 24, bevel=0.004), "gunmetal")
        add(cyl(F, *sorted((sx * 0.112, sx * 0.122)), 0.013, 6), "steel", False)
        for i in range(6):
            t = math.pi * (i / 3 + 1 / 6)
            add(cyl(F, *sorted((sx * 0.091, sx * 0.0965)), 0.013, 14, o1=0.058 * math.cos(t), o2=0.058 * math.sin(t)), "graphite", False)
        add(box(Frame((-0.128 + sx * 0.108, 0.176, 1.440), Vector((0, 0.12, 1)), X, Vector((0, 1, -0.12))), (0, 0, 0),
                (0.092, 0.008, 0.024), ch=0.004, bevel=0.003), "yellow")
    add(box(WZ((-0.070, 0.150, 1.352)), (0, 0, 0), (0.030, 0.150, 0.030), ch=0.010, bevel=0.004), "dark")
    # The motor, left of the spine.
    M = Frame((0.095, 0.176, 1.390), Z, X, Y)
    add(cyl(M, -0.090, 0.070, 0.044, 24, bevel=0.006), "grey")
    add(cyl(M, 0.066, 0.088, 0.034, 24, bevel=0.004), "yellow")
    for i in range(6):
        add(tube(M, -0.074 + i * 0.020, -0.067 + i * 0.020, 0.049, 0.038, 24), "gunmetal", False)
    cable(k, [(0.095, 0.176, 1.475), (0.085, 0.185, 1.510), (0.050, 0.190, 1.530), (0.010, 0.190, 1.528)], 0.0075, b, "rust")
    # The lead sheave and the rope from the drum to the shoulder.
    G = Frame((-0.262, 0.176, 1.440), Vector((0.35, 1, 0.1)), Vector((1, -0.35, 0)), Z)
    add(cyl(G, -0.012, 0.012, 0.034, 24, bevel=0.003), "gunmetal")
    add(cyl(G, -0.018, 0.018, 0.012, 8, bevel=0.002), "steel", False)
    add(rod((-0.262, 0.176, 1.440), (-0.205, 0.150, 1.372), 0.011, 12), "dark")
    U = k.bone_frame("upperarm_l")
    end, way = U.p(0.010, -0.128, 0.050), U.p(0.090, -0.122, 0.090)
    end, way = Vector((-end.x, end.y, end.z)), Vector((-way.x, way.y, way.z))
    rope(k, [(-0.178, 0.180, 1.586), (-0.226, 0.180, 1.548), (-0.274, 0.178, 1.490), (-0.294, 0.172, 1.436), end - (way - end).normalized() * 0.030, end + (way - end).normalized() * 0.012], b)
