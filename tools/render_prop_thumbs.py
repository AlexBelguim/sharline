"""Render a small picture of every prop in the game's catalog, for the builder's browser and hotbar.

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P tools/render_prop_thumbs.py -- [game_dir] [--only id,id] [--size 192]

Reads game/assets/props/catalog.json and writes game/assets/props/_thumbs/<id>.png (a local cache, git-ignored):
each prop from the front three-quarter view, slightly above, on a transparent background, lit softly. The builder
shows the prop's name when a picture is missing, so run this again after new props arrive.
"""
import json
import math
import os
import sys

import bpy
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
GAME = next((a for a in argv if not a.startswith("--") and os.path.isdir(a)), r"F:/git/val etf/game")
ONLY = None
SIZE = 192
for i, a in enumerate(argv):
    if a == "--only" and i + 1 < len(argv):
        ONLY = set(argv[i + 1].split(","))
    if a == "--size" and i + 1 < len(argv):
        SIZE = int(argv[i + 1])

ASSETS = os.path.join(GAME, "assets")
OUT = os.path.join(ASSETS, "props", "_thumbs")
os.makedirs(OUT, exist_ok=True)
catalog = json.load(open(os.path.join(ASSETS, "props", "catalog.json"), encoding="utf-8"))


def setup_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    try:
        sc.render.engine = "BLENDER_EEVEE_NEXT"
    except TypeError:
        sc.render.engine = "BLENDER_EEVEE"
    sc.render.resolution_x = SIZE
    sc.render.resolution_y = SIZE
    sc.render.film_transparent = True
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    try:
        sc.view_settings.view_transform = "Standard"
    except TypeError:
        pass
    world = bpy.data.worlds.new("thumb")
    sc.world = world
    world.use_nodes = True
    bg = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs[0].default_value = (0.55, 0.57, 0.6, 1.0)
    bg.inputs[1].default_value = 0.9
    key = bpy.data.objects.new("key", bpy.data.lights.new("key", "SUN"))
    key.data.energy = 3.2
    key.rotation_euler = (math.radians(50), 0, math.radians(-35))
    sc.collection.objects.link(key)
    rim = bpy.data.objects.new("rim", bpy.data.lights.new("rim", "SUN"))
    rim.data.energy = 1.2
    rim.rotation_euler = (math.radians(60), 0, math.radians(150))
    sc.collection.objects.link(rim)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.lens = 50
    sc.collection.objects.link(cam)
    sc.camera = cam
    return sc, cam


def frame(cam, objs):
    pts = [o.matrix_world @ Vector(c) for o in objs if o.type == "MESH" for c in o.bound_box]
    if not pts:
        return False
    lo = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    hi = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    centre = (lo + hi) / 2
    radius = max((hi - lo).length / 2, 0.05)
    # Front is -Y: look from the front-right, a little above (a three-quarter view).
    direction = Vector((0.62, -0.78, 0.42)).normalized()
    fov = cam.data.angle
    dist = radius / math.sin(fov / 2) * 1.02
    cam.location = centre + direction * dist
    cam.rotation_euler = (centre - cam.location).to_track_quat("-Z", "Y").to_euler()
    cam.data.clip_start = dist / 100
    cam.data.clip_end = dist * 10
    return True


done, skipped = 0, []
for p in catalog["props"]:
    pid = p["id"]
    if ONLY and pid not in ONLY:
        continue
    glb = os.path.join(ASSETS, p.get("lod1") or p["glb"])
    if not os.path.exists(glb):
        glb = os.path.join(ASSETS, p["glb"])
    if not os.path.exists(glb):
        skipped.append(pid)
        continue
    sc, cam = setup_scene()
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=glb)
    new = [o for o in bpy.data.objects if o not in before]
    # Collision and helper nodes stay out of the picture.
    for o in new:
        if o.name.upper().startswith(("COL_", "FOL_", "SOCKET", "LOOT_SLOT")) or "_SOCKET_" in o.name.upper():
            o.hide_render = True
    if not frame(cam, [o for o in new if not o.hide_render]):
        skipped.append(pid)
        continue
    sc.render.filepath = os.path.join(OUT, pid + ".png")
    bpy.ops.render.render(write_still=True)
    done += 1
    print(f"thumb {pid}", flush=True)

print(f"rendered {done} thumbnails into {OUT}; skipped {len(skipped)}: {skipped}", flush=True)
