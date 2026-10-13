"""Every texture the Showhome v3 FULL map (`showhome_full`) shows, where it is used, and how it measures against the
core's best materials (the reference: the homes, the gardens, the playground).

  python tools/style_pass/fullmap.py            # writes art/briefs/style_pass/fullmap_inventory.json (+ a table)

The full map is the core kit (houses.glb, ground.glb), the extension (extension/extension.glb: the extension homes,
the apartment blocks and finished flats, the worksite yards, pits and earthworks, the basement, parking and ramp)
and the catalog props both placement files place in the `all` and `extraction` modes (camps, cars, site props, fences,
kit trees ...), as vetf_sim::maps::showhome_v3::load_with_placements loads them.
"""
import json
import re
import sys
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sets  # noqa: E402
import stylelib as sl  # noqa: E402

V3 = sets.ASSETS / 'maps/showhome_v3'
OUT = sets.ROOT / 'art/briefs/style_pass'
CORE_GLBS = ['maps/showhome_v3/houses.glb', 'maps/showhome_v3/ground.glb']
EXT_GLB = 'maps/showhome_v3/extension/extension.glb'
# the core's best props (part of the reference with the homes and gardens)
REFERENCE_PROPS = {'playground_set'}


def placements(path):
    """(prop_id, mode) of every instance in a placements file (.json or .ron)."""
    text = path.read_text(encoding='utf-8')
    if path.suffix == '.json':
        return [(r['prop_id'], r.get('mode', 'all')) for r in json.loads(text)['instances']]
    out = []
    for m in re.finditer(r'prop_id:\s*"([^"]+)"(.*?)\)', text, re.S):
        mode = re.search(r'mode:\s*"([^"]+)"', m.group(2))
        out.append((m.group(1), mode.group(1) if mode else 'all'))
    return out


def first(folder, names):
    for n in names:
        if (folder / n).is_file():
            return folder / n
    raise FileNotFoundError(folder)


def full_map_props():
    core = first(V3, ['placements.editor.ron', 'placements.reference.json', 'placements.proposed.ron',
                      'placements.ron'])
    ext = first(V3 / 'extension', ['placements.reference.json', 'placements.generated.json',
                                   'placements.proposed.ron'])
    props = defaultdict(lambda: [0, 0])
    for i, path in enumerate((core, ext)):
        for pid, mode in placements(path):
            if mode in ('all', 'extraction'):
                props[pid][i] += 1
    return dict(props), (core, ext)


def inventory():
    catalog = {p['id']: p for p in json.loads((sets.ASSETS / 'props/catalog.json').read_text(encoding='utf-8'))['props']}
    props, sources = full_map_props()
    use = defaultdict(list)  # image -> [(where, glb, material, slot)]
    glbs = [(g, 'core') for g in CORE_GLBS] + [(EXT_GLB, 'extension')]
    for pid in sorted(props):
        if pid not in catalog:
            continue
        where = 'reference_prop' if pid in REFERENCE_PROPS else 'prop'
        glbs.append((catalog[pid]['glb'], where))
    for glb, where in glbs:
        try:
            rows = sets.material_images(sets.ASSETS / glb)
        except FileNotFoundError:
            continue
        for mat, slot, img in rows:
            use[img].append((where, glb, mat, slot))
    return use, props, sources


def _measure(job):
    img, tints = job
    rgb, alpha = sl.load(sets.ASSETS / img, max_side=512)
    out = []
    for t in tints:
        x = sl.linear_to_srgb(sl.srgb_to_linear(rgb) * np.asarray(t, np.float32)) if t is not None else rgb
        out.append(sl.metrics(x, alpha))
    return out


def measure(use):
    """Effective metrics per base-colour image: one row per (glb, material, tint)."""
    jobs, labels = [], []
    for img, rows in sorted(use.items()):
        if not any(s == 'base' for _, _, _, s in rows) or not (sets.ASSETS / img).is_file():
            continue
        tints = []
        for g in sorted({g for _, g, _, s in rows if s == 'base'}):
            for label, i, tint in sets.effective_samples(g, {img}):
                tints.append(tint)
        uniq = []
        for t in tints:
            if not any(np.allclose(t, u, atol=0.03) for u in uniq):
                uniq.append(t)
        jobs.append((img, uniq[:4] or [None]))
        labels.append(img)
    with ProcessPoolExecutor(max_workers=16) as ex:
        res = list(ex.map(_measure, jobs, chunksize=2))
    return dict(zip(labels, res))


def off_style(ms):
    """Why a texture reads off next to the reference (empty: it fits). Thresholds from MEASURE.md: the reference has
    chroma noise 0.04-0.09, hue sd 1-4 degrees, fine 0.03-1.5 (wood up to 2.4); greys there are tinted 1.6-3.5."""
    why = set()
    for m in ms:
        if m['cnoise'] > 0.25:
            why.add('colour speckle')
        if m['hue_sd'] > 12 and m['chroma'] > 0.8:
            why.add('mixed hues')
        if m['fine'] > 2.0:
            why.add('photo grain')
        if m['macro'] > 3.5 and m['Lsd'] > 6:
            why.add('grime blotches')
        if m['chroma'] < 1.0 and 25 < m['L50'] < 92:
            why.add('washed-out grey')
    return sorted(why)


