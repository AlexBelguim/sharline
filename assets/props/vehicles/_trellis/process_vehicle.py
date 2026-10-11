"""TRELLIS.2 vehicle -> game-budget catalog prop (Blender 5.2, headless).

  blender -b --factory-startup -P process_vehicle.py -- <id> <full.glb> <yaw_deg> <fit> <target_tris> [--catalog]
      [--offset-y=<m>]
  fit: "y4.41" scales the length to 4.41 m (default axis y), "x2.5" the width, "z3.2" the height (uniform scale)

Based on the TRELLIS.2 prop test pipeline (assets/props/_tests/trellis2/scripts/process_prop.py):
1. import the full-quality TRELLIS GLB, weld, turn it by yaw so its long axis is Y, centre it on X/Y, stand it on Z=0
   and scale it uniformly to the current catalog vehicle's length (so the footprint and the maps keep working);
2. exterior cull: collapse to a 120k proxy, delete faces no outside ray can see (TRELLIS builds closed double
   sheets, so more than half of its triangles are hidden), then collapse to the target triangle count;
3. Smart UV (66 deg) and a rebake from the full mesh at 2048: base colour (through emission, so metallic does not
   darken it) and a tangent-space normal map. Roughness / metallic are style-guide constants (TRELLIS's maps are
   unreliable), so the painted look stays flat and matte;
4. simple convex collision: one hull for the lower body and one per upper volume (cab / cabin / cargo box); the
   moving_truck gets four hulls along its length instead (cab, chassis band, cargo box front and rear halves);
5. with --catalog: export through the v3 library pipeline (build_library.save_prop) as props/vehicles/<id>/, the
   same id, glb, lod1 and collision paths as the procedural vehicle it replaces (whose source stays in
   assets/maps/showhome/build_props.py). Without it, only writes <work>/<id>_budget.glb for the comparison.
Work files go to the scratch dir given by the VEH_WORK environment variable (default: next to this script, _work/).

Optional environment variables (added for the abandoned cars, 2026-10-11):
- VEH_HULLS=<json>: explicit convex hulls instead of the automatic bands, so an open boot or door is not closed off
  by a hull. A list of {"name": "Vehicle_Lower", "phys": "metal_heavy", "box": [x0, x1, y0, y1, z0, z1]}: each hull
  wraps the model's vertices inside its box (prop metres after placing, front -Y). See hulls/<id>.json.
- VEH_XSHIFT=<m>: move the model along X after scaling, so the body (not the open doors) is centred on X = 0.
- VEH_DEFLATE="yf,yr,R,xin,rim,k": press the tyres toward the rims and lower the car onto them (burnt_car).
- VEH_NOTE=<text>: the catalog "source" note (default: the 2026-10-10 prop-audit note of the first three vehicles).
- VEH_TAGS=a,b: extra catalog tags for a new id.
A new id is appended to catalog.json (merge by id); an existing id is replaced in place.
"""
import json
import math
import os
import sys
import time
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

argv = sys.argv[sys.argv.index("--") + 1:]
PID, FULL, YAW, FIT, TARGET = argv[0], argv[1], float(argv[2]), argv[3], int(argv[4])
# FIT: "4.41" or "y4.41" scales the length (Y) to 4.41 m; "x2.5" scales the width; "z3.2" the height.
FIT_AXIS = "xyz".index(FIT[0]) if FIT[0] in "xyz" else 1
FIT_M = float(FIT[1:] if FIT[0] in "xyz" else FIT)
LENGTH = FIT_M  # replaced by the real length once the model is placed
CATALOG = "--catalog" in argv
# --offset-y=1.258 moves the placed model along Y after centring, so the AABB matches the prop it replaces (the map
# placement code compensates the old procedural truck's off-centre pivot: its AABB is y -4.0 .. 6.52).
OFFSET_Y = next((float(a.split("=", 1)[1]) for a in argv if a.startswith("--offset-y=")), 0.0)
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
WORK = Path(os.environ.get("VEH_WORK", str(HERE / "_work")))
WORK.mkdir(parents=True, exist_ok=True)
BAKE = int(os.environ.get("BAKE_RES", "2048"))
T0 = time.time()
STATS = {"id": PID, "source": FULL, "yaw_deg": YAW, "fit": FIT, "target_tris": TARGET}


def log(*a):
    print(f"[{PID} {time.time() - T0:6.1f}s]", *a, flush=True)


