"""The fjord range's built structures for the art kit (DIRECTION_LOG 37: the HQ and the deck as a real modular kit,
the tunnel, the side rooms, the arena, the grenade yard).

Every collision brush is dressed in place, face by face, so the art stands on the collision: faces another brush
covers are left out; a wall's face takes the exterior style (cream panels between chamfered dark pilasters, a dark
plinth and cornice, recessed windows with lit interiors, inset teal strips) or the interior style (dark wainscot,
cream panels, an acoustic upper band, a teal dado strip) by what it looks into; roofs carry roofing with drifted
snow; ceilings carry light panels. Area pieces with no brush of their own (the HQ's corner blocks and hangar door,
the deck's beams and bay lights, the tunnel's lining, ribs and portal, the gantries, the arena's stand details, the
scoreboard, the side rooms' holo frames) are added from the layout.
"""
import math

import kit_layout as LY
import kitlib as K

GROUND_EPS = 0.05


# ---------------------------------------------------------------------------------------------- solids index
class Solids:
    """The solid brushes' boxes in a coarse grid, for "is this point inside another brush" tests."""

    def __init__(self, brushes):
        self.cell = 8.0
        self.grid = {}
        self.boxes = []
        for b in brushes:
            if b["kind"] not in ("solid", "solid_non_walkable"):
                continue
            if b["look"] in ("Invisible", "Water"):
                continue
            bx = (tuple(b["min"]), tuple(b["max"]))
            self.boxes.append(bx)
            (x0, y0, _), (x1, y1, _) = bx
            for i in range(int(math.floor(x0 / self.cell)), int(math.floor(x1 / self.cell)) + 1):
                for j in range(int(math.floor(y0 / self.cell)), int(math.floor(y1 / self.cell)) + 1):
                    self.grid.setdefault((i, j), []).append(bx)

    def inside(self, p, skip=None):
        for bx in self.grid.get((int(math.floor(p[0] / self.cell)), int(math.floor(p[1] / self.cell))), ()):
            if bx is skip or bx == skip:
                continue
            (x0, y0, z0), (x1, y1, z1) = bx
            if x0 < p[0] < x1 and y0 < p[1] < y1 and z0 < p[2] < z1:
                return True
        return False


def interior_of(p):
    for (x0, y0, x1, y1, z1) in LY.INTERIORS:
        if x0 < p[0] < x1 and y0 < p[1] < y1 and -0.1 < p[2] < z1:
            return (x0, y0, x1, y1, z1)
    return None


# ---------------------------------------------------------------------------------------------- faces
class Face:
    """A vertical face of a box: its outward normal along x or y, its span (u along the face, left to right seen
    from outside) and heights."""

    def __init__(self, axis, c, sign, a0, a1, z0, z1):
        self.axis, self.c, self.sign = axis, c, sign
        self.a0, self.a1, self.z0, self.z1 = a0, a1, z0, z1
        self.width = a1 - a0
        # the viewer's right, seen from outside: up x N
        if axis == "x":
            self.r = (0.0, -sign)  # N = (sign, 0): right = (0, -sign)... along y
        else:
            self.r = (sign, 0.0)   # N = (0, sign): right = (sign, 0)

    def world(self, u, w, z):
        """u from the face's left edge (seen from outside), w outward from the plane."""
        if self.axis == "x":
            y = self.a1 - u if self.sign > 0 else self.a0 + u
            return (self.c + self.sign * w, y, z)
        x = self.a0 + u if self.sign > 0 else self.a1 - u
        return (x, self.c + self.sign * w, z)

    def quad(self, acc, mat, u0, u1, z0, z1, w=0.0, cols=None, uvs=None):
        if u1 - u0 < 1e-3 or z1 - z0 < 1e-3:
            return
        acc.face(mat, [self.world(u0, w, z0), self.world(u1, w, z0), self.world(u1, w, z1), self.world(u0, w, z1)],
                 cols=cols, uvs=uvs)

    def box(self, acc, mat, u0, u1, w0, w1, z0, z1, chamfer=0.0, skip=("bottom",)):
        """A box on the face (u, w, z ranges), axis-aligned in the world."""
        p0 = self.world(u0, w0, z0)
        p1 = self.world(u1, w1, z1)
        x0, x1 = sorted((p0[0], p1[0]))
        y0, y1 = sorted((p0[1], p1[1]))
        if chamfer > 0:
            K.cbox(acc, mat, x0, y0, z0, x1, y1, z1, c=chamfer)
        else:
            K.box(acc, mat, x0, y0, z0, x1, y1, z1, skip=skip)


def box_faces(b):
    (x0, y0, z0), (x1, y1, z1) = b["min"], b["max"]
    return {
        "s": Face("y", y0, -1, x0, x1, z0, z1),
        "n": Face("y", y1, 1, x0, x1, z0, z1),
        "w": Face("x", x0, -1, y0, y1, z0, z1),
        "e": Face("x", x1, 1, y0, y1, z0, z1),
    }


def face_hidden(solids, f, me):
    """True if other brushes cover the whole face (5 sample points just in front of it)."""
    us = (0.5, 0.08, 0.92)
    zs = (0.5, 0.08, 0.92)
    for (u, z) in ((0.5, 0.5), (us[1], zs[1]), (us[2], zs[1]), (us[1], zs[2]), (us[2], zs[2])):
        p = f.world(f.width * u, 0.03, f.z0 + (f.z1 - f.z0) * z)
        if not solids.inside(p, me):
            return False
    return True


def top_hidden(solids, b, me):
    (x0, y0, _), (x1, y1, z1) = b["min"], b["max"]
    for (u, v) in ((0.5, 0.5), (0.1, 0.1), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9)):
        if not solids.inside((x0 + (x1 - x0) * u, y0 + (y1 - y0) * v, z1 + 0.03), me):
            return False
    return True


