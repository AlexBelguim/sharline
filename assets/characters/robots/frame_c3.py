"""C3, the work-frame: a utilitarian, salvaged work robot (art/briefs/player_robots/C_workframe/C3_*,
painted/C3_workframe_*, _C2_workframe.jpg).

A boxy slate body with safety-yellow work gear: yellow shoulder caps with small pistons on top, yellow forearm
cuffs with a hazard band, a yellow lifting pack on the back (two canisters with grey caps and a latch), and one
yellow knee housing (salvaged, so not quite symmetric: the left cap is bigger). The head is a box with a brim
over a dark face and twin round lamp eyes behind cages, on a thin neck with a small jaw block; grey ear discs at the
sides, nothing above the head (the halo goes there). Slate, graphite, steel-grey joints, rust at the worn edges.

The arms hang from under the shoulder caps as in the concept: the clavicles are 5 cm longer than Rain's (shoulder
joints 0.34 m apart) and the arms 12.5 cm longer, so both hands reach a rifle held with its stock outside the chest
(frames.ron `gun_offset`). Shoulder drums, socket housings and joint discs fill the gaps.

Every coordinate is in metres on the frame's rest skeleton (Rain's T-pose with those edits, 1.70 m, facing -Y, the
robot's RIGHT at -X); the left side is drawn and mirrored. `front` coordinates in the WX/WZ frames point to -Y.
"""
from mathutils import Matrix, Vector

import robot_lib as R
from robot_lib import WX, WY, WZ, Frame, bolt, box, crect, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y

PREFIX = "C3"
LOD1_TRIS = 8000
EMIT_STRENGTH = 2.5
SKELETON = {"clavicle": 0.05, "upperarm": 0.05, "lowerarm": 0.075}
CONCEPT = str(R.REPO / "art" / "briefs" / "player_robots" / "painted" / "C3_workframe_turnaround_s11.jpg")
# The hero: Rain's jog, from the front on its right (the lamps and the gun read).
HERO = ("Jog_F", 0.3, (-0.8, -1.0, 0.22))
UV_WEIGHTS = {"head": 2.2, "spine_03": 1.2, "hand_l": 1.3, "hand_r": 1.3}

PALETTE = {
    "slate": dict(color=(0.058, 0.09, 0.12), rough=0.58, metal=0.12, wear=0.44, vary=0.05),
    "slate_dk": dict(color=(0.038, 0.056, 0.075), rough=0.6, metal=0.12, wear=0.36, vary=0.05),
    "yellow": dict(color=(0.6, 0.29, 0.016), rough=0.5, metal=0.0, wear=0.5, vary=0.05),
    "hazard": dict(color=(0.6, 0.29, 0.016), rough=0.5, metal=0.0, wear=0.5, vary=0.0, pattern=1),
    "graphite": dict(color=(0.02, 0.022, 0.026), rough=0.6, metal=0.3, wear=0.05, vary=0.08),
    "gunmetal": dict(color=(0.11, 0.113, 0.118), rough=0.38, metal=0.45, wear=0.08, vary=0.08),
    "rubber": dict(color=(0.024, 0.024, 0.026), rough=0.88, metal=0.0, wear=0.0, vary=0.0),
    "lamp": dict(color=(0.85, 0.80, 0.60), rough=0.2, metal=0.0, wear=0.0, vary=0.0, emit=(1.0, 0.88, 0.6)),
}
LOOK = dict(
    edge=0.5, edge_lift=1.6, edge_power=1.1, chip_color=(0.05, 0.05, 0.052, 1.0), chip_rim=0.4, chip_scale=30.0,
    rust=0.3, stain_color=(0.3, 0.12, 0.04, 1.0), stain_max=0.55, dirt_height=0.42, brush=0.78, brush_scale=2.6,
    blot=0.16, ao_floor=0.75, ao_distance=0.07, lit_base=0.88, lit_gain=0.08, stripes=True, stripe_m=0.045,
    stripe_color=(0.025, 0.025, 0.03, 1.0),
    # DIRECTION_LOG 33 (the in-world review, _in_world_tweak.jpg): 1.5x lighter paint, the AO baked once (in the base
    # colour, softer), softer edges; robot_lib caps the metal at 0.45.
    paint_gain=1.5,
)
SOCKETS = {
    # The lifting pack's centre on the back (the jetpack mount).
    "Back": ("spine_03", (0.0, 0.215, 1.28)),
}
PANEL = dict(min_area=0.0045, w=0.006, d=0.002)
PANEL_S = dict(min_area=0.0025, w=0.005, d=0.0018)


