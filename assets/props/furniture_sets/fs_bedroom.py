"""Bedroom furniture for the three sets: beds (double, single, A's kids' bed, B's bunk bed), wardrobes, dressers,
nightstands and A's bookcase. Beds have their headboard at +Y; bedding is cloth (a draped duvet, made or thrown back),
pillows and throws. Wardrobes, dressers and nightstands are lootable; set A keeps the old ids' node names
(OPEN_DOOR_0/1 + LOOT_SLOT_0/1 for the wardrobe, OPEN_DRAWER_0-2 + LOOT_SLOT_0-2 for the dresser and the nightstand).
"""
import math
import random

from mathutils import Matrix, Vector

import fs_clutter as K
import fs_kitchen as KI
import fs_lib as F

BL = F.BL


def tapered_leg(name, x, y, z0, z1, top=.055, bottom=.035, splay=(0.0, 0.0), mat="wood", col=None):
    sx, sy = splay
    ht, hb = top / 2, bottom / 2
    return F.frustum(name, (x + sx - hb, y + sy - hb, x + sx + hb, y + sy + hb), (x - ht, y - ht, x + ht, y + ht), z0, z1,
                     mat, col=col, bevel=.002)


def dead_plant(x, y, z, h=.35, pot_r=.08, seed=3, pot="accent"):
    rng = random.Random(seed)
    F.lathe("Pot", [(0, 0), (pot_r * .75, 0), (pot_r, pot_r * 1.4), (pot_r + .008, pot_r * 1.4), (pot_r + .008, pot_r * 1.5),
                    (pot_r - .01, pot_r * 1.5), (pot_r - .012, pot_r * 1.3), (0, pot_r * 1.3)], pot, 14, mtx=F.at((x, y, z)))
    F.mat("dead", "DeadStalks", "foliage_thin", albedo=(.16, .10, .045), rough=.95)
    base = Vector((x, y, z + pot_r * 1.3))
    for k in range(5):
        a = rng.uniform(0, 2 * math.pi) + k * 1.2
        d = Vector((math.cos(a), math.sin(a), 0))
        ln = h * rng.uniform(.6, 1)
        mid = base + d * ln * .15 + Vector((0, 0, ln * .6))
        tip = mid + d * ln * .35 + Vector((0, 0, ln * rng.uniform(-.25, .15)))
        F.tube("Stalk", [base, mid, tip], [.005, .004, .002], "dead", 4)


# ============================================================================================== bedding
def bedding(mw, ml, yc, ztop, made=True, pillows=2, seed=1, throw=False, duvet="duvet", hang=.2, drape_n=(18, 22),
            pillow_key="pillow", wrinkle=.014, hang_front=None):
    """A duvet over a mattress (top at ztop, centred on yc, head at +Y), pillows at the head, an optional throw across
    the foot. made: turned down at the head; otherwise thrown back diagonally (an unmade bed)."""
    head_gap = .34
    hd = (ml - head_gap) / 2
    y0 = yc - head_gap / 2
    dt = .03                                       # duvet thickness: the sheet thickens downward from ztop
    hf = hang * .9 if hang_front is None else hang_front
    # Made: a 28 cm turn-down at the head. Unmade: the duvet kicked down, folded back over its lower half and more
    # rumpled. The fold runs along a grid row of the cloth, so its edge stays clean.
    L = 2 * hd + hf
    ny = drape_n[1]
    want = hd - (.28 if made else .85 * hd)
    k = round((want + hd + hf) / L * ny)
    fold = ((0, -hd - hf + k * L / ny), (1, 0))
    if not made:
        wrinkle *= 2.2
    fn = F.drape_fn(mw / 2, hd, ztop + dt + .001, hang, hf, 0, .05, wrinkle, seed, fold=fold, fold_lift=.018, y0=y0,
                    base_lift=.004)
    F.sheet("Duvet", duvet, drape_n[0], drape_n[1], fn, dt)
    F.colbox("Bedding", (-mw / 2 - .06, yc - ml / 2 - .06, ztop - hang), (mw / 2 + .06, yc + ml / 2, ztop + .12), "fabric")
    py = yc + ml / 2 - .22
    xs = [0] if pillows == 1 else [-mw / 4, mw / 4] if pillows == 2 else [-mw / 4, mw / 4, 0]
    for k, x in enumerate(xs):
        if k == 2:
            # a scatter cushion standing between the pillows, leaning back toward the headboard
            F.pillow("Cushion", (.42, .14, .38), F.at((x, yc + ml / 2 - .1, ztop + .16), 8, -12), "fab3")
            continue
        pw = min(.6, mw * .42) if pillows >= 2 else min(.6, mw * .68)
        F.pillow("Pillow", (pw, .4, .13), F.at((x, py, ztop + .068), (-4, 6)[k % 2], 4), pillow_key, sag=.02)
    if throw:
        # across the foot, on the duvet (made) or on the kicked-down fold (unmade: two more layers and the bend)
        tz = ztop + .031 + .012 + (.0 if made else 2 * .018 + .004 + .03)
        tf = F.drape_fn(mw / 2, .22, tz, .14, 0, 0, .04, .006, seed + 5)
        F.sheet("Throw", "throw", 12, 6, lambda s, t: (lambda p: (p[0], p[1] + yc - ml / 2 + .34, p[2]))(tf(s, t)), .012)


