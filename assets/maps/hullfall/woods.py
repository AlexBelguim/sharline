"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/woods.py [-- --shots <folder> [name ...]]

The crash forest: the old stand's spruces, pines and beeches, whole, snapped, thrown over with their roots in the air, and
burnt; and what grows and lies under them. Drawn with the harbour's and the valley's tools (`outdoors.Soft`, and the boughs
and blades of `landfall/greenery.py`), at the size the forest's trunks have in the simulation: half a metre thick, a
player's cover up to 11 m.

Origins: the middle of the foot. Each tree has a `-far` shape of one surface, drawn past 65 m. A patch of cover is 1.5 m
square. Writes woods.blend and game/assets/maps/hullfall/woods.glb (one mesh a name)."""
import sys
from math import cos, pi, sin
from pathlib import Path
import bmesh
import bpy
import numpy as np
from mathutils import Vector, noise
sys.path.insert(0, str(Path(__file__).resolve().parent))
import shipkit as sk
from shipkit import HERE, ROOT, fk
import vertex_tint
from fitkit import TILE, lin
from outdoors import Soft, bark, leaves

ARGS = sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
fk.C.update(fk.hexes(spruce='34543a', spruceb='567a4a', pinea='41663f', pineb='6f8f4d', beecha='5d7f38', beechb='86a044', rusta='8a5a34', rustb='b98645',
                     barka='7a5f4c', barkp='95624a', barkb='9a948a', charr='2a2627', charb='45403f', pale='d8b988', earth='6b4a34', earthb='8c6546', moss='6d8238', stonea='8d8b90',
                     bladedeep='4b6330', blade='7d8f42', straw='b09c5a', seed='c2b077', fern='5f8238', fernb='8aa84a', bram='3f5d33', ash='8b8582', fire='c2508e', yolk='dba83c', daisy='efe9da', cap='b8452f'))
Z = Vector((0, 0, 1))


class Wood(Soft):
    """The harbour's soft shapes, and a forest's: boughs, splinters, blades."""
    def bough(self, at, way, long, wide, droop, tints, shade, steps, uv0=0.):
        """A flat drooping bough: a rib with its needles hanging either side."""
        d = Vector((way.x, way.y, 0)).normalized()
        s = Vector((-d.y, d.x, 0))
        pts, nn, tt, uv = [], [], [], []
        a, b = lin(tints[0]), lin(tints[1])
        for j in range(steps+1):
            q = j/steps
            p = at+d*long*q+Z*(way.z*long*q+.10*long*sin(q*pi)*.6-droop*q*q)
            w = wide*(.30+.95*sin(pi*min(1, q*.8+.12)))*(1-q*.78)
            for e in (-1, 0, 1):
                pts.append(p+s*w*e-Z*(.34*abs(e)*w))
                nn.append((Z+d*.55+s*e*.65).normalized())
                mix = min(1, .12+.80*q)
                tt.append(tuple((x*(1-mix)+y*mix)*shade*(.66+.46*q) for x, y in zip(a, b)))
                uv.append((long*q*.7+uv0, w*e*.7+uv0*1.7))
        self.add(pts, nn, tt, uv, [(k, k+1, k+4, k+3) for j in range(steps) for k in (j*3, j*3+1)], 'leaves')

    def skirt(self, at, reach, drop, high, tints, shade, salt, n=9):
        """A tier of a far spruce: a cone with a ragged hem."""
        g = np.random.default_rng(900+salt)
        pts, nn, tt = [at+Z*high], [Z], [lin(tints[1], shade*1.05)]
        for k in range(n*2):
            a = pi*k/n
            o = reach*(1.08 if k % 2 else .68)*g.uniform(.88, 1.1)
            d = Vector((cos(a), sin(a), 0))
            pts.append(at+d*o-Z*(drop if k % 2 else drop*.45))
            nn.append((d+Z*.55).normalized())
            tt.append(lin(tints[1 if k % 2 else 0], shade*(.95 if k % 2 else .62)))
        self.add(pts, nn, tt, [(0, 0)]*len(pts), [(0, 1+k, 1+(k+1) % (2*n)) for k in range(2*n)], 'leaves')

    def dead(self, at, way, long, r, tint='barka', near=True):
        """A bare branch, with a twig or two."""
        mid = at+way*long*.55+Z*.05*long
        tip = at+way*long+Z*.02*long
        self.limb([at, mid, tip], (r, r*.6, r*.15), 5 if near else 3, tint)
        if near:
            s = way.cross(Z).normalized()
            for g in (-1, 1):
                self.limb([mid, mid+way*long*.22+s*g*long*.24], (r*.4, r*.08), 3, tint)

    def splinters(self, at, r, n, high, salt, tint='pale', way=Z):
        """Wood torn along its grain."""
        g = np.random.default_rng(salt)
        for k in range(n):
            a = 2*pi*k/n+g.uniform(-.2, .2)
            o = Vector((cos(a), sin(a), 0))
            if way != Z:
                o = way.to_track_quat('Z', 'Y') @ o
            p = at+o*r*g.uniform(.35, .9)
            h = high*g.uniform(.25, 1.)
            w = way.cross(o).normalized()*r*.32
            top = p+way*h+o*r*g.uniform(-.2, .25)
            for f in (1, -1):
                self.add([p-w, p+w, top], [o*f]*3, [lin(tint, .7), lin(tint, .8), lin(tint, 1.05)], [(0, 0), (.1, 0), (.05, h)], [(0, 1, 2)], 'leaves' if not self.has_bark else 'bark')

    has_bark = True

    def blade(self, at, lean, high, wide, tints, bend=.35, joints=2):
        at, lean = Vector(at), Vector((*lean, 0))
        side = Vector((-lean.y, lean.x, 0)).normalized()*wide
        pts, tt = [], []
        for j in range(joints+1):
            q = j/joints
            p = at+Z*high*(q-bend*.25*q*q)+lean*high*bend*q*q
            mix = tuple(a*(1-q)+b*q for a, b in zip(lin(tints[0], .55), lin(tints[1], 1.05)))
            for e in ((-1, 1) if j < joints else (0,)):
                pts.append(p+side*e*(1-.55*q))
                tt.append(mix)
        k = len(pts)
        f = [(2*j, 2*j+1, 2*j+3, 2*j+2) for j in range(joints-1)]+[(k-3, k-2, k-1)]
        self.add(pts, [(Z+lean*.25).normalized()]*k, tt, [(0, 0)]*k, f, 'leaves')

    def frond(self, at, yaw, long, tints, k=1., pairs=7):
        """A fern's: a rib that arches over, leaflets either side getting shorter."""
        d = Vector((cos(yaw), sin(yaw), 0))
        s = Vector((-d.y, d.x, 0))
        rib = lambda q: Vector(at)+d*long*(.95*q)+Z*long*(1.15*q-1.05*q*q)
        for i in range(pairs):
            q = .16+.80*i/(pairs-1)
            p, t = rib(q), (rib(q+.04)-rib(q)).normalized()
            w = long*.34*sin(pi*(.16+.80*(1-q)*.95))
            c = lin(tints[0], (.6+.3*q)*k), lin(tints[1], (.8+.3*q)*k)
            for g in (-1, 1):
                e = p+s*g*w+t*w*.35-Z*w*.18
                self.add([p-t*long*.035, p+t*long*.075, e], [(Z+d*.3).normalized()]*3, [c[0], c[0], c[1]], [(0, 0)]*3, [(0, 1, 2)], 'leaves')

    def lump(self, c, q, tint, salt, subs=2, rough=.35, mat='bark', top=None):
        """A clod or a boulder; what faces up can be mossed over (`top`)."""
        bm = bmesh.new()
        bmesh.ops.create_icosphere(bm, subdivisions=subs, radius=1.)
        c = Vector(c)
        v, n, t, uv = [], [], [], []
        for p in bm.verts:
            d = p.co.normalized()
            b = 1+rough*noise.noise(d*1.3+Vector((salt, 0, 0)))+rough*.5*noise.noise(d*3.1+Vector((0, salt, 0)))
            v.append(c+Vector((d.x*q[0], d.y*q[1], d.z*q[2]))*b)
            n.append(d)
            m = min(1, max(0, (d.z-.35+.5*noise.noise(d*2.6+Vector((salt, 3, 0))))*4)) if top else 0
            a, e = lin(tint, .62+.38*max(d.z, -.3)+.10*noise.noise(d*4)), lin(top or tint, .75+.3*d.z)
            t.append(tuple(x*(1-m)+y*m for x, y in zip(a, e)))
            uv.append((v[-1].x/TILE+v[-1].z*.3, v[-1].y/TILE+v[-1].z*.3))
        self.add(v, n, t, uv, [[x.index for x in f.verts] for f in bm.faces], mat)
        bm.free()


