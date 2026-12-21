"""A1, the android: the white robot of the user's harbour picture, copied part by part from it (DIRECTION_LOG 78-80;
the user, 2026-12-21: "the white robot should look identical too this one").

What the picture shows, seen from behind its left shoulder, and what is built here:

- Head: a full-face helmet, long from front to back. A tall black glass visor from brow to chin, wide at the brow and
  wrapping onto the sides; an ivory face, chin and cheek round it; a cap running back to a blunt rear edge; a dark
  machine underside behind a round taupe ear with an orange centre.
- Torso: an ivory chest shell narrowing to the waist, a dark ring round each shoulder joint, an ivory belly band,
  dark hips, an ivory tail plate over a grey guard.
- Limbs: faceted ivory plates with softened edges over dark joints. A block shoulder with a teal dot; a long forearm;
  a thigh with a worn orange mark; a big ivory knee disc with an orange centre; a calf plate over a grey strut (the
  right calf is ivory all the way down, as in the picture).
- Boots: ivory trainers with a dark instep strap, a grey heel, an orange band over a dark split tread.
- A tall olive pack: a lid flap, side pouches, brown leather straps, loose webbing, two thin teal light lines.

Every coordinate is in metres on the frame's rest skeleton (Rain's T-pose with the edits below, facing -Y, the robot's
RIGHT at -X); the left side is drawn and mirrored. `front` coordinates in the WX/WZ frames point to -Y.
"""
import math

import bmesh
import bpy
from mathutils import Vector

import robot_lib as R
from robot_lib import WX, WY, WZ, Frame, Shape, box, crect, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y

PREFIX = "A1"
LOD1_TRIS = 9000
EMIT_STRENGTH = 2.5
SKELETON = {"clavicle": 0.045, "upperarm": 0.01, "lowerarm": 0.015}
CONCEPT = str(R.HERE / "a1" / "reference.png")
HERO = ("Jog_F", 0.3, (-0.8, -1.0, 0.22))
UV_WEIGHTS = {"head": 2.2, "spine_03": 1.3, "hand_l": 1.3, "hand_r": 1.3}

PALETTE = {
    "white": dict(color=(0.79, 0.695, 0.59), rough=0.42, metal=0.0, wear=0.35, vary=0.03),
    "white_dk": dict(color=(0.55, 0.45, 0.35), rough=0.5, metal=0.0, wear=0.25, vary=0.02),
    "visor": dict(color=(0.008, 0.012, 0.016), rough=0.12, metal=0.0, wear=0.0, vary=0.0),
    "sheen": dict(color=(0.25, 0.62, 0.68), rough=0.15, metal=0.0, wear=0.0, vary=0.0, emit=(0.02, 0.07, 0.08)),
    "orange": dict(color=(0.80, 0.19, 0.015), rough=0.5, metal=0.0, wear=0.25, vary=0.02),
    "tread": dict(color=(0.075, 0.042, 0.028), rough=0.85, metal=0.0, wear=0.1, vary=0.08),
    "olive": dict(color=(0.165, 0.145, 0.036), rough=0.88, metal=0.0, wear=0.12, vary=0.05),
    "olive_dk": dict(color=(0.105, 0.095, 0.026), rough=0.9, metal=0.0, wear=0.1, vary=0.05),
    "olive_lt": dict(color=(0.25, 0.205, 0.058), rough=0.86, metal=0.0, wear=0.12, vary=0.05),
    "leather": dict(color=(0.24, 0.085, 0.032), rough=0.7, metal=0.0, wear=0.2, vary=0.06),
    "graphite": dict(color=(0.024, 0.023, 0.025), rough=0.5, metal=0.3, wear=0.04, vary=0.1),
    "gunmetal": dict(color=(0.095, 0.08, 0.078), rough=0.42, metal=0.35, wear=0.1, vary=0.06),
    "taupe": dict(color=(0.19, 0.15, 0.13), rough=0.45, metal=0.2, wear=0.15, vary=0.04),
    "glow": dict(color=(0.3, 0.9, 0.75), rough=0.3, metal=0.0, wear=0.0, vary=0.0, emit=(0.25, 1.0, 0.72)),
    "dot": dict(color=(0.13, 0.66, 0.48), rough=0.35, metal=0.0, wear=0.0, vary=0.0, emit=(0.02, 0.12, 0.08)),
}
LOOK = dict(
    edge=0.3, edge_lift=1.12, edge_power=1.2, chip_color=(0.3, 0.13, 0.04, 1.0), chip_rim=0.15, chip_scale=30.0,
    chip_metal=0.05, chip_rough=0.1, rust=0.12, stain_color=(0.5, 0.31, 0.16, 1.0), stain_max=0.4, dirt_height=0.5,
    brush=0.12, brush_rough=0.08, brush_scale=2.0, blot=0.1, ao_floor=0.42, ao_distance=0.07, lit_base=0.93,
    lit_gain=0.04, stripes=False,
    # The worn orange mark on the outside of both thighs: centre and size in (front, up).
    decals=[dict(image=str(R.HERE / "a1" / "thigh_mark.png"), center=(0.046, 0.735), size=(0.075, 0.25),
                 x_min=0.1, z=(0.55, 0.9))],
)
SOCKETS = {"Back": ("spine_03", (0.0, 0.245, 1.24))}


# ------------------------------------------------------------------------------------------------ shapes
def se(a, b, n=20, p=2.6, o1=0.0, o2=0.0):
    """A superellipse section (half sizes a, b), counter-clockwise. p = 2 is an ellipse; higher is boxier."""
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        c, s = math.cos(t), math.sin(t)
        pts.append((o1 + a * math.copysign(abs(c) ** (2.0 / p), c), o2 + b * math.copysign(abs(s) ** (2.0 / p), s)))
    return pts


