"""Cockpit (room 1): the bubble canopy, the cab behind it, the flight console with the main console screen, the
pilot and co-pilot seats, the comms console (starboard, FRIENDS) and the ship's log (port, HISTORY).

The canopy is a superelliptic dome: a round plan (A wide, D deep) and a boxy vertical profile, so the cab keeps
headroom at its sides. The boot camera sits at the pilot's eye 2.4 m behind the glass.
"""
import math

from mathutils import Matrix, Vector

import ship_dressing as D
from ship_lib import (T, box, col_box, col_obox, col_prism, cylinder, emit, frame, in_room, light, loft, loft_bm,
                      look_at, node_extras, ring, room, rr_ring, rrect, slab, socket, sweep, tube, ellipsoid, wall_frame)
from ship_shell import ceiling_panel

A, DEP, CY, ZS, B, NEXP = 3.6, 3.3, 3.3, 0.72, 2.4, 2.6
REAR = 5.94
ARCH_Y = 5.25          # the middle cab frame (clear of the comms and log screens at y 4.0 - 4.85)
EYE = (0.0, 2.42, 1.15)
INSIDE = Vector((0.0, CY, 1.2))


def cs(phi):
    c = max(0.0, math.cos(phi))
    s = max(0.0, math.sin(phi))
    return c ** (2 / NEXP), s ** (2 / NEXP)


def dome(th, ph, off=0.0):
    """A point on the canopy surface; th = azimuth from the nose (+ = port), ph = elevation from the sill. off moves
    the point inward along the normal (approximately)."""
    c, s = cs(ph)
    p = Vector(((A * c) * math.sin(th), CY - (DEP * c) * math.cos(th), ZS + B * s))
    if off:
        p = p + dome_normal(th, ph) * off
    return p


def dome_normal(th, ph):
    e = 1e-3
    a = dome(th + e, ph) - dome(th - e, ph)
    b = dome(th, min(ph + e, math.pi / 2)) - dome(th, max(ph - e, 0))
    n = a.cross(b)
    if n.length < 1e-9:
        return Vector((0, 0, -1))
    n.normalize()
    if n.dot(INSIDE - dome(th, ph)) < 0:
        n = -n
    return n


def cab(side, ph, off=0.0, y=CY):
    """The cab profile (the dome's th = +-90 slice) at depth y."""
    c, s = cs(ph)
    x = side * (A * c - off * (c ** .2 if c > 0 else 0))
    z = ZS + B * s - off * (s ** .2 if s > 0 else 0)
    return Vector((x, y, z))


def cab_loop(off, n=20):
    """The cab cross-section loop from the port floor over the top to the starboard floor (x, z)."""
    pts = [(A - off, 0.0)]
    for k in range(n + 1):                       # port wall up to the crown
        p = cab(1, (math.pi / 2) * k / n, off)
        pts.append((p.x, p.z))
    pts[-1] = (0.0, pts[-1][1])                  # the crown, shared by both sides
    for k in range(n - 1, -1, -1):               # down the starboard side
        p = cab(-1, (math.pi / 2) * k / n, off)
        pts.append((p.x, p.z))
    pts.append((-(A - off), 0.0))
    return pts


# ============================================================================================== shell
def canopy():
    # glass (double-sided, alpha-blended; the game draws the planet, moons and suns behind it)
    TH = [math.radians(-90 + 7.5 * k) for k in range(25)]
    PH = [math.radians(7.5 * k) for k in range(13)]
    rows = [[tuple(dome(th, ph)) for th in TH] for ph in PH[:-1]]
    rows.append([tuple(Vector((0, CY, ZS + B)) + Vector((math.sin(th) * .002, 0, 0))) for th in TH])
    emit("glass", loft_bm(rows, closed=False), node="GLASS_canopy", closed=False, toward=tuple(INSIDE))
    node_extras("GLASS_canopy", kind="glass", note="alpha-blended, double-sided; casts no shadow so the suns light the cockpit")
    # frame members: meridians, the crown ring, the spine and the arch over the cab front
    ribs = []
    pc = math.radians(58)
    for deg in (-62, -26, 26, 62):
        th = math.radians(deg)
        ribs.append([(th, pc * k / 12) for k in range(13)])
    ribs.append([(math.radians(-90 + 180 * k / 24), pc) for k in range(25)])
    ribs.append([(0.0, pc + (math.pi / 2 - pc) * k / 6) for k in range(7)])
    for path in ribs:
        canopy_rib(path)
    # the arch (th = +-90) joins the canopy to the cab: a deeper frame, port sill -> crown -> starboard sill
    arch = [(math.radians(90), math.radians(90) * k / 12) for k in range(13)]
    arch += [(math.radians(-90), math.radians(90) * (12 - k) / 12) for k in range(1, 13)]
    canopy_rib(arch, w=.16, d_in=.12, d_out=.06)
    # the sill: a slate ledge with a honey-wood cap round the canopy base (and along the cab sides)
    sill_path = [dome(math.radians(-90 + 180 * k / 36), 0.0) for k in range(37)]
    sill(sill_path)
    for s in (-1, 1):
        sill([Vector((s * A, CY, ZS)), Vector((s * A, REAR, ZS))])


