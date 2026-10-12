"""Measure the style of the reference textures (Showhome v3, the playground props, the concept art) and of the
off-style families (Wervik, the worksite, the extraction sites), before and after the vibrant grade.

  python tools/style_pass/measure.py            # writes art/briefs/style_pass/measure.json (+ prints the table)

A texture is measured as the material shows it (its effective albedo): the image times the glTF baseColorFactor
and each common vertex colour. The Showhome paints neutral, clean textures with vertex colours (its cladding:
[0.60, 0.37, 0.19] on average) and the playground props tint flat textures with their factor, so the image alone
would read grey. The render sets measure whole player-height frames from the maps' own Blender review renders.
Every number in the table is a median over the set; see stylelib.metrics for what each one is.
"""
import json
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sets  # noqa: E402
import stylelib as sl  # noqa: E402

OUT = sets.ROOT / 'art/briefs/style_pass'

RENDERS = {
    'render_showhome': ['assets/maps/showhome_v3/renders/' + n for n in
                        ('street.png', 'front_garden.png', 'garden.png', 'terrace.png', 'roadside_gardens.png',
                         'houses_garden_windows.png')],
    'render_wervik': ['assets/maps/wervik/town/_preview/' + n for n in
                      ('town_leiestraat.png', 'town_market_square.png', 'town_church_square.png', 'town_bridge.png',
                       'town_town_hall_square.png')] +
                     ['assets/maps/wervik/test_map/_preview/' + n for n in ('test_map_street.png', 'test_map_lane.png',
                                                                            'test_map_square.png')],
    'render_worksite': ['assets/maps/showhome_v3/extension/renders/' + n for n in
                        ('worksite_ground.png', 'parking_basement.png', 'foundation_stage.png', 'gravel_tracks.png',
                         'courtyard.png', 'ramp_access.png')],
    'render_extraction': ['assets/maps/extraction/renders/' + n for n in
                          ('extraction_cp_bays.jpg', 'extraction_cp_courtyard.jpg', 'extraction_cp_gate.jpg',
                           'extraction_cp_lane.jpg', 'extraction_plant_basin.jpg', 'extraction_plant_gate.jpg',
                           'extraction_plant_pump.jpg', 'extraction_plant_tanks.jpg', 'extraction_storage_aisle.jpg',
                           'extraction_storage_block.jpg', 'extraction_storage_gate.jpg')],
}


def _measure(job):
    kind, arg = job
    if kind == 'layer':
        from PIL import Image
        path, index, rows = arg
        im = Image.open(path)
        w, h = im.size
        lh = h // rows
        rgb = np.asarray(im.crop((0, index * lh, w, (index + 1) * lh)).convert('RGB'), np.float32) / 255.0
        return sl.metrics(rgb)
    path, tint = arg
    rgb, alpha = sl.load(path, max_side=1024)
    if tint is not None:
        rgb = sl.linear_to_srgb(sl.srgb_to_linear(rgb) * np.asarray(tint, np.float32))
    return sl.metrics(rgb, alpha)


def _eff(glbs, images, root=sets.ASSETS, swap=None):
    rows = []
    seen = set()
    for g in glbs:
        for label, img, tint in sets.effective_samples(g, set(images)):
            key = (img, tuple(round(t, 3) for t in tint))
            if key in seen:
                continue
            seen.add(key)
            path = root / (swap(img) if swap else img)
            if path.is_file():
                rows.append((label, ('file', (path, tint))))
    return rows


def full_map_glbs():
    """The extension and every catalog prop the full map places (fullmap.py), for the full-map family."""
    import fullmap
    cat = {p['id']: p for p in json.loads((sets.ASSETS / 'props/catalog.json').read_text(encoding='utf-8'))['props']}
    props, _ = fullmap.full_map_props()
    return [fullmap.EXT_GLB] + sorted({cat[p]['glb'] for p in props if p in cat})


