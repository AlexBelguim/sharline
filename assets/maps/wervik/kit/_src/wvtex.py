"""Shared machinery for the Wervik material families.

Most of this is the Showhome v3 family machinery (assets/maps/showhome/textures/v2/_src/build_v3_families.py on the
v3 core branch), kept identical so the town's materials read exactly like Showhome's: the same Krea2 raw handling
(flatten the light fall-off, make it periodic with a variance-preserving cross-fade, paint out photo grain with a soft
Kuwahara filter), the same periodic noise, stamps, leaves and polylines, and the same output conventions
(1024 px, sRGB albedo, OpenGL normal from height at physical scale, ORM = AO / roughness / metalness, PNG16 height
with white = high). Added here: generic cell layouts (bricks, setts, slabs, herringbone, fans) with per-cell ids,
in-cell coordinates and a rounded-arris face mask, and per-cell sampling of a raw patch.

Arrays are float32, shape (S, S) or (S, S, C). PNG +X = +U. PNG +Y = DOWN = -V (V runs up a wall / up a roof slope).
"""
from pathlib import Path
import sys

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as ndi

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
sys.path.insert(0, str(ROOT / 'assets/maps/showhome/textures/_src'))
import texlib as T  # noqa: E402  (shared with the Showhome library: colour space, xfade, periodic noise)

S = 1024
Y, X = np.mgrid[0:S, 0:S].astype(np.float32)
import os
RAW = Path(os.environ.get('WV_RAW_DIR', HERE / 'raw'))


# ---------------------------------------------------------------------------------------------- basics
def lin(c):
    return T.to_lin(np.asarray(c, np.float32) / 255)


def lum(a):
    return a[..., 0] * .2126 + a[..., 1] * .7152 + a[..., 2] * .0722


def noise(seed, sigma=60, aniso=None):
    return T.periodic_noise(S, S, sigma, seed, aniso=aniso)


def blur(x, sigma):
    return T.fft_blur(x, sigma)


def sstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, m):
    m = np.asarray(m, np.float32)
    return a * (1 - m[..., None]) + np.asarray(b, np.float32) * m[..., None]


def norm01(x):
    return (x - x.min()) / max(float(x.max() - x.min()), 1e-8)


def unit(x):
    return (x - x.mean()) / max(float(x.std()), 1e-6)


def rel(a):
    """Relative colour variation around 1 (per channel) of a linear image."""
    return a / a.mean(axis=(0, 1), keepdims=True)


def kuwahara(img, r=3):
    """Smooth generalized Kuwahara (periodic): paints out photo grain, keeps broad strokes and their edges."""
    k = 2 * r + 1
    lu = T.luminance(img)
    m = np.stack([ndi.uniform_filter(img[..., i], k, mode='wrap') for i in range(3)], 2)
    ml = ndi.uniform_filter(lu, k, mode='wrap')
    v = ndi.uniform_filter(lu * lu, k, mode='wrap') - ml * ml
    acc = np.zeros_like(img)
    wsum = np.zeros(lu.shape, np.float32)
    for dy in (-r, r):
        for dx in (-r, r):
            w = 1.0 / (1e-5 + np.roll(v, (dy, dx), (0, 1))) ** 2
            acc += np.roll(m, (dy, dx), (0, 1)) * w[..., None]
            wsum += w
    return acc / wsum[..., None]


# ---------------------------------------------------------------------------------------------- Krea2 raws
RAWC = {}
WOOD_RAWS = {'paint_green', 'paint_oxblood', 'paint_cream', 'boards_weathered'}
# Crop boxes (x0, y0, x1, y1): skip the dark framing edges Krea paints round a single brick or stone face.
RAW_BOX = {'brick_red': (40, 40, 985, 985), 'brick_yellow': (40, 30, 1000, 980), 'clay_paver': (40, 30, 990, 990),
           'market_stone': (30, 30, 990, 990), 'sett_stone': (50, 40, 960, 600), 'plinth_stone': (40, 60, 980, 520),
           'pantile_clay': (30, 30, 994, 994)}


