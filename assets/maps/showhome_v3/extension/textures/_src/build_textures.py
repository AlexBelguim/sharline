"""The extension's own painted material families: Krea2 colour with character plus exact procedural structure.

  python assets/maps/showhome_v3/extension/textures/_src/build_textures.py --raw <raw dir> [names ...]

Writes <name>.png (sRGB albedo, RGBA for decals), <name>_normal.png (OpenGL, linear), <name>_orm.png (AO,
roughness, metalness) and <name>_height.png (16-bit, white = high) at 1024 x 1024 (the epoxy floor at 2048) into
extension/textures/, plus manifest.json and a contact sheet in _preview/.

Unlike the v2 library (one flat palette colour with +-4 % brush value), these keep the raw's own hue and mid-scale
breakup, so stains, wear and patches read at eye level. Every joint, tie hole, crack, board, weave, rut and every
height channel is procedural and periodic. No photographic grain: raws are softened before use.
"""
import json
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
OUT = HERE.parent
ROOT = HERE.parents[5]
sys.path.insert(0, str(ROOT / 'assets/maps/showhome/textures/_src'))
import texlib as T  # noqa: E402

S = 1024
FAMILIES = {}


def family(name, raw, repeat, depth, rough, target, use, size=S, metal=0.0, alpha=False):
    FAMILIES[name] = dict(raw=raw, repeat_m=repeat, height_range_m=depth, roughness=rough, metalness=metal,
                          target_linear=list(target), use=use, size=size, alpha=alpha,
                          maps={k: name + s for k, s in (('albedo', '.png'), ('normal', '_normal.png'),
                                                        ('orm', '_orm.png'), ('height', '_height.png'))})


family('ext_concrete_fresh', 'concrete_fresh', 6.0, .002, .74, (.43, .41, .38), 'Fresh poured slab, trowel swirls')
family('ext_concrete_stained', 'concrete_stained', 4.0, .003, .84, (.27, .26, .245), 'Old slab: water, rust, oil')
family('ext_concrete_cracked', 'concrete_stained', 6.0, .005, .86, (.31, .30, .28), 'Cracked slab, repair patches')
family('ext_concrete_formwork', 'concrete_wall', 2.4, .004, .82, (.37, .365, .35),
       'Plywood formwork panels 1.2 x 2.4 m with tie holes; walls, columns, deck edges')
family('ext_concrete_soffit', 'concrete_soffit', 2.4, .003, .9, (.15, .145, .14), 'Dark rough ceiling, panel lines')
family('ext_epoxy_floor', 'epoxy_floor', 8.0, .0015, .5, (.17, .2, .185), 'Worn epoxy garage floor, tyre scuffs',
       size=2048)
family('ext_board_formed', 'board_formed', 2.4, .004, .85, (.35, .345, .33), 'Board-formed wall, 150 mm planks')
family('ext_tarp_blue', 'tarp_blue', 1.5, .003, .62, (.035, .12, .42), 'Blue woven site tarp with creases')
family('ext_mud_wet', 'mud_wet', 3.0, .010, .38, (.085, .062, .044), 'Wet rutted site mud')
family('ext_dirt_gravel', 'dirt_gravel', 2.0, .014, .92, (.29, .235, .18), 'Packed dirt mixed with gravel')
family('ext_dirt_dry', 'dirt_dry', 3.0, .006, .95, (.43, .34, .23), 'Dry sun-cracked sandy dirt')
family('ext_bark', 'bark', 1.0, .012, .9, (.11, .09, .072), 'Stylized tree bark, vertical furrows (V up)')
family('ext_line_paint', 'paint_worn', 2.0, .001, .7, (.72, .71, .67), 'Worn white line paint; tint for yellow')
family('ext_rubber', 'rubber_black', 1.0, .001, .9, (.028, .028, .03), 'Black recycled rubber')
family('ext_sealed_concrete', 'concrete_fresh', 8.0, .0015, .42, (.30, .30, .29),
       'Smooth sealed garage concrete: broad trowel tone, fine aggregate, sheen variation, oil drips and scuffs',
       size=2048)
family('ext_sealed_lane', 'concrete_fresh', 8.0, .002, .5, (.24, .24, .235),
       'Garage driving lane (U across 8 m from the lane edge, V along it): four polished dark wheel paths, tread '
       'scuffs, an oil drip line between them', size=2048)
family('ext_ramp_ribbed', 'concrete_stained', 1.2, .012, .86, (.26, .255, .245),
       'Vehicle ramp concrete: transverse grooves every 120 mm (along U; V runs up the slope), dirt packed in the '
       'grooves, two smoother wheel paths')
family('ext_corrugated', None, 1.2, .03, .55, (.25, .25, .24),
       'Corrugated container steel, ribs every 0.3 m along U (V up), worn paint with rust bleeding from the rib '
       'edges and scrapes; tint per container colour')
family('ext_clay_wet', 'mud_wet', 3.0, .02, .5, (.2, .12, .07),
       'Wet excavated clay: smooth orange-brown faces cut by the bucket teeth (parallel scrapes), shrinkage cracks '
       'where it dried, darker wet seams')
family('ext_rubble', None, 1.1, .06, .9, (.22, .2, .18),
       'Spoil rubble: broken concrete and brick lumps of every size packed in dirt, each lump its own height and tilt')
family('ext_wall_streaks', None, 2.0, .002, .7, (.1, .09, .08),
       'Alpha-masked water streaks and efflorescence running down from a ceiling joint (V up, top = ceiling)',
       alpha=True)
family('ext_digits', None, 1.0, .001, .7, (.75, .74, .7),
       'Alpha-masked stencil-painted digits 0-9 (4 x 4 atlas, row-major from the top-left), arrow in cell 10',
       alpha=True)
family('ext_grate', None, .6, .02, .55, (.05, .05, .052), 'Cast steel drain grate, 30 mm pitch, deep dark slots')
family('ext_debris_net', None, 1.0, .004, .9, (.03, .075, .06),
       'Green knitted scaffold debris netting: diamond knit, the shadowed building showing through the holes, '
       'faded and dirty in patches, a tie line every 0.5 m (U across, V up)')
family('ext_hazard_band', None, 1.0, .001, .6, (.30, .21, .03), 'Worn yellow and black column band, U around')
family('ext_ground_decals', None, 4.0, .012, .7, (.2, .17, .13),
       'Alpha-masked ground decal atlas 2 x 2: wet mud, gravel spill, concrete washout, oil stain', alpha=True)
family('ext_brick', 'brick_wall', .9, .010, .86, (.27, .12, .075),
       'Stretcher bond, 215 x 65 mm bricks, 10 mm recessed mortar; 4 bricks x 12 courses per repeat')
family('ext_brick_stack', 'brick_wall', .9, .006, .86, (.25, .11, .07),
       'Bricks stacked on a pallet: stack bond, 3 mm dark gaps (faces and ends)')
family('ext_paver_diamond', 'paver_stone', 2.4, .012, .82, (.27, .27, .265),
       'Tumbling-block rhombus pavers (200 mm sides) in three greys, bevelled, 8 mm joints; repeat 2.771 x 2.4 m',
       size=2048)
family('ext_paver_diamond_worn', 'paver_stone', 2.4, .014, .86, (.25, .25, .24),
       'The same pavers left: moss and dirt in the joints, a few stones missing or cracked, stains', size=2048)
