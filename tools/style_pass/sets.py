"""The texture sets of the style pass: the references (what the user likes) and the off-style families (what the
vibrant grade covers). Derived from the deployed GLBs, so a re-deploy keeps them current.

Paths are relative to game/assets (asset paths, as the game loads them).
"""
import json
import os
import struct
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / 'game' / 'assets'

# The vibrant copies sit next to each original folder, same file names (game/assets/data/look.ron maps them).
VIBRANT_DIRS = {
    'maps/wervik/textures': 'maps/wervik/textures_vibrant',
    'maps/wervik/ground_arrays': 'maps/wervik/ground_arrays_vibrant',
    'maps/extraction/textures': 'maps/extraction/textures_vibrant',
    'maps/showhome_v3/textures': 'maps/showhome_v3/textures_vibrant',
}

CONCEPTS = [
    'art/briefs/showhome_v3_handoff/concept_showhome/A_showhome_ground_s11.png',
    'art/briefs/showhome_v3_handoff/concept_showhome/A_showhome_ground_s12.png',
    'art/briefs/showhome_v3_handoff/concept_showhome/A_showhome_aerial_s11.png',
    'art/briefs/showhome_v3_handoff/concept_worksite/worksite_ground_v1_t2i_s11.png',
    'art/briefs/showhome_v3_handoff/concept_worksite/worksite_ground_v1_t2i_s12.png',
    'art/briefs/extraction_sites/container_park/bays.png',
    'art/briefs/extraction_sites/container_park/compactor.png',
    'art/briefs/extraction_sites/container_park/ewaste_shed.png',
    'art/briefs/extraction_sites/container_park/gate.png',
    'art/briefs/extraction_sites/treatment_plant/clarifier_walkway.png',
    'art/briefs/extraction_sites/treatment_plant/digesters.png',
    'art/briefs/extraction_sites/treatment_plant/pump_house.png',
    'art/briefs/ship_hub/A_lived_in/01_boot_view.jpg',
    'art/briefs/ship_hub/A_lived_in/04_galley.jpg',
    'art/briefs/ship_hub/A_lived_in/06_hydroponics_bay.jpg',
]


def glb_json(path):
    with open(path, 'rb') as f:
        f.read(12)
        n, _ = struct.unpack('<II', f.read(8))
        return json.loads(f.read(n))


def _norm(p):
    return os.path.normpath(p).replace('\\', '/')


def material_images(glb):
    """[(material name, slot, image asset path)] of a deployed GLB (external images only)."""
    j = glb_json(glb)
    imgs, texs = j.get('images', []), j.get('textures', [])
    base = os.path.dirname(glb)
    out = []
    for m in j.get('materials', []):
        pbr = m.get('pbrMetallicRoughness', {})
        for slot, ti in (('base', pbr.get('baseColorTexture')), ('mr', pbr.get('metallicRoughnessTexture')),
                         ('normal', m.get('normalTexture')), ('occ', m.get('occlusionTexture')),
                         ('emit', m.get('emissiveTexture'))):
            if not ti:
                continue
            src = texs[ti['index']].get('source')
            uri = imgs[src].get('uri') if src is not None else None
            if uri:
                out.append((m.get('name', '?'), slot, _norm(os.path.relpath(os.path.join(base, uri), ASSETS))))
    return out


_CT = {5126: 'f4', 5123: 'u2', 5121: 'u1'}
_NC = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4}


def _read_glb(path):
    data = Path(path).read_bytes()
    n = struct.unpack('<I', data[12:16])[0]
    j = json.loads(data[20:20 + n])
    off = 20 + n
    bn = struct.unpack('<I', data[off:off + 4])[0]
    return j, data[off + 8: off + 8 + bn]


def _accessor(j, b, i):
    import numpy as np
    a = j['accessors'][i]
    bv = j['bufferViews'][a['bufferView']]
    dt = np.dtype('<' + _CT[a['componentType']])
    nc = _NC[a['type']]
    start = bv.get('byteOffset', 0) + a.get('byteOffset', 0)
    stride = bv.get('byteStride') or nc * dt.itemsize
    cnt = a['count']
    raw = np.frombuffer(b, np.uint8, count=stride * (cnt - 1) + nc * dt.itemsize, offset=start)
    rows = np.lib.stride_tricks.as_strided(raw, (cnt, nc * dt.itemsize), (stride, 1))
    arr = np.frombuffer(rows.copy().tobytes(), dt).reshape(cnt, nc).astype(np.float32)
    if dt.kind == 'u':
        arr /= np.iinfo(dt).max
    return arr


