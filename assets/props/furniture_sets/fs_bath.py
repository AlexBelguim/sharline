"""The shared bathroom: toilet, vanity with a basin, bath with a glass screen and a shower cubicle.

The bath and the shower bring their own tiled wet-wall panels (the shower riser and the screen hinge mount on them), so
each stands alone in an alcove: back at +Y, the shower end of the bath at +X. Glass gets a 15 mm `glass` volume
(bullets pass) and a coincident `player_clip` volume (players stop), like the greenhouse.
"""
import math

from mathutils import Matrix

import fs_clutter as K
import fs_kitchen as KI
import fs_lib as F

BL = F.BL


def bath_mats():
    F.mat("ceramic", "Sanitaryware", "concrete", "truck_paint_white", (.74, .73, .70), .22)
    F.image_material("tiles", "WetWallTiles", "drywall", F.TEX / "tiles_white.png", .35, repeat=.6)
    F.mat("water", "StaleWater", "water", albedo=(.05, .06, .045), rough=.05)
    F.mat("vanity", "VanityCream", "wood_thin", "truck_paint_white", (.60, .57, .50), .55)
    F.mat("vanity_top", "VanityAsh", "wood_thin", "picket_wood_white", (.45, .34, .22), .55, grain=True)
    F.mat("bottle_a", "ShampooTeal", "plastic", albedo=(.05, .25, .24), rough=.4)
    F.mat("bottle_b", "BottleWhite", "plastic", albedo=(.6, .6, .58), rough=.4)


def glass_panel(name, lo, hi):
    F.bx(name, lo, hi, "glass", .002)
    F.colbox(name, lo, hi, "glass")
    F.colbox(name + "_Clip", lo, hi, "glass", kind="player_clip")


def toilet():
    """A close-coupled toilet: an oval pedestal bowl with stale water, the seat down and the lid up against the cistern,
    a push-button cistern, a roll dropped by the pan."""
    bath_mats()
    sy = 1.3
    yb = -.07
    prof = [(0, 0), (.11, 0), (.10, .08), (.11, .2), (.15, .3), (.18, .37), (.185, .40), (.15, .40), (.135, .36), (.09, .30),
            (.055, .265), (0, .258)]
    F.lathe("Bowl", prof, "ceramic", 24, mtx=Matrix.Translation((0, yb, 0)) @ Matrix.Scale(sy, 4, (0, 1, 0)))
    F.lathe("Water", [(0, 0), (.066, 0), (.066, .003), (0, .003)], "water", 20,
            mtx=Matrix.Translation((0, yb, .262)) @ Matrix.Scale(sy, 4, (0, 1, 0)))
    F.bx("Bowl_Back", (-.09, .11, 0), (.09, .2, .36), "ceramic", .02)
    F.ring_lathe("Seat", [(.125, .4), (.188, .4), (.19, .418), (.17, .426), (.135, .426), (.123, .415)], "ceramic", 24,
                 mtx=Matrix.Translation((0, yb, 0)) @ Matrix.Scale(sy, 4, (0, 1, 0)))
    # lid, hinged at the back of the seat and raised against the cistern
    hy, hz = yb + .19 * sy - .015, .426
    lid = Matrix.Translation((0, hy, hz)) @ Matrix.Rotation(math.radians(-95), 4, "X") @ Matrix.Translation((0, -.19 * sy + .015, 0)) @ \
        Matrix.Scale(sy, 4, (0, 1, 0))
    F.lathe("Lid", [(0, 0), (.185, 0), (.19, .012), (.17, .02), (0, .022)], "ceramic", 24, mtx=lid)
    F.bx("Cistern", (-.19, .2, .4), (.19, .36, .78), "ceramic", .015)
    F.bx("Cistern_Lid", (-.2, .19, .78), (.2, .37, .80), "ceramic", .008)
    F.cyl("Flush_Button", .022, .008, (0, .28, .804), "chrome", "Z", 16, .002)
    F.cyl("Roll", .055, .1, (0, 0, 0), "paper", "X", 14, .01, mtx=F.at((.16, -.3, .055), 25))
    F.colbox("Toilet_Pedestal", (-.12, -.22, 0), (.12, .2, .25), "concrete")
    F.colbox("Toilet_Bowl", (-.19, -.32, .25), (.19, .2, .43), "concrete")
    F.colbox("Toilet_Cistern", (-.2, .19, .38), (.2, .37, .8), "concrete")


