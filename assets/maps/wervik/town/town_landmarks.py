"""WERVIK TOWN's landmarks (Blender, used by build_town.py; LANDMARKS.md, REFERENCE_BOARD.jpg, DIRECTION_LOG 26):

  - Sint-Medarduskerk (callout Church Square): a simplified Gothic hall church in pale stone on the measured
    proportions: the west tower (9.5 m square, shaft to 42 m, corner pinnacles, an octagonal stage, the spire to
    80 m), the nave with its clerestory and flying buttresses, the aisles, the transept, the choir and the polygonal
    apse with its ambulatory; steep slate roofs. The nave is walk-in (west portal through the tower, the transept
    doors), with arcade piers and pews; the tower's one stair (a square newel stair, ten flights) climbs to the
    belfry at 30 m: the only high nest, louvred openings with two firing slots per side, a solid ceiling over it
    and nothing walkable above it.
  - The town hall (Town Hall Square): the long white classicist front on the square, two tall storeys of sash
    windows, the central door with a small balcony, an original medallion, the corner wing one storey taller
    turning into Leiestraat, wings round the courtyard, hipped slate roofs, flagpoles with neutral banners.
  - The quay turret (Leiestraat 24) and the bell turret of the chapel on Market Square.

Every function takes T, the build_town module (buckets, materials, collision helpers), so this module has no
Blender state of its own.
"""
import math

from mathutils import Matrix, Vector

# ------------------------------------------------------------------------------------------------ helpers


def frame(origin, u, z):
    """A frame on the plan: x along u, y to its left, z up, at origin (x, y) and height z."""
    return Matrix(((u[0], -u[1], 0, origin[0]), (u[1], u[0], 0, origin[1]), (0, 0, 1, z), (0, 0, 0, 1)))


def cbox(T, name, M, lo, hi, phys, kind='solid', walkable=True):
    if hi[0] - lo[0] < .01 or hi[1] - lo[1] < .01 or hi[2] - lo[2] < .01:
        return None
    return T.col_box_frame(name, M, lo, hi, phys, kind, walkable)


def piece_to(T, P, M, part, cell):
    """A kit Piece's polygons, through frame M, into the buckets (its material keys as they are)."""
    for mk, polys in P.polys.items():
        bk = T.bucket(part, cell, mk)
        for pts, uv in polys:
            bk.poly([tuple(M @ p) for p in pts], uv)


def wall_with_holes(T, name, M, L, thick, z0, z1, holes, mk='church_stone', back='church_stone', glass=(),
                    part='LM', cell=('church',), collide=True, col_holes=None, phys='concrete'):
    """A thick wall in frame M (x 0..L along it, its outer face on y = 0 facing -y, y 0..thick into the building),
    with rectangular openings (x0, x1, z0, z1); `glass` openings get a pane in the middle of the wall. Collision:
    solid boxes round the openings in `col_holes` (default: all of them)."""
    P = T.K.Piece(name, 'landmark')
    P.wall(mk, 0, L, z0, z1, [h[:4] for h in holes], y0=0.0, y1=thick, back=back, reveal=mk, ends=False, top=True)
    for h in glass:
        x0, x1, h0, h1 = h[:4]
        P.poly('glass', [(x0, thick / 2, h0), (x1, thick / 2, h0), (x1, thick / 2, h1), (x0, thick / 2, h1)],
               outward=((x0 + x1) / 2, -1, (h0 + h1) / 2))
        if mk == 'church_stone':
            # Gothic lights: a pointed head over the opening (dark glass in a stone frame), a mullion and a transom
            w = x1 - x0
            xm = (x0 + x1) / 2
            ap = h1 + .62 * w
            P.poly('win_dark', [(x0, -.012, h1), (x1, -.012, h1), (xm + w * .25, -.012, h1 + .45 * w), (xm, -.012, ap),
                                (xm - w * .25, -.012, h1 + .45 * w)], outward=(xm, -1, h1))
            P.poly(mk, [(x0 - .18, -.02, h1), (x0, -.02, h1), (xm, -.02, ap), (xm, -.02, ap + .2)],
                   outward=(xm, -1, h1))
            P.poly(mk, [(x1, -.02, h1), (x1 + .18, -.02, h1), (xm, -.02, ap + .2), (xm, -.02, ap)],
                   outward=(xm, -1, h1))
            if w > 1.4:
                P.box(mk, (xm - .07, thick / 2 - .12, h0), (xm + .07, thick / 2 + .12, h1))
                zt = h0 + (h1 - h0) * .62
                P.box(mk, (x0, thick / 2 - .1, zt - .06), (x1, thick / 2 + .1, zt + .06))
    piece_to(T, P, M, part, cell)
    if not collide:
        return
    holes_c = sorted(col_holes if col_holes is not None else holes, key=lambda h: h[0])
    x = 0.0
    for h in holes_c:
        x0, x1, h0, h1 = h[:4]
        if x0 > x:
            cbox(T, name + '_c', M, (x, 0, z0), (x0, thick, z1), phys)
        if h0 > z0:
            cbox(T, name + '_b', M, (x0, 0, z0), (x1, thick, h0), phys)
        if h1 < z1:
            cbox(T, name + '_t', M, (x0, 0, h1), (x1, thick, z1), phys)
        x = max(x, x1)
    if x < L:
        cbox(T, name + '_c', M, (x, 0, z0), (L, thick, z1), phys)


def gable_roof(T, M, x0, x1, half, E, rise, mk, part='LM', cell=('church',), over=.4, collide=True, name='roof'):
    """A gable roof in frame M: ridge along x (x0..x1) at y = 0, eaves at y = +-half (height E), rise up; the gable
    triangles are walls (stone). Collision: two sloped slabs (cladding, not walkable)."""
    bk = T.bucket(part, cell, mk)
    for s in (-1, 1):
        a = M @ Vector((x0 - over, s * (half + over), E - over * rise / half))
        b = M @ Vector((x1 + over, s * (half + over), E - over * rise / half))
        c = M @ Vector((x1 + over, 0, E + rise))
        d = M @ Vector((x0 - over, 0, E + rise))
        q = [tuple(a), tuple(b), tuple(c), tuple(d)]
        bk.poly(q if s < 0 else q[::-1])
        if collide:
            v = [tuple(p) for p in (a, b, c, d)] + [tuple(p - Vector((0, 0, .35))) for p in (a, b, c, d)]
            T.col_obj(f'{name}_slope', v, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3),
                                           (3, 7, 4, 0)], 'cladding', walkable=False)
    st = T.bucket(part, cell, 'church_stone')
    for x in (x0, x1):
        tri = [M @ Vector((x, -half, E)), M @ Vector((x, half, E)), M @ Vector((x, 0, E + rise))]
        st.poly([tuple(p) for p in (tri if x == x1 else tri[::-1])])


def lean_to(T, M, x0, x1, y_out, y_in, z_out, z_in, mk, part='LM', cell=('church',), collide=True):
    """A lean-to roof in frame M from the outer wall (y_out, z_out) up to the inner wall (y_in, z_in), x0..x1."""
    a, b = M @ Vector((x0, y_out, z_out)), M @ Vector((x1, y_out, z_out))
    c, d = M @ Vector((x1, y_in, z_in)), M @ Vector((x0, y_in, z_in))
    q = [tuple(a), tuple(b), tuple(c), tuple(d)]
    up = (Vector(b) - Vector(a)).cross(Vector(d) - Vector(a))
    T.bucket(part, cell, mk).poly(q if up.z > 0 else q[::-1])
    if collide:
        v = [tuple(p) for p in (a, b, c, d)] + [tuple(Vector(p) - Vector((0, 0, .35))) for p in (a, b, c, d)]
        T.col_obj('lean_to', v, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)],
                  'cladding', walkable=False)


