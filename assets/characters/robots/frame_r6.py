"""R6, the V-frame: the REARVIEW frame's body (art/briefs/player_robots/_P5_rearview.jpg, painted/R6_vframe_*).

Huge shoulders on a wasp waist, a low flat hammerhead sensor bar with three optics, and a bold teal-ringed rear
camera between the shoulder blades (the frame's gimmick: the rear-view mirror). Olive drab, sand trim stripes,
gunmetal joints, teal optics. A short sensor stalk on the left shoulder stays well under the head top; nothing
rises above the head (the halo goes there).

The concept's shoulders and hips are far wider than Rain's skeleton (her shoulder joints are 0.24 m apart): the
bulk is in the shells. The pads reach 0.35 m out over arms that hang from 0.12 m, the legs keep inside the hitboxes'
width and grow front to back instead, and the hammerhead is 0.34 m wide (the head hitbox is 0.22 m).

Every coordinate is in metres on Rain's rest skeleton (T-pose, 1.70 m, facing -Y, the robot's RIGHT at -X); the
left side is drawn and mirrored. `front` coordinates in the WX/WZ frames point to -Y.
"""
from mathutils import Matrix

import robot_lib as R
from robot_lib import WX, WY, WZ, Frame, box, crect, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y

PREFIX = "R6"
LOD1_TRIS = 8000
EMIT_STRENGTH = 4.0
CONCEPT = str(R.REPO / "art" / "briefs" / "player_robots" / "painted" / "R6_vframe_turnaround_s11.jpg")
# The hero: Rain's jog, seen from behind on its left (the rear camera and the stalk read).
HERO = ("Jog_F", 0.3, (0.8, 1.0, 0.22))
UV_WEIGHTS = {"head": 2.0, "spine_03": 1.3, "hand_l": 1.3, "hand_r": 1.3}

PALETTE = {
    "olive": dict(color=(0.092, 0.118, 0.043), rough=0.62, metal=0.0, wear=0.26),
    "olive_dk": dict(color=(0.060, 0.077, 0.030), rough=0.64, metal=0.0, wear=0.2),
    "sand": dict(color=(0.48, 0.44, 0.30), rough=0.6, metal=0.0, wear=0.2),
    "gunmetal": dict(color=(0.048, 0.050, 0.056), rough=0.42, metal=0.75, wear=0.08),
    "graphite": dict(color=(0.019, 0.021, 0.025), rough=0.6, metal=0.3, wear=0.04),
    "rubber": dict(color=(0.024, 0.024, 0.026), rough=0.88, metal=0.0, wear=0.0),
    "teal": dict(color=(0.0, 0.42, 0.36), rough=0.25, metal=0.0, wear=0.0, emit=(0.0, 0.95, 0.80)),
    "glass": dict(color=(0.006, 0.016, 0.02), rough=0.08, metal=0.0, wear=0.0),
}
LOOK = dict(
    edge=0.75, edge_lift=2.1, edge_power=1.2, chip_color=(0.28, 0.28, 0.25, 1.0), chip_scale=34.0,
    stain_color=(0.34, 0.19, 0.09, 1.0), stain_max=0.35, dirt_height=0.36, brush=0.75, brush_scale=2.6,
    ao_floor=0.45, ao_distance=0.07, lit_base=0.88, lit_gain=0.08, stripes=False,
)
SOCKETS = {
    # The jetpack mount on the lower back, and the rear camera's lens (the mirror's eye, looking back).
    "Back": ("spine_03", (0.0, 0.135, 1.205)),
    "RearCam": ("spine_03", Matrix.Translation((0.0, 0.188, 1.335))),
}


def wbox(x, f, z, hx, hf, hz, ch=0.0, bevel=0.0, segs=2):
    """A world box: centre (x, front, z), half sizes; `front` points to -Y."""
    return box(WX(), (x, f, z), (hx, hf, hz), ch=ch, bevel=bevel, segs=segs)


def build(k):
    torso(k)
    waist(k)
    pelvis(k)
    head(k)
    shoulders(k)
    arms(k)
    legs(k)
    k.hand(z_palm="graphite", z_back="olive", z_finger="gunmetal", z_knuckle="graphite", width=1.12)


