"""C3, the WORKFRAME: the white robot bolted into a lifting frame (the user's pick from
art/briefs/player_robots/_P_upgrades.jpg, version B: bigger and more orange). Slab shoulders and a thick breastplate in orange
with ivory stripes, steel beams and rams along the outside of the arms and legs, drum gauntlets, square kneepads, a roll bar
behind the neck, tool boxes and orange work boots; the helmet and the hips stay ivory. Its two sides are not the same: the
left shoulder, gauntlet and knee are striped, the right ones plain.
"""
import math

import frame_a1 as A
from frame_a1 import cable, cf, cut, fwd, keep, oct_, over, piston, plate, upper, wbox
from frame_kin import (BAKE_SHIFT, EMIT_STRENGTH, HERO, LOD1_TRIS, PALETTE, SKELETON, SOCKETS, UV_WEIGHTS, Dress, look,  # noqa: F401
                       port)
from robot_lib import WX, WZ, Frame, X, Y, Z, bolt, box, cyl, prism, rod, tube

PREFIX = "C3"
LOOK = look(decals=[], stripes=True, stripe_m=0.046, stripe_color=(0.79, 0.695, 0.59, 1.0))
FRONT = -Y


def rule(bone, zone):
    part = bone.rsplit("_", 1)[0]
    if part == "clavicle" and zone != "graphite":
        return None  # a bigger cap instead
    if part == "lowerarm" and zone in ("white", "leather"):
        return None  # the gauntlet instead
    if zone == "white" and (part in ("upperarm", "thigh", "calf", "spine_01")):
        return "dark"
    if zone == "white" and part.split("_")[0] in ("foot", "ball", "hand", "index", "middle", "ring", "pinky"):
        return "orange"
    if zone in ("web", "web_dk"):
        return "olive"  # the look's stripes would show on webbing
    return zone


def pair(k, shape, bone, left, right):
    """The same shape on both sides in two finishes."""
    k.add(shape, bone, left, mirror=False)
    k.add_r(shape, bone, right)


def build(k):
    d = Dress(k, rule)
    A.torso(d)
    A.hips(d)
    A.head(d)
    A.arms(d)
    A.legs(d)
    leg_frame(k)
    A.fit_legs(k)
    A.boots(d)
    boot_caps(k)
    A.hands(d)
    port(k)
    chest(k)
    shoulders(k)
    arm_frame(k)
    belt(k)
    A.finish(k)


def chest(k):
    b = "spine_03"
    fr = Frame((0, 0, 0), FRONT, X, Z)
    half = [(0.0, 1.176), (0.058, 1.182), (0.098, 1.236), (0.104, 1.318), (0.074, 1.378), (0.0, 1.384)]
    slab = keep(plate(WZ(), A.CHEST, bevel=0.007, grow=0.0170), prism(fr, half + [(-x, z) for x, z in reversed(half[1:-1])], 0.03, 0.3))
    k.add(slab.bevel(0.0035, 2, 40.0), b, "stripe", mirror=False)
    for x, z in ((0.050, 1.196), (0.086, 1.304), (0.056, 1.364)):
        k.add_sym(bolt(fwd(x, cf(z) + 0.0165, z), FRONT, r=0.0048, h=0.0026, n=6), b, "steel", lod1=False)
    # The lifting frame's yoke: a rail over each shoulder from the mount on the back to the chest, and the roll bar.
    for sx in (1, -1):
        cable(k, [fwd(sx * 0.074, -0.086, 1.340), fwd(sx * 0.074, -0.088, 1.400), fwd(sx * 0.074, -0.060, 1.440),
                  fwd(sx * 0.074, 0.010, 1.452), fwd(sx * 0.074, 0.070, 1.434), fwd(sx * 0.074, cf(1.38) + 0.012, 1.384),
                  fwd(sx * 0.076, cf(1.33) + 0.010, 1.335)], 0.0090, b, "gunmetal", lod1=True, n=10)
        k.add(wbox(sx * 0.076, cf(1.325) + 0.008, 1.322, 0.016, 0.009, 0.018, ch=0.004, bevel=0.002), b, "graphite", mirror=False)
        k.add(bolt(fwd(sx * 0.076, cf(1.325) + 0.0165, 1.322), FRONT, r=0.0060, h=0.0030, n=6), b, "steel", lod1=False, mirror=False)
    cable(k, [fwd(0.098, -0.084, 1.360), fwd(0.102, -0.098, 1.430), fwd(0.096, -0.106, 1.492), fwd(0.060, -0.110, 1.512),
              fwd(0.0, -0.111, 1.515), fwd(-0.060, -0.110, 1.512), fwd(-0.096, -0.106, 1.492), fwd(-0.102, -0.098, 1.430),
              fwd(-0.098, -0.084, 1.360)], 0.0105, b, "graphite", lod1=True, n=12, steps=6)
    for sx in (1, -1):
        k.add(wbox(sx * 0.099, -0.080, 1.362, 0.014, 0.014, 0.020, ch=0.004, bevel=0.002), b, "gunmetal", mirror=False)
        k.add(rod(fwd(sx * 0.101, -0.100, 1.446), fwd(sx * 0.080, -0.070, 1.434), 0.0060, 10), b, "steel", mirror=False)


