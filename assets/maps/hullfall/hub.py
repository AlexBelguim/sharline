"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/hub.py -- [--shots <folder> [name ...]]

The LONG PATIENCE's hub: the concourse her passengers woke into, 116 m of it, as it lies in the wreck. Two storeys of
shops, wards and offices and an open lounge deck on either side of a hall under the ship's own vault; the voyage clock
has fallen across the hall, a bridge has come down into a ramp, the roof is torn open over the middle, and salvagers
have worked their way in from the break (low x), stripping the lining as they go.

Writes hub.blend, game/assets/maps/hullfall/hub.glb and game/assets/maps/hullfall/hub.ron (the solids, the places to
search, the lamps). Frame: metres, x toward the nose from the break, y to port, z up from the concourse's deck."""
import random
import sys
from math import atan2, copysign, cos, degrees, hypot, pi, sin, sqrt
from pathlib import Path
import bpy
import numpy as np
from mathutils import Vector, noise as mn
sys.path.insert(0, str(Path(__file__).resolve().parent))
import clinic_places as pl
import bar_places, galley_places, land_office_places, records_places
import shipkit as sk
from shipkit import C, ROOT, HERE, ShipPen, X, Y, Z, wall_pieces, fk, vertex_tint

ARGS = sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
rnd = random.Random(128)
BASE = 262.                                       # where the part begins along the ship (long_patience.py's metres)
LEN, L1, L2, T = 116., 5.2, 10.4, .4             # the hall's length, its upper decks' heights and thickness
SIDE = 18.                                        # the shop fronts' distance from the middle
BACK = 30.                                        # the rooms' back wall; behind it the service way and the hull
CELL, FIRST = 14., 16.                            # six rooms a side from x 16 to 100


# ------------------------------------------------------------------------------------------------ the hull's shape
# the ship's own lines (concept/long_patience.py), from which the hub is a slice: x here is (model x - 262) * 4/3
KT = [(0, .06), (.1, .15), (.3, .34), (.5, .56), (.7, .85), (.83, 1), (.92, .9), (.97, .62), (.99, .34), (1, 0)]
KB = [(0, .26), (.1, .42), (.3, .56), (.5, .73), (.7, .93), (.83, 1), (.92, .88), (.97, .6), (.99, .34), (1, 0)]


def key(k, u):
    for (a, p), (b, q) in zip(k, k[1:]):
        if u <= b:
            i = k.index((a, p))
            sl = lambda j: (k[min(j+1, len(k)-1)][1]-k[max(j-1, 0)][1])/(k[min(j+1, len(k)-1)][0]-k[max(j-1, 0)][0])
            t = (u-a)/(b-a)
            return (2*t**3-3*t*t+1)*p+(t**3-2*t*t+t)*sl(i)*(b-a)+(3*t*t-2*t**3)*q+(t**3-t*t)*sl(i+1)*(b-a)


def hull(x, a, up=True, inside=0.):
    """A point of the hull at angle a (0 port, pi starboard), `inside` metres in from the skin."""
    u = (BASE+x*.75)/480
    b, h = 48*key(KB, u)-inside, (45.33 if up else 26.67)*key(KT, u)-inside
    z = 1.1+h*max(sin(a), 0)**.92
    return Vector((x, b*copysign(abs(cos(a))**.82, cos(a)), z if up else -z))


def nz(*p):
    return mn.noise(Vector((*p, .37, .71)[:3]))


def stripped(x):
    """How far the salvagers have got at x: 0 not at all, 1 to the bones."""
    return min(max((40-x)/36, 0), 1)


def lit(x, start):
    """Whether the lights still burn at x, this kind of them from `start` metres in from the break."""
    return x > start


def low_torn(x, a):
    """Whether the belly is gone here."""
    return x < 3.5+4*nz(a*2, 8.)


def torn(x, a):
    """Whether the skin is gone here: ragged at the break, and the hole the pines and the clock came through."""
    if x < 3.5+5*nz(a*1.7, 3.)+3*nz(a*6, 9.):
        return True
    return ((x-53)/17)**2+((a-1.25)/.44)**2+.55*nz(x*.13, a*3, 4.) < 1


# ------------------------------------------------------------------------------------------------ printed things
def shared_prints(p):
    """What the ship's desks show, in any part of her."""
    p.new('screen', 300, 190, 'black').rect(.05, .80, .5, .07, 'glow_ink').rows(.05, .66, .8, 6, .1, 'glow_dim', 3).rect(.70, .12, .22, .34, 'glow_dim')
    p.new('dead', 300, 190, 'black').line(.2, .1, .62, .9, .008, 'grey').line(.62, .9, .9, .35, .006, 'grey').line(.45, .58, .95, .75, .005, 'grey')
    p.new('paper', 150, 210, 'paper').rect(.1, .86, .5, .05, 'dark').rows(.1, .76, .8, 11, .06, 'iron', 5)


def prints():
    p = fk.Prints()
    def board(n, words, base, ink, w=640, h=112, sub=None):
        q = p.new(n, w, h, base).rect(0, 0, 1, .05, ink)
        high = min(.58 if not sub else .46, .90*w*7/(6*len(words)-1)/h)
        q.text(words, .05, .30 if not sub else .40, high, ink)
        if sub:
            q.text(sub, .05, .13, .16, ink, .9)
        return q
    for n, w, s, base, ink in [
            ('canteen', 'THE LONG TABLE', 'CANTEEN  OPEN EVERY WATCH', 'orange', 'white'), ('outfit', 'GROUND CLOTHES', 'BOOTS  COATS  HATS', 'teal', 'white'),
            ('clinic', 'WAKING WARD', 'SIT FIRST  THEN STAND', 'white', 'red'), ('school', 'SMALL HOURS', 'NURSERY AND SCHOOL', 'amber', 'dark'),
            ('office', 'LAND OFFICE', 'YOUR PLOT IS WAITING', 'deep', 'cream'), ('bar', 'LAST LIGHT', 'BAR AND LISTENING ROOM', 'navy', 'brass'),
            ('records', 'LETTERS KEPT', 'POST FOR THE FAR END', 'plum', 'cream'), ('works', 'MENDING', 'TOOLS  LAUNDRY  REPAIRS', 'olive', 'cream'),
            ('cabins', 'CABINS 401 TO 412', 'QUIET PLEASE', 'lilac', 'dark'), ('lounge', 'THE GREEN ROOM', 'PLANTS NEED YOU TOO', 'leaf', 'white')]:
        board('s_'+n, w, base, ink, sub=s)
    board('s_name', 'LONG PATIENCE', 'shell', 'deep', 900, 150)
    board('s_deck', 'CONCOURSE', 'deep', 'cream', 520, 100, 'CRYO HALL AFT   CREW FORWARD')
    board('s_purser', 'PURSER', 'orange', 'white', 420, 100)
    board('s_store', 'STORES BELOW', 'char', 'amber', 520, 100)
    q = p.new('arrive', 900, 420, 'char').text('ARRIVALS', .04, .84, .10, 'amber')
    for i, (a, b, c) in enumerate([('WATCH 1', 'AWAKE', 'YEAR 0'), ('WATCH 2', 'AWAKE', 'YEAR 0'), ('WATCH 3', 'AWAKE', 'YEAR 1'), ('WATCH 4', 'ASHORE', 'YEAR 1'), ('EMPTY', 'NO CREW', 'YEAR 138')]):
        for t, u in ((a, .04), (b, .40), (c, .70)):
            q.text(t, u, .68-.145*i, .075, 'amber' if i < 4 else 'coral')
    # the ship's mark: a small sun waited for behind a long line
    p.new('mark', 260, 260, 'teal').disc(.5, .56, .26, 'cream').rect(.08, .30, .84, .05, 'cream').rect(.22, .20, .56, .035, 'cream')
    p.new('banner', 300, 760, 'deep').rect(0, 0, 1, .015, 'brass').disc(.5, .74, .15, 'cream').rect(.12, .585, .76, .018, 'cream').rect(.25, .55, .5, .012, 'cream')
    q = p.box
    for i, t in enumerate(['TWO', 'HUNDRED', 'YEARS', 'IS ONE', 'NIGHT']):
        p.text(t, .5-(len(t)*6-1)*.046*q[3]/7/2/q[2], .43-.075*i, .046, 'cream')
    p.new('banner2', 300, 760, 'orange').disc(.5, .74, .15, 'cream').rect(.12, .585, .76, .018, 'cream')
    for i, t in enumerate(['WAKE', 'SLOWLY', 'LAND', 'GENTLY']):
        p.text(t, .5-(len(t)*6-1)*.05*q[3]/7/2/q[2], .42-.085*i, .05, 'cream')
    shared_prints(p)
    p.new('map', 420, 300, 'sky').disc(.36, .52, .36, 'olive').disc(.62, .44, .22, 'sand').line(.05, .3, .95, .62, .012, 'blue').rect(.05, .06, .4, .05, 'dark')
    q = p.new('floor_a', 256, 256, 'floor').rect(.08, .08, .84, .84, 'inlay').rect(.14, .14, .72, .72, 'floor').disc(.5, .5, .24, 'inlay').disc(.5, .5, .16, 'floor')
    for i, t in enumerate(['CUT HERE', 'MINE  K', 'DO NOT STAND', '7 T']):
        p.new(f'chalk{i}', 240, 60, 'kick').text(t, .04, .25, .55, 'white', .92)
    p.new('kids', 420, 220, 'cream').disc(.2, .5, .22, 'coral').disc(.2, .5, .12, 'cream').line(.42, .2, .55, .8, .04, 'blue').line(.55, .8, .68, .2, .04, 'blue').rect(.76, .2, .16, .5, 'green').disc(.84, .78, .10, 'yellow')
    return p


C['glow_ink'], C['glow_dim'] = (.45, 1., .9), (.14, .48, .46)


# ------------------------------------------------------------------------------------------------ walls and decks
def merged(ps):
    out = []
    for p in ps:
        if out and abs(out[-1][1]-p[0]) < 1e-4 and abs(out[-1][2]-p[2]) < 1e-4 and abs(out[-1][3]-p[3]) < 1e-4:
            out[-1] = (out[-1][0], p[1], p[2], p[3])
        else:
            out.append(p)
    return out


LINING = 'shell'                                   # what walls are lined with


def wall(m, axis, along, c, z, holes=(), accent='teal', sides='ab', upper='shell', bare=None, frame='bone', solid=True):
    """A wall of moulded panels on a dark core: c its two faces (low, high); `sides` which of them are lined."""
    P = (lambda s, q, h: (s, q, h)) if axis == 'x' else (lambda s, q, h: (q, s, h))
    for a, b, z0, z1 in merged(wall_pieces(along, z, holes)):
        if solid:
            m.solid('Bulkhead', P(a, c[0], z0), P(b, c[1], z1))
        m.box(P(a, c[0]+.03, z0), P(b, c[1]-.03, z1), 'char', 'paint', 0.)
    h = z[1]-z[0]
    bands = [(0, .24, 'kick', 'paint', .05, .02), (.26, 1.06, accent, LINING, .045, .035), (1.14, min(h-.02, 3.0), upper, LINING, .04, .05)]
    if h > 3.3:
        bands.append((3.04, h-.02, 'shellb', LINING, .035, .05))
    for side in sides:
        n = Vector(P(0, -1 if side == 'a' else 1, 0))
        q = c[0]+.03 if side == 'a' else c[1]-.03
        right = Z.cross(n)
        for bi, (z0, z1, tint, mat, deep, ch) in enumerate(bands):
            for a, b, g0, g1 in merged(wall_pieces(along, (z[0]+z0, z[0]+z1), holes)):
                if g1-g0 < .06 or b-a < .08:
                    continue
                k = max(1, round((b-a)/(1.9 if bi != 3 else 2.8)))
                w = (b-a)/k
                for i in range(k):
                    s = a+(i+.5)*w
                    wx = (m.T @ Vector(P(s, q, 0))).x
                    p = stripped(wx) if bare is None else bare
                    if bi and rnd.random() < p*.85+.03:
                        if g1-g0 > 1. and rnd.random() < .8:          # what was behind the panel: frames, a pipe, cut cable
                            for f in (-.32, .3):
                                m.bar(P(s+f*w, q, g0)+n*0 if False else Vector(P(s+f*w, q, g0))+n*.015, Vector(P(s+f*w, q, g1))+n*.015, .07, .03, 'plumb', 'metal', up=n, ends=False)
                            u = s+rnd.uniform(-.2, .2)*w
                            m.tube(Vector(P(u, q, g0))+n*.03, Vector(P(u, q, g1))+n*.03, .028, rnd.choice(['copper', 'steel', 'orange']), 'metal', 6, ends=False)
                            if rnd.random() < .35:
                                o = Vector(P(u+.12, q, g0+(g1-g0)*.7))+n*.03
                                m.pipe([o, o+n*.12-Z*.2, o+n*(.1+rnd.random()*.1)-Z*rnd.uniform(.5, .9)], .012, rnd.choice(['rubber', 'red', 'amber']), 'soft', 5)
                        continue
                    m.pan(Vector(P(s, q, (g0+g1)/2)), right, Z, w-.025, g1-g0-.02, tint, mat, deep, ch, k=rnd.uniform(.95, 1.03))
        if h > 2 and (bare or 0) < .5:                                          # the line of light over the rail
            for a, b, g0, g1 in merged(wall_pieces(along, (z[0]+1.075, z[0]+1.125), holes)):
                if b-a > .3:
                    wx = (m.T @ Vector(P((a+b)/2, q, 0))).x
                    live = lit(wx, 60) and rnd.random() < .7
                    m.strip(Vector(P(a+.03, q, (g0+g1)/2))+n*.02, Vector(P(b-.03, q, (g0+g1)/2))+n*.02, .035, n, 'glow' if live else 'paint', (1., 1., 1.) if live else 'plumb')
    for a, b, g0, g1 in holes:                                                 # the openings' frames
        g0c, g1c = max(g0, z[0]), min(g1, z[1])
        mid, th = (c[0]+c[1])/2, c[1]-c[0]+.11
        ax = Vector(P(0, 1, 0))
        for s, d in ((a, 1), (b, -1)):
            m.bar(P(s+d*.03, mid, g0c), P(s+d*.03, mid, g1c), .06, th, frame, 'shell', up=ax, r=.018)
        if g1 < z[1]:
            m.bar(P(a, mid, g1-.03), P(b, mid, g1-.03), th, .06, frame, 'shell', r=.018)
        if g0 > z[0]+.05:
            m.bar(P(a, mid, g0+.02), P(b, mid, g0+.02), th+.08, .06, frame, 'shell', r=.02)


def shards(m, axis, a, b, c, z0, z1):
    """What is left of a shop window: teeth of glass round the frame and crumbs under it. Nothing to bump into."""
    P = (lambda s, q, h: Vector((s, q, h))) if axis == 'x' else (lambda s, q, h: Vector((q, s, h)))
    n = P(0, 1, 0)
    def tooth(p, q, tip):
        for s in (1, -1):
            m.face([p, q, tip], n*s, 'glass', (1., 1., 1.))
    s = a
    while s < b-.2:
        w = rnd.uniform(.25, .7)
        e = min(s+w, b)
        if rnd.random() < .75:
            tooth(P(s, c, z0), P(e, c, z0), P(s+w*rnd.random(), c, z0+rnd.uniform(.08, .55)))
        if rnd.random() < .6:
            tooth(P(s, c, z1), P(e, c, z1), P(s+w*rnd.random(), c, z1-rnd.uniform(.08, .8)))
        s = e
    k = round((b-a)/1.9)
    for i in range(1, k):
        s = a+(b-a)*i/k
        m.bar(P(s, c, z0), P(s, c, z1), .06, .09, 'plumb', 'metal', up=n, r=.012)
        m.solid('Mullion', P(s-.03, c-.045, z0), P(s+.03, c+.045, z1))


