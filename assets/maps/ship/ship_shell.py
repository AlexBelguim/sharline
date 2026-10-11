"""The ship's shell: hull walls, partitions, floors, ceilings, doorways and the spine aisle (LAYOUT.md v3).

Rooms (design frame, see ship_lib): every partition is 0.12 m thick, centred on the LAYOUT line.
"""
from mathutils import Vector

import ship_dressing as D
from ship_lib import (T, box, circle2, col_box, col_obox, cylinder, door_frame, frame, in_room, light, loft, node_extras,
                      node_pivot, ring, room, rr_ring, rrect, slab, socket, wall_frame)

H = 2.8            # room ceiling
HOLD_H = 5.0
WT = 0.12          # partition thickness
HULL_T = 0.25
DOOR_H = 2.15
DOOR_R = 0.32

# Doorways off the aisle: (side, y0, y1, kind). kind: open archway | closed slide door.
DOORS = dict(
    galley=("stbd", 6.8, 8.6, "open"), bunk=("stbd", 10.6, 11.8, "open"), head=("stbd", 14.4, 15.4, "closed"),
    hydroponics=("stbd", 18.4, 19.6, "closed"), lounge=("port", 6.8, 8.6, "open"), locker=("port", 12.6, 13.8, "open"),
    workbench=("port", 18.4, 19.6, "closed"),
)
SIGN = dict(galley=1, bunk=2, head=3, hydroponics=6, lounge=10, locker=4, workbench=5)   # door_signs atlas cells


# ============================================================================================== 2D helpers
def rect_minus(r, holes):
    """Rectangles covering r = (a0, a1, b0, b1) minus axis-aligned holes (clipped)."""
    a0, a1, b0, b1 = r
    cuts = sorted({a0, a1} | {max(a0, min(a1, h[0])) for h in holes} | {max(a0, min(a1, h[1])) for h in holes})
    out = []
    for i in range(len(cuts) - 1):
        x0, x1 = cuts[i], cuts[i + 1]
        if x1 - x0 < 1e-6:
            continue
        spans = [(max(b0, h[2]), min(b1, h[3])) for h in holes if h[0] < x1 - 1e-6 and h[1] > x0 + 1e-6 and h[3] > b0 and h[2] < b1]
        spans.sort()
        y = b0
        for s0, s1 in spans:
            if s0 > y + 1e-6:
                out.append((x0, x1, y, s0))
            y = max(y, s1)
        if b1 > y + 1e-6:
            out.append((x0, x1, y, b1))
    return out


def free_spans(a0, a1, blocks, margin=0.0):
    """Intervals of [a0, a1] not covered by blocks [(b0, b1)] (each grown by margin)."""
    bl = sorted((b0 - margin, b1 + margin) for b0, b1 in blocks)
    out = []
    x = a0
    for b0, b1 in bl:
        if b0 > x + 1e-6:
            out.append((x, min(b0, a1)))
        x = max(x, b1)
    if a1 > x + 1e-6:
        out.append((x, a1))
    return [s for s in out if s[1] - s[0] > 0.05]


# ============================================================================================== walls
def wall(name, M, u0, u1, v0, v1, n0, n1, holes=(), key="slate_d", phys="metal_heavy", collide=True):
    """A structural wall slab in frame M (u along, n through, v up) minus rectangular holes [(u0, u1, v0, v1)],
    with matching box colliders."""
    for k, (a, b, c, d) in enumerate(rect_minus((u0, u1, v0, v1), holes)):
        box(key, (a, n0, c), (b, n1, d), M)
        if collide:
            col_obox("%s_%d" % (name, k), M, (a, n0, c), (b, n1, d), phys)