# ------------------------------------------------------------------------------------------------ trees that still stand
def stem(t, high, r, near, tint, salt, lean=.0):
    """A trunk with its flare; returns where it is at a height."""
    g = np.random.default_rng(salt)
    w = [Vector((0, 0, -.5)), Vector((0, 0, 0)), Vector((0, 0, .7))]
    n = 5 if near else 2
    for k in range(1, n+1):
        z = .7+(high-.7)*k/n
        w.append(Vector((g.uniform(-.10, .10)*(k < n), g.uniform(-.10, .10)*(k < n), z)))
    rad = [r*1.55, r*1.32, r]+[r*(1-.93*k/n)**.8 if k < n else r*.10 for k in range(1, n+1)]
    t.limb(w, rad, 12 if near else 5, tint)
    if near:                                                 # roots
        for k in range(5):
            a = 2*pi*k/5+g.uniform(-.3, .3)
            d = Vector((cos(a), sin(a), 0))
            t.limb([d*r*.6+Z*.38, d*r*1.7+Z*.08, d*r*(2.6+g.random())-Z*.12], (r*.42, r*.30, r*.10), 6, tint)
    def at(z):
        for p, q in zip(w, w[1:]):
            if z <= q.z:
                return p.lerp(q, (z-p.z)/(q.z-p.z))
        return w[-1]
    return at


