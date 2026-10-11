"""The resting space: lounge (2), galley (3), bunk (4) and the head (5) (LAYOUT.md section 2).

Built-in ship furniture is procedural; the galley units, the fridge, the armchair, the rug, the dresser and the
bathroom fixtures are reused from the v3 furniture sets (oak set B, shared bath), closed and without stains: Rain's
ship is looked after.
"""
import math

from mathutils import Matrix, Vector

import ship_dressing as D
from ship_lib import (T, box, col_box, cylinder, frame, lathe, light, look_at, prop, ring, room, rr_ring, rrect, slab,
                      socket, tube, wall_frame)
from ship_shell import H, wall
from ship_cockpit import screen_extras


def rotY(a):
    return Matrix.Rotation(math.radians(a), 4, "Y")


def rotX(a):
    return Matrix.Rotation(math.radians(a), 4, "X")


# ============================================================================================== lounge
BENCH_Y = (6.7, 11.3)
SEATS = [6.7 + 1.15 * (k + .5) for k in range(4)]


def lounge():
    room("lounge")
    x0, x1 = 4.2, 4.98
    y0, y1 = BENCH_Y
    # the built-in bench under the long window: slate base, wood front panels with vents, cushions
    box("slate", (x0 + .02, y0, 0), (x1, y1, .08), bevel=.01)
    box("slate", (x0, y0, .08), (x1, y1, .36), bevel=.02)
    M = wall_frame((x0, 0, 0), (-1, 0, 0))                    # u = -Y
    for y in SEATS:
        slab("wood", rrect(-y - .53, -y + .53, .11, .33, .04, 3), 0, .02, M, bevel=.006, grain=None)
        for k in range(3):
            box("slate_d", (-y - .22, .02, .17 + k * .045), (-y + .22, .03, .19 + k * .045), M)
    backs = ["fab_clay", "fab_sage", "fab_clay", "fab_sage"]
    for k, y in enumerate(SEATS):
        box("fab_sage", (x0 + .02, y - .57, .36), (x1 - .16, y + .57, .52), bevel=.05, segs=2)
        Mb = T(x1 - .1, y, .5) @ rotY(9)
        box(backs[k], (-.09, -.56, 0), (.09, .56, .44), Mb, bevel=.05, segs=2)
    col_box("lounge_bench", (x0, y0, 0), (x1, y1, .52), "fabric")
    col_box("lounge_bench_back", (x1 - .2, y0, .52), (x1, y1, .95), "fabric")
    # throw pillows and a folded blanket
    for y, key, lean in ((7.55, "fab_cream", 18), (9.0, "fab_honey", 22), (10.2, "fab_sage_d", 16)):
        Mp = T(x1 - .3, y, .5) @ rotY(lean) @ Matrix.Rotation(math.radians(8), 4, "X")
        box(key, (-.06, -.19, 0), (.06, .19, .36), Mp, bevel=.05, segs=3)
    D.blanket_fold((x0 + .3, 11.0, .52), .42, .36, .1, "fab_clay", "fab_cream", yaw=8)
    # end cabinets with a plant and a lamp
    for ya, yb in ((6.12, 6.66), (11.34, 11.88)):
        box("wood", (4.4, ya, 0), (x1, yb, .62), bevel=.02, grain=2)
        box("wood_dark", (4.38, ya - .01, .62), (x1, yb + .01, .66), bevel=.01)
        Mc = wall_frame((4.4, 0, 0), (-1, 0, 0))
        slab("paint_sage", rrect(-yb + .05, -ya - .05, .08, .55, .04, 3), 0, .02, Mc, bevel=.006)
        box("steel", (4.37, (ya + yb) / 2 - .06, .45), (4.38, (ya + yb) / 2 + .06, .47))
        col_box("lounge_endcab_%d" % int(ya * 10), (4.38, ya, 0), (x1, yb, .66), "wood_thin")
    D.potted_plant((4.7, 6.39, .66), "lounge_cabinet_plant", size=1.1)
    lamp((4.7, 11.61, .66))
    # pedestal coffee table, rug, mugs, a book and a small plant
    prop("rug_oak", (3.3, 9.0, 0), yaw=90, collide=False)
    tx, ty = 3.42, 9.0
    cylinder("slate", (tx, ty, 0), .3, .03, seg=24, bevel=.01)
    cylinder("slate", (tx, ty, .03), .07, .38, seg=14)
    Mt = frame((0, 0, .41), (1, 0, 0), (0, 0, 1))
    top = rrect(tx - .34, tx + .34, ty - .6, ty + .6, .14, 5)
    slab("wood", top, 0, .05, Mt, bevel=.012, segs=2)
    rr_ring("slate", tx - .34, tx + .34, ty - .6, ty + .6, .14, .03, -.01, .045, Mt)
    col_box("lounge_table", (tx - .37, ty - .63, 0), (tx + .37, ty + .63, .46), "wood_thick")
    D.mug((tx - .1, ty - .32, .46), "paint_clay")
    D.mug((tx + .12, ty + .05, .46), "paint_cream_l")
    box("fab_clay", (tx - .2, ty + .2, .46), (tx + .05, ty + .38, .495), bevel=.004)        # two books, stacked
    box("fab_cream", (tx - .18, ty + .21, .495), (tx + .03, ty + .37, .52), bevel=.004)
    D.potted_plant((tx + .15, ty + .38, .46), "lounge_table_plant", size=.5)
    # armchair and a floor lamp by the aisle wall
    prop("armchair_oak", (1.78, 10.45, 0), yaw=90)
    prop("floor_lamp_oak", (1.42, 11.58, 0), yaw=0)
    # shelves on the aisle wall: books, jars, a plant
    Ms = wall_frame((1.06, 0, 0), (1, 0, 0))                  # u = +Y
    for z in (1.28, 1.7):
        box("wood", (9.3, 0, z - .035), (11.55, .26, z), Ms, bevel=.008, grain=0)
        for u in (9.45, 11.4):
            box("slate", (u - .015, 0, z - .16), (u + .015, .22, z - .035), Ms, bevel=.004)
    D.books(Ms @ Vector((9.5, .13, 1.28)), Ms.to_3x3().col[0], n=7, seed=11)
    D.books(Ms @ Vector((10.5, .13, 1.7)), Ms.to_3x3().col[0], n=5, seed=12)
    D.jar(tuple(Ms @ Vector((11.2, .13, 1.28))), fill="paint_clay")
    D.jar(tuple(Ms @ Vector((11.05, .13, 1.28))), h=.09, fill="paint_sage")
    D.potted_plant(Ms @ Vector((9.75, .13, 1.7)), "lounge_shelf_plant", size=.6)
    D.wall_vine(Ms @ Vector((9.75, .16, 1.75)), "lounge_shelf_vine", .3, .7)
    # sideboard against the front wall with a photo frame and a plant
    box("wood", (1.35, 6.08, 0), (3.1, 6.5, .78), bevel=.02, grain=0)
    box("wood_dark", (1.33, 6.07, .78), (3.12, 6.52, .82), bevel=.01)
    Mf = wall_frame((0, 6.5, 0), (0, 1, 0))                   # u = -X
    for k in range(3):
        a, b = -3.05 + k * .57, -3.05 + (k + 1) * .57 - .04
        slab("paint_clay" if k == 1 else "paint_sage", rrect(a, b, .08, .72, .04, 3), 0, .02, Mf, bevel=.006)
    col_box("lounge_sideboard", (1.33, 6.07, 0), (3.12, 6.52, .82), "wood_thin")
    D.photo_frame((1.8, 6.32, .82), Mf)
    D.potted_plant((2.75, 6.3, .82), "lounge_sideboard_plant", size=.8)
    # hanging plants at the window ends
    D.hanging_plant((4.45, 6.62, H), "lounge_hang_fore", drop=.8)
    D.hanging_plant((4.45, 11.4, H), "lounge_hang_aft", drop=.7)
    # lights: the main ceiling light casts shadows (one of the two shadowed lights in the ship)
    light("LIGHT_lounge_main", (3.3, 9.6, 2.62), 40, 7.0, shadows=True, radius=.15)
    light("LIGHT_lounge_lamp", (4.7, 11.61, 1.05), 12, 3.0)
    # sit spots
    for k, y in enumerate(SEATS):
        socket("STATION_sofa_%d" % k, (4.5, y, 0), (-1, 0, 0), key="S", sit=True, tab="", cam="CAM_sofa_%d" % k,
               note="rest: idle view of the long porthole")
        cam = (1.75, 11.45, 1.62) if y < 9 else (1.75, 6.55, 1.62)
        tgt = (4.75, y + (-.4 if y < 9 else .4), 1.25)
        socket("CAM_sofa_%d" % k, cam, look_at(cam, tgt), kind="camera", fov_v_deg=55.0,
               note="AFK view: Rain on the bench under the window")