def slab(m, x, y, z, holes=(), role='Deck', under='ceiling', tile=True):
    """A deck: cast tiles over beams, a moulded ceiling under it."""
    xs = sorted({x[0], x[1], *[v for h in holes for v in h[:2] if x[0] < v < x[1]]})
    for x0, x1 in zip(xs, xs[1:]):
        for a, b, _, _ in wall_pieces(y, (0, 1), [(h[2], h[3], -1, 2) for h in holes if h[0] < (x0+x1)/2 < h[1]]):
            m.solid(role, (x0, a, z-T), (x1, b, z))
            nx, ny = max(1, round((x1-x0)/4)), max(1, round((b-a)/4))
            for i in range(nx):
                for j in range(ny):
                    p, q = x0+(x1-x0)*i/nx, x0+(x1-x0)*(i+1)/nx
                    r, s = a+(b-a)*j/ny, a+(b-a)*(j+1)/ny
                    c = [(p, r), (q, r), (q, s), (p, s)]
                    w = [m.T @ Vector((u, v, z)) for u, v in c]
                    dirt = [min(1.04, 1.-.42*stripped(v.x)**1.5+.13*nz(v.x*.16, v.y*.16, z)-.10*max(0, 1-abs(abs(v.y)-SIDE)/2)) for v in w]
                    if tile:
                        m.face([(u, v, z) for u, v in c], Z, 'deck', 'floor', uv=[(v.x/2, v.y/2) for v in w], k=dirt)
                    if under == 'ceiling':
                        m.pan(((p+q)/2, (r+s)/2, z-T+.02), X, -Y, q-p-.05, s-r-.05, 'shell' if rnd.random() > stripped(w[0].x)*.8 else 'char', 'shell', .05, .16)
                        if (i+j) % 2 == 0:
                            live = lit(w[0].x, 34) and rnd.random() < .6
                            m.tube(((p+q)/2, (r+s)/2, z-T-.025), ((p+q)/2, (r+s)/2, z-T-.06), .30, 'bone', 'shell', 14, r1=.26)
                            m.tube(((p+q)/2, (r+s)/2, z-T-.058), ((p+q)/2, (r+s)/2, z-T-.066), .21, (1., 1., 1.) if live else 'plumb', 'lamp' if live else 'paint', 14)
                            if live and rnd.random() < .5:
                                m.light(((p+q)/2, (r+s)/2, z-T-.3))
            for p, q in (((x0, a), (x1, a)), ((x0, b), (x1, b)), ((x0, a), (x0, b)), ((x1, a), (x1, b))):       # its edge
                d = Vector((q[1]-p[1], p[0]-q[0], 0)).normalized()
                mid = Vector(((p[0]+q[0])/2, (p[1]+q[1])/2, 0))
                if (mid-Vector(((x0+x1)/2, (a+b)/2, 0))).dot(d) < 0:
                    d = -d
                m.face([(*p, z-T), (*q, z-T), (*q, z), (*p, z)], d, 'metal', 'kick', (q[0]-p[0], q[1]-p[1], 0))


def rail(m, a, b, z, gaps=(), broken=0., h=1.05):
    """A balustrade from a to b (points on the deck): a rolled hand rail over moulded slats."""
    a, b = Vector((*a, z)), Vector((*b, z))
    d = b-a
    n = max(1, round(d.length/1.75))
    s = d.normalized()
    side = Z.cross(s)
    yaw = degrees(atan2(s.y, s.x))
    for i in range(n):
        p, q = a+d*i/n, a+d*(i+1)/n
        u = (i+.5)/n*d.length
        if any(g0 < u < g1 for g0, g1 in gaps):
            continue
        wx = (m.T @ p).x
        if rnd.random() < broken+.25*stripped(wx):
            m.bar(p, p+Z*.35+side*.08, .05, .05, 'plumb', 'metal')         # a stump
            continue
        w = d.length/n
        with m.at(p, yaw):
            m.solid('Rail', (0, -.05, 0), (w, .05, h+.03))
            m.bar((0, 0, h), (w, 0, h), .13, .07, 'brass', 'metal', r=.025, ends=False)
            m.bar((0, 0, .12), (w, 0, .12), .06, .05, 'plumb', 'metal', ends=False)
            m.bar((.04, 0, 0), (.04, 0, h-.02), .07, .10, 'bone', 'shell', up=Y, r=.02)
            for k in range(1, 5):
                v = .04+(w-.04)*k/5
                m.bar((v, 0, .14), (v, 0, h-.03), .10, .025, 'shell', 'shell', up=Y, r=.008, ends=False)


def stair(m, x, y, z0, z1, rise='PosX', tint='shell'):
    """A flight up +x of its box (or -x), closed underneath, with a rail either side."""
    m.solid('Stair', (x[0], y[0], z0-.35), (x[1], y[1], z1), rise, .35)
    run, n = x[1]-x[0], max(3, round((z1-z0)/.173))
    at = (lambda t: x[0]+run*t) if rise == 'PosX' else (lambda t: x[1]-run*t)
    f = 1 if rise == 'PosX' else -1
    for i in range(n):                                     # the treads stay under the ramp players walk on
        a, b, h = at(i/n), at((i+1)/n), z0+(z1-z0)*(i+.5)/n
        lo, hi = min(a, b), max(a, b)
        m.box((lo, y[0]+.06, h-.05), (hi, y[1]-.06, h), 'floorb', 'deck', .008, 'b')
        m.box((a-.02 if f > 0 else a-.03, y[0]+.10, h-.012), (a+.03 if f > 0 else a+.02, y[1]-.10, h+.004), 'amber' if i in (0, n-1) else 'plumb', 'metal', .003)
        m.face([(a, y[0]+.06, h-(z1-z0)/n), (a, y[1]-.06, h-(z1-z0)/n), (a, y[1]-.06, h), (a, y[0]+.06, h)], (-f, 0, 0), 'shell', 'bone', Y, k=.8)
    for yy, o in ((y[0], -1), (y[1], 1)):
        a, b = Vector((at(0), yy, z0)), Vector((at(1), yy, z1))
        m.bar(a-Z*.10, b-Z*.10, .12, .42, tint, 'shell', r=.03)
        m.bar(a+Z*.98, b+Z*.98, .10, .07, 'brass', 'metal', r=.025)
        for i in range(7):
            p = a.lerp(b, (i+.1)/6.2)
            m.bar(p, p+Z*.95, .05, .05, 'plumb', 'metal', ends=False)
    m.face([(x[0], y[0], (z0 if f > 0 else z1)-.35), (x[1], y[0], (z1 if f > 0 else z0)-.35), (x[1], y[1], (z1 if f > 0 else z0)-.35), (x[0], y[1], (z0 if f > 0 else z1)-.35)], -Z, 'shell', 'shellb', X, k=.85)


def column(m, x, y, z0, z1, flare=1.25, tint='shell'):
    """The hall's column: a stem that opens like a flower under the deck it carries."""
    h = z1-z0
    m.solid('Rib', (x-.36, y-.36, z0), (x+.36, y+.36, z1))
    m.lathe((x, y, z0), [(0, .62, 'kick', 'metal'), (.10, .62, 'kick', 'metal'), (.16, .52, 'plumb', 'metal'), (.34, .44, tint), (h*.45, .33, tint), (h*.70, .36, tint),
                         (h*.84, .52, tint), (h*.94, .86, tint), (h-.06, flare, tint), (h, flare, 'bone')], tint, n=14)
    live = lit((m.T @ Vector((x, y, 0))).x, 45) and rnd.random() < .75
    m.lathe((x, y, z0), [(h*.45, .345), (h*.45+.09, .345)], (1., 1., 1.) if live else 'plumb', 'glow' if live else 'paint', n=14)


# ------------------------------------------------------------------------------------------------ furniture
# each stands on its frame's origin, its back at +y and its front toward -y
def chair(m, u, v, yaw, tint='seat', fallen=False):
    with m.at((u, v, .22 if fallen else 0), yaw, 0, 82 if fallen else 0):
        m.lathe((0, 0, 0), [(0, .23, 'plumb', 'metal'), (.03, .21, 'plumb', 'metal'), (.05, .04, 'plumb', 'metal'), (.40, .035, 'plumb', 'metal')], 'plumb', 'metal', 10)
        m.box((-.23, -.22, .40), (.23, .22, .47), tint, 'soft', .03)
        for i in range(5):
            a, b = [(j-2.5)*.34 for j in (i, i+1)]
            p, q = Vector((sin(a)*.27, cos(a)*.27-.03, 0)), Vector((sin(b)*.27, cos(b)*.27-.03, 0))
            m.bar(p+Z*.64, q+Z*.64, .05, .36, tint, 'shell', r=.015)


def table(m, u, v, r=.55, tint='shell', solid=True, z=.74):
    with m.at((u, v, 0)):
        if solid:
            m.solid('Machinery', (-r*.75, -r*.75, 0), (r*.75, r*.75, z))
        m.lathe((0, 0, 0), [(0, r*.55, 'plumb', 'metal'), (.04, r*.5, 'plumb', 'metal'), (.10, .07, 'plumb', 'metal'), (z-.12, .06, 'plumb', 'metal'), (z-.05, r*.5, 'plumb', 'metal'),
                            (z-.045, r-.02, tint), (z-.02, r, tint), (z, r-.015, tint), (z, 0, tint)], tint, 'shell', 18)


def dining(m, u, v, seats=4, tint='seat'):
    table(m, u, v, .62)
    t = rnd.random()*90
    for i in range(seats):
        a = t+i*360/seats+rnd.uniform(-12, 12)
        d = rnd.uniform(.85, 1.15)
        chair(m, u+cos(a*pi/180)*d, v+sin(a*pi/180)*d, a-90+rnd.uniform(-20, 20), tint, rnd.random() < .3)
    for _ in range(3):                                      # what was on it when she fell
        a, d = rnd.random()*6.3, rnd.uniform(.05, .4)
        m.lathe((u+cos(a)*d, v+sin(a)*d, .741), [(0, .04), (.085, .045), (.085, .037), (.02, .034)], rnd.choice(['cream', 'teal', 'orange']), 'shell', 9)
    if rnd.random() < .5:
        m.loose((u, v, .75))


def counter(m, u0, u1, v, deep=.75, tint='teal', top='wood', h=1.05):
    """A shop's counter: a leaning moulded front with a foot rail and a line of light under its top."""
    m.solid('Machinery', (u0, v, 0), (u1, v+deep, h))
    m.box((u0+.04, v+.10, .10), (u1-.04, v+deep-.02, h-.05), 'char', 'paint', .01, 'b')
    n = max(1, round((u1-u0)/1.1))
    w = (u1-u0)/n
    for i in range(n):
        m.pan((u0+(i+.5)*w, v+.10, .52), X, Z, w-.02, .80, tint, 'shell', .05, .06)
    for s, d in ((u0+.04, -1), (u1-.04, 1)):
        m.pan((s, v+deep/2+.04, .52), Y if d > 0 else -Y, Z, deep-.16, .80, tint, 'shell', .03, .05)
    m.box((u0+.06, v+.13, 0), (u1-.06, v+deep-.05, .10), 'kick', 'metal', .01, 'b')
    m.box((u0, v, h-.05), (u1, v+deep, h), 'pale' if top == 'wood' else 'shell', top, .018)
    m.bar((u0+.1, v+.05, .20), (u1-.1, v+.05, .20), .035, .035, 'brass', 'metal')
    m.strip((u0+.06, v+.06, h-.06), (u1-.06, v+.06, h-.06), .03, -Z, 'paint', 'amber')


class _Nothing:
    """A pen that draws nothing, so what is random stays as it was."""
    def __getattr__(self, _):
        return lambda *a, **k: None


def shelves(m, u, v, w=1.8, h=2.2, stock=.5, tint='shell', kind='shelf', deep=.45):
    """A shelf unit, its back to +y: rounded ends, four shelves, and what was not taken."""
    with m.at((u, v, 0)):
        m.solid('Machinery', (0, 0, 0), (w, deep, h))
        m.box((0, deep-.04, .04), (w, deep, h), 'plumb', 'paint', .006)
        for s in (0, w-.05):
            m.box((s, 0, 0), (s+.05, deep, h), tint, 'shell', .016)
        for i in range(5):
            z = .08+i*(h-.14)/4
            boxed = kind != 'shelf' and i == 2                                    # on this one, one box to look in
            m.box((.05, .02, z-.03), (w-.05, deep-.04, z), 'bone', 'shell', .008)
            m.bar((.05, .015, z-.01), (w-.05, .015, z-.01), .02, .05, 'plumb', 'metal')
            s = .10
            while i < 4 and s < w-.25:
                if rnd.random() < stock:
                    c, k = rnd.choice(['teal', 'orange', 'cream', 'card', 'amber', 'lilac', 'sky', 'coral']), rnd.random()
                    q = rnd.uniform(.10, .26)
                    pen, m = m, _Nothing() if boxed and w*.5-.28 < s+q and s < w*.5+.28 else m
                    if k < .5:
                        m.box((s, .08+rnd.random()*.06, z), (s+q, .32, z+rnd.uniform(.10, .32)), c, 'soft' if k < .25 else 'paint', .012, 'b')
                    elif k < .8:
                        m.lathe((s+.06, .18, z), [(0, .055), (.14, .055), (.17, .03), (.20, .03), (.20, 0)], c, 'shell', 9)
                    else:
                        for j in range(3):
                            m.box((s, .06, z+j*.05), (s+.26, .34, z+.045+j*.05), rnd.choice(['navy', 'olive', 'coral', 'cream']), 'soft', .015)
                    m = pen
                    s += q+.04
                else:
                    s += .22
        if kind == 'shelf':
            m.loose((w*.5, .15, .08+2*(h-.14)/4))
        else:
            z = .08+2*(h-.14)/4
            t = ('orange', 'teal', 'cream', 'olive')[int(abs(u*3.7+v*1.3)) % 4]     # its lid, its label, two clasps
            m.box((w*.5-.24, .05, z), (w*.5+.24, .37, z+.19), t, 'paint', .018), m.box((w*.5-.255, .035, z+.18), (w*.5+.255, .385, z+.235), t, 'paint', .018)
            m.box((w*.5-.09, .040, z+.05), (w*.5+.09, .052, z+.13), 'cream', 'paint', 0.)
            for s in (-.17, .17):
                m.box((w*.5+s-.022, .022, z+.13), (w*.5+s+.022, .05, z+.205), 'brass', 'metal', .004)
            m.holds('shelf_box_parts' if kind == 'toolbox' else 'shelf_box', (w/2, .03, z+.12)), m.loose((w*.5+.42, .15, z)) if w > 1.5 else None


def lockers(m, u, v, n=4, tint='teal', h=2.0):
    """A row of lockers with rounded doors; one or two stand open."""
    w = .52
    with m.at((u, v, 0)):
        m.solid('Machinery', (0, 0, 0), (n*w, .52, h))
        m.box((0, .06, .06), (n*w, .52, h), 'plumb', 'paint', .02)
        m.box((.02, .08, 0), (n*w-.02, .5, .06), 'kick', 'metal', .004)
        for i in range(n):
            c = (i+.5)*w
            if rnd.random() < .3:
                m.box((c-w/2+.04, .055, .12), (c+w/2-.04, .062, h-.06), 'black', 'paint', 0.)
                with m.at((c-w/2+.03, .04, 0), -rnd.uniform(60, 105)):
                    m.box((0, -.02, .10), (w-.05, .015, h-.05), tint, 'shell', .012)
                if rnd.random() < .6:
                    m.box((c-.14, .05, 1.0), (c+.12, .06, 1.6), rnd.choice(['coral', 'olive', 'navy']), 'soft', .004)
                m.holds('locker', (c, 0, 1.))
            else:
                m.pan((c, .06, (h+.06)/2), X, Z, w-.03, h-.12, tint, 'shell', .04, .035, k=rnd.uniform(.9, 1.05))
                for k in range(3):
                    m.bar((c-.12, .018, h-.30-k*.05), (c+.12, .018, h-.30-k*.05), .02, .01, 'plumb', 'paint', up=Y)
                m.bar((c+.17, .012, .95), (c+.17, .012, 1.12), .025, .03, 'brass', 'metal', up=Y)


