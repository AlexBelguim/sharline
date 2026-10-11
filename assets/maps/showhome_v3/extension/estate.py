"""Estate V2: seven closed street homes round the core (DIRECTION_LOG 25/26, art/briefs/extraction_fill/PLAN.md 5.4).

The estate continues the extension's street homes: the same detached home (the closed_home_* catalog props from
build_closed_homes.py: no interior, no loot, windows backed by blinds, curtains or boards, locked doors), 26 m plots,
a front garden of 6.6 m to the front wall, back gardens, hedges between the plots, a picket front with a gate, one
car on each drive and garden props that differ per plot.
- P1 and P2 on the pads beside the core (x 297..323 and 417..443), facing north across the v3 public street to the
  extension's homes; their back gardens run down to y 625.
- S1-S5, a row across the south centred on the core (x 305..435, 26 m apart), facing south over a footpath and a
  green by the Old Road; their back gardens run up to the core's south hedge (y 620; the hedge stands at 620.55).
- The green (x 300..436, up to y 576.5): mown lawn north of the extraction map's hedgerow along the Old Road (its
  south edge follows that hedge), young trees, benches and bins; street lamps along the footpath.
The roads and footpaths (the link to the Old Road, the footpath along the row's fronts, the West Gate footpath) are
the extraction builder's. Plot-local frame: u across the plot (the closed home's own x), v from the front boundary
into the plot; a north-facing plot is the same layout turned 180 degrees about its centre line.
Design frame, metres, X east, Y north, Z up; the extraction map's frame too.
"""
import json
import math
import random
from pathlib import Path

import bpy

import common as C
import ext_common as E
import residential as R
import site_ground as SG

HERE = Path(__file__).resolve().parent
FRONT_GARDEN = 6.6          # front boundary to the front wall
HOME_D = 10.3
HOME_HALF = 6.15
PLOT_HALF = 13.0
SURFACE_Z = .014            # above the core's ground (.008) on the pads, and the terrain (0) elsewhere
GREEN = [300.0, 560.5, 436.0, 576.5]
GREEN_Z = .03               # the terrain dips and rises 2-4 cm south of the flat zone (y < 576)


def green_south(x):
    """The green's south edge: 1.4 m north of the hedgerow along the Old Road (extraction hedge_16, which climbs
    from y 561.5 at x 317 to 571.6 at x 426)."""
    return max(GREEN[1], 562.9 + .093 * (x - 317.0))
PLOTS = [
    dict(id='P1', cx=310.0, front=671.0, facing='N', depth=46.0, home='closed_home_sage', theme='family', car='sedan_car_sage'),
    dict(id='P2', cx=430.0, front=671.0, facing='N', depth=46.0, home='closed_home_cedar', theme='landscaped', car='suv_car_clay'),
    dict(id='S1', cx=318.0, front=582.0, facing='S', depth=38.0, home='closed_home_clay', theme='veg', car='city_car'),
    dict(id='S2', cx=344.0, front=582.0, facing='S', depth=38.0, home='closed_home_sage', theme='letgo', car='sedan_car_slate'),
    dict(id='S3', cx=370.0, front=582.0, facing='S', depth=38.0, home='closed_home_cedar', theme='family', car='pickup_truck_sage'),
    dict(id='S4', cx=396.0, front=582.0, facing='S', depth=38.0, home='closed_home_clay', theme='elderly', car='suv_car_cream'),
    dict(id='S5', cx=422.0, front=582.0, facing='S', depth=38.0, home='closed_home_sage', theme='landscaped', car='sedan_car_graphite'),
]
# Ground kinds per theme: front lawn, back lawn, drive, path, patio.
THEMES = {
    'family': dict(front='grass', back='grass', drive='gravel', path='paving', patio='paving'),
    'letgo': dict(front='longgrass', back='longgrass', drive='paving_moss', path='paving_moss', patio='paving_moss'),
    'landscaped': dict(front='gravel', back='grass', drive='paving', path='paving', patio='paver_polygon'),
    'veg': dict(front='grass', back='grass', drive='gravel', path='paving', patio='paving'),
    'elderly': dict(front='grass', back='grass', drive='paving', path='paving', patio='paving'),
}


