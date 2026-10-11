"""Rain for the game, stage 1: her meshes on a game skeleton, baked to one texture atlas, with an LOD and sockets.

    blender -b --factory-startup -P assets/characters/rain/build_rain.py -- [--tex 2048] [--samples 24]

Reads Blender Studio's Rain rig (CC BY 4.0, see rain_common.py) and writes `_work/rain_base.blend` (gitignored)
for build_rain_anims.py, which adds the animations and exports the game file. Nothing in the source file runs:
--factory-startup keeps its rig scripts disabled.

1. Rest pose: every rig control reset, the rig at rest. Each kept mesh is frozen as it renders (shape-key mix,
   mirror, clothing mask, lattice, solidify, auto smooth), without the armature and the subdivision (the game
   draws her cage), then scaled so her scalp stands at 1.70 m.
2. A clean 78-bone skeleton with UE5 mannequin names from her deform bones (rain_common.BONES); her 380 deform
   bones' weights summed onto it (the whole face onto `head`), four influences per vertex, normalised.
3. LOD0: only hidden or dense small parts decimated (mouth interior, laces, hairband).
4. One UV atlas over every part (texel density evened out, the face weighted up), then Cycles (CPU) bakes her
   own node materials into it: base colour, tangent normal, and an ORM map (R ambient occlusion, G roughness,
   B metallic). One glTF material for the whole body.
5. LOD1 (~17k triangles): the mouth interior dropped, the rest decimated, sharing the atlas.
6. Sockets: RAIN_SOCKET_Halo above the head, RAIN_SOCKET_HandR (gun grip) and RAIN_SOCKET_HandL (support palm).
"""
import json
import math
import sys
import time
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rain_common as rc  # noqa: E402

ARGS = rc.args()
T0 = time.time()
STATS = {}


def log(*a):
    print(f"[rain {time.time() - T0:7.1f}s]", *a, flush=True)


def tris(ob):
    return sum(len(p.vertices) - 2 for p in ob.data.polygons)


def activate(objs, active=None):
    if bpy.context.object and bpy.context.object.mode != "OBJECT":
        bpy.ops.object.mode_set(mode="OBJECT")
    for o in bpy.context.view_layer.objects:
        o.select_set(False)
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = active or objs[0]


# ------------------------------------------------------------------------------------------------ 1. rest
bpy.ops.wm.open_mainfile(filepath=str(rc.source(rc.RAIN_BLEND)))
scene = bpy.context.scene
src_rig = bpy.data.objects["RIG-rain"]
assert src_rig.matrix_world == Matrix.Identity(4), "Rain's rig is expected at the origin"
for pb in src_rig.pose.bones:
    pb.location = (0, 0, 0)
    pb.rotation_quaternion = (1, 0, 0, 0)
    pb.rotation_euler = (0, 0, 0)
    pb.rotation_axis_angle = (0, 0, 1, 0)
    pb.scale = (1, 1, 1)
src_rig.data.pose_position = "REST"


def show_all(lc):
    lc.exclude = False
    lc.hide_viewport = False
    lc.collection.hide_viewport = False
    for c in lc.children:
        show_all(c)


show_all(bpy.context.view_layer.layer_collection)
bpy.context.view_layer.update()

# Her deform bones at rest (the rig sits at the origin, so armature space is world space), scaled.
S = rc.SCALE
SRC = {}
SRC_PARENT = {}
for b in src_rig.data.bones:
    SRC_PARENT[b.name] = b.parent.name if b.parent else None
    SRC[b.name] = dict(head=b.head_local * S, tail=b.tail_local * S, z=b.matrix_local.col[2].to_3d().normalized())