def spruce(near, salt, high, tints=('spruce', 'spruceb'), thin=0.):
    t = Wood()
    g = np.random.default_rng(100+salt)
    at = stem(t, high, .29, near, 'barka', salt)
    first = 2.6+g.random()
    if near:
        for k in range(9):                                    # dead lower branches
            a, z = g.uniform(0, 2*pi), g.uniform(1.4, first+1.4)
            t.dead(at(z), Vector((cos(a), sin(a), -.12)), g.uniform(.5, 1.5), .035)
    if not near:
        for i in range(6):
            f = i/5
            z, reach = first+(high-first-1.2)*f, 2.9*(1-f)**.80+.35
            t.skirt(at(z), reach, .30*reach+.5, (high-first)/5*1.15, tints, .60+.42*f, salt+i)
        return t
    tiers = 21
    for i in range(tiers):
        f = i/(tiers-1)
        z, reach = first+(high-first-.5)*f, 3.0*(1-f)**.80+.24
        m = max(4, int((10 if near else 6)*(1-.5*f)))
        for k in range(m):
            if g.random() < thin:
                continue
            a = 2*pi*(k+.5*(i % 2))/m+g.uniform(-.2, .2)
            L = reach*g.uniform(.78, 1.12)
            t.bough(at(z)+Z*g.uniform(-.15, .15), Vector((cos(a), sin(a), .10-.10*(1-f))), L, (.62 if near else 1.15)*(.35+.75*(1-f)), .34*L*(1-.4*f), tints, .56+.50*f+g.uniform(-.06, .06), 5 if near else 2, i*.31+k*.2)
    return t


