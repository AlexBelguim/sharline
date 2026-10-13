"""Krea2 Turbo painted sources for the extraction map's VIBRANT terrain (DIRECTION_LOG 31: a colourful land, a
little futuristic, as the concept art): lush meadow greens, golden wheat, fresh maize, rich ploughed earth, an autumn
forest floor. Plain text-to-image, no LoRA, the same Krea2 setup as the map's original terrain raws
(assets/maps/extraction/src/gen_textures.sh); only the colour clause differs.

  python tools/style_pass/krea_terrain.py generate [--only meadow,wheat_rows] [--force]   # needs ComfyUI, the GPU
  python tools/style_pass/krea_terrain.py build                                            # CPU: game textures

`generate` claims the shared GPU flag atomically (noclobber) for the batch and removes it afterwards; it writes the
raws to art/briefs/style_pass/krea_raw/<name>.jpg with their prompts and seeds in KREA_PROVENANCE.json. `build`
makes each raw periodic (a half-offset cross-fade, never the mirror quilt that drew diamonds), sets its brightness
as the original terrain texture's, and writes <name>.png and <name>_normal.png into
game/assets/maps/extraction/textures_vibrant/. The originals are never touched.
"""
import argparse
import json
import os
import sys
import time
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import sets  # noqa: E402

RAW = sets.ROOT / 'art/briefs/style_pass/krea_raw'
OUT = sets.ASSETS / 'maps/extraction/textures_vibrant'
ORIG = sets.ASSETS / 'maps/extraction/textures'
FLAG = Path(os.environ.get('GPU_FLAG', 'C:/Users/alexw/AppData/Local/Temp/claude/F--git-val-etf/'
                           '2097aa01-5216-40bf-b3f2-abfa2a86e2fa/scratchpad/slots/gpu_busy'))

STYLE = ('stylized hand-painted game texture, painterly brush strokes, bright saturated colourful palette, clean and '
         'fresh, cartoon-leaning like a modern animated film, evenly lit, flat diffuse lighting, no cast shadows, '
         'no borders, no frame, no objects, no text')
PROMPTS = {
    'meadow': (5201, 'Top-down view of a lush meadow, short fresh grass in vivid spring and leaf greens with soft '
                     'yellow green highlights, a few tiny white and yellow flowers, ' + STYLE),
    # the row crops: orthographic from high above, so the rows stay parallel (a first pass drew converging rows)
    'wheat_rows': (5401, 'Flat painted game texture of a ripe wheat field seen straight from above, perfectly straight '
                         'parallel vertical stripes of golden wheat rows from the top edge to the bottom edge, about ten '
                         'rows, narrow warm brown gaps between the rows, small grain ears, bright sunny gold, honey and '
                         'amber, ' + STYLE),
    'maize_rows': (5307, 'Flat orthographic aerial view from high above of a maize field, no perspective, about eight '
                         'perfectly straight parallel rows of vivid fresh green maize plants running vertically from top '
                         'to bottom with warm brown soil strips between the rows, ' + STYLE),
    'ploughed': (5309, 'Flat orthographic aerial view from high above of a freshly ploughed field, no perspective, '
                       'about twelve perfectly straight parallel furrows running vertically from top to bottom, rich '
                       'warm chocolate and terracotta brown soil clods, ' + STYLE),
    'forest_floor': (5211, 'Top-down view of a forest floor, fallen leaves in warm orange, gold and russet with '
                           'bright green moss patches and a few twigs, ' + STYLE),
    'riprap': (5213, 'Top-down view of a riverbank revetment of large rounded blue grey and warm sandstone rocks '
                     'packed together with dark gaps and bright green moss, ' + STYLE),
}
# name: (normal strength, target brightness of the 60th percentile (the original's when None), chroma scale, rows)
# Row crops tile across their rows by a whole number of row periods, and along them by a cross-fade.
BUILD = {'meadow': (2.0, None, 1.0, False), 'wheat_rows': (2.5, None, 0.95, True),
         'maize_rows': (2.5, None, 1.0, True), 'ploughed': (3.0, None, 0.85, True),
         'forest_floor': (2.5, None, 1.0, False), 'riprap': (3.5, None, 0.75, False)}


# The lightness contrast a terrain keeps (1 = all of it).
CONTRAST = {'wheat_rows': 0.5}


def generate(only, force):
    sys.path.insert(0, str(sets.ROOT / 'tools'))
    import comfy_gen
    RAW.mkdir(parents=True, exist_ok=True)
    prov_path = RAW / 'KREA_PROVENANCE.json'
    prov = json.loads(prov_path.read_text(encoding='utf-8')) if prov_path.exists() else {}
    me = f'style-pass terrain {os.getpid()} {time.ctime()}'
    while True:
        try:
            with open(FLAG, 'x') as f:  # atomic claim (noclobber)
                f.write(me + '\n')
            break
        except FileExistsError:
            print('GPU busy:', FLAG.read_text().strip(), flush=True)
            time.sleep(10)
    try:
        for name, (seed, prompt) in PROMPTS.items():
            if only and name not in only:
                continue
            out = RAW / f'{name}.jpg'
            if out.exists() and not force:
                continue
            t0 = time.time()
            tmp = RAW / f'{name}.tmp.png'
            comfy_gen.generate(prompt, str(tmp), 1024, 1024, seed, 8, tileable=False)
            Image.open(tmp).convert('RGB').save(out, quality=95)
            tmp.unlink()
            prov[name] = dict(seed=seed, prompt=prompt, model='krea2_turbo_fp8_scaled.safetensors', steps=8, cfg=1.0,
                              sampler='euler/simple', loras=[], workflow='tools/comfy_gen.py text-to-image',
                              size=[1024, 1024], output=f'krea_raw/{name}.jpg', secs=round(time.time() - t0, 1))
            prov_path.write_text(json.dumps(prov, indent=2) + '\n', encoding='utf-8')
            print('RAW', name, prov[name]['secs'], flush=True)
    finally:
        if FLAG.exists() and FLAG.read_text().strip() == me:
            FLAG.unlink()
            print('GPU flag released', flush=True)


