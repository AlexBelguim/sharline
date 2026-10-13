"""The fjord range's props for the art kit (DIRECTION_LOG 37): one detailed piece per box of the level's prop list
(vetf_sim maps/fjord_props.rs, exported beside the brushes), built inside its box so the collision matches; plus the
props with no collision of their own (cable runs, signs, steam over the roof vents).

Original designs only: no brands or logos; the signs say what a place is, in the kit's Barlow lettering.
"""
import math

import kit_layout as LY
import kitlib as K

# ---------------------------------------------------------------------------------------------- the signs atlas
# fj_signs.png (make_signs.py): 4 x 8 cells of 512 x 128, row-major from the top; each entry's cell
SIGN_CELLS = ["READY ROOM", "RANGE DECK", "SIDE RANGES", "THE ARENA", "GRENADE YARD", "MOVEMENT COURSE",
              "TUNNEL 400 / 500 M", "RECOIL LAB", "LIVE FIRE", "LANDING PAD", "SNIPER NEST", "RANGE CONTROL",
              "SIDE RANGE 1", "SIDE RANGE 2", "SIDE RANGE 3", "SIDE RANGE 4", "HANGAR 01", "AUTHORIZED ONLY",
              "10", "25", "50", "100", "150", "200", "250", "300", "400", "500", "1", "2", "3", "4"]
SIGN_COLS, SIGN_ROWS = 4, 8


def sign_uvs(text):
    i = SIGN_CELLS.index(text)
    c, r = i % SIGN_COLS, i // SIGN_COLS
    u0, u1 = c / SIGN_COLS, (c + 1) / SIGN_COLS
    v1 = 1.0 - r / SIGN_ROWS
    v0 = 1.0 - (r + 1) / SIGN_ROWS
    return [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]


def sign(acc, text, x, y, z, w, h, facing, backing=True):
    """A holo sign: the lettering on a thin glowing plate (`facing`: 'n', 's', 'e' or 'w'), a dark backing behind."""
    nx, ny = {"n": (0, 1), "s": (0, -1), "e": (1, 0), "w": (-1, 0)}[facing]
    rx, ry = -ny, nx  # the viewer's right, seen from the front (up x N)

    def p(u, w_, zz):
        return (x + rx * u + nx * w_, y + ry * u + ny * w_, zz)

    if backing:
        bx = [p(-w / 2 - 0.1, -0.06, z - h / 2 - 0.1), p(w / 2 + 0.1, -0.02, z + h / 2 + 0.1)]
        K.box(acc, "Graphite", min(bx[0][0], bx[1][0]), min(bx[0][1], bx[1][1]), z - h / 2 - 0.1,
              max(bx[0][0], bx[1][0]), max(bx[0][1], bx[1][1]), z + h / 2 + 0.1, skip=())
    acc.face("Signs", [p(-w / 2, 0.0, z - h / 2), p(w / 2, 0.0, z - h / 2), p(w / 2, 0.0, z + h / 2),
                       p(-w / 2, 0.0, z + h / 2)], uvs=sign_uvs(text))


# ---------------------------------------------------------------------------------------------- pieces
def legs(acc, mat, x0, y0, x1, y1, z0, z1, t=0.08):
    for (a, b) in ((x0, y0), (x1 - t, y0), (x0, y1 - t), (x1 - t, y1 - t)):
        K.box(acc, mat, a, b, z0, a + t, b + t, z1, skip=("bottom", "top"))


def bench(acc, x0, y0, x1, y1, z0, z1):
    """The shooting bench: a dark steel frame, a cream top with a rubber mat, a lit front lip."""
    top = z1 - 0.07
    legs(acc, "Graphite", x0 + 0.05, y0 + 0.05, x1 - 0.05, y1 - 0.05, z0, top, 0.09)
    K.box(acc, "Graphite", x0 + 0.1, y0 + 0.1, 0.18, x1 - 0.1, y1 - 0.1, 0.24)  # foot rail shelf
    K.cbox(acc, "Cream", x0, y0, top, x1, y1, z1, c=0.025)
    acc.face("Rubber", [(x0 + 0.25, y0 + 0.12, z1 + 0.004), (x1 - 0.25, y0 + 0.12, z1 + 0.004),
                        (x1 - 0.25, y1 - 0.1, z1 + 0.004), (x0 + 0.25, y1 - 0.1, z1 + 0.004)])
    K.box(acc, "StripTeal", x0 + 0.1, y1, top + 0.01, x1 - 0.1, y1 + 0.012, top + 0.04, skip=())
    # a modesty panel at the back (toward the shooter), cream with a dark band
    K.box(acc, "CreamDark", x0 + 0.1, y0 + 0.06, 0.3, x1 - 0.1, y0 + 0.1, top - 0.05, skip=())