def pine(near, salt, high):
    """A Scots pine: a long bare stem, red higher up, and a crown of flat clouds."""
    t = Wood()
    g = np.random.default_rng(200+salt)
    at = stem(t, high, .29, near, 'barkp', salt)
    base = high*.56
    if near:
        for k in range(7):
            a, z = g.uniform(0, 2*pi), g.uniform(3., base)
            t.dead(at(z), Vector((cos(a), sin(a), .15)), g.uniform(.4, 1.6), .05, 'barkp')
    lobes = []
    n = 15 if near else 8
    for k in range(n):
        f = k/(n-1)
        a = k*2.4+salt
        z = base+(high-base-.4)*f**.8
        out = (2.1*(1-f)**.6+.10)*g.uniform(.55, 1.1)
        c = at(z)+Vector((cos(a)*out, sin(a)*out, .5))
        r = (1.55-.35*f)*g.uniform(.75, 1.2)*(1 if near else 1.15)
        lobes.append((tuple(c), (r, r*.95, r*.62), f))
        if near:
            t.limb([at(z-.7), at(z-.2).lerp(c, .55)-Z*.15, c-Z*.1], (.10, .07, .03), 6, 'barkp')
    crown(t, lobes, near, 40+salt, ('pinea', 'pineb'))
    return t


def beech(near, salt, high):
    t = Wood()
    g = np.random.default_rng(300+salt)
    at = stem(t, high*.86, .30, near, 'barkb', salt)
    lobes = [((0, 0, high*.56), (2.3, 2.2, 2.3), .2), ((.2, 0, high*.76), (1.9, 1.9, 1.9), .6)]
    n = 15 if near else 8
    for k in range(n):
        f = k/(n-1)
        a = k*2.4+salt*1.3
        z = high*(.38+.54*f)
        out = 2.5*sin(pi*(.30+.62*f))*g.uniform(.75, 1.1)
        c = Vector((cos(a)*out, sin(a)*out, z))
        r = 1.65*(1-.36*f)*g.uniform(.8, 1.15)*(1 if near else 1.15)
        lobes.append((tuple(c), (r, r*.96, r*.82), f))
        if near:
            t.limb([at(z-2.), at(z-1.).lerp(c, .5), c], (.13, .08, .03), 6, 'barkb')
    crown(t, lobes, near, 60+salt, ('beecha', 'beechb'))
    return t


def crown(t, lobes, near, salt, greens):
    """Leaves in lumps: the harbour's, with its lumps a step coarser (there are many trees here)."""
    if near:
        make = bmesh.ops.create_icosphere
        def coarse(bm, subdivisions, radius):
            return make(bm, subdivisions=2, radius=radius)
        bmesh.ops.create_icosphere, was = coarse, make
        try:
            t.crown(lobes, True, salt, greens)
        finally:
            bmesh.ops.create_icosphere = was
    else:
        for c, q, tone in lobes:
            t.lump(c, q, greens[0] if tone < .5 else greens[1], salt+c[2], 1, .25, 'leaves')


# ------------------------------------------------------------------------------------------------ and those that do not
def snag(near, salt, high):
    """Burnt through: a black spike with its thick branches left, embers' grey on the weather side."""
    t = Wood()
    g = np.random.default_rng(400+salt)
    at = stem(t, high, .27, near, 'charr', salt)
    for k in range(13 if near else 4):
        a, z = k*2.4+g.uniform(-.3, .3), 1.9+(high-2.6)*(k+.5)/(13 if near else 4)
        t.dead(at(z), Vector((cos(a), sin(a), g.uniform(-.1, .35))), g.uniform(.4, 1.9)*(1-.4*z/high), .06, 'charb' if k % 3 == 0 else 'charr', near)
    t.splinters(at(high-.6), .16, 5, 1.6, salt, 'charb')
    if near:
        t.lump((0, 0, -.06), (.95, .9, .16), 'ash', salt, 1)
    return t


def broken(near, salt, high):
    """Snapped: a stump as high as cover, torn pale on top, a hinge of bark down one side."""
    t = Wood()
    r = .29
    g = np.random.default_rng(500+salt)
    t.limb([(0, 0, -.5), (0, 0, 0), (0, 0, .6), (.02, 0, high)], (r*1.5, r*1.3, r, r*.9), 12 if near else 6, 'barka')
    t.lump((.02, 0, high-.02), (r*.88, r*.88, .10), 'pale', salt, 1, .5)
    t.splinters(Vector((.02, 0, high-.10)), r, 14 if near else 5, 1.05, salt)
    if near:
        for k in range(5):
            a = 2*pi*k/5+g.uniform(-.3, .3)
            d = Vector((cos(a), sin(a), 0))
            t.limb([d*r*.6+Z*.38, d*r*1.7+Z*.08, d*r*(2.6+g.random())-Z*.12], (r*.42, r*.30, r*.10), 6, 'barka')
        for k in range(5):                                     # splinters thrown round it
            a, o = g.uniform(0, 6.3), g.uniform(.7, 2.4)
            p = Vector((cos(a)*o, sin(a)*o, .05))
            t.limb([p, p+Vector((g.uniform(-.4, .4), g.uniform(-.4, .4), .05))], (.035, .008), 4, 'pale')
    return t


