"""Excavations and spoil heaps, each different (user request 2026-10-11: "pits and hills all look the same").

Pits are built as nested rings from the rim down to the floor: each side has its own inset per level, so a pit can
have stepped benches, near-vertical shored walls, a long gentle machine ramp or a plain 45 degree bank, side by side.
Every face is one planar strip with its own convex collision (walkable where the slope allows). Water pools at the
bottom (phys water: players wade, bullets and sight stop at the surface), a collapsed edge slumps into one pit,
timber/steel shoring lines the steep walls, a ladder and a dewatering pump stand where the work stopped.

Spoil heaps: dirt, rubble, gravel, topsoil and wet clay, from a long low topsoil windrow to a 4 m spoil hill, each
its own shape, with rock and rubble clusters at their toes (catalog props, placements()).

PIT_SPECS index 3 is the footing pit (worksite.half_poured_footing depends on its 1.5 m inset and 1.4 m depth).
"""
import math
import random

import bmesh
import bpy

import common as C
import ext_common as E

# rect, levels [(z, (insetW, insetS, insetE, insetN))] from the rim down, bank family, floor family,
# water (rect inside the floor or None), shoring sides, collapsed side, ladder side, pump.
PIT_SPECS = [
    dict(name='west_collapse', rect=[313, 736, 323, 744], bank='dirt', floor='mud',
         levels=[(0, (0, 0, 0, 0)), (-.9, (.9, .9, .9, .9)), (-.9, (1.4, 1.4, 1.4, 1.4)), (-1.8, (2.3, 2.3, 2.3, 2.3))],
         water=(.3, .3, .55, .7), collapsed='N', shoring=(), ladder='S', pump=False),
    dict(name='east_dig', rect=[452.5, 745.5, 466.0, 759.5], bank='clay', floor='mud',
         levels=[(0, (0, 0, 0, 0)), (-1.5, (1.3, 4.5, .3, 1.3)), (-1.5, (2.1, 4.5, .3, 2.1)), (-3.0, (3.4, 9.0, .6, 3.4))],
         water=(.45, .1, .9, .95), collapsed=None, shoring=('E',), ladder='E', pump=True),
    dict(name='west_bench', rect=[315, 806, 326, 817], bank='dirt', floor='mud',
         levels=[(0, (0, 0, 0, 0)), (-1.2, (1.2, 1.0, 2.8, 1.2)), (-1.2, (2.0, 1.0, 2.8, 2.0)), (-2.4, (3.2, 2.0, 5.6, 3.2))],
         water=(.2, .2, .8, .6), collapsed='S', shoring=(), ladder=None, pump=False),
    dict(name='footing', rect=[326, 850, 337, 861], bank='dirt', floor='site',
         levels=[(0, (0, 0, 0, 0)), (-1.4, (1.5, 1.5, 1.5, 1.5))], water=None, collapsed=None, shoring=(), ladder='E',
         pump=False),
    dict(name='north_trench', rect=[453, 895, 467, 903], bank='clay', floor='mud',
         levels=[(0, (0, 0, 0, 0)), (-2.2, (5.0, .35, 1.8, .35))], water=(.45, .15, .95, .85), collapsed=None,
         shoring=('S', 'N'), ladder='S', pump=True),
]
PIT_RECTS = [p['rect'] for p in PIT_SPECS]

# (name, centre x, y, length, width, height, yaw, family, shape): shape 'cone', 'windrow', 'hill', 'tip'.
HEAP_SPECS = [
    ('topsoil_windrow', 328.4, 740.6, 9.0, 3.0, 1.3, 8, 'topsoil', 'windrow'),
    ('spoil_hill', 317.4, 824.4, 9.6, 6.6, 3.8, -8, 'dirt', 'hill'),
    ('rubble_tip', 331.0, 814.4, 5.6, 4.6, 2.4, 14, 'rubble', 'tip'),
    ('gravel_cone', 332.4, 873.6, 6.6, 6.0, 2.6, 0, 'gravel', 'cone'),
    ('east_dirt', 472.6, 845.2, 7.6, 3.2, 1.6, 2, 'dirt', 'windrow'),
    ('clay_hill', 474.4, 897.8, 9.6, 6.6, 4.2, -10, 'clay', 'hill'),
    ('east_rubble', 475.6, 822.0, 6.0, 4.8, 2.2, 20, 'rubble', 'tip'),
]


