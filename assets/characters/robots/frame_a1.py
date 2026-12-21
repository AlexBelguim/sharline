"""A1, the android: the slim white frame (art/briefs/player_robots/painted/A_android_turnaround_s13.jpg, DIRECTION_LOG
24 "kept as designed: A"), in the colourway of the user's harbour picture (2026-12-21): bone-white shells over graphite
joints, safety-orange stripes, an olive field pack with a teal light on its back.

A smooth egg helmet with a dark brow housing and a lit visor slit, a round ear disc with a lit ring each side, an
orange stripe over the crown. A slim chest with an orange centre stripe and a graphite line across it, round shoulder
caps, slender limbs with twin orange bands on the upper arms and the thighs, big disc joints at the knees and ankles.
The pack rides the back on two olive straps: a main bag, a top flap, two side pouches and a teal strip light.

The clavicles are 4.5 cm longer than Rain's and the arms 7 cm longer, so the arms hang clear of the chest and both
hands reach a rifle held a little out from it (frames.ron `gun_offset`).

Every coordinate is in metres on the frame's rest skeleton (Rain's T-pose with those edits, 1.70 m, facing -Y, the
robot's RIGHT at -X); the left side is drawn and mirrored. `front` coordinates in the WX/WZ frames point to -Y.
"""
from mathutils import Vector

import robot_lib as R
from robot_lib import WX, WZ, Frame, bolt, box, circle, crect, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y

PREFIX = "A1"
LOD1_TRIS = 8000
EMIT_STRENGTH = 2.5
SKELETON = {"clavicle": 0.045, "upperarm": 0.03, "lowerarm": 0.04}
CONCEPT = str(R.REPO / "art" / "briefs" / "player_robots" / "painted" / "A_android_turnaround_s13.jpg")
HERO = ("Jog_F", 0.3, (-0.8, -1.0, 0.22))
UV_WEIGHTS = {"head": 2.2, "spine_03": 1.3, "hand_l": 1.3, "hand_r": 1.3}

PALETTE = {
    "white": dict(color=(0.56, 0.54, 0.48), rough=0.5, metal=0.0, wear=0.3, vary=0.03),
    "white_dk": dict(color=(0.36, 0.35, 0.32), rough=0.55, metal=0.0, wear=0.3, vary=0.03),
    "orange": dict(color=(0.8, 0.15, 0.01), rough=0.5, metal=0.0, wear=0.15, vary=0.02),
    "olive": dict(color=(0.13, 0.17, 0.05), rough=0.8, metal=0.0, wear=0.15, vary=0.06),
    "olive_dk": dict(color=(0.07, 0.095, 0.03), rough=0.82, metal=0.0, wear=0.12, vary=0.06),
    "graphite": dict(color=(0.02, 0.022, 0.026), rough=0.6, metal=0.3, wear=0.05, vary=0.08),
    "gunmetal": dict(color=(0.11, 0.113, 0.118), rough=0.38, metal=0.45, wear=0.08, vary=0.08),
    "rubber": dict(color=(0.024, 0.024, 0.026), rough=0.88, metal=0.0, wear=0.0, vary=0.0),
    "glow": dict(color=(0.2, 0.85, 0.78), rough=0.2, metal=0.0, wear=0.0, vary=0.0, emit=(0.25, 1.0, 0.86)),
}
LOOK = dict(
    edge=0.4, edge_lift=1.25, edge_power=1.1, chip_color=(0.05, 0.05, 0.052, 1.0), chip_rim=0.35, chip_scale=34.0,
    rust=0.12, stain_color=(0.34, 0.22, 0.12, 1.0), stain_max=0.3, dirt_height=0.3, brush=0.6, brush_scale=2.6,
    blot=0.1, ao_floor=0.72, ao_distance=0.07, lit_base=0.9, lit_gain=0.06, stripes=False,
)
SOCKETS = {
    # The pack's back face (the jetpack mount).
    "Back": ("spine_03", (0.0, 0.225, 1.28)),
}
PANEL = dict(min_area=0.0045, w=0.005, d=0.0016)
PANEL_S = dict(min_area=0.0025, w=0.004, d=0.0014)


