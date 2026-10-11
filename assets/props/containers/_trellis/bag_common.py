"""Shared pipeline for the TRELLIS-based soft bags (backpack, duffel_bag), 2026-10-11 prop rebuild.

Used by assets/props/containers/backpack/build_backpack.py and duffel_bag/build_duffel_bag.py (headless Blender 5.2):

1. import the full-quality TRELLIS.2 GLB (made from a Krea2 concept by gen_inputs.py + tools/trellis_gen.py), weld it,
   turn it so its front faces -Y, scale it uniformly to a real size, centre it and stand it on Z = 0;
2. exterior cull (TRELLIS builds closed double sheets; faces no outside ray can see are deleted) and a collapse to the
   game budget, as in the TRELLIS.2 prop test (assets/props/_tests/trellis2/scripts/process_prop.py);
3. Smart UV and a CPU rebake from the full mesh: base colour through emission (JPEG) and a tangent normal map (PNG);
   style-guide roughness, no metal;
4. the lid / top panel is cut off along a plane (bisect, so the cut is clean) and becomes OPEN_LID_Flap, hinged at
   its back edge on axis X and exported half open (the bag-flap loot rule, 15-45 deg). The body gets a rolled rim
   binding and a dark lined cavity with a floor, so the open gap reads as an opening; the lid gets a lined underside;
5. fabric COL_ volumes under the old names (COL_Bag_End, COL_Bag_Side, COL_Flap on the lid), LOOT_SLOT_0 on the
   cavity floor, and the export through build_library.save_prop (glb, lod1, collision.json, metadata, catalog entry).
"""
import json
import math
import os
import sys
import time
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(ROOT / "assets/maps/showhome_v3"))
import common as C  # noqa: E402
import build_library as BL  # noqa: E402

T0 = time.time()


def log(*a):
    print("[BAG %6.1fs]" % (time.time() - T0), *a, flush=True)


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
    bpy.ops.import_scene.gltf(filepath=str(path), merge_vertices=True)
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


def place(ob, yaw, fit_axis, fit_m, tilt_x=0.0):
    """Turn by yaw (and tilt about X), scale uniformly so the fit axis measures fit_m, centre X/Y, stand on Z = 0."""
    ob.data.transform(Matrix.Rotation(math.radians(yaw), 4, "Z"))
    if tilt_x:
        ob.data.transform(Matrix.Rotation(math.radians(tilt_x), 4, "X"))
    pts = [v.co for v in ob.data.vertices]
    mn = Vector([min(p[k] for p in pts) for k in range(3)])
    mx = Vector([max(p[k] for p in pts) for k in range(3)])
    s = fit_m / (mx[fit_axis] - mn[fit_axis])
    ob.data.transform(Matrix.Translation(Vector((-(mn.x + mx.x) / 2, -(mn.y + mx.y) / 2, -mn.z))))
    ob.data.transform(Matrix.Scale(s, 4))
    ob.data.update()
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bm.to_mesh(ob.data)
    bm.free()
    pts = [v.co for v in ob.data.vertices]
    size = [max(p[k] for p in pts) - min(p[k] for p in pts) for k in range(3)]
    log("placed: scale %.3f size %s" % (s, [round(x, 3) for x in size]))
    return size