def select_only(*objs):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]


def tris(ob):
    ob.data.calc_loop_triangles()
    return len(ob.data.loop_triangles)


def import_full(path):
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
    ob.name = PID + "_full"
    return ob


def place(ob):
    ob.rotation_euler = (0, 0, math.radians(YAW))
    select_only(ob)
    bpy.ops.object.transform_apply(rotation=True)
    pts = [ob.matrix_world @ v.co for v in ob.data.vertices]
    mn = Vector([min(p[k] for p in pts) for k in range(3)])
    mx = Vector([max(p[k] for p in pts) for k in range(3)])
    global LENGTH
    s = FIT_M / (mx[FIT_AXIS] - mn[FIT_AXIS])
    LENGTH = (mx.y - mn.y) * s
    ob.data.transform(Matrix.Translation(Vector((-(mn.x + mx.x) / 2, -(mn.y + mx.y) / 2, -mn.z))))
    ob.data.transform(Matrix.Scale(s, 4))
    xs = float(os.environ.get("VEH_XSHIFT", "0") or 0)
    if xs:  # re-centre the body when open doors stick out unevenly (the bbox centre is then off the body)
        ob.data.transform(Matrix.Translation(Vector((xs, 0, 0))))
        STATS["x_shift"] = xs
    if OFFSET_Y:
        ob.data.transform(Matrix.Translation(Vector((0, OFFSET_Y, 0))))
        STATS["offset_y"] = OFFSET_Y
    ob.data.update()
    STATS["scale"] = s
    pts = [v.co for v in ob.data.vertices]
    STATS["size_m"] = [round(max(p[k] for p in pts) - min(p[k] for p in pts), 3) for k in range(3)]
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    n0 = len(bm.verts)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6 * LENGTH)
    STATS["welded"] = n0 - len(bm.verts)
    bm.to_mesh(ob.data)
    bm.free()
    log("placed", STATS["size_m"], "scale", round(s, 3))


def deflate(ob):
    """VEH_DEFLATE="yf,yr,R,xin,rim,k": burnt-out tyres. Around each axle (Y = yf / yr, height R = the tyre radius),
    points of the outer wheel band (|x| > xin) between the rim radius and the tyre radius are pressed toward the rim
    (r -> rim + (r - rim) * k), then the whole model drops so the shrunken wheels rest on the ground (Z = 0).
    Runs on the full mesh before the cull and the bake, so the low mesh and the baked texture stay consistent."""
    spec = os.environ.get("VEH_DEFLATE")
    if not spec:
        return
    yf, yr, R, xin, rim, k = [float(v) for v in spec.split(",")]
    me = ob.data
    co = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    moved = 0
    for yc in (yf, yr):
        dy, dz = co[:, 1] - yc, co[:, 2] - R
        r = np.sqrt(dy * dy + dz * dz)
        # below the axle the tyre bulges at the contact patch; above it the wheel arch lip comes close
        m = (np.abs(co[:, 0]) > xin) & (r > rim) & (r < R + np.where(dz < 0, 0.016, 0.004))
        f = (rim + (r[m] - rim) * k) / r[m]
        co[m, 1] = yc + dy[m] * f
        co[m, 2] = R + dz[m] * f
        moved += int(m.sum())
    drop = (R - rim) * (1 - k)
    co[:, 2] -= drop
    me.vertices.foreach_set("co", co.ravel())
    me.update()
    STATS["deflate"] = {"spec": spec, "verts_moved": moved, "drop_m": round(drop, 3)}
    STATS["size_m"] = [round(float(np.ptp(co[:, i])), 3) for i in range(3)]
    log("deflated tyres:", moved, "verts, dropped", round(drop, 3), "m ->", STATS["size_m"])


