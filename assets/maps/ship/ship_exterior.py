"""Rain's ship, outside (LAYOUT.md section 6b; DIRECTION_LOG 23): exterior concept 02's tug body with 01's bubble
canopy, unarmed. Style A paint: cream and sage panels, clay-red stripes, a slate-grey underside, a honey-gold canopy
frame.

It shares the interior's design frame and lines up with it:
- the canopy glass is the cockpit's glass surface (ship_cockpit.dome), its frame the outside of the cockpit's ribs;
- the cab skin is the cockpit cab shell's outer surface, the body clears every interior wall;
- the greenhouse strip (x +-4.3, y 6.6 - 21.0) sits over the lounge and galley skylights at the front and the
  hydroponics bay under its rear half;
- the lounge window and the galley and bunk portholes show on the hull where they are inside;
- the belly docking collar sits round the interior's hatch well, with POD_DOCK where the drop pod's hatch meets it.

No gun barrels, no sensor rods: one short antenna and a sensor dome on the cab roof.
DETAIL[0] = 0 builds LOD1 (far views): fewer segments, no small parts.
"""
import math

import bmesh
from mathutils import Matrix, Vector

import ship_dressing as D
from ship_cockpit import A, CY, DEP, ZS, cab, dome, dome_normal
from ship_lib import (box, cylinder, ellipsoid, emit, emit_keyed, frame, lathe, lathe_keyed, loft, loft_bm, look_at,
                      node_extras, poly, ring, room, rr_ring, rrect, slab, socket, sweep, tube, wall_frame)
from ship_shell import WINDOWS, rect_minus

DETAIL = [1]
ZB = -0.8                    # the belly
KMIN = .62                   # the nose chin narrows to this at the belly
GH = (4.3, 6.6, 21.0)        # greenhouse half width, start, end
HATCH_Y = 22.0
NAC_K = 1.2                  # the engine pods are chunky, like the concepts'
NAC_X, NAC_Z, NAC_R = 8.35, 2.4, 1.82 * NAC_K


def lod(hi, lo):
    return hi if DETAIL[0] else lo


# ============================================================================================== profiles
def kk(z):
    t = max(0.0, min(1.0, (ZS - z) / (ZS - ZB)))
    return KMIN + (1 - KMIN) * (1 - t ** 3) ** (1 / 3)


def rprofile(a, zb, zt, rb, rt, seg=8):
    """A rounded body cross-section (x, z), from the bottom centre round the port side, over the top and back down
    the starboard side: flat keel, round bottom corners, vertical sides, rounded top corners, flat roof."""
    pts = [(0.0, zb), (a - rb, zb)]
    for k in range(1, seg + 1):
        t = -math.pi / 2 + (math.pi / 2) * k / seg
        pts.append((a - rb + rb * math.cos(t), zb + rb + rb * math.sin(t)))
    for k in range(seg + 1):
        t = (math.pi / 2) * k / seg
        pts.append((a - rt + rt * math.cos(t), zt - rt + rt * math.sin(t)))
    pts.append((0.0, zt))
    right = pts[1:-1]
    return pts + [(-x, z) for x, z in reversed(right)]


def cab_profile():
    """The cab: the cockpit cab shell's outer surface above the sill, the nose chin's flanks below it."""
    low = A + .3
    pts = [(0.0, ZB), (low * KMIN, ZB)]
    for k in range(1, 9):
        z = ZB + (ZS - ZB) * k / 8
        pts.append((low * kk(z), z))
    for k in range(25):
        p = cab(1, (math.pi / 2) * k / 24, -.22)
        pts.append((p.x, p.z))
    pts[-1] = (0.0, pts[-1][1])
    right = pts[1:-1]
    return pts + [(-x, z) for x, z in reversed(right)]


