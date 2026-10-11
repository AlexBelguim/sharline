"""Small dressing for Rain's ship: plants (FOL_ volumes + stylized preview leaves), keepsakes, mugs, rugs, jars,
books, cushions. Everything is original and procedural."""
import math
import random

from mathutils import Matrix, Vector

from ship_lib import (T, box, circle2, cylinder, ellipsoid, emit, fol_volume, frame, lathe, loft, ring, rrect, slab, tube)
import bmesh

# ============================================================================================== plants
_PLANT_N = [0]


def _leaf(bm, base, direction, length, width, droop, roll=0.0):
    """One leaf: a lens-shaped strip along a drooping spine (6 triangles)."""
    d = Vector(direction).normalized()
    side = d.cross(Vector((0, 0, 1)))
    if side.length < 1e-4:
        side = Vector((1, 0, 0))
    side.normalize()
    up = side.cross(d).normalized()
    side = (side * math.cos(roll) + up * math.sin(roll)).normalized()
    pts = []
    prof = ((0, .12), (.2, .8), (.45, 1.0), (.72, .72), (1.0, 0.0))     # a soft, slightly heart-shaped leaf
    for k, (t, w) in enumerate(prof):
        spine = Vector(base) + d * (length * t) - Vector((0, 0, droop * t * t))
        # cupped: the edges lift a little above the midrib
        pts.append((spine - side * width * w * .5 + up * (width * .10 * w), spine + side * width * w * .5 + up * (width * .10 * w),
                    spine))
    vl = [bm.verts.new(p[0]) for p in pts]
    vr = [bm.verts.new(p[1]) for p in pts]
    vm = [bm.verts.new(p[2]) for p in pts]
    for k in range(len(prof) - 1):
        # a slight centre crease: two strips meeting at the midrib
        for a, b in ((vl, vm), (vm, vr)):
            q = [a[k], b[k], b[k + 1], a[k + 1]]
            if len({v.co.to_tuple(6) for v in q}) >= 3:
                try:
                    bm.faces.new(q)
                except ValueError:
                    pass


def leaves_bush(node, centre, radius, height, n=18, seed=1, key="leaf", leaf_len=.16, leaf_w=.07, spread=1.0):
    rng = random.Random(seed)
    bm = bmesh.new()
    c = Vector(centre)
    for k in range(n):
        a = 2 * math.pi * (k / n) + rng.uniform(-.3, .3)
        elev = rng.uniform(.25, 1.15)
        r0 = rng.uniform(0, radius * .25)
        base = c + Vector((math.cos(a) * r0, math.sin(a) * r0, rng.uniform(0, height * .45)))
        dirv = Vector((math.cos(a) * math.cos(elev) * spread, math.sin(a) * math.cos(elev) * spread, math.sin(elev)))
        L = leaf_len * rng.uniform(.8, 1.25)
        _leaf(bm, base, dirv, L, leaf_w * rng.uniform(.85, 1.2), droop=L * rng.uniform(.15, .5), roll=rng.uniform(-.4, .4))
    emit(key, bm, None, node, closed=False)


def leaves_trailing(node, top, drop, strands=5, seed=2, key="leaf", spread=.22, leaf=1.0):
    """Trailing vine strands (heart-ish leaves along each strand) hanging from `top`. leaf scales the leaves."""
    rng = random.Random(seed)
    bm = bmesh.new()
    t = Vector(top)
    for s in range(strands):
        a = 2 * math.pi * s / strands + rng.uniform(-.3, .3)
        r = spread * rng.uniform(.5, 1.0)
        length = drop * rng.uniform(.5, 1.0)
        pts = []
        n = max(4, int(length / .09))
        for k in range(n + 1):
            f = k / n
            out = r * (0.6 + 0.6 * math.sin(f * 1.4))
            pts.append(t + Vector((math.cos(a) * out, math.sin(a) * out, -length * f)))
        for k, p in enumerate(pts[1:], 1):
            for side in (-1, 1):
                aa = a + side * 1.2 + rng.uniform(-.4, .4)
                dirv = Vector((math.cos(aa), math.sin(aa), rng.uniform(-.6, .2)))
                _leaf(bm, p, dirv, .085 * leaf * rng.uniform(.8, 1.2), .065 * leaf, droop=.02, roll=rng.uniform(-.3, .3))
    emit(key, bm, None, node, closed=False)


