"""Stage the Wervik maps into the game: WERVIK (TEST) into game/assets/maps/wervik/, WERVIK TOWN into
game/assets/maps/wervik_town/. Both use the town kit's family textures, staged once in maps/wervik/textures/.

  python assets/maps/wervik/deploy.py [--no-arrays]        # WERVIK (TEST), after test_map/build_test_map.py
  python assets/maps/wervik/deploy.py --town               # WERVIK TOWN, after town/build_town.py --render

It
  - copies the map's GLBs, pointing their images at the kit's family PNGs in maps/wervik/textures/ (copied there, only
    those the GLBs use; the town's GLBs refer to them as ../wervik/textures/) and their material extras'
    height_source at maps/wervik/textures/<family>_height.png (copied too: the game's kit depth reads them);
  - marks the ground families' materials in ground.glb (the kit's road families, and the town's lawns and gravel
    beds) with the ground-blend contract (showhome_ground_blend: base layer, repeat, surface class) and drops their
    textures: the ground shader samples them from the packed arrays (maps/wervik/ground_arrays/);
  - (WERVIK (TEST)) packs those ground arrays (the kit's road families plus the shader's overlay layers, PNG16 heights
    bit-exact) with the kit's pack_ground_arrays.py --overlays, and copies the kit's texture manifest
    (textures/manifest.json, which the game's kit depth loader compiles in);
  - copies collision.json, placements.json, layout.json (and the town's terrain.json + terrain.bin), and makes the
    map card (thumbnail.jpg, 400 x 225 like the ship console's other cards) from the render;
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
SHOWHOME_TEX = ROOT / 'assets/maps/showhome/textures/v2'
ASSETS = ROOT / 'game/assets'
TEXDEST = ASSETS / 'maps/wervik/textures'
sys.path.insert(0, str(ROOT / 'assets/maps/showhome_v3'))
from gltf_shared import read, save  # noqa: E402

TOWN = '--town' in sys.argv
BUILD = HERE / ('town' if TOWN else 'test_map') / 'out'
DEST = ASSETS / ('maps/wervik_town' if TOWN else 'maps/wervik')
SCENES = (['houses_lod0.glb', 'houses_lod1.glb', 'houses_lod2.glb', 'landmarks.glb', 'ground.glb'] if TOWN
          else ['houses.glb', 'ground.glb'])
CARD = (400, 225)   # the map card, as the ship console's ui/maps/*.jpg
FAMILIES = json.loads((TEX / 'manifest.json').read_text(encoding='utf-8'))['materials']
# The ground families the ground shader draws from the arrays (the kit's road families: the decal atlas stays an
# ordinary alpha material), and the arrays' overlay layers the town uses for its lawns and gravel beds.
GROUND = {n for n, e in FAMILIES.items() if e['group'] == 'roads' and not e.get('alpha')}
OVERLAYS = {'grass_verge_weeds': ('lawn', 2.0), 'gravel': ('earth', 2.0)}


def asset_rel(p):
    return Path(p).resolve().relative_to(ASSETS.resolve()).as_posix()


def stage_texture(name):
    src = TEX / name
    assert src.is_file(), f'{name} is not a kit texture'
    dst = TEXDEST / name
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


def blend_contract(m, fam, repeat, surface):
    """The ground shader draws the material from the arrays: no textures, no kit depth, the blend contract."""
    e = m.setdefault('extras', {})
    m.pop('normalTexture', None)
    m.pop('occlusionTexture', None)
    pbr = m.setdefault('pbrMetallicRoughness', {})
    pbr.pop('baseColorTexture', None)
    pbr.pop('metallicRoughnessTexture', None)
    e.pop('height_source', None)
    e['showhome_ground_blend'] = json.dumps(dict(base_texture=fam, base_repeat_m=repeat, surface_class=surface))


def stage_glb(name, ground):
    j, buf = read(BUILD / name)
    for m in j.get('materials', []):
        e = m.setdefault('extras', {})
        fam = e.get('texture_family')
        if ground and fam in GROUND:
            blend_contract(m, fam, FAMILIES[fam]['repeat_m'], 'hard')
            continue
        if ground and fam in OVERLAYS:
            blend_contract(m, fam, OVERLAYS[fam][1], OVERLAYS[fam][0])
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
        dst = stage_texture(src.name)
        im['uri'] = Path(__import__('os').path.relpath(dst, DEST)).as_posix()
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
    extra = ['terrain.json', 'terrain.bin'] if TOWN else []
    for name in SCENES + ['collision.json', 'placements.json', 'layout.json'] + extra:
        assert (BUILD / name).is_file(), f'build the map first: {BUILD.relative_to(ROOT)}/{name} is missing'
    DEST.mkdir(parents=True, exist_ok=True)
    staged = {name: stage_glb(name, ground=name == 'ground.glb') for name in SCENES}
    ground = staged['ground.glb']
    blend = [m['name'] for m in ground['materials'] if 'showhome_ground_blend' in m.get('extras', {})]
    assert blend, 'no ground-blend materials in ground.glb'
    for name in ['collision.json', 'placements.json', 'layout.json'] + extra:
        shutil.copy2(BUILD / name, DEST / name)
    doc = json.loads((BUILD / 'placements.json').read_text(encoding='utf-8'))
    check_placements(doc)
    layout = json.loads((BUILD / 'layout.json').read_text(encoding='utf-8'))
    TEXDEST.mkdir(parents=True, exist_ok=True)
    shutil.copy2(TEX / 'manifest.json', TEXDEST / 'manifest.json')
    assert (BUILD / 'thumbnail.png').is_file(), 'render the map card first (--render)'
    from PIL import Image
    with Image.open(BUILD / 'thumbnail.png') as im:
        im.convert('RGB').resize(CARD, Image.LANCZOS).save(DEST / 'thumbnail.jpg', quality=90, optimize=True)
    arrays_dir = ASSETS / 'maps/wervik/ground_arrays'
    if not TOWN and '--no-arrays' not in sys.argv:
        subprocess.run([sys.executable, str(KIT / '_src/pack_ground_arrays.py'), '--out', str(arrays_dir),
                        '--overlays'], check=True)
    arrays = json.loads((arrays_dir / 'arrays.json').read_text(encoding='utf-8'))['materials']
    missing = sorted((GROUND | set(OVERLAYS)) - set(arrays))
    assert not missing, f'ground families missing from the arrays: {missing}'
    if TOWN:
        sl = layout['slice']
        bounds = [min(p[0] for p in sl), min(p[1] for p in sl), max(p[0] for p in sl), max(p[1] for p in sl)]
        src = 'assets/maps/wervik/town/plan_town.py + build_town.py; staged by assets/maps/wervik/deploy.py --town'
    else:
        bounds = layout['bounds']
        src = 'assets/maps/wervik/test_map/build_test_map.py; staged by assets/maps/wervik/deploy.py'
    manifest = dict(
        map_id=layout['map_id'], title=layout['title'], frame=layout['frame'], origin=layout['origin'],
        note=layout['note'], kit_scenes=SCENES, collision='collision.json',
        placements='placements.json', layout='layout.json', thumbnail='thumbnail.jpg',
        texture_manifest='../wervik/textures/manifest.json' if TOWN else 'textures/manifest.json',
        ground_arrays='../wervik/ground_arrays/arrays.json' if TOWN else 'ground_arrays/arrays.json',
        play_bounds_design=bounds, ceiling_m=layout['ceiling'], kill_z=layout['kill_z'], source=src)
    if TOWN:
        manifest['terrain'] = 'terrain.json'
        manifest['lod'] = layout['lod']
    (DEST / 'map_manifest.json').write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf-8')
    for scene in manifest['kit_scenes']:
        j, _ = read(DEST / scene)
        for im in j.get('images', []):
            assert (DEST / im['uri']).resolve().is_file(), f'{scene}: {im["uri"]} is missing'
        for m in j.get('materials', []):
            h = m.get('extras', {}).get('height_source')
            assert h is None or (ASSETS / h).is_file(), f'{scene}: {h} is missing'
    used = sorted(p.name for p in TEXDEST.glob('*.png'))
    print(f'STAGED {DEST}: {sum(len(j.get("materials", [])) for j in staged.values())} materials in '
          f'{len(SCENES)} scenes, {len(blend)} on the ground arrays, {len(used)} texture files in maps/wervik/textures, '
          f'{len(doc["instances"])} props, {len(doc["spawns"])} spawns', flush=True)


if __name__ == '__main__':
    main()