def collect():
    use = sets.usage()
    ref = sets.reference_sets(use)
    jobs = {}
    jobs['showhome_v3'] = _eff(['maps/showhome_v3/houses.glb', 'maps/showhome_v3/ground.glb'], ref['showhome_v3'])
    sh_layers, sh_rows = sets.showhome_array_layers()
    sh_core = {'asphalt', 'paving_slabs', 'grass_lawn', 'garden_soil', 'concrete_smooth', 'kerb_concrete',
               'bark_mulch', 'edging_strip'}
    sh_arr = sets.ASSETS / 'maps/showhome/ground_arrays/albedo_array.png'
    jobs['showhome_ground'] = [(n, ('layer', (sh_arr, i, sh_rows))) for n, i in sh_layers if n in sh_core]
    jobs['playground'] = _eff(['props/garden/playground_set/playground_set.glb'], ref['playground'])
    jobs['concept'] = [(p, ('file', (sets.ROOT / p, None))) for p in sets.CONCEPTS if (sets.ROOT / p).is_file()]
    for name, files in RENDERS.items():
        jobs[name] = [(p, ('file', (sets.ROOT / p, None))) for p in files if (sets.ROOT / p).is_file()]
    targets = {
        'wervik': (['maps/wervik/houses.glb', 'maps/wervik/ground.glb', 'maps/wervik_town/houses_lod0.glb',
                    'maps/wervik_town/landmarks.glb', 'maps/wervik_town/ground.glb'], sets.wervik_targets()),
        'showhome_full': (full_map_glbs(), sets.showhome_full_targets()),
        'extraction_sites': (['maps/extraction/kit/static.glb'], sets.extraction_sites(use)),
        'extraction_kit': (['maps/extraction/kit/static.glb'], [i for i in sets.extraction_targets(use)
                                                                 if i not in set(sets.extraction_sites(use))]),
    }
    for name, (glbs, images) in targets.items():
        jobs[name] = _eff(glbs, images)
        vib = _eff(glbs, images, swap=sets.vibrant_path)
        if vib:
            jobs[name + '.vibrant'] = vib
    # the extraction terrain as drawn: each family's texture times each of its land-cover classes' tints
    terrain = json.loads((sets.ASSETS / 'maps/extraction/terrain/terrain.json').read_text(encoding='utf-8'))
    fam_tex = {f['id']: f['texture'] for f in terrain['families']}
    for suffix, folder in (('', 'textures'), ('.vibrant', 'textures_vibrant')):
        rows = []
        for c in terrain['classes']:
            tex = sets.ASSETS / f'maps/extraction/{folder}/{fam_tex[c["family"]]}.png'
            if tex.is_file():
                rows.append((f'{fam_tex[c["family"]]}@{c["name"]}', ('file', (tex, c['tint']))))
        jobs['extraction_terrain' + suffix] = rows
    wv_layers, wv_rows = sets.wervik_array_layers()
    wv_arr = sets.ASSETS / 'maps/wervik/ground_arrays/albedo_array.png'
    jobs['wervik_ground'] = [(n, ('layer', (wv_arr, i, wv_rows))) for n, i in wv_layers]
    vib_arr = sets.ASSETS / 'maps/wervik/ground_arrays_vibrant/albedo_array.png'
    if vib_arr.is_file():
        jobs['wervik_ground.vibrant'] = [(n, ('layer', (vib_arr, i, wv_rows))) for n, i in wv_layers]
    return jobs


def run(jobs):
    flat = [(s, label, job) for s, rows in jobs.items() for label, job in rows]
    with ProcessPoolExecutor(max_workers=16) as ex:
        res = list(ex.map(_measure, [j for _, _, j in flat], chunksize=2))
    out = {}
    for (s, label, _), m in zip(flat, res):
        out.setdefault(s, {})[label] = m
    return out


ORDER = ['showhome_v3', 'showhome_ground', 'playground', 'concept', 'wervik', 'wervik.vibrant', 'wervik_ground',
         'wervik_ground.vibrant', 'showhome_full', 'showhome_full.vibrant', 'extraction_terrain', 'extraction_terrain.vibrant',
         'extraction_kit', 'extraction_kit.vibrant', 'extraction_sites', 'extraction_sites.vibrant']