def pot(c, r_top, h, key="terracotta", soil=True, seg=14):
    """A flower pot with a rim, standing at c (base centre)."""
    c = Vector(c)
    prof = [(0, 0), (r_top * .72, 0), (r_top * .95, h * .82), (r_top * 1.06, h * .84), (r_top * 1.06, h),
            (r_top * .9, h), (r_top * .9, h * .9), (0, h * .9)]
    lathe(key, prof, tuple(c), seg=seg)
    if soil:
        cylinder("soil", tuple(c + Vector((0, 0, h * .88))), r_top * .9, .012, seg=seg)


def potted_plant(c, name, size=1.0, key=None, pot_key="terracotta"):
    """A potted leafy plant: the pot is room geometry, the leaves are the FOL_<name> node + a foliage volume."""
    _PLANT_N[0] += 1
    c = Vector(c)
    rt, h = .09 * size, .14 * size
    pot(c, rt, h, pot_key)
    node = fol_volume(name, "bush", (c.x - .22 * size, c.y - .22 * size, c.z + h * .8),
                      (c.x + .22 * size, c.y + .22 * size, c.z + h + .3 * size), density=1.3)
    leaves_bush(node, c + Vector((0, 0, h * .85)), .2 * size, .3 * size, n=int(16 + 6 * size), seed=_PLANT_N[0],
                key=key or ("leaf" if _PLANT_N[0] % 2 else "leaf_d"), leaf_len=.17 * size, leaf_w=.075 * size)
    return node


def hanging_plant(top, name, drop=.8, key=None, cord=.35):
    """A hanging planter on three cords from a ceiling hook, with trailing vines (FOL_ climber volume)."""
    _PLANT_N[0] += 1
    t = Vector(top)
    pc = t - Vector((0, 0, cord))
    # hook and cords
    cylinder("slate", tuple(t + Vector((0, 0, -.02))), .03, .03, seg=8)
    for k in range(3):
        a = 2 * math.pi * k / 3
        tube("canvas", [tuple(t - Vector((0, 0, .02))), tuple(pc + Vector((math.cos(a) * .1, math.sin(a) * .1, .1)))], .006, 4)
    pot(pc - Vector((0, 0, .02)), .11, .13, "pot_cream", seg=12)
    node = fol_volume(name, "climber", (pc.x - .3, pc.y - .3, pc.z - drop), (pc.x + .3, pc.y + .3, pc.z + .25), density=.9)
    leaves_bush(node, pc + Vector((0, 0, .1)), .16, .12, n=18, seed=_PLANT_N[0], key=key or "leaf", leaf_len=.15, leaf_w=.09)
    leaves_trailing(node, pc + Vector((0, 0, .1)), drop, strands=9, seed=_PLANT_N[0] + 7, key=key or "leaf", leaf=1.5)
    return node


def wall_vine(top, name, width, drop, key="leaf_d"):
    """A vine trailing down a wall from a shelf or a frame (FOL_ climber)."""
    _PLANT_N[0] += 1
    t = Vector(top)
    node = fol_volume(name, "climber", (t.x - width / 2, t.y - width / 2, t.z - drop), (t.x + width / 2, t.y + width / 2, t.z + .05),
                      density=.8)
    leaves_trailing(node, t, drop, strands=4, seed=_PLANT_N[0], key=key, spread=width * .4)
    return node


def seedling_tray(c, w, d, name, rows=2, cols=5, h=.12):
    """A grow tray with seedlings (hydroponics), FOL_ bush volume."""
    _PLANT_N[0] += 1
    c = Vector(c)
    node = fol_volume(name, "bush", (c.x - w / 2, c.y - d / 2, c.z), (c.x + w / 2, c.y + d / 2, c.z + h + .05), density=1.4)
    bm = bmesh.new()
    rng = random.Random(_PLANT_N[0])
    for i in range(rows):
        for j in range(cols):
            p = c + Vector(((j + .5) / cols * w - w / 2, (i + .5) / rows * d - d / 2, 0))
            for k in range(5):
                a = 2 * math.pi * k / 5 + rng.uniform(-.3, .3)
                _leaf(bm, p, (math.cos(a), math.sin(a), 1.1), h * rng.uniform(.8, 1.1), .05, droop=.03)
    emit("leaf", bm, None, node, closed=False)
    return node


