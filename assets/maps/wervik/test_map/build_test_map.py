"""WERVIK (TEST): a small, made-up street block for the game, assembled only from the Wervik town kit.

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup \
      -P assets/maps/wervik/test_map/build_test_map.py -- [--render] [--samples 32] [--save]

This is NOT real Wervik geography (no OSM, GRB or other data): an invented terraced street on the demo block's
cross-section (assets/maps/wervik/kit/_src/build_demo.py), about 120 x 64 m of play space (130 x 82 m with the
closing terraces). Design frame: x east, y north, z up, metres; the game's Bevy frame is (x, z, -y), origin 0.

  - The main street runs east-west: pavements, granite kerbs, gutters, a patched asphalt road, a cobbled parking
    strip with parked cars, painted markings and a zebra crossing.
  - Terraced houses line both sides; a side street cuts each row; back lanes run behind both rows; a car park opens
    the south row near the east end.
  - The market square is the north-east corner (border-banded slabs, fan setts, a railed lost monument, lamps,
    benches, planters, bollards).
  - Closing terraces shut the west end, the east end and the square's north side, so no street ends in the void.
  - Two corner shops are open: shop fronts whose door hangs open (the kit's broken state), a ground floor with a
    counter, gondola shelves and a drinks fridge (catalog props), and a second shop front on the side street (so
    neither is a dead end). Every other house is shut: a player clip fills it to the ceiling, behind its brick face.
  - Team A spawns at the west end, team B in the square (TDM); FFA uses both pools.

Writes assets/maps/wervik/test_map/out/:
  houses.glb       facades, roofs, shells and the kit's street furniture, joined per material and 24 m tile
  ground.glb       roads, pavements, kerbs, gutters, setts, paving and the road-marking decals
  collision.json   convex volumes in the design frame (CollisionDocument schema 1): the kit pieces' COL_ volumes,
                   ground slabs, house clips, the open shops' ceilings, the map bounds and ceiling
  placements.json  catalog props (cars, bins, junk, barricades, the shops' furniture) and the spawns (Placements)
  layout.json      the layout report (bounds, houses, shops, spawns, counts) for deploy.py and the game's tests
with --render: out/thumbnail.png (the map card's source) and _preview/test_map_*.png; with --save: test_map/wervik_test.blend.
Images in the GLBs point at the kit's family PNGs (../../kit/textures); assets/maps/wervik/deploy.py stages them.
"""
import json
import math
import random
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / 'kit' / '_src'))
import kit_common as K  # noqa: E402
import kit_pieces as KP  # noqa: E402
import assemble as A  # noqa: E402

C = K.C
ROOT = K.ROOT
OUT = HERE / 'out'
PREVIEW = HERE / '_preview'
CATALOG = ROOT / 'game/assets/props/catalog.json'

MAP_ID = 'wervik'   # the game's map id (vetf_sim::maps::wervik::MAP_ID; `wervik_test` is an alias)
G = K.G
W4, W6 = 6 * G, 9 * G
DT = K.HOUSE_D + K.WALL_T          # 9.3: a house's footprint depth, brick face to the back wall's outer face

# ------------------------------------------------------------------------------------------------ the layout
# Every block edge below is a whole number of kit modules apart (houses are 4.05 or 6.075 m wide), so terraces meet
# back to back at the corners and no street ends in a gap.
YN, YS = 46.0, 33.6                # the main street's north / south facade lines (12.4 m apart, as the demo)
X_ROWS = 12.0                      # the main-street rows start here (the west cross street is x 0..12)
LANE_N = (55.0, 64.0)              # north back lane (its south edge runs under the house backs)
LANE_S = (15.4, 24.6)              # south back lane (its north edge runs under the house backs)
X_EAST = 119.0                     # the east terrace's brick face
Y_NORTH = LANE_N[1] + 3 * W6       # 82.225: the square's north terrace (the square's west terrace is 3 x W6 long)
BOUNDS = (0.0, LANE_S[0], X_EAST, Y_NORTH)   # play area x0, y0, x1, y1 (the closing terraces' brick faces)
CEIL = 18.0                        # player ceiling (above every roof; house clips run up to it)
KILL_Z = -10.0
ROAD = dict(x0=2.25, x1=116.75)    # the lowered carriageway's ends (end kerbs at 2.1..2.25 and 116.75..116.9)
TILE = 24.0                        # visual meshes are joined per material within TILE x TILE m cells

SKINS = ['red_flemish', 'yellow_flemish', 'painted_white', 'red_soot', 'yellow_stretcher', 'render_spalled',
         'painted_bone_peeling', 'red_stretcher', 'yellow_stained', 'painted_sage', 'render', 'painted_bone']
ROOFS = ['pantile_moss', 'slate', 'pantile', 'slate_moss']
WINDOWS = [['sash', 'sash_broken', 'sash'], ['casement', 'casement', 'sash_curtain', 'casement_broken'],
           ['boarded', 'sash', 'boarded', 'sash_broken'], ['sash', 'sash_curtain', 'sash'],
           ['casement_broken', 'casement', 'boarded', 'casement']]
DOORS = ['door_front', 'door_front_red', 'door_front_boarded', 'door_front']   # shut doors only
PAINT = ['green', 'oxblood', 'green_faded', 'oxblood_faded', 'cream']


def house_spec(W, k, storeys=None, **over):
    """A terraced house of width W4 or W6, its look picked from k (deterministic)."""
    st = storeys or (3 if k % 3 == 1 else 2)
    if abs(W - W4) < 1e-6:
        gf, uf = [['door', '1w'], ['1w', 'door']][k % 2], ['2w']
        top = ['gable_stepped', 'gable_spout', 'gable_pitched', 'cornice'][k % 4]
    else:
        gf = [['1w', 'door', '1w'], ['carriage', 'door', '1g'], ['door', '2w'], ['1w', 'door', '1w']][k % 4]
        uf = ['3w']
        top = ['cornice', 'gable_stepped', 'cornice', 'gable_pitched', 'gable_spout'][k % 5]
    s = dict(width=W, storeys=st, skin=SKINS[k % len(SKINS)], damp=k % 3 == 0, gf=gf, uf=uf, top=top,
             roof=ROOFS[k % 4], windows=WINDOWS[k % 5], door=DOORS[k % 4], door_paint=PAINT[k % 5])
    if k % 3 != 2:
        s['chimney'] = 'left' if k % 2 else 'right'
    if top == 'cornice' and k % 2 == 0:
        s['dormer'] = ['dormer_pitched', 'dormer_flat', 'dormer_pitched_broken'][k % 3]
    if 'carriage' in gf:
        s['carriage'] = ['door_carriage', 'door_shutter'][k % 2]
    if k % 4 == 1:
        s['downpipe'] = 'right'
    if k % 5 == 2:
        s['lamp'], s['lamp_x'] = True, round(W / 2 if abs(W - W4) < 1e-6 else 2.025, 3)
    s.update(over)
    return s


