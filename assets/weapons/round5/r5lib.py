"""Shared helpers for the round-5 guns and attachments (design/systems/ROUND5_GUNS.md).

The round-5 builders (hx9_hornet, bk12_bison, dm4_heron, attachments/round5) all import this module. It reuses the
Mako's proven hard-surface toolkit (assets/weapons/ar7_mako/mako_lib.py: prisms, lofts, lathes, exact booleans,
per-edge bevels with the spike guard, the normal-preserving cleanup, glTF-safe baked materials) and adds:
  - the palette and the tier materials (T1 stamped steel, T2 clean polymer / cerakote, T3 machined + violet);
  - the shared standards: rail (WEAPON_MODULAR_SPEC), the tube-stock standard, the clamp section;
  - sockets + sockets.json, exports (.glb + .fbx), the LOD1 pass, mesh checks, game copies.

Axes everywhere: metres, Blender Z up, muzzle -Y, shooter's RIGHT = -X, LEFT = +X.
"""
import json
import math
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
PROJECT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
for p in (os.path.join(PROJECT, "tools"), os.path.join(PROJECT, "assets", "weapons", "ar7_mako")):
    if p not in sys.path:
        sys.path.insert(0, p)

import bmesh  # noqa: E402
import bpy  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import blender_common as bc  # noqa: E402
import mako_lib as L  # noqa: E402

bc.PROJECT = PROJECT
bc.TEXTURES = os.path.join(PROJECT, "art", "textures")
TEX = bc.TEXTURES
GAME_MODELS = os.path.join(PROJECT, "game", "assets", "models", "weapons")

ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
FLAG = {a.split("=")[0]: (a.split("=")[1] if "=" in a else True) for a in ARGS}

# ----------------------------------------------------------------------------------------------- palette
PAL = {
    "graphite": (0.030, 0.033, 0.040),
    "gunmetal": (0.11, 0.115, 0.12),
    "bone": (0.55, 0.52, 0.46),
    "sand": (0.36, 0.28, 0.18),
    "olive": (0.12, 0.13, 0.08),
    "charcoal": (0.035, 0.037, 0.045),
}
# T3 accent: the halo's T3 violet (HALO_SHIELD_SPEC tier colours) as anodised metal, so "tier = colour" reads the
# same on gear as on armour. Not emissive (base guns and parts carry no glow).
VIOLET = (0.20, 0.055, 0.45)

