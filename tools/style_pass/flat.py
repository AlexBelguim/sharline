"""The flat texture set (DIRECTION_LOG 46): a style test. Every Showhome v3 texture as one flat, bright colour.

  python tools/style_pass/flat.py [--sheet] [--only NAME]
  python tools/style_pass/flat.py --darks     (prints look.ron's flat_material_colours)

The user finds the game "too real and dark" and showed low-poly, flat-shaded references. This makes a third texture
set next to the originals and the vibrant copies, so the look can be judged in game and switched back:
Settings > Video > TEXTURE STYLE > FLAT (game/assets/data/look.ron, `flat`). Nothing is changed or deleted.

What it writes, under the same file names:
  maps/showhome_v3/textures_flat/   one copy of every image a deployed GLB uses from maps/showhome_v3/textures
  maps/showhome/ground_arrays_flat/ albedo_array.png, each layer one colour (same size: the layers must line up)

Per role (read from the GLBs' materials):
  base colour  the texture's mean colour (in linear light, weighted by alpha), then the flat grade in OKLab: lighter
               (darks lifted the most), more chroma (capped), fitted into sRGB. Source: the vibrant copy when there is
               one (what VIBRANT shows), else the original.
               A texture with several distinct colours (a trim sheet, a sign, a poster) keeps its layout: it is
               smoothed and reduced to a few flat colours, each graded the same way.
               A texture with see-through texels keeps its alpha and its size.
  normal       no copy: the game sets a material's normal map aside while its colour is flat (most are private
               images there, with no file to swap), so the geometry and the light carry the form
  ORM          no baked occlusion, the mean roughness (not below ROUGH_MIN: painted, matte) and the mean metalness
  emissive     no copy: the original stays (screens, signs, lamps)

Opaque flat copies are SIZE px square: one colour needs no texels.
"""
import argparse
import json
import struct
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

Image.MAX_IMAGE_PIXELS = None

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / 'game' / 'assets'
SRC = 'maps/showhome_v3/textures'
VIBRANT = 'maps/showhome_v3/textures_vibrant'
OUT = 'maps/showhome_v3/textures_flat'
GROUND = 'maps/showhome/ground_arrays'
GROUND_OUT = 'maps/showhome/ground_arrays_flat'
SHEET = ROOT / 'art' / 'briefs' / 'style_pass' / 'flat'

SIZE = 16
# The flat grade (OKLab). Lightness: L' = L ** L_GAMMA (below 1 lifts darks and mids), kept in [L_MIN, L_MAX].
L_GAMMA = 0.76
L_MIN = 0.34
L_MAX = 0.94
# Chroma: C' = C * C_GAIN, at most C_MAX; a colour that already has some (C_TINT_FROM) gets at least C_FLOOR, so a
# warm or cool grey reads as a colour. A true grey takes GREY_TINT (OKLab a, b: a faint cool lavender), so asphalt
# and bare concrete are not dead grey next to the coloured surfaces.
C_GAIN = 1.7
C_MAX = 0.21
C_TINT_FROM = 0.012
C_FLOOR = 0.045
GREY_TINT = (0.010, -0.024)
ROUGH_MIN = 0.62
# Untextured materials darker than DARK_BELOW (linear, every channel) become dark navy with FLAT: at least DARK_L
# light, a true grey tinted DARK_TINT (look.ron `flat_material_colours`, printed by --darks).
DARK_BELOW = 0.12
DARK_L = 0.43
DARK_TINT = (0.006, -0.045)
DARK_KEEP = ('Blackout', 'Screen', 'Glass', 'Soot', 'Char', 'Stain', 'Water', 'Net')
# A base colour texture is "graphic" (several colours: a trim sheet, a sign, stripes; kept as a layout) when its
# colours spread this far apart between the 2nd and 98th percentiles, in OKLab's a/b plane or in lightness. Below
# both it is one surface. A prop atlas (ATLAS_BLACK of its texels unused and black) is always a layout.
GRAPHIC_SPREAD = 0.11
GRAPHIC_L_SPREAD = 0.42
GRAPHIC_COLOURS = 6
ATLAS_BLACK = 0.25
ATLAS_COLOURS = 16


