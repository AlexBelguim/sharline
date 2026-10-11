"""Kitchen units for the furniture sets: one modular system, three styles.

Grid (the Showhome v3 fitted-kitchen grid, assets/maps/showhome_v3/kitchens.json, so a set swaps into its slots 1:1):
floor units are 0.60 deep with their back face at y = +0.30 (the pivot is the slot point, half the depth from the
wall), carcass front at y = -0.30, door fronts at y = -0.32, a 0.65 deep worktop to y = -0.35, its top at Z = 0.91; the
plinth is 0.08 high, recessed 50 mm. Widths are multiples of 0.3 m: 0.3 (narrow), 0.6 (1-door, drawers, hob, single
sink, dishwasher, tall, fridge), 0.9 (2-door, double sink), 0.9 x 0.9 (L corner). Wall units are 0.72 high and 0.34
deep with their back face at y = 0; hung at 1.45 m (0.54 m above the worktop) their tops meet the 2.17 m tall unit.

Every door and drawer is a real part: OPEN_DOOR_n on its true hinge (left / right edge, or the bottom edge for an oven
door) exported ajar 10-15 deg, OPEN_DRAWER_n out 3-5 cm, with LOOT_SLOT_n inside on a shelf or a drawer floor.
"""
import math
import random

from mathutils import Matrix, Vector

import fs_clutter as K
import fs_lib as F

BL = F.BL
BACK, CF, TD = .30, -.30, .019
YB = CF - .001          # door back face
YF = YB - TD            # door front face (-0.32)
WTF, ZT, PL, B = -.35, .91, .08, .018
WALL_D, WALL_H = .32, .72


def zt(S):
    return ZT - S["worktop_t"]


# ============================================================================================== handles
def door_handle(S, where="top"):
    kind = S["handle"]

    def fn(ob, w, h, t, sx):
        if kind == "bar":
            z = h - .12 if where == "top" else .12
            F.bar_pull(ob, sx * (w - .045), -t, z, .16, vertical=True)
        elif kind == "knob":
            z = h - .075 if where == "top" else .075
            F.knob(ob, sx * (w - .034), -t, z)
        else:
            ln = min(.34, h * .5)
            z = h - .035 - ln / 2 if where == "top" else .035 + ln / 2
            F.bar_pull(ob, sx * (w - .035), -t, z, ln, vertical=True, thick=.014, depth=.022)
    return fn


def drawer_handle(S):
    kind = S["handle"]

    def fn(ob, xc, yf, z0, z1, w):
        zc = (z0 + z1) / 2 if (z1 - z0) < .2 else z1 - .075
        if kind == "bar":
            F.bar_pull(ob, xc, yf, zc, min(.22, w * .4))
        elif kind == "knob":
            F.cup_pull(ob, xc, yf, zc - .004, .10)
        else:
            F.bar_pull(ob, xc, yf, zc, w * .62, thick=.014, depth=.022)
    return fn


# ============================================================================================== parts
def carcass(S, x0, x1, z1, y0=CF, y1=BACK, z0=PL, top=True, sides=(True, True), back=True, top_key="inner"):
    if sides[0]:
        F.bx("Carcass_Side", (x0, y0, z0), (x0 + B, y1, z1), "carcass", .003, col=True)
    if sides[1]:
        F.bx("Carcass_Side", (x1 - B, y0, z0), (x1, y1, z1), "carcass", .003, col=True)
    F.bx("Carcass_Base", (x0 + B, y0, z0), (x1 - B, y1 - .008, z0 + B), "inner", .002, col=True)
    if back:
        F.bx("Carcass_Back", (x0 + B, y1 - .008, z0), (x1 - B, y1, z1), "inner", .001, col=True)
    if top:
        F.bx("Carcass_Top", (x0 + B, y0, z1 - B), (x1 - B, y1 - .008, z1), top_key, .002, col=True)


def plinth(x0, x1, knocked=False, legs=True):
    y = CF + .05
    if knocked:
        # the kick board has come off its clips: it leans forward from its bottom edge
        m = Matrix.Translation((0, y - .016, 0)) @ Matrix.Rotation(math.radians(-28), 4, "X") @ \
            Matrix.Translation(((x0 + x1) / 2, .008, PL / 2 - .002))
        F.ob_box("Plinth_Loose", (x1 - x0 - .004, .016, PL - .004), m, "plinth", .002, col="wood_thin")
        for x in (x0 + .06, x1 - .06):
            F.cyl("Leg", .018, PL - .002, (x, y + .04, PL / 2 - .001), "dark", "Z", 10)
    else:
        F.bx("Plinth", (x0, y - .016, 0), (x1, y, PL), "plinth", .002, col="wood_thin")
    if legs:
        for x in (x0 + .06, x1 - .06):
            F.cyl("Leg", .018, PL - .002, (x, BACK - .06, PL / 2 - .001), "dark", "Z", 10)


def worktop(S, x0, x1, y0=WTF, y1=BACK, name="Worktop"):
    return F.bx(name, (x0, y0, zt(S)), (x1, y1, ZT), "worktop", .003, col=True, g=(1, 0, 0))


def shelf(x0, x1, z, y0=CF + .02, y1=BACK - .009, name="Shelf"):
    return F.bx(name, (x0 + B + .001, y0, z), (x1 - B - .001, y1, z + B), "inner", .002, col="wood_thin")


def doors(S, n, x0, x1, z0, z1, yb=YB, where="top", ajars=(11.5, 13.5), first=0, single_hinge="left"):
    style = S["door"]
    if n == 1:
        return [F.hinge_door(first, x0 + .002, x1 - .002, z0, z1, yb, TD, "front", single_hinge, ajars[0], style,
                             door_handle(S, where))]
    xm = (x0 + x1) / 2
    return [F.hinge_door(first, x0 + .002, xm - .0015, z0, z1, yb, TD, "front", "left", ajars[0], style, door_handle(S, where)),
            F.hinge_door(first + 1, xm + .0015, x1 - .002, z0, z1, yb, TD, "front", "right", ajars[1], style,
                         door_handle(S, where))]


