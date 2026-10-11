"""Rain's arms for the first-person view: `game/assets/characters/rain/rain_arms.glb`.

    blender -b --factory-startup -P assets/characters/rain/build_rain_arms.py

Reads `rain.blend` (build_rain_anims.py) and keeps only the faces of her close-up mesh that her arm bones move (upper
arms, forearms, hands and fingers: skin, as her top is sleeveless), on the same skeleton with the hand sockets. No
clips (the game poses the arms with IK onto the gun) and no textures: the game gives the arms the material of
`rain.glb`, so the atlas is loaded once.
"""
import sys
from pathlib import Path

import bmesh
import bpy

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rain_common as rc  # noqa: E402

ARM = ("upperarm", "lowerarm", "hand_", "index_", "middle_", "ring_", "pinky_", "thumb_")
MIN_WEIGHT = 0.6  # a face stays when every corner is at least this much on arm bones

bpy.ops.wm.open_mainfile(filepath=str(rc.HERE / "rain.blend"))
rig = bpy.data.objects["RAIN_Rig"]
lod0 = bpy.data.objects["RAIN_LOD0"]
if rig.animation_data:
    rig.animation_data.action = None
    for t in rig.animation_data.nla_tracks:
        t.mute = True
for pb in rig.pose.bones:
    pb.rotation_quaternion = (1, 0, 0, 0)
    pb.location = (0, 0, 0)

arms = lod0.copy()
arms.data = lod0.data.copy()
arms.name = arms.data.name = "RAIN_Arms"
lod0.users_collection[0].objects.link(arms)
names = [g.name for g in arms.vertex_groups]
keep_v = []
for v in arms.data.vertices:
    keep_v.append(sum(g.weight for g in v.groups if names[g.group].startswith(ARM)) >= MIN_WEIGHT)
bm = bmesh.new()
bm.from_mesh(arms.data)
bm.verts.ensure_lookup_table()
bmesh.ops.delete(bm, geom=[f for f in bm.faces if not all(keep_v[v.index] for v in f.verts)], context="FACES")
bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
bm.to_mesh(arms.data)
bm.free()
tris = sum(len(p.vertices) - 2 for p in arms.data.polygons)
print(f"[arms] {tris} triangles", flush=True)

export = [rig, arms, bpy.data.objects["RAIN_SOCKET_HandR"], bpy.data.objects["RAIN_SOCKET_HandL"]]
for o in bpy.context.view_layer.objects:
    o.hide_set(False)
    o.select_set(o in export)
bpy.context.view_layer.objects.active = rig
out = rc.GAME_GLB.with_name("rain_arms.glb")
props = {p.identifier for p in bpy.ops.export_scene.gltf.get_rna_type().properties}
want = dict(
    filepath=str(out), export_format="GLB", use_selection=True, export_yup=True, export_apply=False,
    export_texcoords=True, export_normals=True, export_tangents=True, export_materials="PLACEHOLDER",
    export_skins=True, export_all_influences=False, export_def_bones=False, export_animations=False,
    export_morph=False, export_extras=False, export_cameras=False, export_lights=False,
)
bpy.ops.export_scene.gltf(**{k: v for k, v in want.items() if k in props})
print(f"[arms] exported {out} {out.stat().st_size / 1e6:.2f} MB", flush=True)
# The review renders (render_fp_hands.py) pose this copy.
for o in [o for o in bpy.data.objects if o not in export]:
    bpy.data.objects.remove(o, do_unlink=True)
rc.WORK.mkdir(parents=True, exist_ok=True)
bpy.ops.file.pack_all()
bpy.ops.wm.save_as_mainfile(filepath=str(rc.WORK / "rain_arms.blend"), compress=True)
