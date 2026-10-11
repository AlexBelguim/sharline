"""Contact and before/after sheets for the extension review renders (plain Python + Pillow).

  python review_sheet.py grid <dir> <out.jpg> [--views a,b,...] [--cols 3] [--cell 640]
  python review_sheet.py pair <before_dir> <after_dir> <out.jpg> [--views a,b,...] [--cell 640]

`pair` puts each view's before and after side by side, one row per view, with the view name over each row.
JPEG output keeps the sheets small enough to commit.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


def arg(name, default=None):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def font(size):
    for path in ('C:/Windows/Fonts/segoeui.ttf', 'C:/Windows/Fonts/arial.ttf'):
        if Path(path).exists():
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def views(folder):
    chosen = arg('--views')
    if chosen:
        return [v for v in chosen.split(',') if (Path(folder) / f'{v}.png').exists()]
    return sorted(p.stem for p in Path(folder).glob('*.png'))


def thumb(path, cell):
    im = Image.open(path).convert('RGB')
    return im.resize((cell, round(im.height * cell / im.width)), Image.Resampling.LANCZOS)


def grid(folder, out):
    names = views(folder)
    cols = int(arg('--cols', 3))
    cell = int(arg('--cell', 640))
    ims = [thumb(Path(folder) / f'{n}.png', cell) for n in names]
    ch = max(i.height for i in ims) + 26
    rows = (len(ims) + cols - 1) // cols
    sheet = Image.new('RGB', (cols * cell, rows * ch), (24, 26, 28))
    d = ImageDraw.Draw(sheet)
    for k, (n, im) in enumerate(zip(names, ims)):
        x, y = (k % cols) * cell, (k // cols) * ch
        sheet.paste(im, (x, y + 26))
        d.text((x + 6, y + 3), n, fill=(235, 228, 214), font=font(16))
    sheet.save(out, quality=86)


def pair(before, after, out):
    names = [n for n in views(after) if (Path(before) / f'{n}.png').exists()]
    cell = int(arg('--cell', 640))
    rows = []
    for n in names:
        a, b = thumb(Path(before) / f'{n}.png', cell), thumb(Path(after) / f'{n}.png', cell)
        rows.append((n, a, b))
    ch = max(max(a.height, b.height) for _, a, b in rows) + 28
    sheet = Image.new('RGB', (2 * cell + 8, len(rows) * ch), (24, 26, 28))
    d = ImageDraw.Draw(sheet)
    for k, (n, a, b) in enumerate(rows):
        y = k * ch
        d.text((6, y + 4), f'{n}  |  BEFORE', fill=(235, 228, 214), font=font(17))
        d.text((cell + 14, y + 4), 'AFTER', fill=(235, 228, 214), font=font(17))
        sheet.paste(a, (0, y + 28))
        sheet.paste(b, (cell + 8, y + 28))
    sheet.save(out, quality=84)


if __name__ == '__main__':
    mode = sys.argv[1]
    if mode == 'grid':
        grid(sys.argv[2], sys.argv[3])
    else:
        pair(sys.argv[2], sys.argv[3], sys.argv[4])
