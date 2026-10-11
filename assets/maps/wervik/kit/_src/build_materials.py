"""Wervik town material families: Krea2 paint mapped onto exact procedural structure (the Showhome v3 method).

  bash assets/maps/wervik/kit/_src/gpu_batch.sh roads|facades|roofs      # Krea2 raws first (see generate_raws.py)
  python assets/maps/wervik/kit/_src/build_materials.py [family ...]     # build maps, validate, manifest, README rows
  python assets/maps/wervik/kit/_src/build_materials.py --manifest-only
  python assets/maps/wervik/kit/_src/build_materials.py --sheet          # Blender sheet + flat swatch sheet

Every family writes <name>.png (sRGB albedo; RGBA for the decal atlas), <name>_normal.png (OpenGL, linear),
<name>_orm.png (R occlusion, G roughness, B metalness) and <name>_height.png (16-bit, white = high) at 1024 x 1024
into ../textures/, exactly the Showhome v2/v3 conventions, and merges a manifest entry (same keys as the Showhome v2
manifest, so the game's kit depth and ground-array loaders read it unchanged). Joints, bricks, setts, slabs, tiles,
slats, boards, seams, cracks and every height channel are exact procedural structure and pixel periodic; Krea2 raws
(raw/, prompts and seeds in raw/KREA_PROVENANCE.json) give the painted colour, each unit sampling its own patch.

Strip variants (`*_damp`) are not periodic along V: they share every brick with their base family and add rising
damp from the bottom; use them once, on the lowest wall strip (see README).
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from wvtex import *  # noqa: E402,F401,F403
import wvtex as W  # noqa: E402

import os
OUT = Path(os.environ.get('WV_OUT_DIR', HERE.parent / 'textures'))
PREVIEW = Path(os.environ.get('WV_PREVIEW_DIR', HERE.parent / '_preview'))
T = W.T

FAM = {}
NORM = {}


def family(name, use, repeat, depth, rough, design_srgb, structure, group, seed, match=None, metal=0.0,
           alpha=False, phys=None, tiling='uv'):
    def deco(fn):
        FAM[name] = dict(fn=fn, use=use, repeat_m=repeat, height_range_m=depth, roughness=rough,
                         design_srgb=design_srgb, structure=structure, group=group, seed=seed, match=match,
                         metalness=metal, alpha=alpha, phys=phys, tiling=tiling)
        return fn
    return deco


def run(name):
    spec = FAM[name]
    return spec['fn'](np.random.default_rng(spec['seed']), spec['seed'])


def px_of(rep):
    return S / rep


def paint_units(L, rng, src, palette, weights=None, jitter=.06, amount=.55, scale=1.0):
    bt, pick = board_colours(rng, L['n'], palette, weights, jitter)
    G = sample_cells(src, L, rng, scale)
    rr = G / src.mean((0, 1))
    return bt[L['id']] * (1 + amount * (rr - 1)), G, pick


def vup():
    """V (0 at the bottom of the PNG, 1 at the top)."""
    return 1 - (Y + .5) / S


# ============================================================================================== ROADS
def asphalt_core(rng, seed, raw_name='asphalt_town', design=(104, 100, 106)):
    """The v3 asphalt_aged recipe (stylized aggregate, wear, ravel, oil, tar snakes) on the town raw."""
    r = raw(raw_name, kuwa=2)
    chips_ = np.tile(r.reshape(256, 4, 256, 4, 3).mean((1, 3)), (4, 4, 1))
    wear = sstep(.1, 1.3, noise(seed + 1, 130) + .35 * noise(seed + 2, 40))
    ravel = sstep(.3, 1.4, noise(seed + 3, 90)) * (1 - wear)
    amp = (.42 + .35 * ravel - .22 * wear)[..., None]
    base = lin(design) * (1 + amp * (rel(chips_) - 1)) * (1 + .5 * (rel(blur(r, 30)) - 1))
    chip_h = np.clip(unit(lum(chips_)), -2.5, 2.5)
    stone = np.zeros((S, S), np.float32)
    stone_c = np.zeros((S, S, 3), np.float32)
    dome = np.zeros((S, S), np.float32)
    shades = lin([(138, 134, 136), (84, 80, 84), (118, 112, 114), (132, 122, 114), (150, 146, 144)])
    for cell, rad, dens, sd in ((4, (.9, 1.8), .4, 11), (9, (1.8, 3.2), .28, 12)):
        F1, cid, _ = worley(cell, seed + sd)
        k = cid.max() + 1
        rr_ = np.random.default_rng(seed + sd)
        rad_c = rr_.uniform(*rad, k)[cid]
        expose = rr_.random(k)[cid] < np.clip(dens + .35 * ravel - .25 * wear, 0, 1)
        m = sstep(rad_c + .6, rad_c - .6, F1) * expose
        shade = shades[rr_.choice(len(shades), k, p=[.3, .25, .25, .12, .08])][cid]
        stone_c = mix(stone_c, shade, m)
        stone = np.maximum(stone, m)
        dome = np.maximum(dome, np.sqrt(np.clip(1 - (F1 / rad_c) ** 2, 0, 1)) * expose)
    base = mix(base, stone_c * (base / base.mean((0, 1)) * .25 + .75), .22 * stone)
    base *= (1 + .07 * wear)[..., None]
    oil = np.zeros((S, S), np.float32)
    for i in range(6):
        x, y, R = rng.uniform(0, S), rng.uniform(0, S), rng.uniform(22, 70)
        nz = noise(seed + 30 + i, 12)
        IY, IX, DY, DX = window(x, y, R * 1.7, R * 1.3)
        v = 1 - np.sqrt((DX / R) ** 2 + (DY / (R * .7)) ** 2) + .35 * nz[IY, IX]
        oil[IY, IX] = np.maximum(oil[IY, IX], sstep(0, .5, v))
    base = mix(base, base * np.array([.62, .6, .66]), .55 * oil)
    h = (.45 + .1 * dome + .05 * chip_h * amp[..., 0] + .03 * noise(seed + 4, 2) + .04 * noise(seed + 5, 30)
         - .06 * ravel * (1 - stone))
    rough = .88 - .1 * wear - .25 * oil + .04 * ravel
    cav = .3 * ravel * (1 - stone)
    return dict(alb=base, h=h, rough=rough, cav=cav, wear=wear, ravel=ravel, stone=stone, oil=oil)


def tar_snakes(rng, n_long=1, n_short=4, w=(8, 12)):
    polys, widths = [], []
    for _ in range(n_long):
        y0 = rng.uniform(0, S)
        xs = np.arange(0, S + 1, 8.0)
        wob = np.cumsum(rng.normal(0, 3.2, len(xs)))
        wob -= np.linspace(0, wob[-1], len(xs))
        polys.append(list(zip(xs, y0 + wob)))
        widths.append(rng.uniform(w[1] - 1, w[1] + 1))
    for _ in range(n_short):
        polys.append(walk(rng, rng.uniform(0, S), rng.uniform(0, S), rng.uniform(0, np.pi * 2),
                          rng.uniform(160, 460), step=7, jitter=.35, pull=.35))
        widths.append(rng.uniform(*w))
    return polys, widths


def add_tar(res, rng, seed, polys, widths, hair_n=5):
    base, h, rough, cav = res['alb'], res['h'], res['rough'], res['cav']
    tar = blur(draw_lines(polys, widths), 1.6)
    tar = np.clip(tar * 1.25, 0, 1) * (1 - .25 * sstep(0, 1.5, noise(seed + 10, 8)))
    hair = draw_lines([walk(rng, rng.uniform(0, S), rng.uniform(0, S), rng.uniform(0, 6.3), rng.uniform(60, 180),
                            step=4, jitter=.6, pull=.3) for _ in range(hair_n)], [1.1] * hair_n)
    base = mix(base, lin((56, 54, 58)), .7 * hair)
    base = mix(base, lin((70, 68, 74)) * (1 + .1 * noise(seed + 9, 6))[..., None], .72 * tar)
    h = mix(h[..., None], np.full((S, S, 1), .66), tar)[..., 0] - .3 * hair
    rough = rough - .38 * tar
    cav = np.clip(cav + hair, 0, 1)
    res.update(alb=base, h=h, rough=rough, cav=cav, tar=tar)
    return res


@family('wv_asphalt_worn', 'Worn town street asphalt: stylized aggregate, polish, ravelled patches, oil, sealed '
        'cracks; calm over a whole street (the v3 asphalt recipe, a little warmer and darker)', 6, .006, .86,
        (104, 100, 106), 'asphalt', 'roads', 7101, phys='asphalt')
def asphalt_worn(rng, seed):
    res = asphalt_core(rng, seed)
    p, w = tar_snakes(rng, 1, 4)
    return add_tar(res, rng, seed, p, w)


def patch_rect(x0, y0, w, hh, jag=0.0, rng=None):
    pts = [(x0, y0), (x0 + w, y0), (x0 + w, y0 + hh), (x0, y0 + hh)]
    if jag and rng is not None:
        pts = [(x + rng.normal(0, jag), y + rng.normal(0, jag)) for x, y in pts]
    return pts


@family('wv_asphalt_patched', 'Worn asphalt with square repair patches and a sealed utility trench strip running '
        'along V (newer dark asphalt, tar-sealed edges, 1 mm proud)', 6, .006, .86, (100, 96, 102), 'asphalt',
        'roads', 7131, phys='asphalt')
def asphalt_patched(rng, seed):
    res = asphalt_core(rng, seed)
    p, w = tar_snakes(rng, 0, 2)
    res = add_tar(res, rng, seed, p, w, hair_n=3)
    px = px_of(6)
    pr = raw('asphalt_patch', kuwa=2)
    patch_col = lin((92, 90, 96)) * (1 + .22 * (rel(np.tile(pr.reshape(256, 4, 256, 4, 3).mean((1, 3)),
                                                              (4, 4, 1))) - 1))
    rects = [patch_rect(rng.uniform(60, 300), rng.uniform(80, 360), 1.6 * px, 1.1 * px, 3, rng),
             patch_rect(rng.uniform(520, 800), rng.uniform(560, 800), 1.0 * px, 1.4 * px, 3, rng),
             patch_rect(rng.uniform(560, 760), rng.uniform(120, 260), .7 * px, .6 * px, 2, rng)]
    m = draw_polys(rects)
    tx = rng.uniform(380, 460)
    trench = sstep(.5 * px / 2 + 1.5, .5 * px / 2 - 1.5, np.abs(X - tx) + 3 * noise(seed + 41, aniso=(80, 6)))
    m = np.clip(m + trench, 0, 1)
    edge = np.clip(blur(m, 2.2) * (1 - m) * 4 + m * (1 - blur(m, 2.2)) * 4, 0, 1)
    sub = sstep(.2, 1.4, noise(seed + 42, 50))
    base = mix(res['alb'], patch_col * (1 + .06 * sub)[..., None], m)
    base = mix(base, lin((66, 64, 68)), .55 * edge)
    h = res['h'] * (1 - m) + (.55 + .03 * noise(seed + 43, 3) + .04 * noise(seed + 44, 25)) * m + .06 * edge
    rough = res['rough'] * (1 - m) + .8 * m - .3 * edge
    res.update(alb=base, h=h, rough=rough)
    return res


@family('wv_asphalt_repaired', 'Old asphalt crazed with tar-sealed cracks, round pothole fills and one open, '
        'ravelled pothole (abandoned street)', 6, .010, .86, (102, 98, 104), 'asphalt', 'roads', 7161,
        phys='asphalt')
def asphalt_repaired(rng, seed):
    res = asphalt_core(rng, seed)
    p, w = tar_snakes(rng, 2, 9, (6, 10))
    res = add_tar(res, rng, seed, p, w, hair_n=9)
    pr = raw('asphalt_patch', kuwa=2)
    pc = lin((72, 70, 74)) * (1 + .4 * (rel(np.tile(pr.reshape(256, 4, 256, 4, 3).mean((1, 3)), (4, 4, 1))) - 1))
    fill = np.zeros((S, S), np.float32)
    nz = noise(seed + 51, 6)
    for _ in range(4):
        x, y, R = rng.uniform(0, S), rng.uniform(0, S), rng.uniform(18, 40)
        IY, IX, DY, DX = window(x, y, R * 1.6, R * 1.6)
        v = 1 - np.sqrt(DX ** 2 + (DY * 1.2) ** 2) / R + .25 * nz[IY, IX]
        fill[IY, IX] = np.maximum(fill[IY, IX], sstep(0, .12, v))
    edge = np.clip(4 * fill * (1 - blur(fill, 2)), 0, 1)
    base = mix(res['alb'], pc, fill)
    base = mix(base, lin((50, 48, 52)), .7 * edge)
    # The open pothole: a broken edge, exposed rounded aggregate, dark damp dirt in the bottom.
    x, y, R = rng.uniform(200, 800), rng.uniform(200, 800), 34
    IY, IX, DY, DX = window(x, y, R * 1.8, R * 1.8)
    hole = np.zeros((S, S), np.float32)
    v = 1 - np.sqrt(DX ** 2 + (DY * 1.3) ** 2) / R + .3 * nz[IY, IX]
    hole[IY, IX] = sstep(0, .08, v)
    depthp = np.zeros((S, S), np.float32)
    depthp[IY, IX] = np.clip(v, 0, 1)
    F1, cid, _ = worley(5, seed + 52)
    pebble = sstep(2.2, 1.0, F1) * hole
    base = mix(base, lin((58, 52, 46)) * (1 + .3 * noise(seed + 53, 3))[..., None], hole)
    base = mix(base, lin((120, 114, 108)) * (1 + .2 * noise(seed + 54, 1.5))[..., None], .8 * pebble)
    rim = np.clip(blur(hole, 2.5) - hole, 0, 1) * 2
    h = res['h'] * (1 - fill) + (.5 + .03 * noise(seed + 55, 3)) * fill + .03 * edge
    h = h * (1 - hole) + (.1 - .05 * depthp + .08 * pebble) * hole - .1 * rim
    rough = res['rough'] * (1 - fill) + .8 * fill + .08 * hole
    res.update(alb=base, h=h, rough=rough, cav=np.clip(res['cav'] + .6 * hole, 0, 1))
    return res


def sett_lengths(rng, rep, lo, hi):
    out = []
    while sum(out) < rep - hi:
        out.append(rng.uniform(lo, hi))
    rest = rep - sum(out)
    if rest < lo:
        out[-1] += rest
    else:
        out.append(rest)
    return out


def dome_height(L, power=3.0, flat=.35):
    du = np.abs(L['a'] / L['L'] - .5) * 2
    dv = np.abs(L['b'] / L['H'] - .5) * 2
    d = (du ** power + dv ** power) ** (1 / power)
    return np.sqrt(np.clip(1 - np.clip((d - flat) / (1 - flat), 0, 1) ** 2, 0, 1)).astype(np.float32)


def joint_fill(rng, seed, joint, mossy_amt=.4, weeds=0):
    """Sand / dirt joint colour with moss patches (and optional weeds over the joints)."""
    mossy = sstep(.2, 1.2, noise(seed + 61, 30) + mossy_amt)
    mcol = mix(lin((56, 74, 34)), lin((120, 140, 58)), np.clip(.5 + .4 * noise(seed + 62, 2), 0, 1))
    mcol *= (1 + .4 * (lum(rel(raw('moss'))) - 1))[..., None]
    dirt = lin((74, 66, 56)) * (1 + .2 * noise(seed + 63, 4))[..., None]
    return mix(dirt, mcol, mossy * .85), mossy


SETT_PAL = [(112, 112, 120), (114, 104, 106), (124, 112, 102), (100, 100, 108), (126, 124, 126), (108, 102, 110)]


def setts_finish(rng, seed, L, rep, weedy=False, src='sett_stone'):
    px = px_of(rep)
    arris = .012
    face = face_from_inner(L['inner'], arris)
    dome = dome_height(L, 2.6, .25)
    sr = raw(src)
    base, G, _ = paint_units(L, rng, sr, SETT_PAL, [.24, .2, .14, .16, .12, .14], .07, .7, 1.6)
    # Foot and tyre polish: the domed tops are paler, smoother.
    polish = sstep(.55, .95, dome) * sstep(-.3, 1.0, noise(seed + 3, 120))
    base = mix(base, base * 1.22 + .01, .45 * polish)
    tilt_u = cell_noise(L, rng) * .08
    tilt_v = cell_noise(L, rng) * .08
    lvl = cell_noise(L, rng) * .05
    sa = (L['a'] / L['L'] - .5)
    sb = (L['b'] / L['H'] - .5)
    stone_h = .55 + .3 * dome + tilt_u * sa + tilt_v * sb + lvl + .035 * unit(blur(lum(G), 1.2))
    jcol, mossy = joint_fill(rng, seed, .014, -.45 if not weedy else .9)
    joint = 1 - face
    base = mix(base, jcol, joint ** .8)
    ch = chips(L, rng, 70, (.008, .02))
    base = mix(base, base * .78, .5 * ch)
    h = face * stone_h + (1 - face) * (.12 + .05 * noise(seed + 64, 2) + .1 * mossy) - .1 * ch
    rough = .78 - .2 * polish + .12 * joint
    cav = np.clip(.7 * joint * (1 - mossy) + .3 * ch, 0, 1)
    res = dict(alb=base, h=h, rough=rough, cav=cav, face=face, L=L, mossy=mossy)
    if weedy:
        res = weeds_in_joints(res, rng, seed, joint, px, n_rosettes=26, n_tufts=34)
    lf, lid = leaves(rng, 10 if weedy else 5, (22, 40))
    lc = lin([(150, 96, 44), (176, 128, 56), (122, 80, 46), (160, 112, 52)])[lid % 4]
    res['alb'] = mix(res['alb'], lc, .95 * lf)
    res['h'] = np.maximum(res['h'], np.where(lf > .05, res['h'] + .04 * lf, 0))
    return res


def weeds_in_joints(res, rng, seed, joint, px, n_rosettes=20, n_tufts=24):
    weed = np.zeros((S, S), np.float32)
    wshade = np.zeros((S, S), np.float32)
    wid = np.zeros((S, S), np.int32)
    jy, jx = np.nonzero(joint > .9)
    tufts = []
    k = 0
    for _ in range(n_rosettes):
        i = rng.integers(len(jy))
        k += 1
        rosette(weed, wshade, wid, k, jx[i], jy[i], rng.integers(5, 10), rng.uniform(.5, 1.1), rng)
    for _ in range(n_tufts):
        i = rng.integers(len(jy))
        tufts += grass_tuft(rng, jx[i], jy[i], rng.uniform(.6, 1.2))
    blades = draw_lines(tufts, [1.8] * len(tufts)) if tufts else np.zeros((S, S), np.float32)
    pal_dark = lin([(54, 84, 34), (62, 92, 36), (70, 86, 34), (48, 74, 36)])
    pal_light = lin([(150, 172, 70), (128, 162, 60), (170, 170, 82), (118, 150, 66)])
    pick = np.random.default_rng(seed).integers(0, 4, k + 1)
    wcol = mix(pal_dark[pick][wid], pal_light[pick][wid], np.clip(wshade, 0, 1))
    base = mix(res['alb'], mix(lin((96, 128, 50)), lin((176, 178, 92)), sstep(0, 1, noise(seed + 71, 3))),
               .95 * blades)
    base = mix(base, wcol, weed)
    hmax = float(np.percentile(res['h'], 99))
    h = np.maximum(res['h'], np.where(blades > .05, hmax * (.92 + .08 * blades), 0))
    h = np.maximum(h, np.where(weed > .05, hmax * (.95 + .1 * weed), 0))
    res.update(alb=base, h=h, rough=res['rough'] + .1 * weed - .05 * blades)
    return res


@family('wv_setts_rows', 'Belgian cobblestone setts (porphyry/granite kasseien) in rows across U: 150 mm rows, '
        '130-210 mm setts, 14 mm sand joints, domed and polished tops, a little moss', 2.4, .030, .78,
        (110, 104, 104), 'setts_rows', 'roads', 7201, phys='paving')
def setts_rows(rng, seed):
    rep = 2.4
    rows = [sett_lengths(rng, rep, .13, .21) for _ in range(16)]
    L = rows_layout(rep, .15, rows, .014, list(rng.uniform(0, rep, 16)))
    return setts_finish(rng, seed, L, rep)


@family('wv_setts_rows_weedy', 'The same setts as wv_setts_rows (identical stones) with grass, weeds and moss '
        'grown up in the joints and leaves (abandoned street)', 2.4, .030, .80, (106, 104, 98), 'setts_rows',
        'roads', 7201, phys='paving')
def setts_rows_weedy(rng, seed):
    rep = 2.4
    rows = [sett_lengths(rng, rep, .13, .21) for _ in range(16)]
    L = rows_layout(rep, .15, rows, .014, list(rng.uniform(0, rep, 16)))
    return setts_finish(rng, seed, L, rep, weedy=True)


def fan_layout(rep=2.4, Wc=1.2, Hc=.6, R=.86, ring=.86 / 7, sett=.14, joint=.014):
    """Segmental-arc (fan / scale) setts: arcs of rings around centres on a half-offset lattice; each pixel belongs
    to the lowest centre row whose circle covers it (its crown shows above the circles below). Returns a cell layout dict like rows_layout."""
    u = X / S * rep
    v = (S - .5 - Y) / S * rep  # up
    ncol, nrow = int(round(rep / Wc)), int(round(rep / Hc))
    owner = np.full((S, S), -1, int)
    rr = np.zeros((S, S), np.float32)
    th = np.zeros((S, S), np.float32)
    bnd = np.full((S, S), 9.0, np.float32)
    cents = []
    for j in range(-4, nrow + 4):
        for i in range(-2, ncol + 3):
            cents.append((i * Wc + (j % 2) * Wc / 2, j * Hc, (i % ncol) + ncol * (j % nrow)))
    covered = np.zeros((S, S), bool)
    for cx, cy, cid in cents:  # lowest rows first: each circle shows its crown above the circles below
        dx = u - cx
        dy = v - cy
        d = np.sqrt(dx * dx + dy * dy)
        inside = (d < R) & (dy >= -1e-6)
        take = inside & ~covered
        owner[take] = cid
        rr[take] = d[take]
        th[take] = np.arctan2(dy[take], dx[take])
        # Owned pixels keep a joint along their own rim; pixels owned later (by lower circles) keep a joint along
        # the rim of every higher circle they lie outside of.
        bnd[take] = np.minimum(bnd[take], R - d[take])
        out = ~covered & (d >= R)
        bnd[out] = np.minimum(bnd[out], d[out] - R)
        covered |= inside
    assert covered.all(), 'fan lattice leaves gaps'
    ring_i = np.floor(rr / ring).astype(int)
    r_in = rr - ring_i * ring
    radial = np.minimum(r_in, ring - r_in)
    rc = (ring_i + .5) * ring
    count = np.maximum(np.round(np.pi * rc / sett), 1)
    dth = np.pi / count
    k = np.floor(th / dth).astype(int)
    t_in = th - k * dth
    tang = rc * np.minimum(t_in, dth - t_in)
    inner = np.minimum(np.minimum(radial, tang), bnd) - joint / 2
    uid = (owner * 16 + ring_i) * 64 + np.clip(k, 0, 63)
    uniq, inv = np.unique(uid, return_inverse=True)
    inv = inv.reshape(S, S)
    L = dict(id=inv, a=(t_in * rc).astype(np.float32), b=r_in.astype(np.float32), L=(dth * rc).astype(np.float32),
             H=np.full((S, S), ring, np.float32), inner=inner.astype(np.float32), n=len(uniq), rep=rep)
    return L


@family('wv_setts_fan', 'Setts laid in a fan (segmental arc) pattern: 1.2 m arcs on a half-offset lattice, 120 mm '
        'rings, 140 mm setts, sand joints; for squares, crossings and old lanes', 2.4, .030, .78, (112, 106, 104),
        'setts_fan', 'roads', 7231, phys='paving')
def setts_fan(rng, seed):
    L = fan_layout()
    return setts_finish(rng, seed, L, 2.4)


def rect_layout(rep, rects, joint):
    """Arbitrary axis-aligned units (x0, y0, x1, y1 in metres, may cross the repeat; PNG axes). Periodic: each rect
    is stamped with wrap. Units along their longer side get a = along the length."""
    px = S / rep
    uid = np.full((S, S), -1, int)
    a = np.zeros((S, S), np.float32)
    b = np.zeros((S, S), np.float32)
    Ls = np.zeros((S, S), np.float32)
    Hs = np.zeros((S, S), np.float32)
    inner = np.full((S, S), -1.0, np.float32)
    keys = {}
    for x0, y0, x1, y1 in rects:
        key = (round(x0 % rep, 4), round(y0 % rep, 4), round(x1 - x0, 4), round(y1 - y0, 4))
        if key not in keys:
            keys[key] = len(keys)
        k = keys[key]
        xs = np.arange(int(np.floor(x0 * px)), int(np.ceil(x1 * px)))
        ys = np.arange(int(np.floor(y0 * px)), int(np.ceil(y1 * px)))
        IX, IY = np.meshgrid(xs, ys)
        cx = (IX + .5) / px
        cy = (IY + .5) / px
        ins = (cx >= x0) & (cx < x1) & (cy >= y0) & (cy < y1)
        IXw, IYw = IX[ins] % S, IY[ins] % S
        lx, ly = cx[ins] - x0, cy[ins] - y0
        w, hgt = x1 - x0, y1 - y0
        uid[IYw, IXw] = k
        if w >= hgt:
            a[IYw, IXw], b[IYw, IXw], Ls[IYw, IXw], Hs[IYw, IXw] = lx, ly, w, hgt
        else:
            a[IYw, IXw], b[IYw, IXw], Ls[IYw, IXw], Hs[IYw, IXw] = ly, lx, hgt, w
        inner[IYw, IXw] = np.minimum(np.minimum(lx, w - lx), np.minimum(ly, hgt - ly)) - joint / 2
    assert (uid >= 0).all(), 'rect layout leaves gaps'
    return dict(id=uid, a=a, b=b, L=Ls, H=Hs, inner=inner, n=len(keys), rep=rep)


PAVER_PAL = [(150, 76, 56), (138, 68, 52), (128, 66, 54), (158, 88, 62), (120, 64, 54), (144, 82, 64)]


def pavers_finish(rng, seed, L, rep, joint):
    face = face_from_inner(L['inner'], .006)
    base, G, _ = paint_units(L, rng, raw('clay_paver'), PAVER_PAL, [.22, .2, .16, .16, .12, .14], .06, .55)
    worn = sstep(.1, 1.4, noise(seed + 2, 140)) * .5
    base = mix(base, base * np.array([1.08, 1.05, 1.0]) + .006, worn)
    sunk = sstep(1.2, 1.8, noise(seed + 3, 40))
    lvl = cell_noise(L, rng) * .04
    tilt = cell_noise(L, rng) * .05 * (L['a'] / np.maximum(L['L'], 1e-3) - .5)
    dirt = np.clip(np.exp(-np.maximum(L['inner'], 0) / .012) * .6 + .3 * sstep(.6, 1.6, noise(seed + 4, 60)), 0, 1)
    base = mix(base, base * np.array([.72, .68, .62]), .45 * dirt * face)
    jcol, mossy = joint_fill(rng, seed, joint, -.2)
    jcol = mix(lin((150, 138, 116)) * (1 + .15 * noise(seed + 5, 3))[..., None], jcol, .5 + .5 * mossy)
    base = mix(base, jcol, (1 - face) ** .8)
    ch = chips(L, rng, 50, (.006, .015))
    base = mix(base, base * .8, .5 * ch)
    h = face * (.78 + lvl + tilt - .1 * sunk + .025 * unit(blur(lum(G), 1))) + (1 - face) * (.22 + .1 * mossy) \
        - .1 * ch
    rough = .8 - .08 * worn + .1 * (1 - face)
    res = dict(alb=base, h=h, rough=rough, cav=np.clip(.6 * (1 - face) + .3 * ch, 0, 1), face=face, L=L)
    res = weeds_in_joints(res, rng, seed, 1 - face, px_of(rep), 10, 12)
    lf, lid = leaves(rng, 6, (24, 40))
    lc = lin([(150, 96, 44), (176, 128, 56), (122, 80, 46), (160, 112, 52)])[lid % 4]
    res['alb'] = mix(res['alb'], lc, .95 * lf)
    return res


@family('wv_pavers_herringbone', 'Clay brick pavers (klinkers) in 90 degree herringbone: 200 x 100 mm, 3 mm sand '
        'joints, worn, a few sunk, weeds in places', 2.0, .010, .8, (134, 82, 66), 'herringbone', 'roads', 7301,
        phys='paving')
def pavers_herringbone(rng, seed):
    rep, Wm = 2.0, .1
    rects = []
    for n in range(-9, 12):
        for k in range(-24, 44):
            x0, y0 = k * Wm + n * 4 * Wm, k * Wm
            for (ax, ay, bx, by) in ((x0, y0, x0 + 2 * Wm, y0 + Wm), (x0, y0 + Wm, x0 + Wm, y0 + 3 * Wm)):
                if bx > -.05 and ax < rep + .05 and by > -.05 and ay < rep + .05:
                    rects.append((ax, ay, bx, by))
    L = rect_layout(rep, rects, .005)
    return pavers_finish(rng, seed, L, rep, .005)


@family('wv_pavers_stretcher', 'Clay brick pavers in stretcher (running) bond, rows across U: 200 x 100 mm, 3 mm '
        'sand joints, worn and settled', 2.0, .010, .8, (136, 84, 68), 'pavers_rows', 'roads', 7331, phys='paving')
def pavers_stretcher(rng, seed):
    rep = 2.0
    L = rows_layout(rep, .1, [[.2] * 10] * 20, .005, [0.0 if r % 2 == 0 else .1 for r in range(20)])
    return pavers_finish(rng, seed, L, rep, .005)


@family('wv_concrete_tiles', 'Grey 300 x 300 mm concrete pavement tiles (the Belgian footpath tile): 5 mm joints, '
        'chamfered edges, cracked and settled units, weeds, gum spots, leaves', 2.4, .010, .82, (160, 158, 152),
        'tiles', 'roads', 7361, phys='paving')
def concrete_tiles(rng, seed):
    rep = 2.4
    px = px_of(rep)
    L = rows_layout(rep, .3, [[.3] * 8] * 8, .005)
    face = face_from_inner(L['inner'], .004)
    pal = [(168, 166, 160), (162, 160, 154), (172, 170, 164), (158, 156, 150), (166, 162, 154)]
    base, G, _ = paint_units(L, rng, raw('concrete_paver'), pal, None, .03, .5)
    stain = sstep(.3, 1.5, noise(seed + 1, 70))
    base = mix(base, base * np.array([.84, .82, .78]), .4 * stain)
    dirt = np.clip(np.exp(-np.maximum(L['inner'], 0) / .02) * .7, 0, 1)
    base = mix(base, base * np.array([.7, .68, .64]), .45 * dirt * face)
    gum = np.zeros((S, S), np.float32)
    for _ in range(26):
        stamp(gum, rng.uniform(0, S), rng.uniform(0, S), 5, 5, disc_fn(rng.uniform(1.6, 3.2)))
    base = mix(base, lin((96, 94, 92)), .55 * gum)
    # Two cracked tiles, one side settled; one tile rocked (tilted).
    crack_lines, low = [], []
    for tx, ty in [(1, 2), (5, 6)]:
        x0, x1 = tx * .3 * px + 4, (tx + 1) * .3 * px - 4
        y_top, y_bot = ty * .3 * px + 4, (ty + 1) * .3 * px - 4
        pts = [(x0, rng.uniform(y_top + 20, y_bot - 20))]
        for i in range(1, 11):
            pts.append((x0 + (x1 - x0) * i / 10, np.clip(pts[-1][1] + rng.normal(0, 5), y_top + 6, y_bot - 6)))
        crack_lines.append(pts)
        low.append(pts + [(x1, y_bot), (x0, y_bot)])
    crack = draw_lines(crack_lines, [1.8, 1.8])
    settled = draw_polys(low) * face
    rock = (L['id'] == 3 * 8 + 4).astype(np.float32) * (L['a'] / .3 - .5)
    jcol, mossy = joint_fill(rng, seed, .005, -.3)
    base = mix(base, jcol, (1 - face) ** .8)
    base = mix(base, lin((52, 50, 48)), .9 * crack)
    h = face * (.8 + cell_noise(L, rng) * .02 + .3 * rock - .05 * settled + .012 * unit(blur(lum(G), 2))) \
        + (1 - face) * (.25 + .1 * mossy) - .15 * crack * face + .02 * gum
    rough = .82 + .08 * (1 - face) - .1 * gum
    res = dict(alb=base, h=h, rough=rough, cav=np.clip(.6 * (1 - face) + crack, 0, 1))
    res = weeds_in_joints(res, rng, seed, 1 - face, px, 12, 16)
    lf, lid = leaves(rng, 9, (24, 42))
    lc = lin([(150, 96, 44), (176, 128, 56), (122, 80, 46), (160, 112, 52)])[lid % 4]
    res['alb'] = mix(res['alb'], lc, .95 * lf)
    return res


@family('wv_kerb_granite', 'Flamed grey granite kerb: U along the kerb, one metre units with joints at 0.5 and 1.5 m '
        'of the 2 m repeat (as kerb_concrete), salt-and-pepper speckle; faces and chamfers are geometry', 2.0, .004,
        .78, (150, 148, 146), 'kerb', 'roads', 7401, phys='concrete')
def kerb_granite(rng, seed):
    rep = 2.0
    L = rows_layout(rep, rep, [[1.0, 1.0]], .008, [.5])
    face = face_from_inner(np.minimum(L['a'] - .004, L['L'] - .004 - L['a']), .004)
    g = raw('granite', kuwa=2)
    base, G, _ = paint_units(L, rng, g, [(150, 148, 146), (142, 140, 140)], None, .03, .7, 1.4)
    sp = np.zeros((S, S), np.float32)
    F1, cid, _ = worley(6, seed + 1)
    k = cid.max() + 1
    rr_ = np.random.default_rng(seed + 1)
    sp_c = lin([(52, 50, 54), (212, 208, 204), (176, 150, 146)])[rr_.choice(3, k, p=[.55, .3, .15])][cid]
    sp = sstep(1.6, .8, F1) * (rr_.random(k)[cid] < .55)
    base = mix(base, sp_c, .5 * sp)
    grime = sstep(.3, 1.5, noise(seed + 2, 60))
    base = mix(base, base * np.array([.78, .76, .72]), .35 * grime)
    base = mix(base, lin((86, 82, 76)), (1 - face) ** .8)
    h = face * (.75 + .08 * noise(seed + 3, 1.2) + .05 * sp) + (1 - face) * .2
    rough = .78 + .1 * (1 - face)
    return dict(alb=base, h=h, rough=rough, cav=.6 * (1 - face))


@family('wv_gutter_channel', 'Precast concrete gutter: four 0.5 m lanes across V (map one 0.5 m wide gutter to a '
        'V quarter), 0.5 m units along U, a dished profile, a dark wet flow line, silt and leaves in the dish',
        2.0, .016, .84, (156, 150, 140), 'gutter', 'roads', 7431, phys='concrete')
def gutter(rng, seed):
    rep = 2.0
    lane = .5
    offs = list(rng.uniform(0, .5, 4))
    L = rows_layout(rep, lane, [[.5] * 4] * 4, .006, offs)
    face_u = face_from_inner(np.minimum(L['a'] - .003, L['L'] - .003 - L['a']), .004)
    t = L['b'] / lane
    dish = np.clip((t - .14) / .72, 0, 1)
    prof = np.clip(np.sin(np.pi * dish), 0, 1) ** 1.3
    flat = (t < .14) | (t > .86)
    base, G, _ = paint_units(L, rng, raw('concrete_paver'), [(176, 170, 158), (168, 162, 150), (182, 176, 164)],
                             None, .03, .45)
    line = np.exp(-((t - .5 + .03 * noise(seed + 1, aniso=(6, 120))) / .09) ** 2)
    wet = np.clip(line * (.6 + .5 * sstep(-.5, 1.0, noise(seed + 2, aniso=(10, 90)))), 0, 1)
    silt = np.clip(prof * sstep(.0, 1.2, noise(seed + 3, 30)) * .8, 0, 1)
    base = mix(base, lin((110, 100, 84)), .55 * silt)
    base = mix(base, lin((64, 62, 58)), .65 * wet)
    edge_dirt = np.exp(-np.minimum(t, 1 - t) / .03)
    base = mix(base, base * .72, .5 * edge_dirt)
    base = mix(base, lin((70, 66, 60)), (1 - face_u) ** .8)
    lf, lid = leaves(rng, 22, (20, 40))
    lf *= sstep(.2, .5, prof)
    lc = lin([(150, 96, 44), (176, 128, 56), (122, 80, 46), (98, 70, 44)])[lid % 4]
    base = mix(base, lc, .95 * lf)
    h = .8 - .55 * prof + .02 * noise(seed + 4, 2)
    h = h * face_u + (1 - face_u) * .1 + .06 * lf + .03 * silt
    rough = .84 - .5 * wet + .05 * silt
    return dict(alb=base, h=h, rough=rough, cav=np.clip(.5 * (1 - face_u) + .2 * prof, 0, 1))


def slab_rows(rng, total, heights, lengths):
    rows = []
    hsum = 0
    for hgt in heights:
        out = []
        while sum(out) < total - max(lengths):
            out.append(float(rng.choice(lengths)))
        rest = total - sum(out)
        if rest < min(lengths) * .6:
            out[-1] += rest
        else:
            out.append(rest)
        rows.append((hsum, hgt, out, rng.uniform(0, total)))
        hsum += hgt
    return rows


def slab_field(rng, x0, y0, size, heights, lengths):
    """Random-course ashlar slabs filling [x0, x0+size] x [y0, y0+size] (metres, PNG axes). Each course starts at a
    random offset; copies shifted by +-size close the course (periodic when size = rep, else clip to the field)."""
    rects = []
    for (ry, rh, lens, off) in slab_rows(rng, size, heights, lengths):
        x = off
        for ln in lens:
            for wrap in (-size, 0, size):
                ax = x0 + x + wrap
                rects.append((ax, y0 + ry, ax + ln, y0 + ry + rh))
            x += ln
    return rects


MARKET_PAL = [(176, 166, 148), (166, 156, 138), (186, 176, 156), (156, 150, 140), (124, 128, 136), (170, 158, 136)]


def market_finish(rng, seed, L, rep, band=None):
    face = face_from_inner(L['inner'], .006)
    base, G, pick = paint_units(L, rng, raw('market_stone'), MARKET_PAL, [.24, .2, .16, .14, .12, .14], .04, .5)
    if band is not None:
        bl, _, _ = paint_units(L, rng, raw('bluestone'), [(84, 90, 98), (92, 96, 104), (78, 84, 92)], None, .04, .6)
        chisel = np.sin(2 * np.pi * (L['a'] / .003)) * .5 + .5
        bl *= (1 + .05 * chisel)[..., None]
        base = mix(base, bl, band)
    polish = sstep(.0, 1.4, noise(seed + 1, 160)) * .6
    base = mix(base, base * 1.12 + .004, polish)
    stain = sstep(.5, 1.6, noise(seed + 2, 40))
    base = mix(base, base * np.array([.74, .72, .7]), .4 * stain)
    gum = np.zeros((S, S), np.float32)
    for _ in range(40):
        stamp(gum, rng.uniform(0, S), rng.uniform(0, S), 4, 4, disc_fn(rng.uniform(1.2, 2.4)))
    base = mix(base, lin((90, 88, 86)), .5 * gum)
    jcol, mossy = joint_fill(rng, seed, .008, -.1)
    base = mix(base, jcol, (1 - face) ** .8)
    crack_lines = [walk(rng, rng.uniform(0, S), rng.uniform(0, S), rng.uniform(0, 6.3), rng.uniform(40, 90), 4, .4,
                        .5) for _ in range(5)]
    crack = draw_lines(crack_lines, [1.4] * 5) * face
    base = mix(base, lin((60, 58, 56)), .85 * crack)
    lvl = cell_noise(L, rng) * .025
    h = face * (.8 + lvl + .02 * unit(blur(lum(G), 2))) + (1 - face) * (.3 + .1 * mossy) - .2 * crack + .02 * gum
    rough = .72 - .12 * polish + .1 * (1 - face)
    res = dict(alb=base, h=h, rough=rough, cav=np.clip(.6 * (1 - face) + crack, 0, 1))
    res = weeds_in_joints(res, rng, seed, 1 - face, px_of(rep), 8, 10)
    lf, lid = leaves(rng, 12, (14, 28))
    lc = lin([(150, 96, 44), (176, 128, 56), (122, 80, 46), (160, 112, 52)])[lid % 4]
    res['alb'] = mix(res['alb'], lc, .95 * lf)
    return res


@family('wv_market_slabs', 'Market-square paving: large-format natural stone slabs in random-course ashlar (400-600 '
        'mm courses, 400-900 mm slabs, 8 mm joints) framed by a 300 mm dark blue-stone border band along U = 0 and '
        'V = 0 of every 3.6 m repeat; align the band with the square edge', 3.6, .010, .72, (150, 144, 134),
        'slabs_band', 'roads', 7461, phys='paving')
def market_slabs(rng, seed):
    rep, bw = 3.6, .3
    field = slab_field(rng, bw, bw, rep - bw, [.6, .4, .5, .6, .4, .4, .4], [.4, .5, .6, .7, .8, .9])
    field = [(max(a, bw), b, min(c, rep), d) for a, b, c, d in field if c > bw + 1e-6 and a < rep - 1e-6]
    band = []
    y = bw
    for ln in (.9, .9, .75, .75):
        band.append((0, y, bw, y + ln))
        y += ln
    x = bw
    for ln in (.75, .9, .9, .75):
        band.append((x, 0, x + ln, bw))
        x += ln
    band.append((0, 0, bw, bw))
    L = rect_layout(rep, field + band, .008)
    bmask = ((X / S * rep < bw) | (Y / S * rep < bw)).astype(np.float32)
    return market_finish(rng, seed, L, rep, bmask)


@family('wv_market_slabs_plain', 'The market-square slabs without the border band (fills the field between bands, '
        'or plain pedestrian zones)', 3.6, .010, .72, (156, 148, 136), 'slabs', 'roads', 7491, phys='paving')
def market_slabs_plain(rng, seed):
    rep = 3.6
    rects = slab_field(rng, 0, 0, rep, [.6, .4, .5, .6, .4, .4, .4, .3], [.4, .5, .6, .7, .8, .9])
    L = rect_layout(rep, rects, .008)
    return market_finish(rng, seed, L, rep)


# ---- road markings decal atlas
MARK_CELLS = {
    # name: (x0, y0, x1, y1) in metres of the 4 m atlas (PNG axes: y down). Usage notes in the README.
    'centre_dash_3m': (.5, .15, 3.5, .30),
    'edge_line_4m_tiling': (0, .55, 4.0, .70),
    'stop_line': (.25, .9, 3.75, 1.3),
    'kerb_line_yellow_tiling': (0, 1.55, 4.0, 1.65),
    'zebra_bar': (.1, 2.0, .6, 3.9),
    'zebra_bar_worn': (.8, 2.0, 1.3, 3.9),
    'yield_teeth': (1.6, 2.0, 3.9, 2.7),
    'arrow_straight': (1.6, 2.85, 2.55, 3.95),
    'arrow_turn': (2.75, 2.85, 3.9, 3.95),
}


def mark_shapes(rng):
    """Polygons (metres) for each atlas cell."""
    sh = {}
    sh['centre_dash_3m'] = [[(.5, .15), (3.5, .15), (3.5, .3), (.5, .3)]]
    sh['edge_line_4m_tiling'] = [[(-.1, .55), (4.1, .55), (4.1, .7), (-.1, .7)]]
    sh['stop_line'] = [[(.25, .9), (3.75, .9), (3.75, 1.3), (.25, 1.3)]]
    sh['kerb_line_yellow_tiling'] = [[(k * 1.0 + .0, 1.55), (k * 1.0 + .5, 1.55), (k * 1.0 + .5, 1.65),
                                      (k * 1.0, 1.65)] for k in range(4)]
    sh['zebra_bar'] = [[(.1, 2.0), (.6, 2.0), (.6, 3.9), (.1, 3.9)]]
    sh['zebra_bar_worn'] = [[(.8, 2.0), (1.3, 2.0), (1.3, 3.9), (.8, 3.9)]]
    sh['yield_teeth'] = [[(1.65 + k * .75, 2.05), (2.25 + k * .75, 2.05), (1.95 + k * .75, 2.65)] for k in range(3)]
    ax, ay = 2.075, 2.9
    sh['arrow_straight'] = [[(ax - .08, ay + 1.0), (ax + .08, ay + 1.0), (ax + .08, ay + .42), (ax + .28, ay + .42),
                             (ax, ay + .0), (ax - .28, ay + .42), (ax - .08, ay + .42)]]
    bx, by = 2.95, 2.9
    sh['arrow_turn'] = [[(bx + .0, by + 1.0), (bx + .16, by + 1.0), (bx + .16, by + .5), (bx + .5, by + .5),
                         (bx + .5, by + .66), (bx + .9, by + .42), (bx + .5, by + .18), (bx + .5, by + .34),
                         (bx + .0, by + .34)]]
    return sh


@family('wv_road_markings', 'Worn painted road-marking decal atlas (RGBA, alpha = paint): 3 m centre dash, tiling '
        'edge line, stop line, tiling yellow kerb dashes, zebra bars (fresh and worn), yield teeth, straight and '
        'turn arrows; white paint, yellow by its own cell; 4 m atlas, cells in manifest', 4.0, .003, .62,
        (226, 222, 210), 'decal_atlas', 'roads', 7521, alpha=True, phys='asphalt')
def road_markings(rng, seed):
    rep = 4.0
    px = px_of(rep)
    sh = mark_shapes(rng)
    paint = np.zeros((S, S), np.float32)
    yellow = np.zeros((S, S), np.float32)
    for name, polys in sh.items():
        m = draw_polys([[(x * px, y * px) for x, y in p] for p in polys], wrap=True)
        paint = np.maximum(paint, m)
        if 'yellow' in name:
            yellow = np.maximum(yellow, m)
    # Wear: tyre-worn holes, chips at edges, a heavily worn zebra bar and a faded patch on the stop line.
    x0, y0, x1, y1 = MARK_CELLS['zebra_bar_worn']
    worncell = ((X / px >= x0) & (X / px < x1) & (Y / px >= y0) & (Y / px < y1)).astype(np.float32)
    w = .15 * noise(seed + 1, 5) + .75 * noise(seed + 2, 22) + .4 * noise(seed + 3, aniso=(50, 8))
    holes = sstep(1.45, 1.55, w + 1.1 * worncell)
    edge = np.clip(blur(paint, 2.5) * (1 - paint) + paint * (1 - blur(paint, 2.5)), 0, 1)
    chips_ = sstep(1.9, 2.05, noise(seed + 4, 5) + 1.5 * edge) * paint
    alpha = np.clip(paint - holes - chips_, 0, 1)
    alpha = sstep(.35, .65, blur(alpha, .7))
    rp = raw('road_paint')
    base = lin((232, 228, 216)) * (1 + .4 * (rel(rp) - 1))
    base = mix(base, lin((214, 170, 52)) * (1 + .3 * (rel(rp) - 1)), yellow)
    grime = sstep(.0, 1.5, noise(seed + 5, 30) + .5 * noise(seed + 6, 4))
    base = mix(base, base * np.array([.74, .72, .7]), .45 * grime)
    tyre = sstep(.6, 1.6, noise(seed + 7, aniso=(4, 60)))
    base = mix(base, base * .62, .35 * tyre)
    h = .2 + .7 * alpha + .04 * noise(seed + 8, 1.5) * alpha
    rough = .62 + .2 * grime
    return dict(alb=base, h=h, rough=rough, cav=np.zeros((S, S), np.float32), alpha=alpha)


# ============================================================================================== FACADES
BRICK_RED = dict(stretcher=[(152, 72, 52), (166, 84, 58), (138, 62, 46), (176, 98, 64), (128, 58, 46),
                            (158, 90, 68), (146, 78, 60)],
                 sw=[.18, .18, .14, .12, .12, .14, .12],
                 header=[(112, 58, 48), (126, 66, 52), (98, 54, 48), (146, 76, 56), (86, 58, 58)],
                 hw=[.26, .24, .18, .18, .14],
                 mortar=(196, 186, 168), design=(140, 82, 66))
BRICK_YELLOW = dict(stretcher=[(206, 170, 114), (196, 158, 102), (214, 184, 130), (188, 150, 98), (200, 168, 122),
                               (178, 146, 102), (212, 176, 118)],
                    sw=[.18, .16, .14, .14, .14, .12, .12],
                    header=[(182, 134, 86), (164, 150, 126), (196, 156, 104), (150, 120, 92), (172, 140, 98)],
                    hw=[.24, .2, .22, .16, .18],
                    mortar=(208, 200, 184), design=(192, 160, 112))


def brick_wall(rng, seed, bond, col, raw_name):
    rep = 1.35
    L = brick_bond(rep, bond)
    hdr = L['header'][L['id']]
    ch = chips(L, rng, 90, (.006, .016))
    face = face_from_inner(L['inner'] - .006 * ch, .005)
    src = raw(raw_name)
    st, _ = board_colours(rng, L['n'], col['stretcher'], col['sw'], .05)
    hd, _ = board_colours(rng, L['n'], col['header'], col['hw'], .05)
    bt = np.where(L['header'][:, None], hd, st)
    G = sample_cells(src, L, rng, 1.0)
    rr = G / src.mean((0, 1))
    base = bt[L['id']] * (1 + .55 * (rr - 1))
    # Painted brick character: a soft pale bloom on some bricks, a darker fire-flash at one end of others.
    bloom = sstep(.8, 1.8, cell_noise(L, rng)) * sstep(-.5, 1.5, noise(seed + 1, 6))
    base = mix(base, base * np.array([1.18, 1.14, 1.1]) + .01, .35 * bloom)
    flash = sstep(1.0, 2.0, cell_noise(L, rng)) * np.clip(1 - L['a'] / np.maximum(L['L'], 1e-3) * 1.6, 0, 1)
    base = mix(base, base * np.array([.62, .58, .6]), .5 * flash)
    base *= (1 + .07 * edge_band(L['inner'], face, .008))[..., None]
    mr = raw('render')
    mortar = lin(col['mortar']) * (1 + .35 * (rel(mr) - 1)) * (1 + .06 * noise(seed + 2, 2))[..., None]
    mortar = mix(mortar, mortar * .8, .4 * sstep(.4, 1.6, noise(seed + 3, 40)))
    joint = (1 - face)
    base = mix(base, mortar, joint ** .9)
    base = mix(base, base * .74, .55 * ch * face)
    lvl = cell_noise(L, rng) * .035
    tu = cell_noise(L, rng) * .04 * (L['a'] / np.maximum(L['L'], 1e-3) - .5)
    tv = cell_noise(L, rng) * .04 * (L['b'] / L['H'] - .5)
    det = .03 * unit(blur(lum(G), 1.3))
    h = face * (.78 + lvl + tu + tv + det) + (1 - face) * (.3 + .03 * noise(seed + 4, 1.5)) - .14 * ch * face
    rough = .82 + .08 * joint - .04 * bloom
    return dict(alb=base, h=h, rough=rough, cav=np.clip(.5 * joint + .3 * ch, 0, 1), L=L, face=face, joint=joint,
                hdr=hdr, ch=ch, mortar=mortar)


@family('wv_brick_red_flemish', 'Red-brown Flemish brick in Flemish bond (215 x 102.5 x 65 mm, 10 mm joints; '
        'stretcher, header in every course, darker burnt headers); 4 bond units x 18 courses', 1.35, .012, .82,
        BRICK_RED['design'], 'brick_flemish', 'facades', 8101, phys='brick')
def brick_red_flemish(rng, seed):
    return brick_wall(rng, seed, 'flemish', BRICK_RED, 'brick_red')


@family('wv_brick_red_stretcher', 'Red-brown brick in stretcher (half) bond, same brick and joint module; 6 bricks '
        'x 18 courses', 1.35, .012, .82, BRICK_RED['design'], 'brick_stretcher', 'facades', 8131, phys='brick')
def brick_red_stretcher(rng, seed):
    return brick_wall(rng, seed, 'stretcher', BRICK_RED, 'brick_red')


@family('wv_brick_yellow_flemish', 'Pale yellow Flemish brick (the Boom/Kempen yellow), Flemish bond, ochre and '
        'grey headers', 1.35, .012, .82, BRICK_YELLOW['design'], 'brick_flemish', 'facades', 8161, phys='brick')
def brick_yellow_flemish(rng, seed):
    return brick_wall(rng, seed, 'flemish', BRICK_YELLOW, 'brick_yellow')


@family('wv_brick_yellow_stretcher', 'Pale yellow brick in stretcher bond', 1.35, .012, .82, BRICK_YELLOW['design'],
        'brick_stretcher', 'facades', 8191, phys='brick')
def brick_yellow_stretcher(rng, seed):
    return brick_wall(rng, seed, 'stretcher', BRICK_YELLOW, 'brick_yellow')


def streaks(seed, density=1.0):
    """Vertical run-down streaks (soot, rain), periodic, stronger in broad bands."""
    s = sstep(1.0 / density, 2.2 / density, noise(seed, aniso=(240, 4)) + .3 * noise(seed + 1, aniso=(60, 3)))
    return s * sstep(-.2, 1.0, noise(seed + 2, aniso=(120, 60)))


@family('wv_brick_red_soot', 'Red Flemish-bond brick blackened by soot and traffic grime: run-down streaks, '
        'darkened brick faces in broad patches, black mortar (same bond as wv_brick_red_flemish)', 1.35, .012, .84,
        (104, 64, 54), 'brick_flemish', 'facades', 8221, phys='brick')
def brick_red_soot(rng, seed):
    r = brick_wall(rng, seed, 'flemish', BRICK_RED, 'brick_red')
    soot = rel(raw('soot'))
    st = np.clip(streaks(seed + 10, 1.1) + .6 * sstep(.2, 1.6, noise(seed + 11, 90)), 0, 1)
    col = lin((46, 42, 42)) * (1 + .3 * (soot - 1))
    a = mix(r['alb'], r['alb'] * col / lin((120, 120, 120)), .75 * st)
    a = mix(a, lin((54, 50, 48)), .55 * r['joint'] * (.4 + .6 * st))
    r.update(alb=a, rough=r['rough'] + .04 * st)
    return r


@family('wv_brick_yellow_stained', 'Yellow Flemish-bond brick with rain streaks, white salt bloom on some bricks, '
        'green algae patches and rust runs below old wall anchors', 1.35, .012, .84, (172, 146, 106),
        'brick_flemish', 'facades', 8251, phys='brick')
def brick_yellow_stained(rng, seed):
    r = brick_wall(rng, seed, 'flemish', BRICK_YELLOW, 'brick_yellow')
    L, face = r['L'], r['face']
    st = streaks(seed + 10, .9)
    a = mix(r['alb'], r['alb'] * np.array([.72, .72, .74]), .5 * st)
    salt_b = sstep(1.2, 2.0, cell_noise(L, rng)) * sstep(.3, 1.0, L['b'] / L['H']) * face
    a = mix(a, lin((232, 230, 222)), .55 * salt_b * sstep(-.4, .8, noise(seed + 12, 3)))
    alg = sstep(.4, 1.6, noise(seed + 13, 70)) * (.6 + .4 * r['joint'])
    a = mix(a, a * rel(raw('algae')) * np.array([.72, .86, .62]), .5 * alg)
    pts = [(rng.uniform(0, S), rng.uniform(0, S)) for _ in range(3)]
    head, run = fixings(pts, 5, rust=1.0, rust_len=(120, 260), rust_w=4, rng=rng)
    a = mix(a, a * np.array([.62, .44, .3]), .7 * run)
    a = mix(a, lin((70, 48, 38)), head)
    r.update(alb=a, rough=r['rough'] + .05 * alg)
    return r


def damp_overlay(r, rng, seed):
    v = vup()
    z = v * 1.35  # metres above the bottom of the strip; plinth top at 0.45 m
    edge = .88 + .08 * noise(seed + 20, aniso=(14, 70)) + .03 * noise(seed + 21, 4)
    keep = sstep(1.3, 1.12, z)  # the top rows stay identical to the base family (seamless join above the strip)
    wet = sstep(edge, edge - .35, z) * keep
    tide = np.exp(-((z - edge) / .025) ** 2) * (z < edge + .05) * keep
    a = mix(r['alb'], r['alb'] * np.array([.66, .64, .62]), .8 * wet)
    salt = np.clip(tide * .9 + .4 * sstep(1.0, 2.0, noise(seed + 22, 3)) * sstep(edge - .1, edge + .05, z)
                   * sstep(edge + .25, edge, z), 0, 1) * keep
    a = mix(a, lin((226, 224, 214)), .6 * salt)
    alg = sstep(.7, .48, z + .12 * noise(seed + 23, 14)) * sstep(.1, 1.2, noise(seed + 24, 30)) * keep
    a = mix(a, a * rel(raw('algae')) * np.array([.6, .82, .5]), .65 * alg)
    erode = wet * r['joint']
    h = r['h'] - .12 * erode * (.5 + .5 * sstep(-.5, 1, noise(seed + 25, 2)))
    a = mix(a, lin((50, 54, 40)), .4 * erode)
    r.update(alb=a, h=h, rough=r['rough'] - .2 * wet + .1 * alg, cav=np.clip(r['cav'] + .3 * erode, 0, 1))
    return r


@family('wv_brick_red_damp', 'STRIP (not periodic in V): wv_brick_red_flemish with rising damp for the lowest '
        '1.35 m of a wall above a 0.45 m plinth: dark wet band, white salt tide line, algae, eroded mortar; the top '
        'rows are identical to the base family', 1.35, .012, .82, BRICK_RED['design'], 'brick_flemish', 'facades',
        8101, match='wv_brick_red_flemish', phys='brick', tiling='u_only')
def brick_red_damp(rng, seed):
    return damp_overlay(brick_wall(rng, seed, 'flemish', BRICK_RED, 'brick_red'), rng, seed)


@family('wv_brick_yellow_damp', 'STRIP (not periodic in V): wv_brick_yellow_flemish with rising damp (see '
        'wv_brick_red_damp)', 1.35, .012, .82, BRICK_YELLOW['design'], 'brick_flemish', 'facades', 8161,
        match='wv_brick_yellow_flemish', phys='brick', tiling='u_only')
def brick_yellow_damp(rng, seed):
    return damp_overlay(brick_wall(rng, seed, 'flemish', BRICK_YELLOW, 'brick_yellow'), rng, seed)


def painted_brick(rng, seed, paint_srgb, peel=.0, chalk=.0):
    r = brick_wall(rng, seed + 1, 'flemish', BRICK_RED, 'brick_red')
    lw = rel(raw('limewash'))
    paint = lin(paint_srgb) * (1 + .5 * (lw - 1))
    paint = mix(paint, paint * np.array([.9, .9, .88]), .35 * r['joint'])
    region = noise(seed + 7, 70)
    fl = .7 * noise(seed + 4, aniso=(16, 30)) + .3 * noise(seed + 5, 9) + .12 * noise(seed + 6, 3)
    flake = sstep(1.45 - 1.25 * peel, 1.5 - 1.25 * peel, fl + .7 * region)
    thin = sstep(.6, 1.6, noise(seed + 8, 30) + .4 * region) * (1 - flake) * (.35 + .6 * peel)
    a = mix(paint, r['alb'], .45 * thin)
    a = mix(a, r['alb'] * .92, flake)
    lip = np.clip(2 * blur(flake, 1.2) - 2 * flake, 0, 1)
    a = mix(a, a * .82, .45 * lip)
    a = mix(a, a * 1.06 + .01, chalk * sstep(.0, 1.5, noise(seed + 9, 40)))
    st = streaks(seed + 30, .8)
    a = mix(a, a * np.array([.8, .8, .78]), .45 * st)
    h = r['h'] * .85 + .15 * (1 - flake) * .9 + .08 * lip + .25 * r['joint'] * (1 - flake)
    rough = .74 + .14 * flake + .06 * chalk
    r.update(alb=a, h=h, rough=rough, cav=np.clip(.35 * r['joint'] + .3 * flake * r['joint'], 0, 1))
    return r


@family('wv_brick_painted_white', 'Whitewashed Flemish brick: chalky lime white over brick and mortar, thin where '
        'the brick shows through, small flakes, faint streaks', 1.35, .010, .76, (222, 218, 206), 'brick_flemish',
        'facades', 8301, phys='brick')
def brick_painted_white(rng, seed):
    return painted_brick(rng, seed, (236, 232, 220), .1, .3)


@family('wv_brick_painted_bone', 'Painted Flemish brick in the palette bone (STYLE_GUIDE bone), small flakes',
        1.35, .010, .76, (190, 184, 168), 'brick_flemish', 'facades', 8331, phys='brick')
def brick_painted_bone(rng, seed):
    return painted_brick(rng, seed, (200, 194, 178), .12, .15)


@family('wv_brick_painted_sage', 'Painted Flemish brick in a light Showhome sage, small flakes', 1.35, .010, .76,
        (156, 164, 128), 'brick_flemish', 'facades', 8361, phys='brick')
def brick_painted_sage(rng, seed):
    return painted_brick(rng, seed, (166, 174, 138), .12, .1)


@family('wv_brick_painted_bone_peeling', 'Abandoned: bone paint faded, chalky and peeling off in big flakes to '
        'red brick (faded-paint variant)', 1.35, .010, .8, (176, 156, 134), 'brick_flemish', 'facades', 8391,
        phys='brick')
def brick_painted_bone_peeling(rng, seed):
    return painted_brick(rng, seed, (204, 198, 180), .55, .5)


def render_core(rng, seed, colour=(226, 216, 196), raw_name='render'):
    rr = rel(raw(raw_name))
    base = lin(colour) * (1 + .45 * (rr - 1))
    trowel = noise(seed + 1, aniso=(30, 70)) * .5 + noise(seed + 2, aniso=(70, 25)) * .5
    base *= (1 + .035 * trowel)[..., None]
    patches = sstep(.9, 1.0, noise(seed + 3, 55)) * .6
    base = mix(base, base * np.array([.94, .94, .92]), patches)
    st = streaks(seed + 4, .8)
    base = mix(base, base * np.array([.78, .78, .76]), .45 * st)
    cracks = draw_lines([walk(rng, rng.uniform(0, S), rng.uniform(0, S), rng.uniform(0, 6.3), rng.uniform(80, 260),
                              4, .5, .3) for _ in range(6)], [1.0] * 6)
    base = mix(base, base * .62, .7 * cracks)
    h = .5 + .12 * trowel + .05 * noise(seed + 5, 1.5) + .1 * patches - .4 * cracks
    return dict(alb=base, h=h, rough=.86 + .03 * st, cav=cracks, st=st)


@family('wv_render_smooth', 'Smooth cream cement render / plaster: trowel marks, repair patches, hairline cracks, '
        'faint rain streaks', 2.0, .002, .86, (214, 204, 184), 'render', 'facades', 8501, phys='brick')
def render_smooth(rng, seed):
    return render_core(rng, seed)


def half(m):
    """A 1.35 m map tiled 2 x 2 and box-halved: the same brick at a 2.7 m repeat."""
    t = np.concatenate([np.concatenate([m, m], 1), np.concatenate([m, m], 1)], 0)
    sh = (S, 2, S, 2) + t.shape[2:]
    return t.reshape(sh).mean((1, 3)).astype(np.float32)


@family('wv_render_spalled', 'Abandoned render: the cream plaster has fallen off in patches down to red stretcher '
        'brick (same brick module), with a raised broken edge, damp staining and cracks', 2.7, .020, .86,
        (188, 160, 136), 'render', 'facades', 8531, phys='brick')
def render_spalled(rng, seed):
    r = render_core(rng, seed, (222, 208, 182), 'plaster_weathered')
    b = brick_wall(rng, seed + 5, 'stretcher', BRICK_RED, 'brick_red')
    balb, bh, bj = half(b['alb']), half(b['h']), half(b['joint'])
    spall_n = .8 * noise(seed + 6, 60) + .35 * noise(seed + 7, 16) + .12 * noise(seed + 8, 4)
    spall = sstep(1.05, 1.12, spall_n + .3 * noise(seed + 9, 120))
    rim = np.clip(blur(spall, 2.5) - spall, 0, 1) * 2.5
    a = mix(r['alb'], balb * .9, spall)
    a = mix(a, a * .72, .5 * np.clip(blur(spall, 8) - spall, 0, 1) * 2)
    a = mix(a, lin((236, 228, 210)), .4 * rim)
    h = (.55 + .15 * (r['h'] - .5)) * (1 - spall) + bh * .35 * spall + .08 * rim
    r.update(alb=a, h=h, rough=r['rough'] * (1 - spall) + .84 * spall,
             cav=np.clip(r['cav'] + .4 * spall * bj, 0, 1))
    return r


@family('wv_stone_plinth', 'Natural stone plinth / base course: grey sandstone ashlar, 0.45 m courses (one course = '
        'the kit plinth height), 0.45-0.9 m blocks, tooled faces with a smooth drafted margin, 8 mm lime joints, '
        'green and dirt splash at the course foot', 1.8, .012, .84, (144, 140, 128), 'ashlar', 'facades', 8601,
        phys='concrete')
def stone_plinth(rng, seed):
    rep = 1.8
    rows = [sett_lengths(rng, rep, .45, .9) for _ in range(4)]
    L = rows_layout(rep, .45, rows, .008, list(rng.uniform(0, rep, 4)))
    ch = chips(L, rng, 40, (.01, .03))
    face = face_from_inner(L['inner'] - .01 * ch, .006)
    base, G, _ = paint_units(L, rng, raw('plinth_stone'), [(150, 146, 132), (156, 150, 134), (144, 141, 130),
                                                          (170, 160, 140), (132, 132, 126)], None, .04, .55, 1.2)
    margin = sstep(.03, .02, np.maximum(L['inner'], 0)) * face
    tool = .5 + .5 * np.sin(2 * np.pi * ((X + Y * .6) / S * rep / .006))
    tool *= sstep(-.5, 1.0, noise(seed + 1, 3))
    base *= (1 + .05 * tool * (1 - margin))[..., None]
    base = mix(base, base * 1.08, .5 * margin)
    foot = sstep(.6, 1.0, L['b'] / L['H']) * face
    alg = foot * sstep(-.4, 1.2, noise(seed + 2, 12))
    base = mix(base, base * np.array([.72, .8, .62]), .5 * alg)
    base = mix(base, lin((178, 170, 152)), (1 - face) ** .8)
    base = mix(base, base * .78, .5 * ch * face)
    h = face * (.78 + cell_noise(L, rng) * .02 + .06 * tool * (1 - margin) + .04 * unit(blur(lum(G), 1.5))
                - .03 * margin) + (1 - face) * .32 - .15 * ch * face
    rough = .84 - .04 * margin + .06 * (1 - face)
    return dict(alb=base, h=h, rough=rough, cav=np.clip(.5 * (1 - face) + .3 * ch, 0, 1))


@family('wv_bluestone', 'Dressed Belgian blue stone for sills, lintels, thresholds, copings and quoins: chiselled '
        'parallel lines across U (the classic tooled finish), pale fossil flecks, weathered paler patches; no '
        'joints (pieces are separate geometry)', 1.0, .003, .66, (92, 96, 104), 'stone_trim', 'facades', 8631,
        phys='concrete')
def bluestone(rng, seed):
    b = raw('bluestone', kuwa=2)
    base = lin((90, 96, 106)) * (1 + .55 * (rel(b) - 1))
    lines = np.sin(2 * np.pi * (X / S * 1.0 / .004 + 1.5 * noise(seed + 1, aniso=(120, 30))))
    lines *= .5 + .5 * sstep(-.6, 1.2, noise(seed + 2, aniso=(20, 50)))
    base *= (1 + .04 * lines)[..., None]
    pale = sstep(.3, 1.8, noise(seed + 3, 80))
    base = mix(base, lin((128, 134, 140)) * lum(rel(b))[..., None], .3 * pale)
    fos = np.zeros((S, S), np.float32)
    for _ in range(140):
        stamp(fos, rng.uniform(0, S), rng.uniform(0, S), 3, 3, disc_fn(rng.uniform(.6, 1.6)))
    base = mix(base, lin((178, 182, 186)), .55 * fos)
    st = streaks(seed + 4, .8)
    base = mix(base, base * .8, .35 * st)
    h = .5 + .12 * lines + .1 * noise(seed + 5, 2) - .1 * fos
    return dict(alb=base, h=h, rough=.66 + .1 * pale, cav=np.zeros((S, S), np.float32))


def blended_strips(src, n, rng, wmin, wmax, intervals, blend=.14):
    """Continuous face from n strips per repeat (v3): each strip samples its own column range from INSIDE one painted
    plank of the raw (intervals from plank_intervals), and a half-shifted second set cross-fades the joins."""
    widths = np.array([b - a for a, b in intervals])
    outs = []
    for shift in (0.0, .5):
        u = (X / S * n + shift) % n
        bid = np.floor(u).astype(int)
        s = u - np.floor(u)
        x0 = np.zeros(n)
        wpx = np.zeros(n)
        for i in range(n):
            a, b = intervals[rng.choice(len(intervals), p=widths / widths.sum())]
            wpx[i] = min(rng.uniform(wmin, wmax), b - a)
            x0[i] = rng.uniform(a, b - wpx[i])
        v0 = rng.uniform(0, S, n)
        flip = rng.random(n) < .5
        ss = np.where(flip[bid], 1 - s, s)
        sx = x0[bid] + ss * wpx[bid]
        sy = (Y + v0[bid]) % S
        outs.append(np.stack([W.ndi.map_coordinates(src[..., c], [sy, sx], order=1, mode='grid-wrap')
                              for c in range(3)], 2))
    sa = X / S * n % 1
    w = sstep(0, blend, np.minimum(sa, 1 - sa))[..., None]
    return outs[0] * w + outs[1] * (1 - w)


def board_strips(src, L, rng, intervals):
    """Each board samples a strip of the raw inside one painted plank, squeezed across to the board's width."""
    widths = np.array([b - a for a, b in intervals])
    n = L['n']
    px = S / L['rep']
    x0 = np.zeros(n)
    wpx = np.zeros(n)
    for i in range(n):
        a, b = intervals[rng.choice(len(intervals), p=widths / widths.sum())]
        wpx[i] = min(rng.uniform(90, 170), b - a)
        x0[i] = rng.uniform(a, b - wpx[i])
    v0 = rng.uniform(0, S, n)
    t = np.clip(L['a'] / np.maximum(L['L'], 1e-4), 0, 1)
    sx = x0[L['id']] + t * wpx[L['id']]
    sy = (L['b'] * px + v0[L['id']]) % S
    return np.stack([W.ndi.map_coordinates(src[..., c], [sy, sx], order=1, mode='grid-wrap') for c in range(3)], 2)