def desk(m, u, v, yaw=0., on=False, w=1.7):
    """A desk with a swept leg, a screen, and a drawer block to search."""
    with m.at((u, v, 0), yaw):
        m.solid('Machinery', (-w/2, -.38, 0), (w/2, .38, .76))
        m.box((-w/2, -.38, .71), (w/2, .38, .76), 'pale', 'wood', .02)
        m.box((w/2-.50, -.33, .06), (w/2-.05, .32, .70), 'shell', 'shell', .025)
        for i in range(3):
            m.pan((w/2-.275, -.33, .18+i*.20), X, Z, .41, .185, 'bone', 'shell', .02, .02)
            m.bar((w/2-.35, -.37, .22+i*.20), (w/2-.20, -.37, .22+i*.20), .016, .02, 'brass', 'metal', up=Y)
        m.cut([(-w/2+.05, 0), (-w/2+.35, 0), (-w/2+.20, .71), (-w/2+.05, .71)], (0, .2, 0), X, Z, .06, 'plumb', 'metal')
        m.cut([(-w/2+.05, 0), (-w/2+.35, 0), (-w/2+.20, .71), (-w/2+.05, .71)], (0, -.2, 0), X, Z, .06, 'plumb', 'metal')
        with m.at((-.18, .12, .76), 0, 0, -12 if rnd.random() < .7 else 80):
            m.box((-.32, 0, .10), (.32, .03, .50), 'char', 'shell', .014)
            m.print('screen' if on else 'dead', (0, -.001, .30), X, Z, .59, .36, 'print')
            m.box((-.03, .01, 0), (.03, .03, .14), 'plumb', 'metal', .004)
        m.sheet('paper', (.2, -.12, .762), X, Y, .19, rnd.uniform(-1, 1))
        m.sheet('paper', (.05, -.2, .764), X, Y, .19, rnd.uniform(-1, 1))
        m.holds('drawers', (w/2-.27, -.38, .5))
        m.loose((.25, .1, .77))


def sofa(m, u, v, w=2.2, yaw=0., tint='seatb'):
    with m.at((u, v, 0), yaw):
        m.solid('Machinery', (-w/2, -.42, 0), (w/2, .42, .46))
        m.solid('Machinery', (-w/2, .20, .46), (w/2, .42, .88))
        m.box((-w/2+.06, -.34, .04), (w/2-.06, .36, .14), 'plumb', 'metal', .02)
        m.box((-w/2, -.42, .14), (w/2, .42, .30), 'shell', 'shell', .06)
        n = max(1, round(w/.75))
        for i in range(n):
            a, b = -w/2+.03+(w-.06)*i/n, -w/2+.03+(w-.06)*(i+1)/n
            m.box((a+.01, -.38, .29), (b-.01, .22, .46), tint, 'soft', .05)
            m.box((a+.01, .18, .44), (b-.01, .38, .88), tint, 'soft', .06)


def bed(m, u, v, yaw=0., sheet='cream', two=False):
    """A sleeper's bunk: a moulded shell with a mattress in it."""
    with m.at((u, v, 0), yaw):
        m.solid('Machinery', (0, 0, 0), (2.1, .95, .55))
        for i, z in enumerate((0, 1.30) if two else (0,)):
            if i:
                m.solid('Machinery', (0, 0, z+.12), (2.1, .95, z+.50))
            m.box((0, 0, z+.12), (2.1, .95, z+.42), 'shell', 'shell', .07)
            m.box((.07, .06, z+.38), (2.03, .89, z+.52), sheet, 'soft', .05)
            m.box((1.55, .14, z+.50), (1.98, .82, z+.62), 'white', 'soft', .05)
            m.box((.05, .04, z+.44), (1.0+rnd.random()*.3, .91, z+.56), rnd.choice(['coral', 'teal', 'lilac', 'amber']), 'soft', .04)
        m.box((.1, .08, 0), (2.0, .87, .12), 'kick', 'metal', .01)
        if two:
            for x in (.05, 2.05):
                m.bar((x, .92, 0), (x, .92, 2.3), .07, .07, 'plumb', 'metal')
                m.bar((x, .04, .4), (x, .04, 2.0), .05, .05, 'plumb', 'metal')
            for k in range(5):
                m.bar((.22, -.04, .3+k*.3), (.62, -.04, .3+k*.3), .03, .03, 'brass', 'metal')
            for x in (.22, .62):
                m.bar((x, -.04, 0), (x, -.04, 1.85), .035, .035, 'plumb', 'metal')
        m.loose((1.2, .5, .57))


def crate(m, u, v, yaw=0., w=1.1, d=.7, h=.62, tint='olive', z=0., open_=False):
    """What stands about in her that can be searched. No plain boxes: a rifle case (olive), a mechanic's tool chest
    (orange), or one of her stewards' service carts (any other tint). It takes the ground a case of w by d would."""
    with m.at((u, v, z), yaw):
        (guncase if tint == 'olive' else toolchest if tint == 'orange' else cart)(m, min(w, 1.2), min(d, .7), open_)


def guncase(m, w, d, open_):
    """A long ribbed case with four latches; open, the foam still holds the shape of what was in it."""
    d, k = min(d, .46), .30
    m.solid('Pod', (-w/2, -d/2, 0), (w/2, d/2, k if open_ else k+.06))
    m.box((-w/2, -d/2, .02), (w/2, d/2, .20), 'plumb', 'worn', .03), m.box((-w/2-.012, -d/2-.012, .185), (w/2+.012, d/2+.012, .215), 'steel', 'metal', .006)
    n = round(w/.16)
    for i in range(n):
        x = -w/2+(i+.5)*w/n
        m.box((x-.035, -d/2-.012, .04), (x+.035, d/2+.012, .17), 'kick', 'worn', .01)
    for x in (-w/2, w/2):
        for y in (-d/2, d/2):
            m.box((x-.05, y-.05, 0), (x+.05, y+.05, .10), 'olive', 'worn', .015)
    with m.at((0, d/2, .215), 0, 0, -106) if open_ else m.at((0, d/2, .215)):
        m.box((-w/2, -d, 0), (w/2, 0, .13), 'plumb', 'worn', .03)
        for i in range(n):
            x = -w/2+(i+.5)*w/n
            m.box((x-.035, -d+.03, .12), (x+.035, -.03, .145), 'kick', 'worn', .008)
        m.box((-w*.3, -d*.66, .13), (w*.3, -d*.36, .15), 'olive', 'worn', .006)
    if open_:
        m.box((-w/2+.04, -d/2+.04, .205), (w/2-.04, d/2-.04, .222), 'kick', 'soft', 0.)
        for lo, hi in (((-w*.40, .01), (w*.40, .06)), ((-w*.40, -.06), (-w*.22, .06)), ((-w*.10, -.14), (-w*.04, .02)), ((w*.04, .06), (w*.24, .11)), ((w*.10, -.16), (w*.30, -.08))):
            m.box((*lo, .222), (*hi, .225), 'black', 'paint', 0.)
    for x in (-w*.36, -w*.14, w*.14, w*.36):
        m.box((x-.03, -d/2-.03, .13), (x+.03, -d/2, .27 if not open_ else .20), 'steel', 'metal', .005)
    m.pipe([(-.11, -d/2-.02, .10), (-.11, -d/2-.07, .10), (.11, -d/2-.07, .10), (.11, -d/2-.02, .10)], .014, 'brown', 'soft')
    m.holds('case', (0, -d/2, .2))


def toolchest(m, w, d, open_):
    """A mechanic's chest on wheels: drawers under a lid, the tools of her last repair on top."""
    w, d, k = min(w, .86), min(d, .5), .92
    m.solid('Pod', (-w/2, -d/2, 0), (w/2, d/2, k))
    m.box((-w/2, -d/2, .13), (w/2, d/2, k-.04), 'orange', 'worn', .025), m.box((-w/2-.012, -d/2-.012, .11), (w/2+.012, d/2+.012, .15), 'plumb', 'metal', .01)
    for x in (-w*.38, w*.38):
        for y in (-d*.34, d*.34):
            m.tube((x-.02, y, .06), (x+.02, y, .06), .06, 'kick', 'soft', 12), m.box((x-.03, y-.03, .06), (x+.03, y+.03, .12), 'steel', 'metal', .004)
    q = .17
    for i, g in enumerate((.20, .15, .12, .10, .10)):
        out = .17 if open_ and i == 2 else 0
        m.box((-w/2+.04, -d/2-.018-out, q), (w/2-.04, -d/2+.01, q+g-.015), 'orange' if i % 2 else 'plumb', 'worn', .008), m.bar((-w/2+.10, -d/2-.034-out, q+g-.045), (w/2-.10, -d/2-.034-out, q+g-.045), .016, .022, 'steel', 'metal')
        q += g
    for lo, hi in (((-w/2, -d/2), (w/2, -d/2+.02)), ((-w/2, d/2-.02), (w/2, d/2)), ((-w/2, -d/2), (-w/2+.02, d/2)), ((w/2-.02, -d/2), (w/2, d/2))):
        m.box((*lo, k-.05), (*hi, k), 'steel', 'metal', .004)
    m.box((-w/2+.02, -d/2+.02, k-.045), (w/2-.02, d/2-.02, k-.035), 'kick', 'soft', 0.)
    for i in range(6):
        m.bar((-w*.36+i*.07, -.10, k-.028), (-w*.38+i*.075, .08+.02*(i % 3), k-.028), .02, .012, 'steel', 'metal')
    m.tube((w*.18, -.1, k-.0), (w*.18, .12, k-.0), .035, 'amber', 'worn', 10), m.tube((w*.18, .12, k), (w*.18, .20, k), .012, 'steel', 'metal', 8), m.box((w*.30, -.12, k-.035), (w*.42, .08, k+.03), 'cream2', 'soft', .015)
    m.pipe([(w/2, -d/2+.05, k-.10), (w/2+.07, -d/2+.05, k-.08), (w/2+.07, d/2-.05, k-.08), (w/2, d/2-.05, k-.10)], .014, 'steel', 'metal')
    m.holds('toolbox', (0, -d/2, .5))


def cart(m, w, d, open_):
    """A steward's cart: moulded, two doors with a stripe, a rail round the top and what was last served."""
    w, d, k = min(w, .92), min(d, .52), 1.02
    m.solid('Pod', (-w/2, -d/2, 0), (w/2, d/2, k))
    m.box((-w/2, -d/2, .12), (w/2, d/2, k-.05), 'cream2', 'worn', .05), m.box((-w/2-.015, -d/2-.015, .09), (w/2+.015, d/2+.015, .16), 'kick', 'soft', .02), m.box((-w/2-.01, -d/2-.01, k-.09), (w/2+.01, d/2+.01, k-.04), 'teal', 'worn', .015)
    for x in (-w*.38, w*.38):
        for y in (-d*.32, d*.32):
            m.tube((x-.022, y, .06), (x+.022, y, .06), .06, 'kick', 'soft', 12)
    for s in (-1, 1):
        lo, hi = (-w/2+.03, -.006) if s < 0 else (.006, w/2-.03)
        if open_ and s > 0:
            m.box((lo, -d/2-.004, .19), (hi, -d/2+.004, k-.12), 'black', 'paint', 0.)
            for i in range(4):
                m.box((lo+.02, -d/2-.03, .25+i*.17), (hi-.02, -d/2+.01, .27+i*.17), 'steel', 'metal', .004), m.box((lo+.05, -d/2-.02, .27+i*.17), (hi-.05, -d/2+.01, .33+i*.17), 'cloth1' if 'cloth1' in C else 'cream2', 'soft', .01) if i % 2 else None
            with m.at((hi, -d/2-.01, 0), 62):
                m.box((-(hi-lo), -.025, .19), (0, 0, k-.12), 'cream2', 'worn', .015), m.box((-(hi-lo), -.030, .60), (0, -.024, .68), 'orange', 'worn', 0.)
            continue
        m.box((lo, -d/2-.018, .19), (hi, -d/2, k-.12), 'cream2', 'worn', .015), m.box((lo, -d/2-.022, .60), (hi, -d/2-.016, .68), 'orange', 'worn', 0.), m.box((-.05 if s < 0 else .02, -d/2-.045, .46), (-.02 if s < 0 else .05, -d/2-.015, .56), 'steel', 'metal', .005)
    m.pipe([(-w/2+.02, -d/2+.02, k-.04), (-w/2+.02, -d/2+.02, k+.05), (w/2-.02, -d/2+.02, k+.05), (w/2-.02, d/2-.02, k+.05), (-w/2+.02, d/2-.02, k+.05), (-w/2+.02, -d/2+.02, k+.05)], .011, 'steel', 'metal')
    m.lathe((-w*.26, .04, k-.04), [(0, .05), (.15, .055), (.18, .035), (.20, .035), (.205, 0)], 'steel', 'metal', 14)
    for i in range(3):
        m.lathe((w*.02+i*.10, .08-.07*(i % 2), k-.04), [(0, .025), (.07, .036), (.07, .03), (.01, .02), (.01, 0)], 'cream2' if i else 'orange', 'worn', 12)
    m.box((w*.02, -d*.36, k-.04), (w*.36, -d*.12, k-.025), 'plumb', 'worn', .006)
    m.holds('cabinet', (0, -d/2, .55))


def luggage(m, u, v, n=5, spread=.9):
    """Bags somebody packed for a new world and nobody carried off."""
    for i in range(n):
        a = rnd.uniform(0, 360)
        w, d, h = rnd.uniform(.45, .75), rnd.uniform(.22, .32), rnd.uniform(.45, .85)
        p = (u+rnd.uniform(-spread, spread), v+rnd.uniform(-spread, spread)*.6)
        c = rnd.choice(['luggage', 'teal', 'coral', 'navy', 'amber', 'olive', 'lilac'])
        flat = rnd.random() < .5
        if i == 0:                                                          # the one to search is a bag that is there
            with m.at((p[0], p[1], 0), a):
                m.holds('luggage', (0, -h if flat else -d/2, d*.6 if flat else h*.6))
        with m.at((p[0], p[1], d/2 if flat else 0), a, 0, 90 if flat else 0):
            m.solid('Pod', (-w/2, -d/2, 0), (w/2, d/2, h)) if i < 2 else None
            m.box((-w/2, -d/2, .03), (w/2, d/2, h), c, 'soft' if i % 2 else 'shell', .05)
            for x in (-w*.3, w*.3):
                m.box((x-.03, -d/2-.008, .03), (x+.03, d/2+.008, h+.008), 'brown', 'soft', .006)
            m.bar((-.1, 0, h+.05), (.1, 0, h+.05), .03, .025, 'plumb', 'metal')
            for x in (-.1, .1):
                m.bar((x, 0, h-.01), (x, 0, h+.05), .02, .02, 'plumb', 'metal')


