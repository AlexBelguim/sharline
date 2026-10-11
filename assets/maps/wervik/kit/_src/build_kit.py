"""Build the Wervik modular facade kit: every piece to its own GLB, collision, a kit manifest, the kit .blend and the
lineup renders.

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup \
      -P assets/maps/wervik/kit/_src/build_kit.py -- [--only a,b] [--no-render] [--no-export]

Writes kit/pieces/<piece>.glb (textures referenced from kit/textures, never duplicated), kit/pieces/collision.json
(per piece, piece frame, the v3 schema), kit/pieces/kit_manifest.json (category, size, triangles, materials,
sockets, openings, slide-only gaps), kit/wervik_kit.blend (all pieces on a lineup) and _preview/kit_lineup*.png.
"""
import json
import math
import sys
from pathlib import Path

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import kit_common as K  # noqa: E402
from kit_pieces import PIECES  # noqa: E402

OUT = K.KIT / 'pieces'
PREVIEW = K.KIT / '_preview'
ORDER = ['walls', 'corners', 'windows', 'doors', 'shop', 'gables', 'roofs', 'details', 'street']


def args():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    only = set()
    if '--only' in a:
        only = set(a[a.index('--only') + 1].split(','))
    return a, only


def fix_gltf_group():
    group = bpy.data.node_groups.get('glTF Material Output')
    if group:
        names = [i.name for i in group.interface.items_tree]
        for name in ('Iridescence Factor', 'Iridescence Thickness', 'Thickness'):
            if name not in names:
                group.interface.new_socket(name=name, in_out='INPUT', socket_type='NodeSocketFloat')


def lineup_positions(built):
    """Category rows along +X; rows step back along +Y."""
    pos = {}
    y = 0.0
    for cat in ORDER:
        names = [n for n in built if built[n]['category'] == cat]
        if not names:
            continue
        x = 0.0
        depth = 0.0
        for n in names:
            sx, sy, sz = built[n]['size_m']
            pos[n] = (x, y)
            x += max(sx, .6) + 1.2
            depth = max(depth, sy)
        y += max(depth, 2.0) + 3.0
    return pos


def thumb(root, path, res=360):
    """3/4 view of one piece, orthographic, framed on its world bounds (lineup stays in place)."""
    objs = [o for o in [root] + list(root.children_recursive)
            if o.type == 'MESH' and not o.name.startswith('COL_') and not o.name.startswith('FOL_')]
    lo = Vector((1e9, 1e9, 1e9))
    hi = Vector((-1e9, -1e9, -1e9))
    for o in objs:
        for c in o.bound_box:
            w = o.matrix_world @ Vector(c)
            lo = Vector(map(min, lo, w))
            hi = Vector(map(max, hi, w))
    ctr = (lo + hi) / 2
    size = (hi - lo).length
    cam = bpy.context.scene.camera
    d = Vector((-.62, -1.0, .55)).normalized()
    cam.location = ctr + d * (size * 2 + 5)
    cam.rotation_euler = (ctr - cam.location).to_track_quat('-Z', 'Y').to_euler()
    cam.data.type = 'ORTHO'
    cam.data.ortho_scale = size * 1.08
    sc = bpy.context.scene
    sc.render.resolution_x = sc.render.resolution_y = res
    for o in sc.objects:
        o.hide_render = o.type == 'MESH' and (o.name.startswith('COL_') or o not in objs) and o.name != 'WVK_Floor'
    sc.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def readme_pieces(pieces):
    path = K.KIT / 'README.md'
    if not path.exists():
        return
    rows = ['| Piece | Category | Size x/y/z m | Triangles | COL volumes | phys |', '|---|---|---|---:|---:|---|']
    for n, e in pieces.items():
        sx, sy, sz = e['size_m']
        rows.append(f"| `{n}` | {e['category']} | {sx:g} / {sy:g} / {sz:g} | {e['triangles']} | "
                    f"{e['collision_volumes']} | {', '.join(e['phys'])} |")
    text = path.read_text(encoding='utf-8')
    a, b = '<!-- pieces:begin (written by _src/build_kit.py) -->', '<!-- pieces:end -->'
    nl = chr(10)
    text = text[:text.index(a) + len(a)] + nl + nl.join(rows) + nl + text[text.index(b):]
    with open(path, 'w', encoding='utf-8', newline=nl) as f:
        f.write(text)


