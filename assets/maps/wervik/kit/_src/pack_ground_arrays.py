"""Pack the Wervik ground families into the Showhome ground-array format (showhome_ground.wgsl / showhome_ground.rs).

  python assets/maps/wervik/kit/_src/pack_ground_arrays.py --out <dir> [--with-showhome <showhome arrays.json>]

Same layout as assets/maps/showhome/_src/pack_ground_arrays.py: albedo / normal / orm as vertical RGBA strips of
1024 x 1024 layers (reinterpreted by Bevy's array_layout), height as one 16-bit strip with the 32 m macro mask as its
last layer, and arrays.json with each layer's index, repeat_m and height_range_m. Heights are copied bit-exact.
Nothing is written into game/ by default: the map's deploy step chooses the destination (README, Game integration).
"""
import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
TEX = HERE.parent / 'textures'
ROOT = HERE.parents[4]
MACRO = ROOT / 'assets/maps/showhome/textures/v2/macro_ground.png'
SIZE = 1024


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--tex', default=str(TEX))
    a = ap.parse_args()
    tex = Path(a.tex)
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    man = json.loads((tex / 'manifest.json').read_text(encoding='utf-8'))['materials']
    names = [n for n, e in man.items() if e['group'] == 'roads' and not e.get('alpha')]
    for kind in ('albedo', 'normal', 'orm'):
        strip = Image.new('RGBA', (SIZE, SIZE * len(names)))
        for i, n in enumerate(names):
            im = Image.open(tex / man[n]['maps'][kind]).convert('RGBA')
            assert im.size == (SIZE, SIZE), (n, kind, im.size)
            strip.paste(im, (0, i * SIZE))
        strip.save(out / f'{kind}_array.png', compress_level=3)
    height = np.zeros((SIZE * (len(names) + 1), SIZE), np.uint16)
    for i, n in enumerate(names):
        p = tex / man[n]['maps']['height']
        assert p.read_bytes()[24] == 16, (n, 'height must be PNG16')
        height[i * SIZE:(i + 1) * SIZE] = np.asarray(Image.open(p), np.uint16)
    height[-SIZE:] = np.asarray(Image.open(MACRO), np.uint16)
    Image.fromarray(height, mode='I;16').save(out / 'height_array.png', compress_level=3)
    stored = np.asarray(Image.open(out / 'height_array.png'), np.uint16)
    for i, n in enumerate(names):
        assert np.array_equal(stored[i * SIZE:(i + 1) * SIZE],
                              np.asarray(Image.open(tex / man[n]['maps']['height']), np.uint16)), n
    doc = dict(version=1, width=SIZE, height=SIZE, colour_rows=len(names), height_rows=len(names) + 1,
               macro_layer=len(names), height_format='R16Uint, manual bilinear /65535, exact PNG16',
               materials={n: dict(index=i, repeat_m=man[n]['repeat_m'], height_range_m=man[n]['height_range_m'])
                          for i, n in enumerate(names)})
    (out / 'arrays.json').write_text(json.dumps(doc, indent=2) + '\n', encoding='utf-8')
    print('packed', len(names), 'ground layers + macro; PNG16 heights bit-exact', flush=True)


if __name__ == '__main__':
    main()
