"""Builds HULLFALL's wreck, the pieces of the hauler *Long Patience* as they lie (design/maps/colony_wreck/SHIP.md,
DIRECTION_LOG 76-77), in Blender and exports them as one glTF binary that the map's art crate loads
(`wreck_glb.rs`).

    python3 build_wreck.py [--out <wreck.glb>] [--render <dir>] [--only tail,bow]     (with the `bpy` wheel)
    blender -b --factory-startup -P build_wreck.py -- [the same arguments]

What is made here and what stays in code:
  * the ship's cross-sections are read from `../src/ship.rs` (`RINGS`): the Rust tests there keep the skin wrapped
    round the insides that are built, so the shape is defined once;
  * every piece is modelled in its own frame (x from its aft end, y to starboard, z up from the tank top, metres),
    one object per piece, named as `wreck_glb.rs` expects; where each lies on the map is code (`ship::piece_frames`);
  * a face's material is a paint of the art kit by name (`Paint::HullBlue` is "HullBlue"): the game draws the faces
    flat in that paint, with its own cel shading and ink. Normals, UVs and textures are not used.

What Blender is used for: the hull is a thick shell (a skin and an inner lining), so a torn end, a hatch or a breach
is a real boolean cut through plate with an edge; the ragged cutters are noise-displaced solids; the decks, frames,
webs and stringers inside are cut by a second, shallower cutter so they stand on bare beyond the skin.

The build is deterministic (no random module: every choice is a hash of its place), so a rebuild of an unchanged
script gives the same file.
"""
import bpy
import bmesh
import json
import math
import os
import re
import sys
from mathutils import Vector, Matrix, noise

HERE = os.path.dirname(os.path.abspath(__file__))
GAME = os.path.normpath(os.path.join(HERE, "..", "..", "..", "..", ".."))

# ---------------------------------------------------------------------------------------------------------------
# paints: the kit's names and their sRGB (for the look renders only; the game has its own palette)
PAINTS = {
    "CabWhite": (236, 234, 226),
    "HullBlue": (46, 70, 120),
    "HullSeam": (126, 132, 146),
    "HullSoot": (180, 172, 162),
    "HullScorch": (112, 92, 84),
    "HullRust": (150, 74, 54),
    "Steel": (150, 158, 170),
    "SteelDark": (68, 72, 84),
    "Funnel": (238, 152, 52),
    "Deck": (112, 118, 132),
    "Glass": (52, 82, 118),
    "Soot": (91, 96, 112),
    "CraneYellow": (250, 192, 44),
}
PAINT_NAMES = list(PAINTS)
MAT = {n: i for i, n in enumerate(PAINT_NAMES)}


def materials():
    out = []
    for n in PAINT_NAMES:
        m = bpy.data.materials.get(n) or bpy.data.materials.new(n)
        c = [(v / 255.0) ** 2.2 for v in PAINTS[n]] + [1.0]
        m.diffuse_color = c
        m.use_nodes = True
        bsdf = next((x for x in m.node_tree.nodes if x.type == "BSDF_PRINCIPLED"), None)
        if bsdf:
            bsdf.inputs["Base Color"].default_value = c
            bsdf.inputs["Roughness"].default_value = 0.9
        out.append(m)
    return out


# ---------------------------------------------------------------------------------------------------------------
# hashes and noise
def rnd(a, b=0.0, c=0.0):
    """A hash in 0..1 of three numbers (the same for the same numbers)."""
    return noise.cell(Vector((a * 1.0 + 0.5, b * 1.0 + 0.5, c * 1.0 + 0.5))) * 0.5 + 0.5


def smooth(a, b=0.0, c=0.0):
    """Smooth noise, about -1..1."""
    return noise.noise(Vector((a, b, c))) * 1.6


def clamp(v, lo=0.0, hi=1.0):
    return max(lo, min(hi, v))


# ---------------------------------------------------------------------------------------------------------------
# the ship's sections, from ship.rs
class Ring:
    __slots__ = ("x", "kh", "zk", "bc", "zc", "bs", "zs", "th", "zt")

    def __init__(self, *v):
        for k, val in zip(self.__slots__, v):
            setattr(self, k, val)

    def side(self, k):
        return (self.bc + (self.bs - self.bc) * k, self.zc + (self.zs - self.zc) * k)

    def side_at(self, z):
        return self.side(clamp((z - self.zc) / max(self.zs - self.zc, 0.1)))[0]

    def mid(self):
        return (self.zk + self.zt) * 0.5

    def half_at(self, z):
        """The half beam of the section at height z (keel to top)."""
        if z < self.zc:
            return self.kh + (self.bc - self.kh) * clamp((z - self.zk) / max(self.zc - self.zk, 0.1))
        if z <= self.zs:
            return self.side_at(z)
        return self.bs + (self.th - self.bs) * clamp((z - self.zs) / max(self.zt - self.zs, 0.1))


def read_rings():
    src = open(os.path.join(HERE, "..", "..", "sim", "src", "rings.rs"), encoding="utf-8").read()
    body = src[src.index("pub const RINGS") :]
    body = body[: body.index("];")]
    rings = [Ring(*[float(v) for v in m.group(1).split(",")]) for m in re.finditer(r"ring\(([^)]*)\)", body)]
    assert len(rings) >= 20, "RINGS not found in rings.rs"
    return rings


RINGS = read_rings()
# what the collision leaves open in the skin (the sim's `skin.rs` writes it): the breach tunnels through the wing
# spaces, the bay torn out of Hold Aft's shoulder, the engine bells as they are swung
OPENINGS = json.load(open(os.path.join(HERE, "skin_openings.json"), encoding="utf-8"))
FOREBODY_END = 462.0  # ship.rs FOREBODY.1: the prow's rings run straight between each other


def ring_at(x):
    r = RINGS
    if x <= r[0].x:
        return Ring(x, *[getattr(r[0], k) for k in Ring.__slots__[1:]])
    for a, b in zip(r, r[1:]):
        if x <= b.x:
            k = (x - a.x) / max(b.x - a.x, 1e-4)
            if a.x < FOREBODY_END:
                k = k * k * (3.0 - 2.0 * k)
            return Ring(x, *[getattr(a, s) + (getattr(b, s) - getattr(a, s)) * k for s in Ring.__slots__[1:]])
    return Ring(x, *[getattr(r[-1], k) for k in Ring.__slots__[1:]])


BILGE, SHOULDER = 0.6, 0.55
# the girth: the keel's middle (0), the keel's edge (2), the bilge to the chine (7), the side with the band between
# 9 and 10, the shoulder (11), its curve to the top's edge (16), the top's middle (19), and the same down to port
NG = 38
SIDE_K = (0.0, 0.3, 0.6, 0.76, 1.0)
# this girth against ship.rs's 24 points (for the dents and scrapes, which SHIP.md gives in those)
J_OF = (0, 2, 7, 11, 16, 19, 22, 27, 31, 36, 38)
G_OF = (-1, 0, 4, 6, 10, 11, 12, 16, 18, 22, 23)


def g_of(j):
    j = j % NG
    for (j0, j1), (g0, g1) in zip(zip(J_OF, J_OF[1:]), zip(G_OF, G_OF[1:])):
        if j <= j1:
            return g0 + (g1 - g0) * (j - j0) / (j1 - j0)
    return 23.0


