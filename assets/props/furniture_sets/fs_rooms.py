"""Dining and living furniture for the three sets: tables, chairs, sofas, armchairs, rugs and media units.

All front at -Y, pivot at the base centre on Z = 0. Decor (category furniture): nothing here opens.
"""
import math
import random

from mathutils import Matrix, Vector

import fs_clutter as K
import fs_lib as F

BL = F.BL


# ============================================================================================== small helpers
def tapered_leg(name, x, y, z0, z1, top=.055, bottom=.035, splay=(0.0, 0.0), mat="wood", col=None):
    """A square tapered leg from its foot (x + splay, y + splay) at z0 up to (x, y) at z1."""
    sx, sy = splay
    ht, hb = top / 2, bottom / 2
    return F.frustum(name, (x + sx - hb, y + sy - hb, x + sx + hb, y + sy + hb), (x - ht, y - ht, x + ht, y + ht), z0, z1,
                     mat, col=col, bevel=.002)


def flat_tv(x, y, z, w=.98, rz=0.0, cracked=True, toppled=False):
    """A flat-screen TV on a pedestal foot: bezel, dark screen (cracked), foot plate and neck."""
    h = w * .58
    m = F.at((x, y, z), rz)
    if toppled:
        m = m @ Matrix.Translation((0, 0, .02)) @ Matrix.Rotation(math.radians(-90), 4, "X") @ Matrix.Translation((0, .0, 0))
    F.mat("tv_bezel", "TvBezel", "plastic", albedo=(.02, .02, .022), rough=.5)
    F.mat("tv_screen", "TvScreen", "glass", albedo=(.008, .009, .012), rough=.08)
    F.mat("crack", "ScreenCrack", "glass", albedo=(.45, .47, .5), rough=.3)
    F.ob_box("TV_Foot", (.34, .2, .014), m @ Matrix.Translation((0, 0, .007)), "tv_bezel", .004)
    F.ob_box("TV_Neck", (.06, .03, .1), m @ Matrix.Translation((0, .02, .064)), "tv_bezel", .004)
    zb = .1
    F.ob_box("TV_Back", (w - .04, .03, h - .04), m @ Matrix.Translation((0, .025, zb + h / 2)), "tv_bezel", .006)
    F.ob_box("TV_Bezel", (w, .018, h), m @ Matrix.Translation((0, 0, zb + h / 2)), "tv_bezel", .004)
    F.ob_box("TV_Screen", (w - .03, .004, h - .03), m @ Matrix.Translation((0, -.0095, zb + h / 2)), "tv_screen", .0)
    F.col_obox("TV", (w, .05, h + zb), m @ Matrix.Translation((0, .01, (h + zb) / 2)), "plastic")
    if cracked:
        rng = random.Random(int(w * 100))
        cx, cz = w * .18, zb + h * .62
        for k in range(6):
            a = rng.uniform(0, 2 * math.pi)
            ln = rng.uniform(.08, .26)
            mm = m @ Matrix.Translation((cx, -.0122, cz)) @ Matrix.Rotation(a, 4, "Y") @ Matrix.Translation((ln / 2, 0, 0))
            F.ob_box("TV_Crack", (ln, .0012, .004), mm, "crack", .0)


def dead_plant(x, y, z, h=.35, pot_r=.08, seed=3, pot="accent"):
    rng = random.Random(seed)
    F.lathe("Pot", [(0, 0), (pot_r * .75, 0), (pot_r, pot_r * 1.4), (pot_r + .008, pot_r * 1.4), (pot_r + .008, pot_r * 1.5),
                    (pot_r - .01, pot_r * 1.5), (pot_r - .012, pot_r * 1.3), (0, pot_r * 1.3)], pot, 14,
            mtx=F.at((x, y, z)))
    F.mat("dead", "DeadStalks", "foliage_thin", albedo=(.16, .10, .045), rough=.95)
    base = Vector((x, y, z + pot_r * 1.3))
    for k in range(5):
        a = rng.uniform(0, 2 * math.pi) + k * 1.2
        d = Vector((math.cos(a), math.sin(a), 0))
        ln = h * rng.uniform(.6, 1)
        mid = base + d * ln * .15 + Vector((0, 0, ln * .6))
        tip = mid + d * ln * .35 + Vector((0, 0, ln * rng.uniform(-.25, .15)))
        F.tube("Stalk", [base, mid, tip], [.005, .004, .002], "dead", 4)