def wbox(x, f, z, hx, hf, hz, ch=0.0, bevel=0.0, segs=2, panel=None):
    """A world box: centre (x, front, z), half sizes; `front` points to -Y."""
    return box(WX(), (x, f, z), (hx, hf, hz), ch=ch, bevel=bevel, segs=segs, panel=panel)


def fwd(p):
    """A world point given as (x, front, z)."""
    return Vector((p[0], -p[1], p[2]))


def lerp_sec(secs, a):
    """The section numbers (h1, h2, chamfer, o1, o2) of a lofted shell at `a` along it."""
    if a <= secs[0][0]:
        return secs[0][1]
    for (a0, s0), (a1, s1) in zip(secs, secs[1:]):
        if a0 <= a <= a1:
            t = (a - a0) / (a1 - a0)
            return tuple(u + (v - u) * t for u, v in zip(s0, s1))
    return secs[-1][1]


def shell(F, secs, bevel=0.008, panel=None):
    return loft(F, [(a, crect(*s)) for a, s in secs], bevel=bevel, panel=panel)


def band(F, secs, a0, a1, grow=0.0022):
    """A painted band round a shell from a0 to a1: the shell's own section, `grow` proud."""
    out = []
    for a in (a0, a1):
        h1, h2, c, o1, o2 = lerp_sec(secs, a)
        out.append((a, crect(h1 + grow, h2 + grow, c + grow * 0.4, o1, o2)))
    return loft(F, out)


def build(k):
    torso(k)
    pack(k)
    waist(k)
    pelvis(k)
    head(k)
    shoulders(k)
    arms(k)
    legs(k)
    k.hand(z_palm="graphite", z_back="white", z_finger="white_dk", z_knuckle="graphite", width=1.04)


# ------------------------------------------------------------------------------------------------ torso
# z, (half width, half depth, chamfer, x offset, forward offset)
CHEST = [
    (1.090, (0.105, 0.082, 0.03, 0.0, 0.022)),
    (1.200, (0.142, 0.106, 0.036, 0.0, 0.028)),
    (1.330, (0.152, 0.112, 0.042, 0.0, 0.030)),
    (1.415, (0.125, 0.092, 0.04, 0.0, 0.020)),
]


def cf(z):
    """The chest's front face at height z."""
    s = lerp_sec(CHEST, z)
    return s[1] + s[4]


def cb(z):
    """The chest's back face at height z (front coordinate, negative)."""
    s = lerp_sec(CHEST, z)
    return s[4] - s[1]


def torso(k):
    b = "spine_03"
    k.add(shell(WZ(), CHEST, bevel=0.014, panel=PANEL), b, "white", mirror=False)
    # The orange centre stripe down the chest, and the graphite line across it.
    zs = (1.125, 1.2, 1.33, 1.405)
    k.add(loft(WZ(), [(z, crect(0.026, 0.004, 0.0, 0.0, cf(z) + 0.0015)) for z in zs]), b,
          "orange", mirror=False)
    k.add(band(WZ(), CHEST, 1.232, 1.246, 0.003), b, "graphite", mirror=False)
    # The collar: a dark ring the neck stands in, a white yoke plate in front of it.
    k.add(tube(WZ(), 1.4, 1.44, 0.072, 0.036, 18, 0.0, 0.016), b, "graphite", mirror=False)
    k.add(wbox(0.0, cf(1.4) - 0.004, 1.405, 0.06, 0.012, 0.014, ch=0.006, bevel=0.003), b, "white_dk",
          mirror=False)
    # Chest details: two small vents right of the stripe, a tag and bolts.
    for i in range(3):
        k.add(wbox(-0.07, cf(1.3) + 0.002, 1.286 + i * 0.014, 0.022, 0.003, 0.0035, bevel=0.0012), b, "graphite",
              lod1=False, mirror=False)
    k.add(wbox(0.072, cf(1.375) + 0.002, 1.375, 0.02, 0.003, 0.008, bevel=0.0012), b, "orange", lod1=False,
          mirror=False)
    for x, z in ((0.11, 1.37), (0.1, 1.165)):
        k.add_sym(bolt(fwd((x, cf(z) + 0.001, z)), FRONT_, 0.0055), b, "gunmetal", lod1=False)
    # The lower chest plate: a darker white keel over the belly.
    k.add(wbox(0.0, cf(1.15) + 0.004, 1.15, 0.07, 0.008, 0.042, ch=0.012, bevel=0.003, panel=PANEL_S), b,
          "white_dk", mirror=False)