def teddy(x, y, z):
    F.mat("teddy", "TeddyFur", "fabric", detail="fabric_soft.png", albedo=(.36, .22, .11), rough=.95)
    F.lathe("Teddy_Body", [(0, 0), (.06, .01), (.075, .06), (.06, .12), (0, .14)], "teddy", 12, mtx=F.at((x, y, z), 0, -20))
    F.lathe("Teddy_Head", [(0, 0), (.045, .01), (.055, .05), (.04, .09), (0, .1)], "teddy", 12,
            mtx=F.at((x, y + .045, z + .12), 0, -30))
    for sx in (-1, 1):
        F.cyl("Teddy_Ear", .018, .012, (0, 0, 0), "teddy", "Y", 8, mtx=F.at((x + sx * .04, y + .08, z + .21)))
        F.tube("Teddy_Arm", [(x + sx * .06, y, z + .1), (x + sx * .1, y - .05, z + .04)], .02, "teddy", 6)
        F.tube("Teddy_Leg", [(x + sx * .035, y - .02, z + .02), (x + sx * .05, y - .12, z + .015)], .024, "teddy", 6)


# ============================================================================================== beds
def bed_frame(frame, kind):
    """Build a bed frame and its mattress; returns (yc, mattress top z, mattress w, mattress l)."""
    mw, ml, mh = {"double": (1.5, 2.0, .22), "single": (.9, 2.0, .2), "kids": (.7, 1.4, .14)}[kind]
    t = .03
    iw, il = mw + .02, ml + .02
    hb = .05
    yc = -hb / 2 - (.02 if frame == "oak" else 0)
    yh = yc + il / 2
    yf = yc - il / 2
    if frame == "sage":
        zr0, zr1 = .14, .32
        for sx in (-1, 1):
            x = sx * (iw / 2 + t / 2)
            F.bx("Side_Rail", (x - t / 2, yf - t, zr0), (x + t / 2, yh, zr1), "wood", .004, col="wood_thin")
        F.bx("Foot_Rail", (-iw / 2, yf - t, zr0), (iw / 2, yf, zr1), "wood", .004, col="wood_thin")
        for sx in (-1, 1):
            for y in (yf - t / 2, yh - .03):
                tapered_leg("Leg", sx * (iw / 2 + t / 2), y, 0, zr0 + .001, .05, .035)
        zm = .28
        F.bx("Slats", (-iw / 2, yf, zm - .02), (iw / 2, yh, zm), "inner", .002)
        F.bx("Headboard_Back", (-iw / 2 - t - .03, yh, 0), (iw / 2 + t + .03, yh + hb, 1.05), "wood", .006, col="wood_thin")
        n = 5 if kind == "double" else 3
        cw = (iw + .02) / n
        for k in range(n):
            x = -iw / 2 - .01 + cw * (k + .5)
            F.soft("Headboard_Pad", (cw - .008, .06, .52), F.at((x, yh - .028, .76)), "fab1", .025, 2)
    elif frame == "oak":
        zr0, zr1 = .16, .36
        p = .075
        hx = iw / 2 + p / 2
        for sx in (-1, 1):
            F.bx("Post", (sx * hx - p / 2, yh, 0), (sx * hx + p / 2, yh + p, 1.0), "wood_thick", .006, col="wood_thick")
            F.bx("Post", (sx * hx - p / 2, yf - p, 0), (sx * hx + p / 2, yf, .62), "wood_thick", .006, col="wood_thick")
            for yy, zz in ((yh + p / 2, 1.0), (yf - p / 2, .62)):
                F.lathe("Post_Knob", [(0, 0), (.03, 0), (.036, .03), (.02, .06), (0, .065)], "wood_thick", 12,
                        mtx=F.at((sx * hx, yy, zz)))
            F.bx("Side_Rail", (sx * (iw / 2 + .015) - .015, yf, zr0), (sx * (iw / 2 + .015) + .015, yh, zr1), "wood_thick", .004,
                 col="wood_thin")
        for (y0_, y1_), ztop_, zbot in (((yh + .015, yh + .05), .95, .40), ((yf - .05, yf - .015), .57, .22)):
            F.bx("End_Rail", (-hx + p / 2, y0_, ztop_ - .07), (hx - p / 2, y1_, ztop_), "wood_thick", .004)
            F.bx("End_Rail", (-hx + p / 2, y0_, zbot), (hx - p / 2, y1_, zbot + .06), "wood_thick", .004)
            n = max(3, int((2 * hx - p) / .11))
            for k in range(n):
                x = -hx + p / 2 + (k + .5) * (2 * hx - p) / n
                F.bx("Slat", (x - .022, y0_ + .008, zbot + .06), (x + .022, y1_ - .008, ztop_ - .07), "wood", .003)
            F.colbox("End", (-hx, y0_, zbot), (hx, y1_, ztop_), "wood_thin")
        zm = .32
        F.bx("Slats", (-iw / 2, yf, zm - .02), (iw / 2, yh, zm), "inner", .002)
    elif frame == "slate":
        F.bx("Plinth", (-iw / 2 + .08, yf + .08, 0), (iw / 2 - .08, yh - .02, .1), "metal", .004, col="wood_thin")
        F.bx("Platform", (-iw / 2 - .04, yf - .04, .1), (iw / 2 + .04, yh, .3), "wood", .006, col="wood_thick")
        zm = .3
        F.bx("Headboard_Back", (-iw / 2 - .1, yh, 0), (iw / 2 + .1, yh + hb, 1.15), "wood", .006, col="wood_thin")
        for k in range(4):
            z = .42 + k * .18
            F.soft("Headboard_Pad", (iw + .16, .07, .17), F.at((0, yh - .03, z + .085)), "leather", .03, 2)
    elif frame == "metal":
        r = .018
        hx = iw / 2 + r
        for sx in (-1, 1):
            F.bx("Post", (sx * hx - r, yh, 0), (sx * hx + r, yh + 2 * r, .95), "metal", .003, col="sheet_metal")
            F.bx("Post", (sx * hx - r, yf - 2 * r, 0), (sx * hx + r, yf, .7), "metal", .003, col="sheet_metal")
            F.bx("Side_Rail", (sx * (iw / 2 + .018) - .018, yf, .28), (sx * (iw / 2 + .018) + .018, yh, .315), "metal", .003,
                 col="sheet_metal")
        for (y0_, y1_), ztop_, rails in (((yh + .004, yh + 2 * r - .004), .95, (.4, .62, .9)),
                                         ((yf - 2 * r + .004, yf - .004), .7, (.36, .66))):
            for z in rails:
                F.bx("End_Tube", (-hx + r, y0_, z - .013), (hx - r, y1_, z + .013), "metal", .003)
            for k in range(6):
                x = -hx + (k + 1) * 2 * hx / 7
                F.cyl("End_Bar", .007, rails[-1] - rails[0], (x, (y0_ + y1_) / 2, (rails[0] + rails[-1]) / 2), "metal", "Z", 6)
            F.colbox("End", (-hx, y0_, rails[0] - .013), (hx, y1_, ztop_), "sheet_metal")
        for k in range(8):
            y = yf + .1 + k * (il - .2) / 7
            F.bx("Strap", (-iw / 2, y - .02, .29), (iw / 2, y + .02, .3), "metal", .001)
        zm = .3
    else:   # kids: A's house-frame bed
        p = .05
        hx = iw / 2 + p / 2
        F.mat("kid_paint", "KidCream", "wood_thick", "truck_paint_white", (.66, .62, .52), .55)
        ys = (yf - p / 2, yh + p / 2)
        for sx in (-1, 1):
            for y in ys:
                F.bx("Post", (sx * hx - p / 2, y - p / 2, 0), (sx * hx + p / 2, y + p / 2, 1.2), "kid_paint", .005, col="wood_thick")
            F.bx("Side_Rail", (sx * hx - .015, yf, .1), (sx * hx + .015, yh, .24), "kid_paint", .004, col="wood_thin")
        apex = 1.6
        for y in ys:
            for sx in (-1, 1):
                F.tube("Rafter", [(sx * hx, y, 1.18), (0, y, apex)], .026, "kid_paint", 4)
            F.bx("Tie", (-hx, y - .02, 1.16), (hx, y + .02, 1.2), "kid_paint", .004)
        F.bx("Ridge", (-.025, ys[0] - .03, apex - .03), (.025, ys[1] + .03, apex + .02), "kid_paint", .004)
        for y in ys:
            g = [(-hx, y - .025, 1.16), (hx, y - .025, 1.16), (0, y - .025, apex), (-hx, y + .025, 1.16), (hx, y + .025, 1.16),
                 (0, y + .025, apex)]
            F.C.col_mesh("Gable", g, [(0, 2, 1), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)], "wood_thin").parent = F.R()
        F.bx("Guard_Rail", (-hx - .015, yf + .3, .38), (-hx + .015, yh - .1, .44), "kid_paint", .004, col="wood_thin")
        for y in (yf + .3, yh - .1):
            F.bx("Guard_Post", (-hx - .015, y - .015, .24), (-hx + .015, y + .015, .38), "kid_paint", .003)
        for y in ys:
            F.bx("End_Board", (-hx + p / 2, y - .012, .1), (hx - p / 2, y + .012, .55), "accent", .004, col="wood_thin")
        zm = .22
        F.bx("Slats", (-iw / 2, yf, zm - .02), (iw / 2, yh, zm), "inner", .002)
    F.soft("Mattress", (mw, ml, mh), F.at((0, yc, zm + mh / 2)), "sheet", .04, 2)
    F.colbox("Mattress", (-mw / 2, yc - ml / 2, zm - .02), (mw / 2, yc + ml / 2, zm + mh), "fabric")
    return yc, zm + mh, mw, ml