def canopy_rib(path, w=.11, d_in=.075, d_out=.03):
    pts = [dome(th, ph) for th, ph in path]
    ups = [dome_normal(th, ph) for th, ph in path]
    sweep("slate", [(-w / 2, -d_out), (w / 2, -d_out), (w / 2, d_in), (-w / 2, d_in)], pts, ups)
    sweep("wood", [(-w * .32, d_in - .004), (w * .32, d_in - .004), (w * .32, d_in + .014), (-w * .32, d_in + .014)], pts, ups)


def sill(path):
    path = [Vector(p) for p in path]
    # ledge profile: x = side (outward is +x for a CCW path seen from above... use explicit inward offsets instead)
    loops_slate, loops_wood = [], []
    for i, p in enumerate(path):
        t = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        inward = Vector((0, 0, 1)).cross(t)
        if inward.dot(Vector((0, CY, 0)) - Vector((p.x, p.y, 0))) < 0:
            inward = -inward
        def P_(d, z):
            return tuple(Vector((p.x, p.y, 0)) + inward * d + Vector((0, 0, z)))
        loops_slate.append([P_(-.04, ZS - .10), P_(.30, ZS - .10), P_(.30, ZS - .02), P_(-.04, ZS - .02)])
        loops_wood.append([P_(-.02, ZS - .02), P_(.32, ZS - .02), P_(.33, ZS + .025), P_(-.02, ZS + .025)])
    loft("slate", loops_slate, closed=True, cap0=True, cap1=True)
    loft("wood", loops_wood, closed=True, cap0=True, cap1=True, grain=None)


def lower_hull():
    """The hull below the sill: a solid band round the nose (inner face sage, panelled) and the cab side walls."""
    n = 36
    inner = [Vector((A * math.sin(math.radians(-90 + 180 * k / n)), CY - DEP * math.cos(math.radians(-90 + 180 * k / n)), 0))
             for k in range(n + 1)]
    outer = [Vector((p.x * (A + .3) / A, CY - (CY - p.y) * (DEP + .3) / DEP, 0)) for p in inner]
    top = Vector((0, 0, ZS - .1))
    # a quad cross-section swept round the nose (convex end caps only)
    loft("paint_sage_d", [[tuple(i), tuple(o), tuple(o + top), tuple(i + top)] for i, o in zip(inner, outer)],
         closed=True, cap0=True, cap1=True)
    # cab shell: the inner and outer cross-sections bridged with quads, from the arch to the rear wall
    with in_room("cockpitroof"):
        M = frame((0, 0, 0), (1, 0, 0), (0, -1, 0))        # u = X, n = -Y, v = Z
        ring("paint_cream", cab_loop(-.22), cab_loop(0.0), -REAR, -CY, M, closed=False)
    # collision: the nose band (segments), the cab walls, and the glass above the sill (glass + player clip)
    for k in range(0, n, 3):
        a0, a1 = inner[k], inner[min(k + 3, n)]
        b0, b1 = outer[k], outer[min(k + 3, n)]
        col_prism("cockpit_hull_%d" % k, [(a0.x, a0.y), (a1.x, a1.y), (b1.x, b1.y), (b0.x, b0.y)], 0, ZS, "metal_heavy")
        col_prism("cockpit_glass_%d" % k, [(a0.x, a0.y), (a1.x, a1.y), (b1.x, b1.y), (b0.x, b0.y)], ZS, 2.6, "glass")
        col_prism("cockpit_glassclip_%d" % k, [(a0.x, a0.y), (a1.x, a1.y), (b1.x, b1.y), (b0.x, b0.y)], ZS, 2.6, "glass",
                  kind="player_clip")
    for s in (-1, 1):
        col_box("cockpit_cabwall_%s" % ("port" if s > 0 else "stbd"), (s * A, CY - .05, 0), (s * (A + .25), REAR, 2.6),
                "metal_heavy")
    col_box("cockpit_roof", (-A, CY - .2, 3.25), (A, REAR, 3.45), "sheet_metal")


