"""Renders an OBJ written by HULLFALL's art tests (`preview.rs`: `write_obj`) with Blender's workbench: flat colours,
a shadow and an outline. A quick look at a shape before the capture server has it; not the game's renderer.

    blender -b --factory-startup -P render_obj.py -- <in.obj>[,<more.obj>] <ABS out dir> <shot> [<shot> ...]

A shot is `name:ex,ey,ez:lx,ly,lz[:fov_deg]` in the design frame (x east, y north, z up, metres), or
`name:ortho:cx,cy,cz:width[:top|side|front]` for a view with no perspective.
"""
import bpy, sys, math
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:]
objs, out, shots = argv[0].split(","), argv[1], argv[2:]

bpy.ops.wm.read_factory_settings(use_empty=True)
for o in objs:
    bpy.ops.wm.obj_import(filepath=o, forward_axis="NEGATIVE_Z", up_axis="Y")
for ob in bpy.data.objects:
    if ob.type == "MESH":
        for p in ob.data.polygons:
            p.use_smooth = True
        for m in ob.data.materials:
            if m:
                bsdf = next((n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None) if m.node_tree else None
                if bsdf:
                    m.diffuse_color = bsdf.inputs["Base Color"].default_value

scene = bpy.context.scene
try:
    scene.render.engine = "BLENDER_WORKBENCH"
except TypeError as e:
    print(e)
sh = scene.display.shading
sh.light = "STUDIO"
sh.color_type = "MATERIAL"
sh.show_shadows = True
sh.shadow_intensity = 0.35
sh.show_object_outline = True
sh.object_outline_color = (0.05, 0.05, 0.08)
sh.show_cavity = True
sh.cavity_type = "BOTH"
scene.display.light_direction = (0.35, 0.45, 0.82)
scene.render.resolution_x, scene.render.resolution_y = 1600, 900
scene.render.film_transparent = False
world = bpy.data.worlds.new("w")
scene.world = world
world.color = (0.45, 0.6, 0.8)
scene.view_settings.view_transform = "Standard"

cam_data = bpy.data.cameras.new("cam")
cam = bpy.data.objects.new("cam", cam_data)
scene.collection.objects.link(cam)
scene.camera = cam
cam_data.clip_start, cam_data.clip_end = 0.2, 5000.0

def look(eye, at):
    cam.location = eye
    d = (Vector(at) - Vector(eye)).normalized()
    cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()

for s in shots:
    f = s.split(":")
    name = f[0]
    if f[1] == "ortho":
        c = Vector([float(x) for x in f[2].split(",")])
        cam_data.type = "ORTHO"
        cam_data.ortho_scale = float(f[3])
        kind = f[4] if len(f) > 4 else "top"
        off = {"top": Vector((0, -0.001, 1)), "side": Vector((0, -1, 0)), "front": Vector((1, 0, 0)),
               "back": Vector((-1, 0, 0)), "north": Vector((0, 1, 0))}[kind]
        look(c + off * 2000.0, c)
    else:
        cam_data.type = "PERSP"
        eye = [float(x) for x in f[1].split(",")]
        at = [float(x) for x in f[2].split(",")]
        fov = float(f[3]) if len(f) > 3 else 60.0
        cam_data.sensor_fit = "HORIZONTAL"
        cam_data.angle = math.radians(fov)
        look(eye, at)
    scene.render.filepath = f"{out}/{name}.png"
    bpy.ops.render.render(write_still=True)
    print("wrote", scene.render.filepath)
