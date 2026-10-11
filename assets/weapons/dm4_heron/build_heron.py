"""DM-4 "HERON" - semi-auto designated marksman rifle (design/systems/ROUND5_GUNS.md). Re-runnable from scratch.

Run:
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P build_heron.py -- [--no-export] [--render]
Outputs (this folder): heron.blend, heron_base.glb/.fbx, heron_base_lod1.glb, HERON_mag_10/_20.glb/.fbx,
HERON_stock_std/_cheek.glb/.fbx, sockets.json, tri_counts.json, textures/; game copies in
game/assets/models/weapons/heron/.

Design (original): a slim graphite upper and lower, a long hollow free-float handguard with staggered angular
lightening cuts and a full-length top rail (room for the 4x and the thermal), a fluted gunmetal barrel with a plain
crown (muzzle devices are attachments), a side charging handle on the shooter's right, a bolt carrier seen in the
ejection port, and a chassis hinge block for its own stocks (std = fixed sand marksman stock, cheek = graphite
skeleton with a raised sand cheek comb). The Warden's sand furniture marks the marksman family.
Axes: muzzle -Y, Z up, origin = pistol-grip hand position, bore z 0.052. Shooter's RIGHT = -X.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5lib as R  # noqa: E402
from r5lib import L, bc, bpy  # noqa: E402

PREFIX = "HERON"
OUT = HERE
TEXOUT = os.path.join(OUT, "textures")
BZ = 0.052
UP_TOP, UP_HW = 0.082, 0.0185
HG = (-0.545, -0.170)
HG_HW, HG_BOT = 0.0180, 0.026          # revision 2: a long, slim octagonal handguard
RAIL_FRONT = -0.330                    # the top rail stops here: the slim front of the handguard stays bare
STOCK_SOCKET = (0.0, 0.064, BZ)
MAG_Y, MAG_Z = -0.152, 0.012
MUZZLE_Y = -0.775                      # revision 2: a longer barrel
CH_STROKE = 0.060
BOLT_TRAVEL = 0.075

bc.reset_scene()
COL = {k: bc.collection(k) for k in ("HERON_Base", "HERON_mag_10", "HERON_mag_20", "HERON_stock_std",
                                      "HERON_stock_cheek")}
BASE = COL["HERON_Base"]
M = R.Mats(PREFIX, TEXOUT)


def log(*a):
    print("[heron]", *a, flush=True)


# ================================================================================================= base
def build_upper():
    side = [(-0.172, 0.034), (0.040, 0.034), (0.046, 0.040), (0.046, 0.072), (0.038, UP_TOP), (-0.172, UP_TOP)]
    up = R.two_view("HERON_Upper", side, R.crect(UP_HW, 0.0, 0.2, c_top=0.0050, c_bot=0.0015), M("slate"),
                    BASE)
    cuts = []
    port = L.round_poly([(-0.092, 0.041), (-0.030, 0.041), (-0.030, 0.064), (-0.092, 0.064)], 0.003, 2)
    cuts.append(R.P("_port", port, -0.04, -0.004, M("dark")))
    slot = L.stadium_pts(0.072, 0.0080, segs=6, cx=-0.124, cy=0.0715)
    cuts.append(R.P("_chs", slot, -0.04, -(UP_HW - 0.004), M("dark")))
    pan = [(-0.160, 0.042), (-0.060, 0.042), (-0.050, 0.052), (-0.050, 0.072), (-0.150, 0.072), (-0.160, 0.062)]
    cuts.append(R.P("_pan", pan, UP_HW - 0.0008, 0.04, M("slate")))
    L.boolean(up, cuts)
    defl = R.P("_defl", [(-0.028, 0.058), (-0.012, 0.058), (-0.008, 0.074), (-0.026, 0.074)], -(UP_HW + 0.0035),
               -(UP_HW - 0.002), M("slate"))
    up = R.union([up, defl], "HERON_Upper")
    R.finish(up, bevel=0.0014, segs=1, angle=30, smooth_angle=32)
    return up


def build_lower():
    side = [(-0.168, 0.036), (0.036, 0.036), (0.036, 0.016), (0.020, -0.004), (-0.066, -0.004), (-0.070, -0.038),
            (-0.160, -0.038), (-0.164, -0.020), (-0.168, 0.010)]
    lo = R.two_view("HERON_Lower", side, R.crect(0.0178, -0.2, 0.2, c_bot=0.0035), M("charcoal"), BASE)
    cuts = [L.box("_well", -0.0130, 0.0130, -0.1528, -0.0872, -0.08, 0.040, mat=M("dark")),
            L.loft("_mouth", [(-0.0385, [(-0.0160, -0.1560), (0.0160, -0.1560), (0.0160, -0.0840),
                                         (-0.0160, -0.0840)]),
                              (-0.0330, [(-0.0130, -0.1528), (0.0130, -0.1528), (0.0130, -0.0872),
                                         (-0.0130, -0.0872)])], "Z", mat=M("dark")),
            L.box("_tslot", -0.0045, 0.0045, -0.052, -0.028, -0.010, 0.014, mat=M("dark"))]
    for sx in (1, -1):
        g = [(-0.150, -0.030), (-0.080, -0.030), (-0.080, -0.026), (-0.150, -0.026)]
        cuts.append(R.P("_mg", g, 0.0168 if sx > 0 else -0.03, 0.03 if sx > 0 else -0.0168, M("dark")))
    L.boolean(lo, cuts)
    R.finish(lo, bevel=0.0014, segs=1, angle=30, smooth_angle=32)
    return lo


def build_guard():
    side = [(-0.070, -0.004), (-0.062, -0.004), (-0.062, -0.022), (-0.022, -0.022), (-0.016, -0.010),
            (-0.014, -0.004), (-0.006, -0.004), (-0.008, -0.020), (-0.017, -0.031), (-0.066, -0.031),
            (-0.070, -0.026)]
    g = R.P("HERON_TriggerGuard", side, -0.0065, 0.0065, M("charcoal"), BASE)
    R.finish(g, bevel=0.0012, segs=1)
    return g


def build_grip():
    side = [(-0.023, 0.000), (-0.016, -0.030), (-0.019, -0.045), (-0.011, -0.059), (-0.004, -0.092),
            (-0.008, -0.104), (0.037, -0.109), (0.035, -0.097), (0.027, -0.051), (0.025, -0.012),
            (0.032, 0.000), (0.036, 0.010), (0.020, 0.012), (-0.011, 0.010)]
    g = R.two_view("HERON_Grip", side, R.crect(0.0145, -0.2, 0.2), M("charcoal"), BASE)
    pan = [(-0.004, -0.020), (0.020, -0.020), (0.022, -0.082), (0.004, -0.088), (-0.002, -0.060)]
    L.boolean(g, [R.P("_st", pan, 0.0137, 0.03, M("slate_stipple")),
                  R.P("_st", pan, -0.03, -0.0137, M("slate_stipple"))])
    R.finish(g, bevel=0.0035, segs=2, angle=28, smooth_angle=35)
    return g


def build_trigger():
    side = [(-0.0445, 0.006), (-0.0360, 0.006), (-0.0335, -0.006), (-0.0350, -0.017), (-0.0405, -0.021),
            (-0.0420, -0.013), (-0.0435, -0.004)]
    t = R.P("HERON_Trigger", side, -0.0028, 0.0028, M("orange"), BASE)
    R.finish(t, bevel=0.0006, segs=1)
    L.set_origin(t, (0.0, -0.040, 0.008))
    t["pull_deg"] = 10.0
    t["motion"] = "rotate about local X (glTF X) by pull_deg while FIRE is held (semi-auto: one shot per pull)"
    return t


def build_handguard():
    """Revision 2: a long, slim octagonal tube (36 mm wide, 56 mm tall) that tapers at its nose; the top rail stops
    at RAIL_FRONT so the front reads slim; two rows of long pill-shaped recesses per side."""
    y0, y1 = HG
    side = [(y0, HG_BOT + 0.010), (y0 + 0.012, HG_BOT), (y1, HG_BOT), (y1, UP_TOP), (y0 + 0.012, UP_TOP),
            (y0, UP_TOP - 0.008)]
    hg = R.two_view("HERON_Handguard", side, R.crect(HG_HW, 0.0, UP_TOP, c_top=0.0075, c_bot=0.0090),
                    M("slate"), BASE)
    cuts = []
    for row, (zc, off) in enumerate(((0.064, 0.0), (0.045, 0.030))):
        for k in range(4):
            yc = -0.452 + off + k * 0.064
            if yc + 0.025 > y1 - 0.016:
                continue
            pts = L.stadium_pts(0.050, 0.0070, segs=6, cx=yc, cy=zc)
            cuts.append(R.P("_slot", pts, HG_HW - 0.0040, 0.04, M("dark")))
            cuts.append(R.P("_slot", pts, -0.04, -(HG_HW - 0.0040), M("dark")))
    for yy in (y0 + 0.020, y0 + 0.026):        # nose band grooves
        for sx in (1, -1):
            cuts.append(L.box("_bg", min(sx * 0.04, sx * (HG_HW - 0.0008)), max(sx * 0.04, sx * (HG_HW - 0.0008)),
                              yy - 0.0007, yy + 0.0007, HG_BOT + 0.004, UP_TOP - 0.006, mat=M("dark")))
    L.boolean(hg, cuts)
    R.finish(hg, bevel=0.0012, segs=1, angle=30, smooth_angle=32)
    return hg


def build_barrel():
    b = R.cyl_y("HERON_Barrel", 0.0100, MUZZLE_Y + 0.0115, -0.174, cz=BZ, segs=24, mat=M("gunmetal"), col=BASE)
    crown = R.lathe("_crown", [(0, 0), (0.0100, 0), (0.0112, 0.0012), (0.0112, 0.0103), (0.0102, 0.0115),
                               (0, 0.0115)], MUZZLE_Y + 0.0115, -1, cz=BZ, steps=24, mat=M("gunmetal"))
    b = R.union([b, crown], "HERON_Barrel")
    cuts = [R.cyl_y("_bore", 0.0042, MUZZLE_Y - 0.01, MUZZLE_Y + 0.02, cz=BZ, segs=16, mat=M("dark"))]
    for k in range(6):
        f = L.box("_fl", -0.0016, 0.0016, MUZZLE_Y + 0.026, HG[0] - 0.010, BZ + 0.0089, BZ + 0.014,
                  mat=M("gunmetal"))
        L.rotate(f, "Y", k * 60.0, pivot=(0, 0, BZ))
        cuts.append(f)
    L.boolean(b, cuts)
    R.finish(b, bevel=0.0005, segs=1, angle=40, smooth_angle=40)
    return b


def build_rails():
    top, tc = R.rail("HERON_RailTop", RAIL_FRONT, 0.036, (0, 0, UP_TOP), "+Z", M("charcoal"), BASE)
    und, uc = R.rail("HERON_RailUnder", -0.472, -0.322, (0, 0, HG_BOT), "-Z", M("charcoal"), BASE)
    sr, sc = R.rail("HERON_RailSide_R", -0.522, -0.482, (-HG_HW, 0, BZ), "-X", M("charcoal"), BASE)
    sl, _ = R.rail("HERON_RailSide_L", -0.522, -0.482, (HG_HW, 0, BZ), "+X", M("charcoal"), BASE)
    return [top, und, sr, sl], tc, uc, sc


def build_hinge():
    blk = R.two_view("HERON_StockHinge", [(0.044, 0.034), (0.058, 0.034), (0.064, 0.040), (0.064, 0.068),
                                          (0.058, 0.074), (0.044, 0.074)],
                     R.crect(0.0170, 0.0, 0.2, c_top=0.004, c_bot=0.004), M("charcoal"), BASE)
    knu = R.cyl_z("_knuckle", 0.0055, 0.036, 0.072, cx=-0.0150, cy=0.0590, segs=12, mat=M("gunmetal"))
    blk = R.union([blk, knu], "HERON_StockHinge")
    R.finish(blk, bevel=0.0010, segs=1)
    return blk


def build_charging_handle():
    stem = L.box("_stem", -(UP_HW + 0.002), -(UP_HW - 0.0045), -0.130, -0.120, 0.0680, 0.0750, mat=M("gunmetal"))
    knob = R.two_view("_knob", [(-0.136, 0.0640), (-0.116, 0.0640), (-0.112, 0.0715), (-0.116, 0.0790),
                                (-0.136, 0.0790), (-0.139, 0.0715)],
                      [(-0.0345, 0.0645), (-UP_HW, 0.0645), (-UP_HW, 0.0785), (-0.0345, 0.0785)], M("orange"))
    ch = R.union([knob, stem], "HERON_ChargingHandle")
    for yy in (-0.132, -0.126, -0.120):
        L.boolean(ch, L.box("_gr", -0.040, -0.0325, yy - 0.0011, yy + 0.0011, 0.06, 0.085, mat=M("orange")))
    R.finish(ch, bevel=0.0008, segs=1)
    L.set_origin(ch, (-UP_HW, -0.125, 0.0715))
    ch["stroke_m"] = CH_STROKE
    ch["motion"] = "translate +Y (glTF -Z) by stroke_m to charge; non-reciprocating (stays forward while firing)"
    return ch


def build_bolt():
    b = L.box("HERON_Bolt", -0.0125, -0.002, -0.090, 0.020, 0.0420, 0.0630, mat=M("gunmetal"))
    L.boolean(b, [L.box("_ext", -0.020, -0.0110, -0.088, -0.080, 0.049, 0.056, mat=M("gunmetal")),
                  L.box("_grv", -0.020, -0.0115, -0.070, -0.036, 0.0515, 0.0535, mat=M("dark"))])
    R.finish(b, bevel=0.0006, segs=1)
    L.set_origin(b, (-0.0125, -0.035, 0.0525))
    b["travel_m"] = BOLT_TRAVEL
    b["motion"] = "translate +Y (glTF -Z) by travel_m: cycles on each shot, held open on an empty magazine"
    return b


def build_smalls():
    out = []
    sel = R.P("HERON_Selector", [(-0.010, 0.020), (0.004, 0.022), (0.004, 0.027), (-0.010, 0.025)], 0.0168,
              0.0200, M("charcoal"), BASE)
    hub = R.cyl_x("_hub", 0.0042, 0.0168, 0.0204, cy=0.002, cz=0.0235, segs=12, mat=M("charcoal"))
    sel = R.union([sel, hub], "HERON_Selector")
    R.finish(sel, bevel=0.0005, segs=1)
    out.append(sel)
    bcatch = R.P("HERON_BoltCatch", [(-0.080, 0.010), (-0.064, 0.010), (-0.064, 0.026), (-0.076, 0.028)],
                 0.0168, 0.0200, M("gunmetal"), BASE)
    R.finish(bcatch, bevel=0.0005, segs=1)
    out.append(bcatch)
    mr = R.cyl_x("HERON_MagRelease", 0.0042, -0.0200, -0.0170, cy=-0.078, cz=0.012, segs=12, mat=M("gunmetal"),
                 col=BASE)
    R.flat(mr)
    out.append(mr)
    pins = []
    for (yy, zz) in ((-0.030, 0.010), (0.024, 0.016), (-0.160, 0.020)):
        for sx in (1, -1):
            pins.append(R.cyl_x("_pin", 0.0024, sx * 0.0170, sx * 0.0186, cy=yy, cz=zz, segs=10, mat=M("gunmetal")))
    pn = L.join(pins, "HERON_Pins")
    R.flat(pn)
    out.append(pn)
    return out


# ================================================================================================= stocks
def stock_std(col):
    """Revision 2b: a straight-line SKELETON loop stock: two parallel beams (top level with the bore line, bottom 4 cm
    under it) joined at the hinge, a mid upright and a tall butt plate with a dropped toe; three open windows. A
    rectangular loop, unlike the Warden's triangle and cheek plate. Slate frame, orange spacer, rubber pad."""
    y0 = STOCK_SOCKET[1]
    z = BZ
    side = [(y0, z - 0.042), (y0, z + 0.018), (y0 + 0.250, z + 0.018), (y0 + 0.250, z - 0.108),
            (y0 + 0.226, z - 0.108), (y0 + 0.196, z - 0.042)]
    st = R.two_view("HERON_stock_std", side, R.crect(0.0130, -0.3, 0.3, c_top=0.0035, c_bot=0.0035), M("slate"), col)
    w1 = L.round_poly([(y0 + 0.024, z - 0.029), (y0 + 0.118, z - 0.029), (y0 + 0.118, z + 0.004),
                       (y0 + 0.024, z + 0.004)], 0.005, 3)
    w2 = L.round_poly([(y0 + 0.134, z - 0.029), (y0 + 0.232, z - 0.029), (y0 + 0.232, z + 0.004),
                       (y0 + 0.134, z + 0.004)], 0.005, 3)
    w3 = L.round_poly([(y0 + 0.212, z - 0.054), (y0 + 0.234, z - 0.054), (y0 + 0.234, z - 0.094)], 0.004, 3)
    cuts = [R.P("_w1", w1, -0.03, 0.03, M("slate")), R.P("_w2", w2, -0.03, 0.03, M("slate")),
            R.P("_w3", w3, -0.03, 0.03, M("slate")),
            R.cyl_x("_qd", 0.0046, -0.03, -0.0095, cy=y0 + 0.218, cz=z - 0.036, segs=14, mat=M("dark"))]
    L.boolean(st, cuts)
    R.finish(st, bevel=0.0018, segs=2, angle=30, smooth_angle=35)
    hk = R.two_view("HERON_stock_std_Hinge", [(y0, z - 0.044), (y0 + 0.014, z - 0.044), (y0 + 0.014, z + 0.019),
                                              (y0, z + 0.019)], R.crect(0.0168, -0.3, 0.3, c_top=0.003,
                                                                        c_bot=0.003), M("charcoal"), col)
    R.finish(hk, bevel=0.0010, segs=1)
    pad_c = R.two_view("HERON_stock_std_Cheek", [(y0 + 0.070, z + 0.017), (y0 + 0.206, z + 0.017),
                                                 (y0 + 0.206, z + 0.023), (y0 + 0.078, z + 0.023)],
                       R.crect(0.0118, -0.3, 0.3, c_top=0.003), M("rubber"), col)
    R.finish(pad_c, bevel=0.0012, segs=1)
    sp = R.two_view("HERON_stock_std_Spacer", [(y0 + 0.249, z - 0.110), (y0 + 0.256, z - 0.110),
                                               (y0 + 0.256, z + 0.019), (y0 + 0.249, z + 0.019)],
                    R.crect(0.0150, -0.3, 0.3), M("orange"), col)
    R.finish(sp, bevel=0.0007, segs=1)
    pad = R.two_view("HERON_stock_std_Pad", [(y0 + 0.255, z - 0.114), (y0 + 0.276, z - 0.116),
                                             (y0 + 0.278, z + 0.020), (y0 + 0.255, z + 0.024)],
                     R.crect(0.0165, -0.3, 0.3, c_top=0.004, c_bot=0.004), M("rubber"), col)
    for k in range(4):
        zz = z - 0.100 + k * 0.031
        L.boolean(pad, L.box("_pg", -0.03, 0.03, y0 + 0.272, y0 + 0.29, zz - 0.0012, zz + 0.0012, mat=M("rubber")))
    R.finish(pad, bevel=0.0022, segs=2, angle=30)
    return st, [hk, pad_c, sp, pad]


