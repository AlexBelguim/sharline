"""The vibrant grade (DIRECTION_LOG 31): a cleaner, more colourful copy of each off-style colour texture, toward
the Showhome v3 materials, the playground props and the concept art (art/briefs/style_pass/MEASURE.md).

  python tools/style_pass/grade.py [--family wervik|worksite|extraction|all] [--only NAME] [--force]

Originals are never touched: each graded copy is written under the same file name into the family's parallel
folder (maps/wervik/textures_vibrant/, maps/wervik/ground_arrays_vibrant/, maps/extraction/textures_vibrant/,
maps/showhome_v3/textures_vibrant/), which the game swaps in when Settings > Video > TEXTURE STYLE is VIBRANT
(game/assets/data/look.ron). Normal, ORM and height maps stay shared. A copy is skipped when its source and the
grade's settings are unchanged (art/briefs/style_pass/graded.json); --force redoes it.

What the grade does, in OKLab (lightness L, colour a/b), every filter wrapping so a tiling texture still tiles:
  1. lightness in four bands: grain (an edge-preserving bilateral's residual), shape (joints, seams, bricks: kept),
     stains (6-32 px blotches) and macro (larger patches). Grain, stains and macro are turned down: the
     photographic noise and the grime go, the shapes stay (the normal maps keep the relief);
  2. the colour is smoothed (no chroma noise) and its hues pulled toward the texture's one to three main hues;
     the chroma inside each hue is evened out (flat, painted colour areas);
  3. the chroma is raised (a gain, and a floor at the texture's own main hue so a grey reads as a warm or cool
     grey, as the Showhome's tinted concretes do), with a cap, and fitted into the sRGB gamut;
  4. very light surfaces are pulled down a little so they can carry colour.
Alpha is copied as it is.
"""
import argparse
import hashlib
import json
import math
import sys
from concurrent.futures import ProcessPoolExecutor
from dataclasses import asdict, dataclass, replace
from fnmatch import fnmatch
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sets  # noqa: E402
import stylelib as sl  # noqa: E402

LOG = sets.ROOT / 'art/briefs/style_pass/graded.json'


# The hue pull's default window (degrees from a main hue: full pull inside the first, none beyond the second) and
# the chroma below which a pixel counts as grey (its hue then always follows the main hue).
HUE_WINDOW = (35.0, 70.0)
GREY_C = (0.012, 0.03)


@dataclass(frozen=True)
class Grade:
    grain_keep: float = 0.35     # bilateral residual (photo grain, speckle)
    shape_keep: float = 0.9      # base minus its 6 px blur (joints, seams, brick edges)
    stain_keep: float = 0.45     # 6-32 px band (stains, damp, soot, mottling)
    macro_keep: float = 0.55     # beyond 32 px (large patches, gradients)
    bil_space: float = 3.0       # px at 1024
    bil_color: float = 0.07      # OKLab L
    chroma_sigma: float = 2.0    # px at 1024: colour smoothing
    hue_pull: float = 0.55       # toward the nearest main hue (0..1)
    chroma_keep: float = 0.6     # chroma variation kept inside a hue (0..1)
    gain: float = 1.3            # chroma gain
    floor: float = 0.022         # mean chroma at least this (OKLab), at the main hue
    cap: float = 0.13            # mean chroma at most this
    neutral_hue: float = 75.0    # degrees: the hue a texture with no hue of its own takes (warm)
    knee: float = 0.8            # OKLab L above which lightness is compressed
    knee_keep: float = 0.65      # how much of the lightness above the knee stays
    lift: float = 0.0            # lift of the darks toward the median (0..1), grime shadows
    gamma: float = 1.0           # on OKLab L: below 1 brightens the mid and dark values (cartoon colours are bright)
    force_hue: float = -1.0      # degrees: a grey's main hue set outright (a granite with a pink cast reads blue-grey)
    hue_window: tuple = HUE_WINDOW  # degrees from a main hue: full pull inside the first, none beyond the second
    modes: int = 3               # how many main hues a texture keeps
    atlas: bool = False          # a UV atlas (vehicles, bags): filters stay inside its islands, the empty space as it is