def wbox(x, f, z, hx, hf, hz, ch=0.0, bevel=0.0, segs=2, panel=None):
    """A world box: centre (x, front, z), half sizes; `front` points to -Y."""
    return box(WX(), (x, f, z), (hx, hf, hz), ch=ch, bevel=bevel, segs=segs, panel=panel)


def fwd(p):
    """A world point given as (x, front, z)."""
    return Vector((p[0], -p[1], p[2]))


def build(k):
    torso(k)
    waist(k)
    pelvis(k)
    head(k)
    shoulders(k)
    arms(k)
    legs(k)
    k.hand(z_palm="slate_dk", z_back="slate", z_finger="graphite", z_knuckle="gunmetal", width=1.06)


# ------------------------------------------------------------------------------------------------ torso
CHEST = [  # z, half width, half depth, chamfer, forward offset
    (1.085, 0.118, 0.09, 0.03, 0.006),
    (1.200, 0.158, 0.108, 0.036, 0.008),
    (1.360, 0.168, 0.114, 0.04, 0.008),
    (1.432, 0.152, 0.100, 0.04, 0.0),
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
          b, "slate", mirror=False)
    # The chest window: a raised frame round a dark recess, a small device in it.
    f0 = cf(1.32)
    for x, z, hx, hz in ((0.0, 1.378, 0.092, 0.009), (0.0, 1.262, 0.092, 0.009)):
        k.add(wbox(x, f0 + 0.01, z, hx, 0.011, hz, bevel=0.003), b, "slate_dk", mirror=False)
    k.add_sym(wbox(0.083, f0 + 0.01, 1.32, 0.009, 0.011, 0.067, bevel=0.003), b, "slate_dk")
    k.add(wbox(0.0, f0 + 0.003, 1.32, 0.075, 0.006, 0.05, bevel=0.002), b, "graphite", mirror=False)
    for i in range(4):
        k.add(wbox(0.0, f0 + 0.009, 1.29 + i * 0.02, 0.05, 0.004, 0.004, bevel=0.0015), b, "gunmetal",
              lod1=False, mirror=False)
    for x, z in ((0.092, 1.385), (0.092, 1.255)):
        k.add_sym(bolt(fwd((x, f0 + 0.021, z)), FRONT_, 0.0065), b, "gunmetal", lod1=False)
    # Small yellow tags on the right chest.
    for z in (1.4, 1.226):
        k.add(wbox(-0.128, cf(z) + 0.004, z, 0.018, 0.004, 0.008, bevel=0.0015), b, "yellow", lod1=False,
              mirror=False)
    # The lower chest: a darker U-frame over the belly.
    k.add(wbox(0.0, cf(1.15) + 0.006, 1.15, 0.078, 0.01, 0.044, ch=0.012, bevel=0.003, panel=PANEL_S), b,
          "slate_dk", mirror=False)
    k.add(wbox(0.0, cf(1.135) + 0.012, 1.13, 0.05, 0.008, 0.026, ch=0.014, bevel=0.003), b, "graphite",
          mirror=False)
    k.add(cyl(Frame((0.0, 0.0, 1.13), FRONT_, X, Z), cf(1.13) + 0.012, cf(1.13) + 0.024, 0.022, 14), b,
          "gunmetal", lod1=False, mirror=False)
    # Collar.
    k.add(tube(WZ(), 1.42, 1.452, 0.07, 0.03, 18, 0.0, 0.004), b, "graphite", mirror=False)
    # The lifting pack: two yellow canister blocks with grey caps, a latch between them.
    for s in (1, -1):
        k.add(loft(WZ(), [(1.15, crect(0.055, 0.05, 0.022, 0.095 * s, -0.16)),
                          (1.41, crect(0.055, 0.05, 0.022, 0.095 * s, -0.16))], bevel=0.01, panel=PANEL_S), b,
              "yellow", mirror=False)
        Cz = Frame((0.095 * s, 0.16, 0.0), Z, X, FRONT_)
        k.add(cyl(Cz, 1.405, 1.44, 0.026, 14, bevel=0.003), b, "gunmetal", mirror=False)
        k.add(cyl(Cz, 1.12, 1.155, 0.026, 14, bevel=0.003), b, "gunmetal", mirror=False)
        k.add(wbox(0.095 * s, -0.211, 1.28, 0.036, 0.003, 0.08, bevel=0.0015), b, "slate_dk", lod1=False,
              mirror=False)
    k.add(wbox(0.0, -0.17, 1.28, 0.042, 0.045, 0.095, ch=0.01, bevel=0.004), b, "graphite", mirror=False)
    k.add(wbox(0.0, -0.215, 1.285, 0.032, 0.006, 0.05, ch=0.006, bevel=0.003), b, "gunmetal", mirror=False)
    k.add(wbox(0.0, -0.222, 1.3, 0.012, 0.004, 0.022, bevel=0.0015), b, "graphite", lod1=False, mirror=False)


