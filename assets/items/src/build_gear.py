"""The rigs and bags as small game models from their TRELLIS.2 meshes (DIRECTION_LOG 41: soft gear may use TRELLIS).

  blender -b --factory-startup -P assets/items/src/build_gear.py -- <work dir with <id>_full.glb> [--only id,id]
  blender ... -- <work> --preview     # renders each raw mesh from four sides to <work>/preview_<id>.png

Pipeline (after assets/props/containers/_trellis/bag_common.py, self-contained here):
1. import the full TRELLIS mesh, weld it, turn it so its front faces -Y (`yaw`) and, for a rig, lay it on its back
   (`tilt`: the pouches face up, as it lies on the ground); scale it uniformly to its real size (`fit`: the longest
   side in metres), centre it and stand it on Z = 0;
2. a voxel remesh (one closed outward surface out of TRELLIS's double sheets) and a collapse to `tris`;
3. Smart UV and a CPU rebake from the full mesh: base colour (through emission) and a tangent normal map at `tex` px;
   roughness 0.8, no metal (the style guide's painted fabric);
4. export `<NAME>` (a root empty) with `<NAME>_Body` to game/assets/models/items/gear/<id>.glb.
The game models are small: about 2-3k triangles and one 512-1024 px texture pair each.
"""
import math
import os
import sys
import time

import bmesh
import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import items_lib as L  # noqa: E402

# id: (yaw deg, tilt deg about X, fit metres of the longest side, triangles, texture px)
GEAR = {
    "rig_sling": (0, 0, 0.44, 2000, 512),
    "rig_patrol": (0, 0, 0.46, 2400, 512),
    "rig_assault": (0, 0, 0.50, 2600, 512),
    "bag_satchel": (0, 0, 0.32, 2000, 512),
    "bag_daypack": (0, 0, 0.46, 2400, 512),
    "bag_field": (0, 0, 0.58, 2800, 1024),
    "bag_hauler": (0, 0, 0.80, 3000, 1024),
}
T0 = time.time()


def log(*a):
    print("[GEAR %6.1fs]" % (time.time() - T0), *a, flush=True)


def select_only(*objs):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]


def tris(ob):
    ob.data.calc_loop_triangles()
    return len(ob.data.loop_triangles)


def import_full(path, name):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path, merge_vertices=True)
    new = [o for o in bpy.data.objects if o not in before]
    meshes = [o for o in new if o.type == "MESH"]
    for o in meshes:
        mw = o.matrix_world.copy()
        o.parent = None
        o.matrix_world = mw
    for o in new:
        if o.type != "MESH":
            bpy.data.objects.remove(o, do_unlink=True)
    select_only(*meshes)
    if len(meshes) > 1:
        bpy.ops.object.join()
    ob = bpy.context.view_layer.objects.active
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    ob.name = name
    return ob


def place(ob, yaw, tilt, fit):
    me = ob.data
    me.transform(Matrix.Rotation(math.radians(yaw), 4, "Z"))
    if tilt:
        me.transform(Matrix.Rotation(math.radians(tilt), 4, "X"))
    pts = [v.co for v in me.vertices]
    mn = Vector([min(p[k] for p in pts) for k in range(3)])
    mx = Vector([max(p[k] for p in pts) for k in range(3)])
    s = fit / max(mx - mn)
    me.transform(Matrix.Translation(Vector((-(mn.x + mx.x) / 2, -(mn.y + mx.y) / 2, -mn.z))))
    me.transform(Matrix.Scale(s, 4))
    me.update()
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bm.to_mesh(me)
    bm.free()
    log("placed", ob.name, "size", [round(v, 3) for v in ob.dimensions])