def tub(name, lo, hi, mat, t=.006):
    """An open-topped box (a basket, a crisper drawer): a floor and four walls."""
    (x0, y0, z0), (x1, y1, z1) = lo, hi
    F.bx(name + "_Floor", (x0, y0, z0), (x1, y1, z0 + t), mat, .001)
    F.bx(name + "_Wall", (x0, y0, z0 + t), (x1, y0 + t, z1), mat, .001)
    F.bx(name + "_Wall", (x0, y1 - t, z0 + t), (x1, y1, z1), mat, .001)
    F.bx(name + "_Wall", (x0, y0 + t, z0 + t), (x0 + t, y1 - t, z1), mat, .001)
    F.bx(name + "_Wall", (x1 - t, y0 + t, z0 + t), (x1, y1 - t, z1), mat, .001)


def standard_base(S, w, knocked=False):
    x0, x1 = -w / 2, w / 2
    z1 = zt(S)
    carcass(S, x0, x1, z1)
    plinth(x0, x1, knocked)
    worktop(S, x0, x1)
    return x0, x1, z1


# ============================================================================================== floor units
def base_doors(S, w, n, seed=1, knocked=False):
    """A floor unit with one or two doors and a shelf."""
    x0, x1, z1 = standard_base(S, w, knocked)
    zs = round((PL + z1) / 2 + .03, 3)
    shelf(x0, x1, zs)
    doors(S, n, x0, x1, PL + .003, z1 - .004, ajars=(12.5,) if n == 1 else (11.5, 13.5))
    BL.slot(F.R(), (0, .02, PL + B + .03), 0)
    BL.slot(F.R(), (0, .02, zs + B + .03), 1)
    rng = random.Random(seed)
    if n == 2:
        K.plate_stack((x1 - .2, -.05, ZT), 3, .12, 20)
        F.stain("Stain", -.15, -.12, ZT, .07, seed)
        K.mug((-.3, .12, ZT), 40, "accent", toppled=True)
    else:
        F.stain("Stain", rng.uniform(-.1, .1), -.05, ZT, .05, seed + 3)


def base_drawers(S, w=.6, seed=2):
    x0, x1, z1 = standard_base(S, w)
    za, zb = PL + .003, z1 - .004
    g = .003
    top = .16
    rest = (zb - za - top - 2 * g) / 2
    spans = [(zb - top, zb), (zb - top - g - rest, zb - top - g), (za, za + rest)]
    ajars = [.05, .035, .042]
    depth = (BACK - .02) - YB
    for n, (a, b) in enumerate(spans):
        d = F.drawer(n, x0 + .002, x1 - .002, a, b, YB, TD, depth, "front", "inner", ajars[n], drawer_handle(S),
                     S["door"], box_x0=x0 + B, box_x1=x1 - B)
        if n == 0:
            # a tea towel left hanging over the open top drawer
            K.towel(-.08, YF - .006, b - .01, .2, .26, parent=d, mat="fab3")
    F.stain("Stain", .12, .05, ZT, .06, seed)


def base_sink(S, w=.9, seed=3):
    x0, x1 = -w / 2, w / 2
    z1 = zt(S)
    carcass(S, x0, x1, z1, top=False)
    # top rails instead of a top board (the bowl hangs between them)
    F.bx("Top_Rail", (x0 + B, CF, z1 - .05), (x1 - B, CF + .035, z1), "inner", .002, col=True)
    F.bx("Top_Rail", (x0 + B, BACK - .07, z1 - .05), (x1 - B, BACK - .008, z1), "inner", .002, col=True)
    plinth(x0, x1)
    # bowl opening (inner) and outer (the worktop cut-out); the 0.6 m single sink has no drainer
    single = w < .7
    bc, bw, depth = (0.0, .42, .18) if single else (-.13, .40, .18)
    ix0, ix1 = bc - bw / 2, bc + bw / 2
    iy0, iy1 = -.215, .175
    wt = .008
    ox0, ox1, oy0, oy1 = ix0 - wt, ix1 + wt, iy0 - wt, iy1 + wt
    zb = zt(S)
    F.bx("Worktop", (x0, WTF, zb), (ox0, BACK, ZT), "worktop", .003, col=True, g=(1, 0, 0))
    F.bx("Worktop", (ox1, WTF, zb), (x1, BACK, ZT), "worktop", .003, col=True, g=(1, 0, 0))
    F.bx("Worktop", (ox0, WTF, zb), (ox1, oy0, ZT), "worktop", .002, col=True, g=(1, 0, 0))
    F.bx("Worktop", (ox0, oy1, zb), (ox1, BACK, ZT), "worktop", .002, col=True, g=(1, 0, 0))
    ceramic = S["sink"] == "ceramic"
    dt = .012 if ceramic else .004
    sm = "sink"
    dx0, dx1, dy0, dy1 = ix0 - .035, (ix1 + .035 if single else .405), iy0 - .03, iy1 + .04
    # the sink deck lies on the worktop round the bowl, with the drainer on the right
    F.bx("Sink_Deck", (dx0, dy0, ZT), (ix0, dy1, ZT + dt), sm, .002)
    F.bx("Sink_Deck", (ix1, dy0, ZT), (dx1, dy1, ZT + dt), sm, .002)
    F.bx("Sink_Deck", (ix0, dy0, ZT), (ix1, iy0, ZT + dt), sm, .002)
    F.bx("Sink_Deck", (ix0, iy1, ZT), (ix1, dy1, ZT + dt), sm, .002)
    for k in range(0 if single else 6):
        x = ix1 + .045 + k * .042
        F.bx("Drainer_Rib", (x - .006, iy0 + .02, ZT + dt), (x + .006, iy1 - .03, ZT + dt + .003), sm, .002)
    # bowl walls and floor below the deck
    zf = ZT - depth
    F.bx("Bowl_Wall", (ox0, oy0, zf - wt), (ix0, oy1, ZT), sm, .001)
    F.bx("Bowl_Wall", (ix1, oy0, zf - wt), (ox1, oy1, ZT), sm, .001)
    F.bx("Bowl_Wall", (ix0, oy0, zf - wt), (ix1, iy0, ZT), sm, .001)
    F.bx("Bowl_Wall", (ix0, iy1, zf - wt), (ix1, oy1, ZT), sm, .001)
    F.bx("Bowl_Floor", (ix0, iy0, zf - wt), (ix1, iy1, zf), sm, .001)
    byc = (iy0 + iy1) / 2
    F.cyl("Drain", .036, .004, (bc, byc, zf + .002), "chrome", "Z", 16)
    F.cyl("Drain_Hole", .022, .002, (bc, byc, zf + .0045), "dark", "Z", 12)
    F.colbox("Sink_Bowl", (ox0, oy0, zf - wt), (ox1, oy1, ZT - .01), "sheet_metal")
    # tap behind the bowl: a column, a swan-neck spout, a lever
    tx, ty, z0 = bc, iy1 + .022, ZT + dt
    tap = "chrome" if S["key"] != "slate" else "handle"
    F.cyl("Tap_Base", .026, .03, (tx, ty, z0 + .015), tap, "Z", 14, .004)
    pts = [(tx, ty, z0 + .02), (tx, ty, z0 + .24)] + F.arc_pts((tx, ty - .085, z0 + .24), .085, 0, 180, 8, "YZ")[1:] + \
          [(tx, ty - .17, z0 + .20)]
    F.tube("Tap_Spout", pts, .013, tap, 10)
    F.bx("Tap_Lever", (tx + .008, ty - .01, z0 + .09), (tx + .085, ty + .01, z0 + .105), tap, .004)
    F.colbox("Tap", (tx - .03, ty - .03, z0), (tx + .03, ty + .03, z0 + .33), "sheet_metal")
    F.colbox("Tap_Spout", (tx - .02, ty - .18, z0 + .19), (tx + .02, ty - .03, z0 + .33), "sheet_metal")
    # left behind: plates and a mug in the bowl, a glass on the drainer, a stain on the worktop
    K.plate_stack((bc - .02, byc + .01, zf + .0042), 2, .1, 15)            # resting on the drain
    K.mug((bc + .13, byc - .12, zf), 10, "accent", toppled=True)
    if single:
        F.stain("Stain", .2, -.31, ZT, .03, seed)
    else:
        K.glass_tumbler((ix1 + .12, .0, ZT + dt + .003))
        F.stain("Stain", .33, -.24, ZT, .045, seed)
    # under the sink: the trap and a cleaning bottle
    zt_ = zf - wt
    F.tube("Trap", [(bc, byc, zt_), (bc, byc, zt_ - .08), (bc, byc + .03, zt_ - .14), (bc, byc + .08, zt_ - .15),
                    (bc, byc + .12, zt_ - .10), (bc, BACK - .008, zt_ - .10)], .02, "dark", 10)
    K.bottle((x1 - .1, .1, PL + B), 30, mat="accent", h=.24)
    if single:
        doors(S, 1, x0, x1, PL + .003, z1 - .004, ajars=(12,))
        BL.slot(F.R(), (-.12, -.05, PL + B + .03), 0)
    else:
        doors(S, 2, x0, x1, PL + .003, z1 - .004, ajars=(12, 11))
        BL.slot(F.R(), (-.2, .03, PL + B + .03), 0)
        BL.slot(F.R(), (.12, -.05, PL + B + .03), 1)