# ------------------------------------------------------------------------------------------------ waist
def waist(k):
    # spine_02: the dark core, the belly gear facing front, a grey ring.
    k.add(loft(WZ(), [(1.04, crect(0.08, 0.066, 0.026, 0.0, 0.008)),
                      (1.19, crect(0.095, 0.075, 0.03, 0.0, 0.008))], bevel=0.007), "spine_02", "graphite",
          mirror=False)
    G = Frame((0.0, 0.0, 1.1), FRONT_, X, Z)
    k.add(cyl(G, 0.05, 0.092, 0.058, 20, bevel=0.005), "spine_02", "gunmetal", mirror=False)
    k.add(cyl(G, 0.09, 0.098, 0.03, 14), "spine_02", "graphite", mirror=False)
    k.add(loft(WZ(), [(1.07, crect(0.09, 0.074, 0.03, 0.0, 0.008)),
                      (1.088, crect(0.091, 0.075, 0.03, 0.0, 0.008))], bevel=0.003), "spine_02", "gunmetal",
          mirror=False)
    # spine_01: core and a slate belt band.
    k.add(loft(WZ(), [(0.9, crect(0.078, 0.064, 0.024, 0.0, 0.008)),
                      (1.07, crect(0.08, 0.066, 0.026, 0.0, 0.008))], bevel=0.006), "spine_01", "graphite",
          mirror=False)
    k.add(loft(WZ(), [(0.94, crect(0.11, 0.084, 0.03, 0.0, 0.008)),
                      (0.99, crect(0.11, 0.084, 0.03, 0.0, 0.008))], bevel=0.008, panel=PANEL_S), "spine_01",
          "slate", mirror=False)
    k.add_sym(rod((0.07, -0.02, 0.99), (0.075, -0.02, 1.07), 0.01, 10), "spine_01", "gunmetal", lod1=False)


# ------------------------------------------------------------------------------------------------ pelvis
def pelvis(k):
    b = "pelvis"
    k.add(loft(WZ(), [(0.8, crect(0.095, 0.078, 0.026, 0.0, 0.008)),
                      (0.87, crect(0.138, 0.096, 0.03, 0.0, 0.008)),
                      (0.945, crect(0.13, 0.092, 0.03, 0.0, 0.008))], bevel=0.01, panel=PANEL), b, "slate",
          mirror=False)
    k.add(loft(WZ(), [(0.81, crect(0.05, 0.011, 0.008, 0.0, 0.092)),
                      (0.93, crect(0.09, 0.011, 0.008, 0.0, 0.106))], bevel=0.004), b, "slate_dk", mirror=False)
    for x, z in ((0.07, 0.915), (0.035, 0.84)):
        k.add_sym(bolt(fwd((x, 0.105 + (z - 0.81) * 0.12, z)), FRONT_, 0.0075), b, "gunmetal", lod1=False)
    k.add(loft(WZ(), [(0.81, crect(0.08, 0.011, 0.008, 0.0, -0.088)),
                      (0.93, crect(0.11, 0.011, 0.008, 0.0, -0.1))], bevel=0.004), b, "slate_dk", mirror=False)


