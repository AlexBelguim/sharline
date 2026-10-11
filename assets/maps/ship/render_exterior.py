"""Renders of the ship exterior, the launch shot keys and the drop pod (Cycles). It imports the exported GLBs into a
fresh scene, so the renders also check the files. The planet below, the moons, the suns, the stars and the
thruster plumes are render-only.

  blender -b --factory-startup -P assets/maps/ship/render_exterior.py -- [view,...]
"""
import json
import math
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import render_ship as RS  # noqa: E402

GAME = HERE.parents[2] / "game/assets/maps/ship"
OUT = HERE / "renders"


def load(name):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(GAME / name))
    new = [o for o in bpy.data.objects if o not in before]
    root = next(o for o in new if o.parent is None and o.type == "EMPTY")
    return root, new


def pod_matrix(pos, fwd, up):
    f, u = Vector(fwd).normalized(), Vector(up).normalized()
    y = -f
    x = y.cross(u).normalized()
    m = Matrix((x, y, u)).transposed().to_4x4()
    m.translation = Vector(pos)
    return m


def plume(parent_objs, M, name):
    """A render-only retro-thruster plume from each of the pod's four nozzles."""
    mats = bpy.data.materials.get("R_Plume")
    if mats is None:
        mats = bpy.data.materials.new("R_Plume")
        mats.use_nodes = True
        p = mats.node_tree.nodes["Principled BSDF"]
        p.inputs["Base Color"].default_value = (.35, .7, 1, 1)
        p.inputs["Emission Color"].default_value = (.35, .7, 1, 1)
        p.inputs["Emission Strength"].default_value = 5
        p.inputs["Alpha"].default_value = .35
    out = []
    for sx in (-1, 1):
        for sz in (-1, 1):
            bpy.ops.mesh.primitive_cone_add(vertices=16, radius1=.17, radius2=.03, depth=1.4)
            c = bpy.context.active_object
            c.name = name
            c.data.materials.append(mats)
            # the cone's wide end (local -Z) at the nozzle, pointing back along the pod's +Y
            c.matrix_world = M @ Matrix.Translation((sx * .36, 1.55 + .7, -.9 + sz * .36)) @ \
                Matrix.Rotation(math.radians(-90), 4, "X")
            out.append(c)
    return out


def setup_space(scene):
    RS.setup(scene)
    RS.backdrop(scene)
    pl = bpy.data.objects["R_Planet"]
    pl.location = (0, 15, -2545)            # the surface about 45 m under the ship (render-only)
    pl.scale = (2500 / 520,) * 3
    for n in pl.data.materials[0].node_tree.nodes:   # continents at this scale (the planet is 5x bigger here)
        if n.type == "TEX_NOISE":
            n.inputs["Scale"].default_value *= 14
    # planet-shine from below on the belly (render-only)
    d = bpy.data.lights.new("R_PlanetShine", "SUN")
    d.energy = .7
    d.color = (.55, .7, 1.0)
    ob = bpy.data.objects.new("R_PlanetShine", d)
    bpy.data.collections["_RENDER_ONLY"].objects.link(ob)
    ob.rotation_euler = Vector((0, 0, 1)).to_track_quat("-Z", "Y").to_euler()


