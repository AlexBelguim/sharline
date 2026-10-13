"""Turns the Krea2 sources (../_work/textures_src) into the fjord range's game textures (game/assets/maps/fjord_range/).

Run:  python process_textures.py [phase3]      (phase3: only the phase 3 surfaces and the procedural textures)
- Tiling surfaces: albedo (1024 px, a light vibrant grade) and a normal map from the albedo's luminance (tangent
  space, +Y up as glTF wants), both wrapping at the edges.
- fj_mountains (phase 2, retired: the far mountains are 3D now): the painted band, alpha from its skyline.
- fj_sky: the polar-night panorama turned to put its twilight glow on the suns' bearing (south, azimuth 190), with
  the planet as a thin crescent low over the fjord mouth (NE) and three small moons painted in from the hub's body
  art (art/briefs/ship_hub/planets/), then cut into Bevy's cube strip (1024 x 6144, faces +X,-X,+Y,-Y,+Z,-Z, as
  assets/maps/showhome/backdrop/sky/build_sky.py). No aurora here: the game draws it, animated.
- Phase 3 (DIRECTION_LOG 37): the new rock, snow, ice and facility surfaces from their picked seeds, made to wrap
  by a minimum-error cut across each axis (no mirror quilt, no ghosting); the lit window interior; and procedural textures:
  hazard stripes, the signs atlas (the kit's Barlow lettering, kit_props.SIGN_CELLS) and a soft steam plume.
"""
import json
import math
import os

import numpy as np
from PIL import Image, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
SRC = os.path.join(HERE, "..", "_work", "textures_src")
GAME = os.path.join(ROOT, "game", "assets", "maps", "fjord_range")
TEX = os.path.join(GAME, "textures")
SKY = os.path.join(GAME, "sky")
PLANETS = os.path.join(ROOT, "art", "briefs", "ship_hub", "planets")

# the phase 2 surfaces still in use (phase 3 replaced the snow, granite, ice, cream panel, graphite and concrete, and
# the painted mountain band: the far mountains are 3D now)
TILING = ["fj_gravel", "fj_deck", "fj_tunnel_ribbed", "fj_rubber", "fj_slate_floor", "fj_target_steel"]
# normal strength per texture (how much the luminance reads as relief)
STRENGTH = {"fj_snow_packed": 1.2, "fj_snow_drift": 1.6, "fj_granite": 3.0, "fj_ice": 0.8, "fj_gravel": 3.0,
            "fj_panel_cream": 1.5, "fj_metal_graphite": 0.8, "fj_deck": 2.5, "fj_concrete": 1.2,
            "fj_tunnel_ribbed": 3.0, "fj_rubber": 1.2, "fj_slate_floor": 1.4, "fj_target_steel": 1.2}
SATURATION = 1.08


def load(name):
    return Image.open(os.path.join(SRC, name + ".png")).convert("RGB")


def grade(img, sat=SATURATION):
    a = np.asarray(img, np.float32) / 255.0
    grey = a.mean(axis=2, keepdims=True)
    a = np.clip(grey + (a - grey) * sat, 0, 1)
    return Image.fromarray(np.uint8(a * 255 + 0.5))


def normal_map(img, strength):
    a = np.asarray(img.convert("L"), np.float32) / 255.0
    # a soft height: the luminance blurred a little, wrapping
    pad = np.pad(a, 8, mode="wrap")
    h = np.asarray(Image.fromarray(np.uint8(pad * 255)).filter(ImageFilter.GaussianBlur(1.5)), np.float32)[8:-8, 8:-8] / 255.0
    dx = (np.roll(h, -1, axis=1) - np.roll(h, 1, axis=1)) * 0.5 * strength * 8.0
    dy = (np.roll(h, -1, axis=0) - np.roll(h, 1, axis=0)) * 0.5 * strength * 8.0
    # image rows go down, tangent +Y goes up the texture
    n = np.stack([-dx, dy, np.ones_like(h)], axis=2)
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    return Image.fromarray(np.uint8((n * 0.5 + 0.5) * 255 + 0.5))


def surfaces():
    os.makedirs(TEX, exist_ok=True)
    for name in TILING:
        img = grade(load(name)).resize((1024, 1024), Image.LANCZOS)
        img.save(os.path.join(TEX, name + ".png"))
        normal_map(img, STRENGTH[name]).save(os.path.join(TEX, name + "_normal.png"))
        print("surface", name)


