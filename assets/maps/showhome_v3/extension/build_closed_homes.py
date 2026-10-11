"""Closed street homes as catalog props (DIRECTION_LOG 25/26, estate V2): the extension's street home with no inside.

    blender -b --factory-startup -P assets/maps/showhome_v3/extension/build_closed_homes.py [-- --only id,id]

Each variant clones one source home from kit/houses.blend exactly as residential.build_homes does (the party wall
finished as a second gable facade), then closes it:
- no interior: partitions, stairs, kitchen, bathroom, inner doors, room lights and furniture are dropped, and so are
  the broken-glass shards and the walk-in collision (floors, partitions, stairs, radiators, the glass clips);
- every window is backed by a solid panel at the wall's inner face (blinds, curtains or blackout); a window whose
  glass is broken is boarded over outside as well; the patio door gets a pane and a curtain;
- the front door and any side door get a locked leaf; one convex fill fills the inside, so nothing gets in;
- LOD1 is a shell (about 4-6k triangles) made from the home's own collision walls and roof planes with the
  cladding, trims, panels and doors laid on: same silhouette and colours, no printed beads (the game shows it past
  the catalog's LOD1 distance).
Prop frame: footprint centre at the origin (12.3 x 10.3 m), front door facade toward -Y, ground at z 0.
Variants: closed_home_sage (sage cladding), closed_home_clay (the same home in the clay colourway) and
closed_home_cedar (the clay home with the cedar timber front). Writes extension/closed_homes_report.json with each
variant's openings in the prop frame (estate.py places the front paths at the doors).
"""
import json
import math
import random
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import common as C  # noqa: E402
import build_library as LIB  # noqa: E402
import ext_common as E  # noqa: E402
import residential as R  # noqa: E402
from gltf_shared import read, save  # noqa: E402

KIT = HERE.parent / 'kit'
# pid: (source home, centre used to finish it (as the extension's homes), cladding recolour or None)
VARIANTS = {
    'closed_home_sage': ('sage_south', (344.0, 700.0, 0.0), None),
    'closed_home_clay': ('sage_south', (344.0, 700.0, 0.0), 'clay'),
    'closed_home_cedar': ('clay_south', (370.0, 700.0, 0.0), None),
}
SAGE = (0.377, 0.423, 0.225)
CLAY = (0.832, 0.318, 0.154)
DROP_PARTS = ('Interior_', 'Stair_', 'Kitchen_', 'Bathroom_', 'Doors_', 'Glass_shard')
KEEP_COLS = ('Wall_', 'Canopy', 'Chimney', 'Gable_Loft', 'PartyGable_Loft', 'PartyWall', 'Roof_', 'Glass_', 'PatioGlass',
             'GroundSlab', 'ClosedGable', 'ExposedGable')
HOUSE_Y = R.HOUSE_Y
HALF, WALL = R.HALF, R.WALL
DOOR_COLOURS = {'closed_home_sage': (.05, .09, .07), 'closed_home_clay': (.04, .045, .05), 'closed_home_cedar': (.11, .06, .035)}


def mats(pid):
    return dict(
        blind=E.plain('ClosedBlind', 'fabric', (.66, .64, .58), .75),
        blind_grey=E.plain('ClosedBlindGrey', 'fabric', (.34, .35, .35), .75),
        curtains=[E.plain('ClosedCurtain' + n, 'fabric', c, .9) for n, c in
                  (('Rust', (.3, .09, .04)), ('Teal', (.04, .15, .16)), ('Sand', (.45, .36, .24)), ('Plum', (.16, .06, .1)))],
        blackout=E.plain('ClosedBlackout', 'fabric', (.015, .015, .017), .9),
        board=E.tm('BoardedWindow', 'wood_thin', 'ext_wood_weathered', (.95, .9, .85)),
        door=E.plain('ClosedDoor_' + pid, 'wood_thick', DOOR_COLOURS[pid], .45),
        steel=C.material('ClosedDoorSteel', 'sheet_metal', None, (.55, .55, .53), rough=.35, metal=.85),
    )


def load_source(sid):
    with bpy.data.libraries.load(str(KIT / 'houses.blend'), link=False) as (src, dst):
        dst.objects = [n for n in src.objects if sid in n]
    objs = [o for o in dst.objects if o]
    E.relink_missing_images()
    for o in objs:
        if not o.users_collection:
            bpy.context.scene.collection.objects.link(o)
    bpy.context.view_layer.update()
    return objs