def cab_dressing():
    """Arch frames across the cab, curved inset panels (sage walls, cream roof) and a wood wainscot."""
    for y in (ARCH_Y, 5.86):
        M = frame((0, y, 0), (1, 0, 0), (0, -1, 0))
        ring("slate", cab_loop(-.005), cab_loop(.10), -.07, .07, M, closed=False)
        ring("wood", cab_loop(.10), cab_loop(.115), -.05, .05, M, closed=False)
    # curved panels between the frames
    for (y0, y1) in ((CY + .14, ARCH_Y - .07), (ARCH_Y + .08, 5.78)):
        for ph0, ph1, key in ((.06, .62, "paint_sage"), (.70, 1.48, "paint_cream_l")):
            for side in (-1, 1):
                curved_panel(side, ph0, ph1, y0 + .04, y1 - .04, key)
        # a light panel in the cab roof
        ceiling_panel("slate", (-.32, .32, y0 + .25, y1 - .25), ZS + B - .01, depth=.02)
        ceiling_panel("light_panel", (-.26, .26, y0 + .3, y1 - .3), ZS + B - .03, depth=.02)
    # wood wainscot on the vertical cab walls below the sill (behind the side consoles)
    for side in (-1, 1):
        M = wall_frame((side * A, 0, 0), (-side, 0, 0))      # u = +Y on the starboard wall, -Y on the port wall
        for y0, y1 in ((CY + .1, ARCH_Y - .1), (ARCH_Y + .1, 5.78)):
            u0, u1 = (y0, y1) if side < 0 else (-y1, -y0)
            slab("wood", rrect(u0, u1, .16, ZS - .14, .05, 3), 0, .022, M, bevel=.008, grain=2)
            box("slate", (u0 - .02, 0, 0), (u1 + .02, .03, .12), M, bevel=.006)
    # the cab's rear wall: a cream skin following the cab profile (left, right, and over the portal), then wainscot
    # and two inset panels
    M = wall_frame((0, REAR, 0), (0, -1, 0))                # u = +X, v = +Z: polygon points are (x, z)
    xc = 1.04                                                # the aisle portal's frame edge
    arc = [cab(1, (math.pi / 2) * k / 32, .004) for k in range(33)]      # port half, x from A down to 0
    arc = [(p.x, p.z) for p in arc]
    i = next(k for k, (x, z) in enumerate(arc) if x < xc)
    (x0, z0), (x1, z1) = arc[i - 1], arc[i]
    zx = z0 + (z1 - z0) * (x0 - xc) / (x0 - x1)              # the profile's height at x = xc
    outer = arc[:i]                                          # x >= xc
    inner = arc[i:]                                          # x < xc, up to the crown
    port = [(xc, 0.0), (A - .004, 0.0)] + outer + [(xc, zx)]
    slab("paint_cream", port, 0, .008, M)
    slab("paint_cream", [(-x, z) for x, z in reversed(port)], 0, .008, M)
    over = [(-xc, 2.82), (xc, 2.82), (xc, zx)] + inner[:-1] + [(0.0, inner[-1][1])] + \
           [(-x, z) for x, z in reversed(inner[:-1])] + [(-xc, zx)]
    slab("paint_cream", over, 0, .008, M)
    for s in (-1, 1):
        a, b = sorted((s * 1.12, s * 3.3))
        slab("wood", rrect(a, b, .16, .76, .05, 3), 0, .022, M, bevel=.008, grain=2)
        box("slate", (a, 0, 0), (b, .03, .12), M, bevel=.006)
        a, b = sorted((s * 1.15, s * 3.05))
        slab("paint_sage", rrect(a, b, .92, 1.95, .08, 3), 0, .018, M, bevel=.006)
        box("wood_dark", (a, 0, .82), (b, .03, .88), M, bevel=.006)


