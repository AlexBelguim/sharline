"""Stage the Wervik town kit and the WERVIK (TEST) map into the game: game/assets/maps/wervik/.

  python assets/maps/wervik/deploy.py [--no-arrays]

Run after assets/maps/wervik/test_map/build_test_map.py (Blender). It
  - copies houses.glb and ground.glb, pointing their images at textures/<family>.png (copied from the kit's
    family PNGs, only those the GLBs use) and their material extras' height_source at
    maps/wervik/textures/<family>_height.png (copied too: the game's kit depth reads them);
  - marks the road families' materials in ground.glb with the ground-blend contract (showhome_ground_blend: base
    layer, repeat, surface class) and drops their textures: the ground shader samples them from the packed arrays;
  - packs the ground arrays (the kit's road families plus the shader's overlay layers, PNG16 heights bit-exact) into
    ground_arrays/ with the kit's pack_ground_arrays.py --overlays;
  - copies the kit's texture manifest (textures/manifest.json: repeat, relief, metalness per family; the game's
    kit depth loader compiles it in), collision.json, placements.json and layout.json, and makes the map card
    (thumbnail.jpg, 400 x 225 like the ship console's other cards) from the render;
  - writes map_manifest.json and checks that every file it names exists, every image resolves, and every catalog
    prop the placements use is in game/assets/props/catalog.json.
A build-mode placements.editor.ron in the destination is never touched.
"""
import json
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
KIT = HERE / 'kit'
TEX = KIT / 'textures'
BUILD = HERE / 'test_map' / 'out'
ASSETS = ROOT / 'game/assets'
DEST = ASSETS / 'maps/wervik'
sys.path.insert(0, str(ROOT / 'assets/maps/showhome_v3'))
from gltf_shared import read, save  # noqa: E402

CARD = (400, 225)   # the map card, as the ship console's ui/maps/*.jpg
FAMILIES = json.loads((TEX / 'manifest.json').read_text(encoding='utf-8'))['materials']
# The road families the ground shader draws from the arrays (the decal atlas stays an ordinary alpha material).
GROUND = {n for n, e in FAMILIES.items() if e['group'] == 'roads' and not e.get('alpha')}


def asset_rel(p):
    return Path(p).resolve().relative_to(ASSETS.resolve()).as_posix()


def stage_texture(name):
    src = TEX / name
    assert src.is_file(), f'{name} is not a kit texture'
    dst = DEST / 'textures' / name
    dst.parent.mkdir(parents=True, exist_ok=True)
    if not dst.exists() or dst.stat().st_size != src.stat().st_size or dst.read_bytes() != src.read_bytes():
        shutil.copy2(src, dst)
    return dst


def prune_textures(j):
    """Drop textures and images no material uses any more, renumbering the rest."""
    used = set()
    for m in j.get('materials', []):
        for slot in (m.get('normalTexture'), m.get('occlusionTexture'), m.get('emissiveTexture'),
                     m.get('pbrMetallicRoughness', {}).get('baseColorTexture'),
                     m.get('pbrMetallicRoughness', {}).get('metallicRoughnessTexture')):
            if slot:
                used.add(slot['index'])
    textures = j.get('textures', [])
    keep = [i for i in range(len(textures)) if i in used]
    remap = {old: new for new, old in enumerate(keep)}
    j['textures'] = [textures[i] for i in keep]
    for m in j.get('materials', []):
        for slot in (m.get('normalTexture'), m.get('occlusionTexture'), m.get('emissiveTexture'),
                     m.get('pbrMetallicRoughness', {}).get('baseColorTexture'),
                     m.get('pbrMetallicRoughness', {}).get('metallicRoughnessTexture')):
            if slot:
                slot['index'] = remap[slot['index']]
    images = j.get('images', [])
    used_images = sorted({t['source'] for t in j['textures']})
    iremap = {old: new for new, old in enumerate(used_images)}
    j['images'] = [images[i] for i in used_images]
    for t in j['textures']:
        t['source'] = iremap[t['source']]
    for key in ('textures', 'images', 'samplers'):
        if key in j and not j[key]:
            del j[key]


