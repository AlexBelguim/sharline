"""Height-mapped terrain for the extraction map, generated from the layout.

    python terrain.py            (after export_layout.py)

Writes, all deterministic (fixed seeds, no time or platform dependence in the maths that matters at 1 mm):
    game/assets/maps/extraction/terrain/height.bin   u16 LE, ny rows x nx columns, row 0 = south; z = offset + v*scale,
                                                     65535 = hole (another kit supplies the ground there)
    game/assets/maps/extraction/terrain/cover.bin    u8 per 1 m quad, (ny-1) x (nx-1): land-cover class (low 5 bits)
                                                     + crop-row direction bit (0x80: rows at -60 deg, else +60 deg)
    game/assets/maps/extraction/terrain/terrain.json the header: frame, grid, encoding, classes, families, water, hashes
    assets/maps/extraction/data/terrain_preview.png  a shaded overview for review

The design frame is used throughout: metres, x east, y north, z up, origin the playable rect's SW corner. The grid
covers x -118..1418 and y -90..1190 (the 1300 x 1100 m playable rect plus a backdrop margin), 1 m spacing, so it
splits into 24 x 20 chunks of 64 m. Each quad is split along its SW-NE diagonal; the game's collision and both
renderers (Blender and Bevy) use the same split.

What shapes the ground (see LAYOUT.md section 1 and the brief):
- gentle rolling fields (three octaves of smoothed noise, about +-1.5 m), rising slowly away from the river;
- low hills under the forest strips and woods (the North Woods rise toward the north edge);
- the river valley: bank tops at a constant level, 5 m riprap banks, the water 2.3 m (upstream of the weir) and
  3.1 m (downstream) below the bank tops, a 1.6 m deep bed;
- the highway: +6 m embankment south of y ~ 700, a -6 m cutting north of y ~ 850, 12 m slopes, a smooth deck;
- the Old Road kept at grade through the U1 underpass (the deck above it is a collision brush);
- the flood dike along the south edge (+5 m, crest outside the playable rect);
- flat pads under every POI, ditches (1 m deep), low hedge banks, road beds with zero cross-fall;
- the Showhome area at exactly z = 0, the level of the Showhome v3 core and extension, with holes where v3 goes
  below grade (its basement and pits), so the kit drops in unchanged.

The ground pass for Landfall Valley (DIRECTION_LOG 38: "fix the terrains and like the bridges"):
- every road and path has a bed: level across and flat a little past its surface (ROAD_FLAT, more than a grid cell,
  so the triangles under its edges are flat too); paths are smoothed along (PATH_SIGMA) and cross a ditch on a
  culvert and cut through a hedge bank (their profiles come from the ground before those); a road into a POI's yard
  meets the yard at the yard's level; a road leaving the Showhome slot eases out of its z = 0;
- the highway deck is flat to a gravel shoulder past its asphalt (HW_SHOULDER), so the asphalt lies on it;
- the decks (BRIDGES): their ends where their road meets them, on the bank tops corner to corner, at their level
  (the river bridges at the bank tops, C1 at the Showhome slot's 0, the weir at the plant's yard, the overpass at its
  road's own levels); the road holds that level onto the deck and eases back after; each deck end has a landing at
  its level (deck_landings). The decks and the highway deck's profile go into terrain.json for build_map_data.py;
- no hedge bank in a yard, the river or the highway corridor.
"""
import hashlib
import json
import os

import numpy as np
from matplotlib.path import Path as MPath
from scipy import ndimage
from scipy.spatial import cKDTree

import fill_layout  # (the extraction fill's ditches, hedge-banks, yards and pond: art/briefs/extraction_fill/PLAN.md)

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
LAYOUT = os.path.join(HERE, "..", "data", "layout_build.json")
GAME_OUT = os.path.join(ROOT, "game", "assets", "maps", "extraction", "terrain")
V3 = os.path.join(ROOT, "game", "assets", "maps", "showhome_v3")
PREVIEW = os.path.join(HERE, "..", "data", "terrain_preview.png")

X0, Y0, CELL = -118.0, -90.0, 1.0
NX, NY = 1537, 1281                      # samples: x -118..1418, y -90..1190
H_OFFSET, H_SCALE, HOLE = -32.0, 0.001, 65535

# The Showhome v3 core + extension footprint (design metres) and the brief's inset, flattened to z = 0.
SHOWHOME_FLAT = (242.0, 576.0, 532.0, 920.0)
FLAT_BLEND = 45.0

BANK_TOP = -0.6                          # river bank tops (Showhome ground is 0)
WATER_UP = BANK_TOP - 2.3                # upstream of the weir
WATER_DN = BANK_TOP - 3.1                # downstream of the weir, to the dike sluice
RIVER_DEPTH = 1.6
DIKE_RISE = 5.0

# The ground pass for Landfall Valley (DIRECTION_LOG 38): roads and paths sit on their beds, decks meet their roads.
# Metres past a carriageway's edge its bed stays flat (more than a 1 m grid cell, so the triangles under the edge
# are flat; a street's pavement and kerb are 2 m wide).
ROAD_FLAT = dict(main=1.5, street=2.2, gravel=1.5, field=1.0, cover=0.8)
PATH_SIGMA = 4.0          # trodden paths: their bed is smoothed this much along them (a ditch is a culvert)
HW_SHOULDER = 1.2         # the highway deck stays flat (a gravel shoulder) this far past its asphalt
BRIDGE_LANDING = 3.0      # a road holds its deck's level this far past each deck end ...
BRIDGE_RAMP = 28.0        # ... then eases back into its own profile over this
FLAT_EASE = 20.0          # a road leaving the Showhome slot (z = 0) eases into its own profile over this
# The decks: (crossing, the road over it (None: a path ends at it), metres past the crossing's ends, half width).
# The river bridges sit at the bank tops (C1 at the Showhome slot's 0: its west end is at the slot's edge), the weir
# at the plant's yard; the overpass keeps its road's own levels at its ends (bridge_decks).
BRIDGES = (("C2", "OLD_ROAD", 1.5, 6.5), ("C1", "FOREST_TRACK", 1.0, 2.1), ("O1", "FOREST_TRACK", 1.0, 2.5),
           ("C3", None, 0.5, 1.6))