def lamp(base):
    """A small table lamp: wood base, cream drum shade with a warm glow."""
    b = Vector(base)
    cylinder("wood_dark", tuple(b), .07, .03, seg=14)
    cylinder("brass", tuple(b + Vector((0, 0, .03))), .012, .25, seg=8)
    cylinder("light_bulb", tuple(b + Vector((0, 0, .24))), .03, .05, seg=10)
    cylinder("fab_cream", tuple(b + Vector((0, 0, .2))), .13, .17, seg=18, r2=.1)


# ============================================================================================== galley
def galley():
    room("galley")
    wx = -5.0
    # the counter run along the hull: fridge, hob and oven, a narrow unit, the sink, an end panel (oak set B)
    run = [("fridge_freezer_oak", .62), ("kitchen_hob_oak", .6), ("kitchen_base_narrow_oak", .31),
           ("kitchen_sink_single_oak", .61)]
    y = 6.12
    for pid, w in run:
        prop(pid, (wx, y + w / 2, 0), yaw=90, back=0.0)
        y += w
    prop("worktop_end_oak", (wx, y + .01, 0), yaw=90, back=0.0, collide=False)
    run_end = y
    # wall cabinet over the hob, a slim hood, an LED strip under it
    prop("kitchen_wall_oak", (wx, 7.195, 1.45), yaw=90, back=0.0)
    box("slate", (wx, 6.78, 1.40), (wx + .42, 7.31, 1.45), bevel=.008)
    box("light_strip", (wx + .3, 6.8, 1.395), (wx + .38, 7.6, 1.40))
    # backsplash and open shelves over the sink, with jars, mugs and herbs
    Mw = wall_frame((wx, 0, 0), (1, 0, 0))                     # u = +Y
    slab("paint_cream_l", rrect(6.74, run_end, .91, 1.40, .03, 2), .02, .035, Mw)
    box("wood", (wx, 6.74, .905), (wx + .04, run_end, .925))
    for z in (1.40, 1.74):
        box("wood", (wx, 7.66, z - .035), (wx + .24, run_end + .05, z), bevel=.008, grain=1)
        for yy in (7.72, run_end - .02):
            box("slate", (wx, yy - .012, z - .13), (wx + .2, yy + .012, z - .035), bevel=.004)
    D.jar((wx + .12, 7.78, 1.40), fill="wood")
    D.jar((wx + .12, 7.9, 1.40), h=.1, fill="paint_clay")
    D.jar((wx + .12, 8.02, 1.40), h=.08, fill="paint_sage")
    D.mug((wx + .12, 7.82, 1.74), "paint_sage")
    D.mug((wx + .12, 7.98, 1.74), "paint_clay")
    D.potted_plant((wx + .12, 8.16, 1.74), "galley_herbs", size=.55)
    D.kettle((wx + .3, 7.495, .91), "steel")
    D.towel((wx + .7, 7.95, .9), .26, .34, "fab_sage", "fab_clay", yaw=90)
    D.potted_plant((wx + .38, 6.43, 1.86), "galley_fridge_plant", size=.7)
    D.rug_rect(-4.3, -3.72, 6.3, 8.15, "rug_runner")
    # an open pantry shelf on the front wall: jars, crocks, plates and a basket
    pantry(-3.95, -3.15, 6.06)
    # fold-down table under the porthole, two stools
    ty0, ty1 = 8.82, 9.78
    tz = .74
    Mt = frame((0, 0, tz), (1, 0, 0), (0, 0, 1))
    slab("wood", rrect(wx + .02, wx + .64, ty0, ty1, .1, 4, corners=(0, 1, 1, 0)), -.04, 0, Mt, bevel=.01, segs=2)
    rr_ring("slate", wx + .02, wx + .64, ty0, ty1, .1, .025, -.045, -.005, Mt)
    box("slate", (wx, ty0 + .05, tz - .08), (wx + .05, ty1 - .05, tz - .04), bevel=.006)
    for yy in (ty0 + .12, ty1 - .12):            # folding bracket legs to the wall
        a = Vector((wx + .5, yy, tz - .045))
        b2 = Vector((wx + .03, yy, .32))
        tube("slate", [tuple(a), tuple(b2)], .018, 6)
    col_box("galley_table", (wx, ty0, tz - .05), (wx + .66, ty1, tz), "wood_thick")
    D.mug((wx + .45, 9.0, tz), "paint_cream_l")
    D.jar((wx + .2, 9.55, tz), h=.1, fill="paint_clay")
    D.potted_plant((wx + .25, 9.25, tz), "galley_table_plant", size=.55)
    stools = [(-3.98, 9.0, "fab_sage"), (-3.98, 9.62, "fab_clay")]
    for k, (sx, sy, key) in enumerate(stools):
        stool(sx, sy, key)
        col_box("galley_stool_%d" % k, (sx - .2, sy - .2, 0), (sx + .2, sy + .2, .5), "fabric")
        socket("STATION_galley_stool_%d" % k, (sx, sy, 0), (-1, 0, 0), key="F", sit=True, tab="",
               cam="CAM_galley_stool_%d" % k, note="sit spot at the fold-down table")
        cam = (-1.6, 8.0 if k == 0 else 9.6, 1.55)
        socket("CAM_galley_stool_%d" % k, cam, look_at(cam, (-4.6, 9.25, 1.1)), kind="camera", fov_v_deg=55.0)
    D.hanging_plant((-4.5, 9.3, H), "galley_hang", drop=.65)
    wall_clock((-1.06, 9.35, 1.85))
    light("LIGHT_galley_main", (-2.9, 8.0, 2.62), 35, 6.0)
    light("LIGHT_galley_counter", (-4.62, 7.2, 1.36), 10, 2.5)