def readout(acc, x0, y0, x1, y1, z0, z1):
    """A lane's low marker: a dark wedge with a lit number plate facing the deck."""
    K.cbox(acc, "Graphite", x0, y0, z0, x1, y1, z1 - 0.05, c=0.04)
    K.box(acc, "StripTeal", x0 + 0.05, y0 - 0.012, z1 - 0.2, x1 - 0.05, y0, z1 - 0.14, skip=())


def partition(acc, x0, y0, x1, y1, z0, z1, number=None):
    """A bay divider: dark posts and rails framing a cream panel, a lit number at its front."""
    K.cbox(acc, "Graphite", x0, y1 - 0.25, z0, x1, y1, z1, c=0.03)
    K.cbox(acc, "Graphite", x0, y0, z0, x1, y0 + 0.2, z1, c=0.03)
    K.box(acc, "Graphite", x0, y0, z1 - 0.12, x1, y1, z1)
    K.box(acc, "Graphite", x0, y0, 0.0, x1, y1, 0.15, skip=("bottom",))
    K.box(acc, "Cream", x0 + 0.03, y0 + 0.2, 0.15, x1 - 0.03, y1 - 0.25, z1 - 0.12, skip=("bottom", "top"))
    K.box(acc, "StripTeal", x0 - 0.005, y0 + 0.4, 1.05, x1 + 0.005, y1 - 0.45, 1.09, skip=())
    if number:
        cx = (x0 + x1) / 2
        for side, sx in (("e", x1 + 0.006), ("w", x0 - 0.006)):
            sign(acc, number, sx, y1 - 0.6, 1.75, 0.28, 0.28, side, backing=False)


def deck_column(acc, x0, y0, x1, y1, z0, z1):
    K.cbox(acc, "Graphite", x0, y0, z0, x1, y1, z1, c=0.05)
    K.box(acc, "Graphite", x0 - 0.06, y0 - 0.06, z0, x1 + 0.06, y1 + 0.06, 0.35, skip=("bottom",))
    K.box(acc, "StripTeal", x0 - 0.005, y0 + 0.1, 0.6, x0, y1 - 0.1, z1 - 0.6, skip=())
    K.box(acc, "StripTeal", x1, y0 + 0.1, 0.6, x1 + 0.005, y1 - 0.1, z1 - 0.6, skip=())


def flood_mast(acc, x0, y0, x1, y1, z0, z1):
    """A tapered dark mast on the berm with a junction box, its head a bar of warm lamps facing the field."""
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    K.cylinder(acc, "Graphite", cx, cy, z0, z1, 0.2, n=8, r_top=0.12)
    K.cbox(acc, "Graphite", cx - 0.3, cy - 0.3, z0, cx + 0.3, cy + 0.3, z0 + 0.25, c=0.05)  # footing
    K.cbox(acc, "CreamDark", cx - 0.22, cy + 0.16, z0 + 0.6, cx + 0.22, cy + 0.42, z0 + 1.3, c=0.03)  # junction box
    toward = 1.0 if cx < 0 else -1.0
    hx0, hx1 = (cx - 0.3, cx + 0.5) if toward > 0 else (cx - 0.5, cx + 0.3)
    K.cbox(acc, "Graphite", hx0, cy - 0.9, z1 - 0.1, hx1, cy + 0.9, z1 + 0.75, c=0.05)
    face_x = hx1 + 0.005 if toward > 0 else hx0 - 0.005
    for k in range(3):
        y = cy - 0.6 + 0.6 * k
        lo, hi = (face_x - 0.005, face_x) if toward > 0 else (face_x, face_x + 0.005)
        K.box(acc, "LampWarm", lo, y - 0.22, z1 + 0.05, hi, y + 0.22, z1 + 0.6, skip=())
    K.box(acc, "Graphite", hx0, cy - 0.95, z1 + 0.75, hx1, cy + 0.95, z1 + 0.82)  # visor


def distance_post(acc, x0, y0, x1, y1, z0, z1, label):
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    K.cbox(acc, "Graphite", x0, y0, z0, x1, y1, z1 - 0.05, c=0.03)
    K.box(acc, "StripAmber", x0 - 0.005, y0 - 0.005, z1 - 0.35, x1 + 0.005, y1 + 0.005, z1 - 0.3, skip=())
    if label:
        sign(acc, label, cx, y0 - 0.02, z1 + 0.25, 0.9, 0.36, "s")


