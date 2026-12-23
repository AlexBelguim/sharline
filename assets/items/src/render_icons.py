"""Render item icons (and review shots) from the game's own models. Headless Blender 5.2:

  blender -b --factory-startup -P assets/items/src/render_icons.py -- <jobs.json>

`registry.py` writes the jobs. Each job:
  {"id", "out" (absolute PNG), "mode": "icon" | "review", "w", "h" (pixels, already supersampled),
   "model" (absolute GLB), "parts": [{"file", "socket"}] (a gun's parts snapped onto its socket empties),
   "pose": [rx, ry, rz] degrees (turns the item before the camera), "hide": [node name suffixes],
   "fold": {"stock": part, "tube": [base node names], "back": y} (the stock, and the tube it sits on, turned round to lie
   along the gun's right side, its hinge at y), "show": [node name suffixes to force visible], "tint": {material name: [r, g, b] linear}}

THE ICON CAMERA (every icon, so they all match): orthographic, looking at the item from its RIGHT side (-X, the side
the gun icons show, muzzle toward the right of the picture), turned YAW_DEG toward the front (-Y) and PITCH_DEG
from above. The item's projected bounds fill the picture minus PAD_FRAC, centred. Lights: a warm key from the
camera's upper left, a cool fill, a teal rim from behind (the inventory mockups' night-hangar look) and a soft top
light, all scaled to the item's size. Transparent background. A runtime renderer (gun builds with other parts) should
copy these numbers.
"""
import json
import math
import os
import sys

import bpy
from mathutils import Euler, Matrix, Vector

VIEW = os.environ.get("ITEM_VIEW", "Standard")
LOOK = os.environ.get("ITEM_LOOK", "None")
YAW_DEG = 18.0
PITCH_DEG = 16.0
PAD_FRAC = 0.06

argv = sys.argv[sys.argv.index("--") + 1:]
JOBS = json.load(open(argv[0], encoding="utf-8"))["jobs"]


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    for eng in ("BLENDER_EEVEE", "BLENDER_EEVEE_NEXT"):
        try:
            sc.render.engine = eng
            break
        except TypeError:
            pass
    try:
        sc.eevee.taa_render_samples = 32
    except Exception:  # noqa: BLE001
        pass
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    sc.render.resolution_percentage = 100
    # Standard, not AgX: AgX greys the saturated paints and the glows out; the icons keep the game's vibrant colours.
    sc.view_settings.view_transform = VIEW
    try:
        sc.view_settings.look = LOOK
    except TypeError:
        pass
    world = bpy.data.worlds.new("w")
    sc.world = world
    world.use_nodes = True
    bg = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs[0].default_value = (0.34, 0.37, 0.42, 1)
    bg.inputs[1].default_value = 0.55
    return sc


def clear_objects():
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.images, bpy.data.lights, bpy.data.cameras):
        for b in list(coll):
            if b.users == 0:
                coll.remove(b)


def import_glb(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path)
    return [o for o in bpy.data.objects if o not in before]


def attach(base, part):
    sock = next((o for o in base if o.name.startswith(part["socket"])), None)
    new = import_glb(part["file"])
    if sock is None:
        print("[icons] no socket", part["socket"], "for", part["file"])
        return new
    for o in new:
        if o.parent is None:
            mb = o.matrix_basis.copy()
            o.parent = sock
            o.matrix_parent_inverse = Matrix.Identity(4)
            o.matrix_basis = mb
    return new


def fold_stock(base, fold):
    """The stock swung forward on a hinge behind the receiver, lying along the side the camera sees."""
    new = attach(base, fold["stock"])
    bpy.context.view_layer.update()
    tube = [o for o in base if o.name in fold["tube"]]
    top = [o for o in new if o.parent not in new] + tube
    pts = world_verts([o for o in new + tube if o.type == "MESH"])
    front, wide = min(p.y for p in pts), max(p.x for p in pts)
    beside = min(p.x for p in world_verts([o for o in base if o.type == "MESH" and o not in tube])
                 if abs(p.y - fold["back"]) < 0.10 and p.z > 0)
    turned = Matrix.Translation((beside - 0.003 - max(wide, -min(p.x for p in pts)), fold["back"] + front, 0)) \
        @ Matrix.Rotation(math.pi, 4, "Z")
    where = [(o, turned @ o.matrix_world) for o in top]
    for o, m in where:
        o.matrix_world = m
    return new


def visible_meshes(objs):
    return [o for o in objs if o.type == "MESH" and not o.hide_render]


def world_verts(objs):
    dg = bpy.context.evaluated_depsgraph_get()
    pts = []
    for o in objs:
        ev = o.evaluated_get(dg)
        me = ev.to_mesh()
        mw = ev.matrix_world
        pts.extend(mw @ v.co for v in me.vertices)
        ev.to_mesh_clear()
    return pts


def light(sc, name, energy, color, loc, target, size):
    ld = bpy.data.lights.new(name, "AREA")
    ld.energy = energy
    ld.color = color
    ld.size = size
    ob = bpy.data.objects.new(name, ld)
    sc.collection.objects.link(ob)
    ob.location = loc
    ob.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()


LIGHT = float(os.environ.get("ITEM_LIGHT", 0.40))  # overall light level (Standard view transform)
GLOW = float(os.environ.get("ITEM_GLOW", 0.10))  # emission is scaled by this in stills, so a glow keeps its hue instead of clipping to white


