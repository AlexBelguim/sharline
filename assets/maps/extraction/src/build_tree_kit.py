"""The extraction map's reusable tree kit, built procedurally in Blender.

    blender -b --factory-startup -P build_tree_kit.py -- [--no-render]

Reads tree_species.json (variants and shape numbers) and the tree atlas (make_textures.py). For every variant it
builds, all with the trunk base at the origin (Z up, front -Y):
- LOD0: tapered trunk and branches (bark strips of the atlas) leading to leaf clumps; each clump is an opaque
  dark core plus a shell of leaf cards cut from the atlas (the game's own hedge cards, or pine needles), with
  normals bent to the clump's outward normal, vertex colours = species tint x ambient occlusion, and the wind-sway
  weight (0 at the trunk, 1 at the crown's edge) in the second UV set;
- LOD1: the same tree with fewer, bigger cards, low-poly cores and only the main limbs;
- IMP: a far impostor, three crossed quads (each double-faced so both sides keep upward-bent normals) showing an
  orthographic render of LOD0 from the tree impostor atlas.
Writes game/assets/maps/extraction/trees/tree_kit.glb (objects <variant>_LOD0 / _LOD1 / _IMP),
game/assets/maps/extraction/textures/tree_impostors.png, game/assets/maps/extraction/trees/species.json (the
numbers the game needs: LOD distances and the trunk / canopy collision sizes) and renders/tree_kit_lineup.jpg.
"""
import json
import math
import os
import random
import sys

import bpy
import numpy as np
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
SPEC = json.load(open(os.path.join(HERE, "tree_species.json"), encoding="utf-8"))
GAME = os.path.join(ROOT, "game", "assets", "maps", "extraction")
ATLAS = os.path.join(GAME, "textures", "tree_atlas.png")
IMP_ATLAS = os.path.join(GAME, "textures", "tree_impostors.png")
OUT_GLB = os.path.join(GAME, "trees", "tree_kit.glb")
OUT_INFO = os.path.join(GAME, "trees", "species.json")
RENDERS = os.path.join(HERE, "..", "renders")
WORK = os.path.join(HERE, "..", "_work", "impostors")
ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
IMP_CELL = 512                 # impostor cell (px), 4 x 4 cells in a 2048 atlas
GOLDEN = math.pi * (3.0 - math.sqrt(5.0))


