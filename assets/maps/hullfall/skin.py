"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/skin.py -- cryo|hub|crew|nose|tail [--shots <folder> [name ...]]

Her outside: what lies on the plain hull the rooms' scripts draw. Plating in courses with the windows sunk in it, the
lifeboats' hatches, radiators over the cryo hall, the walk along her spine, her name, and what the fall did to all of it:
soot, plates peeled up or gone and the frames under them. And the stumps where she broke: the cabins of the next section,
torn open, that can be climbed (`stump`).

Everything stands on the flat plates `hub.vault` draws, bay for bay, in the same frame as the part it covers.
Writes skin_<part>.blend, .glb and .ron."""
import random
import sys
from math import atan2, cos, degrees, pi, sin
from pathlib import Path
import bmesh
import bpy
from mathutils import Matrix, Vector
sys.path.insert(0, str(Path(__file__).resolve().parent))
import cryo_block as b
import hub as h
from cryo_block import TILT, X, Y, Z, nz
from hub import C, ShipPen, fk

WHAT = h.ARGS[0]
N, B = (24, 2.9) if WHAT == 'nose' else (18, 5.8)      # the plates' grid: the cockpit's dome is drawn finer
UP = .16                                             # how far the plating stands off the hull


def holes(module):
    """A room script's own idea of where her plates are gone."""
    m = __import__(module)
    return h.torn, h.low_torn, m


# sections: where it begins along the part, how many bays, its torn(x, a) and low_torn(x, a)
if WHAT == 'cryo':
    c = (h.torn, h.low_torn)
    bb = holes('cryo_b')
    dd = holes('cryo_d')
    BASE, SECTIONS = 210.-b.STEP*.75, [(0., 6, bb), (b.STEP, 6, c), (2*b.STEP, 6, dd)]
elif WHAT == 'hub':
    BASE, SECTIONS = 262., [(0., 20, holes('hub_wreck'))]
elif WHAT == 'tail':
    BASE, SECTIONS = 27., [(0., 18, holes('tail'))]
elif WHAT == 'crew':
    BASE, SECTIONS = 366.4, [(0., 16, holes('crew'))]
else:
    BASE, SECTIONS = 436., [(0., 20, (lambda x, a: False, lambda x, a: False))]
    import cockpit
h.BASE = BASE
rnd = random.Random({'cryo': 77, 'hub': 78, 'nose': 79, 'crew': 80, 'tail': 81}[WHAT])
h.rnd = b.rnd = rnd
C.update(fk.hexes(hullw='e6dccb', hullb='d8ccb8', hullc='c9bda9', under='8f88ac', underb='7f789c', pane='16222e', stripe='e0662f', foam='c9a368'))


NAMES = {'hub': [(62., 114., (0, 1))], 'cryo': [(4., 34., (1,)), (47., 66., (1,)), (81., 100., (1,))], 'crew': [(12., 86., (0, 1))], 'tail': [], 'nose': []}[WHAT]      # where something is painted


def burn(x, a, up=True):
    """How sooted she is here, 0 to 1: long tongues along her, the belly's more than the back's."""
    s = .55*nz(x*.035, a*2.6, 21.)+.35*nz(x*.12, a*5., 4.)+.25*nz(x*.5, a*9., 8.)
    wet = max(0, nz(x*1.3, a*.7, 31.)-.12)*1.5*min(1, abs(cos(a))+.3)          # and what a year of rain ran down her
    return min(max(s*2.3+(.20 if up else .40), 0)+wet, .96)


class Panel:
    """One flat plate of the hull and the frame on it: s along her 0 to 1, t round her 0 to 1, d metres off it."""
    def __init__(self, x0, x1, j, up, dx=0.):
        self.a0, self.a1 = pi*j/N, pi*(j+1)/N
        self.x0, self.x1, self.up = x0, x1, up
        self.q = [h.hull(x0, self.a0, up), h.hull(x1, self.a0, up), h.hull(x1, self.a1, up), h.hull(x0, self.a1, up)]
        q = self.q
        n = (q[1]-q[0]).cross(q[3]-q[0])
        self.n = (n if n.dot(q[0]-Vector((x0, 0, 0))) > 0 else -n).normalized()
        self.w = ((q[1]-q[0]).length+(q[2]-q[3]).length)/2
        self.t = ((q[3]-q[0]).length+(q[2]-q[1]).length)/2

    def at(self, s, t, d=0.):
        q = self.q
        return q[0].lerp(q[1], s).lerp(q[3].lerp(q[2], s), t)+self.n*d

    def dark(self, s, t, k=1.):
        x, a = self.x0+(self.x1-self.x0)*s, self.a0+(self.a1-self.a0)*t
        return k*(1-.80*burn(x, a, self.up))

    def plate(self, m, s0, s1, t0, t1, d=UP, tint='hullw', mat='worn', k=1., ch=.05, lift=None, base=0.):
        """A plate over part of the panel, its edges rolled down; `lift` raises its four corners (it has peeled)."""
        cs, ct = min(ch/self.w, (s1-s0)*.3), min(ch/self.t, (t1-t0)*.3)
        lift = lift or (0, 0, 0, 0)
        st = ((s0, t0), (s1, t0), (s1, t1), (s0, t1))
        ins = ((s0+cs, t0+ct), (s1-cs, t0+ct), (s1-cs, t1-ct), (s0+cs, t1-ct))
        top = [self.at(s, t, d+e) for (s, t), e in zip(ins, lift)]
        low = [self.at(s, t, base+e) for (s, t), e in zip(st, lift)]
        ks = [self.dark(s, t, k) for s, t in ins]
        u = self.q[1]-self.q[0]
        m.n += 1
        if any(lift):                                    # no longer flat: two triangles, and its back shows
            for f in ((0, 1, 2), (0, 2, 3)):
                m.face([top[i] for i in f], self.n, mat, tint, u, k=[ks[i] for i in f])
                m.face([low[i] for i in f], -self.n, 'metal', 'plumb', u, k=.6)
        else:
            m.face(top, self.n, mat, tint, u, k=ks)
        mid = sum(top, Vector())/4
        for i in range(4):
            o = (i+1) % 4
            m.face([low[i], low[o], top[o], top[i]], (top[i]+top[o])/2-mid, mat, tint, u, k=.62*min(ks[i], ks[o]))

    def rod(self, m, a, c, w, tall, tint, mat='worn', d=0., r=.01):
        m.bar(self.at(*a, d+tall/2), self.at(*c, d+tall/2), w, tall, tint, mat, up=self.n, r=r, ends=True)


