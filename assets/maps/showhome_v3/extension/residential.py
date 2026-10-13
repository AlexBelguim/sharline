"""The three homes across the street from the showroom: finished houses, contiguous plots, real trees and
gardens that differ. Design frame: metres, X east, Y north, Z up.

build_homes(root, M) clones the three source houses from kit/houses.blend and finishes the former party wall with
the same facade as the house's own gable end (cladding panels, trims, a side door and windows, cut through the
wall and its collision). The other functions return data the builder turns into ground, placements and foliage.

Nothing here writes files; build_extension.py calls these and owns the export.
"""
import json
import math
import random
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

import common as C
import ext_common as E

HERE = Path(__file__).resolve().parent
KIT = HERE.parent / 'kit'

HOME_SPECS = [('home_west', 'sage_south', (344, 700, 0), (352.5, 639, 0)),
              ('home_middle', 'clay_south', (370, 700, 0), (387.5, 639, 0)),
              ('home_east', 'sage_south', (396, 700, 0), (352.5, 639, 0))]
# Contiguous plots: neighbours share one boundary, so no strip runs between gardens.
PLOTS = [[331, 684, 357, 728], [357, 684, 383, 728], [383, 684, 409, 728]]
FOOTPRINTS = [[x - 6.15, y - 8.15, x + 6.15, y + 2.15] for _, _, (x, y, z), _ in HOME_SPECS]
DRIVEWAYS = [[351.9, 681, 355.3, 712], [377.7, 681, 381.1, 712], [403.9, 681, 407.3, 712]]
BACK_LANE = [331, 728, 409, 735]
HOUSE_Y = 697.0          # footprint centre (front wall 691.85, back wall 702.15)
HALF = 6.15              # half the footprint width along X
DEPTH_HALF = 5.15        # half the footprint depth along Y
WALL = .30


def gable_sign(sid):
    """+1 when the house's own (finished) gable end is on its east side, -1 on its west side."""
    return 1 if sid.startswith('clay') else -1


# ------------------------------------------------------------------------------------------------ houses
def _faces_where(ob, test):
    mw = ob.matrix_world
    rot = mw.to_3x3()
    out = []
    for p in ob.data.polygons:
        c = mw @ p.center
        n = (rot @ p.normal).normalized()
        if test(c, n):
            out.append(p.index)
    return out