def outline(r):
    """The section's NG points (y, z), from the keel's middle up the starboard side, over the top and down to port."""
    k, c, s, t = (r.kh, r.zk), (r.bc, r.zc), (r.bs, r.zs), (r.th, r.zt)

    def arc(a, b, corner, rounded, u):
        m = ((a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5)
        ctrl = (m[0] + (corner[0] - m[0]) * rounded, m[1] + (corner[1] - m[1]) * rounded)
        w0, w1, w2 = (1 - u) * (1 - u), 2 * u * (1 - u), u * u
        return (a[0] * w0 + ctrl[0] * w1 + b[0] * w2, a[1] * w0 + ctrl[1] * w1 + b[1] * w2)

    half = [(0.0, r.zk), (r.kh * 0.5, r.zk)]
    half += [arc(k, c, (c[0], k[1]), BILGE, u / 5.0) for u in range(5)]
    half += [r.side(q) for q in SIDE_K[:-1]]
    half += [arc(s, t, (s[0], t[1]), SHOULDER, u / 5.0) for u in range(5)]
    half += [t, (r.th * 2.0 / 3.0, r.zt), (r.th / 3.0, r.zt), (0.0, r.zt)]
    assert len(half) == 20
    return half + [(-y, z) for (y, z) in reversed(half[1:19])]


# ---------------------------------------------------------------------------------------------------------------
# a mesh under construction
class Mb:
    def __init__(self):
        self.bm = bmesh.new()

    def v(self, p):
        return self.bm.verts.new(p)

    def f(self, verts, paint, out=None):
        """A face through `verts`; `out` (a direction) says which way it faces."""
        if out is not None:
            n = Vector((0, 0, 0))
            co = [x.co for x in verts]
            for i in range(len(co)):
                n += co[i].cross(co[(i + 1) % len(co)])
            if n.dot(out) < 0:
                verts = list(reversed(verts))
        try:
            face = self.bm.faces.new(verts)
        except ValueError:
            return None
        face.material_index = MAT[paint]
        return face

    def poly(self, pts, paint, out):
        return self.f([self.v(p) for p in pts], paint, out)

    def hexa(self, c, paint, paints=None):
        """A solid through 8 corners: c[0..3] one face in order, c[4..7] the opposite one in the same order."""
        vs = [self.v(p) for p in c]
        mid = sum((Vector(p) for p in c), Vector()) / 8.0
        for i, q in enumerate(((0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7))):
            fc = sum((Vector(c[k]) for k in q), Vector()) / 4.0
            self.f([vs[k] for k in q], paints[i] if paints else paint, fc - mid)

    def loft(self, sections, paints):
        """A solid swept through `sections` (each the same number of corners, in the same order round), closed at
        both ends: one closed surface, with no inner walls. `paints`: one per side round the section, then the
        two ends' (or one name for all)."""
        n = len(sections[0])
        if isinstance(paints, str):
            paints = [paints] * (n + 1)
        rows = [[self.v(p) for p in sec] for sec in sections]
        mids = [sum((Vector(p) for p in sec), Vector()) / n for sec in sections]
        for k in range(len(rows) - 1):
            mid = (mids[k] + mids[k + 1]) * 0.5
            for i in range(n):
                j = (i + 1) % n
                q = [rows[k][i], rows[k][j], rows[k + 1][j], rows[k + 1][i]]
                self.f(q, paints[i], (q[0].co + q[1].co + q[2].co + q[3].co) / 4.0 - mid)
        self.f(rows[0], paints[n], mids[0] - mids[1])
        self.f(rows[-1], paints[n], mids[-1] - mids[-2])

    def box(self, a, b, paint):
        (x0, y0, z0), (x1, y1, z1) = [min(p, q) for p, q in zip(a, b)], [max(p, q) for p, q in zip(a, b)]
        self.hexa(
            [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0), (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)],
            paint,
        )

    def bar(self, a, b, w, paint, up=None):
        """A square bar `w` wide from a to b."""
        a, b = Vector(a), Vector(b)
        d = b - a
        if d.length < 1e-4:
            return
        d.normalize()
        ref = Vector(up) if up is not None else (Vector((0, 0, 1)) if abs(d.z) < 0.9 else Vector((1, 0, 0)))
        s = d.cross(ref).normalized() * (w * 0.5)
        t = d.cross(s).normalized() * (w * 0.5)
        self.hexa([a - s - t, a + s - t, a + s + t, a - s + t, b - s - t, b + s - t, b + s + t, b - s + t], paint)

    def rod(self, pts, w, paint):
        for a, b in zip(pts, pts[1:]):
            self.bar(a, b, w, paint)

    def plate(self, pts, thick, paint, back=None, edge=None):
        """A flat plate through the corners `pts` (in order), `thick` thick about them."""
        pts = [Vector(p) for p in pts]
        n = Vector((0, 0, 0))
        for i in range(len(pts)):
            n += pts[i].cross(pts[(i + 1) % len(pts)])
        n.normalize()
        top = [self.v(p + n * thick * 0.5) for p in pts]
        bot = [self.v(p - n * thick * 0.5) for p in pts]
        self.f(top, paint, n)
        self.f(bot, back or paint, -n)
        c = sum(pts, Vector()) / len(pts)
        for i in range(len(pts)):
            j = (i + 1) % len(pts)
            self.f([top[i], top[j], bot[j], bot[i]], edge or paint, (pts[i] + pts[j]) * 0.5 - c)

    def lathe(self, c0, axis, profile, sides, paint, inner=None, thick=0.25, squash=None):
        """A turned shell round `axis` from c0: `profile` is (distance along the axis, radius) pairs; the inside is
        `thick` in and painted `inner`. `squash(p, along, angle)` may move a point."""
        c0, axis = Vector(c0), Vector(axis).normalized()
        a = axis.cross(Vector((0, 0, 1)))
        a = Vector((1, 0, 0)) if a.length < 1e-3 else a.normalized()
        b = axis.cross(a)

        def at(d, r, i):
            th = math.tau * i / sides
            p = c0 + axis * d + (a * math.cos(th) + b * math.sin(th)) * r
            return squash(p, d, th) if squash else p

        outer = [[self.v(at(d, r, i)) for i in range(sides)] for d, r in profile]
        lining = [[self.v(at(d, max(r - thick, 0.05), i)) for i in range(sides)] for d, r in profile]
        for k in range(len(profile) - 1):
            for i in range(sides):
                j = (i + 1) % sides
                q = [outer[k][i], outer[k][j], outer[k + 1][j], outer[k + 1][i]]
                mid = c0 + axis * (profile[k][0] + profile[k + 1][0]) * 0.5
                o = (q[0].co + q[2].co) * 0.5 - mid
                o -= axis * o.dot(axis)
                self.f(q, paint, o)
                self.f([lining[k][i], lining[k][j], lining[k + 1][j], lining[k + 1][i]], inner or paint, -o)
        for k, sign in ((0, -1.0), (len(profile) - 1, 1.0)):
            for i in range(sides):
                j = (i + 1) % sides
                self.f([outer[k][i], outer[k][j], lining[k][j], lining[k][i]], paint, axis * sign)

    def finish(self, name, weld=False):
        if weld:
            bmesh.ops.remove_doubles(self.bm, verts=self.bm.verts, dist=1e-4)
        me = bpy.data.meshes.new(name)
        self.bm.to_mesh(me)
        self.bm.free()
        for m in materials():
            me.materials.append(m)
        ob = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(ob)
        return ob


def boolean(ob, cutter, op="DIFFERENCE", keep=0.5):
    """`ob` cut by `cutter` (exact solver; cut faces take the cutter's paint). The cutter is kept.

    The exact solver now and then gives back nearly nothing (the cutter alone) when a face of the cutter lies just
    so on the mesh. So a cut that leaves less than `keep` of the surface is not believed: the cutter is nudged a
    centimetre and the cut made again, and if that does not help the build stops."""
    area = lambda me: sum(p.area for p in me.polygons)
    before = area(ob.data)
    for attempt in range(6):
        mod = ob.modifiers.new("cut", "BOOLEAN")
        mod.operation = op
        # the last tries are the other solvers', which can cut where the exact one cannot
        mod.solver = ("EXACT", "EXACT", "EXACT", "EXACT", "MANIFOLD", "FLOAT")[attempt]
        mod.object = cutter
        if hasattr(mod, "material_mode"):
            mod.material_mode = "INDEX"
        dg = bpy.context.evaluated_depsgraph_get()
        me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg))
        mod_solver = mod.solver
        ob.modifiers.remove(mod)
        if op != "DIFFERENCE" or area(me) >= keep * before:
            if attempt >= 4:
                print(f"note: {ob.name} cut by {cutter.name} with the {mod_solver} solver")
            break
        bpy.data.meshes.remove(me)
        me = None
        cutter.location = Vector((0.011, 0.007, 0.013)) * (attempt + 1)
        bpy.context.view_layer.update()
    if me is None:
        raise RuntimeError(f"the cut of {ob.name} by {cutter.name} left less than {keep} of it, with every solver")
    old = ob.data
    ob.data = me
    bpy.data.meshes.remove(old)
    return ob


def drop(ob):
    me = ob.data
    bpy.data.objects.remove(ob)
    bpy.data.meshes.remove(me)


def join(name, obs):
    """The objects as one object `name` (they are removed)."""
    bm = bmesh.new()
    for ob in obs:
        bm.from_mesh(ob.data)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for m in materials():
        me.materials.append(m)
    for ob in obs:
        drop(ob)
    out = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(out)
    return out


# ---------------------------------------------------------------------------------------------------------------
# ragged cutters
class Ragged:
    """A solid with one ragged face, to tear things with. In its own frame (`m` puts it in the piece's) the ragged
    face is the height field z = -depth * t(u, v) over u, v, and the solid is everything above it: what is cut
    away. t is 0..1: long tongues with a finer tooth on them."""

    def __init__(self, m, depth, seed, hu=46.0, hv=40.0, step=1.4, paint="Steel", floor=0.0, jag=0.9):
        self.m, self.inv = m, m.inverted()
        self.depth, self.seed, self.floor = depth, seed, floor
        self.hu, self.hv, self.step, self.paint, self.jag = hu, hv, step, paint, jag

    def t(self, u, v):
        s = self.seed
        a = smooth(u / 12.0 + s * 7.13, v / 12.0 - s * 3.31, s * 1.7)
        b = smooth(u / 4.1 - s * 2.17, v / 4.1 + s * 5.93, 9.1 + s)
        return self.floor + (1.0 - self.floor) * clamp(0.5 + 0.62 * a + 0.3 * b)

    def above(self, p):
        """How far the piece-frame point `p` is from the ragged face, into what stays (negative: cut away)."""
        q = self.inv @ Vector(p)
        return -self.depth * self.t(q.x, q.y) - q.z

    def solid(self, back=70.0):
        mb = Mb()
        nu, nv = int(2 * self.hu / self.step), int(2 * self.hv / self.step)
        grid = []
        for i in range(nu + 1):
            row = []
            for j in range(nv + 1):
                u, v = -self.hu + i * self.step, -self.hv + j * self.step
                # a tooth of its own at every point, so the edge is torn and not scalloped
                jag = (rnd(i, j, self.seed) - 0.5) * self.jag
                row.append(mb.v(self.m @ Vector((u, v, -self.depth * self.t(u, v) + jag * min(1.0, self.depth / 4.0)))))
            grid.append(row)
        out = self.m.to_3x3() @ Vector((0, 0, -1))
        for i in range(nu):
            for j in range(nv):
                mb.f([grid[i][j], grid[i + 1][j], grid[i + 1][j + 1]], self.paint, out)
                mb.f([grid[i][j], grid[i + 1][j + 1], grid[i][j + 1]], self.paint, out)
        rim = [grid[i][0] for i in range(nu + 1)] + [grid[nu][j] for j in range(1, nv + 1)]
        rim += [grid[i][nv] for i in range(nu - 1, -1, -1)] + [grid[0][j] for j in range(nv - 1, 0, -1)]
        top = [mb.v(self.m @ Vector(((self.inv @ r.co).x, (self.inv @ r.co).y, back))) for r in rim]
        for k in range(len(rim)):
            n = (k + 1) % len(rim)
            mb.f([rim[k], rim[n], top[n], top[k]], self.paint)
        mb.f(top, self.paint)
        bmesh.ops.recalc_face_normals(mb.bm, faces=mb.bm.faces)
        ob = mb.finish("cutter")
        return ob


def end_frame(x_local, direction, z_mid):
    """The frame of a cutter that tears a hull's end at `x_local`: `direction` is +1 where the hull goes on toward
    +x (its aft end is torn), -1 where it goes on toward -x. The cutter's z points out of the hull."""
    zc = Vector((-direction, 0.0, 0.0))
    xc = Vector((0.0, 1.0, 0.0))
    yc = zc.cross(xc)
    m = Matrix((xc, yc, zc)).transposed().to_4x4()
    m.translation = Vector((x_local, 0.0, z_mid))
    return m