STYLES = {
    # band specs: (key, v0, v1, depth, panel width, gap, radius). None = no band.
    "aisle": dict(base=("slate", .12), wains=("wood", .17, .90, .022, .95, .06, .05), rail=("slate", .92, 1.0, .035),
                  upper=("paint_sage", 1.06, 2.36, .018, 1.25, .07, .08), top=("slate", 2.38, 2.44, .03)),
    "lounge": dict(base=("slate", .12), wains=("wood", .17, .92, .022, 1.0, .06, .05), rail=("wood_dark", .94, 1.0, .03),
                   upper=("paint_sage", 1.05, 2.6, .018, 1.1, .07, .08), top=("wood_dark", 2.66, 2.74, .03)),
    "galley": dict(base=("slate", .12), wains=("paint_sage", .17, .92, .02, .9, .06, .05), rail=("wood", .94, 1.0, .03),
                   upper=("paint_cream_l", 1.05, 2.6, .016, 1.0, .06, .07), top=("wood", 2.66, 2.74, .03)),
    "bunk": dict(base=("slate", .12), wains=("wood", .17, 1.2, .022, .8, .05, .05), rail=("wood_dark", 1.22, 1.28, .03),
                 upper=("paint_cream", 1.33, 2.6, .016, 1.0, .06, .07), top=("wood_dark", 2.66, 2.74, .03)),
    "locker": dict(base=("slate", .12), wains=("wood", .17, .92, .022, .9, .06, .05), rail=("wood_dark", .94, 1.0, .03),
                   upper=("paint_sage", 1.05, 2.6, .016, 1.0, .06, .07), top=("wood_dark", 2.66, 2.74, .03)),
    "bay": dict(base=("slate", .14), wains=("paint_cream", .19, 1.1, .02, 1.2, .06, .04), rail=("slate", 1.12, 1.2, .03),
                upper=("paint_cream_l", 1.25, 2.6, .016, 1.2, .06, .05), top=("slate", 2.66, 2.74, .03)),
    "head": dict(base=("slate", .1), wains=("ceramic", .12, 1.2, .012, .3, .012, .01), rail=("slate", 1.2, 1.25, .02),
                 upper=("paint_cream_l", 1.3, 2.6, .012, 1.0, .05, .05), top=None),
    "hold": dict(base=("slate", .16), wains=("paint_sage_d", .2, 1.25, .022, 1.6, .08, .06), rail=("slate", 1.28, 1.38, .04),
                 upper=("paint_sage", 1.45, 4.55, .02, 1.6, .08, .1), top=("slate", 4.62, 4.72, .04)),
    "cockpit": dict(base=("slate", .12), wains=("wood", .17, .76, .022, .9, .06, .05), rail=None, upper=None, top=None),
}


def dress(M, u0, u1, style, holes=(), ribs=(), H_=H, frames_margin=.14):
    """Panel a wall face: kick plate, wainscot panels, rail, inset upper panels, cornice. holes are openings (no
    panels there), ribs are u positions of structural frames (panels stop short of them)."""
    st = STYLES[style]
    blocks_for = lambda v0, v1: [(h[0], h[1]) for h in holes if h[2] < v1 and h[3] > v0]  # noqa: E731
    rib_blocks = [(r - .09, r + .09) for r in ribs]
    if st.get("base"):
        key, hgt = st["base"]
        for a, b in free_spans(u0, u1, blocks_for(0, hgt), frames_margin * .7):
            box(key, (a, 0, 0), (b, .03, hgt), M, bevel=.008)
    for band in ("wains", "upper"):
        spec = st.get(band)
        if not spec:
            continue
        key, v0, v1, d, pw, gap, r = spec
        if band == "upper":
            v1 = min(v1, H_ - .2)
        cells = []
        for a, b in free_spans(u0, u1, blocks_for(v0, v1) + rib_blocks, frames_margin):
            n = max(1, round((b - a) / pw))
            w = (b - a) / n
            cells += [(a + k * w + gap / 2, a + (k + 1) * w - gap / 2, v0, v1) for k in range(n)]
        # over and under a window: shorter panels across the window's width
        for h in holes:
            if not (h[2] < v1 and h[3] > v0) or h[2] < .05:
                continue
            for sv0, sv1 in ((v0, h[2] - frames_margin - .02), (h[3] + frames_margin + .02, v1)):
                if sv1 - sv0 < .16:
                    continue
                for a, b in free_spans(max(u0, h[0] - frames_margin), min(u1, h[1] + frames_margin), rib_blocks, 0):
                    n = max(1, round((b - a) / pw))
                    w = (b - a) / n
                    cells += [(a + k * w + gap / 2, a + (k + 1) * w - gap / 2, sv0, sv1) for k in range(n)]
        for pa, pb, c0, c1 in cells:
            if pb - pa < .12:
                continue
            slab(key, rrect(pa, pb, c0, c1, min(r, (c1 - c0) * .3), 3), 0, d, M, bevel=min(.008, d * .4),
                 grain=2 if key.startswith("wood") else None)
    for band in ("rail", "top"):
        spec = st.get(band)
        if not spec:
            continue
        key, v0, v1, d = spec
        if band == "top":
            v0, v1 = min(v0, H_ - .14), min(v1, H_ - .06)
        for a, b in free_spans(u0, u1, blocks_for(v0, v1), frames_margin * .7):
            box(key, (a, 0, v0), (b, d, v1), M, bevel=.008)


