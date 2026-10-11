"""Every Wervik kit piece as a pure function returning a kit_common.Piece (no Blender objects yet).

Frames: see kit_common. Walls, gables, roofs, cornices and corners use the facade frame (origin bottom-left of the
outer face seen from the street, street at -Y). Window and door inserts use the OPENING frame: origin at the bottom
centre of the opening on the outer wall plane (the wall piece's WVK_SOCKET_<piece>_opening_<k> empties sit there).
Street pieces stand on their base centre, front at -Y. Abandoned touches are part of the variants: broken panes,
boarded openings, ajar doors, rusted shutters, torn awnings, a missing slat, a missing lantern pane.
"""
import math
import random

from mathutils import Matrix, Vector

import kit_common as K
from kit_common import (BAYS, CARRIAGE_W, DOOR_W, DOOR_Z, FRAME_Y0, FRAME_Y1, G, GF_H, HEAD_GF, HEAD_UF,
                        HOUSE_D, LINTEL_H, PLINTH, SILL_GF, SILL_H, SILL_UF, UF_H, WALL_T, WIN_H, WIN_W, Piece)

PIECES = {}


def piece(name, category):
    def deco(fn):
        PIECES[name] = (category, fn)
        return fn
    return deco


def rotz(deg, about=(0, 0, 0)):
    a = Vector(about)
    return Matrix.Translation(a) @ Matrix.Rotation(math.radians(deg), 4, 'Z') @ Matrix.Translation(-a)


def roty(deg, about=(0, 0, 0)):
    a = Vector(about)
    return Matrix.Translation(a) @ Matrix.Rotation(math.radians(deg), 4, 'Y') @ Matrix.Translation(-a)


def rotx(deg, about=(0, 0, 0)):
    a = Vector(about)
    return Matrix.Translation(a) @ Matrix.Rotation(math.radians(deg), 4, 'X') @ Matrix.Translation(-a)


def T(x, y, z):
    return Matrix.Translation(Vector((x, y, z)))


YZX = Matrix(((0, 1, 0, 0), (-1, 0, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1)))  # (-y, e, z) -> (e, y, z): a proper rotation


def prism_x(P, mk, prof_yz, x0, x1):
    """Extrude a profile drawn in (y, z) along X from x0 to x1."""
    P.prism(mk, [(-y, z) for y, z in prof_yz], x0, x1, M=YZX)


# ============================================================================================== openings
def dress_window(P, xc, sill, head):
    """Blue-stone sill (projecting, on the opening's foot) and lintel (slightly proud, over the head)."""
    x0, x1 = xc - WIN_W / 2, xc + WIN_W / 2
    P.box('bluestone', (x0 - .06, -.07, sill - SILL_H), (x1 + .06, FRAME_Y0 + .03, sill + .004), c=.012)
    P.box('bluestone', (x0 - .12, -.018, head - .004), (x1 + .12, .12, head + LINTEL_H), c=.01)


def solid_columns(P, W, holes, z0, z1, phys, y0=-.03, y1=WALL_T, prefix='Wall'):
    """Convex collision for a wall with openings: one box per solid column, plus the parts below and above each
    opening (holes are real gaps)."""
    xs = sorted({0.0, W, *[h[0] for h in holes], *[h[1] for h in holes]})
    k = 0
    for xa, xb in zip(xs[:-1], xs[1:]):
        if xb - xa < .005:
            continue
        cover = [h for h in holes if h[0] < (xa + xb) / 2 < h[1]]
        if not cover:
            P.col_box(f'{prefix}{k}', (xa, y0, z0), (xb, y1, z1), phys)
            k += 1
            continue
        h = cover[0]
        if h[2] - z0 > .005:
            P.col_box(f'{prefix}{k}', (xa, y0, z0), (xb, y1, h[2]), phys)
            k += 1
        if z1 - h[3] > .005:
            P.col_box(f'{prefix}{k}', (xa, y0, h[3]), (xb, y1, z1), phys)
            k += 1


def wall_bay(name, W, openings, floor):
    """A storey of facade with its openings. openings: [(kind, x_centre)], kind in win / door / carriage."""
    H = GF_H if floor == 'gf' else UF_H
    sill = SILL_GF if floor == 'gf' else SILL_UF
    head = HEAD_GF if floor == 'gf' else HEAD_UF
    P = Piece(name, 'walls', size=(round(W, 4), WALL_T, H), floor=floor, modules=round(W / G),
              openings=[k for k, _ in openings])
    holes = []
    for kind, xc in openings:
        if kind == 'win':
            holes.append((xc - WIN_W / 2, xc + WIN_W / 2, sill, head, kind))
        elif kind == 'door':
            holes.append((xc - DOOR_W / 2, xc + DOOR_W / 2, DOOR_Z, HEAD_GF, kind))
        else:
            holes.append((xc - CARRIAGE_W / 2, xc + CARRIAGE_W / 2, 0.0, HEAD_GF, kind))
    zb = PLINTH if floor == 'gf' else 0.0
    if floor == 'gf':
        ground = sorted((h[0], h[1]) for h in holes if h[2] < PLINTH)
        xa = 0.0
        for g0, g1 in ground + [(W, W)]:
            if g0 - xa > 1e-6:
                P.beam_x('plinth', xa, g0, -.03, WALL_T, 0, PLINTH - .06, c=0, caps=False)
                P.beam_x('bluestone', xa, g0, -.05, WALL_T, PLINTH - .06, PLINTH, c=.012, caps=False)
                for x in (xa, g0):
                    if 0 < x < W:
                        P.poly('plinth', [(x, -.03, 0), (x, WALL_T, 0), (x, WALL_T, PLINTH - .06), (x, -.03, PLINTH - .06)],
                               outward=(x + (1 if x == xa else -1), 0, .2))
                        P.poly('bluestone', [(x, -.05, PLINTH - .06), (x, WALL_T, PLINTH - .06), (x, WALL_T, PLINTH),
                                             (x, -.05, PLINTH)], outward=(x + (1 if x == xa else -1), 0, .4))
            xa = g1
    wall_holes = [(h[0], h[1], max(h[2], zb), h[3]) for h in holes]
    P.wall('brick', 0, W, zb, H, wall_holes, back='interior', reveal='brick', ends=False, top=floor != 'gf',
           split_z=1.35 if floor == 'gf' else None, mk_low='brick_low' if floor == 'gf' else None)
    for k, (x0, x1, z0, z1, kind) in enumerate(holes):
        xc = (x0 + x1) / 2
        if kind == 'win':
            dress_window(P, xc, sill, head)
        else:
            P.box('bluestone', (x0 - .14, -.018, z1 - .004), (x1 + .14, .12, z1 + LINTEL_H), c=.01)
        if kind == 'door':
            P.box('bluestone', (x0 - .05, -.26, 0), (x1 + .05, FRAME_Y0 + .02, DOOR_Z + .004), c=.015)
            P.box('bluestone', (x0 - .05, -.02, 0), (x1 + .05, WALL_T, .004), c=0)
        if kind == 'carriage':
            for x, d in ((x0, 1), (x1, -1)):  # blue-stone wheel guards at the jambs
                P.box('bluestone', (x + (0 if d > 0 else -.2), -.16, 0), (x + (.2 if d > 0 else 0), .1, .55), c=.04)
            P.box('bluestone', (x0, -.03, 0), (x1, WALL_T, .02), c=0)
        P.socket(f'opening_{k}', (xc, 0, z0), kind=kind, width=round(x1 - x0, 4), height=round(z1 - z0, 4))
    solid_columns(P, W, holes, 0.0, H, 'brick')
    for k, (x0, x1, z0, z1, kind) in enumerate(holes):
        if kind == 'door':
            P.col_box(f'Step{k}', (x0 - .05, -.26, 0), (x1 + .05, .1, DOOR_Z), 'concrete')
    return P


def centres(W, n):
    return [W / n * (i + .5) for i in range(n)]


for _n, _w in ((1, BAYS['1w']), (2, BAYS['2w']), (3, BAYS['3w'])):
    PIECES[f'wall_gf_{_n}w'] = ('walls', (lambda n=_n, w=_w: wall_bay(f'wall_gf_{n}w', w, [('win', x) for x in centres(w, n)], 'gf')))
    PIECES[f'wall_uf_{_n}w'] = ('walls', (lambda n=_n, w=_w: wall_bay(f'wall_uf_{n}w', w, [('win', x) for x in centres(w, n)], 'uf')))
PIECES['wall_gf_door'] = ('walls', lambda: wall_bay('wall_gf_door', BAYS['door'], [('door', BAYS['door'] / 2)], 'gf'))
PIECES['wall_gf_carriage'] = ('walls', lambda: wall_bay('wall_gf_carriage', BAYS['carriage'],
                                                         [('carriage', BAYS['carriage'] / 2)], 'gf'))
for _m in (1, 2):
    PIECES[f'wall_gf_blank_{_m}g'] = ('walls', (lambda m=_m: wall_bay(f'wall_gf_blank_{m}g', m * G, [], 'gf')))
    PIECES[f'wall_uf_blank_{_m}g'] = ('walls', (lambda m=_m: wall_bay(f'wall_uf_blank_{m}g', m * G, [], 'uf')))


@piece('plinth_course', 'walls')
def plinth_course():
    """Base course for side walls and party-wall ends: one module G of plinth with its blue-stone cap."""
    P = Piece('plinth_course', 'walls', size=(G, .36, PLINTH))
    P.beam_x('plinth', 0, G, -.03, WALL_T, 0, PLINTH - .06, caps=False)
    P.beam_x('bluestone', 0, G, -.05, WALL_T, PLINTH - .06, PLINTH, c=.012, caps=False)
    P.col_box('Plinth', (0, -.05, 0), (G, WALL_T, PLINTH), 'concrete')
    return P


# ============================================================================================== window inserts
def frame(P, W, H, mk='frame', jamb=.07, head=.08, sill=.06, gap=.004):
    x0, x1 = -W / 2 + gap, W / 2 - gap
    P.box(mk, (x0, FRAME_Y0, gap), (x0 + jamb, FRAME_Y1, H - gap), c=.008)
    P.box(mk, (x1 - jamb, FRAME_Y0, gap), (x1, FRAME_Y1, H - gap), c=.008)
    P.box(mk, (x0 + jamb, FRAME_Y0, H - gap - head), (x1 - jamb, FRAME_Y1, H - gap), c=.008)
    P.box(mk, (x0 + jamb - .02, FRAME_Y0 - .035, gap), (x1 - jamb + .02, FRAME_Y1, gap + sill), c=.01)
    return x0 + jamb, x1 - jamb, gap + sill, H - gap - head