# ---------------------------------------------------------------------------------------------------------------
# a hull piece
class Hull:
    """A run of the ship's hull from X `x0` to `x1` as a thick shell in its piece's frame (x - x_off).

    torn: (aft, fore), each None or (depth m, seed). dents: (X, g, length, girth, depth) with g and girth in
    ship.rs's 24 girth points. scrape: (g, girth) the piece slid on. gravity: the way down in the piece's frame.
    """

    SKIN = 0.45  # the shell's thickness

    def __init__(self, name, x0, x1, x_off, torn=(None, None), dents=(), scrape=None, open_top=(), roll=0.0, pitch=0.0,
                 built=None, shut=None, crown=None):  # fmt: skip
        """built: the insides the game builds in code, which this hull wraps: (x0, x1) of their box in the piece's
        frame, and for each end the rectangles (y0, y1, z0, z1) its bulkhead leaves open. Nothing is modelled inside
        that box. shut: (x0, x1) in the piece's frame where a thrown piece's torn ends are closed (its collision is).
        crown: (x0, x1) in the piece's frame where the top plating is stripped from shoulder to shoulder."""
        self.name, self.x0, self.x1, self.x_off = name, x0, x1, x_off
        self.built, self.shut, self.crown = built, shut, crown
        # the openings the collision has: each (cutter corners, 8 of them) in the piece's frame
        self.holes = [t["corners"] for t in OPENINGS["tunnels"] if t["piece"] == name]
        for g in OPENINGS["gashes"]:
            if g["piece"] == name:
                (a, b, c), (d, e, f) = g["lo"], g["hi"]
                self.holes.append([(a, b, c), (d, b, c), (d, e, c), (a, e, c), (a, b, f), (d, b, f), (d, e, f), (a, e, f)])
        self.hole_planes = [planes_of(c) for c in self.holes]
        self.torn, self.dents, self.scrape, self.open_top = torn, dents, scrape, open_top
        r, p = math.radians(roll), math.radians(pitch)
        self.down = Vector((math.sin(p), math.sin(r) * math.cos(p), -math.cos(r) * math.cos(p)))
        self.cutters = []  # (Ragged for the skin, Ragged for the frames, x_end, direction)
        for end, direction, t in ((x0, 1.0, torn[0]), (x1, -1.0, torn[1])):
            if t:
                m = end_frame(end - x_off, direction, 6.0)
                skin = Ragged(m, t[0], t[1])
                # (a gentler tooth: a deck's edge is torn, but it still reads as a deck)
                frames = Ragged(m, t[0] * 0.5, t[1] + 100, floor=0.1, step=2.2, jag=0.25)
                self.cutters.append((skin, frames, end, direction, t[0]))
        self.parts = []
        self.xs = self.stations()

    # -- geometry of the section ---------------------------------------------------------------------------
    def stations(self):
        step = 2.125
        xs = {round(self.x0, 3), round(self.x1, 3)}
        x = math.ceil(self.x0 / step) * step
        while x < self.x1 - 0.3:
            if x > self.x0 + 0.3:
                xs.add(round(x, 3))
            x += step
        # finer by the tears, so the torn edge has plate to bend
        for _, _, end, direction, depth in self.cutters:
            x = math.ceil((end if direction > 0 else end - depth - 5.0) / (step / 2)) * (step / 2)
            stop = (end + depth + 5.0) if direction > 0 else end
            while x < stop:
                if self.x0 + 0.3 < x < self.x1 - 0.3:
                    xs.add(round(x, 3))
                x += step / 2
        for r in RINGS:
            if self.x0 + 0.2 < r.x < self.x1 - 0.2:
                xs = {q for q in xs if abs(q - r.x) > 0.45}
                xs.add(r.x)
        return sorted(xs)

    def dent(self, x, j):
        """How far the skin is pushed in at X `x`, girth `j`, and how crumpled it is there (0..1)."""
        g, push, crumple = g_of(j), 0.0, 0.0
        for dx, dg, length, girth, depth in self.dents:
            a = ((g - dg + 12.0) % 24.0 - 12.0) / girth
            k = max(0.0, 1.0 - ((x - dx) / length) ** 2 - a * a)
            push += depth * k
            crumple = max(crumple, min(1.0, k * 1.6))
        return push, crumple

    def point(self, x, j, inset=0.0):
        """The skin's point at X `x`, girth `j` (piece frame), `inset` metres inside it."""
        r = ring_at(x)
        y, z = outline(r)[j % NG]
        mid = Vector((0.0, r.mid()))
        p = Vector((y, z))
        d = p - mid
        length = max(d.length, 1e-3)
        push, crumple = self.dent(x, j)
        # a crumpled plate: pushed in, and buckled into folds along the hull
        push += crumple * 0.55 * smooth(x / 2.6, j / 1.9, 3.3) + crumple * 0.3 * smooth(x / 1.1, j * 1.3, 8.1)
        # the whole wreck is a little out of true: long shallow waves in the plating where it flexed
        push += 0.16 * smooth(x / 9.0, j / 5.0, 21.7)
        p = mid + d * ((length - push - inset) / length)
        return Vector((x - self.x_off, p.x, p.y))

    def ray(self, x, j):
        """Outward at the skin's point (in the section's plane)."""
        r = ring_at(x)
        y, z = outline(r)[j % NG]
        d = Vector((0.0, y, z - r.mid()))
        return d.normalized() if d.length > 1e-4 else Vector((0, 0, 1))

    def burn(self, x):
        b = 0.0
        for _, _, end, _, depth in self.cutters:
            b = max(b, 1.0 - abs(x - end) / (depth + 20.0))
        return max(b, 0.0) * 1.3

    def cut_away(self, p, margin=0.0):
        """Whether the piece-frame point `p` is in what a tear or an opening took (or within `margin` of it)."""
        if any(skin.above(p) < margin for skin, _, _, _, _ in self.cutters):
            return True
        p = Vector(p)
        if any(all(n.dot(p) - d < margin for n, d in planes) for planes in self.hole_planes):
            return True
        if self.crown and self.crown[0] - margin < p.x < self.crown[1] + margin:
            r = ring_at(p.x + self.x_off)
            return p.z > r.zs + 0.2 - margin and abs(p.y) < r.bs
        return False

    def far(self, end, direction, depth):
        """How far in from a torn end the frames are modelled (ship X): to the built box, to where a thrown piece is
        shut, or to the first whole bulkhead in the dark."""
        if self.built:
            return (self.built[0] if direction > 0 else self.built[1]) + self.x_off
        if self.shut:
            return (self.shut[0] if direction > 0 else self.shut[1]) + self.x_off
        return end + direction * (depth + 15.0)

    # -- paint -----------------------------------------------------------------------------------------------
    def paint(self, x, jf):
        """The paint of the skin's face at X `x` (its middle), girth face `jf` (between points jf and jf + 1)."""
        h = jf if jf < 19 else 37 - jf  # the face's place up the half girth: 0 the keel, 18 by the top's middle
        r = ring_at(x)
        if h <= 6:
            base = "HullBlue"
        elif h >= 16:
            base = "HullSeam"
        elif h == 9 and (r.zs - r.zc) > 6.0:
            base = "Funnel"
        else:
            base = "CabWhite"
        side = 0.0 if jf < 19 else 1.0
        burn = self.burn(x)
        # burnt black by the torn ends, in whole patches with a wandering edge
        k = burn + 0.42 * smooth(x / 15.0, h / 7.0 + side * 9.0, 7.7) + 0.12 * smooth(x / 4.0, h / 2.5 + side * 9.0, 3.1)
        if k > 0.8:
            return "HullScorch"
        # scraped to bare metal and rust where it slid
        if self.scrape:
            low, wide = self.scrape
            dg = abs((g_of(jf + 0.5) - low + 12.0) % 24.0 - 12.0) / wide
            s = (1.0 - dg) + 0.3 * smooth(x / 9.0, jf / 3.0, 13.0)
            if dg < 1.0 and s > 0.62:
                return "HullRust"
            if dg < 0.8 and s > 0.38:
                return "Steel"
        # stove in: the paint is gone off the folds
        _, crumple = self.dent(x, jf + 0.5)
        if crumple > 0.8 and smooth(x / 5.0, jf / 2.5, 31.0) > 0.35:
            return "Steel" if base != "HullBlue" else "HullSeam"
        # soot hangs down from the top in tongues
        tongue = clamp(0.5 + 0.5 * smooth(x / 30.0, side * 5.0, 7.0))
        reach = 11.0 * burn * burn + 5.0 * tongue**3
        if (18 - h) * 0.6 < reach and base != "Funnel":
            return "HullSoot" if base != "HullBlue" else base
        if base == "Funnel" and (k > 0.55 or rnd(math.floor(x / 4.25), side, 61) < 0.1):
            return "HullSoot" if k > 0.55 else "CabWhite"
        if base == "CabWhite" and rnd(math.floor(x / 4.25), jf, 17) < 0.035:
            return "HullSeam"
        return base

    # -- the shell -------------------------------------------------------------------------------------------
    def shell(self):
        mb = Mb()
        xs = self.xs
        outer = [[mb.v(self.point(x, j)) for j in range(NG)] for x in xs]
        inner = [[mb.v(self.point(x, j, self.SKIN)) for j in range(NG)] for x in xs]
        for i in range(len(xs) - 1):
            xm = (xs[i] + xs[i + 1]) * 0.5
            mid = Vector((xm - self.x_off, 0.0, ring_at(xm).mid()))
            for j in range(NG):
                n = (j + 1) % NG
                q = [outer[i][j], outer[i][n], outer[i + 1][n], outer[i + 1][j]]
                c = (q[0].co + q[1].co + q[2].co + q[3].co) / 4.0
                o = c - mid
                o.x = 0.0
                mb.f(q, self.paint(xm, j), o)
                mb.f([inner[i][j], inner[i][n], inner[i + 1][n], inner[i + 1][j]], "HullScorch", -o)
        # the ends: skin and lining joined round the rim, so the shell is one closed surface (a thick tube) and the
        # cutters leave a plate's edge. An end that is not torn has its bulkhead, set just inside the rim.
        for i, sign, paint, torn in ((0, -1.0, "SteelDark", self.torn[0]), (len(xs) - 1, 1.0, "HullBlue", self.torn[1])):
            x = Vector((sign, 0, 0))
            for j in range(NG):
                n = (j + 1) % NG
                mb.f([outer[i][j], outer[i][n], inner[i][n], inner[i][j]], "Steel", x)
            if not torn:
                ring = [mb.v(v.co - x * 0.05) for v in inner[i]]
                c = mb.v(sum((v.co for v in ring), Vector()) / NG)
                for j in range(NG):
                    mb.f([c, ring[j], ring[(j + 1) % NG]], paint, x)
        return mb.finish(self.name + "_shell")

    def peel(self, ob):
        """The torn edges' plates peeled outward and back, and the plate by them buckled."""
        reach = 4.5
        for v in ob.data.vertices:
            p = v.co.copy()
            for skin, _, end, direction, depth in self.cutters:
                d = skin.above(p)
                if d > reach or d < -0.5:
                    continue
                k = (1.0 - clamp(d / reach)) ** 2
                x = p.x + self.x_off
                r = ring_at(x)
                o = Vector((0.0, p.y, p.z - r.mid()))
                ang = math.atan2(o.y, o.z)
                o.normalize()
                lift = max(0.0, smooth(ang * 2.3, skin.seed * 3.1, 5.0) - 0.05) * 2.6
                lift += 0.5 * smooth(ang * 7.0, d * 0.8, skin.seed)
                v.co = p + o * lift * k + Vector((direction, 0, 0)) * lift * k * 0.45
        ob.data.update()

    # -- what is inside, shown at the torn ends ---------------------------------------------------------------
    def insides(self):
        obs = []
        for skin, frames, end, direction, depth in self.cutters:
            far = self.far(end, direction, depth)
            lo, hi = min(end, far), max(end, far)
            if hi - lo < 1.0:
                continue
            groups = {"ribs": Mb(), "decks": Mb(), "webs": Mb()}
            if self.built:
                # (the decks and webs inside are the game's own)
                del groups["decks"], groups["webs"]
            # ring frames every 4.25 m, each in arcs; out past the skin's tear some arcs are gone
            x = math.ceil(lo / 4.25) * 4.25
            while x <= hi:
                if self.built and abs(x - far) < 1.0:
                    x += 4.25
                    continue
                bare = (x - end) * direction < depth * 0.7
                for a in range(0, NG, 3):
                    if bare and rnd(a, x, skin.seed) < 0.3:
                        continue
                    secs = [
                        [self.point(x + dx, j, inset) for dx, inset in ((-0.18, 0.5), (0.18, 0.5), (0.18, 2.3), (-0.18, 2.3))]
                        for j in range(a, a + 4)
                    ]
                    groups["ribs"].loft(secs, "HullRust" if bare else "Steel")
                x += 4.25
            # the decks: three levels across the section, and two webs fore and aft
            xs = [lo + (hi - lo) * i / 6.0 for i in range(7)]
            for level, k in enumerate((0.3, 0.52, 0.74) if "decks" in groups else ()):
                secs = []
                for x in xs:
                    r = ring_at(x)
                    z = r.zk + (r.zt - r.zk) * k
                    hw = r.half_at(z) - 1.2
                    secs.append([(x - self.x_off, -hw, z - 0.2), (x - self.x_off, hw, z - 0.2), (x - self.x_off, hw, z + 0.2), (x - self.x_off, -hw, z + 0.2)])
                groups["decks"].loft(secs, ["Soot", "Steel", "Deck", "Steel", "Steel"])
            for s in (-0.35, 0.35) if "webs" in groups else ():
                secs = []
                for x in xs:
                    r = ring_at(x)
                    y, z0, z1 = s * r.bs, r.zk + 1.0, r.zt - 1.6
                    secs.append([(x - self.x_off, y - 0.2, z0), (x - self.x_off, y + 0.2, z0), (x - self.x_off, y + 0.2, z1), (x - self.x_off, y - 0.2, z1)])
                groups["webs"].loft(secs, "HullSeam")
            for name, mb in groups.items():
                ob = mb.finish(f"{self.name}_{name}")
                cutter = frames.solid()
                boolean(ob, cutter, keep=0.0)
                drop(cutter)
                obs.append(ob)
            mb = Mb()
            # the bulkhead (a built box's own are made whole, with what they leave open: `end_walls`)
            r = ring_at(far)
            if not self.built:
                ring = [mb.v(self.point(far, j, 0.6)) for j in range(NG)]
                c = mb.v((far - self.x_off, 0.0, r.mid()))
                for j in range(NG):
                    mb.f([c, ring[j], ring[(j + 1) % NG]], "HullScorch", Vector((-direction, 0, 0)))
            # a door and a hatchway in it, so it reads as a deck plan and not a lid
            for k, s in ((0.3, -0.5), (0.52, 0.42), (0.74, -0.2), (0.3, 0.3)) if not self.built else ():
                z = r.zk + (r.zt - r.zk) * k + 0.25
                y = s * r.half_at(z)
                x = far - self.x_off - direction * 0.12
                mb.poly([(x, y - 0.9, z), (x, y + 0.9, z), (x, y + 0.9, z + 2.3), (x, y - 0.9, z + 2.3)], "SteelDark", (-direction, 0, 0))
            # stringers running out past the tear, sagging; pipes and cable hanging from the deck heads
            for j in range(1, NG, 3):
                reach = depth * (0.35 + 0.75 * rnd(j, 2.0, skin.seed))
                xa, xb = far, end + direction * (depth - reach)
                pts = []
                for i in range(6):
                    u = i / 5.0
                    x = xa + (xb - xa) * u
                    p = self.point(x, j, 1.0)
                    out = max(0.0, (depth - (x - end) * direction)) / max(depth, 1.0)
                    sag = out * out * reach * (0.1 + 0.35 * rnd(j, 6.0, skin.seed))
                    pts.append(p + self.down * sag + self.ray(x, j) * (-0.4 * sag))
                mb.rod(pts, 0.38, "Steel")
            for n in range(9) if not self.built else ():
                u, k = rnd(n, 1.0, skin.seed + 40), (0.3, 0.52, 0.74)[n % 3]
                x = end + direction * depth * (0.25 + 0.7 * rnd(n, 2.0, skin.seed + 40))
                r = ring_at(x)
                z = r.zk + (r.zt - r.zk) * k - 0.2
                y = (u * 2.0 - 1.0) * (r.half_at(z) - 3.0)
                top = Vector((x - self.x_off, y, z))
                if frames.above(top) < 0.5:
                    continue
                length = 1.5 + 4.5 * rnd(n, 3.0, skin.seed + 40)
                sway = Vector((-direction * 0.25, (rnd(n, 4.0, skin.seed) - 0.5) * 0.5, 0))
                mb.rod([top, top + (self.down + sway * 0.3) * length * 0.5, top + (self.down + sway) * length], 0.16, "SteelDark")
            # plates hanging off the torn edge by a corner, and a few lying bent on the lower lip
            for n in range(11):
                j = int(rnd(n, 5.0, skin.seed + 60) * NG)
                x = end + direction * depth * (0.15 + 0.9 * rnd(n, 6.0, skin.seed + 60))
                root = self.point(x, j, 0.2)
                d = skin.above(root)
                if d < 0.3 or d > 5.0:
                    continue
                w, length = 1.6 + 2.2 * rnd(n, 7.0, skin.seed), 2.5 + 4.0 * rnd(n, 8.0, skin.seed)
                across = Vector((0, 0, 1)).cross(self.ray(x, j))
                across = (across if across.length > 0.1 else Vector((1, 0, 0))).normalized()
                across = (across + Vector((direction, 0, 0)) * (rnd(n, 9.0, skin.seed) - 0.3)).normalized()
                fall = (self.down + self.ray(x, j) * 0.35 + Vector((-direction, 0, 0)) * 0.3).normalized()
                kink = (fall + self.ray(x, j) * (rnd(n, 10.0, skin.seed) - 0.5) * 0.9).normalized()
                a, b = root - across * w * 0.5, root + across * w * 0.5
                m1 = (a + fall * length * 0.55, b + fall * length * 0.5)
                m2 = (m1[0] + kink * length * 0.45, m1[1] + kink * length * 0.5 + across * 0.4)
                paint = ("CabWhite", "HullSoot", "HullScorch", "HullBlue")[int(rnd(n, 11.0, skin.seed) * 4) % 4]
                mb.plate([a, b, m1[1], m1[0]], 0.22, paint, "HullScorch", "Steel")
                mb.plate([m1[0], m1[1], m2[1], m2[0]], 0.22, paint, "HullScorch", "Steel")
            obs.append(mb.finish(self.name + "_torn"))
        return obs

    # -- trim on the outside ----------------------------------------------------------------------------------
    def trim(self):
        mb = Mb()
        xs = [x for x in self.xs if abs(x / 4.25 - round(x / 4.25)) < 0.02]
        gone = lambda x, salt: rnd(x, salt, 67) < 0.16

        def ok(*pts):
            return not any(self.cut_away(p, 1.2) for p in pts)

        for i, x in enumerate(xs):
            r = ring_at(x)
            if r.zs - r.zc < 6.0:
                continue
            for side, (c, sh, up) in enumerate(((7, 11, 14), (31, 27, 24))):
                step = 1 if c < sh else -1
                js = list(range(c, up + step, step))
                pts = [self.point(x, j, -0.12) for j in js]
                if not gone(x, side) and ok(*pts[: abs(sh - c) + 1]):
                    mb.rod(pts[: abs(sh - c) + 1], 0.5, "HullSeam")
                if not gone(x, side) and ok(*pts[abs(sh - c) :]):
                    mb.rod(pts[abs(sh - c) :], 0.4, "HullSeam")
                if i % 3 == 1 and not gone(x, side + 2) and ok(pts[abs(sh - c)]):
                    p = pts[abs(sh - c)]
                    mb.box(p - Vector((0.9, 0.7, 0.6)), p + Vector((0.9, 0.7, 0.6)), "SteelDark")
                if i + 1 < len(xs) and xs[i + 1] - x < 4.3:
                    for j, w, paint, salt in ((c, 0.6, "Steel", 4), (sh, 0.45, "HullSeam", 6)):
                        a, b = self.point(x, j, -0.15), self.point(xs[i + 1], j, -0.15)
                        m = self.point((x + xs[i + 1]) * 0.5, j, -0.15)
                        if not gone(x, side + salt) and ok(a, b):
                            mb.rod([a, m, b], w, paint)
        return mb.finish(self.name + "_trim")

    def end_walls(self):
        """The bulkheads that close the space between the skin and a built box at the box's two ends: the whole
        section, less what each leaves open (the box itself, and whatever is open above it)."""
        obs = []
        if not self.built:
            return obs
        for xl, opens, sign in ((self.built[0], self.built[2], 1.0), (self.built[1], self.built[3], -1.0)):
            x = xl + self.x_off + sign * 0.3
            mb = Mb()
            mb.loft([[self.point(x + dx, j, 0.5) for j in range(NG)] for dx in (-0.15, 0.15)], ["HullScorch"] * NG + ["HullSeam"])
            ob = mb.finish(f"{self.name}_end_wall")
            for y0, y1, z0, z1 in opens:
                cut = Mb()
                cut.box((x - self.x_off - 1.0, y0, z0), (x - self.x_off + 1.0, y1, z1), "Steel")
                cutter = cut.finish("end_wall_cutter")
                boolean(ob, cutter, keep=0.03)
                drop(cutter)
            obs.append(ob)
        return obs

    def hoops(self, xs, depth, paint="HullSeam"):
        """Bare ring frames over the crown from shoulder to shoulder at the piece-frame stations `xs`."""
        mb = Mb()
        for x in xs:
            X = x + self.x_off
            secs = [[self.point(X + dx, j, inset) for dx, inset in ((-0.3, 0.0), (0.3, 0.0), (0.3, depth), (-0.3, depth))] for j in range(11, 28)]
            mb.loft(secs, [paint, "Steel", "SteelDark", "Steel", "Steel"])
        return mb.finish(self.name + "_hoops")

    # -- all of it ---------------------------------------------------------------------------------------------
    def hatch_cut(self, ob):
        """The open hatches: the top plate cut through where the leaves are gone."""
        for xa, xb in self.open_top:
            xa, xb = max(xa, self.x0 + 1.0), min(xb, self.x1 - 1.0)
            if xb - xa < 2.0:
                continue
            r = ring_at((xa + xb) * 0.5)
            self.hatch_box(ob, xa - self.x_off, xb - self.x_off, r.zt)

    def hatch_box(self, ob, xa, xb, zt, depth=0):
        """One hatch box cut from `ob`. A box the exact solver will not cut is cut as two lapping halves."""
        mb = Mb()
        mb.box((xa, -9.0, zt - 4.0), (xb, 9.0, zt + 4.0), "Steel")
        cutter = mb.finish("hatch_cutter")
        try:
            boolean(ob, cutter)
        except RuntimeError:
            if depth >= 3:
                raise
            mid = xa + (xb - xa) * 0.47
            self.hatch_box(ob, xa, mid + 0.05, zt, depth + 1)
            self.hatch_box(ob, mid - 0.05, xb, zt, depth + 1)
        finally:
            drop(cutter)

    def build(self, extra=None, breaches=(), extra_cutters=None):
        ob = self.shell()
        for skin, _, _, _, _ in self.cutters:
            cutter = skin.solid()
            boolean(ob, cutter)
            drop(cutter)
        self.hatch_cut(ob)
        for br in breaches:
            cutter = br.solid()
            boolean(ob, cutter)
            drop(cutter)
        for c in self.holes:
            mb = Mb()
            mb.hexa(c, "Steel")
            cutter = mb.finish("hole_cutter")
            boolean(ob, cutter)
            drop(cutter)
        if self.crown:
            # the crown stripped from shoulder to shoulder: one cutter along the run, following the shoulders
            mb = Mb()
            secs, n = [], 12
            for i in range(n + 1):
                x = self.crown[0] + (self.crown[1] - self.crown[0]) * i / n
                r = ring_at(x + self.x_off)
                y, z = r.bs - 0.35, r.zs + 0.2
                secs.append([(x, -y, z), (x, y, z), (x, y, 70.0), (x, -y, 70.0)])
            mb.loft(secs, "Steel")
            cutter = mb.finish("crown_cutter")
            boolean(ob, cutter)
            drop(cutter)
        for cutter in extra_cutters or ():
            boolean(ob, cutter)
            drop(cutter)
        self.peel(ob)
        obs = [ob, self.trim()] + self.insides() + self.end_walls()
        if extra:
            mb = Mb()
            extra(mb, self)
            obs.append(mb.finish(self.name + "_parts"))
        return join(self.name, obs)


