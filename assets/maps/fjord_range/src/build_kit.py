"""Builds the fjord range's art kit in headless Blender from the map's own collision brushes (DIRECTION_LOG 11, 35, 36).

Run (from the repository root):
  cd game && cargo run -p vetf_sim --example export_brushes -- fjord_range ../assets/maps/fjord_range/_work/brushes.json
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/maps/fjord_range/src/build_kit.py

Inputs: brushes.json (the collision, design frame), the processed textures in game/assets/maps/fjord_range/textures/.
Output: game/assets/maps/fjord_range/kit.glb, its images referenced by name from textures/ (not embedded).

Every brush is dressed in place (boxes and ramps, world-planar UVs), so the art sits on the collision; the cliffs,
the tunnel's lining, the water, the shore ice, the far mountains and the emissive details (light strips, lane and
distance lines, flood heads, windows, the scoreboard's frame, the grenade yard's rings) are added from the layout
numbers below (fjord_range.rs, design/maps/range/diagrams/fjord_layout.py). Meshes are joined per material in 64 m
cells. Materials are M_FJ_*, each with its `phys` (art/briefs/MAP_MATERIALS_SPEC.md; `snow` and `ice` per
DIRECTION_LOG 36). Procedural only: no image-to-3D.
"""
import json
import math
import os
import struct
import sys

import bmesh
import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
GAME_MAP = os.path.join(ROOT, "game", "assets", "maps", "fjord_range")
TEX_DIR = os.path.join(GAME_MAP, "textures")
BRUSHES = os.path.join(HERE, "..", "_work", "brushes.json")
OUT = os.path.join(GAME_MAP, "kit.glb")
CELL = 64.0
GROUND_BOTTOM = -3.5

# ---------------------------------------------------------------------------------------------- layout numbers
WEST_CLIFF = [(-105.0, -88.0), (40.0, -88.0), (92.0, -42.0), (140.0, -28.0), (300.0, -26.0), (308.0, -26.0)]
SHORE = [(-105.0, 158.0), (0.0, 157.0), (30.0, 153.0), (70.0, 134.0), (108.0, 86.0), (156.0, 46.0), (210.0, 32.0),
         (300.0, 29.0), (308.0, 44.0)]
CLIFF_Y = 308.0
CLIFF_EAST = 44.0
TUNNEL = (-9.0, 308.0, 9.0, 512.0)
TUNNEL_H = 8.0
WATER_Z = -0.3
HQ = (-24.0, -60.0, 30.0, -10.0)
HQ_H = 8.0
SIDE_HALL = (-76.0, -18.0, -24.0, 22.0)
SIDE_H = 6.0
DECK_ROOF = (-20.3, -10.2, 30.0, 2.0)
DECK_ROOF_Z = 4.0
ARENA_STAND = (41.0, -12.0, 65.0, 0.0)
SCOREBOARD = (53.0, 64.0, 11.0, 24.0, 8.0)       # centre x, y, z, width, height
FLOOD_Y = [25.0, 75.0, 125.0, 175.0, 225.0, 275.0]
DISTANCE_LINES = [10.0, 25.0, 50.0, 100.0, 150.0, 200.0, 250.0, 300.0]
BLAST_PIT = (-56.0, -52.0)
THROW_T2 = (-32.0, -54.0)
COURSE_ZONE = (80.0, -55.0, 150.0, 25.0)
LANDING_PAD = (0.0, -82.0, 13.0)


def inside(x, y, r):
    return r[0] <= x <= r[2] and r[1] <= y <= r[3]


