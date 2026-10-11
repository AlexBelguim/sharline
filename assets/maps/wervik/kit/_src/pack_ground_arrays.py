"""Pack the Wervik ground families into the Showhome ground-array format (showhome_ground.wgsl / showhome_ground.rs).

  python assets/maps/wervik/kit/_src/pack_ground_arrays.py --out <dir> [--overlays]

Same layout as assets/maps/showhome/_src/pack_ground_arrays.py: albedo / normal / orm as vertical RGBA strips of
1024 x 1024 layers (reinterpreted by Bevy's array_layout), height as one 16-bit strip with the 32 m macro mask as its
last layer, and arrays.json with each layer's index, repeat_m and height_range_m. Heights are copied bit-exact.

--overlays appends the Showhome v2 families the ground shader blends over every base layer through the vertex-colour
masks (worn dirt, gravel, weedy verge, sand spill, mud tracks: showhome_ground.rs `params`), so the arrays are complete
on their own: a Wervik map loads these arrays instead of Showhome's. Nothing is written into game/ by default: the
map's deploy step chooses the destination (assets/maps/wervik/deploy.py).
"""
import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
TEX = HERE.parent / 'textures'
ROOT = HERE.parents[4]
V2 = ROOT / 'assets/maps/showhome/textures/v2'
MACRO = V2 / 'macro_ground.png'
SIZE = 1024
# The overlay layers showhome_ground.rs `params` samples for every surface class (hard, lawn, earth).
OVERLAYS = ('worn_dirt', 'gravel', 'grass_verge_weeds', 'construction_sand', 'worksite_mud_tracks')


def layers(tex, overlays):
    """(name, record, folder) per layer: the Wervik road families (not the alpha decal atlas), then the overlays."""
    man = json.loads((tex / 'manifest.json').read_text(encoding='utf-8'))['materials']
    out = [(n, e, tex) for n, e in man.items() if e['group'] == 'roads' and not e.get('alpha')]
    if overlays:
        v2 = json.loads((V2 / 'manifest.json').read_text(encoding='utf-8'))['materials']
        out += [(n, v2[n], V2) for n in OVERLAYS]
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--tex', default=str(TEX))
    ap.add_argument('--overlays', action='store_true')
    a = ap.parse_args()
    tex = Path(a.tex)
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    rows = layers(tex, a.overlays)
    for kind in ('albedo', 'normal', 'orm'):
        strip = Image.new('RGBA', (SIZE, SIZE * len(rows)))
        for i, (n, e, folder) in enumerate(rows):
            im = Image.open(folder / e['maps'][kind]).convert('RGBA')
            assert im.size == (SIZE, SIZE), (n, kind, im.size)
            strip.paste(im, (0, i * SIZE))
        strip.save(out / f'{kind}_array.png', compress_level=3)
    height = np.zeros((SIZE * (len(rows) + 1), SIZE), np.uint16)
    for i, (n, e, folder) in enumerate(rows):
        p = folder / e['maps']['height']
        assert p.read_bytes()[24] == 16, (n, 'height must be PNG16')
        height[i * SIZE:(i + 1) * SIZE] = np.asarray(Image.open(p), np.uint16)
    height[-SIZE:] = np.asarray(Image.open(MACRO), np.uint16)
    Image.fromarray(height, mode='I;16').save(out / 'height_array.png', compress_level=3)
    stored = np.asarray(Image.open(out / 'height_array.png'), np.uint16)
    for i, (n, e, folder) in enumerate(rows):
        assert np.array_equal(stored[i * SIZE:(i + 1) * SIZE],
                              np.asarray(Image.open(folder / e['maps']['height']), np.uint16)), n
    doc = dict(version=1, width=SIZE, height=SIZE, colour_rows=len(rows), height_rows=len(rows) + 1,
               macro_layer=len(rows), height_format='R16Uint, manual bilinear /65535, exact PNG16',
               materials={n: dict(index=i, repeat_m=e['repeat_m'], height_range_m=e['height_range_m'])
                          for i, (n, e, _) in enumerate(rows)})
    (out / 'arrays.json').write_text(json.dumps(doc, indent=2) + '\n', encoding='utf-8')
    print('packed', len(rows), 'ground layers + macro; PNG16 heights bit-exact', flush=True)


if __name__ == '__main__':
    main()