def exterior(src, target, proxy=60000, ndirs=60, voxel_div=110):
    ob = src.copy()
    ob.data = src.data.copy()
    ob.name = src.name.replace("_full", "_low")
    bpy.context.scene.collection.objects.link(ob)
    select_only(ob)
    me = ob.data
    while me.uv_layers:
        me.uv_layers.remove(me.uv_layers[0])
    try:
        bpy.ops.mesh.customdata_custom_splitnormals_clear()
    except Exception:
        pass
    # TRELLIS's double-layer, non-manifold sheets collapse badly at a small budget (flipped faces, stalls): a voxel
    # remesh first gives one watertight outward surface (thin straps survive at size/110, about 5 mm here).
    size = max(ob.dimensions)
    mod = ob.modifiers.new("vox", "REMESH")
    mod.mode = "VOXEL"
    mod.voxel_size = size / voxel_div
    mod.adaptivity = 0.0
    bpy.ops.object.modifier_apply(modifier=mod.name)
    log("voxel remesh %.4f m -> %d tris" % (size / voxel_div, tris(ob)))
    mod = ob.modifiers.new("pre", "DECIMATE")
    mod.ratio = min(1.0, proxy / tris(ob))
    mod.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier=mod.name)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bm.faces.ensure_lookup_table()
    bvh = BVHTree.FromBMesh(bm)
    eps = 2e-4 * size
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
        # After the voxel remesh the surface is one closed sheet, so only a few pockets are hidden (between a
        # handle and the body); deleting them would leave holes, so the cull only counts them now.
        if False and not any(bvh.ray_cast(c, d)[0] is None for d in cand):
            hidden.append(f)
    nh = len(hidden)
    bmesh.ops.delete(bm, geom=hidden, context="FACES")
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=.0008)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=1e-5)
    bm.to_mesh(ob.data)
    bm.free()
    for i in range(10):
        got = tris(ob)
        if got <= target * 1.06:
            break
        mod = ob.modifiers.new(f"dec{i}", "DECIMATE")
        mod.ratio = target / got
        mod.use_collapse_triangulate = True
        bpy.ops.object.modifier_apply(modifier=mod.name)
    log("exterior cull removed %d proxy faces -> %d tris" % (nh, tris(ob)))
    return ob


def bisect(ob, co, no):
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    geom = list(bm.verts) + list(bm.edges) + list(bm.faces)
    bmesh.ops.bisect_plane(bm, geom=geom, plane_co=Vector(co), plane_no=Vector(no), dist=1e-5)
    bm.to_mesh(ob.data)
    bm.free()


def principled(m):
    return next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")


def bake(low, high, pid, work, res=1024):
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"            # no GPU flag needed; the GPU is shared with ComfyUI and the game
    sc.cycles.samples = 4
    sc.render.bake.use_selected_to_active = True
    r = max(high.dimensions)
    sc.render.bake.cage_extrusion = 0.02 * r
    sc.render.bake.max_ray_distance = 0.05 * r
    sc.render.bake.margin = 8
    me = low.data
    me.uv_layers.new(name="UVMap")
    select_only(low)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.006, area_weight=0.0, correct_aspect=True)
    bpy.ops.object.mode_set(mode="OBJECT")
    m = bpy.data.materials.new("M_BAG_" + pid)
    m.use_nodes = True
    nt = m.node_tree
    bs = principled(m)
    low.data.materials.clear()
    low.data.materials.append(m)
    imgs = {}
    for key, cs in (("basecolor", "sRGB"), ("normal", "Non-Color")):
        img = bpy.data.images.new(f"{pid}_{key}", res, res, alpha=False)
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
        log("baked", key, "%.1fs" % (time.time() - t0))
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
    bs.inputs["Roughness"].default_value = 0.8
    bs.inputs["Metallic"].default_value = 0.0
    tex = Path(work) / "tex"
    tex.mkdir(parents=True, exist_ok=True)
    img, node = imgs["normal"]
    img.filepath_raw = str(tex / f"{pid}_trellis_normal.png")
    img.file_format = "PNG"
    img.save()
    img, node = imgs["basecolor"]
    sc.view_settings.view_transform = "Standard"
    sc.view_settings.look = "None"
    st = sc.render.image_settings
    st.file_format = "JPEG"
    st.quality = 90
    jpg = tex / f"{pid}_trellis_basecolor.jpg"
    img.save_render(str(jpg))
    node.image = bpy.data.images.load(str(jpg))
    node.image.colorspace_settings.name = "sRGB"
    m["phys"] = "fabric"
    return m


# ------------------------------------------------------------------------------------------- cut, rim, cavity
def loop_area(loop):
    a = 0.0
    for i in range(len(loop)):
        p, q = loop[i].co, loop[(i + 1) % len(loop)].co
        a += p.x * q.y - q.x * p.y
    return abs(a) / 2