def planes_of(c):
    """The six planes (outward normal, distance) of the solid through 8 corners (as `Mb.hexa` takes them)."""
    pts = [Vector(p) for p in c]
    mid = sum(pts, Vector()) / 8.0
    out = []
    for q in ((0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)):
        n = (pts[q[1]] - pts[q[0]]).cross(pts[q[2]] - pts[q[0]]).normalized()
        if n.dot(pts[q[0]] - mid) < 0:
            n = -n
        out.append((n, n.dot(pts[q[0]])))
    return out


def blob(center, radius, seed, paint="HullRust", rough=0.45):
    """A ragged lump, to knock a breach through plate with."""

    class B:
        def solid(self):
            mb = Mb()
            bmesh.ops.create_icosphere(mb.bm, subdivisions=3, radius=1.0)
            for v in mb.bm.verts:
                d = v.co.normalized()
                k = 1.0 + rough * smooth(d.x * 2.1 + seed, d.y * 2.1, d.z * 2.1) + 0.2 * (rnd(v.index, seed) - 0.5)
                v.co = Vector(center) + Vector((d.x * radius[0], d.y * radius[1], d.z * radius[2])) * k
            for f in mb.bm.faces:
                f.material_index = MAT[paint]
            return mb.finish("blob")

    return B()