def shards(P, x0, x1, z0, z1, y, rng, n=3):
    """Jagged glass left in a broken pane: triangles from the pane corners and edges."""
    corners = [(x0, z0, 1, 1), (x1, z0, -1, 1), (x0, z1, 1, -1), (x1, z1, -1, -1)]
    rng.shuffle(corners)
    w, h = x1 - x0, z1 - z0
    for cx, cz, sx, sz in corners[:n]:
        a = rng.uniform(.25, .6) * w
        b = rng.uniform(.25, .6) * h
        m = rng.uniform(.2, .5)
        outline = [(cx, cz), (cx + sx * a, cz), (cx + sx * a * m, cz + sz * b * m), (cx, cz + sz * b)]
        if sx * sz < 0:
            outline.reverse()
        P.prism('shard', outline, y - .003, y + .003)


def pane(P, x0, x1, z0, z1, y, state, rng):
    if state == 'glass':
        P.box('glass', (x0, y - .003, z0), (x1, y + .003, z1))
    elif state == 'broken':
        shards(P, x0, x1, z0, z1, y, rng, rng.integers(1, 4))


def sash(P, x0, x1, z0, z1, y0, y1, panes, rng, mk='frame', stile=.05, top=.05, bottom=.07, bars=1, horns=False,
         M=None):
    """A sash or casement leaf: stiles, rails, `bars` vertical glazing bars; panes = list of states per light."""
    B = lambda lo, hi, c=.006: P.box(mk, lo, hi, c=c, M=M)  # noqa: E731
    B((x0, y0, z0), (x0 + stile, y1, z1))
    B((x1 - stile, y0, z0), (x1, y1, z1))
    B((x0 + stile, y0, z0), (x1 - stile, y1, z0 + bottom))
    B((x0 + stile, y0, z1 - top), (x1 - stile, y1, z1))
    ix0, ix1, iz0, iz1 = x0 + stile, x1 - stile, z0 + bottom, z1 - top
    n = bars + 1
    bw = .022
    xs = [ix0 + (ix1 - ix0) * k / n for k in range(n + 1)]
    for x in xs[1:-1]:
        B((x - bw / 2, y0 + .008, iz0), (x + bw / 2, y1 - .008, iz1), .004)
    ym = (y0 + y1) / 2
    for k in range(n):
        a, b = xs[k] + (bw / 2 if k else 0), xs[k + 1] - (bw / 2 if k < n - 1 else 0)
        st = panes[k] if k < len(panes) else 'glass'
        if M is None:
            pane(P, a, b, iz0, iz1, ym, st, rng)
        elif st == 'glass':
            P.box('glass', (a, ym - .003, iz0), (b, ym + .003, iz1), M=M)
    if horns:
        for x in (x0, x1 - stile):
            B((x + .006, y0 + .004, z0 - .06), (x + stile - .006, y1 - .004, z0), .008)


def curtain(P, W, H, side, rng, mk='curtain'):
    """A drawn curtain hanging inside the room: a folded panel behind the window."""
    x0 = -W / 2 - .05 if side < 0 else W / 2 - .45
    x1 = x0 + rng.uniform(.4, .55)
    folds = 7
    outline = []
    for i in range(folds * 2 + 1):
        x = x0 + (x1 - x0) * i / (folds * 2)
        outline.append((x, .40 + (.035 if i % 2 else 0)))
    top = H + .05
    for i in range(len(outline) - 1):
        (xa, ya), (xb, yb) = outline[i], outline[i + 1]
        P.poly(mk, [(xa, ya, .05), (xb, yb, .05), (xb, yb, top), (xa, ya, top)], outward=((xa + xb) / 2, .2, 1))
    P.tube('dark', (-W / 2 - .12, .37, top + .02), (W / 2 + .12, .37, top + .02), .012, 6)


def window_insert(name, kind, state):
    rng = random.Random(hash(name) & 0xffff)
    nrng = __import__('numpy').random.default_rng(abs(hash(name)) % 2 ** 32)
    P = Piece(name, 'windows', size=(WIN_W, FRAME_Y1, WIN_H), opening=[WIN_W, WIN_H], insert=kind, state=state)
    ix0, ix1, iz0, iz1 = frame(P, WIN_W, WIN_H)
    glass_cols = []
    if state == 'boarded':
        ix0, ix1, iz0, iz1 = ix0, ix1, iz0, iz1
        # broken frame behind, boards nailed on the outside across the opening onto the brick
        sash(P, ix0, ix1, iz0, (iz0 + iz1) / 2 + .02, .15, .19, ['broken', 'none'], nrng)
        z = -.02
        while z < WIN_H + .02:
            hgt = rng.uniform(.12, .2)
            if rng.random() < .82:
                skew = rng.uniform(-3, 3) if rng.random() < .35 else 0
                Mb = roty(skew, (0, -.03, z + hgt / 2))
                P.box('boards', (-WIN_W / 2 - rng.uniform(.06, .12), -.045, z), (WIN_W / 2 + rng.uniform(.06, .12), -.02, z + hgt - .01),
                      c=.004, M=Mb)
            z += hgt + rng.uniform(.004, .04)
        for x in (-WIN_W / 2 + .1, WIN_W / 2 - .1):
            P.box('boards', (x - .045, -.07, -.05), (x + .045, -.045, WIN_H + .05), c=.004, rot=True)
        P.col_box('Boards', (-WIN_W / 2 - .06, -.07, 0), (WIN_W / 2 + .06, -.02, WIN_H), 'wood_thin')
        return P
    if kind == 'sash':
        mid = (iz0 + iz1) / 2
        lift = .42 if state == 'broken' else 0.0
        lower = ['broken', 'glass'] if state == 'broken' else ['glass', 'glass']
        upper = ['glass', 'broken'] if state == 'broken' else ['glass', 'glass']
        sash(P, ix0, ix1, mid - .02, iz1, .095, .135, upper, nrng, top=.05, bottom=.035, horns=True)
        sash(P, ix0, ix1, iz0 + lift, mid + .02 + lift, .145, .185, lower, nrng, top=.035, bottom=.07)
        if state == 'glass':
            glass_cols.append((iz0, iz1))
        else:
            glass_cols.append((mid - .02, iz1))   # the raised lower sash leaves the bottom half open
    else:  # casement cross window: mullion + transom, two fixed top lights, two casement leaves
        mx = 0.0
        tz = iz0 + (iz1 - iz0) * .7
        P.box('frame', (mx - .035, FRAME_Y0 + .01, iz0), (mx + .035, FRAME_Y1 - .01, iz1), c=.006)
        P.box('frame', (ix0, FRAME_Y0 + .005, tz - .04), (ix1, FRAME_Y1 - .005, tz + .04), c=.006)
        for a, b, k in ((ix0, mx - .035, 0), (mx + .035, ix1, 1)):
            st = 'broken' if state == 'broken' and k == 1 else 'glass'
            pane(P, a + .01, b - .01, tz + .04, iz1, .14, st, nrng)
            if state == 'broken' and k == 0:
                hinge = (a, .17, 0)
                M = rotz(-68, hinge)   # leaf swung into the room, glass gone
                sash(P, a, b, iz0 + .005, tz - .045, .145, .19, ['none', 'none'], nrng, bars=0, M=M)
                shards(P, a + .06, b - .06, iz0 + .08, tz - .1, .168, nrng, 1)
            else:
                sash(P, a, b, iz0 + .005, tz - .045, .145, .19, ['glass', 'glass'], nrng, bars=0)
                # horizontal glazing bar
                P.box('frame', (a + .05, .15, (iz0 + tz) / 2 - .011), (b - .05, .185, (iz0 + tz) / 2 + .011), c=.004)
        if state == 'glass':
            glass_cols.append((iz0, iz1))
        else:
            glass_cols.append((tz, iz1))
    if state in ('curtained', 'glass') and 'curtain' in name:
        curtain(P, WIN_W, WIN_H, -1, rng, 'curtain')
        curtain(P, WIN_W, WIN_H, 1, rng, 'curtain')
    for k, (z0, z1) in enumerate(glass_cols):
        P.col_box(f'Glass{k}', (-WIN_W / 2, .09, z0), (WIN_W / 2, .19, z1), 'glass')
    return P


for _kind in ('sash', 'casement'):
    for _st in ('glass', 'broken'):
        _nm = f'win_{_kind}' + ('' if _st == 'glass' else '_broken')
        PIECES[_nm] = ('windows', (lambda nm=_nm, k=_kind, s=_st: window_insert(nm, k, s)))
PIECES['win_sash_curtain'] = ('windows', lambda: window_insert('win_sash_curtain', 'sash', 'glass'))
PIECES['win_boarded'] = ('windows', lambda: window_insert('win_boarded', 'sash', 'boarded'))


# ============================================================================================== doors
def door_leaf(P, x0, x1, z0, z1, y0, y1, mk, glazed=False, M=None):
    """Panelled front door: core slab, proud stiles and rails on both faces, fielded panels, brass furniture."""
    B = lambda lo, hi, c=.006, k=mk: P.box(k, lo, hi, c=c, M=M)  # noqa: E731
    B((x0 + .002, y0 + .012, z0 + .002), (x1 - .002, y1 - .012, z1 - .002), 0)  # inset: no coplanar faces
    st, br, lr, tr = .11, .22, .14, .12
    zl = z0 + .95
    for yy0, yy1 in ((y0, y0 + .014), (y1 - .014, y1)):
        B((x0, yy0, z0), (x0 + st, yy1, z1))
        B((x1 - st, yy0, z0), (x1, yy1, z1))
        B((x0 + st, yy0, z0), (x1 - st, yy1, z0 + br))
        B((x0 + st, yy0, zl), (x1 - st, yy1, zl + lr))
        B((x0 + st, yy0, z1 - tr), (x1 - st, yy1, z1))
        xm = (x0 + x1) / 2
        B((xm - .05, yy0, z0 + br), (xm + .05, yy1, zl))
        if not glazed:
            B((xm - .05, yy0, zl + lr), (xm + .05, yy1, z1 - tr))
    # fielded panels (raised fields inside each opening of the framing)
    xm = (x0 + x1) / 2
    for (a, b) in ((x0 + st, xm - .05), (xm + .05, x1 - st)):
        B((a + .03, y0 + .006, z0 + br + .03), (b - .03, y0 + .016, zl - .03), .012)
        if not glazed:
            B((a + .03, y0 + .006, zl + lr + .03), (b - .03, y0 + .016, z1 - tr - .03), .012)
    if glazed:
        P.box('glass', (x0 + st, (y0 + y1) / 2 - .003, zl + lr), (x1 - st, (y0 + y1) / 2 + .003, z1 - tr), M=M)
        B((xm - .012, y0 + .004, zl + lr), (xm + .012, y1 - .004, z1 - tr), .004)
    B((xm - .14, y0 - .004, zl + .03), (xm + .14, y0 + .002, zl + .09), .004, 'brass')       # letter plate
    P.tube('brass', (x1 - .07, y0 + .004, z0 + 1.05) if M is None else tuple(M @ Vector((x1 - .07, y0 + .004, z0 + 1.05))),
           (x1 - .07, y0 - .05, z0 + 1.05) if M is None else tuple(M @ Vector((x1 - .07, y0 - .05, z0 + 1.05))), .022, 8)
    B((x0 + .02, y0 - .003, z0 + .02), (x1 - .02, y0 + .002, z0 + .2), .003, 'brass')          # kick plate


