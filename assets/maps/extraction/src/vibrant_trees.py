"""The tree kit's VIBRANT textures (DIRECTION_LOG 31, the TEXTURE STYLE switch): painted leaf clumps per species and
clean painted bark, in the look of the Showhome hedges and the concept art (soft round masses painted with a few big
strokes, warm light on top, cool shade below, saturated greens).

    python vibrant_trees.py gen [name ...] [--force]     Krea2 raws (local ComfyUI; claims the shared GPU flag)
    python vibrant_trees.py build                         the game textures and a preview

`gen` writes art/briefs/style_pass/krea_raw/trees/<name>_s<seed>.jpg (+ KREA_PROVENANCE.json). `build` writes, into
game/assets/maps/extraction/textures_vibrant/ (same names and sizes as the originals, which never change):
- tree_leaves.png (2048 x 2048, 4 x 4 cells of 512 px, the cells paint_leaves.py gives each species: 0-2 oak, 3-4
  birch, 5-6 poplar, 7-9 pine, 10-11 apple, 12 apple with fruit, 13 hawthorn with haws, 14-15 hazel) and
  tree_leaves_normal.png: whole painted clumps cut from the raws (as assets/fx/foliage/build_atlas.py cuts the hedge
  cards), each brought to its species' colour with its painted light and hue kept, red fruit untouched;
- tree_atlas.png: the bark strips (oak, poplar, birch, pine, apple, shrub, canopy core, beech) from tileable-across
  Krea2 bark, and the leaf quadrant from the new sheet (the needles quadrant is the graded copy's);
and renders/tree_leaves_atlas_vibrant.jpg. The vibrant crowns themselves are `build_tree_kit.py -- --vibrant`.
"""
import json
import os
import sys
import time
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
RAW = ROOT / "art" / "briefs" / "style_pass" / "krea_raw" / "trees"
GAME = ROOT / "game" / "assets" / "maps" / "extraction"
OUT = GAME / "textures_vibrant"
RENDERS = HERE.parent / "renders"
FLAG = Path(os.environ.get("GPU_FLAG", "C:/Users/alexw/AppData/Local/Temp/claude/F--git-val-etf/"
                           "2097aa01-5216-40bf-b3f2-abfa2a86e2fa/scratchpad/slots/gpu_busy"))
sys.path.insert(0, str(ROOT / "assets" / "fx" / "foliage"))
from build_atlas import blobs, bleed, cut, fit, key_sheet, linear_to_srgb, luminance, srgb_to_linear  # noqa: E402

LEAF_TAIL = ("stylized hand-painted game asset, soft painterly brushwork like a modern animated film, bright saturated "
             "colourful palette, flat even lighting, no cast shadows, plain flat white background, nothing touches "
             "the edges")
SHEET = ("a sheet of nine separate soft rounded clumps of {what} arranged in a loose three by three grid with white "
         "space between them, each clump a dense round puffy mass painted with a few big soft brush strokes, no "
         "individual leaves except a few {edge} along its soft bumpy outline, {colour}, {tail}")
LEAVES = {
    "oak": dict(what="oak tree foliage", edge="small lobed oak leaf shapes",
                colour="rich saturated leaf green with warm golden yellow-green light on the upper strokes and cool "
                       "deep green lower down"),
    "birch": dict(what="birch tree foliage", edge="tiny pointed leaf shapes",
                  colour="fresh light yellow-green with warm lemon light on the upper strokes and soft green lower "
                         "down"),
    "poplar": dict(what="poplar tree foliage, each clump a little taller than wide", edge="small round leaf shapes",
                   colour="vivid mid green with a few cool silvery mint strokes and warm light on top"),
    "pine": dict(what="stylized pine tree needles", edge="short soft needle tufts",
                 colour="deep teal blue-green with fresh light green tips on the upper strokes"),
    "apple": dict(what="apple tree foliage", edge="small oval leaf shapes",
                  colour="bright fresh green with warm yellow-green light on the upper strokes and deeper green lower "
                         "down"),
    "apple_fruit": dict(what="apple tree foliage, each clump with two or three small shiny bright red apples on it",
                        edge="small oval leaf shapes",
                        colour="bright fresh green with warm light on top, the apples cherry red"),
    "hawthorn": dict(what="hawthorn shrub foliage, each clump dotted with small bunches of bright red berries",
                     edge="small deeply lobed leaf shapes",
                     colour="deep saturated green with warm light on top, the berries vivid red"),
    "hazel": dict(what="hazel shrub foliage", edge="broad round leaf shapes",
                  colour="bright fresh spring green with warm yellow light on the upper strokes"),
}
BARK_TAIL = ("stylized hand-painted game texture, clean simple painterly shapes, smooth soft gradients, bright "
             "saturated colourful palette like a modern animated film, evenly lit, flat diffuse lighting, no cast "
             "shadows, fills the whole frame, no borders, no frame, no objects, no text")