# ------------------------------------------------------------------ land-cover classes and render families
FAMILIES = [
    # id, texture (game/assets/maps/extraction/textures/<texture>.png), repeat (m), roughness, rows (UV follow rows)
    dict(id="grass", texture="meadow", repeat_m=3.0, roughness=0.92, rows=False),
    dict(id="wheat", texture="wheat_rows", repeat_m=2.4, roughness=0.88, rows=True),
    dict(id="maize", texture="maize_rows", repeat_m=3.0, roughness=0.9, rows=True),
    dict(id="plough", texture="ploughed", repeat_m=2.4, roughness=0.95, rows=True),
    dict(id="forest", texture="forest_floor", repeat_m=3.0, roughness=0.95, rows=False),
    dict(id="soil", texture="dirt", repeat_m=2.5, roughness=0.95, rows=False),
    dict(id="rock", texture="riprap", repeat_m=2.5, roughness=0.85, rows=False),
    dict(id="pad", texture="yard", repeat_m=4.0, roughness=0.8, rows=False),
    # the finish (DIRECTION_LOG 40, landfall_textures.py): harvested wheat
    dict(id="stubble", texture="lf_stubble", repeat_m=2.4, roughness=0.9, rows=True),
]
CLASSES = [
    # id, name, family, linear tint (multiplies the texture), phys (footsteps, impacts)
    (0, "meadow", "grass", (0.78, 0.86, 0.55), "grass"),
    (1, "pasture", "grass", (0.62, 0.84, 0.44), "grass"),
    (2, "verge", "grass", (0.84, 0.86, 0.58), "grass"),
    (3, "slope", "grass", (0.74, 0.78, 0.50), "grass"),
    (4, "dike", "grass", (0.66, 0.82, 0.48), "grass"),
    (5, "ditch", "grass", (0.50, 0.62, 0.38), "soil"),
    (6, "hedge_bank", "grass", (0.56, 0.58, 0.40), "soil"),
    (7, "fallow", "grass", (0.98, 0.90, 0.60), "grass"),
    (8, "bank_grass", "grass", (0.66, 0.76, 0.46), "grass"),
    (9, "clearing", "grass", (0.72, 0.80, 0.50), "grass"),
    (10, "wheat", "wheat", (1.0, 1.0, 1.0), "soil"),
    (11, "maize", "maize", (1.0, 1.0, 1.0), "soil"),
    (12, "ploughed", "plough", (1.0, 1.0, 1.0), "soil"),
    (13, "forest", "forest", (0.74, 0.70, 0.56), "soil"),
    (14, "dirt", "soil", (1.0, 1.0, 1.0), "soil"),
    (15, "site", "soil", (1.12, 1.06, 0.96), "soil"),
    (16, "riverbed", "soil", (0.62, 0.62, 0.58), "soil"),
    (17, "road_bed", "pad", (0.62, 0.62, 0.62), "gravel"),
    (18, "riprap", "rock", (1.0, 1.0, 1.0), "concrete"),
    (19, "pad_concrete", "pad", (1.0, 1.0, 1.0), "concrete"),
    (20, "pad_gravel", "pad", (0.86, 0.82, 0.74), "gravel"),
    (21, "nursery", "soil", (0.86, 0.80, 0.72), "soil"),
    (22, "deck", "pad", (0.42, 0.42, 0.44), "asphalt"),
    # the finish (DIRECTION_LOG 40): harvested wheat
    (23, "stubble", "stubble", (1.0, 1.0, 1.0), "soil"),
]
C = {name: cid for cid, name, *_ in CLASSES}
ROW_BIT = 0x80

# Crop per arable field of the layout (the diagram only stripes them; the crop mix is a map-build choice).
FIELD_CROP = dict(F_SW_A="pasture", F_SW_B="ploughed", F_SW_C="maize", F_W="stubble", F_WN="fallow", F_SE="wheat",
                  F_NE="ploughed", F_MID_E="maize", F_VERGE="wheat")
# The finish (DIRECTION_LOG 40): F_W is cut (stubble and bales); F_SE is cut east of a line along its rows through
# HARVEST_EDGE, where the combine stopped mid-field (dress.py parks it there).
HARVEST_EDGE = dict(F_SE=(872.0, 92.0))
# Riprap only where the banks were built up (the crossings, the dike's sluice, the plant's outfall: this close);
# elsewhere a natural grass bank (build_map_data draws its mud margin at the water as a ragged strip).
RIPRAP_NEAR = 42.0

# Forest hills: amplitude (m) and the inner distance (m) over which the ground rises from the wood's edge.
HILLS = dict(NORTH_WOODS=(3.0, 70.0), RIVERSIDE_WOODS=(1.6, 45.0), WEST_WOODS=(3.5, 50.0), SOUTH_WOODS=(2.6, 40.0),
             POPLARS=(0.0, 10.0), PLANTWOOD=(1.2, 30.0), PYLONWOOD=(2.4, 45.0), SE_WOOD=(3.2, 45.0),
             NE_WOOD=(4.5, 70.0), COPSE_W=(1.4, 18.0), COPSE_FARM=(1.0, 16.0), COPSE_EAST=(1.2, 18.0),
             EAST_WOODS=(2.8, 40.0), COPSE_NE=(1.2, 16.0))


