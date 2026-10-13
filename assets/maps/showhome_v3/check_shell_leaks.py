"""Shell leak check on EXPORTED GLBs (playtest 2026-10-13: see-through cladding joints, corners, verges, stair well).

  blender -b --factory-startup -P assets/maps/showhome_v3/check_shell_leaks.py -- \
      --glb game/assets/maps/showhome_v3/houses.glb --collision game/assets/maps/showhome_v3/collision.json \
      [--select REGEX] [--exclude REGEX] [--out report.json] [--orient REGEX] [--quick]

Two checks, both on what the game actually loads (the game culls back faces, so a one-sided face seen from behind
is a hole):

1. LEAKS. Wherever the collision says a surface is solid and a camera can stand in front of it, a ray from that air
   into the solid must meet a FRONT-facing visual triangle before it leaves the solid (the union of the solid volumes
   it passes through). A ray that gets through means a see-through slit: a cladding joint with nothing behind it, a
   corner that does not close, an open roof verge, a slab edge cut without a face. Samples run on scanlines over every
   exposed face of the selected volumes (4 mm along the line, both directions, plus 45-degree rays), so slits a few
   millimetres wide are found. "A camera can stand there" is a flood fill of the air from outside the selection's box
   (lofts and wall voids are sealed off), so faces nobody can see are not counted. Rays that cross less than 5 cm
   of solid (--depth) only graze an edge (a printed corner rounded inside its square collision) and are not counted.
2. ORIENTATION (--orient REGEX of visual object names): after welding at 0.5 mm, two triangles that share an edge
   must run it in opposite directions. A same-direction pair is a flipped face: seen from its outside it is culled
   (the gutters that showed only as a line from above).

Exit code 0 always; the JSON report and the printed summary carry the counts (`leak_rays`, `orientation_conflicts`).
"""
import json
import math
import re
import sys
import time
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

DEFAULT_SELECT = (r'(Wall_|PartyWall|Gable_Loft|PartyGable_Loft|ClosedGable|GroundSlab|UpperSlab|CeilingSlab|Roof_'
                  r'|GF_P|UF_Rear|UF_Corridor|UF_P2|UF_Bath|UF_Beds|UF_Ensuite|Chimney|Garage(Wall|Floor|Roof)'
                  r'|PartyWall_)')
SOLID_SKIP_PHYS = {'glass', 'foliage_dense', 'foliage_thin', 'fabric'}
SHIFT = np.zeros(3)


def parse():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    out = dict(glb=[], collision=[], select=DEFAULT_SELECT, exclude=None, out=None, orient=None, quick=False,
               voxel=.1, min_z=0.0, spacing=.25, step=.004, ostep=.010, start=.25, tol=.004, depth=.05, offset=(0.0, 0.0, 0.0))
    i = 0
    while i < len(a):
        k = a[i]
        if k in ('--glb', '--collision'):
            out[k[2:]].append(a[i + 1]); i += 2
        elif k in ('--select', '--exclude', '--out', '--orient'):
            out[k[2:]] = a[i + 1]; i += 2
        elif k in ('--voxel', '--min-z', '--spacing', '--step', '--ostep', '--start', '--tol', '--depth'):
            out[k[2:].replace('-', '_')] = float(a[i + 1]); i += 2
        elif k == '--offset':
            out['offset'] = tuple(float(v) for v in a[i + 1].split(',')); i += 2
        elif k == '--quick':
            out['quick'] = True; i += 1
        else:
            raise SystemExit('unknown argument ' + k)
    if out['quick']:
        out.update(step=.006, ostep=.02, spacing=.4)
    return out