parts = []
for name in rc.PARTS:
    ob = bpy.data.objects[name]
    # Her rig's outfit and hair switches drive visibility: without this the ponytail, strand, hairband and scarf
    # hide themselves again on the next update.
    ob.animation_data_clear()
    ob.hide_set(False)
    ob.hide_viewport = False
    ob.hide_select = False
    ob.hide_render = False
    for md in list(ob.modifiers):
        if md.type in ("ARMATURE", "SUBSURF", "CORRECTIVE_SMOOTH"):
            ob.modifiers.remove(md)
    if ob.data.users > 1:
        ob.data = ob.data.copy()
    before = len(ob.data.polygons)
    activate([ob])
    bpy.ops.object.convert(target="MESH")
    ob = bpy.data.objects[name]
    mw = ob.matrix_world.copy()
    ob.parent = None
    ob.data.transform(mw)
    ob.matrix_world = Matrix.Identity(4)
    ob.data.transform(Matrix.Scale(S, 4))
    ob.data.update()
    log(f"froze {name}: {before} -> {len(ob.data.polygons)} faces, {tris(ob)} tris, "
        f"{len(ob.vertex_groups)} groups, uv {[u.name for u in ob.data.uv_layers]}")
    parts.append(ob)

# Everything else goes: her rig, widgets, lattice, hidden variants.
for ob in list(bpy.data.objects):
    if ob not in parts:
        bpy.data.objects.remove(ob, do_unlink=True)
for c in list(bpy.data.collections):
    bpy.data.collections.remove(c)
col = bpy.data.collections.new("RAIN")
scene.collection.children.link(col)
for ob in parts:
    for c in list(ob.users_collection):
        c.objects.unlink(ob)
    col.objects.link(ob)
STATS["frozen_tris"] = {ob.name: tris(ob) for ob in parts}
STATS["frozen_total"] = sum(STATS["frozen_tris"].values())
log("frozen total tris", STATS["frozen_total"])

# ------------------------------------------------------------------------------------------------ 2. skeleton
arm = bpy.data.armatures.new("RAIN_Rig")
rig = bpy.data.objects.new("RAIN_Rig", arm)
col.objects.link(rig)
activate([rig])
bpy.ops.object.mode_set(mode="EDIT")
for name, parent, geo in rc.BONES:
    eb = arm.edit_bones.new(name)
    if geo is None:
        eb.head, eb.tail, z = Vector((0, 0, 0)), Vector((0, 0, 0.2)), Vector((0, -1, 0))
    elif isinstance(geo, str):
        eb.head, eb.tail, z = SRC[geo]["head"], SRC[geo]["tail"], SRC[geo]["z"]
    else:
        eb.head, eb.tail, z = SRC[geo[0]]["head"], SRC[geo[1]]["tail"], SRC[geo[0]]["z"]
    eb.align_roll(z)
    if parent:
        eb.parent = arm.edit_bones[parent]
    eb.use_connect = False
    eb.use_deform = True
bpy.ops.object.mode_set(mode="OBJECT")
STATS["bones"] = len(arm.bones)
log("game skeleton", len(arm.bones), "bones")

WMAP = rc.weight_map()
GAME = {b.name: (b.head_local.copy(), b.tail_local.copy()) for b in arm.bones}


def resolve(n):
    b = n
    while b is not None:
        if b in WMAP:
            return WMAP[b]
        b = SRC_PARENT.get(b)
    return None


def nearest_bone(p):
    best, bd = None, 1e9
    for name, (h, t) in GAME.items():
        if name == "root":
            continue
        ab = t - h
        u = max(0.0, min(1.0, (p - h).dot(ab) / max(ab.length_squared, 1e-9)))
        d = (h + ab * u - p).length
        if d < bd:
            best, bd = name, d
    return best


def set_weights(ob, per_vertex):
    """Replaces every vertex group with game-bone groups: top four influences per vertex, normalised."""
    ob.vertex_groups.clear()
    groups = {}
    for vi, d in enumerate(per_vertex):
        top = sorted(d.items(), key=lambda kv: -kv[1])[:4]
        total = sum(w for _, w in top)
        for bone, w in top:
            g = groups.get(bone) or groups.setdefault(bone, ob.vertex_groups.new(name=bone))
            g.add([vi], w / total, "REPLACE")


