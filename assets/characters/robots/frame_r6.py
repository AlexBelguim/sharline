"""R6, the REARVIEW: the white robot as a scout (the user's pick from art/briefs/player_robots/_P_upgrades.jpg). A sensor bar
over the visor with a teal lens at each end, a camera on each shoulder, two antennas, and dark, lighter-looking limbs under
the ivory chest and helmet.

The bar keeps the size of its head box (`hitboxes.ron` "hammerhead"): 0.44 m across, up to about 1.70 m.
"""
import frame_a1 as A
from frame_a1 import cable, cut, fwd, keep, oct_, over, plate, wbox
from frame_kin import (BAKE_SHIFT, EMIT_STRENGTH, HERO, LOD1_TRIS, PALETTE, SKELETON, SOCKETS, UV_WEIGHTS, Dress, look,  # noqa: F401
                       port)
from robot_lib import WX, WZ, Frame, X, Y, Z, bolt, box, cyl, loft, rod, tube

PREFIX = "R6"
LOOK = look()
FRONT = -Y
# The bar's section as (front, up), cut corners, about its middle.
BAR_F, BAR_Z = 0.118, 1.673


def rule(bone, zone):
    part = bone.rsplit("_", 1)[0]
    if zone == "white" and part in ("upperarm", "lowerarm", "thigh", "calf", "foot", "ball", "pelvis", "spine_01", "hand"):
        return "dark"
    if zone == "white" and part.split("_")[0] in ("index", "middle", "ring", "pinky"):
        return "dark"
    return zone


def build(k):
    d = Dress(k, rule)
    A.torso(d)
    A.hips(d)
    A.head(d)
    A.arms(d)
    A.legs(d)
    limbs(k)
    A.fit_legs(k)
    A.boots(d)
    A.hands(d)
    port(k)
    bar(k)
    shoulders(k)
    aerials(k)
    A.finish(k)


def section(hf, hz, c, rake=0.0):
    return [(BAR_F + f, BAR_Z + z + rake * f) for f, z in ((-hf, -hz + c), (-hf + c, -hz), (hf - c, -hz), (hf, -hz + c), (hf, hz - c * 1.4),
                                                         (hf - c * 1.8, hz), (-hf + c, hz), (-hf, hz - c))]


def bar(k):
    b = "head"

    def shell(g=0.0, w=0.196):
        rows = [(-w, section(0.038 + g, 0.024 + g, 0.008)), (-w + 0.026, section(0.050 + g, 0.034 + g, 0.012)),
                (-0.118, section(0.049 + g, 0.033 + g, 0.012)), (-0.080, section(0.045 + g, 0.028 + g, 0.010)),
                (0.080, section(0.045 + g, 0.028 + g, 0.010)), (0.118, section(0.049 + g, 0.033 + g, 0.012)),
                (w - 0.026, section(0.050 + g, 0.034 + g, 0.012)), (w, section(0.038 + g, 0.024 + g, 0.008))]
        return loft(WX(), rows)

    body = shell()
    # The long window in front, and a seam round each end.
    body = cut(body, wbox(0.0, BAR_F + 0.05, BAR_Z - 0.002, 0.122, 0.024, 0.0145, ch=0.005))
    for sx in (1, -1):
        body = cut(body, cut(wbox(sx * 0.140, BAR_F, BAR_Z, 0.0012, 0.1, 0.1), shell(-0.003)))
        body = cut(body, cyl(Frame(fwd(sx * 0.168, BAR_F, BAR_Z), FRONT, X, Z), 0.026, 0.1, 0.0255, 24))
    k.add(body.bevel(0.0028, 2, 30.0), b, "white", mirror=False)
    k.add(shell(-0.004, 0.190), b, "graphite", mirror=False)
    k.add(wbox(0.0, BAR_F + 0.035, BAR_Z - 0.002, 0.123, 0.005, 0.0153, ch=0.004, bevel=0.001), b, "visor", mirror=False)
    for sx in (1, -1):
        L = Frame(fwd(sx * 0.168, BAR_F, BAR_Z), FRONT, X, Z)
        k.add(tube(L, 0.020, 0.056, 0.0255, 0.0190, 28), b, "gunmetal", mirror=False)
        k.add(tube(L, 0.050, 0.0590, 0.0272, 0.0195, 28), b, "taupe", mirror=False)
        k.add(cyl(L, 0.020, 0.0450, 0.0192, 24), b, "graphite", mirror=False)
        k.add(tube(L, 0.0445, 0.0475, 0.0182, 0.0115, 24), b, "lens", mirror=False)
        k.add(cyl(L, 0.0445, 0.0490, 0.0092, 18, bevel=0.0014), b, "visor", mirror=False)
        # The end cap, bolted on; an orange tag behind it.
        S = Frame(fwd(sx * 0.194, BAR_F, BAR_Z), X * sx, FRONT, Z)
        k.add(box(S, (0.006, 0.0, 0.0), (0.010, 0.033, 0.020), ch=0.007, bevel=0.002), b, "gunmetal", mirror=False)
        for f in (0.018, -0.018):
            k.add(bolt(S.p(0.016, f, 0.0), S.a[0], r=0.0036, h=0.0018, n=6), b, "steel", lod1=False, mirror=False)
        k.add(wbox(sx * 0.142, BAR_F - 0.004, BAR_Z + 0.0338, 0.014, 0.012, 0.0014, bevel=0.0006), b, "orange", lod1=False, mirror=False)
        # Its mount: a bracket down to the cap, a ram behind it and a cable to the ear.
        k.add(wbox(sx * 0.046, 0.072, 1.690, 0.007, 0.034, 0.011, ch=0.004, bevel=0.0015), b, "gunmetal", mirror=False)
        k.add(rod(fwd(sx * 0.046, 0.050, 1.692), fwd(sx * 0.046, 0.000, 1.698), 0.0055, 10), b, "steel", mirror=False)
        cable(k, [fwd(sx * 0.120, BAR_F - 0.040, BAR_Z - 0.006), fwd(sx * 0.119, 0.050, 1.668), fwd(sx * 0.110, 0.034, 1.628),
                  fwd(sx * 0.092, 0.036, 1.602)], 0.0042, b)
    # The heat fins on top, small extra eyes under the window.
    for i in range(6):
        k.add(wbox(-0.030 + 0.012 * i, BAR_F - 0.012, BAR_Z + 0.0285, 0.0022, 0.017, 0.0032, bevel=0.0007), b, "gunmetal", lod1=False,
              mirror=False)


