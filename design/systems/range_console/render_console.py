"""Look-dev render of the range console (range::console::console_parts, range_modes.ron `console`), on a firing bench
and on its stand. Blender, headless:  blender -b -P render_console.py -- <out_dir> <screen.png>"""
import math
import sys

import bpy
from mathutils import Matrix, Vector

argv = sys.argv[sys.argv.index("--") + 1:]
OUT, SCREEN = argv[0], argv[1]

# range_modes.ron console
W, H, TILT, B, D = 0.62, 0.38, 40.0, 0.035, 0.07
STAND_W, FOOT = 0.14, (0.46, 0.34, 0.05)
CREAM, FRAME, ACCENT = (0xE4, 0xDE, 0xD0), (0x26, 0x2A, 0x30), (0x45, 0xF2, 0xE4)


def lin(c):
    f = lambda v: (v / 255) / 12.92 if v / 255 <= 0.04045 else ((v / 255 + 0.055) / 1.055) ** 2.4
    return (f(c[0]), f(c[1]), f(c[2]), 1.0)


bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
scene.cycles.samples = 48
scene.render.resolution_x, scene.render.resolution_y = 1200, 800
scene.view_settings.view_transform = "AgX"


def mat(name, rgba, emit=0.0, rough=0.55, metal=0.0, image=None):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = rgba
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    if image:
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = bpy.data.images.load(image)
        nt.links.new(tex.outputs["Color"], bsdf.inputs["Emission Color"])
        nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
        bsdf.inputs["Emission Strength"].default_value = 1.5
    elif emit > 0:
        bsdf.inputs["Emission Color"].default_value = rgba
        bsdf.inputs["Emission Strength"].default_value = emit
    return m


M = {
    "frame": mat("frame", lin(FRAME), rough=0.5, metal=0.3),
    "cream": mat("cream", lin(CREAM), rough=0.6),
    "accent": mat("accent", lin(ACCENT), emit=6.0),
    "screen": mat("screen", (0, 0, 0, 1), image=SCREEN),
    "bench": mat("bench", lin((0x3A, 0x40, 0x48)), rough=0.7),
    "floor": mat("floor", lin((0x9A, 0x9C, 0x9E)), rough=0.8),
}


def box(name, size, matrix, m):
    bpy.ops.mesh.primitive_cube_add(size=1.0)
    o = bpy.context.object
    o.name = name
    o.matrix_world = matrix @ Matrix.Diagonal((size[0], size[1], size[2], 1.0))
    o.data.materials.append(M[m])
    return o


def quad(name, size, matrix, m):
    bpy.ops.mesh.primitive_plane_add(size=1.0)
    o = bpy.context.object
    o.name = name
    o.matrix_world = matrix @ Matrix.Diagonal((size[0], size[1], 1.0, 1.0))
    o.data.materials.append(M[m])
    return o


def console(centre, toward, floor_z, label):
    """Blender frame (z up): `toward` level, from the console to the mark."""
    t = math.radians(TILT)
    up_w = Vector((0, 0, 1))
    n = (toward * math.sin(t) + up_w * math.cos(t)).normalized()
    up = (up_w * math.sin(t) - toward * math.cos(t)).normalized()
    right = up.cross(n)
    rot = Matrix((right, up, n)).transposed().to_4x4()
    at = lambda p: Matrix.Translation(p) @ rot
    quad(label + "_screen", (W, H), at(centre + n * 0.004), "screen")
    box(label + "_housing", (W + 2 * B, H + 2 * B, D), at(centre - n * (D / 2)), "frame")
    box(label + "_hood", (W + 2 * B + 0.03, 0.026, D + 0.03), at(centre + up * (H / 2 + B + 0.011) - n * (D / 2 - 0.012)), "cream")
    box(label + "_back", (W + 2 * B - 0.04, H + 2 * B - 0.04, 0.02), at(centre - n * (D + 0.008)), "cream")
    box(label + "_strip", (W * 0.7, max(B * 0.35, 0.006), 0.004), at(centre - up * (H / 2 + B / 2) + n * 0.003), "accent")
    low = centre - up * (H / 2 + B) - n * D
    under = centre - n * (D / 2)
    under.z = 0.0
    face = math.atan2(toward.y, toward.x) - math.pi / 2
    yaw4 = Matrix.Rotation(face, 4, "Z")
    gap = max(low.z - floor_z, 0.0)
    if gap <= 0.35:
        box(label + "_plinth", (W * 0.6, 0.16, gap + 0.03), Matrix.Translation(under + Vector((0, 0, floor_z + (gap + 0.03) / 2))) @ yaw4, "frame")
    else:
        fw, fd, fh = FOOT
        box(label + "_foot", (fw, fd, fh), Matrix.Translation(under + Vector((0, 0, floor_z + fh / 2))) @ yaw4, "frame")
        col = gap - fh + 0.03
        box(label + "_column", (STAND_W, STAND_W, col), Matrix.Translation(under + Vector((0, 0, floor_z + fh + col / 2))) @ yaw4, "cream")


# The bay: the floor, a firing bench (2.4 x 0.8 x 0.95) and the console on it; beside it a booth console on its stand.
box("floor", (8, 6, 0.02), Matrix.Translation((0, 0, -0.01)), "floor")
box("bench", (2.4, 0.8, 0.95), Matrix.Translation((0, 0.4, 0.475)), "bench")
mark = Vector((0, -0.85, 0))
console(Vector((0, 0.0, 1.17)), Vector((0, -1, 0)), 0.95, "bench_console")
console(Vector((2.2, 0.0, 1.0)), Vector((0, -1, 0)), 0.0, "stand_console")

world = bpy.data.worlds.new("night")
scene.world = world
world.use_nodes = True
bg = world.node_tree.nodes["Background"]
bg.inputs["Color"].default_value = (0.004, 0.008, 0.016, 1)
bg.inputs["Strength"].default_value = 1.0
for name, loc, energy, color in [("key", (-2.5, -3.0, 3.5), 220, (1.0, 0.92, 0.82)), ("rim", (3, 3, 3), 120, (0.4, 0.9, 1.0))]:
    light = bpy.data.lights.new(name, "AREA")
    light.energy, light.color, light.size = energy, color, 2.0
    o = bpy.data.objects.new(name, light)
    scene.collection.objects.link(o)
    o.location = loc
    o.rotation_euler = (Vector((1.1, 0.4, 0.8)) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()

cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
scene.collection.objects.link(cam)
scene.camera = cam
for name, loc, look, lens in [
    ("console_three_quarter", (-1.6, -2.4, 1.9), (0.9, 0.1, 0.95), 32),
    ("console_shooter_view", (0.0, -0.9, 1.6), (0.0, 0.05, 1.12), 26),
]:
    cam.location = loc
    cam.rotation_euler = (Vector(look) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
    cam.data.lens = lens
    scene.render.filepath = f"{OUT}/{name}.png"
    bpy.ops.render.render(write_still=True)
    print("rendered", scene.render.filepath)