def effective_samples(glb_rel, images):
    """What a material really shows, for the materials of `glb_rel` whose base colour is one of `images`:
    [(label, image asset path, linear tint)] where the tint is the glTF baseColorFactor times each common vertex
    colour (COLOR_0, which Bevy multiplies in: the Showhome paints its neutral cladding that way)."""
    import numpy as np
    j, b = _read_glb(ASSETS / glb_rel)
    base = os.path.dirname(ASSETS / glb_rel)
    imgs, texs = j.get('images', []), j.get('textures', [])
    vcs = defaultdict(list)
    for mesh in j.get('meshes', []):
        for p in mesh['primitives']:
            m = p.get('material')
            c = p['attributes'].get('COLOR_0')
            if m is not None and c is not None:
                vcs[m].append(_accessor(j, b, c)[:, :3])
    out = []
    for mi, m in enumerate(j.get('materials', [])):
        pbr = m.get('pbrMetallicRoughness', {})
        ti = pbr.get('baseColorTexture')
        if not ti:
            continue
        src = texs[ti['index']].get('source')
        uri = imgs[src].get('uri') if src is not None else None
        if not uri:
            continue
        img = _norm(os.path.relpath(os.path.join(base, uri), ASSETS))
        if img not in images:
            continue
        factor = np.array(pbr.get('baseColorFactor', [1, 1, 1, 1])[:3], np.float32)
        tints = [np.ones(3, np.float32)]
        if mi in vcs:
            # vertex colours are linear; the common ones (quantised), each >= 10 % of the vertices
            allc = np.concatenate(vcs[mi])
            q = np.round(allc / 0.05).astype(np.int32)
            keys, counts = np.unique(q, axis=0, return_counts=True)
            order = np.argsort(-counts)
            tints = [keys[k] * 0.05 for k in order[:4] if counts[k] >= 0.1 * len(allc)] or [allc.mean(0)]
        for k, t in enumerate(tints):
            out.append((f'{img}@{m.get("name", mi)}#{k}', img, (factor * t).tolist()))
    return out


def usage():
    """image asset path -> [(glb asset path, material, slot)] over every deployed GLB."""
    use = defaultdict(list)
    for glb in sorted(ASSETS.rglob('*.glb')):
        rel = _norm(os.path.relpath(glb, ASSETS))
        try:
            rows = material_images(glb)
        except Exception:  # an LFS pointer or a broken file: not ours to judge here
            continue
        for mat, slot, img in rows:
            use[img].append((rel, mat, slot))
    return use


def is_colour_name(name):
    return not any(name.endswith(s) for s in ('_normal.png', '_orm.png', '_height.png', '_rough.png'))


# Ground-blend materials are drawn from the packed arrays in game: their own glTF textures never show.
def _ground_blend(mat):
    return mat.startswith('M_GND_')


def reference_sets(use):
    v3_core = sorted({img for img, rows in use.items() if 'showhome_v3/textures/' in img
                      and any(g in ('maps/showhome_v3/houses.glb', 'maps/showhome_v3/ground.glb') and s == 'base'
                              and not _ground_blend(m) for g, m, s in rows)})
    playground = sorted({img for img, rows in use.items()
                         if any(g.startswith('props/garden/playground_set/') and s == 'base' for g, m, s in rows)})
    return {'showhome_v3': v3_core, 'playground': playground}


