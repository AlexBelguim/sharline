"""Wervik facade kit: the shared authoring contract (grid, materials, geometry, collision, export).

Blender metres, Z up. Every kit piece faces the street at -Y: its origin is the BOTTOM-LEFT corner of the outer
facade plane as seen from the street (x = 0 at the piece's left edge seen from the street, y = 0 on the outer brick
face, z = 0 at its foot), so pieces snap edge to edge along +X and floor on floor along +Z. Walls run from y = 0
(street face) to y = WALL_T (inside face). Collision is convex COL_ volumes with a `phys` id, exactly the Showhome v3
contract (assets/maps/showhome_v3/common.py, art/briefs/MAP_MATERIALS_SPEC.md).

Geometry is accumulated as polygons per material in the piece frame (fast, no modifiers): chamfered boxes, prisms,
lathes, tubes and walls with openings. UVs are metre box projections divided by the material family's repeat_m; the
assembler rewrites facade-skin UVs in world space so the brick bond runs on across every piece seam.
"""
import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
KIT = HERE.parent
ROOT = HERE.parents[4]
sys.path.insert(0, str(ROOT / 'tools'))
sys.path.insert(0, str(ROOT / 'assets/maps/showhome_v3'))
import blender_common as bc  # noqa: E402
import common as C  # noqa: E402  (v3: PHYS ids, col_mesh, collision_rows, export_glb, stage lighting)
from gltf_shared import read as glb_read, save as glb_save  # noqa: E402

import os
TEX = Path(os.environ.get('WV_TEX_DIR', KIT / 'textures'))  # override only for dry runs

# ------------------------------------------------------------------------------------------------ the grid
G = 0.675          # horizontal module: 2 Flemish-bond units (2 x 0.3375) = 3 stretchers (3 x 0.225)
COURSE = 0.075     # brick course (65 mm brick + 10 mm joint); every height below is a whole number of courses
WALL_T = 0.30      # facade wall thickness, outer face y = 0
GF_H = 3.30        # ground-floor storey (44 courses)
UF_H = 3.00        # upper-floor storey (40 courses)
PLINTH = 0.45      # stone base course (6 courses)
WIN_W, WIN_H = 1.05, 2.025          # every window opening (27 courses tall)
SILL_GF, SILL_UF = 0.90, 0.75       # sill heights above the storey's foot
HEAD_GF, HEAD_UF = SILL_GF + WIN_H, SILL_UF + WIN_H   # 2.925 / 2.775
DOOR_W, DOOR_Z = 1.05, 0.15         # front door opening (on a 150 mm blue-stone step), head = HEAD_GF
CARRIAGE_W = 2.40                   # carriage / garage opening, from z = 0 to HEAD_GF
FRAME_Y0, FRAME_Y1 = 0.08, 0.20     # window / door frames sit in the reveal, 80 mm behind the brick face
LINTEL_H, SILL_H = 0.15, 0.08
HOUSE_D = 9.0                       # house depth (party wall length) for roofs and shells
PITCH = 45.0
BAYS = {'1w': 3 * G, '2w': 6 * G, '3w': 9 * G, 'door': 3 * G, 'carriage': 5 * G, '1g': G, '2g': 2 * G}

# ------------------------------------------------------------------------------------------------ materials
try:
    FAMILIES = json.loads((TEX / 'manifest.json').read_text(encoding='utf-8'))['materials']
except FileNotFoundError:
    FAMILIES = {}