def read_weights(ob, remap):
    names = [g.name for g in ob.vertex_groups]
    target = [remap(n) for n in names]
    out = []
    for v in ob.data.vertices:
        d = {}
        for g in v.groups:
            t = target[g.group] if g.group < len(target) else None
            if t and g.weight > 1e-4:
                d[t] = d.get(t, 0.0) + g.weight
        out.append(d)
    return out


# ------------------------------------------------------------------------------------------------ 3. LOD0 ratio
for ob in parts:
    r = rc.LOD0_RATIO.get(ob.name, 1.0)
    if r < 1.0:
        before = tris(ob)
        md = ob.modifiers.new("decimate", "DECIMATE")
        md.ratio = r
        md.use_collapse_triangulate = False
        activate([ob])
        bpy.ops.object.modifier_apply(modifier=md.name)
        log(f"LOD0 decimated {ob.name}: {before} -> {tris(ob)}")

unweighted = {}
# Vertices her armature leaves alone are carried by the head lattice (it rides the head bone): skull, mouth.
HEAD_PARTS = {"GEO-rain_head", "GEO-rain_eyes", "GEO-rain_eyebrows", "GEO-rain_eyelashes", "GEO-rain_gums_lower",
              "GEO-rain_gums_upper", "GEO-rain_tongue", "GEO-rain_hair_main", "GEO-rain_hairband"}
for ob in parts:
    per = read_weights(ob, lambda n: resolve(n) if n in SRC_PARENT else None)
    miss = 0
    for vi, d in enumerate(per):
        if not d:
            per[vi] = {"head" if ob.name in HEAD_PARTS else nearest_bone(ob.data.vertices[vi].co): 1.0}
            miss += 1
    set_weights(ob, per)
    unweighted[ob.name] = miss
    log(f"weights {ob.name}: {len(ob.vertex_groups)} game bones, {miss} unweighted vertices given the nearest bone")
STATS["unweighted_vertices"] = unweighted

# ------------------------------------------------------------------------------------------------ 4. atlas + bake
for i, ob in enumerate(parts):
    me = ob.data
    ob["rain_part"] = i
    a = me.attributes.new("rain_part", "INT", "FACE")
    a.data.foreach_set("value", [i] * len(me.polygons))
    if not me.uv_layers:
        activate([ob])
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=0.01)
        bpy.ops.object.mode_set(mode="OBJECT")
        log(f"{ob.name} had no UVs: smart projected")
    render_uv = next((u for u in me.uv_layers if u.active_render), me.uv_layers[0])
    me.uv_layers.active = render_uv
    atlas = me.uv_layers.new(name="atlas", do_init=True)
    me.uv_layers.active = atlas
    for u in me.uv_layers:
        u.active_render = u.name == render_uv.name

activate(parts)
bpy.ops.object.mode_set(mode="EDIT")
scene.tool_settings.use_uv_select_sync = True
bpy.ops.mesh.reveal(select=True)  # her files keep some faces hidden in edit mode; the packer skips hidden faces
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.select_all(action="SELECT")
log("in edit mode:", sorted(o.name for o in bpy.context.objects_in_mode))
bpy.ops.uv.average_islands_scale()
bpy.ops.object.mode_set(mode="OBJECT")
UVS = {}
for ob in parts:
    uv = ob.data.uv_layers["atlas"]
    arr = np.empty(len(uv.uv) * 2, dtype=np.float32)
    uv.uv.foreach_get("vector", arr)
    arr = arr.reshape(-1, 2)
    w = rc.UV_WEIGHT.get(ob.name, 1.0)
    if w != 1.0:
        c = arr.mean(axis=0)
        arr = (arr - c) * w + c
    UVS[ob.name] = arr
# Her body and head use UDIM tiles (u 0..3); the packer keeps islands in their closest tile, so everything is first
# brought into the first tile (one uniform scale, so the texel weights hold).
lo = np.min([a.min(axis=0) for a in UVS.values()], axis=0)
hi = np.max([a.max(axis=0) for a in UVS.values()], axis=0)
k = 0.98 / float(max(hi - lo))
for ob in parts:
    ob.data.uv_layers["atlas"].uv.foreach_set("vector", ((UVS[ob.name] - lo) * k + 0.01).ravel())