def door_insert(name, state, mk='door'):
    rng = random.Random(7)
    H = HEAD_GF - DOOR_Z
    P = Piece(name, 'doors', size=(DOOR_W, FRAME_Y1, H), opening=[DOOR_W, H], state=state)
    gap = .004
    x0, x1 = -DOOR_W / 2 + gap, DOOR_W / 2 - gap
    jamb, tb = .08, 2.15
    P.box('frame', (x0, FRAME_Y0, 0), (x0 + jamb, FRAME_Y1, H - gap), c=.008)
    P.box('frame', (x1 - jamb, FRAME_Y0, 0), (x1, FRAME_Y1, H - gap), c=.008)
    P.box('frame', (x0 + jamb, FRAME_Y0, H - gap - .08), (x1 - jamb, FRAME_Y1, H - gap), c=.008)
    P.box('frame', (x0 + jamb - .01, FRAME_Y0 - .02, tb), (x1 - jamb + .01, FRAME_Y1, tb + .09), c=.01)
    # transom light with three glazing bars, broken on the abandoned variants
    tz0, tz1 = tb + .09, H - gap - .08
    bars = [x0 + jamb + (x1 - x0 - 2 * jamb) * k / 4 for k in range(1, 4)]
    for x in bars:
        P.box('frame', (x - .011, .12, tz0), (x + .011, .16, tz1), c=.003)
    nrng = __import__('numpy').random.default_rng(3)
    if state == 'glass':
        pane(P, x0 + jamb, x1 - jamb, tz0, tz1, .14, 'glass', nrng)
    else:
        shards(P, x0 + jamb, x1 - jamb, tz0, tz1, .14, nrng, 2)
    lx0, lx1 = x0 + jamb + .004, x1 - jamb - .004
    if state == 'ajar':
        M = rotz(30, (lx0, .155, 0))
        door_leaf(P, lx0, lx1, .004, tb - .004, .13, .18, mk, M=M)
        hx = [Vector((lx0, .13, 0)), Vector((lx1, .13, 0)), Vector((lx1, .18, 0)), Vector((lx0, .18, 0))]
        pts = [M @ v for v in hx]
        vs = [(p.x, p.y, z) for z in (0.0, tb) for p in pts]
        P.cols.append(dict(name='Leaf', verts=vs, faces=[(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2),
                                                          (2, 6, 7, 3), (3, 7, 4, 0)],
                           phys='wood_thin', kind='solid', walkable=True))
    else:
        door_leaf(P, lx0, lx1, .004, tb - .004, .13, .18, mk)
        P.col_box('Leaf', (x0, .13, 0), (x1, .18, tb), 'wood_thin')
    if state == 'boarded':
        for k in range(4):
            z = .35 + k * .5 + rng.uniform(-.05, .05)
            ang = rng.choice([-8, 0, 0, 6])
            P.box('boards', (x0 - .1, -.045, z), (x1 + .1, -.02, z + .16), c=.004, M=roty(ang, (0, -.03, z + .08)))
        P.box('boards', (x0 - .12, -.05, 2.25), (x1 + .12, -.02, 2.62), c=.004)
        P.col_box('Boards', (x0 - .1, -.05, .3), (x1 + .1, -.02, 2.62), 'wood_thin')
    return P


PIECES['door_front'] = ('doors', lambda: door_insert('door_front', 'glass'))
PIECES['door_front_red'] = ('doors', lambda: door_insert('door_front_red', 'glass', 'door_red'))
PIECES['door_front_ajar'] = ('doors', lambda: door_insert('door_front_ajar', 'ajar', 'door_red'))
PIECES['door_front_boarded'] = ('doors', lambda: door_insert('door_front_boarded', 'boarded'))


@piece('door_carriage', 'doors')
def door_carriage():
    """Two-leaf timber carriage door: beaded vertical boards, Z braces on the face, a wicket in the right leaf,
    strap hinges."""
    W, H = CARRIAGE_W, HEAD_GF
    P = Piece('door_carriage', 'doors', size=(W, FRAME_Y1, H), opening=[W, H])
    x0, x1 = -W / 2 + .004, W / 2 - .004
    P.box('frame', (x0, FRAME_Y0, 0), (x0 + .09, FRAME_Y1, H - .004), c=.01)
    P.box('frame', (x1 - .09, FRAME_Y0, 0), (x1, FRAME_Y1, H - .004), c=.01)
    P.box('frame', (x0 + .09, FRAME_Y0, H - .1), (x1 - .09, FRAME_Y1, H - .004), c=.01)
    lx0, lx1 = x0 + .095, x1 - .095
    mid = (lx0 + lx1) / 2
    for a, b in ((lx0, mid - .004), (mid + .004, lx1)):
        P.box('shop', (a, .13, .03), (b, .18, H - .11), c=0)
        n = 6
        for k in range(1, n):
            x = a + (b - a) * k / n
            P.box('dark', (x - .004, .126, .05), (x + .004, .13, H - .13))
        for z0, z1 in ((.15, .33), (1.25, 1.43), (H - .45, H - .27)):
            P.box('shop', (a + .04, .095, z0), (b - .04, .13, z1), c=.008)
        L = math.hypot(b - a - .2, 1.25 - .33)
        ang = math.degrees(math.atan2(1.25 - .33 - .1, b - a - .2))
        cx, cz = (a + b) / 2, (.33 + 1.25) / 2
        P.box('shop', (cx - L / 2, .1, cz - .07), (cx + L / 2, .13, cz + .07), c=.008, M=roty(-ang, (cx, .115, cz)))
        for z in (.24, 1.34, H - .36):
            hx = a + .02 if a < 0 else b - .5
            P.box('iron', (hx, .088, z - .03), (hx + .48, .097, z + .03), c=.003)
    # wicket door outline in the right leaf
    P.box('dark', (mid + .25, .125, .12), (mid + .27, .13, 1.9))
    P.box('dark', (mid + .95, .125, .12), (mid + .97, .13, 1.9))
    P.box('dark', (mid + .25, .125, 1.88), (mid + .97, .13, 1.9))
    P.col_box('Leaves', (x0, .09, 0), (x1, .18, H), 'wood_thin')
    return P


def shutter_curtain(P, x0, x1, z0, z1, y, box_z, bottom_gap=0.0):
    """Roller shutter: box at the head, guides at the jambs, slats down to bottom_gap, bottom rail."""
    P.box('shutter', (x0 - .03, y - .2, box_z), (x1 + .03, y + .06, z1), c=.012)
    for x in (x0, x1 - .06):
        P.box('iron', (x, y - .03, z0), (x + .06, y + .03, box_z), c=.004)
    sz0 = z0 + bottom_gap
    P.box('shutter', (x0 + .03, y - .012, sz0 + .06), (x1 - .03, y + .012, box_z))
    P.box('iron', (x0 + .03, y - .025, sz0), (x1 - .03, y + .025, sz0 + .06), c=.008)


@piece('door_shutter', 'doors')
def door_shutter():
    W, H = CARRIAGE_W, HEAD_GF
    P = Piece('door_shutter', 'doors', size=(W, FRAME_Y1, H), opening=[W, H])
    shutter_curtain(P, -W / 2, W / 2, 0, H - .004, .12, H - .32)
    P.col_box('Shutter', (-W / 2, .09, 0), (W / 2, .15, H), 'sheet_metal')
    return P


@piece('door_shutter_half', 'doors')
def door_shutter_half():
    """Rusted shutter jammed 1.1 m up: a deliberate SLIDE-ONLY gap (1.0-1.25 m, see the map materials spec)."""
    W, H = CARRIAGE_W, HEAD_GF
    P = Piece('door_shutter_half', 'doors', size=(W, FRAME_Y1, H), opening=[W, H], slide_only_gap_m=1.1)
    shutter_curtain(P, -W / 2, W / 2, 0, H - .004, .12, H - .32, bottom_gap=1.1)
    P.col_box('Shutter', (-W / 2, .09, 1.1), (W / 2, .15, H), 'sheet_metal')
    return P


