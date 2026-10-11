"""Lineup render of library props (review only): each prop from the front three-quarter view, one tile per prop.

  blender -b --factory-startup -P extension/render_props.py -- --ids a,b,c --out <dir> [--size 360]

Writes <out>/<id>.png per prop (Cycles CPU, project sun and sky). Never writes into the library.
"""
import json
import math
import sys
from pathlib import Path

import bpy
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import common as C  # noqa: E402


def arg(name, default=None):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def main():
    ids = arg('--ids').split(',')
    out = Path(arg('--out'))
    out.mkdir(parents=True, exist_ok=True)
    size = int(arg('--size', 360))
    catalog = {r['id']: r for r in json.loads((C.ROOT / 'assets/props/catalog.json').read_text())['props']}
    for pid in ids:
        C.bc.reset_scene()
        cam = C.stage()
        sc = bpy.context.scene
        sc.cycles.samples = 12
        sc.cycles.device = 'CPU'
        sc.render.resolution_x = sc.render.resolution_y = size
        bpy.ops.import_scene.gltf(filepath=str(C.ROOT / 'assets' / catalog[pid]['glb']))
        obs = [o for o in bpy.context.scene.objects if o.type == 'MESH']
        mn, mx = C.bc.world_bounds(obs)
        bpy.ops.mesh.primitive_plane_add(size=40, location=(0, 0, 0))
        ground = bpy.context.object
        mat = C.bc.material('Floor', (.3, .3, .28), .9)
        ground.data.materials.append(mat)
        centre = (mn + mx) / 2
        s = max(mx - mn)
        eye = centre + Vector((s * 1.25, -s * 1.7, s * .95))
        cam.location = eye
        cam.rotation_euler = (centre - eye).to_track_quat('-Z', 'Y').to_euler()
        cam.data.type = 'ORTHO'
        cam.data.ortho_scale = s * 1.45
        sc.render.filepath = str(out / f'{pid}.png')
        bpy.ops.render.render(write_still=True)
        print('THUMB', pid, flush=True)


if __name__ == '__main__':
    main()
