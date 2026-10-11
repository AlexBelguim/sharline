"""Silhouette lineup: every gun (Mako, Warden and the round-5 guns) as a solid black shape on white, seen from its
left (+X), orthographic. Two renders per gun: at one common scale (true relative size) and fitted to the frame
(shape only). Built from the exported .glb files with the default parts.

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P silhouettes.py -- --tag=before
Writes renders/silhouette/<tag>_<gun>_{scale,fit}.png and renders/sheets/silhouettes_<tag>.png.
"""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import render_round5 as RT  # noqa: E402
import r5lib as R  # noqa: E402
import r5render as RR  # noqa: E402
from r5lib import bc, bpy, Vector  # noqa: E402

TAG = R.FLAG.get("--tag", "before")
OUT = os.path.join(HERE, "renders", "silhouette")
LINEUP = [("mako", ["mako_mag_30", "mako_stock_standard"]),
          ("warden", ["warden_mag_5", "warden_stock_standard"]),
          ("heron", ["heron_mag_10", "heron_stock_std"]),
          ("bison", ["bison_tube_6", "stock_tube_t2"]),
          ("hornet", ["hornet_mag_30", "stock_tube_t1"]),
          ("mastiff", ["mastiff_mag_7"]),
          ("wren", ["wren_mag_20"])]
SCALE_W = 1.55          # metres across the frame for the common-scale renders
RES = (1600, 520)


def setup():
    bc.reset_scene()
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"
    sc.cycles.samples = 4
    sc.cycles.use_denoising = False
    sc.view_settings.view_transform = "Standard"
    w = bpy.data.worlds.new("_White")
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs[0].default_value = (1, 1, 1, 1)
    bg.inputs[1].default_value = 1.0
    sc.world = w
    m = bpy.data.materials.new("_Black")
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    em = nt.nodes.new("ShaderNodeEmission")
    em.inputs[0].default_value = (0, 0, 0, 1)
    nt.links.new(em.outputs[0], out.inputs[0])
    bpy.context.view_layer.material_override = m
    sc.render.resolution_x, sc.render.resolution_y = RES
    sc.render.film_transparent = False


def shoot(objs, path, scale):
    sc = bpy.context.scene
    RR.show_only(objs)
    cam, cd = RR._cam()
    mn, mx = RR.bounds(objs)
    c = (mn + mx) / 2
    cd.type = "ORTHO"
    if scale:
        cd.ortho_scale = SCALE_W
    else:
        aspect = RES[0] / RES[1]
        cd.ortho_scale = max((mx.y - mn.y) * 1.08, (mx.z - mn.z) * aspect * 1.12)
    cam.location = (c.x + 3.0, c.y, c.z)
    cam.rotation_euler = (Vector((-1, 0, 0))).to_track_quat("-Z", "Y").to_euler()
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    return path


def main():
    setup()
    os.makedirs(OUT, exist_ok=True)
    cells = []
    for gun, parts in LINEUP:
        RT.clear()
        b = RT.Build(gun, parts)
        objs = b.meshes()
        mn, mx = RR.bounds(objs)
        print("SIL", gun, "length", round(mx.y - mn.y, 3), "height", round(mx.z - mn.z, 3), flush=True)
        cells.append(f"{gun} (true scale)=" + shoot(objs, os.path.join(OUT, f"{TAG}_{gun}_scale.png"), True))
        cells.append(f"{gun} (fit)=" + shoot(objs, os.path.join(OUT, f"{TAG}_{gun}_fit.png"), False))
    subprocess.run(["python", os.path.join(HERE, "grid.py"), os.path.join(HERE, "renders", "sheets",
                                                                         f"silhouettes_{TAG}.png"), "2", "900"]
                   + cells + ["--title", f"Silhouettes ({TAG}): left = one common scale (1.55 m across), right = "
                              "fitted to the frame"], check=True)


main()