def cooktop(S, x0, x1):
    kind = S["hob"]
    cx0, cx1, cy0, cy1 = x0 + .02, x1 - .02, -.275, .235
    if kind == "ceramic":
        F.bx("Hob_Glass", (cx0, cy0, ZT), (cx1, cy1, ZT + .006), "black_glass", .004)
        F.mat("ring", "HobRing", "plastic", albedo=(.22, .22, .23), rough=.4)
        for (x, y, r) in ((-.14, -.12, .085), (.14, -.12, .07), (-.14, .10, .07), (.14, .10, .095)):
            F.ring_lathe("Hob_Ring", [(r - .004, ZT + .006), (r, ZT + .006), (r, ZT + .0072), (r - .004, ZT + .0072)], "ring",
                         28, mtx=Matrix.Translation((x, y, 0)))
        for k in range(4):
            x = -.08 + k * .055
            F.bx("Hob_Touch", (x - .008, cy0 + .02, ZT + .006), (x + .008, cy0 + .034, ZT + .0072), "ring", .0)
        K.kettle((.14, .10, ZT + .006), 30, mat="appliance")
        F.colbox("Kettle", (.05, .01, ZT + .006), (.23, .19, ZT + .28), "sheet_metal")
        return
    plate_key = "black_glass" if kind == "gas_range" else "appliance"
    F.bx("Hob_Plate", (cx0, cy0, ZT), (cx1, cy1, ZT + .008), plate_key, .004)
    zp = ZT + .008
    burners = ((-.14, -.12, .05), (.14, -.12, .04), (-.14, .10, .04), (.14, .10, .055))
    for x, y, r in burners:
        F.cyl("Burner", r, .014, (x, y, zp + .007), "chrome", "Z", 12, .002)
        F.cyl("Burner_Cap", r * .72, .008, (x, y, zp + .018), "grate", "Z", 12, .002)
    # two cast-iron grates over the burners
    for gx0, gx1 in ((cx0 + .01, -.003), (.003, cx1 - .01)):
        gy0, gy1 = cy0 + .03, cy1 - .01
        zg0, zg1 = zp, zp + .03
        for y in (gy0, gy1 - .012):
            F.bx("Grate", (gx0, y, zg1 - .012), (gx1, y + .012, zg1), "grate", .002)
        for x in (gx0, gx1 - .012):
            F.bx("Grate", (x, gy0, zg1 - .012), (x + .012, gy1, zg1), "grate", .002)
        xm = (gx0 + gx1) / 2
        F.bx("Grate", (xm - .006, gy0, zg1 - .012), (xm + .006, gy1, zg1), "grate", .002)
        for x in (gx0, gx1 - .012):
            for y in (gy0, gy1 - .012):
                F.bx("Grate_Foot", (x, y, zg0), (x + .012, y + .012, zg1 - .012), "grate", .001)
    for k, x in enumerate((-.21, -.07, .07, .21)):
        F.cyl("Hob_Knob", .016, .02, (x, cy0 + .022, zp + .01), "handle" if kind == "gas_pro" else "chrome", "Z", 12, .004)
    F.colbox("Grates", (cx0, cy0, zp), (cx1, cy1, zp + .03), "metal_heavy")
    if kind == "gas_range":
        K.saucepan((-.14, -.12, zp + .03), .09, .10, 15)
        F.colbox("Pan", (-.23, -.21, zp + .03), (-.05, -.03, zp + .18), "sheet_metal")
    else:
        K.frying_pan((.14, .10, zp + .03), .12, -35)


