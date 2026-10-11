"""Blockout renders next to street pictures from (about) the same spots.

usage: python -I make_compare.py <renders_dir> <commons_img_dir> <pano_views_dir> <out_dir>
Writes out_dir/blockout_{square,church,bridge,aerial}.jpg and out_dir/blockout_vs_photo.jpg.
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

RD, CI, PV, OUT = sys.argv[1:5]
os.makedirs(OUT, exist_ok=True)
for v in ('square', 'church', 'bridge', 'aerial'):
    Image.open(os.path.join(RD, f'blockout_{v}.png')).convert('RGB').save(os.path.join(OUT, f'blockout_{v}.jpg'),
                                                                            quality=88, optimize=True)


def font(sz, bold=False):
    for n in (['arialbd.ttf'] if bold else ['arial.ttf']) + ['DejaVuSans.ttf']:
        try:
            return ImageFont.truetype(n, sz)
        except OSError:
            pass
    return ImageFont.load_default()


ROWS = [
    ('Sint-Maartensplein, looking south-west at the town hall', 'blockout_square.png',
     os.path.join(CI, 'Wervik_Sint_Maartensplein_16_-_145644_-_onroerenderfgoed.jpg'),
     'Photo: E. Vanderhispallie / Onroerend Erfgoed, CC BY 4.0 (board #1)'),
    ('Leiestraat by the Vrijdagmarkt, looking west at the church apse and tower', 'blockout_church.png',
     os.path.join(PV, 'leiestraat_w.jpg'), 'Panoramax 3faf9861, Metropole Europeenne de Lille, Licence Ouverte 2.0 (board #7)'),
    ('On the road bridge, looking north-west at the church and the quay', 'blockout_bridge.png',
     os.path.join(PV, 'bridge_n.jpg'), 'Panoramax 5e189363, Metropole Europeenne de Lille, Licence Ouverte 2.0 (board #13)'),
]
CW, CH = 900, 600
W = 2 * CW + 60
H = 110 + len(ROWS) * (CH + 80)
board = Image.new('RGB', (W, H), (246, 243, 236))
d = ImageDraw.Draw(board)
d.text((20, 18), 'Blockout (massing from GRB + DHMV II, player eye 1.7 m) next to street pictures', font=font(34, True),
       fill=(20, 20, 20))
d.text((20, 66), 'Left: our blockout render. Right: the real place. Houses are DSM-shaped massing with a window grid; '
       'the town hall and the church are simple procedural massing from measured proportions.', font=font(18),
       fill=(60, 60, 60))
for i, (title, rfile, pfile, cred) in enumerate(ROWS):
    y = 110 + i * (CH + 80)
    d.text((20, y), f'{i + 1}. {title}', font=font(24, True), fill=(140, 30, 30))
    for j, f in enumerate([os.path.join(RD, rfile), pfile]):
        im = Image.open(f).convert('RGB')
        im.thumbnail((CW, CH))
        x = 20 + j * (CW + 20) + (CW - im.width) // 2
        board.paste(im, (x, y + 36 + (CH - im.height) // 2))
    d.text((20 + CW + 20, y + 40 + CH), cred, font=font(15), fill=(70, 70, 70))
board.save(os.path.join(OUT, 'blockout_vs_photo.jpg'), quality=86, optimize=True)
print(board.size)