BARK = {
    "oak": "Flat front view of oak tree bark filling the frame, long broad smooth vertical bark plates with soft "
           "rounded grooves between them, warm chocolate and cocoa brown with soft caramel light on the plates",
    "poplar": "Flat front view of poplar tree bark filling the frame, smooth pale warm grey bark with a faint olive "
              "tint and a few soft dark diamond-shaped marks",
    "birch": "Flat front view of birch tree bark filling the frame, smooth creamy white bark with a few bold dark "
             "charcoal horizontal marks and soft pale grey shading",
    "pine": "Flat front view of scots pine bark filling the frame, long smooth vertical plates of warm terracotta "
            "and orange brown with soft darker brown grooves between them",
    "apple": "Flat front view of old apple tree bark filling the frame, smooth warm grey brown bark with soft "
             "rounded vertical cracks",
    "shrub": "Flat front view of hazel shrub stem bark filling the frame, smooth warm reddish grey brown bark with "
             "faint vertical streaks and a few small pale dots",
    "beech": "Flat front view of beech tree bark filling the frame, very smooth soft blue grey bark with faint "
             "lighter mottling",
}
SEEDS = {"leaves": (31, 47), "bark": (61,)}

# cells: species per cell (paint_leaves.py CELLS), and the species' colour (sRGB mean of a card)
CELLS = ["oak", "oak", "oak", "birch", "birch", "poplar", "poplar", "pine", "pine", "pine", "apple", "apple",
         "apple_fruit", "hawthorn", "hazel", "hazel"]
COLOUR = {"oak": (84, 148, 50), "birch": (150, 188, 62), "poplar": (92, 158, 80), "pine": (50, 118, 86),
          "apple": (100, 162, 58), "apple_fruit": (100, 162, 58), "hawthorn": (72, 128, 50), "hazel": (122, 174, 58)}
# bark strips, left to right in the atlas's bottom half (make_textures.py tree_atlas); 6 is the canopy core
STRIPS = ["oak", "poplar", "birch", "pine", "apple", "shrub", None, "beech"]


def jobs(names):
    out = []
    for name, spec in LEAVES.items():
        prompt = SHEET.format(tail=LEAF_TAIL, **spec)
        out += [(f"leaf_{name}", seed, prompt, 1024, 1024) for seed in SEEDS["leaves"]]
    for name, text in BARK.items():
        out += [(f"bark_{name}", seed, f"{text}, {BARK_TAIL}", 512, 1024) for seed in SEEDS["bark"]]
    return [j for j in out if not names or j[0] in names or j[0].split("_", 1)[1] in names]


def gen(names, force):
    sys.path.insert(0, str(ROOT / "tools"))
    import comfy_gen
    RAW.mkdir(parents=True, exist_ok=True)
    prov_path = RAW / "KREA_PROVENANCE.json"
    prov = json.loads(prov_path.read_text(encoding="utf-8")) if prov_path.exists() else {}
    me = f"vibrant trees {os.getpid()} {time.ctime()}"
    while True:
        try:
            with open(FLAG, "x") as f:  # atomic claim (noclobber)
                f.write(me + "\n")
            break
        except FileExistsError:
            print("GPU busy:", FLAG.read_text().strip(), flush=True)
            time.sleep(10)
    try:
        for name, seed, prompt, w, h in jobs(names):
            out = RAW / f"{name}_s{seed}.jpg"
            if out.exists() and not force:
                continue
            t0 = time.time()
            tmp = RAW / f"{name}_s{seed}.tmp.png"
            comfy_gen.generate(prompt, str(tmp), w, h, seed, 8, tileable=False)
            Image.open(tmp).convert("RGB").save(out, quality=95)
            tmp.unlink()
            prov[out.name] = dict(seed=seed, prompt=prompt, model="krea2_turbo_fp8_scaled.safetensors", steps=8,
                                  cfg=1.0, sampler="euler/simple", loras=[], workflow="tools/comfy_gen.py text-to-image",
                                  size=[w, h], secs=round(time.time() - t0, 1))
            prov_path.write_text(json.dumps(prov, indent=2) + "\n", encoding="utf-8")
            print("RAW", out.name, prov[out.name]["secs"], flush=True)
    finally:
        if FLAG.exists() and FLAG.read_text().strip() == me:
            FLAG.unlink()
            print("GPU flag released", flush=True)