# Family presets: what each map family takes, then overrides by file name (first match wins).
FAMILIES = {
    # first pass (gain 1.3-1.45) read too timid at player height next to the concept art: stronger colour, cleaner
    'wervik': Grade(macro_keep=0.4, stain_keep=0.4, chroma_keep=0.55, gain=1.6, floor=0.034, cap=0.14, gamma=0.93),
    'wervik_ground': Grade(grain_keep=0.3, shape_keep=0.85, stain_keep=0.35, macro_keep=0.45, gain=1.6,
                           floor=0.028, cap=0.16, gamma=0.94),
    'worksite': Grade(grain_keep=0.4, stain_keep=0.45, macro_keep=0.5, gain=1.6, floor=0.038, neutral_hue=78.0,
                      cap=0.16, gamma=0.94),
    'extraction': Grade(grain_keep=0.4, stain_keep=0.5, macro_keep=0.55, gain=1.6, floor=0.038, cap=0.16,
                        gamma=0.94),
}
OVERRIDES = {
    'wervik': [
        # moss and soot are part of the material's identity: kept, just cleaner
        ('wv_roof_slate*', dict(neutral_hue=250.0, floor=0.03)),
        ('wv_bluestone*', dict(neutral_hue=245.0, floor=0.028)),
        ('wv_zinc_seam*', dict(neutral_hue=240.0, floor=0.024)),
        ('wv_iron_painted*', dict(hue_pull=0.8)),
        ('wv_asphalt*', dict(neutral_hue=265.0, floor=0.02, grain_keep=0.3)),
        ('wv_road_markings*', dict(grain_keep=0.6, stain_keep=0.6, macro_keep=0.7, floor=0.0, gain=1.15)),
        ('wv_awning_canvas*', dict(stain_keep=0.6, macro_keep=0.9, hue_pull=0.4)),
        ('wv_brick_painted_white*', dict(floor=0.022)),
        ('wv_render_smooth*', dict(floor=0.042)),
        ('wv_kerb_granite*', dict(force_hue=250.0, floor=0.015, grain_keep=0.25, stain_keep=0.3,
                                  chroma_keep=0.3)),
        ('wv_concrete_tiles*', dict(grain_keep=0.25, stain_keep=0.35)),
    ],
    'wervik_ground': [
        ('wv_asphalt*', dict(neutral_hue=265.0, floor=0.02)),
        ('wv_kerb_granite*', dict(force_hue=250.0, floor=0.015, grain_keep=0.25, stain_keep=0.3,
                                  chroma_keep=0.3)),
        # cobbles: one warm sandstone hue (the originals mix blue, brown and green stones), a little lighter
        ('wv_setts_rows_weedy', dict(force_hue=78.0, floor=0.036, hue_pull=0.85, grain_keep=0.25, stain_keep=0.3,
                                     macro_keep=0.4, chroma_keep=0.35, hue_window=(45.0, 75.0), gamma=0.9)),
        ('wv_setts*', dict(force_hue=78.0, floor=0.036, hue_pull=0.85, grain_keep=0.25, stain_keep=0.3,
                           macro_keep=0.4, chroma_keep=0.35, hue_window=(90.0, 140.0), gamma=0.9)),
        ('wv_concrete_tiles*', dict(grain_keep=0.25, stain_keep=0.35)),
        ('wv_market_slabs*', dict(stain_keep=0.5, grain_keep=0.25, gain=1.2, modes=2)),
    ],
    'worksite': [
        # The worksite in the concept palette (review 2026-10-13: the first grade read grey next to the Showhome
        # street): each structural grey takes its own colour, strongly enough to read on screen, its value contrast
        # kept. Warm sand pours and render, terracotta bands, columns and ramps, sage walls and corridors, teal lanes,
        # containers and hoarding tarps.
        ('d905e1b5*', dict(force_hue=80.0, floor=0.055, stain_keep=0.35, macro_keep=0.4)),    # render, pours: sand
        ('4d0ce9ae*', dict(force_hue=72.0, floor=0.05, stain_keep=0.35, macro_keep=0.4)),     # cracked pours: sand
        ('132b4224*', dict(force_hue=54.0, floor=0.075, stain_keep=0.35, macro_keep=0.4)),    # bands, columns: terracotta
        ('35cda3d7*', dict(force_hue=52.0, floor=0.065)),                                     # ribbed ramp: terracotta
        ('0956f904*', dict(force_hue=138.0, floor=0.05, stain_keep=0.35, macro_keep=0.4)),    # basement walls: sage
        ('8022a3e5*', dict(force_hue=140.0, floor=0.045, stain_keep=0.35, macro_keep=0.4)),   # corridors, ramp: sage
        ('c94682bc*', dict(force_hue=130.0, floor=0.035)),                                    # soffit: light sage
        ('373ba58b*', dict(force_hue=75.0, floor=0.035, stain_keep=0.35, macro_keep=0.4)),    # floors: warm grey
        ('5a6eadb3*', dict(force_hue=200.0, floor=0.06)),                                     # parking lanes: teal
        ('42ddf438*', dict(force_hue=82.0, floor=0.055)),                                     # polygon pavers: sand
        ('c19273e0*', dict(force_hue=82.0, floor=0.055)),
        ('5da8e9f1*', dict(force_hue=64.0, floor=0.05)),                                      # diamond pavers: clay
        ('a77a840a*', dict(force_hue=64.0, floor=0.05)),
        ('90de3fa1*', dict(force_hue=135.0, floor=0.05)),                                     # basket pavers: sage
        ('dee912b9*', dict(force_hue=195.0, floor=0.085, hue_window=(180.0, 180.0), hue_pull=1.0, macro_keep=0.5)),
        ('d1cc9287*', dict(force_hue=195.0, floor=0.0, gain=1.0, hue_window=(180.0, 180.0), hue_pull=1.0,
                           chroma_keep=0.8)),                                                 # hoarding tarps: teal
        ('*@M_EXT_GarageLine*', dict(grain_keep=0.5, stain_keep=0.6, floor=0.0)),
        ('*@M_EXT_*Digits*', dict(floor=0.0, gain=1.0)),
        ('*@M_EXT_GroundDecals*', dict(macro_keep=1.0, stain_keep=0.7, floor=0.0)),
        ('*@M_EXT_RampStreaks*', dict(macro_keep=0.8, stain_keep=0.7, floor=0.0)),
        ('*@M_EXT_GarageColumnBand*', dict(macro_keep=1.0, stain_keep=0.6, hue_pull=0.35)),
        ('*@M_EXT_ParkingGrate*', dict(grain_keep=0.6, shape_keep=1.0, floor=0.0, gain=1.1)),
        ('*@M_EXT_Garage*', dict(neutral_hue=82.0)),
        # the camps' looted cars and the site plant, the bags: UV atlases, graded inside their islands; their paint
        # cleaner and brighter, baked dirt turned down, whites kept white
        ('*@M_VEH_*', dict(atlas=True, grain_keep=0.6, shape_keep=1.0, stain_keep=0.6, macro_keep=0.75, hue_pull=0.4,
                           chroma_keep=0.75, gain=1.45, floor=0.0, knee=1.0, gamma=0.97, chroma_sigma=1.0)),
        ('*@M_BAG_*', dict(atlas=True, grain_keep=0.6, shape_keep=1.0, stain_keep=0.6, macro_keep=0.75, hue_pull=0.4,
                           chroma_keep=0.75, gain=1.4, floor=0.0, knee=1.0, gamma=0.97, chroma_sigma=1.0)),
        ('*@M_V3_RoofLichen*', dict(neutral_hue=250.0, floor=0.026)),
    ],
    'extraction': [
        ('*_signs.png', dict(grain_keep=0.8, shape_keep=1.0, stain_keep=0.8, macro_keep=1.0, hue_pull=0.25,
                             chroma_keep=0.85, floor=0.0, gain=1.25, chroma_sigma=0.8)),
        ('plant_decals.png', dict(grain_keep=0.5, macro_keep=1.0, stain_keep=0.7, floor=0.0, gain=1.2)),
        ('mimic_panel.png', dict(grain_keep=0.6, shape_keep=1.0, hue_pull=0.3, floor=0.0, chroma_sigma=1.0)),
        ('console_paint.png', dict(grain_keep=0.3)),
        ('steel_grating.png', dict(grain_keep=0.8, shape_keep=1.0, floor=0.0, gain=1.1)),
        ('weld_mesh.png', dict(floor=0.012, neutral_hue=240.0)),
        ('storage_mesh.png', dict(floor=0.012, neutral_hue=240.0)),
        ('metal_scaffold_tube.png', dict(floor=0.012, neutral_hue=240.0)),
        ('ewaste_stack.png', dict(hue_pull=0.35, chroma_keep=0.8, macro_keep=0.8, floor=0.0)),
        ('plant_weeds.png', dict(macro_keep=1.0, stain_keep=0.8)),
        ('water_scum.png', dict(neutral_hue=150.0)),
        ('asphalt_aged.png', dict(neutral_hue=250.0, floor=0.012)),
        ('concrete_yard.png', dict(force_hue=80.0, floor=0.05)),  # yards: warm sand, not grey
        ('asphalt.png', dict(neutral_hue=265.0, floor=0.02)),
        ('road_markings.png', dict(grain_keep=0.6, stain_keep=0.6, macro_keep=0.7, floor=0.0, gain=1.15)),
        ('polytunnel_film.png', dict(floor=0.0, gain=1.15)),
        # foliage cards and impostors: colour only (their shapes are the alpha cut-outs), lusher greens
        ('tree_*.png', dict(grain_keep=0.8, shape_keep=1.0, stain_keep=0.85, macro_keep=0.9, hue_pull=0.25,
                            chroma_keep=0.85, gain=1.35, floor=0.0, chroma_sigma=0.8, knee=1.0, gamma=0.97)),
        ('egg_plates.png', dict(neutral_hue=70.0, floor=0.03)),
    ],
}