# ---------------------------------------------------------------------------------------------- materials
# name: (texture, repeat_m, roughness, metallic, phys, emission (rgb, strength) or None, alpha ('OPAQUE'|'BLEND'|'CLIP'), tint)
MATS = {
    "Snow": ("fj_snow_packed", 9.0, 0.85, 0.0, "snow", None, "OPAQUE", (1, 1, 1)),
    "SnowDrift": ("fj_snow_drift", 12.0, 0.9, 0.0, "snow", None, "OPAQUE", (1, 1, 1)),
    "Granite": ("fj_granite", 28.0, 0.8, 0.0, "concrete", None, "OPAQUE", (1, 1, 1)),
    "Ice": ("fj_ice", 8.0, 0.2, 0.0, "ice", None, "OPAQUE", (1, 1, 1)),
    "Gravel": ("fj_gravel", 4.0, 0.9, 0.0, "gravel", None, "OPAQUE", (1, 1, 1)),
    "Panel": ("fj_panel_cream", 4.0, 0.55, 0.0, "cladding", None, "OPAQUE", (1, 1, 1)),
    "Graphite": ("fj_metal_graphite", 3.0, 0.5, 0.45, "metal_heavy", None, "OPAQUE", (1, 1, 1)),
    "Deck": ("fj_deck", 3.0, 0.7, 0.1, "concrete", None, "OPAQUE", (1, 1, 1)),
    "Concrete": ("fj_concrete", 5.0, 0.85, 0.0, "concrete", None, "OPAQUE", (1, 1, 1)),
    "Tunnel": ("fj_tunnel_ribbed", 4.0, 0.55, 0.35, "metal_heavy", None, "OPAQUE", (1, 1, 1)),
    "Rubber": ("fj_rubber", 3.0, 0.8, 0.0, "plastic", None, "OPAQUE", (1, 1, 1)),
    "Slate": ("fj_slate_floor", 4.0, 0.6, 0.0, "concrete", None, "OPAQUE", (1, 1, 1)),
    "Steel": ("fj_target_steel", 2.0, 0.5, 0.3, "metal_heavy", None, "OPAQUE", (1, 1, 1)),
    "Glass": (None, 1.0, 0.05, 0.0, "glass", None, "BLEND", (0.55, 0.85, 0.95)),
    "Water": (None, 1.0, 0.12, 0.0, "water", None, "OPAQUE", (0.012, 0.035, 0.055)),
    "Mountains": ("fj_mountains", 1.0, 0.95, 0.0, "concrete", None, "CLIP", (1, 1, 1)),
    "PadTeal": ("fj_rubber", 2.0, 0.7, 0.0, "plastic", ((0.1, 0.95, 0.85), 0.8), "OPAQUE", (0.6, 1.0, 0.95)),
    "AccentAmber": (None, 1.0, 0.5, 0.2, "metal_heavy", ((1.0, 0.55, 0.12), 0.6), "OPAQUE", (1.0, 0.6, 0.18)),
    "StripTeal": (None, 1.0, 0.4, 0.0, "plastic", ((0.12, 0.95, 0.88), 3.0), "OPAQUE", (0.1, 0.8, 0.75)),
    "StripAmber": (None, 1.0, 0.4, 0.0, "plastic", ((1.0, 0.58, 0.14), 2.5), "OPAQUE", (0.9, 0.5, 0.12)),
    "LaneLine": (None, 1.0, 0.6, 0.0, "plastic", ((0.12, 0.95, 0.88), 1.2), "OPAQUE", (0.1, 0.6, 0.55)),
    "LampWarm": (None, 1.0, 0.4, 0.0, "glass", ((1.0, 0.86, 0.62), 6.0), "OPAQUE", (1.0, 0.9, 0.7)),
    "WindowWarm": (None, 1.0, 0.3, 0.0, "glass", ((1.0, 0.78, 0.48), 2.2), "OPAQUE", (0.9, 0.7, 0.45)),
    "Holo": ("fj_holo_grid", 1.0, 0.4, 0.0, "glass", ((0.15, 0.95, 0.88), 1.6), "BLEND", (0.25, 0.95, 0.88)),
    "RingRed": (None, 1.0, 0.6, 0.0, "plastic", ((1.0, 0.3, 0.12), 1.6), "OPAQUE", (0.9, 0.3, 0.1)),
}
REPEAT = {k: v[1] for k, v in MATS.items()}
_mat_cache = {}


def srgb_to_linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def material(key):
    if key in _mat_cache:
        return _mat_cache[key]
    tex, rep, rough, metal, phys, emit, alpha, tint = MATS[key]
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
        if tint != (1, 1, 1):
            mix = nt.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.blend_type = "MULTIPLY"
            mix.inputs["Factor"].default_value = 1.0
            nt.links.new(node.outputs["Color"], mix.inputs["A"])
            mix.inputs["B"].default_value = (*tint, 1.0)
            nt.links.new(mix.outputs["Result"], bsdf.inputs["Base Color"])
        else:
            nt.links.new(node.outputs["Color"], bsdf.inputs["Base Color"])
        if alpha in ("BLEND", "CLIP"):
            nt.links.new(node.outputs["Alpha"], bsdf.inputs["Alpha"])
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