# ------------------------------------------------------------------------------------------------ torso
CHEST = [  # z, half width, half depth, chamfer, forward offset
    (1.105, 0.082, 0.074, 0.028, 0.008),
    (1.230, 0.168, 0.120, 0.044, 0.010),
    (1.330, 0.212, 0.136, 0.054, 0.010),
    (1.425, 0.206, 0.124, 0.062, 0.004),
    (1.478, 0.165, 0.100, 0.054, -0.004),
]


def chest_front(z):
    """The chest shell's front (as `front`) at height z, for parts that sit on it."""
    pts = [(c[0], c[2] + c[4]) for c in CHEST]
    for (z0, f0), (z1, f1) in zip(pts, pts[1:]):
        if z0 <= z <= z1:
            return f0 + (f1 - f0) * (z - z0) / (z1 - z0)
    return pts[0][1] if z < pts[0][0] else pts[-1][1]


def torso(k):
    b = "spine_03"
    secs = [(z, crect(hx, hd, c, 0.0, of)) for z, hx, hd, c, of in CHEST]
    k.add(loft(WZ(), secs, bevel=0.009), b, "olive", mirror=False)
    # Front plate: a raised hex-ish plate on the upper chest, a darker band under it.
    plate = loft(WZ(), [(1.24, crect(0.104, 0.012, 0.010, 0.0, 0.135)),
                        (1.335, crect(0.17, 0.013, 0.012, 0.0, 0.150)),
                        (1.415, crect(0.142, 0.012, 0.010, 0.0, 0.134))], bevel=0.005)
    k.add(plate, b, "olive_dk", mirror=False)
    # The sternum vent under the plate: a dark slot with slats.
    k.add(wbox(0.0, 0.118, 1.198, 0.04, 0.022, 0.032, ch=0.008, bevel=0.004), b, "graphite", mirror=False)
    for i in range(3):
        k.add(wbox(0.0, 0.133, 1.18 + i * 0.017, 0.033, 0.009, 0.0035, bevel=0.0015), b, "gunmetal",
              lod1=False, mirror=False)
    # Sand stripes across the left chest.
    for z in (1.385, 1.363):
        k.add(wbox(0.1, chest_front(z) + 0.022, z, 0.04, 0.008, 0.0055, bevel=0.002), b, "sand", mirror=False)
    # Side vents.
    for i in range(3):
        k.add_sym(wbox(0.205 - 0.004 * i, 0.03, 1.29 + i * 0.024, 0.016, 0.034, 0.006, bevel=0.002), b,
                  "graphite", lod1=False)
    # Collar round the neck.
    k.add(tube(WZ(), 1.455, 1.50, 0.084, 0.048, 20, 0.0, 0.006), b, "gunmetal", mirror=False)
    # Back plate, the rear camera on it, a hood over the camera and vents beside it.
    back = loft(WZ(), [(1.215, crect(0.13, 0.014, 0.012, 0.0, -0.115)),
                       (1.33, crect(0.175, 0.014, 0.012, 0.0, -0.138)),
                       (1.44, crect(0.15, 0.014, 0.012, 0.0, -0.122))], bevel=0.005)
    k.add(back, b, "olive_dk", mirror=False)
    C = Frame((0.0, 0.0, 1.335), Y, X, Z)  # along +Y (the back)
    k.add(cyl(C, 0.12, 0.172, 0.082, 28, bevel=0.008), b, "gunmetal", mirror=False)
    k.add(tube(C, 0.168, 0.184, 0.086, 0.07, 28), b, "olive_dk", mirror=False)
    k.add(tube(C, 0.166, 0.181, 0.07, 0.049, 28), b, "teal", mirror=False)
    k.add(cyl(C, 0.164, 0.176, 0.05, 24), b, "glass", mirror=False)
    k.add(cyl(C, 0.174, 0.179, 0.016, 12), b, "teal", mirror=False)
    hood = loft(WZ(), [(1.415, crect(0.092, 0.034, (0.0, 0.0, 0.012, 0.012), 0.0, -0.162)),
                       (1.445, crect(0.076, 0.034, (0.0, 0.0, 0.012, 0.012), 0.0, -0.158))], bevel=0.006)
    k.add(hood, b, "olive", mirror=False)
    for i in range(4):
        k.add_sym(wbox(0.132, -0.15, 1.30 + i * 0.019, 0.024, 0.01, 0.0055, bevel=0.002), b, "graphite",
                  lod1=False)
    # Jetpack mount block.
    k.add(wbox(0.0, -0.118, 1.205, 0.075, 0.026, 0.038, ch=0.01, bevel=0.005), b, "graphite", mirror=False)
    for x in (-0.048, 0.048):
        k.add(cyl(Frame((x, 0.0, 1.205), Y, X, Z), 0.135, 0.15, 0.013, 12), b, "gunmetal", lod1=False,
              mirror=False)


