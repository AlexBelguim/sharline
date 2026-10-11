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


family('ext_concrete_fresh', 'concrete_fresh', 4.0, .002, .74, (.43, .41, .38), 'Fresh poured slab, trowel swirls')
family('ext_concrete_stained', 'concrete_stained', 4.0, .003, .84, (.27, .26, .245), 'Old slab: water, rust, oil')
family('ext_concrete_cracked', 'concrete_cracked', 4.0, .005, .86, (.31, .30, .28), 'Cracked slab, repair patches')
family('ext_concrete_formwork', 'concrete_wall', 2.4, .004, .82, (.37, .365, .35),
       'Plywood formwork panels 1.2 x 2.4 m with tie holes; walls, columns, deck edges')
family('ext_concrete_soffit', 'concrete_soffit', 2.4, .003, .9, (.15, .145, .14), 'Dark rough ceiling, panel lines')
family('ext_epoxy_floor', 'epoxy_floor', 6.0, .0015, .5, (.17, .2, .185), 'Worn epoxy garage floor, tyre scuffs',
       size=2048)
family('ext_board_formed', 'board_formed', 2.4, .004, .85, (.35, .345, .33), 'Board-formed wall, 150 mm planks')
family('ext_tarp_blue', 'tarp_blue', 1.5, .003, .62, (.035, .12, .42), 'Blue woven site tarp with creases')
family('ext_mud_wet', 'mud_wet', 3.0, .010, .38, (.085, .062, .044), 'Wet rutted site mud')
family('ext_dirt_gravel', 'dirt_gravel', 2.0, .014, .92, (.29, .235, .18), 'Packed dirt mixed with gravel')
family('ext_dirt_dry', 'dirt_dry', 3.0, .006, .95, (.43, .34, .23), 'Dry sun-cracked sandy dirt')
family('ext_bark', 'bark', 1.0, .012, .9, (.11, .09, .072), 'Stylized tree bark, vertical furrows (V up)')
family('ext_line_paint', 'paint_worn', 2.0, .001, .7, (.72, .71, .67), 'Worn white line paint; tint for yellow')
family('ext_rubber', 'rubber_black', 1.0, .001, .9, (.028, .028, .03), 'Black recycled rubber')
family('ext_hazard_band', None, 1.0, .001, .6, (.30, .21, .03), 'Worn yellow and black column band, U around')
family('ext_ground_decals', None, 4.0, .012, .7, (.2, .17, .13),
       'Alpha-masked ground decal atlas 2 x 2: wet mud, gravel spill, concrete washout, oil stain', alpha=True)
family('ext_brick', 'brick_wall', .9, .010, .86, (.27, .12, .075),
       'Stretcher bond, 215 x 65 mm bricks, 10 mm recessed mortar; 4 bricks x 12 courses per repeat')
family('ext_brick_stack', 'brick_wall', .9, .006, .86, (.25, .11, .07),
       'Bricks stacked on a pallet: stack bond, 3 mm dark gaps (faces and ends)')
family('ext_paver_diamond', 'paver_stone', 1.2, .008, .82, (.27, .27, .265),
       'Tumbling-block rhombus pavers (200 mm sides) in three greys; repeat 1.3856 x 1.2 m (repeat_uv)')
family('ext_paver_polygon', 'paver_stone', 4.0, .010, .84, (.40, .40, .385),
       'Large irregular polygon slabs, 15 mm joints, per-slab shade')
family('ext_stone_cladding', 'stone_cladding', 1.2, .025, .9, (.22, .2, .175), 'Split-face stacked stone feature wall')
family('ext_soil_rich', 'soil_rich', 1.5, .02, .95, (.07, .05, .036), 'Dark planting soil with mulch chips')
family('ext_wood_weathered', 'wood_weathered', 1.2, .006, .78, (.16, .11, .075),
       'Weathered hardwood boards along V, 120 mm boards with 6 mm gaps')
family('ext_wood_grain', 'wood_weathered', 1.2, .004, .76, (.15, .105, .072),
       'Weathered hardwood grain without board gaps (slats, posts, decks cut per board); grain along V')