# ---------------------------------------------------------------------------------------------- mesh accumulation
class Acc:
    """Faces per (material, 64 m cell)."""

    def __init__(self):
        self.parts = {}

    def bm(self, mat, x, y):
        key = (mat, int(math.floor(x / CELL)), int(math.floor(y / CELL)))
        if key not in self.parts:
            b = bmesh.new()
            b.loops.layers.uv.new("UVMap")
            self.parts[key] = b
        return self.parts[key]

    def quad(self, mat, pts, uvs=None):
        """A polygon (3+ points, counter-clockwise seen from its front) with world-planar UVs unless given."""
        cx = sum(p[0] for p in pts) / len(pts)
        cy = sum(p[1] for p in pts) / len(pts)
        b = self.bm(mat, cx, cy)
        verts = [b.verts.new(p) for p in pts]
        try:
            f = b.faces.new(verts)
        except ValueError:
            return
        uvl = b.loops.layers.uv.active
        if uvs is None:
            n = normal(pts)
            rep = REPEAT[mat]
            ax = max(range(3), key=lambda i: abs(n[i]))
            for loop, p in zip(f.loops, pts):
                if ax == 2:
                    u, v = p[0], p[1]
                elif ax == 0:
                    u, v = p[1] * (1 if n[0] > 0 else -1), p[2]
                else:
                    u, v = p[0] * (-1 if n[1] > 0 else 1), p[2]
                loop[uvl].uv = (u / rep, v / rep)
        else:
            for loop, uv in zip(f.loops, uvs):
                loop[uvl].uv = uv

    def build(self):
        objs = []
        for (mat, cx, cy), b in sorted(self.parts.items()):
            me = bpy.data.meshes.new(f"FJ_{mat}_{cx}_{cy}")
            b.normal_update()
            b.to_mesh(me)
            b.free()
            me.materials.append(material(mat))
            ob = bpy.data.objects.new(me.name, me)
            bpy.context.scene.collection.objects.link(ob)
            objs.append(ob)
        return objs


def normal(pts):
    ax, ay, az = pts[0]
    bx, by, bz = pts[1]
    cx, cy, cz = pts[2]
    ux, uy, uz = bx - ax, by - ay, bz - az
    vx, vy, vz = cx - ax, cy - ay, cz - az
    n = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx)
    length = math.sqrt(sum(c * c for c in n)) or 1.0
    return tuple(c / length for c in n)


def box(acc, mat_of_face, x0, y0, z0, x1, y1, z1, skip_bottom=True):
    """An axis-aligned box; `mat_of_face(face)` picks each face's material ('top', 'bottom', 'n', 's', 'e', 'w')."""
    faces = {
        "top": [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)],
        "bottom": [(x0, y0, z0), (x0, y1, z0), (x1, y1, z0), (x1, y0, z0)],
        "s": [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)],
        "n": [(x1, y1, z0), (x0, y1, z0), (x0, y1, z1), (x1, y1, z1)],
        "w": [(x0, y1, z0), (x0, y0, z0), (x0, y0, z1), (x0, y1, z1)],
        "e": [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1)],
    }
    for name, pts in faces.items():
        if name == "bottom" and skip_bottom:
            continue
        m = mat_of_face(name)
        if m:
            acc.quad(m, pts)


def wedge(acc, mat, x0, y0, z0, x1, y1, z1, rise):
    """A ramp: its top rises from z0 to z1 toward `rise`."""
    if rise == "north":
        lo = [(x0, y0, z0), (x1, y0, z0)]
        hi = [(x1, y1, z1), (x0, y1, z1)]
        acc.quad(mat, [lo[0], lo[1], hi[0], hi[1]])
        acc.quad(mat, [(x1, y1, z0), (x0, y1, z0), (x0, y1, z1), (x1, y1, z1)])
        acc.quad(mat, [(x0, y1, z0), (x0, y0, z0), (x0, y1, z1)])
        acc.quad(mat, [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1)])
    elif rise == "south":
        acc.quad(mat, [(x1, y1, z0), (x0, y1, z0), (x0, y0, z1), (x1, y0, z1)])
        acc.quad(mat, [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)])
        acc.quad(mat, [(x0, y1, z0), (x0, y0, z0), (x0, y0, z1)])
        acc.quad(mat, [(x1, y0, z0), (x1, y1, z0), (x1, y0, z1)])
    elif rise == "east":
        acc.quad(mat, [(x0, y0, z0), (x1, y0, z1), (x1, y1, z1), (x0, y1, z0)])
        acc.quad(mat, [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1)])
        acc.quad(mat, [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1)])
        acc.quad(mat, [(x1, y1, z0), (x0, y1, z0), (x1, y1, z1)])
    else:  # west
        acc.quad(mat, [(x1, y1, z0), (x0, y1, z1), (x0, y0, z1), (x1, y0, z0)])
        acc.quad(mat, [(x0, y1, z0), (x0, y0, z0), (x0, y0, z1), (x0, y1, z1)])
        acc.quad(mat, [(x0, y0, z0), (x1, y0, z0), (x0, y0, z1)])
        acc.quad(mat, [(x1, y1, z0), (x0, y1, z0), (x0, y1, z1)])