def shoulders(k):
    """Orange slabs standing out over the joints, on the clavicle: they stay level however the arm hangs."""
    b = "clavicle_l"
    c = k.head("upperarm_l")
    W = WZ((c.x + 0.020, c.y, c.z))
    rows = [(-0.030, 0.078, 0.090, 0.014, 0.012, 0.004), (0.064, 0.092, 0.100, 0.020, 0.002, 0.004),
            (0.100, 0.084, 0.090, 0.018, -0.002, 0.004), (0.114, 0.066, 0.072, 0.014, -0.006, 0.004)]
    cap = cut(plate(W, rows, bevel=0.005), plate(W, [(-0.1, *rows[0][1:]), rows[1], (0.090, *rows[2][1:]), (0.103, *rows[3][1:])],
                                                 bevel=0.0, grow=-0.010))
    for sg in (1, -1):
        cap = cut(cap, prism(Frame(W.p(), X, FRONT, Z), [(sg * 0.036, -0.08), (sg * 0.2, -0.08), (sg * 0.2, 0.050), (sg * 0.074, 0.040)],
                             -0.2, 0.2))
    cap = cut(cap, box(W, (0.0, -0.10, 0.0), (0.060, 0.032, 0.2)))  # open under the neck
    pair(k, cap, b, "stripe", "orange")
    rim = cut(keep(plate(W, rows, bevel=0.005, grow=0.0036), box(W, (0.064, 0.0, 0.0), (0.0055, 0.2, 0.2))), plate(W, rows, bevel=0.0))
    k.add(rim, b, "gunmetal")
    for u, v in ((-0.046, -0.044), (0.040, -0.044), (-0.046, 0.052), (0.040, 0.052)):
        k.add(bolt(W.p(0.1142, u, v), Z, r=0.0050, h=0.0026, n=6), b, "steel", lod1=False)
    k.add(rod(W.p(0.030, -0.070, -0.030), W.p(0.060, 0.010, -0.030), 0.0075, 10), b, "steel")