# key -> (surface name, colour, rough, metal, detail texture, mix, repeats per metre, stretch)
SURFACES = {
    "graphite": ("Graphite", PAL["graphite"], 0.55, 0.20, "worn_paint", 0.55, 5.0, False),
    "gunmetal": ("Gunmetal", PAL["gunmetal"], 0.35, 0.85, "brushed_metal", 0.30, 8.0, False),
    "bone": ("Bone", PAL["bone"], 0.60, 0.0, "worn_paint", 0.22, 6.0, False),
    "sand": ("Sand", PAL["sand"], 0.62, 0.0, "worn_paint", 0.25, 6.0, False),
    "bone_stipple": ("BoneStipple", PAL["bone"], 0.85, 0.0, "polymer_stipple", 0.34, 6.0, True),
    "sand_stipple": ("SandStipple", PAL["sand"], 0.85, 0.0, "polymer_stipple", 0.34, 6.0, True),
    "dark_stipple": ("DarkStipple", (0.040, 0.043, 0.050), 0.88, 0.0, "polymer_stipple", 0.40, 6.0, True),
    "rubber": ("Rubber", PAL["graphite"], 0.85, 0.0, None, 0, 0, False),
    "dark": ("Dark", PAL["charcoal"], 0.70, 0.0, None, 0, 0, False),
    "brass": ("Brass", (0.36, 0.28, 0.18), 0.35, 0.85, None, 0, 0, False),
    "hull": ("Hull", (0.13, 0.14, 0.085), 0.55, 0.0, None, 0, 0, False),
    # tiers
    "stamped": ("Stamped", (0.052, 0.054, 0.058), 0.74, 0.45, "worn_paint", 0.50, 6.0, False),     # T1
    "cerakote": ("Cerakote", (0.045, 0.048, 0.056), 0.50, 0.25, "worn_paint", 0.30, 6.0, False),   # T2 metal
    "machined": ("Machined", (0.17, 0.175, 0.18), 0.30, 0.90, "brushed_metal", 0.35, 10.0, False),  # T3
    "violet": ("Violet", VIOLET, 0.30, 0.70, "brushed_metal", 0.20, 10.0, False),                   # T3 accent
    "glass": ("Glass", (0.012, 0.016, 0.024), 0.08, 0.0, None, 0, 0, False),
    # per-gun colourways (revision 2): each gun its own two- or three-colour scheme from the palette
    "charcoal": ("Charcoal", PAL["charcoal"], 0.58, 0.15, "worn_paint", 0.40, 6.0, False),
    "teal": ("Teal", (0.0, 0.55, 0.49), 0.45, 0.10, "worn_paint", 0.20, 6.0, False),       # Hornet accent
    "olive": ("Olive", (0.115, 0.125, 0.072), 0.58, 0.10, "worn_paint", 0.45, 5.0, False),  # Bison receiver
    "wood": ("Walnut", (0.105, 0.048, 0.022), 0.55, 0.0, "@wood_grain", 0.55, 4.0, False),  # Bison furniture
    "slate": ("Slate", (0.070, 0.086, 0.105), 0.48, 0.25, "worn_paint", 0.40, 5.0, False),  # Heron
    "slate_stipple": ("SlateStipple", (0.070, 0.086, 0.105), 0.85, 0.0, "polymer_stipple", 0.40, 6.0, True),
    "orange": ("Signal", (0.85, 0.26, 0.03), 0.45, 0.05, "worn_paint", 0.15, 6.0, False),  # Heron accent
    "brass_trim": ("BrassTrim", (0.42, 0.30, 0.13), 0.32, 0.90, "brushed_metal", 0.25, 10.0, False),  # Mastiff
    "steel": ("Steel", (0.26, 0.265, 0.27), 0.26, 0.92, "brushed_metal", 0.30, 8.0, False),  # Mastiff slide
    "white": ("White", (0.72, 0.71, 0.68), 0.50, 0.0, "worn_paint", 0.14, 6.0, False),     # Wren
    "white_stipple": ("WhiteStipple", (0.72, 0.71, 0.68), 0.85, 0.0, "polymer_stipple", 0.30, 6.0, True),
    "coral": ("Coral", (1.0, 0.36, 0.30), 0.45, 0.0, "worn_paint", 0.12, 6.0, False),      # Wren accent
}


def wood_grain(path, size=512, seed=7):
    """A procedural dark-wood grain detail map (grey), long fibres along U, written once (no download, no AI)."""
    import numpy as np
    if os.path.exists(path):
        return path
    rng = np.random.default_rng(seed)
    v = np.linspace(0, 1, size, endpoint=False)
    u = np.linspace(0, 1, size, endpoint=False)
    U, V = np.meshgrid(u, v)

    def noise(freq, amp):
        out = np.zeros((size, size))
        for _ in range(4):
            fx, fy = rng.integers(1, freq + 1, 2)
            ph = rng.uniform(0, 2 * np.pi, 2)
            out += amp * np.sin(2 * np.pi * (fx * U) + ph[0]) * np.sin(2 * np.pi * (fy * V) + ph[1])
        return out
    warp = noise(3, 0.020) + noise(7, 0.006)
    rings = np.sin(2 * np.pi * (V * 26 + warp * 26)) * 0.5 + 0.5
    fibre = rng.normal(0, 1, (size, 1)).repeat(size, 1)
    fibre = np.roll(fibre, 0, 1)
    t = 0.62 + 0.28 * rings ** 3 + 0.05 * np.tanh(fibre)
    t = np.clip(t, 0, 1)
    img = bpy.data.images.new("_wood_grain", size, size, alpha=False)
    rgba = np.ones((size, size, 4), np.float32)
    rgba[..., :3] = t[..., None]
    img.pixels = rgba.ravel()
    os.makedirs(os.path.dirname(path), exist_ok=True)
    img.filepath_raw = path
    img.file_format = "PNG"
    img.save()
    bpy.data.images.remove(img)
    return path


