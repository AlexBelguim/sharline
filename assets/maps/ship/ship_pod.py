"""The drop pod (LAYOUT.md section 6; concept exterior/04): a one-seat capsule docked horizontally under the belly
hatch. It drops, tips nose-down and falls toward the target body with its retro-thrusters firing.

Local frame (= the ship's POD_DOCK when docked): the origin is the docking point, the top of the pod's own hatch
ring where it meets the ship's docking collar; the pod's axis runs along Y 0.9 m below it, nose at -Y, its top +Z.
It matches the stand-in seen through the ship's hatch grate (radius 0.85, 3 m long, clay bands at the same places).

Parts: hollow hull (nose window, two clay bands, slate base), a hinged side door on the port side (DOOR_pod), the
docking hatch on top (HATCH_pod_top), two fins, four retro-thrusters (THRUSTER_0..3), a bucket seat with a harness
facing the nose window, a small gauge screen, a warm cabin light.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from ship_lib import (box, cylinder, emit, emit_keyed, frame, light, look_at, node_extras, node_pivot, ring, room,
                      rrect, slab, socket, sweep, tube)

ZC = -0.9            # the pod's axis, below the docking point
R0, WALL = .85, .05
SEG = 72             # 5 degrees: the door edges sit on the grid
DOOR_TH = (40, 110)  # degrees round the axis from the top, toward +X (port)
DOOR_Y = (-.5, .5)


def r_of(y):
    """The outer radius along the axis."""
    if y < -.77:
        t = min(1.0, (y + .77) / (-1.52 + .77))
        return max(.27, R0 * (1 - t ** 2.2) ** (1 / 2.2))
    if y <= .95:
        return R0
    return {0.98: .88, 1.16: .88, 1.24: .8}.get(round(y, 2), .88)


STATIONS = [-1.52, -1.47, -1.38, -1.25, -1.1, -.95, -.77, -.5, .5, .7, .88, .95, .98, 1.16, 1.24]
BANDS = {(-.95, -.77): 1, (.7, .88): 1}     # clay bands (index into KEYS)
KEYS = ["paint_cream_l", "paint_clay", "slate", "paint_cream", "hull_dark"]


def P(r, th, y):
    t = math.radians(th)
    return (r * math.sin(t), y, ZC + r * math.cos(t))


def in_door(th0, th1, y0, y1):
    return DOOR_TH[0] - 1e-6 <= th0 and th1 <= DOOR_TH[1] + 1e-6 and DOOR_Y[0] - 1e-6 <= y0 and y1 <= DOOR_Y[1] + 1e-6


def shell():
    ths = [360 * k / SEG for k in range(SEG + 1)]
    outer = bmesh.new()
    inner = bmesh.new()
    rows_o = [[outer.verts.new(P(r_of(y), th, y)) for th in ths] for y in STATIONS]
    rows_i = [[inner.verts.new(P(max(.22, r_of(y) - WALL), th, y + (WALL if y < -1.0 else 0)))
               for th in ths] for y in STATIONS[:-1]]
    for a in range(len(STATIONS) - 1):
        y0, y1 = STATIONS[a], STATIONS[a + 1]
        key = next((v for (b0, b1), v in BANDS.items() if b0 <= y0 and y1 <= b1), 0)
        if y0 >= .95:
            key = 2
        for k in range(SEG):
            if in_door(ths[k], ths[k + 1], y0, y1):
                continue
            f = outer.faces.new((rows_o[a][k], rows_o[a][k + 1], rows_o[a + 1][k + 1], rows_o[a + 1][k]))
            f.material_index = key
            if a + 1 < len(rows_i):
                g = inner.faces.new((rows_i[a][k], rows_i[a][k + 1], rows_i[a + 1][k + 1], rows_i[a + 1][k]))
                g.material_index = 3
    # base plate outside, base bulkhead inside
    cen = outer.verts.new((0, STATIONS[-1], ZC))
    for k in range(SEG):
        f = outer.faces.new((rows_o[-1][k], rows_o[-1][k + 1], cen))
        f.material_index = 2
    ci = inner.verts.new((0, STATIONS[-2], ZC))
    for k in range(SEG):
        g = inner.faces.new((rows_i[-1][k + 1], rows_i[-1][k], ci))
        g.material_index = 3
    bmesh.ops.remove_doubles(outer, verts=outer.verts, dist=1e-6)
    bmesh.ops.remove_doubles(inner, verts=inner.verts, dist=1e-6)
    emit_keyed(outer, KEYS, closed=False, away=(0, 0, ZC))
    # the inner skin faces the cabin (toward the axis)
    inner.normal_update()
    for f in inner.faces:
        c = f.calc_center_median()
        if f.normal.dot(Vector((0, c.y, ZC)) - c) < 0:
            f.normal_flip()
    emit_keyed(inner, KEYS, closed=False)
    # the door opening's reveal (outer to inner skin) and its honey frame
    th0, th1 = DOOR_TH
    y0, y1 = DOOR_Y
    rev = [th0 + 5 * k for k in range(int((th1 - th0) / 5) + 1)]
    for y in (y0, y1):
        pts = [P(R0 + .012, th, y) for th in range(th0 - 3, th1 + 4, 5)]
        ups = [tuple((Vector(p) - Vector((0, y, ZC))).normalized()) for p in pts]
        sweep("paint_honey", [(-.035, -.05), (.035, -.05), (.035, .015), (-.035, .015)], pts, ups)
    for th in (th0, th1):
        pts = [P(R0 + .012, th, y) for y in (y0 - .035, y1 + .035)]
        n = (Vector(P(1, th, 0)) - Vector((0, 0, ZC))).normalized()
        sweep("paint_honey", [(-.035, -.05), (.035, -.05), (.035, .015), (-.035, .015)], pts, [tuple(n)] * 2)
    # reveal strips (the hull's thickness at the opening)
    bm = bmesh.new()
    for y in (y0, y1):
        vs = [(bm.verts.new(P(R0, th, y)), bm.verts.new(P(R0 - WALL, th, y))) for th in rev]
        for k in range(len(vs) - 1):
            bm.faces.new((vs[k][0], vs[k + 1][0], vs[k + 1][1], vs[k][1]))
    for th in (th0, th1):
        a = bm.verts.new(P(R0, th, y0))
        b = bm.verts.new(P(R0, th, y1))
        c = bm.verts.new(P(R0 - WALL, th, y1))
        d = bm.verts.new(P(R0 - WALL, th, y0))
        bm.faces.new((a, b, c, d))
    emit("paint_cream", bm, closed=False, toward=P(R0 - WALL / 2, (th0 + th1) / 2, 0))


def door():
    """The side door (port), closed, hinged on its lower edge so it swings out and down."""
    node = "DOOR_pod"
    th0, th1 = DOOR_TH[0] + 1.5, DOOR_TH[1] - 1.5
    y0, y1 = DOOR_Y[0] + .015, DOOR_Y[1] - .015
    n = 14
    outer = [(math.sin(math.radians(th0 + (th1 - th0) * k / n)) * (R0 + .01),
              ZC + math.cos(math.radians(th0 + (th1 - th0) * k / n)) * (R0 + .01)) for k in range(n + 1)]
    inner = [(math.sin(math.radians(th0 + (th1 - th0) * k / n)) * (R0 - WALL + .005),
              ZC + math.cos(math.radians(th0 + (th1 - th0) * k / n)) * (R0 - WALL + .005)) for k in range(n + 1)]
    M = frame((0, 0, 0), (1, 0, 0), (0, -1, 0))          # u = X, n = -Y, v = Z
    ring("paint_cream_l", outer, inner, -y1, -y0, M, node=node, closed=False)
    # a clay band, a round window and a handle on the outside
    mid = (th0 + th1) / 2
    pts = [P(R0 + .014, th, .2) for th in range(int(th0) + 2, int(th1) - 1, 4)]
    ups = [tuple((Vector(p) - Vector((0, .2, ZC))).normalized()) for p in pts]
    sweep("paint_clay", [(-.06, -.006), (.06, -.006), (.06, .006), (-.06, .006)], pts, ups, node=node)
    c = Vector(P(R0 + .012, mid, -.18))
    nrm = (c - Vector((0, -.18, ZC))).normalized()
    Mw = Matrix.Translation(c) @ nrm.to_track_quat("Z", "Y").to_matrix().to_4x4()
    cylinder("paint_honey", (0, 0, -.01), .13, .035, seg=20, M=Mw, node=node)
    cylinder("glass_dark", (0, 0, .02), .095, .012, seg=20, M=Mw, node=node)
    h = Vector(P(R0 + .02, mid + 14, .38))
    box("steel", (h.x - .02, h.y - .1, h.z - .02), (h.x + .03, h.y + .1, h.z + .02), node=node, bevel=.008)
    hinge = Vector(P(R0, DOOR_TH[1], 0))
    node_pivot(node, tuple(hinge))
    node_extras(node, kind="hinged_door", state="closed", hinge_axis_design=[0, 1, 0], open_angle_deg=100,
                note="rotate about the pivot's +Y (design, the pod's axis) by up to +100 deg: the door swings out and "
                     "down on its lower edge")


def hatch():
    """The docking hatch on top: it meets the ship's docking collar at the origin."""
    node = "HATCH_pod_top"
    F = frame((0, 0, 0), (1, 0, 0), (0, 0, 1))             # u = X, n = Z, v = Y
    cyl = [(math.cos(a), math.sin(a)) for a in [2 * math.pi * k / 32 for k in range(32)]]
    ring("slate", [(c * .46, s * .46) for c, s in cyl], [(c * .37, s * .37) for c, s in cyl], -.11, 0, F)
    ring("pad_glow", [(c * .43, s * .43) for c, s in cyl], [(c * .395, s * .395) for c, s in cyl], 0, .004, F)
    slab("paint_sage", [(c * .365, s * .365) for c, s in cyl], -.08, -.03, F, node=node)
    box("steel", (-.12, -.025, -.03), (.12, .025, .0), node=node, bevel=.008)
    node_pivot(node, (0, -.37, -.03))
    node_extras(node, kind="hatch", state="closed", hinge_axis_design=[1, 0, 0],
                note="the docking hatch: the pilot climbs down through it from the ship's well")