RENDER_ORDER = list(RENDERS)
COLS = [('sat', 'HSV sat', 2), ('chroma', 'chroma', 1), ('chroma_p90', 'chroma p90', 1), ('L5', 'L p5', 0),
        ('L50', 'L p50', 0), ('L95', 'L p95', 0), ('Lsd', 'L sd', 1), ('hue_sd', 'hue sd', 0),
        ('hue_bins', 'hue bins', 0), ('fine', 'fine', 2), ('mid', 'mid', 2), ('macro', 'macro', 2),
        ('cnoise', 'chroma noise', 2)]


def table(res, names):
    head = '| set | n | ' + ' | '.join(c[1] for c in COLS) + ' |'
    sep = '|---|---:|' + '---:|' * len(COLS)
    lines = [head, sep]
    for n in names:
        if n not in res:
            continue
        s = sl.summary(list(res[n].values()))
        lines.append(f'| {n} | {len(res[n])} | ' + ' | '.join(f'{s[k]:.{d}f}' for k, _, d in COLS) + ' |')
    return '\n'.join(lines)


def per_texture(res, name):
    if name not in res:
        return ''
    vib = res.get(name + '.vibrant', {})
    lines = ['| texture | chroma | vibrant | L p50 | vibrant | L sd | vibrant | fine | vibrant | macro | vibrant |',
             '|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|']
    for label, m in sorted(res[name].items()):
        v = vib.get(label)
        f = (lambda k, d: f'{v[k]:.{d}f}') if v else (lambda k, d: '')
        short = label.split('/')[-1].split('#')[0]
        lines.append(f'| {short} | {m["chroma"]:.1f} | {f("chroma", 1)} | {m["L50"]:.0f} | '
                     f'{f("L50", 0)} | {m["Lsd"]:.1f} | {f("Lsd", 1)} | {m["fine"]:.2f} | {f("fine", 2)} | '
                     f'{m["macro"]:.2f} | {f("macro", 2)} |')
    return '\n'.join(lines)


INTRO = """# Texture style pass: measurements

DIRECTION_LOG 31. The user: the Showhome (v3) and the playground props are the look; Wervik, parts of the worksite,
the container park, the treatment plant and then the whole extraction map are not ("highly saturated and colourful,
more cartoon"; later "a colourful land, a little futuristic, and fit the concept art"). These are the numbers behind
the vibrant grade (`tools/style_pass/grade.py`) and the Krea2 terrain (`tools/style_pass/krea_terrain.py`).

Made by `python tools/style_pass/measure.py` (raw numbers per texture in `measure.json`).

## How it is measured

- **Effective albedo.** A texture is measured as its material shows it: the image times the glTF baseColorFactor
  and each common vertex colour (Bevy multiplies COLOR_0 in). This matters: the Showhome paints neutral, clean
  textures with vertex colours (its fibre-cement cladding carries [0.60, 0.37, 0.19] on average), the playground props
  tint flat textures with their factor, and the extraction terrain multiplies each family by its land-cover class
  tint. Measured alone, those images read grey.
- **Concept** frames and **render** frames are whole images (lit, with sky), so their value spread is lighting; use
  them for colour energy, not for albedo targets. The render rows are the maps' own Blender review renders.
- All metrics at <= 1024 px, OKLab (L and chroma x 100), medians over the set:
  - **HSV sat / chroma / chroma p90**: how colourful;
  - **L p5 / p50 / p95, L sd**: value range and global contrast;
  - **hue sd, hue bins**: hue spread inside one texture (chroma-weighted circular SD; 30 degree bins >= 8 %);
  - **fine**: grain (L minus its 1.5 px blur); **mid**: shape detail (1.5 to 6 px: joints, seams, bricks);
    **macro**: blotches and stains (the 24 px blur's spread); **chroma noise**: colour speckle (a/b minus a 2 px blur).

"""