class Mats:
    """Materials for one asset: M_<TAG>_<Surface>, baked into <bake_dir> on first use."""

    def __init__(self, tag, bake_dir):
        self.tag = tag
        self.bake_dir = bake_dir
        self.m = {}
        self.reps = {}

    def __call__(self, key):
        if key in self.m:
            return self.m[key]
        surf, col, rough, metal, tex, mix, reps, stretch = SURFACES[key]
        name = f"M_{self.tag}_{surf}"
        if tex and tex.startswith("@"):
            texp = wood_grain(os.path.join(HERE, "textures", tex[1:] + ".png"))
        else:
            texp = os.path.join(TEX, tex + ".png") if tex else None
        mat = L.gl_material(name, col, rough=rough, metal=metal, tex=texp, tex_mix=mix, bake_dir=self.bake_dir,
                            stretch=stretch)
        if key == "glass":
            p = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
            try:
                p.inputs["Coat Weight"].default_value = 1.0
            except Exception:
                pass
        self.m[key] = mat
        if reps:
            self.reps[name] = reps
        return mat


# ----------------------------------------------------------------------------------------------- shorthands
def P(name, pts, x0, x1, mat=None, col=None):
    """Side-profile prism: pts (y, z), extruded across X from x0 to x1."""
    return L.prism(name, pts, "X", x0, x1, col, mat)


def S(name, pts, y0, y1, mat=None, col=None):
    """Section prism: pts (x, z), extruded along Y from y0 to y1."""
    return L.prism(name, pts, "Y", y0, y1, col, mat)


def T(name, pts, z0, z1, mat=None, col=None):
    """Plan prism: pts (x, y), extruded along Z from z0 to z1."""
    return L.prism(name, pts, "Z", z0, z1, col, mat)


def sym(half):
    """Mirror a half outline (x >= 0, top to bottom) into a closed symmetric (x, z) polygon."""
    return [(x, z) for (x, z) in half] + [(-x, z) for (x, z) in reversed(half)]


def crect(hw, z0, z1, c_top=0.0, c_bot=0.0):
    """Symmetric (x, z) rectangle section, top / bottom corners chamfered."""
    half = []
    if c_top:
        half += [(hw - c_top, z1), (hw, z1 - c_top)]
    else:
        half += [(hw, z1)]
    if c_bot:
        half += [(hw, z0 + c_bot), (hw - c_bot, z0)]
    else:
        half += [(hw, z0)]
    return sym(half)


def two_view(name, side, sec, mat=None, col=None, xw=0.2, yw=(-2.0, 2.0)):
    """Intersection of a side profile (y, z) extruded over x +-xw and a section (x, z) extruded over yw."""
    a = P(name, side, -xw, xw, mat, col)
    b = S("_sec", sec, yw[0], yw[1], mat, col)
    L.intersect(a, b, name)
    return a


def cyl_y(name, r, y0, y1, cx=0.0, cz=0.0, segs=16, mat=None, col=None, a_off=None):
    return L.cyl(name, r, "Y", y0, y1, c=(cx, cz), segs=segs, col=col, mat=mat, a_off=a_off)


def cyl_x(name, r, x0, x1, cy=0.0, cz=0.0, segs=12, mat=None, col=None):
    return L.cyl(name, r, "X", x0, x1, c=(cy, cz), segs=segs, col=col, mat=mat)