# ------------------------------------------------------------------------------------------------ the church
# The church frame: x along the long axis (bearing 72 degrees, west tower -> east apse), y to the north side,
# origin at the tower's centre (the DSM's peak, LANDMARKS.md), z from the church floor.
AXIS = math.radians(72.0)
U = (math.sin(AXIS), math.cos(AXIS))
TOWER_C = (-176.0, -98.0)
TW = 4.75          # tower half side (9.5 m)
TT = 1.4           # tower wall
CORE = 1.6         # the newel stair's core, half side
SHAFT = 42.0
BELFRY = 30.0      # the belfry floor
BELFRY_TOP = 34.6  # its ceiling
SPIRE = 80.0
RISE, RUN = .3, .32
NAVE = (TW, 38.0)  # x range
TRANS = (38.0, 49.0)
CHOIR = (49.0, 58.0)
APSE_C = 58.0
NAVE_W, AISLE_W, TRANS_W, CHOIR_AISLE = 6.0, 15.0, 21.0, 13.0
AISLE_H, NAVE_H = 10.0, 19.0
AMB_R, APSE_R = 13.0, 6.0


def church(T, base):
    """Build the church; returns facts for the report and the tests."""
    M = frame(TOWER_C, U, base)
    cell = ('church',)
    tower(T, M, base)
    # ---------------- walls of the body (exterior faces stone, interior faces stone)
    win_a = []           # aisle windows
    xs = [NAVE[0] + 2.5 + k * 5.5 for k in range(6)]
    for x in xs:
        win_a.append((x - 1.2, x + 1.2, 3.0, 8.4))
    # aisle outer walls (south y = -15 facing -y; north y = +15 facing +y)
    L = NAVE[1] - NAVE[0]
    for side in (-1, 1):
        if side < 0:
            Mw = M @ Matrix.Translation(Vector((NAVE[0], -AISLE_W, 0)))
            holes = [(x - NAVE[0] - 1.2, x - NAVE[0] + 1.2, 3.0, 8.4) for x in xs]
        else:
            Mw = M @ Matrix.Translation(Vector((NAVE[1], AISLE_W, 0))) @ Matrix.Rotation(math.pi, 4, 'Z')
            holes = [(NAVE[1] - x - 1.2, NAVE[1] - x + 1.2, 3.0, 8.4) for x in xs]
        wall_with_holes(T, f'aisle{side}', Mw, L, .9, -.6, AISLE_H, holes, glass=holes, col_holes=[])
    # clerestory walls (y = +-6, from the aisle roofs to the nave eaves), facing out
    for side in (-1, 1):
        if side < 0:
            Mw = M @ Matrix.Translation(Vector((NAVE[0], -NAVE_W - .7, 0)))
            holes = [(x - NAVE[0] - 1.1, x - NAVE[0] + 1.1, 11.6, 17.0) for x in xs]
        else:
            Mw = M @ Matrix.Translation(Vector((NAVE[1], NAVE_W + .7, 0))) @ Matrix.Rotation(math.pi, 4, 'Z')
            holes = [(NAVE[1] - x - 1.1, NAVE[1] - x + 1.1, 11.6, 17.0) for x in xs]
        wall_with_holes(T, f'clere{side}', Mw, L, .7, AISLE_H - .4, NAVE_H, holes, glass=holes, col_holes=[])
        # the arcade below: piers between nave and aisle (cylinders), the wall above them rests on arches
        for x in xs[:-1]:
            xp = x + 2.75
            c = M @ Vector((xp, side * (NAVE_W + .35), 0))
            T.tube(T.bucket('LM', cell, 'church_stone'), c, c + Vector((0, 0, AISLE_H - .4)), .55, .55, 10)
            T.col_obj('pier', [tuple(c + Vector((dx, dy, dz))) for dz in (0, AISLE_H - .4)
                               for dx, dy in ((-.5, -.5), (.5, -.5), (.5, .5), (-.5, .5))],
                      [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], 'concrete')
    # transept: end walls (y = +-21) with big windows and the portals; side walls (x = 38, 49) beyond the aisles
    TL = TRANS[1] - TRANS[0]
    for side in (-1, 1):
        door = (TL / 2 - 1.6, TL / 2 + 1.6, 0.0, 4.8)
        window = (TL / 2 - 2.6, TL / 2 + 2.6, 7.0, 16.5)
        if side < 0:
            Mw = M @ Matrix.Translation(Vector((TRANS[0], -TRANS_W, 0)))
        else:
            Mw = M @ Matrix.Translation(Vector((TRANS[1], TRANS_W, 0))) @ Matrix.Rotation(math.pi, 4, 'Z')
        wall_with_holes(T, f'transept_end{side}', Mw, TL, 1.0, -.6, NAVE_H, [door, window], glass=[window],
                        col_holes=[door])
        for xw, dirx in ((TRANS[0], -1), (TRANS[1], 1)):
            # the transept's side walls between the aisle (or choir aisle) and the transept end
            y0, y1 = (AISLE_W if dirx < 0 else CHOIR_AISLE), TRANS_W
            if side < 0:
                a = (xw, -y1)
                b = (xw, -y0)
            else:
                a = (xw, y0)
                b = (xw, y1)
            if dirx > 0:
                a, b = b, a
            # frame on the plan line a -> b, outer face facing the outside (-x for the west side)
            pa, pb = M @ Vector((*a, 0)), M @ Vector((*b, 0))
            uu = ((pb - pa).normalized().x, (pb - pa).normalized().y)
            Mw2 = frame((pa.x, pa.y), uu, base)
            Ls = (pb - pa).length
            win = [(Ls / 2 - 1.0, Ls / 2 + 1.0, 4.0, 13.0)]
            wall_with_holes(T, 'transept_side', Mw2, Ls, .9, -.6, NAVE_H, win, glass=win, col_holes=[])
    # the choir: clerestory walls over the choir aisles, the choir aisles' outer walls
    CL = CHOIR[1] - CHOIR[0]
    for side in (-1, 1):
        for (yy, z0, z1, th, nm) in ((CHOIR_AISLE, -.6, AISLE_H, .9, 'choir_aisle'),
                                     (NAVE_W + .7, AISLE_H - .4, NAVE_H, .7, 'choir_clere')):
            if side < 0:
                Mw = M @ Matrix.Translation(Vector((CHOIR[0], -yy, 0)))
            else:
                Mw = M @ Matrix.Translation(Vector((CHOIR[1], yy, 0))) @ Matrix.Rotation(math.pi, 4, 'Z')
            hole = [(CL / 2 - 1.1, CL / 2 + 1.1, (3.0 if z0 < 0 else 11.6), (8.4 if z0 < 0 else 17.0))]
            wall_with_holes(T, nm, Mw, CL, th, z0, z1, hole, glass=hole, col_holes=[])
    # the apse (half dodecagon, radius 6, nave height) and the ambulatory round it (radius 13, aisle height)
    for R, z0, z1, th, nm in ((AMB_R, -.6, AISLE_H, .9, 'ambulatory'), (APSE_R + .7, AISLE_H - .4, NAVE_H, .7, 'apse')):
        n = 6
        pts = [(APSE_C + R * math.cos(math.radians(-90 + 180 * k / n)), R * math.sin(math.radians(-90 + 180 * k / n)))
               for k in range(n + 1)]
        for k in range(n):
            pa, pb = M @ Vector((*pts[k], 0)), M @ Vector((*pts[k + 1], 0))
            uu = ((pb - pa).normalized().x, (pb - pa).normalized().y)
            Ls = (pb - pa).length
            Mw = frame((pa.x, pa.y), uu, base)
            hole = [(Ls / 2 - .9, Ls / 2 + .9, 3.0 if z0 < 0 else 11.6, 8.4 if z0 < 0 else 17.0)]
            wall_with_holes(T, nm, Mw, Ls, th, z0, z1, hole, glass=hole, col_holes=[])
    # the nave's west wall above the tower and the east ends of the aisles meeting the transept are inside
    # ---------------- roofs
    slate, moss = 'roof_slate', 'wv_roof_slate_moss'
    gable_roof(T, M, NAVE[0], NAVE[1], NAVE_W + .7, NAVE_H, 7.0, slate, name='nave_roof')
    gable_roof(T, M, CHOIR[0], CHOIR[1], NAVE_W + .7, NAVE_H, 7.0, slate, name='choir_roof')
    Mt = M @ Matrix.Translation(Vector(((TRANS[0] + TRANS[1]) / 2, 0, 0))) @ Matrix.Rotation(math.pi / 2, 4, 'Z')
    gable_roof(T, Mt, -TRANS_W, TRANS_W, TL / 2, NAVE_H, 7.0, slate, name='transept_roof')
    for side in (-1, 1):
        lean_to(T, M, NAVE[0], NAVE[1], side * (AISLE_W + .5), side * (NAVE_W + .7), AISLE_H, AISLE_H + 4.2,
                moss if side > 0 else slate)
        lean_to(T, M, CHOIR[0], CHOIR[1], side * (CHOIR_AISLE + .5), side * (NAVE_W + .7), AISLE_H, AISLE_H + 4.2,
                slate)
    # apse and ambulatory: segments sloping to the centre
    n = 6
    for k in range(n):
        a0, a1 = math.radians(-90 + 180 * k / n), math.radians(-90 + 180 * (k + 1) / n)
        oa = Vector((APSE_C + (AMB_R + .5) * math.cos(a0), (AMB_R + .5) * math.sin(a0), AISLE_H))
        ob = Vector((APSE_C + (AMB_R + .5) * math.cos(a1), (AMB_R + .5) * math.sin(a1), AISLE_H))
        ia = Vector((APSE_C + (APSE_R + .7) * math.cos(a0), (APSE_R + .7) * math.sin(a0), AISLE_H + 4.2))
        ib = Vector((APSE_C + (APSE_R + .7) * math.cos(a1), (APSE_R + .7) * math.sin(a1), AISLE_H + 4.2))
        q = [tuple(M @ p) for p in (oa, ob, ib, ia)]
        T.bucket('LM', cell, slate).poly(q[::-1])
        ra = Vector((APSE_C + (APSE_R + 1.1) * math.cos(a0), (APSE_R + 1.1) * math.sin(a0), NAVE_H - .3))
        rb = Vector((APSE_C + (APSE_R + 1.1) * math.cos(a1), (APSE_R + 1.1) * math.sin(a1), NAVE_H - .3))
        apex = Vector((APSE_C, 0, NAVE_H + 7.0))
        T.bucket('LM', cell, slate).poly([tuple(M @ p) for p in (ra, rb, apex)][::-1])
        T.col_obj('apse_roof', [tuple(M @ p) for p in (oa, ob, ib, ia)] +
                  [tuple(M @ (p - Vector((0, 0, .35)))) for p in (oa, ob, ib, ia)],
                  [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], 'cladding',
                  walkable=False)
    # ---------------- flying buttresses and wall buttresses along the nave
    st = T.bucket('LM', cell, 'church_stone')
    for x in xs[:-1] + [NAVE[1] - .8]:
        xb = x + 2.75 if x < NAVE[1] - 1 else x
        for side in (-1, 1):
            Mb = M @ Matrix.Translation(Vector((xb, side * AISLE_W, 0)))
            T.box_world(st, Mb, (-.6, -1.4 if side < 0 else 0, -.6), (.6, 0 if side < 0 else 1.4, AISLE_H + 2.5))
            c = M @ Vector((xb, side * (AISLE_W + .7), AISLE_H + 2.5))
            T.tube(st, c, c + Vector((0, 0, 3.0)), .5, .03, 6)
            # the flyer: from the buttress top to the clerestory, a sloped beam
            p0 = Vector((xb, side * (AISLE_W - .2), AISLE_H + 2.0))
            p1 = Vector((xb, side * (NAVE_W + .8), NAVE_H - 2.0))
            for d0, d1 in ((-.3, .3),):
                quad_beam(T, st, M, p0, p1, .35, .45)
            cbox(T, 'buttress', Mb, (-.6, -1.4 if side < 0 else 0, -.6), (.6, 0 if side < 0 else 1.4, AISLE_H + 2.5),
                 'concrete')
    # ---------------- inside: floor, ceilings (the vaults' plaster), pews, the altar step
    fl = T.bucket('LM', cell, 'bluestone')
    floor_rects = [(NAVE[0], NAVE[1], -AISLE_W, AISLE_W), (TRANS[0], TRANS[1], -TRANS_W, TRANS_W),
                   (CHOIR[0], CHOIR[1], -CHOIR_AISLE, CHOIR_AISLE), (CHOIR[1], APSE_C + AMB_R, -AMB_R, AMB_R)]
    for x0, x1, y0, y1 in floor_rects:
        q = [M @ Vector(p) for p in ((x0, y0, .02), (x1, y0, .02), (x1, y1, .02), (x0, y1, .02))]
        fl.poly([tuple(p) for p in q], [(p.x, p.y) for p in q])
    pl = T.bucket('LM', cell, 'reveal')
    ceil = [(NAVE[0], NAVE[1], -NAVE_W, NAVE_W, NAVE_H - 1.0), (NAVE[0], NAVE[1], -AISLE_W, -NAVE_W, AISLE_H - .6),
            (NAVE[0], NAVE[1], NAVE_W, AISLE_W, AISLE_H - .6), (TRANS[0], TRANS[1], -TRANS_W, TRANS_W, NAVE_H - 1.0),
            (CHOIR[0], CHOIR[1], -NAVE_W, NAVE_W, NAVE_H - 1.0), (CHOIR[0], CHOIR[1], -CHOIR_AISLE, -NAVE_W, AISLE_H - .6),
            (CHOIR[0], CHOIR[1], NAVE_W, CHOIR_AISLE, AISLE_H - .6), (CHOIR[1], APSE_C + AMB_R, -AMB_R, AMB_R, AISLE_H - .6)]
    for x0, x1, y0, y1, z in ceil:
        q = [M @ Vector(p) for p in ((x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z))]
        pl.poly([tuple(p) for p in q][::-1], [(0, 0), (1, 0), (1, 1), (0, 1)])
        cbox(T, 'church_ceiling', M, (x0, y0, z), (x1, y1, z + .4), 'concrete')
        cbox(T, 'church_above', M, (x0, y0, z + .4), (x1, y1, T.CEIL - base), 'concrete', kind='player_clip')
    # the walls between nave and aisles above the arcade, seen from inside (the clerestory's inner faces cover
    # the upper part): the arch zone 7.5..10 m as a solid band on the arcade line
    for side in (-1, 1):
        y0, y1 = sorted((side * (NAVE_W + .1), side * (NAVE_W + .7)))
        T.box_world(st, M, (NAVE[0], y0, 7.6), (NAVE[1], y1, AISLE_H - .4), faces=('+y', '-y', '-z'))
        cbox(T, 'arcade_band', M, (NAVE[0], y0, 7.6), (NAVE[1], y1, AISLE_H), 'concrete')
    # the outer walls' collision (solid; the windows are high), with the transept portals open
    for side in (-1, 1):
        cbox(T, 'aisle_wall', M, (NAVE[0], min(side * AISLE_W, side * (AISLE_W + .9)), -1),
             (NAVE[1], max(side * AISLE_W, side * (AISLE_W + .9)), AISLE_H), 'concrete')
        cbox(T, 'choir_wall', M, (CHOIR[0], min(side * CHOIR_AISLE, side * (CHOIR_AISLE + .9)), -1),
             (CHOIR[1], max(side * CHOIR_AISLE, side * (CHOIR_AISLE + .9)), AISLE_H), 'concrete')
        for xw in (TRANS[0], TRANS[1]):
            y0, y1 = (AISLE_W, TRANS_W) if xw == TRANS[0] else (CHOIR_AISLE, TRANS_W)
            cbox(T, 'transept_side', M, (xw - (.9 if xw == TRANS[0] else 0), min(side * y0, side * y1), -1),
                 (xw + (0 if xw == TRANS[0] else .9), max(side * y0, side * y1), NAVE_H), 'concrete')
    for k in range(6):
        a0, a1 = math.radians(-90 + 30 * k), math.radians(-90 + 30 * (k + 1))
        pts = [(APSE_C + r * math.cos(a), r * math.sin(a)) for r, a in ((AMB_R, a0), (AMB_R, a1), (AMB_R + .9, a1),
                                                                        (AMB_R + .9, a0))]
        T.col_obj('ambulatory_wall', [tuple(M @ Vector((x, y, z))) for z in (-1, AISLE_H) for x, y in pts],
                  [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], 'concrete')
    # pews: rows of benches in the nave (cover), an altar block in the choir
    pews = []
    for k in range(9):
        x = NAVE[0] + 5.0 + k * 3.4
        for y in (-3.2, 3.2):
            pews.append((x, y))
    for x, y in pews:
        p = M @ Vector((x, y, 0))
        Mp = T.frame_matrix((p.x, p.y), (-U[1], U[0]) if True else U, base)
        e = T.put('bench', Mp, None, 'LM', cell)
        T.kit_collision(e, Mp, 'pew')
    T.box_world(st, M, (APSE_C - 2.5, -1.8, 0), (APSE_C - .5, 1.8, 1.05))
    cbox(T, 'altar', M, (APSE_C - 2.5, -1.8, 0), (APSE_C - .5, 1.8, 1.05), 'concrete')
    return dict(frame=dict(origin=list(TOWER_C), u=list(U), base=base), belfry_floor=round(base + BELFRY, 3),
                belfry_ceiling=round(base + BELFRY_TOP, 3), tower_half=TW, core_half=CORE, shaft=SHAFT, spire=SPIRE,
                stair=STAIR, west_portal=list(M @ Vector((-TW - 1.0, 0, 0)))[:2],
                nave_point=list(M @ Vector(((NAVE[0] + NAVE[1]) / 2, -3.0 + 0.0, 0)))[:2])


