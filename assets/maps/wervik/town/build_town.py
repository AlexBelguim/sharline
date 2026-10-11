"""WERVIK TOWN (phase B, round 1): build the centre slice of the real town from plan.json (Blender, headless).

  python -I assets/maps/wervik/town/plan_town.py          # the plan (system Python)
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup \
      -P assets/maps/wervik/town/build_town.py -- [--render] [--samples 24] [--views a,b] [--save]

Every building the slice touches is built from its real (simplified) GRB footprint with the Wervik facade kit:
  - street facades: kit wall bays (windows, doors, blank modules) per storey, scaled to the facade's exact length
    (world UVs keep the brick bond true), window and door inserts, a cornice under eaves; open shops get the kit's
    shop front with the door hanging open and a furnished ground-floor room behind it;
  - every other wall (yards, row ends, the parts of party walls above a lower neighbour): plain brick following
    the roof line, dark windows on yard walls;
  - the roof: 45 degree slopes from the eaves along the main street edge, up to the rise the DSM gives (a flat
    top once reached), slate or pantile by the orthophoto colour; flat roofs where the DSM is flat;
  - three LODs per 40 m cell: LOD0 (the kit, to 75 m), LOD1 (one vertex-coloured mesh: walls, windows, cornice
    bands, roofs, to 240 m), LOD2 (walls and roofs only); backdrop buildings outside the slice get LOD1 and LOD2.
The landmarks (landmarks.py): the town hall, the church with its belfry stair, the road bridge, the quay turret.
The ground: setts streets, footpaths with granite kerbs along every facade, the squares' slabs, lawns, Steenakker's
gravel beds, the quay with its wall, ladders and mooring bollards, the river (wade-able, never crossable), garden
walls sealing the yards, the far ground round the slice.

Writes assets/maps/wervik/town/out/: houses_lod0.glb, houses_lod1.glb, houses_lod2.glb, landmarks.glb,
ground.glb, collision.json (convex volumes), terrain.json + terrain.bin (the walkable height field),
placements.json (catalog props, spawns, the Border Post extract), layout.json (the report and budget numbers);
with --render, the map card (thumbnail.png) and the reference views in _preview/.
"""
import json
import math
import sys
import time
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / 'kit' / '_src'))
sys.path.insert(0, str(HERE.parent / 'test_map'))
import kit_common as K  # noqa: E402
import kit_pieces as KP  # noqa: E402
import assemble as A  # noqa: E402
import build_test_map as TM  # noqa: E402  (stable hash, open shop fronts, compact JSON, GLB image externalising)
import town_geom as TG  # noqa: E402

C = K.C
ROOT = K.ROOT
OUT = HERE / 'out'
PREVIEW = HERE / '_preview'
CATALOG = ROOT / 'game/assets/props/catalog.json'
PLAN = json.loads((OUT / 'plan.json').read_text(encoding='utf-8'))
MAP_ID = PLAN['map_id']
G = K.G
CEIL = PLAN['ceiling']
LOD_CELL = 40.0
LOD0_END, LOD1_END = 75.0, 240.0
SKIRT = .6
TILE = 40.0

# ------------------------------------------------------------------------------------------------ terrain
TER = PLAN['terrain']
TZ = np.frombuffer((OUT / TER['file']).read_bytes(), '<f4').reshape(TER['ny'], TER['nx']).astype(float)
FAR = PLAN['far']
FZ = np.frombuffer((OUT / FAR['file']).read_bytes(), '<f4').reshape(FAR['ny'], FAR['nx']).astype(float)
FCLS = np.frombuffer((OUT / FAR['classes']).read_bytes(), np.uint8).reshape(FAR['ny'], FAR['nx'])
RAS = PLAN['raster']
PUBLIC = np.load(OUT / 'public.npy')


def _bilinear(grid, ox, oy, cell, x, y):
    c = (x - ox) / cell
    r = (y - oy) / cell
    c0 = min(max(int(math.floor(c)), 0), grid.shape[1] - 2)
    r0 = min(max(int(math.floor(r)), 0), grid.shape[0] - 2)
    fc = min(max(c - c0, 0.0), 1.0)
    fr = min(max(r - r0, 0.0), 1.0)
    return (grid[r0, c0] * (1 - fc) * (1 - fr) + grid[r0, c0 + 1] * fc * (1 - fr) + grid[r0 + 1, c0] * (1 - fc) * fr
            + grid[r0 + 1, c0 + 1] * fc * fr)


def tz(x, y):
    """The walkable ground (the height field), design z."""
    return _bilinear(TZ, TER['origin'][0], TER['origin'][1], TER['cell'], x, y)


def is_public(x, y):
    r = int((y - RAS['y0']) / RAS['cell'])
    c = int((x - RAS['x0']) / RAS['cell'])
    return 0 <= r < RAS['ny'] and 0 <= c < RAS['nx'] and bool(PUBLIC[r, c])


def h32(*a):
    return __import__('zlib').crc32(('|'.join(str(x) for x in ('wervik_town',) + a)).encode())


# ------------------------------------------------------------------------------------------------ materials
def lod_material():
    """One white material whose colour is the vertex colour: every LOD1 and LOD2 mesh draws with it."""
    m = bpy.data.materials.get('M_WT_Lod')
    if m:
        return m
    m = K.bc.material('M_WT_Lod', (1, 1, 1), .86, 0)
    m['phys'] = 'brick'
    m['repeat_m'] = 1.0
    nt = m.node_tree
    p = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    at = nt.nodes.new('ShaderNodeVertexColor')
    at.layer_name = 'Col'
    nt.links.new(at.outputs['Color'], p.inputs['Base Color'])
    return m


def plain_material(name, rgb, rough, phys, metal=0.0, alpha=1.0):
    m = bpy.data.materials.get(name)
    if m:
        return m
    m = K.bc.material(name, rgb, rough, metal, alpha=alpha)
    m['phys'] = phys
    m['repeat_m'] = 1.0
    return m


def ground_family_material(name, family, png_dir, phys):
    """A Showhome v2 ground family (grass, gravel) for the previews; the deploy draws it from the ground arrays."""
    m = bpy.data.materials.get(name)
    if m:
        return m
    m = K.bc.material(name, (1, 1, 1), .9, 0)
    m['phys'] = phys
    m['texture_family'] = family
    m['repeat_m'] = 2.0
    m['world_uv'] = True
    m['ground_overlay'] = True
    nt = m.node_tree
    p = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    path = png_dir / (family + '.png')
    if path.exists():
        ti = nt.nodes.new('ShaderNodeTexImage')
        ti.image = bpy.data.images.load(str(path), check_existing=True)
        nt.links.new(ti.outputs['Color'], p.inputs['Base Color'])
    return m


MATS = {}


def material(key):
    if key in MATS:
        return MATS[key]
    if key == 'lod':
        m = lod_material()
    elif key == 'win_dark':
        m = plain_material('M_WT_WinDark', (.045, .05, .055), .25, 'glass')
    elif key == 'water':
        m = plain_material('M_WT_Water', (.035, .075, .08), .06, 'water')
    elif key == 'white_steel':
        m = plain_material('M_WT_WhiteSteel', (.78, .78, .76), .45, 'metal_heavy')
    elif key == 'church_stone':
        m = K.family_material('M_WV_ChurchStone', 'wv_stone_plinth', 'concrete', (1.12, 1.1, 1.04), .84, 0,
                              dict(world_uv=True))
    elif key in ('grass_verge_weeds', 'gravel'):
        m = ground_family_material('M_GND_' + key, key, ROOT / 'assets/maps/showhome/textures/v2',
                                   'grass' if key.startswith('grass') else 'gravel')
    else:
        m = K.mat(key)
    MATS[key] = m
    return m


# ------------------------------------------------------------------------------------------------ buckets
BUCKETS = {}


def cell_of(x, y):
    return (math.floor(x / LOD_CELL), math.floor(y / LOD_CELL))


def bucket(part, cell, key):
    if part == 'GND' and len(cell) == 2 and all(isinstance(c, int) for c in cell):
        cell = ('town',)       # the slice's ground: one mesh per material (few draws; it is always in view)
    k = (part, cell, key)
    if k not in BUCKETS:
        BUCKETS[k] = TG.Bucket()
    return BUCKETS[k]


# ------------------------------------------------------------------------------------------------ the kit, cached
PIECE = {}


def kit(name, factory=None):
    """A kit piece built once: its meshes per material key (unlinked datablocks), sockets and collision."""
    if name in PIECE:
        return PIECE[name]
    P = factory() if factory else KP.PIECES[name][1]()
    meshes = []
    for mk, polys in P.polys.items():
        ob = K.build_object('WVKC_' + name + '_' + mk, polys, mk)
        me = ob.data
        bpy.data.objects.remove(ob)
        meshes.append((mk, me))
    e = dict(name=name, meshes=meshes, sockets=[(n, Vector(p), yaw, props) for n, p, yaw, props in P.sockets],
             cols=P.cols, size=P.size)
    PIECE[name] = e
    return e


def light_window(state):
    """An upper-floor window for the town's LOD0 (about 60 triangles against the kit insert's 750): a cream frame
    with a mullion and a meeting rail, the pane (glass, boards or a broken pane's shard), a blue-stone sill. Same
    frame as the kit insert: origin at the bottom centre of the opening on the brick face, the house at +y."""
    P = K.Piece('win_light_' + state, 'windows')
    w, h, y = 1.05, 2.025, .12
    fw = .07
    x0, x1, z0, z1 = -w / 2 + fw, w / 2 - fw, fw, h - fw
    # the frame: a flat ring on its plane, its inner reveal back to the glass, a meeting rail and a mullion
    ring_o = [(-w / 2, y, 0), (w / 2, y, 0), (w / 2, y, h), (-w / 2, y, h)]
    ring_i = [(x0, y, z0), (x1, y, z0), (x1, y, z1), (x0, y, z1)]
    for k in range(4):
        a, b = ring_o[k], ring_o[(k + 1) % 4]
        c, d = ring_i[(k + 1) % 4], ring_i[k]
        P.poly('frame', [a, b, c, d], outward=(0, y - 1, h / 2))
        e, f = (c[0], y + .035, c[2]), (d[0], y + .035, d[2])
        P.poly('frame', [d, c, e, f], outward=(0, y - 1, h / 2))
    zr = h * .55
    P.poly('frame', [(x0, y + .01, zr - .03), (x1, y + .01, zr - .03), (x1, y + .01, zr + .03), (x0, y + .01, zr + .03)],
           outward=(0, y - 1, zr))
    P.poly('frame', [(-.025, y + .015, z0), (.025, y + .015, z0), (.025, y + .015, z1), (-.025, y + .015, z1)],
           outward=(0, y - 1, h / 2))
    if state == 'boarded':
        for k in range(6):
            zb = z0 + k * (z1 - z0) / 6
            P.box('boards', (x0 - .03, y - .05, zb + .01), (x1 + .03, y - .03, zb + (z1 - z0) / 6 - .01), faces=('-y',))
    elif state == 'broken':
        P.poly('shard', [(x0, y + .035, z0), (x1, y + .035, z0), (x0 + .2, y + .035, z0 + .9)])
        P.poly('shard', [(x0, y + .035, z1 - .5), (x1, y + .035, z1), (x0, y + .035, z1)])
    else:
        P.poly('glass', [(x0, y + .035, z0), (x1, y + .035, z0), (x1, y + .035, z1), (x0, y + .035, z1)])
        if state == 'curtain':
            P.poly('curtain', [(x0, y + .15, z0 + .3), (x0 + .35, y + .15, z0 + .3), (x0 + .35, y + .15, z1),
                               (x0, y + .15, z1)])
    P.box('bluestone', (-w / 2 - .05, -.06, -.06), (w / 2 + .05, y, 0), faces=('-y', '+z'))
    return P