READING = """
## What the numbers say

- **The reference is clean colour on clean surfaces.** Showhome v3 and the playground: one hue per texture (hue sd
  1-4 degrees), almost no colour speckle (chroma noise 0.04-0.09), and flat painted areas (playground L sd 0.7, fine
  0.04). Their ground layers are nearly flat colour (fine 0.09, L sd 0.8): shape comes from the normal and height
  maps. The colour lives in the paint (vertex colours, factors): cladding chroma 5-11, the playground plastics 9.
- **Wervik** has the colour but not the cleanliness: chroma noise 0.45 (five times the Showhome's), hue sd 11 (setts
  70-80: blue, brown and green stones mixed), stains and soot (macro 2.2), and its ground layers carry far more grain
  than the Showhome's (fine 1.21 against 0.09). In the renders it reads duller (sat 0.18 against 0.28) and busier
  (hue sd 44 against 26).
- **The worksite** extension textures are grey and noisy-hued: chroma 0.7 (the Showhome's tinted concretes are
  1.6-3.5) with a random hue (hue sd 20), and blotchy (macro 2.5).
- **The extraction map** is pale and beige in its renders (sat 0.16, chroma 2.0 against the Showhome's 0.28 and 3.2).
  Its site textures are mostly clean already (many are Showhome v2 library copies) but untinted: in the Showhome a
  vertex colour paints them, here nothing does. Its terrain was deliberately desaturated (the meadow by 55 %) and its
  wheat was a procedural stand-in.

## What the vibrant set does (targets)

| metric | target | how |
|---|---|---|
| chroma noise | <= 0.1 on surfaces (reference 0.04-0.09) | colour smoothed, hues pulled to the texture's 1-3 main hues |
| hue sd | <= 5 degrees (reference 1-4) | same; distinct features (a red brick in sage paint, moss on tiles) keep theirs |
| fine / macro | about half (walls), a third (ground) | grain, stains and blotches turned down; joints and seams kept |
| chroma | x 1.35-1.45, and greys at least 2-3 | a gain, and an even tint of the texture's own hue (warm greys, cool slate and steel) |
| value | p95 down a little, darks up a little | very light surfaces carry colour; gamma 0.95 |
| terrain | lush greens, golden wheat, rich earth | repainted with Krea2 (6 families, normals rebuilt from them) |
| full map | the concept palette, not grey | each structural grey its own hue (sand, terracotta, sage, teal), plus VIBRANT factors for factor-coloured materials (look.ron `material_colours`); see SHOWHOME_FULL.md |

Gains as finally set: Wervik x1.6 (greys at least 3.4), its ground x1.6, the full map's worksite x1.6 with the palette
floors (3.5-8.5), the extraction kit x1.6 (greys at least 3.8). The first pass (x1.3-1.45) matched the reference's
numbers but read timid on screen; the renders (sheet_*.jpg) are the judge.

"""


def write_md(res):
    vib = ['wervik', 'wervik_ground', 'showhome_full', 'extraction_terrain', 'extraction_kit', 'extraction_sites']
    md = INTRO
    md += '## Reference and off-style sets (original and vibrant)\n\n' + table(res, ORDER) + '\n\n'
    md += '## Whole frames: the maps\' review renders (originals)\n\n' + table(res, RENDER_ORDER) + '\n'
    md += READING
    md += '## Per texture (original, then vibrant)\n\n'
    for name in vib:
        md += f'### {name}\n\n' + per_texture(res, name) + '\n\n'
    (OUT / 'MEASURE.md').write_text(md, encoding='utf-8', newline='\n')


def main():
    res = run(collect())
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / 'measure.json').write_text(json.dumps(res, indent=1, sort_keys=True) + '\n', encoding='utf-8')
    write_md(res)
    print(table(res, ORDER))
    print()
    print(table(res, RENDER_ORDER))
    return res


if __name__ == '__main__':
    main()
