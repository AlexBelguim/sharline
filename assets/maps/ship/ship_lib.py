"""Shared helpers for Rain's ship interior (procedural Blender architecture, no TRELLIS).

Frame (design = Blender world): metres, Z up, the nose faces -Y like every asset (art/STYLE_GUIDE.md).
- Y = LAYOUT.md's "metres from the canopy glass": 0 at the canopy base at the nose, 32 at the closed ramp.
- X = -(LAYOUT y): starboard (Rain's right when she faces the nose) is -X, port is +X.
- The deck is Z = 0. glTF / Bevy: (x, y, z)_design -> (x, z, -y)_bevy.

Geometry is accumulated in buckets keyed by (room, material) and written out as one mesh per bucket, so the
whole interior costs about one draw call per room and material. Pieces the game may move or swap (screens, doors,
the hatch cover, the FOL_ plants) get their own named nodes. Library props keep their own meshes (custom normals)
and are joined per room and material.
"""
import json
import math
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
TEX = HERE / "textures"
V2 = ROOT / "assets/maps/showhome/textures/v2"
DETAIL = ROOT / "art/textures"
PROPS = ROOT / "game/assets/props"
OUT_GAME = ROOT / "game/assets/maps/ship"
V2_MANIFEST = json.loads((V2 / "manifest.json").read_text(encoding="utf8"))["materials"]

PHYS = {"glass", "wood_thin", "wood_thick", "sheet_metal", "metal_heavy", "drywall", "concrete", "brick", "cladding",
        "foliage_thin", "foliage_dense", "fabric", "plastic", "soil", "grass", "gravel", "sand", "asphalt", "paving",
        "water"}


def srgb(r, g, b):
    """sRGB 0-255 -> linear 0-1 (Blender base colours are linear)."""
    def f(c):
        c /= 255.0
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return (f(r), f(g), f(b))


# Game palette, linear.
P = dict(
    cream=srgb(226, 214, 188), cream_l=srgb(238, 230, 210), sage=srgb(134, 150, 118), sage_d=srgb(96, 114, 88),
    sage_l=srgb(176, 190, 160), clay=srgb(186, 98, 68), clay_d=srgb(150, 74, 52), slate=srgb(72, 80, 92),
    slate_d=srgb(46, 52, 60), slate_l=srgb(118, 126, 136), honey=srgb(214, 150, 84), walnut=srgb(150, 92, 52),
    violet=srgb(124, 82, 226), sand=srgb(196, 172, 128), terracotta=srgb(184, 96, 64), leaf=srgb(98, 142, 72),
    leaf_d=srgb(62, 104, 52), soil=srgb(58, 42, 30), steel=srgb(150, 150, 152),
)
WARM = (1.0, 0.80, 0.58)        # ~2700 K
WARM_SOFT = (1.0, 0.86, 0.68)