# key: (texture family or None, phys, flat linear colour (or tint for textured), roughness, metalness, extras)
MAT = {
    'brick': ('wv_brick_red_flemish', 'brick', None, .82, 0, dict(world_uv=True, skin=True)),
    'brick_low': ('wv_brick_red_flemish', 'brick', None, .82, 0, dict(world_uv=True, skin=True, damp_slot=True)),
    'ridge': (None, 'brick', (.30, .11, .06), .8, 0, {}),
    'plinth': ('wv_stone_plinth', 'concrete', None, .84, 0, dict(world_uv=True)),
    'bluestone': ('wv_bluestone', 'concrete', None, .66, 0, {}),
    'interior': (None, 'drywall', (.105, .098, .092), .92, 0, {}),
    'reveal': ('wv_render_smooth', 'brick', (.80, .78, .74), .88, 0, {}),
    'frame': ('wv_wood_paint_cream', 'wood_thin', None, .52, 0, {}),
    'door': ('wv_wood_paint_green', 'wood_thin', None, .5, 0, {}),
    'door_red': ('wv_wood_paint_oxblood', 'wood_thin', None, .5, 0, {}),
    'shop': ('wv_wood_paint_green_faded', 'wood_thin', None, .62, 0, {}),
    'boards': ('wv_wood_boarding', 'wood_thin', None, .86, 0, {}),
    'shutter': ('wv_shutter_rusted', 'sheet_metal', None, .6, 0, {}),
    'glass': (None, 'glass', (.40, .48, .52), .05, 0, dict(alpha=.32)),
    'shard': (None, 'glass', (.30, .37, .40), .08, 0, dict(alpha=.45)),
    'curtain': (None, 'fabric', (.46, .40, .32), .95, 0, {}),
    'curtain_net': (None, 'fabric', (.62, .60, .55), .95, 0, {}),
    'zinc': ('wv_zinc_seam', 'sheet_metal', None, .55, .7, {}),
    'roof': ('wv_roof_pantile', 'cladding', None, .74, 0, dict(skin_roof=True)),
    'roof_slate': ('wv_roof_slate', 'cladding', None, .66, 0, dict(skin_roof=True)),
    'iron': ('wv_iron_painted', 'metal_heavy', None, .5, 0, {}),
    'canvas': ('wv_awning_canvas', 'fabric', None, .9, 0, {}),
    'concrete': ('wv_concrete_cast', 'concrete', None, .82, 0, {}),
    'terracotta': (None, 'brick', (.36, .13, .07), .82, 0, {}),
    'brass': (None, 'metal_heavy', (.42, .30, .12), .38, .9, {}),
    'dark': (None, 'plastic', (.03, .03, .035), .6, 0, {}),
    'lamp_glass': (None, 'glass', (.78, .72, .56), .2, 0, dict(alpha=.55)),
    'bench_wood': ('wv_wood_paint_green', 'wood_thin', None, .55, 0, {}),
    'tile_floor': ('wv_concrete_tiles', 'paving', None, .82, 0, {}),
    'soil': (None, 'soil', (.06, .045, .035), .95, 0, {}),
    'shelf': (None, 'wood_thin', (.20, .15, .10), .7, 0, {}),
    'galv': (None, 'metal_heavy', (.42, .44, .45), .42, .8, {}),
    'foliage': (None, 'foliage_dense', (.10, .16, .05), .9, 0, {}),
}
SKINS = {  # facade skins (one per house): swapped onto the 'brick' slot by the assembler
    'red_flemish': 'wv_brick_red_flemish', 'red_stretcher': 'wv_brick_red_stretcher',
    'yellow_flemish': 'wv_brick_yellow_flemish', 'yellow_stretcher': 'wv_brick_yellow_stretcher',
    'red_soot': 'wv_brick_red_soot', 'yellow_stained': 'wv_brick_yellow_stained',
    'painted_white': 'wv_brick_painted_white', 'painted_bone': 'wv_brick_painted_bone',
    'painted_sage': 'wv_brick_painted_sage', 'painted_bone_peeling': 'wv_brick_painted_bone_peeling',
    'render': 'wv_render_smooth', 'render_spalled': 'wv_render_spalled',
}
DAMP = {'wv_brick_red_flemish': 'wv_brick_red_damp', 'wv_brick_red_soot': 'wv_brick_red_damp',
        'wv_brick_yellow_flemish': 'wv_brick_yellow_damp', 'wv_brick_yellow_stained': 'wv_brick_yellow_damp'}
_MATS = {}


def rel_path(p):
    p = Path(p).resolve()
    try:
        return str(p.relative_to(ROOT)).replace('\\', '/')
    except ValueError:  # dry runs on scratch textures
        return str(p).replace('\\', '/')