def curved_panel(side, ph0, ph1, y0, y1, key, n=6):
    """A thin panel lying on the cab surface between elevations ph0..ph1 (radians) and depths y0..y1."""
    def prof(off):
        return [(p.x, p.z) for p in (cab(side, ph0 + (ph1 - ph0) * k / n, off) for k in range(n + 1))]
    M = frame((0, 0, 0), (1, 0, 0), (0, -1, 0))        # u = X, n = -Y, v = Z
    ring(key, prof(.022), prof(.004), -y1, -y0, M, closed=False)


# ============================================================================================== console
CON_TH = (-80, 80)


def con_pt(th_deg, d, z):
    th = math.radians(th_deg)
    return Vector(((A - d) * math.sin(th), CY - (DEP - d) * math.cos(th), z))


def flight_console():
    body = [(-.02, 0.0), (.70, 0.0), (.66, .14), (.74, ZS - .30), (.74, ZS - .16), (.60, ZS - .06), (.30, ZS + .01),
            (-.02, ZS)]
    top = [(0.0, ZS), (.30, ZS + .01), (.60, ZS - .06), (.60, ZS - .035), (.30, ZS + .035), (0.0, ZS + .03)]
    lip = [(.565, ZS - .066), (.64, ZS - .09), (.65, ZS - .062), (.59, ZS - .034)]
    ths = [CON_TH[0] + (CON_TH[1] - CON_TH[0]) * k / 32 for k in range(33)]
    for key, prof in (("slate", body), ("paint_sage", top), ("wood", lip)):
        loops = [[tuple(con_pt(t, d, z)) for d, z in prof] for t in ths]
        loft(key, loops, closed=True, cap0=True, cap1=True)
    # kick panels with vents along the console front
    for t in range(-70, 71, 20):
        if abs(t) < 20:
            continue
        p = con_pt(t, .72, .42)
        n = (con_pt(t, 1.0, .42) - con_pt(t, .5, .42)).normalized()
        M = wall_frame(p, n)
        slab("slate", rrect(-.22, .22, -.16, .16, .04, 2), 0, .02, M, bevel=.006)
        for k in range(4):
            box("dark", (-.16, .02, -.1 + k * .06), (.16, .03, -.08 + k * .06), M)
    # collision: console segments
    for k in range(0, 32, 4):
        t0, t1 = ths[k], ths[min(k + 4, 32)]
        q = [con_pt(t0, -.02, 0), con_pt(t1, -.02, 0), con_pt(t1, .80, 0), con_pt(t0, .80, 0)]
        col_prism("cockpit_console_%d" % k, [(p.x, p.y) for p in q], 0, ZS + .05, "metal_heavy")
    # the main screen pod in front of the pilot
    screen_pod()
    copilot_pod()
    console_details()


SCR_C = Vector((0.0, 1.35, 0.50))
SCR_N = Vector((0.0, math.cos(math.radians(70)), math.sin(math.radians(70))))   # a map table, 20 deg from flat
SCR_W, SCR_H = 0.96, 0.54


def screen_pod():
    # pod body: a prism along X whose top carries the screen, low enough that the boot view shows only its top
    # bezel; the underside is cut back for the pilot's feet
    prof = [(.55, 0.0), (1.30, 0.0), (1.36, .2), (1.80, .26), (1.83, .31), (1.79, .345), (.95, .632), (.55, .66)]
    M = frame((0, 0, 0), (0, 1, 0), (1, 0, 0))      # u = +Y, n = +X, v = n x u = +Z
    slab("slate", prof, -.66, .66, M, bevel=.03, segs=2)
    # wood side cheeks
    for n0, n1 in ((.66, .69), (-.69, -.66)):
        slab("wood", [(.62, .06), (1.26, .06), (1.32, .24), (1.72, .31), (.95, .585), (.62, .60)], n0, n1, M, bevel=.008, grain=1)
    col_box("cockpit_screenpod", (-.69, .55, 0), (.69, 1.83, .66), "metal_heavy")
    # the screen in a honey-wood bezel
    F = frame(SCR_C + SCR_N * .005, (-1, 0, 0), tuple(SCR_N))
    w, h = SCR_W / 2, SCR_H / 2
    rr_ring("wood", -w, w, -h, h, .045, .075, -.02, .03, F)
    rr_ring("slate", -w - .075, w + .075, -h - .075, h + .075, .11, .03, -.03, .022, F)
    slab("scr_flight", rrect(-w, w, -h, h, .04, 3), -.012, 0.0, F, node="SCREEN_pilot", uv_fit="front")
    screen_extras("SCREEN_pilot", SCR_C, SCR_N, Vector((-1, 0, 0)), SCR_W, SCR_H, tab="PLAY")
    # bezel knobs either side of the screen (like the concept's console frame)
    for s in (-1, 1):
        for k in range(2):
            cylinder("steel", (0, 0, 0), .028, .03, seg=12, M=F @ T(s * (w + .035), .028, .08 - k * .16, rx=-90))


