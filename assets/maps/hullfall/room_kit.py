"""What the ship's rooms are built with, over the sheets of room_skins.py: round-cornered door frames and windows, the cove
round floor and ceiling, corner posts, a rail on brackets, holes where a panel was torn off with the ship's insides in them.

Metres from the room's own south-west corner, its floor at 0. `with part(name, pivot)` keeps a drawer or a door a node of
its own. The way of working (one sheet a wall, a part over every joint, contact shade, one export) is the harbour's
cabin.py; the shapes are hers. Importing it clears the scene.
"""
from contextlib import contextmanager
from math import atan2, cos, degrees, pi, sin, tau
from pathlib import Path
import sys
import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(ROOT/'tools')]
import blender_common as bc

scene = bc.reset_scene()
bpy.context.preferences.filepaths.save_version = 0
UP = Vector((0, 0, 1))


def lin(c):
    return tuple((v/12.92 if v <= .04045 else ((v+.055)/1.055)**2.4) for v in c)


def flat(name, rgb, rough=.5, metal=0., glow=0.):
    """A plain colour as the eye sees it."""
    c = lin(rgb)
    return bc.material('Hr_'+name, c, rough, metal, emission=c if glow else None, emission_strength=glow)


steel, edge, iron, tar = flat('Steel', (.53, .54, .54), .32, .7), flat('Edge', (.70, .69, .66), .3, .7), flat('Iron', (.23, .26, .29), .42, .5), flat('Gasket', (.07, .085, .095), .9)
deep, coral, brass = flat('Deep', (.12, .20, .25), .5, .1), flat('Coral', (.84, .33, .24), .45), flat('Brass', (.72, .55, .27), .36, .6)
cream, paper, linen, rubber = flat('Cream', (.86, .845, .78), .5), flat('Paper', (.88, .86, .78), .9), flat('Linen', (.76, .77, .72), .95), flat('Rubber', (.16, .18, .19), .85)
ice, amber, foam, leaf = flat('Ice', (.50, .68, .72), .6), flat('Amber', (.90, .60, .20), .5), flat('Foam', (.56, .49, .36), .95), flat('Leaf', (.24, .45, .36), .6)
lamp, dead, led = flat('Lamp', (1., .90, .72), .3, 0., 9.), flat('Tube', (.62, .66, .64), .35), flat('Ready', (.30, .95, .80), .3, 0., 5.)


def glass(name='Glass', tint=(.45, .60, .62), alpha=.30):
    m = bc.material('Hr_'+name, lin(tint), .06)
    bc._principled(m).inputs['Alpha'].default_value = alpha
    m.surface_render_method = 'BLENDED'
    m.use_backface_culling = False
    return m


def skin(s):
    """A sheet of room_skins.py as a material."""
    m = bc.material('Hr_'+s['name'], (1, 1, 1), .6)
    nt, bs = m.node_tree, bc._principled(m)

    def image(slot, rgb, srgb=False):
        h, w = rgb.shape[:2]
        im = bpy.data.images.new(s['name']+'_'+slot, w, h, alpha=False)
        if not srgb:
            im.colorspace_settings.name = 'Non-Color'
        im.pixels.foreach_set(np.dstack((np.clip(rgb, 0, 1), np.ones((h, w), 'f'))).astype('f').ravel())
        im.pack()
        n = nt.nodes.new('ShaderNodeTexImage')
        n.image = im
        return n.outputs[0]
    nt.links.new(image('albedo', s['albedo'], True), bs.inputs['Base Color'])
    if s['relief'] is None:
        bs.inputs['Roughness'].default_value, bs.inputs['Metallic'].default_value = s['surface']
        return m
    nm, ch = nt.nodes.new('ShaderNodeNormalMap'), nt.nodes.new('ShaderNodeSeparateColor')
    nt.links.new(image('relief', s['relief']), nm.inputs['Color'])
    nt.links.new(nm.outputs[0], bs.inputs['Normal'])
    nt.links.new(image('surface', s['surface']), ch.inputs[0])
    nt.links.new(ch.outputs[1], bs.inputs['Roughness'])
    nt.links.new(ch.outputs[2], bs.inputs['Metallic'])
    return m