# ---------------------------------------------------------------------------------------------------------------
# the ship's parts (SHIP.md 1), in a piece's frame: `o` is the piece's x_off
BELL_PROFILE = [(0.0, 8.0), (1.2, 7.85), (4.0, 7.3), (8.0, 6.4), (12.0, 5.5), (16.0, 4.7), (20.0, 4.0), (24.0, 3.6)]


def bells(mb):
    """The three engine bells, swung hard up as the collision has them (`skin.rs`): each throat is a way in, so
    nothing stands inside it."""
    for b in OPENINGS["bells"]:
        c, a, k = Vector(b["lip"]), Vector(b["axis"]).normalized(), b["len"] / 24.0
        mb.lathe(c, a, [(d * k, r) for d, r in BELL_PROFILE], 20, "SteelDark", "Soot", 0.3)
        mb.lathe(c, a, [(0.05, 8.2), (0.9, 8.2)], 20, "Steel", "Soot", 0.25)
        mb.lathe(c, a, [(6.2 * k, 6.95), (7.2 * k, 6.75)], 20, "Steel", "Soot", 0.3)


def bell_cutters():
    """A solid just inside each bell, to cut the stern's plating where the bell passes through it."""
    out = []
    for b in OPENINGS["bells"]:
        c, a, k = Vector(b["lip"]), Vector(b["axis"]).normalized(), b["len"] / 24.0
        e1 = Vector((0, 1, 0))
        e2 = a.cross(e1).normalized()
        prof = [(-2.0, 8.0)] + BELL_PROFILE + [(26.5, 3.4)]
        secs = [[c + a * d * k + (e1 * math.cos(math.tau * i / 16) + e2 * math.sin(math.tau * i / 16)) * (r - 0.06) for i in range(16)] for d, r in prof]
        mb = Mb()
        mb.loft(secs, "Soot")
        out.append(mb.finish("bell_cutter"))
    return out


def fin(mb, pts, thick, band=True):
    pts = [Vector(p) for p in pts]
    mb.plate(pts, thick, "CabWhite", edge="HullSeam")
    if band:
        lead = [pts[1], pts[2], pts[2] + (pts[3] - pts[2]) * 0.12, pts[1] + (pts[0] - pts[1]) * 0.12]
        mb.plate(lead, thick * 1.12, "Funnel")


def radiator(mb, o, xa, xb, side, hang, hull, fold=0.0):
    """A radiator panel on the engine block's shoulder. `hang` droops it from its root, `fold` (0..1) breaks it
    across the middle and lets the outer half fall."""

    def root(x):
        r = ring_at(x)
        return Vector((x - o, side * (r.side_at(r.zs - 7.0) - 0.4), r.zs - 7.0))

    a0 = math.radians(20.0 - hang)
    out = Vector((0.0, side * math.cos(a0), math.sin(a0)))
    a1 = math.radians(20.0 - hang - 75.0 * fold)
    out2 = Vector((0.0, side * math.cos(a1), math.sin(a1))) if fold else out
    reach = 23.0
    rows = 6
    grid = []
    for k in range(rows + 1):
        u = k / rows
        d = out * reach * min(u, 0.5) + out2 * reach * max(u - 0.5, 0.0)
        a, b = root(xa) + d + Vector((2.0 * u, 0, 0)), root(xb) + d - Vector((5.0 * u, 0, 0))
        grid.append((a, b))
    for k in range(rows):
        (a, b), (d, c) = grid[k], grid[k + 1]
        paint = "HullBlue" if not (fold and k >= 3 and rnd(k, xa, 5) < 0.4) else "HullScorch"
        mb.plate([a, b, c, d], 0.7, paint, edge="HullSeam")
        n = (b - a).cross(d - a).normalized()
        n = n if n.z > 0 else -n
        for t in (0.25, 0.5, 0.75):
            p, q = a + (b - a) * t + n * 0.42, d + (c - d) * t + n * 0.42
            mb.bar(p, q, 0.3, "HullSeam")
    mb.bar(grid[rows][0], grid[rows][1], 0.9, "Funnel")
    for x in (xa + 4.0, xb - 4.0):
        r = ring_at(x)
        foot = Vector((x - o, side * r.side_at(r.zs - 17.0), r.zs - 17.0))
        mb.bar(foot, root(x) + out * reach * 0.48, 0.6, "Steel")