def arm_frame(k):
    """Along the arm, outside it when it hangs (up in the T-pose): a beam with a ram, a hinge, and the gauntlet."""
    b, lb = "upperarm_l", "lowerarm_l"
    U, L = k.bone_frame(b), k.bone_frame(lb)
    Lu, Ll = k.length(b), k.length(lb)
    k.add(plate(U, [(0.086, 0.018, 0.008, 0.004, 0.0, 0.066), (0.130, 0.015, 0.007, 0.004, 0.0, 0.058),
                    (Lu + 0.004, 0.016, 0.006, 0.004, 0.0, 0.055)], bevel=0.0018), b, "gunmetal")
    piston(k, U.p(0.080, -0.046, 0.034), U.p(Lu - 0.004, -0.040, 0.026), 0.0100, b)
    H = Frame(k.head(lb), L.a[2], L.a[0], L.a[1])
    k.add(cyl(H, 0.044, 0.064, 0.0290, 24, bevel=0.003), b, "gunmetal")
    k.add(cyl(H, 0.062, 0.0670, 0.0190, 20, bevel=0.0014), b, "orange")
    k.add(cyl(H, 0.066, 0.0695, 0.0070, 6), b, "steel", lod1=False)
    # The gauntlet: an orange drum, striped on the left, steel rims, a ram on the back and a cut-out with a slat vent.
    rows = [(0.050, 0.050, 0.050, 0.018, 0.0, 0.0), (0.066, 0.063, 0.062, 0.024, 0.0, 0.0), (Ll - 0.070, 0.058, 0.057, 0.022, 0.0, 0.0),
            (Ll - 0.040, 0.046, 0.045, 0.017, 0.0, 0.0)]
    g = cut(plate(L, rows, bevel=0.004), plate(L, [(0.0, 0.043, 0.042, 0.014, 0.0, 0.0), (Ll, 0.037, 0.036, 0.012, 0.0, 0.0)], bevel=0.0))
    k.add(g, lb, "orange")
    band = keep(plate(L, rows, bevel=0.004, grow=0.0036), box(L, ((Ll + 0.006) / 2, 0.0, 0.0), (Ll / 2 - 0.092, 0.2, 0.2)))
    pair(k, cut(band, plate(L, rows, bevel=0.0, grow=-0.001)).bevel(0.0014, 1, 40.0), lb, "stripe", "orange")
    for c, r in ((0.082, 0.0040), (Ll - 0.076, 0.0036)):
        t = cut(keep(plate(L, rows, bevel=0.003, grow=0.0052), box(L, (c, 0.0, 0.0), (0.0045, 0.2, 0.2))), plate(L, rows, bevel=0.0))
        k.add(t, lb, "gunmetal")
    for u in (0.022, -0.022):
        k.add(bolt(L.p(0.082, u, 0.0665), L.a[2], r=0.0042, h=0.0022, n=6), lb, "steel", lod1=False)
    piston(k, L.p(0.040, -0.062, 0.004), L.p(Ll - 0.030, -0.052, 0.002), 0.0085, lb)