def light_door(state):
    """A front door for the town's LOD0 (about 40 triangles against the kit insert's 1240): the painted leaf with two
    raised panels, a glazed transom, a cream frame, a blue-stone step; or boarded. Same frame as the kit door insert
    (1.05 x 2.775 opening)."""
    P = K.Piece('door_light_' + state, 'doors')
    w, h, y = 1.05, 2.775, .14
    fw = .07
    ring_o = [(-w / 2, y, 0), (w / 2, y, 0), (w / 2, y, h), (-w / 2, y, h)]
    ring_i = [(-w / 2 + fw, y, 0), (w / 2 - fw, y, 0), (w / 2 - fw, y, h - fw), (-w / 2 + fw, y, h - fw)]
    for k in (1, 2, 3):
        a, b = ring_o[k], ring_o[(k + 1) % 4]
        c, d = ring_i[(k + 1) % 4], ring_i[k]
        P.poly('frame', [a, b, c, d], outward=(0, y - 1, h / 2))
    xa, xb = -w / 2 + fw, w / 2 - fw
    zt = h - .55
    P.poly('frame', [(xa, y + .01, zt), (xb, y + .01, zt), (xb, y + .01, zt + .06), (xa, y + .01, zt + .06)],
           outward=(0, y - 1, zt))
    P.poly('glass', [(xa, y + .03, zt + .06), (xb, y + .03, zt + .06), (xb, y + .03, h - fw), (xa, y + .03, h - fw)],
           outward=(0, y - 1, h))
    leaf = 'boards' if state == 'boarded' else 'door_red' if state == 'red' else 'door'
    P.poly(leaf, [(xa, y + .05, .0), (xb, y + .05, .0), (xb, y + .05, zt), (xa, y + .05, zt)], outward=(0, y - 1, 1))
    if state != 'boarded':
        for z0, z1 in ((.2, 1.0), (1.2, zt - .2)):
            P.box(leaf, (xa + .1, y + .02, z0), (xb - .1, y + .05, z1), faces=('-y', '+z', '-z', '+x', '-x'))
    else:
        for k in range(5):
            zb = .3 + k * .45
            P.box('boards', (-w / 2 - .02, y - .06, zb), (w / 2 + .02, y - .03, zb + .38), faces=('-y',))
    P.box('bluestone', (-w / 2 - .1, -.15, -.15), (w / 2 + .1, y + .05, 0), faces=('-y', '+z', '+x', '-x'))
    return P


LIGHT_DOOR = {'door_front': 'green', 'door_front_red': 'red', 'door_front_boarded': 'boarded', 'door_front_ajar': 'green'}
LIGHT = {'sash': 'glass', 'casement': 'glass', 'sash_curtain': 'curtain', 'sash_broken': 'broken',
         'casement_broken': 'broken', 'boarded': 'boarded'}


def put(name, M, swap, part, cell, factory=None):
    e = kit(name, factory)
    for mk, me in e['meshes']:
        key = swap.get(mk, mk) if swap else mk
        bucket(part, cell, key).kit.append((me, M.copy()))
    return e


def sockets_of(e, M):
    out = []
    for name, p, yaw, props in e['sockets']:
        if 'opening' not in name:
            continue
        Ms = M @ Matrix.Translation(p) @ Matrix.Rotation(math.radians(yaw), 4, 'Z')
        out.append((props.get('kind'), Ms, props))
    return out


COLN = [0]


def col_obj(name, verts, faces, phys, kind='solid', walkable=True):
    COLN[0] += 1
    return C.col_mesh(f'WT_{name}_{COLN[0]}', [tuple(v) for v in verts], faces, phys, kind, walkable)


def kit_collision(e, M, tag):
    for c in e['cols']:
        col_obj(f'{tag}_{c["name"]}', [M @ Vector(v) for v in c['verts']], c['faces'], c['phys'], c['kind'],
                c['walkable'])


def col_box(name, lo, hi, phys, kind='solid', walkable=True):
    COLN[0] += 1
    return C.col_box(f'WT_{name}_{COLN[0]}', tuple(lo), tuple(hi), phys, kind, walkable)


def col_prism(name, ring, z0, z1, phys, kind='solid', walkable=True):
    """A convex plan polygon extruded z0..z1."""
    n = len(ring)
    v = [(x, y, z0) for x, y in ring] + [(x, y, z1) for x, y in ring]
    f = [tuple(range(n))[::-1], tuple(range(n, 2 * n))] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    return col_obj(name, v, f, phys, kind, walkable)