def params_for(family, name):
    p = FAMILIES[family]
    for pat, kw in OVERRIDES.get(family, []):
        if fnmatch(name, pat):
            return replace(p, **kw)
    return p


# ---------------------------------------------------------------------------------------------- the grade


def _hue_modes(h, C, max_modes=3, min_share=0.15):
    """Main hues (radians) of an image: peaks of its chroma-weighted, circularly smoothed hue histogram."""
    bins = 72
    hist, _ = np.histogram(np.mod(h, 2 * np.pi), bins=bins, range=(0, 2 * np.pi), weights=C)
    if hist.sum() <= 1e-9:
        return np.array([]), np.array([])
    k = np.exp(-0.5 * (np.arange(-6, 7) / 2.5) ** 2)
    sm = np.zeros(bins)
    for i, w in zip(range(-6, 7), k):
        sm += w * np.roll(hist, i)
    sm /= sm.sum()
    peaks = [i for i in range(bins) if sm[i] >= sm[i - 1] and sm[i] > sm[(i + 1) % bins]]
    # each peak's share: the mass within +-30 degrees
    share = {i: sum(sm[(i + d) % bins] for d in range(-6, 7)) for i in peaks}
    peaks = sorted(peaks, key=lambda i: -share[i])
    keep = []
    for i in peaks:
        if share[i] < min_share and keep:
            break
        if all(min(abs(i - j), bins - abs(i - j)) > 8 for j in keep):
            keep.append(i)
        if len(keep) == max_modes:
            break
    centres = (np.array(keep) + 0.5) * (2 * np.pi / bins)
    return centres, np.array([share[i] for i in keep])