# The Showhome v3 FULL map (`showhome_full`: the core, the extension homes, the worksite, the basement, parking and ramp,
# and the props both placement files place), reviewed 2026-10-13: tools/style_pass/fullmap.py lists and measures every
# base-colour image it shows (fullmap_inventory.json), then each candidate was looked at. The core's own images (its
# homes and gardens) and the playground are the reference and never get a copy. These get a vibrant copy:
SHOWHOME_FULL = {
    # the extension: the worksite, the basement, parking and ramp, the finished blocks
    '0372ac5a': 'parking and ramp grates: grain, mixed hues',
    '0956f904': 'basement wall: washed-out grey',
    '132b4224': 'facade bands, garage columns and cores, ramp portal: washed-out grey',
    '35cda3d7': 'ribbed ramp: washed-out grey',
    '373ba58b': 'basement floors: washed-out grey',
    '42ddf438': 'polygon pavers and slabs: grain, grey',
    '44e7e491': 'ground decals: grime blotches',
    '5a6eadb3': 'parking lane: washed-out grey',
    '5da8e9f1': 'diamond pavers: grain, grey',
    '90de3fa1': 'basket-weave pavers: grain, grey',
    '9e0288c2': 'wall and ramp streaks: grime',
    'a77a840a': 'worn diamond pavers: speckle, mixed hues',
    'ac32aeda': 'earth rubble: grime blotches',
    'af5d547d': 'garage column hazard bands: speckle, grime',
    'bc1dc4ce': 'earth gravel: speckle, mixed hues',
    'c19273e0': 'worn polygon pavers: speckle, grain',
    'c94682bc': 'garage soffit: washed-out grey',
    'cd611686': 'stone cladding: speckle, mixed hues',
    'dc8a85b1': 'garage and road lines: speckle',
    # the extension and its props
    '4d0ce9ae': 'cracked pours, rubble: washed-out grey',
    '65e8bd7f': 'topsoil, planter soil: speckle, mixed hues',
    '8022a3e5': 'corridor floor, fence blocks, garage ramp: mixed hues, grey',
    'd905e1b5': 'facade render, footing pours, copings, sills: washed-out grey',
    'dee912b9': 'site containers, trench sheets: rust speckle, grey',
    'f27dd70b': 'facade and garden brick, brick rubble: speckle, grime, mixed hues',
    # props placed on the map
    '129bae27': 'brick stacks: speckle, grime',
    '9506e3d1': 'shed shiplap: speckle, mixed hues',
    'f0abc701': 'shed roof felt with lichen: washed-out grey',
    '29be0aca': 'duffel bag atlas: grime, muted',
    'd1cc9287': 'site fence hoarding tarps: blue to the concept\'s teal (review 2026-10-13)',
    'c7c7e45b': 'backpack atlas: grime, muted',
    # vehicles (the camps' looted cars, the site plant): UV atlases, graded inside their islands only
    '02043c23': 'city car (open)', '11a92993': 'burnt car', '19d17687': 'SUV red', '1a4f955c': 'estate car (open)',
    '1d160a78': 'SUV clay', '25d46f68': 'mixer truck', '28557ade': 'bulldozer', '31b16397': 'sedan sage',
    '37752410': 'sedan graphite', '5f8cdaeb': 'pickup sage', '73401a59': 'sedan slate', '750d783f': 'city car',
    '78a7d37d': 'pickup cream', '984d5551': 'pickup slate', '98f1fdea': 'SUV cream', '9fc149b2': 'telehandler',
    'a1eefc1d': 'SUV', 'a98cc422': 'moving truck', 'beadaa99': 'city car (open, b)', 'c0dfd186': 'SUV slate',
    'c801a201': 'site dumper', 'e2a53cff': 'panel van sage', 'e8c031c8': 'panel van clay', 'f092e451': 'SUV (open)',
    'f49f7d36': 'car (boot open)', 'f8d25f1d': 'excavator',
}
# Looked at and left as they are (they fit, or are flat neutral materials, or the game draws something else there):
SHOWHOME_FULL_LEFT = {
    '002a5009': 'foliage proxy: the game draws the hedge material there',
    '08166e1c': 'kit tree atlas: clean painted greens', 'bf27bb44': 'kit tree leaves: clean painted greens',
    '13114f32': 'rug (sage): a clean pattern', '969a1a42': 'rug (oak): a clean pattern',
    'b90ca5df': 'rug (slate): a clean pattern', '6d9ffd4d': 'blue tarp, fringe, canvas: flat and bright',
'616ef69c': 'scaffold netting: clean green mesh',
    '29bdb175': 'bronze and steel: neutral metal', '83a16c21': 'graphite: neutral', '977a2bc7': 'case polymer: neutral',
    'bfe84cad': 'ammo-can steel: neutral', 'e4b26260': 'grips: neutral', '476c6cb5': 'fence feet: black rubber',
    'b3b071f9': 'cognac leather: clean', '76fcad5d': 'bay and floor digits: white paint',
    '07576732': 'earth dirt: clean painted (fits)', '3114a9fc': 'earth clay: clean painted (fits)',
    '55ba471c': 'earth mud: clean painted (fits)', 'bd619b03': 'boarding: fits', '6a6c05d3': 'deck and doors: fits',
}


def showhome_full_targets():
    d = ASSETS / 'maps/showhome_v3/textures'
    out = []
    for prefix in SHOWHOME_FULL:
        hits = sorted(p for p in d.glob(f'{prefix}*') if p.suffix in ('.png', '.jpg'))
        assert len(hits) == 1, f'{prefix}: {hits}'
        out.append(f'maps/showhome_v3/textures/{hits[0].name}')
    return sorted(out)


