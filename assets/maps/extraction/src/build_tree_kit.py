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
- pollard willow: a short thick bole cut at head height, a knotted head, a fountain of straight leafy whips
  (the ditch-side willow of the Flemish fields).

Meshes per variant (trunk base at the origin, Z up):
- <id>_LOD0: bark tubes (atlas bark strips);
- <id>_LEAVES: the near leaf cards, built the way the game's foliage system builds a hedge's shell (card sizes,
  tilt, bent normals from the clump's volume mixed with the card and a small sphere, AO by depth and underside,
  value/hue jitter) and UV'd into the game's own hedge-card sheet (textures/foliage/hedge_cards.png), with vertex
  colour = tint x AO and alpha = sway weight. The game draws them with the foliage system's material, so trees
  share the hedges' leaf look, lighting and wind;
- <id>_LOD1 (bark: fewer limbs) + <id>_LOD1_LEAVES (fewer, bigger cards on the same leaf sheet and the same
  foliage material as LOD0, on the same crown). Each LOD1 corner's colour, bent normal and sway weight are baked
  from the LOD0 leaf corners around it, so LOD1 has LOD0's colour, value, light and wind: the swap reads as a
  detail change, not another tree;
- <id>_IMP: three crossed impostor quads (each double-faced; the game culls the back face) showing an unlit
  orthographic capture of LOD0: its albedo (texture x vertex colour, so the cards' own AO; every transparent
  pixel's colour filled; tree_impostors.png) and its bent normals in the quad's tangent space
  (tree_impostors_normal.png). The game draws them with the leaves' foliage material, so a far tree is lit as the
  near one is, side by side.
Writes game/assets/maps/extraction/trees/tree_kit.glb, trees/species.json (LOD distances, triangle counts, trunk
and canopy collision sizes), textures/tree_impostors.png, textures/tree_impostors_normal.png and
renders/tree_kit_lineup.jpg, and prints how well LOD1 matches LOD0 (silhouette overlap, cover, mean colour).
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
ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
# `--vibrant`: the TEXTURE STYLE's VIBRANT kit (DIRECTION_LOG 31): the same trees (skeletons, bark, collision), their
# leaf puffs merged into fewer, bigger, rounder clumps carrying bigger painted clump cards with warm light on top
# (tree_species.json "vibrant"), on the vibrant leaf sheet and bark (vibrant_trees.py). It writes
# trees/tree_kit_vibrant.glb and the vibrant impostors; species.json (the game's collision and LODs) stays the
# original kit's.
VIBRANT = "--vibrant" in ARGS
TEX = os.path.join(GAME, "textures_vibrant" if VIBRANT else "textures")
SUFFIX = "_vibrant" if VIBRANT else ""
ATLAS = os.path.join(TEX, "tree_atlas.png")
HEDGE_CARDS = os.path.join(ROOT, "game", "assets", "textures", "foliage", "hedge_cards.png")
TREE_LEAVES = os.path.join(TEX, "tree_leaves.png")         # paint_leaves.py (vibrant_trees.py): per-species leaf cards
HEDGE_TINT = (0.8, 0.74, 0.7)          # foliage.ron hedge.tint: the foliage material's base colour
IMP_ATLAS = os.path.join(TEX, "tree_impostors.png")
IMP_NORMALS = os.path.join(TEX, "tree_impostors_normal.png")
LOD1_CARD_SCALE = 2.2                  # LOD1 cards are this much bigger than LOD0's, and 1 / scale^2 as many
LOD1_SINK = 0.3                        # ...and sit this share of their extra half-size deeper, so the crown keeps its size
HEDGE_CORE = os.path.join(ROOT, "game", "assets", "textures", "showhome", "hedge_leaves.png")
MEADOW = os.path.join(TEX, "meadow.png")
OUT_GLB = os.path.join(GAME, "trees", f"tree_kit{SUFFIX}.glb")
OUT_INFO = os.path.join(GAME, "trees", "species.json")
RENDERS = os.path.join(HERE, "..", "renders")
WORK = os.path.join(HERE, "..", "_work", f"impostors{SUFFIX}")


def variant_spec(var):
    """A variant as this build grows it: the vibrant build lays tree_species.json's "vibrant" numbers (its defaults,
    then the species', then the variant's) over the variant's leaf look; the growth numbers stay the original's."""
    if not VIBRANT:
        return var
    vib = SPEC["vibrant"]
    out = dict(var)
    for layer in (vib["defaults"], vib["species"].get(var["species"], {}), vib["variants"].get(var["id"], {})):
        out.update(layer)
    return out
IMP_CELL = 512                         # capture size; shrunk 2x into the atlas
IMP_PLANES = 3                         # crossed quads per impostor, each with its own captured view
IMP_GRID = 8                           # atlas cells per side: 8 x 8 cells of 256 px
IMP_ATLAS_PX = 2048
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


def rand_dir(r):
    """A uniformly random unit vector."""
    z = r.uniform(-1.0, 1.0)
    a = r.uniform(0.0, 2.0 * math.pi)
    s = math.sqrt(max(0.0, 1.0 - z * z))
    return Vector((s * math.cos(a), s * math.sin(a), z))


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


# ------------------------------------------------------------------ growth: space colonization
def smoothstep(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def unit(v):
    n = np.linalg.norm(v, axis=-1, keepdims=True)
    return v / np.maximum(n, 1e-9)


def lumps(rng, lo, hi, n, size):
    """A lumpy field over the box lo..hi (a sum of random Gaussian blobs). Attraction points are kept where it is
    high, so a crown grows in masses of different sizes with small gaps between them."""
    c = lo + rng.random((n, 3)) * (hi - lo)
    s = size * rng.uniform(0.6, 1.5, n)
    a = rng.uniform(0.6, 1.4, n)

    def f(p):
        d2 = ((p[:, None, :] - c[None]) ** 2).sum(-1)
        return (a[None] * np.exp(-d2 / (s[None] ** 2))).sum(-1)
    return f


def sample(rng, n, inside, lo, hi, field=None, floor=0.2):
    """n points spread uniformly where inside(p), thinned by `field` (kept with probability floor + field)."""
    out, total = [], 0
    for _ in range(200):
        p = lo + rng.random((max(n, 64) * 4, 3)) * (hi - lo)
        p = p[inside(p)]
        if field is not None and len(p):
            p = p[rng.random(len(p)) < np.clip(floor + field(p), 0.0, 1.0)]
        out.append(p)
        total += len(p)
        if total >= n:
            break
    return np.concatenate(out)[:n]


def thin(points, spacing, rng):
    """A Poisson-disc subset of `points` (indices), at least `spacing` apart."""
    order = rng.permutation(len(points))
    grid, keep = {}, []
    s2 = spacing * spacing
    for i in order:
        p = points[i]
        k = tuple((p // spacing).astype(int))
        ok = True
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for dz in (-1, 0, 1):
                    for j in grid.get((k[0] + dx, k[1] + dy, k[2] + dz), ()):
                        if ((points[j] - p) ** 2).sum() < s2:
                            ok = False
                            break
                    if not ok:
                        break
                if not ok:
                    break
            if not ok:
                break
        if ok:
            grid.setdefault(k, []).append(i)
            keep.append(i)
    return np.array(sorted(keep), int)


class Tree:
    """A tree grown by space colonization (Runions, Lane and Prusinkiewicz 2007). Attraction points fill the
    species' crown envelope (thinned by a lumpy field, so the crown has masses and gaps); every step, each point
    pulls the branch node nearest to it (within `di`), each pulled node grows one segment of length `D` toward the
    mean of its points (bent by the species' tropism), and points closer than `dk` to a node are used up. The
    branches then thicken by the pipe rule (r^k of a node = the sum over its children, k = 2.4, a little more per
    segment so limbs taper between forks), scaled so the trunk has the species' radius. Leaves are puffs on the
    outer twigs (the last `leaf_len` metres before each tip), so the foliage follows the branches as one canopy."""

    MAXN = 30000

    def __init__(self, var):
        self.v = var
        self.rng = np.random.default_rng(var["seed"])
        self.shrub = bool(var.get("shrub", False))
        self.pos = np.zeros((self.MAXN, 3))
        self.parent = np.full(self.MAXN, -1, int)
        self.active = np.zeros(self.MAXN, bool)
        self.dead = np.zeros(self.MAXN, bool)
        self.n = 0
        self.trunk_top = 0
        getattr(self, "grow_" + var["species"])()
        self.finish()
        self.puff_tone = np.ones((len(self.puff_c), 3))
        if VIBRANT and len(self.puff_c) and "clump" in var:
            self.clump()

    # -- building blocks
    def node(self, p, parent, active=False, dead=False):
        i = self.n
        self.pos[i] = p
        self.parent[i] = parent
        self.active[i] = active
        self.dead[i] = dead
        self.n += 1
        return i

    def chain(self, start, direction, length, step, parent, wobble=0.02, bend=None, active=None):
        """Prebuilt nodes from `start` along `direction` (a trunk or a stem); active(z) says which may sprout."""
        d = unit(np.asarray(direction, float))
        p = np.asarray(start, float)
        i = parent
        if parent == -1:
            # a trunk or stem starts 0.6 m below the ground, so it sinks into any slope instead of standing on it
            i = self.node(p - [0.0, 0.0, 0.6], -1)
            i = self.node(p, i)
        for k in range(max(1, int(round(length / step)))):
            d = unit(d + self.rng.normal(0, wobble, 3) + (bend if bend is not None else 0.0))
            p = p + d * step
            i = self.node(p, i, active(p[2]) if active else False)
        return i

    def lean(self):
        a = self.rng.uniform(0, 2 * math.pi)
        return np.array([math.cos(a), math.sin(a), 0.0]) * self.v.get("lean", 0.0)

    def colonize(self, attr, D, di, dk, steer, max_iter=700):
        n0 = self.n
        P = len(attr)
        best_d = np.full(P, np.inf)
        best_i = np.full(P, -1, int)
        kid_dirs = {}

        def update(lo):
            idx = np.nonzero(self.active[lo:self.n])[0] + lo
            for c0 in range(0, len(idx), 2048):
                sl = idx[c0:c0 + 2048]
                d = np.linalg.norm(attr[:, None, :] - self.pos[sl][None], axis=-1)
                j = d.argmin(1)
                dm = d[np.arange(P), j]
                better = dm < best_d
                best_d[better] = dm[better]
                best_i[better] = sl[j[better]]

        update(0)
        alive = np.ones(P, bool)
        for _ in range(max_iter):
            alive &= best_d > dk
            infl = alive & (best_d < di)
            if not infl.any() or self.n > self.MAXN - 600:
                break
            nodes = best_i[infl]
            vec = unit(attr[infl] - self.pos[nodes])
            acc = np.zeros((self.n, 3))
            cnt = np.zeros(self.n)
            np.add.at(acc, nodes, vec)
            np.add.at(cnt, nodes, 1.0)
            start = self.n
            for g in np.nonzero(cnt)[0]:
                d = acc[g]
                if np.linalg.norm(d) < 0.2 * cnt[g]:
                    d = vec[nodes == g][0]                  # pulled from all sides: toward one of them
                d = steer(self.pos[g], unit(d) + self.rng.normal(0, 0.06, 3))
                if any(float(np.dot(d, c)) > 0.985 for c in kid_dirs.get(g, ())):
                    continue
                kid_dirs.setdefault(g, []).append(d)
                self.node(self.pos[g] + d * D, g, True, bool(self.dead[g]))
            if self.n == start:
                break
            update(start)
        return self.n - n0

    # -- habits (all lengths in metres; H = height, W = crown width)
    def grow_oak(self, snag=False):
        v, r = self.v, self.rng
        H, W, clear = v["height"], v["crown_w"], v["clear"]
        # the bole runs on into the crown (decurrent): limbs leave it at different heights, the leader wanders
        bole = clear + (H - clear) * v.get("bole", 0.35)
        self.chain((0, 0, 0), np.array([0, 0, 1.0]) + self.lean(), bole, 0.42, -1, 0.035,
                   active=lambda z: z > clear - 0.2)
        zc = clear + (H - clear) * 0.42
        rx, rz = W * 0.5, (H - clear) * 0.5
        c = np.array([0.0, 0.0, zc]) + self.lean() * 2.0
        lo, hi = c - [rx * 1.35, rx * 1.35, rz * 1.35], c + [rx * 1.35, rx * 1.35, rz * 1.35]
        lobes = [(unit(r.normal(0, 1, 3)[None])[0] * [1, 1, 0.5], r.uniform(0.15, 0.4)) for _ in range(6)]

        def inside(p):
            q = (p - c) / [rx, rx, rz]
            q[:, 2] = np.where(q[:, 2] < 0, q[:, 2] * 1.3, q[:, 2])        # a flatter underside: a dome
            dirs = unit(q)
            reach = 0.85 + sum(a * np.clip(dirs @ unit(b[None])[0], 0, 1) ** 3 for b, a in lobes)
            return (np.linalg.norm(q, axis=1) <= reach) & (p[:, 2] > clear + 0.6)
        field = lumps(r, lo, hi, 9, W * 0.2)
        attr = sample(r, v.get("points", 1400), inside, lo, hi, field, 0.05)
        up = v.get("up", 0.06)
        # two passes: a few far points first grow the scaffold (4-6 heavy limbs that leave the bole at different
        # heights and spread under the crown), then the full cloud grows the branches and twigs off every node
        n_limbs = int(r.integers(4, 7))
        shell = attr[np.argsort(-np.linalg.norm((attr - c) / [rx, rx, rz], axis=1))[:max(40, len(attr) // 6)]]
        scaffold = shell[thin(shell, W * 0.32, r)][:n_limbs * 2]
        self.colonize(scaffold, 0.5, W * 1.2, W * 0.16, lambda p, d: unit(d + np.array([0, 0, up + 0.12])))
        self.active[:self.n] = True
        self.colonize(attr, 0.4, v.get("di", 6.0), v.get("dk", 1.2),
                      lambda p, d: unit(d + np.array([0, 0, up])))
        if snag:
            self.kill(1.0)
            self.snap(0.45)
        elif r.random() < v.get("dead", 0.0):
            self.kill_limb()

    def grow_beech(self):
        self.grow_oak()

    def grow_snag(self):
        self.grow_oak(snag=True)

    def grow_poplar(self):
        v, r = self.v, self.rng
        H, W, clear = v["height"], v["crown_w"], v["clear"]
        self.chain((0, 0, 0), np.array([0, 0, 1.0]) + self.lean() * 0.5, H * 0.94, 0.45, -1, 0.012,
                   active=lambda z: z > clear)
        zc, rz, rx = (clear + H) * 0.5, (H - clear) * 0.5, W * 0.5

        def inside(p):
            t = (p[:, 2] - zc) / rz
            prof = rx * np.sqrt(np.clip(1.0 - t * t, 0.0, 1.0)) ** 0.7
            return np.hypot(p[:, 0], p[:, 1]) <= prof
        lo, hi = np.array([-rx, -rx, clear]), np.array([rx, rx, H])
        attr = sample(r, v.get("points", 1100), inside, lo, hi, lumps(r, lo, hi, 18, 1.4), 0.15)
        self.colonize(attr, 0.38, v.get("di", 3.0), v.get("dk", 0.85),
                      lambda p, d: unit(d + np.array([0, 0, 0.55])))

    def grow_birch(self):
        v, r = self.v, self.rng
        H, W, clear = v["height"], v["crown_w"], v["clear"]
        lean = self.lean()
        self.chain((0, 0, 0), np.array([0, 0, 1.0]) + lean, H * 0.9, 0.4, -1, 0.02,
                   bend=np.array([0, 0, -0.004]), active=lambda z: z > clear)
        zc, rz, rx = (clear + H) * 0.5, (H - clear) * 0.55, W * 0.5
        c = np.array([0.0, 0.0, zc]) + lean * (zc * 0.9)

        def inside(p):
            return (((p - c) / [rx, rx, rz]) ** 2).sum(1) <= 1.0
        lo, hi = c - [rx, rx, rz], c + [rx, rx, rz]
        attr = sample(r, v.get("points", 1000), inside, lo, hi, lumps(r, lo, hi, 14, W * 0.15), 0.15)

        def steer(p, d):
            out = min(1.0, math.hypot(p[0] - c[0], p[1] - c[1]) / rx)
            return unit(d + np.array([0, 0, 0.12 - 0.55 * out * out]))     # tips droop
        self.colonize(attr, 0.36, v.get("di", 4.0), v.get("dk", 0.95), steer)
        if r.random() < v.get("dead", 0.0):
            self.kill_limb()

    def grow_pine(self):
        v, r = self.v, self.rng
        H, W = v["height"], v["crown_w"]
        crown = v.get("crown_frac", 0.4)
        broken = v.get("broken_top", False)
        base = H * (1.0 - crown)
        top_z = H * (0.86 if broken else 0.97)
        whorls = []
        z = base
        while z < top_z - 0.6:
            whorls.append(z)
            z += r.uniform(0.75, 1.05)
        self.chain((0, 0, 0), np.array([0, 0, 1.0]) + self.lean(), top_z, 0.4, -1, 0.01,
                   active=lambda zz: any(abs(zz - w) < 0.21 for w in whorls))
        self.trunk_top = self.n - 1
        # tiers of needle masses: flat discs at the whorls, widest a third of the way up the crown
        pts = []
        for w in whorls:
            t = (w - base) / max(top_z - base, 1e-3)
            rad = W * 0.5 * (0.55 + 0.45 * math.sin(math.pi * min(1.0, 0.25 + t * 0.95))) * (1.0 - 0.55 * t ** 2)
            if broken and t > 0.85:
                rad *= 0.6
            m = int(v.get("points", 1100) * (rad / (W * 0.5)) ** 2 / max(len(whorls), 1) * 1.6)
            a = r.uniform(0, 2 * math.pi, m)
            q = rad * np.sqrt(r.uniform(0.08, 1.0, m))
            pts.append(np.column_stack([q * np.cos(a), q * np.sin(a), w + 0.25 + r.normal(0, 0.22, m)]))
        attr = np.concatenate(pts)
        self.colonize(attr, 0.36, v.get("di", 3.2), v.get("dk", 0.9),
                      lambda p, d: unit(np.array([d[0], d[1], d[2] * 0.35 + 0.04])))
        # dead stubs on the bare lower trunk; a splintered top when broken
        for k in range(r.integers(3, 6)):
            zz = r.uniform(base * 0.35, base * 0.95)
            j = int(np.argmin(np.abs(self.pos[:self.trunk_top + 1, 2] - zz)))
            a = r.uniform(0, 2 * math.pi)
            n0 = self.n
            self.chain(self.pos[j], (math.cos(a), math.sin(a), r.uniform(-0.15, 0.25)), r.uniform(0.4, 1.0), 0.25, j,
                       0.05)
            self.dead[n0:self.n] = True
        if broken:
            for k in range(3):
                a = k * 2.1 + r.uniform(-0.3, 0.3)
                n0 = self.n
                self.chain(self.pos[self.trunk_top], (math.cos(a) * 0.25, math.sin(a) * 0.25, 1.0),
                           r.uniform(0.4, 0.9), 0.3, self.trunk_top, 0.05)
                self.dead[n0:self.n] = True

    def grow_apple(self):
        v, r = self.v, self.rng
        H, W, clear = v["height"], v["crown_w"], v["clear"]
        top = self.chain((0, 0, 0), np.array([0, 0, 1.0]) + self.lean(), clear, 0.3, -1, 0.06)
        self.active[top] = True
        c = np.array([0.0, 0.0, clear + (H - clear) * 0.5])
        rx, rz = W * 0.5, (H - clear) * 0.55

        def inside(p):
            return ((((p - c) / [rx, rx, rz]) ** 2).sum(1) <= 1.0) & (p[:, 2] > clear + 0.3)
        lo, hi = c - [rx, rx, rz], c + [rx, rx, rz]
        attr = sample(r, v.get("points", 600), inside, lo, hi, lumps(r, lo, hi, 8, W * 0.2), 0.15)
        self.colonize(attr, 0.3, v.get("di", 3.0), v.get("dk", 0.75), lambda p, d: unit(d + np.array([0, 0, 0.05])))
        if r.random() < v.get("dead", 0.0):
            self.kill_limb()

    def grow_shrub(self):
        v, r = self.v, self.rng
        H, W = v["height"], v["crown_w"]
        fan = v.get("fan", False)
        stems = int(r.integers(7, 10) if fan else r.integers(5, 8))
        for k in range(stems):
            a = k * 2 * math.pi / stems + r.uniform(-0.4, 0.4)
            el = math.radians(r.uniform(8, 22) if fan else r.uniform(20, 42))
            d = (math.cos(a) * math.sin(el), math.sin(a) * math.sin(el), math.cos(el))
            s = self.node((math.cos(a) * 0.08, math.sin(a) * 0.08, -0.3), -1)
            tip = self.chain(self.pos[s], d, H * (0.35 if fan else 0.22), 0.25, s, 0.05)
            self.active[tip] = True
        rx = W * 0.5

        def inside(p):
            if fan:      # a vase: narrow at the foot, wide and rounded at the top
                prof = rx * (0.3 + 0.7 * np.clip(p[:, 2] / H, 0, 1) ** 0.8)
                return (np.hypot(p[:, 0], p[:, 1]) <= prof) & (p[:, 2] > 0.5) & \
                    ((p[:, 2] - H * 0.7) / (H * 0.3) <= np.sqrt(np.clip(1 - (np.hypot(p[:, 0], p[:, 1]) / rx) ** 2, 0, 1)))
            q = p / [rx, rx, H]
            return ((q ** 2).sum(1) <= 1.0) & (p[:, 2] > 0.35)
        lo, hi = np.array([-rx, -rx, 0.0]), np.array([rx, rx, H])
        attr = sample(r, v.get("points", 700), inside, lo, hi, lumps(r, lo, hi, 10, W * 0.2), 0.3)
        up = 0.3 if fan else 0.12
        self.colonize(attr, 0.24, v.get("di", 2.2), v.get("dk", 0.55), lambda p, d: unit(d + np.array([0, 0, up])))

    def grow_willow(self):
        """A pollard willow (the Flemish ditch-side tree): a short, thick, leaning bole cut back at head height for
        generations, so it ends in a knotted head (the bolling) of short stubs, and from them a fountain of straight
        thin shoots (whips) that rise and lean out a little, leafed along most of their length."""
        v, r = self.v, self.rng
        H, W, clear = v["height"], v["crown_w"], v["clear"]
        head = self.chain((0, 0, 0), np.array([0, 0, 1.0]) + self.lean() * 2.0, clear, 0.3, -1, 0.07)
        hp = self.pos[head].copy()
        reach = max(H - hp[2], 1.0)
        spread = W * 0.5 / reach                         # how far a whip leans out per metre it rises
        # the bolling: knuckles where the old shoots were cut, each a short stub off the head; from each a sheaf of
        # straight whips (built as chains, not grown toward points: pollard shoots barely branch)
        for k in range(int(r.integers(8, 12))):
            a = k * 2 * math.pi / 10 + r.uniform(-0.3, 0.3)
            el = math.radians(r.uniform(20, 60))
            d = (math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el))
            kn = self.chain(hp, d, r.uniform(0.15, 0.35), 0.15, head, 0.1)
            for j in range(int(r.integers(4, 8))):
                a2 = a + r.uniform(-0.6, 0.6)
                out = spread * r.uniform(0.25, 0.75)
                d2 = np.array([math.cos(a2) * out, math.sin(a2) * out, 1.0])
                bend = np.array([math.cos(a2), math.sin(a2), 0.0]) * r.uniform(0.004, 0.014)
                self.chain(self.pos[kn], d2, reach * r.uniform(0.55, 1.0), 0.3, kn, 0.03, bend=bend)

    # -- dead wood
    def children(self):
        kids = [[] for _ in range(self.n)]
        for i in range(1, self.n):
            if self.parent[i] >= 0:
                kids[self.parent[i]].append(i)
        return kids

    def subtree(self, i, kids):
        out, stack = [], [i]
        while stack:
            j = stack.pop()
            out.append(j)
            stack.extend(kids[j])
        return out

    def kill(self, share):
        self.dead[:self.n] = True

    def kill_limb(self):
        """One big limb is dead: no leaves, grey wood, its twigs broken off."""
        kids = self.children()
        sizes = np.zeros(self.n, int)
        for i in range(self.n - 1, -1, -1):
            sizes[i] = 1 + sum(sizes[c] for c in kids[i])
        total = sizes[0]
        cand = [i for i in range(1, self.n) if 0.08 * total < sizes[i] < 0.3 * total
                and self.parent[i] >= 0 and len(kids[self.parent[i]]) > 1]
        if not cand:
            return
        i = int(self.rng.choice(cand))
        sub = self.subtree(i, kids)
        self.dead[sub] = True
        self.snap(0.0, among=set(sub))

    def snap(self, share, among=None):
        """Break dead branches: drop the outer parts of dead subtrees (twigs fall first)."""
        kids = self.children()
        to_tip = np.zeros(self.n)
        for i in range(self.n - 1, 0, -1):
            p = self.parent[i]
            if p >= 0:
                to_tip[p] = max(to_tip[p], to_tip[i] + np.linalg.norm(self.pos[i] - self.pos[p]))
        drop = np.zeros(self.n, bool)
        for i in range(1, self.n):
            if among is not None and i not in among:
                continue
            if self.dead[i] and to_tip[i] < 0.9:
                drop[i] = True
            elif self.dead[i] and 2.0 < to_tip[i] < 6.0 and self.rng.random() < share * 0.12:
                drop[self.subtree(i, kids)] = True
        self.parent[:self.n][drop] = -2           # -2 = removed

    # -- after growth: smoothing, radii, leaf puffs
    def finish(self):
        v, r = self.v, self.rng
        n = self.n
        keep = self.parent[:n] != -2
        # drop removed nodes and their descendants (parents always come first)
        for i in range(n):
            if keep[i] and self.parent[i] >= 0 and not keep[self.parent[i]]:
                keep[i] = False
        remap = -np.ones(n, int)
        remap[keep] = np.arange(keep.sum())
        self.pos = self.pos[:n][keep]
        par = self.parent[:n][keep]
        self.parent = np.where(par >= 0, remap[np.maximum(par, 0)], -1)
        self.dead = self.dead[:n][keep]
        self.n = n = len(self.pos)
        kids = self.children()
        self.kids = kids
        # smooth the kinks out of single-child runs (forks and roots stay put)
        for _ in range(2):
            new = self.pos.copy()
            for i in range(n):
                if self.parent[i] >= 0 and len(kids[i]) == 1:
                    new[i] = 0.5 * self.pos[i] + 0.25 * (self.pos[self.parent[i]] + self.pos[kids[i][0]])
            self.pos = new
        # pipe rule
        k = 2.4
        tip_r = v.get("twig_r", 0.016)
        rp = np.zeros(n)
        to_tip = np.zeros(n)
        for i in range(n - 1, -1, -1):
            rp[i] = tip_r ** k if not kids[i] else rp[i] * 1.03
            p = self.parent[i]
            if p >= 0:
                rp[p] += rp[i]
                to_tip[p] = max(to_tip[p], to_tip[i] + float(np.linalg.norm(self.pos[i] - self.pos[p])))
        rad = rp ** (1.0 / k)
        roots = [i for i in range(n) if self.parent[i] < 0]
        r0 = max(rad[i] for i in roots)
        want = v["trunk_r"]
        # scale in log space: tips keep tip_r, the trunk base gets the species' radius
        t = np.clip(np.log(rad / tip_r) / max(math.log(r0 / tip_r), 1e-6), 0.0, 1.0)
        rad = rad * (want / r0) ** t
        z = self.pos[:, 2]
        trunk = np.zeros(n, bool)
        i = int(np.argmax([rad[j] for j in roots]))
        i = roots[i]
        while True:                                  # follow the thickest child up from the base: the bole
            trunk[i] = True
            if not kids[i]:
                break
            i = max(kids[i], key=lambda c: rad[c])
        if not self.shrub:
            # root flare: `flare` times wider at the ground, fading over `flare_h` metres up the bole
            flare, flare_h = v.get("flare", 0.45), v.get("flare_h", 0.45)
            rad = np.where(trunk, rad * (1.0 + flare * np.exp(-np.maximum(z, 0.0) / flare_h)), rad)
        self.rad = rad
        self.to_tip = to_tip
        self.trunk = trunk
        # leaf puffs on the outer twigs
        L = v.get("leaf_len", 1.6)
        cand = (to_tip <= L) & ~self.dead & (z > 0.25)
        if not self.shrub and cand.any():
            # an open crown base: no leaves on the inner underside, so the limbs show from below
            zc = z[cand]
            z_lo = np.percentile(zc, 5)
            span = max(np.percentile(zc, 95) - z_lo, 1.0)
            reach = max(np.hypot(self.pos[cand, 0], self.pos[cand, 1]).max(), 0.5)
            under = (z - z_lo < span * v.get("open_base", 0.3)) & \
                (np.hypot(self.pos[:, 0], self.pos[:, 1]) < reach * 0.6)
            cand &= ~under
        cand = np.nonzero(cand)[0]
        pr = v.get("puff", [0.6, 1.0])
        self.puff_c = np.zeros((0, 3))
        self.puff_r = np.zeros((0, 3))
        if len(cand):
            sel = cand[thin(self.pos[cand], pr[0] * v.get("puff_spacing", 0.75), r)]
            m = len(sel)
            size = r.uniform(pr[0], pr[1], m) * r.uniform(0.8, 1.2, m)
            shape = np.asarray(v.get("puff_shape", [1.0, 1.0, 0.85]), float)
            jitter = r.normal(0, 0.12, (m, 3)) * size[:, None]
            self.puff_c = self.pos[sel] + jitter + np.array([0, 0, v.get("puff_lift", 0.15)]) * size[:, None]
            self.puff_r = size[:, None] * shape[None] * r.uniform(0.85, 1.15, (m, 3))

    def clump(self):
        """The vibrant crown: the leaf puffs merged into fewer, bigger, rounder clumps (the concept art's trees are a
        handful of soft round masses), each an ellipsoid round the puffs it gathers, so the crown keeps its place and
        about its size. Seeds are spread over the puffs (farthest first, from the top), every puff joins its nearest
        seed (three k-means rounds), and each clump's radius is about what holds its puffs, `clump` = [min, max]
        metres, times `clump_shape`; a clump of one small puff stays a little smaller. Each clump gets its own tone
        (value and warmth), as a painter varies the masses. A separate random stream: the puffs' are untouched."""
        v = self.v
        rng = np.random.default_rng(v["seed"] * 7 + 3)
        C, R = self.puff_c, self.puff_r
        lo, hi = v["clump"]
        shape = np.asarray(v.get("clump_shape", [1.0, 1.0, 0.92]), float)
        spacing = 0.5 * (lo + hi) * v.get("clump_spacing", 1.25)
        seeds = [int(np.argmax(C[:, 2]))]
        d = np.linalg.norm(C - C[seeds[0]], axis=1)
        while d.max() > spacing:
            j = int(np.argmax(d))
            seeds.append(j)
            d = np.minimum(d, np.linalg.norm(C - C[j], axis=1))
        centres = C[seeds].copy()
        vol = R.prod(1)
        for _ in range(3):
            own = np.linalg.norm(C[:, None] - centres[None], axis=-1).argmin(1)
            for k in range(len(centres)):
                m = own == k
                if m.any():
                    centres[k] = (C[m] * vol[m, None]).sum(0) / vol[m].sum()
        own = np.linalg.norm(C[:, None] - centres[None], axis=-1).argmin(1)
        cc, cr, tone = [], [], []
        for k in range(len(centres)):
            m = own == k
            if not m.any():
                continue
            reach = (np.abs(C[m] - centres[k]) + R[m]).max(0)               # what holds its puffs, per axis
            r = np.clip(reach.mean() * 0.88, lo, hi) if m.sum() > 1 else np.clip(R[m].max() * 1.15, lo * 0.7, hi)
            cc.append(centres[k] + [0.0, 0.0, 0.05 * r])
            cr.append(r * shape * rng.uniform(0.92, 1.08, 3))
            value = rng.uniform(0.93, 1.07)
            warm = rng.uniform(-0.04, 0.04)
            tone.append([value * (1 + warm), value, value * (1 - warm)])
        self.puff_c, self.puff_r, self.puff_tone = np.array(cc), np.array(cr), np.array(tone)

    def buttresses(self):
        """The root flare of an old tree (`buttress` = how many lobes): short swellings from the trunk's foot that
        sink into the ground within a metre or so of the bark (no surface roots)."""
        k = int(self.v.get("buttress", 0))
        if k == 0:
            return []
        r0 = float(self.v["trunk_r"])
        rng = np.random.default_rng(self.v["seed"] + 5)
        out = []
        for i in range(k):
            a = i * 2 * math.pi / k + rng.uniform(-0.35, 0.35)
            d = np.array([math.cos(a), math.sin(a), 0.0])
            reach = r0 * rng.uniform(0.55, 0.85)
            pts = [d * r0 * 0.35 + [0, 0, 0.85], d * r0 * 0.95 + [0, 0, 0.3], d * (r0 + reach) + [0, 0, -0.35]]
            out.append((pts, [r0 * 0.4, r0 * 0.32, r0 * 0.14]))
        return out

    def trunk_segments(self, top_z):
        """Collision for the trunk where its bark is: short vertical pieces up the bole (to the first big fork, at
        most `top_z`), each as wide as the bark in it and centred on it (the trunk leans). [z0, z1, r, x, y]."""
        if self.shrub:
            return []
        bole = [i for i in range(self.n) if self.trunk[i]]
        bole.sort(key=lambda i: self.pos[i, 2])
        fork = top_z
        for i in bole:
            ks = sorted(self.kids[i], key=lambda c: -self.rad[c])
            if len(ks) > 1 and self.rad[ks[1]] > 0.5 * self.rad[ks[0]] and self.pos[i, 2] > 1.5:
                fork = min(fork, float(self.pos[i, 2]) + 0.6)
                break
        cuts = [0.0, 0.35, 0.9, 1.8] + list(np.arange(3.3, fork, 1.5)) + [fork]      # finer where the flare is
        bz = self.pos[bole, 2]
        segs = []
        for z0, z1 in zip(cuts[:-1], cuts[1:]):
            if z1 - z0 < 0.2:
                continue
            # the tube between two nodes is linear in radius: sample the bark along the piece
            zs = np.linspace(z0, z1, 9)
            r = float(np.interp(zs, bz, self.rad[bole]).max())
            c = np.array([np.interp(zs, bz, self.pos[bole, 0]).mean(), np.interp(zs, bz, self.pos[bole, 1]).mean()])
            if z0 == 0.0 and self.v.get("buttress"):
                r *= 1.25                       # the root flare's lobes at the foot
            segs.append([round(z0, 2), round(float(z1), 2), round(r, 3), round(float(c[0]), 3),
                         round(float(c[1]), 3)])
        return segs

    # -- shape queries
    def crown(self):
        if len(self.puff_c):
            lo = (self.puff_c - self.puff_r).min(0)
            hi = (self.puff_c + self.puff_r).max(0)
        else:
            lo, hi = self.pos.min(0), self.pos.max(0)
        return (lo + hi) * 0.5, np.maximum((hi - lo) * 0.5, 0.3)

    def bounds(self):
        hw = float(np.hypot(self.pos[:, 0], self.pos[:, 1]).max())
        top = float(self.pos[:, 2].max())
        low = float(self.v["height"] * 0.5)
        if len(self.puff_c):
            hw = max(hw, float((np.hypot(self.puff_c[:, 0], self.puff_c[:, 1]) + self.puff_r[:, :2].max(1)).max()))
            top = max(top, float((self.puff_c[:, 2] + self.puff_r[:, 2]).max()))
            low = float((self.puff_c[:, 2] - self.puff_r[:, 2]).min())
        return hw, top, low

    def chains(self):
        """Branches for tubes: from the base, each node continues into its thickest child; the other children
        start chains of their own at their parent node. Yields (node indices, radii)."""
        stack = [(i, None) for i in range(self.n) if self.parent[i] < 0]
        while stack:
            i, frm = stack.pop()
            ch = [] if frm is None else [frm]
            rr = [] if frm is None else [self.rad[i]]          # a side branch starts inside its parent, at its size
            while True:
                ch.append(i)
                rr.append(self.rad[i])
                ks = sorted(self.kids[i], key=lambda c: -self.rad[c])
                if not ks:
                    break
                stack.extend((c, i) for c in ks[1:])
                i = ks[0]
            yield ch, rr

    def bark(self, lod):
        v = self.v
        mb = MB()
        H = max(v["height"], 4.0)
        live = (0.95, 0.95, 0.95)
        dead = (0.72, 0.70, 0.68)
        r_min = v.get("bark_min", [0.02, 0.05])[lod]
        for ch, radii in self.chains():
            cut = len(ch)
            while cut > 1 and radii[cut - 1] < r_min:
                cut -= 1
            if cut < 2:
                continue
            pts = [Vector(self.pos[j]) for j in ch[:cut]]
            rr = radii[:cut]
            r0 = rr[0]
            if lod == 0:
                sides = 10 if r0 > 0.3 else 8 if r0 > 0.15 else 6 if r0 > 0.07 else 4 if r0 > 0.03 else 3
            else:
                sides = 6 if r0 > 0.2 else 4 if r0 > 0.08 else 3
            colour = dead if self.dead[ch[min(1, cut - 1)]] else live
            tube(mb, pts, rr, sides, v["bark"], H, colour)
        for root in self.buttresses():
            pts, rr = root
            tube(mb, [Vector(q) for q in pts], rr, 8 if lod == 0 else 5, v["bark"], H, live)
        # (LOD1 once had dark leaf-coloured cores in the crown: they made it a darker, heavier tree than LOD0)
        return mb

    # -- leaves: the foliage system's hedge shell, grown on the union of the leaf puffs
    def cards(self, lod, ref=None):
        """Leaf cards the way foliage.rs hedge_shell grows a hedge's shell, on the union of the leaf puffs instead
        of a box: cards spread evenly over each puff's surface (`density` per m2, jittered), the ones buried in a
        neighbouring puff dropped (so only the canopy's outer surface carries cards), each card framed up the
        surface with a random roll and tilt (a sixth tilted much more, so no flat plates line up edge-on), poked a
        little in or out; corner normals bent out of the mass (the crown's and the puff's), the card and a small
        sphere; AO a gradient by depth into the puff union and into the crown, darker undersides, value and hue
        jitter; vertex alpha = sway. UVs: the species' cells of the tree leaf sheet.

        LOD1 (`ref` = the LOD0 cards): LOD1_CARD_SCALE times bigger cards, 1 / scale^2 as many (the same leaf
        cover), sunk a little so the crown keeps its size; each corner takes the colour, bent normal and sway of
        the LOD0 corners around it (`Bake`), times the card's own value and hue jitter."""
        v = self.v
        r = np.random.default_rng(v["seed"] * 31 + lod)
        mb = MB()
        C, R = self.puff_c, self.puff_r
        if len(C) == 0:
            return mb
        tint = v["tint"]
        cmin, cmax = v["card"]
        scale = 1.0 if lod == 0 else LOD1_CARD_SCALE
        density = v["density"] / (scale * scale)
        sink = LOD1_SINK * (scale - 1.0) * 0.25 * (cmin + cmax)
        bake = Bake(ref) if lod == 1 and ref is not None and ref.verts else None
        ec, er = self.crown()
        hw, top, low = self.bounds()
        tilt = math.radians(26.0 * 1.3)
        rmax = float(R.max())
        # neighbours: puffs whose spheres can overlap
        cell = 2.0 * rmax
        grid = {}
        for i, c in enumerate(C):
            grid.setdefault(tuple((c // cell).astype(int)), []).append(i)

        def near(i):
            k = tuple((C[i] // cell).astype(int))
            out = []
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    for dz in (-1, 0, 1):
                        out.extend(grid.get((k[0] + dx, k[1] + dy, k[2] + dz), ()))
            return np.array(out, int)

        def union_sdf(p, nb):
            q = (p[:, None, :] - C[nb][None]) / R[nb][None]
            d = (np.linalg.norm(q, axis=-1) - 1.0) * R[nb].min(1)[None]
            return d.min(1)

        golden = math.pi * (3.0 - math.sqrt(5.0))
        # the AO's floor and depth, and the light over a clump (the vibrant kit: brighter, cleaner, warm on top)
        ao_floor = v.get("ao_floor", 0.42)
        crown_ao = v.get("crown_ao", 0.42)
        warm, cool = (np.asarray(x, float) for x in v.get("light", [[1.0, 1.0, 1.0], [1.0, 1.0, 1.0]]))
        for i in range(len(C)):
            c, rr = C[i], R[i]
            tone = self.puff_tone[i]
            a, b, cc = rr
            area = 4.0 * math.pi * ((a * b) ** 1.6 + (a * cc) ** 1.6 + (b * cc) ** 1.6) ** (1 / 1.6) / 3 ** (1 / 1.6)
            m = max(6, int(area * density))
            k = np.arange(m)
            zz = 1.0 - 2.0 * (k + r.random(m)) / m
            rho = np.sqrt(np.clip(1.0 - zz * zz, 0.0, 1.0))
            th = golden * k + r.random() * 6.28 + r.normal(0, 0.15, m)
            d = np.column_stack([np.cos(th) * rho, np.sin(th) * rho, zz])
            poke = r.uniform(-0.06, 0.06, m)
            surface = c + d * rr + d * poke[:, None]
            centres = surface - d * sink
            nb = near(i)
            others = nb[nb != i]
            if len(others):
                buried = union_sdf(surface, others) < -0.08
            else:
                buried = np.zeros(m, bool)
            # the underside of the crown is thinner, as a hedge's bottom is open; deep inside the crown (in its
            # shade) and on the sides of puffs that face the crown's middle, few leaves grow
            under = (d[:, 2] < -0.55) & (r.random(m) < 0.35)
            q = (surface - ec) / er
            deep = (1.0 - np.linalg.norm(q, axis=1) > 0.5) & (r.random(m) < 0.85)
            inward = ((d * unit(q / er)).sum(1) < -0.25) & (r.random(m) < 0.5)
            if self.shrub:
                deep[:] = False
                inward[:] = False
            for j in np.nonzero(~buried & ~under & ~deep & ~inward)[0]:
                n = unit((d[j] / rr)[None])[0]
                rv = r.random(10)
                ref = np.array([rv[0] - 0.5, rv[1] - 0.5, 0.0]) if abs(n[2]) > 0.9 else np.array([0, 0, 1.0])
                up0 = unit((ref - n * ref.dot(n))[None])[0]
                roll = math.pi if n[2] > 0.9 else math.radians(30.0)
                up_r = rotate(up0, n, (rv[2] * 2 - 1) * roll)
                ax = rotate(up_r, n, rv[3] * 2 * math.pi)
                t_amt = rv[4] * (tilt if rv[5] > 0.16 else math.radians(70.0))
                card_n = rotate(n, ax, t_amt)
                up = unit(rotate(up_r, ax, t_amt)[None])[0]
                right = unit(np.cross(card_n, up)[None])[0]          # corners TL, TR, BR, BL wind outward
                size = (cmin + (cmax - cmin) * rv[6]) * scale
                aspect = 0.85 + 0.3 * rv[7]
                hw_, hh_ = size * 0.5 * aspect, size * 0.5 / aspect
                cells = v.get("cells", list(range(16)))          # the species' own leaf cards
                cell_i = cells[int(rv[8] * len(cells)) % len(cells)]
                flip = rv[9] < 0.5
                value = 1.0 + (rv[9] * 7.31 % 1.0 * 2 - 1) * 0.10
                hue = (rv[8] * 5.17 % 1.0 * 2 - 1) * 0.06
                jit = np.array([tint[0] * (1 + hue), tint[1], tint[2] * (1 - hue)]) * value
                u0, vb, du, dv = hedge_cell(cell_i)
                ctr = centres[j]
                clump = ctr - card_n * max(hw_, hh_)
                corners = np.array([ctr + right * (sx * hw_) + up * (sy * hh_)
                                    for sx, sy in ((-1, 1), (1, 1), (1, -1), (-1, -1))])
                depth_l = union_sdf(corners, nb)
                q = (corners - ec) / er
                depth_c = 1.0 - np.linalg.norm(q, axis=1)                   # 0 at the crown's skin, 1 inside
                env_n = unit((corners - ec) / (er * er))
                puff_n = unit((corners - c) / (rr * rr))
                sphere = unit(corners - clump)
                soft = unit(env_n * 0.45 + puff_n * 0.55)
                bent = unit(soft * 0.73 + card_n * 0.15 + sphere * 0.12)
                ao_l = ao_floor + (1.0 - ao_floor) * smoothstep(-0.3, 0.06, depth_l)
                ao_c = 1.0 - crown_ao * smoothstep(0.08, 0.85, depth_c)
                shade = 0.85 + 0.15 * smoothstep(-0.75, 0.6, sphere[:, 2])
                hf = 0.86 + 0.14 * np.clip((corners[:, 2] - low) / max(top - low, 1e-3), 0, 1)
                ground = 0.62 + 0.38 * smoothstep(0.0, 1.0, corners[:, 2]) if self.shrub else 1.0
                ao = ao_l * ao_c * shade * hf * ground
                lit = smoothstep(-0.55, 0.85, puff_n[:, 2])[:, None]          # the clump's upper side
                light = cool[None] + (warm - cool)[None] * lit
                sway = np.clip(0.25 + 0.75 * np.clip(np.hypot(corners[:, 0], corners[:, 1]) / max(hw, 1e-3), 0, 1)
                               + 0.2 * (depth_l + 0.08) / 0.3, 0.0, 1.0)
                uvs = [(u0 + du if (sx > 0) != flip else u0, vb + dv if sy > 0 else vb)
                       for sx, sy in ((-1, 1), (1, 1), (1, -1), (-1, -1))]
                cols = (jit * tone)[None] * ao[:, None] * light
                if VIBRANT:
                    cols = np.clip(cols, 0.0, 1.0)
                if bake is not None:
                    got = bake.at(corners, max(hw_, hh_))
                    if got is not None:
                        b_col, b_nrm, b_sway = got
                        cols = b_col * (jit / np.asarray(tint, float))[None]
                        bent = unit(b_nrm * 0.75 + bent * 0.25)
                        sway = b_sway
                mb.face([Vector(p) for p in corners], uvs,
                        [rgba(tuple(cols[k]), float(sway[k])) for k in range(4)],
                        [Vector(bn) for bn in bent])
        return mb


class Bake:
    """The LOD0 leaf cards' corners (position, colour, bent normal, sway weight), looked up by place: a LOD1 card
    corner takes the Gaussian-weighted mean of the LOD0 corners within a card's half-size of it, so LOD1 carries
    LOD0's colour, value (its AO by depth, darker undersides, the lighter crown top), light and wind."""

    CELL = 0.5

    def __init__(self, mb):
        self.p = np.array([tuple(q) for q in mb.verts], float)
        self.c = np.array(mb.col, float)
        self.n = np.array([tuple(q) for q in mb.nrm], float)
        keys = np.floor(self.p / self.CELL).astype(int)
        order = np.lexsort(keys.T[::-1])
        self.grid = {}
        for i in order:
            self.grid.setdefault(tuple(keys[i]), []).append(i)
        self.grid = {k: np.array(v, int) for k, v in self.grid.items()}

    def around(self, q, r):
        lo = np.floor((q - r) / self.CELL).astype(int)
        hi = np.floor((q + r) / self.CELL).astype(int)
        idx = [self.grid[(x, y, z)] for x in range(lo[0], hi[0] + 1) for y in range(lo[1], hi[1] + 1)
               for z in range(lo[2], hi[2] + 1) if (x, y, z) in self.grid]
        return np.concatenate(idx) if idx else np.zeros(0, int)

    def at(self, corners, half):
        """(colour rgb, normal, sway) per corner, or None when a corner has no LOD0 corner near it."""
        cols, nrms, sways = [], [], []
        for q in corners:
            for r in (half, half * 2.0):
                idx = self.around(q, r)
                if len(idx):
                    d2 = ((self.p[idx] - q) ** 2).sum(1)
                    w = np.exp(-d2 / (0.5 * r * r)) * (d2 < r * r)
                    if w.sum() > 1e-4:
                        break
            else:
                return None
            w = w / w.sum()
            cols.append((self.c[idx, :3] * w[:, None]).sum(0))
            nrms.append((self.n[idx] * w[:, None]).sum(0))
            sways.append(float((self.c[idx, 3] * w).sum()))
        return np.array(cols), unit(np.array(nrms)), np.array(sways)


def rotate(vec, axis, ang):
    """Rodrigues: `vec` turned by `ang` about unit `axis`."""
    axis = unit(np.asarray(axis, float)[None])[0]
    c, s = math.cos(ang), math.sin(ang)
    return vec * c + np.cross(axis, vec) * s + axis * axis.dot(vec) * (1 - c)


# ------------------------------------------------------------------ materials, impostors, export
def textured_material(name, path, tint=(1.0, 1.0, 1.0), clip=True, cull_back=False, unlit=False):
    """Texture x vertex colour x tint, alpha as a mask at 0.5 (ROUND), like the game's Mask(0.5). `unlit`: the
    impostor capture's version, which emits exactly that albedo (the vertex colour carries the cards' AO) instead
    of being lit: the game lights the impostor with the same material and the captured normals, so a far tree
    gets the near tree's colour and value. (The first captures added a top-lit term and Cycles AO on top: the
    impostors came out darker and flatter than LOD0, and the switch showed.)"""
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
    if unlit:
        emit = nt.nodes.new("ShaderNodeEmission")
        emit.inputs["Strength"].default_value = 1.0
        nt.links.new(tinted.outputs[2], emit.inputs["Color"])
        hole = nt.nodes.new("ShaderNodeBsdfTransparent")
        surf = nt.nodes.new("ShaderNodeMixShader")
        if clip:
            nt.links.new(rnd.outputs[0], surf.inputs[0])
        else:
            surf.inputs[0].default_value = 1.0
        nt.links.new(hole.outputs[0], surf.inputs[1])
        nt.links.new(emit.outputs[0], surf.inputs[2])
        output = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
        nt.links.new(surf.outputs[0], output.inputs["Surface"])
    m["phys"] = "foliage_thin"
    return m


def normal_capture_material(name, path):
    """The impostor's normal capture: emits the surface's shading normal (the cards' bent normals, the bark's own)
    in camera space, as a tangent-space normal map stores it (x right, y up, z toward the camera; 0.5 + 0.5 n),
    cut by the texture's alpha like the albedo capture. A back face keeps its normal unflipped, as the game's
    leaf material draws both faces of a card with one normal (Cycles turns it toward the ray)."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        if n.type != "OUTPUT_MATERIAL":
            nt.nodes.remove(n)
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(path, check_existing=True)
    geo = nt.nodes.new("ShaderNodeNewGeometry")
    flip = nt.nodes.new("ShaderNodeMath")                    # 1 - 2 * backfacing
    flip.operation = "MULTIPLY_ADD"
    flip.inputs[1].default_value = -2.0
    flip.inputs[2].default_value = 1.0
    nt.links.new(geo.outputs["Backfacing"], flip.inputs[0])
    unflipped = nt.nodes.new("ShaderNodeVectorMath")
    unflipped.operation = "SCALE"
    nt.links.new(geo.outputs["Normal"], unflipped.inputs[0])
    nt.links.new(flip.outputs[0], unflipped.inputs["Scale"])
    to_cam = nt.nodes.new("ShaderNodeVectorTransform")
    to_cam.vector_type = "NORMAL"
    to_cam.convert_from = "WORLD"
    to_cam.convert_to = "CAMERA"
    nt.links.new(unflipped.outputs[0], to_cam.inputs[0])
    enc = nt.nodes.new("ShaderNodeVectorMath")
    enc.operation = "MULTIPLY_ADD"
    enc.inputs[1].default_value = (0.5, 0.5, -0.5)          # Cycles' camera space looks along +z: turn z round
    enc.inputs[2].default_value = (0.5, 0.5, 0.5)
    nt.links.new(to_cam.outputs[0], enc.inputs[0])
    emit = nt.nodes.new("ShaderNodeEmission")
    nt.links.new(enc.outputs[0], emit.inputs["Color"])
    rnd = nt.nodes.new("ShaderNodeMath")
    rnd.operation = "ROUND"
    nt.links.new(tex.outputs["Alpha"], rnd.inputs[0])
    hole = nt.nodes.new("ShaderNodeBsdfTransparent")
    surf = nt.nodes.new("ShaderNodeMixShader")
    nt.links.new(rnd.outputs[0], surf.inputs[0])
    nt.links.new(hole.outputs[0], surf.inputs[1])
    nt.links.new(emit.outputs[0], surf.inputs[2])
    output = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
    nt.links.new(surf.outputs[0], output.inputs["Surface"])
    return m


def normal_mapped(m, path):
    """Material `m` (a textured_material) with tangent-space normal map `path` on its BSDF, for the lineup."""
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(path, check_existing=True)
    tex.image.colorspace_settings.name = "Non-Color"
    nm = nt.nodes.new("ShaderNodeNormalMap")
    nm.uv_map = "UVMap"
    nt.links.new(tex.outputs["Color"], nm.inputs["Color"])
    nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])
    return m


def materials():
    return dict(
        bark=textured_material("M_TREE_Atlas", ATLAS),
        leaves=textured_material("M_TREE_Leaves", TREE_LEAVES),
        hedge=textured_material("M_HEDGE_Cards", HEDGE_CARDS, HEDGE_TINT),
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


def imp_capture(cam, parts, mats, k, size, path, raw=False):
    """Renders `parts` ((object, kind) pairs, None skipped) alone with the capture materials `mats` (by kind) from
    impostor plane k's own view (from the side its front face faces, looking along +fn) to the PNG `path`. `raw`:
    no view transform and 16 bits (the normal capture)."""
    sc = bpy.context.scene
    keep = [ob for ob, _ in parts if ob is not None]
    for ob in sc.objects:
        if ob.type == "MESH":
            ob.hide_render = ob not in keep
    was = {}
    for ob, kind in parts:
        if ob is not None:
            was[ob] = ob.data.materials[0]
            ob.data.materials[0] = mats[kind]
    a = k * math.pi / IMP_PLANES
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = size
    cam.location = (math.sin(a) * 60.0, -math.cos(a) * 60.0, size * 0.5)
    cam.rotation_euler = (math.radians(90), 0, a)
    cam.data.clip_end = 200
    sc.view_settings.view_transform = "Raw" if raw else "Standard"
    sc.render.image_settings.color_depth = "16" if raw else "8"
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    sc.view_settings.view_transform = "Standard"
    sc.render.image_settings.color_depth = "8"
    for ob, m in was.items():
        ob.data.materials[0] = m


def match_report(path0, path1):
    """How alike two captures of a tree are (LOD0 and LOD1 from the same view, unlit albedo): the overlap of their
    silhouettes (IoU of the alpha masks, sharp and at 1/8 size, as far away), their leaf cover, their extents, and
    their mean colour and value (alpha-weighted, 8-bit sRGB)."""
    px = []
    for p in (path0, path1):
        img = bpy.data.images.load(p)
        w, h = img.size
        px.append(np.asarray(img.pixels[:], np.float32).reshape(h, w, 4))
        bpy.data.images.remove(img)

    def iou(a, b):
        return float((a & b).sum() / max((a | b).sum(), 1))

    a0, a1 = px[0][..., 3], px[1][..., 3]
    m0, m1 = a0 > 0.5, a1 > 0.5
    f = 8
    h8, w8 = a0.shape[0] // f, a0.shape[1] // f
    c0 = a0[:h8 * f, :w8 * f].reshape(h8, f, w8, f).mean((1, 3)) > 0.5
    c1 = a1[:h8 * f, :w8 * f].reshape(h8, f, w8, f).mean((1, 3)) > 0.5

    def extent(m):
        ys, xs = np.nonzero(m)
        return (xs.max() - xs.min() + 1, ys.max() - ys.min() + 1) if len(xs) else (0, 0)

    (w0, h0), (w1, h1) = extent(m0), extent(m1)
    mean = [(p[..., :3] * p[..., 3:4]).sum((0, 1)) / max(p[..., 3].sum(), 1e-6) for p in px]
    luma = [float(c @ np.array([0.2126, 0.7152, 0.0722])) for c in mean]
    hexes = ["#" + "".join(f"{int(round(x * 255)):02x}" for x in c) for c in mean]
    return (f"silhouette IoU {iou(m0, m1):.2f} (far {iou(c0, c1):.2f}), cover {a1.sum() / max(a0.sum(), 1e-6):.2f}, "
            f"width {w1 / max(w0, 1):.2f} height {h1 / max(h0, 1):.2f}, colour {hexes[0]} -> {hexes[1]}, value "
            f"{luma[1] / max(luma[0], 1e-6):.2f}")


def imp_cell(i, k):
    """Atlas cell (column, row from the top) of variant i's impostor plane k."""
    idx = i * IMP_PLANES + k
    return idx % IMP_GRID, idx // IMP_GRID


def plane_quads(i, size):
    """Variant i's impostor: IMP_PLANES vertical quads crossed about the trunk (plane k at k * 180 / IMP_PLANES
    degrees), each double-faced. The front face of plane k (the one whose winding faces -fn) shows plane k's own
    capture, seen from -fn; the back face shows it mirrored. Each face's normal is the way it faces, so with its
    tangent (u along the plane) it is the frame the captured normal map is in: the game lights every pixel with
    LOD0's own bent normal, so the sunny side of the crown is bright and the far side dark on all three planes
    alike (no seam where they cross). Vertex alpha 0: the leaf material's wind leaves the quads still. (The first
    kits had mostly-up normals and no normal map: every far crown was lit flat, unlike its LOD0.)"""
    mb = MB()
    cell, inset = 1.0 / IMP_GRID, 0.001
    h = size * 0.5
    for k in range(IMP_PLANES):
        col, row = imp_cell(i, k)
        u0, u1 = col * cell + inset, (col + 1) * cell - inset
        v1, v0 = 1.0 - row * cell - inset, 1.0 - (row + 1) * cell + inset
        a = k * math.pi / IMP_PLANES
        d = Vector((math.cos(a), math.sin(a), 0))
        fn = Vector((-d.y, d.x, 0))
        p0, p1 = -d * h, d * h
        quad = [p0, p1, p1 + Vector((0, 0, size)), p0 + Vector((0, 0, size))]
        for side, pts, uvs in ((1, quad, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]),
                               (-1, [quad[1], quad[0], quad[3], quad[2]], [(u1, v0), (u0, v0), (u0, v1), (u1, v1)])):
            # the face's winding faces -fn * side
            n = -fn * side
            mb.face(pts, uvs, [(1.0, 1.0, 1.0, 0.0)] * 4, [n] * 4)
    return mb


def shrink(px, f):
    """Box-downsample an RGBA capture by f, averaging colour weighted by alpha (straight alpha stays straight)."""
    if f <= 1:
        return px
    h, w = px.shape[0] // f, px.shape[1] // f
    blk = px[:h * f, :w * f].reshape(h, f, w, f, 4)
    a = blk[..., 3].sum((1, 3))
    rgb = (blk[..., :3] * blk[..., 3:4]).sum((1, 3)) / np.maximum(a, 1e-6)[..., None]
    return np.concatenate([rgb, (a / (f * f))[..., None]], -1)


def union_cover(masks, view):
    """The leaf cover of the impostor's planes (alpha masks, one per plane, as captured) seen together, front faces
    only, orthographically from plane `view`'s own direction: plane j shows its mask squeezed across by
    cos(angle between the planes) (mirrored past 90 degrees, as its other face shows it)."""
    h, w = masks[0].shape
    x = np.arange(w) - (w - 1) * 0.5
    seen = np.zeros((h, w), bool)
    for j, m in enumerate(masks):
        c = math.cos((j - view) * math.pi / IMP_PLANES)
        if abs(c) < 0.05:
            continue
        u = np.rint(x / c + (w - 1) * 0.5).astype(int)
        ok = (u >= 0) & (u < w)
        cols = np.zeros((h, w), bool)
        cols[:, ok] = m[:, u[ok]]
        seen |= cols
    return float(seen.mean())


def plane_thinning(planes, covers):
    """The share of its view's leaf cover each impostor plane keeps, so that the three planes seen together cover
    what LOD0 covers from the same view. Each plane alone has LOD0's cover, but the other two fill its gaps: the
    impostors came out about 20 % denser than the tree (8 % for a pine). Found by bisection on the planes' own
    masks, from their three capture directions."""
    def excess(t):
        masks = [keep_cover(p, c * t)[..., 3] > 0.5 for p, c in zip(planes, covers)]
        return np.mean([union_cover(masks, k) / max(covers[k], 1e-6) for k in range(len(planes))]) - 1.0

    lo, hi = 0.7, 1.0
    if excess(hi) <= 0.0:
        return 1.0
    for _ in range(10):
        mid = 0.5 * (lo + hi)
        lo, hi = (mid, hi) if excess(mid) < 0.0 else (lo, mid)
    return 0.5 * (lo + hi)


def keep_cover(px, cover):
    """The shrunk capture's alpha remapped so that the game's cut at 0.5 keeps exactly `cover` of the cell (the
    full-size capture's leaf cover, LOD0's), then its single pinholes filled, so the sky never sparkles through a
    far crown. (A plain 0.5 cut of the shrunk capture plus a morphological closing made the impostors 5-27 % denser
    than LOD0, and a far crown filled in at the switch.) The game's mips keep the cover at the cut."""
    out = px.copy()
    a = px[..., 3]
    if cover <= 0.0:
        return out
    t = min(max(float(np.quantile(a, 1.0 - cover)), 0.05), 0.95)
    a = np.where(a < t, 0.5 * a / t, 0.5 + 0.5 * (a - t) / (1.0 - t))
    m = a > 0.5
    pin = ~m & np.roll(m, 1, 0) & np.roll(m, -1, 0) & np.roll(m, 1, 1) & np.roll(m, -1, 1)
    out[..., 3] = np.where(pin, 1.0, a)
    return out


def bleed(rgba_px):
    """Fill every transparent pixel's colour from the nearest visible ones (push-pull over a mip pyramid), so no
    black is left under alpha 0. The game's mip chain (map_materials::mip_chain) averages RGB without weighting
    by alpha, so black left there darkens the impostors' edges from the third mip on, which is where they draw."""
    out = rgba_px.copy()
    w = (rgba_px[..., 3] > 0.02).astype(np.float32)
    if not w.any():
        return out
    levels = [(rgba_px[..., :3] * w[..., None], w)]
    while levels[-1][1].shape[0] > 1:
        c, ww = levels[-1]
        h2, w2 = c.shape[0] // 2, c.shape[1] // 2
        c = c[:h2 * 2, :w2 * 2].reshape(h2, 2, w2, 2, 3).sum((1, 3))
        ww = ww[:h2 * 2, :w2 * 2].reshape(h2, 2, w2, 2).sum((1, 3))
        levels.append((c, ww))
    c, ww = levels[-1]
    colour = c / np.maximum(ww, 1e-6)[..., None]
    for c, ww in reversed(levels[:-1]):
        up = np.repeat(np.repeat(colour, 2, 0), 2, 1)[:c.shape[0], :c.shape[1]]
        colour = np.where((ww > 0)[..., None], c / np.maximum(ww, 1e-6)[..., None], up)
    out[..., :3] = np.where((w > 0)[..., None], rgba_px[..., :3], colour)
    return out


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    if "--stats" in ARGS:
        # growth and triangle counts only (no meshes, renders or files)
        import time
        for var in SPEC["variants"]:
            if len([a for a in ARGS if not a.startswith("--")]) and var["id"] not in ARGS:
                continue
            var = variant_spec(var)
            t0 = time.time()
            t = Tree(var)
            t1 = time.time()
            hw, top, low = t.bounds()
            leaves0 = t.cards(0)
            b0, b1, c0, c1 = t.bark(0).tris(), t.bark(1).tris(), leaves0.tris(), t.cards(1, leaves0).tris()
            print(f"STATS {var['id']:9s} nodes {t.n:5d} puffs {len(t.puff_c):4d} trunk_r {t.rad[0]:.2f} "
                  f"crown {2 * hw:.1f} m wide, {top:.1f} tall, from {low:.1f}; LOD0 bark {b0} leaves {c0}; "
                  f"LOD1 bark {b1} cards {c1}; grow {t1 - t0:.1f} s, meshes {time.time() - t1:.1f} s", flush=True)
        return
    for d in (os.path.dirname(OUT_GLB), WORK, RENDERS):
        os.makedirs(d, exist_ok=True)
    mats = materials()
    # the impostor capture's unlit twins (albedo: texture x vertex colour) and the normal capture
    capture = dict(bark=textured_material("M_TREE_AtlasCapture", ATLAS, unlit=True),
                   leaves=textured_material("M_TREE_LeavesCapture", TREE_LEAVES, unlit=True))
    capture_n = dict(bark=normal_capture_material("M_TREE_AtlasNormals", ATLAS),
                     leaves=normal_capture_material("M_TREE_LeavesNormals", TREE_LEAVES))
    cam = setup_render((IMP_CELL, IMP_CELL))
    bpy.context.scene.cycles.use_denoising = False
    info = []
    for i, var in enumerate(SPEC["variants"]):
        var = variant_spec(var)
        t = Tree(var)
        half_w, top, crown_low = t.bounds()
        size = max(top, 2 * half_w) * 1.04
        bark0, leaves0 = t.bark(0), t.cards(0)
        bark1, leaves1 = t.bark(1), t.cards(1, leaves0)
        ob_bark = bark0.to_object(var["id"] + "_LOD0", mats["bark"])
        ob_leaves = leaves0.to_object(var["id"] + "_LEAVES", mats["leaves"]) if leaves0.tris() else None
        ob1 = bark1.to_object(var["id"] + "_LOD1", mats["bark"])
        ob1_leaves = leaves1.to_object(var["id"] + "_LOD1_LEAVES", mats["leaves"]) if leaves1.tris() else None
        lod0, lod1 = ((ob_bark, "bark"), (ob_leaves, "leaves")), ((ob1, "bark"), (ob1_leaves, "leaves"))
        for k in range(IMP_PLANES):
            path = os.path.join(WORK, f"{var['id']}_{k}.png")
            if "--no-render" in ARGS and os.path.exists(path):
                continue
            imp_capture(cam, lod0, capture, k, size, path)
            imp_capture(cam, lod0, capture_n, k, size, os.path.join(WORK, f"{var['id']}_{k}_n.png"), raw=True)
        if ob_leaves is not None and "--no-render" not in ARGS:
            # how close LOD1 comes to LOD0, seen as the impostor's first plane sees them
            imp_capture(cam, lod1, capture, 0, size, os.path.join(WORK, f"{var['id']}_lod1.png"))
            print("MATCH", var["id"], match_report(os.path.join(WORK, f"{var['id']}_0.png"),
                                                   os.path.join(WORK, f"{var['id']}_lod1.png")), flush=True)
        for ob in (ob1, ob1_leaves):
            if ob is not None:
                ob.hide_render = True
        info.append((var, t, size, bark0.tris(), leaves0.tris(), bark1.tris() + leaves1.tris(), leaves1.tris()))
        print(var["id"], "LOD0 bark", bark0.tris(), "leaves", leaves0.tris(), "LOD1 bark", bark1.tris(), "leaves",
              leaves1.tris(), "puffs", len(t.puff_c), "nodes", t.n, flush=True)
    for suffix, out_path in (("", IMP_ATLAS), ("_n", IMP_NORMALS)):
        atlas = np.zeros((IMP_ATLAS_PX, IMP_ATLAS_PX, 4), np.float32)
        cell = IMP_ATLAS_PX // IMP_GRID
        for i, (var, _t, _size, _bark_tris, leaf_tris, *_rest) in enumerate(info):
            planes, covers = [], []
            for k in range(IMP_PLANES):
                img = bpy.data.images.load(os.path.join(WORK, f"{var['id']}_{k}{suffix}.png"))
                if suffix == "_n":
                    img.colorspace_settings.name = "Non-Color"     # 16 bits load as float: never linearised
                px = np.asarray(img.pixels[:], np.float32).reshape(IMP_CELL, IMP_CELL, 4)
                bpy.data.images.remove(img)
                covers.append(float(px[..., 3].mean()))
                planes.append(shrink(px, IMP_CELL // cell))
            # (a bare snag keeps its limbs whole)
            thin = plane_thinning(planes, covers) if suffix == "" and leaf_tris else 1.0
            if suffix == "":
                print("IMPOSTOR", var["id"], f"each plane keeps {thin:.2f} of its view's leaf cover", flush=True)
            for k, px in enumerate(planes):
                col, row = imp_cell(i, k)
                y0 = IMP_ATLAS_PX - (row + 1) * cell
                px = bleed(keep_cover(px, covers[k] * thin) if suffix == "" else px)
                if suffix == "_n":
                    # unit normals again after the averaging, flat (facing out) where the crown never reached
                    n = px[..., :3] * 2.0 - 1.0
                    n = np.where((np.linalg.norm(n, axis=-1) > 1e-3)[..., None], n, [0.0, 0.0, 1.0])
                    px[..., :3] = unit(n) * 0.5 + 0.5
                    px[..., 3] = 1.0
                atlas[y0:y0 + cell, col * cell:(col + 1) * cell] = px
        im = bpy.data.images.new("tree_impostors" + suffix, IMP_ATLAS_PX, IMP_ATLAS_PX, alpha=True)
        im.pixels.foreach_set(atlas.ravel())
        im.filepath_raw = out_path
        im.file_format = "PNG"
        im.save()
    imp_mat = normal_mapped(textured_material("M_TREE_Impostor", IMP_ATLAS, cull_back=True), IMP_NORMALS)
    out_info = dict(about="Generated by assets/maps/extraction/src/build_tree_kit.py from tree_species.json. Meshes: "
                          "<id>_LOD0 (bark) + <id>_LEAVES (leaf cards on the tree leaf sheet) near, <id>_LOD1 "
                          "(bark) + <id>_LOD1_LEAVES (bigger cards, LOD0's colours) further, <id>_IMP far "
                          "(tree_impostors.png + tree_impostors_normal.png).",
                    lod=SPEC["lod"], variants=[])
    for i, (var, t, size, bark_tris, leaf_tris, lod1_tris, lod1_leaf_tris) in enumerate(info):
        imp = plane_quads(i, size).to_object(var["id"] + "_IMP", imp_mat)
        imp.hide_render = True
        half_w, top, crown_low = t.bounds()
        clear = 2.2 if t.shrub else max(2.5, crown_low)
        out_info["variants"].append(dict(
            id=var["id"], species=var["species"], shrub=bool(t.shrub), cover=bool(var.get("cover", False)),
            height=round(top, 2),
            impostor_size=round(size, 3), lod0_tris=bark_tris + leaf_tris, leaves_tris=leaf_tris,
            lod1_tris=lod1_tris, lod1_leaves_tris=lod1_leaf_tris, imp_tris=12, puffs=len(t.puff_c), nodes=t.n,
            collision=dict(
                trunk_r=round(0.0 if t.shrub else var["trunk_r"] * 1.1, 3),
                trunk_h=round(min(clear + 1.0, top * 0.7), 2),
                trunk=t.trunk_segments(min(clear + 1.0, top * 0.7)),
                canopy_r=round(half_w * 0.75, 2),
                canopy_z=[round(0.15 if t.shrub else crown_low + 0.4, 2), round(top * 0.95, 2)],
                canopy_phys="foliage_thin")))
    if VIBRANT:
        # the game keeps the original kit's species.json (collision, LODs): the vibrant crowns must stay its size
        orig = {v["id"]: v for v in json.load(open(OUT_INFO, encoding="utf-8"))["variants"]}
        for v in out_info["variants"]:
            o = orig.get(v["id"])
            if o and v["leaves_tris"]:
                c, oc = v["collision"], o["collision"]
                bark_same = v["lod0_tris"] - v["leaves_tris"] == o["lod0_tris"] - o["leaves_tris"]
                print(f"CROWN {v['id']:14s} height {v['height'] / o['height']:.2f} canopy_r "
                      f"{c['canopy_r'] / max(oc['canopy_r'], 1e-3):.2f} canopy_z {c['canopy_z']} vs "
                      f"{oc['canopy_z']}, bark same {bark_same}, leaves {v['leaves_tris']} vs "
                      f"{o['leaves_tris']} tris", flush=True)
    with open(os.path.join(WORK, "species.json") if VIBRANT else OUT_INFO, "w", encoding="utf-8",
              newline="\n") as f:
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
    if "--no-views" not in ARGS:
        views(cam)


def front_faces_only(ob, yaw):
    """A copy of impostor `ob` turned by `yaw` that keeps only the faces facing the lineup camera (which looks
    along +Y), as the game draws them (back faces culled). Cycles cannot cull back faces, and with both coincident
    faces of a double-faced quad present it hit the back one (alpha 0) and then skipped the front one at the same
    spot, which showed the sky through half of each quad: the 'cut-offs' of the first lineup."""
    import bmesh
    me = ob.data.copy()
    bm = bmesh.new()
    bm.from_mesh(me)
    c, s = math.cos(yaw), math.sin(yaw)
    gone = [f for f in bm.faces if s * f.normal.x + c * f.normal.y >= 0.0]
    bmesh.ops.delete(bm, geom=gone, context="FACES_ONLY")
    bm.to_mesh(me)
    bm.free()
    copy = ob.copy()
    copy.data = me
    copy.rotation_euler = (0.0, 0.0, yaw)
    return copy


def lineup(info, cam):
    """Every variant at LOD0 (bark + leaves), LOD1 and IMP (rows; the impostor face-on and turned 35 degrees), lit
    alike, every card cut at alpha 0.5 as the game's Mask(0.5) does, for review."""
    sc = bpy.context.scene
    for ob in sc.objects:
        if ob.type == "MESH":
            ob.hide_render = True
    rows = (("_LOD0", "_LEAVES"), ("_LOD1", "_LOD1_LEAVES"), ("_IMP",), ("_IMP",))
    yaws = (0.0, 0.0, 0.0, math.radians(35.0))
    x = 0.0
    for var, t, size, *_ in info:
        w = size * 0.75
        x += w * 0.5
        for row, parts in enumerate(rows):
            for suffix in parts:
                if var["id"] + suffix not in bpy.data.objects:
                    continue
                src = bpy.data.objects[var["id"] + suffix]
                ob = front_faces_only(src, yaws[row]) if suffix == "_IMP" else src.copy()
                sc.collection.objects.link(ob)
                ob.hide_render = False
                ob.location = (x, 0, -row * 27.0)
        x += w * 0.5 + 2.0
    sc.cycles.use_denoising = True
    sc.render.film_transparent = False
    bpy.data.lights["Sun"].energy = 2.4
    bg = next(n for n in sc.world.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs["Color"].default_value = (0.85, 0.9, 1.0, 1.0)
    bg.inputs["Strength"].default_value = 0.8
    sc.render.resolution_x, sc.render.resolution_y = 2000, 1500
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = max(x + 6, 108 * 2000 / 1500)
    cam.location = (x * 0.5, -120, -29)
    cam.rotation_euler = (math.radians(90), 0, 0)
    cam.data.clip_end = 400
    sc.cycles.samples = 28
    sc.render.image_settings.file_format = "JPEG"
    sc.render.image_settings.color_mode = "RGB"
    sc.render.image_settings.quality = 88
    sc.render.filepath = os.path.join(RENDERS, f"tree_kit_lineup{SUFFIX}.jpg")
    bpy.ops.render.render(write_still=True)
    print("lineup", sc.render.filepath)


# ------------------------------------------------------------------ review views: a game hedge beside the trees
HEDGE = dict(density=16.0, card=(0.32, 0.6), core_inset=0.12, core_radius=0.30, shell_inset=0.03, shell_radius=0.38,
             poke=(-0.06, 0.06), tilt_deg=26.0, roll_deg=30.0, normal_radius=0.9, card_mix=0.15, clump_mix=0.12,
             ao_depth=0.24, ao_min=0.22, clump_shade=0.85, ground_ao=0.62, ground_ao_height=1.0, value=0.10,
             hue=0.06, core_tint=(0.26, 0.26, 0.2))       # foliage.ron hedge, HIGH preset


class RoundBox:
    """foliage.rs RoundBox in Blender axes (Z up): the box shrunk by `inset` on the top and sides, its top and
    side edges rounded by `radius`, the bottom never rounded."""

    def __init__(self, mn, mx, inset, radius):
        mn = np.array([mn[0] + inset, mn[1] + inset, mn[2]], float)
        mx = np.maximum(np.asarray(mx, float) - inset, mn + 0.02)
        s = mx - mn
        self.mn, self.mx = mn, mx
        self.r = max(0.0, min(radius, s[0] * 0.5, s[1] * 0.5, s[2]))

    def inner(self):
        lo = np.array([self.mn[0] + self.r, self.mn[1] + self.r, self.mn[2] - 1.0e4])
        return lo, self.mx - self.r

    def sdf(self, p):
        lo, hi = self.inner()
        d = p - np.clip(p, lo, hi)
        L = np.linalg.norm(d)
        if L > 1e-6:
            return L - self.r
        return -min((p - lo).min(), (hi - p).min()) - self.r

    def normal(self, p):
        lo, hi = self.inner()
        d = p - np.clip(p, lo, hi)
        if np.linalg.norm(d) > 1e-6:
            return unit(d[None])[0]
        to_lo, to_hi = p - lo, hi - p
        opts = [(to_hi[0], (1, 0, 0)), (to_lo[0], (-1, 0, 0)), (to_hi[2], (0, 0, 1)), (to_hi[1], (0, 1, 0)),
                (to_lo[1], (0, -1, 0))]
        return np.array(min(opts, key=lambda o: o[0])[1], float)

    def project(self, p):
        lo, hi = self.inner()
        n = self.normal(p)
        return np.clip(p, lo, hi) + n * self.r, n


def game_hedge(mn, mx, seed=5):
    """A hedge box's leaf-card shell and opaque core, as foliage.rs hedge_shell and hedge_core build them in the
    game (a Python port, for the review renders: the game builds the Showhome hedges at load)."""
    h = HEDGE
    mn, mx = np.asarray(mn, float), np.asarray(mx, float)
    shell = RoundBox(mn, mx, h["shell_inset"], h["shell_radius"])
    thick = min(mx[0] - mn[0], mx[1] - mn[1])
    soft = RoundBox(mn, mx, 0.0, min(h["normal_radius"], thick * 0.5))
    spacing = 1.0 / math.sqrt(h["density"])
    r = np.random.default_rng(seed)
    cards = MB()
    faces = [((1, 0, 0), (0, 1, 0), (0, 0, 1)), ((-1, 0, 0), (0, 1, 0), (0, 0, 1)), ((0, 1, 0), (1, 0, 0), (0, 0, 1)),
             ((0, -1, 0), (1, 0, 0), (0, 0, 1)), ((0, 0, 1), (1, 0, 0), (0, 1, 0))]
    vmix = 1.0 - h["card_mix"] - h["clump_mix"]
    for fn, fa, fb in faces:
        fn, fa, fb = (np.array(x, float) for x in (fn, fa, fb))
        su, sv = (mx - mn).dot(fa), (mx - mn).dot(fb)
        nu, nv = max(1, round(su / spacing)), max(1, round(sv / spacing))
        fixed = mx.dot(np.abs(fn)) if fn.max() > 0 else mn.dot(np.abs(fn))
        for i in range(nu):
            for j in range(nv):
                u, v = (i + r.random()) / nu, (j + r.random()) / nv
                p0 = np.abs(fn) * fixed + fa * (mn.dot(fa) + su * u) + fb * (mn.dot(fb) + sv * v)
                centre, n = shell.project(p0)
                rv = r.random(10)
                ref = np.array([rv[0] - 0.5, rv[1] - 0.5, 0.0]) if abs(n[2]) > 0.9 else np.array([0, 0, 1.0])
                up0 = unit((ref - n * ref.dot(n))[None])[0]
                roll = math.pi if n[2] > 0.9 else math.radians(h["roll_deg"])
                up_r = rotate(up0, n, (rv[2] * 2 - 1) * roll)
                ax = rotate(up_r, n, rv[3] * 2 * math.pi)
                ang = rv[4] * math.radians(h["tilt_deg"])
                card_n = rotate(n, ax, ang)
                up = unit(rotate(up_r, ax, ang)[None])[0]
                right = unit(np.cross(card_n, up)[None])[0]
                size = h["card"][0] + (h["card"][1] - h["card"][0]) * rv[5]
                centre = centre + n * (h["poke"][0] + (h["poke"][1] - h["poke"][0]) * rv[6])
                u0, vb, du, dv = hedge_cell(int(rv[7] * 16) % 16)
                flip = rv[8] < 0.5
                value = 1.0 + (rv[9] * 2 - 1) * h["value"]
                hue = ((rv[9] * 7.31) % 1.0 * 2 - 1) * h["hue"]
                tint = np.array([1 + hue, 1.0, 1 - hue]) * value
                half = size * 0.5
                clump = centre - card_n * half
                pts, uvs, cols, nrms = [], [], [], []
                for sx, sy in ((-1, 1), (1, 1), (1, -1), (-1, -1)):
                    p = centre + right * (sx * half) + up * (sy * half)
                    sphere = unit((p - clump)[None])[0]
                    bent = unit((soft.normal(p) * vmix + card_n * h["card_mix"] + sphere * h["clump_mix"])[None])[0]
                    depth = shell.sdf(p)
                    ao = h["ao_min"] + (1 - h["ao_min"]) * float(smoothstep(-h["ao_depth"], 0.08, depth))
                    ground = h["ground_ao"] + (1 - h["ground_ao"]) * float(smoothstep(0.0, h["ground_ao_height"],
                                                                                         p[2] - mn[2]))
                    under = h["clump_shade"] + (1 - h["clump_shade"]) * float(smoothstep(-0.75, 0.6, sphere[2]))
                    sway = min(1.0, max(0.0, 0.25 + (depth + 0.08) / 0.3))
                    pts.append(Vector(p))
                    uvs.append((u0 + du if (sx > 0) != flip else u0, vb + dv if sy > 0 else vb))
                    cols.append(rgba(tuple(tint * ao * ground * under), sway))
                    nrms.append(Vector(bent))
                cards.face(pts, uvs, cols, nrms)
    # the core: the rounded box, world UVs in metres
    core = RoundBox(mn, mx, h["core_inset"], h["core_radius"])
    cb = MB()
    lo, hi = core.mn, core.mx
    steps = [np.linspace(lo[k], hi[k], max(3, int((hi[k] - lo[k]) / 0.25) + 1)) for k in range(3)]
    for fn, fa, fb in faces:
        fn, fa, fb = (np.array(x, float) for x in (fn, fa, fb))
        ia, ib = int(np.argmax(np.abs(fa))), int(np.argmax(np.abs(fb)))
        fixed = hi.dot(np.abs(fn)) if fn.max() > 0 else lo.dot(np.abs(fn))
        grid = [[core.project(np.abs(fn) * fixed + fa * a + fb * b) for a in steps[ia]] for b in steps[ib]]
        for jb in range(len(steps[ib]) - 1):
            for ja in range(len(steps[ia]) - 1):
                q = [grid[jb][ja], grid[jb][ja + 1], grid[jb + 1][ja + 1], grid[jb + 1][ja]]
                if np.cross(fa, fb).dot(fn) < 0:
                    q = q[::-1]
                pts = [Vector(p) for p, _ in q]
                uvs = [((p[0] + p[1]) if abs(fn[2]) < 0.5 else p[0], p[2] if abs(fn[2]) < 0.5 else p[1]) for p, _ in q]
                cb.face(pts, uvs, [rgba((1.0, 1.0, 1.0))] * 4, [Vector(nn) for _, nn in q])
    return cards, cb


def place(name, at, yaw=0.0, scale=1.0):
    """A linked copy of kit mesh object `name`, rendered."""
    src = bpy.data.objects[name]
    ob = src.copy()
    bpy.context.scene.collection.objects.link(ob)
    ob.location = at
    ob.rotation_euler = (0.0, 0.0, yaw)
    ob.scale = (scale, scale, scale)
    ob.hide_render = False
    return ob


def tree_at(vid, at, yaw=0.0, scale=1.0):
    for suffix in ("_LOD0", "_LEAVES"):
        if vid + suffix in bpy.data.objects:
            place(vid + suffix, at, yaw, scale)


def figure(at):
    """A plain 1.8 m mannequin (legs, body, arms, head), for scale."""
    m = bpy.data.materials.new("M_Figure")
    m.use_nodes = True
    bsdf = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = (0.16, 0.2, 0.3, 1.0)
    bsdf.inputs["Roughness"].default_value = 0.7
    mb = MB()
    x, y, z = at
    grey = (1.0, 1.0, 1.0)
    for side in (-1, 1):
        tube(mb, [Vector((x + side * 0.1, y, z)), Vector((x + side * 0.1, y, z + 0.88))], [0.075, 0.085], 8, 0, 2.0,
             grey)
        tube(mb, [Vector((x + side * 0.24, y, z + 1.42)), Vector((x + side * 0.27, y + 0.05, z + 0.86))],
             [0.05, 0.045], 8, 0, 2.0, grey)
    tube(mb, [Vector((x, y, z + 0.85)), Vector((x, y, z + 1.45))], [0.17, 0.2], 10, 0, 2.0, grey)
    ellipsoid(mb, Vector((x, y, z + 1.66)), Vector((0.11, 0.12, 0.13)), 10, 6, grey)
    return mb.to_object("REVIEW_figure", m)


def views(cam):
    """Eye-level review renders: trees and shrubs next to a game hedge, and looking up at an oak from 15 m."""
    sc = bpy.context.scene
    for ob in list(sc.objects):
        if ob.type == "MESH":
            ob.hide_render = True
    leaves = bpy.data.materials["M_HEDGE_Cards"]          # the game hedge keeps the hedge sheet
    core_mat = textured_material("M_HEDGE_Core", HEDGE_CORE, HEDGE["core_tint"], clip=False)
    ground_mat = textured_material("M_Meadow", MEADOW, (0.9, 0.9, 0.9), clip=False)
    g = MB()
    S = 160.0
    g.face([Vector((-S, -S, 0)), Vector((S, -S, 0)), Vector((S, S, 0)), Vector((-S, S, 0))],
           [(-S / 4, -S / 4), (S / 4, -S / 4), (S / 4, S / 4), (-S / 4, S / 4)], [rgba((1, 1, 1))] * 4,
           [Vector((0, 0, 1))] * 4)
    g.to_object("REVIEW_ground", ground_mat)
    hc, hb = game_hedge((-5.5, 3.0, 0.0), (0.5, 4.0, 1.8))
    hc.to_object("REVIEW_hedge_cards", leaves)
    hb.to_object("REVIEW_hedge_core", core_mat)
    # the scene: a garden hedge in front, hedgerow shrubs beside it, trees behind
    tree_at("hawthorn", (2.6, 3.6, 0), 0.4)
    tree_at("hazel", (5.6, 4.4, 0), 2.0)
    tree_at("hawthorn", (-8.4, 4.0, 0), 1.3, 1.1)
    tree_at("oak_a", (-3.0, 15.0, 0), 0.6)
    tree_at("birch_a", (7.5, 12.0, 0), 1.0)
    tree_at("pine_a", (16.0, 24.0, 0), 0.2)
    tree_at("oak_b", (-20.0, 30.0, 0), 2.2)
    tree_at("poplar", (24.0, 40.0, 0), 0.0)
    tree_at("birch_b", (-13.0, 9.0, 0), 4.0)
    sc.render.film_transparent = False
    bpy.data.lights["Sun"].energy = 3.2
    so = bpy.data.objects["Sun"]
    so.rotation_euler = (math.radians(42), 0, math.radians(-38))
    bg = next(n for n in sc.world.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs["Color"].default_value = (0.62, 0.76, 1.0, 1.0)
    bg.inputs["Strength"].default_value = 0.9
    sc.cycles.use_denoising = True
    sc.cycles.samples = 48
    sc.render.resolution_x, sc.render.resolution_y = 1600, 900
    sc.render.image_settings.file_format = "JPEG"
    sc.render.image_settings.color_mode = "RGB"
    sc.render.image_settings.quality = 88
    cam.data.type = "PERSP"
    cam.data.lens_unit = "FOV"
    cam.data.angle = math.radians(80.0)
    cam.data.clip_end = 600
    # a cover oak and a beech, away from the rest, with a player-sized figure behind the oak (peeking)
    tree_at("oak_veteran", (-40.0, -30.0, 0), 0.8)
    tree_at("beech", (-53.0, -24.0, 0), 2.6)
    figure((-41.0, -28.7, 0.0))
    shots = [
        ("tree_kit_hedge_compare.jpg", (-1.0, -6.5, 1.65), (math.radians(94), 0, math.radians(-4))),
        ("tree_kit_cover_oak.jpg", (-39.0, -43.0, 1.65), (math.radians(93), 0, math.radians(4))),
        # the user's view: standing 15 m from the oak, looking up into its crown
        ("tree_kit_oak_up.jpg", (-3.0, 30.0, 1.6), (math.radians(116), 0, math.radians(180))),
    ]
    for name, loc, rot in shots:
        cam.location = loc
        cam.rotation_euler = rot
        sc.render.filepath = os.path.join(RENDERS, name.replace(".jpg", f"{SUFFIX}.jpg"))
        bpy.ops.render.render(write_still=True)
        print("view", sc.render.filepath, flush=True)


if __name__ == "__main__":
    main()
