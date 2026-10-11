"""Construction stages of the four campus apartment buildings, added onto the shared concrete frames.

  building 0: finished outside (exposed brick ground floor, rendered upper floors, glazed windows, parapet) with an
              interior (corridor, apartments, party and room walls with door openings, floor finishes);
  building 1: part done: the first upper floor finished outside, brick going up on the next one (abandoned mid-course),
              a brick plinth started on the ground floor, scaffolding;
  building 2: bare skeleton (scaffolding on one face only);
  building 3: open foundation (parking_basement).

Design frame metres, X east, Y north, Z up. All three frames share the column grid of building 0 shifted by
SHIFTS. Walls are convex boxes with matching collision (brick and render stop bullets, partitions are drywall).
Every route the stair QA walks stays clear: the ground-floor entrance on the courtyard face is open, and no wall
enters the stair and lift core.
"""
import random

import common as C
import ext_common as E

SHIFTS = [(0, 0), (52, 0), (0, 88), (52, 88)]
STAGES = ['finished', 'partial', 'skeleton', 'foundation']
X0, X1, Y0, Y1 = 345.0, 371.0, 750.0, 804.0
COLS_X = [345.225, 353.75, 362.25, 370.775]
COLS_Y = [750.225, 759.0, 768.0, 777.0, 786.0, 795.0, 803.775]
LEVEL = 3.2
SLAB = .22
OUT = .06            # the skin stands this far proud of the slab edge
SKIN = .28
CORE = [362.8, 751.8, 368.6, 762.3]          # stairs and lift, kept clear of every wall
ENTRANCE = (752.1, 756.6)                     # ground-floor opening on the courtyard face (stair route y 753.1..754.9)


def materials():
    return dict(
        brick=E.tm('FacadeBrick', 'brick', 'ext_brick'),
        render=E.tm('FacadeRender', 'concrete', 'ext_concrete_fresh', (1.18, 1.14, 1.06)),
        render_band=E.tm('FacadeBand', 'concrete', 'ext_concrete_formwork', (.9, .9, .92)),
        frame=E.plain('WindowFrame', 'sheet_metal', (.035, .038, .042), .45, .4),
        sill=E.tm('WindowSill', 'concrete', 'ext_concrete_fresh', (.9, .9, .88)),
        glass=E.plain('FacadeGlass', 'glass', (.18, .24, .27), .08, 0),
        plaster=E.plain('InteriorPlaster', 'drywall', (.62, .6, .55), .85),
        partition=E.plain('PartitionDrywall', 'drywall', (.55, .53, .49), .85),
        laminate=E.tm('FloorLaminate', 'wood_thin', 'ext_wood_grain', (1.6, 1.45, 1.25)),
        corridor=E.tm('CorridorFloor', 'concrete', 'ext_concrete_stained', (1.1, 1.08, 1.05)),
        coping=E.plain('ParapetCoping', 'sheet_metal', (.09, .095, .1), .4, .5),
        mortar=E.tm('FreshMortar', 'concrete', 'ext_concrete_fresh', (.8, .8, .78)),
    )