def col_oriented(name, a, b, t, z0, z1, phys, kind='solid', walkable=True, side=1):
    """A wall box on segment a -> b, t thick to its left (side 1) or right (side -1)."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    L = math.hypot(dx, dy)
    nx, ny = -dy / L * t * side, dx / L * t * side
    ring = [a, b, (b[0] + nx, b[1] + ny), (a[0] + nx, a[1] + ny)]
    if side < 0:
        ring = ring[::-1]
    return col_prism(name, ring, z0, z1, phys, kind, walkable)


def solid_enough(poly, min_area=.15, min_width=.12):
    """A convex plan piece worth a collision volume (no slivers: the collision export rejects them)."""
    a = abs(TG.area2(poly))
    longest = max(math.dist(poly[i], poly[(i + 1) % len(poly)]) for i in range(len(poly)))
    return a >= min_area and 2 * a / max(longest, 1e-9) >= min_width


def col_wall_profile(name, a, b, inward, t, zb, prof, phys='brick'):
    """A wall prism on a -> b, t thick inward, from zb up to the roof profile [(s, z)] along it (convex: the profile
    is concave)."""
    P = lambda s, off: (a[0] + (b[0] - a[0]) * s + inward[0] * off, a[1] + (b[1] - a[1]) * s + inward[1] * off)
    outer = [(*P(0, 0), zb), (*P(1, 0), zb)] + [(*P(s, 0), z) for s, z in reversed(prof)]
    inner = [(*P(0, t), zb), (*P(1, t), zb)] + [(*P(s, t), z) for s, z in reversed(prof)]
    n = len(outer)
    v = outer + inner
    f = [tuple(range(n)), tuple(range(n, 2 * n))[::-1]] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    return col_obj(name, v, f, phys)


# ------------------------------------------------------------------------------------------------ colours
def family_colour(fam):
    """The mean linear albedo of a family texture (what LOD1 and LOD2 paint it)."""
    if fam in FAMCOL:
        return FAMCOL[fam]
    path = K.TEX / (fam + '.png')
    col = (.4, .3, .25)
    if path.exists():
        im = bpy.data.images.load(str(path), check_existing=True)
        px = np.empty(len(im.pixels), np.float32)
        im.pixels.foreach_get(px)
        px = px.reshape(-1, 4)[:, :3]
        col = tuple(float(v) for v in px.mean(0))
    FAMCOL[fam] = col
    return col


FAMCOL = {}
WIN_COL = (.03, .035, .04)
CORNICE_COL = (.35, .33, .3)

# ------------------------------------------------------------------------------------------------ houses
WINDOWS = TM.WINDOWS
DOORS = TM.DOORS
PAINT = TM.PAINT
GF_PIECE = {'1w': 'wall_gf_1w', 'door': 'wall_gf_door', '1g': 'wall_gf_blank_1g', '2g': 'wall_gf_blank_2g'}
UF_PIECE = {'1w': 'wall_uf_1w', '1g': 'wall_uf_blank_1g', '2g': 'wall_uf_blank_2g'}
HOUSES = []
SHOPS = []
STATS = dict(kit_instances=0, facades=0, shops=0)


def edge_frame(a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    L = math.hypot(dx, dy)
    u = (dx / L, dy / L)
    inward = (-u[1], u[0])          # counter-clockwise ring: the inside is to the left
    out = (u[1], -u[0])
    return L, u, inward, out


def frame_matrix(origin, u, z, sx=1.0, sz=1.0):
    yaw = math.atan2(u[1], u[0])
    return (Matrix.Translation(Vector((origin[0], origin[1], z))) @ Matrix.Rotation(yaw, 4, 'Z')
            @ Matrix.Diagonal(Vector((sx, 1.0, sz, 1.0))))


def bays_for(n, door, shop_mod=0):
    """Ground and upper bays (in modules) for n modules: 1g blanks at the ends, 3-module window bays, a door."""
    k3 = n // 3
    rem = n - 3 * k3
    if k3 == 0:
        bl = ['2g'] * (n // 2) + ['1g'] * (n % 2)
        return bl, bl
    lead = ['1g'] if rem >= 1 else []
    tail = ['1g'] if rem >= 2 else []
    uf = lead + ['1w'] * k3 + tail
    gf = list(uf)
    if door:
        di = len(lead) + min(1, k3 - 1)
        gf[di] = 'door'
        if k3 >= 6:
            gf[len(lead) + k3 - 2] = 'door'
    return gf, uf


def house_spec(B):
    k = B['k']
    skin = K.SKINS[B['skin']]
    damp = k % 3 == 0 and skin in K.DAMP
    swap = {'brick': skin, 'brick_low': K.DAMP[skin] if damp else skin, 'roof': A.ROOF_FAM[B['roof']],
            'door': A.DOOR_FAM[PAINT[k % len(PAINT)]]}
    return dict(swap=swap, windows=WINDOWS[k % len(WINDOWS)], door=DOORS[k % len(DOORS)], skin=skin,
                roof=A.ROOF_FAM[B['roof']])


def roof_for(B, E, rise=None):
    poly = B['poly']
    st = [e for e in B['edges'] if e['kind'] == 'street']
    pick = max(st or B['edges'], key=lambda e: e['len'])
    L, u, _, _ = edge_frame(pick['a'], pick['b'])
    R = rise if rise is not None else 0.0 if B['flat'] else B['rise']
    return TG.Roof([tuple(p) for p in poly], u, E, R)


def wall_poly(a, b, zb, prof):
    """The outer face of a wall a -> b from zb up to the roof profile, counter-clockwise seen from outside."""
    P = lambda s: (a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s)
    pts = [(*P(0), zb), (*P(1), zb)] + [(*P(s), z) for s, z in reversed(prof)]
    return pts


def add_wall(bk, pts, col=None):
    bk.poly(pts, None, col)


def windows_on(bk, a, b, base, storeys, top, col, out, gf=3.3, uf=3.0, every=2.7, dz=0.0):
    """Dark window quads 2 cm proud of a plain wall."""
    L, u, inward, _ = edge_frame(a, b)
    n = int((L - .8) / every)
    if n < 1:
        return
    pad = (L - n * every) / 2
    for s in range(storeys):
        z0 = base + (1.0 if s == 0 else gf + (s - 1) * uf + .85) + dz
        z1 = z0 + (1.55 if s == 0 else 1.45)
        if z1 > top - .25:
            continue
        for k in range(n):
            c = pad + every * (k + .5)
            p0 = (a[0] + u[0] * (c - .5) + out[0] * .02, a[1] + u[1] * (c - .5) + out[1] * .02)
            p1 = (a[0] + u[0] * (c + .5) + out[0] * .02, a[1] + u[1] * (c + .5) + out[1] * .02)
            bk.poly([(*p0, z0), (*p1, z0), (*p1, z1), (*p0, z1)], None, col)


def build_house(B, spec_over=None):
    """One building: LOD0 (kit street facades, plain walls, roof), LOD1, LOD2 and its collision."""
    spec = house_spec(B)
    if spec_over:
        spec.update(spec_over)
    poly = [tuple(p) for p in B['poly']]
    base = B['base']
    storeys = spec.get('storeys', B['storeys'])
    gf_h, uf_h = spec.get('gf_h', K.GF_H), spec.get('uf_h', K.UF_H)
    wall_top = gf_h + uf_h * (storeys - 1)
    street = [i for i, e in enumerate(B['edges']) if e['kind'] == 'street']
    cornice = bool(street) and storeys >= 2 and not spec.get('no_cornice')
    E = base + wall_top + (.6 if cornice else .3)
    roof = roof_for(B, E, spec.get('rise'))
    cell = cell_of(*B['centroid'])
    tag = B['id']
    shop = B.get('shop')
    skin_col = family_colour(spec['skin'])
    roof_col = family_colour(spec['roof'])
    party_col = family_colour('wv_brick_red_stretcher')
    flat = roof.R <= 1e-6
    top_extra = .35 if flat else 0.0      # flat roofs: a low parapet
    collide = not spec.get('no_collision')
    for i, e in enumerate(B['edges']):
        a, b = tuple(e['a']), tuple(e['b'])
        L, u, inward, out = edge_frame(a, b)
        if L < .05:
            continue
        prof = [(s, z + top_extra) for s, z in roof.edge_profile(a, b)]
        kind = e['kind']
        eaves = all(abs(z - E - top_extra) < 1e-3 for _, z in prof)
        # ---------------- LOD1 / LOD2: the wall face, windows and the cornice band
        col = party_col if kind == 'party' else skin_col
        for part in ('L1', 'L2'):
            add_wall(bucket(part, cell, 'lod'), wall_poly(a, b, base - SKIRT, prof), col)
        if kind in ('street', 'yard', 'out', 'water'):
            windows_on(bucket('L1', cell, 'lod'), a, b, base, storeys, E, WIN_COL, out, gf_h, uf_h,
                       2.4 if kind == 'street' else 3.2)
        if kind == 'street' and cornice and eaves:
            zc = base + wall_top
            p0 = (a[0] + out[0] * .25, a[1] + out[1] * .25)
            p1 = (b[0] + out[0] * .25, b[1] + out[1] * .25)
            bucket('L1', cell, 'lod').poly([(*p0, zc), (*p1, zc), (*p1, zc + .55), (*p0, zc + .55)], None,
                                           CORNICE_COL)
        # ---------------- LOD0
        if kind == 'street' and L >= 1.3:
            zt = kit_facade(B, i, a, b, L, u, inward, out, base, storeys, wall_top, spec, cell, tag,
                            shop=shop and shop['edge'] == i, cornice=cornice and eaves, gf_h=gf_h, uf_h=uf_h,
                            collide=collide)
            # above the bays: the gable or the strip behind the cornice
            upper = [(s, max(z, zt)) for s, z in prof]
            if any(z > zt + 1e-3 for _, z in upper):
                bucket('L0', cell, spec['skin']).poly(wall_poly(a, b, zt, upper))
            # skirt under the plinth
            bucket('L0', cell, 'plinth').poly(wall_poly(a, b, base - SKIRT, [(0, base), (1, base)]))
        else:
            mat = 'wv_brick_red_stretcher' if kind == 'party' else spec['skin']
            bucket('L0', cell, mat).poly(wall_poly(a, b, base - SKIRT, prof))
            if kind in ('yard', 'out', 'water') or (kind == 'street' and L < 1.3):
                windows_on(bucket('L0', cell, 'win_dark'), a, b, base, storeys, E, None, out, gf_h, uf_h, 3.2)
        # ---------------- collision: the outer walls (party walls are inside the block)
        if collide and kind != 'party' and not (shop and shop['edge'] == i):
            col_wall_profile(f'{tag}_w{i}', a, b, inward, .3, base - SKIRT, prof)
    # ---------------- roof
    tris = roof.triangles(poly)
    by_plane = {}
    for t in tris:
        if TG.area2(t) < 0:
            t = (t[0], t[2], t[1])
        pl = roof.plane_of(t)
        by_plane.setdefault(pl, []).append(t)
        pts = [(p[0], p[1], roof.z(p)) for p in t]
        mat = 'zinc' if pl == 1 else spec['roof']
        uvs = [(p[0] / 2.0, p[1] / 2.0) for p in pts] if pl == 1 else None
        bucket('L0', cell, mat).poly(pts, uvs)
        for part in ('L1', 'L2'):
            bucket(part, cell, 'lod').poly(pts, None, family_colour('wv_zinc_seam') if pl == 1 else roof_col)
    if collide:
        for pl, ts in by_plane.items():
            for k, cp in enumerate(p for p in TG.merge_convex(ts) if solid_enough(p)):
                top = [(p[0], p[1], roof.z(p)) for p in cp]
                n = len(top)
                v = top + [(x, y, z - .25) for x, y, z in top]
                f = [tuple(range(n)), tuple(range(n, 2 * n))[::-1]] + [(j, (j + 1) % n, n + (j + 1) % n, n + j)
                                                                        for j in range(n)]
                col_obj(f'{tag}_roof{pl}_{k}', v, f, 'cladding', walkable=False)
    if shop:
        shop_room(B, shop, spec, cell, tag, gf_h)
    HOUSES.append(dict(id=tag, storeys=storeys, wall_top=round(wall_top, 2), eave_z=round(E, 2),
                       ridge_z=round(E + roof.R, 2), base=base, cell=list(cell), shop=bool(shop),
                       centroid=B['centroid'], inside=[round(v, 3) for v in inside_point(poly)]))
    return roof


def inside_point(poly):
    """The point of a footprint farthest from its walls (on a 0.25 m grid): where a test probes the house."""
    xs = [p[0] for p in poly]
    ys = [p[1] for p in poly]
    X, Y = np.meshgrid(np.arange(min(xs), max(xs), .25), np.arange(min(ys), max(ys), .25))
    inside = path_contains(poly, X, Y)
    d = np.full(X.shape, 1e9)
    for a, b in zip(poly, poly[1:] + poly[:1]):
        dx, dy = b[0] - a[0], b[1] - a[1]
        L2 = max(dx * dx + dy * dy, 1e-12)
        t = np.clip(((X - a[0]) * dx + (Y - a[1]) * dy) / L2, 0, 1)
        d = np.minimum(d, np.hypot(X - (a[0] + t * dx), Y - (a[1] + t * dy)))
    d = np.where(inside, d, -1)
    k = int(np.argmax(d))
    return float(X.ravel()[k]), float(Y.ravel()[k])


def kit_facade(B, i, a, b, L, u, inward, out, base, storeys, wall_top, spec, cell, tag, shop=False, cornice=True,
               gf_h=K.GF_H, uf_h=K.UF_H, collide=False):
    """Kit bays along a street edge, scaled to its exact length; returns the bays' top z."""
    STATS['facades'] += 1
    k = B['k'] + i
    swap = spec['swap']
    n = max(1, round(L / G))
    s = L / (n * G)
    gf, uf = bays_for(n, door=not shop)
    sz_gf, sz_uf = gf_h / K.GF_H, uf_h / K.UF_H
    win = spec['windows']
    wi = k
    M0 = frame_matrix(a, u, base, s)
    inserts = []
    # ground floor
    if shop:
        W = A.SHOP_W['shop_front_6_open'] if L >= 5.3 else A.SHOP_W['shop_front_4_open']
        name = 'shop_front_6_open' if W > 5 else 'shop_front_4_open'
        ss = L / W
        Ms = frame_matrix(a, u, base, ss, sz_gf)
        e = put(name, Ms, swap, 'L0', cell)
        if collide:
            kit_collision(e, Ms, f'{tag}_shop')
        awn = 'shop_awning_6_torn' if W > 5 else 'shop_awning_4'
        put(awn, Ms, swap, 'L0', cell)
        put('shop_sign_projecting', frame_matrix((a[0] + u[0] * .4, a[1] + u[1] * .4), u, base + gf_h + .55), swap,
            'L0', cell)
        STATS['shops'] += 1
    else:
        x = 0.0
        for bay in gf:
            M = M0 @ Matrix.Translation(Vector((x, 0, 0))) @ Matrix.Diagonal(Vector((1, 1, sz_gf, 1)))
            e = put(GF_PIECE[bay], M, swap, 'L0', cell)
            inserts += sockets_of(e, M)
            x += K.BAYS[bay]
    # upper floors
    z = gf_h
    for st in range(storeys - 1):
        x = 0.0
        for bay in uf:
            M = M0 @ Matrix.Translation(Vector((x, 0, z))) @ Matrix.Diagonal(Vector((1, 1, sz_uf, 1)))
            e = put(UF_PIECE[bay], M, swap, 'L0', cell)
            inserts += sockets_of(e, M)
            x += K.BAYS[bay]
        z += uf_h
    if shop and collide:
        # the shop edge above the ground floor: solid (the upper floors are closed)
        col_wall_profile(f'{tag}_shopup', a, b, inward, .3, base + gf_h, [(0, base + wall_top), (1, base + wall_top)])
    # inserts (the town's light windows and doors: the kit's detailed inserts are 750-1240 triangles each, the
    # map has thousands), and a dark backing behind every opening
    for kind, Ms, props in inserts:
        if kind == 'win':
            w = win[wi % len(win)]
            wi += 1
            st = LIGHT.get(w.removeprefix('win_'), 'glass')
            put('win_light_' + st, Ms, swap, 'L0', cell, factory=lambda st=st: light_window(st))
        elif kind == 'door':
            st = LIGHT_DOOR.get(spec['door'], 'green')
            put('door_light_' + st, Ms, swap, 'L0', cell, factory=lambda st=st: light_door(st))
        else:
            continue
        w, h = props.get('width', 1.05), props.get('height', 2.0)
        bk = bucket('L0', cell, 'interior')
        q = [Ms @ Vector((x, .55, zz)) for x, zz in ((-w / 2 - .1, -.05), (w / 2 + .1, -.05), (w / 2 + .1, h + .05),
                                                       (-w / 2 - .1, h + .05))]
        bk.poly([tuple(p) for p in q])
    top = base + wall_top
    if cornice and storeys >= 2:
        nm = f'cornice_{round(L * 100)}'
        put(nm, frame_matrix(a, u, top), swap, 'L0', cell, factory=lambda: KP.cornice(nm, L))
        top += .6
    # wall lamps every ~18 m on long facades
    if L > 9 and (B['k'] + i) % 2 == 0:
        put('lamp_wall', frame_matrix((a[0] + u[0] * L / 2, a[1] + u[1] * L / 2), u, base + 3.05), swap, 'L0', cell)
    STATS['kit_instances'] += 1
    return top


def shop_room(B, shop, spec, cell, tag, gf_h):
    """The open shop's ground-floor room: floor, walls, ceiling (visual), its walls, ceiling and upper clip
    (collision), and the shop furniture (catalog props)."""
    room = [tuple(p) for p in shop['room']['poly']]
    base = B['base']
    z0, z1 = base + .012, base + gf_h - .15
    bk = bucket('L0', cell, 'tile_floor')
    bk.poly([(x, y, z0) for x, y in room], [(x / 2.4, y / 2.4) for x, y in room])
    bc_ = bucket('L0', cell, 'interior')
    bc_.poly([(x, y, z1) for x, y in room][::-1])
    rw = bucket('L0', cell, 'reveal')
    # side and back walls, facing into the room (the front, 0 -> 1, is the shop front)
    for j in (1, 2, 3):
        p, q = room[j], room[(j + 1) % 4]
        rw.poly([(p[0], p[1], z0), (q[0], q[1], z0), (q[0], q[1], z1), (p[0], p[1], z1)][::-1],
                [(0, 0), (1, 0), (1, 1), (0, 1)])
        col_oriented(f'{tag}_room{j}', p, q, .2, base - .2, base + gf_h, 'drywall', side=-1)
    col_prism(f'{tag}_ceiling', room, z1, base + gf_h, 'drywall')
    col_prism(f'{tag}_upper', room, base + gf_h, CEIL, 'concrete', kind='player_clip')
    # furniture: in the room frame (x along the front from the left, y into the room)
    L, u, inward, _ = edge_frame(room[0], room[1])
    depth = shop['room']['depth'] - .3
    W = L
    fy = math.degrees(math.atan2(u[1], u[0]))

    def at(x, y, yaw, pid, nm):
        p = (room[0][0] + u[0] * x + inward[0] * y, room[0][1] + u[1] * x + inward[1] * y)
        SHOP_PROPS.append((pid, f'{tag}_{nm}', p[0], p[1], base, (fy + yaw) % 360))
    at(min(W - 1.3, 1.3), min(2.4, depth - 1.6), 0, 'shop_counter', 'counter')
    at(W - .8, depth - .75, 0, 'shop_shelf', 'shelf_a')
    if W > 5.0:
        at(W - 2.3, depth - .75, 0, 'shop_shelf', 'shelf_b')
    at(.5, depth - .6, 90, 'drinks_fridge', 'fridge')
    SHOPS.append(dict(id=tag, room=shop['room']['poly'], base=base, edge=shop['edge'], width=round(W, 2),
                      depth=round(depth, 2), door=[round((room[0][0] + room[1][0]) / 2 + (room[0][0] - room[3][0]) * .1, 3),
                                                   round((room[0][1] + room[1][1]) / 2 + (room[0][1] - room[3][1]) * .1, 3)]))