def back_spec(W, k, **over):
    """A house whose front faces out of the map: blank bays (cheap), its back wall (seen from a lane) is the shell's."""
    bays = ['2g'] * 3 if abs(W - W4) < 1e-6 else ['2g'] * 4 + ['1g']
    s = dict(width=W, storeys=2 + (k % 3 == 0), skin=SKINS[(k * 5) % len(SKINS)], gf=bays, uf=bays,
             top=['cornice', 'gable_pitched', 'gable_stepped', 'cornice'][k % 4], roof=ROOFS[(k + 1) % 4])
    if k % 2 == 0:
        s['chimney'] = 'right'
    s.update(over)
    return s


def open_shop(name, W):
    """A shop front whose door hangs open (the kit's broken state), without its built-in counter and wall shelving:
    the catalog's shop_counter and shop_shelf furnish the room instead, and the room runs on to the back wall."""
    P = KP.shopfront(name, W, 'broken')
    keep = []
    for pts, uv in P.polys.get('shelf', []):
        ys = [p.y for p in pts]
        if min(ys) >= 2.1 - 1e-6 and max(ys) <= 3.36:
            continue
        keep.append((pts, uv))
    P.polys['shelf'] = keep
    P.cols = [c for c in P.cols if c['name'] != 'Counter']
    P.meta['open_door'] = True
    return P


for _n, _w in (('shop_front_4_open', W4), ('shop_front_6_open', W6)):
    KP.PIECES[_n] = ('shop', (lambda n=_n, w=_w: open_shop(n, w)))
    A.SHOP_W[_n] = _w


# The kit's realize() and local_sockets() update the whole view layer for every piece, which is fine for a demo
# row and quadratic for a map (a few thousand pieces). Same results without the per-piece update: realize() as in
# kit_common minus the update, and the socket's place in the house frame is its piece root's matrix times its own
# (both parented without an inverse). One update runs before anything reads world matrices (world_uv).
def _realize_fast(piece, loc=(0, 0, 0), collection=None):
    col = collection or K.bc.collection('WVK_' + piece.category)
    root = bpy.data.objects.new('WVK_' + piece.name, None)
    col.objects.link(root)
    root.empty_display_size = .3
    root['kit_piece'] = piece.name
    root['category'] = piece.category
    for k, v in piece.meta.items():
        root[k] = json.dumps(v) if isinstance(v, (dict, list)) else v
    if piece.size:
        root['size_m'] = list(piece.size)
    meshes = []
    for mk, polys in piece.polys.items():
        ob = K.build_object('WVK_' + piece.name + '_' + mk, polys, mk)
        for c in list(ob.users_collection):
            c.objects.unlink(ob)
        col.objects.link(ob)
        ob.parent = root
        meshes.append(ob)
    cols = []
    for c in piece.cols:
        co = C.col_mesh(piece.name + '_' + c['name'], c['verts'], c['faces'], c['phys'], c['kind'], c['walkable'])
        co.parent = root
        cols.append(co)
    for name, p, yaw, props in piece.sockets:
        e = bpy.data.objects.new('WVK_SOCKET_' + piece.name + '_' + name, None)
        col.objects.link(e)
        e.location = p
        e.rotation_euler = (0, 0, math.radians(yaw))
        for k, v in props.items():
            e[k] = v
        e.parent = root
    root.location = loc
    return root, meshes, cols


def _local_sockets(root, house_root):
    out = []
    for o in root.children:
        if o.type == 'EMPTY' and o.name.startswith('WVK_SOCKET_') and 'opening' in o.name:
            M = root.matrix_basis @ o.matrix_basis
            out.append((o.get('kind'), M.translation.copy(), math.degrees(M.to_euler().z)))
    return out


K.realize = _realize_fast
A.local_sockets = _local_sockets
# The window inserts seed their wear from hash(name), which Python salts per process: a stable hash makes every
# build of the map the same (the GLBs only change when the layout or the kit does).
KP.hash = lambda s: __import__('zlib').crc32(str(s).encode())


def write_compact(path, data):
    """JSON without indentation and with vertices rounded to a micrometre (the collision is a few thousand volumes)."""
    def tidy(v):
        if isinstance(v, float):
            return round(v, 6)
        if isinstance(v, dict):
            return {k: tidy(x) for k, x in v.items()}
        if isinstance(v, (list, tuple)):
            return [tidy(x) for x in v]
        return v
    Path(path).write_text(json.dumps(tidy(C.plain(data)), separators=(',', ':')) + '\n', encoding='utf-8')


# ------------------------------------------------------------------------------------------------ frames
def frame_matrix(loc, yaw):
    return Matrix.Translation(Vector(loc)) @ Matrix.Rotation(math.radians(yaw), 4, 'Z')


def world_box(M, lo, hi):
    """World AABB of a frame box (yaw is a multiple of 90 degrees, so it is exact)."""
    pts = [M @ Vector((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])]
    return ([min(p[k] for p in pts) for k in range(3)], [max(p[k] for p in pts) for k in range(3)])


HOUSES = []      # every placed house: tag, kind, world footprint, top, shop flag
SHOPS = []       # the open shops: tag, interior box, entrances