# ============================================================================================== shopfronts
def shopfront(name, W, state='glass'):
    rng = random.Random(len(name) * 31 + int(W * 100))
    nrng = __import__('numpy').random.default_rng(int(W * 1000) + len(state))
    P = Piece(name, 'shop', size=(round(W, 4), WALL_T, GF_H), state=state, fascia_sign_blank=True)
    pil = .3
    zf = 2.75
    # pilasters with a blue-stone foot and a console capital
    for xa in (0.0, W - pil):
        P.box('bluestone', (xa, -.13, 0), (xa + pil, WALL_T, .3), c=.015)
        P.box('shop', (xa + .02, -.11, .3), (xa + pil - .02, WALL_T, zf - .25), c=.012)
        P.box('shop', (xa + .05, -.125, .45), (xa + pil - .05, -.105, zf - .4), c=.006)
        P.box('shop', (xa, -.2, zf - .25), (xa + pil, WALL_T, zf), c=.015)
        P.box('shop', (xa + .04, -.24, zf - .1), (xa + pil - .04, -.2, zf), c=.01)
        P.col_box(f'Pilaster{int(xa > 0)}', (xa, -.13, 0), (xa + pil, WALL_T, zf), 'wood_thick')
    # fascia: board, raised frame, blank sign field, moulded cornice cap
    P.beam_x('shop', pil, W - pil, -.16, .06, zf, GF_H - .12, c=.01)
    P.beam_x('shop', 0, W, -.26, WALL_T, GF_H - .12, GF_H, c=.015)
    P.beam_x('shop', 0, W, -.2, WALL_T, zf - .06, zf, c=.01)
    P.box('frame', (pil + .12, -.175, zf + .08), (W - pil - .12, -.155, GF_H - .2), c=.008)
    P.col_box('Fascia', (0, -.26, zf - .06), (W, WALL_T, GF_H), 'wood_thin')
    P.socket('sign_panel', (W / 2, -.175, (zf + .08 + GF_H - .2) / 2), width=round(W - 2 * pil - .24, 3),
             height=round(GF_H - .2 - zf - .08, 3), note='blank sign field for a made-up name')
    # bays: recessed door lobby (1.2 m) and display windows filling the rest
    inner0, inner1 = pil, W - pil
    lob = 1.2
    if W > 5:
        lx0 = (W - lob) / 2
        disp = [(inner0, lx0), (lx0 + lob, inner1)]
    else:
        lx0 = inner1 - lob
        disp = [(inner0, lx0)]
    lx1 = lx0 + lob
    depth = 1.0
    for a, b in disp:
        # stallriser: panelled base under the display window, blue-stone sill on top
        P.box('shop', (a, 0, 0), (b, .12, .55), c=.01)
        P.box('shop', (a + .06, -.012, .1), (b - .06, 0, .45), c=.006)
        P.box('bluestone', (a - .01, -.05, .55), (b + .01, .16, .62), c=.012)
        P.col_box(f'Stallriser{int(a)}', (a, -.05, 0), (b, .16, .62), 'wood_thin')
        # display window frame, mullions, transom band with clerestory lights
        P.box('shop', (a, .03, .62), (a + .06, .1, zf - .06), c=.008)
        P.box('shop', (b - .06, .03, .62), (b, .1, zf - .06), c=.008)
        tz = 2.3
        P.box('shop', (a + .06, .03, tz), (b - .06, .1, tz + .07), c=.008)
        n = max(1, round((b - a) / 1.1))
        xs = [a + .06 + (b - a - .12) * k / n for k in range(n + 1)]
        for x in xs[1:-1]:
            P.box('shop', (x - .025, .035, .62), (x + .025, .095, zf - .06), c=.006)
        for k in range(n):
            pa, pb = xs[k] + (.025 if k else 0), xs[k + 1] - (.025 if k < n - 1 else 0)
            main = 'glass' if state in ('glass', 'shuttered') else ('broken' if rng.random() < .75 else 'glass')
            pane(P, pa, pb, .62, tz, .065, main, nrng)
            pane(P, pa, pb, tz + .07, zf - .06, .065, 'glass' if main == 'glass' else 'broken', nrng)
            if main == 'glass':
                P.col_box(f'Display{int(a)}_{k}', (pa, .05, .62), (pb, .08, zf - .06), 'glass')
        if state == 'shuttered':
            shutter_curtain(P, a, b, .62, zf - .065, -.06, zf - .3)
            P.col_box(f'Shutter{int(a)}', (a, -.09, .62), (b, -.03, zf - .06), 'sheet_metal')
    # lobby: tiled floor, soffit, side returns (panelled base, glass above), the shop door at the back
    P.box('tile_floor', (lx0, 0, 0), (lx1, depth + .1, .02))
    P.box('shop', (lx0, 0, zf - .06), (lx1, depth + .1, zf), c=0)
    for x, d in ((lx0, 1), (lx1, -1)):
        xa, xb = (x, x + .06) if d > 0 else (x - .06, x)
        P.box('shop', (xa, 0, 0), (xb, depth, .55), c=.006)
        P.box('shop', (xa, 0, .55), (xb, .06, zf - .06), c=.006)
        P.box('shop', (xa, depth - .06, .55), (xb, depth, zf - .06), c=.006)
        if not (state == 'broken' and d < 0):
            P.box('glass', ((xa + xb) / 2 - .003, .06, .55), ((xa + xb) / 2 + .003, depth - .06, zf - .1))
        P.col_box(f'Return{d}', (xa, 0, 0), (xb, depth, zf), 'glass' if True else 'wood_thin')
    dx0, dx1 = lx0 + .06, lx1 - .06
    P.box('shop', (dx0, depth, 2.3), (dx1, depth + .1, zf - .06), c=.008)
    pane(P, dx0 + .05, dx1 - .05, 2.38, zf - .1, depth + .05, 'glass' if state != 'broken' else 'broken', nrng)
    if state == 'broken':
        M = rotz(55, (dx0, depth + .05, 0))
        door_leaf(P, dx0, dx1, .02, 2.28, depth + .02, depth + .07, 'shop', glazed=True, M=M)
    else:
        door_leaf(P, dx0, dx1, .02, 2.28, depth + .02, depth + .07, 'shop', glazed=True)
        P.col_box('ShopDoor', (dx0, depth + .02, 0), (dx1, depth + .07, 2.3), 'wood_thin')
    if state == 'shuttered':
        shutter_curtain(P, lx0, lx1, 0, zf - .065, -.06, zf - .3)
        P.col_box('ShutterDoor', (lx0, -.09, 0), (lx1, -.03, zf - .06), 'sheet_metal')
    # back of the shop: floor, a counter and empty shelving seen through the glass
    P.box('tile_floor', (pil, .12, 0), (W - pil, 3.2, .015))
    P.box('shelf', (.6, 2.2, 0), (min(2.6, W - .6), 2.75, .95), c=.02)
    P.box('shelf', (.55, 2.15, .95), (min(2.65, W - .55), 2.8, 1.0), c=.01)
    for k in range(4):
        P.box('shelf', (pil + .2, 3.05, .3 + k * .45), (W - pil - .2, 3.35, .33 + k * .45), c=.005)
    P.box('shelf', (pil + .2, 3.32, 0), (W - pil - .2, 3.35, 1.7))
    if state == 'broken':
        P.box('shelf', (1.2, 1.4, 0), (1.9, 1.75, .04), M=rotz(18, (1.5, 1.6, 0)))  # a fallen shelf board
    P.col_box('Counter', (.6, 2.15, 0), (min(2.65, W - .55), 2.8, 1.0), 'wood_thin')
    return P


PIECES['shop_front_4'] = ('shop', lambda: shopfront('shop_front_4', 6 * G))
PIECES['shop_front_6'] = ('shop', lambda: shopfront('shop_front_6', 9 * G))
PIECES['shop_front_4_broken'] = ('shop', lambda: shopfront('shop_front_4_broken', 6 * G, 'broken'))
PIECES['shop_front_6_shuttered'] = ('shop', lambda: shopfront('shop_front_6_shuttered', 9 * G, 'shuttered'))


def awning(name, W, torn=False):
    rng = random.Random(int(W * 100) + torn)
    P = Piece(name, 'shop', size=(round(W, 4), 1.7, .8), torn=torn)
    zt, yt = 2.72, -.27
    yf, zfr = -1.62, 2.2
    P.box('iron', (.15, -.36, zt - .07), (W - .15, -.16, zt + .07), c=.02)
    for x in (.35, W - .35):
        P.tube('iron', (x, -.2, zt - .45), (x, yf + .05, zfr + .02), .018, 8)
        P.box('iron', (x - .04, -.2, zt - .5), (x + .04, -.16, zt - .38), c=.008)
    P.tube('iron', (.2, yf, zfr), (W - .2, yf, zfr), .022, 8)
    nu, nv = max(8, int(W / .3)), 6
    holes = set()
    if torn:
        for _ in range(int(nu * nv * .16)):
            holes.add((rng.randrange(nu), rng.randrange(1, nv)))

    def pt(i, j):
        u, v = i / nu, j / nv
        sag = .05 * math.sin(math.pi * v) * (1 + .5 * math.sin(math.pi * u * 3))
        return Vector((.2 + (W - .4) * u, yt + (yf - yt) * v, zt + (zfr - zt) * v - sag))

    def slope_uv(p):
        return (p.x, -(p.y - yt) * 1.05)
    for i in range(nu):
        for j in range(nv):
            if (i, j) in holes:
                continue
            q = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)]
            P.poly('canvas', q, outward=(q[0] + q[2]) / 2 - Vector((0, -.2, .9)), uvfn=slope_uv)
            P.poly('canvas', q[::-1], outward=(q[0] + q[2]) / 2 + Vector((0, -.2, .9)), uvfn=slope_uv)
    # valance: scalloped flap at the front; torn variant has strips hanging longer and missing
    scal = max(6, int(W / .25))
    for k in range(scal):
        if torn and rng.random() < .25:
            continue
        xa = .2 + (W - .4) * k / scal
        xb = .2 + (W - .4) * (k + 1) / scal
        drop = .26 + (rng.uniform(.1, .5) if torn and rng.random() < .3 else 0)
        q = [(xa, yf - .01, zfr), (xb, yf - .01, zfr), (xb, yf - .01, zfr - drop + .05), ((xa + xb) / 2, yf - .01, zfr - drop),
             (xa, yf - .01, zfr - drop + .05)]
        P.poly('canvas', q, outward=((xa + xb) / 2, yf + 1, zfr - .1))
        P.poly('canvas', q[::-1], outward=((xa + xb) / 2, yf - 1, zfr - .1))
    if torn:
        for _ in range(4):  # loose strips hanging from tears
            i = rng.randrange(1, nu - 1)
            x = .2 + (W - .4) * i / nu
            p = pt(i, rng.randrange(2, nv))
            q = [(x, p.y, p.z), (x + .12, p.y, p.z), (x + .1 + rng.uniform(-.05, .05), p.y - .02, p.z - rng.uniform(.4, .9)),
                 (x + .02, p.y - .02, p.z - rng.uniform(.3, .8))]
            P.poly('canvas', q, outward=(x + .06, p.y + 1, p.z - .3))
            P.poly('canvas', q[::-1], outward=(x + .06, p.y - 1, p.z - .3))
    a, b = pt(0, 0), pt(nu, nv)
    P.cols.append(dict(name='Canvas', verts=[(.2, yt, zt), (W - .2, yt, zt), (W - .2, yf, zfr), (.2, yf, zfr),
                                             (.2, yt, zt + .02), (W - .2, yt, zt + .02), (W - .2, yf, zfr + .02),
                                             (.2, yf, zfr + .02)],
                       faces=[(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)],
                       phys='fabric', kind='solid', walkable=False))
    del a, b
    return P


PIECES['shop_awning_4'] = ('shop', lambda: awning('shop_awning_4', 6 * G))
PIECES['shop_awning_4_torn'] = ('shop', lambda: awning('shop_awning_4_torn', 6 * G, True))
PIECES['shop_awning_6'] = ('shop', lambda: awning('shop_awning_6', 9 * G))
PIECES['shop_awning_6_torn'] = ('shop', lambda: awning('shop_awning_6_torn', 9 * G, True))