def shoulders(k):
    """A camera on a short mast on each shoulder cap, near the neck."""
    b = "clavicle_l"
    c = k.head("upperarm_l")
    M = Frame((c.x - 0.022, c.y, c.z + 0.096), Z, X, FRONT)
    k.add(cyl(M, 0.0, 0.012, 0.017, 18, bevel=0.002), b, "taupe")
    k.add(cyl(M, 0.010, 0.026, 0.0085, 12), b, "graphite")
    k.add(box(M, (0.040, 0.0, 0.004), (0.0155, 0.0165, 0.034), ch=0.004, bevel=0.0018), b, "dark")
    k.add(box(M, (0.0565, 0.0, 0.000), (0.0022, 0.0125, 0.026), bevel=0.001), b, "gunmetal", lod1=False)
    E = Frame(M.p(0.040, 0.0, 0.036), FRONT, X, Z)
    k.add(tube(E, 0.0, 0.012, 0.0140, 0.0098, 20), b, "gunmetal")
    k.add(cyl(E, 0.0, 0.0075, 0.0100, 16), b, "lens")
    k.add(cyl(E, 0.0, 0.0090, 0.0048, 12), b, "visor", lod1=False)
    k.add(box(M, (0.040, 0.0168, -0.006), (0.0045, 0.001, 0.012)), b, "orange", lod1=False)


def aerials(k):
    """Two antennas and a folded dish behind the shoulders, clear of the mount for the pack and below the bar's top."""
    b = "spine_03"
    for sx, top in ((1, 1.690), (-1, 1.620)):
        k.add(cyl(Frame(fwd(sx * 0.098, -0.046, 1.395), Z, X, Y), 0.0, 0.046, 0.0125, 16, bevel=0.002), b, "gunmetal", mirror=False)
        k.add(rod(fwd(sx * 0.098, -0.046, 1.435), fwd(sx * 0.103, -0.054, 1.500), 0.0052, 10), b, "graphite", mirror=False)
        k.add(rod(fwd(sx * 0.103, -0.054, 1.495), fwd(sx * 0.110, -0.068, top), 0.0026, 8), b, "steel", mirror=False)
        k.add(rod(fwd(sx * 0.1095, -0.067, top - 0.012), fwd(sx * 0.110, -0.068, top + 0.002), 0.0046, 8), b, "orange", mirror=False)
    # The belly's two lights.
    k.add_sym(tube(Frame(fwd(0.036, 0.086, 1.124), FRONT, X, Z), -0.012, 0.004, 0.0125, 0.0085, 20), "spine_02", "gunmetal")
    k.add_sym(cyl(Frame(fwd(0.036, 0.086, 1.124), FRONT, X, Z), -0.012, 0.0015, 0.0088, 16), "spine_02", "lens")


def limbs(k):
    """On the dark limbs: a teal light in the hip joint and orange tags (drawn on Rain's leg lengths, as A1's legs)."""
    b = "thigh_l"
    T = k.bone_frame(b)
    H = Frame(T.p(0.018, -0.022, 0.0), T.a[2], T.a[0], T.a[1])
    k.add(cyl(H, 0.030, 0.076, 0.036, 26, bevel=0.003), b, "gunmetal")
    k.add(tube(H, 0.074, 0.082, 0.033, 0.0235, 26), b, "dark")
    k.add(cyl(H, 0.074, 0.0785, 0.0235, 22), b, "lens")
    k.add(cyl(H, 0.076, 0.0810, 0.0100, 16, bevel=0.0012), b, "graphite", lod1=False)
    k.add(box(T, (0.300, 0.0575, 0.004), (0.013, 0.0022, 0.009), bevel=0.0008), b, "orange", lod1=False)