def clone(root, pid, sid, centre):
    """The source home moved to `centre` like residential.build_homes, interior and walk-in collision dropped."""
    source = load_source(sid)
    yaw = 90 if sid.startswith('clay') else -90
    old = (387.5, 639, 0) if sid.startswith('clay') else (352.5, 639, 0)
    T = Matrix.Translation(Vector(centre)) @ Matrix.Rotation(math.radians(yaw), 4, 'Z') @ Matrix.Translation(-Vector(old))
    visuals, cols = [], []
    for src_ob in source:
        is_col = src_ob.name.startswith('COL_')
        if src_ob.type != 'MESH':
            continue
        if not is_col and (src_ob.get('home') != sid or any(p in src_ob.name for p in DROP_PARTS)):
            continue
        if is_col:
            short = src_ob.name.replace('COL_' + sid + '_', '')
            if not short.startswith(KEEP_COLS) or src_ob.get('kind') == 'player_clip' or 'Clip' in short:
                continue
        ob = src_ob.copy()
        ob.data = src_ob.data.copy()
        ob.name = ('COL_' if is_col else '') + pid + '_' + src_ob.name.replace('COL_', '')
        bpy.context.scene.collection.objects.link(ob)
        mw = src_ob.matrix_world.copy()
        ob.parent = None
        ob.matrix_world = T @ mw
        C.apply(ob)
        C.parent_keep(ob, root)
        (cols if is_col else visuals).append(ob)
    for o in source:
        bpy.data.objects.remove(o, do_unlink=True)
    return visuals, cols


def recolour(visuals, target):
    """Cladding vertex colours from the sage colourway to `target`, keeping each vertex's variation."""
    ratio = [t / s for t, s in zip(target, SAGE)]
    for ob in visuals:
        if 'Cladding_clad' not in ob.name:
            continue
        for ca in ob.data.color_attributes:
            for d in ca.data:
                c = d.color
                d.color = (min(1, c[0] * ratio[0]), min(1, c[1] * ratio[1]), min(1, c[2] * ratio[2]), c[3])


def walls(cx):
    """(axis, plane, span, facade) of the four outer walls (wall centre lines)."""
    cy = HOUSE_Y
    return [('x', cx - HALF + WALL / 2, (cy - 5.15, cy + 5.15), 'west'), ('x', cx + HALF - WALL / 2, (cy - 5.15, cy + 5.15), 'east'),
            ('y', cy - 5.15 + WALL / 2, (cx - HALF, cx + HALF), 'front'), ('y', cy + 5.15 - WALL / 2, (cx - HALF, cx + HALF), 'garden')]


def openings(cols, cx):
    rows = [r for r in C.collision_rows(cols) if r['phys'] != 'glass' and r['kind'] == 'solid']
    glass = [r for r in C.collision_rows(cols) if r['phys'] == 'glass']
    out = []
    for axis, plane, span, facade in walls(cx):
        for u0, z0, u1, z1 in R.wall_openings(rows, axis, plane, span):
            if u0 <= span[0] + .02 or u1 >= span[1] - .02 or u1 - u0 < .4:
                continue          # the corners (the side walls' pieces stand there, outside this plane's band)
            level = 3.2 if z0 >= 3.15 else 0
            kind = 'door' if z0 - level < .1 else 'window'
            k = 0 if axis == 'x' else 1
            u = 1 - k
            glazed = any(abs((g['aabb']['min'][k] + g['aabb']['max'][k]) / 2 - plane) < WALL and
                         g['aabb']['min'][u] < u1 - .1 and g['aabb']['max'][u] > u0 + .1 and
                         g['aabb']['min'][2] < z1 - .1 and g['aabb']['max'][2] > z0 + .1 for g in glass)
            out.append(dict(axis=axis, plane=plane, facade=facade, u0=u0, z0=z0, u1=u1, z1=z1, kind=kind, glazed=glazed))
    return out


def slab(name, axis, d0, d1, u0, u1, z0, z1, mat, root, col=None):
    """Box across a wall: depth d0..d1 along the wall normal axis, u0..u1 along it, z0..z1."""
    if axis == 'x':
        lo, hi = (min(d0, d1), u0, z0), (max(d0, d1), u1, z1)
    else:
        lo, hi = (u0, min(d0, d1), z0), (u1, max(d0, d1), z1)
    ob = E.box(name, lo, hi, mat, root, col=col)
    return ob