def pantry(x0, x1, yw, depth=.34, h=1.75):
    """Open wood shelves against a wall at y = yw (facing +Y), stocked like a well-used ship galley."""
    y1 = yw + depth
    for x in (x0, x1 - .03):
        box("wood_dark", (x, yw, 0), (x + .03, y1, h), bevel=.006, grain=2)
    box("wood", (x0, yw, 0), (x1, yw + .015, h), grain=2)                      # back board
    shelves = (.08, .5, .9, 1.3, h - .03)
    for z in shelves:
        box("wood", (x0 + .03, yw + .015, z), (x1 - .03, y1, z + .03), bevel=.005, grain=0)
    col_box("galley_pantry", (x0, yw, 0), (x1, y1, h), "wood_thin")
    w = x1 - x0
    # a basket on the floor shelf, crocks and jars above, plates and mugs on top
    box("canvas", (x0 + .08, yw + .05, .11), (x0 + .4, y1 - .03, .32), bevel=.03, segs=2)
    for k, key in enumerate(("terracotta", "pot_cream", "terracotta")):
        lathe(key, [(0, 0), (.06, 0), (.075, .12), (.05, .18), (.055, .2), (0, .2)], (x0 + .14 + k * .2, yw + .18, .53), seg=12)
    for k, fill in enumerate(("paint_clay", "wood", "paint_sage", "paint_cream_l")):
        D.jar((x0 + .12 + k * .17, yw + .17, .93), h=.14 - .02 * (k % 2), fill=fill)
    for k in range(5):
        cylinder("ceramic", (x0 + .2, yw + .17, 1.33 + k * .018), .1, .014, seg=16)
    D.mug((x0 + .48, yw + .17, 1.33), "paint_sage")
    D.mug((x0 + .62, yw + .17, 1.33), "paint_clay")
    D.potted_plant((x0 + w / 2, yw + .17, h), "galley_pantry_plant", size=.7)
    D.wall_vine(Vector((x0 + w / 2 + .1, yw + .2, h + .03)), "galley_pantry_vine", .35, .55)