def intakes(mb, o):
    for side in (-1.0, 1.0):
        y0, y1 = sorted((side * 8.5, side * 18.5))
        P = lambda x, y, z: (x - o, y, z)
        # the scoop: a lip, a dark mouth set back in it, a fairing down the block's back
        mb.box(P(80.0, y0, 28.5), P(94.4, y1, 35.0), "CabWhite")
        mb.box(P(94.4, y0 - 0.2, 28.3), P(95.5, y1 + 0.2, 35.2), "Funnel")
        mb.poly([P(95.52, y0 + 0.7, 29.1), P(95.52, y1 - 0.7, 29.1), P(95.52, y1 - 0.7, 34.5), P(95.52, y0 + 0.7, 34.5)], "HullScorch", (1, 0, 0))
        for k in range(1, 4):
            y = y0 + (y1 - y0) * k / 4.0
            mb.bar(P(95.6, y, 29.1), P(95.6, y, 34.5), 0.3, "Steel")
        c = [P(80.0, y0, 28.5), P(80.0, y1, 28.5), P(80.0, y1, 35.0), P(80.0, y0, 35.0)]
        c += [P(62.0, y0 + 2.0, 28.5), P(62.0, y1 - 2.0, 28.5), P(62.0, y1 - 2.0, 31.4), P(62.0, y0 + 2.0, 31.4)]
        mb.hexa(c, "CabWhite")


def collar(mb, c, d, r, length):
    c, d = Vector(c), Vector(d)
    mb.lathe(c, d, [(0.0, r), (length, r)], 16, "HullSeam", "HullScorch", 0.3)
    mb.lathe(c + d * (length - 0.7), d, [(0.0, r + 0.3), (0.7, r + 0.3)], 16, "Funnel", "HullScorch", 0.5)
    # the door inside it
    a = d.cross(Vector((0, 0, 1)))
    a = Vector((1, 0, 0)) if a.length < 1e-3 else a.normalized()
    b = d.cross(a)
    pts = [c + d * 0.6 + (a * math.cos(math.tau * i / 12) + b * math.sin(math.tau * i / 12)) * (r - 0.3) for i in range(12)]
    mb.poly(pts, "SteelDark", d)


def hatch(mb, o, xa, xb, zt, left, hull):
    P = lambda x, y, z: (x - o, y, z)
    for side in (-1.0, 1.0):
        mb.box(P(xa + 2.0, side * 9.4 - 0.4, zt - 0.2), P(xb - 2.0, side * 9.4 + 0.4, zt + 0.9), "Steel")
    leaf = (xb - xa - 6.0) / 5.0
    for i, there in enumerate(left):
        x = xa + 3.0 + leaf * i
        # the beam between two leaves stays, across the open hold
        mb.box(P(x - 0.35, -9.2, zt - 0.5), P(x + 0.35, 9.2, zt + 0.4), "Steel")
        if there:
            paint = "Deck" if i % 2 == 0 else "HullSeam"
            mb.box(P(x + 0.4, -9.0, zt + 0.3), P(x + leaf - 0.4, 9.0, zt + 0.8), paint)
            for k in range(1, 4):
                xx = x + leaf * k / 4.0
                mb.box(P(xx - 0.15, -8.6, zt + 0.8), P(xx + 0.15, 8.6, zt + 1.0), "Steel")
        elif rnd(i, xa, 3) < 0.5:
            # a leaf that went in: it lies buckled in the hold, one end on the coaming
            s = 1.0 if rnd(i, xa, 4) < 0.5 else -1.0
            a, b = Vector(P(x + 0.6, s * 8.8, zt + 0.2)), Vector(P(x + leaf - 0.9, s * 8.6, zt + 0.1))
            d = Vector((0.4, -s * 9.5, -8.0))
            e = Vector((-0.6, -s * 6.0, -3.5))
            mb.plate([a, b, b + d, a + d], 0.4, "Deck", "HullSeam", "Steel")
            mb.plate([a + d, b + d, b + d + e, a + d + e], 0.4, "HullScorch", "HullSeam", "Steel")
    mb.box(P(xb - 3.35, -9.2, zt - 0.5), P(xb - 2.65, 9.2, zt + 0.4), "Steel")


def hold_inside(mb, o, xa, xb, zt):
    """The hold seen through its open hatch: the tank top, the hold's long sides, a pod or two still lashed down."""
    P = lambda x, y, z: (x - o, y, z)
    mb.poly([P(xa, -15, -1.2), P(xb, -15, -1.2), P(xb, 15, -1.2), P(xa, 15, -1.2)], "Deck", (0, 0, 1))
    for s in (-1.0, 1.0):
        mb.poly([P(xa, s * 15, -1.2), P(xb, s * 15, -1.2), P(xb, s * 15, zt - 0.6), P(xa, s * 15, zt - 0.6)], "HullScorch", (0, -s, 0))
        # the hatch's well, from the coaming down to the hold's side
        mb.poly([P(xa, s * 9.0, zt - 0.5), P(xb, s * 9.0, zt - 0.5), P(xb, s * 15, zt - 3.2), P(xa, s * 15, zt - 3.2)], "Soot", (0, -s, -1))
    for x in (xa, xb):
        mb.poly([P(x, -15, -1.2), P(x, 15, -1.2), P(x, 15, zt - 0.6), P(x, -15, zt - 0.6)], "HullScorch", ((xa + xb) * 0.5 - x, 0, 0))
    n = int((xb - xa) / 8.5)
    for i in range(1, n):
        x = xa + (xb - xa) * i / n
        for s in (-1.0, 1.0):
            mb.box(P(x - 0.3, s * 14.4, -1.2), P(x + 0.3, s * 15.0, zt - 3.0), "Steel")


def cargo_door(mb, o, xa, xb, side, ajar=0.0):
    def at(x, z, proud):
        r = ring_at(x)
        return Vector((x - o, side * (r.side_at(z) + proud), z))

    frame = [at(xa - 0.6, 1.5, 0.0), at(xb + 0.6, 1.5, 0.0), at(xb + 0.6, 8.7, 0.0), at(xa - 0.6, 8.7, 0.0)]
    mb.plate(frame, 0.5, "SteelDark")
    leaf = [at(xa, 2.1, 0.3), at(xb, 2.1, 0.3), at(xb, 8.1, 0.3), at(xa, 8.1, 0.3)]
    if ajar:
        # sprung: hinged at its top, its foot swung out
        for p in leaf[:2]:
            p += Vector((0, side * ajar, ajar * 0.3))
    mb.plate(leaf, 0.3, "HullSeam", "SteelDark", "Steel")
    for k in (0.33, 0.66):
        a, b = leaf[0] + (leaf[3] - leaf[0]) * k, leaf[1] + (leaf[2] - leaf[1]) * k
        mb.bar(a + Vector((0, side * 0.2, 0)), b + Vector((0, side * 0.2, 0)), 0.25, "Steel")
    mb.bar(at(xa - 0.6, 9.0, 0.3), at(xb + 0.6, 9.0, 0.3), 0.5, "Steel")


def lift_pod(mb, c, axis, wear, dent=None):
    c, a = Vector(c), Vector(axis).normalized()
    body = "HullSoot" if wear else "CabWhite"

    def squash(p, d, th):
        if dent is None:
            return p
        k = clamp(1.0 - abs(d - dent) / 9.0)
        q = p - (c - a * 19.0 + a * d)
        return p - q * 0.3 * k * clamp(0.6 + smooth(th * 1.5, d * 0.2, 2.0))

    nose = [(0.0, 1.2), (2.0, 2.6), (5.0, 3.9), (8.0, 4.6)]
    mb.lathe(c - a * 19.0, a, nose, 16, "HullBlue", "HullScorch", 0.3, squash)
    mb.lathe(c - a * 19.0, a, [(8.0, 4.6), (17.0, 4.6)], 16, body, "HullScorch", 0.3, squash)
    mb.lathe(c - a * 19.0, a, [(17.0, 4.75), (20.0, 4.75)], 16, "Funnel", "HullScorch", 0.45, squash)
    mb.lathe(c - a * 19.0, a, [(20.0, 4.6), (28.0, 4.6), (32.0, 4.2), (36.0, 3.4)], 16, body, "Soot", 0.3, squash)
    pts = [c + a * 16.6 + Vector((0, math.cos(math.tau * i / 12), math.sin(math.tau * i / 12))) * 3.0 for i in range(12)]
    if abs(a.x) > 0.9:
        mb.poly(pts, "HullScorch", a)
    # the thrust vanes round its tail and a strake along its back
    mb.bar(c - a * 9.0 + Vector((0, 0, 4.7)), c + a * 8.0 + Vector((0, 0, 4.7)), 0.5, "HullSeam")


RING_X = 242.0


def outrigger(mb, o, side, lift, pod, wear):
    root = Vector((RING_X - o, side * 29.4, 8.0))
    a = math.radians(lift)
    out = Vector((0.0, side * math.cos(a), math.sin(a)))
    tip = root + out * 15.0
    for dx in (-4.0, 4.0):
        mb.bar(root + Vector((dx, 0, 0)), tip + Vector((dx * 0.6, 0, 0)), 2.0, "HullSeam")
    mb.bar(root + Vector((4.0, 0, 0)), tip - Vector((2.4, 0, 0)), 0.8, "Steel")
    mb.bar(root - Vector((4.0, 0, 0)), tip + Vector((2.4, 0, 0)), 0.8, "Steel")
    if pod:
        lift_pod(mb, tip + out * 4.0, (1, 0, 0), wear)


def torn_plate(name, pts, thick, paint, cut_m, depth, seed, edge="HullSeam"):
    """A plate with one edge torn off by a ragged cutter in frame `cut_m`."""
    mb = Mb()
    mb.plate(pts, thick, paint, edge=edge)
    ob = mb.finish(name, weld=True)
    cutter = Ragged(cut_m, depth, seed, hu=40, hv=12, step=1.1).solid()
    boolean(ob, cutter)
    drop(cutter)
    return ob