# ------------------------------------------------------------------------------------------------ shapes
def box(c, size, mat, r=0., rot=(0, 0, 0)):
    return bc.box(mat.name, size, c, mat=mat, bevel=r, segments=1 if r < .02 else 2, rot=rot)


def rod(a, b, r, mat, sides=12, bev=0., r2=None):
    a, b = Vector(a), Vector(b)
    o = bc.cylinder(mat.name, r, (b-a).length, (a+b)*.5, verts=sides, mat=mat, bevel=bev, radius2=r2)
    o.rotation_euler = (b-a).to_track_quat('Z', 'Y').to_euler()
    return o


def ball(c, r, mat, scale=(1, 1, 1), n=16):
    return bc.sphere(mat.name, r, c, scale, n, n//2, mat=mat)


def mesh(verts, faces, mat, uvs=None, smooth=False):
    me = bpy.data.meshes.new(mat.name)
    me.from_pydata([tuple(v) for v in verts], [], faces)
    me.materials.append(mat)
    layer = me.uv_layers.new(name='UVMap')
    if uvs:
        for l in me.loops:
            layer.data[l.index].uv = uvs[l.vertex_index]
    if smooth:
        for p in me.polygons:
            p.use_smooth = True
    o = bpy.data.objects.new(mat.name, me)
    scene.collection.objects.link(o)
    return o


def quad(pts, mat, uvs=None):
    """Four corners in turn, its front where they run anticlockwise."""
    return mesh(pts, [(0, 1, 2, 3)], mat, uvs or [(0, 0), (1, 0), (1, 1), (0, 1)])


def run(points, r, mat, closed=False, sides=1):
    d = bpy.data.curves.new('Run', 'CURVE')
    d.dimensions, d.bevel_depth, d.bevel_resolution = '3D', r, 0 if r < .009 else sides
    d.use_fill_caps = True
    s = d.splines.new('POLY')
    s.points.add(len(points)-1)
    for p, c in zip(s.points, points):
        p.co = (*c, 1)
    s.use_cyclic_u = closed
    o = bpy.data.objects.new(mat.name, d)
    scene.collection.objects.link(o)
    d.materials.append(mat)
    return o


def hang(a, b, drop, r, mat, n=9):
    """A cable from a to b with some slack."""
    a, b = Vector(a), Vector(b)
    return run([a.lerp(b, i/(n-1))-UP*(drop*4*(i/(n-1))*(1-i/(n-1))) for i in range(n)], r, mat)


def rrect(x0, y0, x1, y1, r, n=5, foot=True):
    """A box's outline with round corners, anticlockwise from its lower left; foot=False leaves the lower two square."""
    out = []
    for k, (cx, cy) in enumerate(((x1-r, y0+r), (x1-r, y1-r), (x0+r, y1-r), (x0+r, y0+r))):
        if not foot and k in (0, 3):
            out.append((x1, y0) if k == 0 else (x0, y0))
            continue
        for i in range(n+1):
            a = (k-1)*pi/2+i*pi/2/n
            out.append((cx+r*cos(a), cy+r*sin(a)))
    return out


def slab(outline, o, u, v, thick, mat, bevel=.006):
    """An outline (a, b) in the plane of u and v at o, `thick` deep on the far side of u x v."""
    o, u, v = Vector(o), Vector(u), Vector(v)
    w = u.cross(v)
    bm = bmesh.new()
    f = bm.faces.new([bm.verts.new(o+u*a+v*b) for a, b in outline])
    g = bmesh.ops.extrude_face_region(bm, geom=[f])
    bmesh.ops.translate(bm, vec=-w*thick, verts=[e for e in g['geom'] if isinstance(e, bmesh.types.BMVert)])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(mat.name)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(mat.name, me)
    scene.collection.objects.link(ob)
    if bevel:
        bc.add_bevel(ob, bevel, 1 if bevel < .02 else 3, angle=50)
    return bc._finish(ob, mat.name, None, mat, 40)


def sweep(section, path, mat, closed=False, smooth=True, up=UP):
    """A section (out, up) carried along a path in a plane; `out` points to the right of the way it goes."""
    n, m = len(path), len(section)
    pts = [Vector(p) for p in path]
    up = Vector(up)
    verts = []
    for i, p in enumerate(pts):
        a = (p-pts[i-1]).normalized() if i or closed else None
        b = (pts[(i+1) % n]-p).normalized() if i < n-1 or closed else None
        t = (a+b).normalized() if a and b else (a or b)
        out = t.cross(up).normalized()
        k = 1/max(.3, t.dot(b or a))
        verts += [p+out*(q*k)+up*z for q, z in section]
    faces = [(i*m+j, i*m+(j+1) % m, (i+1) % n*m+(j+1) % m, (i+1) % n*m+j) for i in range(n if closed else n-1) for j in range(m)]
    if not closed:
        faces += [tuple(range(m)), tuple(range((n-1)*m, n*m))[::-1]]
    o = mesh(verts, faces, mat)
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(o.data)
    bm.free()
    if smooth:
        bc.shade_smooth(o, 38)
    return o


def ring(inner, outer, o, u, v, front, back, mat, bevel=.008):
    """A frame between two outlines of as many points, from `front` to `back` along u x v."""
    o, u, v = Vector(o), Vector(u), Vector(v)
    w = u.cross(v)
    n = len(inner)
    verts = [o+u*a+v*b+w*d for d in (front, back) for line in (inner, outer) for a, b in line]
    f = []
    for i in range(n):
        j = (i+1) % n
        f += [(i, j, n+j, n+i), (2*n+i, 3*n+i, 3*n+j, 2*n+j), (i, 2*n+i, 2*n+j, j), (n+i, n+j, 3*n+j, 3*n+i)]
    ob = mesh(verts, f, mat)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data)
    bm.free()
    if bevel:
        bc.add_bevel(ob, bevel, 2, angle=50)
    return bc._finish(ob, mat.name, None, mat, 40)