def stool(x, y, key):
    cylinder("slate", (x, y, 0), .2, .03, seg=18, bevel=.008)
    cylinder("slate", (x, y, .03), .045, .38, seg=10)
    cylinder("wood", (x, y, .41), .2, .025, seg=20, bevel=.006)
    cylinder(key, (x, y, .435), .19, .065, seg=20, bevel=.03)


def wall_clock(c):
    """A round clock without numerals on the aisle wall (galley side)."""
    c = Vector(c)
    M = frame(c + Vector((-.0, 0, 0)), (0, -1, 0), (-1, 0, 0))          # facing -X, u = -Y
    ring("wood", [(math.cos(a) * .17, math.sin(a) * .17) for a in [2 * math.pi * k / 24 for k in range(24)]],
         [(math.cos(a) * .145, math.sin(a) * .145) for a in [2 * math.pi * k / 24 for k in range(24)]], 0, .035, M)
    slab("paint_cream_l", [(math.cos(a) * .146, math.sin(a) * .146) for a in [2 * math.pi * k / 24 for k in range(24)]],
         0, .015, M)
    for k in range(12):                                         # dots instead of numerals
        a = 2 * math.pi * k / 12
        cylinder("slate", (0, 0, 0), .008 if k % 3 else .012, .006, seg=6, M=M @ T(math.cos(a) * .12, .015, math.sin(a) * .12, rx=-90))
    box("slate_d", (-.006, .02, -.01), (.006, .026, .09), M)
    box("slate_d", (-.005, .02, -.01), (.07, .026, .002), M)