def ops_table(acc, x0, y0, x1, y1, z0, z1):
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    r = (x1 - x0) / 2
    K.cylinder(acc, "Graphite", cx, cy, z0, 0.15, r * 0.95, n=24)
    K.cylinder(acc, "Graphite", cx, cy, 0.15, z1 - 0.1, r * 0.7, n=24, r_top=r * 0.85)
    K.cylinder(acc, "Cream", cx, cy, z1 - 0.1, z1, r, n=24)
    K.ring(acc, "StripTeal", cx, cy, r - 0.08, r - 0.02, 0.0, 2 * math.pi, z1 + 0.004, step=0.6)
    K.cylinder(acc, "Holo", cx, cy, z1 + 0.005, z1 + 0.01, r * 0.75, n=24)


def wall_rack(acc, x0, y0, x1, y1, z0, z1, halo):
    """The Ready Room's weapon wall and halo wall: a dark back panel, cream frames, lit shelves (or halo rings)."""
    west = x0 < 0
    fx = x1 if west else x0  # the face into the room
    s = 1.0 if west else -1.0
    K.box(acc, "Graphite", x0, y0, z0, x1, y1, z1)
    n = 4
    for k in range(n):
        a = y0 + 0.2 + k * (y1 - y0 - 0.4) / n
        b = a + (y1 - y0 - 0.4) / n - 0.2
        lo, hi = sorted((fx, fx + s * 0.06))
        K.box(acc, "Cream", lo, a, 0.2, hi, a + 0.12, z1 - 0.2, skip=())
        K.box(acc, "Cream", lo, b - 0.12, 0.2, hi, b, z1 - 0.2, skip=())
        if halo:
            for z in (1.0, 2.1):
                cy = (a + b) / 2
                for i in range(10):
                    t0 = 2 * math.pi * i / 10
                    t1 = 2 * math.pi * (i + 1) / 10
                    r0, r1 = 0.32, 0.4
                    pts = [(fx + s * 0.03, cy + r0 * math.cos(t0), z + r0 * math.sin(t0)),
                           (fx + s * 0.03, cy + r1 * math.cos(t0), z + r1 * math.sin(t0)),
                           (fx + s * 0.03, cy + r1 * math.cos(t1), z + r1 * math.sin(t1)),
                           (fx + s * 0.03, cy + r0 * math.cos(t1), z + r0 * math.sin(t1))]
                    acc.face("StripTeal", pts if s > 0 else pts[::-1])
        else:
            for z in (0.9, 1.6, 2.3):
                lo2, hi2 = sorted((fx, fx + s * 0.3))
                K.box(acc, "GraphiteLight", lo2, a + 0.15, z, hi2, b - 0.15, z + 0.05)
                K.box(acc, "StripTeal", lo2, a + 0.15, z - 0.02, hi2, b - 0.15, z, skip=("top",))
    lo, hi = sorted((fx, fx + s * 0.04))
    K.box(acc, "StripTeal", lo, y0, z1 - 0.12, hi, y1, z1 - 0.08, skip=())


def loadout_bench(acc, x0, y0, x1, y1, z0, z1):
    K.cbox(acc, "Graphite", x0 + 0.05, y0, z0, x1 - 0.05, y1, z1 - 0.08, c=0.03)
    K.cbox(acc, "Cream", x0, y0, z1 - 0.08, x1, y1, z1, c=0.02)
    for k in range(3):
        y = y0 + 0.4 + k * (y1 - y0 - 0.8) / 2
        K.box(acc, "GraphiteLight", x0 + 0.1, y - 0.3, 0.15, x1 - 0.1, y + 0.3, z1 - 0.2)
    K.box(acc, "StripTeal", x1 - 0.06, y0 + 0.1, z1 - 0.1, x1 + 0.002, y1 - 0.1, z1 - 0.085, skip=())


def mannequin_pad(acc, x0, y0, x1, y1, z0, z1):
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    r = (x1 - x0) / 2
    K.cylinder(acc, "Graphite", cx, cy, z0, z1 - 0.05, r, n=20)
    K.cylinder(acc, "Cream", cx, cy, z1 - 0.05, z1, r * 0.92, n=20)
    K.ring(acc, "StripAmber", cx, cy, r * 0.75, r * 0.82, 0.0, 2 * math.pi, z1 + 0.004, step=0.4)


