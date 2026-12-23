"""Blender 5.2 -b --factory-startup -P assets/maps/harbour_front/audit.py -- <layout folder> [out.json]

Compares what a player bumps into with what the map draws. The layout folder comes from the art crate's
`export_the_layout`; the models are read from game/assets/maps/harbour_front. It lists
  air:   the sides of a brush, where a player or a shot can reach them, with nothing drawn close behind;
  ghost: drawn surfaces, at a height a player reaches over a floor, with nothing solid close to them.
Design frame: x east, y north, z up, metres."""
import json
import sys
from collections import defaultdict
from pathlib import Path
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

ROOT = Path(__file__).resolve().parents[3]
args = sys.argv[sys.argv.index('--')+1:]
D = Path(args[0])
L = json.loads((D/'harbour_layout.json').read_text())
raw = np.fromfile(D/'harbour_drawn.bin', '<f4').reshape(-1, 3, 3)
SKIP = {'Water', 'Glow'}
tris = [raw[p['from']:p['from']+p['count']] for p in L['drawn'] if p['paint'] not in SKIP]
MODELS = ['berth_one', 'cold_chain', 'cranes', 'ship', 'trucks']
MOVING = ('Yard', 'West', 'QuayTrolley', 'Trailer', 'Tractor', 'Spreader', 'Chassis', 'Lorry')
for name in MODELS:
    f = ROOT/f'game/assets/maps/harbour_front/{name}.glb'
    if not f.exists():
        continue
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(f))
    for ob in bpy.context.scene.objects:
        if ob.type != 'MESH' or (name == 'cranes' and not ob.name.startswith('QuayFrame')) or name == 'trucks':
            continue
        me = ob.data
        me.calc_loop_triangles()
        v = np.empty(len(me.vertices)*3, 'f')
        me.vertices.foreach_get('co', v)
        m = np.array(ob.matrix_world, 'f')
        if name == 'cranes':                 # the game stands the mesh itself, wherever the file keeps it
            m[:3, 3] = 0
        v = v.reshape(-1, 3)@m[:3, :3].T+m[:3, 3]
        i = np.empty(len(me.loop_triangles)*3, 'i')
        me.loop_triangles.foreach_get('vertices', i)
        spots = [(0, 0)] if name != 'cranes' else [(x, 0) for x in L.get('sts_x', (161.6, 214.4))]
        for dx, dy in spots:
            tris.append(v[i].reshape(-1, 3, 3)+np.array((dx, dy, 0), 'f'))
        print(name, ob.name, len(me.loop_triangles))
# the fittings, each where the layout stands it
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=str(ROOT/'game/assets/maps/harbour_front/fittings.glb'))
bpy.context.view_layer.update()
shape = {}
for ob in bpy.context.scene.objects:
    if ob.type != 'MESH' or ob.parent is not None and ob.parent.type == 'MESH':
        continue
    got = []
    for o in [ob, *ob.children]:
        o.data.calc_loop_triangles()
        v = np.empty(len(o.data.vertices)*3, 'f')
        o.data.vertices.foreach_get('co', v)
        m = np.array(o.matrix_world, 'f')
        v = v.reshape(-1, 3)@m[:3, :3].T+m[:3, 3]
        i = np.empty(len(o.data.loop_triangles)*3, 'i')
        o.data.loop_triangles.foreach_get('vertices', i)
        got.append(v[i].reshape(-1, 3, 3))
    shape[ob.name] = np.concatenate(got)
for p in L['pieces']:
    if not p['role'].startswith('Fit('):
        continue
    kind, turn = p['role'][4:-1].split(', ')
    a, b = np.array(p['min']), np.array(p['max'])
    k = int(turn) % 4
    c, s = (1, 0, -1, 0)[k], (0, 1, 0, -1)[k]
    v = shape[kind] @ np.array(((c, s, 0), (-s, c, 0), (0, 0, 1)), 'f')
    tris.append((v+np.array(((a[0]+b[0])/2, (a[1]+b[1])/2, a[2]))).astype('f'))
T = np.concatenate(tris)
print(len(T), 'triangles drawn')
V = T.reshape(-1, 3)
drawn = BVHTree.FromPolygons(V.tolist(), np.arange(len(V)).reshape(-1, 3).tolist())

B = L['brushes']
lo = np.array([b['min'] for b in B])
hi = np.array([b['max'] for b in B])
CELL = 4.
grid = defaultdict(list)
for i in range(len(B)):
    a, b = np.floor(lo[i, :2]/CELL).astype(int), np.floor(hi[i, :2]/CELL).astype(int)
    for x in range(a[0], b[0]+1):
        for y in range(a[1], b[1]+1):
            grid[x, y].append(i)