activate(parts)
bpy.ops.object.mode_set(mode="EDIT")
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.select_all(action="SELECT")
try:
    bpy.ops.uv.pack_islands(rotate=True, margin=0.005, shape_method="CONCAVE", margin_method="SCALED")
except TypeError:
    bpy.ops.uv.pack_islands(rotate=True, margin=0.005)
bpy.ops.object.mode_set(mode="OBJECT")
for ob in parts:
    uv = ob.data.uv_layers["atlas"]
    arr = np.empty(len(uv.uv) * 2, dtype=np.float32)
    uv.uv.foreach_get("vector", arr)
    arr = arr.reshape(-1, 2)
    log(f"atlas {ob.name}: u {arr[:, 0].min():.3f}..{arr[:, 0].max():.3f} v {arr[:, 1].min():.3f}..{arr[:, 1].max():.3f}")
log("atlas packed")


def atlas_overlaps(objs, res=512):
    """Atlas cells (res x res) covered by more than one part: the bake would mix them."""
    owner = np.full((res, res), -1, dtype=np.int32)
    clash = {}
    for pi, ob in enumerate(objs):
        me = ob.data
        uv = me.uv_layers["atlas"]
        arr = np.empty(len(uv.uv) * 2, dtype=np.float32)
        uv.uv.foreach_get("vector", arr)
        arr = arr.reshape(-1, 2)
        me.calc_loop_triangles()
        tri = np.empty(len(me.loop_triangles) * 3, dtype=np.int32)
        me.loop_triangles.foreach_get("loops", tri)
        t = arr[tri.reshape(-1, 3)]
        # sample each triangle at 6 interior points
        for w in ((1 / 3, 1 / 3, 1 / 3), (0.6, 0.2, 0.2), (0.2, 0.6, 0.2), (0.2, 0.2, 0.6)):
            pts = t[:, 0] * w[0] + t[:, 1] * w[1] + t[:, 2] * w[2]
            ij = np.clip((pts * res).astype(np.int32), 0, res - 1)
            cur = owner[ij[:, 1], ij[:, 0]]
            for other in np.unique(cur[(cur >= 0) & (cur != pi)]):
                key = (objs[int(other)].name, ob.name)
                clash[key] = clash.get(key, 0) + int(np.sum(cur == other))
            owner[ij[:, 1], ij[:, 0]] = pi
    return clash


log("atlas overlaps:", atlas_overlaps(parts))

TEX = ARGS.tex
WORK = rc.WORK
WORK.mkdir(parents=True, exist_ok=True)


def new_image(name, color_space, alpha=False):
    img = bpy.data.images.get(name)
    if img:
        bpy.data.images.remove(img)
    img = bpy.data.images.new(name, TEX, TEX, alpha=alpha, float_buffer=False)
    img.colorspace_settings.name = color_space
    return img