def base_hob(S, w=.6, seed=4):
    """Hob and oven: a cooktop set on the worktop, a control panel, a drop-down oven door hinged on its bottom edge with
    a lit-glass window, a storage drawer below; the oven has an enamel cavity with a shelf rack."""
    x0, x1 = -w / 2, w / 2
    z1 = zt(S)
    carcass(S, x0, x1, z1)
    plinth(x0, x1)
    worktop(S, x0, x1)
    cooktop(S, x0, x1)
    zo0, zo1 = .245, z1 - .004 - .092
    # oven cavity: enamel liner inside the carcass
    ex0, ex1, ey0, ey1 = x0 + B + .008, x1 - B - .008, CF + .004, BACK - .06
    t = .008
    F.bx("Oven_Floor", (ex0, ey0, zo0 + .02), (ex1, ey1, zo0 + .02 + t), "enamel", .002)
    F.bx("Oven_Top", (ex0, ey0, zo1 - .02 - t), (ex1, ey1, zo1 - .02), "enamel", .002)
    F.bx("Oven_Side", (ex0, ey0, zo0 + .02 + t), (ex0 + t, ey1, zo1 - .02 - t), "enamel", .001)
    F.bx("Oven_Side", (ex1 - t, ey0, zo0 + .02 + t), (ex1, ey1, zo1 - .02 - t), "enamel", .001)
    F.bx("Oven_Back", (ex0 + t, ey1 - t, zo0 + .02 + t), (ex1 - t, ey1, zo1 - .02 - t), "enamel", .001)
    F.bx("Oven_Frame", (x0 + B, CF, zo0), (x1 - B, CF + .004, zo0 + .02 + t), "enamel", .001)
    F.bx("Oven_Frame", (x0 + B, CF, zo1 - .02 - t), (x1 - B, CF + .004, zo1), "enamel", .001)
    F.bx("Oven_Support", (ex0, ey0, zo0), (ex1, ey1, zo0 + .02), "inner", .001)
    F.bx("Oven_Support", (ex0, ey0, zo1 - .02), (ex1, ey1, z1 - B), "inner", .001)
    # one shelf rack resting on side runners
    zr = (zo0 + zo1) / 2 - .02
    for x in (ex0 + t, ex1 - t - .008):
        F.bx("Rack_Runner", (x, ey0 + .03, zr - .008), (x + .008, ey1 - .01, zr), "chrome", .001)
    rx0, rx1 = ex0 + t + .001, ex1 - t - .001
    for y in (ey0 + .04, ey1 - .02):
        F.bx("Rack", (rx0, y, zr), (rx1, y + .006, zr + .006), "chrome", .001)
    for k in range(9):
        x = rx0 + .02 + k * (rx1 - rx0 - .04) / 8
        F.bx("Rack_Rod", (x - .0025, ey0 + .04, zr), (x + .0025, ey1 - .014, zr + .005), "chrome", .0)
    K.box_pack((.09, -.02, zo0 + .02 + t), (.24, .16, .045), 8, "tin2")     # a baking tray left in
    # control panel with knobs
    panel = "front" if S["key"] == "oak" else "black_glass"
    F.bx("Oven_Panel", (x0 + .002, YF, zo1 + .003), (x1 - .002, YB, z1 - .004), panel, .003, col="sheet_metal")
    for x in (-.2, -.13, .13, .2):
        F.cyl("Oven_Knob", .017, .02, (x, YF - .01, (zo1 + z1) / 2), "chrome" if S["key"] != "slate" else "handle", "Y", 14, .004)
    F.bx("Oven_Display", (-.06, YF - .002, (zo1 + z1) / 2 - .015), (.06, YF, (zo1 + z1) / 2 + .015), "dark", .001)
    door_key = "front" if S["key"] == "oak" else "black_glass"

    def oven_handle(ob, w_, h_, t_, sx):
        F.bar_pull(ob, w_ / 2, -t_, h_ - .045, w_ * .78, "chrome" if S["key"] != "slate" else "handle", depth=.035, thick=.016)
    F.hinge_door(0, x0 + .002, x1 - .002, zo0 + .002, zo1, YB, TD + .006, door_key, "bottom", 12, "glass", oven_handle,
                 glass_key="oven_glass", frame_w=.075, col_phys="sheet_metal", frame_key=door_key)
    BL.slot(F.R(), (-.14, .05, zo0 + .02 + t + .03), 0)
    F.drawer(0, x0 + .002, x1 - .002, PL + .003, zo0 - .002, YB, TD, (BACK - .02) - YB, "front", "inner", .035,
             drawer_handle(S), S["door"], box_x0=x0 + B, box_x1=x1 - B, slot=1)


