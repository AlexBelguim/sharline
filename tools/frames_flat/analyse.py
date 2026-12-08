"""Print each model's main baked colours (area-weighted k-means over per-triangle samples) to pick palette anchors."""
import sys
import numpy as np
from glb import load, mesh, material_images
from sklearn.cluster import KMeans

G = "F:/git/val etf/game/assets/characters"
BARY = np.array([[1/3, 1/3, 1/3], [.6, .2, .2], [.2, .6, .2], [.2, .2, .6], [.45, .45, .1], [.1, .45, .45], [.45, .1, .45]])


def tri_samples(P, U, I, img):
    a = np.asarray(img).astype(np.float32)
    h, w = a.shape[:2]
    uv = np.einsum('kj,tjc->tkc', BARY, U[I])  # (T, K, 2)
    x = np.clip((uv[..., 0] % 1) * w, 0, w - 1).astype(int)
    y = np.clip((uv[..., 1] % 1) * h, 0, h - 1).astype(int)
    s = a[y, x]  # (T,K,3)
    area = 0.5 * np.linalg.norm(np.cross(P[I[:, 1]] - P[I[:, 0]], P[I[:, 2]] - P[I[:, 0]]), axis=1)
    return np.median(s, axis=1), area


if __name__ == '__main__':
    model, meshname, k = sys.argv[1], sys.argv[2], int(sys.argv[3])
    file = sys.argv[4] if len(sys.argv) > 4 else model
    js, b = load(f"{G}/{model}/{file}.glb")
    P, U, I = mesh(js, b, meshname)
    base, em = material_images(js, b)
    col, area = tri_samples(P, U, I, base)
    km = KMeans(k, n_init=4, random_state=0).fit(col, sample_weight=area)
    tot = area.sum()
    order = np.argsort(-np.bincount(km.labels_, weights=area, minlength=k))
    for c in order:
        share = area[km.labels_ == c].sum() / tot
        print(f"  {tuple(int(v) for v in km.cluster_centers_[c])}  {share*100:5.1f}%")
    if em is not None:
        ec, _ = tri_samples(P, U, I, em)
        print('  emissive tris', int((ec.max(1) > 60).sum()))
