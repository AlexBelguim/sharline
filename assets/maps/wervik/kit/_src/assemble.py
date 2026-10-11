"""Assemble terraced Wervik houses from the facade kit (Blender). Used by build_demo.py and by the future map build.

A house is a spec (see HOUSE below), built in its own HOUSE FRAME (x along the street from its left party line, the
street at -y, z up) under a root empty that can be placed and turned anywhere (yaw 180 for the far side of a
street). Order: ground-floor bays (or one shopfront) -> upper floors of the same total width -> optional corner and
side facade (corner houses) -> cornice + eaves roof, or a front gable + gable-front roof, or a hipped roof (corner)
-> window and door inserts dropped on every wall socket -> chimney, dormer, downpipe, wall lamp, sign -> a closing
shell (back wall, floors, exposed party walls). Skins: the facade skin replaces the 'brick' and 'brick_low' slots
(the low slot takes the skin's damp strip when damp=True), roofs, doors and frames get their families. Finally
world_uv() gives every facade-skin, plinth and roof material world-space metre UVs, so the bond and the tile
courses run on across every piece seam (the kit's piece UVs are only local).

  HOUSE = dict(x0=0.0, width=6.075, storeys=2, skin='red_flemish', damp=False,
               gf=['door', '2w'] | 'shop_front_6', uf=['3w'],          # bays, left to right (widths in BAYS)
               windows=['sash', 'casement', 'sash_broken', 'boarded'], # cycled over window sockets
               door='door_front', top='cornice' | 'gable_pitched' | 'gable_stepped' | 'gable_spout' | 'hip',
               roof='pantile' | 'pantile_moss' | 'slate' | 'slate_moss', door_paint='green', frame=None,
               chimney='left' | 'right', dormer='dormer_pitched', downpipe='right', lamp=False, awning=None,
               sign=False, exposed=['left'] (dressed row-end walls), side=dict(gf=[...], uf=[...]) for a corner)
"""
import math

import bpy
from mathutils import Matrix, Vector

import kit_common as K
import kit_pieces as KP

ROOF_FAM = {'pantile': 'wv_roof_pantile', 'pantile_moss': 'wv_roof_pantile_moss', 'slate': 'wv_roof_slate',
            'slate_moss': 'wv_roof_slate_moss'}
DOOR_FAM = {'green': 'wv_wood_paint_green', 'oxblood': 'wv_wood_paint_oxblood', 'green_faded': 'wv_wood_paint_green_faded',
            'oxblood_faded': 'wv_wood_paint_oxblood_faded', 'cream': 'wv_wood_paint_cream'}
GF_PIECE = {'1w': 'wall_gf_1w', '2w': 'wall_gf_2w', '3w': 'wall_gf_3w', 'door': 'wall_gf_door',
            'carriage': 'wall_gf_carriage', '1g': 'wall_gf_blank_1g', '2g': 'wall_gf_blank_2g'}
UF_PIECE = {'1w': 'wall_uf_1w', '2w': 'wall_uf_2w', '3w': 'wall_uf_3w', '1g': 'wall_uf_blank_1g',
            '2g': 'wall_uf_blank_2g'}
SHOP_W = {'shop_front_4': 6 * K.G, 'shop_front_4_broken': 6 * K.G, 'shop_front_6': 9 * K.G,
          'shop_front_6_shuttered': 9 * K.G}


def tagname(W):
    return {round(6 * K.G, 3): '4', round(9 * K.G, 3): '6'}.get(round(W, 3))


def bay_width(bay):
    return SHOP_W[bay] if bay in SHOP_W else K.BAYS[bay]


class Builder:
    def __init__(self, collection='WV_Demo'):
        self.coll = K.bc.collection(collection)
        self.roots = []
        self.count = {}

    def place(self, name, loc, yaw=0.0, swap=None, piece=None, parent=None, tag=None):
        P = piece or KP.PIECES[name][1]()
        name = name or P.name
        root, meshes, cols = K.realize(P, collection=self.coll)
        root.location = loc
        root.rotation_euler = (0, 0, math.radians(yaw))
        if parent is not None:
            root.parent = parent
        self.count[name] = self.count.get(name, 0) + 1
        root['instance'] = f'{name}#{self.count[name]}'
        if tag:
            root['house'] = tag
        for o in meshes:
            key = o.data.materials[0].get('kit_key')
            if swap and key in swap:
                o.data.materials[0] = K.mat(swap[key])
        self.roots.append(root)
        return root


