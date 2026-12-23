"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/harbour_front/outdoors.py [-- picture.png]

What stands in the port's open air and its long halls, each modelled once and set down by the game wherever the map has
one (art/src/outdoors.rs): the floodlight mast, the street lamp, the gate canopy's column, the pallet racks and the
trees; the gate's booths and canopy, the port's wind screens, and its planters, bushes and hedges. A tree is 5.9 m tall on a trunk of 0.2 m radius (the game scales it) and has a simple `-far` shape too. The mast
looks along +x. Origins are on the ground: a trunk's or pole's middle, the rack's south-west corner."""
from math import cos, pi, sin
from pathlib import Path
import sys
import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector, noise

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fitkit
import vertex_tint
from fitkit import C, Pen, TILE, lin, materials, surface
from fittings import X, Y, Z, carton, crate, keyboard, monitor, mug, pallet, paper, prints, stack

ROOT = HERE.parents[2]
C.update(fitkit.hexes(galv='b4bcc0', bark='7a5b42', barkdark='54402f', foliage='5d8f3f', foliage2='6f9f42', moss='47803f',
                      blossom='e9a3b1', blossom2='f3c6c4', wrap='c9d6d8', sack='c3ad84', rackblue='2f62a8', concrete='b3b0a5', screengreen='5f7f62'))


# ------------------------------------------------------------------------------------------------ trees
def leaves(n=1024):
    """A tile of overlapping leaves, painted near white so that a crown's vertex colours tint it."""
    r = np.random.default_rng(21)
    tone, high = np.full((n, n), .40, 'f'), np.zeros((n, n), 'f')
    for i in range(5200):
        a, b = r.uniform(17, 27), r.uniform(8, 12)
        t = r.uniform(0, 2*pi)
        q = int(a)+2
        y, x = np.mgrid[-q:q+1, -q:q+1].astype('f')
        u, v = x*cos(t)+y*sin(t), -x*sin(t)+y*cos(t)
        w = b*np.clip(1-(u/a)**2, 0, 1)**.8                      # pointed at both ends
        inside = np.abs(v) < w
        cy, cx = r.integers(0, n, 2)
        yy, xx = (np.arange(-q, q+1)+cy) % n, (np.arange(-q, q+1)+cx) % n
        g = np.ix_(yy, xx)
        depth = i/5200
        k = .60+.36*depth+r.uniform(-.07, .07)+.05*(u/a)-.05*(np.abs(v) < 1.1)
        tone[g] = np.where(inside, k, tone[g])
        high[g] = np.where(inside, depth*3+1.6*(1-(v/np.maximum(w, 1))**2), high[g])
    rgb = np.dstack((tone*1.02, tone, tone*.9))
    m = surface('leaves', rgb, high*.5, np.full((n, n), .82, 'f')-.1*tone, np.zeros((n, n), 'f'))
    m.use_backface_culling = False
    return m


def bark(n=512):
    s = (n, n)
    ridge = fitkit.noise(s, 40, 5)*.7+fitkit.noise(s, 80, 12)*.3
    crack = np.clip((.42-ridge)*5, 0, 1)
    t = .95-.42*crack+.12*(fitkit.noise(s, 9, 9)-.5)
    return surface('bark', np.dstack((t, t*.98, t*.95)), ridge*5, .88+0*t, 0*t)


