"""Builds the extraction map's static content from the layout and the terrain (system Python).

    python build_map_data.py            (after export_layout.py, terrain.py and build_tree_kit.py)

Writes:
    _work/static_meshes.npz                          visual meshes merged per 128 m chunk and material, for
                                                     blender_build.py to turn into kit/static.glb
    game/assets/maps/extraction/collision.json       convex volumes (CollisionDocument schema 1): crossings, the
                                                     underpass, highway furniture, POI greyboxes, hedgerows, hay,
                                                     pylons, fences (player clips), the river clips
    game/assets/maps/extraction/vegetation.json      tree and shrub instances (variant, position, yaw, scale, collide)
    game/assets/maps/extraction/placements.ron       spawns (8 zones x 3), the 6 extracts and the map bounds, as
                                                     build-mode markers (editable)
    game/assets/maps/extraction/map_manifest.json    what the game loads, plus look settings
    ../data/build_report.json                        counts and triangle budgets

Everything is deterministic (fixed seeds). The design frame is used throughout (metres, x east, y north, z up).
"""
import json
import math
import os
import sys

import numpy as np
from scipy.spatial import ConvexHull, cKDTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plant  # noqa: E402  (the water treatment plant: procedural architecture, phase B)
import container_park  # noqa: E402  (the container park: procedural architecture, phase B)
# --- storage (self-storage, phase B) ---
import storage  # noqa: E402  (the self-storage site: procedural architecture, sites/self_storage/PLAN.md)
import storage_mats  # noqa: E402  (its kit materials, shared with blender_build.py)
# --- end storage ---
# --- fill (the extraction fill: art/briefs/extraction_fill/PLAN.md, DIRECTION_LOG 26) ---
import fill  # noqa: E402  (zones 1-8 and the mid-field cover pass: procedural architecture and dressing)
import fill_layout  # noqa: E402  (its ditches, hedge-banks, yards and pond, added to the layout)
import fill_mats  # noqa: E402  (its kit materials, shared with blender_build.py)
import dress  # noqa: E402  (Landfall Valley's finish, DIRECTION_LOG 40: the open map's dressing)
import dress_mats  # noqa: E402  (its kit materials, shared with blender_build.py)
# --- end fill ---
from xgeo import (BOX_FACES, GAME, HERE, ROOT, Buckets, Collision, Terrain, box_uv, circle, normals2d,  # noqa: E402
                  obox_corners, point_in_poly, prism_corners, resample)

L = json.load(open(os.path.join(HERE, "..", "data", "layout_build.json"), encoding="utf-8"))
L = fill_layout.extend(L)                  # --- fill: its ditches, hedge-banks and yards (terrain.py does the same)
SPECIES = json.load(open(os.path.join(GAME, "trees", "species.json"), encoding="utf-8"))
WORK = os.path.join(HERE, "..", "_work")
T = Terrain()
TJ = T.T
B = Buckets()
C = Collision()
REPORT = {}
RNG = np.random.default_rng(20261011)

WATER_UP = TJ["water"]["upstream"]
WATER_DN = TJ["water"]["downstream"]
BANK = TJ["water"]["bank_top"]
CREST = TJ["dike_crest"]
V3_DIR = os.path.join(ROOT, "game", "assets", "maps", "showhome_v3")
# Showhome v3's own ground (its kit draws it): the core's homes and gardens, its public street with pavements, the
# extension campus. Roads and greybox stop at these; the street links below join the public street's ends.
V3_RECTS = [(330.0, 620.0, 410.0, 671.0), (290.0, 671.0, 450.0, 685.0), (310.0, 685.0, 483.0, 908.0)]
# Our additions to the layout's roads. The two street links that joined the v3 public street's ends to the old front
# street made a ring round the Showhome that served no door; the estate's V2 layout (DIRECTION_LOG 26) replaced the
# ring with one link in the layout itself (ESTATE_LINK, from the street's east end to the Old Road), so none remain.
STREET_LINKS = []
FLAT = TJ["showhome_flat"]

# ------------------------------------------------------------------ materials of the static kit
# name: (linear base colour, texture or None, texture repeat (m), roughness, metallic, phys)
MATERIALS = {
    "Asphalt": ((0.62, 0.62, 0.64), "asphalt", 4.0, 0.85, 0.0, "asphalt"),
    "AsphaltDark": ((0.42, 0.42, 0.45), "asphalt", 4.0, 0.85, 0.0, "asphalt"),
    "Gravel": ((0.95, 0.92, 0.86), "gravel_compacted", 2.0, 0.9, 0.0, "gravel"),
    "Dirt": ((0.92, 0.86, 0.78), "worn_dirt", 2.0, 0.95, 0.0, "soil"),
    "Paving": ((0.9, 0.88, 0.85), "paving_slabs", 2.4, 0.8, 0.0, "paving"),
    "Kerb": ((0.85, 0.85, 0.83), "kerb_concrete", 2.0, 0.8, 0.0, "concrete"),
    "Marking": ((1.0, 1.0, 1.0), "road_markings", 2.0, 0.7, 0.0, "asphalt"),
    "Concrete": ((0.66, 0.66, 0.64), "greybox_grid", 4.0, 0.85, 0.0, "concrete"),
    "ConcreteDark": ((0.44, 0.44, 0.43), "greybox_grid", 4.0, 0.85, 0.0, "concrete"),
    "Wall": ((0.80, 0.76, 0.70), "greybox_grid", 4.0, 0.85, 0.0, "concrete"),
    "Brick": ((0.55, 0.30, 0.22), "greybox_grid", 4.0, 0.85, 0.0, "brick"),
    "Roof": ((0.30, 0.22, 0.20), "greybox_grid", 4.0, 0.8, 0.0, "concrete"),
    "Metal": ((0.38, 0.44, 0.50), "greybox_grid", 4.0, 0.55, 0.3, "metal_heavy"),
    "MetalDark": ((0.16, 0.17, 0.19), None, 1.0, 0.6, 0.4, "metal_heavy"),
    "Wood": ((0.42, 0.30, 0.20), "greybox_grid", 4.0, 0.85, 0.0, "wood_thick"),
    "Tank": ((0.86, 0.86, 0.82), "greybox_grid", 4.0, 0.7, 0.0, "concrete"),
    "Accent": ((0.85, 0.55, 0.15), "greybox_grid", 4.0, 0.7, 0.0, "metal_heavy"),
    "CarWhite": ((0.80, 0.80, 0.78), None, 1.0, 0.45, 0.2, "sheet_metal"),
    "CarRed": ((0.55, 0.12, 0.10), None, 1.0, 0.45, 0.2, "sheet_metal"),
    "CarBlue": ((0.14, 0.24, 0.42), None, 1.0, 0.45, 0.2, "sheet_metal"),
    "CarRust": ((0.36, 0.22, 0.14), None, 1.0, 0.7, 0.1, "sheet_metal"),
    "Hay": ((0.78, 0.64, 0.34), None, 1.0, 0.95, 0.0, "foliage_dense"),
    "Water": ((0.10, 0.20, 0.20), None, 1.0, 0.06, 0.0, "water"),
    "Glass": ((0.55, 0.70, 0.78), None, 1.0, 0.1, 0.0, "glass"),
    "Lawn": ((0.80, 0.90, 0.62), "grass_lawn", 2.0, 0.92, 0.0, "grass"),
    "Hedge": ((0.16, 0.26, 0.12), None, 1.0, 0.9, 0.0, "foliage_dense"),
    "Clad": ((0.60, 0.62, 0.50), "greybox_grid", 4.0, 0.85, 0.0, "cladding"),
    # the water treatment plant (plant.py): Showhome v2/v3 texture families and the plant's own (paint_plant.py).
    # Colour factors stay at or below 1: glTF clamps them, so a brighter tint is baked into the texture instead.
    "PConcrete": ((1.0, 1.0, 1.0), "plant_concrete", 2.0, 0.85, 0.0, "concrete"),
    "PConcreteDark": ((0.85, 0.88, 0.9), "concrete_smooth", 2.0, 0.85, 0.0, "concrete"),
    "PConcreteStain": ((1.0, 1.0, 1.0), "plant_concrete_stain", 2.56, 0.85, 0.0, "concrete"),
    "PSlab": ((1.0, 1.0, 1.0), "foundation_slab", 2.4, 0.85, 0.0, "concrete"),
    "PBrick": ((1.0, 1.0, 1.0), "brick_red", 1.2, 0.85, 0.0, "brick"),
    "PSteel": ((1.0, 1.0, 1.0), "steel_painted", 1.0, 0.6, 0.3, "metal_heavy"),
    "PYellow": ((1.0, 1.0, 1.0), "metal_painted_yellow", 2.0, 0.55, 0.0, "metal_heavy"),
    "PPanel": ((1.0, 1.0, 0.95), "fibercement_panel", 2.4, 0.7, 0.0, "cladding"),
    "PPanelBlue": ((0.42, 0.55, 0.66), "fibercement_panel", 2.4, 0.6, 0.0, "metal_heavy"),
    "PFence": ((0.26, 0.4, 0.29), "fibercement_panel", 2.4, 0.6, 0.0, "metal_heavy"),
    "PSheet": ((0.95, 0.97, 1.0), "metal_corrugated_site", 2.0, 0.6, 0.2, "sheet_metal"),
    "PPlaster": ((1.0, 1.0, 1.0), "plaster_interior_stained", 2.0, 0.9, 0.0, "drywall"),
    "PTile": ((0.5, 0.5, 0.48), "tile_floor_grimy", 1.2, 0.8, 0.0, "concrete"),
    "PEgg": ((1.0, 1.0, 1.0), "egg_plates", 1.0, 0.38, 0.55, "metal_heavy"),
    "PAlgae": ((1.0, 1.0, 1.0), "water_scum", 8.0, 0.1, 0.0, "water"),
    "PRoof": ((0.17, 0.18, 0.19), "fibercement_panel", 2.4, 0.85, 0.0, "concrete"),
    "PWoodDesk": ((0.45, 0.33, 0.22), "greybox_grid", 4.0, 0.8, 0.0, "wood_thick"),
    "PPlastic": ((0.86, 0.86, 0.84), None, 1.0, 0.6, 0.0, "plastic"),
    "PSandbag": ((0.62, 0.55, 0.40), None, 1.0, 0.95, 0.0, "sand"),
    # its art pass
    "PGalv": ((1.0, 1.0, 1.0), "metal_scaffold_tube", 1.0, 0.45, 0.6, "metal_heavy"),
    "PGrating": ((1.0, 1.0, 1.0), "steel_grating", 0.5, 0.55, 0.5, "metal_heavy"),
    "PYard": ((1.0, 1.0, 1.0), "concrete_yard", 4.0, 0.85, 0.0, "concrete"),
    "PAsphalt": ((1.0, 1.0, 1.0), "asphalt_aged", 4.0, 0.85, 0.0, "asphalt"),
    "PGravel": ((1.0, 1.0, 1.0), "gravel", 2.0, 0.9, 0.0, "gravel"),
    "PBoard": ((1.0, 1.0, 1.0), "wood_boards_stained", 1.2, 0.85, 0.0, "wood_thin"),
    "PRoofSheet": ((0.48, 0.5, 0.53), "metal_corrugated_site", 2.0, 0.6, 0.3, "sheet_metal"),
    "PWinFrame": ((0.20, 0.21, 0.22), None, 1.0, 0.5, 0.5, "metal_heavy"),
    "PCeiling": ((1.0, 1.0, 1.0), "ceiling_tiles", 2.4, 0.9, 0.0, "drywall"),
    "PConsole": ((1.0, 1.0, 1.0), "console_paint", 1.0, 0.55, 0.1, "metal_heavy"),
    "PMimic": ((1.0, 1.0, 1.0), "mimic_panel", 1.0, 0.5, 0.0, "metal_heavy"),
    "PSign": ((1.0, 1.0, 1.0), "plant_signs", 1.0, 0.5, 0.2, "sheet_metal"),
    "PPalette": ((1.0, 1.0, 1.0), "plant_palette", 1.0, 0.6, 0.0, "plastic"),
    "PScreen": ((0.03, 0.05, 0.05), None, 1.0, 0.15, 0.0, "glass"),
    "PDecal": ((1.0, 1.0, 1.0), "plant_decals", 1.0, 0.9, 0.0, "concrete"),
    "PPuddle": ((1.0, 1.0, 1.0), "plant_decals", 1.0, 0.04, 0.0, "water"),
    "PWeeds": ((1.0, 1.0, 1.0), "plant_weeds", 1.0, 0.9, 0.0, "foliage_thin"),
    "PMud": ((0.46, 0.42, 0.34), "worn_dirt", 2.0, 0.55, 0.0, "soil"),
    # the container park (container_park.py)
    "PMesh": ((1.0, 1.0, 1.0), "weld_mesh", 1.0, 0.5, 0.5, "metal_heavy"),
    "PStack": ((1.0, 1.0, 1.0), "ewaste_stack", 1.6, 0.6, 0.0, "plastic"),
    "PSignR": ((1.0, 1.0, 1.0), "recycle_signs", 1.0, 0.5, 0.2, "sheet_metal"),
}
# --- storage (self-storage, phase B) ---
MATERIALS.update(storage_mats.MATS)
# --- end storage ---
MATERIALS.update(fill_mats.MATS)           # --- fill
MATERIALS.update(dress_mats.MATS)          # the finish (DIRECTION_LOG 40)


def mat_uv_scale(mat):
    return MATERIALS[mat][2]


# ------------------------------------------------------------------ shape emitters
def emit_box(mat, c, size, yaw=0.0, phys=None, name=None, kind="solid", walkable=True, visual=True, collide=True):
    """An oriented box: c = (x, y, z_bottom), size = (lx, ly, h)."""
    V = obox_corners(c, size, yaw)
    if visual:
        v, f, uv = box_uv(V, BOX_FACES, mat_uv_scale(mat))
        B.add(mat, v, f, uv)
    if collide:
        C.hull(name or mat.lower(), V, phys or MATERIALS[mat][5], kind=kind, walkable=walkable)
    return V


def emit_prism(mat, poly, z0, z1, phys=None, name=None, kind="solid", visual=True, collide=True, walkable=True):
    V, F = prism_corners(poly, z0, z1)
    if visual:
        v, f, uv = box_uv(V, F, mat_uv_scale(mat))
        B.add(mat, v, f, uv)
    if collide:
        C.hull(name or mat.lower(), V, phys or MATERIALS[mat][5], kind=kind, walkable=walkable)
    return V


def emit_hull(mat, pts, phys=None, name=None, kind="solid", visual=True, collide=True, walkable=True, smooth=False):
    pts = np.asarray(pts, float)
    h = ConvexHull(pts)
    faces = []
    for s, eq in zip(h.simplices, h.equations):
        a, b, c = pts[s]
        if np.dot(np.cross(b - a, c - a), eq[:3]) < 0:
            s = s[::-1]
        faces.append(tuple(s))
    if visual:
        if smooth:
            ctr = pts.mean(0)
            nrm = pts - ctr
            nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-9)
            uv = np.column_stack([np.arctan2(nrm[:, 1], nrm[:, 0]) * 2, pts[:, 2] / 4.0])
            B.add(mat, pts, faces, uv, normals=nrm)
        else:
            v, f, uv = box_uv(pts, faces, mat_uv_scale(mat))
            B.add(mat, v, f, uv)
    if collide:
        C.hull(name or mat.lower(), pts, phys or MATERIALS[mat][5], kind=kind, walkable=walkable)