def write_md(rows):
    by = {r['image'].split('/')[-1][:8]: r for r in rows}
    md = ['# Showhome v3 FULL map: the texture review', '',
          'Every base-colour image the full map (`showhome_full`) shows, from `tools/style_pass/fullmap.py`',
          '(`fullmap_inventory.json`), then looked at one by one. The reference is the core: its homes and gardens and',
          'the playground; none of their images gets a copy. Swatches: `swatches_worksite.jpg` (original | vibrant).', '',
          f'{len(rows)} images: {sum(1 for r in rows if "core" in r["where"] or "reference_prop" in r["where"])} '
          f'are the core\'s or the playground\'s (the reference, unchanged), {len(sets.SHOWHOME_FULL)} get a vibrant '
          'copy, the rest stay as they are.', '',
          '## Changed (a vibrant copy in maps/showhome_v3/textures_vibrant/)', '',
          '| image | used by | why |', '|---|---|---|']
    for k, why in sets.SHOWHOME_FULL.items():
        r = by.get(k, {})
        mats = ', '.join(r.get('materials', [])[:3])
        md.append(f'| {k} | {mats} | {why} |')
    md += ['', '## Looked at and left as they are', '', '| image | used by | why |', '|---|---|---|']
    for k, why in sets.SHOWHOME_FULL_LEFT.items():
        r = by.get(k, {})
        md.append(f'| {k} | {", ".join(r.get("materials", [])[:3])} | {why} |')
    md += ['', '## The concept palette (review 2026-10-13)', '',
           'The first grade matched the Showhome\'s numbers but read grey on screen. The worksite\'s structural greys now',
           'each take a concept colour, value contrast kept (grade.py `worksite` overrides): warm sand render, pours and',
           'polygon pavers; terracotta facade bands, garage columns and the ribbed ramp; sage basement walls, corridors',
           'and basket pavers; teal parking lanes, site containers and hoarding tarps; warm clay diamond pavers.', '',
           'Surfaces whose colour is a glTF factor over a shared neutral texture take a VIBRANT factor by material name',
           '(look.ron `material_colours`, the game\'s texture_style.rs):', '', '| material | VIBRANT factor (linear) |',
           '|---|---|']
    import re
    look = (sets.ASSETS / 'data/look.ron').read_text(encoding='utf-8')
    for m in re.finditer(r'"([A-Za-z0-9_]+)"\s*:\s*\(([^)]*)\)', look):
        md.append(f'| {m.group(1)} | {m.group(2).strip()} |')
    md += ['', 'Every other image the extension and the props use measured in style (clean painted colour, one hue, no',
           'speckle) and stays; the ground-blend surfaces (`M_GND_*`) are drawn from the Showhome ground arrays, which',
           'are the reference too.', '']
    (OUT / 'SHOWHOME_FULL.md').write_text('\n'.join(md), encoding='utf-8', newline='\n')


def main():
    use, props, sources = inventory()
    ms = measure(use)
    rows = []
    for img, m in ms.items():
        wh = sorted({w for w, _, _, _ in use[img]})
        mats = sorted({mat for _, _, mat, s in use[img] if s == 'base'})
        glbs = sorted({g.split('/')[-2] if g.startswith('props/') else g.split('/')[-1] for _, g, _, s in use[img]})
        rows.append(dict(image=img, where=wh, materials=mats, glbs=glbs, off=off_style(m),
                         chroma=round(float(np.median([x['chroma'] for x in m])), 2),
                         cnoise=round(max(x['cnoise'] for x in m), 2), hue_sd=round(max(x['hue_sd'] for x in m), 1),
                         fine=round(max(x['fine'] for x in m), 2), macro=round(max(x['macro'] for x in m), 2),
                         L50=round(float(np.median([x['L50'] for x in m])), 1)))
    doc = dict(sources=[str(s.relative_to(sets.ROOT)).replace('\\', '/') for s in sources],
               props={k: v for k, v in sorted(props.items())}, images=sorted(rows, key=lambda r: r['image']))
    (OUT / 'fullmap_inventory.json').write_text(json.dumps(doc, indent=1) + '\n', encoding='utf-8')
    write_md(rows)
    n_off = sum(1 for r in rows if r['off'])
    print(f'{len(props)} props, {len(rows)} base-colour images, {n_off} off-style')
    by = defaultdict(int)
    for r in rows:
        by[(tuple(r['where']), bool(r['off']))] += 1
    for k, v in sorted(by.items()):
        print(' ', k, v)


if __name__ == '__main__':
    main()