def quad_beam(T, bk, M, p0, p1, w, h):
    """A rectangular beam from p0 to p1 (frame M), w wide (across, horizontal), h tall."""
    d = (p1 - p0).normalized()
    side = d.cross(Vector((0, 0, 1))).normalized() * (w / 2)
    up = side.cross(d).normalized() * (h / 2)
    corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    r0 = [M @ (p0 + side * a + up * b) for a, b in corners]
    r1 = [M @ (p1 + side * a + up * b) for a, b in corners]
    for k in range(4):
        k1 = (k + 1) % 4
        bk.poly([tuple(r0[k]), tuple(r0[k1]), tuple(r1[k1]), tuple(r1[k])])


STAIR = {}


def tower(T, M, base):
    """The west tower: hollow walls (1.4 m) with the west portal, the arch to the nave and the belfry openings;
    the square newel stair (ten flights of ten 0.3 m steps round a solid core) to the belfry floor at 30 m; the
    louvres with their firing slots; the ceiling over the belfry; the solid shaft above it; buttresses, pinnacles,
    the octagonal stage and the spire."""
    cell = ('church',)
    st = T.bucket('LM', cell, 'church_stone')
    L = 2 * TW
    portal = (L / 2 - 1.7, L / 2 + 1.7, 0.0, 5.6)
    arch = (L / 2 - 1.7, L / 2 + 1.7, 0.0, 6.0)
    bel = [(1.6, 3.2, BELFRY + .6, BELFRY_TOP - .4), (L - 3.2, L - 1.6, BELFRY + .6, BELFRY_TOP - .4)]
    lancet = (L / 2 - .7, L / 2 + .7, 14.0, 20.0)
    sides = {  # outer face frames: (origin corner, x direction) in the church frame
        'south': ((-TW, -TW), (1, 0)), 'east': ((TW, -TW), (0, 1)), 'north': ((TW, TW), (-1, 0)),
        'west': ((-TW, TW), (0, -1))}
    for name, ((ox, oy), (dx, dy)) in sides.items():
        Mw = M @ Matrix(((dx, -dy, 0, ox), (dy, dx, 0, oy), (0, 0, 1, 0), (0, 0, 0, 1)))
        holes = list(bel) + [lancet]
        if name == 'west':
            holes.append(portal)
        if name == 'east':
            holes.append(arch)
        col_holes = [h for h in holes if h is portal or h is arch]
        wall_with_holes(T, f'tower_{name}', Mw, L, TT, -.6, SHAFT, holes, glass=[lancet], col_holes=col_holes,
                        collide=False)
        # collision: the wall up to the belfry, then round the openings: louvres fill them but for a firing slot
        # (0.45 m wide: bullets pass, players do not)
        wall_cols(T, f'tower_{name}', Mw, L, TT, col_holes, bel)
        for x0, x1, z0, z1 in bel:
            louvre(T, Mw, x0, x1, z0, z1)
        if name == 'west':
            T.bucket('LM', cell, 'win_dark').poly([tuple(Mw @ Vector(p)) for p in
                                                   ((portal[0] - .3, -.05, 5.6), (portal[1] + .3, -.05, 5.6),
                                                    (L / 2, -.05, 7.4))])
    # buttresses on the corners, stepped
    for sx in (-1, 1):
        for sy in (-1, 1):
            for h, d in ((16.0, 1.3), (28.0, .9), (38.0, .5)):
                x0, x1 = sorted((sx * (TW - .2), sx * (TW + d)))
                y0, y1 = sorted((sy * (TW - 1.8), sy * (TW - .2)))
                T.box_world(st, M, (x0, y0, -.6), (x1, y1, h))
                x0, x1 = sorted((sx * (TW - 1.8), sx * (TW - .2)))
                y0, y1 = sorted((sy * (TW - .2), sy * (TW + d)))
                T.box_world(st, M, (x0, y0, -.6), (x1, y1, h))
    # the core, the steps and landings
    core = (-CORE, -CORE, 0), (CORE, CORE, BELFRY)
    T.box_world(st, M, *core, faces=('+x', '-x', '+y', '-y'))
    cbox(T, 'stair_core', M, *core, 'concrete')
    inner = TW - TT
    flights = [((1, 0), 'south'), ((0, 1), 'east'), ((-1, 0), 'north'), ((0, -1), 'west')]
    z = 0.0
    corner = (-inner, -inner)          # the landing the climb starts on (south-west)
    steps_v = T.bucket('LM', cell, 'wv_wood_paint_oxblood_faded')
    landing_v = T.bucket('LM', cell, 'church_stone')
    path = []
    nflights = int(round(BELFRY / (10 * RISE)))
    for f in range(nflights):
        (dx, dy), _ = flights[f % 4]
        # the flight runs along the wall from the landing's corner region, between the core and the wall
        if (dx, dy) == (1, 0):
            y0, y1 = -inner, -CORE
            xs = [-CORE + k * RUN for k in range(10)]
            rects = [(x, y0, x + RUN, y1) for x in xs]
            land = (CORE, -inner, inner, -CORE)
        elif (dx, dy) == (0, 1):
            x0, x1 = CORE, inner
            ys = [-CORE + k * RUN for k in range(10)]
            rects = [(x0, y, x1, y + RUN) for y in ys]
            land = (CORE, CORE, inner, inner)
        elif (dx, dy) == (-1, 0):
            y0, y1 = CORE, inner
            xs = [CORE - (k + 1) * RUN for k in range(10)]
            rects = [(x, y0, x + RUN, y1) for x in xs]
            land = (-inner, CORE, -CORE, inner)
        else:
            x0, x1 = -inner, -CORE
            ys = [CORE - (k + 1) * RUN for k in range(10)]
            rects = [(x0, y, x1, y + RUN) for y in ys]
            land = (-inner, -inner, -CORE, -CORE)
        for k, (ax, ay, bx, by) in enumerate(rects):
            top = z + RISE * (k + 1)
            bottom = 0.0 if f == 0 else top - .25
            T.box_world(steps_v, M, (ax, ay, bottom), (bx, by, top), faces=('+z', '-z', '+x', '-x', '+y', '-y'))
            cbox(T, 'step', M, (ax, ay, bottom), (bx, by, top), 'wood_thick')
        z += 10 * RISE
        lx0, ly0, lx1, ly1 = land
        if f < nflights - 1:
            T.box_world(landing_v, M, (lx0, ly0, z - .3), (lx1, ly1, z), faces=('+z', '-z', '+x', '-x', '+y', '-y'))
            cbox(T, 'landing', M, (lx0, ly0, z - .3), (lx1, ly1, z), 'concrete')
        path.append(dict(dir=[dx, dy], top=round(z, 3)))
    # the first landing (the climb's start) is the floor; the belfry floor has the last flight's well
    last_dir = flights[(nflights - 1) % 4][0]
    floor = [(-inner, -inner, CORE, inner)] if last_dir == (0, 1) else [(-inner, -inner, inner, inner)]
    if last_dir == (0, 1):
        # the well: the last flight and the landing it starts from stay open (head room on the way up)
        floor += [(CORE, CORE, inner, inner)]
    fl = T.bucket('LM', cell, 'wv_wood_boarding')
    for x0, y0, x1, y1 in floor:
        T.box_world(fl, M, (x0, y0, BELFRY - .3), (x1, y1, BELFRY), faces=('+z', '-z'))
        cbox(T, 'belfry_floor', M, (x0, y0, BELFRY - .3), (x1, y1, BELFRY), 'wood_thick')
    # the belfry: a bell high in the chamber (2.6 m of head room under it), the ceiling, the solid shaft above
    bell = T.bucket('LM', cell, 'brass')
    c = M @ Vector((0, 0, BELFRY + 2.6))
    T.tube(bell, c, c + Vector((0, 0, 1.3)), .85, .4, 14)
    T.box_world(st, M, (-inner, -inner, BELFRY_TOP), (inner, inner, BELFRY_TOP + .5), faces=('-z',))
    cbox(T, 'belfry_ceiling', M, (-inner, -inner, BELFRY_TOP), (inner, inner, SHAFT), 'concrete')
    cbox(T, 'tower_top', M, (-TW, -TW, SHAFT), (TW, TW, SHAFT + 2.0), 'concrete', walkable=False)
    # the tower's ground floor ceiling over the stair well is open; the clip keeps players off the tower top
    cbox(T, 'tower_clip', M, (-TW - 1.6, -TW - 1.6, SHAFT + 2.0), (TW + 1.6, TW + 1.6, T.CEIL - base + 1.0),
         'concrete', kind='player_clip')
    # pinnacles, the octagonal stage, the spire (not walkable)
    for sx in (-1, 1):
        for sy in (-1, 1):
            cc = M @ Vector((sx * (TW - .7), sy * (TW - .7), SHAFT))
            T.box_world(st, Matrix.Translation(cc), (-.55, -.55, 0), (.55, .55, 3.0))
            T.tube(st, cc + Vector((0, 0, 3.0)), cc + Vector((0, 0, 9.0)), .5, .02, 8)
    r = TW * .8
    ring = [M @ Vector((r * math.cos(math.pi / 8 + k * math.pi / 4), r * math.sin(math.pi / 8 + k * math.pi / 4), 0))
            for k in range(8)]
    z0, z1 = base + SHAFT, base + SHAFT + 7.0
    for k in range(8):
        a, b = ring[k], ring[(k + 1) % 8]
        st.poly([(a.x, a.y, z0), (b.x, b.y, z0), (b.x, b.y, z1), (a.x, a.y, z1)])
        m = (a + b) / 2
        T.bucket('LM', cell, 'win_dark').poly([(a.x * .7 + m.x * .3, a.y * .7 + m.y * .3, z0 + 2.0),
                                               (b.x * .7 + m.x * .3, b.y * .7 + m.y * .3, z0 + 2.0),
                                               (b.x * .7 + m.x * .3, b.y * .7 + m.y * .3, z0 + 5.0),
                                               (m.x, m.y, z0 + 5.8),
                                               (a.x * .7 + m.x * .3, a.y * .7 + m.y * .3, z0 + 5.0)])
    apex = M @ Vector((0, 0, SPIRE))
    for k in range(8):
        a, b = ring[k], ring[(k + 1) % 8]
        st.poly([(a.x, a.y, z1), (b.x, b.y, z1), tuple(apex)])
    T.tube(T.bucket('LM', cell, 'iron'), apex, apex + Vector((0, 0, 3.5)), .08, .03, 6)
    T.col_obj('spire', [(p.x, p.y, z1) for p in ring] + [tuple(apex)],
              [tuple(range(8))[::-1]] + [(k, (k + 1) % 8, 8) for k in range(8)], 'concrete', walkable=False)
    STAIR.update(start=list(M @ Vector((-inner + .9, -inner + .9, 0)))[:2], flights=path, inner=inner,
                 frame=dict(origin=list(TOWER_C), u=list(U)))