# ------------------------------------------------------------------------------------------------ parts, signs, finishes
PARTS, FINISH = {}, {}


@contextmanager
def part(name, pivot):
    before = set(scene.objects)
    yield
    PARTS[name] = (Vector(pivot), [o for o in scene.objects if o not in before])


@contextmanager
def set_down(o, turn=0., lean=(0., 0.)):
    """What is made inside was drawn about (0, 0, 0): set it down at o, turned to the left by `turn` degrees."""
    before, named = set(scene.objects), set(PARTS)
    yield
    m = Matrix.Translation(Vector(o)) @ Matrix.Rotation(turn*pi/180, 4, 'Z') @ Matrix.Rotation(lean[0]*pi/180, 4, 'X') @ Matrix.Rotation(lean[1]*pi/180, 4, 'Y')
    for ob in scene.objects:
        if ob not in before:
            ob.matrix_basis = m @ ob.matrix_basis
    for n in set(PARTS)-named:
        p, obs = PARTS[n]
        PARTS[n] = (m @ p, obs)


class Signs:
    def __init__(s, mat, rows, cols):
        s.mat, s.rows, s.cols = mat, rows, cols

    def plate(s, i, c, n, w, h, tilt=0., up=None):
        c, n = Vector(c), Vector(n)
        up = Vector(up) if up else (Vector((0, 1, 0)) if abs(n.z) > .9 else UP)
        side = up.cross(n).normalized()
        a = tilt*pi/180
        up, side = up*cos(a)-side*sin(a), side*cos(a)+up*sin(a)
        r, k = divmod(i, s.cols)
        uv = [((k+.004+.992*p)/s.cols, (r+.011+.978*q)/s.rows) for p, q in ((0, 0), (1, 0), (1, 1), (0, 1))]
        return quad([c+side*((p-.5)*w)+up*((q-.5)*h) for p, q in ((0, 0), (1, 0), (1, 1), (0, 1))], s.mat, uv)

    def panel(s, i, c, n, w, h, frame, r=.03):
        """A plate on its round-cornered backing, four bolts."""
        c, n = Vector(c), Vector(n)
        side = UP.cross(n)
        slab(rrect(-w/2, -h/2, w/2, h/2, r), c+n*.03, side, UP, .03, frame, .005)
        s.plate(i, c+n*.0315, n, w-.05, h-.04)
        for a in (-1, 1):
            for b in (-1, 1):
                q = c+side*(a*(w/2-.014))+UP*(b*(h/2-.014))+n*.03
                rod(q, q+n*.004, .006, edge, 6)


