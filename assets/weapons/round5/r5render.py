"""Presentation renders for the round-5 guns and attachments: the Mako's studio look (neutral grey studio, Standard
view transform, Cycles), always on the CPU so the shared GPU stays free for ComfyUI / TRELLIS jobs."""
import math
import os

import bpy
from mathutils import Euler, Matrix, Quaternion, Vector

import blender_common as bc

VIEWS = {
    "right": (1, 0, 0.05),          # +X camera = the gun's LEFT side (player-facing side)
    "left": (-1, 0, 0.05),          # -X camera = the shooter's right (ports, handles)
    "three_quarter": (0.75, -1, 0.35),
    "three_quarter_back": (-0.8, 0.9, 0.35),
    "front": (0, -1, 0.08),
    "back": (0, 1, 0.08),
    "top": (0.0005, 0, 1),
    "low": (0.6, -1, -0.15),
    "fr_right": (-0.85, -0.75, 0.40),
}


def studio(samples=40):
    sc = bpy.context.scene
    bc.setup_studio(bg=(0.55, 0.55, 0.55), strength=0.28)
    w = sc.world
    bgn = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    bgn.inputs[1].default_value = 0.90
    vs = sc.view_settings
    try:
        vs.view_transform = "Standard"
        vs.look = "None"
    except Exception:
        pass
    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"
    sc.cycles.samples = samples
    sc.cycles.use_denoising = True
    try:
        sc.cycles.denoiser = "OPENIMAGEDENOISE"
    except Exception:
        pass
    sc.render.film_transparent = False
    sc.render.image_settings.file_format = "PNG"
    sc.render.resolution_percentage = 100


def _cam():
    sc = bpy.context.scene
    cd = bpy.data.cameras.get("_RCam") or bpy.data.cameras.new("_RCam")
    cam = bpy.data.objects.get("_RCam") or bpy.data.objects.new("_RCam", cd)
    if cam.name not in sc.collection.objects:
        sc.collection.objects.link(cam)
    cd.clip_start = 0.005
    cd.clip_end = 100
    sc.camera = cam
    return cam, cd


def show_only(objs):
    keep = {o.name for o in objs}
    for o in bpy.data.objects:
        if o.type in ("MESH", "CURVE"):
            o.hide_render = o.name not in keep


def bounds(objs):
    dg = bpy.context.evaluated_depsgraph_get()
    mn = Vector((1e9, 1e9, 1e9))
    mx = Vector((-1e9, -1e9, -1e9))
    for o in objs:
        if o.type != "MESH":
            continue
        ev = o.evaluated_get(dg)
        for c in ev.bound_box:
            w = ev.matrix_world @ Vector(c)
            mn = Vector(map(min, mn, w))
            mx = Vector(map(max, mx, w))
    return mn, mx


def shoot(objs, path, view, res=(1200, 800), focus=None, lens=85, margin=1.06, ortho=False, samples=None):
    """Render `objs` (everything else hidden) from `view` (name or direction), auto-framed on their bounds or on
    focus = (centre, radius)."""
    sc = bpy.context.scene
    if samples:
        sc.cycles.samples = samples
    show_only(objs)
    cam, cd = _cam()
    sc.render.resolution_x, sc.render.resolution_y = res
    if focus:
        centre, radius = Vector(focus[0]), focus[1]
    else:
        mn, mx = bounds(objs)
        centre = (mn + mx) / 2
        radius = (mx - mn).length / 2
    d = Vector(VIEWS[view] if isinstance(view, str) else view).normalized()
    cd.lens = lens
    aspect = res[0] / res[1]
    if ortho:
        cd.type = "ORTHO"
        cd.ortho_scale = radius * 2 * margin * max(1.0, aspect if aspect < 1 else 1.0)
        dist = radius * 4
    else:
        cd.type = "PERSP"
        fov = 2 * math.atan(cd.sensor_width / (2 * lens))
        if aspect < 1:
            fov = 2 * math.atan(math.tan(fov / 2) * aspect)
        dist = radius * margin / math.sin(fov / 2)
    cam.location = centre + d * dist
    up = "Y"
    if abs(d.z) > 0.98:
        cam.rotation_euler = (centre - cam.location).to_track_quat("-Z", "Y").to_euler()
        # top view: muzzle (-Y) to the left of the frame
        cam.rotation_euler = Euler((0, 0, math.radians(-90)), "XYZ")
    else:
        cam.rotation_euler = (centre - cam.location).to_track_quat("-Z", up).to_euler()
    os.makedirs(os.path.dirname(path), exist_ok=True)
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    print("rendered", path, flush=True)
    return path