def local_sockets(root, house_root):
    bpy.context.view_layer.update()
    inv = house_root.matrix_world.inverted()
    out = []
    for o in root.children:
        if o.type == 'EMPTY' and o.name.startswith('WVK_SOCKET_') and 'opening' in o.name:
            M = inv @ o.matrix_world
            out.append((o.get('kind'), M.translation.copy(), math.degrees(M.to_euler().z)))
    return out


def facade_run(B, hr, bays, table, x, y, z, yaw, swap, tag):
    """Place one storey of bays starting at house-frame (x, y, z) running along the facade direction `yaw`."""
    d = Vector((math.cos(math.radians(yaw)), math.sin(math.radians(yaw)), 0))
    socks = []
    p = Vector((x, y, z))
    for bay in bays:
        name = bay if bay in SHOP_W else table[bay]
        r = B.place(name, tuple(p), yaw, swap, parent=hr, tag=tag)
        socks += local_sockets(r, hr)
        p += d * bay_width(bay)
    return socks, p


def house(B, spec, tag, loc=(0, 0, 0), yaw=0.0):
    W = spec['width']
    x0 = spec.get('x0', 0.0)
    hr = bpy.data.objects.new('WV_House_' + tag, None)
    B.coll.objects.link(hr)
    hr.location = Vector(loc) + (Matrix.Rotation(math.radians(yaw), 3, 'Z') @ Vector((x0, 0, 0)))
    hr.rotation_euler = (0, 0, math.radians(yaw))
    hr['house'] = tag
    hr['spec'] = repr(spec)
    skin = K.SKINS[spec.get('skin', 'red_flemish')]
    swap = {'brick': skin, 'brick_low': K.DAMP.get(skin, skin) if spec.get('damp') else skin,
            'roof': ROOF_FAM[spec.get('roof', 'pantile')], 'door': DOOR_FAM[spec.get('door_paint', 'green')]}
    if spec.get('roof', 'pantile').startswith('slate'):
        swap['ridge'] = 'zinc'
    if spec.get('frame'):
        swap['frame'] = DOOR_FAM[spec['frame']]
    windows = spec.get('windows', ['sash'])
    side = spec.get('side')
    Ws = sum(bay_width(b) for b in side['gf']) if side else 0.0
    D = spec.get('depth', (K.G + Ws) if side else K.HOUSE_D)
    socks = []
    gf = spec['gf']
    if isinstance(gf, str):
        gf = [gf]
    s, _ = facade_run(B, hr, gf, GF_PIECE, 0, 0, 0, 0, swap, tag)
    socks += s
    if spec.get('awning'):
        B.place(spec['awning'], (0, 0, 0), 0, swap, parent=hr, tag=tag)
    z = K.GF_H
    for k in range(spec['storeys'] - 1):
        s, _ = facade_run(B, hr, spec['uf'], UF_PIECE, 0, 0, z, 0, swap, tag)
        socks += s
        z += K.UF_H
    top = z
    if side:  # corner pieces, then the side facade facing +X
        zz = 0.0
        for k in range(spec['storeys']):
            B.place('corner_gf' if k == 0 else 'corner_uf', (W, 0, zz), 0, swap, parent=hr, tag=tag)
            bays = side['gf'] if k == 0 else side['uf']
            s, _ = facade_run(B, hr, bays, GF_PIECE if k == 0 else UF_PIECE, W + K.G, K.G, zz, 90, swap, tag)
            socks += s
            zz += K.GF_H if k == 0 else K.UF_H
        if side.get('awning'):
            B.place(side['awning'], (W + K.G, K.G, 0), 90, swap, parent=hr, tag=tag)
    wi = 0
    for kind, p, yw in socks:
        if kind == 'win':
            w = windows[wi % len(windows)]
            wi += 1
            B.place(w if w.startswith('win_') else 'win_' + w, tuple(p), yw, swap, parent=hr, tag=tag)
        elif kind == 'door':
            B.place(spec.get('door', 'door_front'), tuple(p), yw, swap, parent=hr, tag=tag)
        elif kind == 'carriage':
            B.place(spec.get('carriage', 'door_carriage'), tuple(p), yw, swap, parent=hr, tag=tag)
    style = spec.get('top', 'cornice')
    Wt = W + (K.G if side else 0.0)
    if style in ('cornice', 'hip'):
        # corner houses: the front cornice runs on past the corner over the side cornice's projection, and the
        # side cornice starts behind it (no overlapping volumes, so no coplanar faces)
        B.place(None, (0, 0, top), 0, swap, piece=KP.cornice(f'cornice_{tag}', Wt + (.48 if side else 0)),
                parent=hr, tag=tag)
        if side:
            B.place(None, (Wt, K.WALL_T, top), 90, swap, piece=KP.cornice(f'cornice_side_{tag}', D - K.WALL_T),
                    parent=hr, tag=tag)
        if style == 'hip':
            B.place(None, (0, 0, top + .6), 0, swap, piece=hip_roof(f'roof_hip_{tag}', Wt, D), parent=hr, tag=tag)
        else:
            B.place(f'roof_eaves_{tagname(W)}', (0, 0, top + .6), 0, swap, parent=hr, tag=tag)
        ridge = top + .6 + D / 2
        if spec.get('dormer'):
            B.place(spec['dormer'], (spec.get('dormer_x', W / 2), 1.3, top + .6 + 1.3), 0, swap, parent=hr, tag=tag)
    else:
        B.place(f'{style}_{tagname(W)}', (0, 0, top), 0, swap, parent=hr, tag=tag)
        B.place(f'roof_gablefront_{tagname(W)}', (0, 0, top), 0, swap, parent=hr, tag=tag)
        ridge = top + W / 2
    if spec.get('chimney'):
        left = spec['chimney'] == 'left'
        if style in ('cornice', 'hip'):
            B.place('chimney_stack', (.6 if left else W - .6, D / 2, ridge - 1.0), 0, swap, parent=hr, tag=tag)
        else:
            B.place('chimney_stack', (.5 if left else W - .5, 5.5, top + .5 - .55), 0, swap, parent=hr, tag=tag)
    if spec.get('downpipe'):
        dx = .12 if spec['downpipe'] == 'left' else W - .12
        B.place('downpipe_shoe', (dx, 0, 0), 0, swap, parent=hr, tag=tag)
        zz = .3
        while zz < top - .6:
            B.place('downpipe_3m', (dx, 0, zz), 0, swap, parent=hr, tag=tag)
            zz += 3.0
        B.place('downpipe_hopper', (dx, 0, min(zz, top - .2)), 0, swap, parent=hr, tag=tag)
    if spec.get('lamp'):
        B.place('lamp_wall', (spec.get('lamp_x', W / 2), 0, 3.05), 0, swap, parent=hr, tag=tag)
    if spec.get('sign'):
        B.place('shop_sign_projecting', (spec.get('sign_x', .45), 0, K.GF_H + .55), 0, swap, parent=hr, tag=tag)
    B.place(None, (0, 0, 0), 0, swap, piece=shell(f'shell_{tag}', Wt, D, top, style, spec), parent=hr, tag=tag)
    # party / end walls: plain where a neighbour stands, dressed where the row ends (spec 'exposed')
    L = D + K.WALL_T
    if style in ('cornice', 'hip'):
        def ztop(y):
            return top + .6 - .27 + min(y, D - y)
        brk = [D / 2]
    else:
        def ztop(y):
            return top
        brk = []
    eswap = dict(swap)
    if skin in ('wv_render_smooth', 'wv_render_spalled'):
        eswap['brick'] = eswap['brick_low'] = 'wv_brick_red_stretcher'
    rng = __import__('random').Random(len(tag) * 7 + int(W * 10))
    for sd in ('left', 'right'):
        if sd == 'right' and side:
            continue
        exposed = sd in spec.get('exposed', [])
        if sd == 'left':
            P = end_wall(f'end_{tag}_L', L, lambda x: ztop(L - x), [L - b for b in brk], top, spec['storeys'],
                         exposed, rng)
            B.place(None, (0, L, 0), -90, eswap if exposed else swap, piece=P, parent=hr, tag=tag)
        else:
            P = end_wall(f'end_{tag}_R', L, ztop, brk, top, spec['storeys'], exposed, rng)
            B.place(None, (Wt, 0, 0), 90, eswap if exposed else swap, piece=P, parent=hr, tag=tag)
    return hr, top


