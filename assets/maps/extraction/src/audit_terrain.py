"""Audit of Landfall Valley's ground: terrain, roads, crossings, river edges, sites and vegetation (DIRECTION_LOG 38).

    python audit_terrain.py                 (after build_map_data.py: it reads _work/static_meshes.npz)
    python audit_terrain.py --json out.json

Reads the deployed map (terrain, collision.json, vegetation.json, placements.ron) and the static kit's work meshes,
samples the surfaces the game draws and collides with, and prints every problem with its design position (metres,
x east, y north). The checks:

- roads: each ribbon (built exactly as build_map_data.roads() builds it) against the terrain under it: terrain
  poking through, ribbons floating; kerbs and paving without a face toward the road; road ribbons overlapping at
  the same height (junctions that z-fight); the grade along each road and the cross-fall;
- crossings: each deck's ends against its approach (step, gap, lip), the deck's visual surface against its
  collision, piers against the bed, rails, the clearance under the overpass and the underpass;
- river: the terrain at the water's edges (water edge in the air or under the bank), the bed under the water;
- sites: upward faces of the static kit near the ground (yards, floors, roads, decks) with terrain above them,
  standing volumes (walls, posts, fences, vehicles) whose foot floats, catalog props off the ground;
- terrain: slopes over the walkable limit on the routes, steep quads with stretched textures, holes;
- vegetation: trunks on roads, decks, water, banks or inside solid volumes;
- the edge: the bounds clips seal the playable rect.

Nothing here changes the map; the fixes are in terrain.py and build_map_data.py.
"""
import argparse
import json
import math
import os
import re
import sys

import numpy as np
from scipy.spatial import cKDTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build_map_data as bmd  # noqa: E402  (its module state: the layout, the terrain, the line helpers)
from xgeo import GAME, normals2d, point_in_poly, resample  # noqa: E402

T = bmd.T
L = bmd.L
CROSS = bmd.CROSS
WORK = bmd.WORK
STEP_UP = 0.35          # movement.ron step_height
MAX_SLOPE = 46.0        # movement.ron max_slope_deg

ISSUES = []


def issue(kind, where, value, note, sev="fix"):
    ISSUES.append(dict(kind=kind, x=round(float(where[0]), 1), y=round(float(where[1]), 1), value=round(float(value), 3),
                       note=note, sev=sev))


def zh(x, y):
    """Terrain height like Terrain.z, but NaN over holes (another kit supplies the ground there)."""
    x = np.asarray(x, float)
    y = np.asarray(y, float)
    gx = np.clip((x - T.x0) / T.cell, 0, T.nx - 1.000001)
    gy = np.clip((y - T.y0) / T.cell, 0, T.ny - 1.000001)
    i = np.floor(gx).astype(int)
    j = np.floor(gy).astype(int)
    u, v = gx - i, gy - j
    H = T.H
    h00, h10, h01, h11 = H[j, i], H[j, i + 1], H[j + 1, i], H[j + 1, i + 1]
    a = h00 + (h10 - h00) * u + (h11 - h10) * v
    b = h00 + (h11 - h01) * u + (h01 - h00) * v
    return np.where(u >= v, a, b)