def mountains():
    img = load("fj_mountains").resize((2048, 512), Image.LANCZOS)
    a = np.asarray(img, np.float32) / 255.0
    h, w = a.shape[:2]
    # each row's sky colour: its median (the upper rows are mostly sky)
    row_sky = np.median(a, axis=1)
    dist = np.linalg.norm(a - row_sky[:, None, :], axis=2)
    lum = a.mean(axis=2)
    sky_lum = np.median(lum, axis=1)
    # the skyline: per column, the first row (from the top) that is clearly not sky ...
    tops = np.full(w, int(h * 0.62), np.int32)
    for x in range(w):
        col = (dist[:, x] > 0.07) | (lum[:, x] > sky_lum + 0.05)
        rows = np.nonzero(col[h // 20:])[0]
        if len(rows):
            tops[x] = min(rows[0] + h // 20, int(h * 0.62))
    # ... with stars and lone pixels filtered out (a running median across the columns)
    k = 25
    padded = np.concatenate([tops[-k:], tops, tops[:k]])
    tops = np.array([int(np.median(padded[i: i + 2 * k + 1])) for i in range(w)])
    alpha = (np.arange(h)[:, None] >= tops[None, :] - 1).astype(np.float32)
    alpha = np.asarray(Image.fromarray(np.uint8(alpha * 255)).filter(ImageFilter.GaussianBlur(1.0)), np.float32) / 255.0
    rgba = np.dstack([a, alpha])
    Image.fromarray(np.uint8(rgba * 255 + 0.5), "RGBA").save(os.path.join(TEX, "fj_mountains.png"))
    print("mountains band", w, h)


# ------------------------------------------------------------------------------------------------ sky
# Polar night: the twin suns stay below the horizon. They sit under the planet's side of the sky (north-east, over
# the fjord mouth), so the planet shows a thin lit crescent above the twilight glow (DIRECTION_LOG 36: deep night,
# a small or crescent planet).
SUNS_AZ = 80.0
SUNS_EL = -6.0
# body: (art file, azimuth, elevation, angular diameter deg, lit fraction (1 = full), brightness)
BODIES = [
    ("02_planet_earthlike.jpg", 45.0, 12.0, 11.0, 0.16, 1.0),
    ("06_moon_range.jpg", 300.0, 30.0, 2.6, 1.0, 0.75),
    ("03_moon_ocean.jpg", 112.0, 38.0, 3.4, 1.0, 0.75),
    ("05_moon_desert.jpg", 168.0, 22.0, 3.0, 1.0, 0.8),
]


def disc_rgba(path, size):
    """The body art (a sphere on black) as a square RGBA disc."""
    img = Image.open(path).convert("RGB")
    w, h = img.size
    s = min(w, h)
    img = img.crop(((w - s) // 2, (h - s) // 2, (w + s) // 2, (h + s) // 2)).resize((size, size), Image.LANCZOS)
    a = np.asarray(img, np.float32) / 255.0
    # the sphere: everything brighter than the black backdrop, closed and softened
    mask = (a.max(axis=2) > 0.06).astype(np.float32)
    yy, xx = np.mgrid[0:size, 0:size]
    r = np.hypot(xx - size / 2 + 0.5, yy - size / 2 + 0.5) / (size / 2)
    mask = np.maximum(mask, (r < 0.9).astype(np.float32)) * (r < 0.985)
    return a, mask, r


def sky():
    # Krea2 paints the sky as seen above a horizon (its glow along the bottom edge): it becomes the upper hemisphere,
    # zenith at the top row, the horizon at the bottom row.
    top = np.asarray(load("fj_sky").resize((4096, 1024), Image.LANCZOS), np.float32) / 255.0
    a = np.concatenate([top, np.repeat(top[-1:], 1024, axis=0)], axis=0)
    h, w = a.shape[:2]
    # turn the panorama so its brightest horizon stretch (the painted twilight) sits on the suns' bearing
    band = a[int(h * 0.44): int(h * 0.5)].mean(axis=(0, 2))
    band = np.convolve(np.concatenate([band, band[:256]]), np.ones(256) / 256, mode="valid")[:w]
    glow_u = (np.argmax(band) + 128) / w
    want_u = 0.5 + math.radians(SUNS_AZ) / (2 * math.pi)
    a = np.roll(a, int(round((want_u - glow_u) * w)) % w, axis=1)
    # periodic seam blend (as build_sky.py)
    b = 128
    seam = (a[:, :b] + a[:, -b:][:, ::-1]) * 0.5
    f = np.linspace(1, 0, b, dtype=np.float32)[None, :, None]
    a[:, :b] = a[:, :b] * (1 - f) + seam * f
    a[:, -b:] = a[:, -b:] * (1 - f[:, ::-1]) + seam[:, ::-1] * f[:, ::-1]
    # the lower hemisphere: the horizon's own colour, darkening downward (it hides behind the far mountains)
    horizon = h // 2
    hcol = a[horizon - 80: horizon - 60].mean(axis=(0, 1))
    for row in range(horizon, h):
        t = min(1.0, (row - horizon) / (h * 0.08))
        a[row] = hcol * (1 - 0.6 * t)
    # zenith cap
    cap = a[0].mean(axis=0)
    for row in range(48):
        t = row / 48
        t = t * t * (3 - 2 * t)
        a[row] = cap * (1 - t) + a[row] * t
    # the bodies
    lon = (np.arange(w, dtype=np.float32) + 0.5) / w * 2 * math.pi - math.pi
    lat = math.pi / 2 - (np.arange(h, dtype=np.float32) + 0.5) / h * math.pi
    LON, LAT = np.meshgrid(lon, lat)
    dirs = np.stack([np.cos(LAT) * np.sin(LON), np.sin(LAT), -np.cos(LAT) * np.cos(LON)], axis=2)  # x east, y up, -z north
    sun_dir = np.array([math.cos(math.radians(SUNS_EL)) * math.sin(math.radians(SUNS_AZ)), math.sin(math.radians(SUNS_EL)),
                        -math.cos(math.radians(SUNS_EL)) * math.cos(math.radians(SUNS_AZ))], np.float32)
    for art, az, el, dia, lit, bright in BODIES:
        az_r, el_r = math.radians(az), math.radians(el)
        c = np.array([math.cos(el_r) * math.sin(az_r), math.sin(el_r), -math.cos(el_r) * math.cos(az_r)], np.float32)
        east = np.cross(np.array([0, 1, 0], np.float32), -c)
        east /= np.linalg.norm(east)
        up = np.cross(-c, east)
        up /= np.linalg.norm(up)
        rad = math.radians(dia / 2)
        cosang = dirs @ c
        sel = cosang > math.cos(rad * 1.25)
        if not sel.any():
            continue
        d = dirs[sel]
        px = (d @ east) / (d @ c) / math.tan(rad)
        py = (d @ up) / (d @ c) / math.tan(rad)
        size = 512
        rgb, mask, _ = disc_rgba(os.path.join(PLANETS, art), size)
        ix = np.clip(((px * 0.5 + 0.5) * (size - 1)).round().astype(int), 0, size - 1)
        iy = np.clip(((-py * 0.5 + 0.5) * (size - 1)).round().astype(int), 0, size - 1)
        inside = (px * px + py * py) <= 1.0
        col = rgb[iy, ix]
        m = mask[iy, ix] * inside
        # light: the sphere's normal against the suns' direction (a crescent for the planet), a faint night side
        nz = np.sqrt(np.clip(1 - px * px - py * py, 0, 1))
        normal = (px[:, None] * east + py[:, None] * up - nz[:, None] * c)
        light = np.clip(normal @ sun_dir, 0, 1)
        if lit >= 1.0:
            shade = np.full_like(light, 0.85)
        else:
            shade = np.clip(light * 2.4, 0, 1) * 0.96 + 0.04
        out = col * shade[:, None] * bright
        # the planet's atmosphere: a thin blue rim brightest on the lit limb
        rim = np.clip((np.sqrt(px * px + py * py) - 0.9) / 0.1, 0, 1) * (1 - np.clip((np.sqrt(px * px + py * py) - 1.0) / 0.12, 0, 1))
        if lit < 1.0:
            rim_col = np.array([0.45, 0.75, 1.0], np.float32) * (0.06 + 0.94 * np.clip(light * 3, 0, 1))[:, None]
            halo = rim[:, None] * rim_col
        else:
            halo = 0.0
        base = a[sel]
        a[sel] = base * (1 - m[:, None]) + out * m[:, None] + halo
    a = np.clip(a, 0, 1)
    os.makedirs(SKY, exist_ok=True)
    Image.fromarray(np.uint8(a * 255 + 0.5)).save(os.path.join(SRC, "fj_sky_equirect.png"))
    faces = cube(a, 1024)
    strip = Image.new("RGB", (1024, 6144))
    for i, face in enumerate(faces):
        strip.paste(face, (0, i * 1024))
    strip.save(os.path.join(SKY, "sky_cube_strip.png"))
    with open(os.path.join(SKY, "PROMPT.md"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("# Fjord range night sky\n\nKrea2 (tools/comfy_gen.py, no LoRA), prompt and seed in "
                 "assets/maps/fjord_range/src/gen_textures.py (`fj_sky`); bodies painted in by process_textures.py "
                 "from art/briefs/ship_hub/planets/: " + json.dumps(BODIES) + ".\n\nStrip: 1024 x 6144, faces +X,-X,+Y,"
                 "-Y,+Z,-Z (glTF / Bevy, +X east, -Z north), as assets/maps/showhome/backdrop/sky/build_sky.py. The "
                 "panorama's centre (U .5) is north. The aurora is not in it: the game animates it.\n")
    print("sky strip")


def sample(a, u, v):
    h, w = a.shape[:2]
    xx = (u * w - 0.5) % w
    yy = np.clip(v * h - 0.5, 0, h - 1)
    x0 = np.floor(xx).astype(np.int32)
    y0 = np.floor(yy).astype(np.int32)
    fx = (xx - x0)[..., None]
    fy = (yy - y0)[..., None]
    x1 = (x0 + 1) % w
    y1 = np.minimum(y0 + 1, h - 1)
    return a[y0, x0] * (1 - fx) * (1 - fy) + a[y0, x1] * fx * (1 - fy) + a[y1, x0] * (1 - fx) * fy + a[y1, x1] * fx * fy


def cube(a, size):
    t = (np.arange(size, dtype=np.float32) + 0.5) / size * 2 - 1
    u, v = np.meshgrid(t, t)
    one = np.ones_like(u)
    vectors = [(one, -v, -u), (-one, -v, u), (u, one, v), (u, -one, -v), (u, -v, one), (-u, -v, -one)]
    faces = []
    for x, y, z in vectors:
        length = np.sqrt(x * x + y * y + z * z)
        longitude = np.arctan2(x, -z)
        latitude = np.arcsin(y / length)
        colour = sample(a, 0.5 + longitude / (2 * np.pi), 0.5 - latitude / np.pi)
        faces.append(Image.fromarray(np.uint8(np.clip(colour, 0, 1) * 255 + 0.5), "RGB"))
    return faces


def holo_grid():
    """A small emissive holo texture (teal grid and scanlines on transparent) for boards and consoles."""
    s = 256
    yy, xx = np.mgrid[0:s, 0:s]
    grid = ((xx % 32) < 2) | ((yy % 32) < 2)
    scan = (yy % 4) < 2
    a = np.zeros((s, s, 4), np.float32)
    a[..., 0], a[..., 1], a[..., 2] = 0.25, 0.95, 0.88
    a[..., 3] = 0.25 + 0.55 * grid + 0.1 * scan
    edge = (xx < 4) | (yy < 4) | (xx > s - 5) | (yy > s - 5)
    a[..., 3] = np.where(edge, 1.0, a[..., 3])
    Image.fromarray(np.uint8(np.clip(a, 0, 1) * 255 + 0.5), "RGBA").save(os.path.join(TEX, "fj_holo_grid.png"))


def aurora():
    """The aurora's curtain (the game scrolls it): RGBA, tiling across, green at the foot, violet crowns."""
    w, h = 1024, 256
    rng = np.random.default_rng(36)
    x = np.arange(w)
    rays = np.zeros(w, np.float32)
    for k in range(1, 40):
        rays += rng.random() * np.sin(2 * np.pi * (k * x / w + rng.random())) / k ** 0.6
    rays = (rays - rays.min()) / (rays.max() - rays.min())
    rays = rays ** 2.2
    v = np.linspace(1, 0, h, dtype=np.float32)[:, None]  # 0 at the foot (bottom row), 1 at the top
    foot = np.clip(v / 0.08, 0, 1)
    fade = np.clip((1 - v) / 0.75, 0, 1) ** 1.5
    alpha = foot * fade * (0.35 + 0.65 * rays[None, :])
    green = np.array([0.18, 1.0, 0.62], np.float32)
    teal = np.array([0.15, 0.85, 0.95], np.float32)
    violet = np.array([0.62, 0.32, 1.0], np.float32)
    t = np.clip(v / 0.55, 0, 1)[..., None]
    col = green * (1 - t) + teal * t
    t2 = np.clip((v - 0.55) / 0.45, 0, 1)[..., None]
    col = col * (1 - t2) + violet * t2
    img = np.concatenate([col * np.ones((h, w, 1), np.float32), alpha[..., None] * np.ones((h, w, 1), np.float32)], axis=2)
    Image.fromarray(np.uint8(np.clip(img, 0, 1) * 255 + 0.5), "RGBA").save(os.path.join(SKY, "aurora.png"))
    print("aurora curtain")


# ------------------------------------------------------------------------------------------------ phase 3
# name: (source tag (the picked seed), normal strength, how much of the large-scale shading to flatten, saturation,
# the flattening's scale (a fraction of the texture: the light and dark wider than that go))
PHASE3 = {
    "fj_rock2": ("fj_rock2@2", 2.6, 0.55, 1.05, 1 / 6),
    # the snow keeps only its fine grain and glints: its soft shading comes from the kit's vertex colours and the
    # light, so no repeat shows even across the field
    "fj_snow2": ("fj_snow2@2", 1.2, 1.0, 1.0, 1 / 24),
    "fj_ice2": ("fj_ice2@2", 0.8, 0.6, 1.05, 1 / 6),
    "fj_cream2": ("fj_cream2@0", 0.5, 0.8, 1.0, 1 / 6),
    "fj_graphite2": ("fj_graphite2@0", 0.6, 0.7, 1.0, 1 / 6),
    "fj_concrete2": ("fj_concrete2@0", 0.8, 0.7, 1.0, 1 / 6),
    "fj_fabric": ("fj_fabric", 2.0, 1.0, 1.0, 1 / 24),  # the weave only (its folds would show the cut)
}


# a texture's average colour after flattening (the snow whiter than Krea2 paints it; the vertex colours shade it)
# (the rock a little lighter than painted: under the deep night's faint light it read too dark in the game)
TARGET_MEAN = {"fj_snow2": (0.9, 0.93, 0.97), "fj_rock2": (0.4, 0.46, 0.54)}


def picked(name):
    """The source picked for a phase 3 texture (gen_textures.PICK overrides the default seed)."""
    try:
        import gen_textures
        tag = gen_textures.PICK.get(name)
    except Exception:
        tag = None
    return tag or PHASE3[name][0]


def flatten(a, amount, sigma=None):
    """Take `amount` of the large-scale light and dark out (it shows as a repeat when the texture tiles)."""
    h, w = a.shape[:2]
    sigma = sigma or w / 6
    pad = int(sigma * 2)
    big = np.pad(a, ((pad, pad), (pad, pad), (0, 0)), mode="wrap")
    img = Image.fromarray(np.uint8(np.clip(big, 0, 1) * 255 + 0.5))
    blur = np.asarray(img.filter(ImageFilter.GaussianBlur(sigma)), np.float32)[pad:-pad, pad:-pad] / 255.0
    mean = a.mean(axis=(0, 1), keepdims=True)
    return np.clip(a - amount * (blur - mean), 0, 1)


def _min_cut(err):
    """The cheapest top-to-bottom path through an error strip (rows x columns), one column step at most a row. It
    ends where it starts, so the cut itself wraps (the other axis's wrap stays intact)."""
    h, o = err.shape
    best = None
    for p0 in range(4, o - 4, max(1, o // 24)):
        cost = np.full(o, np.inf)
        cost[p0] = err[0, p0]
        back = np.zeros((h, o), np.int64)
        for y in range(1, h):
            cand = np.vstack([np.r_[np.inf, cost[:-1]], cost, np.r_[cost[1:], np.inf]])
            k = np.argmin(cand, axis=0)
            cost = cand[k, np.arange(o)] + err[y]
            back[y] = k - 1
        if best is None or cost[p0] < best[0]:
            path = np.zeros(h, np.int64)
            path[-1] = p0
            for y in range(h - 1, 0, -1):
                path[y - 1] = path[y] + back[y, path[y]]
            best = (cost[p0], path)
    return best[1]


def _wrap_x(a, overlap, feather=3.0):
    """Make the image wrap across x: its last `overlap` columns are laid over its first ones and cut along the seam
    where the two agree best (image quilting's minimum-error boundary), lightly feathered. Width - overlap out."""
    h, w = a.shape[:2]
    keep = w - overlap
    left, right = a[:, :overlap], a[:, keep:]
    err = ((left - right) ** 2).sum(axis=2)
    # keep the cut off the strip's very edges (there one side has no room to fade)
    edge = np.minimum(np.arange(overlap), overlap - 1 - np.arange(overlap))
    err = err + 0.02 * np.clip(1.0 - edge / 6.0, 0, 1)[None, :]
    path = _min_cut(err)
    cols = np.arange(overlap)[None, :]
    t = np.clip((cols - path[:, None]) / feather + 0.5, 0.0, 1.0)  # 0 left of the cut (the right strip), 1 after
    out = a[:, :keep].copy()
    out[:, :overlap] = right * (1 - t[..., None]) + left * t[..., None]
    return out


def seamless(a, overlap_frac=0.16):
    """Wrap without mirroring and without ghosting: a minimum-error cut across each axis (the generated image is a
    little bigger than the tile; the cut eats the overlap)."""
    o = int(a.shape[1] * overlap_frac)
    b = _wrap_x(a, o)
    c = _wrap_x(np.transpose(b, (1, 0, 2)), int(b.shape[0] * overlap_frac))
    return np.transpose(c, (1, 0, 2))


def surfaces_phase3():
    os.makedirs(TEX, exist_ok=True)
    for name, (_, strength, flat, sat, scale) in PHASE3.items():
        tag = picked(name)
        path = os.path.join(SRC, tag + ".png")
        if not os.path.exists(path):
            print("phase 3: no source for", name, "yet")
            continue
        img = Image.open(path).convert("RGB").resize((1024, 1024), Image.LANCZOS)
        a = np.asarray(grade(img, sat), np.float32) / 255.0
        a = seamless(flatten(a, flat, 1024 * scale))
        if name in TARGET_MEAN:
            a = np.clip(a * (np.array(TARGET_MEAN[name]) / a.mean(axis=(0, 1))), 0, 1)
        out = Image.fromarray(np.uint8(a * 255 + 0.5)).resize((1024, 1024), Image.LANCZOS)
        out.save(os.path.join(TEX, name + ".png"))
        normal_map(out, strength).save(os.path.join(TEX, name + "_normal.png"))
        print("phase 3 surface", name, "from", tag)
    # the lit interiors behind the windows (not tiling): both rooms side by side, each cropped inside the window frame
    # Krea2 painted round it anyway; a window's UVs pick a slice of one of them
    rooms = []
    for tag in ("fj_window_interior@0", "fj_window_interior@1"):
        path = os.path.join(SRC, tag + ".png")
        if os.path.exists(path):
            img = Image.open(path).convert("RGB")
            w, h = img.size
            img = img.crop((int(w * 0.09), int(h * 0.15), int(w * 0.91), int(h * 0.85))).resize((1024, 512), Image.LANCZOS)
            a = np.asarray(img, np.float32) / 255.0
            # warmer and a little brighter: it is the light source seen through the glass
            rooms.append(np.clip(a * np.array([1.12, 1.0, 0.86]) * 1.1, 0, 1))
    if len(rooms) == 2:
        atlas = np.concatenate(rooms, axis=1)
        Image.fromarray(np.uint8(atlas * 255 + 0.5)).save(os.path.join(TEX, "fj_window_interior.png"))
        print("phase 3 window interiors (2 rooms)")


def hazard():
    """Amber and graphite diagonal stripes, slightly worn (hand-painted look)."""
    s = 256
    yy, xx = np.mgrid[0:s, 0:s].astype(np.float32)
    band = ((xx + yy) % 128) < 64
    amber = np.array([0.92, 0.55, 0.12], np.float32)
    dark = np.array([0.09, 0.1, 0.12], np.float32)
    a = np.where(band[..., None], amber, dark)
    rng = np.random.default_rng(5)
    wear = np.asarray(Image.fromarray(np.uint8(rng.uniform(0, 255, (32, 32)))).resize((s, s), Image.BICUBIC),
                      np.float32) / 255.0
    a = a * (0.88 + 0.12 * wear[..., None])
    Image.fromarray(np.uint8(np.clip(a, 0, 1) * 255 + 0.5)).save(os.path.join(TEX, "fj_hazard.png"))
    print("hazard stripes")


def signs():
    """The signs atlas: 4 x 8 cells of 512 x 128, white-teal lettering on a faint teal plate (alpha), in the kit's
    order (kit_props.SIGN_CELLS)."""
    import sys
    sys.path.insert(0, HERE)
    from PIL import ImageDraw, ImageFont
    cells = kit_sign_cells()
    cw, ch, cols, rows = 512, 128, 4, 8
    img = Image.new("RGBA", (cw * cols, ch * rows), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    font_path = os.path.join(ROOT, "game", "assets", "fonts", "BarlowCondensed-SemiBold.ttf")
    for i, text in enumerate(cells):
        c, r = i % cols, i // cols
        x0, y0 = c * cw, r * ch
        numeric = text.replace(" ", "").isdigit()
        # the plate: faint teal, a brighter frame, a corner notch
        d.rectangle([x0 + 4, y0 + 4, x0 + cw - 5, y0 + ch - 5], fill=(20, 120, 115, 70), outline=(60, 240, 225, 230),
                    width=4)
        d.polygon([(x0 + cw - 40, y0 + 4), (x0 + cw - 5, y0 + 4), (x0 + cw - 5, y0 + 39)], fill=(60, 240, 225, 230))
        size = 96 if numeric else (78 if len(text) <= 12 else 62)
        font = ImageFont.truetype(font_path, size)
        while d.textlength(text, font=font) > cw - 60 and size > 30:
            size -= 4
            font = ImageFont.truetype(font_path, size)
        tw = d.textlength(text, font=font)
        d.text((x0 + (cw - tw) / 2, y0 + ch / 2), text, font=font, fill=(235, 255, 252, 255), anchor="lm")
    img.save(os.path.join(TEX, "fj_signs.png"))
    print("signs atlas", len(cells))


def kit_sign_cells():
    import ast
    src = open(os.path.join(HERE, "kit_props.py"), encoding="utf-8").read()
    start = src.index("SIGN_CELLS = [")
    end = src.index("]", start)
    return ast.literal_eval(src[start + len("SIGN_CELLS = "): end + 1])


def steam_plume():
    """A soft steam plume (RGBA): white, its alpha fading up and to the sides, a little wispy."""
    w, h = 128, 256
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    v = 1.0 - yy / (h - 1)  # 0 at the top row, 1 at the bottom (the vent)
    u = (xx + 0.5) / w - 0.5
    rng = np.random.default_rng(9)
    n = np.asarray(Image.fromarray(np.uint8(rng.uniform(0, 255, (16, 8)))).resize((w, h), Image.BICUBIC),
                   np.float32) / 255.0
    width = 0.18 + 0.3 * (1 - v)
    side = np.clip(1.0 - (np.abs(u) / width) ** 2, 0, 1)
    alpha = side * (v ** 0.8) * (0.55 + 0.45 * n) * 0.55
    a = np.dstack([np.full((h, w), 0.92), np.full((h, w), 0.95), np.ones((h, w)), alpha])
    Image.fromarray(np.uint8(np.clip(a, 0, 1) * 255 + 0.5), "RGBA").transpose(Image.FLIP_TOP_BOTTOM).save(
        os.path.join(TEX, "fj_steam.png"))
    print("steam plume")


def procedural():
    hazard()
    signs()
    steam_plume()


if __name__ == "__main__":
    import sys
    if sys.argv[1:] == ["phase3"]:
        surfaces_phase3()
        procedural()
    else:
        surfaces()
        os.makedirs(SKY, exist_ok=True)
        sky()
        holo_grid()
        aurora()
        surfaces_phase3()
        procedural()