def screen_extras(node, c, n, right, w, h, **kw):
    """Extras on a SCREEN_* node: its centre, size and axes, so the hub can match the UI panel to it."""
    up = Vector(n).cross(Vector(right))
    if up.z < 0:
        up = -up
    node_extras(node, kind="screen", width_m=w, height_m=h, centre_design=[round(v, 4) for v in c],
                normal_design=[round(v, 4) for v in n], right_design=[round(v, 4) for v in right],
                up_design=[round(v, 4) for v in up.normalized()],
                centre_bevy=[round(c.x, 4), round(c.z, 4), round(-c.y, 4)], **kw)


def copilot_pod():
    # a smaller pod in front of the co-pilot seat with the gauges screen
    c = Vector((-1.78, 1.28, 0))
    prof = [(.0, 0.0), (.42, 0.0), (.48, .3), (.42, .66), (.0, .86)]
    M = frame(c, (0, 1, 0), (1, 0, 0))
    slab("slate_d", prof, -.32, .32, M, bevel=.025, segs=2)
    col_box("cockpit_copilotpod", (c.x - .34, c.y, 0), (c.x + .34, c.y + .5, .86), "metal_heavy")
    n = Vector((0, math.cos(math.radians(42)), math.sin(math.radians(42))))
    sc = c + Vector((0, .22, .78))
    F = frame(sc + n * .01, (-1, 0, 0), tuple(n))
    rr_ring("wood", -.25, .25, -.13, .13, .03, .045, -.015, .02, F)
    slab("scr_gauges", rrect(-.25, .25, -.13, .13, .03, 2), -.01, 0.0, F, uv_fit="front")