def bottom_hidden(solids, b, me):
    (x0, y0, z0), (x1, y1, _) = b["min"], b["max"]
    if z0 < GROUND_EPS:
        return True
    for (u, v) in ((0.5, 0.5), (0.1, 0.1), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9)):
        if not solids.inside((x0 + (x1 - x0) * u, y0 + (y1 - y0) * v, z0 - 0.03), me):
            return False
    return True


# ---------------------------------------------------------------------------------------------- facade styles
WINDOWED = [LY.HQ, LY.SIDE_HALL]


def windowed(f):
    p = f.world(f.width / 2, -0.2, 1.0)
    return any(LY.inside(p[0], p[1], r, 0.5) for r in WINDOWED) and f.z1 - f.z0 >= 4.5 and f.z0 < 0.2


def bays(f, target=6.0):
    n = max(1, int(round(f.width / target)))
    return [f.width * k / n for k in range(n + 1)]


def window_uvs(seed):
    """A window's slice of the lit interiors (fj_window_interior: two rooms side by side): each window shows a
    different part of one room, at about the window's proportions."""
    room = 0.5 if K.hash2(seed, 7) > 0.5 else 0.0
    u0 = room + K.hash2(seed, 3) * (0.5 - 0.24)
    v0 = 0.12 + K.hash2(seed, 5) * 0.2
    return [(u0, v0), (u0 + 0.24, v0), (u0 + 0.24, v0 + 0.55), (u0, v0 + 0.55)]


def exterior_wall(acc, f, top_exposed, seed):
    """Cream panels between chamfered dark pilasters, a plinth, a cornice, windows and teal strips."""
    z0, z1 = f.z0, f.z1
    on_ground = z0 < 0.2
    plinth = 0.55 if on_ground else z0
    cornice = top_exposed and z1 >= 3.4
    field_top = z1 - 0.55 if cornice else z1
    if f.width <= 0.75:
        # a door's jamb or a wall's end: a dark frame
        f.quad(acc, "Graphite", 0.0, f.width, z0, z1)
        return
    if on_ground:
        f.box(acc, "Graphite", 0.0, f.width, 0.0, 0.08, 0.0, plinth, chamfer=0.04)
    if cornice:
        f.box(acc, "Graphite", -0.02, f.width + 0.02, 0.0, 0.15, z1 - 0.55, z1, chamfer=0.05)
    edges = bays(f)
    win = windowed(f)
    wz0, wz1 = 2.1, 3.7
    # the cream field, cut round the windows
    if win:
        f.quad(acc, "Cream", 0.0, f.width, plinth, wz0)
        f.quad(acc, "Cream", 0.0, f.width, wz1, field_top)
        cursor = 0.0
        for k in range(len(edges) - 1):
            a, b = edges[k], edges[k + 1]
            bay = b - a
            if bay < 2.8:
                continue
            ww = min(bay - 1.4, 3.4)
            wa, wb = a + (bay - ww) / 2, a + (bay + ww) / 2
            f.quad(acc, "Cream", cursor, wa, wz0, wz1)
            cursor = wb
            # the recess, its frame and the lit glass
            d = 0.16
            f.quad(acc, "Window", wa, wb, wz0, wz1, w=-d, uvs=window_uvs(seed * 31 + k))
            p = [f.world(wa, 0.0, wz0), f.world(wa, 0.0, wz1), f.world(wa, -d, wz1), f.world(wa, -d, wz0)]
            acc.face("Graphite", p)
            p = [f.world(wb, -d, wz0), f.world(wb, -d, wz1), f.world(wb, 0.0, wz1), f.world(wb, 0.0, wz0)]
            acc.face("Graphite", p)
            acc.face("Graphite", [f.world(wa, -d, wz1), f.world(wa, 0.0, wz1), f.world(wb, 0.0, wz1),
                                  f.world(wb, -d, wz1)])
            acc.face("Graphite", [f.world(wa, 0.0, wz0), f.world(wa, -d, wz0), f.world(wb, -d, wz0),
                                  f.world(wb, 0.0, wz0)])
            f.box(acc, "Graphite", wa - 0.12, wb + 0.12, 0.0, 0.07, wz0 - 0.16, wz0, skip=())  # sill
            f.box(acc, "Graphite", wa - 0.12, wb + 0.12, 0.0, 0.05, wz1, wz1 + 0.12, skip=())  # head
            f.box(acc, "StripTeal", wa, wb, 0.0, 0.08, wz1 + 0.12, wz1 + 0.16, skip=())
        f.quad(acc, "Cream", cursor, f.width, wz0, wz1)
    else:
        f.quad(acc, "Cream", 0.0, f.width, plinth, field_top)
    # panel seams (thin dark lines) and the teal strip under the cornice, per bay
    for zs in (1.7, 4.9):
        if plinth + 0.2 < zs < field_top - 0.2 and not (win and wz0 - 0.2 < zs < wz1 + 0.3):
            f.box(acc, "Graphite", 0.0, f.width, 0.0, 0.012, zs - 0.02, zs + 0.02, skip=())
    for k in range(len(edges) - 1):
        a, b = edges[k], edges[k + 1]
        mid = (a + b) / 2
        if b - a > 2.0:
            f.box(acc, "Graphite", mid - 0.02, mid + 0.02, 0.0, 0.012, plinth, field_top, skip=())
        if cornice and b - a > 1.6:
            f.box(acc, "StripTeal", a + 0.45, b - 0.45, 0.0, 0.03, field_top - 0.35, field_top - 0.27, skip=())
    # pilasters at the bay edges (not at the very ends of short faces)
    if f.z1 - f.z0 >= 2.4:
        for k, u in enumerate(edges):
            if f.width < 3.0 and 0 < k < len(edges) - 1:
                continue
            uc = min(max(u, 0.32), f.width - 0.32)
            f.box(acc, "Graphite", uc - 0.3, uc + 0.3, 0.0, 0.17, plinth if on_ground else z0,
                  field_top if cornice else z1, chamfer=0.06)


