"""The shared basement's structure, services, lighting and floor details (user feedback, 2026-10-11).

The user: "still has places that look unsupported, no pillars, and the shaders, textures and lighting still feel pretty
cheap". This module gives the whole garage one regular structural grid and dresses its ceiling and floor:

- Columns on one grid everywhere (bays of 6.2 to 9.2 m): the building rows keep their columns, the central gap, the
  cross zone between the rows and the east wing get theirs. Every grid row carries a downstand beam along x, so no
  stretch of ceiling is without visible support.
- Services between the beams, all along x: a galvanised duct, a cable tray with cables, a red sprinkler main with
  heads, and conduit along the walls.
- Batten lights in rows between the beams: dense and lit along the aisles, sparse and mostly dead in the bays and
  the strips by the walls (dark corners), a few tagged to flicker. Green exit signs as emissive accents.
- Painted bay numbers on every column above its hazard band, wheel stops in the marked bays, a painted kerb along
  the walls, channel drains across the lanes and gullies in the bays, water streaks down the walls.

Design frame metres (X east, Y north, Z up). Basement floor z -3.2, deck underside -0.25.
"""
import math
import random

import bpy

import common as C
import ext_common as E
import parking_basement as PARK

GRID_X = [345.225, 353.75, 362.25, 370.775, 380.0, 388.0, 397.225, 405.75, 414.25, 422.775, 430.5, 438.0, 444.5]
GRID_Y = [750.225, 759.0, 768.0, 777.0, 786.0, 795.0, 803.775, 810.0, 817.0, 825.0, 832.0, 838.225, 847.0, 856.0,
          865.0, 874.0, 883.0, 891.775]
BEAM_BOTTOM = -.70
BEAM_TOP = -.23
COLUMN = .225
# Driving aisles (lit densely): the central lane, the three cross lanes, the east wing aisle.
AISLES = [[380.0, 744.3, 388.0, 895.7], [339.3, 778.5, 450.7, 783.5], [339.3, 817.5, 450.7, 824.5],
          [339.3, 867.0, 450.7, 873.0], [430.5, 744.3, 438.0, 895.7]]
LANES = [([380.5, 744.3, 387.5, 895.7], 'y'), ([339.3, 778.5, 450.7, 783.5], 'x'), ([339.3, 817.5, 450.7, 824.5], 'x'),
         ([339.3, 867.0, 450.7, 873.0], 'x'), ([430.8, 744.3, 437.7, 895.7], 'y')]
BATTEN_RANGE_M = 11.0


def inside(x, y, r, m=0.0):
    return r[0] - m <= x <= r[2] + m and r[1] - m <= y <= r[3] + m


def overlaps(a, b):
    return a[0] < b[2] and a[2] > b[0] and a[1] < b[3] and a[3] > b[1]


def emissive(name, colour, strength, phys='plastic'):
    m = E.plain(name, phys, colour, .4)
    p = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    p.inputs['Emission Color'].default_value = (*colour, 1)
    p.inputs['Emission Strength'].default_value = strength
    return m


class Site:
    """Footprints, holes and ceilings the basement details must respect."""

    def __init__(self, report, building_bounds, cores):
        self.bounds = report['bounds']
        self.buildings = [list(r) for r in building_bounds]
        self.cores = [[c[0] - .4, c[1] - .4, c[2] + .4, c[3] + .4] for c in cores]
        self.open = self.buildings[3]                       # the open foundation has no ceiling
        self.ramp = [PARK.RAMP_EXCAVATION[0] - .4, PARK.RAMP_EXCAVATION[1] - 2, PARK.RAMP_EXCAVATION[2] + .4,
                     PARK.RAMP_EXCAVATION[3] + .6]

    def ceiling(self, x, y):
        return -.22 if any(inside(x, y, r) for r in self.buildings[:3]) else -.25

    def blocked(self, rect):
        return any(overlaps(rect, r) for r in self.cores + [self.open, self.ramp])

    def column_ok(self, x, y):
        if any(inside(x, y, r) for r in self.buildings):      # the building rows keep their own columns
            return False
        if x > 443 and y > 844:                                 # ramp and its approach stay open
            return False
        return not self.blocked([x - COLUMN, y - COLUMN, x + COLUMN, y + COLUMN])