SHOP_PROPS = []


def build_backdrop(D):
    """A building outside the slice: LOD1 (walls, windows, roof) and LOD2 (walls, roof), no collision."""
    poly = [tuple(p) for p in D['poly']]
    if TG.area2(poly) < 0:
        poly = poly[::-1]
    base = D['base']
    h = D['h']
    storeys = 1 if h < 6.8 else 2 if h < 11.9 else 3 if h < 15.2 else 4
    wall_top = 3.3 + 3.0 * (storeys - 1)
    E = base + wall_top + .3
    longest = max(range(len(poly)), key=lambda i: math.dist(poly[i], poly[(i + 1) % len(poly)]))
    _, u, _, _ = edge_frame(poly[longest], poly[(longest + 1) % len(poly)])
    roof = TG.Roof(poly, u, E, max(0.0, min(h - wall_top - .3, 6.0)))
    cell = cell_of(*TG_centroid(poly))
    skin = family_colour(K.SKINS[D['skin']])
    rc = family_colour(A.ROOF_FAM[D['roof']])
    for a, b in zip(poly, poly[1:] + poly[:1]):
        L, u2, inward, out = edge_frame(a, b)
        if L < .05:
            continue
        prof = roof.edge_profile(a, b)
        for part in ('B1', 'B2'):
            bucket(part, cell, 'lod').poly(wall_poly(a, b, base - SKIRT, prof), None, skin)
        if L > 3:
            windows_on(bucket('B1', cell, 'lod'), a, b, base, storeys, E, WIN_COL, out, every=2.6)
    for t in roof.triangles(poly):
        if TG.area2(t) < 0:
            t = (t[0], t[2], t[1])
        pts = [(p[0], p[1], roof.z(p)) for p in t]
        for part in ('B1', 'B2'):
            bucket(part, cell, 'lod').poly(pts, None, rc)


def TG_centroid(poly):
    return (sum(p[0] for p in poly) / len(poly), sum(p[1] for p in poly) / len(poly))


# ------------------------------------------------------------------------------------------------ landmarks
BF = PLAN['bridge_frame']


def br_pt(s, e):
    return (BF['north'][0] + BF['u'][0] * s + BF['e'][0] * e, BF['north'][1] + BF['u'][1] * s + BF['e'][1] * e)


def box_world(bk, M, lo, hi, faces=('+x', '-x', '+y', '-y', '+z', '-z')):
    """A box in frame M (lo..hi), its faces outward."""
    x0, y0, z0 = lo
    x1, y1, z1 = hi
    F = {'-z': [(x0, y0, z0), (x0, y1, z0), (x1, y1, z0), (x1, y0, z0)],
         '+z': [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)],
         '-y': [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)],
         '+y': [(x1, y1, z0), (x0, y1, z0), (x0, y1, z1), (x1, y1, z1)],
         '-x': [(x0, y1, z0), (x0, y0, z0), (x0, y0, z1), (x0, y1, z1)],
         '+x': [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1)]}
    for f in faces:
        bk.poly([tuple(M @ Vector(p)) for p in F[f]])


def col_box_frame(name, M, lo, hi, phys, kind='solid', walkable=True):
    x0, y0, z0 = lo
    x1, y1, z1 = hi
    v = [M @ Vector(p) for p in ((x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0), (x0, y0, z1), (x1, y0, z1),
                                 (x1, y1, z1), (x0, y1, z1))]
    f = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    return col_obj(name, v, f, phys, kind, walkable)


def bridge():
    """The road bridge (Brug van Wervik, LANDMARKS.md 4): an asphalt deck between white box-girder parapets, raised
    footways, two slim white masts leaning over the south (French) end with stays, concrete abutments."""
    L, W = BF['length'], BF['width']
    zn = tz(*br_pt(-2, 0))
    zs = tz(*br_pt(L + 2, 0))
    u = Vector((BF['u'][0], BF['u'][1], 0))
    e = Vector((BF['e'][0], BF['e'][1], 0))
    # the deck frame: x along the axis (north -> south), y across (east +), z up; the deck rises 0.5 m mid-span
    yaw = math.atan2(u.y, u.x)

    def deck_z(s):
        t = min(max(s / L, 0), 1)
        return zn + (zs - zn) * t + .5 * math.sin(math.pi * t)
    segs = 8
    road, foot = 'wv_asphalt_worn', 'wv_concrete_tiles'
    for k in range(segs):
        s0, s1 = L * k / segs - (2 if k == 0 else 0), L * (k + 1) / segs + (2 if k == segs - 1 else 0)
        z0, z1 = deck_z(s0), deck_z(s1)
        for (e0, e1, mat, dz) in ((-W / 2 + 3.1, W / 2 - 3.1, road, 0.0), (-W / 2 + .7, -W / 2 + 3.1, foot, .15),
                                  (W / 2 - 3.1, W / 2 - .7, foot, .15)):
            pts = [(*br_pt(s0, e0), z0 + dz), (*br_pt(s1, e0), z1 + dz), (*br_pt(s1, e1), z1 + dz),
                   (*br_pt(s0, e1), z0 + dz)]
            # counter-clockwise from above: along u then across e is clockwise (e is to the right of u)
            bucket('LM', ('bridge',), mat).poly(pts[::-1], [(p[0] / 2.0, p[1] / 2.0) for p in pts[::-1]])
            if dz:
                # the footway kerb face
                ek = e0 if e0 > 0 else e1
                a, b = br_pt(s0, ek), br_pt(s1, ek)
                q = [(*a, z0), (*b, z1), (*b, z1 + dz), (*a, z0 + dz)]
                bucket('LM', ('bridge',), 'wv_kerb_granite').poly(q if ek > 0 else q[::-1])
        # the underside and the girders (white box girders 1.2 m over the deck, 0.7 m wide)
        for side in (-1, 1):
            g0, g1 = (W / 2 - .7, W / 2) if side > 0 else (-W / 2, -W / 2 + .7)
            M = Matrix.Translation(Vector((*br_pt(s0, 0), 0)))
            for (ga, gb) in ((g0, g1),):
                pts_top = [(*br_pt(s0, ga), z0 + 1.35), (*br_pt(s1, ga), z1 + 1.35), (*br_pt(s1, gb), z1 + 1.35),
                           (*br_pt(s0, gb), z0 + 1.35)]
                bucket('LM', ('bridge',), 'white_steel').poly(pts_top[::-1])
                for gg, sgn in ((ga, -1), (gb, 1)):
                    a, b = br_pt(s0, gg), br_pt(s1, gg)
                    q = [(*a, z0 - 1.6), (*b, z1 - 1.6), (*b, z1 + 1.35), (*a, z0 + 1.35)]
                    bucket('LM', ('bridge',), 'white_steel').poly(q if sgn > 0 else q[::-1])
        a0, a1, b0, b1 = br_pt(s0, -W / 2), br_pt(s0, W / 2), br_pt(s1, -W / 2), br_pt(s1, W / 2)
        bucket('LM', ('bridge',), 'concrete').poly([(*a0, z0 - 1.2), (*a1, z0 - 1.2), (*b1, z1 - 1.2), (*b0, z1 - 1.2)])
        # collision: the deck (walkable), the footways, the girders
        ring = [br_pt(s0, -W / 2 + .7), br_pt(s1, -W / 2 + .7), br_pt(s1, W / 2 - .7), br_pt(s0, W / 2 - .7)]
        v = [(*p, z) for p, z in zip(ring, (z0, z1, z1, z0))] + [(*p, z - 1.2) for p, z in zip(ring, (z0, z1, z1, z0))]
        col_obj('Bridge_deck', v, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)],
                'asphalt')
        for side in (-1, 1):
            ga, gb = (W / 2 - .7, W / 2) if side > 0 else (-W / 2, -W / 2 + .7)
            ring = [br_pt(s0, ga), br_pt(s1, ga), br_pt(s1, gb), br_pt(s0, gb)]
            v = [(*p, z + 1.35) for p, z in zip(ring, (z0, z1, z1, z0))] + [(*p, z - 1.6) for p, z in
                                                                               zip(ring, (z0, z1, z1, z0))]
            col_obj('Bridge_girder', v, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3),
                                         (3, 7, 4, 0)], 'metal_heavy')
    # abutments down to the water floor at both ends
    for s0, s1 in ((-6.0, 6.0), (L - 8.0, L + 4.0)):
        z = deck_z(min(max(s0, 0), L))
        for (sa, sb, ea, eb) in ((s0, s1, -W / 2 - .3, -W / 2 + .3), (s0, s1, W / 2 - .3, W / 2 + .3)):
            ring = [br_pt(sa, ea), br_pt(sb, ea), br_pt(sb, eb), br_pt(sa, eb)]
            bk = bucket('LM', ('bridge',), 'concrete')
            for p, q in zip(ring, ring[1:] + ring[:1]):
                bk.poly([(*q, PLAN['water_floor'] - .5), (*p, PLAN['water_floor'] - .5), (*p, z - 1.2), (*q, z - 1.2)])
    # the masts: two slim white tubes leaning north over the south end, stays to the girders
    for side in (-1, 1):
        foot = Vector((*br_pt(L - 6.0, side * (W / 2 + .2)), deck_z(L - 6.0) + .2))
        tip = Vector((*br_pt(L - 14.0, side * (W / 2 - 1.5)), deck_z(L - 6.0) + 11.5))
        tube(bucket('LM', ('bridge',), 'white_steel'), foot, tip, .28, .16, 10)
        for s in (L - 26.0, L - 36.0, L - 46.0):
            anchor = Vector((*br_pt(s, side * (W / 2 - .35)), deck_z(s) + 1.35))
            tube(bucket('LM', ('bridge',), 'white_steel'), tip, anchor, .035, .035, 5)
        col_obj('Bridge_mast', [tuple(foot + Vector((dx, dy, 0))) for dx, dy in ((-.3, -.3), (.3, -.3), (.3, .3), (-.3, .3))]
                + [tuple(tip + Vector((dx, dy, 0))) for dx, dy in ((-.2, -.2), (.2, -.2), (.2, .2), (-.2, .2))],
                [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], 'metal_heavy')
    return deck_z


DECK = [None]


def tube(bk, p0, p1, r0, r1, seg):
    """A tapered tube p0 -> p1 (open ends)."""
    d = (p1 - p0).normalized()
    a = d.orthogonal().normalized()
    b = d.cross(a)
    ring0 = [p0 + (a * math.cos(2 * math.pi * k / seg) + b * math.sin(2 * math.pi * k / seg)) * r0 for k in range(seg)]
    ring1 = [p1 + (a * math.cos(2 * math.pi * k / seg) + b * math.sin(2 * math.pi * k / seg)) * r1 for k in range(seg)]
    for k in range(seg):
        k1 = (k + 1) % seg
        bk.poly([tuple(ring0[k]), tuple(ring0[k1]), tuple(ring1[k1]), tuple(ring1[k])])