def grain_lines(seed, lines=40, warp=3.0, width=.14):
    F = X / S * lines + warp * noise(seed, aniso=(140, 22)) + .6 * noise(seed + 1, aniso=(40, 8))
    d = np.abs(F - np.round(F))
    return sstep(width, 0, d).astype(np.float32)


def painted_wood(rng, seed, raw_name, colour, faded=False):
    src = raw(raw_name)
    Wd = blended_strips(src, 5, rng, 140, 190, W.plank_intervals(raw_name, margin=20))
    lumr = lum(rel(Wd))
    paint = lin(colour) * (1 + .55 * (rel(Wd) - 1))
    lines = grain_lines(seed + 2, 30, 2.6, .16)
    fib = noise(seed + 1, aniso=(55, 1.4))
    wood = lin((128, 120, 108)) * (1 + .4 * (lumr[..., None] - 1)) * (1 - .2 * lines)[..., None]
    region = noise(seed + 7, 45)
    fl = .6 * noise(seed + 4, aniso=(26, 6)) + .35 * noise(seed + 5, aniso=(8, 3)) + .2 * noise(seed + 6, 3)
    thr = 1.25 if faded else 1.6
    bare = sstep(thr, thr + .06, fl + .5 * region)
    lip = np.clip(2 * blur(bare, 1.2) - 2 * bare, 0, 1)
    n2 = noise(seed + 8, aniso=(45, 2.6))
    crack = sstep(.05, .015, np.abs(n2)) * sstep(-.2 if faded else .4, .8, region + .3 * noise(seed + 9, 40)) \
        * (1 - bare)
    base = mix(paint, wood, bare)
    chalk = sstep(-.2, 1.4, noise(seed + 3, aniso=(140, 30))) * (1 - bare)
    if faded:
        g = lum(base)[..., None]
        base = mix(base, (base * .5 + g * .5) * 1.35 + .02, .6 * chalk)
    else:
        base = mix(base, base * 1.12 + .005, .3 * chalk)
    base = mix(base, base * np.array([.62, .6, .56]), .55 * crack)
    base = mix(base, base * .86, .4 * lip)
    h = .25 + .10 * fib - .05 * blur(lines, .7) + .42 * (1 - bare) + .1 * lip - .3 * crack
    rough = (.5 if not faded else .62) + .3 * bare + .2 * crack + .1 * chalk
    return dict(alb=base, h=h, rough=rough, cav=np.clip(crack + .3 * bare, 0, 1))