def cycles_output(nt):
    outs = [n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"]
    for want in ("CYCLES", "ALL"):
        for n in outs:
            if n.target == want and n.is_active_output:
                return n
    for n in outs:
        if n.target in ("CYCLES", "ALL"):
            return n
    return outs[0]


CHANNEL_INPUT = {"base": ("Base Color", "Color"), "rough": ("Roughness",), "metal": ("Metallic",)}
CHANNEL_DEFAULT = {"base": (0.5, 0.5, 0.5, 1.0), "rough": 0.5, "metal": 0.0}


def channel_socket(nt, shader, channel, made):
    """An output socket carrying `channel` of the shader feeding the material (Principled inputs; mix shaders
    blend their two sides by the same factor)."""
    def const(v):
        n = nt.nodes.new("ShaderNodeRGB")
        made.append(n)
        n.outputs[0].default_value = v if isinstance(v, tuple) else (v, v, v, 1.0)
        return n.outputs[0]

    if shader is None:
        return const(CHANNEL_DEFAULT[channel])
    if shader.type == "MIX_SHADER":
        mix = nt.nodes.new("ShaderNodeMix")
        made.append(mix)
        mix.data_type = "RGBA"
        fac = shader.inputs[0]
        if fac.is_linked:
            nt.links.new(fac.links[0].from_socket, mix.inputs["Factor"])
        else:
            mix.inputs["Factor"].default_value = fac.default_value
        for k, inp in ((1, "A"), (2, "B")):
            sub = shader.inputs[k].links[0].from_node if shader.inputs[k].is_linked else None
            nt.links.new(channel_socket(nt, sub, channel, made), mix.inputs[inp])
        return mix.outputs["Result"]
    for name in CHANNEL_INPUT[channel]:
        if name in shader.inputs:
            s = shader.inputs[name]
            if s.is_linked:
                return s.links[0].from_socket
            v = s.default_value
            return const(tuple(v) if hasattr(v, "__len__") else float(v))
    return const(CHANNEL_DEFAULT[channel])


MATS = []
for ob in parts:
    for slot in ob.material_slots:
        if slot.material and slot.material not in MATS:
            MATS.append(slot.material)
log("materials baked:", [m.name for m in MATS])


def bake(kind, img, channel=None, samples=4):
    """Bakes every part into `img`: `channel` ('base', 'rough', 'metal') through an emission swap, else the
    Cycles pass `kind` with the materials as they are."""
    restore = []
    for m in MATS:
        nt = m.node_tree
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = img
        nt.nodes.active = tex
        made = [tex]
        if channel:
            out = cycles_output(nt)
            surf = out.inputs["Surface"]
            old = surf.links[0].from_socket if surf.is_linked else None
            shader = old.node if old else None
            em = nt.nodes.new("ShaderNodeEmission")
            made.append(em)
            nt.links.new(channel_socket(nt, shader, channel, made), em.inputs["Color"])
            nt.links.new(em.outputs[0], surf)
            restore.append((nt, surf, old, made))
        else:
            restore.append((nt, None, None, made))
    scene.cycles.samples = samples
    activate(parts)
    t = time.time()
    bpy.ops.object.bake(type=kind, use_clear=True, margin=6, margin_type="EXTEND", normal_space="TANGENT",
                        target="IMAGE_TEXTURES")
    log(f"baked {channel or kind} in {time.time() - t:.0f}s")
    for nt, surf, old, made in restore:
        if surf is not None:
            for l in list(surf.links):
                nt.links.remove(l)
            if old is not None:
                nt.links.new(old, surf)
        for n in made:
            nt.nodes.remove(n)


def pixels(img):
    a = np.empty(TEX * TEX * 4, dtype=np.float32)
    img.pixels.foreach_get(a)
    return a.reshape(TEX, TEX, 4)


def save(img, path, fmt, quality=92):
    img.filepath_raw = str(path)
    img.file_format = fmt
    if fmt == "JPEG":
        img.save(filepath=str(path), quality=quality)
    else:
        img.save()
    return path


scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
scene.render.bake.use_selected_to_active = False
if scene.world is None:
    scene.world = bpy.data.worlds.new("World")
scene.world.light_settings.distance = 0.12
paths = {}
if not ARGS.skip_bake:
    base = new_image("rain_basecolor", "sRGB")
    bake("EMIT", base, "base")
    paths["base"] = save(base, WORK / "rain_basecolor.jpg", "JPEG")
    rough = new_image("_rough", "Non-Color")
    bake("EMIT", rough, "rough")
    metal = new_image("_metal", "Non-Color")
    bake("EMIT", metal, "metal")
    ao = new_image("_ao", "Non-Color")
    bake("AO", ao, samples=ARGS.samples)
    normal = new_image("rain_normal", "Non-Color")
    bake("NORMAL", normal)
    paths["normal"] = save(normal, WORK / "rain_normal.png", "PNG")
    orm = new_image("rain_orm", "Non-Color")
    px = np.ones((TEX, TEX, 4), dtype=np.float32)
    px[..., 0] = 0.35 + 0.65 * pixels(ao)[..., 0]  # soft: occlusion only darkens ambient light in Bevy
    px[..., 1] = np.clip(pixels(rough)[..., 0], 0.25, 1.0)
    px[..., 2] = np.clip(pixels(metal)[..., 0], 0.0, 1.0)
    orm.pixels.foreach_set(px.ravel())
    paths["orm"] = save(orm, WORK / "rain_orm.jpg", "JPEG")
    for im in (rough, metal, ao):
        bpy.data.images.remove(im)
else:
    for k, f in (("base", "rain_basecolor.jpg"), ("normal", "rain_normal.png"), ("orm", "rain_orm.jpg")):
        paths[k] = WORK / f
STATS["textures"] = {k: f"{p.name} {TEX}x{TEX}" for k, p in paths.items()}

# The game material: her baked maps.
mat = bpy.data.materials.new("M_Rain")
mat.use_nodes = True
nt = mat.node_tree
P = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")


def tex_node(path, cs, loc):
    n = nt.nodes.new("ShaderNodeTexImage")
    n.image = bpy.data.images.load(str(path), check_existing=True)
    n.image.colorspace_settings.name = cs
    n.location = loc
    return n


tb = tex_node(paths["base"], "sRGB", (-700, 300))
nt.links.new(tb.outputs["Color"], P.inputs["Base Color"])
to = tex_node(paths["orm"], "Non-Color", (-700, 0))
sep = nt.nodes.new("ShaderNodeSeparateColor")
sep.location = (-400, 0)
nt.links.new(to.outputs["Color"], sep.inputs[0])
nt.links.new(sep.outputs[1], P.inputs["Roughness"])
nt.links.new(sep.outputs[2], P.inputs["Metallic"])
tn = tex_node(paths["normal"], "Non-Color", (-700, -300))
nm = nt.nodes.new("ShaderNodeNormalMap")
nm.location = (-400, -300)
nt.links.new(tn.outputs["Color"], nm.inputs["Color"])
nt.links.new(nm.outputs[0], P.inputs["Normal"])
g = bpy.data.node_groups.get("glTF Material Output") or bpy.data.node_groups.new("glTF Material Output",
                                                                                   "ShaderNodeTree")
if not g.interface.items_tree:
    g.interface.new_socket("Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
    g.interface.new_socket("Thickness", in_out="INPUT", socket_type="NodeSocketFloat")
gn = nt.nodes.new("ShaderNodeGroup")
gn.node_tree = g
gn.location = (-100, -500)
nt.links.new(sep.outputs[0], gn.inputs["Occlusion"])

for ob in parts:
    me = ob.data
    for u in [u for u in me.uv_layers if u.name != "atlas"]:
        me.uv_layers.remove(u)
    me.uv_layers["atlas"].active_render = True
    for a in [a.name for a in me.color_attributes]:
        me.color_attributes.remove(me.color_attributes[a])
    me.materials.clear()
    me.materials.append(mat)
    for k in list(ob.keys()):
        del ob[k]

# ------------------------------------------------------------------------------------------------ joins + LOD1
activate(parts, parts[0])
bpy.ops.object.join()
lod0 = bpy.context.view_layer.objects.active
lod0.name = lod0.data.name = "RAIN_LOD0"
STATS["lod0_tris"] = tris(lod0)
log("LOD0", tris(lod0), "tris")

lod1 = lod0.copy()
lod1.data = lod0.data.copy()
lod1.name = lod1.data.name = "RAIN_LOD1"
col.objects.link(lod1)
drop = {rc.PARTS.index(n) for n in rc.LOD1_DROP}
bm = bmesh.new()
bm.from_mesh(lod1.data)
layer = bm.faces.layers.int.get("rain_part")
bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[layer] in drop], context="FACES")
bm.to_mesh(lod1.data)
bm.free()
md = lod1.modifiers.new("decimate", "DECIMATE")
md.ratio = min(1.0, rc.LOD1_TRIS / max(1, tris(lod1)))
activate([lod1])
bpy.ops.object.modifier_apply(modifier=md.name)
per = read_weights(lod1, lambda n: n)
set_weights(lod1, [d or {"head": 1.0} for d in per])
STATS["lod1_tris"] = tris(lod1)
log("LOD1", tris(lod1), "tris")
for ob in (lod0, lod1):
    ob.data.attributes.remove(ob.data.attributes["rain_part"])
    # Triangles only: the glTF exporter computes tangents (for the normal map) on triangles and quads alone.
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.triangulate(bm, faces=bm.faces[:], quad_method="BEAUTY", ngon_method="BEAUTY")
    bm.to_mesh(ob.data)
    bm.free()
