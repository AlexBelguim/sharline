"""SHARD/LINE prop audit: automated checks and contact sheets for prop-library props.

Two entry points in one file.

1. Blender (checks, plus renders unless --skip-render):

     blender -b --factory-startup -P tools/prop_audit.py -- --catalog game/assets/props/catalog.json \
         --root game/assets --out <dir> [--only id,id] [--category vehicles] [--skip-render] [--res 384] \
         [--tag before]

   Writes <out>/data/<id>.json (every measurement) and <out>/renders/<id>/<tag>_<view>.png. EEVEE, neutral grey
   world and floor, Standard view transform. Views: front (-Y), side (+X, the prop's left), back (+Y), a front
   three-quarter from the prop's right (-X), and a close-up of the worst joint the checks found (or a hinge or a
   top corner).

2. Plain Python 3 with Pillow (sheets, overview, the table for the report):

     python tools/prop_audit.py sheets --out <dir> [--tag before] [--data-tag after] [--verdicts verdicts.json]
         [--dest art/props_audit]
     python tools/prop_audit.py compare --out <dir> --ids a,b [--before before --after after] [--dest ...]

   Builds a labelled JPEG contact sheet per prop (sheets/ for the "before" tag, sheets_<tag>/ otherwise; a prop
   without renders for the tag falls back to its "before" renders), OVERVIEW.jpg / OVERVIEW_<tag>.jpg of every
   prop with the verdict colour, audit_table_<tag>.md with the automatic flags, and before_after/<id>.jpg.

Checks (all in prop-local metres, Blender Z-up, ground at Z = 0, front = -Y):
- visibility: rays from 37 outside directions (ground hides what is below Z = 0); a ray whose first hit is a back
  face is a see-through hole, an open shell or a flipped normal;
- z-fighting: a visible point that lies inside another coplanar, same-facing triangle (within 0.5 mm);
- contact graph: loose parts (welded connectivity per object) that touch neither the ground nor a part that does
  are floating; parts 3-25 mm from their nearest neighbour without touching it are open seams;
- closed parts with a negative volume are inside out; parts no ray ever sees are hidden geometry;
- interpenetration: parts whose vertices sit deep inside another closed part, and parts that pierce one;
- UVs and textures: missing UVs or images, degenerate UVs, stretch (anisotropy > 3), texel density (px/m);
- triangles against the budget table, size against the real-world table;
- collision: missing volumes, the collision AABB against the visual one, visible surface farther than 5 cm from
  any collision, collision corners farther than 15 cm from any visual surface;
- openable parts (OPEN_*): the pivot sits on the hinge edge, the closed pose is flush (seated, no overlap), the
  ajar and open poses move outward without passing through the body, and the exported pose is the ajar value
  inside the loot rule (doors 10-15 deg, lids 5-10 deg, drawers 3-5 cm, bag flaps 15-45 deg);
- loot slots: inside the container, not inside a solid, enclosed on most sides, with a floor below;
- lootable containers that are not slightly open, and the front / scale contract.
"""
import json
import math
import os
import random
import sys
import time
from pathlib import Path

IN_BLENDER = "bpy" in sys.modules or os.path.basename(sys.executable).lower().startswith("blender")

# ------------------------------------------------------------------------------------------------ tables
# Triangle budgets (target max, hard max, under-detail floor). Containers follow 03_LOOT_CONTAINERS.md
# (small < 1.5k, large < 5k); vehicles follow the art lead's brief (a car about 8-15k).
BUDGETS = {
    "containers_small": (1500, 2500, 150),
    "containers": (5000, 7000, 300),
    "clutter": (1500, 3000, 60),
    "furniture": (5000, 8000, 250),
    "fences": (2500, 4000, 60),          # per 2 m of run
    "garden": (8000, 15000, 100),
    "buildings": (30000, 50000, 1500),
    "utilities": (6000, 10000, 150),
    "worksite": (6000, 12000, 60),
    "vehicles": (15000, 25000, 6000),
    "lighting": (2500, 4000, 60),
}
BUDGET_OVERRIDES = {
    "tower_crane": (25000, 40000, 2000),
    "moving_truck": (25000, 35000, 8000),
    "hedge_boundary_46m": (12000, 20000, 500),
    "playground_set": (10000, 15000, 1500),
    "organic_planter_bench": (12000, 20000, 1500),
    "site_office_stairs": (8000, 12000, 500),
    "kerb_pod": (15000, 25000, 5000),
    "rock_low": (1500, 3000, 60),
    "rock_tall": (1500, 3000, 60),
    "pebble_cluster": (1500, 3000, 60),
}
# Plausible real-world sizes: id -> {axis: (min, max)} in metres (x = width, y = depth/length, z = height).
REAL_SIZES = {
    "city_car": {"y": (2.6, 4.8), "x": (1.5, 2.0), "z": (1.35, 1.75)},
    # the mover must stay ~10.5 m long for cover (user, 2026-10-11); x includes the wing mirrors
    "moving_truck": {"y": (9.5, 10.6), "x": (2.2, 3.2), "z": (2.8, 3.8)},
    "kerb_pod": {"z": (1.6, 2.8)},
    # the 2026-10-11 TRELLIS vehicle set; x includes wing mirrors (and an open door for the *_open variants)
    "suv_car": {"y": (4.3, 4.9), "x": (1.8, 2.4), "z": (1.55, 1.9)},
    "sedan_car": {"y": (4.3, 4.9), "x": (1.7, 2.2), "z": (1.35, 1.6)},
    "sedan_car_open": {"y": (4.3, 4.9), "z": (1.35, 1.6)},
    "pickup_truck": {"y": (4.9, 5.6), "x": (1.85, 2.4), "z": (1.75, 2.1)},
    "panel_van": {"y": (5.0, 5.8), "x": (1.9, 2.5), "z": (2.3, 2.7)},
    "semi_tractor": {"y": (6.0, 7.2), "x": (2.4, 3.2), "z": (3.4, 4.0)},
    "semi_trailer": {"y": (12.5, 13.8), "x": (2.4, 2.8), "z": (3.8, 4.2)},
    "hot_tub": {"z": (0.85, 1.05), "x": (1.9, 2.6), "y": (1.9, 2.6)},
    "sofa": {"z": (0.75, 0.95), "x": (1.6, 2.6)},
    "armchair": {"z": (0.75, 1.05)},
    "armchair_boxed": {"z": (0.75, 1.05)},
    "bed": {"z": (0.45, 1.2)},
    "dining_table": {"z": (0.72, 1.15)},        # a vase of dead stems on it
    # furniture sets (2026-10-11): units keep a 0.90 m worktop; a few things are left standing on top
    "kitchen_base": {"z": (0.85, 1.0)},
    "kitchen_drawer": {"z": (0.85, 0.95)},
    "kitchen_island": {"z": (0.85, 1.0)},
    "wardrobe": {"z": (1.8, 2.3)},
    "dresser": {"z": (0.75, 1.6)},              # a standing mirror on it
    "chest_of_drawers": {"z": (0.75, 1.3)},
    "nightstand": {"z": (0.45, 0.7)},
    "bookcase": {"z": (1.5, 2.2)},
    "workbench": {"z": (0.8, 2.1)},          # a pegboard back stands up to ~2 m (2026-10-11 rebuild)
    "garden_bench": {"z": (0.7, 1.0)},
    "traffic_cone": {"z": (0.45, 0.8)},
    "concrete_barrier": {"z": (0.8, 1.1)},
    "water_barrier": {"z": (0.8, 1.1)},
    "portable_toilet": {"z": (2.2, 2.6)},
    "utility_pole": {"z": (5.0, 12.0)},
    "ammo_box": {"z": (0.15, 0.5)},
    "toolbox": {"z": (0.15, 0.4)},
    "backpack": {"z": (0.35, 0.65)},
    "duffel_bag": {"z": (0.25, 0.45)},
    "picket_panel": {"z": (0.9, 1.3)},
    "privacy_panel": {"z": (1.6, 2.4)},
    "shed": {"z": (2.0, 3.0)},
    "rain_tank": {"z": (1.0, 3.0)},
    "heat_pump": {"z": (0.6, 1.4)},
}
# Props that legitimately hang above the ground or carry no collision. Rugs lie flat (walk over them). Props whose
# root says mount = ceiling hang below their pivot (top at Z = 0) instead of standing on it.
HANGING = {"wire_span_20m", "zipline_cable"}
NO_COLLISION_OK = {"wire_span_20m", "zipline_cable", "rug", "rug_oak", "rug_slate"}
# Natural forms may sink a little into the ground.
NATURAL = {"rock_low", "rock_tall", "dirt_mound", "sand_mound", "pebble_cluster"}
AJAR_RULE = {"OPEN_DOOR": (10.0, 15.0, "deg"), "OPEN_LID": (5.0, 10.0, "deg"), "OPEN_DRAWER": (0.03, 0.05, "m"),
             "BAG_FLAP": (15.0, 45.0, "deg")}
TOUCH = 0.005      # parts closer than this touch (a 5 mm slit is invisible at play distance)
SEAM_MAX = 0.025   # a visible slit between parts that should meet
ZFIGHT = 0.0005


def budget_for(entry):
    pid, cat = entry["id"], entry["category"]
    if pid in BUDGET_OVERRIDES:
        return BUDGET_OVERRIDES[pid]
    if cat == "containers":
        size = entry.get("size_m", [1, 1, 1])
        small = max(size) < 0.7
        return BUDGETS["containers_small" if small else "containers"]
    if cat == "fences":
        length = max(entry.get("size_m", [2, 2, 2])[:2])
        scale = max(1.0, length / 2.0)
        t, h, f = BUDGETS["fences"]
        return (int(t * scale), int(h * scale), f)
    return BUDGETS.get(cat, (8000, 15000, 100))