def bed(frame, kind, made, seed, throw=False, pillows=None):
    yc, ztop, mw, ml = bed_frame(frame, kind)
    pl = pillows if pillows is not None else (2 if kind == "double" else 1)
    footboard = frame in ("oak", "metal", "kids")
    bedding(mw, ml, yc, ztop, made, pl, seed, throw, "duvet", .2 if kind == "double" else .14 if kind == "single" else .08,
            (18, 22) if kind == "double" else (12, 20), hang_front=.012 if footboard else None)
    if kind == "kids":
        teddy(.12, yc + ml / 2 - .48, ztop + .035)


def bunk_bed():
    """B's bunk bed: four oak posts, two bunks, a slatted head end, ladder rungs at the foot and guard rails round the
    top bunk. The bottom bunk is unmade; the top is a bare, stained mattress with a crumpled blanket."""
    mw, ml = .9, 2.0
    iw, il = mw + .02, ml + .02
    p = .07
    hx = iw / 2 + p / 2
    yh, yf = il / 2, -il / 2
    H = 1.62
    for sx in (-1, 1):
        for y in (yf - p / 2, yh + p / 2):
            F.bx("Post", (sx * hx - p / 2, y - p / 2, 0), (sx * hx + p / 2, y + p / 2, H), "wood_thick", .006, col="wood_thick")
            F.lathe("Post_Cap", [(0, 0), (.028, 0), (.034, .025), (.018, .05), (0, .055)], "wood_thick", 10, mtx=F.at((sx * hx, y, H)))
    for zr0, zr1 in ((.16, .34), (1.02, 1.2)):
        for sx in (-1, 1):
            F.bx("Side_Rail", (sx * (iw / 2 + .015) - .015, yf, zr0), (sx * (iw / 2 + .015) + .015, yh, zr1), "wood_thick", .004,
                 col="wood_thin")
        for y0_, y1_ in ((yh, yh + .03), (yf - .03, yf)):
            F.bx("End_Rail", (-hx + p / 2, y0_, zr0), (hx - p / 2, y1_, zr1), "wood_thick", .004, col="wood_thin")
        F.bx("Slats", (-iw / 2, yf, zr1 - .04), (iw / 2, yh, zr1 - .02), "inner", .002)
    for k in range(5):
        x = -hx + p / 2 + (k + .5) * (2 * hx - p) / 5
        F.bx("Head_Slat", (x - .03, yh + .005, 1.2), (x + .03, yh + .025, 1.55), "wood", .003)
    F.bx("Head_Rail", (-hx + p / 2, yh, 1.55), (hx - p / 2, yh + .03, 1.6), "wood_thick", .004)
    for sx in (-1, 1):
        for z in (1.38, 1.52):
            F.bx("Guard_Rail", (sx * (iw / 2 + .015) - .015, yf, z), (sx * (iw / 2 + .015) + .015, yh, z + .05), "wood_thick", .004,
                 col="wood_thin")
    for z in (.5, .72, .94, 1.38, 1.55):
        F.cyl("Rung", .016, 2 * hx - p, (0, yf - p / 2, z), "wood_thick", "X", 10)
    F.colbox("Ladder", (-hx, yf - p, .45), (hx, yf, 1.6), "wood_thin")
    F.soft("Mattress", (mw, ml, .18), F.at((0, 0, .32 + .09)), "sheet", .04, 2)
    bedding(mw, ml, 0, .5, False, 1, 4, False, "fab1", .14, (12, 20), hang_front=.012)
    F.soft("Mattress_Top", (mw, ml, .16), F.at((0, 0, 1.18 + .08)), "mattress", .04, 2)
    F.stain("Mattress_Stain", .1, -.3, 1.34, .16, 12)
    F.colbox("Mattress", (-mw / 2, -ml / 2, .3), (mw / 2, ml / 2, .5), "fabric")
    F.colbox("Mattress_Top", (-mw / 2, -ml / 2, 1.16), (mw / 2, ml / 2, 1.34), "fabric")
    cb = F.drape_fn(.32, .4, 1.34 + .019, .06, .04, .04, .03, .035, 8)
    F.sheet("Blanket", "fab2", 10, 10, lambda s, t: (lambda q: (q[0] - .1, q[1] + .35, q[2]))(cb(s, t)), .015)
    F.pillow("Pillow", (.55, .36, .12), F.at((.05, ml / 2 - .25, 1.41), 12, 5), "pillow", sag=.02)