def finish(mat, size=1.84):
    FINISH[mat.name] = size
    return mat


# ------------------------------------------------------------------------------------------------ the shell
class Wall:
    """One wall seen from inside: u from its left, v out into the room, z up."""

    def __init__(s, o, d, length, h, mat, holes=(), gone=(), thick=.3):
        s.o, s.d, s.n, s.length, s.h, s.holes, s.gone = Vector(o), Vector((*d, 0)), Vector((d[1], -d[0], 0)), length, h, list(holes), list(gone)
        cuts = s.holes+s.gone
        us = sorted({0., length, *[q for c in cuts for q in c[:2]]})
        for a, b in zip(us, us[1:]):
            over = sorted((c[2], c[3]) for c in cuts if c[0] < (a+b)/2 < c[1])
            z = 0.
            for lo, hi in [*over, (h, h)]:
                if lo > z+.001:
                    quad([s.p(a, 0, z), s.p(b, 0, z), s.p(b, 0, lo), s.p(a, 0, lo)], mat, [(a/length, z/h), (b/length, z/h), (b/length, lo/h), (a/length, lo/h)])
                z = max(z, hi)

    def p(s, u, v, z):
        return s.o+s.d*u+s.n*v+UP*z

    def beam(s, u, v, z, w, dd, h, mat, r=.004):
        size = (abs(s.d.x)*w+abs(s.n.x)*dd, abs(s.d.y)*w+abs(s.n.y)*dd, h)
        return box(s.p(u, v, z), size, mat, r)

    def slab(s, outline, v, thick, mat, bevel=.006):
        return slab(outline, s.p(0, v, 0), s.d, UP, thick, mat, bevel)

    def frame(s, hole, mat, seal=tar, r=.2, wide=.11, out=.055, thick=.3, trim=coral, bolts=True):
        """A round-cornered frame through the wall: a face plate, a seal, a trim line. A door's has a sill to step over."""
        a, b, lo, hi = hole
        door = lo < .02
        inner = rrect(a, lo, b, hi, r, 5, not door)
        outer = rrect(a-wide, lo-(0 if door else wide), b+wide, hi+wide, r*.55, 5, not door)
        inner2, outer2 = rrect(a-.012, lo-(0 if door else .012), b+.012, hi+.012, r, 5, not door), rrect(a-.034, lo-(0 if door else .034), b+.034, hi+.034, r, 5, not door)
        ring(inner, outer, s.p(0, 0, 0), s.d, UP, out, -thick, mat)
        ring(inner2, outer2, s.p(0, 0, 0), s.d, UP, out+.010, out-.01, seal, .003)
        if trim:
            q = wide-.026
            ring(rrect(a-q, lo-(0 if door else q), b+q, hi+q, r*.6, 5, not door), rrect(a-q-.012, lo-(0 if door else q+.012), b+q+.012, hi+q+.012, r*.6, 5, not door), s.p(0, 0, 0), s.d, UP, out+.004, out-.01, trim, 0)
        if bolts:
            for u in (a-wide*.55, b+wide*.55):
                n = max(2, round((hi-lo)/.5))
                for i in range(n):
                    z = lo+.16+(hi-lo-.32)*i/(n-1)
                    rod(s.p(u, out-.002, z), s.p(u, out+.007, z), .011, edge, 6)
        if door:
            s.beam((a+b)/2, out/2-thick/2, .012, b-a, thick+out, .024, steel, .003)
            for i in range(5):
                s.beam((a+b)/2, .03-i*.055, .0265, b-a-.12, .014, .006, tar, 0)

    def rail(s, a, b, z, mat, hold=steel, gap=.075):
        run([s.p(a, .012, z), s.p(a, gap*.7, z), s.p(a+.035, gap, z), s.p(b-.035, gap, z), s.p(b, gap*.7, z), s.p(b, .012, z)], .019, mat, sides=2)
        n = max(2, round((b-a)/.8)+1)
        for i in range(n):
            u = a+.14+(b-a-.28)*i/(n-1)
            rod(s.p(u, .0, z-.05), s.p(u, gap, z-.012), .009, hold, 8)
            rod(s.p(u, .0, z-.05), s.p(u, .008, z-.05), .028, hold, 12)

    def torn(s, hole, seed=1, thick=.24, back=deep, ribs=steel, cables=(coral, rubber, brass)):
        """Where a panel was taken off: the frames, the lagging and the lines behind it, the panel's bent lip."""
        a, b, lo, hi = hole
        g = np.random.default_rng(seed)
        quad([s.p(a, -thick, lo), s.p(b, -thick, lo), s.p(b, -thick, hi), s.p(a, -thick, hi)], back)
        for z, n in ((lo, 1), (hi, -1)):
            quad([s.p(a, 0, z), s.p(b, 0, z), s.p(b, -thick, z), s.p(a, -thick, z)][::n], tar)
        for u, n in ((a, -1), (b, 1)):
            quad([s.p(u, 0, lo), s.p(u, -thick, lo), s.p(u, -thick, hi), s.p(u, 0, hi)][::n], tar)
        k = max(1, round((b-a)/.42))
        for i in range(k+1):                                    # ribs, their lightening holes
            u = a+.05+(b-a-.10)*i/k
            s.beam(u, -thick+.07, (lo+hi)/2, .03, .13, hi-lo, ribs, .003), s.beam(u, -thick+.13, (lo+hi)/2, .075, .012, hi-lo, ribs, .003)
        for i in range(k):                                      # lagging in some bays, slumped
            u0, u1 = a+.08+(b-a-.10)*i/k, a+.02+(b-a-.10)*(i+1)/k
            top = lo+(hi-lo)*g.uniform(.35, .95)
            slab(rrect(u0, lo+.01, u1, top, .05, 3), s.p(0, -thick+.075, 0), s.d, UP, .07, foam, .015)
            for z in np.arange(lo+.12, top-.05, .16):           # quilted
                s.beam((u0+u1)/2, -thick+.075, z, u1-u0-.03, .006, .008, tar, 0)
        for i in range(5):
            z = lo+(hi-lo)*(.16+.17*i)+g.uniform(-.02, .02)
            run([s.p(a+(b-a)*t, -.055-.02*(i % 2)-.018*sin(t*7+i), z-.03*sin(pi*t)) for t in np.linspace(0, 1, 7)], (.013, .009, .017)[i % 3], cables[i % 3])
        for (p, q, r0, t0) in ((a, b, lo, 0), (a, b, hi, 1)):   # the clips that held it
            for u in np.linspace(a+.12, b-.12, 3):
                s.beam(u, .004, r0+(.012 if t0 == 0 else -.012), .05, .016, .03, edge, .003)

    def corner(s, h, mat, r=.10, side=0):
        """A hollow quarter post in the corner at this wall's left end (or its right one)."""
        u, k = (0, 1) if side == 0 else (s.length, -1)
        arc = [(r*(1-cos(t)), r*(1-sin(t))) for t in np.linspace(0, pi/2, 7)]
        vs = [s.p(u+k*(p), q, z) for z in (0, h) for p, q in arc]
        f = [(i, i+1, 8+i, 7+i)[::(1 if k > 0 else -1)] for i in range(6)]
        o = mesh(vs, f, mat, smooth=True)
        for p, q in (arc[0], arc[-1]):
            rod(s.p(u+k*(p+(.004 if p < .01 else 0)), q+(.004 if q < .01 else 0), .1), s.p(u+k*(p+(.004 if p < .01 else 0)), q+(.004 if q < .01 else 0), h-.1), .006, steel, 6)
        return o


