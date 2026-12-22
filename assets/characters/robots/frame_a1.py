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
import os

import bmesh
import bpy
from mathutils import Vector

import a1_sheets as S_
import robot_lib as R
from robot_lib import WX, WY, WZ, Frame, Shape, box, crect, cyl, loft, prism, rod, sphere, tube

X, Y, Z = R.X, R.Y, R.Z
FRONT_ = -R.Y

PREFIX = "A1"
LOD1_TRIS = 9000
EMIT_STRENGTH = 2.5
SKELETON = {"clavicle": 0.060, "upperarm": 0.01, "lowerarm": 0.025, "shoulder_lift": 0.020,
            "thigh": -S_.KNEE_UP, "calf": S_.KNEE_UP}
# The shoulder caps sit over the arms' blocks in the T-pose only.
BAKE_SHIFT = {"clavicle_l": (0.0, 0.0, 0.35), "clavicle_r": (0.0, 0.0, 0.35)}
CONCEPT = str(R.HERE / "a1" / "reference.png")
HERO = ("Jog_F", 0.3, (-0.8, -1.0, 0.22))
UV_WEIGHTS = {"head": 2.2, "spine_03": 2.1, "hand_l": 1.3, "hand_r": 1.3}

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
    # Cloth covered whole by the painted pack sheets, webbing, strap leather, bare steel (see `robot_lib.sheet_layers`).
    "cloth": dict(color=(0.165, 0.145, 0.036), rough=0.9, metal=0.0, wear=0.0, vary=0.0, pattern=2),
    "web": dict(color=(0.17, 0.15, 0.042), rough=0.88, metal=0.0, wear=0.0, vary=0.06, pattern=3),
    "web_dk": dict(color=(0.075, 0.066, 0.024), rough=0.9, metal=0.0, wear=0.0, vary=0.06, pattern=3),
    "strap": dict(color=(0.27, 0.095, 0.036), rough=0.62, metal=0.0, wear=0.0, vary=0.08, pattern=4),
    "steel": dict(color=(0.30, 0.27, 0.25), rough=0.34, metal=0.75, wear=0.1, vary=0.05),
    "graphite": dict(color=(0.024, 0.023, 0.025), rough=0.5, metal=0.3, wear=0.04, vary=0.1),
    "gunmetal": dict(color=(0.095, 0.08, 0.078), rough=0.42, metal=0.35, wear=0.1, vary=0.06),
    "taupe": dict(color=(0.19, 0.15, 0.13), rough=0.45, metal=0.2, wear=0.15, vary=0.04),
    "glow": dict(color=(0.3, 0.9, 0.75), rough=0.3, metal=0.0, wear=0.0, vary=0.0, emit=(0.25, 1.0, 0.72)),
    "dot": dict(color=(0.13, 0.66, 0.48), rough=0.35, metal=0.0, wear=0.0, vary=0.0, emit=(0.02, 0.12, 0.08)),
}


def _sheet(name, face, u, v, on, within=None):
    return dict(image=str(S_.OUT / f"{name}.png"), height=str(S_.OUT / f"{name}_h.png"), face=face, u=u, v=v, on=on,
                depth=0.012 if on == "cloth" else 0.0011, within=within)


LOOK = dict(
    edge=0.3, edge_lift=1.12, edge_power=1.2, chip_color=(0.3, 0.13, 0.04, 1.0), chip_rim=0.15, chip_scale=30.0,
    chip_metal=0.05, chip_rough=0.1, rust=0.12, stain_color=(0.5, 0.31, 0.16, 1.0), stain_max=0.4, dirt_height=0.5,
    brush=0.12, brush_rough=0.08, brush_scale=2.0, blot=0.1, ao_floor=0.42, ao_distance=0.07, lit_base=0.93,
    lit_gain=0.04, stripes=False, tex=4096, ink=0.8, ink_width=0.007,
    ink_skip=(0.103, 0.180),
    # The worn orange mark on the outside of both thighs: centre and size in (front, up).
    decals=[dict(image=str(R.HERE / "a1" / "thigh_mark.png"), center=(0.046, 0.762), size=(0.075, 0.205),
                 x_min=0.1, z=(0.55, 0.9))],
    # The painted detail sheets (`a1_sheets.py` draws them).
    sheets=[_sheet("marks_side", "side", (-0.26, 0.26), (0.0, 1.75), "plate", within=(0, 0.0, 0.24)),
            _sheet("marks_side_l", "side_l", (-0.26, 0.26), (0.0, 1.75), "plate", within=(0, 0.0, 0.24)),
            _sheet("marks_back", "back", (-0.82, 0.82), (0.0, 1.75), "plate"),
            _sheet("marks_front", "front", (-0.82, 0.82), (0.0, 1.75), "plate"),
            _sheet("marks_top", "top", (-0.82, 0.82), (-0.26, 0.26), "plate", within=(0, 0.12, 0.8)),
            _sheet("pack_back", "back", (-S_.PACK_X, S_.PACK_X), S_.PACK_Z, "cloth"),
            _sheet("pack_side", "side", (S_.PACK_F - S_.PACK_D, S_.PACK_F + S_.PACK_D), S_.PACK_Z, "cloth")],
)
SOCKETS = {"Back": ("spine_03", (0.0, 0.115, 1.285))}  # the port's face, where a pack plugs in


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


def lay(F, dirn):
    """The frame for outlines laid on the side of F that faces `dirn`: 2 = along axis 2 (outline points in axes 0
    and 1), 1 = along axis 1 (outline points in axes 2 and 0). Its own axis 0 points out of that side."""
    return Frame(F.p(), F.a[2], F.a[0], F.a[1]) if dirn == 2 else Frame(F.p(), F.a[1], F.a[2], F.a[0])


def over(F, rows, poly, dirn=2, h=0.0035, sign=1, bevel=0.0018, **kw):
    """A second, raised plate that follows the plate `rows` and has the outline `poly` (see `lay`)."""
    a = (0.004, 0.3) if sign > 0 else (-0.3, -0.004)
    return keep(plate(F, rows, bevel=0.004, grow=h, **kw), prism(lay(F, dirn), poly, *a)).bevel(bevel, 1, 40.0)


def recess(sh, F, rows, poly, dirn=2, d=0.004, sign=1, **kw):
    """`sh` with a pocket `d` deep and the outline `poly` cut into it."""
    a = (0.004, 0.3) if sign > 0 else (-0.3, -0.004)
    return cut(sh, cut(prism(lay(F, dirn), poly, *a), plate(F, rows, bevel=0.0, grow=-d, **kw)))


def oct_(u0, u1, v0, v1, c=0.006):
    """A rectangle with cut corners."""
    return [(u1 - c, v0), (u1, v0 + c), (u1, v1 - c), (u1 - c, v1), (u0 + c, v1), (u0, v1 - c), (u0, v0 + c),
            (u0 + c, v0)]


def cable(k, pts, r, bone, zone="graphite", lod1=False, mirror=False, n=8, steps=5):
    """A hose along a smooth curve through world points."""
    P_ = [Vector(p) for p in spline(pts, steps)]
    bm = bmesh.new()
    rings, up = [], None
    for i, p in enumerate(P_):
        d = (P_[min(i + 1, len(P_) - 1)] - P_[max(i - 1, 0)]).normalized()
        a = (up or (X if abs(d.x) < 0.8 else Z))
        a = (a - d * a.dot(d)).normalized()
        up, c = a, d.cross(a)
        rings.append([bm.verts.new(p + (a * math.cos(t) + c * math.sin(t)) * r)
                      for t in (2 * math.pi * j / n for j in range(n))])
    return k.add(skin(bm, rings), bone, zone, lod1, mirror)


def piston(k, p0, p1, r, bone, mirror=True, split=0.55):
    """A dark cylinder with a bright rod and end caps."""
    p0, p1 = Vector(p0), Vector(p1)
    m = p0.lerp(p1, split)
    k.add(rod(p0, m, r, 12), bone, "graphite", mirror=mirror)
    k.add(rod(p0.lerp(p1, split - 0.06), p0.lerp(p1, split + 0.02), r * 1.18, 12), bone, "gunmetal", False, mirror)
    k.add(rod(m, p1, r * 0.55, 10), bone, "steel", False, mirror)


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
    if os.environ.get("VALETF_BACK") == "pack":  # the pack the reference picture has, for a side-by-side with it
        pack(k)
    else:  # bare, with the port the packs plug into
        from frame_kin import port
        port(k)
    hips(k)
    head(k)
    arms(k)
    legs(k)
    fit_legs(k)
    boots(k)
    hands(k)
    finish(k)