def church_simple(entry):
    """The church as massing (round 1, step 1): pale stone walls with tall pointed windows, steep slate roofs over
    the real footprint, the west tower with its belfry openings, pinnacles, an octagonal stage and the spire."""
    poly = [tuple(p) for p in entry['poly']]
    if TG.area2(poly) < 0:
        poly = poly[::-1]
    base = entry['base']
    ang = math.radians(72.0)          # the long axis, bearing 72 degrees (west tower -> east apse)
    u = (math.sin(ang), math.cos(ang))
    E = base + 14.0
    roof = TG.Roof(poly, u, E, 11.0)
    for a, b in zip(poly, poly[1:] + poly[:1]):
        L, uu, inward, out = edge_frame(a, b)
        if L < .05:
            continue
        prof = roof.edge_profile(a, b)
        bucket('LM', ('church',), 'church_stone').poly(wall_poly(a, b, base - SKIRT, prof))
        if L > 5:
            n = int(L / 6.5)
            for k in range(n):
                c = (L / n) * (k + .5)
                p0 = (a[0] + uu[0] * (c - 1.0) + out[0] * .03, a[1] + uu[1] * (c - 1.0) + out[1] * .03)
                p1 = (a[0] + uu[0] * (c + 1.0) + out[0] * .03, a[1] + uu[1] * (c + 1.0) + out[1] * .03)
                pm = ((p0[0] + p1[0]) / 2, (p0[1] + p1[1]) / 2)
                z0, z1 = base + 3.0, base + 10.5
                bucket('LM', ('church',), 'win_dark').poly([(*p0, z0), (*p1, z0), (*p1, z1), (*pm, z1 + 1.4), (*p0, z1)])
        col_wall_profile('Church_w', a, b, inward, .6, base - SKIRT, prof, 'concrete')
    by_plane = {}
    for t in roof.triangles(poly):
        if TG.area2(t) < 0:
            t = (t[0], t[2], t[1])
        pts = [(p[0], p[1], roof.z(p)) for p in t]
        bucket('LM', ('church',), 'roof_slate' if roof.plane_of(t) != 1 else 'zinc').poly(
            pts, [(p[0] / 2, p[1] / 2) for p in pts] if roof.plane_of(t) == 1 else None)
        by_plane.setdefault(roof.plane_of(t), []).append(t)
    for pl, ts in by_plane.items():
        for k, cp in enumerate(p for p in TG.merge_convex(ts) if solid_enough(p)):
            top = [(p[0], p[1], roof.z(p)) for p in cp]
            n = len(top)
            v = top + [(x, y, z - .4) for x, y, z in top]
            f = [tuple(range(n)), tuple(range(n, 2 * n))[::-1]] + [(j, (j + 1) % n, n + (j + 1) % n, n + j)
                                                                    for j in range(n)]
            col_obj(f'Church_roof{pl}_{k}', v, f, 'cladding', walkable=False)
    tower(base)


TOWER = dict(centre=(-176.0, -98.0), side=9.5, shaft=42.0, oct_h=6.0, spire=78.0, belfry=(28.0, 34.0))


def tower(base):
    """The west tower: a square shaft with stepped buttresses to 42 m, louvred belfry openings, four corner
    pinnacles, an octagonal stage and a slim stone spire (LANDMARKS.md 2)."""
    cx, cy = TOWER['centre']
    s = TOWER['side'] / 2
    ang = math.radians(72.0)
    u = (math.sin(ang), math.cos(ang))
    v = (-u[1], u[0])
    M = Matrix(((u[0], v[0], 0, cx), (u[1], v[1], 0, cy), (0, 0, 1, base), (0, 0, 0, 1)))
    bk = bucket('LM', ('church',), 'church_stone')
    H = TOWER['shaft']
    box_world(bk, M, (-s, -s, -SKIRT), (s, s, H), faces=('+x', '-x', '+y', '-y', '+z'))
    # stepped buttresses on the corners
    for sx in (-1, 1):
        for sy in (-1, 1):
            for k, (h, d) in enumerate(((14.0, 1.2), (26.0, .8), (36.0, .5))):
                x0, x1 = sorted((sx * (s - .2), sx * (s + d)))
                y0, y1 = sorted((sy * (s - 1.6), sy * (s - .2)))
                box_world(bk, M, (x0, y0, 0), (x1, y1, h))
                x0, x1 = sorted((sx * (s - 1.6), sx * (s - .2)))
                y0, y1 = sorted((sy * (s - .2), sy * (s + d)))
                box_world(bk, M, (x0, y0, 0), (x1, y1, h))
    # belfry openings (two tall louvred lights per side) and the clock-level lancets
    b0, b1 = TOWER['belfry']
    wd = bucket('LM', ('church',), 'win_dark')
    for face in range(4):
        R = Matrix.Rotation(face * math.pi / 2, 4, 'Z')
        for x in (-2.0, 2.0):
            q = [(x - .9, -s - .03, b0), (x + .9, -s - .03, b0), (x + .9, -s - .03, b1), (x, -s - .03, b1 + 1.2),
                 (x - .9, -s - .03, b1)]
            wd.poly([tuple(M @ R @ Vector(p)) for p in q])
        q = [(-.8, -s - .03, 16.0), (.8, -s - .03, 16.0), (.8, -s - .03, 21.0), (0, -s - .03, 22.0), (-.8, -s - .03, 21.0)]
        wd.poly([tuple(M @ R @ Vector(p)) for p in q])
    # pinnacles
    for sx in (-1, 1):
        for sy in (-1, 1):
            c = M @ Vector((sx * (s - .6), sy * (s - .6), H))
            box_world(bk, Matrix.Translation(c), (-.5, -.5, 0), (.5, .5, 2.5))
            tube(bk, c + Vector((0, 0, 2.5)), c + Vector((0, 0, 7.5)), .45, .02, 8)
    # octagonal stage and spire
    r = s * .82
    ring = [M @ Vector((r * math.cos(math.pi / 8 + k * math.pi / 4), r * math.sin(math.pi / 8 + k * math.pi / 4), 0))
            for k in range(8)]
    z0, z1 = base + H, base + H + TOWER['oct_h']
    for k in range(8):
        a, b = ring[k], ring[(k + 1) % 8]
        bk.poly([(a.x, a.y, z0), (b.x, b.y, z0), (b.x, b.y, z1), (a.x, a.y, z1)])
    apex = Vector((cx, cy, base + TOWER['spire']))
    for k in range(8):
        a, b = ring[k], ring[(k + 1) % 8]
        bk.poly([(a.x, a.y, z1), (b.x, b.y, z1), tuple(apex)])
    tube(bucket('LM', ('church',), 'iron'), apex, apex + Vector((0, 0, 3.0)), .08, .03, 6)
    # collision: the shaft (the belfry stair and floor come with the walk-in church)
    col_obj('Tower', [tuple(M @ Vector(p)) for p in ((-s, -s, -1), (s, -s, -1), (s, s, -1), (-s, s, -1),
                                                      (-s, -s, H), (s, -s, H), (s, s, H), (-s, s, H))],
            [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], 'concrete')


# ------------------------------------------------------------------------------------------------ ground
def drape(bk, poly, dz, mat_rep, refine=3.0, uvscale=None):
    """A plan polygon laid on the height field dz above it (triangulated, refined to refine-m triangles)."""
    poly = [tuple(p) for p in poly]
    tris = [tuple(poly[i] for i in t) for t in TG.earclip(poly)]
    out = []
    while tris:
        t = tris.pop()
        lens = [math.dist(t[i], t[(i + 1) % 3]) for i in range(3)]
        k = max(range(3), key=lambda i: lens[i])
        if lens[k] > refine:
            a, b, c = t[k], t[(k + 1) % 3], t[(k + 2) % 3]
            m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
            tris += [(a, m, c), (m, b, c)]
        else:
            out.append(t)
    for t in out:
        if TG.area2(t) < 0:
            t = (t[0], t[2], t[1])
        pts = [(x, y, tz(x, y) + dz) for x, y in t]
        bk.poly(pts, [(x / mat_rep, y / mat_rep) for x, y, _ in pts])


def strip(bk, a, b, w0, w1, side, dz, rep, step=2.0):
    """A strip beside segment a -> b, from w0 to w1 metres off it (side +1 = right/outward), draped."""
    L, u, inward, out = edge_frame(a, b)
    n = (out[0] * side, out[1] * side)
    k = max(1, math.ceil(L / step))
    for i in range(k):
        s0, s1 = L * i / k, L * (i + 1) / k
        q = [(a[0] + u[0] * s0 + n[0] * w0, a[1] + u[1] * s0 + n[1] * w0),
             (a[0] + u[0] * s1 + n[0] * w0, a[1] + u[1] * s1 + n[1] * w0),
             (a[0] + u[0] * s1 + n[0] * w1, a[1] + u[1] * s1 + n[1] * w1),
             (a[0] + u[0] * s0 + n[0] * w1, a[1] + u[1] * s0 + n[1] * w1)]
        if TG.area2(q) < 0:
            q = q[::-1]
        pts = [(x, y, tz(x, y) + dz) for x, y in q]
        bk.poly(pts, [(x / rep, y / rep) for x, y, _ in pts])


def bank_dist_grid(X, Y):
    nb = PLAN['north_bank']
    d = np.full(X.shape, 1e9)
    for a, b in zip(nb, nb[1:]):
        ax, ay = a
        bx, by = b
        dx, dy = bx - ax, by - ay
        L2 = dx * dx + dy * dy
        t = np.clip(((X - ax) * dx + (Y - ay) * dy) / L2, 0, 1)
        d = np.minimum(d, np.hypot(X - (ax + t * dx), Y - (ay + t * dy)))
    return d


def ground_base():
    """1 m quads over the public ground (and a metre round it, under the facades), setts by default, pavers on the
    quay, asphalt in the Border Post pocket."""
    cell = 1.0
    x0, y0 = TER['origin']
    nx, ny = TER['nx'], TER['ny']
    pub = PUBLIC
    # a 1 m public mask on the terrain grid (any 0.5 m public cell in the 1 m cell), dilated by one cell
    X = x0 + (np.arange(nx - 1) + .5) * cell
    Y = y0 + (np.arange(ny - 1) + .5) * cell
    XX, YY = np.meshgrid(X, Y)
    cr = ((YY - RAS['y0']) / RAS['cell']).astype(int)
    cc = ((XX - RAS['x0']) / RAS['cell']).astype(int)
    ok = (cr >= 0) & (cr < RAS['ny'] - 1) & (cc >= 0) & (cc < RAS['nx'] - 1)
    m = np.zeros(XX.shape, bool)
    for dr in (-1, 0, 1):
        for dc in (-1, 0, 1):
            r2 = np.clip(cr + dr, 0, RAS['ny'] - 1)
            c2 = np.clip(cc + dc, 0, RAS['nx'] - 1)
            m |= ok & pub[r2, c2]
    near = bank_dist_grid(XX, YY)
    # not on the bridge deck or over the water
    deck = path_contains(PLAN['bridge'], XX, YY)
    river = path_contains(PLAN['river'], XX, YY)
    m &= ~deck & ~river
    south = YY < np.array([interp(PLAN['south_bank'], x) for x in X])[None, :] + 2
    # the height field drops to the river floor just behind the quay wall (the wall's slab is the walkable edge):
    # the visible ground keeps the quay level there
    GX, GY = np.meshgrid(x0 + np.arange(nx) * cell, y0 + np.arange(ny) * cell)
    dropped = (bank_dist_grid(GX, GY) < 2.6) & ~path_contains(PLAN['river'], GX, GY)
    TZV = TZ.copy()
    for r, c in zip(*np.nonzero(dropped)):
        TZV[r, c] = _bilinear(FZ, FAR['origin'][0], FAR['origin'][1], FAR['cell'], GX[r, c], GY[r, c])
    # 2 m quads (the ground is smooth): a quad wherever any of its four 1 m cells is in
    h2, w2 = (m.shape[0] // 2), (m.shape[1] // 2)
    m2 = m[:h2 * 2, :w2 * 2].reshape(h2, 2, w2, 2).any(axis=(1, 3))
    for r, c in zip(*np.nonzero(m2)):
        r1, c1 = 2 * r, 2 * c
        x, y = X[c1] + .5, Y[r1] + .5          # the 2 m quad's centre
        if south[r1, c1]:
            mat = 'wv_asphalt_worn'
        elif near[r1, c1] < 7.0:
            mat = 'wv_pavers_stretcher'
        else:
            mat = 'wv_setts_rows'
        q = [(x - 1, y - 1), (x + 1, y - 1), (x + 1, y + 1), (x - 1, y + 1)]
        zs = [TZV[r1, c1], TZV[r1, c1 + 2], TZV[r1 + 2, c1 + 2], TZV[r1 + 2, c1]]
        rep = K.repeat_of(mat)
        bucket('GND', cell_of(x, y), mat).poly([(qx, qy, z) for (qx, qy), z in zip(q, zs)],
                                               [(qx / rep, qy / rep) for qx, qy in q])


def interp(poly, x):
    pts = sorted(tuple(p) for p in poly)
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        if x0 <= x <= x1 and x1 > x0:
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0)
    return pts[0][1] if x < pts[0][0] else pts[-1][1]