def wall_cols(T, name, Mw, L, th, door_holes, bel):
    """Collision of a tower wall: solid from the ground to the shaft top, except the doors and the firing slots."""
    xs = sorted(door_holes, key=lambda h: h[0])
    x = 0.0
    for x0, x1, z0, z1 in xs:
        cbox(T, name, Mw, (x, 0, -1), (x0, th, BELFRY + .6), 'concrete')
        cbox(T, name, Mw, (x0, 0, z1), (x1, th, BELFRY + .6), 'concrete')
        x = x1
    cbox(T, name, Mw, (x, 0, -1), (L, th, BELFRY + .6), 'concrete')
    # the belfry level: columns between the openings, louvres round each slot
    x = 0.0
    for x0, x1, z0, z1 in sorted(bel):
        cbox(T, name, Mw, (x, 0, BELFRY + .6), (x0, th, SHAFT), 'concrete')
        xm = (x0 + x1) / 2
        s0, s1 = xm - .225, xm + .225
        sz0, sz1 = BELFRY + 1.15, BELFRY + 2.45
        # the louvres sit in the opening's outer 0.3 m (the reveal behind them is open), so the slot looks out
        # over a wide angle
        cbox(T, name + '_louvre', Mw, (x0, 0, z0), (s0, .3, z1), 'wood_thick')
        cbox(T, name + '_louvre', Mw, (s1, 0, z0), (x1, .3, z1), 'wood_thick')
        cbox(T, name + '_louvre', Mw, (s0, 0, z0), (s1, .3, sz0), 'wood_thick')
        cbox(T, name + '_louvre', Mw, (s0, 0, sz1), (s1, .3, z1), 'wood_thick')
        cbox(T, name + '_sill', Mw, (x0, .3, z0 - .6), (x1, th, z0), 'concrete')
        cbox(T, name, Mw, (x0, 0, z1), (x1, th, SHAFT), 'concrete')
        x = x1
    cbox(T, name, Mw, (x, 0, BELFRY + .6), (L, th, SHAFT), 'concrete')


