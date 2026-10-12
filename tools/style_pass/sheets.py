"""Side-by-side review sheets from the review renders (render_review.py): each view ORIGINAL | VIBRANT, with a
Showhome reference shot on top, into art/briefs/style_pass/sheet_<map>.jpg.

  python tools/style_pass/sheets.py [--map showhome_full|extraction|wervik] [--width 760]
"""
import argparse
import sys
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sets  # noqa: E402
from swatches import font  # noqa: E402

OUT = sets.ROOT / 'art/briefs/style_pass'
R = OUT / 'renders'
TITLES = {
    'showhome_full': 'Showhome v3 full map: ORIGINAL (left) | VIBRANT (right). The core street is the reference.',
    'extraction': 'Extraction map: ORIGINAL (left) | VIBRANT (right), the Showhome street on top for reference.',
    'wervik': 'WERVIK TOWN: ORIGINAL (left) | VIBRANT (right), the Showhome street on top for reference.',
}


def views(prefix):
    names = sorted({p.name[len(prefix) + 1:-len('_original.jpg')] for p in R.glob(f'{prefix}_*_original.jpg')})
    return [n for n in names if (R / f'{prefix}_{n}_vibrant.jpg').is_file()]


def sheet(prefix, width, order=None):
    names = views(prefix)
    if order:
        names = [n for n in order if n in names] + [n for n in names if n not in order]
    rows = [(f'{prefix}: {n}', R / f'{prefix}_{n}_original.jpg', R / f'{prefix}_{n}_vibrant.jpg') for n in names]
    ref = R / 'showhome_full_street_original.jpg'
    if prefix != 'showhome_full' and ref.is_file():
        rows.insert(0, ('reference: the Showhome v3 street (original, unchanged)', ref, None))
    if not rows:
        return None
    a = Image.open(rows[0][1])
    h = round(width * a.height / a.width)
    W = 2 * width + 30
    H = 60 + len(rows) * (h + 30)
    im = Image.new('RGB', (W, H), (27, 29, 34))
    d = ImageDraw.Draw(im)
    d.text((10, 14), TITLES.get(prefix, prefix), fill=(235, 235, 235), font=font(22))
    for i, (label, o, v) in enumerate(rows):
        y = 56 + i * (h + 30)
        d.text((10, y), label, fill=(200, 200, 200), font=font(15))
        im.paste(Image.open(o).convert('RGB').resize((width, h), Image.LANCZOS), (10, y + 22))
        if v:
            im.paste(Image.open(v).convert('RGB').resize((width, h), Image.LANCZOS), (20 + width, y + 22))
    path = OUT / f'sheet_{prefix}.jpg'
    im.save(path, quality=87)
    return path


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--map', default='all')
    ap.add_argument('--width', type=int, default=760)
    a = ap.parse_args()
    order = {'showhome_full': ['street', 'worksite_yard', 'worksite_basement', 'finished_flat', 'camp']}
    for m in (['showhome_full', 'extraction', 'wervik'] if a.map == 'all' else [a.map]):
        p = sheet(m, a.width, order.get(m))
        if p:
            print('wrote', p)


if __name__ == '__main__':
    main()