# ============================================================================================== dining
def chair_sage():
    """A modern dining chair: tapered splayed ash legs, a sage-grey upholstered seat on an ash apron, a curved ash back
    rail between raked back posts."""
    zs = .43
    for sx in (-1, 1):
        tapered_leg("Leg", sx * .185, -.17, 0, zs, .04, .03, (sx * .012, -.012))
        # back post: foot to the back rail, raked back
        F.tube("Back_Post", [(sx * .195, .2, 0), (sx * .185, .18, zs), (sx * .19, .23, .82)], [.016, .018, .015], "wood", 8)
    for y in (-.17, .18):
        F.bx("Apron", (-.17, y - .01, zs - .06), (.17, y + .01, zs), "wood", .003)
    for sx in (-1, 1):
        F.bx("Apron", (sx * .185 - .01, -.15, zs - .06), (sx * .185 + .01, .16, zs), "wood", .003)
        F.bx("Stretcher", (sx * .19 - .008, -.16, .14), (sx * .19 + .008, .19, .156), "wood", .002)
    F.soft("Seat", (.44, .42, .055), F.at((0, 0, zs + .0275)), "fab1", .02, 2)
    # curved back rail
    # the rail's ends sit in the raked back posts (the posts are at y ~ 0.21 at that height)
    pts_o = [(x, .222 + .5 * x * x) for x in [i / 10 * .205 for i in range(-10, 11)]]
    pts_i = [(x, y - .018) for x, y in reversed(pts_o)]
    F.prism("Back_Rail", pts_o + pts_i, "Z", .66, .80, "wood", .004)
    F.colbox("Chair_Seat", (-.22, -.21, 0), (.22, .21, zs + .055), "wood_thin")
    F.colbox("Chair_Back", (-.22, .17, zs + .055), (.22, .27, .82), "wood_thin")


def chair_slate():
    """A loft dining chair: black square-tube steel frame, a cognac leather seat pad and a curved leather back sling."""
    zs = .44
    t = .02
    for sx in (-1, 1):
        x = sx * .19
        F.bx("Leg", (x - t / 2, -.19, 0), (x + t / 2, -.19 + t, zs), "metal", .002)
        F.bx("Back_Post", (x - t / 2, .17, 0), (x + t / 2, .17 + t, .80), "metal", .002)
        F.bx("Side_Rail", (x - t / 2, -.19 + t, zs - t), (x + t / 2, .17, zs), "metal", .002)
        F.bx("Foot_Rail", (x - t / 2, -.19 + t, .1), (x + t / 2, .17, .1 + t * .8), "metal", .002)
    for y in (-.19, .17):
        F.bx("Cross_Rail", (-.19 + t / 2, y + .002, zs - t + .002), (.19 - t / 2, y + t - .002, zs - .002), "metal", .002)
    F.bx("Back_Rail", (-.19 + t / 2, .17, .78 - t), (.19 - t / 2, .17 + t, .78), "metal", .002)
    F.soft("Seat", (.42, .41, .05), F.at((0, 0, zs + .025)), "leather", .018, 2)
    pts_o = [(x, .195 + .45 * x * x) for x in [i / 10 * .19 for i in range(-10, 11)]]
    pts_i = [(x, y - .012) for x, y in reversed(pts_o)]
    F.prism("Back_Sling", pts_o + pts_i, "Z", .58, .76, "leather", .004)
    F.colbox("Chair_Seat", (-.2, -.2, 0), (.2, .2, zs + .05), "sheet_metal")
    F.colbox("Chair_Back", (-.2, .16, zs + .05), (.2, .23, .8), "sheet_metal")