def exterior(src, proxy=120000, ndirs=60):
    ob = src.copy()
    ob.data = src.data.copy()
    ob.name = PID + "_budget"
    bpy.context.scene.collection.objects.link(ob)
    select_only(ob)
    me = ob.data
    while me.uv_layers:
        me.uv_layers.remove(me.uv_layers[0])
    try:
        bpy.ops.mesh.customdata_custom_splitnormals_clear()
    except Exception:
        pass
    mod = ob.modifiers.new("pre", "DECIMATE")
    mod.ratio = min(1.0, proxy / tris(ob))
    mod.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier=mod.name)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bm.faces.ensure_lookup_table()
    bvh = BVHTree.FromBMesh(bm)
    eps = 2e-4 * LENGTH
    dirs = []
    for i in range(ndirs * 2):
        z = 1 - (i + 0.5) / ndirs
        if z < -0.08:
            continue
        r = math.sqrt(max(0.0, 1 - z * z))
        a = i * 2.399963
        dirs.append(Vector((r * math.cos(a), r * math.sin(a), z)))
    hidden = []
    for f in bm.faces:
        n = f.normal
        c = f.calc_center_median() + n * eps
        cand = sorted((d for d in dirs if d.dot(n) > 0.05), key=lambda d: -d.dot(n))
        if n.z > -0.08:
            cand.insert(0, n.copy())
        if not any(bvh.ray_cast(c, d)[0] is None for d in cand):
            hidden.append(f)
    STATS["hidden_of_proxy"] = [len(hidden), len(bm.faces)]
    bmesh.ops.delete(bm, geom=hidden, context="FACES")
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    bm.to_mesh(ob.data)
    bm.free()
    for i in range(6):
        got = tris(ob)
        if got <= TARGET * 1.08:
            break
        mod = ob.modifiers.new(f"dec{i}", "DECIMATE")
        mod.ratio = TARGET / got
        mod.use_collapse_triangulate = True
        bpy.ops.object.modifier_apply(modifier=mod.name)
    STATS["budget_tris"] = tris(ob)
    log("exterior cull removed", STATS["hidden_of_proxy"], "->", STATS["budget_tris"], "tris")
    return ob


def principled(m):
    return next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")


def setup_gpu():
    if os.environ.get("VEH_CPU_BAKE"):  # the GPU is shared: VEH_CPU_BAKE=1 bakes on the CPU and needs no gpu_busy flag
        bpy.context.scene.cycles.device = "CPU"
        log("CPU bake (VEH_CPU_BAKE)")
        return
    try:
        prefs = bpy.context.preferences.addons["cycles"].preferences
        for t in ("OPTIX", "CUDA"):
            try:
                prefs.compute_device_type = t
                break
            except TypeError:
                continue
        prefs.get_devices()
        for d in prefs.devices:
            d.use = d.type != "CPU"
        bpy.context.scene.cycles.device = "GPU"
    except Exception as e:  # noqa
        log("GPU setup failed, CPU bake", e)


def bake(low, high):
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    setup_gpu()
    sc.cycles.samples = 4
    sc.render.bake.use_selected_to_active = True
    sc.render.bake.cage_extrusion = 0.012 * LENGTH
    sc.render.bake.max_ray_distance = 0.03 * LENGTH
    sc.render.bake.margin = 8
    me = low.data
    me.uv_layers.new(name="UVMap")
    select_only(low)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.004, area_weight=0.0, correct_aspect=True)
    bpy.ops.object.mode_set(mode="OBJECT")
    m = bpy.data.materials.new(f"M_VEH_{PID}")
    m.use_nodes = True
    nt = m.node_tree
    bs = principled(m)
    low.data.materials.clear()
    low.data.materials.append(m)
    imgs = {}
    for key, cs in (("basecolor", "sRGB"), ("normal", "Non-Color")):
        res = BAKE if key == "basecolor" else min(BAKE, 2048)
        img = bpy.data.images.new(f"{PID}_{key}", res, res, alpha=False)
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
        log("baked", key, f"{time.time() - t0:.1f}s")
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
    L = nt.links
    L.new(imgs["basecolor"][1].outputs["Color"], bs.inputs["Base Color"])
    nm = nt.nodes.new("ShaderNodeNormalMap")
    nm.inputs["Strength"].default_value = 0.8
    L.new(imgs["normal"][1].outputs["Color"], nm.inputs["Color"])
    L.new(nm.outputs["Normal"], bs.inputs["Normal"])
    bs.inputs["Roughness"].default_value = 0.55
    bs.inputs["Metallic"].default_value = 0.0
    tex = WORK / "tex"
    tex.mkdir(exist_ok=True)
    # Normal map: lossless PNG. Base colour: JPEG (quality 90) so a 4096 atlas stays a few MB in the repo.
    img, node = imgs["normal"]
    img.filepath_raw = str(tex / f"{PID}_trellis_normal.png")
    img.file_format = "PNG"
    img.save()
    img, node = imgs["basecolor"]
    sc.view_settings.view_transform = "Standard"   # save_render applies the view transform: keep it neutral
    sc.view_settings.look = "None"
    settings = bpy.context.scene.render.image_settings
    settings.file_format = "JPEG"
    settings.quality = 90
    jpg = tex / f"{PID}_trellis_basecolor.jpg"
    img.save_render(str(jpg))
    node.image = bpy.data.images.load(str(jpg))
    node.image.colorspace_settings.name = "sRGB"
    m["phys"] = "sheet_metal"
    return m


