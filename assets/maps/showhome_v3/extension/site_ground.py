"""Ground for the extension: zoned terrain with real variety, the park, garden surfaces with edging, paved
courtyards on the parking deck, concrete pour bays, mud decals and puddles. Design frame metres, X east, Y north.

Terrain kinds either use the shared height-blend ground shader (material contracts from ground_blend.py, RGBA
masks in COLOR_0: R worn dirt, G gravel spill, B weeds or wet mud, A sand or mud) or, for pavers, a standard PBR
material on the extension's own texture families (the kit parallax reads their height maps).
"""
import math
import random

import bpy
from mathutils import Vector

import common as C
import ext_common as E
import residential as R
import site_tracks as TRACKS

# kind: (material name, base family, repeat m, ground class, tint, phys); 'std:' families are standard PBR.
KINDS = {
    'grass': ('M_GND_Ext_Grass', 'grass_lawn', 2, 'lawn', (1, 1, 1), 'grass'),
    'longgrass': ('M_GND_Ext_Grass.001', 'grass_verge_weeds', 2, 'lawn', (.93, .95, .82), 'grass'),
    'parkgrass': ('M_GND_Ext_Grass.002', 'grass_lawn', 2, 'lawn', (.94, 1.0, .9), 'grass'),
    'paving': ('M_GND_Ext_Paving', 'paving_slabs', 2.4, 'hard', (1, 1, 1), 'paving'),
    'paving_moss': ('M_GND_Ext_PavingMoss', 'paving_slabs_moss', 2.4, 'hard', (.96, .96, .93), 'paving'),
    'gravel': ('M_GND_Ext_Gravel', 'gravel', 1, 'hard', (.82, .86, .9), 'gravel'),
    'mulch': ('M_GND_Ext_Mulch', 'bark_mulch', 1, 'earth', (1, 1, 1), 'soil'),
    'soil': ('M_GND_Ext_GardenSoil', 'garden_soil', 1, 'earth', (1, 1, 1), 'soil'),
    'lane': ('M_GND_Ext_Lane', 'gravel_compacted', 1, 'earth', (.86, .88, .9), 'gravel'),
    'site': ('M_GND_Ext_Soil', 'worksite_packed_dirt', 6, 'earth', (.93, .91, .86), 'soil'),
    'site_sand': ('M_GND_Ext_Sand', 'construction_sand', 6, 'earth', (1.0, .97, .9), 'sand'),
    'site_gravel': ('M_GND_Ext_SiteGravel', 'gravel_compacted', 1, 'earth', (.78, .8, .82), 'gravel'),
    'site_dry': ('M_GND_Ext_DryDirt', 'worn_dirt', 2, 'earth', (1.55, 1.38, 1.2), 'soil'),
    'paver_diamond': ('std:ext_paver_diamond', None, None, None, (1, 1, 1), 'paving'),
    'paver_polygon': ('std:ext_paver_polygon', None, None, None, (1, 1, 1), 'paving'),
    'paver_diamond_worn': ('std:ext_paver_diamond_worn', None, None, None, (1, 1, 1), 'paving'),
    'paver_polygon_worn': ('std:ext_paver_polygon_worn', None, None, None, (1, 1, 1), 'paving'),
    'paver_basket': ('std:ext_paver_basket', None, None, None, (1, 1, 1), 'paving'),
}
# One paver pattern per zone: tumbling-block diamonds in the apartment courtyard, irregular stone on the park
# paths, basket-weave at the entrances. A '_worn' kind is the same pattern left (moss, gaps, stains) and shares
# the world-space UVs, so the stones run on across the change.
PAVERS = ('paver_diamond', 'paver_diamond_worn', 'paver_polygon', 'paver_polygon_worn', 'paver_basket')


def paver_family(kind):
    return (kind or '').replace('_worn', '')
STANDARD = {}

# The park between the three homes and the haul road (x 409..444): paver paths, lawn, a playground on bark, a
# stone-clad planter wall with benches, trees and a low hedge to the road.
PARK = [409.0, R.FRONT_Y, 443.7, 734.6]
PARK_ENTRANCE = [414.8, R.FRONT_Y, 420.4, 688.8]
PARK_SURFACES = [
    ('paver_basket', PARK_ENTRANCE),
    ('paver_polygon', [415.5, R.FRONT_Y, 418.5, 700.0]), ('paver_polygon', [415.5, 697.0, 436.0, 700.0]),
    ('paver_polygon', [433.0, 697.0, 436.0, 716.0]), ('paver_polygon_worn', [433.0, 716.0, 436.0, 734.6]),
    ('paver_polygon_worn', [411.0, 723.6, 433.0, 727.2]),
    ('mulch', [419.5, 703.0, 431.5, 715.0]),
    ('gravel', [418.5, R.FRONT_Y, 419.7, 697.0]), ('gravel', [431.8, 700.0, 433.0, 723.6]),
    ('mulch', [411.0, 727.2, 432.0, 729.5]),
    ('longgrass', [436.0, 716.0, 442.8, 734.6]),
    ('parkgrass', PARK),
]
# Worksite zones outside the deck, read by masks and by zone kinds.
SITE_GRAVEL_PADS = [[439, 860, 466, 893], [446, 735, 480, 746], [310, 735, 331, 746]]   # the west yard is packed dirt
SITE_SAND = [[312, 803, 334, 830], [326, 847, 340, 878], [466, 838, 480, 852], [462, 890, 480, 905]]
SITE_DRY = [[310, 884, 339, 905], [451, 760, 462, 840], [310, 685, 331, 735], [450, 685, 483, 735]]


def rect_in(x, y, r):
    return r[0] - 1e-6 <= x <= r[2] + 1e-6 and r[1] - 1e-6 <= y <= r[3] + 1e-6


