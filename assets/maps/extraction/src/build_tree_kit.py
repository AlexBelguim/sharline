"""The extraction map's reusable tree kit, grown procedurally in Blender.

    blender -b --factory-startup -P build_tree_kit.py -- [--no-render]

Each variant in tree_species.json is grown from its species' habit (code below): a trunk, primary limbs that fork
into branches and twigs, leaf clumps at the twig ends (so the crown breaks into clumps with sky between them),
lean and asymmetry, and for the abandoned world some dead limbs, broken tops and a dead snag. Habits:
- oak: short heavy trunk, two low near-horizontal limbs and a broad spreading crown of forking limbs;
- poplar: straight trunk to the top, many short upswept branches, a tall narrow column of clumps;
- birch: slender leaning white trunk, limbs that rise then droop, hanging twigs with small hanging clumps;
- pine: a bare trunk with dead stubs, then tiers of near-flat branches carrying flat-topped clumps;
- apple: a short twisted trunk, crooked limbs, a low irregular crown;
- hawthorn and hazel: multi-stem shrubs (crooked and dense / a straight fan).

Meshes per variant (trunk base at the origin, Z up):
- <id>_LOD0: bark tubes (atlas bark strips) and small dark clump cores;
- <id>_LEAVES: the near leaf cards, built the way the game's foliage system builds a hedge's shell (card sizes,
  tilt, bent normals from the clump's volume mixed with the card and a small sphere, AO by depth and underside,
  value/hue jitter) and UV'd into the game's own hedge-card sheet (textures/foliage/hedge_cards.png), with vertex
  colour = tint x AO and alpha = sway weight. The game draws them with the foliage system's material, so trees
  share the hedges' leaf look, lighting and wind;
- <id>_LOD1: fewer limbs, fewer and bigger cards, one material (the tree atlas: bark strips plus a copy of the
  hedge cards);
- <id>_IMP: three crossed impostor quads showing an orthographic render of LOD0 (tree_impostors.png).
Writes game/assets/maps/extraction/trees/tree_kit.glb, trees/species.json (LOD distances, triangle counts, trunk
and canopy collision sizes), textures/tree_impostors.png and renders/tree_kit_lineup.jpg.
"""
import json
import math
import os
import random
import sys

import bpy
import numpy as np
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
SPEC = json.load(open(os.path.join(HERE, "tree_species.json"), encoding="utf-8"))
GAME = os.path.join(ROOT, "game", "assets", "maps", "extraction")
ATLAS = os.path.join(GAME, "textures", "tree_atlas.png")
HEDGE_CARDS = os.path.join(ROOT, "game", "assets", "textures", "foliage", "hedge_cards.png")
HEDGE_TINT = (0.8, 0.74, 0.7)          # foliage.ron hedge.tint: the foliage material's base colour
IMP_ATLAS = os.path.join(GAME, "textures", "tree_impostors.png")
OUT_GLB = os.path.join(GAME, "trees", "tree_kit.glb")
OUT_INFO = os.path.join(GAME, "trees", "species.json")
RENDERS = os.path.join(HERE, "..", "renders")
WORK = os.path.join(HERE, "..", "_work", "impostors")
ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
IMP_CELL = 512
GOLDEN = math.pi * (3.0 - math.sqrt(5.0))
UP = Vector((0.0, 0.0, 1.0))
CELL_INSET = 0.004                     # foliage.rs CELL_INSET


# ------------------------------------------------------------------ mesh builder
class MB:
    """Accumulates polygons with per-corner UV, colour (RGBA) and normal."""

    def __init__(self):
        self.verts, self.faces, self.uv, self.col, self.nrm = [], [], [], [], []

    def face(self, pts, uvs, cols, nrms):
        base = len(self.verts)
        self.verts.extend(pts)
        self.faces.append(list(range(base, base + len(pts))))
        self.uv.extend(uvs)
        self.col.extend(cols)
        self.nrm.extend(nrms)

    def tris(self):
        return sum(len(f) - 2 for f in self.faces)

    def to_object(self, name, mat):
        me = bpy.data.meshes.new(name)
        me.from_pydata([tuple(v) for v in self.verts], [], self.faces)
        me.update()
        uv = me.uv_layers.new(name="UVMap")
        uv.data.foreach_set("uv", np.asarray(self.uv, np.float32).ravel())
        ca = me.color_attributes.new(name="Col", type="FLOAT_COLOR", domain="CORNER")
        ca.data.foreach_set("color", np.asarray(self.col, np.float32).ravel())
        me.normals_split_custom_set([tuple(n) for n in self.nrm])
        me.materials.append(mat)
        ob = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(ob)
        return ob


def rgba(c, a=1.0):
    return (min(1.0, c[0]), min(1.0, c[1]), min(1.0, c[2]), a)


def mul(c, k):
    return (c[0] * k, c[1] * k, c[2] * k)


def frame(t):
    a = UP if abs(t.z) < 0.95 else Vector((1.0, 0.0, 0.0))
    u = t.cross(a).normalized()
    return u, t.cross(u).normalized()