# ------------------------------------------------------------------ helpers
def smoothstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def resample(P, step):
    P = np.asarray(P, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    s = np.concatenate([[0.0], np.cumsum(seg)])
    t = np.arange(0.0, s[-1], step)
    if s[-1] - t[-1] > 1e-6:
        t = np.append(t, s[-1])
    return np.stack([np.interp(t, s, P[:, 0]), np.interp(t, s, P[:, 1])], axis=1)


def extend(P, metres):
    """Extend a polyline straight past both ends."""
    P = np.asarray(P, float)
    d0 = P[0] - P[1]
    d1 = P[-1] - P[-2]
    d0 /= np.linalg.norm(d0)
    d1 /= np.linalg.norm(d1)
    return np.vstack([P[0] + d0 * metres, P, P[-1] + d1 * metres])


class Grid:
    def __init__(self, x0, y0, nx, ny):
        self.x0, self.y0, self.nx, self.ny = x0, y0, nx, ny
        self.xs = x0 + np.arange(nx) * CELL
        self.ys = y0 + np.arange(ny) * CELL
        self.X, self.Y = np.meshgrid(self.xs, self.ys)

    def window(self, lo, hi, pad):
        """Index slices of the grid covering the box lo..hi grown by pad."""
        i0 = int(max(0, np.floor((lo[0] - pad - self.x0) / CELL)))
        i1 = int(min(self.nx, np.ceil((hi[0] + pad - self.x0) / CELL) + 1))
        j0 = int(max(0, np.floor((lo[1] - pad - self.y0) / CELL)))
        j1 = int(min(self.ny, np.ceil((hi[1] + pad - self.y0) / CELL) + 1))
        return slice(j0, j1), slice(i0, i1)

    def line_field(self, P, band):
        """Distance to polyline P within `band`, its arc length s and the signed offset (+ = left of travel).
        Arrays the size of the grid, NaN outside the band."""
        P = resample(P, 0.5)
        seg = np.diff(P, axis=0)
        slen = np.linalg.norm(seg, axis=1)
        s_at = np.concatenate([[0.0], np.cumsum(slen)])
        dist = np.full((self.ny, self.nx), np.nan)
        s = np.full_like(dist, np.nan)
        off = np.full_like(dist, np.nan)
        sj, si = self.window(P.min(0), P.max(0), band)
        pts = np.stack([self.X[sj, si].ravel(), self.Y[sj, si].ravel()], axis=1)
        d, idx = cKDTree(P).query(pts, distance_upper_bound=band + 0.5)
        ok = np.isfinite(d)
        q = pts[ok]
        i = idx[ok]
        best_d = np.full(len(q), np.inf)
        best_s = np.zeros(len(q))
        best_o = np.zeros(len(q))
        for k in (i - 1, i):
            k = np.clip(k, 0, len(seg) - 1)
            a = P[k]
            v = seg[k]
            L2 = np.maximum((v * v).sum(1), 1e-12)
            t = np.clip(((q - a) * v).sum(1) / L2, 0.0, 1.0)
            foot = a + v * t[:, None]
            dd = np.linalg.norm(q - foot, axis=1)
            cross = v[:, 0] * (q[:, 1] - a[:, 1]) - v[:, 1] * (q[:, 0] - a[:, 0])
            better = dd < best_d
            best_d = np.where(better, dd, best_d)
            best_s = np.where(better, s_at[k] + t * slen[k], best_s)
            best_o = np.where(better, np.sign(cross) * dd, best_o)
        within = best_d <= band
        sub_d = np.full(len(pts), np.nan)
        sub_s = np.full(len(pts), np.nan)
        sub_o = np.full(len(pts), np.nan)
        where = np.flatnonzero(ok)[within]
        sub_d[where] = best_d[within]
        sub_s[where] = best_s[within]
        sub_o[where] = best_o[within]
        shape = self.X[sj, si].shape
        dist[sj, si] = sub_d.reshape(shape)
        s[sj, si] = sub_s.reshape(shape)
        off[sj, si] = sub_o.reshape(shape)
        return dist, s, off, P, s_at

    def inside(self, poly):
        poly = np.asarray(poly, float)
        out = np.zeros((self.ny, self.nx), bool)
        sj, si = self.window(poly.min(0), poly.max(0), 1.0)
        pts = np.stack([self.X[sj, si].ravel(), self.Y[sj, si].ravel()], axis=1)
        out[sj, si] = MPath(poly).contains_points(pts).reshape(self.X[sj, si].shape)
        return out

    def rect(self, r, grow=0.0):
        x0, y0, x1, y1 = r
        return (self.X >= x0 - grow) & (self.X <= x1 + grow) & (self.Y >= y0 - grow) & (self.Y <= y1 + grow)

    def dist_outside(self, mask):
        """Metres from each cell to the nearest True cell (0 inside)."""
        return ndimage.distance_transform_edt(~mask) * CELL

    def dist_inside(self, mask):
        return ndimage.distance_transform_edt(mask) * CELL

    def sample(self, H, pts):
        pts = np.asarray(pts, float)
        cx = (pts[:, 0] - self.x0) / CELL
        cy = (pts[:, 1] - self.y0) / CELL
        return ndimage.map_coordinates(H, [cy, cx], order=1, mode="nearest")


def profile(grid, H, line, sigma_m, step=0.5):
    """The ground height along `line`, smoothed along the line (a road or deck profile), sampled every `step`."""
    P = resample(line, step)
    h = grid.sample(H, P)
    return ndimage.gaussian_filter1d(h, sigma_m / step, mode="nearest")


def at_s(prof, s, step=0.5):
    idx = np.clip(np.nan_to_num(s) / step, 0, len(prof) - 1)
    return np.interp(idx, np.arange(len(prof)), prof)


def road_s(dense, s_at, pts):
    """Arc length along a road's dense line (line_field's) of the point nearest each of `pts`."""
    out = []
    for p in pts:
        k = int(np.argmin(np.linalg.norm(dense - np.asarray(p, float), axis=1)))
        out.append(float(s_at[k]))
    return out


def near_flat(p, margin):
    """Whether a design point is within `margin` of the Showhome slot's flat rect (z = 0)."""
    x0, y0, x1, y1 = SHOWHOME_FLAT
    return x0 - margin <= p[0] <= x1 + margin and y0 - margin <= p[1] <= y1 + margin


def cross_line(line, p, d):
    """Where a polyline crosses the line through p perpendicular to d (the crossing nearest p)."""
    t = (line - p) @ d
    k = np.flatnonzero(np.sign(t[:-1]) != np.sign(t[1:]))
    if len(k) == 0:
        return p
    k = k[np.argmin(np.linalg.norm(line[k] - p, axis=1))]
    f = t[k] / (t[k] - t[k + 1])
    return line[k] + (line[k + 1] - line[k]) * f


def bridge_decks(g, L, H_fields, river_dense, pad_levels):
    """The decks of BRIDGES: their ends (design xy, past the crossing's ends by its extension and always on the bank
    tops), their top at each end and their road. The river decks sit at the bank tops; the overpass keeps its road's
    own profile at its two ends (the deck slopes between them). Written to terrain.json for build_map_data.py."""
    tree = cKDTree(river_dense)
    out = {}
    for cid, road_id, ext, half_w in BRIDGES:
        c = L["crossings"][cid]
        a, b = np.asarray(c["a"], float), np.asarray(c["b"], float)
        d = (b - a) / np.linalg.norm(b - a)
        if cid == "C3":
            # the plant's 3.2 m weir deck (plant.weir_deck): off the pier line by its catwalk offset, 0.5 m past the
            # span's ends
            weir = json.load(open(os.path.join(HERE, "..", "sites", "treatment_plant", "plan.json"),
                                  encoding="utf-8"))["weir"]
            nn = np.array([-d[1], d[0]])
            up = nn if nn[1] > 0 else -nn
            a, b = a + up * weir["catwalk_offset"], b + up * weir["catwalk_offset"]
            half_w = weir["deck_w"] / 2.0
        line = resample(next(r for r in L["roads"] if r["id"] == road_id)["line"], 0.25) if road_id else None

        def ends(ext):
            ea, eb = a - d * ext, b + d * ext
            if line is not None:
                # where its road crosses the deck's end lines: the deck lines up with the road at both ends
                ea, eb = cross_line(line, ea, d), cross_line(line, eb, d)
            return ea, eb

        ea, eb = ends(ext)
        if cid in ("C1", "C2"):
            # past the riprap: both ends, corner to corner, on the bank tops (25 m from the river's centre line) with
            # a metre to spare
            nn = np.array([-d[1], d[0]]) * half_w
            while min(tree.query(p)[0] for e in (ea, eb) for p in (e - nn, e + nn)) < 26.0:
                ext += 0.25
                ea, eb = ends(ext)
        if road_id and cid == "O1":
            road = next(r for r in L["roads"] if r["id"] == road_id)
            prof = profile(g, H_fields, road["line"], 8.0)
            dense = resample(road["line"], 0.5)
            s_at = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(dense, axis=0), axis=1))])
            sa, sb = road_s(dense, s_at, (ea, eb))
            top = (float(at_s(prof, np.array([sa]))[0]), float(at_s(prof, np.array([sb]))[0]))
        elif cid == "C3":
            # the weir lands in the plant's yard at its east end: the deck at the yard's level, the west bank's
            # landing eased down to it (deck_landings)
            yard = round(pad_levels.get("PLANT", BANK_TOP), 3)
            top = (yard, yard)
        elif any(near_flat(e, 8.0) for e in (ea, eb)):
            # an end at the Showhome slot's flat ground (C1's west end): the deck at that level (0), the other bank's
            # landing raised to it
            top = (0.0, 0.0)
        else:
            top = (BANK_TOP, BANK_TOP)
        out[cid] = dict(road=road_id, a=ea.round(3).tolist(), b=eb.round(3).tolist(), ext=ext,
                        top=[round(top[0], 3), round(top[1], 3)], half_w=half_w)
    return out