def vanity():
    """A floor vanity: cream carcass on a recessed plinth, two doors (lootable: OPEN_DOOR_0/1), an ash top with a
    ceramic vessel basin and a tall mixer; a toothbrush cup, soap and a toppled bottle."""
    bath_mats()
    W, D, H = .6, .46, .84
    x0, x1 = -W / 2, W / 2
    yb, yf = D / 2, -D / 2 + .02
    t = .018
    pl = .09
    F.bx("Plinth", (x0, yf + .03, 0), (x1, yf + .046, pl), "dark", .002, col="wood_thin")
    for x in (x0 + .05, x1 - .05):
        F.cyl("Leg", .016, pl, (x, yb - .05, pl / 2), "dark", "Z", 8)
    F.bx("Carcass_Side", (x0, yf, pl), (x0 + t, yb, H), "vanity", .003, col=True)
    F.bx("Carcass_Side", (x1 - t, yf, pl), (x1, yb, H), "vanity", .003, col=True)
    F.bx("Carcass_Base", (x0 + t, yf, pl), (x1 - t, yb - .008, pl + t), "inner", .002, col=True)
    F.bx("Carcass_Back", (x0 + t, yb - .008, pl), (x1 - t, yb, H), "inner", .001, col=True)
    zs = .46
    F.bx("Shelf", (x0 + t + .001, yf + .02, zs), (x1 - t - .001, yb - .009, zs + t), "inner", .002, col="wood_thin")
    F.bx("Top", (x0 - .01, -D / 2 - .01, H), (x1 + .01, yb, H + .03), "vanity_top", .004, col="wood_thin", g=(1, 0, 0))
    zt = H + .03
    F.rr_loft("Basin", .2, .16, .07, [(0, zt), (0, zt + .13), (.012, zt + .13), (.03, zt + .03), (.07, zt + .015)], "ceramic",
              4, cy=-.04)
    F.cyl("Basin_Drain", .02, .003, (0, -.04, zt + .016), "chrome", "Z", 12)
    tx, ty = 0, .17
    F.cyl("Tap_Base", .022, .03, (tx, ty, zt + .015), "chrome", "Z", 12, .003)
    F.tube("Tap", [(tx, ty, zt + .02), (tx, ty, zt + .3), (tx, ty - .05, zt + .33), (tx, ty - .16, zt + .31), (tx, ty - .17, zt + .28)],
           .012, "chrome", 8)
    F.bx("Tap_Lever", (tx + .015, ty - .01, zt + .2), (tx + .08, ty + .01, zt + .215), "chrome", .004)
    K.glass_tumbler((-.255, .17, zt))
    for k in range(2):
        F.tube("Toothbrush", [(-.26 + k * .01, .17, zt + .0065), (-.25 + k * .025, .18, zt + .19)], .004, ("bottle_a", "accent")[k], 4)
    F.ob_box("Soap", (.07, .045, .02), F.at((.24, .12, zt + .01), 15), "bottle_b", .008)
    K.bottle((.255, -.13, zt), 90, toppled=True, mat="bottle_a", h=.16)
    F.colbox("Basin", (-.2, -.2, zt), (.2, .12, zt + .13), "concrete")
    F.colbox("Tap", (-.03, .0, zt), (.03, .2, zt + .33), "sheet_metal")
    style = "slab"
    F.hinge_door(0, x0 + .002, -.0015, pl + .003, H - .004, yf - .001, .019, "vanity", "left", 12, style,
                 KI.door_handle(dict(handle="bar"), "top"))
    F.hinge_door(1, .0015, x1 - .002, pl + .003, H - .004, yf - .001, .019, "vanity", "right", 11, style,
                 KI.door_handle(dict(handle="bar"), "top"))
    BL.slot(F.R(), (0, .02, pl + t + .03), 0)
    BL.slot(F.R(), (0, .02, zs + t + .03), 1)