family('ext_paver_polygon', 'paver_stone', 6.0, .014, .84, (.40, .40, .385),
       'Large irregular stone slabs, 15 mm joints, bevelled, per-slab shade and tilt', size=2048)
family('ext_paver_polygon_worn', 'paver_stone', 6.0, .016, .88, (.37, .37, .35),
       'The same slabs left: grass and moss in the joints, a few slabs missing or cracked, stains', size=2048)
family('ext_paver_basket', 'paver_stone', 1.6, .010, .82, (.20, .195, .19),
       'Basket-weave clay pavers 200 x 100 mm in charcoal and warm grey, bevelled; entrances')
family('ext_stone_cladding', 'stone_cladding', 1.2, .025, .9, (.22, .2, .175), 'Split-face stacked stone feature wall')
family('ext_soil_rich', 'soil_rich', 1.5, .02, .95, (.07, .05, .036), 'Dark planting soil with mulch chips')
family('ext_wood_weathered', 'wood_weathered', 1.2, .012, .78, (.16, .11, .075),
       'Weathered hardwood boards along V, 120 mm boards with 6 mm gaps')
family('ext_wood_grain', 'wood_weathered', 1.2, .009, .76, (.15, .105, .072),
       'Weathered hardwood grain without board gaps (slats, posts, decks cut per board); grain along V')
FAMILIES['ext_paver_diamond']['repeat_uv'] = [round(8 * .2 * 3 ** .5, 5), 2.4]
FAMILIES['ext_paver_diamond_worn']['repeat_uv'] = [round(8 * .2 * 3 ** .5, 5), 2.4]

YX = {}


def grid(n):
    if n not in YX:
        YX[n] = np.mgrid[0:n, 0:n].astype(np.float32)
    return YX[n]


def raw(name, raw_dir, n):
    im = Image.open(Path(raw_dir) / f'{name}.png').convert('RGB')
    if im.size != (n, n):
        im = im.resize((n, n), Image.Resampling.LANCZOS)
    a = np.asarray(im, np.float32) / 255
    # Remove the raw's broad light fall-off, then wrap with minimum-error quilting cuts (crisp features stay
    # crisp and unmirrored), and finally cross-fade only the softest band so no low-frequency step remains.
    a = np.clip(T.flatten(a, 160 * n / S, .8), 0, 1)
    a = T.quilt_cut(a, .16, 1.5, 12)
    a = T.xfade(a, .05, 40 * n / S)
    # Soften pixel grain but keep strokes and stains.
    return T.fft_blur(a, .9 * n / S)


def character(srgb, target, contrast):
    """Keep the raw's hue and value pattern, set the linear mean exactly and the luminance spread to `contrast`
    (relative std of linear luminance)."""
    lin = T.to_lin(np.clip(srgb, 0, 1))
    if contrast is None:
        lin *= np.asarray(target, np.float32)[None, None, :] / lin.reshape(-1, 3).mean(0)
        return np.clip(lin, 0, 1)
    lum = T.luminance(lin)
    m = lum.mean()
    rel = (lum - m) / max(m, 1e-6)
    # Soft-clip outliers first, so a few black drips in a raw cannot become holes after the contrast scale.
    k = 2.2 * max(rel.std(), 1e-6)
    rel = k * np.tanh(rel / k)
    scale = contrast / max(rel.std(), 1e-6)
    lin = lin / np.maximum(lum[..., None], 1e-4) * (m * (1 + rel * scale))[..., None]
    lin = np.clip(lin, 1e-4, 1)
    lin *= np.asarray(target, np.float32)[None, None, :] / lin.reshape(-1, 3).mean(0)
    return np.clip(lin, 0, 1)


def noise(n, sigma, seed, aniso=None):
    return T.periodic_noise(n, n, sigma * n / S if aniso is None else None, seed,
                            aniso=None if aniso is None else (aniso[0] * n / S, aniso[1] * n / S))


def panel_grid(n, rep, pw, ph, groove, offset=(0, 0)):
    Y, X = grid(n)
    x = (X / n * rep - offset[0]) % pw
    y = (Y / n * rep - offset[1]) % ph
    d = np.minimum(np.minimum(x, pw - x), np.minimum(y, ph - y))
    f = np.clip((d - groove / 2) / .0015, 0, 1)
    return f * f * (3 - 2 * f), x, y


def holes(n, rep, points, radius):
    """Round periodic recesses at metre positions inside one repeat."""
    Y, X = grid(n)
    out = np.zeros((n, n), np.float32)
    for px, py in points:
        dx = np.abs(X / n * rep - px)
        dy = np.abs(Y / n * rep - py)
        dx = np.minimum(dx, rep - dx)
        dy = np.minimum(dy, rep - dy)
        r = np.sqrt(dx * dx + dy * dy)
        out = np.maximum(out, np.clip(1 - (r / radius) ** 2, 0, 1))
    return out


def cracks(n, seed, count, width_px):
    """Periodic meandering crack lines (sum of integer-cycle sines), value 1 inside the crack."""
    Y, X = grid(n)
    rng = np.random.default_rng(seed)
    out = np.zeros((n, n), np.float32)
    for k in range(count):
        horizontal = k % 2 == 0
        u, v = (X, Y) if horizontal else (Y, X)
        phase = rng.random() * 2 * np.pi
        wave = (.06 * np.sin(2 * np.pi * u / n + phase) + .025 * np.sin(4 * np.pi * u / n + 2 * phase)
                + .012 * np.sin(10 * np.pi * u / n + 3 * phase))
        centre = rng.random()
        dist = np.abs(((v / n - centre - wave) + .5) % 1 - .5) * n
        # Cracks fade in and out along their length so they do not read as ruled lines.
        presence = np.clip(np.sin(2 * np.pi * (u / n * (1 + k % 3)) + phase * 2) * 1.6 + .4, 0, 1)
        w = width_px * (.7 + .5 * np.sin(2 * np.pi * u / n * 7 + phase) ** 2)
        out = np.maximum(out, np.clip(1 - dist / w, 0, 1) * presence)
    return out


def normal_physical(h, rep, depth):
    n = h.shape[0]
    ru, rv = (rep, rep) if np.isscalar(rep) else rep
    hm = h * depth
    dx = (np.roll(hm, -1, 1) - np.roll(hm, 1, 1)) / (2 * ru / n)
    dy = (np.roll(hm, -1, 0) - np.roll(hm, 1, 0)) / (2 * rv / n)
    v = np.stack([-dx, dy, np.ones_like(h)], axis=2)
    v /= np.maximum(np.linalg.norm(v, axis=2, keepdims=True), 1e-8)
    return v * .5 + .5


