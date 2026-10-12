"""Swatch sheets: each graded texture as ORIGINAL | VIBRANT (two tiles each, so the tiling shows), a family per
sheet, into art/briefs/style_pass/swatches_<family>.jpg.

  python tools/style_pass/swatches.py [--family wervik|worksite|extraction|wervik_ground|all]
"""
import argparse
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sets  # noqa: E402

OUT = sets.ROOT / 'art/briefs/style_pass'
T = 150  # one tile


def font(size):
    for f in ('C:/Windows/Fonts/segoeui.ttf', 'C:/Windows/Fonts/arial.ttf'):
        try:
            return ImageFont.truetype(f, size)
        except OSError:
            pass
    return ImageFont.load_default()


def tiles(im):
    im = im.convert('RGBA')
    bg = Image.new('RGBA', im.size, (60, 64, 70, 255))
    im = Image.alpha_composite(bg, im).convert('RGB').resize((T, T), Image.LANCZOS)
    out = Image.new('RGB', (2 * T, T))
    out.paste(im, (0, 0))
    out.paste(im, (T, 0))
    return out


def array_layer(path, index, rows):
    im = Image.open(path)
    h = im.size[1] // rows
    return im.crop((0, index * h, im.size[0], (index + 1) * h))


def items(family):
    log = json.loads((OUT / 'graded.json').read_text(encoding='utf-8'))
    if family == 'wervik_ground':
        layers, rows = sets.wervik_array_layers()
        src = sets.ASSETS / 'maps/wervik/ground_arrays/albedo_array.png'
        dst = sets.ASSETS / 'maps/wervik/ground_arrays_vibrant/albedo_array.png'
        return [(n, array_layer(src, i, rows), array_layer(dst, i, rows)) for n, i in layers]
    if family == 'extraction_terrain':
        names = sorted(sets.KREA_TERRAIN) + sets.EXTRA_TERRAIN + sets.FOLIAGE
        d0, d1 = sets.ASSETS / 'maps/extraction/textures', sets.ASSETS / 'maps/extraction/textures_vibrant'
        return [(f'{n}.png' + (' (Krea2)' if n in sets.KREA_TERRAIN else ''), Image.open(d0 / f'{n}.png'),
                 Image.open(d1 / f'{n}.png')) for n in names if (d1 / f'{n}.png').is_file()]
    out = []
    for img, e in sorted(log.items()):
        if e['family'] != family:
            continue
        out.append((img.split('/')[-1], Image.open(sets.ASSETS / img), Image.open(sets.ASSETS / e['vibrant'])))
    return out


def sheet(family):
    rows = items(family)
    if not rows:
        return None
    cols = 3
    cw, ch = 4 * T + 30, T + 34
    W = cols * cw + 20
    H = 70 + ((len(rows) + cols - 1) // cols) * ch
    im = Image.new('RGB', (W, H), (27, 29, 34))
    d = ImageDraw.Draw(im)
    d.text((14, 12), f'{family}: ORIGINAL (left pair) | VIBRANT (right pair), two tiles each', fill=(235, 235, 235),
           font=font(22))
    f = font(14)
    for k, (name, a, b) in enumerate(rows):
        x = 10 + (k % cols) * cw
        y = 60 + (k // cols) * ch
        im.paste(tiles(a), (x, y))
        im.paste(tiles(b), (x + 2 * T + 8, y))
        d.text((x, y + T + 4), name[:60], fill=(200, 200, 200), font=f)
    path = OUT / f'swatches_{family}.jpg'
    im.save(path, quality=88)
    return path


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--family', default='all')
    a = ap.parse_args()
    fams = ['extraction_terrain', 'wervik', 'wervik_ground', 'worksite', 'extraction'] if a.family == 'all' else [a.family]
    for fam in fams:
        p = sheet(fam)
        if p:
            print('wrote', p)


if __name__ == '__main__':
    main()