# ------------------------------------------------------------------------------------------------ waist
def waist(k):
    # spine_02: a narrow dark core, an abdomen plate in front, two rib bands.
    k.add(loft(WZ(), [(1.05, crect(0.074, 0.062, 0.024, 0.0, 0.012)),
                      (1.205, crect(0.088, 0.07, 0.028, 0.0, 0.012))], bevel=0.007), "spine_02", "graphite",
          mirror=False)
    k.add(loft(WZ(), [(1.06, crect(0.052, 0.012, 0.008, 0.0, 0.08)),
                      (1.12, crect(0.064, 0.012, 0.008, 0.0, 0.086))], bevel=0.004), "spine_02", "olive",
          mirror=False)
    for z in (1.125,):
        k.add(loft(WZ(), [(z, crect(0.085, 0.071, 0.028, 0.0, 0.012)),
                          (z + 0.016, crect(0.087, 0.072, 0.028, 0.0, 0.012))], bevel=0.003), "spine_02",
              "gunmetal", mirror=False)
    # spine_01: core, a narrow belt, a small lower plate.
    k.add(loft(WZ(), [(0.90, crect(0.07, 0.06, 0.022, 0.0, 0.012)),
                      (1.07, crect(0.072, 0.062, 0.024, 0.0, 0.012))], bevel=0.006), "spine_01", "graphite",
          mirror=False)
    k.add(loft(WZ(), [(0.935, crect(0.094, 0.077, 0.03, 0.0, 0.012)),
                      (0.978, crect(0.094, 0.077, 0.03, 0.0, 0.012))], bevel=0.007), "spine_01", "gunmetal",
          mirror=False)
    k.add(loft(WZ(), [(0.985, crect(0.04, 0.01, 0.006, 0.0, 0.072)),
                      (1.045, crect(0.046, 0.01, 0.006, 0.0, 0.074))], bevel=0.003), "spine_01", "olive",
          mirror=False)


# ------------------------------------------------------------------------------------------------ pelvis
def pelvis(k):
    b = "pelvis"
    k.add(loft(WZ(), [(0.79, crect(0.085, 0.072, 0.03, 0.0, 0.012)),
                      (0.86, crect(0.128, 0.094, 0.036, 0.0, 0.012)),
                      (0.935, crect(0.118, 0.088, 0.036, 0.0, 0.012))], bevel=0.009), b, "olive", mirror=False)
    k.add(loft(WZ(), [(0.795, crect(0.038, 0.012, 0.008, 0.0, 0.088)),
                      (0.91, crect(0.074, 0.012, 0.01, 0.0, 0.104))], bevel=0.004), b, "olive_dk", mirror=False)
    k.add(wbox(0.0, 0.114, 0.872, 0.024, 0.006, 0.02, bevel=0.002), b, "sand", lod1=False, mirror=False)
    k.add(loft(WZ(), [(0.80, crect(0.072, 0.012, 0.01, 0.0, -0.08)),
                      (0.915, crect(0.104, 0.012, 0.012, 0.0, -0.094))], bevel=0.004), b, "olive_dk", mirror=False)