def _split(x0, x1, y0, y1, site):
    """Pieces of an x-run [x0, x1] at y-band [y0, y1] that avoid the holes."""
    cuts = sorted([(r[0], r[2]) for r in site.cores + [site.open, site.ramp] if r[1] < y1 and r[3] > y0])
    out, x = [], x0
    for a, b in cuts:
        if b <= x or a >= x1:
            continue
        if a > x + .3:
            out.append((x, a))
        x = max(x, b)
    if x1 > x + .3:
        out.append((x, x1))
    return out


def columns_and_beams(root, site, M):
    added = []
    for x in GRID_X:
        for y in GRID_Y:
            if not site.column_ok(x, y):
                continue
            ob = E.box('EXT_ParkingGridColumn', (x - COLUMN, y - COLUMN, PARK.FLOOR_Z), (x + COLUMN, y + COLUMN, -.25),
                       M['column'], root, col='concrete', repeat=2.4)
            ob['part'] = 'parking_basement/columns'
            PARK.band(root, x, y)
            added.append([x, y])
    beams = 0
    x0, y0, x1, y1 = site.bounds
    for y in GRID_Y:
        for a, b in _split(x0 + .3, x1 - .3, y - .2, y + .2, site):
            ob = E.box('EXT_ParkingBeam', (a, y - .2, BEAM_BOTTOM), (b, y + .2, BEAM_TOP), M['column'], root,
                       col='concrete', repeat=2.4)
            ob['part'] = 'parking_basement/beams'
            beams += 1
    return added, beams


def services(root, site, M):
    """Along x between the beam rows: duct, cable tray, sprinkler main; conduit along the walls."""
    duct = C.material('ParkingDuct', 'sheet_metal', None, (.42, .44, .45), rough=.45, metal=.6)
    tray = C.material('ParkingCableTray', 'sheet_metal', None, (.5, .5, .48), rough=.5, metal=.6)
    cable = C.material('ParkingCable', 'plastic', None, (.03, .03, .035), rough=.6)
    red = C.material('ParkingSprinkler', 'sheet_metal', None, (.42, .04, .03), rough=.45)
    grey = C.material('ParkingConduit', 'sheet_metal', None, (.36, .36, .35), rough=.5, metal=.4)
    x0, y0, x1, y1 = site.bounds
    mids = [(a + b) / 2 for a, b in zip(GRID_Y, GRID_Y[1:])]
    n = dict(duct=0, tray=0, sprinkler=0, conduit=0)
    for i, ym in enumerate(mids):
        gap = GRID_Y[i + 1] - GRID_Y[i]
        if i % 3 == 1:
            for a, b in _split(x0 + .5, x1 - .5, ym - 1.6, ym - .9, site):
                ob = E.box('EXT_ParkingDuct', (a, ym - 1.55, -.62), (b, ym - .95, -.27), duct, root)
                ob['part'] = 'parking_basement/services'
                for k in range(int((b - a) / 1.5)):
                    fx = a + .75 + k * 1.5
                    E.box('EXT_ParkingDuctFlange', (fx - .02, ym - 1.58, -.645), (fx + .02, ym - .92, -.245), duct, root)
                    if k % 2 == 0:
                        E.tube('EXT_ParkingHanger', (fx, ym - 1.62, -.65), (fx, ym - 1.62, -.24), .008, grey, root, sides=6)
                        E.tube('EXT_ParkingHanger', (fx, ym - .88, -.65), (fx, ym - .88, -.24), .008, grey, root, sides=6)
                n['duct'] += 1
        if gap > 6.5:
            for a, b in _split(x0 + .5, x1 - .5, ym + .6, ym + 1.0, site):
                yt = ym + .8
                E.box('EXT_ParkingTrayBase', (a, yt - .15, -.47), (b, yt + .15, -.46), tray, root)
                for s in (-1, 1):
                    E.box('EXT_ParkingTraySide', (a, yt + s * .15 - .005, -.47), (b, yt + s * .15 + .005, -.41), tray, root)
                for c in range(3):
                    E.tube('EXT_ParkingTrayCable', (a, yt - .08 + c * .08, -.44), (b, yt - .08 + c * .08, -.44),
                           .016 + .006 * c, cable, root, sides=6)
                for k in range(int((b - a) / 2.4)):
                    fx = a + 1.2 + k * 2.4
                    E.tube('EXT_ParkingHanger', (fx, yt, -.47), (fx, yt, -.24), .008, grey, root, sides=6)
                n['tray'] += 1
        for a, b in _split(x0 + .5, x1 - .5, ym - .3, ym - .1, site):
            ys = ym - .2
            E.tube('EXT_ParkingSprinkler', (a, ys, -.40), (b, ys, -.40), .03, red, root, sides=8)
            for k in range(int((b - a) / 3.0)):
                hx = a + 1.5 + k * 3.0
                E.tube('EXT_ParkingSprinklerDrop', (hx, ys, -.40), (hx, ys, -.48), .012, red, root, sides=6)
                E.box('EXT_ParkingSprinklerHead', (hx - .03, ys - .03, -.50), (hx + .03, ys + .03, -.485), grey, root)
            n['sprinkler'] += 1
    # Conduit along the four walls, with a junction box every 9 m.
    z = -.65
    for (ax, ay), (bx, by) in (((x0 + .34, y0 + .34), (x1 - .34, y0 + .34)), ((x1 - .34, y0 + .34), (x1 - .34, y1 - .34)),
                               ((x1 - .34, y1 - .34), (x0 + .34, y1 - .34)), ((x0 + .34, y1 - .34), (x0 + .34, y0 + .34))):
        length = math.hypot(bx - ax, by - ay)
        steps = int(length / 9)
        for k in range(steps):
            t0, t1 = k / steps, (k + 1) / steps
            pa = (ax + (bx - ax) * t0, ay + (by - ay) * t0)
            pb = (ax + (bx - ax) * t1, ay + (by - ay) * t1)
            if site.blocked([min(pa[0], pb[0]) - .2, min(pa[1], pb[1]) - .2, max(pa[0], pb[0]) + .2, max(pa[1], pb[1]) + .2]):
                continue
            E.tube('EXT_ParkingConduit', (pa[0], pa[1], z), (pb[0], pb[1], z), .014, grey, root, sides=6)
            E.box('EXT_ParkingJunctionBox', (pa[0] - .09, pa[1] - .09, z - .1), (pa[0] + .09, pa[1] + .09, z + .08), grey, root)
            n['conduit'] += 1
    return n