def doorway(name, M, u0, u1, n_back, n_front, kind="open", side_sign=1, sign_cell=None, leaf_keys=("paint_cream", "paint_clay")):
    """A rounded-top doorway through a wall: slate portal frame, wood inner lining, door plate pictogram; closed doors
    get a slide-door leaf node DOOR_<name> (with its own collider)."""
    door_frame("slate", u0, u1, 0, DOOR_H, DOOR_R, .11, n_back - .035, n_front + .035, M)
    door_frame("wood", u0 + .005, u1 - .005, 0, DOOR_H - .005, DOOR_R - .005, .028, n_back - .002, n_front + .002, M)
    if sign_cell is not None:
        for face_n, flip in ((n_front + .035, 1), (n_back - .035, -1)):
            uc = u1 + .32 if flip > 0 else u0 - .32
            sign_plate(M, uc, 1.55, face_n, flip, sign_cell)
    if kind == "closed":
        node = "DOOR_" + name
        mid = (n_back + n_front) / 2
        leaf = rrect(u0 - .02, u1 + .02, 0.005, DOOR_H + .02, DOOR_R, 4, corners=(0, 0, 1, 1))
        slab(leaf_keys[0], leaf, mid - .025, mid + .025, M, bevel=.01, node=node)
        # a clay band and a handle recess on both faces
        for s in (1, -1):
            n_a, n_b = (mid + .025, mid + .034) if s > 0 else (mid - .034, mid - .025)
            box(leaf_keys[1], (u0 + .06, n_a, 1.0), (u1 - .06, n_b, 1.12), M, bevel=.004, node=node)
            box("slate", (u0 + .08, n_a, 1.3), (u0 + .14, n_b + .006, 1.62), M, bevel=.006, node=node)
            box("slate", (u0 + .14, n_a, .3), (u1 - .14, n_b, .36), M, bevel=.003, node=node)
        col_obox("door_" + name, M, (u0, mid - .03, 0), (u1, mid + .03, DOOR_H), "sheet_metal", parent=node)
        c = M @ Vector(((u0 + u1) / 2, mid, 0))
        ax = M.to_3x3().col[0].normalized()
        node_extras(node, kind="slide_door", state="closed", slide_axis_design=[round(v, 4) for v in ax],
                    slide_open_m=round(u1 - u0 + .04, 3), centre_design=[round(v, 4) for v in c],
                    note="closed today (reserved for the hideout / the head); slide along slide_axis to open")
        node_pivot(node, tuple(c))


def sign_plate(M, uc, vc, n_face, flip, cell, size=.17):
    """A pictogram plate (door_signs atlas, 4 x 3 cells, no letters)."""
    o = M @ Vector((uc, n_face, vc))
    u = M.to_3x3().col[0] * flip
    n = M.to_3x3().col[1] * flip
    F = frame(o, u, n)
    s = size / 2
    cx, cy = cell % 4, cell // 4
    su, sv = size / .25, size * 3
    u0 = -s - cx / 4 * su
    v0 = -s - (1 - (cy + 1) / 3) * sv
    slab("signs", rrect(-s, s, -s, s, .025, 2), 0, .012, F, uv_fit=(0, 2, (u0, v0), (su, sv)))
    box("slate", (-s - .015, -.004, -s - .015), (s + .015, .004, s + .015), F, bevel=.004)


# ============================================================================================== floors and ceilings
def floor(name, x0, x1, y0, y1, key="floor_wood", z=0.0, t=.08, collide=True, holes=()):
    for k, (a, b, c, d) in enumerate(rect_minus((x0, x1, y0, y1), holes)):
        box(key, (a, c, z - t), (b, d, z), grain=1)
        if collide:
            col_box("%s_%d" % (name, k), (a, c, z - .3), (b, d, z), "metal_heavy" if key.startswith("deck") else "wood_thick",
                    walkable=True)