LANDING_LEN = 3.0         # a deck's landing: this far past its end at the deck's level ...
LANDING_EASE = 3.0        # ... then eased into the ground round it over this


def deck_landings(g, H, decks, d_river, hw_band, corridor):
    """The ground at each deck end set to the deck's level over the deck's width (plus a metre each side) and
    LANDING_LEN past the end, eased into the ground round it over LANDING_EASE; never in the river channel or the
    highway corridor (the deck spans those)."""
    for cid, c in decks.items():
        a, b = np.asarray(c["a"], float), np.asarray(c["b"], float)
        L_ = float(np.linalg.norm(b - a))
        d = (b - a) / L_
        nn = np.array([-d[1], d[0]])
        half = c["half_w"] + 1.0
        reach = LANDING_LEN + LANDING_EASE
        sj, si = g.window(np.minimum(a, b) - reach - half, np.maximum(a, b) + reach + half, 1.0)
        X, Y = g.X[sj, si], g.Y[sj, si]
        t = (X - a[0]) * d[0] + (Y - a[1]) * d[1]
        o = np.abs((X - a[0]) * nn[0] + (Y - a[1]) * nn[1])
        for t_end, z, past in ((0.0, c["top"][0], -t), (L_, c["top"][1], t - L_)):
            # distance outside the landing box (0 inside it): the deck's own footprint from its middle to its end
            # (where that is on the bank top: under its end) and LANDING_LEN past it
            out = np.hypot(np.clip(past - LANDING_LEN, 0.0, None), np.clip(o - half, 0.0, None))
            w = (1.0 - smoothstep(0.0, LANDING_EASE, out)) * (past >= -L_ / 2.0)
            w = w * (d_river[sj, si] > 25.0) * (hw_band[sj, si] > corridor)
            H[sj, si] = H[sj, si] + (z - H[sj, si]) * w
    return H


def to_grid_edge(poly):
    """Boundary woods: vertices drawn past the playable rect (the diagram's -39 / 1137 / 1339 margins) are pushed out
    to the grid edge, so the woods and their hills cover the whole backdrop."""
    P = np.array(poly, float)
    P[:, 0] = np.where(P[:, 0] <= -30.0, X0 - 20.0, np.where(P[:, 0] >= 1330.0, X0 + (NX - 1) * CELL + 20.0, P[:, 0]))
    P[:, 1] = np.where(P[:, 1] >= 1130.0, Y0 + (NY - 1) * CELL + 20.0, P[:, 1])
    return P


def noise(rng, shape, wavelength, amp):
    f = rng.standard_normal(shape)
    f = ndimage.gaussian_filter(f, wavelength / 4.0, mode="wrap")
    f /= f.std()
    return f * amp