def lighting(root, site, M, seed=91):
    """Battens between the beams. Aisles: every 4.25 m, a real light on every other one, nearly all working. Bays:
    one per bay, a third working. Strips by the walls: mostly dead. A few working lights flicker (extras)."""
    rng = random.Random(seed)
    housing = C.material('ParkingBattenHousing', 'sheet_metal', None, (.55, .55, .53), rough=.5, metal=.3)
    lens = emissive('ParkingBattenLens', (.9, .95, 1.0), 9.0)
    dead = E.plain('ParkingBattenDead', 'plastic', (.32, .33, .33), .5)
    x0, y0, x1, y1 = site.bounds
    rows_y = [(y0 + GRID_Y[0]) / 2] + [(a + b) / 2 for a, b in zip(GRID_Y, GRID_Y[1:])] + [(GRID_Y[-1] + y1) / 2]
    xs_bay = [(a + b) / 2 for a, b in zip([x0] + GRID_X, GRID_X + [x1])]
    out = []
    for ym in rows_y:
        aisle_row = any(r[1] <= ym <= r[3] for r in AISLES[1:4])
        xs = [x0 + 2.0 + k * 4.25 for k in range(int((x1 - x0 - 4) / 4.25) + 1)] if aisle_row else xs_bay
        for x in xs:
            if aisle_row:
                kind = 'aisle'
            elif any(inside(x, ym, r) for r in (AISLES[0], AISLES[4])):
                kind = 'aisle'
            elif x < 345 or ym < 750 or ym > 892 or x > 444:
                kind = 'strip'
            else:
                kind = 'bay'
            rect = [x - .8, ym - .2, x + .8, ym + .2]
            if site.blocked(rect):
                continue
            top = site.ceiling(x, ym)
            working = rng.random() < {'aisle': .88, 'bay': .35, 'strip': .15}[kind]
            E.box('EXT_ParkingBatten', (x - .75, ym - .07, top - .07), (x + .75, ym + .07, top), housing, root)
            E.box('EXT_ParkingBattenLens', (x - .7, ym - .045, top - .078), (x + .7, ym + .045, top - .07),
                  lens if working else dead, root)
            row = dict(position=[round(x, 2), round(ym, 2), round(top - .12, 3)], kind=kind, working=working,
                       housing_top_z_m=top, light=False)
            # Aisle battens alternate: every other working one carries a real light, all of them glow.
            if working and (kind != 'aisle' or len([r for r in out if r['light'] and abs(r['position'][1] - ym) < .1
                                                    and abs(r['position'][0] - x) < 4.3]) == 0):
                data = bpy.data.lights.new('ParkingBatten', 'POINT')
                data.energy = 85 if kind == 'aisle' else 55
                data.color = (.92, .96, 1.0)
                data.shadow_soft_size = .4
                data.use_custom_distance = True
                data.cutoff_distance = BATTEN_RANGE_M
                ob = bpy.data.objects.new('EXT_ParkingBattenLight', data)
                bpy.context.scene.collection.objects.link(ob)
                ob.location = (x, ym, top - .16)
                ob.parent = root
                ob['part'] = 'parking_basement/lights'
                if rng.random() < .08:
                    ob['flicker'] = True
                    row['flicker'] = True
                row['light'] = True
            out.append(row)
    return out