# ------------------------------------------------------------------------------------------------ head
def head(k):
    # A thin neck: a dark post with a slate spine plate behind it.
    N = Frame((0.0, -0.01, 1.4), Z, X, FRONT_)
    k.add(cyl(N, 0.0, 0.125, 0.026, 14, bevel=0.003), "neck_01", "graphite", mirror=False)
    k.add(wbox(0.0, -0.03, 1.465, 0.016, 0.012, 0.06, ch=0.004, bevel=0.003), "neck_01", "slate", mirror=False)
    k.add_sym(rod((0.022, -0.035, 1.41), (0.02, -0.032, 1.5), 0.006, 8), "neck_01", "gunmetal", lod1=False)
    b = "head"
    k.add(cyl(Frame((0.0, -0.01, 1.48), Z, X, FRONT_), 0.0, 0.09, 0.026, 14, bevel=0.003), b, "graphite",
          mirror=False)
    # The small jaw block under the face.
    k.add(wbox(0.0, 0.082, 1.535, 0.036, 0.032, 0.024, ch=0.008, bevel=0.004), b, "graphite", mirror=False)
    # The head: a box with a rounded brim over the face.
    sec = [(0.112, 1.562), (0.118, 1.655), (0.142, 1.664), (0.146, 1.682), (0.12, 1.70), (-0.068, 1.70),
           (-0.09, 1.682), (-0.09, 1.58), (-0.072, 1.562)]
    end = R.poly_scale([(f - 0.028, z - 1.631) for f, z in sec], 0.9, 0.88, 0.028, 1.631)
    k.add(loft(WX(), [(-0.138, end), (-0.124, sec), (0.124, sec), (0.138, end)], bevel=0.012,
               panel=dict(min_area=0.006, w=0.007, d=0.002, normal=Z, min_dot=0.9)), b, "slate", mirror=False)
    # The face: cheek bars and a chin bar framing a dark face plate.
    k.add_sym(wbox(0.12, 0.12, 1.608, 0.013, 0.012, 0.044, bevel=0.003), b, "slate_dk")
    k.add(wbox(0.0, 0.12, 1.57, 0.133, 0.012, 0.009, bevel=0.003), b, "slate_dk", mirror=False)
    k.add(wbox(0.0, 0.114, 1.61, 0.108, 0.004, 0.044, bevel=0.002), b, "graphite", mirror=False)
    # The twin lamps: grey housings, warm lenses set back, cages over them.
    for x in (0.054, -0.054):
        Lf = Frame((x, 0.0, 1.612), FRONT_, X, Z)
        k.add(tube(Lf, 0.112, 0.142, 0.042, 0.033, 24), b, "gunmetal", mirror=False)
        k.add(cyl(Lf, 0.112, 0.127, 0.034, 22), b, "lamp", mirror=False)
        k.add(tube(Lf, 0.138, 0.145, 0.041, 0.037, 24), b, "graphite", mirror=False)
        k.add(rod(fwd((x - 0.038, 0.141, 1.612)), fwd((x + 0.038, 0.141, 1.612)), 0.003, 6), b, "graphite",
              mirror=False)
        k.add(rod(fwd((x, 0.141, 1.574)), fwd((x, 0.141, 1.65)), 0.003, 6), b, "graphite", mirror=False)
    # Ear discs.
    Ef = Frame((0.135, 0.0, 1.622), X, FRONT_, Z)
    k.add_sym(cyl(Ef, -0.004, 0.016, 0.032, 18, o1=0.01, bevel=0.003), b, "gunmetal")
    k.add_sym(cyl(Ef, 0.014, 0.022, 0.016, 12, o1=0.01), b, "graphite", lod1=False)
    # A vent at the back of the head.
    k.add(wbox(0.0, -0.093, 1.63, 0.06, 0.004, 0.028, ch=0.004, bevel=0.002), b, "graphite", lod1=False,
          mirror=False)
    for i in range(3):
        k.add(wbox(0.0, -0.098, 1.613 + i * 0.017, 0.054, 0.003, 0.003, bevel=0.0012), b, "gunmetal", lod1=False,
              mirror=False)


# ------------------------------------------------------------------------------------------------ shoulders
def shoulders(k):
    b = "clavicle_l"
    # Socket housing round the shoulder joint, under the cap.
    k.add(wbox(0.16, -0.004, 1.322, 0.046, 0.068, 0.056, ch=0.022, bevel=0.005), b, "gunmetal")
    # The caps: the left bigger (the salvaged lifting side), each with small pistons standing on it.
    cap_l = [(0.118, 1.4), (0.145, 1.455), (0.245, 1.462), (0.278, 1.424), (0.278, 1.345), (0.25, 1.318),
             (0.17, 1.322), (0.128, 1.356)]
    k.add(prism(WY(), cap_l, -0.088, 0.088, bevel=0.014, panel=PANEL_S), b, "yellow", mirror=False)
    cap_r = [(0.122, 1.396), (0.148, 1.444), (0.235, 1.45), (0.264, 1.416), (0.264, 1.348), (0.24, 1.322),
             (0.17, 1.326), (0.13, 1.356)]
    k.add_r(prism(WY(), cap_r, -0.078, 0.078, bevel=0.013, panel=PANEL_S), b, "yellow")
    Cz = Frame((0.0, 0.0, 0.0), Z, X, FRONT_)
    for y in (0.035, -0.035):
        k.add(cyl(Cz, 1.455, 1.488, 0.016, 12, o1=0.19, o2=y, bevel=0.003), b, "gunmetal", mirror=False)
    k.add_r(cyl(Cz, 1.44, 1.47, 0.015, 12, o1=0.185, o2=0.0, bevel=0.003), b, "gunmetal")
    for x, z in ((0.16, 1.4), (0.25, 1.4)):
        k.add(bolt(fwd((x, 0.088, z)), FRONT_, 0.0065), b, "gunmetal", lod1=False)


