"""Showhome v3 material families: abandoned, characterful, still stylized and painted.

Run AFTER build_v2.py (that script rewrites manifest.json and README.md from its own list):

  python assets/maps/showhome/textures/v2/_src/build_v3_families.py --gen-raws [--gpu-flag PATH]
      Krea2 Turbo painted colour sources into _src/raw_v3/ (only the missing ones; ComfyUI on 8188, never 8199).
      --gpu-flag: shared busy-flag file; waits while it exists, holds it for one short batch, then deletes it.
  python assets/maps/showhome/textures/v2/_src/build_v3_families.py [family ...]
      Builds the four maps per family, merges the entries into BOTH manifests
      (assets/... and game/assets/..., kept identical), refreshes the README section, wraps and validates.
  python assets/maps/showhome/textures/v2/_src/build_v3_families.py --manifest-only
      Only re-merges the manifests and README after a build_v2.py run.
  python assets/maps/showhome/textures/v2/_src/build_v3_families.py --sheet
      Renders _preview/v3_families_sheet.png in headless Blender 5.2 (Cycles CPU, sun az 188 el 54).

Exact structure (board gaps, butt joints, nails, shingles, beads, slab joints, tiles, checks) is procedural and
pixel periodic. Krea2 provides only the painted colour and broad paint character: each board samples its own
strip of a wood raw, the raw is made periodic with a variance-preserving cross-fade (no mirror quilt stamp).
Height = structure + painted detail; normals from height at physical scale; ORM AO from cavities.
"""
from pathlib import Path
import json
import os
import sys
import time

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as ndi

HERE = Path(__file__).resolve().parent
OUT = HERE.parent
V1 = OUT.parent
ROOT = HERE.parents[5]
RAW = HERE / 'raw_v3'
PREVIEW = OUT / '_preview'
GAME_MANIFEST = ROOT / 'game/assets/maps/showhome/textures/v2/manifest.json'
sys.path.insert(0, str(V1 / '_src'))
sys.path.insert(0, str(HERE))
import texlib as T  # noqa: E402

S = 1024
Y, X = np.mgrid[0:S, 0:S].astype(np.float32)

# ---------------------------------------------------------------------------------------------- Krea2 raws
STYLE = ('hand-painted stylized game texture in the style of Overwatch and Valorant, broad confident painterly '
         'brush strokes, clean simple shapes, soft hand-painted colour variation, flat even lighting, no shadows, '
         'top-down orthographic view filling the whole frame, no borders, no objects, no text')
WOOD = 'one continuous wide wooden surface with no gaps and no planks edges, '
RAWS = {
    'decking': (330101, 'Uniform close-up of weathered garden decking timber, ' + WOOD +
                'sun-bleached silver grey wood with warm grey brown undertones, long straight wood grain lines '
                'running vertically from top to bottom, soft darker damp blotches, a few faint brown leaf shaped '
                'stains, ' + STYLE),
    'fence': (330111, 'Uniform close-up of rough sawn fence timber with a faded honey orange wood stain, ' + WOOD +
              'uneven sun-faded streaks of pale tan and deeper amber, long straight wood grain running vertically '
              'from top to bottom, faint rough saw marks across the grain, ' + STYLE),
    'cedar': (330121, 'Uniform close-up of western red cedar wood, ' + WOOD + 'rich warm colour ranging from orange '
              'tan to deep red brown with streaks of silvery grey weathering, fine straight wood grain running '
              'vertically from top to bottom, a few small dark knots, ' + STYLE),
    'shiplap': (330131, 'Uniform close-up of old painted timber, ' + WOOD + 'muted sage green grey paint worn and '
                'flaking in places to reveal weathered grey brown bare wood, wood grain running vertically from top '
                'to bottom, ' + STYLE),
    'sleeper': (330141, 'Uniform close-up of an old dark brown railway sleeper, rough sawn heavy timber, ' + WOOD +
                'deep drying cracks and checks running vertically along the grain, rough fibrous wood grain running '
                'vertically from top to bottom, darker tarry stains, ' + STYLE),
    'whitepaint': (330151, 'Uniform close-up of old white painted timber, ' + WOOD + 'chalky off-white paint '
                   'cracked along the grain and flaking off in small patches revealing grey weathered wood, wood '
                   'grain running vertically from top to bottom, ' + STYLE),
    'oak': (330161, 'Uniform close-up of a worn oak floorboard surface, ' + WOOD + 'warm honey brown oak with '
            'flowing wood grain running vertically from top to bottom, worn dull varnish, faint light scratches, a '
            'light film of dust, ' + STYLE),
    'asphalt': (330201, 'Uniform close-up of old road asphalt, faded blue violet grey, visible stylized aggregate '
                'chips in light grey and dark charcoal, subtle darker oil stain blotches, slightly polished worn '
                'smooth areas, ' + STYLE),
    'moss': (330211, 'Uniform close-up of a dense mat of soft green moss with tiny clover and small weed leaves, '
             'fresh green and olive tones with a few yellow green highlights, ' + STYLE),
    'concrete': (330221, 'Uniform close-up of a weathered cream concrete wall, soft dusty patches, faint grey '
                 'vertical rain streaks running down, patches of a slight green algae tint, faint hairline stains, '
                 + STYLE),
    'plaster': (330231, 'Uniform close-up of an old interior wall painted in off-white emulsion, faint yellow brown '
                'water stains with soft tide marks, light grey scuffs, very slight small mould spots, ' + STYLE),
    'glaze': (330241, 'Uniform close-up of one large smooth off-white glazed ceramic surface with soft grey grime '
              'smudges and a faint dirty wash, one continuous surface with no lines, ' + STYLE),
}
SECOND_SEED = set()  # names listed here also get a '_b' alternate seed (pick one through RAW_PICK)


def raw_jobs():
    jobs = []
    for name, (seed, prompt) in RAWS.items():
        jobs.append((name, seed, prompt))
        if name in SECOND_SEED:
            jobs.append((name + '_b', seed + 7, prompt))
    return jobs


def gen_raws(flag=None, only=None, batch=6):
    sys.path.insert(0, str(ROOT / 'tools'))
    import comfy_gen
    RAW.mkdir(parents=True, exist_ok=True)
    todo = [j for j in raw_jobs() if not (RAW / f'{j[0]}.png').exists() and (not only or j[0] in only)]
    prov_path = RAW / 'KREA_PROVENANCE_V3.json'
    prov = json.loads(prov_path.read_text()) if prov_path.exists() else {}
    while todo:
        chunk, todo = todo[:batch], todo[batch:]
        if flag:
            flag = Path(flag)
            while flag.exists():
                print('gpu busy, waiting', flush=True)
                time.sleep(10)
            flag.write_text(f'v3-materials raws {os.getpid()} {time.ctime()}')
        try:
            for name, seed, prompt in chunk:
                # Plain text-to-image, no LoRA. The build makes it periodic (no mirror quilt stamp).
                comfy_gen.generate(prompt, str(RAW / f'{name}.png'), 1024, 1024, seed, 8, tileable=False)
                prov[name] = dict(seed=seed, prompt=prompt, model='krea2_turbo_fp8_scaled.safetensors',
                                  steps=8, cfg=1.0, loras=[], workflow='tools/comfy_gen.py text-to-image',
                                  output=f'raw_v3/{name}.png')
        finally:
            if flag and Path(flag).exists():
                Path(flag).unlink()
        prov_path.write_text(json.dumps(prov, indent=2), encoding='utf-8')


# ---------------------------------------------------------------------------------------------- shared helpers
import build_v2 as B  # noqa: E402  exact v2 helpers: normal_physical, grid (slab joints)

# Optional raw override, e.g. {'cedar': 'cedar_b'} after generating an alternate seed. Default: first seed.
RAW_PICK = {}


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


RAWC = {}
# Wood raws: grain runs along PNG Y. They are only made periodic along the grain, because boards sample strips
# from INSIDE one Krea plank (between its painted seams), never across a seam or the raw's side edges.
WOOD_RAWS = {'decking', 'fence', 'cedar', 'shiplap', 'sleeper', 'whitepaint', 'oak'}
SEAMED = {'decking', 'shiplap', 'sleeper', 'whitepaint', 'oak'}
# Crop boxes (x0, y0, x1, y1): skip painted plank ends, frame edges and the glaze raw's lit rim.
RAW_BOX = {'sleeper': (0, 70, 1024, 1010), 'whitepaint': (0, 50, 1024, 1010), 'oak': (0, 0, 1024, 860),
           'concrete': (0, 120, 1024, 820), 'plaster': (28, 24, 1000, 996), 'glaze': (90, 130, 960, 960)}


def raw(name, kuwa=3):
    """Krea2 raw -> linear RGB, periodic (wood: along the grain only). Light fall-off flattened, photo grain
    painted out with a soft Kuwahara filter."""
    if (name, kuwa) in RAWC:
        return RAWC[(name, kuwa)]
    im = Image.open(RAW / f'{RAW_PICK.get(name, name)}.png').convert('RGB')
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
    """Usable column ranges inside the Krea raw's own painted planks. Seams are found as dark column minima,
    then traced as the darkest top-to-bottom path so wavy seams are avoided along their whole length."""
    if name not in SEAMED:
        return [(8.0, S - 9.0)]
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
    return out


def rel(a):
    """Relative colour variation around 1 (per channel) of a linear image."""
    return a / a.mean(axis=(0, 1), keepdims=True)


def window(cx, cy, rx, ry):
    xs = np.arange(int(np.floor(cx - rx)), int(np.ceil(cx + rx)) + 1)
    ys = np.arange(int(np.floor(cy - ry)), int(np.ceil(cy + ry)) + 1)
    DX, DY = np.meshgrid(xs - cx, ys - cy)
    IX, IY = np.meshgrid(xs % S, ys % S)
    return IY, IX, DY.astype(np.float32), DX.astype(np.float32)


def stamp(field, cx, cy, rx, ry, fn, op=np.maximum):
    IY, IX, DY, DX = window(cx, cy, rx, ry)
    field[IY, IX] = op(field[IY, IX], fn(DX, DY))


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


def check_fn(L, Wd, wave=1.0, ph=0.0, horizontal=False):
    """Lens-shaped drying check (crack) along the grain: 1 inside, antialiased."""
    def fn(DX, DY):
        if horizontal:
            DX, DY = DY, DX
        q = DY / (L / 2)
        hw = Wd / 2 * np.clip(1 - q * q, 0, 1) ** .65
        xc = wave * np.sin(np.pi * q * 1.4 + ph)
        return (np.clip((hw - np.abs(DX - xc)) / .8 + .5, 0, 1) * (np.abs(q) < 1)).astype(np.float32)
    return fn


def disc_fn(r, soft=.8):
    def fn(DX, DY):
        return np.clip((r - np.sqrt(DX * DX + DY * DY)) / soft + .5, 0, 1).astype(np.float32)
    return fn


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


def draw_polys(polys, ss=4):
    canvas = Image.new('L', (S * ss, S * ss), 0)
    d = ImageDraw.Draw(canvas)
    for pts in polys:
        for ox in (-S, 0, S):
            for oy in (-S, 0, S):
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