@piece('shop_sign_projecting', 'shop')
def shop_sign():
    """Wall bracket with a blank hanging sign (for a made-up name later): origin on the wall face."""
    P = Piece('shop_sign_projecting', 'shop', size=(.12, .9, .9))
    P.box('iron', (-.07, -.03, -.12), (.07, 0, .12), c=.01)
    P.tube('iron', (0, -.02, .05), (0, -.85, .05), .016, 8)
    P.tube('iron', (0, -.02, -.1), (0, -.5, .03), .012, 6)
    for k in range(10):  # a scroll under the arm
        a0, a1 = math.pi * k / 10, math.pi * (k + 1) / 10
        r = .12
        P.tube('iron', (0, -.55 - r * math.sin(a0) * .9, -.0 - r * (1 - math.cos(a0)) * .5),
               (0, -.55 - r * math.sin(a1) * .9, -.0 - r * (1 - math.cos(a1)) * .5), .009, 6, caps=False)
    for y in (-.25, -.75):
        P.tube('iron', (0, y, .04), (0, y, -.06), .006, 6)
    P.box('frame', (-.025, -.82, -.66), (.025, -.18, -.06), c=.012)
    P.box('door_red', (-.03, -.8, -.64), (.03, -.2, -.6), c=.006)
    P.box('door_red', (-.03, -.8, -.12), (.03, -.2, -.08), c=.006)
    P.socket('sign_panel', (0, -.5, -.36), width=.56, height=.5, note='blank both sides')
    P.col_box('Sign', (-.03, -.82, -.66), (.03, -.18, -.06), 'wood_thin')
    return P


# ============================================================================================== gables
def coping(P, top, rng=None):
    """Blue-stone coping along every sloped or level segment of a gable top line."""
    for (xa, za), (xb, zb) in zip(top[:-1], top[1:]):
        if abs(xb - xa) < 1e-6:
            continue
        L = math.hypot(xb - xa, zb - za)
        ang = math.degrees(math.atan2(zb - za, xb - xa))
        cx, cz = (xa + xb) / 2, (za + zb) / 2
        P.box('bluestone', (cx - L / 2 - .04, -.05, cz - .005), (cx + L / 2 + .04, WALL_T + .05, cz + .09), c=.012,
              M=roty(-ang, (cx, 0, cz)))


def attic_window(P, xc, z0, w, h, state='glass'):
    nrng = __import__('numpy').random.default_rng(int(xc * 100))
    P.box('bluestone', (xc - w / 2 - .05, -.06, z0 - .07), (xc + w / 2 + .05, .1, z0 + .004), c=.01)
    P.box('bluestone', (xc - w / 2 - .08, -.015, z0 + h - .004), (xc + w / 2 + .08, .1, z0 + h + .12), c=.01)
    x0, x1 = xc - w / 2 + .004, xc + w / 2 - .004
    P.box('frame', (x0, FRAME_Y0, z0), (x0 + .06, FRAME_Y1, z0 + h), c=.006)
    P.box('frame', (x1 - .06, FRAME_Y0, z0), (x1, FRAME_Y1, z0 + h), c=.006)
    P.box('frame', (x0 + .06, FRAME_Y0, z0), (x1 - .06, FRAME_Y1, z0 + .06), c=.006)
    P.box('frame', (x0 + .06, FRAME_Y0, z0 + h - .06), (x1 - .06, FRAME_Y1, z0 + h), c=.006)
    P.box('frame', (xc - .015, .1, z0 + .06), (xc + .015, .16, z0 + h - .06), c=.004)
    pane(P, x0 + .06, xc - .015, z0 + .06, z0 + h - .06, .14, state, nrng)
    pane(P, xc + .015, x1 - .06, z0 + .06, z0 + h - .06, .14, 'glass', nrng)


def gable_cols(P, top, phys='brick'):
    """Convex collision under a gable top line: one prism per top segment (trapezoids)."""
    k = 0
    for (xa, za), (xb, zb) in zip(top[:-1], top[1:]):
        if xb - xa < .01:
            continue
        P.col_prism(f'Gable{k}', [(xa, 0), (xb, 0), (xb, zb), (xa, za)], 0, WALL_T, phys)
        k += 1


def gable(name, W, style):
    P = Piece(name, 'gables', size=(round(W, 4), WALL_T, 0), style=style)
    b = .3
    if style == 'pitched':
        top = [(0, b), (W / 2, b + W / 2), (W, b)]
        P.wall_profile('brick', top, 0, [(W / 2 - .3, W / 2 + .3, .55, 1.4)], back='interior', reveal='brick')
        coping(P, top)
        for x in (0, W - .38):
            P.box('bluestone', (x, -.06, b - .1), (x + .38, WALL_T + .06, b + .12), c=.015)
        P.box('bluestone', (W / 2 - .12, -.04, b + W / 2 + .02), (W / 2 + .12, WALL_T + .04, b + W / 2 + .5), c=.03)
        attic_window(P, W / 2, .55, .6, .85)
    elif style == 'stepped':
        r = G
        n = int(round((W / 2 - (G / 2 if W > 5 else G)) / G))
        top = [(0, b + r)]
        x = 0.0
        for k in range(1, n + 1):
            x = k * G
            top += [(x, b + k * r), (x, b + (k + 1) * r)]
        top[1:] = top[1:]
        summit_l = x
        summit_r = W - x
        top += [(summit_r, b + (n + 1) * r)]
        for k in range(n, 0, -1):
            xr = W - k * G
            top += [(xr, b + k * r)] if k < n else []
            top += [(xr, b + k * r)] if k == n else []
            top += [(W - (k - 1) * G if k > 1 else W, b + k * r)]
            if k > 1:
                top += [(W - (k - 1) * G, b + (k - 1) * r)]
        top = dedupe_top(top)
        hz = 1.35 if W > 5 else 1.0
        P.wall_profile('brick', top, 0, [(W / 2 - .4, W / 2 + .4, .45, .45 + hz)], back='interior', reveal='brick')
        for (xa, za), (xb, zb) in zip(top[:-1], top[1:]):
            if abs(za - zb) < 1e-6 and xb > xa:
                P.box('bluestone', (xa - .03, -.05, za - .005), (xb + .03, WALL_T + .05, za + .08), c=.012)
        # summit pinnacle and the hoist beam over the attic loading door
        zs = b + (n + 1) * r
        P.box('bluestone', (W / 2 - .16, -.03, zs + .075), (W / 2 + .16, WALL_T + .03, zs + .55), c=.03)
        P.box('frame', (W / 2 - .07, -.6, .45 + hz + .3), (W / 2 + .07, .25, .45 + hz + .44), c=.015)
        P.tube('iron', (W / 2, -.55, .45 + hz + .3), (W / 2, -.55, .45 + hz + .05), .01, 6)
        # loading door: two boarded leaves, one hanging open
        x0, x1 = W / 2 - .4 + .004, W / 2 + .4 - .004
        P.box('frame', (x0, FRAME_Y0, .45), (x0 + .06, FRAME_Y1, .45 + hz), c=.006)
        P.box('frame', (x1 - .06, FRAME_Y0, .45), (x1, FRAME_Y1, .45 + hz), c=.006)
        P.box('frame', (x0, FRAME_Y0, .45 + hz - .06), (x1, FRAME_Y1, .45 + hz), c=.006)
        P.box('shop', (x0 + .06, .14, .45), (W / 2, .18, .45 + hz - .06), c=.006)
        P.box('shop', (W / 2, .14, .45), (x1 - .06, .18, .45 + hz - .06), c=.006, M=rotz(-75, (x1 - .06, .16, 0)))
        P.box('bluestone', (W / 2 - .45, -.06, .38), (W / 2 + .45, .12, .454), c=.01)
        P.box('bluestone', (W / 2 - .5, -.015, .45 + hz - .004), (W / 2 + .5, .1, .45 + hz + .12), c=.01)
    else:  # spout / neck gable with rounded shoulders, a neck and a small pediment
        neck = 2 * G if W > 5 else G * 1.5
        xn = (W - neck) / 2
        zs = b + xn
        zt = zs + (1.2 if W > 5 else .9)
        top = [(0, b)]
        for k in range(1, 9):
            t = math.pi / 2 * k / 8
            top.append((xn * math.sin(t), zs - xn * math.cos(t)))
        top += [(xn, zt), (W / 2, zt + .45), (W - xn, zt), (W - xn, zs)]
        for k in range(7, -1, -1):
            t = math.pi / 2 * k / 8
            top.append((W - xn * math.sin(t), zs - xn * math.cos(t)))
        top = dedupe_top(top)
        wz0 = zs - .25
        P.wall_profile('brick', top, 0, [(W / 2 - .3, W / 2 + .3, .5, 1.3)], back='interior', reveal='brick')
        for (xa, za), (xb, zb) in zip(top[:-1], top[1:]):
            if abs(xb - xa) < 1e-6:
                P.box('bluestone', (xa - (.06 if xa < W / 2 else 0), -.04, min(za, zb)),
                      (xa + (.0 if xa < W / 2 else .06), WALL_T + .04, max(za, zb)), c=.01)
        coping(P, top)
        for x in (xn, W - xn):
            P.tube('bluestone', (x, -.06, zs - .02), (x, WALL_T + .06, zs - .02), .16, 14)
        P.box('bluestone', (W / 2 - .1, -.04, zt + .45), (W / 2 + .1, WALL_T + .04, zt + .85), c=.03)
        attic_window(P, W / 2, .5, .6, .8)
        P.box('bluestone', (xn - .02, -.04, wz0), (W - xn + .02, .06, wz0 + .1), c=.01)
    gable_cols(P, top)
    P.size = (round(W, 4), WALL_T, round(max(z for _, z in top), 3))
    P.meta['top_line'] = [[round(x, 4), round(z, 4)] for x, z in top]
    return P


def dedupe_top(top):
    out = []
    for p in top:
        if out and abs(out[-1][0] - p[0]) < 1e-9 and abs(out[-1][1] - p[1]) < 1e-9:
            continue
        out.append(p)
    return out


for _w, _tag in ((6 * G, '4'), (9 * G, '6')):
    for _st in ('pitched', 'stepped', 'spout'):
        PIECES[f'gable_{_st}_{_tag}'] = ('gables', (lambda w=_w, s=_st, t=_tag: gable(f'gable_{s}_{t}', w, s)))


# ============================================================================================== roofs
def slope_uvfn(origin, up):
    o, u = Vector(origin), Vector(up).normalized()

    def f(p):
        return (p.x, (p - o).dot(u))
    return f