# ------------------------------------------------------------------------------------------------ head
def head(k):
    # The neck post.
    N = Frame((0.0, -0.012, 1.40), Z, X, FRONT_)
    k.add(cyl(N, 0.0, 0.11, 0.038, 16, bevel=0.004), "neck_01", "gunmetal", mirror=False)
    b = "head"
    # The mount under the bar.
    k.add(wbox(0.0, 0.006, 1.538, 0.058, 0.052, 0.05, ch=0.012, bevel=0.006), b, "graphite", mirror=False)
    # The hammerhead: a low flat bar, its front sloped, its ends tapered; deep front to back.
    bar = [(0.118, 1.668), (0.098, 1.70), (-0.108, 1.70), (-0.128, 1.682), (-0.128, 1.594), (-0.104, 1.572),
           (0.078, 1.572), (0.106, 1.590)]
    end = R.poly_scale([(f + 0.005, z - 1.636) for f, z in bar], 0.8, 0.68, -0.005, 1.636)
    k.add(loft(WX(), [(-0.168, end), (-0.144, bar), (0.144, bar), (0.168, end)], bevel=0.01), b, "olive",
          mirror=False)
    # A darker top panel and a sand stripe toward the left end.
    k.add(loft(WX(), [(-0.118, crect(0.082, 0.004, 0.0025, -0.008, 1.700)),
                      (0.118, crect(0.082, 0.004, 0.0025, -0.008, 1.700))], bevel=0.002), b, "olive_dk",
          lod1=False, mirror=False)
    k.add(wbox(0.082, 0.02, 1.701, 0.014, 0.07, 0.003, bevel=0.0012), b, "sand", lod1=False, mirror=False)
    # Three optics: a wide centre visor and a round lens toward each end.
    k.add(wbox(0.0, 0.112, 1.632, 0.06, 0.012, 0.03, ch=0.009, bevel=0.004), b, "graphite", mirror=False)
    k.add(wbox(0.0, 0.119, 1.632, 0.05, 0.008, 0.02, ch=0.008, bevel=0.003), b, "teal", mirror=False)
    E = Frame((0.118, 0.0, 1.634), FRONT_, X, Z)
    k.add_sym(tube(E, 0.1, 0.124, 0.025, 0.017, 18), b, "gunmetal")
    k.add_sym(cyl(E, 0.102, 0.12, 0.0175, 14), b, "teal")
    # End caps with a slot.
    k.add_sym(cyl(Frame((0.163, -0.004, 1.636), X, FRONT_, Z), 0.0, 0.012, 0.036, 16, bevel=0.003), b,
              "gunmetal")
    k.add_sym(wbox(0.176, 0.0, 1.636, 0.002, 0.022, 0.005, bevel=0.001), b, "graphite", lod1=False)


# ------------------------------------------------------------------------------------------------ shoulders
def shoulders(k):
    b = "clavicle_l"
    pad = [(0.128, 1.432), (0.168, 1.5), (0.278, 1.51), (0.338, 1.462), (0.346, 1.376), (0.318, 1.334),
           (0.22, 1.334), (0.16, 1.37)]
    k.add(prism(WY(), pad, -0.138, 0.136, bevel=0.012), b, "olive")
    # The dark rim along the pad's lower edge.
    rim = [(0.17, 1.36), (0.326, 1.37), (0.352, 1.356), (0.326, 1.327), (0.219, 1.327), (0.166, 1.352)]
    k.add(prism(WY(), rim, -0.141, 0.139, bevel=0.004), b, "gunmetal")
    # A darker top plate.
    top = [(0.18, 1.496), (0.272, 1.504), (0.322, 1.468), (0.318, 1.454), (0.266, 1.488), (0.185, 1.482)]
    k.add(prism(WY(), top, -0.114, 0.112, bevel=0.003), b, "olive_dk", lod1=False)
    # Bolts on the front face.
    for x, z in ((0.19, 1.44), (0.295, 1.44)):
        k.add(cyl(Frame((x, 0.0, z), FRONT_, X, Z), 0.128, 0.142, 0.009, 10), b, "gunmetal", lod1=False)
    # The sensor stalk on the left shoulder only (looking back; its top stays well under the head top).
    k.add(rod((0.24, 0.05, 1.48), (0.252, 0.098, 1.585), 0.016, 12), b, "gunmetal", mirror=False)
    S = Frame((0.254, 0.104, 1.602), Y, X, Z)
    k.add(box(S, (0.0, 0.0, 0.0), (0.03, 0.026, 0.02), ch=0.008, bevel=0.004), b, "olive_dk", mirror=False)
    k.add(cyl(S, 0.026, 0.036, 0.011, 12), b, "teal", mirror=False)