def stock_cheek(col):
    """Revision 2: a solid THUMBHOLE precision stock (slate) with a tall adjustable comb, distinct from the skeleton."""
    y0 = STOCK_SOCKET[1]
    z = BZ
    outer = [(y0, z - 0.020), (y0, z + 0.016), (y0 + 0.020, z + 0.019), (y0 + 0.246, z + 0.019),
             (y0 + 0.246, z - 0.110), (y0 + 0.180, z - 0.106), (y0 + 0.120, z - 0.084), (y0 + 0.088, z - 0.098),
             (y0 + 0.050, z - 0.092), (y0 + 0.040, z - 0.050), (y0 + 0.014, z - 0.026)]
    st = R.two_view("HERON_stock_cheek", outer, R.crect(0.0160, -0.3, 0.3, c_top=0.0045, c_bot=0.0045),
                    M("slate"), col)
    thumb = L.round_poly([(y0 + 0.058, z - 0.004), (y0 + 0.112, z - 0.004), (y0 + 0.112, z - 0.060),
                          (y0 + 0.070, z - 0.072), (y0 + 0.058, z - 0.050)], 0.010, 3)
    cuts = [R.P("_thumb", thumb, -0.03, 0.03, M("slate"))]
    for sx in (1, -1):
        cuts.append(R.P("_pan", L.round_poly([(y0 + 0.140, z + 0.004), (y0 + 0.226, z + 0.004),
                                               (y0 + 0.226, z - 0.090), (y0 + 0.180, z - 0.088),
                                               (y0 + 0.140, z - 0.060)], 0.006, 2),
                        min(sx * 0.0150, sx * 0.03), max(sx * 0.0150, sx * 0.03), M("charcoal")))
    L.boolean(st, cuts)
    R.finish(st, bevel=0.0022, segs=2, angle=30, smooth_angle=34)
    comb = R.two_view("HERON_stock_cheek_Comb", [(y0 + 0.060, z + 0.030), (y0 + 0.084, z + 0.046),
                                                 (y0 + 0.226, z + 0.048), (y0 + 0.236, z + 0.040),
                                                 (y0 + 0.236, z + 0.026), (y0 + 0.060, z + 0.026)],
                      R.crect(0.0140, -0.3, 0.3, c_top=0.0055, c_bot=0.002), M("charcoal"), col)
    R.finish(comb, bevel=0.0020, segs=2, angle=30)
    posts = []
    for yy in (y0 + 0.100, y0 + 0.200):
        posts.append(R.cyl_z("_post", 0.0042, z + 0.017, z + 0.028, cx=0.0, cy=yy, segs=12, mat=M("gunmetal")))
        posts.append(R.cyl_x("_knob", 0.0065, 0.0158, 0.0222, cy=yy, cz=z + 0.008, segs=12, mat=M("orange")))
    pst = L.join(posts, "HERON_stock_cheek_Posts")
    R.finish(pst, bevel=0.0005, segs=1, angle=40)
    pad = R.two_view("HERON_stock_cheek_Pad", [(y0 + 0.244, z - 0.112), (y0 + 0.268, z - 0.114),
                                               (y0 + 0.270, z + 0.020), (y0 + 0.244, z + 0.024)],
                     R.crect(0.0170, -0.3, 0.3, c_top=0.004, c_bot=0.004), M("rubber"), col)
    R.finish(pad, bevel=0.0022, segs=2, angle=30)
    return st, [comb, pst, pad]


