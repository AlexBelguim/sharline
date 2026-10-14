"""Shared Blender helpers for the item models (DIRECTION_LOG 41). Headless Blender 5.2:

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/items/src/build_<group>.py

Conventions (art/STYLE_GUIDE.md): metres, Z up, front faces -Y, glTF export Y-up. Every item sits on the ground: its
lowest point at Z = 0, centred on X = Y = 0. A model is a root empty `<NAME>` with mesh children:
- `<NAME>_Body`: everything painted from the shared atlas (palette.py) in one material, `M_Item_Atlas`;
- named extra nodes the game drives (an ammo box's `<NAME>_Band` in `M_Item_AmmoBand` and its `<NAME>_Pip_1..3`,
  a molotov's `<NAME>_Flame`), listed in item_visuals.ron.

A part is painted by giving it a swatch (`sw(obj, "bone")`); `finish()` applies modifiers, stands the item on the
ground, points every part's UVs into its swatch (V by height, so the swatch's gradient lights the item from above),
joins the body and exports.
"""
import math
import os
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(ROOT, "tools"))
import palette as P  # noqa: E402

GAME_MODELS = os.path.join(ROOT, "game", "assets", "models", "items")
SRC_BLENDS = os.path.join(ROOT, "assets", "items")
TEX = os.path.join(ROOT, "assets", "items", "textures")
ATLAS = "M_Item_Atlas"
BAND = "M_Item_AmmoBand"


# ------------------------------------------------------------------------------------------------ scene
def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.unit_settings.system = "METRIC"
    return sc


def collection(name):
    col = bpy.data.collections.get(name) or bpy.data.collections.new(name)
    if col.name not in bpy.context.scene.collection.children:
        bpy.context.scene.collection.children.link(col)
    return col


# ---------------------------------------------------------------------------------------------- materials
def _principled(mat):
    return next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")


def _img(path, colorspace):
    img = bpy.data.images.load(path, check_existing=True)
    img.colorspace_settings.name = colorspace
    return img


def atlas_material():
    mat = bpy.data.materials.get(ATLAS)
    if mat:
        return mat
    mat = bpy.data.materials.new(ATLAS)
    mat.use_nodes = True
    nt = mat.node_tree
    p = _principled(mat)
    uv = nt.nodes.new("ShaderNodeUVMap")
    c = nt.nodes.new("ShaderNodeTexImage")
    c.image = _img(os.path.join(TEX, "items_atlas_color.png"), "sRGB")
    c.interpolation = "Linear"
    mr = nt.nodes.new("ShaderNodeTexImage")
    mr.image = _img(os.path.join(TEX, "items_atlas_mr.png"), "Non-Color")
    e = nt.nodes.new("ShaderNodeTexImage")
    e.image = _img(os.path.join(TEX, "items_atlas_emit.png"), "sRGB")
    for t in (c, mr, e):
        nt.links.new(uv.outputs["UV"], t.inputs["Vector"])
    sep = nt.nodes.new("ShaderNodeSeparateColor")
    nt.links.new(mr.outputs["Color"], sep.inputs["Color"])
    nt.links.new(c.outputs["Color"], p.inputs["Base Color"])
    nt.links.new(sep.outputs["Green"], p.inputs["Roughness"])
    nt.links.new(sep.outputs["Blue"], p.inputs["Metallic"])
    nt.links.new(e.outputs["Color"], p.inputs["Emission Color"])
    p.inputs["Emission Strength"].default_value = P.EMIT_STRENGTH
    return mat


def flat_material(name, color, rough=0.5, metal=0.0, emission=None, strength=0.0):
    mat = bpy.data.materials.get(name)
    if mat:
        return mat
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    p = _principled(mat)
    p.inputs["Base Color"].default_value = (*color, 1.0)
    p.inputs["Roughness"].default_value = rough
    p.inputs["Metallic"].default_value = metal
    if emission is not None:
        p.inputs["Emission Color"].default_value = (*emission, 1.0)
        p.inputs["Emission Strength"].default_value = strength
    mat.diffuse_color = (*color, 1.0)
    return mat


def band_material():
    """The ammo band: near-white paint the game tints per ammo type (item_visuals.ron `rounds.types`)."""
    return flat_material(BAND, (0.85, 0.85, 0.85), rough=0.45)