def table_sage():
    """Modern dining table: a pale ash top with rounded corners on four splayed, tapered legs and slim aprons."""
    W, D, ztop, t = 1.8, .9, .76, .032
    F.ob_box("Table_Top", (W, D, t), F.at((0, 0, ztop - t / 2)), "wood", .012, col="wood_thick", segments=2)
    zl = ztop - t
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * (W / 2 - .12), sy * (D / 2 - .10)
            tapered_leg("Leg", x, y, 0, zl, .058, .036, (sx * .03, sy * .02), col="wood_thick")
    for sy in (-1, 1):
        F.bx("Apron", (-W / 2 + .15, sy * (D / 2 - .10) - .011, zl - .08), (W / 2 - .15, sy * (D / 2 - .10) + .011, zl), "wood", .003)
    for sx in (-1, 1):
        F.bx("Apron", (sx * (W / 2 - .12) - .011, -D / 2 + .13, zl - .08), (sx * (W / 2 - .12) + .011, D / 2 - .13, zl), "wood", .003)
    # left on it: a vase of dead stems, a plate, a toppled glass and its dried spill, a few letters
    dead_plant(.15, .05, ztop, .4, .06, 5, pot="ceramic")
    F.colbox("Vase", (.08, -.02, ztop), (.22, .12, ztop + .3), "plastic")
    K.plate((-.5, -.18, ztop), .12, 0)
    K.bottle((-.45, .2, ztop), 200, toppled=True, mat="glass", h=.14)
    F.stain("Stain", -.35, .18, ztop, .1, 21)
    for k in range(3):
        F.ob_box("Letter", (.22, .11, .002), F.at((.55 + k * .03, -.1 + k * .02, ztop + .001 + k * .0021), 10 + k * 17), "paper", .0)