def lights(sc, c, r):
    r2 = r * r * LIGHT
    light(sc, "key", 300 * r2, (1.0, 0.95, 0.88), c + Vector((-1.6, -1.3, 1.7)) * r, c, 1.6 * r)
    light(sc, "fill", 110 * r2, (0.85, 0.9, 1.0), c + Vector((-1.5, 1.6, 0.3)) * r, c, 2.0 * r)
    light(sc, "rim", 320 * r2, (0.35, 0.95, 0.9), c + Vector((1.5, 0.5, 1.3)) * r, c, 1.2 * r)
    light(sc, "top", 140 * r2, (1.0, 1.0, 1.0), c + Vector((0, 0, 2.3)) * r, c, 2.0 * r)


def view_dir(yaw_deg, pitch_deg):
    y, p = math.radians(yaw_deg), math.radians(pitch_deg)
    return Vector((-math.cos(p) * math.cos(y), -math.sin(y) * math.cos(p), math.sin(p))).normalized()


def shoot(sc, job, objs):
    meshes = visible_meshes(objs)
    pts = world_verts(meshes)
    lo = Vector([min(p[k] for p in pts) for k in range(3)])
    hi = Vector([max(p[k] for p in pts) for k in range(3)])
    centre = (lo + hi) / 2
    size = max((hi - lo).length, 0.03)
    w, h = job["w"], job["h"]
    sc.render.resolution_x, sc.render.resolution_y = w, h
    cd = bpy.data.cameras.new("cam")
    cam = bpy.data.objects.new("cam", cd)
    sc.collection.objects.link(cam)
    sc.camera = cam
    cd.clip_start = 0.001
    cd.clip_end = 100
    if job.get("mode", "icon") == "icon":
        sc.render.film_transparent = True
        d = view_dir(YAW_DEG, PITCH_DEG)
        if job.get("view") == "top":  # UI glyphs (the core sockets): straight down, +Y up the picture
            d = Vector((0.0, -1e-4, 1.0)).normalized()
        rot = (-d).to_track_quat("-Z", "Y")
        right = rot @ Vector((1, 0, 0))
        up = rot @ Vector((0, 1, 0))
        us = [p.dot(right) for p in pts]
        vs = [p.dot(up) for p in pts]
        ext_u, ext_v = max(us) - min(us), max(vs) - min(vs)
        pad = PAD_FRAC * min(w, h)
        s = max(ext_u / (w - 2 * pad), ext_v / (h - 2 * pad))
        cd.type = "ORTHO"
        cd.ortho_scale = s * max(w, h)
        mid = right * ((max(us) + min(us)) / 2) + up * ((max(vs) + min(vs)) / 2)
        depth = sum(p.dot(d) for p in pts) / len(pts)
        cam.location = mid + d * (depth + size * 4)
        cam.rotation_euler = rot.to_euler()
        lights(sc, centre, size)
    else:
        # review: perspective three-quarter from the front right, a little above, on a soft grey backdrop
        sc.render.film_transparent = False
        cd.type = "PERSP"
        cd.lens = 70
        d = view_dir(42, 24)
        fov = 2 * math.atan(36 / (2 * cd.lens))
        dist = (size * 0.5) / math.tan(fov / 2) * 1.25
        cam.location = centre + d * dist
        cam.rotation_euler = (-d).to_track_quat("-Z", "Y").to_euler()
        lights(sc, centre, size)
    sc.render.filepath = job["out"]
    os.makedirs(os.path.dirname(job["out"]), exist_ok=True)
    bpy.ops.render.render(write_still=True)
    print("[icons] wrote", job["out"])


def tone_glows():
    for m in bpy.data.materials:
        if not m.use_nodes:
            continue
        for n in m.node_tree.nodes:
            if n.type == "BSDF_PRINCIPLED" and not m.get("_toned"):
                n.inputs["Emission Strength"].default_value *= GLOW
        m["_toned"] = True


def apply_job_state(objs, job):
    for o in objs:
        name = o.name
        if any(name.endswith(s) for s in job.get("hide", [])):
            o.hide_render = True
            for c in o.children_recursive:
                c.hide_render = True
        if any(name.endswith(s) for s in job.get("show", [])):
            o.hide_render = False
    bt = job.get("body_tint")
    if bt:  # weapon_models.ron `tint`: body materials (not glass, lenses or reticles) mix toward rgb
        for m in bpy.data.materials:
            if not m.use_nodes or any(k in m.name.lower() for k in ("glass", "lens", "reticle", "glow")):
                continue
            p = next((n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if p is None or p.inputs["Base Color"].is_linked:
                continue
            c = p.inputs["Base Color"].default_value
            k = bt["mix"]
            p.inputs["Base Color"].default_value = (*(c[i] * (1 - k) + bt["rgb"][i] * k for i in range(3)), c[3])
    for mname, rgb in job.get("tint", {}).items():
        for m in bpy.data.materials:
            if m.name == mname or m.name.startswith(mname + "."):
                p = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
                p.inputs["Base Color"].default_value = (*rgb, 1.0)


def main():
    sc = reset()
    for job in JOBS:
        if not os.path.isfile(job["model"]):
            print("[icons] skip (no model yet)", job["model"])
            continue
        clear_objects()
        objs = import_glb(job["model"])
        for part in job.get("parts", []):
            objs += attach(objs, part)
        if job.get("fold"):
            objs += fold_stock(objs, job["fold"])
        roots = [o for o in objs if o.parent is None]
        pose = job.get("pose")
        if pose:
            m = Euler([math.radians(a) for a in pose], "XYZ").to_matrix().to_4x4()
            for r in roots:
                r.matrix_world = m @ r.matrix_world
        apply_job_state(objs, job)
        tone_glows()
        bpy.context.view_layer.update()
        shoot(sc, job, objs)


main()
