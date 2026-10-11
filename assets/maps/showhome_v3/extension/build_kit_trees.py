"""Catalog props from the terrain agent's tree kit (game/assets/maps/extraction/trees/tree_kit.glb, species.json), so
the extension's gardens, park and deck plant real kit trees instead of the old lump trees.

    blender -b --factory-startup -P assets/maps/showhome_v3/extension/build_kit_trees.py

For each variant in VARIANTS: the kit's LOD0 (bark) + LEAVES (cards) become the prop, its LOD1 the prop's LOD1, and the
collision is species.json's own: octagonal trunk pieces up the bole (solid wood) and an octagonal canopy (foliage_thin:
stops bullets and sight, not players). The leaf cards' vertex alpha is the kit's sway weight for the foliage shader;
as a plain prop it would cut the cards, so it is set to 1 (the vertex colour's AO stays). Rebuild when the kit changes.
"""
import json
import math
import sys
from pathlib import Path

import bpy

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import common as C  # noqa: E402
import build_library as LIB  # noqa: E402
import ext_common as E  # noqa: E402

KIT = C.ROOT / 'game/assets/maps/extraction/trees'
VARIANTS = {'kit_tree_oak_b': 'oak_b', 'kit_tree_apple': 'apple', 'kit_tree_birch_b': 'birch_b',
            'kit_tree_hawthorn': 'hawthorn', 'kit_tree_hazel': 'hazel', 'kit_tree_beech': 'beech'}
NOTES = ('Tree from the terrain agent\'s tree kit (assets/maps/extraction/src/build_tree_kit.py), wrapped as a '
         'Showhome v3 catalog prop by extension/build_kit_trees.py: LOD0 bark + leaf cards, the kit LOD1, the kit\'s '
         'own trunk and canopy collision. Rebuild when the kit changes.\n')


TEX = C.ROOT / 'game/assets/maps/extraction/textures'


def textured(mat, colour, normal=None):
    """The kit's glb carries no images (the game binds tree_atlas / tree_leaves at runtime): bind them here."""
    mat.use_nodes = True
    nt = mat.node_tree
    p = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    ti = nt.nodes.new('ShaderNodeTexImage')
    ti.image = bpy.data.images.load(str(TEX / colour), check_existing=True)
    nt.links.new(ti.outputs['Color'], p.inputs['Base Color'])
    nt.links.new(ti.outputs['Alpha'], p.inputs['Alpha'])
    p.inputs['Roughness'].default_value = .95
    if 'Specular IOR Level' in p.inputs:
        p.inputs['Specular IOR Level'].default_value = .1
    if normal:
        tn = nt.nodes.new('ShaderNodeTexImage')
        tn.image = bpy.data.images.load(str(TEX / normal), check_existing=True)
        tn.image.colorspace_settings.name = 'Non-Color'
        nm = nt.nodes.new('ShaderNodeNormalMap')
        nt.links.new(tn.outputs['Color'], nm.inputs['Color'])
        nt.links.new(nm.outputs['Normal'], p.inputs['Normal'])
    try:
        mat.surface_render_method = 'DITHERED'
    except Exception:
        pass


def octagon(cx, cy, r, z0, z1):
    pts = []
    for k in range(8):
        a = math.pi / 8 + k * math.pi / 4
        rr = r / math.cos(math.pi / 8)
        for z in (z0, z1):
            pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a), z))
    return pts


def build(pid, variant, spec):
    root = LIB.begin(pid, 'trees')
    E.reset()
    bpy.ops.import_scene.gltf(filepath=str(KIT / 'tree_kit.glb'))
    keep = {variant + '_LOD0', variant + '_LEAVES'}
    lod1 = None
    for ob in list(bpy.context.scene.objects):
        if ob is root:
            continue
        if ob.name in keep:
            ob.parent = root
            if ob.name.endswith('_LEAVES'):
                for ca in list(ob.data.color_attributes)[:1]:
                    for d in ca.data:
                        c = d.color
                        d.color = (c[0], c[1], c[2], 1.0)
                    ca.name = 'Col'          # the library exports the colour attribute named Col (AO kept)
            continue
        if ob.name == variant + '_LOD1':
            lod1 = ob
            ob.parent = None
            continue
        if ob.type == 'MESH':
            bpy.data.objects.remove(ob, do_unlink=True)
    for m in bpy.data.materials:
        m['phys'] = m.get('phys', 'foliage_thin' if 'Leaves' in m.name else 'wood_thick')
        if m.name.startswith('M_TREE_Leaves'):
            textured(m, 'tree_leaves.png', 'tree_leaves_normal.png')
        elif m.name.startswith('M_TREE_Atlas'):
            textured(m, 'tree_atlas.png')
    col = spec['collision']
    for k, seg in enumerate(col.get('trunk', [])):
        z0, z1, r, cx, cy = seg
        E.hull_collision('Trunk_%d' % k, octagon(cx, cy, max(r, .06), z0, z1), 'wood_thick', root, walkable=False)
    if not col.get('trunk') and col.get('trunk_r', 0) > 0:
        E.hull_collision('Trunk', octagon(0, 0, col['trunk_r'], 0, col['trunk_h']), 'wood_thick', root, walkable=False)
    if col.get('canopy_r', 0) > .05:
        z0, z1 = col['canopy_z']
        E.hull_collision('Canopy', octagon(0, 0, col['canopy_r'] * .8, z0, z1), col.get('canopy_phys', 'foliage_thin'), root,
                         walkable=False)
    # The kit's LOD1 stands aside while LIB exports LOD0, then replaces the decimated LOD1 file.
    if lod1:
        lod1.name = 'KIT_LOD1_' + variant
        for coll in list(lod1.users_collection):
            coll.objects.unlink(lod1)
    LIB.save_prop(root, pid, 'trees', 'terrain agent tree kit variant %s (extraction/trees/tree_kit.glb)' % variant)
    dest = C.ROOT / 'assets/props/trees' / pid
    if lod1:
        bpy.context.scene.collection.objects.link(lod1)
        lod1.name = variant + '_LOD1'
        lod1.parent = root
        C.export_glb(dest / (pid + '_lod1.glb'), [root, lod1])
        LIB.externalize(dest / (pid + '_lod1.glb'), LIB.TEXTURES)
    (dest / 'NOTES.md').write_text(NOTES, encoding='utf8')


def main():
    species = {v['id']: v for v in json.loads((KIT / 'species.json').read_text(encoding='utf8'))['variants']}
    only = set(sys.argv[sys.argv.index('--only') + 1].split(',')) if '--only' in sys.argv else None
    for pid, variant in VARIANTS.items():
        if only and pid not in only:
            continue
        build(pid, variant, species[variant])
    path = C.ROOT / 'assets/props/catalog.json'
    data = json.loads(path.read_text(encoding='utf8'))
    new = {r['id']: r for r in LIB.CATALOG}
    data['props'] = [r for r in data['props'] if r['id'] not in new] + list(new.values())
    C.write(path, data)
    print('KIT_TREES_READY', sorted(new), flush=True)


if __name__ == '__main__':
    main()