# ============================================================================================== bunk
AL_X = -3.9            # the alcove fascia (room face)
AL_Y = (10.3, 12.9)    # alcove outer ends
BED_Y = (10.45, 12.75)


def bunk():
    room("bunk")
    wx = -5.0
    ya, yb = AL_Y
    # fascia: wood wall with the rounded opening, drawers below, cabinets above
    M = wall_frame((AL_X, 0, 0), (1, 0, 0))                    # u = +Y
    op = (10.5, 12.7, .64, 1.8)
    wall("bunk_fascia", M, ya, yb, 0, H, -.08, 0, [op], key="wood", phys="wood_thick")
    rr_ring("wood_dark", op[0], op[1], op[2], op[3], .22, .07, -.1, .03, M)
    for k in range(2):                                          # drawers
        a = ya + .22 + k * (yb - ya - .44) / 2
        b2 = a + (yb - ya - .44) / 2 - .05
        slab("wood_dark", rrect(a, b2, .1, .54, .04, 3), 0, .025, M, bevel=.006)
        box("steel", ((a + b2) / 2 - .09, .025, .44), ((a + b2) / 2 + .09, .04, .46), M, bevel=.004)
    box("slate", (ya, 0, 0), (yb, .02, .09), M, bevel=.006)    # kick plate
    for k in range(2):                                          # cabinets over the alcove
        a = ya + .12 + k * (yb - ya - .24) / 2
        b2 = a + (yb - ya - .24) / 2 - .05
        slab("paint_sage", rrect(a, b2, 1.98, 2.66, .05, 3), 0, .022, M, bevel=.006)
        box("steel", (b2 - .12 if k == 0 else a + .06, .022, 2.05), (b2 - .06 if k == 0 else a + .12, .036, 2.07), M)
    # alcove side walls, ceiling, back
    for y0, y1 in ((ya, ya + .12), (yb - .12, yb)):
        box("wood", (wx, y0, 0), (AL_X - .08, y1, H), grain=2)
        col_box("bunk_alcove_side_%d" % int(y0 * 10), (wx, y0, 0), (AL_X, y1, H), "wood_thick")
    box("wood", (wx, ya + .12, 1.8), (AL_X - .08, yb - .12, 1.86), grain=1)
    box("wood_dark", (wx, ya + .12, 1.86), (AL_X - .08, yb - .12, H))
    # bed: platform, mattress, blanket, throw and pillow
    box("wood_dark", (wx, BED_Y[0], 0), (AL_X - .08, BED_Y[1], .46))
    box("fab_cream", (wx + .03, BED_Y[0] + .02, .46), (AL_X - .1, BED_Y[1] - .02, .62), bevel=.05, segs=2)
    box("fab_clay", (wx + .02, 11.25, .56), (AL_X - .09, BED_Y[1] - .01, .655), bevel=.04, segs=2)
    box("fab_cream", (wx + .02, 11.18, .6), (AL_X - .09, 11.32, .67), bevel=.03, segs=2)          # sheet fold
    D.blanket_fold((-4.45, 12.45, .655), .85, .32, .07, "fab_sage", "fab_clay")
    D.pillow((-4.45, 10.78, .6), .62, .36, .15, "fab_cream", tilt=-12)
    col_box("bunk_bed", (wx, ya, 0), (AL_X, yb, .64), "fabric")
    col_box("bunk_alcove_top", (wx, ya, 1.8), (AL_X, yb, H), "wood_thick")
    # inside: a shelf with books and a plant, the reading light and the settings screen on the head wall
    box("wood", (wx, 10.48, 1.54), (wx + .17, 11.25, 1.57), bevel=.006, grain=1)
    D.books((wx + .085, 10.5, 1.57), (0, 1, 0), n=6, seed=21, h=.18)
    D.potted_plant((wx + .09, 11.12, 1.57), "bunk_shelf_plant", size=.45)
    Mh = wall_frame((0, ya + .12, 0), (0, 1, 0))               # head wall inside, facing +Y, u = -X
    reading_lamp(Mh, 4.55, 1.36)
    sc = Mh @ Vector((4.18, .0, 1.18))
    rr_ring("wood", 4.18 - .17, 4.18 + .17, 1.18 - .125, 1.18 + .125, .03, .035, 0, .03, Mh)
    slab("scr_settings", rrect(4.18 - .17, 4.18 + .17, 1.18 - .125, 1.18 + .125, .025, 2), 0, .012, Mh, node="SCREEN_bunk",
         uv_fit="front")
    n = Mh.to_3x3().col[1]
    screen_extras("SCREEN_bunk", sc + n * .012, n, Mh.to_3x3().col[0], .34, .25, tab="SETTINGS")
    light("LIGHT_bunk_reading", tuple(Mh @ Vector((4.55, .2, 1.3))), 8, 2.5)
    # curtain, bunched at the foot end, on a rail
    tube("steel", [(AL_X + .06, op[0] - .05, 1.75), (AL_X + .06, op[1] + .05, 1.75)], .012, 6)
    curtain(AL_X + .06, 12.18, 12.74, .62, 1.73)
    # the room: dresser, rug, a floor cushion, a hanging plant
    prop("dresser_oak", (-2.55, 13.94, 0), yaw=0, back=0.0)
    D.books((-2.95, 13.72, 1.05), (1, 0, 0), n=5, seed=31, h=.2)
    D.potted_plant((-2.1, 13.72, 1.05), "bunk_dresser_plant", size=.7)
    D.photo_frame((-2.55, 13.75, 1.05), wall_frame((0, 13.94, 0), (0, -1, 0)))
    D.rug_oval((-2.45, 11.9, 0), 1.7, 1.25, "fab_clay", "fab_cream")
    D.pillow((-1.55, 13.3, 0), .55, .55, .22, "fab_sage_d", yaw=20)
    D.hanging_plant((-1.55, 10.5, H), "bunk_hang", drop=.7)
    light("LIGHT_bunk_main", (-2.3, 12.0, 2.62), 25, 6.0)
    # station: sit on the bunk edge; the view turns to the small screen by the reading light
    st = (-3.72, 12.2, 0.0)
    socket("STATION_bunk", st, (1, 0, 0), key="B", tab="SETTINGS", sit=True, cam="CAM_bunk", rest_cam="CAM_bunk_rest")
    eye = Vector((-3.75, 12.15, 1.12))
    socket("CAM_bunk", tuple(eye), look_at(eye, sc), kind="camera", fov_v_deg=50.0, note="SCREEN_bunk beside the reading light")
    eye = Vector((-4.45, 10.95, .86))
    socket("CAM_bunk_rest", tuple(eye), look_at(eye, (-5.0, 11.6, 1.23)), kind="camera", fov_v_deg=60.0,
           note="Rest: lying down, an idle view of the porthole")