# ------------------------------------------------------------------ build
def roundness(a):
    """How round and solid a clump is: its area over the area of the circle around it (1 = a disc)."""
    m = a > 0.5
    ys, xs = np.nonzero(m)
    if len(xs) < 50:
        return 0.0
    cy, cx = ys.mean(), xs.mean()
    r = np.sqrt(((ys - cy) ** 2 + (xs - cx) ** 2).max())
    return float(m.sum() / (np.pi * r * r))


def fruit_mask(rgb):
    """Red fruit and berries (kept out of the recolour)."""
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    return (r > 0.35) & (r > g * 1.45) & (r > b * 1.45)


def recolour(rgb, a, target_srgb, contrast=0.9, chroma_keep=0.8):
    """build_atlas.recolour (the card's mean onto the species colour, its painted value and hue partly kept), with
    the fruit left as painted (a little richer)."""
    lin = srgb_to_linear(rgb)
    fruit = fruit_mask(rgb) & (a > 0.5)
    w = (a * ~fruit)[..., None]
    mean = (lin * w).sum((0, 1)) / max(w.sum(), 1e-6)
    y = luminance(lin)
    ym = luminance(mean[None, None, :])[0, 0]
    rel_y = 1.0 + (y / max(ym, 1e-6) - 1.0) * contrast
    chroma = lin / np.maximum(y[..., None], 1e-6)
    target = srgb_to_linear(np.array(target_srgb) / 255.0)
    t_y = luminance(target[None, None, :])[0, 0]
    out_chroma = (target / t_y) * (1.0 + (chroma / (mean / max(ym, 1e-6)) - 1.0) * chroma_keep)
    out = linear_to_srgb(np.clip(out_chroma * (t_y * rel_y)[..., None], 0.0, 1.0))
    return np.where(fruit[..., None], np.clip(rgb * [1.08, 0.95, 0.95], 0, 1), out)


def clumps(species):
    """The species' clumps from its raws, roundest and biggest first, each (name, rgb, alpha)."""
    found = []
    for p in sorted(RAW.glob(f"leaf_{species}_s*.jpg")):
        fg, alpha = key_sheet(str(p))
        lab, blob_list = blobs(alpha, 6000)
        for area, sl, idx in blob_list:
            rgb, a = cut(fg, alpha, lab, sl, idx, margin=8)
            h, w = a.shape
            if min(h, w) < 80 or max(h, w) / min(h, w) > 1.6:
                continue
            found.append((roundness(a) * np.sqrt(area), p.name, rgb, a))
    found.sort(key=lambda t: -t[0])
    return [(name, rgb, a) for _, name, rgb, a in found]


def normal_map(rgba, cell_px):
    """build_atlas.normal_map for big cells: a dome from each card's alpha (over a cell's tenth) plus stroke relief."""
    a = rgba[..., 3]
    inside = a > 0.5
    dome = np.sqrt(np.clip(ndimage.distance_transform_edt(inside) / (cell_px * 0.16), 0, 1))
    detail = ndimage.gaussian_filter(luminance(srgb_to_linear(rgba[..., :3])), 1.5)
    detail = detail / max(detail[inside].mean() if inside.any() else 1.0, 1e-6)
    h = ndimage.gaussian_filter(dome * 2.4 * (cell_px / 256) + detail * 0.12, 1.5)
    gy, gx = np.gradient(h)
    n = np.dstack([-gx, gy, np.ones_like(h)])
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    n[~ndimage.binary_dilation(inside, iterations=8)] = (0.0, 0.0, 1.0)
    return np.dstack([n * 0.5 + 0.5, np.ones_like(h)])


def flatten_x(img):
    """Take out the light across a bark image (Krea2 paints a lit trunk, dark at both edges): every column is
    brought to the image's mean brightness by its smoothed column mean, so the wrapped strip has no dark seam."""
    y = luminance(srgb_to_linear(img))
    col = ndimage.gaussian_filter1d(y.mean(0), img.shape[1] * 0.06, mode="nearest")
    gain = (y.mean() / np.maximum(col, 1e-4))[None, :, None]
    return linear_to_srgb(np.clip(srgb_to_linear(img) * gain, 0.0, 1.0))


def periodic_x(img, frac=0.2):
    """Make an image wrap left to right (the bark goes round a branch): the last `frac` of its width is dropped and
    cross-faded into the first, so the new left edge continues the right one."""
    w = img.shape[1]
    band = int(w * frac)
    t = np.linspace(0.0, 1.0, band)[None, :, None]
    t = t * t * (3 - 2 * t)
    out = img[:, :w - band].copy()
    out[:, :band] = img[:, w - band:] * (1 - t) + img[:, :band] * t
    return out


