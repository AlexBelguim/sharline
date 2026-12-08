"""Flat palette textures for the player frames (DIRECTION_LOG 52: flat colours on the cel material, no new models).

Each frame model's base colour texture is re-painted in a few flat palette colours on the same UVs:
`game/assets/characters/<id>/<id>_flat.png` (the body; its LOD1 shares the UVs) and `<id>_arms_flat.png` (the
first-person arms). The meshes and GLBs are not touched; the game swaps the texture (`val_etf` `render/frame_look.rs`).

1. Every texel of the baked texture takes the nearest palette anchor (`palettes.json`, compared in CIELAB).
2. The mesh's UV islands (triangles joined by shared vertices) are the surfaces. An island whose texels are mostly one
   colour (`island_flat`, a share; the colours of one `blend` set count as one) is painted all in that colour: the baked grime, wear and shading go. Any
   other island (hazard stripes, painted markings, a face) keeps its texels' anchors, minus the anchors that cover less
   than `minor` of it, smoothed by a majority filter.
3. Texels that glow in the emissive map take the `lens` colour.
4. Off the islands, every texel takes the nearest island's colour (clean bilinear filtering and mips).

    python make_flat.py [model ...] [--size 1024]
"""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from glb import load, mesh, material_images

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, '..', '..'))
CHARS = os.path.join(ROOT, 'game', 'assets', 'characters')
GLOW = 60  # an emissive texel brighter than this (0-255, brightest channel) glows


def lab(rgb):
    c = np.asarray(rgb, np.float64) / 255.0
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    xyz = c @ np.array([[0.4124, 0.2126, 0.0193], [0.3576, 0.7152, 0.1192], [0.1805, 0.0722, 0.9505]])
    xyz = xyz / np.array([0.9505, 1.0, 1.089])
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], -1)


def nearest_anchor(img, anchors):
    """Each texel's nearest anchor (index), via the image's distinct colours."""
    a = np.asarray(img).reshape(-1, 3).astype(np.int64)
    packed = (a[:, 0] << 16) | (a[:, 1] << 8) | a[:, 2]
    uniq, inv = np.unique(packed, return_inverse=True)
    cols = np.stack([(uniq >> 16) & 255, (uniq >> 8) & 255, uniq & 255], 1)
    src = lab(anchors)
    best = np.empty(len(cols), np.int64)
    for s in range(0, len(cols), 65536):
        d = np.linalg.norm(lab(cols[s:s + 65536])[:, None, :] - src[None], axis=2)
        best[s:s + 65536] = d.argmin(1)
    return best[inv].reshape(img.size[1], img.size[0])


def islands(I, nverts):
    """Each triangle's UV island (connected through shared vertex indices)."""
    r = np.concatenate([I[:, 0], I[:, 1], I[:, 2]])
    c = np.concatenate([I[:, 1], I[:, 2], I[:, 0]])
    g = coo_matrix((np.ones(len(r)), (r, c)), shape=(nverts, nverts))
    _, lab_ = connected_components(g, directed=False)
    return lab_[I[:, 0]]


def island_map(U, I, isl, size):
    """Each texel's island + 1 (0 = off the islands)."""
    img = Image.new('I', (size, size), 0)
    d = ImageDraw.Draw(img)
    uv = U[I] * size
    for t in range(len(I)):
        d.polygon([tuple(p) for p in uv[t]], fill=int(isl[t]) + 1, outline=int(isl[t]) + 1)
    return np.asarray(img)


def majority(labels, mask, k, n=2):
    """A k x k majority filter of `labels` inside `mask`, n times."""
    out = labels.copy()
    for _ in range(n):
        votes = np.stack([ndimage.uniform_filter((out == a).astype(np.float32) * mask, k) for a in range(k_max(out))], 0)
        best = votes.argmax(0)
        out = np.where(mask, best, out)
    return out


def k_max(a):
    return int(a.max()) + 1