def louvre(T, Mw, x0, x1, z0, z1):
    """Wooden louvre slats across a belfry opening, broken by the firing slot."""
    bk = T.bucket('LM', ('church',), 'wv_wood_boarding')
    xm = (x0 + x1) / 2
    s0, s1 = xm - .225, xm + .225
    sz0, sz1 = BELFRY + 1.15, BELFRY + 2.45
    n = int((z1 - z0) / .32)
    for k in range(n):
        zb = z0 + .1 + k * (z1 - z0 - .2) / n
        zt = zb + .18
        for a, b in ((x0, x1),):
            if sz0 - .05 < zb < sz1 + .05 or sz0 - .05 < zt < sz1 + .05:
                segs = ((a, s0), (s1, b))
            else:
                segs = ((a, b),)
            for sa, sb in segs:
                q = [Mw @ Vector(p) for p in ((sa, .06, zb), (sb, .06, zb), (sb, .24, zt), (sa, .24, zt))]
                bk.poly([tuple(p) for p in q][::-1])
                bk.poly([tuple(p) for p in q])


# ------------------------------------------------------------------------------------------------ the town hall
# The classicist town hall on Sint-Maartensplein (LANDMARKS.md 1, board #1): on its real L/U footprint, wings of
# rendered, whitewashed walls round the courtyard; the long front on the square (nine bays over two tall storeys, the
# central doorway with its balcony and the medallion over it), the corner wing over Leiestraat one storey taller
# (three bays on the square, four on Leiestraat, its own small balcony), plinth, string courses, window surrounds
# with keystones and a strong stepped cornice; hipped slate roofs. Closed to players this round (the clip fills it).
TH_GF, TH_UF = 4.4, 4.2            # the main block's tall storeys
CW_GF, CW_UF = 3.8, 3.3            # the corner wing's three storeys
TH_DEPTH, WING_DEPTH, CW_LEN = 11.5, 10.0, 9.2