def roof_eaves(name, W, mk='roof'):
    """Dual-pitch roof, ridge parallel to the street, springing from behind the cornice (z = 0 at the wall top +
    cornice height). Front and back slopes 45 deg, 0.35 m eave overhang, ridge tiles, dark underside."""
    D = HOUSE_D
    t = .18
    P = Piece(name, 'roofs', size=(round(W, 4), D + .7, D / 2 + .3), ridge='parallel')
    z0 = 0.0
    ye, ze = -.35, -.35
    yr, zr = D / 2, D / 2
    yb, zb = D + .35, -.35
    up_f = (0, 1, 1)
    up_b = (0, -1, 1)
    f_uv = slope_uvfn((0, ye, ze), up_f)
    b_uv = slope_uvfn((0, yb, zb), up_b)
    P.poly(mk, [(0, ye, ze), (W, ye, ze), (W, yr, zr), (0, yr, zr)], outward=(W / 2, yr, ze), uvfn=f_uv)
    P.poly(mk, [(0, yb, zb), (0, yr, zr), (W, yr, zr), (W, yb, zb)], outward=(W / 2, yr, zb), uvfn=b_uv)
    dt = t * math.sqrt(2)
    P.poly('interior', [(0, ye, ze - dt), (0, yr, zr - dt), (W, yr, zr - dt), (W, ye, ze - dt)], outward=(W / 2, yr, zr + 5))
    P.poly('interior', [(0, yb, zb - dt), (W, yb, zb - dt), (W, yr, zr - dt), (0, yr, zr - dt)], outward=(W / 2, yr, zr + 5))
    P.poly('frame', [(0, ye, ze), (0, ye, ze - dt), (W, ye, ze - dt), (W, ye, ze)], outward=(W / 2, 0, 0))
    P.poly('frame', [(0, yb, zb), (W, yb, zb), (W, yb, zb - dt), (0, yb, zb - dt)], outward=(W / 2, D, 0))
    for x in (0, W):
        P.poly(mk, [(x, ye, ze), (x, ye, ze - dt), (x, yr, zr - dt), (x, yb, zb - dt), (x, yb, zb), (x, yr, zr)],
               outward=(W / 2, yr, zr / 2))
    # ridge: half-round ridge tiles in 0.4 m pieces
    k = 0
    x = 0.0
    while x < W - 1e-6:
        xe = min(W, x + .4)
        P.tube('ridge', (x + .005, yr, zr - .02), (xe - .005, yr, zr - .02), .11, 8)
        x, k = xe, k + 1
    P.col_prism('Roof', [(ye, ze), (yr, zr + .05), (yb, zb)], 0, W, 'cladding',
                M=Matrix(((0, 1, 0, 0), (1, 0, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1))), walkable=False)
    return P


def roof_gablefront(name, W, mk='roof'):
    """Ridge perpendicular to the street at x = W/2, slopes down to the party walls (valley gutters), from just
    behind the front gable (y = 0.15) to a plain back gable at y = HOUSE_D."""
    D = HOUSE_D
    t = .18
    P = Piece(name, 'roofs', size=(round(W, 4), D, W / 2), ridge='perpendicular')
    y0 = .15
    h = W / 2
    lu = slope_uvfn((0, 0, 0), (1, 0, 1))
    ru = slope_uvfn((W, 0, 0), (-1, 0, 1))

    def uvl(p):
        return (p.y, lu(p)[1])

    def uvr(p):
        return (p.y, ru(p)[1])
    P.poly(mk, [(0, y0, 0), (W / 2, y0, h), (W / 2, D, h), (0, D, 0)], outward=(W / 2, D / 2, 0), uvfn=uvl)
    P.poly(mk, [(W, y0, 0), (W, D, 0), (W / 2, D, h), (W / 2, y0, h)], outward=(W / 2, D / 2, 0), uvfn=uvr)
    dt = t * math.sqrt(2)
    P.poly('interior', [(0, y0, -dt), (0, D, -dt), (W / 2, D, h - dt), (W / 2, y0, h - dt)], outward=(W / 2, D / 2, h + 3))
    P.poly('interior', [(W, y0, -dt), (W / 2, y0, h - dt), (W / 2, D, h - dt), (W, D, -dt)], outward=(W / 2, D / 2, h + 3))
    k = 0
    y = y0
    while y < D - 1e-6:
        ye = min(D, y + .4)
        P.tube('ridge', (W / 2, y + .005, h - .02), (W / 2, ye - .005, h - .02), .11, 8)
        y, k = ye, k + 1
    for x in (0, W):  # zinc valley gutter halves on the party lines
        xa, xb = (x, x + .18) if x == 0 else (x - .18, x)
        P.box('zinc', (xa, y0, -.06), (xb, D, .02))
    # plain back gable wall closing the roof
    P.wall_profile('interior', [(0, 0), (W / 2, h), (W, 0)], -.3, [], y0=D, y1=D + WALL_T, back='brick')
    P.col_prism('RoofL', [(0, 0), (W / 2, h + .05), (W / 2, h - .2), (0, -.2)], y0, D, 'cladding', walkable=False)
    P.col_prism('RoofR', [(W / 2, h - .2), (W / 2, h + .05), (W, 0), (W, -.2)], y0, D, 'cladding', walkable=False)
    return P


PIECES['roof_eaves_4'] = ('roofs', lambda: roof_eaves('roof_eaves_4', 6 * G))
PIECES['roof_eaves_6'] = ('roofs', lambda: roof_eaves('roof_eaves_6', 9 * G))
PIECES['roof_gablefront_4'] = ('roofs', lambda: roof_gablefront('roof_gablefront_4', 6 * G))
PIECES['roof_gablefront_6'] = ('roofs', lambda: roof_gablefront('roof_gablefront_6', 9 * G))


# ============================================================================================== cornice, eaves
def cornice(name, W):
    """Flemish box-gutter cornice on carved consoles (one per module G): fascia band, consoles, crown moulding,
    zinc-lined box gutter on top. Sits ON the facade top (z = 0 here)."""
    P = Piece(name, 'details', size=(round(W, 4), .75, .6))
    P.beam_x('frame', 0, W, -.05, WALL_T, 0, .22, c=.01, caps=False)
    P.beam_x('frame', 0, W, -.1, WALL_T, .2, .26, c=.012, caps=False)
    n = int(round(W / G))
    for k in range(n):
        xc = (k + .5) * G
        prof = [(-.05, .22), (-.05, .3), (-.12, .36), (-.3, .4), (-.36, .46), (-.36, .5), (-.05, .5)]
        prism_x(P, 'frame', prof, xc - .07, xc + .07)
    P.beam_x('frame', 0, W, -.44, WALL_T, .5, .54, c=.01, caps=False)
    P.beam_x('frame', 0, W, -.48, WALL_T, .54, .6, c=.02, caps=False)
    P.beam_x('zinc', 0, W, -.46, .25, .6, .62, c=0, caps=False)
    P.beam_x('zinc', 0, W, -.49, -.44, .6, .7, c=.01, caps=False)
    P.col_box('Cornice', (0, -.48, 0), (W, WALL_T, .6), 'wood_thick', walkable=False)
    return P


def eaves(name, W):
    """Plain eaves for back walls and modest fronts: fascia board, rafter feet and a half-round zinc gutter."""
    P = Piece(name, 'details', size=(round(W, 4), .5, .3))
    P.beam_x('frame', 0, W, -.32, -.29, -.05, .2, c=.006, caps=False)
    P.beam_x('interior', 0, W, -.32, WALL_T, -.06, -.05, caps=False)
    for k in range(int(W / .6) + 1):
        x = min(W - .05, k * .6 + .05)
        P.box('frame', (x - .03, -.3, -.04), (x + .03, WALL_T, .08), c=.006)
    k = 0
    P.tube('zinc', (0, -.4, .14), (W, -.4, .14), .075, 10, caps=False)
    for x in [.3 + .9 * i for i in range(int(W / .9) + 1) if .3 + .9 * i < W]:
        P.box('iron', (x - .01, -.48, .07), (x + .01, -.29, .1), c=.002)
    P.col_box('Eaves', (0, -.48, -.06), (W, WALL_T, .22), 'wood_thin', walkable=False)
    return P


PIECES['cornice_4'] = ('details', lambda: cornice('cornice_4', 6 * G))
PIECES['cornice_6'] = ('details', lambda: cornice('cornice_6', 9 * G))
PIECES['eaves_4'] = ('details', lambda: eaves('eaves_4', 6 * G))
PIECES['eaves_6'] = ('details', lambda: eaves('eaves_6', 9 * G))


@piece('string_course', 'details')
def string_course():
    """Blue-stone band between storeys, one module long (repeat along a facade)."""
    P = Piece('string_course', 'details', size=(G, .35, .15))
    P.beam_x('bluestone', 0, G, -.04, WALL_T, 0, .15, c=.012, caps=False)
    return P


# ============================================================================================== dormers, chimneys
def dormer(name, roofed):
    """Dormer for a 45 deg roof: origin where its front face meets the roof plane, on the centre line; the roof
    rises toward +Y (z = y). Zinc cheeks, a casement window, a small pantile or zinc roof."""
    W, Hd = 2 * G, 1.5
    P = Piece(name, 'details', size=(W, Hd + .7, Hd + .6), roof='pitched' if roofed else 'flat')
    x0, x1 = -W / 2, W / 2
    P.box('frame', (x0, -.05, 0), (x0 + .12, .05, Hd), c=.01)
    P.box('frame', (x1 - .12, -.05, 0), (x1, .05, Hd), c=.01)
    P.box('frame', (x0, -.05, 0), (x1, .05, .2), c=.01)
    P.box('frame', (x0, -.05, Hd - .2), (x1, .05, Hd), c=.01)
    wx0, wx1, wz0, wz1 = x0 + .12, x1 - .12, .2, Hd - .2
    nrng = __import__('numpy').random.default_rng(11)
    P.box('frame', (-.02, -.03, wz0), (.02, .04, wz1), c=.004)
    pane(P, wx0, -.02, wz0, wz1, 0, 'glass', nrng)
    pane(P, .02, wx1, wz0, wz1, 0, 'broken' if 'broken' in name else 'glass', nrng)
    P.box('interior', (x0 + .1, .05, 0), (x1 - .1, Hd, Hd - .02))
    for x, d in ((x0, -1), (x1, 1)):
        xa, xb = (x - .04, x) if d < 0 else (x, x + .04)
        prism_x(P, 'zinc', [(0, 0), (Hd, Hd), (0, Hd)], xa, xb)
    if roofed:
        rz = Hd
        apex = .55
        uvl = slope_uvfn((x0 - .12, 0, rz), (1, 0, 1))
        uvr = slope_uvfn((x1 + .12, 0, rz), (-1, 0, 1))
        L = Hd + apex + .2
        P.poly('roof', [(x0 - .12, -.2, rz - .05), (0, -.2, rz + apex), (0, L, rz + apex), (x0 - .12, L, rz - .05)],
               outward=(0, L / 2, rz - 1), uvfn=lambda p: (p.y, uvl(p)[1]))
        P.poly('roof', [(x1 + .12, -.2, rz - .05), (x1 + .12, L, rz - .05), (0, L, rz + apex), (0, -.2, rz + apex)],
               outward=(0, L / 2, rz - 1), uvfn=lambda p: (p.y, uvr(p)[1]))
        P.prism('frame', [(x0, rz), (0, rz + apex - .04), (x1, rz)], -.04, 0)
        P.tube('ridge', (0, -.2, rz + apex - .02), (0, L, rz + apex - .02), .07, 8)
    else:
        P.box('zinc', (x0 - .1, -.18, Hd), (x1 + .1, Hd + .25, Hd + .12), c=.02)
    P.col_box('Dormer', (x0, -.05, 0), (x1, Hd, Hd), 'cladding', walkable=False)
    return P