STATS["lod0_tris"], STATS["lod1_tris"] = tris(lod0), tris(lod1)

# ------------------------------------------------------------------------------------------------ 6. sockets
bpy.context.view_layer.update()


def hand_frames(side):
    """(grip socket, wrist) world matrices at rest for one hand. The hand's long axis L (wrist to knuckles), its
    palm normal N (down in the T-pose) and its thumb side T (forward in the T-pose) place the socket: the right
    hand's socket sits in the web of the hand with the gun's axes (forward F = L cos a + T sin a, up U = -L sin a
    + T cos a: the hand angled 40 degrees down along a pistol grip, the palm toward the gun's left); the left
    hand's under the handguard (palm up U = N, fingers 50 degrees across to the gun's right)."""
    b = arm.bones[f"hand_{side}"]
    wrist = b.head_local.copy()
    L = (b.tail_local - b.head_local).normalized()
    N = Vector((0, 0, -1))
    N = (N - L * N.dot(L)).normalized()
    T = Vector((0, -1, 0))
    T = (T - L * T.dot(L) - N * T.dot(N)).normalized()
    if side == "r":
        a = math.radians(40)
        F = L * math.cos(a) + T * math.sin(a)
        U = -L * math.sin(a) + T * math.cos(a)
        X = U.cross(F)
        pos = wrist + L * 0.05 + T * 0.02 + N * 0.01
    else:
        bb = math.radians(50)
        F = L * math.cos(bb) + T * math.sin(bb)
        U = N
        X = (-F).cross(U)
        pos = wrist + L * 0.045 + N * 0.02
    m = Matrix((X, -F, U)).transposed().to_4x4()
    m.translation = pos
    return m