def merged_edges(B, max_turn=10.0):
    """The footprint's street edges with nearly collinear neighbours merged (a front the data splits at a slight
    kink is one front); each keeps the original edges it covers in 'members'."""
    E = B['edges']
    n = len(E)
    def ang(e):
        return math.atan2(e['b'][1] - e['a'][1], e['b'][0] - e['a'][0])
    # start after a break so a merged run never wraps across the list's start
    start = next((i for i in range(n) if not (E[i - 1]['kind'] == E[i]['kind'] == 'street' and
                  abs(math.degrees((ang(E[i]) - ang(E[i - 1]) + math.pi) % (2 * math.pi) - math.pi)) < max_turn)), 0)
    out = []
    for k in range(n):
        e = E[(start + k) % n]
        if (out and out[-1]['kind'] == 'street' == e['kind'] and
                abs(math.degrees((ang(e) - out[-1]['ang'] + math.pi) % (2 * math.pi) - math.pi)) < max_turn):
            m = out[-1]
            m['b'] = e['b']
            m['members'].append(e)
            m['len'] = math.dist(m['a'], m['b'])
            m['ang'] = math.atan2(m['b'][1] - m['a'][1], m['b'][0] - m['a'][0])
        else:
            out.append(dict(a=e['a'], b=e['b'], kind=e['kind'], len=e['len'], ang=ang(e), members=[e]))
    return out


def _edge_facing(B, dx, dy, min_len=12.0):
    best = None
    for e in merged_edges(B):
        if e['kind'] != 'street' or e['len'] < min_len:
            continue
        a, b = e['a'], e['b']
        L = math.dist(a, b)
        out = ((b[1] - a[1]) / L, -(b[0] - a[0]) / L)
        score = out[0] * dx + out[1] * dy
        if best is None or score > best[0]:
            best = (score, e)
    return best[1] if best and best[0] > .5 else None


def hip_roof(T, M, x0, x1, y0, y1, E, R, mk, cell, part='L0', over=.35, name='hip', collide=True):
    """A hipped roof over the rectangle x0..x1 x y0..y1 (frame M), eaves at E (overhanging `over`), rise R."""
    W, D = x1 - x0, y1 - y0
    if W >= D:
        h = D / 2
        ridge = [(x0 + h, (y0 + y1) / 2), (x1 - h, (y0 + y1) / 2)]
    else:
        h = W / 2
        ridge = [((x0 + x1) / 2, y0 + h), ((x0 + x1) / 2, y1 - h)]
    slope = R / h
    ze = E - over * slope
    c = [(x0 - over, y0 - over), (x1 + over, y0 - over), (x1 + over, y1 + over), (x0 - over, y1 + over)]
    C = [M @ Vector((x, y, ze)) for x, y in c]
    Rg = [M @ Vector((x, y, E + R)) for x, y in ridge]
    bk = T.bucket(part, cell, mk)
    if W >= D:
        faces = [(C[0], C[1], Rg[1], Rg[0]), (C[1], C[2], Rg[1]), (C[2], C[3], Rg[0], Rg[1]), (C[3], C[0], Rg[0])]
    else:
        faces = [(C[0], C[1], Rg[0]), (C[1], C[2], Rg[1], Rg[0]), (C[2], C[3], Rg[1]), (C[3], C[0], Rg[0], Rg[1])]
    for f in faces:
        bk.poly([tuple(p) for p in f])
    for lod in ('L1', 'L2'):
        lk = T.bucket(lod, cell, 'lod')
        for f in faces:
            lk.poly([tuple(p) for p in f], None, T.family_colour('wv_roof_slate'))
    # the ridge and hip tiles (zinc rolls)
    zk = T.bucket(part, cell, 'zinc')
    T.tube(zk, Rg[0], Rg[1], .09, .09, 6)
    if collide:
        v = [tuple(p) for p in C] + [tuple(p) for p in Rg]
        if W >= D:
            f = [(0, 1, 5, 4), (1, 2, 5), (2, 3, 4, 5), (3, 0, 4), (3, 2, 1, 0)]
        else:
            f = [(0, 1, 4), (1, 2, 5, 4), (2, 3, 5), (3, 0, 4, 5), (3, 2, 1, 0)]
        T.col_obj(name, v, f, 'cladding', walkable=False)


def classic_facade(T, M, L, floors, bays, cell, special=None, top_cornice=.95, render='th_render', name='facade',
                   lod_col=None):
    """A classicist rendered facade in frame M (x 0..L, outer face y = 0 facing -y, the building at +y): `floors` the
    storey heights from the ground, `bays` window centres; `special` {bay index: 'door' | 'balcony'}. Holes with
    tall sash windows (the light inserts scaled), surrounds with keystones, sills, a plinth, string courses at each
    floor and a stepped cornice. Returns the wall top (above the floor)."""
    special = special or {}
    zs = [0.0]
    for h in floors:
        zs.append(zs[-1] + h)
    top = zs[-1]
    holes, opens = [], []
    for f, (z0, z1) in enumerate(zip(zs, zs[1:])):
        for i, xc in enumerate(bays):
            kind = special.get(i) if f < 2 else None
            if f == 0 and kind == 'door':
                w, h0, h1 = 2.0, 0.15, min(3.9, z1 - z0 - .4)
                holes.append((xc - w / 2, xc + w / 2, z0 + h0, z0 + h1, 'door'))
            elif f == 1 and kind in ('door', 'balcony'):
                w = 1.3
                holes.append((xc - w / 2, xc + w / 2, z0 + .1, z0 + (z1 - z0) * .78, 'french'))
            else:
                w = 1.2
                sill = .85 if f == 0 else .55
                head = (z1 - z0) * (.8 if f == 0 else .78)
                holes.append((xc - w / 2, xc + w / 2, z0 + sill, z0 + head, 'win'))
    P = T.K.Piece(name, 'landmark')
    P.wall(render, 0, L, -.6, top, [h[:4] for h in holes], y0=0.0, y1=.45, back='interior', reveal=render,
           ends=False, top=True)
    piece_to(T, P, M, 'L0', cell)
    bk = T.bucket('L0', cell, 'bluestone')
    trim = T.bucket('L0', cell, render)
    # plinth (stone), string courses, the cornice
    T.box_world(T.bucket('L0', cell, 'plinth'), M, (0, -.06, -.6), (L, 0, .7), faces=('-y', '+z'))
    for z in zs[1:-1]:
        T.box_world(trim, M, (0, -.12, z - .12), (L, 0, z + .12), faces=('-y', '+z', '-z'))
    for z0, z1, d in ((top - .02, top + .22, .18), (top + .22, top + .55, .42), (top + .55, top + top_cornice, .7)):
        T.box_world(trim, M, (-d, -d, z0), (L + d, 0, z1), faces=('-y', '+z', '-z', '+x', '-x'))
    # quoins at both ends
    for x0, x1 in ((0, .55), (L - .55, L)):
        for z in [k * .55 for k in range(int(top / .55))]:
            T.box_world(trim, M, (x0 - .02, -.05, z + .02), (x1 + .02, 0, z + .5), faces=('-y', '+x', '-x', '+z'))
    for x0, x1, z0, z1, kind in holes:
        w, h = x1 - x0, z1 - z0
        # surround: a flat architrave, a keystone, a sill
        for a, b, c, d in ((x0 - .16, x0, z0, z1), (x1, x1 + .16, z0, z1), (x0 - .16, x1 + .16, z1, z1 + .16)):
            T.box_world(trim, M, (a, -.07, c), (b, 0, d), faces=('-y', '+x', '-x', '+z', '-z'))
        xm = (x0 + x1) / 2
        T.box_world(trim, M, (xm - .16, -.11, z1 - .05), (xm + .16, 0, z1 + .3), faces=('-y', '+x', '-x', '+z'))
        if kind != 'door':
            T.box_world(bk, M, (x0 - .22, -.16, z0 - .1), (x1 + .22, 0, z0), faces=('-y', '+z', '+x', '-x'))
        Ms = M @ Matrix.Translation(Vector((xm, 0, z0)))
        if kind == 'door':
            Md = Ms @ Matrix.Diagonal(Vector((w / 1.05, 1, h / 2.775, 1)))
            T.put('door_light_green', Md, None, 'L0', cell, factory=lambda: T.light_door('green'))
        else:
            Mw = Ms @ Matrix.Diagonal(Vector((w / 1.05, 1, h / 2.025, 1)))
            T.put('win_light_glass', Mw, None, 'L0', cell, factory=lambda: T.light_window('glass'))
        dark = [Ms @ Vector(p) for p in ((-w / 2, .5, 0), (w / 2, .5, 0), (w / 2, .5, h), (-w / 2, .5, h))]
        T.bucket('L0', cell, 'interior').poly([tuple(p) for p in dark])
        if kind == 'french':
            balcony(T, M, xm, z0, w + 1.6, cell)
    # LOD1 / LOD2: the face, windows and the cornice band
    col = lod_col or T.family_colour('wv_render_smooth')
    for lod in ('L1', 'L2'):
        lk = T.bucket(lod, cell, 'lod')
        q = [M @ Vector(p) for p in ((0, 0, -.6), (L, 0, -.6), (L, 0, top + top_cornice), (0, 0, top + top_cornice))]
        lk.poly([tuple(p) for p in q], None, col)
    lk = T.bucket('L1', cell, 'lod')
    for x0, x1, z0, z1, kind in holes:
        q = [M @ Vector(p) for p in ((x0, -.03, z0), (x1, -.03, z0), (x1, -.03, z1), (x0, -.03, z1))]
        lk.poly([tuple(p) for p in q], None, T.WIN_COL)
    return top