def spline(rows, steps=4):
    """Rows of numbers made dense with a Catmull-Rom curve through them."""
    v = [tuple(float(x) for x in s) for s in rows]
    out = []
    for i in range(len(v) - 1):
        a, b, c, d = v[max(0, i - 1)], v[i], v[i + 1], v[min(i + 2, len(v) - 1)]
        for j in range(steps):
            t = j / steps
            out.append(tuple(
                bb + 0.5 * t * (cc - aa + t * (2 * aa - 5 * bb + 4 * cc - dd + t * (3 * (bb - cc) + dd - aa)))
                for aa, bb, cc, dd in zip(a, b, c, d)))
    out.append(v[-1])
    return out


def org(F, rows, n=20, p=2.6, steps=3, grow=0.0):
    """A smooth shell through rows (c0, a, b, o1, o2), `grow` metres bigger all round."""
    dense = spline(rows, steps)
    ends = {0: -grow, len(dense) - 1: grow}
    return loft(F, [(c0 + ends.get(i, 0.0), se(max(a, 0.002) + grow, max(b, 0.002) + grow, n, p, o1, o2))
                    for i, (c0, a, b, o1, o2) in enumerate(dense)])


def plate(F, rows, bevel=0.007, segs=2, slant=(0.0, 0.0), rake=(0.0, 0.0), grow=0.0):
    """A faceted armour plate: rows (c0, half1, half2, chamfer, o1, o2). `slant` = (at the first row, at the last
    row): how far c0 moves per metre along axis 2, so an end can be cut at an angle; `rake` the same along axis 1."""
    bm = bmesh.new()
    rings = []
    for i, (c0, h1, h2, ch, o1, o2) in enumerate(rows):
        e = 0 if i == 0 else 1 if i == len(rows) - 1 else None
        k, q = (slant[e], rake[e]) if e is not None else (0.0, 0.0)
        rings.append([bm.verts.new(F.p(c0 + k * (v - o2) + q * (u - o1), u, v))
                      for u, v in crect(h1 + grow, h2 + grow, ch, o1, o2)])
    return skin(bm, rings).bevel(bevel, segs, 18.0) if bevel else skin(bm, rings)


def skin(bm, rings):
    n = len(rings[0])
    for r0, r1 in zip(rings, rings[1:]):
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((r0[i], r0[j], r1[j], r1[i]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    return R._closed(bm)


def webbing(path, half, thick, side=X):
    """A strap: a flat band along world points, `half` wide each way along `side`, `thick` thick."""
    pts = [Vector(p) for p in path]
    bm = bmesh.new()
    rings = []
    for i, p in enumerate(pts):
        d = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        s = (Vector(side) - d * Vector(side).dot(d)).normalized()
        nrm = d.cross(s)
        rings.append([bm.verts.new(p + s * a * half + nrm * b * thick / 2)
                      for a, b in ((1, 1), (-1, 1), (-1, -1), (1, -1))])
    return skin(bm, rings)


def cut(a, b, op="DIFFERENCE"):
    """`a` minus (or, with op "INTERSECT", kept inside) `b`."""
    obs = []
    for s in (a, b):
        me = bpy.data.meshes.new("_cut")
        s.bm.to_mesh(me)
        ob = bpy.data.objects.new("_cut", me)
        bpy.context.scene.collection.objects.link(ob)
        obs.append(ob)
    m = obs[0].modifiers.new("cut", "BOOLEAN")
    m.operation = op
    m.solver = "EXACT"
    m.object = obs[1]
    dg = bpy.context.evaluated_depsgraph_get()
    bm = bmesh.new()
    bm.from_mesh(obs[0].evaluated_get(dg).to_mesh())
    for ob in obs:
        me = ob.data
        bpy.data.objects.remove(ob)
        bpy.data.meshes.remove(me)
    assert len(bm.faces) > 3, "the cut left nothing"
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=2e-5)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges[:], dist=1e-5)
    # Merging can leave a doubled face: the mesh check drops it.
    me = bpy.data.meshes.new("_cut")
    bm.to_mesh(me)
    me.validate()
    bm.free()
    bm = bmesh.new()
    bm.from_mesh(me)
    bpy.data.meshes.remove(me)
    return Shape(bm)


def keep(a, b):
    return cut(a, b, "INTERSECT")


def fwd(x, f, z):
    """A world point given as (x, front, z)."""
    return Vector((x, -f, z))


def wbox(x, f, z, hx, hf, hz, ch=0.0, bevel=0.0):
    return box(WX(), (x, f, z), (hx, hf, hz), ch=ch, bevel=bevel)


def side(poly, x0=-0.3, x1=0.3):
    """A cutter: a side view outline in (front, up) run across the body."""
    return prism(WX(), poly, x0, x1)


def rounded(hx, z0, z1, r, n=4):
    """A rounded rectangle in (x, up)."""
    pts = []
    for cx, cz, a0 in ((hx - r, z1 - r, 0), (-hx + r, z1 - r, 90), (-hx + r, z0 + r, 180), (hx - r, z0 + r, 270)):
        for i in range(n + 1):
            t = math.radians(a0 + 90 * i / n)
            pts.append((cx + r * math.cos(t), cz + r * math.sin(t)))
    return pts


def pin(k, c, normal, bone, r=0.0035):
    """A small dark fastener hole."""
    k.add(R.bolt(c, normal, r=r, h=0.0012, n=8), bone, "graphite", lod1=False)


def build(k):
    torso(k)
    pack(k)
    hips(k)
    head(k)
    arms(k)
    legs(k)
    boots(k)
    k.hand(z_palm="graphite", z_back="graphite", z_finger="graphite", z_knuckle="graphite", width=1.0)
    # One ivory plate over the back of the hand.
    F = k.bone_frame("hand_l")
    k.add(plate(F, [(-0.008, 0.026, 0.007, 0.004, 0.0, 0.020), (0.020, 0.040, 0.008, 0.005, 0.0, 0.022),
                    (0.062, 0.038, 0.006, 0.004, 0.0, 0.021)], bevel=0.003), "hand_l", "white")
    # A cut can leave a face doubled on the same corners: keep one of each.
    for i, (verts, faces, *rest) in enumerate(k.parts):
        seen = {frozenset(f): f for f in faces if len(set(f)) > 2}
        k.parts[i] = (verts, list(seen.values()), *rest)