def place_house(B, spec, tag, loc, yaw, kind, shop=False):
    hr, top = A.house(B, dict(spec, x0=0.0), tag, loc=loc, yaw=yaw)
    side = spec.get('side')
    Ws = sum(A.bay_width(b) for b in side['gf']) if side else 0.0
    D = spec.get('depth', (G + Ws) if side else K.HOUSE_D)
    Wt = spec['width'] + (G if side else 0.0)
    M = frame_matrix(loc, yaw)
    lo, hi = world_box(M, (0, 0, 0), (Wt, D + K.WALL_T, CEIL))
    HOUSES.append(dict(tag=tag, kind=kind, yaw=yaw, loc=list(loc), width=round(Wt, 4), depth=round(D + K.WALL_T, 4),
                       footprint=[round(lo[0], 4), round(lo[1], 4), round(hi[0], 4), round(hi[1], 4)],
                       wall_top=round(top, 3), storeys=spec['storeys'], shop=shop))
    return dict(M=M, Wt=Wt, D=D, top=top, hr=hr)


def row_along_x(B, x, y, yaw, specs, tag, kind, shops=()):
    """Houses side by side from x eastward. yaw 0: facades on y facing south; yaw 180: facing north."""
    out = []
    for i, s in enumerate(specs):
        Wt = s['width'] + (G if s.get('side') else 0.0)
        loc = (x, y, 0) if yaw == 0 else (x + Wt, y, 0)
        out.append(place_house(B, s, f'{tag}{i + 1}', loc, yaw, kind, shop=i in shops))
        x += Wt
    return x, out


def row_along_y(B, x, y, yaw, specs, tag, kind):
    """Houses side by side along y. yaw 90: facades on x facing east, running north from y; yaw -90: facing west,
    running south from y."""
    for i, s in enumerate(specs):
        place_house(B, s, f'{tag}{i + 1}', (x, y, 0), yaw, kind)
        y += s['width'] if yaw == 90 else -s['width']
    return y


# ------------------------------------------------------------------------------------------------ ground
GROUND = []      # (family, x0, y0, x1, y1, z_top): the visual surfaces, also used for prop heights
COL_N = [0]


def col(name, lo, hi, phys, kind='solid', walkable=True):
    COL_N[0] += 1
    return C.col_box(f'WT_{name}_{COL_N[0]}', tuple(lo), tuple(hi), phys, kind, walkable)


def ground(B):
    P = K.Piece('ground', 'ground')

    def surf(fam, x0, y0, x1, y1, z=0.0, depth=.25):
        P.box(fam, (x0, y0, z - depth), (x1, y1, z), faces=('+z',))
        GROUND.append((fam, x0, y0, x1, y1, z))

    def kerb(x0, y0, x1, y1):
        P.box('wv_kerb_granite', (x0, y0, -.3), (x1, y1, 0.0), c=.02)
        GROUND.append(('wv_kerb_granite', x0, y0, x1, y1, 0.0))

    xa, xb = ROAD['x0'], ROAD['x1']
    # the demo's cross-section, from the north facades: footpath 2.1, kerb 0.15, gutter 0.5, road 4.75, gutter 0.5,
    # parking strip 2.2, kerb 0.15, footpath 2.05 (= 12.4 to the south facades)
    yk, yg, yr = YN - 2.1, YN - 2.25, YN - 2.75   # north kerb face, gutter inner edge, road edge
    ys_kerb, ys_park = YS + 2.05, YS + 2.2         # south kerb, parking strip edge
    road_z = -.12
    bx0, by0, bx1, by1 = BOUNDS
    sq = LAYOUT['square']
    # the pavements in front of the closing terraces at both ends, and the main street's pavements
    surf('wv_concrete_tiles', bx0, by0, xa - .15, LANE_N[1])
    surf('wv_concrete_tiles', xb + .15, by0, bx1, sq[1])
    surf('wv_concrete_tiles', xa - .15, yk, sq[0], YN)
    surf('wv_concrete_tiles', xa - .15, YS, xb + .15, ys_kerb)
    # kerbs: north, south and the two end kerbs closing the carriageway
    kerb(xa - .15, yg, xb + .15, yk)
    kerb(xa, ys_kerb, xb, ys_park)
    kerb(xa - .15, ys_kerb, xa, yg)
    kerb(xb, ys_kerb, xb + .15, yg)
    # gutters, the road (asphalt families along the street), the parking strip
    surf('wv_gutter_channel', xa, yr, xb, yg, road_z + .005)
    surf('wv_gutter_channel', xa, YN - 8.0, xb, YN - 7.5, road_z + .005)
    for fam, a, b in (('wv_asphalt_patched', xa, 30.0), ('wv_asphalt_worn', 30.0, 70.0),
                      ('wv_asphalt_repaired', 70.0, 86.0), ('wv_asphalt_worn', 86.0, xb)):
        surf(fam, a, YN - 7.5, b, yr, road_z, .4)
    for fam, a, b in (('wv_setts_rows', xa, 40.0), ('wv_setts_rows_weedy', 40.0, 76.0), ('wv_setts_rows', 76.0, xb)):
        surf(fam, a, ys_park, b, YN - 8.0, road_z + .01)
    # west cross street, side streets, back lanes, the car park
    surf('wv_setts_fan', xa - .15, YN, X_ROWS, LANE_N[0])
    surf('wv_setts_fan', xa - .15, LANE_S[1], X_ROWS, YS)
    surf('wv_setts_rows_weedy', xa - .15, LANE_N[0], LAYOUT['n_lane_end'], LANE_N[1])
    surf('wv_setts_rows_weedy', xa - .15, LANE_S[0], xb + .15, LANE_S[1])
    surf('wv_setts_rows', LAYOUT['side_n'][0], YN, LAYOUT['side_n'][1], LANE_N[0])
    surf('wv_setts_rows', LAYOUT['side_s'][0], LANE_S[1], LAYOUT['side_s'][1], YS)
    surf('wv_pavers_herringbone', LAYOUT['car_park'][0], LANE_S[1], LAYOUT['car_park'][1], YS)
    # round the corner shop into the square, then the square: border-banded slabs, a fan-setts centre
    surf('wv_concrete_tiles', LAYOUT['n_lane_end'], YN, sq[0], sq[3])
    surf('wv_market_slabs', sq[0], sq[1], sq[2], sq[3])
    cx, cy = LAYOUT['monument']
    P.box('wv_setts_fan', (cx - 9.0, cy - 7.0, -.25), (cx + 9.0, cy + 7.0, .004), faces=('+z',))
    B.place(None, (0, 0, 0), piece=P)
    markings(B, xa, xb, road_z, YN - 7.5, yr)


KP_MARK = {}