def resample(loop, n):
    """n points evenly spaced by arc length round a closed loop, starting at loop[0]."""
    segs = []
    for i in range(len(loop)):
        a, b = loop[i], loop[(i + 1) % len(loop)]
        segs.append(math.hypot(b[0] - a[0], b[1] - a[1]))
    total = sum(segs)
    out = []
    i, acc = 0, 0.0
    for k in range(n):
        t = total * k / n
        while acc + segs[i] < t - 1e-12:
            acc += segs[i]
            i += 1
        a, b = loop[i], loop[(i + 1) % len(loop)]
        f = (t - acc) / segs[i] if segs[i] else 0.0
        out.append((a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f))
    return out


# ============================================================================================== hull
def hull():
    n = lod(112, 56)
    p_cab = resample(cab_profile(), n)
    p_body = resample(rprofile(5.5, ZB, 3.35, 1.3, .75), n)
    p_hold = resample(rprofile(5.5, ZB, 5.5, 1.3, .9), n)
    p_tail = [(x * .96, 2.35 + (z - 2.35) * .97) for x, z in p_hold]
    st = [(CY, p_cab, 1.3), (5.3, p_cab, 1.3), (5.95, p_body, 1.3), (GH[1], p_body, 1.3), (GH[2], p_body, 1.3),
          (21.4, p_body, 1.3), (22.6, p_hold, 2.3), (31.95, p_hold, 2.3), (32.3, p_tail, 2.3)]
    # paint bands by profile index (taken on the body profile): slate belly, cream sides, a clay stripe, sage roof
    keys = ["slate", "paint_cream_l", "paint_clay", "paint_sage"]
    band = []
    top = set()
    for i in range(n):
        x0, z0 = p_body[i]
        x1, z1 = p_body[(i + 1) % n]
        x, z = (x0 + x1) / 2, (z0 + z1) / 2
        if z < .45:
            band.append(0)
        elif 1.85 <= z <= 2.3:
            band.append(2)
        elif z > 2.85:
            band.append(3)                         # a sage cap over the upper edges and the roof
        else:
            band.append(1)
        if z > 3.3 and abs(x) < GH[0] - .02:
            top.add(i)
    for s in range(len(st) - 1):
        (y0, pa, za), (y1, pb, zb) = st[s], st[s + 1]
        bm = bmesh.new()
        ra = [bm.verts.new((x, y0, z)) for x, z in pa]
        rb = [bm.verts.new((x, y1, z)) for x, z in pb]
        open_top = GH[1] - 1e-6 <= y0 and y1 <= GH[2] + 1e-6
        for i in range(n):
            if open_top and i in top:
                continue
            j = (i + 1) % n
            f = bm.faces.new((ra[i], ra[j], rb[j], rb[i]))
            f.material_index = band[i]
        emit_keyed(bm, keys, closed=False, away=(0, (y0 + y1) / 2, (za + zb) / 2))
    # the tail cap
    poly("paint_cream_l", [(x, 32.3, z) for x, z in p_tail], away=(0, 31.0, 2.35))
    seams(p_body, p_hold, top)
    return p_body, p_hold, p_tail


def seams(p_body, p_hold, top):
    """Thin slate panel seams round the hull."""
    if not DETAIL[0]:
        return
    rings = [(y, p_body, 1.3) for y in (5.95, 8.6, 11.2, 13.8, 16.4, 19.0, 21.4)] + \
            [(y, p_hold, 2.3) for y in (24.4, 26.8, 29.2, 31.9)]
    # horizontal seams along the flat sides
    for s in (-1, 1):
        for y0, y1, zs in ((6.0, 21.3, (.62, 2.62)), (22.7, 31.85, (.62, 4.3))):
            for z in zs:
                xa, xb = sorted((s * 5.49, s * 5.515))
                box("slate_d", (xa, y0, z - .02), (xb, y1, z + .02))
    for y, prof, zc in rings:
        out = []
        for x, z in prof:
            d = math.hypot(x, z - zc) or 1.0
            out.append((x + .014 * x / d, z + .014 * (z - zc) / d))
        n = len(out)
        bm = bmesh.new()
        a = [bm.verts.new((x, y - .035, z)) for x, z in out]
        b = [bm.verts.new((x, y + .035, z)) for x, z in out]
        skip = top if GH[1] < y < GH[2] else set()
        for i in range(n):
            if i in skip:
                continue
            j = (i + 1) % n
            bm.faces.new((a[i], a[j], b[j], b[i]))
        emit("slate_d", bm, closed=False, away=(0, y, zc))