def family_material(name, family, phys, tint=None, rough=.75, metal=0.0, extras=None):
    """A painted Wervik family material (v3 node layout: albedo x tint, normal 0.65, ORM -> rough/metal/AO)."""
    m = bpy.data.materials.get(name)
    if m:
        return m
    m = bc.material(name, (1, 1, 1), rough, metal)
    m['phys'] = phys
    m['texture_family'] = family
    fam = FAMILIES.get(family, {})
    m['repeat_m'] = fam.get('repeat_m', 1.0)
    m['height_range_m'] = fam.get('height_range_m', 0.0)
    nt = m.node_tree
    p = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    alpha_img = bool(fam.get('alpha'))
    for suffix, space in (('', 'sRGB'), ('_normal', 'Non-Color'), ('_orm', 'Non-Color')):
        path = TEX / (family + suffix + '.png')
        if not path.exists():
            continue
        ti = nt.nodes.new('ShaderNodeTexImage')
        ti.image = bpy.data.images.load(str(path), check_existing=True)
        ti.image.colorspace_settings.name = space
        if suffix == '':
            mix = nt.nodes.new('ShaderNodeMix')
            mix.data_type = 'RGBA'
            mix.blend_type = 'MULTIPLY'
            mix.inputs[0].default_value = 1
            mix.inputs[7].default_value = (*(tint or (1, 1, 1)), 1)
            nt.links.new(ti.outputs['Color'], mix.inputs[6])
            nt.links.new(mix.outputs[2], p.inputs['Base Color'])
            if alpha_img:
                nt.links.new(ti.outputs['Alpha'], p.inputs['Alpha'])
                try:
                    m.surface_render_method = 'BLENDED'
                except Exception:
                    pass
        elif suffix == '_normal':
            nm = nt.nodes.new('ShaderNodeNormalMap')
            nm.inputs['Strength'].default_value = .65
            nt.links.new(ti.outputs['Color'], nm.inputs['Color'])
            nt.links.new(nm.outputs['Normal'], p.inputs['Normal'])
        else:
            sep = nt.nodes.new('ShaderNodeSeparateColor')
            nt.links.new(ti.outputs['Color'], sep.inputs['Color'])
            nt.links.new(sep.outputs['Green'], p.inputs['Roughness'])
            nt.links.new(sep.outputs['Blue'], p.inputs['Metallic'])
            group = bpy.data.node_groups.get('glTF Material Output')
            if not group:
                from io_scene_gltf2.blender.com.material_helpers import create_settings_group
                group = create_settings_group('glTF Material Output')
            gn = nt.nodes.new('ShaderNodeGroup')
            gn.node_tree = group
            nt.links.new(sep.outputs['Red'], gn.inputs['Occlusion'])
    h = TEX / (family + '_height.png')
    if h.exists():
        m['height_source'] = rel_path(h)
        m['white_is_high'] = True
    for k, v in (extras or {}).items():
        m[k] = v
    return m


def mat(key):
    """The Blender material for a kit material key (or a texture family name for skins)."""
    if key in _MATS:
        return _MATS[key]
    if key.startswith('wv_'):
        phys = FAMILIES.get(key, {}).get('phys') or 'brick'
        extras = dict(world_uv=True, skin=True) if key in SKINS.values() or key in DAMP.values() else {}
        if key.startswith('wv_roof'):
            extras = dict(skin_roof=True)
        m = family_material('M_WV_' + key, key, phys, None, FAMILIES.get(key, {}).get('roughness', .8),
                            FAMILIES.get(key, {}).get('metalness', 0), extras)
    else:
        fam, phys, col, rough, metal, extras = MAT[key]
        if fam:
            m = family_material('M_WV_' + key.title().replace('_', ''), fam, phys, col, rough, metal, extras)
        else:
            ex = dict(extras)
            alpha = ex.pop('alpha', 1)
            m = bc.material('M_WV_' + key.title().replace('_', ''), col, rough, metal, alpha=alpha)
            m['phys'] = phys
            m['repeat_m'] = 1.0
            for k, v in ex.items():
                m[k] = v
    m['kit_key'] = key
    _MATS[key] = m
    return m


def repeat_of(key):
    if key.startswith('wv_'):
        return FAMILIES.get(key, {}).get('repeat_m', 1.0)
    fam = MAT[key][0]
    return FAMILIES.get(fam, {}).get('repeat_m', 1.0) if fam else 1.0


# ------------------------------------------------------------------------------------------------ geometry
def newell(pts):
    n = Vector((0, 0, 0))
    for i, a in enumerate(pts):
        b = pts[(i + 1) % len(pts)]
        n += Vector(((a.y - b.y) * (a.z + b.z), (a.z - b.z) * (a.x + b.x), (a.x - b.x) * (a.y + b.y)))
    return n


def box_uv(pts, n, rep, rot=False):
    ax = max(range(3), key=lambda k: abs(n[k]))
    if ax == 0:
        uv = [(p.y * (1 if n.x > 0 else -1), p.z) for p in pts]
    elif ax == 1:
        uv = [(p.x * (-1 if n.y > 0 else 1), p.z) for p in pts]
    else:
        uv = [(p.x, p.y * (1 if n.z > 0 else -1)) for p in pts]
    if rot:
        uv = [(v, -u) for u, v in uv]
    return [(u / rep, v / rep) for u, v in uv]