def screen(acc, x0, y0, x1, y1, z0, z1):
    """A wall screen in a dark frame (the Ready Room's hall boards)."""
    K.cbox(acc, "Graphite", x0, y0, z0, x1, y1, z1, c=0.04)
    f = y0 - 0.003  # it hangs on the Ready Room's north wall, facing into the room (south)
    acc.face("Holo", [(x0 + 0.15, f, z0 + 0.15), (x1 - 0.15, f, z0 + 0.15), (x1 - 0.15, f, z1 - 0.15),
                      (x0 + 0.15, f, z1 - 0.15)], uvs=[(0, 0), (3, 0), (3, 1), (0, 1)])


def parapet(acc, x0, y0, x1, y1, z0, z1):
    K.cbox(acc, "Graphite", x0, y0, z0, x1, y1, z1, c=0.06)


def hq_unit(acc, x0, y0, x1, y1, z0, z1, seed):
    """A rooftop plant unit: a cream casing on a dark plinth, fan grilles on top, a service panel."""
    K.box(acc, "Graphite", x0, y0, z0, x1, y1, z0 + 0.25)
    K.cbox(acc, "Cream", x0 + 0.05, y0 + 0.05, z0 + 0.25, x1 - 0.05, y1 - 0.05, z1, c=0.08)
    w = x1 - x0
    nf = max(1, int(w / 2.0))
    for k in range(nf):
        cx = x0 + w * (k + 0.5) / nf
        cy = (y0 + y1) / 2
        K.cylinder(acc, "Graphite", cx, cy, z1, z1 + 0.12, 0.7, n=16)
        K.ring(acc, "GraphiteLight", cx, cy, 0.15, 0.6, 0.0, 2 * math.pi, z1 + 0.125, step=0.5)
        acc.face("Snow", [(cx - 0.5, cy - 0.35, z1 + 0.13), (cx + 0.6, cy - 0.3, z1 + 0.13),
                          (cx + 0.5, cy + 0.2, z1 + 0.13)], cols=(0.97, 0.98, 1.0, 1.0))
    K.box(acc, "GraphiteLight", x0 + 0.4, y0 + 0.04, z0 + 0.5, x0 + 1.4, y0 + 0.05, z1 - 0.3, skip=())
    K.box(acc, "StripAmber", x0 + 0.4, y0 + 0.03, z1 - 0.25, x0 + 1.4, y0 + 0.04, z1 - 0.2, skip=())


def hq_vent(acc, x0, y0, x1, y1, z0, z1):
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    K.cbox(acc, "Graphite", x0, y0, z0, x1, y1, z1 - 0.35, c=0.06)
    K.cylinder(acc, "GraphiteLight", cx, cy, z1 - 0.35, z1 - 0.1, 0.45, n=12)
    K.cylinder(acc, "Graphite", cx, cy, z1 - 0.1, z1, 0.6, n=12)
    steam(acc, cx, cy, z1 + 0.1)


def steam(acc, cx, cy, z):
    """A soft plume over a vent: two crossed glowing-white sheets (alpha from the holo texture's edges)."""
    for (dx, dy) in ((1.0, 0.0), (0.0, 1.0)):
        pts = [(cx - 0.5 * dx, cy - 0.5 * dy, z), (cx + 0.5 * dx, cy + 0.5 * dy, z),
               (cx + 1.0 * dx, cy + 1.0 * dy, z + 2.8), (cx - 1.0 * dx, cy - 1.0 * dy, z + 2.8)]
        acc.face("Steam", pts, uvs=[(0, 0), (1, 0), (1, 1), (0, 1)])
        acc.face("Steam", pts[::-1], uvs=[(0, 1), (1, 1), (1, 0), (0, 0)])


def canopy(acc, x0, y0, x1, y1, z0, z1):
    """An entrance canopy: a dark chamfered slab, a teal front edge, warm downlights, brackets to the wall."""
    K.cbox(acc, "Graphite", x0, y0, z0, x1, y1, z1, c=0.06)
    acc.face("Snow", [(x0 + 0.1, y0 + 0.1, z1 + 0.02), (x1 - 0.1, y0 + 0.1, z1 + 0.02), (x1 - 0.1, y1 - 0.1, z1 + 0.05),
                      (x0 + 0.1, y1 - 0.1, z1 + 0.05)], cols=(0.97, 0.98, 1.0, 1.0))
    long_y = (y1 - y0) > (x1 - x0)
    n = 3
    for k in range(n):
        if long_y:
            y = y0 + (y1 - y0) * (k + 0.5) / n
            cx = (x0 + x1) / 2
            K.box(acc, "LampWarm", cx - 0.2, y - 0.2, z0 - 0.02, cx + 0.2, y + 0.2, z0, skip=("top",))
        else:
            x = x0 + (x1 - x0) * (k + 0.5) / n
            cy = (y0 + y1) / 2
            K.box(acc, "LampWarm", x - 0.2, cy - 0.2, z0 - 0.02, x + 0.2, cy + 0.2, z0, skip=("top",))
    # the front edge strip (the edge away from the building)
    if long_y:
        K.box(acc, "StripTeal", x1, y0, z0 + 0.06, x1 + 0.015, y1, z0 + 0.12, skip=())
    else:
        K.box(acc, "StripTeal", x0, y0 - 0.015, z0 + 0.06, x1, y0, z0 + 0.12, skip=())