def kind_at(x, y, exclusions):
    if any(rect_in(x, y, r) for r in exclusions):
        return None
    if y < R.FRONT_Y and 331.0 <= x <= 443.7:
        # The garden kerb line; the park entrance's pavers run on through its gap to the core pavement.
        return 'paver_basket' if PARK_ENTRANCE[0] <= x <= PARK_ENTRANCE[2] else None
    for k, r in R.GARDEN_SURFACES:
        if rect_in(x, y, r):
            return k
    if rect_in(x, y, PARK):
        for k, r in PARK_SURFACES:
            if rect_in(x, y, r):
                return k
    if any(rect_in(x, y, r) for r in SITE_GRAVEL_PADS):
        return 'site_gravel'
    if any(rect_in(x, y, r) for r in SITE_SAND):
        return 'site_sand'
    if any(rect_in(x, y, r) for r in SITE_DRY):
        return 'site_dry'
    return 'site'


def _noise(x, y, scale, seed):
    """Cheap smooth value noise in [-1, 1] (sum of incommensurate sines)."""
    s = scale
    return (math.sin(x / s * 1.7 + seed) * math.sin(y / s * 1.3 + seed * 1.9)
            + .5 * math.sin((x + y) / s * 2.9 + seed * 2.3) + .35 * math.sin((x - y) / s * 4.1 + seed * .7)) / 1.85


def masks(kind, x, y):
    """RGBA blend masks. Lawns get worn paths and weedy edges, hard ground weeds in the joints (abandoned), the
    worksite broad patches of darker worn dirt, gravel spill and wet mud at three scales, so no 6 m repeat shows."""
    n1, n2, n3 = _noise(x, y, 9, 1.3), _noise(x, y, 4, 2.9), _noise(x, y, 23, 5.1)
    clamp = lambda v: max(0.0, min(1.0, v))  # noqa: E731
    if kind in ('grass', 'parkgrass', 'longgrass'):
        worn = clamp(.55 * n1 + .35 * n2 - .35) * .6
        # Worn lines across the lawns: back doors to the back gates.
        for a, b in (((348.5, 706.8), (347.1, 727.2)), ((371.0, 707.5), (370.0, 727.2)), ((396.0, 708.5), (396.0, 727.2)),
                     ((425.0, 700), (425.0, 703)), ((436.0, 712.0), (440.0, 733.0))):
            d = _seg(x, y, a, b)
            worn = max(worn, clamp(1 - d / .7) * .55)
        weeds = clamp(.6 * n2 + .4 * n3) * (.5 if kind == 'longgrass' else .25)
        return (worn, 0.0, weeds, clamp(n3 - .6) * .2)
    if kind in ('paving', 'paving_moss', 'gravel'):
        return (clamp(.4 * n1 - .1) * .5, clamp(n2 - .4) * .3 if kind != 'gravel' else 0.0, clamp(.5 * n2 + .5 * n1) * .45, clamp(n3 - .2) * .25)
    if kind in ('mulch', 'soil'):
        return (clamp(n1) * .35, clamp(n2 - .5) * .3, clamp(n3) * .3, 0.0)
    if kind == 'lane':
        rut = max(0.0, 1 - abs(abs(y - 731.5) - .85) / .45)
        return (clamp(.5 * n1 + .1) * .32, clamp(n2) * .35, clamp(n3 + .2) * .4 * (1 - rut) + rut * .35, rut * .2)
    # Worksite earth: three scales of patches plus the haul routes (site_tracks) for ruts.
    track = TRACKS.masks(x, y)
    worn = clamp(.6 * n1 + .5 * n3 + .1) * .7
    gravel = clamp(.8 * n2 - .2 + (.4 if kind == 'site_gravel' else 0)) * .55
    wet = clamp(.7 * n3 - .45) * .6
    mud = clamp(.6 * n1 - .5) * .4
    return (max(worn, track[0]), max(gravel, track[1]), max(wet, track[2]), max(mud, track[3]))


def _seg(x, y, a, b):
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    t = max(0, min(1, ((x - ax) * dx + (y - ay) * dy) / max(dx * dx + dy * dy, 1e-9)))
    return math.hypot(x - ax - dx * t, y - ay - dy * t)


def material(kind):
    name, family, repeat, cls, tint, phys = KINDS[kind]
    if name.startswith('std:'):
        if kind not in STANDARD:
            STANDARD[kind] = E.tm('Ground_' + kind, phys, name[4:], tint)
        return STANDARD[kind]
    mat = bpy.data.materials.get(name)
    if mat is None:
        mat = C.material('ExtGround_' + kind, phys, family, tint)
        mat.name = name
        mat['repeat'] = [repeat, repeat]
        mat['showhome_ground_tint'] = list(tint)
    return mat


def gb_bases():
    """Ground-blend contract rows for every blend kind (ground_blend.BASES format)."""
    out = {}
    for kind, (name, family, repeat, cls, tint, phys) in KINDS.items():
        if not name.startswith('std:'):
            out[name] = (family, repeat, cls)
    return out