# ---------------------------------------------------------------------------------------------- brushes -> art
def floor_mat(look, x, y):
    if look == "Snow":
        return "Snow"
    if look == "Ice":
        return "Ice"
    if look == "Gravel":
        return "Gravel"
    if look == "Accent":
        return "PadTeal"
    if look == "Concrete":
        if inside(x, y, SIDE_HALL):
            return "Slate"
        if inside(x, y, COURSE_ZONE):
            return "Rubber"
        if inside(x, y, (-20.5, -60.5, 30.5, 0.5)) or inside(x, y, (41, -12, 65, 0)) or inside(x, y, (22, 0, 30, 29)):
            return "Deck"
        return "Concrete"
    return "Concrete"


def solid_mats(look, cx, cy, z1):
    course = inside(cx, cy, COURSE_ZONE)
    if look == "Wall":
        return lambda f: "Graphite" if f == "top" else "Panel"
    if look == "Roof":
        return lambda f: "Graphite"
    if look in ("Metal", "Vehicle"):
        return lambda f: "Graphite"
    if look == "Prop":
        return lambda f: "Panel"
    if look == "Target":
        return lambda f: "Steel"
    if look == "Glass":
        return lambda f: "Glass"
    if look == "Accent":
        return lambda f: "AccentAmber"
    if look == "Snow":
        return lambda f: "SnowDrift"
    if look == "Ice":
        return lambda f: "Ice"
    if look == "Gravel":
        return lambda f: "Gravel"
    if look == "Concrete":
        if course:
            return lambda f: "Rubber" if f == "top" else "Concrete"
        return lambda f: "Concrete"
    return lambda f: "Concrete"


def dress_brushes(acc, brushes):
    for b in brushes:
        look, kind = b["look"], b["kind"]
        if look in ("Invisible", "Water", "Rock") or kind == "player_clip":
            continue
        (x0, y0, z0), (x1, y1, z1) = b["min"], b["max"]
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        if abs(z1) < 1e-3 and z0 <= GROUND_BOTTOM + 0.01:
            # a ground slab: only its top
            acc.quad(floor_mat(look, cx, cy), [(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)])
            continue
        if b["ramp"]:
            mats = solid_mats(look, cx, cy, z1)
            wedge(acc, mats("top"), x0, y0, z0, x1, y1, z1, b["ramp"])
            continue
        if z1 <= -2.9 and z0 <= GROUND_BOTTOM + 0.01:
            # the inlet's floor slab
            acc.quad("Concrete", [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)])
            continue
        box(acc, solid_mats(look, cx, cy, z1), x0, y0, z0, x1, y1, z1, skip_bottom=z0 <= 0.01)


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


def fbm(x, y, seed=0):
    return sum(vnoise(x * 2 ** k, y * 2 ** k, seed + k) / 2 ** k for k in range(4)) / 1.875


# ---------------------------------------------------------------------------------------------- cliffs
def sample_line(line, step=2.0):
    """Points every `step` metres along a polyline of (y, x) -> [(x, y)]."""
    pts = []
    for (ya, xa), (yb, xb) in zip(line, line[1:]):
        length = math.hypot(xb - xa, yb - ya)
        n = max(1, int(round(length / step)))
        for k in range(n):
            t = k / n
            pts.append((xa + (xb - xa) * t, ya + (yb - ya) * t))
    pts.append((line[-1][1], line[-1][0]))
    return pts


ROWS = [0.0, 1.2, 3.0, 6.0, 10.0, 16.0, 24.0, 34.0, 46.0, 60.0, 76.0, 94.0, 114.0, 136.0]