# ------------------------------------------------------------------ the build
def build():
    L = fill_layout.extend(json.load(open(LAYOUT, encoding="utf-8")))
    g = Grid(X0, Y0, NX, NY)
    rng = np.random.default_rng(20261011)
    X, Y = g.X, g.Y

    # --- river and highway centre lines (extended past the grid)
    river = extend(L["river"]["line"], 120.0)
    hw = extend(L["highway"]["line"], 160.0)
    d_river, s_river, o_river, river_dense, river_s = g.line_field(river, 700.0)
    d_river = np.where(np.isnan(d_river), 700.0, d_river)

    # --- 1. natural ground: trend away from the river, rolling noise, forest hills, edge rise
    trend = 2.2 * smoothstep(30.0, 430.0, d_river)
    rolling = noise(rng, (NY, NX), 420.0, 1.5) + noise(rng, (NY, NX), 170.0, 0.65) + noise(rng, (NY, NX), 70.0, 0.22)
    lumpy = np.clip(1.0 + noise(rng, (NY, NX), 120.0, 0.3), 0.7, 1.4)   # woods are hilly, not plateaus
    hills = np.zeros((NY, NX))
    for f in L["forests"]:
        amp, ramp = HILLS.get(f["id"], (1.0, 20.0))
        if amp <= 0.0:
            continue
        inside = g.inside(to_grid_edge(f["poly"]))
        if not inside.any():
            continue
        depth = g.dist_inside(inside)
        a = amp
        if f["id"] == "NORTH_WOODS":
            a = amp + 4.5 * smoothstep(880.0, 1180.0, Y)          # rising toward the north edge
        hills = np.maximum(hills, a * lumpy * smoothstep(0.0, ramp, depth))
    hills = ndimage.gaussian_filter(hills, 6.0)
    # past the playable edges the boundary woods keep rising (not along the industrial east edge or the south dike)
    wobble = noise(rng, (NY, NX), 90.0, 12.0)
    beyond = np.maximum.reduce([-X, Y - 1100.0, np.where((Y < 560.0) | (Y > 930.0), X - 1300.0, -99.0)]) + wobble
    edge_rise = 3.5 * smoothstep(-10.0, 110.0, beyond) * smoothstep(10.0, 40.0, Y)
    H = trend + rolling * (0.4 + 0.6 * smoothstep(40.0, 160.0, d_river)) + np.maximum(hills, edge_rise)

    # Showhome sits at 0: bring the ground around it near 0 before flattening, so the blend is gentle.
    zone = g.rect(SHOWHOME_FLAT)
    H -= float(np.median(H[zone]))

    # --- 2. the river valley: bank tops level, blending into the fields
    H = BANK_TOP + (H - BANK_TOP) * smoothstep(34.0, 150.0, d_river)

    # --- 3. POI pads (flat yards), field structures and the chapel
    pads = np.zeros((NY, NX), bool)
    pad_level = np.zeros((NY, NX))
    pad_w = np.zeros((NY, NX))
    pad_items = []
    for p in L["pois"]:
        if p["id"] in ("SHOWHOME", "WORKSITE"):
            continue
        pad_items.append((p["id"], np.asarray(p["poly"], float), 22.0))
    for s in L["field_structures"]:
        x0, y0, x1, y1 = s["rect"]
        pad_items.append((s["id"], np.array([[x0 - 3, y0 - 3], [x1 + 3, y0 - 3], [x1 + 3, y1 + 3], [x0 - 3, y1 + 3]]), 8.0))
    pad_items.append(("CHAPEL", np.array([[272.0, 518.0], [286.0, 518.0], [286.0, 532.0], [272.0, 532.0]]), 8.0))
    pad_levels = {}
    poi_level = np.zeros((NY, NX))                       # the POI yards alone (a road into a site meets its yard)
    poi_w = np.zeros((NY, NX))
    for pid, poly, blend in pad_items:
        inside = g.inside(poly)
        if not inside.any():
            continue
        level = float(np.median(H[inside]))
        pad_levels[pid] = level
        w = 1.0 - smoothstep(0.0, blend, g.dist_outside(inside))
        take = w > pad_w
        pad_level = np.where(take, level, pad_level)
        pad_w = np.maximum(pad_w, w)
        pads |= inside
        if blend >= 20.0:
            take = w > poi_w
            poi_level = np.where(take, level, poi_level)
            poi_w = np.maximum(poi_w, w)
    H = H + (pad_level - H) * pad_w
    pad_soft = 1.0 - smoothstep(0.0, 2.0, g.dist_outside(pads))      # in a yard (and 2 m round it)

    # --- 4. the Showhome zone at exactly 0 (re-applied at the end)
    zone_w = 1.0 - smoothstep(0.0, FLAT_BLEND, g.dist_outside(zone))
    H = H * (1.0 - zone_w)

    # --- 5. ditches and hedge banks (roads and paths take their profiles from the ground before these: they cross a
    # ditch on a culvert and cut through a hedge bank, DIRECTION_LOG 38)
    H_fields = H.copy()
    for d in L["ditches"]:
        dist, *_ = g.line_field(d, 4.0)
        cut = 1.0 * (1.0 - smoothstep(0.6, 2.4, np.nan_to_num(dist, nan=99.0)))
        H -= cut * (1.0 - pad_w) * (1.0 - zone_w)
    cut_w = fill_layout.hedge_cut_weight(X, Y)                # --- fill: where it cuts through a hedgerow
    # no hedge bank in a yard, the river or the highway corridor (a hedgerow stops there, build_map_data.py)
    corridor = L["highway"]["deck_half"] + L["highway"]["slope"]          # the corridor's half width
    _, _, o_hw0, _, _ = g.line_field(hw, 80.0)
    bank_ok = (1.0 - pad_soft) * (d_river > 27.5) * (np.nan_to_num(np.abs(o_hw0), nan=999.0) > corridor + 1.0)
    for h in L["hedgerows"]:
        dist, *_ = g.line_field(h, 4.0)
        H += 0.35 * (1.0 - smoothstep(0.4, 2.6, np.nan_to_num(dist, nan=99.0))) * (1.0 - zone_w) * (1.0 - cut_w) * bank_ok
    # --- fill: Dike Farm's pond, a bowl `depth` deep in the middle, its rim at the ground
    px, py, pr, pdepth = fill_layout.POND
    H -= pdepth * (1.0 - smoothstep(pr * 0.45, pr + 1.2, np.hypot(X - px, Y - py))) * (1.0 - zone_w)

    # --- 6. road beds (zero cross-fall), weakest first so the main road wins. Each bed is flat a little past its
    # surface (ROAD_FLAT), so the 1 m grid's triangles under a road's edge are flat too and the road ribbon sits on
    # the ground across its whole width. Trodden paths get a light bed (smoothed along, level across): they follow
    # the ground without its bumps (DIRECTION_LOG 38). A road that crosses the river or the highway on a bridge holds
    # the deck's level at the deck's ends (BRIDGES) and eases back into its own profile on the approaches.
    d_hw, s_hw, o_hw, hw_dense, hw_s = g.line_field(hw, 80.0)
    hw_band = np.nan_to_num(np.abs(o_hw), nan=999.0)
    order = {"cover": 0, "field": 1, "gravel": 2, "street": 3, "main": 4}
    sigma = {"cover": PATH_SIGMA, "field": PATH_SIGMA, "gravel": 8.0, "street": 12.0, "main": 18.0}
    decks = bridge_decks(g, L, H_fields, river_dense, pad_levels)
    old_road = None
    road_masks = []
    for r in sorted(L["roads"], key=lambda r: order[r["kind"]]):
        half = r["width"] / 2.0
        flat = ROAD_FLAT[r["kind"]]
        dist, s, off, dense, s_at = g.line_field(r["line"], half + flat + r["verge"] + 4.0)
        dd = np.nan_to_num(dist, nan=999.0)
        road_masks.append((r, dd))
        prof = profile(g, H_fields, r["line"], sigma[r["kind"]])
        prof_s = np.arange(len(prof)) * 0.5
        # in the Showhome slot (exactly 0, step 11) a road is at 0 too, easing out of it, so it has no step at the
        # slot's edge
        in_flat = np.array([near_flat(p, 0.0) for p in resample(r["line"], 0.5)[: len(prof)]])
        if in_flat.any():
            gap = np.full(len(prof), 1e9)
            for k in np.flatnonzero(in_flat):
                gap = np.minimum(gap, np.abs(prof_s - prof_s[k]))
            prof = prof * smoothstep(0.0, FLAT_EASE, gap)
        through = np.zeros_like(dd, bool)                 # where the road runs on to a bridge or through U1
        for cid, deck in decks.items():
            if deck["road"] != r["id"]:
                continue
            s_a, s_b = road_s(dense, s_at, (deck["a"], deck["b"]))
            (s0, z0), (s1, z1) = sorted(((s_a, deck["top"][0]), (s_b, deck["top"][1])))
            level = np.interp(prof_s, [s0, s1], [z0, z1])
            out = np.maximum(s0 - prof_s, prof_s - s1).clip(0.0)
            wb = 1.0 - smoothstep(BRIDGE_LANDING, BRIDGE_LANDING + BRIDGE_RAMP, out)
            prof = prof + (level - prof) * wb
            reach = BRIDGE_LANDING + BRIDGE_RAMP
            through |= (dd < 30.0) & (np.nan_to_num(s, nan=-1e9) > s0 - reach) & (np.nan_to_num(s, nan=1e9) < s1 + reach)
        if r["id"] == "OLD_ROAD":
            u1 = np.array(L["crossings"]["U1"]["at"])
            through |= (dd < 30.0) & (np.hypot(X - u1[0], Y - u1[1]) < 75.0)
        # into a site's yard at the yard's own level (its pad and the pad's blend), so the site's gate and yard
        # surfaces are not buried under the road's bed
        target = at_s(prof, s) * (1.0 - poi_w) + poi_level * poi_w
        w = 1.0 - smoothstep(half + flat, half + flat + r["verge"] + 2.0, dd)
        # (the bed stops where its surface stops: at the river's bank tops and the highway corridor's edge)
        w = w * np.where(through, 1.0, (hw_band > corridor + 0.5) * (d_river > 25.5))
        H = H + (target - H) * w
        if r["id"] == "OLD_ROAD":
            old_road = (prof, s, dd)

    # --- 7. the highway: smooth deck, +6 m embankment south, -6 m cutting north. The deck is flat to a gravel
    # shoulder HW_SHOULDER past the asphalt, then the slopes (12 m from the asphalt's edge to the corridor's edge).
    deck_half, slope = L["highway"]["deck_half"], L["highway"]["slope"]
    base = profile(g, H, hw, 90.0)
    P = resample(hw, 0.5)
    rel = np.interp(P[:, 1], [700.0, 773.0, 850.0], [6.0, 0.0, -6.0])
    rel = np.where(P[:, 1] < 700.0, 6.0, np.where(P[:, 1] > 850.0, -6.0, rel))
    deck = ndimage.gaussian_filter1d(base + rel, 40.0, mode="nearest")
    deck_z = at_s(deck, s_hw)
    t = np.clip((hw_band - deck_half - HW_SHOULDER) / (slope - HW_SHOULDER), 0.0, 1.0)
    in_corr = hw_band <= deck_half + slope
    H = np.where(in_corr, deck_z + (H - deck_z) * t, H)
    deck_mask = hw_band <= deck_half

    # U1: the Old Road stays at grade through the embankment (the deck above it is a brush)
    u1 = np.array(L["crossings"]["U1"]["at"])
    prof, s_old, dd_old = old_road
    near_u1 = np.hypot(X - u1[0], Y - u1[1]) < 60.0
    tunnel = near_u1 & (dd_old <= 6.0) & in_corr
    H = np.where(tunnel, at_s(prof, s_old), H)

    # --- 8. the flood dike along the south edge (+5 m, crest y -4..-10, outside the playable rect)
    foot = g.sample(H, np.stack([g.xs, np.full(NX, 8.0)], axis=1))
    foot = ndimage.gaussian_filter1d(foot, 30.0, mode="nearest")
    crest = float(np.median(foot)) + DIKE_RISE
    polder = foot[None, :] - 0.8
    up = foot[None, :] + (crest - foot[None, :]) * np.clip((8.0 - Y) / 12.0, 0.0, 1.0)      # y 8 -> -4
    down = crest + (polder - crest) * np.clip((-10.0 - Y) / 12.0, 0.0, 1.0)              # y -10 -> -22
    dike = np.where(Y >= -4.0, up, np.where(Y >= -10.0, crest, down))
    dike_mask = Y < 8.0
    H = np.where(dike_mask, dike, H)

    # --- 9. the river channel: riprap banks, water 2.3 / 3.1 m below the bank tops, a 1.6 m bed
    weir = np.array(L["crossings"]["C3"]["at"])
    s_weir = float(river_s[np.argmin(np.linalg.norm(river_dense - weir, axis=1))])
    water = np.where(np.nan_to_num(s_river, nan=0.0) < s_weir, WATER_UP, WATER_DN)
    hw_r, bank = L["river"]["half_width"], L["river"]["bank"]
    bed = water - RIVER_DEPTH + (RIVER_DEPTH - 0.3) * smoothstep(12.0, hw_r, d_river)
    bank_z = water + (BANK_TOP - water) * np.clip((d_river - hw_r) / bank, 0.0, 1.0)
    chan = np.where(d_river <= hw_r, bed, bank_z)
    in_chan = d_river <= hw_r + bank
    H = np.where(in_chan, chan, H)
    # through the dike the channel continues (the sluice structure stands in it)

    # --- 9b. the decks' landings: the ground at each deck end is the deck's own level, across the deck's width and
    # a few metres past its end, eased back into the ground around (on the bank tops and the cutting's top edges only)
    H = deck_landings(g, H, decks, d_river, hw_band, deck_half + slope)

    # --- 10. the plant's aeration basin (water at -3 below the yard)
    basin = None
    for s in L["structures"]:
        if s.get("style") == "basin":
            basin = s["rect"]
    if basin:
        bm = g.rect((basin[0] + 0.5, basin[1] + 0.5, basin[2] - 0.5, basin[3] - 0.5))
        yard = float(np.median(H[g.rect(basin, 6.0) & ~g.rect(basin, 1.0)]))
        H = np.where(bm, yard - 3.3, H)

    # --- 11. Showhome zone exact, and holes where the v3 kit has its own ground below grade
    H = np.where(zone, 0.0, H)
    holes = v3_holes(g)
    # the water treatment plant (plant.py builds floors over these): the pump house's wet-well basement and the
    # outfall channel, both below the yard
    holes |= g.rect((658.6, 336.6, 671.4, 345.4))
    holes |= g.rect((645.0, 271.2, 762.0, 272.8))
    H = np.clip(H, H_OFFSET + 0.01, H_OFFSET + H_SCALE * 65000)

    cover = classify(g, L, d_river, hw_band, deck_half, slope, road_masks, pads, zone, dike_mask, basin)
    return g, L, H, holes, cover, dict(crest=crest, s_weir=s_weir, river=river_dense.tolist(),
                                       basin=basin, deck_profile=deck, decks=decks)