class Soft:
    """Smooth shapes with a normal at every vertex."""
    def __init__(self):
        self.v, self.n, self.c, self.uv, self.f, self.m = [], [], [], [], [], []

    def add(self, verts, normals, tints, uvs, faces, mat):
        k = len(self.v)
        self.v += verts
        self.n += normals
        self.c += tints
        self.uv += uvs
        self.f += [tuple(i+k for i in f) for f in faces]
        self.m += [mat]*len(faces)

    def limb(self, pts, radii, sides, tint='bark'):
        pts = [Vector(p) for p in pts]
        v, n, c, uv, f = [], [], [], [], []
        run = 0.
        for i, (p, r) in enumerate(zip(pts, radii)):
            d = (pts[min(i+1, len(pts)-1)]-pts[max(i-1, 0)]).normalized()
            a = Vector((1, 0, 0))-d*d.x
            a.normalize()
            b = d.cross(a)
            run += (p-pts[i-1]).length if i else 0
            for j in range(sides+1):
                t = 2*pi*j/sides
                o = a*cos(t)+b*sin(t)
                v.append(p+o*r)
                n.append(o)
                c.append(lin(tint, .72+.3*min(1, p.z/2)))
                uv.append((round(max(radii)*2*pi/.5+.5)*.5*j/sides, run/TILE*2))
        for i in range(len(pts)-1):
            for j in range(sides):
                q = i*(sides+1)+j
                f.append((q, q+1, q+sides+2, q+sides+1))
        self.add(v, n, c, uv, f, 'bark')

    def crown(self, lobes, near, salt, greens):
        """Lumps of leaves: `lobes` of (middle, radii, tone); what is inside another lump is left out."""
        r = np.random.default_rng(salt)
        low = min(c[2]-q[2] for c, q, _ in lobes)
        top = max(c[2]+q[2] for c, q, _ in lobes)
        heart = sum((Vector(c) for c, _, _ in lobes), Vector())/len(lobes)
        within = lambda p, i: any(j != i and sum(((p[k]-c[k])/q[k])**2 for k in range(3)) < .72 for j, (c, q, _) in enumerate(lobes))
        for i, (c, q, tone) in enumerate(lobes):
            c, q = Vector(c), Vector(q)
            bm = bmesh.new()
            bmesh.ops.create_icosphere(bm, subdivisions=3 if near else 1+(max(q) > 1.1), radius=1.)
            v, n, t, uv = [], [], [], []
            for p in bm.verts:
                d = p.co.normalized()
                bump = 1+.20*noise.noise(d*1.9+Vector((salt+i*3.1, 0, 0)))+(.11*noise.noise(d*5+Vector((0, salt+i, 0))) if near else 0)
                at = c+Vector((d.x*q.x, d.y*q.y, d.z*q.z*(.8 if d.z < 0 else 1)))*bump
                out = (Vector((d.x/q.x, d.y/q.y, d.z/q.z)).normalized()*.7+(at-heart).normalized()*.4).normalized()
                up = (at.z-low)/(top-low)
                shade = .50+.52*up+.10*out.z+.12*noise.noise(at*1.3)
                v.append(at)
                n.append(out)
                mix = min(1, max(0, .5*tone+.6*up-.1))
                a, b = lin(greens[0]), lin(greens[1])
                t.append(tuple((x*(1-mix)+y*mix)*shade for x, y in zip(a, b)))
                uv.append(None)
            faces = [[x.index for x in f.verts] for f in bm.faces if not all(within(v[x.index], i) for x in f.verts)]
            # a texture direction for each face: its vertices apart, so that no leaf is pulled across a seam
            V, N, T, U, F = [], [], [], [], []
            seen = {}
            for f in faces:
                m = sum((n[x] for x in f), Vector())
                ax = max(range(3), key=lambda k: abs(m[k]))
                g = []
                for x in f:
                    if (x, ax) not in seen:
                        seen[x, ax] = len(V)
                        V.append(v[x])
                        N.append(n[x])
                        T.append(t[x])
                        w = [v[x][k] for k in range(3) if k != ax]
                        U.append((w[0]/TILE*1.25+i*.37, w[1]/TILE*1.25+i*.61))
                    g.append(seen[x, ax])
                F.append(g)
            self.add(V, N, T, U, F, 'leaves')
            bm.free()
            # sprays of leaves standing out of the lump, so its edge is not a ball's
            for k in range(int((46 if near else 7)*max(q))):
                d = Vector(r.normal(size=3)).normalized()
                p = c+Vector((d.x*q.x, d.y*q.y, d.z*q.z*(.8 if d.z < 0 else 1)))*.97
                if within(p, i):
                    continue
                s = r.uniform(.16, .30)*(1 if near else 1.9)*min(1, .25+.75*max(q))
                side = d.cross(Vector(r.normal(size=3))).normalized()
                out = (d*.75+side.cross(d)*r.uniform(-.8, .8)+Vector((0, 0, -.25))).normalized()
                up = (p.z-low)/(top-low)
                shade = (.58+.55*up)*r.uniform(.86, 1.14)
                mix = min(1, max(0, .5*tone+.6*up))
                a, b = lin(greens[0]), lin(greens[1])
                tint = tuple((x*(1-mix)+y*mix)*shade for x, y in zip(a, b))
                pts = [p-out*s*.3, p+out*s*.35+side*s*.42, p+out*s, p+out*s*.35-side*s*.42]
                o = r.random(2)
                w = s/TILE*1.25
                nn = (d+Vector((0, 0, .3))).normalized()
                self.add(pts, [nn]*4, [tint]*4, [(o[0], o[1]), (o[0]+w, o[1]+w*.5), (o[0], o[1]+w*1.3), (o[0]-w, o[1]+w*.5)], [(0, 1, 2, 3)], 'leaves')

    def build(self, name, mats):
        used = [m for m in ('bark', 'leaves') if m in self.m]
        me = bpy.data.meshes.new(name)
        me.from_pydata(self.v, [], self.f)
        for m in used:
            me.materials.append(mats[m])
        for p, m in zip(me.polygons, self.m):
            p.material_index = used.index(m)
            p.use_smooth = True
        layer = me.uv_layers.new(name='UVMap')
        for loop in me.loops:
            layer.data[loop.index].uv = self.uv[loop.vertex_index]
        ca = me.color_attributes.new(name='Tint', type='FLOAT_COLOR', domain='POINT')
        me.color_attributes.active_color = ca
        ca.data.foreach_set('color', np.array([(*c, 1.) for c in self.c], 'f').ravel())
        me.normals_split_custom_set_from_vertices([tuple(n) for n in self.n])
        ob = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(ob)
        return ob, sum(len(f)-2 for f in self.f)


def shrubs():
    """The planter's shrubs, the round bush and a length of hedge, in their boxes' own corners."""
    p, b, h = Soft(), Soft(), Soft()
    p.crown([((.55, .5, .98), (.44, .38, .42), .2), ((1.42, .48, 1.0), (.46, .38, .44), .3), ((1.0, .54, 1.2), (.44, .38, .40), .9)], True, 31, GREEN)
    b.crown([((.65, .80, .52), (.60, .58, .56), .2), ((1.22, .72, .46), (.50, .50, .48), .1), ((.92, .85, .82), (.50, .48, .42), .9)], True, 32, DEEP)
    h.crown([((.35+k*.575, .475+.03*(-1)**k, .66), (.47, .42, .60), .2+.25*(k % 3)) for k in range(5)], True, 33, DEEP)
    return {'PlanterGreen': p, 'Bush': b, 'Hedge': h}


def Planter(m):
    """A cast trough of 2.0 x 1.0 m with a coping, earth in it."""
    m.box((.06, .06, 0), (1.94, .94, .05), 'iron', 'stone', 0)
    m.box((.0, .0, .04), (2., 1., .50), 'concrete', 'stone', .03)
    for x in (.5, 1., 1.5):
        for y, s in ((0, -1), (1., 1)):
            m.box((x-.012, y-.004, .08), (x+.012, y+.004, .46), 'iron', 'stone', 0)
    for lo, hi in (((-.03, -.03, .48), (2.03, .11, .58)), ((-.03, .89, .48), (2.03, 1.03, .58)), ((-.03, .11, .48), (.11, .89, .58)), ((1.89, .11, .48), (2.03, .89, .58))):
        m.box(lo, hi, 'stone', 'stone', .015)
    m.box((.10, .10, .50), (1.90, .90, .545), 'barkdark', 'bark', .0)


