"""Review renders of the playtest spots of 2026-10-13 (see-through seams, gutters, stair well, ramp props, basement),
rendered from the GLBs the GAME loads, with the game's back-face culling.

  blender -b --factory-startup -P assets/maps/showhome_v3/render_seam_review.py -- <out_dir> --scene core|ext|closed
      [--views a,b] [--style original|vibrant] [--samples 32] [--res 1280x800] [--assets game/assets]

Cycles renders both sides of every face; the game culls back faces, which is exactly what made the slits and the
gutters visible. So every material that is not double-sided gets its back faces made transparent (Backfacing ->
Transparent BSDF), and a one-sided face seen from behind is a hole here as it is in the game. --style vibrant swaps
every image that has a copy in maps/showhome_v3/textures_vibrant (TEXTURE STYLE VIBRANT); original keeps the GLB's.
The same named cameras are used for every pass, so a before and an after set line up shot for shot.
"""
import json
import math
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import common as C  # noqa: E402

# name: (scene, eye, target, lens mm, exposure)        design metres (X east, Y north, Z up)
VIEWS = {
    # 48: the clay home's gable seen from its own garage terrace (sage_north is the clay colourway)
    'gable_from_terrace': ('core', (355.6, 661.4, 4.95), (355.5, 657.1, 7.2), 24, 0.0),
    'gable_verge_close': ('core', (351.8, 660.6, 6.6), (353.0, 657.2, 8.4), 30, 0.0),
    # 52: a sage gable from the ground, looking up at the verge, the gutter end and the corner
    'sage_gable_up': ('core', (349.2, 629.6, 1.7), (354.0, 632.9, 6.8), 22, 0.0),
    # 51-like: a long facade and its corner from the garden, the upper cladding rows
    'corner_garden': ('core', (345.6, 628.4, 1.7), (350.4, 632.9, 3.6), 26, 0.0),
    'corner_drive': ('core', (364.6, 629.2, 1.7), (360.6, 632.9, 3.6), 26, 0.0),
    # 53: the timber-front eave and its gutter seen from above (as from a jetpack or the terrace)
    'gutter_above': ('core', (375.6, 637.0, 9.6), (378.95, 640.0, 6.1), 30, 0.0),
    'gutter_above_garden': ('core', (395.4, 646.0, 9.8), (390.4, 641.0, 6.1), 30, 0.0),
    # 49/50: the stair well of sage_south, from the landing and from the stair
    'well_from_landing': ('core', (354.6, 642.6, 4.9), (357.6, 644.3, 2.9), 20, 1.8),
    'well_from_stair': ('core', (357.4, 644.3, 3.25), (354.6, 643.9, 3.05), 20, 1.8),
    'well_from_hall': ('core', (359.6, 642.6, 1.7), (356.0, 644.4, 3.1), 20, 1.8),
    # 54: the worksite ramp with the cabin yard's workbench and shelving
    'ramp_west': ('ext', (439.4, 861.8, 1.7), (447.0, 864.2, 0.2), 24, 0.0),
    'ramp_mouth': ('ext', (447.0, 842.0, 2.2), (447.0, 860.0, -1.0), 24, 0.0),
    # the basement parking: floor fields and lanes, walls and soffit
    'basement_floor': ('ext', (405.0, 812.0, -1.6), (414.0, 804.0, -3.2), 24, 1.6),
    'basement_lane': ('ext', (384.0, 800.0, -1.6), (384.6, 812.0, -3.2), 24, 1.6),
    'basement_wall': ('ext', (446.0, 812.0, -1.6), (450.7, 806.0, -1.6), 24, 1.6),
    'basement_ramp_foot': ('ext', (446.4, 884.0, -1.6), (446.8, 872.0, -2.4), 24, 1.6),
    # estate V2: the closed home prop (prop frame, front door facade toward -Y)
    'closed_corner_front': ('closed', (-10.4, -12.2, 1.7), (-6.1, -5.1, 3.4), 26, 0.0),
    'closed_corner_back': ('closed', (10.2, 12.0, 1.7), (6.1, 5.1, 3.4), 26, 0.0),
    'closed_gable': ('closed', (-13.6, 2.2, 1.7), (-6.1, 0.0, 5.0), 26, 0.0),
    # the former party wall, finished as a second gable (party side +X in the prop frame)
    'closed_party_gable': ('closed', (13.8, -2.6, 2.2), (6.1, 0.0, 5.6), 26, 0.0),
    'closed_party_corner': ('closed', (8.4, 7.4, 1.7), (6.15, 5.15, 3.0), 30, 0.0),
    'closed_party_roof': ('closed', (10.6, -9.4, 9.8), (6.0, -2.0, 8.4), 28, 0.0),
}
SCENES = {
    'core': ['maps/showhome_v3/houses.glb', 'maps/showhome_v3/ground.glb'],
    'ext': ['maps/showhome_v3/extension/extension.glb'],
    'closed': ['props/buildings/closed_home_sage/closed_home_sage.glb'],
}
# placed props drawn with a scene (catalog ids within this box: x0, y0, x1, y1)
PROPS_NEAR = {'ext': (436.0, 840.0, 456.0, 880.0)}