def families():
    return dict(
        dirt=E.tm('EarthDirt', 'soil', 'ext_dirt_dry', (.95, .92, .88)),
        clay=E.tm('EarthClay', 'soil', 'ext_clay_wet'),
        mud=E.tm('EarthMud', 'soil', 'ext_mud_wet'),
        rubble=E.tm('EarthRubble', 'concrete', 'ext_rubble'),
        gravel=E.tm('EarthGravel', 'gravel', 'ext_dirt_gravel', (.9, .92, .95)),
        topsoil=E.tm('EarthTopsoil', 'soil', 'ext_soil_rich', (1.2, 1.15, 1.1)),
        site=E.tm('EarthSite', 'soil', 'ext_dirt_dry'),
        water=E.plain('PitWater', 'water', (.03, .045, .04), .05),
        sheet=E.tm('TrenchSheet', 'sheet_metal', 'ext_corrugated', (.42, .42, .4)),
        waler=C.material('TrenchWaler', 'metal_heavy', None, (.55, .32, .06), rough=.5, metal=.5),
        strut=C.material('TrenchStrut', 'sheet_metal', None, (.5, .5, .5), rough=.4, metal=.7),
        timber=E.tm('ShoringTimber', 'wood_thick', 'ext_wood_weathered', (1.1, .9, .7)),
    )


def _rect(r, ins):
    return (r[0] + ins[0], r[1] + ins[1], r[2] - ins[2], r[3] - ins[3])