def cliff_wall(acc, pts, into, top_base, top_var, seed, hole=None):
    """A rock face along `pts` (the foot, on the collision), leaning back into the rock (`into` = unit plan vector
    pointing into it), with a snowy cap. `hole` = (along0, along1, z1): no faces there (the tunnel portal)."""
    s_acc = [0.0]
    for a, b in zip(pts, pts[1:]):
        s_acc.append(s_acc[-1] + math.hypot(b[0] - a[0], b[1] - a[1]))
    grid = []
    for (x, y), s in zip(pts, s_acc):
        top = top_base + top_var * fbm(s / 60.0, 0.5, seed)
        col = []
        for z in ROWS:
            if z > top:
                z = top
            amp = 0.0 if z < 1.0 else min(9.0, 0.5 * z ** 0.85)
            ridge = 2.5 * fbm(s / 5.0, 0.3, seed + 7) * min(1.0, z / 6.0)
            inset = 0.28 * z + amp * fbm(s / 12.0, z / 9.0, seed + 3) + ridge
            if hole and hole[0] - 2.0 <= s <= hole[1] + 2.0 and z <= hole[2] + 2.0:
                inset = 0.0
            col.append((x + into[0] * inset, y + into[1] * inset, z))
        grid.append((s, col, top))
    for (s0, c0, t0), (s1, c1, t1) in zip(grid, grid[1:]):
        for k in range(len(ROWS) - 1):
            if ROWS[k] >= min(t0, t1):
                break
            if hole and hole[0] <= (s0 + s1) / 2 <= hole[1] and ROWS[k + 1] <= hole[2] + 1e-3:
                continue
            p00, p01, p10, p11 = c0[k], c0[k + 1], c1[k], c1[k + 1]
            uv = [(s0 / 28.0, ROWS[k] / 28.0), (s1 / 28.0, ROWS[k] / 28.0), (s1 / 28.0, ROWS[k + 1] / 28.0),
                  (s0 / 28.0, ROWS[k + 1] / 28.0)]
            acc.quad("Granite", [p00, p10, p11, p01], uv)
        # the snowy cap, 40 m back into the rock
        a, b = c0[-1], c1[-1]
        a2 = (a[0] + into[0] * 40.0, a[1] + into[1] * 40.0, a[2] + 4.0)
        b2 = (b[0] + into[0] * 40.0, b[1] + into[1] * 40.0, b[2] + 4.0)
        acc.quad("SnowDrift", [a, b, b2, a2])


def cliffs(acc):
    west = sample_line(WEST_CLIFF)
    # the face looks east (into = -x), ordered south to north so the front faces the playable side
    cliff_wall(acc, west, (-1.0, 0.0), 70.0, 70.0, 11)
    # the north face: from the west cliff's end east to the shore, the portal cut out
    north = [(x, CLIFF_Y) for x in [-26.0 + 2.0 * k for k in range(36)]]
    # ordered east -> west so its front looks south
    north = list(reversed(north))
    s_portal0 = 44.0 - 9.0 - 2.0 * 0  # along-distance from x 44 (approximately: s = 44 - x)
    cliff_wall(acc, north, (0.0, 1.0), 64.0, 40.0, 23, hole=(44.0 - 9.0 - (44.0 - CLIFF_EAST), 44.0 + 9.0 - (44.0 - CLIFF_EAST), TUNNEL_H))
    # the cliff's east face over the water, south to north
    east = [(CLIFF_EAST, y) for y in [CLIFF_Y + 4.0 * k for k in range(53)]]
    cliff_wall(acc, list(reversed(east)), (-1.0, 0.0), 60.0, 50.0, 31)
    del s_portal0