# ------------------------------------------------------------------------------------------------ kinds of panel
def courses(m, p, i, tint=None, rows=2, sound=False):
    """Plain plating: courses with staggered joints."""
    for r in range(rows):
        cut = (.34, .60, .46, .70, .25)[(i*2+r*3) % 5]
        for s0, s1 in ((0., cut), (cut, 1.)):
            t0, t1 = r/rows, (r+1)/rows
            g = .012
            c = tint or rnd.choice(['hullw', 'hullw', 'hullw', 'hullb', 'hullc'])
            if not sound and rnd.random() < .05:
                bare(m, p, s0+g, s1-g, t0+g, t1-g)
                continue
            lift = None
            if not sound and rnd.random() < .05:
                e = rnd.uniform(.25, 1.1)
                lift = rnd.choice([(e, 0, 0, e*.6), (0, e*.5, e, 0), (0, 0, e, e), (e, e*.8, 0, 0)])
                bare(m, p, s0+g, s1-g, t0+g, t1-g)
            p.plate(m, s0+g, s1-g, t0+g, t1-g, UP+rnd.uniform(-.02, .02), c, k=rnd.uniform(.90, 1.04), lift=lift)
            if not sound and not lift and rnd.random() < .16:                                # a service plate with its bolts
                sa, ta = rnd.uniform(s0+.08, max(s0+.09, s1-.22)), t0+(t1-t0)*rnd.uniform(.2, .5)
                p.plate(m, sa, min(sa+.13, s1-.02), ta, ta+.13, UP+.05, rnd.choice(['plumb', 'under', 'stripe', 'hullc']), k=.9, base=UP-.03)


def bare(m, p, s0, s1, t0, t1):
    """Where a plate is gone: dark, the frames, what runs between them, a rag of the lagging."""
    u = p.q[1]-p.q[0]
    m.n += 1
    m.face([p.at(s, t, .015) for s, t in ((s0, t0), (s1, t0), (s1, t1), (s0, t1))], p.n, 'paint', 'char', u)
    k = max(2, round((s1-s0)*p.w/1.1))
    for i in range(k+1):
        s = s0+(s1-s0)*i/k
        p.rod(m, (s, t0), (s, t1), .07, .11, 'plumb', 'metal', .01)
    for i in range(3):
        t = t0+(t1-t0)*(.2+.3*i)
        p.rod(m, (s0, t), (s1, t), .05, .06, rnd.choice(['rust', 'teal', 'stripe', 'plumb']), 'worn', .03)
    for i in range(k):
        if rnd.random() < .45:
            a, c = s0+(s1-s0)*(i+.1)/k, s0+(s1-s0)*(i+.9)/k
            ta = rnd.uniform(t0, (t0+t1)/2)
            p.plate(m, a, c, ta+.02, min(t1-.02, ta+.4*(t1-t0)), .07, 'foam', 'soft', k=rnd.uniform(.5, .9), ch=.04)


def windows(m, p, i, n=2, lo=.30, hi=.66):
    """A row of cabin windows sunk between two courses: glazed, broken, or with the shutter down."""
    p.plate(m, .012, .988, .012, lo-.008, UP, rnd.choice(['hullw', 'hullb']), k=rnd.uniform(.92, 1.03))
    p.plate(m, .012, .988, hi+.008, .988, UP, rnd.choice(['hullw', 'hullw', 'hullb']), k=rnd.uniform(.92, 1.03))
    e = .10
    for k in range(n+1):
        s = k/n
        p.plate(m, max(s-e/2, .012), min(s+e/2, .988), lo+.004, hi-.004, UP-.01, 'hullc', k=.95)
    for k in range(n):
        s0, s1 = k/n+e/2, (k+1)/n-e/2
        r = rnd.random()
        fr = .24/p.w, .20/p.t
        for a, c, d, f in ((s0, s1, lo, lo+fr[1]), (s0, s1, hi-fr[1], hi), (s0, s0+fr[0], lo+fr[1], hi-fr[1]), (s1-fr[0], s1, lo+fr[1], hi-fr[1])):
            p.plate(m, a, c, d, f, UP+.05, 'kick', 'worn', k=.9, ch=.06)
        g = [(s0+fr[0], lo+fr[1]), (s1-fr[0], lo+fr[1]), (s1-fr[0], hi-fr[1]), (s0+fr[0], hi-fr[1])]
        u = p.q[1]-p.q[0]
        if r < .20:                                                             # its shutter came down
            for q in range(4):
                a, c = g[0][1]+(g[2][1]-g[0][1])*q/4, g[0][1]+(g[2][1]-g[0][1])*(q+1)/4
                p.plate(m, g[0][0], g[1][0], a, c, .10, 'under', 'worn', k=rnd.uniform(.8, 1.), ch=.05)
            continue
        m.n += 1
        if r < .55:                                                             # broken: dark, a curtain, teeth of glass
            m.face([p.at(s, t, .02) for s, t in g], p.n, 'paint', 'black', u)
            if rnd.random() < .6:
                a = g[0][0]+(g[1][0]-g[0][0])*rnd.uniform(0, .6)
                p.plate(m, a, a+(g[1][0]-g[0][0])*.32, g[0][1]+rnd.uniform(0, .10), g[2][1], .05, rnd.choice(['cloth1', 'cloth2', 'cloth3', 'cream2']), 'soft', k=.8)
            for q in range(5):
                (s2, t2), (s3, t3) = g[q % 4], g[(q+1) % 4]
                f = rnd.uniform(0, .7)
                a, c = (s2+(s3-s2)*f, t2+(t3-t2)*f), (s2+(s3-s2)*(f+.25), t2+(t3-t2)*(f+.25))
                v = ((a[0]+c[0])/2+((g[0][0]+g[1][0])/2-(a[0]+c[0])/2)*.5, (a[1]+c[1])/2+((g[0][1]+g[2][1])/2-(a[1]+c[1])/2)*.5)
                m.face([p.at(*a, .10), p.at(*c, .10), p.at(*v, .10)], p.n, 'water', 'pane', u, k=2.)
        else:
            m.face([p.at(s, t, .07) for s, t in g], p.n, 'water', 'pane', u, k=rnd.uniform(.8, 1.8))
            if rnd.random() < .5:
                p.rod(m, ((g[0][0]+g[1][0])/2, g[0][1]), ((g[0][0]+g[1][0])/2, g[2][1]), .07, .07, 'kick', d=.06)