def ceiling(name, x0, x1, y0, y1, z=H, holes=(), panels=True, lights=(), panel_key="paint_cream_l", base_key="paint_cream",
            panel_w=1.2, along="y", t=.15, collide=True, beams=None):
    """A ceiling slab with inset panels and emissive light panels. lights: [(x0, x1, y0, y1)] (emissive). All
    ceilings go into the one "roof" mesh group (one draw call per material for the whole ship)."""
    with in_room("roof"):
        _ceiling(name, x0, x1, y0, y1, z, holes, panels, lights, panel_key, base_key, panel_w, along, t, collide, beams)


def _ceiling(name, x0, x1, y0, y1, z, holes, panels, lights, panel_key, base_key, panel_w, along, t, collide, beams):
    for k, (a, b, c, d) in enumerate(rect_minus((x0, x1, y0, y1), holes)):
        box(base_key, (a, c, z), (b, d, z + t))
        if collide:
            col_box("%s_%d" % (name, k), (a, c, z), (b, d, z + .3), "sheet_metal")
    if panels:
        span = (y0, y1) if along == "y" else (x0, x1)
        blocks = [(h[2], h[3]) if along == "y" else (h[0], h[1]) for h in list(holes) + list(lights)]
        for a, b in free_spans(span[0] + .08, span[1] - .08, blocks, .1):
            n = max(1, round((b - a) / panel_w))
            w = (b - a) / n
            for k in range(n):
                pa, pb = a + k * w + .04, a + (k + 1) * w - .04
                if along == "y":
                    rect = (x0 + .1, x1 - .1, pa, pb)
                else:
                    rect = (pa, pb, y0 + .1, y1 - .1)
                ceiling_panel(panel_key, rect, z)
    for (a, b, c, d) in lights:
        ceiling_panel("slate", (a - .05, b + .05, c - .05, d + .05), z, depth=.03)
        ceiling_panel("light_panel", (a, b, c, d), z, depth=.04)
    if beams:
        bkey, positions, bw, bd = beams
        for p in positions:
            if along == "y":
                box(bkey, (x0, p - bw / 2, z - bd), (x1, p + bw / 2, z), bevel=.01, grain=0)
            else:
                box(bkey, (p - bw / 2, y0, z - bd), (p + bw / 2, y1, z), bevel=.01, grain=1)


def ceiling_panel(key, rect, z, depth=.02, r=.07):
    """An inset panel hanging just below the ceiling plane (rounded corners, seen from below)."""
    a, b, c, d = rect
    # frame: u = -X, n = -Z (toward a viewer below), v = n x u = +Y
    M = frame((0, 0, z), (-1, 0, 0), (0, 0, -1))
    with in_room("roof"):
        slab(key, rrect(-b, -a, c, d, r, 3), 0, depth, M, bevel=min(.006, depth * .4))


# ============================================================================================== the aisle
AISLE_X = .94
RIBS = (6.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0)
HATCH = (0.0, 22.0)                 # the belly hatch over the docked drop pod (LAYOUT x = 22 m)
HATCH_HOLE = (-.8, .8, 21.2, 22.8)  # the opening in the deck under the hatch ring


def aisle_profile(off=0.0):
    """The aisle cross-section (x, z), floor to floor over the top, offset inward by `off`."""
    x = AISLE_X - off
    return [(-x, 0.0), (-x, 2.42 - off * .4), (-.56 + off * .4, H - off), (.56 - off * .4, H - off), (x, 2.42 - off * .4), (x, 0.0)]


def aisle_rib(y, depth=.16, key="slate"):
    M = frame((0, y, 0), (1, 0, 0), (0, -1, 0))
    outer = aisle_profile(-.005)
    inner = aisle_profile(.10)
    ring(key, outer, inner, -depth / 2, depth / 2, M, closed=False)
    # a honey-wood inner strip on the rib face
    ring("wood", aisle_profile(.10), aisle_profile(.12), -depth / 2 + .025, depth / 2 - .025, M, closed=False)