def _copy_faces(ob, indices, name, matrix=None, flip=False):
    """New object holding only the given faces of ob (materials, UVs and colour attributes kept)."""
    me = ob.data.copy()
    new = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(new)
    new.matrix_world = ob.matrix_world.copy()
    keep = set(indices)
    bm = bmesh.new()
    bm.from_mesh(me)
    bm.faces.ensure_lookup_table()
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.index not in keep], context='FACES')
    loose = [v for v in bm.verts if not v.link_faces]
    if loose:
        bmesh.ops.delete(bm, geom=loose, context='VERTS')
    if matrix is not None:
        bmesh.ops.transform(bm, matrix=ob.matrix_world.inverted() @ matrix @ ob.matrix_world, verts=bm.verts)
    if flip:
        bmesh.ops.reverse_faces(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    me.update()
    return new


def _strip_copy(ob, cut_x, g, cx, keep, name, matrix):
    """New object: ob's faces beyond the plane x = cut_x on the gable side (g * (x - cx) > g * (cut_x - cx)), cut
    exactly at that plane, filtered by keep(centre, normal), then transformed by `matrix` (a mirror) and flipped.
    None when nothing is left."""
    me = ob.data.copy()
    new = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(new)
    new.matrix_world = ob.matrix_world.copy()
    mw = new.matrix_world
    inv = mw.inverted()
    rot = mw.to_3x3()
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=inv @ Vector((cut_x, 0, 0)),
                           plane_no=(inv.to_3x3() @ Vector((1, 0, 0))).normalized(), dist=1e-5)
    limit = g * (cut_x - cx) + 1e-4
    doomed = []
    for f in bm.faces:
        c = mw @ f.calc_center_median()
        if not (g * (c.x - cx) > limit and keep(c, (rot @ f.normal).normalized())):
            doomed.append(f)
    bmesh.ops.delete(bm, geom=doomed, context='FACES')
    loose = [v for v in bm.verts if not v.link_faces]
    if loose:
        bmesh.ops.delete(bm, geom=loose, context='VERTS')
    if not bm.faces:
        bm.free()
        bpy.data.objects.remove(new, do_unlink=True)
        return None
    bmesh.ops.transform(bm, matrix=inv @ matrix @ mw, verts=bm.verts)
    bmesh.ops.reverse_faces(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    me.update()
    return new


def _delete_faces(ob, indices):
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bm.faces.ensure_lookup_table()
    bmesh.ops.delete(bm, geom=[bm.faces[i] for i in indices], context='FACES')
    loose = [v for v in bm.verts if not v.link_faces]
    if loose:
        bmesh.ops.delete(bm, geom=loose, context='VERTS')
    bm.to_mesh(ob.data)
    bm.free()
    ob.data.update()


def _cut_opening(ob, x_lo, x_hi, rect):
    """Remove every face of ob inside the wall slab x_lo..x_hi and the (y0, z0, y1, z1) rectangle, after
    bisecting the slab's faces on the rectangle's edges (printed beads run the whole wall length)."""
    y0, z0, y1, z1 = rect
    mw = ob.matrix_world
    inv = mw.inverted()
    rot = inv.to_3x3()
    bm = bmesh.new()
    bm.from_mesh(ob.data)

    def in_slab(f):
        ws = [mw @ v.co for v in f.verts]
        cx = sum(w.x for w in ws) / len(ws)
        return (x_lo - .02 <= cx <= x_hi + .02 and min(w.y for w in ws) < y1 and max(w.y for w in ws) > y0
                and min(w.z for w in ws) < z1 and max(w.z for w in ws) > z0)

    for point, normal in (((0, y0, 0), (0, 1, 0)), ((0, y1, 0), (0, 1, 0)), ((0, 0, z0), (0, 0, 1)), ((0, 0, z1), (0, 0, 1))):
        faces = [f for f in bm.faces if in_slab(f)]
        if not faces:
            continue
        geom = list({v for f in faces for v in f.verts}) + list({e for f in faces for e in f.edges}) + faces
        bmesh.ops.bisect_plane(bm, geom=geom, plane_co=inv @ Vector(point), plane_no=(rot @ Vector(normal)).normalized(),
                               dist=1e-5)
    doomed = []
    for f in bm.faces:
        c = mw @ f.calc_center_median()
        if x_lo - .02 <= c.x <= x_hi + .02 and y0 + 1e-4 < c.y < y1 - 1e-4 and z0 + 1e-4 < c.z < z1 - 1e-4:
            doomed.append(f)
    bmesh.ops.delete(bm, geom=doomed, context='FACES')
    loose = [v for v in bm.verts if not v.link_faces]
    if loose:
        bmesh.ops.delete(bm, geom=loose, context='VERTS')
    bm.to_mesh(ob.data)
    bm.free()
    ob.data.update()
    return len(doomed)


def wall_openings(rows, axis, plane, span, levels=((0, 3.2), (3.2, 6.2)), thickness=WALL, step=.05):
    """Gaps in the convex wall pieces of one outer wall: axis 'x' means the wall lies in a plane x = const.
    Returns (u0, z0, u1, z1) rectangles; u is the wall's horizontal coordinate (y for an x wall)."""
    k = 0 if axis == 'x' else 1
    u = 1 - k
    pieces = [r for r in rows if r['aabb']['min'][k] >= plane - thickness / 2 - .02 and r['aabb']['max'][k] <= plane + thickness / 2 + .02
              and r['aabb']['max'][k] - r['aabb']['min'][k] < thickness + .05]
    openings = []
    for z0, z1 in levels:
        nu = int(round((span[1] - span[0]) / step))
        nz = int(round((z1 - z0) / step))
        free = [[True] * nz for _ in range(nu)]
        for i in range(nu):
            uu = span[0] + (i + .5) * step
            for j in range(nz):
                zz = z0 + (j + .5) * step
                for r in pieces:
                    lo, hi = r['aabb']['min'], r['aabb']['max']
                    if lo[u] - 1e-3 <= uu <= hi[u] + 1e-3 and lo[2] - 1e-3 <= zz <= hi[2] + 1e-3:
                        free[i][j] = False
                        break
        seen = set()
        for i in range(nu):
            for j in range(nz):
                if not free[i][j] or (i, j) in seen:
                    continue
                stack = [(i, j)]
                cells = []
                seen.add((i, j))
                while stack:
                    a, b = stack.pop()
                    cells.append((a, b))
                    for da, db in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        c, d = a + da, b + db
                        if 0 <= c < nu and 0 <= d < nz and free[c][d] and (c, d) not in seen:
                            seen.add((c, d))
                            stack.append((c, d))
                if len(cells) < 6:
                    continue
                a0 = min(c[0] for c in cells)
                a1 = max(c[0] for c in cells) + 1
                b0 = min(c[1] for c in cells)
                b1 = max(c[1] for c in cells) + 1
                openings.append([round(span[0] + a0 * step, 3), round(z0 + b0 * step, 3),
                                 round(span[0] + a1 * step, 3), round(z0 + b1 * step, 3)])
    return openings


def build_homes(root, M):
    """Clone the three source houses and finish every former party wall. Returns the HOMES report rows."""
    with bpy.data.libraries.load(str(KIT / 'houses.blend'), link=False) as (src, dst):
        dst.objects = [n for n in src.objects if 'sage_south' in n or 'clay_south' in n]
    source = [o for o in dst.objects if o]
    E.relink_missing_images()
    for o in source:
        if not o.users_collection:
            bpy.context.scene.collection.objects.link(o)
    bpy.context.view_layer.update()
    report = json.loads((KIT / 'houses_report.json').read_text())
    homes = []
    for hid, sid, centre, old in HOME_SPECS:
        yaw = 90 if sid.startswith('clay') else -90
        T = Matrix.Translation(Vector(centre)) @ Matrix.Rotation(math.radians(yaw), 4, 'Z') @ Matrix.Translation(-Vector(old))
        cloned = []
        for src_ob in source:
            if not (src_ob.get('home') == sid or src_ob.name.startswith('COL_' + sid + '_')):
                continue
            ob = src_ob.copy()
            ob.data = src_ob.data.copy()
            ob.name = ('COL_EXT_' if src_ob.name.startswith('COL_') else 'EXT_') + hid + '_' + src_ob.name
            bpy.context.scene.collection.objects.link(ob)
            mw = src_ob.matrix_world.copy()
            ob.parent = None
            ob.matrix_world = T @ mw
            if ob.type == 'MESH':
                C.apply(ob)
            # The source houses' room lights (core light pass) come along as they are, like the core's homes.
            C.parent_keep(ob, root)
            ob['home'] = hid
            ob['part'] = 'home_' + hid
            cloned.append(ob)
        visuals = [o for o in cloned if not o.name.startswith('COL_') and o.type == 'MESH']
        cols = [o for o in cloned if o.name.startswith('COL_')]
        finish = finish_party_wall(root, hid, sid, centre, visuals, cols, M)
        bounds = C.bc.world_bounds(visuals)
        doors = [dict(o, home=hid) for o in report['openings'] if o['home'] == sid]
        homes.append(dict(id=hid, source_home=sid, centre=list(centre), front='-Y',
                          source='existing v3 houses.blend meshes and closed collision; party wall finished as a '
                                 'second gable facade', bounds=[list(v) for v in bounds], openings=doors,
                          party_wall=finish, plot=PLOTS[len(homes)], plot_size_m=[26, 44], attached_garage=False,
                          source_rotation_deg=yaw, added_gable=finish['gable']))
    for o in source:
        bpy.data.objects.remove(o, do_unlink=True)
    return homes


def finish_party_wall(root, hid, sid, centre, visuals, cols, M):
    cx = centre[0]
    g = gable_sign(sid)
    party_plane = cx - g * HALF + g * WALL / 2          # wall centre line on the party side
    gable_plane = cx + g * HALF - g * WALL / 2
    mirror = Matrix.Translation((2 * cx, 0, 0)) @ Matrix.Scale(-1, 4, (1, 0, 0))

    def on_gable(c):
        return g * (c.x - cx) >= HALF - WALL - .01 and abs(c.y - HOUSE_Y) < 4.85

    def on_party(c):
        return -g * (c.x - cx) >= HALF - WALL - .01 and abs(c.y - HOUSE_Y) < 4.85

    # 1. Openings of the gable wall, from its own collision pieces, mirror onto the party wall.
    bpy.context.view_layer.update()
    rows = C.collision_rows(cols)
    span = (HOUSE_Y - 5.15, HOUSE_Y + 5.15)
    openings = wall_openings(rows, 'x', gable_plane, span)
    party_lo, party_hi = party_plane - WALL / 2, party_plane + WALL / 2
    # The core builds each home's half of a shared party wall (0.15 m). Standing alone, that half is thickened
    # outward to a full outer wall (its printed outer face moves out, the ends and tops stretch with it), so the
    # mirrored gable facade, reveals and collision sit on it exactly as on the real gable.
    thickened = 0.0
    halves = [r for r in rows if r['name'].endswith('_PartyWall')]
    if halves:
        lo, hi = halves[0]['aabb']['min'], halves[0]['aabb']['max']
        t = hi[0] - lo[0]
        if t < WALL - .05:
            outer = hi[0] if g < 0 else lo[0]
            for ob in visuals:
                if '_Shell_printed' not in ob.name:
                    continue
                for v in ob.data.vertices:
                    if abs(v.co.x - outer) < .004 and abs(v.co.y - HOUSE_Y) < 5.3:
                        v.co.x += -g * (WALL - t)
                ob.data.update()
            thickened = round(WALL - t, 3)
    kitchen = []
    for ob in visuals:
        if 'Kitchen_' not in ob.name:
            continue
        lo, hi = C.bc.world_bounds([ob])
        if min(abs(lo[0] - party_plane), abs(hi[0] - party_plane)) < 1.0:
            kitchen.append((lo, hi))
    # The core's furnished rooms come first: a mirrored window that would open behind the kitchen run or behind
    # any of the core's furniture standing at the party wall (taller than the sill, within 0.9 m) stays closed.
    catalog = {r['id']: r for r in json.loads((KIT.parents[2] / 'props' / 'catalog.json').read_text(encoding='utf8'))['props']}
    for r in furniture_rows():
        if r['home'] != hid or r['prop_id'] not in catalog:
            continue
        lo, hi = footprint(catalog, r['prop_id'], r['position'], r['yaw_deg'])
        near = min(abs(lo[0] - party_plane), abs(hi[0] - party_plane))
        if near < .9 + WALL / 2:
            kitchen.append((lo, hi))
    boarded = [o for o in openings
               if any(lo[1] < o[2] - .05 and hi[1] > o[0] + .05 and lo[2] < o[3] and hi[2] > o[1] + .02
                      for lo, hi in kitchen)]
    # 2. Party-side faces that the mirrored facade replaces: the flat panel backing and the plain gable prism.
    removed = 0
    for ob in visuals:
        part = ob.name.split('_SH3_')[-1] if '_SH3_' in ob.name else ob.name
        if 'Shell_clad' in part:
            idx = _faces_where(ob, lambda c, n: on_party(c) and abs(n.x) > .9 and n.x * -g > 0)
            _delete_faces(ob, idx)
            removed += len(idx)
    # 3. Mirror the gable facade layer: panels, backing, trims, frames, door leaves and the reveal faces. Near the
    # corners (the last 0.3 m) only what lies on the gable plane itself is taken: the printed corner's gable side and
    # its 5 cm round. Without them the second gable stopped 0.3 m short of both corners and the corners were open
    # slits through the house (playtest 2026-10-13, estate homes).
    def on_corner(c):
        return g * (c.x - cx) >= HALF - .056 and 4.85 <= abs(c.y - HOUSE_Y) <= DEPTH_HALF + .01

    mirrored = []
    for ob in visuals:
        part = ob.name.split('_SH3_')[-1] if '_SH3_' in ob.name else ob.name
        tail = ob.name.split('SH3_' + sid + '_')[-1]          # Roof_roof, Trim_trim, Shell_printed, ...
        if tail.startswith(('Roof_', 'Solar_')):
            continue                                          # the roof's party end: step 3b
        if part.startswith('Shell_printed') or part.startswith('Interior_'):
            # Only the faces lining an opening (its reveals), never the wall faces themselves.
            def test(c, n, ops=openings):
                if not on_gable(c) or abs(n.x) > .5:
                    return False
                return any(o[0] - .03 <= c.y <= o[2] + .03 and o[1] - .03 <= c.z <= o[3] + .03 for o in ops)
        else:
            def test(c, n):
                return (on_gable(c) or on_corner(c)) and not (abs(n.x) > .9 and n.x * g < 0)
        idx = _faces_where(ob, test)
        if not idx:
            continue
        new = _copy_faces(ob, idx, 'EXT_' + hid + '_PartyFacade_' + part, mirror, flip=True)
        C.parent_keep(new, root)
        new['home'] = hid
        new['part'] = 'home_' + hid
        new['source'] = 'mirrored from the same house gable end'
        mirrored.append(new.name)
    # 3b. The roof's party end. The core's roof stops at the party line, so standing alone it ended 0.4 m short of the
    # mirrored barge board (an open slab edge, an open gap above the gable, no gutter end). The gable end's overhang
    # strip beyond the party line's mirror - shingles, ridge cap, eave soffits, fascia, gutters - is cut off at that
    # line and mirrored onto the party end, and the roof slabs' collision gets the same strip.
    cut_x = cx + g * (HALF - WALL / 2)
    for ob in visuals:
        tail = ob.name.split('SH3_' + sid + '_')[-1]
        if tail.startswith('Roof_'):
            keep = lambda c, n: True
        elif tail.startswith('Trim_'):
            keep = lambda c, n: abs(c.y - HOUSE_Y) >= 4.85     # the eaves; the verge trims came with step 3
        else:
            continue
        new = _strip_copy(ob, cut_x, g, cx, keep, 'EXT_' + hid + '_PartyRoof_' + tail, mirror)
        if new is None:
            continue
        C.parent_keep(new, root)
        new['home'] = hid
        new['part'] = 'home_' + hid
        new['source'] = 'the gable end roof overhang, mirrored onto the party end'
        mirrored.append(new.name)
    for r in [r for r in rows if '_Roof_' in r['name']]:
        end = [v for v in r['vertices'] if g * (v[0] - cx) > HALF + .1]          # the verge end's cross-section
        if len(end) < 3:
            continue
        verts = [tuple(mirror @ Vector(v)) for v in end] + [tuple(mirror @ Vector((cut_x, v[1], v[2]))) for v in end]
        co = E.hull_collision('EXT_' + hid + '_PartyRoof_Overhang' + r['name'].split('_')[-1], verts, r['phys'], root,
                              walkable=False)
        co['home'] = hid
        cols.append(co)
    # 4. Cut the openings through the party wall's own faces (outer printed face, core, inner plaster); the ones
    # behind the fitted kitchen stay solid and get a weathered board over the mirrored frame outside.
    cut = 0
    party_openings = [[o[0], o[1], o[2], o[3]] for o in openings if o not in boarded]
    board_mat = E.tm('BoardedWindow', 'wood_thin', 'ext_wood_weathered', (.95, .9, .85))
    out_x = cx - g * (HALF + .09)
    for k, o in enumerate(boarded):
        a, b = sorted((out_x, out_x - g * .03))
        ob = E.box('EXT_' + hid + '_BoardedWindow_%d' % k, (a, o[0] - .08, o[1] - .08), (b, o[2] + .08, o[3] + .08),
                   board_mat, root, bevel=.006)
        ob['home'] = hid
        ob['part'] = 'home_' + hid
        co = E.hull_collision('EXT_' + hid + '_PartyWall_Fill%d' % k,
                              [(x, y, z) for x in (party_lo, party_hi) for y in (o[0], o[2]) for z in (o[1], o[3])],
                              'concrete', root, walkable=False)
        co['home'] = hid
    for ob in visuals:
        for o in party_openings:
            cut += _cut_opening(ob, party_lo, party_hi, (o[0], o[1], o[2], o[3]))
    # 5. Collision: the solid party pieces are replaced by the mirrored gable pieces (the same gaps).
    by_name = {r['name']: r for r in rows}

    def in_wall(r, plane):
        lo, hi = r['aabb']['min'], r['aabb']['max']
        return (hi[0] - lo[0] < WALL + .05 and lo[0] >= plane - WALL / 2 - .02 and hi[0] <= plane + WALL / 2 + .02
                and hi[2] <= 6.25 and 'GROUND' not in r['name'])

    doomed = [n for n, r in by_name.items() if in_wall(r, party_plane)]
    copies = [r for r in rows if in_wall(r, gable_plane)]
    for co in [o for o in cols if o.name in doomed]:
        cols.remove(co)
        bpy.data.objects.remove(co, do_unlink=True)
    for r in copies:
        verts = [tuple(mirror @ Vector(v)) for v in r['vertices']]
        new = E.hull_collision('EXT_' + hid + '_PartyWall_' + r['name'].split('_')[-1], verts, r['phys'], root)
        new['home'] = hid
        cols.append(new)
    # 6. The gable triangle above: mirrored cladding replaces the plain prism; its collision stays.
    gable = None
    for ob in list(visuals):
        if ob.name.endswith('ClosedGable'):
            bpy.data.objects.remove(ob, do_unlink=True)
            visuals.remove(ob)
    closed = [o for o in cols if 'ExposedGable' in o.name]
    loft = [o for o in cols if o.name.endswith('_PartyGable_Loft')]
    if loft and not closed:
        # The core's loft gable half stays as the collision behind the mirrored gable cladding, and the gable's own
        # 0.30 m loft wall, mirrored, fills the 15 cm the wall was thickened by: the cladding looked closed out there
        # but bullets went into a slot behind it (check_shell_leaks.py, 2026-10-13).
        r = C.collision_rows([loft[0]])[0]
        gable = dict(collision=loft[0].name, visual='mirrored gable cladding',
                     thickness_m=round(r['aabb']['max'][0] - r['aabb']['min'][0], 3))
        own = [row for row in rows if row['name'].endswith('_Gable_Loft') and not row['name'].endswith('_PartyGable_Loft')]
        if own:
            verts = [tuple(mirror @ Vector(v)) for v in own[0]['vertices']]
            co = E.hull_collision('EXT_' + hid + '_PartyGable_Mirrored', verts, own[0]['phys'], root, walkable=False)
            co['home'] = hid
            cols.append(co)
            gable.update(collision=[loft[0].name, co.name], thickness_m=WALL)
    if closed:
        r = C.collision_rows([closed[0]])[0]
        verts = [tuple(mirror @ Vector(v)) for v in r['vertices']]
        co = E.hull_collision('EXT_' + hid + '_ClosedGable', verts, 'cladding', root, walkable=False)
        gable = dict(collision=co.name, visual='mirrored gable cladding', thickness_m=.30, vertices=verts)
    return dict(openings=[dict(rect_yz=o, plane_x=round(party_plane, 3)) for o in party_openings],
                boarded_behind_kitchen=[dict(rect_yz=o, plane_x=round(party_plane, 3)) for o in boarded],
                thickened_outward_m=thickened,
                mirrored_objects=mirrored, replaced_backing_faces=removed, cut_faces=cut, gable=gable)


# ------------------------------------------------------------------------------------------------ trees
SPECIES = {
    # trunk height to the fork, total height, crown radius, lump count, lump size range, limbs
    'broad': dict(fork=2.6, height=8.2, radius=3.3, lumps=11, size=(1.7, 2.6), limbs=4, trunk_r=.26),
    'fruit': dict(fork=1.35, height=4.6, radius=2.4, lumps=8, size=(1.2, 1.9), limbs=4, trunk_r=.15),
    'columnar': dict(fork=1.9, height=9.0, radius=1.45, lumps=7, size=(1.2, 1.8), limbs=3, trunk_r=.16),
}


def tree(root, name, x, y, species, seed, bark, FOL, scale=1.0, tint='sage_tree'):
    """Bent tapering trunk and limbs (bark texture) carrying a cloud of overlapping foliage lumps.

    Each lump is a FOL_tree volume; the game grows its painted leaf cards on it, so the crown reads as a rounded,
    lumpy cumulus. The lumps sit at the limb tips, the limbs end inside them. The trunk gets wood_thick collision up to
    the fork; the canopy lumps get thin foliage volumes (bullets only)."""
    s = SPECIES[species]
    rng = random.Random(seed)
    fork = s['fork'] * scale
    top = s['height'] * scale
    R = s['radius'] * scale
    base = Vector((x, y, 0))
    lean = Vector((rng.uniform(-.25, .25), rng.uniform(-.25, .25), 0)) * scale
    trunk_pts = [base + Vector((0, 0, -.05)), base + Vector((0, 0, fork * .45)) + lean * .3,
                 base + Vector((0, 0, fork)) + lean]
    tr = s['trunk_r'] * scale
    parts = [E.tapered(name + '_Trunk', trunk_pts, [tr * 1.35, tr * 1.02, tr * .85], bark, root)]
    crown_c = base + lean + Vector((0, 0, fork + (top - fork) * .55))
    lumps = []
    if species == 'columnar':
        leader = [trunk_pts[-1], trunk_pts[-1] + Vector((0, 0, (top - fork) * .5)) + lean * .2,
                  base + lean * 1.2 + Vector((0, 0, top - .6 * scale))]
        parts.append(E.tapered(name + '_Leader', leader, [tr * .85, tr * .6, tr * .25], bark, root))
        for k in range(s['lumps']):
            t = k / (s['lumps'] - 1)
            z = fork + .9 * scale + t * (top - fork - 1.6 * scale)
            r = R * (1 - .45 * abs(t - .35) / .65)
            a = rng.uniform(0, 2 * math.pi)
            off = Vector((math.cos(a), math.sin(a), 0)) * r * .45
            c = base + lean * (z / top) + off + Vector((0, 0, z))
            lumps.append((c, rng.uniform(*s['size']) * scale * (1.1 - .35 * t)))
            if k % 2 == 0:
                start = base + lean * (z / top) + Vector((0, 0, z - .5 * scale))
                parts.append(E.tapered(name + '_Branch', [start, (start + c) / 2 + Vector((0, 0, .15)), c],
                                       [tr * .35, tr * .22, tr * .1], bark, root, sides=5))
    else:
        for k in range(s['limbs']):
            a = 2 * math.pi * (k + rng.uniform(-.2, .2)) / s['limbs']
            d = Vector((math.cos(a), math.sin(a), 0))
            reach = R * rng.uniform(.62, .8)
            rise = (top - fork) * rng.uniform(.45, .62)
            p0 = trunk_pts[-1]
            p1 = p0 + d * reach * .4 + Vector((0, 0, rise * .55))
            p2 = p0 + d * reach + Vector((0, 0, rise))
            parts.append(E.tapered(name + '_Limb', [p0, p1, p2], [tr * .7, tr * .45, tr * .18], bark, root, sides=6))
            lumps.append((p2 + Vector((0, 0, .25 * scale)), rng.uniform(*s['size']) * scale))
            # A side branch per limb, off its middle.
            b = Vector((math.cos(a + 1.1), math.sin(a + 1.1), 0))
            q0 = p1
            q1 = p1 + b * reach * .45 + Vector((0, 0, rise * .35))
            parts.append(E.tapered(name + '_Branch', [q0, (q0 + q1) / 2 + Vector((0, 0, .1)), q1],
                                   [tr * .32, tr * .2, tr * .08], bark, root, sides=5))
            lumps.append((q1 + Vector((0, 0, .2 * scale)), rng.uniform(*s['size']) * scale * .85))
        # The crown's core and top, so the cloud has no hole in the middle.
        lumps.append((crown_c + Vector((0, 0, .1 * scale)), s['size'][1] * scale * 1.15))
        lumps.append((crown_c + Vector((rng.uniform(-.3, .3), rng.uniform(-.3, .3), (top - fork) * .32)), s['size'][1] * scale))
        while len(lumps) < s['lumps']:
            a = rng.uniform(0, 2 * math.pi)
            c = crown_c + Vector((math.cos(a), math.sin(a), 0)) * R * rng.uniform(.35, .6) + Vector((0, 0, rng.uniform(-.3, .9) * scale))
            lumps.append((c, rng.uniform(*s['size']) * scale))
    trunk = E.join(parts, 'EXT_Tree_' + name)
    trunk['part'] = 'foliage/tree_wood'
    trunk['species'] = species
    C.col_box('EXT_TreeTrunk_' + name, (x - tr, y - tr, 0), (x + tr, y + tr, fork * .92), 'wood_thick', walkable=False, parent=root)
    proxy = bpy.data.materials.get('M_V3_ExtensionTreeCanopy')
    if proxy is None:
        proxy = E.plain('TreeCanopyProxy', 'foliage_thin', (.18, .24, .095), rough=.95)
        proxy.name = 'M_V3_ExtensionTreeCanopy'
    out = []
    for k, (c, size) in enumerate(lumps):
        sx = size * rng.uniform(.95, 1.15)
        sy = size * rng.uniform(.95, 1.15)
        sz = size * rng.uniform(.75, .9)
        lo = (c.x - sx / 2, c.y - sy / 2, max(c.z - sz / 2, fork * .7))
        hi = (c.x + sx / 2, c.y + sy / 2, c.z + sz / 2)
        ob = E.box('FOL_tree_EXT_' + name + '_' + str(k), lo, hi, proxy, root, bevel=min(sx, sy, sz) * .32)
        ob['foliage'] = 'tree'
        ob['density'] = 1
        ob['tint'] = tint
        ob['render_proxy'] = 'runtime leaf volume'
        ob['part'] = 'foliage'
        C.col_box('EXT_TreeCanopy_' + name + '_' + str(k), lo, hi, 'foliage_thin', walkable=False, parent=root)
        FOL.append(dict(name=ob.name, foliage='tree', density=1, tint=tint, aabb=dict(min=list(lo), max=list(hi))))
        out.append([list(lo), list(hi)])
    return dict(name=name, species=species, position=[x, y], height_m=round(top, 2), lumps=len(lumps), canopy=out)


# ------------------------------------------------------------------------------------------------ gardens
def furniture_rows():
    """The core's furnished rooms for each source home (kit/houses_report.json 'furniture', world frame of the
    source house), moved with the same transform as the cloned house; still checked against the clone's openings."""
    report = json.loads((KIT / 'houses_report.json').read_text())
    rows = []
    for hid, sid, centre, old in HOME_SPECS:
        yaw = 90 if sid.startswith('clay') else -90
        T = Matrix.Translation(Vector(centre)) @ Matrix.Rotation(math.radians(yaw), 4, 'Z') @ Matrix.Translation(-Vector(old))
        for f in report['furniture']:
            if f['home'] != sid:
                continue
            p = T @ Vector(f['position'])
            rows.append(dict(prop_id=f['prop_id'], position=[round(p.x, 3), round(p.y, 3), round(f['position'][2], 3)],
                             yaw_deg=round((f['yaw_deg'] + yaw) % 360, 3), lootable=bool(f.get('lootable')), home=hid,
                             core=True))
    return rows


def footprint(catalog, pid, position, yaw):
    sx, sy, sz = catalog[pid]['size_m']
    a = math.radians(yaw)
    ex = abs(math.cos(a)) * sx / 2 + abs(math.sin(a)) * sy / 2
    ey = abs(math.sin(a)) * sx / 2 + abs(math.cos(a)) * sy / 2
    x, y, z = position
    return [x - ex, y - ey, z], [x + ex, y + ey, z + sz]


def validate_furniture(rows, catalog, collision, homes):
    """Every interior prop must clear the house's walls and stair, and nothing taller than a sill may stand within
    0.9 m in front of a window; nothing at all in front of a door. Returns a list of problems (empty = pass)."""
    problems = []
    by_home = {h['id']: h for h in homes}
    for r in rows:
        if r.get('home') not in by_home:
            continue
        lo, hi = footprint(catalog, r['prop_id'], r['position'], r['yaw_deg'])
        hid = r['home']
        # The core's own furnished rooms are trusted against its walls; only the openings the clone adds in the
        # former party wall (which the core's rooms never had) are checked for them.
        core = r.get('core', False)
        party = {round(o['plane_x'], 2) for o in by_home[hid].get('party_wall', {}).get('openings', [])}
        for v in ([] if core else collision):
            if not v['name'].startswith(('COL_EXT_' + hid + '_COL_', 'COL_EXT_' + hid + '_PartyWall')):
                continue
            if 'GROUND' in v['name'] or 'SLAB' in v['name'] or 'CEILING' in v['name'] or 'ROOF' in v['name']:
                continue
            a, b = v['aabb']['min'], v['aabb']['max']
            if all(lo[k] + .01 < b[k] and hi[k] - .01 > a[k] for k in range(3)):
                problems.append(dict(prop=r['prop_id'], home=hid, position=r['position'], blocked_by=v['name']))
        for o in by_home[hid]['all_openings']:
            axis, plane, u0, z0, u1, z1, kind = o['axis'], o['plane'], o['u0'], o['z0'], o['u1'], o['z1'], o['kind']
            if core and not (axis == 'x' and round(plane, 2) in party):
                continue
            k = 0 if axis == 'x' else 1
            u = 1 - k
            near = min(abs(lo[k] - plane), abs(hi[k] - plane), 0 if lo[k] <= plane <= hi[k] else 9)
            if near > .9 or hi[u] <= u0 + .02 or lo[u] >= u1 - .02:
                continue
            if r['position'][2] + .05 < z0 - .1 and hi[2] <= z0 + .02 and kind == 'window':
                continue
            if r['position'][2] >= z1:
                continue
            if kind == 'door' or hi[2] > z0 + .02:
                problems.append(dict(prop=r['prop_id'], home=hid, position=r['position'], opening=o))
    return problems


def all_openings(collision, home):
    """Window and door gaps on all four outer walls of one finished house, from its collision."""
    cx, cy = home['centre'][0], HOUSE_Y
    hid = home['id']
    rows = [v for v in collision if v['name'].startswith(('COL_EXT_' + hid + '_COL_', 'COL_EXT_' + hid + '_PartyWall'))]
    out = []
    for axis, plane, span in (('x', cx - HALF + WALL / 2, (cy - 5.15, cy + 5.15)), ('x', cx + HALF - WALL / 2, (cy - 5.15, cy + 5.15)),
                              ('y', cy - 5.15 + WALL / 2, (cx - HALF, cx + HALF)), ('y', cy + 5.15 - WALL / 2, (cx - HALF, cx + HALF))):
        for u0, z0, u1, z1 in wall_openings(rows, axis, plane, span):
            level = 3.2 if z0 >= 3.15 else 0
            kind = 'door' if z0 - level < .05 else 'window'
            out.append(dict(axis=axis, plane=round(plane, 3), u0=u0, z0=z0, u1=u1, z1=z1, kind=kind))
    return out


# ------------------------------------------------------------------------------------------------ garden layout
# Ground kinds, first match wins (site_ground.KINDS gives each kind its material). Rectangles [x0, y0, x1, y1].
FRONT_Y = 685.3          # garden kerb line behind the core pavement (681..685)
GARDEN_SURFACES = [
    # West plot: a family garden. Gravel drive, mossy front path, patio with the BBQ, washing line, veg patch, shed.
    ('paving_moss', [340.0, FRONT_Y, 342.0, 691.85]),
    ('mulch', [342.4, 690.4, 349.8, 691.85]), ('mulch', [331.9, 690.4, 339.6, 691.85]),
    ('gravel', [351.9, FRONT_Y, 355.3, 712.0]),
    ('paving', [350.15, 691.85, 351.9, 702.15]), ('paving', [336.0, 692.5, 337.85, 705.5]),
    ('paving', [336.0, 702.15, 351.9, 706.8]), ('paving', [332.4, 721.9, 336.6, 726.4]),
    ('soil', [347.5, 718.5, 355.6, 726.0]), ('mulch', [331.9, 726.6, 356.6, 728.0]),
    ('mulch', [355.3, FRONT_Y, 356.6, 712.0]),
    ('grass', [331.9, FRONT_Y, 356.6, 727.2]),
    # Middle plot: let go. Long grass, block-paved drive, a raised deck with the hot tub, greenhouse, pergola.
    ('paving_moss', [372.0, FRONT_Y, 374.0, 691.85]),
    ('paving', [377.7, FRONT_Y, 381.1, 712.0]),
    ('paving_moss', [376.15, 691.85, 377.7, 702.15]), ('gravel', [361.8, 694.0, 363.85, 703.5]),
    ('soil', [363.85, 702.15, 371.0, 707.5]),
    ('paving_moss', [371.0, 702.15, 377.7, 705.5]), ('paving', [374.6, 718.8, 380.6, 725.6]),
    ('paving_moss', [363.0, 713.2, 370.0, 718.8]),
    ('soil', [357.4, 708.0, 359.6, 727.2]), ('mulch', [381.1, FRONT_Y, 382.6, 712.0]),
    ('longgrass', [357.4, FRONT_Y, 382.6, 728.0]),
    # East plot: landscaped. Gravel front, concrete wheel strips, polygon-slab terrace, bark beds, birches.
    ('gravel', [383.9, FRONT_Y, 403.9, 691.85]),
    ('paving', [404.2, FRONT_Y, 404.9, 712.0]), ('paving', [406.3, FRONT_Y, 407.0, 712.0]),
    ('paving', [402.15, 691.85, 403.9, 702.15]),
    ('paver_polygon', [388.0, 702.15, 403.9, 708.5]),
    ('mulch', [383.4, 704.0, 385.4, 727.2]), ('mulch', [407.3, 712.0, 408.1, 727.2]),
    ('mulch', [383.4, 726.4, 408.1, 728.0]),
    ('grass', [383.4, FRONT_Y, 408.1, 727.2]),
    # Back lane behind the gardens, with its gates.
    ('lane', [331.0, 728.0, 409.0, 735.0]),
]
# Hedges: (name, lo, hi). Shared side boundaries sit on the plot line, so no strip runs between gardens.
HEDGES = [
    ('west_outer', (331.0, FRONT_Y, 0), (331.9, 728.0, 2.4)),
    ('west_back_a', (331.9, 727.2, 0), (346.0, 728.0, 2.0)), ('west_back_b', (348.2, 727.2, 0), (356.6, 728.0, 2.0)),
    ('west_middle_front', (356.6, FRONT_Y + .2, 0), (357.4, 692.0, 1.1)),
    ('middle_east_front', (382.6, FRONT_Y + .2, 0), (383.4, 692.0, 1.0)),
    ('middle_east_back', (382.6, 692.0, 0), (383.4, 728.0, 2.2)),
    ('east_back_a', (383.4, 727.2, 0), (394.9, 728.0, 2.0)), ('east_back_b', (397.1, 727.2, 0), (408.1, 728.0, 2.0)),
    ('east_outer', (408.1, FRONT_Y, 0), (409.0, 728.0, 2.4)),
    ('east_front_bush_a', (384.6, 688.6, 0), (386.0, 690.0, .9)), ('east_front_bush_b', (397.6, 687.4, 0), (399.0, 688.8, .8)),
    ('west_front_bush', (346.0, 688.2, 0), (347.4, 689.6, .9)),
]
TREES = [('west_apple', 345.5, 717.5, 'fruit', 1, 1.0), ('west_corner', 334.0, 711.5, 'broad', 2, .82),
         ('middle_oak', 361.8, 717.0, 'broad', 3, 1.05), ('middle_front', 360.5, 688.8, 'fruit', 4, .9),
         ('east_birch_a', 386.4, 723.8, 'columnar', 5, 1.0), ('east_birch_b', 405.6, 723.2, 'columnar', 6, .9),
         ('east_apple', 400.2, 716.4, 'fruit', 7, .95)]
# Climbers on the middle garden's pergola (design XYZ boxes).
CLIMBERS = [('pergola_west', (363.6, 714.0, 2.3), (364.4, 718.2, 2.95)), ('pergola_top', (364.0, 715.4, 2.75), (369.0, 716.6, 3.05))]


def garden_placements():
    """Movable garden life, boundaries and belongings: (prop, x, y, z, yaw, lootable[, scale])."""
    rows = [
        # West plot
        ('bbq_kettle_grill', 338.8, 704.6, 0, 20, False), ('patio_set_parasol', 343.6, 704.4, 0, 0, False),
        ('patio_chair_slatted', 342.6, 703.5, 0, 60, False), ('patio_chair_slatted', 344.6, 705.2, 0, -125, False),
        ('patio_chair_slatted_tipped', 342.9, 705.6, 0, 35, False), ('washing_line', 341.0, 714.5, 0, 10, False),
        ('paddling_pool_ring', 346.6, 711.4, 0, 0, False), ('shed', 334.5, 724.15, 0, 90, False),
        ('raised_planter', 350.6, 720.4, 0, 0, False), ('raised_planter', 350.6, 723.7, 0, 0, False),
        ('compost_bin_cone', 354.8, 725.4, 0, 0, False), ('wheelie_bin_lidded', 350.95, 700.4, 0, 90, False),
        ('wheelie_bin_lidded', 350.95, 701.3, 0, 90, False), ('wheelie_bin_lidded_tipped', 354.3, 687.0, 0, 200, False),
        ('city_car', 353.6, 697.2, 0, 180, False), ('garden_gate', 347.1, 727.6, 0, 0, False),
        ('box_medium_open', 336.9, 703.6, 0, 25, False), ('toolbox', 333.6, 721.4, 0, 70, True),
        # Middle plot
        ('hot_tub', 367.4, 704.8, .3, 0, False), ('pergola', 366.5, 716.0, 0, 0, False),
        ('dining_table', 366.5, 716.0, 0, 0, False), ('greenhouse', 377.6, 722.2, 0, 0, False),
        ('garden_bench', 371.0, 724.6, 0, 165, False), ('armchair', 375.4, 709.4, 0, 150, False),
        ('city_car', 379.4, 700.5, 0, 0, False), ('wheelie_bin_lidded', 377.1, 690.6, 0, -90, False),
        ('wheelie_bin_lidded_tipped', 361.2, 702.8, 0, 120, False), ('privacy_gate', 370.0, 727.7, 0, 0, False),
        ('box_large', 362.6, 698.8, 0, 15, False), ('duffel_bag', 363.0, 700.6, 0, 80, True),
        # East plot
        ('trampoline_round', 390.6, 717.2, 0, 0, False), ('outdoor_kitchen', 390.5, 707.6, 0, 180, False),
        ('garden_bench', 403.0, 725.7, 0, 180, False), ('raised_green_bed', 396.2, 720.8, 0, 0, False),
        ('patio_set_parasol', 397.6, 705.2, 0, 0, False), ('patio_chair_slatted', 396.6, 704.6, 0, 70, False),
        ('patio_chair_slatted', 398.6, 705.9, 0, -100, False), ('garden_gate', 396.0, 727.6, 0, 0, False),
        ('car_boot_open', 405.6, 697.4, 0, 180, False), ('suitcase_roller_open', 404.6, 692.2, 0, 15, True),
        ('suitcase_roller', 406.9, 692.6, 0, -10, False), ('box_stack', 403.1, 693.6, 0, 8, False),
        ('backpack', 407.5, 694.6, 0, 70, True), ('wheelie_bin_lidded', 402.9, 700.6, 0, -90, False),
        # Back lane: a bin left out and some boxes by the middle gate.
        ('wheelie_bin_lidded_tipped', 366.0, 731.0, 0, 30, False), ('box_medium', 372.4, 729.4, 0, 12, False),
    ]
    # Front boundary pickets (west and east plots) with gates on the paths; the middle plot has a low brick wall.
    for x0, x1 in ((331.9, 340.0), (342.0, 351.9), (383.4, 392.0), (394.0, 403.9)):
        n = max(1, round((x1 - x0) / 2.07))
        step = (x1 - x0) / n
        for k in range(n):
            pid = 'picket_panel' if step > 1.5 else 'picket_panel_short'
            width = 2.07 if pid == 'picket_panel' else 1.82
            rows.append((pid, x0 + step * (k + .5), FRONT_Y + .2, 0, 0, False, round(step / width, 3)))
    for x in (341.0, 393.0):
        rows.append(('garden_gate', x, FRONT_Y + .2, 0, 0, False))
    # The privacy fence between the west and middle gardens, and along the middle garden's back.
    for k in range(17):
        rows.append(('privacy_panel', 357.0, 692.05 + 2.11 * (k + .5), 0, 90, False, 1.01))
    for x0, x1 in ((357.4, 369.0), (371.0, 382.6)):
        n = round((x1 - x0) / 2.09)
        step = (x1 - x0) / n
        for k in range(n):
            rows.append(('privacy_panel', x0 + step * (k + .5), 727.7, 0, 0, False, round(step / 2.09, 3)))
    return rows


# Low brick front wall of the middle garden: (x0, x1) runs, gaps for its path (372..374) and drive (377.7..381.1).
FRONT_WALLS = [(357.4, 372.0), (374.0, 377.7), (381.1, 382.6)]


def hedge_material():
    m = bpy.data.materials.get('M_V3_ExtensionHedge')
    if m is None:
        m = E.plain('HedgeProxy', 'foliage_dense', (.13, .19, .085), .95)
        m.name = 'M_V3_ExtensionHedge'
    return m


def hedge(root, name, lo, hi, FOL, kind='hedge', tint='sage_hedge', collide=True):
    ob = E.box('FOL_%s_EXT_%s' % (kind, name), lo, hi, hedge_material(), root, bevel=.12 if kind == 'hedge' else .25)
    ob['foliage'] = kind
    ob['density'] = 1
    ob['tint'] = tint
    ob['render_proxy'] = 'runtime leaf volume'
    ob['part'] = 'foliage'
    if collide:
        C.col_box('EXT_Hedge_' + name, lo, hi, 'foliage_dense' if kind == 'hedge' else 'foliage_thin', parent=root)
    FOL.append(dict(name=ob.name, foliage=kind, density=1, tint=tint, aabb=dict(min=list(lo), max=list(hi))))
    return ob


# Trees are the terrain agent's tree kit as catalog props (build_kit_trees.py); positions and kinds stay data here,
# in site_ground.PARK_TREES and worksite.DECK_TREES. tree() (the old lump tree) is kept for reference only.
KIT_TREE = {'broad': 'kit_tree_oak_b', 'fruit': 'kit_tree_apple', 'columnar': 'kit_tree_birch_b'}
TREE_ROWS = []


def kit_tree(name, x, y, species, seed, scale=1.0):
    pid = KIT_TREE[species]
    s = round(min(1.25, max(.8, scale)), 3)
    TREE_ROWS.append((pid, x, y, 0.0, round((seed * 137.5) % 360, 1), False, s))
    return dict(name=name, species=species, prop=pid, position=[x, y], scale=s)


def build_gardens(root, FOL, trees=None):
    """Boundary hedges, the gardens' trees (kit props) and the pergola climber. Returns the tree report rows."""
    for name, lo, hi in HEDGES:
        hedge(root, name, lo, hi, FOL, 'bush' if 'bush' in name else 'hedge')
    for name, lo, hi in CLIMBERS:
        hedge(root, name, lo, hi, FOL, 'climber', collide=False)
    report = []
    for name, x, y, species, seed, scale in TREES + (trees or []):
        report.append(kit_tree(name, x, y, species, seed, scale))
    return report