def boat(m, p, gone, num):
    """A lifeboat's port: a round lid three metres wide in a square coaming, or the empty tube it left by."""
    courses_round(m, p, .16, .84, .10, .90)
    c, n = p.at(.5, .5), p.n
    u = (p.q[1]-p.q[0]).normalized()
    v = n.cross(u)
    r = min(p.t*.36, 1.75)
    ring = lambda k, d, w=0.: [c+(u*cos(2*pi*i/20)+v*sin(2*pi*i/20))*(r*k+w)+n*d for i in range(20)]
    def band(a, z, tint, mat='worn', k=1., out=None):
        for i in range(20):
            o = (i+1) % 20
            mid = (a[i]+a[o])/2-c
            m.face([a[i], a[o], z[o], z[i]], out(mid) if out else n, mat, tint, u, k=k*(1.15 if v.dot(mid) > 0 else .85))
    m.n += 1
    band(ring(1.32, .04), ring(1.26, .30), 'stripe', out=lambda q: q)
    band(ring(1.26, .30), ring(1.04, .30), 'stripe')
    band(ring(1.04, .30), ring(1., .03), 'kick', out=lambda q: -q)
    if gone:
        m.face(ring(1., .03), n, 'paint', 'black', u)
        for i in range(0, 20, 5):                                              # its rails
            q = (ring(.9, .05)[i], ring(1.12, .75)[i])
            m.bar(q[0], q[1], .10, .16, 'plumb', 'metal', up=u, r=.01)
        band(ring(.80, .04), ring(.72, .04), 'scorch', 'paint')
    else:
        band(ring(.98, .05), ring(.86, .26), 'hullb', out=lambda q: q+n*r)
        m.face(ring(.86, .26), n, 'worn', 'hullw', u, k=.95)
        for g in (-1, 1):
            m.bar(c+u*g*r*.42-v*r*.3+n*.33, c+u*g*r*.42+v*r*.3+n*.33, .10, .09, 'stripe', 'worn', up=n)
        for i in range(8):
            q = ring(1.15, .30)[i*20//8]
            m.tube(q, q+n*.07, .07, 'plumb', 'metal', 6)
    m.print('chalk0' if gone and num % 3 == 0 else 'mark', c+u*r*1.62+v*r*.9+n*(UP+.03), u, v, .8) if num % 2 and 'mark' in m.prints.at else None


def courses_round(m, p, s0, s1, t0, t1):
    for a, c, d, f in ((.012, s0, .012, .988), (s1, .988, .012, .988), (s0+.008, s1-.008, .012, t0), (s0+.008, s1-.008, t1, .988)):
        p.plate(m, a, c, d, f, UP, rnd.choice(['hullw', 'hullb']), k=rnd.uniform(.92, 1.03))
    p.plate(m, s0+.008, s1-.008, t0+.008, t1-.008, .05, 'hullc', k=.8)


def radiator(m, p, i):
    """A cooling panel over the cryo hall: thin fins between two manifolds, a few combed flat."""
    p.plate(m, .012, .988, .012, .988, .05, 'plumb', 'metal', k=.8)
    for t in (.07, .93):
        a, c = p.at(.03, t, .20), p.at(.97, t, .20)
        m.tube(a, c, .13, 'hullc', 'worn', 8)
        for s in (.2, .5, .8):
            p.rod(m, (s, t-.02), (s, t+.02), .10, .36, 'kick')
    lost = rnd.uniform(.1, .9), rnd.uniform(.05, .22)
    k = 30
    for q in range(k):
        s = .04+.92*(q+.5)/k
        if abs(s-lost[0]) < lost[1]*rnd.uniform(.6, 1.1):
            continue
        lean = .05*nz(s*7, i*3.1)
        a, c = p.at(s, .11, .05), p.at(s, .89, .05)
        o = (p.q[1]-p.q[0])*lean+p.n*.22
        for g in (1, -1):
            m.face([a, c, c+o, a+o], (p.q[1]-p.q[0])*g, 'worn', 'hullb' if q % 5 else 'under', c-a, k=.85*p.dark(s, .5))
    for t in (.36, .64):
        p.rod(m, (.03, t), (.97, t), .06, .06, 'stripe', d=.20)


def grille(m, p):
    """An air intake: louvres in a deep frame."""
    courses_round(m, p, .14, .86, .22, .78)
    for a, c, d, f in ((.14, .86, .22, .27), (.14, .86, .73, .78), (.14, .175, .27, .73), (.825, .86, .27, .73)):
        p.plate(m, a, c, d, f, UP+.12, 'kick', ch=.05)
    u = p.q[1]-p.q[0]
    m.face([p.at(s, t, .06) for s, t in ((.17, .26), (.83, .26), (.83, .74), (.17, .74))], p.n, 'paint', 'black', u)
    for i in range(7):
        t = .29+i*.063
        if rnd.random() < .12:
            continue
        m.face([p.at(.175, t, .08), p.at(.825, t, .08), p.at(.825, t+.045, .24), p.at(.175, t+.045, .24)], p.n-(p.q[3]-p.q[0]).normalized(), 'worn', 'plumb', u)
        m.face([p.at(.175, t, .08), p.at(.825, t, .08), p.at(.825, t+.045, .24), p.at(.175, t+.045, .24)], -p.n+(p.q[3]-p.q[0]).normalized(), 'worn', 'char', u)


def hatch(m, p):
    """A crew hatch with its rungs."""
    courses(m, p, 1)
    c, n, u = p.at(.5, .5), p.n, (p.q[1]-p.q[0]).normalized()
    p.plate(m, .36, .64, .30, .70, UP+.14, 'stripe', ch=.12, base=UP-.05)
    p.plate(m, .39, .61, .34, .66, UP+.24, 'hullw', ch=.10, base=UP+.10)
    m.tube(c+n*(UP+.24), c+n*(UP+.36), .16, 'plumb', 'metal', 10)
    for i in range(4):
        m.bar(c+u*.28*cos(i*pi/4)+n*(UP+.36)+n.cross(u)*.28*sin(i*pi/4), c-u*.28*cos(i*pi/4)+n*(UP+.36)-n.cross(u)*.28*sin(i*pi/4), .04, .04, 'amber', 'worn', up=n)
    for i in range(8):
        t = .02+i*.035
        p.rod(m, (.45, t), (.55, t), .05, .07, 'amber', d=UP+.05)
    p.rod(m, (.70, .2), (.70, .8), .05, .05, 'amber', d=UP+.22)
    for t in (.2, .5, .8):
        p.rod(m, (.69, t), (.71, t), .05, .24, 'plumb', d=UP)


def spine(m, p, i, last):
    """The top of her: the walk between two rails, pipes beside it, a mast now and then, snapped or bent."""
    courses(m, p, i, 'hullb')
    if last:                                                                  # the panel whose far edge is the very top
        a, c = p.at(0, .93, UP+.10), p.at(1, .93, UP+.10)
        m.bar(a, c, 1.3, .10, 'plumb', 'plate', up=p.n, r=.02)
        for k in range(4):
            s = (k+.5)/4
            if nz(p.x0*.2, k*.7, 5.) > -.18:
                q = p.at(s, .84, UP)
                m.bar(q, q+Z*1.05, .06, .06, 'amber', 'worn')
                if k < 3:
                    m.bar(q+Z*1.03, p.at(s+.25, .84, UP)+Z*1.03, .06, .06, 'amber', 'worn')
    for t, r, tint in ((.30, .16, 'hullc'), (.42, .10, 'stripe')):
        if nz(p.x0*.3, t*9, 2.) > -.25:
            m.tube(p.at(0, t, UP+r+.05), p.at(1, t, UP+r+.05), r, tint, 'worn', 8)
            p.rod(m, (.5, t-.03), (.5, t+.03), .16, .2+r, 'kick', d=UP-.05)
    if i % 5 == 3 and not last:
        q = p.at(.5, .62, UP)
        tip = q+Vector((rnd.uniform(-2.5, 1.), rnd.uniform(-1.5, 1.5), rnd.uniform(3., 6.5)))
        m.lathe(q-Z*.2, [(0, .7), (.35, .6), (.6, .25), (.8, .2)], 'kick', 'worn', 10)
        m.tube(q+Z*.4, tip, .13, 'hullc', 'worn', 8, r1=.05)
        for k in range(3):
            e = q.lerp(tip, .45+.2*k)
            m.bar(e-Y*(.9-.2*k), e+Y*(.9-.2*k), .06, .06, 'hullc', 'worn')
        for s in (-1, 1):
            m.tube(tip.lerp(q, .2), q+Vector((s*2., s*.8, -.3)), .015, 'plumb', 'metal', 4)


# ------------------------------------------------------------------------------------------------ the whole of it
def skin(pens):
    for sec, (x0, bays, hole) in enumerate(SECTIONS):
        torn, low = hole[0], hole[1]
        for i in range(bays):
            many = round(11.6/B)
            m = pens(f'skin_{sec}_{i//many:02d}') if i % many == 0 else m
            xa, xb = x0+i*B, x0+(i+1)*B
            xm = i*B+B/2                                                  # in the section's own metres
            for up in (True, False):
                for j in range(N):
                    jj = min(j, N-1-j)
                    if not up and jj > (99 if WHAT == 'nose' else 1):
                        continue
                    am = pi*(j+.5)/N
                    if (torn if up else low)(xm, am):
                        continue
                    if WHAT == 'nose' and (xb > 57.5 or up and cockpit.glazed(xm, am)):
                        continue
                    edge = any((torn if up else low)(xm+dx, am+da) for dx, da in ((B, 0), (-B, 0), (0, pi/N), (0, -pi/N)))
                    p = Panel(xa, xb, j, up)
                    if p.t < .8:
                        continue
                    if edge:                                              # by a tear: bent up, scorched, half of it off
                        bare(m, p, .01, .99, .01, .99)
                        for r in range(2):
                            for s in range(2):
                                if rnd.random() < .55:
                                    e = [rnd.uniform(0, 1.4) if rnd.random() < .5 else 0 for _ in range(4)]
                                    p.plate(m, s*.5+.01, s*.5+.49, r*.5+.01, r*.5+.49, UP, 'hullc', k=.45, lift=e if any(e) else None)
                        continue
                    if not up:
                        if jj == 0 and i % 4 == 1:
                            grille(m, p)
                        else:
                            courses(m, p, i+j, rnd.choice(['under', 'under', 'underb']))
                        continue
                    if any(n0-2 < xm+x0 < n1 and j_ in js for n0, n1, js in NAMES for j_ in (jj,)):
                        courses(m, p, i+j, sound=True)
                    elif WHAT == 'cryo':
                        k = (i+sec*6)
                        if jj in (4, 5) and k % 3 != 2:
                            radiator(m, p, k*18+j)
                        elif jj == 2:
                            windows(m, p, i, 3, .36, .60)
                        elif jj == 1 and k % 4 == 2:
                            hatch(m, p)
                        elif jj == 0 and k % 3 == 0:
                            grille(m, p)
                        elif jj == 8:
                            spine(m, p, k, j == 8)
                        else:
                            courses(m, p, i+j)
                    elif WHAT == 'tail':                                  # no cabins here: what cools the drives, and what feeds them
                        if jj in (3, 4, 6) and i % 4 != 3:
                            radiator(m, p, i*18+j)
                        elif jj in (1, 2) and i % 3 == 1:
                            grille(m, p)
                        elif jj == 5 and i % 5 == 2:
                            hatch(m, p)
                        elif jj == 8:
                            spine(m, p, i, j == 8)
                        else:
                            courses(m, p, i+j)
                    elif WHAT == 'nose':
                        if jj in (3, 5, 7):
                            windows(m, p, i, 1)
                        elif jj == 1 and i % 6 == 3:
                            grille(m, p)
                        elif jj == 11:
                            spine(m, p, i, j == 11)
                        else:
                            courses(m, p, i+j)
                    elif jj in (2, 3, 5):
                        windows(m, p, i)
                    elif jj == 1 and i % 2 == 0:
                        boat(m, p, rnd.random() < .45, i+j)
                    elif jj == 0 and i % 5 == 3:
                        grille(m, p)
                    elif jj == 7 and i % 6 == 2:
                        hatch(m, p)
                    elif jj == 8:
                        spine(m, p, i, j == 8)
                    else:
                        courses(m, p, i+j)
        if sec:                                                           # the strap over the joint to the block before it
            m = pens(f'strap_{sec}')
            for j in range(N*2):
                a0, a1 = pi*j/N/2, pi*(j+1)/N/2
                xx = x0-.35
                p, q = h.hull(xx, a0), h.hull(xx, a1)
                n = ((p+q)/2-Vector((xx, 0, 0))).normalized()
                m.bar(p+n*.12, q+n*.12, 1.5, .44, 'hullc', 'worn', up=n, r=.08, ends=False)
                if j % 2:
                    m.bar(p+n*.36-X*.55, p+n*.36+X*.55, .35, .14, 'kick', 'worn', up=n, r=.03)


def word(m, text, x, a0, size, sides=(-1, 1)):
    """Her name, painted along her shoulder: read from the ground on either side, flaked."""
    cu = bpy.data.curves.new('t', 'FONT')
    cu.body, cu.size, cu.resolution_u = text, size, 4
    o = bpy.data.objects.new('t', cu)
    bpy.context.scene.collection.objects.link(o)
    bpy.context.view_layer.update()
    me = bpy.data.meshes.new_from_object(o)
    bpy.data.objects.remove(o)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.triangulate(bm, faces=bm.faces)
    for _ in range(5):
        bmesh.ops.subdivide_edges(bm, edges=[e for e in bm.edges if e.calc_length() > .75], cuts=1, use_grid_fill=True)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
    wide = max(v.co.x for v in bm.verts)
    seen = {}
    for side in sides:
        def at(co):
            xx = x+co.x if side < 0 else x+wide-co.x
            tall = 45.33*h.key(h.KT, (h.BASE+xx*.75)/480)
            a = a0+co.y/tall
            sec = max(s for s, _, _ in SECTIONS if s <= xx+.01)
            i, j = int((xx-sec)/B), int(a/pi*N)
            k = (i, j, sec, side)
            if k not in seen:
                seen[k] = Panel(sec+i*B, sec+(i+1)*B, j if side > 0 else N-1-j, True)
            f = a/pi*N-j
            return seen[k].at((xx-sec)/B-i, f if side > 0 else 1-f, UP+.045), xx, a
        for f in bm.faces:
            ps = [at(v.co) for v in f.verts]
            xx, a = sum(p[1] for p in ps)/len(ps), sum(p[2] for p in ps)/len(ps)
            if nz(xx*.45, a*8, 3.+side)*(.8 if size > 5 else .3)+.7*nz(xx*2.4, a*50, 6.) > (.30 if size > 5 else .36):         # small words keep every letter
                continue
            q = [p[0] for p in ps]
            m.face(q, sum(q, Vector())/3-Vector((xx, 0, 1.1)), 'worn', 'stripe', X, k=1-.6*burn(xx, a))
    bm.free()


# ------------------------------------------------------------------------------------------------ where she broke
def stump(pens, level, x, way, levels, tints, ways=()):
    """The torn end of the section beyond x: its skin in rags, decks and cabins open to the air, a stair that still goes up
    them. Drawn in a frame that looks out of the tear (+x out). `ways`: where a door leads on into her, as (which deck, y0, y1)."""
    H = lambda u, a, up=True, i=0.: Vector((u, *h.hull(x+way*u, a, up, i)[1:]))
    def half(u, z):
        for k in range(1, 60):
            p = H(u, pi/2*k/60, z >= 1.1, 1.0)
            if (p.z > z) == (z >= 1.1):
                return p.y
        return 0.
    far = lambda a, up: max(1.5, 5.5+7*nz(a*1.3, 3.1, 2.+up)+3.*nz(a*6, 1.7, 5.+up))
    new = lambda n: pens(f'stump_{"f" if way > 0 else "a"}_{n}')
    frame = lambda m: m.at((x, 0, 0), 0 if way > 0 else 180)

    m = new('shell')
    with frame(m):
        K = 44
        for up in (True, False):
            for j in range(K):
                a0, a1 = pi*j/K, pi*(j+1)/K
                L = far((a0+a1)/2, up)
                if not up and .18 < (a0+a1)/2 < pi-.18:
                    continue                                                    # under the earth
                n_ = max(1, round(L/2.9))
                for i in range(n_):
                    u0, u1 = L*i/n_, L*(i+1)/n_
                    q = [H(u0, a0, up), H(u1, a0, up), H(u1, a1, up), H(u0, a1, up)]
                    c = sum(q, Vector())/4
                    n = (q[1]-q[0]).cross(q[3]-q[0]).normalized()
                    n = n if n.dot(c-Vector((c.x, 0, 0))) > 0 else -n
                    s = 1-.7*u1/L
                    m.n += 1
                    m.face([p+n*.1 for p in q], n, 'worn', ('hullw', 'hullb', 'hullc')[(i+j) % 3] if up else 'under', X, k=s)
                    m.face([p-n*.35 for p in q], -n, 'paint', 'plumb', X, k=.7*s)
                    u, v = (q[1]-q[0]).normalized(), n.cross((q[1]-q[0]).normalized())
                    lu, lv = (q[1]-q[0]).length/2, abs((q[3]-c).dot(v))
                    m.solid_in('Hull', (-lu, -lv, -.5), (lu, lv, .1), c, u, v)
                e, f = H(L, a0, up), H(L, a1, up)                                     # teeth along the edge
                n = ((e+f)/2-Vector((L, 0, 0))).normalized()
                m.face([e+n*.1, f+n*.1, f-n*.35, e-n*.35], X, 'metal', 'soot', Y)
                for g in range(3):
                    p, q = e.lerp(f, g/3), e.lerp(f, (g+1)/3)
                    t = p.lerp(q, rnd.random())+X*rnd.uniform(.2, 1.8)+n*rnd.uniform(-.9, .5)
                    m.face([p, q, t], n, 'worn', 'hullc', k=.4)
                    m.face([p, q, t], -n, 'metal', 'soot')
                if j % 4 == 0:
                    for q_ in range(2):
                        p = H(L, a0+.03*q_, up)-n*.6
                        m.bar(p-X*L, p+X*rnd.uniform(.3, 2.6)-n*rnd.uniform(0, .8), .16, .30, 'plumb', 'metal', up=n)
            for k in range(1, 5):                                                    # her frames
                for j in range(K):
                    a0, a1 = pi*j/K, pi*(j+1)/K
                    if far((a0+a1)/2, up)+1.6*nz(j*.3, k, 7.) < k*2.6 or not up:
                        continue
                    p, q = H(k*2.6, a0, up, .75), H(k*2.6, a1, up, .75)
                    m.bar(p, q, .36, .62, 'lilac', 'worn', up=((p+q)/2-Vector((k*2.6, 0, 0))), r=.04, ends=False)

    side = 3.6
    lane = ((.75, 2.35), (2.55, 4.15))                                          # the stair's two flights, side by side
    rises = [q-p for p, q in zip(levels, levels[1:])]
    y0 = 4.4
    run = max(rises)/.64
    def length(y, z):
        """How far the deck at height z still reaches at y."""
        w = 4.6+4.2*nz(y*.16, z*.31, 9.+way)*1.5+1.2*nz(y*.9, z, 3.)
        if y0-2.2 < y < y0+run+2.2:
            w = max(w, 5.4)
        return min(max(w, 2.2), 11.)
    for k, z in enumerate(levels):
        m = new(f'deck_{k}')
        with frame(m):
            w = half(1., z+.3)
            if w < 5:
                continue
            step = 1.2
            cells = int(w/step)
            for i in range(-cells, cells):
                ya, yb = i*step, (i+1)*step
                yc = (ya+yb)/2
                L = length(yc, z)
                if half(L, z+.2) < abs(yc)+.7:
                    L = next((q*.5 for q in range(int(L*2), 1, -1) if half(q*.5, z+.2) >= abs(yc)+.7), 0)
                    if L < 1:
                        continue
                spans = [(.55, L)]
                if k:                                                              # the hole over the flight that comes up here
                    a, c = lane[(k-1) % 2]
                    lo, hi = y0-.2, y0+rises[k-1]/.64
                    if (k-1) % 2:
                        lo, hi = y0+run-rises[k-1]/.64, y0+run+.2
                    if lo-.6 < yc < hi:
                        spans = [(p, q) for p, q in ((.55, a-.05), (c+.05, L)) if q-p > .15]
                for p, q in spans:
                    m.solid('Deck', (p, ya, z-.32), (q, yb, z))
                    m.box((p, ya, z-.30), (q, yb, z-.02), 'hullc', 'worn', 0.)
                    m.bar((p, ya, z-.42), (q, ya, z-.42), .14, .26, 'plumb', 'worn', r=.01)
                    m.face([(p, ya, z), (q-.05, ya, z), (q-.05, yb, z), (p, yb, z)], Z, 'plate' if k == 0 or i % 3 == 0 else 'wood' if (k+i//3) % 2 else 'worn', 'floorb' if (k+i//3) % 2 else rnd.choice(['kick', 'floorb']), X, k=[1., .55, .55, 1.])
                for _ in range(2):                                                # bars and pipes sticking out of its edge
                    p = Vector((L-.3, rnd.uniform(ya, yb), z-.15))
                    if rnd.random() < .6:
                        m.pipe([p, p+Vector((rnd.uniform(.4, 1.3), rnd.uniform(-.2, .2), rnd.uniform(-.5, .1))), p+Vector((rnd.uniform(1.2, 2.2), rnd.uniform(-.5, .5), rnd.uniform(-1.8, -.4)))], rnd.uniform(.02, .06), rnd.choice(['rust', 'plumb', 'stripe', 'teal']), 'worn', 5)
                m.box((L-.06, ya, z-.34), (L+.03, yb-.05, z+.01), 'soot', 'metal', .01)
            if k+1 < len(levels) and half(2., levels[k+1]) > y0+run+2.:            # up to the next deck
                r = rises[k]/.64
                a, c = lane[k % 2]
                with m.at((0, 0, 0), 90):                                       # its x is the frame's y
                    if k % 2 == 0:
                        h.stair(m, (y0, y0+r), (-c, -a), z, levels[k+1], 'PosX', 'plumb')
                    else:
                        h.stair(m, (y0+run-r, y0+run), (-c, -a), z, levels[k+1], 'NegX', 'plumb')
            top = levels[k+1] if k+1 < len(levels) else z+3.4
            tall = top-z-.34 if k+1 < len(levels) else 3.0
            through = lambda a, c: any(d == k and a < y1 and c > y0_ for d, y0_, y1 in ways)
            for d, a, c in ways:                                                # the sill to the door
                if d == k:
                    m.block('Deck', (-.05, a-.3, z-.32), (.6, c+.3, z), 'kick', 'worn', .01)
            n = int(w/side)
            for i in range(-n, n+1):                                              # cabins
                y = i*side
                by_stair = y0-2.6 < y+side/2 < y0+run+2.4
                D = min(length(y, z), length(y+.6, z), length(y-.6, z))-.5
                if half(max(D, 1), z+tall) < abs(y)+.4:
                    continue
                if D > 1.6 and not (y0-1.2 < y < y0+run+1.4) and not through(y-.9, y+.9) and rnd.random() < .88:
                    cut = D*rnd.uniform(.55, 1.)
                    m.solid('Bulkhead', (.55, y-.08, z), (cut, y+.08, z+tall))
                    m.box((.55, y-.06, z), (cut, y+.06, z+tall), 'char', 'paint', 0.)
                    for g in (-1, 1):
                        for f in range(int(cut/1.4)):
                            for zz, hh, t in ((.62, 1.16, tints[(k+i) % len(tints)]), (2.2, tall-1.35, 'shellb')):
                                if rnd.random() < .86:
                                    m.pan((.62+1.4*f+.68, y+g*.06, z+zz), X*-g, Z, 1.34, hh, t, 'worn', .05, .04, k=rnd.uniform(.7, 1.)*(1-.3*f*1.4/cut))
                    m.box((cut-.05, y-.09, z+.3), (cut+.04, y+.09, z+tall-.2), 'soot', 'metal', .01)
                if i == n or half(1.5, z+2.) < max(abs(y), abs(y+side))+.3:
                    continue
                if through(y, y+side):
                    continue
                yc = y+side/2
                door = (i+k) % 3 == 0 and k > 0
                for f in range(2):                                              # the back wall, and a door shut in it
                    if not (door and f):
                        m.pan((.60, y+.95+f*1.72, z+tall/2), -Y, Z, 1.66, tall-.08, ('shell', 'bone', 'shellb')[(i+k) % 3], 'worn', .06, .05, k=rnd.uniform(.72, .95))
                if door:
                    m.pan((.60, y+2.67, z+1.1), -Y, Z, 1.2, 2.2, tints[(i+k+1) % len(tints)], 'worn', .10, .10, k=.9)
                    m.bar((.72, y+2.2, z+.9), (.72, y+2.2, z+1.3), .04, .05, 'brass', 'metal')
                if by_stair or D < 3.2:
                    if D > 2.6 and rnd.random() < .5:
                        w_rubble(m, 2., yc, z)
                    continue
                with m.at((.75, y+.15, z), 90):                                 # a cabin's things: its back wall is the frame's +y
                    furnish(m, D, (i*3+k*5+(way > 0)) % 6)
                if rnd.random() < .5:
                    p = Vector((rnd.uniform(1.2, max(1.3, D-.4)), yc, z+tall))
                    b.cable(m, [p, p+Vector((.2, .1, -.7)), p+Vector((.7, -.2, -1.1-rnd.random()))], .02, rnd.choice(['orange', 'char', 'teal']))

    m = new('hang')
    with frame(m):
        for _ in range(26):                                                    # what hangs out over the drop
            z = rnd.choice(levels[1:])
            w = half(3., z)
            y = rnd.uniform(-w, w)*.85
            p = Vector((length(y, z), y, z-.2))
            L = rnd.uniform(1.5, 5.)
            q = p+Vector((rnd.uniform(.2, 1.), rnd.uniform(-.6, .6), -L))
            b.cable(m, [p, p.lerp(q, .4)+X*.35, q], rnd.uniform(.018, .04), rnd.choice(['char', 'orange', 'stripe', 'char', 'teal']))
        for _ in range(8):
            z = rnd.choice(levels[1:])
            y = rnd.uniform(-1, 1)*half(3., z)*.7
            p = Vector((length(y, z)-.3, y, z+.03))
            m.sheet('paper', p-X*rnd.uniform(.3, 1.), X, Y, .2, rnd.random()*6)
        level_z = levels[0]
        for i in range(16):                                                     # what fell out
            y = rnd.uniform(-.8, .8)*half(3., 1.)
            w_rubble(m, rnd.uniform(5., 11.), y, level_z-.1)
        for u, y, yaw in ((8.2, -11., 24), (9.4, -2.4, -50), (7.4, 17., 80)):
            h.crate(m, u, y, yaw, tint=rnd.choice(['olive', 'orange', 'steel']), z=level_z)
        for u, y in ((10., 4.), (8.6, -17.), (9., 20.)):
            m.loose((u, y, level_z+.05))


def w_rubble(m, x, y, z):
    for _ in range(4):
        with m.at((x+rnd.gauss(0, .7), y+rnd.gauss(0, .7), z+rnd.uniform(.02, .16)), rnd.uniform(0, 360), rnd.uniform(-25, 25), rnd.uniform(-25, 25)):
            s = rnd.uniform(.25, .9)
            m.box((-s, -s*.5, -.03), (s, s*.4, .03), rnd.choice(['shell', 'hullc', 'plumb', 'teal', 'bone']), 'worn', .01)


def furnish(m, D, k):
    """What is left in a cabin D metres deep: the frame's x runs along its back wall (0 to 3.3), -y out to the tear."""
    if k in (0, 3):
        with m.at((.1, -.1, 0), -90):
            h.bed(m, 0, 0, 0, rnd.choice(['cream', 'ice', 'cloth3']), True)
        h.lockers(m, 1.7, -.75, 2, rnd.choice(['teal', 'orange', 'mint']))
        b.cloth(m, 1.8, -1.9, rnd.choice(['cloth1', 'cloth2', 'cloth4']))
    elif k in (1, 4):
        h.desk(m, 1.2, -.55, 0)
        h.chair(m, 1.6, -1.5, 40, 'seat', rnd.random() < .5)
        h.shelves(m, 2.6, -.5, 1.0, 2.1, .5, 'shell', 'shelf', .4) if D > 3 else None
        m.loose((1., -1.9, .03))
    elif k == 2:
        h.sofa(m, 1.5, -.6, 2.2, 0, 'seatb')
        h.table(m, 1.6, -1.8, .45, 'bone')
        h.chair(m, 2.7, -1.9, 100, 'seat', True)
        m.loose((1.6, -1.8, .76))
    else:
        h.lockers(m, .3, -.75, 5, 'orange')
        h.luggage(m, 1.5, -2., 4, .6)


def draw(pens, level):
    skin(pens)
    m = pens('name')
    if WHAT == 'hub':
        word(m, 'LONG', 64., .07, 13.)
        stump(pens, level, 116., 1, [0., 5.2, 8.7, 12.2, 15.7, 19.2], ['mint', 'teal', 'orange', 'lilac'])
    elif WHAT == 'tail':
        stump(pens, level, 104.4, 1, [0., 4.2, 7.7], ['teal', 'orange'], [(0, -2., 2.), (1, 12., 14.), (1, -14., -12.)])
    elif WHAT == 'crew':
        word(m, 'PATIENCE', 14., .07, 13.)
        lanes = [(k, *q) for k in (1, 2) for q in ((-14.9, -13.3), (13.3, 14.9))]
        stump(pens, level, 0., -1, [0., 5.2, 8.7, 12.2, 15.7, 19.2], ['orange', 'mint', 'lilac', 'teal'], [(0, -1.6, 1.6)]+lanes)
    elif WHAT == 'cryo':
        word(m, 'SLEEPERS B', 5., .20, 3.4)
        word(m, 'BLOCK C', 48., .20, 3.4)
        word(m, 'BLOCK D', 82., .20, 3.4)
        stump(pens, level, 0., -1, [0., 3.5, 7., 10.5, 14.], ['teal', 'orange', 'lilac', 'mint'])


h.SUN = dict(way=(.45, .55, -.62), energy=4.2, world=.5)
_t = lambda p: tuple(TILT @ Vector(p))
h.SHOTS = {n: (_t(e), _t(t), f) for n, (e, t, f) in dict(
    hub=dict(side=((40, -95, 14), (62, 0, 8), 24), near=((80, -62, 3), (88, -30, 14), 22), stump=((158, -22, 4), (116, 2, 9), 20), into=((131, -8, 2), (116, 4, 7), 18), top=((30, -30, 46), (80, -4, 20), 22)),
    cryo=dict(side=((30, -82, 12), (54, 0, 6), 22), near=((40, -48, 3), (52, -24, 11), 22), stump=((-38, 18, 3), (0, -2, 7), 20), into=((-14, 7, 2), (0, -3, 6), 18), top=((10, -26, 34), (60, -4, 14), 22)),
    crew=dict(side=((30, -100, 12), (50, 0, 8), 24), near=((20, -58, 3), (34, -30, 12), 22), stump=((-40, 20, 4), (0, -2, 9), 20), into=((-15, 6, 2), (0, -3, 6), 18), top=((10, -34, 46), (56, -4, 20), 22)),
    tail=dict(side=((24, -72, 16), (54, 0, 1), 24), stern=((-24, -26, 7), (34, 0, 1), 22), stump=((136, -20, 5), (104, 2, 5), 20)),
    nose=dict(side=((10, -110, 6), (30, 0, 4), 24), near=((14, -72, -4), (20, -40, 8), 22), top=((-10, -50, 44), (30, -4, 14), 22)))[WHAT].items()}

if __name__ == '__main__':
    b.run('skin_'+WHAT, 'The outside of the LONG PATIENCE over '+{'cryo': 'the cryo hall', 'hub': 'the hub', 'nose': 'the cockpit', 'crew': 'the crew decks', 'tail': 'the drives'}[WHAT], draw)
