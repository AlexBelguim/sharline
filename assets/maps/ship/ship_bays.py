"""The two bays reserved for the hideout (rooms 7 and 8, LAYOUT.md section 2): built and lightly dressed, doors shut,
each lit by two unshadowed lights (the hub may switch them off while a bay's door is shut).

- Workbench bay (port): a workbench along the hull, an empty pegboard and shelves, a crane rail with a hook,
  painted floor stripes.
- Hydroponics bay (starboard): two rows of grow racks (mostly empty trays, one row of seedlings), grow lights off,
  water tanks and pipes, the glass roof under the greenhouse strip.
"""
import math

import ship_dressing as D
from ship_lib import (box, col_box, cylinder, frame, lathe, light, ring, room, rrect, slab, tube, wall_frame)
from ship_shell import H


# ============================================================================================== workbench bay
def workbench_bay():
    room("workbench")
    wx = 5.0
    # workbench along the hull: honey-wood top on slate legs, drawer units at both ends, a lower shelf
    y0, y1 = 16.5, 20.7
    box("wood", (4.22, y0, .86), (wx, y1, .92), bevel=.012, grain=1)
    box("wood_dark", (4.2, y0 - .01, .84), (4.26, y1 + .01, .92), bevel=.006)
    for yy in (y0 + .05, (y0 + y1) / 2, y1 - .05):
        box("slate", (4.28, yy - .03, 0), (4.34, yy + .03, .84), bevel=.006)
        box("slate", (4.88, yy - .03, 0), (4.94, yy + .03, .84), bevel=.006)
    box("wood", (4.3, y0 + .6, .22), (4.95, y1 - .6, .25), grain=1)
    col_box("workbench_top", (4.2, y0, .1), (wx, y1, .92), "wood_thick")
    for ya, yb in ((y0, y0 + .6), (y1 - .6, y1)):
        box("slate", (4.3, ya, 0), (wx - .02, yb, .84), bevel=.015)
        Mf = wall_frame((4.3, 0, 0), (-1, 0, 0))               # u = -Y
        for k, key in enumerate(("fab_clay", "fab_sage", "fab_clay")):
            v0 = .08 + k * .25
            slab(key, rrect(-yb + .04, -ya - .04, v0, v0 + .22, .04, 3), 0, .02, Mf, bevel=.006)
            box("steel", (-(ya + yb) / 2 - .07, .02, v0 + .15), (-(ya + yb) / 2 + .07, .035, v0 + .17), Mf, bevel=.004)
    # an empty pegboard with a wood frame, a cabinet and an LED strip above it
    Mw = wall_frame((wx, 0, 0), (-1, 0, 0))                    # u = -Y
    pa, pb = -19.9, -17.3
    slab("wood_dark", rrect(pa - .05, pb + .05, 1.05, 2.0, .06, 3), 0, .02, Mw, bevel=.006)
    slab("pegboard", rrect(pa, pb, 1.1, 1.95, .04, 3), .02, .03, Mw, uv_fit="front")
    box("slate", (pa - .1, 0, 2.08), (pb + .1, .38, 2.12), Mw, bevel=.008)
    box("paint_cream", (pa - .1, 0, 2.12), (pb + .1, .36, 2.55), Mw, bevel=.015)
    for k in range(3):
        a = pa - .06 + k * (pb - pa + .12) / 3
        b = a + (pb - pa + .12) / 3 - .04
        slab("paint_clay" if k != 1 else "paint_sage", rrect(a, b, 2.16, 2.51, .04, 3), .36, .38, Mw, bevel=.006)
    box("light_strip", (pa - .05, .25, 2.07), (pb + .05, .33, 2.08), Mw)
    D.potted_plant((4.62, 20.35, .92), "workbench_plant", size=.8)
    # empty shelves on the rear wall
    Mr = wall_frame((0, 21.94, 0), (0, -1, 0))                 # u = +X
    for z in (.45, .95, 1.45, 1.95):
        box("wood", (1.6, 0, z - .035), (3.9, .4, z), Mr, bevel=.008, grain=0)
    for u in (1.65, 2.75, 3.85):
        box("slate", (u - .03, 0, 0), (u + .03, .4, 2.0), Mr, bevel=.006)
    col_box("workbench_shelves", (1.6, 21.5, 0), (3.9, 21.94, 2.0), "wood_thin")
    box("canvas", (3.0, 21.6, .95), (3.6, 21.9, 1.25), bevel=.03)              # one stowed bag
    # a crane rail along the ceiling with a trolley and a hook
    box("slate", (2.94, 16.25, H - .2), (3.06, 21.75, H - .17), bevel=.004)
    box("slate", (2.98, 16.25, H - .17), (3.02, 21.75, H - .03))
    box("slate", (2.92, 16.25, H - .03), (3.08, 21.75, H), bevel=.004)
    for yy in (16.4, 21.6):
        box("slate", (2.9, yy - .05, H - .25), (3.1, yy + .05, H), bevel=.01)
    ty = 18.2
    box("wood", (2.86, ty - .14, H - .34), (3.14, ty + .14, H - .2), bevel=.03, segs=2)
    for k in range(5):
        cylinder("steel", (3.0, ty, H - .38 - k * .09), .03, .05, seg=10)
    lathe("paint_clay", [(0, 0), (.06, 0), (.07, .05), (.04, .1), (0, .1)], (3.0, ty, H - .9), seg=12)
    tube("steel", [(3.0, ty, H - .9), (3.0, ty, H - 1.0), (3.08, ty, H - 1.08), (3.12, ty, H - 1.0)], .016, 6)
    # painted floor stripes
    for x, key in ((2.15, "paint_sage"), (2.3, "paint_clay")):
        box(key, (x - .03, 16.3, 0), (x + .03, 21.7, .003))


