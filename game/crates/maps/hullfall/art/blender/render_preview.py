"""Look renders of the wreck as the map places it, on the map's own ground (Cycles on the CPU: flat paints under a
sun; not the game's renderer, which adds the cel bands, the ink, the fog and the smoke).

    WRECK_PREVIEW=<dir> cargo test -p vetf_map_hullfall_art export_wreck_preview -- --ignored
    python3 render_preview.py <dir> <out dir> [code]      (`code`: the code-built pieces instead, to compare)

`<dir>` has what the test wrote: `wreck_pieces.obj` (the Blender pieces, placed), `wreck_code_pieces.obj`,
`ground.obj`, `site.obj` and `wreck_frames.txt`.
"""
import bpy, math, os, sys
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else sys.argv[1:]
src, out = argv[0], argv[1]
which = "wreck_code_pieces" if len(argv) > 2 and argv[2] == "code" else "wreck_pieces"
tag = "code_" if which != "wreck_pieces" else ""

bpy.ops.wm.read_factory_settings(use_empty=True)
for name in (which, "ground", "site"):
    path = os.path.join(src, name + ".obj")
    if os.path.exists(path) and not (name == "site" and os.environ.get("NO_SITE")):
        bpy.ops.wm.obj_import(filepath=path, forward_axis="NEGATIVE_Z", up_axis="Y")
for ob in bpy.data.objects:
    if ob.type == "MESH":
        for p in ob.data.polygons:
            p.use_smooth = False
        for m in ob.data.materials:
            if m and m.node_tree:
                bsdf = next((n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
                if bsdf:
                    bsdf.inputs["Roughness"].default_value = 0.95
                    bsdf.inputs["Specular IOR Level"].default_value = 0.0

scene = bpy.context.scene
scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
scene.cycles.samples = 32
scene.cycles.max_bounces = 2
scene.cycles.use_denoising = True
scene.render.resolution_x, scene.render.resolution_y = 1600, 900
scene.view_settings.view_transform = "Standard"
world = bpy.data.worlds.new("w")
world.use_nodes = True
bg = world.node_tree.nodes["Background"]
bg.inputs[0].default_value = (0.62, 0.72, 0.86, 1.0)
bg.inputs[1].default_value = 1.0
scene.world = world
sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
sun.data.energy = 3.2
sun.data.angle = math.radians(1.5)
sun.rotation_euler = (math.radians(55), 0.0, math.radians(-40))
scene.collection.objects.link(sun)
cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
cam.data.clip_start, cam.data.clip_end = 0.5, 6000.0
scene.collection.objects.link(cam)
scene.camera = cam

frames = {}
for line in open(os.path.join(src, "wreck_frames.txt")):
    n, *v = line.split()
    v = [float(x) for x in v]
    frames[n] = (Vector(v[:3]), Vector(v[3:]))


def shot(name, eye, at, lens=35):
    if only and name not in only:
        return
    cam.data.lens = lens
    cam.location = eye
    cam.rotation_euler = (Vector(at) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
    scene.render.filepath = os.path.join(out, tag + name + ".png")
    bpy.ops.render.render(write_still=True)


only = os.environ.get("SHOTS", "").split(",") if os.environ.get("SHOTS") else None
os.makedirs(out, exist_ok=True)
up = Vector((0, 0, 1))
tail, bow = frames["tail"], frames["bow"]
mid = (tail[0] + bow[0]) * 0.5
line = (bow[0] - tail[0]).normalized()
side = line.cross(up)
shot("bird", mid + side * 420 + up * 330 - line * 60, mid + line * 20, 32)
for n, length in (("tail", 86.0), ("hold_aft", 92.0), ("hold_fore", 97.0), ("bow", 108.0)):
    o, u = frames[n]
    c = o + u * length * 0.5 + up * 8
    s = u.cross(up)
    shot(n + "_south", c + s * 95 + up * 38 + u * 50, c, 35)
    shot(n + "_north", c - s * 95 + up * 30 - u * 55, c, 35)
o, u = frames["hold_fore"]
shot("furrow_eye", o + u * 150 - u.cross(up) * 14 + up * 4, o + u * 95 + up * 10, 28)
o, u = frames["hold_aft"]
shot("ember_eye", o - u * 62 + u.cross(up) * 10 + up * 5, o + up * 12, 28)
o, u = frames["tank_burst"]
shot("ember_field", o - u * 55 + u.cross(up) * 40 + up * 28, o + u * 10, 32)
o, u = frames["neck"]
shot("neck", o + Vector((40, -45, 26)), o + up * 4, 35)