def decal(P, cell, x, y, z, rot=0.0, scale=1.0):
    """One road-marking atlas cell laid on the road at (x, y) (the demo's decal)."""
    c0, r0, c1, r1 = KP_MARK[cell]
    w, h = (c1 - c0) * scale, (r1 - r0) * scale
    ca, sa = math.cos(math.radians(rot)), math.sin(math.radians(rot))
    pts, uvs = [], []
    for (u, v), (lx, ly) in (((c0, r1), (-w / 2, -h / 2)), ((c1, r1), (w / 2, -h / 2)), ((c1, r0), (w / 2, h / 2)),
                             ((c0, r0), (-w / 2, h / 2))):
        pts.append((x + lx * ca - ly * sa, y + lx * sa + ly * ca, z))
        uvs.append((u / 4.0, 1 - v / 4.0))
    P.poly('wv_road_markings', pts, uv=uvs, outward=(x, y, z - 1))


def markings(B, xa, xb, z, y_s, y_n):
    KP_MARK.update(K.FAMILIES['wv_road_markings']['atlas_cells_m'])
    P = K.Piece('markings', 'ground')
    yc = (y_s + y_n) / 2
    x = xa + 3.0
    while x < xb - 6:
        if not (84.0 < x < 96.0):
            decal(P, 'centre_dash_3m', x + 1.5, yc, z + .004)
        x += 9.0
    x = xa + .2
    while x < xb - 4.2:
        decal(P, 'edge_line_4m_tiling', x + 2, y_n - .2, z + .004)
        x += 4.0
    xz = 88.0   # zebra crossing in front of the square
    for k in range(7):
        decal(P, 'zebra_bar' if k % 3 else 'zebra_bar_worn', xz + k * 1.0, yc, z + .005, 0, 2.4)
    decal(P, 'stop_line', xz - 2.0, yc - 1.2, z + .004, 90, .55)
    decal(P, 'yield_teeth', xz - 3.2, yc - 1.2, z + .004, 90, .55)
    for xa_, rot in ((20.0, 0), (60.0, 0), (104.0, 180)):
        decal(P, 'arrow_straight', xa_, yc + (-1.2 if rot == 0 else 1.2), z + .004, -90 if rot == 0 else 90, 1.4)
    x = xa + 1.0
    while x < 30:
        decal(P, 'kerb_line_yellow_tiling', x + 2, YN - 2.33, z + .006, 0, 1.0)
        x += 4.0
    B.place(None, (0, 0, 0), piece=P)


def ground_z(x, y):
    """Top of the visual ground at (x, y): the highest surface whose rectangle holds the point (0 elsewhere)."""
    zs = [z for _, x0, y0, x1, y1, z in GROUND if x0 - 1e-6 <= x <= x1 + 1e-6 and y0 - 1e-6 <= y <= y1 + 1e-6]
    return max(zs) if zs else 0.0


def ground_collision():
    """Slabs: pavement level (top 0) everywhere except the carriageway, which is 0.12 m lower; the kerbs are the
    steps between them. Asphalt under the road, paving elsewhere."""
    x0, y0, x1, y1 = -12.0, 0.0, 132.0, 92.0
    lo_s, hi_s = YS + 2.2, YN - 2.25   # kerb to kerb (inner faces)
    col('Ground_South', (x0, y0, -1.0), (x1, lo_s, 0.0), 'paving')
    col('Ground_North', (x0, hi_s, -1.0), (x1, y1, 0.0), 'paving')
    col('Ground_RoadWest', (x0, lo_s, -1.0), (ROAD['x0'], hi_s, 0.0), 'paving')
    col('Ground_RoadEast', (ROAD['x1'], lo_s, -1.0), (x1, hi_s, 0.0), 'paving')
    col('Ground_Road', (ROAD['x0'], lo_s, -1.0), (ROAD['x1'], hi_s, -.12), 'asphalt')


# ------------------------------------------------------------------------------------------------ street props
def street_props(B):
    for x in (8.0, 20.0, 32.0, 56.0, 68.0, 78.5):
        B.place('lamp_post', (x, YN - 1.6, 0), 0)
    for x in (14.0, 26.0, 38.0, 52.0, 64.0, 80.0, 100.0, 112.0):
        B.place('lamp_post', (x, YS + 1.6, 0), 180)
    for x, y in ((7.0, 61.0), (7.0, 18.0), (40.0, 19.0), (70.0, 19.5), (30.0, 59.5), (52.0, 59.5)):
        B.place('lamp_post', (x, y, 0), 0)
    sq = LAYOUT['square'][0]
    for k in range(21):
        B.place('bollard_iron', (sq + .8 + k * 1.6, YN - 1.65, 0), 0)
    for x in (LAYOUT['side_n'][0] + .5, LAYOUT['side_n'][1] - .5):
        B.place('bollard_stone', (x, YN + .5, 0), 0)
    for p in ((sq + 6.0, 50.0), (sq + 30.0, 50.0), (sq + 6.0, 78.0), (sq + 30.0, 74.0)):
        B.place('lamp_post', (p[0], p[1], 0), 0)
    # the lost monument: a raised green with a plinth, a church-style railing round it
    cx, cy = LAYOUT['monument']
    s = 4.0
    for k in range(2):
        B.place('iron_fence_2m', (cx - s / 2 + 2 * k, cy - s / 2, 0), 0)
        B.place('iron_fence_2m', (cx + s / 2 - 2 * k, cy + s / 2, 0), 180)
        B.place('iron_fence_2m', (cx - s / 2, cy + s / 2 - 2 * k, 0), -90)
        B.place('iron_fence_2m', (cx + s / 2, cy - s / 2 + 2 * k, 0), 90)
    for dx in (-1, 1):
        for dy in (-1, 1):
            B.place('iron_fence_post', (cx + dx * s / 2, cy + dy * s / 2, 0), 0)
    P = K.Piece('green', 'ground')
    P.box('soil', (cx - s / 2 + .2, cy - s / 2 + .2, 0), (cx + s / 2 - .2, cy + s / 2 - .2, .22))
    P.box('bluestone', (cx - .6, cy - .6, .22), (cx + .6, cy + .6, 1.0), c=.03)
    P.box('bluestone', (cx - .75, cy - .75, .22), (cx + .75, cy + .75, .4), c=.03)
    P.col_box('Green', (cx - s / 2 + .2, cy - s / 2 + .2, 0), (cx + s / 2 - .2, cy + s / 2 - .2, .22), 'soil')
    P.col_box('Plinth', (cx - .75, cy - .75, .22), (cx + .75, cy + .75, 1.0), 'concrete')
    B.place(None, (0, 0, 0), piece=P)
    B.place('bench', (cx, cy - s / 2 - 1.6, 0), 180)
    B.place('bench', (cx, cy + s / 2 + 1.6, 0), 0)
    B.place('bench', (sq + 3.0, 60.0, 0), 90)
    for p in ((sq + 1.4, 47.0), (sq + 1.4, 56.0), (cx - 6.0, cy + 6.0), (cx + 6.0, cy - 6.0), (cx + 6.0, cy + 6.0)):
        B.place('planter', (p[0], p[1], 0), 0)
    B.place('bike_rack', (sq - 1.05, 50.5, 0), 90)
    for x in (sq + 12.0, sq + 14.0, sq + 16.0):
        B.place('bollard_stone', (x, Y_NORTH - 2.5, 0), 0)
    for x in (LAYOUT['car_park'][0] + 1.0, LAYOUT['car_park'][1] - 1.0):
        B.place('bollard_stone', (x, YS - .5, 0), 0)