def hands(k):
    k.hand(z_palm="graphite", z_back="gunmetal", z_finger="graphite", z_knuckle="graphite", width=1.0)
    # One ivory plate over the back of the hand.
    F = k.bone_frame("hand_l")
    k.add(plate(F, [(-0.008, 0.026, 0.007, 0.004, 0.0, 0.020), (0.020, 0.040, 0.008, 0.005, 0.0, 0.022),
                    (0.062, 0.038, 0.006, 0.004, 0.0, 0.021)], bevel=0.003), "hand_l", "white")
    for f in ("index", "middle", "ring", "pinky"):
        for n_, h in (("01", 0.0112), ("02", 0.0104)):
            G = k.bone_frame(f"{f}_{n_}_l")
            ln = k.length(f"{f}_{n_}_l")
            k.add(box(G, (ln * 0.52, 0.0, h), (ln * 0.27, 0.0062, 0.0022), bevel=0.0012), f"{f}_{n_}_l", "white", lod1=False)


def finish(k):
    """A cut can leave a face doubled on the same corners: keep one of each."""
    for i, (verts, faces, *rest) in enumerate(k.parts):
        seen = {frozenset(f): f for f in faces if len(set(f)) > 2}
        k.parts[i] = (verts, list(seen.values()), *rest)


# ------------------------------------------------------------------------------------------------ head
def H(px, py):
    """A point of the enlarged picture's head (8 px per picture pixel) as (front, up)."""
    return (0.006 + (530 - px) * 0.00061, 1.705 - (py - 85) * 0.00058)


# The whole helmet's side outline: brow, cap, blunt rear, dark underside, jaw, chin, visor front.
OUTLINE = [(284, 235), (298, 168), (344, 126), (436, 92), (566, 85), (660, 110), (714, 146), (726, 190), (718, 236),
           (652, 345), (500, 358), (412, 425), (374, 458), (322, 468), (298, 436), (282, 330)]
# Across the head: (how far out, how much of the outline is left there): a flat front and top, a chamfer, flat sides.
ACROSS = [(0.34, 1.0), (0.70, 0.945), (0.90, 0.80), (1.0, 0.60)]
WHITE = [(200, 40), (800, 40), (800, 215), (716, 236), (612, 226), (520, 266), (470, 330), (428, 352), (416, 388),
         (400, 425), (340, 450), (318, 500), (200, 500)]
VISOR = [(200, 172), (300, 164), (345, 150), (408, 144), (428, 152), (432, 172), (420, 190), (388, 216), (374, 256),
         (360, 306), (326, 346), (290, 384), (200, 392)]


def taper(f, z):
    """The share of the helmet's width left at a front coordinate and height: full at the ears, a wedge toward the
    visor, narrower still at the chin, a little drawn in at the rear."""
    ear, nose = H(470, 0)[0], H(284, 0)[0]
    front = max(0.0, min(1.0, (f - ear) / (nose - ear)))
    low = max(0.0, min(1.0, (1.60 - z) / 0.11))
    rear = max(0.0, min(1.0, (-f - 0.02) / 0.1))
    return (1 - 0.45 * front) * (1 - 0.30 * low) * (1 - 0.14 * rear)


def helmet(grow=1.0, w=0.094):
    """The helmet volume: the side outline carried across the head in flat facets, narrower at the chin and the
    rear."""
    pts = [H(*p) for p in OUTLINE]
    cx, cz = H(500, 262)
    secs = [(s * w * grow, [(cx + (f - cx) * q * grow, cz + (z - cz) * q * grow) for f, z in pts])
            for s, q in [(-a, b) for a, b in reversed(ACROSS)] + ACROSS]
    sh = loft(WX(), secs)
    # Folds where the taper starts, so every facet stays flat and no inner shell shows through.
    for co, no in ((Vector((0, -H(470, 0)[0], 0)), Vector((0, 1, 0))), (Vector((0, 0.02, 0)), Vector((0, 1, 0)))):
        bmesh.ops.bisect_plane(sh.bm, geom=sh.bm.verts[:] + sh.bm.edges[:] + sh.bm.faces[:], plane_co=co, plane_no=no)
    bmesh.ops.remove_doubles(sh.bm, verts=sh.bm.verts[:], dist=0.0004)
    for v in sh.bm.verts:
        v.co.x *= taper(-v.co.y, v.co.z)
    bmesh.ops.triangulate(sh.bm, faces=[f for f in sh.bm.faces if len(f.verts) > 4])
    return sh.bevel(0.0028, 2, 13.0)


FRONT_FRAME = Frame(Vector((0, 0, 0)), FRONT_, X, Z)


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
    # A heavy brow that dips to the middle over the visor, and a chin that rises to meet it: a hard stare.
    hood = keep(helmet(1.012), prism(FRONT_FRAME, [(-0.016, 1.639), (0.016, 1.639), (0.036, 1.650), (0.078, 1.670), (0.078, 1.700),
                                                  (-0.078, 1.700), (-0.078, 1.670), (-0.036, 1.650)], 0.075, 0.4))
    k.add(hood.bevel(0.0016, 1, 40.0), b, "white", mirror=False)
    guard = keep(helmet(1.012), prism(FRONT_FRAME, [(0.010, 1.539), (0.024, 1.530), (0.040, 1.510), (0.030, 1.47),
                                                   (-0.030, 1.47), (-0.040, 1.510), (-0.024, 1.530), (-0.010, 1.539)], 0.075, 0.4))
    k.add(guard.bevel(0.0016, 1, 40.0), b, "white", mirror=False)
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
    # Raised armour on the helmet: the brow over the visor, the cap's side plates, the cheek guards.
    big = helmet(1.022, 0.0945)
    vis = side([H(*p) for p in VISOR])
    for poly, x0 in (([(300, 60), (420, 60), (506, 80), (512, 128), (440, 140), (408, 136), (345, 142), (300, 157)], 0.0),
                     ([(532, 120), (640, 138), (690, 168), (690, 200), (612, 206), (560, 218), (532, 180)], 0.028),
                     ([(396, 262), (420, 268), (424, 330), (402, 372), (362, 408), (336, 420), (334, 396), (372, 346)],
                      0.028)):
        p = keep(big, side([H(*q) for q in poly]))
        p = cut(p, vis)
        if x0:
            for sx in (1, -1):
                hf = keep(p, wbox(sx * (x0 + 0.1), 0.0, 1.6, 0.1, 0.4, 0.4))
                k.add(hf.bevel(0.0014, 1, 45.0), b, "white", mirror=False)
        else:
            k.add(p.bevel(0.0014, 1, 45.0), b, "white", mirror=False)
    # A dark seal round the visor.
    rim = cut(keep(helmet(1.003), side([H(530 + (x - 530) * 0.985 + 6, y) for x, y in VISOR])),
              side([H(x - 5, 268 + (y - 268) * 0.965) for x, y in VISOR]))
    k.add(rim, b, "graphite", lod1=False, mirror=False)
    # Breather slots on the jaw, hoses from the underside down to the collar.
    for i in range(3):
        f, z = H(346 + 16 * i, 424 - 9 * i)
        k.add_sym(wbox(0.047 * taper(f, z) / taper(0.0, z), f, z, 0.012, 0.0022, 0.0075, bevel=0.0008), b, "graphite", lod1=False)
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
    for s_ in (1, -1):
        cable(k, [fwd(s_ * 0.020, -0.052, 1.41), fwd(s_ * 0.024, -0.060, 1.45), fwd(s_ * 0.020, -0.052, 1.50),
                  fwd(s_ * 0.016, -0.034, 1.555)], 0.0055, nb, "graphite" if s_ > 0 else "gunmetal")
        cable(k, [fwd(s_ * 0.046, 0.004, 1.41), fwd(s_ * 0.053, 0.004, 1.45), fwd(s_ * 0.046, 0.008, 1.50),
                  fwd(s_ * 0.034, 0.010, 1.55)], 0.0042, nb, "strap" if s_ > 0 else "graphite")


