"""Clean painted Wervik families for the VIBRANT set, rebuilt with the kit's own builder (review 2026-10-13: the
whitewashed and painted facades with red-brown blotches, the grey church stone and the grey cobbles still read
photographic after the grade).

  python tools/style_pass/krea_wervik.py generate [--force]   # Krea2 raws (needs ComfyUI and the GPU flag)
  python tools/style_pass/krea_wervik.py build                # CPU: the families, into the vibrant set

`generate` makes clean, bright Krea2 Turbo raws (no LoRA, the kit's own prompt style plus a clean-paint clause) into
assets/maps/wervik/kit/_src/raw_vibrant/ (prompts and seeds in KREA_PROVENANCE.json there). `build` runs the kit's
builder (assets/maps/wervik/kit/_src/build_materials.py, unchanged: imported, its raws, palettes and a few recipes
swapped in this process only) for these families into a scratch folder, then:
- the facade families (painted brick: white, bone, sage, bone peeling; the spalled render; the stone plinth): all four
  maps (albedo, normal, ORM, height) into game/assets/maps/wervik/textures_vibrant/ (same names as the originals);
- the cobbles (setts rows, weedy, fan): their albedo into their layers of the vibrant ground array.
The originals are never touched. grade.py leaves these files alone (sets.WERVIK_REBUILT).
"""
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

KIT = sets.ROOT / 'assets/maps/wervik/kit/_src'
VRAW = KIT / 'raw_vibrant'
SCRATCH = Path(os.environ.get('STYLE_SCRATCH', sets.ROOT / 'game/target/style_pass_wervik'))
FLAG = Path(os.environ.get('GPU_FLAG', 'C:/Users/alexw/AppData/Local/Temp/claude/F--git-val-etf/'
                           '2097aa01-5216-40bf-b3f2-abfa2a86e2fa/scratchpad/slots/gpu_busy'))

# The kit's style clause (generate_raws.py) with a clean-paint clause: the same family look, no grime.
STYLE = ('hand-painted stylized game texture in the style of Overwatch and Valorant, broad confident painterly '
         'brush strokes, clean simple shapes, soft hand-painted colour variation, flat even lighting, no shadows, '
         'top-down orthographic view filling the whole frame, no borders, no objects, no text, bright clean cheerful '
         'colours, freshly painted, no dirt, no stains, no grime')
ONE = 'one continuous surface with no joints, no gaps and no lines, '
PROMPTS = {
    'limewash': (520101, 'Uniform close-up of fresh lime wash paint on a smooth wall, ' + ONE + 'clean creamy warm '
                 'white with very soft pale cream and faint peach tints, smooth even painted surface, ' + STYLE),
    'render': (520111, 'Uniform close-up of a smooth freshly painted cement render wall, ' + ONE + 'clean warm cream '
               'and vanilla white, gentle soft painted shading, faint smooth trowel marks, ' + STYLE),
    # (a first pass drew separate stones with joints: these ask for the bare surface only)
    'plinth_stone': (520223, 'Macro close-up of a smooth flat sandstone surface texture filling the whole frame, ' + ONE
                     + 'no edges, no cracks, no separate stones, warm honey sandstone with soft ochre, peach and light '
                     'caramel tints, clean smooth painted surface, ' + STYLE),
    'sett_stone': (520233, 'Macro close-up of a smooth flat sandstone surface texture filling the whole frame, ' + ONE
                   + 'no edges, no cracks, no separate stones, warm honey and buff sandstone with soft peach, rose and '
                   'ochre tints, clean smooth painted surface, ' + STYLE),
}

FACADES = ['wv_brick_painted_white', 'wv_brick_painted_bone', 'wv_brick_painted_sage', 'wv_brick_painted_bone_peeling',
           'wv_render_spalled', 'wv_stone_plinth']
COBBLES = ['wv_setts_rows', 'wv_setts_rows_weedy', 'wv_setts_fan']