@family('wv_wood_paint_green', 'Painted joinery (doors, window frames, shopfronts, benches): deep bottle green over '
        'timber, grain along V, cracks and small flakes to grey wood', 1.0, .004, .5, (52, 78, 62), 'timber_v',
        'facades', 8701, phys='wood_thin')
def wood_paint_green(rng, seed):
    return painted_wood(rng, seed, 'paint_green', (50, 78, 60))


@family('wv_wood_paint_oxblood', 'Painted joinery in oxblood red', 1.0, .004, .5, (110, 48, 42), 'timber_v',
        'facades', 8731, phys='wood_thin')
def wood_paint_oxblood(rng, seed):
    return painted_wood(rng, seed, 'paint_oxblood', (112, 46, 40))


@family('wv_wood_paint_cream', 'Painted joinery in cream (sash windows, fascias)', 1.0, .004, .52, (214, 204, 180),
        'timber_v', 'facades', 8761, phys='wood_thin')
def wood_paint_cream(rng, seed):
    return painted_wood(rng, seed, 'paint_cream', (222, 212, 186))


@family('wv_wood_paint_green_faded', 'Abandoned: the bottle green faded chalky and peeling to grey wood',
        1.0, .004, .66, (98, 112, 98), 'timber_v', 'facades', 8791, phys='wood_thin')