def path_contains(poly, X, Y):
    """Even-odd point in polygon over numpy grids (Blender's Python has no matplotlib)."""
    x = np.asarray(X, float).ravel()
    y = np.asarray(Y, float).ravel()
    inside = np.zeros(x.shape, bool)
    pts = [tuple(p) for p in poly]
    for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
        if y0 == y1:
            continue
        cond = (y0 > y) != (y1 > y)
        xint = x0 + (y - y0) * (x1 - x0) / (y1 - y0)
        inside ^= cond & (x < xint)
    return inside.reshape(np.shape(X))


def ground_detail():
    """Footpaths with granite kerbs along every street facade, the squares' slabs, the lawns, Steenakker's gravel
    beds, the fountain basin, the water, the quay wall with its coping, steps and bollards, lamps."""
    rep = K.repeat_of
    # footpaths and kerbs in front of every street facade
    for B in PLAN['buildings']:
        for e in B['edges']:
            if e['kind'] != 'street' or e['len'] < 1.0:
                continue
            a, b = tuple(e['a']), tuple(e['b'])
            cell = cell_of(*a)
            strip(bucket('GND', cell, 'wv_concrete_tiles'), a, b, 0.0, 1.5, 1, .02, rep('wv_concrete_tiles'))
            strip(bucket('GND', cell, 'wv_kerb_granite'), a, b, 1.5, 1.68, 1, .03, rep('wv_kerb_granite'))
    # the squares
    sq = PLAN['squares']
    for poly, mat, dz in ((sq['town_hall_square'], 'wv_market_slabs', .012), (sq['market_square'], 'wv_market_slabs', .012),
                          (sq['church_square'], 'wv_setts_fan', .012)):
        drape(bucket('GND', cell_of(*poly[0]), mat), poly, dz, rep(mat))
    for poly in PLAN['lawns']:
        drape(bucket('GND', cell_of(*poly[0]), 'grass_verge_weeds'), poly, .035, 2.0)
    for poly in PLAN['beds']:
        drape(bucket('GND', cell_of(*poly[0]), 'gravel'), poly, .05, 2.0)
        cx = sum(p[0] for p in poly) / 4
        cy = sum(p[1] for p in poly) / 4
        ring = [tuple(p) for p in poly]
        for a, b in zip(ring, ring[1:] + ring[:1]):
            strip(bucket('GND', cell_of(cx, cy), 'wv_kerb_granite'), a, b, 0, .15, 1, .08, 2.0, 3.0)
    fountain()
    water()
    quay()


def fountain():
    """The dry fountain basin on Town Hall Square: a low blue-stone ring, a concrete basin with leaves."""
    cx, cy, r = PLAN['fountain']
    z = tz(cx, cy)
    n = 16
    bk = bucket('GND', cell_of(cx, cy), 'bluestone')
    inner = bucket('GND', cell_of(cx, cy), 'concrete')
    for k in range(n):
        a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        o0 = (cx + r * math.cos(a0), cy + r * math.sin(a0))
        o1 = (cx + r * math.cos(a1), cy + r * math.sin(a1))
        i0 = (cx + (r - .35) * math.cos(a0), cy + (r - .35) * math.sin(a0))
        i1 = (cx + (r - .35) * math.cos(a1), cy + (r - .35) * math.sin(a1))
        bk.poly([(*o0, z - .1), (*o1, z - .1), (*o1, z + .45), (*o0, z + .45)])
        bk.poly([(*o0, z + .45), (*o1, z + .45), (*i1, z + .45), (*i0, z + .45)], [(0, 0), (1, 0), (1, .2), (0, .2)])
        bk.poly([(*i1, z + .45), (*i0, z + .45), (*i0, z + .1), (*i1, z + .1)])
        inner.poly([(cx, cy, z + .1), (*i0, z + .1), (*i1, z + .1)], [(cx / 2, cy / 2), (i0[0] / 2, i0[1] / 2),
                                                                      (i1[0] / 2, i1[1] / 2)])
        mid = ((o0[0] + o1[0] + i0[0] + i1[0]) / 4, (o0[1] + o1[1] + i0[1] + i1[1]) / 4)
        col_box(f'Fountain_{k}', (mid[0] - .2, mid[1] - .2, z - .2), (mid[0] + .2, mid[1] + .2, z + .45), 'concrete')


def water():
    poly = [tuple(p) for p in PLAN['river']]
    z = PLAN['water_z']
    bk = bucket('GND', ('water',), 'water')
    for t in TG.earclip(poly):
        pts = [poly[i] for i in t]
        if TG.area2(pts) < 0:
            pts = pts[::-1]
        bk.poly([(x, y, z) for x, y in pts], [(x / 8, y / 8) for x, y in pts])


def bank_segments():
    """The north bank's segments inside the slice, west to east, without the bridge's span."""
    nb = sorted(tuple(p) for p in PLAN['north_bank'])
    sl = PLAN['slice']
    x_min, x_max = min(p[0] for p in sl), max(p[0] for p in sl)
    out = []
    w_edge = br_pt(0, -BF['width'] / 2 - .4)
    e_edge = br_pt(0, BF['width'] / 2 + .4)
    for a, b in zip(nb, nb[1:]):
        a = (max(a[0], x_min), interp(nb, max(a[0], x_min)))
        b = (min(b[0], x_max), interp(nb, min(b[0], x_max)))
        if b[0] <= a[0] + .1:
            continue
        # cut the bridge's span (between its west and east edges where they meet the bank)
        xw, xe = min(w_edge[0], e_edge[0]) - 2.0, max(w_edge[0], e_edge[0]) + 6.0
        for s0, s1 in ((a[0], min(b[0], xw)), (max(a[0], xe), b[0])):
            if s1 > s0 + .3:
                out.append(((s0, interp(nb, s0)), (s1, interp(nb, s1))))
    return out


def quay():
    """The quay wall (stone ashlar from the river floor to the quay, a blue-stone coping), its collision, the
    steps down to the water (about every 120 m), mooring bollards and lamps along the edge."""
    wf = PLAN['water_floor']
    for a, b in bank_segments():
        L, u, inward, out = edge_frame(a, b)   # west -> east: inland (north) is to the left
        k = max(1, math.ceil(L / 4.0))
        for i in range(k):
            s0, s1 = L * i / k, L * (i + 1) / k
            p0 = (a[0] + u[0] * s0, a[1] + u[1] * s0)
            p1 = (a[0] + u[0] * s1, a[1] + u[1] * s1)
            z0 = tz(p0[0] + inward[0] * 2.6, p0[1] + inward[1] * 2.6)
            z1 = tz(p1[0] + inward[0] * 2.6, p1[1] + inward[1] * 2.6)
            cell = cell_of(*p0)
            # the face toward the river (outward = right of west->east = south)
            bucket('GND', cell, 'plinth').poly([(*p0, wf - .3), (*p1, wf - .3), (*p1, z1 - .05), (*p0, z0 - .05)])
            c0 = (p0[0] + inward[0] * .5, p0[1] + inward[1] * .5)
            c1 = (p1[0] + inward[0] * .5, p1[1] + inward[1] * .5)
            bucket('GND', cell, 'bluestone').poly([(*p0, z0 - .05), (*p1, z1 - .05), (*p1, z1 + .04), (*p0, z0 + .04)])
            bucket('GND', cell, 'bluestone').poly([(*p0, z0 + .04), (*p1, z1 + .04), (*c1, z1 + .04), (*c0, z0 + .04)],
                                                  [(0, 0), (s1 - s0, 0), (s1 - s0, .5), (0, .5)])
            # the wall's top is walkable quay: a slab from the face 1.8 m inland
            ring = [p0, p1, (p1[0] + inward[0] * 2.6, p1[1] + inward[1] * 2.6),
                    (p0[0] + inward[0] * 2.6, p0[1] + inward[1] * 2.6)]
            v = [(*q, z) for q, z in zip(ring, (z0, z1, z1, z0))] + [(*q, wf - 1.0) for q in ring]
            col_obj('Quay', v, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)],
                    'concrete')
        # bollards every 12 m, lamps every 24 m
        s = 4.0
        n = 0
        while s < L - 2:
            p = (a[0] + u[0] * s + inward[0] * .8, a[1] + u[1] * s + inward[1] * .8)
            z = tz(p[0] + inward[0] * .9, p[1] + inward[1] * .9)
            M = frame_matrix(p, u, z)
            e = put('bollard_stone', M, None, 'GND', cell_of(*p))
            kit_collision(e, M, 'Bollard')
            if n % 2 == 1:
                q = (a[0] + u[0] * s + inward[0] * 2.6, a[1] + u[1] * s + inward[1] * 2.6)
                Mq = frame_matrix(q, (-u[0], -u[1]), tz(*q))
                e = put('lamp_post', Mq, None, 'GND', cell_of(*q))
                kit_collision(e, Mq, 'QuayLamp')
            s += 12.0
            n += 1
    # the steps down to the water: 0.3 m risers along the wall, 1.2 m wide, on the river side
    for lad in PLAN['ladders']:
        x, y = lad['x'], lad['y']
        u = tuple(lad['dir'])
        out = (u[1], -u[0])
        top = tz(x - out[0] * 2.6, y - out[1] * 2.6)
        z = wf
        k = 0
        while z + .3 < top + .01:
            z += .3
            s0 = -2.0 + k * .28
            ring = [(x + u[0] * s0, y + u[1] * s0), (x + u[0] * (s0 + .28), y + u[1] * (s0 + .28)),
                    (x + u[0] * (s0 + .28) + out[0] * 1.2, y + u[1] * (s0 + .28) + out[1] * 1.2),
                    (x + u[0] * s0 + out[0] * 1.2, y + u[1] * s0 + out[1] * 1.2)]
            if TG.area2(ring) < 0:
                ring = ring[::-1]
            col_prism('Steps', ring, wf - .5, z, 'concrete')
            bk = bucket('GND', cell_of(x, y), 'bluestone')
            bk.poly([(*p, z) for p in ring], [(p[0], p[1]) for p in ring])
            for p, q in zip(ring, ring[1:] + ring[:1]):
                bk.poly([(*p, wf - .3), (*q, wf - .3), (*q, z), (*p, z)])
            k += 1
        lad['top_z'] = round(top, 3)
        lad['steps'] = k