def build_terrain(root, exclusions, x_range=(310, 483), y_range=(R.FRONT_Y, 908), extra_breaks=()):
    """Flat terrain over the extension outside the deck and buildings, split by kind; returns surface rects."""
    xs = set(range(int(x_range[0]), int(x_range[1]), 2)) | {x_range[0], x_range[1]}
    ys = set(range(int(math.ceil(y_range[0])), int(y_range[1]), 2)) | {y_range[0], y_range[1]}
    rects = [r for _, r in R.GARDEN_SURFACES] + [r for _, r in PARK_SURFACES] + SITE_GRAVEL_PADS + SITE_SAND + SITE_DRY
    rects += list(exclusions) + [PARK] + list(extra_breaks)
    for r in rects:
        xs.update((r[0], r[2]))
        ys.update((r[1], r[3]))
    xs = sorted(x for x in xs if x_range[0] <= x <= x_range[1])
    ys = sorted(y for y in ys if y_range[0] <= y <= y_range[1])
    acc = {}
    runs_all = []
    active = {}
    for y0, y1 in zip(ys, ys[1:]):
        runs = []
        last = None
        for x0, x1 in zip(xs, xs[1:]):
            k = kind_at((x0 + x1) / 2, (y0 + y1) / 2, exclusions)
            if k is None:
                last = None
                continue
            if last == k:
                runs[-1][2] = x1
            else:
                runs.append([x0, y0, x1, y1, k])
                last = k
            v, f, cs = acc.setdefault(k, ([], [], []))
            n = len(v)
            z = .012 if KINDS[k][0].startswith('std:') else .008
            q = [(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)]
            v.extend(q)
            f.append(tuple(n + i for i in range(4)))
            for x, y, _ in q:
                cs.append(masks(k, x, y))
        current = {}
        for r in runs:
            key = (r[0], r[2], r[4])
            old = active.pop(key, None)
            if old and abs(old[3] - y0) < 1e-6:
                old[3] = y1
                r = old
            current[key] = r
        runs_all.extend(active.values())
        active = current
    runs_all.extend(active.values())
    for k, (v, f, cs) in acc.items():
        mat = material(k)
        name, family, repeat, cls, tint, phys = KINDS[k]
        ob = C.mesh('EXT_Ground_' + k, v, f, mat, root)
        ob['part'] = 'terrain'
        layer = ob.data.uv_layers[0]
        if name.startswith('std:'):
            e = E.MANIFEST[name[4:]]
            ru, rv = e.get('repeat_uv', [e['repeat_m'], e['repeat_m']])
            for face in ob.data.polygons:
                for li in face.loop_indices:
                    p = v[ob.data.loops[li].vertex_index]
                    layer.data[li].uv = (p[0] / ru, p[1] / rv)
            ob['ground_surface'] = 'standard paver material with kit parallax height'
            continue
        ob['ground_blend'] = 'showhome_height_blend_v2'
        ca = ob.data.color_attributes.new(name='Col', type='FLOAT_COLOR', domain='CORNER')
        for face in ob.data.polygons:
            for li in face.loop_indices:
                ix = ob.data.loops[li].vertex_index
                layer.data[li].uv = (v[ix][0] / repeat, v[ix][1] / repeat)
                ca.data[li].color = cs[ix]
        ob.data.color_attributes.active_color = ca
    for n, (x0, y0, x1, y1, k) in enumerate(runs_all):
        top = .012 if KINDS[k][0].startswith('std:') else .008
        C.col_box('EXT_Surface_' + str(n), (x0, y0, -.18), (x1, y1, top), KINDS[k][5], parent=root)
    return runs_all


# ------------------------------------------------------------------------------------------------ edging
def edging(root):
    """Concrete edging strips wherever a path, patio or drive meets a lawn or a bed, like the core gardens."""
    hard = [(k, r) for k, r in R.GARDEN_SURFACES + PARK_SURFACES if k in ('paving', 'paving_moss', 'gravel') + PAVERS]
    soft = ('grass', 'longgrass', 'parkgrass', 'mulch', 'soil')
    mat = C.material('ExtEdging', 'concrete', 'edging_strip')
    kerb = C.material('ExtGardenKerb', 'concrete', 'kerb_concrete')
    parts = []
    for k, (x0, y0, x1, y1) in hard:
        drive = k in ('gravel', 'paving') and (y1 - y0) > 20
        for (ax, ay), (bx, by), (nx, ny) in (((x0, y0), (x1, y0), (0, -1)), ((x1, y0), (x1, y1), (1, 0)),
                                             ((x1, y1), (x0, y1), (0, 1)), ((x0, y1), (x0, y0), (-1, 0))):
            length = math.hypot(bx - ax, by - ay)
            steps = max(1, int(length / .5))
            seg = None
            for s in range(steps + 1):
                t = s / steps
                px, py = ax + (bx - ax) * t, ay + (by - ay) * t
                mx, my = px + nx * .2 - (bx - ax) / length * .25 * (s == steps), py + ny * .2 - (by - ay) / length * .25 * (s == steps)
                outside = kind_at(mx, my, [])
                # Soft beds always get an edge; a paver field also gets one against any other hard surface or
                # another paver pattern (once per boundary), never against its own worn variant.
                other = (k in PAVERS and outside is not None and outside not in soft
                         and paver_family(outside) != paver_family(k)
                         and (outside not in PAVERS or paver_family(outside) > paver_family(k)))
                ok = (outside in soft or other) and s < steps
                if ok and seg is None:
                    seg = (px, py)
                if (not ok or s == steps) and seg is not None:
                    end = (px, py)
                    if math.dist(seg, end) > .3:
                        parts.append((seg, end, (nx, ny), drive))
                    seg = None
    for i, ((ax, ay), (bx, by), (nx, ny), drive) in enumerate(parts):
        w, h = (.08, .06) if drive else (.05, .03)
        lo = (min(ax, bx) + (0 if nx == 0 else (0 if nx > 0 else -w)), min(ay, by) + (0 if ny == 0 else (0 if ny > 0 else -w)), 0)
        hi = (max(ax, bx) + (0 if nx == 0 else (w if nx > 0 else 0)), max(ay, by) + (0 if ny == 0 else (w if ny > 0 else 0)), h)
        ob = E.box('EXT_GardenEdging_%03d' % i, lo, hi, kerb if drive else mat, root, bevel=.006)
        ob['part'] = 'residential/edging'
    # The garden kerb behind the core pavement, broken only where a drive or a path crosses it.
    gaps = [(351.9, 355.3), (377.7, 381.1), (403.9, 407.3), (PARK_ENTRANCE[0], PARK_ENTRANCE[2])]
    x = 331.0
    k = 0
    for g0, g1 in gaps + [(443.7, 443.7)]:
        if g0 - x > .2:
            ob = E.box('EXT_GardenKerb_%d' % k, (x, 685.0, 0), (g0, R.FRONT_Y, .1), kerb, root, col='concrete', bevel=.012)
            ob['part'] = 'residential/kerb'
            k += 1
        x = g1
    return len(parts)