# ------------------------------------------------------------------------------------------------ torso
# z, half width, half depth, chamfer, x, front
CHEST = [(1.135, 0.080, 0.066, 0.022, 0.0, 0.02), (1.185, 0.103, 0.080, 0.026, 0.0, 0.022),
         (1.255, 0.126, 0.096, 0.030, 0.0, 0.026), (1.335, 0.136, 0.097, 0.030, 0.0, 0.024),
         (1.398, 0.124, 0.082, 0.028, 0.0, 0.016), (1.430, 0.086, 0.060, 0.022, 0.0, 0.008)]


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
        S = Frame((sx * 0.098, sh.y, 1.322), X * sx, FRONT_, Z)
        shell = cut(shell, cyl(S, 0.0, 0.1, 0.084, 28))
    # Seams: down the breastbone, across under the breast plates.
    shell = cut(shell, wbox(0.0, 0.15, 1.3, 0.0013, 0.07, 0.115))
    shell = cut(shell, cut(wbox(0.0, 0.0, 1.222, 0.2, 0.2, 0.0012), wbox(0.0, -0.1, 1.222, 0.3, 0.12, 0.01)))
    W = WZ()
    # Pockets low on both sides of the chest with slats in them, and one on the breastbone.
    vent = [(0.034, 1.158), (0.066, 1.166), (0.076, 1.206), (0.036, 1.206)]
    for sx in (1, -1):
        shell = cut(shell, cut(prism(Frame((0, 0, 0), FRONT_, X * sx, Z), vent, 0.02, 0.3),
                               plate(W, CHEST, bevel=0.0, grow=-0.007)))
    k.add(shell, b, "white", mirror=False)
    for z in (1.168, 1.178, 1.188, 1.198):
        k.add_sym(wbox(0.055, cf(z) - 0.007, z, 0.022, 0.006, 0.0026, bevel=0.0008), b, "gunmetal", lod1=False)
    # Raised breast plates, a collar plate, and shoulder blades either side of the pack.
    fr = Frame((0, 0, 0), FRONT_, X, Z)
    big = plate(W, CHEST, bevel=0.006, grow=0.0045)
    arm = cyl(Frame((0.098, sh.y, 1.322), X, FRONT_, Z), -0.02, 0.1, 0.091, 28)
    for poly in ([(0.010, 1.238), (0.060, 1.232), (0.118, 1.246), (0.118, 1.300), (0.084, 1.352), (0.030, 1.356),
                  (0.010, 1.340)], [(0.008, 1.372), (0.046, 1.370), (0.060, 1.386), (0.044, 1.408), (0.008, 1.410)]):
        k.add_sym(cut(keep(big, prism(fr, poly, 0.03, 0.3)), arm).bevel(0.0016, 1, 40.0), b, "white")
    k.add(plate(WZ(), CHEST, bevel=0.0, grow=-0.005), b, "graphite", mirror=False)
    S = Frame((0.0, sh.y, 1.322), X, FRONT_, Z)
    k.add_sym(cyl(S, 0.08, 0.112, 0.08, 28, bevel=0.004), b, "graphite")
    k.add_sym(tube(S, 0.108, 0.119, 0.074, 0.056, 28), b, "graphite")
    k.add_sym(tube(S, 0.110, 0.115, 0.052, 0.044, 24), b, "gunmetal", lod1=False)
    # The collar the neck stands in.
    k.add(tube(WZ(), 1.418, 1.448, 0.058, 0.04, 24, 0.0, 0.006), b, "graphite", mirror=False)
    for sx in (1, -1):
        for i in range(8):
            t = math.radians(20 + 45 * i)
            c = S.p(sx * 0.1185, 0.065 * math.cos(t), 0.065 * math.sin(t))
            k.add(R.bolt(c, X * sx, r=0.0036, h=0.002, n=6), b, "steel", lod1=False, mirror=False)
    # The front (the picture does not show it): a lit sensor, two pins, a small orange tag.
    k.add(wbox(0.052, cf(1.3) + 0.0050, 1.292, 0.016, 0.003, 0.009, bevel=0.0012), b, "graphite", mirror=False)
    k.add(wbox(0.052, cf(1.3) + 0.0070, 1.292, 0.011, 0.002, 0.004, bevel=0.0008), b, "glow", mirror=False)
    k.add(wbox(-0.052, cf(1.3) + 0.0046, 1.292, 0.017, 0.0022, 0.005, bevel=0.0008), b, "orange", lod1=False,
          mirror=False)
    for x in (0.03, -0.03):
        k.add(R.bolt(fwd(x, cf(1.17), 1.17), FRONT_, r=0.0035, h=0.001, n=8), b, "graphite", lod1=False, mirror=False)


# ------------------------------------------------------------------------------------------------ pack
PACK_ROWS = [(0.968, 0.080, 0.044), (0.980, 0.114, 0.066), (1.005, 0.130, 0.079), (1.06, 0.137, 0.085),
             (1.15, 0.137, 0.086), (1.26, 0.133, 0.082), (1.35, 0.130, 0.080), (1.405, 0.122, 0.074),
             (1.435, 0.106, 0.062), (1.452, 0.072, 0.040)]
PACK_P = 4.4
PACK_CURVE = spline(PACK_ROWS, 5)


def pack_half(z):
    for a, b in zip(PACK_CURVE, PACK_CURVE[1:]):
        if z <= b[0]:
            t = max(0.0, (z - a[0]) / (b[0] - a[0]))
            return a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t
    return PACK_CURVE[-1][1:]


def pack_wall(u, z, which):
    """The bag's own surface: |x| of its side at front `u`, or the front coordinate of its back at x = `u`."""
    a, b = pack_half(z)
    if which == "side":
        return a * (1 - min(0.97, abs(u - S_.PACK_F) / b) ** PACK_P) ** (1 / PACK_P)
    return S_.PACK_F - b * (1 - min(0.97, abs(u) / a) ** PACK_P) ** (1 / PACK_P)


def lift(u, z, which):
    """How far the sewn panels stand out of the bag there."""
    f = S_.puff_side(u - S_.PACK_F, z) if which == "side" else S_.puff_back(u, z)
    return float(f) + (0.003 if f > 1e-4 else 0.0)


def bag(disp, n=84, rows=30):
    """The bag's mesh pushed out by `disp(u, z, which)` (u = x on the back, front on the sides)."""
    z0, z1 = PACK_ROWS[0][0], PACK_ROWS[-1][0]
    zs = [z0 + (z1 - z0) * i / rows for i in range(rows + 1)]
    ends = [r[0] for r in PACK_CURVE if r[0] < 1.0 or r[0] > 1.40]  # finer where the bag rounds over
    zs = sorted([z for z in zs if 1.0 <= z <= 1.40] + ends)
    bm = bmesh.new()
    rings = []
    for z in zs:
        a, b = pack_half(z)
        ring = se(a, b, n, PACK_P, 0.0, S_.PACK_F)
        out = []
        for i, (x, f) in enumerate(ring):
            (xa, fa), (xb, fb) = ring[i - 1], ring[(i + 1) % n]
            nx, nf = fb - fa, xa - xb
            ln = math.hypot(nx, nf) or 1.0
            nx, nf = nx / ln, nf / ln
            w = float(S_.smooth(0.5, 0.85, abs(nx)))
            d = w * disp(f, z, "side") + (1 - w) * (disp(x, z, "back") if nf < 0 else 0.0)
            # a filled bag is never quite even
            d += 0.0016 * math.sin(17 * x + 31 * z + 1.3) + 0.0013 * math.sin(43 * z - 25 * f + 9 * x)
            out.append(bm.verts.new(WZ().p(z, x + nx * d, f + nf * d)))
        rings.append(out)
    return skin(bm, rings)


def panel_shape(p, which):
    """One sewn panel as a pillow of its own: the bag's surface pushed out inside the panel's outline."""
    def disp(u, z, w):
        if w != which:
            return 0.004
        u = u - S_.PACK_F if w == "side" else u
        d = float(S_.rrect(u, z, *p[:5]))
        return 0.0035 + p[5] * (0.75 * float(S_.smooth(0.004, -0.016, d)) + 0.4 * float(S_.smooth(0.0, -0.05, d)))

    u0, u1, z0, z1, r = p[:5]
    pts = []
    for cu, cz, a0 in ((u1 - r, z1 - r, 0), (u0 + r, z1 - r, 90), (u0 + r, z0 + r, 180), (u1 - r, z0 + r, 270)):
        for i in range(6):
            t = math.radians(a0 + 18 * i)
            pts.append((cu + r * math.cos(t), cz + r * math.sin(t)))
    if which == "side":
        return keep(bag(disp), prism(WX(), [(S_.PACK_F + u, z) for u, z in pts], 0.09, 0.4))
    sh = keep(bag(disp), prism(WY(), pts, -0.6, 0.6))
    f1 = S_.PACK_F + (0.045 if z1 > 1.5 else -0.03)
    return keep(sh, side([(f1, 0.9), (f1, 1.7), (-0.6, 1.7), (-0.6, 0.9)]))