PIECES['dormer_pitched'] = ('details', lambda: dormer('dormer_pitched', True))
PIECES['dormer_flat'] = ('details', lambda: dormer('dormer_flat', False))
PIECES['dormer_pitched_broken'] = ('details', lambda: dormer('dormer_pitched_broken', True))


@piece('chimney_stack', 'details')
def chimney():
    """Brick stack with a blue-stone cap and two clay pots; origin at the base centre (sink the base into the roof
    so the ridge passes through it)."""
    P = Piece('chimney_stack', 'details', size=(.9, .5, 2.3))
    P.box('brick', (-.45, -.25, 0), (.45, .25, 1.8), c=0)
    P.box('brick', (-.5, -.3, 1.45), (.5, .3, 1.55), c=.01)
    P.box('bluestone', (-.52, -.32, 1.8), (.52, .32, 1.9), c=.015)
    for x in (-.2, .2):
        P.lathe('terracotta', [(.1, 1.9), (.11, 1.95), (.085, 2.25), (.1, 2.3), (.08, 2.32), (.07, 2.0)], (x, 0, 0), 12)
    P.col_box('Stack', (-.5, -.3, 0), (.5, .3, 1.9), 'brick', walkable=False)
    return P


@piece('downpipe_3m', 'details')
def downpipe():
    """Round zinc downpipe, 3 m, two brackets; origin at its foot on the wall face (pipe 70 mm off the wall)."""
    P = Piece('downpipe_3m', 'details', size=(.12, .12, 3.0))
    P.tube('zinc', (0, -.07, 0), (0, -.07, 3.0), .04, 10)
    for z in (.6, 2.4):
        P.tube('zinc', (0, -.07, z - .03), (0, -.07, z + .03), .05, 10)
        P.box('iron', (-.008, -.04, z - .01), (.008, 0, z + .01))
    return P


@piece('downpipe_hopper', 'details')
def hopper():
    """Rain head under the gutter outlet with a swan neck; origin on the wall face at the hopper's foot."""
    P = Piece('downpipe_hopper', 'details', size=(.36, .4, .5))
    P.tube('zinc', (0, -.07, -.05), (0, -.07, .1), .04, 10)
    P.lathe('zinc', [(.045, .1), (.07, .12), (.16, .3), (.17, .34), (.16, .34)], (0, -.1, 0), 4)
    P.tube('zinc', (0, -.1, .3), (0, -.32, .5), .035, 8)
    return P


@piece('downpipe_shoe', 'details')
def shoe():
    P = Piece('downpipe_shoe', 'details', size=(.12, .3, .3))
    P.tube('zinc', (0, -.07, .3), (0, -.07, .1), .04, 10)
    P.tube('zinc', (0, -.07, .1), (0, -.25, .02), .04, 10)
    return P


# ============================================================================================== corners
def corner(name, floor, chamfer=False):
    """Corner of a corner house at the RIGHT end of a row: the front face along +X, the side face along +Y facing
    +X. Square corners carry blue-stone quoins; chamfered corners cut the corner at 45 deg with a door (GF) or a
    window (UF) in the 1.35 m chamfer face."""
    H = GF_H if floor == 'gf' else UF_H
    P = Piece(name, 'corners', size=(G, G, H), floor=floor, chamfer=chamfer)
    zb = PLINTH if floor == 'gf' else 0.0
    if not chamfer:
        P.wall('brick', 0, G, zb, H, [], back='interior', ends=True, top=floor != 'gf',
               split_z=1.35 if floor == 'gf' else None, mk_low='brick_low' if floor == 'gf' else None)
        Mside = Matrix(((0, -1, 0, G), (1, 0, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1)))  # local x -> +Y, y -> -X
        P.wall('brick', WALL_T, G, zb, H, [], back='interior', ends=False, top=floor != 'gf', M=Mside,
               split_z=1.35 if floor == 'gf' else None, mk_low='brick_low' if floor == 'gf' else None)
        k = 0
        z = zb
        while z < H - 1e-6:
            hz = min(.3, H - z)
            long_front = k % 2 == 0
            lf, ls = (.42, .22) if long_front else (.22, .42)
            # one L block per course from two NON-overlapping boxes (coplanar overlaps z-fight / self-shadow)
            dq = .23
            P.box('bluestone', (G - lf, -.015, z + .004), (G + .015, dq, z + hz - .004), c=.01)
            if ls > dq + .01:
                P.box('bluestone', (G - dq, dq, z + .004), (G + .015, ls, z + hz - .004), c=.01)
            z += hz
            k += 1
        if floor == 'gf':
            P.beam_x('plinth', 0, G + .03, -.03, WALL_T, 0, PLINTH - .06, caps=False)
            P.box('plinth', (G - WALL_T, WALL_T, 0), (G + .03, G, PLINTH - .06))
            P.beam_x('bluestone', 0, G + .05, -.05, WALL_T, PLINTH - .06, PLINTH, c=.012, caps=False)
            P.box('bluestone', (G - WALL_T, WALL_T, PLINTH - .06), (G + .05, G, PLINTH), c=.012)
        P.col_box('Front', (0, -.03, 0), (G + .03, WALL_T, H), 'brick')
        P.col_box('Side', (G - WALL_T, 0, 0), (G + .03, G, H), 'brick')
        P.socket('side_start', (G, G, 0), yaw=90, note='first side-facade piece origin (yaw +90)')
        return P
    c = 1.35 / math.sqrt(2)
    P.size = (round(c, 4), round(c, 4), H)
    Mch = Matrix.Translation(Vector((0, 0, 0))) @ Matrix.Rotation(math.radians(45), 4, 'Z')
    Lc = 1.35
    if floor == 'gf':
        hole = (Lc / 2 - DOOR_W / 2, Lc / 2 + DOOR_W / 2, DOOR_Z, HEAD_GF)
        holes = [hole]
        P.wall('brick', 0, Lc, PLINTH, H, [(hole[0], hole[1], PLINTH, hole[3])], back='interior', ends=False, top=False,
               M=Mch, split_z=1.35, mk_low='brick_low')
        for xa, xb in ((0, hole[0]), (hole[1], Lc)):
            P.beam_x('plinth', xa, xb, -.03, WALL_T, 0, PLINTH - .06, caps=True, M=Mch)
            P.beam_x('bluestone', xa, xb, -.05, WALL_T, PLINTH - .06, PLINTH, c=.012, M=Mch)
        P.box('bluestone', (hole[0] - .05, -.26, 0), (hole[1] + .05, FRAME_Y0 + .02, DOOR_Z + .004), c=.015, M=Mch)
        P.box('bluestone', (hole[0] - .14, -.018, HEAD_GF - .004), (hole[1] + .14, .12, HEAD_GF + LINTEL_H), c=.01, M=Mch)
        P.socket('opening_0', tuple(Mch @ Vector((Lc / 2, 0, DOOR_Z))), yaw=45, kind='door', width=DOOR_W,
                 height=round(HEAD_GF - DOOR_Z, 4))
    else:
        hole = (Lc / 2 - WIN_W / 2, Lc / 2 + WIN_W / 2, SILL_UF, HEAD_UF)
        holes = [hole]
        P.wall('brick', 0, Lc, 0, H, [hole], back='interior', ends=False, top=True, M=Mch)
        x0, x1 = hole[0], hole[1]
        P.box('bluestone', (x0 - .06, -.07, SILL_UF - SILL_H), (x1 + .06, FRAME_Y0 + .03, SILL_UF + .004), c=.012, M=Mch)
        P.box('bluestone', (x0 - .12, -.018, HEAD_UF - .004), (x1 + .12, .12, HEAD_UF + LINTEL_H), c=.01, M=Mch)
        P.socket('opening_0', tuple(Mch @ Vector((Lc / 2, 0, SILL_UF))), yaw=45, kind='win', width=WIN_W, height=WIN_H)
    for k, (xa, xb) in enumerate(((0, holes[0][0]), (holes[0][1], Lc))):
        P.col_box(f'Pier{k}', (xa, -.03, 0), (xb, WALL_T, H), 'brick', M=Mch)
    h = holes[0]
    if h[2] > .01:
        P.col_box('Below', (h[0], -.03, 0), (h[1], WALL_T, h[2]), 'brick', M=Mch)
    P.col_box('Above', (h[0], -.03, h[3]), (h[1], WALL_T, H), 'brick', M=Mch)
    P.socket('side_start', (c, c, 0), yaw=90, note='first side-facade piece origin (yaw +90)')
    return P


PIECES['corner_gf'] = ('corners', lambda: corner('corner_gf', 'gf'))
PIECES['corner_uf'] = ('corners', lambda: corner('corner_uf', 'uf'))
PIECES['corner_chamfer_gf'] = ('corners', lambda: corner('corner_chamfer_gf', 'gf', True))
PIECES['corner_chamfer_uf'] = ('corners', lambda: corner('corner_chamfer_uf', 'uf', True))