def interior_wall(acc, f, top_exposed):
    z0, z1 = f.z0, f.z1
    if f.width <= 0.75:
        f.quad(acc, "Graphite", 0.0, f.width, z0, z1)
        return
    wain = 1.1 if z0 < 0.2 else z0
    if z0 < 0.2:
        f.box(acc, "Graphite", 0.0, f.width, 0.0, 0.05, 0.0, wain, skip=("bottom",))
        f.box(acc, "StripTeal", 0.0, f.width, 0.05, 0.065, wain, wain + 0.05, skip=())
    upper = 3.6 if z1 > 4.2 else z1
    f.quad(acc, "Cream", 0.0, f.width, wain, upper)
    if upper < z1:
        f.quad(acc, "AcousticDark", 0.0, f.width, upper, z1)
        f.box(acc, "Graphite", 0.0, f.width, 0.0, 0.04, upper - 0.06, upper + 0.04, skip=())
    n = max(1, int(round(f.width / 2.4)))
    for k in range(1, n):
        u = f.width * k / n
        f.box(acc, "Graphite", u - 0.02, u + 0.02, 0.0, 0.012, wain, upper, skip=())


def concrete_wall(acc, f, top_exposed):
    """The grenade yard's and the kill house's concrete: panels with dark joints, a coping on top."""
    if f.width <= 0.75:
        f.quad(acc, "Graphite", 0.0, f.width, f.z0, f.z1)
        return
    f.quad(acc, "Concrete", 0.0, f.width, f.z0, f.z1)
    n = max(1, int(round(f.width / 3.0)))
    for k in range(1, n):
        u = f.width * k / n
        f.box(acc, "ConcreteDark", u - 0.025, u + 0.025, 0.0, 0.01, f.z0, f.z1, skip=())
    if f.z0 < 0.2:
        f.box(acc, "ConcreteDark", 0.0, f.width, 0.0, 0.02, 0.0, 0.3, skip=())


# ---------------------------------------------------------------------------------------------- tops and bottoms
def roof_top(acc, x0, y0, x1, y1, z, seed, snow=True):
    acc.face("Roofing", [(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)])
    if not snow or (x1 - x0) < 2.5 or (y1 - y0) < 2.5:
        return
    # wind-packed snow: long drifts against the north and west edges (the wind comes off the mountain), a few
    # torn patches out on the roof
    def drift(ax, ay, bx, by, depth, inward):
        n = max(3, int(math.hypot(bx - ax, by - ay) / 1.5))
        ix, iy = inward
        pts_out, pts_in = [], []
        for k in range(n + 1):
            t = k / n
            px, py = ax + (bx - ax) * t, ay + (by - ay) * t
            w = depth * (0.35 + 0.65 * K.hash2(seed + 11, k)) * math.sin(math.pi * min(1.0, t * 1.15 + 0.02)) ** 0.5
            pts_out.append((px, py, z + 0.05))
            pts_in.append((px + ix * w, py + iy * w, z + 0.015))
        for k in range(n):
            # (both edges run with the roof on their right: this order faces up)
            acc.face("Snow", [pts_in[k], pts_in[k + 1], pts_out[k + 1], pts_out[k]],
                     cols=[(0.9, 0.93, 1.0, 1.0), (0.9, 0.93, 1.0, 1.0), (1.0, 1.0, 1.0, 1.0), (1.0, 1.0, 1.0, 1.0)])
    e = 0.05
    drift(x0 + e, y1 - e, x1 - e, y1 - e, min(4.0, (y1 - y0) * 0.35), (0.0, -1.0))
    drift(x0 + e, y0 + e, x0 + e, y1 - e, min(3.0, (x1 - x0) * 0.3), (1.0, 0.0))
    # the lee edges hold a little too
    drift(x1 - e, y0 + e, x0 + e, y0 + e, min(1.6, (y1 - y0) * 0.2), (0.0, 1.0))
    drift(x1 - e, y1 - e, x1 - e, y0 + e, min(1.4, (x1 - x0) * 0.2), (-1.0, 0.0))
    area = (x1 - x0) * (y1 - y0)
    n = max(1, int(area / 70.0))
    for k in range(n):
        cx = x0 + 2.0 + (x1 - x0 - 4.0) * K.hash2(seed, k * 3 + 1)
        cy = y0 + 2.0 + (y1 - y0 - 4.0) * K.hash2(seed, k * 3 + 2)
        r = 1.0 + 2.2 * K.hash2(seed, k * 3 + 3)
        pts = []
        m = 11
        for i in range(m):
            a = 2 * math.pi * i / m
            rr = r * (0.45 + 0.7 * K.hash2(seed * 7 + k, i))
            px = min(max(cx + rr * 1.6 * math.cos(a), x0 + 0.05), x1 - 0.05)
            py = min(max(cy + rr * 0.55 * math.sin(a), y0 + 0.05), y1 - 0.05)
            pts.append((px, py, z + 0.025))
        acc.face("Snow", pts, cols=(0.95, 0.97, 1.0, 1.0))


def ceiling(acc, x0, y0, x1, y1, z, lights=True):
    acc.face("Graphite", [(x0, y0, z), (x0, y1, z), (x1, y1, z), (x1, y0, z)])
    if not lights or (x1 - x0) < 2.0 or (y1 - y0) < 2.0:
        return
    nx = max(1, int((x1 - x0) / 4.0))
    ny = max(1, int((y1 - y0) / 4.0))
    for i in range(nx):
        for j in range(ny):
            cx = x0 + (x1 - x0) * (i + 0.5) / nx
            cy = y0 + (y1 - y0) * (j + 0.5) / ny
            K.box(acc, lambda f: "LampCool" if f == "bottom" else "Graphite", cx - 0.6, cy - 0.3, z - 0.06,
                  cx + 0.6, cy + 0.3, z, skip=("top",))