# ------------------------------------------------------------------------------------------------ head
def H(px, py):
    """A point of the enlarged picture's head (8 px per picture pixel) as (front, up)."""
    return (0.006 + (530 - px) * 0.00061, 1.705 - (py - 85) * 0.00058)


# The whole helmet's side outline: brow, cap, blunt rear, dark underside, jaw, chin, visor front.
OUTLINE = [(284, 235), (292, 188), (314, 152), (355, 122), (420, 96), (500, 85), (580, 91), (650, 116), (700, 150),
           (722, 184), (720, 226), (700, 285), (650, 345), (570, 352), (500, 358), (450, 385), (412, 425), (372, 456),
           (328, 465), (306, 448), (292, 395), (282, 330), (280, 280)]
WHITE = [(200, 40), (800, 40), (800, 215), (716, 236), (612, 226), (520, 266), (470, 330), (428, 352), (416, 388),
         (400, 425), (340, 450), (318, 500), (200, 500)]
VISOR = [(200, 172), (300, 164), (345, 150), (408, 144), (428, 152), (432, 172), (420, 190), (388, 216), (374, 256),
         (360, 306), (326, 346), (290, 384), (200, 392)]


def helmet(grow=1.0, w=0.094, n=17):
    """The helmet volume: the side outline carried across the head, rounding in toward the sides, narrower at the
    chin and the rear."""
    pts = spline([H(*p) for p in OUTLINE + OUTLINE[:1]], 2)[:-1]
    cx, cz = H(500, 262)
    secs = []
    for i in range(n):
        t = -0.985 + 1.97 * i / (n - 1)
        s = math.sin(t * math.pi / 2)
        r = (1 - abs(s) ** 2.7) ** (1 / 2.7)
        secs.append((s * w * grow, [(cx + (f - cx) * r * grow, cz + (z - cz) * r * grow) for f, z in pts]))
    sh = loft(WX(), secs)
    for v in sh.bm.verts:
        low = max(0.0, min(1.0, (1.60 - v.co.z) / 0.11))
        rear = max(0.0, min(1.0, (v.co.y - 0.02) / 0.1))
        v.co.x *= (1 - 0.3 * low) * (1 - 0.14 * rear)
    return sh


def head(k):
    b = "head"
    white = cut(keep(helmet(), side([H(*p) for p in WHITE])), side([H(*p) for p in VISOR]))
    # Scribed seams: up the cap from the ear, across the blunt rear, the cheek line.
    for a, c in (((520, 266), (606, 176)), ((606, 176), (735, 168)), ((606, 176), (560, 60)), ((300, 430), (420, 372))):
        p0, p1 = Vector(H(*a)), Vector(H(*c))
        d = (p1 - p0).normalized()
        nn = Vector((-d.y, d.x)) * 0.0011
        white = cut(white, side([tuple(p0 - nn), tuple(p1 - nn), tuple(p1 + nn), tuple(p0 + nn)]))
    k.add(white, b, "white", mirror=False)
    k.add(helmet(0.972), b, "graphite", mirror=False)
    lens_ = keep(helmet(0.99), side([H(*p) for p in VISOR]))
    k.add(lens_, b, "visor", mirror=False)
    k.add(keep(helmet(0.9925), side([H(*p) for p in ((334, 190), (346, 196), (330, 282), (314, 294))])), b, "sheen",
          lod1=False, mirror=False)
    # The machine underside behind the ear: ribs and a rear block.
    under = keep(helmet(0.985), side([H(*p) for p in ((524, 282), (612, 246), (706, 250), (684, 288), (600, 306),
                                                      (524, 312))]))
    k.add(under, b, "gunmetal", mirror=False)
    f0, z0 = H(655, 262)
    k.add(wbox(0.0, f0, z0, 0.045, 0.024, 0.012, ch=0.004, bevel=0.002), b, "taupe", lod1=False, mirror=False)
    # The vent ridge on top of the cap.
    f1, z1 = H(575, 98)
    k.add(wbox(0.0, f1, z1, 0.018, 0.036, 0.0035, bevel=0.0015), b, "white_dk", lod1=False, mirror=False)
    # The ears.
    ef, ez = H(462, 290)
    E = Frame(fwd(0.0, ef, ez), X, FRONT_, Z)
    k.add_sym(cyl(E, 0.06, 0.094, 0.035, 24, bevel=0.004), b, "taupe")
    k.add_sym(tube(E, 0.092, 0.0965, 0.028, 0.0245, 24), b, "graphite", lod1=False)
    k.add_sym(cyl(E, 0.09, 0.098, 0.015, 18, bevel=0.002), b, "orange")
    k.add_sym(cyl(E, 0.096, 0.0995, 0.006, 10), b, "taupe", lod1=False)
    # The neck: a dark column with pistons and rings, on `neck_01`.
    nb = "neck_01"
    N = Frame(fwd(0.0, 0.0, 1.38), Vector((0, 0.06, 1)), X, FRONT_)
    k.add(cyl(N, 0.0, 0.19, 0.036, 18), nb, "graphite", mirror=False)
    for h in (0.05, 0.072, 0.094):
        k.add(tube(N, h, h + 0.009, 0.038, 0.03, 18), nb, "gunmetal", lod1=False, mirror=False)
    k.add_sym(rod(fwd(0.036, 0.022, 1.40), fwd(0.026, 0.03, 1.56), 0.0075, 10), nb, "graphite")
    k.add_sym(rod(fwd(0.034, -0.03, 1.40), fwd(0.026, -0.024, 1.57), 0.009, 10), nb, "gunmetal")


# ------------------------------------------------------------------------------------------------ torso
# z, half width, half depth, chamfer, x, front
CHEST = [(1.135, 0.078, 0.066, 0.026, 0.0, 0.02), (1.185, 0.100, 0.080, 0.03, 0.0, 0.022),
         (1.255, 0.122, 0.096, 0.034, 0.0, 0.026), (1.325, 0.127, 0.096, 0.034, 0.0, 0.024),
         (1.385, 0.106, 0.080, 0.034, 0.0, 0.016), (1.425, 0.066, 0.056, 0.026, 0.0, 0.008)]