def balcony(T, M, xm, z, w, cell):
    """A blue-stone balcony slab on consoles with an iron railing, at floor height z, centred on xm."""
    st = T.bucket('L0', cell, 'bluestone')
    iron = T.bucket('L0', cell, 'iron')
    T.box_world(st, M, (xm - w / 2, -1.0, z - .22), (xm + w / 2, 0, z))
    for x in (xm - w / 2 + .3, xm + w / 2 - .3):
        T.box_world(st, M, (x - .12, -.9, z - .65), (x + .12, 0, z - .22))
    n = int(w / .14)
    for k in range(n + 1):
        x = xm - w / 2 + .05 + k * (w - .1) / n
        T.box_world(iron, M, (x - .015, -.97, z), (x + .015, -.94, z + .95))
    for x0, x1, y0, y1 in ((xm - w / 2, xm + w / 2, -1.0, -.9), (xm - w / 2, xm - w / 2 + .1, -1.0, 0),
                           (xm + w / 2 - .1, xm + w / 2, -1.0, 0)):
        T.box_world(iron, M, (x0, y0, z + .92), (x1, y1, z + 1.0))
    T.col_box_frame('balcony', M, (xm - w / 2, -1.0, z - .22), (xm + w / 2, 0, z + 1.0), 'metal_heavy')