# ---------------------------------------------------------------------------------------------- the dressing
SIDE_MATS = {
    "Metal": "Graphite", "Prop": "Cream", "Target": "Steel", "Glass": "Glass", "Accent": "AccentAmber",
    "Gravel": "Gravel", "Ice": "Ice", "Vehicle": "Graphite",
}
TOP_MATS = {
    "Metal": "Graphite", "Prop": "Graphite", "Target": "Steel", "Glass": "Glass", "Accent": "AccentAmber",
    "Gravel": "Gravel", "Ice": "Ice", "Vehicle": "Graphite",
}


def floor_mat(look, x, y):
    if look == "Snow":
        return "Snow"
    if look == "Ice":
        return "Ice"
    if look == "Gravel":
        return "Gravel"
    if look == "Accent":
        return "PadTeal"
    if LY.inside(x, y, LY.SIDE_HALL):
        return "Slate"
    if LY.inside(x, y, LY.READY_ROOM):
        return "Slate"
    if LY.inside(x, y, LY.COURSE_ZONE) or any(LY.inside(x, y, r) for r in LY.COURSE_PATH):
        return "Rubber"
    if LY.inside(x, y, (-20.5, -10.5, 30.5, 0.5)) or LY.inside(x, y, LY.RECOIL_LAB):
        return "Deck"
    return "Concrete"


def wedge(acc, mat, x0, y0, z0, x1, y1, z1, rise, side_mat):
    """A ramp: its top rises from z0 to z1 toward `rise`; a hazard edge along its sides' tops."""
    if rise == "north":
        acc.face(mat, [(x0, y0, z0), (x1, y0, z0), (x1, y1, z1), (x0, y1, z1)])
        acc.face(side_mat, [(x1, y1, z0), (x0, y1, z0), (x0, y1, z1), (x1, y1, z1)])
        acc.face(side_mat, [(x0, y1, z0), (x0, y0, z0), (x0, y1, z1)])
        acc.face(side_mat, [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1)])
    elif rise == "south":
        acc.face(mat, [(x1, y1, z0), (x0, y1, z0), (x0, y0, z1), (x1, y0, z1)])
        acc.face(side_mat, [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)])
        acc.face(side_mat, [(x0, y1, z0), (x0, y0, z0), (x0, y0, z1)])
        acc.face(side_mat, [(x1, y0, z0), (x1, y1, z0), (x1, y0, z1)])
    elif rise == "east":
        acc.face(mat, [(x0, y0, z0), (x1, y0, z1), (x1, y1, z1), (x0, y1, z0)])
        acc.face(side_mat, [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1)])
        acc.face(side_mat, [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1)])
        acc.face(side_mat, [(x1, y1, z0), (x0, y1, z0), (x1, y1, z1)])
    else:
        acc.face(mat, [(x1, y1, z0), (x0, y1, z1), (x0, y0, z1), (x1, y0, z0)])
        acc.face(side_mat, [(x0, y1, z0), (x0, y0, z0), (x0, y0, z1), (x0, y1, z1)])
        acc.face(side_mat, [(x0, y0, z0), (x1, y0, z0), (x0, y0, z1)])
        acc.face(side_mat, [(x1, y1, z0), (x0, y1, z0), (x0, y1, z1)])


def dress_brushes(acc, brushes, solids, skip_boxes):
    """Every solid brush not built by a prop, terrain or the cliffs, dressed face by face."""
    count = 0
    for idx, b in enumerate(brushes):
        look, kind = b["look"], b["kind"]
        if kind not in ("solid", "solid_non_walkable") or look in ("Invisible", "Water", "Rock", "Snow"):
            continue
        (x0, y0, z0), (x1, y1, z1) = b["min"], b["max"]
        me = (tuple(b["min"]), tuple(b["max"]))
        if me in skip_boxes:
            continue
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        if abs(z1) < 1e-3 and z0 <= LY.GROUND_BOTTOM + 0.01:
            acc.face(floor_mat(look, cx, cy), [(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)])
            if look == "Accent":
                pad_frame(acc, x0, y0, x1, y1)
            continue
        if z1 <= -2.9 and z0 <= LY.GROUND_BOTTOM + 0.01:
            acc.face("Concrete", [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)])
            continue
        if b["ramp"]:
            wedge(acc, "Concrete", x0, y0, z0, x1, y1, z1, b["ramp"], "ConcreteDark")
            continue
        count += 1
        seed = idx
        top_exp = not top_hidden(solids, b, me)
        for name, f in box_faces(b).items():
            if face_hidden(solids, f, me):
                continue
            inner = interior_of(f.world(f.width / 2, 0.4, (f.z0 + f.z1) / 2))
            if look == "Wall":
                if inner:
                    interior_wall(acc, f, top_exp)
                else:
                    exterior_wall(acc, f, top_exp, seed)
            elif look == "Roof":
                # fascia: dark, a teal strip on outside edges
                f.quad(acc, "Graphite", 0.0, f.width, f.z0, f.z1)
                if not inner and f.width > 1.0 and f.z1 - f.z0 >= 0.25:
                    f.box(acc, "StripTeal", 0.0, f.width, 0.0, 0.03, f.z0 + 0.08, f.z0 + 0.14, skip=())
            elif look == "Concrete":
                if f.z1 - f.z0 >= 2.0:
                    concrete_wall(acc, f, top_exp)
                else:
                    f.quad(acc, "Concrete", 0.0, f.width, f.z0, f.z1)
                    if f.z1 - f.z0 > 0.6 and f.width > 0.8:
                        f.box(acc, "ConcreteDark", 0.0, f.width, 0.0, 0.01, f.z1 - 0.12, f.z1, skip=())
                # the movement course's obstacles: a hazard foot and a teal line under the top, read at a run
                if LY.inside(cx, cy, LY.COURSE_ZONE) and f.width > 0.8 and f.z1 - f.z0 >= 0.9:
                    if f.z0 < 0.2:
                        f.box(acc, "Hazard", 0.0, f.width, 0.0, 0.012, f.z0, f.z0 + 0.25, skip=())
                    f.box(acc, "StripTeal", 0.1, f.width - 0.1, 0.0, 0.014, f.z1 - 0.24, f.z1 - 0.19, skip=())
            else:
                f.quad(acc, SIDE_MATS.get(look, "Concrete"), 0.0, f.width, f.z0, f.z1)
        if top_exp:
            thick = min(x1 - x0, y1 - y0)
            if look in ("Wall", "Roof") and z1 >= 3.5 and thick >= 1.0:
                roof_top(acc, x0, y0, x1, y1, z1, seed)
            elif look in ("Wall", "Concrete") and thick < 1.0:
                acc.face("ConcreteDark" if look == "Concrete" else "Graphite",
                         [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)])
            elif look == "Concrete":
                mat = "Deck" if LY.inside(cx, cy, LY.THROW_DECK) else ("Rubber" if LY.inside(cx, cy, LY.COURSE_ZONE)
                                                                       else "Concrete")
                acc.face(mat, [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)])
            else:
                acc.face(TOP_MATS.get(look, "Concrete"), [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)])
        if not bottom_hidden(solids, b, me):
            inner = interior_of(((x0 + x1) / 2, (y0 + y1) / 2, z0 - 0.3))
            if look == "Roof" and inner:
                deck = LY.inside(cx, cy, LY.DECK_ROOF)
                ceiling(acc, x0, y0, x1, y1, z0, lights=not deck)
            else:
                acc.face("Graphite", [(x0, y0, z0), (x0, y1, z0), (x1, y1, z0), (x1, y0, z0)])
    print(f"FJORD dressed {count} solid brushes")


