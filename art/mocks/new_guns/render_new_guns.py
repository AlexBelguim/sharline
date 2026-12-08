"""Ink-and-cel preview renders of the new guns (LF-3 Lanternfish, WR-8 Walrus) from their exported GLBs.

Run (CPU only, through the host agent):
  node F:/git/host-agent/tools/with-slot.mjs --cpu --label "new guns render" -- \
      "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P art/mocks/new_guns/render_new_guns.py -- [--samples=16]
It imports each gun's base GLB with its default parts on their sockets (Lanternfish: cell_std + stock_std; Walrus:
tube_5 + stock_std), swaps every material for a flat cel shader (the export's base colour in three light bands, an
emission shader so the colours stay flat) and draws black ink lines with Freestyle (silhouette, borders, creases),
on the CPU (Cycles). Writes per-gun views here (<gun>_right.png, <gun>_three_quarter.png, <gun>_left.png); the
labelled sheet new_guns_preview.png is made by make_sheet.py (system Python + PIL).
"""
import math
import os
import sys

import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
PROJECT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
WEAP = os.path.join(PROJECT, "assets", "weapons")
ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
FLAG = {a.split("=")[0]: (a.split("=")[1] if "=" in a else True) for a in ARGS}
SAMPLES = int(FLAG.get("--samples", 16))
LIGHT = Vector((0.45, -0.35, 0.82)).normalized()      # key light direction (towards the light), world space

ALT = {"lanternfish": [("LANTERN_cell_hc.glb", "Mag"), ("LANTERN_stock_std.glb", "Stock")],
       "walrus": [("WALRUS_tube_7.glb", "Mag"), ("WALRUS_stock_std.glb", "Stock")]}
GUNS = {
    "lanternfish": ("lf3_lanternfish", "LANTERN", "lanternfish_base.glb", [("LANTERN_cell_std.glb", "Mag"),
                                                                           ("LANTERN_stock_std.glb", "Stock")]),
    "walrus": ("wr8_walrus", "WALRUS", "walrus_base.glb", [("WALRUS_tube_5.glb", "Mag"),
                                                          ("WALRUS_stock_std.glb", "Stock")]),
}


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def import_glb(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path)
    return [o for o in bpy.data.objects if o not in before]


def base_colour(mat):
    if not mat or not mat.use_nodes:
        return (0.5, 0.5, 0.5)
    p = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
    if not p:
        return (0.5, 0.5, 0.5)
    return tuple(p.inputs["Base Color"].default_value[:3])


def cel(mat):
    """Flat colour in three light bands (lit / half / shade) from the world normal against LIGHT; an emission shader
    so nothing else (speculars, GI) muddies the flat look."""
    col = base_colour(mat)
    glow = mat.name.endswith("_glow")
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    em = nt.nodes.new("ShaderNodeEmission")
    nt.links.new(em.outputs[0], out.inputs["Surface"])
    geo = nt.nodes.new("ShaderNodeNewGeometry")
    dot = nt.nodes.new("ShaderNodeVectorMath")
    dot.operation = "DOT_PRODUCT"
    dot.inputs[1].default_value = LIGHT
    nt.links.new(geo.outputs["Normal"], dot.inputs[0])
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    cr = ramp.color_ramp
    cr.interpolation = "CONSTANT"
    cr.elements[0].position = 0.0
    if glow:   # lit teal: the facets in two bright bands (the game drives the emissive at runtime)
        shade, half, lit = (0.78, 0.84, 0.86, 1), (0.92, 0.95, 0.96, 1), (1.12, 1.12, 1.12, 1)
    else:
        shade, half, lit = (0.52, 0.55, 0.66, 1), (0.80, 0.80, 0.84, 1), (1.0, 1.0, 1.0, 1)
    cr.elements[0].color = shade                       # shade, a little cool
    cr.elements[1].position = 0.40
    cr.elements[1].color = half
    e = cr.elements.new(0.72)
    e.color = lit
    mr = nt.nodes.new("ShaderNodeMapRange")
    mr.inputs["From Min"].default_value = -1.0
    mr.inputs["From Max"].default_value = 1.0
    nt.links.new(dot.outputs["Value"], mr.inputs["Value"])
    nt.links.new(mr.outputs["Result"], ramp.inputs["Fac"])
    mul = nt.nodes.new("ShaderNodeMix")
    mul.data_type = "RGBA"
    mul.blend_type = "MULTIPLY"
    mul.inputs["Factor"].default_value = 1.0
    mul.inputs[6].default_value = (*col, 1)
    nt.links.new(ramp.outputs["Color"], mul.inputs[7])
    # a gentle lift so the darkest charcoal still reads as a colour, not as the ink
    add = nt.nodes.new("ShaderNodeMix")
    add.data_type = "RGBA"
    add.blend_type = "ADD"
    add.inputs["Factor"].default_value = 1.0
    nt.links.new(mul.outputs[2], add.inputs[6])
    add.inputs[7].default_value = (0.018, 0.019, 0.024, 1)
    nt.links.new(add.outputs[2], em.inputs["Color"])
    em.inputs["Strength"].default_value = 1.0


