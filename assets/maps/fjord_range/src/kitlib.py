"""The fjord range kit's building blocks for headless Blender (build_kit.py): faces accumulated per material and 64 m
cell (world-planar UVs, vertex colours for large-scale variation), boxes with chamfers, cylinders, rings, the
materials (M_FJ_*, each with its `phys`), value noise, and the GLB export with named external textures.

Design frame throughout: metres, x east, y north, z up (Blender's, exported Y-up for the game).
"""
import json
import math
import os
import struct

import bmesh
import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
GAME_MAP = os.path.join(ROOT, "game", "assets", "maps", "fjord_range")
TEX_DIR = os.path.join(GAME_MAP, "textures")
CELL = 128.0

# ---------------------------------------------------------------------------------------------- materials
# name: (texture, repeat_m, roughness, metallic, phys, emission ((r, g, b), strength) or None, alpha, tint)
MATS = {
    # ground and rock (DIRECTION_LOG 37: painted rock with strata, soft clean snow; no mirror tiling)
    "Snow": ("fj_snow2", 7.0, 0.85, 0.0, "snow", None, "OPAQUE", (1, 1, 1)),
    "SnowTrodden": ("fj_snow_trodden", 4.0, 0.8, 0.0, "snow", None, "OPAQUE", (1, 1, 1)),
    "SnowDrift": ("fj_snow2", 9.0, 0.9, 0.0, "snow", None, "OPAQUE", (1, 1, 1)),
    "Rock": ("fj_rock2", 22.0, 0.85, 0.0, "concrete", None, "OPAQUE", (1, 1, 1)),
    "RockFar": ("fj_rock2", 90.0, 0.95, 0.0, "concrete", None, "OPAQUE", (0.9, 0.93, 1.0)),
    "SnowFar": ("fj_snow2", 60.0, 0.95, 0.0, "snow", None, "OPAQUE", (1, 1, 1)),
    "Ice": ("fj_ice2", 8.0, 0.18, 0.0, "ice", None, "OPAQUE", (1, 1, 1)),
    "Gravel": ("fj_gravel", 4.0, 0.9, 0.0, "gravel", None, "OPAQUE", (1, 1, 1)),
    "Mountain": ("fj_snow2", 40.0, 0.95, 0.0, "snow", None, "OPAQUE", (1, 1, 1)),
    "Water": (None, 1.0, 0.1, 0.0, "water", None, "OPAQUE", (0.012, 0.035, 0.055)),
    # the facility (the concept's cream panels, dark chamfered frames, teal strips)
    "Cream": ("fj_cream2", 3.0, 0.5, 0.0, "cladding", None, "OPAQUE", (1, 1, 1)),
    "CreamDark": ("fj_cream2", 3.0, 0.55, 0.0, "cladding", None, "OPAQUE", (0.78, 0.76, 0.72)),
    "Graphite": ("fj_graphite2", 2.5, 0.45, 0.5, "metal_heavy", None, "OPAQUE", (1, 1, 1)),
    "GraphiteLight": ("fj_graphite2", 2.5, 0.45, 0.4, "metal_heavy", None, "OPAQUE", (1.7, 1.75, 1.85)),
    "Roofing": ("fj_graphite2", 6.0, 0.8, 0.1, "metal_heavy", None, "OPAQUE", (0.75, 0.78, 0.82)),
    "Deck": ("fj_deck", 3.0, 0.7, 0.1, "concrete", None, "OPAQUE", (1, 1, 1)),
    "Concrete": ("fj_concrete2", 5.0, 0.85, 0.0, "concrete", None, "OPAQUE", (1, 1, 1)),
    "ConcreteDark": ("fj_concrete2", 5.0, 0.85, 0.0, "concrete", None, "OPAQUE", (0.62, 0.64, 0.68)),
    "Tunnel": ("fj_tunnel_ribbed", 4.0, 0.55, 0.35, "metal_heavy", None, "OPAQUE", (1, 1, 1)),
    "Rubber": ("fj_rubber", 3.0, 0.8, 0.0, "plastic", None, "OPAQUE", (1, 1, 1)),
    "Slate": ("fj_slate_floor", 4.0, 0.6, 0.0, "concrete", None, "OPAQUE", (1, 1, 1)),
    "AcousticDark": ("fj_graphite2", 1.5, 0.9, 0.0, "cladding", None, "OPAQUE", (0.55, 0.6, 0.68)),
    "Steel": ("fj_target_steel", 2.0, 0.5, 0.3, "metal_heavy", None, "OPAQUE", (1, 1, 1)),
    "Fabric": ("fj_fabric", 1.5, 0.95, 0.0, "fabric", None, "OPAQUE", (1, 1, 1)),
    "Glass": (None, 1.0, 0.05, 0.0, "glass", None, "BLEND", (0.55, 0.85, 0.95)),
    "Bark": (None, 1.0, 0.9, 0.0, "wood_thick", None, "OPAQUE", (0.22, 0.15, 0.11)),
    "Pine": (None, 1.0, 0.9, 0.0, "foliage_thin", None, "OPAQUE", (0.07, 0.17, 0.14)),
    "PaintTeal": (None, 1.0, 0.45, 0.2, "metal_heavy", None, "OPAQUE", (0.05, 0.35, 0.36)),
    "PaintAmber": (None, 1.0, 0.45, 0.2, "metal_heavy", None, "OPAQUE", (0.85, 0.42, 0.06)),
    "PaintOlive": (None, 1.0, 0.6, 0.1, "plastic", None, "OPAQUE", (0.2, 0.24, 0.17)),
    "Hazard": ("fj_hazard", 1.0, 0.5, 0.1, "metal_heavy", None, "OPAQUE", (1, 1, 1)),
    # light
    "PadTeal": ("fj_rubber", 2.0, 0.7, 0.0, "plastic", ((0.1, 0.95, 0.85), 0.6), "OPAQUE", (0.4, 0.8, 0.78)),
    "AccentAmber": (None, 1.0, 0.5, 0.2, "metal_heavy", ((1.0, 0.55, 0.12), 0.5), "OPAQUE", (1.0, 0.6, 0.18)),
    "StripTeal": (None, 1.0, 0.4, 0.0, "plastic", ((0.12, 0.95, 0.88), 3.0), "OPAQUE", (0.1, 0.8, 0.75)),
    "StripAmber": (None, 1.0, 0.4, 0.0, "plastic", ((1.0, 0.58, 0.14), 2.5), "OPAQUE", (0.9, 0.5, 0.12)),
    "StripWhite": (None, 1.0, 0.4, 0.0, "plastic", ((0.92, 0.96, 1.0), 3.5), "OPAQUE", (0.9, 0.95, 1.0)),
    "LaneLine": (None, 1.0, 0.6, 0.0, "plastic", ((0.12, 0.95, 0.88), 1.2), "OPAQUE", (0.1, 0.6, 0.55)),
    "LampWarm": (None, 1.0, 0.4, 0.0, "glass", ((1.0, 0.86, 0.62), 6.0), "OPAQUE", (1.0, 0.9, 0.7)),
    "LampCool": (None, 1.0, 0.4, 0.0, "glass", ((0.85, 0.93, 1.0), 4.0), "OPAQUE", (0.9, 0.95, 1.0)),
    "Window": ("fj_window_interior", 1.0, 0.3, 0.0, "glass", ((1.0, 0.8, 0.55), 1.6), "OPAQUE", (1.0, 0.9, 0.75)),
    "Steam": ("fj_steam", 1.0, 0.9, 0.0, "foliage_thin", ((0.8, 0.86, 0.95), 0.12), "BLEND", (1, 1, 1)),
    "Holo": ("fj_holo_grid", 1.0, 0.4, 0.0, "glass", ((0.15, 0.95, 0.88), 1.6), "BLEND", (0.25, 0.95, 0.88)),
    "Signs": ("fj_signs", 1.0, 0.4, 0.0, "glass", ((1.0, 1.0, 1.0), 2.2), "BLEND", (1, 1, 1)),
    "RingRed": (None, 1.0, 0.6, 0.0, "plastic", ((1.0, 0.3, 0.12), 1.6), "OPAQUE", (0.9, 0.3, 0.1)),
}
# until a phase 3 texture is generated, the phase 2 one it replaces
FALLBACK = {"fj_snow2": "fj_snow_packed", "fj_snow_trodden": "fj_snow_packed", "fj_rock2": "fj_granite",
            "fj_ice2": "fj_ice", "fj_cream2": "fj_panel_cream", "fj_graphite2": "fj_metal_graphite",
            "fj_concrete2": "fj_concrete", "fj_window_interior": None, "fj_fabric": None, "fj_hazard": None,
            "fj_signs": None}