def args():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    out = dict(out=Path(a[0]) if a and not a[0].startswith('--') else HERE / 'renders/seam_review', scene='core',
               views=None, style='original', samples=32, res='1280x800', assets=C.ROOT / 'game/assets')
    for k in ('--scene', '--views', '--style', '--samples', '--res', '--assets'):
        if k in a:
            out[k[2:]] = a[a.index(k) + 1]
    out['assets'] = Path(out['assets'])
    out['samples'] = int(out['samples'])
    return out


def cull_back_faces():
    """Back faces of single-sided materials become transparent, as the game culls them."""
    for m in bpy.data.materials:
        if not m.use_nodes or not m.use_backface_culling:
            continue
        nt = m.node_tree
        outs = [n for n in nt.nodes if n.type == 'OUTPUT_MATERIAL']
        for o in outs:
            link = next((l for l in nt.links if l.to_node == o and l.to_socket.name == 'Surface'), None)
            if link is None:
                continue
            src = link.from_socket
            geo = nt.nodes.new('ShaderNodeNewGeometry')
            tr = nt.nodes.new('ShaderNodeBsdfTransparent')
            mix = nt.nodes.new('ShaderNodeMixShader')
            nt.links.remove(link)
            nt.links.new(geo.outputs['Backfacing'], mix.inputs['Fac'])
            nt.links.new(src, mix.inputs[1])
            nt.links.new(tr.outputs['BSDF'], mix.inputs[2])
            nt.links.new(mix.outputs['Shader'], o.inputs['Surface'])


def vibrant(assets):
    """TEXTURE STYLE VIBRANT: images with a copy in the vibrant folder show the copy."""
    vib = assets / 'maps/showhome_v3/textures_vibrant'
    n = 0
    for img in list(bpy.data.images):
        p = Path(bpy.path.abspath(img.filepath)) if img.filepath else None
        if p and (vib / p.name).is_file():
            # the importer packs its images, so a new datablock takes over every user of the original
            new = bpy.data.images.load(str(vib / p.name), check_existing=False)
            new.colorspace_settings.name = img.colorspace_settings.name
            img.user_remap(new)
            n += 1
    print('VIBRANT_SWAPPED', n, flush=True)


def place_props(assets, box):
    """Catalog props of the scene's placements inside `box`, at their placement transforms."""
    cat = {r['id']: r for r in json.loads((assets / 'props/catalog.json').read_text(encoding='utf8'))['props']}
    ref = json.loads((assets / 'maps/showhome_v3/extension/placements.reference.json').read_text(encoding='utf8'))
    for inst in ref['instances']:
        x, y, z = inst['position']
        if not (box[0] <= x <= box[2] and box[1] <= y <= box[3]) or inst['prop_id'] not in cat:
            continue
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(assets / cat[inst['prop_id']]['glb']))
        new = [o for o in bpy.data.objects if o not in before]
        M = Matrix.Translation((x, y, z)) @ Matrix.Rotation(math.radians(inst['yaw_deg']), 4, 'Z') @ \
            Matrix.Scale(inst.get('scale', 1) or 1, 4)
        for o in new:
            if o.parent is None:
                o.matrix_world = M @ o.matrix_world
        print('PROP', inst['id'], inst['prop_id'], inst['position'], flush=True)


def main():
    a = args()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for rel in SCENES[a['scene']]:
        bpy.ops.import_scene.gltf(filepath=str(a['assets'] / rel))
    if a['scene'] in PROPS_NEAR:
        place_props(a['assets'], PROPS_NEAR[a['scene']])
    for o in bpy.data.objects:
        if o.name.startswith('COL_'):
            o.hide_render = True
        if o.type == 'LIGHT' and a['scene'] != 'ext':
            o.hide_render = True          # the homes' room lights are for the game's interiors, not these shots
    if a['style'] == 'vibrant':
        vibrant(a['assets'])
    cull_back_faces()
    cam = C.stage()
    sc = bpy.context.scene
    sc.cycles.samples = a['samples']
    try:
        sc.cycles.device = 'CPU'
    except TypeError:
        pass
    sc.render.resolution_x, sc.render.resolution_y = (int(v) for v in a['res'].split('x'))
    if a['scene'] == 'closed':
        g = C.bc.box('_ReviewGround', (80, 80, .02), loc=(0, 0, -.011), mat=C.bc.material('_ReviewGround', (.18, .22, .12), .9))
    names = [n for n, v in VIEWS.items() if v[0] == a['scene']]
    if a['views']:
        names = [n for n in a['views'].split(',') if n in VIEWS]
    out = a['out']
    out.mkdir(parents=True, exist_ok=True)
    for n in names:
        _, eye, target, lens, exposure = VIEWS[n]
        cam.location = eye
        cam.rotation_euler = (Vector(target) - Vector(eye)).to_track_quat('-Z', 'Y').to_euler()
        cam.data.type = 'PERSP'
        cam.data.lens = lens
        sc.view_settings.exposure = exposure
        sc.render.filepath = str(out / (n + ('_vibrant' if a['style'] == 'vibrant' else '') + '.png'))
        bpy.ops.render.render(write_still=True)
        print('REVIEW', n, sc.render.filepath, flush=True)


if __name__ == '__main__':
    main()