def reading_lamp(M, u, v):
    """A wall reading lamp (slate plate, brass arm, cream shade with a warm bulb) in frame M at (u, v)."""
    box("slate", (u - .05, 0, v - .07), (u + .05, .02, v + .07), M, bevel=.006)
    tube("brass", [tuple(M @ Vector((u, .02, v))), tuple(M @ Vector((u, .14, v + .05))), tuple(M @ Vector((u, .2, v - .02)))],
         .009, 6)
    c = M @ Vector((u, .2, v - .06))
    cylinder("fab_cream", tuple(c), .055, .08, seg=14, r2=.035)
    cylinder("light_bulb", tuple(c + Vector((0, 0, -.005))), .028, .02, seg=10)


def curtain(x, y0, y1, z0, z1, folds=7):
    """A bunched curtain: a thin wavy sheet (sage with a clay band), plus a tie-back."""
    M = frame((x, 0, 0), (0, 1, 0), (0, 0, 1))                  # u = +Y, n = +Z, v = -X
    n = folds * 6
    outer, inner = [], []
    for k in range(n + 1):
        t = k / n
        u = y0 + (y1 - y0) * t
        w = math.sin(t * folds * 2 * math.pi) * .045
        outer.append((u, -(w + .008)))
        inner.append((u, -(w - .008)))
    ring("fab_sage", outer, inner, z0 + .22, z1, M, closed=False)
    ring("fab_clay", outer, inner, z0, z0 + .22, M, closed=False)
    tube("fab_clay", [(x - .06, y0 + .1, 1.12), (x + .07, (y0 + y1) / 2, 1.1), (x - .06, y1 - .05, 1.12)], .018, 6)


# ============================================================================================== head
def head():
    room("head")
    wx = -5.0
    prop("toilet", (wx, 14.6, 0), yaw=90, back=0.0)
    prop("vanity_basin", (wx, 15.45, 0), yaw=90, back=0.0)
    Mw = wall_frame((wx, 0, 0), (1, 0, 0))                     # u = +Y
    slab("slate", rrect(15.13, 15.77, 1.28, 1.92, .1, 4), .02, .04, Mw, bevel=.006)
    slab("mirror", rrect(15.16, 15.74, 1.31, 1.89, .08, 4), .04, .046, Mw)
    Mr = wall_frame((0, 15.94, 0), (0, -1, 0))                 # partition, facing -Y, u = +X
    tube("steel", [tuple(Mr @ Vector((-3.6, .06, 1.3))), tuple(Mr @ Vector((-3.0, .06, 1.3)))], .012, 6)
    D.towel(tuple(Mr @ Vector((-3.3, .07, 1.3))), .4, .5, "fab_sage", "fab_clay")
    D.potted_plant((wx + .25, 15.05, 0.0), "head_floor_plant", size=.9)


def build():
    lounge()
    galley()
    bunk()
    head()