FAMILIES['ext_paver_diamond']['repeat_uv'] = [round(4 * .2 * 3 ** .5, 5), 1.2]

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
    else:
        src = raw(e['raw'], raw_dir, n)
        lum = T.luminance(T.to_lin(src))
        lo = T.fft_blur(lum, 10 * n / S)
        detail = (lum - lo) / max(lum.std(), 1e-6)
        contrast = .22
        h = .5 + .25 * T.normalise_detail(T.fft_blur(lum, 2.5 * n / S)) * .35
        if name == 'ext_concrete_fresh':
            swirl = noise(n, 30, seed, aniso=(60, 9))
            h = .5 + .08 * swirl + .05 * detail
            contrast = .14
        elif name == 'ext_concrete_stained':
            pits = np.clip(noise(n, 1.4, seed + 2) - 2.2, 0, 1)
            h = .55 + .06 * detail - .5 * pits
            cavity = .6 * pits
            contrast = .26
            rough_mod = -.18 * np.clip(-T.normalise_detail(lo), 0, 2) / 2
        elif name == 'ext_concrete_cracked':
            c = cracks(n, seed, 5, 2.2 * n / S)
            patch = np.zeros((n, n), np.float32)
            for (x0, y0, x1, y1) in ((.12, .18, .41, .37), (.58, .62, .86, .93)):
                inside = (X / n > x0) & (X / n < x1) & (Y / n > y0) & (Y / n < y1)
                patch = np.maximum(patch, inside.astype(np.float32))
            patch = T.fft_blur(patch, 1.2 * n / S)
            h = .6 + .05 * detail - .55 * c + .05 * patch
            cavity = .9 * c
            contrast = .22
            src = src * (1 - .12 * patch[..., None]) + np.array([.08, .085, .09]) * patch[..., None]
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
            worn = np.clip(T.normalise_detail(T.fft_blur(lum, 6 * n / S)) * .6 + noise(n, 70, seed) * .5 - .4, 0, 1)
            concrete = np.array([.30, .29, .27], np.float32)
            src = T.to_srgb(T.to_lin(src) * (1 - .55 * worn[..., None]) + concrete * .55 * worn[..., None])
            h = .6 + .03 * detail - .25 * worn
            rough_mod = .35 * worn
            contrast = .2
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
            rut = np.exp(-((np.abs(((X / n) % .5) - .25) - .09) / .03) ** 2)
            h = .5 + .14 * T.normalise_detail(T.fft_blur(lum, 3 * n / S)) * .3 - .25 * rut
            rough_mod = -.25 * rut - .1 * np.clip(-detail, 0, 2)
            contrast = .3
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
        elif name == 'ext_paver_diamond':
            ru, rv = e['repeat_uv']
            a = .2
            px, py = X / n * ru, Y / n * rv
            W = a * 3 ** .5
            best = np.full((n, n), 9.0, np.float32)
            rel = np.zeros((n, n, 2), np.float32)
            cell = np.zeros((n, n), np.int32)
            for row in range(-1, 6):
                for col in range(-1, 6):
                    cxh = col * W + (row % 2) * W / 2
                    cyh = row * 1.5 * a
                    dx = px - cxh
                    dy = py - cyh
                    dist = dx * dx + dy * dy
                    take = dist < best
                    best[take] = dist[take]
                    rel[..., 0][take] = dx[take]
                    rel[..., 1][take] = dy[take]
                    cell[take] = ((row % 4) * 8 + (col % 4))
            dx, dy = rel[..., 0], rel[..., 1]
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
            face = np.clip((edge - .003) / .003, 0, 1)
            face = face * face * (3 - 2 * face)
            tones = np.array([.40, .25, .15], np.float32)
            rng = np.random.default_rng(seed)
            jitter = rng.normal(0, .035, (32, 3)).astype(np.float32)
            tone = tones[sector] * (1 + jitter[cell % 32, sector])
            src_lin = T.to_lin(src)
            stone = src_lin / src_lin.reshape(-1, 3).mean(0)
            col = tone[..., None] * stone * np.array([1.0, 1.0, .97], np.float32)
            joint = np.array([.06, .055, .05], np.float32)
            src = T.to_srgb(np.clip(col * face[..., None] + joint * (1 - face[..., None]), 0, 1))
            h = .15 + .75 * face + .03 * detail * face
            cavity = .6 * (1 - face)
            contrast = None
            rep = (ru, rv)
        elif name == 'ext_paver_polygon':
            rng = np.random.default_rng(seed)
            pts = rng.random((34, 2))
            d1 = np.full((n, n), 9.0, np.float32)
            d2 = np.full((n, n), 9.0, np.float32)
            idx = np.zeros((n, n), np.int32)
            for i, (qx, qy) in enumerate(pts):
                for ox in (-1, 0, 1):
                    for oy in (-1, 0, 1):
                        dd = np.sqrt((X / n - qx - ox) ** 2 + (Y / n - qy - oy) ** 2) * rep
                        closer = dd < d1
                        d2 = np.where(closer, d1, np.minimum(d2, dd))
                        idx = np.where(closer, i, idx)
                        d1 = np.where(closer, dd, d1)
            edge = (d2 - d1) / 2
            face = np.clip((edge - .0075) / .004, 0, 1)
            face = face * face * (3 - 2 * face)
            shade = rng.normal(0, .07, 34).astype(np.float32)[idx]
            tilt = rng.normal(0, .06, 34).astype(np.float32)[idx]
            src = src * (1 + shade[..., None])
            joint_col = np.array([.09, .085, .075], np.float32)
            src = T.to_srgb(np.clip(T.to_lin(src) * face[..., None] + joint_col * (1 - face[..., None]), 0, 1))
            h = .1 + (.75 + tilt) * face + .03 * detail * face
            cavity = .55 * (1 - face)
            contrast = .2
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
            h = .6 + .1 * grain + .04 * rings - .2 * knots - .55 * gap
            cavity = .7 * gap
            contrast = .26
        lin = character(src, e['target_linear'], contrast)
    h = np.clip(h, 0, 1)
    lin = lin * (1 - .35 * cavity[..., None])
    if name not in ('ext_ground_decals', 'ext_hazard_band'):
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
        'mud': T.to_lin(raw('mud_wet', raw_dir, half)) * 1.0,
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
    prov = Path(raw_dir) / '_prompts.json'
    if prov.exists():
        (OUT / 'PROVENANCE.json').write_text(prov.read_text(), encoding='utf8')
    contact([n for n in FAMILIES if (OUT / FAMILIES[n]['maps']['albedo']).exists()])


if __name__ == '__main__':
    main()