def _hull_tris(P, support):
    bm = bmesh.new()
    for i in support:
        bm.verts.new(tuple(P[i]))
    res = bmesh.ops.convex_hull(bm, input=list(bm.verts))
    bmesh.ops.delete(bm, geom=list({g for g in res["geom_interior"] + res["geom_unused"]
                                     if isinstance(g, bmesh.types.BMVert)}), context="VERTS")
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    bm.verts.index_update()
    verts = [tuple(v.co) for v in bm.verts]
    faces = [[v.index for v in f.verts] for f in bm.faces]
    bm.free()
    return verts, faces


def _world_safe(verts, faces, tol=1e-4):
    """The map exports each placed hull in world metres (props stand ~300-900 m from the origin) and asserts, in f32
    mathutils arithmetic, that every triangle's plane keeps all vertices inside within 0.2 mm. Simulate that in f32
    with a far offset and the turns the maps use, keeping half the tolerance as margin."""
    V = np.array(verts, dtype=np.float64)
    worst = 0.0
    for yaw in (0.0, math.radians(188), math.radians(25)):
        c, s_ = math.cos(yaw), math.sin(yaw)
        R = np.array([[c, -s_, 0], [s_, c, 0], [0, 0, 1]])
        W = (V @ R.T + np.array([471.0, 834.0, 0.0])).astype(np.float32)
        ctr = W.mean(axis=0)
        for f in faces:
            a, b, d = W[f[0]], W[f[1]], W[f[2]]
            n = np.cross(b - a, d - a).astype(np.float32)
            ln = np.float32(np.linalg.norm(n))
            if ln < 1e-9:
                return False, 1.0
            n = (n / ln).astype(np.float32)
            if np.dot(n, (a + b + d) / np.float32(3) - ctr) < 0:
                n = -n
            worst = max(worst, float((W @ n - np.dot(n, a)).max()))
    return worst < tol, worst


def hull(name, pts, phys, parent, C, ndirs=40, merge=0.04):
    """Convex hull of the support points along ndirs directions. Support points closer than `merge` are merged so
    the hull has no sliver faces: its planes stay convex after the map moves it to world coordinates (f32). When a
    hull still fails that check (a long flat box side gives thin slivers), the merge distance grows until it passes."""
    P = np.array(pts)
    dirs = []
    for i in range(ndirs):
        z = 1 - 2 * (i + 0.5) / ndirs
        r = math.sqrt(max(0.0, 1 - z * z))
        a = i * 2.399963
        dirs.append((r * math.cos(a), r * math.sin(a), z))
    cand = sorted({int(np.argmax(P @ np.array(d))) for d in dirs})
    for m in (merge, 0.08, 0.12, 0.18, 0.25, 0.35):
        support = []
        for i in cand:
            if all(np.linalg.norm(P[i] - P[j]) > m for j in support):
                support.append(i)
        verts, faces = _hull_tris(P, support)
        ok, worst = _world_safe(verts, faces)
        if ok:
            break
    STATS.setdefault("hull_merge_m", {})[name] = m
    if not ok:
        log("WARNING hull", name, "still off-plane in world f32 by", worst)
    return C.col_mesh(name, verts, faces, phys, parent=parent)