def cyl_z(name, r, z0, z1, cx=0.0, cy=0.0, segs=12, mat=None, col=None):
    return L.cyl(name, r, "Z", z0, z1, c=(cx, cy), segs=segs, col=col, mat=mat)


def lathe(name, prof, y_ref, direction=-1, cx=0.0, cz=0.0, steps=24, mat=None, col=None):
    """Revolve [(r, h), ...] (closed: starts and ends on r = 0) about a Y axis at (cx, cz); y = y_ref + dir*h."""
    return L.lathe_y(name, prof, y_ref, direction, c=(cx, cz), steps=steps, col=col, mat=mat)


def ring_y(name, r_out, r_in, y0, y1, cx=0.0, cz=0.0, segs=24, mat=None, col=None):
    """Hollow cylinder along Y."""
    o = L.circle_pts(r_out, segs, cx, cz, math.pi / segs)
    i = L.circle_pts(r_in, segs, cx, cz, math.pi / segs)
    return L.tube(name, o, i, "Y", y0, y1, col, mat)


def poly_n(r, n, cx=0.0, cy=0.0, phase=None):
    """Regular n-gon (2D), flat side on top by default."""
    if phase is None:
        phase = math.pi / n + math.pi / 2
    return [(cx + r * math.cos(phase + 2 * math.pi * k / n), cy + r * math.sin(phase + 2 * math.pi * k / n))
            for k in range(n)]


def rrect(hw, hh, r, cx=0.0, cy=0.0, segs=3):
    """Rounded rectangle (2D), half sizes hw x hh, corner radius r."""
    pts = [(cx - hw, cy - hh), (cx + hw, cy - hh), (cx + hw, cy + hh), (cx - hw, cy + hh)]
    return L.round_poly(pts, r, segs)


def union(objs, name):
    return L.union([o for o in objs if o is not None], name)


def cut(ob, cutters):
    return L.boolean(ob, cutters)


def finish(ob, bevel=0.0012, segs=1, angle=30, smooth_angle=30, weight_fn=None):
    L.clean(ob)
    return L.finish(ob, bevel=bevel, segs=segs, angle=angle, smooth_angle=smooth_angle, weight_fn=weight_fn)


def flat(ob, smooth_angle=35):
    """Plain shading for small round parts (no bevel)."""
    return L.finish(ob, bevel=0, smooth_angle=smooth_angle)


def edge_convex(e):
    if len(e.link_faces) != 2:
        return False
    f0, f1 = e.link_faces
    d = f1.calc_center_median() - f0.calc_center_median()
    return d.dot(f0.normal) < -1e-7


def convex_sharp(angle=30):
    def fn(e):
        return L.edge_angle_deg(e) > angle and edge_convex(e)
    return fn


# ----------------------------------------------------------------------------------------------- standards
RAIL_H = L.RAIL_H                      # 0.0095
RAIL_W = 0.021
TUBE_R = 0.0160                        # shared tube-stock standard: receiver-extension tube radius
TUBE_FRONT = 0.105                     # a tube stock reaches this far forward of the Stock socket (its front)
TUBE_MIN = 0.125                       # every tube gun shows at least this much tube ahead of its socket


def rail(name, y0, y1, base, direction, mat, col):
    """Stylised Picatinny rail (top width 0.021, height 0.0095, slots every 0.010) from y0 to y1, its base at
    `base` (x, 0, z), its top facing `direction` ('+Z', '-Z', '+X', '-X'). Returns (object, slot centres y)."""
    ob, cs = L.rail(name, y0, y1, mat=mat, col=col)
    L.place_rail(ob, (base[0], 0.0, base[2]), direction)
    return ob, cs


def nearest(cs, y):
    return min(cs, key=lambda c: abs(c - y))