def wood_paint_green_faded(rng, seed):
    return painted_wood(rng, seed, 'paint_green', (50, 78, 60), faded=True)


@family('wv_wood_paint_oxblood_faded', 'Abandoned: the oxblood faded chalky pink-brown and peeling', 1.0, .004, .66,
        (132, 86, 76), 'timber_v', 'facades', 8821, phys='wood_thin')
def wood_paint_oxblood_faded(rng, seed):
    return painted_wood(rng, seed, 'paint_oxblood', (112, 46, 40), faded=True)


@family('wv_wood_boarding', 'Boarded-up window / door timber: weathered sawn boards of mixed width (90-200 mm) '
        'running along U, dark gaps, butt joints, rusty nails on two battens, odd old painted boards', 1.2, .014,
        .86, (128, 116, 100), 'courses_u', 'facades', 8851, phys='wood_thin')
def wood_boarding(rng, seed):
    # Built with the boards running along PNG Y (grain along Y), transposed at the end so boards run along U.
    rep = 1.2
    px = px_of(rep)
    widths = []
    while sum(widths) < rep - .2:
        widths.append(rng.uniform(.09, .2))
    widths.append(rep - sum(widths))
    edges = np.concatenate([[0], np.cumsum(widths)])
    u = X / S * rep
    v = Y / S * rep
    col = np.clip(np.searchsorted(edges, u, side='right') - 1, 0, len(widths) - 1)
    a = u - edges[col]
    wcol = np.asarray(widths)[col]
    nb = len(widths)
    jpos = rng.uniform(0, rep, nb)
    hasj = rng.random(nb) < .6
    vv = (v - jpos[col]) % rep
    seg = np.where(hasj[col], (vv > rep / 2).astype(int), 0)
    dv = np.where(hasj[col], np.minimum(np.minimum(vv, rep - vv), np.abs(vv - rep / 2)), 9.0)
    gaps = rng.uniform(.004, .013, nb + 1)
    gaps[nb] = gaps[0]
    gl, gr = gaps[col], gaps[col + 1]
    inner = np.minimum(np.minimum(a - gl / 2, wcol - gr / 2 - a), dv - .003)
    face = face_from_inner(inner, .003)
    bid = col * 2 + seg
    src = raw('boards_weathered')
    # Each board samples its own raw window: across the board -> raw x, along it (the grain) -> raw y.
    L = dict(id=bid, a=a.astype(np.float32), b=v.astype(np.float32), L=wcol.astype(np.float32),
             H=np.full((S, S), rep, np.float32), inner=inner, n=nb * 2, rep=rep)
    G = board_strips(src, L, rng, W.plank_intervals('boards_weathered', margin=14))
    bt, _ = board_colours(rng, nb * 2, [(136, 124, 108), (120, 110, 98), (148, 140, 128), (112, 98, 84),
                                        (130, 118, 100)], None, .06)
    base = bt[bid] * (1 + .6 * (G / src.mean((0, 1)) - 1))
    old = rng.random(nb * 2) < .2
    oc = lin([(96, 120, 104), (196, 186, 160), (126, 64, 54)])[rng.integers(0, 3, nb * 2)]
    pm = old[bid] * sstep(.0, .6, noise(seed + 1, aniso=(60, 8)))
    base = mix(base, oc[bid] * (1 + .3 * (lum(rel(G))[..., None] - 1)), .8 * pm)
    lines = grain_lines(seed + 2, 34, 2.4, .15)
    base *= (1 - .12 * lines)[..., None]
    battens = [.25 * rep, .75 * rep]
    pts = []
    for c in range(nb):
        for bv in battens:
            for k in (.3, .7):
                pts.append(((edges[c] + widths[c] * k) * px, (bv + rng.normal(0, .01)) * px))
    nail, run = fixings(pts, 2.6, rust=.9, rust_len=(20, 60), rust_w=1.8, rng=rng, down_axis=1)
    base = mix(base, base * np.array([.58, .42, .3]), .6 * run)
    base = mix(base, lin((70, 58, 52)), nail)
    gap = (1 - face) ** .6
    base = mix(base, lin((20, 18, 16)), .95 * gap)
    lvl = rng.normal(0, .06, nb * 2)
    h = face * (.72 + lvl[bid] + .05 * noise(seed + 3, aniso=(50, 1.3)) - .04 * lines) + .1 * nail
    rough = .86 - .3 * nail - .05 * pm
    tr = lambda m: np.ascontiguousarray(np.swapaxes(m, 0, 1))  # noqa: E731
    return dict(alb=tr(base), h=tr(h), rough=tr(rough), cav=tr(np.clip(gap, 0, 1)))