# ------------------------------------------------------------------------------------------------ build
LAYOUT = {}


def build(B):
    # ---- the main street's north row: N1, the open corner shop C1 (side street), N2, the open corner shop C2
    n1 = [house_spec(W6, 0, exposed=['left']), house_spec(W4, 1), house_spec(W6, 2), house_spec(W4, 3),
          house_spec(W6, 4)]
    c1 = dict(width=W4, storeys=3, skin='yellow_stained', gf='shop_front_4_open', awning='shop_awning_4_torn',
              uf=['2w'], top='hip', roof='slate', windows=['sash', 'casement_broken', 'sash_curtain', 'boarded'],
              sign=True, sign_x=.4, chimney='left',
              side=dict(gf=['shop_front_6_open', '1w'], uf=['3w', '1w'], awning='shop_awning_6'))
    x, n1h = row_along_x(B, X_ROWS, YN, 0, n1 + [c1], 'N', 'street', shops=(5,))
    LAYOUT['side_n'] = (x, x + 6.45)
    n2 = [house_spec(W4, 5, exposed=['left']), house_spec(W6, 6), house_spec(W4, 7), house_spec(W6, 8),
          house_spec(W4, 9)]
    c2 = dict(width=W6, storeys=2, skin='red_flemish', damp=True, gf='shop_front_6_open', awning='shop_awning_6_torn',
              uf=['3w'], top='hip', roof='pantile_moss', windows=['sash', 'sash', 'boarded', 'sash_broken'],
              sign=True, sign_x=.4, chimney='left', door_paint='green',
              side=dict(gf=['shop_front_4_open', '1w', '1w'], uf=['2w', '1w', '1w'], awning='shop_awning_4'))
    x, n2h = row_along_x(B, LAYOUT['side_n'][1], YN, 0, n2 + [c2], 'M', 'street', shops=(5,))
    LAYOUT['n_lane_end'] = x                                  # C2's side facade: the square's west edge
    LAYOUT['square'] = (x + 2.1, YN - 2.1, X_EAST, Y_NORTH)   # a footpath round the corner shop, then the square
    LAYOUT['monument'] = (101.0, 63.0)
    shops = [('C1', n1h[5], c1), ('C2', n2h[5], c2)]
    # ---- the south row (facing north): S1, the south side street, S2 from a corner house, the car park, S3
    s1 = [house_spec(W4, 10, exposed=['right']), house_spec(W6, 11), house_spec(W4, 12), house_spec(W6, 13),
          house_spec(W4, 14), house_spec(W6, 15, exposed=['left'])]
    x, _ = row_along_x(B, X_ROWS, YS, 180, s1, 'S', 'street')
    LAYOUT['side_s'] = (x, x + 6.5)
    c3 = dict(width=W4, storeys=3, skin='painted_bone', gf=['door', '1w'], uf=['2w'], top='hip', roof='slate_moss',
              windows=['sash', 'boarded', 'sash_curtain'], door='door_front_red', door_paint='oxblood', chimney='left',
              side=dict(gf=['1w', '1w', 'door', '1w'], uf=['3w', '1w'], awning=None))
    s2 = [c3, house_spec(W6, 16), house_spec(W4, 17), house_spec(W6, 18), house_spec(W4, 19), house_spec(W6, 20),
          house_spec(W4, 21, exposed=['left'])]
    x, _ = row_along_x(B, LAYOUT['side_s'][1], YS, 180, s2, 'T', 'street')
    s3 = [house_spec(W6, 22, exposed=['right']), house_spec(W6, 23), house_spec(W4, 24), house_spec(W6, 25)]
    LAYOUT['car_park'] = (x, X_EAST - sum(s['width'] for s in s3))
    row_along_x(B, LAYOUT['car_park'][1], YS, 180, s3, 'U', 'street')
    # ---- closing terraces: the west end (facing east), the east end (facing west), the square's west and north
    west = [house_spec(w, 30 + i, storeys=2 + (i % 2), exposed=[]) for i, w in
            enumerate([W6, W6, W4, W6, W6, W4, W6, W6, W4])]
    assert abs(sum(s['width'] for s in west) - (LANE_N[1] - LANE_S[0])) < 1e-6
    row_along_y(B, BOUNDS[0], LANE_S[0], 90, west, 'W', 'closing')
    east = [house_spec(W6, 40 + i, storeys=2 + (i % 3 == 0)) for i in range(11)]
    assert abs(sum(s['width'] for s in east) - (Y_NORTH - LANE_S[0])) < 1e-6
    row_along_y(B, X_EAST, Y_NORTH, -90, east, 'E', 'closing')
    sqw = [house_spec(W6, 51 + i, storeys=2 + (i % 2)) for i in range(3)]
    sqw[0]['exposed'] = ['left']      # its south end faces the north lane
    row_along_y(B, LAYOUT['n_lane_end'], LANE_N[1], 90, sqw, 'V', 'closing')
    north = [house_spec(w, 55 + i, storeys=2 + (i % 2)) for i, w in enumerate([W6, W4, W6, W6, W4, W6, W6])]
    x0 = X_EAST - sum(s['width'] for s in north)
    row_along_x(B, x0, Y_NORTH, 0, north, 'Q', 'closing')
    LAYOUT['square_north'] = (x0, X_EAST)
    # ---- the backs of the next rows across the back lanes (their fronts face out of the map: blank bays). The
    # north one ends on the square's west terrace's back wall; both run on past the closing terraces' backs.
    nb_w = [W4 if i in (4, 10) else W6 for i in range(14)]           # 12 x W6 + 2 x W4 = 81 m
    nb = [back_spec(w, 60 + i) for i, w in enumerate(nb_w)]
    end = LAYOUT['n_lane_end'] - DT
    row_along_x(B, end - sum(nb_w), LANE_N[1] + DT, 180, nb, 'B', 'back')
    sb_w = [W6 if i % 6 != 5 else W4 for i in range(24)]             # 20 x W6 + 4 x W4 = 137.7 m
    sb = [back_spec(w, 80 + i) for i, w in enumerate(sb_w)]
    row_along_x(B, -DT, LANE_S[0] - DT, 0, sb, 'F', 'back')
    LAYOUT['backs'] = dict(north=[end - sum(nb_w), end], south=[-DT, -DT + sum(sb_w)])
    return shops


