"""Cargo hold (room 9, 10 x 10 m, 5 m high) and the belly hatch (LAYOUT.md sections 2, 4b and 6).

Cargo cases strapped under nets along both walls, one improvised practice lane down the middle (folding table with
the practice gun at the near end, a round target board in front of sandbags at the far end), the closed ramp at the
tail, and the belly hatch at the front of the hold: a grated cover over a short well, with the docked drop pod's
top visible below. Guests board here.
"""
import math
import random

from mathutils import Vector

import ship_dressing as D
from ship_lib import (T, box, circle2, col_box, col_prism, cylinder, door_frame, ellipsoid, frame, lathe, light, loft,
                      look_at, node_extras, node_pivot, prop, ring, room, slab, socket, tube, uframe, wall_frame)
from ship_shell import HATCH, HATCH_HOLE, HOLD_H, ceiling, dress, floor, wall

Y0, Y1 = 22.06, 32.0
RIB_Y = (24.0, 26.0, 28.0, 30.0)
CH = .6                    # top-corner chamfer of the hold cross-section
LANE_X = .75


def hold_profile(off=0.0):
    x = 5.0 - off
    return [(-x, 0.0), (-x, HOLD_H - CH - off * .4), (-x + CH + off * .4 - off, HOLD_H - off),
            (x - CH - off * .4 + off, HOLD_H - off), (x, HOLD_H - CH - off * .4), (x, 0.0)]


def shell():
    floor("hold_floor", -5.0, 5.0, Y0, Y1, "deck", holes=[HATCH_HOLE])
    # ribs (wall - chamfer - ceiling - chamfer - wall) with a honey-wood inner strip
    for y in RIB_Y:
        M = frame((0, y, 0), (1, 0, 0), (0, -1, 0))
        ring("slate", hold_profile(-.005), hold_profile(.18), -.12, .12, M, closed=False)
        ring("wood", hold_profile(.18), hold_profile(.2), -.08, .08, M, closed=False)
    # top-corner soffits with warm light strips
    bays = [(Y0, RIB_Y[0] - .12)] + [(RIB_Y[i] + .12, RIB_Y[i + 1] - .12) for i in range(3)] + [(RIB_Y[-1] + .12, Y1)]
    for s in (-1, 1):
        for a, b in bays:
            tri = lambda y: [(s * 5.0, y, HOLD_H - CH), (s * 5.0, y, HOLD_H), (s * (5.0 - CH), y, HOLD_H)]  # noqa: E731
            loft("paint_cream", [tri(a), tri(b)], closed=True, cap0=True, cap1=True)
            nx, nz = -s * .707, -.707
            px, pz = s * (5.0 - CH / 2), HOLD_H - CH / 2
            pts = [(px - s * .06 + nx * .012, a + .2, pz + .06 + nz * .012), (px + s * .06 + nx * .012, a + .2, pz - .06 + nz * .012)]
            loft("light_strip", [pts, [(p[0], b - .2, p[2]) for p in pts]], closed=False, toward=(0, (a + b) / 2, 2.5))
    # ceiling: cream panels, wood slat beams and light panels
    lights = [(-1.6, -.8, y - .3, y + .3) for y in (23.0, 25.0, 27.0, 29.0, 31.0)] + \
             [(.8, 1.6, y - .3, y + .3) for y in (23.0, 25.0, 27.0, 29.0, 31.0)]
    ceiling("hold_ceiling", -5.0 + CH, 5.0 - CH, Y0, Y1, HOLD_H, lights=lights, panel_w=2.0,
            beams=("wood", [y + 1.0 for y in RIB_Y] + [23.0], .14, .12))