# ------------------------------------------------------------------ mesh builder
class MB:
    """Accumulates triangles/quads with per-corner UV, UV2, colour and normal."""

    def __init__(self):
        self.verts, self.faces = [], []
        self.uv, self.uv2, self.col, self.nrm = [], [], [], []

    def face(self, pts, uvs, cols, nrms, sway):
        base = len(self.verts)
        self.verts.extend(pts)
        self.faces.append(list(range(base, base + len(pts))))
        self.uv.extend(uvs)
        self.col.extend(cols)
        self.nrm.extend(nrms)
        self.uv2.extend([(s, 0.0) for s in sway])

    def tube(self, path, radii, sides, strip, v_len, col, sway0, sway1):
        """A tapered tube along `path` (list of Vector), closed at the tip by a cone point."""
        n = len(path)
        rings = []
        for k in range(n):
            t = (path[min(k + 1, n - 1)] - path[max(k - 1, 0)]).normalized()
            a = Vector((0, 0, 1)) if abs(t.z) < 0.95 else Vector((1, 0, 0))
            u = t.cross(a).normalized()
            w = t.cross(u).normalized()
            rings.append([(path[k] + (u * math.cos(2 * math.pi * j / sides) + w * math.sin(2 * math.pi * j / sides))
                           * radii[k], (u * math.cos(2 * math.pi * j / sides) + w * math.sin(2 * math.pi * j / sides)))
                          for j in range(sides + 1)])
        length = [0.0]
        for k in range(1, n):
            length.append(length[-1] + (path[k] - path[k - 1]).length)
        u0, u1 = strip * 0.125 + 0.003, (strip + 1) * 0.125 - 0.003

        def v(k):
            return 0.003 + 0.494 * min(1.0, length[k] / v_len)

        for k in range(n - 1):
            s0 = sway0 + (sway1 - sway0) * length[k] / max(length[-1], 1e-6)
            s1 = sway0 + (sway1 - sway0) * length[k + 1] / max(length[-1], 1e-6)
            for j in range(sides):
                (p00, n00), (p01, n01) = rings[k][j], rings[k][j + 1]
                (p10, n10), (p11, n11) = rings[k + 1][j], rings[k + 1][j + 1]
                ua, ub = u0 + (u1 - u0) * j / sides, u0 + (u1 - u0) * (j + 1) / sides
                self.face([p00, p01, p11, p10], [(ua, v(k)), (ub, v(k)), (ub, v(k + 1)), (ua, v(k + 1))],
                          [col] * 4, [n00, n01, n11, n10], [s0, s0, s1, s1])

    def card(self, c, n, size, spin, cell, col, nrm, sway):
        a = Vector((0, 0, 1)) if abs(n.z) < 0.9 else Vector((1, 0, 0))
        t1 = n.cross(a).normalized()
        t2 = n.cross(t1).normalized()
        r1 = t1 * math.cos(spin) + t2 * math.sin(spin)
        r2 = n.cross(r1).normalized()
        h = size * 0.5
        pts = [c - r1 * h - r2 * h, c + r1 * h - r2 * h, c + r1 * h + r2 * h, c - r1 * h + r2 * h]
        u0, v0, u1, v1 = cell
        self.face(pts, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)], [col] * 4, [nrm] * 4, [sway] * 4)

    def ellipsoid(self, c, r, segs, rings, col, sway):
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
                a, b2, cc, d = grid[i][j], grid[i][j + 1], grid[i + 1][j + 1], grid[i + 1][j]
                shade = [col_mul(col, 0.75 + 0.25 * q[1].z) for q in (a, d, cc, b2)]
                self.face([a[0], d[0], cc[0], b2[0]], [a[2], d[2], cc[2], b2[2]], shade,
                          [a[1], d[1], cc[1], b2[1]], [sway] * 4)

    def tris(self):
        return sum(len(f) - 2 for f in self.faces)

    def to_object(self, name, mat, link=True):
        me = bpy.data.meshes.new(name)
        me.from_pydata([tuple(v) for v in self.verts], [], self.faces)
        me.update()
        uv = me.uv_layers.new(name="UVMap")
        uv.data.foreach_set("uv", np.asarray(self.uv, np.float32).ravel())
        uv2 = me.uv_layers.new(name="UVSway")
        uv2.data.foreach_set("uv", np.asarray(self.uv2, np.float32).ravel())
        ca = me.color_attributes.new(name="Col", type="FLOAT_COLOR", domain="CORNER")
        ca.data.foreach_set("color", np.asarray([(*c, 1.0) for c in self.col], np.float32).ravel())
        me.normals_split_custom_set([tuple(n) for n in self.nrm])
        me.materials.append(mat)
        ob = bpy.data.objects.new(name, me)
        if link:
            bpy.context.scene.collection.objects.link(ob)
        return ob


def col_mul(c, k):
    return (min(1.0, c[0] * k), min(1.0, c[1] * k), min(1.0, c[2] * k))


def leaf_cell(idx):
    q = idx // 16
    k = idx % 16
    col, row = k % 4, k // 4
    u0 = q * 0.5 + col * 0.125 + 0.004
    v1 = 1.0 - row * 0.125 - 0.004
    return (u0, v1 - 0.117, u0 + 0.117, v1)