def frame_from(origin, z_axis, x_axis=(1, 0, 0)):
    z = Vector(z_axis).normalized()
    x = Vector(x_axis)
    x = (x - z * x.dot(z)).normalized()
    y = z.cross(x)
    m = Matrix((x, y, z)).transposed().to_4x4()
    m.translation = Vector(origin)
    return m


# ---------------------------------------------------------------------------------------------------------------
# the pieces (SHIP.md 5; the numbers are ship.rs `pieces`'s)
OPEN_TOP = ((172.0, 205.0), (220.0, 233.0), (251.0, 267.0), (284.0, 332.0))
CARGO_DOORS = ((176.0, 184.0), (200.0, 208.0), (262.0, 270.0), (296.0, 304.0))


# the insides the game builds in code (the sim's `hulls.rs`): the box's ends in the piece's frame, and what the bulkhead
# at each end leaves open (y0, y1, z0, z1)
BIG = 99.0
TAIL_BUILT = (0.0, 75.0, [(-22.0, 22.0, 0.0, 28.0)], [(-22.0, 22.0, 0.0, BIG)])
AFT_BUILT = (0.0, 85.0, [(-15.0, 15.0, 0.0, BIG), (-BIG, BIG, 17.0, BIG)], [(-15.0, 15.0, 0.0, BIG), (-BIG, BIG, 17.0, BIG)])
FORE_BUILT = (0.0, 85.0, [(-15.0, 15.0, 0.0, BIG), (-BIG, BIG, 14.0, BIG)], [(-15.0, 15.0, 0.0, BIG), (-BIG, BIG, 14.0, BIG)])
# the Bow's box (bow.rs: 32 wide, from 3 under the piece's z = 0 to 17 over it) as far as the nose (NOSE), where a
# plate stands behind the bridge; the lip breach passes it low on the north side
BOW_BUILT = (0.0, 70.0, [(-16.0, 16.0, -3.0, 17.0)], [(-16.0, 16.0, -3.0, 17.0), (-BIG, -16.0, -2.6, 3.4)])
# the Tail's crown is stripped over its roof; the hoops that stand there; the fin's stump (skin.rs CROWN, HOOPS, FIN)
CROWN = (0.6, 75.0)
HOOPS = (8.5, 17.0, 25.5, 34.0, 42.5, 63.75, 72.0)
HOOP_DEPTH = 1.4


def tail():
    o = 20.0
    h = Hull(
        "tail", 8.0, 106.0, o, torn=(None, (10.0, 11)), roll=6.0, scrape=(1.0, 4.5),
        dents=((62.0, 3.0, 22.0, 3.5, 1.5), (30.0, 20.0, 14.0, 2.5, 1.2), (84.0, 2.0, 12.0, 3.0, 1.4)),
        built=TAIL_BUILT, crown=CROWN,
    )  # fmt: skip

    def parts(mb, h):
        bells(mb)
        radiator(mb, o, 26.0, 54.0, -1.0, 0.0, h)
        radiator(mb, o, 58.0, 90.0, -1.0, 38.0, h, fold=0.7)
        radiator(mb, o, 26.0, 54.0, 1.0, 96.0, h, fold=0.4)
        # the waist's cage, torn off: two longerons reach on, bent
        mb.rod([(98.0 - o, -25.0, 11.5), (106.0 - o, -26.0, 10.6), (113.0 - o, -27.6, 8.6), (119.0 - o, -28.5, 4.0)], 0.8, "Steel")
        mb.rod([(98.0 - o, 25.0, -3.5), (105.0 - o, 26.5, -4.0), (110.0 - o, 28.0, -5.6), (113.0 - o, 29.0, -8.0)], 0.8, "Steel")

    ob = h.build(parts, extra_cutters=bell_cutters())
    # the drive fin's stump on the roof, its top gone at the first touch (inside the collision's two steps)
    pts = [(30.0, 0.0, 28.0), (54.0, 0.0, 28.0), (52.5, 0.0, 36.6), (47.5, 0.0, 37.0), (45.5, 0.0, 43.8), (34.0, 0.0, 43.8), (33.2, 0.0, 37.0), (30.6, 0.0, 36.4)]
    stump = torn_plate("fin", pts, 1.6, "CabWhite", frame_from((41.0, 0.0, 41.5), (-0.12, 0, 1)), 4.0, 71)
    return join("tail", [ob, stump, h.hoops(HOOPS, HOOP_DEPTH)])


def hold_aft():
    o = 150.0
    h = Hull(
        "hold_aft", 139.0, RING_X, o, torn=((10.0, 21), (3.0, 22)), roll=8.0, scrape=(1.5, 4.0),
        dents=((197.0, 4.0, 20.0, 3.0, 1.4), (160.0, 2.0, 12.0, 3.0, 1.2)), open_top=OPEN_TOP, built=AFT_BUILT,
    )  # fmt: skip

    def parts(mb, h):
        hatch(mb, o, 150.0, 235.0, 22.5, (True, False, False, True, False), h)
        # (the doors where the breach tunnels go in are gone with the plating)
        cargo_door(mb, o, *CARGO_DOORS[1], -1.0, ajar=1.6)
        outrigger(mb, o + 3.0, -1.0, 24.0, True, True)
        collar(mb, (RING_X - 3.0 - o, -29.4, 8.0), (0, -1, 0), 3.6, 3.6)
        # the gantry crane's legs and a length of its rail, the jib gone (it lies in the Ember Field)
        for s in (-1.0, 1.0):
            mb.box((208.0 - o, s * 12.6 - 1.0, 21.6), (212.0 - o, s * 12.6 + 1.0, 29.0 if s < 0 else 25.5), "CraneYellow")
        mb.bar((210.0 - o, -12.6, 28.6), (210.6 - o, 1.5, 27.0), 1.6, "CraneYellow")

    return h.build(parts)


def hold_fore():
    o = 249.0
    h = Hull(
        "hold_fore", 249.0, 346.0, o, torn=((2.0, 31), (11.5, 32)), roll=18.0, pitch=2.5, scrape=(2.5, 5.0),
        dents=((283.0, 2.5, 30.0, 3.0, 1.8), (315.0, 12.0, 16.0, 3.0, 1.2)), open_top=OPEN_TOP, built=FORE_BUILT,
    )  # fmt: skip

    def parts(mb, h):
        hatch(mb, o, 249.0, 334.0, 19.5, (False, True, False, False, False), h)
        cargo_door(mb, o, *CARGO_DOORS[2], -1.0)
        cargo_door(mb, o, *CARGO_DOORS[3], -1.0, ajar=2.2)

    return h.build(parts)


def bow():
    o = 372.0
    h = Hull(
        "bow", 364.0, 480.0, o, torn=((9.0, 41), None), pitch=10.0, scrape=(23.5, 4.0),
        dents=((471.0, 22.0, 9.0, 4.0, 1.8), (476.0, 3.0, 6.0, 5.0, 1.2), (410.0, 23.0, 18.0, 3.0, 1.2)),
        built=BOW_BUILT,
    )  # fmt: skip

    def parts(mb, h):
        P = lambda x, y, z: (x - o, y, z)
        # the fore fins: the port one a stub, the starboard one whole
        fin(mb, [P(392.0, -19.6, 9.0), P(410.0, -19.6, 9.0), P(406.0, -21.2, 8.7), P(395.0, -20.6, 8.8)], 1.0, band=False)
        fin(mb, [P(392.0, 19.6, 9.0), P(410.0, 19.6, 9.0), P(399.0, 29.6, 7.4), P(389.0, 29.6, 7.4)], 1.0)
        # the bridge's glass along the falling top and its shoulders, part gone
        for xa, xb in ((462.6, 465.4), (465.8, 468.6)):
            for j in range(12, 26):
                if rnd(j, xa, 77) < 0.3:
                    continue
                q = [h.point(xa, j, -0.09), h.point(xa, j + 1, -0.09), h.point(xb, j + 1, -0.09), h.point(xb, j, -0.09)]
                c = sum(q, Vector()) / 4.0
                q = [c + (p - c) * 0.86 for p in q]
                mb.poly(q, "Glass" if rnd(j, xa, 78) > 0.25 else "SteelDark", h.ray((xa + xb) * 0.5, j) + Vector((0.3, 0, 0.3)))
        # the brow's house, its windows, the mast's stump
        mb.box(P(437.0, -7.5, 20.2), P(461.0, 7.5, 22.8), "CabWhite")
        mb.box(P(454.0, -7.58, 21.2), P(460.0, 7.58, 22.2), "Glass")
        mb.box(P(461.0, -6.0, 21.2), P(461.08, 6.0, 22.2), "Glass")
        mb.box(P(439.0, -3.0, 22.8), P(448.0, 3.0, 24.0), "HullSeam")
        mb.rod([P(443.0, 0.0, 24.0), P(443.0, 0.2, 27.0), P(441.0, 2.4, 28.6), P(437.5, 4.0, 26.0)], 0.5, "Steel")
        collar(mb, P(418.0, 0.0, 20.0), (0, 0, 1), 3.2, 2.7)
        # the heat-shield chin's seam and the anchor points under the brow
        for s in (-1.0, 1.0):
            mb.box(P(446.0, s * 8.2 - 0.5, 20.3), P(450.0, s * 8.2 + 0.5, 21.1), "SteelDark")

    return h.build(parts)


def neck():
    o = 354.0
    h = Hull(
        "neck", 337.0, 370.0, o, torn=((7.0, 51), (6.0, 52)), roll=34.0, scrape=(3.0, 5.0),
        dents=((354.0, 16.0, 7.0, 5.0, 1.4),), shut=(-13.0, 12.5),
    )  # fmt: skip

    def parts(mb, h):
        collar(mb, (0.2, -13.0, 4.0), (0, -1, 0), 2.0, 3.0)
        # a lifeboat still in its bay, the other bay empty
        mb.box((2.6, -15.8, 1.2), (7.6, -13.1, 5.4), "Funnel")
        mb.box((2.2, -13.3, 0.8), (8.0, -13.0, 5.8), "SteelDark")
        mb.box((-7.4, -13.3, 0.8), (-1.6, -13.0, 5.8), "SteelDark")

    return h.build(parts)