def periodic(a, frac=0.5):
    """Make an image tile: blend it with its half-offset copy under a smooth mask, so every seam lands inside the
    blend (the original terrain's de-mirror step, without dropping three quarters of the image)."""
    h, w = a.shape[:2]
    ty = (np.arange(h) + 0.5) / h
    tx = (np.arange(w) + 0.5) / w
    m = np.outer(np.sin(np.pi * ty), np.sin(np.pi * tx)) ** frac
    rolled = np.roll(np.roll(a, h // 2, 0), w // 2, 1)
    return a * m[..., None] + rolled * (1 - m[..., None])


def row_period(a):
    """The row period (px) of an image whose rows run vertically: the first strong peak of its column profile's
    autocorrelation."""
    p = a.mean(axis=(0, 2))
    p = p - p.mean()
    n = len(p)
    ac = np.array([np.dot(p[:n - k], p[k:]) / (n - k) for k in range(n // 3)])
    lo = n // 40
    top = float(ac[lo:n // 4].max())
    peaks = [i for i in range(lo, n // 4) if ac[i] >= ac[i - 1] and ac[i] >= ac[i + 1] and ac[i] >= 0.5 * top]
    k = peaks[0] if peaks else lo + int(np.argmax(ac[lo:n // 4]))
    # refine to sub-pixel with a parabola through the peak
    if 0 < k < len(ac) - 1:
        d = ac[k - 1] - 2 * ac[k] + ac[k + 1]
        if d < 0:
            return k + 0.5 * (ac[k - 1] - ac[k + 1]) / d
    return float(k)


def periodic_rows(a):
    """Row crops: crop to a whole number of row periods and stretch back to the width, so the rows run on across
    the U seam; cross-fade along the rows (V) only."""
    h, w = a.shape[:2]
    period = row_period(a)
    n = max(1, int(w // period))
    width = int(round(n * period))
    a = np.asarray(Image.fromarray((np.clip(a[:, :width], 0, 1) * 255).astype(np.uint8)).resize((w, h), Image.LANCZOS),
                   np.float64) / 255.0
    ty = (np.arange(h) + 0.5) / h
    m = (np.sin(np.pi * ty) ** 0.5)[:, None, None]
    return a * m + np.roll(a, h // 2, 0) * (1 - m), period, n


def build():
    sys.path.insert(0, str(sets.ROOT / 'assets/maps/extraction/src'))
    import make_textures as mt
    sys.path.insert(0, str(HERE))
    import stylelib as sl
    OUT.mkdir(parents=True, exist_ok=True)
    for name, (strength, target, chroma, rows) in BUILD.items():
        src = RAW / f'{name}.jpg'
        if not src.exists():
            print('no raw yet for', name)
            continue
        a = np.asarray(Image.open(src).convert('RGB').resize((1024, 1024), Image.LANCZOS), np.float64) / 255.0
        if rows:
            a, period, n = periodic_rows(a)
            print(f'  {name}: {n} rows of {period:.1f} px')
        else:
            a = periodic(a)
        if name in CONTRAST:
            # a softer pattern: the wheat ears' strong light-dark rows read as tiles across a whole field
            lab = sl.srgb_to_oklab(a.astype(np.float32))
            m = float(lab[..., 0].mean())
            lab[..., 0] = m + (lab[..., 0] - m) * CONTRAST[name]
            a = sl.oklab_to_srgb(lab).astype(np.float64)
        if chroma != 1.0:
            lab = sl.srgb_to_oklab(a.astype(np.float32))
            lab[..., 1:] *= chroma
            a = sl.oklab_to_srgb(lab).astype(np.float64)
        if target is None:
            o = np.asarray(Image.open(ORIG / f'{name}.png').convert('RGB'), np.float64) / 255.0
            target = float(np.percentile(o.mean(-1), 60))
        a = a / max(1e-3, float(np.percentile(a.mean(-1), 60))) * target
        im = Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8))
        im.save(OUT / f'{name}.png', optimize=True)
        mt.normal_from(im, strength).save(OUT / f'{name}_normal.png', optimize=True)
        print('built', name)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('step', choices=['generate', 'build'])
    ap.add_argument('--only', default='')
    ap.add_argument('--force', action='store_true')
    a = ap.parse_args()
    only = set(filter(None, a.only.split(',')))
    if a.step == 'generate':
        generate(only, a.force)
    else:
        build()


if __name__ == '__main__':
    main()