def generate(force):
    sys.path.insert(0, str(sets.ROOT / 'tools'))
    import comfy_gen
    VRAW.mkdir(parents=True, exist_ok=True)
    prov_path = VRAW / 'KREA_PROVENANCE.json'
    prov = json.loads(prov_path.read_text(encoding='utf-8')) if prov_path.exists() else {}
    me = f'style-pass wervik {os.getpid()} {time.ctime()}'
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
            out = VRAW / f'{name}.png'
            if out.exists() and not force:
                continue
            t0 = time.time()
            comfy_gen.generate(prompt, str(out), 1024, 1024, seed, 8, tileable=False)
            prov[name] = dict(seed=seed, prompt=prompt, model='krea2_turbo_fp8_scaled.safetensors', steps=8, cfg=1.0,
                              sampler='euler/simple', loras=[], workflow='tools/comfy_gen.py text-to-image',
                              seamless='made periodic by the kit builder (variance-preserving cross-fade)',
                              output=f'raw_vibrant/{name}.png', secs=round(time.time() - t0, 1))
            prov_path.write_text(json.dumps(prov, indent=2) + '\n', encoding='utf-8')
            print('RAW', name, prov[name]['secs'], flush=True)
    finally:
        if FLAG.exists() and FLAG.read_text().strip() == me:
            FLAG.unlink()
            print('GPU flag released', flush=True)


