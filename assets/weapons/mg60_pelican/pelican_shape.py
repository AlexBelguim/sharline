"""MG-60 "PELICAN", the winch docker's belt-fed machine gun: the shape. build_pelican.py runs this file and bakes it.

An original design after the approved painting (art/briefs/harbour_boss/dockers.jpg, the docker on the right): a boxy
charcoal receiver under a stamped feed cover, a round-holed heat shield over a finned barrel, a tall front sight, a
folded bipod, a carry handle, a skeleton stock, and a big ribbed olive ammo box hanging under it like a pelican's pouch.
It is the docker's gun only: no player stats, loot or icon.

Axes: muzzle -Y, Z up, origin = pistol-grip hand position. Shooter's RIGHT = -X (the belt), LEFT = +X (ejection).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5lib as R  # noqa: E402
import r5rework as W  # noqa: E402
from r5lib import L, bc, bpy  # noqa: E402

OUT = HERE
GAME_SUB = "pelican"
BZ = 0.078                                 # bore
FRONT, REAR, HW, TOP = -0.250, 0.080, 0.027, 0.098
MUZZLE_Y = -0.835
SHIELD = (-0.560, -0.265)
HG = (-0.480, -0.262)                      # handguard
STOCK_SOCKET = (0.0, REAR, 0.056)
MAG_SOCKET = (0.0, -0.160, -0.014)
FEED = (-0.206, -0.124)                    # the feed opening
LID_TOP = 0.126
TRIGGER_PULL = 12.0
# the belt's round centres (x, z), from the feed tray down into the box
BELT = [(-0.0120, 0.0925), (-0.0247, 0.0925), (-0.0374, 0.0918), (-0.0492, 0.0872), (-0.0578, 0.0778),
        (-0.0618, 0.0657), (-0.0625, 0.0530), (-0.0618, 0.0403), (-0.0596, 0.0278), (-0.0560, 0.0156),
        (-0.0518, 0.0036), (-0.0482, -0.0086), (-0.0460, -0.0211)]

FLAT = {"charcoal": ("Charcoal", (0.040, 0.043, 0.052)), "steel": ("Gunmetal", (0.12, 0.125, 0.13)),
        "dark": ("Dark", (0.018, 0.019, 0.024)), "olive": ("Olive", (0.098, 0.108, 0.060)),
        "yellow": ("Yellow", (0.62, 0.40, 0.04)), "rubber": ("Rubber", (0.028, 0.030, 0.034)),
        "stipple": ("DarkStipple", (0.034, 0.036, 0.042)), "brass": ("Brass", (0.55, 0.38, 0.10))}


class Mats:
    def __init__(self):
        self.m, self.reps = {}, {}

    def __call__(self, key):
        if key not in self.m:
            surf, col = FLAT[key]
            self.m[key] = L.gl_material(f"M_PELICAN_{surf}", col, rough=0.5, metal=0.2)
        return self.m[key]


bc.reset_scene()
COL = {k: bc.collection(k) for k in ("PELICAN_Base", "PELICAN_box_200", "PELICAN_stock_std")}
BASE = COL["PELICAN_Base"]
M = Mats()


def xs(sx, inner, outer=0.09):
    return (inner, outer) if sx > 0 else (-outer, -inner)


def rect(y0, y1, z0, z1, r=0.003):
    return L.round_poly([(y0, z0), (y1, z0), (y1, z1), (y0, z1)], r, 2)


def screws(face, spots, r=0.0032, h=0.0017, mat="steel", sides=(1, -1)):
    return [W.screw(M(mat), face, y, z, sx, r, h) for sx in sides for y, z in spots]


# ================================================================================================= base
def receiver():
    side = [(FRONT, 0.004), (FRONT, TOP), (0.066, TOP), (REAR, 0.086), (REAR, 0.018), (0.058, 0.000), (-0.224, 0.000)]
    rc = R.two_view("PELICAN_Receiver", side, R.crect(HW, -0.1, TOP, c_top=0.002, c_bot=0.004), M("charcoal"), BASE)
    cuts = [R.P("_feed", rect(FEED[0], FEED[1], 0.0848, 0.12, 0.001), -0.09, 0.012, M("dark")),
            R.P("_eject", rect(-0.226, -0.152, 0.046, 0.078), *xs(1, 0.006), M("dark")),
            R.P("_slot", rect(-0.092, 0.046, 0.0635, 0.0715, 0.0035), *xs(-1, HW - 0.007), M("dark")),
            L.box("_tslot", -0.0050, 0.0050, -0.056, -0.030, -0.03, 0.014, mat=M("dark"))]
    for sx in (1, -1):                      # a long pressed channel low on each side, as on a stamped receiver
        cuts.append(R.P("_press", rect(-0.110, 0.052, 0.0085, 0.0135, 0.0024), *xs(sx, HW - 0.0016), M("charcoal")))
    L.boolean(rc, cuts)
    R.finish(rc, bevel=0.0016, segs=1, angle=30, smooth_angle=32)
    ex = screws(HW, [(-0.236, 0.016), (-0.236, 0.088), (0.060, 0.080), (0.060, 0.026)], 0.0036, 0.0019)
    ex += screws(HW, [(-0.120, 0.022), (-0.034, 0.022)], 0.0026, 0.0014)
    ex.append(W.plate(M("steel"), [(-0.150, 0.040), (-0.140, 0.046), (-0.140, 0.078), (-0.150, 0.084)], HW, HW + 0.010, 1))
    W.add(rc, ex)
    # the trunnion the barrel locks into
    tr = R.S("PELICAN_Trunnion", R.crect(HW + 0.0020, 0.040, 0.107, c_top=0.010, c_bot=0.006), -0.272, FRONT + 0.004,
             M("steel"), BASE)
    R.finish(tr, bevel=0.0007, segs=1)
    W.add(tr, screws(HW + 0.0020, [(-0.260, 0.052), (-0.260, 0.090)], 0.0030, 0.0016))
    bolt = L.box("PELICAN_Bolt", 0.004, 0.0155, -0.224, -0.154, 0.047, 0.077, mat=M("steel"))
    L.boolean(bolt, L.box("_g", 0.014, 0.03, -0.215, -0.165, 0.060, 0.0635, mat=M("dark")))
    R.finish(bolt, bevel=0.0006, segs=1)
    br = L.box("PELICAN_BoxBracket", -0.021, 0.021, -0.206, -0.114, -0.0155, 0.004, mat=M("steel"))
    L.boolean(br, [R.P("_b", rect(-0.194, -0.126, -0.010, -0.0025, 0.002), -0.05, 0.05, M("dark"))])
    R.finish(br, bevel=0.0010, segs=1)
    return [rc, tr, bolt, br]


def feed_cover():
    """The stamped lid over the feed, its hinge at the front and a yellow latch at the back."""
    side = [(-0.244, TOP - 0.001), (-0.244, 0.108), (-0.226, LID_TOP), (-0.006, LID_TOP), (0.012, 0.116), (0.044, 0.113),
            (0.050, TOP - 0.001)]
    lid = R.two_view("PELICAN_FeedCover", side, R.crect(0.0300, TOP - 0.01, LID_TOP, c_top=0.0085), M("charcoal"), BASE)
    cuts = [R.P("_feed", rect(FEED[0], FEED[1], 0.05, 0.1062, 0.001), -0.09, 0.012, M("dark"))]
    for sx in (1, -1):
        for y in (-0.100, -0.076, -0.052, -0.028):
            cuts.append(R.P("_rib", rect(y - 0.0042, y + 0.0042, 0.1035, 0.1145, 0.003), *xs(sx, 0.0284), M("charcoal")))
    L.boolean(lid, cuts)
    R.finish(lid, bevel=0.0014, segs=1, angle=28, smooth_angle=32)
    hinge = R.cyl_x("_hinge", 0.0058, -0.0315, 0.0315, cy=-0.243, cz=0.1030, segs=16, mat=M("steel"))
    R.flat(hinge)
    W.add(lid, [hinge] + screws(0.0300, [(-0.218, 0.1040), (0.036, 0.1040)], 0.0028, 0.0015))
    latch = R.P("PELICAN_CoverLatch", [(0.030, 0.108), (0.030, 0.1185), (0.044, 0.1185), (0.058, 0.108), (0.058, 0.099)],
                -0.0120, 0.0120, M("yellow"), BASE)
    L.boolean(latch, [L.box("_g", -0.02, 0.02, 0.034 + k * 0.004, 0.0355 + k * 0.004, 0.1172, 0.13, mat=M("dark"))
                      for k in range(3)])
    R.finish(latch, bevel=0.0008, segs=1)
    # the tray the belt runs in over, with a guide on each side
    tray = L.box("_tray", -0.0445, -0.020, FEED[0] - 0.004, FEED[1] + 0.004, 0.0800, 0.0848, mat=M("steel"))
    ends = [L.box("_end", -0.0430, -0.020, y, y + 0.004, 0.0800, 0.0990, mat=M("steel"))
            for y in (FEED[0] - 0.004, FEED[1])]
    tray = R.union([tray] + ends, "PELICAN_FeedTray")
    R.finish(tray, bevel=0.0008, segs=1)
    roof = R.P("PELICAN_FeedRoof", rect(FEED[0] - 0.004, FEED[1] + 0.004, 0.1035, 0.1085, 0.001), -0.0400, -0.024,
               M("steel"), BASE)
    R.finish(roof, bevel=0.0010, segs=1)
    rail, cs = R.rail("PELICAN_RailTop", -0.196, -0.024, (0, 0, LID_TOP), "+Z", M("charcoal"), BASE)
    rs = R.P("PELICAN_RearSight", [(-0.016, LID_TOP - 0.004), (-0.016, LID_TOP + 0.004), (-0.009, 0.150), (0.000, 0.150),
                                   (0.004, LID_TOP - 0.004)], -0.0135, 0.0135, M("steel"), BASE)
    L.boolean(rs, [L.box("_n", -0.0020, 0.0020, -0.03, 0.02, 0.1430, 0.16, mat=M("dark")),
                   L.box("_w", -0.0085, 0.0085, -0.03, 0.02, 0.1475, 0.16, mat=M("dark"))])
    R.finish(rs, bevel=0.0006, segs=1)
    return [lid, latch, tray, roof, rail, rs], cs


def barrel():
    prof = [(0, 0), (0.0170, 0), (0.0170, 0.045), (0.0130, 0.060), (0.0130, 0.300), (0.0118, 0.310), (0.0118, 0.530),
            (0, 0.530)]
    b = R.lathe("PELICAN_Barrel", prof, FRONT, -1, cz=BZ, steps=24, mat=M("steel"), col=BASE)
    R.finish(b, bevel=0.0005, segs=1, angle=40, smooth_angle=40)
    W.add(b, W.fins(M("steel"), -0.545, -0.285, 0.0186, BZ, 0.0098, 0.0034))
    fh = R.lathe("PELICAN_FlashHider", [(0, 0), (0.0142, 0), (0.0142, 0.012), (0.0128, 0.015), (0.0128, 0.022),
                                        (0.0150, 0.026), (0.0165, 0.080), (0.0155, 0.082), (0, 0.082)], -0.753, -1, cz=BZ,
                 steps=24, mat=M("steel"), col=BASE)
    cuts = [R.cyl_y("_bore", 0.0088, -0.86, -0.784, cz=BZ, segs=20, mat=M("dark"))]
    for k in range(5):
        s = L.box("_s", -0.0026, 0.0026, -0.826, -0.786, BZ + 0.004, BZ + 0.03, mat=M("dark"))
        L.rotate(s, "Y", k * 72, (0, 0, BZ))
        cuts.append(s)
    L.boolean(fh, cuts)
    R.finish(fh, bevel=0.0006, segs=1, angle=35, smooth_angle=38)
    # the heat shield: a sleeve open underneath, five rows of round holes
    sh = R.ring_y("PELICAN_HeatShield", 0.0245, 0.0222, *SHIELD, cz=BZ, segs=32, mat=M("charcoal"), col=BASE)
    cuts = [L.box("_open", -0.03, 0.03, SHIELD[0] - 0.01, SHIELD[1] + 0.01, BZ - 0.04, BZ - 0.013, mat=M("dark"))]
    for row, a in enumerate((-76, -38, 0, 38, 76)):
        for k in range(11):
            y = -0.284 - k * 0.0250 - (0.0125 if row % 2 else 0.0)
            if y < SHIELD[0] + 0.012:
                continue
            c = R.cyl_z("_h", 0.0066, BZ + 0.016, BZ + 0.034, cy=y, segs=12, mat=M("dark"))
            L.rotate(c, "Y", a, (0, 0, BZ))
            cuts.append(c)
    L.boolean(sh, cuts)
    R.finish(sh, bevel=0, smooth_angle=30)
    band = R.lathe("PELICAN_ShieldBand", [(0, 0), (0.0258, 0), (0.0266, 0.001), (0.0266, 0.012), (0.0240, 0.016),
                                          (0, 0.016)], SHIELD[0] + 0.003, -1, cz=BZ, steps=28, mat=M("steel"), col=BASE)
    R.finish(band, bevel=0, smooth_angle=35)
    gas = R.cyl_y("PELICAN_GasTube", 0.0100, -0.645, -0.470, cz=0.0430, segs=20, mat=M("steel"), col=BASE)
    R.finish(gas, bevel=0.0008, segs=1, angle=40, smooth_angle=40)
    gb = R.two_view("PELICAN_GasBlock", [(-0.648, 0.030), (-0.655, 0.040), (-0.650, 0.096), (-0.612, 0.096),
                                         (-0.604, 0.084), (-0.604, 0.030)],
                    R.crect(0.0165, 0.0, 0.096, c_top=0.007), M("charcoal"), BASE)
    R.finish(gb, bevel=0.0014, segs=1)
    plug = R.lathe("_plug", [(0, 0), (0.0088, 0), (0.0088, 0.008), (0.0070, 0.011), (0, 0.011)], -0.650, -1, cz=0.0430,
                   steps=8, mat=M("yellow"))
    R.flat(plug)
    W.add(gb, [plug] + screws(0.0165, [(-0.626, 0.060), (-0.626, 0.036)], 0.0028, 0.0015))
    return [b, fh, sh, band, gas, gb]


def front_sight():
    y = -0.700
    base = R.lathe("PELICAN_FrontSight", [(0, 0), (0.0178, 0), (0.0178, 0.032), (0, 0.032)], y + 0.016, -1, cz=BZ, steps=20,
                   mat=M("charcoal"), col=BASE)
    web = R.P("_web", [(y - 0.014, BZ), (y - 0.008, 0.132), (y + 0.006, 0.132), (y + 0.030, BZ + 0.012), (y + 0.014, BZ)],
              -0.0048, 0.0048, M("charcoal"))
    ears = R.P("_ears", [(y - 0.010, 0.126), (y - 0.008, 0.153), (y + 0.004, 0.153), (y + 0.010, 0.126)], -0.0125, 0.0125,
               M("charcoal"))
    L.boolean(ears, L.box("_gap", -0.0088, 0.0088, y - 0.03, y + 0.03, 0.1315, 0.17, mat=M("charcoal")))
    base = R.union([base, web, ears], "PELICAN_FrontSight")
    L.boolean(base, R.P("_hole", [(y - 0.006, 0.106), (y - 0.003, 0.122), (y + 0.004, 0.122), (y + 0.013, 0.106)], -0.03,
                        0.03, M("dark")))
    R.finish(base, bevel=0.0009, segs=1, angle=32)
    post = R.cyl_z("_post", 0.0014, 0.128, 0.1465, cy=y - 0.002, segs=10, mat=M("yellow"))
    R.flat(post)
    return W.add(base, [post])


def bipod():
    """Folded forward under the barrel."""
    yoke = R.P("PELICAN_BipodYoke", rect(-0.604, -0.574, 0.022, 0.056, 0.004), -0.0225, 0.0225, M("steel"), BASE)
    R.finish(yoke, bevel=0.0012, segs=1)
    W.add(yoke, screws(0.0225, [(-0.589, 0.036)], 0.0046, 0.0024))
    out = [yoke]
    for sx, n in ((1, "L"), (-1, "R")):
        leg = R.P(f"PELICAN_BipodLeg_{n}", rect(-0.735, -0.578, 0.0225, 0.0365, 0.004), *xs(sx, 0.0205, 0.0290), M("charcoal"),
                  BASE)
        L.boolean(leg, [R.P("_l", rect(y - 0.012, y + 0.012, 0.0265, 0.0325, 0.0028), -0.05, 0.05, M("dark"))
                        for y in (-0.632, -0.666, -0.700)])
        R.finish(leg, bevel=0.0010, segs=1)
        shin = R.cyl_y("_shin", 0.0044, -0.790, -0.730, cx=sx * 0.0247, cz=0.0295, segs=14, mat=M("steel"))
        foot = R.P("_foot", [(-0.808, 0.020), (-0.808, 0.036), (-0.786, 0.039), (-0.780, 0.024), (-0.790, 0.018)],
                   *xs(sx, 0.0175, 0.0320), M("rubber"))
        R.flat(shin)
        R.finish(foot, bevel=0.0012, segs=1)
        out.append(W.add(leg, [shin, foot]))
    return out


def handguard():
    side = [(HG[0], 0.018), (HG[0], 0.066), (HG[1], 0.066), (HG[1], 0.010), (HG[0] + 0.022, 0.010)]
    hg = R.two_view("PELICAN_Handguard", side, R.crect(0.0300, 0.010, 0.066, c_top=0.004, c_bot=0.009), M("charcoal"), BASE)
    cuts = [R.cyl_y("_ch", 0.0252, HG[0] - 0.01, HG[1] + 0.01, cz=BZ, segs=28, mat=M("dark"))]
    for sx in (1, -1):
        for k in range(6):
            y = -0.452 + k * 0.032
            cuts.append(R.P("_grip", [(y, 0.024), (y + 0.012, 0.024), (y + 0.020, 0.052), (y + 0.008, 0.052)],
                            *xs(sx, 0.0275), M("stipple")))
    L.boolean(hg, cuts)
    R.finish(hg, bevel=0.0018, segs=1, angle=30)
    W.add(hg, screws(0.0300, [(-0.270, 0.0585), (-0.470, 0.0585)], 0.0030, 0.0016))
    return hg


def carry_handle():
    clamp = R.S("PELICAN_CarryClamp", R.crect(0.0290, BZ + 0.002, BZ + 0.0300, c_top=0.012), -0.304, -0.280, M("steel"), BASE)
    R.finish(clamp, bevel=0.0012, segs=1)
    grip = R.lathe("_cgrip", [(0, 0), (0.0100, 0), (0.0118, 0.003), (0.0108, 0.030), (0.0118, 0.058), (0.0108, 0.086),
                              (0.0118, 0.110), (0.0095, 0.114), (0, 0.114)], -0.318, -1, cx=0.0300, cz=0.1580, steps=18,
                   mat=M("rubber"))
    R.flat(grip, 50)
    ex = W.hose(M("steel"), [(0.018, -0.292, 0.100), (0.026, -0.292, 0.124), (0.0300, -0.300, 0.148),
                             (0.0300, -0.322, 0.1580), (0.0300, -0.436, 0.1580)], 0.0052)
    return W.add(clamp, ex + [grip] + screws(0.0290, [(-0.292, 0.088)], 0.0032, 0.0018))


def grip():
    guard = R.P("PELICAN_TriggerGuard", [(-0.080, 0.001), (-0.068, 0.001), (-0.066, -0.026), (-0.022, -0.026), (-0.016, -0.012),
                                         (-0.014, 0.001), (-0.004, 0.001), (-0.006, -0.024), (-0.016, -0.036),
                                         (-0.072, -0.036), (-0.080, -0.028)], -0.0085, 0.0085, M("steel"), BASE)
    R.finish(guard, bevel=0.0013, segs=1)
    side = [(-0.026, 0.000), (-0.019, -0.030), (-0.023, -0.046), (-0.014, -0.062), (-0.006, -0.098), (-0.012, -0.114),
            (0.046, -0.120), (0.043, -0.104), (0.035, -0.054), (0.032, -0.012), (0.042, 0.004), (0.024, 0.012), (-0.012, 0.010)]
    g = R.two_view("PELICAN_Grip", side, R.crect(0.0190, -0.2, 0.2), M("charcoal"), BASE)
    pan = [(-0.004, -0.020), (0.026, -0.020), (0.029, -0.090), (0.003, -0.096), (-0.002, -0.062)]
    L.boolean(g, [R.P("_st", pan, *xs(sx, 0.0177), M("stipple")) for sx in (1, -1)])
    R.finish(g, bevel=0.0034, segs=2, angle=28, smooth_angle=35)
    t = R.P("PELICAN_Trigger", [(-0.0480, 0.004), (-0.0385, 0.004), (-0.0360, -0.008), (-0.0375, -0.021), (-0.0435, -0.026),
                                (-0.0452, -0.016), (-0.0468, -0.006)], -0.0035, 0.0035, M("yellow"), BASE)
    R.finish(t, bevel=0.0006, segs=1)
    L.set_origin(t, (0.0, -0.043, 0.006))
    t["pull_deg"] = TRIGGER_PULL
    sel = []
    for sx in (1, -1):
        sel.append(R.cyl_x("_hub", 0.0062, *xs(sx, HW - 0.002, HW + 0.0035), cy=0.018, cz=0.0300, segs=16, mat=M("steel")))
        sel.append(R.P("_lev", [(0.018, 0.0265), (0.018, 0.0335), (-0.008, 0.0325), (-0.010, 0.0275)],
                       *xs(sx, HW + 0.0010, HW + 0.0052), M("yellow")))
    sel = L.join(sel, "PELICAN_Selector")
    R.finish(sel, bevel=0.0005, segs=1)
    return [guard, g, t, sel]


def charging_handle():
    h = R.P("PELICAN_ChargingHandle", rect(-0.090, -0.070, 0.0642, 0.0708, 0.002), -0.0400, -0.0205, M("steel"), BASE)
    knob = R.cyl_x("_knob", 0.0075, -0.0585, -0.0390, cy=-0.080, cz=0.0675, segs=18, mat=M("steel"))
    h = R.union([h, knob], "PELICAN_ChargingHandle")
    R.finish(h, bevel=0.0010, segs=1, angle=35, smooth_angle=38)
    L.set_origin(h, (-HW, -0.080, 0.0675))
    h["travel_m"] = 0.110
    return h


# ================================================================================================= the box and its belt
def ammo_box(col):
    x0, x1, y0, y1, z0, z1 = -0.084, 0.022, -0.224, -0.096, -0.156, -0.016
    sec = L.round_poly([(x0, z0), (x1, z0), (x1, z1), (x0, z1)], 0.0, 4, radii=[0.016, 0.016, 0.004, 0.004])
    b = R.S("PELICAN_box_200", sec, y0, y1, M("olive"), col)
    cuts = [L.box("_mouth", -0.0560, -0.0330, -0.206, -0.122, -0.034, 0.0, mat=M("dark"))]
    for k in range(5):                      # pressed ribs on both sides, the front and the back
        y = y0 + 0.024 + k * 0.020
        for a, c in ((x1 - 0.0024, x1 + 0.02), (x0 - 0.02, x0 + 0.0024)):
            cuts.append(R.P("_rib", rect(y - 0.0055, y + 0.0055, -0.136, -0.076, 0.005), a, c, M("olive")))
    for k in range(4):
        x = x0 + 0.026 + k * 0.020
        for a, c in ((y0 - 0.02, y0 + 0.0024), (y1 - 0.0024, y1 + 0.02)):
            cuts.append(R.S("_rib", [(u, v) for u, v in rect(x - 0.0055, x + 0.0055, -0.136, -0.076, 0.005)], a, c, M("olive")))
    L.boolean(b, cuts)
    R.finish(b, bevel=0.0020, segs=2, angle=30, smooth_angle=34)
    lip = R.S("_lip", rect(x0 - 0.0022, x1 + 0.0022, -0.0335, -0.0215, 0.002), y0 - 0.0022, y1 + 0.0022, M("olive"))
    L.boolean(lip, L.box("_in", x0 + 0.009, x1 - 0.009, y0 + 0.009, y1 - 0.009, -0.05, 0.0, mat=M("olive")))
    R.finish(lip, bevel=0.0012, segs=1)
    ex = [lip]
    ex += [W.plate(M("steel"), rect(-0.171, -0.149, -0.062, -0.018, 0.002), x1 + 0.0022, x1 + 0.0050, 1),
           W.plate(M("yellow"), rect(-0.167, -0.153, -0.066, -0.050, 0.002), x1 + 0.0050, x1 + 0.0080, 1)]
    ex += [W.screw(M("steel"), x1 + 0.0050, -0.160, -0.027, 1, 0.0026, 0.0014)]
    # a webbing strap to carry it by, at the back
    ex += W.hose(M("rubber"), [(-0.030, y1 - 0.002, -0.044), (-0.026, y1 + 0.010, -0.050), (-0.010, y1 + 0.013, -0.052),
                               (0.006, y1 + 0.010, -0.050), (0.010, y1 - 0.002, -0.044)], 0.0032, M("steel"))
    W.add(b, ex)
    rounds, links = [], []
    for i, (x, z) in enumerate(BELT):
        c = R.cartridge("_c", 0.0060, 0.0710, M("brass"), M("steel"), steps=12, neck=0.66, tip_frac=0.40)
        R.flat(c, 40)
        L.move(c, (x, -0.1290, z))
        rounds.append(c)
        for y in (-0.1420, -0.1600):
            k = R.ring_y("_link", 0.0070, 0.0058, y - 0.0045, y + 0.0045, cx=x, cz=z, segs=12, mat=M("steel"))
            R.flat(k, 40)
            links.append(k)
        if i:
            px, pz = BELT[i - 1]
            d, a = math.hypot(x - px, z - pz), math.degrees(math.atan2(z - pz, x - px))
            j = L.box("_join", -d / 2, d / 2, -0.1555, -0.1465, -0.0011, 0.0011, mat=M("steel"))
            L.rotate(j, "Y", -a)
            L.move(j, ((x + px) / 2, 0, (z + pz) / 2))
            R.flat(j)
            links.append(j)
    belt = L.join(rounds + links, "PELICAN_box_200_Belt")
    R.to_col(belt, col)
    return b, [belt]


# ================================================================================================= stock
def stock(col):
    y0, z = STOCK_SOCKET[1], STOCK_SOCKET[2]
    side = L.round_poly([(y0, z - 0.040), (y0, z + 0.032), (y0 + 0.232, z + 0.028), (y0 + 0.236, z - 0.104),
                         (y0 + 0.206, z - 0.106), (y0 + 0.062, z - 0.052)], 0.0, 3,
                        radii=[0.003, 0.004, 0.004, 0.004, 0.012, 0.014])
    st = R.two_view("PELICAN_stock_std", side, R.crect(0.0185, z - 0.3, z + 0.032, c_top=0.007), M("charcoal"), col)
    hole = L.round_poly([(y0 + 0.052, z - 0.024), (y0 + 0.058, z - 0.002), (y0 + 0.206, z - 0.006), (y0 + 0.208, z - 0.078),
                         (y0 + 0.200, z - 0.080)], 0.0, 3, radii=[0.006, 0.006, 0.008, 0.008, 0.008])
    cuts = [R.P("_hole", hole, -0.09, 0.09, M("charcoal"))]
    cuts += [R.P("_cut", rect(y0 + 0.030 + k * 0.012, y0 + 0.036 + k * 0.012, z + 0.004, z + 0.017, 0.0025), -0.09, 0.09,
                 M("dark")) for k in range(3)]
    L.boolean(st, cuts)
    R.finish(st, bevel=0.0022, segs=2, angle=30, smooth_angle=34)
    W.add(st, screws(0.0185, [(y0 + 0.014, z + 0.014), (y0 + 0.014, z - 0.022), (y0 + 0.219, z + 0.012), (y0 + 0.219, z - 0.088)],
                     0.0032, 0.0017))
    cheek = R.two_view("PELICAN_stock_std_Cheek", rect(y0 + 0.074, y0 + 0.206, z + 0.004, z + 0.040, 0.007),
                       R.crect(0.0220, z + 0.004, z + 0.040, c_top=0.009, c_bot=0.004), M("olive"), col)
    R.finish(cheek, bevel=0.0024, segs=2)
    W.add(cheek, screws(0.0220, [(y0 + 0.088, z + 0.015), (y0 + 0.192, z + 0.015)], 0.0030, 0.0016))
    sp = R.P("PELICAN_stock_std_Spacer", rect(y0 + 0.231, y0 + 0.240, z - 0.108, z + 0.032, 0.002), -0.0205, 0.0205, M("yellow"),
             col)
    R.finish(sp, bevel=0.0010, segs=1)
    pad = R.two_view("PELICAN_stock_std_ButtPad", L.round_poly([(y0 + 0.239, z - 0.112), (y0 + 0.262, z - 0.114),
                                                                (y0 + 0.266, z + 0.030), (y0 + 0.239, z + 0.036)], 0.0, 3,
                                                               radii=[0.004, 0.010, 0.010, 0.004]),
                     R.crect(0.0225, -0.4, 0.4), M("rubber"), col)
    L.boolean(pad, [L.box("_g", -0.05, 0.05, y0 + 0.248, y0 + 0.29, z - 0.092 + k * 0.024, z - 0.0885 + k * 0.024, mat=M("dark"))
                    for k in range(5)])
    R.finish(pad, bevel=0.0024, segs=2, angle=30)
    return st, [cheek, sp, pad]


# ================================================================================================= main
def main():
    root = L.empty("PELICAN_Root", (0, 0, 0), BASE, 0.05, "ARROWS")
    base = receiver()
    lid, cs = feed_cover()
    base += lid + barrel() + [front_sight()] + bipod() + [handguard(), carry_handle()] + grip() + [charging_handle()]
    for o in base:
        R.to_col(o, BASE)
        R.parent(o, root)
    sockets = {"PELICAN_SOCKET_Optic": (0.0, R.nearest(cs, -0.080), LID_TOP + R.RAIL_H), "PELICAN_SOCKET_Stock": STOCK_SOCKET,
               "PELICAN_SOCKET_Mag": MAG_SOCKET, "PELICAN_SOCKET_Muzzle": (0.0, MUZZLE_Y, BZ),
               "PELICAN_SOCKET_LeftHand": (0.0, -0.298, 0.010)}
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, BASE)
        R.parent(e, root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    parts = {}
    for key, build, at in (("box_200", ammo_box, MAG_SOCKET), ("stock_std", stock, STOCK_SOCKET)):
        ob, kids = build(COL[f"PELICAN_{key}"])
        L.set_origin(ob, at)
        for k in kids:
            L.set_origin(k, at)
            R.parent(k, ob)
        parts[key] = ob
    R.finalize(M.reps)
    bad = R.mesh_report(R.meshes(base) + [o for m in parts.values() for o in R.descendants(m)])
    print("[pelican] issues:", bad or "none", flush=True)
    R.export_set(os.path.join(OUT, "pelican_base"), [root] + base + socks)
    R.copy_to_game(os.path.join(OUT, "pelican_base.glb"), GAME_SUB)
    for key, m in parts.items():
        R.copy_to_game(R.export_part(os.path.join(OUT, f"PELICAN_{key}"), m), GAME_SUB)
    R.save_blend(os.path.join(OUT, "pelican.blend"), OUT)


main()