# ------------------------------------------------------------------------------------- board (plank) machinery
def board_layout(rep, n, gap, edge, joint_k=None, joint_pos=None, joint_gap=.003):
    """n boards across U per repeat, running along V. Optional butt joints: joint_k[c] per repeat in column c.
    Returns col, seg, bid, s (0..1 across the board pitch), du/dv (m to the long edge / butt joint), face (0 in
    the gap, rounded arris, 1 on the face), w (pitch m)."""
    w = rep / n
    u = X / S * rep
    v = Y / S * rep
    col = (np.floor(u / w).astype(int)) % n
    uu = u - np.floor(u / w) * w
    s = uu / w
    du = np.minimum(uu, w - uu)
    seg = np.zeros((S, S), int)
    dv = np.full((S, S), 9.0, np.float32)
    if joint_k is not None:
        for c in range(n):
            k = joint_k[c]
            if not k:
                continue
            L = rep / k
            m = col == c
            vv = (v[m] - joint_pos[c]) % rep
            seg[m] = np.floor(vv / L).astype(int)
            r = vv % L
            dv[m] = np.minimum(r, L - r)
    f1 = np.clip((du - gap / 2) / edge, 0, 1)
    f2 = np.clip((dv - joint_gap / 2) / (edge * .8), 0, 1)
    f = np.minimum(f1, f2)
    face = np.sqrt(np.clip(1 - (1 - f) ** 2, 0, 1))
    bid = col * 8 + seg
    return dict(col=col, seg=seg, bid=bid, s=s, du=du, dv=dv, face=face, w=w, n=n, rep=rep,
                inner=np.minimum(du - gap / 2, dv - joint_gap / 2))


def strip_params(rng, nb, wmin, wmax, intervals=None):
    """Per board: a strip [x0, x0 + wpx] of the raw inside one interval, a V offset and an optional mirror."""
    if intervals is None:
        return dict(x0=rng.uniform(0, S, nb), wpx=rng.uniform(wmin, wmax, nb), v0=rng.uniform(0, S, nb),
                    flip=rng.random(nb) < .5)
    widths = np.array([b - a for a, b in intervals])
    x0 = np.zeros(nb)
    wpx = np.zeros(nb)
    for i in range(nb):
        a, b = intervals[rng.choice(len(intervals), p=widths / widths.sum())]
        wpx[i] = min(rng.uniform(wmin, wmax), b - a)
        x0[i] = rng.uniform(a, b - wpx[i])
    return dict(x0=x0, wpx=wpx, v0=rng.uniform(0, S, nb), flip=rng.random(nb) < .5)


def blended_strips(src, n, rng, intervals, wmin, wmax, blend=.14):
    """A continuous face (no gaps) from n strips per repeat, each from inside one raw plank. A second strip set
    shifted by half a strip covers the joins, so strips cross-fade softly instead of showing a seam."""
    outs = []
    for shift in (0.0, .5):
        u = (X / S * n + shift) % n
        L = dict(bid=np.floor(u).astype(int), s=u - np.floor(u))
        outs.append(sample_strips(src, L, strip_params(rng, n, wmin, wmax, intervals)))
    sa = X / S * n % 1
    w = sstep(0, blend, np.minimum(sa, 1 - sa))
    w = w[..., None] if src.ndim == 3 else w
    return outs[0] * w + outs[1] * (1 - w)


def sample_strips(src, L, P):
    """Every board samples its own strip of the periodic source (squeezed across, wrapped along)."""
    b = L['bid']
    ss = np.where(P['flip'][b], 1 - L['s'], L['s'])
    sx = (P['x0'][b] + ss * P['wpx'][b]) % S
    sy = (Y + P['v0'][b]) % S
    chans = [src[..., c] for c in range(src.shape[2])] if src.ndim == 3 else [src]
    out = [ndi.map_coordinates(c, [sy, sx], order=1, mode='grid-wrap') for c in chans]
    return np.stack(out, 2) if src.ndim == 3 else out[0]


def grain_lines(seed, lines=40, warp=3.0, width=.14):
    """Painted wood figure: thin wavy lines along V (periodic), value 1 on a line."""
    F = X / S * lines + warp * noise(seed, aniso=(140, 22)) + .6 * noise(seed + 1, aniso=(40, 8))
    d = np.abs(F - np.round(F))
    return sstep(width, 0, d).astype(np.float32)


def grain_stack(name, seed):
    """Raw colour + its grain detail + procedural grain fields, sampled together per board.
    Channels: 0-2 linear RGB, 3 raw grain detail, 4 fibre streaks, 5 figure lines, 6 broad streaks,
    7 weathering patches (sampled per board, so a patch never spans neighbouring boards)."""
    r = raw(name)
    lsr = T.luminance(T.to_srgb(r))
    g = unit(lsr - blur(lsr, 5))
    fib = noise(seed + 3, aniso=(60, 1.2))
    lines = grain_lines(seed + 5)
    broad = noise(seed + 7, aniso=(200, 30))
    patch = noise(seed + 9, aniso=(150, 40))
    return np.concatenate([r, g[..., None], fib[..., None], lines[..., None], broad[..., None],
                           patch[..., None]], 2)


def edge_band(L, width):
    """1 on the worn arris band (both long edges, symmetric: never a directional highlight)."""
    return sstep(width, 0, np.maximum(L['inner'], 0)) * (L['face'] > .5)


# ---------------------------------------------------------------------------------------------- families
FAM = {}


def family(name, use, repeat, depth, rough, design_srgb, structure, brush, variant, palette=None):
    def deco(fn):
        FAM[name] = dict(fn=fn, use=use, repeat_m=repeat, height_range_m=depth, roughness=rough,
                         design_srgb=design_srgb, structure=structure, brush=brush, variant=variant,
                         palette=palette)
        return fn
    return deco


def board_colours(rng, nb, choices, weights=None, jitter=.06):
    cols = lin(choices)
    pick = rng.choice(len(choices), nb, p=weights)
    return cols[pick] * rng.uniform(1 - jitter, 1 + jitter, (nb, 1)), pick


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


def scatter_checks(rng, L, count, length, width, keep=(.2, .8), axis=0):
    """Drying checks inside boards, along the grain (axis 0 = along PNG Y)."""
    f = np.zeros((S, S), np.float32)
    rep = L['rep']
    w_px = L['w'] / rep * S
    for _ in range(count):
        c = rng.integers(L['n'])
        across = (c + rng.uniform(*keep)) * w_px
        along = rng.uniform(0, S)
        ln = rng.uniform(*length)
        wd = rng.uniform(*width)
        x, y = (across, along) if axis == 0 else (along, across)
        rx, ry = (wd + 3, ln / 2 + 2) if axis == 0 else (ln / 2 + 2, wd + 3)
        stamp(f, x, y, rx, ry, check_fn(ln, wd, rng.uniform(.3, 1.2), rng.uniform(0, 6), horizontal=axis == 1))
    return f * (L['face'] > .6)


def rosette(mask, shade, idf, k, cx, cy, nleaf, size, rng):
    """A flat weed rosette: overlapping pointed leaves from one centre. shade 0 = leaf base .. 1 = tip, ribs dark."""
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


# --- 1. decking -------------------------------------------------------------------------------------------
@family('wood_decking_weathered', 'Weathered garden decking: 145 mm boards along V, 6 mm gaps, faint ribs, screws '
        'on 3 joists per repeat; U across boards', 1.45, .012, .86, (132, 123, 110), 'boards_v', 'decking',
        'weathered')
def decking(rng, seed):
    rep, n = 1.45, 10
    px = S / rep
    joists = [(j + .5) * rep / 3 for j in range(3)]
    jk = [1 if c in (1, 4, 6, 9) else 0 for c in range(n)]
    jpos = [joists[int(rng.integers(3))] for _ in range(n)]
    L = board_layout(rep, n, .006, .004, jk, jpos, .003)
    nb = int(L['bid'].max()) + 1
    P = strip_params(rng, nb, 85, 125, plank_intervals('decking'))
    G = sample_strips(grain_stack('decking', seed), L, P)
    rm = raw('decking').mean((0, 1))
    bt, _ = board_colours(rng, nb, [(146, 138, 128), (130, 120, 106), (152, 146, 138), (122, 110, 96),
                                     (138, 128, 114), (116, 108, 100)], jitter=.07)
    rr = G[..., :3] / rm
    base = bt[L['bid']] * (1 + .6 * (rr - 1))
    lines, broad = G[..., 5], G[..., 6]
    base *= (1 - .07 * lines)[..., None] * (1 + .07 * broad)[..., None]
    # Damp: soft darker blotches, worst at the board ends and along the gaps.
    damp = sstep(.5, 1.6, noise(seed + 1, 45) + .6 * noise(seed + 2, aniso=(90, 14)))
    damp = np.clip(damp + .55 * np.exp(-L['dv'] / .03) + .25 * np.exp(-np.maximum(L['inner'], 0) / .01), 0, 1)
    base = mix(base, base * np.array([.66, .64, .6]), .5 * damp)
    stain, _ = leaves(rng, 8, (32, 58))
    stain = blur(stain, 1.3)
    base = mix(base, base * np.array([.56, .5, .44]), .65 * stain)
    pts = []
    for c in range(n):
        for j, jy in enumerate(joists):
            for su in (.22, .78):
                x = (c + su + rng.normal(0, .015)) * L['w'] * px
                if jk[c] and abs(jpos[c] - jy) < 1e-6:
                    pts += [(x, (jy - .022) * px), (x, (jy + .022) * px)]
                else:
                    pts.append((x, jy * px + rng.normal(0, 1.5)))
    screw, _ = fixings(pts, 2.4)
    halo = np.zeros((S, S), np.float32)
    for x, y in pts:
        stamp(halo, x, y, 12, 12, disc_fn(4.5, 5))
    base = mix(base, base * np.array([.6, .55, .5]), .45 * halo)
    base = mix(base, lin((54, 52, 50)), screw)
    base *= (1 + .12 * edge_band(L, .007))[..., None]
    gap = (1 - L['face']) ** .7
    base = mix(base, mix(np.broadcast_to(lin((40, 38, 32)), base.shape), lin((34, 42, 28)), damp), .93 * gap)
    checks = scatter_checks(rng, L, 26, (40, 170), (1.4, 3.4))
    base = mix(base, lin((44, 40, 34)), .85 * checks)
    lv = rng.normal(0, .035, nb)
    s = L['s']
    h = (.70 + lv[L['bid']] + .05 * (2 * s - 1) ** 2 + .035 * np.cos(2 * np.pi * s * 8)
         + .03 * G[..., 4] + .045 * G[..., 3] - .02 * lines + .02 * broad)
    h = L['face'] * h - .42 * checks - .22 * screw
    rough = .86 + .05 * damp + .03 * checks - .05 * edge_band(L, .007) - .3 * screw
    return dict(alb=base, h=h, cav=np.clip(gap + checks + .6 * screw, 0, 1), rough=rough)


# --- 2. fence boards --------------------------------------------------------------------------------------
@family('wood_fence_boards', 'Vertical sawn fence boards: 150 mm along V (boards vertical), 4 mm gaps, faded honey '
        'stain, two replacement boards, nails on two rails', 1.5, .008, .84, (178, 136, 94), 'boards_v', 'fence',
        'faded')
