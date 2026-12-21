"""Blender -b uplink.blend -P review_spindle.py [-- --test].

Render the packed production asset on a turntable. Do not save the studio
or any changes to the object transform back into the playable asset.
"""
import sys
from pathlib import Path
from math import cos, sin, tau
import bpy
from mathutils import Vector, Matrix

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import blender_common as bc

out = ROOT / 'game/target/lisle-turn'
out.mkdir(parents=True, exist_ok=True)
sc = bpy.context.scene
model = bpy.data.objects['Spindle']
bc.setup_studio(bg=(.17, .24, .33), strength=.76)
bc.setup_cycles_gpu(sc, 7)
sc.cycles.max_bounces = 5
sc.cycles.transparent_max_bounces = 10
sc.render.use_persistent_data = True
sc.render.resolution_x = sc.render.resolution_y = 840
sc.render.resolution_percentage = 100
sc.render.image_settings.file_format = 'PNG'
sc.render.image_settings.color_mode = 'RGB'
sc.render.image_settings.color_depth = '8'
sc.render.image_settings.compression = 12

# A continuous sweep avoids a horizon line through the glass.
section = [(-12, 0), (1.5, 0)]
section.extend((1.5 + 2*sin(i*tau/72), 2 - 2*cos(i*tau/72)) for i in range(1, 19))
section.append((3.5, 12))
back = bc.material('Review sweep', (.045, .066, .10), .78)
me = bpy.data.meshes.new('Sweep')
me.from_pydata([(x, y, z) for x, z in section for y in (-10, 10)], [],
               [(i, i+2, i+3, i+1) for i in range(0, 2*len(section)-2, 2)])
for f in me.polygons:
    f.use_smooth = True
me.materials.append(back)
sc.collection.objects.link(bpy.data.objects.new('Backdrop', me))
for name, pos, energy, size, tint in [
    ('Key', (-3, -3.1, 5), 465, 2.6, (1., .90, .77)),
    ('Fill', (-2.2, 3.8, 2.7), 176, 3.1, (.75, .88, 1.)),
    ('Rim', (1.6, 2.9, 4.2), 528, 2.2, (.64, .85, 1.)),
    ('RimL', (1.6, -2.7, 2.0), 146, 1.5, (1., .77, .56)),
]:
    obj = bpy.data.objects['L_' + name]
    obj.location = pos
    obj.rotation_euler = (Vector((0, 0, 1.6)) - obj.location).to_track_quat('-Z', 'Y').to_euler()
    obj.data.energy, obj.data.size, obj.data.color = energy, size, tint

cam = bpy.data.objects.new('Orbit', bpy.data.cameras.new('Orbit'))
sc.collection.objects.link(cam)
sc.camera = cam
cam.data.lens = 79
cam.location = (-9.55, 0, 2.85)
cam.rotation_euler = (Vector((0, 0, 1.56)) - cam.location).to_track_quat('-Z', 'Y').to_euler()
pose = Matrix.Translation((0, -.874, 0)) @ model.matrix_world
sc.frame_start = 0
sc.frame_end = 143
sc.frame_step = 36 if '--test' in sys.argv else 1
sc.render.fps = 24
for i in range(144):
    t = i*tau/144
    model.matrix_world = Matrix.Rotation(t-.14*sin(2*t), 4, 'Z') @ pose
    model.keyframe_insert(data_path='rotation_euler', frame=i)
    model.keyframe_insert(data_path='location', frame=i)
sc.render.filepath = str(out / '###.png')
bpy.ops.render.render(animation=True)
