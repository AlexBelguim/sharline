"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/cockpit.py -- [--shots <folder> [name ...]]

The cockpit of the LONG PATIENCE: the whole nose of her, one room under forty metres of glass. Her crew sat in three curved
rows that step down toward the window, the captain on a dais behind them with the star globe; behind that, under a gallery
people came to look out from, are the computer core, the radio, the captain's cabin and the chart room. She came down nose
first through a pine wood, and one of the pines is still in the window.

Nobody was at these desks: she was sent up empty. The seats still have their dust sheets on.

Frame: metres, x toward the nose from the crew decks' last bulkhead, y to port, z up from the captain's deck."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import hub_wreck as w
import cryo_block as b
import hub as h
from cryo_block import LEAN, TILT, X, Y, Z, nz          # noqa: F401
from hub import C, ShipPen, fk, hull                    # noqa: F401
from mathutils import Vector
from math import atan2, cos, degrees, hypot, pi, sin

rnd = w.rnd
h.BASE, h.LEN = 436., 58.
h.stripped = lambda x: .18
h.HATCHES, h.WELLS = [], []
L1 = 5.2
GX0, GX1, GA = 21.5, 50.2, .30                       # the glass: from x to x, and how far down the sides
TIERS = [(17., 27.5, 0.), (27.5, 34.5, -1.05), (34.5, 41., -2.1), (41., 47.5, -3.15)]
TREE = (Vector((61., 9., 23.)), Vector((30.5, 2.4, -.2)))


def glazed(x, a):
    return GX0 < x < GX1 and GA < a < pi-GA or x >= GX1-3 and hull(x, a).z > 2.6


def broken(x, a):
    """Where the glass is gone: round the pine, and one tear up over the captain."""
    p = hull(x, a)
    t = TREE[1]+(TREE[0]-TREE[1])*max(0, min(1, (p-TREE[1]).dot(TREE[0]-TREE[1])/(TREE[0]-TREE[1]).length_squared))
    return (p-t).length < 6.2+3*nz(x*.4, a*5, 2.) or ((x-27)/7)**2+((a-2.1)/.35)**2+.6*nz(x*.3, a*4, 7.) < 1


def width(x, z):
    """Half her inside width at height z over the deck's own zero."""
    up = z >= 1.1
    best = 99.
    for i in range(1, 60):
        p = hull(x, pi/2*i/60, up, 1.3)
        if (p.z > z) == up:
            break
        best = p.y
    return best if best < 99 else hull(x, .02, up, 1.3).y