# ------------------------------------------------------------------------------------------------ arms
def arms(k):
    U = k.bone_frame("upperarm_l")
    Uh = k.head("upperarm_l")
    Lu = k.length("upperarm_l")
    k.add(sphere(Uh, 0.05, 16, 10), "upperarm_l", "gunmetal")
    k.add(cyl(U, -0.02, 0.048, 0.054, 18, bevel=0.005), "upperarm_l", "gunmetal")
    k.add(loft(U, [(0.05, crect(0.045, 0.047, 0.016)), (Lu - 0.04, crect(0.043, 0.045, 0.015))], bevel=0.008),
          "upperarm_l", "slate")
    k.add(loft(U, [(0.07, crect(0.04, 0.008, 0.006, 0.0, 0.05)), (Lu - 0.06, crect(0.038, 0.008, 0.006, 0.0,
                                                                                   0.048))], bevel=0.003),
          "upperarm_l", "slate_dk", lod1=False)
    k.add(rod(U.p(0.06, 0.0, -0.05), U.p(Lu - 0.03, 0.0, -0.046), 0.01, 10), "upperarm_l", "gunmetal",
          lod1=False)
    # Elbow: a ball and a grey hinge drum.
    Lh = k.head("lowerarm_l")
    L = k.bone_frame("lowerarm_l")
    Ll = k.length("lowerarm_l")
    k.add(sphere(Lh, 0.045, 16, 10), "lowerarm_l", "gunmetal")
    k.add(cyl(Frame(Lh, L.a[2], L.a[0], L.a[1]), -0.05, 0.05, 0.042, 18, bevel=0.005), "lowerarm_l", "graphite")
    # The yellow forearm cuff with a hazard band round it.
    k.add(loft(L, [(0.035, crect(0.054, 0.056, 0.024)), (0.09, crect(0.064, 0.068, 0.028, 0.002, 0.004)),
                   (Ll - 0.045, crect(0.062, 0.066, 0.028, 0.002, 0.004)), (Ll - 0.016, crect(0.052, 0.056, 0.024))],
               bevel=0.012), "lowerarm_l", "yellow")
    k.add(loft(L, [(0.105, crect(0.0665, 0.0705, 0.029, 0.002, 0.004)), (0.15, crect(0.0665, 0.0705, 0.029, 0.002,
                                                                                    0.004))],
               bevel=0.002, segs=1), "lowerarm_l", "hazard")
    for a in (0.07, Ll - 0.06):
        k.add(bolt(L.p(a, 0.03, 0.074), L.a[2], 0.006, 0.004), "lowerarm_l", "gunmetal", lod1=False)
    # Wrist cuff on the twist bone.
    k.add(loft(L, [(Ll - 0.024, crect(0.044, 0.046, 0.016)), (Ll + 0.004, crect(0.04, 0.042, 0.014))],
               bevel=0.004), "lowerarm_twist_01_l", "slate_dk")