def boundary_loops(bm, on_plane, close_gap=.02):
    """Loops of boundary edges whose verts satisfy on_plane(v.co), largest enclosed area first. Chains (open loops)
    are kept only when their two ends are within close_gap (they are then closed)."""
    edges = [e for e in bm.edges if e.is_boundary and on_plane(e.verts[0].co) and on_plane(e.verts[1].co)]
    adj = {}
    for e in edges:
        a, b = e.verts
        adj.setdefault(a, []).append(b)
        adj.setdefault(b, []).append(a)
    seen, loops = set(), []
    starts = [v for v in adj if len(adj[v]) == 1] + [v for v in adj if len(adj[v]) != 1]
    for start in starts:
        if start in seen:
            continue
        loop = [start]
        seen.add(start)
        prev, cur = None, start
        while True:
            nxt = [v for v in adj[cur] if v is not prev and v not in seen]
            if not nxt:
                break
            prev, cur = cur, nxt[0]
            loop.append(cur)
            seen.add(cur)
        closed = len(loop) >= 3 and (start in adj[loop[-1]] or (loop[-1].co - start.co).length < close_gap)
        if closed:
            loops.append(loop)
    loops.sort(key=lambda l: -loop_area(l))
    return loops


def face_toward(bm, verts, want):
    """Make a face; flip it so its normal points along `want`."""
    try:
        f = bm.faces.new(verts)
    except ValueError:
        return None
    f.normal_update()
    if f.normal.dot(want) < 0:
        f.normal_flip()
    return f


def planar_uv(faces, uv_layer, scale=2.0):
    """Planar UVs along each new face's main axis (the lining and binding are flat colours; this keeps the UVs
    undistorted for the audit)."""
    for f in faces:
        f.normal_update()
        n = f.normal
        k = max(range(3), key=lambda i: abs(n[i]))
        ax = [i for i in range(3) if i != k]
        for loop in f.loops:
            loop[uv_layer].uv = (loop.vert.co[ax[0]] * scale, loop.vert.co[ax[1]] * scale)


def cut_outline(bm, z_cut, eps=2e-4):
    """The open boundary verts on the cut plane, ordered by angle around their centroid (the cut of a bag is star
    shaped, and the order bridges any gap a strap or handle leaves in the boundary)."""
    on = lambda v: abs(v.co.z - z_cut) < eps  # noqa: E731
    edges = [e for e in bm.edges if e.is_boundary and on(e.verts[0]) and on(e.verts[1])]
    # connected pieces of the cut; the bag's own outline is the widest one (a strap or handle cut by the plane makes
    # small separate rings, which close_small_holes caps later)
    parent = {}

    def find(v):
        while parent.setdefault(v, v) is not v:
            parent[v] = parent.setdefault(parent[v], parent[v])
            v = parent[v]
        return v
    for e in edges:
        ra, rb = find(e.verts[0]), find(e.verts[1])
        if ra is not rb:
            parent[rb] = ra
    groups = {}
    for v in list(parent):
        groups.setdefault(find(v), []).append(v)

    def extent(g):
        xs = [v.co.x for v in g]
        ys = [v.co.y for v in g]
        return (max(xs) - min(xs)) * (max(ys) - min(ys))
    vs = max(groups.values(), key=extent) if groups else []
    if len(vs) < 3:
        raise RuntimeError("no cut outline at z=%.3f" % z_cut)
    c = sum((v.co for v in vs), Vector()) / len(vs)
    vs.sort(key=lambda v: math.atan2(v.co.y - c.y, v.co.x - c.x))
    return vs, Vector((c.x, c.y, z_cut))


def stitch(bm, outer, inner, want, mat_idx, out_faces):
    """Triangles between two closed rings of different vertex counts, both ordered by angle. want(verts) gives the
    direction each new face should face."""
    n, m = len(outer), len(inner)
    i = j = 0
    while i < n or j < m:
        a, b = outer[i % n], inner[j % m]
        if ((i + 1) / n <= (j + 1) / m and i < n) or j >= m:
            vs = [a, outer[(i + 1) % n], b]
            i += 1
        else:
            vs = [a, inner[(j + 1) % m], b]
            j += 1
        f = face_toward(bm, vs, want(vs))
        if f:
            f.material_index = mat_idx
            out_faces.append(f)