# ------------------------------------------------------------------------------------------------ visuals
def load_visuals(paths):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for p in paths:
        bpy.ops.import_scene.gltf(filepath=str(p))
    objs = [o for o in bpy.context.scene.objects if o.type == 'MESH' and not o.name.startswith('COL_')]
    V, T, F, OB = [], [], [], []
    for oi, o in enumerate(objs):
        me = o.data
        n = len(me.vertices)
        if not n:
            continue
        co = np.empty(n * 3, np.float64)
        me.vertices.foreach_get('co', co)
        M = np.array(o.matrix_world, np.float64)
        co = co.reshape(-1, 3) @ M[:3, :3].T + M[:3, 3]
        me.calc_loop_triangles()
        nt = len(me.loop_triangles)
        tri = np.empty(nt * 3, np.int64)
        me.loop_triangles.foreach_get('vertices', tri)
        tri = tri.reshape(-1, 3)
        if np.linalg.det(M[:3, :3]) < 0:
            tri = tri[:, ::-1]
        mi = np.empty(nt, np.int64)
        me.loop_triangles.foreach_get('material_index', mi)
        flag = []
        for slot in o.material_slots:
            m = slot.material
            name = (m.name if m else '').lower()
            transparent = 'glass' in name or 'frost' in name
            if m and not transparent and m.node_tree:
                p = next((nd for nd in m.node_tree.nodes if nd.type == 'BSDF_PRINCIPLED'), None)
                if p is not None and not p.inputs['Alpha'].is_linked and p.inputs['Alpha'].default_value < .99:
                    transparent = True
            flag.append(2 if transparent else (1 if m and not m.use_backface_culling else 0))
        flags = np.array([flag[i] if i < len(flag) else 0 for i in mi], np.int8) if flag else np.zeros(nt, np.int8)
        base = sum(len(v) for v in V)
        V.append(co)
        T.append(tri + base)
        F.append(flags)
        OB.append(np.full(nt, oi, np.int32))
    V = np.concatenate(V)
    T = np.concatenate(T)
    # mathutils works in single precision: map coordinates hundreds of metres from the origin, a step past a
    # triangle could land on it again. The tree is built about the scene's centre (SHIFT) instead.
    global SHIFT
    SHIFT = (V.min(0) + V.max(0)) / 2
    bvh = BVHTree.FromPolygons([tuple(v) for v in V - SHIFT], [tuple(t) for t in T], all_triangles=True, epsilon=0.0)
    return objs, V, T, np.concatenate(F), np.concatenate(OB), bvh


# ------------------------------------------------------------------------------------------------ collision
class Vol:
    __slots__ = ('name', 'phys', 'kind', 'N', 'D', 'lo', 'hi', 'verts', 'solid')

    def __init__(s, r, off):
        s.name, s.phys, s.kind = r['name'], r['phys'], r['kind']
        pl = np.array(r['planes'], np.float64)
        s.N = pl[:, :3]
        s.D = pl[:, 3] + s.N @ np.array(off)
        s.verts = np.array(r['vertices'], np.float64) + np.array(off)
        s.lo = s.verts.min(0)
        s.hi = s.verts.max(0)
        s.solid = s.kind == 'solid' and s.phys not in SOLID_SKIP_PHYS

    def contains(s, p, eps=1e-4):
        return bool(np.all(s.N @ p <= s.D + eps))

    def exit_t(s, o, d):
        nd = s.N @ d
        no = s.N @ o
        m = nd > 1e-9
        if not m.any():
            return math.inf
        return float(np.min((s.D[m] - no[m]) / nd[m]))


class Grid:
    """AABB hash of the solid volumes (2 m cells) for point-in-solid queries."""

    def __init__(s, vols, cell=2.0):
        s.cell = cell
        s.map = {}
        for v in vols:
            a = np.floor(v.lo / cell).astype(int)
            b = np.floor(v.hi / cell).astype(int)
            for i in range(a[0], b[0] + 1):
                for j in range(a[1], b[1] + 1):
                    for k in range(a[2], b[2] + 1):
                        s.map.setdefault((i, j, k), []).append(v)

    def containing(s, p, eps=1e-4, skip=None):
        key = tuple(np.floor(p / s.cell).astype(int))
        return [v for v in s.map.get(key, ()) if v is not skip and np.all(v.lo - 1e-3 <= p) and np.all(p <= v.hi + 1e-3)
                and v.contains(p, eps)]