def rear_wall_and_ramp():
    """The tail: the hold's rear wall with the closed cargo ramp in a honey-wood portal."""
    M = wall_frame((0, Y1, 0), (0, -1, 0))                     # u = +X, the face looks toward the nose
    ramp = (-2.6, 2.6, 0.0, 3.6)
    wall("hold_rear_wall", M, -5.25, 5.25, 0, HOLD_H, -.25, 0, [ramp])
    dress(M, -4.8, 4.8, "hold", [ramp], H_=HOLD_H)
    door_frame("slate", ramp[0], ramp[1], 0, ramp[3], .55, .16, -.3, .06, M)
    door_frame("wood", ramp[0] + .01, ramp[1] - .01, 0, ramp[3] - .01, .54, .05, .0, .1, M)
    # the ramp itself (closed), set back in the portal, with slats and side struts
    pts = uframe(ramp[0] + .02, ramp[1] - .02, 0.0, ramp[3] - .02, .53, 6)
    slab("paint_sage_d", pts, -.2, -.12, M, bevel=.01)
    for k in range(13):
        v = .25 + k * .25
        if v > ramp[3] - .3:
            break
        box("slate_d", (ramp[0] + .25, -.12, v), (ramp[1] - .25, -.07, v + .07), M, bevel=.01)
    for s in (-1, 1):
        a = M @ Vector((s * 2.35, -.1, .3))
        b2 = M @ Vector((s * 2.35, -.1, 2.4))
        cylinder("slate", tuple(a), .07, 1.2, seg=12)
        cylinder("steel", tuple(a + Vector((0, 0, 1.2))), .04, 1.0, seg=10)
        box("slate", (s * 2.35 - .1, Y1 - .2, 2.25), (s * 2.35 + .1, Y1 - .05, 2.45), bevel=.02)
    box("paint_clay", (-.9, Y1 - .13, 3.3), (.9, Y1 - .11, 3.42))
    col_box("hold_ramp", (-2.6, Y1 - .2, 0), (2.6, Y1, 3.6), "metal_heavy")


# ============================================================================================== cargo
CASE_KEYS = ("paint_sage", "paint_clay", "wood", "slate", "paint_cream", "paint_sage_d")


def case(c, size, key, front, rng):
    """A rounded cargo case: body, a slate lid band, latches on the front, a carry handle on top."""
    x, y, z = c
    sx, sy, sz = size
    box(key, (x - sx / 2, y - sy / 2, z), (x + sx / 2, y + sy / 2, z + sz), bevel=.04, segs=2,
        grain=1 if key.startswith("wood") else None)
    band = z + sz * .72
    box("slate", (x - sx / 2 - .008, y - sy / 2 - .008, band), (x + sx / 2 + .008, y + sy / 2 + .008, band + .035), bevel=.006)
    fx = x + front * (sx / 2 + .01)
    for dy in (-sy * .28, sy * .28):
        box("steel", (fx - .012, y + dy - .035, band - .03), (fx + .012, y + dy + .035, band + .05), bevel=.005)
    if rng.random() < .6:
        tube("slate_d", [(x - .1, y, z + sz), (x - .1, y, z + sz + .04), (x + .1, y, z + sz + .04), (x + .1, y, z + sz)], .012, 5)


def stack(side, ya, yb, seed):
    """Cases stacked against one wall between two ribs, strapped under a net. Returns the stack's front x and top."""
    rng = random.Random(seed)
    s = side
    wall_x = s * 4.98
    front = -s                                    # the stack's front faces the lane
    cases = []
    # bottom row: two or three big cases along the wall
    y = ya + .05
    depth = 0.0
    bottom = []
    while y < yb - .6:
        sy = min(rng.choice((.8, 1.0, 1.2)), yb - .05 - y)
        sx = rng.choice((.8, 1.0, 1.2))
        sz = rng.choice((.6, .7, .8))
        bottom.append((y, sy, sx, sz))
        y += sy + .04
    for (y0, sy, sx, sz) in bottom:
        cx = wall_x - s * (sx / 2 + .02)
        key = CASE_KEYS[rng.randrange(len(CASE_KEYS))]
        case((cx, y0 + sy / 2, 0), (sx, sy, sz), key, front, rng)
        cases.append((cx, y0 + sy / 2, 0, sx, sy, sz))
        depth = max(depth, sx + .02)
        # two or three more tiers
        z = sz
        for t in range(rng.choice((2, 2, 3))):
            sx2 = min(sx, rng.choice((.6, .7, .8)))
            sy2 = min(sy - .05, rng.choice((.5, .6, .7)))
            sz2 = rng.choice((.35, .45, .55))
            cx2 = wall_x - s * (sx2 / 2 + .02)
            cy2 = y0 + sy / 2 + rng.uniform(-.08, .08)
            key = CASE_KEYS[rng.randrange(len(CASE_KEYS))]
            case((cx2, cy2, z), (sx2, sy2, sz2), key, front, rng)
            cases.append((cx2, cy2, z, sx2, sy2, sz2))
            z += sz2
    top = max(c[2] + c[5] for c in cases)
    front_x = wall_x - s * depth
    col_box("hold_stack_%s_%d" % ("port" if s > 0 else "stbd", int(ya * 10)), (min(wall_x, front_x), ya, 0),
            (max(wall_x, front_x), yb, top), "wood_thick")
    net(s, ya, yb, cases, wall_x)
    return front_x, top, cases