# --------------------------------------------------------------------------------------------- primitives
def _obj(name, bm, loc=(0, 0, 0), rot=(0, 0, 0)):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    ob.location = loc
    ob.rotation_euler = [math.radians(a) for a in rot]
    bpy.context.scene.collection.objects.link(ob)
    return ob


def sw(ob, swatch):
    """Paint a part from swatch `swatch` (palette.py)."""
    assert swatch in P.INDEX, swatch
    ob["swatch"] = swatch
    return ob


def bevel(ob, width, segments=1, angle=40):
    if width <= 0:
        return ob
    m = ob.modifiers.new("Bevel", "BEVEL")
    m.width = width
    m.segments = segments
    m.limit_method = "ANGLE"
    m.angle_limit = math.radians(angle)
    m.use_clamp_overlap = True
    return ob


def smooth(ob, angle=35):
    for poly in ob.data.polygons:
        poly.use_smooth = True
    try:
        ob.data.set_sharp_from_angle(angle=math.radians(angle))
    except Exception:  # noqa: BLE001
        pass
    return ob


def box(name, size, loc=(0, 0, 0), rot=(0, 0, 0), swatch="graphite", bev=0.0, seg=1, sm=35):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=Vector(size), verts=bm.verts)
    ob = _obj(name, bm, loc, rot)
    bevel(ob, bev, seg)
    smooth(ob, sm)
    return sw(ob, swatch)


def cyl(name, r, h, loc=(0, 0, 0), rot=(0, 0, 0), verts=16, swatch="graphite", bev=0.0, seg=1, r2=None, sm=40,
        cap=True):
    """A cylinder (a frustum with r2) along local Z, centred at loc."""
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=cap, cap_tris=False, segments=verts, radius1=r,
                          radius2=r if r2 is None else r2, depth=h)
    ob = _obj(name, bm, loc, rot)
    bevel(ob, bev, seg)
    smooth(ob, sm)
    return sw(ob, swatch)


def lathe(name, profile, loc=(0, 0, 0), rot=(0, 0, 0), steps=16, swatch="graphite", sm=50):
    """Revolve [(r, z), ...] about local Z; start and end the profile at r = 0 to close it."""
    bm = bmesh.new()
    rings = []
    for i in range(steps):
        a = 2 * math.pi * i / steps
        rings.append([bm.verts.new((r * math.cos(a), r * math.sin(a), z)) for (r, z) in profile])
    for i in range(steps):
        r0, r1 = rings[i], rings[(i + 1) % steps]
        for j in range(len(profile) - 1):
            try:
                bm.faces.new((r0[j], r1[j], r1[j + 1], r0[j + 1]))
            except ValueError:
                pass
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=1e-7)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = _obj(name, bm, loc, rot)
    smooth(ob, sm)
    return sw(ob, swatch)


def prism(name, pts, depth, axis="Z", loc=(0, 0, 0), rot=(0, 0, 0), swatch="graphite", bev=0.0, seg=1, sm=30):
    """Extrude a closed 2D polygon [(a, b), ...] by `depth`, centred. axis Z: (x, y) outline; axis X: (y, z); axis
    Y: (x, z)."""
    bm = bmesh.new()

    def v3(a, b, c):
        return {"Z": (a, b, c), "X": (c, a, b), "Y": (a, c, b)}[axis]

    vs = [bm.verts.new(v3(a, b, -depth / 2)) for (a, b) in pts]
    face = bm.faces.new(vs)
    ext = bmesh.ops.extrude_face_region(bm, geom=[face])
    nv = [e for e in ext["geom"] if isinstance(e, bmesh.types.BMVert)]
    bmesh.ops.translate(bm, vec=Vector(v3(0, 0, depth)), verts=nv)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = _obj(name, bm, loc, rot)
    bevel(ob, bev, seg)
    smooth(ob, sm)
    return sw(ob, swatch)