def plant(m, u, v, z, h=2.4, alive=True, r=1.):
    """A small tree: a bent stem, boughs, and leaves if anything still waters it."""
    s = rnd.random()*6
    pts = [Vector((u+sin(s+t*2)*.12*t*h*.5, v+cos(s+t*3)*.10*t*h*.5, z+h*.62*t)) for t in (0, .35, .7, 1)]
    for i, (p, q) in enumerate(zip(pts, pts[1:])):
        m.tube(p, q, .085-.018*i, 'dead' if not alive else 'brown', 'wood', 7, r1=.085-.018*(i+1), ends=False)
    for k in range(7 if alive else 9):
        a, e = s+k*2.4, rnd.uniform(.25, .9)
        o = pts[2].lerp(pts[3], rnd.random())
        tip = o+Vector((cos(a), sin(a), e))*rnd.uniform(.5, .95)*r
        m.tube(o, tip, .032, 'dead' if not alive else 'brown', 'wood', 5, r1=.010, ends=False)
        if alive:
            for j in range(9):                                  # leaves, folded along the middle
                b, w = rnd.random()*6.3, rnd.uniform(.16, .30)*r
                c = o.lerp(tip, rnd.uniform(.4, 1.1))
                d = Vector((cos(b), sin(b), rnd.uniform(-.5, .6))).normalized()
                n = d.cross(Z).normalized()
                t = rnd.choice(['leaf', 'leaflight', 'green'])
                for sgn in (1, -1):
                    pts4 = [c, c+d*w*.5+n*sgn*w*.35+Z*w*.12, c+d*w*1.25]
                    up = (pts4[1]-pts4[0]).cross(pts4[2]-pts4[0])
                    for g in (1, -1):
                        m.face(pts4, up*g, 'soft', t, k=1. if (up*g).z > 0 else .7)
        else:
            for j in range(2):
                q = o.lerp(tip, rnd.uniform(.5, .9))
                m.tube(q, q+Vector((cos(a+1+j), sin(a+1+j), .5))*.35*r, .014, 'dead', 'wood', 4, r1=.004, ends=False)


def planter(m, u, v, w, d, alive=.6, trees=3, seats=True):
    """An island of earth in a moulded tub with seats round it."""
    h = .62
    m.solid('Machinery', (u-w/2, v-d/2, 0), (u+w/2, v+d/2, h))
    m.box((u-w/2+.08, v-d/2+.08, 0), (u+w/2-.08, v+d/2-.08, .12), 'kick', 'metal', .02, 'b')
    for lo, hi in (((u-w/2, v-d/2, .10), (u+w/2, v-d/2+.30, h)), ((u-w/2, v+d/2-.30, .10), (u+w/2, v+d/2, h)),
                   ((u-w/2, v-d/2+.28, .10), (u-w/2+.30, v+d/2-.28, h)), ((u+w/2-.30, v-d/2+.28, .10), (u+w/2, v+d/2-.28, h))):
        m.box(lo, hi, 'shell', 'shell', .08)
    m.box((u-w/2+.28, v-d/2+.28, .3), (u+w/2-.28, v+d/2-.28, .50), 'brown', 'soft', .0)
    for _ in range(int(w*d*2.2)):                            # clods and dead leaves
        p = (u+rnd.uniform(-.5, .5)*(w-.8), v+rnd.uniform(-.5, .5)*(d-.8))
        s = rnd.uniform(.05, .16)
        m.ball((*p, .5), s, rnd.choice(['brown', 'soot', 'dead']), 'soft', 6, .5)
    for i in range(trees):
        p = (u+(i+.5-trees/2)*w/trees*.85, v+rnd.uniform(-.2, .2)*d)
        a = rnd.random() < alive
        plant(m, *p, .48, rnd.uniform(2.4, 3.8), a, 1.25)
    for _ in range(int(w*2)):
        p = Vector((u+rnd.uniform(-.45, .45)*(w-.7), v+rnd.uniform(-.45, .45)*(d-.7), .5))
        for j in range(7):                                    # tufts of long grass, green or gone to straw
            a, e = rnd.random()*6.3, rnd.uniform(.25, .6)
            d_ = Vector((cos(a), sin(a), 0))
            q = [p, p+d_*e*.35+Z*e*.8, p+d_*e*.8+Z*e*.9]
            n_ = d_.cross(Z)*.02
            t = rnd.choice(['leaf', 'olive', 'sand', 'dead'])
            for s in (1, -1):
                m.face([q[0]-n_, q[0]+n_, q[1]+n_, q[1]-n_], d_*-s+Z*.2*s, 'soft', t)
                m.face([q[1]-n_, q[1]+n_, q[2]], Z*s, 'soft', t)
    if seats:
        for s in (-1, 1):
            y = v+s*(d/2+.28)
            m.solid('Machinery', (u-w*.36, y-.25, 0), (u+w*.36, y+.25, .46))
            m.box((u-w*.36, y-.25, .34), (u+w*.36, y+.25, .46), 'pale', 'wood', .03)
            for x in (-.28, 0, .28):
                m.box((u+x*w-.05, y-.18, 0), (u+x*w+.05, y+.18, .35), 'plumb', 'metal', .015)


def kitchen(m, u, v, w):
    """The galley's back line: ovens, a hob, a hood, and steel to work on."""
    with m.at((u, v, 0)):
        m.solid('Machinery', (0, 0, 0), (w, .75, .92))
        m.solid('Machinery', (0, .1, 2.05), (w, .75, 2.75))
        m.box((0, .06, .08), (w, .75, .88), 'plumb', 'metal', .01)
        m.box((0, 0, .88), (w, .75, .92), 'chrome', 'metal', .012)
        n = int(w/.8)
        for i in range(n):
            c = (i+.5)*w/n
            m.pan((c, .06, .48), X, Z, w/n-.03, .72, 'chrome' if i % 3 else 'char', 'metal', .03, .02)
            m.bar((c-.24, .0, .76), (c+.24, .0, .76), .02, .03, 'steel', 'metal', up=Y)
            if i % 3 == 0:
                for q in (-.17, .17):
                    m.tube((c+q, .36, .92), (c+q, .36, .935), .13, 'char', 'metal', 14)
            elif rnd.random() < .7:
                m.lathe((c, .35, .92), [(0, .15), (.02, .17), (.22, .17), (.22, .155), (.05, .15)], rnd.choice(['steel', 'copper', 'orange']), 'metal', 14)
        m.cut([(.1, 2.75), (.1, 2.35), (.0, 2.05), (.75, 2.05), (.75, 2.75)], (w/2, 0, 0), Y, Z, w, 'steel', 'metal')
        m.bar((.1, .05, 1.75), (w-.1, .05, 1.75), .02, .02, 'steel', 'metal')
        for i in range(int(w/.28)):
            if rnd.random() < .55:
                m.bar((.2+i*.28, .05, 1.74), (.2+i*.28, .05, 1.42), .03, .008, 'steel', 'metal', up=Y)
                m.tube((.2+i*.28, .045, 1.38), (.2+i*.28, .055, 1.38), .06, 'steel', 'metal', 10)
        m.holds('cabinet', (w*.3, 0, .5))
        m.holds('cabinet', (w*.75, 0, .5))
        m.loose((w*.5, .3, .93))


def vending(m, u, v, tint='orange'):
    with m.at((u, v, 0)):
        m.solid('Machinery', (0, 0, 0), (1.0, .8, 2.05))
        m.box((0, .05, .05), (1.0, .8, 2.05), tint, 'shell', .06)
        m.box((.08, .02, .70), (.70, .07, 1.90), 'black', 'paint', .02)
        for i in range(5):
            m.bar((.10, .015, .80+i*.23), (.68, .015, .80+i*.23), .02, .02, 'steel', 'metal', up=Y)
            for j in range(5):
                if rnd.random() < .4:
                    m.tube((.16+j*.11, .012, .815+i*.23), (.16+j*.11, .012, .95+i*.23), .035, rnd.choice(['teal', 'amber', 'coral', 'white']), 'metal', 8)
        m.pan((.85, .05, 1.35), X, Z, .20, .55, 'bone', 'shell', .02, .02)
        m.box((.15, .02, .25), (.62, .06, .48), 'char', 'metal', .01)
        m.holds('cabinet', (.5, 0, 1.))


def scanner(m, u, v, yaw=0.):
    """The waking bed: a couch under a ring, with a stand of drip bottles."""
    with m.at((u, v, 0), yaw):
        bed(m, -1.05, -.47, 0., 'ice')
        for i in range(12):
            a, b = pi*i/12, pi*(i+1)/12
            p, q = Vector((.2, cos(a)*.95, .3+sin(a)*1.35)), Vector((.2, cos(b)*.95, .3+sin(b)*1.35))
            m.bar(p, q, .34, .13, 'shell', 'shell', up=(p+q)/2-Vector((.2, 0, .3)), r=.03)
            m.bar(p*.995, q*.995, .06, .15, 'plumb', 'paint', up=(p+q)/2-Vector((.2, 0, .3)))
        for s in (-1, 1):
            m.solid('Machinery', (.0, s*.95-.12, 0), (.4, s*.95+.12, 1.2))
            m.box((.0, s*.95-.12, 0), (.4, s*.95+.12, .34), 'plumb', 'metal', .02)
        m.tube((-1.3, .8, 0), (-1.3, .8, 1.9), .018, 'steel', 'metal', 7)
        m.bar((-1.5, .8, 1.88), (-1.1, .8, 1.88), .02, .02, 'steel', 'metal')
        for x in (-1.48, -1.14):
            m.lathe((x, .8, 1.55), [(0, .02), (.05, .05), (.22, .05), (.26, .02)], 'ice', 'glass', 8)


def drum(m, u, v, r=.7, w=.8, cable='orange', yaw=0.):
    """A cable drum the salvagers fill with what they pull out of the walls."""
    with m.at((u, v, r), yaw):
        m.solid('Machinery', (-r*.72, -w/2, -r), (r*.72, w/2, r*.72))
        for s in (-1, 1):
            m.tube((0, s*w/2, 0), (0, s*(w/2-.06), 0), r, 'pale', 'wood', 18, lip=.01)
            m.tube((0, s*(w/2+.02), 0), (0, s*(w/2-.02), 0), .13, 'steel', 'metal', 10)
        for i in range(7):
            y = -w/2+.12+i*(w-.24)/6
            m.lathe((0, y-.05, 0), [(0, r*.62), (.03, r*.70), (.07, r*.70), (.10, r*.62)], cable, 'soft', 16, Y)


def lamp(m, u, v, yaw=0., h=2.0):
    """A salvager's work lamp on three legs; it is on, and tells you somebody is coming back."""
    with m.at((u, v, 0), yaw):
        for a in (.5, 2.6, 4.7):
            m.bar((cos(a)*.45, sin(a)*.45, 0), (0, 0, .9), .035, .035, 'amber', 'paint')
        m.tube((0, 0, .7), (0, 0, h), .025, 'steel', 'metal', 8)
        m.solid('Machinery', (-.12, -.12, 0), (.12, .12, h))
        for s in (-.2, .2):
            m.box((s-.17, -.06, h-.12), (s+.17, .08, h+.14), 'char', 'paint', .02)
            m.box((s-.14, -.075, h-.09), (s+.14, -.058, h+.11), (1., 1., 1.), 'lamp', .004)
        m.light((0, -.6, h), 'work', 18.)


# ------------------------------------------------------------------------------------------------ the rooms
# rooms that are models of their own (galley.py and the others), by (side, room along the hub), all on the ground floor; the clinic came first
SUITES = {('port', 2): ('galley', galley_places), ('port', 3): ('land_office', land_office_places), ('starboard', 1): ('bar', bar_places), ('port', 5): ('records', records_places)}


def suite(m, q, accent):
    """What of such a room stops a player, holds something or gives light, and the outer side of its two walls. Drawn in its cell's frame."""
    s = m.solid
    with m.at((q.AT, .05, 0)):
        for role, a, b in q.SOLIDS:
            s(role, a, b)
        left, top = q.LEFT, L1-T
        s('Bulkhead', (0, q.D, 0), (q.W, q.D+.27, 4.8)), s('Deck', (0, 0, q.H), (q.W, q.D, q.H+.38))
        s('Bulkhead', (-.4 if left else q.W, 0, 0), (0 if left else q.W+.4, q.D+.55, 4.8))
        door = [(a, b, c, d) for a, b, c, d in q.HOLES['E' if left else 'W']]
        wall(m, 'y', (0, q.D+.55), (q.W+.02, q.W+.3) if left else (-.3, -.02), (0, top), door, accent, sides='b' if left else 'a', bare=0.)
        wall(m, 'x', (-.2, q.W+.3) if left else (-.3, q.W+.2), (q.D+.27, q.D+.55), (0, top), (), accent, sides='b', bare=0.)
        c = 62*pi/180                                                  # the ceiling panel that hangs by one edge
        a, b, _, y = q.OPEN
        m.solid_in('Rib', (0, -(y-q.OPEN[2])+.06, -.03), (b-a-.06, 0, .02), (a+.02, y-.02, q.H-.01), (1, 0, 0), (0, cos(c), sin(c)))
        for kind, at, yaw in q.HOLDS:
            m.holds(kind, at, yaw)
        for at in q.LOOSE:
            m.loose(at)
        for l in q.LAMPS:
            m.light(*l)


def papers(m, n, u, v, size):
    for _ in range(n):
        m.sheet('paper', (rnd.uniform(*u), rnd.uniform(*v), .012+rnd.random()*.006), X, Y, size, rnd.random()*6)


def room_canteen(m, z):
    suite(m, galley_places, 'orange')
    counter(m, 1.2, 9.0, 7.2, tint='orange')
    kitchen(m, 1.2, 10.6, 7.4)
    for u, v in ((10.1, 2.2), (8.9, 5.5), (11.7, 4.9), (11.4, 8.0)):
        dining(m, u, v)
    vending(m, 12.4, 10.7)
    shelves(m, 9.6, 11.0, 1.8, 2.2, .5)


def room_outfit(m, z):
    counter(m, 9.2, 12.6, 6.2, tint='teal')
    for i in range(3):
        shelves(m, .6+i*2.1, 11.1, 2.0, 2.3, .55, kind='shelf' if i else 'cabinet')
    for u, v in ((3.0, 3.0), (3.0, 6.6), (7.2, 8.4)):                    # rails of coats
        m.solid('Machinery', (u-1.1, v-.3, 0), (u+1.1, v+.3, 1.5))
        for s in (-1, 1):
            m.bar((u+s*1.05, v-.28, .03), (u+s*1.05, v+.28, .03), .06, .05, 'plumb', 'metal')
            m.bar((u+s*1.05, v, 0), (u+s*1.05, v, 1.62), .05, .05, 'brass', 'metal')
        m.bar((u-1.05, v, 1.6), (u+1.05, v, 1.6), .04, .04, 'brass', 'metal')
        for k in range(15):
            if rnd.random() < .62:
                x, c = u-.95+k*.135, rnd.choice(['coral', 'olive', 'navy', 'amber', 'teal', 'brown', 'cream'])
                m.cut([(-.24, .55), (.24, .55), (.27, 1.30), (.10, 1.50), (-.10, 1.50), (-.27, 1.30)], (x, v, 0), Y, Z, .055, c, 'soft')
        m.loose((u, v-.45, .02))
    for u in (10.0, 12.2):                                           # dressed figures in the window
        m.solid('Machinery', (u-.35, 1.6, 0), (u+.35, 2.3, 1.75))
        m.lathe((u, 1.95, 0), [(0, .38, 'bone'), (.10, .36, 'bone'), (.12, .04, 'plumb', 'metal'), (.75, .04, 'plumb', 'metal'), (.80, .17, 'olive', 'soft'), (1.05, .15, 'olive', 'soft'),
                               (1.40, .21, 'coral', 'soft'), (1.52, .12, 'coral', 'soft'), (1.56, .05), (1.62, .10), (1.74, .10), (1.80, .03)], 'shell', n=12)


def room_clinic(m, z):
    for u in (2.0, 5.4, 11.4):
        scanner(m, u, 9.6, 90)
        m.box((u-1.45, 6.9, 2.35), (u-1.41, 11.4, 2.39), 'steel', 'metal', 0.)
        for k in range(7):                                       # its curtain, half drawn
            if k < 4 or rnd.random() < .3:
                m.box((u-1.46+.05*(k % 2), 11.2-k*.32, .25), (u-1.42+.05*(k % 2), 11.5-k*.32, 2.35), 'ice', 'soft', .01)
    # the treatment room in its front corner is a model of its own (clinic.py); here is what of it is solid, and the ward's side of its walls
    if z == 0:
        with m.at((.2, .05, 0)):
            pl.in_the_hub(m)
            a, b = pl.W+.02, pl.D+.27                       # (the torn panel in its north wall is a quarter metre deep)
            wall(m, 'y', (0, pl.D+.55), (a, pl.W+.3), (0, L1-T), [pl.WARD_DOOR], 'teal', sides='b', bare=0.)
            wall(m, 'x', (-.2, pl.W+.3), (b, pl.D+.55), (0, L1-T), (), 'teal', sides='b', bare=0.)
    for i, k in enumerate(('medical', 'medical')):
        shelves(m, 7.3+i*1.4, 11.1, 1.3, 2.1, .6, 'white', k)
    for u in (9.4, 10.3, 11.2, 12.1):
        chair(m, u, 1.6, 180, 'seatb', u == 11.2)
    m.print('map', (13.62, 5.6, 1.9), -Y, Z, 1.5)