def buckle(k, c, out, down, b, w=0.0125, h=0.009, zone="steel"):
    """A roller buckle standing on a strap: an open frame, its bar and its prong."""
    c, out, down = Vector(c), Vector(out).normalized(), Vector(down).normalized()
    B = Frame(c, out, out.cross(down), down)
    fr = cut(box(B, (0, 0, 0), (0.0022, w, h), bevel=0.0012), box(B, (0, 0, 0), (0.02, w - 0.0032, h - 0.0032)))
    k.add(fr, b, zone, mirror=False)
    k.add(rod(B.p(0.0012, 0, -h + 0.002), B.p(0.0016, 0, h - 0.001), 0.0011, 6), b, zone, lod1=False, mirror=False)


def pack(k):
    b = "spine_03"
    pc = S_.PACK_F
    k.add(bag(lambda u, z, w: 0.0), b, "cloth", mirror=False)
    for p in (S_.CENTRE, S_.LOW, S_.LID):
        k.add(panel_shape(p, "back"), b, "cloth", mirror=False)
    for p in (S_.S_TOP, S_.S_POUCH):
        k.add_sym(panel_shape(p, "side"), b, "cloth")

    def on_back(x, z, d=0.0):
        return fwd(x, pack_wall(x, z, "back") - lift(x, z, "back") - d, z)

    def on_side(f, z, d=0.0):
        return fwd(pack_wall(f, z, "side") + lift(f, z, "side") + d, f, z)

    # The stiff back plate and its pads, between the pack and the body.
    k.add(plate(WZ(), [(1.0, 0.098, 0.010, 0.006, 0.0, pc + 0.086), (1.39, 0.092, 0.010, 0.006, 0.0, pc + 0.084)],
                bevel=0.003), b, "graphite", mirror=False)
    # Leather straps: from under the lid, through a buckle, a loose tongue with holes hanging out.
    for x in (0.066, -0.066):
        for z0, zb, z1, dx in ((1.304, 1.226, 1.172, 0.0), (1.118, 1.086, 1.018, -0.012 if x > 0 else 0.004)):
            top = [on_back(x, z0 - (z0 - zb) * t, 0.0022) for t in (0.0, 0.25, 0.5, 0.75, 1.0)]
            k.add(webbing(top, 0.0088, 0.0032).bevel(0.0008, 1, 40.0), b, "strap", mirror=False)
            tail = [on_back(x, zb + 0.010, 0.0060)] + [
                on_back(x + dx * t, zb - (zb - z1) * t, 0.0050 + 0.006 * t * t) for t in (0.0, 0.3, 0.6, 0.85, 1.0)]
            k.add(webbing(tail, 0.0078, 0.0028).bevel(0.0008, 1, 40.0), b, "strap", mirror=False)
            buckle(k, on_back(x, zb, 0.0075), Y, Z, b)
            k.add(webbing([on_back(x - 0.011, zb - 0.017, 0.006), on_back(x, zb - 0.017, 0.0098),
                           on_back(x + 0.011, zb - 0.017, 0.006)], 0.0032, 0.0022, side=Z), b, "strap", lod1=False,
                  mirror=False)
            for t in (0.55, 0.72, 0.88):
                k.add(R.bolt(on_back(x + dx * t, zb - (zb - z1) * t, 0.0066 + 0.006 * t * t), Y, r=0.0013, h=0.0006,
                             n=6), b, "graphite", lod1=False, mirror=False)
            # the stitched anchor at the top
            k.add(R.bolt(on_back(x, z0 - 0.012, 0.0036), Y, r=0.003, h=0.0014, n=10), b, "steel", lod1=False,
                  mirror=False)
    # Two thin teal light lines over everything, a bright knot at each corner.
    for z in (1.352, 1.146):
        env = lambda u, zz, w, z=z: max(lift(u, z, w), 0.0) + 0.0026  # noqa: E731
        ring = keep(bag(env, n=80), wbox(0.0, pc, z, 0.3, 0.3, 0.0014))
        k.add(keep(ring, side([(pc + 0.07, 0.9), (pc + 0.07, 1.6), (-0.6, 1.6), (-0.6, 0.9)])), b, "glow", mirror=False)
        k.add_sym(sphere(on_back(0.106, z, 0.001), 0.0048, 10, 8, scale=(1.5, 1.0, 1.0)), b, "glow", lod1=False)
        k.add_sym(tube(Frame(on_back(0.106, z, 0.0), Y, X, Z), -0.002, 0.004, 0.0085, 0.0056, 14), b, "gunmetal",
                  lod1=False)
    # A compression strap slanting over each side, with a ladder lock, and one across the pouch.
    for a, c, zn in (((0.062, 1.330), (-0.066, 1.226), "web_dk"), ((0.062, 1.095), (-0.066, 1.112), "web")):
        pts = [on_side(pc + a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t, 0.002) for t in
               (0, 0.12, 0.25, 0.4, 0.5, 0.6, 0.75, 0.88, 1.0)]
        k.add_sym(webbing(pts, 0.0062, 0.0026, side=Z), b, zn)
        f, z = pc + a[0] + (c[0] - a[0]) * 0.32, a[1] + (c[1] - a[1]) * 0.32
        d = (pts[4] - pts[2]).normalized()
        nn = d.cross(Z).normalized()
        B = Frame(on_side(f, z, 0.005), nn if nn.x > 0 else -nn, d, Z)
        lock = cut(box(B, (0, 0, 0), (0.0032, 0.013, 0.0095), bevel=0.0014), box(B, (0, 0.0055, 0), (0.02, 0.0024, 0.0065)))
        lock = cut(lock, box(B, (0, -0.0045, 0), (0.02, 0.0024, 0.0065)))
        k.add_sym(lock, b, "graphite", lod1=False)
        k.add_sym(webbing([B.p(0.003, 0.004, 0), B.p(0.006, 0.010, -0.012), B.p(0.005, 0.012, -0.034)], 0.0055, 0.0022,
                          side=Y), b, zn, lod1=False)
    # Zip pulls: a steel slider and a cord loop.
    zf = pc + 0.006
    k.add_sym(wbox(on_side(zf, 1.330).x + 0.003, zf, 1.330, 0.003, 0.0042, 0.006, bevel=0.001), b, "steel", lod1=False)
    k.add_sym(webbing([on_side(zf, 1.326, 0.006), on_side(zf + 0.002, 1.312, 0.0075), on_side(zf + 0.003, 1.294, 0.006)],
                      0.0028, 0.0024, side=Y), b, "strap", lod1=False)
    # A carabiner on a loop at the right rear edge.
    c0 = on_back(-0.118, 1.205, 0.004)
    Q = Frame(c0 + Z * -0.022, Vector((-0.75, 0.66, 0)), Vector((0.66, 0.75, 0)), Z)
    ring = cut(prism(Q, [(0.011 * math.cos(t), 0.021 * math.sin(t)) for t in (i * math.pi / 9 for i in range(18))],
                     -0.0018, 0.0018),
               prism(Q, [(0.0078 * math.cos(t), 0.0178 * math.sin(t)) for t in (i * math.pi / 9 for i in range(18))],
                     -0.01, 0.01))
    k.add(ring, b, "steel", mirror=False)
    k.add(webbing([c0 + Z * 0.024, c0 + Z * 0.008 + Y * 0.004, c0 - Z * 0.003], 0.007, 0.003), b, "web_dk", lod1=False,
          mirror=False)
    # The grab loop, and loose webbing with folded ends under the bag.
    k.add(webbing([fwd(0.034, pc + 0.040, 1.440), fwd(0.030, pc + 0.044, 1.462), fwd(0.0, pc + 0.046, 1.474),
                   fwd(-0.030, pc + 0.044, 1.462), fwd(-0.034, pc + 0.040, 1.440)], 0.009, 0.006, side=Y)
          .bevel(0.0015, 1, 40.0), b, "web_dk", mirror=False)
    for x, z1, z, sway in ((0.062, 0.885, "web", 0.006), (0.040, 0.858, "web_dk", -0.004), (-0.046, 0.905, "web_dk", 0.005),
                           (-0.084, 0.880, "web", -0.007)):
        k.add(webbing([fwd(x, pc - 0.018, 0.985), fwd(x + sway * 0.6, pc - 0.030, 0.955),
                       fwd(x + sway, pc - 0.029, (0.955 + z1) / 2), fwd(x + sway * 0.4, pc - 0.022, z1)], 0.0085, 0.003),
              b, z, lod1=False, mirror=False)
        k.add(wbox(x + sway * 0.4, pc - 0.022, z1 + 0.004, 0.0092, 0.0032, 0.0065, bevel=0.001), b, z, lod1=False,
              mirror=False)
    for x in (0.062, -0.084):
        buckle(k, fwd(x, pc - 0.031, 0.950), Y, Z, b, w=0.0115, h=0.008, zone="graphite")
    # Shoulder straps: padded, edged, with a ladder of webbing sewn on, buckled at the chest.
    st = [fwd(0.07, cb(1.34) - 0.02, 1.385), fwd(0.072, cb(1.38) - 0.006, 1.424), fwd(0.073, -0.03, 1.441),
          fwd(0.074, 0.02, 1.440), fwd(0.075, 0.066, 1.424), fwd(0.077, cf(1.37) + 0.006, 1.375),
          fwd(0.079, cf(1.32) + 0.005, 1.32), fwd(0.08, cf(1.26) + 0.005, 1.26), fwd(0.08, cf(1.2) + 0.005, 1.2)]
    dense = [Vector(p) for p in spline(st, 3)]
    k.add_sym(webbing(dense, 0.0215, 0.012).bevel(0.0035, 2, 40.0), b, "olive")

    def out_of(i, h):
        d = (dense[min(i + 1, len(dense) - 1)] - dense[max(i - 1, 0)]).normalized()
        return dense[i] - d.cross(X).normalized() * h

    sgn = 1.0 if out_of(len(dense) - 3, 0.01).y < dense[-3].y else -1.0
    k.add_sym(webbing([out_of(i, sgn * 0.0072) for i in range(3, len(dense))], 0.0095, 0.003), b, "web")
    for i in range(6, len(dense) - 2, 3):
        d = (dense[i + 1] - dense[i - 1]).normalized()
        k.add_sym(box(Frame(out_of(i, sgn * 0.0088), d, X, d.cross(X)), (0, 0, 0), (0.0022, 0.0190, 0.0014)), b, "web_dk",
                  lod1=False)
    lk = Frame(fwd(0.08, cf(1.215) + 0.013, 1.205), FRONT_, X, Z)
    lock = cut(box(lk, (0, 0, 0), (0.004, 0.019, 0.014), bevel=0.002), box(lk, (0, 0, 0.005), (0.02, 0.012, 0.003)))
    k.add_sym(cut(lock, box(lk, (0, 0, -0.005), (0.02, 0.012, 0.003))), b, "graphite")
    k.add_sym(webbing([fwd(0.08, cf(1.2) + 0.004, 1.2), fwd(0.105, 0.07, 1.165), fwd(0.112, 0.0, 1.13),
                       fwd(0.112, pc + 0.06, 1.085)], 0.009, 0.005, side=Z), b, "web")
    k.add_sym(webbing([fwd(0.08, cf(1.2) + 0.012, 1.196), fwd(0.081, cf(1.17) + 0.016, 1.17),
                       fwd(0.079, cf(1.145) + 0.010, 1.138)], 0.0085, 0.003), b, "web", lod1=False)


