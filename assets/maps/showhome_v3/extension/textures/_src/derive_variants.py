"""Derived texture families: a parent family's maps with only its ORM or its albedo's broad tone changed.

  python assets/maps/showhome_v3/extension/textures/_src/derive_variants.py

build_textures.py calls derive_all() after a build too, so a rebuild of a parent keeps its variants in step. The
parent's own files are never written: a variant adds one ORM image and one manifest entry that points at the
parent's other maps (TEXTURE STYLE VIBRANT keys its copies by the albedo, so the variant shows the same vibrant
albedo as its parent).

- ext_sealed_concrete_matte (playtest 2026-10-13: "the main floor texture is a bit too glossy ... fine for the roads
  underground, not for the other parts"): the basement's bare floor fields, bays and walkways. Roughness from a 0.42
  mean (wet-look sheen) to a 0.80 mean, like the bare concrete round it (walls 0.85, columns 0.82, ramp 0.80), keeping
  half of the sheen variation so oil spots and scuffs still read a little glossier. The driving lanes keep
  ext_sealed_lane (0.46 mean, painted and polished).
- ext_sealed_lane_even (same playtest, "you can see the seams of the textures"): the lanes' broad cloudy tone,
  which from eye height read as a patchwork of lighter and darker squares, flattened to about a third; the wheel
  paths along the lane, the scuffs and drips stay. A variant with a new albedo needs its own vibrant copy:
  vibrant_copy() makes it from the parent's vibrant copy (see the extension NOTES).
"""
import json
from pathlib import Path

import numpy as np
from PIL import Image

OUT = Path(__file__).resolve().parent.parent

VARIANTS = {
    'ext_sealed_concrete_matte': dict(parent='ext_sealed_concrete', roughness_mean=.80, roughness_keep=.5,
                                      roughness_range=(.62, .93),
                                      use='Sealed garage concrete, matte: the basement floor fields, bays and walkways '
                                          '(the lanes stay ext_sealed_lane)'),
    'ext_sealed_lane_even': dict(parent='ext_sealed_lane', even=dict(sigma_px=28, keep=.3), orm_even=True,
                                 use='Garage driving lane, painted evenly: the broad cloudy tone of '
                                     'ext_sealed_lane flattened to a third (from eye height it read as a patchwork of '
                                     'lighter and darker squares, playtest 2026-10-13); the wheel paths along V, the '
                                     'tread scuffs, drips and the polished sheen stay; its roughness is evened '
                                     'the same way, so the sheen does not come in patches either'),
}


def blur(a, sigma):
    """Periodic gaussian blur (the textures wrap)."""
    h, w = a.shape[:2]
    g = np.exp(-2 * np.pi ** 2 * sigma ** 2 * (np.fft.fftfreq(h)[:, None] ** 2 + np.fft.fftfreq(w)[None, :] ** 2))
    return np.stack([np.real(np.fft.ifft2(np.fft.fft2(a[..., c]) * g)) for c in range(a.shape[2])], axis=2)


def even(rgb, sigma_px, keep):
    """The broad tone of an albedo (blur at sigma_px) reduced to `keep`, except what only varies across the lane (the
    mean of each column: its wheel paths along V) and the dark drips (much darker than their surroundings); every
    finer detail is kept."""
    a = rgb.astype(np.float64)
    low = blur(a, sigma_px)
    cross = low.mean(axis=0, keepdims=True)                     # constant along V: the wheel paths
    drip = np.clip((blur(a, 96).mean(2) - a.mean(2) - 8) / 8, 0, 1)
    drip = np.clip(blur(drip[..., None], 6)[..., 0] * 3, 0, 1)[..., None]
    out = a - (1 - keep) * (low - cross) * (1 - drip)
    return np.clip(np.round(out), 0, 255).astype(np.uint8)