def v3_holes(g):
    """Grid samples inside the footprint of a Showhome v3 volume that goes below -0.3 m (basement, pits). The kit's
    own ground covers them; every quad touching such a sample is a hole."""
    holes = np.zeros((g.ny, g.nx), bool)
    vols = []
    for f in ("collision.json", os.path.join("extension", "collision.json")):
        path = os.path.join(V3, f)
        if os.path.exists(path):
            vols += json.load(open(path, encoding="utf-8"))["volumes"]
    for v in vols:
        lo, hi = v["aabb"]["min"], v["aabb"]["max"]
        if lo[2] < -0.3 and v["phys"] not in ("foliage_thin", "foliage_dense", "glass"):
            holes |= g.rect((lo[0], lo[1], hi[0], hi[1]))
    # a hole is only safe where the kit has a floor: check every hole sample is under some v3 volume top
    floors = [v for v in vols if v["phys"] not in ("foliage_thin", "glass") and v["aabb"]["max"][2] <= 0.1]
    js, is_ = np.nonzero(holes)
    pts = np.stack([g.xs[is_], g.ys[js]], axis=1)
    covered = np.zeros(len(pts), bool)
    for v in floors:
        lo, hi = v["aabb"]["min"], v["aabb"]["max"]
        covered |= (pts[:, 0] >= lo[0] - 1.01) & (pts[:, 0] <= hi[0] + 1.01) & (pts[:, 1] >= lo[1] - 1.01) & (
            pts[:, 1] <= hi[1] + 1.01)
    if len(pts):
        print(f"v3 holes: {len(pts)} samples, {int((~covered).sum())} without a v3 floor nearby")
    return holes