def tunnel(acc):
    x0, y0, x1, y1 = TUNNEL
    h = TUNNEL_H
    acc.quad("Tunnel", [(x0, y1, 0), (x0, y0, 0), (x0, y0, h), (x0, y1, h)])
    acc.quad("Tunnel", [(x1, y0, 0), (x1, y1, 0), (x1, y1, h), (x1, y0, h)])
    acc.quad("Tunnel", [(x0, y0, h), (x1, y0, h), (x1, y1, h), (x0, y1, h)][::-1])
    acc.quad("Concrete", [(x1, y1, 0), (x0, y1, 0), (x0, y1, h), (x1, y1, h)][::-1])
    # ribs every 12 m, ceiling light strips, lamps over the 400 / 500 m lines
    y = y0 + 6.0
    while y < y1 - 2.0:
        box(acc, lambda f: "Graphite", x0, y - 0.3, 0.0, x0 + 0.35, y + 0.3, h, skip_bottom=True)
        box(acc, lambda f: "Graphite", x1 - 0.35, y - 0.3, 0.0, x1, y + 0.3, h, skip_bottom=True)
        box(acc, lambda f: "Graphite", x0, y - 0.3, h - 0.45, x1, y + 0.3, h, skip_bottom=False)
        y += 12.0
    for x in (x0 + 0.6, x1 - 0.9):
        box(acc, lambda f: "StripTeal", x, y0 + 2.0, h - 0.12, x + 0.3, y1 - 2.0, h - 0.04, skip_bottom=False)
    for d in (400.0, 500.0):
        for x in (-5.0, 0.0, 5.0):
            box(acc, lambda f: "Graphite" if f != "bottom" else "LampWarm", x - 0.6, d - 4.3, h - 0.5, x + 0.6,
                d - 3.7, h - 0.2, skip_bottom=False)
    # the portal frame on the cliff face
    box(acc, lambda f: "Graphite", x0 - 1.4, y0 - 0.8, 0.0, x0, y0 + 0.2, h + 1.6)
    box(acc, lambda f: "Graphite", x1, y0 - 0.8, 0.0, x1 + 1.4, y0 + 0.2, h + 1.6)
    box(acc, lambda f: "Graphite", x0 - 1.4, y0 - 0.8, h, x1 + 1.4, y0 + 0.2, h + 1.6, skip_bottom=False)
    box(acc, lambda f: "StripTeal", x0 - 0.2, y0 - 0.85, h + 0.2, x1 + 0.2, y0 - 0.8, h + 0.35, skip_bottom=False)


# ---------------------------------------------------------------------------------------------- water, ice, mountains
def water(acc):
    pts = sample_line(SHORE, 4.0)
    # the water plane, one quad per shore step reaching far east
    for (xa, ya), (xb, yb) in zip(pts, pts[1:]):
        acc.quad("Water", [(xa, ya, WATER_Z), (900.0, ya, WATER_Z), (900.0, yb, WATER_Z), (xb, yb, WATER_Z)],
                 [(xa / 20, ya / 20), (45, ya / 20), (45, yb / 20), (xb / 20, yb / 20)])
    acc.quad("Water", [(44.0, 520.0, WATER_Z), (900.0, 520.0, WATER_Z), (900.0, 950.0, WATER_Z), (44.0, 950.0, WATER_Z)],
             [(0, 0), (40, 0), (40, 20), (0, 20)])
    acc.quad("Water", [(158.0, -500.0, WATER_Z), (900.0, -500.0, WATER_Z), (900.0, -105.0, WATER_Z), (158.0, -105.0, WATER_Z)],
             [(0, 0), (40, 0), (40, 20), (0, 20)])
    # shore ice: a band just off the waterline
    for (xa, ya), (xb, yb) in zip(pts, pts[1:]):
        w = 3.0 + 3.0 * fbm(ya / 30.0, 1.0, 5)
        acc.quad("Ice", [(xa, ya, WATER_Z + 0.04), (xa + w, ya, WATER_Z + 0.04), (xb + w, yb, WATER_Z + 0.04),
                         (xb, yb, WATER_Z + 0.04)])
    # a low snow bank on the land side of the waterline (visual: under the clip, on the shore step)
    for (xa, ya), (xb, yb) in zip(pts, pts[1:]):
        acc.quad("SnowDrift", [(xa - 1.5, ya, 0.0), (xa, ya, WATER_Z), (xb, yb, WATER_Z), (xb - 1.5, yb, 0.0)][::-1])


def mountains(acc):
    cx, cy, r = 30.0, 160.0, 690.0
    n = 14
    for k in range(n):
        a0 = 2 * math.pi * k / n
        a1 = 2 * math.pi * (k + 1) / n
        p0 = (cx + r * math.sin(a0), cy + r * math.cos(a0))
        p1 = (cx + r * math.sin(a1), cy + r * math.cos(a1))
        z0, z1 = -40.0, 230.0 + 60.0 * hash2(k, 3)
        u0 = (k * 0.37) % 1.0
        u1 = u0 + 0.42
        # facing the centre
        acc.quad("Mountains", [(p1[0], p1[1], z0), (p0[0], p0[1], z0), (p0[0], p0[1], z1), (p1[0], p1[1], z1)],
                 [(u1, 0.0), (u0, 0.0), (u0, 1.0), (u1, 1.0)])