def lowpoly(src, target, voxel_div=100):
    ob = src.copy()
    ob.data = src.data.copy()
    ob.name = src.name.replace("_full", "_low")
    bpy.context.scene.collection.objects.link(ob)
    select_only(ob)
    while ob.data.uv_layers:
        ob.data.uv_layers.remove(ob.data.uv_layers[0])
    size = max(ob.dimensions)
    mod = ob.modifiers.new("vox", "REMESH")
    mod.mode = "VOXEL"
    mod.voxel_size = size / voxel_div
    bpy.ops.object.modifier_apply(modifier=mod.name)
    log("voxel remesh ->", tris(ob))
    # gentle passes (a quarter at most each): one big collapse folds the remeshed sheets into spikes
    for i in range(24):
        got = tris(ob)
        if got <= target * 1.05:
            break
        mod = ob.modifiers.new(f"dec{i}", "DECIMATE")
        mod.ratio = max(target / got, 0.25)
        mod.use_collapse_triangulate = True
        bpy.ops.object.modifier_apply(modifier=mod.name)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=1e-6)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data)
    bm.free()
    ob.data.validate(clean_customdata=False)
    for p in ob.data.polygons:
        p.use_smooth = True
    log("low", ob.name, tris(ob), "tris")
    return ob


def principled(m):
    return next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")


def bake(low, high, gid, res, work):
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"
    sc.cycles.samples = 4
    sc.render.bake.use_selected_to_active = True
    r = max(high.dimensions)
    # rays start well outside, so they meet the outer sheet before TRELLIS's dark inner one
    sc.render.bake.cage_extrusion = 0.04 * r
    sc.render.bake.max_ray_distance = 0.08 * r
    sc.render.bake.margin = 6
    low.data.uv_layers.new(name="UVMap")
    select_only(low)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.008, area_weight=0.0)
    bpy.ops.object.mode_set(mode="OBJECT")
    m = bpy.data.materials.new("M_Gear_" + gid)
    m.use_nodes = True
    nt = m.node_tree
    bs = principled(m)
    low.data.materials.clear()
    low.data.materials.append(m)
    imgs = {}
    for key, cs in (("basecolor", "sRGB"), ("normal", "Non-Color")):
        img = bpy.data.images.new(f"{gid}_{key}", res, res, alpha=False)
        img.colorspace_settings.name = cs
        n = nt.nodes.new("ShaderNodeTexImage")
        n.image = img
        imgs[key] = (img, n)

    def run(key, btype, **kw):
        for n in nt.nodes:
            n.select = False
        nt.nodes.active = imgs[key][1]
        imgs[key][1].select = True
        select_only(low)
        high.select_set(True)
        bpy.context.view_layer.objects.active = low
        t0 = time.time()
        bpy.ops.object.bake(type=btype, **kw)
        log("baked", gid, key, "%.1fs" % (time.time() - t0))

    hm = high.material_slots[0].material
    hb = principled(hm)
    hnt = hm.node_tree
    ec, es = hb.inputs["Emission Color"], hb.inputs["Emission Strength"]
    for lk in list(ec.links):
        hnt.links.remove(lk)
    src = hb.inputs["Base Color"].links
    if src:
        hnt.links.new(src[0].from_socket, ec)
    else:
        ec.default_value = tuple(hb.inputs["Base Color"].default_value)
    es.default_value = 1.0
    run("basecolor", "EMIT")
    es.default_value = 0.0
    run("normal", "NORMAL", normal_space="TANGENT")
    nt.links.new(imgs["basecolor"][1].outputs["Color"], bs.inputs["Base Color"])
    nm = nt.nodes.new("ShaderNodeNormalMap")
    nm.inputs["Strength"].default_value = 0.8
    nt.links.new(imgs["normal"][1].outputs["Color"], nm.inputs["Color"])
    nt.links.new(nm.outputs["Normal"], bs.inputs["Normal"])
    bs.inputs["Roughness"].default_value = 0.8
    bs.inputs["Metallic"].default_value = 0.0
    tex = os.path.join(work, "tex")
    os.makedirs(tex, exist_ok=True)
    img = imgs["normal"][0]
    img.filepath_raw = os.path.join(tex, f"{gid}_normal.png")
    img.file_format = "PNG"
    img.save()
    img, node = imgs["basecolor"]
    sc.view_settings.view_transform = "Standard"
    st = sc.render.image_settings
    st.file_format = "JPEG"
    st.quality = 90
    jpg = os.path.join(tex, f"{gid}_basecolor.jpg")
    img.save_render(jpg)
    node.image = bpy.data.images.load(jpg)
    node.image.colorspace_settings.name = "sRGB"
    nimg = bpy.data.images.load(os.path.join(tex, f"{gid}_normal.png"))
    nimg.colorspace_settings.name = "Non-Color"
    imgs["normal"][1].image = nimg
    return m