def YZ_RIGHT(x):
    """Wall frame for a party wall facing +X at x: local x -> +Y, local y (into the wall) -> -X."""
    return Matrix(((0, -1, 0, x), (1, 0, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1)))


def YZ_LEFT(x):
    """Party wall facing -X at x: local x -> -Y, local y -> +X (give the outline as (-y, z), increasing)."""
    return Matrix(((0, 1, 0, x), (-1, 0, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1)))


def shell(name, W, D, top, style, spec):
    """Back wall with dark window holes, floors and ceilings. Slabs stop short of every wall plane: a face lying on
    another face (a slab end on a party wall, a wall end on a facade) self-shadows in Cycles and z-fights in game."""
    P = K.Piece(name, 'shell')
    holes = []
    n = max(1, round(W / 2.025))
    for k in range(n):
        xc = W / n * (k + .5)
        holes.append((xc - .5, xc + .5, 1.0, 2.6))
        for s in range(spec['storeys'] - 1):
            zb = K.GF_H + s * K.UF_H
            holes.append((xc - .5, xc + .5, zb + .9, zb + 2.6))
    Mb = Matrix(((-1, 0, 0, W), (0, -1, 0, D + K.WALL_T), (0, 0, 1, 0), (0, 0, 0, 1)))  # outer face toward +Y
    P.wall('brick', 0, W, 0, top, holes, back='interior', reveal='brick', ends=False, top=True, M=Mb)
    for h in holes:
        P.box('interior', (W - h[1], D + .08, h[2]), (W - h[0], D + .12, h[3]))
    zf = 0.0
    a, b = K.WALL_T + .01, W - K.WALL_T - .01
    for s in range(spec['storeys']):
        hgt = K.GF_H if s == 0 else K.UF_H
        P.box('interior', (a, K.WALL_T + .01, zf + .005), (b, D - .01, zf + .025))
        P.box('interior', (a, K.WALL_T + .01, zf + hgt - .15), (b, D - .01, zf + hgt - .005))
        zf += hgt
    P.col_box('Back', (0, D, 0), (W, D + K.WALL_T, top), 'brick')
    return P