def fallen(near, salt, long, roots=False, tints=('rusta', 'rustb')):
    """A tree on the ground along +x from its torn end (or its root plate): its crown crushed under it and browning."""
    t = Wood()
    g = np.random.default_rng(600+salt)
    r = .27
    line = [Vector((0, 0, .30 if not roots else .62)), Vector((long*.35, .15, .34)), Vector((long*.7, -.1, .30)), Vector((long, .1, .22))]
    t.limb(line, (r, r*.85, r*.55, .03), 10 if near else 5, 'barka')
    if roots:
        t.lump((-.15, 0, .75), (.34, 1.75, 1.45), 'earth', salt, 3 if near else 2, .5)
        for k in range(18 if near else 6):
            a = 2*pi*k/(18 if near else 6)
            d = Vector((0, cos(a), sin(a)))
            p = Vector((-.2, 0, .75))+d*g.uniform(.5, 1.1)
            e = p+d*g.uniform(.6, 1.5)+Vector((g.uniform(-.7, .4), 0, 0))
            e.z = max(e.z, .02)
            t.limb([p, p.lerp(e, .5)+Vector((g.uniform(-.2, .1), 0, .1)), e], (.09, .06, .015), 5, 'earthb' if k % 3 else 'barka')
    else:
        t.splinters(Vector((.12, 0, .30)), r*.9, 11 if near else 4, .95, salt, way=Vector((-1, 0, 0)))
    for k in range(34 if near else 9):                          # boughs, flattened on the ground
        f = .34+.64*(k+.5)/(34 if near else 9)
        p = line[1].lerp(line[3], (f-.34)/.66)
        s = 1 if k % 2 else -1
        L = 2.3*(1-f)**.6+.35
        a = s*(1.15+g.uniform(-.35, .25))
        up = g.uniform(-.05, .30)
        t.bough(p, Vector((cos(a), sin(a), up)), L*g.uniform(.75, 1.1), (.50 if near else .95), .30, tints, g.uniform(.65, 1.0), 4 if near else 2, k*.23)
    for k in range(7 if near else 0):
        f = g.uniform(.2, .7)
        p = Vector((long*f, 0, .4))
        t.dead(p, Vector((g.uniform(.1, .5), g.uniform(-.6, .6), 1.)).normalized(), g.uniform(.5, 1.3), .04)
    return t