# the colour a textured material takes while its texture is not made yet
FALLBACK_TINT = {"Fabric": (0.36, 0.36, 0.26), "Window": (1.0, 0.8, 0.55), "Hazard": (0.85, 0.45, 0.1),
                 "Signs": (0.3, 0.95, 0.9)}
REPEAT = {k: v[1] for k, v in MATS.items()}
_mat_cache = {}


def texture_file(name):
    while name and not os.path.exists(os.path.join(TEX_DIR, name + ".png")):
        name = FALLBACK.get(name)
    return name


def material(key):
    if key in _mat_cache:
        return _mat_cache[key]
    tex, rep, rough, metal, phys, emit, alpha, tint = MATS[key]
    tex = texture_file(tex) if tex else None
    if not tex and key in FALLBACK_TINT:
        tint = FALLBACK_TINT[key]
    m = bpy.data.materials.new("M_FJ_" + key)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    bsdf.inputs["Base Color"].default_value = (*tint, 1.0)
    if tex:
        img = bpy.data.images.load(os.path.join(TEX_DIR, tex + ".png"), check_existing=True)
        img.name = tex
        node = nt.nodes.new("ShaderNodeTexImage")
        node.image = img
        color_out = node.outputs["Color"]
        if tint != (1, 1, 1):
            mix = nt.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.blend_type = "MULTIPLY"
            mix.inputs["Factor"].default_value = 1.0
            nt.links.new(color_out, mix.inputs["A"])
            mix.inputs["B"].default_value = (*tint, 1.0)
            color_out = mix.outputs["Result"]
        nt.links.new(color_out, bsdf.inputs["Base Color"])
        if alpha in ("BLEND", "CLIP"):
            nt.links.new(node.outputs["Alpha"], bsdf.inputs["Alpha"])
        if emit:
            nt.links.new(node.outputs["Color"], bsdf.inputs["Emission Color"])
        nrm_path = os.path.join(TEX_DIR, tex + "_normal.png")
        if os.path.exists(nrm_path):
            nimg = bpy.data.images.load(nrm_path, check_existing=True)
            nimg.name = tex + "_normal"
            nimg.colorspace_settings.name = "Non-Color"
            nnode = nt.nodes.new("ShaderNodeTexImage")
            nnode.image = nimg
            nmap = nt.nodes.new("ShaderNodeNormalMap")
            nmap.inputs["Strength"].default_value = 0.8
            nt.links.new(nnode.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
    elif alpha == "BLEND":
        bsdf.inputs["Alpha"].default_value = 0.28
    if emit:
        (r, g, b), strength = emit
        if not tex:
            bsdf.inputs["Emission Color"].default_value = (r, g, b, 1.0)
        bsdf.inputs["Emission Strength"].default_value = strength
    if alpha == "BLEND":
        m.surface_render_method = "BLENDED"
    elif alpha == "CLIP":
        m.surface_render_method = "DITHERED"
    m["phys"] = phys
    m["repeat_m"] = rep
    _mat_cache[key] = m
    return m


# ---------------------------------------------------------------------------------------------- geometry
WHITE = (1.0, 1.0, 1.0, 1.0)


class Acc:
    """Faces per (material, 64 m cell), with UVs and a vertex colour per corner."""

    def __init__(self):
        self.parts = {}
        self.tris = 0

    def bm(self, mat, x, y, cell=CELL):
        key = (mat, int(math.floor(x / cell)), int(math.floor(y / cell)), int(cell))
        if key not in self.parts:
            b = bmesh.new()
            b.loops.layers.uv.new("UVMap")
            b.loops.layers.float_color.new("Col")
            self.parts[key] = b
        return self.parts[key]

    def face(self, mat, pts, uvs=None, cols=None, rep=None, cell=CELL):
        """A polygon (3+ points, counter-clockwise seen from its front). UVs world-planar unless given; colours white
        unless given (one per point, or one for all). `cell`: the merge cell's size (big for far terrain)."""
        if len(pts) < 3:
            return
        cx = sum(p[0] for p in pts) / len(pts)
        cy = sum(p[1] for p in pts) / len(pts)
        b = self.bm(mat, cx, cy, cell)
        verts = [b.verts.new(p) for p in pts]
        try:
            f = b.faces.new(verts)
        except ValueError:
            return
        self.tris += len(pts) - 2
        uvl = b.loops.layers.uv.active
        cl = b.loops.layers.float_color.active
        if uvs is None:
            uvs = planar_uvs(pts, rep or REPEAT[mat])
        if cols is None:
            cols = [WHITE] * len(pts)
        elif len(cols) == 4 and not isinstance(cols[0], (tuple, list)):
            cols = [tuple(cols)] * len(pts)
        for loop, uv, c in zip(f.loops, uvs, cols):
            loop[uvl].uv = uv
            loop[cl] = c

    def grid(self, mat, rows, rep=None, cell=CELL):
        """A smooth grid sharing its vertices: rows of ((x, y, z), colour), all rows the same length, x and y
        increasing (its front looks up). World-planar UVs."""
        if len(rows) < 2 or len(rows[0]) < 2:
            return
        (ax, ay, _), _ = rows[0][0]
        (bx, by, _), _ = rows[-1][-1]
        b = self.bm(mat, (ax + bx) / 2, (ay + by) / 2, cell)
        uvl = b.loops.layers.uv.active
        cl = b.loops.layers.float_color.active
        rep = rep or REPEAT[mat]
        verts = [[b.verts.new(p) for (p, _) in row] for row in rows]
        for j in range(len(rows) - 1):
            for i in range(len(rows[0]) - 1):
                idx = [(j, i), (j, i + 1), (j + 1, i + 1), (j + 1, i)]
                try:
                    f = b.faces.new([verts[a][c] for (a, c) in idx])
                except ValueError:
                    continue
                f.smooth = True
                for loop, (a, c) in zip(f.loops, idx):
                    (x, y, _), col = rows[a][c]
                    loop[uvl].uv = (x / rep, y / rep)
                    loop[cl] = col
                self.tris += 2

    def build(self):
        objs = []
        for (mat, cx, cy, size), b in sorted(self.parts.items()):
            me = bpy.data.meshes.new(f"FJ_{mat}_{cx}_{cy}" + ("" if size == int(CELL) else f"_s{size}"))
            b.normal_update()
            b.to_mesh(me)
            b.free()
            me.materials.append(material(mat))
            if "Col" in me.color_attributes:
                me.color_attributes.active_color = me.color_attributes["Col"]
                me.color_attributes.render_color_index = me.color_attributes.active_color_index
            ob = bpy.data.objects.new(me.name, me)
            bpy.context.scene.collection.objects.link(ob)
            objs.append(ob)
        return objs


def normal(pts):
    ax, ay, az = pts[0]
    n = [0.0, 0.0, 0.0]
    for i in range(1, len(pts) - 1):
        bx, by, bz = pts[i]
        cx, cy, cz = pts[i + 1]
        ux, uy, uz = bx - ax, by - ay, bz - az
        vx, vy, vz = cx - ax, cy - ay, cz - az
        n[0] += uy * vz - uz * vy
        n[1] += uz * vx - ux * vz
        n[2] += ux * vy - uy * vx
    length = math.sqrt(sum(c * c for c in n)) or 1.0
    return tuple(c / length for c in n)


def planar_uvs(pts, rep):
    n = normal(pts)
    ax = max(range(3), key=lambda i: abs(n[i]))
    out = []
    for p in pts:
        if ax == 2:
            u, v = p[0], p[1]
        elif ax == 0:
            u, v = p[1] * (1 if n[0] > 0 else -1), p[2]
        else:
            u, v = p[0] * (-1 if n[1] > 0 else 1), p[2]
        out.append((u / rep, v / rep))
    return out


def box(acc, mat, x0, y0, z0, x1, y1, z1, skip=(), cols=None):
    """An axis-aligned box. `mat` is a material or a function face -> material ('top', 'bottom', 'n', 's', 'e',
    'w'); faces in `skip` are left out."""
    pick = mat if callable(mat) else (lambda f: mat)
    faces = {
        "top": [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)],
        "bottom": [(x0, y0, z0), (x0, y1, z0), (x1, y1, z0), (x1, y0, z0)],
        "s": [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)],
        "n": [(x1, y1, z0), (x0, y1, z0), (x0, y1, z1), (x1, y1, z1)],
        "w": [(x0, y1, z0), (x0, y0, z0), (x0, y0, z1), (x0, y1, z1)],
        "e": [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1)],
    }
    for name, pts in faces.items():
        if name in skip or x1 - x0 < 1e-4 or y1 - y0 < 1e-4 or z1 - z0 < 1e-4:
            continue
        m = pick(name)
        if m:
            acc.face(m, pts, cols=cols)