def classify(base, em, U, I, pal, size, colour_of):
    """Each texel's colour index (into the distinct flat colours; anchors with one flat colour are one)."""
    anchors = [a[0] for a in pal['anchors']]
    lens = int(colour_of.max()) + 1
    work = base.resize((size, size), Image.BILINEAR) if base.size[0] != size else base
    texel = colour_of[nearest_anchor(work, anchors)]
    isl = islands(I, len(U))
    imap = island_map(U, I, isl, size)
    n_isl = isl.max() + 2
    hist = np.bincount((imap * lens + texel).ravel(), minlength=n_isl * lens).reshape(n_isl, lens)
    out = np.full(texel.shape, -1, np.int64)
    flat_share, minor = pal.get('island_flat', 0.7), pal.get('minor', 0.06)
    names = [a[2] for a in pal['anchors']]
    group_of = np.arange(lens)
    for blend in pal.get('blend', []):
        members = sorted({int(colour_of[k]) for k, n in enumerate(names) if n in blend})
        for m in members:
            group_of[m] = members[0]
    n_groups = lens
    keep_c = np.zeros(lens, bool)
    for k, a in enumerate(pal['anchors']):
        if len(a) > 3 and a[3] == 'keep':
            keep_c[colour_of[k]] = True
    flat_isl = mixed = 0
    mixed_ids = []
    for i in range(1, n_isl):
        h = hist[i]
        tot = h.sum()
        if tot == 0:
            continue
        m = imap == i
        # colours in one blend set (two blues of one shell) count as one for this
        g = np.bincount(group_of, weights=h, minlength=n_groups)
        if g.max() >= flat_share * tot:
            # the island's main colour within its main set
            h = np.where(group_of == g.argmax(), h, 0)
            # all one colour, but for the colours kept wherever they are (an iris on an eyeball)
            t = texel[m]
            out[m] = np.where(keep_c[t], t, h.argmax())
            flat_isl += 1
        else:
            keep = (h >= minor * tot) | keep_c
            t = texel[m]
            # an anchor too small to keep goes to the island's main one
            t = np.where(keep[t], t, h.argmax())
            # within a blend set, the set's main colour only (no brushing between two blues)
            for grp in np.unique(group_of):
                members = np.flatnonzero(group_of == grp)
                if len(members) > 1:
                    t = np.where(np.isin(t, members), members[h[members].argmax()], t)
            out[m] = t
            mixed += 1
            mixed_ids.append(i)
    on = imap > 0
    # smooth the mixed islands' stripes (a majority within each island keeps their borders)
    sm = majority(np.where(on, out, 0), on.astype(np.float32), pal.get('smooth', 5))
    mixed_mask = np.isin(imap, mixed_ids)
    out = np.where(mixed_mask & (sm >= 0), sm, out)
    if em is not None and 'lens' in pal:
        e = np.asarray(em.resize((size, size), Image.BILINEAR)).max(2) > GLOW
        out[e & on] = lens
    return out, on, flat_isl, mixed


def paint(labels, on, colours):
    pal = np.array(colours, np.uint8)
    a = pal[np.clip(labels, 0, len(pal) - 1)]
    _, (iy, ix) = ndimage.distance_transform_edt(~on, return_indices=True)
    return Image.fromarray(a[iy, ix])


def make(model, pal, size):
    flat = [tuple(a[1]) for a in pal['anchors']]
    colours = list(dict.fromkeys(flat))
    names = [', '.join(dict.fromkeys(a[2] for a in pal['anchors'] if tuple(a[1]) == c)) for c in colours] + ['lens']
    colour_of = np.array([colours.index(c) for c in flat])
    colours.append(tuple(pal.get('lens', (255, 255, 255))))
    for file, meshname in [(model, pal['mesh']), (f'{model}_arms', pal['arms_mesh'])]:
        js, b = load(os.path.join(CHARS, model, f'{file}.glb'))
        P, U, I = mesh(js, b, meshname)
        base, em = material_images(js, b)
        labels, on, flat_isl, mixed = classify(base, em, U, I, pal, size * 2, colour_of)
        img = paint(labels, on, colours).resize((size, size), Image.NEAREST)
        path = os.path.join(CHARS, model, f'{file}_flat.png')
        img.save(path, optimize=True)
        share = np.bincount(labels[on], minlength=len(colours)) / on.sum()
        print(f'{file}: {flat_isl} flat islands, {mixed} mixed ->',
              ', '.join(f'{names[k]} {s*100:.0f}%' for k, s in enumerate(share) if s >= 0.005))


if __name__ == '__main__':
    args = sys.argv[1:]
    size = 1024
    if '--size' in args:
        k = args.index('--size')
        size = int(args[k + 1])
        del args[k:k + 2]
    pals = json.load(open(os.path.join(HERE, 'palettes.json')))
    for model in args or [m for m in pals if not m.startswith('_')]:
        make(model, pals[model], size)