def bath():
    """A built-in bath in a tiled alcove: the tub with a lip and a shallow grimy floor, a front panel, tiled back and end
    walls, a mixer and a riser shower at the +X end, a hinged glass screen on the rim, a towel over the edge."""
    bath_mats()
    L, Wd = 1.7, .75
    hx, hy = L / 2, Wd / 2
    rim = .56
    for sx in (-1, 1):
        for sy in (-1, 1):
            F.cyl("Foot", .03, .045, (sx * (hx - .2), sy * (hy - .15), .0225), "dark", "Z", 8)
    F.rr_loft("Tub", hx, hy, .1, [(0, .045), (0, rim - .03), (-.018, rim - .02), (-.018, rim), (.055, rim), (.075, rim - .02),
                                  (.11, rim - .1), (.15, .16), (.19, .11)], "ceramic", 4)
    F.stain("Grime", -.1, 0, .11, .25, 17)
    F.bx("Bath_Panel", (-hx - .018, -hy - .012, 0), (hx, -hy - .001, rim - .025), "ceramic", .004, col="concrete")
    # wet walls: back (+Y) and the shower end (+X)
    F.bx("Wall_Back", (-hx - .018, hy + .018, 0), (hx + .02, hy + .036, 1.95), "tiles", .002, col="drywall")
    F.bx("Wall_End", (hx + .02, -hy - .02, 0), (hx + .038, hy + .036, 1.95), "tiles", .002, col="drywall")
    # tub collision: floor and four walls (you can stand in it)
    F.colbox("Tub_Floor", (-hx, -hy, 0), (hx, hy, .11), "concrete")
    for y0, y1 in ((-hy - .02, -hy + .07), (hy - .07, hy + .02)):
        F.colbox("Tub_Wall", (-hx, y0, .11), (hx, y1, rim), "concrete")
    for x0, x1 in ((-hx - .02, -hx + .07), (hx - .07, hx + .02)):
        F.colbox("Tub_Wall", (x0, -hy + .07, .11), (x1, hy - .07, rim), "concrete")
    # mixer on the rim at the +X end, a riser rail and head on the back wall
    tx = hx - .1
    F.cyl("Mixer", .025, .06, (tx, .15, rim + .03), "chrome", "Z", 12, .004)
    F.tube("Spout", [(tx, .15, rim + .05), (tx - .08, .15, rim + .06), (tx - .12, .15, rim + .04)], .014, "chrome", 8)
    F.tube("Riser", [(tx - .2, hy + .018 - .03, 1.0), (tx - .2, hy + .018 - .03, 1.85)], .011, "chrome", 8)
    for z in (1.0, 1.85):
        F.bx("Riser_Bracket", (tx - .215, hy - .025, z - .015), (tx - .185, hy + .018, z + .015), "chrome", .003)
    F.cyl("Shower_Head", .06, .025, (tx - .2, hy - .08, 1.86), "chrome", "Z", 16, .004)
    F.tube("Shower_Arm", [(tx - .2, hy - .012, 1.84), (tx - .2, hy - .08, 1.86)], .01, "chrome", 6)
    F.tube("Hose", [(tx, .15, rim + .05), (tx - .05, .25, rim + .25), (tx - .15, hy - .04, 1.1), (tx - .2, hy - .02, 1.4)], .008,
           "chrome", 6)
    # glass screen on the rim along the front edge, hinged on the end wall, swung slightly in
    sx0 = hx + .02
    m = Matrix.Translation((sx0, -hy + .03, rim)) @ Matrix.Rotation(math.radians(-8), 4, "Z")
    F.ob_box("Screen", (.8, .01, 1.38), m @ Matrix.Translation((-.4, 0, .69)), "glass", .002)
    F.col_obox("Screen", (.8, .016, 1.38), m @ Matrix.Translation((-.4, 0, .69)), "glass")
    co = F.col_obox("Screen_Clip", (.8, .016, 1.38), m @ Matrix.Translation((-.4, 0, .69)), "glass")
    co["kind"] = "player_clip"
    F.ob_box("Screen_Hinge", (.025, .03, .3), m @ Matrix.Translation((-.0125, 0, .2)), "chrome", .004)
    F.ob_box("Screen_Hinge", (.025, .03, .3), m @ Matrix.Translation((-.0125, 0, 1.1)), "chrome", .004)
    # a towel over the front edge, a toppled bottle on the rim
    fn = F.drape_fn(.04, .25, rim + .014, .3, 0, 0, .025, .006, 3)

    def towel(s, t):
        p0, p1, p2 = fn(s, t)
        if p0 > 0:
            p2 = max(p2, rim - .025)            # inside the tub it only lips over the rim (the wall slopes in)
        return (p1 - .35, -hy + .015 + p0, max(p2, .02))
    F.sheet("Towel", "fab3", 8, 8, towel, .012)
    K.bottle((-hx + .12, hy - .02, rim), 10, toppled=True, mat="bottle_a", h=.2)
    K.bottle((-hx + .25, hy - .03, rim), 0, mat="bottle_b", h=.18)