GREEN, DEEP, PINK = ('moss', 'foliage2'), ('moss', 'foliage'), ('blossom', 'blossom2')
TREES = {
    # trunk and limbs as (points, radii); lumps as (middle, radii, how light)
    'TreeBroad': ([([(0, 0, -.3), (.02, 0, .25), (-.03, .04, 1.2), (.05, 0, 2.4), (.02, 0, 3.6)], (.31, .21, .17, .14, .05)),
                   ([(0, .02, 1.5), (.55, .25, 2.2), (.95, .4, 2.9)], (.10, .07, .03)), ([(0, .02, 1.7), (-.5, .35, 2.4), (-.85, .6, 3.)], (.10, .06, .03)),
                   ([(.02, 0, 1.9), (.05, -.5, 2.5), (.1, -.95, 3.)], (.09, .06, .03))],
                  [((0, 0, 3.7), (1.45, 1.4, 1.25), .3), ((.95, .35, 3.1), (1.0, .95, .85), .1), ((-.85, .6, 3.2), (1.05, 1., .9), .2),
                   ((.1, -.95, 3.15), (1.05, .95, .85), .1), ((-.75, -.55, 3.9), (.95, .95, .85), .5), ((.5, -.25, 4.7), (1.05, 1., .95), .9),
                   ((-.25, .5, 4.9), (.95, .95, .95), 1.)], GREEN),
    'TreeWide': ([([(0, 0, -.3), (-.02, 0, .25), (.05, -.03, .95), (.22, -.05, 1.9), (.65, -.1, 3.1)], (.32, .21, .18, .13, .04)),
                  ([(.03, 0, .9), (-.35, .15, 1.8), (-.85, .3, 2.9)], (.14, .11, .04)), ([(.15, 0, 1.6), (.2, .55, 2.4), (.15, .95, 3.)], (.09, .06, .03))],
                 [((.75, -.15, 3.35), (1.25, 1.2, 1.0), .3), ((-.9, .3, 3.2), (1.15, 1.1, .95), .2), ((.15, 1.0, 3.35), (1.05, .95, .85), .2),
                  ((-.1, -.85, 3.2), (1.05, .95, .8), .0), ((.45, .25, 4.45), (1.15, 1.1, .95), .9), ((-.6, -.05, 4.35), (1.05, 1., .85), .7),
                  ((.05, .1, 5.05), (.8, .8, .75), 1.)], GREEN),
    'TreeTall': ([([(0, 0, -.3), (0, 0, .25), (.03, .02, 1.6), (0, 0, 3.6), (0, 0, 5.)], (.28, .19, .15, .09, .03))],
                 [((0, 0, 2.5), (.92, .9, .95), .0), ((.15, .1, 3.3), (.98, .95, .95), .3), ((-.12, -.08, 4.1), (.82, .85, .9), .6),
                  ((.05, .05, 4.85), (.58, .58, .95), 1.)], DEEP),
    'TreeBlossom': ([([(0, 0, -.3), (.02, 0, .25), (.2, .06, 1.2), (.05, .05, 2.2), (-.25, 0, 3.2)], (.30, .20, .17, .11, .04)),
                     ([(.2, .06, 1.2), (.75, -.25, 2.1), (1.05, -.5, 2.9)], (.11, .07, .03)), ([(.1, .06, 1.8), (.2, .7, 2.6), (.4, 1., 3.)], (.08, .05, .03))],
                    [((0, 0, 3.7), (1.4, 1.35, 1.0), .3), ((-.95, .4, 4.0), (1.0, .95, .85), .5), ((1., -.55, 3.7), (1.05, 1., .85), .2),
                     ((.45, .95, 3.4), (1., .9, .75), .0), ((-.2, -.95, 3.6), (.95, .9, .75), .2), ((.15, .05, 4.75), (1.05, 1., .85), 1.)], PINK),
}


# ------------------------------------------------------------------------------------------------ steel
def ring(m, c, r, k, tint, thick=.03, high=.03, n=16):
    c = Vector(c)
    p = [c+Vector((cos(2*pi*i/n), sin(2*pi*i/n), 0))*r for i in range(n)]
    for a, b in zip(p, p[1:]+p[:1]):
        m.bar(a, b, thick, high, tint, k, ends=False)


def bolt(m, p, r=.022, h=.05, up=(0, 0, 1)):
    p, up = Vector(p), Vector(up)
    m.tube(p, p+up*h*.5, r*1.5, 'steel', 'metal', 6)
    m.tube(p, p+up*h, r*.7, 'steel', 'metal', 6)