def cavity(body, z_cut, depth, rim_w, lining_idx, rim_idx, shrink=.86, band=True):
    """Close the body's cut from its own outline: a binding band rolling in (rim_w) and down 2 cm from the cut edge,
    lined walls down to a floor, one ring vertex per outline vertex so nothing crosses (the lining makes the open gap
    read as an opening; the walls start at the outline, so their outside stays inside the bag's shell)."""
    bm = bmesh.new()
    bm.from_mesh(body.data)
    uv = bm.loops.layers.uv.active
    outline, c = cut_outline(bm, z_cut)
    n = len(outline)
    P = [Vector((v.co.x, v.co.y)) for v in outline]
    area = sum(P[i].x * P[(i + 1) % n].y - P[(i + 1) % n].x * P[i].y for i in range(n))
    sgn = 1.0 if area > 0 else -1.0          # the angle order is counter-clockwise: inward is the left normal
    lip, bottom = [], []
    for i in range(n):
        t = (P[(i + 1) % n] - P[i - 1])
        if t.length < 1e-9:
            t = Vector((1, 0))
        t.normalize()
        inward = Vector((-t.y, t.x)) * sgn
        q = P[i] + inward * rim_w
        lip.append(bm.verts.new((q.x, q.y, z_cut - .02)))
        b = Vector((c.x, c.y)) + (q - Vector((c.x, c.y))) * shrink
        bottom.append(bm.verts.new((b.x, b.y, z_cut - depth)))

    def inward_of(vs):
        m = sum((v.co for v in vs), Vector()) / len(vs)
        return Vector((c.x - m.x, c.y - m.y, .3 * (abs(c.x - m.x) + abs(c.y - m.y))))
    new_faces = []
    for i in range(n):
        j = (i + 1) % n
        rings = ((outline, lip, rim_idx), (lip, bottom, lining_idx)) if band else ((outline, bottom, lining_idx),)
        for ring_a, ring_b, mat in rings:
            vs = [ring_a[i], ring_a[j], ring_b[j], ring_b[i]]
            f = face_toward(bm, vs, inward_of(vs))
            if f:
                f.material_index = mat
                new_faces.append(f)
    if not band:
        bmesh.ops.delete(bm, geom=lip, context="VERTS")
    floor_c = bm.verts.new((c.x, c.y, z_cut - depth))
    for i in range(n):
        f = face_toward(bm, [bottom[i], bottom[(i + 1) % n], floor_c], Vector((0, 0, 1)))
        if f:
            f.material_index = lining_idx
            new_faces.append(f)
    planar_uv(new_faces, uv)
    bm.to_mesh(body.data)
    bm.free()
    return c, z_cut - depth


def lid_underside(lid, z_cut, lining_idx, lift=.012):
    """Cap the lid's cut with a shallow lined dish (visible from below once it opens)."""
    bm = bmesh.new()
    bm.from_mesh(lid.data)
    uv = bm.loops.layers.uv.active
    outline, c = cut_outline(bm, z_cut)
    cc = bm.verts.new((c.x, c.y, z_cut + lift))
    new_faces = []
    for i in range(len(outline)):
        f = face_toward(bm, [outline[i], outline[(i + 1) % len(outline)], cc], Vector((0, 0, -1)))
        if f:
            f.material_index = lining_idx
            new_faces.append(f)
    planar_uv(new_faces, uv)
    bm.to_mesh(lid.data)
    bm.free()


def close_small_holes(ob, mat_idx, max_sides=40, ground=.01):
    """Fill the small open holes the cut leaves (a strap's seam to the lid, the lid's side at a strap), not the
    culled underside on the ground."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    uv = bm.loops.layers.uv.active
    edges = [e for e in bm.edges if e.is_boundary and min(e.verts[0].co.z, e.verts[1].co.z) > ground]
    res = bmesh.ops.holes_fill(bm, edges=edges, sides=max_sides)
    faces = res["faces"]
    for f in faces:
        f.material_index = mat_idx
    # holes_fill winds the new faces like their neighbours
    planar_uv(faces, uv)
    bm.to_mesh(ob.data)
    bm.free()
    log("filled", len(faces), "small holes in", ob.name)


def lid_faces(ob, pick, z_cut, ground=.03):
    """Face indices of the lid: faces whose centre pick() accepts, plus the islands the cut leaves on the body that
    hang from the cut plane without reaching the ground (a strap or handle stub belongs to the lid)."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bm.faces.ensure_lookup_table()
    lid = {f.index for f in bm.faces if pick(f.calc_center_median())}
    seen = set(lid)
    for f in bm.faces:
        if f.index in seen:
            continue
        comp, stack = [], [f]
        seen.add(f.index)
        while stack:
            g = stack.pop()
            comp.append(g)
            for e in g.edges:
                for h in e.link_faces:
                    if h.index not in seen:
                        seen.add(h.index)
                        stack.append(h)
        zs = [v.co.z for g in comp for v in g.verts]
        if min(zs) > ground and max(zs) >= z_cut - .002:
            lid.update(g.index for g in comp)
    bm.free()
    return lid