def town_hall(T, B):
    """The town hall, on its real footprint (see above). Returns facts for the report."""
    base = B['base']
    cell = T.cell_of(*B['centroid'])
    F = _edge_facing(B, .7071, .7071, 20)     # the front on the square (north-east)
    S = _edge_facing(B, .7071, -.7071, 12)    # Leiestraat (south-east)
    N = _edge_facing(B, -.7071, .7071, 12)    # the north-west wing
    Wd = _edge_facing(B, -.7071, -.7071, 12)  # the south-west wing
    fa, fb = tuple(F['a']), tuple(F['b'])
    LF = math.dist(fa, fb)
    uF = ((fb[0] - fa[0]) / LF, (fb[1] - fa[1]) / LF)
    MF = frame(fa, uF, base)
    main_top = TH_GF + TH_UF
    cw_top = CW_GF + 2 * CW_UF
    # ---- the main block on the square: nine bays, the door and balcony in the middle
    Lm = LF - CW_LEN
    nb = 9
    bays = [Lm * (i + .5) / nb for i in range(nb)]
    MFm = MF @ Matrix.Translation(Vector((0, 0, 0)))
    classic_facade(T, MFm, Lm, [TH_GF, TH_UF], bays, cell, special={nb // 2: 'door'}, name='th_front')
    medallion(T, MFm, bays[nb // 2], main_top - .55, cell)
    hip_roof(T, MF, 0, Lm, 0, TH_DEPTH, base + main_top + .95, 3.4, 'roof_slate', cell, name='th_roof_main')
    # ---- the corner wing: three storeys, three bays on the square, four on Leiestraat
    MFc = MF @ Matrix.Translation(Vector((Lm, 0, 0)))
    classic_facade(T, MFc, CW_LEN, [CW_GF, CW_UF, CW_UF], [CW_LEN * (i + .5) / 3 for i in range(3)], cell,
                   special={1: 'balcony'}, name='th_corner')
    sa, sb = tuple(S['a']), tuple(S['b'])
    LS = math.dist(sa, sb)
    uS = ((sb[0] - sa[0]) / LS, (sb[1] - sa[1]) / LS)
    MS = frame(sa, uS, base)
    classic_facade(T, MS, TH_DEPTH, [CW_GF, CW_UF, CW_UF], [TH_DEPTH * (i + .5) / 4 for i in range(4)], cell,
                   name='th_corner_side')
    hip_roof(T, MF, Lm, LF, 0, TH_DEPTH, base + cw_top + .95, 3.2, 'roof_slate', cell, name='th_roof_corner')
    # ---- the Leiestraat wing, the north-west and south-west wings (two storeys, plainer: no door)
    wings = [(MS @ Matrix.Translation(Vector((TH_DEPTH, 0, 0))), LS - TH_DEPTH, 'th_leie')]
    for E_ in (N, Wd):
        if E_ is None:
            continue
        a, b = tuple(E_['a']), tuple(E_['b'])
        L = math.dist(a, b)
        u = ((b[0] - a[0]) / L, (b[1] - a[1]) / L)
        wings.append((frame(a, u, base), L, 'th_wing'))
    for Mw, L, nm in wings:
        if L < 4:
            continue
        n = max(2, int(L / 2.7))
        classic_facade(T, Mw, L, [TH_GF, TH_UF], [L * (i + .5) / n for i in range(n)], cell, name=nm)
        hip_roof(T, Mw, 0, L, 0, WING_DEPTH, base + main_top + .95, 3.0, 'roof_slate', cell, name=nm + '_roof')
    # ---- the courtyard and the other walls: plain render to the eaves, dark windows; wall collision everywhere
    poly = [tuple(p) for p in B['poly']]
    special_edges = {id(m) for E_ in (F, S, N, Wd) if E_ for m in E_['members']}
    front_like = {id(m) for E_ in (F, S) for m in E_['members']}
    for e in B['edges']:
        a, b = tuple(e['a']), tuple(e['b'])
        L, u, inward, out = T.edge_frame(a, b)
        if L < .05:
            continue
        top = base + main_top + .95
        if id(e) not in special_edges:
            T.bucket('L0', cell, 'th_render').poly(T.wall_poly(a, b, base - .6, [(0, top), (1, top)]))
            T.windows_on(T.bucket('L0', cell, 'win_dark'), a, b, base, 2, top, None, out, TH_GF, TH_UF, 2.7)
            for lod in ('L1', 'L2'):
                T.bucket(lod, cell, 'lod').poly(T.wall_poly(a, b, base - .6, [(0, top), (1, top)]), None,
                                                T.family_colour('wv_render_smooth'))
        hgt = cw_top + .95 if id(e) in front_like else main_top + .95
        T.col_wall_profile(f'th_w', a, b, inward, .45, base - .6, [(0, base + hgt), (1, base + hgt)])
    # flagpoles on the square before the front: tall iron poles with neutral banners
    flags(T, MF, LF, cell)
    T.HOUSES.append(dict(id=B['id'], storeys=2, wall_top=main_top, eave_z=round(base + main_top + .95, 2),
                         ridge_z=round(base + cw_top + .95 + 3.2, 2), base=base, cell=list(cell), shop=False,
                         centroid=B['centroid'], inside=[round(v, 3) for v in T.inside_point(poly)], landmark='town_hall'))
    return dict(front=[list(fa), list(fb)], front_length=round(LF, 2), main_bays=nb, corner_wing_storeys=3,
                eaves=round(base + main_top + .95, 2), corner_ridge=round(base + cw_top + .95 + 3.2, 2))


def medallion(T, M, xm, zc, cell):
    """An original emblem on the front (not the town's arms): a blue-stone ring, a wheel of eight brass spokes."""
    ring = T.bucket('L0', cell, 'bluestone')
    br = T.bucket('L0', cell, 'brass')
    n = 20
    for k in range(n):
        a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        for r0, r1, bk in ((.42, .55, ring), (.08, .15, br)):
            p = [M @ Vector((xm + r * math.cos(t), -.12, zc + r * math.sin(t))) for r, t in
                 ((r0, a0), (r1, a0), (r1, a1), (r0, a1))]
            bk.poly([tuple(q) for q in p])
    for k in range(8):
        t = math.pi * k / 4
        p0 = Vector((xm + .15 * math.cos(t), -.13, zc + .15 * math.sin(t)))
        p1 = Vector((xm + .42 * math.cos(t), -.13, zc + .42 * math.sin(t)))
        side = Vector((-math.sin(t), 0, math.cos(t))) * .025
        br.poly([tuple(M @ q) for q in (p0 - side, p1 - side, p1 + side, p0 + side)])
    disc = [M @ Vector((xm + .42 * math.cos(2 * math.pi * k / n), -.1, zc + .42 * math.sin(2 * math.pi * k / n)))
            for k in range(n)]
    T.bucket('L0', cell, 'wv_brick_painted_bone').poly([tuple(p) for p in disc])


def flags(T, MF, LF, cell):
    """Three tall flagpoles on the pavement before the front with plain banners (no real flags or arms)."""
    iron = T.bucket('L0', cell, 'iron')
    banner = T.bucket('L0', cell, 'banner')
    for x in (LF * .35, LF * .5, LF * .62):
        p0 = MF @ Vector((x, -3.2, 0))
        p0.z = T.tz(p0.x, p0.y)
        p1 = p0 + Vector((0, 0, 9.0))
        T.tube(iron, p0, p1, .07, .045, 8)
        side = (MF.to_3x3() @ Vector((1, 0, 0))).normalized()
        q = [p1 - Vector((0, 0, .2)), p1 - Vector((0, 0, .2)) + side * 1.3, p1 - Vector((0, 0, 2.3)) + side * 1.3,
             p1 - Vector((0, 0, 2.3))]
        banner.poly([tuple(p) for p in q])
        banner.poly([tuple(p) for p in q][::-1])
        T.col_obj('flagpole', [tuple(p0 + Vector((dx, dy, 0))) for dx, dy in ((-.08, -.08), (.08, -.08), (.08, .08),
                                                                                (-.08, .08))]
                  + [tuple(p1 + Vector((dx, dy, 0))) for dx, dy in ((-.06, -.06), (.06, -.06), (.06, .06), (-.06, .06))],
                  [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], 'metal_heavy')


# ------------------------------------------------------------------------------------------------ turrets
def turret(T, B, top=15.5, cap=4.0, skin='wv_brick_red_soot'):
    """A slim square tower on its footprint (the quay turret), brick to `top` with a pointed slate cap."""
    poly = [tuple(p) for p in B['poly']]
    base = B['base']
    cell = T.cell_of(*B['centroid'])
    cx = sum(p[0] for p in poly) / len(poly)
    cy = sum(p[1] for p in poly) / len(poly)
    for part in ('L0', 'L1', 'L2'):
        mat = skin if part == 'L0' else 'lod'
        col = None if part == 'L0' else T.family_colour(skin)
        bk = T.bucket(part, cell, mat)
        for a, b in zip(poly, poly[1:] + poly[:1]):
            bk.poly([(*a, base - .6), (*b, base - .6), (*b, base + top), (*a, base + top)], None, col)
        rb = T.bucket(part, cell, 'wv_roof_slate' if part == 'L0' else 'lod')
        rc = None if part == 'L0' else T.family_colour('wv_roof_slate')
        for a, b in zip(poly, poly[1:] + poly[:1]):
            oa = (a[0] + (a[0] - cx) * .15, a[1] + (a[1] - cy) * .15)
            ob = (b[0] + (b[0] - cx) * .15, b[1] + (b[1] - cy) * .15)
            rb.poly([(*oa, base + top), (*ob, base + top), (cx, cy, base + top + cap)], None, rc)
    T.windows_on(T.bucket('L0', cell, 'win_dark'), poly[0], poly[1], base, 4, base + top, None,
                 T.edge_frame(poly[0], poly[1])[3], every=1.6)
    T.col_prism('turret', poly, base - .6, base + top, 'brick')


def bell_turret(T, B, h=23.5):
    """A slim octagonal bell turret on a building's street front (the chapel on Market Square, about 24 m in the
    DSM): yellow brick to the eaves, an open belfry stage, a slate needle."""
    edges = [e for e in B['edges'] if e['kind'] == 'street']
    if not edges:
        return
    e = max(edges, key=lambda e: e['len'])
    a, b = tuple(e['a']), tuple(e['b'])
    L = math.dist(a, b)
    u = ((b[0] - a[0]) / L, (b[1] - a[1]) / L)
    inward = (-u[1], u[0])
    c = (a[0] + u[0] * L * .3 + inward[0] * 1.6, a[1] + u[1] * L * .3 + inward[1] * 1.6)
    base = B['base']
    cell = T.cell_of(*B['centroid'])
    r = 1.5
    ring = [(c[0] + r * math.cos(math.pi / 8 + k * math.pi / 4), c[1] + r * math.sin(math.pi / 8 + k * math.pi / 4))
            for k in range(8)]
    z_eave = base + h - 6.0
    for part in ('L0', 'L1', 'L2'):
        wall = T.bucket(part, cell, 'wv_brick_yellow_flemish' if part == 'L0' else 'lod')
        roof = T.bucket(part, cell, 'wv_roof_slate' if part == 'L0' else 'lod')
        wc = None if part == 'L0' else T.family_colour('wv_brick_yellow_flemish')
        rc = None if part == 'L0' else T.family_colour('wv_roof_slate')
        for k in range(8):
            p, q = ring[k], ring[(k + 1) % 8]
            wall.poly([(*p, base + 6.0), (*q, base + 6.0), (*q, z_eave), (*p, z_eave)], None, wc)
            roof.poly([(*p, z_eave), (*q, z_eave), (c[0], c[1], base + h)], None, rc)
    T.col_prism('bell_turret', ring, base, z_eave, 'brick')