def booth_counter(acc, x0, y0, x1, y1, z0, z1):
    K.cbox(acc, "Graphite", x0 + 0.03, y0 + 0.03, z0, x1 - 0.03, y1 - 0.03, z1 - 0.05, c=0.03)
    K.cbox(acc, "Cream", x0, y0, z1 - 0.05, x1, y1, z1, c=0.015)
    K.box(acc, "StripTeal", x0 + 0.05, y0 - 0.01, z1 - 0.12, x1 - 0.05, y0, z1 - 0.09, skip=())


def lockers(acc, x0, y0, x1, y1, z0, z1):
    K.box(acc, "Graphite", x0, y0, z0, x1, y1, z1)
    n = int(round((x1 - x0) / 0.6))
    front = y1 + 0.004
    for k in range(n):
        a = x0 + (x1 - x0) * k / n + 0.03
        b = x0 + (x1 - x0) * (k + 1) / n - 0.03
        mat = "Cream" if k % 3 else "CreamDark"
        # (faces looking north: x runs right to left)
        acc.face(mat, [(b, front, 0.15), (a, front, 0.15), (a, front, z1 - 0.12), (b, front, z1 - 0.12)])
        for z in (z1 - 0.35, z1 - 0.45, z1 - 0.55):
            acc.face("Graphite", [(b - 0.12, front + 0.002, z), (a + 0.12, front + 0.002, z),
                                  (a + 0.12, front + 0.002, z + 0.03), (b - 0.12, front + 0.002, z + 0.03)])
        K.box(acc, "StripTeal", b - 0.08, y1, 1.0, b - 0.05, y1 + 0.01, 1.2, skip=())


def cover_wall(acc, x0, y0, x1, y1, z0, z1):
    """The arena's designed cover: a chamfered concrete block, a dark cap, a low teal line and hazard ends."""
    K.cbox(acc, "Concrete", x0, y0, z0, x1, y1, z1 - 0.12, c=0.08)
    K.cbox(acc, "Graphite", x0 - 0.02, y0 - 0.02, z1 - 0.14, x1 + 0.02, y1 + 0.02, z1, c=0.04)
    long_x = (x1 - x0) >= (y1 - y0)
    if long_x:
        for y, lo, hi in ((y0, y0 - 0.012, y0), (y1, y1, y1 + 0.012)):
            K.box(acc, "StripTeal", x0 + 0.2, lo, 0.28, x1 - 0.2, hi, 0.34, skip=())
        for x in (x0, x1 - 0.35):
            K.box(acc, "Hazard", x, y0 - 0.01, 0.0, x + 0.35, y1 + 0.01, 0.2, skip=("bottom",))
    else:
        for lo, hi in ((x0 - 0.012, x0), (x1, x1 + 0.012)):
            K.box(acc, "StripTeal", lo, y0 + 0.2, 0.28, hi, y1 - 0.2, 0.34, skip=())
        for y in (y0, y1 - 0.35):
            K.box(acc, "Hazard", x0 - 0.01, y, 0.0, x1 + 0.01, y + 0.35, 0.2, skip=("bottom",))


def block(acc, x0, y0, x1, y1, z0, z1):
    """The arena's platform and tower: concrete with dark corner posts, an amber top edge, a ladder face."""
    K.box(acc, "Concrete", x0, y0, z0, x1, y1, z1)
    for (cx, cy) in ((x0, y0), (x1, y0), (x0, y1), (x1, y1)):
        K.cbox(acc, "Graphite", cx - 0.18, cy - 0.18, z0, cx + 0.18, cy + 0.18, z1 + 0.05, c=0.04)
    for (a, b, c, d) in ((x0, y0 - 0.01, x1, y0), (x0, y1, x1, y1 + 0.01)):
        K.box(acc, "StripAmber", a, b, z1 - 0.1, c, d, z1 - 0.04, skip=())
    acc.face("Deck", [(x0, y0, z1 + 0.003), (x1, y0, z1 + 0.003), (x1, y1, z1 + 0.003), (x0, y1, z1 + 0.003)])