def cbox(acc, mat, x0, y0, z0, x1, y1, z1, c=0.08, skip_bottom=True, top_mat=None):
    """A box with chamfered vertical and top edges (`c` metres): the kit's chunky bevelled look."""
    c = min(c, (x1 - x0) / 3, (y1 - y0) / 3, (z1 - z0) / 3)
    tm = top_mat or mat
    # the 8 sides of the octagonal prism (chamfered vertical edges), up to the chamfer under the top
    ring = [(x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c), (x0, y0 + c)]
    top_ring = [(x0 + 2 * c, y0 + c), (x1 - 2 * c, y0 + c), (x1 - c, y0 + 2 * c), (x1 - c, y1 - 2 * c), (x1 - 2 * c, y1 - c),
                (x0 + 2 * c, y1 - c), (x0 + c, y1 - 2 * c), (x0 + c, y0 + 2 * c)]
    zc = z1 - c
    for i in range(8):
        a, b = ring[i], ring[(i + 1) % 8]
        acc.face(mat, [(a[0], a[1], z0), (b[0], b[1], z0), (b[0], b[1], zc), (a[0], a[1], zc)])
        ta, tb = top_ring[i], top_ring[(i + 1) % 8]
        acc.face(tm, [(a[0], a[1], zc), (b[0], b[1], zc), (tb[0], tb[1], z1), (ta[0], ta[1], z1)])
    acc.face(tm, [(p[0], p[1], z1) for p in top_ring])
    if not skip_bottom:
        acc.face(mat, [(p[0], p[1], z0) for p in reversed(ring)])