def fence(rng, seed):
    rep, n = 1.5, 10
    px = S / rep
    L = board_layout(rep, n, .004, .0015)
    nb = int(L['bid'].max()) + 1
    P = strip_params(rng, nb, 110, 220, plank_intervals('fence'))
    G = sample_strips(grain_stack('fence', seed), L, P)
    rm = raw('fence').mean((0, 1))
    rr = G[..., :3] / rm
    bt, _ = board_colours(rng, nb, [(186, 132, 76), (174, 122, 70), (194, 146, 92), (166, 116, 72),
                                     (182, 136, 86)], jitter=.05)
    repl = rng.choice(n, 2, replace=False) * 8
    fade_amt = rng.uniform(.25, .62, nb)
    bt[repl] = lin((210, 178, 124))
    fade_amt[repl] = .04
    lines, broad = G[..., 5], G[..., 6]
    b = L['bid']
    base = bt[b] * (1 + .55 * (rr - 1))
    fade = np.clip(fade_amt[b] + .22 * G[..., 7] + .1 * broad, 0, .9)
    fade *= np.where(np.isin(b, repl), .3, 1)
    lumr = lum(rr)[..., None]
    base = mix(base, lin((192, 176, 152)) * (1 + .5 * (lumr - 1)), fade)
    base *= (1 - .08 * lines)[..., None]
    # Sawn surface: slanted circular-saw marks, integer cycles along V so they wrap.
    t_m = Y / S * rep
    s_m = L['s'] * L['w']
    ph = rng.uniform(0, 1, nb)[b]
    saw = np.sin(2 * np.pi * ((t_m + .25 * s_m + .004 * np.sin(np.pi * L['s'])) / (rep / 60) + ph))
    saw *= sstep(.1, 1.2, noise(seed + 2, aniso=(60, 30)))
    base *= (1 + .025 * saw)[..., None]
    rails = [.28, 1.06]
    pts = [((c + su + rng.normal(0, .02)) * L['w'] * px, (ry + rng.normal(0, .006)) * px)
           for c in range(n) for ry in rails for su in (.3, .7)]
    nail, run = fixings(pts, 2.7, rust=.8, rust_len=(25, 90), rust_w=1.8, rng=rng)
    base = mix(base, base * np.array([.58, .40, .27]), .6 * run)
    base = mix(base, lin((72, 68, 66)), nail)
    checks = scatter_checks(rng, L, 14, (60, 240), (.9, 2.2))
    base = mix(base, lin((52, 36, 24)), .8 * checks)
    gap = (1 - L['face']) ** .7
    base = mix(base, lin((30, 24, 20)), .92 * gap)
    lv = rng.normal(0, .06, nb)
    tw = rng.normal(0, .08, nb)
    s = L['s']
    h = (.70 + lv[b] + tw[b] * (s - .5) + .03 * (2 * s - 1) ** 2 + .035 * G[..., 4] + .045 * G[..., 3]
         - .02 * lines + .02 * saw)
    h = L['face'] * h + .16 * nail - .35 * checks
    rough = np.where(np.isin(b, repl), .8, .86) + .02 * saw - .4 * nail
    return dict(alb=base, h=h, cav=np.clip(gap + checks, 0, 1), rough=rough)


# --- 3. cedar cladding ------------------------------------------------------------------------------------
@family('wood_cladding_cedar', 'Vertical cedar facade cladding: 120 mm boards along V, 10 mm crisp shadow gaps, '
        'alternate faces proud, silvering; house wood element', 2.4, .010, .78, (140, 86, 60), 'boards_v', 'cedar',
        'weathered')