def chest_at(z):
    for a, b in zip(CHEST, CHEST[1:]):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(u + (v - u) * t for u, v in zip(a, b))
    return CHEST[0] if z < CHEST[0][0] else CHEST[-1]


def cf(z):
    s = chest_at(z)
    return s[5] + s[2]


def cb(z):
    s = chest_at(z)
    return s[5] - s[2]


def torso(k):
    b = "spine_03"
    shell = plate(WZ(), CHEST, bevel=0.007)
    sh = k.head("upperarm_l")
    # Armholes: the dark ring shows in them.
    for sx in (1, -1):
        S = Frame((sx * 0.098, sh.y, 1.302), X * sx, FRONT_, Z)
        shell = cut(shell, cyl(S, 0.0, 0.1, 0.084, 28))
    # Seams: down the breastbone, across under the breast plates.
    shell = cut(shell, wbox(0.0, 0.15, 1.3, 0.0013, 0.07, 0.115))
    shell = cut(shell, cut(wbox(0.0, 0.0, 1.222, 0.2, 0.2, 0.0012), wbox(0.0, -0.1, 1.222, 0.3, 0.12, 0.01)))
    k.add(shell, b, "white", mirror=False)
    k.add(plate(WZ(), CHEST, bevel=0.0, grow=-0.005), b, "graphite", mirror=False)
    S = Frame((0.0, sh.y, 1.302), X, FRONT_, Z)
    k.add_sym(cyl(S, 0.08, 0.112, 0.08, 28, bevel=0.004), b, "graphite")
    k.add_sym(tube(S, 0.108, 0.119, 0.074, 0.056, 28), b, "graphite")
    k.add_sym(tube(S, 0.110, 0.115, 0.052, 0.044, 24), b, "gunmetal", lod1=False)
    # The collar the neck stands in.
    k.add(tube(WZ(), 1.415, 1.442, 0.058, 0.04, 24, 0.0, 0.006), b, "graphite", mirror=False)
    # The front (the picture does not show it): a lit sensor, two pins, a small orange tag.
    k.add(wbox(0.052, cf(1.3) + 0.0006, 1.292, 0.016, 0.003, 0.009, bevel=0.0012), b, "graphite", mirror=False)
    k.add(wbox(0.052, cf(1.3) + 0.0026, 1.292, 0.011, 0.002, 0.004, bevel=0.0008), b, "glow", mirror=False)
    k.add(wbox(-0.052, cf(1.3) + 0.0002, 1.292, 0.017, 0.0022, 0.005, bevel=0.0008), b, "orange", lod1=False,
          mirror=False)
    for x in (0.03, -0.03):
        k.add(R.bolt(fwd(x, cf(1.17), 1.17), FRONT_, r=0.0035, h=0.001, n=8), b, "graphite", lod1=False, mirror=False)