def Mast(m):
    """24 m of galvanised pole in three sleeves, a hooped ladder, and a railed head frame with eight floodlights."""
    m.box((-.75, -.75, -.3), (.75, .75, .35), 'concrete', 'stone', .05)
    m.box((-.6, -.6, .3), (.6, .6, .55), 'concrete', 'stone', .04)
    m.tube((0, 0, .55), (0, 0, .60), .46, 'galv', 'metal', 16, lip=.008)
    for i in range(8):
        t = 2*pi*(i+.5)/8
        bolt(m, (.39*cos(t), .39*sin(t), .60))
        m.cut([(0, 0), (.13, 0), (0, .28)], (.28*cos(t+pi/8), .28*sin(t+pi/8), .60), (cos(t+pi/8), sin(t+pi/8), 0), Z, .016, 'galv', 'metal')
    for z0, z1, r0, r1 in ((.6, 8.4, .30, .255), (8.0, 16.2, .235, .19), (15.8, 24.0, .17, .13)):
        m.tube((0, 0, z0), (0, 0, z1), r0, 'galv', 'metal', 14, r1=r1, ends=False)
        if z0 > 1:
            m.tube((0, 0, z0+.32), (0, 0, z0+.44), r0+.05, 'galv', 'metal', 14, lip=.01)
    for k in range(5):                                             # the band drivers see
        m.tube((0, 0, 1.75+.2*k), (0, 0, 1.95+.2*k), .302-.0012*k, 'yellow' if k % 2 == 0 else 'dark', 'paint', 14, ends=False)
    # the switch door and its feed
    m.box((.24, -.13, .95), (.315, .13, 1.6), 'galv', 'paint', .012)
    m.box((.31, -.105, .98), (.325, .105, 1.57), 'grey', 'paint', .008)
    m.tube((.325, .07, 1.28), (.34, .07, 1.28), .014, 'dark', 'metal', 8)
    m.print('volt', (.3255, -.01, 1.42), Y, Z, .11)
    m.pipe([(.0, .34, .55), (0, .34, 2.4), (0, .30, 2.6), (0, .27, 8.)], .028, 'dark', 'soft', 6)
    # the ladder on its back, hooped from three metres up
    for y in (-.2, .2):
        m.bar((-.52, y, 2.6), (-.40, y, 23.5), .05, .014, 'galv', 'metal', up=X)
    for i in range(70):
        z = 2.75+.3*i
        x = -.52+.12*(z-2.6)/20.9
        m.tube((x, -.2, z), (x, .2, z), .012, 'galv', 'metal', 5, ends=False)
    for i in range(8):
        z = 3.2+2.7*i
        x = -.52+.12*(z-2.6)/20.9
        for y in (-.2, .2):
            m.bar((x, y, z), (-.1, y*.4, z), .035, .012, 'galv', 'metal')
    for i in range(18):
        z = 4.9+1.05*i
        x = -.52+.12*(z-2.6)/20.9
        p = [(x, -.2, z), (x-.28, -.34, z), (x-.62, -.24, z), (x-.72, 0, z), (x-.62, .24, z), (x-.28, .34, z), (x, .2, z)]
        for a, b in zip(p, p[1:]):
            m.bar(a, b, .008, .045, 'yellow', 'paint', ends=False)
    for dx, y in ((-.62, -.24), (-.72, 0), (-.62, .24)):
        m.bar((-.507+dx, y, 4.9), (-.41+dx, y, 22.75), .03, .008, 'yellow', 'paint', up=X)
    # the head: a grating to stand on, its rail, two beams across with the lamps
    m.tube((0, 0, 23.0), (0, 0, 23.12), .30, 'galv', 'metal', 14)
    for x in (-.62, .38):
        m.box((x, -1.95, 23.12), (x+.09, 1.95, 23.24), 'galv', 'metal', .006)
    for i in range(27):
        y = -1.92+i*.147
        m.box((-.62, y, 23.24), (.47, y+.03, 23.275), 'galv', 'metal', .0)
    for y in (-1.95, 0, 1.95):
        m.bar((-.60, y, 23.24), (-.60, y, 24.35), .045, .045, 'yellow')
    for y in (-1.95, 1.95):
        m.bar((.42, y, 23.24), (.42, y, 25.35), .07, .07, 'galv', 'metal')
        for z in (23.8, 24.33):
            m.bar((-.60, y, z), (.42, y, z), .04, .04, 'yellow')
    for z in (23.8, 24.33):
        m.bar((-.60, -1.95, z), (-.60, 1.95, z), .04, .04, 'yellow')
    for z in (24.0, 25.28):
        m.bar((.42, -2.05, z), (.42, 2.05, z), .10, .10, 'galv', 'metal')
    m.tube((0, 0, 24.), (0, 0, 25.28), .12, 'galv', 'metal', 12)
    m.bar((0, 0, 25.2), (.42, 0, 25.28), .08, .08, 'galv', 'metal')
    m.tube((0, 0, 25.28), (0, 0, 26.7), .02, 'galv', 'metal', 6, r1=.006)
    m.tube((0, .3, 25.33), (0, .3, 25.5), .06, 'red', 'soft', 10, lip=.02)
    tip = .42                                                       # they look down into the yard
    d, u = Vector((cos(tip), 0, -sin(tip))), Vector((sin(tip), 0, cos(tip)))
    for z in (24.12, 25.40):
        for y in (-1.45, -.5, .5, 1.45):
            y += .08 if y in (-.5, .5) else 0
            c = Vector((.66, y, z+.28))
            m.bar(c-d*.17, c+d*.07, .60, .44, 'dark', up=u, r=.03)
            for i in range(5):
                q = c-d*.20+Vector((0, -.22+.11*i, 0))
                m.bar(q-u*.17, q+u*.17, .014, .07, 'dark', up=d, r=0.)
            m.bar(c+d*.07, c+d*.10, .64, .48, 'galv', 'metal', up=u, r=.012)
            m.face([c+d*.102+Vector((0, a*.28, 0))+u*b*.2 for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], d, 'lamp', (1., 1., 1.))
            m.bar(c+d*.10+u*.25, c+d*.34+u*.22, .64, .014, 'dark', up=u, r=0.)
            for s in (-1, 1):
                m.bar((.44, y+s*.33, z-.06), c+Vector((0, s*.33, 0)), .012, .05, 'galv', 'metal', up=X)
            m.bar((.44, y-.34, z-.05), (.44, y+.34, z-.05), .05, .02, 'galv', 'metal')


def StreetLamp(m):
    """8 m: a cast foot, a tapered pole with its service door, a swept arm to a flat lantern along +x."""
    m.tube((0, 0, -.1), (0, 0, .10), .24, 'concrete', 'stone', 14, lip=.02)
    m.tube((0, 0, .10), (0, 0, .125), .19, 'iron', 'metal', 12, lip=.005)
    for i in range(4):
        t = pi/4+i*pi/2
        bolt(m, (.15*cos(t), .15*sin(t), .125), .012, .035)
    m.tube((0, 0, .12), (0, 0, 1.35), .105, 'deep', 'paint', 14, r1=.095, lip=.012)
    m.tube((0, 0, 1.35), (0, 0, 1.40), .108, 'brass', 'metal', 14, lip=.01)
    m.tube((0, 0, 1.38), (0, 0, 7.45), .080, 'deep', 'paint', 12, r1=.052)
    m.box((-.055, -.112, .55), (.055, -.088, 1.05), 'deep', 'paint', .008)
    m.tube((.03, -.115, .80), (.03, -.108, .80), .010, 'steel', 'metal', 8)
    m.print('l_berths', (0, -.0835, 1.62), X, Z, .11)
    arm = [(0, 0, 7.40), (.10, 0, 7.62), (.34, 0, 7.78), (.70, 0, 7.85), (1.12, 0, 7.86)]
    m.pipe(arm, .034, 'deep', 'paint', 10)
    m.tube((0, 0, 7.40), (0, 0, 7.52), .058, 'deep', 'paint', 12, r1=.02)
    m.bar((0, 0, 7.05), (.52, 0, 7.80), .02, .035, 'deep')
    m.cut([(0, -.06), (.62, -.05), (.62, .02), (.52, .07), (.06, .07), (0, .03)], (1.08, 0, 7.84), X, Z, .27, 'iron')
    for i in range(6):
        m.box((1.20+i*.06, -.10, 7.90), (1.215+i*.06, .10, 7.93), 'iron', 'metal', 0.)
    m.box((1.14, -.112, 7.765), (1.66, .112, 7.785), 'white', 'lamp', 0.)
    m.tube((1.38, 0, 7.90), (1.38, 0, 7.96), .035, 'black', 'soft', 10, lip=.008)