def preview(ob, out):
    """Four flat-shaded views (front -Y, right -X, back, top) for checking the orientation."""
    sc = bpy.context.scene
    try:
        sc.render.engine = "BLENDER_EEVEE"
    except TypeError:
        sc.render.engine = "BLENDER_EEVEE_NEXT"
    sc.render.resolution_x = sc.render.resolution_y = 384
    w = bpy.data.worlds.new("w")
    sc.world = w
    w.use_nodes = True
    next(n for n in w.node_tree.nodes if n.type == "BACKGROUND").inputs[1].default_value = 1.0
    cd = bpy.data.cameras.new("c")
    cd.type = "ORTHO"
    cam = bpy.data.objects.new("c", cd)
    sc.collection.objects.link(cam)
    sc.camera = cam
    pts = [ob.matrix_world @ v.co for v in ob.data.vertices]
    mn = Vector([min(p[k] for p in pts) for k in range(3)])
    mx = Vector([max(p[k] for p in pts) for k in range(3)])
    c = (mn + mx) / 2
    size = max(mx - mn)
    cd.ortho_scale = size * 1.2
    paths = []
    for name, d in (("front", (0, -1, 0.0001)), ("right", (-1, 0, 0.0001)), ("back", (0, 1, 0.0001)),
                    ("top", (0, -0.0001, 1))):
        dv = Vector(d).normalized()
        cam.location = c + dv * size * 3
        cam.rotation_euler = (-dv).to_track_quat("-Z", "Y").to_euler()
        p = out.replace(".png", f"_{name}.png")
        sc.render.filepath = p
        bpy.ops.render.render(write_still=True)
        paths.append(p)
    log("preview", paths)


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    work = argv[0]
    only = set(argv[argv.index("--only") + 1].split(",")) if "--only" in argv else None
    do_preview = "--preview" in argv
    L.reset()
    out_dir = os.path.join(L.GAME_MODELS, "gear")
    done = []
    for gid, (yaw, tilt, fit, target, res) in GEAR.items():
        if only and gid not in only:
            continue
        src = os.path.join(work, f"{gid}_full.glb")
        if not os.path.exists(src):
            log("missing", src)
            continue
        if do_preview:
            L.reset()
            ob = import_full(src, gid + "_full")
            place(ob, yaw, tilt, fit)
            preview(ob, os.path.join(work, f"preview_{gid}.png"))
            continue
        high = import_full(src, f"GEAR_{gid}_full")
        place(high, yaw, tilt, fit)
        low = lowpoly(high, target)
        bake(low, high, gid, res, work)
        name = f"GEAR_{gid}"
        low.name = f"{name}_Body"
        low.data.name = low.name
        # the remesh and the collapse move the surface a little: stand the game mesh back on Z = 0, centred (after
        # the bake, so the texture is untouched)
        pts = [v.co for v in low.data.vertices]
        mn = Vector([min(p[k] for p in pts) for k in range(3)])
        mx = Vector([max(p[k] for p in pts) for k in range(3)])
        low.data.transform(Matrix.Translation(Vector((-(mn.x + mx.x) / 2, -(mn.y + mx.y) / 2, -mn.z))))
        root = bpy.data.objects.new(name, None)
        bpy.context.scene.collection.objects.link(root)
        low.parent = root
        high.hide_render = True
        high.hide_set(True)
        L.export_glb(root, os.path.join(out_dir, f"{gid}.glb"))
        col = L.collection(gid)
        for o in (root, low):
            for cc in list(o.users_collection):
                cc.objects.unlink(o)
            col.objects.link(o)
        bpy.data.objects.remove(high, do_unlink=True)
        done.append((gid, tris(low)))
        log(f"[item] GEAR_{gid}: {tris(low)} tris, size {tuple(round(v, 3) for v in low.dimensions)}")
    if done:
        # the full TRELLIS meshes and their 2048 px textures stay out of the .blend (rebuild them with gear_trellis.py)
        bpy.ops.outliner.orphans_purge(do_local_ids=True, do_linked_ids=True, do_recursive=True)
    if not do_preview and done and not only:
        L.save_blend(os.path.join(L.SRC_BLENDS, "gear", "gear.blend"))
    elif not do_preview and done:
        L.save_blend(os.path.join(work, "gear_partial.blend"))


main()