# ------------------------------------------------------------------------------------------------ pack
def pack(k):
    b = "spine_03"
    pc = cb(1.28) - 0.092
    rows = [(0.975, 0.085, 0.046, 0.0, pc), (0.99, 0.118, 0.07, 0.0, pc), (1.03, 0.132, 0.081, 0.0, pc),
            (1.15, 0.136, 0.084, 0.0, pc), (1.30, 0.134, 0.082, 0.0, pc), (1.40, 0.126, 0.077, 0.0, pc),
            (1.436, 0.110, 0.066, 0.0, pc), (1.45, 0.078, 0.044, 0.0, pc)]

    def bag(g):
        return org(WZ(), rows, n=32, p=4.6, steps=2, grow=g)

    k.add(bag(0.0), b, "olive", mirror=False)
    # The lid flap: over the top and down the back, round corners.
    lid = keep(bag(0.007), prism(WY(), rounded(0.112, 1.256, 1.60, 0.03), -0.6, 0.6))
    k.add(keep(lid, side([(pc + 0.045, 1.2), (pc + 0.045, 1.6), (-0.6, 1.6), (-0.6, 1.2)])), b, "olive_dk",
          mirror=False)
    # The back's lower panel and the bottom seam.
    back = side([(pc - 0.02, 0.9), (pc - 0.02, 1.6), (-0.6, 1.6), (-0.6, 0.9)])
    k.add(keep(keep(bag(0.0045), prism(WY(), rounded(0.104, 1.062, 1.246, 0.008), -0.6, 0.6)), back), b, "olive",
          mirror=False)
    k.add(keep(bag(0.003), wbox(0.0, pc, 1.05, 0.3, 0.3, 0.0025)), b, "olive_dk", lod1=False, mirror=False)
    # The sides: a tall lighter panel over a long pouch.
    for poly, g, z in (([(-0.05, 1.262), (0.046, 1.262), (0.046, 1.385), (0.03, 1.405), (-0.036, 1.405),
                         (-0.05, 1.39)], 0.004, "olive_lt"),
                       ([(-0.05, 1.03), (0.05, 1.03), (0.052, 1.215), (0.04, 1.232), (-0.042, 1.24),
                         (-0.052, 1.225)], 0.009, "olive"),
                       ([(-0.03, 1.045), (0.0, 1.028), (0.028, 1.045), (0.034, 1.12), (0.02, 1.168), (-0.02, 1.168),
                         (-0.034, 1.12)], 0.0125, "olive_lt")):
        s = keep(bag(g), prism(WX(), [(pc + f, zz) for f, zz in poly], 0.09, 0.4))
        k.add_sym(s.bevel(0.003, 1, 40.0), b, z)
    # A zip down each front corner.
    k.add_sym(webbing([fwd(0.128, pc + 0.066, zz) for zz in (1.02, 1.15, 1.3, 1.4)], 0.003, 0.004, side=Y), b,
              "olive_dk", lod1=False)
    # Two thin teal light lines round the back and the sides, a bright knot on each at the corner.
    behind = side([(pc + 0.075, 0.9), (pc + 0.075, 1.6), (-0.6, 1.6), (-0.6, 0.9)])
    for z in (1.352, 1.146):
        k.add(keep(keep(bag(0.0135 if z < 1.2 else 0.0088), wbox(0.0, pc, z, 0.3, 0.3, 0.0022)), behind), b, "glow",
              mirror=False)
        k.add_sym(sphere(fwd(0.112, pc - 0.082, z), 0.007, 8, 6, scale=(1.3, 1.0, 1.3)), b, "glow", lod1=False)
    # Brown leather straps with dark buckles: from the lid's edge, and lower down.
    rear = pc - 0.0955
    for x in (0.082, -0.082):
        for z0, z1, dx in ((1.275, 1.19, 0.0), (1.112, 1.03, -0.01)):
            k.add(webbing([fwd(x, rear + 0.002, z0), fwd(x + dx * 0.4, rear - 0.004, (z0 + z1) / 2),
                           fwd(x + dx, rear - 0.001, z1)], 0.0085, 0.004), b, "leather", mirror=False)
            k.add(wbox(x + dx * 0.3, rear - 0.004, z0 - 0.03, 0.012, 0.004, 0.007, bevel=0.0015), b, "gunmetal",
                  lod1=False, mirror=False)
    # The maker's patch on the lid (plain bars).
    for z, w in ((1.392, 0.02), (1.384, 0.013), (1.316, 0.015)):
        k.add(wbox(-0.02, pc - 0.0855 if z > 1.38 else pc - 0.0895, z, w, 0.002, 0.0022), b, "olive_lt", lod1=False,
              mirror=False)
    # A grab loop, and loose webbing under the bag.
    k.add(webbing([fwd(0.0, pc + 0.05, 1.44), fwd(0.0, pc + 0.054, 1.468), fwd(0.0, pc + 0.03, 1.478),
                   fwd(0.0, pc + 0.006, 1.468), fwd(0.0, pc, 1.44)], 0.014, 0.005), b, "olive_dk", mirror=False)
    for x, z1, z in ((0.06, 0.885, "olive"), (0.045, 0.865, "olive_dk"), (-0.05, 0.915, "gunmetal"),
                     (-0.085, 0.9, "olive_dk")):
        k.add(webbing([fwd(x, pc - 0.02, 0.985), fwd(x + 0.003, pc - 0.026, 0.94), fwd(x, pc - 0.024, z1)], 0.0085,
                      0.004), b, z, lod1=False, mirror=False)
    # Shoulder straps: out of the pack's top, over the shoulder, down the chest and back under the arm.
    st = [fwd(0.07, cb(1.34) - 0.02, 1.38), fwd(0.072, cb(1.38) - 0.004, 1.416), fwd(0.073, -0.03, 1.432),
          fwd(0.074, 0.02, 1.430), fwd(0.075, 0.062, 1.416), fwd(0.077, cf(1.37) + 0.006, 1.375),
          fwd(0.079, cf(1.32) + 0.005, 1.32), fwd(0.08, cf(1.26) + 0.005, 1.26), fwd(0.08, cf(1.2) + 0.005, 1.2)]
    k.add_sym(webbing(st, 0.021, 0.011).bevel(0.003, 1, 40.0), b, "olive")
    k.add_sym(wbox(0.08, cf(1.215) + 0.011, 1.215, 0.017, 0.004, 0.011, bevel=0.002), b, "graphite", lod1=False)
    k.add_sym(webbing([fwd(0.08, cf(1.2) + 0.004, 1.2), fwd(0.105, 0.07, 1.165), fwd(0.112, 0.0, 1.13),
                       fwd(0.112, pc + 0.06, 1.085)], 0.009, 0.005, side=Z), b, "olive_lt")


# ------------------------------------------------------------------------------------------------ waist and hips
def hips(k):
    k.add(org(WZ(), [(1.02, 0.076, 0.058, 0.0, 0.018), (1.1, 0.072, 0.056, 0.0, 0.02), (1.2, 0.086, 0.066, 0.0, 0.02)],
              n=20, p=2.8), "spine_02", "graphite", mirror=False)
    for z in (1.112, 1.128):
        k.add(loft(WZ(), [(zz, se(0.078, 0.062, 20, 2.8, 0.0, 0.02)) for zz in (z - 0.004, z + 0.004)]), "spine_02",
              "gunmetal", lod1=False, mirror=False)
    # The webbing belt and its keepers.
    k.add(loft(WZ(), [(zz, se(0.084, 0.068, 24, 2.8, 0.0, 0.02)) for zz in (1.066, 1.094)]), "spine_02", "olive_dk",
          mirror=False)
    k.add_sym(wbox(0.083, 0.03, 1.08, 0.005, 0.017, 0.017, bevel=0.002), "spine_02", "olive_lt", lod1=False)
    k.add(wbox(0.0, 0.09, 1.08, 0.022, 0.005, 0.015, bevel=0.002), "spine_02", "gunmetal", mirror=False)
    # The ivory belly band.
    s1 = "spine_01"
    k.add(plate(WZ(), [(0.992, 0.098, 0.08, 0.03, 0.0, 0.018), (1.052, 0.088, 0.072, 0.028, 0.0, 0.02)], bevel=0.006),
          s1, "white", mirror=False)
    for f in (0.03, 0.03):
        k.add_sym(R.bolt(fwd(0.094, f, 1.035), X, r=0.004, h=0.001, n=8), s1, "graphite", lod1=False)
    k.add_sym(R.bolt(fwd(0.0965, 0.03, 1.01), X, r=0.0035, h=0.001, n=8), s1, "leather", lod1=False)
    k.add(org(WZ(), [(0.9, 0.08, 0.06, 0.0, 0.018), (1.0, 0.085, 0.066, 0.0, 0.018)], n=20, p=2.8), s1, "graphite",
          mirror=False)
    # Hips: a dark block with a round housing over each thigh joint.
    b = "pelvis"
    k.add(org(WZ(), [(0.82, 0.04, 0.045, 0.0, 0.014), (0.86, 0.075, 0.066, 0.0, 0.016), (0.93, 0.095, 0.074, 0.0, 0.018),
                     (0.985, 0.088, 0.068, 0.0, 0.018)], n=22, p=2.8), b, "graphite", mirror=False)
    Th = k.head("thigh_l")
    k.add_sym(cyl(Frame(Th + Vector((0, 0, 0.012)), X, FRONT_, Z), -0.03, 0.052, 0.066, 24, bevel=0.008), b, "graphite")
    k.add_sym(tube(Frame(Th + Vector((0, 0, 0.012)), X, FRONT_, Z), 0.045, 0.056, 0.05, 0.04, 24), b, "gunmetal",
              lod1=False)
    # Ivory plates over the tail and the front, a dark grey guard hanging under the tail.
    k.add(plate(WZ(), [(0.848, 0.034, 0.012, 0.006, 0.0, -0.058), (0.875, 0.047, 0.014, 0.006, 0.0, -0.062),
                       (0.962, 0.056, 0.014, 0.006, 0.0, -0.06)], bevel=0.005), b, "white", mirror=False)
    k.add(plate(WZ(), [(0.815, 0.018, 0.012, 0.006, 0.0, 0.07), (0.87, 0.044, 0.014, 0.006, 0.0, 0.088),
                       (0.962, 0.062, 0.014, 0.006, 0.0, 0.092)], bevel=0.005), b, "white", mirror=False)
    k.add(plate(WZ(), [(0.758, 0.018, 0.010, 0.006, 0.0, -0.05), (0.785, 0.03, 0.015, 0.008, 0.0, -0.052),
                       (0.845, 0.034, 0.017, 0.008, 0.0, -0.05)], bevel=0.005), b, "gunmetal", mirror=False)