# ============================================================================================== keepsakes
def trophy(c):
    c = Vector(c)
    lathe("brass", [(0, 0), (.045, 0), (.045, .02), (.015, .03), (.012, .09), (.05, .12), (.06, .19), (.0, .19)], tuple(c), seg=14)
    box("wood_dark", (c.x - .05, c.y - .05, c.z - .0), (c.x + .05, c.y + .05, c.z + .025), bevel=.006)


def model_pod(c, axis):
    """A desk model of the ship's drop pod on a little stand."""
    c = Vector(c)
    box("slate", (c.x - .05, c.y - .05, c.z), (c.x + .05, c.y + .05, c.z + .02), bevel=.005)
    tube("steel", [tuple(c + Vector((0, 0, .02))), tuple(c + Vector((0, 0, .09)))], .006, 6)
    ax = Vector(axis).normalized()
    M = Matrix.Translation(c + Vector((0, 0, .13))) @ ax.to_track_quat("Z", "Y").to_matrix().to_4x4()
    ellipsoid("paint_cream", (0, 0, 0), (.04, .04, .11), seg=12, rings=8, M=M)
    cylinder("paint_clay", (0, 0, -.02), .041, .04, seg=12, M=M)


def stone(c):
    ellipsoid("slate_d", tuple(Vector(c) + Vector((0, 0, .03))), (.07, .05, .035), seg=10, rings=6, zmin=-.6)


def photo_frame(c, M):
    """A small standing photo frame (photo_snapshot.png: an abstract landscape, no text)."""
    c = Vector(c)
    u = M.to_3x3().col[0]
    n = M.to_3x3().col[1]
    F = frame(c + n * .0 + Vector((0, 0, .1)), tuple(u), tuple((n + Vector((0, 0, .25))).normalized()))
    slab("wood_dark", rrect(-.09, .09, -.07, .07, .01, 2), -.015, 0.0, F, bevel=.004)
    slab("photo", rrect(-.075, .075, -.056, .056, .004, 1), 0.0, .002, F, uv_fit="front")


def plush(c):
    """A little plush companion: round body, ears, in clay and cream."""
    c = Vector(c)
    ellipsoid("fab_clay", tuple(c + Vector((0, 0, .06))), (.06, .05, .065), seg=12, rings=8)
    ellipsoid("fab_clay", tuple(c + Vector((0, 0, .15))), (.05, .045, .045), seg=12, rings=8)
    for s in (-1, 1):
        ellipsoid("fab_cream", tuple(c + Vector((s * .03, 0, .19))), (.016, .01, .022), seg=8, rings=5)
    ellipsoid("fab_cream", tuple(c + Vector((0, -.04, .06))), (.035, .015, .035), seg=10, rings=6)


def headset_hook(c, side):
    """A comms headset hanging on a wall hook."""
    c = Vector(c)
    s = -side
    box("slate", (c.x - .01, c.y - .02, c.z - .02), (c.x + .06 * s if s > 0 else c.x + .01, c.y + .02, c.z + .02), bevel=.004)
    arc = [c + Vector((s * .05, math.cos(a) * .08, -.02 - math.sin(a) * .1)) for a in [math.radians(t) for t in range(-80, 261, 30)]]
    tube("dark", [tuple(p) for p in arc], .008, 6)
    for y in (-.08, .08):
        ellipsoid("fab_sage_d", tuple(c + Vector((s * .05, y, -.02 - .0))), (.03, .02, .035), seg=10, rings=6)


def mug(c, key="paint_clay"):
    c = Vector(c)
    lathe(key, [(0, 0), (.037, 0), (.04, .09), (.034, .09), (.032, .012), (0, .012)], tuple(c), seg=12)
    tube(key, [tuple(c + Vector((.038, 0, .07))), tuple(c + Vector((.062, 0, .06))), tuple(c + Vector((.06, 0, .03))),
               tuple(c + Vector((.038, 0, .025)))], .007, 5)