def door_u(home):
    """The closed home's front door centre along its front (prop-local x), from build_closed_homes' report."""
    rep = json.loads((HERE / 'closed_homes_report.json').read_text(encoding='utf8'))[home]
    doors = [o for o in rep['openings'] if o['facade'] == 'front' and o['kind'] == 'door' and o['z0'] < 1]
    return round((doors[0]['u0'] + doors[0]['u1']) / 2, 3)


def frame(p):
    """to_world(u, v) and the yaw offset of a plot (a north-facing plot is turned 180 degrees)."""
    if p['facing'] == 'S':
        return (lambda u, v: (p['cx'] + u, p['front'] + v)), 0.0
    return (lambda u, v: (p['cx'] - u, p['front'] - v)), 180.0


def world_rect(p, u0, v0, u1, v1):
    to, _ = frame(p)
    (xa, ya), (xb, yb) = to(u0, v0), to(u1, v1)
    return [round(min(xa, xb), 3), round(min(ya, yb), 3), round(max(xa, xb), 3), round(max(ya, yb), 3)]


def layout(p):
    """Plot-local pieces: s = which side the door and drive are on, the drive and path spans, the house."""
    d = door_u(p['home'])
    s = 1 if d >= 0 else -1
    drive = sorted((s * 7.6, s * 11.0))
    path = (d - .6, d + .6)
    return dict(s=s, door=d, drive=drive, path=path, house=(-HOME_HALF, FRONT_GARDEN, HOME_HALF, FRONT_GARDEN + HOME_D))


def surfaces(p):
    """(kind, world rect) first match wins; the plot's own lawns fill the rest."""
    T = THEMES[p['theme']]
    L = layout(p)
    s, depth = L['s'], p['depth']
    back0 = FRONT_GARDEN + HOME_D
    # The patio is behind the patio door (on the side away from the front door); the landscaped terrace is wider.
    pu0, pu1 = (-6.0, 6.0) if p['theme'] == 'landscaped' else sorted((s * -5.5, s * 1.5))
    pv = 5.0 if p['theme'] == 'landscaped' else 3.6
    out = [(T['path'], world_rect(p, L['path'][0], 0, L['path'][1], FRONT_GARDEN)),
           (T['drive'], world_rect(p, L['drive'][0], 0, L['drive'][1], back0 - 1.0)),
           (T['patio'], world_rect(p, pu0, back0, pu1, back0 + pv))]
    if p['theme'] == 'veg':
        out.append(('soil', world_rect(p, s * 1.5, back0 + 9.0, s * 7.5, back0 + 17.5)))
    if p['theme'] in ('elderly', 'landscaped'):
        out.append(('mulch', world_rect(p, -12.6, back0 + 2, -11.2, depth - .8)))
        out.append(('mulch', world_rect(p, 11.2, back0 + 2, 12.6, depth - .8)))
    if p['theme'] == 'elderly':
        out.append(('mulch', world_rect(p, -HOME_HALF, FRONT_GARDEN - 1.2, L['path'][0] - .1, FRONT_GARDEN - .1)))
    # A gravel drip strip along the front wall, and a back-door path to the patio on the drive side.
    out.append(('gravel', world_rect(p, -HOME_HALF, FRONT_GARDEN - .5, HOME_HALF, FRONT_GARDEN)))
    return out


def _cells(region, rects, hole, default_of, step=2.0):
    x0, y0, x1, y1 = region
    xs = {x0, x1} | {x0 + k * step for k in range(1, int((x1 - x0) / step))}
    ys = {y0, y1} | {y0 + k * step for k in range(1, int((y1 - y0) / step))}
    for _, r in rects:
        xs.update(v for v in (r[0], r[2]) if x0 <= v <= x1)
        ys.update(v for v in (r[1], r[3]) if y0 <= v <= y1)
    if hole:
        xs.update(v for v in (hole[0], hole[2]) if x0 <= v <= x1)
        ys.update(v for v in (hole[1], hole[3]) if y0 <= v <= y1)
    xs, ys = sorted(xs), sorted(ys)
    for ya, yb in zip(ys, ys[1:]):
        for xa, xb in zip(xs, xs[1:]):
            cx, cy = (xa + xb) / 2, (ya + yb) / 2
            if hole and hole[0] < cx < hole[2] and hole[1] < cy < hole[3]:
                continue
            k = next((k for k, r in rects if r[0] <= cx <= r[2] and r[1] <= cy <= r[3]), None) or default_of(cx, cy)
            yield xa, ya, xb, yb, k