# ------------------------------------------------------------------------------------------------ legs
def legs(k):
    T = k.bone_frame("thigh_l")
    k.add(sphere(k.head("thigh_l"), 0.052, 16, 10), "thigh_l", "gunmetal")
    H = Frame(k.head("thigh_l"), X, FRONT_, Z)
    k.add(cyl(H, 0.03, 0.08, 0.05, 18, bevel=0.005), "thigh_l", "gunmetal")
    k.add(cyl(H, 0.078, 0.086, 0.026, 12), "thigh_l", "graphite", lod1=False)
    k.add(loft(T, [(0.07, crect(0.072, 0.07, 0.02, 0.0, 0.008)), (0.16, crect(0.085, 0.074, 0.022, 0.008, 0.01)),
                   (0.3, crect(0.08, 0.072, 0.022, 0.006, 0.008)), (0.345, crect(0.07, 0.064, 0.02, 0.004, 0.006))],
               bevel=0.01, panel=PANEL), "thigh_l", "slate")
    k.add(loft(T, [(0.11, crect(0.01, 0.05, 0.006, 0.09, 0.01)), (0.27, crect(0.01, 0.052, 0.006, 0.09, 0.01))],
               bevel=0.003), "thigh_l", "slate_dk")
    k.add(box(T, (0.2, -0.078, 0.008), (0.09, 0.01, 0.04), ch=0.008, bevel=0.003), "thigh_l", "graphite")
    for a in (0.12, 0.26):
        k.add(bolt(T.p(a, 0.1, 0.05), T.a[1], 0.006, 0.004), "thigh_l", "gunmetal", lod1=False)
    # Knee: a dark core with big grey discs either side; the left knee carries a yellow housing ring.
    C = k.bone_frame("calf_l")
    K = Frame(k.head("calf_l"), X, FRONT_, Z)
    k.add(cyl(K, -0.07, 0.09, 0.046, 18, bevel=0.004), "calf_l", "graphite")
    k.add(cyl(K, 0.076, 0.094, 0.056, 20, bevel=0.004), "calf_l", "gunmetal")
    k.add(cyl(K, 0.092, 0.1, 0.022, 10), "calf_l", "graphite", lod1=False)
    k.add(cyl(K, -0.076, -0.062, 0.048, 18, bevel=0.003), "calf_l", "gunmetal")
    k.add(tube(K, 0.08, 0.096, 0.064, 0.052, 20), "calf_l", "yellow", mirror=False)
    k.add(box(C, (0.03, 0.068, 0.008), (0.045, 0.02, 0.05), ch=0.01, bevel=0.005), "calf_l", "slate_dk")
    # Shin: a tall box that flares to the ankle, a panel in front, a dark channel behind.
    k.add(loft(C, [(0.05, crect(0.074, 0.07, 0.02, 0.004, 0.008)), (0.2, crect(0.082, 0.074, 0.022, 0.008, 0.01)),
                   (0.33, crect(0.088, 0.078, 0.022, 0.008, 0.01))], bevel=0.01, panel=PANEL), "calf_l", "slate")
    k.add(loft(C, [(0.1, crect(0.01, 0.05, 0.006, 0.09, 0.01)), (0.29, crect(0.01, 0.056, 0.006, 0.098, 0.01))],
               bevel=0.003), "calf_l", "slate_dk")
    k.add(box(C, (0.19, -0.078, 0.01), (0.09, 0.01, 0.042), ch=0.008, bevel=0.003), "calf_l", "graphite")
    # Ankle discs and the boot.
    A = Frame(k.head("foot_l"), X, FRONT_, Z)
    k.add(cyl(A, -0.068, 0.086, 0.04, 18, bevel=0.004), "foot_l", "gunmetal")
    k.add(cyl(A, 0.084, 0.092, 0.02, 10), "foot_l", "graphite", lod1=False)
    foot = [(-0.092, 0.0), (0.112, 0.0), (0.12, 0.028), (0.1, 0.07), (0.02, 0.092), (-0.06, 0.1), (-0.092, 0.088)]
    k.add(prism(WX(), foot, 0.006, 0.15, bevel=0.01, panel=PANEL_S), "foot_l", "slate")
    k.add(prism(WX(), [(-0.098, 0.0), (0.116, 0.0), (0.116, 0.02), (-0.098, 0.02)], 0.0, 0.156, bevel=0.004),
          "foot_l", "rubber")
    toe = [(0.108, 0.0), (0.205, 0.0), (0.212, 0.02), (0.195, 0.052), (0.112, 0.064)]
    k.add(prism(WX(), toe, 0.01, 0.146, bevel=0.009), "ball_l", "slate")
    k.add(prism(WX(), [(0.104, 0.0), (0.212, 0.0), (0.212, 0.02), (0.104, 0.02)], 0.004, 0.152, bevel=0.004),
          "ball_l", "rubber")
    for f in (0.13, 0.17):
        k.add(bolt(Vector((0.149, -f, 0.035)), X, 0.006, 0.004), "ball_l", "gunmetal", lod1=False)