def faces_of(v):
    """(normal, polygon in 3D ordered) for each plane that carries at least three of the volume's vertices."""
    out = []
    for n, d in zip(v.N, v.D):
        on = v.verts[np.abs(v.verts @ n - d) < 3e-4]
        if len(on) < 3:
            continue
        on = np.unique(np.round(on, 5), axis=0)
        if len(on) < 3:
            continue
        t1 = np.cross([0, 0, 1.0], n)
        if np.linalg.norm(t1) < .3:
            t1 = np.cross(n, [1.0, 0, 0])
            t1 = np.cross(t1, n)
        t1 /= np.linalg.norm(t1)
        t2 = np.cross(n, t1)
        c = on.mean(0)
        ang = np.arctan2((on - c) @ t2, (on - c) @ t1)
        poly = on[np.argsort(ang)]
        out.append((n.copy(), float(d), poly, t1, t2))
    return out


def scan_points(poly, n, t1, t2, spacing, step, inset=.0015):
    """Points on two families of scanlines inside the convex polygon (inset), with the line direction."""
    c = poly.mean(0)
    P = np.stack([(poly - c) @ t1, (poly - c) @ t2], 1)
    E = []
    k = len(P)
    area = sum(P[i, 0] * P[(i + 1) % k, 1] - P[(i + 1) % k, 0] * P[i, 1] for i in range(k))
    sgn = 1.0 if area > 0 else -1.0
    for i in range(k):
        a, b = P[i], P[(i + 1) % k]
        e = b - a
        L = np.hypot(*e)
        if L < 1e-9:
            continue
        nrm = sgn * np.array([e[1], -e[0]]) / L          # outward in 2D
        E.append((nrm, float(nrm @ a) - inset))
    lo, hi = P.min(0), P.max(0)
    pts = []
    for axis in (0, 1):
        other = 1 - axis
        lines = np.arange(lo[other] + spacing / 2, hi[other], spacing)
        if not len(lines):
            lines = np.array([(lo[other] + hi[other]) / 2])
        along = np.arange(lo[axis] + step / 2, hi[axis], step)
        if not len(along):
            continue
        g = np.empty((len(lines) * len(along), 2))
        g[:, axis] = np.tile(along, len(lines))
        g[:, other] = np.repeat(lines, len(along))
        ok = np.ones(len(g), bool)
        for nrm, d in E:
            ok &= g @ nrm <= d
        g = g[ok]
        pts.append(c + g[:, :1] * t1 + g[:, 1:] * t2)
    return np.concatenate(pts) if pts else np.zeros((0, 3))