# ------------------------------------------------------------------------------------------------ the forest's floor
def patch(kind, salt):
    """1.5 m square of what grows there."""
    t = Wood()
    g = np.random.default_rng(700+salt+len(kind)*17)
    spot = lambda k=.72: (g.uniform(-k, k), g.uniform(-k, k), -.01)
    def tuft(at, n, high, wide, tints, spread, joints=2):
        for _ in range(n):
            a = g.uniform(0, 2*pi)
            t.blade((at[0]+spread*cos(a)*g.random(), at[1]+spread*sin(a)*g.random(), at[2]), (cos(a), sin(a)), high*g.uniform(.6, 1.15), wide*g.uniform(.8, 1.2), tints, g.uniform(.2, .7), joints)
    def fern(at, n, long):
        a0 = g.uniform(0, 6)
        for k in range(n):
            t.frond(at, a0+2*pi*k/n+g.uniform(-.25, .25), long*g.uniform(.75, 1.1), ('fern', 'fernb'), g.uniform(.85, 1.1))
    def twig(at, tint='barka'):
        a = g.uniform(0, 6.3)
        p = Vector(at)+Z*.03
        t.limb([p, p+Vector((cos(a), sin(a), .06))*g.uniform(.25, .6)], (.014, .005), 3, tint)
    if kind == 'Moss':                                          # under the spruces: moss cushions, sticks, a mushroom or two
        for k in range(5):
            x, y, _ = spot(.6)
            r = g.uniform(.10, .26)
            t.lump((x, y, -.02), (r*1.3, r, r*.42), 'moss', salt+k, 1, .4, 'leaves')
        for _ in range(7):
            twig(spot())
        for k in range(3):
            tuft(spot(), 5, .16, .007, ('bladedeep', 'blade'), .07)
        for k in range((0, 3, 1)[salt % 3]):
            x, y, _ = spot(.5)
            t.limb([(x, y, 0), (x, y, .07)], (.012, .010), 5, 'daisy')
            t.lump((x, y, .075), (.042, .042, .022), 'cap', k, 1, .05)
    elif kind == 'Fern':
        fern((g.uniform(-.2, .2), g.uniform(-.2, .2), 0), 9, .85)
        fern(spot(.6), 6, .50)
        for k in range(4):
            tuft(spot(), 6, .26, .008, ('bladedeep', 'blade'), .10, 3)
        twig(spot())
    elif kind == 'Grass':
        for k in range(12):
            tuft(spot(), 8, .30 if k % 3 else .46, .009, ('bladedeep', 'blade' if k % 4 else 'straw'), .10, 3)
        for k in range(7):
            x, y, _ = spot()
            h, a = g.uniform(.45, .65), g.uniform(0, 6)
            t.blade((x, y, 0), (cos(a), sin(a)), h, .004, ('blade', 'straw'), .2, 2)
            for e in range(3):
                t.blade((x+.045*h*cos(a), y+.045*h*sin(a), h*.8), (cos(a+2.1*e), sin(a+2.1*e)), .12, .009, ('straw', 'seed'), .3, 1)
    elif kind == 'Bramble':
        for k in range(9):                                       # arching canes with leaves in threes
            x, y, _ = spot(.4)
            a, L, h = g.uniform(0, 6.3), g.uniform(.6, 1.0), g.uniform(.35, .62)
            pts = [Vector((x+cos(a)*L*q, y+sin(a)*L*q, h*sin(pi*min(1, q*.85+.06)))) for q in (0, .25, .5, .75, 1.)]
            t.limb(pts, (.012, .011, .010, .008, .004), 4, 'rusta')
            for p in pts[1:]:
                for e in range(4):
                    b = g.uniform(0, 6.3)
                    t.blade(p, (cos(b), sin(b)), .15, .045, ('bram', 'fern'), 1.1, 2)
        for k in range(3):
            tuft(spot(), 6, .35, .010, ('bladedeep', 'blade'), .12, 3)
    elif kind == 'Ash':                                          # where it burnt: charcoal, first green, fireweed
        for _ in range(8):
            twig(spot(), 'charr')
        for k in range(3):
            x, y, _ = spot(.6)
            t.lump((x, y, -.01), (g.uniform(.08, .2), .09, .05), 'charb', salt+k, 1, .5)
        for k in range((2, 5, 0)[salt % 3]):
            x, y, _ = spot(.6)
            h = g.uniform(.55, .95)
            t.blade((x, y, 0), (.2, .1), h, .008, ('rusta', 'blade'), .08, 2)
            for j in range(7):
                a = j*2.4
                t.blade((x, y, h*(.18+.07*j)), (cos(a), sin(a)), .15, .018, ('bladedeep', 'blade'), .9, 1)
            for j in range(8):
                a = j*2.4
                t.blade((x, y, h*(.70+.035*j)), (cos(a), sin(a)), .055, .022, ('fire', 'fire'), .9, 1)
        tuft(spot(), 6, .12, .007, ('bladedeep', 'blade'), .08)
    else:                                                         # Dirt: thrown earth, stones, roots, a scrap of grass
        for k in range(6):
            x, y, _ = spot()
            r = g.uniform(.05, .17)
            t.lump((x, y, r*.2), (r*1.2, r, r*.7), 'earthb' if k % 3 else 'stonea', salt*7+k, 1, .5)
        for k in range(3):
            twig(spot(), 'earthb')
        tuft(spot(), 5, .16, .007, ('bladedeep', 'straw'), .07)
    return t