def build_ground(root):
    """Garden and green surfaces (visual meshes per kind, thin collision boxes per merged run)."""
    acc = {}
    boxes = []

    def add(xa, ya, xb, yb, k, z):
        v, f, cs = acc.setdefault((k, z), ([], [], []))
        n = len(v)
        zz = z + (.004 if SG.KINDS[k][0].startswith('std:') else 0)
        q = [(xa, ya, zz), (xb, ya, zz), (xb, yb, zz), (xa, yb, zz)]
        v.extend(q)
        f.append(tuple(n + i for i in range(4)))
        cs.extend(SG.masks(k, x, y) for x, y, _ in q)
        boxes.append((xa, ya, xb, yb, k, zz))
    for p in PLOTS:
        region = world_rect(p, -PLOT_HALF, 0, PLOT_HALF, p['depth'])
        L = layout(p)
        hole = world_rect(p, *L['house'])
        T = THEMES[p['theme']]
        to, _ = frame(p)
        front_y = p['front']

        def default_of(x, y, T=T, p=p):
            v = (y - p['front']) if p['facing'] == 'S' else (p['front'] - y)
            return T['front'] if v < FRONT_GARDEN else T['back']
        for c in _cells(region, surfaces(p), hole, default_of):
            add(*c, SURFACE_Z)
    for k in range(int((GREEN[2] - GREEN[0]) / 4.0)):
        xa, xb = GREEN[0] + 4.0 * k, GREEN[0] + 4.0 * (k + 1)
        ya, yb = green_south(xa), green_south(xb)
        if GREEN[3] - max(ya, yb) < 1.5:
            continue
        v, f, cs = acc.setdefault(('parkgrass', GREEN_Z), ([], [], []))
        n = len(v)
        q = [(xa, ya, GREEN_Z), (xb, yb, GREEN_Z), (xb, GREEN[3], GREEN_Z), (xa, GREEN[3], GREEN_Z)]
        v.extend(q)
        f.append(tuple(n + i for i in range(4)))
        cs.extend(SG.masks('parkgrass', x, y) for x, y, _ in q)
        boxes.append((xa, max(ya, yb), xb, GREEN[3], 'parkgrass', GREEN_Z))
    names = []
    for (k, z), (v, f, cs) in acc.items():
        mat = SG.material(k)
        name, family, repeat, cls, tint, phys = SG.KINDS[k]
        ob = C.mesh('EXT_Estate_Ground_%s_%d' % (k, int(z * 1000)), v, f, mat, root)
        ob['part'] = 'estate/ground'
        layer = ob.data.uv_layers[0]
        if name.startswith('std:'):
            e = E.MANIFEST[name[4:]]
            ru, rv = e.get('repeat_uv', [e['repeat_m'], e['repeat_m']])
            for face in ob.data.polygons:
                for li in face.loop_indices:
                    q = v[ob.data.loops[li].vertex_index]
                    layer.data[li].uv = (q[0] / ru, q[1] / rv)
        else:
            ob['ground_blend'] = 'showhome_height_blend_v2'
            ca = ob.data.color_attributes.new(name='Col', type='FLOAT_COLOR', domain='CORNER')
            for face in ob.data.polygons:
                for li in face.loop_indices:
                    ix = ob.data.loops[li].vertex_index
                    layer.data[li].uv = (v[ix][0] / repeat, v[ix][1] / repeat)
                    ca.data[li].color = cs[ix]
            ob.data.color_attributes.active_color = ca
        names.append(ob.name)
    # Collision: merge cells of one kind along x, then along y, into boxes.
    runs = {}
    for xa, ya, xb, yb, k, zz in sorted(boxes, key=lambda b: (b[1], b[0])):
        key = (round(ya, 4), round(yb, 4), k, zz)
        lst = runs.setdefault(key, [])
        if lst and abs(lst[-1][2] - xa) < 1e-6:
            lst[-1][2] = xb
        else:
            lst.append([xa, ya, xb, yb])
    merged = {}
    for (ya, yb, k, zz), lst in sorted(runs.items()):
        for xa, _, xb, _ in lst:
            key = (round(xa, 4), round(xb, 4), k, zz)
            old = merged.get(key)
            if old and abs(old[-1][3] - ya) < 1e-6:
                old[-1][3] = yb
            else:
                merged.setdefault(key, []).append([xa, ya, xb, yb])
    n = 0
    for (xa, xb, k, zz), lst in merged.items():
        for r in lst:
            C.col_box('EXT_EstateSurface_%d' % n, (r[0], r[1], -.18), (r[2], r[3], zz), SG.KINDS[k][5], parent=root)
            n += 1
    return dict(meshes=names, surface_volumes=n)