def console_details():
    """Instrument panels, buttons and levers on the console top, like a well-used cockpit."""
    def top_frame(t, d):
        p = con_pt(t, d, 0)
        z = ZS + .035 - (d - .30) / .30 * .07 if d > .30 else ZS + .03 + d / .30 * .005
        p.z = z + .002
        a = con_pt(t, d + .05, 0)
        b = con_pt(t, d - .05, 0)
        fwd = (b - a).normalized()        # toward the glass
        slope = math.radians(13 if d > .3 else 1)
        n = Vector((0, 0, 1)) * math.cos(slope) - fwd * math.sin(slope)
        u = n.cross(fwd).normalized() * -1
        return frame(p, u, n)
    # wood-framed instrument plates along the dash (the two small ones in front of the pod show in the boot view)
    plates = ((-52, .42, "gauges", 1.0), (-30, .42, "buttons", 1.0), (30, .42, "buttons", 1.0), (52, .42, "gauges", 1.0),
              (68, .42, "levers", 1.0), (-68, .42, "levers", 1.0), (-9, .16, "buttons", .7), (9, .16, "gauges", .7))
    for t, d, kind, sc in plates:
        F = top_frame(t, d) @ Matrix.Scale(sc, 4)
        slab("wood", rrect(-.24, .24, -.14, .14, .04, 3), 0, .025, F, bevel=.006)
        slab("slate", rrect(-.205, .205, -.105, .105, .03, 3), .02, .035, F, bevel=.004)
        if kind == "gauges":
            slab("scr_gauges", rrect(-.18, .18, -.085, .085, .02, 2), .034, .040, F, uv_fit="front")
        elif kind == "buttons":
            keys = ("paint_clay", "paint_sage", "wood", "paint_cream_l", "paint_sage", "paint_clay")
            for k in range(6):
                x = -.15 + (k % 3) * .15
                y = -.045 + (k // 3) * .09
                slab(keys[k], rrect(x - .05, x + .05, y - .03, y + .03, .012, 2), .035, .055, F, bevel=.005)
        else:
            for k in range(2):
                x = -.07 + k * .14
                cylinder("slate_d", (0, 0, 0), .03, .03, seg=10, M=F @ T(x, .035, 0, rx=-90))
                p0 = F @ Vector((x, .05, 0))
                p1 = F @ Vector((x, .19, .05))
                tube("steel", [tuple(p0), tuple(p1)], .011, 6)
                ellipsoid("paint_clay" if k == 0 else "wood", tuple(p1), (.024, .024, .03), seg=10, rings=6)
    # little status lights along the console lip
    for t in range(-74, 75, 6):
        if abs(t) < 14:
            continue
        p = con_pt(t, .672, ZS - .11)
        key = "led_sage" if (t // 6) % 3 else "led_honey"
        ellipsoid(key, tuple(p), (.012, .012, .008), seg=8, rings=4)


# ============================================================================================== seats and side consoles
def seat(x, y, cushion="fab_honey", accent="fab_clay", yaw=0.0, name="pilot"):
    """A chunky padded flight seat: slate frame, fabric cushions, headrest on posts, wood armrests."""
    M = T(x, y, 0, rz=yaw)
    cylinder("slate_d", (0, 0, 0), .26, .03, seg=20, M=M, bevel=.01)
    cylinder("slate", (0, 0, .03), .1, .30, seg=12, M=M)
    box("slate_d", (-.30, -.30, .30), (.30, .28, .40), M, bevel=.03, segs=2)
    box(cushion, (-.27, -.31, .40), (.27, .26, .52), M, bevel=.05, segs=2)
    # back (tilted 10 degrees), side bolsters, headrest
    Mb = M @ T(0, .26, .40, rx=-10)
    box("slate", (-.30, 0.0, 0.0), (.30, .10, .80), Mb, bevel=.03, segs=2)
    box(cushion, (-.24, -.07, .06), (.24, .02, .74), Mb, bevel=.045, segs=2)
    box("fab_sage_d" if cushion != "fab_sage_d" else "fab_honey", (-.23, .09, .08), (.23, .125, .70), Mb, bevel=.025, segs=2)
    for s in (-1, 1):
        box(accent, (s * .24 - .05, -.09, .05), (s * .24 + .05, .03, .70), Mb, bevel=.04, segs=2)
    for s in (-1, 1):
        box("steel", (s * .09 - .014, .03, .78), (s * .09 + .014, .06, .92), Mb)
    box(cushion, (-.17, -.05, .90), (.17, .07, 1.10), Mb, bevel=.045, segs=2)
    # armrests
    for s in (-1, 1):
        box("slate", (s * .33 - .03, -.05, .40), (s * .33 + .03, .02, .60), M, bevel=.01)
        box("wood", (s * .33 - .05, -.24, .60), (s * .33 + .05, .14, .65), M, bevel=.015, grain=1)
    col_obox("cockpit_seat_%s" % name, M, (-.36, -.32, 0), (.36, .40, 1.2), "fabric")


def side_console(x, y0, y1, side):
    """Armrest-height console beside the pilot seat: slate box, wood top, gauges, a throttle lever."""
    box("slate_d", (x - .14, y0, 0), (x + .14, y1, .62), bevel=.03, segs=2)
    box("wood", (x - .16, y0 - .02, .62), (x + .16, y1 + .02, .67), bevel=.015, grain=1)
    F = frame((x, (y0 + y1) / 2 - .12, .672), (1, 0, 0) if side > 0 else (1, 0, 0), (0, 0, 1))
    slab("slate", rrect(-.11, .11, -.16, .16, .03, 2), 0, .012, F)
    slab("scr_gauges", rrect(-.09, .09, -.13, .13, .02, 2), .012, .016, F, uv_fit="front")
    p0 = Vector((x, y1 - .15, .67))
    p1 = Vector((x + side * .02, y1 - .2, .86))
    tube("steel", [tuple(p0), tuple(p1)], .013, 6)
    ellipsoid("paint_clay", tuple(p1), (.03, .03, .04), seg=10, rings=6)
    col_box("cockpit_sideconsole_%s" % ("port" if side > 0 else "stbd"), (x - .16, y0, 0), (x + .16, y1, .7), "metal_heavy")


# ============================================================================================== comms and log
def wall_console(side, y, screen_key, node, name):
    """A standing console against the cab side wall: cabinet with a wood top, the screen above in a wood bezel."""
    xw = side * A
    sgn = -side           # the console faces inboard
    M = wall_frame((xw, 0, 0), (sgn, 0, 0))
    u = (lambda yy: yy if sgn > 0 else -yy)
    ua, ub = sorted((u(y - .62), u(y + .62)))
    # cabinet
    box("slate_d", (ua, 0, 0), (ub, .44, .92), M, bevel=.025, segs=2)
    for k in range(2):
        a = ua + .04 + k * (ub - ua - .08) / 2
        b = a + (ub - ua - .08) / 2 - .03
        slab("paint_sage", rrect(a, b, .12, .82, .04, 3), .44, .462, M, bevel=.006)
        box("steel", (b - .08, .462, .5), (b - .05, .48, .66), M, bevel=.004)
    box("wood", (ua - .03, -.0, .92), (ub + .03, .50, .97), M, bevel=.015)
    # back panel and screen housing (tilted 10 degrees back)
    sc = Vector((xw + sgn * .25, y, 1.47))
    n = Vector((sgn * math.cos(math.radians(10)), 0, math.sin(math.radians(10))))
    right = Vector((0, 0, 1)).cross(n).normalized()          # the viewer's right
    F = frame(sc, tuple(right), tuple(n))
    W, Hh = .86, .52
    slab("slate_d", rrect(-W / 2 - .12, W / 2 + .12, -Hh / 2 - .12, Hh / 2 + .16, .08, 3), -.15, -.02, F, bevel=.02, segs=2)
    box("slate", (-.06, -.14, -Hh / 2 - .45), (.06, -.04, -Hh / 2 - .1), F, bevel=.01)     # the screen's stand
    rr_ring("wood", -W / 2, W / 2, -Hh / 2, Hh / 2, .04, .07, -.03, .025, F)
    slab(screen_key, rrect(-W / 2, W / 2, -Hh / 2, Hh / 2, .035, 3), -.015, 0.0, F, node=node, uv_fit="front")
    screen_extras(node, sc, n, right, W, Hh, tab=name)
    # a status strip and a speaker grille under the screen
    slab("led_violet" if name == "FRIENDS" else "led_honey", rrect(-.2, .2, Hh / 2 + .09, Hh / 2 + .11, .01, 1), -.02, .005, F)
    for k in range(4):
        box("dark", (-.25, -.02, -Hh / 2 - .105 + k * .022), (.25, -.008, -Hh / 2 - .095 + k * .022), F)
    col_obox("cockpit_%s_console" % node.lower(), M, (ua, 0, 0), (ub, .5, 1.0), "metal_heavy")
    return M, ua, ub, sc, n


def keepsake_shelf(ua, ub):
    """The ship's log keepsakes on the cab's rear wall beside the log: two wood shelves with mementos from past
    matches (no text anywhere). ua..ub along +X."""
    M = wall_frame((0, REAR, 0), (0, -1, 0))                 # u = +X
    for z in (1.18, 1.62):
        box("wood", (ua, 0, z - .03), (ub, .26, z), M, bevel=.008, grain=0)
        for uu in (ua + .06, ub - .06):
            box("slate", (uu - .015, 0, z - .14), (uu + .015, .2, z - .03), M, bevel=.004)
    W = lambda uu, nn, zz: M @ Vector((uu, nn, zz))  # noqa: E731
    mid = (ua + ub) / 2
    # lower shelf: a trophy cup, a model of the ship's drop pod, a stone
    D.trophy(W(ua + .16, .13, 1.18))
    D.model_pod(W(mid + .05, .13, 1.18), M.to_3x3().col[0])
    D.stone(W(ub - .14, .12, 1.18))
    # upper shelf: a framed snapshot, a small plush, a plant
    D.photo_frame(W(ua + .18, .1, 1.62), M)
    D.plush(W(mid + .06, .13, 1.62))
    D.potted_plant(W(ub - .14, .13, 1.62), "kc_shelf_plant", size=.55)


# ============================================================================================== build
def build():
    room("cockpit")
    with in_room("cockpitroof"):        # the canopy frame and the cab shell: hidden in the cutaway overview render
        canopy()
        cab_dressing()
    lower_hull()
    flight_console()
    # floor: wood planks with a deck-plate strip under the console
    from ship_shell import floor
    floor("cockpit_floor", -A, A, -.3, REAR, "floor_wood")
    # pilot and co-pilot seats, side consoles
    seat(0.0, 2.55, "fab_honey", "fab_clay", name="pilot")
    seat(-1.85, 2.85, "fab_sage", "fab_honey", name="copilot")
    side_console(.66, 2.0, 2.95, 1)
    side_console(-.66, 2.0, 2.95, -1)
    # comms (starboard) and the ship's log (port)
    wall_console(-1, 4.42, "scr_comms", "SCREEN_comms", "FRIENDS")
    wall_console(1, 4.42, "scr_log", "SCREEN_log", "HISTORY")
    keepsake_shelf(1.5, 2.95)
    D.headset_hook(Vector((-A + .03, 5.2, 1.45)), -1)
    D.mug(Vector((-A + .3, 3.98, .97)), "paint_clay")
    D.mug(Vector((A - .3, 4.92, .97)), "paint_sage")
    D.rug_oval(Vector((-.9, 4.3, 0)), 2.2, 1.3, "fab_sage_d", "fab_honey")
    # plants: on the console wings and hanging from the arch
    for s in (-1, 1):
        sd = "port" if s > 0 else "stbd"
        D.potted_plant(con_pt(s * 76, .32, ZS + .03), "kc_console_%s" % sd, size=.8)
        D.hanging_plant(Vector((s * 2.55, CY + .15, 2.62)), "kc_hang_%s" % sd, drop=.9)
        # planters hung from the canopy frame: they frame the top corners of the boot view
        th, ph = math.radians(s * 26), math.radians(40)
        hook = dome(th, ph, .07)
        D.hanging_plant(hook, "kc_canopy_%s" % sd, drop=.65, cord=.3)
    # lights: a warm ceiling point in the cab and two low points by the wall consoles (all unshadowed; the big sun
    # through the canopy is the cockpit's key light)
    light("LIGHT_cockpit_cab", (0, 4.9, 2.95), 25, 6.0)
    light("LIGHT_cockpit_comms", (-2.7, 4.42, 2.05), 10, 3.5)
    light("LIGHT_cockpit_log", (2.7, 4.42, 2.05), 10, 3.5)
    # sockets
    fwd = (0, -math.cos(math.radians(5)), math.sin(math.radians(5)))
    socket("BOOT_CAM", EYE, fwd, kind="camera", fov_h_deg=90.0, note="first person in the pilot seat, 5 deg up, no UI")
    socket("STATION_pilot_seat", (0, 2.55, 0), (0, -1, 0), key="F", tab="PLAY", sit=True, cam="CAM_pilot_seat",
           eye_design=list(EYE), host_only=True)
    pitch = math.radians(-19)
    socket("CAM_pilot_seat", (0, 2.38, 1.13), (0, -math.cos(pitch), math.sin(pitch)), kind="camera", fov_v_deg=50.0,
           note="tilt down onto the console screen (SCREEN_pilot, lower ~60 percent); canopy and planet above it")
    socket("STATION_copilot_seat", (-1.85, 2.85, 0), (0, -1, 0), key="F", sit=True, cam="CAM_copilot_seat", tab="")
    socket("CAM_copilot_seat", (-1.85, 2.72, 1.15), (0, -math.cos(math.radians(3)), math.sin(math.radians(3))),
           kind="camera", note="ride-along view out of the canopy")
    for side, nm, tab in ((-1, "comms", "FRIENDS"), (1, "log", "HISTORY")):
        sc = Vector((side * (A - .25), 4.42, 1.47))
        socket("STATION_%s" % nm, (side * 2.62, 4.42, 0), (side, 0, 0), key="C" if nm == "comms" else "L", tab=tab,
               cam="CAM_%s" % nm, sit=False)
        eye = Vector((side * 2.42, 4.42, 1.5))
        socket("CAM_%s" % nm, tuple(eye), look_at(eye, sc), kind="camera", fov_v_deg=45.0,
               note="square on to SCREEN_%s, about 70 percent of the view" % nm)