def tube(mb, pts, radii, sides, strip, v_len, col):
    """A tapered tube along `pts` with bark strip `strip` of the tree atlas (u across, v along, no wrap)."""
    n = len(pts)
    rings = []
    for k in range(n):
        t = (pts[min(k + 1, n - 1)] - pts[max(k - 1, 0)]).normalized()
        u, w = frame(t)
        ring = []
        for j in range(sides + 1):
            a = 2 * math.pi * j / sides
            d = u * math.cos(a) + w * math.sin(a)
            ring.append((pts[k] + d * radii[k], d))
        rings.append(ring)
    length = [0.0]
    for k in range(1, n):
        length.append(length[-1] + (pts[k] - pts[k - 1]).length)
    u0, u1 = strip * 0.125 + 0.003, (strip + 1) * 0.125 - 0.003

    def v(k):
        return 0.003 + 0.494 * min(1.0, length[k] / v_len)

    for k in range(n - 1):
        for j in range(sides):
            (p00, n00), (p01, n01) = rings[k][j], rings[k][j + 1]
            (p10, n10), (p11, n11) = rings[k + 1][j], rings[k + 1][j + 1]
            ua, ub = u0 + (u1 - u0) * j / sides, u0 + (u1 - u0) * (j + 1) / sides
            mb.face([p00, p01, p11, p10], [(ua, v(k)), (ub, v(k)), (ub, v(k + 1)), (ua, v(k + 1))], [rgba(col)] * 4,
                    [n00, n01, n11, n10])
    # close the tip
    tip = pts[-1] + (pts[-1] - pts[-2]).normalized() * radii[-1]
    for j in range(sides):
        (p0, n0), (p1, n1) = rings[-1][j], rings[-1][j + 1]
        mb.face([p0, p1, tip], [(u0, 0.49), (u1, 0.49), ((u0 + u1) / 2, 0.497)], [rgba(col)] * 3, [n0, n1, (n0 + n1).normalized()])


def ellipsoid(mb, c, r, segs, rings, col):
    u0, u1 = 0.75 + 0.003, 0.875 - 0.003
    grid = []
    for i in range(rings + 1):
        th = math.pi * i / rings
        row = []
        for j in range(segs + 1):
            ph = 2 * math.pi * j / segs
            d = Vector((math.sin(th) * math.cos(ph), math.sin(th) * math.sin(ph), math.cos(th)))
            p = c + Vector((d.x * r.x, d.y * r.y, d.z * r.z))
            nn = Vector((d.x / r.x, d.y / r.y, d.z / r.z)).normalized()
            row.append((p, nn, (u0 + (u1 - u0) * j / segs, 0.003 + 0.494 * i / rings)))
        grid.append(row)
    for i in range(rings):
        for j in range(segs):
            a, b, cc, d = grid[i][j], grid[i][j + 1], grid[i + 1][j + 1], grid[i + 1][j]
            mb.face([a[0], d[0], cc[0], b[0]], [a[2], d[2], cc[2], b[2]],
                    [rgba(mul(col, 0.8 + 0.2 * q[1].z)) for q in (a, d, cc, b)], [a[1], d[1], cc[1], b[1]])