def hedges(root, FOL):
    """Hedges between the plots (low in front, tall behind), along the outer sides and the backs."""
    rows = []

    def h(name, lo, hi, kind='hedge'):
        R.hedge(root, 'Estate_' + name, lo, hi, FOL, kind=kind)
        rows.append(name)
    for group, plots in (('P1', [PLOTS[0]]), ('P2', [PLOTS[1]]), ('S', PLOTS[2:])):
        p0, p1 = plots[0], plots[-1]
        lines = [p0['cx'] - PLOT_HALF] + [p['cx'] + PLOT_HALF for p in plots]
        for k, x in enumerate(lines):
            p = p0
            if p['facing'] == 'S':
                yf, yh, yb = p['front'] + .3, p['front'] + FRONT_GARDEN, p['front'] + p['depth']
                h('%s_side%d_front' % (group, k), (x - .4, yf, 0), (x + .4, yh, 1.0))
                h('%s_side%d_back' % (group, k), (x - .4, yh, 0), (x + .4, yb, 2.2))
            else:
                yf, yh, yb = p['front'] - .3, p['front'] - FRONT_GARDEN, p['front'] - p['depth']
                h('%s_side%d_front' % (group, k), (x - .4, yh, 0), (x + .4, yf, 1.0))
                h('%s_side%d_back' % (group, k), (x - .4, yb, 0), (x + .4, yh, 2.2))
        if group == 'S':
            # The core's south hedge (x 330.35..409.65, y 620.55..621.85) closes S2-S4; S1 and S5 need their own.
            h('S_back_west', (p0['cx'] - PLOT_HALF - .4, 619.2, 0), (330.6, 620.0, 2.2))
            h('S_back_east', (409.4, 619.2, 0), (p1['cx'] + PLOT_HALF + .4, 620.0, 2.2))
        else:
            yb = p0['front'] - p0['depth']
            h('%s_back' % group, (p0['cx'] - PLOT_HALF + .4, yb, 0), (p0['cx'] + PLOT_HALF - .4, yb + .8, 2.0))
    return rows


# ------------------------------------------------------------------------------------------------ placements
def _fence(p, L, rows, to, base):
    """Picket front along the front boundary, with a gate on the path and the drive left open."""
    s = L['s']
    gaps = sorted([(L['door'] - 1.05, L['door'] + 1.05), (L['drive'][0] - .05, L['drive'][1] + .05)])
    spans = []
    u = -PLOT_HALF + .45
    for g0, g1 in gaps:
        if g0 - u > .8:
            spans.append((u, g0))
        u = g1
    if PLOT_HALF - .45 - u > .8:
        spans.append((u, PLOT_HALF - .45))
    for u0, u1 in spans:
        # Whole panels scaled 0.8..1.25 (the catalog's uniform-scale range) to fill each run; the short panel for
        # runs under 1.66 m.
        span = u1 - u0
        pid, width = ('picket_panel', 2.07) if span >= 1.66 else ('picket_panel_short', 1.82)
        n = max(1, round(span / width))
        while span / n / width > 1.25:
            n += 1
        while n > 1 and span / n / width < .8:
            n -= 1
        step = span / n
        if not .8 <= step / width <= 1.25:
            continue
        for k in range(n):
            if p['theme'] == 'letgo' and k == 1:
                continue           # one panel down and gone
            x, y = to(u0 + step * (k + .5), .25)
            rows.append((pid, round(x, 3), round(y, 3), 0, base, False, round(step / width, 3)))
    x, y = to(L['door'], .25)
    rows.append(('garden_gate', round(x, 3), round(y, 3), 0, base, False))