def jar(c, h=.12, r=.045, lid="wood", key="glass_frost", fill=None):
    c = Vector(c)
    if fill:
        cylinder(fill, tuple(c + Vector((0, 0, .005))), r * .85, h * .65, seg=12)
    cylinder(key, tuple(c), r, h, seg=12)
    cylinder(lid, tuple(c + Vector((0, 0, h))), r * 1.05, .022, seg=12, bevel=.004)


def kettle(c, key="steel"):
    """A stovetop kettle (lathe body, spout, handle)."""
    c = Vector(c)
    lathe(key, [(0, 0), (.09, 0), (.105, .04), (.1, .1), (.07, .15), (.03, .165), (0, .17)], tuple(c), seg=16)
    cylinder("wood_dark", tuple(c + Vector((0, 0, .165))), .018, .025, seg=10)
    tube(key, [tuple(c + Vector((.08, 0, .05))), tuple(c + Vector((.15, 0, .11))), tuple(c + Vector((.17, 0, .14)))], .014, 6)
    tube("wood_dark", [tuple(c + Vector((-.06, 0, .15))), tuple(c + Vector((-.03, 0, .24))), tuple(c + Vector((.04, 0, .24))),
                       tuple(c + Vector((.06, 0, .15)))], .011, 6)


def books(c, axis, n=5, seed=3, h=.22, lean=False):
    """A row of books standing along `axis` from c (plain cloth spines, no titles)."""
    rng = random.Random(seed)
    c = Vector(c)
    ax = Vector(axis).normalized()
    side = Vector((0, 0, 1)).cross(ax).normalized()
    t = 0.0
    keys = ("fab_sage_d", "fab_clay", "fab_cream", "fab_honey", "slate", "fab_sage")
    for k in range(n):
        w = rng.uniform(.025, .045)
        hh = h * rng.uniform(.8, 1.05)
        d = rng.uniform(.14, .18)
        p = c + ax * (t + w / 2)
        M = frame(p, tuple(ax), tuple(-side))
        box(keys[rng.randrange(len(keys))], (-w / 2, -d / 2, 0), (w / 2, d / 2, hh), M, bevel=.004)
        t += w + .003
    return t


def blanket_fold(c, w, d, h, key="fab_clay", stripe="fab_cream", yaw=0.0):
    M = T(c[0], c[1], c[2], rz=yaw)
    box(key, (-w / 2, -d / 2, 0), (w / 2, d / 2, h), M, bevel=min(.03, h * .45), segs=2)
    box(stripe, (-w / 2 - .002, -d / 2 + d * .2, h * .2), (w / 2 + .002, -d / 2 + d * .32, h * .8), M)


def pillow(c, w, d, h, key="fab_cream", yaw=0.0, tilt=0.0):
    M = T(c[0], c[1], c[2], rz=yaw, rx=tilt)
    box(key, (-w / 2, -d / 2, 0), (w / 2, d / 2, h), M, bevel=min(.05, h * .45), segs=3)


def rug_oval(c, w, l, key="fab_sage_d", border="fab_honey"):
    c = Vector(c)
    outer = [(c.x + w / 2 * math.cos(a), c.y + l / 2 * math.sin(a)) for a in [2 * math.pi * k / 32 for k in range(32)]]
    inner = [(c.x + (w / 2 - .09) * math.cos(a), c.y + (l / 2 - .09) * math.sin(a)) for a in [2 * math.pi * k / 32 for k in range(32)]]
    F = frame((0, 0, c.z), (1, 0, 0), (0, 0, 1))
    ring(border, outer, inner, 0, .012, F)
    slab(key, inner, 0, .013, F)


def rug_rect(x0, x1, y0, y1, key="rug_runner", z=0.0):
    box(key, (x0, y0, z), (x1, y1, z + .012))


def towel(c, w, h, key="fab_sage", stripe="fab_clay", yaw=0.0):
    """A tea towel hanging over a rail."""
    M = T(c[0], c[1], c[2], rz=yaw)
    box(key, (-w / 2, -.012, -h), (w / 2, .012, 0), M, bevel=.006)
    box(stripe, (-w / 2 - .001, -.014, -h * .8), (w / 2 + .001, .014, -h * .7), M)