# ------------------------------------------------------------------------------------------------ the pack
def pack(k):
    b = "spine_03"
    # Straps over the chest's upper sides.
    zs = (1.235, 1.33, 1.41)
    k.add_sym(loft(WZ(), [(z, crect(0.016, 0.004, 0.0, 0.088 - (z - 1.235) * 0.06, cf(z) + 0.002)) for z in zs]), b, "olive_dk")
    k.add_sym(wbox(0.088, cf(1.25) + 0.004, 1.252, 0.019, 0.005, 0.01, bevel=0.002), b, "gunmetal", lod1=False)
    # The frame plate against the back, the main bag, its flap.
    back = cb(1.3)
    k.add(wbox(0.0, back - 0.012, 1.275, 0.1, 0.014, 0.15, ch=0.02, bevel=0.004), b, "graphite", mirror=False)
    k.add(loft(WZ(), [(1.115, crect(0.098, 0.044, 0.024, 0.0, back - 0.066)),
                      (1.17, crect(0.112, 0.056, 0.028, 0.0, back - 0.076)),
                      (1.36, crect(0.112, 0.056, 0.028, 0.0, back - 0.076)),
                      (1.425, crect(0.1, 0.044, 0.026, 0.0, back - 0.066))], bevel=0.016, panel=PANEL_S), b, "olive",
          mirror=False)
    k.add(loft(WZ(), [(1.345, crect(0.116, 0.06, 0.03, 0.0, back - 0.078)),
                      (1.41, crect(0.116, 0.06, 0.03, 0.0, back - 0.078)),
                      (1.438, crect(0.1, 0.046, 0.026, 0.0, back - 0.07))], bevel=0.01), b, "olive_dk", mirror=False)
    rear = back - 0.076 - 0.056
    # Two flap straps with buckles, a teal strip light between them, a lower pocket.
    for x in (0.055, -0.055):
        k.add(wbox(x, rear - 0.004, 1.335, 0.012, 0.004, 0.075, bevel=0.0015), b, "olive_dk", lod1=False,
              mirror=False)
        k.add(wbox(x, rear - 0.008, 1.325, 0.016, 0.004, 0.012, bevel=0.002), b, "gunmetal", lod1=False,
              mirror=False)
    k.add(wbox(0.0, rear - 0.004, 1.378, 0.03, 0.005, 0.012, bevel=0.002), b, "graphite", mirror=False)
    k.add(wbox(0.0, rear - 0.008, 1.378, 0.024, 0.003, 0.0065, bevel=0.001), b, "glow", mirror=False)
    k.add(wbox(0.0, rear - 0.012, 1.215, 0.07, 0.016, 0.05, ch=0.012, bevel=0.006, panel=PANEL_S), b, "olive_dk",
          mirror=False)
    k.add(wbox(0.0, rear - 0.03, 1.248, 0.072, 0.003, 0.012, bevel=0.0015), b, "olive", lod1=False, mirror=False)
    # Side pouches and a bedroll under the bag.
    k.add_sym(wbox(0.128, back - 0.078, 1.225, 0.022, 0.04, 0.062, ch=0.012, bevel=0.007), b, "olive_dk")
    k.add(cyl(Frame((0.0, -(back - 0.072), 1.092), X, FRONT_, Z), -0.105, 0.105, 0.036, 14, bevel=0.006), b,
          "white_dk", mirror=False)
    for x in (0.06, -0.06):
        k.add(tube(Frame((x, -(back - 0.072), 1.092), X, FRONT_, Z), -0.008, 0.008, 0.039, 0.034, 14), b,
              "olive_dk", lod1=False, mirror=False)