def front_walls(root):
    """The middle garden's low brick wall with a concrete coping (brick ties the homes to the worksite)."""
    brick = E.tm('GardenBrick', 'brick', 'ext_brick')
    coping = E.tm('GardenCoping', 'concrete', 'ext_concrete_fresh', (1.08, 1.06, 1.02))
    for i, (x0, x1) in enumerate(R.FRONT_WALLS):
        E.box('EXT_FrontWall_%d' % i, (x0, R.FRONT_Y + .05, 0), (x1, R.FRONT_Y + .3, .52), brick, root, col='brick', bevel=.004)
        E.box('EXT_FrontWallCoping_%d' % i, (x0 - .02, R.FRONT_Y + .02, .52), (x1 + .02, R.FRONT_Y + .33, .6), coping, root, col='concrete', bevel=.01)


def garden_deck(root):
    """The middle garden's raised timber deck for the hot tub, with a step."""
    wood = E.tm('DeckBoards', 'wood_thin', 'ext_wood_weathered', (1.05, 1.0, .95))
    post = E.tm('DeckFrame', 'wood_thick', 'ext_wood_grain', (.8, .78, .75))
    x0, y0, x1, y1 = 363.85, 702.15, 371.0, 707.5
    for k in range(int((x1 - x0) / .126)):
        a = x0 + k * .126
        E.box('EXT_DeckBoard', (a + .003, y0, .27), (a + .123, y1, .3), wood, root, bevel=.003)
    C.col_box('EXT_Deck', (x0, y0, 0), (x1, y1, .3), 'wood_thick', parent=root)
    for x in (x0 + .05, x1 - .05):
        E.box('EXT_DeckFascia', (x - .05, y0, 0), (x + .05, y1, .27), post, root)
    E.box('EXT_DeckFascia', (x0, y1 - .05, 0), (x1, y1 + .02, .27), post, root)
    E.box('EXT_DeckStep', (366.0, y1, 0), (368.6, y1 + .38, .15), wood, root, col='wood_thick', bevel=.005)


def road_markings(root):
    """A yellow keep-clear box on the public street in front of the site entrance (worn paint, no lettering)."""
    yellow = E.tm('RoadYellow', 'asphalt', 'ext_line_paint', (1.0, .78, .2))
    verts, faces = [], []
    x0, y0, x1, y1 = 443.4, 673.5, 450.6, 680.5
    z = .0025

    def quad(pts, mat_verts, mat_faces):
        n = len(mat_verts)
        mat_verts += [(x, y, z) for x, y in pts]
        mat_faces.append((n, n + 1, n + 2, n + 3))
    w = .12
    for (ax, ay), (bx, by) in (((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))):
        lo = (min(ax, bx) - w / 2, min(ay, by) - w / 2)
        hi = (max(ax, bx) + w / 2, max(ay, by) + w / 2)
        quad([lo, (hi[0], lo[1]), hi, (lo[0], hi[1])], verts, faces)
    # Diagonal hatching clipped to the box: parallel strips at 45 degrees, 1 m apart.
    for k in range(-8, 9):
        c = k * 1.0
        pts = []
        for t in [i / 40 for i in range(41)]:
            x = x0 + (x1 - x0) * t
            y = (y0 + y1) / 2 + (x - (x0 + x1) / 2) + c
            if y0 + .1 <= y <= y1 - .1:
                pts.append((x, y))
        if len(pts) < 2:
            continue
        (ax, ay), (bx, by) = pts[0], pts[-1]
        d = w / 2 / math.sqrt(2)
        quad([(ax - d, ay + d), (ax + d, ay - d), (bx + d, by - d), (bx - d, by + d)], verts, faces)
    ob = E.mesh('EXT_RoadMarking_KeepClear', verts, faces, yellow, root)
    ob['part'] = 'terrain/road_markings'
    ob['surface_detail'] = 'painted road marking; visual only'


# ------------------------------------------------------------------------------------------------ park
def park_features(root, FOL):
    stone = E.tm('StoneCladding', 'concrete', 'ext_stone_cladding')
    coping = E.tm('ParkCoping', 'concrete', 'ext_concrete_fresh', (1.1, 1.08, 1.04))
    soil = E.tm('PlanterSoil', 'soil', 'ext_soil_rich')
    # The feature wall: split-face stone on the park side, a raised planter in front of it.
    E.box('EXT_ParkFeatureWall', (411.0, 729.5, 0), (432.0, 730.1, 1.7), stone, root, col='concrete', bevel=.01)
    E.box('EXT_ParkFeatureWallCap', (410.95, 729.45, 1.7), (432.05, 730.15, 1.78), coping, root, col='concrete', bevel=.01)
    E.box('EXT_ParkPlanterFront', (411.0, 727.4, 0), (432.0, 727.65, .55), stone, root, col='concrete', bevel=.01)
    E.box('EXT_ParkPlanterCap', (410.95, 727.35, .55), (432.05, 727.7, .6), coping, root, col='concrete', bevel=.008)
    for x in (411.0, 431.75):
        E.box('EXT_ParkPlanterEnd', (x, 727.65, 0), (x + .25, 729.5, .55), stone, root, col='concrete', bevel=.008)
    E.box('EXT_ParkPlanterSoil', (411.25, 727.65, .4), (431.75, 729.5, .48), soil, root, col='soil')
    for i, x in enumerate((412.6, 415.4, 418.8, 422.0, 425.6, 428.8, 430.6)):
        w = 1.1 + .3 * (i % 3)
        lo, hi = (x - w / 2, 727.75, .45), (x + w / 2, 729.4, .45 + .7 + .2 * (i % 2))
        ob = E.box('FOL_bush_EXT_park_planter_%d' % i, lo, hi, _proxy(), root, bevel=.25)
        _fol(ob, 'bush', lo, hi, FOL)
    # Low hedge along the haul road and a clipped hedge either side of the entrance.
    for name, lo, hi in (('park_road', (442.8, 686.5, 0), (443.7, 733.8, 1.25)),
                         ('park_entrance_w', (409.0, R.FRONT_Y + .2, 0), (414.8, 686.2, .9)),
                         ('park_entrance_e', (420.4, R.FRONT_Y + .2, 0), (435.4, 686.2, .9)),
                         ('park_entrance_ee', (440.2, R.FRONT_Y + .2, 0), (442.8, 686.2, .9))):
        ob = E.box('FOL_hedge_EXT_' + name, lo, hi, _proxy('hedge'), root, bevel=.12)
        _fol(ob, 'hedge', lo, hi, FOL)
        C.col_box('EXT_Hedge_' + name, lo, hi, 'foliage_dense', parent=root)
    # Timber edge round the playground's bark.
    timber = E.tm('PlayEdge', 'wood_thick', 'ext_wood_grain')
    x0, y0, x1, y1 = 419.5, 703.0, 431.5, 715.0
    for lo, hi in (((x0, y0 - .12, 0), (x1, y0, .18)), ((x0, y1, 0), (x1, y1 + .12, .18)),
                   ((x0 - .12, y0 - .12, 0), (x0, y1 + .12, .18)), ((x1, y0 - .12, 0), (x1 + .12, y1 + .12, .18))):
        E.box('EXT_PlayEdge', lo, hi, timber, root, col='wood_thick', bevel=.01)