def classify(g, L, d_river, hw_band, deck_half, slope, road_masks, pads, zone, dike_mask, basin):
    """Land cover at quad centres, (ny-1, nx-1)."""
    q = Grid(X0 + 0.5, Y0 + 0.5, NX - 1, NY - 1)

    def at_q(a):
        return 0.25 * (a[:-1, :-1] + a[1:, :-1] + a[:-1, 1:] + a[1:, 1:])

    cov = np.full((NY - 1, NX - 1), C["meadow"], np.uint8)
    # meadow parcels: a jittered Voronoi patchwork (straight edges, like real parcels), some grazed, some hay
    prng = np.random.default_rng(7)
    gx, gy = np.meshgrid(np.arange(X0, X0 + NX, 95.0), np.arange(Y0, Y0 + NY, 85.0))
    seeds = np.stack([gx.ravel(), gy.ravel()], 1) + prng.uniform(-30.0, 30.0, (gx.size, 2))
    kind = prng.choice([C["meadow"], C["pasture"], C["fallow"]], size=len(seeds), p=[0.5, 0.35, 0.15])
    _, near = cKDTree(seeds).query(np.stack([q.X.ravel(), q.Y.ravel()], 1))
    cov[:] = kind[near].reshape(cov.shape).astype(np.uint8)
    for f in L["fields"]:
        crop = FIELD_CROP.get(f["id"], "wheat")
        m = q.inside(f["poly"])
        bit = ROW_BIT if f["stripe"] < 0 else 0
        cov[m] = C[crop] | bit
        if f["id"] in HARVEST_EDGE:
            # cut east of the line along the rows through the edge point (rows at +-60 degrees)
            ex, ey = HARVEST_EDGE[f["id"]]
            a = np.radians(60.0 if f["stripe"] > 0 else -60.0)
            side = (q.X - ex) * np.sin(a) - (q.Y - ey) * np.cos(a)
            cov[m & (side > 0)] = C["stubble"] | bit
    n = L["nursery"]
    cov[q.rect((n["x0"], n["y0"], n["x1"], n["y1"]))] = C["nursery"]
    for f in L["forests"]:
        cov[q.inside(to_grid_edge(f["poly"]))] = C["forest"]
    for cx, cy, r in L["clearings"]:
        cov[np.hypot(q.X - cx, q.Y - cy) < r] = C["clearing"]
    uncut = fill_layout.hedge_cut_weight(q.X, q.Y) < 0.5      # --- fill: no bank where it cuts through a hedgerow
    for h in L["hedgerows"]:
        dist, *_ = q.line_field(h, 3.0)
        cov[(np.nan_to_num(dist, nan=99.0) < 2.2) & uncut] = C["hedge_bank"]
    for d in L["ditches"]:
        dist, *_ = q.line_field(d, 3.0)
        cov[np.nan_to_num(dist, nan=99.0) < 2.0] = C["ditch"]
    px, py, pr, _ = fill_layout.POND
    cov[np.hypot(q.X - px, q.Y - py) < pr + 1.0] = C["ditch"]
    pq = at_q(pads.astype(float)) > 0.5
    field = cov.copy()
    cov[pq] = C["pad_gravel"]
    for k, cls in fill_layout.PAD_COVER.items():               # --- fill: yards that are not gravel
        m = q.rect(fill_layout.PADS[k], grow=3.5)
        cov[m] = field[m] if cls is None else C[cls]
    cov[fill_layout.worn_mask(q.X, q.Y)] = C["dirt"]
    for p in L["pois"]:
        cls = dict(FARM="dirt", HUT="clearing", CONTAINER="pad_concrete", PLANT="pad_gravel",
                   SUBSTATION="pad_gravel", STORAGE="pad_concrete", GAS="pad_concrete", SLUICE="pad_gravel").get(p["id"])
        if cls:
            cov[q.inside(p["poly"])] = C[cls]
    cov[at_q(dike_mask.astype(float)) > 0.5] = C["dike"]
    hb = at_q(hw_band)
    # (the shoulder is grass under build_map_data.py's gravel strip, which hides the deck's 1 m steps)
    cov[(hb > deck_half) & (hb <= deck_half + slope)] = C["slope"]
    cov[hb <= deck_half] = C["deck"]
    for r, dd in road_masks:
        dq = at_q(dd)
        half = r["width"] / 2.0
        if r["kind"] in ("main", "street"):
            cov[(dq > half) & (dq <= half + r["verge"])] = C["verge"]
            cov[dq <= half] = C["road_bed"]
        # the finish (DIRECTION_LOG 40): tracks and paths keep the ground they cross (meadow, crop, forest floor);
        # their strips' ragged edges and a track's middle show it (a bed class drew a 1 m stepped band round them)
    dr = at_q(d_river)
    # the finish: riprap only where the banks were built up; elsewhere grass down to the water, where
    # build_map_data draws a ragged mud strip (dress.shore()) and the reeds stand
    made = q.Y < 45.0
    for cid in ("C1", "C2", "C3"):
        ax, ay = L["crossings"][cid]["at"]
        made |= np.hypot(q.X - ax, q.Y - ay) < RIPRAP_NEAR
    for p in L["pois"]:
        if p["id"] in ("PLANT", "SLUICE"):
            P = np.asarray(p["poly"], float)
            made |= q.rect((*P.min(0), *P.max(0)), grow=RIPRAP_NEAR * 0.6)
    cov[(dr > 20.0) & (dr <= 27.5) & ~made] = C["bank_grass"]
    cov[(dr > 25.0) & (dr <= 27.5) & made] = C["bank_grass"]
    cov[(dr > 20.0) & (dr <= 25.0) & made] = C["riprap"]
    cov[dr <= 20.0] = C["riverbed"]
    # the Showhome slot: lawns and verges around the show homes, worksite dirt around the campus (y > 685)
    zq = at_q(zone.astype(float)) > 0.5
    cov[zq & (q.Y < 685.0)] = C["verge"]
    cov[zq & (q.Y >= 685.0)] = C["site"]
    if basin:
        cov[q.rect(basin)] = C["pad_concrete"]
    return cov