# ---------------------------------------------------------------------------------------------- emissive details
def strip(acc, mat, x0, y0, z0, x1, y1, z1):
    box(acc, lambda f: mat, x0, y0, z0, x1, y1, z1, skip_bottom=False)


def details(acc):
    # HQ: teal strip round the top, lit window bands on the outer faces
    x0, y0, x1, y1 = HQ
    t = 0.04
    strip(acc, "StripTeal", x0, y0 - t, HQ_H - 0.6, x1, y0, HQ_H - 0.45)
    strip(acc, "StripTeal", x1, y0, HQ_H - 0.6, x1 + t, y1, HQ_H - 0.45)
    strip(acc, "StripTeal", x0 - 18.0 * 0, y1, HQ_H - 0.6, x1, y1 + t, HQ_H - 0.45)
    x = x0 + 3.0
    while x < x1 - 3.0:
        strip(acc, "WindowWarm", x, y0 - t, 2.2, x + 2.4, y0, 3.6)
        x += 4.5
    # the concept's dark frames: graphite pilasters on the south and east faces, and a cornice
    x = x0 + 0.6
    while x < x1:
        box(acc, lambda f: "Graphite", x, y0 - 0.12, 0.0, x + 0.5, y0, HQ_H - 0.7)
        x += 6.0
    y = y0 + 0.6
    while y < y1 - 1.0:
        box(acc, lambda f: "Graphite", x1, y, 0.0, x1 + 0.12, y + 0.5, HQ_H - 0.7)
        y += 6.0
    box(acc, lambda f: "Graphite", x0, y0 - 0.15, HQ_H - 0.4, x1 + 0.15, y0, HQ_H, skip_bottom=False)
    box(acc, lambda f: "Graphite", x1, y0, HQ_H - 0.4, x1 + 0.15, y1, HQ_H, skip_bottom=False)
    y = y0 + 3.0
    while y < -22.0:
        strip(acc, "WindowWarm", x1, y, 2.2, x1 + t, y + 2.4, 3.6)
        y += 4.5
    # the side hall: strip and windows on its south and north faces
    sx0, sy0, sx1, sy1 = SIDE_HALL
    strip(acc, "StripTeal", sx0, sy0 - 0.2 - t, SIDE_H - 0.5, sx1, sy0 - 0.2, SIDE_H - 0.35)
    strip(acc, "StripTeal", sx0, sy1 + 0.2, SIDE_H - 0.5, sx1, sy1 + 0.2 + t, SIDE_H - 0.35)
    x = sx0 + 2.0
    while x < sx1 - 3.0:
        if not (-37.0 <= x <= -31.0):
            strip(acc, "WindowWarm", x, sy0 - 0.2 - t, 2.0, x + 2.0, sy0 - 0.2, 3.4)
        x += 4.0
    # the deck: the roof's front edge, three strips under it
    rx0, ry0, rx1, ry1 = DECK_ROOF
    strip(acc, "StripTeal", rx0, ry1, DECK_ROOF_Z + 0.05, rx1, ry1 + t, DECK_ROOF_Z + 0.2)
    for yy in (-1.6, -5.0, -8.4):
        strip(acc, "StripTeal", -14.0, yy - 0.1, DECK_ROOF_Z - 0.04, 14.0, yy + 0.1, DECK_ROOF_Z)
    # the arena stand's roof edge and the scoreboard's frame on two pylons
    ax0, ay0, ax1, ay1 = ARENA_STAND
    strip(acc, "StripTeal", ax0 - 0.3, ay1 + 0.3, 5.5, ax1 + 0.3, ay1 + 0.3 + t, 5.65)
    bx, by, bz, bw, bh = SCOREBOARD
    fx0, fx1, fz0, fz1 = bx - bw / 2, bx + bw / 2, bz - bh / 2, bz + bh / 2
    for px in (fx0 + 2.0, fx1 - 2.0):
        box(acc, lambda f: "Graphite", px - 0.3, by + 0.2, 6.0, px + 0.3, by + 0.8, fz0, skip_bottom=False)
    box(acc, lambda f: "Graphite", fx0 - 0.4, by + 0.2, fz0 - 0.4, fx1 + 0.4, by + 0.8, fz0, skip_bottom=False)
    box(acc, lambda f: "Graphite", fx0 - 0.4, by + 0.2, fz1, fx1 + 0.4, by + 0.8, fz1 + 0.4, skip_bottom=False)
    box(acc, lambda f: "Graphite", fx0 - 0.4, by + 0.2, fz0, fx0, by + 0.8, fz1, skip_bottom=False)
    box(acc, lambda f: "Graphite", fx1, by + 0.2, fz0, fx1 + 0.4, by + 0.8, fz1, skip_bottom=False)
    strip(acc, "StripTeal", fx0 - 0.4, by + 0.15, fz1 + 0.1, fx1 + 0.4, by + 0.2, fz1 + 0.3)
    # the field: holo lane lines to 100 m, amber distance lines, flood heads on the masts
    for k in range(9):
        lx = -14.0 + 3.5 * k
        strip(acc, "LaneLine", lx - 0.04, 0.6, 0.0, lx + 0.04, 100.0, 0.006)
    for d in DISTANCE_LINES:
        strip(acc, "StripAmber", -16.0, d - 0.08, 0.0, 16.0, d + 0.08, 0.006)
    for d in (400.0, 500.0):
        strip(acc, "StripAmber", -9.0, d - 0.08, 0.0, 9.0, d + 0.08, 0.006)
    for fy in FLOOD_Y:
        for fx in (-19.0, 19.0):
            box(acc, lambda f: "Graphite", fx - 0.8, fy - 0.4, 12.0, fx + 0.8, fy + 0.4, 12.9, skip_bottom=False)
            face = fx + 0.82 if fx < 0 else fx - 0.82
            lo, hi = (fx + 0.8, face) if fx < 0 else (face, fx - 0.8)
            strip(acc, "LampWarm", lo, fy - 0.32, 12.1, hi, fy + 0.32, 12.8)
    # the grenade yard: the throw distance arcs from T2 and the blast rings
    tx, ty = THROW_T2
    for r in (5.0, 10.0, 15.0, 20.0, 30.0, 40.0):
        ring(acc, "LaneLine", tx, ty, r - 0.06, r + 0.06, math.radians(162), math.radians(198), 0.006)
    bxp, byp = BLAST_PIT
    for r, m in ((0.9, "RingRed"), (3.0, "StripAmber"), (4.5, "RingRed"), (7.5, "LaneLine")):
        ring(acc, m, bxp, byp, r - 0.07, r + 0.07, 0.0, 2 * math.pi, 0.006)
    # the landing pad's ring
    lx, ly, lr = LANDING_PAD
    ring(acc, "StripAmber", lx, ly, lr - 0.4, lr - 0.2, 0.0, 2 * math.pi, 0.006)