def table_oak():
    """Farmhouse table: a thick honey-oak top with breadboard ends, a cream-painted base with turned legs and aprons."""
    W, D, ztop, t = 1.8, .9, .77, .045
    end = .08
    F.bx("Table_Top", (-W / 2 + end, -D / 2, ztop - t), (W / 2 - end, D / 2, ztop), "wood_thick", .005, col=True, g=(1, 0, 0))
    for sx in (-1, 1):
        xa, xb = sorted((sx * (W / 2 - end), sx * W / 2))
        F.bx("Breadboard_End", (xa, -D / 2 - .005, ztop - t), (xb, D / 2 + .005, ztop), "wood_thick", .005, col=True, g=(0, 1, 0))
    F.mat("base_paint", "CreamBase", "wood_thick", "truck_paint_white", (.58, .53, .41), .6)
    zl = ztop - t
    prof = [(0, 0), (.028, 0), (.031, .03), (.024, .07), (.033, .3), (.036, .4), (.026, .47), (.038, .51), (.038, .53), (0, .53)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * (W / 2 - .14), sy * (D / 2 - .09)
            F.lathe("Leg_Turned", prof, "base_paint", 12, mtx=F.at((x, y, 0)))
            F.bx("Leg_Block", (x - .043, y - .043, .53), (x + .043, y + .043, zl), "base_paint", .004)
            F.colbox("Leg", (x - .043, y - .043, 0), (x + .043, y + .043, zl), "wood_thick")
    for sy in (-1, 1):
        y = sy * (D / 2 - .09)
        F.bx("Apron", (-W / 2 + .183, y - .012, zl - .1), (W / 2 - .183, y + .012, zl), "base_paint", .003)
    for sx in (-1, 1):
        x = sx * (W / 2 - .14)
        F.bx("Apron", (x - .012, -D / 2 + .133, zl - .1), (x + .012, D / 2 - .133, zl), "base_paint", .003)
    # a fruit bowl gone bad, a toppled jug, children's drawings
    K.bowl((.25, .05, ztop), .13, .07, "accent")
    F.mat("rotten", "RottenFruit", "plastic", albedo=(.09, .06, .03), rough=.7)
    for k, (dx, dy) in enumerate(((-.04, .02), (.04, -.03), (.0, .05), (.03, .04))):
        F.lathe("Fruit", [(0, 0), (.032, .006), (.036, .03), (.025, .055), (0, .06)], "rotten", 10,
                mtx=F.at((.25 + dx, .05 + dy, ztop + .012 + (.03 if k == 3 else 0)), k * 40, 15 * (k % 2)))
    F.lathe("Jug", [(0, 0), (.06, 0), (.065, .1), (.045, .17), (.05, .2), (0, .2)], "ceramic", 14,
            mtx=F.at((-.45, -.12, ztop + .062), 30, 0, 90) @ Matrix.Translation((0, 0, -.1)))
    F.stain("Stain", -.3, -.12, ztop, .09, 33)
    F.mat("drawing", "Drawing", "fabric", "fibercement_panel", (.62, .60, .52), .9)
    for k in range(3):
        F.ob_box("Drawing", (.297, .21, .002), F.at((-.1 + k * .07, -.22 + k * .03, ztop + .001 + k * .0021), -15 + k * 22),
                 "drawing", .0)
        F.ob_box("Drawing_Mark", (.12, .06, .0008), F.at((-.12 + k * .07, -.22 + k * .03, ztop + .0025 + k * .0021), 30 * k),
                 ("tin", "book_a", "accent")[k], .0)


def table_slate():
    """Loft table: a walnut top on two black steel U-frames joined by a stretcher."""
    W, D, ztop, t = 2.0, .9, .76, .04
    F.bx("Table_Top", (-W / 2, -D / 2, ztop - t), (W / 2, D / 2, ztop), "wood_thick", .004, col=True, g=(1, 0, 0))
    zl = ztop - t
    for sx in (-1, 1):
        x = sx * (W / 2 - .12)
        for sy in (-1, 1):
            y = sy * (D / 2 - .07)
            F.bx("Frame_Post", (x - .03, y - .01, .02), (x + .03, y + .01, zl - .03), "metal", .003)
        F.bx("Frame_Top", (x - .03, -D / 2 + .05, zl - .03), (x + .03, D / 2 - .05, zl), "metal", .003)
        F.bx("Frame_Foot", (x - .03, -D / 2 + .05, 0), (x + .03, D / 2 - .05, .02), "metal", .003)
        F.colbox("Frame", (x - .03, -D / 2 + .05, 0), (x + .03, D / 2 - .05, zl), "sheet_metal")
    F.bx("Stretcher", (-W / 2 + .15, -.015, zl - .06), (W / 2 - .15, .015, zl - .03), "metal", .003)
    # a wine bottle, glasses (one toppled), a candle burned down on a saucer, a spill
    K.bottle((.3, .08, ztop), 0, mat="glass", h=.3)
    F.colbox("Bottle", (.26, .04, ztop), (.34, .12, ztop + .3), "glass")
    K.glass_tumbler((.12, -.1, ztop))
    K.bottle((-.2, .12, ztop), 140, toppled=True, mat="glass", h=.13)
    F.stain("Stain", -.32, .1, ztop, .12, 44)
    K.plate((-.55, -.15, ztop), .08)
    F.cyl("Candle", .022, .04, (-.55, -.15, ztop + .03), "paper", "Z", 10, .003)
    F.stain("Wax", -.55, -.15, ztop + .01, .05, 45)


# ============================================================================================== living
def throw_over(x, y, z_top, w_arm, depth, hang_out, hang_in, mat_key, seed=4, floor_in=None, inner=1):
    """A throw folded over a sofa or chair arm (an arm of width w_arm centred on x); `inner` is the side (+1 / -1 in X)
    facing the seat, where the cloth stops on the seat cushion (floor_in) or after hang_in."""
    fn = F.drape_fn(w_arm / 2, depth / 2, z_top, max(hang_out, hang_in), 0, 0, .03, .008, seed)

    def g(s, t):
        px, py, pz = fn(s, t)
        if px * inner > 0:
            pz = max(pz, z_top - hang_in if floor_in is None else floor_in)
        return (x + px, y + py, pz)
    return F.sheet("Throw", mat_key, 12, 6, g, .012)


def sofa_oak():
    """A deep family sofa in faded clay: square arms, box seat cushions (one pushed askew), loose back cushions, honey
    oak bun feet, a cream knitted throw and two scatter cushions."""
    W, D = 2.2, .95
    arm, back = .2, .22
    zb, zs = .12, .44
    for sx in (-1, 1):
        for y in (-D / 2 + .08, D / 2 - .08):
            F.lathe("Bun_Foot", [(0, 0), (.035, 0), (.045, .04), (.04, .08), (.03, zb), (0, zb)], "wood", 12,
                    mtx=F.at((sx * (W / 2 - .08), y, 0)))
    F.soft("Base", (W - .02, D - .02, zs - zb - .1), F.at((0, 0, zb + (zs - zb - .1) / 2)), "fab1", .03, 2)
    for sx in (-1, 1):
        F.soft("Arm", (arm, D, .66 - zb), F.at((sx * (W / 2 - arm / 2), 0, zb + (.66 - zb) / 2)), "fab1", .05, 2)
    F.soft("Back", (W - 2 * arm + .02, back, .84 - zb), F.at((0, D / 2 - back / 2, zb + (.84 - zb) / 2)), "fab1", .06, 2)
    cw = (W - 2 * arm) / 3
    zc = zs - .1
    for k in range(3):
        x = -W / 2 + arm + cw * (k + .5)
        rz, dy = (7, -.05) if k == 2 else (0, 0)
        F.soft("Seat_Cushion", (cw - .012, D - back - .03, .17), F.at((x, -back / 2 - .01 + dy, zc + .085), rz), "fab1", .05, 2)
        F.soft("Back_Cushion", (cw - .02, .19, .38), F.at((x, D / 2 - back - .08, zc + .17 + .19), 0, -10), "fab1", .07, 2)
    F.pillow("Scatter", (.42, .14, .40), F.at((-W / 2 + arm + .25, D / 2 - back - .22, zc + .17 + .18), 15, -18), "fab3")
    F.pillow("Scatter", (.40, .13, .38), F.at((W / 2 - arm - .3, D / 2 - back - .2, zc + .17 + .17), -20, -20), "fab2")
    throw_over(-(W / 2 - arm / 2), -.05, .66 + .015, arm + .01, .55, .28, .12, "fab2", 6, floor_in=zc + .17 + .015, inner=1)
    F.colbox("Sofa_Seat", (-W / 2, -D / 2, 0), (W / 2, D / 2, zc + .17), "fabric")
    F.colbox("Sofa_Back", (-W / 2 + arm, D / 2 - back, 0), (W / 2 - arm, D / 2, .84), "fabric")
    for sx in (-1, 1):
        F.colbox("Sofa_Arm", (sx * W / 2, -D / 2, 0), (sx * (W / 2 - arm), D / 2, .66), "fabric")


def armchair_oak():
    """An exposed honey-oak frame armchair: square legs, flat arm rails, oatmeal seat cushion, a clay back cushion
    leaning on two back slats, a mustard pillow."""
    W, D = .76, .80
    zs, za = .30, .60
    t = .045
    for sx in (-1, 1):
        x = sx * (W / 2 - t / 2)
        F.bx("Front_Leg", (x - t / 2, -D / 2 + .02, 0), (x + t / 2, -D / 2 + .02 + t, za - .03), "wood_thick", .004)
        F.tube("Back_Leg", [(x, D / 2 - .04, 0), (x, D / 2 - .06, za - .03), (x, D / 2 + .02, .78)], [.024, .024, .022],
               "wood_thick", 8)
        F.bx("Arm_Rail", (x - .03, -D / 2, za - .03), (x + .03, D / 2 - .02, za), "wood_thick", .006)
        F.bx("Side_Rail", (x - .015, -D / 2 + .04, .12), (x + .015, D / 2 - .06, .17), "wood_thick", .003)
        F.bx("Seat_Rail", (x - .015, -D / 2 + .04, zs - .06), (x + .015, D / 2 - .06, zs), "wood_thick", .003)
    for y in (-D / 2 + .04, D / 2 - .08):
        F.bx("Seat_Rail", (-W / 2 + t, y, zs - .06), (W / 2 - t, y + .03, zs), "wood_thick", .003)
    def leg_y(z):
        # the raked back leg's centre line: (D/2 - .06, za - .03) -> (D/2 + .02, .78)
        z0, z1 = za - .03, .78
        return D / 2 - .06 + (z - z0) / (z1 - z0) * .08 if z > z0 else D / 2 - .04 - .02 * z / z0
    for z in (.48, .66):
        yl = leg_y(z + .03)
        F.bx("Back_Slat", (-W / 2 + .03, yl - .012, z), (W / 2 - .03, yl + .016, z + .06), "wood_thick", .004)
    F.soft("Seat_Cushion", (W - 2 * t - .01, D - .14, .12), F.at((0, -.03, zs + .06)), "fab2", .04, 2)
    F.soft("Back_Cushion", (W - 2 * t - .03, .14, .44), F.at((0, D / 2 - .165, zs + .12 + .2), 0, -16), "fab1", .06, 2)
    F.pillow("Pillow", (.36, .12, .3), F.at((.12, D / 2 - .26, zs + .12 + .15), -18, -20), "fab3")
    F.colbox("Chair_Seat", (-W / 2, -D / 2, 0), (W / 2, D / 2, zs + .12), "fabric")
    F.colbox("Chair_Back", (-W / 2, D / 2 - .2, zs + .12), (W / 2, D / 2 + .04, .8), "fabric")
    for sx in (-1, 1):
        F.colbox("Chair_Arm", (sx * W / 2, -D / 2, zs + .12), (sx * (W / 2 - .06), D / 2 - .02, za), "wood_thick")


def sofa_slate():
    """A low loft sofa in cognac leather on a black steel sled base: thin arms, two seat and two back cushions (one seat
    slashed open to its foam), a rust pillow and a charcoal throw over the back."""
    W, D = 2.1, .92
    arm, back = .12, .18
    zb, zs = .1, .40
    for sx in (-1, 1):
        x = sx * (W / 2 - .2)
        F.bx("Sled", (x - .02, -D / 2 + .05, 0), (x + .02, D / 2 - .05, .012), "metal", .003)
        for y in (-D / 2 + .06, D / 2 - .06):
            F.bx("Sled_Post", (x - .02, y - .01, .012), (x + .02, y + .01, zb), "metal", .002)
    F.soft("Base", (W - .02, D - .02, zs - zb - .08), F.at((0, 0, zb + (zs - zb - .08) / 2)), "leather", .02, 2)
    for sx in (-1, 1):
        F.soft("Arm", (arm, D, .6 - zb), F.at((sx * (W / 2 - arm / 2), 0, zb + (.6 - zb) / 2)), "leather", .03, 2)
    F.soft("Back", (W - 2 * arm + .02, back, .74 - zb), F.at((0, D / 2 - back / 2, zb + (.74 - zb) / 2)), "leather", .04, 2)
    cw = (W - 2 * arm) / 2
    zc = zs - .08
    for k in range(2):
        x = -W / 2 + arm + cw * (k + .5)
        F.soft("Seat_Cushion", (cw - .012, D - back - .03, .14), F.at((x, -back / 2 - .01, zc + .07)), "leather", .04, 2)
        F.soft("Back_Cushion", (cw - .02, .17, .34), F.at((x, D / 2 - back - .07, zc + .14 + .17), 0, -12), "leather", .06, 2)
    # the slash: a gash across the right seat cushion with yellow foam bulging out
    F.mat("foam", "Foam", "fabric", albedo=(.55, .45, .2), rough=.95)
    x = -W / 2 + arm + cw * .5
    gash = F.at((x + .02, -.1, zc + .14), 18)
    # the torn leather lips (dark edges) either side of a bulge of yellow foam
    pts = [(-.2, 0), (-.1, -.045), (.05, -.055), (.19, -.02), (.21, 0), (.08, .05), (-.08, .04)]
    F.prism("Gash", pts, "Z", -.004, .006, "dark", .002, mtx=gash)
    F.prism("Foam", [(x_ * .85, y_ * .7) for x_, y_ in pts], "Z", .0, .022, "foam", .006, mtx=gash)
    for k, (fx, fy) in enumerate(((-.05, .1), (.12, -.08), (.3, .05))):
        F.ob_box("Foam_Crumb", (.03, .025, .02), F.at((x + fx, -D / 2 - .08 + fy * .3, .01), k * 40), "foam", .008)
    F.pillow("Scatter", (.40, .13, .36), F.at((W / 2 - arm - .28, D / 2 - back - .2, zc + .14 + .17), -15, -18), "fab3")
    # a charcoal throw over the back
    fn = F.drape_fn(back / 2 + .01, .35, .74 + .014, .2, 0, 0, .03, .008, 9)
    F.sheet("Throw", "fab1", 12, 8, lambda s, t: (lambda p: (p[1] - .45, D / 2 - back / 2 + p[0], p[2]))(fn(s, t)), .01)
    F.colbox("Sofa_Seat", (-W / 2, -D / 2, 0), (W / 2, D / 2, zc + .14), "fabric")
    F.colbox("Sofa_Back", (-W / 2 + arm, D / 2 - back, 0), (W / 2 - arm, D / 2, .75), "fabric")
    for sx in (-1, 1):
        F.colbox("Sofa_Arm", (sx * W / 2, -D / 2, 0), (sx * (W / 2 - arm), D / 2, .6), "fabric")


def armchair_slate():
    """A loft sling chair: two black steel tube side loops (runner, front post, arm, back post), cognac leather seat
    and back slings and a loose seat cushion."""
    W, D = .74, .82
    zs = .36
    r = .013
    for sx in (-1, 1):
        x = sx * (W / 2 - .02)
        loop = [(x, -D / 2 + .05, r), (x, D / 2 - .08, r), (x, D / 2 - .02, .05), (x, D / 2 + .02, .76), (x, D / 2 - .03, .78),
                (x, D / 2 - .2, .56), (x, -D / 2 + .05, .56), (x, -D / 2 + .02, .52), (x, -D / 2 + .02, .04), (x, -D / 2 + .05, r)]
        F.tube("Frame_Loop", loop, r, "metal", 8)
    for y, z in ((-D / 2 + .02, .3), (D / 2 - .067, .3), (D / 2 + .012, .72)):
        F.tube("Cross_Bar", [(-W / 2 + .02, y, z), (W / 2 - .02, y, z)], .011, "metal", 8)
    # slings: a sagging seat and a raked back, as thin curved leather sheets between the frames
    # slings hang between the cross bars (resting on them), the cushion lies on the seat sling
    ztop = .3 + .011 + .008

    def seat(s, t):
        x = (s - .5) * (W - .06)
        y = -D / 2 + .02 + t * (D - .087)
        return (x, y, ztop - .06 * math.sin(math.pi * t) * (1 - (2 * s - 1) ** 2 * .3))

    def backf(s, t):
        x = (s - .5) * (W - .06)
        y = D / 2 - .067 + t * .079 + .011
        return (x, y - .03 * math.sin(math.pi * t), .30 + t * .42)
    F.sheet("Seat_Sling", "leather", 8, 8, seat, .008)
    F.sheet("Back_Sling", "leather", 8, 8, backf, .008)
    F.soft("Seat_Cushion", (W - .1, D - .26, .08), F.at((0, -.05, ztop - .05 + .04)), "leather", .03, 2)
    F.colbox("Chair_Seat", (-W / 2, -D / 2, 0), (W / 2, D / 2, zs), "fabric")
    F.colbox("Chair_Back", (-W / 2, D / 2 - .1, zs), (W / 2, D / 2 + .04, .78), "fabric")


def rug(set_key, W=2.0, L=1.4, seed=7):
    """A flat rug with a woven pattern, fringed short ends; its +X end has been kicked back over itself, showing the
    plain backing, with the tassels fallen onto the rug."""
    F.image_material("rug", "Rug_" + set_key.title(), "fabric", F.TEX / ("rug_%s.png" % set_key), .95)
    F.mat("backing", "RugBacking", "fabric", detail="fabric_ripstop.png", albedo=(.40, .34, .25), rough=.95)
    F.mat("fringe", "Fringe", "fabric", detail="fabric_ripstop.png", albedo=(.55, .52, .44), rough=.95)
    thick = .008
    flip = .3
    xf = W / 2 - flip                              # the fold line
    r = thick * .6
    rng_w = __import__("random").Random(seed)
    waves = [(rng_w.uniform(2, 5), rng_w.uniform(2, 5), rng_w.uniform(0, 6.28)) for _ in range(3)]

    def lift(x, y):
        return .0012 * (1 + sum(math.sin(a * x + b * y + c) for a, b, c in waves) / 3)

    sf = (xf + W / 2) / W                         # texture V at the fold
    # the main rug (the texture's long side, V, runs along X)
    F.sheet("Rug", "rug", 20, 14, lambda s_, t_: (-W / 2 + s_ * (xf + W / 2), (t_ - .5) * L,
                                                    thick + lift(-W / 2 + s_ * (xf + W / 2), (t_ - .5) * L)),
            thick, uv_fn=lambda s_, t_: (t_, s_ * sf))
    # the flipped end: backing up, lying on the rug, joined to it by a rolled edge along the fold
    x0f = xf - flip + math.pi * r
    F.sheet("Rug_Flap", "backing", 4, 14, lambda s_, t_: (x0f + s_ * (xf - x0f), (t_ - .5) * L, 2 * thick + .0026),
            thick)
    F.cyl("Rug_Fold", thick + .0013, L, (xf, 0, thick + .0013), "backing", "Y", 12)
    for sx in (-1, 1):
        for j in range(14):
            y = -L / 2 + .07 + j * (L - .14) / 13
            if sx < 0:
                F.bx("Fringe", (-W / 2 - .06, y - .012, 0), (-W / 2 + .004, y + .012, .004), "fringe", .001)
            else:
                # the flipped end's tassels fall from its edge onto the rug, pointing back toward the middle
                F.bx("Fringe", (x0f - .06, y - .012, thick + .0025), (x0f + .004, y + .012, thick + .0065), "fringe", .001)


def media_unit(S, set_key):
    """A low media unit with a flat TV (screen cracked) on top: A sage on pale ash legs with an open shelf, C walnut on a
    black steel frame with fluted doors."""
    if set_key == "sage":
        W, D, H, leg = 1.6, .42, .5, .14
        for sx in (-1, 1):
            for sy in (-1, 1):
                tapered_leg("Leg", sx * (W / 2 - .07), sy * (D / 2 - .06), 0, leg + .002, .04, .028, (0, 0))
        body, top_key = "front", "wood"
    else:
        W, D, H, leg = 1.8, .44, .52, .16
        for sx in (-1, 1):
            x = sx * (W / 2 - .05)
            for sy in (-1, 1):
                F.bx("Frame_Leg", (x - .015, sy * (D / 2 - .04) - .015, 0), (x + .015, sy * (D / 2 - .04) + .015, leg), "metal", .002)
            F.bx("Frame_Rail", (x - .015, -D / 2 + .025, leg - .03), (x + .015, D / 2 - .025, leg), "metal", .002)
            F.colbox("Frame", (x - .015, -D / 2 + .025, 0), (x + .015, D / 2 - .025, leg), "sheet_metal")
        body, top_key = "wood", "wood"
    zb = leg
    F.bx("Carcass_Base", (-W / 2, -D / 2, zb), (W / 2, D / 2, zb + .02), body, .003, col="wood_thin")
    F.bx("Carcass_Top", (-W / 2 - .01, -D / 2 - .01, H - .025), (W / 2 + .01, D / 2 + .01, H), top_key, .004, col="wood_thin")
    for sx in (-1, 1):
        F.bx("Carcass_Side", (sx * W / 2 - (.02 if sx > 0 else 0), -D / 2, zb + .02), (sx * W / 2 + (.02 if sx < 0 else 0), D / 2, H - .025),
             body, .003, col="wood_thin")
    F.bx("Carcass_Back", (-W / 2 + .02, D / 2 - .01, zb + .02), (W / 2 - .02, D / 2, H - .025), "inner", .001, col="wood_thin")
    ncell = 3
    cw = (W - .04) / ncell
    for k in range(1, ncell):
        x = -W / 2 + .02 + k * cw
        F.bx("Divider", (x - .009, -D / 2 + .02, zb + .02), (x + .009, D / 2 - .01, H - .025), body, .002)
    zd0, zd1 = zb + .022, H - .027
    for k in range(ncell):
        x0, x1 = -W / 2 + .02 + k * cw + .011, -W / 2 + .02 + (k + 1) * cw - .011
        if set_key == "sage" and k == 1:
            # the open middle shelf: a console box and a tangle of cable
            F.bx("Console", (-.16, -.1, zd0), (.12, .14, zd0 + .06), "dark", .008)
            F.tube("Cable", [(.12, .05, zd0 + .03), (.2, -.05, zd0 + .005), (.1, -.12, zd0 + .004), (-.05, -.15, zd0 + .004)],
                   .005, "dark", 5)
            continue
        F.bx("Door", (x0, -D / 2 - .019, zd0), (x1, -D / 2 - .001, zd1), body if set_key == "sage" else "wood", .003)
        if set_key == "slate":
            n = int((x1 - x0) / .03)
            for j in range(n):
                xx = x0 + .015 + j * (x1 - x0 - .03) / max(1, n - 1)
                F.bx("Flute", (xx - .007, -D / 2 - .027, zd0 + .02), (xx + .007, -D / 2 - .019, zd1 - .02), "wood", .003)
            F.bx("Pull", (x1 - .03, -D / 2 - .04, (zd0 + zd1) / 2 - .06), (x1 - .018, -D / 2 - .019, (zd0 + zd1) / 2 + .06), "handle", .002)
        else:
            F.bx("Pull", ((x0 + x1) / 2 - .06, -D / 2 - .032, zd1 - .03), ((x0 + x1) / 2 + .06, -D / 2 - .019, zd1 - .02), "handle", .002)
    F.colbox("Doors", (-W / 2, -D / 2 - .03, zb), (W / 2, -D / 2, H - .025), "wood_thin")
    flat_tv(-.1, .03, H, 1.0 if set_key == "sage" else 1.1, 3)
    if set_key == "sage":
        dead_plant(W / 2 - .18, 0, H, .3, .07, 8)
    else:
        F.mat("speaker", "SpeakerCloth", "fabric", detail="fabric_ripstop.png", albedo=(.04, .04, .045), rough=.9)
        F.ob_box("Speaker", (.18, .2, .32), F.at((W / 2 - .2, -.02, H + .09), 70, 0, 90), "speaker", .01)
        F.col_obox("Speaker", (.18, .2, .32), F.at((W / 2 - .2, -.02, H + .09), 70, 0, 90), "plastic")