# ============================================================================================== materials
# key: (name, phys, kind, args). kind: flat | v2 (painted v2 family: albedo x tint, normal, ORM) | img (project
# texture x tint) | detail (art/textures grey detail x tint) | emit (emissive colour) | emit_img (emissive texture)
MATS = {
    # painted metal
    "paint_cream": ("PaintCream", "sheet_metal", "v2", dict(tex="truck_paint_white", tint=P["cream"], rough=.62)),
    "paint_cream_l": ("PaintCreamLight", "sheet_metal", "v2", dict(tex="truck_paint_white", tint=P["cream_l"], rough=.6)),
    "paint_sage": ("PaintSage", "sheet_metal", "v2", dict(tex="truck_paint_white", tint=P["sage"], rough=.64)),
    "paint_sage_d": ("PaintSageDeep", "sheet_metal", "v2", dict(tex="truck_paint_white", tint=P["sage_d"], rough=.64)),
    "paint_clay": ("PaintClay", "sheet_metal", "v2", dict(tex="truck_paint_white", tint=P["clay"], rough=.6)),
    "paint_honey": ("PaintHoney", "sheet_metal", "v2", dict(tex="truck_paint_white", tint=srgb(208, 160, 86), rough=.45)),
    "glass_dark": ("GlassDark", "glass", "flat", dict(color=srgb(34, 48, 62), rough=.08, metal=.3)),
    "hull_dark": ("HullDark", "metal_heavy", "flat", dict(color=srgb(30, 34, 40), rough=.5, metal=.3)),
    "engine_glow": ("EngineGlow", "plastic", "emit", dict(color=srgb(150, 215, 255), strength=5.0)),
    "slate": ("SlateFrame", "metal_heavy", "detail", dict(img="worn_paint_s.png", tint=P["slate"], rough=.55, metal=.25, rep=1.2)),
    "slate_d": ("SlateDark", "metal_heavy", "detail", dict(img="worn_paint_s.png", tint=P["slate_d"], rough=.6, metal=.2, rep=1.2)),
    "deck": ("DeckPlate", "metal_heavy", "img", dict(img="deck_plate.png", tint=srgb(160, 166, 170), rough=.62, metal=.25, rep=1.0)),
    "deck_cream": ("DeckCream", "sheet_metal", "img", dict(img="deck_plate.png", tint=srgb(240, 230, 208), rough=.7, rep=1.0)),
    # wood
    "wood": ("WoodHoney", "wood_thin", "img", dict(img="wood_honey.png", tint=(1, 1, 1), rough=.55, rep=1.6)),
    "wood_dark": ("WoodWalnut", "wood_thin", "img", dict(img="wood_honey.png", tint=srgb(176, 128, 98), rough=.55, rep=1.6)),
    "floor_wood": ("FloorPlanks", "wood_thick", "v2", dict(tex="floor_oak_worn", tint=srgb(255, 236, 214), rough=.6)),
    "pegboard": ("Pegboard", "wood_thin", "img", dict(img="pegboard.png", tint=(1, 1, 1), rough=.7, rep=1.0)),
    # fabric
    "fab_sage": ("FabricSage", "fabric", "detail", dict(img="fabric_soft_s.png", tint=P["sage"], rough=.9, rep=.5)),
    "fab_sage_d": ("FabricSageDeep", "fabric", "detail", dict(img="fabric_soft_s.png", tint=P["sage_d"], rough=.9, rep=.5)),
    "fab_clay": ("FabricClay", "fabric", "detail", dict(img="fabric_soft_s.png", tint=P["clay"], rough=.9, rep=.5)),
    "fab_cream": ("FabricCream", "fabric", "detail", dict(img="fabric_soft_s.png", tint=P["cream_l"], rough=.92, rep=.5)),
    "fab_honey": ("FabricHoney", "fabric", "detail", dict(img="fabric_soft_s.png", tint=srgb(204, 156, 96), rough=.9, rep=.5)),
    "canvas": ("CanvasStrap", "fabric", "detail", dict(img="fabric_ripstop_s.png", tint=srgb(150, 140, 104), rough=.85, rep=.4)),
    "strap_clay": ("StrapClay", "fabric", "detail", dict(img="fabric_ripstop_s.png", tint=P["clay_d"], rough=.85, rep=.4)),
    "strap_sage": ("StrapSage", "fabric", "detail", dict(img="fabric_ripstop_s.png", tint=P["sage_d"], rough=.85, rep=.4)),
    "burlap": ("Burlap", "fabric", "detail", dict(img="fabric_soft_s.png", tint=srgb(176, 150, 110), rough=.95, rep=.3)),
    "rug_runner": ("RugRunner", "fabric", "img", dict(img="rug_runner.png", tint=(1, 1, 1), rough=.95, rep=None)),
    "rubber": ("RubberMat", "plastic", "detail", dict(img="polymer_stipple_s.png", tint=srgb(64, 70, 74), rough=.85, rep=.6)),
    "mat_sage": ("MatSage", "plastic", "detail", dict(img="polymer_stipple_s.png", tint=P["sage"], rough=.85, rep=.6)),
    "mat_clay": ("MatClay", "plastic", "detail", dict(img="polymer_stipple_s.png", tint=P["clay"], rough=.85, rep=.6)),
    # metal / misc
    "steel": ("BrushedSteel", "sheet_metal", "detail", dict(img="brushed_metal_s.png", tint=P["steel"], rough=.35, metal=.85, rep=.5)),
    "brass": ("Brass", "sheet_metal", "flat", dict(color=srgb(196, 150, 84), rough=.35, metal=.85)),
    "dark": ("DarkPlastic", "plastic", "flat", dict(color=srgb(36, 40, 46), rough=.6)),
    "ceramic": ("Ceramic", "plastic", "flat", dict(color=srgb(236, 230, 218), rough=.3)),
    "terracotta": ("Terracotta", "plastic", "detail", dict(img="worn_paint_s.png", tint=P["terracotta"], rough=.8, rep=.5)),
    "pot_cream": ("PotCream", "plastic", "flat", dict(color=P["cream_l"], rough=.5)),
    "pot_sage": ("PotSage", "plastic", "flat", dict(color=P["sage"], rough=.5)),
    "soil": ("Soil", "soil", "flat", dict(color=P["soil"], rough=.95)),
    "leaf": ("Leaf", "foliage_thin", "flat", dict(color=P["leaf"], rough=.6, double=True)),
    "leaf_d": ("LeafDeep", "foliage_thin", "flat", dict(color=P["leaf_d"], rough=.6, double=True)),
    "tomato": ("Tomato", "foliage_thin", "flat", dict(color=srgb(200, 60, 40), rough=.4)),
    "glass": ("Glass", "glass", "flat", dict(color=srgb(196, 222, 232), rough=.05, alpha=.10)),
    "glass_frost": ("GlassFrosted", "glass", "flat", dict(color=srgb(220, 230, 232), rough=.3, alpha=.45)),
    "mirror": ("Mirror", "glass", "flat", dict(color=srgb(190, 204, 210), rough=.08, metal=.9)),
    "paper": ("Paper", "fabric", "flat", dict(color=srgb(236, 228, 210), rough=.9)),
    "target": ("TargetFace", "wood_thin", "img", dict(img="target_face.png", tint=(1, 1, 1), rough=.85, rep=None)),
    "photo": ("Photo", "plastic", "img", dict(img="photo_snapshot.png", tint=(1, 1, 1), rough=.4, rep=None)),
    "signs": ("DoorSigns", "plastic", "img", dict(img="door_signs.png", tint=(1, 1, 1), rough=.5, rep=None)),
    # light and screens (emissive)
    "light_panel": ("LightPanel", "plastic", "emit", dict(color=srgb(255, 232, 196), strength=4.0)),
    "light_strip": ("LightStrip", "plastic", "emit", dict(color=srgb(255, 214, 160), strength=3.0)),
    "light_bulb": ("LightBulb", "glass", "emit", dict(color=srgb(255, 226, 180), strength=8.0)),
    "led_violet": ("LedViolet", "plastic", "emit", dict(color=srgb(150, 110, 255), strength=3.0)),
    "led_sage": ("LedSage", "plastic", "emit", dict(color=srgb(170, 230, 160), strength=2.5)),
    "led_honey": ("LedHoney", "plastic", "emit", dict(color=srgb(255, 190, 110), strength=3.0)),
    "led_clay": ("LedClay", "plastic", "emit", dict(color=srgb(255, 130, 90), strength=2.5)),
    "pad_glow": ("PadGlow", "plastic", "emit", dict(color=srgb(186, 236, 170), strength=2.2)),
    "grow_off": ("GrowLightOff", "plastic", "flat", dict(color=srgb(236, 232, 222), rough=.3)),
    "scr_flight": ("ScreenFlight", "glass", "emit_img", dict(img="screen_flight.png", strength=1.6)),
    "scr_comms": ("ScreenComms", "glass", "emit_img", dict(img="screen_comms.png", strength=1.6)),
    "scr_log": ("ScreenLog", "glass", "emit_img", dict(img="screen_log.png", strength=1.6)),
    "scr_settings": ("ScreenSettings", "glass", "emit_img", dict(img="screen_settings.png", strength=1.6)),
    "scr_locker": ("ScreenLocker", "glass", "emit_img", dict(img="screen_locker.png", strength=1.6)),
    "scr_gauges": ("ScreenGauges", "glass", "emit_img", dict(img="screen_gauges.png", strength=1.4)),
}
_MAT_CACHE = {}


def _principled(m):
    return next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")


def _image(path, colorspace="sRGB"):
    im = bpy.data.images.load(str(path), check_existing=True)
    im.colorspace_settings.name = colorspace
    return im