def shop_fit_out(shops):
    """The open shops: player clip above the ground floor, a solid ceiling slab, and the catalog furniture."""
    props = []
    for tag, h, spec in shops:
        M, Wt, D = h['M'], h['Wt'], h['D']
        Dt = D + K.WALL_T
        lo, hi = world_box(M, (0, 0, K.GF_H - .15), (Wt, Dt, K.GF_H))
        col(f'{tag}_Ceiling', lo, hi, 'drywall')
        lo, hi = world_box(M, (0, 0, K.GF_H), (Wt, Dt, CEIL))
        col(f'{tag}_Upper', lo, hi, 'concrete', kind='player_clip')
        ilo, ihi = world_box(M, (K.WALL_T, K.WALL_T, 0), (Wt - K.WALL_T, D, K.GF_H - .15))

        def at(fx, fy, fyaw, pid, n):
            p = M @ Vector((fx, fy, 0))
            yaw = (fyaw + math.degrees(M.to_euler().z)) % 360
            props.append((pid, f'{tag.lower()}_{n}', round(p.x, 3), round(p.y, 3), round(yaw, 1)))
        W = spec['width']
        # Frame coordinates: x along the main-street front from the party wall, y into the house; the side shop
        # front is on x = W + G. A prop's front is its -Y, so yaw 90 turns it to face +x, 180 to face +y.
        if tag == 'C1':   # W4 front (lobby on the right), side shop front 6 from y = G (lobby in its middle)
            at(1.55, 3.6, 180, 'shop_counter', 'counter')
            at(1.25, 5.9, 90, 'shop_shelf', 'shelf_a')
            at(1.25, 7.6, 90, 'shop_shelf', 'shelf_b')
            at(.7, 1.9, 90, 'drinks_fridge', 'fridge')
            paths = [((W - .9, -.8), (W - .9, 4.8)), ((Wt + .8, G + 3.0375), (3.0, G + 3.0375))]
        else:             # W6 front (lobby in the middle), side shop front 4 from y = G (lobby on its right)
            at(1.6, 3.6, 180, 'shop_counter', 'counter')
            at(1.4, 6.2, 90, 'shop_shelf', 'shelf_a')
            at(3.6, 6.2, 90, 'shop_shelf', 'shelf_b')
            at(5.4, 7.9, 0, 'shop_shelf', 'shelf_c')
            at(.7, 1.6, 90, 'drinks_fridge', 'fridge')
            paths = [((W / 2, -.8), (W / 2, 4.8)), ((Wt + .8, G + 3.15), (3.5, G + 3.15))]
        # walking paths from outside, through each entrance, into the room (checked by the game's tests)
        SHOPS.append(dict(tag=tag, interior=[round(v, 3) for v in (*ilo, *ihi)],
                          paths=[[[round(v, 3) for v in (M @ Vector((x, y, 0)))[:2]] for x, y in p] for p in paths]))
    return props


def house_clips():
    """Every shut house: a player clip from its brick face to its back wall, ground to ceiling (windows, roofs)."""
    for h in HOUSES:
        if h['shop']:
            continue
        x0, y0, x1, y1 = h['footprint']
        col(f'House_{h["tag"]}', (x0, y0, 0.0), (x1, y1, CEIL), 'concrete', kind='player_clip')


def bounds():
    x0, y0, x1, y1 = BOUNDS
    t = .5
    col('Bounds_West', (x0 - t, y0 - t, -5.0), (x0, y1 + t, CEIL + .5), 'concrete', kind='player_clip')
    col('Bounds_East', (x1, y0 - t, -5.0), (x1 + t, y1 + t, CEIL + .5), 'concrete', kind='player_clip')
    col('Bounds_South', (x0, y0 - t, -5.0), (x1, y0, CEIL + .5), 'concrete', kind='player_clip')
    col('Bounds_North', (x0, y1, -5.0), (x1, y1 + t, CEIL + .5), 'concrete', kind='player_clip')
    col('Bounds_Ceiling', (x0 - t, y0 - t, CEIL), (x1 + t, y1 + t, CEIL + .5), 'concrete', kind='player_clip')