def build_aisle():
    room("aisle")
    # floors: planks with a woven runner up to the bays, deck plates in the boarding area by the hatch
    floor("aisle_floor", -1.06, 1.06, 5.94, 16.0, "floor_wood")      # runs under the aisle walls: no slot at doorways
    floor("aisle_floor_boarding", -1.06, 1.06, 16.0, 22.06, "deck", holes=[HATCH_HOLE])
    box("rug_runner", (-.55, 6.4, 0), (.55, 15.7, .012))
    # chamfer soffits with warm light strips (the aisle's indirect light)
    for s in (-1, 1):
        for a, b in [(6.08, 9.92), (10.08, 11.92), (12.08, 13.92), (14.08, 15.92), (16.08, 17.92), (18.08, 19.92), (20.08, 21.92)]:
            loft("paint_cream", [[(s * AISLE_X, a, 2.42), (s * AISLE_X, a, H), (s * .56, a, H)],
                                 [(s * AISLE_X, b, 2.42), (s * AISLE_X, b, H), (s * .56, b, H)]], closed=True, cap0=True, cap1=True)
            # light strip on the sloped face
            nx, nz = -s * .707, -.707
            px, pz = s * (AISLE_X - .17), 2.42 + .17
            pts = [(px - s * .05 + nx * .012, a + .15, pz + .05 + nz * .012), (px + s * .05 + nx * .012, a + .15, pz - .05 + nz * .012)]
            loft("light_strip", [pts, [(p[0], b - .15, p[2]) for p in pts]], closed=False, toward=(0, (a + b) / 2, 1.2))
    # ceiling between the soffits
    ceiling("aisle_ceiling", -.56, .56, 5.94, 22.0, panels=False, base_key="paint_cream")
    for a, b in [(6.08, 9.92), (10.08, 11.92), (12.08, 13.92), (14.08, 15.92), (16.08, 17.92), (18.08, 19.92), (20.08, 21.92)]:
        ceiling_panel("paint_cream_l", (-.5, .5, a + .06, b - .06), H, depth=.02)
        mid = (a + b) / 2
        ceiling_panel("slate", (-.2, .2, mid - .32, mid + .32), H - .02, depth=.02)
        ceiling_panel("light_panel", (-.15, .15, mid - .27, mid + .27), H - .04, depth=.02)
    for y in RIBS:
        aisle_rib(y)
    # spawn pads for visiting friends (two columns of four, 1 m apart; pad 0 nearest the hatch)
    k = 0
    for y in (20.6, 19.3, 18.0, 16.7):       # LAYOUT rows 17.0 .. 20.9, moved 0.3 m forward to clear the hatch ring
        for x in (.5, -.5):
            spawn_pad(x, y)
            socket("SPAWN_PAD_%d" % k, (x, y, 0.0), (0, -1, 0), kind="spawn_pad", index=k, wave="first; a second wave reuses the pads 1 s later")
            k += 1
    # wall planters between the doorways, and low vent grilles
    for side, y in ((-1, 9.3), (1, 11.0), (-1, 13.0), (1, 15.0), (-1, 17.0)):
        aisle_planter(side, y)
    for side, y in ((-1, 16.9), (1, 16.9), (-1, 20.9), (1, 20.9), (1, 9.4)):
        M, f = xwall_frame(side * AISLE_X, -side)
        u = f(y)
        box("slate", (u - .25, 0, .16), (u + .25, .02, .36), M, bevel=.006)
        for k in range(4):
            box("slate_d", (u - .21, .02, .19 + k * .042), (u + .21, .026, .21 + k * .042), M)
    # aisle lights: three warm points (unshadowed)
    light("LIGHT_aisle_0", (0, 8.0, 2.55), 30, 6.0)
    light("LIGHT_aisle_1", (0, 13.0, 2.55), 30, 6.0)
    light("LIGHT_aisle_2", (0, 19.0, 2.55), 30, 6.0)


def aisle_planter(side, y):
    """A wood planter box on slate brackets on an aisle wall, with a leafy plant and a trailing vine (FOL_)."""
    x = side * AISLE_X
    M, f = xwall_frame(x, -side)
    u = f(y)
    box("wood", (u - .28, 0, 1.42), (u + .28, .17, 1.6), M, bevel=.012, grain=None)
    box("wood_dark", (u - .3, 0, 1.6), (u + .3, .19, 1.625), M, bevel=.006)
    for du in (-.2, .2):
        box("slate", (u + du - .015, 0, 1.3), (u + du + .015, .15, 1.42), M, bevel=.004)
    c = M @ Vector((u, .085, 1.6))
    box("soil", (c.x - .07, c.y - .26, 1.59), (c.x + .07, c.y + .26, 1.605))
    D.leaves_bush(D.fol_volume("aisle_planter_%s_%d" % ("port" if side > 0 else "stbd", int(y * 10)), "bush",
                               (c.x - .2, c.y - .3, 1.6), (c.x + .2, c.y + .3, 1.95), density=1.2),
                  c, .25, .2, n=20, seed=int(y * 10), key="leaf", leaf_len=.15, leaf_w=.075)
    D.wall_vine(c + Vector((0, 0, .02)), "aisle_vine_%s_%d" % ("port" if side > 0 else "stbd", int(y * 10)), .4, .7)