def cylinder(acc, mat, cx, cy, z0, z1, r, n=10, cap=True, r_top=None):
    rt = r if r_top is None else r_top
    pts = [(math.cos(2 * math.pi * k / n), math.sin(2 * math.pi * k / n)) for k in range(n)]
    for k in range(n):
        a, b = pts[k], pts[(k + 1) % n]
        acc.face(mat, [(cx + r * a[0], cy + r * a[1], z0), (cx + r * b[0], cy + r * b[1], z0),
                       (cx + rt * b[0], cy + rt * b[1], z1), (cx + rt * a[0], cy + rt * a[1], z1)],
                 uvs=[(k / n, 0), ((k + 1) / n, 0), ((k + 1) / n, 1), (k / n, 1)])
    if cap and rt > 0.001:
        acc.face(mat, [(cx + rt * p[0], cy + rt * p[1], z1) for p in pts])


def cone(acc, mat, cx, cy, z0, z1, r, n=8, cols=None):
    pts = [(math.cos(2 * math.pi * k / n), math.sin(2 * math.pi * k / n)) for k in range(n)]
    for k in range(n):
        a, b = pts[k], pts[(k + 1) % n]
        acc.face(mat, [(cx + r * a[0], cy + r * a[1], z0), (cx + r * b[0], cy + r * b[1], z0), (cx, cy, z1)],
                 cols=cols)
    acc.face(mat, [(cx + r * p[0], cy + r * p[1], z0) for p in reversed(pts)], cols=cols)