class Volumes:
    """collision.json's volumes with a coarse grid index over their footprints."""

    CELL = 8.0

    def __init__(self):
        self.doc = json.load(open(os.path.join(GAME, "collision.json"), encoding="utf-8"))
        self.vols = self.doc["volumes"]
        self.grid = {}
        for k, v in enumerate(self.vols):
            lo, hi = v["aabb"]["min"], v["aabb"]["max"]
            for gx in range(int(lo[0] // self.CELL), int(hi[0] // self.CELL) + 1):
                for gy in range(int(lo[1] // self.CELL), int(hi[1] // self.CELL) + 1):
                    self.grid.setdefault((gx, gy), []).append(k)

    def near(self, x, y):
        return self.grid.get((int(x // self.CELL), int(y // self.CELL)), [])

    def contains(self, k, p, eps=1e-3):
        planes = np.asarray(self.vols[k]["planes"], float)
        return bool(np.all(planes[:, :3] @ p <= planes[:, 3] + eps))

    def top_at(self, k, x, y):
        """The top of volume k over (x, y) (its highest point on that vertical line), or None outside it."""
        planes = np.asarray(self.vols[k]["planes"], float)
        lo, hi = self.vols[k]["aabb"]["min"][2], self.vols[k]["aabb"]["max"][2]
        # the vertical line meets each plane n.p <= d: z bound per plane
        zmax, zmin = hi + 1.0, lo - 1.0
        for nx_, ny_, nz_, d in planes:
            rest = d - nx_ * x - ny_ * y
            if abs(nz_) < 1e-9:
                if rest < -1e-4:
                    return None
            elif nz_ > 0:
                zmax = min(zmax, rest / nz_)
            else:
                zmin = max(zmin, rest / nz_)
        return zmax if zmax >= zmin - 1e-4 else None

    def support(self, x, y, z, below=0.12, above=0.05):
        """A walkable top (a solid volume) within `below` under z (or `above` over it) at (x, y)."""
        for k in self.near(x, y):
            v = self.vols[k]
            if v.get("kind", "solid") != "solid":
                continue
            t = self.top_at(k, x, y)
            if t is not None and z - below <= t <= z + above:
                return v
        return None


# ------------------------------------------------------------------ ribbons
def ribbon_samples(P, off0, off1, lift, keep, n_along=4, n_across=5, zf=None, fit=True, row=None):
    """Points on a ribbon (as build_map_data.ribbon() builds it: rows at most RIBBON_ROW apart across, fitted over
    the ground, each quad split into two triangles) with the ribbon's own height: arrays (x, y, z_ribbon, k (station),
    u (0..1 across))."""
    zf = zf or T.z
    m = len(P)
    if hasattr(bmd, "ribbon_vertices"):
        V, rows, offs = bmd.ribbon_vertices(P, off0, off1, lift, keep, zf, fit, row=row)
        edges = [V[r_ * m:(r_ + 1) * m, :2] for r_ in range(rows + 1)]
        zs_ = [V[r_ * m:(r_ + 1) * m, 2] for r_ in range(rows + 1)]
    else:
        n, _ = normals2d(P)
        rows = max(1, int(math.ceil((off1 - off0) / 4.5)))
        offs = np.linspace(off0, off1, rows + 1)
        edges = [P + n * o for o in offs]
        zs_ = [zf(e[:, 0], e[:, 1]) + lift for e in edges]
    xs, ys, zs, ks, us = [], [], [], [], []
    per_row = max(1, n_across // rows)
    for k in range(len(P) - 1):
        if keep is not None and not (keep[k] and keep[k + 1]):
            continue
        for r_ in range(rows):
            a, b, za, zb = edges[r_], edges[r_ + 1], zs_[r_], zs_[r_ + 1]
            # quad (A0=a[k], A1=a[k+1], B1=b[k+1], B0=b[k]) as triangles (A0, A1, B1) and (A0, B1, B0)
            A0 = np.array([*a[k], za[k]])
            A1 = np.array([*a[k + 1], za[k + 1]])
            B1 = np.array([*b[k + 1], zb[k + 1]])
            B0 = np.array([*b[k], zb[k]])
            for i in range(n_along + 1):
                t = i / n_along
                for j in range(per_row + 1):
                    u = j / per_row
                    if t >= u:
                        p = A0 + (A1 - A0) * (t - u) + (B1 - A0) * u
                    else:
                        p = A0 + (B1 - A0) * t + (B0 - A0) * (u - t)
                    xs.append(p[0])
                    ys.append(p[1])
                    zs.append(p[2])
                    ks.append(k)
                    us.append((r_ + u) / rows)
    return np.array(xs), np.array(ys), np.array(zs), np.array(ks), np.array(us)


def road_keep(r, P):
    return bmd.road_keep(r, P)


def worst(mask, vals, xs, ys, pick=max):
    if not mask.any():
        return None
    idx = np.flatnonzero(mask)
    i = idx[np.argmax(vals[idx])] if pick is max else idx[np.argmin(vals[idx])]
    return i


def clusters(xs, ys, vals, mask, radius=12.0):
    """Groups flagged samples into spots (radius m): [(x, y, worst value, count)]."""
    idx = np.flatnonzero(mask)
    if len(idx) == 0:
        return []
    order = idx[np.argsort(-vals[idx])]
    spots = []
    for i in order:
        for s in spots:
            if math.hypot(xs[i] - s[0], ys[i] - s[1]) < radius:
                s[3] += 1
                break
        else:
            spots.append([xs[i], ys[i], vals[i], 1])
    return spots


def lift_of(r):
    return bmd.road_lift(r) if hasattr(bmd, "road_lift") else (0.035 if r["kind"] in ("main", "street") else 0.025)


def stations(r):
    return bmd.road_stations(r) if hasattr(bmd, "road_stations") else resample(r["line"], 2.0)


GROUND = getattr(bmd, "surface_z", T.z)       # what a road lies on: the terrain or a deck it runs over


def row_of(r):
    """The row spacing the build gave a road's ribbon (build_map_data.roads())."""
    return getattr(bmd, "RIBBON_ROW", None) if r["kind"] == "gravel" else None


def ground_of(r):
    """The ground the build put a road's ribbon vertices on (build_map_data.road_ground)."""
    return bmd.road_ground(r) if hasattr(bmd, "road_ground") else GROUND


def audit_highway():
    """The highway's asphalt against the ground under it (the terrain, or the deck profile over U1)."""
    line = bmd.extend(L["highway"]["line"], 160.0)
    P, s = resample(line, 2.0)
    keep = bmd.in_grid(P[:, 0], P[:, 1], 4.0) & (P[:, 0] > 0) & (P[:, 0] < 1300) & (P[:, 1] > 0) & (P[:, 1] < 1100)
    dh = L["highway"]["deck_half"]
    zf = getattr(bmd, "hw_deck_z", None)
    xs, ys, zs, ks, us = ribbon_samples(P, -dh, dh, 0.03, keep, 2, 9, zf=zf, fit=False)
    tz = zh(xs, ys)
    u1 = np.array(CROSS["U1"]["at"])
    ok = np.isfinite(tz) & (np.hypot(xs - u1[0], ys - u1[1]) > 25.0)      # (over the U1 cut the slab carries it)
    d = zs - tz
    poke = ok & (d < 0.0)
    for x, y, v, c in clusters(xs, ys, -d, poke, 25.0):
        issue("highway_poke", (x, y), v, f"highway: terrain {v * 100:.0f} cm above its asphalt ({c} samples)")
    return dict(samples=int(ok.sum()), poke=int(poke.sum()), min_gap=round(float(d[ok].min()), 3))


def audit_roads():
    out = {}
    for r in bmd.all_roads():
        P, s = stations(r)
        if len(P) < 2:
            continue
        keep = road_keep(r, P)
        if keep.sum() < 2:
            continue
        h = r["width"] / 2.0
        lift = lift_of(r)
        xs, ys, zs, ks, us = ribbon_samples(P, -h, h, lift, keep, zf=ground_of(r), row=row_of(r))
        tz = GROUND(xs, ys)
        d = zs - tz                     # ribbon above its ground (lift when flush)
        poke = d < -0.005                     # (5 mm: the fit clears 4 mm between its samples)
        flo = (d > 0.15) & ((us == 0) | (us == 1))
        rep = dict(kind=r["kind"], samples=len(d), min_gap=round(float(d.min()), 3), max_gap=round(float(d.max()), 3),
                   poke=int(poke.sum()), float_edges=int(flo.sum()))
        for x, y, v, c in clusters(xs, ys, -d, poke):
            issue("road_poke", (x, y), v, f"{r['id']}: terrain {v * 100:.0f} cm above the road surface ({c} samples)")
        for x, y, v, c in clusters(xs, ys, d, flo):
            issue("road_float", (x, y), v, f"{r['id']}: road edge {v * 100:.0f} cm above the ground ({c} samples)")
        # grade along the centre line and cross-fall
        zc = GROUND(P[:, 0], P[:, 1])
        ok = keep[:-1] & keep[1:]
        if ok.any():
            g = np.abs(np.diff(zc)) / np.maximum(np.diff(s), 1e-6)
            g = np.where(ok, g, 0.0)
            i = int(np.argmax(g))
            rep["max_grade_pct"] = round(float(g[i] * 100), 1)
            if math.degrees(math.atan(g[i])) > 20.0:
                issue("road_grade", P[i], math.degrees(math.atan(g[i])), f"{r['id']}: {math.degrees(math.atan(g[i])):.0f} deg along the road")
        n, _ = normals2d(P)
        zl = T.z(*(P + n * -h).T)
        zr = T.z(*(P + n * h).T)
        cf = np.where(keep, np.abs(zl - zr) / (2 * h), 0.0)
        i = int(np.argmax(cf))
        rep["max_crossfall_pct"] = round(float(cf[i] * 100), 1)
        if r["kind"] in ("main", "street") and cf[i] > 0.06:
            issue("road_crossfall", P[i], cf[i] * 100, f"{r['id']}: {cf[i] * 100:.0f} % cross-fall")
        if r["kind"] == "street":
            # kerb strips 0.11 m up need a face toward the carriageway (build_map_data.curtain)
            rep["kerb_face"] = hasattr(bmd, "curtain")
            if not rep["kerb_face"]:
                kk = np.flatnonzero(keep)
                issue("kerb_no_face", P[kk[len(kk) // 2]], 0.11,
                      f"{r['id']}: kerb is a flat strip 11 cm above the road with no face toward it ({len(kk)} stations)")
        out[r["id"]] = rep
    return out


def audit_road_overlaps():
    """Ribbons of different roads overlapping at (nearly) the same height: z-fighting at junctions."""
    rows = []
    for r in bmd.all_roads():
        P, s = stations(r)
        if len(P) < 2:
            continue
        keep = road_keep(r, P)
        if keep.sum() < 2:
            continue
        h = r["width"] / 2.0
        xs, ys, zs, ks, us = ribbon_samples(P, -h, h, lift_of(r), keep, 2, 3, zf=ground_of(r), row=row_of(r))
        rows.append((r, xs, ys, zs))
    found = []
    for i in range(len(rows)):
        ri, xi, yi, zi = rows[i]
        ti = cKDTree(np.column_stack([xi, yi]))
        for j in range(i + 1, len(rows)):
            rj, xj, yj, zj = rows[j]
            d, k = ti.query(np.column_stack([xj, yj]), distance_upper_bound=0.6)
            hit = np.isfinite(d)
            if hit.sum() < 3:
                continue
            # road i's surface at road j's very points (linear over i's samples near them)
            near = np.unique(np.concatenate(ti.query_ball_point(np.column_stack([xj[hit], yj[hit]]), 2.0)))
            if len(near) < 4:
                continue
            from scipy.interpolate import LinearNDInterpolator
            zi_at = LinearNDInterpolator(np.column_stack([xi[near], yi[near]]), zi[near])(xj[hit], yj[hit])
            dz = np.abs(zj[hit] - zi_at)
            close = np.isfinite(dz) & (dz < 0.0015)   # within depth precision of each other: they z-fight
            if close.sum() >= 3:
                q = np.flatnonzero(hit)[np.flatnonzero(close)[0]]
                found.append((ri["id"], rj["id"], int(close.sum())))
                issue("road_overlap", (xj[q], yj[q]), float(np.median(dz[close])),
                      f"{ri['id']} and {rj['id']} overlap within {np.median(dz[close]) * 100:.1f} cm ({int(close.sum())} samples): z-fight")
    return found


# ------------------------------------------------------------------ crossings
def deck_line(cid, ext):
    a, b, d, nn, yaw, L_ = bmd.span_frame(cid, ext)
    return a, b, d, nn, L_


def approach(road_id, end_xy, toward_xy):
    """The approach road's ribbon height and position nearest to a deck end, on the land side."""
    r = next(x for x in bmd.all_roads() if x["id"] == road_id)
    P, s = resample(r["line"], 2.0)
    keep = road_keep(r, P)
    lift = 0.035 if r["kind"] in ("main", "street") else 0.025
    idx = np.flatnonzero(keep)
    j = idx[np.argmin(np.linalg.norm(P[idx] - end_xy, axis=1))]
    return P[j], float(T.z(*P[j]) + lift), r


def audit_decks():
    """Each deck in terrain.json against its ground and its road: both ends level with the terrain under the deck end
    (no step, no lip), the approach road's surface level with the deck's, the bank tops under the deck ends (no deck
    end over the riprap), the deck's collision top where its surface is drawn."""
    rep = {}
    doc = json.load(open(os.path.join(GAME, "collision.json"), encoding="utf-8"))
    by_name = {v["name"]: v for v in doc["volumes"]}
    for cid, c in bmd.DECKS.items():
        a, b, d, nn, L_, _ = bmd.deck_geom(cid)
        r = dict(top=c["top"], ends={})
        for end, p, z in (("a", a, c["top"][0]), ("b", b, c["top"][1])):
            # the ground just past the end, across the deck's width
            q = [p - d * 0.6 * (1 if end == "a" else -1) + nn * o for o in np.linspace(-c["half_w"] * 0.8, c["half_w"] * 0.8, 5)]
            q = np.array(q)
            g = zh(q[:, 0], q[:, 1])
            step = float(np.nanmax(np.abs(g - z)))
            dr, _, _ = bmd.RIVER.query(p[None])
            r["ends"][end] = dict(step=round(step, 3), d_river=round(float(dr[0]), 2))
            if step > 0.03:
                issue("deck_step", p, step, f"{cid} end {end}: the ground beside the deck end is {step * 100:.0f} cm off its top")
            if cid != "O1" and dr[0] < 25.5:
                issue("deck_end_bank", p, dr[0], f"{cid} end {end} stands over the riprap ({dr[0]:.1f} m from the river centre)")
        # the road over it: its surface at the deck ends against the deck top + its lift
        road = c.get("road")
        if road:
            rr = next(x for x in bmd.all_roads() if x["id"] == road)
            P, s = stations(rr)
            keep = road_keep(rr, P)
            for end, p, z in (("a", a, c["top"][0]), ("b", b, c["top"][1])):
                k = np.flatnonzero(keep)
                j = k[np.argmin(np.linalg.norm(P[k] - p, axis=1))]
                gap = float(np.linalg.norm(P[j] - p))
                zr = float(GROUND(*P[j])) + lift_of(rr)
                r["ends"][end].update(road_gap_m=round(gap, 2), road_z=round(zr, 3))
                if gap > 1.0:
                    issue("deck_road_gap", p, gap, f"{cid} end {end}: {road}'s surface ends {gap:.1f} m short of the deck")
        # collision against the drawn top
        name = {"C2": "COL_c2_deck", "C1": "COL_c1_deck", "O1": "COL_o1_deck", "C3": "COL_c3_deck"}[cid]
        v = by_name.get(name)
        if v:
            r["collision_top"] = round(float(v["aabb"]["max"][2]), 3)
            if abs(v["aabb"]["max"][2] - max(c["top"])) > 0.02:
                issue("deck_collision", (a + b) / 2, v["aabb"]["max"][2] - max(c["top"]),
                      f"{cid}: collision top {v['aabb']['max'][2]:.2f} against the deck's {max(c['top']):.2f}")
        rep[cid] = r
    return rep


def audit_crossings():
    if hasattr(bmd, "DECKS"):
        return audit_decks()
    rep = {}
    # C2 Road Bridge (build_map_data.crossings): deck box top = deck_top, asphalt at +0.012, ends 1.5 m past a/b
    for cid, road_id, ext, surf in (("C2", "OLD_ROAD", 1.5, 0.012), ("C1", "FOREST_TRACK", 1.0, 0.0),
                                    ("C3", "FD_FARM_WEIR", 0.5, 0.0)):
        top = bmd.deck_top(cid)
        a, b, d, nn, L_ = deck_line(cid, ext if cid != "C3" else 0.5)
        r = {}
        for end, toward in (("west", a), ("east", b)):
            try:
                p, z_road, road = approach(road_id, toward, None)
            except StopIteration:
                continue
            gap = float(np.linalg.norm(p - toward))
            # how far the last kept ribbon station is from the deck end along the span
            terr_end = float(T.z(*toward))
            step = top - terr_end
            r[end] = dict(deck_top=round(top, 3), ground_at_end=round(terr_end, 3), step=round(step, 3),
                          road_end=[round(float(p[0]), 1), round(float(p[1]), 1)], road_z=round(z_road, 3),
                          road_to_deck_end_m=round(gap, 1), road_vs_deck=round(top + surf - z_road, 3))
            if abs(step) > 0.04:
                issue("deck_step", toward, step, f"{cid} {end} end: deck top {step * 100:+.0f} cm against the ground")
            if abs(top + surf - z_road) > 0.04 and gap < 6:
                issue("deck_road", toward, top + surf - z_road,
                      f"{cid} {end}: deck surface {(top + surf - z_road) * 100:+.0f} cm against the approach road")
        rep[cid] = r
    # O1 overpass: a sloped hull from (a, za) to (b, zb), a flat gravel quad at max + 0.07
    a, b, d, nn, L_ = deck_line("O1", 1.0)
    za, zb = float(T.z(*a)), float(T.z(*b))
    top = max(za, zb) + 0.05
    rep["O1"] = dict(za=round(za, 3), zb=round(zb, 3), visual_flat=round(top + 0.02, 3),
                     visual_over_collision_low_end=round(top + 0.02 - (min(za, zb) + 0.05), 3))
    if abs(za - zb) > 0.03:
        low = a if za < zb else b
        issue("o1_visual", low, abs(za - zb), f"O1: gravel drawn flat at {top + 0.02:.2f} over a deck sloping {za:.2f}..{zb:.2f}")
    # the overpass's clearance over the highway deck
    _, s_mid, _ = bmd.HW.query((a + b) / 2)
    pc, _, _ = bmd.HW.at(s_mid[0])
    rep["O1"]["clearance_m"] = round(float(min(za, zb) - 0.85 - T.z(*pc)), 2)
    return rep


def audit_deck_terrain():
    """Terrain under each deck against the deck's underside (a bank poking through the slab) and the approaches."""
    out = {}
    for cid, ext, thick, half in (("C2", 1.5, 0.9, 6.5), ("C1", 1.0, 0.4, 2.1), ("O1", 1.0, 0.85, 2.5)):
        if hasattr(bmd, "DECKS"):
            a, b, d, nn, L_, c = bmd.deck_geom(cid)
            za, zb = c["top"]
        else:
            a, b, d, nn, L_ = deck_line(cid, ext)
        if hasattr(bmd, "DECKS"):
            pass
        elif cid == "O1":
            za, zb = float(T.z(*a)), float(T.z(*b))
        else:
            za = zb = bmd.deck_top(cid)
        worst_ = (0.0, None)
        for t in np.linspace(0, 1, 120):
            for o in np.linspace(-half, half, 7):
                q = a + (b - a) * t + nn * o
                top = za + (zb - za) * t
                pen = float(T.z(*q)) - top
                if pen > worst_[0]:
                    worst_ = (pen, q)
        out[cid] = round(worst_[0], 3)
        if worst_[0] > 0.01:
            issue("deck_buried", worst_[1], worst_[0], f"{cid}: ground {worst_[0] * 100:.0f} cm above the deck top")
    return out


# ------------------------------------------------------------------ river
def audit_river():
    s_weir = T.T["water"]["weir_s"]
    P, s = resample(bmd.extend(L["river"]["line"], 120.0), 3.0)
    n, _ = normals2d(P)
    inside = bmd.in_grid(P[:, 0], P[:, 1], 1.0)
    out = dict(edge_below_water=0, edge_samples=0, bed_above_water=0)
    for side in (-1, 1):
        q = P + n * side * 21.5
        level = np.where(s <= s_weir, bmd.WATER_UP, bmd.WATER_DN)
        tz = T.z(q[:, 0], q[:, 1])
        ok = inside & (q[:, 1] > -2.0)
        dz = tz - level
        bad = ok & (dz < 0.02)
        out["edge_samples"] += int(ok.sum())
        out["edge_below_water"] += int(bad.sum())
        for x, y, v, c in clusters(q[:, 0], q[:, 1], -dz, bad, 20.0):
            issue("water_edge", (x, y), -v, f"river {'east' if side > 0 else 'west'} edge: ground {v * 100:.0f} cm below the water's edge (a lip in the air)")
    # bed above water inside the channel (islands), every 3 m across
    for o in np.linspace(-19.0, 19.0, 9):
        q = P + n * o
        level = np.where(s <= s_weir, bmd.WATER_UP, bmd.WATER_DN)
        tz = T.z(q[:, 0], q[:, 1])
        ok = inside & (q[:, 1] > 15.0)
        bad = ok & (tz > level - 0.05)
        out["bed_above_water"] += int(bad.sum())
        for x, y, v, c in clusters(q[:, 0], q[:, 1], tz - level, bad, 20.0):
            issue("river_bed", (x, y), v, f"river bed {v * 100:.0f} cm above the water")
    return out


# ------------------------------------------------------------------ static kit against the terrain
def load_meshes():
    path = os.path.join(WORK, "static_meshes.npz")
    z = np.load(path, allow_pickle=False)
    names = list(z["__names__"])
    return {nm: (z[nm + "|v"], z[nm + "|n"], z[nm + "|f"]) for nm in names}


# Ground-level surfaces of the static kit (yards, roads, paths, pads, decals): the terrain must not show through them.
GROUND_MATS = ("Asphalt", "AsphaltDark", "Gravel", "Dirt", "Paving", "Kerb", "Marking", "PYard", "PAsphalt", "PGravel",
               "PMud", "PSlab", "PDecal", "PPuddle", "PConcrete", "PConcreteDark", "Concrete", "ConcreteDark", "Wood",
               "FYard", "FDirt", "FGravel", "FConcrete", "SYard", "SAsphalt", "SConcrete")


def mesh_material(nm):
    return nm.split("_", 3)[-1] if nm.startswith("X_") else nm.rsplit("_", 1)[-1]


def audit_kit(meshes):
    """Upward faces of the static kit at ground level with terrain above them: the terrain poking through a yard, a
    pad, a path, a deck end or a floor (holes skipped: another floor is there; water skipped: its edges sit under
    the banks on purpose)."""
    out = {}
    for nm, (V, N, F) in meshes.items():
        mat = mesh_material(nm)
        if "Water" in mat or mat in ("PAlgae", "FPond"):
            continue
        tri = V[F]                                   # (m, 3, 3)
        nrm = np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])
        area = np.linalg.norm(nrm, axis=1)
        up = ((nrm[:, 2] / np.maximum(area, 1e-12)) > 0.9) & (area > 1e-4)
        if not up.any():
            continue
        t = tri[up]
        pts = np.concatenate([t.mean(1), (t[:, 0] + t[:, 1]) / 2, (t[:, 1] + t[:, 2]) / 2, (t[:, 0] + t[:, 2]) / 2])
        tz = zh(pts[:, 0], pts[:, 1])
        dz = tz - pts[:, 2]
        ok = np.isfinite(dz)
        # terrain just above a surface (it shows through it); a surface much lower is buried on purpose (a footing)
        bad = ok & (dz > 0.008) & (dz < 0.45)
        if bad.any():
            out[nm] = int(bad.sum())
            for x, y, v, c in clusters(pts[:, 0], pts[:, 1], dz, bad, 10.0):
                issue("kit_poke", (x, y), v, f"{mat}: terrain {v * 100:.1f} cm above a ground-level surface ({c} samples)",
                      sev="fix" if v > 0.02 else "minor")
    return out


def audit_volumes(vols):
    """Solid volumes standing on the ground whose foot floats over it (a gap under a wall, post or vehicle) with
    nothing else (a slab, a deck, a floor) under that corner."""
    floats = []
    for k, v in enumerate(vols.vols):
        if v.get("kind", "solid") != "solid":
            continue
        V = np.asarray(v["vertices"], float)
        lo = V[:, 2].min()
        foot = V[np.abs(V[:, 2] - lo) < 0.02][:, :2]
        if len(foot) < 3:
            continue
        tz = zh(foot[:, 0], foot[:, 1])
        if not np.isfinite(tz).all():
            continue
        gap = lo - tz
        worst_ = int(np.argmax(gap))
        if not (0.06 < gap[worst_] < 1.2):
            continue
        x, y = foot[worst_]
        if vols.support(x - 0.0, y, lo, below=0.08, above=0.08) is not None:
            continue
        floats.append((v.get("name", "?"), (x, y), gap[worst_]))
    for name, c, gap in floats:
        issue("vol_float", c, gap, f"{name}: foot {gap * 100:.0f} cm above the ground at a corner, nothing under it",
              sev="check")
    return len(floats)


def audit_props(vols):
    """Catalog props (placements.ron instances) against what is under them: the ground or a volume's top."""
    text = open(os.path.join(GAME, "placements.ron"), encoding="utf-8").read()
    rx = re.compile(r'\(id: "([^"]+)", prop_id: "([^"]+)", position: \(([-\d.]+), ([-\d.]+), ([-\d.]+)\), '
                    r'yaw_deg: [-\d.]+, (tilt_deg: Some)?')
    off, buried = 0, 0
    for m in rx.finditer(text):
        if m.group(6):
            continue                                   # tilted on purpose (a toppled panel, a leaning sheet)
        x, y, z = float(m.group(3)), float(m.group(4)), float(m.group(5))
        tz = float(zh(x, y))
        if not np.isfinite(tz):
            continue
        if abs(z - tz) <= 0.06:
            continue
        if vols.support(x, y, z, below=0.12, above=0.06) is not None:
            continue
        if 0.06 < z - tz < 1.0:
            off += 1
            issue("prop_float", (x, y), z - tz, f"{m.group(2)} ({m.group(1)}) {(z - tz) * 100:.0f} cm above the ground",
                  sev="check")
        elif -0.6 < z - tz < -0.06:
            buried += 1
            issue("prop_buried", (x, y), tz - z, f"{m.group(2)} ({m.group(1)}) {(tz - z) * 100:.0f} cm under the ground",
                  sev="check")
    return dict(floating=off, buried=buried)


def audit_routes(vols):
    """Every road and path's centre line at chest height against solid volumes and player clips: a route that a
    hedge, a fence, a wall or a vehicle blocks."""
    out = {}
    for r in bmd.all_roads():
        P, s = resample(r["line"], 1.0)
        if len(P) < 2:
            continue
        keep = road_keep(r, P)
        hits = []
        for (x, y), ok in zip(P, keep):
            if not ok:
                continue
            z = float(GROUND(x, y)) + 1.1
            for k in vols.near(x, y):
                v = vols.vols[k]
                if v.get("kind") not in ("solid", "player_clip"):
                    continue
                lo, hi = v["aabb"]["min"], v["aabb"]["max"]
                if not (lo[0] <= x <= hi[0] and lo[1] <= y <= hi[1] and lo[2] <= z <= hi[2]):
                    continue
                if vols.contains(k, np.array([x, y, z])):
                    hits.append((x, y, v.get("name", "?")))
                    break
        out[r["id"]] = len(hits)
        seen = []
        for x, y, name in hits:
            if any(math.hypot(x - a, y - b) < 6 for a, b in seen):
                continue
            seen.append((x, y))
            if name.startswith(PLANNED_BLOCKERS):
                issue("route_planned", (x, y), 0, f"{r['id']} meets {name} (planned: a set piece or a POI's own wall)",
                      sev="check")
            else:
                issue("route_blocked", (x, y), 0, f"{r['id']} blocked by {name}")
    return out


# What stands on a route on purpose: U1's centre pillars, the stalled vehicles of the layout, a path's destination
# (the forester's hut, the market garden's shed), a POI's fence or building a path runs up to, a pylon's leg
# (left as found: POI work is paused, DIRECTION_LOG 38).
PLANNED_BLOCKERS = ("COL_u1_pillar_", "COL_field_vehicle_", "COL_hut_bldg_", "COL_fill_mg_shed_", "COL_substation_fence",
                    "COL_pylon_", "COL_gh_", "COL_sluice_bldg_")


def audit_v3_ground():
    """Showhome v3's ground-level surfaces (its gardens, paths, the estate's green) against the terrain round its
    slot: terrain showing through them, or a surface hanging over a lower terrain at its edge."""
    v3 = os.path.join(bmd.ROOT, "game", "assets", "maps", "showhome_v3")
    vols = []
    for f in ("collision.json", os.path.join("extension", "collision.json")):
        p = os.path.join(v3, f)
        if os.path.exists(p):
            vols += json.load(open(p, encoding="utf-8"))["volumes"]
    poke, hang = 0, 0
    for v in vols:
        lo, hi = v["aabb"]["min"], v["aabb"]["max"]
        if not (-0.12 < hi[2] < 0.2) or v.get("phys") in ("glass", "foliage_thin", "foliage_dense"):
            continue
        xs = np.linspace(lo[0], hi[0], 6)
        ys = np.linspace(lo[1], hi[1], 6)
        X, Y = np.meshgrid(xs, ys)
        tz = zh(X.ravel(), Y.ravel())
        ok = np.isfinite(tz)
        if not ok.any():
            continue
        # the terrain is drawn 3 cm under its collision inside the flat zone (UNDER_KIT_DROP)
        flat = bmd.FLAT
        inside = (X.ravel() > flat[0]) & (X.ravel() < flat[2]) & (Y.ravel() > flat[1]) & (Y.ravel() < flat[3])
        drawn = tz - np.where(inside, 0.03, 0.0)
        up = drawn - hi[2]
        k = int(np.nanargmax(np.where(ok, up, -9)))
        if up[k] > 0.005:
            poke += 1
            issue("v3_poke", (X.ravel()[k], Y.ravel()[k]), up[k],
                  f"{v['name']}: terrain {up[k] * 100:.1f} cm above Showhome v3's ground surface", sev="fix" if up[k] > 0.02 else "minor")
        down = hi[2] - drawn
        k = int(np.nanargmax(np.where(ok, down, -9)))
        if down[k] > 0.25 and lo[2] > tz[k] - 0.05:
            hang += 1
            issue("v3_hang", (X.ravel()[k], Y.ravel()[k]), down[k],
                  f"{v['name']}: Showhome v3's ground {down[k] * 100:.0f} cm over the terrain at its edge", sev="check")
    return dict(poke=poke, hang=hang)


def audit_hedges(vols):
    """Hedgerow collision (solid foliage) in the river channel or on a carriageway."""
    n = 0
    for v in vols.vols:
        if not v.get("name", "").startswith("COL_hedge_"):
            continue
        c = (np.asarray(v["aabb"]["min"][:2]) + np.asarray(v["aabb"]["max"][:2])) / 2
        dr, _, _ = bmd.RIVER.query(c)
        if dr[0] < 26.0:
            n += 1
            issue("hedge_in_river", c, dr[0], f"{v['name']}: a hedgerow box {dr[0]:.1f} m from the river centre")
    return n


# ------------------------------------------------------------------ terrain
def audit_slopes():
    H = T.H
    gy, gx = np.gradient(np.nan_to_num(H, nan=0.0), T.cell)
    slope = np.degrees(np.arctan(np.hypot(gx, gy)))
    ys, xs = np.mgrid[0:T.ny, 0:T.nx]
    X = T.x0 + xs * T.cell
    Y = T.y0 + ys * T.cell
    play = (X >= 0) & (X <= 1300) & (Y >= 0) & (Y <= 1100) & ~T.hole
    steep = play & (slope > MAX_SLOPE)
    out = dict(steep_samples=int(steep.sum()))
    # on the routes: within each road's carriageway
    for r in bmd.all_roads():
        P, s = resample(r["line"], 1.0)
        keep = road_keep(r, P)
        for cid in getattr(bmd, "DECKS", {}):
            keep &= ~bmd.on_deck(cid, P[:, 0], P[:, 1], 0.5)[0]          # (on a deck the deck is the ground)
        if keep.sum() < 2:
            continue
        i = np.clip(np.round((P[:, 0] - T.x0) / T.cell).astype(int), 0, T.nx - 1)
        j = np.clip(np.round((P[:, 1] - T.y0) / T.cell).astype(int), 0, T.ny - 1)
        sl = np.where(keep, slope[j, i], 0)
        k = int(np.argmax(sl))
        if sl[k] > 25.0:
            issue("route_slope", P[k], sl[k], f"{r['id']}: ground {sl[k]:.0f} deg on the route")
    for x, y, v, c in clusters(X[steep], Y[steep], slope[steep], np.ones(steep.sum(), bool), 25.0):
        issue("steep", (x, y), v, f"terrain {v:.0f} deg ({c} samples)", sev="check")
    return out


# ------------------------------------------------------------------ vegetation
def audit_vegetation():
    veg = json.load(open(os.path.join(GAME, "vegetation.json"), encoding="utf-8"))
    inst = np.asarray(veg["instances"], float)
    variants = veg["variants"]
    sp = {v["id"]: v for v in bmd.SPECIES["variants"]}
    xy = inst[:, 1:3]
    trunk = np.array([max(sp[variants[int(v)]]["collision"]["trunk_r"], 0.15) * s for v, s in zip(inst[:, 0], inst[:, 5])])
    out = {}
    # roads: inside the carriageway
    hits = 0
    for r in bmd.all_roads():
        P, _ = resample(r["line"], 1.0)
        keep = road_keep(r, P) | (r["kind"] in ("cover", "field"))
        P = P[keep] if np.ndim(keep) else P
        if len(P) < 2:
            continue
        d, _ = cKDTree(P).query(xy, distance_upper_bound=r["width"] / 2 + 3.0)
        on = np.isfinite(d) & (d < r["width"] / 2 + trunk * 0.5)
        for k in np.flatnonzero(on):
            hits += 1
            issue("tree_on_road", xy[k], d[k], f"{variants[int(inst[k, 0])]} on {r['id']} ({d[k]:.1f} m from its centre)")
    out["on_roads"] = hits
    # river: water and banks
    dr, _, _ = bmd.RIVER.query(xy)
    wet = (dr < 25.0) & (inst[:, 2] > 0)
    out["on_river"] = int(wet.sum())
    for k in np.flatnonzero(wet):
        issue("tree_in_river", xy[k], dr[k], f"{variants[int(inst[k, 0])]} {dr[k]:.1f} m from the river centre")
    # decks
    for cid, ext, half in (("C2", 1.5, 7.0), ("C1", 1.0, 2.5), ("O1", 1.0, 3.0), ("C3", 0.5, 3.0)):
        a, b, d, nn, L_ = deck_line(cid, ext)
        rel = xy - (a + b) / 2
        along = np.abs(rel @ d)
        across = np.abs(rel @ nn)
        on = (along < L_ / 2 + 1.0) & (across < half + 1.0)
        for k in np.flatnonzero(on):
            issue("tree_on_deck", xy[k], 0, f"{variants[int(inst[k, 0])]} on {cid}")
    # inside solid volumes (buildings, walls): the trunk's root inside a volume's footprint and height
    doc = json.load(open(os.path.join(GAME, "collision.json"), encoding="utf-8"))
    tree = cKDTree(xy)
    inside = 0
    for v in doc["volumes"]:
        if v.get("name", "").startswith("COL_hedge_"):
            continue                                   # a hedgerow's own shrubs and trees stand in it
        if v.get("kind", "solid") != "solid" or v.get("phys") in ("foliage_dense", "foliage_thin"):
            continue
        lo, hi = np.asarray(v["aabb"]["min"]), np.asarray(v["aabb"]["max"])
        if (hi[0] - lo[0]) < 0.8 or (hi[1] - lo[1]) < 0.8 or hi[2] - lo[2] < 1.5:
            continue
        c = (lo[:2] + hi[:2]) / 2
        rad = float(np.linalg.norm(hi[:2] - lo[:2]) / 2)
        for k in tree.query_ball_point(c, rad):
            p = np.array([*xy[k], inst[k, 3] + 1.0])
            planes = np.asarray(v["planes"], float)
            if np.all(planes[:, :3] @ p <= planes[:, 3] + 1e-3):
                inside += 1
                issue("tree_in_volume", xy[k], 0, f"{variants[int(inst[k, 0])]} inside {v.get('name', '?')}")
    out["in_volumes"] = inside
    return out


# ------------------------------------------------------------------ the edge
def audit_edge():
    text = open(os.path.join(GAME, "placements.ron"), encoding="utf-8").read()
    rx = re.compile(r'\(id: "(bounds_[^"]+)", min: \(([-\d.]+), ([-\d.]+), ([-\d.]+)\), max: \(([-\d.]+), ([-\d.]+), ([-\d.]+)\)')
    clips = [(m.group(1), [float(m.group(k)) for k in range(2, 5)], [float(m.group(k)) for k in range(5, 8)])
             for m in rx.finditer(text)]
    # walk the playable rect's border just outside it: every point must be inside some clip, top above the ground + 6
    gaps = 0
    pts = []
    for x in np.arange(-3.0, 1303.0, 2.0):
        pts += [(x, -6.8), (x, 1103.8)]
    for y in np.arange(-6.0, 1103.0, 2.0):
        pts += [(-3.8, y), (1303.8, y)]
    for x, y in pts:
        z = float(T.z(x, y))
        ok = any(lo[0] <= x <= hi[0] and lo[1] <= y <= hi[1] and lo[2] < z and hi[2] > z + 12.0 for _, lo, hi in clips)
        if not ok:
            gaps += 1
            issue("edge_gap", (x, y), 0, "no bounds clip here")
    return dict(clips=len(clips), border_points=len(pts), gaps=gaps)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", default=os.path.join(bmd.HERE, "..", "data", "audit_report.json"))
    args = ap.parse_args()
    report = {}
    report["roads"] = audit_roads()
    report["road_overlaps"] = audit_road_overlaps()
    report["crossings"] = audit_crossings()
    report["deck_terrain"] = audit_deck_terrain()
    report["river"] = audit_river()
    meshes = load_meshes()
    vols = Volumes()
    report["kit"] = audit_kit(meshes)
    report["volumes_floating"] = audit_volumes(vols)
    report["props"] = audit_props(vols)
    report["routes_blocked"] = audit_routes(vols)
    report["hedges_in_river"] = audit_hedges(vols)
    report["v3_ground"] = audit_v3_ground()
    report["highway"] = audit_highway()
    report["slopes"] = audit_slopes()
    report["vegetation"] = audit_vegetation()
    report["edge"] = audit_edge()
    report["issues"] = ISSUES
    by = {}
    for i in ISSUES:
        by[i["kind"]] = by.get(i["kind"], 0) + 1
    report["counts"] = by
    with open(args.json, "w", encoding="utf-8", newline="\n") as f:
        json.dump(report, f, indent=1)
        f.write("\n")
    print(json.dumps({k: v for k, v in report.items() if k != "issues"}, indent=1))
    for i in sorted(ISSUES, key=lambda i: (i["kind"], -abs(i["value"]))):
        print(f"{i['sev']:5s} {i['kind']:15s} ({i['x']:7.1f}, {i['y']:7.1f}) {i['note']}")


if __name__ == "__main__":
    main()
