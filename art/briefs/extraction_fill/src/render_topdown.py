"""Top-down orthographic renders of the extraction map, the base images for the fill plan's mark-ups.

    blender -b --factory-startup -P render_topdown.py -- --view whole|showhome [--samples N] [--ppm PX_PER_M]
                                                         [--no-v3] [--lod0]

Read-only with respect to the map: it imports the built static kit (game/assets/maps/extraction/kit/static.glb),
builds the terrain and trees the way `assets/maps/extraction/src/blender_build.py` does for its review renders (it
reuses that module's loaders), adds Showhome v3 (core + extension + their placed props) and renders a north-up
orthographic view. It writes one JPEG into ../renders/ and a JSON sidecar with the view's world rect, so the
mark-up script can map design metres to pixels. Nothing is saved back.
"""
import json
import math
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
SRC = os.path.join(ROOT, "assets", "maps", "extraction", "src")
OUT = os.path.join(HERE, "..", "renders")
sys.path.insert(0, SRC)
import blender_build as bb  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []

# name: world rect (x0, y0, x1, y1) in design metres, default pixels per metre
VIEWS = dict(
    whole=((-20.0, -20.0, 1320.0, 1120.0), 2.0),
    showhome=((190.0, 500.0, 630.0, 830.0), 5.0),
)


def arg(name, default):
    return ARGS[ARGS.index(name) + 1] if name in ARGS else default


def unmask_ground():
    """The v3 ground's COLOR_0 holds independent blend masks (ground_blend_contract.json), not albedo; the glTF
    importer multiplies it into the base colour (purple and red-green blotches). Feed white instead."""
    n = 0
    for m in bpy.data.materials:
        if not m.use_nodes or not m.name.startswith(("M_GND_", "M_EXT_", "M_V3_")):
            continue                      # the terrain's class tints and the trees' AO also use vertex colours
        nt = m.node_tree
        for link in list(nt.links):
            if link.from_node.type in ("VERTEX_COLOR", "ATTRIBUTE"):
                sock = link.to_socket
                nt.links.remove(link)
                try:
                    sock.default_value = (1.0, 1.0, 1.0, 1.0)
                except (TypeError, ValueError):
                    try:
                        sock.default_value = 1.0
                    except (TypeError, ValueError):
                        pass
                n += 1
    print("unmasked", n, "vertex-colour links", flush=True)


def main():
    view = arg("--view", "whole")
    rect, ppm = VIEWS[view]
    ppm = float(arg("--ppm", ppm))
    samples = int(arg("--samples", 24))
    x0, y0, x1, y1 = rect
    w, h = x1 - x0, y1 - y0
    res = (int(round(w * ppm)), int(round(h * ppm)))

    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=os.path.join(bb.GAME, "kit", "static.glb"))
    bb.terrain_object(1 if view != "whole" else 2)
    if "--no-v3" not in ARGS:
        bb.showhome_v3(True)
        unmask_ground()
    colls = bb.tree_collections()
    inst = bb.tree_instances(colls)
    cam = bb.setup_world(samples, res)
    sc = bpy.context.scene
    sc.cycles.device = "CPU"
    sc.render.threads_mode = "AUTO"
    sc.render.image_settings.quality = 92

    cam.data.type = "ORTHO"
    cam.data.ortho_scale = max(w, h)
    cam.data.sensor_fit = "AUTO"
    cam.location = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, 900.0)
    cam.rotation_euler = (0.0, 0.0, 0.0)          # looking down -Z, image up = +Y = north
    cam.data.clip_start = 1.0
    cam.data.clip_end = 2000.0
    import numpy as np
    bb.set_lod(inst, colls, np.array([(x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0]),
               near=(max(w, h) if "--lod0" in ARGS else 0.0))

    os.makedirs(OUT, exist_ok=True)
    path = os.path.abspath(os.path.join(OUT, f"topdown_{view}.jpg"))
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    json.dump(dict(view=view, rect=[x0, y0, x1, y1], ppm=ppm, size=list(res),
                   note="design metres, x east, y north; pixel (0,0) = top-left = (x0, y1)"),
              open(os.path.join(OUT, f"topdown_{view}.json"), "w"), indent=1)
    print("rendered", path, res, flush=True)


main()