def build():
    SCRATCH.mkdir(parents=True, exist_ok=True)
    os.environ['WV_OUT_DIR'] = str(SCRATCH)
    os.environ['WV_PREVIEW_DIR'] = str(SCRATCH / '_preview')
    sys.path.insert(0, str(KIT))
    import wvtex as W
    import build_materials as bm

    orig_raw = W.raw

    def vraw(name, kuwa=3):
        """The clean Krea2 raw where there is one, else the kit's own."""
        if (VRAW / f'{name}.png').exists():
            keep = W.RAW
            W.RAW = VRAW
            try:
                return orig_raw(name, kuwa)
            finally:
                W.RAW = keep
        return orig_raw(name, kuwa)

    W.raw = vraw
    bm.raw = vraw
    no_streaks = lambda seed, k=0.8: np.zeros((bm.S, bm.S), np.float32)  # noqa: E731

    def clean_painted(colour, peel):
        """Painted brick, freshly painted: a few small tidy chips, no rain streaks, no chalky bloom (a negative peel
        lifts the recipe's flake threshold past all but its highest noise peaks)."""
        def fn(rng, seed):
            keep = bm.streaks
            bm.streaks = no_streaks
            try:
                return bm.painted_brick(rng, seed, colour, peel, 0.0)
            finally:
                bm.streaks = keep
        return fn

    def clean_render(rng, seed):
        """Smooth cream render, freshly painted: soft trowel shading and a few small chips (the spalled render's
        fallen patches, stains and cracks left out)."""
        rr = bm.rel(vraw('render'))
        base = bm.lin((236, 226, 204)) * (1 + .35 * (rr - 1))
        trowel = bm.noise(seed + 1, aniso=(30, 70)) * .5 + bm.noise(seed + 2, aniso=(70, 25)) * .5
        base = base * (1 + .03 * trowel)[..., None]
        chips = bm.sstep(1.62, 1.68, bm.noise(seed + 3, 3) + .45 * bm.noise(seed + 4, 24))
        base = bm.mix(base, base * np.array([.86, .8, .74]), .7 * chips)
        h = .55 + .1 * trowel - .35 * chips
        return dict(alb=base, h=h, rough=.86 + .02 * trowel, cav=chips)

    def warm_plinth(rng, seed):
        """The stone plinth in a warm, clean painted sandstone (no dirt splash at the foot)."""
        rep = 1.8
        rows = [bm.sett_lengths(rng, rep, .45, .9) for _ in range(4)]
        L = bm.rows_layout(rep, .45, rows, .008, list(rng.uniform(0, rep, 4)))
        ch = bm.chips(L, rng, 16, (.01, .025))
        face = bm.face_from_inner(L['inner'] - .01 * ch, .006)
        base, G, _ = bm.paint_units(L, rng, vraw('plinth_stone'), [(206, 178, 132), (214, 188, 142), (198, 172, 128),
                                                                    (220, 196, 150), (192, 168, 126)],
                                    None, .035, .5, 1.2)
        margin = bm.sstep(.03, .02, np.maximum(L['inner'], 0)) * face
        tool = .5 + .5 * np.sin(2 * np.pi * ((bm.X + bm.Y * .6) / bm.S * rep / .006))
        tool *= bm.sstep(-.5, 1.0, bm.noise(seed + 1, 3))
        base *= (1 + .04 * tool * (1 - margin))[..., None]
        base = bm.mix(base, base * 1.08, .5 * margin)
        base = bm.mix(base, bm.lin((214, 200, 172)), (1 - face) ** .8)
        base = bm.mix(base, base * .84, .4 * ch * face)
        h = face * (.78 + bm.cell_noise(L, rng) * .02 + .06 * tool * (1 - margin) + .04 * bm.unit(bm.blur(bm.lum(G), 1.5))
                    - .03 * margin) + (1 - face) * .32 - .15 * ch * face
        rough = .84 - .04 * margin + .06 * (1 - face)
        return dict(alb=base, h=h, rough=rough, cav=np.clip(.5 * (1 - face) + .3 * ch, 0, 1))

    recipes = {
        'wv_brick_painted_white': (clean_painted((242, 238, 226), -.65), (232, 228, 216)),
        'wv_brick_painted_bone': (clean_painted((222, 210, 186), -.65), (212, 200, 178)),
        'wv_brick_painted_sage': (clean_painted((164, 188, 136), -.65), (160, 182, 132)),
        'wv_brick_painted_bone_peeling': (clean_painted((226, 214, 190), -.55), (214, 202, 180)),
        'wv_render_spalled': (clean_render, (230, 220, 198)),
        'wv_stone_plinth': (warm_plinth, (200, 176, 134)),
    }
    for name, (fn, design) in recipes.items():
        bm.FAM[name]['fn'] = fn
        bm.FAM[name]['design_srgb'] = design
    # the cobbles: warm painted sandstone units on the clean raw
    bm.SETT_PAL = [(186, 158, 118), (176, 148, 112), (194, 168, 126), (168, 142, 108), (198, 176, 134),
                   (180, 156, 120)]
    for name in COBBLES:
        bm.FAM[name]['design_srgb'] = (178, 152, 116)
    for name in FACADES + COBBLES:
        bm.build(name)
    dst = sets.ASSETS / 'maps/wervik/textures_vibrant'
    dst.mkdir(parents=True, exist_ok=True)
    for name in FACADES:
        for suffix in ('', '_normal', '_orm', '_height'):
            src = SCRATCH / f'{name}{suffix}.png'
            assert (sets.ASSETS / 'maps/wervik/textures' / src.name).is_file(), src.name
            Image.open(src).save(dst / src.name, optimize=True) if suffix != '_height' else \
                (dst / src.name).write_bytes(src.read_bytes())
            print('vibrant', src.name)
    # the cobbles' albedo into the vibrant ground array (the other layers as grade.py made them)
    layers, rows = sets.wervik_array_layers()
    arr_path = sets.ASSETS / 'maps/wervik/ground_arrays_vibrant/albedo_array.png'
    arr = np.asarray(Image.open(arr_path).convert('RGBA')).copy()
    lh = arr.shape[0] // rows
    index = dict(layers)
    for name in COBBLES:
        a = np.asarray(Image.open(SCRATCH / f'{name}.png').convert('RGB').resize((arr.shape[1], lh), Image.LANCZOS))
        i = index[name]
        arr[i * lh:(i + 1) * lh, :, :3] = a
        print('vibrant array layer', i, name)
    Image.fromarray(arr, 'RGBA').save(arr_path, optimize=True)


def main():
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument('step', choices=['generate', 'build'])
    ap.add_argument('--force', action='store_true')
    a = ap.parse_args()
    generate(a.force) if a.step == 'generate' else build()


if __name__ == '__main__':
    main()