def inside(p, pad=0., but=-1, solid=False):
    """The brushes that hold p, grown by pad."""
    for i in grid.get((int(p[0]//CELL), int(p[1]//CELL)), ()):
        if i == but or solid and B[i]['kind'] == 'PlayerClip':
            continue
        if (p >= lo[i]-pad).all() and (p <= hi[i]+pad).all():
            if all(n[0]*p[0]+n[1]*p[1]+n[2]*p[2] <= d+pad for n, d in B[i]['planes']):
                return True
    return False


roles = {}
for p in L['pieces']:
    roles[tuple(round(c, 2) for c in p['min']+p['max'])] = p['role']


def role(i):
    return roles.get(tuple(round(float(c), 2) for c in [*lo[i], *hi[i]]), B[i]['look']+'/'+B[i]['kind'])


floors = [i for i in range(len(B)) if B[i]['kind'] == 'Solid']


def floor_under(p, down):
    """How far below p the nearest solid top is, up to `down`."""
    for k in range(int(down/.2)+1):
        if inside(p-np.array((0, 0, .2*k)), solid=True):
            return .2*k
    return None


# ---- air
air = []
for i in range(len(B)):
    size = hi[i]-lo[i]
    if hi[i][2] < .1 or size.max() > 60 and B[i]['kind'] == 'PlayerClip':
        continue
    bad = total = 0
    worst = []
    for ax in (0, 1, 2):
        for s in (-1, 1):
            if ax == 2 and s < 0:
                continue
            u, v = [k for k in range(3) if k != ax]
            nu, nv = [max(1, min(24, int(round(size[k]/.45)))) for k in (u, v)]
            for a in range(nu):
                for b in range(nv):
                    p = np.zeros(3)
                    p[ax] = hi[i][ax] if s > 0 else lo[i][ax]
                    p[u] = lo[i][u]+size[u]*(a+.5)/nu
                    p[v] = lo[i][v]+size[v]*(b+.5)/nv
                    d = np.zeros(3)
                    d[ax] = -s
                    if B[i]['planes'].__len__() > 6:            # a slope: start on its real surface
                        t0 = 0.
                        for n, dist in B[i]['planes']:
                            nd = float(np.dot(n, d))
                            if nd < -1e-5:
                                t0 = max(t0, (dist-float(np.dot(n, p)))/nd)
                        if t0 > size[ax]:
                            continue
                        p = p+d*t0
                        if not all(np.dot(n, p) <= dist+.02 for n, dist in B[i]['planes']):
                            continue
                    out = p-d*.06
                    if out[2] < 0 or inside(out):
                        continue
                    drop = floor_under(out, 2.4)
                    if drop is None:
                        continue
                    total += 1
                    # close to anything drawn is right enough
                    if drawn.find_nearest(Vector(p), .22)[0] is None:
                        bad += 1
                        worst.append(p)
    if bad >= 3 and bad > .12*total:
        c = np.mean(worst, 0)
        air.append(dict(role=role(i), kind=B[i]['kind'], bad=bad, of=total, at=[round(float(x), 1) for x in c],
                        lo=[round(float(x), 2) for x in lo[i]], hi=[round(float(x), 2) for x in hi[i]]))
air.sort(key=lambda a: -a['bad'])

# ---- ghost
ghost = defaultdict(lambda: [0, np.zeros(3), 9., 0.])
rng = np.random.default_rng(1)
area = np.linalg.norm(np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0]), axis=1)/2
site = (T[:, :, 0].min(1) > -16) & (T[:, :, 0].max(1) < 292) & (T[:, :, 1].min(1) > -85) & (T[:, :, 1].max(1) < 97) & (area > .004)
idx = np.nonzero(site)[0]
n = np.random.default_rng(2).poisson(np.minimum(area[idx]*3., 40))
pick = np.repeat(idx, n)
r1, r2 = rng.random(len(pick))**.5, rng.random(len(pick))
P = T[pick, 0]*(1-r1)[:, None]+T[pick, 1]*(r1*(1-r2))[:, None]+T[pick, 2]*(r1*r2)[:, None]
print(len(P), 'points on what is drawn')
for p in P:
    if inside(p, .28):
        continue
    f = floor_under(p, 1.9)
    if f is None or f < .35:
        continue
    key = tuple(np.floor(p/1.5).astype(int))
    g = ghost[key]
    g[0] += 1
    g[1] += p
    g[2], g[3] = min(g[2], f), max(g[3], f)
gh = sorted(([g[0], [round(float(x), 1) for x in g[1]/g[0]], round(g[2], 1), round(g[3], 1)] for g in ghost.values() if g[0] >= 4), key=lambda g: -g[0])

out = Path(args[1]) if len(args) > 1 else D/'audit.json'
out.write_text(json.dumps(dict(air=air, ghost=gh)))
by = defaultdict(lambda: [0, 0, []])
for a in air:
    k = by[a['role'].split('(')[0]+('('+a['role'].split('(')[1] if '(' in a['role'] else '')]
    k[0] += 1
    k[1] += a['bad']
    k[2].append((a['at'], f"{a['bad']}/{a['of']}"))
print('AIR', len(air))
for r, (n, b, ex) in sorted(by.items(), key=lambda k: -k[1][1]):
    print(f'  {r:34} {n:3} brushes {b:5}', ex[:3])
print('GHOST', len(gh))
for g in gh[:60]:
    print('  ', g)