def close_up(root, pid, cx, ops, M, rng):
    """Panels, boards, door leaves and the inside fill. Returns (objects kept on LOD1, report rows)."""
    lod1 = []
    rows = []
    centre = Vector((cx, HOUSE_Y, 0))
    for k, o in enumerate(ops):
        axis, plane = o['axis'], o['plane']
        c = centre.x if axis == 'x' else centre.y
        inward = 1 if c > plane else -1
        inner = plane + inward * WALL / 2
        outer = plane - inward * WALL / 2
        u0, u1, z0, z1 = o['u0'], o['u1'], o['z0'], o['z1']
        tag = '%s_%s%d' % (pid, o['facade'], k)
        if o['kind'] == 'door' and o['facade'] != 'garden':
            # Locked leaf in the middle of the reveal, a steel handle and a letter plate outside.
            leaf = slab('ClosedDoorLeaf_' + tag, axis, plane - .025, plane + .025, u0 + .01, u1 - .01, z0, z1 - .01, M['door'], root,
                        col='wood_thick')
            lod1.append(leaf)
            hu = u0 + .12 if (u1 - u0) > .8 else u0 + .08
            slab('ClosedDoorHandle_' + tag, axis, plane - inward * .025, plane - inward * .07, hu, hu + .04, z0 + .98, z0 + 1.12,
                 M['steel'], root)
            mid = (u0 + u1) / 2
            slab('ClosedDoorLetterPlate_' + tag, axis, plane - inward * .025, plane - inward * .035, mid - .15, mid + .15,
                 z0 + .75, z0 + .8, M['steel'], root)
            rows.append(dict(o, finish='locked door'))
            continue
        # Windows (and the patio door): a panel at the inner wall face, then the details in front of it.
        kind = 'curtain' if o['kind'] == 'door' else rng.choice(['blind', 'blind', 'curtain', 'curtain', 'blackout'])
        mat = {'blind': M['blind'] if rng.random() < .6 else M['blind_grey'], 'blackout': M['blackout']}.get(kind)
        if kind == 'curtain':
            mat = rng.choice(M['curtains'])
            back = M['blackout']
        else:
            back = mat
        panel = slab('ClosedPanel_' + tag, axis, inner, inner + inward * .012, u0 - .05, u1 + .05, z0 - .05, z1 + .05, back, root)
        lod1.append(panel)
        face = inner - inward * .002
        if kind == 'blind':
            n = int((z1 - z0) / .07)
            for j in range(n):
                if rng.random() < .06:
                    continue
                zz = z0 + .035 + j * (z1 - z0 - .07) / max(n - 1, 1)
                slab('ClosedBlindSlat_' + tag, axis, face, face - inward * .01, u0 + .02, u1 - .02, zz, zz + .012, M['blind_grey'], root)
        elif kind == 'curtain':
            folds = max(4, int((u1 - u0) / .3))
            w = (u1 - u0 + .2) / folds
            for j in range(folds):
                d = .02 + (.035 if j % 2 else 0)
                slab('ClosedCurtainFold_' + tag, axis, face - inward * d, face - inward * (d + .03), u0 - .1 + j * w,
                     u0 - .1 + (j + 1) * w + .015, z0 - .08, z1 + .1, mat, root)
        if o['kind'] == 'door':
            # The patio door: one closed pane in the opening.
            pane = slab('ClosedPatioPane_' + tag, axis, plane - .008, plane + .008, u0 + .03, u1 - .03, z0 + .03, z1 - .03,
                        bpy.data.materials.get('M_V3_WindowGlass') or M['blackout'], root, col='glass')
            lod1.append(pane)
        boarded = not o['glazed'] and o['kind'] == 'window'
        if boarded:
            off = outer - inward * .03
            for j in range(3 if z1 - z0 > 1.3 else 2):
                zc = z0 + (j + .5) * (z1 - z0) / (3 if z1 - z0 > 1.3 else 2)
                ang = rng.uniform(-9, 9)
                size = (u1 - u0 + .3, .025, .17) if axis == 'y' else (.025, u1 - u0 + .3, .17)
                cen = ((u0 + u1) / 2, off, zc) if axis == 'y' else (off, (u0 + u1) / 2, zc)
                ob = E.oriented_box('ClosedBoard_' + tag, cen, size, 0, M['board'], root,
                                    roll_deg=ang if axis == 'x' else 0, pitch_deg=ang if axis == 'y' else 0)
                lod1.append(ob)
        rows.append(dict(o, finish=kind + (' + boarded' if boarded else '')))
    # One fill inside the walls: nothing gets in, and a shot through a window stops at the panel.
    fill = C.col_box(pid + '_ClosedFill', (cx - HALF + WALL, HOUSE_Y - 5.15 + WALL, .03), (cx + HALF - WALL, HOUSE_Y + 5.15 - WALL, 5.95),
                     'concrete', walkable=False, parent=root)
    return lod1, rows, fill