def room_school(m, z):
    m.print('kids', (6.8, 11.62, 2.0), X, Z, 3.2)
    for u, v, c in ((3.0, 3.4, 'coral'), (7.0, 6.4, 'teal'), (10.8, 3.2, 'amber')):
        m.tube((u, v, 0), (u, v, .02), 1.7, c, 'soft', 24)
        table(m, u, v, .7, 'bone', z=.5)
        for i in range(5):
            a = i*1.257+rnd.random()*.3
            m.lathe((u+cos(a)*1.15, v+sin(a)*1.15, 0), [(0, .17), (.30, .20), (.34, .17), (.34, 0)], rnd.choice(['orange', 'teal', 'amber', 'lilac']), 'shell', 12)
    for i in range(3):                                           # cots
        bed(m, .7+i*2.4, 10.4, 0., rnd.choice(['cream', 'ice']))
    lockers(m, 9.0, 11.1, 6, 'amber', 1.3)
    for i in range(22):                                          # blocks
        u, v, s = rnd.uniform(1, 12.5), rnd.uniform(1, 9), rnd.uniform(.07, .12)
        with m.at((u, v, 0), rnd.random()*90):
            m.box((-s, -s, 0), (s, s, 2*s), rnd.choice(['coral', 'teal', 'amber', 'sky']), 'paint', .012)
    m.loose((3, 3.4, .52))


def room_office(m, z):
    if z == 0:
        suite(m, land_office_places, 'deep')
    for u, v, y in ((2.4, 3.2, 180), (2.4, 6.9, 180), (6.8, 7.4, 0), (10.8, 8.2, 0)) if z == 0 else ((2.4, 3.2, 180), (2.4, 6.6, 180), (6.8, 6.6, 0), (11.2, 3.4, 90)):
        desk(m, u, v, y, rnd.random() < .3)
        chair(m, u+(.9 if y == 90 else 0), v+(.9 if y == 180 else -.9 if y == 0 else 0), y, 'seatb', rnd.random() < .3)
    for i in range(4):
        shelves(m, .7+i*1.9, 11.1, 1.8, 2.3, .75, kind='cabinet' if i % 2 else 'shelf')
    m.print('map', (13.62, 7.2, 2.0), -Y, Z, 2.6)
    lockers(m, 9.6, 11.1, 5, 'lilac')
    papers(m, 16, (1, 6.2) if z == 0 else (1, 12.5), (1, 10), .2)


def room_bar(m, z):
    suite(m, bar_places, 'navy')
    for i in range(4):
        shelves(m, 2.0+i*2.15, 11.15, 2.1, 2.5, .8, 'brown', 'cabinet' if i == 2 else 'shelf', deep=.38)
    for u, v in ((3.4, 2.4), (4.0, 7.6), (7.4, 8.4), (10.2, 8.2)):
        dining(m, u, v, 3, 'plum')
    sofa(m, 12.6, 8.4, 3.0, -90, 'coral')
    luggage(m, 12.4, 11.0, 4, .7)


def room_records(m, z):
    here = z == 0
    if here:
        suite(m, records_places, 'plum')
    for i in range(2 if here else 3):                              # walls of small numbered boxes
        for s in (0, 1):
            u, v = ((1.7, 5.0), (4.5, 5.0))[i] if here else (1.6+i*3.6, 5.0)
            with m.at((u+s*.62, v, 0), 90 if s else -90):
                m.box((-2.6 if s else -2.6, -.0, .1), (2.6, .30, 2.3), 'plum', 'paint', .02)
                for a in range(13):
                    for b in range(6):
                        if rnd.random() < .90:
                            m.pan((-2.4+a*.4, 0, .30+b*.34), X, Z, .37, .31, 'brass' if (a+b) % 5 == 0 else 'bone', 'metal', .015, .015, k=rnd.uniform(.85, 1.05))
                m.holds('drawers', (rnd.uniform(-2, 2), 0, 1.1))
        m.solid('Machinery', (u, v-2.6, 0), (u+.62, v+2.6, 2.3))
    counter(m, 1.0, 9.8, 9.4, tint='plum')
    desk(m, 12.0, 9.6, 90)
    papers(m, 30, (1, 6.2) if here else (1, 13), (1, 9), .16)
    luggage(m, 12.2, 7.2 if here else 3.4, 5)


def room_works(m, z):
    counter(m, 1.0, 6.0, 5.6, .9, 'olive')
    for i in range(5):                                             # washing drums along the back
        with m.at((.8+i*1.15, 10.7, 0)):
            m.box((0, .08, .05), (1.05, .95, 1.25), 'shell', 'shell', .05)
            m.lathe((.52, .08, .72), [(-.02, .38), (.05, .40), (.07, .33), (.05, .30)], 'chrome', 'metal', 18, -Y)
            m.tube((.52, .06, .72), (.52, .055, .72), .30, 'black', 'paint', 18)
            m.pan((.52, .08, 1.15), X, Z, .9, .12, 'plumb', 'paint', .02, .01)
    m.solid('Machinery', (.8, 10.7, 0), (6.6, 11.65, 1.25))
    m.solid('Machinery', (8.2, 5.2, 0), (12.6, 6.4, .92))          # the mending bench
    m.box((8.2, 5.2, .80), (12.6, 6.4, .92), 'wood', 'wood', .02)
    m.legs(.1, .1, .8, .08, 'plumb')
    for x in (8.35, 12.25):
        for y in (5.35, 6.05):
            m.box((x, y, 0), (x+.2, y+.2, .8), 'plumb', 'metal', .015)
    for u in (8.9, 10.4, 11.7):
        m.box((u, 5.6, .92), (u+rnd.uniform(.2, .5), 5.95, 1.0+rnd.random()*.2), rnd.choice(['orange', 'steel', 'teal']), 'metal', .02)
        m.loose((u+.6, 5.8, .93))
    lockers(m, 8.4, 11.1, 7, 'olive')
    crate(m, 11.6, 9.0, 12, tint='orange')
    drum(m, 3.0, 2.4, .55, .6, 'amber', 30)


def room_cabins(m, z):
    """Two family cabins off a small lobby, each with a wash room's worth of trouble in it."""
    wall(m, 'x', (.0, 13.7), (3.0, 3.2), (0, 2.9), [(3.0, 4.2, 0, 2.2), (9.5, 10.7, 0, 2.2)], 'lilac', bare=.05)
    wall(m, 'y', (3.2, 11.7), (6.75, 6.95), (0, 2.9), [], 'lilac', bare=.05)
    for o, s in ((0, 1), (6.95, 1)):
        bed(m, o+4.4, 10.6, 0., 'cream', True)
        bed(m, o+1.2, 6.6, 90., 'ice', rnd.random() < .5)
        desk(m, o+3.9, 7.6, 90)
        lockers(m, o+1.5, 11.1, 3, 'lilac')
        m.tube((o+3.2, 6.4, 0), (o+3.2, 6.4, .018), 1.2, rnd.choice(['coral', 'teal', 'amber']), 'soft', 24)
        luggage(m, o+5.6, 4.6, 3, .5)
    sofa(m, 6.7, 1.3, 2.4, 180, 'lilac')


def room_lounge(m, z):
    for u, v in ((3.2, 4.4), (10.0, 6.6)):
        planter(m, u, v, 3.6, 1.8, .8, 2, False)
    for u, v, y in ((3.2, 2.6, 180), (3.2, 6.4, 0), (10.0, 4.6, 180), (10.0, 8.8, 0), (6.6, 6.0, 90)):
        sofa(m, u, v, 2.4, y, rnd.choice(['seatb', 'seat']))
    for i in range(3):
        shelves(m, .8+i*2., 11.1, 1.9, 1.3, .7, 'brown')
    vending(m, 12.2, 10.7, 'teal')
    luggage(m, 12.4, 2.6, 4, .6)


def room_stair(m, z):
    lockers(m, .6, 11.1, 6, 'orange')
    planter(m, 11.2, 9.6, 2.2, 1.6, .5, 1, False)
    luggage(m, 4.4, 8.6, 5)


def room_landing(m, z):
    """Where the stair from the concourse comes up: seats and lockers behind its well."""
    lockers(m, .8, 11.1, 7, 'lilac')
    shelves(m, 5.2, 11.1, 1.8, 2.1, .4, 'shell', 'cabinet')
    vending(m, 12.3, 10.7, 'teal')
    planter(m, 9.6, 9.6, 2.6, 1.5, .6, 1, False)
    sofa(m, 2.6, 7.2, 2.6, 0, 'seatb')
    sofa(m, 6.0, 7.2, 2.6, 0, 'seatb')
    luggage(m, 11.6, 6.6, 5, .6)
    m.print('map', (13.52, 7.2, 2.0), -Y, Z, 2.2)


ROOMS = dict(landing=(room_landing, 'lilac'), canteen=(room_canteen, 'orange'), outfit=(room_outfit, 'teal'), clinic=(room_clinic, 'teal'), school=(room_school, 'amber'), office=(room_office, 'deep'), bar=(room_bar, 'navy'),
             records=(room_records, 'plum'), works=(room_works, 'olive'), cabins=(room_cabins, 'lilac'), lounge=(room_lounge, 'leaf'), stair=(room_stair, 'orange'))
# along each side in its own frame (starboard runs the other way, so the stairs lie across from each other)
GROUND = {'port': ['stair', 'works', 'canteen', 'office', 'clinic', 'records'], 'starboard': ['stair', 'bar', 'school', 'outfit', 'lounge', 'works']}
FIRSTS = {'port': ['landing', 'office', 'cabins', 'lounge', 'records', 'stair'], 'starboard': ['landing', 'cabins', 'records', 'cabins', 'office', 'stair']}


def rooms(sheet, side, level, pens):
    z = L1*level
    yaw = 0 if side == 'port' else 180
    o = (0, 0, z) if side == 'port' else (LEN, 0, z)
    front, rear = (SIDE, BACK) if level == 0 else (19., BACK+1)      # as deep upstairs, a metre further out
    kinds = (GROUND if level == 0 else FIRSTS)[side]
    top = L1-T
    for i, kind in enumerate(kinds):
        m = pens(f'{side}_{level}_{i}_{kind}')
        x0, x1 = FIRST+i*CELL, FIRST+(i+1)*CELL
        draw, accent = ROOMS[kind]
        with m.at(o, yaw):
            stairs = kind in ('stair', 'landing')                      # open to the gallery, no shop front
            opening = [(x0+2, x1-2, 0, 3.6)] if stairs else [(x0+.35+q[0], x0+.35+q[1], *q[2:]) for q in (pl.HUB_DOOR, pl.WINDOW)]+[(x0+9.4, x0+13.1, .9, 2.8)] if kind == 'clinic' and level == 0 else [(x0+5.4, x0+8.6, 0, 2.7), (x0+.9, x0+4.6, .9, 2.8), (x0+9.4, x0+13.1, .9, 2.8)]
            own = SUITES.get((side, i)) if level == 0 else None
            if own:                                                    # its door and window, and a wide door to what is left of the cell
                q = own[1]
                opening = [(x0+.15+q.AT+a, x0+.15+q.AT+b, c, d) for a, b, c, d in q.HOLES['S']]+[(x0+9.2, x0+12., 0, 2.7) if q.LEFT else (x0+1.6, x0+4.4, 0, 2.7)]
                assert abs(q.IN_HUB[0]-(x0+.15+q.AT if side == 'port' else LEN-(x0+.15+q.AT))) < .001
            wall(m, 'x', (x0, x1), (front, front+.3), (0, top), opening, accent)
            if not stairs:
                for h in () if own else opening[2 if kind == 'clinic' and level == 0 else 1:]:            # (the clinic's window has its own)
                    shards(m, 'x', h[0], h[1], front+.15, h[2], h[3])
                m.bar((x0+4.2, front-.06, 3.42), (x0+9.8, front-.06, 3.42), .90, .12, 'plumb', 'metal', up=Y, r=.03) if False else None
                m.box((x0+4.4, front-.16, 3.05), (x0+9.6, front+.02, 3.95), 'plumb', 'shell', .05)
                m.print('s_'+kind, (x0+7, front-.16, 3.5), X, Z, 5.0, .82)
            back = [(x0+2.0, x0+3.6, 0, 2.3)] if level == 0 else []
            wall(m, 'x', (x0, x1), (rear, rear+.3), (0, top), back, accent, bare=None)
            # the wall to the next room, with a way through between every other pair
            way = [(front+5.0, front+6.8, 0, 2.4)] if i % 2 == 0 and not stairs else []
            wall(m, 'y', (front+.3, rear), (x1-.15, x1+.15), (0, top), way, accent)
            if i == 0:
                wall(m, 'y', (front+.3, rear), (x0-.15, x0+.15), (0, top), [(front+2, front+4.5, 0, 2.6)], accent)
            with m.at((x0+.15, front+.3, 0)):
                draw(m, z)
                m.light((6.85, 5.5, top-.4), 'room', 13.)
            if kind == 'stair':
                stair(m, (x0+2, x0+12), (20, 23), 0, L1)


