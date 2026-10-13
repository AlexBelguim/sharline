"""R6, the V-frame: the REARVIEW frame's body (art/briefs/player_robots/_P5_rearview.jpg, painted/R6_vframe_*).

Huge shoulder pauldrons on a wasp waist, a wide, low, flat hammerhead sensor bar (a sloped brow over a glowing teal
visor band, an optic at each end) on a short neck, and a bold teal-ringed rear camera in a housing between the
shoulder blades (the frame's gimmick: the rear-view mirror). Olive drab, cream stripes, gunmetal joints, teal
optics. A short sensor stalk on the left shoulder stays under the head top; nothing rises above the head (the halo
goes there).

The arms hang from under the pauldrons as in the concept: the clavicles are 7.5 cm longer than Rain's (shoulder
joints 0.39 m apart instead of 0.24 m), and the arms 13.5 cm longer (long arms, as drawn) so both hands reach a
rifle held with its stock outside the deep chest (frames.ron `gun_offset`).
A shoulder drum, a socket housing under each pad, elbow drums and an inner graphite frame fill every gap the clips
open. REARVIEW wears the `hammerhead` hitbox profile, whose head box covers the whole 0.44 m bar.

Every coordinate is in metres on the frame's rest skeleton (Rain's T-pose with those edits, 1.70 m, facing -Y, the
robot's RIGHT at -X); the left side is drawn and mirrored. `front` coordinates in the WX/WZ frames point to -Y.
"""
import math

from mathutils import Matrix, Vector

import robot_lib as R
from robot_lib import WX, WY, WZ, Frame, bolt, box, crect, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y

PREFIX = "R6"
LOD1_TRIS = 8000
EMIT_STRENGTH = 2.5
SKELETON = {"clavicle": 0.075, "upperarm": 0.055, "lowerarm": 0.08}
CONCEPT = str(R.REPO / "art" / "briefs" / "player_robots" / "painted" / "R6_vframe_turnaround_s11.jpg")
# The hero: Rain's jog, seen from behind on its left (the rear camera and the stalk read).
HERO = ("Jog_F", 0.3, (0.8, 1.0, 0.22))
UV_WEIGHTS = {"head": 2.0, "spine_03": 1.3, "hand_l": 1.3, "hand_r": 1.3}