class Piece:
    """Polygons per material in the piece frame, collision volumes, sockets and metadata."""

    def __init__(self, name, category, size=None, **meta):
        self.name = name
        self.category = category
        self.polys = {}
        self.cols = []
        self.sockets = []
        self.meta = dict(meta)
        self.size = size

    # -------------------------------------------------------------- raw polygons
    def poly(self, mk, pts, M=None, rot=False, uv=None, outward=None, uvfn=None):
        """One polygon. outward: a point the normal must face away from (given in the transformed frame).
        uvfn(point) -> (u, v) in metres overrides the box projection (roof slopes, canvas)."""
        pts = [Vector(p) for p in pts]
        if M is not None:
            pts = [M @ p for p in pts]
        n = newell(pts)
        if n.length < 1e-12:
            return
        if outward is not None:
            c = sum(pts, Vector()) / len(pts)
            if n.dot(c - Vector(outward)) < 0:
                pts.reverse()
                n = -n
        if uvfn is not None:
            rep = repeat_of(mk)
            uv = [(a / rep, b / rep) for a, b in (uvfn(p) for p in pts)]
        self.polys.setdefault(mk, []).append((pts, uv or box_uv(pts, n.normalized(), repeat_of(mk), rot)))

    def hull_faces(self, mk, verts, faces, M=None, rot=False):
        vs = [Vector(v) for v in verts]
        if M is not None:
            vs = [M @ v for v in vs]
        c = sum(vs, Vector()) / len(vs)
        for f in faces:
            self.poly(mk, [vs[i] for i in f], rot=rot, outward=c)

    # -------------------------------------------------------------- primitives
    def box(self, mk, lo, hi, c=0.0, M=None, rot=False, faces='all'):
        """Axis-aligned box lo..hi (piece frame, before M), chamfered by c on every edge."""
        lo, hi = Vector(lo), Vector(hi)
        ctr, h = (lo + hi) / 2, (hi - lo) / 2
        c = min(c, *(h * .45)) if c > 0 else 0
        if c <= 0:
            vs = [ctr + Vector((sx * h.x, sy * h.y, sz * h.z)) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
            idx = lambda sx, sy, sz: ((sx > 0) * 4 + (sy > 0) * 2 + (sz > 0))  # noqa: E731
            fs = [[idx(1, a, b) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))],
                  [idx(-1, a, b) for a, b in ((-1, -1), (-1, 1), (1, 1), (1, -1))],
                  [idx(a, 1, b) for a, b in ((-1, -1), (-1, 1), (1, 1), (1, -1))],
                  [idx(a, -1, b) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))],
                  [idx(a, b, 1) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))],
                  [idx(a, b, -1) for a, b in ((-1, -1), (-1, 1), (1, 1), (1, -1))]]
            names = ['+x', '-x', '+y', '-y', '+z', '-z']
            for f, nm in zip(fs, names):
                if faces == 'all' or nm in faces:
                    self.poly(mk, [vs[i] for i in f], M, rot, outward=ctr if M is None else M @ ctr)
            return
        V = {}
        for sx in (-1, 1):
            for sy in (-1, 1):
                for sz in (-1, 1):
                    V[(sx, sy, sz, 0)] = ctr + Vector((sx * h.x, sy * (h.y - c), sz * (h.z - c)))
                    V[(sx, sy, sz, 1)] = ctr + Vector((sx * (h.x - c), sy * h.y, sz * (h.z - c)))
                    V[(sx, sy, sz, 2)] = ctr + Vector((sx * (h.x - c), sy * (h.y - c), sz * h.z))
        out = ctr if M is None else M @ ctr
        S2 = ((-1, -1), (1, -1), (1, 1), (-1, 1))
        for s in (-1, 1):
            self.poly(mk, [V[(s, a, b, 0)] for a, b in S2], M, rot, outward=out)
            self.poly(mk, [V[(a, s, b, 1)] for a, b in S2], M, rot, outward=out)
            self.poly(mk, [V[(a, b, s, 2)] for a, b in S2], M, rot, outward=out)
        for a in (-1, 1):
            for b in (-1, 1):
                self.poly(mk, [V[(a, b, -1, 0)], V[(a, b, -1, 1)], V[(a, b, 1, 1)], V[(a, b, 1, 0)]], M, rot,
                          outward=out)
                self.poly(mk, [V[(a, -1, b, 0)], V[(a, -1, b, 2)], V[(a, 1, b, 2)], V[(a, 1, b, 0)]], M, rot,
                          outward=out)
                self.poly(mk, [V[(-1, a, b, 1)], V[(-1, a, b, 2)], V[(1, a, b, 2)], V[(1, a, b, 1)]], M, rot,
                          outward=out)
        for sx in (-1, 1):
            for sy in (-1, 1):
                for sz in (-1, 1):
                    self.poly(mk, [V[(sx, sy, sz, 0)], V[(sx, sy, sz, 1)], V[(sx, sy, sz, 2)]], M, rot, outward=out)

    def beam_x(self, mk, x0, x1, y0, y1, z0, z1, c=0.0, caps=True, M=None):
        """A bar along X whose four long edges are chamfered by c; its ends stay square, so runs of pieces meet
        without a notch at the seam (plinths, cornices, string courses, gutters)."""
        c = min(c, (y1 - y0) * .45, (z1 - z0) * .45)
        prof = [(y0 + c, z0), (y1 - c, z0), (y1, z0 + c), (y1, z1 - c), (y1 - c, z1), (y0 + c, z1), (y0, z1 - c),
                (y0, z0 + c)] if c > 0 else [(y0, z0), (y1, z0), (y1, z1), (y0, z1)]
        ctr = Vector(((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2))
        out = ctr if M is None else M @ ctr
        n = len(prof)
        for i in range(n):
            (ya, za), (yb, zb) = prof[i], prof[(i + 1) % n]
            self.poly(mk, [(x0, ya, za), (x1, ya, za), (x1, yb, zb), (x0, yb, zb)], M, outward=out)
        if caps:
            for x, d in ((x0, 1), (x1, -1)):
                o = Vector((x + d, ctr.y, ctr.z))
                self.poly(mk, [(x, y, z) for y, z in prof], M, outward=(M @ o) if M is not None else o)

    def prism(self, mk, outline, y0, y1, M=None, rot=False, caps=True, sides=True):
        """Extrude a polygon given in (x, z) along y from y0 (front) to y1 (back)."""
        f = [Vector((x, y0, z)) for x, z in outline]
        b = [Vector((x, y1, z)) for x, z in outline]
        ctr = sum(f + b, Vector()) / (2 * len(f))
        out = ctr if M is None else M @ ctr
        if caps:
            self.poly(mk, f, M, rot, outward=(M @ (ctr + Vector((0, 1, 0)))) if M else ctr + Vector((0, 1, 0)))
            self.poly(mk, b, M, rot, outward=(M @ (ctr - Vector((0, 1, 0)))) if M else ctr - Vector((0, 1, 0)))
        if sides:
            n = len(f)
            area = sum(outline[i][0] * outline[(i + 1) % n][1] - outline[(i + 1) % n][0] * outline[i][1]
                       for i in range(n))
            for i in range(n):
                j = (i + 1) % n
                q = [f[j], f[i], b[i], b[j]] if area > 0 else [f[i], f[j], b[j], b[i]]
                self.poly(mk, q, M, rot)
        del out

    def tube(self, mk, p0, p1, r, seg=10, r1=None, caps=True, rot=False):
        """Cylinder / frustum from p0 to p1."""
        p0, p1 = Vector(p0), Vector(p1)
        ax = (p1 - p0)
        q = ax.normalized().to_track_quat('Z', 'Y')
        R = q.to_matrix()
        r1 = r if r1 is None else r1
        ring0 = [p0 + R @ Vector((math.cos(2 * math.pi * k / seg) * r, math.sin(2 * math.pi * k / seg) * r, 0))
                 for k in range(seg)]
        ring1 = [p1 + R @ Vector((math.cos(2 * math.pi * k / seg) * r1, math.sin(2 * math.pi * k / seg) * r1, 0))
                 for k in range(seg)]
        for k in range(seg):
            j = (k + 1) % seg
            self.poly(mk, [ring0[k], ring0[j], ring1[j], ring1[k]], rot=rot, outward=(p0 + p1) / 2)
        if caps:
            self.poly(mk, ring0[::-1], rot=rot, outward=p1)
            self.poly(mk, ring1, rot=rot, outward=p0)

    def lathe(self, mk, profile, centre=(0, 0, 0), seg=12, rot=False):
        """Surface of revolution about the vertical axis through centre; profile = [(r, z), ...] bottom to top."""
        cx, cy, cz = centre
        rings = [[Vector((cx + r * math.cos(2 * math.pi * k / seg), cy + r * math.sin(2 * math.pi * k / seg), cz + z))
                  for k in range(seg)] for r, z in profile]
        for a, b in zip(rings[:-1], rings[1:]):
            for k in range(seg):
                j = (k + 1) % seg
                q = [a[k], a[j], b[j], b[k]]
                c = Vector((cx, cy, (q[0].z + q[2].z) / 2))
                self.poly(mk, q, rot=rot, outward=c)
        if profile[0][0] > 1e-4:
            self.poly(mk, rings[0][::-1], rot=rot, outward=Vector((cx, cy, cz + profile[0][1] + 1)))
        if profile[-1][0] > 1e-4:
            self.poly(mk, rings[-1], rot=rot, outward=Vector((cx, cy, cz + profile[-1][1] - 1)))

    def wall(self, mk, x0, x1, z0, z1, holes=(), y0=0.0, y1=WALL_T, back='interior', reveal=None, ends=True,
             top=True, bottom=False, M=None, split_z=None, mk_low=None):
        """A wall slab with rectangular openings (x, z rectangles). Front face quads come from a cut grid of every
        opening edge, so there are no T junctions; each opening gets its four reveal faces. split_z / mk_low: front
        quads below split_z take mk_low (the damp strip slot)."""
        holes = [tuple(h[:4]) for h in holes]
        self.wall_profile(mk, [(x0, z1), (x1, z1)], z0, holes, y0, y1, back, reveal, ends, top, bottom, M, split_z,
                          mk_low)

    def wall_profile(self, mk, top, z0, holes=(), y0=0.0, y1=WALL_T, back='interior', reveal=None, ends=True,
                     top_faces=True, bottom=False, M=None, split_z=None, mk_low=None):
        """A wall whose top follows a polyline `top` [(x, z), ...] with increasing x (equal x = a vertical step),
        bottom at z0, rectangular holes (x0, x1, z0, z1). Used for plain walls and every gable outline."""
        rv = reveal or mk

        def P(k, pts, out):
            o = Vector(out)
            self.poly(k, pts, M, outward=(M @ o) if M is not None else o)

        def ztop(x, side):
            # top height just right (side=+1) or left (side=-1) of x
            for (xa, za), (xb, zb) in zip(top[:-1], top[1:]):
                if xb - xa < 1e-9:
                    continue
                if (side > 0 and xa - 1e-9 <= x < xb - 1e-9) or (side < 0 and xa + 1e-9 < x <= xb + 1e-9):
                    return za + (zb - za) * (x - xa) / (xb - xa)
            return top[-1][1] if side < 0 else top[0][1]

        def inside(x, z):
            return any(h[0] - 1e-6 <= x <= h[1] + 1e-6 and h[2] - 1e-6 <= z <= h[3] + 1e-6 for h in holes)
        xs = sorted({*[p[0] for p in top], *[h[0] for h in holes], *[h[1] for h in holes]})
        for i in range(len(xs) - 1):
            xa, xb = xs[i], xs[i + 1]
            if xb - xa < 1e-9:
                continue
            ta, tb = ztop(xa, 1), ztop(xb, -1)
            zs = sorted({z0, *[z for h in holes if h[0] < (xa + xb) / 2 < h[1] for z in (h[2], h[3])],
                         *([split_z] if split_z and z0 < split_z < min(ta, tb) else [])})
            zs = [z for z in zs if z < min(ta, tb) - 1e-9]
            for k, zc in enumerate(zs):
                zn = zs[k + 1] if k + 1 < len(zs) else None
                cx = (xa + xb) / 2
                if zn is not None:
                    if inside(cx, (zc + zn) / 2):
                        continue
                    quad = [(xa, zc), (xb, zc), (xb, zn), (xa, zn)]
                else:
                    if inside(cx, zc + 1e-4):
                        continue
                    quad = [(xa, zc), (xb, zc), (xb, tb), (xa, ta)]
                cz = sum(q[1] for q in quad) / 4
                fk = mk_low if (mk_low and split_z and cz < split_z) else mk
                P(fk, [(x, y0, z) for x, z in quad], (cx, y0 + 1, cz))
                if back:
                    P(back, [(x, y1, z) for x, z in quad], (cx, y1 - 1, cz))
            if top_faces:
                cz = (ta + tb) / 2 - 1
                P(mk, [(xa, y0, ta), (xb, y0, tb), (xb, y1, tb), (xa, y1, ta)], ((xa + xb) / 2, (y0 + y1) / 2, cz))
        if top_faces:  # vertical steps of the top line
            for (xa, za), (xb, zb) in zip(top[:-1], top[1:]):
                if abs(xb - xa) < 1e-9 and abs(zb - za) > 1e-9:
                    lo, hi = min(za, zb), max(za, zb)
                    side = -1 if zb > za else 1   # rising step faces left (-x), falling step faces right
                    P(mk, [(xa, y0, lo), (xa, y1, lo), (xa, y1, hi), (xa, y0, hi)], (xa - side, (y0 + y1) / 2, (lo + hi) / 2))
        ym = (y0 + y1) / 2
        for h in holes:
            hx0, hx1, hz0, hz1 = h
            zm, xm = (hz0 + hz1) / 2, (hx0 + hx1) / 2
            P(rv, [(hx0, y0, hz0), (hx0, y1, hz0), (hx0, y1, hz1), (hx0, y0, hz1)], (hx0 - 1, ym, zm))
            P(rv, [(hx1, y0, hz0), (hx1, y0, hz1), (hx1, y1, hz1), (hx1, y1, hz0)], (hx1 + 1, ym, zm))
            P(rv, [(hx0, y0, hz1), (hx0, y1, hz1), (hx1, y1, hz1), (hx1, y0, hz1)], (xm, ym, hz1 + 1))
            if hz0 > z0 + 1e-6:
                P(rv, [(hx0, y0, hz0), (hx1, y0, hz0), (hx1, y1, hz0), (hx0, y1, hz0)], (xm, ym, hz0 - 1))
        if ends:
            for x, za, side in ((top[0][0], ztop(top[0][0], 1), -1), (top[-1][0], ztop(top[-1][0], -1), 1)):
                zs = sorted({z0, za, *[z for hh in holes if abs(hh[0] - x) < 1e-6 or abs(hh[1] - x) < 1e-6
                                       for z in (hh[2], hh[3])]})
                for k in range(len(zs) - 1):
                    if inside(x, (zs[k] + zs[k + 1]) / 2):
                        continue
                    P(mk, [(x, y0, zs[k]), (x, y1, zs[k]), (x, y1, zs[k + 1]), (x, y0, zs[k + 1])],
                      (x - side, ym, (zs[k] + zs[k + 1]) / 2))
        if bottom:
            for i in range(len(xs) - 1):
                if xs[i + 1] - xs[i] < 1e-9 or inside((xs[i] + xs[i + 1]) / 2, z0):
                    continue
                P(mk, [(xs[i], y0, z0), (xs[i + 1], y0, z0), (xs[i + 1], y1, z0), (xs[i], y1, z0)],
                  ((xs[i] + xs[i + 1]) / 2, ym, z0 + 1))

    # -------------------------------------------------------------- collision and sockets
    def col_box(self, name, lo, hi, phys, kind='solid', walkable=True, M=None):
        lo, hi = Vector(lo), Vector(hi)
        vs = [Vector((x, y, z)) for x in (lo.x, hi.x) for y in (lo.y, hi.y) for z in (lo.z, hi.z)]
        if M is not None:
            vs = [M @ v for v in vs]
        faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
        self.cols.append(dict(name=name, verts=[tuple(v) for v in vs], faces=faces, phys=phys, kind=kind,
                              walkable=walkable))

    def col_prism(self, name, outline, y0, y1, phys, kind='solid', walkable=True, M=None):
        """Convex prism from a convex (x, z) outline, extruded y0..y1."""
        n = len(outline)
        vs = [Vector((x, y0, z)) for x, z in outline] + [Vector((x, y1, z)) for x, z in outline]
        if M is not None:
            vs = [M @ v for v in vs]
        faces = [tuple(range(n)), tuple(range(n, 2 * n))] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
        self.cols.append(dict(name=name, verts=[tuple(v) for v in vs], faces=faces, phys=phys, kind=kind,
                              walkable=walkable))

    def socket(self, name, loc, yaw=0.0, **props):
        self.sockets.append((name, tuple(loc), yaw, props))


# ------------------------------------------------------------------------------------------------ to Blender
def build_object(name, polys, mk):
    verts, faces, uvs = [], [], []
    vid = {}
    for pts, uv in polys:
        f = []
        for p in pts:
            key = (round(p.x, 5), round(p.y, 5), round(p.z, 5))
            if key not in vid:
                vid[key] = len(verts)
                verts.append(tuple(p))
            f.append(vid[key])
        if len(set(f)) < 3:
            continue
        faces.append(f)
        uvs.append(uv)
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    layer = me.uv_layers.new(name='UVMap')
    li = 0
    for poly, uv in zip(me.polygons, uvs):
        for k in range(poly.loop_total):
            layer.data[poly.loop_start + k].uv = uv[k]
        li += poly.loop_total
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(mat(mk))
    bc.shade_smooth(ob, 32)
    return ob


def realize(piece, loc=(0, 0, 0), collection=None):
    """Create the piece in Blender: root empty WVK_<name> (custom props), one mesh per material, COL_ volumes,
    sockets. Returns (root, meshes, cols)."""
    col = collection or bc.collection('WVK_' + piece.category)
    root = bpy.data.objects.new('WVK_' + piece.name, None)
    col.objects.link(root)
    root.empty_display_size = .3
    root['kit_piece'] = piece.name
    root['category'] = piece.category
    for k, v in piece.meta.items():
        root[k] = json.dumps(v) if isinstance(v, (dict, list)) else v
    if piece.size:
        root['size_m'] = list(piece.size)
    meshes = []
    for mk, polys in piece.polys.items():
        ob = build_object('WVK_' + piece.name + '_' + mk, polys, mk)
        for c in list(ob.users_collection):
            c.objects.unlink(ob)
        col.objects.link(ob)
        ob.parent = root
        meshes.append(ob)
    cols = []
    for c in piece.cols:
        co = C.col_mesh(piece.name + '_' + c['name'], c['verts'], c['faces'], c['phys'], c['kind'], c['walkable'])
        co.parent = root
        cols.append(co)
    for name, p, yaw, props in piece.sockets:
        e = bpy.data.objects.new('WVK_SOCKET_' + piece.name + '_' + name, None)
        col.objects.link(e)
        e.empty_display_type = 'ARROWS'
        e.empty_display_size = .15
        e.location = p
        e.rotation_euler = (0, 0, math.radians(yaw))
        for k, v in props.items():
            e[k] = v
        e.parent = root
    root.location = loc
    bpy.context.view_layer.update()
    return root, meshes, cols


def tris(objs):
    n = 0
    for o in objs:
        if o.type == 'MESH':
            o.data.calc_loop_triangles()
            n += len(o.data.loop_triangles)
    return n


# ------------------------------------------------------------------------------------------------ GLB export
_PIX = {}


def _pixel_key(path):
    """Pixel identity of a PNG (Blender has no PIL): file bytes first, decoded pixels as the fallback key."""
    import hashlib
    import numpy as np
    img = bpy.data.images.load(str(path))
    try:
        arr = np.empty(len(img.pixels), np.float32)
        img.pixels.foreach_get(arr)
        return hashlib.sha256(str(tuple(img.size)).encode() + np.round(arr * 255).astype(np.uint8).tobytes()).hexdigest()
    finally:
        bpy.data.images.remove(img)


def texture_index():
    if not _PIX:
        for p in TEX.glob('*.png'):
            _PIX[_pixel_key(p)] = p
    return _PIX


def export_piece(root, path, tmp_dir):
    """GLB of the root's meshes and sockets (never COL_). Images are written by the exporter, then pointed back at
    the family PNGs in kit/textures (same pixels), so no texture is duplicated."""
    objs = [root] + [o for o in root.children_recursive if not o.name.startswith('COL_')]
    C.audit_visuals([o for o in objs if o.type == 'MESH' and not o.name.startswith('COL_')])
    bpy.ops.object.select_all(action='DESELECT')
    for ob in objs:
        ob.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.export_scene.gltf(filepath=str(path), export_format='GLB', use_selection=True, export_apply=True,
                              export_yup=True, export_normals=True, export_tangents=True, export_extras=True,
                              export_lights=False, export_image_format='AUTO',
                              export_import_convert_lighting_mode='RAW')
    j, buf = glb_read(path)
    if j.get('images'):
        import os
        tmp_dir = Path(tmp_dir)
        tmp_dir.mkdir(parents=True, exist_ok=True)
        idx = texture_index()
        from gltf_shared import externalize
        j, _ = externalize(path, tmp_dir)
        for im in j.get('images', []):
            p = (Path(path).parent / im['uri']).resolve()
            key = _pixel_key(p)
            if key in idx:
                try:
                    im['uri'] = os.path.relpath(idx[key], Path(path).parent).replace('\\', '/')
                except ValueError:  # dry runs: textures on another drive
                    im['uri'] = Path(idx[key]).as_posix()
        j2, buf2 = glb_read(path)
        j2['images'] = j['images']
        glb_save(path, j2, buf2)
    return path