def pad_frame(acc, x0, y0, x1, y1):
    """A lit pad's dark rim and glowing corner marks."""
    if x1 - x0 > 4.0 or y1 - y0 > 4.0:
        # a long accent strip (the spawn strip, the start grid): an edge line only
        for (a, b) in (((x0, y0), (x1, y0)), ((x1, y1), (x0, y1))):
            acc.face("StripTeal", [(a[0], a[1] - 0.05 if a[1] == y0 else a[1], 0.008),
                                   (b[0], b[1] - 0.05 if b[1] == y0 else b[1], 0.008),
                                   (b[0], b[1] + 0.05 if b[1] == y0 else b[1] + 0.05, 0.008),
                                   (a[0], a[1] + 0.05 if a[1] == y0 else a[1] + 0.05, 0.008)][::1])
        return
    t, z = 0.08, 0.008
    for (ax, ay, bx, by) in ((x0, y0, x1, y0 + t), (x0, y1 - t, x1, y1), (x0, y0 + t, x0 + t, y1 - t),
                             (x1 - t, y0 + t, x1, y1 - t)):
        acc.face("Graphite", [(ax, ay, z), (bx, ay, z), (bx, by, z), (ax, by, z)])
    L = 0.35
    for (cx, cy, sx, sy) in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x1, y1, -1, -1), (x0, y1, 1, -1)):
        for (ax, ay, bx, by) in ((cx, cy, cx + sx * L, cy + sy * 0.05), (cx, cy, cx + sx * 0.05, cy + sy * L)):
            lo_x, hi_x = sorted((ax, bx))
            lo_y, hi_y = sorted((ay, by))
            acc.face("StripTeal", [(lo_x, lo_y, z + 0.004), (hi_x, lo_y, z + 0.004), (hi_x, hi_y, z + 0.004),
                                   (lo_x, hi_y, z + 0.004)])