def shower():
    """A 0.9 m shower cubicle: a stone tray, tiled back and side walls, a fixed glass side, a glass front with its door
    left open, a riser rail and head, a mixer valve; a toppled bottle by the drain."""
    bath_mats()
    h = .45
    F.rr_loft("Tray", h, h, .03, [(0, 0), (0, .045), (.03, .045), (.05, .035), (.08, .025)], "ceramic", 3)
    F.cyl("Drain", .05, .004, (0, 0, .027), "chrome", "Z", 16)
    F.stain("Grime", 0, 0, .029, .09, 5)
    F.colbox("Tray", (-h, -h, 0), (h, h, .04), "concrete")
    F.bx("Wall_Back", (-h, h, 0), (h + .02, h + .02, 2.0), "tiles", .002, col="drywall")
    F.bx("Wall_Side", (h, -h, 0), (h + .02, h, 2.0), "tiles", .002, col="drywall")
    # glass: a fixed panel on -X, a fixed half on -Y and the door (the other half) left swung open
    gt = .008
    glass_panel("Glass_Side", (-h, -h + .01, .045), (-h + gt, h, 1.95))
    glass_panel("Glass_Front", (.0, -h, .045), (h, -h + gt, 1.95))
    m = Matrix.Translation((0, -h, .05)) @ Matrix.Rotation(math.radians(-75), 4, "Z")
    F.ob_box("Glass_Door", (.44, gt, 1.88), m @ Matrix.Translation((-.22, -gt / 2, .94)), "glass", .002)
    F.col_obox("Glass_Door", (.44, .016, 1.88), m @ Matrix.Translation((-.22, -gt / 2, .94)), "glass")
    co = F.col_obox("Glass_Door_Clip", (.44, .016, 1.88), m @ Matrix.Translation((-.22, -gt / 2, .94)), "glass")
    co["kind"] = "player_clip"
    for lo, hi in (((-h - .004, -h, .045), (-h + gt + .004, h, .075)), ((.0, -h - .004, .045), (h, -h + gt + .004, .075)),
                   ((-h - .006, h - .03, .045), (-h + gt + .006, h, 1.95)), ((h - .03, -h - .006, .045), (h, -h + gt + .006, 1.95)),
                   ((-.012, -h - .006, .045), (.004, -h + gt + .006, 1.95))):
        F.bx("Glass_Channel", lo, hi, "chrome", .002)
    F.ob_box("Door_Handle", (.02, .024, .3), m @ Matrix.Translation((-.4, -gt / 2 - .016, 1.0)), "chrome", .006)
    F.tube("Riser", [(.2, h - .03, .9), (.2, h - .03, 1.9)], .011, "chrome", 8)
    for z in (.9, 1.9):
        F.bx("Riser_Bracket", (.185, h - .03, z - .015), (.215, h, z + .015), "chrome", .003)
    F.cyl("Shower_Head", .07, .025, (.2, h - .09, 1.95), "chrome", "Z", 16, .004)
    F.tube("Shower_Arm", [(.2, h - .015, 1.92), (.2, h - .09, 1.95)], .01, "chrome", 6)
    F.cyl("Valve", .06, .03, (0, 0, 0), "chrome", "Y", 16, .004, mtx=Matrix.Translation((-.15, h - .015, 1.1)))
    F.bx("Valve_Lever", (-.16, h - .05, 1.09), (-.08, h - .035, 1.11), "chrome", .004)
    K.bottle((.15, -.1, .027), 70, toppled=True, mat="bottle_a", h=.18)