def coving(path, z, r, mat, lip=None, down=False, closed=True):
    """The quarter round where floor or ceiling meets the walls: path runs along the walls with the room on its right."""
    k = -1 if down else 1
    sec = [(0, 0), *[(r*(1-cos(t)), k*r*(1-sin(t))) for t in np.linspace(0, pi/2, 6)][::-1]]
    o = sweep(sec, [(x, y, z) for x, y in path], mat, closed)
    if lip:
        sweep([(0, k*(r-.004)), (.009, k*(r-.004)), (.009, k*(r+.016)), (0, k*(r+.016))], [(x, y, z) for x, y in path], lip, closed, False)
    return o


# ------------------------------------------------------------------------------------------------ out of Blender
def lay():
    for ob in scene.objects:
        if ob.type != 'MESH' or not ob.data.materials or ob.data.materials[0].name not in FINISH:
            continue
        size, me = FINISH[ob.data.materials[0].name], ob.data
        uv = me.uv_layers.active or me.uv_layers.new(name='UVMap')
        for f in me.polygons:
            i = max(range(3), key=lambda j: abs(f.normal[j]))
            a, c = [(1, 2), (0, 2), (0, 1)][i]
            for k in f.loop_indices:
                q = me.vertices[me.loops[k].vertex_index].co+ob.location
                uv.data[k].uv = (q[a]/size, q[c]/size)