def sandbags(acc, x0, y0, x1, y1, z0, z1, seed):
    """Stacked sandbags: rows of soft pillows, staggered, filling the box."""
    long_x = (x1 - x0) >= (y1 - y0)
    length = (x1 - x0) if long_x else (y1 - y0)
    depth = (y1 - y0) if long_x else (x1 - x0)
    rows = 3
    rh = (z1 - z0) / rows
    for r in range(rows):
        bag = 0.62
        n = max(1, int(length / bag))
        off = (bag / 2) * (r % 2)
        for k in range(n + (r % 2)):
            a = -off + k * (length / n)
            b = a + length / n - 0.02
            a, b = max(a, 0.0), min(b, length)
            if b - a < 0.2:
                continue
            za, zb = z0 + r * rh, z0 + (r + 1) * rh
            inset = 0.04 + 0.03 * K.hash2(seed + r, k)
            if long_x:
                K.cbox(acc, "Fabric", x0 + a, y0 + inset, za, x0 + b, y1 - inset, zb, c=0.09)
            else:
                K.cbox(acc, "Fabric", x0 + inset, y0 + a, za, x1 - inset, y0 + b, zb, c=0.09)
    del depth


def jersey(acc, x0, y0, x1, y1, z0, z1):
    """A jersey barrier: the sloped profile extruded, a hazard band on top."""
    long_x = (x1 - x0) >= (y1 - y0)
    w = (y1 - y0) if long_x else (x1 - x0)
    prof = [(0.0, 0.0), (0.06, 0.25), (0.36 * w, 0.55 * (z1 - z0)), (0.38 * w, z1 - z0), (w - 0.38 * w, z1 - z0),
            (w - 0.36 * w, 0.55 * (z1 - z0)), (w - 0.06, 0.25), (w, 0.0)]
    for k in range(len(prof) - 1):
        (o0, h0), (o1, h1) = prof[k], prof[k + 1]
        mat = "Hazard" if (h0 == z1 - z0 and h1 == z1 - z0) else "Concrete"
        if long_x:
            acc.face(mat, [(x0, y0 + o0, z0 + h0), (x1, y0 + o0, z0 + h0), (x1, y0 + o1, z0 + h1),
                           (x0, y0 + o1, z0 + h1)])
        else:
            acc.face(mat, [(x0 + o0, y1, z0 + h0), (x0 + o0, y0, z0 + h0), (x0 + o1, y0, z0 + h1),
                           (x0 + o1, y1, z0 + h1)])
    for end in (0, 1):
        pts = []
        for (o, h) in prof:
            if long_x:
                pts.append(((x0, x1)[end], y0 + o, z0 + h))
            else:
                pts.append((x0 + o, (y0, y1)[end], z0 + h))
        reverse = (end == 1) if long_x else (end == 0)
        acc.face("Concrete", pts[::-1] if reverse else pts)


def plate_post(acc, x0, y0, x1, y1, z0, z1):
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    K.cylinder(acc, "Graphite", cx, cy, z0, z1 - 0.06, 0.08, n=8)
    K.cylinder(acc, "PaintAmber", cx, cy, z1 - 0.06, z1, 0.1, n=12)
    K.ring(acc, "AccentAmber", cx, cy, 0.6, 0.9, 0.0, 2 * math.pi, 0.01, step=0.5)


def crate(acc, x0, y0, x1, y1, z0, z1, seed):
    """A supply crate: olive or cream panels in a dark chamfered frame, latches."""
    mat = "PaintOlive" if seed % 2 else "CreamDark"
    K.cbox(acc, mat, x0 + 0.06, y0 + 0.06, z0, x1 - 0.06, y1 - 0.06, z1 - 0.06, c=0.02, skip_bottom=True)
    t = 0.08
    for (a, b) in ((x0, y0), (x1 - t, y0), (x0, y1 - t), (x1 - t, y1 - t)):
        K.box(acc, "Graphite", a, b, z0, a + t, b + t, z1, skip=("bottom",))
    for (zz) in (z0, z1 - t):
        K.box(acc, "Graphite", x0, y0, zz, x1, y0 + t, zz + t, skip=("bottom",) if zz == z0 else ())
        K.box(acc, "Graphite", x0, y1 - t, zz, x1, y1, zz + t, skip=("bottom",) if zz == z0 else ())
        K.box(acc, "Graphite", x0, y0 + t, zz, x0 + t, y1 - t, zz + t, skip=("bottom",) if zz == z0 else ())
        K.box(acc, "Graphite", x1 - t, y0 + t, zz, x1, y1 - t, zz + t, skip=("bottom",) if zz == z0 else ())
    cx = (x0 + x1) / 2
    K.box(acc, "PaintAmber", cx - 0.12, y0 + 0.03, z1 - 0.3, cx + 0.12, y0 + 0.06, z1 - 0.12, skip=())
    acc.face("Snow", [(x0 + 0.15, y0 + 0.2, z1 + 0.01), (x1 - 0.3, y0 + 0.15, z1 + 0.01), (x1 - 0.2, y1 - 0.4, z1 + 0.03),
                      (x0 + 0.3, y1 - 0.2, z1 + 0.03)], cols=(0.97, 0.98, 1.0, 1.0))