def encode(H, holes):
    v = np.round((H - H_OFFSET) / H_SCALE).astype(np.int64)
    v = np.clip(v, 0, 65534).astype(np.uint16)
    v[holes] = HOLE
    return v


def write(g, L, H, holes, cover, info):
    os.makedirs(GAME_OUT, exist_ok=True)
    hv = encode(H, holes)
    hb = hv.astype("<u2").tobytes()
    cb = cover.astype(np.uint8).tobytes()
    open(os.path.join(GAME_OUT, "height.bin"), "wb").write(hb)
    open(os.path.join(GAME_OUT, "cover.bin"), "wb").write(cb)
    header = dict(
        schema=1,
        map_id="extraction",
        frame="design metres: x east, y north, z up; origin = the playable rect's SW corner; bevy = (x, z, -y)",
        generator="assets/maps/extraction/src/terrain.py",
        origin=[X0, Y0], cell_m=CELL, nx=NX, ny=NY,
        triangulation="each quad split along its SW-NE diagonal (x+, y+)",
        height=dict(file="height.bin", format="u16 little-endian, row-major, row 0 = south", offset_m=H_OFFSET,
                    scale_m=H_SCALE, hole=HOLE, sha256=hashlib.sha256(hb).hexdigest()),
        cover=dict(file="cover.bin", format="u8 per quad, (ny-1) x (nx-1), row 0 = south; low 5 bits = class, "
                   "0x80 = crop rows at -60 deg (else +60 deg)", sha256=hashlib.sha256(cb).hexdigest()),
        playable=[0.0, 0.0, 1300.0, 1100.0],
        showhome_flat=list(SHOWHOME_FLAT),
        water=dict(bank_top=BANK_TOP, upstream=WATER_UP, downstream=WATER_DN, weir_s=round(info["s_weir"], 2),
                   note="upstream of the weir (north, s < weir_s along the river line) and downstream to the sluice"),
        dike_crest=round(info["crest"], 3),
        # the decks (build_map_data.py builds them at these ends and levels; their roads meet them there)
        crossings=info["decks"],
        # the highway deck's level along its centre line (extended 160 m past the layout's ends), every 0.5 m: the
        # deck furniture stands on it, also over the U1 cut
        highway=dict(deck_half=L["highway"]["deck_half"], shoulder=HW_SHOULDER, slope=L["highway"]["slope"],
                     profile_step=0.5, profile=[round(float(v), 3) for v in info["deck_profile"]]),
        families=FAMILIES,
        classes=[dict(id=cid, name=name, family=fam, tint=list(tint), phys=phys) for cid, name, fam, tint, phys in CLASSES],
        stats=dict(min_z=round(float(H[~holes].min()), 3), max_z=round(float(H[~holes].max()), 3),
                   holes=int(holes.sum())),
    )
    with open(os.path.join(GAME_OUT, "terrain.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(header, f, indent=1)
        f.write("\n")
    print("terrain:", header["stats"], "crest", header["dike_crest"])
    preview(H, holes, cover)


def preview(H, holes, cover):
    from PIL import Image
    pal = {cid: tint for cid, _, _, tint, _ in CLASSES}
    tex = {"wheat": (0.86, 0.72, 0.36), "maize": (0.45, 0.55, 0.22), "plough": (0.42, 0.30, 0.22),
           "forest": (0.25, 0.36, 0.18), "soil": (0.55, 0.46, 0.34), "rock": (0.5, 0.5, 0.48),
           "pad": (0.6, 0.6, 0.58), "grass": (0.55, 0.62, 0.35), "stubble": (0.9, 0.76, 0.42)}
    fam = {cid: f for cid, _, f, _, _ in CLASSES}
    lut = np.zeros((256, 3))
    for cid in pal:
        for bit in (0, ROW_BIT):
            lut[cid | bit] = np.array(pal[cid]) * np.array(tex[fam[cid]])
    rgb = lut[cover]
    gy, gx = np.gradient(H[:-1, :-1])
    shade = np.clip(0.75 + (gx * -0.6 + gy * 0.6) * 0.9, 0.35, 1.25)
    img = np.clip(rgb * shade[..., None], 0, 1) ** (1 / 2.2)
    img = (img[::-1] * 255).astype(np.uint8)
    im = Image.fromarray(img).resize((1152, 960), Image.LANCZOS)
    im.save(PREVIEW)
    print("preview", PREVIEW)


if __name__ == "__main__":
    g, L, H, holes, cover, info = build()
    write(g, L, H, holes, cover, info)