def srgb_to_linear(c):
    c = np.asarray(c, dtype=np.float64)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def linear_to_srgb(c):
    c = np.clip(np.asarray(c, dtype=np.float64), 0.0, 1.0)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


M1 = np.array([[0.4122214708, 0.5363325363, 0.0514459929],
               [0.2119034982, 0.6806995451, 0.1073969566],
               [0.0883024619, 0.2817188376, 0.6299787005]])
M2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468],
               [1.9779984951, -2.4285922050, 0.4505937099],
               [0.0259040371, 0.7827717662, -0.8086757660]])
M1I = np.linalg.inv(M1)
M2I = np.linalg.inv(M2)


def linear_to_oklab(rgb):
    lms = np.cbrt(np.asarray(rgb, dtype=np.float64) @ M1.T)
    return lms @ M2.T


def oklab_to_linear(lab):
    lms = (np.asarray(lab, dtype=np.float64) @ M2I.T) ** 3
    return lms @ M1I.T


def grade(lab, l_min=L_MIN, grey=GREY_TINT):
    """The flat grade of one OKLab colour, fitted into sRGB by giving up chroma."""
    L, a, b = (float(v) for v in lab)
    L = min(max(max(L, 0.0) ** L_GAMMA, l_min), L_MAX)
    c = (a * a + b * b) ** 0.5
    if c > 1e-6:
        want = min(c * C_GAIN, C_MAX)
        if c >= C_TINT_FROM:
            want = max(want, C_FLOOR)
            a, b = a / c * want, b / c * want
        else:
            a, b = grey
    else:
        a, b = grey
    for _ in range(40):
        rgb = oklab_to_linear([L, a, b])
        if rgb.min() >= -1e-4 and rgb.max() <= 1 + 1e-4:
            break
        a, b = a * 0.94, b * 0.94
    return np.clip(oklab_to_linear([L, a, b]), 0.0, 1.0)


def to8(linear_rgb):
    return tuple(int(round(v * 255)) for v in linear_to_srgb(linear_rgb))


def glb_json(path):
    with open(path, 'rb') as f:
        f.read(12)
        n, _ = struct.unpack('<II', f.read(8))
        return json.loads(f.read(n))


def texture_roles():
    """{file name in SRC: set of roles}, from every deployed GLB that uses the folder."""
    roles = defaultdict(set)
    src = (ASSETS / SRC).resolve()
    for glb in list((ASSETS / 'maps').rglob('*.glb')) + list((ASSETS / 'props').rglob('*.glb')):
        try:
            j = glb_json(glb)
        except (OSError, ValueError, struct.error):
            continue
        images, textures = j.get('images', []), j.get('textures', [])

        def name(ref):
            if ref is None:
                return None
            uri = images[textures[ref['index']]['source']].get('uri')
            if not uri:
                return None
            p = (glb.parent / uri).resolve()
            return p.name if p.parent == src else None

        for m in j.get('materials', []):
            pbr = m.get('pbrMetallicRoughness', {})
            for role, ref in (('base', pbr.get('baseColorTexture')), ('orm', pbr.get('metallicRoughnessTexture')),
                              ('normal', m.get('normalTexture')), ('orm', m.get('occlusionTexture')),
                              ('emissive', m.get('emissiveTexture'))):
                n = name(ref)
                if n:
                    roles[n].add(role)
    return roles