# ------------------------------------------------------------------------------------------------ waist
def waist(k):
    # spine_02: a segmented graphite core with a gunmetal ring.
    k.add(loft(WZ(), [(1.04, crect(0.084, 0.07, 0.026, 0.0, 0.02)),
                      (1.19, crect(0.098, 0.08, 0.03, 0.0, 0.022))], bevel=0.007), "spine_02", "graphite",
          mirror=False)
    k.add(loft(WZ(), [(1.075, crect(0.092, 0.077, 0.03, 0.0, 0.02)),
                      (1.092, crect(0.093, 0.078, 0.03, 0.0, 0.02))], bevel=0.003), "spine_02", "gunmetal",
          mirror=False)
    k.add(wbox(0.0, 0.096, 1.135, 0.04, 0.008, 0.03, ch=0.008, bevel=0.003), "spine_02", "gunmetal", lod1=False,
          mirror=False)
    # spine_01: the core and a white belt plate in front.
    k.add(loft(WZ(), [(0.9, crect(0.082, 0.068, 0.024, 0.0, 0.02)),
                      (1.07, crect(0.084, 0.07, 0.026, 0.0, 0.02))], bevel=0.006), "spine_01", "graphite",
          mirror=False)
    k.add(wbox(0.0, 0.09, 0.995, 0.056, 0.008, 0.04, ch=0.012, bevel=0.003), "spine_01", "white", mirror=False)
    k.add_sym(rod((0.078, 0.0, 0.97), (0.082, 0.0, 1.07), 0.01, 10), "spine_01", "gunmetal", lod1=False)


# ------------------------------------------------------------------------------------------------ pelvis
def pelvis(k):
    b = "pelvis"
    k.add(loft(WZ(), [(0.785, crect(0.06, 0.07, 0.024, 0.0, 0.02)),
                      (0.86, crect(0.104, 0.092, 0.032, 0.0, 0.022)),
                      (0.95, crect(0.124, 0.092, 0.032, 0.0, 0.022))], bevel=0.012, panel=PANEL), b, "white",
          mirror=False)
    # The dark hip line and a small orange tag.
    k.add(loft(WZ(), [(0.928, crect(0.1215, 0.0945, 0.033, 0.0, 0.022)),
                      (0.942, crect(0.1245, 0.0945, 0.033, 0.0, 0.022))]), b, "graphite",
          mirror=False)
    k.add(wbox(0.05, 0.115, 0.9, 0.016, 0.003, 0.007, bevel=0.0012), b, "orange", lod1=False, mirror=False)
    k.add(wbox(0.0, 0.1, 0.82, 0.034, 0.012, 0.03, ch=0.008, bevel=0.003), b, "graphite", mirror=False)


# ------------------------------------------------------------------------------------------------ head
# z, x radius, front-back radius, forward offset
SKULL = [
    (1.468, 0.045, 0.050, 0.045),
    (1.495, 0.074, 0.088, 0.040),
    (1.550, 0.094, 0.115, 0.030),
    (1.610, 0.101, 0.124, 0.022),
    (1.660, 0.093, 0.115, 0.018),
    (1.688, 0.066, 0.082, 0.014),
    (1.700, 0.026, 0.034, 0.010),
]