def derive(name, spec, manifest):
    parent = manifest[spec['parent']]
    row = {k: v for k, v in parent.items() if k != 'maps'}
    maps = dict(parent['maps'])
    if 'roughness_mean' in spec:
        orm = np.asarray(Image.open(OUT / parent['maps']['orm']).convert('RGB'), np.float32) / 255
        g = orm[..., 1]
        lo, hi = spec['roughness_range']
        orm[..., 1] = np.clip(spec['roughness_mean'] + spec['roughness_keep'] * (g - g.mean()), lo, hi)
        path = OUT / (name + '_orm.png')
        Image.fromarray((orm * 255 + .5).astype(np.uint8), 'RGB').save(path, optimize=True)
        maps['orm'] = path.name
        row['roughness'] = round(float(orm[..., 1].mean()), 3)
    if 'even' in spec:
        src = np.asarray(Image.open(OUT / parent['maps']['albedo']).convert('RGB'))
        path = OUT / (name + '.png')
        Image.fromarray(even(src, **spec['even']), 'RGB').save(path, optimize=True)
        maps['albedo'] = path.name
    if spec.get('orm_even'):
        src = np.asarray(Image.open(OUT / parent['maps']['orm']).convert('RGB'))
        path = OUT / (name + '_orm.png')
        Image.fromarray(even(src, **spec['even']), 'RGB').save(path, optimize=True)
        maps['orm'] = path.name
        row['roughness'] = round(float(np.asarray(Image.open(path))[..., 1].mean() / 255), 3)
    row.update(use=spec['use'], derived_from=spec['parent'], maps=maps)
    manifest[name] = row
    return row


def vibrant_copy(original_png, vibrant_png, out_png, name):
    """The variant's TEXTURE STYLE VIBRANT copy, made from its parent's vibrant copy the same way (game/assets keeps
    vibrant copies under the deployed original's file name)."""
    spec = VARIANTS[name]['even']
    src = np.asarray(Image.open(vibrant_png).convert('RGB'))
    assert Image.open(original_png).size == Image.open(vibrant_png).size
    Image.fromarray(even(src, **spec), 'RGB').save(out_png, optimize=True)


def deployed_name(path):
    """The file name deploy.py gives a texture in game/assets/maps/showhome_v3/textures (a hash of its bytes)."""
    import hashlib
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()[:24] + Path(path).suffix


def stage_vibrant(game_maps):
    """Write each albedo variant's vibrant copy next to its parent's in <game_maps>/showhome_v3/textures_vibrant, made
    from the parent's vibrant copy; a parent without one leaves its variant without one too. Returns the copies."""
    manifest = json.loads((OUT / 'manifest.json').read_text(encoding='utf8'))['materials']
    orig_dir = Path(game_maps) / 'showhome_v3/textures'
    vib_dir = Path(game_maps) / 'showhome_v3/textures_vibrant'
    out = []
    for name, spec in VARIANTS.items():
        if 'even' not in spec:
            continue
        parent = vib_dir / deployed_name(OUT / manifest[spec['parent']]['maps']['albedo'])
        mine = deployed_name(OUT / manifest[name]['maps']['albedo'])
        if parent.is_file() and (orig_dir / mine).is_file():
            vibrant_copy(orig_dir / mine, parent, vib_dir / mine, name)
            out.append(mine)
    return out


def derive_all():
    path = OUT / 'manifest.json'
    data = json.loads(path.read_text(encoding='utf8'))
    for name, spec in VARIANTS.items():
        row = derive(name, spec, data['materials'])
        print('DERIVED', name, row['maps'], 'roughness', row['roughness'], flush=True)
    path.write_text(json.dumps(data, indent=2) + '\n', encoding='utf8')


if __name__ == '__main__':
    import sys
    if '--stage-vibrant' in sys.argv:
        print('VIBRANT', stage_vibrant(sys.argv[sys.argv.index('--stage-vibrant') + 1]))
    else:
        derive_all()