def cam_to(cam, eye, target, fov_v=None, fov_h=None):
    cam.location = eye
    cam.rotation_euler = (Vector(target) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
    cam.data.sensor_fit = "HORIZONTAL"
    if fov_v and not fov_h:
        fov_h = math.degrees(2 * math.atan(math.tan(math.radians(fov_v) / 2) * 16 / 9))
    cam.data.angle = math.radians(fov_h)


def shot(scene, name, exposure=0.0):
    scene.view_settings.exposure = exposure
    scene.render.filepath = str(OUT / (name + ".jpg"))
    bpy.ops.render.render(write_still=True)
    print("rendered", name)


def want(names, n):
    return not names or any(n.startswith(x) or x in n for x in names)


def render(names=None):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    ship, ship_objs = load("ship_exterior.glb")
    xs = json.loads((GAME / "ship_exterior_sockets.json").read_text(encoding="utf8"))["sockets"]
    S = {s["name"]: s for s in xs}
    pods = []
    for k in range(4):
        root, objs = load("drop_pod.glb")
        p = S["POD_DROP_%d" % k]
        root.matrix_world = pod_matrix(p["position_design"], p["forward_design"], p["up_design"])
        pods.append((root, objs))
    setup_space(scene)
    OUT.mkdir(parents=True, exist_ok=True)
    cam = scene.camera
    scene.cycles.samples = 64

    def show_pods(ks):
        for k, (root, objs) in enumerate(pods):
            for o in objs:
                o.hide_render = k not in ks
        for o in bpy.data.objects:
            if o.name.startswith("R_Plume"):
                o.hide_render = True

    plumes = {}
    for k in (1, 2, 3):
        plumes[k] = plume(pods[k][1], pods[k][0].matrix_world, "R_Plume_%d" % k)
    # ---- the exterior against its concepts
    views = [("20_ext_side", (64, 15.8, 7.5), (0, 15.8, 0.6), 38, [0]),
             ("21_ext_three_quarter", (31, -22, 14), (0, 13, 1.2), 42, [0]),
             ("22_ext_rear_top", (-27, 52, 19), (0, 16, 2.0), 44, [0]),
             ("23_ext_belly_pod", (-7.5, 16.5, -4.6), (0, 22, -1.5), 60, [0])]
    for name, eye, tgt, fov, ks in views:
        if not want(names, name):
            continue
        show_pods(ks)
        cam_to(cam, eye, tgt, fov_h=fov)
        shot(scene, name)
    # ---- the launch shot keys, from the exported CAM_launch_* sockets
    for k in range(4):
        name = "24_launch_%d" % k
        if not want(names, name):
            continue
        c = S["CAM_launch_%d" % k]
        show_pods([k])
        for kk, objs in plumes.items():
            for o in objs:
                o.hide_render = kk != k
        eye = Vector(c["position_design"])
        cam_to(cam, eye, eye + Vector(c["forward_design"]), fov_v=c.get("fov_v_deg", 50))
        shot(scene, name)
    # ---- LOD1 at a far-view distance
    if want(names, "25_ext_lod1"):
        for o in ship_objs:
            o.hide_render = True
        show_pods([])
        lod, lod_objs = load("ship_exterior_lod1.glb")
        cam_to(cam, (46, 16, 2.4), (0, 15.5, 1.6), fov_h=38)
        shot(scene, "25_ext_lod1")
        for o in lod_objs:
            o.hide_render = True
        for o in ship_objs:
            o.hide_render = False
    # ---- the drop pod
    ps = json.loads((GAME / "drop_pod_sockets.json").read_text(encoding="utf8"))["sockets"]
    PS = {s["name"]: s for s in ps}
    root, objs = pods[0]
    M0 = root.matrix_world.copy()
    door = next(o for o in objs if o.name.startswith("DOOR_pod"))
    for name, eye, tgt, fov, door_open in (("30_pod", (3.7, -3.4, .2), (0, -.1, -.95), 42, False),
                                           ("31_pod_door_open", (3.4, .1, -.55), (0, .25, -1.0), 55, True)):
        if not want(names, name):
            continue
        for o in ship_objs:
            o.hide_render = True
        show_pods([0])
        root.matrix_world = Matrix.Translation((0, 0, 0))
        door.rotation_mode = "XYZ"
        door.rotation_euler = (0, math.radians(100) if door_open else 0, 0)
        cam_to(cam, eye, tgt, fov_h=fov)
        shot(scene, name, .3)
    if want(names, "32_pod_inside"):
        for o in ship_objs:
            o.hide_render = True
        show_pods([0])
        root.matrix_world = Matrix.Translation((0, 0, 0))
        door.rotation_euler = (0, 0, 0)
        c = PS["CAM_pod_inside"]
        eye = Vector(c["position_design"])
        fwd = Vector(c["forward_design"])
        # look out of the nose at the body: tip the pod nose-down over the planet for this frame
        R = Matrix.Rotation(math.radians(80), 4, "X")           # nose (-Y) turned down toward -Z
        root.matrix_world = R
        f = (R.to_3x3() @ fwd).normalized()
        up = R.to_3x3() @ Vector(c["up_design"])
        y = (up - f * up.dot(f)).normalized()          # a Blender camera looks down -Z with +Y up
        z = -f
        cam.matrix_world = Matrix.Translation(R @ eye) @ Matrix((y.cross(z), y, z)).transposed().to_4x4()
        cam.data.sensor_fit = "VERTICAL"
        cam.data.angle = math.radians(c.get("fov_v_deg", 70))
        shot(scene, "32_pod_inside", .6)
        cam.data.sensor_fit = "HORIZONTAL"
    root.matrix_world = M0
    for o in ship_objs:
        o.hide_render = False


if __name__ == "__main__" and "build_exterior.py" not in " ".join(sys.argv):
    args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    render(args or None)
