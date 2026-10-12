"""WERVIK TOWN review sheet: the build's player-height renders next to the reference photos of the same spots.

  python -I assets/maps/wervik/town/make_review.py

Reads _preview/town_*.png (build_town.py --render) and the brief's openly licensed reference photos (crops of
art/briefs/wervik_full/images/blockout_vs_photo.jpg and REFERENCE_BOARD.jpg, credits below each), writes
_preview/town_vs_photo.jpg.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
BRIEF = ROOT / 'art/briefs/wervik_full'
PREVIEW = HERE / '_preview'

# (title, render, photo source, crop box in the source's pixels, credit)
ROWS = [
    ('1. Town Hall Square (Sint-Maartensplein), looking south-west at the town hall', 'town_town_hall_square.png',
     BRIEF / 'images/blockout_vs_photo.jpg', (1093, 297, 1685, 594),
     'Photo: E. Vanderhispallie / Onroerend Erfgoed, CC BY 4.0 (board #1)'),
    ('2. Leiestraat by the Vrijdagmarkt, looking west at the church apse and tower', 'town_leiestraat.png',
     BRIEF / 'images/blockout_vs_photo.jpg', (938, 826, 1839, 1426),
     'Panoramax 3faf9861, Metropole Europeenne de Lille, Licence Ouverte 2.0 (board #7)'),
    ('3. On the road bridge, looking north-west at the church and the quay', 'town_bridge.png',
     BRIEF / 'images/blockout_vs_photo.jpg', (938, 1506, 1839, 2105),
     'Panoramax 5e189363, Metropole Europeenne de Lille, Licence Ouverte 2.0 (board #13)'),
    ('4. Market Square (Steenakker), looking north at the chapel side', 'town_market_square.png',
     BRIEF / 'REFERENCE_BOARD.jpg', (45, 689, 494, 986),
     'Panoramax 2e3cf982 (perspective crop, Steenakker looking north), Mizuna, CC BY-SA 4.0 (board #9)'),
    ('5. Church Square: the church from the south-east', 'town_church_square.png',
     BRIEF / 'REFERENCE_BOARD.jpg', (2517, 225, 2935, 503),
     'Wervik Sint-Medarduskerk R01, Marc Ryckaert, CC BY-SA 4.0 (board #8)'),
]
W, H = 960, 540


def main():
    try:
        font = ImageFont.truetype('arial.ttf', 22)
        small = ImageFont.truetype('arial.ttf', 15)
    except OSError:
        font = small = ImageFont.load_default()
    rows = [r for r in ROWS if (PREVIEW / r[1]).exists()]
    sheet = Image.new('RGB', (2 * W + 60, len(rows) * (H + 90) + 80), (246, 243, 236))
    d = ImageDraw.Draw(sheet)
    d.text((20, 20), 'WERVIK TOWN, round 1: the build (left, player eye 1.7 m) next to the real place (right)', fill=(20, 20, 20),
           font=font)
    y = 70
    for title, render, src, box, credit in rows:
        d.text((20, y), title, fill=(120, 20, 20), font=font)
        y += 32
        r = Image.open(PREVIEW / render).convert('RGB')
        r = r.resize((W, int(W * r.height / r.width)), Image.LANCZOS).crop((0, 0, W, H))
        sheet.paste(r, (20, y))
        p = Image.open(src).convert('RGB').crop(box)
        scale = min(W / p.width, H / p.height)
        p = p.resize((int(p.width * scale), int(p.height * scale)), Image.LANCZOS)
        sheet.paste(p, (40 + W + (W - p.width) // 2, y + (H - p.height) // 2))
        d.text((40 + W, y + H + 4), credit, fill=(80, 80, 80), font=small)
        y += H + 58
    out = PREVIEW / 'town_vs_photo.jpg'
    sheet.save(out, quality=88)
    print('REVIEW', out, sheet.size)


if __name__ == '__main__':
    main()