def base_corner(S, seed=5):
    """An L corner floor unit for a back-right corner: a 0.9 m arm along the back wall and a 0.9 m arm down the right
    wall, worktop round the corner, a door on each front (the side one faces -X). Rotate by +90 deg for a back-left
    corner: the L is symmetric about its diagonal."""
    z1 = zt(S)
    xw, a = .45, .9
    xs = xw - (BACK - CF)                   # side arm carcass front (x = -0.12)
    ys = BACK - a                           # side arm far end (y = -0.60)
    # back arm: x -0.45..0.45, y CF..BACK; side arm: x xs..0.45, y ys..CF
    F.bx("Carcass_Side", (-xw, CF, PL), (-xw + B, BACK, z1), "carcass", .003, col=True)
    F.bx("Carcass_Side", (xs, ys, PL), (xw, ys + B, z1), "carcass", .003, col=True)
    F.bx("Carcass_Base", (-xw + B, CF, PL), (xw - .008, BACK - .008, PL + B), "inner", .002, col=True)
    F.bx("Carcass_Base", (xs, ys + B, PL), (xw - .008, CF, PL + B), "inner", .002, col=True)
    F.bx("Carcass_Back", (-xw + B, BACK - .008, PL), (xw, BACK, z1), "inner", .001, col=True)
    F.bx("Carcass_Back", (xw - .008, ys + B, PL), (xw, BACK - .008, z1), "inner", .001, col=True)
    F.bx("Carcass_Top", (-xw + B, CF, z1 - B), (xw - .008, BACK - .008, z1), "inner", .002, col=True)
    F.bx("Carcass_Top", (xs, ys + B, z1 - B), (xw - .008, CF, z1), "inner", .002, col=True)
    zs = round((PL + z1) / 2 + .03, 3)
    F.bx("Shelf", (-xw + B + .001, CF + .02, zs), (xw - .009, BACK - .009, zs + B), "inner", .002, col="wood_thin")
    F.bx("Shelf", (xs + .02, ys + B + .001, zs), (xw - .009, CF + .02, zs + B), "inner", .002, col="wood_thin")
    # inner corner post where the two fronts meet
    F.bx("Corner_Post", (xs - .001, CF - .001, PL + B), (xs + .035, CF + .035, z1 - B), "carcass", .002)
    # plinth round the L, legs
    yp, xp = CF + .05, xs + .05
    F.bx("Plinth", (-xw, yp - .016, 0), (xp, yp, PL), "plinth", .002, col="wood_thin")
    F.bx("Plinth", (xp - .016, ys, 0), (xp, yp - .016, PL), "plinth", .002, col="wood_thin")
    for p in ((-xw + .06, BACK - .06), (xw - .06, BACK - .06), (xw - .06, ys + .06)):
        F.cyl("Leg", .018, PL - .002, (p[0], p[1], PL / 2 - .001), "dark", "Z", 10)
    # worktop: the back arm and the side arm meet on a joint at y = WTF
    F.bx("Worktop", (-xw, WTF, z1), (xw, BACK, ZT), "worktop", .003, col=True, g=(1, 0, 0))
    F.bx("Worktop", (xw - (BACK - WTF), ys, z1), (xw, WTF, ZT), "worktop", .003, col=True, g=(0, 1, 0))
    # One L-shaped door (both fronts fixed together at the corner) hinged on its far left edge: two separate doors
    # meeting in an inside corner would swing into each other.
    dz0, dz1 = PL + .003, z1 - .004
    l_door(S, -xw + .002, xs - .001, ys + .002, dz0, dz1)
    BL.slot(F.R(), (-.2, .05, PL + B + .03), 0)
    BL.slot(F.R(), (.2, -.35, PL + B + .03), 1)
    # on the worktop: a bread board and a toppled jar in the corner
    F.ob_box("Bread_Board", (.34, .24, .022), F.at((.2, .08, ZT + .011), 35), "wood_dark", .006)
    K.bottle((.3, -.25, ZT), 120, toppled=True, mat="glass", h=.22)
    F.stain("Stain", .05, .1, ZT, .05, seed)


def l_door(S, x0, xb, y1, z0, z1, ajar=-12.0):
    """The corner unit's L door: a front leaf (facing -Y) from x0 to the side leaf, and a side leaf (facing -X, back face
    on x = xb) from the front down to y1, joined at the corner and hinged on the front leaf's left edge (OPEN_DOOR_0)."""
    t = TD
    xf = xb - t                                   # side leaf front face
    h = z1 - z0
    shaker = S["door"] == "shaker"
    fw = .065
    # front leaf (the moving object), then the side leaf as a child in the door's frame (pivot = (x0, YB, z0))
    if shaker:
        ob = F.bx("Door", (x0 + fw - .006, YF + .005, z0 + fw - .006), (xf - fw + .006, YB - .002, z1 - fw + .006), "front", .002)
    else:
        ob = F.bx("Door", (x0, YF, z0), (xf, YB, z1), "front", .004)
    co = F.colbox("Door", (x0, YF, z0), (xf, YB, z1), "wood_thin")
    ob["collision"] = co.name
    ob = BL.movable(ob, "0", "OPEN_DOOR", (x0, YB, z0), F.R(), ajar=ajar, max_deg=0, min_deg=-95)
    ob["style"] = "L"

    def L(p):
        return (p[0] - x0, p[1] - YB, p[2] - z0)
    co = F.colbox("Door_Side", L((xf, y1, z0)), L((xb, YB, z1)), "wood_thin", parent=ob)
    if shaker:
        for lo, hi in (((x0, YF, z0), (x0 + fw, YB, z1)), ((xf - fw, YF, z0), (xf, YB, z1)),
                       ((x0 + fw, YF, z0), (xf - fw, YB, z0 + fw)), ((x0 + fw, YF, z1 - fw), (xf - fw, YB, z1))):
            F.bx("Frame", L(lo), L(hi), "front", .003, parent=ob)
        F.bx("Side_Panel", L((xf + .005, y1 + fw - .006, z0 + fw - .006)), L((xb - .002, YB - fw + .006, z1 - fw + .006)), "front", .002,
             parent=ob)
        for lo, hi in (((xf, y1, z0), (xb, y1 + fw, z1)), ((xf, YB - fw, z0), (xb, YB, z1)),
                       ((xf, y1 + fw, z0), (xb, YB - fw, z0 + fw)), ((xf, y1 + fw, z1 - fw), (xb, YB - fw, z1))):
            F.bx("Frame", L(lo), L(hi), "front", .003, parent=ob)
    else:
        F.bx("Side_Leaf", L((xf, y1, z0)), L((xb, YB, z1)), "front", .004, parent=ob)
    # the pull on the side leaf, near its free end, facing -X
    kind = S["handle"]
    yh = y1 + .045
    if kind == "knob":
        F.cyl("Knob_Rose", .012, .012, (0, 0, 0), "handle", "X", 12, .002, parent=ob, mtx=Matrix.Translation(L((xf - .005, y1 + .034, z1 - .075))))
        F.cyl("Knob", .016, .016, (0, 0, 0), "handle", "X", 14, .005, parent=ob, mtx=Matrix.Translation(L((xf - .019, y1 + .034, z1 - .075))))
    else:
        ln, th, dp = (.16, .012, .026) if kind == "bar" else (min(.34, h * .5), .014, .022)
        zc = z1 - .12 if kind == "bar" else z1 - .035 - ln / 2
        F.bx("Handle", L((xf - dp - th / 2, yh - th / 2, zc - ln / 2)), L((xf - dp + th / 2, yh + th / 2, zc + ln / 2)), "handle", th * .3,
             parent=ob)
        for dz in (-ln * .38, ln * .38):
            F.bx("Handle_Post", L((xf - dp, yh - .005, zc + dz - .005)), L((xf + .001, yh + .005, zc + dz + .005)), "handle", .001,
                 parent=ob)