def worksite_targets(use):
    """Base-colour images that only the Showhome v3 extension uses (the worksite, the basement parking, the
    finished blocks), never the core houses or a catalog prop, and not drawn by the ground arrays."""
    out = []
    for img, rows in use.items():
        if 'showhome_v3/textures/' not in img:
            continue
        glbs = {g for g, _, _ in rows}
        if glbs != {'maps/showhome_v3/extension/extension.glb'}:
            continue
        drawn = [(m, s) for _, m, s in rows if s == 'base' and not _ground_blend(m)]
        if drawn and all(s == 'base' for _, _, s in rows):
            out.append(img)
    return sorted(out)


# The greybox grid (a blockout helper) and the 64 px colour palette (exact swatch colours) stay as they are.
SKIP_EXTRACTION = {'greybox_grid.png', 'plant_palette.png'}
# The terrain families repainted with Krea2 (tools/style_pass/krea_terrain.py): their vibrant copies, normals
# included, come from there, never from the grade.
KREA_TERRAIN = {'meadow', 'wheat_rows', 'maize_rows', 'ploughed', 'forest_floor', 'riprap'}
# The terrain's other families (extraction terrain.json) and the tree kit's textures (extraction/trees.rs).
EXTRA_TERRAIN = ['dirt', 'yard']
FOLIAGE = ['tree_atlas', 'tree_leaves', 'tree_impostors']
# Vibrant copies another tool owns: the tree kit's (assets/maps/extraction/src/vibrant_trees.py and the vibrant kit
# build put its leaf sheet, normals, bark atlas and impostors into textures_vibrant/ under the original names).
# The grade never writes, regrades or prunes these.
OWNED_ELSEWHERE = {'tree_atlas', 'tree_leaves', 'tree_leaves_normal', 'tree_impostors', 'tree_impostors_normal'}


def extraction_targets(use):
    """The whole extraction map (DIRECTION_LOG 31, scope widened 2026-10-12): every colour texture of its static kit
    (the treatment plant and container park M_X_P*, the self storage M_X_S*, roads, kerbs, farms and fill) and its dirt
    and yard terrain. Not the tree kit (OWNED_ELSEWHERE) nor the Krea2 terrain (krea_terrain.py). Showhome v3 in its
    slot stays as it is (the reference)."""
    out = set()
    for img, rows in use.items():
        if not img.startswith('maps/extraction/textures/') or not is_colour_name(img):
            continue
        if any(s == 'base' for _, _, s in rows) and img.split('/')[-1] not in SKIP_EXTRACTION \
                and img.split('/')[-1][:-4] not in OWNED_ELSEWHERE:
            out.add(img)
    for n in EXTRA_TERRAIN:
        if (ASSETS / f'maps/extraction/textures/{n}.png').is_file():
            out.add(f'maps/extraction/textures/{n}.png')
    return sorted(out)


def extraction_sites(use):
    """The plant, container park and self storage only (the first scope, kept for the measurements)."""
    return [img for img in extraction_targets(use)
            if any(m.startswith(('M_X_P', 'M_X_S')) for _, m, s in use.get(img, []) if s == 'base')]


def krea_terrain():
    return [f'maps/extraction/textures/{n}.png' for n in sorted(KREA_TERRAIN)]


# Rebuilt with the kit's own builder from clean Krea2 raws (tools/style_pass/krea_wervik.py, review 2026-10-13: the
# painted and whitewashed facades' blotches, the grey church stone and the grey cobbles): grade.py leaves them alone.
WERVIK_REBUILT = {'wv_brick_painted_white', 'wv_brick_painted_bone', 'wv_brick_painted_sage',
                  'wv_brick_painted_bone_peeling', 'wv_render_spalled', 'wv_stone_plinth'}
WERVIK_REBUILT_LAYERS = {'wv_setts_rows', 'wv_setts_rows_weedy', 'wv_setts_fan'}


def wervik_targets():
    d = ASSETS / 'maps/wervik/textures'
    return sorted(f'maps/wervik/textures/{p.name}' for p in d.glob('wv_*.png') if is_colour_name(p.name))


def wervik_array_layers():
    info = json.loads((ASSETS / 'maps/wervik/ground_arrays/arrays.json').read_text(encoding='utf-8'))
    return sorted(((n, e['index']) for n, e in info['materials'].items()), key=lambda x: x[1]), info['colour_rows']


def showhome_array_layers():
    info = json.loads((ASSETS / 'maps/showhome/ground_arrays/arrays.json').read_text(encoding='utf-8'))
    return sorted(((n, e['index']) for n, e in info['materials'].items()), key=lambda x: x[1]), info['colour_rows']


def vibrant_path(asset_path):
    folder, name = asset_path.rsplit('/', 1)
    return f'{VIBRANT_DIRS[folder]}/{name}'