def strap(p0, p1, wdir, key="canvas", w=.05, t=.012):
    """A flat strap (webbing) from p0 to p1, its width along wdir."""
    p0, p1 = Vector(p0), Vector(p1)
    d = p1 - p0
    L = d.length
    if L < 1e-3:
        return
    d.normalize()
    u = Vector(wdir)
    u = (u - d * u.dot(d)).normalized()
    F = frame(p0, tuple(u), tuple(u.cross(d)))
    box(key, (-w / 2, -t / 2, 0), (w / 2, t / 2, L), F)


def net(s, ya, yb, cases, wall_x):
    """Cargo net: vertical straps from a wall rail over each column of cases down to floor anchors, two horizontal
    straps across the front, buckles at the crossings."""
    keys = ("strap_clay", "strap_sage")
    # a tie-down rail on the wall above the stack
    top = max(c[2] + c[5] for c in cases)
    box("slate", (wall_x - .02, ya, top + .12), (wall_x + .02, yb, top + .2), bevel=.008)
    n = max(4, int((yb - ya) / .32))
    ys = [ya + .18 + k * (yb - ya - .36) / (n - 1) for k in range(n)]
    for k, y in enumerate(ys):
        col = [c for c in cases if abs(c[1] - y) < c[4] / 2]
        if not col:
            continue
        # follow the column's silhouette: over each case top, down its front, to the next case below
        prof = sorted(col, key=lambda c: -(c[2] + c[5]))
        key = keys[k % 2]
        pts = [Vector((wall_x - s * .03, y, top + .16))]
        for i, c in enumerate(prof):
            ztop = c[2] + c[5] + .012
            fx = c[0] - s * (c[3] / 2 + .015)
            if i == 0:
                pts.append(Vector((c[0] + s * (c[3] / 2 - .05), y, ztop)))     # back edge of the highest case
            pts.append(Vector((fx + s * .03, y, ztop)))                        # its front top edge
            pts.append(Vector((fx, y, ztop - .05)))
            pts.append(Vector((fx, y, c[2] + .03)))                            # down its front
        pts.append(Vector((pts[-1].x - s * .12, y, .012)))
        clean = [pts[0]]
        for p in pts[1:]:
            if (p - clean[-1]).length > .02:
                clean.append(p)
        for a, b in zip(clean, clean[1:]):
            strap(a, b, (0, 1, 0), key, w=.06, t=.014)
        cylinder("slate", tuple(clean[-1] + Vector((0, 0, -.006))), .04, .02, seg=8)
    # horizontal straps across the stack front at two heights
    fxs = [c[0] - s * (c[3] / 2 + .025) for c in cases if c[2] == 0]
    if fxs:
        fx = min(fxs) if s > 0 else max(fxs)          # the frontmost bottom case (closest to the lane)
        for z in (.35, .62):
            strap((fx, ya + .1, z), (fx, yb - .1, z), (0, 0, 1), "strap_clay", w=.05)
            for y in ys:
                box("slate_d", (fx - .015, y - .04, z - .035), (fx + .015, y + .04, z + .035), bevel=.005)