# An atlas's empty space (and its black tyres and grilles) is near black: OKLab L below this is left alone.
ATLAS_BG_L = 0.12


def grade_rgb(srgb, p: Grade):
    """The vibrant grade of one sRGB image (float32 0..1, H x W x 3)."""
    s = srgb.shape[1] / 1024.0  # filter sizes are given at 1024 px
    lab = sl.srgb_to_oklab(srgb)
    L = lab[..., 0]
    island = (L > ATLAS_BG_L).astype(np.float32) if p.atlas else None

    def blur(x, sigma):
        """Gaussian blur; in an atlas, normalised to its islands so the empty space never bleeds in."""
        if island is None:
            return sl.gauss(x, sigma)
        w = sl.gauss(island, sigma)
        mask = island if x.ndim == 2 else island[..., None]
        num = sl.gauss(x * mask, sigma)
        return num / (np.maximum(w, 1e-4) if x.ndim == 2 else np.maximum(w, 1e-4)[..., None])

    # 1. lightness bands
    base = sl.bilateral(L, max(0.8, p.bil_space * s), p.bil_color)
    grain = L - base
    b6 = blur(base, 6.0 * s)
    b32 = blur(base, 32.0 * s)
    shape, stain, low = base - b6, b6 - b32, b32
    mean = float(low.mean()) if island is None else float((low * island).sum() / max(island.sum(), 1.0))
    Lg = mean + (low - mean) * p.macro_keep + stain * p.stain_keep + shape * p.shape_keep + grain * p.grain_keep
    if p.gamma != 1.0:
        Lg = np.power(np.clip(Lg, 0.0, 1.0), p.gamma)
    if p.lift > 0:
        med = float(np.median(Lg))
        Lg = np.where(Lg < med, Lg + (med - Lg) * p.lift, Lg)
    if p.knee < 1.0:
        Lg = np.where(Lg > p.knee, p.knee + (Lg - p.knee) * p.knee_keep, Lg)
    # 2. colour: smooth, pull hues to the main ones, even the chroma out inside each
    ab = blur(lab[..., 1:], max(0.5, p.chroma_sigma * s))
    C = np.hypot(ab[..., 0], ab[..., 1])
    h = np.arctan2(ab[..., 1], ab[..., 0])
    sel = slice(None) if island is None else island > 0.5
    modes, shares = _hue_modes(h[sel].ravel(), C[sel].ravel(), max_modes=p.modes)
    grey = float(C[sel].mean()) < 0.012  # a grey texture: its own hue is mostly noise
    if p.force_hue >= 0:
        modes = np.array([math.radians(p.force_hue)])
    elif grey:
        modes = np.array([math.radians(p.neutral_hue)])
    if len(modes):
        d = np.angle(np.exp(1j * (modes[None, None, :] - h[..., None])))  # signed difference to each mode
        nearest = np.argmin(np.abs(d), axis=-1)
        dn = np.take_along_axis(d, nearest[..., None], axis=-1)[..., 0]
        # A coloured pixel is pulled only when its hue is near a main hue (a red brick showing through sage paint,
        # moss on red tiles or a blue slab among sandstone keep theirs); a near-grey pixel's hue is noise, so it
        # always takes the main hue.
        w0, w1 = p.hue_window
        window = np.clip(1.0 - (np.abs(dn) - math.radians(w0)) / math.radians(max(w1 - w0, 1e-3)), 0.0, 1.0)
        greyish = np.clip(1.0 - (C - GREY_C[0]) / (GREY_C[1] - GREY_C[0]), 0.0, 1.0)
        weight = np.maximum(window, greyish)
        pull = max(p.hue_pull, 0.9) if grey else p.hue_pull
        h = h + dn * pull * weight
        keep = min(p.chroma_keep, 0.35) if grey else p.chroma_keep
        for k in range(len(modes)):
            # the coloured pixels near this hue (a grey pixel keeps its small chroma: black stays black)
            near = (nearest == k) & (window > 0.5) & (C > GREY_C[1])
            if near.any():
                ck = float(C[near].mean())
                C[near] = ck + (C[near] - ck) * keep
    else:
        h = np.full_like(h, math.radians(p.neutral_hue))
        weight = np.ones_like(C)
    # 3. chroma: the gain (capped), then a grey's floor as an even tint of its main hue. The tint is added, not
    #    multiplied, so a grey's few coloured specks are not blown up with it.
    main = modes[0] if len(modes) else math.radians(p.neutral_hue)
    cm = float(C[sel].mean())
    scale = min(p.gain, p.cap / cm) if cm > 1e-6 else 1.0
    scale = max(scale, 1.0) if cm <= p.cap else p.cap / cm
    ab = np.stack([C * np.cos(h), C * np.sin(h)], axis=-1) * scale
    deficit = p.floor - cm * scale
    if deficit > 0:
        # only where the pixel is grey or near the main hue: a blue slab among warm ones stays blue
        tint = weight / max(float(weight.mean()), 0.3)
        ab = ab + deficit * tint[..., None] * np.array([math.cos(main), math.sin(main)], np.float32)
    out = np.concatenate([Lg[..., None], ab], axis=-1).astype(np.float32)
    if island is not None:
        out = out * island[..., None] + lab * (1.0 - island[..., None])
    if not np.isfinite(out).all():
        raise ValueError('the grade produced non-finite colours')
    return sl.oklab_to_srgb(out)