head = arm.bones["head"]
halo = Matrix.Translation((0.0, head.tail_local.y, rc.SCALP + rc.HALO_CLEARANCE))
for name, bone, m in (("RAIN_SOCKET_Halo", "head", halo), ("RAIN_SOCKET_HandR", "hand_r", hand_frames("r")),
                      ("RAIN_SOCKET_HandL", "hand_l", hand_frames("l"))):
    e = bpy.data.objects.new(name, None)
    e.empty_display_type = "ARROWS"
    e.empty_display_size = 0.06
    col.objects.link(e)
    e.parent = rig
    e.parent_type = "BONE"
    e.parent_bone = bone
    bpy.context.view_layer.update()
    e.matrix_world = m
    bpy.context.view_layer.update()
    STATS[name] = [round(x, 4) for x in e.matrix_world.translation]
    log(name, "at", STATS[name], "on", bone)

for ob in (lod0, lod1):
    ob.parent = rig
    ob.matrix_parent_inverse = Matrix.Identity(4)
    md = ob.modifiers.new("Armature", "ARMATURE")
    md.object = rig
lod1.hide_render = True
lod1.hide_set(True)

mn = Vector((1e9,) * 3)
mx = Vector((-1e9,) * 3)
for v in lod0.data.vertices:
    mn = Vector(map(min, mn, v.co))
    mx = Vector(map(max, mx, v.co))
STATS["bounds"] = [[round(x, 3) for x in mn], [round(x, 3) for x in mx]]
log("bounds", STATS["bounds"])

bpy.ops.file.pack_all()
out = WORK / "rain_base.blend"
bpy.ops.wm.save_as_mainfile(filepath=str(out), compress=True)
(WORK / "stage_a.json").write_text(json.dumps(STATS, indent=1, default=str))
log("saved", out)