# ============================================================================================== wardrobes
def garment(x, z_rail, kind, mat_key, d=.56, rz=0.0):
    """A garment on a hanger hanging from a rail along X at z_rail (thin in X, its width across the depth)."""
    w = d * .62
    ln = {"shirt": .7, "coat": 1.0, "dress": 1.05}[kind]
    zt = z_rail - .06
    if kind == "dress":
        pts = [(-w * .35, 0), (w * .35, 0), (w * .2, ln * .6), (w * .25, ln * .9), (w * .1, ln), (-w * .1, ln), (-w * .25, ln * .9),
               (-w * .2, ln * .6)]
    else:
        pts = [(-w / 2, 0), (w / 2, 0), (w / 2, ln * .82), (w * .3, ln * .97), (w * .08, ln), (-w * .08, ln), (-w * .3, ln * .97),
               (-w / 2, ln * .82)]
    m = F.at((x, 0, zt - ln), rz)
    F.prism("Garment", pts, "X", -.022, .022, mat_key, .006, mtx=m)
    F.tube("Hanger", [m @ Vector(p) for p in ((0, -w * .42, ln - .01), (0, 0, ln + .045), (0, w * .42, ln - .01), (0, -w * .42, ln - .01))],
           .004, "chrome", 4)
    F.tube("Hook", [m @ Vector(p) for p in ((0, 0, ln + .045), (0, 0, ln + .07), (0, -.012, ln + .082))], .003, "chrome", 4)