def spawn_pad(x, y):
    cylinder("slate", (x, y, 0), .34, .03, seg=24, bevel=.01)
    ring("pad_glow", circle2(0, 0, .30, 24), circle2(0, 0, .25, 24), 0, .012, frame((x, y, .03), (1, 0, 0), (0, 0, 1)))
    cylinder("paint_sage", (x, y, .03), .245, .008, seg=24)


# ============================================================================================== walls of every room
ROOM_STYLE = dict(galley="galley", bunk="bunk", head="head", hydroponics="bay", lounge="lounge", locker="locker",
                  workbench="bay", hold="hold")
# Room extents (inner faces): x0, x1, y0, y1
ROOMS = dict(
    galley=(-5.0, -1.06, 6.06, 9.94), bunk=(-5.0, -1.06, 10.06, 13.94), head=(-5.0, -1.06, 14.06, 15.94),
    hydroponics=(-5.0, -1.06, 16.06, 21.94), lounge=(1.06, 5.0, 6.06, 11.94), locker=(1.06, 5.0, 12.06, 15.94),
    workbench=(1.06, 5.0, 16.06, 21.94), hold=(-5.0, 5.0, 22.06, 32.0),
)
# Hull windows: (side, y0, y1, z0, z1, radius)
WINDOWS = dict(
    lounge=(1, 6.9, 11.1, 1.0, 1.95, .3), galley=(-1, 9.0, 9.6, 1.2, 1.8, .26), bunk=(-1, 11.35, 11.85, .98, 1.48, .22),
)


def xwall_frame(x, s):
    """Frame of a face perpendicular to X at x, facing s*X (u = s*Y)."""
    return wall_frame((x, 0, 0), (s, 0, 0)), (lambda y: s * y)


def ywall_frame(y, s):
    """Frame of a face perpendicular to Y at y, facing s*Y (u = -s*X)."""
    return wall_frame((0, y, 0), (0, s, 0)), (lambda x: -s * x)


def span(f, a, b):
    return tuple(sorted((f(a), f(b))))


def door_holes(side):
    return [(y0, y1) for nm, (sd, y0, y1, _k) in DOORS.items() if sd == side]


def window(M, u0, u1, v0, v1, r, n_back, n_front, name):
    """A hull window: slate frame through the hull with bolts, a honey-wood trim ring, glass (+ collision)."""
    rr_ring("slate", u0, u1, v0, v1, r, .12, n_back - .01, n_front + .04, M)
    rr_ring("wood", u0 - .005, u1 + .005, v0 - .005, v1 + .005, r, .035, n_front + .02, n_front + .055, M)
    slab("glass", rrect(u0, u1, v0, v1, r, 4), (n_back + n_front) / 2 - .006, (n_back + n_front) / 2 + .006, M)
    # bolts round the frame
    per = 2 * (u1 - u0) + 2 * (v1 - v0)
    n = max(8, int(per / .22))
    pts = rrect(u0 - .06, u1 + .06, v0 - .06, v1 + .06, r + .06, 6)
    # resample the loop evenly
    seglen = [((pts[(i + 1) % len(pts)][0] - pts[i][0]) ** 2 + (pts[(i + 1) % len(pts)][1] - pts[i][1]) ** 2) ** .5
              for i in range(len(pts))]
    total = sum(seglen)
    for k in range(n):
        t = total * k / n
        i = 0
        while t > seglen[i]:
            t -= seglen[i]
            i += 1
        a, b = pts[i], pts[(i + 1) % len(pts)]
        f = t / seglen[i] if seglen[i] else 0
        u, v = a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f
        cylinder("steel", (0, 0, 0), .012, .012, seg=8, M=M @ T(u, n_front + .04, v, rx=-90))
    mid = (n_back + n_front) / 2
    col_obox("window_%s_glass" % name, M, (u0, mid - .01, v0), (u1, mid + .01, v1), "glass")
    col_obox("window_%s_clip" % name, M, (u0, mid - .01, v0), (u1, mid + .01, v1), "glass", kind="player_clip")