@family('wv_shutter_rusted', 'Rusted steel roller shutter: 75 mm slats along U (16 per repeat) with an interlock '
        'groove, faded grey-green paint, rust runs from every joint, dents', 1.2, .012, .6, (110, 116, 104),
        'slats_u', 'facades', 8901, phys='sheet_metal')
def shutter(rng, seed):
    rep, pitch = 1.2, .075
    px = px_of(rep)
    v = Y / S * rep
    k = np.floor(v / pitch).astype(int)
    t = (v - k * pitch) / pitch
    prof = .55 + .32 * np.sin(np.pi * np.clip((t - .08) / .84, 0, 1)) ** .7 - .25 * sstep(.08, 0, t) \
        - .25 * sstep(.92, 1, t)
    prof += .05 * np.exp(-((t - .5) / .06) ** 2)
    dent = np.zeros((S, S), np.float32)
    for _ in range(5):
        x, y, R = rng.uniform(0, S), rng.uniform(0, S), rng.uniform(30, 90)
        stamp(dent, x, y, R, R * .7, lambda DX, DY, R=R: np.clip(1 - (DX / R) ** 2 - (DY / (R * .7)) ** 2, 0, 1) ** 1.5)
    sp = raw('shutter_paint')
    rs = raw('rust')
    paint = lin((112, 124, 112)) * (1 + .45 * (rel(sp) - 1))
    shade = np.random.default_rng(seed).normal(0, .05, 16)[k % 16]
    paint *= (1 + shade)[..., None]
    joint_run = np.zeros((S, S), np.float32)
    for j in range(16):
        yj = (j + 1) * pitch * px
        for _ in range(rng.integers(6, 12)):
            stamp(joint_run, rng.uniform(0, S), yj - 2, 6, 60,
                  rust_fn(rng.uniform(20, 70), rng.uniform(1.5, 4)))
    joint_run = np.clip(blur(joint_run, 1), 0, 1)
    patch = sstep(1.0, 1.25, .7 * noise(seed + 1, 18) + .4 * noise(seed + 2, 4) + .5 * sstep(.75, 1, t))
    rust_c = lin((132, 72, 40)) * (1 + .5 * (rel(rs) - 1))
    base = mix(paint, rust_c, np.clip(.75 * joint_run + patch, 0, 1))
    groove = sstep(.12, 0, np.minimum(t, 1 - t))
    base = mix(base, lin((44, 36, 30)), .8 * groove)
    st = streaks(seed + 3, 1.0)
    base = mix(base, base * .78, .4 * st)
    h = prof - .18 * dent + .03 * patch * noise(seed + 4, 1.5)
    rough = .55 + .3 * patch + .2 * joint_run
    return dict(alb=base, h=h, rough=rough, cav=np.clip(groove, 0, 1))