# ---------------------------------------------------------------------------------------------- the HQ
def hq(acc):
    x0, y0, x1, y1 = LY.HQ
    h = LY.HQ_H
    # big chamfered dark corner blocks (the concept's chunky frame), proud of both faces
    for (cx, cy) in ((x0, y0), (x1, y0), (x0, -24.0), (x1, y1 - 0.6)):
        K.cbox(acc, "Graphite", cx - 0.45, cy - 0.45, 0.0, cx + 0.45, cy + 0.45, h + 0.75, c=0.18)
        K.box(acc, "StripTeal", cx - 0.47, cy - 0.47, h - 1.1, cx + 0.47, cy + 0.47, h - 1.0, skip=("top", "bottom"))
    # the hangar door on the south face, facing the landing pad: recessed, slatted, edge-lit
    dx0, dx1, dh = -6.5, 6.5, 6.2
    K.cbox(acc, "Graphite", dx0 - 0.7, y0 - 0.35, 0.0, dx0, y0 + 0.05, dh + 0.6, c=0.12)
    K.cbox(acc, "Graphite", dx1, y0 - 0.35, 0.0, dx1 + 0.7, y0 + 0.05, dh + 0.6, c=0.12)
    K.cbox(acc, "Graphite", dx0 - 0.7, y0 - 0.35, dh, dx1 + 0.7, y0 + 0.05, dh + 0.9, c=0.12)
    for k in range(8):
        z = 0.1 + k * dh / 8
        K.box(acc, "GraphiteLight" if k % 2 else "Graphite", dx0, y0 - 0.12, z, dx1, y0 - 0.02, z + dh / 8 - 0.06,
              skip=("bottom",))
    K.box(acc, "StripAmber", dx0 + 0.2, y0 - 0.37, dh + 0.25, dx1 - 0.2, y0 - 0.35, dh + 0.35, skip=())
    for sx in (dx0 - 0.35, dx1 + 0.35):
        K.box(acc, "StripTeal", sx - 0.05, y0 - 0.37, 0.4, sx + 0.05, y0 - 0.35, dh - 0.3, skip=())
    # entrance portals: chunky dark frames round the east hall's mouth and the Ready Room's door onto the deck
    hy0, hy1 = LY.HALL_Y
    K.cbox(acc, "Graphite", x1, hy0 - 0.7, 0.0, x1 + 0.28, hy0, 3.7, c=0.08)
    K.cbox(acc, "Graphite", x1, hy1, 0.0, x1 + 0.28, hy1 + 0.7, 3.7, c=0.08)
    K.cbox(acc, "Graphite", x1, hy0 - 0.7, 3.0, x1 + 0.28, hy1 + 0.7, 3.7, c=0.08)
    for yy in (hy0 - 0.1, hy1 + 0.04):
        K.box(acc, "StripTeal", x1 + 0.28, yy, 0.3, x1 + 0.3, yy + 0.06, 2.9, skip=())
    ry = LY.READY_ROOM[3] + 0.2
    K.cbox(acc, "Graphite", -4.7, ry, 0.0, -4.0, ry + 0.25, 3.6, c=0.06)
    K.cbox(acc, "Graphite", 4.0, ry, 0.0, 4.7, ry + 0.25, 3.6, c=0.06)
    K.cbox(acc, "Graphite", -4.7, ry, 3.0, 4.7, ry + 0.25, 3.6, c=0.06)
    K.box(acc, "StripTeal", -4.0, ry + 0.25, 3.0, 4.0, ry + 0.27, 3.06, skip=())
    for xx in (-4.1, 4.04):
        K.box(acc, "StripTeal", xx, ry + 0.25, 0.3, xx + 0.06, ry + 0.27, 2.9, skip=())
    # the roof's antennas (thin, no collision: nobody stands up there): a lattice mast with a red beacon, a whip
    # cluster, a small dish on a stand, a pipe rail round the plant units
    mx, my = 22.0, -55.0
    for (ax, ay) in ((mx - 0.35, my - 0.35), (mx + 0.35, my - 0.35), (mx, my + 0.35)):
        K.cylinder(acc, "Graphite", ax, ay, h, h + 7.5, 0.045, n=6, r_top=0.03)
    for k in range(10):
        z = h + 0.4 + 0.7 * k
        K.beam(acc, "Graphite", (mx - 0.33, my - 0.33, z), (mx + 0.33, my - 0.33, z + 0.35), 0.03, 0.03)
        K.beam(acc, "Graphite", (mx + 0.33, my - 0.33, z + 0.35), (mx, my + 0.33, z + 0.7), 0.03, 0.03)
    K.cylinder(acc, "RingRed", mx, my, h + 7.5, h + 7.75, 0.12, n=8)
    for (wx, wy, wh) in ((-16.0, -56.0, 4.0), (-15.4, -56.3, 3.2), (-16.5, -55.5, 2.6)):
        K.cylinder(acc, "Graphite", wx, wy, h, h + wh, 0.035, n=6, r_top=0.015)
    K.cylinder(acc, "Graphite", 10.0, -55.5, h, h + 1.2, 0.08, n=8)
    K.cylinder(acc, "CreamDark", 10.0, -55.8, h + 1.1, h + 1.35, 0.75, n=14, r_top=0.95)
    for (ux, uy, uw, ud) in ((-3.0, -50.0, 6.0, 3.6), (18.0, -46.0, 4.5, 3.2)):
        rx0, ry0, rx1, ry1 = ux - uw / 2 - 0.8, uy - ud / 2 - 0.8, ux + uw / 2 + 0.8, uy + ud / 2 + 0.8
        for (px, py) in ((rx0, ry0), (rx1, ry0), (rx1, ry1), (rx0, ry1)):
            K.cylinder(acc, "PaintAmber", px, py, h, h + 1.0, 0.03, n=6)
        for (a, b) in (((rx0, ry0), (rx1, ry0)), ((rx1, ry0), (rx1, ry1)), ((rx1, ry1), (rx0, ry1)),
                       ((rx0, ry1), (rx0, ry0))):
            K.beam(acc, "PaintAmber", (a[0], a[1], h + 1.0), (b[0], b[1], h + 1.0), 0.05, 0.05)
            K.beam(acc, "PaintAmber", (a[0], a[1], h + 0.5), (b[0], b[1], h + 0.5), 0.04, 0.04)
    # the landing pad's markings: ring, cross, edge lights
    lx, ly = 0.0, -82.0
    K.ring(acc, "StripAmber", lx, ly, 10.2, 10.45, 0.0, 2 * math.pi, 0.008)
    K.ring(acc, "LaneLine", lx, ly, 6.0, 6.12, 0.0, 2 * math.pi, 0.008)
    for (a, b) in (((-3.0, -0.25), (3.0, 0.25)), ((-0.25, -3.0), (0.25, 3.0))):
        acc.face("StripWhite", [(lx + a[0], ly + a[1], 0.008), (lx + b[0], ly + a[1], 0.008),
                                (lx + b[0], ly + b[1], 0.008), (lx + a[0], ly + b[1], 0.008)])
    for k in range(16):
        a = 2 * math.pi * k / 16
        px, py = lx + 12.0 * math.cos(a), ly + 12.0 * math.sin(a)
        K.cylinder(acc, "Graphite", px, py, 0.0, 0.12, 0.18, n=8)
        K.cylinder(acc, "LampWarm" if k % 2 else "StripTeal", px, py, 0.12, 0.17, 0.12, n=8)