# ------------------------------------------------------------------------------------------------ waist and hips
def hips(k):
    k.add(org(WZ(), [(1.02, 0.076, 0.058, 0.0, 0.018), (1.1, 0.072, 0.056, 0.0, 0.02), (1.2, 0.086, 0.066, 0.0, 0.02)],
              n=20, p=2.8), "spine_02", "graphite", mirror=False)
    for z in (1.112, 1.128):
        k.add(loft(WZ(), [(zz, se(0.078, 0.062, 20, 2.8, 0.0, 0.02)) for zz in (z - 0.004, z + 0.004)]), "spine_02",
              "gunmetal", lod1=False, mirror=False)
    for i in range(5):
        z = 1.134 + i * 0.0105
        g = 0.0755 + 0.0021 * i
        k.add(loft(WZ(), [(z + dz, se(g + e, g * 0.79 + e, 20, 2.8, 0.0, 0.02)) for dz, e in
                          ((-0.004, -0.002), (-0.0015, 0.0025), (0.0015, 0.0025), (0.004, -0.002))]), "spine_02",
              "graphite", lod1=False, mirror=False)
    # The webbing belt and its keepers.
    k.add(loft(WZ(), [(zz, se(0.084, 0.068, 24, 2.8, 0.0, 0.02)) for zz in (1.066, 1.094)]), "spine_02", "web",
          mirror=False)
    k.add_sym(wbox(0.083, 0.03, 1.08, 0.005, 0.017, 0.017, bevel=0.002), "spine_02", "olive_lt", lod1=False)
    k.add(wbox(0.0, 0.09, 1.08, 0.022, 0.005, 0.015, bevel=0.002), "spine_02", "gunmetal", mirror=False)
    k.add(wbox(0.0, 0.0945, 1.08, 0.012, 0.003, 0.0085, bevel=0.0012), "spine_02", "steel", lod1=False, mirror=False)
    # A small belt pouch in front of each hip.
    k.add_sym(wbox(0.066, 0.080, 1.068, 0.017, 0.013, 0.024, ch=0.004, bevel=0.003), "spine_02", "olive")
    k.add_sym(wbox(0.066, 0.083, 1.082, 0.0182, 0.0132, 0.0125, ch=0.003, bevel=0.002), "spine_02", "olive_dk", lod1=False)
    k.add_sym(R.bolt(fwd(0.066, 0.0965, 1.076), FRONT_, r=0.0028, h=0.0014, n=8), "spine_02", "steel", lod1=False)
    # The ivory belly band.
    s1 = "spine_01"
    k.add(plate(WZ(), [(0.992, 0.098, 0.08, 0.03, 0.0, 0.018), (1.052, 0.088, 0.072, 0.028, 0.0, 0.02)], bevel=0.006),
          s1, "white", mirror=False)
    for f in (0.03, 0.03):
        k.add_sym(R.bolt(fwd(0.094, f, 1.035), X, r=0.004, h=0.001, n=8), s1, "graphite", lod1=False)
    k.add_sym(R.bolt(fwd(0.0965, 0.03, 1.01), X, r=0.0035, h=0.001, n=8), s1, "leather", lod1=False)
    k.add(org(WZ(), [(0.9, 0.08, 0.06, 0.0, 0.018), (1.0, 0.085, 0.066, 0.0, 0.018)], n=20, p=2.8), s1, "graphite",
          mirror=False)
    # The pelvis: a dark body that fills the space between the thighs' tops, one ivory shell round it from the back
    # through the crotch to the front (nothing hangs behind: the grey in the picture is the far thigh's inside).
    b = "pelvis"
    PV = [(0.800, 0.020, 0.034, 0.0, 0.012), (0.830, 0.040, 0.056, 0.0, 0.014), (0.875, 0.072, 0.068, 0.0, 0.016),
          (0.925, 0.096, 0.075, 0.0, 0.018), (0.990, 0.092, 0.070, 0.0, 0.018)]
    k.add(org(WZ(), PV, n=24, p=3.0), b, "graphite", mirror=False)
    Th = k.head("thigh_l")
    k.add_sym(sphere(Th + Vector((-0.004, 0, 0.010)), 0.058, 22, 14), b, "graphite")
    half = [(0.068, 0.972), (0.066, 0.925), (0.056, 0.885), (0.034, 0.842), (0.022, 0.780)]
    for g, zone in ((0.0060, "white"),):
        shell_ = org(WZ(), PV, n=24, p=3.0, grow=g)
        shell_ = keep(shell_, prism(WY(), half + [(-x, z) for x, z in reversed(half)], -0.4, 0.4))
        # Seams: round the crotch, and one across the back.
        shell_ = cut(shell_, wbox(0.0, 0.0, 0.846, 0.2, 0.2, 0.0011))
        shell_ = cut(shell_, wbox(0.0, -0.1, 0.915, 0.2, 0.08, 0.0011))
        k.add(shell_.bevel(0.0022, 2, 38.0), b, zone, mirror=False)
    # Raised plates on it, front and back.
    vol = org(WZ(), PV, n=24, p=3.0, grow=0.0098)
    for poly, f0, f1 in (([(0.050, 0.962), (0.047, 0.925), (0.020, 0.868), (-0.020, 0.868), (-0.047, 0.925),
                           (-0.050, 0.962)], 0.03, 0.4),
                         ([(0.046, 0.963), (0.045, 0.924), (-0.045, 0.924), (-0.046, 0.963)], -0.4, -0.02)):
        k.add(keep(vol, prism(WY(), poly, -f1, -f0)).bevel(0.0018, 1, 38.0), b, "white", mirror=False)
    # Rams between the hips and the waist, in front.
    for s_ in (1, -1):
        piston(k, fwd(s_ * 0.076, 0.070, 0.925), fwd(s_ * 0.064, 0.080, 1.0), 0.0075, b, mirror=False)