def leg_frame(k):
    """Outside each leg: a beam from the hip joint to the knee, one down to the ankle, and rams (drawn on Rain's lengths)."""
    b, cb_ = "thigh_l", "calf_l"
    T, C = k.bone_frame(b), k.bone_frame(cb_)
    H = Frame(T.p(0.012, -0.004, 0.0), T.a[2], T.a[0], T.a[1])
    k.add(cyl(H, 0.030, 0.092, 0.042, 28, bevel=0.004), b, "gunmetal")
    k.add(cyl(H, 0.090, 0.0965, 0.0290, 24, bevel=0.0016), b, "orange")
    k.add(cyl(H, 0.096, 0.0990, 0.0095, 6), b, "steel", lod1=False)
    beam = plate(T, [(0.030, 0.021, 0.0080, 0.004, -0.004, 0.084), (0.200, 0.016, 0.0075, 0.004, -0.004, 0.082),
                     (0.420, 0.019, 0.0060, 0.004, 0.0, 0.0785)], bevel=0.002)
    for c in (0.110, 0.160, 0.210, 0.260):
        beam = cut(beam, cyl(Frame(T.p(c, -0.004, 0.0), T.a[2], T.a[0], T.a[1]), 0.0, 0.2, 0.0085, 14))
    k.add(beam, b, "gunmetal")
    piston(k, T.p(0.050, 0.040, 0.078), T.p(0.385, 0.030, 0.070), 0.0100, b)
    Kh = k.head(cb_)
    K = Frame(Kh, X, FRONT, Z)
    k.add(cyl(K, 0.068, 0.0880, 0.0350, 24, bevel=0.003), cb_, "gunmetal")
    k.add(cyl(K, 0.086, 0.0915, 0.0225, 20, bevel=0.0014), cb_, "orange")
    k.add(cyl(K, 0.091, 0.0935, 0.0080, 6), cb_, "steel", lod1=False)
    k.add(plate(C, [(0.026, 0.018, 0.0070, 0.004, -0.004, 0.0760), (0.120, 0.016, 0.0070, 0.004, -0.008, 0.0690),
                    (0.250, 0.013, 0.0065, 0.004, -0.006, 0.0530), (0.360, 0.013, 0.0060, 0.004, -0.004, 0.0420)], bevel=0.0018), cb_,
          "gunmetal")
    piston(k, C.p(0.050, -0.034, 0.066), C.p(0.350, -0.022, 0.038), 0.0090, cb_)
    k.add(cyl(Frame(C.p(0.368, 0.0, 0.0), C.a[2], C.a[0], C.a[1]), 0.026, 0.050, 0.0190, 18, bevel=0.002), cb_, "gunmetal")
    # A square kneepad on the shin's top, and a tool box on the thigh with two handles standing in it.
    pad = plate(C, [(0.060, 0.050, 0.044, 0.012, 0.020, 0.0), (0.076, 0.060, 0.050, 0.014, 0.020, 0.0),
                    (0.136, 0.060, 0.050, 0.014, 0.018, 0.0), (0.156, 0.046, 0.040, 0.012, 0.018, 0.0)], bevel=0.004)
    pad = keep(pad, box(C, (0.1, 0.100, 0.0), (0.1, 0.062, 0.2)))
    pair(k, pad, cb_, "stripe", "orange")
    for c, u in ((0.078, 0.030), (0.078, -0.030), (0.134, 0.030), (0.134, -0.030)):
        k.add(bolt(C.p(c, 0.0785, u), C.a[1], r=0.0046, h=0.0024, n=6), cb_, "steel", lod1=False)
    k.add(box(T, (0.170, -0.052, 0.082), (0.052, 0.026, 0.017), ch=0.005, bevel=0.002), b, "orange")
    k.add(box(T, (0.128, -0.052, 0.082), (0.008, 0.0275, 0.0185), bevel=0.0015), b, "gunmetal", lod1=False)
    for u, z in ((-0.064, "graphite"), (-0.042, "steel")):
        k.add(cyl(Frame(T.p(0.118, u, 0.082), -T.a[0], T.a[1], T.a[2]), 0.0, 0.040, 0.0085, 12, bevel=0.0014), b, z, lod1=False)


def boot_caps(k):
    """A steel toe cap and an ankle guard over the boots."""
    cx = k.head("foot_l").x
    toe = keep(upper(cx, A.TOE_ROWS, 0.0070), prism(WZ(), [(cx - 0.1, 0.136), (cx + 0.1, 0.136), (cx + 0.1, 0.3), (cx - 0.1, 0.3)], 0.030, 0.2))
    k.add(toe.bevel(0.0014, 1, 40.0), "ball_l", "gunmetal")
    guard = keep(upper(cx, A.HEEL_ROWS, 0.0080), prism(WX(), [(-0.052, 0.050), (0.030, 0.050), (0.018, 0.118), (-0.036, 0.118)], cx, cx + 0.2))
    k.add(guard.bevel(0.0016, 1, 40.0), "foot_l", "dark")
    k.add(bolt((cx + 0.0510, 0.012, 0.074), X, r=0.0050, h=0.0024, n=6), "foot_l", "steel", lod1=False)


def belt(k):
    """Tool boxes either side of the belt."""
    b = "spine_02"
    k.add_sym(wbox(0.108, 0.024, 1.062, 0.024, 0.040, 0.034, ch=0.006, bevel=0.003), b, "olive")
    k.add_sym(wbox(0.110, 0.024, 1.086, 0.0255, 0.0415, 0.013, ch=0.004, bevel=0.0025), b, "olive_dk")
    k.add_sym(wbox(0.1350, 0.024, 1.074, 0.002, 0.007, 0.009, bevel=0.0008), b, "gunmetal", lod1=False)
    for i in range(3):  # tools standing in the left box
        k.add(rod(fwd(0.100 + 0.008 * i, -0.004 + 0.016 * i, 1.080), fwd(0.101 + 0.008 * i, -0.006 + 0.016 * i, 1.124 - 0.008 * i), 0.0055, 10),
              b, ("graphite", "orange", "steel")[i], lod1=False, mirror=False)