def cedar(rng, seed):
    rep, n = 2.4, 20
    px = S / rep
    jcols = rng.choice(n, 6, replace=False)
    jk = [1 if c in jcols else 0 for c in range(n)]
    jpos = list(rng.uniform(0, rep, n))
    L = board_layout(rep, n, .010, .0015, jk, jpos, .004)
    nb = int(L['bid'].max()) + 1
    P = strip_params(rng, nb, 70, 150, plank_intervals('cedar'))
    G = sample_strips(grain_stack('cedar', seed), L, P)
    rm = raw('cedar').mean((0, 1))
    rr = G[..., :3] / rm
    bt, pick = board_colours(rng, nb, [(198, 128, 80), (160, 84, 56), (120, 66, 46), (186, 130, 86),
                                       (174, 104, 80), (150, 112, 84)],
                             [.2, .25, .16, .15, .14, .10], jitter=.07)
    b = L['bid']
    lines, broad = G[..., 5], G[..., 6]
    base = bt[b] * (1 + .55 * (rr - 1))
    base *= (1 - .09 * lines)[..., None] * (1 + .08 * broad)[..., None]
    silver_amt = rng.choice([0, 0, 0, .15, .35, .6, .8], nb)
    silv = np.clip(silver_amt[b] * (1 + .6 * G[..., 7]) + .2 * sstep(.6, 1.6, broad), 0, 1)
    lumr = lum(rr)[..., None]
    base = mix(base, lin((162, 154, 144)) * (1 + .6 * (lumr - 1)), .85 * silv)
    knots = np.zeros((S, S), np.float32)
    ring = np.zeros((S, S), np.float32)
    for _ in range(9):
        c = rng.integers(n)
        x = (c + rng.uniform(.3, .7)) * L['w'] * px
        y = rng.uniform(0, S)
        rx, ry = rng.uniform(2.5, 4.5), rng.uniform(4.5, 8)
        stamp(knots, x, y, rx + 2, ry + 2, lambda DX, DY, rx=rx, ry=ry:
              np.clip((1 - np.sqrt((DX / rx) ** 2 + (DY / ry) ** 2)) * 4, 0, 1))
        stamp(ring, x, y, rx * 2.4, ry * 2.6, lambda DX, DY, rx=rx, ry=ry:
              np.clip(1 - np.abs(np.sqrt((DX / rx) ** 2 + (DY / ry) ** 2) - 1.6) * 2.2, 0, 1))
    base = mix(base, base * .72, .5 * ring)
    base = mix(base, lin((64, 34, 24)), knots)
    battens = [(k + .5) * .6 for k in range(4)]
    pts = [((c + .5 + rng.normal(0, .06)) * L['w'] * px, (bv + rng.normal(0, .01)) * px)
           for c in range(n) for bv in battens if rng.random() < .45]
    nail, run = fixings(pts, 1.3, rust=.6, rust_len=(14, 45), rust_w=1.1, rng=rng)
    base = mix(base, base * np.array([.5, .46, .46]), .45 * run)
    base = mix(base, base * .45, .8 * nail)
    base *= (1 + .07 * edge_band(L, .005))[..., None]
    gap = (1 - L['face']) ** .5
    base = mix(base, lin((22, 15, 12)), .96 * gap)
    s = L['s']
    lv = np.where((np.arange(nb) // 8) % 2 == 0, .07, -.07) + rng.normal(0, .02, nb)
    h = (.78 + lv[b] + .045 * G[..., 4] + .035 * G[..., 3] - .04 * lines + .015 * (1 - (2 * s - 1) ** 2))
    h = L['face'] * h + .04 * knots - .1 * nail
    rough = .78 + .08 * silv - .1 * knots - .3 * nail
    return dict(alb=base, h=h, cav=gap, rough=rough)


# --- 4. shed shiplap (horizontal courses) ----------------------------------------------------------------
@family('wood_shed_shiplap', 'Horizontal painted shiplap: courses run along U, 150 mm courses stacked along V, '
        'lap channel at each course top, sage paint flaking to bare wood', 1.2, .010, .74, (116, 130, 118),
        'courses_u', 'shiplap', 'flaking')
def shiplap(rng, seed):
    # Built in board space (boards along PNG Y) and transposed at the end, so courses run along U.
    # Board-space s = 0 is the TOP of a course (V up) and s = 1 its proud bottom edge.
    rep, n = 1.2, 8
    px = S / rep
    jcols = rng.choice(n, 5, replace=False)
    jk = [1 if c in jcols else 0 for c in range(n)]
    jpos = list(rng.uniform(0, rep, n))
    L = board_layout(rep, n, .002, .002, jk, jpos, .002)
    nb = int(L['bid'].max()) + 1
    b = L['bid']
    w = L['w']
    a = L['s'] * w
    face_h = .72 + .2 * (a / w)
    h = .2 + (face_h - .2) * sstep(.0075, .0115, a)
    bot = np.clip((w - a) / .005, 0, 1)
    h = .45 + (h - .45) * np.sqrt(1 - (1 - bot) ** 2)
    fb = np.sqrt(1 - (1 - np.clip((L['dv'] - .001) / .0018, 0, 1)) ** 2)
    h = .2 + (h - .2) * fb
    chan = 1 - sstep(.006, .0115, a)
    Gw = sample_strips(grain_stack('decking', seed), L, strip_params(rng, nb, 110, 150,
                                                                      plank_intervals('decking')))
    wood = lin((124, 110, 96)) * (1 + .7 * (Gw[..., :3] / raw('decking').mean((0, 1)) - 1))
    wood *= (1 - .25 * Gw[..., 5])[..., None]
    # The Krea raw is painted sage boards flaking to wood: keep its painted flakes (bare = wood hue, R >= G),
    # repaint them away from the edges with the surrounding paint colour (normalized convolution).
    sh = raw('shiplap')
    ssr = T.to_srgb(sh)
    bare_raw = sstep(.03, -.004, ssr[..., 1] - ssr[..., 0])
    pm = 1 - bare_raw
    paint_mean = (sh * pm[..., None]).sum((0, 1)) / pm.sum() if pm.sum() > S else sh.mean((0, 1))
    fill = np.broadcast_to(paint_mean, sh.shape).copy()
    for sg in (40, 14, 5):  # coarse to fine normalized convolution; falls back to the mean paint colour
        den = blur(pm, sg)
        est = blur(sh * pm[..., None], sg) / np.maximum(den, 1e-3)[..., None]
        fill = mix(fill, est, sstep(.08, .3, den))
    Gp = sample_strips(np.concatenate([sh, fill, bare_raw[..., None]], 2), L,
                       strip_params(rng, nb, 105, 145, plank_intervals('shiplap')))
    pc, _ = board_colours(rng, nb, [(128, 138, 120), (120, 132, 116), (134, 142, 124), (116, 126, 114)],
                          jitter=.04)
    tint = pc[b] / lin((124, 134, 118))
    region = noise(seed + 9, aniso=(90, 40))
    wear = rng.uniform(-.3, .3, nb)
    near = np.exp(-(w - a) / .014) + .4 * np.exp(-a / .02) + np.exp(-L['dv'] / .04)
    keep = sstep(.25, .7, .38 + .5 * region + 1.0 * near + wear[b])
    repaint = Gp[..., 6] * (1 - keep)
    raw_c = Gp[..., :3]
    weathered = lum(raw_c)[..., None] * np.array([1.02, .96, .88])  # bare raw wood: grey-brown, not pink
    raw_c = mix(raw_c, weathered, .85 * Gp[..., 6])
    base = mix(raw_c, Gp[..., 3:6], repaint) * tint
    fl = .6 * noise(seed + 2, aniso=(34, 7)) + .35 * noise(seed + 3, aniso=(10, 4)) + .2 * noise(seed + 4, 3)
    proc = sstep(1.45, 1.52, fl + 1.3 * near + .3 * region)
    base = mix(base, wood, proc)
    bare = np.clip(Gp[..., 6] * keep + proc, 0, 1)
    lip = np.clip(2 * blur(bare, 1.3) - 2 * bare, 0, 1)
    chalk = sstep(.6, 1.8, noise(seed + 1, aniso=(70, 30))) * (1 - bare)
    base = mix(base, base * 1.18, .5 * chalk)
    base = mix(base, base * .82, .5 * lip)
    base = mix(base, lin((40, 38, 32)), .9 * (1 - fb))
    grime = np.clip(chan * 1.0 + .5 * np.exp(-(w - a) / .004) * sstep(.2, 1.2, noise(seed + 5, 40)), 0, 1)
    base = mix(base, mix(np.broadcast_to(lin((52, 52, 44)), base.shape), lin((50, 64, 40)),
                         sstep(0, 1, noise(seed + 6, 50))), .7 * grime)
    studs = [.3, .9]
    pts = []
    for c in range(n):
        for sv in studs:
            pts.append(((c + .3 + rng.normal(0, .02)) * w * px, (sv + rng.normal(0, .01)) * px))
        if jk[c]:
            for k in (-1, 1):
                pts.append(((c + .3) * w * px, ((jpos[c] + k * .025) % rep) * px))
    nail, run = fixings(pts, 2.4, rust=.9, rust_len=(30, 90), rust_w=1.7, rng=rng, down_axis=1)
    base = mix(base, base * np.array([.6, .42, .3]), .6 * run)
    base = mix(base, lin((64, 60, 58)), nail)
    h = h + .07 * (1 - bare) + .05 * lip + .025 * Gw[..., 4] + .04 * bare * Gw[..., 4] - .03 * bare * Gw[..., 5]
    h = h + .12 * nail
    rough = .66 + .08 * chalk + .22 * bare + .15 * grime - .3 * nail
    cav = np.clip(chan + .5 * (1 - fb), 0, 1)
    tr = lambda m: np.ascontiguousarray(np.swapaxes(m, 0, 1))  # noqa: E731
    return dict(alb=tr(base), h=tr(h), cav=tr(cav), rough=tr(rough))


# --- 5. rough sleeper timber ------------------------------------------------------------------------------
@family('wood_rough_sleeper', 'Rough sawn heavy timber (sleepers, pergola posts and beams, raised planters): one '
        'continuous face, grain and deep drying checks along V', 1.0, .012, .9, (86, 65, 49), 'timber_v',
        'sleeper', 'checked')
def sleeper(rng, seed):
    src = raw('sleeper')
    r = blended_strips(src, 5, rng, plank_intervals('sleeper'), 150, 230)
    rr = r / src.mean((0, 1))
    base = lin((86, 65, 49)) * (1 + .75 * (rr - 1))
    fib = noise(seed + 1, aniso=(50, 1.3))
    ridges = grain_lines(seed + 2, lines=24, warp=2.2, width=.32)
    longw = noise(seed + 3, aniso=(220, 7))
    saw = np.sin(2 * np.pi * (Y / S * 22 + .35 * noise(seed + 4, aniso=(6, 160))))
    saw *= .5 * sstep(.2, 1.2, noise(seed + 5, 70))
    C = np.zeros((S, S), np.float32)
    for _ in range(11):
        ln, wd = rng.uniform(160, 520), rng.uniform(4, 10)
        x, y = rng.uniform(0, S, 2)
        stamp(C, x, y, wd + 5, ln / 2 + 2, check_fn(ln, wd, rng.uniform(1, 3), rng.uniform(0, 6)))
    for _ in range(22):
        ln, wd = rng.uniform(40, 150), rng.uniform(1.5, 3.8)
        x, y = rng.uniform(0, S, 2)
        stamp(C, x, y, wd + 3, ln / 2 + 2, check_fn(ln, wd, rng.uniform(.3, 1.2), rng.uniform(0, 6)))
    shoulder = np.clip(blur(C, 2.5) * 1.6, 0, 1)
    detail = unit(T.luminance(r) - blur(T.luminance(r), 4))
    h = .62 + .07 * fib + .035 * ridges + .07 * longw + .04 * saw + .06 * detail + .05 * unit(blur(lum(rr), 3))
    h = h * (1 - C) + .02 * C - .12 * shoulder * (1 - C)
    lumr = lum(rr)[..., None]
    base = mix(base, lin((126, 104, 84)) * lumr, .1 * ridges)
    grey = sstep(.4, 1.5, noise(seed + 6, 90) + .4 * longw)
    base = mix(base, lin((112, 104, 96)) * (1 + .5 * (lumr - 1)), .4 * grey)
    tar = sstep(.9, 1.7, .6 * noise(seed + 7, aniso=(60, 14)) + .8 * noise(seed + 8, aniso=(160, 6)))
    base = mix(base, lin((44, 34, 27)), .6 * tar)
    hp = h - blur(h, 3)
    base *= np.clip(1 + 1.2 * hp + .06 * fib, .7, 1.3)[..., None]
    base = mix(base, lin((24, 17, 13)), np.clip(.95 * C + .35 * shoulder, 0, 1))
    rough = .9 - .18 * tar + .05 * C
    return dict(alb=base, h=h, cav=np.clip(C + .5 * shoulder, 0, 1), rough=rough)


# --- 6. white painted timber, worn ------------------------------------------------------------------------
@family('wood_painted_white_worn', 'White painted timber (pickets, trims): paint cracked along the grain and '
        'flaking to grey wood; grain along V', 1.0, .004, .66, (208, 203, 192), 'timber_v', 'whitepaint', 'flaking',
        palette='picket_white')
def whitepaint(rng, seed):
    # The Krea raw is white paint flaking to grey wood; strips from inside its planks keep its painted flakes.
    src = raw('whitepaint')
    W = blended_strips(src, 5, rng, plank_intervals('whitepaint', margin=26), 140, 190)
    lsr = T.luminance(T.to_srgb(W))
    bare = sstep(.76, .66, lsr)
    fib = noise(seed + 1, aniso=(55, 1.4))
    lines = grain_lines(seed + 2, lines=30, warp=2.6, width=.16)
    wood = lin((136, 130, 120)) * (1 + .5 * (lum(W / src.mean((0, 1)))[..., None] - 1))
    base = mix(W * lin((232, 228, 218)) / lin((236, 236, 232)), wood * (1 - .2 * lines)[..., None], .55 * bare)
    region = noise(seed + 7, 45)
    fl = .6 * noise(seed + 4, aniso=(26, 6)) + .35 * noise(seed + 5, aniso=(8, 3)) + .2 * noise(seed + 6, 3)
    proc = sstep(1.5, 1.56, fl + .5 * region)
    base = mix(base, wood * (1 - .2 * lines)[..., None], proc)
    bare = np.clip(bare + proc, 0, 1)
    lip = np.clip(2 * blur(bare, 1.2) - 2 * bare, 0, 1)
    n2 = noise(seed + 8, aniso=(45, 2.6))
    crack = sstep(.05, .015, np.abs(n2)) * sstep(-.2, .6, region + .3 * noise(seed + 9, 40)) * (1 - bare)
    dirt = np.clip(.6 * crack + .2 * lines * (1 - bare), 0, 1)
    base = mix(base, lin((222, 216, 200)), .4 * sstep(.2, 1.4, noise(seed + 3, aniso=(140, 30))) * (1 - bare))
    base = mix(base, base * np.array([.62, .6, .56]), dirt)
    base = mix(base, base * .9, .4 * lip)
    h = .25 + .10 * fib - .05 * blur(lines, .7) + .42 * (1 - bare) + .1 * lip - .3 * crack
    rough = .62 + .26 * bare + .2 * crack
    return dict(alb=base, h=h, cav=np.clip(crack + .3 * bare, 0, 1), rough=rough)


# --- 7. aged asphalt --------------------------------------------------------------------------------------
@family('asphalt_aged', 'Aged road asphalt: stylized aggregate, tar-sealed crack lines, oil blotches, worn polish; '
        'calm over a road', 6, .006, .86, (112, 108, 116), 'asphalt', 'painted_ground', 'aged', palette='asphalt')
def asphalt(rng, seed):
    # The Krea raw's painted chips are reduced 4x (raw = 1.5 m, chips about 3 to 6 cm: stylized aggregate);
    # its broad colour, the wear, ravel, oil and tar masks and a sparse procedural aggregate break that repeat.
    r = raw('asphalt', kuwa=2)
    chips = np.tile(r.reshape(256, 4, 256, 4, 3).mean((1, 3)), (4, 4, 1))
    wear = sstep(.1, 1.3, noise(seed + 1, 130) + .35 * noise(seed + 2, 40))
    ravel = sstep(.3, 1.4, noise(seed + 3, 90)) * (1 - wear)
    amp = (.42 + .35 * ravel - .22 * wear)[..., None]
    base = lin((112, 108, 116)) * (1 + amp * (rel(chips) - 1)) * (1 + .5 * (rel(blur(r, 30)) - 1))
    chip_h = np.clip(unit(lum(chips)), -2.5, 2.5)
    stone = np.zeros((S, S), np.float32)
    stone_c = np.zeros((S, S, 3), np.float32)
    dome = np.zeros((S, S), np.float32)
    shades = lin([(138, 136, 142), (84, 82, 90), (118, 114, 122), (130, 122, 118), (150, 146, 148)])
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
    for _ in range(6):
        x, y, R = rng.uniform(0, S), rng.uniform(0, S), rng.uniform(22, 70)
        nz = noise(seed + 30 + _, 12)
        IY, IX, DY, DX = window(x, y, R * 1.7, R * 1.3)
        v = 1 - np.sqrt((DX / R) ** 2 + (DY / (R * .7)) ** 2) + .35 * nz[IY, IX]
        oil[IY, IX] = np.maximum(oil[IY, IX], sstep(0, .5, v))
    base = mix(base, base * np.array([.62, .6, .66]), .55 * oil)
    # Tar snakes: sealant bands over old cracks. One long periodic transverse crack plus shorter ones.
    polys, widths = [], []
    y0 = rng.uniform(0, S)
    xs = np.arange(0, S + 1, 8.0)
    wob = np.cumsum(rng.normal(0, 3.2, len(xs)))
    wob -= np.linspace(0, wob[-1], len(xs))
    polys.append(list(zip(xs, y0 + wob)))
    widths.append(rng.uniform(10, 13))
    for _ in range(4):
        polys.append(walk(rng, rng.uniform(0, S), rng.uniform(0, S), rng.uniform(0, np.pi * 2),
                          rng.uniform(160, 460), step=7, jitter=.35, pull=.35))
        widths.append(rng.uniform(8, 12))
    tar = blur(draw_lines(polys, widths), 1.6)
    tar = np.clip(tar * 1.25, 0, 1) * (1 - .25 * sstep(0, 1.5, noise(seed + 10, 8)))
    hair = draw_lines([walk(rng, rng.uniform(0, S), rng.uniform(0, S), rng.uniform(0, 6.3), rng.uniform(60, 180),
                            step=4, jitter=.6, pull=.3) for _ in range(5)], [1.1] * 5)
    base = mix(base, lin((58, 56, 62)), .7 * hair)
    base = mix(base, lin((72, 70, 78)) * (1 + .1 * noise(seed + 9, 6))[..., None], .72 * tar)
    h = (.45 + .1 * dome + .05 * chip_h * amp[..., 0] + .03 * noise(seed + 4, 2) + .04 * noise(seed + 5, 30)
         - .06 * ravel * (1 - stone))
    h = mix(h[..., None], np.full((S, S, 1), .66), tar)[..., 0] - .3 * hair
    rough = .88 - .1 * wear - .25 * oil * (1 - tar) - .38 * tar + .04 * ravel
    return dict(alb=base, h=h, cav=np.clip(hair + .3 * ravel * (1 - stone), 0, 1), rough=rough)


# --- 8. weedy paving --------------------------------------------------------------------------------------
@family('paving_slabs_weedy', '600 mm paving, exactly the paving_slabs joints (10 mm deep): weeds and moss in the '
        'joints, cracked slabs, leaf stains, dirt', 2.4, .012, .84, (166, 154, 144), 'slabs', 'painted_ground',
        'weedy', palette='paving')
def paving(rng, seed):
    rep = 2.4
    px = S / rep
    face, ids, x, y = B.grid(rep, .6, .6, .010, (.3, .3))
    dj = np.minimum(np.minimum(x, .6 - x), np.minimum(y, .6 - y))
    nsl = int(ids.max()) + 1
    lr = lum(rel(raw('concrete')))[..., None]
    st, _ = board_colours(rng, nsl, [(176, 163, 155), (168, 158, 150), (182, 170, 160), (160, 150, 144)],
                          jitter=.04)
    base = st[ids] * (1 + .5 * (lr - 1))
    base = mix(base, lin((150, 146, 132)), .35 * sstep(.2, 1.4, noise(seed + 1, 80)))
    dirt = np.clip(.5 * np.exp(-(dj - .005) / .03) * (1 + .5 * noise(seed + 2, 20))
                   + .4 * sstep(.6, 1.6, noise(seed + 3, 60)), 0, 1)
    base = mix(base, base * np.array([.7, .66, .6]), .55 * dirt)
    joint = 1 - face
    # Moss cushions fill stretches of the joints and spill over the slab edges in places.
    mossy = sstep(-.6, .4, noise(seed + 4, 30))
    spill = .005 + .02 * sstep(.1, 1.4, noise(seed + 5, 9)) * mossy
    spill = spill + .004 * noise(seed + 10, 2.2) * (spill > .007)
    moss_m = sstep(spill + .0012, spill - .0012, dj) * mossy
    mr = raw('moss')
    cushion = np.clip(blur(moss_m, 3.5) * 1.7 - .35, 0, 1)
    mcol = mix(lin((58, 78, 34)), lin((132, 150, 60)), np.clip(cushion + .18 * noise(seed + 6, 1.5), 0, 1))
    mcol *= (1 + .5 * (lum(rel(mr)) - 1))[..., None]
    # Weeds: big clumps at joint crossings (where they thrive), small ones along the joints.
    weed = np.zeros((S, S), np.float32)
    wshade = np.zeros((S, S), np.float32)
    wid = np.zeros((S, S), np.int32)
    jl = [(.3 + .6 * k) * px for k in range(4)]
    crossings = [(jx, jy) for jx in jl for jy in jl]
    k_w = 0
    tufts = []
    for i in rng.choice(len(crossings), 7, replace=False):
        cx, cy = crossings[i]
        for _ in range(rng.integers(1, 3)):
            k_w += 1
            rosette(weed, wshade, wid, k_w, cx + rng.normal(0, 6), cy + rng.normal(0, 6), rng.integers(6, 11),
                    rng.uniform(1.0, 1.6), rng)
        for _ in range(rng.integers(1, 3)):
            tufts += grass_tuft(rng, cx + rng.normal(0, 8), cy + rng.normal(0, 8), rng.uniform(.9, 1.4))
    for _ in range(16):
        on_x = rng.random() < .5
        cx, cy = (rng.choice(jl), rng.uniform(0, S)) if on_x else (rng.uniform(0, S), rng.choice(jl))
        if rng.random() < .6:
            k_w += 1
            rosette(weed, wshade, wid, k_w, cx, cy, rng.integers(5, 9), rng.uniform(.5, .9), rng)
        else:
            tufts += grass_tuft(rng, cx, cy, rng.uniform(.5, .9))
    blades = draw_lines(tufts, [1.8] * len(tufts))
    pal_dark = lin([(54, 84, 34), (62, 92, 36), (70, 86, 34), (48, 74, 36)])
    pal_light = lin([(150, 172, 70), (128, 162, 60), (170, 170, 82), (118, 150, 66)])
    pick = np.random.default_rng(seed).integers(0, 4, k_w + 1)
    wcol = mix(pal_dark[pick][wid], pal_light[pick][wid], np.clip(wshade, 0, 1))
    base = mix(base, lin((58, 52, 44)), .8 * joint * (1 - moss_m))
    base = mix(base, mcol, .95 * moss_m)
    # Cracked slabs: a crack across, one side settled a little.
    crack_lines, low = [], []
    for sx, sy in [(1, 1), (2, 3)]:
        x0, x1 = (sx * .6 - .3) * px + 6, (sx * .6 + .3) * px - 6
        y_top, y_bot = (sy * .6 - .3) * px + 6, (sy * .6 + .3) * px - 6
        pts = [(x0, rng.uniform(y_top + 40, y_bot - 40))]
        steps = 15
        for i in range(1, steps + 1):
            px_ = x0 + (x1 - x0) * i / steps
            py_ = pts[-1][1] + rng.normal(0, 6)
            pts.append((px_, np.clip(py_, y_top + 10, y_bot - 10)))
        crack_lines.append(pts)
        low.append(pts + [(x1, y_bot), (x0, y_bot)])
    crack = draw_lines(crack_lines, [2.0, 2.0])
    settled = draw_polys(low) * face
    base = mix(base, lin((46, 42, 38)), .9 * crack)
    lf, lid = leaves(rng, 12, (26, 46))
    lstain = blur(lf * (lid <= 8), 1.2)
    base = mix(base, base * np.array([.58, .52, .46]), .55 * lstain)
    live = (lid > 8) * lf
    lc = lin([(150, 96, 44), (176, 128, 56), (122, 80, 46), (160, 112, 52)])[lid % 4]
    base = mix(base, lc, .95 * live)
    base = mix(base, mix(lin((96, 128, 50)), lin((176, 178, 92)), sstep(.0, 1.0, noise(seed + 9, 3))), .95 * blades)
    base = mix(base, wcol, weed)
    # Slab face .8333 of the 12 mm range = the same 10 mm joint depth as paving_slabs; plants may rise above it.
    h = .8333 * face - .02 * settled - .05 * crack * face + .03 * live
    moss_top = np.maximum(h + .03 + .04 * cushion + .03 * noise(seed + 8, 1.5),
                          .44 + .2 * cushion + .05 * noise(seed + 8, 2.5))
    h = h * (1 - moss_m) + moss_top * moss_m
    h = np.maximum(h, np.where(blades > .05, .84 + .08 * blades, 0))
    h = np.maximum(h, np.where(weed > .05, .86 + .1 * weed * (1 - .4 * wshade), 0))
    weed = np.maximum(weed, blades)
    rough = .84 + .1 * moss_m - .1 * weed + .06 * dirt
    return dict(alb=base, h=h, cav=np.clip(.6 * joint * (1 - moss_m) + crack, 0, 1), rough=rough, exact=True)


# --- 9. abandoned roof (exact roof_shingle_dark relief) ---------------------------------------------------
@family('roof_shingle_abandoned', 'Half-bond shingles 500 x 250 mm, V up the slope (exact roof_shingle_dark height '
        'and normal): moss along the butts, lichen, slipped shingles, leaves', 2, .010, .76, (86, 79, 80),
        'shingles', 'painted_ground', 'abandoned', palette='roof_dark')
def roof(rng, seed):
    rep = 2
    px = S / rep
    r = np.floor(Y / S * rep / .25).astype(int)
    ty = (Y / S * rep % .25) / .25
    xx = (X / S * rep + (r % 2) * .25) % .5
    sj = np.clip((np.minimum(xx, .5 - xx) - .004) / .003, 0, 1)
    butt = np.clip((np.minimum(ty, 1 - ty) * .25 - .004) / .002, 0, 1)
    ids = r * 4 + np.floor((X / S * rep + (r % 2) * .25) % rep / .5).astype(int)
    nid = 32
    lr = lum(rel(blur(raw('plaster'), 2)))[..., None]
    shade = rng.normal(1, .1, nid)
    slipped = rng.choice(nid, 3, replace=False)
    shade[slipped] = .62
    base = lin((86, 79, 80)) * shade[ids][..., None] * (1 + .6 * (lr - 1)) * (1 + .03 * noise(seed + 7, 1.2))[..., None]
    base *= (1 + .07 * ty)[..., None]  # exposed butt end sun-faded: intrinsic, not lighting
    under = np.isin(np.clip(ids - 4, 0, nid - 1), slipped) & (ty < .35)
    base = mix(base, lin((30, 27, 28)), .55 * under * (1 - ty / .35))
    base = mix(base, lin((28, 26, 27)), .85 * (1 - sj * butt))
    mr = raw('moss')
    moss = np.zeros((S, S), np.float32)
    nz = noise(seed + 1, 5)
    heavy = noise(seed + 3, 140)  # some roof areas are mossy, others nearly clean
    for course in range(8):
        y_butt = (course + 1) * .25 * px
        for _ in range(rng.integers(4, 10)):
            cx = rng.uniform(0, S)
            if heavy[int(y_butt) % S, int(cx) % S] < rng.uniform(-1.2, .6):
                continue
            for _k in range(rng.integers(1, 4)):
                R = rng.uniform(7, 24)
                x, y = cx + rng.normal(0, 16), y_butt - rng.uniform(1, 8)
                IY, IX, DY, DX = window(x, y, R * 1.6, R * 1.6)
                v = 1 - np.sqrt(DX ** 2 + (DY * 1.3) ** 2) / R + .35 * nz[IY, IX]
                moss[IY, IX] = np.maximum(moss[IY, IX], sstep(0, .2, v))
    jm = (1 - sj) * (ty > .55) * sstep(.2, 1.0, noise(seed + 2, 12))
    moss = np.clip(np.maximum(moss, .9 * jm), 0, 1)
    # Cushion shading from the clump's own thickness (non-directional): dark rim, light crown, painted speckle.
    crown = np.clip(blur(moss, 3.5) * 1.6 - .3, 0, 1)
    mshade = mix(lin((44, 62, 30)), lin((134, 152, 62)), np.clip(crown + .2 * noise(seed + 4, 1.4), 0, 1))
    mshade *= (1 + .5 * (lum(rel(mr)) - 1))[..., None]
    lich = np.zeros((S, S), np.float32)
    nl = noise(seed + 5, 2.5)
    for _ in range(14):
        cx, cy = rng.uniform(0, S, 2)
        for _k in range(rng.integers(3, 9)):
            R = rng.uniform(2, 7)
            x, y = cx + rng.normal(0, 18), cy + rng.normal(0, 10)
            IY, IX, DY, DX = window(x, y, R * 1.5, R * 1.5)
            v = 1 - np.sqrt(DX * DX + DY * DY) / R + .5 * nl[IY, IX]
            lich[IY, IX] = np.maximum(lich[IY, IX], sstep(0, .25, v))
    lich *= sj * butt
    lcol = mix(lin((150, 156, 116)), lin((196, 192, 150)), sstep(-.5, 1, nl))
    base = mix(base, lcol, .6 * lich)
    # Granule loss (paler worn patches) on a few shingles, two cracked shingles, and dirt run below the moss.
    worn_ids = rng.choice(nid, 6, replace=False)
    worn = np.isin(ids, worn_ids) * sstep(.4, 1.1, noise(seed + 6, 4) + 1.2 * ty - .6) * sj * butt
    base = mix(base, lin((118, 112, 108)), .24 * worn)
    cracks = []
    for i in rng.choice(nid, 2, replace=False):
        row, k = divmod(int(i), 4)
        x0 = (k * .5 - (row % 2) * .25 + rng.uniform(.12, .38)) * px
        y0 = (row * .25 + .03) * px
        cracks.append(walk(rng, x0, y0, np.pi / 2 + rng.normal(0, .3), .2 * px, step=5, jitter=.4, pull=.5))
    crack = draw_lines(cracks, [1.6, 1.6]) * sj * butt
    base = mix(base, lin((24, 22, 23)), .9 * crack)
    run = np.zeros((S, S), np.float32)
    for k in range(1, 40, 2):
        run = np.maximum(run, np.roll(moss, k, axis=0) * (1 - k / 40))
    run = blur(run, 1.5) * (1 - moss) * sj * butt
    base = mix(base, base * np.array([.72, .74, .7]), .5 * run)
    base = mix(base, mshade, moss)
    lf, lid = leaves(rng, 16, (18, 34))
    lc = lin([(150, 92, 40), (120, 70, 36), (168, 120, 52), (110, 96, 48)])[lid % 4]
    base = mix(base, lc * (1 - .25 * sstep(.6, .9, lf))[..., None], lf)
    rough = .76 + .19 * moss + .1 * lich + .04 * lf
    return dict(alb=base, copy='roof_shingle_dark', cav=1 - sj * butt, rough=rough)


# --- 10. weathered printed concrete (exact printed_concrete_layers relief) --------------------------------
@family('printed_concrete_weathered', 'Printed beads 40 mm, 32 per repeat (exact printed_concrete_layers height and '
        'normal): dust, faint rain streaks, slight algae, hairline stains; calm for big walls', 1.28, .009, .84,
        (204, 192, 170), 'beads', 'painted_ground', 'weathered', palette='printed_concrete')
def concrete(rng, seed):
    rep = 1.28
    t = (Y / S * rep + .020) % .04 / .04
    hb = np.maximum(np.sin(np.pi * t), 0) ** .5
    lr = lum(rel(raw('concrete')))[..., None]
    base = lin((214, 200, 176)) * (1 + .3 * (lr - 1))
    up = sstep(.5, .12, t) * hb
    dusty = sstep(-.2, 1.2, noise(seed + 1, 90))
    base = mix(base, lin((222, 214, 198)), .3 * up * dusty)
    base *= (1 - .14 * (1 - hb) ** 2)[..., None]
    streak = sstep(1.0, 2.2, noise(seed + 2, aniso=(240, 4))) * sstep(.2, 1.2, noise(seed + 3, aniso=(90, 50)))
    base = mix(base, base * np.array([.8, .8, .82]), .55 * streak)
    algae = sstep(.3, 1.5, noise(seed + 4, 90)) * (.5 + .5 * (1 - hb))
    base = mix(base, base * np.array([.8, .92, .7]), .55 * algae)
    polys = [walk(rng, rng.uniform(0, S), rng.uniform(0, S), np.pi / 2 + rng.normal(0, .2), rng.uniform(60, 220),
                  step=4, jitter=.5, pull=.4) for _ in range(7)]
    hair = draw_lines(polys, [1.0] * 7)
    run = blur(draw_lines([[(p[-1][0], p[-1][1]), (p[-1][0] + rng.normal(0, 2), p[-1][1] + rng.uniform(30, 80))]
                           for p in polys], [2.5] * 7), 1.5)
    base = mix(base, base * .62, .6 * hair)
    base = mix(base, base * .86, .5 * run)
    rough = .84 + .04 * dusty * up + .04 * algae - .03 * streak
    return dict(alb=base, copy='printed_concrete_layers', cav=(1 - hb) ** 2, rough=rough)


# --- 11. stained interior plaster -------------------------------------------------------------------------
@family('plaster_interior_stained', 'Interior emulsion wall, near-neutral off-white (tinted per room): water stains, '
        'scuffs, pale picture marks, slight mould; V up', 2.0, .0006, .9, (222, 219, 212), 'smooth',
        'painted_panels', 'stained')
def plaster(rng, seed):
    lr = lum(rel(raw('plaster')))[..., None]
    base = lin((224, 221, 214)) * (1 + .45 * (lr - 1))
    base *= (1 - .04 * sstep(-.5, 1.5, noise(seed + 1, 100)))[..., None]
    pics = np.zeros((S, S), np.float32)
    holes = []
    for (x0, y0, w, hgt) in [(140, 240, 215, 287), (620, 520, 154, 154)]:
        IY, IX, DY, DX = window(x0 + w / 2, y0 + hgt / 2, w / 2 + 4, hgt / 2 + 4)
        d = np.minimum(w / 2 - np.abs(DX), hgt / 2 - np.abs(DY))
        pics[IY, IX] = np.maximum(pics[IY, IX], sstep(-1, 2.5, d))
        holes.append((x0 + w / 2, y0 - 22))
    edge = np.clip(sstep(.05, .5, pics) - sstep(.5, .95, pics), 0, 1)
    base = mix(base, base * 1.07, .8 * pics)
    base = mix(base, base * .92, .3 * edge)
    hole = np.zeros((S, S), np.float32)
    for x, y in holes + [(rng.uniform(0, S), rng.uniform(0, S)) for _ in range(3)]:
        stamp(hole, x, y, 4, 4, disc_fn(1.6))
    nzs = noise(seed + 2, 10)
    stain = np.zeros((S, S), np.float32)
    tide = np.zeros((S, S), np.float32)
    for (cx, cy, R, amt) in [(720, 160, 150, 1.0), (180, 760, 80, .6)]:
        IY, IX, DY, DX = window(cx, cy, R * 1.7, R * 1.7)
        v = 1 - np.sqrt(DX ** 2 + (DY * 1.25) ** 2) / R + .35 * nzs[IY, IX]
        stain[IY, IX] = np.maximum(stain[IY, IX], amt * sstep(0, .08, v))
        tl = (np.exp(-(v / .03) ** 2) + .6 * np.exp(-((v - .28) / .025) ** 2)) * amt
        tide[IY, IX] = np.maximum(tide[IY, IX], tl * (v > -.06))
    drips = draw_lines([[(x, 250), (x + rng.normal(0, 3), 250 + rng.uniform(90, 300))]
                        for x in rng.uniform(620, 830, 5)], list(rng.uniform(3, 8, 5)))
    stain = np.clip(stain + .6 * blur(drips, 2), 0, 1)
    base = mix(base, base * np.array([.92, .84, .66]), .45 * stain)
    base = mix(base, base * np.array([.78, .66, .48]), .55 * np.clip(tide, 0, 1))
    sc = []
    for _ in range(28):
        x, y = rng.uniform(0, S), rng.uniform(600, 840)
        a = rng.normal(0, .35)
        ln = rng.uniform(15, 70)
        sc.append([(x, y), (x + np.cos(a) * ln, y + np.sin(a) * ln)])
    scuff = blur(draw_lines(sc, list(rng.uniform(1.2, 3.5, len(sc)))), 1.1)
    base = mix(base, base * np.array([.74, .74, .76]), .55 * scuff)
    mould = np.zeros((S, S), np.float32)
    for _ in range(90):
        R = rng.uniform(.6, 2.4)
        stamp(mould, rng.normal(110, 60), rng.normal(930, 45), R + 2, R + 2, disc_fn(R))
    mould = np.clip(mould + .3 * blur(mould, 6), 0, 1)
    base = mix(base, lin((76, 82, 70)), .5 * mould)
    base = mix(base, lin((90, 84, 78)), .9 * hole)
    crack = draw_lines([walk(rng, 960, 40, 2.2, 160, step=4, jitter=.5, pull=.3)], [1.0])
    base = mix(base, base * .7, .6 * crack)
    blister = np.zeros((S, S), np.float32)
    for _ in range(26):
        ang = rng.uniform(0, 2 * np.pi)
        R = rng.uniform(2.5, 6)
        stamp(blister, 720 + np.cos(ang) * 150 * rng.uniform(.8, 1.05), 160 + np.sin(ang) * 120 * rng.uniform(.8, 1.05),
              R + 2, R + 2, lambda DX, DY, R=R: np.sqrt(np.clip(1 - (DX * DX + DY * DY) / (R * R), 0, 1)))
    h = .5 + .14 * noise(seed + 3, 1.6) + .1 * noise(seed + 4, 35) + .35 * blister - .4 * hole - .25 * crack
    rough = .9 + .03 * stain - .03 * pics
    return dict(alb=base, h=h, cav=np.clip(hole + crack, 0, 1), rough=rough)


# --- 12. worn oak floor -----------------------------------------------------------------------------------
@family('floor_oak_worn', 'Interior oak floor: 14 boards (~143 mm) along V, staggered butt joints, worn finish, '
        'scratches, dust, a water-damaged cupped patch', 2.0, .003, .6, (152, 114, 80), 'boards_v', 'oak', 'worn')
def oak(rng, seed):
    rep, n = 2.0, 14
    px = S / rep
    jk = list(rng.choice([1, 2, 2, 3], n))
    jpos = list(rng.uniform(0, rep, n))
    L = board_layout(rep, n, .0016, .0012, jk, jpos, .0016)
    nb = int(L['bid'].max()) + 1
    P = strip_params(rng, nb, 70, 130, plank_intervals('oak'))
    G = sample_strips(grain_stack('oak', seed), L, P)
    rr = G[..., :3] / raw('oak').mean((0, 1))
    bt, _ = board_colours(rng, nb, [(172, 128, 84), (158, 114, 74), (182, 140, 94), (146, 104, 70),
                                     (166, 124, 86)], jitter=.06)
    b = L['bid']
    lines = G[..., 5]
    base = bt[b] * (1 + .6 * (rr - 1))
    base *= (1 - .1 * lines)[..., None] * (1 + .06 * G[..., 6])[..., None]
    wear = sstep(.0, 1.3, noise(seed + 1, 150) + .4 * noise(seed + 2, 50))
    base = mix(base, lin((184, 158, 124)) * lum(rr)[..., None], .38 * wear)
    dust = sstep(.3, 1.5, noise(seed + 3, 80)) * (1 - wear)
    base = mix(base, lin((172, 164, 152)), .3 * dust)
    sc = []
    for _ in range(110):
        x, y = rng.uniform(0, S), rng.uniform(0, S)
        a = np.pi / 2 + rng.normal(0, .25) if rng.random() < .7 else rng.uniform(0, np.pi)
        ln = rng.uniform(12, 90)
        sc.append([(x, y), (x + np.cos(a) * ln, y + np.sin(a) * ln)])
    scr = draw_lines(sc, list(rng.uniform(.5, 1.1, len(sc))))
    base = mix(base, lin((206, 178, 136)), .3 * scr)
    nz = noise(seed + 4, 18)
    cx, cy, R = 300, 640, 125
    IY, IX, DY, DX = window(cx, cy, R * 1.7, R * 1.7)
    vfield = np.full((S, S), -1.0, np.float32)
    vfield[IY, IX] = 1 - np.sqrt(DX ** 2 + DY ** 2) / R + .4 * nz[IY, IX]
    water = sstep(0, .15, vfield)
    tide = np.exp(-(vfield / .05) ** 2)
    base = mix(base, base * np.array([.5, .46, .44]), .55 * water * (.75 + .25 * sstep(-1, 1, noise(seed + 5, 20))))
    base = mix(base, lin((56, 42, 34)), .35 * tide * (vfield > -.1))
    gap = (1 - L['face']) ** .7
    base = mix(base, lin((50, 36, 26)), .9 * gap * (1 + .0 * water))
    s = L['s']
    lv = rng.normal(0, .03, nb)
    h = .78 + lv[b] + .05 * G[..., 4] + .03 * G[..., 3] - .04 * lines + .22 * water * (2 * s - 1) ** 2
    h = L['face'] * h - .1 * scr
    rough = .55 + .2 * wear + .3 * dust + .25 * water + .1 * scr
    return dict(alb=base, h=h, cav=np.clip(gap, 0, 1), rough=rough)


# --- 13. grimy floor squares ------------------------------------------------------------------------------
@family('tile_floor_grimy', '300 mm ceramic floor squares (kitchen, bathroom): 5 mm dirty grout, grime at the '
        'joints, two cracked units and a chipped corner', 1.2, .004, .38, (192, 190, 182), 'tiles',
        'painted_ground', 'grimy')
def tiles(rng, seed):
    rep = 1.2
    px = S / rep
    face, ids, x, y = B.grid(rep, .3, .3, .005)
    dg = np.minimum(np.minimum(x, .3 - x), np.minimum(y, .3 - y))
    nt = int(ids.max()) + 1
    tc, _ = board_colours(rng, nt, [(216, 214, 206), (206, 205, 199), (222, 220, 212), (198, 199, 195)],
                          jitter=.025)
    lr = lum(rel(raw('glaze')))[..., None]
    base = tc[ids] * (1 + .35 * (lr - 1))
    smudge = sstep(.2, 1.4, noise(seed + 1, 45) + .4 * noise(seed + 2, 12))
    base = mix(base, base * np.array([.84, .82, .78]), .45 * smudge)
    grime = np.clip(np.exp(-(dg - .0025) / .012) * (.7 + .4 * noise(seed + 3, 15)), 0, 1)
    base = mix(base, base * np.array([.72, .69, .63]), .55 * grime)
    grout_c = lin((106, 98, 88)) * (1 + .25 * noise(seed + 4, 8))[..., None]
    grout_c = mix(grout_c, lin((70, 64, 58)), .5 * sstep(.2, 1.4, noise(seed + 5, 30)))
    joint = 1 - face
    base = mix(base, grout_c, joint)
    crack_lines, low = [], []
    for tx, ty_, ang in [(1, 2, .5), (3, 0, -.4)]:
        x0, y0 = (tx * .3 + .02) * px, (ty_ * .3 + .3 * rng.uniform(.25, .75)) * px
        pts = walk(rng, x0, y0, ang, .26 * px / np.cos(ang), step=5, jitter=.3, pull=.6)
        pts = [(min(max(p[0], tx * .3 * px + 4), (tx + 1) * .3 * px - 4),
                min(max(p[1], ty_ * .3 * px + 4), (ty_ + 1) * .3 * px - 4)) for p in pts]
        crack_lines.append(pts)
        bottom = (ty_ + 1) * .3 * px - 4
        low.append(pts + [((tx + 1) * .3 * px - 4, bottom), (tx * .3 * px + 4, bottom)])
    crack = draw_lines(crack_lines, [1.4, 1.4])
    sunk = draw_polys(low) * face
    chip = draw_polys([[(2 * .3 * px + 3, 3 * .3 * px + 3), (2 * .3 * px + 28, 3 * .3 * px + 3),
                        (2 * .3 * px + 3, 3 * .3 * px + 22)]]) * face
    base = mix(base, lin((180, 160, 140)), .9 * chip)
    base = mix(base, lin((58, 54, 48)), .9 * crack)
    lip = rng.normal(0, .03, nt)
    h = .3 + .03 * noise(seed + 6, 3) * joint + face * (.68 + lip[ids] + .012 * noise(seed + 7, 30))
    h = h - .05 * sunk - .25 * crack * face - .3 * chip
    rough = .3 + .3 * smudge * .5 + .25 * grime + .62 * joint + .5 * crack + .5 * chip
    return dict(alb=base, h=h, cav=np.clip(.7 * joint + crack, 0, 1), rough=rough)



# ---------------------------------------------------------------------------------------------- output
def save_h16(h, path):
    Image.fromarray(np.round(np.clip(h, 0, 1) * 65535).astype(np.uint16), mode='I;16').save(path)


def build(name):
    import shutil
    spec = FAM[name]
    seed = 500 + 37 * list(FAM).index(name)
    res = spec['fn'](np.random.default_rng(seed), seed)
    rep, depth = spec['repeat_m'], spec['height_range_m']
    if 'copy' in res:
        for suf in ('_height.png', '_normal.png'):
            shutil.copyfile(OUT / (res['copy'] + suf), OUT / (name + suf))
        h = np.asarray(Image.open(OUT / (name + '_height.png')), np.float32) / 65535
    else:
        # 'exact' heights are already in units of the family range (paving keeps the paving_slabs joint depth).
        h = np.clip(res['h'], 0, 1).astype(np.float32) if res.get('exact') else norm01(res['h'].astype(np.float32))
        save_h16(h, OUT / (name + '_height.png'))
        T.save(B.normal_physical(h, rep, depth), OUT / (name + '_normal.png'))
    alb = np.clip(res['alb'], .002, 1)
    alb *= lum(lin(spec['design_srgb'])) / float(lum(alb).mean())
    alb = T.to_srgb(np.clip(alb, 0, 1))
    T.save(alb, OUT / (name + '.png'))
    cav_m = np.clip(blur(h, 4) - h, 0, None) * depth
    ao = np.clip(1 - .5 * np.clip(cav_m / .004, 0, 1) - .3 * res.get('cav', 0), .35, 1)
    orm = np.stack([ao, np.clip(res['rough'], .05, 1), np.zeros_like(h)], 2)
    T.save(orm, OUT / (name + '_orm.png'))
    wrap_preview(name)
    print('built', name, flush=True)


def wrap_preview(name):
    """2 x 2 wrap of albedo and of a grey-lit normal, plus height and ORM: seams and same-y-ness show here."""
    PREVIEW.mkdir(exist_ok=True)
    alb = Image.open(OUT / (name + '.png')).convert('RGB').resize((384, 384), Image.Resampling.LANCZOS)
    nrm = np.asarray(Image.open(OUT / (name + '_normal.png')).convert('RGB'), np.float32) / 255 * 2 - 1
    light = np.array([-.35, .55, .76])
    shade = np.clip((nrm @ (light / np.linalg.norm(light))), 0, 1)
    a = np.asarray(Image.open(OUT / (name + '.png')).convert('RGB'), np.float32) / 255
    lit = Image.fromarray((np.clip(a * (.35 + .8 * shade[..., None]), 0, 1) * 255).astype(np.uint8))
    lit = lit.resize((384, 384), Image.Resampling.LANCZOS)
    hh = np.asarray(Image.open(OUT / (name + '_height.png')), np.float32) / 65535
    hi = Image.fromarray((hh * 255).astype(np.uint8)).convert('RGB').resize((384, 384))
    om = Image.open(OUT / (name + '_orm.png')).convert('RGB').resize((384, 384))
    out = Image.new('RGB', (12 + 768 + 12 + 768 + 12, 30 + 768 + 12 + 384 + 12), (29, 33, 37))
    d = ImageDraw.Draw(out)
    d.text((12, 8), f'{name} | 2x2 albedo wrap | 2x2 albedo x normal (test light) | height | ORM',
           fill=(236, 227, 210))
    for r_ in range(2):
        for c_ in range(2):
            out.paste(alb, (12 + c_ * 384, 30 + r_ * 384))
            out.paste(lit, (12 + 768 + 12 + c_ * 384, 30 + r_ * 384))
    out.paste(hi, (12, 30 + 768 + 12))
    out.paste(om, (12 + 384, 30 + 768 + 12))
    out.save(PREVIEW / f'v3_families_wrap_{name}.png')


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
                      height_min=float(hh.min()), height_max=float(hh.max()),
                      normal_length_max_error=round(float(abs(np.linalg.norm(nn, axis=2) - 1).max()), 4))
        print(n, rep[n], flush=True)
    path = RAW / 'validation_v3.json'
    old = json.loads(path.read_text()) if path.exists() else {}
    old.update(rep)
    path.write_text(json.dumps(old, indent=2), encoding='utf-8')


def manifest_entry(name):
    spec = FAM[name]
    a = np.asarray(Image.open(OUT / (name + '.png')).convert('RGB'), np.float32) / 255
    mean = [round(float(v), 4) for v in T.to_lin(a).mean((0, 1))]
    pal = spec['palette'] or [round(float(v), 4) for v in lin(spec['design_srgb'])]
    d = spec['height_range_m']
    return dict(use=spec['use'], repeat_m=spec['repeat_m'], tint_linear=[1, 1, 1], palette=pal,
                target_linear=mean, roughness=spec['roughness'], metalness=0, height_min_m=0, height_max_m=d,
                height_range_m=d, structure=spec['structure'], brush=spec['brush'], variant=spec['variant'],
                maps={k: name + ext for k, ext in [('albedo', '.png'), ('normal', '_normal.png'),
                                                   ('orm', '_orm.png'), ('height', '_height.png')]})


def merge_manifests():
    """Idempotent: adds or refreshes only the v3 family entries; every other key is kept as is."""
    built = [n for n in FAM if all((OUT / (n + s)).exists() for s in ('.png', '_normal.png', '_orm.png',
                                                                       '_height.png'))]
    entries = {n: manifest_entry(n) for n in built}
    texts = []
    for path in (OUT / 'manifest.json', GAME_MANIFEST):
        doc = json.loads(path.read_text(encoding='utf-8'))
        doc['materials'].update(entries)
        text = json.dumps(doc, indent=2)
        with open(path, 'w', encoding='utf-8', newline='\n') as f:
            f.write(text)
        texts.append(text)
    if texts[0] != texts[1]:
        print('WARNING: the assets and game manifest copies differ outside the v3 entries', flush=True)
    print('manifests merged:', ', '.join(built), flush=True)


README_BEGIN = '<!-- v3-families:begin (written by _src/build_v3_families.py) -->'
README_END = '<!-- v3-families:end -->'


def readme():
    path = OUT / 'README.md'
    text = path.read_text(encoding='utf-8')
    rows = ['| `%s` | %s | %g | 0–%.4f |' % (n, f['use'], f['repeat_m'], f['height_range_m'])
            for n, f in FAM.items() if (OUT / (n + '_height.png')).exists()]
    block = '\n'.join([
        README_BEGIN, '## v3 families (abandoned, characterful)', '',
        'Thirteen extra families for Showhome v3: six wood families that differ in colour, board size and wear '
        '(decking, fence, cedar cladding, painted shed shiplap, rough sleeper timber, worn white paint) plus aged '
        'asphalt, weedy paving (identical joints to `paving_slabs`), an abandoned roof and weathered printed '
        'concrete (both reuse the exact height and normal of `roof_shingle_dark` / `printed_concrete_layers`), '
        'stained interior plaster, a worn oak floor and grimy floor squares. Same map conventions as above; board '
        'gaps, joints, fixings and checks are exact procedural structure; Krea2 Turbo raws (`_src/raw_v3/`, '
        'seeds and prompts in `_src/raw_v3/KREA_PROVENANCE_V3.json`) give the painted colour, each board sampling '
        'a strip from inside one painted plank. Order: run `build_v2.py` first (it rewrites `manifest.json` and '
        'this README), then `python assets/maps/showhome/textures/v2/_src/build_v3_families.py` (add '
        '`--gen-raws` first only if raws are missing), which merges these entries into both `manifest.json` '
        'copies (assets and game) and rewrites this section; `--sheet` renders the Blender preview '
        '`_preview/v3_families_sheet.png`; per-family wraps are `_preview/v3_families_wrap_<name>.png`.', '',
        '| Name | Use | Repeat m | Height range m |', '|---|---|---:|---:|', *rows, README_END])
    if README_BEGIN in text:
        pre = text[:text.index(README_BEGIN)]
        post = text[text.index(README_END) + len(README_END):]
        text = pre + block + post
    else:
        text = text.rstrip('\n') + '\n\n' + block + '\n'
    with open(path, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)


# ---------------------------------------------------------------------------------------------- Blender sheet
BLENDER = r'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe'
WALLS = {'wood_fence_boards', 'wood_cladding_cedar', 'wood_shed_shiplap', 'wood_painted_white_worn',
         'wood_rough_sleeper', 'printed_concrete_weathered', 'plaster_interior_stained'}
BLENDER_SCRIPT = r'''
import bpy, bmesh, json, math, sys
from mathutils import Vector
cfg = json.load(open(sys.argv[sys.argv.index('--') + 1]))
sc = bpy.context.scene
sc.render.engine = 'CYCLES'
sc.cycles.device = 'CPU'
sc.cycles.samples = cfg['samples']
sc.cycles.use_denoising = True
sc.render.resolution_x, sc.render.resolution_y = cfg['w'], cfg['h']
sc.render.resolution_percentage = 100
try:
    sc.view_settings.view_transform = 'Standard'
except TypeError:
    pass
sc.render.image_settings.file_format = 'PNG'

def clear():
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.images, bpy.data.lights, bpy.data.cameras):
        for d in list(coll):
            coll.remove(d)

def material(name, tex, rep):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    def img(path, data):
        n = nt.nodes.new('ShaderNodeTexImage')
        n.image = bpy.data.images.load(path)
        n.image.colorspace_settings.is_data = data
        return n
    a = img(tex + '.png', False)
    nm = img(tex + '_normal.png', True)
    orm = img(tex + '_orm.png', True)
    nt.links.new(a.outputs['Color'], bsdf.inputs['Base Color'])
    nmap = nt.nodes.new('ShaderNodeNormalMap')
    nt.links.new(nm.outputs['Color'], nmap.inputs['Color'])
    nt.links.new(nmap.outputs['Normal'], bsdf.inputs['Normal'])
    sep = nt.nodes.new('ShaderNodeSeparateColor')
    nt.links.new(orm.outputs['Color'], sep.inputs['Color'])
    nt.links.new(sep.outputs[1], bsdf.inputs['Roughness'])
    bsdf.inputs['Metallic'].default_value = 0.0
    return m

def box(sx, sy, sz, rep, mat, z0=0.0):
    """Box with metre UVs per face: U to the right seen from outside, V up (top face: U=x, V=y)."""
    me = bpy.data.meshes.new('b')
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:
        v.co = Vector((v.co.x * sx, v.co.y * sy, v.co.z * sz + sz / 2 + z0))
    uv = bm.loops.layers.uv.new('UVMap')
    for f in bm.faces:
        n = f.normal
        for l in f.loops:
            p = l.vert.co
            if abs(n.z) > .5:
                u, v = p.x, p.y * (1 if n.z > 0 else -1)
            elif abs(n.x) > .5:
                u, v = p.y * (1 if n.x > 0 else -1), p.z
            else:
                u, v = p.x * (-1 if n.y > 0 else 1), p.z
            l[uv].uv = (u / rep, v / rep)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new('box', me)
    sc.collection.objects.link(ob)
    me.materials.append(mat)
    return ob

def roof(rep, mat):
    me = bpy.data.meshes.new('r')
    bm = bmesh.new()
    w, run, rise = 2.2, 1.6, 1.1
    vs = [bm.verts.new(c) for c in [(-w / 2, -run / 2, 0), (w / 2, -run / 2, 0), (w / 2, run / 2, rise),
                                     (-w / 2, run / 2, rise)]]
    f = bm.faces.new(vs)
    uv = bm.loops.layers.uv.new('UVMap')
    slope = math.hypot(run, rise)
    for l in f.loops:
        p = l.vert.co
        l[uv].uv = (p.x / rep, (p.y + run / 2) / run * slope / rep)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new('roof', me)
    sc.collection.objects.link(ob)
    me.materials.append(mat)
    return ob

for job in cfg['jobs']:
    clear()
    world = bpy.data.worlds.new('w') if not bpy.data.worlds else bpy.data.worlds[0]
    sc.world = world
    world.use_nodes = True
    bg = next(n for n in world.node_tree.nodes if n.type == 'BACKGROUND')
    bg.inputs['Color'].default_value = (0.52, 0.6, 0.75, 1)
    bg.inputs['Strength'].default_value = 0.55
    sun = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN'))
    sun.data.energy = 3.6
    sun.data.color = (1.0, 0.93, 0.82)
    sun.data.angle = math.radians(1.5)
    az, el = math.radians(188), math.radians(54)
    to_sun = Vector((math.sin(az) * math.cos(el), math.cos(az) * math.cos(el), math.sin(el)))
    sun.rotation_euler = to_sun.to_track_quat('Z', 'Y').to_euler()
    sc.collection.objects.link(sun)
    gm = bpy.data.materials.new('ground')
    gm.use_nodes = True
    gb = next(n for n in gm.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    gb.inputs['Base Color'].default_value = (0.32, 0.3, 0.28, 1)
    gb.inputs['Roughness'].default_value = 0.9
    g = box(12, 12, .02, 1, gm, -.02)
    mat = material(job['name'], job['tex'], job['repeat'])
    if job['kind'] == 'wall':
        box(1.8, .5, 1.9, job['repeat'], mat)
        target, dist, elev = Vector((0, 0, .9)), 4.3, 16
    elif job['kind'] == 'roof':
        roof(job['repeat'], mat)
        target, dist, elev = Vector((0, 0, .55)), 4.6, 28
    else:
        box(2.6, 2.6, .12, job['repeat'], mat)
        target, dist, elev = Vector((0, 0, .1)), 4.6, 42
    cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam'))
    cam.data.lens = 50
    caz = math.radians(cfg['cam_az'])
    ce = math.radians(elev)
    cam.location = target + dist * Vector((math.sin(caz) * math.cos(ce), math.cos(caz) * math.cos(ce), math.sin(ce)))
    cam.rotation_euler = (target - cam.location).to_track_quat('-Z', 'Y').to_euler()
    sc.collection.objects.link(cam)
    sc.camera = cam
    sc.render.filepath = job['out']
    bpy.ops.render.render(write_still=True)
'''


def render_sheet(names):
    import subprocess
    import tempfile
    from PIL import ImageFont
    tmp = Path(tempfile.gettempdir()) / 'v3_families_sheet'
    tmp.mkdir(exist_ok=True)
    jobs = []
    for n in names:
        kind = 'roof' if n.startswith('roof') else ('wall' if n in WALLS else 'floor')
        jobs.append(dict(name=n, tex=str(OUT / n), repeat=FAM[n]['repeat_m'], kind=kind,
                         out=str(tmp / f'{n}.png')))
    cfg = dict(jobs=jobs, w=400, h=284, samples=48, cam_az=150)
    (tmp / 'cfg.json').write_text(json.dumps(cfg), encoding='utf-8')
    (tmp / 'sheet.py').write_text(BLENDER_SCRIPT, encoding='utf-8')
    subprocess.run([BLENDER, '-b', '--factory-startup', '-P', str(tmp / 'sheet.py'), '--', str(tmp / 'cfg.json')],
                   check=True, stdout=subprocess.DEVNULL)
    cols = 5
    tw, th, lab = 400, 284, 24
    rows = (len(names) + cols - 1) // cols
    sheet = Image.new('RGB', (cols * tw, rows * (th + lab) + 34), (28, 31, 35))
    d = ImageDraw.Draw(sheet)
    try:
        font = ImageFont.load_default(size=15)
        small = ImageFont.load_default(size=12)
    except TypeError:
        font = small = ImageFont.load_default()
    d.text((10, 8), 'Showhome v3 material families | Cycles, albedo + normal + ORM roughness | sun az 188 el 54 '
           'warm white | metre UVs at each family repeat', fill=(236, 227, 210), font=font)
    for i, n in enumerate(names):
        x, y = (i % cols) * tw, 34 + (i // cols) * (th + lab)
        sheet.paste(Image.open(tmp / f'{n}.png').convert('RGB'), (x, y + lab))
        f = FAM[n]
        d.text((x + 8, y + 4), n, fill=(240, 232, 214), font=font)
        d.text((x + tw - 8, y + 7), f"repeat {f['repeat_m']} m | relief {f['height_range_m'] * 1000:g} mm",
               fill=(170, 176, 182), font=small, anchor='ra')
    PREVIEW.mkdir(exist_ok=True)
    sheet.save(PREVIEW / 'v3_families_sheet.png', optimize=True)
    print('sheet', PREVIEW / 'v3_families_sheet.png', (PREVIEW / 'v3_families_sheet.png').stat().st_size, flush=True)


def main():
    names = [a for a in sys.argv[1:] if a in FAM] or list(FAM)
    if '--sheet' in sys.argv:
        render_sheet([n for n in FAM if (OUT / (n + '_height.png')).exists()])
        return
    if '--manifest-only' not in sys.argv:
        for n in names:
            build(n)
        validate(names)
    merge_manifests()
    readme()


if __name__ == '__main__':
    if '--gen-raws' in sys.argv:
        args = sys.argv[1:]
        flag = args[args.index('--gpu-flag') + 1] if '--gpu-flag' in args else None
        gen_raws(flag, [a for a in args if not a.startswith('--') and a != flag] or None)
    else:
        main()