def rock(near, salt, size):
    t = Wood()
    t.lump((0, 0, size*.28), (size, size*.78, size*.62), 'stonea', salt, 3 if near else 1, .55, 'bark', 'moss')
    if near:
        t.lump((size*.9, size*.3, size*.05), (size*.35, size*.3, size*.22), 'stonea', salt+2, 2, .5, 'bark', 'moss')
    return t


def log(near, salt):
    """An old one, 5 m along x, mossed, with a shelf of fungus."""
    t = Wood()
    n = 14 if near else 6
    t.limb([(-2.5, 0, .26), (-.8, .06, .27), (1., -.05, .24), (2.5, .04, .20)], (.30, .29, .26, .22), n, 'barka')
    for x, r, g in ((-2.5, .29, -1), (2.5, .21, 1)):
        t.lump((x+.01*g, 0, .26 if g < 0 else .20), (.03, r, r), 'pale', salt, 1, .1)
    if near:
        for k in range(8):
            x = -2.1+k*.56
            t.lump((x, .04*(-1)**k, .47-.02*k), (.34, .20, .075), 'moss', salt+k, 2, .5, 'leaves')
        for k in range(5):
            t.lump((-1.2+k*.17, -.28, .28+.03*(k % 2)), (.08, .07, .02), 'pale', k, 1, .2)
        t.dead(Vector((.6, .1, .4)), Vector((.3, .7, .6)).normalized(), .8, .05)
        for k in range(3):
            t.frond((-1.6+k*1.4, .42, 0), 1.2+k*.4, .5, ('fern', 'fernb'))
    return t


def sapling(near, salt):
    """A young spruce, up to a player's chest or over his head."""
    t = Wood()
    g = np.random.default_rng(800+salt)
    h = (1.5, 2.6)[salt % 2]
    t.limb([(0, 0, -.2), (0, 0, h*.5), (0, 0, h)], (.035, .025, .006), 6 if near else 3, 'barka')
    tiers = 9 if near else 3
    for i in range(tiers):
        f = i/(tiers-1)
        for k in range(6 if near else 4):
            a = 2*pi*(k+.5*(i % 2))/6+g.uniform(-.2, .2) if near else pi*k/2+i
            t.bough(Vector((0, 0, h*(.10+.86*f))), Vector((cos(a), sin(a), .22)), h*.34*(1-f)**.8+.07, .16 if near else .34, .06, ('spruce', 'spruceb'), .7+.4*f, 3 if near else 1, k*.2)
    return t


TREES = {'Spruce0': (spruce, 1, 18.5), 'Spruce1': (spruce, 2, 16.), 'Spruce2': (spruce, 3, 20.5), 'Pine0': (pine, 1, 17.5), 'Pine1': (pine, 2, 15.5), 'Beech0': (beech, 1, 14.5), 'Beech1': (beech, 2, 13.),
         'Snag0': (snag, 1, 9.5), 'Snag1': (snag, 2, 7.6), 'Snag2': (snag, 3, 11.), 'Broken0': (broken, 1, 1.5), 'Broken1': (broken, 2, 2.4), 'Broken2': (broken, 3, 3.5),
         'Fallen0': (fallen, 1, 12.), 'Fallen1': (fallen, 2, 9.5), 'Thrown0': (fallen, 3, 14., True), 'Thrown1': (fallen, 4, 12., True, ('spruce', 'rustb')),
         'Rock0': (rock, 1, .9), 'Rock1': (rock, 5, .55), 'Log0': (log, 1), 'Sapling0': (sapling, 0), 'Sapling1': (sapling, 1)}
MODELS = {}
for n_, (f_, *a_) in TREES.items():
    MODELS[n_] = lambda f=f_, a=a_: f(True, *a)
    MODELS[n_+'-far'] = lambda f=f_, a=a_: f(False, *a)
COVER = {f'{k}{i}': (lambda k=k, i=i: patch(k, i)) for k in ('Moss', 'Fern', 'Grass', 'Bramble', 'Ash', 'Dirt') for i in range(3)}