# ------------------------------------------------------------------------------------------------ arms
def arms(k):
    U = k.bone_frame("upperarm_l")  # along +X, front, up
    k.add(sphere(k.head("upperarm_l"), 0.058, 16, 10), "upperarm_l", "gunmetal")
    k.add(loft(U, [(0.062, crect(0.05, 0.052, 0.022)), (0.12, crect(0.056, 0.058, 0.024, 0.0, 0.002)),
                   (0.184, crect(0.048, 0.05, 0.02))], bevel=0.008), "upperarm_l", "graphite")
    k.add(loft(U, [(0.075, crect(0.058, 0.026, 0.012, 0.0, 0.034)), (0.172, crect(0.054, 0.024, 0.012, 0.0,
                                                                                 0.032))], bevel=0.006),
          "upperarm_l", "olive")
    # Elbow.
    k.add(sphere(k.head("lowerarm_l"), 0.05, 16, 10), "lowerarm_l", "gunmetal")
    L = k.bone_frame("lowerarm_l")
    k.add(loft(L, [(0.036, crect(0.054, 0.056, 0.022)), (0.10, crect(0.07, 0.074, 0.028, 0.004, 0.006)),
                   (0.185, crect(0.068, 0.072, 0.028, 0.004, 0.006)), (0.212, crect(0.056, 0.06, 0.024, 0.002,
                                                                                    0.003))], bevel=0.009),
          "lowerarm_l", "olive")
    # Two sand bands round the forearm (the concept's stripes).
    for a0, h1, h2 in ((0.064, 0.0645, 0.068), (0.084, 0.0705, 0.0755)):
        k.add(loft(L, [(a0, crect(h1, h2, 0.027, 0.003, 0.004)), (a0 + 0.012, crect(h1, h2, 0.027, 0.003,
                                                                                    0.004))], bevel=0.002),
              "lowerarm_l", "sand")
    # A darker plate on the outside of the forearm.
    k.add(loft(L, [(0.112, crect(0.046, 0.008, 0.006, 0.004, 0.08)), (0.182, crect(0.048, 0.008, 0.006, 0.004,
                                                                                  0.08))], bevel=0.003),
          "lowerarm_l", "olive_dk", lod1=False)
    # Wrist cuff, on the twist bone (it rolls with the wrist).
    k.add(loft(L, [(0.198, crect(0.046, 0.048, 0.018)), (0.226, crect(0.042, 0.044, 0.016))], bevel=0.004),
          "lowerarm_twist_01_l", "gunmetal")