def raw(name, kuwa=3):
    """Krea2 raw -> linear RGB, periodic (wood: along the grain only). Light fall-off flattened, photo grain
    painted out with a soft Kuwahara filter (exactly the v3 family treatment)."""
    if (name, kuwa) in RAWC:
        return RAWC[(name, kuwa)]
    im = Image.open(RAW / f'{name}.png').convert('RGB')
    if name in RAW_BOX:
        im = im.crop(RAW_BOX[name])
    a = np.asarray(im.resize((S, S), Image.Resampling.LANCZOS), np.float32) / 255
    a = np.clip(T.flatten(a, 170, .75), 0, 1)
    a = T.xfade(a, .24, axes=(0,) if name in WOOD_RAWS else (1, 0))
    if kuwa:
        a = kuwahara(np.clip(a, 0, 1), kuwa)
    a = T.to_lin(np.clip(a, 0, 1))
    RAWC[(name, kuwa)] = a
    return a


def plank_intervals(name, margin=11, min_width=48):
    """Usable column ranges inside the Krea raw's own painted planks (the v3 method): seams are found as dark column
    minima, then traced as the darkest top-to-bottom path so wavy seams are avoided along their whole length."""
    lsr = T.luminance(T.to_srgb(raw(name, kuwa=0)))
    p = lsr.mean(0)
    hp = p - ndi.gaussian_filter1d(p, 18, mode='nearest')
    thr = -2.0 * hp.std()
    cols = [x for x in range(8, S - 8) if hp[x] < thr and hp[x] == hp[max(0, x - 8):x + 9].min()]
    cost = blur(lsr, 2.0)
    bounds = [np.zeros(S)]
    for c in cols:
        lo, hi = max(c - 40, 0), min(c + 41, S)
        bounds.append(T._min_path(cost[:, lo:hi]).astype(np.float32) + lo)
    bounds.append(np.full(S, S - 1.0))
    out = []
    for left, right in zip(bounds[:-1], bounds[1:]):
        a, b = float(left.max()) + margin, float(right.min()) - margin
        if b - a >= min_width:
            out.append((a, b))
    return out or [(8.0, S - 9.0)]


# ---------------------------------------------------------------------------------------------- stamps, lines
def window(cx, cy, rx, ry):
    xs = np.arange(int(np.floor(cx - rx)), int(np.ceil(cx + rx)) + 1)
    ys = np.arange(int(np.floor(cy - ry)), int(np.ceil(cy + ry)) + 1)
    DX, DY = np.meshgrid(xs - cx, ys - cy)
    IX, IY = np.meshgrid(xs % S, ys % S)
    return IY, IX, DY.astype(np.float32), DX.astype(np.float32)


def stamp(field, cx, cy, rx, ry, fn, op=np.maximum):
    IY, IX, DY, DX = window(cx, cy, rx, ry)
    field[IY, IX] = op(field[IY, IX], fn(DX, DY))


def disc_fn(r, soft=.8):
    def fn(DX, DY):
        return np.clip((r - np.sqrt(DX * DX + DY * DY)) / soft + .5, 0, 1).astype(np.float32)
    return fn


def leaf_fn(L, W, ang, soft=1.0):
    c, s = np.cos(ang), np.sin(ang)

    def fn(DX, DY):
        a = DX * c + DY * s
        b = -DX * s + DY * c
        q = np.clip(a / L + .5, 0, 1)
        hw = W * np.clip(np.sin(np.pi * q), 0, 1) ** .8 * (1 - .3 * q)
        body = np.clip((hw - np.abs(b)) / soft + .5, 0, 1) * (np.abs(a) < L / 2)
        stem = np.clip((.9 - np.abs(b)) / soft, 0, 1) * ((a < -L / 2) & (a > -L * .72))
        return np.maximum(body, .8 * stem).astype(np.float32)
    return fn