def hedge_cell(i):
    """foliage.rs cell_uv for the 4 x 4 hedge-card sheet, in Blender UV space (v up): (u0, v_bottom, du, dv)."""
    col, row = i % 4, (i // 4) % 4
    size = 0.25
    u0 = col * size + size * CELL_INSET
    v_top_bevy = row * size + size * CELL_INSET
    d = size * (1.0 - 2.0 * CELL_INSET)
    return u0, 1.0 - (v_top_bevy + d), d, d


# ------------------------------------------------------------------ growth
class Limb:
    def __init__(self, pts, radii, depth, dead):
        self.pts, self.radii, self.depth, self.dead = pts, radii, depth, dead


class Clump:
    def __init__(self, c, r):
        self.c, self.r = c, r


class Tree:
    def __init__(self, var):
        self.v = var
        self.rng = random.Random(var["seed"])
        self.limbs, self.clumps = [], []
        self.shrub = var.get("shrub", False)
        getattr(self, "grow_" + var["species"])()
        if not self.clumps and not var.get("snag"):
            raise ValueError(var["id"] + " grew no leaves")

    # -- helpers
    def curve(self, start, direction, length, segs, bend=0.0, wobble=0.04, droop=0.0):
        """Points along a gently bending branch: each step turns toward up by `bend` (or down by `droop`) and
        wobbles a little."""
        r = self.rng
        d = direction.normalized()
        pts = [start.copy()]
        step = length / segs
        for k in range(segs):
            d = (d + UP * bend - UP * droop * (k / max(segs - 1, 1)) + Vector((r.gauss(0, wobble), r.gauss(0, wobble),
                                                                                 r.gauss(0, wobble)))).normalized()
            pts.append(pts[-1] + d * step)
        return pts

    @staticmethod
    def taper(r0, r1, n):
        return [r0 + (r1 - r0) * (k / max(n - 1, 1)) ** 0.8 for k in range(n)]

    @staticmethod
    def at(pts, f):
        """Point and direction at fraction f along a polyline."""
        L = [0.0]
        for k in range(1, len(pts)):
            L.append(L[-1] + (pts[k] - pts[k - 1]).length)
        target = f * L[-1]
        for k in range(1, len(pts)):
            if L[k] >= target:
                t = (target - L[k - 1]) / max(L[k] - L[k - 1], 1e-9)
                return pts[k - 1].lerp(pts[k], t), (pts[k] - pts[k - 1]).normalized(), k
        return pts[-1], (pts[-1] - pts[-2]).normalized(), len(pts) - 1

    def away(self, d, angle, az=None):
        """A direction `angle` (rad) away from `d`, around a random (or given) azimuth."""
        u, w = frame(d)
        a = self.rng.uniform(0, 2 * math.pi) if az is None else az
        side = u * math.cos(a) + w * math.sin(a)
        return (d * math.cos(angle) + side * math.sin(angle)).normalized()

    def limb(self, pts, r0, r1, depth, dead=False):
        lm = Limb(pts, self.taper(r0, r1, len(pts)), depth, dead)
        self.limbs.append(lm)
        return lm

    def clump(self, c, r, shape=(1.0, 1.0, 0.8)):
        rr = Vector((r * shape[0] * self.rng.uniform(0.9, 1.1), r * shape[1] * self.rng.uniform(0.9, 1.1), r * shape[2]))
        self.clumps.append(Clump(c, rr))

    def fork(self, parent, depth, max_depth, angle, child_len, n_children, clump_r, shape, length, bend=0.06,
             droop=0.0, dead=False, twig_clumps=True):
        """Children along `parent`, recursively; clumps at the tips of the last level."""
        r = self.rng
        if depth >= max_depth:
            if not dead:
                self.clump(parent.pts[-1], clump_r * r.uniform(0.8, 1.15), shape)
            return
        kids = n_children[depth] if isinstance(n_children, (list, tuple)) else n_children
        for k in range(kids):
            f = r.uniform(0.45, 0.92) if k else r.uniform(0.75, 0.95)
            p, d, i = self.at(parent.pts, f)
            base_r = parent.radii[min(i, len(parent.radii) - 1)]
            cd = self.away(d, r.uniform(angle * 0.7, angle * 1.2))
            if cd.z < -0.2 and droop == 0.0:
                cd = (cd + UP * 0.4).normalized()
            L = length * child_len * r.uniform(0.75, 1.1)
            pts = self.curve(p, cd, L, max(3, int(L / 0.9)), bend, 0.06, droop)
            child = self.limb(pts, base_r * 0.72, 0.022, parent.depth + 1, dead)
            self.fork(child, depth + 1, max_depth, angle, child_len, n_children, clump_r, shape, L, bend, droop, dead,
                      twig_clumps)
        if twig_clumps and not dead and depth >= max_depth - 1 and r.random() < 0.5:
            self.clump(parent.pts[-1], clump_r * r.uniform(0.75, 1.05), shape)

    def lean(self):
        a = self.rng.uniform(0, 2 * math.pi)
        return Vector((math.cos(a), math.sin(a), 0.0)) * self.v["lean"]

    # -- habits
    def grow_oak(self, snag=False):
        r, v = self.rng, self.v
        H, tr = v["height"], v["trunk_r"]
        trunk_h = H * r.uniform(0.24, 0.3)
        trunk = self.limb(self.curve(Vector(), UP + self.lean(), trunk_h, 5, 0.0, 0.03), tr * 1.2, tr * 0.8, 0)
        dead_k = r.randrange(5) if v.get("dead", 0) > 0 else -1
        cr = v.get("clump", [1.5, 2.1])
        az0 = r.uniform(0, 6.28)
        # two heavy low limbs, nearly level, curving up at the end
        for k in range(2):
            p, d, i = self.at(trunk.pts, r.uniform(0.62, 0.85))
            a = az0 + k * math.pi + r.uniform(-0.5, 0.5)
            d = Vector((math.cos(a), math.sin(a), r.uniform(0.15, 0.35))).normalized()
            L = H * r.uniform(0.38, 0.46)
            dead = snag or k == dead_k
            lm = self.limb(self.curve(p, d, L, 7, 0.07, 0.07), trunk.radii[i] * 0.62, 0.03, 1, dead)
            self.fork(lm, 1, 3, math.radians(42), 0.52, [0, 3, 2], r.uniform(*cr), (1.0, 1.0, 0.72), L, 0.08,
                      dead=dead)
        # the crown: three or four limbs from the top of the trunk
        n = r.choice((3, 4))
        for k in range(n):
            a = az0 + math.pi / 2 + k * 2 * math.pi / n + r.uniform(-0.4, 0.4)
            elev = math.radians(r.uniform(28, 55))
            d = Vector((math.cos(a) * math.sin(elev), math.sin(a) * math.sin(elev), math.cos(elev)))
            L = H * r.uniform(0.42, 0.52)
            dead = snag or (k + 2) == dead_k
            if snag and r.random() < 0.5:
                L *= r.uniform(0.4, 0.7)                    # snapped
            lm = self.limb(self.curve(trunk.pts[-1], d, L, 7, 0.05, 0.07), trunk.radii[-1] * 0.7, 0.03, 1, dead)
            self.fork(lm, 1, 3, math.radians(40), 0.55, [0, 3, 2], r.uniform(*cr), (1.0, 1.0, 0.75), L, 0.06,
                      dead=dead)

    def grow_snag(self):
        self.grow_oak(snag=True)

    def grow_poplar(self):
        r, v = self.rng, self.v
        H, tr = v["height"], v["trunk_r"]
        trunk = self.limb(self.curve(Vector(), UP + self.lean() * 0.5, H * 0.97, 14, 0.0, 0.012), tr * 1.15, 0.06, 0)
        cr = v.get("clump", [1.0, 1.35])
        n = int(H / 1.15)
        for k in range(n):
            f = 0.12 + 0.86 * k / n + r.uniform(-0.02, 0.02)
            p, d, i = self.at(trunk.pts, f)
            a = k * GOLDEN * 1.7 + r.uniform(-0.3, 0.3)
            elev = math.radians(r.uniform(14, 28))
            d = Vector((math.cos(a) * math.sin(elev), math.sin(a) * math.sin(elev), math.cos(elev)))
            L = (0.9 + 2.4 * math.sin(math.pi * min(f * 1.05, 1.0)) ** 0.7) * r.uniform(0.8, 1.15)
            lm = self.limb(self.curve(p, d, L, 3, 0.04, 0.04), max(0.05, trunk.radii[i] * 0.4), 0.02, 1)
            if r.random() < 0.85:
                self.clump(lm.pts[-1] + UP * 0.3, r.uniform(*cr), (0.9, 0.9, 1.7))
        self.clump(trunk.pts[-1], cr[1] * 0.9, (0.8, 0.8, 1.6))

    def grow_birch(self):
        r, v = self.rng, self.v
        H, tr = v["height"], v["trunk_r"]
        lean = self.lean()
        trunk = self.limb(self.curve(Vector(), UP + lean, H * 0.95, 12, -0.004, 0.025), tr * 1.15, 0.035, 0)
        cr = v.get("clump", [0.75, 1.1])
        n = r.randint(9, 12)
        dead_k = r.randrange(n) if v.get("dead", 0) > 0 else -1
        for k in range(n):
            f = 0.3 + 0.66 * k / n + r.uniform(-0.03, 0.03)
            p, d, i = self.at(trunk.pts, f)
            a = k * GOLDEN + r.uniform(-0.4, 0.4)
            elev = math.radians(r.uniform(40, 58))
            d = Vector((math.cos(a) * math.sin(elev), math.sin(a) * math.sin(elev), math.cos(elev)))
            L = (3.3 - 1.8 * f) * r.uniform(0.85, 1.15)
            dead = k == dead_k
            lm = self.limb(self.curve(p, d, L, 6, 0.0, 0.05, droop=0.16), max(0.035, trunk.radii[i] * 0.45), 0.018,
                           1, dead)
            # hanging twigs with small hanging clumps
            for j in range(2 if not dead else 1):
                q, dd, _ = self.at(lm.pts, r.uniform(0.55, 0.95))
                hang = (Vector((dd.x, dd.y, 0.0)) * 0.3 + Vector((0, 0, -1.0))).normalized()
                tw = self.limb(self.curve(q, hang, r.uniform(1.0, 1.7), 3, 0.0, 0.03), 0.02, 0.012, 2, dead)
                if not dead:
                    self.clump(tw.pts[-1] + UP * 0.25, r.uniform(*cr), (0.85, 0.85, 1.35))
            if not dead:
                self.clump(lm.pts[-1], r.uniform(*cr), (1.0, 1.0, 1.0))
        self.clump(trunk.pts[-1] + UP * 0.2, cr[0], (0.9, 0.9, 1.3))

    def grow_pine(self):
        r, v = self.rng, self.v
        H, tr = v["height"], v["trunk_r"]
        broken = v.get("broken_top", False)
        top_f = 0.86 if broken else 0.98
        trunk = self.limb(self.curve(Vector(), UP + self.lean(), H * top_f, 14, 0.0, 0.012), tr * 1.15,
                          tr * (0.45 if broken else 0.12), 0)
        # dead stubs on the bare lower trunk
        for k in range(r.randint(2, 4)):
            p, d, i = self.at(trunk.pts, r.uniform(0.18, 0.5))
            a = r.uniform(0, 6.28)
            sd = Vector((math.cos(a), math.sin(a), r.uniform(-0.1, 0.3))).normalized()
            self.limb(self.curve(p, sd, r.uniform(0.5, 1.2), 2, 0.0, 0.05), 0.04, 0.015, 1, True)
        if broken:
            # a snapped, splintered top
            p = trunk.pts[-1]
            for k in range(3):
                a = k * 2.1 + r.uniform(-0.3, 0.3)
                sd = Vector((math.cos(a) * 0.25, math.sin(a) * 0.25, 1.0)).normalized()
                self.limb([p, p + sd * r.uniform(0.4, 0.9)], trunk.radii[-1] * 0.5, 0.01, 1, True)
        cr = v.get("clump", [1.25, 1.7])
        tiers = 6
        for k in range(tiers):
            f = 0.58 + (top_f - 0.62) * k / (tiers - 1)
            if r.random() < 0.18 and 0 < k < tiers - 1:
                continue
            p, d, i = self.at(trunk.pts, f / top_f)
            for j in range(r.randint(2, 4)):
                a = r.uniform(0, 6.28)
                elev = math.radians(r.uniform(72, 98))
                bd = Vector((math.cos(a) * math.sin(elev), math.sin(a) * math.sin(elev), math.cos(elev)))
                L = (3.4 - 2.3 * k / (tiers - 1)) * r.uniform(0.75, 1.2)
                if broken and k == tiers - 1:
                    L *= 0.6
                lm = self.limb(self.curve(p, bd, L, 4, 0.05, 0.05), max(0.04, trunk.radii[i] * 0.35), 0.02, 1)
                self.clump(lm.pts[-1] + UP * 0.25, r.uniform(*cr) * (1.0 - 0.35 * k / tiers), (1.15, 1.15, 0.45))
                if L > 2.2:
                    q, _, _ = self.at(lm.pts, 0.55)
                    self.clump(q + UP * 0.2, r.uniform(*cr) * 0.7, (1.1, 1.1, 0.45))
        if not broken:
            self.clump(trunk.pts[-1] + UP * 0.1, cr[0] * 0.8, (0.85, 0.85, 0.9))

    def grow_apple(self):
        r, v = self.rng, self.v
        H, tr = v["height"], v["trunk_r"]
        trunk = self.limb(self.curve(Vector(), UP + self.lean(), H * 0.27, 4, 0.0, 0.15), tr * 1.25, tr * 0.85, 0)
        cr = v.get("clump", [0.9, 1.25])
        n = r.choice((3, 4))
        for k in range(n):
            a = k * 2 * math.pi / n + r.uniform(-0.5, 0.5)
            elev = math.radians(r.uniform(38, 62))
            d = Vector((math.cos(a) * math.sin(elev), math.sin(a) * math.sin(elev), math.cos(elev)))
            L = H * r.uniform(0.5, 0.62)
            lm = self.limb(self.curve(trunk.pts[-1], d, L, 6, 0.04, 0.2), trunk.radii[-1] * 0.7, 0.025, 1)
            self.fork(lm, 1, 3, math.radians(45), 0.55, [0, 2, 2], r.uniform(*cr), (1.0, 1.0, 0.8), L, 0.06,
                      dead=r.random() < v.get("dead", 0.0))

    def grow_shrub(self):
        r, v = self.rng, self.v
        H = v["height"]
        cr = v.get("clump", [0.7, 1.0])
        fan = v.get("fan", False)
        n = r.randint(6, 9) if fan else r.randint(5, 7)
        for k in range(n):
            a = k * 2 * math.pi / n + r.uniform(-0.4, 0.4)
            elev = math.radians(r.uniform(6, 28) if fan else r.uniform(18, 45))
            d = Vector((math.cos(a) * math.sin(elev), math.sin(a) * math.sin(elev), math.cos(elev)))
            L = H * r.uniform(0.75, 1.0) / max(math.cos(elev), 0.5)
            start = Vector((math.cos(a) * 0.1, math.sin(a) * 0.1, 0.0))
            lm = self.limb(self.curve(start, d, L, 5, 0.02, 0.05 if fan else 0.16), 0.055, 0.015, 1)
            for f in ((0.55, 0.85) if fan else (0.5,)):
                q, _, _ = self.at(lm.pts, f)
                self.clump(q, r.uniform(*cr) * 0.85, (1.0, 1.0, 0.95))
            if not fan:
                self.fork(lm, 1, 2, math.radians(45), 0.45, [0, 2], r.uniform(*cr), (1.0, 1.0, 0.85), L, 0.0)
            else:
                self.clump(lm.pts[-1], r.uniform(*cr), (0.95, 0.95, 1.1))

    # -- meshes
    def crown(self):
        cs = [c.c for c in self.clumps] or [Vector((0, 0, self.v["height"] * 0.6))]
        z0 = min(c.c.z - c.r.z for c in self.clumps) if self.clumps else self.v["height"] * 0.5
        z1 = max(c.c.z + c.r.z for c in self.clumps) if self.clumps else self.v["height"]
        rad = max([(c.c.xy.length + max(c.r.x, c.r.y)) for c in self.clumps] + [0.6])
        return z0, z1, rad, sum(cs, Vector()) / len(cs)

    def bark(self, lod):
        v = self.v
        mb = MB()
        H = max(v["height"], 4.0)
        live = (0.95, 0.95, 0.95)
        dead = (0.72, 0.70, 0.68)
        sides = [8, 6, 4, 3] if lod == 0 else [5, 4, 3, 3]
        for lm in self.limbs:
            if lod == 1 and lm.depth >= 3:
                continue
            if lod == 1 and lm.depth == 2 and lm.radii[0] < 0.035:
                continue
            tube(mb, lm.pts, lm.radii, sides[min(lm.depth, 3)], v["bark"], H, dead if lm.dead else live)
        z0, z1, rad, _ = self.crown()
        for c in self.clumps:
            hf = max(0.0, min(1.0, (c.c.z - z0) / max(z1 - z0, 1e-3)))
            core = mul(v["tint"], 0.28 + 0.12 * hf)
            if lod == 0:
                ellipsoid(mb, c.c, c.r * 0.5, 6, 4, core)
            else:
                ellipsoid(mb, c.c, c.r * 0.62, 5, 3, core)
        return mb

    def cards(self, lod):
        """Leaf cards, the foliage system's way. LOD0: UVs into the hedge-card sheet, alpha = sway weight.
        LOD1: fewer, bigger cards with UVs into the tree atlas's copy of the sheet, alpha 1."""
        v, r = self.v, random.Random(self.v["seed"] * 31 + lod)
        mb = MB()
        tint = v["tint"]
        z0, z1, rad, mid = self.crown()
        cmin, cmax = v["card"]
        density = v["density"] * (1.0 if lod == 0 else 0.26)
        scale = 1.0 if lod == 0 else 1.75
        tilt = math.radians(26.0 * 1.3)
        for cl in self.clumps:
            rr = cl.r
            area = 4.0 * math.pi * ((rr.x * rr.y + rr.y * rr.z + rr.x * rr.z) / 3.0)
            n = max(4, int(area * density))
            hf = max(0.0, min(1.0, (cl.c.z - z0) / max(z1 - z0, 1e-3)))
            # how far inside the crown this clump sits (crown AO): clumps near the middle and low are darker
            out = (cl.c - mid)
            outward = min(1.0, Vector((out.x / max(rad, 1e-3), out.y / max(rad, 1e-3),
                                       out.z / max((z1 - z0) * 0.5, 1e-3))).length)
            crown_ao = 0.55 + 0.25 * outward + 0.2 * hf
            off = r.random() * 6.28
            for k in range(n):
                zz = 1.0 - 2.0 * (k + 0.5) / n
                rho = math.sqrt(max(0.0, 1.0 - zz * zz))
                th = GOLDEN * k + off
                d = Vector((math.cos(th) * rho, math.sin(th) * rho, zz))
                if d.z < -0.6 and r.random() < 0.55:
                    continue
                depth = r.uniform(-0.18, 0.06)                     # poke in / out of the clump's surface
                pos = cl.c + Vector((d.x * rr.x, d.y * rr.y, d.z * rr.z)) * (1.0 + depth)
                nrm = Vector((d.x / rr.x, d.y / rr.y, d.z / rr.z)).normalized()
                # card frame: up along the surface, random roll, a tilt away from the surface
                ref = UP if abs(nrm.z) < 0.9 else Vector((r.uniform(-1, 1), r.uniform(-1, 1), 0.0)).normalized()
                up0 = (ref - nrm * ref.dot(nrm)).normalized()
                roll = r.uniform(-1, 1) * (math.pi if nrm.z > 0.9 else math.radians(30.0))
                up_r = (up0 * math.cos(roll) + nrm.cross(up0) * math.sin(roll)).normalized()
                ax = (up_r * math.cos(r.uniform(0, 6.28)) + nrm.cross(up_r) * math.sin(r.uniform(0, 6.28))).normalized()
                ang = r.uniform(0, tilt)
                card_n = (nrm * math.cos(ang) + ax.cross(nrm) * math.sin(ang)).normalized()
                up = (up_r - card_n * up_r.dot(card_n)).normalized()
                right = card_n.cross(up).normalized()      # corners TL, TR, BR, BL wind outward
                size = r.uniform(cmin, cmax) * scale
                half = size * 0.5
                cell = r.randrange(16)
                flip = r.random() < 0.5
                value = 1.0 + r.uniform(-1, 1) * 0.10
                hue = r.uniform(-1, 1) * 0.06
                jit = (tint[0] * (1 + hue) * value, tint[1] * value, tint[2] * (1 - hue) * value)
                u0, vb, du, dv = hedge_cell(cell)
                if lod == 1:
                    u0, vb, du, dv = u0 * 0.5, 0.5 + vb * 0.5, du * 0.5, dv * 0.5
                clump_c = pos - card_n * half
                pts, uvs, cols, nrms = [], [], [], []
                for sx, sy in ((-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)):
                    p = pos + right * (sx * half) + up * (sy * half)
                    sphere = (p - clump_c).normalized()
                    bent = (nrm * 0.73 + card_n * 0.15 + sphere * 0.12).normalized()
                    u = u0 + du if (sx > 0) != flip else u0
                    vv = vb + dv if sy > 0 else vb
                    rel = p - cl.c
                    inner = Vector((rel.x / rr.x, rel.y / rr.y, rel.z / rr.z)).length
                    ao_depth = 0.45 + 0.55 * min(1.0, max(0.0, (inner - 0.55) / 0.5))
                    under = 0.85 if sphere.z < -0.2 else 1.0
                    ground = 0.7 + 0.3 * min(1.0, p.z / 1.2) if self.shrub else 1.0
                    ao = crown_ao * ao_depth * under * ground
                    sway = max(0.0, min(1.0, 0.25 + 0.75 * min(1.0, p.xy.length / max(rad, 1e-3)) + 0.15 * (inner - 1.0)))
                    pts.append(p)
                    uvs.append((u, vv))
                    cols.append(rgba(mul(jit, ao), sway if lod == 0 else 1.0))
                    nrms.append(bent)
                mb.face(pts, uvs, cols, nrms)
        return mb

    def bounds(self):
        z0, z1, rad, _ = self.crown()
        top = max([max(p.z for p in lm.pts) for lm in self.limbs] + [z1])
        half_w = max([max(p.xy.length for p in lm.pts) for lm in self.limbs] + [rad])
        return half_w, top, z0


# ------------------------------------------------------------------ materials, impostors, export
def textured_material(name, path, tint=(1.0, 1.0, 1.0), clip=True, cull_back=False):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(path, check_existing=True)
    vc = nt.nodes.new("ShaderNodeVertexColor")
    vc.layer_name = "Col"
    mix = nt.nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.blend_type = "MULTIPLY"
    mix.inputs[0].default_value = 1.0
    nt.links.new(tex.outputs["Color"], mix.inputs[6])
    nt.links.new(vc.outputs["Color"], mix.inputs[7])
    tinted = nt.nodes.new("ShaderNodeMix")
    tinted.data_type = "RGBA"
    tinted.blend_type = "MULTIPLY"
    tinted.inputs[0].default_value = 1.0
    tinted.inputs[7].default_value = (*tint, 1.0)
    nt.links.new(mix.outputs[2], tinted.inputs[6])
    nt.links.new(tinted.outputs[2], bsdf.inputs["Base Color"])
    if clip:
        rnd = nt.nodes.new("ShaderNodeMath")
        rnd.operation = "ROUND"
        nt.links.new(tex.outputs["Alpha"], rnd.inputs[0])
        out = rnd.outputs[0]
        if cull_back:
            geo = nt.nodes.new("ShaderNodeNewGeometry")
            inv = nt.nodes.new("ShaderNodeMath")
            inv.operation = "SUBTRACT"
            inv.inputs[0].default_value = 1.0
            nt.links.new(geo.outputs["Backfacing"], inv.inputs[1])
            mm = nt.nodes.new("ShaderNodeMath")
            mm.operation = "MULTIPLY"
            nt.links.new(out, mm.inputs[0])
            nt.links.new(inv.outputs[0], mm.inputs[1])
            out = mm.outputs[0]
        nt.links.new(out, bsdf.inputs["Alpha"])
    bsdf.inputs["Roughness"].default_value = 0.85
    m["phys"] = "foliage_thin"
    return m


def materials():
    return dict(
        bark=textured_material("M_TREE_Atlas", ATLAS),
        leaves=textured_material("M_TREE_Leaves", HEDGE_CARDS, HEDGE_TINT),
    )


def setup_render(res):
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"
    sc.cycles.samples = 32
    sc.cycles.use_denoising = True
    sc.cycles.transparent_max_bounces = 24
    sc.render.film_transparent = True
    sc.render.resolution_x, sc.render.resolution_y = res
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    sc.view_settings.view_transform = "Standard"
    w = bpy.data.worlds.new("TreeWorld")
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    # impostors are captured under even ambient light only (close to albedo x occlusion): the game lights them again
    bg.inputs["Color"].default_value = (1.0, 1.0, 1.0, 1.0)
    bg.inputs["Strength"].default_value = 1.15
    sc.world = w
    sun = bpy.data.lights.new("Sun", "SUN")
    sun.energy = 0.0
    so = bpy.data.objects.new("Sun", sun)
    sc.collection.objects.link(so)
    so.rotation_euler = (math.radians(50), 0, math.radians(-30))
    cam = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
    sc.collection.objects.link(cam)
    sc.camera = cam
    return cam


def bleed(rgba_px):
    """Spread colour into transparent pixels (no dark halos when the impostor is filtered)."""
    a = rgba_px[..., 3:4]
    rgb = rgba_px[..., :3] * (a > 0.02)
    w = (a > 0.02).astype(np.float32)
    for _ in range(12):
        acc = np.zeros_like(rgb)
        wa = np.zeros_like(w)
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                acc += np.roll(np.roll(rgb * w, dy, 0), dx, 1)
                wa += np.roll(np.roll(w, dy, 0), dx, 1)
        fill = (w == 0) & (wa > 0)
        rgb = np.where(fill, acc / np.maximum(wa, 1e-6), rgb)
        w = np.where(fill, 1.0, w)
    out = rgba_px.copy()
    out[..., :3] = rgb
    return out


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for d in (os.path.dirname(OUT_GLB), WORK, RENDERS):
        os.makedirs(d, exist_ok=True)
    mats = materials()
    cam = setup_render((IMP_CELL, IMP_CELL))
    info = []
    for i, var in enumerate(SPEC["variants"]):
        t = Tree(var)
        half_w, top, crown_low = t.bounds()
        size = max(top, 2 * half_w) * 1.04
        bark0, leaves0 = t.bark(0), t.cards(0)
        ob_bark = bark0.to_object(var["id"] + "_LOD0", mats["bark"])
        ob_leaves = leaves0.to_object(var["id"] + "_LEAVES", mats["leaves"]) if leaves0.tris() else None
        path = os.path.join(WORK, var["id"] + ".png")
        if "--no-render" not in ARGS or not os.path.exists(path):
            for ob in bpy.context.scene.objects:
                if ob.type == "MESH":
                    ob.hide_render = ob not in (ob_bark, ob_leaves)
            cam.data.type = "ORTHO"
            cam.data.ortho_scale = size
            cam.location = (0, -60, size * 0.5)
            cam.rotation_euler = (math.radians(90), 0, 0)
            cam.data.clip_end = 200
            bpy.context.scene.render.filepath = path
            bpy.ops.render.render(write_still=True)
        info.append((var, t, size, bark0.tris(), leaves0.tris()))
        print(var["id"], "LOD0 bark", bark0.tris(), "leaves", leaves0.tris(), "clumps", len(t.clumps), "limbs",
              len(t.limbs), flush=True)
    atlas = np.zeros((2048, 2048, 4), np.float32)
    for i, (var, *_rest) in enumerate(info):
        img = bpy.data.images.load(os.path.join(WORK, var["id"] + ".png"))
        px = bleed(np.asarray(img.pixels[:], np.float32).reshape(IMP_CELL, IMP_CELL, 4))
        col, row = i % 4, i // 4
        y0 = 2048 - (row + 1) * IMP_CELL
        atlas[y0:y0 + IMP_CELL, col * IMP_CELL:(col + 1) * IMP_CELL] = px
    im = bpy.data.images.new("tree_impostors", 2048, 2048, alpha=True)
    im.pixels.foreach_set(atlas.ravel())
    im.filepath_raw = IMP_ATLAS
    im.file_format = "PNG"
    im.save()
    imp_mat = textured_material("M_TREE_Impostor", IMP_ATLAS, cull_back=True)
    out_info = dict(about="Generated by assets/maps/extraction/src/build_tree_kit.py from tree_species.json. Meshes: "
                          "<id>_LOD0 (bark and cores) + <id>_LEAVES (leaf cards in the foliage system's hedge-card "
                          "sheet) near, <id>_LOD1 (tree atlas) further, <id>_IMP far.",
                    lod=SPEC["lod"], variants=[])
    for i, (var, t, size, bark_tris, leaf_tris) in enumerate(info):
        lod1 = MB()
        b1, c1 = t.bark(1), t.cards(1)
        for src in (b1, c1):
            base = len(lod1.verts)
            lod1.verts += src.verts
            lod1.faces += [[k + base for k in f] for f in src.faces]
            lod1.uv += src.uv
            lod1.col += src.col
            lod1.nrm += src.nrm
        ob1 = lod1.to_object(var["id"] + "_LOD1", mats["bark"])
        ob1.hide_render = True
        col, row = i % 4, i // 4
        u0, u1 = col * 0.25 + 0.001, (col + 1) * 0.25 - 0.001
        v1, v0 = 1.0 - row * 0.25 - 0.001, 1.0 - (row + 1) * 0.25 + 0.001
        mb = MB()
        for k in range(3):
            a = k * math.pi / 3
            d = Vector((math.cos(a), math.sin(a), 0))
            fn = Vector((-d.y, d.x, 0))
            h = size * 0.5
            p0, p1 = -d * h, d * h
            quad = [p0, p1, p1 + Vector((0, 0, size)), p0 + Vector((0, 0, size))]
            for side, pts, uvs in ((1, quad, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]),
                                   (-1, [quad[1], quad[0], quad[3], quad[2]], [(u1, v0), (u0, v0), (u0, v1), (u1, v1)])):
                n = (fn * side * 0.35 + Vector((0, 0, 0.65))).normalized()
                mb.face(pts, uvs, [(1.0, 1.0, 1.0, 1.0)] * 4, [n] * 4)
        imp = mb.to_object(var["id"] + "_IMP", imp_mat)
        imp.hide_render = True
        half_w, top, crown_low = t.bounds()
        clear = 2.2 if t.shrub else max(2.5, crown_low)
        out_info["variants"].append(dict(
            id=var["id"], species=var["species"], shrub=bool(t.shrub), height=round(top, 2),
            impostor_size=round(size, 3), lod0_tris=bark_tris + leaf_tris, leaves_tris=leaf_tris,
            lod1_tris=lod1.tris(), imp_tris=12, clumps=len(t.clumps), limbs=len(t.limbs),
            collision=dict(
                trunk_r=round(0.0 if t.shrub else var["trunk_r"] * 1.1, 3),
                trunk_h=round(min(clear + 1.0, top * 0.7), 2),
                canopy_r=round(half_w * 0.75, 2),
                canopy_z=[round(0.15 if t.shrub else crown_low + 0.4, 2), round(top * 0.95, 2)],
                canopy_phys="foliage_thin")))
    with open(OUT_INFO, "w", encoding="utf-8", newline="\n") as f:
        json.dump(out_info, f, indent=1)
        f.write("\n")
    bpy.ops.object.select_all(action="DESELECT")
    kit = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    for o in kit:
        o.select_set(True)
    bpy.context.view_layer.objects.active = kit[0]
    bpy.ops.export_scene.gltf(filepath=OUT_GLB, export_format="GLB", use_selection=True, export_yup=True,
                              export_normals=True, export_tangents=True, export_extras=True,
                              export_vertex_color="NAME", export_vertex_color_name="Col",
                              export_all_vertex_colors=False, export_image_format="NONE", export_materials="EXPORT")
    print("wrote", OUT_GLB)
    lineup(info, cam)