# ------------------------------------------------------------------------------------------------ arms
def arms(k):
    """Bone frames on the T-pose arm: axis 0 along it, axis 1 front, axis 2 up (the outside when it hangs)."""
    b = "upperarm_l"
    U = k.bone_frame(b)
    Lu = k.length(b)
    k.add(sphere(k.head(b), 0.04, 18, 12), "clavicle_l", "graphite")
    # The square shoulder cap: on the clavicle, so it stays level and high however the arm hangs.
    c0 = k.head(b)
    W = WZ((c0.x + 0.008, c0.y, c0.z))
    CP = [(0.014, 0.064, 0.066, 0.015, 0.0, 0.004), (0.056, 0.073, 0.073, 0.017, 0.0, 0.004),
          (0.088, 0.066, 0.064, 0.016, -0.002, 0.004), (0.100, 0.052, 0.050, 0.013, -0.005, 0.004)]
    cap = cut(plate(W, CP, bevel=0.004), plate(W, [(-0.05, *CP[0][1:]), CP[1], (0.080, *CP[2][1:]), (0.091, *CP[3][1:])],
                                               bevel=0.0, grow=-0.007))
    # Its lower edge rises toward the front and the back, so the arm can swing.
    for sg in (1, -1):
        cap = cut(cap, prism(Frame(W.p(), X, FRONT_, Z), [(sg * 0.030, -0.01), (sg * 0.2, -0.01), (sg * 0.2, 0.050),
                                                         (sg * 0.060, 0.044)], -0.2, 0.2))
    for sg in (1, -1):  # a slot in the front and the back edge
        cap = cut(cap, box(W, (0.066, 0.014, 0.004 + sg * 0.071), (0.0035, 0.018, 0.004)))
    k.add(cap, "clavicle_l", "white")
    top = plate(W, CP, bevel=0.004, grow=0.0032)
    k.add(keep(top, prism(W, oct_(-0.040, 0.034, -0.032, 0.040, 0.012), 0.08, 0.2)).bevel(0.0016, 1, 40.0), "clavicle_l",
          "white")
    for u, v in ((-0.028, -0.022), (0.022, -0.022), (-0.028, 0.030), (0.022, 0.030)):
        k.add(R.bolt(W.p(0.1022, u, v), Z, r=0.0034, h=0.0014, n=6), "clavicle_l", "gunmetal", lod1=False)
    k.add(box(W, (0.052, 0.0725, -0.018), (0.0045, 0.0016, 0.016), bevel=0.0007), "clavicle_l", "orange", lod1=False)
    # The shoulder block.
    block = plate(U, [(-0.052, 0.036, 0.030, 0.016, 0.0, 0.006), (-0.030, 0.058, 0.050, 0.022, 0.0, 0.012),
                      (0.030, 0.067, 0.058, 0.026, 0.0, 0.016), (0.072, 0.064, 0.055, 0.025, 0.0, 0.014),
                      (0.100, 0.055, 0.047, 0.020, 0.0, 0.012)], bevel=0.005, rake=(0.0, 0.3))
    block = cut(block, box(U, (0.03, -0.03, 0.06), (0.2, 0.0011, 0.03)))
    BL = [(-0.052, 0.036, 0.030, 0.016, 0.0, 0.006), (-0.030, 0.058, 0.050, 0.022, 0.0, 0.012),
          (0.030, 0.067, 0.058, 0.026, 0.0, 0.016), (0.072, 0.064, 0.055, 0.025, 0.0, 0.014),
          (0.100, 0.055, 0.047, 0.020, 0.0, 0.012)]
    pk = dict(rake=(0.0, 0.3))
    # A pocket on the front and one on the back of the block, slats inside.
    for sg in (1, -1):
        block = recess(block, U, BL, [(q * 1.0, c) for q, c in oct_(0.000, 0.030, 0.030, 0.066, 0.005)], 1, 0.006, sg, **pk)
        for i in range(3):
            k.add(box(U, (0.038 + i * 0.010, sg * 0.0585, 0.015), (0.0026, 0.004, 0.012), bevel=0.0008), b, "gunmetal",
                  lod1=False)
    k.add(block, b, "white")
    k.add(over(U, BL, [(-0.026, -0.040), (0.056, -0.052), (0.078, -0.036), (0.078, -0.036), (0.078, -0.006),
                       (0.056, -0.006), (0.046, 0.008), (-0.002, 0.008), (-0.026, -0.010)][:3] +
               [(0.078, -0.006), (0.056, -0.006), (0.046, 0.008), (-0.002, 0.008), (-0.026, -0.010)], 2, 0.004, **pk), b,
          "white")
    k.add(cyl(Frame(U.p(0.022, -0.014, 0.0), U.a[2], U.a[0], U.a[1]), 0.05, 0.0785, 0.0115, 20), b, "dot")
    k.add(box(U, (0.0, -0.064, 0.024), (0.012, 0.003, 0.008), bevel=0.001), b, "graphite", lod1=False)
    # The upper arm.
    k.add(cyl(U, 0.02, Lu, 0.029, 16), b, "graphite")
    k.add(plate(U, [(0.07, 0.046, 0.042, 0.014, 0.0, 0.002), (0.13, 0.046, 0.041, 0.014, 0.0, 0.002),
                    (Lu - 0.036, 0.037, 0.034, 0.014, 0.002, 0.002)], bevel=0.0045, rake=(0.0, 0.3)), b, "white")
    for sg in (1, -1):
        k.add(over(U, [(0.07, 0.046, 0.042, 0.014, 0.0, 0.002), (0.13, 0.046, 0.041, 0.014, 0.0, 0.002),
                       (Lu - 0.036, 0.037, 0.034, 0.014, 0.002, 0.002)],
                   oct_(-0.018, 0.022, 0.118, Lu - 0.062, 0.007), 1, 0.0028, sg, rake=(0.0, 0.3)), b, "white", lod1=sg > 0)
    piston(k, U.p(0.10, -0.012, -0.046), U.p(Lu - 0.010, -0.010, -0.034), 0.0068, b)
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
    k.add(cyl(Eb, 0.044, 0.0465, 0.0075, 6), lb, "steel", lod1=False)
    k.add(tube(Eb, -0.047, -0.034, 0.034, 0.022, 24), lb, "taupe", lod1=False)
    # The forearm: a long plate, broad below the elbow.
    fore = plate(L, [(0.006, 0.038, 0.036, 0.012, -0.004, 0.0), (0.045, 0.050, 0.046, 0.021, -0.004, 0.002),
                     (0.09, 0.049, 0.044, 0.021, -0.002, 0.002), (Ll - 0.08, 0.036, 0.033, 0.015, 0.0, 0.001),
                     (Ll - 0.030, 0.030, 0.029, 0.012, 0.0, 0.0)], bevel=0.005, rake=(0.0, -0.25))
    fore = cut(fore, cyl(Eb, -0.1, 0.1, 0.039, 24))
    fore = cut(fore, box(L, (0.12, 0.012, 0.055), (0.15, 0.001, 0.0165)))
    FO = [(0.006, 0.038, 0.036, 0.012, -0.004, 0.0), (0.045, 0.050, 0.046, 0.021, -0.004, 0.002),
          (0.09, 0.049, 0.044, 0.021, -0.002, 0.002), (Ll - 0.08, 0.036, 0.033, 0.015, 0.0, 0.001),
          (Ll - 0.030, 0.030, 0.029, 0.012, 0.0, 0.0)]
    fk = dict(rake=(0.0, -0.25))
    fore = recess(fore, L, FO, oct_(-0.011, 0.011, 0.128, Ll - 0.070, 0.004), 1, 0.005, -1, **fk)
    k.add(fore, lb, "white")
    for i in range(4):
        c = 0.136 + i * (Ll - 0.214) / 3
        k.add(box(L, (c, -0.0405 + 0.0035 * i / 3 * 2, 0.0), (0.0022, 0.004, 0.0085), bevel=0.0007), lb, "gunmetal", lod1=False)
    # The outer guard, with its own cut-out, and a cable clipped along the underside.
    k.add(cut(over(L, FO, [(0.052, -0.030), (0.120, -0.026), (Ll - 0.075, -0.018), (Ll - 0.060, -0.004),
                           (0.150, 0.004), (0.140, 0.004), (0.052, 0.004)], 2, 0.004, **fk),
              box(L, (0.098, -0.012, 0.05), (0.018, 0.0035, 0.02))), lb, "white")
    k.add(over(L, FO, oct_(-0.018, 0.018, 0.055, Ll - 0.085, 0.008), 1, 0.003, 1, **fk), lb, "white")
    for sx in (1, -1):
        pts = [L.p(0.030, 0.010, -0.040), L.p(0.08, 0.012, -0.0475), L.p(0.15, 0.010, -0.040), L.p(Ll - 0.03, 0.008, -0.026)]
        cable(k, [(q.x * sx, q.y, q.z) for q in pts], 0.0042, lb if sx > 0 else "lowerarm_r", "graphite")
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
    rows = [(0.000, 0.052, 0.040, 0.016, 0.004, 0.010), (0.036, 0.070, 0.054, 0.024, 0.004, 0.010), (0.10, 0.079, 0.066, 0.032, 0.006, 0.008),
            (0.20, 0.075, 0.063, 0.031, 0.006, 0.006), (0.29, 0.061, 0.054, 0.025, 0.006, 0.004),
            (0.345, 0.050, 0.046, 0.016, 0.008, 0.003)]
    sh = plate(T, rows, bevel=0.005, slant=(-0.95, 0.12))
    # The notch at the back over the knee.
    sh = cut(sh, prism(Frame(T.p(), T.a[2], T.a[0], T.a[1]),
                       [(0.292, -0.2), (0.292, -0.03), (0.318, 0.0), (0.5, 0.012), (0.5, -0.2)], -0.036, 0.034))
    # Seams: a line down the outside behind the orange mark, one round above the knee.
    sh = cut(sh, box(T, (0.29, -0.028, 0.08), (0.22, 0.0011, 0.03)))
    sh = cut(sh, box(T, (0.2, -0.09, -0.02), (0.13, 0.03, 0.0011)))
    tk = dict(slant=(-0.95, 0.12))
    # A long pocket behind the seam with slats, a raised plate down the front, one low on the outside.
    sh = recess(sh, T, rows, oct_(0.122, 0.196, -0.041, -0.016, 0.005), 2, 0.006, **tk)
    k.add(sh, b, "white")
    for i in range(5):
        c = 0.133 + i * 0.0132
        k.add(box(T, (c, -0.0285, 0.0695 - 0.05 * (c - 0.1)), (0.0032, 0.0105, 0.003), bevel=0.0008), b, "gunmetal",
              lod1=False)
    k.add(over(T, rows, [(-0.026, 0.110), (0.026, 0.110), (0.030, 0.200), (0.020, 0.300), (0.012, 0.322), (-0.018, 0.322),
                         (-0.024, 0.300), (-0.030, 0.200)], 1, 0.0042, **tk), b, "white")
    k.add(over(T, rows, [(0.262, -0.020), (0.280, -0.022), (0.322, 0.004), (0.322, 0.034), (0.292, 0.036),
                         (0.268, 0.010)], 2, 0.0034, **tk), b, "white", lod1=False)
    k.add(over(T, rows, oct_(-0.026, 0.026, 0.120, 0.262, 0.010), 1, 0.0034, -1, **tk), b, "white")
    # The grey panel high on the outside, toward the front.
    k.add(plate(Frame(T.p(0.0, 0.034, 0.0), T.a[2], T.a[0], T.a[1]),
                [(0.05, 0.036, 0.026, 0.012, 0.03, 0.0), (0.0745, 0.034, 0.024, 0.012, 0.034, 0.0)], bevel=0.002), b,
          "gunmetal")
    k.add(box(T, (0.034, 0.034, 0.0745), (0.017, 0.006, 0.0022), bevel=0.001), b, "graphite", lod1=False)
    for c0, c1 in ((0.24, -0.069), (0.27, -0.062)):
        pin(k, T.p(c0, c1, 0.012), -T.a[1], b)
    # The grey panel high on the inside of the thigh (seen between the legs in the picture).
    k.add(over(T, rows, [(0.070, -0.052), (0.070, 0.006), (0.150, 0.004), (0.176, -0.012), (0.176, -0.036),
                         (0.150, -0.050)], 2, 0.0026, -1, **tk), b, "gunmetal")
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
    k.add(tube(K, 0.060, 0.0672, 0.0355, 0.0325, 28), cb_, "graphite", lod1=False)
    for i in range(6):
        t = math.radians(30 + 60 * i)
        k.add(R.bolt(K.p(0.0655, 0.0425 * math.cos(t), 0.0425 * math.sin(t)), X, r=0.0034, h=0.0016, n=6), cb_, "gunmetal",
              lod1=False)
    k.add(cyl(K, 0.068, 0.0700, 0.0085, 6), cb_, "steel", lod1=False)
    # The calf: a faceted plate, broad at the top, notched for the knee and arched up at the back.
    rows = [(0.030, 0.044, 0.042, 0.014, -0.006, 0.0), (0.095, 0.066, 0.057, 0.028, -0.014, 0.0),
            (0.150, 0.059, 0.051, 0.025, -0.009, 0.0), (0.255, 0.036, 0.037, 0.014, 0.004, 0.0)]
    ca = plate(C, rows, bevel=0.005)
    ca = cut(ca, cyl(Frame(Kh, C.a[2], C.a[0], C.a[1]), -0.2, 0.2, 0.058, 28))
    S = Frame(C.p(), C.a[2], C.a[0], C.a[1])
    ca = cut(ca, prism(S, [(0.0, -0.2), (0.068, -0.2), (0.068, -0.03), (0.0, 0.0)], -0.03, 0.03))
    ca = cut(ca, prism(S, [(0.3, -0.2), (0.188, -0.2), (0.196, -0.024), (0.232, 0.004), (0.3, 0.012)], -0.2, 0.2))
    ca = cut(ca, prism(S, [(0.096, -0.2), (0.096, -0.045), (0.0982, -0.045), (0.0982, -0.2)], -0.2, 0.2))
    # A pocket with a slot light's housing on the outside, a raised shin plate, a raised outer plate.
    ca = recess(ca, C, rows, oct_(0.118, 0.160, -0.002, 0.012, 0.004), 2, 0.005)
    k.add(ca, cb_, "white")
    k.add(box(C, (0.139, 0.005, 0.0475), (0.015, 0.0030, 0.003), bevel=0.001), cb_, "steel", lod1=False)
    k.add(over(C, rows, [(-0.022, 0.080), (0.022, 0.080), (0.028, 0.120), (0.018, 0.215), (0.0, 0.240), (-0.018, 0.215),
                         (-0.028, 0.120)], 1, 0.0045), cb_, "white")
    k.add(over(C, rows, [(0.088, -0.056), (0.108, -0.050), (0.186, -0.030), (0.186, -0.014), (0.150, -0.010),
                         (0.088, -0.020)], 2, 0.0036), cb_, "white")
    k.add(plate(C, [(0.04, 0.036, 0.034, 0.012, -0.004, 0.0), (0.2, 0.034, 0.032, 0.012, -0.004, 0.0)], bevel=0.0), cb_,
          "graphite")
    pin(k, C.p(0.075, -0.066, 0.0), -C.a[1], cb_)
    # The grey strut below it and the thin ivory shin in front.
    k.add(plate(C, [(0.16, 0.030, 0.029, 0.010, -0.010, 0.0), (0.34, 0.025, 0.026, 0.009, -0.012, 0.0)], bevel=0.004),
          cb_, "gunmetal")
    k.add(box(C, (0.27, -0.0395, 0.0), (0.075, 0.0012, 0.004)), cb_, "graphite", lod1=False)
    k.add(plate(C, [(0.20, 0.014, 0.034, 0.008, 0.026, 0.0), (0.345, 0.012, 0.028, 0.007, 0.016, 0.0)], bevel=0.005), cb_,
          "white")
    # The ankle's rams either side of the heel cord, a hose down the inside.
    piston(k, C.p(0.225, -0.050, 0.012), C.p(0.392, -0.048, 0.010), 0.0075, cb_)
    piston(k, C.p(0.225, -0.050, -0.012), C.p(0.392, -0.048, -0.010), 0.0075, cb_)
    for sx in (1, -1):
        pts = [C.p(0.12, -0.01, -0.050), C.p(0.20, -0.006, -0.042), C.p(0.29, -0.012, -0.034), C.p(0.375, -0.008, -0.022)]
        cable(k, [(q.x * sx, q.y, q.z) for q in pts], 0.0048, cb_ if sx > 0 else "calf_r", "graphite")
    # The ankle.
    k.add(cyl(C, 0.32, 0.41, 0.021, 16), cb_, "graphite")
    k.add(tube(C, 0.348, 0.358, 0.027, 0.018, 18), cb_, "gunmetal", lod1=False)