def beam(mat, a, b, w, h, name=None, collide=True, kind="solid", visual=True):
    """A horizontal-ish beam from a to b (3D points, bottom-centre line), width w, height h."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b[:2] - a[:2]
    L = np.linalg.norm(d)
    if L < 1e-6:
        return
    n = np.array([-d[1], d[0]]) / L * (w / 2)
    pts = []
    for p in (a, b):
        for s in (-1, 1):
            q = p[:2] + n * s
            pts.append((q[0], q[1], p[2]))
            pts.append((q[0], q[1], p[2] + h))
    emit_hull(mat, pts, name=name, collide=collide, kind=kind, visual=visual)


# ------------------------------------------------------------------ line helpers (river, highway, roads)
class Line:
    def __init__(self, P, step=0.5):
        P = np.asarray(P, float)
        self.P, self.s = resample(P, step)
        self.n, self.t = normals2d(self.P)
        self.tree = cKDTree(self.P)

    def query(self, q):
        q = np.atleast_2d(np.asarray(q, float))
        d, i = self.tree.query(q)
        off = ((q - self.P[i]) * self.n[i]).sum(1)
        return d, self.s[i], off

    def at(self, s):
        x = np.interp(s, self.s, self.P[:, 0])
        y = np.interp(s, self.s, self.P[:, 1])
        k = np.clip(np.searchsorted(self.s, s), 0, len(self.s) - 1)
        return np.array([x, y]), self.n[k], self.t[k]


def extend(P, m):
    P = np.asarray(P, float)
    d0 = (P[0] - P[1]) / np.linalg.norm(P[0] - P[1])
    d1 = (P[-1] - P[-2]) / np.linalg.norm(P[-1] - P[-2])
    return np.vstack([P[0] + d0 * m, P, P[-1] + d1 * m])


RIVER = Line(extend(L["river"]["line"], 120.0))
HW = Line(extend(L["highway"]["line"], 160.0))
CROSS = L["crossings"]

# ------------------------------------------------------------------ the decks and the ground the roads lie on
# terrain.py decides the decks' ends and levels and the highway deck's profile (terrain.json); the roads meet them
# there (DIRECTION_LOG 38). A road runs on over the decks in RIBBON_DECKS (its ribbon is the deck's surface); at C1
# its gravel stops at the timber deck's ends.
DECKS = TJ["crossings"]
HW_DECK = TJ["highway"]
RIBBON_DECKS = ("C2", "O1")
ROAD_RANK = {"cover": 0, "field": 1, "gravel": 2, "street": 3, "main": 4}
# Each road kind lies a little higher than the kinds it outranks (a junction never z-fights), and roads of one kind
# step 2 mm apart (two paths meeting).
ROAD_LIFT = {"cover": 0.012, "field": 0.019, "gravel": 0.026, "street": 0.033, "main": 0.040}
RIBBON_ROW = 2.5        # a gravel track's rows across are at most this far apart
FIT = {}                # the most a ribbon of each material was raised to clear the ground (build_report.json)


def deck_geom(cid):
    """(a, b, unit direction a->b, left normal, length, deck record) of a deck in terrain.json."""
    c = DECKS[cid]
    a, b = np.asarray(c["a"], float), np.asarray(c["b"], float)
    L_ = float(np.linalg.norm(b - a))
    d = (b - a) / L_
    return a, b, d, np.array([-d[1], d[0]]), L_, c


def on_deck(cid, x, y, margin=0.0):
    """Whether design points lie on a deck's footprint, and the deck's top there (sloping between its two ends)."""
    a, b, d, nn, L_, c = deck_geom(cid)
    rel = np.stack([np.asarray(x, float) - a[0], np.asarray(y, float) - a[1]], axis=-1)
    t = rel @ d
    o = rel @ nn
    inside = (t >= -margin) & (t <= L_ + margin) & (np.abs(o) <= c["half_w"] + margin)
    z = c["top"][0] + (c["top"][1] - c["top"][0]) * np.clip(t / L_, 0.0, 1.0)
    return inside, z


def hw_deck_z(x, y):
    """The highway deck's level at design points (from its centre-line profile), also over the U1 cut."""
    _, s, _ = HW.query(np.column_stack([np.atleast_1d(x), np.atleast_1d(y)]))
    prof = np.asarray(HW_DECK["profile"], float)
    return np.interp(s / HW_DECK["profile_step"], np.arange(len(prof)), prof)


def surface_z(x, y):
    """The ground a road ribbon lies on: the terrain, or the deck its road runs on over (RIBBON_DECKS)."""
    z = T.z(x, y)
    for cid in RIBBON_DECKS:
        inside, zd = on_deck(cid, x, y, 0.02)
        z = np.where(inside, zd, z)
    return z


def is_hole(x, y):
    """Whether design points stand over a terrain hole (another kit's ground: the v3 basement, the plant's wet well)."""
    gx = (np.asarray(x, float) - T.x0) / T.cell
    gy = (np.asarray(y, float) - T.y0) / T.cell
    out = np.zeros(np.shape(gx), bool)
    for fx in (np.floor, np.ceil):          # the quad's four corners: a quad with a hole corner is not drawn
        for fy in (np.floor, np.ceil):
            i = np.clip(fx(gx).astype(int), 0, T.nx - 1)
            j = np.clip(fy(gy).astype(int), 0, T.ny - 1)
            out |= T.hole[j, i]
    return out


def in_v3(x, y, margin=0.0):
    x, y = np.asarray(x, float), np.asarray(y, float)
    m = np.zeros(np.shape(x), bool)
    for x0, y0, x1, y1 in V3_RECTS:
        m |= (x > x0 + margin) & (x < x1 - margin) & (y > y0 + margin) & (y < y1 - margin)
    return m


def in_grid(x, y, margin=2.0):
    return (x > T.x0 + margin) & (x < T.x0 + (T.nx - 1) * T.cell - margin) & (y > T.y0 + margin) & (
        y < T.y0 + (T.ny - 1) * T.cell - margin)


# ------------------------------------------------------------------ roads
def conform(V, rows, m, keep, zf, clear=0.004, passes=2):
    """Raises a ribbon's vertices just enough that no point of its quads lies under the ground (`zf`, + `clear`):
    between two vertices the 1 m grid's ground can rise over the straight edge (a bank's top, the edge of another
    road's bed, a crest). Each quad is sampled as it is triangulated; a quad with ground over it lifts its corners by
    that much. V is (rows + 1) * m vertices, row-major."""
    X = V[:, 0].reshape(rows + 1, m)
    Y = V[:, 1].reshape(rows + 1, m)
    Z = V[:, 2].reshape(rows + 1, m).copy()
    live = np.ones(m - 1, bool) if keep is None else (np.asarray(keep[:-1]) & np.asarray(keep[1:]))
    ts = np.linspace(0.0, 1.0, 5)
    us = np.linspace(0.0, 1.0, 4)
    for _ in range(passes):
        raise_q = np.zeros((rows, m - 1))
        for r_ in range(rows):
            a0 = np.stack([X[r_, :-1], Y[r_, :-1], Z[r_, :-1]], 1)
            a1 = np.stack([X[r_, 1:], Y[r_, 1:], Z[r_, 1:]], 1)
            b1 = np.stack([X[r_ + 1, 1:], Y[r_ + 1, 1:], Z[r_ + 1, 1:]], 1)
            b0 = np.stack([X[r_ + 1, :-1], Y[r_ + 1, :-1], Z[r_ + 1, :-1]], 1)
            worst = np.zeros(m - 1)
            for t in ts:
                for u in us:
                    # the quad's two triangles (A0, A1, B1) and (A0, B1, B0), as B.add splits it
                    p = a0 + (a1 - a0) * (t - u) + (b1 - a0) * u if t >= u else a0 + (b1 - a0) * t + (b0 - a0) * (u - t)
                    worst = np.maximum(worst, zf(p[:, 0], p[:, 1]) + clear - p[:, 2])
            raise_q[r_] = np.where(live, np.maximum(worst, 0.0), 0.0)
        if not raise_q.any():
            break
        up = np.zeros_like(Z)
        for r_ in range(rows):
            for dr in (0, 1):
                up[r_ + dr, :-1] = np.maximum(up[r_ + dr, :-1], raise_q[r_])
                up[r_ + dr, 1:] = np.maximum(up[r_ + dr, 1:], raise_q[r_])
        Z += up
    V = V.copy()
    V[:, 2] = Z.ravel()
    return V


def ribbon_vertices(P, off0, off1, lift, keep=None, zf=None, fit=False, mat=None, row=None):
    """A ribbon's vertices, (rows + 1) * len(P) of them row by row, its row count and the rows' offsets (rows at most
    `row` apart; one row across without it)."""
    zf = zf or T.z
    n, _ = normals2d(P)
    rows = max(1, int(math.ceil((off1 - off0) / row))) if row else 1
    offs = np.linspace(off0, off1, rows + 1)
    m = len(P)
    V = []
    for o in offs:
        q = P + n * o
        V.append(np.column_stack([q, zf(q[:, 0], q[:, 1]) + lift]))
    V = np.vstack(V)
    if fit and m > 1:
        V0 = V[:, 2].copy()
        V = conform(V, rows, m, keep, zf)
        if mat:
            FIT[mat] = max(FIT.get(mat, 0.0), float(np.max(V[:, 2] - V0)))
    return V, rows, offs