def windows_along(u0, u1, pitch, width, avoid=()):
    """Window centres along a facade, every `pitch` metres, never inside an avoided span."""
    out = []
    n = int((u1 - u0 - 1.2) // pitch)
    start = u0 + (u1 - u0 - (n - 1) * pitch) / 2
    for k in range(n):
        c = start + k * pitch
        if any(a - width / 2 - .4 < c < b + width / 2 + .4 for a, b in avoid):
            continue
        out.append(c)
    return out


def wall(root, name, axis, lo, hi, u0, u1, z0, z1, openings, mat, phys, col=True):
    """A wall slab across `axis` ('x': the wall's thickness lies along X from lo to hi, it runs along Y from u0 to u1)
    with rectangular openings (ua, za, ub, zb). Split into convex boxes; returns the pieces."""
    pieces = []
    ops = sorted([o for o in openings if o[2] > u0 and o[0] < u1], key=lambda o: o[0])
    u = u0
    for ua, za, ub, zb in ops:
        ua, ub = max(ua, u0), min(ub, u1)
        if ua - u > .02:
            pieces.append((u, z0, ua, z1))
        if za - z0 > .02:
            pieces.append((ua, z0, ub, za))
        if z1 - zb > .02:
            pieces.append((ua, zb, ub, z1))
        u = ub
    if u1 - u > .02:
        pieces.append((u, z0, u1, z1))
    obs = []
    for k, (a, za, b, zb) in enumerate(pieces):
        if axis == 'x':
            p0, p1 = (lo, a, za), (hi, b, zb)
        else:
            p0, p1 = (a, lo, za), (b, hi, zb)
        ob = E.box('%s_%d' % (name, k), p0, p1, mat, root, col=phys if col else None)
        obs.append(ob)
    return obs


def window_details(root, name, axis, outer, inward, ua, za, ub, zb, M, glazed):
    """Dark frame, a concrete sill and (if glazed) a 15 mm pane set 0.1 m in from the outer face."""
    s = -inward          # outward sign along the axis
    f = .05
    depth_lo, depth_hi = sorted((outer + inward * .02, outer + inward * .12))

    def b(n, u_lo, u_hi, z_lo, z_hi, d_lo, d_hi, mat, phys=None):
        if axis == 'x':
            return E.box(n, (d_lo, u_lo, z_lo), (d_hi, u_hi, z_hi), mat, root, col=phys)
        return E.box(n, (u_lo, d_lo, z_lo), (u_hi, d_hi, z_hi), mat, root, col=phys)
    b(name + '_FrameL', ua, ua + f, za, zb, depth_lo, depth_hi, M['frame'])
    b(name + '_FrameR', ub - f, ub, za, zb, depth_lo, depth_hi, M['frame'])
    b(name + '_FrameT', ua, ub, zb - f, zb, depth_lo, depth_hi, M['frame'])
    b(name + '_FrameB', ua, ub, za, za + f, depth_lo, depth_hi, M['frame'])
    if ub - ua > 1.2:
        mid = (ua + ub) / 2
        b(name + '_Mullion', mid - .025, mid + .025, za, zb, depth_lo, depth_hi, M['frame'])
    sill_lo, sill_hi = sorted((outer - s * 0 + inward * .02, outer + s * .06))
    if za > .2:
        b(name + '_Sill', ua - .05, ub + .05, za - .06, za, sill_lo, sill_hi, M['sill'])
    if glazed:
        g0, g1 = sorted((outer + inward * .07, outer + inward * .085))
        b(name + '_Glass', ua + f, ub - f, za + f, zb - f, g0, g1, M['glass'], 'glass')


def facade_level(root, b, level, faces, M, kind_by_level, glazing, rng, entrance=True):
    """One storey of facade skin on the given faces ('E', 'W', 'S', 'N') with windows."""
    dx, dy = SHIFTS[b]
    z0 = 0 if level == 0 else level * LEVEL - SLAB
    z1 = (level + 1) * LEVEL - SLAB
    mat = M[kind_by_level(level)]
    phys = 'brick' if kind_by_level(level) == 'brick' else 'concrete'
    sill = z0 + (.95 if level == 0 else 1.0 + SLAB)
    head = z0 + (2.45 if level == 0 else 2.55 + SLAB)
    for face in faces:
        if face in ('E', 'W'):
            plane = (X1 + dx + OUT) if face == 'E' else (X0 + dx - OUT)
            inward = -1 if face == 'E' else 1
            lo, hi = sorted((plane, plane + inward * SKIN))
            # East and west skins stop inside the south and north skins: no two faces share a corner plane.
            u0, u1 = Y0 + dy - OUT + SKIN, Y1 + dy + OUT - SKIN
            avoid = [(ENTRANCE[0] + dy, ENTRANCE[1] + dy)] if (face == 'E' and level == 0) else []
            # Two windows per 9 m structural bay, never on a column line or a party wall.
            centres = [Y0 + dy + 2.25 + 4.5 * k for k in range(12)]
            centres = [c for c in centres if not any(a - 1.3 < c < b + 1.3 for a, b in avoid)]
            ops = [(c - .85, sill, c + .85, head) for c in centres]
            if face == 'E' and level == 0 and entrance:
                ops.append((ENTRANCE[0] + dy, z0, ENTRANCE[1] + dy, z0 + 2.85))
            axis = 'x'
        else:
            plane = (Y1 + dy + OUT) if face == 'N' else (Y0 + dy - OUT)
            inward = -1 if face == 'N' else 1
            lo, hi = sorted((plane, plane + inward * SKIN))
            u0, u1 = X0 + dx - OUT, X1 + dx + OUT
            centres = [349.0 + dx, 358.2 + dx, 366.5 + dx]
            ops = [(c - .8, sill, c + .8, head) for c in centres]
            axis = 'y'
        name = 'EXT_B%d_Facade_%s%d' % (b, face, level)
        for ob in wall(root, name, axis, lo, hi, u0, u1, z0, z1, ops, mat, phys):
            ob['part'] = 'apartment_facade'
            ob['building_id'] = 'apartment_%d' % b
        for k, (ua, za, ub, zb) in enumerate(ops):
            if zb - za > 2.7 and za <= z0 + .01:
                continue      # the entrance stays open
            glazed = glazing and rng.random() > .14
            window_details(root, '%s_Win%d' % (name, k), axis, plane, inward, ua, za, ub, zb, M, glazed)
        # A cast band under each upper storey, flush with the skin, marks the floor line.
        if level > 0:
            band_lo, band_hi = sorted((plane - inward * .015, plane + inward * .1))
            if axis == 'x':
                E.box(name + '_Band', (band_lo, u0, z0), (band_hi, u1, z0 + .22), M['render_band'], root)
            else:
                E.box(name + '_Band', (u0, band_lo, z0), (u1, band_hi, z0 + .22), M['render_band'], root)


def balconies(root, b, M, rng):
    """Cantilevered balconies on the courtyard face of the finished building: every other bay, storeys 1-4, glass
    and steel balustrades; a few with a chair or a plant pot left behind (props), one balustrade pane missing."""
    dx, dy = SHIFTS[b]
    x0 = X1 + dx + OUT
    out = []
    for level in range(1, 5):
        z = level * LEVEL
        for m in (1, 3, 5):
            c = Y0 + dy + 4.5 + 9 * m
            lo, hi = (x0, c - 2.2, z - .2), (x0 + 1.35, c + 2.2, z)
            E.box('EXT_B%d_Balcony_L%d_%d' % (b, level, m), lo, hi, M['render'], root, col='concrete', bevel=.01)['part'] = 'apartment_facade'
            rail_x = x0 + 1.3
            for y in (c - 2.15, c + 2.15):
                E.tube('EXT_B%d_BalconyPost' % b, (rail_x, y, z), (rail_x, y, z + 1.05), .025, M['frame'], root, sides=6)
                E.tube('EXT_B%d_BalconySide' % b, (x0 + .05, y, z + 1.05), (rail_x, y, z + 1.05), .02, M['frame'], root, sides=6)
            E.tube('EXT_B%d_BalconyRail' % b, (rail_x, c - 2.15, z + 1.05), (rail_x, c + 2.15, z + 1.05), .025, M['frame'], root, sides=6)
            C.col_box('EXT_B%d_BalconyRail_L%d_%d' % (b, level, m), (rail_x - .03, c - 2.2, z), (rail_x + .03, c + 2.2, z + 1.08), 'sheet_metal', parent=root)
            if not (level == 3 and m == 3):
                E.box('EXT_B%d_BalconyGlass' % b, (rail_x - .008, c - 2.1, z + .1), (rail_x + .008, c + 2.1, z + .95), M['glass'], root)
            out.append([level, c])
    return out


def parapet(root, b, M):
    dx, dy = SHIFTS[b]
    z0, z1 = 5 * LEVEL - SLAB, 5 * LEVEL + 1.05
    for name, lo, hi in (('E', (X1 + dx + OUT - SKIN, Y0 + dy - OUT + SKIN, z0), (X1 + dx + OUT, Y1 + dy + OUT - SKIN, z1)),
                         ('W', (X0 + dx - OUT, Y0 + dy - OUT + SKIN, z0), (X0 + dx - OUT + SKIN, Y1 + dy + OUT - SKIN, z1)),
                         ('S', (X0 + dx - OUT, Y0 + dy - OUT, z0), (X1 + dx + OUT, Y0 + dy - OUT + SKIN, z1)),
                         ('N', (X0 + dx - OUT, Y1 + dy + OUT - SKIN, z0), (X1 + dx + OUT, Y1 + dy + OUT, z1))):
        E.box('EXT_B%d_Parapet_%s' % (b, name), lo, hi, M['render'], root, col='concrete')['part'] = 'apartment_facade'
        E.box('EXT_B%d_Coping_%s' % (b, name), (lo[0] - .03, lo[1] - .03, z1), (hi[0] + .03, hi[1] + .03, z1 + .05),
              M['coping'], root)['part'] = 'apartment_facade'


def interior(root, b, M, rng, enterable=None):
    """Corridor, apartments, party and room walls (drywall, door gaps) and floor finishes on every storey.
    enterable(level) -> flat ids that get their room walls and floors (apartment_interiors.py); shut flats get none."""
    dx, dy = SHIFTS[b]
    rooms = []
    for level in range(5):
        z0 = level * LEVEL
        z1 = z0 + LEVEL - SLAB
        t = .12
        tag = 'EXT_B%d_L%d' % (b, level)
        # Corridor walls (x 357.0 west side the whole length, 359.4 east side north of the lobby).
        west_doors = [(c - .5, z0, c + .5, z0 + 2.1) for c in (754.6, 763.5, 772.5, 781.5, 790.5, 799.4)]
        east_doors = [(c - .5, z0, c + .5, z0 + 2.1) for c in (770.0, 783.5, 797.0)]
        wall(root, tag + '_CorridorW', 'x', 357.0 - t / 2 + dx, 357.0 + t / 2 + dx, Y0 + .3 + dy, Y1 - .3 + dy, z0, z1,
             [(a + dy, za, b_ + dy, zb) for a, za, b_, zb in west_doors], M['partition'], 'drywall')
        wall(root, tag + '_CorridorE', 'x', 359.4 - t / 2 + dx, 359.4 + t / 2 + dx, 763.0 + dy, Y1 - .3 + dy, z0, z1,
             [(a + dy, za, b_ + dy, zb) for a, za, b_, zb in east_doors], M['partition'], 'drywall')
        wall(root, tag + '_LobbyN', 'y', 763.0 - t / 2 + dy, 763.0 + t / 2 + dy, 359.4 + dx, X1 - .25 + dx, z0, z1,
             [], M['partition'], 'drywall')
        for y in (759.0, 768.0, 777.0, 786.0, 795.0):
            wall(root, tag + '_PartyW_%d' % int(y), 'y', y - t / 2 + dy, y + t / 2 + dy, X0 + .25 + dx, 357.0 - t / 2 + dx, z0, z1,
                 [], M['partition'], 'drywall')
        for y in (777.0, 790.0):
            wall(root, tag + '_PartyE_%d' % int(y), 'y', y - t / 2 + dy, y + t / 2 + dy, 359.4 + t / 2 + dx, X1 - .25 + dx, z0, z1,
                 [], M['partition'], 'drywall')
        # Room walls inside each apartment, with a door.
        open_ids = enterable(level) if enterable else None
        for i, (ya, yb) in enumerate(((750.3, 759.0), (759.0, 768.0), (768.0, 777.0), (777.0, 786.0), (786.0, 795.0), (795.0, 803.7))):
            if open_ids is not None and 'W%d' % i not in open_ids:
                continue
            c = (ya + yb) / 2
            wall(root, tag + '_RoomW_%d' % int(ya), 'x', 351.2 - t / 2 + dx, 351.2 + t / 2 + dx, ya + t / 2 + dy, yb - t / 2 + dy,
                 z0, z1, [(c - .45 + dy, z0, c + .45 + dy, z0 + 2.1)], M['partition'], 'drywall')
            rooms.append(dict(level=level, side='W', rect=[X0 + .3 + dx, ya + dy, 356.94 + dx, yb + dy]))
        for i, (ya, yb) in enumerate(((763.0, 777.0), (777.0, 790.0), (790.0, 803.7))):
            if open_ids is not None and 'E%d' % i not in open_ids:
                continue
            c = (ya + yb) / 2
            wall(root, tag + '_RoomE_%d' % int(ya), 'x', 365.4 - t / 2 + dx, 365.4 + t / 2 + dx, ya + t / 2 + dy, yb - t / 2 + dy,
                 z0, z1, [(c - .45 + dy, z0, c + .45 + dy, z0 + 2.1)], M['partition'], 'drywall')
            rooms.append(dict(level=level, side='E', rect=[359.46 + dx, ya + dy, X1 - .3 + dx, yb + dy]))
        # Floor finishes: laminate in the flats, stained concrete in the corridor and lobby (visual layers only).
        for r in [r for r in rooms if r['level'] == level]:
            a, c, b_, d = r['rect']
            ob = E.mesh(tag + '_Floor', [(a, c, z0 + .004), (b_, c, z0 + .004), (b_, d, z0 + .004), (a, d, z0 + .004)], [(0, 1, 2, 3)], M['laminate'], root)
            ob['part'] = 'apartment_interior'
        for a, c, b_, d in ((357.06 + dx, Y0 + .3 + dy, 359.34 + dx, Y1 - .3 + dy), (359.46 + dx, Y0 + .3 + dy, CORE[0] + dx, 763.0 + dy),
                            (CORE[2] + dx, Y0 + .3 + dy, X1 - .3 + dx, 763.0 + dy)):
            ob = E.mesh(tag + '_CorridorFloor', [(a, c, z0 + .004), (b_, c, z0 + .004), (b_, d, z0 + .004), (a, d, z0 + .004)], [(0, 1, 2, 3)], M['corridor'], root)
            ob['part'] = 'apartment_interior'
    return rooms


def partial_courses(root, b, M, rng):
    """Brick going up on the second upper floor: courses laid to an uneven height and left, with a tub of mortar."""
    dx, dy = SHIFTS[b]
    level = 2
    z0 = level * LEVEL
    out = []
    for face, (lo, hi, u0, u1, axis) in (('E', (X1 + dx + OUT - SKIN, X1 + dx + OUT, Y0 + dy + 6, Y1 + dy - 9, 'x')),
                                          ('N', (Y1 + dy + OUT - SKIN, Y1 + dy + OUT, X0 + dx + 3, X1 + dx - 2, 'y'))):
        u = u0
        k = 0
        while u < u1:
            seg = min(rng.uniform(2.5, 5.0), u1 - u)
            h = rng.choice((.6, .9, 1.05, 1.2, .45))
            p0 = (lo, u, z0) if axis == 'x' else (u, lo, z0)
            p1 = (hi, u + seg, z0 + h) if axis == 'x' else (u + seg, hi, z0 + h)
            E.box('EXT_B%d_Courses_%s%d' % (b, face, k), p0, p1, M['brick'], root, col='brick')['part'] = 'apartment_facade'
            # A ragged top: half a course stepped back on every second run.
            if k % 2 == 0 and seg > 1:
                p0b = (lo, u + .2, z0 + h) if axis == 'x' else (u + .2, lo, z0 + h)
                p1b = (hi, u + seg * .6, z0 + h + .075) if axis == 'x' else (u + seg * .6, hi, z0 + h + .075)
                E.box('EXT_B%d_CoursesStep_%s%d' % (b, face, k), p0b, p1b, M['brick'], root)['part'] = 'apartment_facade'
            out.append(dict(face=face, start=u, length=seg, height=h))
            u += seg
            k += 1
    # Brick plinth started on the ground floor (south and west faces, clear of the entrance on the east).
    for name, lo, hi in (('S', (X0 + dx - OUT, Y0 + dy - OUT, 0), (X1 + dx + OUT, Y0 + dy - OUT + SKIN, 1.15)),
                         ('W', (X0 + dx - OUT, Y0 + dy - OUT + SKIN, 0), (X0 + dx - OUT + SKIN, Y0 + dy + 30, .8))):
        E.box('EXT_B%d_Plinth_%s' % (b, name), lo, hi, M['brick'], root, col='brick')['part'] = 'apartment_facade'
    return out


def build(root):
    M = materials()
    rng = random.Random(19)
    report = dict(stages=STAGES, buildings=[])
    for b, stage in enumerate(STAGES):
        row = dict(building=b, stage=stage, shift=SHIFTS[b])
        if stage == 'finished':
            for level in range(5):
                facade_level(root, b, level, 'EWSN', M, lambda l: 'brick' if l == 0 else 'render', True, rng)
            parapet(root, b, M)
            row['balconies'] = balconies(root, b, M, rng)
            import apartment_interiors as AI
            row['rooms'] = interior(root, b, M, rng, AI.enterable_ids)
            row['facade'] = 'exposed brick ground floor, rendered upper floors, glazed windows (some broken), parapet'
        elif stage == 'partial':
            facade_level(root, b, 1, 'EWSN', M, lambda l: 'render', True, rng)
            row['courses'] = partial_courses(root, b, M, rng)
            row['facade'] = 'first upper floor finished outside; brick courses half laid above; plinth started'
        elif stage == 'skeleton':
            row['facade'] = 'bare frame'
        report['buildings'].append(row)
    return report


def scaffold_rows():
    """Scaffolding differs per building: none on the finished one, netted bays round the bricklaying, a short run."""
    rows = []
    dx, dy = SHIFTS[1]
    for k in range(10):
        y = Y0 + dy + 6.3 + k * 4.2
        rows.append(('scaffold_bay_netted' if k % 3 else 'scaffold_bay', X1 + dx + 1.12, y, 0, 90))
    for k in range(5):
        x = X0 + dx + 4.5 + k * 4.2
        rows.append(('scaffold_bay_netted', x, Y1 + dy + 1.12, 0, 180))
    dx, dy = SHIFTS[2]
    for k in range(4):
        rows.append(('scaffold_bay_low', X0 + dx - 1.12, Y0 + dy + 12 + k * 4.2, 0, 270))
    for k in range(3):
        rows.append(('scaffold_bay', X0 + dx - 1.12, Y0 + dy + 36 + k * 4.2, 0, 270))
    return rows


def guardrail_rows():
    """Edge protection on the open slab edges of the skeleton and the unfinished storeys of the part-done building."""
    rows = []
    for b, levels in ((1, (3, 4)), (2, (1, 2, 3, 4))):
        dx, dy = SHIFTS[b]
        for level in levels:
            z = level * LEVEL
            for k in range(11):
                y = Y0 + dy + 2.6 + k * 4.6
                if b == 1 and level < 3:
                    continue
                rows.append(('temporary_guardrail', X1 + dx - .12, y, z, 90))
                if b == 2:
                    rows.append(('temporary_guardrail', X0 + dx + .12, y, z, 90))
            for k in range(5):
                x = X0 + dx + 3.0 + k * 4.6
                rows.append(('temporary_guardrail', x, Y1 + dy - .12, z, 0))
                rows.append(('temporary_guardrail', x, Y0 + dy + .12, z, 0))
    return rows


def furniture_rows():
    """Superseded by apartment_interiors.py (enterable flats only); kept empty for callers."""
    return []


def _old_furniture_rows():
    rows = []
    rng = random.Random(23)
    for level in (0, 1, 2):
        z = level * LEVEL
        for ya in (759.0, 777.0, 795.0):
            y = ya + .55
            rows += [('sofa', 347.6, y, z, 180, False), ('kitchen_base', 355.8, ya + .42, z, 180, True),
                     ('kitchen_base', 354.9, ya + .42, z, 180, False), ('dining_table', 349.0, ya + 4.0, z, 90, False),
                     ('bed', 353.8, ya + 7.6, z, 0, False), ('box_medium_open', 349.8, ya + 2.4, z, rng.uniform(0, 90), False)]
        rows += [('wardrobe', 362.2, 777.45, z, 180, True), ('bookcase', 367.8, 790.25, z, 180, False),
                 ('box_stack', 361.0, 765.0, z, 15, False), ('backpack', 358.4, 780.0, z, 40, True)]
    return [(p, x, y, z, yaw % 360, loot) for p, x, y, z, yaw, loot in rows]