def garden_walls():
    """Brick garden walls (2.2 m, a blue-stone coping) on the yard side of every public | yard boundary."""
    n = 0
    for line in PLAN['walls']:
        for a, b in zip(line, line[1:]):
            a, b = tuple(a), tuple(b)
            L, u, inward, out = edge_frame(a, b)
            if L < .2:
                continue
            m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
            left_public = is_public(m[0] + inward[0] * .6, m[1] + inward[1] * .6)
            side = 1 if not left_public else -1     # the wall goes on the yard side
            nrm = (inward[0] * side, inward[1] * side)
            za, zb = tz(*a) - .3, tz(*b) - .3
            h = 2.2
            cell = cell_of(*a)
            a2 = (a[0] + nrm[0] * .25, a[1] + nrm[1] * .25)
            b2 = (b[0] + nrm[0] * .25, b[1] + nrm[1] * .25)
            face = [(*a, za), (*b, zb), (*b, zb + h), (*a, za + h)]
            # the public face looks away from the yard
            fn = Vector(((b[0] - a[0]), (b[1] - a[1]), 0)).cross(Vector((0, 0, 1)))
            if fn.x * nrm[0] + fn.y * nrm[1] > 0:
                face = face[::-1]
            bucket('GND', cell, 'wv_brick_red_stretcher').poly(face)
            bucket('GND', cell, 'bluestone').poly([(*a, za + h), (*b, zb + h), (*b2, zb + h), (*a2, za + h)][::-1]
                                                  if fn.x * nrm[0] + fn.y * nrm[1] > 0 else
                                                  [(*a, za + h), (*b, zb + h), (*b2, zb + h), (*a2, za + h)],
                                                  [(0, 0), (L, 0), (L, .25), (0, .25)])
            col_oriented('GardenWall', a, b, .25, za - .3, za + h, 'brick', side=side)
            n += 1
    return n


def far_ground():
    """The ground round and between everything (4 m grid, 6 cm under the town's surfaces): pavers in the town,
    grass on the French bank; none over the river or on the public ground."""
    ox, oy = FAR['origin']
    c = FAR['cell']
    for r in range(FAR['ny'] - 1):
        for k in range(FAR['nx'] - 1):
            x, y = ox + (k + .5) * c, oy + (r + .5) * c
            cls = FCLS[r, k]
            if cls == 0 or FCLS[r + 1, k] == 0 or FCLS[r, k + 1] == 0 or FCLS[r + 1, k + 1] == 0:
                continue
            if is_public(x, y):
                continue
            mat = 'wv_pavers_herringbone' if cls == 1 else 'grass_verge_weeds'
            q = [(x - c / 2, y - c / 2), (x + c / 2, y - c / 2), (x + c / 2, y + c / 2), (x - c / 2, y + c / 2)]
            zs = [FZ[r, k], FZ[r, k + 1], FZ[r + 1, k + 1], FZ[r + 1, k]]
            # inside the slice the height field is truer (flattened under the buildings)
            if TER['origin'][0] < x < TER['origin'][0] + TER['nx'] - 2 and TER['origin'][1] < y < TER['origin'][1] + TER['ny'] - 2:
                zs = [tz(*p) for p in q]
            rep = 2.0
            bucket('GND', ('far', math.floor(x / 120), math.floor(y / 120)), mat).poly(
                [(qx, qy, z - .06) for (qx, qy), z in zip(q, zs)], [(qx / rep, qy / rep) for qx, qy in q])


# ------------------------------------------------------------------------------------------------ bounds
def bounds():
    """The slice's bounds: a player clip wall on every edge of the outline (outside it), and the ceiling."""
    sl = [tuple(p) for p in PLAN['slice']]
    for a, b in zip(sl, sl[1:] + sl[:1]):
        # counter-clockwise outline: outside is to the right
        col_oriented('Bounds', a, b, .6, -14.0, CEIL + 2, 'concrete', kind='player_clip', side=-1)
    xs = [p[0] for p in sl]
    ys = [p[1] for p in sl]
    col_box('Ceiling', (min(xs) - 2, min(ys) - 2, CEIL), (max(xs) + 2, max(ys) + 2, CEIL + 1.0), 'concrete',
            kind='player_clip')
    for x0, y0, x1, y1 in PLAN['clip_rects']:
        col_box('Clip', (x0, y0, -14.0), (x1, y1, CEIL), 'concrete', kind='player_clip')


# ------------------------------------------------------------------------------------------------ placements
def placements():
    cat = {r['id']: r for r in json.loads(CATALOG.read_text(encoding='utf-8'))['props']}
    inst = []
    for p in PLAN['props']:
        assert p['prop'] in cat, p['prop']
        z = tz(p['x'], p['y'])
        inst.append(dict(id=p['id'], prop_id=p['prop'], position=[p['x'], p['y'], round(z, 4)], yaw_deg=p['yaw'],
                         scale=1.0, lootable=False, locked=True, mode='all'))
    for pid, iid, x, y, z, yaw in SHOP_PROPS:
        assert pid in cat, pid
        inst.append(dict(id=iid, prop_id=pid, position=[round(x, 3), round(y, 3), round(z, 4)], yaw_deg=round(yaw, 1),
                         scale=1.0, lootable=False, locked=True, mode='all'))
    spawns = []
    for i, s in enumerate(PLAN['spawns']):
        team = s['team']
        spawns.append(dict(id=f"spawn_{(team or 'ffa').lower()}_{i}", position=[s['x'], s['y'], round(tz(s['x'], s['y']), 4)],
                           yaw_deg=s['yaw'], mode='all' if team else 'ffa', team=team, locked=True))
    bx, by = PLAN['border_post']
    extracts = [dict(id='x3_border_post', name='Border Post', position=[bx, by, round(tz(bx, by), 4)], yaw_deg=0.0,
                     shape='sphere', radius_m=6.0, kind='conditional', mode='extraction', locked=True)]
    return dict(schema=1, map_id=MAP_ID, frame='design metres east X north Y up Z', origin=[0.0, 0.0, 0.0],
                instances=inst, player_clips=[], spawns=spawns, extracts=extracts)


# ------------------------------------------------------------------------------------------------ export
def lod_name(part, cell, key):
    tag = '_'.join(str(c) for c in cell)
    mat = material(key).name.removeprefix('M_WV_').removeprefix('M_WT_').removeprefix('M_')
    if part == 'L0':
        return f'LOD0_0_{LOD0_END:g}_c{tag}_{mat}'
    if part == 'L1':
        return f'LOD1_{LOD0_END:g}_{LOD1_END:g}_c{tag}'
    if part == 'L2':
        return f'LOD2_{LOD1_END:g}_inf_c{tag}'
    if part == 'B1':
        return f'LOD1_0_{LOD1_END:g}_b{tag}'
    if part == 'B2':
        return f'LOD2_{LOD1_END:g}_inf_b{tag}'
    if part == 'LM':
        return f'LMK_{tag}_{mat}'
    return f'GND_{tag}_{mat}'


FILE_OF = {'L0': 'houses_lod0', 'L1': 'houses_lod1', 'L2': 'houses_lod2', 'B1': 'houses_lod1', 'B2': 'houses_lod2',
           'LM': 'landmarks', 'GND': 'ground'}


def join_buckets():
    """One mesh object per bucket: the generic polygons plus the kit pieces, world UVs, the origin at the cell
    centre (the game's LOD distance is to it)."""
    coll = K.bc.collection('WT_Export')
    objs = {}
    for (part, cell, key), bk in sorted(BUCKETS.items(), key=lambda kv: str(kv[0])):
        if not bk.f and not bk.kit:
            continue
        m = material(key)
        rep = m.get('repeat_m', 1.0)
        bm = bmesh.new()
        if bk.f:
            me0 = bpy.data.meshes.new('tmp')
            me0.from_pydata([tuple(v) for v in bk.v], [], bk.f)
            uvl = me0.uv_layers.new(name='UVMap')
            colattr = me0.color_attributes.new('Col', 'FLOAT_COLOR', 'CORNER') if key == 'lod' else None
            for poly, uvs, col in zip(me0.polygons, bk.uv, bk.col):
                pts = [Vector(bk.v[vi]) for vi in poly.vertices]
                if uvs is None or uvs == [(0.0, 0.0)] * len(pts):
                    n = K.newell(pts)
                    uvs = K.box_uv(pts, n.normalized() if n.length > 1e-12 else Vector((0, 0, 1)), rep)
                for li, uv in zip(range(poly.loop_start, poly.loop_start + poly.loop_total), uvs):
                    uvl.data[li].uv = uv
                    if colattr is not None:
                        c = col or (1, 1, 1)
                        colattr.data[li].color = (c[0], c[1], c[2], 1.0)
            bm.from_mesh(me0)
            bpy.data.meshes.remove(me0)
        for me, M in bk.kit:
            n0 = len(bm.verts)
            bm.from_mesh(me)
            bm.verts.ensure_lookup_table()
            bmesh.ops.transform(bm, matrix=M, verts=bm.verts[n0:])
        name = lod_name(part, cell, key)
        me = bpy.data.meshes.new(name)
        bm.to_mesh(me)
        bm.free()
        me.materials.clear()
        me.materials.append(m)
        for p in me.polygons:
            p.material_index = 0
        ob = bpy.data.objects.new(name, me)
        coll.objects.link(ob)
        ob['wt_part'] = part
        objs.setdefault(FILE_OF[part], []).append(ob)
    allobs = [o for v in objs.values() for o in v]
    A.world_uv(allobs)
    # origins at the cell centres
    for o in allobs:
        cell = None
        n = o.name
        if n.startswith('LOD') or n.startswith('GND_') or n.startswith('LMK_'):
            vs = o.data.vertices
            if not len(vs):
                continue
            co = np.empty(len(vs) * 3)
            vs.foreach_get('co', co)
            co = co.reshape(-1, 3)
            if n.startswith('LOD'):
                c = Vector(((np.floor(co[:, 0].mean() / LOD_CELL) + .5) * LOD_CELL,
                            (np.floor(co[:, 1].mean() / LOD_CELL) + .5) * LOD_CELL, 0.0))
            else:
                c = Vector((float(co[:, 0].mean()), float(co[:, 1].mean()), 0.0))
            o.data.transform(Matrix.Translation(-c))
            o.location = c
    return objs


def export_glb(path, obs):
    C.audit_visuals(obs)
    bpy.ops.object.select_all(action='DESELECT')
    for o in obs:
        o.hide_set(False)
        o.hide_viewport = False
        o.select_set(True)
    bpy.context.view_layer.objects.active = obs[0]
    bpy.ops.export_scene.gltf(filepath=str(path), export_format='GLB', use_selection=True, export_apply=True,
                              export_yup=True, export_normals=True, export_tangents=True, export_extras=True,
                              export_lights=False, export_image_format='AUTO', export_vertex_color='NAME',
                              export_vertex_color_name='Col', export_all_vertex_colors=False,
                              export_import_convert_lighting_mode='RAW')
    externalize(path)


SHOWHOME_TEX = ROOT / 'assets/maps/showhome/textures/v2'


def externalize(path):
    """Images become URIs: the kit's family PNGs, or (ground overlays) Showhome v2's; the GLB keeps geometry."""
    j, buf = K.glb_read(path)
    views = set()
    import os
    for im in j.get('images', []):
        src = K.TEX / (im['name'] + '.png')
        if not src.exists():
            src = SHOWHOME_TEX / (im['name'] + '.png')
        assert src.exists(), f'{im["name"]}: not a kit or Showhome texture'
        if 'bufferView' in im:
            views.add(im.pop('bufferView'))
        im['uri'] = Path(os.path.relpath(src, Path(path).parent)).as_posix()
        im.pop('mimeType', None)
    new, kept, remap = bytearray(), [], {}
    for i, v in enumerate(j.get('bufferViews', [])):
        if i in views:
            continue
        new.extend(b'\0' * ((-len(new)) % 4))
        off = len(new)
        new.extend(buf[v.get('byteOffset', 0):v.get('byteOffset', 0) + v['byteLength']])
        remap[i] = len(kept)
        kept.append(dict(v, buffer=0, byteOffset=off))
    for a in j.get('accessors', []):
        if 'bufferView' in a:
            a['bufferView'] = remap[a['bufferView']]
    j['bufferViews'] = kept
    j['buffers'] = [{'byteLength': len(new)}]
    K.glb_save(path, j, bytes(new))


def tri_count(obs):
    n = 0
    for o in obs:
        o.data.calc_loop_triangles()
        n += len(o.data.loop_triangles)
    return n