def cargo():
    bays = [(Y0 + .12, RIB_Y[0] - .14)] + [(RIB_Y[i] + .14, RIB_Y[i + 1] - .14) for i in range(3)] + [(RIB_Y[-1] + .14, 31.55)]
    tops = []
    for side in (-1, 1):
        for k, (ya, yb) in enumerate(bays):
            if side < 0 and k == 0:
                continue          # the boarding corner by the hatch stays clear on the starboard side
            fx, top, cases = stack(side, ya, yb, seed=k * 7 + (3 if side > 0 else 0))
            tops.append((side, ya, yb, top, cases))
    # loose library props in front of some stacks (looked after, closed)
    prop("metal_crate", (-2.55, 25.0, 0), yaw=95)
    prop("cool_box", (2.7, 27.0, 0), yaw=-80)
    prop("jerry_cans", (-2.65, 29.0, 0), yaw=90)
    prop("duffel_bag", (2.55, 23.2, 0), yaw=-100)
    prop("toolbox", (-2.8, 22.9, 0), yaw=30)
    # plants on two stacks, two hanging plants
    for side, ya, yb, top, cases in tops[:: 3]:
        c = max(cases, key=lambda c: c[2] + c[5])
        D.potted_plant((c[0], c[1], c[2] + c[5]), "hold_stack_plant_%d" % int(ya * 10 + (side > 0)), size=1.1)
    D.hanging_plant((-3.6, 23.1, HOLD_H - .05), "hold_hang_fore", drop=1.0, cord=.6)
    D.hanging_plant((3.6, 30.9, HOLD_H - .05), "hold_hang_aft", drop=1.0, cord=.6)
    # floor tie-down rails along both sides of the open floor
    for x in (-2.35, 2.35):
        box("slate_d", (x - .04, Y0 + .3, 0), (x + .04, Y1 - .4, .012))


# ============================================================================================== the lane
TABLE_Y = (23.4, 24.0)        # the folding table (the shooter stands just before it, clear of the hatch ring)
SHOOTER_Y = 23.15
STOOL = (-1.15, 23.65)
TARGET_Y = 31.0


def lane():
    # a plank strip down the middle with mats at both ends
    box("floor_wood", (-LANE_X, 23.0, 0), (LANE_X, 31.3, .012), grain=1)
    box("mat_sage", (-.7, 23.05, .012), (.7, 24.55, .022), bevel=.004)
    box("mat_clay", (-.55, 26.4, .012), (.55, 27.4, .02), bevel=.004)
    box("mat_sage", (-.7, 29.9, .012), (.7, 31.25, .022), bevel=.004)
    folding_table()
    target()
    sandbags()


def folding_table():
    y0, y1 = TABLE_Y
    zt = .78
    box("wood", (-.68, y0, zt - .04), (.68, y1, zt), bevel=.012, grain=0)
    box("slate", (-.7, y0 - .01, zt - .07), (.7, y1 + .01, zt - .04), bevel=.006)
    box("mat_sage", (-.55, y0 + .06, zt), (.55, y1 - .06, zt + .008), bevel=.003)
    for x in (-.55, .55):                         # X legs
        for a, b in (((x, y0 + .03, 0), (x, y1 - .03, zt - .07)), ((x, y1 - .03, 0), (x, y0 + .03, zt - .07))):
            tube("slate", [a, b], .018, 6)
        cylinder("steel", (x - .03, (y0 + y1) / 2, (zt - .07) / 2), .02, .06, seg=8, axis="X")
    tube("slate", [(-.55, (y0 + y1) / 2, (zt - .07) / 2), (.55, (y0 + y1) / 2, (zt - .07) / 2)], .012, 6)
    col_box("hold_table", (-.7, y0, 0), (.7, y1, zt), "wood_thick")
    # ear defenders and a canvas pouch on the table (the practice gun itself is the game's: GUN_practice)
    ym = (y0 + y1) / 2
    for dx in (-.075, .075):
        ellipsoid("fab_sage_d", (.42 + dx, ym + .12, zt + .05), (.03, .045, .05), seg=10, rings=6)
    tube("dark", [(.345, ym + .12, zt + .06), (.36, ym + .12, zt + .13), (.48, ym + .12, zt + .13), (.495, ym + .12, zt + .06)],
         .01, 5)
    box("canvas", (-.5, ym - .18, zt + .008), (-.3, ym - .03, zt + .07), bevel=.02)
    # a folding stool beside the table
    sx, sy = STOOL
    for a, b in (((sx - .17, sy - .15, 0), (sx + .17, sy + .15, .44)), ((sx + .17, sy - .15, 0), (sx - .17, sy + .15, .44))):
        tube("slate", [a, b], .015, 6)
    box("canvas", (sx - .2, sy - .17, .44), (sx + .2, sy + .17, .47), bevel=.01)
    col_box("hold_stool", (sx - .2, sy - .18, 0), (sx + .2, sy + .18, .47), "fabric")