def rust_fn(length, width, down_axis=0):
    """Soft rust / tannin run below a fixing (PNG +Y = down a wall; down_axis=1 for +X)."""
    def fn(DX, DY):
        a, b = (DY, DX) if down_axis == 0 else (DX, DY)
        t = np.clip(a / length, 0, 1)
        w = width * (1 - .7 * t) + .5
        return (np.clip(1 - np.abs(b) / w, 0, 1) * np.exp(-3 * t) * (a > -1)).astype(np.float32)
    return fn


def fixings(points, r, rust=None, rust_len=(20, 60), rust_w=1.6, rng=None, down_axis=0):
    head = np.zeros((S, S), np.float32)
    run = np.zeros((S, S), np.float32)
    for x, y in points:
        stamp(head, x, y, r + 2, r + 2, disc_fn(r))
        if rust and rng.random() < rust:
            ln = rng.uniform(*rust_len)
            rx, ry = (rust_w + 3, ln + 2) if down_axis == 0 else (ln + 2, rust_w + 3)
            stamp(run, x, y, rx, ry, rust_fn(ln, rust_w * rng.uniform(.7, 1.3), down_axis))
    return head, np.clip(blur(run, .8), 0, 1)


def draw_lines(polys, widths, ss=4):
    """Antialiased periodic polylines (drawn with wrap copies)."""
    canvas = Image.new('L', (S * ss, S * ss), 0)
    d = ImageDraw.Draw(canvas)
    for pts, w in zip(polys, widths):
        for ox in (-S, 0, S):
            for oy in (-S, 0, S):
                d.line([((x + ox) * ss, (y + oy) * ss) for x, y in pts], fill=255,
                       width=max(1, int(round(w * ss))), joint='curve')
    return np.asarray(canvas.resize((S, S), Image.Resampling.BOX), np.float32) / 255


def draw_polys(polys, ss=4, wrap=True):
    canvas = Image.new('L', (S * ss, S * ss), 0)
    d = ImageDraw.Draw(canvas)
    offs = (-S, 0, S) if wrap else (0,)
    for pts in polys:
        for ox in offs:
            for oy in offs:
                d.polygon([((x + ox) * ss, (y + oy) * ss) for x, y in pts], fill=255)
    return np.asarray(canvas.resize((S, S), Image.Resampling.BOX), np.float32) / 255


def walk(rng, x, y, ang, length, step=5.0, jitter=.45, pull=.5):
    pts = [(x, y)]
    a = ang
    for _ in range(int(length / step)):
        a = ang + (1 - pull) * (a - ang) + rng.normal(0, jitter)
        x += step * np.cos(a)
        y += step * np.sin(a)
        pts.append((x, y))
    return pts


def leaves(rng, count, size, field=None):
    f = np.zeros((S, S), np.float32) if field is None else field
    ids = np.zeros((S, S), np.int32)
    for i in range(count):
        ln = rng.uniform(*size)
        x, y = rng.uniform(0, S, 2)
        g = np.zeros((S, S), np.float32)
        stamp(g, x, y, ln * .8, ln * .8, leaf_fn(ln, ln * rng.uniform(.26, .4), rng.uniform(0, 2 * np.pi)))
        ids[g > f] = i + 1
        f = np.maximum(f, g)
    return f, ids


def rosette(mask, shade, idf, k, cx, cy, nleaf, size, rng):
    """A flat weed rosette: overlapping pointed leaves from one centre. shade 0 = leaf base .. 1 = tip."""
    R = size * 22 + 4
    IY, IX, DY, DX = window(cx, cy, R, R)
    m, sh, iw = mask[IY, IX], shade[IY, IX], idf[IY, IX]
    for j in rng.permutation(nleaf):
        ang = 2 * np.pi * j / nleaf + rng.normal(0, .3)
        ln = rng.uniform(9, 20) * size
        wd = ln * rng.uniform(.2, .34)
        c, s = np.cos(ang), np.sin(ang)
        ox, oy = DX - c * ln * .5, DY - s * ln * .5
        a = ox * c + oy * s
        b = -ox * s + oy * c
        q = np.clip(a / ln + .5, 0, 1)
        hw = wd * np.clip(np.sin(np.pi * q), 0, 1) ** .8 * (1 - .3 * q)
        body = np.clip(hw - np.abs(b) + .5, 0, 1) * (np.abs(a) < ln / 2)
        rib = np.clip(1 - np.abs(b) / .7, 0, 1) * (q < .85)
        on = body > .5
        sh[on] = (.25 + .75 * q - .35 * rib)[on]
        iw[on] = k
        m = np.maximum(m, body)
    mask[IY, IX], shade[IY, IX], idf[IY, IX] = m, sh, iw