def lineup(info, cam):
    """Every variant at LOD0 (bark + leaves), LOD1 and IMP (rows), for review."""
    sc = bpy.context.scene
    for ob in sc.objects:
        if ob.type == "MESH":
            ob.hide_render = True
    x = 0.0
    for var, t, size, *_ in info:
        w = size * 0.75
        x += w * 0.5
        for row, parts in enumerate((("_LOD0", "_LEAVES"), ("_LOD1",), ("_IMP",))):
            for suffix in parts:
                if var["id"] + suffix not in bpy.data.objects:
                    continue
                ob = bpy.data.objects[var["id"] + suffix].copy()
                sc.collection.objects.link(ob)
                ob.hide_render = False
                ob.location = (x, 0, -row * 27.0)
        x += w * 0.5 + 2.0
    sc.render.film_transparent = False
    bpy.data.lights["Sun"].energy = 2.4
    bg = next(n for n in sc.world.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs["Color"].default_value = (0.85, 0.9, 1.0, 1.0)
    bg.inputs["Strength"].default_value = 0.8
    sc.render.resolution_x, sc.render.resolution_y = 2000, 1150
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = max(x + 6, 80)
    cam.location = (x * 0.5, -120, -22)
    cam.rotation_euler = (math.radians(90), 0, 0)
    cam.data.clip_end = 400
    sc.cycles.samples = 28
    sc.render.image_settings.file_format = "JPEG"
    sc.render.image_settings.color_mode = "RGB"
    sc.render.image_settings.quality = 88
    sc.render.filepath = os.path.join(RENDERS, "tree_kit_lineup.jpg")
    bpy.ops.render.render(write_still=True)
    print("lineup", sc.render.filepath)


if __name__ == "__main__":
    main()