def build_walls():
    """Every structural wall with its colliders, the room-side panelling, door frames and hull windows."""
    room("shell")
    # ---- aisle walls (starboard at x = -1, port at x = +1)
    for side, xa, s in (("stbd", -AISLE_X, 1), ("port", AISLE_X, -1)):
        M, f = xwall_frame(xa, s)
        holes = [span(f, y0, y1) + (0.0, DOOR_H) for y0, y1 in door_holes(side)]
        ua, ub = span(f, 6.06, 21.94)
        wall("aisle_wall_%s" % side, M, ua, ub, 0, H, -WT, 0, holes)
        room("aisle")
        dress(M, ua, ub, "aisle", holes, ribs=[f(r) for r in RIBS])
        for nm, (sd, y0, y1, kind) in DOORS.items():
            if sd != side:
                continue
            u0, u1 = span(f, y0, y1)
            doorway(nm, M, u0, u1, -WT, 0, kind, sign_cell=SIGN.get(nm))
        room("shell")
        # room side
        Mb, fb = xwall_frame(xa - s * WT, -s)
        hb = [span(fb, y0, y1) + (0.0, DOOR_H) for y0, y1 in door_holes(side)]
        for nm, (x0, x1, y0, y1) in ROOMS.items():
            if nm == "hold" or (side == "stbd") != (x1 < 0):
                continue
            room(nm)
            a, b = span(fb, y0, y1)
            dress(Mb, a, b, ROOM_STYLE[nm], hb)
    # ---- partitions between rooms
    parts = [(10.0, -5.0, -1.06, "galley", "bunk"), (14.0, -5.0, -1.06, "bunk", "head"), (16.0, -5.0, -1.06, "head", "hydroponics"),
             (12.0, 1.06, 5.0, "lounge", "locker"), (16.0, 1.06, 5.0, "locker", "workbench")]
    for y, x0, x1, ra, rb in parts:
        room("shell")
        M, f = ywall_frame(y - WT / 2, -1)
        a, b = span(f, x0, x1)
        wall("partition_%s_%s" % (ra, rb), M, a, b, 0, H, -WT, 0)
        room(ra)
        dress(M, a, b, ROOM_STYLE[ra])
        room(rb)
        Mb, fb = ywall_frame(y + WT / 2, 1)
        a, b = span(fb, x0, x1)
        dress(Mb, a, b, ROOM_STYLE[rb])
    # ---- front wall (y = 6): cab behind, galley and lounge in front, the aisle portal
    room("shell")
    M, f = ywall_frame(6.0 + WT / 2, 1)
    a, b = span(f, -5.25, 5.25)
    portal = span(f, -AISLE_X, AISLE_X) + (0.0, H)
    wall("front_wall", M, a, b, 0, 3.3, -WT, 0, [portal])
    for s in (-1, 1):       # fill the portal's top corners above the aisle chamfers
        loft("slate_d", [[(s * AISLE_X, 5.94, 2.42), (s * AISLE_X, 5.94, H), (s * .56, 5.94, H)],
                         [(s * AISLE_X, 6.06, 2.42), (s * AISLE_X, 6.06, H), (s * .56, 6.06, H)]], cap0=True, cap1=True)
    for nm in ("galley", "lounge"):
        x0, x1, _y0, _y1 = ROOMS[nm]
        room(nm)
        a, b = span(f, x0, x1)
        dress(M, a, b, ROOM_STYLE[nm])
    # ---- rear wall (y = 22): bays in front, the hold behind, the aisle portal
    room("shell")
    M, f = ywall_frame(22.0 + WT / 2, 1)
    a, b = span(f, -5.25, 5.25)
    portal = span(f, -AISLE_X, AISLE_X) + (0.0, H)
    wall("rear_wall", M, a, b, 0, HOLD_H, -WT, 0, [portal])
    for s in (-1, 1):
        loft("slate_d", [[(s * AISLE_X, 21.94, 2.42), (s * AISLE_X, 21.94, H), (s * .56, 21.94, H)],
                         [(s * AISLE_X, 22.06, 2.42), (s * AISLE_X, 22.06, H), (s * .56, 22.06, H)]], cap0=True, cap1=True)
    room("hold")
    dress(M, a + .25, b - .25, "hold", [portal], H_=HOLD_H)
    Mb, fb = ywall_frame(22.0 - WT / 2, -1)
    for nm in ("hydroponics", "workbench"):
        x0, x1, _y0, _y1 = ROOMS[nm]
        room(nm)
        a2, b2 = span(fb, x0, x1)
        dress(Mb, a2, b2, ROOM_STYLE[nm])
    # ---- hull walls
    for s, xs in ((-1, -5.0), (1, 5.0)):
        room("shell")
        M, f = xwall_frame(xs, -s)
        side_rooms = [nm for nm, r in ROOMS.items() if (r[1] < 0) == (s < 0) and nm != "hold"]
        holes = []
        for nm, (ws, y0, y1, z0, z1, r) in WINDOWS.items():
            if ws == s:
                holes.append(span(f, y0, y1) + (z0, z1))
        a, b = span(f, 5.94, 22.06)
        wall("hull_%s_rooms" % ("port" if s > 0 else "stbd"), M, a, b, 0, H, -HULL_T, 0, holes)
        a, b = span(f, 22.06, 32.0)
        wall("hull_%s_hold" % ("port" if s > 0 else "stbd"), M, a, b, 0, HOLD_H, -HULL_T, 0)
        for nm, (ws, y0, y1, z0, z1, r) in WINDOWS.items():
            if ws != s:
                continue
            room(nm)
            u0, u1 = span(f, y0, y1)
            window(M, u0, u1, z0, z1, r, -HULL_T, 0, nm)
        for nm in side_rooms:
            x0, x1, y0, y1 = ROOMS[nm]
            room(nm)
            a, b = span(f, y0, y1)
            dress(M, a, b, ROOM_STYLE[nm], holes)
        room("hold")
        a, b = span(f, 22.06, 32.0)
        dress(M, a + .2, b - .2, "hold", (), ribs=[f(y) for y in (24.0, 26.0, 28.0, 30.0)], H_=HOLD_H)