def grass_tuft(rng, cx, cy, size):
    pts = []
    for _ in range(rng.integers(6, 12)):
        ang = -np.pi / 2 + rng.normal(0, .9)
        ln = rng.uniform(10, 26) * size
        bend = rng.normal(0, .25)
        pts.append([(cx, cy), (cx + np.cos(ang) * ln * .5, cy + np.sin(ang) * ln * .5),
                    (cx + np.cos(ang + bend) * ln, cy + np.sin(ang + bend) * ln)])
    return pts


def worley(cell, seed):
    """Periodic jittered-grid nearest point: (F1 distance px, cell id, F2-F1)."""
    n = S // cell
    rng = np.random.default_rng(seed)
    jit = rng.random((n, n, 2)) * cell
    gx = (X // cell).astype(int)
    gy = (Y // cell).astype(int)
    best = np.full((S, S), 1e9, np.float32)
    second = np.full((S, S), 1e9, np.float32)
    bid = np.zeros((S, S), int)
    for oy in (-1, 0, 1):
        for ox in (-1, 0, 1):
            cx = (gx + ox) % n
            cy = (gy + oy) % n
            px = (gx + ox) * cell + jit[cy, cx, 0]
            py = (gy + oy) * cell + jit[cy, cx, 1]
            d = np.sqrt((X - px) ** 2 + (Y - py) ** 2)
            closer = d < best
            second = np.where(closer, best, np.minimum(second, d))
            bid = np.where(closer, cy * n + cx, bid)
            best = np.where(closer, d, best)
    return best, bid, second - best


def board_colours(rng, nb, choices, weights=None, jitter=.06):
    cols = lin(choices)
    pick = rng.choice(len(choices), nb, p=weights)
    return cols[pick] * rng.uniform(1 - jitter, 1 + jitter, (nb, 1)), pick


# ---------------------------------------------------------------------------------------------- cell layouts
def face_from_inner(inner, arris):
    """Rounded arris: 0 in the joint, quarter-round up to 1 over `arris` metres inside the unit's edge."""
    f = np.clip(inner / arris, 0, 1)
    return np.sqrt(np.clip(1 - (1 - f) ** 2, 0, 1)).astype(np.float32)


def rows_layout(rep, row_h, lengths_per_row, joint, offsets=None):
    """Units in rows across U (rows stacked along PNG Y). lengths_per_row[r] = list of unit lengths (m) summing to
    rep; offsets[r] = start offset (m). Returns id, row, a (m along U inside the unit), b (m along V inside the row,
    from the row's top in PNG), L (unit length), inner (m from the nearest unit edge, joint excluded)."""
    u = X / S * rep
    v = Y / S * rep
    nrow = len(lengths_per_row)
    row = (np.floor(v / row_h).astype(int)) % nrow
    b = v - np.floor(v / row_h) * row_h
    uid = np.zeros((S, S), int)
    a = np.zeros((S, S), np.float32)
    L = np.zeros((S, S), np.float32)
    base = 0
    for r in range(nrow):
        m = row == r
        lens = np.asarray(lengths_per_row[r], np.float64)
        edges = np.concatenate([[0], np.cumsum(lens)])
        off = 0 if offsets is None else offsets[r]
        uu = (u[m] - off) % rep
        k = np.clip(np.searchsorted(edges, uu, side='right') - 1, 0, len(lens) - 1)
        a[m] = uu - edges[k]
        L[m] = lens[k]
        uid[m] = base + k
        base += len(lens)
    inner = np.minimum(np.minimum(a - joint / 2, L - joint / 2 - a), np.minimum(b - joint / 2, row_h - joint / 2 - b))
    return dict(id=uid, row=row, a=a, b=b, L=L, H=np.full((S, S), row_h, np.float32), inner=inner, n=base,
                rep=rep, row_h=row_h)


def brick_bond(rep, bond, stretcher=.225, header=.1125, course=.075, joint=.010):
    """Brick bonds on the Wervik module (215 x 102.5 x 65 mm bricks, 10 mm joints; the extension's ext_brick size).
    bond: 'flemish' (stretcher, header alternating in every course; headers centred on the stretchers below) or
    'stretcher' (half-bond). Adds 'header' (bool per unit)."""
    nrow = int(round(rep / course))
    rows, offs, hdr = [], [], []
    for r in range(nrow):
        if bond == 'flemish':
            n = int(round(rep / (stretcher + header)))
            rows.append([stretcher, header] * n)
            hdr += [False, True] * n
            offs.append(0.0 if r % 2 == 0 else stretcher / 2 - header / 2)
        else:
            n = int(round(rep / stretcher))
            rows.append([stretcher] * n)
            hdr += [False] * n
            offs.append(0.0 if r % 2 == 0 else stretcher / 2)
    L = rows_layout(rep, course, rows, joint, offs)
    L['header'] = np.asarray(hdr)
    return L


def sample_cells(src, L, rng, scale=1.0, n=None):
    """Every unit samples its own random window of the periodic raw (in-unit metres -> raw pixels)."""
    n = n or L['n']
    ox, oy = rng.uniform(0, S, n), rng.uniform(0, S, n)
    flip = rng.random(n) < .5
    px = S / L['rep'] * scale
    a = np.where(flip[L['id']], L['L'] - L['a'], L['a'])
    sx = (ox[L['id']] + a * px) % S
    sy = (oy[L['id']] + L['b'] * px) % S
    chans = [src[..., c] for c in range(src.shape[2])] if src.ndim == 3 else [src]
    out = [ndi.map_coordinates(c, [sy, sx], order=1, mode='grid-wrap') for c in chans]
    return np.stack(out, 2) if src.ndim == 3 else out[0]


def cell_noise(L, rng, n=None):
    """Per-unit random value (normal 0..1) broadcast over the unit."""
    n = n or L['n']
    return rng.normal(0, 1, n)[L['id']].astype(np.float32)


def edge_band(inner, face, width):
    """1 on the worn arris band of a unit (symmetric on all edges: never a directional highlight)."""
    return sstep(width, 0, np.maximum(inner, 0)) * (face > .5)


def chips(L, rng, count, size=(.012, .03)):
    """Chipped arrises: little notches pushed into units at random edge points. Returns a mask (1 = chipped)."""
    m = np.zeros((S, S), np.float32)
    px = S / L['rep']
    for _ in range(count):
        x, y = rng.uniform(0, S, 2)
        r = rng.uniform(*size) * px
        stamp(m, x, y, r + 2, r + 2, disc_fn(r, 1.2))
    edge = sstep(.02, 0, np.maximum(L['inner'], 0))
    return m * edge


def save_h16(h, path):
    Image.fromarray(np.round(np.clip(h, 0, 1) * 65535).astype(np.uint16), mode='I;16').save(path)


def normal_physical(h, rep, depth):
    """Exactly build_v2.normal_physical: PNG Y grows down, OpenGL +V grows up."""
    hm = h * depth
    dx = (np.roll(hm, -1, 1) - np.roll(hm, 1, 1)) / (2 * rep / S)
    dy = (np.roll(hm, -1, 0) - np.roll(hm, 1, 0)) / (2 * rep / S)
    n = np.stack([-dx, dy, np.ones_like(h)], axis=2)
    n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-8)
    return n * .5 + .5