def dishwasher(S, w=.6, seed=10):
    """An integrated dishwasher under the worktop: a door in the set's style hinged on its bottom edge (drop-down) with
    a control strip along its top, a stainless tub, a lower rack of plates and an upper rack of cups, a cutlery basket."""
    x0, x1 = -w / 2, w / 2
    z1 = zt(S)
    plinth(x0, x1)
    worktop(S, x0, x1)
    F.mat("tub", "DishwasherTub", "sheet_metal", albedo=(.5, .5, .5), rough=.3, metal=.8)
    t = .01
    tx0, tx1, ty0, ty1, tz0, tz1 = x0 + .01, x1 - .01, CF, BACK - .03, PL, z1 - .002
    # the appliance body: sides, floor, roof and back of the tub (open at the front, behind the door)
    F.bx("Tub_Side", (tx0, ty0, tz0), (tx0 + t, ty1, tz1), "tub", .001, col="sheet_metal")
    F.bx("Tub_Side", (tx1 - t, ty0, tz0), (tx1, ty1, tz1), "tub", .001, col="sheet_metal")
    F.bx("Tub_Floor", (tx0 + t, ty0, tz0), (tx1 - t, ty1, tz0 + .04), "tub", .002, col="sheet_metal")
    F.bx("Tub_Roof", (tx0 + t, ty0, tz1 - t), (tx1 - t, ty1, tz1), "tub", .001, col="sheet_metal")
    F.bx("Tub_Back", (tx0 + t, ty1 - t, tz0 + .04), (tx1 - t, ty1, tz1 - t), "tub", .001, col="sheet_metal")
    F.bx("Body_Back", (x0 + .01, ty1, tz0), (x1 - .01, BACK, z1), "dark", .001)
    for x in (x0 + .06, x1 - .06):
        F.cyl("Leg", .015, PL - .002, (x, BACK - .06, PL / 2 - .001), "dark", "Z", 8)
    # racks on runners: plates standing in the lower one, cups upside down in the upper one
    for zr in (.22, .52):
        for x in (tx0 + t, tx1 - t - .006):
            F.bx("Runner", (x, ty0 + .03, zr - .01), (x + .006, ty1 - .02, zr), "chrome", .0)
        rx0, rx1 = tx0 + t + .006, tx1 - t - .006
        F.bx("Rack_Frame", (rx0, ty0 + .03, zr), (rx1, ty0 + .036, zr + .06), "chrome", .0)
        F.bx("Rack_Frame", (rx0, ty1 - .026, zr), (rx1, ty1 - .02, zr + .06), "chrome", .0)
        for k in range(8):
            y = ty0 + .04 + k * (ty1 - ty0 - .07) / 7
            F.bx("Rack_Wire", (rx0, y, zr), (rx1, y + .004, zr + .004), "chrome", .0)
    for k in range(6):
        F.lathe("Plate", [(0, 0), (.06, 0), (.07, .006), (.11, .02), (.104, .022), (.065, .01), (0, .01)], "ceramic", 14,
                mtx=F.at((-.08 + k * .028, -.04, .22 + .114), 90, 0, -90 + k * 2))
    for k in range(4):
        K.mug((-.15 + k * .1, .05, .524), 0, ("ceramic", "accent")[k % 2], toppled=False)
    tub("Cutlery", (.14, -.22, .224), (.22, -.12, .33), "chrome", .003)
    # the door: the set's front, a dark control strip inside its top edge, hinged at the bottom and dropped open
    style = S["door"]

    def dw_handle(ob, w_, h_, t_, sx):
        if S["handle"] == "knob":
            F.knob(ob, w_ / 2, -t_, h_ - .07)
        elif S["handle"] == "bar":
            F.bar_pull(ob, w_ / 2, -t_, h_ - .07, .3)
        else:
            F.bar_pull(ob, w_ / 2, -t_, h_ - .045, w_ * .62, thick=.014, depth=.022)
    d = F.hinge_door(0, x0 + .002, x1 - .002, PL + .003, z1 - .004, YB, TD, "front", "bottom", 12, style, dw_handle)
    F.bx("Control_Strip", (.02, TD, z1 - .004 - PL - .003 - .05), (w - .024, TD + .003, z1 - .004 - PL - .003 - .004), "dark",
         .001, parent=d)
    BL.slot(F.R(), (-.1, .1, .22 + .03), 0)
    BL.slot(F.R(), (.1, .1, .52 + .03), 1)
    F.stain("Stain", .0, -.33, .0005, .12, seed)       # a dried leak on the floor in front


def tall_unit(S, w=.6, H=2.17, seed=6):
    """A tall larder unit: carcass to 2.17 m, two doors (lower and upper), five shelves of tins, jars and packets."""
    x0, x1 = -w / 2, w / 2
    carcass(S, x0, x1, H, top_key="carcass")
    plinth(x0, x1)
    zsplit = 1.40
    zs = [.48, .86, zsplit - B / 2 - .0, 1.72, 1.98]
    for z in zs:
        shelf(x0, x1, z)
    doors(S, 1, x0, x1, PL + .003, zsplit - .002, ajars=(12,))
    F.hinge_door(1, x0 + .002, x1 - .002, zsplit + .002, H - .003, YB, TD, "front", "left", 13.5, S["door"],
                 door_handle(S, "bottom"))
    rng = random.Random(seed)
    tops = zs[1:] + [H - B]
    for z, ztop in [(z, t) for z, t in zip(zs, tops) if z != zs[2]]:
        clear = ztop - z - B - .015
        x = x0 + .06
        while x < x1 - .1:
            kind = rng.random()
            if kind < .45:
                K.tin((x + .04, rng.uniform(-.08, .12), z + B), .038, .11, rng.choice(("tin", "tin2")))
                x += .09
            elif kind < .7:
                K.jar((x + .045, rng.uniform(-.05, .12), z + B))
                x += .1
            else:
                K.box_pack((x + .06, rng.uniform(.0, .1), z + B), (.11, .06, min(.22, clear)), rng.uniform(-5, 5),
                           "cardboard", tilt=rng.choice((0, 0, 8)) if clear > .25 else 0)
                x += .14
    # one tin has rolled over on the middle shelf
    m = F.at((.12, -.15, zs[2] + B + .038), 70, 90, 0) @ Matrix.Translation((0, 0, -.055))
    K.tin(None, .038, .11, "tin", mtx=m)
    for k, z in enumerate((PL + B, zs[1] + B, zs[3] + B)):
        BL.slot(F.R(), (0, .05, z + .03), k)