def wardrobe_handle(S):
    kind = S["handle"]

    def fn(ob, w, h, t, sx):
        z = h * .5 + .05
        if kind == "bar":
            F.bar_pull(ob, sx * (w - .05), -t, z, .3, vertical=True)
        elif kind == "knob":
            F.knob(ob, sx * (w - .045), -t, z)
        else:
            F.bar_pull(ob, sx * (w - .04), -t, z, .5, vertical=True, thick=.016, depth=.024)
    return fn


def wardrobe(S, key, W, D, H):
    """Wardrobes: a carcass, two full-height doors (OPEN_DOOR_0 left, OPEN_DOOR_1 right), a hat shelf with folded
    clothes, a hanging rail with garments, a shoe box and a dropped jumper. B adds a drawer under the doors and a cornice;
    C stands on black steel legs."""
    t = .02
    if key == "sage":
        zb = .08
        F.bx("Plinth", (-W / 2 + .04, -D / 2 + .05, 0), (W / 2 - .04, D / 2 - .03, zb), "wood", .003, col="wood_thin")
        body, door_z1 = "carcass", H - .004
    elif key == "oak":
        zb = .1
        for sx in (-1, 1):
            for sy in (-1, 1):
                F.bx("Foot", (sx * (W / 2 - .06) - .04, sy * (D / 2 - .06) - .04, 0),
                     (sx * (W / 2 - .06) + .04, sy * (D / 2 - .06) + .04, zb), "wood_thick", .006)
        F.colbox("Feet", (-W / 2 + .02, -D / 2 + .02, 0), (W / 2 - .02, D / 2 - .02, zb), "wood_thick")
        body, door_z1 = "wood", H - .004
    else:
        zb = .14
        for sx in (-1, 1):
            for sy in (-1, 1):
                F.bx("Leg", (sx * (W / 2 - .05) - .015, sy * (D / 2 - .05) - .015, 0),
                     (sx * (W / 2 - .05) + .015, sy * (D / 2 - .05) + .015, zb), "metal", .002, col="sheet_metal")
        body, door_z1 = "carcass", H - .004
    F.bx("Carcass_Side", (-W / 2, -D / 2, zb), (-W / 2 + t, D / 2, H), body, .003, col=True)
    F.bx("Carcass_Side", (W / 2 - t, -D / 2, zb), (W / 2, D / 2, H), body, .003, col=True)
    F.bx("Carcass_Base", (-W / 2 + t, -D / 2, zb), (W / 2 - t, D / 2 - .01, zb + t), "inner", .002, col=True)
    F.bx("Carcass_Top", (-W / 2 + t, -D / 2, H - t), (W / 2 - t, D / 2 - .01, H), body, .002, col=True)
    F.bx("Carcass_Back", (-W / 2 + t, D / 2 - .01, zb), (W / 2 - t, D / 2, H - t), "inner", .001, col=True)
    if key == "oak":
        F.bx("Cornice", (-W / 2 - .035, -D / 2 - .045, H), (W / 2 + .035, D / 2 + .01, H + .04), "wood_thick", .006)
        F.bx("Cornice_Cove", (-W / 2 - .018, -D / 2 - .028, H + .04), (W / 2 + .018, D / 2, H + .07), "wood_thick", .01)
    if key == "slate":
        F.bx("Top_Cap", (-W / 2 - .01, -D / 2 - .03, H), (W / 2 + .01, D / 2 + .005, H + .025), "wood_thick", .004)
    zd0 = zb + .004
    zdrawer = None
    floor = zb + t
    if key == "oak":
        zdrawer = (zb + .004, zb + .2)
        zd0 = zb + .206
        F.bx("Mid_Floor", (-W / 2 + t, -D / 2, zb + .2), (W / 2 - t, D / 2 - .01, zb + .22), "inner", .002, col="wood_thin")
        floor = zb + .22
    hs = H - .3
    F.bx("Hat_Shelf", (-W / 2 + t, -D / 2 + .03, hs), (W / 2 - t, D / 2 - .01, hs + .02), "inner", .002, col="wood_thin")
    F.tube("Rail", [(-W / 2 + t, 0, hs - .05), (W / 2 - t, 0, hs - .05)], .012, "chrome", 10)
    rng = random.Random(len(key) + int(W * 10))
    kinds = ["coat", "shirt", "shirt", "dress", "shirt", "coat"]
    mats = ["fab1", "fab2", "fab3", "duvet", "sheet", "fab1"]
    n = max(3, int((W - .2) / .19))
    for k in range(n):
        x = -W / 2 + .12 + k * (W - .24) / max(1, n - 1)
        if k == n // 2:
            continue                                   # a gap: a hanger with its garment gone
        garment(x, hs - .05, kinds[k % 6], mats[k % 6], D, rng.uniform(-8, 8))
    K.box_pack((W / 2 - .25, -.05, floor), (.32, .2, .12), 4, "cardboard")
    F.ob_box("Jumper", (.34, .3, .07), F.at((-W / 2 + .3, -.08, floor + .035), 25), "fab3", .03, segments=2)
    for k in range(3):
        F.ob_box("Folded", (.3, .26, .05), F.at((-W / 2 + .3 + k * .02, 0, hs + .02 + .025 + k * .05), k * 5),
                 ("fab2", "fab1", "sheet")[k], .015, segments=2)
    style = S["door"]
    F.hinge_door(0, -W / 2 + .002, -.0015, zd0, door_z1, -D / 2 - .001, .02, "front", "left", 11.5, style, wardrobe_handle(S))
    F.hinge_door(1, .0015, W / 2 - .002, zd0, door_z1, -D / 2 - .001, .02, "front", "right", 13, style, wardrobe_handle(S))
    BL.slot(F.R(), (0, -.05, floor + .05), 0)
    BL.slot(F.R(), (W / 4, -.05, hs + .07), 1)
    if zdrawer:
        F.drawer(0, -W / 2 + .002, W / 2 - .002, zdrawer[0], zdrawer[1], -D / 2 - .001, .02, D - .05, "wood", "inner", .04,
                 KI.drawer_handle(S), "slab", box_x0=-W / 2 + t, box_x1=W / 2 - t, floor_z=zb + t + .002, slot=2)