@family('wv_awning_canvas', 'Faded striped awning canvas: 150 mm stripes along V (bottle green and cream), fine '
        'weave, sun-bleached, dirty; torn edges are geometry', 1.2, .0015, .9, (150, 154, 132), 'fabric',
        'facades', 8931, phys='fabric')
def awning_canvas(rng, seed):
    rep = 1.2
    u = X / S * rep
    stripe = (np.floor(u / .15).astype(int) % 2).astype(np.float32)
    edge = sstep(.004, 0, np.minimum(u % .15, .15 - u % .15))
    la = lum(rel(raw('awning_canvas')))
    la = la - blur(la, 40) + 1  # high-pass: the raw's own stripes must not fight the 150 mm procedural ones
    base = mix(lin((44, 82, 64)), lin((222, 212, 184)), stripe) * (1 + .5 * (la[..., None] - 1))
    weave = np.sin(2 * np.pi * X / S * rep / .0025) * np.sin(2 * np.pi * Y / S * rep / .0025)
    base *= (1 + .04 * weave)[..., None]
    sun = sstep(-.6, 1.2, noise(seed + 1, aniso=(200, 80)))
    g = lum(base)[..., None]
    base = mix(base, base * .6 + g * .4 + .03, .5 * sun)
    st = streaks(seed + 2, .9)
    base = mix(base, base * np.array([.7, .68, .62]), .5 * st)
    base = mix(base, base * .9, .3 * edge)
    h = .5 + .2 * weave + .1 * noise(seed + 3, aniso=(40, 8))
    return dict(alb=base, h=h, rough=.9 - .05 * sun, cav=np.zeros((S, S), np.float32))


