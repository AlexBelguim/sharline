"""Top-down cover diagrams of the two material yards (review only, plain Python + Pillow).

    python assets/maps/showhome_v3/extension/review_yards.py <out_dir>

Each prop is drawn as its rotated footprint, coloured by the cover it gives: full height (>= 1.6 m, solid), crouch
(0.55-1.6 m) or low (below 0.55 m); a dot marks raised spots (container roofs). A 1 m grid, the yard outline and a
scale bar; north is up.
"""
import json
import math
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import material_yards as MY  # noqa: E402

ROOT = HERE.parents[3]
COLOURS = {'full': (150, 40, 34), 'crouch': (214, 128, 40), 'low': (226, 200, 90)}


def font(size):
    for p in ('C:/Windows/Fonts/segoeui.ttf', 'C:/Windows/Fonts/arial.ttf'):
        if Path(p).exists():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def draw(yard, name, rows, out, px=18):
    x0, y0, x1, y1 = yard
    pad = 3.0
    W, H = int((x1 - x0 + 2 * pad) * px), int((y1 - y0 + 2 * pad) * px) + 60
    im = Image.new('RGB', (W, H), (196, 178, 140))
    d = ImageDraw.Draw(im)

    def P(x, y):
        return ((x - x0 + pad) * px, (y1 + pad - y) * px)
    for gx in range(int(x0 - pad), int(x1 + pad) + 1):
        d.line([P(gx, y0 - pad), P(gx, y1 + pad)], fill=(184, 166, 128))
    for gy in range(int(y0 - pad), int(y1 + pad) + 1):
        d.line([P(x0 - pad, gy), P(x1 + pad, gy)], fill=(184, 166, 128))
    d.rectangle([P(x0, y1), P(x1, y0)], outline=(60, 50, 40), width=2)
    for pid, x, y, yaw, (sx, sy), h, cover in sorted(rows, key=lambda r: r[5]):
        a = math.radians(yaw)
        c, s = math.cos(a), math.sin(a)
        pts = [P(x + c * lx - s * ly, y + s * lx + c * ly) for lx, ly in ((-sx / 2, -sy / 2), (sx / 2, -sy / 2), (sx / 2, sy / 2), (-sx / 2, sy / 2))]
        d.polygon(pts, fill=COLOURS[cover], outline=(30, 25, 20))
        if pid.startswith('site_container'):
            cx, cy = P(x, y)
            d.ellipse([cx - 5, cy - 5, cx + 5, cy + 5], fill=(250, 250, 250), outline=(0, 0, 0))
    f = font(15)
    d.text((10, H - 52), name + '  (north up, 1 m grid)', fill=(30, 25, 20), font=f)
    lx = 10
    for label, key in (('full height >= 1.6 m', 'full'), ('crouch 0.55-1.6 m', 'crouch'), ('low < 0.55 m', 'low')):
        d.rectangle([lx, H - 26, lx + 16, H - 10], fill=COLOURS[key], outline=(30, 25, 20))
        d.text((lx + 22, H - 28), label, fill=(30, 25, 20), font=f)
        lx += 190
    d.ellipse([lx, H - 24, lx + 12, H - 12], fill=(250, 250, 250), outline=(0, 0, 0))
    d.text((lx + 18, H - 28), 'raised spot (roof)', fill=(30, 25, 20), font=f)
    d.line([(W - 10 - 5 * px, H - 40), (W - 10, H - 40)], fill=(30, 25, 20), width=3)
    d.text((W - 10 - 5 * px, H - 34), '5 m', fill=(30, 25, 20), font=f)
    im.save(out, quality=90)


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    catalog = {r['id']: r for r in json.loads((ROOT / 'assets/props/catalog.json').read_text(encoding='utf8'))['props']}
    rows = MY.cover_rows(catalog)
    for yard, name, fn in ((MY.LAYDOWN, 'Laydown yard (west)', 'yard_laydown_cover.jpg'),
                           (MY.REBAR, 'Rebar and formwork yard (east)', 'yard_rebar_cover.jpg')):
        inside = [r for r in rows if yard[0] - 1 <= r[1] <= yard[2] + 1 and yard[1] - 1 <= r[2] <= yard[3] + 1]
        draw(yard, name, inside, out / fn)
        counts = {k: sum(1 for r in inside if r[6] == k) for k in COLOURS}
        print(fn, counts)


if __name__ == '__main__':
    main()