def case(acc, x0, y0, x1, y1, z0, z1):
    K.cbox(acc, "Graphite", x0, y0, z0, x1, y1, z1, c=0.08)
    long_x = (x1 - x0) >= (y1 - y0)
    for t in (0.25, 0.75):
        if long_x:
            x = x0 + (x1 - x0) * t
            K.box(acc, "PaintAmber", x - 0.06, y0 - 0.02, z1 - 0.25, x + 0.06, y0, z1 - 0.12, skip=())
        else:
            y = y0 + (y1 - y0) * t
            K.box(acc, "PaintAmber", x0 - 0.02, y - 0.06, z1 - 0.25, x0, y + 0.06, z1 - 0.12, skip=())
    K.box(acc, "GraphiteLight", x0 + 0.04, y0 + 0.04, z1 - 0.32, x1 - 0.04, y1 - 0.04, z1 - 0.28, skip=())


def pine(acc, x, y, h, seed):
    """A small stylized pine: a dark trunk, four tiers of dark green cones, each with a snow cap, snow at its foot."""
    K.cylinder(acc, "Bark", x, y, 0.0, h * 0.35, 0.22, n=7, r_top=0.16)
    tiers = 4
    for t in range(tiers):
        z0 = h * (0.22 + 0.19 * t)
        z1 = z0 + h * (0.42 - 0.04 * t)
        r = h * (0.30 - 0.055 * t) * (0.9 + 0.2 * K.hash2(seed, t))
        K.cone(acc, "Pine", x, y, z0, z1, r, n=8)
        K.cone(acc, "Snow", x + 0.03, y - 0.02, z0 + (z1 - z0) * 0.32, z1 + 0.06, r * 0.62, n=8,
               cols=(0.96, 0.97, 1.0, 1.0))
    # a drift round its foot
    pts = []
    for k in range(9):
        a = 2 * math.pi * k / 9
        rr = 1.1 + 0.4 * K.hash2(seed, k + 9)
        pts.append((x + rr * math.cos(a), y + rr * math.sin(a), 0.02))
    acc.face("Snow", pts, cols=(0.95, 0.96, 1.0, 1.0))
    K.cone(acc, "Snow", x, y, 0.0, 0.35, 0.8, n=9, cols=(0.97, 0.98, 1.0, 1.0))


def gantry_post(acc, x0, y0, x1, y1, z0, z1):
    K.cbox(acc, "Graphite", x0, y0, z0, x1, y1, z1, c=0.06)
    K.box(acc, "Hazard", x0 - 0.01, y0 - 0.01, 0.0, x1 + 0.01, y1 + 0.01, 1.0, skip=("bottom",))
    K.box(acc, "StripAmber", x0 - 0.01, y0 - 0.012, 1.4, x1 + 0.01, y0, 1.46, skip=())