def target():
    """One round target board on a wooden A-frame stand (target_face.png: rings only, no numbers)."""
    c = Vector((0, TARGET_Y, 1.3))
    F = frame(c, (1, 0, 0), (0, -1, 0))                       # faces the shooter (-Y), u = +X, v = +Z
    slab("wood_dark", circle2(0, 0, .43, 40), -.05, 0, F, bevel=.01)
    slab("target", circle2(0, 0, .4, 40), 0, .012, F, uv_fit="front")
    for s in (-1, 1):
        tube("wood", [(s * .4, TARGET_Y + .12, 0), (s * .12, TARGET_Y + .06, 1.85)], .025, 6)
    tube("wood", [(0, TARGET_Y + .75, 0), (0, TARGET_Y + .1, 1.75)], .025, 6)
    tube("wood", [(-.3, TARGET_Y + .1, .45), (.3, TARGET_Y + .1, .45)], .02, 6)
    for z in (.9, 1.7):
        box("slate", (-.08, TARGET_Y + .02, z - .03), (.08, TARGET_Y + .09, z + .03), bevel=.006)
    col_box("hold_target", (-.45, TARGET_Y - .02, 0), (.45, TARGET_Y + .2, 1.85), "wood_thick")


def sandbags():
    rng = random.Random(5)
    y0 = TARGET_Y + .3
    for course in range(4):
        z = course * .17
        off = .25 if course % 2 else 0.0
        x = -1.05 + off
        while x < 1.05 - .2:
            w = .5 if x + .5 <= 1.05 else 1.05 - x
            if w < .25:
                break
            yy = y0 + rng.uniform(-.02, .02) + (.3 if course == 3 and rng.random() < .3 else 0)
            M = T(x + w / 2, yy + .17, z, rz=rng.uniform(-4, 4))
            box("burlap", (-w / 2 + .01, -.16, 0), (w / 2 - .01, .16, .19), M, bevel=.07, segs=2)
            x += w
    col_box("hold_sandbags", (-1.1, y0, 0), (1.1, y0 + .36, .76), "sand")


# ============================================================================================== belly hatch and pod
def hatch():
    room("hold")
    hx, hy = HATCH
    # the hatch ring: a rounded square outer frame (covers the deck opening) round the circular well
    n = 40
    inner = circle2(hx, hy, .78, n)
    outer = []
    for k in range(n):
        a = 2 * math.pi * k / n
        ca, sa = math.cos(a), math.sin(a)
        p = 6.0
        r = .98 / ((abs(ca) ** p + abs(sa) ** p) ** (1 / p))
        outer.append((hx + r * ca, hy + r * sa))
    F = frame((0, 0, 0), (1, 0, 0), (0, 0, 1))
    ring("slate", outer, inner, -.08, .015, F)
    ring("led_sage", circle2(hx, hy, .9, n), circle2(hx, hy, .87, n), .015, .019, F)
    for k in range(8):                                        # bolts
        a = 2 * math.pi * (k + .5) / 8
        cylinder("steel", (hx + math.cos(a) * .84, hy + math.sin(a) * .84, .015), .018, .01, seg=8)
    # the well down to the pod, with rungs for the climb-up
    lathe("slate_d", [(.78, -1.05), (.86, -1.05), (.86, -.08), (.78, -.08), (.78, -1.05)], (hx, hy, 0), seg=32)
    for z in (-.3, -.55, -.8):
        tube("steel", [(hx - .2, hy + .74, z), (hx - .2, hy + .7, z), (hx + .2, hy + .7, z), (hx + .2, hy + .74, z)], .015, 6)
    # the docked drop pod's top (cream with clay bands, its own hatch and a sage glow ring)
    pc = Vector((hx, hy, -1.9))
    cylinder("paint_cream", (hx, hy - 1.5, -1.9), .85, 3.0, seg=32, axis="Y")
    for yy in (hy - .95, hy + .7):
        cylinder("paint_clay", (hx, yy, -1.9), .86, .18, seg=32, axis="Y")
    cylinder("slate", (hx, hy, -1.1), .46, .09, seg=24, bevel=.01)
    cylinder("slate_d", (hx, hy, -1.01), .36, .02, seg=24)
    ring("pad_glow", circle2(hx, hy, .43, 24), circle2(hx, hy, .39, 24), -1.01, -1.0, F)
    # the grated cover (HATCH_drop_pod_cover): rim and bars, hinged on its port side
    node = "HATCH_drop_pod_cover"
    ring("slate", circle2(hx, hy, .77, n), circle2(hx, hy, .66, n), -.045, 0.0, F, node=node)
    for k in range(-5, 6):
        x = hx + k * .115
        h = math.sqrt(max(.0, .67 ** 2 - (x - hx) ** 2))
        if h < .05:
            continue
        box("slate", (x - .016, hy - h, -.04), (x + .016, hy + h, -.004), node=node)
    for k in (-1, 1):
        y = hy + k * .3
        h = math.sqrt(.67 ** 2 - .3 ** 2)
        box("slate", (hx - h, y - .016, -.04), (hx + h, y + .016, -.004), node=node)
    box("steel", (hx + .55, hy - .1, -.004), (hx + .62, hy + .1, .02), bevel=.006, node=node)     # lift handle
    node_pivot(node, (hx - .77, hy, 0))
    node_extras(node, kind="hatch_cover", state="closed", hinge_axis_design=[0, 1, 0], open_angle_deg=-110,
                note="walkable grate over the belly hatch; rotate about the pivot's +Y (design) to open for boarding")
    col_prism("hatch_cover", [(hx + .77 * math.cos(a), hy + .77 * math.sin(a)) for a in [2 * math.pi * k / 12 for k in range(12)]],
              -.05, 0.0, "sheet_metal", walkable=True, parent=node)
    # the whole deck opening stays walkable while the hatch is shut (disable this volume if the hatch ever opens)
    a0, a1, b0, b1 = HATCH_HOLE
    col_box("hatch_frame", (a0, b0, -.06), (a1, b1, -.01), "metal_heavy", walkable=True)
    socket("HATCH_drop_pod", (hx, hy, 0.0), (0, -1, 0), kind="hatch",
           note="belly hatch over the docked drop pod; guests climb up here and step off toward the nose (SPAWN_PAD_*)",
           cover="HATCH_drop_pod_cover", pod_top_design=[hx, hy, -1.0])