def skull_at(z, grow=1.0):
    for (z0, a0, b0, o0), (z1, a1, b1, o1) in zip(SKULL, SKULL[1:]):
        if z0 <= z <= z1:
            t = (z - z0) / (z1 - z0)
            return ((a0 + (a1 - a0) * t) * grow, (b0 + (b1 - b0) * t) * grow, o0 + (o1 - o0) * t)
    raise ValueError(z)


def head(k):
    k.add(cyl(Frame((0.0, 0.012, 1.36), Z, X, FRONT_), 0.0, 0.11, 0.034, 14, bevel=0.003), "neck_01", "graphite",
          mirror=False)
    k.add(tube(WZ(), 1.43, 1.446, 0.042, 0.02, 14, 0.0, 0.012), "neck_01", "gunmetal", lod1=False, mirror=False)
    b = "head"
    # The helmet: a smooth egg.
    k.add(loft(WZ(), [(z, circle(rx, 20, 0.0, of, ry)) for z, rx, ry, of in SKULL]), b, "white", mirror=False)
    # The dark band round it at eye height, the lit visor slit in its front.
    ring = []
    for z in (1.578, 1.586, 1.614, 1.622):
        rx, ry, of = skull_at(z, 1.0 if z in (1.578, 1.622) else 1.022)
        ring.append((z, circle(rx, 20, 0.0, of, ry)))
    k.add(loft(WZ(), ring), b, "graphite", mirror=False)
    rx, ry, of = skull_at(1.6, 1.022)
    k.add(wbox(0.0, of + ry - 0.003, 1.6, 0.046, 0.005, 0.0075, bevel=0.001), b, "glow", mirror=False)
    # The orange stripe over the crown, from above the band to the nape.
    out = [(of + ry, z) for z, _, ry, of in SKULL if z >= 1.63] + [(of - ry, z) for z, _, ry, of in
                                                                  reversed(SKULL) if z >= 1.63]
    rx, ry, of = skull_at(1.624)
    out = [(of + ry, 1.624)] + out + [(of - ry, 1.624)]
    cx, cz = 0.02, 1.6
    stripe = [(cx + (f - cx) * 1.02, cz + (z - cz) * 1.02) for f, z in out]
    k.add(prism(WX(), stripe, -0.018, 0.018), b, "orange", mirror=False)
    # The dark jaw and the plate at the back of the head.
    k.add(wbox(0.0, 0.085, 1.492, 0.034, 0.034, 0.016, ch=0.006, bevel=0.003), b, "graphite", mirror=False)
    rx, ry, of = skull_at(1.54)
    k.add(wbox(0.0, of - ry + 0.012, 1.54, 0.044, 0.014, 0.034, ch=0.01, bevel=0.003), b, "graphite", mirror=False)
    for i in range(3):
        k.add(wbox(0.0, of - ry - 0.003, 1.525 + i * 0.015, 0.032, 0.003, 0.003, bevel=0.0012), b, "gunmetal",
              lod1=False, mirror=False)
    # Ear discs with a lit ring.
    Ef = Frame((0.094, 0.0, 1.6), X, FRONT_, Z)
    k.add_sym(cyl(Ef, 0.0, 0.02, 0.046, 20, o1=0.016, bevel=0.003), b, "graphite")
    k.add_sym(tube(Ef, 0.018, 0.023, 0.034, 0.025, 20, o1=0.016), b, "glow")
    k.add_sym(cyl(Ef, 0.018, 0.025, 0.016, 12, o1=0.016), b, "gunmetal", lod1=False)