def Column(m):
    """The gate canopy's column, 0.6 m square and 5.7 m tall: a welded steel box on its plate in a guard, a drain down it."""
    m.box((-.30, -.30, 0), (.30, .30, .035), 'iron', 'metal', .006)
    for x in (-.25, .25):
        for y in (-.25, .25):
            bolt(m, (x, y, .035), .018, .04)
    m.box((-.20, -.20, .03), (.20, .20, 5.45), 'cream', 'paint', .025)
    for x in (-1, 1):                                              # flanges, so that it reads as built up
        for y in (-1, 1):
            m.box((x*.20, y*.13, .03), (x*.225, y*.205, 5.45), 'cream', 'paint', .004)
    for z in (1.75, 3.6):
        m.box((-.235, -.215, z), (.235, .215, z+.07), 'cream', 'paint', .008)
    m.box((-.30, -.30, 5.55), (.30, .30, 5.70), 'iron', 'paint', .01)
    m.box((-.26, -.26, 5.40), (.26, .26, 5.56), 'iron', 'paint', .01)
    for a in range(4):
        t = a*pi/2
        o = Vector((cos(t), sin(t), 0))
        m.cut([(0, 0), (.09, .22), (0, .22)], o*.20+Vector((0, 0, 5.18)), o, Z, .02, 'cream')
    # the guard: a jacket of concrete with steel corners and its warning paint
    m.box((-.285, -.285, .035), (.285, .285, 1.10), 'concrete', 'stone', .03)
    for x in (-1, 1):
        for y in (-1, 1):
            m.box((x*.255, y*.255, .035), (x*.298, y*.298, 1.12), 'dark', 'metal', .006)
    for i in range(4):
        z = .22+.22*i
        for lo, hi in (((-.252, -.292, z), (.252, .292, z+.11)), ((-.292, -.252, z), (.292, .252, z+.11))):
            m.box(lo, hi, 'yellow', 'paint', .002)
    # the canopy's drain, clipped to its north side
    m.pipe([(.09, .25, 5.6), (.09, .25, 1.25), (.09, .33-.05, 1.12)], .045, 'iron', 'paint', 10)
    for z in (1.9, 3.3, 4.7):
        m.box((.03, .19, z), (.15, .30, z+.04), 'steel', 'metal', .004)
    m.box((-.10, -.235, 1.95), (.10, -.20, 2.25), 'grey', 'paint', .01)
    m.print('volt', (0, -.2355, 2.12), X, Z, .10)


def Booth(m):
    """A gate clerk's booth in its box of 3.0 x 1.2 x 2.6 m: hatches both ways, a counter, a door at the east end."""
    l, w, h = 3., 1.2, 2.6
    z0, z1 = 1.02, 2.06
    m.box((.0, .0, 0), (l, w, .10), 'dark', 'metal', .01)
    m.box((.03, .03, .10), (l-.03, w-.03, .13), 'grey', 'metal', 0)
    skin = lambda lo, hi, t='cream', r=.008: m.box(lo, hi, t, 'paint', r)
    for y0, y1, s in ((.02, .07, -1), (w-.07, w-.02, 1)):
        skin((.02, y0, .10), (l-.02, y1, z0))
        f = .02 if s < 0 else w-.02
        m.box((.02, f-.004, .30), (l-.02, f+.004, .62), 'teal', 'paint', 0)
        m.box((.02, f-.006, .62), (l-.02, f+.006, .645), 'orange', 'paint', 0)
        for i in range(1, 4):
            m.box((i*l/4-.02, f-.008, .12), (i*l/4+.02, f+.008, .30), 'cream', 'paint', .002)
        m.print('sander' if s < 0 else 'lislecargo', (.62, f+s*.0065, .82), X if s < 0 else (-1, 0, 0), Z, .42)
        # a stainless sill with the slot papers go through, the sliding pane half open over it
        m.box((.95, min(f, f+s*.02)-.0, z0-.01), (2.1, max(f, f+s*.02), z0+.03), 'steel', 'metal', .006)
        m.box((.10, y0+.018, z0), (l-.10, y0+.026, z1), 'white', 'glass', 0)
        for x in (.88, 1.52, 2.14):
            skin((x-.018, y0, z0), (x+.018, y1, z1), 'iron', .004)
        m.box((.88, y0-.002, z0+.03), (2.14, y1+.002, z0+.06), 'iron', 'paint', .003)
        m.box((.88, y0-.002, z1-.04), (2.14, y1+.002, z1-.01), 'iron', 'paint', .003)
    skin((.02, .02, .10), (.07, w-.02, z0))
    m.box((.040, .10, z0), (.048, w-.10, z1), 'white', 'glass', 0)
    m.box((.014, .02, .30), (.022, w-.02, .62), 'teal', 'paint', 0)
    # the door: glazed above, a closer, a lever
    skin((l-.07, .02, .10), (l-.02, .20, z1))
    skin((l-.07, w-.16, .10), (l-.02, w-.02, z1))
    skin((l-.06, .21, .13), (l-.025, w-.17, 1.05), 'orange')
    for lo, hi in (((l-.06, .21, 1.05), (l-.025, .28, 2.05)), ((l-.06, w-.24, 1.05), (l-.025, w-.17, 2.05)), ((l-.06, .28, 1.97), (l-.025, w-.24, 2.05))):
        skin(lo, hi, 'orange')
    m.box((l-.046, .28, 1.05), (l-.038, w-.24, 1.97), 'white', 'glass', 0)
    m.box((l-.026, .235, .98), (l-.018, .265, 1.14), 'steel', 'metal', .002)
    m.bar((l+.012, .25, 1.09), (l+.012, .37, 1.09), .016, .016, 'steel', 'metal')
    m.tube((l-.02, .25, 1.09), (l+.012, .25, 1.09), .009, 'steel', 'metal', 6)
    for x, y in ((.02, .02), (l-.10, .02), (.02, w-.10), (l-.10, w-.10)):
        skin((x, y, z0), (x+.08, y+.08, z1), 'iron', .006)
    # the head, its fascia, the roof with its unit, the number board
    skin((.02, .02, z1), (l-.02, w-.02, 2.36))
    m.box((.0, .0, 2.36), (l, w, 2.44), 'teal', 'paint', .01)
    m.box((.05, .05, 2.44), (l-.05, w-.05, 2.47), 'grey', 'metal', .004)
    m.box((.25, .25, 2.46), (.95, .95, 2.60), 'grey', 'paint', .015)
    m.tube((.60, .60, 2.595), (.60, .60, 2.602), .24, 'dark', 'metal', 14)
    m.tube((2.7, .9, 2.46), (2.7, .9, 2.60), .012, 'steel', 'metal', 6)
    m.box((1.1, .012, 2.10), (1.9, .024, 2.33), 'navy', 'paint', .003)
    m.print('l_passes', (1.5, .0105, 2.215), X, Z, .40)
    m.box((1.1, w-.024, 2.10), (1.9, w-.012, 2.33), 'navy', 'paint', .003)
    m.print('l_passes', (1.5, w-.0105, 2.215), (-1, 0, 0), Z, .40)
    # inside: a counter under each hatch, a screen, papers, a stool, a coat, the light
    for y0, y1 in ((.07, .36), (w-.30, w-.07)):
        m.box((.08, y0, .93), (2.2, y1, .965), 'wood', 'wood', .004)
        for x in (.12, 2.12):
            m.box((x, y0+.02, .12), (x+.04, y1-.02, .93), 'iron', 'paint', .003)
    monitor(m, .48, .22, .965, .34, 's_gate')
    keyboard(m, 1.0, .10, .965)
    stack(m, 1.62, .22, .965, 18, 'passes', turn=.05)
    paper(m, 'manifest', 1.30, .24, .967, turn=.2)
    mug(m, 1.95, .24, .965, 'coral')
    m.tube((1.2, .62, .13), (1.2, .62, .15), .20, 'dark', 'metal', 12)
    m.tube((1.2, .62, .15), (1.2, .62, .66), .025, 'steel', 'metal', 8)
    m.tube((1.2, .62, .66), (1.2, .62, .73), .17, 'teal', 'soft', 14, lip=.02)
    m.box((2.42, w-.30, 1.0), (2.72, w-.12, 1.85), 'yellow', 'soft', .06)
    m.box((.9, .5, 2.02), (1.9, .62, 2.055), 'white', 'lamp', .0)