def _low_hedge_front(p, L, root, FOL, to):
    """The landscaped plots have a clipped low hedge instead of pickets."""
    gaps = sorted([(L['door'] - .9, L['door'] + .9), (L['drive'][0], L['drive'][1])])
    u = -PLOT_HALF + .45
    k = 0
    for g0, g1 in gaps + [(PLOT_HALF - .45, PLOT_HALF)]:
        if g0 - u > .6:
            (xa, ya), (xb, yb) = to(u, .05), to(g0, .75)
            R.hedge(root, 'Estate_%s_front%d' % (p['id'], k), (min(xa, xb), min(ya, yb), 0), (max(xa, xb), max(ya, yb), .9), FOL)
            k += 1
        u = g1


# Garden life per theme, canonical frame (the drive on +u; mirrored with the plot's door side): (prop, u, v, yaw,
# scale). v < 0 counts from the plot's back boundary (depth + v).
THEME_PROPS = {
    'family': [('trampoline_round', -7.0, -11.0, 0, 1), ('rotary_washing_line', 2.5, 24.0, 15, 1), ('kids_bike', -10.4, 18.6, 70, 1),
               ('toy_set', -3.8, 21.2, 30, 1), ('bbq_kettle_grill', 3.4, 19.2, 20, 1), ('patio_set_parasol', -1.8, 19.6, 0, 1),
               ('shed_sage', 9.4, -3.0, 270, 1), ('compost_bin_cone', -11.4, -1.4, 0, 1), ('swing_set', -2.0, -4.5, 0, 1),
               ('kit_tree_apple', -9.6, -6.5, 40, .85)],
    'letgo': [('shed_clay', -9.4, -2.4, 90, 1), ('garden_bench', 1.0, 22.0, 186, 1), ('paddling_pool_ring', 5.0, 27.0, 0, 1),
              ('compost_bin_cone', 11.4, -1.4, 0, 1), ('wheelie_bin_lidded_tipped', 11.6, 4.4, 200, 1),
              ('patio_chair_slatted_tipped', -3.0, 19.4, 40, 1), ('kit_tree_birch_b', 8.0, -5.5, 120, .85)],
    'landscaped': [('plant_pots', -3.0, 4.4, 0, 1), ('sun_lounger', -4.4, 24.4, 0, 1), ('sun_lounger', -2.8, 24.4, 6, 1),
                   ('patio_set_parasol', 2.8, 20.2, 0, 1), ('garden_bench', 0.0, -1.3, 180, 1),
                   ('kit_tree_birch_b', -10.0, 27.0, 200, .8), ('kit_tree_birch_b', 10.0, -6.0, 80, .8), ('raised_planter', 6.0, -2.0, 0, 1)],
    'veg': [('raised_bed_sleeper', 4.5, 27.5, 90, 1), ('raised_bed_sleeper', 1.8, 27.5, 90, 1), ('greenhouse', -8.0, -4.0, 0, 1),
            ('compost_bin_cone', 11.4, -1.4, 0, 1), ('compost_bin_cone', 10.4, -1.4, 0, 1), ('garden_tools', 7.2, 24.6, 40, 1),
            ('rotary_washing_line', -3.0, 22.4, 0, 1), ('kit_tree_apple', 9.4, 21.6, 10, .85), ('rain_tank', 9.6, 17.9, 0, 1)],
    'elderly': [('rose_bush', -4.2, 5.5, 0, 1), ('rose_bush_small', -2.4, 5.7, 0, 1), ('rose_bush', -5.8, 5.5, 40, 1),
                ('garden_bench', -1.4, 19.0, 180, 1), ('plant_pots', 2.6, 19.2, 0, 1), ('washing_line', 6.0, 26.0, 0, 1),
                ('shed', -9.4, -2.8, 90, 1), ('rose_arch', 0.0, 30.0, 0, 1), ('kit_tree_apple', -7.0, 27.0, 70, .9)],
}