def build_rooms_floors_ceilings():
    """Floors and ceilings of the side rooms and the hold (the aisle and the cockpit build their own)."""
    spec = dict(
        galley=("floor_wood", dict(lights=[(-3.4, -2.6, 7.4, 8.6)], holes=[(-3.9, -2.1, 6.5, 7.1)])),
        bunk=("floor_wood", dict(lights=[(-2.6, -2.0, 11.6, 12.4)])),
        head=("deck_cream", dict(lights=[], panels=True)),
        hydroponics=("deck_cream", dict(lights=[], holes=[(-4.4, -1.6, 16.6, 21.4)])),
        lounge=("floor_wood", dict(lights=[(2.2, 3.0, 10.2, 11.2)], holes=[(2.4, 4.2, 7.0, 9.6)])),
        locker=("floor_wood", dict(lights=[(3.4, 4.0, 12.7, 13.5)])),
        workbench=("deck_cream", dict(lights=[(2.6, 3.4, 17.0, 17.8), (2.6, 3.4, 20.2, 21.0)])),
    )
    for nm, (fkey, cs) in spec.items():
        x0, x1, y0, y1 = ROOMS[nm]
        room(nm)
        floor("%s_floor" % nm, x0, x1, y0, y1, fkey)
        holes = cs.get("holes", [])
        ceiling("%s_ceiling" % nm, x0, x1, y0, y1, H, holes=holes, lights=cs.get("lights", []), along="x" if nm != "hydroponics" else "y")
        for k, (a, b, c, d) in enumerate(holes):
            skylight(a, b, c, d, H, nm, k)


def skylight(x0, x1, y0, y1, z, name, k):
    with in_room("roof"):
        _skylight(x0, x1, y0, y1, z, name, k)


def _skylight(x0, x1, y0, y1, z, name, k):
    """A glazed roof panel under the ship's greenhouse strip: slate frame, wood mullions, glass (the game draws the sky)."""
    M = frame((0, 0, z), (-1, 0, 0), (0, 0, -1))
    rr_ring("slate", -x1, -x0, y0, y1, .1, .09, -.16, .05, M)
    n = max(1, round((y1 - y0) / .7))
    for i in range(1, n):
        yy = y0 + (y1 - y0) * i / n
        box("wood", (x0, yy - .03, z - .04), (x1, yy + .03, z + .02), bevel=.006, grain=0)
    box("wood", ((x0 + x1) / 2 - .03, y0, z - .035), ((x0 + x1) / 2 + .03, y1, z + .015), bevel=.006, grain=1)
    slab("glass", rrect(-x1, -x0, y0, y1, .1, 3), -.10, -.088, M)
    col_box("skylight_%s_%d" % (name, k), (x0, y0, z + .08), (x1, y1, z + .1), "glass")