# ------------------------------------------------------------------------------------------------ air
def reachable_air(vols, lo, hi, vox, min_z=None):
    shape = np.ceil((hi - lo) / vox).astype(int) + 1
    solid = np.zeros(shape, bool)
    if min_z is not None:                                  # nobody looks from under the ground
        solid[:, :, :max(0, int(np.floor((min_z - lo[2]) / vox)))] = True
    for v in vols:
        if not v.solid or np.any(v.hi < lo) or np.any(v.lo > hi):
            continue
        a = np.clip(np.floor((v.lo - vox - lo) / vox).astype(int), 0, shape - 1)
        b = np.clip(np.ceil((v.hi + vox - lo) / vox).astype(int), 0, shape - 1)
        xs = lo[0] + (np.arange(a[0], b[0] + 1) + .5) * vox
        ys = lo[1] + (np.arange(a[1], b[1] + 1) + .5) * vox
        zs = lo[2] + (np.arange(a[2], b[2] + 1) + .5) * vox
        X, Y, Z = np.meshgrid(xs, ys, zs, indexing='ij')
        P = np.stack([X, Y, Z], -1)
        # Solids grow by 3/4 of a voxel so two volumes that only touch (a wall top under a roof slab) never leave a
        # one-voxel crack for the flood to leak through into a sealed loft.
        inside = np.all(P @ v.N.T <= v.D + .75 * vox, axis=-1)
        solid[a[0]:b[0] + 1, a[1]:b[1] + 1, a[2]:b[2] + 1] |= inside
    air = np.zeros(shape, bool)
    free = ~solid
    air[0, :, :] = free[0, :, :]; air[-1, :, :] = free[-1, :, :]
    air[:, 0, :] = free[:, 0, :]; air[:, -1, :] = free[:, -1, :]
    air[:, :, -1] = free[:, :, -1]
    while True:
        grow = air.copy()
        grow[1:] |= air[:-1]; grow[:-1] |= air[1:]
        grow[:, 1:] |= air[:, :-1]; grow[:, :-1] |= air[:, 1:]
        grow[:, :, 1:] |= air[:, :, :-1]; grow[:, :, :-1] |= air[:, :, 1:]
        grow &= free
        if grow.sum() == air.sum():
            return air
        air = grow


def clusters(vols, gap=1.5):
    """Groups of volumes whose boxes come within `gap` of each other (one house each, in practice)."""
    groups = []
    for v in vols:
        hit = [k for k, g in enumerate(groups) if np.all(v.lo - gap <= g[1]) and np.all(g[0] <= v.hi + gap)]
        lo, hi, members = v.lo.copy(), v.hi.copy(), [v]
        for k in hit:
            g = groups[k]
            lo = np.minimum(lo, g[0]); hi = np.maximum(hi, g[1]); members += g[2]
        groups = [g for k, g in enumerate(groups) if k not in hit] + [[lo, hi, members]]
    return groups


# ------------------------------------------------------------------------------------------------ checks
def inside_any(cands, P, eps=1e-4):
    """Mask of the points inside any of the candidate volumes, and the index of one such volume (-1: none)."""
    hit = np.full(len(P), -1, np.int64)
    for k, w in enumerate(cands):
        box = np.all((P >= w.lo - 1e-3) & (P <= w.hi + 1e-3), axis=1)
        if not box.any():
            continue
        idx = np.where(box & (hit < 0))[0]
        if not len(idx):
            continue
        ins = np.all(P[idx] @ w.N.T <= w.D + eps, axis=1)
        hit[idx[ins]] = k
    return hit >= 0, hit


def exit_ts(w, O, d):
    nd = w.N @ d
    m = nd > 1e-9
    if not m.any():
        return np.full(len(O), np.inf)
    return np.min((w.D[m][None, :] - O @ w.N[m].T) / nd[m][None, :], axis=1)