def fridge(S, seed=7):
    """A freestanding fridge-freezer: insulated doors with bins inside, glass shelves, a crisper, freezer baskets,
    magnets and a blank note on the door. B is a rounded retro fridge in clay with chrome handles."""
    W, H = .60, 1.85
    x0, x1 = -W / 2, W / 2
    y_body = -.30
    retro = S["key"] == "oak"
    bev = .03 if retro else .006
    t = .03
    k = "appliance"
    F.bx("Fridge_Side", (x0, y_body, .05), (x0 + t, BACK, H - t), k, bev * .5, col="sheet_metal")
    F.bx("Fridge_Side", (x1 - t, y_body, .05), (x1, BACK, H - t), k, bev * .5, col="sheet_metal")
    F.bx("Fridge_Top", (x0, y_body, H - t), (x1, BACK, H), k, bev, col="sheet_metal")
    F.bx("Fridge_Back", (x0 + t, BACK - .02, .05), (x1 - t, BACK, H - t), "dark", .002, col="sheet_metal")
    F.bx("Fridge_Base", (x0 + t, y_body + .06, .05), (x1 - t, BACK - .02, .09), k, .002, col="sheet_metal")
    F.bx("Kick_Grille", (x0 + .01, y_body - .02, .0), (x1 - .01, y_body + .06, .05), "dark", .004, col="sheet_metal")
    for sx in (-1, 1):
        for y in (y_body + .1, BACK - .08):
            F.cyl("Foot", .015, .012, (sx * (W / 2 - .05), y, .006), "rubber", "Z", 8)
    # liner: the white inner cavities (fridge above, freezer below) and the divider
    lx0, lx1 = x0 + t, x1 - t
    zfz, zdiv = .66, .72
    F.bx("Liner_Floor", (lx0, y_body, .09), (lx1, BACK - .02, .11), "liner_white", .002)
    F.bx("Divider", (lx0, y_body, zfz), (lx1, BACK - .02, zdiv), "liner_white", .004, col="plastic")
    F.bx("Liner_Back", (lx0, BACK - .05, .11), (lx1, BACK - .02, H - t), "liner_white", .002)
    for sx in (-1, 1):
        xa = lx0 if sx < 0 else lx1 - .012
        F.bx("Liner_Side", (xa, y_body, .11), (xa + .012, BACK - .05, H - t), "liner_white", .002)
    F.bx("Liner_Top", (lx0 + .012, y_body, H - t - .012), (lx1 - .012, BACK - .05, H - t), "liner_white", .002)
    ix0, ix1 = lx0 + .012, lx1 - .012
    yi = y_body + .085                       # shelves stop short of the door bins
    for z in (1.06, 1.38):
        F.bx("Glass_Shelf", (ix0, yi + .012, z), (ix1, BACK - .05, z + .006), "glass", .001)
        F.bx("Shelf_Trim", (ix0, yi, z - .004), (ix1, yi + .014, z + .008), "liner_white", .002)
    tub("Crisper", (ix0 + .005, yi, zdiv), (ix1 - .005, BACK - .06, zdiv + .2), "glass")
    F.bx("Crisper_Lid", (ix0, yi, zdiv + .2), (ix1, BACK - .05, zdiv + .208), "liner_white", .002)
    for z0, z1 in ((.11, .31), (.312, .5)):
        tub("Basket", (ix0 + .01, yi, z0), (ix1 - .01, BACK - .07, z1), "liner_white")
    # left inside: a bottle, a jar gone dark, a stain on the shelf
    K.bottle((.12, .0, 1.066), 0, h=.26, mat="glass")
    K.jar((-.12, .05, 1.066))
    F.stain("Mould", -.05, .02, zdiv + .208, .07, seed)
    F.mat("door_gasket", "Gasket", "plastic", albedo=(.5, .5, .48), rough=.7)
    handle_key = "chrome" if retro else "handle"

    def fridge_handle(ob, w, h, t_, sx):
        if retro:
            # a chunky retro lever handle near the opening edge
            xh = sx * (w - .05)
            F.bx("Lever", (xh - .016, -t_ - .045, h * .6 - .09), (xh + .016, -t_ - .025, h * .6 + .09), "chrome", .01,
                 parent=ob)
            for dz in (-.07, .07):
                F.bx("Lever_Post", (xh - .01, -t_ - .03, h * .6 + dz - .012), (xh + .01, -t_, h * .6 + dz + .012), "chrome",
                     .004, parent=ob)
        else:
            ln = min(.6, h * .55)
            F.bar_pull(ob, sx * (w - .04), -t_, h * .55 if h > 1 else h - ln / 2 - .05, ln, handle_key, vertical=True,
                       thick=.018, depth=.035)

    dt = .05
    fdz = ((zdiv - .01, H - .004), (.05, zfz + .03))
    for n, (a, b) in enumerate(fdz):
        d = F.hinge_door(n, x0 + .001, x1 - .001, a, b, y_body - .002, dt, k, "right", 12 if n == 0 else 11, "slab",
                         fridge_handle, col_phys="sheet_metal")
        # door bins on the inside face (behind the door, in its local frame: hinge edge x = 0, leaf toward -X)
        w = x1 - x0 - .002
        nb = 3 if n == 0 else 1
        for j in range(nb):
            zb = .12 + j * (b - a - .25) / max(1, nb - 1) if nb > 1 else .2
            F.bx("Door_Bin", (-w + .07, 0, zb), (-.07, .07, zb + .012), "liner_white", .003, parent=d)
            F.bx("Door_Bin_Lip", (-w + .07, .06, zb), (-.07, .07, zb + .07), "glass", .002, parent=d)
            for xe in (-w + .07, -.07 - .008):
                F.bx("Door_Bin_End", (xe, 0, zb), (xe + .008, .07, zb + .07), "liner_white", .001, parent=d)
        if n == 0:
            # magnets and a blank note on the front
            rng = random.Random(seed)
            for j in range(4):
                xm, zm = -rng.uniform(.12, .45), rng.uniform(.35, .85)
                F.bx("Magnet", (xm - .02, -dt - .006, zm - .015), (xm + .02, -dt, zm + .015), rng.choice(("accent", "tin2", "book_a")),
                     .004, parent=d)
            F.ob_box("Note", (.13, .002, .17), Matrix.Translation((-.3, -dt - .002, .62)) @ Matrix.Rotation(math.radians(6), 4, "Y"),
                     "paper", .0, parent=d)
    BL.slot(F.R(), (0, .0, 1.066 + .03), 0)
    BL.slot(F.R(), (0, .0, .11 + .006 + .03), 1)       # inside the lower freezer basket