def ring(acc, mat, cx, cy, r0, r1, a0, a1, z, step=1.0):
    n = max(8, int((a1 - a0) * r1 / step))
    for k in range(n):
        t0 = a0 + (a1 - a0) * k / n
        t1 = a0 + (a1 - a0) * (k + 1) / n
        acc.face(mat, [(cx + r0 * math.cos(t0), cy + r0 * math.sin(t0), z), (cx + r1 * math.cos(t0), cy + r1 * math.sin(t0), z),
                       (cx + r1 * math.cos(t1), cy + r1 * math.sin(t1), z), (cx + r0 * math.cos(t1), cy + r0 * math.sin(t1), z)])


def beam(acc, mat, a, b, w, h):
    """A rectangular bar from point a to point b (design frame), w wide, h tall, its top up (not for vertical bars)."""
    dx, dy, dz = b[0] - a[0], b[1] - a[1], b[2] - a[2]
    length = math.sqrt(dx * dx + dy * dy + dz * dz) or 1.0
    ux, uy = -dy / (math.hypot(dx, dy) or 1.0), dx / (math.hypot(dx, dy) or 1.0)
    corners = []
    for p in (a, b):
        corners.append([(p[0] + ux * s * w / 2, p[1] + uy * s * w / 2, p[2] + t * h / 2)
                        for s, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
    ca, cb = corners
    for i in range(4):
        j = (i + 1) % 4
        acc.face(mat, [ca[i], ca[j], cb[j], cb[i]])
    acc.face(mat, list(reversed(ca)))
    acc.face(mat, cb)
    del length


# ---------------------------------------------------------------------------------------------- noise
def hash2(i, j, seed=0):
    n = (i * 374761393 + j * 668265263 + seed * 2147483647) & 0xFFFFFFFF
    n = (n ^ (n >> 13)) * 1274126177 & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0


def vnoise(x, y, seed=0):
    i, j = math.floor(x), math.floor(y)
    fx, fy = x - i, y - j
    sx, sy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    a, b = hash2(i, j, seed), hash2(i + 1, j, seed)
    c, d = hash2(i, j + 1, seed), hash2(i + 1, j + 1, seed)
    return (a + (b - a) * sx) + ((c + (d - c) * sx) - (a + (b - a) * sx)) * sy


def fbm(x, y, seed=0, octaves=4):
    return sum(vnoise(x * 2 ** k, y * 2 ** k, seed + k) / 2 ** k for k in range(octaves)) / (2 - 2 ** (1 - octaves))


def tint(v, cool=0.0):
    """A grey-ish vertex colour of brightness v, a little cooler (bluer) by `cool`."""
    return (v * (1 - 0.06 * cool), v * (1 - 0.02 * cool), v * (1 + 0.05 * cool), 1.0)


# ---------------------------------------------------------------------------------------------- export
def export(objs, out):
    bpy.ops.object.select_all(action="DESELECT")
    for ob in objs:
        ob.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", use_selection=True, export_apply=True,
                              export_yup=True, export_normals=True, export_tangents=True, export_extras=True,
                              export_lights=False, export_image_format="AUTO", export_materials="EXPORT",
                              export_vertex_color="ACTIVE")
    externalize_by_name(out)


def glb_read(path):
    raw = open(path, "rb").read()
    off, chunks = 12, {}
    while off < len(raw):
        n, t = struct.unpack_from("<II", raw, off)
        chunks[t] = raw[off + 8: off + 8 + n]
        off += 8 + n
    return json.loads(chunks[0x4E4F534A]), chunks.get(0x004E4942, b"")


def glb_save(path, j, buf):
    js = json.dumps(j, separators=(",", ":")).encode()
    js += b" " * ((-len(js)) % 4)
    buf += b"\0" * ((-len(buf)) % 4)
    body = struct.pack("<II", len(js), 0x4E4F534A) + js
    if buf:
        body += struct.pack("<II", len(buf), 0x004E4942) + buf
    open(path, "wb").write(struct.pack("<III", 0x46546C67, 2, len(body) + 12) + body)


def externalize_by_name(path):
    """Point every image at textures/<its Blender name>.png (already deployed) and drop the embedded copies."""
    j, buf = glb_read(path)
    image_views = set()
    for im in j.get("images", []):
        if "bufferView" in im:
            image_views.add(im.pop("bufferView"))
        name = im.get("name", "")
        im.pop("mimeType", None)
        im["uri"] = "textures/" + name + ".png"
        assert os.path.exists(os.path.join(TEX_DIR, name + ".png")), name
    new, views, remap = bytearray(), [], {}
    for i, v in enumerate(j.get("bufferViews", [])):
        if i in image_views:
            continue
        new.extend(b"\0" * ((-len(new)) % 4))
        o = len(new)
        new.extend(buf[v.get("byteOffset", 0): v.get("byteOffset", 0) + v["byteLength"]])
        remap[i] = len(views)
        views.append(dict(v, buffer=0, byteOffset=o))
    for a in j.get("accessors", []):
        if "bufferView" in a:
            a["bufferView"] = remap[a["bufferView"]]
    j["bufferViews"] = views
    j["buffers"] = [{"byteLength": len(new)}]
    glb_save(path, j, bytes(new))