def park_placements():
    # The props library's playground pieces round out the bark bed (12 x 12 m) and a sandpit on the lawn.
    return [('playground_set', 425.5, 709.0, 0, 0, False), ('see_saw', 425.5, 713.4, 0, 0, False),
            ('roundabout', 421.0, 704.6, 0, 0, False), ('spring_rider', 430.3, 704.4, 0, 200, False),
            ('spring_rider_car', 430.3, 713.6, 0, 160, False), ('sandpit', 414.8, 716.4, 0, 8, False),
            ('garden_bench', 416.0, 725.2, 0, 0, False),
            ('garden_bench', 422.0, 725.2, 0, 0, False), ('garden_bench', 428.0, 725.2, 0, 0, False),
            ('garden_bench', 437.4, 706.0, 0, -90, False), ('garden_bench', 420.0, 701.4, 0, 180, False),
            ('wheelie_bin_lidded_tipped', 418.9, 698.0, 0, 70, False), ('box_small', 434.2, 715.0, 0, 20, False),
            ('compost_bin_cone', 432.4, 701.0, 0, 0, False), ('shuttle_stop', 437.8, 687.3, 0, 0, False)]


PARK_TREES = [('park_lime_w', 412.6, 704.2, 'broad', 11, .95), ('park_lime_e', 439.6, 713.6, 'broad', 12, 1.0),
              ('park_birch_a', 438.6, 690.4, 'columnar', 13, 1.0), ('park_birch_b', 411.6, 690.2, 'columnar', 14, .92),
              ('park_apple', 428.6, 690.8, 'fruit', 15, 1.0), ('park_birch_c', 439.8, 727.0, 'columnar', 16, .85)]


# Understorey shrubs (runtime leaf volumes) in the park, on the deck's lawn islands and along the garden borders.
SHRUBS = [(411.4, 700.6), (411.6, 712.0), (412.2, 720.4), (439.4, 701.0), (441.6, 718.4), (439.8, 729.6), (422.0, 719.2),
          (427.0, 719.2), (412.4, 691.0), (424.0, 691.0), (430.6, 690.4), (426.0, 693.6), (434.2, 692.8),
          (351.4, 814.0), (359.6, 828.0), (352.0, 827.6), (407.4, 814.4), (415.6, 827.6), (415.2, 814.2), (378.8, 826.4),
          (389.6, 815.4), (389.4, 762.0), (391.4, 786.0), (389.0, 792.6), (377.0, 850.0), (378.6, 878.0), (376.6, 872.0),
          (377.6, 762.6), (376.8, 773.8), (332.6, 716.0), (348.6, 726.4), (355.6, 714.0), (358.6, 718.0), (381.4, 722.0),
          (370.0, 726.6), (384.6, 712.0), (407.4, 725.8), (398.0, 726.6)]


def shrubs(root, FOL, seed=5):
    rng = random.Random(seed)
    for i, (x, y) in enumerate(SHRUBS):
        w, d, h = rng.uniform(1.1, 1.8), rng.uniform(.9, 1.4), rng.uniform(.75, 1.3)
        lo, hi = (x - w / 2, y - d / 2, 0.0), (x + w / 2, y + d / 2, h)
        ob = E.box('FOL_bush_EXT_shrub_%02d' % i, lo, hi, _proxy(), root, bevel=min(.25, h * .3))
        _fol(ob, 'bush', lo, hi, FOL, tint='sage_hedge' if i % 3 else 'sage_tree')
    return len(SHRUBS)


def _proxy(kind='bush'):
    m = bpy.data.materials.get('M_V3_ExtensionHedge')
    if m is None:
        m = E.plain('HedgeProxy', 'foliage_dense', (.13, .19, .085), .95)
        m.name = 'M_V3_ExtensionHedge'
    return m


def _fol(ob, kind, lo, hi, FOL, tint='sage_hedge'):
    ob['foliage'] = kind
    ob['density'] = 1
    ob['tint'] = tint
    ob['render_proxy'] = 'runtime leaf volume'
    ob['part'] = 'foliage'
    FOL.append(dict(name=ob.name, foliage=kind, density=1, tint=tint, aabb=dict(min=list(lo), max=list(hi))))