def placements():
    rows = []
    for p in PLOTS:
        to, base = frame(p)
        L = layout(p)
        s = L['s']
        x, y = to(0.0, FRONT_GARDEN + HOME_D / 2)
        rows.append((p['home'], round(x, 3), round(y, 3), 0, base, False))
        cu = (L['drive'][0] + L['drive'][1]) / 2
        cx, cy = to(cu, 3.3)
        rows.append((p['car'], round(cx, 3), round(cy, 3), 0, (base + (180 if p['id'] in ('P1', 'S2', 'S4') else 0)) % 360, False))
        bx, by = to(s * 12.0, 1.3)
        rows.append(('wheelie_bin_lidded', round(bx, 3), round(by, 3), 0, (base + 90 * s) % 360, False))
        if p['theme'] != 'letgo':
            bx, by = to(s * 12.0, 2.2)
            rows.append(('wheelie_bin_lidded', round(bx, 3), round(by, 3), 0, (base + 90 * s) % 360, False))
        if p['theme'] != 'landscaped':          # the landscaped plots have a low hedge (build())
            _fence(p, L, rows, to, base)
        for pid, u, v, yaw, scale in THEME_PROPS[p['theme']]:
            vv = p['depth'] + v if v < 0 else v
            x, y = to(s * u, vv)
            row = (pid, round(x, 3), round(y, 3), 0, round((base + (yaw if s > 0 else -yaw)) % 360, 1), False)
            rows.append(row + ((scale,) if scale != 1 else ()))
    # The green: young trees, benches facing the Old Road, bins; lamps along the footpath.
    for k, x in enumerate((318.0, 343.0, 368.0, 393.0)):
        pid = 'kit_tree_birch_b' if k % 2 == 0 else 'kit_tree_apple'
        y = round(green_south(x) + .45 * (GREEN[3] - green_south(x)), 2)
        rows.append((pid, x, y, GREEN_Z, (k * 73) % 360, False, .8))          # young: the smallest the catalog allows
    for x in (331.0, 356.0, 381.0):
        y = round(green_south(x) + .6 * (GREEN[3] - green_south(x)), 2)
        rows.append(('garden_bench', x, y, GREEN_Z, 0, False))
        rows.append(('litter_bin', x + 1.6, y + .2, GREEN_Z, 0, False))
    for x in (310.0, 370.0, 430.0):
        rows.append(('street_lamp', x, 577.4, 0, 90, False))
    return rows


def report():
    out = []
    for p in PLOTS:
        L = layout(p)
        out.append(dict(id=p['id'], home=p['home'], facing=p['facing'], theme=p['theme'], car=p['car'],
                        plot=world_rect(p, -PLOT_HALF, 0, PLOT_HALF, p['depth']), house=world_rect(p, *L['house']),
                        drive=world_rect(p, L['drive'][0], 0, L['drive'][1], FRONT_GARDEN + HOME_D - 1.0),
                        front_path=world_rect(p, L['path'][0], 0, L['path'][1], FRONT_GARDEN)))
    return dict(plots=out, green=GREEN, closed=True, interiors='none', loot='none',
                v3_rects_for_the_terrain=[[297, 625, 323, 671], [417, 625, 443, 671], [305, 582, 435, 620.0], GREEN])


def build(root, FOL):
    g = build_ground(root)
    hd = hedges(root, FOL)
    for p in PLOTS:
        if p['theme'] == 'landscaped':
            _low_hedge_front(p, layout(p), root, FOL, frame(p)[0])
    rep = report()
    rep.update(ground=g, hedges=len(hd))
    return rep