def collision_spec(ob, root, C, spec_path):
    """Explicit hulls: each wraps the vertices inside its box (keeps an open boot / door area free of collision)."""
    pts = np.array([tuple(v.co) for v in ob.data.vertices])
    spec = json.loads(Path(spec_path).read_text())
    STATS["collision_spec"] = spec_path
    STATS["hulls"] = []
    for h in spec:
        x0, x1, y0, y1, z0, z1 = h["box"]
        m = ((pts[:, 0] >= x0) & (pts[:, 0] <= x1) & (pts[:, 1] >= y0) & (pts[:, 1] <= y1) & (pts[:, 2] >= z0)
             & (pts[:, 2] <= z1))
        part = pts[m]
        if len(part) < 8:
            log("hull", h["name"], "has only", len(part), "points, skipped")
            continue
        if h.get("clamp", True):  # a hull never grows past its box (a body hull must not reach into the open door)
            part = np.clip(part, [x0, y0, z0], [x1, y1, z1])
        hull(h["name"], [tuple(p) for p in part], h.get("phys", "sheet_metal"), root, C, merge=h.get("merge", 0.04))
        STATS["hulls"].append({"name": h["name"], "points": int(len(part)),
                               "bounds": [[round(float(v), 3) for v in part.min(0)],
                                          [round(float(v), 3) for v in part.max(0)]]})


def truck_collision(ob, root, C):
    """Box truck (front at -Y): four hulls along its length. The cab (full height, metal_heavy), the chassis band under
    the cargo box (metal_heavy) and the cargo box in two halves (sheet_metal), so each hull hugs its part of a 10 m
    body instead of one long hull bridging the cab/box step. Hulls use every vertex (a random subset can miss the
    extremes), and the cab/box cut comes from a ray-cast roof profile (a decimated flat roof has few vertices)."""
    pts = np.array([tuple(v.co) for v in ob.data.vertices])
    h = pts[:, 2].max()
    y0, y1 = pts[:, 1].min(), pts[:, 1].max()
    L = y1 - y0
    belt = 0.33 * h
    bvh = BVHTree.FromPolygons([tuple(v.co) for v in ob.data.vertices], [tuple(f.vertices) for f in ob.data.polygons])
    ys = np.linspace(y0 + 0.02, y1 - 0.02, 106)
    tops = []
    for y in ys:
        zs = [bvh.ray_cast(Vector((x, y, h + 5)), Vector((0, 0, -1)))[0] for x in np.linspace(-0.5, 0.5, 5)]
        tops.append(max((z.z for z in zs if z is not None), default=0.0))
    tops = np.array(tops)
    box_roof = float(np.median(tops[ys > y0 + 0.5 * L]))
    # the cab ends where the cargo box roof begins (searched in the front 45 %); a cab as tall as the box falls back
    # to a quarter of the length
    front = np.where((ys < y0 + 0.45 * L) & (tops >= box_roof - 0.04 * h))[0]
    cab_top = float(tops[ys < y0 + 0.12 * L].max())
    if len(front) and cab_top < box_roof - 0.06 * h:
        cut = float(ys[front[0]]) - 0.05
    else:
        cut = y0 + 0.24 * L
    STATS["collision_roof_m"] = {"cab": round(cab_top, 3), "box": round(box_roof, 3)}
    STATS["collision_cab_cut_y"] = round(float(cut), 3)
    mid = (cut + y1) / 2
    # the cab hull leaves the wing mirrors out (they stick out ~0.25 m a side): clip it to the cargo box's width
    half = float(np.abs(pts[pts[:, 1] > cut + 0.3, 0]).max()) + 0.02
    STATS["collision_body_half_width"] = round(half, 3)
    cab = pts[(pts[:, 1] <= cut + 0.02) & (np.abs(pts[:, 0]) <= half)]
    hull("Vehicle_Cab", [tuple(p) for p in cab], "metal_heavy", root, C)
    chassis = pts[(pts[:, 1] >= cut - 0.02) & (pts[:, 2] <= belt + 0.02)]
    hull("Vehicle_Chassis", [tuple(p) for p in chassis], "metal_heavy", root, C)
    for k, (a, b) in enumerate(((cut, mid), (mid, y1))):
        part = pts[(pts[:, 1] >= a - 0.02) & (pts[:, 1] <= b + 0.02) & (pts[:, 2] >= belt - 0.02)]
        hull("Vehicle_Box_" + str(k), [tuple(p) for p in part], "sheet_metal", root, C)
    STATS["collision_cuts_y"] = [round(float(cut), 3), round(float(mid), 3)]