# ============================================================================================== Blender side
if IN_BLENDER:
    import bpy
    import bmesh
    import numpy as np
    from mathutils import Matrix, Quaternion, Vector
    from mathutils.bvhtree import BVHTree

    def log(*a):
        print("[AUDIT]", *a, flush=True)

    def reset():
        bpy.ops.wm.read_factory_settings(use_empty=True)

    def import_glb(path):
        bpy.ops.import_scene.gltf(filepath=str(path), merge_vertices=False)
        bpy.context.view_layer.update()

    # ------------------------------------------------------------------------------------ geometry soup
    class Soup:
        """World-space triangles of the given mesh objects, with welded per-object connectivity."""

        def __init__(self, objs):
            self.objs = objs
            verts, tris, tri_obj, tri_mat, tri_uv, tri_has_uv = [], [], [], [], [], []
            self.mats = []
            mat_index = {}
            base = 0
            weld_keys = []
            for oi, ob in enumerate(objs):
                me = ob.data
                me.calc_loop_triangles()
                mw = ob.matrix_world
                co = np.empty(len(me.vertices) * 3, dtype=np.float64)
                me.vertices.foreach_get("co", co)
                co = co.reshape(-1, 3)
                m = np.array(mw, dtype=np.float64)
                wco = co @ m[:3, :3].T + m[:3, 3]
                verts.append(wco)
                lt = np.empty(len(me.loop_triangles) * 3, dtype=np.int64)
                me.loop_triangles.foreach_get("vertices", lt)
                lt = lt.reshape(-1, 3)
                ll = np.empty(len(me.loop_triangles) * 3, dtype=np.int64)
                me.loop_triangles.foreach_get("loops", ll)
                ll = ll.reshape(-1, 3)
                mi = np.empty(len(me.loop_triangles), dtype=np.int64)
                me.loop_triangles.foreach_get("material_index", mi)
                uvl = me.uv_layers.active
                if uvl is not None and len(me.loops):
                    uv = np.empty(len(me.loops) * 2, dtype=np.float64)
                    uvl.data.foreach_get("uv", uv)
                    uv = uv.reshape(-1, 2)
                    tri_uv.append(uv[ll])
                    tri_has_uv.append(np.ones(len(lt), dtype=bool))
                else:
                    tri_uv.append(np.zeros((len(lt), 3, 2)))
                    tri_has_uv.append(np.zeros(len(lt), dtype=bool))
                gm = []
                for slot_i in range(max(1, len(me.materials))):
                    mat = me.materials[slot_i] if slot_i < len(me.materials) else None
                    key = mat.name if mat else "<none>"
                    if key not in mat_index:
                        mat_index[key] = len(self.mats)
                        self.mats.append(mat)
                    gm.append(mat_index[key])
                gm = np.array(gm)
                tri_mat.append(gm[np.clip(mi, 0, len(gm) - 1)])
                tris.append(lt + base)
                tri_obj.append(np.full(len(lt), oi))
                q = np.round(wco / 1e-4).astype(np.int64)
                weld_keys.append(np.concatenate([np.full((len(q), 1), oi), q], axis=1))
                base += len(wco)
            if not objs or base == 0:
                self.V = np.zeros((0, 3))
                self.T = np.zeros((0, 3), dtype=np.int64)
                self.empty = True
                return
            self.empty = False
            self.V = np.concatenate(verts)
            self.T = np.concatenate(tris)
            self.tri_obj = np.concatenate(tri_obj)
            self.tri_mat = np.concatenate(tri_mat)
            self.tri_uv = np.concatenate(tri_uv)
            self.tri_has_uv = np.concatenate(tri_has_uv)
            keys = np.concatenate(weld_keys)
            _, self.weld = np.unique(keys, axis=0, return_inverse=True)
            self.weld = self.weld.reshape(-1)
            self.WT = self.weld[self.T]
            a = self.V[self.T[:, 1]] - self.V[self.T[:, 0]]
            b = self.V[self.T[:, 2]] - self.V[self.T[:, 0]]
            cr = np.cross(a, b)
            self.area = np.linalg.norm(cr, axis=1) / 2
            with np.errstate(invalid="ignore", divide="ignore"):
                self.normal = cr / np.maximum(np.linalg.norm(cr, axis=1)[:, None], 1e-20)
            self._components()
            self.bvh = BVHTree.FromPolygons([tuple(v) for v in self.V], [tuple(t) for t in self.T], all_triangles=True,
                                            epsilon=0.0)

        def _components(self):
            n = int(self.weld.max()) + 1
            parent = list(range(n))

            def find(x):
                while parent[x] != x:
                    parent[x] = parent[parent[x]]
                    x = parent[x]
                return x
            for a, b, c in self.WT.tolist():
                ra, rb, rc = find(a), find(b), find(c)
                if ra != rb:
                    parent[rb] = ra
                rc = find(c)
                ra = find(a)
                if ra != rc:
                    parent[rc] = ra
            roots = np.array([find(int(w)) for w in self.WT[:, 0]])
            uniq, comp = np.unique(roots, return_inverse=True)
            self.tri_comp = comp.reshape(-1)
            self.ncomp = len(uniq)
            self.comps = []
            for ci in range(self.ncomp):
                idx = np.nonzero(self.tri_comp == ci)[0]
                tri = self.T[idx]
                wt = self.WT[idx]
                vids = np.unique(tri.reshape(-1))
                pts = self.V[vids]
                # Closed: every welded edge is shared by exactly two triangles, once per direction.
                e = np.concatenate([wt[:, [0, 1]], wt[:, [1, 2]], wt[:, [2, 0]]])
                und = np.sort(e, axis=1)
                _, cnt = np.unique(und, axis=0, return_counts=True)
                closed = bool(len(cnt)) and bool(np.all(cnt == 2))
                consistent = False
                if closed:
                    _, dcnt = np.unique(e, axis=0, return_counts=True)
                    consistent = bool(np.all(dcnt == 1))
                v0, v1, v2 = self.V[tri[:, 0]], self.V[tri[:, 1]], self.V[tri[:, 2]]
                vol = float(np.einsum("ij,ij->i", v0, np.cross(v1, v2)).sum() / 6.0)
                boundary = int(np.sum(cnt == 1))
                self.comps.append(dict(
                    index=ci, obj=self.objs[int(self.tri_obj[idx[0]])].name, tris=idx, verts=vids,
                    lo=pts.min(axis=0), hi=pts.max(axis=0), closed=closed, consistent=consistent, volume=vol,
                    area=float(self.area[idx].sum()), boundary_edges=boundary))

        def comp_bvh(self, ci):
            c = self.comps[ci]
            if "bvh" not in c:
                tri = self.T[c["tris"]]
                c["bvh"] = BVHTree.FromPolygons([tuple(v) for v in self.V], [tuple(t) for t in tri],
                                                all_triangles=True)
            return c["bvh"]

    def point_in_tri(p, a, b, c, n, margin):
        """p (already on the plane) is inside triangle abc by at least `margin` from every edge."""
        for u, v in ((a, b), (b, c), (c, a)):
            e = v - u
            inward = np.cross(n, e)
            ln = np.linalg.norm(inward)
            if ln < 1e-12:
                return False
            if np.dot(p - u, inward / ln) < margin:
                return False
        return True

    def directions():
        out = []
        for el in (4, 28, 55):
            for az in range(0, 360, 30):
                a, e = math.radians(az + (15 if el == 28 else 0)), math.radians(el)
                out.append(Vector((math.cos(a) * math.cos(e), math.sin(a) * math.cos(e), math.sin(e))))
        out.append(Vector((0.001, 0.0, 1.0)).normalized())
        return out

    # ------------------------------------------------------------------------------------ checks
    def visibility(S, cols, grid=56):
        """Outside rays: back faces, z-fighting, collision coverage, hidden parts."""
        lo, hi = S.V.min(axis=0), S.V.max(axis=0)
        centre = Vector(((lo + hi) / 2).tolist())
        radius = float(np.linalg.norm(hi - lo) / 2) + 1e-3
        hits_front, hits_back = 0, 0
        back_by_comp, back_pts = {}, []
        seen = np.zeros(S.ncomp, dtype=bool)
        zf_pts, zf_count, zf_tested, zf_pairs = [], 0, 0, {}
        front_pts = []
        rng = random.Random(7)
        for d in directions():
            u = d.orthogonal().normalized()
            w = d.cross(u).normalized()
            ray = -d
            for i in range(grid):
                for j in range(grid):
                    a = (i + 0.5) / grid * 2 - 1
                    b = (j + 0.5) / grid * 2 - 1
                    if a * a + b * b > 1.0:
                        continue
                    o = centre + d * (radius * 1.5) + u * (a * radius) + w * (b * radius)
                    loc, nor, idx, dist = S.bvh.ray_cast(o, ray, radius * 4)
                    if idx is None:
                        continue
                    if ray.z < -1e-6:
                        tg = o.z / (-ray.z)
                        if dist > tg + 1e-4:
                            continue
                    if loc.z < -1e-4:
                        continue
                    ci = int(S.tri_comp[idx])
                    seen[ci] = True
                    tn = S.normal[idx]
                    facing = float(tn[0] * ray.x + tn[1] * ray.y + tn[2] * ray.z)
                    if facing > 0:
                        hits_back += 1
                        back_by_comp[ci] = back_by_comp.get(ci, 0) + 1
                        if len(back_pts) < 4000:
                            back_pts.append(tuple(loc))
                        continue
                    hits_front += 1
                    if len(front_pts) < 20000 and rng.random() < 0.35:
                        front_pts.append((tuple(loc), ci))
                    if rng.random() < 0.3:
                        zf_tested += 1
                        p = np.array(loc)
                        for _, _, j2, _ in S.bvh.find_nearest_range(loc, ZFIGHT):
                            if j2 == idx or j2 is None:
                                continue
                            n2 = S.normal[j2]
                            if float(np.dot(n2, tn)) < 0.995:
                                continue
                            a2, b2, c2 = (S.V[k] for k in S.T[j2])
                            if abs(float(np.dot(p - a2, n2))) > ZFIGHT:
                                continue
                            q = p - np.dot(p - a2, n2) * n2
                            if point_in_tri(q, a2, b2, c2, n2, 0.0008):
                                zf_count += 1
                                if len(zf_pts) < 2000:
                                    zf_pts.append(tuple(loc))
                                key = " / ".join(sorted((S.comps[ci]["obj"], S.comps[int(S.tri_comp[j2])]["obj"])))
                                zf_pairs[key] = zf_pairs.get(key, 0) + 1
                                break
        total = max(1, hits_front + hits_back)
        res = dict(rays_hit=total, backface_fraction=hits_back / total,
                   backface_parts=sorted(({"part": S.comps[c]["obj"], "comp": c, "hits": n,
                                           "closed": S.comps[c]["closed"]} for c, n in back_by_comp.items()),
                                         key=lambda r: -r["hits"])[:12],
                   zfight_fraction=zf_count / max(1, zf_tested), zfight_points=len(zf_pts),
                   zfight_pairs=sorted(zf_pairs.items(), key=lambda x: -x[1])[:8])
        hidden = [c for c in range(S.ncomp) if not seen[c]]
        res["hidden_parts"] = len(hidden)
        res["hidden_triangles"] = int(sum(len(S.comps[c]["tris"]) for c in hidden))
        res["_back_pts"] = back_pts
        res["_zf_pts"] = zf_pts
        res["_front_pts"] = front_pts
        # Collision coverage of the visible surface.
        if cols:
            pts = np.array([p for p, _ in front_pts[:8000]]) if front_pts else np.zeros((0, 3))
            dist = np.full(len(pts), np.inf)
            for v in cols:
                pl = np.array(v["planes"])
                if not len(pl) or not len(pts):
                    continue
                sd = (pts @ pl[:, :3].T - pl[:, 3]).max(axis=1)
                dist = np.minimum(dist, sd)
            far = dist > 0.05
            res["visible_surface_far_from_collision"] = float(far.mean()) if len(pts) else 0.0
            if len(pts) and far.any():
                comps = {}
                for k in np.nonzero(far)[0][:4000]:
                    ci = front_pts[k][1]
                    comps[ci] = comps.get(ci, 0) + 1
                res["uncovered_parts"] = [S.comps[c]["obj"] for c, _ in sorted(comps.items(), key=lambda x: -x[1])[:8]]
        return res

    SEAM_DIRS = None

    def seam_visible(S, p):
        """A slit is visible when a ray from its middle escapes the prop (the ground hides downward rays)."""
        global SEAM_DIRS
        if SEAM_DIRS is None:
            SEAM_DIRS = [Vector((x, y, z)).normalized() for x in (-1, 0, 1) for y in (-1, 0, 1) for z in (0, 1)
                         if (x, y, z) != (0, 0, 0)] + [Vector((x, y, 0.35)).normalized() for x in (-1, 1) for y in (-1, 1)]
        far = float(np.linalg.norm(S.V.max(axis=0) - S.V.min(axis=0))) * 2 + 1
        for d in SEAM_DIRS:
            loc, nor, idx, dist = S.bvh.ray_cast(p + d * 1e-4, d, far)
            if idx is None:
                return True
        return False

    def contact_graph(S, hanging=False, max_samples=260):
        """Floating parts and open seams between parts."""
        rng = random.Random(3)
        touch = [set() for _ in range(S.ncomp)]
        near = [dict() for _ in range(S.ncomp)]
        facing = [dict() for _ in range(S.ncomp)]
        witness = {}
        grounded = np.zeros(S.ncomp, dtype=bool)
        # Parts whose surfaces intersect touch even when no vertex lies near the other part (a board through a rail).
        for ci in range(S.ncomp):
            a = S.comps[ci]
            for oc in range(ci + 1, S.ncomp):
                b = S.comps[oc]
                if np.any(a["lo"] > b["hi"] + TOUCH) or np.any(a["hi"] < b["lo"] - TOUCH):
                    continue
                if S.comp_bvh(ci).overlap(S.comp_bvh(oc)):
                    touch[ci].add(oc)
                    touch[oc].add(ci)
                elif b["closed"] and inside_closed(S, oc, S.V[a["verts"][0]], tol=0.0) > 0:
                    touch[ci].add(oc)
                    touch[oc].add(ci)
                elif a["closed"] and inside_closed(S, ci, S.V[b["verts"][0]], tol=0.0) > 0:
                    touch[ci].add(oc)
                    touch[oc].add(ci)
        for ci, c in enumerate(S.comps):
            if c["lo"][2] <= TOUCH:
                grounded[ci] = True
            vids = c["verts"]
            if len(vids) > max_samples:
                vids = np.array(rng.sample(list(vids), max_samples) + [int(vids[np.argmin(S.V[vids][:, 2])])])
            # Vertices plus random points on the part's faces: boards resting face-on-face touch away from vertices.
            samples = [S.V[vi] for vi in vids]
            tri = c["tris"]
            w = S.area[tri]
            if w.sum() > 0:
                pick = np.random.default_rng(ci).choice(tri, size=min(80, 4 * len(tri)), p=w / w.sum())
                uv = np.random.default_rng(ci + 1).random((len(pick), 2))
                flip = uv.sum(axis=1) > 1
                uv[flip] = 1 - uv[flip]
                a, b, cc = S.V[S.T[pick, 0]], S.V[S.T[pick, 1]], S.V[S.T[pick, 2]]
                samples += list(a + (b - a) * uv[:, :1] + (cc - a) * uv[:, 1:])
            for sp in samples:
                p = Vector(sp.tolist())
                for q, _, ti, dist in S.bvh.find_nearest_range(p, SEAM_MAX):
                    oc = int(S.tri_comp[ti])
                    if oc == ci:
                        continue
                    if dist <= TOUCH:
                        touch[ci].add(oc)
                    else:
                        if dist < near[ci].get(oc, 9):
                            near[ci][oc] = dist
                            witness[(ci, oc)] = (p.copy(), Vector(q))
                        # A slit: the other surface lies straight across from this point (not off an edge).
                        dvec = (q - p).normalized()
                        if abs(float(np.dot(np.array(dvec), S.normal[ti]))) > 0.85:
                            facing[ci][oc] = facing[ci].get(oc, 0) + 1
        for ci in range(S.ncomp):
            for oc in touch[ci]:
                touch[oc].add(ci)
        reach = grounded.copy()
        stack = [i for i in range(S.ncomp) if grounded[i]]
        while stack:
            i = stack.pop()
            for j in touch[i]:
                if not reach[j]:
                    reach[j] = True
                    stack.append(j)
        floating = []
        if not hanging:
            for ci in np.nonzero(~reach)[0]:
                c = S.comps[ci]
                gap = min(near[ci].values()) if near[ci] else None
                floating.append(dict(part=c["obj"], comp=int(ci), tris=len(c["tris"]), gap_m=gap,
                                     centre=((c["lo"] + c["hi"]) / 2).round(3).tolist(),
                                     size=(c["hi"] - c["lo"]).round(3).tolist()))
        seams = []
        for ci in range(S.ncomp):
            for oc, dist in near[ci].items():
                if oc in touch[ci] or oc < ci and ci in near[oc]:
                    continue
                if facing[ci].get(oc, 0) + facing[oc].get(ci, 0) < 2:
                    continue
                if dist > TOUCH:
                    w = witness.get((ci, oc))
                    at = ((S.comps[ci]["lo"] + S.comps[ci]["hi"]) / 2).round(3).tolist()
                    if w is not None:
                        mid = (w[0] + w[1]) / 2
                        at = [round(v, 3) for v in mid]
                        if not seam_visible(S, mid):
                            continue
                    seams.append(dict(a=S.comps[ci]["obj"], b=S.comps[oc]["obj"], comps=[ci, int(oc)],
                                      gap_m=round(dist, 4), at=at))
        seams.sort(key=lambda s: -s["gap_m"])
        return dict(floating_parts=floating, floating_count=len(floating),
                    floating_triangles=int(sum(f["tris"] for f in floating)), seams=seams[:40],
                    seam_count=len(seams))

    def inside_closed(S, ci, p, tol=0.002):
        """Point p deeper than tol inside closed component ci (nearest-face normal test)."""
        bvh = S.comp_bvh(ci)
        loc, nor, idx, dist = bvh.find_nearest(Vector(p))
        if loc is None or dist < tol:
            return 0.0
        tri_global = S.comps[ci]["tris"][idx]
        n = S.normal[tri_global]
        if float(np.dot(np.array(p) - np.array(loc), n)) < 0:
            return float(dist)
        return 0.0

    def penetration(S, max_pairs=6000, rng_seed=5):
        """Parts deep inside others (buried) and parts piercing others."""
        rng = random.Random(rng_seed)
        closed = [c for c in S.comps if c["closed"] and c["volume"] > 1e-7]
        boxes = [(c["lo"], c["hi"], c["index"]) for c in S.comps]
        buried, pierce = [], []
        pairs = 0
        for B in closed:
            if pairs > max_pairs:
                break
            thin = int(np.argmin(B["hi"] - B["lo"]))
            for lo, hi, ai in boxes:
                if ai == B["index"]:
                    continue
                if np.any(lo > B["hi"]) or np.any(hi < B["lo"]):
                    continue
                pairs += 1
                A = S.comps[ai]
                vids = A["verts"]
                if len(vids) > 60:
                    vids = rng.sample(list(vids), 60)
                depths = [inside_closed(S, B["index"], S.V[v]) for v in vids]
                inside = [d for d in depths if d > 0]
                if not inside:
                    continue
                frac = len(inside) / len(depths)
                if frac > 0.9 and A["area"] < B["area"]:
                    buried.append(dict(part=A["obj"], inside=B["obj"], tris=len(A["tris"])))
                other = [k for k in range(3) if k != thin]
                spans = all(A["lo"][k] < B["hi"][k] and A["hi"][k] > B["lo"][k] for k in other)
                if spans and A["lo"][thin] < B["lo"][thin] - 0.002 and A["hi"][thin] > B["hi"][thin] + 0.002:
                    pierce.append(dict(part=A["obj"], through=B["obj"], depth=round(max(inside), 4)))
        return dict(buried=buried[:30], buried_count=len(buried), buried_triangles=int(sum(b["tris"] for b in buried)),
                    pierce=pierce[:30], pierce_count=len(pierce))

    def normals(S):
        inv = [dict(part=c["obj"], volume=round(c["volume"], 6)) for c in S.comps if c["closed"] and c["volume"] < -1e-9]
        mixed = [c["obj"] for c in S.comps if c["closed"] and not c["consistent"]]
        open_parts = [c for c in S.comps if not c["closed"]]
        return dict(inverted_parts=inv[:20], inverted_count=len(inv), mixed_winding_parts=len(mixed),
                    open_parts=len(open_parts), open_boundary_edges=int(sum(c["boundary_edges"] for c in open_parts)))

    def texture_size(mat):
        if mat is None or not mat.use_nodes:
            return None, False
        best, missing = None, False
        for n in mat.node_tree.nodes:
            if n.type == "TEX_IMAGE":
                im = n.image
                if im is None:
                    missing = True
                    continue
                w, h = im.size[:]
                if w == 0:
                    missing = True
                    continue
                cs = im.colorspace_settings.name
                if best is None or cs.lower().startswith("srgb"):
                    best = max(w, h)
        return best, missing

    def uv_texture(S):
        res = dict(materials=[])
        if S.empty:
            return res
        area = S.area
        e1 = S.V[S.T[:, 1]] - S.V[S.T[:, 0]]
        e2 = S.V[S.T[:, 2]] - S.V[S.T[:, 0]]
        d1 = S.tri_uv[:, 1] - S.tri_uv[:, 0]
        d2 = S.tri_uv[:, 2] - S.tri_uv[:, 0]
        uv_area = np.abs(d1[:, 0] * d2[:, 1] - d1[:, 1] * d2[:, 0]) / 2
        valid = (area > 1e-8)
        degenerate = valid & S.tri_has_uv & (uv_area < 1e-10)
        # Metric tensor of the UV -> 3D map, anisotropy = sqrt(l1 / l2).
        det = d1[:, 0] * d2[:, 1] - d1[:, 1] * d2[:, 0]
        ok = valid & (np.abs(det) > 1e-12)
        inv = np.zeros((len(det), 2, 2))
        inv[ok, 0, 0] = d2[ok, 1] / det[ok]
        inv[ok, 0, 1] = -d2[ok, 0] / det[ok]
        inv[ok, 1, 0] = -d1[ok, 1] / det[ok]
        inv[ok, 1, 1] = d1[ok, 0] / det[ok]
        E = np.stack([e1, e2], axis=2)  # (n,3,2)
        J = np.einsum("nij,njk->nik", E, inv)
        G = np.einsum("nji,njk->nik", J, J)
        tr = G[:, 0, 0] + G[:, 1, 1]
        dt = G[:, 0, 0] * G[:, 1, 1] - G[:, 0, 1] * G[:, 1, 0]
        disc = np.sqrt(np.maximum(tr * tr / 4 - dt, 0))
        l1, l2 = tr / 2 + disc, np.maximum(tr / 2 - disc, 1e-30)
        aniso = np.sqrt(l1 / l2)
        stretched = ok & (aniso > 3.0)
        total = area[valid].sum() or 1.0
        res["no_uv_area_fraction"] = float(area[valid & ~S.tri_has_uv].sum() / total)
        res["degenerate_uv_area_fraction"] = float(area[degenerate].sum() / total)
        res["stretched_area_fraction"] = float(area[stretched].sum() / total)
        dens_all = []
        for mi, mat in enumerate(S.mats):
            sel = (S.tri_mat == mi) & ok
            tex, missing = texture_size(mat)
            row = dict(name=mat.name if mat else None, textured=tex is not None, tex_px=tex, missing_image=missing,
                       area_m2=round(float(area[S.tri_mat == mi].sum()), 4),
                       double_sided=bool(mat and not mat.use_backface_culling),
                       phys=(mat.get("phys") if mat else None))
            if tex and sel.any():
                metres_per_uv = np.sqrt(area[sel] / np.maximum(uv_area[sel], 1e-30))
                px_m = tex / metres_per_uv
                w = area[sel]
                order = np.argsort(px_m)
                cw = np.cumsum(w[order]) / w.sum()
                med = float(px_m[order][np.searchsorted(cw, 0.5)])
                row["px_per_m_median"] = round(med, 1)
                row["px_per_m_p10"] = round(float(px_m[order][np.searchsorted(cw, 0.1)]), 1)
                row["px_per_m_p90"] = round(float(px_m[order][min(len(cw) - 1, np.searchsorted(cw, 0.9))]), 1)
                dens_all.append((med, float(w.sum())))
            res["materials"].append(row)
        if dens_all:
            meds = [d for d, _ in dens_all]
            res["px_per_m_min"] = round(min(meds), 1)
            res["px_per_m_max"] = round(max(meds), 1)
        res["missing_images"] = [m["name"] for m in res["materials"] if m["missing_image"]]
        res["untextured_materials"] = [m["name"] for m in res["materials"] if not m["textured"]]
        res["materials_without_phys"] = [m["name"] for m in res["materials"] if not m["phys"]]
        return res

    def collision_check(S, cols, entry):
        res = dict(volumes=len(cols))
        if not cols:
            res["missing"] = entry["id"] not in NO_COLLISION_OK
            return res
        res["missing"] = False
        pts = np.array([v for c in cols for v in c["vertices"]])
        clo, chi = pts.min(axis=0), pts.max(axis=0)
        vlo, vhi = S.V.min(axis=0), S.V.max(axis=0)
        res["collision_aabb"] = [clo.round(3).tolist(), chi.round(3).tolist()]
        res["visual_aabb"] = [vlo.round(3).tolist(), vhi.round(3).tolist()]
        res["overshoot_m"] = float(max(0, *(vlo - clo), *(chi - vhi)))
        res["undershoot_m"] = float(max(0, *(clo - vlo), *(vhi - chi)))
        size = vhi - vlo
        cover = np.minimum(chi, vhi) - np.maximum(clo, vlo)
        res["aabb_cover_ratio"] = [round(float(cover[k] / max(size[k], 1e-6)), 3) for k in range(3)]
        far = []
        axes = [Vector(a) for a in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))]
        for c in cols:
            worst = 0.0
            for v in c["vertices"]:
                loc, nor, idx, dist = S.bvh.find_nearest(Vector(v), 5.0)
                d = 5.0 if loc is None else dist
                if d > 0.15:
                    # A corner buried inside the art (rays hit it on 5+ sides, or it is below ground) is fine.
                    p = Vector(v)
                    hits = sum(S.bvh.ray_cast(p, a, 50.0)[2] is not None for a in axes)
                    if hits >= 5 or p.z <= 0.001 and hits >= 4:
                        d = 0.0
                worst = max(worst, d)
            if worst > 0.15:
                far.append(dict(name=c["name"], corner_far_m=round(worst, 3)))
        res["volumes_far_from_visual"] = far[:20]
        res["volumes_far_count"] = len(far)
        phys = {}
        for c in cols:
            phys[c["phys"]] = phys.get(c["phys"], 0) + 1
        res["phys"] = phys
        res["thinnest_m"] = round(min(c.get("thickness_m", 1) for c in cols), 4)
        return res

    # ------------------------------------------------------------------------------------ openables
    def axis_vector(axis):
        sign = -1.0 if axis.startswith("-") else 1.0
        k = "XYZ".index(axis[-1])
        v = Vector((0, 0, 0))
        v[k] = sign
        return v

    def part_world_points(ob, rng, cap=400, surface=0):
        """Vertices of the part (capped), plus `surface` area-weighted random points on its triangles, so contact
        in the middle of faces counts as well (a lid resting on walls touches them away from its vertices)."""
        pts = []
        tris = []
        for o in [ob, *ob.children_recursive]:
            if o.type != "MESH":
                continue
            mw = o.matrix_world
            vs = o.data.vertices
            idx = range(len(vs)) if len(vs) <= cap else rng.sample(range(len(vs)), cap)
            pts += [mw @ vs[i].co for i in idx]
            if surface:
                o.data.calc_loop_triangles()
                for t in o.data.loop_triangles:
                    a, b, c = (mw @ vs[k].co for k in t.vertices)
                    tris.append((a, b, c, ((b - a).cross(c - a)).length / 2))
        if surface and tris:
            total = sum(t[3] for t in tris) or 1.0
            acc, cum = 0.0, []
            for t in tris:
                acc += t[3] / total
                cum.append(acc)
            import bisect
            for _ in range(surface):
                a, b, c, _ = tris[min(len(tris) - 1, bisect.bisect_left(cum, rng.random()))]
                u, v = rng.random(), rng.random()
                if u + v > 1:
                    u, v = 1 - u, 1 - v
                pts.append(a + (b - a) * u + (c - a) * v)
        return pts

    def openables(root, rest_soup_fn, kinds=("OPEN_DOOR", "OPEN_DRAWER", "OPEN_LID")):
        rng = random.Random(11)
        parts = [o for o in bpy.context.scene.objects if o.name.startswith(kinds)]
        out = []
        for ob in parts:
            kind = next(k for k in kinds if ob.name.startswith(k))
            row = dict(name=ob.name, kind=kind)
            axis = str(ob.get("axis", "Z"))
            ajar = float(ob.get("ajar", 0))
            row.update(axis=axis, ajar=ajar)
            if ob.rotation_mode != "QUATERNION":
                ob.rotation_mode = "QUATERNION"
            q_exp = ob.rotation_quaternion.copy()
            loc_exp = ob.location.copy()
            av = axis_vector(axis)
            rest = rest_soup_fn(ob)
            is_drawer = kind == "OPEN_DRAWER"
            flap = "Flap" in ob.name
            if is_drawer:
                closed_loc = Vector(ob.get("closed_location", (0, 0, 0)))
                travel = float(ob.get("travel_m", 0.3))
                row["exported_offset_m"] = round((loc_exp - closed_loc).dot(av), 4)
                poses = {"closed": (Quaternion(), closed_loc), "ajar": (Quaternion(), closed_loc + av * ajar),
                         "open": (Quaternion(), closed_loc + av * travel)}
            else:
                mn, mxd = float(ob.get("min_deg", 0)), float(ob.get("max_deg", 90))
                open_deg = mn if abs(mn) > abs(mxd) else mxd
                closed_q = Quaternion(av, math.radians(float(ob.get("closed_rotation_deg", 0))))
                diff = closed_q.rotation_difference(q_exp)
                ang = math.degrees(diff.angle)
                if diff.axis.dot(av) < 0:
                    ang = -ang
                row["exported_angle_deg"] = round(ang, 2)
                poses = {"closed": (closed_q, loc_exp), "ajar": (Quaternion(av, math.radians(ajar)), loc_exp),
                         "open": (Quaternion(av, math.radians(open_deg)), loc_exp)}
                row["open_deg"] = open_deg
                # Pivot on the hinge edge: in the part's local frame the axis passes through the origin.
                lp = []
                inv = ob.matrix_world.inverted()
                for o in [ob, *ob.children_recursive]:
                    if o.type == "MESH":
                        m = inv @ o.matrix_world
                        lp += [m @ v.co for v in o.data.vertices]
                if lp:
                    k = "XYZ".index(axis[-1])
                    perp = [i for i in range(3) if i != k]
                    ext = [(min(p[i] for p in lp), max(p[i] for p in lp)) for i in perp]
                    longest = max(range(2), key=lambda i: ext[i][1] - ext[i][0])
                    lo_, hi_ = ext[longest]
                    off = 0.0 if (lo_ >= 0 or hi_ <= 0) else min(-lo_, hi_)
                    row["hinge_offset_m"] = round(off, 4)
                    row["hinge_ok"] = off <= max(0.02, 0.06 * (hi_ - lo_))
            centroids = {}
            for pose, (q, l) in poses.items():
                ob.rotation_quaternion = q
                ob.location = l
                bpy.context.view_layer.update()
                pts = part_world_points(ob, rng, surface=800)
                centroids[pose] = sum(pts, Vector()) / max(1, len(pts))
                pen = 0.0
                for p in pts:
                    for ci in rest["closed"]:
                        c = rest["soup"].comps[ci]
                        if np.any(np.array(p) < c["lo"] - 1e-4) or np.any(np.array(p) > c["hi"] + 1e-4):
                            continue
                        pen = max(pen, inside_closed(rest["soup"], ci, p))
                gap = None
                if pose == "closed" and rest["soup"].bvh is not None:
                    gap = min((rest["soup"].bvh.find_nearest(p, 1.0)[3] or 1.0) for p in pts) if pts else None
                row[pose + "_penetration_m"] = round(pen, 4)
                if gap is not None:
                    row["closed_gap_m"] = round(gap, 4)
            ob.rotation_quaternion = q_exp
            ob.location = loc_exp
            bpy.context.view_layer.update()
            mv = centroids["open"] - centroids["closed"]
            row["opens_toward"] = [round(v, 3) for v in mv]
            row["opens_outward"] = (mv.y < -0.01) or (mv.z > 0.01 and abs(mv.y) < max(0.05, mv.z)) or (mv.z > 0.05)
            row["closes_flush"] = row.get("closed_penetration_m", 0) <= 0.003 and (row.get("closed_gap_m", 0) or 0) <= 0.006
            row["swings_into_body"] = max(row.get("ajar_penetration_m", 0), row.get("open_penetration_m", 0)) > 0.004
            # Loot rule for the exported pose.
            rule = AJAR_RULE["BAG_FLAP" if flap else kind]
            val = abs(row["exported_offset_m"]) if is_drawer else abs(row.get("exported_angle_deg", 0))
            row["exported_pose_value"] = val
            row["ajar_rule"] = list(rule)
            row["ajar_in_rule"] = rule[0] - 1e-3 <= val <= rule[1] + 1e-3
            out.append(row)
        return out

    def loot_slots(S):
        out = []
        size = float(np.max(S.V.max(axis=0) - S.V.min(axis=0))) if not S.empty else 1
        lo, hi = S.V.min(axis=0), S.V.max(axis=0)
        for ob in bpy.context.scene.objects:
            if not ob.name.startswith("LOOT_SLOT_"):
                continue
            p = ob.matrix_world.translation.copy()
            row = dict(name=ob.name, at=[round(v, 3) for v in p])
            row["inside_aabb"] = bool(np.all(np.array(p) >= lo - 0.01) and np.all(np.array(p) <= hi + 0.01))
            hits = 0
            for d in (Vector((1, 0, 0)), Vector((-1, 0, 0)), Vector((0, 1, 0)), Vector((0, -1, 0)), Vector((0, 0, 1))):
                loc, nor, idx, dist = S.bvh.ray_cast(p, d, size * 1.5)
                hits += idx is not None
            loc, nor, idx, dist = S.bvh.ray_cast(p, Vector((0, 0, -1)), size)
            row["enclosed_sides"] = hits
            row["floor_below_m"] = round(dist, 3) if idx is not None else None
            depth = 0.0
            for ci, c in enumerate(S.comps):
                if c["closed"] and np.all(np.array(p) >= c["lo"]) and np.all(np.array(p) <= c["hi"]):
                    depth = max(depth, inside_closed(S, ci, p, tol=0.001))
            row["inside_solid_m"] = round(depth, 4)
            row["ok"] = row["inside_aabb"] and hits >= 4 and row["floor_below_m"] is not None and \
                row["floor_below_m"] <= 0.2 and depth == 0
            out.append(row)
        return out

    # ------------------------------------------------------------------------------------ renders
    def setup_render(res):
        sc = bpy.context.scene
        for eng in ("BLENDER_EEVEE", "BLENDER_EEVEE_NEXT"):
            try:
                sc.render.engine = eng
                break
            except TypeError:
                continue
        try:
            sc.eevee.taa_render_samples = 24
        except Exception:
            pass
        sc.render.resolution_x = sc.render.resolution_y = res
        sc.render.resolution_percentage = 100
        sc.render.film_transparent = False
        sc.render.image_settings.file_format = "PNG"
        sc.view_settings.view_transform = "Standard"
        sc.view_settings.look = "None"
        sc.view_settings.exposure = 0
        world = bpy.data.worlds.new("AuditGrey")
        world.use_nodes = True
        bg = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
        bg.inputs[0].default_value = (0.32, 0.32, 0.32, 1)
        bg.inputs[1].default_value = 1.0
        sc.world = world
        for name, energy, vec in (("AuditKey", 3.0, (-0.5, -0.8, 0.9)), ("AuditFill", 1.2, (0.9, 0.35, 0.45))):
            sun = bpy.data.lights.new(name, "SUN")
            sun.energy = energy
            sun.angle = math.radians(10)
            so = bpy.data.objects.new(name, sun)
            sc.collection.objects.link(so)
            so.rotation_euler = Vector(vec).normalized().to_track_quat("Z", "Y").to_euler()
        floor_me = bpy.data.meshes.new("AuditFloor")
        floor_me.from_pydata([(-1, -1, 0), (1, -1, 0), (1, 1, 0), (-1, 1, 0)], [], [(0, 1, 2, 3)])
        fl = bpy.data.objects.new("_AuditFloor", floor_me)
        sc.collection.objects.link(fl)
        fm = bpy.data.materials.new("_AuditFloorMat")
        fm.use_nodes = True
        p = next(n for n in fm.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        p.inputs["Base Color"].default_value = (0.22, 0.22, 0.22, 1)
        p.inputs["Roughness"].default_value = 0.9
        floor_me.materials.append(fm)
        cam_data = bpy.data.cameras.new("AuditCam")
        cam = bpy.data.objects.new("AuditCam", cam_data)
        sc.collection.objects.link(cam)
        sc.camera = cam
        return cam, fl

    def render_views(S, cam, floor, out_dir, tag, closeup):
        lo, hi = S.V.min(axis=0), S.V.max(axis=0)
        centre = Vector(((lo + hi) / 2).tolist())
        radius = float(np.linalg.norm(hi - lo) / 2)
        floor.scale = (radius * 60 + 50, radius * 60 + 50, 1)
        floor.location = (centre.x, centre.y, 0)
        cam.data.lens = 50
        cam.data.sensor_width = 36
        cam.data.clip_start = max(0.005, radius * 0.002)
        cam.data.clip_end = radius * 50 + 100
        fov = 2 * math.atan(18 / 50)
        views = [("front", Vector((0, -1, 0.28))), ("side", Vector((1, 0, 0.22))), ("back", Vector((0, 1, 0.28))),
                 ("three_quarter", Vector((-0.85, -1, 0.55)))]
        paths = []
        out_dir.mkdir(parents=True, exist_ok=True)
        for name, d in views:
            d = d.normalized()
            dist = radius * 1.08 / math.sin(fov / 2)
            cam.location = centre + d * dist
            cam.rotation_euler = (centre - cam.location).to_track_quat("-Z", "Y").to_euler()
            p = out_dir / f"{tag}_{name}.png"
            bpy.context.scene.render.filepath = str(p)
            bpy.ops.render.render(write_still=True)
            paths.append(str(p))
        target, r, d = closeup
        d = Vector(d).normalized()
        dist = r / math.sin(fov / 2)
        cam.location = Vector(target) + d * dist
        cam.rotation_euler = (Vector(target) - cam.location).to_track_quat("-Z", "Y").to_euler()
        p = out_dir / f"{tag}_closeup.png"
        bpy.context.scene.render.filepath = str(p)
        bpy.ops.render.render(write_still=True)
        paths.append(str(p))
        return paths

    def pick_closeup(S, res):
        lo, hi = S.V.min(axis=0), S.V.max(axis=0)
        size = float(np.max(hi - lo))
        r = min(max(0.12 * size, 0.1), 2.5)
        cand = []
        for f in res["contact"]["floating_parts"]:
            cand.append((f["tris"] * 10, f["centre"], "floating part " + f["part"]))
        bp = res["visibility"].pop("_back_pts", [])
        if len(bp) > 20:
            arr = np.array(bp)
            cand.append((len(bp), np.median(arr, axis=0).tolist(), "back faces seen from outside"))
        zp = res["visibility"].pop("_zf_pts", [])
        if len(zp) > 20:
            cand.append((len(zp) * 0.5, np.median(np.array(zp), axis=0).tolist(), "z-fighting"))
        for s in res["contact"]["seams"][:1]:
            cand.append((50, s["at"], "seam %s / %s (%.0f mm)" % (s["a"], s["b"], s["gap_m"] * 1000)))
        res["visibility"].pop("_front_pts", None)
        for o in res.get("openables", [])[:1]:
            ob = bpy.data.objects.get(o["name"])
            if ob:
                cand.append((5, list(ob.matrix_world.translation), "hinge / pivot of " + o["name"]))
        if cand:
            cand.sort(key=lambda c: -c[0])
            _, t, why = cand[0]
        else:
            t, why = [float(lo[0] + (hi[0] - lo[0]) * 0.2), float(lo[1]), float(hi[2])], "front top corner"
        t = [float(x) for x in t]
        centre = (lo + hi) / 2
        d = Vector((t[0] - centre[0], t[1] - centre[1], 0))
        if d.length < 1e-3:
            d = Vector((-0.6, -1, 0))
        d = d.normalized() + Vector((-0.25, -0.5, 0.6))
        return (t, r, tuple(d)), why

    # ------------------------------------------------------------------------------------ driver
    def load_collision(path):
        try:
            data = json.loads(Path(path).read_text())
            return data.get("volumes", [])
        except Exception:
            return []

    def audit_prop(entry, root_dir, out, args):
        t0 = time.time()
        reset()
        glb = root_dir / entry["glb"]
        res = dict(id=entry["id"], category=entry["category"], glb=entry["glb"], source=entry.get("source"))
        if not glb.exists() or glb.stat().st_size < 1000:
            res["error"] = "glb missing or an LFS pointer"
            return res
        import_glb(glb)
        scene = bpy.context.scene
        roots = [o for o in scene.objects if o.parent is None]
        root = next((o for o in roots if o.name.startswith("PROP_")), roots[0] if roots else None)
        res["root_extras"] = {k: (root[k] if isinstance(root[k], (int, float, str)) else str(root[k]))
                              for k in root.keys()} if root else {}
        # A ceiling fixture (root mount = ceiling) hangs below its mount point at Z = 0. Turn it upside down for the
        # checks, so the "ground" is the ceiling and the outside rays see it from below, as players do.
        ceiling = res["root_extras"].get("mount") == "ceiling" and root is not None
        if ceiling:
            root.matrix_world = Matrix.Rotation(math.pi, 4, "X") @ root.matrix_world
            bpy.context.view_layer.update()
            res["checked_upside_down"] = True
        # KHR_lights_punctual lights, read from the glb itself (the importer drops the range)
        import struct
        raw = glb.read_bytes()
        gj = json.loads(raw[20:20 + struct.unpack_from("<I", raw, 12)[0]])
        names = {n.get("extensions", {}).get("KHR_lights_punctual", {}).get("light"): n.get("name") for n in gj.get("nodes", [])}
        res["lights"] = [dict(node=names.get(i), type=lt.get("type"), intensity_cd=round(lt.get("intensity", 0), 1),
                              range_m=lt.get("range"), color=lt.get("color"))
                         for i, lt in enumerate(gj.get("extensions", {}).get("KHR_lights_punctual", {}).get("lights", []))]
        emissive = []
        for m in bpy.data.materials:
            if not m.use_nodes:
                continue
            p = next((n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if p and p.inputs["Emission Strength"].default_value > 0 and max(p.inputs["Emission Color"].default_value[:3]) > 0:
                emissive.append(m.name)
        res["emissive_materials"] = emissive
        meshes = [o for o in scene.objects if o.type == "MESH"]
        S = Soup(meshes)
        if S.empty:
            res["error"] = "no geometry"
            return res
        cols = load_collision(root_dir / entry["collision"])
        if ceiling:
            for c in cols:
                c["vertices"] = [[x, -y, -z] for x, y, z in c["vertices"]]
                c["planes"] = [[a, -b, -cc, d] for a, b, cc, d in c["planes"]]
        lo, hi = S.V.min(axis=0), S.V.max(axis=0)
        size = hi - lo
        res["bounds"] = dict(lo=lo.round(4).tolist(), hi=hi.round(4).tolist(), size=size.round(4).tolist())
        tris = int(len(S.T))
        res["triangles"] = tris
        res["parts"] = S.ncomp
        tgt, hard, floor_ = budget_for(entry)
        res["budget"] = dict(target=tgt, hard=hard, floor=floor_, over_target=tris > tgt, over_hard=tris > hard,
                             under_floor=tris < floor_)
        # Scale and pivot contract.
        sc = dict(min_z=round(float(lo[2]), 4), centre_xy=[round(float((lo[0] + hi[0]) / 2), 3),
                                                            round(float((lo[1] + hi[1]) / 2), 3)])
        sc["sits_on_ground"] = abs(float(lo[2])) <= 0.01 or entry["id"] in HANGING or \
            (entry["id"] in NATURAL and -0.08 <= float(lo[2]) <= 0.01)
        sc["front_extra"] = res["root_extras"].get("front")
        wrong = []
        for ax, (a, b) in REAL_SIZES.get(entry["id"], {}).items():
            v = float(size["xyz".index(ax)])
            if not a <= v <= b:
                wrong.append("%s=%.2f m (expect %.2f-%.2f)" % (ax, v, a, b))
        sc["size_out_of_range"] = wrong
        res["scale"] = sc
        log(entry["id"], "tris", tris, "parts", S.ncomp)
        res["normals"] = normals(S)
        res["visibility"] = visibility(S, cols, grid=args.grid)
        res["contact"] = contact_graph(S, hanging=entry["id"] in HANGING)
        res["penetration"] = penetration(S)
        res["uv"] = uv_texture(S)
        res["collision"] = collision_check(S, cols, entry)
        # Openable parts against everything else (closed parts only, for inside tests).
        if any(o.name.startswith(("OPEN_DOOR", "OPEN_DRAWER", "OPEN_LID")) for o in scene.objects):
            def rest_fn(ob):
                moving = {ob, *ob.children_recursive}
                rs = Soup([o for o in meshes if o not in moving])
                return dict(soup=rs, closed=[c["index"] for c in rs.comps if c["closed"] and c["volume"] > 1e-8])
            res["openables"] = openables(root, rest_fn)
        else:
            res["openables"] = []
        res["loot_slots"] = loot_slots(S)
        lootable = bool(entry.get("loot_slots")) or bool(res["root_extras"].get("container"))
        res["lootable"] = lootable
        if lootable:
            ops = res["openables"]
            res["lootable_open_ok"] = bool(ops) and all(o["ajar_in_rule"] for o in ops)
        # Front: doors and drawers belong on the -Y face.
        fronts = []
        for o in res["openables"]:
            ob = bpy.data.objects.get(o["name"])
            if ob and o["kind"] in ("OPEN_DOOR", "OPEN_DRAWER"):
                pts = part_world_points(ob, random.Random(1))
                cy = sum(p.y for p in pts) / max(1, len(pts))
                fronts.append(cy < (lo[1] + hi[1]) / 2)
        if fronts:
            res["scale"]["openables_on_front"] = all(fronts)
        engines = [c for c in cols if "engine" in c["name"].lower()]
        if engines:
            ey = np.mean([np.mean([v[1] for v in c["vertices"]]) for c in engines])
            res["scale"]["engine_toward"] = "-Y" if ey < (lo[1] + hi[1]) / 2 else "+Y"
        closeup, why = pick_closeup(S, res)
        res["closeup"] = dict(target=closeup[0], radius=closeup[1], reason=why)
        res["flags"] = flags(res, entry)
        res["check_seconds"] = round(time.time() - t0, 1)
        if not args.skip_render:
            cam, floor = setup_render(args.res)
            res["renders"] = render_views(S, cam, floor, out / "renders" / entry["id"], args.tag, closeup)
        return res

    def flags(r, entry):
        f = []
        v, c, n = r["visibility"], r["contact"], r["normals"]
        if v["backface_fraction"] > 0.003:
            f.append("HOLES: %.1f%% of outside rays see a back face (%s)" % (
                100 * v["backface_fraction"], ", ".join(sorted({p["part"] for p in v["backface_parts"][:4]}))))
        if v["zfight_fraction"] > 0.002:
            f.append("Z-FIGHT: %.1f%% of sampled visible surface is coplanar with another face (%s)" % (
                100 * v["zfight_fraction"], ", ".join(k for k, _ in v.get("zfight_pairs", [])[:2])))
        if c["floating_count"]:
            f.append("FLOATING: %d part(s) touch nothing (%s)" % (c["floating_count"], ", ".join(
                sorted({x["part"] for x in c["floating_parts"]})[:4])))
        big_seams = [s for s in c["seams"] if s["gap_m"] >= 0.005]
        if big_seams:
            f.append("SEAMS: %d gap(s) of 5-25 mm between parts, worst %.0f mm (%s / %s)" % (
                len(big_seams), big_seams[0]["gap_m"] * 1000, big_seams[0]["a"], big_seams[0]["b"]))
        if n["inverted_count"]:
            f.append("NORMALS: %d closed part(s) inside out" % n["inverted_count"])
        if v["hidden_triangles"] > max(200, 0.15 * r["triangles"]):
            f.append("HIDDEN: %d triangles never visible" % v["hidden_triangles"])
        p = r["penetration"]
        if p["pierce_count"]:
            f.append("PIERCE: %d part(s) pass through another (%s)" % (p["pierce_count"], ", ".join(
                sorted({"%s>%s" % (x["part"], x["through"]) for x in p["pierce"][:3]}))))
        uv = r["uv"]
        if uv.get("missing_images"):
            f.append("TEXTURE MISSING: " + ", ".join(uv["missing_images"]))
        if uv.get("no_uv_area_fraction", 0) > 0.01:
            f.append("NO UV on %.0f%% of the area" % (100 * uv["no_uv_area_fraction"]))
        if uv.get("degenerate_uv_area_fraction", 0) > 0.02:
            f.append("UV DEGENERATE on %.0f%% of the area (texture smears)" % (100 * uv["degenerate_uv_area_fraction"]))
        if uv.get("stretched_area_fraction", 0) > 0.05:
            f.append("UV STRETCH > 3:1 on %.0f%% of the area" % (100 * uv["stretched_area_fraction"]))
        dens = [m for m in uv.get("materials", []) if m.get("px_per_m_median")]
        low = [m["name"] for m in dens if m["px_per_m_median"] < 100]
        high = [m["name"] for m in dens if m["px_per_m_median"] > 4096]
        if low:
            f.append("TEXEL LOW (<100 px/m): " + ", ".join(low))
        if high:
            f.append("TEXEL HIGH (>4096 px/m, micro-tiling): " + ", ".join(high))
        if uv.get("materials_without_phys"):
            f.append("NO PHYS on material(s): " + ", ".join(uv["materials_without_phys"]))
        b = r["budget"]
        if b["over_hard"]:
            f.append("BUDGET: %d tris > hard max %d" % (r["triangles"], b["hard"]))
        elif b["over_target"]:
            f.append("BUDGET: %d tris > target %d" % (r["triangles"], b["target"]))
        if b["under_floor"]:
            f.append("UNDER-DETAILED: %d tris < %d floor" % (r["triangles"], b["floor"]))
        col = r["collision"]
        if col.get("missing"):
            f.append("COLLISION MISSING")
        else:
            if col.get("overshoot_m", 0) > 0.10:
                f.append("COLLISION BIGGER than the mesh by %.2f m" % col["overshoot_m"])
            if col.get("undershoot_m", 0) > 0.15:
                f.append("COLLISION SMALLER than the mesh by %.2f m" % col["undershoot_m"])
            if v.get("visible_surface_far_from_collision", 0) > 0.15:
                f.append("COLLISION GAPS: %.0f%% of the visible surface is > 5 cm from collision" % (
                    100 * v["visible_surface_far_from_collision"]))
            if col.get("volumes_far_count"):
                f.append("COLLISION OUTSIDE ART: %d volume(s) with corners > 15 cm from the mesh" % col["volumes_far_count"])
        for o in r.get("openables", []):
            bad = []
            if o.get("hinge_ok") is False:
                bad.append("pivot not on the hinge edge (%.0f mm in)" % (o["hinge_offset_m"] * 1000))
            if not o["closes_flush"]:
                bad.append("does not close flush (gap %.0f mm, overlap %.0f mm)" % (
                    (o.get("closed_gap_m") or 0) * 1000, o.get("closed_penetration_m", 0) * 1000))
            if o["swings_into_body"]:
                bad.append("passes through the body when ajar/open (%.0f mm)" % (
                    1000 * max(o.get("ajar_penetration_m", 0), o.get("open_penetration_m", 0))))
            # Structural doors and gates (not lootable) may open either way and keep their authored pose.
            if r.get("lootable") and not o["opens_outward"]:
                bad.append("opens inward/backward %s" % o["opens_toward"])
            if r.get("lootable") and not o["ajar_in_rule"]:
                bad.append("exported pose %.3g outside the ajar rule %s" % (o["exported_pose_value"], o["ajar_rule"][:2]))
            if bad:
                f.append("OPENABLE %s: %s" % (o["name"], "; ".join(bad)))
        bad_slots = [s["name"] for s in r.get("loot_slots", []) if not s["ok"]]
        if bad_slots:
            f.append("LOOT SLOT not inside: " + ", ".join(bad_slots))
        if r.get("lootable") and not r.get("lootable_open_ok", True):
            f.append("LOOTABLE NOT SLIGHTLY OPEN")
        sc = r["scale"]
        if not sc["sits_on_ground"]:
            f.append("PIVOT: lowest point at Z = %.3f m (should sit on Z = 0)" % sc["min_z"])
        if sc.get("size_out_of_range"):
            f.append("SCALE: " + "; ".join(sc["size_out_of_range"]))
        if sc.get("front_extra") is not None and not str(sc["front_extra"]).startswith("design -Y"):
            f.append("FRONT extra says " + str(sc["front_extra"]))
        if sc.get("openables_on_front") is False and r.get("lootable"):
            f.append("FRONT: doors/drawers are not on the -Y face")
        if sc.get("engine_toward") == "+Y":
            f.append("FRONT: the vehicle's engine/cab is at +Y (front should face -Y)")
        if entry.get("category") == "lighting":
            if not r.get("lights"):
                f.append("LIGHT MISSING: no LIGHT_n punctual light in the glb")
            if not r.get("emissive_materials"):
                f.append("LIGHT: no emissive bulb, diffuser or shade material")
        return f

    def main_blender(argv):
        import argparse
        ap = argparse.ArgumentParser()
        ap.add_argument("--catalog", required=True)
        ap.add_argument("--root", required=True)
        ap.add_argument("--out", required=True)
        ap.add_argument("--only", default="")
        ap.add_argument("--category", default="")
        ap.add_argument("--skip-render", action="store_true")
        ap.add_argument("--res", type=int, default=384)
        ap.add_argument("--grid", type=int, default=56)
        ap.add_argument("--tag", default="before")
        ap.add_argument("--data-tag", default="")
        args = ap.parse_args(argv)
        root_dir = Path(args.root).resolve()
        out = Path(args.out).resolve()
        (out / "data").mkdir(parents=True, exist_ok=True)
        cat = json.loads(Path(args.catalog).read_text())["props"]
        only = set(filter(None, args.only.split(",")))
        cats = set(filter(None, args.category.split(",")))
        for entry in cat:
            if only and entry["id"] not in only:
                continue
            if cats and entry["category"] not in cats:
                continue
            try:
                res = audit_prop(entry, root_dir, out, args)
            except Exception as e:  # keep going; the report names the failure
                import traceback
                traceback.print_exc()
                res = dict(id=entry["id"], category=entry["category"], error=repr(e))
            suffix = ("_" + args.data_tag) if args.data_tag else ""
            (out / "data" / (entry["id"] + suffix + ".json")).write_text(json.dumps(res, indent=1, default=str))
            log("DONE", entry["id"], res.get("check_seconds"), "|", " / ".join(res.get("flags", [res.get("error", "")]))[:400])


# ============================================================================================== sheets side
def _font(size):
    from PIL import ImageFont
    for name in ("arial.ttf", "segoeui.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except Exception:
            continue
    return ImageFont.load_default()


def _wrap(text, width_chars):
    out, line = [], ""
    for word in text.split(" "):
        if len(line) + len(word) + 1 > width_chars:
            out.append(line)
            line = word
        else:
            line = (line + " " + word).strip()
    if line:
        out.append(line)
    return out


VIEW_LABELS = [("front", "front (-Y)"), ("side", "left side (+X)"), ("back", "back (+Y)"),
               ("three_quarter", "front 3/4 (from -X)"), ("closeup", "close-up")]


def make_sheet(data, renders_dir, tag, dest, verdict=None, tile=384, fallback="before"):
    from PIL import Image, ImageDraw
    pid = data["id"]
    rd = renders_dir / pid
    paths = [rd / f"{tag}_{v}.png" for v, _ in VIEW_LABELS]
    if not all(p.exists() for p in paths) and fallback:
        tag = fallback + " (unchanged)"
        paths = [rd / f"{fallback}_{v}.png" for v, _ in VIEW_LABELS]
    if not all(p.exists() for p in paths):
        return None
    flags = data.get("flags", [])
    lines = []
    for f in flags[:9]:
        w = _wrap("- " + f, 150)
        lines += [w[0]] + ["  " + x for x in w[1:]]
    head = 64
    foot = 18 * max(1, len(lines)) + 16
    W, H = tile * 5, head + tile + 22 + foot
    img = Image.new("RGB", (W, H), (236, 234, 228))
    dr = ImageDraw.Draw(img)
    title = "%s  [%s]" % (pid, data.get("category"))
    if verdict:
        title += "  -  " + verdict
    dr.text((10, 8), title, fill=(20, 20, 20), font=_font(26))
    b = data.get("bounds", {}).get("size", [0, 0, 0])
    sub = "%d tris (target %s)   size %.2f x %.2f x %.2f m   parts %s   collision vols %s   %s" % (
        data.get("triangles", 0), data.get("budget", {}).get("target"), b[0], b[1], b[2], data.get("parts"),
        data.get("collision", {}).get("volumes"), tag)
    dr.text((10, 40), sub, fill=(70, 70, 70), font=_font(15))
    for i, p in enumerate(paths):
        im = Image.open(p).convert("RGB").resize((tile, tile))
        img.paste(im, (i * tile, head))
        lab = VIEW_LABELS[i][1]
        if VIEW_LABELS[i][0] == "closeup":
            lab += ": " + data.get("closeup", {}).get("reason", "")[:40]
        dr.text((i * tile + 6, head + tile + 3), lab, fill=(40, 40, 40), font=_font(14))
    y = head + tile + 24
    if not lines:
        lines = ["no automatic flags"]
    for ln in lines:
        dr.text((10, y), ln, fill=(140, 30, 20) if ln.startswith(("- ", "  ")) else (40, 90, 40), font=_font(14))
        y += 18
    dest.parent.mkdir(parents=True, exist_ok=True)
    img.save(dest, quality=86)
    return dest


def main_sheets(argv):
    import argparse
    from PIL import Image, ImageDraw
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd")
    ap.add_argument("--out", required=True)
    ap.add_argument("--renders", default="")
    ap.add_argument("--tag", default="before")
    ap.add_argument("--data-tag", default="")
    ap.add_argument("--verdicts", default="")
    ap.add_argument("--ids", default="")
    ap.add_argument("--before", default="before")
    ap.add_argument("--after", default="after")
    ap.add_argument("--after-data-tag", default="after")
    ap.add_argument("--tile", type=int, default=384)
    ap.add_argument("--dest", default="", help="where sheets/, OVERVIEW and before_after/ go (default --out)")
    args = ap.parse_args(argv)
    out = Path(args.out)
    dest = Path(args.dest) if args.dest else out
    renders = Path(args.renders) if args.renders else out / "renders"
    verdicts = json.loads(Path(args.verdicts).read_text()) if args.verdicts else {}
    suffix = ("_" + args.data_tag) if args.data_tag else ""
    if args.cmd == "sheets":
        datas = []
        for p in sorted((out / "data").glob("*.json")):
            if suffix and not p.stem.endswith(suffix):
                continue
            if not suffix and p.stem.endswith(("_after", "_before", "_trellis")):
                continue
            d = json.loads(p.read_text())
            datas.append(d)
            v = verdicts.get(d["id"], {}).get("verdict") if verdicts else None
            sub = "sheets" if args.tag == "before" else "sheets_" + args.tag
            make_sheet(d, renders, args.tag, dest / sub / d["category"] / (d["id"] + ".jpg"), v, args.tile)
        # Overview: the 3/4 view of every prop, grouped by category, with the verdict colour.
        datas.sort(key=lambda d: (d["category"], d["id"]))
        cols, tw = 10, 220
        rows = math.ceil(len(datas) / cols)
        img = Image.new("RGB", (cols * tw, rows * (tw + 34) + 50), (236, 234, 228))
        dr = ImageDraw.Draw(img)
        dr.text((10, 10), "SHARD/LINE prop library audit (%s): %d props" % (args.tag, len(datas)), fill=(20, 20, 20), font=_font(24))
        colour = {"OK": (60, 140, 70), "FIX": (220, 150, 30), "REBUILD": (190, 40, 30)}
        for i, d in enumerate(datas):
            r, c = divmod(i, cols)
            x, y = c * tw, 50 + r * (tw + 34)
            p = renders / d["id"] / f"{args.tag}_three_quarter.png"
            if not p.exists():
                p = renders / d["id"] / "before_three_quarter.png"
            if p.exists():
                img.paste(Image.open(p).convert("RGB").resize((tw - 6, tw - 6)), (x + 3, y + 3))
            v = verdicts.get(d["id"], {}).get("verdict", "")
            if v:
                dr.rectangle([x + 3, y + 3, x + tw - 4, y + 9], fill=colour.get(v, (120, 120, 120)))
            dr.text((x + 5, y + tw - 2), d["id"][:28], fill=(20, 20, 20), font=_font(13))
            dr.text((x + 5, y + tw + 14), "%s %s" % (d["category"], v), fill=(90, 90, 90), font=_font(11))
        img.save(dest / ("OVERVIEW.jpg" if args.tag == "before" else "OVERVIEW_%s.jpg" % args.tag), quality=85)
        # The automatic part of the report table.
        lines = ["| prop | category | tris | flags |", "|---|---|---|---|"]
        for d in datas:
            lines.append("| %s | %s | %s | %s |" % (d["id"], d["category"], d.get("triangles"),
                                                   "<br>".join(d.get("flags", [])) or "-"))
        (dest / ("audit_table_%s.md" % args.tag)).write_text("\n".join(lines) + "\n", encoding="utf8")
        print("sheets:", len(datas))
    elif args.cmd == "table":
        # Per-prop verdict table: the art lead's verdicts.json joined with the automatic flags before -> after.
        rank = {"REBUILD": 0, "FIX": 1, "OK": 2}
        changed = set(filter(None, args.ids.split(",")))

        def short(flags):
            return ", ".join(sorted({f.split(":")[0].replace("OPENABLE OPEN_", "OPEN_") for f in flags})) or "-"
        rows = {}
        for p in (out / "data").glob("*.json"):
            if p.stem.endswith(("_after", "_before", "_trellis")):
                continue
            d = json.loads(p.read_text())
            a = out / "data" / (p.stem + "_after.json")
            rows[d["id"]] = (d, json.loads(a.read_text()) if a.exists() else None)
        cats = {}
        for pid, (d, _) in rows.items():
            cats.setdefault(d["category"], []).append(pid)
        lines = ["# Prop audit: verdict per prop", "",
                 "Generated by `tools/prop_audit.py table` from `verdicts.json` (the art lead's verdicts on the state",
                 "before the fixes) and the automatic checks before and after. Worst first within each category.", ""]
        for cat in sorted(cats):
            lines += ["", "## " + cat, "",
                      "| prop | verdict | tris | problems (before) | what changed | automatic flags before -> after | sheets |",
                      "|---|---|---|---|---|---|---|"]
            for pid in sorted(cats[cat], key=lambda i: (rank.get(verdicts.get(i, {}).get("verdict"), 3), i)):
                d, a = rows[pid]
                v = verdicts.get(pid, {"verdict": "?", "problems": "", "action": "", "left": ""})
                tris = str(d.get("triangles"))
                if a and a.get("triangles") != d.get("triangles"):
                    tris += " -> %s" % a.get("triangles")
                action = v.get("action") or "-"
                if v.get("left"):
                    action += " **Open:** " + v["left"]
                sheet = "[sheet](sheets/%s/%s.jpg)" % (cat, pid)
                if pid in changed:
                    sheet += " / [before-after](before_after/%s.jpg)" % pid
                fa = short(a.get("flags", [])) if a else "(unchanged)"
                lines.append("| `%s` | **%s** | %s | %s | %s | %s -> %s | %s |" % (
                    pid, v["verdict"], tris, v.get("problems") or "-", action, short(d.get("flags", [])), fa, sheet))
        (dest / "PROPS_TABLE.md").write_text("\n".join(lines) + "\n", encoding="utf8")
        print("table:", len(rows))
    elif args.cmd == "compare":
        ids = [i for i in args.ids.split(",") if i]
        for pid in ids:
            rows = []
            for tag in (args.before, args.after):
                ps = [renders / pid / f"{tag}_{v}.png" for v, _ in VIEW_LABELS[:4]]
                if all(p.exists() for p in ps):
                    rows.append((tag, ps))
            if len(rows) < 2:
                print("skip", pid)
                continue
            t = args.tile
            img = Image.new("RGB", (t * 4 + 120, 2 * t + 50), (236, 234, 228))
            dr = ImageDraw.Draw(img)
            dr.text((10, 10), pid + ": before / after", fill=(20, 20, 20), font=_font(24))
            for r, (tag, ps) in enumerate(rows):
                dr.text((10, 50 + r * t + t // 2), tag, fill=(40, 40, 40), font=_font(20))
                for c, p in enumerate(ps):
                    img.paste(Image.open(p).convert("RGB").resize((t, t)), (120 + c * t, 50 + r * t))
            target = dest / "before_after" / (pid + ".jpg")
            target.parent.mkdir(parents=True, exist_ok=True)
            img.save(target, quality=86)
            print("compare", target)


if __name__ == "__main__":
    if IN_BLENDER:
        argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
        main_blender(argv)
    else:
        main_sheets(sys.argv[1:])