def mat(key):
    """The Blender material for a palette key (created on first use). Every material carries `phys`."""
    if key in _MAT_CACHE:
        return _MAT_CACHE[key]
    if key not in MATS:
        m = bpy.data.materials.get(key)
        if m is None:
            raise KeyError(key)
        _MAT_CACHE[key] = m
        return m
    name, phys, kind, a = MATS[key]
    m = bpy.data.materials.new("M_SHIP_" + name)
    m.use_nodes = True
    nt = m.node_tree
    p = _principled(m)
    p.inputs["Roughness"].default_value = a.get("rough", .6)
    p.inputs["Metallic"].default_value = a.get("metal", 0.0)
    repeat = 1.0
    if kind == "flat":
        p.inputs["Base Color"].default_value = (*a["color"], 1)
    elif kind in ("img", "detail"):
        path = TEX / a["img"] if kind == "img" or (TEX / a["img"]).exists() else DETAIL / a["img"]
        ti = nt.nodes.new("ShaderNodeTexImage")
        ti.image = _image(path)
        tint = a["tint"]
        if kind == "detail":                       # grey detail images average ~0.41 linear
            tint = tuple(min(1.0, c / 0.41) for c in tint)
        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs[0].default_value = 1.0
        mix.inputs[7].default_value = (*tint, 1)
        nt.links.new(ti.outputs["Color"], mix.inputs[6])
        nt.links.new(mix.outputs[2], p.inputs["Base Color"])
        repeat = a.get("rep") or 1.0
        m["uv_mode"] = "fit" if a.get("rep", 1) is None else "world"
    elif kind == "v2":
        tex = a["tex"]
        repeat = V2_MANIFEST.get(tex, {}).get("repeat_m", 1)
        for suffix, space in (("", "sRGB"), ("_normal", "Non-Color"), ("_orm", "Non-Color")):
            path = V2 / (tex + suffix + ".png")
            if not path.exists():
                continue
            ti = nt.nodes.new("ShaderNodeTexImage")
            ti.image = _image(path, space)
            if suffix == "":
                mix = nt.nodes.new("ShaderNodeMix")
                mix.data_type = "RGBA"
                mix.blend_type = "MULTIPLY"
                mix.inputs[0].default_value = 1
                mix.inputs[7].default_value = (*a["tint"], 1)
                nt.links.new(ti.outputs["Color"], mix.inputs[6])
                nt.links.new(mix.outputs[2], p.inputs["Base Color"])
            elif suffix == "_normal":
                nm = nt.nodes.new("ShaderNodeNormalMap")
                nm.inputs["Strength"].default_value = .5
                nt.links.new(ti.outputs["Color"], nm.inputs["Color"])
                nt.links.new(nm.outputs["Normal"], p.inputs["Normal"])
            else:
                sep = nt.nodes.new("ShaderNodeSeparateColor")
                nt.links.new(ti.outputs["Color"], sep.inputs["Color"])
                nt.links.new(sep.outputs["Green"], p.inputs["Roughness"])
                nt.links.new(sep.outputs["Blue"], p.inputs["Metallic"])
    elif kind == "emit":
        p.inputs["Base Color"].default_value = (*a["color"], 1)
        p.inputs["Emission Color"].default_value = (*a["color"], 1)
        p.inputs["Emission Strength"].default_value = a["strength"]
    elif kind == "emit_img":
        ti = nt.nodes.new("ShaderNodeTexImage")
        ti.image = _image(TEX / a["img"])
        nt.links.new(ti.outputs["Color"], p.inputs["Base Color"])
        nt.links.new(ti.outputs["Color"], p.inputs["Emission Color"])
        p.inputs["Emission Strength"].default_value = a["strength"]
        p.inputs["Roughness"].default_value = .25
        m["uv_mode"] = "fit"
    if a.get("alpha", 1.0) < 1.0:
        p.inputs["Alpha"].default_value = a["alpha"]
        try:
            m.surface_render_method = "BLENDED"
        except Exception:
            pass
        m.use_backface_culling = False
    elif a.get("double"):
        m.use_backface_culling = False
    else:
        m.use_backface_culling = True
    m["phys"] = phys
    m["repeat_m"] = repeat
    m.diffuse_color = (*a.get("color", a.get("tint", (.5, .5, .5))), 1)
    _MAT_CACHE[key] = m
    return m


# ============================================================================================== buckets
class Bucket:
    """Raw geometry for one (room, material) mesh: world-space verts (shared inside a part), faces, per-corner UVs."""

    def __init__(self, room, key):
        self.room, self.key = room, key
        self.verts, self.faces, self.uvs = [], [], []


BUCKETS = {}
NAMED = {}          # node name -> {material key: Bucket} (pieces with their own node)
ROOM = ["shell"]
I4 = Matrix.Identity(4)


def room(name):
    ROOM[0] = name


class in_room:
    """with in_room("roof"): ... builds into another room's buckets, then switches back."""

    def __init__(self, name):
        self.name = name

    def __enter__(self):
        self.prev = ROOM[0]
        ROOM[0] = self.name

    def __exit__(self, *a):
        ROOM[0] = self.prev


def bucket(key, node=None):
    mat(key)
    if node:
        d = NAMED.setdefault(node, {})
        if key not in d:
            d[key] = Bucket(node, key)
        return d[key]
    k = (ROOM[0], key)
    if k not in BUCKETS:
        BUCKETS[k] = Bucket(ROOM[0], key)
    return BUCKETS[k]


def _uv_box(m, pts, normal, grain=None):
    """Box-projected UVs in metres / repeat. grain: a world axis (0, 1, 2) that V should follow when it can."""
    rep = m.get("repeat_m", 1.0) or 1.0
    ax = max(range(3), key=lambda k: abs(normal[k]))
    axes = [k for k in range(3) if k != ax]
    if grain is not None and grain in axes:
        axes = [k for k in axes if k != grain] + [grain]
    elif ax == 2:
        axes = [0, 1]
    else:
        axes = [axes[0], 2] if 2 in axes else axes
    return [(p[axes[0]] / rep, p[axes[1]] / rep) for p in pts]


def emit(key, bm, M=None, node=None, grain=None, uv_fit=None, closed=True, toward=None, away=None):
    """Transform a bmesh into world space, make its winding right and append it to the (room, key) bucket.
    closed: recalc outward normals (manifold parts). Open shells: `toward` / `away` is a world point the faces should
    face toward / away from (Bevy culls back faces, so this matters). uv_fit = (u axis, v axis, (u0, v0), (su, sv)) maps
    the part's local plane to 0..1 (screens, signs, photos)."""
    M = M or I4
    bm.verts.ensure_lookup_table()
    bm.verts.index_update()
    local = [v.co.copy() for v in bm.verts]
    bmesh.ops.transform(bm, matrix=M, verts=bm.verts)
    if closed:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.normal_update()
    if not closed and (toward is not None or away is not None):
        for f in bm.faces:
            c = f.calc_center_median()
            d = (Vector(toward) - c) if toward is not None else (c - Vector(away))
            if f.normal.dot(d) < 0:
                f.normal_flip()
        bm.normal_update()
    b = bucket(key, node)
    m = mat(key)
    base = len(b.verts)
    b.verts.extend(tuple(v.co) for v in bm.verts)
    for f in bm.faces:
        b.faces.append(tuple(base + v.index for v in f.verts))
        if uv_fit is not None:
            ua, va, (u0, v0), (su, sv) = uv_fit
            b.uvs.append([((local[v.index][ua] - u0) / su, (local[v.index][va] - v0) / sv) for v in f.verts])
        else:
            b.uvs.append(_uv_box(m, [v.co for v in f.verts], f.normal, grain))
    bm.free()


def emit_keyed(bm, keys, M=None, node=None, closed=True, toward=None, away=None, grain=None):
    """Like emit(), but face f goes to the bucket of keys[f.material_index]: one solid, several materials."""
    M = M or I4
    bmesh.ops.transform(bm, matrix=M, verts=bm.verts)
    if closed:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.normal_update()
    if not closed and (toward is not None or away is not None):
        for f in bm.faces:
            c = f.calc_center_median()
            d = (Vector(toward) - c) if toward is not None else (c - Vector(away))
            if f.normal.dot(d) < 0:
                f.normal_flip()
        bm.normal_update()
    bm.verts.index_update()
    for ki, key in enumerate(keys):
        sub = [f for f in bm.faces if f.material_index == ki]
        if not sub:
            continue
        b = bucket(key, node)
        m = mat(key)
        idx = {}
        for f in sub:
            vids = []
            for v in f.verts:
                if v.index not in idx:
                    idx[v.index] = len(b.verts)
                    b.verts.append(tuple(v.co))
                vids.append(idx[v.index])
            b.faces.append(tuple(vids))
            b.uvs.append(_uv_box(m, [v.co for v in f.verts], f.normal, grain))
    bm.free()