def nose():
    """The chin under the canopy, the honey sill ring, the canopy glass and its honey frame, cheek lamps."""
    th_n = lod(32, 16)
    zs = [ZS, ZS - .12, .35, .05, -.25, -.55, ZB]
    low = A + .3
    rings = []
    for z in zs:
        rings.append([(low * kk(z) * math.sin(math.radians(-90 + 180 * k / th_n)),
                       CY - (DEP + .3) * kk(z) * math.cos(math.radians(-90 + 180 * k / th_n)), z) for k in range(th_n + 1)])
    for a in range(len(rings) - 1):
        key = "paint_cream_l" if zs[a + 1] > .1 else "slate"
        loft(key, [rings[a], rings[a + 1]], closed=False, away=(0, CY, (zs[a] + zs[a + 1]) / 2))
    poly("slate", rings[-1] + [(0.0, CY, ZB)], away=(0, CY - 1, ZB + 2))
    # the sill ring: a honey band round the canopy base, and along the cab sides
    loops = []
    for k in range(th_n + 1):
        th = math.radians(-90 + 180 * k / th_n)
        i = Vector((A * math.sin(th), CY - DEP * math.cos(th), 0))
        o = Vector((low * math.sin(th), CY - (DEP + .3) * math.cos(th), 0))
        loops.append([tuple(i + Vector((0, 0, ZS - .03))), tuple(o + Vector((0, 0, ZS - .03))),
                      tuple(o + Vector((0, 0, ZS + .07))), tuple(i + Vector((0, 0, ZS + .07)))])
    loft("paint_honey", loops, closed=True, cap0=True, cap1=True)
    for s in (-1, 1):
        box("paint_honey", (min(s * A, s * low), CY, ZS - .03), (max(s * A, s * low), 5.3, ZS + .07))
    # glass (the cockpit's glass surface, double-sided)
    TH = [math.radians(-90 + 180 * k / lod(24, 12)) for k in range(lod(24, 12) + 1)]
    PH = [math.radians(90 * k / lod(12, 6)) for k in range(lod(12, 6))]
    rows = [[tuple(dome(th, ph, -.012)) for th in TH] for ph in PH]
    rows.append([tuple(Vector((0, CY, ZS + 2.4 + .012)) + Vector((math.sin(th) * .002, 0, 0))) for th in TH])
    emit("glass", loft_bm(rows, closed=False), node="EXT_canopy_glass", closed=False, toward=(0, CY, 1.2))
    # the frame: the outside of the cockpit's ribs, in honey
    pc = math.radians(58)
    paths = [[(math.radians(d), pc * k / 12) for k in range(13)] for d in (-62, -26, 26, 62)]
    paths.append([(math.radians(-90 + 180 * k / 24), pc) for k in range(25)])
    paths.append([(0.0, pc + (math.pi / 2 - pc) * k / 6) for k in range(7)])
    if not DETAIL[0]:
        paths = paths[1:3] + paths[4:5]
    for path in paths:
        pts = [dome(th, ph) for th, ph in path]
        ups = [dome_normal(th, ph) for th, ph in path]
        sweep("paint_honey", [(-.065, -.12), (.065, -.12), (.065, -.01), (-.065, -.01)], pts, ups)
    arch = [(math.radians(90), math.radians(90) * k / 12) for k in range(13)]
    arch += [(math.radians(-90), math.radians(90) * (12 - k) / 12) for k in range(1, 13)]
    pts = [dome(th, ph) for th, ph in arch]
    ups = [dome_normal(th, ph) for th, ph in arch]
    sweep("paint_honey", [(-.13, -.27), (.13, -.27), (.13, .0), (-.13, .0)], pts, ups)
    # cheek lamps
    if DETAIL[0]:
        for s in (-1, 1):
            th = math.radians(s * 52)
            z = .32
            p = Vector((low * kk(z) * math.sin(th), CY - (DEP + .3) * kk(z) * math.cos(th), z))
            n = (p - Vector((0, CY, z))).normalized()
            M = Matrix.Translation(p) @ n.to_track_quat("Z", "Y").to_matrix().to_4x4()
            cylinder("slate", (0, 0, -.05), .2, .1, seg=16, M=M, bevel=.02)
            cylinder("light_bulb", (0, 0, .05), .13, .02, seg=16, M=M)