# ------------------------------------------------------------------------------------------------ arms
def arms(k):
    """Bone frames on the T-pose arm: axis 0 along it, axis 1 front, axis 2 up (the outside when it hangs)."""
    b = "upperarm_l"
    U = k.bone_frame(b)
    Lu = k.length(b)
    k.add(sphere(k.head(b), 0.04, 18, 12), "clavicle_l", "graphite")
    # The shoulder block.
    block = plate(U, [(-0.052, 0.036, 0.030, 0.016, 0.0, 0.006), (-0.030, 0.058, 0.050, 0.022, 0.0, 0.012),
                      (0.030, 0.067, 0.058, 0.026, 0.0, 0.016), (0.072, 0.064, 0.055, 0.025, 0.0, 0.014),
                      (0.100, 0.055, 0.047, 0.020, 0.0, 0.012)], bevel=0.005, rake=(0.0, 0.3))
    block = cut(block, box(U, (0.03, -0.03, 0.06), (0.2, 0.0011, 0.03)))
    k.add(block, b, "white")
    k.add(cyl(Frame(U.p(0.0, 0.028, 0.0), U.a[2], U.a[0], U.a[1]), 0.05, 0.0746, 0.0125, 20), b, "dot")
    k.add(box(U, (0.0, -0.064, 0.024), (0.012, 0.003, 0.008), bevel=0.001), b, "graphite", lod1=False)
    k.add(box(U, (0.07, 0.03, 0.0715), (0.0012, 0.018, 0.001)), b, "leather", lod1=False)
    # The upper arm.
    k.add(cyl(U, 0.02, Lu, 0.029, 16), b, "graphite")
    k.add(plate(U, [(0.07, 0.046, 0.042, 0.014, 0.0, 0.002), (0.13, 0.046, 0.041, 0.014, 0.0, 0.002),
                    (Lu - 0.036, 0.037, 0.034, 0.014, 0.002, 0.002)], bevel=0.0045, rake=(0.0, 0.3)), b, "white")
    pin(k, U.p(0.130, 0.016, 0.0425), U.a[2], b)
    pin(k, U.p(0.155, 0.016, 0.0405), U.a[2], b, 0.0025)
    # The elbow: a dark hinge, an ivory ring on its outside.
    lb = "lowerarm_l"
    L = k.bone_frame(lb)
    Ll = k.length(lb)
    Eb = Frame(k.head(lb), L.a[2], L.a[0], L.a[1])
    k.add(sphere(k.head(lb), 0.036, 16, 10), lb, "graphite")
    k.add(cyl(Eb, -0.042, 0.042, 0.031, 22, bevel=0.004), lb, "graphite")
    k.add(tube(Eb, 0.034, 0.046, 0.0325, 0.021, 28), lb, "white")
    k.add(cyl(Eb, 0.036, 0.0445, 0.017, 18, bevel=0.002), lb, "taupe", lod1=False)
    k.add(tube(Eb, -0.047, -0.034, 0.034, 0.022, 24), lb, "taupe", lod1=False)
    # The forearm: a long plate, broad below the elbow.
    fore = plate(L, [(0.006, 0.038, 0.036, 0.012, -0.004, 0.0), (0.045, 0.050, 0.046, 0.021, -0.004, 0.002),
                     (0.09, 0.049, 0.044, 0.021, -0.002, 0.002), (Ll - 0.08, 0.036, 0.033, 0.015, 0.0, 0.001),
                     (Ll - 0.030, 0.030, 0.029, 0.012, 0.0, 0.0)], bevel=0.005, rake=(0.0, -0.25))
    fore = cut(fore, cyl(Eb, -0.1, 0.1, 0.039, 24))
    fore = cut(fore, box(L, (0.12, 0.012, 0.055), (0.15, 0.001, 0.0165)))
    k.add(fore, lb, "white")
    k.add(plate(L, [(0.03, 0.034, 0.032, 0.012, 0.0, 0.0), (Ll - 0.02, 0.024, 0.024, 0.008, 0.0, 0.0)], bevel=0.0), lb,
          "graphite")
    pin(k, L.p(0.075, -0.02, 0.0455), L.a[2], lb, 0.0045)
    k.add(box(L, (0.112, -0.018, 0.0435), (0.0013, 0.008, 0.002)), lb, "graphite", lod1=False)
    k.add(R.bolt(L.p(Ll - 0.05, 0.02, 0.03), L.a[2], r=0.004, h=0.001, n=8), lb, "leather", lod1=False)
    # The wrist.
    tb = "lowerarm_twist_01_l"
    k.add(cyl(L, Ll - 0.035, Ll + 0.004, 0.022, 16), tb, "graphite")
    k.add(tube(L, Ll - 0.014, Ll - 0.004, 0.028, 0.02, 18), tb, "graphite")