def end_wall(name, L, top_fn, breaks, top, storeys, exposed, rng):
    """A party / end wall in its own facade frame (x along the wall from the corner seen on the left, y = 0 on the
    outer face, z up), length L, top following top_fn(x). Exposed row ends get small windows (one boarded), a ghost
    sign (faded painted-brick panels and a band, no lettering), iron wall anchors and the damp strip slot; no end
    caps, so nothing lies on the facade or back-wall planes."""
    P = K.Piece(name, 'shell')
    xs = sorted({0.0, L, *[x for x in breaks if 0 < x < L]})
    tl = [(x, top_fn(x)) for x in xs]
    holes, wins = [], []
    if exposed:
        for k in range(storeys):
            z0 = 1.2 if k == 0 else K.GF_H + (k - 1) * K.UF_H + 1.0
            for f in ((.8,) if k == 0 else (.14, .8)):
                xc = L * f
                if z0 + .9 < top_fn(xc) - .3:
                    holes.append((xc - .3, xc + .3, z0, z0 + .9))
                    wins.append((xc, z0, 'boarded' if (k + int(f * 10)) % 3 == 0 else rng.choice(['glass', 'broken'])))
    P.wall_profile('brick', tl, 0, holes, back='interior', reveal='brick', ends=False, split_z=1.35,
                   mk_low='brick_low')
    P.beam_x('plinth', 0, L, -.03, K.WALL_T, 0, K.PLINTH - .06, caps=False)
    P.beam_x('bluestone', 0, L, -.05, K.WALL_T, K.PLINTH - .06, K.PLINTH, c=.012, caps=False)
    for xc, z0, st in wins:
        if st == 'boarded':
            KP.attic_window(P, xc, z0, .6, .9, 'broken')
            for k in range(5):
                zb = z0 - .05 + k * .2
                P.box('boards', (xc - .4, -.045, zb), (xc + .4, -.02, zb + .17), c=.004,
                      M=KP.roty(rng.choice([-5, 0, 0, 4]), (xc, -.03, zb + .08)))
        else:
            KP.attic_window(P, xc, z0, .6, .9, st)
        P.box('interior', (xc - .3, .2, z0), (xc + .3, .24, z0 + .9))

    def q(mk, a, b, c, d, y):
        P.poly(mk, [(a, y, c), (b, y, c), (b, y, d), (a, y, d)], outward=((a + b) / 2, 1, (c + d) / 2))
    if exposed and storeys >= 2:
        # ghost sign: a faded painted field on the brick, a band and a thin border (made-up, no lettering)
        x0, x1 = L * .3, L * .66
        z0, z1 = K.GF_H + .35, min(K.GF_H + 2.65, top_fn((x0 + x1) / 2) - .4)
        q('wv_brick_painted_bone_peeling', x0, x1, z0, z1, -.003)
        zm = (z0 + z1) / 2
        q('wv_brick_painted_sage', x0 + .15, x1 - .15, zm - .32, zm + .32, -.005)
        for a, b, c, d in ((x0 + .06, x1 - .06, z1 - .12, z1 - .08), (x0 + .06, x1 - .06, z0 + .08, z0 + .12),
                           (x0 + .06, x0 + .1, z0 + .08, z1 - .08), (x1 - .1, x1 - .06, z0 + .08, z1 - .08)):
            q('wv_brick_painted_white', a, b, c, d, -.005)
    if exposed:
        for k in range(1, storeys):  # iron S wall anchors at each floor
            zf = K.GF_H + (k - 1) * K.UF_H + .1
            for xa in (L * .25, L * .55):
                P.box('iron', (xa - .02, -.03, zf - .3), (xa + .02, -.005, zf + .3), c=.006)
                P.box('iron', (xa - .1, -.03, zf + .26), (xa + .02, -.005, zf + .3), c=.006)
                P.box('iron', (xa - .02, -.03, zf - .3), (xa + .1, -.005, zf - .26), c=.006)
    P.col_box('Wall', (0, 0, 0), (L, K.WALL_T, max(z for _, z in tl)), 'brick')
    return P