def _strip(root, name, quad, mat, rep, walk_slope=.7):
    """One planar strip (4 corners) with UV metres / rep and a convex collision prism under it."""
    ob = E.mesh(name, quad, [(0, 1, 2, 3)], mat, root, repeat=rep)
    ob['part'] = 'terrain/pits'
    n = __import__('mathutils').Vector
    a, b, c = n(quad[0]), n(quad[1]), n(quad[2])
    normal = (b - a).cross(c - b)
    walk = normal.length > 0 and abs(normal.normalized().z) >= walk_slope
    vs = list(quad) + [(x, y, z - .2) for x, y, z in quad]
    C.col_mesh(name, vs, [(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], 'soil',
               walkable=walk, parent=root)
    return walk


def pit(root, spec, F, rng):
    r = spec['rect']
    rims = [(z, _rect(r, ins)) for z, ins in spec['levels']]
    rims[0] = (.008, rims[0][1])
    bank = F[spec['bank']]
    rep = bank.get('repeat_m', 3)
    faces = 0
    for k, ((za, ra), (zb, rb)) in enumerate(zip(rims, rims[1:])):
        oa = [(ra[0], ra[1], za), (ra[2], ra[1], za), (ra[2], ra[3], za), (ra[0], ra[3], za)]
        ob_ = [(rb[0], rb[1], zb), (rb[2], rb[1], zb), (rb[2], rb[3], zb), (rb[0], rb[3], zb)]
        for s in range(4):
            j = (s + 1) % 4
            quad = [oa[s], oa[j], ob_[j], ob_[s]]
            # Skip zero-area strips (a side without a bench at this level).
            ux, uy, uz = (quad[2][k] - quad[0][k] for k in range(3))
            vx, vy, vz = (quad[3][k] - quad[1][k] for k in range(3))
            area = .5 * math.sqrt((uy * vz - uz * vy) ** 2 + (uz * vx - ux * vz) ** 2 + (ux * vy - uy * vx) ** 2)
            if area < .02:
                continue
            _strip(root, 'EXT_Pit_%s_Face_%d_%d' % (spec['name'], k, s), quad, bank, rep)
            faces += 1
    zf, rf = rims[-1]
    floor = F[spec['floor']]
    E.box('EXT_Pit_%s_Floor' % spec['name'], (rf[0], rf[1], zf - .18), (rf[2], rf[3], zf), floor, root, col='soil',
          repeat=floor.get('repeat_m', 3))
    out = dict(name=spec['name'], bounds=r, depth_m=round(-zf, 2), floor=[round(v, 2) for v in rf],
               benches=sum(1 for (za, _), (zb, _) in zip(rims, rims[1:]) if abs(za - zb) < 1e-6),
               faces=faces, walkable_sloping_banks=True, ground_removed=True)
    if spec['water']:
        a, b, c, d = spec['water']
        w = (rf[0] + (rf[2] - rf[0]) * a, rf[1] + (rf[3] - rf[1]) * b, rf[0] + (rf[2] - rf[0]) * c, rf[1] + (rf[3] - rf[1]) * d)
        cx, cy, rx, ry = (w[0] + w[2]) / 2, (w[1] + w[3]) / 2, (w[2] - w[0]) / 2, (w[3] - w[1]) / 2
        pts = [(cx + rx * math.cos(t) * rng.uniform(.85, 1.0), cy + ry * math.sin(t) * rng.uniform(.85, 1.0), zf + .14)
               for t in [2 * math.pi * k / 12 for k in range(12)]]
        ob = E.mesh('EXT_Pit_%s_Water' % spec['name'], pts, [tuple(range(12))], F['water'], root)
        ob['part'] = 'terrain/pits'
        C.col_mesh('EXT_Pit_%s_Water' % spec['name'], pts + [(x, y, zf + .02) for x, y, _ in pts],
                   [tuple(range(12)), tuple(range(23, 11, -1))] + [(i, (i + 1) % 12, 12 + (i + 1) % 12, 12 + i) for i in range(12)],
                   'water', walkable=False, parent=root)
        out['water'] = [round(v, 2) for v in w]
    for side in spec['shoring']:
        out.setdefault('shoring', []).append(shoring(root, spec, rims, side, F))
    if spec['collapsed']:
        out['collapsed'] = collapse(root, spec, rims, spec['collapsed'], F, rng)
    return out


def shoring(root, spec, rims, side, F):
    """Trench sheets standing against a steep wall, held by two walers and (across a narrow trench) struts."""
    zf, rf = rims[-1]
    r = spec['rect']
    n = 0
    if side in ('E', 'W'):
        x = (rf[2] + .05) if side == 'E' else (rf[0] - .05)
        sgn = -1 if side == 'E' else 1
        y = rf[1] + .2
        while y < rf[3] - .6:
            E.box('EXT_TrenchSheet', (min(x, x + sgn * .04), y, zf), (max(x, x + sgn * .04), y + .6, .25), F['sheet'], root, col='sheet_metal')
            y += .62
            n += 1
        for z in (zf + .7, zf + 1.9):
            if z > -.2:
                continue
            E.box('EXT_TrenchWaler', (min(x + sgn * .04, x + sgn * .2), rf[1] + .2, z), (max(x + sgn * .04, x + sgn * .2), rf[3] - .2, z + .3),
                  F['waler'], root, col='metal_heavy', walkable=False)
    else:
        y = (rf[1] - .05) if side == 'S' else (rf[3] + .05)
        sgn = 1 if side == 'S' else -1
        x = rf[0] + .2
        while x < rf[2] - .6:
            E.box('EXT_TrenchSheet', (x, min(y, y + sgn * .04), zf), (x + .6, max(y, y + sgn * .04), .25), F['sheet'], root, col='sheet_metal')
            x += .62
            n += 1
        for z in (zf + .6, zf + 1.6):
            E.box('EXT_TrenchWaler', (rf[0] + .2, min(y + sgn * .04, y + sgn * .2), z), (rf[2] - .2, max(y + sgn * .04, y + sgn * .2), z + .25),
                  F['waler'], root, col='metal_heavy', walkable=False)
        if side == 'S' and 'N' in spec['shoring']:
            for k in range(int((rf[2] - rf[0] - 1) / 2.4)):
                sx = rf[0] + 1.2 + k * 2.4
                for z in (zf + .72, zf + 1.72):
                    E.tube('EXT_TrenchStrut', (sx, rf[1] + .2, z), (sx, rf[3] - .2, z), .05, F['strut'], root, sides=8,
                           col='sheet_metal')
    return dict(side=side, sheets=n)


def collapse(root, spec, rims, side, F, rng):
    """A slumped bank: a broken lip of rim ground and a convex slump of mud and clods down into the pit."""
    za, ra = rims[0]
    zf, rf = rims[-1]
    if side == 'N':
        y_rim, y_toe, xs = ra[3], rf[3] - 1.2, (rf[0] + .6, rf[2] - .6)
    else:
        y_rim, y_toe, xs = ra[1], rf[1] + 1.2, (rf[0] + .6, rf[2] - .6)
    pts = []
    for k in range(9):
        x = xs[0] + (xs[1] - xs[0]) * k / 8
        pts += [(x + rng.uniform(-.2, .2), y_rim + rng.uniform(-.3, .3), rng.uniform(-.2, .15)),
                (x + rng.uniform(-.3, .3), (y_rim + y_toe) / 2 + rng.uniform(-.3, .3), zf + (0 - zf) * rng.uniform(.35, .55)),
                (x + rng.uniform(-.3, .3), y_toe + rng.uniform(-.4, .4), zf + .02)]
    bm = bmesh.new()
    for p in pts:
        bm.verts.new(p)
    bmesh.ops.convex_hull(bm, input=list(bm.verts))
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context='VERTS')
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    me = bpy.data.meshes.new('EXT_Pit_Collapse')
    bm.to_mesh(me)
    verts = [tuple(v.co) for v in bm.verts]
    bm.free()
    ob = bpy.data.objects.new('EXT_Pit_%s_Collapse' % spec['name'], me)
    bpy.context.scene.collection.objects.link(ob)
    C.bc.assign(ob, F['mud'])
    me.uv_layers.new(name='UVMap')
    E._uv_box(ob, 3.0)
    ob.parent = root
    ob['part'] = 'terrain/pits'
    E.hull_collision('EXT_Pit_%s_Collapse' % spec['name'], verts, 'soil', root, walkable=True)
    return dict(side=side, toe_y=round(y_toe, 2))