def grade_file(src, dst, p: Grade):
    im = Image.open(src)
    mode = im.mode
    rgba = np.asarray(im.convert('RGBA'), np.float32) / 255.0
    rgb = grade_rgb(rgba[..., :3], p)
    out = np.clip(np.round(rgb * 255.0), 0, 255).astype(np.uint8)
    dst.parent.mkdir(parents=True, exist_ok=True)
    if mode in ('RGBA', 'LA', 'P'):
        a = np.asarray(im.convert('RGBA'))[..., 3:4]
        Image.fromarray(np.concatenate([out, a], -1), 'RGBA').save(dst, optimize=True)
    else:
        im_out = Image.fromarray(out, 'RGB')
        if dst.suffix.lower() in ('.jpg', '.jpeg'):
            im_out.save(dst, quality=95, optimize=True)
        else:
            im_out.save(dst, optimize=True)


def grade_array(src, dst, rows, layer_params):
    """A packed ground array (layers stacked vertically): each layer graded with its params, None = copied."""
    im = Image.open(src)
    a = np.asarray(im.convert('RGBA'))
    h = a.shape[0] // rows
    out = a.copy()
    kept = np.asarray(Image.open(dst).convert('RGBA')) if Path(dst).is_file() else None
    for i, p in enumerate(layer_params):
        if p is None:
            continue
        if p == 'keep':
            if kept is not None and kept.shape == a.shape:
                out[i * h:(i + 1) * h] = kept[i * h:(i + 1) * h]
            continue
        layer = a[i * h:(i + 1) * h, :, :3].astype(np.float32) / 255.0
        out[i * h:(i + 1) * h, :, :3] = np.clip(np.round(grade_rgb(layer, p) * 255.0), 0, 255).astype(np.uint8)
    dst.parent.mkdir(parents=True, exist_ok=True)
    mode = 'RGBA' if im.mode == 'RGBA' else 'RGB'
    Image.fromarray(out if mode == 'RGBA' else out[..., :3], mode).save(dst, optimize=True)


