"""A before/after render of tree kit variants: the chosen variants' LOD0 (bark + leaves) from a kit GLB, side by side
with a 1.8 m figure, on the meadow, from one fixed eye-level camera, so two kits (an old copy and the new build)
compare like for like.

    blender -b --factory-startup -P tree_compare_render.py -- --kit <glb> --out <jpg> [--vibrant] [variant ...]

Variants default to birch_a and birch_b. `--vibrant` uses the vibrant leaf sheet, bark and meadow (with the vibrant
kit). The textures are the current ones (build_tree_kit.py's paths).
"""
import math
import os
import sys

import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from build_tree_kit import (ARGS, ATLAS, MB, MEADOW, TREE_LEAVES, figure, rgba, setup_render,  # noqa: E402
                            textured_material)


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit = ARGS[ARGS.index("--kit") + 1]
    out = ARGS[ARGS.index("--out") + 1]
    skip = {kit, out}
    ids = [a for a in ARGS if not a.startswith("--") and a not in skip] or ["birch_a", "birch_b"]
    cam = setup_render((1600, 1000))
    bpy.ops.import_scene.gltf(filepath=kit)
    bark = textured_material("M_CMP_Bark", ATLAS)
    leaves = textured_material("M_CMP_Leaves", TREE_LEAVES)
    keep = {f"{i}{s}" for i in ids for s in ("_LOD0", "_LEAVES")}
    for ob in list(bpy.context.scene.objects):
        if ob.type != "MESH":
            continue
        if ob.name not in keep:
            bpy.data.objects.remove(ob)
            continue
        ob.data.materials.clear()
        ob.data.materials.append(leaves if ob.name.endswith("_LEAVES") else bark)
        ca = ob.data.color_attributes
        if "Col" not in ca and len(ca):
            ca[0].name = "Col"                  # the glTF importer names COLOR_0 "Color"
    # side by side, 7 m apart along x, the figure between them
    xs = [(k - (len(ids) - 1) / 2) * 7.0 for k in range(len(ids))]
    for x, vid in zip(xs, ids):
        for s in ("_LOD0", "_LEAVES"):
            ob = bpy.data.objects.get(vid + s)
            if ob is not None:
                ob.location = (x, 0.0, 0.0)
                ob.hide_render = False
    figure((xs[0] + 3.5 if len(xs) > 1 else 2.5, -1.0, 0.0))
    g = MB()
    S = 120.0
    g.face([Vector((-S, -S, 0)), Vector((S, -S, 0)), Vector((S, S, 0)), Vector((-S, S, 0))],
           [(-S / 4, -S / 4), (S / 4, -S / 4), (S / 4, S / 4), (-S / 4, S / 4)], [rgba((1, 1, 1))] * 4,
           [Vector((0, 0, 1))] * 4)
    g.to_object("CMP_ground", textured_material("M_CMP_Meadow", MEADOW, (0.9, 0.9, 0.9), clip=False))
    sc = bpy.context.scene
    sc.render.film_transparent = False
    sun = bpy.data.lights["Sun"]
    sun.energy = 3.2
    bpy.data.objects["Sun"].rotation_euler = (math.radians(42), 0, math.radians(-38))
    bg = next(n for n in sc.world.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs["Color"].default_value = (0.62, 0.76, 1.0, 1.0)
    bg.inputs["Strength"].default_value = 0.9
    sc.cycles.use_denoising = True
    sc.cycles.samples = 48
    sc.render.image_settings.file_format = "JPEG"
    sc.render.image_settings.color_mode = "RGB"
    sc.render.image_settings.quality = 90
    cam.data.type = "PERSP"
    cam.data.lens_unit = "FOV"
    cam.data.angle = math.radians(78.0)
    cam.data.clip_end = 400
    cam.location = (0.0, -22.0, 1.65)                    # a player's eye, 22 m out
    cam.rotation_euler = (math.radians(106), 0, 0)       # looking up a little: the feet to the crown tops
    sc.render.filepath = out
    bpy.ops.render.render(write_still=True)
    print("compare", out, flush=True)


if __name__ == "__main__":
    main()