# ------------------------------------------------------------------------------------------------ heaps
def heap_points(spec, seed):
    name, x, y, L, W, H, yaw, fam, shape = spec
    rng = random.Random(seed)
    a = math.radians(yaw)
    ca, sa = math.cos(a), math.sin(a)
    profile = {'cone': [(0, 1), (.4, .72), (.75, .38), (.95, .1), (1, .02)],
               'windrow': [(0, 1), (.55, .7), (.92, .4), (1, .3)],
               'hill': [(0, 1), (.3, .86), (.62, .6), (.85, .32), (1, .12)],
               'tip': [(0, 1), (.5, .68), (.85, .3), (1, .12)]}[shape]
    pts = []
    for f, rad in profile:
        n = 14
        for k in range(n):
            t = 2 * math.pi * k / n
            wob = 1 + rng.uniform(-.08, .08) + .05 * math.sin(3 * t + seed)
            lx = L / 2 * rad * wob * math.cos(t) + (.08 * L * f if shape == 'tip' else 0)
            ly = W / 2 * rad * wob * math.sin(t)
            z = -.06 if f == 0 else H * f * rng.uniform(.96, 1.04)
            pts.append((x + ca * lx - sa * ly, y + sa * lx + ca * ly, z))
    return pts


def heaps(root, F):
    out = []
    for i, spec in enumerate(HEAP_SPECS):
        name, x, y, L, W, H, yaw, fam, shape = spec
        pts = heap_points(spec, 40 + i)
        bm = bmesh.new()
        for p in pts:
            bm.verts.new(p)
        bmesh.ops.convex_hull(bm, input=list(bm.verts))
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context='VERTS')
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        verts = [tuple(v.co) for v in bm.verts]
        me = bpy.data.meshes.new('EXT_Heap_' + name)
        bm.to_mesh(me)
        bm.free()
        ob = bpy.data.objects.new('EXT_SpoilMound_%d' % i, me)
        bpy.context.scene.collection.objects.link(ob)
        mat = F[fam]
        C.bc.assign(ob, mat)
        me.uv_layers.new(name='UVMap')
        E._uv_box(ob, mat.get('repeat_m', 3))
        C.bc.shade_smooth(ob, 40)
        ob.parent = root
        ob['part'] = 'terrain/mounds'
        co = E.hull_collision('EXT_SpoilMound_%d' % i, verts, 'gravel' if fam == 'gravel' else ('concrete' if fam == 'rubble' else 'soil'),
                              root, walkable=True)
        out.append(dict(name='EXT_SpoilMound_%d' % i, kind=name, family=fam, shape=shape, position=[x, y, 0],
                        nominal_size_m=[L, W, H], yaw_deg=yaw, collision=co.name, collision_volumes=1,
                        aabb=dict(min=[min(p[k] for p in verts) for k in range(3)], max=[max(p[k] for p in verts) for k in range(3)])))
    return out


def placements():
    """Rocks and rubble at the heaps' toes and in the pits, ladders, pumps, a mixer chute bucket."""
    rows = [
        ('rock_cluster', 321.2, 821.0, 0, 30, False), ('rock_cluster', 313.0, 828.4, 0, 200, False),
        ('rubble_cluster', 334.0, 812.0, 0, 15, False), ('rubble_cluster', 327.8, 817.6, 0, 110, False),
        ('rock_cluster', 335.6, 871.0, 0, 70, False), ('rubble_cluster', 478.4, 818.6, 0, 40, False),
        ('rock_cluster', 470.6, 893.6, 0, 160, False), ('rock_cluster', 468.4, 846.4, 0, 0, False),
        ('rubble_cluster', 318.0, 740.2, -1.8, 0, False), ('rock_cluster', 319.4, 810.4, -2.4, 50, False),
        ('rock_cluster', 458.6, 755.4, -3.0, 20, False),
        # Ladders against a pit wall (the ladder leans toward its front -Y; yaw turns that toward the wall).
        ('pit_ladder', 318.0, 738.6, -1.8, 0, False), ('pit_ladder', 464.9, 757.0, -3.0, 90, False),
        ('pit_ladder', 335.4, 855.5, -1.4, 90, False), ('pit_ladder', 459.0, 895.5, -2.2, 0, False),
        ('dewatering_pump', 464.6, 744.4, 0, 90, False), ('dewatering_pump', 465.6, 904.2, 0, 0, False),
    ]
    return rows


def build_pits(root):
    rng = random.Random(71)
    F = families()
    return [pit(root, spec, F, rng) for spec in PIT_SPECS]


def build_heaps(root):
    return heaps(root, families())