def build():
    room("hold")
    shell()
    rear_wall_and_ramp()
    cargo()
    lane()
    hatch()
    room("hold")
    light("LIGHT_hold_0", (-2.3, 24.5, 4.7), 45, 8.0)
    light("LIGHT_hold_1", (2.3, 24.5, 4.7), 45, 8.0)
    light("LIGHT_hold_2", (-2.3, 29.2, 4.7), 45, 8.0)
    light("LIGHT_hold_3", (2.3, 29.2, 4.7), 45, 8.0)
    light("LIGHT_hold_target", (0, 28.8, 3.4), 40, 6.0, kind="SPOT", aim=(0, TARGET_Y, 1.25), spot_deg=40)
    light("LIGHT_hold_table", (0, 23.5, 2.3), 12, 3.5)
    # the practice lane
    socket("STATION_range", (0, SHOOTER_Y, 0), (0, 1, 0), key="G", tab="", sit=False, cam="CAM_range",
           note="pick up the practice gun (GUN_practice); it returns to the table when the shooter walks 2 m off the lane",
           lane_min_design=[-LANE_X, 23.0], lane_max_design=[LANE_X, 31.3], one_shooter=True)
    eye = Vector((0, SHOOTER_Y, 1.62))
    socket("CAM_range", tuple(eye), look_at(eye, (0, TARGET_Y, 1.3)), kind="camera", fov_v_deg=55.0,
           note="first person with the practice gun, down the lane")
    socket("GUN_practice", (0, (TABLE_Y[0] + TABLE_Y[1]) / 2, .79), (0, 1, 0), kind="gun_rest",
           note="the practice gun rests here, muzzle down the lane")
    socket("TARGET_range", (0, TARGET_Y - .013, 1.3), (0, -1, 0), kind="target", radius_m=.4,
           note="shots are cosmetic: they mark the board only")
    socket("STATION_range_stool", (STOOL[0], STOOL[1], 0), (1, 0, 0), key="F", sit=True, tab="", cam="CAM_range_stool")
    eye = Vector((-2.0, 22.8, 1.55))
    socket("CAM_range_stool", tuple(eye), look_at(eye, (0.4, 26.0, .9)), kind="camera", fov_v_deg=55.0)