def decks(sheet, side, pens):
    yaw = 0 if side == 'port' else 180
    o = (0, 0, 0) if side == 'port' else (LEN, 0, 0)
    rag = lambda y, z: 9.+4*nz(y*.31, z*.4, 1.3 if side == 'port' else 7.1)
    for level, y0, front in ((1, 13., 19.), (2, 15., 0.)):
        m = pens(f'{side}_deck{level}')
        z = L1*level
        cell = 0 if level == 1 else 5
        hole = (FIRST+cell*CELL+2, FIRST+cell*CELL+12, 20., 23.)
        with m.at(o, yaw):
            ys = [y0, 19., 24.5, BACK+1.3]
            for a, b in zip(ys, ys[1:]):
                r = rag(a, z)
                x = (r, LEN) if side == 'port' else (0., LEN-r)
                slab(m, x, (a, b), z, [hole] if a < 21 < b or a < 22.9 < b else [])
                e = x[0] if side == 'port' else x[1]                        # the torn deck's bones
                for k in range(int((b-a)/.8)):
                    s = rnd.uniform(.3, 1.8)*(-1 if side == 'port' else 1)
                    y = a+.4+k*.8
                    m.bar((e, y, z-.2), (e+s, y+rnd.uniform(-.3, .3), z-.2-rnd.random()*.6), .10, .20, rnd.choice(['plumb', 'rust', 'kick']), 'metal')
            r = rag(y0, z)
            a, b = (r+.3, LEN) if side == 'port' else (0., LEN-r-.3)
            bridges = [(34., 38.), (76., 80.)] if level == 1 else [(44., 47.)]
            local = [((p, q) if side == 'port' else (LEN-q, LEN-p)) for p, q in bridges]
            fore = [(104., LEN)] if side == 'port' else [(0., 12.)]
            rail(m, (a, y0+.12), (b, y0+.12), z, [(p-a-.4, q-a+.4) for p, q in local+(fore if level == 1 else [])], .06)
            m.bar((a, y0-.05, z-.22), (b, y0-.05, z-.22), .16, .46, 'shell', 'shell', r=.06)      # the gallery's rolled edge
            m.strip((max(a, 0)+.2, y0-.135, z-.30), (b-.2, y0-.135, z-.30), .05, -Y, 'glow' if side == 'port' else 'paint', (1., 1., 1.) if side == 'port' else 'plumb')
            for p, q in (((hole[0], 20.), (hole[1], 20.)), ((hole[0], 23.), (hole[1], 23.)), ((hole[0], 20.), (hole[0], 23.))):
                rail(m, p, q, z)
            if level == 2:
                rail(m, (a, BACK+1.15), (b, BACK+1.15), z, (), .1)
        for i in range(8):                                                 # the arcade
            x = 13.+i*13.2
            with m.at(o, yaw):
                if level == 1:
                    column(m, x, 15.2, 0, L1-T)
                else:
                    column(m, x, 16.4, L1, L2-T, 1.0, 'shellb')
    m = pens(f'{side}_lounge')                                           # the open deck under the vault
    with m.at((*o[:2], L2), yaw):
        for i in range(5):
            x = 22+i*14.
            planter(m, x+2, 27.4, 5.0, 1.9, .55, 2, False)
            for u, v, y in ((x+.4, 24.6, 180), (x+3.8, 24.6, 180), (x-2.2, 21.2, 90)):
                if rnd.random() < .85:
                    sofa(m, u, v, 2.4, y+rnd.uniform(-6, 6), rnd.choice(['seat', 'seatb', 'lilac']))
            table(m, x+2, 22.6, .5)
            chair(m, x+3.2, 22.4, 100, 'seat', rnd.random() < .5)
            m.loose((x+2, 22.6, .75))
            if i % 2:
                crate(m, x+6.8, 26.2, rnd.uniform(-30, 30), tint='olive')
            else:
                luggage(m, x+6.6, 20., 4, .7)
        for x in (31., 59., 80.):                                          # the ship's telescopes, for people who missed windows
            m.lathe((x, 17.2, 0), [(0, .34, 'kick', 'metal'), (.08, .32, 'kick', 'metal'), (.12, .09), (1.05, .07), (1.15, .13), (1.2, .05)], 'shell', n=12)
            m.lathe((x-.1, 17.5, 1.05), [(-.45, .06), (-.42, .09), (.1, .09), (.12, .13), (.75, .15), (.78, .13)], 'brass', 'metal', 14, (-.1, -.8, .6))
            m.solid('Machinery', (x-.18, 17.0, 0), (x+.18, 17.4, 1.3))
        for x, n in ((26., 'banner'), (40., 'banner2'), (68., 'banner'), (90., 'banner2')):           # banners down the galleries' faces
            if side == 'port' or n == 'banner':
                drop = rnd.uniform(4.6, 5.0)
                m.bar((x-1.1, 14.78, -.45), (x+1.1, 14.78, -.45), .05, .05, 'brass', 'metal')
                m.print(n, (x, 14.76, -.45-drop/2), X, Z, 1.95, drop)
                m.print(n, (x, 14.80, -.45-drop/2), -X, Z, 1.95, drop)


def service(sheet, side, pens):
    """The way behind the shops: pipes, trunks and what the staff kept out of sight."""
    m = pens(f'{side}_service')
    yaw = 0 if side == 'port' else 180
    o = (0, 0, 0) if side == 'port' else (LEN, 0, 0)
    with m.at(o, yaw):
        for z, r, t in ((2.9, .16, 'steel'), (3.35, .11, 'copper'), (3.35, .11, 'orange'), (3.9, .24, 'shellb')):
            y = BACK+.62 + (.34 if t == 'orange' else 0)
            s = 14.
            while s < 102:
                if stripped((m.T @ Vector((s, 0, 0))).x) < rnd.uniform(.45, 1.1):
                    m.tube((s, y, z), (s+3.96, y, z), r, t, 'metal', 10, ends=False)
                    m.tube((s, y, z), (s+.10, y, z), r+.03, 'plumb', 'metal', 10)
                m.bar((s+2, BACK+.3, z+r+.04), (s+2, y+r+.05, z+r+.04), .06, .05, 'plumb', 'metal')
                s += 4
        for i in range(7):
            x = 20+i*12.+rnd.uniform(-1, 1)
            k = rnd.random()
            if k < .35:
                with m.at((x, 34.4, 0)):
                    lockers(m, 0, 0, 4, rnd.choice(['orange', 'olive']))
            elif k < .7:
                crate(m, x, 34.2, rnd.uniform(-12, 12), 1.3, .8, .75, rnd.choice(['olive', 'orange', 'steel']))
                rnd.uniform(-20, 20)                                            # (the numbers after it stay as they were)
            else:
                shelves(m, x, 34.3, 2.4, 2.1, .6, 'plumb', 'cabinet')
            m.light((x, 32.4, 3.), 'service', 9.)
            m.box((x-.5, BACK+.32, 2.42), (x+.5, BACK+.40, 2.54), (1., 1., 1.), 'alert', .01)


# ------------------------------------------------------------------------------------------------ the hall
HATCHES = [(87., 9.5), (87., -9.5)]              # down to the stores
WELLS = []                                       # and where one of them stands open: x0, x1, y0, y1


def deck(sheet, pens):
    """The concourse's own floor: ragged at the break, inlaid lanes, the store hatches."""
    m = pens('deck')
    y = -36.
    while y < 36:
        x0 = 4.5+4.5*nz(y*.21, 5.5)+1.5*nz(y, 1.)
        half = [48*key(KB, (262+x*.75)/480)-1.4 for x in (x0, LEN)]
        slab(m, (x0, LEN), (y, y+4), 0, [w for w in WELLS if w[2] < y+4 and w[3] > y], under=None)
        for a, b in [(x0+.3, LEN)] if not any(w[2] < y+.25 and w[3] > y for w in WELLS) else [(x0+.3, WELLS[0][0]), (WELLS[0][1], LEN)]:
            m.box((a, y, -1.1), (b, y+.25, -T), 'plumb', 'metal', 0., 'e')
        for k in range(5):
            s = rnd.uniform(.4, 2.4)
            yy = y+.4+k*.8
            m.bar((x0, yy, -.2), (x0-s, yy+rnd.uniform(-.4, .4), -.2-rnd.random()*1.1), .10, rnd.choice([.16, .22]), rnd.choice(['plumb', 'rust', 'kick']), 'metal')
        y += 4
    for s in (-1, 1):                                                       # strips along the hull where it is wider
        for i in range(8):
            a, b = 8+i*13.5, 8+(i+1)*13.5
            e = 48*key(KB, (262+a*.75)/480)-1.2
            if e > 36.2:
                m.solid('Deck', (a, s*36, -T), (b, s*e, 0))
                m.face([(a, s*36, 0), (b, s*36, 0), (b, s*e, 0), (a, s*e, 0)], Z, 'deck', 'floorb', uv=[(a/2, 18), (b/2, 18), (b/2, e/2), (a/2, e/2)], k=.8)
    for s in (-1, 1):                                                       # two long inlays that lead from the cryo hall to the crew
        for w, off, t in ((.55, 9.6, 'inlay'), (.10, 10.05, 'brass'), (.10, 9.15, 'brass')):
            for i in range(26):
                a = 10+i*4.
                if rnd.random() > stripped(a)*.7:
                    m.face([(a, s*off-w/2, .004), (min(a+4, 114), s*off-w/2, .004), (min(a+4, 114), s*off+w/2, .004), (a, s*off+w/2, .004)], Z, 'metal' if t == 'brass' else 'shell', t, X, k=.9)
    for x, yy in HATCHES:                                # the hatches to the stores: shut
        m.box((x-3, yy-2.2, -.02), (x+3, yy+2.2, .012), 'plumb', 'metal', .006, 'b')
        m.box((x-2.8, yy-2.0, .0), (x-.03, yy+2.0, .022), 'kick', 'metal', .01, 'b')
        m.box((x+.03, yy-2.0, .0), (x+2.8, yy+2.0, .022), 'kick', 'metal', .01, 'b')
        m.print('s_store', (x-1.4, yy, .022), X, Y, 2.2)
        for i in range(12):
            m.box((x-2.95+i*.5, yy-2.18, .012), (x-2.75+i*.5, yy-2.02, .024), 'amber', 'paint', 0.)


def vault(sheet, pens):
    """The hull itself: skin, ribs, lining, and the hole in it."""
    N, B = 18, 5.8
    for i in range(int(LEN/B)):
        x0, x1 = i*B, (i+1)*B
        xm = (x0+x1)/2
        m = pens(f'vault_{i:02d}')
        for up in (True, False):
            for j in range(N):
                a0, a1 = pi*j/N, pi*(j+1)/N
                am = (a0+a1)/2
                gone = torn(xm, am) if up else low_torn(xm, am)
                near_ = any(torn(xm+dx, am+da) for dx, da in ((B, 0), (-B, 0), (0, pi/N), (0, -pi/N))) if up else False
                q = [hull(x0, a0, up), hull(x1, a0, up), hull(x1, a1, up), hull(x0, a1, up)]
                n = (q[1]-q[0]).cross(q[3]-q[0])
                n = n if n.dot(q[0]-Vector((x0, 0, 0))) > 0 else -n
                n.normalize()
                if gone:
                    sides = [((0, 1), (0, -pi/N)), ((3, 2), (0, pi/N)), ((0, 3), (-B, 0)), ((1, 2), (B, 0))]
                    for (e, f), (dx, da) in sides if up else ():      # teeth of plate, bent in, along every edge that is left
                        if torn(xm+dx, am+da) or not 0 < am+da < pi or not 0 < xm+dx < LEN:
                            continue
                        c, d = q[e], q[f]
                        inward = (sum(q, Vector())/4-(c+d)/2).normalized()
                        k = max(3, round((d-c).length/1.1))
                        for g in range(k):
                            a_, b_ = c.lerp(d, g/k), c.lerp(d, (g+1)/k)
                            tip = c.lerp(d, (g+rnd.uniform(.1, .9))/k)+inward*rnd.uniform(.3, 2.6)-n*rnd.uniform(.1, 1.1)
                            m.face([a_, b_, tip], n, 'shell', 'shellb', k=.6)
                            m.face([p-n*.12 for p in (a_, b_, tip)], -n, 'metal', 'soot')
                        if rnd.random() < .6:                              # a stringer left sticking out
                            p = c.lerp(d, rnd.random())-n*.5
                            m.bar(p, p+inward*rnd.uniform(1.5, 4.)-n*rnd.uniform(.2, 1.5), .12, .24, 'plumb', 'metal', up=n)
                    continue
                m.n += 1
                tint = ('shell' if (i*7+j*3) % 11 else 'shellb') if up else 'lilac'
                m.face(q, n, 'shell', tint, X, k=.55 if near_ else rnd.uniform(.94, 1.03))
                m.face([p-n*.45 for p in q], -n, 'paint', 'plumb', X, k=.75)
                u = (q[1]-q[0]).normalized()
                v = n.cross(u).normalized()
                c = sum(q, Vector())/4
                lu, lv = max((q[1]-q[0]).length, (q[2]-q[3]).length)/2, max(abs((p-c).dot(v)) for p in q)
                m.solid_in('Hull', (-lu, -lv, -.8), (lu, lv, .1), c, u, v)
                if up and rnd.random() > stripped(xm)*.9+(.45 if near_ else .02) and .10 < am < pi-.10:       # its lining, in two moulded plates
                    for h in (0, 1):
                        a, b = a0+(a1-a0)*h/2, a0+(a1-a0)*(h+1)/2
                        r = [hull(x0+.55, a, True, .8), hull(x1-.55, a, True, .8), hull(x1-.55, b, True, .8), hull(x0+.55, b, True, .8)]
                        mid = sum(r, Vector())/4
                        m.n += 1
                        t = [mid+(p-mid)*.93-n*.12 for p in r]
                        m.face(t, -n, 'shell', 'shell' if h else 'bone', X)
                        for k in range(4):
                            m.face([r[k], r[(k+1) % 4], t[(k+1) % 4], t[k]], (r[k]+r[(k+1) % 4])/2-mid-n, 'shell', 'shellb', X, k=.8)
                elif up:
                    for y in (.3, .7):                                       # bare stringers
                        p, r = q[0].lerp(q[3], y)-n*.6, q[1].lerp(q[2], y)-n*.6
                        m.bar(p, r, .10, .22, 'plumb', 'metal', up=n, ends=False)
        for sd in (-1, 1):                                                  # the belt between the two shells: a row of low windows
            if low_torn(xm, 0. if sd > 0 else pi) or torn(xm, 0. if sd > 0 else pi):
                continue
            p, q = hull(x0, 0. if sd > 0 else pi), hull(x1, 0. if sd > 0 else pi)
            out = Vector((0, sd, 0))
            u = (q-p).normalized()
            c = (p+q)/2
            m.solid_in('Hull', (-(q-p).length/2, -.45, -1.2), ((q-p).length/2, .45, 1.2), (c.x, c.y-sd*.35, 0.), u, Z.cross(u))
            for a, b, t in ((-1.15, .28, 'lilac'), (.86, 1.15, 'shell')):
                for off, n in ((0, out), (-.7, -out)):
                    m.face([p+out*off+Z*(a-1.1), q+out*off+Z*(a-1.1), q+out*off+Z*(b-1.1), p+out*off+Z*(b-1.1)], n, 'shell', t if off == 0 else 'plumb', X)
            m.face([p+Z*(.28-1.1), q+Z*(.28-1.1), q-out*.7+Z*(.28-1.1), p-out*.7+Z*(.28-1.1)], Z, 'shell', 'bone', X)
            k = 4
            for i_ in range(k):
                r, t_ = p.lerp(q, (i_+.03)/k), p.lerp(q, (i_+.97)/k)
                w = [r+Z*(.30-1.1)-out*.3, t_+Z*(.30-1.1)-out*.3, t_+Z*(.86-1.1)-out*.3, r+Z*(.86-1.1)-out*.3]
                for g in (1, -1):
                    m.face(w, out*g, 'glass', (1., 1., 1.))
                m.bar(p.lerp(q, i_/k)-out*.35-Z*.85, p.lerp(q, i_/k)-out*.35-Z*.22, .16, .72, 'bone', 'shell', up=out, r=.02, ends=False)
        for j in range(N*2):                                                # the rib
            a0, a1 = pi*j/N/2, pi*(j+1)/N/2
            if torn(x0, (a0+a1)/2) and not any(not torn(x0, (a0+a1)/2+d*pi/N/2) for d in range(-3, 4) if 0 < j+d < N*2):
                continue                                                # a rib ends a little way past its last plate
            p, q = hull(x0, a0, True, .85), hull(x0, a1, True, .85)
            n = ((p+q)/2-Vector((x0, 0, 0))).normalized()
            m.bar(p, q, .42, .75, 'lilac', 'shell', up=n, r=.05, ends=False)
            m.bar(p-n*.40, q-n*.40, .62, .09, 'bone', 'shell', up=n, r=.03, ends=False)
            if j % 6 in (2, 3) and lit(x0, 44):
                m.strip(p-n*.46, q-n*.46, .10, n, 'lamp' if (i+j) % 3 else 'paint', (1., 1., 1.) if (i+j) % 3 else 'plumb')