def exit_signs(root, site, cores):
    """Green emissive exit signs under the beams by each stair core and at the ramp foot (arrow pictogram only)."""
    green = emissive('ParkingExitSign', (.05, .75, .25), 6.0)
    case = C.material('ParkingSignCase', 'plastic', None, (.85, .86, .84), rough=.5)
    arrow = E.tm('ParkingExitArrow', 'plastic', 'ext_digits', alpha_clip=True)
    spots = [((c[0] + c[2]) / 2, c[1] - 1.2) for c in cores[:3]] + [((c[0] + c[2]) / 2, c[3] + 1.2) for c in cores[:3]]
    spots += [(441.0, 875.5), (384.0, 748.0), (384.0, 893.0), (342.0, 821.0)]
    n = 0
    for x, y in spots:
        if site.blocked([x - .3, y - .1, x + .3, y + .1]):
            continue
        z = BEAM_BOTTOM - .05
        E.box('EXT_ParkingExitSignCase', (x - .2, y - .035, z - .2), (x + .2, y + .035, z), case, root)
        E.box('EXT_ParkingExitSignFace', (x - .18, y - .04, z - .18), (x + .18, y + .04, z - .02), green, root)
        for s in (-1, 1):
            E.tube('EXT_ParkingExitSignRod', (x + s * .15, y, z), (x + s * .15, y, -.25), .006, case, root, sides=6)
            # Arrow cell 10 of the digits atlas on both faces.
            u0, v0 = (10 % 4) / 4, 1 - (10 // 4 + 1) / 4
            fy = y + s * .045
            verts = [(x - .07, fy, z - .17), (x + .07, fy, z - .17), (x + .07, fy, z - .03), (x - .07, fy, z - .03)]
            faces = [(0, 1, 2, 3)] if s < 0 else [(3, 2, 1, 0)]
            ob = E.mesh('EXT_ParkingExitArrow', verts, faces, arrow, root, uv=None)
            layer = ob.data.uv_layers.new(name='UVMap')
            uvs = [(u0, v0), (u0 + .25, v0), (u0 + .25, v0 + .25), (u0, v0 + .25)]
            for f in ob.data.polygons:
                for li in f.loop_indices:
                    layer.data[li].uv = uvs[ob.data.loops[li].vertex_index]
        n += 1
    return n


def bay_numbers(root, columns):
    """Two stencilled digits on the two aisle-facing faces of every column, above its hazard band."""
    mat = E.tm('BayDigits', 'concrete', 'ext_digits', alpha_clip=True)
    verts, faces, uvs = [], [], []
    for i, (x, y) in enumerate(sorted(columns, key=lambda c: (round(c[1], 1), c[0]))):
        label = '%02d' % (i % 100)
        for s in (-1, 1):
            fy = y + s * (COLUMN + .007)
            for k, ch in enumerate(label):
                d = int(ch)
                u0, v0 = (d % 4) / 4, 1 - (d // 4 + 1) / 4
                cx = x + (k - .5) * .15 * (-s)
                q = [(cx - .07, fy, -1.85), (cx + .07, fy, -1.85), (cx + .07, fy, -1.57), (cx - .07, fy, -1.57)]
                if s > 0:
                    q = [q[1], q[0], q[3], q[2]]
                n = len(verts)
                verts += q
                faces.append((n, n + 1, n + 2, n + 3) if s < 0 else (n, n + 1, n + 2, n + 3))
                uvs += [(u0, v0), (u0 + .25, v0), (u0 + .25, v0 + .25), (u0, v0 + .25)]
    ob = E.mesh('EXT_ParkingBayDigits', verts, faces, mat, root, uv=None)
    layer = ob.data.uv_layers.new(name='UVMap')
    for f in ob.data.polygons:
        for li in f.loop_indices:
            layer.data[li].uv = uvs[ob.data.loops[li].vertex_index]
    ob['part'] = 'parking_basement/columns'
    return len(columns)


def floor_details(root, site, bays, M):
    """Wheel stops in the bays, a painted kerb along the walls, channel drains across the lanes, gullies in bays."""
    stop = E.tm('ParkingWheelStop', 'concrete', 'ext_concrete_stained', (1.05, 1.0, .9))
    yellow = M['paint_yellow']
    grate = E.tm('ParkingGrate', 'metal_heavy', 'ext_grate')
    z = PARK.FLOOR_Z
    n = dict(wheel_stops=0, kerb_runs=0, channel_drains=0, gullies=0)
    for b in bays:
        x0b, y0b, x1b, y1b = b['bounds']
        E.box('EXT_ParkingWheelStop', (x0b + .4, y1b - .62, z), (x1b - .4, y1b - .47, z + .1), stop, root, col='concrete')
        E.box('EXT_ParkingWheelStopPaint', (x0b + .4, y1b - .625, z + .1), (x1b - .4, y1b - .465, z + .104), yellow, root)
        n['wheel_stops'] += 1
    x0, y0, x1, y1 = site.bounds
    for lo, hi in (((x0 + .3, y0 + .3, z), (x1 - .3, y0 + .6, z + .15)), ((x0 + .3, y1 - .6, z), (x1 - .3, y1 - .3, z + .15)),
                   ((x0 + .3, y0 + .6, z), (x0 + .6, y1 - .6, z + .15))):
        E.box('EXT_ParkingWallKerb', lo, hi, stop, root, col='concrete')
        E.box('EXT_ParkingWallKerbPaint', (lo[0], lo[1], hi[2]), (hi[0], hi[1], hi[2] + .004), yellow, root)
        n['kerb_runs'] += 1
    for a, b in ((y0 + .6, PARK.RAMP_EXCAVATION[1] - 2.5), (PARK.RAMP_EXCAVATION[3] + 1.0, y1 - .6)):
        E.box('EXT_ParkingWallKerb', (x1 - .6, a, z), (x1 - .3, b, z + .15), stop, root, col='concrete')
        E.box('EXT_ParkingWallKerbPaint', (x1 - .6, a, z + .15), (x1 - .3, b, z + .154), yellow, root)
        n['kerb_runs'] += 1
    for lane, axis in LANES:
        lx0, ly0, lx1, ly1 = lane
        if axis == 'y':
            for y in (762.5, 799.5, 842.5, 878.5):
                if not site.blocked([lx0, y - .1, lx1, y + .1]):
                    E.box('EXT_ParkingChannelDrain', (lx0 + .1, y - .08, z), (lx1 - .1, y + .08, z + .004), grate, root, repeat=.6)
                    n['channel_drains'] += 1
        else:
            for x in (350.0, 392.0, 426.0):
                if not site.blocked([x - .1, ly0, x + .1, ly1]):
                    E.box('EXT_ParkingChannelDrain', (x - .08, ly0 + .1, z), (x + .08, ly1 - .1, z + .004), grate, root, repeat=.6)
                    n['channel_drains'] += 1
    rng = random.Random(7)
    for x in GRID_X:
        for y in GRID_Y[::2]:
            gx, gy = x + .9, y + 1.1
            if rng.random() < .5 or site.blocked([gx - .3, gy - .3, gx + .3, gy + .3]):
                continue
            if any(inside(gx, gy, r[0], .4) for r in LANES):
                continue
            E.box('EXT_ParkingGully', (gx - .2, gy - .2, z), (gx + .2, gy + .2, z + .005), grate, root, repeat=.6)
            n['gullies'] += 1
    return n


def wall_streaks(root, site, seed=17):
    """Water streaks running down the perimeter walls and some columns from the ceiling joint."""
    mat = E.tm('WallStreaks', 'concrete', 'ext_wall_streaks', alpha_clip=True)
    rng = random.Random(seed)
    x0, y0, x1, y1 = site.bounds
    verts, faces, uvs = [], [], []

    def quad(p0, p1, top, normal_sign):
        n = len(verts)
        (ax, ay), (bx, by) = p0, p1
        q = [(ax, ay, top - 2.0), (bx, by, top - 2.0), (bx, by, top), (ax, ay, top)]
        verts.extend(q)
        faces.append((n, n + 1, n + 2, n + 3) if normal_sign > 0 else (n + 3, n + 2, n + 1, n))
        off = rng.random()
        uvs.extend([(off, 0), (off + 1, 0), (off + 1, 1), (off, 1)])

    for (ax, ay), (bx, by), sign in (((x0 + .305, y0 + .3), (x0 + .305, y1 - .3), 1), ((x1 - .305, y0 + .3), (x1 - .305, y1 - .3), -1),
                                     ((x0 + .3, y0 + .305), (x1 - .3, y0 + .305), -1), ((x0 + .3, y1 - .305), (x1 - .3, y1 - .305), 1)):
        length = math.hypot(bx - ax, by - ay)
        t = rng.uniform(1, 5)
        while t < length - 2:
            if rng.random() < .55:
                p0 = (ax + (bx - ax) * t / length, ay + (by - ay) * t / length)
                p1 = (ax + (bx - ax) * (t + 2) / length, ay + (by - ay) * (t + 2) / length)
                if not site.blocked([min(p0[0], p1[0]) - .2, min(p0[1], p1[1]) - .2, max(p0[0], p1[0]) + .2, max(p0[1], p1[1]) + .2]):
                    quad(p0, p1, -.26, sign)
            t += rng.uniform(4, 9)
    ob = E.mesh('EXT_ParkingWallStreaks', verts, faces, mat, root, uv=None)
    layer = ob.data.uv_layers.new(name='UVMap')
    for f in ob.data.polygons:
        for li in f.loop_indices:
            layer.data[li].uv = uvs[ob.data.loops[li].vertex_index]
    ob['part'] = 'parking_basement/walls'
    return len(faces)


def build(root, report, building_bounds, cores):
    M = PARK.BM
    site = Site(report, building_bounds, cores)
    added, beams = columns_and_beams(root, site, M)
    report['columns'] = report.get('columns', []) + added
    svc = services(root, site, M)
    lights = lighting(root, site, M)
    signs = exit_signs(root, site, cores)
    numbers = bay_numbers(root, report['columns'])
    floor = floor_details(root, site, report['parking_bays'], M)
    streaks = wall_streaks(root, site)
    lit = [r for r in lights if r['light']]
    report['temporary_work_lights'] = lights
    report['work_light_count'] = len(lit)
    report['minimum_under_fixture_clearance_m'] = round(min(r['housing_top_z_m'] - .078 for r in lights) - PARK.FLOOR_Z, 3)
    report['structure'] = dict(grid_x=GRID_X, grid_y=GRID_Y, added_columns=len(added), beams=beams,
                               beam_underside_z_m=BEAM_BOTTOM, clear_under_beams_m=round(BEAM_BOTTOM - PARK.FLOOR_Z, 2),
                               max_bay_m=round(max(max(b - a for a, b in zip(GRID_X, GRID_X[1:])),
                                                   max(b - a for a, b in zip(GRID_Y, GRID_Y[1:]))), 2))
    report['services'] = svc
    report['battens'] = dict(fixtures=len(lights), working=sum(r['working'] for r in lights), real_lights=len(lit),
                             flicker=sum(1 for r in lights if r.get('flicker')), range_m=BATTEN_RANGE_M)
    report['exit_signs'] = signs
    report['bay_numbers'] = numbers
    report['floor_details'] = floor
    report['wall_streak_panels'] = streaks
    return report