def fit_legs(k):
    """The leg plates are drawn on Rain's lengths; this carries them over to the higher knee. Near the joints they
    only move, in between they are drawn together (thigh) or out (calf)."""
    up = S_.KNEE_UP

    def thigh(c):
        return c if c < 0.03 else c - up if c > 0.30 else 0.03 + (c - 0.03) * (0.27 - up) / 0.27

    def calf(c):
        return c if c < 0.06 else 0.06 + (c - 0.06) * (0.349 + up) / 0.349

    for i, (verts, faces, crest, bone, *rest) in enumerate(k.parts):
        fn = {"thigh": thigh, "calf": calf}.get(bone[:-2])
        if fn:
            o, tail = k.rest[bone]
            a = (tail - o).normalized()
            moved = []
            for v in verts:
                c = (Vector(v) - o).dot(a)
                moved.append(tuple(Vector(v) + a * (fn(c) - c)))
            k.parts[i] = (moved, faces, crest, bone, *rest)


# ------------------------------------------------------------------------------------------------ boots
def upper(cx, rows, g=0.0):
    """A boot shell in hard facets through rows (front, half width, height), `g` metres bigger all round."""
    secs = []
    for i, (f, w, h) in enumerate(rows):
        f += -g if i == 0 else g if i == len(rows) - 1 else 0.0
        b, W, H_ = 0.030, w + g, h + g
        half = [(W, b), (W * 1.02, b + 0.36 * (H_ - b)), (W * 0.84, b + 0.76 * (H_ - b)), (W * 0.48, H_)]
        secs.append((f, half + [(-x, z) for x, z in reversed(half)]))
    return loft(WY((cx, 0.0, 0.0)), secs).bevel(0.0028, 2, 14.0)