def clamp_profile(W=0.0155, H=0.008, D=0.0083, cl=0.0003):
    """The tactical set's rail clamp section (attachments/tactical/att_lib.clamp_profile): (u, v), v = 0 on the
    rail's contact face, +v away from the rail; jaws reach down to v = -D and hook under the dovetail with `cl`
    clearance; square channel corners (the real rails are the full 0.021 wide at their face)."""
    return [(-W, H), (-W, -D + 0.001), (-W + 0.001, -D), (-0.0090, -D), (-0.0105 - cl, -0.0065),
            (-0.0105 - cl, 0.0), (0.0105 + cl, 0.0),
            (0.0105 + cl, -0.0065), (0.0090, -D), (W - 0.001, -D), (W, -D + 0.001), (W, H)]


def clamp(name, y0, y1, mount, mat, col, W=0.0155, H=0.008, D=0.0083):
    """Rail clamp body along Y. mount 'top' (part above the rail, origin on the rail top face) or 'under' (part
    below, origin on the rail's bottom face)."""
    prof = clamp_profile(W, H, D)
    if mount == "under":
        prof = [(u, -v) for (u, v) in prof]
    return S(name, prof, y0, y1, mat, col)


# ----------------------------------------------------------------------------------------------- objects
def parent(child, par):
    return L.parent(child, par)


def empty(name, loc, col=None, size=0.015, kind="PLAIN_AXES"):
    return L.empty(name, [round(v, 5) for v in loc], col, size, kind)


def to_col(o, col):
    for c in list(o.users_collection):
        c.objects.unlink(o)
    col.objects.link(o)
    return o


def descendants(o):
    return [o] + list(o.children_recursive)


def meshes(objs):
    return [o for o in objs if o.type == "MESH"]


def write_sockets(path, sockets):
    """sockets: {name: (x, y, z)} at rest, world (= root) coordinates."""
    with open(path, "w") as f:
        json.dump({k: {"location": [round(v, 5) for v in loc], "rotation_deg": [0, 0, 0]}
                   for k, loc in sockets.items()}, f, indent=2)


# ----------------------------------------------------------------------------------------------- finishing
def finalize(reps, objs=None):
    """Material tidy, UVs at constant texel density, apply the bevel stacks and remove micro / zero-area faces with
    the corner normals carried through (mako_lib.bake_clean). Returns {object: (before, after)} of degenerate faces."""
    objs = objs or [o for o in bpy.data.objects if o.type == "MESH"]
    for o in objs:
        L.tidy_materials(o)
    for o in objs:
        if not o.data.uv_layers:
            bc.smart_uv(o)
    for o in objs:
        L.uv_density(o, reps)
    out = {}
    for o in objs:
        b, a = L.bake_clean(o)
        if b or a:
            out[o.name] = (b, a)
    return out


def tri_count(objs):
    return L.tri_count(meshes(objs))


