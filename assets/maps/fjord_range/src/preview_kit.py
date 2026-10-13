"""Renders review shots of the fjord kit (game/assets/maps/fjord_range/kit.glb) in headless Blender (Eevee).

Run:  blender -b --factory-startup -P preview_kit.py -- [out_dir] [night]
Writes overview, deck, field, arena, side room, grenade yard and tunnel shots. Design frame: x east, y north, z up.
`night` lights it like the game's deep polar night (dim cool key, the kit's emissives); otherwise a neutral grey
light so the textures read.
"""
import math
import os
import sys

import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
KIT = os.path.join(ROOT, "game", "assets", "maps", "fjord_range", "kit.glb")
args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
OUT = args[0] if args else os.path.join(HERE, "..", "_work", "preview")
NIGHT = "night" in args

SHOTS = {
    "overview": ((150.0, -150.0, 140.0), (0.0, 120.0, 0.0)),
    "deck": ((1.75, -2.0, 1.6), (1.75, 120.0, 0.6)),
    "field_tunnel": ((0.0, 150.0, 6.0), (0.0, 400.0, 3.0)),
    "arena": ((53.0, -3.0, 3.1), (53.0, 40.0, 1.0)),
    "hq_front": ((40.0, -95.0, 8.0), (0.0, -40.0, 4.0)),
    "side_room": ((-69.0, -11.0, 1.6), (-69.0, 10.0, 1.4)),
    "grenade_yard": ((-29.0, -60.0, 5.0), (-60.0, -40.0, 0.0)),
    "course": ((100.0, -70.0, 25.0), (120.0, 0.0, 0.0)),
}


def look_at(cam, target):
    d = Vector(target) - cam.location
    cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=KIT)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE"
    sc.render.resolution_x, sc.render.resolution_y = 1280, 720
    sc.view_settings.view_transform = "AgX"
    world = bpy.data.worlds.new("w")
    sc.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes["Background"]
    if NIGHT:
        bg.inputs["Color"].default_value = (0.012, 0.02, 0.045, 1)
        bg.inputs["Strength"].default_value = 1.0
        sun = bpy.data.lights.new("planet", "SUN")
        sun.energy = 0.25
        sun.color = (0.6, 0.75, 1.0)
        sc.view_settings.exposure = 0.5
    else:
        bg.inputs["Color"].default_value = (0.4, 0.45, 0.55, 1)
        bg.inputs["Strength"].default_value = 0.6
        sun = bpy.data.lights.new("sun", "SUN")
        sun.energy = 3.0
    so = bpy.data.objects.new("sun", sun)
    sc.collection.objects.link(so)
    so.rotation_euler = (math.radians(55), 0, math.radians(200))
    cam_data = bpy.data.cameras.new("cam")
    cam_data.lens = 18
    cam_data.clip_end = 3000
    cam = bpy.data.objects.new("cam", cam_data)
    sc.collection.objects.link(cam)
    sc.camera = cam
    os.makedirs(OUT, exist_ok=True)
    for name, (pos, target) in SHOTS.items():
        # the import is Y-up converted back to Blender Z-up: design (x, y, z) is Blender (x, y, z)
        cam.location = pos
        look_at(cam, target)
        sc.render.filepath = os.path.join(OUT, f"{name}{'_night' if NIGHT else ''}.png")
        bpy.ops.render.render(write_still=True)
        print("FJORD PREVIEW", sc.render.filepath)


main()