def main():
    shots = ARGS[1] if ARGS[:1] == ['--shots'] else None
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    mats = {'leaves': leaves(), 'bark': bark()}
    plain = fk.b1.bc.material('Blade', (1, 1, 1), .85)
    plain.use_backface_culling = False
    made, total = {}, {}
    for name, draw in {**MODELS, **COVER}.items():
        t = draw()
        if name.endswith('-far') or name in COVER:                # one surface, so one draw
            t.m = ['leaves']*len(t.m)
        made[name], total[name] = t.build(name, {'leaves': plain, 'bark': plain} if name in COVER or name.endswith('-far') else mats)
    print('triangles', total)
    vertex_tint.wire()
    if shots:
        picture(shots, made)
        return
    bpy.ops.export_scene.gltf(filepath=str(ROOT/'game/assets/maps/hullfall/woods.glb'), export_format='GLB', export_apply=True, export_yup=True, export_tangents=True, export_vertex_color='MATERIAL')
    sk.slim(ROOT/'game/assets/maps/hullfall/woods.glb')
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/'woods.blend'), compress=True)


def picture(folder, made):
    """A row of all of them, and a piece of forest."""
    import hub as h
    sc = bpy.context.scene
    bm = bmesh.new()
    bmesh.ops.create_grid(bm, x_segments=2, y_segments=2, size=400)
    me = bpy.data.meshes.new('ground')
    bm.to_mesh(me)
    me.materials.append(fk.b1.bc.material('Ground', (.10, .085, .045), .95))
    sc.collection.objects.link(bpy.data.objects.new('ground', me))
    def put(n, x, y, yaw=0., k=1.):
        o = made[n].copy()
        sc.collection.objects.link(o)
        o.location, o.rotation_euler, o.scale = (x, y, 0), (0, 0, yaw), (k, k, k)
    x = 0
    for n in TREES:
        w = 14 if n[:3] in ('Fal', 'Thr') else 7 if n[:3] in ('Spr', 'Pin', 'Bee') else 4
        put(n, x, 0)
        put(n+'-far', x, 22)
        x += w
    for i, n in enumerate(COVER):
        for k in range(4):
            put(n, 4*(i//3)+1.5*(k % 2)+(i % 3)*0, -40-(i % 3)*3.4+1.5*(k//2), k*pi/2)
    g = np.random.default_rng(5)
    kinds = ['Spruce0', 'Spruce1', 'Spruce2', 'Spruce0', 'Pine0', 'Pine1', 'Beech0', 'Broken1', 'Broken2', 'Snag0']
    for i in range(-6, 7):
        for j in range(0, 14):
            px, py = 200+i*5.5+g.uniform(-1.6, 1.6), j*5.5+g.uniform(-1.6, 1.6)
            put(kinds[int(g.integers(0, len(kinds)))]+('' if j < 9 else '-far'), px, py, g.uniform(0, 6), g.uniform(.85, 1.1))
    for i in range(26):
        put(['Fallen0', 'Rock0', 'Log0', 'Sapling0', 'Sapling1', 'Thrown0', 'Rock1'][i % 7], 200+g.uniform(-22, 22), g.uniform(-4, 30), g.uniform(0, 6))
    for i in range(-14, 15):
        for j in range(-6, 22):
            n = noise.noise(Vector((i*.12, j*.12, 3)))
            put(('Moss' if n < -.1 else 'Fern' if n < .12 else 'Bramble' if n < .2 else 'Grass')+str(int(g.integers(0, 3))), 200+i*1.5, j*1.5, int(g.integers(0, 4))*pi/2)
    h.SHOTS = {'row': ((x*.5, -62, 9), (x*.5, 0, 6.5), 26), 'trees': ((18, -26, 2.), (20, 0, 8), 22), 'down': ((92, -13, 3.), (100, 0, .5), 22), 'cover': ((9, -56, 3.), (10, -42, 0), 24), 'wood': ((200, -9, 1.7), (201, 12, 3.4), 20), 'burnt': ((56, -13, 2), (60, 0, 3), 20)}
    h.SUN = dict(way=(.5, .55, -.75), energy=4.4, world=.55)
    h.ShipPen.lamps.clear()
    h.shoot(folder, ARGS[2:])


main()