def ribbon(mat, P, s, off0, off1, lift, uv_scale=None, keep=None, zf=None, fit=False, row=None, across=False):
    """A strip between signed offsets off0 < off1 of the polyline P (2 m stations), on the ground (`zf`, default
    the terrain) + lift. With `row` it gets rows at most that far apart across, each on the ground, so it follows a
    ground that is not one plane across it (a gravel track across another road's bed); the roads and the highway
    lie on level beds and need none. `fit`: no point of it under the ground (conform). `across`: U runs 0..1 over
    the strip's width (a path strip's texture, dress_mats.py), V along it at the material's repeat."""
    m = len(P)
    rep = uv_scale or mat_uv_scale(mat)
    V, rows, offs = ribbon_vertices(P, off0, off1, lift, keep, zf, fit, mat, row)
    if across:
        UV = np.vstack([np.column_stack([np.full(m, (o - off0) / (off1 - off0)), s / rep]) for o in offs])
    else:
        UV = np.vstack([np.column_stack([np.full(m, o / rep), s / rep]) for o in offs])
    N = np.tile([0.0, 0.0, 1.0], (len(V), 1))
    faces = []
    for k in range(m - 1):
        if keep is not None and not (keep[k] and keep[k + 1]):
            continue
        for r_ in range(rows):
            lo, hi = r_ * m, (r_ + 1) * m
            faces.append((lo + k, lo + k + 1, hi + k + 1, hi + k))          # counter-clockwise from above: faces up
    if not faces:
        return 0
    # split into chunk-sized pieces so the per-chunk merge stays local
    by_chunk = {}
    for f in faces:
        ck = (int(V[f[0], 0] // 128), int(V[f[0], 1] // 128))
        by_chunk.setdefault(ck, []).append(f)
    for ck, fs in by_chunk.items():
        idx = sorted({i for f in fs for i in f})
        remap = {o: k for k, o in enumerate(idx)}
        B.add(mat, V[idx], [tuple(remap[i] for i in f) for f in fs], UV[idx], normals=N[idx],
              key_xy=V[idx[0], :2])
    return len(faces)


def dashes(P, s, off, width, dash, gap, lift, keep=None, zf=None, fit=False):
    on = (np.mod(s, dash + gap) < dash)
    if keep is not None:
        on &= keep
    return ribbon("Marking", P, s, off - width / 2, off + width / 2, lift, uv_scale=2.0, keep=on, zf=zf, fit=fit)


def curtain(mat, P, keep, off, z_lo, z_hi, face):
    """A vertical strip along the polyline P at signed offset `off`, from z_lo to z_hi (arrays per station), facing
    +normal (face = 1) or -normal (-1): a kerb's face toward the road, a pavement's outer edge."""
    n, _ = normals2d(P)
    q = P + n * off
    m = len(P)
    V = np.vstack([np.column_stack([q, z_lo]), np.column_stack([q, z_hi])])
    s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    rep = mat_uv_scale(mat)
    UV = np.vstack([np.column_stack([s / rep, z_lo / rep]), np.column_stack([s / rep, z_hi / rep])])
    N = np.vstack([np.column_stack([n * face, np.zeros(m)])] * 2)
    faces = []
    for k in range(m - 1):
        if not (keep[k] and keep[k + 1]):
            continue
        f = (k, k + 1, m + k + 1, m + k)
        faces.append(f if face < 0 else f[::-1])
    for k0 in range(0, len(faces), 64):
        fs = faces[k0:k0 + 64]
        idx = sorted({i for f in fs for i in f})
        remap = {o: j for j, o in enumerate(idx)}
        B.add(mat, V[idx], [tuple(remap[i] for i in f) for f in fs], UV[idx], normals=N[idx], key_xy=V[idx[0], :2])
    return len(faces)


def all_roads():
    """The layout's roads plus the Showhome street links (smoothed polylines, 2 m stations)."""
    out = [r for r in L["roads"] if r["id"] != "PLANT_RING"]
    for link in STREET_LINKS:
        P, _ = resample(link["pts"], 2.0)
        out.append(dict(link, line=P.tolist(), width=6.5, surface="asphalt", verge=2.0, kerb=True, markings=True))
    return out


def road_ground(r):
    """The ground a road's ribbon vertices take (its bed, or the deck it runs over); roads() fits each ribbon so no
    point of it lies under that ground (conform)."""
    return surface_z


def road_lift(r):
    """How far a road's ribbon lies over its ground: by kind (ROAD_LIFT), 2 mm apart within a kind."""
    same = [x["id"] for x in all_roads() if x["kind"] == r["kind"]]
    return ROAD_LIFT[r["kind"]] + 0.002 * (same.index(r["id"]) % 3 if r["id"] in same else 0)


def road_stations(r):
    """A road's 2 m stations, with a station added exactly at each end of its decks (terrain.json puts those ends on
    the road), so its surface reaches a deck it stops at (C1) and joins the deck it runs over (C2, O1) at its end;
    over those, the stations sit on the deck's axis, so the road's surface is the deck's whole way across."""
    P, s = resample(r["line"], 2.0)
    if len(P) < 2:
        return P, s
    for cid, c in DECKS.items():
        if c.get("road") != r["id"]:
            continue
        a, b, d, nn, L_, _ = deck_geom(cid)
        for end_t in (0.0, L_):
            t = (P - a) @ d - end_t
            cross = np.flatnonzero((np.sign(t[:-1]) != np.sign(t[1:])) & (np.abs((P[:-1] - a) @ nn) < 6.0))
            for k in cross[::-1]:
                f = t[k] / (t[k] - t[k + 1])
                if 0.02 < f < 0.98:
                    P = np.insert(P, k + 1, P[k] + (P[k + 1] - P[k]) * f, axis=0)
                    s = np.insert(s, k + 1, s[k] + (s[k + 1] - s[k]) * f)
        if cid in RIBBON_DECKS:
            t = (P - a) @ d
            on = (t >= -1e-6) & (t <= L_ + 1e-6) & (np.abs((P - a) @ nn) < c["half_w"])
            P[on] = a + d[None, :] * t[on, None]
    return P, s


def road_keep(r, P):
    """Where a road's surface is drawn: in the grid, off Showhome v3's own ground and the terrain's holes, out of the
    river and the highway corridor, except over a deck it runs on (C2, O1) or through U1; not on a deck it stops at
    (C1, whose timber is its surface)."""
    x, y = P[:, 0], P[:, 1]
    d_r, _, _ = RIVER.query(P)
    _, _, o_hw = HW.query(P)
    over = np.zeros(len(P), bool)
    stop = np.zeros(len(P), bool)
    for cid, c in DECKS.items():
        if c.get("road") != r["id"]:
            continue
        inside, _ = on_deck(cid, x, y, 0.05)
        if cid in RIBBON_DECKS:
            over |= inside
        else:
            stop |= on_deck(cid, x, y, -0.05)[0]
    keep = in_grid(x, y) & ~in_v3(x, y, 0.0) & ((d_r > 25.6) | over)
    n, _ = normals2d(P)
    h = r["width"] / 2.0
    keep &= ~(is_hole(x, y) | is_hole(*(P + n * h).T) | is_hole(*(P - n * h).T))
    if r["id"] == "OLD_ROAD":
        u1 = np.array(CROSS["U1"]["at"])
        keep &= (np.abs(o_hw) > 30.0) | (np.linalg.norm(P - u1, axis=1) < 45.0) | over
    else:
        keep &= (np.abs(o_hw) > 30.0) | over
    return keep & ~stop


def outranked(r, P, pad=0.3):
    """Stations of road r that lie on a road that outranks it (a junction): its markings, kerbs and pavements stop
    there (its surface lies under the other road's)."""
    out = np.zeros(len(P), bool)
    for o in all_roads():
        if o["id"] == r["id"]:
            continue
        rank_o, rank_r = ROAD_RANK[o["kind"]], ROAD_RANK[r["kind"]]
        if rank_o < rank_r or (rank_o == rank_r and road_lift(o) < road_lift(r)):
            continue
        Q, _ = resample(o["line"], 1.0)
        d, _ = cKDTree(Q).query(P)
        out |= d < o["width"] / 2.0 + pad
    return out


def path_strip(r):
    """The finish's strip material of a track or path (DIRECTION_LOG 40), or None for a road: the gravel lanes'
    crushed gravel, the field tracks' two ruts, the footpaths' and towpaths' trodden earth."""
    if r["kind"] == "gravel":
        return "LfGravel"
    if r["kind"] == "field" and r["id"].startswith("FD_"):
        return "LfLane"
    if r["kind"] in ("cover", "field"):
        return "LfPath"
    return None


def roads():
    surf_mat = dict(asphalt="Asphalt", gravel="Gravel", dirt="Dirt", paving="Paving")
    count = 0
    for r in all_roads():
        P, s = road_stations(r)
        if len(P) < 2:
            continue
        keep = road_keep(r, P)
        if keep.sum() < 2:
            continue
        h = r["width"] / 2.0
        mat = surf_mat[r["surface"]]
        lift = road_lift(r)
        strip = path_strip(r)
        if strip:
            # the finish (DIRECTION_LOG 40): a textured strip with a ragged edge into the grass, drawn a little
            # wider than the path so its mean width stays the path's
            hw = h * dress_mats.STRIP_WIDEN[strip]
            count += ribbon(strip, P, s, -hw, hw, lift, keep=keep, zf=road_ground(r), fit=True,
                            row=RIBBON_ROW if r["kind"] == "gravel" else None, across=True)
        else:
            count += ribbon(mat, P, s, -h, h, lift, keep=keep, zf=road_ground(r), fit=True,
                            row=RIBBON_ROW if r["kind"] == "gravel" else None)
        mark = keep & ~outranked(r, P)
        if r["kind"] == "main":
            dashes(P, s, 0.0, 0.14, 3.0, 6.0, lift + 0.008, keep=mark, zf=surface_z, fit=True)
            ribbon("Marking", P, s, h - 0.45, h - 0.3, lift + 0.008, uv_scale=2.0, keep=mark, zf=surface_z, fit=True)
            ribbon("Marking", P, s, -h + 0.3, -h + 0.45, lift + 0.008, uv_scale=2.0, keep=mark, zf=surface_z, fit=True)
        if r["kind"] == "street":
            # kerbs (0.11 m) and pavements level with them, each with its faces: toward the road and outward
            n, _ = normals2d(P)
            kerb_top = lift + 0.11
            for side in (-1, 1):
                a, b = sorted((side * h, side * (h + 0.22)))
                ribbon("Kerb", P, s, a, b, kerb_top, keep=mark, fit=True)
                a, b = sorted((side * (h + 0.22), side * (h + 1.8)))
                ribbon("Paving", P, s, a, b, kerb_top, keep=mark, fit=True)
                q = P + n * side * h
                zq = T.z(q[:, 0], q[:, 1])
                curtain("Kerb", P, mark, side * h, zq + lift - 0.01, zq + kerb_top, -side)
                q = P + n * side * (h + 1.8)
                zq = T.z(q[:, 0], q[:, 1])
                curtain("Paving", P, mark, side * (h + 1.8), zq - 0.05, zq + kerb_top, side)
            dashes(P, s, 0.0, 0.12, 2.0, 4.0, lift + 0.008, keep=mark, fit=True)
    REPORT["road_quads"] = count
    REPORT["ribbon_fit_m"] = {k: round(v, 3) for k, v in sorted(FIT.items())}


def road_crosses(p, q, margin=4.0):
    """Whether a road or path crosses the segment p-q (or passes within `margin` of its crossing point's ends)."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    d = q - p
    L_ = np.linalg.norm(d)
    for r in all_roads():
        R = np.asarray(r["line"], float)
        for a, b in zip(R[:-1], R[1:]):
            e = b - a
            den = d[0] * e[1] - d[1] * e[0]
            if abs(den) < 1e-9:
                continue
            w = a - p
            t = (w[0] * e[1] - w[1] * e[0]) / den          # along p-q
            u = (w[0] * d[1] - w[1] * d[0]) / den          # along a-b
            if -margin / L_ <= t <= 1 + margin / L_ and 0.0 <= u <= 1.0:
                return True
    return False


def highway():
    """Deck surface, markings, the median and edge barriers, slope fences, gantries, stalled traffic. Everything on
    the deck stands on the deck's own profile (terrain.json), so nothing drops into the U1 cut under it."""
    line = extend(L["highway"]["line"], 160.0)
    P, s = resample(line, 2.0)
    keep = in_grid(P[:, 0], P[:, 1], 4.0)
    dh = L["highway"]["deck_half"]
    ribbon("AsphaltDark", P, s, -dh, dh, 0.03, keep=keep, zf=hw_deck_z)
    # the gravel shoulders on the flat past the asphalt: a straight edge over the land cover's 1 m steps
    # (on the deck's level, or the terrain where a cutting's slope already rises over it: fitted over the ground)
    sh = HW_DECK["shoulder"] - 0.4

    def shoulder_z(x, y):
        return np.maximum(hw_deck_z(x, y), T.z(x, y))
    ribbon("Gravel", P, s, -dh - sh, -dh, 0.025, keep=keep, zf=shoulder_z, fit=True)
    ribbon("Gravel", P, s, dh, dh + sh, 0.025, keep=keep, zf=shoulder_z, fit=True)
    for off in (-13.2, 13.2, -1.6, 1.6):
        ribbon("Marking", P, s, off - 0.1, off + 0.1, 0.04, uv_scale=2.0, keep=keep, zf=hw_deck_z)
    for off in (-5.1, -8.6, 5.1, 8.6):
        dashes(P[keep], s[keep], off, 0.14, 4.0, 8.0, 0.04, zf=hw_deck_z)
    play = (P[:, 0] > -20) & (P[:, 0] < 1320) & (P[:, 1] > -20) & (P[:, 1] < 1120)
    n, t = normals2d(P)
    zc = hw_deck_z(P[:, 0], P[:, 1])
    k = 0
    seg = 6                                        # 12 m barrier segments
    for i in range(0, len(P) - seg, seg):
        if not (play[i] and play[i + seg]):
            continue
        # the median's barriers are catalog props (dress.py, DIRECTION_LOG 40)
        for side in (-1, 1):
            o = side * (dh - 0.4)
            aa = np.array([*(P[i] + n[i] * o), zc[i]])
            bb = np.array([*(P[i + seg] + n[i + seg] * o), zc[i + seg]])
            beam("PGalv", aa + [0, 0, 0.42], bb + [0, 0, 0.42], 0.08, 0.34, name=f"hw_rail_{k}_{side}", collide=False)
            beam("Metal", aa, bb, 0.25, 0.75, name=f"hw_railcol_{k}_{side}", visual=False)
            # 2 m mesh fence at the corridor edge (player clip: mantle over it; bullets and sight pass); open where a
            # road crosses the corridor's edge (the Forest Track onto O1, the Old Road into U1: the fence's clip used
            # to stand across both, DIRECTION_LOG 38)
            o2 = side * (dh + L["highway"]["slope"] + 0.6)
            fa = P[i] + n[i] * o2
            fb = P[i + seg] + n[i + seg] * o2
            if road_crosses(fa, fb):
                continue
            za, zb = T.z(*fa), T.z(*fb)
            beam("MetalDark", (fa[0], fa[1], za - 0.2), (fb[0], fb[1], zb - 0.2), 0.12, 2.2, name=f"hw_fence_{k}_{side}",
                 kind="player_clip", visual=False)
            for q, z in ((fa, za), (fb, zb)):
                emit_box("MetalDark", (q[0], q[1], z), (0.1, 0.1, 2.1), collide=False)
            beam("MetalDark", (fa[0], fa[1], za + 1.95), (fb[0], fb[1], zb + 1.95), 0.06, 0.08, collide=False)
            beam("MetalDark", (fa[0], fa[1], za + 0.9), (fb[0], fb[1], zb + 0.9), 0.04, 0.05, collide=False)
        k += 1
    # the gantries, the median's barriers and lamps, the stalled traffic and the crash are catalog props placed by
    # dress.py (DIRECTION_LOG 40)


def vehicle(q, yaw, rng, name, kind=None, z=None):
    kind = kind or rng.choice(["car", "car", "car", "van", "lorry"], p=[0.3, 0.3, 0.2, 0.15, 0.05])
    mat = ["CarWhite", "CarRed", "CarBlue", "CarRust"][int(rng.integers(0, 4))]
    z = T.z(*q) if z is None else z
    if kind == "car":
        emit_box(mat, (q[0], q[1], z + 0.25), (4.4, 1.8, 0.85), yaw, name=name)
        emit_box(mat, (q[0] - math.cos(yaw) * 0.3, q[1] - math.sin(yaw) * 0.3, z + 1.1), (2.4, 1.6, 0.55), yaw,
                 name=name + "_top")
        wheels(q, yaw, z, 1.45, 0.8, 0.32)
    elif kind == "van":
        emit_box(mat, (q[0], q[1], z + 0.3), (5.2, 2.0, 2.0), yaw, name=name)
        wheels(q, yaw, z, 1.75, 0.9, 0.36)
    else:
        emit_box(mat, (q[0], q[1], z + 0.4), (11.0, 2.5, 3.4), yaw, name=name)
        wheels(q, yaw, z, 4.2, 1.1, 0.48, axles=3)


def wheels(q, yaw, z, along, across, r, axles=2):
    """A greybox vehicle's wheels (visual only): the body stands on them instead of hovering over the ground."""
    ca, sa = math.cos(yaw), math.sin(yaw)
    for k in range(axles):
        f = -along + 2.0 * along * k / (axles - 1)
        for side in (-1, 1):
            x = q[0] + ca * f - sa * across * side
            y = q[1] + sa * f + ca * across * side
            emit_box("MetalDark", (x, y, z - 0.03), (2 * r, 0.26, 2 * r + 0.03), yaw, collide=False)


# ------------------------------------------------------------------ the river: water, clips, crossings, sluice
def river():
    s_weir = TJ["water"]["weir_s"]
    P, s = resample(extend(L["river"]["line"], 120.0), 3.0)
    keep = in_grid(P[:, 0], P[:, 1], 1.0)
    up = keep & (s <= s_weir + 1.5)
    dn = keep & (s >= s_weir - 1.5)
    n, _ = normals2d(P)
    for mask, level in ((up, WATER_UP), (dn, WATER_DN)):
        idx = np.flatnonzero(mask)
        if len(idx) < 2:
            continue
        Q = P[idx]
        a = Q + n[idx] * -21.5
        b = Q + n[idx] * 21.5
        m = len(Q)
        V = np.vstack([np.column_stack([a, np.full(m, level)]), np.column_stack([b, np.full(m, level)])])
        UV = np.vstack([np.column_stack([np.zeros(m), s[idx] / 8]), np.column_stack([np.full(m, 5.0), s[idx] / 8])])
        for k0 in range(0, m - 1, 40):
            k1 = min(k0 + 41, m)
            sel = list(range(k0, k1)) + list(range(m + k0, m + k1))
            remap = {o: i for i, o in enumerate(sel)}
            faces = [(remap[k], remap[k + 1], remap[m + k + 1], remap[m + k]) for k in range(k0, k1 - 1)]
            B.add("Water", V[sel], faces, UV[sel], normals=np.tile([0, 0, 1.0], (len(sel), 1)))
    # player clips along both water edges, closed under the crossings (bridge decks, the weir catwalk)
    spans = []
    for cid in ("C1", "C2", "C3"):
        c = CROSS[cid]
        w = (c["deck_w"] or 4.0) / 2 + 1.0
        at = np.array(c["at"])
        if cid == "C3":          # the plant's 3.2 m weir deck, 3.3 m downstream of the pier line
            dr = np.array(c["dir"])
            up = np.array([-dr[1], dr[0]]) * (1.0 if dr[0] > 0 else -1.0)
            at = at + up * plant.PLAN["weir"]["catwalk_offset"]
            w = plant.PLAN["weir"]["deck_w"] / 2 + 1.0
        spans.append((at, np.array(c["dir"]), w, cid))
    Pc, sc = resample(extend(L["river"]["line"], 30.0), 6.0)
    nc, tc = normals2d(Pc)
    for side in (-1, 1):
        for k in range(len(Pc) - 1):
            a = Pc[k] + nc[k] * side * 20.6
            b = Pc[k + 1] + nc[k + 1] * side * 20.6
            mid = (a + b) / 2
            if not (-8 < mid[0] < 1310 and -30 < mid[1] < 1110):
                continue
            top = 40.0
            for at, dr, w, cid in spans:
                rel = mid - at
                along = abs(rel @ dr)
                across = abs(rel @ np.array([-dr[1], dr[0]]))
                if along < 30 and across < w + 2.5:
                    top = deck_top(cid) - 1.2
            beam("MetalDark", (a[0], a[1], -9.0), (b[0], b[1], -9.0), 0.4, top + 9.0, name=f"river_clip_{side}_{k}",
                 kind="player_clip", visual=False)
    crossings()
    sluice()


def river_x(y):
    """x of the river centre line at design y (the river runs roughly north-south)."""
    P = RIVER.P
    i = int(np.argmin(np.abs(P[:, 1] - y)))
    return float(P[i, 0])


def deck_top(cid):
    """A deck's top (its walking level; the higher end of a sloping one): terrain.json's, where the roads and the
    bank tops meet it (DIRECTION_LOG 38)."""
    return float(max(DECKS[cid]["top"]))


def deck_frame(cid):
    """span_frame's tuple for a deck's own ends (terrain.json)."""
    a, b, d, nn, L_, _ = deck_geom(cid)
    return a, b, d, nn, math.atan2(d[1], d[0]), L_


def span_frame(cid, ext=0.0):
    c = CROSS[cid]
    a, b = np.array(c["a"]), np.array(c["b"])
    d = (b - a) / np.linalg.norm(b - a)
    a, b = a - d * ext, b + d * ext
    return a, b, d, np.array([-d[1], d[0]]), math.atan2(d[1], d[0]), np.linalg.norm(b - a)


def crossings():
    # C2 Road Bridge: concrete girder deck 13 m, 1 m parapets, two piers, two wrecked cars. Its deck lies level with
    # the Old Road at both bank tops, and the road's own asphalt and markings run on across it (roads()).
    a, b, d, nn, yaw, L_ = deck_frame("C2")
    top = deck_top("C2")
    mid = (a + b) / 2
    # (the finish, DIRECTION_LOG 40: the plant's concrete instead of the greybox grid, abutments under the deck's
    # ends; its two wrecks, lamps and signs are catalog props, dress.bridges())
    emit_box("PConcrete", (mid[0], mid[1], top - 0.9), (L_, 13.0, 0.9), yaw, name="c2_deck")
    for side in (-1, 1):
        p = mid + nn * side * 6.3
        emit_box("PConcrete", (p[0], p[1], top), (L_, 0.4, 1.0), yaw, name=f"c2_parapet_{side}")
        emit_box("PConcreteDark", (p[0], p[1], top + 1.0), (L_, 0.5, 0.08), yaw, collide=False)     # the coping
        p2 = mid + nn * side * 5.2
        B.add("Paving", *flat_quad(p2, L_, 1.8, yaw, top + 0.1, 2.4))
        emit_box("Concrete", (p2[0], p2[1], top), (L_, 1.8, 0.1), yaw, name=f"c2_path_{side}", visual=False)
        for k, pc in enumerate((-10.0, 10.0)):
            pp = mid + d * pc
            emit_box("PConcreteDark", (pp[0], pp[1], WATER_UP - 2.2), (1.6, 11.0, top - 0.9 - (WATER_UP - 2.2)), yaw,
                     name=f"c2_pier_{k}")
    abutments("C2", 13.6, top - 0.9)
    side_clips("C2", 6.5, top)
    # C1 Dirt Bridge: timber deck 4 m on old stone piers, low rails; level with the Forest Track at both bank tops,
    # whose gravel stops at its ends (roads())
    a, b, d, nn, yaw, L_ = deck_frame("C1")
    top = deck_top("C1")
    mid = (a + b) / 2
    # (the finish: stained boards on two stringers, a mid rail, stone piers and abutments)
    emit_box("PBoard", (mid[0], mid[1], top - 0.16), (L_, 4.2, 0.16), yaw, name="c1_deck")
    t0, t1 = clear_under("C1", top - 0.46, 3.3)
    sc = a + d * (t0 + (L_ - t0 - t1) / 2)
    for side in (-1, 1):
        ps = sc + nn * side * 1.5
        emit_box("PWoodDesk", (ps[0], ps[1], top - 0.46), (L_ - t0 - t1, 0.3, 0.3), yaw, collide=False)  # stringers
    for side in (-1, 1):
        p = mid + nn * side * 2.05
        emit_box("PBoard", (p[0], p[1], top + 0.95), (L_, 0.14, 0.14), yaw, name=f"c1_rail_{side}", collide=False)
        emit_box("PBoard", (p[0], p[1], top + 0.5), (L_, 0.06, 0.12), yaw, collide=False)
        emit_box("Wood", (p[0], p[1], top), (L_, 0.14, 1.1), yaw, name=f"c1_railcol_{side}", visual=False)
        for k in range(int(L_ // 2.5) + 1):
            pp = p + d * (k * 2.5 - L_ / 2)
            emit_box("PBoard", (pp[0], pp[1], top - 0.3), (0.14, 0.14, 1.4), yaw, collide=False)
    for k, pc in enumerate((-12.0, 0.0, 12.0)):
        pp = mid + d * pc
        emit_box("LfStone", (pp[0], pp[1], WATER_UP - 2.0), (2.0, 5.0, top - 0.46 - (WATER_UP - 2.0)), yaw,
                 name=f"c1_pier_{k}")
    abutments("C1", 4.8, top - 0.46, mat="LfStone")
    side_clips("C1", 2.2, top)
    # C3 Weir: concrete sill, 8 piers and 7 sluice gates, a 1.4 m railed catwalk on the downstream side
    a, b, d, nn, yaw, L_ = span_frame("C3", 0.5)
    top = deck_top("C3")
    mid = (a + b) / 2
    flow = -nn if nn[1] > 0 else nn                    # downstream = south
    emit_box("ConcreteDark", (mid[0], mid[1], WATER_UP - 2.5), (44.0, 4.0, 2.5 + 0.0), yaw, name="c3_sill")
    for k in range(8):
        pp = mid + d * (-21.0 + k * 6.0)
        emit_box("Concrete", (pp[0], pp[1], WATER_UP - 2.5), (1.0, 4.5, top - (WATER_UP - 2.5) - 0.36), yaw,
                 name=f"c3_pier_{k}")
        if k < 7:
            gp = mid + d * (-18.0 + k * 6.0)
            emit_box("Metal", (gp[0], gp[1], WATER_DN - 0.2), (5.0, 0.3, WATER_UP + 0.4 - WATER_DN + 0.2), yaw,
                     name=f"c3_gate_{k}")
    cw, half = plant.weir_deck(sys.modules[__name__], top)
    side_clips("C3", 0.0, top, centre=cw, half=half + 0.1)
    overpass_and_underpass()


def clear_under(cid, z, width):
    """How far in from each end of a deck (a, b) the bank under it has dropped below z across its width: where a
    part under the deck can start without lying in the ground."""
    a, b, d, nn, yaw, L_ = deck_frame(cid)
    out = []
    for end, inward in ((a, d), (b, -d)):
        t = 0.0
        while t < L_ / 2:
            q = end + inward * t
            ends = [q + nn * o for o in np.linspace(-width / 2, width / 2, 5)]
            if max(float(T.z(*p)) for p in ends) < z - 0.03:
                break
            t += 0.1
        out.append(t)
    return out


def abutments(cid, width, under_z, mat="PConcreteDark", depth=3.0):
    """The finish (DIRECTION_LOG 40): an abutment under each end of a river deck, on the bank's upper slope (it was
    open air under the deck's ends), its top under the deck where the bank has dropped below it. The water's edge
    under the deck stays as it was."""
    a, b, d, nn, yaw, L_ = deck_frame(cid)
    for (end, inward), t0 in zip(((a, d), (b, -d)), clear_under(cid, under_z, width)):
        c = end + inward * (t0 + depth / 2)
        emit_box(mat, (c[0], c[1], WATER_UP - 1.5), (depth, width, under_z - (WATER_UP - 1.5)), yaw,
                 name=f"{cid.lower()}_abutment")


def flat_quad(c, lx, ly, yaw, z, rep):
    V = obox_corners((c[0], c[1], z), (lx, ly, 0.0), yaw)[:4]
    uv = np.column_stack([V[:, 0] / rep, V[:, 1] / rep])
    return V, [(0, 1, 2, 3)], uv, np.tile([0, 0, 1.0], (4, 1))


def side_clips(cid, half_w, top, centre=None, half=None):
    """Player clips above a crossing's parapets or rails (over the water only), up to the clips' ceiling, along the
    deck's own axis (terrain.json) where it has one."""
    a, b, d, nn, yaw, L_ = deck_frame(cid) if cid in ("C1", "C2") else span_frame(cid, 0.0)
    mid = (a + b) / 2 if centre is None else centre
    hw_ = half if half is not None else half_w + 0.3
    for side in (-1, 1):
        p = mid + nn * side * hw_
        emit_box("MetalDark", (p[0], p[1], top + 1.0), (L_ - 8.0, 0.2, 40.0), yaw, name=f"{cid}_sideclip_{side}",
                 kind="player_clip", visual=False)


def overpass_and_underpass():
    # O1: farm-access bridge over the cutting, 5 m deck, 1.1 m parapets, a pier on the median. Its deck runs from the
    # Forest Track's level at one end to its level at the other (terrain.json), and the track's gravel runs on across
    # it (roads()), so what is drawn is what is walked.
    a, b, d, nn, yaw, L_ = deck_frame("O1")
    za, zb = DECKS["O1"]["top"]
    mid = (a + b) / 2
    pts = []
    for p, z in ((a, za), (b, zb)):
        for s in (-1, 1):
            q = p + nn * s * 2.5
            pts += [(q[0], q[1], z - 0.85), (q[0], q[1], z)]
    emit_hull("PConcrete", pts, name="o1_deck")
    for side in (-1, 1):
        rail = []
        for p, z in ((a, za), (b, zb)):
            q = p + nn * side * 2.6
            for s in (-0.15, 0.15):
                r = q + nn * s
                rail += [(r[0], r[1], z), (r[0], r[1], z + 1.1)]
        emit_hull("PConcrete", rail, name=f"o1_parapet_{side}")
    _, s_mid, _ = HW.query(mid)
    pc, _, _ = HW.at(s_mid[0])
    zf = float(hw_deck_z(*pc)[0])
    under = float(on_deck("O1", pc[0], pc[1], 1.0)[1]) - 0.85       # the deck's underside over the median
    emit_box("PConcreteDark", (pc[0], pc[1], zf), (1.2, 4.0, under - zf), yaw, name="o1_pier")
    # U1: the Old Road through the embankment: walls, a deck slab over the carriageways, centre pillars, wing walls
    road = next(r for r in L["roads"] if r["id"] == "OLD_ROAD")
    u1 = np.array(CROSS["U1"]["at"])
    P, s = resample(road["line"], 2.0)
    near = np.linalg.norm(P - u1, axis=1) < 45.0
    _, _, o_hw = HW.query(P)
    sel = np.flatnonzero(near & (np.abs(o_hw) < 30.5))
    n, t = normals2d(P)
    zr = T.z(P[:, 0], P[:, 1])
    dh = L["highway"]["deck_half"]
    deck_z = None
    for k in sel[:-1]:
        for side in (-1, 1):
            wa = P[k] + n[k] * side * 7.0
            wb = P[k + 1] + n[k + 1] * side * 7.0
            out_a = T.z(*(P[k] + n[k] * side * 9.0))
            out_b = T.z(*(P[k + 1] + n[k + 1] * side * 9.0))
            pts = []
            for w, zb_, zt in ((wa, zr[k], out_a), (wb, zr[k + 1], out_b)):
                for o in (-0.5, 0.5):
                    q = w + n[k] * side * o
                    pts += [(q[0], q[1], zb_ - 0.6), (q[0], q[1], max(zt, zb_ + 1.0))]
            emit_hull("ConcreteDark", pts, name=f"u1_wall_{side}_{k}")
        if abs(o_hw[k]) < dh + 3.0:
            if deck_z is None:
                deck_z = T.z(*(P[k] + n[k] * 9.0))
    roof = sel[np.abs(o_hw[sel]) < dh + 3.0]
    if len(roof) >= 2:
        k0, k1 = roof[0], roof[-1]
        c = (P[k0] + P[k1]) / 2
        L_ = np.linalg.norm(P[k1] - P[k0]) + 2.0
        yaw = math.atan2(P[k1][1] - P[k0][1], P[k1][0] - P[k0][0])
        # the slab's top follows the highway deck over it, just under it (the deck's asphalt is its surface): a 1 m
        # slab whose four top corners stand on the deck's profile
        corners = obox_corners((c[0], c[1], 0.0), (L_, 15.0, 0.0), yaw)[:4, :2]
        tops = hw_deck_z(corners[:, 0], corners[:, 1]) - 0.005
        emit_hull("ConcreteDark", [(x, y, z) for (x, y), z in zip(corners, tops)]
                  + [(x, y, z - 1.0) for (x, y), z in zip(corners, tops)], name="u1_roof")
        under = []
        for k in range(k0, k1 + 1, 4):
            z_under = float(hw_deck_z(*P[k])[0]) - 1.005
            under.append(z_under - zr[k])
            emit_box("Concrete", (P[k][0], P[k][1], zr[k]), (0.7, 0.7, z_under - zr[k]), yaw, name=f"u1_pillar_{k}")
        REPORT["u1_clearance_m"] = round(float(min(under)), 2)


def sluice():
    """Where the river leaves through the dike: wing walls along the channel and a gate bridge on the crest."""
    grey = "SLUICE_GATES" not in ART_SITES            # sites/sluice draws it; the collision stays
    for side in (-1, 1):
        pts_side = []
        for y in np.arange(14.0, -26.0, -4.0):
            d, s, off = RIVER.query([[RIVER.P[np.argmin(np.abs(RIVER.P[:, 1] - y))][0], y]])
            p, nn, _ = RIVER.at(s[0])
            pts_side.append((p + nn * side * 25.4, y))
        for k in range(len(pts_side) - 1):
            (a, ya), (b, yb) = pts_side[k], pts_side[k + 1]
            za = max(T.z(*a), BANK) + 0.6
            zb = max(T.z(*b), BANK) + 0.6
            pts = []
            for q, z in ((a, za), (b, zb)):
                for o in (-0.5, 0.5):
                    pts += [(q[0] + o, q[1], WATER_DN - 2.0), (q[0] + o, q[1], z)]
            emit_hull("Concrete", pts, name=f"sluice_wall_{side}_{k}", visual=grey)
    i = np.argmin(np.abs(RIVER.P[:, 1] + 7.0))
    p = RIVER.P[i]
    yaw = math.atan2(RIVER.n[i][1], RIVER.n[i][0])
    emit_box("Concrete", (p[0], p[1], CREST - 0.6), (52.0, 4.0, 0.6), yaw, name="sluice_bridge", visual=grey)
    for k in range(6):
        q = p + RIVER.n[i] * (-20 + k * 8)
        emit_box("Concrete", (q[0], q[1], WATER_DN - 2.0), (1.2, 6.0, CREST - 0.6 - WATER_DN + 2.0), yaw, name=f"sluice_pier_{k}", visual=grey)
        if k < 5:
            g = p + RIVER.n[i] * (-16 + k * 8) + RIVER.t[i] * 1.5
            emit_box("Metal", (g[0], g[1], WATER_DN - 0.5), (6.6, 0.3, CREST - WATER_DN), yaw, name=f"sluice_gate_{k}", visual=grey)
    for side in (-1, 1):
        q = p + RIVER.t[i] * side * 2.0
        emit_box("Metal", (q[0], q[1], CREST), (52.0, 0.1, 1.1), yaw, name=f"sluice_rail_{side}", visual=grey)
    gh = p + RIVER.n[i] * 30.0
    emit_box("Wall", (gh[0], gh[1], CREST - 0.2), (6.0, 5.0, 3.5), yaw, name="sluice_gatehouse", visual=grey)


# ------------------------------------------------------------------ POI greyboxes
def poi_of(cx, cy):
    for p in L["pois"]:
        if p["id"] in ("SHOWHOME",):
            continue
        if point_in_poly(p["poly"], [[cx, cy]])[0]:
            return p["id"]
    return None


def ground_under(poly):
    pts = np.asarray(poly, float)
    xs = np.linspace(pts[:, 0].min(), pts[:, 0].max(), 5)
    ys = np.linspace(pts[:, 1].min(), pts[:, 1].max(), 5)
    X, Y = np.meshgrid(xs, ys)
    z = T.z(X.ravel(), Y.ravel())
    return float(z.min()), float(z.max())


def rect_poly(r):
    x0, y0, x1, y1 = r
    return np.array([[x0, y0], [x1, y0], [x1, y1], [x0, y1]], float)


def greybox_block(name, poly, h, mat="Wall", roof="Roof", phys=None, visual=True):
    zmin, zmax = ground_under(poly)
    emit_prism(mat, poly, zmin - 0.4, zmax + h, name=name, phys=phys, visual=visual)
    # a thin roof cap in the roof colour (visual only)
    if visual:
        emit_prism(roof, poly, zmax + h, zmax + h + 0.15, collide=False)


def canopy(name, r, h, posts=True, mat="Metal", roof="Roof", visual=True):
    x0, y0, x1, y1 = r
    poly = rect_poly(r)
    zmin, zmax = ground_under(poly)
    emit_prism(roof, poly, zmax + h - 0.35, zmax + h, name=name + "_roof", visual=visual)
    if posts:
        for k, (x, y) in enumerate(((x0 + 0.3, y0 + 0.3), (x1 - 0.3, y0 + 0.3), (x1 - 0.3, y1 - 0.3), (x0 + 0.3, y1 - 0.3))):
            emit_box(mat, (x, y, zmin - 0.3), (0.35, 0.35, zmax + h - 0.35 - zmin + 0.3), name=f"{name}_post{k}",
                     visual=visual)


def walls_of(name, poly, h, t=0.3, mat="Concrete", gaps=()):
    poly = np.asarray(poly, float)
    zmin, zmax = ground_under(poly)
    for k in range(len(poly)):
        a, b = poly[k], poly[(k + 1) % len(poly)]
        wall_line(f"{name}_{k}", a, b, zmin - 0.3, zmax + h, t, mat, gaps)


def wall_line(name, a, b, z0, z1, t, mat, gaps=(), kind="solid", visual=True):
    a, b = np.asarray(a, float), np.asarray(b, float)
    L_ = np.linalg.norm(b - a)
    if L_ < 0.05:
        return
    d = (b - a) / L_
    cuts = [0.0]
    for g, w in gaps:
        rel = (np.asarray(g) - a) @ d
        across = abs((np.asarray(g) - a) @ np.array([-d[1], d[0]]))
        if -w < rel < L_ + w and across < 3.0:
            cuts += [rel - w / 2, rel + w / 2]
    cuts.append(L_)
    for k in range(0, len(cuts) - 1, 2):
        s0, s1 = max(0.0, cuts[k]), min(L_, cuts[k + 1])
        if s1 - s0 < 0.2:
            continue
        c = a + d * (s0 + s1) / 2
        emit_box(mat, (c[0], c[1], z0), (s1 - s0, t, z1 - z0), math.atan2(d[1], d[0]), name=f"{name}_{k}", kind=kind,
                 visual=visual)


def fence(name, poly, h=2.4, gaps=(), closed=True):
    """A palisade or mesh fence: posts + rails (visual), one player clip per side (bullets and sight pass)."""
    poly = np.asarray(poly, float)
    n = len(poly) if closed else len(poly) - 1
    for k in range(n):
        a, b = poly[k], poly[(k + 1) % len(poly)]
        za, zb = T.z(*a), T.z(*b)
        wall_line(f"{name}_{k}", a, b, min(za, zb) - 0.3, max(za, zb) + h, 0.12, "MetalDark", gaps, kind="player_clip",
                  visual=False)
        L_ = np.linalg.norm(b - a)
        d = (b - a) / max(L_, 1e-6)
        m = max(1, int(L_ / 2.5))
        for i in range(m + 1):
            q = a + d * L_ * i / m
            if any(np.linalg.norm(q - np.asarray(g)) < w / 2 for g, w in gaps):
                continue
            emit_box("MetalDark", (q[0], q[1], T.z(*q) - 0.2), (0.08, 0.08, h + 0.2), collide=False)
        for zz in (0.25, h - 0.2):
            seg_gapped(a, b, za, zb, zz, gaps)


def seg_gapped(a, b, za, zb, zz, gaps):
    L_ = np.linalg.norm(b - a)
    d = (b - a) / max(L_, 1e-6)
    cuts = [0.0]
    for g, w in gaps:
        rel = (np.asarray(g) - a) @ d
        across = abs((np.asarray(g) - a) @ np.array([-d[1], d[0]]))
        if 0 < rel < L_ and across < 3.0:
            cuts += [rel - w / 2, rel + w / 2]
    cuts.append(L_)
    for k in range(0, len(cuts) - 1, 2):
        s0, s1 = max(0.0, cuts[k]), min(L_, cuts[k + 1])
        if s1 - s0 < 0.3:
            continue
        # rails follow the ground in pieces of at most 2.5 m (one per post bay), not a straight line from end to end
        m = max(1, int(math.ceil((s1 - s0) / 2.5)))
        for i in range(m):
            p0, p1 = a + d * (s0 + (s1 - s0) * i / m), a + d * (s0 + (s1 - s0) * (i + 1) / m)
            z0, z1 = float(T.z(*p0)), float(T.z(*p1))
            beam("MetalDark", (p0[0], p0[1], z0 + zz), (p1[0], p1[1], z1 + zz), 0.05, 0.06, collide=False)


# Sites whose art is its own kit scene (sites/<site>/<site>.py writes kit/<site>.glb): their greyboxes here are
# collision only. Take a site out of the table to draw its greyboxes again (and take its scene off the manifest).
ART_SITES = {"GAS": "kit/gas_station.glb", "SUBSTATION": "kit/substation.glb", "FARM": "kit/farm.glb",
             "HUT": "kit/hut.glb", "SLUICE": "kit/sluice_house.glb", "CHAPEL": "kit/chapel.glb", "FIELD": "kit/field.glb",
             "SLUICE_GATES": "kit/sluice.glb"}
# field structures an art site covers, by rectangle: the block the chapel stands in, then sites/field's six
ART_RECTS = {(276.0, 522.0, 282.0, 528.0), (268.0, 228.0, 271.0, 231.0), (512.0, 300.0, 520.0, 306.0),
             (1000.0, 790.0, 1016.0, 800.0), (1222.0, 214.0, 1232.0, 222.0), (80.0, 240.0, 96.0, 252.0),
             (200.0, 292.0, 236.0, 308.0)}

HEIGHT = {
    # (poi, style) -> height above the highest ground under the footprint; per-rect overrides below
    ("FARM", "bldg"): 7.0, ("FARM", "canopy"): 6.0, ("HUT", "bldg"): 4.0, ("CONTAINER", "bldg"): 3.0,
    ("CONTAINER", "low"): 2.4, ("CONTAINER", "skip"): 2.5, ("CONTAINER", "canopy"): 4.5, ("PLANT", "bldg"): 6.0,
    ("SUBSTATION", "low"): 2.8, ("SUBSTATION", "bldg"): 3.2, ("STORAGE", "bldg"): 3.0, ("GAS", "bldg"): 4.5,
    ("GAS", "canopy"): 5.0, ("SLUICE", "bldg"): 7.0,
}
OVERRIDE = {
    # rect (rounded) -> height: the plant's control building (roof 10.5) and pump house (7), the farm barn (9),
    # the storage indoor block (7), the office (3.5)
    (828.0, 357.0, 870.0, 387.0): 10.5, (654.0, 331.0, 684.0, 359.0): 7.0, (202.0, 376.0, 254.0, 388.0): 9.0,
    (1189.0, 796.0, 1211.0, 878.0): 7.0, (1129.0, 767.0, 1145.0, 780.0): 3.5,
}


def pois():
    n = 0
    for k, s in enumerate(L["structures"]):
        if s.get("poi") == "SHOWHOME":
            continue
        if "rect" in s and fill_layout.replaced(s["rect"]):
            continue                                  # --- fill: fill.py rebuilds it (the beehives, the field barn)
        if "rect" in s:
            r = s["rect"]
            cx, cy = (r[0] + r[2]) / 2, (r[1] + r[3]) / 2
            poly = rect_poly(r)
        else:
            cx, cy, rad = s["circle"]
            poly = circle(cx, cy, rad, 20)
        if in_v3(np.array([cx]), np.array([cy]), -6.0)[0]:
            continue                                  # Showhome v3 (snapshot below) owns this ground
        if FLAT[0] < cx < FLAT[2] and FLAT[1] < cy < FLAT[3] and s["style"] in ("plot", "pit", "heap", "shell", "low",
                                                                                  "bldg"):
            continue                                  # the layout's worksite sketch inside the v3 footprint
        poi = poi_of(cx, cy)
        if poi == "PLANT":
            continue                                  # plant.py builds the water treatment plant
        if poi == "CONTAINER" or container_park.owns(cx, cy):
            continue                                  # container_park.py builds the recycling park and its gate
        # --- storage (self-storage, phase B) ---
        if poi == "STORAGE":
            continue                                  # storage.py builds the self-storage site
        # --- end storage ---
        st = s["style"]
        name = f"{(poi or 'field').lower()}_{st}_{k}"
        key = tuple(round(v, 0) for v in s.get("rect", (0, 0, 0, 0)))
        if st == "tank":
            if poi == "FARM":
                zmin, zmax = ground_under(poly)
                grey = "FARM" not in ART_SITES
                emit_prism("Tank", circle(cx, cy, rad, 18), zmin - 0.3, zmax + 15.5, name="farm_silo", visual=grey)
                cone = [(x, y, zmax + 15.5) for x, y in circle(cx, cy, rad, 18)] + [(cx, cy, zmax + 18.0)]
                emit_hull("Roof", cone, name="farm_silo_top", visual=grey)
            else:
                clarifier(name, cx, cy, rad)
        elif st == "egg":
            egg(name, cx, cy, rad)
        elif st == "basin":
            basin(name, s["rect"])
        elif st == "bed":
            walls_of(name, poly, 0.8, 0.3, "Concrete")
        elif st == "deck":
            zmin, zmax = ground_under(poly)
            emit_prism("Concrete", poly, zmin - 0.3, zmax + 2.5, name=name)
        elif st == "ramp":
            ramp(name, s["rect"])
        elif st == "skip":
            zmin, zmax = ground_under(poly)
            emit_prism("Metal", poly, zmin - 0.2, zmax + 2.5, name=name)
        elif st == "canopy":
            h = HEIGHT.get((poi, st), 3.5)
            if poi == "CONTAINER":
                greybox_block(name, poly, 4.5, "Metal")             # the e-waste shed, closed for now
            else:
                canopy(name, s["rect"], h, visual=poi not in ART_SITES and key not in ART_RECTS)
        elif st == "vehicle":
            if poi is None:
                continue                              # the finish places catalog vehicles there (dress.machines())
            r = s["rect"]
            lx, ly = r[2] - r[0], r[3] - r[1]
            yaw = 0.0 if lx >= ly else math.pi / 2
            big = max(lx, ly)
            rng = np.random.default_rng(k)
            kind = "lorry" if big > 9 else ("van" if big > 6 else "car")
            vehicle((cx, cy), yaw, rng, name, kind=kind)
        elif st == "low":
            h = HEIGHT.get((poi, st), 1.3)
            greybox_block(name, poly, h, "Metal" if poi == "SUBSTATION" else "Concrete", visual=poi not in ART_SITES)
        elif st == "bldg":
            h = OVERRIDE.get(key, HEIGHT.get((poi, st), 5.0))
            mat = "Brick" if poi == "FARM" else ("Wood" if poi in ("HUT",) else "Wall")
            greybox_block(name, poly, h, mat, visual=poi not in ART_SITES and key not in ART_RECTS)
        else:
            continue
        n += 1
    REPORT["poi_structures"] = n
    plant.build(sys.modules[__name__])
    container_park.build(sys.modules[__name__])
    # --- storage (self-storage, phase B) ---
    storage.build(sys.modules[__name__])
    # --- end storage ---
    fill.build(sys.modules[__name__])               # --- fill
    poi_extras()


def clarifier(name, cx, cy, r):
    zmin, zmax = ground_under(circle(cx, cy, r, 12))
    ring = circle(cx, cy, r, 24)
    inner = circle(cx, cy, r - 0.4, 24)
    for k in range(24):
        a0, a1, b0, b1 = ring[k], ring[(k + 1) % 24], inner[k], inner[(k + 1) % 24]
        pts = [(*p, z) for p in (a0, a1, b0, b1) for z in (zmin - 0.3, zmax + 1.5)]
        emit_hull("Tank", pts, name=f"{name}_rim_{k}")
    wat = circle(cx, cy, r - 0.4, 24)
    B.add("Water", np.column_stack([wat, np.full(24, zmax + 0.9)]), [tuple(range(24))], wat / 6.0,
          normals=np.tile([0, 0, 1.0], (24, 1)))
    emit_box("Metal", (cx, cy, zmax + 1.5), (2 * r, 1.2, 0.25), 0.6, name=f"{name}_bridge")


def egg(name, cx, cy, r):
    zmin, zmax = ground_under(circle(cx, cy, r, 12))
    pts = []
    H_ = 20.0
    for i in range(1, 12):
        th = math.pi * i / 12
        z = zmax + 1.0 + (1 - math.cos(th)) / 2 * H_
        rad = r * math.sin(th) * (1.0 + 0.12 * math.sin(th * 2))
        for x, y in circle(cx, cy, rad, 16, phase=i * 0.2):
            pts.append((x, y, z))
    pts += [(cx, cy, zmax + 1.0), (cx, cy, zmax + 1.0 + H_)]
    emit_hull("Tank", pts, name=name, smooth=True)
    emit_prism("Concrete", circle(cx, cy, r * 0.75, 16), zmin - 0.3, zmax + 1.2, name=name + "_base")


def basin(name, r):
    """The aeration basin: sunk 3.3 m into the yard (terrain.py), perimeter walls, three catwalk dividers at +1.5,
    water 0.3 m deep on the lane floors, a ramp out of each lane."""
    x0, y0, x1, y1 = r
    zmin, zmax = ground_under(rect_poly((x0 - 4, y0 - 4, x1 + 4, y1 + 4)))
    yard = float(np.median(T.z(np.array([x0 - 3, x1 + 3, x0 - 3, x1 + 3]), np.array([y0 - 3, y0 - 3, y1 + 3, y1 + 3]))))
    floor = yard - 3.3
    poly = rect_poly(r)
    for k in range(4):
        a, b = poly[k], poly[(k + 1) % 4]
        wall_line(f"{name}_wall_{k}", a, b, floor - 0.3, yard + 1.0, 0.8, "Concrete")
    lane = (x1 - x0) / 4
    for k in range(1, 4):
        x = x0 + k * lane
        emit_box("Concrete", (x, (y0 + y1) / 2, floor - 0.3), (1.2, y1 - y0, yard + 1.5 - floor + 0.3), name=f"{name}_div_{k}")
    for k in range(4):
        xa, xb = x0 + k * lane + 0.9, x0 + (k + 1) * lane - 0.9
        wat = np.array([[xa, y0 + 0.5], [xb, y0 + 0.5], [xb, y1 - 0.5], [xa, y1 - 0.5]])
        B.add("Water", np.column_stack([wat, np.full(4, floor + 0.3)]), [(0, 1, 2, 3)], wat / 6.0,
              normals=np.tile([0, 0, 1.0], (4, 1)))
        # ramp along the north wall of the lane: rises from the floor to the yard over 8 m
        ys, ye = y1 - 0.6 - 8.0, y1 - 0.6
        xm = (xa + xb) / 2
        pts = [(xm - 1.2, ys, floor), (xm + 1.2, ys, floor), (xm - 1.2, ye, floor), (xm + 1.2, ye, floor),
               (xm - 1.2, ye, yard + 0.05), (xm + 1.2, ye, yard + 0.05)]
        emit_hull("Concrete", pts, name=f"{name}_ramp_{k}")


def ramp(name, r):
    x0, y0, x1, y1 = r
    zmin, zmax = ground_under(rect_poly(r))
    top = zmax + 2.5
    pts = [(x0, y0, zmin - 0.2), (x1, y0, zmin - 0.2), (x0, y1, zmin - 0.2), (x1, y1, zmin - 0.2),
           (x0, y0, zmax + 0.02), (x1, y0, zmax + 0.02), (x0, y1, top), (x1, y1, top)]
    emit_hull("Concrete", pts, name=name)


def poi_extras():
    pois_ = {p["id"]: p for p in L["pois"]}
    # perimeter fences with their gates
    plant = pois_["PLANT"]["poly"]
    # --- storage (self-storage, phase B): storage.py builds its fence, gates and roof access ---
    # --- end storage ---
    sb = rect_poly(pois_["SUBSTATION"]["rect"])
    fence("substation_fence", sb, 2.4, gaps=[((1139.0, 235.0), 7.0), ((1201.0, 185.0), 5.0)])
    # the gas station's pump islands, car-wash tunnel, price pylon: collision only, drawn by its own kit scene
    # (sites/gas_station/gas_station.py; ART_SITES)
    grey = "GAS" not in ART_SITES
    for k in range(3):
        x = 1213.0 + k * 10.0
        emit_box("Concrete", (x + 2.5, 596.0, T.z(x + 2.5, 596.0) - 0.2), (4.0, 1.2, 1.2), name=f"gas_island_{k}",
                 visual=grey)
        if grey:
            emit_box("Metal", (x + 2.5, 596.0, T.z(x + 2.5, 596.0) + 1.0), (0.8, 0.6, 1.0), collide=False)
    # the car-wash tunnel: two walls and a roof (the layout's rect is its footprint, replaced here)
    zt = T.z(1235.0, 627.0)
    for y in (622.15, 631.85):
        emit_box("Wall", (1235.0, y, zt - 0.3), (52.0, 0.3, 4.3), name=f"gas_wash_wall_{y}", visual=grey)
    emit_box("Roof", (1235.0, 627.0, zt + 4.0), (52.0, 10.0, 0.3), name="gas_wash_roof", visual=grey)
    lm = {m["id"]: m for m in L["landmarks"]}
    px, py = lm["PYLON_SIGN"]["at"]
    zp = T.z(px, py)
    emit_box("Metal", (px, py, zp - 0.3), (0.8, 0.8, 12.3), name="gas_price_pylon", visual=grey)
    if grey:
        emit_box("Accent", (px, py, zp + 8.0), (3.2, 0.7, 4.0), name="gas_price_sign", collide=False)
    # chapel at the farm-lane junction
    cx, cy = lm["CHAPEL"]["at"]
    zc = T.z(cx, cy)
    grey = "CHAPEL" not in ART_SITES
    emit_box("Wall", (cx, cy, zc - 0.3), (4.0, 5.0, 3.8), name="chapel", visual=grey)
    emit_hull("Roof", [(cx - 2.3, cy - 2.8, zc + 3.5), (cx + 2.3, cy - 2.8, zc + 3.5), (cx - 2.3, cy + 2.8, zc + 3.5),
                       (cx + 2.3, cy + 2.8, zc + 3.5), (cx, cy - 2.8, zc + 5.6), (cx, cy + 2.8, zc + 5.6)], name="chapel_roof",
              visual=grey)
    # the cranes are Showhome v3 props now (its placements); none of our own
    for cid in ():
        c = lm[cid]
        x, y = c["at"]
        z = T.z(x, y)
        emit_box("Accent", (x, y, z - 0.5), (1.8, 1.8, 42.5), name=f"{cid.lower()}_mast")
        jx, jy = c["jib_to"]
        d = np.array([jx - x, jy - y])
        d /= np.linalg.norm(d)
        tip = np.array([x, y]) + d * 48.0
        cnt = np.array([x, y]) - d * 14.0
        beam("Accent", (cnt[0], cnt[1], z + 40.0), (tip[0], tip[1], z + 40.0), 1.4, 1.6, collide=False)
        emit_box("ConcreteDark", (cnt[0], cnt[1], z + 37.5), (4.0, 3.0, 2.5), math.atan2(d[1], d[0]), collide=False)
        emit_box("Metal", (x, y, z + 42.0), (3.0, 3.0, 3.0), collide=False)
    # X6: the culvert headwall in the dike's inner slope, X3: the sluice-house jetty on the east bank
    x6 = next(e for e in L["extracts"] if e["id"] == "X6")["at"]
    zc6 = T.z(x6[0], 7.0)
    emit_box("Concrete", (x6[0], 4.0, zc6 - 0.6), (6.0, 1.2, 3.6), name="x6_headwall")
    disc = circle(x6[0], 3.38, 0.55, 12)
    B.add("MetalDark", np.column_stack([disc[:, 0], np.full(12, 3.38), zc6 + 0.25 + (disc[:, 1] - 3.38)]),
          [tuple(range(12))], np.zeros((12, 2)), normals=np.tile([0, -1.0, 0], (12, 1)))
    jx = river_x(22.0)
    emit_box("Wood", ((jx + 20.7 + jx + 27.5) / 2, 22.0, BANK - 0.25), (6.8, 3.0, 0.35), name="x3_jetty")
    for k in range(3):
        emit_box("Wood", (jx + 21.0 + k * 2.6, 20.6, WATER_DN - 1.0), (0.25, 0.25, BANK - WATER_DN + 0.7), collide=False)
        emit_box("Wood", (jx + 21.0 + k * 2.6, 23.4, WATER_DN - 1.0), (0.25, 0.25, BANK - WATER_DN + 0.7), collide=False)
    emit_box("Metal", (jx + 21.4, 23.0, BANK + 0.1), (0.3, 0.3, 1.4), name="x3_call_post")
    # hut high seat at the clearing edge
    hx, hy = pois_["HUT"]["node"]
    sx, sy = hx + 18.0, hy - 8.0
    zs = T.z(sx, sy)
    grey = "HUT" not in ART_SITES
    for k, (dx, dy) in enumerate(((-0.9, -0.9), (0.9, -0.9), (0.9, 0.9), (-0.9, 0.9))):
        emit_box("Wood", (sx + dx, sy + dy, zs - 0.3), (0.18, 0.18, 4.6), name=f"hut_seat_leg_{k}", visual=grey)
    emit_box("Wood", (sx, sy, zs + 3.4), (2.4, 2.4, 0.15), name="hut_seat_floor", visual=grey)
    if grey:
        emit_box("Wood", (sx, sy, zs + 5.0), (2.6, 2.6, 0.15), name="hut_seat_roof", collide=False)


# ------------------------------------------------------------------ the field furniture
def hay():
    rng = np.random.default_rng(9)
    n = 0
    road_pts, road_half = road_points()
    road_tree = cKDTree(road_pts)
    for k, (x, y) in enumerate(L["hay"]):
        if in_v3(np.array([x]), np.array([y]))[0]:
            continue
        # --- storage (self-storage, phase B): no hay stack inside the storage site (the layout put one in its yard)
        if storage.owns(x, y):
            continue
        # --- end storage ---
        if fill_layout.cleared(x, y, 2.0) or any(math.hypot(x - hx, y - hy) < 0.5 for hx, hy in fill_layout.HAY_MOVED):
            continue                                  # --- fill: its footprints, and the stacks it moved
        yaw = rng.uniform(0, math.pi)
        # not on a road or path, nor on the river's bank (after its random draw, so the others keep their yaw)
        d_road, i_road = road_tree.query([x, y])
        if d_road < road_half[min(i_road, len(road_half) - 1)] + 3.0 or RIVER.query([[x, y]])[0][0] < 30.0:
            continue
        # the finish (DIRECTION_LOG 40): catalog bale stacks where the greybox stacks stood (dress.hay_stacks())
        HAY_SPOTS.append((k, float(x), float(y), float(yaw)))
        n += 1
    REPORT["hay_stacks"] = n


HAY_SPOTS = []          # (layout index, x, y, yaw rad) of the hay stacks, for dress.py


def field_structures():
    # handled with the POI structures (the layout lists them in `structures` too); add the bus shelter's back wall
    pass


def powerline():
    pts = np.asarray(L["powerline"], float)
    tops = []
    for k, (x, y) in enumerate(pts):
        if not in_grid(np.array([x]), np.array([y]), 4.0)[0]:
            continue
        z = T.z(x, y)
        nxt = pts[min(k + 1, len(pts) - 1)] - pts[max(k - 1, 0)]
        yaw = math.atan2(nxt[1], nxt[0]) + math.pi / 2
        ca, sa = math.cos(yaw), math.sin(yaw)

        def rot(dx, dy):
            return (x + dx * ca - dy * sa, y + dx * sa + dy * ca)

        legs = [(-3, -3), (3, -3), (3, 3), (-3, 3)]
        for i, (dx, dy) in enumerate(legs):
            bx, by = rot(dx, dy)
            tx, ty = rot(dx * 0.25, dy * 0.25)
            pts_ = []
            for (px, py, pz) in ((bx, by, z - 0.4), (tx, ty, z + 24.0)):
                for ox, oy in ((-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)):
                    pts_.append((px + ox, py + oy, pz))
            emit_hull("PGalv", pts_, name=f"pylon_{k}_leg_{i}", collide=True)      # galvanised (the finish)
        for h_, w in ((18.0, 7.0), (22.5, 5.0)):
            a, b = rot(-w, 0), rot(w, 0)
            beam("PGalv", (a[0], a[1], z + h_), (b[0], b[1], z + h_), 0.6, 0.8, collide=False)
        for hh in (6.0, 12.0):
            sc = 1.0 - 0.75 * hh / 24.0
            ring = [rot(dx * sc, dy * sc) for dx, dy in legs]
            for i in range(4):
                a, b = ring[i], ring[(i + 1) % 4]
                beam("PGalv", (a[0], a[1], z + hh), (b[0], b[1], z + hh), 0.15, 0.15, collide=False)
        tops.append([(*rot(-6.5, 0), z + 17.6), (*rot(6.5, 0), z + 17.6), (*rot(-4.5, 0), z + 22.1),
                     (*rot(4.5, 0), z + 22.1), (*rot(0, 0), z + 25.0)])
    for a, b in zip(tops[:-1], tops[1:]):
        for pa, pb in zip(a, b):
            wire(np.array(pa), np.array(pb), 3.5)
    REPORT["pylons"] = len(tops)


def wire(a, b, sag):
    m = 24
    t = np.linspace(0, 1, m + 1)
    P = a[None, :] * (1 - t[:, None]) + b[None, :] * t[:, None]
    P[:, 2] -= sag * 4 * t * (1 - t)
    d = b[:2] - a[:2]
    n = np.array([-d[1], d[0]]) / np.linalg.norm(d) * 0.04
    V = np.vstack([P + [n[0], n[1], 0], P - [n[0], n[1], 0], P + [0, 0, 0.05], P - [0, 0, 0.05]])
    faces = []
    for k in range(m):
        faces.append((k, k + 1, m + 1 + k + 1, m + 1 + k))
        faces.append((2 * (m + 1) + k, 2 * (m + 1) + k + 1, 3 * (m + 1) + k + 1, 3 * (m + 1) + k))
    uv = np.zeros((len(V), 2))
    B.add("MetalDark", V, faces, uv, normals=np.tile([0, 0, 1.0], (len(V), 1)), key_xy=(a[:2] + b[:2]) / 2)


def boundary():
    """The south dike's crest fence, the east industrial edge (palisade, warehouses, the roadblock)."""
    for x in np.arange(-110.0, 1410.0, 3.0):
        z = T.z(x, -7.5)
        emit_box("MetalDark", (x, -7.5, z - 0.2), (0.1, 0.1, 1.5), collide=False)
    for x0 in np.arange(-110.0, 1407.0, 30.0):
        beam("MetalDark", (x0, -7.5, CREST + 1.15), (x0 + 30.0, -7.5, CREST + 1.15), 0.06, 0.08, collide=False)
        beam("MetalDark", (x0, -7.5, CREST + 0.5), (x0 + 30.0, -7.5, CREST + 0.5), 0.05, 0.06, collide=False)
    road_y = float(np.interp(1301.0, *np.asarray(next(r for r in L["roads"] if r["id"] == "OLD_ROAD")["line"]).T))
    fence("east_palisade", np.array([[1301.0, 560.0], [1301.0, 940.0]]), 2.6, gaps=[((1301.0, road_y), 12.0)],
          closed=False)
    rng = np.random.default_rng(3)
    for k, (y0, y1) in enumerate(((560.0, 640.0), (660.0, 760.0), (780.0, 930.0))):
        x0 = 1312.0 + rng.uniform(0, 12)
        poly = rect_poly((x0, y0, x0 + 55.0, y1))
        zmin, zmax = ground_under(poly)
        emit_prism("Metal", poly, zmin - 0.5, zmax + 11.0 + k * 1.5, collide=False)
        emit_prism("Roof", poly, zmax + 11.0 + k * 1.5, zmax + 11.4 + k * 1.5, collide=False)
    road = next(r for r in L["roads"] if r["id"] == "OLD_ROAD")
    end = np.asarray(road["line"], float)
    j = np.argmin(np.abs(end[:, 0] - 1293.0))
    p = end[j]
    for k in range(5):
        y = p[1] - 5.0 + k * 2.4
        emit_box("Concrete", (1293.0 + (k % 2) * 0.8, y, T.z(1293.0, y) - 0.05), (0.7, 2.0, 0.9), 0.0,
                 name=f"roadblock_{k}")


# ------------------------------------------------------------------ hedgerows (collision; the shrubs are vegetation)
HEDGE_GAPS = []
HEDGE_CLEAR = []        # per hedgerow: where it stops for a road, a path, the river or the highway (DIRECTION_LOG 38)


def road_points():
    """Every drawn road and path's centre, every metre, with its half width: (points, half widths)."""
    pts, half = [], []
    for r in all_roads():
        P, _ = resample(r["line"], 1.0)
        if len(P) < 2:
            continue
        keep = road_keep(r, P)
        pts.append(P[keep])
        half.append(np.full(int(keep.sum()), r["width"] / 2.0))
    return np.vstack(pts), np.concatenate(half)


def hedge_clearings(a, d, L_, roads_):
    """Stretches (centre, width along the hedgerow) where a hedgerow must not stand: across or along a road or path
    (with a metre each side), in the river channel and on its banks, in the highway corridor."""
    pts, half = roads_
    t = np.arange(0.0, L_ + 0.25, 0.5)
    Q = a + d[None, :] * t[:, None]
    dist, idx = cKDTree(pts).query(Q)
    bad = dist < half[np.minimum(idx, len(half) - 1)] + 1.0
    dr, _, _ = RIVER.query(Q)
    _, _, oh = HW.query(Q)
    bad |= (dr < 28.0) | (np.abs(oh) < 30.0)
    out = []
    k = 0
    while k < len(t):
        if not bad[k]:
            k += 1
            continue
        j = k
        while j + 1 < len(t) and bad[j + 1]:
            j += 1
        t0, t1 = t[k] - 0.5, t[j] + 0.5
        out.append(((t0 + t1) / 2, t1 - t0))
        k = j + 1
    return out


def hedgerows():
    rng = np.random.default_rng(12)
    segs = 0
    roads_ = road_points()
    for hi, h in enumerate(L["hedgerows"]):
        P = np.asarray(h, float)
        a, b = P[0], P[-1]
        L_ = np.linalg.norm(b - a)
        d = (b - a) / L_
        # one walk-through gap every ~45 m (at least one per hedgerow longer than 30 m)
        gaps = []
        if L_ > 30:
            m = max(1, int(L_ / 45))
            for g in range(m):
                gaps.append((L_ * (g + 0.5) / m + rng.uniform(-6, 6), 3.5))
        gaps += container_park.hedge_gaps(a, d, L_)          # the park's gates through a hedge on its fence line
        gaps += fill_layout.hedge_cuts(a, d, L_)             # --- fill: its cuts through a hedgerow
        HEDGE_GAPS.append((a, d, L_, gaps))
        clear = hedge_clearings(a, d, L_, roads_)            # roads and paths pass, the river and the highway stay clear
        HEDGE_CLEAR.append(clear)
        gaps = gaps + clear
        # the hedge minus its gaps, in pieces of at most 8 m
        spans = [(0.0, L_)]
        for g, w in gaps:
            nxt = []
            for s0, s1 in spans:
                g0, g1 = g - w / 2, g + w / 2
                if g1 <= s0 or g0 >= s1:
                    nxt.append((s0, s1))
                else:
                    nxt += [(s0, max(s0, g0)), (min(s1, g1), s1)]
            spans = [(s0, s1) for s0, s1 in nxt if s1 - s0 > 0.3]
        for s0, s1 in spans:
            m = max(1, int(math.ceil((s1 - s0) / 8.0)))
            for k in range(m):
                e0, e1 = s0 + (s1 - s0) * k / m, s0 + (s1 - s0) * (k + 1) / m
                c = a + d * (e0 + e1) / 2
                zz = T.z(*(a + d * e0)), T.z(*(a + d * e1)), T.z(*c)
                emit_box("Hedge", (c[0], c[1], min(zz) - 0.3), (e1 - e0, 1.5, 2.6 + max(zz) - min(zz)),
                         math.atan2(d[1], d[0]), name=f"hedge_{hi}", visual=False)
                segs += 1
    REPORT["hedgerow_segments"] = segs


# ------------------------------------------------------------------ Showhome v3 greybox snapshot
def showhome_v3():
    """Showhome v3's fixed collision, drawn as greybox hulls by material (the real kit drops in later; the game
    loads the same collision files, so the greybox and the collision always match)."""
    mats = dict(concrete="Concrete", cladding="Clad", drywall="Wall", brick="Brick", wood_thin="Wood", wood_thick="Wood",
                metal_heavy="Metal", sheet_metal="Metal", glass="Glass", grass="Lawn", soil="Dirt", gravel="Gravel",
                paving="Paving", asphalt="Asphalt", sand="Dirt", foliage_dense="Hedge", foliage_thin="Hedge",
                plastic="Accent", fabric="Accent", water="Water")
    n = 0
    files = []
    for f in ("collision.json", os.path.join("extension", "collision.json")):
        path = os.path.join(V3_DIR, f)
        if not os.path.exists(path):
            continue
        files.append(f.replace("\\", "/"))
        for v in json.load(open(path, encoding="utf-8"))["volumes"]:
            pts = np.asarray(v["vertices"], float)
            if len(pts) < 4:
                continue
            try:
                h = ConvexHull(pts)
            except Exception:
                continue
            faces = []
            for s, eq in zip(h.simplices, h.equations):
                a, b, c = pts[s]
                if np.dot(np.cross(b - a, c - a), eq[:3]) < 0:
                    s = s[::-1]
                faces.append(tuple(s))
            mat = mats.get(v["phys"], "Concrete")
            vv, ff, uv = box_uv(pts, faces, mat_uv_scale(mat))
            B.add(mat, vv, ff, uv)
            n += 1
    REPORT["showhome_v3_volumes_drawn"] = n
    return files


# ------------------------------------------------------------------ vegetation scatter
VARIANTS = [v["id"] for v in SPECIES["variants"]]
VI = {v: i for i, v in enumerate(VARIANTS)}
MIX = {
    "NORTH_WOODS": dict(oak_a=0.21, oak_b=0.17, oak_snag=0.03, birch_a=0.15, birch_b=0.1, pine_a=0.2, pine_b=0.14),
    "RIVERSIDE_WOODS": dict(oak_a=0.2, oak_b=0.18, oak_snag=0.03, birch_a=0.2, birch_b=0.14, poplar=0.25),
    "WEST_WOODS": dict(pine_a=0.45, pine_b=0.35, birch_a=0.1, oak_b=0.1),
    "SOUTH_WOODS": dict(oak_a=0.34, oak_b=0.28, oak_snag=0.04, birch_a=0.2, birch_b=0.14),
    "PLANTWOOD": dict(oak_b=0.3, birch_a=0.3, birch_b=0.2, poplar=0.2),
    "PYLONWOOD": dict(pine_a=0.3, pine_b=0.3, birch_a=0.2, oak_b=0.2),
    "SE_WOOD": dict(oak_a=0.3, oak_b=0.3, pine_a=0.2, birch_a=0.2),
    "NE_WOOD": dict(oak_a=0.24, oak_b=0.19, oak_snag=0.03, pine_a=0.2, pine_b=0.14, birch_a=0.2),
    "EAST_WOODS": dict(oak_a=0.3, oak_b=0.3, birch_a=0.2, birch_b=0.2),
}
COPSE = dict(oak_a=0.35, oak_b=0.35, birch_a=0.15, birch_b=0.15)


def poisson(poly, r, rng, k=18):
    """Bridson Poisson-disc samples inside a polygon (min distance r)."""
    poly = np.asarray(poly, float)
    lo, hi = poly.min(0), poly.max(0)
    cell = r / math.sqrt(2)
    gw, gh = int((hi[0] - lo[0]) / cell) + 1, int((hi[1] - lo[1]) / cell) + 1
    grid = -np.ones((gh, gw), int)
    pts = []
    from matplotlib.path import Path as MPath
    path = MPath(poly)
    for _ in range(200):
        p = lo + rng.random(2) * (hi - lo)
        if path.contains_point(p):
            break
    else:
        return np.zeros((0, 2))
    active = [0]
    pts.append(p)
    grid[int((p[1] - lo[1]) / cell), int((p[0] - lo[0]) / cell)] = 0
    while active:
        i = active[rng.integers(0, len(active))]
        base = pts[i]
        found = False
        for _ in range(k):
            ang = rng.uniform(0, 2 * math.pi)
            rad = rng.uniform(r, 2 * r)
            q = base + np.array([math.cos(ang), math.sin(ang)]) * rad
            if not (lo[0] <= q[0] < hi[0] and lo[1] <= q[1] < hi[1]):
                continue
            gx, gy = int((q[0] - lo[0]) / cell), int((q[1] - lo[1]) / cell)
            ok = True
            for yy in range(max(0, gy - 2), min(gh, gy + 3)):
                for xx in range(max(0, gx - 2), min(gw, gx + 3)):
                    j = grid[yy, xx]
                    if j >= 0 and np.sum((pts[j] - q) ** 2) < r * r:
                        ok = False
                        break
                if not ok:
                    break
            if ok and path.contains_point(q):
                pts.append(q)
                grid[gy, gx] = len(pts) - 1
                active.append(len(pts) - 1)
                found = True
                break
        if not found:
            active.remove(i)
    return np.asarray(pts)


class Exclusion:
    """Where nothing grows: roads, POIs, the Showhome zone, the river channel, the highway corridor, clearings."""

    def __init__(self):
        pts = []
        rad = []
        for r in all_roads():
            P, _ = resample(r["line"], 1.0)
            pts.append(P)
            rad.append(np.full(len(P), r["width"] / 2 + (2.5 if r["kind"] in ("main", "street", "gravel") else 1.2)))
        self.road_tree = cKDTree(np.vstack(pts))
        self.road_r = np.concatenate(rad)
        self.max_r = float(self.road_r.max())
        self.pois = [p for p in L["pois"] if p["id"] not in ("SHOWHOME", "WORKSITE")]

    def ok(self, P, trunk_r=1.0):
        P = np.atleast_2d(P)
        keep = np.ones(len(P), bool)
        d, i = self.road_tree.query(P, distance_upper_bound=self.max_r + trunk_r)
        hit = np.isfinite(d)
        keep[hit] &= d[hit] > self.road_r[np.minimum(i[hit], len(self.road_r) - 1)] + trunk_r
        dr, _, _ = RIVER.query(P)
        keep &= dr > 27.5 + trunk_r
        _, _, oh = HW.query(P)
        keep &= np.abs(oh) > 31.0 + trunk_r
        keep &= ~((P[:, 0] > FLAT[0] - 4) & (P[:, 0] < FLAT[2] + 4) & (P[:, 1] > FLAT[1] - 4) & (P[:, 1] < FLAT[3] + 4))
        for p in self.pois:
            poly = np.asarray(p["poly"], float)
            lo, hi = poly.min(0) - 6, poly.max(0) + 6
            box = (P[:, 0] > lo[0]) & (P[:, 0] < hi[0]) & (P[:, 1] > lo[1]) & (P[:, 1] < hi[1])
            if box.any():
                keep[box] &= ~point_in_poly(poly, P[box]) | (p["id"] == "HUT")
        for cx, cy, r in L["clearings"]:
            keep &= np.hypot(P[:, 0] - cx, P[:, 1] - cy) > r
        for e in L["extracts"]:
            keep &= np.hypot(P[:, 0] - e["at"][0], P[:, 1] - e["at"][1]) > 12.0
        for s in L["spawns"]:
            x0, y0, x1, y1 = s["rect"]
            keep &= ~((P[:, 0] > x0 - 6) & (P[:, 0] < x1 + 6) & (P[:, 1] > y0 - 6) & (P[:, 1] < y1 + 6))
        for st in L["structures"]:
            if "rect" in st:
                x0, y0, x1, y1 = st["rect"]
                keep &= ~((P[:, 0] > x0 - 3) & (P[:, 0] < x1 + 3) & (P[:, 1] > y0 - 3) & (P[:, 1] < y1 + 3))
        for x0, y0, x1, y1 in fill_layout.CLEAR.values():  # --- fill: its footprints
            keep &= ~((P[:, 0] > x0 - 2) & (P[:, 0] < x1 + 2) & (P[:, 1] > y0 - 2) & (P[:, 1] < y1 + 2))
        keep &= in_grid(P[:, 0], P[:, 1], 3.0)
        return keep


def to_grid_edge(poly):
    P = np.array(poly, float)
    gx0, gx1 = T.x0 - 20.0, T.x0 + (T.nx - 1) * T.cell + 20.0
    gy1 = T.y0 + (T.ny - 1) * T.cell + 20.0
    P[:, 0] = np.where(P[:, 0] <= -30.0, gx0, np.where(P[:, 0] >= 1330.0, gx1, P[:, 0]))
    P[:, 1] = np.where(P[:, 1] >= 1130.0, gy1, P[:, 1])
    return P


def playable(P, margin=0.0):
    return (P[:, 0] > -margin) & (P[:, 0] < 1300 + margin) & (P[:, 1] > -margin) & (P[:, 1] < 1100 + margin)


def vegetation():
    rng = np.random.default_rng(77)
    ex = Exclusion()
    inst = []   # (variant, x, y, yaw_deg, scale, collide)

    def add(vid, P, scale, collide, drop=False):
        # `drop`: draw its random numbers but leave it out (so every plant after it stays where it was)
        for (x, y), s_ in zip(P, scale):
            yaw = float(rng.uniform(0, 360))
            if not drop:
                inst.append((VI[vid], float(x), float(y), yaw, float(s_), int(collide)))

    def pick(mix, n):
        ids = list(mix)
        p = np.array([mix[i] for i in ids])
        return [ids[k] for k in rng.choice(len(ids), size=n, p=p / p.sum())]

    forest_pts = []
    for f in L["forests"]:
        fid = f["id"]
        poly = to_grid_edge(f["poly"])
        if fid == "POPLARS":
            continue
        if fid == "WEST_WOODS":
            # a tight pine plantation in rows beyond the edge strip, a mixed strip along the field edge
            xs = np.arange(T.x0 + 4, 22.0, 6.5)
            ys = np.arange(-60.0, 1150.0, 6.5)
            X, Y = np.meshgrid(xs, ys)
            # (the finish, DIRECTION_LOG 40: an old plantation, its grid broken up: 2.6x the jitter it had, and a
            # share of the trees gone, from a draw of their own)
            P = np.column_stack([X.ravel(), Y.ravel()]) + rng.uniform(-0.8, 0.8, (X.size, 2)) * dress.WEST_JITTER
            P = P[np.random.default_rng(4077).random(len(P)) >= dress.WEST_THIN]
            P = P[point_in_poly(poly, P)]
            P = P[ex.ok(P)]
            ids = pick(dict(pine_a=0.55, pine_b=0.45), len(P))
            for vid in sorted(set(ids)):
                sel = np.array([i == vid for i in ids])
                add(vid, P[sel], rng.uniform(0.85, 1.1, sel.sum()), True)
            strip = poisson(poly, 8.0, rng)
            strip = strip[(strip[:, 0] >= 22.0)]
            strip = strip[ex.ok(strip)]
            forest_pts.append(strip)
            ids = pick(MIX["WEST_WOODS"], len(strip))
            for vid in sorted(set(ids)):
                sel = np.array([i == vid for i in ids])
                add(vid, strip[sel], rng.uniform(0.8, 1.2, sel.sum()), True)
            continue
        r = 9.0 if not fid.startswith("COPSE") else 7.0
        P = poisson(poly, r, rng)
        if len(P) == 0:
            continue
        P = P[ex.ok(P)]
        forest_pts.append(P)
        mix = MIX.get(fid, COPSE)
        ids = pick(mix, len(P))
        for vid in sorted(set(ids)):
            sel = np.array([i == vid for i in ids])
            add(vid, P[sel], rng.uniform(0.8, 1.2, sel.sum()), True)
        # undergrowth
        U = poisson(poly, 14.0, rng)
        if len(U):
            U = U[ex.ok(U, 0.5)]
            if len(P):
                d, _ = cKDTree(P).query(U)
                U = U[d > 2.5]
            ids = pick(dict(hawthorn=0.5, hazel=0.5), len(U))
            for vid in sorted(set(ids)):
                sel = np.array([i == vid for i in ids])
                add(vid, U[sel], rng.uniform(0.75, 1.25, sel.sum()), True)
    # the poplar row on the west bank: one row along the ribbon's middle (offset -32 from the river centre)
    rows = []
    for y0, y1 in ((538.0, 49.0),):
        sel = (RIVER.P[:, 1] <= y0) & (RIVER.P[:, 1] >= y1)
        Q = RIVER.P[sel] + RIVER.n[sel] * -35.5
        Q, _ = resample(Q, 8.0)
        Q = Q[ex.ok(Q)]
        add("poplar", Q, rng.uniform(0.9, 1.1, len(Q)), True)
        rows.append(len(Q))
    # avenue trees along the west Old Road (every 15 m, both sides)
    road = next(r for r in L["roads"] if r["id"] == "OLD_ROAD")
    P, _ = resample(road["line"], 15.0)
    P = P[(P[:, 0] > 15.0) & (P[:, 0] < CROSS["C2"]["a"][0] - 20.0)]
    n, _ = normals2d(P)
    av = np.vstack([P + n * 11.5, P - n * 11.5])
    av = av[ex.ok(av, 0.0)]
    av = av[~((av[:, 0] > FLAT[0]) & (av[:, 0] < FLAT[2]) & (av[:, 1] > FLAT[1]) & (av[:, 1] < FLAT[3]))]
    add("oak_b", av, rng.uniform(0.85, 1.05, len(av)), True)
    # hedgerows: shrubs every ~2.3 m (none in the gaps), a tree every 25-40 m
    hcount = 0
    for (a, d, L_, gaps), clear in zip(HEDGE_GAPS, HEDGE_CLEAR):
        s = rng.uniform(0.5, 1.5)
        nxt_tree = rng.uniform(8, 25)
        while s < L_:
            if not any(abs(s - g) < w / 2 + 0.6 for g, w in gaps):
                # no shrub or hedge tree where the hedgerow stops for a road, a path, the river or the highway
                gone = any(abs(s - g) < w / 2 + 0.6 for g, w in clear)
                q = a + d * s + np.array([-d[1], d[0]]) * rng.uniform(-0.35, 0.35)
                vid = "hawthorn" if rng.random() < 0.55 else "hazel"
                add(vid, [q], [rng.uniform(0.85, 1.25)], False, drop=gone)
                hcount += 0 if gone else 1
                if s > nxt_tree:
                    add("oak_a" if rng.random() < 0.6 else "oak_b", [q + np.array([-d[1], d[0]]) * 0.4],
                        [rng.uniform(0.8, 1.05)], True, drop=gone)
                    nxt_tree = s + rng.uniform(25, 40)
            s += rng.uniform(1.9, 2.6)
    # the tree nursery: young trees in rows every 8 m
    nu = L["nursery"]
    xs = np.arange(nu["x0"] + 4, nu["x1"] - 2, nu["row_dx"])
    ys = np.arange(nu["y0"] + 3, nu["y1"] - 2, 5.0)
    X, Y = np.meshgrid(xs, ys)
    Pn = np.column_stack([X.ravel(), Y.ravel()])
    keep = np.ones(len(Pn), bool)
    d, _ = ex.road_tree.query(Pn)
    keep &= d > 4.0
    Pn = Pn[keep]
    add("apple", Pn, rng.uniform(0.5, 0.7, len(Pn)), True)
    # solitary field trees, a few per open field area
    sol = []
    for _ in range(400):
        q = np.array([rng.uniform(40, 1260), rng.uniform(30, 1070)])
        sol.append(q)
    sol = np.asarray(sol)
    fpts = np.vstack(forest_pts) if forest_pts else np.zeros((0, 2))
    if len(fpts):
        d, _ = cKDTree(fpts).query(sol)
        sol = sol[d > 60.0]
    sol = sol[ex.ok(sol, 2.0)][:28]
    add("oak_a", sol, rng.uniform(0.9, 1.25, len(sol)), True)
    # the finish (DIRECTION_LOG 40): shrub belts along the woods' edges, from draws of their own (so every plant
    # before them stands where it stood), clear of the finish's props and cards
    erng = np.random.default_rng(4078)
    props_xy = np.asarray([p["position"][:2] for p in dress.dressing()], float)
    near = cKDTree(props_xy) if len(props_xy) else None
    for vid, x, y, s_ in dress.wood_edges(erng, ex):
        if near is not None and near.query([x, y])[0] < 3.0:
            continue
        # the shrubs soft (sight, no collision: a fringe to push through, as the hedgerows' shrubs), the birches trees
        inst.append((VI[vid], x, y, float(erng.uniform(0, 360)), s_, int(vid not in ("hawthorn", "hazel"))))
    cover_trees(inst, rng, ex)
    # --- fill: the orchards and the pollard willows (after the cover trees, which clear round themselves)
    frng = np.random.default_rng(78)
    for vid, x, y, s_, c in fill.trees():
        inst.append((VI[vid], x, y, float(frng.uniform(0, 360)), s_, c))
    # nothing grows on a road or path, a deck, in the river or on its riprap (DIRECTION_LOG 38; after every random
    # draw, so the rest stand where they stood)
    pts, half = road_points()
    trunk = {v["id"]: v["collision"]["trunk_r"] for v in SPECIES["variants"]}
    xy = np.array([(x, y) for _, x, y, *_ in inst])
    rad = np.array([trunk[VARIANTS[int(v)]] * s_ for v, _, _, _, s_, _ in inst])
    dist, idx = cKDTree(pts).query(xy)
    bad = dist < half[np.minimum(idx, len(half) - 1)] + np.maximum(rad, 0.3)
    dr, _, _ = RIVER.query(xy)
    bad |= dr < 26.5
    for cid in DECKS:
        bad |= on_deck(cid, xy[:, 0], xy[:, 1], 1.5)[0]
    # nor in the finish's props (DIRECTION_LOG 40: a trunk through a parked tractor, a pole in a shrub)
    if len(props_xy):
        bad |= near.query(xy)[0] < 1.6 + rad
    REPORT["vegetation_cleared"] = int(bad.sum())
    inst[:] = [it for it, b_ in zip(inst, bad) if not b_]
    # heights, collision flags (backdrop past the bounds: no collision)
    arr = np.asarray([(v, x, y, yw, s_, c) for v, x, y, yw, s_, c in inst], float)
    z = T.z(arr[:, 1], arr[:, 2]) - 0.08
    inside = playable(arr[:, 1:3], 6.0)
    arr[:, 5] = np.where(inside, arr[:, 5], 0)
    out = dict(
        about="Tree and shrub instances for the extraction map (build_map_data.py). variants index trees/species.json; "
              "each instance: [variant, x, y, z, yaw_deg, scale, collide] in the design frame (metres, x east, y north, "
              "z up). collide = 1: the game adds a trunk (wood_thick, solid) and a canopy (foliage_thin, bullets and "
              "sight only) volume; hedgerow shrubs (their hedgerow is the collision) and backdrop trees past the bounds "
              "have none.",
        variants=VARIANTS,
        instances=[[int(a[0]), round(a[1], 2), round(a[2], 2), round(float(zz), 2), round(a[3], 1), round(a[4], 3), int(a[5])]
                   for a, zz in zip(arr, z)])
    with open(os.path.join(GAME, "vegetation.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, separators=(",", ":"))
        f.write("\n")
    counts = {}
    for a in arr:
        counts[VARIANTS[int(a[0])]] = counts.get(VARIANTS[int(a[0])], 0) + 1
    REPORT["vegetation"] = dict(total=len(arr), colliding=int(arr[:, 5].sum()), hedgerow_shrubs=hcount,
                                poplar_row=rows, by_variant=counts)


COVER_VARIANTS = dict(oak_veteran=0.65, beech=0.35)


def cover_trees(inst, rng, ex):
    """Cover trees (an old oak or a beech, trunk 1.2-1.8 m across, solid to bullets and players), placed where
    fights happen rather than on a grid: a few metres inside the forest edges every 60-85 m, about one per 40-80 m
    in the woods, at hedgerow corners and ends, and along the roads near the POIs. Each replaces the plants within
    7 m of it. species.json marks the variants as cover."""
    cands = []
    for f in L["forests"]:
        if f["id"] == "POPLARS":
            continue
        poly = np.asarray(to_grid_edge(f["poly"]), float)
        P = poisson(poly, 52.0, rng)
        if len(P):
            cands.append(P[rng.random(len(P)) < 0.75])
        ring, _ = resample(np.vstack([poly, poly[:1]]), float(rng.uniform(60.0, 85.0)))
        n, _ = normals2d(ring)
        for side in (1.0, -1.0):
            q = ring + n * 5.0 * side
            inside = point_in_poly(poly, q)
            if inside.mean() > 0.5:
                cands.append(q[inside])
                break
    for a, d, L_, gaps in HEDGE_GAPS:
        side = np.array([-d[1], d[0]])
        for q in (a, a + d * L_):
            if rng.random() < 0.45:
                cands.append((q + side * rng.choice([-2.0, 2.0]))[None])
    nodes = np.array([p["node"] for p in L["pois"] if p["id"] not in ("SHOWHOME", "WORKSITE")], float)
    for r in L["roads"]:
        if r["kind"] not in ("main", "street", "gravel"):
            continue
        P, _ = resample(r["line"], 70.0)
        if len(P) < 2:
            continue
        n, _ = normals2d(P)
        near = np.min(np.linalg.norm(P[:, None, :] - nodes[None], axis=-1), axis=1) < 170.0
        sides = np.where(np.arange(len(P)) % 2 == 0, 1.0, -1.0)[:, None]
        cands.append((P + n * sides * (r["width"] / 2 + 6.0))[near])
    C = np.vstack([c for c in cands if len(c)])
    C = C[ex.ok(C, 2.0) & playable(C, -10.0)]
    keep = []
    for q in C[rng.permutation(len(C))]:
        if all(np.linalg.norm(q - k) > 35.0 for k in keep):
            keep.append(q)
    keep = np.array(keep)
    # make room: drop the plants that stood where a cover tree goes
    pos = np.array([(x, y) for _, x, y, *_ in inst])
    d, _ = cKDTree(keep).query(pos)
    inst[:] = [it for it, dd in zip(inst, d) if dd > 7.0]
    ids = list(COVER_VARIANTS)
    w = np.array([COVER_VARIANTS[i] for i in ids])
    for q in keep:
        vid = ids[int(rng.choice(len(ids), p=w / w.sum()))]
        inst.append((VI[vid], float(q[0]), float(q[1]), float(rng.uniform(0, 360)), float(rng.uniform(0.92, 1.08)), 1))
    REPORT["cover_trees"] = len(keep)


# ------------------------------------------------------------------ markers: spawns, extracts, bounds
def placements():
    lines = ["// Extraction map markers (build mode format, design metres). Generated once by build_map_data.py;",
             "// edit freely: the game reads spawns (mode ffa / all), the extracts and the player clips from here.",
             "// Raids hold 16 players and all eight spawn zones are open, S7 and S8 included (DIRECTION_LOG 21).",
             "(", "    schema: 1,", '    map_id: "extraction",', "    origin: (0.0, 0.0, 0.0),", "    spawns: ["]
    cx, cy = 650.0, 550.0
    for s in L["spawns"]:
        x0, y0, x1, y1 = s["rect"]
        for k in range(3):
            if x1 - x0 > y1 - y0:
                x, y = x0 + (x1 - x0) * (k + 0.5) / 3, (y0 + y1) / 2
            else:
                x, y = (x0 + x1) / 2, y0 + (y1 - y0) * (k + 0.5) / 3
            # spawns on the edge: step 6 m into the map
            x = min(max(x, 6.0), 1294.0)
            y = min(max(y, 9.0), 1094.0)
            z = float(T.z(x, y))
            yaw = math.degrees(math.atan2(cy - y, cx - x))
            lines.append(f'        (id: "{s["id"]}_{k + 1}", position: ({x:.2f}, {y:.2f}, {z:.2f}), yaw_deg: {yaw:.1f}, '
                         f'mode: "ffa", group: "{s["id"]} {s["name"]}"),')
    lines += ["    ],", "    extracts: ["]
    extra = dict(X2="opens_at_seconds: 1200.0, ", X3="fee: 0, ")
    moves = dict(X3=(river_x(22.0) + 21.8, 22.0))
    for e in L["extracts"]:
        x, y = moves.get(e["id"], e["at"])
        z = float(T.z(x, y))
        lines.append(f'        (id: "{e["id"]}", name: "{e["name"]}", position: ({x:.2f}, {y:.2f}, {z:.2f}), '
                     f'radius_m: {e["radius"]:.1f}, kind: "{e["kind"]}", parameters: ({extra.get(e["id"], "")}'
                     f'condition: "{e["cond"]} ({e["for_side"]} spawns: {e["note"]})"), mode: "extraction"),')
    lines += ["    ],", "    player_clips: ["]
    clips = [("bounds_west", (-4.0, -20.0, -30.0), (-3.5, 1120.0, 90.0)),
             ("bounds_east", (1303.5, -20.0, -30.0), (1304.0, 1120.0, 90.0)),
             ("bounds_north", (-20.0, 1103.5, -30.0), (1320.0, 1104.0, 90.0)),
             ("bounds_south_dike", (-20.0, -7.0, -30.0), (1320.0, -6.5, 90.0))]
    for cid, lo, hi in clips:
        lines.append(f'        (id: "{cid}", min: ({lo[0]}, {lo[1]}, {lo[2]}), max: ({hi[0]}, {hi[1]}, {hi[2]}), '
                     f'mode: "all", locked: true),')
    # the water treatment plant's loot (L3 site): catalog containers placed as props, and the loot spots
    spots, props = plant.loot()
    cp_spots, cp_props = container_park.loot()
    spots += cp_spots
    containers = len(props) + len(cp_props)
    props = props + cp_props + plant.dressing() + container_park.dressing()
    # --- storage (self-storage, phase B): its containers, dressing and loot spots ride in the same lists ---
    st_spots, st_props = storage.loot()
    st_dress = storage.dressing()
    spots, props = spots + st_spots, props + st_props + st_dress
    # --- end storage ---
    # --- fill: its containers, dressing and loot spots (stand-ins carry a TODO_PROP note) ---
    fi_spots, fi_props = fill.loot()
    fi_dress = fill.dressing()
    spots, props = spots + fi_spots, props + fi_props + fi_dress
    # --- end fill ---
    props = props + dress.dressing()               # the finish's dressing (DIRECTION_LOG 40): no containers
    lines += ["    ],", "    // The water treatment plant's catalog containers and dressing (plant.py; sites/treatment_plant/PLAN.md).",
              "    instances: ["]
    for pr in props:
        x, y, z = pr["position"]
        extra = ""
        if pr.get("tilt_deg"):
            extra += f'tilt_deg: Some(({pr["tilt_deg"][0]:.1f}, {pr["tilt_deg"][1]:.1f})), '
        if pr.get("scale", 1.0) != 1.0:
            extra += f'scale: {pr["scale"]:.3f}, '
        todo = f'  // TODO_PROP: {pr["todo"]} (a stand-in until the catalog has it)' if pr.get("todo") else ""
        lines.append(f'        (id: "{pr["id"]}", prop_id: "{pr["prop_id"]}", position: ({x:.2f}, {y:.2f}, {z:.2f}), '
                     f'yaw_deg: {pr["yaw_deg"]:.1f}, {extra}lootable: {str(pr.get("lootable", True)).lower()}, '
                     f'locked: {str(pr.get("locked", False)).lower()}, mode: "extraction"),{todo}')
    # the same props for the review renders (blender_build.py places them with the Showhome v3 props)
    with open(os.path.join(WORK, "map_props.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(dict(instances=[dict(id=pr["id"], prop_id=pr["prop_id"], position=pr["position"],
                                       yaw_deg=pr["yaw_deg"], tilt_deg=pr.get("tilt_deg"), scale=pr.get("scale", 1.0))
                                  for pr in props]), f, indent=0)
    lines += ["    ],", "    // Its loot spots; a spot without a container waits for a prop not in the catalog yet (PLAN.md).",
              "    loot_spots: ["]
    for sp in spots:
        x, y, z = sp["position"]
        cont = f'Some("{sp["container_id"]}")' if sp["container_id"] else "None"
        lines.append(f'        (id: "{sp["id"]}", position: ({x:.2f}, {y:.2f}, {z:.2f}), loot_table: "{sp["loot_table"]}", '
                     f'tier: Some("{sp["tier"]}"), container_id: {cont}, locked: {str(sp["locked"]).lower()}, '
                     f'mode: "extraction"),')
    REPORT["plant_loot"] = dict(spots=len(spots) - len(cp_spots), containers=containers - len(cp_props),
                                dressing=len(plant.dressing()))
    REPORT["container_park_loot"] = dict(spots=len(cp_spots), containers=len(cp_props),
                                         dressing=len(container_park.dressing()))
    # --- storage (self-storage, phase B) ---
    REPORT["plant_loot"]["spots"] -= len(st_spots)
    REPORT["storage_loot"] = dict(spots=len(st_spots), containers=len(st_props), dressing=len(st_dress))
    # --- end storage ---
    REPORT["plant_loot"]["spots"] -= len(fi_spots)  # --- fill
    REPORT["fill_loot"] = dict(spots=len(fi_spots), containers=len(fi_props), dressing=len(fi_dress),
                               stand_ins=sum(1 for pr in props if pr.get("todo")))
    lines += ["    ],", ")", ""]
    path = os.path.join(GAME, "placements.ron")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines))
    REPORT["spawns"] = len(L["spawns"]) * 3
    REPORT["extracts"] = len(L["extracts"])


def manifest(v3_files):
    m = dict(
        map_id="extraction",
        title="Landfall Valley (WIP)",
        frame="design world metres, Bevy = (x, z, -y), origin [0, 0, 0]",
        terrain="terrain/terrain.json",
        kit_scenes=["kit/static.glb"] + list(ART_SITES.values()),
        collision="collision.json",
        showhome_v3="showhome_full",
        vegetation="vegetation.json",
        tree_kit="trees/tree_kit.glb",
        species="trees/species.json",
        placements="placements.ron",
        play_bounds_design=[0.0, 0.0, 1300.0, 1100.0],
        raid_players=L.get("raid_players", 16),
        kill_z=round(float(np.nanmin(T.H)) - 25.0, 1),
        sun=dict(azimuth_deg=188, elevation_deg=48, linear_rgb=[1.0, 0.86, 0.7], illuminance=9500.0),
        camera_far_m=2600.0,
        shadow_reach_m=260.0,
    )
    with open(os.path.join(GAME, "map_manifest.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(m, f, indent=1)
        f.write("\n")


def main():
    roads()
    highway()
    river()
    pois()
    hay()
    powerline()
    boundary()
    hedgerows()
    dress.build(sys.modules[__name__])          # the finish (DIRECTION_LOG 40), before the vegetation it shapes
    v3_files = []                      # the real Showhome v3 kit is loaded by the game in its slot (map_manifest)
    vegetation()
    placements()
    C.write(os.path.join(GAME, "collision.json"))
    meshes, tris = B.save(os.path.join(WORK, "static_meshes.npz"))
    manifest(v3_files)
    kinds = {}
    for v in C.vols:
        kinds[v["kind"]] = kinds.get(v["kind"], 0) + 1
    REPORT.update(collision_volumes=len(C.vols), by_kind=kinds, static_meshes=meshes, static_triangles=tris)
    with open(os.path.join(HERE, "..", "data", "build_report.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(REPORT, f, indent=1)
        f.write("\n")
    print(json.dumps(REPORT, indent=1))


if __name__ == "__main__":
    main()