def ring(acc, mat, cx, cy, r0, r1, a0, a1, z):
    n = max(8, int((a1 - a0) * r1 / 1.0))
    for k in range(n):
        t0 = a0 + (a1 - a0) * k / n
        t1 = a0 + (a1 - a0) * (k + 1) / n
        acc.quad(mat, [(cx + r0 * math.cos(t0), cy + r0 * math.sin(t0), z), (cx + r1 * math.cos(t0), cy + r1 * math.sin(t0), z),
                       (cx + r1 * math.cos(t1), cy + r1 * math.sin(t1), z), (cx + r0 * math.cos(t1), cy + r0 * math.sin(t1), z)])


# ---------------------------------------------------------------------------------------------- export
def export(objs):
    bpy.ops.object.select_all(action="DESELECT")
    for ob in objs:
        ob.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.export_scene.gltf(filepath=OUT, export_format="GLB", use_selection=True, export_apply=True,
                              export_yup=True, export_normals=True, export_tangents=True, export_extras=True,
                              export_lights=False, export_image_format="AUTO", export_materials="EXPORT")
    externalize_by_name(OUT)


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


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    doc = json.load(open(BRUSHES, encoding="utf-8"))
    acc = Acc()
    dress_brushes(acc, doc["brushes"])
    cliffs(acc)
    tunnel(acc)
    water(acc)
    mountains(acc)
    details(acc)
    objs = acc.build()
    tris = sum(sum(len(p.vertices) - 2 for p in o.data.polygons) for o in objs)
    print(f"FJORD KIT: {len(objs)} meshes, {tris} triangles, {len(_mat_cache)} materials")
    export(objs)
    print("FJORD KIT EXPORTED", OUT, os.path.getsize(OUT))


if __name__ == "__main__":
    main()