# ------------------------------------------------------------------------------------------------ shoulders
def shoulders(k):
    b = "clavicle_l"
    Uh = k.head("upperarm_l")
    # The socket housing between the chest and the arm, the ball the arm turns on, and the cap over them.
    k.add(wbox(Uh.x - 0.03, -Uh.y, Uh.z - 0.004, 0.04, 0.06, 0.05, ch=0.02, bevel=0.005), b, "graphite")
    k.add(sphere(Uh, 0.054, 16, 10), b, "gunmetal")
    cap = [(0.112, 1.352), (0.138, 1.402), (0.214, 1.408), (0.256, 1.378), (0.262, 1.318), (0.24, 1.292),
           (0.17, 1.298), (0.124, 1.318)]
    k.add(prism(R.WY(), cap, -Uh.y - 0.082, -Uh.y + 0.082, bevel=0.018, panel=PANEL_S), b, "white")
    k.add(cyl(Frame((0.262, Uh.y, 1.35), X, FRONT_, Z), -0.006, 0.008, 0.03, 16, bevel=0.003), b, "gunmetal",
          lod1=False)
    k.add(cyl(Frame((0.262, Uh.y, 1.35), X, FRONT_, Z), 0.006, 0.012, 0.014, 10), b, "graphite", lod1=False)


# ------------------------------------------------------------------------------------------------ arms
def arms(k):
    b = "upperarm_l"
    U = k.bone_frame(b)
    Uh = k.head(b)
    Lu = k.length(b)
    # The round shoulder cap rides the arm, a grey disc on its outer face.
    k.add(cyl(U, -0.01, 0.06, 0.05, 18, bevel=0.005), b, "graphite")
    up = [(0.06, (0.048, 0.05, 0.018, 0.0, 0.0)), (Lu - 0.045, (0.044, 0.046, 0.016, 0.0, 0.0))]
    k.add(shell(U, up, bevel=0.008), b, "white")
    for a in (0.125, 0.152):
        k.add(band(U, up, a, a + 0.014), b, "orange")
    # Elbow: a ball and a hinge drum.
    lb = "lowerarm_l"
    Lh = k.head(lb)
    L = k.bone_frame(lb)
    Ll = k.length(lb)
    k.add(sphere(Lh, 0.045, 16, 10), lb, "gunmetal")
    k.add(cyl(Frame(Lh, L.a[2], L.a[0], L.a[1]), -0.05, 0.05, 0.042, 18, bevel=0.005), lb, "graphite")
    k.add(cyl(Frame(Lh, L.a[2], L.a[0], L.a[1]), -0.055, 0.055, 0.022, 12, bevel=0.002), lb, "gunmetal", lod1=False)
    lo = [(0.04, (0.044, 0.046, 0.018, 0.0, 0.0)), (0.1, (0.056, 0.058, 0.022, 0.0, 0.003)),
          (Ll - 0.05, (0.048, 0.05, 0.019, 0.0, 0.002)), (Ll - 0.02, (0.04, 0.042, 0.016, 0.0, 0.0))]
    k.add(shell(L, lo, bevel=0.009, panel=PANEL_S), lb, "white")
    k.add(band(L, lo, Ll - 0.085, Ll - 0.062), lb, "orange")
    k.add(rod(L.p(0.05, 0.0, -0.054), L.p(Ll - 0.06, 0.0, -0.05), 0.009, 8), lb, "graphite", lod1=False)
    # Wrist cuff on the twist bone.
    k.add(loft(L, [(Ll - 0.026, crect(0.041, 0.043, 0.015)), (Ll + 0.004, crect(0.037, 0.039, 0.014))],
               bevel=0.004), "lowerarm_twist_01_l", "graphite")