def mesh_report(objs):
    """Delivery checks: a material on every face, UVs, no emissive, no zero-area triangles."""
    bad = {}
    for o in meshes(objs):
        me = o.data
        issues = []
        if not me.materials or any(m is None for m in me.materials):
            issues.append("material slot empty")
        if not me.uv_layers:
            issues.append("no UVs")
        z = L.degenerate_tris(o)
        if z:
            issues.append(f"{z} zero-area tris")
        for m in me.materials:
            if m is None or not m.use_nodes:
                continue
            p = next((n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if p and p.inputs["Emission Strength"].default_value > 0 and \
                    max(p.inputs["Emission Color"].default_value[:3]) > 0:
                if not o.get("emissive_ok"):
                    issues.append(f"emissive {m.name}")
        if issues:
            bad[o.name] = issues
    return bad


# ----------------------------------------------------------------------------------------------- export
def select_only(objs):
    """Exactly these objects selected. select_all() skips objects in hidden collections, which would otherwise
    stay selected and ride along into a use_selection export, so every object is cleared by hand."""
    bpy.ops.object.select_all(action="DESELECT")
    for o in bpy.data.objects:
        try:
            o.select_set(False)
        except RuntimeError:
            pass
    for o in objs:
        o.hide_set(False)
        o.hide_viewport = False
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]


def export_set(path_no_ext, objs, fbx=True):
    """Exactly these objects -> .glb (+ .fbx); custom properties travel as glTF extras / FBX user properties."""
    os.makedirs(os.path.dirname(path_no_ext), exist_ok=True)
    hidden = []

    def walk(lc):
        for c in lc.children:
            if c.hide_viewport:
                hidden.append(c)
                c.hide_viewport = False
            walk(c)
    walk(bpy.context.view_layer.layer_collection)
    bpy.context.view_layer.update()
    select_only(objs)
    # the export must take exactly the requested set (a stray selected object would ride along into the file)
    sel = {o.name for o in bpy.context.view_layer.objects if o.select_get()}
    want = {o.name for o in objs}
    if sel != want:
        raise SystemExit(f"export {path_no_ext}: selection mismatch, extra {sorted(sel - want)}, "
                         f"missing {sorted(want - sel)}")
    bpy.ops.export_scene.gltf(filepath=path_no_ext + ".glb", export_format="GLB", use_selection=True,
                              export_apply=True, export_yup=True, export_extras=True)
    if fbx:
        bpy.ops.export_scene.fbx(filepath=path_no_ext + ".fbx", use_selection=True, apply_unit_scale=True,
                                 apply_scale_options="FBX_SCALE_ALL", axis_forward="-Z", axis_up="Y",
                                 use_mesh_modifiers=True, add_leaf_bones=False, path_mode="COPY",
                                 embed_textures=True, use_custom_props=True)
    for c in hidden:
        c.hide_viewport = True
    print("exported", path_no_ext, flush=True)
    return path_no_ext + ".glb"


def export_part(path_no_ext, main_o, fbx=True):
    """A part whose main object sits on its mount: exported with its root at the origin (mount space)."""
    loc = main_o.location.copy()
    main_o.location = (0, 0, 0)
    bpy.context.view_layer.update()
    p = export_set(path_no_ext, descendants(main_o), fbx)
    main_o.location = loc
    bpy.context.view_layer.update()
    return p


def copy_to_game(src_glb, game_sub):
    dst_dir = os.path.join(GAME_MODELS, game_sub)
    os.makedirs(dst_dir, exist_ok=True)
    dst = os.path.join(dst_dir, os.path.basename(src_glb))
    shutil.copy2(src_glb, dst)
    return dst


def save_blend(path, tex_dir):
    for o in list(bpy.data.objects):
        if o.name.startswith("_PreviewCam"):
            bpy.data.objects.remove(o, do_unlink=True)
    try:
        bpy.ops.file.pack_all()
    except Exception as e:  # noqa: BLE001
        print("pack_all failed", e)
    for image in bpy.data.images:
        if image.filepath and os.path.dirname(os.path.abspath(bpy.path.abspath(image.filepath))) == tex_dir:
            image.filepath = "//textures/" + os.path.basename(image.filepath)
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=True)
    b1 = path + "1"
    if os.path.exists(b1):
        os.remove(b1)