def bulkhead(sheet, pens):
    """The fore end: the arrivals board, the grand stair and the doors to the crew decks."""
    m = pens('bulkhead')
    x = LEN
    top = [hull(x, pi*j/24, True, .9) for j in range(25)]
    step = 4.
    doors = [(-14., -10., 0, 3.2), (10., 14., 0, 3.2), (-2., 2., L1, L1+3.0)]
    y = -44.
    while y < 44:
        z1 = min(max((p.z for p in top if abs(p.y-(y+step/2)) < 4.), default=0), 41.)
        near_ = min(top, key=lambda p: abs(p.y-(y+step/2)))
        z1 = near_.z
        if z1 > 1.5:
            wall(m, 'y', (y, y+step), (x-.3, x), (0, L1), [d for d in doors if y < (d[0]+d[1])/2 < y+step or y < d[0]+.1 < y+step or y < d[1]-.1 < y+step], 'teal', 'a', bare=.03)
            if z1 > L1+1:
                wall(m, 'y', (y, y+step), (x-.3, x), (L1, min(z1, L2)), [d for d in doors if d[2] >= L1-.1 and d[1] > y and d[0] < y+step], 'deep', 'a', bare=.03)
            z = L2
            while z < z1-.5:
                h = min(z1-z, 5.)
                m.solid('Bulkhead', (x-.3, y, z), (x, y+step, z+h))
                m.box((x-.27, y, z), (x, y+step, z+h), 'char', 'paint', 0.)
                m.pan((x-.27, y+step/2, z+h/2), -Y, Z, step-.06, h-.06, 'shell' if (int(y/4)+int(z/5)) % 2 else 'shellb', 'shell', .07, .22)
                z += h
        y += step
    # the ship's name in letters a metre and a half high
    m.box((x-.55, -9.6, 13.4), (x-.28, 9.6, 17.0), 'deep', 'shell', .12)
    m.print('s_name', (x-.55, 0, 15.2), -Y, Z, 18.4, 3.07)
    for yy in (-12.8, 12.8):
        m.lathe((x-.3, yy, 15.2), [(0, 1.7, 'plumb', 'metal'), (.2, 1.6, 'plumb', 'metal'), (.22, 1.45)], 'teal', n=28, axis=-X)
        m.print('mark', (x-.53, yy, 15.2), -Y, Z, 2.0)
    slab(m, (104., LEN-.3), (-13., 13.), L1)
    rail(m, (104.1, -2.), (104.1, 2.), L1)
    for s in (-1, 1):
        stair(m, (93.6, 104.), (min(s*2.2, s*7.0), max(s*2.2, s*7.0)), 0, L1)
        rail(m, (104.1, s*7.1), (104.1, s*13.), L1)
        for yy in (4.6, 11.):
            column(m, 106.5, s*yy, 0, L1-T, .95)
    # the arrivals board, between the flights
    m.block('Machinery', (101.4, -2.05, 0), (102.0, 2.05, 4.3), 'char', 'shell', .08)
    m.print('arrive', (101.4, 0, 2.9), -Y, Z, 3.8, 1.77)
    m.box((101.2, -2.0, .9), (101.42, 2.0, 1.0), 'brass', 'metal', .02)
    m.print('s_deck', (101.4, 0, 1.45), -Y, Z, 3.0)
    for s in (-1, 1):                                                       # the luggage hall under the galleries
        for i in range(3):
            luggage(m, 106+i*3., s*(21+i*2.4), 6, 1.2)
        with m.at((110., s*28., 0), -90):
            lockers(m, -4.0, 4.6, 12, 'orange')
        sofa(m, 103., s*20.5, 3., -90)
        for i in range(2):                                                  # carts
            with m.at((103.+i*2.6, s*(26+i), 0), rnd.uniform(-30, 30)):
                m.solid('Machinery', (-.9, -.5, 0), (.9, .5, .35))
                m.box((-.9, -.5, .22), (.9, .5, .32), 'teal', 'metal', .03)
                for a in (-.7, .7):
                    for b in (-.4, .4):
                        m.tube((a, b-.04, .11), (a, b+.04, .11), .11, 'rubber', 'soft', 10)
                m.pipe([(-.88, -.42, .3), (-.98, -.42, 1.0), (-.98, .42, 1.0), (-.88, .42, .3)], .025, 'brass', 'metal')
                luggage(m, 0, 0, 0)
        crate(m, 112.6, s*8.4, 90, tint='steel')
    for s in (-1, 1):
        m.light((104, s*9, 3.6), 'warm', 14.)
        m.light((111, s*24, 3.6), 'room', 13.)


def bridges(sheet, pens):
    m = pens('bridges')
    def bridge(x0, x1, y0, y1, z):
        slab(m, (x0, x1), (y0, y1), z)
        for x, s in ((x0, -1), (x1, 1)):
            rail(m, (x-s*.12, y0), (x-s*.12, y1), z, (), .05)
            m.bar((x+s*.05, y0, z-.22), (x+s*.05, y1, z-.22), .16, .46, 'shell', 'shell', r=.06)
    bridge(34., 38., -13., 13., L1)
    bridge(44., 47., -15., 15., L2)
    # the fore bridge: half of it stands, the rest came down and makes a way up to the port gallery
    bridge(76., 80., -13., -5., L1)
    for k in range(9):
        m.bar((76.3+k*.42, -5., L1-.2), (76.3+k*.42+rnd.uniform(-.2, .2), -5+rnd.uniform(.4, 1.5), L1-.3-rnd.random()*.7), .09, .18, rnd.choice(['plumb', 'rust']), 'metal')
    m.solid('Stair', (76., -.4, -T), (80., 13.05, L1), 'PosY', T)
    pitch = atan2(L1, 13.45)*180/pi
    with m.at((76., -.4, 0), 0, 0, pitch):
        l = hypot(13.45, L1)
        for i in range(4):
            for j in range(2):
                a, b = l*i/4, l*(i+1)/4
                m.box((j*2.+.01, a+.01, -.36), (j*2+1.99, b-.01, -.004*(1+(i+j) % 3)), 'floor', 'deck', .01)
        for x in (.06, 3.94):
            m.bar((x, 0, -.22), (x, l, -.22), .16, .46, 'shell', 'shell', r=.06)
            for i in range(9):
                if rnd.random() < .55:
                    m.bar((x, .5+i*1.6, 0), (x+rnd.uniform(-.2, .2), .5+i*1.6, .9), .06, .06, 'bone', 'shell')
    for _ in range(26):                                                    # rubble at its foot
        s = rnd.uniform(.08, .35)
        with m.at((rnd.uniform(75, 81), rnd.uniform(-3.4, .4), s*.4), rnd.random()*360, rnd.uniform(-30, 30), rnd.uniform(-30, 30)):
            m.box((-s, -s*.7, -s*.3), (s, s*.7, s*.3), rnd.choice(['floor', 'shell', 'plumb', 'bone']), 'shell', .02)


def lifts(sheet, pens):
    """The two glass lifts in the middle of the hall: one cab stuck a storey up, one on the floor with its doors open."""
    m = pens('lifts')
    top = L2+3.6
    for s in (-1, 1):
        y = s*1.75
        for a in range(8):
            t = a*pi/4+pi/8
            c = Vector((53.+cos(t)*1.55, y+sin(t)*1.55, 0))
            m.bar(c, c+Z*top, .14, .14, 'bone', 'shell', up=(cos(t), sin(t), 0), r=.03, ends=False)
            d = Vector((53.+cos(t+pi/4)*1.55, y+sin(t+pi/4)*1.55, 0))
            for z in (0.06, 2.55, L1-.1, L1+2.55, L2-.1, L2+2.55, top):
                m.bar(c+Z*z, d+Z*z, .12, .16, 'plumb', 'metal', r=.03, ends=False)
            if a not in (3, 7):
                n = (c+d)/2-Vector((53, y, 0))
                for z0, z1 in ((.15, 2.5), (2.6, L1-.2), (L1, L1+2.5), (L1+2.6, L2-.2), (L2, L2+2.5)):
                    if rnd.random() < .45:
                        for g in (1, -1):
                            m.face([c+Z*z0, d+Z*z0, d+Z*z1, c+Z*z1], n*g, 'glass', (1., 1., 1.))
        cab = L1-.9 if s > 0 else .06
        m.lathe((53., y, cab), [(0, 1.2, 'kick', 'metal'), (.10, 1.3, 'kick', 'metal'), (.12, 1.28, 'floorb', 'deck'), (.12, 0, 'floorb', 'deck')], 'kick', 'metal', 8)
        m.lathe((53., y, cab+2.3), [(0, 1.28), (.14, 1.28), (.34, .8), (.36, 0)], 'shell', n=8)
        m.lathe((53., y, cab+2.29), [(0, 0, None, 'paint'), (0, .7, 'amber', 'paint')], 'amber', 'paint', 12)
        for a in (0, 2, 4, 6):
            t = a*pi/4+pi/8
            m.bar((53+cos(t)*1.18, y+sin(t)*1.18, cab), (53+cos(t)*1.18, y+sin(t)*1.18, cab+2.3), .07, .07, 'brass', 'metal')
        m.tube((53., y, cab+2.6), (53., y, top), .035, 'steel', 'metal', 6)
        m.solid('Machinery', (51.6, y-1.55, 0) if s > 0 else (51.6, y-1.55, 2.4), (54.4, y+1.55, top))
        if s < 0:
            for a, b in (((51.6, -3.3, 0), (54.4, -3.1, 2.4)), ((54.2, -3.3, 0), (54.4, -.2, 2.4))):
                m.solid('Mullion', a, b)
            m.loose((53., y, .2))
    m.lathe((53., 0, top), [(0, 3.6), (.3, 3.7), (.5, 3.4), (.7, 1.2), (1.6, .5), (3.4, .06)], 'shell', n=20)
    m.solid('Machinery', (50.6, -3.2, top), (55.4, 3.2, top+.6))


def clock(sheet, pens):
    """The voyage clock: three rings that turned once a year, once a century and once a voyage. It hung over the hall."""
    m = pens('clock')
    R = 8.4
    rise = L1+1.5
    tilt = degrees(atan2(rise, 2*R*.93))
    with m.at((66., 5.0, rise/2+.35), 8., 0, tilt):
        def ring(r, w, h, tint, ticks, gap=None, n=56, solid=True):
            for i in range(n):
                a, b = 2*pi*i/n, 2*pi*(i+1)/n
                if gap and gap[0] < a < gap[1]:
                    continue
                p, q = Vector((cos(a)*r, sin(a)*r, 0)), Vector((cos(b)*r, sin(b)*r, 0))
                o = (p+q).normalized()
                m.bar(p, q, w, h, tint, 'metal', r=.05, ends=bool(gap))
                m.bar(p+o*(w/2+.02), q+o*(w/2+.02), .04, h*.5, 'plumb', 'metal', ends=False)
                if solid and i % 4 == 0:
                    e = Vector((cos(a+2*pi*4/n)*r, sin(a+2*pi*4/n)*r, 0))
                    c, d = (p+e)/2, e-p
                    with m.at(c, degrees(atan2(d.y, d.x))):
                        m.solid('Machinery', (-d.length/2, -w/2, -h/2), (d.length/2, w/2, h/2))
            for i in range(ticks):
                a = 2*pi*i/ticks
                if gap and gap[0] < a < gap[1]:
                    continue
                o = Vector((cos(a), sin(a), 0))
                big = i % 10 == 0
                m.bar(o*(r-w*.38)+Z*(h/2+.012), o*(r+w*(.40 if big else .1))+Z*(h/2+.012), .09 if big else .04, .025, 'cream' if big else 'plumb', 'paint')
                if big:
                    m.ball(o*(r+w*.1)+Z*(h/2+.10), .10, (1., 1., 1.) if i < 60 else 'plumb', 'lamp' if i < 60 else 'paint', 8)
        ring(R, .95, .42, 'brass', 128)
        with m.at((.8, -.6, -.5), 0, 6., -9.):
            ring(5.6, .55, .30, 'copper', 100, (1.1, 1.9), 44)
        with m.at((-.6, .4, -.9), 0, -14., 8.):
            ring(3.1, .38, .24, 'chrome', 52, None, 32)
        for k in range(5):                                                   # spokes, most of them snapped
            a = k*1.2566+.3
            e = rnd.uniform(.35, 1.)
            m.bar((cos(a)*R, sin(a)*R, 0), (cos(a)*R*(1-e*.55), sin(a)*R*(1-e*.55), -rnd.random()*1.2), .16, .12, 'brass', 'metal')
    m.ball((59.4, -7.2, 1.42), 1.45, 'brass', 'metal', 24)                    # the sun out of its middle, rolled away
    m.ball((59.4, -7.2, 1.42), 1.47, 'copper', 'metal', 6, .12)
    m.solid('Machinery', (58.3, -8.3, 0), (60.5, -6.1, 2.5))
    for x, y, r, t in ((71.6, -6.6, .5, 'teal'), (63.6, -10.8, .34, 'coral'), (74.8, 1.2, .26, 'lilac')):
        m.ball((x, y, r*.96), r, t, 'shell', 16)
        m.solid('Machinery', (x-r*.75, y-r*.75, 0), (x+r*.75, y+r*.75, r*1.8))
    for k, (x, y) in enumerate(((60.5, 2.), (70., 11.), (72., 2.))):              # its hangers, still tied to the roof or trailing on the floor
        h = hull(x, pi/2 if k else 1.9, True, 2.)
        if k == 2:
            m.pipe([h, h-Z*8+X*.5, h-Z*14.], .05, 'steel', 'metal', 6)
        else:
            m.pipe([(x, y, 3.), (x+1.2, y-1.4, .6), (x+2.8, y-2., .06), (x+4.6, y-1.2, .05)], .05, 'steel', 'metal', 6)


def purser(sheet, pens):
    """The desk everybody came to first: a ring of counter under a halo of light."""
    m = pens('purser')
    with m.at((25., 0, 0)):
        for i in range(12):
            if i in (5, 6):                                              # the way in, from the break
                continue
            a = i*30.
            with m.at((cos(a*pi/180)*3.6, sin(a*pi/180)*3.6, 0), a+90):
                counter(m, -.98, .98, -.05, .72, 'orange' if i % 2 else 'teal')
        m.tube((0, 0, 0), (0, 0, .015), 2.7, 'teal', 'soft', 32)
        m.lathe((0, 0, 0), [(0, .55, 'kick', 'metal'), (.1, .5, 'kick', 'metal'), (.2, .32), (2.4, .26), (3.4, .42), (3.9, 1.1), (4.0, 2.4), (4.16, 2.5), (4.3, 2.35), (4.34, 0)], 'shell', n=24)
        m.solid('Rib', (-.35, -.35, 0), (.35, .35, 4.))
        m.lathe((0, 0, 3.98), [(0, 1.3), (-.02, 1.9)], 'plumb', 'paint', 24)
        for s in (0, 90, 180, 270):
            with m.at((0, 0, 3.6), s):
                m.box((1.3, -.05, -.42), (1.34, .05, .3), 'brass', 'metal', .01)
        m.print('s_purser', (-2.52, 0, 4.16), -Y, Z, 2.0)
        chair(m, 1.6, .6, 70, 'seat')
        chair(m, -.6, 1.7, 200, 'seat', True)
        m.holds('cabinet', (2.86, 0, .5), -90)          # under the counter, from inside the ring
        m.loose((0, 3.3, 1.07))
        m.loose((1.65, -2.86, 1.07))
        for _ in range(12):
            m.sheet('paper', (rnd.uniform(-2.4, 2.4), rnd.uniform(-2.4, 2.4), .02+rnd.random()*.006), X, Y, .2, rnd.random()*6)