def build():
    OUT.mkdir(parents=True, exist_ok=True)
    cell = 512
    sheet = np.zeros((4 * cell, 4 * cell, 4))
    report = {}
    pools = {}
    for i, species in enumerate(CELLS):
        if species not in pools:
            pools[species] = clumps(species)
            if not pools[species]:
                raise SystemExit(f"no clumps for {species}: run `python vibrant_trees.py gen` first")
        name, rgb, a = pools[species].pop(0) if len(pools[species]) > 1 else pools[species][0]
        card = fit(recolour(rgb, a, COLOUR[species]), a, cell, cell, margin=6)
        cx, cy = i % 4, i // 4
        sheet[cy * cell:(cy + 1) * cell, cx * cell:(cx + 1) * cell] = card
        m = card[..., 3] > 0.5
        mean = (card[..., :3][m]).mean(0) if m.any() else np.zeros(3)
        report[i] = dict(species=species, raw=name, cover=round(float(m.mean()), 3),
                         mean_srgb=[int(round(x * 255)) for x in mean])
        print("cell", i, species, report[i], flush=True)
    sheet = bleed(sheet)
    save = lambda p, px: Image.fromarray((np.clip(px, 0, 1) * 255 + 0.5).astype(np.uint8), "RGBA").save(p, optimize=True)
    save(OUT / "tree_leaves.png", sheet)
    save(OUT / "tree_leaves_normal.png", normal_map(sheet, cell))
    # the atlas: the graded copy's needles quadrant, the new leaves (top left) and bark strips (bottom half)
    atlas = np.asarray(Image.open(OUT / "tree_atlas.png").convert("RGBA"), float) / 255.0
    small = np.asarray(Image.fromarray((sheet * 255).astype(np.uint8), "RGBA").resize((1024, 1024), Image.LANCZOS),
                       float) / 255.0
    atlas[:1024, :1024] = small
    for k, kind in enumerate(STRIPS):
        if kind is None:
            # canopy core: the clumps' opaque middles, darkened (make_textures.py)
            core = np.concatenate([np.asarray(Image.fromarray((small[r * 256 + 64:r * 256 + 192, 64:192, :3] * 255)
                                                              .astype(np.uint8)).resize((256, 256)), float) / 255.0
                                   for r in range(4)], 0) * 0.62
            strip = np.dstack([core, np.ones(core.shape[:2])])
        else:
            raw = sorted(RAW.glob(f"bark_{kind}_s*.jpg"))
            if not raw:
                raise SystemExit(f"no bark raw for {kind}")
            img = np.asarray(Image.open(raw[0]).convert("RGB").resize((512, 1024), Image.LANCZOS), float) / 255.0
            img = periodic_x(flatten_x(img))
            img = np.asarray(Image.fromarray((img * 255).astype(np.uint8)).resize((256, 1024), Image.LANCZOS),
                             float) / 255.0
            strip = np.dstack([img, np.ones(img.shape[:2])])
        atlas[1024:, k * 256:(k + 1) * 256] = strip
    save(OUT / "tree_atlas.png", atlas)
    # preview: the sheet over grey and the bark strips
    RENDERS.mkdir(parents=True, exist_ok=True)
    a = sheet[..., 3:4]
    over = sheet[..., :3] * a + 0.55 * (1 - a)
    over = np.asarray(Image.fromarray((np.clip(over, 0, 1) * 255).astype(np.uint8)).resize((1024, 1024)), float) / 255
    prev = np.concatenate([over, np.ones((1024, 32, 3)) * 0.3, atlas[1024:, :, :3]], 1)
    Image.fromarray((np.clip(prev, 0, 1) * 255).astype(np.uint8)).resize((1552, 512)).save(
        RENDERS / "tree_leaves_atlas_vibrant.jpg", quality=90)
    (RAW / "build_report.json").write_text(json.dumps(report, indent=1) + "\n", encoding="utf-8")
    print("wrote", OUT / "tree_leaves.png", OUT / "tree_leaves_normal.png", OUT / "tree_atlas.png")


if __name__ == "__main__":
    args = sys.argv[1:]
    if not args or args[0] not in ("gen", "build"):
        raise SystemExit(__doc__)
    if args[0] == "gen":
        gen([a for a in args[1:] if not a.startswith("--")], "--force" in args)
    else:
        build()