HEEL_ROWS = [(-0.084, 0.020, 0.098), (-0.070, 0.032, 0.136), (-0.040, 0.038, 0.153), (0.010, 0.040, 0.156),
             (0.036, 0.041, 0.142), (0.070, 0.042, 0.112), (0.110, 0.045, 0.084)]
TOE_ROWS = [(0.110, 0.045, 0.084), (0.142, 0.043, 0.069), (0.168, 0.035, 0.054), (0.186, 0.021, 0.042)]


def plan(cx, f0, f1, grow=0.0):
    """The sole's outline between two front coordinates, as (x, front) points."""
    w = [(-0.092, 0.018), (-0.082, 0.032), (-0.060, 0.039), (-0.015, 0.038), (0.030, 0.038), (0.085, 0.045),
         (0.125, 0.047), (0.158, 0.039), (0.180, 0.026), (0.194, 0.012)]

    def half(f):
        for a, b in zip(w, w[1:]):
            if a[0] <= f <= b[0]:
                return a[1] + (b[1] - a[1]) * (f - a[0]) / (b[0] - a[0]) + grow
        return w[0][1] + grow if f < w[0][0] else w[-1][1] + grow

    fs = sorted({f0, f1} | {f for f, _ in w if f0 < f < f1})
    return [(cx + half(f), f) for f in fs] + [(cx - half(f), f) for f in reversed(fs)]


def boots(k):
    fb, bb = "foot_l", "ball_l"
    cx = k.head(fb).x
    X_ = WX()

    def band(poly, x=0.1):
        return prism(X_, poly, cx - x, cx + x)

    # The upper with its ankle opening, a dark sock inside.
    k.add(cut(upper(cx, HEEL_ROWS), sphere(fwd(cx, 0.0, 0.166), 0.037, 20, 12, scale=(0.9, 1.1, 1.0))), fb, "white")
    k.add(cyl(Frame(fwd(cx, 0.0, 0.10), Z, X, FRONT_), 0.0, 0.062, 0.029, 18, bevel=0.004), fb, "graphite")
    k.add(upper(cx, TOE_ROWS), bb, "white")
    # A grey heel counter, cut on the slant, with a pull tab.
    k.add(keep(upper(cx, HEEL_ROWS, 0.0032), band([(-0.2, 0.02), (-0.004, 0.02), (-0.026, 0.056), (-0.040, 0.088),
                                                   (-0.062, 0.100), (-0.2, 0.106)])), fb, "gunmetal")
    k.add(keep(upper(cx, HEEL_ROWS, 0.0042), band([(-0.2, 0.116), (-0.060, 0.116), (-0.054, 0.142), (-0.2, 0.142)],
                                                  0.010)), fb, "orange", lod1=False)
    # Armour over the instep and the outside, a dark strap between them.
    k.add(keep(upper(cx, HEEL_ROWS, 0.0038), band([(0.052, 0.02), (0.078, 0.02), (0.060, 0.2), (0.036, 0.2)])), fb,
          "graphite")
    k.add(keep(upper(cx, HEEL_ROWS, 0.0058), band([(0.058, 0.040), (0.072, 0.040), (0.056, 0.2), (0.042, 0.2)], 0.1))
          .bevel(0.001, 1, 40.0), fb, "white")
    k.add(keep(upper(cx, HEEL_ROWS, 0.0036), band([(0.006, 0.034), (0.040, 0.034), (0.030, 0.090), (0.014, 0.112),
                                                   (-0.016, 0.112), (-0.020, 0.080)])).bevel(0.0014, 1, 40.0), fb,
          "white")
    for f in (0.084, 0.095):
        k.add(keep(upper(cx, HEEL_ROWS, 0.0034), band([(f, 0.06), (f + 0.006, 0.06), (f + 0.001, 0.2),
                                                       (f - 0.005, 0.2)], 0.026)), fb, "graphite", lod1=False)
    # A pointed toe guard.
    k.add(keep(upper(cx, TOE_ROWS, 0.0036), prism(WZ(), [(cx - 0.1, 0.146), (cx, 0.128), (cx + 0.1, 0.146),
                                                         (cx + 0.1, 0.3), (cx - 0.1, 0.3)], 0.0, 0.2))
          .bevel(0.0014, 1, 40.0), bb, "white")
    # The sole: a thin orange band over a dark tread, clear of the ground at the toe, the arch and the heel's back.
    Zf = WZ()
    k.add(prism(Zf, plan(cx, -0.092, 0.110, 0.0055), 0.020, 0.0325, bevel=0.0025), fb, "orange")
    k.add(prism(Zf, plan(cx, 0.110, 0.194, 0.0055), 0.020, 0.0325, bevel=0.0025), bb, "orange")
    air = band([(-0.2, -0.05), (-0.066, -0.05), (-0.066, 0.0), (-0.095, 0.014), (-0.2, 0.014)])
    spring = band([(0.140, -0.05), (0.3, -0.05), (0.3, 0.030), (0.196, 0.013), (0.170, 0.005), (0.140, 0.0)])
    k.add(cut(prism(Zf, plan(cx, -0.090, -0.012, 0.003), 0.0, 0.0215, bevel=0.002), air), fb, "tread")
    k.add(prism(Zf, plan(cx, -0.014, 0.060, -0.007), 0.012, 0.0225), fb, "tread", lod1=False)
    for f0, f1, bone in ((0.054, 0.079, fb), (0.084, 0.1085, fb), (0.112, 0.135, bb), (0.140, 0.162, bb),
                         (0.167, 0.192, bb)):
        t = prism(Zf, plan(cx, f0, f1, 0.003), 0.0, 0.0215, bevel=0.002)
        k.add(cut(t, spring) if f1 > 0.14 else t, bone, "tread")