def lathe_keyed(profile, seg_keys, keys, c, seg=24, M=None, node=None):
    """A closed lathe (profile [(r, z)] from axis to axis round local Z at c) whose band between profile points a and
    a+1 gets keys[seg_keys[a]]."""
    bm = bmesh.new()
    rows = [[bm.verts.new((r * math.cos(2 * math.pi * k / seg), r * math.sin(2 * math.pi * k / seg), z))
             for k in range(seg)] for r, z in profile]
    for a in range(len(rows) - 1):
        for k in range(seg):
            j = (k + 1) % seg
            try:
                f = bm.faces.new((rows[a][k], rows[a][j], rows[a + 1][j], rows[a + 1][k]))
                f.material_index = seg_keys[a]
            except ValueError:
                pass
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bmesh.ops.dissolve_degenerate(bm, dist=1e-6, edges=bm.edges)
    emit_keyed(bm, keys, (M or I4) @ Matrix.Translation(c), node)


def poly(key, pts, node=None, grain=None, toward=None, away=None):
    """One world-space polygon. Winding from `toward` / `away` (a world point), else as given (CCW = front)."""
    bm = bmesh.new()
    bm.faces.new([bm.verts.new(p) for p in pts])
    emit(key, bm, None, node, grain, None, closed=False, toward=toward, away=away)


# ============================================================================================== frames
def frame(origin, u, n):
    """A local frame for planar parts: local x = u (right, for a viewer looking at the surface), y = n (out of the
    surface, toward the viewer), z = v = n x u (up for walls)."""
    u = Vector(u).normalized()
    n = Vector(n).normalized()
    v = n.cross(u)
    M = Matrix.Identity(4)
    for i in range(3):
        M[i][0], M[i][1], M[i][2], M[i][3] = u[i], n[i], v[i], origin[i]
    return M


def wall_frame(origin, normal):
    """A vertical wall's frame: n = the wall normal (horizontal, toward the viewer), v = +Z, u = the viewer's right."""
    n = Vector(normal).normalized()
    u = n.cross(Vector((0, 0, 1))) * -1.0      # n x u = +Z
    return frame(origin, u, n)


def T(x=0.0, y=0.0, z=0.0, rz=0.0, rx=0.0, ry=0.0):
    return Matrix.Translation((x, y, z)) @ Matrix.Rotation(math.radians(rz), 4, "Z") @ \
        Matrix.Rotation(math.radians(ry), 4, "Y") @ Matrix.Rotation(math.radians(rx), 4, "X")


# ============================================================================================== primitives
def _bevel(bm, width, segs=1, edges=None):
    if width <= 0:
        return
    bmesh.ops.bevel(bm, geom=list(edges if edges is not None else bm.edges), offset=width, segments=segs, profile=0.5,
                    affect="EDGES", clamp_overlap=True)


def _tri_ngons(bm):
    ng = [f for f in bm.faces if len(f.verts) > 4]
    if ng:
        bmesh.ops.triangulate(bm, faces=ng, quad_method="BEAUTY", ngon_method="EAR_CLIP")