# ------------------------------------------------------------------------------------------------ legs
def legs(k):
    """Bone frames on the leg: axis 0 down it, axis 1 front, axis 2 outward."""
    b = "thigh_l"
    T = k.bone_frame(b)
    k.add(cyl(T, 0.02, 0.38, 0.036, 16), b, "graphite")
    rows = [(0.028, 0.066, 0.046, 0.018, 0.004, 0.012), (0.10, 0.079, 0.066, 0.032, 0.006, 0.008),
            (0.20, 0.075, 0.063, 0.031, 0.006, 0.006), (0.29, 0.061, 0.054, 0.025, 0.006, 0.004),
            (0.345, 0.050, 0.046, 0.016, 0.008, 0.003)]
    sh = plate(T, rows, bevel=0.005, slant=(-0.95, 0.12))
    # The notch at the back over the knee.
    sh = cut(sh, prism(Frame(T.p(), T.a[2], T.a[0], T.a[1]),
                       [(0.292, -0.2), (0.292, -0.03), (0.318, 0.0), (0.5, 0.012), (0.5, -0.2)], -0.036, 0.034))
    # Seams: a line down the outside behind the orange mark, one round above the knee.
    sh = cut(sh, box(T, (0.2, -0.028, 0.08), (0.3, 0.0011, 0.03)))
    sh = cut(sh, box(T, (0.2, -0.09, -0.02), (0.13, 0.03, 0.0011)))
    k.add(sh, b, "white")
    # The grey panel high on the outside, toward the front.
    k.add(plate(Frame(T.p(0.0, 0.034, 0.0), T.a[2], T.a[0], T.a[1]),
                [(0.05, 0.036, 0.026, 0.012, 0.03, 0.0), (0.0745, 0.034, 0.024, 0.012, 0.034, 0.0)], bevel=0.002), b,
          "gunmetal")
    k.add(box(T, (0.034, 0.034, 0.0745), (0.017, 0.006, 0.0022), bevel=0.001), b, "graphite", lod1=False)
    for c0, c1 in ((0.24, -0.069), (0.27, -0.062)):
        pin(k, T.p(c0, c1, 0.012), -T.a[1], b)
    # The rods behind the knee.
    for c2 in (0.018, -0.016):
        k.add(rod(T.p(0.27, -0.026, c2), T.p(0.395, -0.03, c2), 0.0125, 12), b, "gunmetal")
    k.add(rod(T.p(0.27, -0.04, 0.001), T.p(0.385, -0.044, 0.001), 0.007, 10), b, "graphite", lod1=False)
    # The knee: a wide dark barrel, a second one behind it, a big ivory disc outside with an orange centre.
    cb_ = "calf_l"
    C = k.bone_frame(cb_)
    Kh = k.head(cb_)
    K = Frame(Kh, X, FRONT_, Z)
    k.add(cyl(K, -0.046, 0.046, 0.043, 24, bevel=0.005), cb_, "graphite")
    k.add(tube(K, 0.02, 0.034, 0.047, 0.03, 24), cb_, "gunmetal", lod1=False)
    k.add(tube(K, -0.034, -0.02, 0.047, 0.03, 24), cb_, "gunmetal", lod1=False)
    B = Frame(Kh - FRONT_ * 0.036 + Z * 0.004, X, FRONT_, Z)
    for x0, x1, z in ((-0.038, -0.014, "gunmetal"), (-0.010, 0.010, "graphite"), (0.014, 0.038, "gunmetal")):
        k.add(cyl(B, x0, x1, 0.026, 18, bevel=0.003), cb_, z)
    k.add(cyl(K, 0.044, 0.056, 0.054, 28, bevel=0.003), cb_, "taupe")
    k.add(cyl(K, 0.054, 0.066, 0.052, 28, bevel=0.005), cb_, "white")
    k.add(cyl(K, 0.060, 0.0685, 0.031, 24, bevel=0.0015), cb_, "orange")
    k.add(cyl(K, -0.056, -0.044, 0.044, 24, bevel=0.004), cb_, "taupe")
    # The calf: a faceted plate, broad at the top, notched for the knee and arched up at the back.
    rows = [(0.030, 0.044, 0.042, 0.014, -0.006, 0.0), (0.095, 0.066, 0.057, 0.028, -0.014, 0.0),
            (0.150, 0.059, 0.051, 0.025, -0.009, 0.0), (0.255, 0.036, 0.037, 0.014, 0.004, 0.0)]
    ca = plate(C, rows, bevel=0.005)
    ca = cut(ca, cyl(Frame(Kh, C.a[2], C.a[0], C.a[1]), -0.2, 0.2, 0.058, 28))
    S = Frame(C.p(), C.a[2], C.a[0], C.a[1])
    ca = cut(ca, prism(S, [(0.0, -0.2), (0.068, -0.2), (0.068, -0.03), (0.0, 0.0)], -0.03, 0.03))
    ca = cut(ca, prism(S, [(0.3, -0.2), (0.188, -0.2), (0.196, -0.024), (0.232, 0.004), (0.3, 0.012)], -0.2, 0.2))
    ca = cut(ca, prism(S, [(0.096, -0.2), (0.096, -0.045), (0.0982, -0.045), (0.0982, -0.2)], -0.2, 0.2))
    k.add(ca, cb_, "white")
    k.add(plate(C, [(0.04, 0.036, 0.034, 0.012, -0.004, 0.0), (0.2, 0.034, 0.032, 0.012, -0.004, 0.0)], bevel=0.0), cb_,
          "graphite")
    pin(k, C.p(0.075, -0.066, 0.0), -C.a[1], cb_)
    # The grey strut below it and the thin ivory shin in front.
    k.add(plate(C, [(0.16, 0.030, 0.029, 0.010, -0.010, 0.0), (0.34, 0.025, 0.026, 0.009, -0.012, 0.0)], bevel=0.004),
          cb_, "gunmetal")
    k.add(box(C, (0.27, -0.0395, 0.0), (0.075, 0.0012, 0.004)), cb_, "graphite", lod1=False)
    k.add(plate(C, [(0.20, 0.014, 0.034, 0.008, 0.026, 0.0), (0.345, 0.012, 0.028, 0.007, 0.016, 0.0)], bevel=0.005), cb_,
          "white")
    # The right calf is ivory down to the ankle in the picture.
    k.add_r(plate(C, [(0.165, 0.012, 0.038, 0.007, -0.042, 0.0), (0.26, 0.010, 0.032, 0.006, -0.040, 0.0),
                      (0.342, 0.009, 0.029, 0.006, -0.037, 0.0)], bevel=0.004), cb_, "white")
    # The ankle.
    k.add(cyl(C, 0.32, 0.41, 0.021, 16), cb_, "graphite")
    k.add(tube(C, 0.348, 0.358, 0.027, 0.018, 18), cb_, "gunmetal", lod1=False)