def collision(ob, root, C):
    """Convex hulls of horizontal bands: the lower body, and the upper volumes split along Y at large height steps."""
    if os.environ.get("VEH_HULLS"):
        return collision_spec(ob, root, C, os.environ["VEH_HULLS"])
    if PID == "moving_truck":
        return truck_collision(ob, root, C)
    pts = np.array([tuple(v.co) for v in ob.data.vertices])
    rng = np.random.default_rng(3)
    if len(pts) > 6000:
        pts = pts[rng.choice(len(pts), 6000, replace=False)]
    h = pts[:, 2].max()
    belt = 0.55 * h if PID != "moving_truck" else 0.33 * h
    low = pts[pts[:, 2] <= belt + 0.02]
    hull("Vehicle_Lower", [tuple(p) for p in low], "metal_heavy", root, C)
    up = pts[pts[:, 2] >= belt - 0.02]
    # Split the upper volume where the roof height steps (truck cab / cargo box); a car's cabin is one hull.
    ys = np.linspace(up[:, 1].min(), up[:, 1].max(), 41)
    tops = [up[(up[:, 1] >= a) & (up[:, 1] < b), 2].max() if np.any((up[:, 1] >= a) & (up[:, 1] < b)) else 0
            for a, b in zip(ys, ys[1:])]
    cuts = [ys[i + 1] for i in range(len(tops) - 1) if abs(tops[i + 1] - tops[i]) > 0.18 * h]
    edges = [up[:, 1].min() - 1] + cuts + [up[:, 1].max() + 1]
    for k, (a, b) in enumerate(zip(edges, edges[1:])):
        part = up[(up[:, 1] >= a - 0.02) & (up[:, 1] <= b + 0.02)]
        if len(part) >= 8:
            hull("Vehicle_Upper_" + str(k), [tuple(p) for p in part], "sheet_metal", root, C)
    STATS["collision_cuts_y"] = [round(float(c), 3) for c in cuts]


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    full = import_full(FULL)
    place(full)
    deflate(full)
    STATS["full_tris"] = tris(full)
    budget = exterior(full)
    select_only(budget)
    bpy.ops.object.shade_smooth()
    bake(budget, full)
    if not CATALOG:
        select_only(budget)
        bpy.ops.export_scene.gltf(filepath=str(WORK / f"{PID}_budget.glb"), use_selection=True, export_format="GLB",
                                  export_yup=True, export_apply=True)
        bpy.ops.export_scene.gltf  # noqa
        json.dump(STATS, open(WORK / f"{PID}_stats.json", "w"), indent=1)
        log("wrote", WORK / f"{PID}_budget.glb")
        return
    sys.path.insert(0, str(ROOT / "assets/maps/showhome_v3"))
    import common as C
    import build_library as BL
    bpy.data.objects.remove(full, do_unlink=True)
    # build_library.begin() would reset the scene (and lose the bake), so set the root up the same way by hand.
    BL.mats()
    root = C.empty("PROP_" + PID)
    root["id"] = PID
    root["category"] = "vehicles"
    root["front"] = "design -Y"
    root["source"] = "TRELLIS.2 image-to-3D from an original Krea2 concept"
    root["licence"] = "project original"
    root["source_pipeline"] = "Krea2 concept -> TRELLIS.2 -> exterior cull -> collapse -> Smart UV -> rebake"
    ob = budget
    ob.name = "VEH_" + PID
    C.parent_keep(ob, root)
    collision(ob, root, C)
    when = ("2026-10-11 long side-view reference, scaled uniformly to the old mover's length" if PID == "moving_truck"
            else "2026-10-10 prop audit")
    BL.save_prop(root, PID, "vehicles", os.environ.get("VEH_NOTE") or (
        f"TRELLIS.2 image-to-3D from an original Krea2 concept, {when}; "
        "the procedural source stays in assets/maps/showhome/build_props.py"))
    entry = BL.CATALOG[-1]
    cat_path = ROOT / "assets/props/catalog.json"
    data = json.loads(cat_path.read_text())  # re-read right before writing: another tool may have changed it
    old = next((r for r in data["props"] if r["id"] == PID), None)
    if old:
        entry["tags"] = old.get("tags", entry["tags"])
        data["props"] = [r if r["id"] != PID else entry for r in data["props"]]
    else:
        entry["tags"] = entry["tags"] + [t for t in os.environ.get("VEH_TAGS", "").split(",") if t]
        data["props"].append(entry)
    C.write(cat_path, data)
    C.write(ROOT / "assets/props/vehicles" / PID / "metadata.json", entry)
    STATS["catalog"] = entry
    json.dump(STATS, open(WORK / f"{PID}_stats.json", "w"), indent=1)
    log("catalog prop ready", entry["triangles"], "tris")


main()