# ---------------------------------------------------------------------------------------------- the deck
def deck(acc):
    rx0, ry0, rx1, ry1 = LY.DECK_ROOF
    z = LY.DECK_ROOF_Z
    # beams under the roof at every partition, spanning to the front edge; a front beam on the columns
    for k in range(LY.BAY_COUNT + 1):
        x = LY.BAY_X0 + LY.BAY_WIDTH * k
        K.box(acc, "Graphite", x - 0.12, ry0 + 0.2, z - 0.42, x + 0.12, ry1, z, skip=("top",))
    K.box(acc, "Graphite", rx0 + 0.3, 1.4, z - 0.5, rx1 - 0.1, 1.9, z, skip=("top",))
    K.box(acc, "StripTeal", rx0 + 0.3, 1.38, z - 0.36, rx1 - 0.1, 1.4, z - 0.3, skip=())
    # a light bar over each bay's bench, and a soft strip along the back
    for i in range(LY.BAY_COUNT):
        xc = LY.BAY_X0 + LY.BAY_WIDTH * (i + 0.5)
        K.box(acc, lambda f: "LampCool" if f == "bottom" else "Graphite", xc - 1.2, -1.2, z - 0.36, xc + 1.2, -0.85,
              z - 0.3, skip=("top",))
    K.box(acc, lambda f: "LampCool" if f == "bottom" else "Graphite", -19.5, -8.6, z - 0.12, 29.5, -8.3, z,
          skip=("top",))
    # the firing line: an amber strip on the deck's front edge
    K.box(acc, "StripAmber", LY.DECK[0], -0.12, 0.0, LY.DECK[2], 0.0, 0.015, skip=("bottom",))


# ---------------------------------------------------------------------------------------------- the tunnel
def tunnel(acc):
    x0, y0, x1, y1 = LY.TUNNEL
    h = LY.TUNNEL_H
    acc.face("Tunnel", [(x0, y1, 0), (x0, y0, 0), (x0, y0, h), (x0, y1, h)])
    acc.face("Tunnel", [(x1, y0, 0), (x1, y1, 0), (x1, y1, h), (x1, y0, h)])
    acc.face("Graphite", [(x0, y0, h), (x1, y0, h), (x1, y1, h), (x0, y1, h)][::-1])
    # the far end: a dark backstop with an amber frame
    acc.face("AcousticDark", [(x1, y1, 0), (x0, y1, 0), (x0, y1, h), (x1, y1, h)][::-1])
    K.box(acc, "StripAmber", x0 + 0.5, y1 - 0.05, h - 0.6, x1 - 0.5, y1, h - 0.5, skip=())
    # ribs every 12 m with a light panel between them; teal strips along the ceiling's edges
    y = y0 + 6.0
    k = 0
    while y < y1 - 2.0:
        K.cbox(acc, "Graphite", x0, y - 0.3, 0.0, x0 + 0.4, y + 0.3, h, c=0.08)
        K.cbox(acc, "Graphite", x1 - 0.4, y - 0.3, 0.0, x1, y + 0.3, h, c=0.08)
        K.box(acc, "Graphite", x0, y - 0.3, h - 0.5, x1, y + 0.3, h, skip=("top",))
        K.box(acc, lambda f: "LampCool" if f == "bottom" else "Graphite", -2.0, y + 5.5, h - 0.1, 2.0, y + 6.5, h,
              skip=("top",))
        K.box(acc, "StripTeal", x0 + 0.42, y - 0.05, 0.3, x0 + 0.45, y + 0.05, 2.2, skip=())
        K.box(acc, "StripTeal", x1 - 0.45, y - 0.05, 0.3, x1 - 0.42, y + 0.05, 2.2, skip=())
        y += 12.0
        k += 1
    for x in (x0 + 0.6, x1 - 0.9):
        K.box(acc, "StripTeal", x, y0 + 2.0, h - 0.12, x + 0.3, y1 - 2.0, h - 0.04, skip=())
    # the gantries over the 400 and 500 m lines: a beam on the two posts (props), lamps, amber edge
    for d in LY.TUNNEL_LINES:
        yy = d + 1.5
        K.cbox(acc, "Graphite", x0 + 0.2, yy - 0.3, h - 1.3, x1 - 0.2, yy + 0.3, h - 0.6, c=0.06)
        K.box(acc, "StripAmber", x0 + 0.8, yy - 0.32, h - 1.1, x1 - 0.8, yy - 0.3, h - 1.0, skip=())
        for x in (-5.0, 0.0, 5.0):
            K.box(acc, lambda f: "LampWarm" if f == "bottom" else "Graphite", x - 0.6, yy - 4.3, h - 0.5, x + 0.6,
                  yy - 3.7, h - 0.2, skip=())
    # the portal on the cliff face: a chunky concrete-and-graphite frame, lit
    fy0, fy1 = y0 - 1.4, y0 + 0.3
    K.cbox(acc, "ConcreteDark", x0 - 4.5, fy0, 0.0, x0, fy1, h + 4.5, c=0.3)
    K.cbox(acc, "ConcreteDark", x1, fy0, 0.0, x1 + 4.5, fy1, h + 4.5, c=0.3)
    K.cbox(acc, "ConcreteDark", x0 - 4.5, fy0, h, x1 + 4.5, fy1, h + 4.5, c=0.3)
    K.cbox(acc, "Graphite", x0 - 1.0, fy0 - 0.4, 0.0, x0, fy1, h + 1.0, c=0.12)
    K.cbox(acc, "Graphite", x1, fy0 - 0.4, 0.0, x1 + 1.0, fy1, h + 1.0, c=0.12)
    K.cbox(acc, "Graphite", x0 - 1.0, fy0 - 0.4, h, x1 + 1.0, fy1, h + 1.0, c=0.12)
    K.box(acc, "StripTeal", x0 - 0.2, fy0 - 0.42, h + 0.35, x1 + 0.2, fy0 - 0.4, h + 0.55, skip=())
    for sx in (x0 - 0.5, x1 + 0.5):
        K.box(acc, "StripTeal", sx - 0.06, fy0 - 0.42, 0.3, sx + 0.06, fy0 - 0.4, h - 0.2, skip=())
    # snow on the portal's top
    acc.face("Snow", [(x0 - 4.4, fy0 + 0.1, h + 4.52), (x1 + 4.4, fy0 + 0.1, h + 4.52), (x1 + 4.4, fy1, h + 4.6),
                      (x0 - 4.4, fy1, h + 4.6)], cols=(0.97, 0.98, 1.0, 1.0))
    # hazard chevrons on the inner jambs
    for sx, sign in ((x0, 1), (x1, -1)):
        K.box(acc, "Hazard", sx if sign > 0 else sx - 0.04, y0 - 0.2, 0.0, sx + 0.04 if sign > 0 else sx, y0 + 1.2,
              1.2, skip=())