# ------------------------------------------------------------------------------------------------ legs
def legs(k):
    b = "thigh_l"
    T = k.bone_frame(b)
    k.add(sphere(k.head(b), 0.05, 16, 10), b, "gunmetal")
    H = Frame(k.head(b), X, FRONT_, Z)
    k.add(cyl(H, 0.02, 0.088, 0.06, 20, bevel=0.006), b, "graphite")
    k.add(tube(H, 0.086, 0.092, 0.042, 0.03, 20), b, "glow")
    k.add(cyl(H, 0.086, 0.094, 0.028, 12), b, "gunmetal", lod1=False)
    th = [(0.07, (0.07, 0.066, 0.022, 0.0, 0.004)), (0.15, (0.086, 0.066, 0.024, 0.008, 0.01)),
          (0.3, (0.076, 0.06, 0.022, 0.006, 0.008)), (0.36, (0.062, 0.054, 0.02, 0.002, 0.006))]
    k.add(shell(T, th, bevel=0.01, panel=PANEL), b, "white")
    for a in (0.262, 0.29):
        k.add(band(T, th, a, a + 0.016), b, "orange")
    k.add(box(T, (0.21, -0.072, 0.006), (0.09, 0.009, 0.04), ch=0.008, bevel=0.003), b, "graphite")
    # Knee: a dark core with grey discs either side, a white cap in front.
    cb_ = "calf_l"
    C = k.bone_frame(cb_)
    K = Frame(k.head(cb_), X, FRONT_, Z)
    k.add(cyl(K, -0.066, 0.084, 0.05, 18, bevel=0.004), cb_, "graphite")
    k.add(cyl(K, 0.074, 0.09, 0.057, 20, bevel=0.004), cb_, "gunmetal")
    k.add(cyl(K, 0.088, 0.096, 0.024, 10), cb_, "graphite", lod1=False)
    k.add(cyl(K, -0.074, -0.062, 0.05, 18, bevel=0.003), cb_, "gunmetal")
    k.add(box(C, (0.008, 0.064, 0.006), (0.052, 0.016, 0.046), ch=0.014, bevel=0.005), cb_, "white")
    sh = [(0.06, (0.066, 0.064, 0.022, 0.004, 0.004)), (0.14, (0.084, 0.064, 0.024, 0.01, 0.008)),
          (0.27, (0.072, 0.06, 0.022, 0.006, 0.006)), (0.35, (0.064, 0.058, 0.02, 0.004, 0.004))]
    k.add(shell(C, sh, bevel=0.01, panel=PANEL), cb_, "white")
    k.add(band(C, sh, 0.295, 0.312), cb_, "orange")
    k.add(box(C, (0.2, -0.07, 0.008), (0.1, 0.009, 0.04), ch=0.008, bevel=0.003), cb_, "graphite")
    # Ankle discs and the boot.
    A = Frame(k.head("foot_l"), X, FRONT_, Z)
    k.add(cyl(A, -0.066, 0.082, 0.042, 18, bevel=0.004), "foot_l", "gunmetal")
    k.add(cyl(A, 0.08, 0.088, 0.02, 10), "foot_l", "graphite", lod1=False)
    foot = [(-0.092, 0.0), (0.112, 0.0), (0.12, 0.028), (0.1, 0.07), (0.02, 0.094), (-0.06, 0.1), (-0.092, 0.088)]
    k.add(prism(WX(), foot, 0.004, 0.148, bevel=0.013, panel=PANEL_S), "foot_l", "white")
    k.add(prism(WX(), [(-0.098, 0.0), (0.116, 0.0), (0.116, 0.02), (-0.098, 0.02)], -0.002, 0.154, bevel=0.004),
          "foot_l", "rubber")
    k.add(prism(WX(), [(-0.097, 0.022), (-0.04, 0.022), (-0.05, 0.09), (-0.097, 0.08)], 0.03, 0.122, bevel=0.004),
          "foot_l", "graphite", lod1=False)
    toe = [(0.108, 0.0), (0.205, 0.0), (0.212, 0.02), (0.195, 0.052), (0.112, 0.066)]
    k.add(prism(WX(), toe, 0.008, 0.144, bevel=0.011), "ball_l", "white")
    k.add(prism(WX(), [(0.104, 0.0), (0.212, 0.0), (0.212, 0.02), (0.104, 0.02)], 0.002, 0.15, bevel=0.004),
          "ball_l", "rubber")