def dark_materials():
    """{glTF material name: linear RGB} for FLAT: the untextured near-black materials of the Showhome v3 kit and the
    catalog props (frames, plastics, rubber, cables), as dark navy instead of black. Left alone: anything see-through
    or glowing, and the names in DARK_KEEP (blackouts must stay black: they hide what is behind them)."""
    out = {}
    for glb in list((ASSETS / 'maps' / 'showhome_v3').rglob('*.glb')) + list((ASSETS / 'props').rglob('*.glb')):
        try:
            j = glb_json(glb)
        except (OSError, ValueError, struct.error):
            continue
        for m in j.get('materials', []):
            pbr = m.get('pbrMetallicRoughness', {})
            name = m.get('name', '')
            head, _, tail = name.rpartition('.')
            if head and tail.isdigit():
                name = head
            c = pbr.get('baseColorFactor', [1, 1, 1, 1])
            if ('baseColorTexture' in pbr or not name or max(c[:3]) >= DARK_BELOW or c[3] < 1
                    or m.get('alphaMode', 'OPAQUE') != 'OPAQUE' or max(m.get('emissiveFactor', [0, 0, 0])) > 0
                    or any(k in name for k in DARK_KEEP)):
                continue
            out[name] = grade(linear_to_oklab(c[:3]), l_min=DARK_L, grey=DARK_TINT)
    return out


def mean_linear(rgb8, weight=None):
    lin = srgb_to_linear(rgb8.reshape(-1, 3) / 255.0)
    if weight is None:
        return lin.mean(axis=0)
    w = weight.reshape(-1).astype(np.float64)
    return (lin * w[:, None]).sum(axis=0) / max(w.sum(), 1e-9)


def layout_colours(rgb8):
    """How many flat colours the texture keeps as a layout, 0 for one surface (on a small copy)."""
    small = np.asarray(Image.fromarray(rgb8).resize((128, 128), Image.BOX)).reshape(-1, 3)
    if float((small.max(axis=1) < 14).mean()) >= ATLAS_BLACK:
        return ATLAS_COLOURS
    lab = linear_to_oklab(srgb_to_linear(small / 255.0))
    lo, hi = np.percentile(lab, [2, 98], axis=0)
    if float(np.hypot(*(hi - lo)[1:])) >= GRAPHIC_SPREAD or float((hi - lo)[0]) >= GRAPHIC_L_SPREAD:
        return GRAPHIC_COLOURS
    return 0