def greenhouse():
    """The glazed strip along the top: a vaulted glass roof on cream ribs over a planted deck. The deck has dark
    skylight covers over the interior's skylights (node EXT_skylight_covers: hide it if the exterior is ever shown
    together with the interior)."""
    w, y0, y1 = GH
    zb, rise = 3.5, 1.05
    na = lod(16, 8)
    arc = []
    for k in range(na + 1):
        a = math.pi * k / na
        c, s = math.cos(a), math.sin(a)
        arc.append((w * .975 * math.copysign(abs(c) ** (2 / 3), c), zb + rise * abs(s) ** (2 / 3)))
    # sills (they also close the cut edge of the hull roof)
    for s in (-1, 1):
        box("paint_cream_l", (min(s * (w - .2), s * (w + .15)), y0, 3.0), (max(s * (w - .2), s * (w + .15)), y1, zb + .02),
            bevel=.03)
    # deck with openings over the interior skylights (lounge, galley, hydroponics bay), and their covers
    sky = [(2.4, 4.2, 7.0, 9.6), (-3.9, -2.1, 6.6, 7.1), (-4.1, -1.6, 16.6, 21.0)]
    for a, b, c, d in rect_minus((-w + .2, w - .2, y0, y1), sky):
        box("deck_cream", (a, c, 3.0), (b, d, 3.06))
    for a, b, c, d in sky:
        box("glass_dark", (max(a, -w + .2), c, 3.0), (min(b, w - .2), d, 3.045), node="EXT_skylight_covers")
    node_extras("EXT_skylight_covers", note="dark covers over the interior skylights, seen from outside; hide when the "
                "interior is shown together with the exterior")
    # glass vault and end walls
    rows = [[(x, y, z) for x, z in arc] for y in (y0, (y0 + y1) / 2, y1)]
    emit("glass", loft_bm(rows, closed=False), node="EXT_greenhouse_glass", closed=False, toward=(0, (y0 + y1) / 2, zb))
    for y in (y0, y1):
        emit("glass", _poly_bm([(x, y, z) for x, z in arc]), node="EXT_greenhouse_glass", closed=False,
             toward=(0, (y0 + y1) / 2, zb + .3))
    # ribs, ridge, purlins
    step = lod(1.2, 2.4)
    nrib = int(round((y1 - y0) / step))
    for k in range(nrib + 1):
        y = y0 + (y1 - y0) * k / nrib
        pts = [(x, y, z) for x, z in arc]
        ups = [tuple((Vector((x, 0, z - zb + .4))).normalized()) for x, z in arc]
        sweep("paint_cream_l", [(-.055, -.03), (.055, -.03), (.055, .08), (-.055, .08)], pts, ups)
    box("paint_cream_l", (-.08, y0, zb + rise - .02), (.08, y1, zb + rise + .1), bevel=.02)
    if DETAIL[0]:
        for k in (na // 4, 3 * na // 4):
            x, z = arc[k]
            box("paint_cream_l", (x - .05, y0, z - .02), (x + .05, y1, z + .06), bevel=.015)
        # planters along both sides with leafy plants
        for s in (-1, 1):
            y = y0 + .5
            while y < y1 - 1.2:
                ya, yb = y, min(y + 1.6, y1 - .4)
                xa, xb = sorted((s * (w - .25), s * (w - .8)))
                box("wood", (xa, ya, 3.06), (xb, yb, 3.38), bevel=.02, grain=1)
                box("soil", (xa + .05, ya + .05, 3.36), (xb - .05, yb - .05, 3.39))
                D.leaves_bush(None, ((xa + xb) / 2, (ya + yb) / 2, 3.38), .5, .3, n=26, seed=int(y * 10 + s),
                              key="leaf" if int(y) % 2 else "leaf_d", leaf_len=.32, leaf_w=.14, spread=1.3)
                y = yb + .5


def _poly_bm(pts):
    bm = bmesh.new()
    bm.faces.new([bm.verts.new(p) for p in pts])
    return bm


def windows():
    """The lounge window (port) and the galley and bunk portholes (starboard), where they are inside."""
    for nm, (s, y0, y1, z0, z1, r) in WINDOWS.items():
        M = wall_frame((s * 5.5, 0, 0), (s, 0, 0))
        f = (lambda y, s=s: s * y)
        u0, u1 = sorted((f(y0), f(y1)))
        slab("glass_dark", rrect(u0, u1, z0, z1, r, 4), -.02, .012, M)
        if DETAIL[0]:
            rr_ring("paint_honey", u0, u1, z0, z1, r, .09, -.02, .045, M)
            rr_ring("slate", u0 - .09, u1 + .09, z0 - .09, z1 + .09, r + .09, .04, -.02, .03, M)


def side_details():
    """Hold side panels, vent slots, a sensor dome and one short antenna on the cab roof."""
    if not DETAIL[0]:
        return
    for s in (-1, 1):
        M = wall_frame((s * 5.5, 0, 0), (s, 0, 0))
        f = (lambda y, s=s: s * y)
        for y0, y1, z0, z1, key in ((23.4, 25.8, .5, 1.6, "paint_sage"), (27.2, 29.0, 2.7, 3.9, "paint_sage"),
                                    (12.6, 14.2, .45, 1.2, "paint_sage"), (17.0, 20.6, .45, 1.2, "paint_sage")):
            u0, u1 = sorted((f(y0), f(y1)))
            slab(key, rrect(u0, u1, z0, z1, .12, 3), -.01, .025, M, bevel=.008)
        for k in range(3):                                         # the three clay vent slots
            y = 29.9 + k * .32
            u0, u1 = sorted((f(y), f(y + .16)))
            slab("paint_clay", rrect(u0, u1, 2.45, 3.45, .06, 2), -.01, .03, M, bevel=.006)
    ellipsoid("paint_cream_l", (-1.1, 4.75, 3.26), (.3, .3, .26), seg=16, rings=8, zmin=0)
    cylinder("slate", (-1.1, 4.75, 3.22), .34, .06, seg=16)
    tube("steel", [(1.1, 4.95, 3.25), (1.1, 4.95, 3.95)], .018, 6)
    ellipsoid("paint_clay", (1.1, 4.95, 3.97), (.035, .035, .035), seg=8, rings=4)


def nacelles():
    """Two big round engine pods on short pylons near the rear, outboard of the bays and the hold."""
    keys = ["hull_dark", "paint_cream_l", "paint_sage", "paint_clay", "slate"]
    prof = [(0, 23.12), (.5, 23.08), (1.4, 22.9), (1.5, 22.47), (1.62, 22.42), (1.78, 22.6), (1.82, 23.25),
            (1.82, 23.9), (1.82, 25.4), (1.83, 25.45), (1.83, 26.25), (1.82, 26.3), (1.82, 27.6), (1.72, 28.5),
            (1.45, 29.15), (1.3, 29.35), (1.15, 29.4), (1.0, 29.32), (.8, 28.98), (0, 28.92)]
    prof = [(r * NAC_K, y) for r, y in prof]
    segk = [0, 0, 0, 1, 1, 2, 2, 1, 3, 3, 3, 1, 4, 4, 4, 0, 0, 0, 0]
    R = Matrix.Rotation(math.radians(-90), 4, "X")            # lathe axis Z -> +Y, profile z = design y
    for s in (-1, 1):
        c = Matrix.Translation((s * NAC_X, 0, NAC_Z))
        # the profile's z must map to design y: rotating -90 about X sends local +Z to +Y and local +Y to -Z
        lathe_keyed(prof, segk, keys, (0, 0, 0), seg=lod(32, 16), M=c @ R)
        cylinder("engine_glow", (s * NAC_X, 23.05, NAC_Z), .42 * NAC_K, .05, seg=lod(24, 12), axis="-Y")
        if DETAIL[0]:
            for k in range(10):                                # fan blades in the intake
                a = 2 * math.pi * k / 10
                M = Matrix.Translation((s * NAC_X, 23.0, NAC_Z)) @ Matrix.Rotation(a, 4, "Y")
                box("slate", (.45 * NAC_K, -.03, -.07), (1.38 * NAC_K, .03, .07), M @ Matrix.Rotation(math.radians(25), 4, "X"))
            ellipsoid("led_sage" if s > 0 else "led_clay", (s * (NAC_X + NAC_R + .02), 26.0, NAC_Z), (.06, .06, .06), seg=8,
                      rings=6)
        # pylon: a thick faired strut from the hull to the pod, and a slate brace below
        xa, xb = sorted((s * 5.35, s * (NAC_X - NAC_R + .25)))
        box("paint_cream_l", (xa, 23.6, NAC_Z - .38), (xb, 27.1, NAC_Z + .32), bevel=lod(.12, 0))
        box("paint_clay", (xa, 23.6, NAC_Z + .32), (xb, 24.2, NAC_Z + .36))
        box("slate", (xa, 24.6, NAC_Z - .7), (xb, 26.2, NAC_Z - .38), bevel=lod(.06, 0))
        socket("ENGINE_%s" % ("port" if s > 0 else "stbd"), (s * NAC_X, 29.4, NAC_Z), (0, 1, 0), kind="engine",
               note="exhaust centre (FX): thrust points along +Y (design), the nozzle radius is about 1.3 m")


def belly():
    """The docking collar round the hatch well, cradle clamps round the docked pod, POD_DOCK."""
    lathe("slate", [(.8, -1.02), (.98, -1.02), (.98, ZB + .02), (.8, ZB + .02), (.8, -1.02)], (0, HATCH_Y, 0), seg=lod(32, 16))
    if DETAIL[0]:
        for y in (HATCH_Y - 1.25, HATCH_Y + 1.25):
            outer = [(math.cos(a) * 1.0, -1.9 + math.sin(a) * 1.0) for a in [math.radians(20 + 140 * k / 14) for k in range(15)]]
            inner = [(math.cos(a) * .88, -1.9 + math.sin(a) * .88) for a in [math.radians(20 + 140 * k / 14) for k in range(15)]]
            ring("slate", outer, inner, -.09, .09, frame((0, y, 0), (1, 0, 0), (0, -1, 0)), closed=False)
            for sx in (-.75, .75):
                box("slate", (sx - .08, y - .08, -1.45), (sx + .08, y + .08, ZB + .05), bevel=.02)
    socket("POD_DOCK", (0.0, HATCH_Y, -1.0), (0, -1, 0), kind="pod_dock",
           note="drop_pod.glb's root goes here (its hatch meets the docking collar; nose toward the ship's nose)")


def tail():
    """The ramp outline on the tail, hinge pods, chevrons, a dorsal fin with a tail light, RCS blocks."""
    M = wall_frame((0, 32.3, 0), (0, 1, 0))                    # u = -X
    slab("paint_sage_d", rrect(-2.75, 2.75, -.45, 3.85, .5, 4), 0, .04, M, bevel=.01)
    if DETAIL[0]:
        rr_ring("paint_honey", -2.75, 2.75, -.45, 3.85, .5, .08, 0, .055, M)
        for k in range(6):
            v = .3 + k * .55
            box("slate_d", (-2.4, .04, v), (2.4, .07, v + .1), M, bevel=.01)
        for s in (-1, 1):
            cylinder("slate", (s * 2.2, 32.35, -.45), .2, .5, seg=12, axis="X")
        for s in (-1, 1):
            for x, z in ((4.7, .1), (4.6, 4.9)):
                box("slate", (s * x - .25, 32.1, z - .25), (s * x + .25, 32.45, z + .25), bevel=.04)
    # dorsal fin
    fin = [(28.4, 5.48), (32.15, 5.48), (32.25, 6.85), (31.4, 6.95)]
    M2 = frame((0, 0, 0), (0, 1, 0), (1, 0, 0))                # u = +Y, n = +X, v = +Z
    slab("paint_cream_l", fin, -.11, .11, M2, bevel=lod(.03, 0))
    slab("paint_clay", [(31.25, 6.55), (32.2, 6.5), (32.25, 6.85), (31.4, 6.95)], -.115, .115, M2)
    ellipsoid("light_bulb", (0, 32.2, 6.95), (.07, .07, .07), seg=8, rings=6)


def launch_sockets():
    """The 3 - 4 s drop-pod launch shot (LAYOUT section 6): four camera keys and the pod's path. The target body is
    below the ship (design -Z). t_s is the time of each key."""
    cams = [
        ("CAM_launch_0", 0.0, (-26.0, 6.0, -8.5), (0.0, 19.0, 0.5), 45.0, "wide: the ship holds over the body, the pod docked"),
        ("CAM_launch_1", 1.0, (-9.0, 13.5, -6.0), (0.0, 22.0, -2.2), 50.0, "under the belly: the hatch opens, the pod drops"),
        ("CAM_launch_2", 2.2, (4.5, 28.5, -3.5), (0.0, 22.6, -11.0), 55.0,
         "above and behind the pod, looking down past it at the body (concept exterior/04)"),
        ("CAM_launch_3", 3.5, (2.0, 25.5, -17.0), (0.0, 22.8, -45.0), 60.0, "following the pod down toward the body"),
    ]
    for nm, t, eye, tgt, fov, note in cams:
        socket(nm, eye, look_at(eye, tgt), kind="camera", t_s=t, fov_v_deg=fov, note=note)
    pods = [(0.0, (0.0, 22.0, -1.0), (0, -1, 0), (0, 0, 1)),
            (1.0, (0.0, 22.05, -2.6), (0, -.94, -.34), (0, -.34, .94)),
            (2.2, (0.0, 22.6, -11.0), (0, -.34, -.94), (0, -.94, .34)),
            (3.5, (0.0, 22.8, -28.0), (0, 0, -1), (0, -1, 0))]
    for k, (t, pos, fwd, up) in enumerate(pods):
        socket("POD_DROP_%d" % k, pos, fwd, up, kind="pod_path", t_s=t,
               note="the pod's root at time t_s (forward = its nose); it tips nose-down as it falls, retro-thrusters "
                    "firing from POD_DROP_1 on")


def build():
    room("hull")
    hull()
    nose()
    room("greenhouse")
    greenhouse()
    room("hull")
    windows()
    side_details()
    room("engines")
    nacelles()
    room("belly")
    belly()
    room("hull")
    tail()
    launch_sockets()