# ---------------------------------------------------------------------------------------------- dispatch
def build_props(acc, props):
    """Every prop of the level's list, built by its kind inside its box. Returns the boxes built (their brushes are
    not dressed again)."""
    built = set()
    bays_seen = {}
    dist_labels = {10.0: "10", 25.0: "25", 50.0: "50", 100.0: "100", 150.0: "150", 200.0: "200", 250.0: "250",
                   300.0: "300", 400.0: "400", 500.0: "500"}
    for k, p in enumerate(props):
        (x0, y0, z0), (x1, y1, z1) = p["min"], p["max"]
        kind = p["kind"]
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        if kind == "bench":
            bench(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "bench_small":
            bench(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "readout":
            readout(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "partition":
            i = int(round((cx - LY.BAY_X0) / LY.BAY_WIDTH))
            bays_seen[i] = True
            partition(acc, x0, y0, x1, y1, z0, z1, None)
        elif kind == "deck_column":
            deck_column(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "flood_mast":
            flood_mast(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "distance_post":
            label = dist_labels.get(round(cy), None)
            distance_post(acc, x0, y0, x1, y1, z0, z1, label)
        elif kind == "ops_table":
            ops_table(acc, x0, y0, x1, y1, z0, z1)
        elif kind in ("weapon_wall", "halo_wall"):
            wall_rack(acc, x0, y0, x1, y1, z0, z1, kind == "halo_wall")
        elif kind == "loadout_bench":
            loadout_bench(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "mannequin":
            mannequin_pad(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "hall_board":
            screen(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "hq_parapet":
            parapet(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "hq_unit":
            hq_unit(acc, x0, y0, x1, y1, z0, z1, k)
        elif kind == "hq_vent":
            hq_vent(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "canopy":
            canopy(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "booth_counter":
            booth_counter(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "lockers":
            lockers(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "cover_wall":
            cover_wall(acc, x0, y0, x1, y1, z0, z1)
        elif kind in ("arena_platform", "arena_tower"):
            block(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "sandbags":
            sandbags(acc, x0, y0, x1, y1, z0, z1, k)
        elif kind == "jersey":
            jersey(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "plate_post":
            plate_post(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "crate":
            crate(acc, x0, y0, x1, y1, z0, z1, k)
        elif kind == "case":
            case(acc, x0, y0, x1, y1, z0, z1)
        elif kind == "pine":
            pine(acc, cx, cy, z1, k)
        elif kind == "tunnel_gantry_post":
            gantry_post(acc, x0, y0, x1, y1, z0, z1)
        else:
            print("FJORD unknown prop kind", kind)
            continue
        built.add((tuple(p["min"]), tuple(p["max"])))
    print(f"FJORD props: {len(built)}")
    return built


def extras(acc):
    """Props with no collision of their own: area signs, bay numbers, cable runs along the berms."""
    # area signs: on the buildings' faces and on posts at the paths
    # (each plate 7 cm off its wall: the backing fills the gap)
    sign(acc, "READY ROOM", 0.0, -9.535, 3.3, 1.9, 0.42, "n", backing=False)
    sign(acc, "SIDE RANGES", -34.0, -18.27, 4.4, 3.4, 0.85, "s")
    sign(acc, "GRENADE YARD", -29.9, -21.63, 2.2, 2.6, 0.65, "n")
    sign(acc, "MOVEMENT COURSE", 30.07, -17.5, 4.5, 3.2, 0.8, "e")
    sign(acc, "HANGAR 01", -3.6, -60.13, 5.3, 1.6, 0.4, "s", backing=False)
    sign(acc, "THE ARENA", 53.0, -12.37, 5.0, 3.0, 0.75, "s")
    sign(acc, "TUNNEL 400 / 500 M", 0.0, 306.53, LY.TUNNEL_H + 2.6, 5.2, 1.3, "s")
    for i in range(4):
        x0 = LY.SIDE_ROOM_X0 + LY.SIDE_ROOM_W * i
        sign(acc, f"SIDE RANGE {i + 1}", x0 + 6.0, -13.27, 3.6, 2.4, 0.6, "s")
    # cable runs: a dark cable along each berm's top from mast to mast, and down the HQ's east wall
    for x in (-19.6, 19.6):
        pts = [(x, 2.0, 4.02)] + [(x + (0.1 if k % 2 else -0.1), y, 4.03) for k, y in enumerate(LY.FLOOD_Y)]
        cable(acc, pts)
    cable(acc, [(30.2, -58.0, 0.03), (30.2, -40.0, 0.03), (30.2, -22.0, 0.03)])
    cable(acc, [(-24.2, -58.0, 0.03), (-24.2, -40.0, 0.03), (-24.2, -24.0, 0.03)])


def cable(acc, pts, r=0.035):
    for a, b in zip(pts, pts[1:]):
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = math.hypot(dx, dy) or 1.0
        ux, uy = -dy / length * r, dx / length * r
        acc.face("Rubber", [(a[0] - ux, a[1] - uy, a[2]), (b[0] - ux, b[1] - uy, b[2]), (b[0], b[1], b[2] + r),
                            (a[0], a[1], a[2] + r)])
        acc.face("Rubber", [(a[0], a[1], a[2] + r), (b[0], b[1], b[2] + r), (b[0] + ux, b[1] + uy, b[2]),
                            (a[0] + ux, a[1] + uy, a[2])])