PALETTE = {
    "olive": dict(color=(0.092, 0.118, 0.043), rough=0.62, metal=0.0, wear=0.28, vary=0.05),
    "olive_dk": dict(color=(0.060, 0.077, 0.030), rough=0.64, metal=0.0, wear=0.22, vary=0.05),
    "sand": dict(color=(0.50, 0.46, 0.32), rough=0.6, metal=0.0, wear=0.2, vary=0.02),
    "gunmetal": dict(color=(0.048, 0.050, 0.056), rough=0.42, metal=0.45, wear=0.08, vary=0.08),
    "graphite": dict(color=(0.019, 0.021, 0.025), rough=0.6, metal=0.3, wear=0.04, vary=0.08),
    "rubber": dict(color=(0.024, 0.024, 0.026), rough=0.88, metal=0.0, wear=0.0, vary=0.0),
    "teal": dict(color=(0.0, 0.42, 0.36), rough=0.25, metal=0.0, wear=0.0, vary=0.0, emit=(0.0, 0.95, 0.80)),
    "glass": dict(color=(0.006, 0.016, 0.02), rough=0.08, metal=0.0, wear=0.0, vary=0.0),
}
LOOK = dict(
    edge=0.5, edge_lift=1.6, edge_power=1.1, chip_color=(0.04, 0.042, 0.045, 1.0), chip_rim=0.45, chip_scale=32.0,
    rust=0.1, stain_color=(0.33, 0.17, 0.07, 1.0), stain_max=0.35, dirt_height=0.4, brush=0.78, brush_scale=2.6,
    blot=0.16, ao_floor=0.75, ao_distance=0.07, lit_base=0.88, lit_gain=0.08, stripes=False,
    # DIRECTION_LOG 33 (the in-world review, _in_world_tweak.jpg): 1.5x lighter paint, the AO baked once (in the base
    # colour, softer), softer edges; robot_lib caps the metal at 0.45.
    paint_gain=1.5,
)
SOCKETS = {
    # The jetpack mount on the lower back, and the rear camera's lens (the mirror's eye, looking back).
    "Back": ("spine_03", (0.0, 0.128, 1.19)),
    "RearCam": ("spine_03", Matrix.Translation((0.0, 0.19, 1.335))),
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
    k.hand(z_palm="graphite", z_back="olive", z_finger="gunmetal", z_knuckle="graphite", width=1.12)


# ------------------------------------------------------------------------------------------------ torso
CHEST = [  # z, half width, half depth, chamfer, forward offset
    (1.105, 0.082, 0.074, 0.028, 0.008),
    (1.230, 0.172, 0.120, 0.044, 0.010),
    (1.330, 0.222, 0.136, 0.054, 0.010),
    (1.425, 0.214, 0.124, 0.062, 0.004),
    (1.478, 0.168, 0.100, 0.054, -0.004),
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
    cf = chest_front
    secs = [(z, crect(hx, hd, c, 0.0, of)) for z, hx, hd, c, of in CHEST]
    k.add(loft(WZ(), secs, bevel=0.009, panel=PANEL), b, "olive", mirror=False)
    # Front plate: a raised hex-ish plate on the upper chest.
    plate = loft(WZ(), [(1.24, crect(0.104, 0.012, 0.010, 0.0, 0.135)),
                        (1.335, crect(0.17, 0.013, 0.012, 0.0, 0.150)),
                        (1.415, crect(0.142, 0.012, 0.010, 0.0, 0.134))], bevel=0.005, panel=PANEL_S)
    k.add(plate, b, "olive_dk", mirror=False)
    # The sternum vent under the plate: a dark slot with slats.
    k.add(wbox(0.0, 0.118, 1.198, 0.04, 0.022, 0.032, ch=0.008, bevel=0.004), b, "graphite", mirror=False)
    for i in range(3):
        k.add(wbox(0.0, 0.133, 1.18 + i * 0.017, 0.033, 0.009, 0.0035, bevel=0.0015), b, "gunmetal",
              lod1=False, mirror=False)
    # Cream stripes across the left chest.
    for z in (1.385, 1.363):
        k.add(wbox(0.1, cf(z) + 0.022, z, 0.04, 0.008, 0.0055, bevel=0.002), b, "sand", mirror=False)
    for x, z in ((0.14, 1.4), (0.13, 1.27)):
        k.add_sym(bolt(fwd((x, cf(z) + 0.025, z)), FRONT_, 0.0065), b, "gunmetal", lod1=False)
    # Side vents.
    for i in range(3):
        k.add_sym(wbox(0.212 - 0.004 * i, 0.03, 1.27 + i * 0.022, 0.016, 0.034, 0.006, bevel=0.002), b,
                  "graphite", lod1=False)
    # Collar round the neck.
    k.add(tube(WZ(), 1.455, 1.50, 0.084, 0.048, 20, 0.0, 0.006), b, "gunmetal", mirror=False)
    # Back plate, the rear camera in its housing, a hood over it, vents beside it.
    back = loft(WZ(), [(1.215, crect(0.13, 0.014, 0.012, 0.0, -0.115)),
                       (1.33, crect(0.175, 0.014, 0.012, 0.0, -0.138)),
                       (1.44, crect(0.15, 0.014, 0.012, 0.0, -0.122))], bevel=0.005, panel=PANEL_S)
    k.add(back, b, "olive_dk", mirror=False)
    C = Frame((0.0, 0.0, 1.335), Y, X, Z)  # along +Y (the back)
    k.add(loft(C, [(0.13, crect(0.104, 0.1, 0.036)), (0.16, crect(0.098, 0.094, 0.032))], bevel=0.006), b,
          "olive", mirror=False)
    k.add(cyl(C, 0.14, 0.176, 0.088, 26, bevel=0.007), b, "gunmetal", mirror=False)
    k.add(tube(C, 0.172, 0.188, 0.093, 0.076, 26), b, "olive_dk", mirror=False)
    k.add(tube(C, 0.17, 0.186, 0.076, 0.053, 26), b, "teal", mirror=False)
    k.add(cyl(C, 0.168, 0.18, 0.055, 22), b, "glass", mirror=False)
    k.add(cyl(C, 0.178, 0.184, 0.017, 12), b, "teal", mirror=False)
    hood = loft(WZ(), [(1.428, crect(0.096, 0.036, (0.0, 0.0, 0.012, 0.012), 0.0, -0.17)),
                       (1.456, crect(0.08, 0.034, (0.0, 0.0, 0.012, 0.012), 0.0, -0.165))], bevel=0.006)
    k.add(hood, b, "olive", mirror=False)
    for x, z in ((0.085, 1.245), (0.085, 1.425)):
        k.add_sym(bolt(Vector((x, 0.16, z)), Y, 0.007), b, "gunmetal", lod1=False)
    for i in range(4):
        k.add_sym(wbox(0.152, -0.15, 1.30 + i * 0.019, 0.024, 0.01, 0.0055, bevel=0.002), b, "graphite",
                  lod1=False)
    # Jetpack mount block.
    k.add(wbox(0.0, -0.118, 1.19, 0.075, 0.026, 0.034, ch=0.01, bevel=0.005), b, "graphite", mirror=False)
    for x in (-0.048, 0.048):
        k.add(cyl(Frame((x, 0.0, 1.19), Y, X, Z), 0.135, 0.15, 0.013, 12), b, "gunmetal", lod1=False,
              mirror=False)


# ------------------------------------------------------------------------------------------------ waist
def waist(k):
    # spine_02: a narrow dark core, an abdomen plate in front, a rib band.
    k.add(loft(WZ(), [(1.05, crect(0.074, 0.062, 0.024, 0.0, 0.012)),
                      (1.205, crect(0.088, 0.07, 0.028, 0.0, 0.012))], bevel=0.007), "spine_02", "graphite",
          mirror=False)
    k.add(loft(WZ(), [(1.06, crect(0.052, 0.012, 0.008, 0.0, 0.08)),
                      (1.12, crect(0.064, 0.012, 0.008, 0.0, 0.086))], bevel=0.004), "spine_02", "olive",
          mirror=False)
    k.add(loft(WZ(), [(1.125, crect(0.085, 0.071, 0.028, 0.0, 0.012)),
                      (1.141, crect(0.087, 0.072, 0.028, 0.0, 0.012))], bevel=0.003), "spine_02", "gunmetal",
          mirror=False)
    # spine_01: core, a narrow belt, a small lower plate, side pistons.
    k.add(loft(WZ(), [(0.90, crect(0.07, 0.06, 0.022, 0.0, 0.012)),
                      (1.07, crect(0.072, 0.062, 0.024, 0.0, 0.012))], bevel=0.006), "spine_01", "graphite",
          mirror=False)
    k.add(loft(WZ(), [(0.935, crect(0.094, 0.077, 0.03, 0.0, 0.012)),
                      (0.978, crect(0.094, 0.077, 0.03, 0.0, 0.012))], bevel=0.007), "spine_01", "gunmetal",
          mirror=False)
    k.add(loft(WZ(), [(0.985, crect(0.04, 0.01, 0.006, 0.0, 0.072)),
                      (1.045, crect(0.046, 0.01, 0.006, 0.0, 0.074))], bevel=0.003), "spine_01", "olive",
          mirror=False)
    k.add_sym(rod((0.066, -0.02, 0.97), (0.07, -0.02, 1.06), 0.01, 10), "spine_01", "gunmetal", lod1=False)


# ------------------------------------------------------------------------------------------------ pelvis
def pelvis(k):
    b = "pelvis"
    k.add(loft(WZ(), [(0.79, crect(0.085, 0.072, 0.03, 0.0, 0.012)),
                      (0.86, crect(0.128, 0.094, 0.036, 0.0, 0.012)),
                      (0.935, crect(0.118, 0.088, 0.036, 0.0, 0.012))], bevel=0.009, panel=PANEL), b, "olive",
          mirror=False)
    k.add(loft(WZ(), [(0.795, crect(0.038, 0.012, 0.008, 0.0, 0.088)),
                      (0.91, crect(0.074, 0.012, 0.01, 0.0, 0.104))], bevel=0.004), b, "olive_dk", mirror=False)
    k.add(wbox(0.0, 0.114, 0.872, 0.024, 0.006, 0.02, bevel=0.002), b, "sand", lod1=False, mirror=False)
    k.add_sym(bolt(fwd((0.055, 0.11, 0.9)), FRONT_, 0.006), b, "gunmetal", lod1=False)
    k.add(loft(WZ(), [(0.80, crect(0.072, 0.012, 0.01, 0.0, -0.08)),
                      (0.915, crect(0.104, 0.012, 0.012, 0.0, -0.094))], bevel=0.004), b, "olive_dk", mirror=False)


# ------------------------------------------------------------------------------------------------ head
def head(k):
    # A short neck: a gunmetal post with cables, hidden by the collar below and the bar above.
    N = Frame((0.0, -0.012, 1.40), Z, X, FRONT_)
    k.add(cyl(N, 0.0, 0.115, 0.04, 16, bevel=0.004), "neck_01", "gunmetal", mirror=False)
    k.add_sym(rod((0.03, -0.048, 1.41), (0.028, -0.044, 1.51), 0.008, 8), "neck_01", "graphite", lod1=False)
    b = "head"
    k.add(wbox(0.0, 0.004, 1.54, 0.06, 0.052, 0.05, ch=0.014, bevel=0.006), b, "graphite", mirror=False)
    # The hammerhead: a wide, low, flat bar. Its top slopes down to a brow at the front; under the brow the face
    # leans back and carries the visor band; the ends taper and round off.
    bar = [(0.15, 1.666), (0.134, 1.68), (0.07, 1.695), (-0.1, 1.70), (-0.13, 1.684), (-0.132, 1.61),
           (-0.108, 1.585), (0.096, 1.585), (0.132, 1.6), (0.116, 1.656)]
    end = R.poly_scale([(f - 0.01, z - 1.642) for f, z in bar], 0.8, 0.68, 0.01, 1.642)
    k.add(loft(WX(), [(-0.21, end), (-0.184, bar), (0.184, bar), (0.21, end)], bevel=0.01,
               panel=dict(min_area=0.004, w=0.007, d=0.002, normal=Z, min_dot=0.9)), b, "olive", mirror=False)
    # The visor face leans back 16 degrees: a dark frame across it, a big glowing pill in the middle and a round
    # optic toward each end.
    up = Vector((0.0, 0.276, 0.961))
    n = X.cross(up)
    V = Frame(fwd((0.0, 0.124, 1.628)), n, X, up)
    k.add(loft(V, [(-0.004, crect(0.15, 0.029, 0.022)), (0.008, crect(0.15, 0.029, 0.022))], bevel=0.003), b,
          "graphite", mirror=False)
    k.add(loft(V, [(0.0, crect(0.098, 0.022, 0.018)), (0.013, crect(0.098, 0.022, 0.018))], bevel=0.003), b,
          "teal", mirror=False)
    E = V.at(0.0, 0.135, 0.0)
    k.add_sym(tube(E, -0.002, 0.016, 0.025, 0.016, 18), b, "gunmetal")
    k.add_sym(cyl(E, 0.0, 0.012, 0.0165, 14), b, "teal")
    # The brow's cream stripe, a darker top panel, end caps with slots, a vent at the back.
    k.add(loft(WX(), [(-0.12, crect(0.009, 0.004, 0.0025, 0.138, 1.673)),
                      (0.12, crect(0.009, 0.004, 0.0025, 0.138, 1.673))], bevel=0.0015), b, "sand", lod1=False,
          mirror=False)
    ridge = [(0.075, -0.105), (0.075, 0.03), (0.0, 0.075), (-0.075, 0.03), (-0.075, -0.105)]
    k.add(prism(WZ(), ridge, 1.692, 1.704, bevel=0.003), b, "olive_dk", mirror=False)
    k.add_sym(cyl(Frame((0.203, 0.008, 1.64), X, FRONT_, Z), 0.0, 0.012, 0.038, 18, bevel=0.003), b, "gunmetal")
    k.add_sym(wbox(0.217, -0.008, 1.64, 0.002, 0.024, 0.006, bevel=0.001), b, "graphite", lod1=False)
    k.add(wbox(0.0, -0.133, 1.64, 0.06, 0.005, 0.02, ch=0.004, bevel=0.002), b, "graphite", lod1=False,
          mirror=False)


# ------------------------------------------------------------------------------------------------ shoulders
def shoulders(k):
    b = "clavicle_l"
    # The socket housing round the shoulder joint, under the pad: it fills the space between chest, pad and arm.
    k.add(wbox(0.178, -0.004, 1.334, 0.052, 0.074, 0.064, ch=0.026, bevel=0.006), b, "gunmetal")
    pad = [(0.142, 1.428), (0.182, 1.5), (0.296, 1.51), (0.358, 1.462), (0.368, 1.374), (0.338, 1.332),
           (0.24, 1.332), (0.178, 1.37)]
    k.add(prism(WY(), pad, -0.14, 0.138, bevel=0.016, panel=PANEL), b, "olive")
    # The dark rim along the pad's lower edge.
    rim = [(0.192, 1.37), (0.352, 1.382), (0.376, 1.364), (0.346, 1.324), (0.238, 1.324), (0.182, 1.358)]
    k.add(prism(WY(), rim, -0.143, 0.141, bevel=0.004), b, "gunmetal")
    # A darker top plate.
    top = [(0.198, 1.496), (0.29, 1.504), (0.342, 1.468), (0.338, 1.454), (0.284, 1.488), (0.203, 1.482)]
    k.add(prism(WY(), top, -0.116, 0.114, bevel=0.003), b, "olive_dk", lod1=False)
    for x, z in ((0.205, 1.44), (0.315, 1.44)):
        k.add(bolt(fwd((x, 0.138, z)), FRONT_, 0.008), b, "gunmetal", lod1=False)
    # The sensor stalk on the left shoulder only (looking back; its top stays under the head top).
    k.add(rod((0.258, 0.05, 1.48), (0.27, 0.098, 1.585), 0.016, 12), b, "gunmetal", mirror=False)
    S = Frame((0.272, 0.104, 1.602), Y, X, Z)
    k.add(box(S, (0.0, 0.0, 0.0), (0.03, 0.026, 0.02), ch=0.008, bevel=0.004), b, "olive_dk", mirror=False)
    k.add(cyl(S, 0.026, 0.036, 0.011, 12), b, "teal", mirror=False)


# ------------------------------------------------------------------------------------------------ arms
def arms(k):
    U = k.bone_frame("upperarm_l")  # along the arm, front, up
    Uh = k.head("upperarm_l")
    Lu = k.length("upperarm_l")
    # The shoulder: a ball in a drum round the arm's root (the arm turns inside it, under the pad).
    k.add(sphere(Uh, 0.058, 16, 10), "upperarm_l", "gunmetal")
    k.add(cyl(U, -0.022, 0.052, 0.063, 18, bevel=0.006), "upperarm_l", "gunmetal")
    k.add(tube(U, 0.012, 0.024, 0.066, 0.05, 18), "upperarm_l", "graphite", lod1=False)
    k.add(loft(U, [(0.058, crect(0.054, 0.057, 0.024)), (Lu * 0.56, crect(0.06, 0.062, 0.026, 0.0, 0.002)),
                   (Lu - 0.042, crect(0.05, 0.053, 0.022))], bevel=0.01), "upperarm_l", "olive")
    k.add(rod(U.p(0.07, 0.0, -0.058), U.p(Lu - 0.03, 0.0, -0.052), 0.012, 10), "upperarm_l", "gunmetal",
          lod1=False)
    # Elbow: a ball and a hinge drum across it.
    Lh = k.head("lowerarm_l")
    L = k.bone_frame("lowerarm_l")
    Ll = k.length("lowerarm_l")
    k.add(sphere(Lh, 0.05, 16, 10), "lowerarm_l", "gunmetal")
    k.add(cyl(Frame(Lh, L.a[2], L.a[0], L.a[1]), -0.054, 0.054, 0.046, 18, bevel=0.005), "lowerarm_l", "gunmetal")
    # The forearm guard, two cream bands round it, a darker plate on the outside, bolts.
    e = Ll - 0.222  # the forearm grew by this much
    k.add(loft(L, [(0.036, crect(0.056, 0.058, 0.023)), (0.10, crect(0.072, 0.077, 0.029, 0.004, 0.006)),
                   (0.185 + e, crect(0.07, 0.075, 0.029, 0.004, 0.006)),
                   (0.212 + e, crect(0.058, 0.062, 0.025, 0.002, 0.003))], bevel=0.011),
          "lowerarm_l", "olive")
    for a0, h1, h2 in ((0.064, 0.0665, 0.0705), (0.084, 0.0725, 0.0785)):
        k.add(loft(L, [(a0, crect(h1, h2, 0.028, 0.003, 0.004)), (a0 + 0.012, crect(h1, h2, 0.028, 0.003,
                                                                                    0.004))], bevel=0.002, segs=1),
              "lowerarm_l", "sand")
    k.add(loft(L, [(0.112, crect(0.048, 0.008, 0.006, 0.004, 0.083)), (0.182 + e, crect(0.05, 0.008, 0.006, 0.004,
                                                                                        0.083))],
               bevel=0.003), "lowerarm_l", "olive_dk", lod1=False)
    for a in (0.125, 0.17 + e):
        k.add(bolt(L.p(a, 0.03, 0.092), L.a[2], 0.006, 0.004), "lowerarm_l", "gunmetal", lod1=False)
    # Wrist cuff, on the twist bone (it rolls with the wrist).
    k.add(loft(L, [(Ll - 0.024, crect(0.048, 0.05, 0.018)), (Ll + 0.004, crect(0.043, 0.045, 0.016))],
               bevel=0.004), "lowerarm_twist_01_l", "gunmetal")


# ------------------------------------------------------------------------------------------------ legs
def legs(k):
    T = k.bone_frame("thigh_l")  # along down, front, outward
    k.add(sphere(k.head("thigh_l"), 0.056, 16, 10), "thigh_l", "gunmetal")
    H = Frame(k.head("thigh_l"), X, FRONT_, Z)
    k.add(cyl(H, 0.03, 0.078, 0.052, 18, bevel=0.005), "thigh_l", "gunmetal")
    k.add(cyl(H, 0.076, 0.084, 0.032, 14), "thigh_l", "graphite", lod1=False)
    k.add(loft(T, [(0.075, crect(0.084, 0.076, 0.032, 0.0, 0.01)), (0.16, crect(0.104, 0.084, 0.034, 0.016, 0.012)),
                   (0.29, crect(0.094, 0.078, 0.032, 0.012, 0.01)), (0.345, crect(0.076, 0.068, 0.028, 0.004,
                                                                                  0.008))],
               bevel=0.01, panel=PANEL), "thigh_l", "olive")
    k.add(loft(T, [(0.10, crect(0.012, 0.058, 0.008, 0.096, 0.012)), (0.27, crect(0.012, 0.062, 0.008, 0.106,
                                                                                 0.012))], bevel=0.004),
          "thigh_l", "olive_dk")
    for a in (0.205, 0.228):
        k.add(box(T, (a, 0.116, 0.012), (0.006, 0.008, 0.052), bevel=0.002), "thigh_l", "sand")
    k.add(rod(T.p(0.10, -0.07, -0.01), T.p(0.31, -0.064, -0.01), 0.014, 10), "thigh_l", "gunmetal", lod1=False)
    k.add(bolt(T.p(0.12, 0.108, 0.058), T.a[1], 0.006, 0.004), "thigh_l", "gunmetal", lod1=False)
    # Knee: a hinge drum with a hub disc, a cap.
    C = k.bone_frame("calf_l")
    K = Frame(k.head("calf_l"), X, FRONT_, Z)
    k.add(cyl(K, -0.066, 0.076, 0.058, 18, bevel=0.006), "calf_l", "gunmetal")
    k.add(cyl(K, 0.074, 0.086, 0.04, 16), "calf_l", "graphite")
    k.add(cyl(K, 0.084, 0.09, 0.02, 10), "calf_l", "gunmetal", lod1=False)
    k.add(box(C, (0.035, 0.074, 0.006), (0.05, 0.025, 0.056), ch=0.012, bevel=0.006), "calf_l", "olive_dk")
    # Shin: deep, a faceted plate in front, pistons behind.
    k.add(loft(C, [(0.06, crect(0.084, 0.076, 0.03, 0.004, 0.008)), (0.13, crect(0.106, 0.084, 0.034, 0.02, 0.01)),
                   (0.27, crect(0.094, 0.08, 0.032, 0.016, 0.01)), (0.335, crect(0.072, 0.068, 0.028, 0.006,
                                                                                 0.008))],
               bevel=0.01, panel=PANEL), "calf_l", "olive")
    k.add(loft(C, [(0.09, crect(0.014, 0.054, 0.01, 0.114, 0.01)), (0.16, crect(0.016, 0.07, 0.012, 0.128, 0.01)),
                   (0.26, crect(0.014, 0.06, 0.01, 0.112, 0.01))], bevel=0.004), "calf_l", "olive_dk")
    k.add(rod(C.p(0.08, -0.084, 0.0), C.p(0.30, -0.072, 0.0), 0.018, 12), "calf_l", "gunmetal")
    k.add(box(C, (0.2, -0.078, 0.006), (0.09, 0.012, 0.048), ch=0.008, bevel=0.003), "calf_l", "graphite")
    for i in range(3):
        k.add(box(C, (0.235 + i * 0.016, 0.035, 0.092), (0.004, 0.024, 0.004), bevel=0.0015), "calf_l", "sand",
              lod1=False)
    # Ankle and foot (world-aligned: the sole on the floor at rest).
    A = Frame(k.head("foot_l"), X, FRONT_, Z)
    k.add(cyl(A, -0.06, 0.07, 0.04, 18, bevel=0.005), "foot_l", "gunmetal")
    foot = [(-0.098, 0.0), (0.114, 0.0), (0.122, 0.026), (0.108, 0.056), (0.04, 0.08), (-0.04, 0.106),
            (-0.098, 0.092)]
    k.add(prism(WX(), foot, 0.006, 0.152, bevel=0.009, panel=PANEL_S), "foot_l", "olive")
    k.add(prism(WX(), [(-0.104, 0.0), (0.118, 0.0), (0.118, 0.018), (-0.104, 0.018)], 0.0, 0.158, bevel=0.004),
          "foot_l", "rubber")
    k.add(prism(WX(), [(-0.07, 0.076), (0.0, 0.094), (0.0, 0.106), (-0.07, 0.096)], 0.03, 0.128, bevel=0.003),
          "foot_l", "olive_dk", lod1=False)
    toe = [(0.112, 0.0), (0.21, 0.0), (0.217, 0.016), (0.2, 0.046), (0.116, 0.062)]
    k.add(prism(WX(), toe, 0.01, 0.148, bevel=0.008), "ball_l", "olive")
    k.add(prism(WX(), [(0.108, 0.0), (0.217, 0.0), (0.217, 0.016), (0.108, 0.016)], 0.004, 0.154, bevel=0.004),
          "ball_l", "rubber")