# ============================================================================================== street pieces
@piece('lamp_post', 'street')
def lamp_post():
    """Flemish-style cast-iron lamp post: stepped base, fluted shaft, ladder bar, four-sided lantern with a crown;
    one pane missing (abandoned, unlit)."""
    P = Piece('lamp_post', 'street', size=(.6, .6, 4.3))
    P.lathe('iron', [(.2, 0), (.2, .08), (.16, .12), (.15, .5), (.11, .56), (.1, .6)], (0, 0, 0), 12)
    P.lathe('iron', [(.075, .6), (.06, 3.2), (.075, 3.24), (.075, 3.3), (.05, 3.34)], (0, 0, 0), 16)
    for z in (1.2, 2.6):
        P.lathe('iron', [(.06, z), (.085, z + .03), (.085, z + .07), (.06, z + .1)], (0, 0, 0), 12)
    P.tube('iron', (-.32, 0, 2.95), (.32, 0, 2.95), .018, 6)
    for x in (-.32, .32):
        P.lathe('iron', [(.03, 2.95), (.035, 2.98), (0.001, 3.03)], (x, 0, 0), 8)
    # lantern
    zl0, zl1 = 3.4, 3.95
    P.lathe('iron', [(.05, 3.34), (.12, 3.38), (.13, zl0)], (0, 0, 0), 4)
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        p0 = Vector((math.cos(a) * .13, math.sin(a) * .13, zl0))
        p1 = Vector((math.cos(a) * .2, math.sin(a) * .2, zl1))
        P.tube('iron', p0, p1, .012, 6)
    for k in range(4):
        if k == 1:
            continue
        a0, a1 = math.pi / 4 + k * math.pi / 2, math.pi / 4 + (k + 1) * math.pi / 2
        q = [(math.cos(a0) * .125, math.sin(a0) * .125, zl0 + .01), (math.cos(a1) * .125, math.sin(a1) * .125, zl0 + .01),
             (math.cos(a1) * .19, math.sin(a1) * .19, zl1 - .01), (math.cos(a0) * .19, math.sin(a0) * .19, zl1 - .01)]
        P.poly('lamp_glass', q, outward=(0, 0, (zl0 + zl1) / 2))
        P.poly('lamp_glass', q[::-1], outward=(math.cos((a0 + a1) / 2) * 2, math.sin((a0 + a1) / 2) * 2, (zl0 + zl1) / 2))
    P.lathe('iron', [(.21, zl1), (.24, zl1 + .03), (.12, zl1 + .22), (.04, zl1 + .3), (.02, zl1 + .38), (.001, zl1 + .4)],
            (0, 0, 0), 4)
    P.col_box('Base', (-.2, -.2, 0), (.2, .2, .6), 'metal_heavy')
    P.col_box('Shaft', (-.075, -.075, .6), (.075, .075, 3.4), 'metal_heavy')
    P.col_box('Lantern', (-.2, -.2, 3.4), (.2, .2, 4.35), 'metal_heavy')
    return P


@piece('lamp_wall', 'street')
def lamp_wall():
    """Wall lantern on a scrolled bracket; origin on the wall face at the bracket's centre."""
    P = Piece('lamp_wall', 'street', size=(.3, .7, .9))
    P.box('iron', (-.08, -.03, -.15), (.08, 0, .15), c=.01)
    P.tube('iron', (0, -.02, .08), (0, -.55, .08), .018, 8)
    for k in range(10):
        a0, a1 = math.pi * k / 10, math.pi * (k + 1) / 10
        P.tube('iron', (0, -.02 - .25 * (1 - math.cos(a0)), -.12 + .2 * math.sin(a0) * .5),
               (0, -.02 - .25 * (1 - math.cos(a1)), -.12 + .2 * math.sin(a1) * .5), .01, 6, caps=False)
    zt = .08
    P.tube('iron', (0, -.55, zt), (0, -.55, zt - .12), .01, 6)
    zl1, zl0 = zt - .12, zt - .5
    P.lathe('iron', [(.001, zl0 - .1), (.04, zl0 - .06), (.1, zl0)], (0, -.55, 0), 4)
    for k in range(4):
        a0, a1 = math.pi / 4 + k * math.pi / 2, math.pi / 4 + (k + 1) * math.pi / 2
        c = Vector((0, -.55, 0))
        q = [c + Vector((math.cos(a0) * .1, math.sin(a0) * .1, zl0)), c + Vector((math.cos(a1) * .1, math.sin(a1) * .1, zl0)),
             c + Vector((math.cos(a1) * .14, math.sin(a1) * .14, zl1)), c + Vector((math.cos(a0) * .14, math.sin(a0) * .14, zl1))]
        P.poly('lamp_glass', q, outward=(0, -.55, (zl0 + zl1) / 2))
        P.tube('iron', q[0], q[3], .008, 4)
    P.lathe('iron', [(.16, zl1), (.17, zl1 + .02), (.06, zl1 + .1), (.001, zl1 + .14)], (0, -.55, 0), 4)
    P.col_box('Lantern', (-.17, -.72, zl0 - .1), (.17, -.38, zl1 + .14), 'metal_heavy')
    return P


@piece('bollard_iron', 'street')
def bollard_iron():
    P = Piece('bollard_iron', 'street', size=(.22, .22, .95))
    P.lathe('iron', [(.11, 0), (.11, .05), (.085, .1), (.07, .7), (.085, .74), (.085, .8), (.06, .84), (.065, .9),
                     (.03, .95), (.001, .96)], (0, 0, 0), 14)
    P.col_box('Bollard', (-.1, -.1, 0), (.1, .1, .95), 'metal_heavy')
    return P


@piece('bollard_stone', 'street')
def bollard_stone():
    P = Piece('bollard_stone', 'street', size=(.3, .3, .6))
    P.box('concrete', (-.15, -.15, 0), (.15, .15, .48), c=.02)
    P.prism('concrete', [(-.15, .48), (.15, .48), (.15, .52), (0, .6), (-.15, .52)], -.15, .15)
    P.col_box('Bollard', (-.15, -.15, 0), (.15, .15, .6), 'concrete')
    return P


@piece('bench', 'street')
def bench():
    """Street bench: cast-iron ends, painted timber slats (one missing), 1.8 m."""
    P = Piece('bench', 'street', size=(1.8, .7, .85))
    L = 1.8
    end = [(-.28, 0), (-.2, 0), (-.18, .38), (.2, .38), (.24, 0), (.3, 0), (.26, .44), (.12, .46), (.2, .85),
           (.14, .86), (.04, .46), (-.2, .44)]
    end = [(z_y[0], z_y[1]) for z_y in end]
    for x in (-L / 2 + .12, L / 2 - .12):
        prism_x(P, 'iron', end, x - .02, x + .02)
    rng = random.Random(4)
    for k, y in enumerate((-.24, -.15, -.06, .03)):
        P.box('bench_wood', (-L / 2, y, .44), (L / 2, y + .08, .475), c=.008, rot=True)
    missing = 1
    for k, (y, z) in enumerate(((.07, .55), (.11, .66), (.15, .77))):
        if k == missing:
            continue
        P.box('bench_wood', (-L / 2, y, z), (L / 2, y + .03, z + .08), c=.008, M=rotx(-22, (0, y, z)), rot=True)
    del rng
    P.col_box('Seat', (-L / 2, -.28, 0), (L / 2, .1, .48), 'wood_thin')
    P.col_box('Back', (-L / 2, .05, .48), (L / 2, .2, .86), 'wood_thin', walkable=False)
    return P


@piece('planter', 'street')
def planter():
    """Square cast-concrete planter with soil; its overgrown shrub is a FOL_ volume the game dresses."""
    P = Piece('planter', 'street', size=(1.0, 1.0, .6))
    s = .5
    P.box('concrete', (-s, -s, 0), (s, s, .06), c=.02)
    for (a, b) in (((-s, -s), (s, -s + .08)), ((-s, s - .08), (s, s)), ((-s, -s + .08), (-s + .08, s - .08)),
                   ((s - .08, -s + .08), (s, s - .08))):
        P.box('concrete', (a[0], a[1], .06), (b[0], b[1], .6), c=.015)
    P.box('soil', (-s + .08, -s + .08, .06), (s - .08, s - .08, .5))
    P.col_box('Planter', (-s, -s, 0), (s, s, .6), 'concrete')
    P.meta['foliage'] = dict(name='FOL_bush_planter', foliage='bush', density=1.2, tint='olive',
                             lo=[-.42, -.42, .5], hi=[.42, .42, 1.3])
    return P


@piece('bike_rack', 'street')
def bike_rack():
    P = Piece('bike_rack', 'street', size=(2.0, .1, .8))
    P.box('galv', (-1.0, -.03, 0), (1.0, .03, .03), c=.006)
    for x in (-.75, 0, .75):
        r = .25
        pts = [(x - r, 0, .02)] + [(x - r * math.cos(math.pi * k / 10), 0, .55 + r * math.sin(math.pi * k / 10))
                                    for k in range(11)] + [(x + r, 0, .02)]
        for a, b in zip(pts[:-1], pts[1:]):
            P.tube('galv', a, b, .024, 8, caps=False)
        P.col_box(f'Hoop{x:+.2f}', (x - r - .03, -.03, 0), (x + r + .03, .03, .8), 'metal_heavy')
    return P


@piece('iron_fence_2m', 'street')
def iron_fence():
    """Church-style wrought-iron railing panel, 2 m: blue-stone base kerb, rails, bars with spear finials (one bar
    bent, one missing). Collision: the stone base solid; the railing blocks players only (bullets pass)."""
    L = 2.0
    P = Piece('iron_fence_2m', 'street', size=(L, .3, 1.55))
    P.beam_x('bluestone', 0, L, -.15, .15, 0, .25, c=.02, caps=False)
    for z in (.36, 1.3):
        P.box('iron', (0, -.02, z), (L, .02, z + .04), c=.006)
    n = 16
    for k in range(n):
        x = (k + .5) * L / n
        if k == 11:
            continue
        top = 1.5 if k % 2 == 0 else 1.42
        if k == 5:
            P.tube('iron', (x, 0, .25), (x, 0, .9), .011, 6)
            P.tube('iron', (x, 0, .9), (x + .05, -.18, 1.35), .011, 6)
            continue
        P.tube('iron', (x, 0, .25), (x, 0, top), .011, 6)
        P.lathe('iron', [(.012, top), (.03, top + .02), (.001, top + .1)], (x, 0, 0), 4)
        if k % 2 == 0:
            P.lathe('iron', [(.012, .8), (.025, .82), (.025, .86), (.012, .88)], (x, 0, 0), 6)
    P.col_box('Kerb', (0, -.15, 0), (L, .15, .25), 'concrete')
    P.col_box('Railing', (0, -.03, .25), (L, .03, 1.5), 'metal_heavy', kind='player_clip', walkable=False)
    return P


@piece('iron_fence_post', 'street')
def iron_fence_post():
    P = Piece('iron_fence_post', 'street', size=(.4, .4, 1.9))
    P.box('bluestone', (-.2, -.2, 0), (.2, .2, .3), c=.02)
    P.box('iron', (-.05, -.05, .3), (.05, .05, 1.6), c=.01)
    P.lathe('iron', [(.08, 1.6), (.08, 1.64), (.04, 1.7), (.06, 1.76), (.001, 1.9)], (0, 0, 0), 8)
    P.col_box('Post', (-.2, -.2, 0), (.2, .2, .3), 'concrete')
    P.col_box('Bar', (-.05, -.05, .3), (.05, .05, 1.65), 'metal_heavy')
    return P