def nose_window():
    c = Vector((0, -1.52, ZC))
    F = frame(c, (1, 0, 0), (0, -1, 0))                     # facing -Y (forward), u = +X, v = +Z
    cyl = [(math.cos(a), math.sin(a)) for a in [2 * math.pi * k / 32 for k in range(32)]]
    ring("paint_honey", [(x * .34, y * .34) for x, y in cyl], [(x * .255, y * .255) for x, y in cyl], -.04, .03, F)
    slab("glass", [(x * .27, y * .27) for x, y in cyl], -.02, -.008, F, node="GLASS_pod_nose")
    node_extras("GLASS_pod_nose", kind="glass", note="the nose window; CAM_pod_inside looks out through it")


def fins_and_thrusters():
    for s in (-1, 1):
        th = s * 150
        root_a, root_b = .2, 1.0
        a = Vector(P(R0 - .02, th, root_a))
        b = Vector(P(R0 - .02, th, root_b))
        out = (Vector(P(1, th, 0)) - Vector((0, 0, ZC))).normalized()
        tip_a = Vector(P(R0 + .5, th, .62))
        tip_b = Vector(P(R0 + .5, th, 1.06))
        side = out.cross(Vector((0, 1, 0))).normalized() * .03
        pts = [a, b, tip_b, tip_a]
        bm = bmesh.new()
        f0 = [bm.verts.new(p - side) for p in pts]
        f1 = [bm.verts.new(p + side) for p in pts]
        bm.faces.new(f0)
        bm.faces.new(list(reversed(f1)))
        for i in range(4):
            j = (i + 1) % 4
            bm.faces.new((f0[i], f0[j], f1[j], f1[i]))
        emit("paint_cream_l", bm)
        tip = [tip_a, tip_b, tip_b - out * .14, tip_a - out * .14]                   # a clay tip
        bm = bmesh.new()
        f0 = [bm.verts.new(p - side * 1.15) for p in tip]
        f1 = [bm.verts.new(p + side * 1.15) for p in tip]
        bm.faces.new(f0)
        bm.faces.new(list(reversed(f1)))
        for i in range(4):
            j = (i + 1) % 4
            bm.faces.new((f0[i], f0[j], f1[j], f1[i]))
        emit("paint_clay", bm)
    k = 0
    for sx in (-1, 1):
        for sz in (-1, 1):
            c = (sx * .36, 1.24, ZC + sz * .36)
            cylinder("hull_dark", c, .15, .3, seg=16, axis="Y", r2=.21)
            cylinder("engine_glow", (c[0], 1.4, c[2]), .12, .02, seg=16, axis="Y")
            socket("THRUSTER_%d" % k, (c[0], 1.55, c[2]), (0, 1, 0), kind="thruster",
                   note="retro-thruster nozzle exit; the plume points along the pod's +Y")
            k += 1