def merge(label):
    """One mesh for all that stands still, one for each part."""
    lay()
    groups = {label: [o for o in scene.objects if o.type in ('MESH', 'CURVE') and not any(o in obs for _, obs in PARTS.values())]}
    groups.update({k: obs for k, (_, obs) in PARTS.items()})
    made = []
    for name, obs in groups.items():
        bpy.ops.object.select_all(action='DESELECT')
        for o in obs:
            o.select_set(True)
        bpy.context.view_layer.objects.active = next(o for o in obs if o.type == 'MESH')
        bpy.ops.object.convert(target='MESH')
        bpy.ops.object.join()
        o = bpy.context.object
        o.name = o.data.name = name
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        made.append(o)
    bpy.context.view_layer.update()
    for o in made:
        o.data.calc_loop_triangles()
    print(label, sum(len(o.data.loop_triangles) for o in made), 'triangles,', len({m.name for o in made for m in o.data.materials}), 'materials,', len(made)-1, 'parts')
    return made


def shade(objs):
    """Short-range shadow where parts meet, in the vertex colours; the sheets carry their own."""
    from mathutils.bvhtree import BVHTree
    verts, faces = [], []
    for o in objs:
        n = len(verts)
        verts += [o.matrix_world @ v.co for v in o.data.vertices]
        faces += [[n+i for i in p.vertices] for p in o.data.polygons]
    tree = BVHTree.FromPolygons(verts, faces)
    rays = [Vector((r*cos(i*2.4), r*sin(i*2.4), (1-r*r)**.5)) for i in range(12) for r in [((i+.5)/12)**.5]]
    for o in objs:
        me = o.data
        ao = me.color_attributes.new(name='Contact', type='BYTE_COLOR', domain='POINT')
        me.color_attributes.active_color = ao
        skip = {v for f in me.polygons if f.area > .35 for v in f.vertices}
        for i, v in enumerate(me.vertices):
            t = 1.
            if i not in skip:
                turn, start = v.normal.to_track_quat('Z', 'Y'), o.matrix_world @ v.co+v.normal*.004
                for ray in rays:
                    hit = tree.ray_cast(start, turn @ ray, .19)[3]
                    if hit is not None:
                        t -= (1-hit/.19)*.05
            ao.data[i].color = (t, t, t, 1)


def export(made, slug, budget, at, tilt, turn=0.):
    """The game's model: set down at `at`, turned by `turn`, in a ship that lies over by `tilt`, each part's node on its own hinge or slide."""
    shade(made)
    put, n = tilt.to_4x4() @ Matrix.Translation(Vector(at)) @ Matrix.Rotation(turn*pi/180, 4, 'Z'), 0
    for o in made:
        pivot = PARTS[o.name][0] if o.name in PARTS else Vector((0, 0, 0))
        still = o.name not in PARTS                             # what stands still is written in the part's own frame
        if still:
            o.data.transform(put)
        else:
            o.data.transform(Matrix.Translation(-pivot))
            o.matrix_world = put @ Matrix.Translation(pivot)
        o.modifiers.new('Triangles', 'TRIANGULATE')
        n += len(o.data.loop_triangles)
    assert n < budget, n
    bpy.ops.object.select_all(action='DESELECT')
    for o in made:
        o.select_set(True)
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/(slug+'.blend')), compress=True)
    bpy.ops.export_scene.gltf(filepath=str(ROOT/'game/assets/maps/hullfall'/(slug+'.glb')), export_format='GLB', use_selection=True, export_apply=True,
                              export_yup=True, export_tangents=True, export_vertex_color='ACTIVE')