# (prop id, x, y, yaw): parked cars, wrecks, barricades, bins and junk (design frame, base centre on the ground)
def street_catalog():
    py = YS + 2.2 + 1.1 + .05
    rows = [
        ('suv_car_red', 18.5, py, 90), ('suv_car', 31.0, py, 90), ('suv_car_slate', 51.5, py, 270),
        ('suv_car_cream', 66.5, py, 90), ('suv_car_clay', 99.0, py, 270), ('city_car', 108.5, py - .2, 90),
        ('burnt_car', 74.0, 41.3, 72), ('concrete_barrier', 112.0, 39.6, 90), ('concrete_barrier', 112.3, 42.0, 80),
        ('barricade_furniture', 113.5, 37.2, 95), ('concrete_barrier', 7.5, 39.8, 90), ('concrete_barrier', 7.5, 42.3, 95),
        # north lane
        ('skip', 22.0, 61.6, 0), ('wheelie_bin', 15.5, 55.8, 180), ('wheelie_bin_lidded', 16.4, 55.85, 180),
        ('bin_bag_heap', 34.0, 56.4, 10), ('tyre_stack', 57.0, 62.6, 0), ('debris_pile', 70.0, 58.8, 15),
        ('city_car_open_b', 64.5, 61.0, 100), ('barricade_furniture', 46.3, 51.6, 0),
        # south lane, side street, car park
        ('rolloff_skip_rubble', 30.0, 17.6, 0), ('wheelie_bin_lidded', 20.0, 23.7, 0),
        ('wheelie_bin_lidded_tipped', 52.0, 22.6, 70), ('bin_bag_heap', 61.0, 23.5, 0), ('tyre_stack', 75.0, 16.4, 0),
        ('estate_car_open', 100.0, 19.5, 80), ('skip', 108.0, 22.8, 0), ('debris_pile', 88.0, 17.2, 0),
        ('concrete_barrier', 45.6, 28.0, 0), ('suv_car_open', 88.0, 28.8, 5), ('city_car_open', 93.5, 29.5, 170),
        ('wheelie_bin', 85.0, 31.6, 0),
        # the square
        ('city_car_open', 109.0, 52.5, 30), ('barricade_furniture', 92.0, 71.0, 20), ('concrete_barrier', 104.0, 70.5, 0),
        ('concrete_barrier', 106.2, 70.7, 10), ('rolloff_skip_green', 114.5, 64.0, 90), ('debris_pile', 89.0, 57.0, 40),
        ('concrete_barrier', 96.0, 51.0, 75), ('litter_bin', 85.0, 45.6, 0), ('litter_bin', 100.0, 45.6, 0),
        ('debris_pile', 108.5, 76.5, 0), ('skip', 97.0, 79.0, 0),
        # pavements
        ('litter_bin', 15.0, YN - 1.75, 180), ('litter_bin', 60.0, YN - 1.75, 180), ('litter_bin', 40.0, YS + 1.75, 0),
    ]
    return [(pid, f'{pid}_{i}', x, y, yaw) for i, (pid, x, y, yaw) in enumerate(rows)]


SPAWNS = [  # (team, x, y, design yaw deg): A at the west end facing east, B in the square facing west
    ('A', 6.5, 50.5, 0), ('A', 6.5, 59.5, 0), ('A', 6.5, 29.0, 0), ('A', 6.5, 19.6, 0), ('A', 5.0, 41.2, 0),
    ('A', 5.5, 44.9, 0),
    ('B', 112.0, 77.5, 180), ('B', 103.0, 78.5, 180), ('B', 117.5, 57.0, 180), ('B', 94.0, 74.0, 180),
    ('B', 113.5, 48.5, 180), ('B', 113.0, 19.6, 180),
]


def placements(props):
    cat = {r['id']: r for r in json.loads(CATALOG.read_text(encoding='utf-8'))['props']}
    inst = []
    for pid, iid, x, y, yaw in props:
        assert pid in cat, f'{pid} is not in the game catalog'
        inst.append(dict(id=iid, prop_id=pid, position=[x, y, round(ground_z(x, y), 4)], yaw_deg=yaw, scale=1.0,
                         lootable=False, locked=True, mode='all'))
    spawns = [dict(id=f'spawn_{t.lower()}_{i}', position=[x, y, round(ground_z(x, y), 4)], yaw_deg=yaw, mode='all',
                   team=t, locked=True) for i, (t, x, y, yaw) in enumerate(SPAWNS)]
    return dict(schema=1, map_id=MAP_ID, frame='design metres east X north Y up Z', origin=[0.0, 0.0, 0.0],
                instances=inst, player_clips=[], spawns=spawns)


# ------------------------------------------------------------------------------------------------ export
def flatten_and_join(objs):
    """Bake world transforms into the meshes and merge them per (part, tile, material) into new objects (bmesh
    appends: no operator calls, which slow down with thousands of objects); the source objects are removed."""
    import bmesh
    groups = {}
    for o in objs:
        o.data.transform(o.matrix_world)
        part = o.get('wt_part', 'houses')
        n = max(1, len(o.data.vertices))
        c = sum((v.co for v in o.data.vertices), Vector()) / n
        key = (part, math.floor(c.x / TILE), math.floor(c.y / TILE), o.data.materials[0].name)
        groups.setdefault(key, []).append(o)
    coll = K.bc.collection('WT_Export')
    joined = []
    for (part, tx, ty, mname), obs in sorted(groups.items(), key=lambda kv: kv[0]):
        name = f'WT_{part}_{mname.removeprefix("M_WV_")}_{tx}_{ty}'
        bm = bmesh.new()
        for o in obs:
            bm.from_mesh(o.data)
        me = bpy.data.meshes.new(name)
        bm.to_mesh(me)
        bm.free()
        me.materials.append(obs[0].data.materials[0])
        ob = bpy.data.objects.new(name, me)
        coll.objects.link(ob)
        ob['wt_part'] = part
        joined.append(ob)
    bpy.data.batch_remove(objs)
    return joined


def export_glb(path, obs):
    C.audit_visuals(obs)
    bpy.ops.object.select_all(action='DESELECT')
    for o in obs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = obs[0]
    bpy.ops.export_scene.gltf(filepath=str(path), export_format='GLB', use_selection=True, export_apply=True,
                              export_yup=True, export_normals=True, export_tangents=True, export_extras=True,
                              export_lights=False, export_image_format='AUTO',
                              export_import_convert_lighting_mode='RAW')
    externalize_by_name(path)


def externalize_by_name(path):
    """The exporter embeds every image; they are the kit's family PNGs (same names, same pixels), so each becomes a
    URI to kit/textures and the GLB keeps only geometry."""
    j, buf = K.glb_read(path)
    views = set()
    for im in j.get('images', []):
        src = K.TEX / (im['name'] + '.png')
        assert src.exists(), f'{im["name"]}: not a kit texture'
        if 'bufferView' in im:
            views.add(im.pop('bufferView'))
        im['uri'] = Path(__import__('os').path.relpath(src, Path(path).parent)).as_posix()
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