# ------------------------------------------------------------------------------------------------ boots
def upper_row(f, w, h):
    """A boot section at `f`: half width `w`, top at height `h`."""
    b = (h - 0.028) / 2
    return (f, w, b, 0.0, 0.028 + b)


HEEL_ROWS = [(-0.108, 0.026, 0.098), (-0.100, 0.041, 0.138), (-0.070, 0.047, 0.150), (-0.035, 0.049, 0.138),
             (0.0, 0.050, 0.138), (0.030, 0.050, 0.150), (0.052, 0.050, 0.136), (0.080, 0.052, 0.108),
             (0.110, 0.054, 0.092)]
TOE_ROWS = [(0.110, 0.054, 0.092), (0.150, 0.055, 0.082), (0.185, 0.048, 0.070), (0.205, 0.034, 0.056),
            (0.213, 0.016, 0.042)]


def plan(cx, f0, f1, grow=0.0):
    """The sole's outline between two front coordinates, as (x, front) points."""
    w = [(-0.114, 0.022), (-0.104, 0.038), (-0.08, 0.046), (-0.03, 0.046), (0.03, 0.047), (0.09, 0.055),
         (0.14, 0.057), (0.18, 0.050), (0.205, 0.034), (0.218, 0.014)]

    def half(f):
        for a, b in zip(w, w[1:]):
            if a[0] <= f <= b[0]:
                return a[1] + (b[1] - a[1]) * (f - a[0]) / (b[0] - a[0]) + grow
        return w[0][1] + grow if f < w[0][0] else w[-1][1] + grow

    fs = sorted({f0, f1} | {f for f, _ in w if f0 < f < f1})
    return [(cx + half(f), f) for f in fs] + [(cx - half(f), f) for f in reversed(fs)]


def boots(k):
    fb, bb = "foot_l", "ball_l"
    Ah = k.head(fb)
    cx = Ah.x
    F = WY((cx, 0.0, 0.0))

    def upper(g=0.0):
        return org(F, [upper_row(*r) for r in HEEL_ROWS], n=22, p=3.0, steps=2, grow=g)

    # The upper with its ankle opening, a dark collar inside.
    k.add(cut(upper(), sphere(fwd(cx, 0.0, 0.150), 0.038, 20, 12, scale=(1.0, 1.05, 1.0))), fb, "white")
    k.add(sphere(fwd(cx, 0.0, 0.128), 0.041, 18, 10, scale=(0.95, 1.0, 0.85)), fb, "graphite")
    k.add(org(F, [upper_row(*r) for r in TOE_ROWS], n=22, p=3.0, steps=2), bb, "white")
    # The grey heel counter.
    X_ = WX()
    k.add(keep(upper(0.0035), prism(X_, [(-0.2, 0.02), (-0.016, 0.02), (-0.036, 0.07), (-0.052, 0.098), (-0.070, 0.106),
                                         (-0.2, 0.108)], cx - 0.1, cx + 0.1)), fb, "gunmetal")
    # The dark strap over the instep with an ivory tab, a seam at the ankle.
    k.add(keep(upper(0.0035), prism(X_, [(0.046, 0.02), (0.082, 0.02), (0.070, 0.2), (0.034, 0.2)], cx - 0.1, cx + 0.1)),
          fb, "graphite")
    k.add(keep(upper(0.006), prism(X_, [(0.053, 0.04), (0.074, 0.04), (0.063, 0.2), (0.042, 0.2)], cx - 0.1, cx + 0.1)),
          fb, "white")
    k.add(keep(upper(0.001), prism(X_, [(-0.02, 0.092), (0.026, 0.074), (0.0265, 0.077), (-0.0195, 0.095)], cx - 0.1,
                                   cx + 0.1)), fb, "graphite", lod1=False)
    # The sole: an orange band over a dark tread split at the arch.
    Zf = WZ()
    k.add(prism(Zf, plan(cx, -0.114, 0.110, 0.003), 0.022, 0.038, bevel=0.004), fb, "orange")
    k.add(prism(Zf, plan(cx, 0.110, 0.218, 0.003), 0.022, 0.038, bevel=0.004), bb, "orange")
    k.add(prism(Zf, plan(cx, -0.112, -0.004, 0.001), 0.0, 0.025, bevel=0.003), fb, "tread")
    k.add(prism(Zf, plan(cx, -0.01, 0.06, -0.006), 0.012, 0.025), fb, "tread", lod1=False)
    k.add(prism(Zf, plan(cx, 0.052, 0.108, 0.001), 0.0, 0.025, bevel=0.003), fb, "tread")
    for f0, f1 in ((0.112, 0.144), (0.149, 0.178), (0.183, 0.214)):
        k.add(prism(Zf, plan(cx, f0, f1, 0.001), 0.0, 0.025, bevel=0.003), bb, "tread")