# ============================================================================================== chests of drawers
def chest(S, key, W, D, H, layout, legs, seed=1, clutter=None):
    """Dressers and nightstands: a carcass on legs, a top, drawers by layout [(column widths as fractions, row
    weight), ...] from the top down, each OPEN_DRAWER_n ajar 3-5 cm with LOOT_SLOT_n; an optional open shelf below.
    legs: (kind, height) with kind tapered | bun | frame."""
    kind, zl = legs
    t = .02
    if kind == "tapered":
        for sx in (-1, 1):
            for sy in (-1, 1):
                tapered_leg("Leg", sx * (W / 2 - .05), sy * (D / 2 - .05), 0, zl + .001, .04, .026, (sx * .015, sy * .01),
                            col="wood_thick")
    elif kind == "bun":
        for sx in (-1, 1):
            for sy in (-1, 1):
                F.lathe("Bun_Foot", [(0, 0), (.025, 0), (.035, .03), (.03, zl - .01), (.035, zl), (0, zl)], "wood_thick", 12,
                        mtx=F.at((sx * (W / 2 - .06), sy * (D / 2 - .06), 0)))
        F.colbox("Feet", (-W / 2 + .02, -D / 2 + .02, 0), (W / 2 - .02, D / 2 - .02, zl), "wood_thick")
    else:
        r = .015
        for sx in (-1, 1):
            for sy in (-1, 1):
                F.bx("Leg", (sx * (W / 2 - .03) - r, sy * (D / 2 - .03) - r, 0), (sx * (W / 2 - .03) + r, sy * (D / 2 - .03) + r, zl),
                     "metal", .002, col="sheet_metal")
            F.bx("Frame_Rail", (sx * (W / 2 - .03) - r, -D / 2 + .03 + r, zl - .03), (sx * (W / 2 - .03) + r, D / 2 - .03 - r, zl),
                 "metal", .002)
        for sy in (-1, 1):
            F.bx("Frame_Rail", (-W / 2 + .03 + r, sy * (D / 2 - .03) - r, zl - .03), (W / 2 - .03 - r, sy * (D / 2 - .03) + r, zl),
                 "metal", .002)
        if zl > .2:
            for sx in (-1, 1):
                F.bx("Shelf_Rail", (sx * (W / 2 - .03) - r, -D / 2 + .03 + r, .08), (sx * (W / 2 - .03) + r, D / 2 - .03 - r, .1),
                     "metal", .002)
            F.bx("Low_Shelf", (-W / 2 + .03 + r, -D / 2 + .03 - r, .1), (W / 2 - .03 - r, D / 2 - .03 + r, .12), "wood", .003,
                 col="wood_thin")
    body = {"sage": "carcass", "oak": "wood", "slate": "wood"}[key]
    top_key = {"sage": "wood", "oak": "wood_thick", "slate": "wood_thick"}[key]
    front = {"sage": "front", "oak": "wood", "slate": "wood"}[key]
    zt = H - .025
    F.bx("Carcass_Side", (-W / 2, -D / 2, zl), (-W / 2 + t, D / 2, zt), body, .003, col=True)
    F.bx("Carcass_Side", (W / 2 - t, -D / 2, zl), (W / 2, D / 2, zt), body, .003, col=True)
    F.bx("Carcass_Base", (-W / 2 + t, -D / 2, zl), (W / 2 - t, D / 2 - .008, zl + t), "inner", .002, col=True)
    F.bx("Carcass_Back", (-W / 2 + t, D / 2 - .008, zl), (W / 2 - t, D / 2, zt), "inner", .001, col=True)
    F.bx("Top", (-W / 2 - .015, -D / 2 - .02, zt), (W / 2 + .015, D / 2 + .005, H), top_key, .004, col="wood_thin")
    za, zb_ = zl + .003, zt - .004
    g = .004
    weights = [r[1] for r in layout]
    total = zb_ - za - g * (len(layout) - 1)
    z = zb_
    n = 0
    rng = random.Random(seed)
    depth = D - .04
    for cols, wgt in layout:
        h = total * wgt / sum(weights)
        z0, z1 = z - h, z
        if cols is None:
            # an open shelf instead of drawers (on the carcass base when it is the bottom row)
            if z0 > zl + t + .01:
                F.bx("Shelf", (-W / 2 + t, -D / 2, z0 - .002), (W / 2 - t, D / 2 - .008, z0 + .016), "inner", .002, col="wood_thin")
            z = z0 - g
            continue
        xs = [-W / 2 + .002]
        for c in cols:
            xs.append(xs[-1] + c * (W - .004))
        for c in range(len(cols)):
            x0 = xs[c] + (.0015 if c else 0)
            x1 = xs[c + 1] - (.0015 if c < len(cols) - 1 else 0)
            if c > 0:
                F.bx("Divider", (xs[c] - .009, -D / 2, z0), (xs[c] + .009, D / 2 - .008, z1), "inner", .002)
            bx0 = -W / 2 + t if c == 0 else xs[c] + .009
            bx1 = W / 2 - t if c == len(cols) - 1 else xs[c + 1] - .009
            F.drawer(n, x0, x1, z0, z1, -D / 2 - .001, .02, depth, front, "inner", round(rng.uniform(.032, .048), 3),
                     KI.drawer_handle(S), "shaker" if key == "oak" and h > .15 else "slab", box_x0=bx0, box_x1=bx1)
            n += 1
        z = z0 - g
    if clutter:
        clutter(H)


