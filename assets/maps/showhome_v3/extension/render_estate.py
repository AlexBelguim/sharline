"""Review renders of the estate (V2) in the extraction map, as the game loads it there (review only).

    blender -b --factory-startup -P assets/maps/showhome_v3/extension/render_estate.py -- --out <dir> [--samples 24]
                                                                                       [--views top,row,...]

Reuses the extraction builder's review loaders (assets/maps/extraction/src/blender_build.py, read only): its static
kit, terrain and trees, and Showhome v3 (core + extension + placed props) from game/assets. Both far-field grounds
are dropped, as the game drops them there (EXT_FarField_*, SH3_FarField_soil). Writes one JPEG per view.
"""
import math
import os
import sys
from pathlib import Path

import bpy
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(ROOT / 'assets' / 'maps' / 'extraction' / 'src'))
import blender_build as bb  # noqa: E402

ARGS = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
# name: ('ortho', rect, px per m) or ('persp', eye, target, lens)
VIEWS = {
    'top': ('ortho', (282.0, 548.0, 470.0, 690.0), 6.0),
    'row': ('persp', (352.0, 566.5, 1.7), (372.0, 596.0, 3.0), 24),
    'aerial': ('persp', (372.0, 520.0, 42.0), (372.0, 622.0, 0.0), 30),
    'p1': ('persp', (322.0, 678.6, 1.7), (306.0, 660.0, 3.2), 24),
    'p2': ('persp', (420.0, 678.6, 1.7), (433.0, 660.0, 3.2), 24),
    'backs': ('persp', (300.0, 636.0, 9.0), (350.0, 606.0, 0.0), 26),
}


def arg(name, default):
    return ARGS[ARGS.index(name) + 1] if name in ARGS else default


def unmask_ground():
    for m in bpy.data.materials:
        if not m.use_nodes or not m.name.startswith(('M_GND_', 'M_EXT_', 'M_V3_')):
            continue
        nt = m.node_tree
        for link in list(nt.links):
            if link.from_node.type in ('VERTEX_COLOR', 'ATTRIBUTE'):
                sock = link.to_socket
                nt.links.remove(link)
                try:
                    sock.default_value = (1.0, 1.0, 1.0, 1.0)
                except (TypeError, ValueError):
                    try:
                        sock.default_value = 1.0
                    except (TypeError, ValueError):
                        pass


def main():
    out = Path(arg('--out', str(HERE / '_review_estate')))
    out.mkdir(parents=True, exist_ok=True)
    names = arg('--views', ','.join(VIEWS)).split(',')
    samples = int(arg('--samples', 24))
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=os.path.join(bb.GAME, 'kit', 'static.glb'))
    bb.terrain_object(1)
    bb.showhome_v3(True)
    dropped = 0
    for ob in list(bpy.data.objects):
        if ob.name.startswith(('SH3_FarField', 'EXT_FarField')):
            bpy.data.objects.remove(ob)
            dropped += 1
    print('dropped far field', dropped, flush=True)
    unmask_ground()
    colls = bb.tree_collections()
    inst = bb.tree_instances(colls)
    cam = bb.setup_world(samples, (1280, 720))
    sc = bpy.context.scene
    sc.cycles.device = 'CPU'
    sc.render.image_settings.quality = 90
    bb.set_lod(inst, colls, np.array([372.0, 620.0, 0.0]), near=160.0)
    for name in names:
        v = VIEWS[name]
        if v[0] == 'ortho':
            x0, y0, x1, y1 = v[1]
            w, h = x1 - x0, y1 - y0
            sc.render.resolution_x, sc.render.resolution_y = int(w * v[2]), int(h * v[2])
            cam.data.type = 'ORTHO'
            cam.data.ortho_scale = max(w, h)
            cam.location = ((x0 + x1) / 2, (y0 + y1) / 2, 600.0)
            cam.rotation_euler = (0, 0, 0)
            cam.data.clip_start, cam.data.clip_end = 1.0, 1500.0
        else:
            sc.render.resolution_x, sc.render.resolution_y = 1280, 720
            cam.data.type = 'PERSP'
            cam.data.lens = v[3]
            eye, tgt = np.array(v[1]), np.array(v[2])
            cam.location = tuple(eye)
            d = tgt - eye
            cam.rotation_euler = (math.atan2(math.hypot(d[0], d[1]), -d[2]), 0, math.atan2(d[1], d[0]) - math.pi / 2)
            cam.data.clip_start, cam.data.clip_end = .1, 2000.0
        sc.render.filepath = str(out / ('estate_%s.jpg' % name))
        bpy.ops.render.render(write_still=True)
        print('ESTATE_VIEW', name, flush=True)


main()