def separate(ob, picked):
    """Move the faces whose index is in `picked` into a new object (same materials); returns it."""
    def keep(want_picked):
        bm = bmesh.new()
        bm.from_mesh(ob.data)
        bm.faces.ensure_lookup_table()
        drop = [f for f in bm.faces if (f.index in picked) != want_picked]
        bmesh.ops.delete(bm, geom=drop, context="FACES")
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
        return bm
    other = ob.copy()
    other.data = ob.data.copy()
    bpy.context.scene.collection.objects.link(other)
    bm = keep(True)
    bm.to_mesh(other.data)
    bm.free()
    bm = keep(False)
    bm.to_mesh(ob.data)
    bm.free()
    return other


def build_bag(pid, full_glb, work, yaw, fit_axis, fit_m, target, z_cut_frac, ajar, cavity_depth_frac=.62,
              lid_pick=None, tilt_x=0.0, source_note="", input_png="", back_keep=0.0, hinge_back=(0.0, 0.0), band=True):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    full = import_full(full_glb, pid + "_full")
    size = place(full, yaw, fit_axis, fit_m, tilt_x)
    low = exterior(full, target)
    select_only(low)
    bpy.ops.object.shade_smooth()
    h = size[2]
    z_cut = h * z_cut_frac
    bisect(low, (0, 0, z_cut), (0, 0, 1))
    y_back = size[1] / 2 - back_keep if back_keep else 9.0     # faces behind y_back stay on the body (straps)
    if back_keep:
        bisect(low, (0, y_back, 0), (0, 1, 0))
    bake(low, full, pid, work)
    bpy.data.objects.remove(full, do_unlink=True)
    # build_library.begin() resets the scene, so set the root up the same way by hand (as process_vehicle does)
    BL.mats()
    root = C.empty("PROP_" + pid)
    root["id"] = pid
    root["category"] = "containers"
    root["front"] = "design -Y"
    root["source"] = "TRELLIS.2 image-to-3D from an original Krea2 concept (placeholder grade, DIRECTION_LOG 19)"
    root["licence"] = "project original"
    root["container"] = pid
    root["size"] = "small"
    root["search_s"] = 4
    root["lootable"] = True
    root["pivot"] = "ground centre"
    root["source_pipeline"] = "Krea2 concept -> TRELLIS.2 -> exterior cull -> collapse -> Smart UV -> CPU rebake -> " \
                              "lid cut along a plane, lined cavity"
    bag_mat = low.data.materials[0]
    lining = C.material("BagLining", "fabric", None, (.045, .045, .05), rough=.9)
    rim_mat = C.material("BagBinding", "fabric", None, (.10, .095, .09), rough=.85)
    low.data.materials.append(lining)
    low.data.materials.append(rim_mat)
    pick = lid_pick or (lambda c: c.z > z_cut and c.y < y_back)
    lid = separate(low, lid_faces(low, pick, z_cut))
    body = low
    body.name = "BAG_" + pid + "_Body"
    lid.name = "OPEN_LID_Flap"
    # the cavity: rim binding and lined walls down to a floor
    centre, floor_z = cavity(body, z_cut, h * cavity_depth_frac * z_cut_frac, .012, 1, 2, band=band)
    lid_underside(lid, z_cut, 1)
    close_small_holes(body, 1)
    close_small_holes(lid, 1)
    for o in (body, lid):
        o.data.update()
        for p in o.data.polygons:
            p.use_smooth = True
    # hinge: the lid's back edge (largest Y of the lid) on the cut plane, axis X; exported half open
    ly = max(v.co.y for v in lid.data.vertices)
    # hinge_back moves the axis behind and above the cut edge (a fabric hinge), so the back of the lid swings clear
    pivot = Vector((0, ly + hinge_back[0], z_cut + hinge_back[1]))
    C.parent_keep(body, root)
    lid.data.transform(Matrix.Translation(-pivot))
    lid.location = pivot
    lid.parent = root
    lid.rotation_mode = "XYZ"           # the glTF import left it in quaternion mode
    lid["axis"] = "X"
    lid["ajar"] = -ajar
    lid["pose"] = "ajar"
    lid["pose_unit"] = "degrees"
    lid["min_deg"] = -100
    lid["max_deg"] = 0
    lid["closed_rotation_deg"] = 0
    # collision (closed pose, root frame): four fabric walls under the cut, and the flap
    # the bag's own cross-section at mid height (not its handles or straps): x from the middle of its depth, y from
    # the middle of its length
    band = [v.co for v in body.data.vertices if .25 * z_cut < v.co.z < .75 * z_cut]
    xr = max(abs(p.x) for p in band)
    yr = max(abs(p.y) for p in band)
    cy = [p.y for p in band if abs(p.x) < .6 * xr]
    cx = [p.x for p in band if abs(p.y) < .6 * yr]
    mn = Vector((min(cx), min(cy), 0))
    mx = Vector((max(cx), max(cy), z_cut))
    t = .04
    w_top = z_cut * .97
    for x in (mn.x * .9, mx.x * .9):                      # end walls, 4 cm thick, inside the outer surface
        x0, x1 = sorted((x, x - math.copysign(t, x)))
        C.col_box("Bag_End", (x0, mn.y * .72, 0), (x1, mx.y * .72, w_top), "fabric", parent=root)
    for y in (mn.y * .88, mx.y * .88):                    # long walls
        y0, y1 = sorted((y, y - math.copysign(t, y)))
        C.col_box("Bag_Side", (mn.x * .78, y0, 0), (mx.x * .78, y1, w_top), "fabric", parent=root)
    lv = [lid.matrix_world @ v.co for v in lid.data.vertices]
    lmn = Vector([min(p[k] for p in lv) for k in range(3)])
    lmx = Vector([max(p[k] for p in lv) for k in range(3)])
    # a slab through the lid (its curved top would leave a full box's upper corners off the art)
    co = C.col_box("Flap", (lmn.x * .8, lmn.y * .8 + lmx.y * .2, z_cut),
                   (lmx.x * .8, lmx.y - .01, z_cut + max(.02, .6 * (lmx.z - z_cut))), "fabric")
    co.parent = lid
    co.matrix_parent_inverse = Matrix.Identity(4)
    co.location = -pivot
    lid["collision"] = co.name
    lid.rotation_euler.x = math.radians(-ajar)
    BL.slot(root, (centre.x, centre.y, floor_z + .03))
    entry_n = len(BL.CATALOG)
    BL.save_prop(root, pid, "containers", "TRELLIS.2 image-to-3D from an original Krea2 concept (%s), rebuilt "
                 "2026-10-11; lid cut and lined procedurally, assets/props/containers/%s/build_%s.py" % (
                     source_note, pid, pid), container=pid)
    entry = BL.CATALOG[entry_n]
    cat_path = ROOT / "assets/props/catalog.json"
    data = json.loads(cat_path.read_text())
    data["props"] = [r if r["id"] != pid else entry for r in data["props"]]
    C.write(cat_path, data)
    stats = dict(id=pid, full=Path(full_glb).name, input=input_png, yaw=yaw, fit=[fit_axis, fit_m], z_cut=z_cut,
                 size_m=entry["size_m"], triangles=entry["triangles"], ajar_deg=ajar)
    C.write(ROOT / "assets/props/containers" / pid / "trellis_stats.json", stats)
    log("BAG_READY", pid, entry["triangles"], "tris", [round(x, 3) for x in entry["size_m"]])
    return entry