def Canopy(m):
    """The port gate's canopy, 15 x 12 m, its underside at 0: beams, purlins and sheeting, lamps, the lane signals."""
    l, w = 15., 12.
    m.box((.12, .12, .16), (l-.12, w-.12, .26), 'grey', 'paint', .0)
    for lo, hi in (((0, 0, 0), (l, .12, .30)), ((0, w-.12, 0), (l, w, .30)), ((0, .12, 0), (.12, w-.12, .30)), ((l-.12, .12, 0), (l, w-.12, .30))):
        m.box(lo, hi, 'cream', 'paint', .02)
    for lo, hi in (((-.006, -.006, .07), (l+.006, .05, .13)), ((-.006, w-.05, .07), (l+.006, w+.006, .13)), ((-.006, .05, .07), (.05, w-.05, .13)), ((l-.05, .05, .07), (l+.006, w-.05, .13))):
        m.box(lo, hi, 'orange', 'paint', 0)
    m.box((-.008, -.008, .285), (l+.008, w+.008, .305), 'iron', 'metal', .003)
    for i in range(50):                                            # ribs of the roof sheets, seen from below
        x = .2+i*.297
        m.box((x, .12, .125), (x+.09, w-.12, .16), 'stone', 'paint', 0, 't')
    for y in (.4, 11.5):                                           # main beams over the columns, I sections
        for z0, z1, k in ((-.30, -.27, .12), (-.27, -.03, .02), (-.03, .0, .12)):
            m.box((.12, y-k, z0), (l-.12, y+k, z1), 'teal', 'paint', .004)
        for i in range(9):
            for s in (-1, 1):
                m.box((.9+i*1.65, y+s*.07-.045, -.27), (.915+i*1.65, y+s*.07+.045, -.03), 'teal', 'paint', 0)
    for i in range(7):
        x = .5+i*2.333
        m.box((x-.05, .4, -.02), (x+.05, 11.5, .125), 'teal', 'paint', .004)
        m.box((x-.09, .4, -.035), (x+.09, 11.5, -.02), 'teal', 'paint', .003)
    for i in range(6):                                             # bracing between them
        x = .5+i*2.333
        a, b = (1., 5.9) if i % 2 else (5.9, 1.)
        for o in (0, 5.2):
            m.bar((x, a+o, .05), (x+2.333, b+o, .05), .03, .03, 'steel', 'metal')
    m.pipe([(.3, .75, -.06), (14.7, .75, -.06)], .028, 'grey', 'metal', 8)
    for x in (3.6, 7.5, 11.4):
        for y in (3., 9.):
            m.box((x-.62, y-.13, -.13), (x+.62, y+.13, -.04), 'cream', 'paint', .012)
            m.box((x-.57, y-.10, -.135), (x+.57, y+.10, -.128), 'white', 'lamp', 0)
            m.pipe([(x, y, -.05), (x, y, .02), (x, .75 if y < 6 else 11.2, .02)], .014, 'grey', 'metal', 6)
    # the lane signals on both faces, clear of the trucks: arrows or a cross of lamps in a hooded box
    for x, d in ((.06, -1), (l-.06, 1)):
        for y, go in ((3.75, True), (8.25, False)):
            m.box((x-.09, y-1.85, -.90), (x+.09, y+1.85, -.02), 'dark', 'paint', .02)
            m.box((x+d*.088-.004, y-1.78, -.83), (x+d*.088+.004, y+1.78, -.09), 'teal' if go else 'coral', 'paint', 0)
            m.box((min(x, x+d*.30), y-1.88, -.035), (max(x, x+d*.30), y+1.88, -.015), 'dark', 'paint', .003)
            f = x+d*.0935
            for o in (-1.1, 0, 1.1):
                for s in (-1, 1):
                    m.bar((f, y+o, -.68), (f, y+o+s*.30, -.26), .02, .10, 'white', 'glow' if go else 'alert', up=(0, 1, 0), r=0)
            for s in (-1, 1):
                m.bar((x, y+s*1.5, -.02), (x, y+s*1.5, .12), .06, .06, 'iron')


def screen(m, tint, stripe):
    """A bay of the port's wind screens, 2.5 x 0.3 x 2.4 m: ribbed sheets on a steel frame, both faces finished."""
    l, w, h = 2.5, .30, 2.4
    for x in (0, l-.07):
        m.box((x, .03, 0), (x+.07, w-.03, h-.02), 'iron', 'paint', .008)
        m.box((x, 0, 0), (x+.07, w, .03), 'steel', 'metal', .004)
        for y in (.025, w-.025):
            m.tube((x+.035, y, .03), (x+.035, y, .055), .014, 'steel', 'metal', 6)
    m.box((0, .06, h-.06), (l, w-.06, h), 'iron', 'paint', .012)
    m.box((.05, .10, .06), (l-.05, w-.10, h-.05), tint, 'paint', 0)
    for y, s in ((.10, -1), (w-.10, 1)):
        n = 11
        for i in range(n):                                         # pressed ribs
            a = .09+i*(l-.18)/n
            p = (l-.18)/n
            f = y+s*.032
            for (xa, ya), (xb, yb) in (((a, y), (a+.03, f)), ((a+.03, f), (a+p-.06, f)), ((a+p-.06, f), (a+p-.03, y))):
                m.face([(xa, ya, .12), (xb, yb, .12), (xb, yb, h-.42), (xa, ya, h-.42)], (0, s, 0), 'paint', tint, along=Z)
            m.face([(a, y, .12), (a+.03, f, .12), (a+p-.06, f, .12), (a+p-.03, y, .12)], (0, 0, -1), 'paint', tint)
            m.face([(a, y, h-.42), (a+.03, f, h-.42), (a+p-.06, f, h-.42), (a+p-.03, y, h-.42)], (0, 0, 1), 'paint', tint)
        m.box((.07, min(y, y+s*.036), h-.36), (l-.07, max(y, y+s*.036), h-.20), stripe, 'paint', .003)
        for z in (.10, h-.42):
            m.box((.07, min(y, y+s*.045), z-.03), (l-.07, max(y, y+s*.045), z+.02), 'iron', 'paint', .004)
        m.box((.07, min(y, y+s*.012), h-.16), (l-.07, max(y, y+s*.012), h-.08), 'iron', 'paint', 0)
        for x in (.62, 1.25, 1.88):
            m.tube((x, y+s*.036, h-.28), (x, y+s*.044, h-.28), .012, 'steel', 'metal', 6)