# ============================================================================================== ROOFS
TILE_PAL = [(180, 92, 62), (170, 84, 56), (158, 78, 56), (188, 104, 70), (148, 74, 56), (166, 96, 72), (136, 70, 56)]


def pantile_core(rng, seed):
    rep, cw, cg = 2.4, .24, .3
    u = X / S * rep
    v = Y / S * rep
    col = np.floor(u / cw).astype(int) % 10
    row = np.floor(v / cg).astype(int) % 8
    s = (u % cw) / cw
    yin = (v % cg) / cg  # 0 at the course top (lapped under the course above), 1 at its butt
    tid = row * 10 + col
    nt = 80
    pan = s < .62
    # S profile: a concave pan, then a convex roll that laps over the next tile's pan edge.
    prof = np.where(pan, .38 - .26 * np.sin(np.pi * np.clip(s / .62, 0, 1)),
                    .38 + .34 * np.sin(np.pi * np.clip((s - .62) / .38, 0, 1)) ** .8)
    lvl = rng.normal(0, .025, nt)[tid]
    butt = sstep(.95, 1.0, yin)
    h = prof + .22 * yin + lvl - .18 * butt - .06 * sstep(.03, 0, s)
    L = dict(id=tid, a=(s * cw).astype(np.float32), b=(yin * cg).astype(np.float32), L=np.full((S, S), cw, np.float32),
             H=np.full((S, S), cg, np.float32), inner=np.minimum(s * cw, (1 - yin) * cg).astype(np.float32), n=nt,
             rep=rep)
    base, G, _ = paint_units(L, rng, raw('pantile_clay'), TILE_PAL, [.2, .18, .16, .14, .12, .12, .08], .05, .55)
    trough = (s < .62) * np.sin(np.pi * np.clip(s / .62, 0, 1))
    base = mix(base, base * np.array([.82, .78, .76]), .35 * trough * yin)
    bloom = sstep(.4, 1.5, noise(seed + 1, 30)) * (1 - trough)
    base = mix(base, lin((206, 170, 150)), .2 * bloom)
    under = sstep(.9, 1.0, yin)
    base = mix(base, lin((40, 26, 22)), .85 * under)
    return dict(alb=base, h=h, rough=.74 + .06 * trough, cav=np.clip(under + .3 * trough * (1 - yin), 0, 1),
                trough=trough, yin=yin, s=s, tid=tid, L=L)


@family('wv_roof_pantile', 'Red clay pantiles (S tiles): 240 mm cover width along U, 300 mm gauge up the slope '
        '(V up), pan and roll, butt shadows, faint lime bloom; 10 x 8 tiles', 2.4, .035, .74, (160, 86, 60),
        'pantiles', 'roofs', 9101, phys='cladding')
def pantile(rng, seed):
    return pantile_core(rng, seed)


@family('wv_roof_pantile_moss', 'Abandoned pantiles: moss cushions in the pans along the butts, lichen on the rolls, '
        'dirt runs down the pans, a slipped and a broken tile, leaves (same tiles as wv_roof_pantile)', 2.4, .035,
        .8, (136, 92, 66), 'pantiles', 'roofs', 9101, phys='cladding')
def pantile_moss(rng, seed):
    r = pantile_core(rng, seed)
    s, yin, trough = r['s'], r['yin'], r['trough']
    heavy = sstep(-.6, .8, noise(seed + 5, 140))
    nz = noise(seed + 6, 4)
    moss = np.clip(sstep(.55, 1.0, yin + .25 * nz) * sstep(.2, .7, trough + .2 * nz) * heavy * 1.3
                   + sstep(.75, .95, yin) * sstep(1.0, 1.6, noise(seed + 7, 20)) * heavy, 0, 1)
    moss = sstep(.25, .6, blur(moss, 1.5))
    crown = np.clip(blur(moss, 3) * 1.6 - .3, 0, 1)
    mc = mix(lin((44, 62, 30)), lin((134, 152, 62)), np.clip(crown + .2 * noise(seed + 8, 1.4), 0, 1))
    mc *= (1 + .5 * (lum(rel(raw('roof_moss'))) - 1))[..., None]
    lich = sstep(1.4, 1.9, noise(seed + 9, 2.5) + .6 * noise(seed + 10, 15)) * (1 - trough) * (1 - moss)
    a = mix(r['alb'], mix(lin((176, 178, 130)), lin((206, 202, 160)), sstep(-.5, 1, noise(seed + 11, 3))), .7 * lich)
    run = np.zeros((S, S), np.float32)
    for k in range(1, 40, 2):
        run = np.maximum(run, np.roll(moss, k, axis=0) * (1 - k / 40))
    run = blur(run, 1.5) * (1 - moss) * trough
    a = mix(a, a * np.array([.68, .7, .62]), .5 * run)
    a = mix(a, mc, moss)
    broken = (r['tid'] == 34).astype(np.float32) * sstep(.3, .35, yin + .2 * (s - .5))
    a = mix(a, lin((34, 26, 22)), .9 * broken)
    lf, lid = leaves(rng, 18, (18, 32))
    lc = lin([(150, 92, 40), (120, 70, 36), (168, 120, 52), (110, 96, 48)])[lid % 4]
    a = mix(a, lc, lf)
    h = r['h'] + .12 * moss * (.6 + .4 * crown) - .3 * broken + .03 * lf
    r.update(alb=a, h=h, rough=r['rough'] + .18 * moss + .08 * lich, cav=np.clip(r['cav'] + broken, 0, 1))
    return r


SLATE_PAL = [(58, 62, 72), (66, 68, 80), (50, 54, 62), (72, 74, 84), (62, 60, 70), (54, 60, 66)]


def slate_core(rng, seed):
    rep, sw, sg = 2.0, .25, .2
    rows = [[sw] * 8] * 10
    L = rows_layout(rep, sg, rows, .004, [0.0 if r % 2 == 0 else sw / 2 for r in range(10)])
    yin = L['b'] / sg
    face = face_from_inner(np.minimum(L['a'] - .002, L['L'] - .002 - L['a']), .002)
    base, G, _ = paint_units(L, rng, raw('slate_dark'), SLATE_PAL, None, .06, .6)
    cleft = noise(seed + 1, aniso=(2, 40)) * .5 + noise(seed + 2, aniso=(6, 90)) * .5
    base *= (1 + .05 * cleft)[..., None]
    pale = sstep(.5, 1.6, noise(seed + 3, 50))
    base = mix(base, base * 1.25 + .01, .3 * pale)
    # Slate hooks: a small galvanised hook below the centre of every slate's butt.
    px = px_of(rep)
    hook = np.zeros((S, S), np.float32)
    for r in range(10):
        off = 0 if r % 2 == 0 else sw / 2
        for c in range(8):
            x = (off + (c + .5) * sw) * px
            y = (r + 1) * sg * px - 3
            stamp(hook, x, y, 3, 6, lambda DX, DY: np.clip(1 - np.abs(DX) / 1.3, 0, 1) * (np.abs(DY) < 4.5))
    corner = np.zeros((S, S), np.float32)
    for _ in range(9):
        r, c = rng.integers(10), rng.integers(8)
        off = 0 if r % 2 == 0 else sw / 2
        left = rng.random() < .5
        x0 = (off + c * sw + (0 if left else sw)) * px
        y0 = (r + 1) * sg * px
        d = rng.uniform(.03, .07) * px
        sgn = 1 if left else -1
        corner = np.maximum(corner, draw_polys([[(x0, y0), (x0 + sgn * d, y0), (x0, y0 - d)]]))
    butt = sstep(.92, 1.0, yin)
    base = mix(base, lin((24, 24, 28)), .8 * butt)
    base = mix(base, lin((30, 30, 36)), .85 * corner)
    base = mix(base, lin((164, 168, 170)), .9 * hook)
    base = mix(base, lin((28, 28, 32)), (1 - face) ** .7)
    h = face * (.3 + .55 * yin + rng.normal(0, .02, L['n'])[L['id']] + .04 * cleft) * (1 - .9 * butt) \
        - .3 * corner + .3 * hook
    return dict(alb=base, h=h, rough=.66 + .08 * pale - .3 * hook, cav=np.clip(butt + corner + .5 * (1 - face), 0, 1),
                L=L, yin=yin, face=face, metal=.6 * hook)


@family('wv_roof_slate', 'Dark natural slate (Belgian town roofs): 250 mm slates, 200 mm gauge, half bond, '
        'galvanised hooks at each butt, a few chipped corners; 8 x 10 slates, V up the slope', 2.0, .008, .66,
        (62, 64, 74), 'slates', 'roofs', 9201, phys='cladding')
def slate(rng, seed):
    return slate_core(rng, seed)


@family('wv_roof_slate_moss', 'Abandoned slate: moss along the butts, white lichen, two missing slates showing the '
        'dark battens, leaves (same slates as wv_roof_slate)', 2.0, .008, .72, (66, 70, 70), 'slates', 'roofs',
        9201, phys='cladding')
def slate_moss(rng, seed):
    r = slate_core(rng, seed)
    L, yin = r['L'], r['yin']
    heavy = sstep(-.8, .6, noise(seed + 5, 120))
    moss = sstep(.7, .95, yin + .2 * noise(seed + 6, 4)) * heavy * sstep(.2, 1.0, noise(seed + 7, 9) + .5)
    moss = sstep(.3, .6, blur(moss, 1.2))
    crown = np.clip(blur(moss, 3) * 1.6 - .3, 0, 1)
    mc = mix(lin((44, 62, 30)), lin((134, 152, 62)), np.clip(crown + .2 * noise(seed + 8, 1.4), 0, 1))
    mc *= (1 + .5 * (lum(rel(raw('roof_moss'))) - 1))[..., None]
    lich = np.zeros((S, S), np.float32)
    nl = noise(seed + 9, 2.5)
    for _ in range(18):
        cx, cy = rng.uniform(0, S, 2)
        for _k in range(rng.integers(3, 8)):
            R = rng.uniform(2, 6)
            IY, IX, DY, DX = window(cx + rng.normal(0, 14), cy + rng.normal(0, 8), R * 1.5, R * 1.5)
            v = 1 - np.sqrt(DX * DX + DY * DY) / R + .5 * nl[IY, IX]
            lich[IY, IX] = np.maximum(lich[IY, IX], sstep(0, .25, v))
    lich *= (1 - moss)
    a = mix(r['alb'], lin((196, 198, 184)), .65 * lich)
    missing = np.isin(L['id'], [23, 57]).astype(np.float32)
    batten = (np.abs(((Y / S * 2.0) % .2) / .2 - .3) < .12).astype(np.float32)
    a = mix(a, mix(lin((26, 22, 20)), lin((96, 76, 56)), batten), missing)
    a = mix(a, mc, moss)
    lf, lid = leaves(rng, 14, (16, 30))
    lc = lin([(150, 92, 40), (120, 70, 36), (168, 120, 52), (110, 96, 48)])[lid % 4]
    a = mix(a, lc, lf)
    h = r['h'] * (1 - missing) + missing * (.05 + .2 * batten) + .1 * moss + .03 * lf
    r.update(alb=a, h=h, rough=r['rough'] + .2 * moss + .1 * lich, cav=np.clip(r['cav'] + .7 * missing, 0, 1),
             metal=r['metal'] * (1 - missing))
    return r


@family('wv_zinc_seam', 'Pre-weathered zinc: standing seams every 0.5 m along U (V up), matte blue-grey patina, '
        'white oxidation runs, slight oil-canning; flashing, dormer cheeks, box gutter linings, bay roofs', 2.0,
        .020, .55, (128, 136, 142), 'standing_seam', 'roofs', 9301, metal=.7, phys='sheet_metal')
def zinc(rng, seed):
    rep = 2.0
    u = X / S * rep
    du = np.minimum(u % .5, .5 - u % .5)
    seam = sstep(.008, .003, du)
    shoulder = sstep(.03, .008, du) * (1 - seam)
    z = raw('zinc', kuwa=2)
    base = lin((128, 136, 142)) * (1 + .4 * (rel(z) - 1))
    can = noise(seed + 1, aniso=(160, 40))
    base *= (1 + .04 * can)[..., None]
    runs = streaks(seed + 2, 1.2)
    base = mix(base, lin((196, 202, 204)), .45 * runs)
    pid = np.floor(u / .5).astype(int) % 4
    base *= (1 + np.random.default_rng(seed).normal(0, .04, 4)[pid])[..., None]
    base = mix(base, base * .8, .4 * shoulder)
    base = mix(base, base * 1.12, .5 * seam)
    h = .25 + .05 * can + .7 * seam + .1 * shoulder
    rough = .55 + .15 * runs
    metal = .7 - .3 * runs
    return dict(alb=base, h=h, rough=rough, cav=.3 * shoulder, metal=metal)