# ---------------------------------------------------------------------------------------------- the side hall
def side_rooms(acc):
    for i in range(4):
        x0 = LY.SIDE_ROOM_X0 + LY.SIDE_ROOM_W * i
        y0, y1 = LY.SIDE_BACKDROP
        # the dark target wall's holo frame (on its south face) and a floor strip in front
        for (a, b, c, d) in ((x0 + 0.6, 0.6, x0 + 11.4, 0.7), (x0 + 0.6, 5.2, x0 + 11.4, 5.3),
                             (x0 + 0.6, 0.6, x0 + 0.7, 5.3), (x0 + 11.3, 0.6, x0 + 11.4, 5.3)):
            K.box(acc, "StripTeal", a, y0 - 0.04, b, c, y0, d, skip=())
        acc.face("Holo", [(x0 + 0.7, y0 - 0.03, 0.7), (x0 + 11.3, y0 - 0.03, 0.7), (x0 + 11.3, y0 - 0.03, 5.2),
                          (x0 + 0.7, y0 - 0.03, 5.2)], uvs=[(0, 0), (4, 0), (4, 2), (0, 2)])
        K.box(acc, "StripAmber", x0 + 0.4, y0 - 1.2, 0.0, x0 + 11.6, y0 - 1.1, 0.012, skip=("bottom",))


# ---------------------------------------------------------------------------------------------- the arena
def arena(acc):
    sx0, sy0, sx1, sy1 = LY.ARENA_STAND
    z, rz = LY.ARENA_STAND_Z, LY.ARENA_STAND_ROOF_Z
    # the stand's railing over its front rail brush: posts, a top rail, glass between
    for k in range(int((sx1 - sx0) / 2.0) + 1):
        x = min(sx0 + 0.15 + 2.0 * k, sx1 - 0.15)
        K.box(acc, "Graphite", x - 0.06, sy1 - 0.25, z, x + 0.06, sy1 - 0.05, z + 1.0, skip=("bottom",))
    K.cbox(acc, "Graphite", sx0, sy1 - 0.3, z + 0.92, sx1, sy1, z + 1.04, c=0.03)
    K.box(acc, "StripTeal", sx0, sy1 + 0.0, z + 0.8, sx1, sy1 + 0.02, z + 0.85, skip=())
    acc.face("Glass", [(sx0, sy1 - 0.15, z), (sx1, sy1 - 0.15, z), (sx1, sy1 - 0.15, z + 0.92),
                       (sx0, sy1 - 0.15, z + 0.92)])
    acc.face("Glass", [(sx1, sy1 - 0.15, z), (sx0, sy1 - 0.15, z), (sx0, sy1 - 0.15, z + 0.92),
                       (sx1, sy1 - 0.15, z + 0.92)])
    # downlights under the roof
    for k in range(5):
        x = sx0 + 2.4 + k * (sx1 - sx0 - 4.8) / 4
        K.box(acc, lambda f: "LampWarm" if f == "bottom" else "Graphite", x - 0.9, sy0 + 5.0, rz - 0.12, x + 0.9,
              sy0 + 5.5, rz, skip=("top",))
    # the scoreboard's frame on two pylons
    bx, by, bz, bw, bh = LY.SCOREBOARD
    fx0, fx1, fz0, fz1 = bx - bw / 2, bx + bw / 2, bz - bh / 2, bz + bh / 2
    for px in (fx0 + 2.0, fx1 - 2.0):
        K.cbox(acc, "Graphite", px - 0.35, by + 0.2, 6.0, px + 0.35, by + 0.9, fz0, c=0.08)
    K.cbox(acc, "Graphite", fx0 - 0.4, by + 0.2, fz0 - 0.4, fx1 + 0.4, by + 0.8, fz0, c=0.06)
    K.cbox(acc, "Graphite", fx0 - 0.4, by + 0.2, fz1, fx1 + 0.4, by + 0.8, fz1 + 0.4, c=0.06)
    K.box(acc, "Graphite", fx0 - 0.4, by + 0.2, fz0, fx0, by + 0.8, fz1, skip=())
    K.box(acc, "Graphite", fx1, by + 0.2, fz0, fx1 + 0.4, by + 0.8, fz1, skip=())
    K.box(acc, "StripTeal", fx0 - 0.4, by + 0.15, fz1 + 0.1, fx1 + 0.4, by + 0.2, fz1 + 0.3, skip=())


# ---------------------------------------------------------------------------------------------- the grenade yard
def grenade_yard(acc):
    tx, ty = LY.THROW_T2
    for r in (5.0, 10.0, 15.0, 20.0, 30.0, 40.0):
        K.ring(acc, "LaneLine", tx, ty, r - 0.06, r + 0.06, math.radians(162), math.radians(198), 0.008)
    bx, by = LY.BLAST_PIT
    for r, m in ((0.9, "RingRed"), (3.0, "StripAmber"), (4.5, "RingRed"), (7.5, "LaneLine")):
        K.ring(acc, m, bx, by, r - 0.07, r + 0.07, 0.0, 2 * math.pi, 0.008)
    # the blast pit: a low steel rim and a scorched centre
    K.ring(acc, "Graphite", bx, by, 1.0, 1.25, 0.0, 2 * math.pi, 0.012)