# ---------------------------------------------------------------------------------------------- the jobs


def jobs(family):
    """[(source asset path, params, label)] for a family. A texture several materials use is graded once, with the
    params of its first material."""
    use = sets.usage()
    out = []
    if family in ('wervik', 'all'):
        for img in sets.wervik_targets():
            if img.split('/')[-1][:-4] in sets.WERVIK_REBUILT:
                continue  # rebuilt from clean Krea2 raws (krea_wervik.py)
            out.append(('wervik', img, params_for('wervik', img.split('/')[-1])))
    if family in ('worksite', 'all'):
        # the Showhome v3 full map's reviewed list (sets.SHOWHOME_FULL): the worksite, basement, parking, ramp,
        # finished blocks and the props placed there; the core and the playground are the reference
        for img in sets.showhome_full_targets():
            mats = sorted({m for g, m, s in use[img] if s == 'base'})
            label = f'{img.split("/")[-1]}@{mats[0]}'
            out.append(('worksite', img, params_for('worksite', label)))
    if family in ('extraction', 'all'):
        for img in sets.extraction_targets(use):
            if img.endswith('greybox_grid.png'):
                continue
            out.append(('extraction', img, params_for('extraction', img.split('/')[-1])))
    return out


def _code_digest():
    """The grade's own code: a change to it regrades everything."""
    h = hashlib.sha256()
    for f in ('grade.py', 'stylelib.py'):
        h.update((Path(__file__).resolve().parent / f).read_bytes().replace(b'\r\n', b'\n'))
    return h.hexdigest()


def _digest(path, p):
    h = hashlib.sha256(Path(path).read_bytes())
    h.update(json.dumps(asdict(p), sort_keys=True).encode())
    h.update(_code_digest().encode())
    return h.hexdigest()[:20]