def wall_unit(S, w, n, seed=8):
    """A wall cabinet (mount wall, back at y = 0), doors full height with the pulls near the bottom; C has black-framed
    glass doors."""
    x0, x1 = -w / 2, w / 2
    H, D = WALL_H, WALL_D
    F.bx("Carcass_Side", (x0, -D, 0), (x0 + B, 0, H), "carcass", .003, col=True)
    F.bx("Carcass_Side", (x1 - B, -D, 0), (x1, 0, H), "carcass", .003, col=True)
    F.bx("Carcass_Bottom", (x0 + B, -D, 0), (x1 - B, -.008, B), "carcass", .002, col=True)
    F.bx("Carcass_Top", (x0 + B, -D, H - B), (x1 - B, -.008, H), "carcass", .002, col=True)
    F.bx("Carcass_Back", (x0 + B, -.008, 0), (x1 - B, 0, H), "inner", .001, col=True)
    zs = round(H / 2, 3)
    F.bx("Shelf", (x0 + B + .001, -D + .02, zs), (x1 - B - .001, -.009, zs + B), "inner", .002, col="wood_thin")
    yb = -D - .001
    glass = S["wall_glass"]
    style = "glass" if glass else S["door"]
    kw = dict(glass_key="glass", frame_key="metal", frame_w=.045, col_phys="glass") if glass else {}
    xm = (x0 + x1) / 2
    if n == 1:
        F.hinge_door(0, x0 + .002, x1 - .002, .002, H - .002, yb, TD, "front", "right", 12, style, door_handle(S, "bottom"), **kw)
    else:
        F.hinge_door(0, x0 + .002, xm - .0015, .002, H - .002, yb, TD, "front", "left", 13, style, door_handle(S, "bottom"), **kw)
        F.hinge_door(1, xm + .0015, x1 - .002, .002, H - .002, yb, TD, "front", "right", 11.5, style, door_handle(S, "bottom"), **kw)
    # crockery inside (seen through the ajar doors, or the glass)
    if w < .5:
        K.mug((0, -.15, B), 200, "ceramic")
        K.glass_tumbler((0, -.16, zs + B))
    else:
        K.plate_stack((x0 + .14, -.16, B), 4, .11, 0)
        for j in range(2 if n == 2 else 1):
            K.mug((x1 - .12 - j * .11, -.15, B), 200 + j * 30, "accent" if j else "ceramic")
        for j in range(3 if n == 2 else 2):
            K.glass_tumbler((x0 + .1 + j * .1, -.16, zs + B))
    BL.slot(F.R(), (0, -.16, B + .03), 0)
    BL.slot(F.R(), (0, -.16, zs + B + .03), 1)


def hood(S, seed=9):
    """Cooker hood for a 0.6 m hob (mount wall, hung 0.65 m above the worktop, mount_z 1.55); its chimney reaches a
    2.6 m ceiling. A: steel chimney hood; B: a cream canopy with an oak mantle shelf; C: a black box hood."""
    W = .6
    x0, x1 = -W / 2, W / 2
    key = S["key"]
    ch = 1.05
    if key == "sage":
        F.mat("hood_steel", "HoodSteel", "sheet_metal", albedo=(.5, .5, .51), rough=.32, metal=.85)
        F.bx("Hood_Canopy", (x0, -.5, 0), (x1, 0, .06), "hood_steel", .006, col="sheet_metal")
        F.prism("Hood_Body", [(-.16, .06), (.16, .06), (.13, .24), (-.13, .24)], "Y", -.30, 0, "hood_steel", .004, col="sheet_metal")
        F.bx("Chimney", (-.13, -.24, .24), (.13, 0, ch), "hood_steel", .004, col="sheet_metal")
        F.bx("Hood_Controls", (.12, -.502, .015), (.27, -.5, .045), "black_glass", .0)
        fil = "hood_steel"
    elif key == "oak":
        # a tapering cream canopy on an oak mantle beam (with a shelf lip), chimney to the ceiling
        F.frustum("Hood_Canopy", (x0 - .02, -.52, x1 + .02, 0), (-.21, -.30, .21, 0), .1, .46, "front", col="wood_thin",
                  bevel=.004)
        F.bx("Mantle_Beam", (x0 - .06, -.56, 0), (x1 + .06, 0, .1), "wood_thick", .008, col="wood_thick")
        F.bx("Mantle_Lip", (x0 - .07, -.57, .1), (x1 + .07, -.47, .125), "wood_thick", .006)
        F.bx("Chimney", (-.2, -.28, .46), (.2, 0, ch), "front", .004, col="wood_thin")
        fil = "front"
    else:
        F.bx("Hood_Box", (x0, -.5, 0), (x1, 0, .34), "metal", .006, col="sheet_metal")
        F.bx("Hood_Band", (x0 - .004, -.504, .26), (x1 + .004, -.03, .30), "handle", .002)
        F.bx("Chimney", (-.15, -.26, .34), (.15, 0, ch), "metal", .004, col="sheet_metal")
        fil = "metal"
    # underside: a grease filter and two lamps (one lens gone)
    F.bx("Filter", (x0 + .04, -.46, -.004), (x1 - .04, -.06, .0), "grate", .001)
    for k in range(9):
        x = x0 + .06 + k * .06
        F.bx("Filter_Slot", (x - .004, -.44, -.006), (x + .004, -.08, -.004), "dark", .0)
    F.mat("hood_lamp", "HoodLamp", "plastic", albedo=(.8, .75, .6), rough=.3, emission=(1, .82, .6), strength=1.5)
    F.cyl("Hood_Lamp", .025, .004, (-.2, -.43, -.002), "hood_lamp", "Z", 12)
    F.cyl("Hood_Lamp_Socket", .025, .002, (.2, -.43, -.001), "dark", "Z", 12)
    del fil


def worktop_end(S):
    """A run end: an 18 mm end panel down to the floor (it hides the plinth and the carcass edge) under a worktop
    return. Symmetric in X, so the same piece ends a run on either side (pivot 9 mm out from the last unit)."""
    hw = .009
    z1 = zt(S)
    F.bx("End_Panel", (-hw, YF, 0), (hw, BACK, z1), "end", .003, col=True)
    F.bx("Worktop", (-hw, WTF, z1), (hw, BACK, ZT), "worktop", .002, col=True, g=(0, 1, 0))