# ============================================================================================== hydroponics bay
def hydro_bay():
    room("hydroponics")
    rows = [(-5.0, -4.45, 16.5, 21.5), (-2.95, -2.4, 16.6, 21.4)]
    for k, (x0, x1, y0, y1) in enumerate(rows):
        grow_rack(x0, x1, y0, y1, k)
    # water tanks and pipes on the rear wall
    for x, key in ((-4.0, "paint_cream_l"), (-3.35, "paint_clay")):
        lathe(key, [(0, 0), (.26, 0), (.29, .06), (.29, .9), (.22, 1.04), (0, 1.06)], (x, 21.55, 0), seg=18)
        ring("slate", [(math.cos(a) * .3, math.sin(a) * .3) for a in [2 * math.pi * k / 18 for k in range(18)]],
             [(math.cos(a) * .285, math.sin(a) * .285) for a in [2 * math.pi * k / 18 for k in range(18)]], .3, .36,
             frame((x, 21.55, 0), (1, 0, 0), (0, 0, 1)))
        tube("slate", [(x, 21.55, 1.06), (x, 21.55, 1.4), (x, 21.86, 1.4)], .03, 8)
        col_box("hydro_tank_%d" % int(-x * 10), (x - .3, 21.25, 0), (x + .3, 21.85, 1.06), "metal_heavy")
    tube("slate", [(-4.6, 21.86, 1.4), (-1.3, 21.86, 1.4)], .035, 8)
    tube("slate", [(-1.3, 21.86, 1.4), (-1.3, 21.86, .2), (-1.3, 21.6, .2)], .035, 8)
    lathe("paint_sage", [(0, 0), (.09, 0), (.1, .16), (.06, .2), (0, .2)], (-1.9, 21.5, 0), seg=14)    # watering can
    tube("paint_sage", [(-1.82, 21.5, .1), (-1.68, 21.5, .22)], .012, 6)
    D.hanging_plant((-3.7, 16.5, H), "hydro_hang", drop=.7)


def grow_rack(x0, x1, y0, y1, k):
    """A slate rack with three tiers of sage trays; grow-light bars (off) under each tier. Trays stay empty but for
    one tier of seedlings on the first rack (the hideout fills the rest later)."""
    for yy in (y0 + .03, (y0 + y1) / 2, y1 - .03):
        for xx in (x0 + .03, x1 - .03):
            box("slate", (xx - .025, yy - .025, 0), (xx + .025, yy + .025, 2.0), bevel=.005)
    for t, z in enumerate((.45, 1.0, 1.55)):
        box("slate", (x0, y0, z - .04), (x1, y1, z), bevel=.008)
        box("pot_sage", (x0 + .04, y0 + .05, z), (x1 - .04, y1 - .05, z + .12), bevel=.012)
        box("paint_cream_l", (x0 + .07, y0 + .08, z + .1), (x1 - .07, y1 - .08, z + .11))
        box("slate", ((x0 + x1) / 2 - .04, y0 + .1, z + .4), ((x0 + x1) / 2 + .04, y1 - .1, z + .43), bevel=.006)
        box("light_strip", ((x0 + x1) / 2 - .03, y0 + .15, z + .39), ((x0 + x1) / 2 + .03, y1 - .15, z + .4))   # grow light
        # lightly dressed: seedlings in a few trays (the hideout fills the racks later)
        for j in range(4):
            if (k, t, j) not in ((0, 0, 0), (0, 0, 1), (0, 0, 2), (0, 1, 1), (1, 0, 2), (1, 0, 3)):
                continue
            ya = y0 + .2 + j * (y1 - y0 - .4) / 4
            D.seedling_tray(((x0 + x1) / 2, ya + (y1 - y0 - .4) / 8, z + .11), x1 - x0 - .16, (y1 - y0 - .4) / 4 - .05,
                            "hydro_seedlings_%d_%d_%d" % (k, t, j), rows=2, cols=4)
    col_box("hydro_rack_%d" % k, (x0, y0, 0), (x1, y1, 2.0), "metal_heavy")


def bay_lights():
    """Two unshadowed lights per bay (the ship's total stays at 24). The hub may switch a bay's lights off while its
    door is shut (node extra `bay`)."""
    room("workbench")
    for nm, pos, w, rng in (("LIGHT_workbench_main", (3.0, 19.0, 2.62), 35, 6.5),
                            ("LIGHT_workbench_bench", (4.5, 18.6, 2.0), 12, 3.0)):
        ob = light(nm, pos, w, rng)
        ob["bay"] = "workbench"
    room("hydroponics")
    for nm, pos, w, rng, col in (("LIGHT_hydroponics_main", (-3.2, 19.0, 2.62), 30, 6.5, None),
                                 ("LIGHT_hydroponics_grow", (-3.7, 19.0, 1.35), 20, 4.0, (1.0, .94, .84))):
        ob = light(nm, pos, w, rng, color=col) if col else light(nm, pos, w, rng)
        ob["bay"] = "hydroponics"


def build():
    workbench_bay()
    hydro_bay()
    bay_lights()