def to_prop_frame(root, cx):
    """Move every mesh so the footprint centre is the origin."""
    off = Matrix.Translation((-cx, -HOUSE_Y, 0))
    for ob in list(bpy.context.scene.objects):
        if ob.type != 'MESH':
            continue
        mw = ob.matrix_world.copy()
        ob.parent = None
        ob.data.transform(mw)
        ob.matrix_world = Matrix.Identity(4)
        ob.data.transform(off)
        ob.data.update()
        C.parent_keep(ob, root)


def lod1_shell(root, pid, cols, keep):
    """The LOD1 meshes: collision walls and roof as boxes, the cladding and trims laid on, the panels and doors."""
    out = []
    by = {m.name: m for m in bpy.data.materials}
    printed = by.get('M_SH_PrintedConcrete')
    roof = by.get('M_SH_RoofShingle')
    trim = by.get('M_SH_TrimSheet')
    glass = by.get('M_V3_WindowGlass')
    for co in cols:
        name = co.name
        if 'ClosedFill' in name or 'GroundSlab' in name or 'Door' in name or 'Pane' in name:
            continue
        mat = glass if co.get('phys') == 'glass' else roof if 'Roof_' in name else trim if 'Canopy' in name else printed
        if mat is None:
            continue
        me = co.data.copy()
        ob = bpy.data.objects.new('LOD1_' + name.replace('COL_', ''), me)
        bpy.context.scene.collection.objects.link(ob)
        ob.matrix_world = co.matrix_world.copy()
        me.materials.clear()
        me.materials.append(mat)
        me.uv_layers.new(name='UVMap')
        E._uv_box(ob, 2.4 if mat is printed else 3.0)
        ca = me.color_attributes.new(name='Col', type='FLOAT_COLOR', domain='CORNER')
        for d in ca.data:
            d.color = (.927, .927, .927, 1.0) if mat is printed else (1, 1, 1, 1)
        out.append(ob)
    for src in keep:
        ob = src.copy()
        ob.data = src.data.copy()
        ob.name = 'LOD1_' + src.name
        bpy.context.scene.collection.objects.link(ob)
        if any(k in src.name for k in ('Trim_trim',)):
            m = ob.modifiers.new('LOD1', 'DECIMATE')
            m.ratio = .22
            C.apply(ob)
        out.append(ob)
    for ob in out:
        C.parent_keep(ob, root)
    return out


