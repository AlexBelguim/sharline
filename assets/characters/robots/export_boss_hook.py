"""THE STEVEDORE's hook on its own (game/crates/val_etf/src/boss/view.rs): the hook block cut from his right hand with its
baked paint, hanging from its wire's end at the origin, for the hook he throws and, bigger, the yard crane's.

  blender -b -P assets/characters/robots/export_boss_hook.py

Run it again after exporting him (build_robot.py): it reads game/assets/characters/stevedore/stevedore.glb.
"""
import math
import os

import bpy
from mathutils import Matrix, Vector

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
D = os.path.join(ROOT, "game", "assets", "characters", "stevedore")
SIZE = 1024

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=os.path.join(D, "stevedore.glb"))
rig = next(o for o in bpy.data.objects if o.type == "ARMATURE")
if rig.animation_data:
    rig.animation_data_clear()
for pb in rig.pose.bones:
    pb.matrix_basis = Matrix()
body = max((o for o in bpy.data.objects if o.type == "MESH" and "LOD0" in o.name), key=lambda o: len(o.data.vertices))
bone = rig.data.bones["hand_r"]
head = rig.matrix_world @ bone.head_local
group = body.vertex_groups["hand_r"].index
keep = {v.index for v in body.data.vertices if any(g.group == group and g.weight > 0.5 for g in v.groups)}
print("hook vertices", len(keep))
import bmesh  # noqa: E402

bm = bmesh.new()
bm.from_mesh(body.data)
bm.verts.ensure_lookup_table()
bmesh.ops.delete(bm, geom=[v for v in bm.verts if v.index not in keep], context="VERTS")
me = body.data.copy()
bm.to_mesh(me)
bm.free()
ob = bpy.data.objects.new("BossHook", me)
bpy.context.scene.collection.objects.link(ob)
me.transform(body.matrix_world)
cs = [v.co for v in me.vertices]
mid = sum(cs, Vector()) / len(cs)
along = (mid - head).normalized()
me.transform(Matrix.Translation(-head))
me.transform(along.rotation_difference(Vector((0, 0, -1))).to_matrix().to_4x4())
lo = Vector([min(v.co[i] for v in me.vertices) for i in range(3)])
hi = Vector([max(v.co[i] for v in me.vertices) for i in range(3)])
me.transform(Matrix.Translation((-(lo.x + hi.x) / 2, -(lo.y + hi.y) / 2, -hi.z)))
print("hook size", [round(x, 3) for x in hi - lo])
for im in bpy.data.images:
    if im.size[0] > SIZE:
        im.scale(SIZE, SIZE)
for o in list(bpy.data.objects):
    o.select_set(o is ob)
bpy.context.view_layer.objects.active = ob
ob.vertex_groups.clear()
out = os.path.join(D, "hook.glb")
bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", use_selection=True, export_animations=False,
                          export_image_format="AUTO", export_yup=True)
print("wrote", out, os.path.getsize(out) // 1024, "KB")

# A look at it.
import sys  # noqa: E402

if "--look" in sys.argv:
    for o in list(bpy.data.objects):
        if o is not ob:
            bpy.data.objects.remove(o)
    sc = bpy.context.scene
    w = bpy.data.worlds.new("w")
    w.use_nodes = True
    next(n for n in w.node_tree.nodes if n.type == "BACKGROUND").inputs[0].default_value = (0.55, 0.6, 0.68, 1)
    sc.world = w
    sun = bpy.data.objects.new("s", bpy.data.lights.new("s", "SUN"))
    sun.data.energy = 3
    sun.rotation_euler = (0.7, 0.3, 0.5)
    sc.collection.objects.link(sun)
    cam = bpy.data.objects.new("c", bpy.data.cameras.new("c"))
    sc.collection.objects.link(cam)
    at = Vector((0, 0, -(hi - lo).z / 2))
    cam.location = at + Vector((0.55, -0.75, 0.15))
    cam.rotation_euler = (at - cam.location).to_track_quat("-Z", "Y").to_euler()
    sc.camera = cam
    sc.render.engine = "CYCLES"
    sc.cycles.samples = 32
    sc.cycles.device = "CPU"
    sc.render.resolution_x = sc.render.resolution_y = 600
    sc.render.filepath = sys.argv[-1]
    bpy.ops.render.render(write_still=True)