# ----------------------------------------------------------------------------------------------- LOD1
def make_lod1(objs, ratio=0.45, min_diag=0.014, keep=()):
    """In place: drop small detail objects (pins, screws, buttons under `min_diag` metres across, except names in
    `keep`), collapse-decimate the rest to `ratio` and shade by angle. Run after the LOD0 export. Returns the kept
    objects."""
    kept = []
    for o in list(objs):
        if o.type != "MESH":
            kept.append(o)
            continue
        mn = Vector((min(v.co.x for v in o.data.vertices), min(v.co.y for v in o.data.vertices),
                     min(v.co.z for v in o.data.vertices)))
        mx = Vector((max(v.co.x for v in o.data.vertices), max(v.co.y for v in o.data.vertices),
                     max(v.co.z for v in o.data.vertices)))
        if (mx - mn).length < min_diag and o.name not in keep and not o.children:
            bpy.data.objects.remove(o, do_unlink=True)
            continue
        me = o.data
        if me.has_custom_normals:
            me.free_normals_split() if hasattr(me, "free_normals_split") else None
            try:
                with bpy.context.temp_override(object=o, active_object=o, selected_objects=[o]):
                    bpy.ops.mesh.customdata_custom_splitnormals_clear()
            except Exception:
                pass
        n = sum(len(p.vertices) - 2 for p in me.polygons)
        if n > 60:
            m = o.modifiers.new("Decimate", "DECIMATE")
            m.decimate_type = "COLLAPSE"
            m.ratio = ratio
            m.use_collapse_triangulate = True
            bc.apply_modifiers(o)
        for p in o.data.polygons:
            p.use_smooth = True
        try:
            o.data.set_sharp_from_angle(angle=math.radians(35))
        except Exception:
            pass
        kept.append(o)
    return kept


# ----------------------------------------------------------------------------------------------- magazines
STACK_RULE = ("Each child <mag>_Stack_NN is one cartridge seen through the window (NN = 00 nearest the feed lips). "
              "Show it while rounds_in_mag >= its min_rounds custom property, hide it otherwise.")


def cartridge(name, r, length, mat_case, mat_tip, steps=10, col=None, neck=0.62, tip_frac=0.38):
    """Cartridge along -Y from y = 0 (case head) to y = -length (tip)."""
    lc = length * (1 - tip_frac)
    prof = [(0, 0), (r * 0.94, 0), (r, length * 0.02), (r, lc * 0.92), (r * neck, lc), (r * neck, lc + 0.002),
            (r * neck * 0.95, lc + length * 0.10), (r * neck * 0.55, length * 0.93), (0, length)]
    c = L.lathe_y(name, prof, 0.0, -1, c=(0, 0), steps=steps, col=col, mat=mat_case)
    c.data.materials.append(mat_tip)
    for p in c.data.polygons:
        if p.center.y < -lc - 0.001:
            p.material_index = 1
    return c


def bend_fn(k, z_top):
    """Forward curve of a long magazine: points move -Y by k * depth^2 below z_top."""
    def f(co):
        d = max(0.0, z_top - co.z)
        return Vector((co.x, co.y - k * d * d, co.z))
    return f


def apply_fn(ob, fn):
    me = ob.data
    mw = ob.matrix_world.copy()
    inv = mw.inverted()
    for v in me.vertices:
        v.co = inv @ fn(mw @ v.co)
    me.update()