# ------------------------------------------------------------------------------------------------ racks
def goods(m, x0, x1, y0, y1, z, room, kind, r):
    """What a bay holds: two pallets side by side, their loads `room` high at most, filling the bay as its collision does."""
    half = (x1-x0-.06)/2
    for i in range(2):
        a = x0+i*(half+.06)
        b = a+half
        pallet(m, a, y0, z, half, y1-y0)
        z0, h = z+.131, room*r.uniform(.86, .97)-.131
        k = (kind+i*3) % 7
        w, d = b-a, y1-y0
        if k in (0, 4):                                           # cartons in courses, one of them opened
            rows = max(1, round(h/.30))
            for c in range(rows):
                n = 3 if (c+i) % 2 else 2
                for j in range(n):
                    for t in range(2):
                        if c == rows-1 and j == n-1 and t == 0 and k == 4:
                            continue
                        g = r.uniform(0, .012)
                        lo = (a+.02+j*(w-.04)/n+.004, y0+.02+t*(d-.04)/2+g, z0+c*h/rows)
                        hi = (a+.02+(j+1)*(w-.04)/n-.004, y0+.02+(t+1)*(d-.04)/2-.006, z0+(c+1)*h/rows-.004)
                        front = t == 0 and (j+c) % 3 == 0
                        carton(m, lo, hi, ('halden', 'lislecargo', 'fragile')[(c+j) % 3] if front else None, tint=('card', 'sand')[(i+kind) % 2], taped=t == 0)
        elif k == 1:                                              # a wrapped load, its cartons showing through at the foot
            m.box((a+.03, y0+.03, z0), (b-.03, y1-.03, z0+h), 'wrap', 'soft', .03)
            for q in range(5):
                m.box((a+.024, y0+.024, z0+.05+q*(h-.1)/5), (b-.024, y1-.024, z0+.07+q*(h-.1)/5), 'white', 'soft', .004)
            m.print('lislecargo', ((a+b)/2, y0+.021, z0+h*.62), X, Z, .42)
            m.box((a+.03, y0+.02, z0+h*.18), (a+.03+.21, y0+.03, z0+h*.18+.28), 'paper', 'soft', 0)
        elif k in (2, 5):                                         # four drums, strapped
            tint = 'blue' if k == 2 else 'coral'
            rr = min(w, d)/4-.012
            hh = min(h, .88)
            for sx in (1, 3):
                for sy in (1, 3):
                    c = (a+w*sx/4, y0+d*sy/4)
                    m.tube((*c, z0), (*c, z0+hh), rr, tint, 'paint', 14, lip=.012)
                    for q in (.33, .66):
                        m.tube((*c, z0+hh*q-.012), (*c, z0+hh*q+.012), rr+.008, tint, 'paint', 14, lip=.006)
                    m.tube((*c, z0+hh-.002), (*c, z0+hh+.006), rr-.03, 'iron', 'metal', 14)
                    m.tube((c[0]+rr*.55, c[1], z0+hh), (c[0]+rr*.55, c[1], z0+hh+.02), .03, 'steel', 'metal', 8)
            m.box((a+.01, y0+.012, z0+hh*.52), (b-.01, y1-.012, z0+hh*.52+.03), 'yellow', 'soft', .004)
            m.print('l_held', (a+w/4, y0+.008, z0+hh*.78), X, Z, .16)
        elif k == 3:                                              # stacking boxes
            rows = max(1, round(h/.33))
            for c in range(rows):
                for j in range(2):
                    crate(m, (a+.03+j*(w-.06)/2, y0+.03, z0+c*h/rows), (a+.02+(j+1)*(w-.06)/2, y1-.03, z0+(c+1)*h/rows-.004),
                          ('teal', 'yellow', 'grey', 'blue')[(c+j+kind) % 4], label='l_seals' if (c+j) % 2 else 'l_manifest')
        else:                                                     # sacks, laid crosswise in courses
            rows = max(1, round(h/.17))
            for c in range(rows):
                for j in range(3):
                    s = r.uniform(-.012, .012)
                    lo = (a+.02+j*(w-.04)/3+s, y0+.015, z0+c*h/rows)
                    hi = (a+.02+(j+1)*(w-.04)/3-.012+s, y1-.015, z0+(c+1)*h/rows+.012)
                    m.box(lo, hi, ('sack', 'sand', 'canvas')[(c+j) % 3 if kind % 2 else 0], 'soft', .055)


class Plain(Pen):
    """A pen that leaves the edges of small parts square: a rack holds hundreds of them."""
    def box(self, lo, hi, tint, mat='paint', r=.006, skip=''):
        super().box(lo, hi, tint, mat, r if r > .0055 and min(abs(a-b) for a, b in zip(lo, hi)) > .045 else 0., skip)