# ------------------------------------------------------------------------------------------------ view model
# Blender model axes (muzzle -Y, up +Z, +X = shooter's left) -> the game's view axes (+X right, +Y up, -Z ahead):
# glTF (x, z, -y), then the half turn about Y (weapon_models.rs face_ahead): view = (-x, z, y).
MODEL_TO_VIEW = Matrix(((-1, 0, 0, 0), (0, 0, 1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))


def view_matrix_hip(hip):
    """weapon_models.rs first_person_rig: hip = (pos, yaw, pitch, roll); lean = Ry(yaw) Rx(pitch) Rz(roll)."""
    pos, yaw, pitch, roll = hip
    lean = (Matrix.Rotation(math.radians(yaw), 4, "Y") @ Matrix.Rotation(math.radians(pitch), 4, "X") @
            Matrix.Rotation(math.radians(roll), 4, "Z"))
    return Matrix.Translation(Vector(pos)) @ lean @ MODEL_TO_VIEW


def view_matrix_ads(eye_model):
    """Aimed: the gun turned to face ahead and moved so its eye point (model space) sits on the camera."""
    e = MODEL_TO_VIEW @ Vector((*eye_model, 1.0))
    return Matrix.Translation(-Vector((e.x, e.y, e.z))) @ MODEL_TO_VIEW


def viewmodel_shot(roots, matrix, path, res=(1280, 720), vfov_deg=68.0, samples=None, extra=()):
    """The camera at the view origin looking down -Z (Blender camera default), the gun roots placed by `matrix`
    (their original transforms are restored afterwards). vfov 68 = settings.ron viewmodel_fov (vertical)."""
    sc = bpy.context.scene
    if samples:
        sc.cycles.samples = samples
    saved = {r.name: r.matrix_world.copy() for r in roots}
    for r in roots:
        r.matrix_world = matrix @ r.matrix_world
    bpy.context.view_layer.update()
    objs = []
    for r in roots:
        objs += [o for o in [r] + list(r.children_recursive) if o.type == "MESH"]
    show_only(objs + list(extra))
    cam, cd = _cam()
    cd.type = "PERSP"
    cd.sensor_fit = "VERTICAL"
    cd.sensor_height = 24.0
    cd.lens = 12.0 / math.tan(math.radians(vfov_deg) / 2)
    cd.clip_start = 0.01
    cam.location = (0, 0, 0)
    cam.rotation_euler = (0, 0, 0)
    sc.render.resolution_x, sc.render.resolution_y = res
    sc.render.filepath = path
    os.makedirs(os.path.dirname(path), exist_ok=True)
    bpy.ops.render.render(write_still=True)
    cd.sensor_fit = "AUTO"
    for r in roots:
        r.matrix_world = saved[r.name]
    bpy.context.view_layer.update()
    print("rendered", path, flush=True)
    return path


def clay(on):
    vl = bpy.context.view_layer
    if not on:
        vl.material_override = None
        return
    m = bpy.data.materials.get("_Clay") or bpy.data.materials.new("_Clay")
    m.use_nodes = True
    pr = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    pr.inputs["Base Color"].default_value = (0.62, 0.62, 0.62, 1.0)
    pr.inputs["Roughness"].default_value = 0.45
    pr.inputs["Metallic"].default_value = 0.0
    vl.material_override = m