def dome(pens):
    N, B = 24, 2.9
    n = int(h.LEN/B)
    for i in range(n):
        x0, x1 = i*B, (i+1)*B
        xm = (x0+x1)/2
        m = pens(f'dome_{i//4}') if i % 4 == 0 else m
        for up in (True, False):
            for j in range(N):
                a0, a1 = pi*j/N, pi*(j+1)/N
                am = (a0+a1)/2
                q = [hull(x0, a0, up), hull(x1, a0, up), hull(x1, a1, up), hull(x0, a1, up)]
                c = sum(q, Vector())/4
                g = (q[1]-q[0]).cross(q[3]-q[0])
                if g.length < 1e-4:
                    g = c-Vector((x0-4, 0, 0))
                g = (g if g.dot(c-Vector((x0-6, 0, 0))) > 0 else -g).normalized()
                glass = up and glazed(xm, am)
                gone = glass and broken(xm, am)
                u = (q[1]-q[0]).normalized()
                v = g.cross(u).normalized()
                lu, lv = max((q[1]-q[0]).length, (q[2]-q[3]).length)/2, max(abs((p-c).dot(v)) for p in q)
                if glass:
                    if not gone:
                        for s in (1, -1):
                            m.face([p-g*.2 for p in q], g*s, 'glass', (1., 1., 1.))
                        m.solid_in('Hull', (-lu, -lv, -.35), (lu, lv, .05), c, u, v)
                        if rnd.random() < .28:                             # cracked
                            o = c+u*rnd.uniform(-lu, lu)*.5
                            for _ in range(5):
                                d = (u*rnd.uniform(-1, 1)+v*rnd.uniform(-1, 1)).normalized()
                                m.bar(o-g*.25, o+d*rnd.uniform(.5, 1.7)-g*.25, .018, .01, 'frost', 'soft', up=g, ends=False, r=0.)
                    else:                                                   # teeth of it along the bars
                        for e, f in ((0, 1), (1, 2), (2, 3), (3, 0)):
                            for k in range(3):
                                if rnd.random() < .5:
                                    s0, s1 = q[e].lerp(q[f], k/3), q[e].lerp(q[f], (k+1)/3)
                                    t = s0.lerp(s1, rnd.random())+(c-(s0+s1)/2).normalized()*rnd.uniform(.2, 1.1)
                                    for s in (1, -1):
                                        m.face([s0-g*.2, s1-g*.2, t-g*.2], g*s, 'glass', (1., 1., 1.))
                    whole = not gone or rnd.random() < .45
                    for p_, r_, big in ((q[0], q[1], j % 4 == 0), (q[0], q[3], i % 2 == 0)):
                        if whole or big and rnd.random() < .5:
                            k = .30 if big else .13
                            m.bar(p_-g*.25, r_-g*.25, k, k*1.7, 'bone' if big else 'plumb', 'worn', up=g, r=.02, ends=gone)
                    continue
                m.face(q, g, 'worn', 'shell' if up else 'lilac', X, k=rnd.uniform(.9, 1.03))
                m.face([p-g*.45 for p in q], -g, 'paint', 'plumb', X, k=.7)
                m.solid_in('Hull', (-lu, -lv, -.8), (lu, lv, .1), c, u, v)
                if up and rnd.random() > .16:
                    r = [hull(x0+.3, a0+.012, True, .8), hull(x1-.3, a0+.012, True, .8), hull(x1-.3, a1-.012, True, .8), hull(x0+.3, a1-.012, True, .8)]
                    m.face(r, -g, 'worn', 'shell' if (i//2+j//2) % 3 else 'shellb', X, k=rnd.uniform(.75, .95))
                    for k in range(4):
                        m.face([r[k], r[(k+1) % 4], r[(k+1) % 4]+g*.14, r[k]+g*.14], (r[k]+r[(k+1) % 4])/2-c-g, 'worn', 'plumb', X)
                if i % 2 == 0 and up:
                    m.bar(hull(x0, a0, True, .95), hull(x0, a1, True, .95), .40, .62, 'lilac', 'worn', up=g, r=.04, ends=False)
        for s in (0., pi):                                                    # the belt between her two shells
            p, q = hull(x0, s), hull(x1, s)
            if (q-p).length > .01 and x0 < 49:
                o = Vector((0, 1 if s == 0 else -1, 0))
                m.solid_in('Hull', (-(q-p).length/2, -.45, -1.2), ((q-p).length/2, .45, 1.2), (p+q)/2-o*.35-Z*.0, (q-p).normalized(), Z.cross((q-p).normalized()))
                for f in (0., -.7):
                    m.face([p+o*f-Z*1.15, q+o*f-Z*1.15, q+o*f+Z*1.15, p+o*f+Z*1.15], o if f == 0 else -o, 'worn', 'kick', X)


def floors(pens):
    """The decks: hers behind, then three wide steps down to the glass, their fronts lined and lit once."""
    m = pens('floors')
    def deck(x0, x1, z, tint):
        n = max(1, round((x1-x0)/3.3))
        for i in range(n):
            a, c = x0+(x1-x0)*i/n, x0+(x1-x0)*(i+1)/n
            e = min(width(a, z), width(c, z))+.5
            m.solid('Deck', (a, -e, z-.5), (c, e, z))
            m.box((a, -e, z-.5), (c, e, z-.02), 'plumb', 'worn', 0.)
            k = max(1, round(e*2/3.3))
            for j in range(k):
                y0, y1 = -e+2*e*j/k, -e+2*e*(j+1)/k
                m.face([(a, y0, z), (c, y0, z), (c, y1, z), (a, y1, z)], Z, 'deck', tint, X)
    deck(0., 17., 0, 'floor')
    for i, (a, c, z) in enumerate(TIERS):
        deck(a, c, z, 'floor' if i % 2 == 0 else 'floorb')
    for (a, _, z), (_, _, up) in zip(TIERS[1:], TIERS):                       # risers, and three broad stairs in each
        e = width(a, z)-.2
        steps = [(-13.4, -10.6), (-1.6, 1.6), (10.6, 13.4)]
        y = -e
        while y < e:
            f = min(e, y+2.6)
            m.pan((a+.02, (y+f)/2, z+.50), Y, Z, f-y-.06, .92, 'teal', 'worn', .05, .05)
            y = f
        m.bar((a+.03, -e, up-.03), (a+.03, e, up-.03), .16, .08, 'amber', 'worn', r=.02)
        for y0, y1 in steps:
            m.solid('Stair', (a, y0, z-.2), (a+2.2, y1, up), 'NegX', .3)
            for k in range(6):
                m.box((a+k*.367, y0, z-.01), (a+(k+1)*.367, y1, up-(k+.5)*1.05/6), 'floorb', 'deck', .01)
                m.box((a+(k+1)*.367-.05, y0+.05, up-(k+.5)*1.05/6), (a+(k+1)*.367, y1-.05, up-(k+.5)*1.05/6+.006), 'amber', 'paint', 0.)
        ys = [-e, *[v for s in steps for v in s], e]
        for y0, y1 in zip(ys[::2], ys[1::2]):
            if y1-y0 > 1:
                h.rail(m, (a-.12, y0), (a-.12, y1), up, (), .12)
    w.grime(m, 120, (2, 27), (-24, 24))


def seat(m, x, y, yaw, sheet=True):
    """A crew seat on its slide: high back, wings, arm controls; most of them were never uncovered."""
    with m.at((x, y, 0), yaw):
        m.box((-.34, -.42, 0), (.34, .42, .05), 'kick', 'metal', .02)
        m.lathe((0, 0, .05), [(0, .17), (.10, .10), (.36, .09)], 'plumb', 'metal', 12)
        m.solid('Machinery', (-.36, -.38, 0), (.36, .40, 1.45))
        t = 'cream2' if sheet else 'seat'
        if sheet:                                                              # the dust sheet: the seat's shape, softened
            pr = [(-.42, .42, .42), (-.40, .52, .80), (-.34, .44, 1.50), (-.20, .30, 1.62), (.0, .10, 1.45), (.02, -.02, .72), (.02, -.46, .62), (0., -.54, .12)]
            for (_, y0, z0), (_, y1, z1) in zip(pr, pr[1:]):
                nrm = Vector((0, -(z1-z0), y1-y0))
                nrm = nrm if nrm.dot(Vector((0, (y0+y1)/2, (z0+z1)/2-.8))) > 0 else -nrm
                m.face([(-.44, y0, z0), (.44, y0, z0), (.44, y1, z1), (-.44, y1, z1)], nrm, 'soft', t, X, k=rnd.uniform(.86, 1.))
            for s in (-1, 1):
                m.face([(s*.44, .42, .30), (s*.44, .52, .80), (s*.44, .44, 1.50), (s*.44, .30, 1.62), (s*.44, .10, 1.45), (s*.44, -.02, .72)], X*s, 'soft', t, Y, k=.8)
                m.face([(s*.44, .42, .30), (s*.44, -.02, .72), (s*.44, -.46, .62), (s*.44, -.54, .12)], X*s, 'soft', t, Y, k=.76)
            return
        m.box((-.30, -.40, .42), (.30, .22, .56), t, 'soft', .05)
        with m.at((0, .24, .52), 0, 0, -10):
            m.box((-.30, -.06, 0), (.30, .10, .82), t, 'soft', .05)
            m.box((-.20, -.05, .86), (.20, .09, 1.10), t, 'soft', .05)
            for s in (-1, 1):
                m.box((s*.33-.04, -.16, .10), (s*.33+.04, .12, .78), 'bone', 'worn', .03)
                m.bar((s*.12, -.07, .82), (s*.10, -.075, .02), .05, .01, 'ink', 'soft')
        for s in (-1, 1):
            m.box((s*.40-.06, -.36, .66), (s*.40+.06, .20, .73), 'bone', 'worn', .02)
            m.bar((s*.40, .10, .40), (s*.40, .10, .68), .05, .08, 'plumb', 'metal')
            m.tube((s*.40, -.28, .73), (s*.40, -.28, .86), .022, 'orange', 'soft', 8)


def station(m, k, live=False, burnt=False):
    """A crew station, 1.9 m of the row: a raked desk of keys and switches, two screens on arms over it, stowage below."""
    dark = 'scorch' if burnt else 'bone'
    m.solid('Machinery', (-.95, -.55, 0), (.95, .30, 1.0))
    m.solid('Machinery', (-.8, -.62, 1.0), (.8, -.35, 1.75))
    m.box((-.94, -.52, 0), (.94, .08, .70), 'teal' if not burnt else 'scorch', 'worn', .04)
    for s in (-1, 0, 1):
        m.box((s*.62-.28, .07, .10), (s*.62+.28, .10, .60), dark, 'worn', .012)
        m.bar((s*.62-.08, .115, .52), (s*.62+.08, .115, .52), .02, .02, 'steel', 'metal')
    with m.at((0, -.12, .84), 0, 0, 14):
        m.box((-.95, -.44, -.09), (.95, .42, .02), dark, 'worn', .04)
        m.box((-.86, .04, .02), (.12, .34, .035), 'ink', 'paint', .005)
        for i in range(12):
            for j in range(4):
                m.box((-.84+i*.079, .06+j*.068, .035), (-.775+i*.079, .115+j*.068, .05), 'cream2' if (i*3+j*5+k) % 9 else 'orange', 'paint', 0.)
        m.box((.22, -.36, .02), (.86, .34, .035), 'kick', 'worn', .005)
        for i in range(6):
            for j in range(5):
                x, y = .28+i*.10, -.29+j*.13
                if (i+j+k) % 3 == 0:
                    m.tube((x, y, .035), (x, y, .07), .026, 'bone', 'paint', 8)
                else:
                    m.box((x-.025, y-.035, .035), (x+.025, y+.035, .055), ('amber', 'red', 'mint', 'steel')[(i*j+k) % 4], 'paint', .004)
        for i in range(3):                                                       # levers
            m.bar((-.66+i*.24, -.20, .02), (-.66+i*.24, -.20+(.12, -.10, .02)[(i+k) % 3], .22), .025, .03, 'steel', 'metal')
            m.box((-.70+i*.24, -.24+(.12, -.10, .02)[(i+k) % 3], .20), (-.62+i*.24, -.16+(.12, -.10, .02)[(i+k) % 3], .26), 'orange' if i else 'red', 'soft', .015)
    for s in (-1, 1):
        off = rnd.uniform(-8, 8) if rnd.random() < .88 else rnd.uniform(18, 40)
        with m.at((s*.46, -.47, 1.38), s*-9, 0, 10):
            with m.at((0, 0, 0), 0, off if off > 10 else 0, 0):
                m.box((-.44, -.05, -.29), (.44, .03, .29), dark, 'worn', .03)
                m.print('screen' if live and s < 0 else 'dead', (0, .034, 0), -X, Z, .78, .48)
        m.bar((s*.46, -.50, .8), (s*.46, -.52, 1.36), .07, .05, 'plumb', 'metal')
    if live:
        m.light((-.46, .3, 1.4), 'pod', 4.)
    if k % 3 == 0:
        m.holds('drawers', (0, .1, .4), 180)


def rows(pens):
    """Three curved rows, each looking out over the one below."""
    m = pens('rows')
    n = 0
    for t, (x, z, r, count) in enumerate(((31.9, -1.05, 30., 11), (38.6, -2.1, 26., 9), (45.0, -3.15, 22., 7))):
        for i in range(count):
            a = (i-(count-1)/2)*2.02/r
            y = sin(a)*r
            px = x-(1-cos(a))*r*1.
            if abs(y) > width(x, z)-2.2 or 1.7 < abs(y) < 1.8 or t < 2 and abs(abs(y)-12.1) < 1.4:
                continue
            hit = (Vector((px, y, z))-TREE[1]).length < 3.2 or hypot(px-38, y-4.) < 2.4
            n += 1
            with m.at((px, y, z), degrees(a)*-1.+90+180, 0, rnd.uniform(-1, 1)):
                if hit:
                    with m.at((0, 0, .1), rnd.uniform(-30, 30), rnd.uniform(-9, 9), rnd.uniform(-24, 8)):
                        station(m, n, False, True)
                else:
                    station(m, n, n in (4, 11, 17, 21), n % 7 == 3)
                    k = rnd.random()
                    seat(m, rnd.uniform(-.1, .1), 1.15+rnd.uniform(-.1, .3), rnd.uniform(-25, 25) if k < .5 else 0, k < .72)
            if hit:
                w.rubble(m, px, y, 1.4, 10)


def dais(pens, level):
    """The captain's place, and the star globe in front of it."""
    m = pens('dais')
    r = 3.6
    m.lathe((20.6, 0, 0), [(0, r), (.42, r), (.46, r-.05), (.46, 0)], 'floorb', 'deck', 32)
    m.lathe((20.6, 0, .10), [(0, r+.02), (.05, r+.05), (.10, r+.02)], 'brass', 'worn', 32)
    m.solid('Deck', (20.6-r*.7, -r*.7, 0), (20.6+r*.7, r*.7, .46))
    for a, c in ((-r*.92, -r*.7), (r*.7, r*.92)):
        m.solid('Deck', (20.6-r*.36, a, 0), (20.6+r*.36, c, .46))
        m.solid('Deck', (20.6+a, -r*.36, 0), (20.6+c, r*.36, .46))
    with m.at((20.4, 0, .46), 90):
        with m.at((0, 0, 0), 0, 0, 0):
            seat(m, 0, .3, 0, False)
        for s in (-1, 1):
            seat(m, s*2.2, .7, s*18, s > 0)
            with m.at((s*1.25, -.9, 0), s*-24):                                    # the two side desks
                m.block('Machinery', (-.5, -.32, 0), (.5, .32, .86), 'bone', 'worn', .05)
                with m.at((0, 0, .90), 0, 0, 14):
                    m.box((-.52, -.36, -.04), (.52, .36, .03), 'kick', 'worn', .02)
                    m.print('dead', (0, 0, .034), -X, -Y, .8, .5)
        m.holds('drawers', (-1.25, -.55, .5), 180)
    with m.at((16.9, -3.4, 0), 90):                                               # the flight recorder's safe, behind the seat
        m.block('Machinery', (-.55, -.45, 0), (.55, .45, 1.25), 'orange', 'worn', .06)
        m.box((-.42, -.50, .18), (.42, -.44, 1.10), 'kick', 'worn', .03)
        m.lathe((.18, -.50, .66), [(0, .15), (.05, .15), (.08, .11)], 'steel', 'metal', 14, -Y)
        m.print('c_rec', (0, .455, .8), -X, Z, .9)
        m.holds('pw_safe', (0, -.46, .6))
    m.mains([(18., -6., 7.), (18., 6., 7.), (28., -8., 6.6), (28., 8., 6.6), (37., 0., 6.)], 18.)
    b.board(m, 16.75, 3.4, 90)
    # the globe: brass rings three metres across, the stars between here and there on wires inside them
    g = Vector((25.2, 0, 1.75))
    with m.at((25.2, 0, 0)):
        m.lathe((0, 0, 0), [(0, 1.25), (.10, 1.3), (.30, .9), (.42, .5), (.44, 0)], 'deep', 'worn', 24)
    m.solid('Machinery', (24.2, -1., 0), (26.2, 1., 3.0))
    with m.at(g, 20, 14, 23):
        for ax, k in ((0, 1.62), (1, 1.52), (2, 1.42)):
            with m.at((0, 0, 0), 0, 90 if ax == 1 else 0, 90 if ax == 2 else 0):
                n = 36
                for i in range(n):
                    if ax == 0 and 5 < i < 11:
                        continue
                    p, q = [Vector((cos(2*pi*j/n)*k, sin(2*pi*j/n)*k, 0)) for j in (i, i+1)]
                    m.bar(p, q, .10, .05, 'brass', 'metal', up=Z, ends=ax == 0)
        for i in range(60):
            d = Vector((rnd.gauss(0, 1), rnd.gauss(0, 1), rnd.gauss(0, 1))).normalized()*rnd.uniform(.3, 1.3)
            m.ball(d, rnd.choice([.02, .03, .05]), rnd.choice(['cream', 'amber', 'mint', 'coral']), 'paint', 6)
            if i % 3 == 0:
                m.bar(d, d.normalized()*1.42, .006, .006, 'steel', 'metal', ends=False, r=0.)
        m.pipe([(-1.1, -.5, -.3), (-.5, -.1, .1), (.3, .2, 0), (1.0, .6, .4)], .012, 'orange', 'soft', 5)


def back(pens, level):
    """Behind: four rooms and the way in between them, and the gallery over them."""
    m = pens('back')
    e = width(8., 0.)-1.
    for z0, z1 in ((0., 4.8), (L1, 10.)):
        h.wall(m, 'y', (-e-2, e+2), (0., .3), (z0, z1), [(-1.6, 1.6, 0, 3.0)] if z0 == 0 else [(-20., -17.6, L1, L1+2.5), (17.6, 20., L1, L1+2.5)], 'teal', 'b', 'cream2')
    top = [hull(.4, pi*j/48, True, 1.) for j in range(49)]
    y = -44.
    while y < 44:                                                              # and up from there to her roof
        hi = min(top, key=lambda p: abs(p.y-(y+2))).z
        z = 10.
        while z < hi:
            m.solid('Bulkhead', (-.1, y, z), (.3, y+4, min(z+5, hi+1)))
            m.box((0, y, z), (.24, y+4, min(z+5, hi+1)), 'char', 'paint', 0.)
            m.pan((.24, y+2, (z+min(z+5, hi+1))/2), Y, Z, 3.92, min(z+5, hi+1)-z-.08, 'shell' if (int(y/4)+int(z/5)) % 2 else 'shellb', 'worn', .08, .2, k=.85)
            z += 5
        y += 4
    fronts = [(-e, -14.4), (-14.4, -3.2), (3.2, 14.4), (14.4, e)]
    names = ['c_chart', 'c_cap', 'c_core', 'c_radio']
    tints = ['deep', 'orange', 'teal', 'lilac']
    for (y0, y1), n, t in zip(fronts, names, tints):
        c = (y0+y1)/2
        h.wall(m, 'y', (y0, y1), (13.7, 14.), (0, 4.8), [(c-.8, c+.8, 0, 2.5), (c+1.5, min(c+4.4, y1-.4), .95, 2.7)], t, 'ab', 'cream2')
        h.shards(m, 'y', c+1.5, min(c+4.4, y1-.4), 13.85, .95, 2.7)
        m.box((14.02, c-1.8, 2.95), (14.14, c+1.8, 3.75), 'ink', 'worn', .03)
        m.print(n, (14.145, c, 3.35), Y, Z, 3.3)
    for y, t in ((-14.4, 'orange'), (14.4, 'teal'), (-3.2, 'orange'), (3.2, 'teal')):
        h.wall(m, 'x', (.3, 13.7), (y-.12, y+.12), (0, 4.8), [(5., 6.4, 0, 2.4)] if abs(y) > 4 else [], t, 'ab', 'cream2')
    for x in (1., 7., 13.):
        for y in (-1, 1):
            m.bar((x, y*3.0, .1), (x, y*3.0, 4.7), .3, .16, 'bone', 'worn')
    m.print('c_mark', (.35, 0, 3.9), Y, Z, 3.0)
    # the computer core: tall cabinets round a cooled column, half of them gutted
    with m.at((7., 8.8, 0)):
        m.lathe((0, 0, 0), [(0, 1.0), (.2, 1.0), (.3, .75), (4.5, .75), (4.6, .95), (4.8, .95)], 'plumb', 'worn', 16)
        m.solid('Machinery', (-.8, -.8, 0), (.8, .8, 4.8))
        for i in range(9):
            for k in range(8):
                a = k*pi/4
                m.box((cos(a)*.78-.10, sin(a)*.78-.10, .5+i*.43), (cos(a)*.78+.10, sin(a)*.78+.10, .78+i*.43), 'mint' if (i*k) % 3 else 'ink', 'worn', .01)
        for i in range(10):
            if i in (2, 7):
                continue
            a = i*36+18
            with m.at((cos(a*pi/180)*3.3, sin(a*pi/180)*3.3, 0), a+90):
                m.block('Machinery', (-.62, -.35, 0), (.62, .35, 2.5), 'deep', 'worn', .03)
                for z in range(10):
                    if rnd.random() < .7:
                        m.box((-.56, -.39, .15+z*.23), (.56, -.34, .34+z*.23), rnd.choice(['kick', 'plumb', 'bone']), 'worn', .008)
                        for k in range(4):
                            m.box((.2+k*.08, -.40, .22+z*.23), (.24+k*.08, -.388, .26+z*.23), rnd.choice(['amber', 'mint', 'red']), 'paint', 0.)
                    elif rnd.random() < .7:
                        m.pipe([(-.3, -.33, .25+z*.23), (-.2, -.55, .1+z*.23), (0, -.5, -.02+max(z*.15, .06)), (.1, -.7, .05)], .012, rnd.choice(['orange', 'copper', 'red']), 'soft', 5)
                if i % 3 == 0:
                    m.holds('cabinet', (0, -.36, 1.1))
    with m.at((0, 0, 0)):                                                        # the radio
        for i in range(3):
            with m.at((2.2+i*3.4, 26.5, 0), 180):
                h.desk(m, 0, 0, 180, i == 1)
                h.chair(m, 0, -1., 180, 'seatb')
        for i in range(3):
            with m.at((3.+i*2.6, 14.95, 0), 180):
                h.shelves(m, 0, 0, 1.9, 2.3, .7, 'plumb', 'cabinet')
        h.lockers(m, 2., 29., 5, 'lilac')
        m.print('c_wave', (.40, 21., 1.9), Y, Z, 3.6)
        b.cabinet(m, 11., 15., 180)
    h.bed(m, 2.2, -12.4, 0, 'navy', True)                                       # the captain's cabin
    h.desk(m, 9.8, -6., 90, False, 2.0)
    h.chair(m, 11., -6., 90, 'seat')
    h.sofa(m, 6.2, -4.2, 2.6, 0, 'seat')
    with m.at((0, 0, 0), 180):
        h.shelves(m, -9.4, 13.8, 2.0, 2.3, .85, 'brown')
        h.shelves(m, -11.6, 13.8, 1.8, 2.3, .6, 'brown', 'cabinet')
    m.lathe((6.6, -8.6, 0), [(0, 1.5), (.015, 1.5), (.02, 0)], 'coral', 'soft', 28)
    h.table(m, 6.6, -8.6, .6, 'wood')
    h.plant(m, 12.6, -13.2, 0, 1.8, False, .8)
    for x, y in ((4., -19.), (9.4, -21.4)):                                       # the chart room: two tables you stand at
        with m.at((x, y, 0), 6):
            m.block('Machinery', (-1.7, -1.1, .1), (1.7, 1.1, .86), 'deep', 'worn', .05)
            m.box((-1.85, -1.25, .86), (1.85, 1.25, .95), 'wood', 'wood', .02)
            m.sheet('map', (0, 0, .962), X, Y, 2.0, .06)
            for i in range(3):
                m.bar((-1.4+i*.2, -.9, .97), (-.6+i*.3, -.8+i*.1, .97), .05, .03, 'cream', 'soft')
            for s in (-1, 1):
                for k in range(3):
                    m.box((s*1.70-.02, -.9+k*.62, .2), (s*1.70+.02, -.36+k*.62, .76), 'bone', 'worn', .01)
            m.holds('drawers', (-1.72, 0, .5), -90)
    for i in range(4):
        h.shelves(m, 2.2+i*2.6, -27.6, 2.2, 2.4, .8, 'brown', 'cabinet' if i % 2 else 'shelf')
    m.print('map', (.40, -21., 2.1), Y, Z, 3.0)
    for _ in range(40):
        m.sheet('paper', (rnd.uniform(1, 13), rnd.uniform(-27, -15.5), .014+rnd.random()*.01), X, Y, .22, rnd.random()*6)
    # over it all, on the bulkhead: where she was going, as big as a house, and dead
    m.block('Bulkhead', (.3, -10.4, 12.4), (.75, 10.4, 21.4), 'ink', 'worn', .12)
    m.box((.75, -10., 12.8), (.80, 10., 21.), 'black', 'paint', .02)
    for i in range(6):                                                       # the voyage: a long arc, a mark for each watch
        a0, a1 = -.62+i*.2, -.62+(i+1)*.2
        p0, p1 = [Vector((.84, sin(a)*15.5, 12.+cos(a)*7.4)) for a in (a0, a1)]
        m.bar(p0, p1, .05, .14, 'mint' if i < 5 else 'plumb', 'paint', up=X, ends=False)
        m.lathe(tuple(p0), [(0, .34), (.05, .34), (.06, .2)], 'amber' if i < 5 else 'plumb', 'paint', 14, X)
    m.lathe((.8, 8.6, 14.8), [(0, 1.5), (.10, 1.4), (.12, 0)], 'moss', 'paint', 28, X)
    m.lathe((.8, -8.4, 14.2), [(0, .9), (.10, .8), (.12, 0)], 'amber', 'paint', 24, X)
    for i in range(26):
        y, z = rnd.uniform(-9.6, 9.6), rnd.uniform(13.2, 20.6)
        m.box((.80, y-.05, z-.05), (.815, y+.05, z+.05), 'cream', 'paint', 0.)
    for k in range(4):                                                         # a corner of it has come down
        with m.at((1.2+k*.7, 8.6+k*.5, L1+.05+k*.1), 20*k, 6*k-9, 4):
            m.box((-.9, -1.2, 0), (.9, 1.2, .08), 'black' if k % 2 else 'ink', 'worn', .01)
    for s in (-1, 1):
        for y in (13.4, 21.4, 29.4):
            m.block('Rib', (.3, s*y-.5, 10.), (1.1, s*y+.5, hull(.6, atan2(1.1, 1.) if y < 14 else .8 if y < 22 else .55).z-1.4), 'lilac', 'worn', .08)
            m.strip((1.12, s*y, 11.), (1.12, s*y, 17.), .12, X, 'paint', 'plumb')
        for i in range(3):
            y = s*(15.4+i*1.0)
            m.tube((.7, y, 10.), (.7, y, 24.), (.10, .16, .07)[i], ('mint', 'bone', 'orange')[i], 'worn', 10)
        with m.at((.45, s*25.4, 16.5), 90):
            m.box((-2.6, -.10, -3.6), (2.6, .15, 3.6), 'deep', 'worn', .1)
            m.print('c_flag', (0, -.11, 0), X, Z, 4.6, 6.6)
    # the gallery over them
    m = pens('gallery')
    for y0 in range(-32, 32, 4):
        h.slab(m, (.3, 15.6), (y0, y0+4), L1)
    for s in (-1, 1):
        m.block('Deck', (.3, s*32 if s < 0 else 32, L1-.4), (15.6, s*36 if s < 0 else 36, L1), 'floorb', 'deck', 0.)
        h.stair(m, (15.6, 24.6), (min(s*16.2, s*19.2), max(s*16.2, s*19.2)), 0, L1, 'NegX', 'orange')
        h.rail(m, (15.5, s*19.4), (15.5, s*34.), L1, (), .1)
        with m.at((0, 0, L1)):
            h.sofa(m, 5., s*9, 3., 90, 'seatb')
            h.sofa(m, 5., s*14, 3., 90, 'seat')
            h.sofa(m, 9.6, s*24, 3., 90, 'seatb')
            for x, y in ((9.4, 3.4), (9.4, 10.4), (9.2, 17.8)):
                h.sofa(m, x, s*y, 2.6, 90+rnd.uniform(-14, 14), rnd.choice(['seat', 'lilac']))
                h.table(m, x+1.7, s*(y+.6), .5, 'bone')
                h.chair(m, x+2.7, s*(y+.4), 90, 'seatb')
            h.planter(m, 3.4, s*19.6, 1.8, 4.4, .3, 1)
            h.crate(m, 11.8, s*20.6, 30*s, tint='olive')
            w.rubble(m, 7., s*16., 5., 26)
            h.planter(m, 9., s*29.4, 5., 2., .3, 2)
        for x, y in ((12.6, 6.), (12.6, 12.), (12.6, 26.)):                          # telescopes
            y *= s
            m.lathe((x, y, L1), [(0, .34, 'kick', 'metal'), (.08, .32, 'kick', 'metal'), (.12, .09), (1.05, .07), (1.15, .13), (1.2, .05)], 'bone', 'worn', 12)
            m.lathe((x-.3, y, L1+1.05), [(-.45, .06), (-.42, .09), (.1, .09), (.12, .13), (.75, .15), (.78, .13)], 'brass', 'metal', 14, (.8, 0, .5))
            m.solid('Machinery', (x-.18, y-.2, L1), (x+.18, y+.2, L1+1.3))
        with m.at((.5, s*5., L1), 90):
            h.lockers(m, 0, 0, 5, 'mint')
    h.rail(m, (15.5, -16.1), (15.5, 16.1), L1, (), .08)
    for _ in range(16):
        w.panel(m, rnd.uniform(2, 14), rnd.uniform(-28, 28), rnd.uniform(.6, 1.4), L1)


def pine(pens):
    """The tree. It came in over the front row, took two desks with it, and stopped at the captain's step."""
    m = pens('pine')
    a, c = TREE
    d = (c-a).normalized()
    n = 9
    for i in range(n):
        p, q = a.lerp(c, i/n), a.lerp(c, (i+1)/n)
        m.tube(p, q, .18+.42*i/n, 'brown', 'wood', 12, r1=.18+.42*(i+1)/n, ends=i == n-1)
    l = (c-a).length
    m.solid_in('Machinery', (-l*.35, -.38, -.4), (l*.35, .38, .4), a.lerp(c, .65), d, Z.cross(d).normalized())
    for _ in range(12):                                                       # the splintered butt
        o = c+Vector((rnd.uniform(-.4, .4), rnd.uniform(-.4, .4), rnd.uniform(-.1, .4)))
        m.tube(o-d*.6, o+d*rnd.uniform(.2, .9), .07, 'pale', 'wood', 4, r1=.005)
    up = d.cross(Y).normalized()
    side = d.cross(up)
    for i in range(300):
        t = rnd.uniform(.0, .86)
        o = a.lerp(c, t)
        g = rnd.random()*2*pi
        long = (1.3+3.6*t)*rnd.uniform(.5, 1.)
        e = (up*cos(g)+side*sin(g)-d*.45).normalized()
        if t > .35 and rnd.random() < .3:
            long *= .3                                                         # snapped as it came in
        m.tube(o, o+e*long, .05, 'brown', 'wood', 5, r1=.012, ends=False)
        if long > .9:
            for j in range(int(long*4)):
                p = o+e*long*(.25+.75*j/(long*4))
                s = e.cross(d).normalized()*rnd.choice([-1, 1])*rnd.uniform(.5, .85)*(1.15-j/(long*4)*.6)
                k = e*.42
                for f in (1, -1):
                    m.face([p-k*.4, p+k*.6, p+s+k*.7-Z*.12], (d*.3+Z)*f, 'soft', rnd.choice(['leaf', 'green', 'moss', 'dead']), k=.9 if f > 0 else .55)
    for _ in range(90):                                                       # needles and cones on the deck
        x, y = 36+rnd.gauss(0, 4), 4+rnd.gauss(0, 4)
        z = next((z for x0, x1, z in TIERS if x0 <= x < x1), None)
        if z is not None:
            m.splat((x, y, z+.01+rnd.random()*.01), X, Y, rnd.uniform(.2, .8), rnd.choice(['moss', 'mud', 'dead']), 'soft', 15, rnd.random()*9, stretch=.5, jag=.7)


def wreckage(pens, level):
    m = pens('wreckage')
    for i, (x0, x1, z) in enumerate(TIERS):
        for _ in range(60 if i else 30):                                      # window glass, everywhere
            x, y = rnd.uniform(x0, x1), rnd.uniform(-15, 15)
            s = rnd.uniform(.06, .45)
            with m.at((x, y, z+.02), rnd.uniform(0, 360), rnd.uniform(-4, 4)):
                q = [(-s, -s*.4, 0), (s*rnd.uniform(.3, 1), -s*.6, 0), (s*.5, s*rnd.uniform(.3, .9), 0)]
                m.face(q, Z, 'glass', (1., 1., 1.))
        for _ in range(4):
            with m.at((0, 0, z)):
                w.rubble(m, rnd.uniform(x0+.5, x1-.5), rnd.uniform(-14, 14), 1.8, 8)
                w.panel(m, rnd.uniform(x0+1, x1-1), rnd.uniform(-14, 14), rnd.uniform(.6, 1.3))
        with m.at((0, 0, z)):
            w.grime(m, 40, (x0+.3, x1-.3), (-13, 13))
    x0, x1, z = TIERS[3]                                                       # earth shovelled in at the very front
    for i in range(70):
        y = rnd.uniform(-13, 13)
        x = rnd.uniform(44.5, 47.4)
        s = rnd.uniform(.3, 1.1)
        m.lathe((x, y, z), [(0, s), (s*.25, s*.8), (s*.45, s*.3), (s*.5, 0)], rnd.choice(['mud', 'brown', 'mud', 'moss']), 'plate', 9)
    for _ in range(40):
        x, a = rnd.uniform(3, 50), rnd.uniform(.5, 2.64)
        b.hang(level, m, hull(x, a, True, 1.2), rnd.uniform(2, 13), rnd.choice(['rubber', 'orange', 'steel', 'copper']), .03, rnd.uniform(-.5, .5))
    rope = hull(27., 2.1, True, .6)                                              # how the salvagers get in from the top
    b.hang(level, m, rope, rope.z-.8, 'amber', .03, .3)
    # what they have carried together at the foot of it
    h.crate(m, 25.4, -9.6, 10, tint='olive')
    h.crate(m, 26.2, -7.4, 70, tint='orange', open_=True)
    h.drum(m, 23., -11., .6, .7, 'copper', 30)
    b.cabinet(m, 14.45, -9.9+4.9, 90)
    b.lamp(m, 22.4, -7.6, 60, 1.9)
    with m.at((0, 0, -1.05)):
        b.lamp(m, 29.2, 9., 110, 1.8)
    with m.at((0, 0, -3.15)):
        b.lamp(m, 42.2, -8.2, 100, 1.8)
    b.lamp(m, 4., 5., 30, 1.7)
    b.lamp(m, 10.4, -10.8, 200, 1.7)
    b.lamp(m, 12., 6.2, 40, 1.7)
    b.lamp(m, 11.8, -18., 240, 1.7)
    m.light((8., 22., 2.), 'fire', 8.)
    for i in range(16):
        m.loose((rnd.uniform(1, 26), rnd.choice([-1, 1])*rnd.uniform(4, 24), .03))
    with w.alive():
        for s in (-1, 1):
            for (a, _, z), (_, _, up) in zip(TIERS[1:], TIERS):
                m.strip((a+.10, s*3., up-.16), (a+.10, s*9.4, up-.16), .05, X, 'glow' if (a > 40) != (s > 0) else 'paint', (1., .5, .22) if (a > 40) != (s > 0) else 'plumb')
                if (a > 40) != (s > 0):
                    m.light((a+.8, s*6., up-.3), 'service', 8.)
        m.strip((.42, -1.4, 3.16), (.42, 1.4, 3.16), .07, X, 'glow', (1., .5, .22))
        m.light((1.6, 0, 2.9), 'service', 10.)
        m.ball((16.2, 0, 9.9), .16, (1., .3, .15), 'lamp', 10)
        m.light((16.2, 0, 9.4), 'alarm', 16.)
    level.light(tuple(TILT @ Vector((34., 0, 21.))), 'sky', 60.)
    level.light(tuple(TILT @ Vector((44., 0, 8.))), 'sky', 40.)


def prints():
    p = fk.Prints()
    h.shared_prints(p)
    p.new('map', 420, 300, 'sky').disc(.36, .52, .36, 'olive').disc(.62, .44, .22, 'sand').line(.05, .3, .95, .62, .012, 'blue').rect(.05, .06, .4, .05, 'dark')
    for n, t, u, c in (('c_chart', 'CHART ROOM', 'THE FAR END IS ON TABLE TWO', 'ink'), ('c_cap', 'CAPTAIN', 'ASLEEP UNTIL YEAR 60', 'ink'), ('c_core', 'CORE', 'SHE IS THINKING', 'ink'), ('c_radio', 'RADIO', 'LISTEN FIRST', 'ink')):
        p.new(n, 420, 90, c).text(t, .05, .42, .44, 'cream').text(u, .05, .13, .17, 'amber', .9)
    p.new('c_mark', 460, 110, 'deep').text('LONG PATIENCE', .05, .40, .42, 'cream').text('NO HURRY', .05, .14, .18, 'amber')
    q = p.new('c_flag', 300, 430, 'orange').disc(.5, .66, .20, 'cream').rect(.12, .44, .76, .02, 'cream').rect(.22, .40, .56, .015, 'cream')
    q.text('SLOWLY', .14, .24, .07, 'cream').text('AND ALL OF US', .14, .14, .045, 'cream')
    p.new('c_rec', 220, 110, 'orange').text('FLIGHT', .08, .56, .26, 'white').text('RECORDER', .08, .18, .24, 'white', .84)
    q = p.new('c_wave', 500, 200, 'black')
    for i in range(48):
        k = abs(sin(i*.9)*sin(i*.23))*.38+.02
        q.rect(.03+i*.0195, .5-k, .008, 2*k, 'mint')
    p.new('b_power', 460, 100, 'orange').text('NOSE POWER', .05, .3, .5, 'white')
    p.new('b_off', 260, 80, 'black').text('PULL', .30, .3, .45, 'red')
    return p


b.prints, b.protos = prints, lambda: None


def draw(pens, level):
    dome(pens)
    floors(pens)
    rows(pens)
    dais(pens, level)
    back(pens, level)
    pine(pens)
    wreckage(pens, level)


h.SUN = dict(way=(-.55, -.42, -1.), energy=2.4, world=.12)
tilt = lambda v: tuple(TILT @ Vector(v))
h.SHOTS = {n: (tilt(e), tilt(t), f) for n, (e, t, f) in {
    'captain': ((14.6, 1.6, 7.), (40., 1., 3.), 18), 'rows': ((29., -8.6, .75), (39., 3., 0.4), 20), 'front': ((46., -7., -1.4), (24., 2., 2.6), 18), 'dais': ((27., 6.2, 1.7), (18.6, -1., 1.4), 20),
    'core': ((12.8, 12.6, 1.8), (6., 8., 1.8), 17), 'cabin': ((12.8, -4.4, 1.8), (4., -11., 1.), 17), 'charts': ((12.6, -16., 1.8), (5., -23., 1.), 17), 'gallery': ((3., -20., L1+1.7), (18., 2., L1+2.), 18)}.items()}

if __name__ == '__main__':
    b.run('cockpit', 'The cockpit of the LONG PATIENCE', draw)