# ------------------------------------------------------------------ one tree
class Tree:
    def __init__(self, var):
        self.v = var
        self.rng = random.Random(var["seed"])
        self.shrub = var.get("shrub", False)
        self.build_plan()

    def build_plan(self):
        v, r = self.v, self.rng
        H, cb, cr, ct = v["height"], v["crown_base"], v["crown_r"], v["crown_top"]
        sp = v["species"]
        lean_dir = Vector((math.cos(r.uniform(0, 6.28)), math.sin(r.uniform(0, 6.28)), 0)) * v["lean"]
        self.lead_top = H * (0.97 if sp in ("pine", "poplar", "birch") else 0.78)
        if self.shrub:
            self.lead_top = 0.0
        # the leader (trunk) path
        self.trunk = []
        steps = max(4, int(self.lead_top / 0.9))
        for k in range(steps + 1):
            t = k / steps
            z = t * self.lead_top
            wob = Vector((math.sin(t * 5.1 + v["seed"]) * 0.05, math.cos(t * 4.3 + v["seed"]) * 0.05, 0)) * H * 0.02
            self.trunk.append(Vector((0, 0, z)) + lean_dir * z + wob)
        self.trunk_r = [v["trunk_r"] * (1.0 - 0.82 * (k / steps)) ** 0.9 * (1.0 + 0.45 * math.exp(-self.trunk[k].z / 0.6))
                        + 0.02 for k in range(steps + 1)]
        # leaf clumps inside the crown envelope
        mid = Vector((0, 0, (cb + ct) * 0.5)) + lean_dir * (cb + ct) * 0.5
        rz = (ct - cb) * 0.5
        clumps = []
        tries = 0
        while len(clumps) < v["clumps"] and tries < 4000:
            tries += 1
            cr_k = r.uniform(*v["clump_r"])
            if sp == "pine":
                # tiers up the upper trunk, narrowing to the top
                f = r.uniform(0.0, 1.0)
                z = cb + cr_k * 0.4 + f * (ct - cb - cr_k * 0.9)
                rad = (cr - cr_k * 0.5) * (1.0 - 0.75 * f) * r.uniform(0.35, 1.0)
                a = r.uniform(0, 2 * math.pi)
                p = Vector((math.cos(a) * rad, math.sin(a) * rad, z)) + lean_dir * z
                rr = Vector((cr_k, cr_k, cr_k * 0.55))
            elif sp == "poplar":
                f = r.uniform(0.0, 1.0)
                z = cb + cr_k * 0.6 + f * (ct - cb - cr_k * 1.3)
                bulge = math.sin(math.pi * min(1.0, 0.15 + f)) * (cr - cr_k * 0.5)
                a = r.uniform(0, 2 * math.pi)
                p = Vector((math.cos(a) * bulge * r.uniform(0.3, 1.0), math.sin(a) * bulge * r.uniform(0.3, 1.0), z))
                rr = Vector((cr_k, cr_k, cr_k * 1.35))
            else:
                d = Vector((r.gauss(0, 1), r.gauss(0, 1), r.gauss(0, 1))).normalized()
                k = r.uniform(0.45, 0.88)
                p = mid + Vector((d.x * (cr - cr_k * 0.6), d.y * (cr - cr_k * 0.6), d.z * (rz - cr_k * 0.5))) * k
                if self.shrub:
                    p.z = max(p.z, cr_k * 0.7)
                rr = Vector((cr_k, cr_k, cr_k * (0.8 if sp in ("oak", "apple", "shrub") else 0.95)))
            if any((p - q).length < (cr_k + qr.x) * 0.55 for q, qr in clumps):
                continue
            clumps.append((p, rr))
        # a top clump closes the crown
        topz = ct - v["clump_r"][1] * 0.75
        if sp != "pine" or True:
            clumps.append((Vector((0, 0, topz)) + lean_dir * topz,
                           Vector([v["clump_r"][1] * 0.9] * 2 + [v["clump_r"][1] * (0.65 if sp == "pine" else 0.85)])))
        self.clumps = clumps
        # a limb to every clump: from the leader (or the ground for shrubs) toward the clump centre
        self.limbs = []
        for p, rr in clumps:
            if self.shrub:
                a = math.atan2(p.y, p.x)
                start = Vector((math.cos(a) * 0.12, math.sin(a) * 0.12, 0.0))
                r0 = 0.05
            else:
                zs = min(max(cb * 0.85, p.z - (p.xy.length * r.uniform(*v["branch_rise"])) * 0.6), self.lead_top * 0.96)
                k = int(zs / max(self.lead_top, 1e-3) * (len(self.trunk) - 1))
                start = self.trunk[k]
                r0 = max(0.04, self.trunk_r[k] * 0.55)
            end = start + (p - start) * 0.78
            mid_pt = (start + end) * 0.5 + Vector((0, 0, (end - start).length * 0.08))
            path = [start + (mid_pt - start) * (i / 3) if i <= 3 else mid_pt + (end - mid_pt) * ((i - 3) / 3)
                    for i in range(7)]
            radii = [r0 * (1.0 - 0.8 * i / 6) + 0.012 for i in range(7)]
            self.limbs.append((path, radii, (p - start).length))

    def mesh(self, lod):
        v, r = self.v, random.Random(self.v["seed"] * 7 + lod)
        mb = MB()
        tint = v["tint"]
        bark_col = (0.95, 0.95, 0.95)
        H = v["height"]
        if not self.shrub:
            mb.tube(self.trunk, self.trunk_r, 8 if lod == 0 else 5, v["bark"], max(H, 4.0), bark_col, 0.0, 0.25)
        limbs = sorted(self.limbs, key=lambda l: -l[2])
        keep = limbs if lod == 0 else limbs[:max(3, len(limbs) // 2)]
        for path, radii, length in keep:
            mb.tube(path, radii, 5 if lod == 0 else 3, v["bark"], max(H, 4.0), col_mul(bark_col, 0.9), 0.25, 0.8)
        cb, ct, cr = v["crown_base"], v["crown_top"], v["crown_r"]
        cells = v["leaf_cells"]
        for ci, (p, rr) in enumerate(self.clumps):
            hf = max(0.0, min(1.0, (p.z - cb) / max(ct - cb, 1e-3)))
            core_col = col_mul(tint, 0.30 + 0.14 * hf)
            radial = min(1.0, p.xy.length / max(cr, 1e-3))
            if lod == 0:
                mb.ellipsoid(p, rr * 0.68, 9, 6, core_col, 0.6 + 0.3 * radial)
            else:
                mb.ellipsoid(p, rr * 0.72, 5, 3, core_col, 0.6 + 0.3 * radial)
            area = 4.0 * math.pi * ((rr.x * rr.y + rr.y * rr.z + rr.x * rr.z) / 3.0)
            n_cards = int(v["density"] * area * (0.42 if lod == 0 else 0.11)) + 4
            size = v["card"] * (0.78 if lod == 0 else 1.45)
            off = r.random()
            for k in range(n_cards):
                # Fibonacci points over the clump, jittered
                zz = 1.0 - 2.0 * (k + 0.5) / n_cards
                rad = math.sqrt(max(0.0, 1.0 - zz * zz))
                th = GOLDEN * k + off * 6.28
                d = Vector((math.cos(th) * rad, math.sin(th) * rad, zz))
                if d.z < -0.55 and r.random() < 0.6:
                    continue                                         # fewer cards under the clump
                pos = p + Vector((d.x * rr.x, d.y * rr.y, d.z * rr.z)) * r.uniform(0.78, 1.12)
                nrm = Vector((d.x / rr.x, d.y / rr.y, d.z / rr.z)).normalized()
                tilt = Vector((r.gauss(0, 0.7), r.gauss(0, 0.7), r.gauss(0, 0.7)))
                face_n = (nrm + tilt).normalized()
                ao = 0.6 + 0.22 * hf + 0.18 * max(0.0, nrm.z) + 0.1 * max(0.0, nrm.xy.dot(p.xy.normalized() if p.xy.length > 0.01 else nrm.xy))
                ao *= r.uniform(0.9, 1.06)
                cell = leaf_cell(r.randint(cells[0], cells[1]))
                bent = (nrm * 0.8 + face_n * 0.2).normalized()
                sway = min(1.0, 0.45 + 0.55 * (pos.xy.length / max(cr, 1e-3)))
                mb.card(pos, face_n, size * r.uniform(0.8, 1.15), r.uniform(0, 6.28), cell, col_mul(tint, ao), bent, sway)
        return mb

    def bounds(self):
        v = self.v
        xs = [abs(p.x) + rr.x for p, rr in self.clumps] + [abs(p.y) + rr.y for p, rr in self.clumps]
        return max(xs + [0.5]), v["crown_top"]


# ------------------------------------------------------------------ materials, impostors, export
def atlas_material(name, path, clip=True, cull_back=False):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(path, check_existing=True)
    tex.interpolation = "Linear"
    vc = nt.nodes.new("ShaderNodeVertexColor")
    vc.layer_name = "Col"
    mix = nt.nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.blend_type = "MULTIPLY"
    mix.inputs[0].default_value = 1.0
    nt.links.new(tex.outputs["Color"], mix.inputs[6])
    nt.links.new(vc.outputs["Color"], mix.inputs[7])
    nt.links.new(mix.outputs[2], bsdf.inputs["Base Color"])
    if clip:
        rnd = nt.nodes.new("ShaderNodeMath")
        rnd.operation = "ROUND"
        nt.links.new(tex.outputs["Alpha"], rnd.inputs[0])
        if cull_back:
            # Cycles draws back faces; the game culls them (impostor quads are double-faced)
            geo = nt.nodes.new("ShaderNodeNewGeometry")
            inv = nt.nodes.new("ShaderNodeMath")
            inv.operation = "SUBTRACT"
            inv.inputs[0].default_value = 1.0
            nt.links.new(geo.outputs["Backfacing"], inv.inputs[1])
            mul = nt.nodes.new("ShaderNodeMath")
            mul.operation = "MULTIPLY"
            nt.links.new(rnd.outputs[0], mul.inputs[0])
            nt.links.new(inv.outputs[0], mul.inputs[1])
            nt.links.new(mul.outputs[0], bsdf.inputs["Alpha"])
        else:
            nt.links.new(rnd.outputs[0], bsdf.inputs["Alpha"])
    bsdf.inputs["Roughness"].default_value = 0.85
    m.use_backface_culling = False
    m["phys"] = "foliage_thin"
    return m


def setup_render(res):
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"
    sc.cycles.samples = 32
    sc.cycles.use_denoising = True
    sc.render.film_transparent = True
    sc.render.resolution_x, sc.render.resolution_y = res
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    sc.view_settings.view_transform = "Standard"
    w = bpy.data.worlds.new("TreeWorld")
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs["Color"].default_value = (0.85, 0.9, 1.0, 1.0)
    bg.inputs["Strength"].default_value = 0.9
    sc.world = w
    sun = bpy.data.lights.new("Sun", "SUN")
    sun.energy = 2.2
    so = bpy.data.objects.new("Sun", sun)
    sc.collection.objects.link(so)
    so.rotation_euler = (math.radians(50), 0, math.radians(-30))
    cam = bpy.data.cameras.new("Cam")
    co = bpy.data.objects.new("Cam", cam)
    sc.collection.objects.link(co)
    sc.camera = co
    return co


def bleed(rgba):
    """Spread colour into transparent pixels (no dark halos when the impostor is filtered)."""
    a = rgba[..., 3:4]
    rgb = rgba[..., :3] * (a > 0.02)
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
    out = rgba.copy()
    out[..., :3] = rgb
    return out


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    os.makedirs(os.path.dirname(OUT_GLB), exist_ok=True)
    os.makedirs(WORK, exist_ok=True)
    os.makedirs(RENDERS, exist_ok=True)
    mat = atlas_material("M_TREE_Atlas", ATLAS)
    cam = setup_render((IMP_CELL, IMP_CELL))
    variants = SPEC["variants"]
    trees, info = [], []
    for i, var in enumerate(variants):
        t = Tree(var)
        trees.append(t)
        half_w, top = t.bounds()
        size = max(top, 2 * half_w) * 1.04
        lod0 = t.mesh(0).to_object(var["id"] + "_LOD0", mat)
        # impostor: orthographic side view, the trunk base at the bottom centre of the cell
        path = os.path.join(WORK, var["id"] + ".png")
        if "--no-render" not in ARGS or not os.path.exists(path):
            for ob in bpy.context.scene.objects:
                if ob.type == "MESH":
                    ob.hide_render = ob is not lod0
            cam.data.type = "ORTHO"
            cam.data.ortho_scale = size
            cam.location = (0, -60, size * 0.5)
            cam.rotation_euler = (math.radians(90), 0, 0)
            cam.data.clip_end = 200
            bpy.context.scene.render.filepath = path
            bpy.ops.render.render(write_still=True)
        info.append((var, t, size))
        print(var["id"], "LOD0 tris", t.mesh(0).tris(), "LOD1", t.mesh(1).tris(), flush=True)
    # impostor atlas
    atlas = np.zeros((2048, 2048, 4), np.float32)
    for i, (var, t, size) in enumerate(info):
        img = bpy.data.images.load(os.path.join(WORK, var["id"] + ".png"))
        px = np.asarray(img.pixels[:], np.float32).reshape(IMP_CELL, IMP_CELL, 4)   # bottom row first
        px = bleed(px)
        col, row = i % 4, i // 4
        y0 = 2048 - (row + 1) * IMP_CELL                                          # Blender pixels: row 0 = bottom
        atlas[y0:y0 + IMP_CELL, col * IMP_CELL:(col + 1) * IMP_CELL] = px
    im = bpy.data.images.new("tree_impostors", 2048, 2048, alpha=True)
    im.pixels.foreach_set(atlas.ravel())
    im.filepath_raw = IMP_ATLAS
    im.file_format = "PNG"
    im.save()
    imp_mat = atlas_material("M_TREE_Impostor", IMP_ATLAS, cull_back=True)
    out_info = dict(about="Generated by assets/maps/extraction/src/build_tree_kit.py from tree_species.json.",
                    lod=SPEC["lod"], variants=[])
    for i, (var, t, size) in enumerate(info):
        lod1 = t.mesh(1).to_object(var["id"] + "_LOD1", mat)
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
                mb.face(pts, uvs, [(1.0, 1.0, 1.0)] * 4, [n] * 4, [0.0, 0.0, 0.3, 0.3])
        imp = mb.to_object(var["id"] + "_IMP", imp_mat)
        imp.hide_render = True
        lod1.hide_render = True
        half_w, top = t.bounds()
        trunk_h = 2.2 if t.shrub else min(var["crown_base"] + 1.0, top * 0.6)
        out_info["variants"].append(dict(
            id=var["id"], species=var["species"], shrub=bool(t.shrub), height=round(top, 2),
            impostor_size=round(size, 3),
            lod0_tris=t.mesh(0).tris(), lod1_tris=t.mesh(1).tris(), imp_tris=12,
            collision=dict(
                trunk_r=round(0.0 if t.shrub else var["trunk_r"] * 1.1, 3),
                trunk_h=round(trunk_h, 2),
                canopy_r=round(half_w * 0.8, 2),
                canopy_z=[round(0.15 if t.shrub else var["crown_base"] + 0.3, 2), round(top * 0.95, 2)],
                canopy_phys="foliage_thin")))
    with open(OUT_INFO, "w", encoding="utf-8", newline="\n") as f:
        json.dump(out_info, f, indent=1)
        f.write("\n")
    # export the kit
    bpy.ops.object.select_all(action="DESELECT")
    kit = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    for o in kit:
        o.select_set(True)
    bpy.context.view_layer.objects.active = kit[0]
    bpy.ops.export_scene.gltf(filepath=OUT_GLB, export_format="GLB", use_selection=True, export_yup=True,
                              export_normals=True, export_tangents=False, export_extras=True,
                              export_vertex_color="NAME", export_vertex_color_name="Col",
                              export_all_vertex_colors=False, export_image_format="NONE", export_materials="EXPORT")
    print("wrote", OUT_GLB)
    lineup(info, cam)


def lineup(info, cam):
    """A lineup render of every variant at LOD0, LOD1 and IMP (rows), for review."""
    sc = bpy.context.scene
    for ob in sc.objects:
        if ob.type == "MESH":
            ob.hide_render = True
    x = 0.0
    placed = []
    for var, t, size in info:
        w = size * 0.8
        x += w * 0.5
        for row, suffix in enumerate(("_LOD0", "_LOD1", "_IMP")):
            src = bpy.data.objects[var["id"] + suffix]
            ob = src.copy()
            sc.collection.objects.link(ob)
            ob.hide_render = False
            ob.location = (x, 0, -row * 26.0)
            placed.append(ob)
        x += w * 0.5 + 2.0
    ground = bpy.data.meshes.new("g")
    ground.from_pydata([(-5, -30, -0.01), (x + 5, -30, -0.01), (x + 5, 30, -0.01), (-5, 30, -0.01)], [], [(0, 1, 2, 3)])
    sc.render.film_transparent = False
    sc.render.resolution_x, sc.render.resolution_y = 1800, 1100
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = max(x + 6, 80)
    cam.location = (x * 0.5, -120, -22)
    cam.rotation_euler = (math.radians(90), 0, 0)
    cam.data.clip_end = 400
    sc.cycles.samples = 24
    sc.render.image_settings.file_format = "JPEG"
    sc.render.image_settings.color_mode = "RGB"
    sc.render.image_settings.quality = 88
    sc.render.filepath = os.path.join(RENDERS, "tree_kit_lineup.jpg")
    bpy.ops.render.render(write_still=True)
    print("lineup", sc.render.filepath)


if __name__ == "__main__":
    main()