def budget(objs):
    """Triangles and draw calls in view at the worst spots (every object whose LOD range holds the camera), and
    totals per file."""
    rows = []
    for f, obs in objs.items():
        for o in obs:
            o.data.calc_loop_triangles()
            n = o.name.split('_')
            rng = (0.0, 1e9)
            if n[0].startswith('LOD'):
                rng = (float(n[1]), 1e9 if n[2] == 'inf' else float(n[2]))
            rows.append((o, len(o.data.loop_triangles), rng))
    spots = {'town_hall_square': (35, 40, 1.7), 'leiestraat': (-20, -40, 1.7), 'church_square': (-95, -95, 1.7),
             'market_square': (26, 224, 1.7), 'bridge': (-17, -154, 1.7), 'belfry': (-176, -98, 31.0)}
    out = {}
    for k, (x, y, z) in spots.items():
        tri = draws = 0
        for o, t, (r0, r1) in rows:
            d = (Vector((x, y, z)) - o.location).length
            if r0 <= d < r1:
                tri += t
                draws += 1
        out[k] = dict(triangles=tri, draws=draws)
    totals = {f: dict(objects=len(obs), triangles=tri_count(obs)) for f, obs in objs.items()}
    return dict(spots=out, files=totals)


# ------------------------------------------------------------------------------------------------ render
VIEWS = {  # eye, target, lens: the reference photos' spots (LANDMARKS.md, REFERENCE_BOARD.jpg)
    'thumbnail': ((-12.0, -160.0, 1.9), (-80.0, -105.0, 14.0), 26),
    'town_hall_square': ((52.0, 46.0, 1.7), (12.0, 4.0, 5.0), 24),       # photo 1: the town hall from the square
    'leiestraat': ((24.0, -6.0, 1.7), (-120.0, -92.0, 12.0), 26),        # photo 7: down Leiestraat to the church
    'bridge': ((-8.0, -170.0, 1.7), (-75.0, -85.0, 14.0), 24),           # photo 13: from the deck, the tower ahead-left
    'market_square': ((18.0, 206.0, 1.7), (22.0, 262.0, 7.0), 22),       # photo 9/10: Steenakker's north side
    'church_square': ((-62.0, -96.0, 1.7), (-176.0, -98.0, 22.0), 24),   # photo 6/8: the apse and the tower
    'aerial': ((-40.0, -330.0, 210.0), (-30.0, 40.0, 0.0), 30),
}


def import_props_for_render(inst):
    cat = {r['id']: r for r in json.loads(CATALOG.read_text(encoding='utf-8'))['props']}
    cache = {}
    for row in inst:
        pid = row['prop_id']
        if pid not in cache:
            before = set(bpy.data.objects)
            try:
                bpy.ops.import_scene.gltf(filepath=str(ROOT / 'game/assets' / cat[pid]['glb']))
            except RuntimeError as e:
                print('PREVIEW: cannot show', pid, e, flush=True)
                cache[pid] = None
                continue
            new = [o for o in set(bpy.data.objects) - before]
            root = bpy.data.objects.new('PROTO_' + pid, None)
            bpy.context.scene.collection.objects.link(root)
            for o in new:
                if o.parent is None:
                    o.parent = root
            root.location = (0, 0, -1000)
            cache[pid] = (root, new)
        if cache[pid] is None:
            continue
        root, new = cache[pid]
        inst_root = bpy.data.objects.new('PROP_' + row['id'], None)
        bpy.context.scene.collection.objects.link(inst_root)
        inst_root.instance_type = 'COLLECTION'
        coll = bpy.data.collections.get('PROTO_C_' + pid)
        if coll is None:
            coll = bpy.data.collections.new('PROTO_C_' + pid)
            for o in new:
                coll.objects.link(o)
            root.location = (0, 0, 0)
        inst_root.instance_collection = coll
        inst_root.location = row['position']
        inst_root.rotation_euler = (0, 0, math.radians(row['yaw_deg']))
    for pid, v in cache.items():
        if v:
            for o in v[1]:
                for c in list(o.users_collection):
                    if not c.name.startswith('PROTO_C_'):
                        c.objects.unlink(o)


def render(views, samples, objs):
    for f, obs in objs.items():
        for o in obs:
            hide = o.name.startswith('LOD1_7') or o.name.startswith('LOD2_')
            o.hide_render = hide
    cam = C.stage()
    sc = bpy.context.scene
    sc.cycles.samples = samples
    sc.cycles.device = 'CPU'
    for name in views:
        eye, tgt, lens = VIEWS[name]
        if name != 'aerial' and not is_public(eye[0], eye[1]):
            # a view from the street: the nearest public point
            for rad in [r * .5 for r in range(1, 40)]:
                hit = next(((eye[0] + rad * math.cos(a / 8 * math.pi), eye[1] + rad * math.sin(a / 8 * math.pi))
                            for a in range(16) if is_public(eye[0] + rad * math.cos(a / 8 * math.pi),
                                                            eye[1] + rad * math.sin(a / 8 * math.pi))), None)
                if hit:
                    print('VIEW', name, 'moved to', hit, flush=True)
                    eye = (hit[0], hit[1], eye[2])
                    break
        if name in ('bridge', 'thumbnail'):
            sdeck = (eye[0] - BF['north'][0]) * BF['u'][0] + (eye[1] - BF['north'][1]) * BF['u'][1]
            eye = (eye[0], eye[1], DECK[0](sdeck) + eye[2])
        elif name != 'aerial':
            eye = (eye[0], eye[1], tz(eye[0], eye[1]) + eye[2])
        rx, ry = (960, 540) if name == 'thumbnail' else (1280, 720)
        sc.render.resolution_x, sc.render.resolution_y = rx, ry
        cam.location = eye
        cam.rotation_euler = (Vector(tgt) - Vector(eye)).to_track_quat('-Z', 'Y').to_euler()
        cam.data.type = 'PERSP'
        cam.data.lens = lens
        cam.data.clip_end = 3000
        sc.render.filepath = str(OUT / 'thumbnail.png' if name == 'thumbnail' else PREVIEW / f'town_{name}.png')
        bpy.ops.render.render(write_still=True)
        print('RENDER', name, flush=True)
    if 'top' in views or not views:
        pass


def render_top(samples):
    cam = bpy.context.scene.camera
    sc = bpy.context.scene
    sl = PLAN['slice']
    xs = [p[0] for p in sl]
    ys = [p[1] for p in sl]
    cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
    cam.data.type = 'ORTHO'
    cam.data.ortho_scale = max(max(xs) - min(xs), max(ys) - min(ys)) + 30
    cam.location = (cx, cy, 300)
    cam.rotation_euler = (0, 0, 0)
    sc.render.resolution_x, sc.render.resolution_y = 1400, 1800
    cam.data.ortho_scale = (max(ys) - min(ys) + 30)
    sc.cycles.samples = samples
    sc.render.filepath = str(PREVIEW / 'town_top.png')
    bpy.ops.render.render(write_still=True)
    print('RENDER top', flush=True)


# ------------------------------------------------------------------------------------------------ main
def main():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    samples = int(a[a.index('--samples') + 1]) if '--samples' in a else 24
    views = a[a.index('--views') + 1].split(',') if '--views' in a else list(VIEWS)
    K.bc.reset_scene()
    t0 = time.time()

    def stamp(what):
        print(f'[{time.time() - t0:7.1f} s] {what}', flush=True)
    for B in PLAN['buildings']:
        over = None
        if B['landmark'] == 'town_hall':
            over = dict(storeys=2, gf_h=4.2, uf_h=4.2, skin='wv_brick_painted_white', windows=['sash', 'sash_curtain'],
                        door='door_front', rise=max(2.0, (B['ridge_data'] or 12.2) - 9.0),
                        roof='wv_roof_slate', swap=dict(brick='wv_brick_painted_white', brick_low='wv_brick_painted_white',
                                                        roof='wv_roof_slate', door='wv_wood_paint_green'))
        elif B['landmark'] == 'turret':
            over = dict(storeys=5, gf_h=3.3, uf_h=3.0, skin='wv_brick_red_soot', rise=2.0, no_cornice=True,
                        roof='wv_roof_slate',
                        swap=dict(brick='wv_brick_red_soot', brick_low='wv_brick_red_soot', roof='wv_roof_slate',
                                  door='wv_wood_paint_oxblood'))
        build_house(B, over)
    stamp(f'buildings: {len(HOUSES)} ({STATS["facades"]} kit facades, {STATS["shops"]} shops), '
          f'{sum(len(b.kit) for b in BUCKETS.values())} kit instances')
    for D in PLAN['backdrop']:
        build_backdrop(D)
    stamp(f'backdrop: {len(PLAN["backdrop"])}')
    DECK[0] = bridge()
    church_simple(PLAN['landmarks']['church'][0])
    stamp('landmarks')
    ground_base()
    ground_detail()
    nwalls = garden_walls()
    far_ground()
    stamp(f'ground ({nwalls} garden wall runs)')
    bounds()
    cols = [o for o in bpy.data.objects if o.name.startswith('COL_')]
    for o in cols:
        o.hide_render = True
    rows = C.collision_rows(cols)
    stamp(f'collision: {len(rows)} volumes')
    OUT.mkdir(parents=True, exist_ok=True)
    PREVIEW.mkdir(parents=True, exist_ok=True)
    TM.write_compact(OUT / 'collision.json', dict(schema=1, frame='design metres east X north Y up Z', map_id=MAP_ID,
                                                  plane_convention='inside: dot(normal,point) <= d', volumes=rows))
    doc = placements()
    C.write(OUT / 'placements.json', doc)
    (OUT / 'terrain.json').write_text(json.dumps(dict(
        origin=TER['origin'], cell=TER['cell'], nx=TER['nx'], ny=TER['ny'], file='terrain.bin', encoding='f32le',
        rows='south to north, x east within a row', frame='design metres; z = TAW - %.1f' % PLAN['z0_taw']),
        indent=1) + '\n', encoding='utf-8')
    objs = join_buckets()
    stamp('joined: ' + ', '.join(f'{k} {len(v)}' for k, v in objs.items()))
    for f, obs in objs.items():
        export_glb(OUT / f'{f}.glb', obs)
    stamp('exported')
    bud = budget(objs)
    report = dict(
        map_id=MAP_ID, title=PLAN['title'], frame=PLAN['frame'], note=PLAN['note'], origin=[0.0, 0.0, 0.0],
        z0_taw=PLAN['z0_taw'], ceiling=CEIL, kill_z=PLAN['kill_z'], water_z=PLAN['water_z'],
        slice=PLAN['slice'], pocket=PLAN['pocket'], border_post=PLAN['border_post'], callouts=PLAN['callouts'],
        lod=dict(cell_m=LOD_CELL, lod0_end_m=LOD0_END, lod1_end_m=LOD1_END), houses=HOUSES, shops=SHOPS,
        ladders=PLAN['ladders'], spawns=doc['spawns'], extracts=doc['extracts'], tower=TOWER,
        north_bank=PLAN['north_bank'],
        bridge=dict(PLAN['bridge_frame']),
        counts=dict(houses=len(HOUSES), backdrop=len(PLAN['backdrop']), shops=len(SHOPS), facades=STATS['facades'],
                    kit_instances=sum(len(b.kit) for b in BUCKETS.values()), collision_volumes=len(rows),
                    clip_rects=len(PLAN['clip_rects']), props=len(doc['instances']), garden_wall_runs=nwalls),
        budget=bud)
    C.write(OUT / 'layout.json', report)
    print('WERVIK_TOWN built:', json.dumps(report['counts']), json.dumps(bud), flush=True)
    if '--render' in a:
        import_props_for_render(doc['instances'])
        render([v for v in views if v in VIEWS], samples, objs)
        render_top(max(8, samples // 2))
    if '--save' in a:
        bpy.ops.wm.save_as_mainfile(filepath=str(HERE / 'wervik_town.blend'), compress=True)
    print('WERVIK_TOWN_READY', flush=True)


if __name__ == '__main__':
    main()