def nightstand_clutter(H):
    K.glass_tumbler((.1, .05, H))
    F.ob_box("Clock", (.1, .05, .08), F.at((-.1, .06, H + .04), 15), "dark", .01)
    F.ob_box("Clock_Face", (.07, .002, .05), F.at((-.1, .06, H + .04), 15) @ Matrix.Translation((0, -.026, 0)), "paper", .0)


def nightstand_clutter_oak(H):
    K.book((-.06, .02, H), (.15, .22, .03), 80, 0, 0, "book_b")
    K.mug((.12, .06, H), 120, "accent")


def nightstand_clutter_slate(H):
    for k in range(2):
        K.book((-.05 + k * .01, .03, H + k * .025), (.16, .23, .024), 95 + k * 9, 0, 0, ("book_d", "book_c")[k])
    K.glass_tumbler((.13, -.05, H))


def dresser_clutter_sage(H):
    F.mat("mirror", "Mirror", "sheet_metal", albedo=(.55, .58, .6), rough=.05, metal=1.0)
    m = F.at((-.25, .12, H), 8)
    F.ob_box("Mirror_Base", (.32, .14, .03), m @ Matrix.Translation((0, 0, .015)), "wood", .006)
    tilt = m @ Matrix.Translation((0, .02, .03)) @ Matrix.Rotation(math.radians(-8), 4, "X")
    F.ob_box("Mirror_Frame", (.36, .025, .5), tilt @ Matrix.Translation((0, 0, .25)), "wood", .008)
    F.ob_box("Mirror_Glass", (.31, .004, .45), tilt @ Matrix.Translation((0, -.0135, .25)), "mirror", .0)
    F.ob_box("Jewel_Box", (.16, .1, .06), F.at((.25, .05, H + .03), -10), "accent", .006)
    F.ob_box("Jewel_Lid", (.16, .1, .012), F.at((.25, .05, H + .06), -10) @ Matrix.Translation((0, .046, -.004)) @
             Matrix.Rotation(math.radians(-100), 4, "X") @ Matrix.Translation((0, -.05, .006)), "accent", .004)
    F.col_obox("Mirror", (.36, .14, .55), m @ Matrix.Translation((0, .0, .275)), "glass")
    K.bottle((.42, -.08, H), 60, toppled=True, mat="glass", h=.12)
    F.ob_box("Photo_Frame", (.14, .18, .015), F.at((.05, -.1, H + .0075), 20), "wood", .004)