def build(name, e, raw_dir):
    n = e['size']
    rep = e['repeat_m']
    seed = 9000 + 31 * list(FAMILIES).index(name)
    Y, X = grid(n)
    cavity = np.zeros((n, n), np.float32)
    rough_mod = np.zeros((n, n), np.float32)
    alpha = None
    if name == 'ext_hazard_band':
        stripe = ((X / n * 4 + Y / n * 4) % 1) < .5
        wear = np.clip(noise(n, 40, seed) * .5 + noise(n, 8, seed + 1) * .3 - .9, 0, 1)
        yellow = np.array([.62, .42, .03], np.float32)
        black = np.array([.025, .025, .028], np.float32)
        concrete = np.array([.33, .32, .3], np.float32)
        lin = np.where(stripe[..., None], yellow, black)
        lin = lin * (1 + .08 * noise(n, 20, seed + 3))[..., None]
        lin = lin * (1 - wear[..., None]) + concrete * wear[..., None]
        h = .6 - .4 * wear
        rough_mod = .25 * wear
    elif name == 'ext_ground_decals':
        lin, h, alpha, rough_mod = decal_atlas(n, raw_dir, seed)
    elif name == 'ext_sealed_concrete':
        src = raw(e['raw'], raw_dir, n)
        rng = np.random.default_rng(seed)
        base = T.to_lin(broad(src, n, 50, seed))
        base = base * .45 + base.reshape(-1, 3).mean(0) * .55      # sealed: the pour's clouds only faintly
        grit = noise(n, .5, seed + 1)
        speck = np.clip(np.abs(grit) - 1.6, 0, 1) * np.sign(grit)
        arcs = strokes(n, seed + 2, 40, .05, .2, .003)
        scuff = strokes(n, seed + 3, 30, .03, .25, .002, arc=.12)
        oil = np.zeros((n, n), np.float32)
        for k in range(7):
            oil = np.maximum(oil, blob(n, rng.random(), rng.random(), rng.uniform(.012, .04), seed + 10 + k, 7))
        oil = T.fft_blur(oil, 1.5 * n / S)
        sheen = noise(n, 70, seed + 4)
        lin = base * (1 + .05 * speck + .02 * arcs - .25 * scuff - .45 * oil)[..., None]
        lin = lin * (1 + .04 * noise(n, 25, seed + 5))[..., None]
        h = .55 + .02 * speck + .02 * arcs - .05 * oil
        rough_mod = .1 * sheen - .2 * oil - .08 * scuff
        cavity = .2 * np.clip(-speck, 0, 1)
        lin = character(T.to_srgb(np.clip(lin, 0, 1)), e['target_linear'], None)
    elif name == 'ext_sealed_lane':
        src = raw(e['raw'], raw_dir, n)
        u, v = X / n, Y / n
        base = T.to_lin(broad(src, n, 40, seed))
        base = base * .5 + base.reshape(-1, 3).mean(0) * .5
        wander = .006 * np.sin(2 * np.pi * v * 2 + 1.3) + .003 * np.sin(2 * np.pi * v * 5)
        paths = np.zeros((n, n), np.float32)
        for c in (.11, .33, .55, .77):
            paths = np.maximum(paths, np.exp(-((u - c - wander) / .05) ** 2) * .45)
        tread = (np.sin(2 * np.pi * v * 160) * .5 + .5) * paths * np.clip(noise(n, 6, seed + 1) + .3, 0, 1)
        drip = np.zeros((n, n), np.float32)
        rng = np.random.default_rng(seed)
        for c in (.22, .66):
            for k in range(14):
                drip = np.maximum(drip, blob(n, c + rng.normal(0, .01), rng.random(), rng.uniform(.006, .016), seed + 20 + k, 6))
        drip = T.fft_blur(drip, 1.2 * n / S)
        lin = base * (1 - .3 * paths - .08 * tread - .5 * drip)[..., None] * (1 + .04 * noise(n, 20, seed + 2))[..., None]
        h = .55 - .03 * paths + .01 * tread - .03 * drip
        rough_mod = -.22 * paths - .25 * drip + .06 * noise(n, 40, seed + 3)
        lin = character(T.to_srgb(np.clip(lin, 0, 1)), e['target_linear'], None)
    elif name == 'ext_ramp_ribbed':
        src = raw(e['raw'], raw_dir, n)
        u, v = X / n, Y / n
        base = T.to_lin(broad(src, n, 12, seed))
        base = base * .6 + base.reshape(-1, 3).mean(0) * .4
        g = (v * 10) % 1
        groove = np.clip(1 - np.abs(g - .5) / .09, 0, 1) ** .7
        lip = np.exp(-((g - .41) / .03) ** 2) + np.exp(-((g - .59) / .03) ** 2)
        wheel = np.exp(-((u - .27) / .08) ** 2) + np.exp(-((u - .73) / .08) ** 2)
        grit = noise(n, 1.0, seed + 1)
        lin = base * (1 - .55 * groove + .06 * lip - .08 * wheel + .04 * grit)[..., None]
        lin = lin * (1 - .25 * groove[..., None]) + np.array([.05, .04, .03], np.float32) * .25 * groove[..., None]
        h = .75 - .65 * groove + .03 * grit * (1 - groove) - .04 * wheel
        cavity = .7 * groove
        rough_mod = -.12 * wheel + .05 * groove
        lin = character(T.to_srgb(np.clip(lin, 0, 1)), e['target_linear'], None)
    elif name == 'ext_corrugated':
        u, v = X / n, Y / n
        w = (u * 4) % 1
        rib = np.clip(np.minimum(np.abs(w - .25), np.abs(w - .75)) * -8 + 1.4, 0, 1)
        ramp_ = np.clip(1 - np.abs(w - .5) * 4, 0, 1)
        edge = np.clip(1 - np.abs(np.abs(w - .5) - .25) * 30, 0, 1)
        rust = np.clip(noise(n, 30, seed) * .6 + noise(n, 4, seed + 1) * .4 - .55, 0, 1)
        streak = np.clip(noise(n, 1, seed + 2, aniso=(60, 1.5)) - .8, 0, 1) * (1 - v) ** .5
        scrape = strokes(n, seed + 3, 18, .05, .3, .002, arc=.1)
        paint = np.ones((n, n, 3), np.float32) * .55 * (1 + .06 * noise(n, 40, seed + 4))[..., None]
        rustc = np.array([.16, .07, .03], np.float32)
        r = np.clip(rust + .7 * streak * edge + .4 * edge * rust, 0, 1)
        lin = paint * (1 - r[..., None]) + rustc * r[..., None]
        lin = lin * (1 - .12 * ramp_[..., None]) * (1 + .3 * scrape[..., None])
        h = .5 + .45 * (np.clip(np.abs(w - .5) * 4 - .5, 0, 1) * 2 - 1) * .5 - .05 * rust
        rough_mod = .3 * r - .1 * scrape
        cavity = .3 * r
        lin = np.clip(lin, 0, 1)
    elif name == 'ext_clay_wet':
        src = raw(e['raw'], raw_dir, n)
        u, v = X / n, Y / n
        base = T.to_lin(broad(src, n, 20, seed))
        clay = np.array([.32, .16, .07], np.float32) * (1 + .12 * noise(n, 25, seed))[..., None]
        lin = clay * .7 + base * .3
        teeth = np.clip(np.sin(2 * np.pi * (u * 9 + .15 * noise(n, 30, seed + 1))) * 1.5 - .6, 0, 1) * \
            np.clip(noise(n, 40, seed + 2) + .5, 0, 1)
        cr = cracks(n, seed + 3, 9, 1.0 * n / S) * np.clip(noise(n, 50, seed + 4) - .2, 0, 1)
        wet = np.clip(noise(n, 35, seed + 5) - .3, 0, 1)
        lin = lin * (1 - .2 * teeth - .5 * cr)[..., None] * (1 - .3 * wet)[..., None]
        h = .55 - .25 * teeth - .5 * cr + .05 * noise(n, 3, seed + 6)
        rough_mod = -.3 * wet + .1 * cr
        cavity = .8 * cr
        lin = np.clip(lin, 0, 1)
    elif name == 'ext_rubble':
        rng = np.random.default_rng(seed)
        u, v = X / n, Y / n
        pts = rng.random((70, 2))
        d1 = np.full((n, n), 9.0, np.float32)
        d2 = np.full((n, n), 9.0, np.float32)
        ids = np.zeros((n, n), np.int32)
        for i, (qx, qy) in enumerate(pts):
            for ox in (-1, 0, 1):
                for oy in (-1, 0, 1):
                    dd = np.sqrt((u - qx - ox) ** 2 + (v - qy - oy) ** 2)
                    closer = dd < d1
                    d2 = np.where(closer, d1, np.minimum(d2, dd))
                    ids = np.where(closer, i, ids)
                    d1 = np.where(closer, dd, d1)
        edge = (d2 - d1)
        lump = np.clip(edge / .02, 0, 1)
        kind = rng.random(70)[ids]
        tone = rng.normal(0, .12, 70).astype(np.float32)[ids]
        concrete = np.array([.34, .33, .31], np.float32)
        brick = np.array([.3, .11, .06], np.float32)
        dirt = np.array([.12, .085, .055], np.float32)
        col = np.where((kind < .3)[..., None], brick, concrete) * (1 + tone)[..., None]
        col = col * (1 + .15 * noise(n, 2, seed + 1))[..., None]
        lin = col * lump[..., None] + dirt * (1 - lump[..., None])
        tilt = rng.normal(0, .25, (70, 2)).astype(np.float32)
        hgt = rng.uniform(.4, 1.0, 70).astype(np.float32)[ids]
        slope = (tilt[ids, 0] * (u - pts[ids, 0]) + tilt[ids, 1] * (v - pts[ids, 1])) * 3
        h = np.clip(lump ** .5 * (hgt + slope) * .8, 0, 1) + .05 * noise(n, 1.5, seed + 2)
        cavity = .7 * (1 - lump)
        rough_mod = .05 * (1 - lump)
    elif name == 'ext_wall_streaks':
        rng = np.random.default_rng(seed)
        u, v = X / n, Y / n          # image rows: v = 0 at the top (the ceiling joint)
        a = np.zeros((n, n), np.float32)
        white = np.zeros((n, n), np.float32)
        for k in range(26):
            c, w = rng.random(), rng.uniform(.004, .03)
            length = rng.uniform(.2, .95)
            du = np.abs(((u - c - .01 * np.sin(v * 9 + k)) + .5) % 1 - .5)
            core = np.exp(-(du / w) ** 2)
            fade = np.clip(1 - v / length, 0, 1) ** .7
            a = np.maximum(a, core * fade * rng.uniform(.5, 1))
            white = np.maximum(white, np.exp(-((du - w * 1.3) / (w * .4)) ** 2) * fade * (k % 3 == 0))
        a = np.maximum(a, np.clip(1 - v / .06, 0, 1) * .8)     # the wet band along the joint itself
        a = a * np.clip(noise(n, 4, seed + 1) * .3 + .9, 0, 1)
        dark = np.array([.035, .033, .03], np.float32)
        lin = dark * np.ones((n, n, 3), np.float32)
        lin = lin * (1 - white[..., None]) + np.array([.42, .42, .4], np.float32) * white[..., None]
        alpha = (np.maximum(a, white * .8) > .35).astype(np.float32)
        h = .5 + .02 * white
        rough_mod = -.3 * a
    elif name == 'ext_digits':
        from PIL import ImageDraw
        img = Image.new('L', (n, n), 0)
        d = ImageDraw.Draw(img)
        cell = n // 4
        segs = {'a': (.22, .12, .78, .2), 'b': (.7, .14, .8, .48), 'c': (.7, .52, .8, .86), 'd': (.22, .8, .78, .88),
                'e': (.2, .52, .3, .86), 'f': (.2, .14, .3, .48), 'g': (.22, .46, .78, .54)}
        digits = ['abcdef', 'bc', 'abged', 'abgcd', 'fgbc', 'afgcd', 'afgedc', 'abc', 'abcdefg', 'abcdfg']
        for i, on in enumerate(digits):
            ox, oy = (i % 4) * cell, (i // 4) * cell
            for sname in on:
                x0, y0, x1, y1 = segs[sname]
                # Stencil bridges: each bar is broken at its middle like a cut stencil.
                if x1 - x0 > y1 - y0:
                    mid = (x0 + x1) / 2
                    for a0, a1 in ((x0, mid - .025), (mid + .025, x1)):
                        d.rectangle([ox + a0 * cell, oy + y0 * cell, ox + a1 * cell, oy + y1 * cell], fill=255)
                else:
                    d.rectangle([ox + x0 * cell, oy + y0 * cell, ox + x1 * cell, oy + y1 * cell], fill=255)
        ox, oy = (10 % 4) * cell, (10 // 4) * cell
        d.polygon([(ox + .5 * cell, oy + .12 * cell), (ox + .85 * cell, oy + .5 * cell), (ox + .62 * cell, oy + .5 * cell),
                   (ox + .62 * cell, oy + .88 * cell), (ox + .38 * cell, oy + .88 * cell), (ox + .38 * cell, oy + .5 * cell),
                   (ox + .15 * cell, oy + .5 * cell)], fill=255)
        m = np.asarray(img, np.float32) / 255
        wear = np.clip(noise(n, 3, seed) * .5 + noise(n, 1, seed + 1) * .3 + .75, 0, 1)
        alpha = ((m * wear) > .5).astype(np.float32)
        lin = np.ones((n, n, 3), np.float32) * np.array([.75, .74, .7], np.float32)
        h = .5 + .1 * alpha
        rough_mod = np.zeros((n, n), np.float32)
    elif name == 'ext_grate':
        u, v = X / n * 20, Y / n * 2
        slot = (np.abs((u % 1) - .5) < .2) & (np.abs((v % 1) - .5) < .46)
        rust = np.clip(noise(n, 20, seed) * .5 + .3, 0, 1)
        steel = np.array([.06, .06, .062], np.float32) * (1 + .3 * noise(n, 2, seed + 1))[..., None]
        steel = steel * (1 - rust[..., None]) + np.array([.09, .045, .025], np.float32) * rust[..., None]
        lin = np.where(slot[..., None], np.array([.004, .004, .004], np.float32), steel)
        h = np.where(slot, .0, .8 + .05 * noise(n, 2, seed + 2))
        cavity = slot.astype(np.float32) * .9
        rough_mod = .2 * rust
    elif name == 'ext_debris_net':
        # Diamond knit at 25 mm pitch: strands lift and catch light, holes show the dark scaffold behind.
        u, v = X / n * 40, Y / n * 40
        a = np.abs(((u + v) % 1) - .5)
        b = np.abs(((u - v) % 1) - .5)
        strand = np.clip(1 - np.minimum(a, b) / .16, 0, 1)
        knot = np.clip(1 - np.hypot(np.minimum(a, b), np.maximum(a, b) - .5) / .2, 0, 1)
        strand = np.maximum(strand, knot)
        fade = np.clip(noise(n, 60, seed) * .5 + .5, 0, 1)
        dirt = np.clip(noise(n, 25, seed + 1) - .6, 0, 1)
        tie = np.exp(-((((Y / n) * 2) % 1 - .5) / .006) ** 2)
        green = np.array([.035, .11, .08], np.float32) * (1 + .5 * fade)[..., None]
        green = green * (1 - .5 * dirt[..., None]) + np.array([.05, .045, .035], np.float32) * dirt[..., None]
        hole = np.array([.012, .016, .016], np.float32)
        lin = hole * (1 - strand[..., None]) + green * strand[..., None]
        lin = lin * (1 - tie[..., None]) + np.array([.18, .17, .15], np.float32) * tie[..., None]
        h = .25 + .6 * strand + .15 * tie
        cavity = .5 * (1 - strand)
        rough_mod = -.1 * strand
    else:
        src = raw(e['raw'], raw_dir, n)
        lum = T.luminance(T.to_lin(src))
        lo = T.fft_blur(lum, 10 * n / S)
        detail = (lum - lo) / max(lum.std(), 1e-6)
        contrast = .22
        h = .5 + .25 * T.normalise_detail(T.fft_blur(lum, 2.5 * n / S)) * .35
        if name == 'ext_concrete_fresh':
            # Broad raw tone, then many faint random trowel arcs and fine float marks (no single swirl to repeat).
            arcs = strokes(n, seed, 60, .04, .16, .004)
            fine = noise(n, 2.5, seed + 3)
            src = broad(src, n, 40, seed) * (1 + (.035 * arcs - .012 * fine + .02 * noise(n, 60, seed + 4)))[..., None]
            h = .5 + .07 * arcs + .02 * fine + .05 * noise(n, 60, seed + 5)
            contrast = .1
        elif name == 'ext_concrete_stained':
            pits = np.clip(noise(n, 1.4, seed + 2) - 2.2, 0, 1)
            h = .55 + .06 * detail - .5 * pits
            cavity = .6 * pits
            contrast = .26
            rough_mod = -.18 * np.clip(-T.normalise_detail(lo), 0, 2) / 2
        elif name == 'ext_concrete_cracked':
            # Broad stained tone; meandering cracks and two irregular, differently sized repair patches.
            c = cracks(n, seed, 6, 1.8 * n / S)
            patch = np.clip(blob(n, .3, .62, .13, seed + 7, 6) + blob(n, .74, .21, .08, seed + 8, 6), 0, 1)
            patch = T.fft_blur((patch > .5).astype(np.float32), .8 * n / S)
            mottle = noise(n, 45, seed + 9) * .05 + noise(n, 6, seed + 10) * .02
            src = broad(src, n, 30, seed) * (1 + mottle)[..., None]
            src = src * (1 - .2 * patch[..., None]) + np.array([.1, .105, .11]) * patch[..., None]
            h = .6 + .03 * noise(n, 3, seed + 11) - .55 * c + .04 * patch
            cavity = .9 * c
            contrast = .16
        elif name in ('ext_concrete_formwork', 'ext_concrete_soffit'):
            face, px, py = panel_grid(n, rep, 1.2, 2.4, .006, (.6, 0))
            tie = holes(n, rep, [(x, y) for x in (.3, .9, 1.5, 2.1) for y in (.3, 1.5)], .018)
            grain = noise(n, 1, seed + 4, aniso=(30, 1.5)) if name == 'ext_concrete_formwork' else 0 * X
            h = .55 + .04 * detail + .03 * grain - .35 * (1 - face) - .5 * tie
            cavity = .7 * (1 - face) + .8 * tie
            contrast = .18 if name == 'ext_concrete_formwork' else .11
            # Each plywood sheet cured a slightly different shade.
            ids = (np.floor((X / n * rep - .6) / 1.2) % 2 + 2 * (np.floor(Y / n * rep / 2.4) % 1)).astype(int)
            shade = np.random.default_rng(seed).normal(0, .05, 4)[ids]
            src = src * (1 + shade[..., None])
        elif name == 'ext_epoxy_floor':
            # Broad green-grey tone; worn patches from noise at three scales; many thin random tyre scuff arcs.
            worn = np.clip(noise(n, 90, seed) * .55 + noise(n, 30, seed + 1) * .35 + noise(n, 8, seed + 2) * .2 - .55, 0, 1)
            scuffs = .55 * strokes(n, seed + 3, 40, .6, 1.4, .004, arc=.05)
            concrete = np.array([.30, .29, .27], np.float32)
            base = T.to_lin(broad(src, n, 40, seed))
            lin_e = base * (1 - .55 * worn[..., None]) + concrete * .55 * worn[..., None]
            lin_e = lin_e * (1 - .35 * scuffs[..., None])
            src = T.to_srgb(np.clip(lin_e, 0, 1))
            h = .6 + .02 * noise(n, 4, seed + 4) - .25 * worn
            rough_mod = .35 * worn - .15 * scuffs
            contrast = .16
        elif name == 'ext_board_formed':
            board = (Y / n * rep) % .15
            joint = np.clip(1 - np.minimum(board, .15 - board) / .004, 0, 1)
            grain = noise(n, 1, seed + 6, aniso=(1.2, 40))
            ids = np.floor(Y / n * rep / .15).astype(int) % 16
            shade = np.random.default_rng(seed).normal(0, .045, 16)[ids]
            h = .55 + .06 * grain + .03 * detail - .45 * joint + shade * .6
            cavity = .6 * joint
            src = src * (1 + shade[..., None])
            contrast = .2
        elif name == 'ext_tarp_blue':
            weave = (np.sin(2 * np.pi * X / n * rep / .006) * np.sin(2 * np.pi * Y / n * rep / .006))
            crease = noise(n, 18, seed, aniso=(5, 60)) * .6 + noise(n, 30, seed + 1) * .4
            h = .5 + .12 * crease + .04 * weave
            cavity = .25 * np.clip(-crease, 0, 2)
            contrast = .24
        elif name == 'ext_mud_wet':
            # One pair of wandering wheel ruts and a few irregular puddles, over the raw's broad mud tone only.
            wander = .05 * np.sin(2 * np.pi * Y / n + seed) + .02 * np.sin(6 * np.pi * Y / n + 2 * seed)
            u = X / n - .5 - wander
            rut = np.exp(-((np.abs(u) - .16) / .045) ** 2)
            pud = np.clip(blob(n, .34, .3, .07, seed + 1, 6) + blob(n, .66, .74, .05, seed + 2, 6) + blob(n, .5, .52, .04, seed + 3, 5), 0, 1)
            lumps = noise(n, 3, seed + 4)
            src = broad(src, n, 18, seed) * (1 + .08 * lumps - .25 * rut)[..., None]
            src = src * (1 - .4 * pud[..., None]) + np.array([.05, .06, .065]) * .4 * pud[..., None]
            h = .55 + .06 * lumps + .06 * noise(n, 20, seed + 5) - .3 * rut - .2 * pud
            rough_mod = -.2 * rut - .3 * pud
            contrast = .22
        elif name == 'ext_dirt_gravel':
            pts = np.random.default_rng(seed).random((420, 2))
            best = np.full((n, n), 9, np.float32)
            for px, py in pts:
                dx = np.abs(X / n - px)
                dy = np.abs(Y / n - py)
                dx = np.minimum(dx, 1 - dx)
                dy = np.minimum(dy, 1 - dy)
                best = np.minimum(best, np.sqrt(dx * dx + dy * dy))
            stone = np.clip(1 - best / .012, 0, 1) ** .6
            h = .35 + .55 * stone + .05 * detail
            cavity = .3 * (1 - stone) * np.clip(best * 60, 0, 1)
            grey = np.array([.55, .55, .55], np.float32)
            src = src * (1 - .35 * stone[..., None]) + grey * .35 * stone[..., None]
            contrast = .26
        elif name == 'ext_dirt_dry':
            c = cracks(n, seed, 9, 1.4 * n / S)
            h = .55 + .06 * detail - .45 * c
            cavity = .5 * c
            contrast = .18
        elif name == 'ext_bark':
            furrow = np.abs(np.sin(np.pi * (X / n * 9 + .25 * noise(n, 40, seed, aniso=(120, 10)))))
            plates = np.clip(furrow ** .4, 0, 1)
            h = .2 + .7 * plates + .05 * detail
            cavity = .7 * (1 - plates)
            contrast = .24
        elif name == 'ext_line_paint':
            chips = np.clip(noise(n, 3, seed) * .6 + noise(n, 25, seed + 1) * .6 - 1.3, 0, 1)
            chips = np.clip(chips * 4, 0, 1)
            concrete = np.array([.25, .245, .23], np.float32)
            white = np.array([.78, .77, .73], np.float32) * (1 + .04 * noise(n, 12, seed + 2))[..., None]
            lin_ = white * (1 - chips[..., None]) + concrete * chips[..., None]
            src = T.to_srgb(lin_)
            h = .7 - .5 * chips
            contrast = .12
        elif name == 'ext_rubber':
            h = .5 + .1 * detail
            contrast = .25
        elif name in ('ext_brick', 'ext_brick_stack'):
            stack = name == 'ext_brick_stack'
            u, v = X / n * rep, Y / n * rep
            course = np.floor(v / .075)
            off = 0 * course if stack else (course % 2) * .1125
            bu, bv = (u + off) % .225, v % .075
            d = np.minimum(np.minimum(bu, .225 - bu), np.minimum(bv, .075 - bv))
            face = np.clip((d - (.0015 if stack else .005)) / .002, 0, 1)
            face = face * face * (3 - 2 * face)
            ids = (course.astype(int) % 12) * 4 + (np.floor((u + off) / .225).astype(int) % 4)
            # Per-brick colour: the raw's own colour around the brick's centre, plus a random burn.
            cu = ((np.arange(48) % 4) * .225 + .1125 - (0 if stack else 1) * ((np.arange(48) // 4) % 2) * .1125) % rep
            cv = (np.arange(48) // 4) * .075 + .0375
            src_lin = T.to_lin(src)
            rng = np.random.default_rng(seed)
            colours = []
            for a, b in zip(cu, cv):
                i, j = int(b / rep * n), int(a / rep * n)
                patch = src_lin[max(i - 6, 0):i + 6, max(j - 20, 0):j + 20].reshape(-1, 3).mean(0)
                colours.append(patch * rng.uniform(.75, 1.2) * (rng.uniform(.4, .65) if rng.random() < .12 else 1))
            colours = np.array(colours, np.float32)
            mortar = np.array([.03, .026, .022] if stack else [.36, .345, .32], np.float32)
            body = colours[ids] * (1 + .25 * detail[..., None] * .3)
            src = T.to_srgb(np.clip(body * face[..., None] + mortar * (1 - face[..., None]), 0, 1))
            h = .2 + .62 * face + .04 * detail * face
            cavity = .5 * (1 - face)
            contrast = None
            rough_mod = .06 * (1 - face)
        elif name.startswith('ext_paver_'):
            src, h, cavity, rough_mod = pavers(name, e, n, src, seed)
            contrast = None
            if 'repeat_uv' in e:
                rep = tuple(e['repeat_uv'])
        elif name == 'ext_stone_cladding':
            hh = T.normalise_detail(T.fft_blur(lum, 1.5 * n / S))
            h = .5 + .22 * hh
            cavity = .45 * np.clip(-hh - .6, 0, 2) / 2
            contrast = .3
        elif name == 'ext_soil_rich':
            hh = T.normalise_detail(T.fft_blur(lum, 1.2 * n / S))
            h = .5 + .2 * hh + .06 * noise(n, 30, seed)
            cavity = .3 * np.clip(-hh, 0, 2) / 2
            contrast = .32
        elif name in ('ext_wood_weathered', 'ext_wood_grain'):
            u = X / n * rep
            bu = u % .126
            gap = np.clip(1 - np.minimum(bu, .126 - bu) / .004, 0, 1) * (name == 'ext_wood_weathered')
            ids = np.floor(u / .126).astype(int) % 10
            rng = np.random.default_rng(seed)
            shade = rng.normal(0, .11, 10).astype(np.float32)[ids]
            # Procedural grain along V (the raw only gives the palette): long streaks, fine rings, a few knots.
            grain = .6 * noise(n, 1, seed + 8, aniso=(70, 4.5)) + .4 * noise(n, 1, seed + 10, aniso=(40, 1.6))
            warp = noise(n, 1, seed + 9, aniso=(90, 10))
            rings = np.sin(2 * np.pi * (u / .045 + 1.2 * warp + ids * .37)) ** 3
            knots = np.zeros((n, n), np.float32)
            for _ in range(5):
                kx, ky = rng.random(), rng.random()
                dx = np.minimum(np.abs(X / n - kx), 1 - np.abs(X / n - kx)) * rep / .025
                dy = np.minimum(np.abs(Y / n - ky), 1 - np.abs(Y / n - ky)) * rep / .06
                knots = np.maximum(knots, np.clip(1 - np.sqrt(dx * dx + dy * dy), 0, 1))
            lum_w = np.clip(.55 + .16 * grain + .12 * rings - .45 * knots + shade - .35 * gap, 0, 1)
            pal = T.to_lin(src).reshape(-1, 3)
            order = np.argsort(T.luminance(pal))
            dark, light = pal[order[len(order) // 12]], pal[order[-len(order) // 12]]
            src = T.to_srgb(dark[None, None, :] + (light - dark)[None, None, :] * lum_w[..., None])
            detail = (lum_w - lum_w.mean()) / max(lum_w.std(), 1e-6)
            # Real depth: open grain lines, raised ring ridges, sunken knots and deep board gaps.
            h = .55 + .22 * grain + .12 * rings - .3 * knots - .6 * gap
            cavity = .7 * gap + .25 * np.clip(-grain, 0, 2) / 2
            contrast = .26
        lin = character(src, e['target_linear'], contrast)
    h = np.clip(h, 0, 1)
    lin = lin * (1 - .35 * cavity[..., None])
    if name not in ('ext_ground_decals', 'ext_hazard_band', 'ext_wall_streaks', 'ext_digits', 'ext_sealed_concrete',
                    'ext_sealed_lane', 'ext_ramp_ribbed', 'ext_corrugated', 'ext_clay_wet'):
        lin *= np.asarray(e['target_linear'], np.float32)[None, None, :] / np.maximum(lin.reshape(-1, 3).mean(0), 1e-5)
    alb = T.to_srgb(np.clip(lin, 0, 1))
    if alpha is not None:
        alb = np.concatenate([alb, alpha[..., None]], axis=2)
    norm = normal_physical(h, rep, e['height_range_m'])
    ao = np.clip(1 - .45 * cavity, .45, 1)
    rough = np.clip(e['roughness'] + rough_mod, .05, 1)
    orm = np.stack([ao, rough, np.full_like(h, e['metalness'])], axis=2)
    T.save(alb, OUT / e['maps']['albedo'])
    T.save(norm, OUT / e['maps']['normal'])
    T.save(orm, OUT / e['maps']['orm'])
    Image.fromarray(np.round(h * 65535).astype(np.uint16), mode='I;16').save(OUT / e['maps']['height'])
    return alb


def strokes(n, seed, count, rmin, rmax, width, arc=.35):
    """Random partial circular strokes (trowel arcs, tyre scuffs) placed anywhere in the periodic tile."""
    Y, X = grid(n)
    rng = np.random.default_rng(seed)
    out = np.zeros((n, n), np.float32)
    for _ in range(count):
        cx, cy, r = rng.random(), rng.random(), rng.uniform(rmin, rmax)
        phi, w = rng.uniform(0, 2 * np.pi), width * rng.uniform(.6, 1.4)
        dx = (X / n - cx + .5) % 1 - .5
        dy = (Y / n - cy + .5) % 1 - .5
        ring = np.exp(-((np.sqrt(dx * dx + dy * dy) - r) / w) ** 2)
        window = np.clip((np.cos(np.arctan2(dy, dx) - phi) - (1 - 2 * arc)) / (2 * arc), 0, 1)
        out = np.maximum(out, ring * window * rng.uniform(.5, 1))
    return out


def broad(src, n, sigma, seed=0):
    """No raw shape survives to repeat in a 2 x 2 wrap: the raw's mean colour and only its finest painted strokes
    (a 5 px high-pass), over procedural tone at two scales with many patches per tile (sigma is the broad scale)."""
    lin = T.to_lin(np.clip(src, 0, 1))
    mean = lin.reshape(-1, 3).mean(0)
    fine = lin - T.fft_blur(lin, 5 * n / S)
    tone = 1 + .10 * noise(n, sigma * 1.6, seed + 71) + .06 * noise(n, sigma * .45, seed + 72)
    return T.to_srgb(np.clip(mean[None, None, :] * tone[..., None] + .6 * fine, 0, 1))


def stone_ids(name, e, n):
    """(face 0..1 with a rounded 7 mm bevel, unique stone id, pattern tone index) for one paver layout."""
    Y, X = grid(n)
    if 'diamond' in name:
        ru, rv = e['repeat_uv']
        a = .2
        W = a * 3 ** .5
        R, Cn = int(round(rv / (1.5 * a))), int(round(ru / W))
        px, py = X / n * ru, Y / n * rv
        best = np.full((n, n), 9.0, np.float32)
        dx = np.zeros((n, n), np.float32)
        dy = np.zeros((n, n), np.float32)
        cell = np.zeros((n, n), np.int32)
        for row in range(-1, R + 2):
            for col in range(-1, Cn + 2):
                cx = col * W + (row % 2) * W / 2
                cy = row * 1.5 * a
                ddx, ddy = px - cx, py - cy
                dist = ddx * ddx + ddy * ddy
                take = dist < best
                best[take] = dist[take]
                dx[take] = ddx[take]
                dy[take] = ddy[take]
                cell[take] = (row % R) * Cn + (col % Cn)
        ang = (np.degrees(np.arctan2(-dy, dx)) + 360) % 360
        sector = np.where((ang >= 30) & (ang < 150), 0, np.where((ang >= 150) & (ang < 270), 1, 2))
        r_in = a * 3 ** .5 / 2
        edge = np.full((n, n), 9.0, np.float32)
        for k in range(6):
            t = math.radians(k * 60)
            edge = np.minimum(edge, r_in - (dx * math.cos(t) - dy * math.sin(t)))
        for t in (30, 150, 270):
            t = math.radians(t)
            ux, uy = math.cos(t), -math.sin(t)
            along = dx * ux + dy * uy
            perp = np.abs(dx * uy - dy * ux)
            edge = np.minimum(edge, np.where(along > 0, perp, np.sqrt(dx * dx + dy * dy)))
        ids = cell * 3 + sector
        joint = .004
        tone = sector
    elif 'polygon' in name:
        rep = e['repeat_m']
        rng = np.random.default_rng(31)
        pts = rng.random((80, 2))
        u, v = X / n, Y / n
        d1 = np.full((n, n), 9.0, np.float32)
        ids = np.zeros((n, n), np.int32)
        p1 = np.zeros((n, n, 2), np.float32)
        for i, (qx, qy) in enumerate(pts):
            for ox in (-1, 0, 1):
                for oy in (-1, 0, 1):
                    dd = (u - qx - ox) ** 2 + (v - qy - oy) ** 2
                    closer = dd < d1
                    d1 = np.where(closer, dd, d1)
                    ids = np.where(closer, i, ids)
                    p1[closer] = (qx + ox, qy + oy)
        edge = np.full((n, n), 9.0, np.float32)
        for i, (qx, qy) in enumerate(pts):
            for ox in (-1, 0, 1):
                for oy in (-1, 0, 1):
                    bx, by = qx + ox, qy + oy
                    sx, sy = bx - p1[..., 0], by - p1[..., 1]
                    span = np.sqrt(sx * sx + sy * sy)
                    other = span > 1e-6
                    d2 = (u - bx) ** 2 + (v - by) ** 2
                    dist = (d2 - d1) / (2 * np.maximum(span, 1e-6))
                    edge = np.where(other, np.minimum(edge, dist), edge)
        edge = edge * rep
        joint = .0075
        tone = ids % 3
    else:
        rep = e['repeat_m']
        u, v = X / n * rep, Y / n * rep
        si, sj = np.floor(u / .2).astype(int), np.floor(v / .2).astype(int)
        orient = (si + sj) % 2
        fu, fv = u % .2, v % .2
        half = np.where(orient == 0, np.floor(fv / .1), np.floor(fu / .1)).astype(int)
        inner = np.where(orient == 0, fv % .1, fu % .1)
        edge = np.minimum(np.minimum(np.minimum(fu, .2 - fu), np.minimum(fv, .2 - fv)), np.minimum(inner, .1 - inner))
        M = int(round(rep / .2))
        ids = ((sj % M) * M + (si % M)) * 2 + half
        joint = .003
        tone = (ids * 7 + 3) % 5 // 2
    f = np.clip((edge - joint) / .007, 0, 1)
    return np.sqrt(f * (2 - f)), ids, tone, edge - joint


def pavers(name, e, n, src, seed):
    """Real paver relief: rounded bevels, dark recessed joints, per-stone tone, tilt and stone texture; the worn
    variants add moss and grass in the joints, missing and cracked stones and stains."""
    face, ids, tone, edge = stone_ids(name, e, n)
    worn = name.endswith('_worn')
    rng = np.random.default_rng(seed)
    count = int(ids.max()) + 1
    palettes = {'diamond': [.34, .24, .15], 'polygon': [.42, .38, .34], 'basket': [.11, .2, .3]}
    key = next(k for k in palettes if k in name)
    base = np.asarray(palettes[key], np.float32)[np.clip(tone, 0, 2)]
    jitter = rng.normal(0, .09, count).astype(np.float32)[ids]
    warm = rng.normal(0, .025, (count, 3)).astype(np.float32)[ids]
    if key == 'basket':
        warm += np.array([.03, .0, -.03], np.float32)
    src_lin = T.to_lin(src)
    stone = T.fft_blur(src_lin, 1.0) / src_lin.reshape(-1, 3).mean(0)
    col = (base * (1 + jitter))[..., None] * stone * (1 + warm)
    tilt = rng.normal(0, .06, count).astype(np.float32)[ids]
    h = .12 + (.75 + tilt) * face + .03 * T.normalise_detail(T.luminance(stone)) * face
    jcol = np.array([.05, .046, .04], np.float32)
    cavity = .6 * (1 - face)
    rough = .05 * (1 - face)
    if worn:
        # Dirt in every joint; moss and grass in wandering patches, creeping over the stone edges there.
        patch = np.clip(noise(n, 40, seed + 1) * .6 + noise(n, 9, seed + 2) * .5 - .1, 0, 1)
        tufts = np.clip(noise(n, 1.2, seed + 7) * .5 + .5, 0, 1)
        reach = .004 + .022 * patch * tufts
        moss = np.clip(1 - edge / np.maximum(reach, 1e-4), 0, 1) * np.clip(patch * 1.6, 0, 1)
        dirt = np.array([.07, .055, .04], np.float32)
        green = np.array([.045, .085, .022], np.float32) * (1 + .4 * tufts)[..., None]
        jcol = dirt * (1 - moss[..., None]) + green * moss[..., None]
        # A few stones gone (soil showing) and a few cracked.
        gone = (rng.random(count) < .025)[ids]
        cracked = (rng.random(count) < .06)[ids]
        crack = cracks(n, seed + 3, 8, 1.4 * n / S) * cracked
        soil = np.array([.06, .042, .03], np.float32) * (1 + .3 * noise(n, 3, seed + 4))[..., None]
        col = np.where(gone[..., None], soil, col)
        face = np.where(gone, .15 * face, face)
        h = np.where(gone, .05 + .05 * noise(n, 3, seed + 5), h - .4 * crack)
        cavity = np.maximum(cavity, .8 * crack)
        stains = np.clip((noise(n, 30, seed + 6) - .5) * .9, 0, 1) * np.clip(noise(n, 4, seed + 8) * .4 + .8, 0, 1)
        col = col * (1 - .4 * stains[..., None]) + np.array([.03, .025, .015], np.float32) * stains[..., None]
        rough = rough + .1 * moss - .12 * stains
        lin = col * face[..., None] + jcol * (1 - face[..., None])
        lin = lin * (1 - moss[..., None]) + green * moss[..., None]
        h = h * (1 - .5 * moss) + .35 * moss * tufts
        return T.to_srgb(np.clip(lin, 0, 1)), h, np.maximum(cavity * (1 - moss), 0), rough
    lin = col * face[..., None] + jcol * (1 - face[..., None])
    return T.to_srgb(np.clip(lin, 0, 1)), h, cavity, rough


def blob(n, cx, cy, r, seed, lobes=5):
    """Irregular soft patch inside one atlas cell (cell-local 0..1 coordinates)."""
    Y, X = grid(n)
    x, y = X / n - cx, Y / n - cy
    a = np.arctan2(y, x)
    rng = np.random.default_rng(seed)
    rr = r * (1 + sum(.18 / (k + 1) * np.sin((k + 2) * a + rng.random() * 6.28) for k in range(lobes)))
    return np.clip((rr - np.sqrt(x * x + y * y)) / (r * .25), 0, 1)


def decal_atlas(n, raw_dir, seed):
    half = n // 2
    lin = np.zeros((n, n, 3), np.float32)
    h = np.zeros((n, n), np.float32)
    alpha = np.zeros((n, n), np.float32)
    rough = np.zeros((n, n), np.float32)
    srcs = {
        'mud': T.to_lin(broad(raw('mud_wet', raw_dir, half), half, 8, seed)) * (1 + .1 * noise(half, 3, seed + 41))[..., None],
        'gravel': T.to_lin(raw('dirt_gravel', raw_dir, half)),
        'washout': T.to_lin(raw('concrete_fresh', raw_dir, half)),
        'oil': T.to_lin(raw('concrete_stained', raw_dir, half)) * .25,
    }
    edge_noise = T.fft_blur(np.random.default_rng(seed).random((half, half)).astype(np.float32), 2.5)
    edge_noise = (edge_noise - edge_noise.mean()) / max(edge_noise.std(), 1e-6)
    for k, (key, src) in enumerate(srcs.items()):
        oy, ox = (k // 2) * half, (k % 2) * half
        m = blob(half, .5, .5, .34 if key != 'oil' else .26, seed + k)
        # Ragged painted edge: noise pushes the alpha threshold in and out.
        m = np.clip(m * 1.4 + .12 * edge_noise - .2, 0, 1)
        if key == 'mud':
            wet = blob(half, .48, .52, .2, seed + 11)
            col = src * (1 - .45 * wet[..., None]) + np.array([.04, .045, .05]) * .45 * wet[..., None]
            hh = .55 - .45 * wet
            rr = .45 - .33 * wet
        elif key == 'gravel':
            col = src
            hh = .5 + .3 * T.normalise_detail(T.luminance(src)) * .3
            rr = np.full((half, half), .9, np.float32)
        elif key == 'washout':
            col = src * np.array([1.05, 1.05, 1.05])
            hh = .6 + .1 * m
            rr = np.full((half, half), .8, np.float32)
        else:
            col = src * np.array([.9, .85, 1.0])
            hh = np.full((half, half), .5, np.float32)
            rr = np.full((half, half), .25, np.float32)
        lin[oy:oy + half, ox:ox + half] = col
        h[oy:oy + half, ox:ox + half] = hh
        alpha[oy:oy + half, ox:ox + half] = (m > .5).astype(np.float32)
        rough[oy:oy + half, ox:ox + half] = rr - .7
    return np.clip(lin, 0, 1), np.clip(h, 0, 1), alpha, rough


def contact(names):
    (OUT / '_preview').mkdir(exist_ok=True)
    cols = 4
    cw = 300
    rows = (len(names) + cols - 1) // cols
    sheet = Image.new('RGB', (cols * cw, rows * (cw + 22)), (28, 30, 32))
    d = ImageDraw.Draw(sheet)
    for i, name in enumerate(names):
        im = Image.open(OUT / FAMILIES[name]['maps']['albedo']).convert('RGB').resize((cw // 2, cw // 2))
        tile = Image.new('RGB', (cw, cw))
        for a in range(2):
            for b in range(2):
                tile.paste(im, (a * cw // 2, b * cw // 2))
        x, y = (i % cols) * cw, (i // cols) * (cw + 22)
        sheet.paste(tile, (x, y + 22))
        d.text((x + 4, y + 4), name, fill=(235, 228, 214))
    sheet.save(OUT / '_preview/contact_sheet.jpg', quality=88)


def main():
    raw_dir = sys.argv[sys.argv.index('--raw') + 1]
    names = [a for a in sys.argv[1:] if a in FAMILIES] or list(FAMILIES)
    for name in names:
        build(name, FAMILIES[name], raw_dir)
        print('BUILT', name, flush=True)
    manifest = dict(version=1, frame='metre UVs; V up on walls; OpenGL normals; ORM = AO, roughness, metalness; '
                                     'height 16-bit linear, white = high',
                    materials={k: {kk: vv for kk, vv in v.items() if kk not in ('raw',)} for k, v in FAMILIES.items()})
    (OUT / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf8')
    import derive_variants                      # ORM-only variants of the families just written (the matte floor)
    derive_variants.derive_all()
    prov = Path(raw_dir) / '_prompts.json'
    if prov.exists():
        (OUT / 'PROVENANCE.json').write_text(prov.read_text(), encoding='utf8')
    contact([n for n in FAMILIES if (OUT / FAMILIES[n]['maps']['albedo']).exists()])


if __name__ == '__main__':
    main()