def box_mag(prefix, key, M, col, yf, zt, depth, width, length, capacity, cart=(0.0047, 0.0295),
            body="graphite", floor="bone", stagger=0.0045, win_top=0.05, win_bot=0.018, bend=0.0,
            win_half=0.0036, ribs=True, double=True, rib_top=0.014, rake=0.0, floor_bump=0.0, bend_from=0.0):
    """Box magazine whose top-front lip (0, yf, zt) is the gun's Mag socket (= the part's origin). It spans
    y yf..yf+depth, x +-width/2, z zt..zt-length. A window slot on both sides runs from win_top below the lip to
    win_bot above the floor; one cartridge node per visible round carries min_rounds (Mako convention, read by
    weapon_models.rs MagWindow). bend > 0 curves the lower part forward. Returns the main object."""
    w = width / 2
    yb = yf + depth
    zb = zt - length
    c = 0.0018
    side = [(yf, zt), (yb, zt), (yb, zb + 0.002), (yb - 0.002, zb), (yf + 0.002, zb), (yf, zb + 0.002)]
    mb = two_view(f"{prefix}_{key}", side, crect(w, zb - 0.01, zt + 0.01, c_top=c, c_bot=c), M(body), col)
    fp_side = [(yf - 0.0035, zb + 0.009), (yb + 0.0035, zb + 0.009), (yb + 0.0045, zb + 0.004),
               (yb + 0.0035 + floor_bump * 0.3, zb - 0.005 - floor_bump),
               (yf - 0.0035 - floor_bump * 0.1, zb - 0.005 - floor_bump), (yf - 0.0045, zb + 0.004)]
    fp = two_view("_fp", fp_side, crect(w + 0.0028 + floor_bump * 0.15, zb - 0.05, zb + 0.02, c_top=0.0015,
                                        c_bot=0.0025), M(floor), col)
    adds = [fp]
    if ribs:
        for yy in (yf + 0.004, yb - 0.007):
            adds.append(P("_rib", [(yy, zt - rib_top), (yy + 0.003, zt - rib_top), (yy + 0.003, zb + 0.012),
                                   (yy, zb + 0.012)], -(w + 0.0012), w + 0.0012, M(body), col))
    L.boolean(mb, adds, op="UNION")
    cuts = [L.box("_ch", -w * 0.55, w * 0.55, yf + 0.004, yb - 0.004, zt - 0.006, zt + 0.02, mat=M("dark"))]
    ym = yf + depth * 0.5
    z0, z1 = zt - win_top, zb + win_bot
    xin = (stagger + cart[0] * 0.55) if double else cart[0] * 0.6
    if z0 - z1 > 0.012:
        pts = L.stadium_pts(z0 - z1, 2 * win_half, segs=8, cx=(z0 + z1) / 2, cy=ym)
        pts = [(y, z) for (z, y) in pts]
        cuts.append(P("_win", pts, xin, w + 0.01, M("dark"), col))
        cuts.append(P("_win", pts, -(w + 0.01), -xin, M("dark"), col))
    L.boolean(mb, cuts)
    finish(mb, bevel=0.0012, segs=1, angle=30, smooth_angle=35)
    rnd = cartridge(f"{prefix}_{key}_Round", cart[0], cart[1], M("brass"), M("gunmetal"), steps=12, col=col)
    L.move(rnd, (0.0, ym + cart[1] / 2, zt - 0.006 + cart[0]))
    flat(rnd, 40)
    rnd["min_rounds"] = 1
    nodes = []
    pitch = (length - 0.030) / capacity
    for i in range(1, capacity):
        z = zt - 0.006 - cart[0] - i * pitch
        if not (z1 - 0.002 <= z <= z0 + 0.002):
            continue
        sx = ((1 if i % 2 == 0 else -1) * stagger) if double else 0.0
        cn = cyl_y(f"{prefix}_{key}_Stack_{len(nodes):02d}", cart[0], ym - 0.011, ym + 0.011, cx=sx, cz=z,
                   segs=10, mat=M("brass"), col=col)
        flat(cn, 50)
        L.set_origin(cn, (sx, ym, z))
        cn["min_rounds"] = i + 1
        cn["round_index"] = i
        nodes.append(cn)
    st = empty(f"{prefix}_{key}_Stack", (0, yf, zt), col, 0.01)
    st["capacity"] = capacity
    st["visible_rounds"] = len(nodes)
    st["rule"] = STACK_RULE
    fns = []
    if bend:
        fns.append(bend_fn(bend, zt - bend_from))
    if rake:
        # pistol grips: the whole magazine tilts back (bottom toward +Y) about the lip
        rot = Matrix.Rotation(math.radians(rake), 4, "X")
        piv = Vector((0.0, yf, zt))
        fns.append(lambda co: piv + rot.to_3x3() @ (co - piv))
    for fn in fns:          # the top round stays level in the feed lips
        apply_fn(mb, fn)
        for o in nodes:
            c = o.location.copy()
            apply_fn(o, fn)
            L.set_origin(o, fn(c))
    for o in [mb, rnd, st] + nodes:
        to_col(o, col)
    L.set_origin(mb, (0.0, yf, zt))
    for cn in nodes:
        parent(cn, st)
    parent(rnd, mb)
    parent(st, mb)
    mb["capacity"] = capacity
    return mb