# ------------------------------------------------------------------------------------------------ render
VIEWS = {  # eye, target, lens
    'thumbnail': ((9.5, 37.0, 5.5), (62.0, 44.5, 4.0), 20),
    'overview': ((-4.0, 6.0, 36.0), (66.0, 54.0, 0.0), 24),
    'street': ((4.0, 40.6, 1.7), (60.0, 41.0, 4.0), 22),
    'square': ((85.0, 46.8, 1.7), (110.0, 68.0, 3.5), 22),
    'lane': ((3.5, 59.5, 1.7), (60.0, 59.5, 3.0), 22),
    'aerial': ((60.0, -40.0, 95.0), (60.0, 48.0, 0.0), 30),
}


def import_props_for_render(inst):
    """The catalog props, for the previews only (never exported, never in the collision)."""
    cat = {r['id']: r for r in json.loads(CATALOG.read_text(encoding='utf-8'))['props']}
    for row in inst:
        before = set(bpy.data.objects)
        try:
            bpy.ops.import_scene.gltf(filepath=str(ROOT / 'game/assets' / cat[row['prop_id']]['glb']))
        except RuntimeError as e:
            print('PREVIEW: cannot show', row['prop_id'], e, flush=True)
            continue
        root = bpy.data.objects.new('PROP_' + row['id'], None)
        bpy.context.scene.collection.objects.link(root)
        for o in set(bpy.data.objects) - before - {root}:
            if o.parent is None:
                o.parent = root
        root.location = row['position']
        root.rotation_euler = (0, 0, math.radians(row['yaw_deg']))


def render(views, samples, res):
    cam = C.stage()
    sc = bpy.context.scene
    sc.cycles.samples = samples
    sc.cycles.device = 'CPU'
    for name in views:
        eye, tgt, lens = VIEWS[name]
        rx, ry = (960, 540) if name == 'thumbnail' else res
        sc.render.resolution_x, sc.render.resolution_y = rx, ry
        cam.location = eye
        cam.rotation_euler = (Vector(tgt) - Vector(eye)).to_track_quat('-Z', 'Y').to_euler()
        cam.data.type = 'PERSP'
        cam.data.lens = lens
        cam.data.clip_end = 2000
        sc.render.filepath = str(OUT / 'thumbnail.png' if name == 'thumbnail' else PREVIEW / f'test_map_{name}.png')
        bpy.ops.render.render(write_still=True)
        print('RENDER', name, flush=True)


# ------------------------------------------------------------------------------------------------ main
def main():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    samples = int(a[a.index('--samples') + 1]) if '--samples' in a else 32
    views = a[a.index('--views') + 1].split(',') if '--views' in a else list(VIEWS)
    K.bc.reset_scene()
    import time
    t0 = time.time()

    def stamp(what):
        print(f'[{time.time() - t0:7.1f} s] {what}', flush=True)
    B = A.Builder('WV_TestMap')
    shops = build(B)
    stamp(f'houses: {len(HOUSES)}, {len(B.roots)} pieces')
    first_ground = len(B.roots)
    ground(B)
    street_props(B)
    for r in B.roots[first_ground:first_ground + 2]:   # the ground and the markings
        for o in r.children:
            if o.type == 'MESH':
                o['wt_part'] = 'ground'
    meshes = [o for o in bpy.data.objects if o.type == 'MESH' and not o.name.startswith('COL_')]
    A.world_uv(meshes)
    stamp(f'ground, street furniture, world UVs: {len(meshes)} meshes')
    for o in bpy.data.objects:
        if o.name.startswith('COL_'):
            o.hide_render = True
    props = shop_fit_out(shops) + street_catalog()
    house_clips()
    bounds()
    ground_collision()
    OUT.mkdir(parents=True, exist_ok=True)
    PREVIEW.mkdir(parents=True, exist_ok=True)
    cols = [o for o in bpy.data.objects if o.name.startswith('COL_')]
    rows = C.collision_rows(cols)
    stamp(f'collision: {len(rows)} volumes')
    write_compact(OUT / 'collision.json', dict(schema=1, frame='design metres east X north Y up Z', map_id=MAP_ID,
                                               plane_convention='inside: dot(normal,point) <= d', volumes=rows))
    doc = placements(props)
    C.write(OUT / 'placements.json', doc)
    tris_before = K.tris(meshes)
    joined = flatten_and_join(meshes)
    stamp(f'joined into {len(joined)} meshes')
    houses = [o for o in joined if o['wt_part'] == 'houses']
    grounds = [o for o in joined if o['wt_part'] == 'ground']
    export_glb(OUT / 'houses.glb', houses)
    export_glb(OUT / 'ground.glb', grounds)
    stamp('exported')
    report = dict(
        map_id=MAP_ID, title='WERVIK (TEST)', frame='design metres east X north Y up Z; Bevy = (x, z, -y)',
        note='a made-up street block from the Wervik town kit; not real Wervik geography',
        bounds=list(BOUNDS), ceiling=CEIL, kill_z=KILL_Z, origin=[0.0, 0.0, 0.0],
        main_street=dict(north_facades=YN, south_facades=YS, road=[ROAD['x0'], YN - 7.5, ROAD['x1'], YN - 2.75],
                         road_z=-.12),
        lanes=dict(north=list(LANE_N), south=list(LANE_S)), square=list(LAYOUT["square"]),
        side_streets=dict(north=list(LAYOUT['side_n']), south=list(LAYOUT['side_s'])),
        car_park=list(LAYOUT['car_park']), monument=list(LAYOUT['monument']),
        houses=HOUSES, shops=SHOPS, spawns=doc['spawns'],
        counts=dict(houses=len(HOUSES), piece_instances=len(B.roots), triangles=tris_before,
                    meshes=dict(houses=len(houses), ground=len(grounds)), collision_volumes=len(rows),
                    props=len(doc['instances'])))
    C.write(OUT / 'layout.json', report)
    print('WERVIK_TEST built:', len(HOUSES), 'houses,', len(B.roots), 'pieces,', tris_before, 'triangles,',
          len(rows), 'volumes,', len(doc['instances']), 'props;', len(houses), '+', len(grounds), 'meshes', flush=True)
    if '--render' in a:
        import_props_for_render(doc['instances'])
        render(views, samples, (1280, 720))
    if '--save' in a:
        bpy.ops.wm.save_as_mainfile(filepath=str(HERE / 'wervik_test.blend'), compress=True)
    print('WERVIK_TEST_READY', flush=True)


if __name__ == '__main__':
    main()