def polygon_slabs(root, strips, seed=21):
    """Loose irregular slabs bedded in a gravel strip along a path edge (the courtyard reference's slab edge)."""
    mat = E.tm('PolygonSlab', 'paving', 'ext_paver_polygon')
    rng = random.Random(seed)
    import numpy as np
    pts = np.random.default_rng(31).random((80, 2))
    gap = []
    for i, (qx, qy) in enumerate(pts):
        d = min(math.hypot(((qx - ox + .5) % 1) - .5, ((qy - oy + .5) % 1) - .5) for j, (ox, oy) in enumerate(pts) if j != i)
        gap.append((d, float(qx), float(1 - qy)))
    centres = [(u, v) for _, u, v in sorted(gap, reverse=True)[:20]]
    n = 0
    for x0, y0, x1, y1 in strips:
        along_x = (x1 - x0) > (y1 - y0)
        length = (x1 - x0) if along_x else (y1 - y0)
        t = .3
        while t < length - .3:
            size = rng.uniform(.45, .8)
            c = (x0 + t, (y0 + y1) / 2 + rng.uniform(-.15, .15)) if along_x else ((x0 + x1) / 2 + rng.uniform(-.15, .15), y0 + t)
            k = rng.choice((5, 6, 7))
            rot = rng.uniform(0, math.pi)
            pts = [(c[0] + math.cos(rot + 2 * math.pi * i / k) * size * .5 * rng.uniform(.75, 1.1),
                    c[1] + math.sin(rot + 2 * math.pi * i / k) * size * .5 * rng.uniform(.75, 1.1)) for i in range(k)]
            verts = [(x, y, .0) for x, y in pts] + [(x, y, .045) for x, y in pts]
            faces = [tuple(reversed(range(k))), tuple(range(k, 2 * k))] + [(i, (i + 1) % k, k + (i + 1) % k, k + i) for i in range(k)]
            ob = E.mesh('EXT_PolygonSlab_%03d' % n, verts, faces, mat, root, repeat=mat['repeat_m'])
            # Map each loose slab inside one stone of the texture (around a well-spaced seed), never across a joint.
            su, sv = centres[n % len(centres)]
            layer = ob.data.uv_layers[0]
            for f in ob.data.polygons:
                for li in f.loop_indices:
                    vx, vy, vz = verts[ob.data.loops[li].vertex_index]
                    layer.data[li].uv = (su + (vx - c[0]) / 16.0, sv + (vy - c[1]) / 16.0 + vz / 16.0)
            ob['part'] = 'park/slabs'
            n += 1
            t += size * .9 + rng.uniform(.05, .25)
    return n