def cabin():
    """The inside: a deck plate, a bucket seat with a harness facing the nose window, a gauge screen, ribs, a light."""
    box("deck_cream", (-.5, -.95, ZC - .62), (.5, 1.12, ZC - .58))
    # seat: frame on the deck, pan, back against the base bulkhead, headrest, harness
    box("slate", (-.2, .3, ZC - .58), (.2, .85, ZC - .25), bevel=.03)
    box("fab_honey", (-.3, .25, ZC - .25), (.3, .86, ZC - .12), bevel=.05, segs=2)
    Mb = Matrix.Translation((0, .9, ZC - .2)) @ Matrix.Rotation(math.radians(-12), 4, "X")
    box("slate", (-.32, 0, 0), (.32, .1, .78), Mb, bevel=.03)
    box("fab_honey", (-.27, -.08, .04), (.27, .01, .74), Mb, bevel=.045, segs=2)
    for s in (-1, 1):
        box("fab_clay", (s * .27 - .05, -.1, .04), (s * .27 + .05, .02, .7), Mb, bevel=.035, segs=2)
        box("strap_clay", (s * .11 - .025, -.11, .1), (s * .11 + .025, -.085, .7), Mb)
    box("fab_honey", (-.16, -.06, .78), (.16, .06, .95), Mb, bevel=.04, segs=2)
    box("steel", (-.06, -.12, .3), (.06, -.095, .38), Mb, bevel=.01)
    # a gauge screen on a bracket, a grab bar
    sc = Vector((-.38, -.15, ZC + .18))
    n = (Vector((0, .55, ZC + .58)) - sc).normalized()
    F = frame(sc, tuple(n.cross(Vector((0, 0, 1))).normalized() * -1), tuple(n))
    slab("slate", rrect(-.16, .16, -.1, .1, .03, 2), -.03, 0, F, bevel=.008)
    slab("scr_gauges", rrect(-.14, .14, -.085, .085, .02, 2), 0, .006, F, uv_fit="front")
    tube("slate", [(-.42, .1, ZC + .1), (-.62, .1, ZC + .15)], .015, 6)
    tube("steel", [(.35, -.55, ZC + .55), (.35, .35, ZC + .55)], .016, 6)
    # interior ribs and a light strip along the top
    for y in (-.3, .62):
        pts = [P(R0 - WALL - .005, th, y) for th in range(0, 361, 10)]
        ups = [tuple((Vector((0, y, ZC)) - Vector(p)).normalized()) for p in pts]
        sweep("slate", [(-.03, 0), (.03, 0), (.03, .03), (-.03, .03)], pts, ups, caps=False)
    box("light_strip", (-.05, -.6, ZC + R0 - WALL - .03), (.05, .55, ZC + R0 - WALL - .01))
    light("LIGHT_pod_cabin", (0, -.1, ZC + .55), 14, 2.4)


def build():
    room("pod")
    shell()
    door()
    hatch()
    nose_window()
    fins_and_thrusters()
    cabin()
    eye = (0.0, .55, ZC + .58)
    socket("SEAT_pod", (0.0, .55, ZC - .12), (0, -1, 0), kind="seat", note="Rain sits here facing the nose window")
    socket("CAM_pod_inside", eye, look_at(eye, (0, -1.52, ZC - .05)), kind="camera", fov_v_deg=70.0,
           note="first person in the pod: the nose window ahead (the body rushes up through it as the pod falls)")