# ================================================================================================= main
def main():
    root = L.empty("HERON_Root", (0, 0, 0), BASE, 0.05, "ARROWS")
    base = [build_upper(), build_lower(), build_guard(), build_grip(), build_trigger(), build_handguard(),
            build_barrel()]
    log("body")
    rails, tc, uc, sc = build_rails()
    base += rails
    base += [build_hinge(), build_charging_handle(), build_bolt()]
    base += build_smalls()
    for o in base:
        R.to_col(o, BASE)
        R.parent(o, root)
    sockets = {
        "HERON_SOCKET_Optic": (0.0, R.nearest(tc, -0.075), UP_TOP + R.RAIL_H),
        "HERON_SOCKET_Stock": STOCK_SOCKET,
        "HERON_SOCKET_Mag": (0.0, MAG_Y, MAG_Z),
        "HERON_SOCKET_Under": (0.0, R.nearest(uc, -0.392), HG_BOT - R.RAIL_H),
        "HERON_SOCKET_Side_R": (-(HG_HW + R.RAIL_H), sum(sc) / len(sc), BZ),
        "HERON_SOCKET_Side_L": (HG_HW + R.RAIL_H, sum(sc) / len(sc), BZ),
        "HERON_SOCKET_Muzzle": (0.0, MUZZLE_Y, BZ),
        "HERON_SOCKET_LeftHand": (0.0, R.nearest(uc, -0.392), HG_BOT - R.RAIL_H),
    }
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, BASE)
        R.parent(e, root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    parts = {}
    for key, cap, length, bend in (("mag_10", 10, 0.118, 0.0), ("mag_20", 20, 0.176, 0.55)):
        parts[key] = R.box_mag(PREFIX, key, M, COL[f"HERON_{key}"], MAG_Y, MAG_Z, 0.0640, 0.0248, length, cap,
                               cart=(0.0048, 0.057), body="slate", floor="orange", stagger=0.0045,
                               win_top=MAG_Z + 0.044, win_bot=0.016, bend=bend, rib_top=0.056, bend_from=0.064)
    for key, fn in (("stock_std", stock_std), ("stock_cheek", stock_cheek)):
        main_o, kids = fn(COL[f"HERON_{key}"])
        L.set_origin(main_o, STOCK_SOCKET)
        for k in kids:
            L.set_origin(k, STOCK_SOCKET)
            R.parent(k, main_o)
        parts[key] = main_o
    log("parts")
    degen = R.finalize(M.reps)
    log("degenerate faces before -> after:", degen)
    base_m = R.meshes(base)
    stats = {"base": R.tri_count(base_m)}
    for k, m in parts.items():
        stats[k] = R.tri_count(R.descendants(m))
    stats["default_total"] = stats["base"] + stats["mag_10"] + stats["stock_std"]
    per = {o.name: R.tri_count([o]) for o in base_m}
    bad = R.mesh_report(base_m + [o for m in parts.values() for o in R.descendants(m)])
    log("TRIS", stats, "issues:", bad or "none")
    mn, mx = bc.world_bounds(base_m + R.descendants(parts["mag_10"]) + R.descendants(parts["stock_std"]))
    log("BOUNDS", tuple(round(v, 4) for v in mn), tuple(round(v, 4) for v in mx))
    if R.FLAG.get("--render"):
        import r5render as RR
        RR.studio(24)
        rd = os.path.join(OUT, "_work", "iter")
        objs = base_m + R.meshes(R.descendants(parts["mag_10"]) + R.descendants(parts["stock_std"]))
        for v in ("right", "left", "three_quarter", "fr_right"):
            RR.shoot(objs, os.path.join(rd, f"heron_{v}.png"), v, res=(1400, 700))
        objs = base_m + R.meshes(R.descendants(parts["mag_20"]) + R.descendants(parts["stock_cheek"]))
        RR.shoot(objs, os.path.join(rd, "heron_alt_right.png"), "right", res=(1400, 700))
    if R.FLAG.get("--no-export"):
        return
    allb = [root] + base + socks
    R.export_set(os.path.join(OUT, "heron_base"), allb)
    R.copy_to_game(os.path.join(OUT, "heron_base.glb"), "heron")
    for key, m in parts.items():
        R.copy_to_game(R.export_part(os.path.join(OUT, f"HERON_{key}"), m), "heron")
    for cname in ("HERON_mag_20", "HERON_stock_cheek"):
        bpy.context.view_layer.layer_collection.children[cname].hide_viewport = True
    R.save_blend(os.path.join(OUT, "heron.blend"), TEXOUT)
    kept = R.make_lod1(base, ratio=0.45, keep=("HERON_Trigger", "HERON_ChargingHandle", "HERON_Bolt"))
    stats["base_lod1"] = R.tri_count(kept)
    R.export_set(os.path.join(OUT, "heron_base_lod1"), [root] + kept + socks, fbx=False)
    R.copy_to_game(os.path.join(OUT, "heron_base_lod1.glb"), "heron")
    with open(os.path.join(OUT, "tri_counts.json"), "w") as f:
        json.dump({"groups": stats, "objects": per}, f, indent=2)
    log("TRIS final", stats)
    if bad:
        raise SystemExit(1)


main()
