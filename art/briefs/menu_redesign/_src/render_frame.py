"""Render a frame's glb for the menu mockups: a full-body 3/4 hero, a head-and-shoulders portrait and a 4-view
turntable strip, transparent background, soft key light with a teal rim.

  blender -b --factory-startup -P render_frame.py -- <in.glb> <out_dir> <name>
"""
import math
import os
import sys

import bpy
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:]
GLB, OUT, NAME = argv[0], argv[1], argv[2]
os.makedirs(OUT, exist_ok=True)

bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
for eng in ("BLENDER_EEVEE_NEXT", "BLENDER_EEVEE"):
    try:
        sc.render.engine = eng
        break
    except TypeError:
        pass
sc.render.film_transparent = True
sc.view_settings.view_transform = "AgX"
sc.view_settings.look = "None"

bpy.ops.import_scene.gltf(filepath=GLB)
objs = [o for o in sc.objects if o.type == "MESH"]
arms = [o for o in sc.objects if o.type == "ARMATURE"]
print("meshes", len(objs), "armatures", len(arms), "actions", [a.name for a in bpy.data.actions][:40])

# A calm idle pose if the file carries one.
idle = next((a for a in bpy.data.actions if a.name.lower().startswith("idle")), None)
if idle and arms:
    arm = arms[0]
    if arm.animation_data is None:
        arm.animation_data_create()
    arm.animation_data.action = idle
    try:
        slot = idle.slots[0] if hasattr(idle, "slots") and len(idle.slots) else None
        if slot is not None:
            arm.animation_data.action_slot = slot
    except Exception as e:  # noqa: BLE001
        print("slot:", e)
    sc.frame_set(int(idle.frame_range[0]) + 10)
bpy.context.view_layer.update()

# Only the full-detail body: the far LOD and anything not on the rig (a stray helper sphere) stay out.
keep = [o for o in objs if o.name.upper().endswith("LOD0")] or [o for o in objs if o.parent is not None]
for o in objs:
    if o not in keep:
        o.hide_render = True
objs = keep


def bounds(obs):
    lo = Vector((1e9, 1e9, 1e9))
    hi = Vector((-1e9, -1e9, -1e9))
    dg = bpy.context.evaluated_depsgraph_get()
    for o in obs:
        ev = o.evaluated_get(dg)
        me = ev.to_mesh()
        for v in me.vertices:
            w = ev.matrix_world @ v.co
            lo = Vector(map(min, lo, w))
            hi = Vector(map(max, hi, w))
        ev.to_mesh_clear()
    return lo, hi


lo, hi = bounds(objs)
height = hi.z - lo.z
centre = (lo + hi) / 2
print("bounds", lo, hi, "height", height)

# The model faces -Y in Blender (front = -Y): the camera sits in front, to the model's right.
world = bpy.data.worlds.new("w")
sc.world = world
world.use_nodes = True
bg = world.node_tree.nodes.get("Background")
bg.inputs[0].default_value = (0.18, 0.2, 0.24, 1)
bg.inputs[1].default_value = 0.35


def light(name, kind, energy, color, loc, target, size=1.0):
    ld = bpy.data.lights.new(name, kind)
    ld.energy = energy
    ld.color = color
    if hasattr(ld, "size"):
        ld.size = size
    ob = bpy.data.objects.new(name, ld)
    sc.collection.objects.link(ob)
    ob.location = loc
    d = Vector(target) - Vector(loc)
    ob.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
    return ob


c = centre
light("key", "AREA", 380, (1.0, 0.95, 0.88), (c.x - 2.2, c.y - 3.0, c.z + 2.0), c, 2.5)
light("fill", "AREA", 120, (0.85, 0.9, 1.0), (c.x + 3.0, c.y - 2.0, c.z + 0.5), c, 3.0)
light("rim", "AREA", 520, (0.35, 0.95, 0.9), (c.x + 1.5, c.y + 3.0, c.z + 1.8), c, 1.5)

cam_data = bpy.data.cameras.new("cam")
cam = bpy.data.objects.new("cam", cam_data)
sc.collection.objects.link(cam)
sc.camera = cam


def shoot(path, w, h, yaw_deg, target, dist, lens, pitch_deg=4.0):
    sc.render.resolution_x = w
    sc.render.resolution_y = h
    cam_data.lens = lens
    yaw = math.radians(yaw_deg)
    pitch = math.radians(pitch_deg)
    # yaw 0: straight in front (-Y); positive: toward the model's right (-X).
    off = Vector((-math.sin(yaw) * math.cos(pitch), -math.cos(yaw) * math.cos(pitch), math.sin(pitch))) * dist
    cam.location = Vector(target) + off
    cam.rotation_euler = (Vector(target) - cam.location).to_track_quat("-Z", "Y").to_euler()
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    print("wrote", path)


body = Vector((c.x, c.y, lo.z + height * 0.5))
head = Vector((c.x, c.y, lo.z + height * 0.86))
shoot(os.path.join(OUT, f"{NAME}_hero.png"), 900, 1200, 28, body, height * 2.6, 50)
shoot(os.path.join(OUT, f"{NAME}_portrait.png"), 800, 800, 22, head, height * 0.95, 60, 6)
for i, yaw in enumerate((0, 90, 180, 270)):
    shoot(os.path.join(OUT, f"{NAME}_turn_{i}.png"), 600, 900, yaw + 20, body, height * 2.6, 50)