def dresser_clutter_oak(H):
    K.jar((-.3, .08, H), .05, .11)
    F.ob_box("Doily", (.3, .3, .002), F.at((.15, .05, H + .001), 45), "paper", .0)
    K.bowl((.15, .05, H + .002), .08, .05, "accent")
    F.ob_box("Photo_Frame", (.14, .18, .015), F.at((-.05, -.1, H + .0075), -25), "wood_dark", .004)


def dresser_clutter_slate(H):
    for k in range(3):
        K.book((-.35 + k * .005, .05, H + k * .028), (.24, .17, .026), 90 + k * 7, 0, 0, ("book_d", "book_b", "book_c")[k])
    K.bottle((.3, .05, H), 0, mat="glass", h=.3)
    F.colbox("Bottle", (.26, .01, H), (.34, .09, H + .3), "glass")
    K.glass_tumbler((.15, -.05, H))


# ============================================================================================== bookcase
def bookcase():
    """A's bookcase: pale ash sides and top, a sage back, five shelves of books (upright, leaning, toppled stacks), a dead
    plant, a photo frame and a carton."""
    W, D, H = 1.3, .36, 1.9
    t = .022
    F.bx("Side", (-W / 2, -D / 2, 0), (-W / 2 + t, D / 2, H), "wood", .003, col=True)
    F.bx("Side", (W / 2 - t, -D / 2, 0), (W / 2, D / 2, H), "wood", .003, col=True)
    F.bx("Top", (-W / 2 + t, -D / 2, H - t), (W / 2 - t, D / 2, H), "wood", .003, col=True)
    F.bx("Plinth", (-W / 2 + t, -D / 2 + .02, 0), (W / 2 - t, -D / 2 + .04, .07), "wood", .002)
    F.bx("Back", (-W / 2 + t, D / 2 - .012, 0), (W / 2 - t, D / 2, H - t), "front", .001, col=True)
    zs = [.07, .43, .79, 1.15, 1.51]
    for z in zs:
        F.bx("Shelf", (-W / 2 + t, -D / 2, z), (W / 2 - t, D / 2 - .012, z + t), "wood", .002, col="wood_thin")
    rng = random.Random(63)
    books = ("book_a", "book_b", "book_c", "book_d")
    for i, z in enumerate(zs):
        zt = z + t
        top = (zs[i + 1] if i + 1 < len(zs) else H - t) - .012
        x = -W / 2 + t + .008
        while x < W / 2 - t - .1:
            r = rng.random()
            room = W / 2 - t - .01 - x
            if r < .1 and i in (1, 3) and room > .2:
                dead_plant(x + .08, 0, zt, min(.25, top - zt - .12), .065, i)
                x += .18
            elif r < .2 and room > .26:
                for k in range(rng.randint(2, 4)):
                    K.book((x + .12, -.02, zt + k * .031), (.22, .16, .03), rng.uniform(-6, 6) + 90, 0, 0, rng.choice(books),
                           bevel=0)
                x += .26
            elif r < .26 and i == 4 and room > .32:
                K.box_pack((x + .15, 0, zt), (.28, .24, min(.22, top - zt - .02)), 3, "cardboard")
                x += .32
            else:
                n = rng.randint(4, 9)
                prev_h = None
                for k in range(n):
                    bw = rng.uniform(.025, .045)
                    bh = min(top - zt - .01, rng.uniform(.19, .28))
                    lean = rng.uniform(12, 20) if (k == n - 1 and k > 0 and rng.random() < .55) else 0
                    a = math.radians(lean)
                    if lean:
                        # it tips onto its left neighbour, pivoting on its bottom-left edge: the edge sits out from the
                        # neighbour so the book's face rests on the neighbour's top corner (or its side)
                        xp = x + (prev_h * math.tan(a) if bh * math.cos(a) >= prev_h else bh * math.sin(a))
                    else:
                        xp = x
                    if xp + bw * math.cos(a) > W / 2 - t - .006:
                        break
                    K.book((xp + bw / 2 * math.cos(a), -.03, zt + bw / 2 * math.sin(a)), (bw, rng.uniform(.15, .2), bh), 0, 0, -lean,
                           rng.choice(books), bevel=0)
                    x = xp + bw * math.cos(a) + .002
                    prev_h = bh
                x += rng.uniform(.03, .08)
    F.ob_box("Photo_Frame", (.13, .02, .17), F.at((W / 2 - .2, .06, zs[2] + t + .085), -12, -8), "wood_dark", .004)