def main():
    a, only = args()
    K.bc.reset_scene()
    names = [n for n in PIECES if not only or n in only]
    built = {}
    roots = {}
    collisions = {}
    OUT.mkdir(parents=True, exist_ok=True)
    tex_tmp = OUT / '_tex'
    for n in names:
        cat, fn = PIECES[n]
        P = fn()
        root, meshes, cols = K.realize(P, collection=K.bc.collection('WVK_' + cat))
        if 'foliage' in P.meta:
            f = P.meta['foliage']
            fo = K.bc.box(f['name'], [h - l for h, l in zip(f['hi'], f['lo'])],
                          loc=[(h + l) / 2 for h, l in zip(f['hi'], f['lo'])], mat=K.mat('foliage'))
            fo.data.uv_layers.new(name='UVMap')
            fo['foliage'] = f['foliage']
            fo['density'] = f['density']
            fo['tint'] = f['tint']
            fo.hide_render = True
            fo.parent = root
        rows = K.C.collision_rows(cols) if cols else []
        collisions[n] = rows
        sockets = [dict(name=o.name, location=[round(v, 4) for v in o.location], yaw_deg=round(math.degrees(o.rotation_euler.z), 2),
                        props={k: o[k] for k in o.keys() if not k.startswith('_')})
                   for o in root.children if o.type == 'EMPTY']
        built[n] = dict(category=cat, size_m=[round(v, 4) for v in (P.size or (1, 1, 1))], triangles=K.tris(meshes),
                        materials=sorted({m.name for o in meshes for m in o.data.materials}),
                        phys=sorted({r['phys'] for r in rows}), collision_volumes=len(rows), sockets=sockets,
                        meta={k: v for k, v in P.meta.items()}, glb=f'pieces/{n}.glb')
        roots[n] = root
        print('PIECE', n, built[n]['triangles'], 'tris', len(rows), 'cols', flush=True)
    fix_gltf_group()
    if '--no-export' not in a:
        for n in names:
            K.export_piece(roots[n], OUT / f'{n}.glb', tex_tmp)
        if tex_tmp.exists():
            used = set()
            for g in OUT.glob('*.glb'):
                j, _ = K.glb_read(g)
                used |= {Path(im.get('uri', '')).name for im in j.get('images', [])}
            for f in tex_tmp.iterdir():
                if f.name not in used:
                    f.unlink()
            if not any(tex_tmp.iterdir()):
                tex_tmp.rmdir()
        doc = json.loads((OUT / 'collision.json').read_text()) if (OUT / 'collision.json').exists() and only else {}
        doc.update(dict(schema=1, frame='piece-local design metres X/Y/Z (front -Y); see kit_common',
                        plane_convention='inside: dot(normal,point) <= d'))
        pieces = doc.get('pieces', {})
        pieces.update(collisions)
        doc['pieces'] = pieces
        (OUT / 'collision.json').write_text(json.dumps(doc, indent=1) + '\n', encoding='utf-8')
        man = json.loads((OUT / 'kit_manifest.json').read_text()) if (OUT / 'kit_manifest.json').exists() and only else {}
        man.update(dict(version=1, grid=dict(module_m=K.G, course_m=K.COURSE, wall_t=K.WALL_T, gf_h=K.GF_H, uf_h=K.UF_H,
                                             plinth=K.PLINTH, window=[K.WIN_W, K.WIN_H], sill_gf=K.SILL_GF,
                                             sill_uf=K.SILL_UF, door=[K.DOOR_W, K.HEAD_GF - K.DOOR_Z],
                                             carriage=[K.CARRIAGE_W, K.HEAD_GF], house_depth=K.HOUSE_D,
                                             bays={k: round(v, 4) for k, v in K.BAYS.items()}),
                        frames='walls/gables/roofs/cornices/corners: origin bottom-left of the outer face seen from '
                               'the street (front -Y); inserts: opening bottom centre on the outer wall plane; street '
                               'pieces: base centre'))
        pm = man.get('pieces', {})
        pm.update(built)
        man['pieces'] = {k: pm[k] for k in PIECES if k in pm}
        (OUT / 'kit_manifest.json').write_text(json.dumps(man, indent=1) + '\n', encoding='utf-8')
        readme_pieces(man['pieces'])
    pos = lineup_positions(built)
    for n, (x, y) in pos.items():
        roots[n].location = (x, y, 0)
    bpy.context.view_layer.update()
    if '--no-render' not in a:
        cam = K.C.stage()
        sc = bpy.context.scene
        sc.cycles.samples = 24
        floor = K.bc.box('WVK_Floor', (400, 400, .02), loc=(0, 0, -.011), mat=K.bc.material('M_Floor', (.32, .31, .3), .9))
        floor['phys'] = 'paving'
        thumbs = PREVIEW / 'kit_thumbs'
        thumbs.mkdir(parents=True, exist_ok=True)
        for n in names:
            thumb(roots[n], thumbs / f'{n}.png')
        for o in sc.objects:
            o.hide_render = o.name.startswith('COL_') or o.name.startswith('FOL_')
        del cam
    if not only:
        bpy.ops.wm.save_as_mainfile(filepath=str(K.KIT / 'wervik_kit.blend'), compress=True)
    print('KIT_READY', len(names), 'pieces', flush=True)


if __name__ == '__main__':
    main()