def torus(name, R, r, loc=(0, 0, 0), rot=(0, 0, 0), major=24, minor=8, swatch="graphite", sm=60):
    bm = bmesh.new()
    rings = []
    for i in range(major):
        a = 2 * math.pi * i / major
        ca, sa = math.cos(a), math.sin(a)
        ring = []
        for j in range(minor):
            b = 2 * math.pi * j / minor
            rr = R + r * math.cos(b)
            ring.append(bm.verts.new((rr * ca, rr * sa, r * math.sin(b))))
        rings.append(ring)
    for i in range(major):
        r0, r1 = rings[i], rings[(i + 1) % major]
        for j in range(minor):
            bm.faces.new((r0[j], r1[j], r1[(j + 1) % minor], r0[(j + 1) % minor]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = _obj(name, bm, loc, rot)
    smooth(ob, sm)
    return sw(ob, swatch)


def ngon_ring(name, R_out, R_in, h, sides=6, loc=(0, 0, 0), rot=(0, 0, 0), swatch="graphite", bev=0.0, seg=1,
              turn=0.0, sm=30):
    """A flat ring with an n-gon outline (a hex frame), along local Z."""
    bm = bmesh.new()
    outer, inner = [], []
    for i in range(sides):
        a = 2 * math.pi * i / sides + math.radians(turn)
        outer.append((R_out * math.cos(a), R_out * math.sin(a)))
        inner.append((R_in * math.cos(a), R_in * math.sin(a)))
    zs = (-h / 2, h / 2)
    vo = [[bm.verts.new((x, y, z)) for (x, y) in outer] for z in zs]
    vi = [[bm.verts.new((x, y, z)) for (x, y) in inner] for z in zs]
    for i in range(sides):
        j = (i + 1) % sides
        bm.faces.new((vo[0][i], vo[0][j], vo[1][j], vo[1][i]))  # outer wall
        bm.faces.new((vi[0][j], vi[0][i], vi[1][i], vi[1][j]))  # inner wall
        bm.faces.new((vo[1][i], vo[1][j], vi[1][j], vi[1][i]))  # top
        bm.faces.new((vo[0][j], vo[0][i], vi[0][i], vi[0][j]))  # bottom
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = _obj(name, bm, loc, rot)
    bevel(ob, bev, seg)
    smooth(ob, sm)
    return sw(ob, swatch)


def arc_band(name, R, width, thick, a0, a1, loc=(0, 0, 0), rot=(0, 0, 0), steps=12, swatch="graphite", sm=40):
    """A curved bar: a ring sector of radius R (centre line) from angle a0 to a1 (degrees), `width` radial and
    `thick` along Z."""
    bm = bmesh.new()
    rings = []
    for i in range(steps + 1):
        a = math.radians(a0 + (a1 - a0) * i / steps)
        ca, sa = math.cos(a), math.sin(a)
        rr = [(R - width / 2, -thick / 2), (R + width / 2, -thick / 2), (R + width / 2, thick / 2),
              (R - width / 2, thick / 2)]
        rings.append([bm.verts.new((r * ca, r * sa, z)) for (r, z) in rr])
    for i in range(steps):
        for j in range(4):
            k = (j + 1) % 4
            bm.faces.new((rings[i][j], rings[i + 1][j], rings[i + 1][k], rings[i][k]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = _obj(name, bm, loc, rot)
    smooth(ob, sm)
    return sw(ob, swatch)


def rounded_rect(w, h, r, n=4):
    """Outline of a w x h rectangle (centred) with corner radius r, counter-clockwise."""
    pts = []
    for cx, cy, a0 in ((w / 2 - r, h / 2 - r, 0), (-w / 2 + r, h / 2 - r, 90), (-w / 2 + r, -h / 2 + r, 180),
                       (w / 2 - r, -h / 2 + r, 270)):
        for i in range(n + 1):
            a = math.radians(a0 + 90 * i / n)
            pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return pts


def hexagon(R, turn=30):
    return [(R * math.cos(math.radians(turn + 60 * i)), R * math.sin(math.radians(turn + 60 * i))) for i in range(6)]


# ------------------------------------------------------------------------------------------------- finish
def apply_all(ob):
    if ob.type != "MESH":
        return ob
    dg = bpy.context.evaluated_depsgraph_get()
    ev = ob.evaluated_get(dg)
    me = bpy.data.meshes.new_from_object(ev)
    old = ob.data
    ob.modifiers.clear()
    ob.data = me
    me.name = ob.name
    if old.users == 0:
        bpy.data.meshes.remove(old)
    # bake the object transform into the mesh
    me.transform(ob.matrix_world)
    ob.matrix_world = Matrix.Identity(4)
    return ob


def bounds(objs):
    lo = Vector((1e9, 1e9, 1e9))
    hi = Vector((-1e9, -1e9, -1e9))
    for o in objs:
        if o.type != "MESH":
            continue
        for v in o.data.vertices:
            w = o.matrix_world @ v.co
            lo = Vector(map(min, lo, w))
            hi = Vector(map(max, hi, w))
    return lo, hi


def paint_uvs(ob, swatch, z0, z1):
    me = ob.data
    while me.uv_layers:
        me.uv_layers.remove(me.uv_layers[0])
    me.uv_layers.new(name="UVMap")
    bm = bmesh.new()
    bm.from_mesh(me)
    uvl = bm.loops.layers.uv.verify()
    span = max(z1 - z0, 1e-6)
    for f in bm.faces:
        for lp in f.loops:
            t = (lp.vert.co.z - z0) / span
            lp[uvl].uv = P.swatch_uv(swatch, t)
    bm.to_mesh(me)
    bm.free()


def tris(objs):
    n = 0
    for o in objs:
        if o.type == "MESH":
            o.data.calc_loop_triangles()
            n += len(o.data.loop_triangles)
    return n


def finish(name, parts, extras=None, col=None, ground=True, centre=True):
    """Apply modifiers, stand the item on the ground, paint UVs, join the atlas parts into `<name>_Body` and parent
    it and the `extras` ({suffix: (obj, material)}) to a root empty `<name>`. Returns (root, [meshes])."""
    extras = extras or {}
    allp = list(parts) + [o for (o, _m) in extras.values()]
    for o in allp:
        apply_all(o)
    lo, hi = bounds(allp)
    off = Vector((-(lo.x + hi.x) / 2 if centre else 0, -(lo.y + hi.y) / 2 if centre else 0, -lo.z if ground else 0))
    for o in allp:
        o.data.transform(Matrix.Translation(off))
    lo, hi = bounds(allp)
    atlas = atlas_material()
    for o in parts:
        paint_uvs(o, o.get("swatch", "graphite"), lo.z, hi.z)
        o.data.materials.clear()
        o.data.materials.append(atlas)
    bpy.ops.object.select_all(action="DESELECT")
    for o in parts:
        o.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    if len(parts) > 1:
        bpy.ops.object.join()
    body = bpy.context.view_layer.objects.active
    body.name = f"{name}_Body"
    body.data.name = body.name
    bm = bmesh.new()
    bm.from_mesh(body.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bm.to_mesh(body.data)
    bm.free()
    root = bpy.data.objects.new(name, None)
    root.empty_display_size = 0.05
    bpy.context.scene.collection.objects.link(root)
    meshes = [body]
    body.parent = root
    for suffix, (o, mat) in extras.items():
        o.name = f"{name}_{suffix}"
        o.data.name = o.name
        if mat is not None:
            o.data.materials.clear()
            o.data.materials.append(mat)
        if not o.data.uv_layers:
            paint_uvs(o, o.get("swatch", "graphite"), lo.z, hi.z)
        o.parent = root
        meshes.append(o)
    if col is not None:
        for o in [root] + meshes:
            for c in list(o.users_collection):
                c.objects.unlink(o)
            col.objects.link(o)
    size = hi - lo
    print(f"[item] {name}: {tris(meshes)} tris, size {size.x:.3f} x {size.y:.3f} x {size.z:.3f} m")
    return root, meshes


def export_glb(root, path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    root.select_set(True)
    for c in root.children_recursive:
        c.select_set(True)
    bpy.context.view_layer.objects.active = root
    hidden = [o for o in [root] + list(root.children_recursive) if o.hide_get()]
    for o in hidden:
        o.hide_set(False)
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", use_selection=True, export_apply=True,
                              export_yup=True, export_cameras=False, export_lights=False, export_extras=False,
                              export_animations=False)
    for o in hidden:
        o.hide_set(True)
    print("[item] exported", path)


def save_blend(path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=True)
    print("[item] saved", path)