def setup_scene():
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"
    sc.cycles.samples = SAMPLES
    sc.cycles.use_denoising = False
    sc.cycles.max_bounces = 0
    sc.view_settings.view_transform = "Standard"
    sc.view_settings.look = "None"
    w = bpy.data.worlds.new("_W")
    sc.world = w
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs[0].default_value = (0.80, 0.82, 0.86, 1)
    bg.inputs[1].default_value = 1.0
    sc.render.film_transparent = False
    sc.render.image_settings.file_format = "PNG"
    sc.render.resolution_percentage = 100
    # ink: Freestyle lines (silhouette, outer border, creases, material borders)
    sc.render.use_freestyle = True
    sc.render.line_thickness_mode = "ABSOLUTE"
    sc.render.line_thickness = 1.6
    vl = sc.view_layers[0]
    vl.use_freestyle = True
    fs = vl.freestyle_settings
    fs.crease_angle = math.radians(128)
    ls = fs.linesets[0] if fs.linesets else fs.linesets.new("ink")
    ls.select_by_visibility = True
    ls.visibility = "VISIBLE"
    ls.select_by_edge_types = True
    ls.select_silhouette = True
    ls.select_border = True
    ls.select_crease = True
    ls.select_material_boundary = True
    ls.select_external_contour = True
    lst = ls.linestyle or bpy.data.linestyles.new("ink")
    ls.linestyle = lst
    lst.color = (0.0, 0.0, 0.0)
    lst.thickness = 1.6
    lst.caps = "ROUND"


def place_gun(key, alt=False):
    folder, prefix, base, parts = GUNS[key]
    if alt:
        parts = ALT[key]
    d = os.path.join(WEAP, folder)
    objs = import_glb(os.path.join(d, base))
    socks = {o.name.split(".")[0]: o for o in objs if "_SOCKET_" in o.name}
    root = next(o for o in objs if o.name.split(".")[0] == f"{prefix}_Root")
    for fn, sock in parts:
        po = import_glb(os.path.join(d, fn))
        bpy.context.view_layer.update()
        top = [o for o in po if o.parent is None]
        s = socks[f"{prefix}_SOCKET_{sock}"]
        for t in top:
            t.matrix_world = s.matrix_world @ t.matrix_world
        objs += po
    bpy.context.view_layer.update()
    return objs, root


def bounds(objs):
    mn = Vector((1e9, 1e9, 1e9))
    mx = Vector((-1e9, -1e9, -1e9))
    for o in objs:
        if o.type != "MESH" or o.hide_render:
            continue
        for c in o.bound_box:
            w = o.matrix_world @ Vector(c)
            mn = Vector(map(min, mn, w))
            mx = Vector(map(max, mx, w))
    return mn, mx


def shoot(objs, path, direction, res, margin=1.05, lens=120):
    sc = bpy.context.scene
    keep = {o.name for o in objs}
    for o in bpy.data.objects:
        if o.type == "MESH":
            o.hide_render = o.name not in keep
    cd = bpy.data.cameras.get("_C") or bpy.data.cameras.new("_C")
    cam = bpy.data.objects.get("_C") or bpy.data.objects.new("_C", cd)
    if cam.name not in sc.collection.objects:
        sc.collection.objects.link(cam)
    sc.camera = cam
    cd.lens = lens
    cd.clip_start = 0.01
    cd.clip_end = 100
    sc.render.resolution_x, sc.render.resolution_y = res
    mn, mx = bounds(objs)
    centre = (mn + mx) / 2
    d = Vector(direction).normalized()
    cam.rotation_euler = (-d).to_track_quat("-Z", "Y").to_euler()
    cam.location = centre
    bpy.context.view_layer.update()
    rot = cam.matrix_world.to_3x3()
    right, up = rot.col[0], rot.col[1]
    # fit on the projected vertices (orthographic estimate), centred on their extents
    us, vs = [], []
    for o in objs:
        if o.type != "MESH":
            continue
        mw = o.matrix_world
        for v in o.data.vertices:
            w = mw @ v.co - centre
            us.append(w.dot(right))
            vs.append(w.dot(up))
    centre = centre + right * (min(us) + max(us)) / 2 + up * (min(vs) + max(vs)) / 2
    hx, hy = (max(us) - min(us)) / 2, (max(vs) - min(vs)) / 2
    aspect = res[0] / res[1]
    fov_x = 2 * math.atan(cd.sensor_width / (2 * lens))
    fov_y = 2 * math.atan(math.tan(fov_x / 2) / aspect)
    depth = (mx - mn).length / 2
    dist = max(hx * margin / math.tan(fov_x / 2), hy * margin / math.tan(fov_y / 2)) + depth * 0.5
    cam.location = centre + d * dist
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    print("rendered", path, flush=True)


def main():
    reset()
    setup_scene()
    guns = {}
    for key in [k for k in GUNS if os.path.exists(os.path.join(WEAP, GUNS[k][0], GUNS[k][2]))]:
        objs, root = place_gun(key)
        guns[key] = [o for o in objs if o.type == "MESH"]
    for m in bpy.data.materials:
        if m.use_nodes:
            cel(m)
    views = {"right": ((1, 0, 0.02), (1600, 640)), "left": ((-1, 0, 0.02), (1600, 640)),
             "three_quarter": ((0.80, -0.95, 0.42), (1400, 800))}
    only = FLAG.get("--views")
    for key, objs in guns.items():
        for v, (d, res) in views.items():
            if only and v not in only.split(","):
                continue
            shoot(objs, os.path.join(HERE, f"{key}_{v}.png"), d, res)
    if not only or "alt" in only:
        for key in guns:
            objs, _ = place_gun(key, alt=True)
            for m in bpy.data.materials:
                if m.use_nodes and not any(n.type == "EMISSION" for n in m.node_tree.nodes):
                    cel(m)
            shoot([o for o in objs if o.type == "MESH"], os.path.join(HERE, f"{key}_alt_right.png"),
                  views["right"][0], views["right"][1])


main()