def garden(sheet, pens):
    m = pens('garden')
    planter(m, 43.5, 6.2, 7.4, 3.2, .75, 3)
    planter(m, 43.5, -6.2, 7.4, 3.2, .35, 3)
    planter(m, 88.5, 0., 5.0, 2.8, .7, 2)
    for x, y, a in ((30.5, 10.8, 10), (39., -11.2, 180), (64., -13.2, 180), (83.5, 11.6, 0), (96., -11., 185)):
        sofa(m, x, y, 3.0, a, 'seat')
    luggage(m, 31.5, -9.6, 7, 1.3)
    luggage(m, 69.5, -11.6, 8, 1.5)
    luggage(m, 84., -6., 6, 1.2)
    # what came through the roof: a pine's top, and plates of the lining
    m.tube((46., -9.5, .35), (58.5, -11.6, 1.5), .30, 'brown', 'wood', 9, r1=.10)
    with m.at((46., -9.5, .35), degrees(atan2(-2.1, 12.5))):
        m.solid('Machinery', (0, -.3, -.4), (9., .3, .85))
    for i in range(46):
        t = rnd.random()
        o = Vector((46., -9.5, .35)).lerp(Vector((58.5, -11.6, 1.5)), .25+.75*t)
        a = rnd.random()*6.3
        d = Vector((.45, cos(a), max(sin(a), -.15))).normalized()*(1.9*(1.1-t)+.3)
        m.tube(o, o+d, .03, 'brown', 'wood', 4, r1=.01, ends=False)
        for j in range(7):
            p = o+d*(j+2)/8.5
            s = d.cross(Z).normalized()*rnd.choice([-1, 1])*.32+Vector((.10, 0, -.10))
            w = d.normalized()*.07
            for g in (1, -1):
                m.face([p-w, p+w, p+s], Z*g+d*.01, 'soft', rnd.choice(['leaf', 'green', 'olive']), k=.9 if g > 0 else .6)
    for _ in range(16):
        x, y, s = rnd.uniform(38, 70), rnd.uniform(-12, 12), rnd.uniform(.5, 1.3)
        if hypot(x-53, y) < 5 or hypot(x-66, y-5) < 9 or abs(x-43.5) < 5:
            continue
        with m.at((x, y, .12), rnd.random()*360, rnd.uniform(-7, 7), rnd.uniform(-7, 7)):
            m.box((-s, -s*.6, -.05), (s, s*.6, .05), rnd.choice(['shell', 'shellb', 'lilac']), 'shell', .03)


def camp(sheet, pens):
    """The salvagers at the break: scaffold, drums of cable, stacks of cut lining, a tarp to sleep under."""
    m = pens('camp')
    # a scaffold tower up to the gallery's torn end
    with m.at((12.5, -10.6, 0)):
        for x in (0, 2.4, 4.8):
            for y in (0, 2.0):
                m.tube((x, y, 0), (x, y, 7.4), .035, 'amber', 'metal', 7)
                m.tube((x, y, 0), (x, y, .03), .10, 'steel', 'metal', 8)
        for z in (2.6, 5.2):
            for y in (0, 2.):
                m.tube((-.2, y, z-.08), (5., y, z-.08), .03, 'steel', 'metal', 7)
            if z > 3:
                m.solid('Scaffold', (-.1, -.1, z-.12), (4.9, 2.1, z))
                for j in range(5):
                    m.box((-.1, -.08+j*.43, z-.05), (4.9, .33+j*.43, z-.002*j), 'pale', 'wood', .008)
        for a, b in (((0, 0, .2), (2.4, 0, 2.5)), ((2.4, 0, 2.7), (4.8, 0, 5.)), ((0, 0, 5.3), (4.8, 0, 6.6)), ((0, 2, .2), (2.4, 2, 2.5))):
            m.tube(a, b, .025, 'steel', 'metal', 6)
    stair(m, (17.4, 27.), (-10.5, -9.0), 0, L1, 'NegX', 'amber')
    for x, y, r, w, c, a in ((9.5, 4.2, .85, .9, 'orange', 20), (11.2, 7.0, .7, .7, 'copper', 80), (15.8, -4.8, .75, .8, 'rubber', -30)):
        drum(m, x, y, r, w, c, a)
    for x, y, n, a in ((13.6, 1.2, 9, 8), (18.4, 9.6, 12, 80), (9.8, -4.6, 7, -20)):          # cut lining, stacked with battens
        with m.at((x, y, 0), a):
            m.solid('Pod', (-1.1, -.75, 0), (1.1, .75, .12+n*.075))
            for s in (-.7, .7):
                m.box((s-.05, -.75, 0), (s+.05, .75, .10), 'pale', 'wood', .008)
            for i in range(n):
                with m.at((rnd.uniform(-.05, .05), rnd.uniform(-.05, .05), .10+i*.075), rnd.uniform(-3, 3)):
                    m.box((-1.05, -.7, 0), (1.05, .7, .06), rnd.choice(['shell', 'shellb', 'teal', 'bone', 'lilac']), 'shell', .02)
            m.print(f'chalk{n % 4}', (0, 0, .101+n*.075+.002), X, Y, 1.0)
    for x, y, a in ((12., 11., 200), (16.8, 3.4, 100), (20.4, -7.6, 60)):
        lamp(m, x, y, a)
    with m.at((9.6, 11.4, 0), 12):                                          # the tarp
        n = 8
        f = lambda i, j: Vector((-2.4+4.8*i/n, -1.7+3.4*j/n, 2.1-.9*(j/n)-.35*sin(pi*i/n)*sin(pi*j/n)+.05*sin(i*2.1+j)))
        for i in range(n):
            for j in range(n):
                q = [f(i, j), f(i+1, j), f(i+1, j+1), f(i, j+1)]
                for g in (1, -1):
                    m.face(q, Z*g, 'soft', 'tarp', X, k=1. if g > 0 else .6)
        for x, y, z in ((-2.4, -1.7, 2.1), (2.4, -1.7, 2.1), (-2.4, 1.7, 1.2), (2.4, 1.7, 1.2)):
            m.tube((x, y, 0), (x, y, z+.1), .03, 'pale', 'wood', 6)
        bed(m, -1.9, .2, 0, 'olive')
        m.lathe((1.3, -.6, 0), [(0, .30), (.35, .32), (.36, .27), (.05, .25)], 'rust', 'metal', 12)
        for k in range(5):
            with m.at((1.3, -.6, .12), k*72):
                m.tube((-.2, 0, 0), (.22, 0, .18), .035, 'soot', 'wood', 5)
        m.light((1.3, -.6, .7), 'fire', 7.)
    for x, y, a, t, o in ((13.8, 9.3, 15, 'olive', True), (15.4, 9.9, -10, 'orange', False), (8.4, 1.0, 70, 'olive', False), (22.0, -11.2, 0, 'steel', True), (17.2, -1.2, 40, 'orange', False)):
        crate(m, x, y, a, tint=t, open_=o)
    # cable pulled out of the walls, over the floor to the drums
    for y0, x1, c in ((16.6, 9.8, 'orange'), (15.8, 11.4, 'copper'), (-16.4, 15.6, 'rubber'), (16.2, 13.4, 'red')):
        p = Vector((rnd.uniform(20, 29), y0, 1.4))
        q = Vector((x1, y0*.35, .05))
        pts = [p, p+Vector((0, -copysign(.5, y0), -1.30))]+[pts_ for pts_ in (p.lerp(q, t)*1.+Vector((sin(t*9)*.8, cos(t*7)*.7, 0)) for t in (.3, .5, .7, .9))]
        m.pipe([Vector((v.x, v.y, v.z if i == 0 else .035)) for i, v in enumerate(pts)], .03, c, 'soft', 6)
    for _ in range(60):                                                     # offcuts and swarf
        x, y, s = rnd.uniform(9, 34), rnd.uniform(-12, 12), rnd.uniform(.05, .22)
        with m.at((x, y, .03), rnd.random()*360, rnd.uniform(-12, 12)):
            m.box((-s, -s*.5, -.02), (s, s*.5, .02), rnd.choice(['shell', 'steel', 'copper', 'rust', 'plumb']), 'metal', .004)


def hangings(sheet, pens):
    """What still hangs from the vault: ring lamps forward, cable and roots of wire where the roof went."""
    m = pens('hangings')
    for x, r, on in ((34., 3.2, False), (76., 4.0, True), (92., 4.4, True)):
        z = hull(x, pi/2).z-9.5
        with m.at((x, 0, z), 0, 0 if on else 14, 0 if on else -9):
            n = 40
            for i in range(n):
                a, b = 2*pi*i/n, 2*pi*(i+1)/n
                p, q = Vector((cos(a)*r, sin(a)*r, 0)), Vector((cos(b)*r, sin(b)*r, 0))
                m.bar(p, q, .34, .22, 'brass', 'metal', r=.05, ends=False)
                m.bar(p-Z*.13, q-Z*.13, .20, .05, (1., 1., 1.) if on else 'plumb', 'lamp' if on else 'paint', ends=False)
            for i in range(4):
                a = i*pi/2+.4
                m.tube((cos(a)*r, sin(a)*r, .1), (0, 0, 6.), .025, 'steel', 'metal', 5)
            m.tube((0, 0, 6.), (0, 0, 8.6), .05, 'steel', 'metal', 6)
        if on:
            m.light((x, 0, z-1.), 'warm', 30.)
    for _ in range(34):
        x, a = rnd.uniform(36, 70), 1.25+rnd.choice([-1, 1])*rnd.uniform(.36, .56)
        if torn(x, a):
            continue
        p = hull(x, a, True, 1.2)
        l = rnd.uniform(1.5, 8)
        s = rnd.uniform(-.8, .8)
        m.pipe([p, p-Z*l*.5+X*s*.3, p-Z*l+X*s], .025, rnd.choice(['rubber', 'orange', 'steel', 'copper']), 'soft', 5)


# ------------------------------------------------------------------------------------------------ all together
SHOTS = {
    'hall': ((14, -3.5, 2.6), (70, 2, 6.5), 20), 'from_stair': ((103, 1.0, 7.1), (48, 0, 5.5), 19), 'clock': ((74.5, -9.5, 1.9), (61, 5, 4.2), 20),
    'camp': ((29.5, 5.5, 2.0), (8, -2, 3.2), 20), 'gallery': ((84, 16.6, 6.95), (40, 9, 7), 20), 'lounge': ((74, 18.4, 12.2), (34, 18, 11.8), 20),
    'canteen': ((57.2, 19.0, 1.75), (47.5, 28.5, 1.3), 18), 'clinic': ((85.2, 18.9, 1.75), (74.5, 28.5, 1.3), 18), 'bar': ((85.5, -19., 1.75), (74., -28.5, 1.4), 18), 'service': ((24, 33.4, 1.7), (70, 32.6, 1.7), 20),
    'landing': ((17.2, 17.4, 6.9), (27, 28.5, 6.2), 18), 'cabin': ((45.2, 23.2, 6.9), (51., 30., 6.0), 18), 'school': ((57.2, -19., 1.75), (46., -28.5, 1.0), 18), 'records': ((99., 19., 1.75), (88., 28.5, 1.3), 18),
    'outside': ((-52, -46, 26), (40, 0, 8), 28), 'above': ((40, -70, 78), (56, 0, 4), 30)}


SUN = dict(way=(.30, -.42, -1.), energy=4.6, world=.62)       # daylight in --shots: where it goes, how strong, and the sky's fill


def shoot(folder, want):
    sc = bpy.context.scene
    for n in ('clinic', *(q[0] for q in SUITES.values())):              # the hub's rooms that are models of their own
        room = ROOT/f'game/assets/maps/hullfall/{n}.glb'
        if any(n in w for w in want) and room.exists():
            bpy.ops.import_scene.gltf(filepath=str(room))
    sc.render.engine = 'BLENDER_EEVEE'
    sc.render.resolution_x, sc.render.resolution_y = 1600, 900
    sc.view_settings.view_transform = 'Standard'
    w = bpy.data.worlds.new('sky')
    sc.world = w
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == 'BACKGROUND')
    bg.inputs[0].default_value, bg.inputs[1].default_value = (.50, .60, .82, 1), SUN['world']
    sun = bpy.data.lights.new('sun', 'SUN')
    sun.energy, sun.color, sun.angle = SUN['energy'], (1., .86, .68), .01
    so = bpy.data.objects.new('sun', sun)
    so.rotation_euler = Vector(SUN['way']).to_track_quat('-Z', 'Y').to_euler()
    sc.collection.objects.link(so)
    tone = dict(warm=(1., .82, .58), room=(1., .86, .66), work=(1., .93, .80), service=(1., .45, .22), fire=(1., .5, .18), pod=(.45, 1., .92), fuel=(.30, .72, 1.), alarm=(1., .22, .10), sky=(.58, .72, 1.))
    power = dict(warm=150, room=170, work=380, service=60, fire=60, pod=9, fuel=45, alarm=30, sky=5200)
    for k, p, r in ShipPen.lamps:
        if k.startswith('pw_'):
            if '--power' not in ARGS:
                continue
            k = k[3:]
        l = bpy.data.lights.new('l', 'POINT')
        l.energy, l.color, l.shadow_soft_size, l.use_shadow = power[k]*(6 if r > 20 and k != 'sky' else 1), tone[k], 2.5 if k == 'sky' else .1, SUN['world'] < .3
        o = bpy.data.objects.new('l', l)
        o.location = p
        sc.collection.objects.link(o)
    cam = bpy.data.cameras.new('c')
    cam.clip_end = 600
    co = bpy.data.objects.new('c', cam)
    sc.collection.objects.link(co)
    sc.camera = co
    Path(folder).mkdir(parents=True, exist_ok=True)
    for n, (e, t, f) in SHOTS.items():
        if want and n not in want:
            continue
        co.location, cam.lens = e, f
        co.rotation_euler = (Vector(t)-Vector(e)).to_track_quat('-Z', 'Y').to_euler()
        sc.render.filepath = str(Path(folder)/f'{n}.png')
        bpy.ops.render.render(write_still=True)


def start(sheet):
    made = {}
    def pens(name):
        made[name] = ShipPen(sheet)
        return made[name]
    return made, pens


def finish(sheet, made, name, title, stamps=()):
    """Builds the drawn parts and writes <name>.glb, .ron and .blend, or with --shots only pictures."""
    mats = sk.surfaces()
    mats['print'] = sheet.material()
    total = 0
    for part, m in made.items():
        _, n = m.build(f'{name.capitalize()}_{part}', mats, ao=0 if part.startswith('vault') else .45)
        total += n
    drawn = total
    for part, m, places in stamps:                        # what is drawn once and stands in many places: one mesh for all
        if not places:
            continue
        root, n = m.build(f'{name.capitalize()}_{part}', mats, ao=.45)
        total += n
        drawn += n*len(places)
        root.matrix_world = places[0]
        for i, at in enumerate(places[1:]):
            ob = bpy.data.objects.new(f'{root.name}_{i+1}', root.data)
            ob.matrix_world = at
            bpy.context.scene.collection.objects.link(ob)
    print(f'{drawn} triangles drawn, stamps included ({sum(len(p) for _, _, p in stamps)} of {len(stamps)} kinds)')
    print(f'{name.upper()} {len(made)} parts, {total} triangles, {len(ShipPen.solids)} solids, {len(ShipPen.loot)} loot spots, {len(ShipPen.lamps)} lamps')
    vertex_tint.wire()
    if '--shots' in ARGS:
        i = ARGS.index('--shots')
        shoot(ARGS[i+1], ARGS[i+2:])
        return
    import bmesh
    for me in {ob.data for ob in bpy.context.scene.objects}:   # caps are many-sided, and tangents want triangles
        bm = bmesh.new()
        bm.from_mesh(me)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4])
        bm.to_mesh(me)
        bm.free()
    out = ROOT/'game/assets/maps/hullfall'
    sk.write_solids(out/f'{name}.ron', ShipPen, f'assets/maps/hullfall/{name}.py', title)
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/f'{name}.blend'), compress=True)
    bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'), export_format='GLB', export_apply=True,
                              export_yup=True, export_tangents=True, export_vertex_color='MATERIAL')
    sk.slim(out/f'{name}.glb')


def main():
    fk.b1.bc.reset_scene()
    bpy.context.preferences.filepaths.save_version = 0
    sheet = prints()
    made, pens = start(sheet)
    deck(sheet, pens)
    vault(sheet, pens)
    for side in ('port', 'starboard'):
        decks(sheet, side, pens)
        for level in (0, 1):
            rooms(sheet, side, level, pens)
        service(sheet, side, pens)
    for f in (bulkhead, bridges, lifts, clock, purser, garden, camp, hangings):
        f(sheet, pens)
    finish(sheet, made, 'hub', 'The hub of the LONG PATIENCE: metres, x toward the nose from the break, y to port, z up from its deck.')


if __name__ == '__main__':
    main()