def hip_roof(name, W, D, mk='roof', o=.35, t=.18):
    """Half-hipped corner roof at 45 deg: gable end at the left party line, a hip over the corner (right)."""
    P = K.Piece(name, 'roofs')
    h = D / 2
    ym = D / 2
    xr = W - h
    a = [(0, -o, -o), (W + o, -o, -o), (xr, ym, h), (0, ym, h)]
    b = [(0, D + o, -o), (0, ym, h), (xr, ym, h), (W + o, D + o, -o)]
    c = [(W + o, -o, -o), (W + o, D + o, -o), (xr, ym, h)]
    for q, out in ((a, (W / 2, ym, -3)), (b, (W / 2, ym, -3)), (c, (xr - 3, ym, -3))):
        P.poly(mk, q, outward=out)
    dt = t * math.sqrt(2)
    for q in (a, b, c):
        P.poly('interior', [(x, y, z - dt) for x, y, z in q][::-1], outward=(W / 2, ym, h + 9))
    P.poly(mk, [(0, -o, -o), (0, ym, h), (0, D + o, -o)], outward=(5, ym, 0))
    x = 0.0
    while x < xr - 1e-6:
        xe = min(xr, x + .4)
        P.tube('ridge', (x + .005, ym, h - .02), (xe - .005, ym, h - .02), .11, 8)
        x = xe
    for cy in (-o, D + o):
        P.tube('ridge', (W + o, cy, -o + .02), (xr, ym, h - .02), .09, 8)
    P.col_prism('Roof', [(0, -o), (ym, h), (D + o, -o)], 0, W, 'cladding',
                M=Matrix(((0, 1, 0, 0), (1, 0, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1))), walkable=False)
    return P


def world_uv(objs):
    """Metre box-projected UVs in WORLD space for every world_uv material, and slope UVs for roof skins (U along
    the eaves, V up the slope), so the bond and the tile courses run on across every piece seam."""
    bpy.context.view_layer.update()
    for o in objs:
        if o.type != 'MESH' or not o.data.materials:
            continue
        m = o.data.materials[0]
        if not m.get('world_uv') and not m.get('skin_roof'):
            continue
        rep = m.get('repeat_m', 1.0)
        mw = o.matrix_world
        R = mw.to_3x3()
        me = o.data
        uv = me.uv_layers[0]
        roof = bool(m.get('skin_roof'))
        for poly in me.polygons:
            n = (R @ poly.normal).normalized()
            pts = [mw @ me.vertices[me.loops[li].vertex_index].co for li in poly.loop_indices]
            if roof:
                if not (.2 < n.z < .95):
                    continue
                up = (Vector((0, 0, 1)) - n * n.z).normalized()
                along = up.cross(n).normalized()
                for li, p in zip(poly.loop_indices, pts):
                    uv.data[li].uv = (p.dot(along) / rep, p.dot(up) / rep)
                continue
            for li, (u, v) in zip(poly.loop_indices, K.box_uv(pts, n, rep)):
                uv.data[li].uv = (u, v)