# ------------------------------------------------------------------------------------------------ legs
def legs(k):
    T = k.bone_frame("thigh_l")  # along down, front, outward
    k.add(sphere(k.head("thigh_l"), 0.054, 16, 10), "thigh_l", "gunmetal")
    H = Frame(k.head("thigh_l"), X, FRONT_, Z)
    k.add(cyl(H, 0.03, 0.074, 0.05, 18, bevel=0.005), "thigh_l", "gunmetal")
    k.add(cyl(H, 0.072, 0.08, 0.03, 14), "thigh_l", "graphite", lod1=False)
    k.add(loft(T, [(0.075, crect(0.08, 0.07, 0.03, 0.0, 0.008)), (0.16, crect(0.1, 0.076, 0.032, 0.014, 0.01)),
                   (0.29, crect(0.09, 0.072, 0.03, 0.01, 0.008)), (0.345, crect(0.072, 0.064, 0.026, 0.004,
                                                                                0.006))], bevel=0.009),
          "thigh_l", "olive")
    k.add(loft(T, [(0.10, crect(0.012, 0.056, 0.008, 0.092, 0.01)), (0.27, crect(0.012, 0.06, 0.008, 0.101,
                                                                                0.01))], bevel=0.004),
          "thigh_l", "olive_dk")
    for a in (0.205, 0.228):
        k.add(box(T, (a, 0.11, 0.01), (0.006, 0.008, 0.05), bevel=0.002), "thigh_l", "sand")
    k.add(rod(T.p(0.10, -0.066, -0.01), T.p(0.31, -0.06, -0.01), 0.014, 10), "thigh_l", "gunmetal", lod1=False)
    # Knee: a big barrel with side discs, and a cap.
    C = k.bone_frame("calf_l")
    K = Frame(k.head("calf_l"), X, FRONT_, Z)
    k.add(cyl(K, -0.066, 0.07, 0.056, 20, bevel=0.006), "calf_l", "gunmetal")
    k.add(cyl(K, 0.068, 0.08, 0.04, 16), "calf_l", "graphite", lod1=False)
    k.add(box(C, (0.035, 0.072, 0.004), (0.05, 0.025, 0.056), ch=0.012, bevel=0.006), "calf_l", "olive_dk")
    # Shin: deep, with a faceted front plate.
    k.add(loft(C, [(0.06, crect(0.082, 0.07, 0.028, 0.004, 0.006)), (0.13, crect(0.104, 0.078, 0.032, 0.02, 0.008)),
                   (0.27, crect(0.092, 0.074, 0.03, 0.016, 0.008)), (0.335, crect(0.07, 0.064, 0.026, 0.006,
                                                                                  0.006))], bevel=0.009),
          "calf_l", "olive")
    k.add(loft(C, [(0.09, crect(0.014, 0.052, 0.01, 0.114, 0.008)), (0.16, crect(0.016, 0.068, 0.012, 0.128, 0.008)),
                   (0.26, crect(0.014, 0.058, 0.01, 0.112, 0.008))], bevel=0.004), "calf_l", "olive_dk")
    k.add(rod(C.p(0.08, -0.082, 0.0), C.p(0.30, -0.07, 0.0), 0.018, 12), "calf_l", "gunmetal")
    k.add(box(C, (0.2, -0.076, 0.004), (0.09, 0.012, 0.046), ch=0.008, bevel=0.003), "calf_l", "graphite")
    for i in range(3):
        k.add(box(C, (0.235 + i * 0.016, 0.035, 0.082), (0.004, 0.024, 0.004), bevel=0.0015), "calf_l", "sand",
              lod1=False)
    # Ankle and foot (world-aligned: the sole on the floor at rest).
    A = Frame(k.head("foot_l"), X, FRONT_, Z)
    k.add(cyl(A, -0.06, 0.062, 0.038, 16, bevel=0.005), "foot_l", "gunmetal")
    foot = [(-0.092, 0.0), (0.112, 0.0), (0.12, 0.026), (0.106, 0.054), (0.04, 0.078), (-0.04, 0.102),
            (-0.092, 0.088)]
    k.add(prism(WX(), foot, 0.006, 0.142, bevel=0.009), "foot_l", "olive")
    k.add(prism(WX(), [(-0.098, 0.0), (0.116, 0.0), (0.116, 0.018), (-0.098, 0.018)], 0.0, 0.148, bevel=0.004),
          "foot_l", "rubber")
    k.add(prism(WX(), [(-0.07, 0.074), (0.0, 0.092), (0.0, 0.104), (-0.07, 0.094)], 0.03, 0.118, bevel=0.003),
          "foot_l", "olive_dk", lod1=False)
    toe = [(0.11, 0.0), (0.205, 0.0), (0.212, 0.016), (0.196, 0.044), (0.114, 0.06)]
    k.add(prism(WX(), toe, 0.01, 0.138, bevel=0.008), "ball_l", "olive")
    k.add(prism(WX(), [(0.106, 0.0), (0.212, 0.0), (0.212, 0.016), (0.106, 0.016)], 0.004, 0.144, bevel=0.004),
          "ball_l", "rubber")