def graphic(rgb8, colours):
    """A several-colour texture as a few flat colours in the same layout."""
    img = Image.fromarray(rgb8)
    k = max(3, (min(img.size) // 256) | 1)
    smooth = img.filter(ImageFilter.MedianFilter(min(k, 7)))
    q = smooth.quantize(colors=colours, method=Image.MEDIANCUT, kmeans=2, dither=Image.NONE)
    pal = np.array(q.getpalette()[:colours * 3], dtype=np.float64).reshape(-1, 3)
    graded = np.array([to8(grade(linear_to_oklab(srgb_to_linear(c / 255.0)))) for c in pal], dtype=np.uint8)
    return graded[np.asarray(q)]


def flat_base(path):
    """(image, kind, colour) for a base colour texture."""
    img = Image.open(path)
    alpha = np.asarray(img.convert('RGBA'))[..., 3] if 'A' in img.getbands() or 'transparency' in img.info else None
    rgb = np.asarray(img.convert('RGB'))
    cut = alpha is not None and int(alpha.min()) < 250
    colours = layout_colours(rgb)
    if colours:
        out = graphic(rgb, colours)
        colour = to8(grade(linear_to_oklab(mean_linear(rgb, alpha if cut else None))))
        if cut:
            out = np.dstack([out, alpha])
        return Image.fromarray(out), 'graphic', colour
    colour = to8(grade(linear_to_oklab(mean_linear(rgb, alpha if cut else None))))
    if cut:
        out = np.empty(rgb.shape[:2] + (4,), dtype=np.uint8)
        out[..., :3] = colour
        out[..., 3] = alpha
        return Image.fromarray(out), 'cutout', colour
    return Image.new('RGB', (SIZE, SIZE), colour), 'flat', colour


def flat_orm(path):
    orm = np.asarray(Image.open(path).convert('RGB')).reshape(-1, 3).mean(axis=0) / 255.0
    rough = max(float(orm[1]), ROUGH_MIN)
    metal = float(orm[2])
    return Image.new('RGB', (SIZE, SIZE), (255, int(round(rough * 255)), int(round(metal * 255))))


def ground(sheet_rows):
    src = ASSETS / GROUND / 'albedo_array.png'
    info = json.loads((ASSETS / GROUND / 'arrays.json').read_text())
    rows, h = info['colour_rows'], info['height']
    names = {m['index']: n for n, m in info['materials'].items()}
    img = Image.open(src).convert('RGB')
    assert img.size == (info['width'], rows * h), f'{src} is {img.size}, arrays.json says {rows} layers of {h}'
    arr = np.asarray(img).copy()
    for i in range(rows):
        layer = arr[i * h:(i + 1) * h]
        colour = to8(grade(linear_to_oklab(mean_linear(layer))))
        sheet_rows.append((f'ground {names.get(i, i)}', Image.fromarray(layer).resize((64, 64), Image.BOX), colour,
                           'ground'))
        layer[...] = colour
    out = ASSETS / GROUND_OUT
    out.mkdir(parents=True, exist_ok=True)
    Image.fromarray(arr).save(out / 'albedo_array.png', optimize=True)
    return rows


def contact_sheet(rows, path):
    cols, cell, pad = 12, 64, 4
    n = len(rows)
    w = cols * (cell * 2 + pad * 2)
    h = ((n + cols - 1) // cols) * (cell + pad)
    sheet = Image.new('RGB', (w, h), (30, 30, 34))
    for i, (_, thumb, colour, kind) in enumerate(rows):
        x, y = (i % cols) * (cell * 2 + pad * 2), (i // cols) * (cell + pad)
        sheet.paste(thumb.convert('RGB').resize((cell, cell)), (x, y))
        if isinstance(colour, Image.Image):
            sheet.paste(colour.convert('RGB').resize((cell, cell), Image.NEAREST), (x + cell, y))
        else:
            sheet.paste(Image.new('RGB', (cell, cell), colour), (x + cell, y))
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(path, quality=88)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--sheet', action='store_true', help='also write art/briefs/style_pass/flat/sheet.jpg')
    ap.add_argument('--only', help='only the file names containing this')
    ap.add_argument('--darks', action='store_true',
                    help='print look.ron flat_material_colours for the dark untextured materials, and stop')
    args = ap.parse_args()
    if args.darks:
        for name, c in sorted(dark_materials().items()):
            print(f'                "{name}": ({c[0]:.3f}, {c[1]:.3f}, {c[2]:.3f}),')
        return

    roles = texture_roles()
    out = ASSETS / OUT
    out.mkdir(parents=True, exist_ok=True)
    counts = defaultdict(int)
    rows = []
    for name in sorted(roles):
        if args.only and args.only not in name:
            continue
        r = roles[name]
        original = ASSETS / SRC / name
        if not original.is_file():
            print(f'missing: {SRC}/{name}', file=sys.stderr)
            continue
        target = out / name
        if 'base' in r:
            vibrant = ASSETS / VIBRANT / name
            source = vibrant if vibrant.is_file() else original
            img, kind, colour = flat_base(source)
            counts[kind] += 1
            thumb = Image.open(source).convert('RGB').resize((64, 64), Image.BOX)
            rows.append((name, thumb, img if kind == 'graphic' else colour, kind))
        elif 'normal' in r:
            counts['kept (normal: set aside in game)'] += 1
            continue
        elif 'orm' in r:
            img = flat_orm(original)
            counts['orm'] += 1
        else:
            counts['kept (emissive)'] += 1
            continue
        if name.lower().endswith(('.jpg', '.jpeg')):
            img.convert('RGB').save(target, quality=95, subsampling=0)
        else:
            img.save(target, optimize=True)
    if not args.only:
        counts['ground layers'] = ground(rows)
    if args.sheet:
        contact_sheet(rows, SHEET / 'sheet.jpg')
        print(f'sheet: {SHEET / "sheet.jpg"}')
    print(', '.join(f'{k}: {v}' for k, v in sorted(counts.items())))


if __name__ == '__main__':
    main()