def leak_check(cfg, vols, bvh, flags):
    solid = [v for v in vols if v.solid]
    sel = re.compile(cfg['select'])
    exc = re.compile(cfg['exclude']) if cfg['exclude'] else None
    chosen = [v for v in solid if sel.search(v.name) and not (exc and exc.search(v.name))]
    report = dict(volumes_checked=len(chosen), rays=0, leak_rays=0, faces=[], groups=[])
    S, tol = cfg['start'], cfg['tol']

    def first_front(o, d, far):
        t = 0.0
        o = Vector(o - SHIFT)
        dv = Vector(d)
        for _ in range(96):
            loc, n, i, dist = bvh.ray_cast(o, dv, far - t)
            if loc is None:
                return math.inf
            t += dist
            f = flags[i]
            if f != 2 and (f == 1 or n.dot(dv) < 0):
                return t
            o = loc + dv * 2e-4                       # 0.2 mm past the face just found
            t += 2e-4
        return math.inf

    def union_exit(v, cands, O, d):
        """Per ray: where it leaves the union of solids it enters through v's face."""
        t = exit_ts(v, O, d)
        done = np.zeros(len(O), bool)
        for _ in range(24):
            P = O + d[None, :] * (t + 2e-3)[:, None]
            ins, which = inside_any(cands, P)
            ins &= ~done
            if not ins.any():
                break
            for k in np.unique(which[ins]):
                m = ins & (which == k)
                t[m] = np.maximum(t[m], exit_ts(cands[k], O[m], d))
            done |= ~ins
        return t

    for lo, hi, members in clusters(chosen):
        t0 = time.time()
        glo, ghi = lo - 1.6, hi + 1.6
        air = reachable_air(solid, glo, ghi, cfg['voxel'], cfg['min_z'])
        shape = np.array(air.shape)

        def is_air(P):
            ix = np.floor((P - glo) / cfg['voxel']).astype(int)
            out = np.any(ix < 0, 1) | np.any(ix >= shape, 1)
            ix = np.clip(ix, 0, shape - 1)
            return out | air[ix[:, 0], ix[:, 1], ix[:, 2]]

        g_rays = g_leaks = 0
        for v in members:
            near = [w for w in solid if np.all(w.lo <= v.hi + S + 3.0) and np.all(v.lo - S - 3.0 <= w.hi)]
            others = [w for w in near if w is not v]
            for fi, (n, d, poly, t1, t2) in enumerate(faces_of(v)):
                dirs = [(-n, cfg['step'])]
                s2 = math.sqrt(.5)
                for t in (t1, -t1, t2, -t2):
                    dirs.append(((-n + t) * s2, cfg['ostep']))
                leaks = []
                rays = 0
                for d, step in dirs:
                    P = scan_points(poly, n, t1, t2, cfg['spacing'], step)
                    if not len(P):
                        continue
                    O = P - d[None, :] * S
                    keep = is_air(O)
                    keep &= ~inside_any(near, O)[0]
                    keep &= ~inside_any(others, P + n[None, :] * .003)[0]     # buried under another solid
                    P, O = P[keep], O[keep]
                    if not len(P):
                        continue
                    TX = union_exit(v, near, O, d)
                    rays += len(P)
                    for p, o, tx in zip(P, O, TX):
                        if tx - S < cfg['depth']:
                            continue        # grazes an edge (a rounded corner inside a square volume), not a slit
                        th = first_front(o, d, tx + 2.0)
                        if th > tx + tol:
                            leaks.append([round(float(x), 4) for x in p])
                report['rays'] += rays
                g_rays += rays
                if leaks:
                    L = np.array(leaks)
                    g_leaks += len(leaks)
                    report['leak_rays'] += len(leaks)
                    report['faces'].append(dict(volume=v.name, face=fi, normal=[round(float(x), 3) for x in n],
                                                leak_rays=len(leaks), rays=rays, box_min=L.min(0).round(3).tolist(),
                                                box_max=L.max(0).round(3).tolist(), sample=leaks[:: max(1, len(leaks) // 12)][:12]))
        report['groups'].append(dict(box_min=lo.round(2).tolist(), box_max=hi.round(2).tolist(), volumes=len(members),
                                     rays=g_rays, leak_rays=g_leaks, seconds=round(time.time() - t0, 1)))
        print('LEAK_GROUP', lo.round(1).tolist(), hi.round(1).tolist(), 'volumes', len(members), 'rays', g_rays,
              'leaks', g_leaks, '%.1fs' % (time.time() - t0), flush=True)
    report['faces'].sort(key=lambda f: -f['leak_rays'])
    return report


def orientation_check(objs, pattern):
    rx = re.compile(pattern)
    out = dict(objects=0, conflicts=0, worst=[])
    for o in objs:
        if not rx.search(o.name):
            continue
        me = o.data
        n = len(me.vertices)
        if not n:
            continue
        out['objects'] += 1
        co = np.empty(n * 3)
        me.vertices.foreach_get('co', co)
        M = np.array(o.matrix_world)
        co = co.reshape(-1, 3) @ M[:3, :3].T + M[:3, 3]
        key = np.round(co / 5e-4).astype(np.int64)
        _, wid = np.unique(key, axis=0, return_inverse=True)
        wid = wid.reshape(-1)
        me.calc_loop_triangles()
        tri = np.empty(len(me.loop_triangles) * 3, np.int64)
        me.loop_triangles.foreach_get('vertices', tri)
        tri = wid[tri.reshape(-1, 3)]
        if np.linalg.det(M[:3, :3]) < 0:
            tri = tri[:, ::-1]
        a = np.concatenate([tri[:, 0], tri[:, 1], tri[:, 2]])
        b = np.concatenate([tri[:, 1], tri[:, 2], tri[:, 0]])
        keep = a != b
        a, b = a[keep], b[keep]
        lo, hi = np.minimum(a, b), np.maximum(a, b)
        fwd = (a < b).astype(np.int64)
        ek = lo * (wid.max() + 1) + hi
        order = np.argsort(ek)
        ek, fwd = ek[order], fwd[order]
        uniq, start, count = np.unique(ek, return_index=True, return_counts=True)
        two = count == 2
        s = start[two]
        same = fwd[s] == fwd[s + 1]
        c = int(same.sum())
        if c:
            bad = uniq[two][same]
            pts = co[[np.where(wid == int(e // (wid.max() + 1)))[0][0] for e in bad[:200:20]]]
            out['conflicts'] += c
            out['worst'].append(dict(object=o.name, conflicts=c, edges=int(two.sum()),
                                     sample=[[round(float(x), 3) for x in p] for p in pts]))
    out['worst'].sort(key=lambda r: -r['conflicts'])
    return out


def main():
    cfg = parse()
    t0 = time.time()
    objs, V, T, flags, OB, bvh = load_visuals(cfg['glb'])
    print('VISUALS', len(objs), 'objects', len(T), 'triangles', '%.1fs' % (time.time() - t0), flush=True)
    vols = []
    for p in cfg['collision']:
        vols += [Vol(r, cfg['offset']) for r in json.loads(Path(p).read_text(encoding='utf8'))['volumes']]
    report = dict(glb=cfg['glb'], collision=cfg['collision'], select=cfg['select'], exclude=cfg['exclude'],
                  sampling=dict(spacing_m=cfg['spacing'], step_m=cfg['step'], oblique_step_m=cfg['ostep'],
                                start_m=cfg['start'], tolerance_m=cfg['tol'], min_depth_m=cfg['depth'],
                                voxel_m=cfg['voxel']))
    report['leaks'] = leak_check(cfg, vols, bvh, flags)
    if cfg['orient']:
        report['orientation'] = orientation_check(objs, cfg['orient'])
    L = report['leaks']
    print('LEAK_SUMMARY volumes %d rays %d leak_rays %d' % (L['volumes_checked'], L['rays'], L['leak_rays']), flush=True)
    for f in L['faces'][:40]:
        print('  LEAK %5d/%-6d %s face %d n=%s box %s..%s' % (f['leak_rays'], f['rays'], f['volume'], f['face'],
                                                             f['normal'], f['box_min'], f['box_max']), flush=True)
    if cfg['orient']:
        O = report['orientation']
        print('ORIENTATION objects %d conflicts %d' % (O['objects'], O['conflicts']), flush=True)
        for w in O['worst'][:25]:
            print('  FLIP %5d/%-6d %s %s' % (w['conflicts'], w['edges'], w['object'], w['sample'][:2]), flush=True)
    if cfg['out']:
        Path(cfg['out']).parent.mkdir(parents=True, exist_ok=True)
        Path(cfg['out']).write_text(json.dumps(report, indent=1), encoding='utf8')
    print('CHECK_DONE %.1fs' % (time.time() - t0), flush=True)


if __name__ == '__main__':
    main()