def tank(name, paint, seed, burst=None, dents=()):
    """One of the waist's ball tanks (12.8 m), round its own middle: a thick shell with its girdle and its saddle's
    lugs. `burst`: the direction it split open along."""
    r = 6.4
    mb = Mb()
    bmesh.ops.create_icosphere(mb.bm, subdivisions=3, radius=r)
    outer = list(mb.bm.faces)

    def bent(p):
        for d, depth, wide in dents:
            d = Vector(d).normalized()
            k = clamp((p.normalized().dot(d) - (1.0 - wide)) / wide)
            p = p - p.normalized() * depth * k * k
        return p

    for v in mb.bm.verts:
        v.co = bent(v.co.copy())
    for f in outer:
        c = f.calc_center_median()
        f.material_index = MAT[paint if smooth(c.x / 4.0 + seed, c.y / 4.0, c.z / 4.0) - 0.05 * c.z < 0.5 else "HullScorch"]
    inner = bmesh.ops.duplicate(mb.bm, geom=outer)
    for v in [g for g in inner["geom"] if isinstance(g, bmesh.types.BMVert)]:
        v.co = v.co * ((v.co.length - 0.35) / v.co.length)
    for f in [g for g in inner["geom"] if isinstance(g, bmesh.types.BMFace)]:
        f.normal_flip()
        f.material_index = MAT["HullScorch"]
    ob = mb.finish(name + "_shell")
    if burst is not None:
        d = Vector(burst).normalized()
        cutter = Ragged(frame_from(d * r * 0.25, d, (0.3, 0.9, 0.2)), 5.0, seed, hu=10, hv=10, step=0.9, paint="HullRust").solid(20.0)
        boolean(ob, cutter)
        drop(cutter)
        # the split's lips curl outward
        for v in ob.data.vertices:
            k = clamp((v.co.normalized().dot(d) + 0.15) / 0.6)
            v.co = v.co * (1.0 + 0.22 * k * k * clamp(0.5 + smooth(v.co.x, v.co.y, v.co.z + seed)))
    mb = Mb()
    mb.lathe((-0.55, 0, 0), (1, 0, 0), [(0.0, r + 0.12), (1.1, r + 0.12)], 20, "Funnel", "HullScorch", 0.5,
             (lambda p, dd, th: bent(p)) if dents else None)  # fmt: skip
    for s in (-1.0, 1.0):
        mb.bar((0, s * 4.0, -r * 0.72), (0, s * 6.6, -r * 0.2), 0.9, "Steel")
    mb.bar((0, 0, r * 0.9), (0, 0, r + 1.3), 1.2, "Steel")
    return join(name, [ob, mb.finish(name + "_parts")])


def cage():
    mb = Mb()
    for y, z in ((-7.0, 0.3), (7.0, 0.3), (-7.0, 9.0)):
        pts = [(-15.0 + 30.0 * i / 6.0, y * (1.0 + 0.1 * i / 6.0) + 0.9 * smooth(i * 0.7, y, 1.0), z * (1.0 - 0.2 * i / 6.0) + 0.7 * smooth(i * 0.9, z, 2.0)) for i in range(7)]
        mb.rod(pts, 0.7, "Steel")
    for x in (-14.0, -5.0, 4.0, 13.0):
        mb.bar((x, -7.0, 0.3), (x, 7.0, 0.3), 0.5, "Steel")
        mb.rod([(x, -7.0, 0.3), (x + 0.6, -7.4, 4.6), (x + 2.0, -7.0, 9.0)], 0.5, "HullRust" if x > 0 else "Steel")
    # the fourth longeron broke off and lies across it; a strap of a tank's saddle
    mb.rod([(-11.0, 6.5, 0.6), (-3.0, 3.0, 1.4), (6.0, -4.0, 0.9), (12.0, -9.5, 0.2)], 0.7, "HullRust")
    mb.rod([(4.0, 7.0, 0.3), (4.4, 7.6, 3.0), (5.5, 5.5, 5.2)], 0.5, "Steel")
    return mb.finish("cage")


def ring_arc():
    """The coupling ring's upper arc, standing over the Spine Gap: a heavy frame with torn feet."""
    mb = Mb()
    r = ring_at(RING_X)
    out = outline(r)
    mid = r.mid()

    def at(j, inset, x):
        y, z = out[j % NG]
        d = Vector((y, z - mid))
        d = d * ((d.length - inset) / d.length)
        return Vector((x, d.x, d.y + mid))

    # (two pieces, as the collision has it: the north shoulder between them is gone; skin.rs ARC_GIRTH)
    pairs = list(zip(range(8, 20), range(9, 21))) + list(zip(range(27, 33), range(28, 34)))
    for a, b in pairs:
        c = [at(a, 0.0, -1.1), at(b, 0.0, -1.1), at(b, 2.2, -1.1), at(a, 2.2, -1.1)]
        c += [at(a, 0.0, 1.1), at(b, 0.0, 1.1), at(b, 2.2, 1.1), at(a, 2.2, 1.1)]
        mb.hexa(c, "HullSeam", ["HullSeam", "HullSeam", "CabWhite", "Steel", "SteelDark", "Steel"])
        if a % 2 == 0:
            mb.bar(at(a, -0.3, 0.0), at(b, -0.3, 0.0), 0.6, "Funnel")
        if a % 4 == 1:
            # the sheared bolts' lugs
            mb.box(at(a, 1.0, 1.1) - Vector((0, 0.5, 0.5)), at(a, 1.0, 1.9) + Vector((0, 0.5, 0.5)), "Steel")
    ob = mb.finish("ring_arc", weld=False)
    return ob


def lift_pod_thrown():
    mb = Mb()
    lift_pod(mb, (0, 0, 0), (1, 0, 0), True, dent=9.0)
    # what is left of its outrigger
    mb.rod([(0.0, -4.4, 0.5), (0.8, -8.0, 1.8), (2.4, -10.0, 0.4)], 1.6, "HullSeam")
    mb.rod([(-3.0, -4.4, 0.0), (-2.0, -7.0, -0.6)], 0.8, "Steel")
    return mb.finish("lift_pod")


PIECES = {
    "tail": tail,
    "hold_aft": hold_aft,
    "hold_fore": hold_fore,
    "bow": bow,
    "neck": neck,
    "lift_pod": lift_pod_thrown,
    "tank_whole": lambda: tank("tank_whole", "HullSoot", 3, dents=(((0.2, -0.5, -0.8), 1.3, 0.35),)),
    "tank_burst": lambda: tank("tank_burst", "HullSoot", 5, burst=(-0.8, 0.5, 0.45), dents=(((0.6, 0.3, -0.7), 1.0, 0.3),)),
    "tank_dome": lambda: tank("tank_dome", "CabWhite", 8, dents=(((0.5, 0.6, 0.6), 1.6, 0.4),)),
    "cage": cage,
    "ring_arc": ring_arc,
}


# ---------------------------------------------------------------------------------------------------------------
def clean(ob):
    """Welds nothing, drops faces with no area, and reports the triangle count."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=1e-5)
    bmesh.ops.triangulate(bm, faces=bm.faces)
    dead = [f for f in bm.faces if f.calc_area() < 1e-7]
    if dead:
        bmesh.ops.delete(bm, geom=dead, context="FACES")
    n = len(bm.faces)
    bm.to_mesh(ob.data)
    bm.free()
    for p in ob.data.polygons:
        p.use_smooth = False
    return n


def render(out_dir, obs):
    """Look renders of each piece in its own frame (Cycles on the CPU: flat paints under a sun; not the game's
    renderer, which adds the cel bands and the ink)."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 24
    scene.cycles.max_bounces = 2
    try:
        scene.cycles.use_denoising = True
    except Exception:
        pass
    scene.render.resolution_x, scene.render.resolution_y = 1600, 900
    scene.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("w")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.55, 0.68, 0.85, 1.0)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.9
    scene.world = world
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 3.5
    sun.data.angle = math.radians(2.0)
    sun.rotation_euler = (math.radians(52), 0.0, math.radians(35))
    scene.collection.objects.link(sun)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.clip_start, cam.data.clip_end = 0.5, 4000.0
    cam.data.lens = 40
    scene.collection.objects.link(cam)
    scene.camera = cam
    os.makedirs(out_dir, exist_ok=True)
    for ob in obs:
        for other in obs:
            other.hide_render = other is not ob
        pts = [Vector(c) for c in ob.bound_box]
        c = sum(pts, Vector()) / 8.0
        size = max((p - c).length for p in pts)
        for view, d in (("fore", Vector((1.0, -0.75, 0.45))), ("aft", Vector((-1.0, 0.8, 0.4)))):
            eye = c + d.normalized() * size * 2.1
            cam.location = eye
            cam.rotation_euler = (c - eye).to_track_quat("-Z", "Y").to_euler()
            scene.render.filepath = os.path.join(out_dir, f"{ob.name}_{view}.png")
            bpy.ops.render.render(write_still=True)
    for other in obs:
        other.hide_render = False


def main():
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else sys.argv[1:]
    opts = {"--out": os.path.join(GAME, "assets", "maps", "hullfall", "wreck.glb"), "--render": None, "--only": None}
    for i in range(0, len(argv) - 1, 2):
        opts[argv[i]] = argv[i + 1]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    names = opts["--only"].split(",") if opts["--only"] else list(PIECES)
    obs, total = [], 0
    for n in names:
        ob = PIECES[n]()
        ob.name = n
        ob.data.name = n
        tris = clean(ob)
        total += tris
        print(f"{n}: {tris} triangles")
        obs.append(ob)
    print(f"all: {total} triangles")
    if opts["--render"]:
        render(opts["--render"], obs)
    if not opts["--only"]:
        for ob in bpy.context.scene.objects:
            ob.select_set(ob in obs)
        os.makedirs(os.path.dirname(opts["--out"]), exist_ok=True)
        bpy.ops.export_scene.gltf(
            filepath=opts["--out"], export_format="GLB", use_selection=True, export_yup=True, export_apply=False,
            export_normals=False, export_texcoords=False, export_materials="EXPORT", export_animations=False,
            export_cameras=False, export_lights=False, export_extras=False,
        )  # fmt: skip
        print("wrote", opts["--out"], os.path.getsize(opts["--out"]), "bytes")


if __name__ == "__main__":
    main()