def stage_glb(name, ground):
    j, buf = read(BUILD / name)
    for m in j.get('materials', []):
        e = m.setdefault('extras', {})
        fam = e.get('texture_family')
        if ground and fam in GROUND:
            # The ground shader draws it from the arrays: no textures, no kit depth, the blend contract instead.
            m.pop('normalTexture', None)
            m.pop('occlusionTexture', None)
            pbr = m.setdefault('pbrMetallicRoughness', {})
            pbr.pop('baseColorTexture', None)
            pbr.pop('metallicRoughnessTexture', None)
            e.pop('height_source', None)
            e['showhome_ground_blend'] = json.dumps(dict(base_texture=fam, base_repeat_m=FAMILIES[fam]['repeat_m'],
                                                         surface_class='hard'))
            continue
        src = e.get('height_source')
        if src:
            p = Path(src)
            p = p if p.is_absolute() else ROOT / p
            assert p.is_file(), f'{m["name"]}: height {src} is missing'
            e['height_source'] = asset_rel(stage_texture(p.name))
    prune_textures(j)
    for im in j.get('images', []):
        src = (BUILD / im['uri']).resolve()
        assert src.parent == TEX.resolve(), f'{name}: image {im["uri"]} is not a kit texture'
        stage_texture(src.name)
        im['uri'] = f'textures/{src.name}'
    save(DEST / name, j, buf)
    return j


def check_placements(doc):
    catalog = {r['id']: r for r in json.loads((ASSETS / 'props/catalog.json').read_text(encoding='utf-8'))['props']}
    missing = sorted({r['prop_id'] for r in doc['instances']} - set(catalog))
    assert not missing, f'catalog props missing from the game: {missing}'
    for pid in sorted({r['prop_id'] for r in doc['instances']}):
        for key in ('glb', 'collision'):
            p = ASSETS / catalog[pid][key]
            assert p.is_file(), f'{pid}: {p} is missing'
        with open(ASSETS / catalog[pid]['glb'], 'rb') as f:
            assert f.read(4) == b'glTF', f'{pid}: its GLB is not a binary glTF (an LFS pointer?)'


def main():
    for name in ('houses.glb', 'ground.glb', 'collision.json', 'placements.json', 'layout.json'):
        assert (BUILD / name).is_file(), f'build the map first: test_map/out/{name} is missing'
    DEST.mkdir(parents=True, exist_ok=True)
    houses = stage_glb('houses.glb', ground=False)
    ground = stage_glb('ground.glb', ground=True)
    blend = [m['name'] for m in ground['materials'] if 'showhome_ground_blend' in m.get('extras', {})]
    assert blend, 'no ground-blend materials in ground.glb'
    for name in ('collision.json', 'placements.json', 'layout.json'):
        shutil.copy2(BUILD / name, DEST / name)
    doc = json.loads((BUILD / 'placements.json').read_text(encoding='utf-8'))
    check_placements(doc)
    layout = json.loads((BUILD / 'layout.json').read_text(encoding='utf-8'))
    (DEST / 'textures').mkdir(exist_ok=True)
    shutil.copy2(TEX / 'manifest.json', DEST / 'textures/manifest.json')
    assert (BUILD / 'thumbnail.png').is_file(), 'render the map card first (build_test_map.py --render)'
    from PIL import Image
    with Image.open(BUILD / 'thumbnail.png') as im:
        im.convert('RGB').resize(CARD, Image.LANCZOS).save(DEST / 'thumbnail.jpg', quality=90, optimize=True)
    if '--no-arrays' not in sys.argv:
        subprocess.run([sys.executable, str(KIT / '_src/pack_ground_arrays.py'), '--out', str(DEST / 'ground_arrays'),
                        '--overlays'], check=True)
    arrays = json.loads((DEST / 'ground_arrays/arrays.json').read_text(encoding='utf-8'))['materials']
    missing = sorted(GROUND - set(arrays))
    assert not missing, f'road families missing from the arrays: {missing}'
    manifest = dict(
        map_id=layout['map_id'], title=layout['title'], frame=layout['frame'], origin=layout['origin'],
        note=layout['note'], kit_scenes=['houses.glb', 'ground.glb'], collision='collision.json',
        placements='placements.json', layout='layout.json', thumbnail='thumbnail.jpg',
        texture_manifest='textures/manifest.json', ground_arrays='ground_arrays/arrays.json',
        play_bounds_design=layout['bounds'], ceiling_m=layout['ceiling'], kill_z=layout['kill_z'],
        source='assets/maps/wervik/test_map/build_test_map.py; staged by assets/maps/wervik/deploy.py')
    (DEST / 'map_manifest.json').write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf-8')
    for scene in manifest['kit_scenes']:
        j, _ = read(DEST / scene)
        for im in j.get('images', []):
            assert (DEST / im['uri']).is_file(), f'{scene}: {im["uri"]} is missing'
        for m in j.get('materials', []):
            h = m.get('extras', {}).get('height_source')
            assert h is None or (ASSETS / h).is_file(), f'{scene}: {h} is missing'
    used = sorted(p.name for p in (DEST / 'textures').glob('*.png'))
    print(f'STAGED {DEST}: {len(houses.get("materials", []))} + {len(ground.get("materials", []))} materials, '
          f'{len(blend)} on the ground arrays, {len(used)} texture files, {len(doc["instances"])} props, '
          f'{len(doc["spawns"])} spawns', flush=True)


if __name__ == '__main__':
    main()