# ============================================================================================== STREET
@family('wv_iron_painted', 'Painted cast iron for lamp posts, railings, bollards and bench legs: very dark green '
        'paint chipped to rust at edges, faint runs', 1.0, .002, .5, (40, 50, 46), 'painted_metal', 'street', 9501,
        phys='metal_heavy')
def iron_painted(rng, seed):
    p = rel(raw('shutter_paint', kuwa=2))
    base = lin((36, 48, 42)) * (1 + .25 * (lum(p)[..., None] - 1))
    chip = sstep(1.55, 1.7, .75 * noise(seed + 1, 10) + .25 * noise(seed + 2, 3) + .4 * noise(seed + 3, 40))
    rust = lin((118, 64, 36)) * (1 + .4 * (rel(raw('rust')) - 1))
    base = mix(base, rust, chip)
    runs = streaks(seed + 4, .9) * .6
    base = mix(base, base * np.array([1.3, 1.05, .9]), .3 * runs)
    chalk = sstep(.0, 1.6, noise(seed + 5, 60))
    base = mix(base, base * 1.25 + .01, .3 * chalk)
    h = .6 - .3 * chip + .05 * noise(seed + 6, 1.5)
    return dict(alb=base, h=h, rough=.5 + .35 * chip + .1 * chalk, cav=.3 * chip)


@family('wv_concrete_cast', 'Cast concrete for planters, bollards, copings and steps: smooth light grey, bug holes, '
        'faint form lines, rain stains and moss at the foot', 2.0, .003, .82, (160, 158, 152), 'smooth', 'street',
        9531, phys='concrete')
def concrete_cast(rng, seed):
    c = rel(raw('concrete_paver'))
    base = lin((166, 164, 158)) * (1 + .4 * (c - 1))
    holes = np.zeros((S, S), np.float32)
    for _ in range(180):
        stamp(holes, rng.uniform(0, S), rng.uniform(0, S), 4, 4, disc_fn(rng.uniform(.8, 2.4)))
    vv = (Y / S * 2.0) % .5
    form = sstep(.003, 0, np.minimum(vv, .5 - vv)) * .6
    st = streaks(seed + 1, .9)
    base = mix(base, base * np.array([.74, .74, .72]), .5 * st)
    base = mix(base, base * .6, .7 * holes)
    base = mix(base, base * .92, form)
    h = .6 + .05 * noise(seed + 2, 2) - .4 * holes - .1 * form
    return dict(alb=base, h=h, rough=.82 + .04 * st, cav=holes)


# ============================================================================================== output
def build(name):
    spec = FAM[name]
    res = run(name)
    rep, depth = spec['repeat_m'], spec['height_range_m']
    match = spec['match']
    if match and match not in NORM:
        build(match)
    h = res['h'].astype(np.float32)
    if res.get('exact'):
        h0, h1 = 0.0, 1.0
    elif match:
        h0, h1 = NORM[match][1], NORM[match][2]
    else:
        h0, h1 = float(h.min()), float(h.max())
    h = np.clip((h - h0) / max(h1 - h0, 1e-8), 0, 1).astype(np.float32)
    save_h16(h, OUT / (name + '_height.png'))
    T.save(normal_physical(h, rep, depth), OUT / (name + '_normal.png'))
    alb = np.clip(res['alb'], .002, 1)
    if match:
        gain = NORM[match][0]
    else:
        wgt = res.get('alpha')
        lm = float((lum(alb) * wgt).sum() / max(wgt.sum(), 1)) if wgt is not None else float(lum(alb).mean())
        gain = float(lum(lin(spec['design_srgb']))) / lm
    alb = alb * gain
    NORM[name] = (gain, h0, h1)
    alb = T.to_srgb(np.clip(alb, 0, 1))
    if res.get('alpha') is not None:
        alb = np.concatenate([alb, np.clip(res['alpha'], 0, 1)[..., None]], 2)
    T.save(alb, OUT / (name + '.png'))
    cav_m = np.clip(blur(h, 4) - h, 0, None) * depth
    ao = np.clip(1 - .5 * np.clip(cav_m / .004, 0, 1) - .3 * res.get('cav', 0), .35, 1)
    metal = res.get('metal', np.full((S, S), spec['metalness'], np.float32))
    metal = np.broadcast_to(np.asarray(metal, np.float32), (S, S))
    orm = np.stack([ao, np.clip(res['rough'], .05, 1), np.clip(metal, 0, 1)], 2)
    T.save(orm, OUT / (name + '_orm.png'))
    wrap_preview(name)
    print('built', name, flush=True)


def wrap_preview(name):
    """2 x 2 wrap of albedo and of a grey-lit normal, plus height and ORM (the v3 wrap check)."""
    (PREVIEW / 'wraps').mkdir(parents=True, exist_ok=True)
    im = Image.open(OUT / (name + '.png'))
    if im.mode == 'RGBA':
        bg = Image.new('RGBA', im.size, (70, 68, 72, 255))
        im = Image.alpha_composite(bg, im)
    alb = im.convert('RGB').resize((384, 384), Image.Resampling.LANCZOS)
    nrm = np.asarray(Image.open(OUT / (name + '_normal.png')).convert('RGB'), np.float32) / 255 * 2 - 1
    light = np.array([-.35, .55, .76])
    shade = np.clip((nrm @ (light / np.linalg.norm(light))), 0, 1)
    a = np.asarray(im.convert('RGB'), np.float32) / 255
    lit = Image.fromarray((np.clip(a * (.35 + .8 * shade[..., None]), 0, 1) * 255).astype(np.uint8))
    lit = lit.resize((384, 384), Image.Resampling.LANCZOS)
    hh = np.asarray(Image.open(OUT / (name + '_height.png')), np.float32) / 65535
    hi = Image.fromarray((hh * 255).astype(np.uint8)).convert('RGB').resize((384, 384))
    om = Image.open(OUT / (name + '_orm.png')).convert('RGB').resize((384, 384))
    out = Image.new('RGB', (12 + 768 + 12 + 768 + 12, 30 + 768 + 12 + 384 + 12), (29, 33, 37))
    d = ImageDraw.Draw(out)
    d.text((12, 8), f'{name} | 2x2 albedo wrap | 2x2 albedo x normal (test light) | height | ORM', fill=(236, 227, 210))
    for r_ in range(2):
        for c_ in range(2):
            out.paste(alb, (12 + c_ * 384, 30 + r_ * 384))
            out.paste(lit, (12 + 768 + 12 + c_ * 384, 30 + r_ * 384))
    out.paste(hi, (12, 30 + 768 + 12))
    out.paste(om, (12 + 384, 30 + 768 + 12))
    out.save(PREVIEW / 'wraps' / f'{name}.jpg', quality=88)


def validate(names):
    rep = {}
    for n in names:
        a = np.asarray(Image.open(OUT / (n + '.png')).convert('RGB'), np.float32) / 255
        hraw = OUT / (n + '_height.png')
        assert hraw.read_bytes()[24] == 16, n + ' height must be PNG16'
        sizes = {s: Image.open(OUT / (n + s + '.png')).size for s in ('', '_normal', '_orm', '_height')}
        assert all(v == (S, S) for v in sizes.values()), (n, sizes)
        nn = np.asarray(Image.open(OUT / (n + '_normal.png')).convert('RGB'), np.float32) / 255 * 2 - 1
        hh = np.asarray(Image.open(hraw), np.float32) / 65535
        rep[n] = dict(mean_linear=[round(float(v), 4) for v in T.to_lin(a).mean((0, 1))],
                      albedo_seam_ratio=[round(float(v), 3) for v in T.seam_ratio(a)],
                      height_seam_ratio=[round(float(v), 3) for v in T.seam_ratio(hh)],
                      height_min=float(hh.min()), height_max=float(hh.max()), tiling=FAM[n]['tiling'],
                      normal_length_max_error=round(float(abs(np.linalg.norm(nn, axis=2) - 1).max()), 4))
        print(n, rep[n], flush=True)
    path = HERE / 'validation.json'
    old = json.loads(path.read_text()) if path.exists() else {}
    old.update(rep)
    path.write_text(json.dumps(old, indent=2) + '\n', encoding='utf-8')


def manifest_entry(name):
    spec = FAM[name]
    a = np.asarray(Image.open(OUT / (name + '.png')).convert('RGB'), np.float32) / 255
    mean = [round(float(v), 4) for v in T.to_lin(a).mean((0, 1))]
    d = spec['height_range_m']
    e = dict(use=spec['use'], repeat_m=spec['repeat_m'], tint_linear=[1, 1, 1],
             palette=[round(float(v), 4) for v in lin(spec['design_srgb'])], target_linear=mean,
             roughness=spec['roughness'], metalness=spec['metalness'], height_min_m=0, height_max_m=d,
             height_range_m=d, structure=spec['structure'], brush='painted_' + spec['group'],
             variant=name.split('_')[-1], group=spec['group'], phys=spec['phys'], tiling=spec['tiling'],
             maps={k: name + ext for k, ext in [('albedo', '.png'), ('normal', '_normal.png'), ('orm', '_orm.png'),
                                                ('height', '_height.png')]})
    if spec['match']:
        e['shares_structure_with'] = spec['match']
    if spec['alpha']:
        e['alpha'] = True
        e['atlas_cells_m'] = {k: [round(v, 3) for v in c] for k, c in MARK_CELLS.items()}
    return e


def write_manifest():
    built = [n for n in FAM if all((OUT / (n + s)).exists() for s in ('.png', '_normal.png', '_orm.png', '_height.png'))]
    path = OUT / 'manifest.json'
    doc = json.loads(path.read_text(encoding='utf-8')) if path.exists() else {}
    doc.update({
        'version': 2,
        'axes': 'Blender design x=east y=north z=up; glTF=(x,z,-y); kit front faces -Y',
        'normal_convention': 'OpenGL: red +U, green +V (toward top of PNG)',
        'colour_spaces': {'albedo': 'sRGB', 'normal': 'linear', 'orm': 'linear', 'height': 'linear16'},
        'uv': 'metre UVs divided by repeat_m; walls: U along the facade, V up; roofs: V up the slope; ground: '
              'U/V on the plan; see README for each structure',
        'source': 'assets/maps/wervik/kit/_src/build_materials.py (Krea2 raws in _src/raw, KREA_PROVENANCE.json)',
    })
    mats = doc.get('materials', {})
    for n in built:
        mats[n] = manifest_entry(n)
    doc['materials'] = {k: mats[k] for k in FAM if k in mats}
    path.write_text(json.dumps(doc, indent=2) + '\n', encoding='utf-8')
    pp = W.RAW / 'KREA_PROVENANCE.json'
    prov = json.loads(pp.read_text(encoding='utf-8')) if pp.exists() else {}
    uses = {}
    import inspect
    for n in FAM:
        src = inspect.getsource(FAM[n]['fn'])
        if FAM[n]['match']:
            src += inspect.getsource(FAM[FAM[n]['match']]['fn'])
        for helper in ('brick_wall', 'asphalt_core', 'setts_finish', 'pavers_finish', 'market_finish', 'joint_fill',
                       'painted_brick', 'render_core', 'pantile_core', 'slate_core', 'damp_overlay', 'painted_wood'):
            if helper + '(' in src:
                src += inspect.getsource(globals()[helper])
        uses[n] = sorted(r for r in prov if f"'{r}'" in src)
    (OUT / 'PROVENANCE.json').write_text(json.dumps(dict(
        method='Krea2 Turbo text-to-image raws (no LoRA) give painted colour; every joint, unit, crack and the '
               'height channel is procedural (build_materials.py). No photographs, no downloads, no brands.',
        families={n: dict(raws=uses[n], seed=FAM[n]['seed']) for n in FAM},
        raws=prov), indent=2) + '\n', encoding='utf-8')
    print('manifest:', len(doc['materials']), 'families', flush=True)


def readme_table():
    """Rewrite the families table in ../README.md between its markers."""
    path = HERE.parent / 'README.md'
    if not path.exists() or not (OUT / 'manifest.json').exists():
        return
    man = json.loads((OUT / 'manifest.json').read_text(encoding='utf-8'))['materials']
    rows = ['| Family | Group | Use | Repeat m | Relief mm | phys |', '|---|---|---|---:|---:|---|']
    for n, e in man.items():
        rows.append(f"| `{n}` | {e['group']}{' (V strip)' if e.get('tiling') == 'u_only' else ''} | {e['use']} | "
                    f"{e['repeat_m']:g} | {e['height_range_m'] * 1000:g} | {e['phys']} |")
    text = path.read_text(encoding='utf-8')
    a, b = '<!-- families:begin (written by _src/build_materials.py) -->', '<!-- families:end -->'
    nl = chr(10)
    text = text[:text.index(a) + len(a)] + nl + nl.join(rows) + nl + text[text.index(b):]
    with open(path, 'w', encoding='utf-8', newline=nl) as f:
        f.write(text)


def main():
    names = [a for a in sys.argv[1:] if a in FAM] or list(FAM)
    if '--sheet' in sys.argv:
        import render_sheets
        render_sheets.main([n for n in FAM if (OUT / (n + '_height.png')).exists()])
        return
    if '--manifest-only' not in sys.argv:
        OUT.mkdir(parents=True, exist_ok=True)
        for n in names:
            build(n)
        validate(names)
    write_manifest()
    if os.environ.get('WV_OUT_DIR') is None:
        readme_table()


if __name__ == '__main__':
    main()