def box(key, lo, hi, M=None, bevel=0.0, segs=1, node=None, grain=None):
    """A box from local corner lo to hi (in frame M, default world). bevel in metres."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    sx, sy, sz = (hi[0] - lo[0]), (hi[1] - lo[1]), (hi[2] - lo[2])
    for v in bm.verts:
        v.co = Vector(((v.co.x + .5) * sx + lo[0], (v.co.y + .5) * sy + lo[1], (v.co.z + .5) * sz + lo[2]))
    if bevel:
        _bevel(bm, min(bevel, min(abs(sx), abs(sy), abs(sz)) * .45), segs)
    emit(key, bm, M, node, grain)


def rrect(u0, u1, v0, v1, r, seg=4, corners=(1, 1, 1, 1)):
    """Rounded rectangle points CCW (u right, v up). corners: (bottom-left, bottom-right, top-right, top-left)."""
    r = max(0.0, min(r, (u1 - u0) / 2 - 1e-4, (v1 - v0) / 2 - 1e-4))
    out = []
    spec = [((u0 + r, v0 + r), 180, corners[0]), ((u1 - r, v0 + r), 270, corners[1]), ((u1 - r, v1 - r), 0, corners[2]),
            ((u0 + r, v1 - r), 90, corners[3])]
    sharp = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
    for i, ((cx, cy), a0, on) in enumerate(spec):
        if on and r > 1e-4:
            for k in range(seg + 1):
                a = math.radians(a0 + 90 * k / seg)
                out.append((cx + r * math.cos(a), cy + r * math.sin(a)))
        else:
            out.append(sharp[i])
    return out


def circle2(cu, cv, r, seg=24):
    return [(cu + r * math.cos(2 * math.pi * k / seg), cv + r * math.sin(2 * math.pi * k / seg)) for k in range(seg)]


def slab(key, pts, n0, n1, M, bevel=0.0, segs=1, node=None, grain=None, uv_fit=None):
    """Extrude a 2D polygon [(u, v)] along local n from n0 to n1 in frame M (u -> x, n -> y, v -> z). The front
    (n1) edges get the bevel. uv_fit="front" maps the polygon's bounds to 0..1."""
    bm = bmesh.new()
    back = [bm.verts.new((u, n0, v)) for u, v in pts]
    front = [bm.verts.new((u, n1, v)) for u, v in pts]
    N = len(pts)
    fF = bm.faces.new(front)
    bm.faces.new(list(reversed(back)))
    for i in range(N):
        j = (i + 1) % N
        bm.faces.new((back[i], back[j], front[j], front[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if bevel:
        _bevel(bm, bevel, segs, list(fF.edges))
    _tri_ngons(bm)
    if uv_fit == "front":
        us = [p[0] for p in pts]
        vs = [p[1] for p in pts]
        uv_fit = (0, 2, (min(us), min(vs)), (max(us) - min(us), max(vs) - min(vs)))
    emit(key, bm, M, node, grain, uv_fit)


def _ring_bm(outer, inner, n0, n1, closed=True):
    """bmesh of a frame between two point loops (same count) from n0 to n1; open loops get end caps."""
    bm = bmesh.new()
    N = len(outer)
    o0 = [bm.verts.new((p[0], n0, p[1])) for p in outer]
    o1 = [bm.verts.new((p[0], n1, p[1])) for p in outer]
    i0 = [bm.verts.new((p[0], n0, p[1])) for p in inner]
    i1 = [bm.verts.new((p[0], n1, p[1])) for p in inner]
    for i in range(N if closed else N - 1):
        j = (i + 1) % N
        bm.faces.new((o1[i], o1[j], i1[j], i1[i]))
        bm.faces.new((o0[i], i0[i], i0[j], o0[j]))
        bm.faces.new((o0[i], o0[j], o1[j], o1[i]))
        bm.faces.new((i0[i], i1[i], i1[j], i0[j]))
    if not closed:
        for k in (0, N - 1):
            bm.faces.new((o0[k], o1[k], i1[k], i0[k]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def ring(key, outer, inner, n0, n1, M, node=None, closed=True, grain=None):
    emit(key, _ring_bm(outer, inner, n0, n1, closed), M, node, grain)


def uframe(u0, u1, v0, v1, r, seg=4):
    """An open path for door frames: from the bottom left up, round the top corners, down to the bottom right."""
    r = min(r, (u1 - u0) / 2 - 1e-4)
    pts = [(u0, v0)]
    for k in range(seg + 1):
        a = math.radians(180 - 90 * k / seg)
        pts.append((u0 + r + r * math.cos(a), v1 - r + r * math.sin(a)))
    for k in range(seg + 1):
        a = math.radians(90 - 90 * k / seg)
        pts.append((u1 - r + r * math.cos(a), v1 - r + r * math.sin(a)))
    pts.append((u1, v0))
    return pts


def door_frame(key, u0, u1, v0, v1, r, border, n0, n1, M, node=None, seg=4):
    """A U-shaped portal frame round an opening (u0..u1, v0..v1, rounded top corners), border wide, from n0 to n1."""
    inner = uframe(u0, u1, v0, v1, r, seg)
    outer = uframe(u0 - border, u1 + border, v0, v1 + border, r + border, seg)
    ring(key, outer, inner, n0, n1, M, node, closed=False)


def rr_ring(key, u0, u1, v0, v1, r, border, n0, n1, M, node=None, seg=4):
    """A closed rounded-rectangle frame (window and screen bezels): inner opening u0..u1 x v0..v1."""
    inner = rrect(u0, u1, v0, v1, r, seg)
    outer = rrect(u0 - border, u1 + border, v0 - border, v1 + border, r + border, seg)
    ring(key, outer, inner, n0, n1, M, node, closed=True)


def loft_bm(loops, closed=True, cap0=False, cap1=False):
    bm = bmesh.new()
    vv = [[bm.verts.new(p) for p in L] for L in loops]
    N = len(loops[0])
    for a in range(len(vv) - 1):
        for i in range(N if closed else N - 1):
            j = (i + 1) % N
            try:
                bm.faces.new((vv[a][i], vv[a][j], vv[a + 1][j], vv[a + 1][i]))
            except ValueError:
                pass
    if cap0:
        bm.faces.new(list(reversed(vv[0])))
    if cap1:
        bm.faces.new(vv[-1])
    _tri_ngons(bm)
    return bm


def loft(key, loops, closed=True, cap0=False, cap1=False, node=None, grain=None, toward=None, away=None):
    """Bridge 3D point loops (world) with quads. Closed loops with both caps make a manifold part (outward normals);
    open shells need `toward` / `away`."""
    solid = closed and cap0 and cap1
    emit(key, loft_bm(loops, closed, cap0, cap1), None, node, grain, closed=solid, toward=toward, away=away)


def sweep(key, profile, path, ups, node=None, closed_profile=True, caps=True, grain=None, toward=None, away=None):
    """Sweep a 2D profile [(x, y)] along a 3D path with per-point up vectors (profile x = side, y = up)."""
    loops = []
    for i, p in enumerate(path):
        p = Vector(p)
        t = (Vector(path[min(i + 1, len(path) - 1)]) - Vector(path[max(i - 1, 0)])).normalized()
        up = Vector(ups[i]).normalized()
        side = t.cross(up).normalized()
        up = side.cross(t).normalized()
        loops.append([tuple(p + side * x + up * y) for x, y in profile])
    loft(key, loops, closed=closed_profile, cap0=caps, cap1=caps, node=node, grain=grain, toward=toward, away=away)


def cylinder(key, c, r, h, seg=16, axis="Z", r2=None, node=None, M=None, bevel=0.0, grain=None):
    """A capped cylinder or frustum from the base centre c along +axis for h."""
    bm = bmesh.new()
    r2 = r if r2 is None else r2
    bot = [bm.verts.new((r * math.cos(2 * math.pi * k / seg), r * math.sin(2 * math.pi * k / seg), 0)) for k in range(seg)]
    top = [bm.verts.new((r2 * math.cos(2 * math.pi * k / seg), r2 * math.sin(2 * math.pi * k / seg), h)) for k in range(seg)]
    for k in range(seg):
        j = (k + 1) % seg
        bm.faces.new((bot[k], bot[j], top[j], top[k]))
    bm.faces.new(list(reversed(bot)))
    ft = bm.faces.new(top)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if bevel:
        _bevel(bm, bevel, 1, list(ft.edges))
    _tri_ngons(bm)
    R = {"Z": Matrix.Identity(4), "X": Matrix.Rotation(math.radians(90), 4, "Y"),
         "Y": Matrix.Rotation(math.radians(-90), 4, "X"), "-Y": Matrix.Rotation(math.radians(90), 4, "X"),
         "-X": Matrix.Rotation(math.radians(-90), 4, "Y"), "-Z": Matrix.Rotation(math.radians(180), 4, "X")}[axis]
    emit(key, bm, (M or I4) @ Matrix.Translation(c) @ R, node, grain)


def _revolve(profile, seg, rad=(1.0, 1.0, 1.0)):
    bm = bmesh.new()
    rows = [[bm.verts.new((rad[0] * r * math.cos(2 * math.pi * k / seg), rad[1] * r * math.sin(2 * math.pi * k / seg),
                           rad[2] * z)) for k in range(seg)] for r, z in profile]
    for a in range(len(rows) - 1):
        for k in range(seg):
            j = (k + 1) % seg
            try:
                bm.faces.new((rows[a][k], rows[a][j], rows[a + 1][j], rows[a + 1][k]))
            except ValueError:
                pass
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bmesh.ops.dissolve_degenerate(bm, dist=1e-6, edges=bm.edges)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def lathe(key, profile, c, seg=16, node=None, M=None):
    """Revolve a profile [(r, z)] round the local Z axis at c. Start and end the profile on the axis (r = 0) for a
    closed part."""
    emit(key, _revolve(profile, seg), (M or I4) @ Matrix.Translation(c), node)


def tube(key, path, r, sides=6, node=None):
    prof = [(r * math.cos(2 * math.pi * k / sides), r * math.sin(2 * math.pi * k / sides)) for k in range(sides)]
    ups = []
    for i in range(len(path)):
        t = (Vector(path[min(i + 1, len(path) - 1)]) - Vector(path[max(i - 1, 0)])).normalized()
        ups.append((0, 0, 1) if abs(t.z) < .9 else (1, 0, 0))
    sweep(key, prof, path, ups, node=node, caps=True)


def ellipsoid(key, c, rad, seg=12, rings=8, node=None, M=None, zmin=-1.0):
    """A closed ellipsoid (optionally cut flat at zmin, a fraction of the z radius)."""
    prof = []
    for i in range(rings + 1):
        a = -math.pi / 2 + math.pi * i / rings
        z = math.sin(a)
        if z < zmin - 1e-9:
            continue
        prof.append((math.cos(a), z))
    if zmin > -1.0:
        prof = [(0.0, prof[0][1])] + prof
    emit(key, _revolve(prof, seg, rad), (M or I4) @ Matrix.Translation(c), node)


def cushion(key, lo, hi, M=None, r=0.05, node=None, segs=2):
    """A soft rounded box (cushion, mattress)."""
    box(key, lo, hi, M, bevel=r, segs=segs, node=node)


# ============================================================================================== collision
COL = []


def _planes_box(c, axes, half):
    planes = []
    for k in range(3):
        a = Vector(axes[k]).normalized()
        d = a.dot(Vector(c))
        planes.append([a.x, a.y, a.z, d + half[k]])
        planes.append([-a.x, -a.y, -a.z, -d + half[k]])
    verts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                p = Vector(c) + Vector(axes[0]).normalized() * sx * half[0] + Vector(axes[1]).normalized() * sy * half[1] + \
                    Vector(axes[2]).normalized() * sz * half[2]
                verts.append([p.x, p.y, p.z])
    return planes, verts


def _add_col(name, planes, verts, phys, kind, walkable, parent, extra=None):
    assert phys in PHYS, phys
    full = "COL_" + name
    assert not any(v["name"] == full for v in COL), full
    pl = [[float(a) for a in p] for p in planes]
    vs = [[float(a) for a in v] for v in verts]
    for p in pl:
        l = math.sqrt(p[0] ** 2 + p[1] ** 2 + p[2] ** 2)
        p[:] = [p[0] / l, p[1] / l, p[2] / l, p[3] / l]
    worst = max(p[0] * v[0] + p[1] * v[1] + p[2] * v[2] - p[3] for p in pl for v in vs)
    assert worst < 1e-5, (name, worst)
    spans = [max(p[0] * v[0] + p[1] * v[1] + p[2] * v[2] for v in vs) - min(p[0] * v[0] + p[1] * v[1] + p[2] * v[2] for v in vs)
             for p in pl]
    assert min(spans) >= .005, (name, min(spans))
    row = dict(name=full, phys=phys, kind=kind, walkable=walkable, planes=[[round(x, 7) for x in p] for p in pl],
               aabb={"min": [round(min(v[k] for v in vs), 6) for k in range(3)],
                     "max": [round(max(v[k] for v in vs), 6) for k in range(3)]},
               thickness_m=round(min(spans), 6), vertices=[[round(x, 7) for x in v] for v in vs],
               parent=parent or "SHIP_Interior", room=ROOM[0])
    if extra:
        row.update(extra)
    COL.append(row)
    return row


def col_box(name, lo, hi, phys, kind="solid", walkable=False, parent=None, extra=None):
    lo, hi = [min(a, b) for a, b in zip(lo, hi)], [max(a, b) for a, b in zip(lo, hi)]
    c = [(lo[k] + hi[k]) / 2 for k in range(3)]
    half = [(hi[k] - lo[k]) / 2 for k in range(3)]
    planes, verts = _planes_box(c, [(1, 0, 0), (0, 1, 0), (0, 0, 1)], half)
    return _add_col(name, planes, verts, phys, kind, walkable, parent, extra)


def col_obox(name, M, lo, hi, phys, kind="solid", walkable=False, parent=None, extra=None):
    """An oriented box: local corners lo..hi in the frame M (rotation + translation only)."""
    c_local = Vector([(lo[k] + hi[k]) / 2 for k in range(3)])
    half = [abs(hi[k] - lo[k]) / 2 for k in range(3)]
    R = M.to_3x3()
    c = M @ c_local
    axes = [tuple(R.col[k].normalized()) for k in range(3)]
    planes, verts = _planes_box(tuple(c), axes, half)
    return _add_col(name, planes, verts, phys, kind, walkable, parent, extra)


def col_prism(name, poly2, z0, z1, phys, kind="solid", walkable=False, parent=None, extra=None):
    """A vertical prism over a convex polygon (x, y)."""
    area = sum(poly2[i][0] * poly2[(i + 1) % len(poly2)][1] - poly2[(i + 1) % len(poly2)][0] * poly2[i][1]
               for i in range(len(poly2)))
    if area < 0:
        poly2 = poly2[::-1]
    planes = [[0, 0, 1, z1], [0, 0, -1, -z0]]
    for i in range(len(poly2)):
        a, b = poly2[i], poly2[(i + 1) % len(poly2)]
        nx, ny = (b[1] - a[1]), -(b[0] - a[0])
        l = math.hypot(nx, ny)
        nx, ny = nx / l, ny / l
        planes.append([nx, ny, 0, nx * a[0] + ny * a[1]])
    verts = [[x, y, z] for z in (z0, z1) for x, y in poly2]
    return _add_col(name, planes, verts, phys, kind, walkable, parent, extra)


def col_hull(name, pts, phys, kind="solid", walkable=False, parent=None, extra=None):
    """The convex hull of a small point set (brute-force planes; fine for up to ~16 points)."""
    pts = [Vector(p) for p in pts]
    planes = []
    n = len(pts)
    for i in range(n):
        for j in range(i + 1, n):
            for k in range(j + 1, n):
                nrm = (pts[j] - pts[i]).cross(pts[k] - pts[i])
                if nrm.length < 1e-9:
                    continue
                nrm.normalize()
                d = nrm.dot(pts[i])
                ds = [nrm.dot(p) - d for p in pts]
                if max(ds) <= 1e-7:
                    cand = [nrm.x, nrm.y, nrm.z, d]
                elif min(ds) >= -1e-7:
                    cand = [-nrm.x, -nrm.y, -nrm.z, -d]
                else:
                    continue
                if not any(all(abs(cand[t] - q[t]) < 1e-6 for t in range(4)) for q in planes):
                    planes.append(cand)
    return _add_col(name, planes, [list(p) for p in pts], phys, kind, walkable, parent, extra)


# ============================================================================================== sockets, lights
SOCKETS = []
LIGHTS = []
_ROOT = [None]
ROOT_NAME = ["SHIP_Interior"]
ROOT_FRAME = ["design metres: X port(+)/starboard(-), Y nose 0 -> tail 32, Z up; glTF/Bevy = (x, z, -y)"]


def root():
    if _ROOT[0] is None:
        ob = bpy.data.objects.new(ROOT_NAME[0], None)
        bpy.context.scene.collection.objects.link(ob)
        ob["map"] = "ship"
        ob["frame"] = ROOT_FRAME[0]
        _ROOT[0] = ob
    return _ROOT[0]


def reset(root_name, frame_note=None):
    """Start a new model in the same Blender session (empty scene, empty buckets and lists)."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.unit_settings.system = "METRIC"
    for d in (BUCKETS, NAMED, NODE_EXTRAS, NODE_PIVOT, NODE_PARENT, _MAT_CACHE):
        d.clear()
    for lst in (COL, SOCKETS, LIGHTS, FOLIAGE, PROP_OBJECTS, PROP_LOG):
        lst.clear()
    _ROOT[0] = None
    ROOT_NAME[0] = root_name
    if frame_note:
        ROOT_FRAME[0] = frame_note
    ROOM[0] = "shell"
    return root()


def export_glb(path, lighting="RAW"):
    """Export everything under the root to a GLB and move its images to content-hashed files in a shared
    textures/ folder beside it."""
    import sys as _sys
    r = root()
    bpy.ops.object.select_all(action="DESELECT")
    for o in [r] + list(r.children_recursive):
        o.select_set(True)
    bpy.context.view_layer.objects.active = r
    bpy.ops.export_scene.gltf(filepath=str(path), export_format="GLB", use_selection=True, export_apply=True,
                              export_yup=True, export_normals=True, export_tangents=True, export_extras=True,
                              export_lights=True, export_cameras=False, export_image_format="AUTO",
                              export_import_convert_lighting_mode=lighting, export_animations=False)
    _sys.path.insert(0, str(ROOT / "assets/maps/showhome_v3"))
    import gltf_shared
    gltf_shared.externalize(Path(path), Path(path).parent / "textures")


def prune_textures(folder):
    """Delete hashed textures that no GLB in `folder` references any more."""
    import struct
    folder = Path(folder)
    used = set()
    for g in folder.glob("*.glb"):
        raw = g.read_bytes()
        n, _t = struct.unpack_from("<II", raw, 12)
        j = json.loads(raw[20:20 + n])
        for im in j.get("images", []):
            if "uri" in im:
                used.add((g.parent / im["uri"]).resolve())
    removed = 0
    for f in (folder / "textures").glob("*"):
        if f.resolve() not in used:
            f.unlink()
            removed += 1
    return removed


def _look_rot(forward, up=(0, 0, 1)):
    """Rotation whose local +Y is `forward` and +Z is `up`: after the glTF axis swap the node's -Z is forward and +Y up,
    which is Bevy's Transform::forward() and camera convention."""
    f = Vector(forward).normalized()
    u = Vector(up)
    s = f.cross(u)
    if s.length < 1e-6:
        u = Vector((0, 1, 0)) if abs(f.z) > .9 else Vector((0, 0, 1))
        s = f.cross(u)
    s.normalize()           # local +X = right
    u = s.cross(f).normalized()
    return Matrix((s, f, u)).transposed().to_4x4()


def socket(name, pos, forward=(0, -1, 0), up=(0, 0, 1), kind="station", **extras):
    """An empty the hub code finds by name. Its Bevy forward (-Z) is `forward`, its +Y is up."""
    ob = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(ob)
    ob.empty_display_type = "ARROWS"
    ob.empty_display_size = .25
    ob.matrix_world = Matrix.Translation(pos) @ _look_rot(forward, up)
    ob.parent = root()
    ob["kind"] = kind
    for k, v in extras.items():
        ob[k] = v
    f = Vector(forward).normalized()
    u = ob.matrix_world.to_3x3().col[2].normalized()
    SOCKETS.append(dict(name=name, kind=kind, room=ROOM[0], position_design=[round(v, 4) for v in pos],
                        forward_design=[round(v, 4) for v in f], up_design=[round(v, 4) for v in u],
                        position_bevy=[round(pos[0], 4), round(pos[2], 4), round(-pos[1], 4)],
                        forward_bevy=[round(f.x, 4), round(f.z, 4), round(-f.y, 4)],
                        up_bevy=[round(u.x, 4), round(u.z, 4), round(-u.y, 4)], **extras))
    return ob


def look_at(pos, target):
    return tuple((Vector(target) - Vector(pos)).normalized())


def light(name, pos, watts, rng=6.0, color=WARM, shadows=False, kind="POINT", aim=None, spot_deg=70, blend=.4,
          radius=.05):
    """A KHR_lights_punctual light (exported in RAW units: intensity = Blender watts). Bevy spawns these unshadowed;
    the `shadows` node extra tells the hub code which ones to turn shadows on for (two in the whole ship)."""
    d = bpy.data.lights.new(name, kind)
    d.energy = watts
    d.color = color
    d.use_custom_distance = True
    d.cutoff_distance = rng
    d.shadow_soft_size = radius
    d.use_shadow = shadows
    if kind == "SPOT":
        d.spot_size = math.radians(spot_deg)
        d.spot_blend = blend
    ob = bpy.data.objects.new(name, d)
    bpy.context.scene.collection.objects.link(ob)
    if aim is not None:
        q = (Vector(aim) - Vector(pos)).to_track_quat("-Z", "Y")     # Blender lights shine down local -Z
        ob.matrix_world = Matrix.Translation(pos) @ q.to_matrix().to_4x4()
    else:
        ob.location = pos
    ob.parent = root()
    ob["shadows"] = bool(shadows)
    ob["range_m"] = rng
    ob["source_watts"] = watts
    LIGHTS.append(dict(name=name, room=ROOM[0], type=kind.lower(), position_design=[round(v, 3) for v in pos],
                       watts=watts, range_m=rng, color=[round(c, 3) for c in color], shadows=bool(shadows),
                       spot_deg=spot_deg if kind == "SPOT" else None))
    return ob


# ============================================================================================== foliage (FOL_)
FOLIAGE = []


def fol_volume(name, kind, lo, hi, density=1.1, tint="sage_hedge"):
    """A foliage-system volume (the same records as Showhome's foliage.json). Its preview leaves are the FOL_<name>
    node in the GLB."""
    lo2 = [min(a, b) for a, b in zip(lo, hi)]
    hi2 = [max(a, b) for a, b in zip(lo, hi)]
    FOLIAGE.append(dict(name="FOL_" + name, foliage=kind, density=density, tint=tint, room=ROOM[0],
                        aabb={"min": [round(v, 4) for v in lo2], "max": [round(v, 4) for v in hi2]}))
    return "FOL_" + name


# ============================================================================================== props (catalog GLBs)
_CATALOG = None
PROP_LOG = []
PROP_OBJECTS = []
DROP_PARTS = ("Stain", "StaleWater", "Dust", "Grime", "Crack", "Puddle")


def catalog():
    global _CATALOG
    if _CATALOG is None:
        data = json.loads((PROPS / "catalog.json").read_text(encoding="utf8"))
        _CATALOG = {p["id"]: p for p in data["props"]}
    return _CATALOG


def _dedupe_material(m):
    base = m.name.split(".")[0]
    if base != m.name and bpy.data.materials.get(base):
        return bpy.data.materials[base]
    if "phys" not in m.keys():
        m["phys"] = "plastic"
    return m


def prop(pid, pos, yaw=0.0, closed=True, collide=True, phys=None, walkable=False, drop=(), col_pad=0.0,
         col_parts=None, back=None):
    """Place a v3 library prop (game/assets/props/<cat>/<id>/<id>.glb): its meshes stay (custom normals kept) and are
    joined per room and material at the end; OPEN_* parts are closed (the ship is looked after), stains dropped.
    back: put the prop's back face (its local max y; props face -Y) at this local y from pos, e.g. 0 = flush with a
    wall through pos. One box collider per prop unless col_parts gives local boxes [(name, lo, hi, phys)]."""
    entry = catalog()[pid]
    path = ROOT / "game/assets" / entry["glb"]
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(path))
    new = [o for o in bpy.data.objects if o not in before]
    rootp = next(o for o in new if o.name.startswith("PROP_"))
    if closed:
        for o in new:
            if o.name.startswith("OPEN_DOOR") or o.name.startswith("OPEN_LID"):
                o.rotation_mode = "QUATERNION"
                o.rotation_quaternion = (1, 0, 0, 0)
            if o.name.startswith("OPEN_DRAWER") and "closed_location" in o.keys():
                o.location = tuple(o["closed_location"])
    rootp.matrix_world = Matrix.Identity(4)
    bpy.context.view_layer.update()
    lo = Vector((1e9, 1e9, 1e9))
    hi = Vector((-1e9, -1e9, -1e9))
    keep = []
    for o in new:
        if o.type != "MESH":
            continue
        mats = [m for m in o.data.materials if m]
        if any(s in m.name for m in mats for s in DROP_PARTS) or any(s in o.name for s in drop):
            continue
        keep.append(o)
        for v in o.data.vertices:
            lp = o.matrix_world @ v.co
            lo = Vector(map(min, lo, lp))
            hi = Vector(map(max, hi, lp))
    shift = Matrix.Translation((0, back - hi.y, 0)) if back is not None else Matrix.Identity(4)
    Mp = T(pos[0], pos[1], pos[2], rz=yaw) @ shift
    rootp.matrix_world = Mp
    bpy.context.view_layer.update()
    for o in new:
        if o not in keep:
            continue
        mw = o.matrix_world.copy()
        o.parent = None
        o.matrix_world = mw
        for i, m in enumerate(o.data.materials):
            if m:
                o.data.materials[i] = _dedupe_material(m)
        o["ship_room"] = ROOM[0]
        PROP_OBJECTS.append(o)
    for o in new:
        if o not in keep:
            bpy.data.objects.remove(o, do_unlink=True)
    if collide:
        main_phys = phys or {"furniture": "wood_thick", "containers": "wood_thin", "lighting": "sheet_metal"}.get(
            entry["category"], "plastic")
        if col_parts:
            for nm, a, b, ph in col_parts:
                col_obox("%s_%s_%d_%s" % (ROOM[0], pid, len(PROP_LOG), nm), Mp, a, b, ph)
        else:
            p = col_pad
            col_obox("%s_%s_%d" % (ROOM[0], pid, len(PROP_LOG)), Mp, (lo.x - p, lo.y - p, max(lo.z, 0)),
                     (hi.x + p, hi.y + p, hi.z), main_phys, walkable=walkable)
    PROP_LOG.append(dict(id=pid, room=ROOM[0], position=[round(v, 3) for v in Mp.translation], yaw_deg=yaw,
                         size_m=[round(v, 3) for v in (hi - lo)]))
    return lo, hi, Mp


def _join(objs, name):
    if len(objs) > 1:
        with bpy.context.temp_override(active_object=objs[0], selected_editable_objects=objs, object=objs[0]):
            bpy.ops.object.join()
    ob = objs[0]
    ob.name = name
    ob.data.name = name
    return ob


def finish_props(room_parents):
    """Join every prop of a room into one object <room>_props (the join merges equal materials into one slot, so it
    costs one draw call per material)."""
    groups = {}
    for o in list(PROP_OBJECTS):
        if o.name not in bpy.data.objects:
            continue
        if o.data.users > 1:
            o.data = o.data.copy()
        o.data.transform(o.matrix_world)
        o.matrix_world = Matrix.Identity(4)
        groups.setdefault(o["ship_room"], []).append(o)
    out = []
    for rm, objs in sorted(groups.items()):
        ob = _join(objs, "%s_props" % rm)
        ob.parent = room_parents[rm]
        out.append(ob)
    return out


# ============================================================================================== finish
NODE_EXTRAS = {}
NODE_PIVOT = {}


def node_extras(node, **kw):
    NODE_EXTRAS.setdefault(node, {}).update(kw)


NODE_PARENT = {}


def node_parent(node, parent):
    """Parent a named node to another named node (e.g. the locker screen rides on the locker door)."""
    NODE_PARENT[node] = parent


def node_pivot(node, pivot):
    """Give a named node its origin at `pivot` (design coords): the mesh is stored relative to it, so the game can
    rotate a hinged part (the hatch cover, the locker door) or slide a door from its own transform."""
    NODE_PIVOT[node] = tuple(pivot)


def _mesh(name, buckets, smooth_deg=35):
    verts, faces, uvs, mi = [], [], [], []
    for k, b in enumerate(buckets):
        base = len(verts)
        verts += b.verts
        faces += [tuple(i + base for i in f) for f in b.faces]
        uvs += b.uvs
        mi += [k] * len(b.faces)
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.update()
    uvl = me.uv_layers.new(name="UVMap")
    for fi, p in enumerate(me.polygons):
        p.material_index = mi[fi]
        for k, loop in enumerate(p.loop_indices):
            uvl.data[loop].uv = uvs[fi][k]
    for b in buckets:
        me.materials.append(mat(b.key))
    for p in me.polygons:
        p.use_smooth = True
    me.set_sharp_from_angle(angle=math.radians(smooth_deg))
    return me


def finish_meshes():
    """Write the buckets as mesh objects: one per (room, material), named <room>_<Material>, under ROOM_<room>.
    Named nodes keep their name (one object, one slot per material)."""
    out = []
    parents = {}
    rooms = sorted({rm for (rm, _k), b in BUCKETS.items() if b.faces} | {o.get("ship_room") for o in PROP_OBJECTS
                                                                          if o.name in bpy.data.objects})
    for rm in rooms:
        p = bpy.data.objects.new("ROOM_" + rm, None)
        bpy.context.scene.collection.objects.link(p)
        p.parent = root()
        parents[rm] = p
    for (rm, key), b in sorted(BUCKETS.items()):
        if not b.faces:
            continue
        nm = "%s_%s" % (rm, mat(key).name.replace("M_SHIP_", ""))
        ob = bpy.data.objects.new(nm, _mesh(nm, [b]))
        bpy.context.scene.collection.objects.link(ob)
        ob.parent = parents[rm]
        out.append(ob)
    for node, d in sorted(NAMED.items()):
        bs = [b for b in d.values() if b.faces]
        if not bs:
            continue
        me = _mesh(node, bs)
        ob = bpy.data.objects.new(node, me)
        bpy.context.scene.collection.objects.link(ob)
        ob.parent = root()
        if node in NODE_PIVOT:
            pv = Vector(NODE_PIVOT[node])
            me.transform(Matrix.Translation(-pv))
            ob.location = pv
            ob["pivot_design"] = [round(v, 4) for v in pv]
        for k, v in NODE_EXTRAS.get(node, {}).items():
            ob[k] = v
        out.append(ob)
    for child, par in NODE_PARENT.items():
        c, p = bpy.data.objects.get(child), bpy.data.objects.get(par)
        if c and p:
            bpy.context.view_layer.update()
            mw = c.matrix_world.copy()
            c.parent = p
            c.matrix_parent_inverse = Matrix.Identity(4)
            c.matrix_world = mw
    out += finish_props(parents)
    return out


def write_json(path, data):
    p = Path(path)
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(data, indent=1) + "\n", encoding="utf8", newline="\n")


def stats(objs):
    tris = 0
    prims = 0
    per_room = {}
    for o in objs:
        if o.type != "MESH":
            continue
        o.data.calc_loop_triangles()
        n = len(o.data.loop_triangles)
        tris += n
        prims += len({p.material_index for p in o.data.polygons})
        rm = o.parent.name.replace("ROOM_", "") if o.parent and o.parent.name.startswith("ROOM_") else o.name
        per_room[rm] = per_room.get(rm, 0) + n
    return tris, prims, per_room