def rack(m, salt):
    """10 m of pallet racking, 1 m deep and 3.4 m high: four bays, three levels."""
    r = np.random.default_rng(salt)
    L, W, H, bays = 10., 1., 3.4, 4
    for i in range(bays+1):
        x = min(max(i*L/bays-.045, 0), L-.09)
        for y in (0, W-.09):
            m.box((x, y, .012), (x+.09, y+.09, H), 'rackblue', 'paint', .008)
            m.box((x-.0, y-.0, 0), (x+.09, y+.09, .014), 'steel', 'metal', .002)
            f = y-.0008 if y == 0 else y+.0908                     # the slots its beams hook into
            for k in range(22):
                m.face([(x+.034, f, .22+k*.145), (x+.056, f, .22+k*.145), (x+.056, f, .27+k*.145), (x+.034, f, .27+k*.145)], (0, -1 if y == 0 else 1, 0), 'paint', 'dark')
        for k in range(4):                                         # lacing between the two posts
            z0, z1 = .2+k*.8, min(1.0+k*.8, H-.1)
            a, b = ((.06, z0), (W-.06, z1)) if k % 2 == 0 else ((W-.06, z0), (.06, z1))
            m.bar((x+.045, a[0], a[1]), (x+.045, b[0], b[1]), .03, .03, 'rackblue')
            m.bar((x+.045, .06, z0), (x+.045, W-.06, z0), .03, .03, 'rackblue')
        # a guard on the front leg, knocked here and there
        m.box((x-.01 if i else x, -.02, .0), (x+.10 if i < bays else x+.09, .01, .42), 'yellow', 'paint', .008)
        m.box((x-.011 if i else x-.001, -.022, .14), (x+.101 if i < bays else x+.091, .0, .24), 'dark', 'paint', .002)
    kind = int(r.integers(0, 7))
    for li, z in enumerate((0., 1.15, 2.28)):
        zb = z+.12
        for y in (.005, W-.055):
            for i in range(bays):
                a, b = i*L/bays+.045, (i+1)*L/bays-.045
                m.box((a, y, zb), (b, y+.05, zb+.11), 'orange', 'paint', .008)
                for x in (a, b-.012):
                    m.box((x, y-.006, zb-.05), (x+.012, y+.056, zb+.15), 'orange', 'paint', .002)
        for i in range(bays):
            a, b = i*L/bays+.10, (i+1)*L/bays-.10
            for q in range(3):                                     # bars across under the pallets
                x = a+.25+q*(b-a-.5)/2
                m.box((x-.03, .05, zb+.075), (x+.03, W-.05, zb+.112), 'steel', 'metal', .003)
            top = (1.15, 2.28, H+.02)[li]+(.10 if li < 2 else -.02)
            goods(m, a, b, .045, W-.045, zb+.113, top-zb-.113, kind, r)
            m.print(('l_berths', 'l_year', 'l_blank', 'l_manifest')[(i+li) % 4], ((a+b)/2, .0045, zb+.055), X, Z, .15)
            kind += int(r.integers(1, 4))


# ------------------------------------------------------------------------------------------------
if __name__ == '__main__':
    shot = sys.argv[sys.argv.index('--')+1] if '--' in sys.argv else None
    sheet = prints()
    mats = materials()
    mats['print'] = sheet.material()
    mats['leaves'], mats['bark'] = leaves(), bark()
    total = {}
    place = {}
    x = 0.
    for name, (limbs, lobes, greens) in TREES.items():
        for far in (False, True):
            t = Soft()
            for pts, radii in (limbs[:1] if far else limbs):
                t.limb(pts, radii, 6 if far else 12)
            t.crown(lobes, not far, len(name)*7, greens)
            full = name+('-far' if far else '')
            ob, total[full] = t.build(full, mats)
            place[full] = (x, 14 if far else 0, 0)
        x += 6
    for i, (name, t) in enumerate(shrubs().items()):
        ob, total[name] = t.build(name, mats)
        place[name] = ((0, 6+i*3, 0) if i else (-4, 6, 0))
    for name, draw, at in (('Planter', Planter, (-4, 6, 0)), ('Booth', Booth, (-9, -7, 0)), ('Canopy', Canopy, (-24, -8, 5.7)),
                           ('Screen', lambda m: screen(m, 'screengreen', 'yellow'), (-8, -3, 0)), ('ScreenBlue', lambda m: screen(m, 'deep', 'cream'), (-5.5, -3, 0)),
                           ('Mast', Mast, (-8, 0, 0)), ('StreetLamp', StreetLamp, (-4, 3, 0)), ('Column', Column, (-4, 0, 0)),
                           ('Rack', lambda m: rack(m, 3), (0, -7, 0)), ('Rack-2', lambda m: rack(m, 8), (12, -7, 0))):
        m = (Plain if name.startswith('Rack') else Pen)(sheet)
        draw(m)
        ob, total[name] = m.build(name, mats)
        place[name] = at
    print('triangles', total)
    for name, at in place.items():
        bpy.data.objects[name].location = at
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/'outdoors.blend'), compress=True)
    for name in place:
        bpy.data.objects[name].location = (0, 0, 0)
    vertex_tint.wire()
    bpy.ops.export_scene.gltf(filepath=str(ROOT/'game/assets/maps/harbour_front/outdoors.glb'), export_format='GLB', export_apply=True,
                              export_yup=True, export_tangents=True, export_vertex_color='MATERIAL')
    if shot:
        for name, at in place.items():
            bpy.data.objects[name].location = at
        sc = bpy.context.scene
        ids = [i.identifier for i in sc.render.bl_rna.properties['engine'].enum_items]
        sc.render.engine = next((e for e in ('BLENDER_EEVEE', 'BLENDER_EEVEE_NEXT') if e in ids), sc.render.engine)
        sc.view_settings.view_transform = 'Standard'
        sc.world = bpy.data.worlds.new('Sky')
        sc.world.use_nodes = True
        bg = next(n for n in sc.world.node_tree.nodes if n.type == 'BACKGROUND')
        bg.inputs[0].default_value, bg.inputs[1].default_value = (.62, .74, .86, 1), .75
        sun = bpy.data.objects.new('Sun', bpy.data.lights.new('Sun', 'SUN'))
        sun.data.energy, sun.data.angle = 3.2, .02
        sun.rotation_euler = (.75, .25, .5)
        sc.collection.objects.link(sun)
        bpy.ops.mesh.primitive_plane_add(size=200)
        cam = bpy.data.objects.new('Cam', bpy.data.cameras.new('Cam'))
        sc.collection.objects.link(cam)
        sc.camera = cam
        sc.render.resolution_x, sc.render.resolution_y = 1100, 700
        for i, (eye, to, lens) in enumerate((((-5.6, -9.8, 1.8), (-7.6, -6.6, 1.35), 26), ((-10, -11., 1.7), (-17, -3, 5.4), 20),
                                             ((-6, -5.6, 1.6), (-5.2, -2.9, 1.2), 24), ((-1.5, 2.5, 1.9), (-2.4, 7.5, .8), 22))):
            cam.location = eye
            cam.rotation_euler = (Vector(to)-Vector(eye)).to_track_quat('-Z', 'Y').to_euler()
            cam.data.lens = lens
            sc.render.filepath = shot.replace('.png', f'{i}.png')
            bpy.ops.render.render(write_still=True)