def build(pid, sid, centre, colour, rng):
    root = LIB.begin(pid, 'buildings')
    E.reset()
    M = mats(pid)
    visuals, cols = clone(root, pid, sid, centre)
    if colour == 'clay':
        recolour(visuals, CLAY)
    finish = R.finish_party_wall(root, pid, sid, centre, visuals, cols, {})
    cols = [o for o in bpy.context.scene.objects if o.name.startswith('COL_')]
    visuals = [o for o in bpy.context.scene.objects if o.type == 'MESH' and not o.name.startswith('COL_')]
    cx = centre[0]
    ops = openings(cols, cx)
    panels, rows, fill = close_up(root, pid, cx, ops, M, rng)
    to_prop_frame(root, cx)
    root['closed'] = True
    root['interior'] = 'none (closed home: facades only, DIRECTION_LOG 25)'
    root['front'] = 'design -Y (front door facade)'
    shell_keep = [o for o in visuals if any(k in o.name for k in ('Cladding_clad', 'Cladding_cedar', 'Cladding_timber', 'Trim_trim',
                                                                     'Solar_solar'))]
    LIB.save_prop(root, pid, 'buildings', 'Showhome v3 street home (%s) closed: kit/houses.blend via extension/'
                                         'build_closed_homes.py' % sid)
    dest = C.ROOT / 'assets/props/buildings' / pid
    # LOD1 shell replaces the decimated LOD1 the library wrote.
    cols = [o for o in bpy.context.scene.objects if o.name.startswith('COL_')]
    keep = shell_keep + [o for o in bpy.context.scene.objects if o in panels or o.name.startswith(('ClosedDoorLeaf', 'ClosedPanel',
                                                                                                      'ClosedBoard', 'ClosedPatioPane'))]
    keep = list(dict.fromkeys(keep))
    lod = lod1_shell(root, pid, cols, keep)
    C.export_glb(dest / (pid + '_lod1.glb'), [root] + lod)
    LIB.externalize(dest / (pid + '_lod1.glb'), LIB.TEXTURES)
    base, _ = read(dest / (pid + '.glb'))
    lj, lbuf = read(dest / (pid + '_lod1.glb'))
    extras = {m['name']: m.get('extras', {}) for m in base['materials']}
    for m in lj['materials']:
        m['extras'] = extras.get(m['name'], m.get('extras', {}))
    save(dest / (pid + '_lod1.glb'), lj, lbuf)
    lod_tris = C.triangles(lod)
    meta = json.loads((dest / 'metadata.json').read_text(encoding='utf8'))
    meta['lod1_triangles'] = lod_tris
    C.write(dest / 'metadata.json', meta)
    LIB.CATALOG[-1]['lod1_triangles'] = lod_tris
    (dest / 'NOTES.md').write_text(
        'A closed street home (estate V2, DIRECTION_LOG 25/26): the extension\'s street home (%s) with no inside. '
        'Built by extension/build_closed_homes.py from kit/houses.blend; rebuild when the house kit changes.\n'
        'Front door facade toward -Y; footprint 12.3 x 10.3 m centred on the origin. Windows are backed by blinds, '
        'curtains or blackout at the inner wall face, broken ones boarded outside; the doors are locked leaves; one '
        'convex fill keeps everyone out. LOD1 is a %d-triangle shell from the collision walls and roof with the '
        'cladding, trims, panels and doors.\n' % (sid, lod_tris), encoding='utf8')
    off = (-cx, -HOUSE_Y)
    return dict(id=pid, source_home=sid, colourway=colour or ('clay + cedar' if sid.startswith('clay') else 'sage'),
                lod0_triangles=LIB.CATALOG[-1]['triangles'], lod1_triangles=lod_tris,
                collision_volumes=LIB.CATALOG[-1]['collision_volumes'],
                footprint=[-HALF, -5.15, HALF, 5.15],
                openings=[dict(facade=r['facade'], kind=r['kind'], finish=r['finish'],
                               u0=round(r['u0'] + (off[0] if r['axis'] == 'y' else off[1]), 3),
                               u1=round(r['u1'] + (off[0] if r['axis'] == 'y' else off[1]), 3), z0=r['z0'], z1=r['z1'])
                          for r in rows],
                party_wall=dict(openings=len(finish['openings']), boarded=len(finish['boarded_behind_kitchen'])))


def main():
    only = set(sys.argv[sys.argv.index('--only') + 1].split(',')) if '--only' in sys.argv else None
    rng = random.Random(61)
    report_path = HERE / 'closed_homes_report.json'
    report = json.loads(report_path.read_text(encoding='utf8')) if report_path.exists() else {}
    for pid, (sid, centre, colour) in VARIANTS.items():
        if only and pid not in only:
            continue
        report[pid] = build(pid, sid, centre, colour, rng)
        print('CLOSED_HOME', pid, report[pid]['lod0_triangles'], report[pid]['lod1_triangles'],
              report[pid]['collision_volumes'], flush=True)
    C.write(report_path, report)
    path = C.ROOT / 'assets/props/catalog.json'
    data = json.loads(path.read_text(encoding='utf8'))
    new = {r['id']: r for r in LIB.CATALOG}
    data['props'] = [r for r in data['props'] if r['id'] not in new] + list(new.values())
    C.write(path, data)
    print('CLOSED_HOMES_READY', sorted(new), flush=True)


if __name__ == '__main__':
    main()