# ------------------------------------------------------------------------------------------------ deck
def deck_surfaces(root, rects, zones):
    """Top surfaces of the parking deck. zones: [(kind, rect)] first match wins; 'pour' kinds are concrete pour
    bays (6 x 8 m) with a random variant, UV offset and turn each, and dark pour joints."""
    fresh = E.tm('PourFresh', 'concrete', 'ext_concrete_fresh')
    stained = E.tm('PourStained', 'concrete', 'ext_concrete_stained')
    cracked = E.tm('PourCracked', 'concrete', 'ext_concrete_cracked')
    fresh2 = E.tm('PourFreshWarm', 'concrete', 'ext_concrete_fresh', (1.06, 1.0, .9))
    pours = [fresh, stained, cracked, stained, fresh2, cracked]
    joint = E.plain('PourJoint', 'concrete', (.035, .034, .032), .9)
    rng = random.Random(77)
    out = {}
    count = 0
    for (x0, y0, x1, y1) in rects:
        xs = sorted({x0, x1} | {v for _, r in zones for v in (r[0], r[2]) if x0 < v < x1} | {x for x in range(int(x0 // 6 * 6), int(x1), 6) if x0 < x < x1})
        ys = sorted({y0, y1} | {v for _, r in zones for v in (r[1], r[3]) if y0 < v < y1} | {y for y in range(int(y0 // 8 * 8), int(y1), 8) if y0 < y < y1})
        for a, b in zip(xs, xs[1:]):
            for c, d in zip(ys, ys[1:]):
                cx, cy = (a + b) / 2, (c + d) / 2
                kind = next((k for k, r in zones if rect_in(cx, cy, r)), 'pour')
                out.setdefault(kind, []).append((a, c, b, d))
                count += 1
    edge_mat = C.material('ExtEdging', 'concrete', 'edging_strip')

    def deck_kind(x, y):
        if not any(rect_in(x, y, r) for r in rects):
            return None
        return next((k for k, r in zones if rect_in(x, y, r)), 'pour')
    strips = 0
    for kind, quads in out.items():
        for (a, c, b, d) in quads:
            for (x, y), lo, hi in (((b + .05, (c + d) / 2), (b - .06, c, 0), (b + .06, d, .035)),
                                   (((a + b) / 2, d + .05), (a, d - .06, 0), (b, d + .06, .035))):
                nb = deck_kind(x, y)
                if nb is None or paver_family(nb) == paver_family(kind):
                    continue
                if kind == 'pour' and nb == 'pour':
                    continue
                ob = E.box('EXT_DeckEdging_%03d' % strips, lo, hi, edge_mat, root, bevel=.006)
                ob['part'] = 'campus/deck_edging'
                strips += 1
    for kind, quads in out.items():
        if kind == 'pour':
            by_mat = {}
            for q in quads:
                by_mat.setdefault(rng.randrange(len(pours)), []).append(q)
            for mi, qs in by_mat.items():
                mat = pours[mi]
                verts, faces, uvs = [], [], []
                rep = mat.get('repeat_m', 4)
                for (a, c, b, d) in qs:
                    n = len(verts)
                    ou, ov, turn = rng.random(), rng.random(), rng.randrange(4)
                    for x, y in ((a, c), (b, c), (b, d), (a, d)):
                        u, v = x / rep, y / rep
                        for _ in range(turn):
                            u, v = -v, u
                        uvs.append((u + ou, v + ov))
                        verts.append((x, y, 0))
                    faces.append((n, n + 1, n + 2, n + 3))
                ob = E.mesh('EXT_DeckPour_%d' % mi, verts, faces, mat, root, uv=None)
                layer = ob.data.uv_layers.new(name='UVMap')
                for f in ob.data.polygons:
                    for li in f.loop_indices:
                        layer.data[li].uv = uvs[ob.data.loops[li].vertex_index]
                ob['part'] = 'campus/deck_surface'
            # Pour joints: thin dark strips on every bay edge.
            jv, jf = [], []
            for (a, c, b, d) in quads:
                for lo, hi in (((a, c - .012), (b, c + .012)), ((a - .012, c), (a + .012, d))):
                    n = len(jv)
                    jv += [(lo[0], lo[1], .002), (hi[0], lo[1], .002), (hi[0], hi[1], .002), (lo[0], hi[1], .002)]
                    jf.append((n, n + 1, n + 2, n + 3))
            ob = E.mesh('EXT_DeckPourJoints', jv, jf, joint, root)
            ob['part'] = 'campus/deck_surface'
        else:
            mat = material(kind) if kind in KINDS else E.tm('Deck_' + kind, 'paving', kind)
            name = KINDS.get(kind, ('std:' + kind,))[0]
            verts, faces = [], []
            z = .008 if not name.startswith('std:') else 0
            for (a, c, b, d) in quads:
                n = len(verts)
                verts += [(a, c, z), (b, c, z), (b, d, z), (a, d, z)]
                faces.append((n, n + 1, n + 2, n + 3))
            ob = C.mesh('EXT_Deck_' + kind, verts, faces, mat, root)
            layer = ob.data.uv_layers[0]
            if name.startswith('std:'):
                e = E.MANIFEST[name[4:]]
                ru, rv = e.get('repeat_uv', [e['repeat_m'], e['repeat_m']])
            else:
                ru = rv = KINDS[kind][2]
            for f in ob.data.polygons:
                for li in f.loop_indices:
                    p = verts[ob.data.loops[li].vertex_index]
                    layer.data[li].uv = (p[0] / ru, p[1] / rv)
            if not name.startswith('std:'):
                ob['ground_blend'] = 'showhome_height_blend_v2'
                ca = ob.data.color_attributes.new(name='Col', type='FLOAT_COLOR', domain='CORNER')
                for f in ob.data.polygons:
                    for li in f.loop_indices:
                        p = verts[ob.data.loops[li].vertex_index]
                        ca.data[li].color = masks(kind, p[0], p[1])
                ob.data.color_attributes.active_color = ca
                for i, (a, c, b, d) in enumerate(quads):
                    C.col_box('EXT_DeckLawn_%s_%d' % (kind, i), (a, c, -.01), (b, d, .008), KINDS[kind][5], parent=root)
            ob['part'] = 'campus/deck_surface'
    report = {k: len(v) for k, v in out.items()}
    report['edging_strips'] = strips
    return report


# ------------------------------------------------------------------------------------------------ paver wear
def _diamond_stone(x, y, a=.2):
    """Outline of the tumbling-block rhombus under world point (x, y), aligned to ext_paver_diamond's UVs."""
    W = a * 3 ** .5
    best = None
    for k in (math.floor(y / (1.5 * a)), math.ceil(y / (1.5 * a))):
        cy = k * 1.5 * a
        off = (k % 2) * W / 2
        cx = round((x - off) / W) * W + off
        d = math.hypot(x - cx, y - cy)
        if best is None or d < best[0]:
            best = (d, cx, cy)
    _, cx, cy = best
    ang = (math.degrees(math.atan2(y - cy, x - cx)) + 360) % 360
    first = 30 if 30 <= ang < 150 else (150 if 150 <= ang < 270 else 270)
    pts = [(cx, cy)] + [(cx + a * math.cos(math.radians(first + 60 * i)), cy + a * math.sin(math.radians(first + 60 * i)))
                        for i in range(3)]
    return _inset(pts, .006)


def _polygon_stone(x, y, rep=6.0):
    """Outline of the irregular slab under world point (x, y), aligned to ext_paver_polygon's UVs (same seeds)."""
    import numpy as np
    pts = np.random.default_rng(31).random((80, 2))
    seeds = []
    for qx, qy in pts:
        wx, wy = qx * rep, (1 - qy) * rep
        for i in range(-1, 2):
            for j in range(-1, 2):
                sx = wx + rep * (math.floor(x / rep) + i)
                sy = wy + rep * (math.floor(y / rep) + j)
                seeds.append((sx, sy))
    seeds.sort(key=lambda q: math.hypot(q[0] - x, q[1] - y))
    sx, sy = seeds[0]
    poly = [(sx - 2, sy - 2), (sx + 2, sy - 2), (sx + 2, sy + 2), (sx - 2, sy + 2)]
    for ox, oy in seeds[1:40]:
        nx, ny = ox - sx, oy - sy
        ln = math.hypot(nx, ny)
        nx, ny = nx / ln, ny / ln
        limit = ln / 2 - .0075 - .004
        poly = _clip(poly, nx, ny, sx, sy, limit)
    return poly


def _clip(poly, nx, ny, sx, sy, limit):
    out = []
    for i, p in enumerate(poly):
        q = poly[(i + 1) % len(poly)]
        dp = (p[0] - sx) * nx + (p[1] - sy) * ny - limit
        dq = (q[0] - sx) * nx + (q[1] - sy) * ny - limit
        if dp <= 0:
            out.append(p)
        if (dp <= 0) != (dq <= 0):
            t = dp / (dp - dq)
            out.append((p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t))
    return out


def _inset(pts, d):
    cx = sum(p[0] for p in pts) / len(pts)
    cy = sum(p[1] for p in pts) / len(pts)
    r = max(math.hypot(p[0] - cx, p[1] - cy) for p in pts)
    f = max(.5, 1 - d / max(r * .5, 1e-3))
    return [(cx + (p[0] - cx) * f, cy + (p[1] - cy) * f) for p in pts]


# (kind, x, y, surface z, lift m, slide m): a few loose stones, lifted on one side and pushed off their bed.
LIFTED = [
    ('paver_diamond', 383.0, 770.0, 0.0, .035, .03), ('paver_diamond', 385.5, 801.5, 0.0, .025, .02),
    ('paver_diamond_worn', 382.0, 838.6, 0.0, .04, .04), ('paver_diamond_worn', 389.0, 852.4, 0.0, .03, .03),
    ('paver_diamond_worn', 384.4, 873.0, 0.0, .045, .05), ('paver_diamond_worn', 392.5, 887.0, 0.0, .03, .02),
    ('paver_polygon_worn', 434.4, 726.0, .012, .035, .03), ('paver_polygon_worn', 424.0, 725.2, .012, .03, .02),
    ('paver_polygon', 416.8, 694.0, .012, .025, .02),
    ('paver_polygon_worn', 400.2, 809.5, 0.0, .04, .04), ('paver_polygon_worn', 419.5, 833.0, 0.0, .03, .03),
]
# Weed clumps in the joints of the worn paver fields and along their edges (runtime leaf volumes).
WEEDS = [(374.2, 842.0), (393.9, 861.5), (386.2, 889.2), (374.0, 878.4), (390.6, 840.6), (395.4, 829.2),
         (422.4, 807.0), (412.0, 835.2), (435.5, 731.2), (411.6, 726.6), (433.4, 719.2), (428.0, 723.9)]


def paver_wear(root, FOL):
    """Lifted stones cut to the texture's own stone outlines (so they sit on their bed), a dark bed showing
    where they slid, and small weed clumps in the worn fields."""
    hole = E.plain('PaverBed', 'soil', (.045, .036, .028), .95)
    rng = random.Random(83)
    n = 0
    for kind, x, y, z, lift, slide in LIFTED:
        outline = _diamond_stone(x, y) if 'diamond' in kind else _polygon_stone(x, y)
        e = E.MANIFEST[KINDS[kind][0][4:]]
        ru, rv = e.get('repeat_uv', [e['repeat_m'], e['repeat_m']])
        k = len(outline)
        bed = [(px, py, z + .0015) for px, py in outline]
        ob = E.mesh('EXT_PaverBed_%02d' % n, bed, [tuple(range(k))], hole, root)
        ob['part'] = 'terrain/paver_wear'
        # Hinge on the edge nearest the slide direction's back; the far side lifts.
        ang = rng.uniform(0, 2 * math.pi)
        dx, dy = math.cos(ang), math.sin(ang)
        along = [px * dx + py * dy for px, py in outline]
        lo_a, hi_a = min(along), max(along)
        cx = sum(p[0] for p in outline) / k
        cy = sum(p[1] for p in outline) / k
        turn = math.radians(rng.uniform(-6, 6))
        verts = []
        for (px, py), t in zip(outline, along):
            rz = lift * (t - lo_a) / max(hi_a - lo_a, 1e-3)
            qx, qy = px - cx, py - cy
            qx, qy = qx * math.cos(turn) - qy * math.sin(turn), qx * math.sin(turn) + qy * math.cos(turn)
            verts.append((cx + qx + dx * slide, cy + qy + dy * slide, z + .004 + rz))
        top = verts
        bottom = [(vx, vy, vz - .05) for vx, vy, vz in verts]
        faces = [tuple(range(k)), tuple(reversed(range(k, 2 * k)))] + [(k + i, k + (i + 1) % k, (i + 1) % k, i) for i in range(k)]
        ob = C.mesh('EXT_LiftedPaver_%02d' % n, top + bottom, faces, material(kind), root)
        layer = ob.data.uv_layers[0]
        src = outline + outline
        for f in ob.data.polygons:
            for li in f.loop_indices:
                vi = ob.data.loops[li].vertex_index
                px, py = src[vi]
                layer.data[li].uv = (px / ru, py / rv)
        ob['part'] = 'terrain/paver_wear'
        n += 1
    for i, (x, y) in enumerate(WEEDS):
        w = rng.uniform(.35, .6)
        h = rng.uniform(.16, .32)
        lo, hi = (x - w / 2, y - w * .4, 0.0), (x + w / 2, y + w * .4, h)
        ob = E.box('FOL_bush_EXT_paver_weed_%02d' % i, lo, hi, _proxy(), root, bevel=min(.1, h * .45))
        _fol(ob, 'bush', lo, hi, FOL, tint='sage_tree')
    return dict(lifted_pavers=n, weed_clumps=len(WEEDS))


# ------------------------------------------------------------------------------------------------ decals
def decals(root, spots):
    """Alpha-clipped ground decals from the 2 x 2 atlas: 0 wet mud, 1 gravel spill, 2 concrete washout, 3 oil."""
    mat = E.tm('GroundDecals', 'soil', 'ext_ground_decals', alpha_clip=True)
    water = E.plain('Puddle', 'water', (.03, .04, .045), .05)
    verts, faces, uvs = [], [], []
    pverts, pfaces = [], []
    rng = random.Random(41)
    for i, (cell, x, y, size, z) in enumerate(spots):
        n = len(verts)
        rot = rng.uniform(0, 2 * math.pi)
        u0, v0 = (cell % 2) * .5, 1 - (cell // 2 + 1) * .5
        for k, (a, b) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1))):
            px = x + (a * math.cos(rot) - b * math.sin(rot)) * size / 2
            py = y + (a * math.sin(rot) + b * math.cos(rot)) * size / 2
            verts.append((px, py, z + .004 + .0005 * (i % 5)))
            uvs.append((u0 + (a + 1) / 2 * .5, v0 + (b + 1) / 2 * .5))
        faces.append((n, n + 1, n + 2, n + 3))
        if cell == 0 and size > 2.0:
            m = len(pverts)
            k = 9
            r = size * .16
            pverts.append((x, y, z + .007))
            for j in range(k):
                a = 2 * math.pi * j / k
                rr = r * rng.uniform(.7, 1.15)
                pverts.append((x + math.cos(a) * rr * 1.3, y + math.sin(a) * rr, z + .007))
            for j in range(k):
                pfaces.append((m, m + 1 + j, m + 1 + (j + 1) % k))
    ob = E.mesh('EXT_GroundDecals', verts, faces, mat, root, uv=None)
    layer = ob.data.uv_layers.new(name='UVMap')
    for f in ob.data.polygons:
        for li in f.loop_indices:
            layer.data[li].uv = uvs[ob.data.loops[li].vertex_index]
    ob['part'] = 'terrain/decals'
    ob['surface_detail'] = 'alpha-clipped painted decals; visual only'
    if pverts:
        pud = E.mesh('EXT_Puddles', pverts, pfaces, water, root)
        pud['part'] = 'terrain/puddles'
        pud['surface_detail'] = 'standing water in ruts; visual only'
    return len(spots)