def _run_one(job):
    kind, src, dst, p = job
    if kind == 'array':
        rows, layer_params = p
        grade_array(src, dst, rows, layer_params)
    else:
        grade_file(src, dst, p)
    return str(dst)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--family', default='all', choices=['wervik', 'worksite', 'extraction', 'all'])
    ap.add_argument('--only', default=None, help='fnmatch on the file name')
    ap.add_argument('--force', action='store_true')
    a = ap.parse_args()
    log = json.loads(LOG.read_text(encoding='utf-8')) if LOG.is_file() else {}
    todo = []
    planned = jobs(a.family)
    if not a.only:
        # a copy this script made earlier for a texture no longer on its list goes (its own output only: the log
        # says it made it; originals are never touched)
        wanted = {img for _, img, _ in planned} | {'maps/wervik/ground_arrays/albedo_array.png'}
        wanted |= {f'maps/wervik/textures/{n}.png' for n in sets.WERVIK_REBUILT}
        fams = {'wervik', 'wervik_ground', 'worksite', 'extraction'} if a.family == 'all' else {a.family}
        for img in [i for i, e in log.items() if e['family'] in fams and i not in wanted
                    and i.split('/')[-1].rsplit('.', 1)[0] not in sets.OWNED_ELSEWHERE]:
            stale = sets.ASSETS / log[img]['vibrant']
            if stale.is_file() and stale.parent.name.endswith('_vibrant'):
                stale.unlink()
                print('dropped', log[img]['vibrant'], '(left as the original now)')
            del log[img]
        LOG.write_text(json.dumps(log, indent=1, sort_keys=True) + '\n', encoding='utf-8')
    for fam, img, p in planned:
        if a.only and not fnmatch(img.split('/')[-1], a.only):
            continue
        src = sets.ASSETS / img
        dst = sets.ASSETS / sets.vibrant_path(img)
        dig = _digest(src, p)
        if not a.force and dst.is_file() and log.get(img, {}).get('digest') == dig:
            continue
        todo.append((('file', src, dst, p), img, fam, dig, asdict(p)))
    if a.family in ('wervik', 'all') and (not a.only or fnmatch('albedo_array.png', a.only)):
        layers, rows = sets.wervik_array_layers()
        overlays = {'worn_dirt', 'gravel', 'grass_verge_weeds', 'construction_sand', 'worksite_mud_tracks'}
        lp = [None] * rows
        for n, i in layers:
            if n in sets.WERVIK_REBUILT_LAYERS:
                lp[i] = 'keep'  # the rebuilt cobbles (krea_wervik.py): kept from the current vibrant array
            elif n not in overlays:  # the overlay layers are the Showhome's own: in style already
                lp[i] = params_for('wervik_ground', n)
        img = 'maps/wervik/ground_arrays/albedo_array.png'
        src = sets.ASSETS / img
        dst = sets.ASSETS / sets.vibrant_path(img)
        h = hashlib.sha256(src.read_bytes())
        h.update(json.dumps([asdict(x) if isinstance(x, Grade) else x for x in lp], sort_keys=True).encode())
        h.update(_code_digest().encode())
        dig = h.hexdigest()[:20]
        if a.force or not dst.is_file() or log.get(img, {}).get('digest') != dig:
            todo.append((('array', src, dst, (rows, lp)), img, 'wervik_ground', dig,
                         {n: (asdict(lp[i]) if isinstance(lp[i], Grade) else (lp[i] or 'copied'))
                          for n, i in layers}))
    if not todo:
        print('vibrant set up to date')
        return
    with ProcessPoolExecutor(max_workers=6) as ex:  # 4096 px atlases: about 3 GB each in flight
        for (job, img, fam, dig, pd), done in zip(todo, ex.map(_run_one, [t[0] for t in todo])):
            log[img] = dict(family=fam, vibrant=sets.vibrant_path(img), digest=dig, params=pd)
            print('graded', img, '->', sets.vibrant_path(img))
    LOG.parent.mkdir(parents=True, exist_ok=True)
    LOG.write_text(json.dumps(log, indent=1, sort_keys=True) + '\n', encoding='utf-8')
    print(f'{len(todo)} graded')


if __name__ == '__main__':
    main()
