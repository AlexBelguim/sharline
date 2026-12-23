"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/tail.py -- [--shots <folder> [name ...]]

The tail of the LONG PATIENCE: the three drives she needed because she could not fold, and the room that fed them.
She came down on it. The belly under the drives is gone and their bells lie half in the earth: the middle one has lost its
head, so whoever walks up into the bell comes through its throat into the drive room. Two rows of fuel tanks stand there,
one of them burst, a catwalk each side, a pipe trench down the middle, and at the fore end, up a stair, the control
gallery with the main breaker. The fuel that is left still shines a little.

Frame: metres, x toward the nose from 36 m aft of nothing much (the cowl's ragged edge is near 6), y to port, z up from
the drive room's deck. Bells 24 to 40, their bulkhead at 48, the tear at 104.4."""
import sys
from math import asin, atan2, cos, pi, sin
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import hub_wreck as w
import cryo_block as b
import hub as h
from cryo_block import TILT, X, Y, Z, nz
from hub import C, ShipPen, fk
from mathutils import Vector

rnd = w.rnd
h.BASE, h.LEN = 27., 104.4
AFT, END = 48., 104.4
CZ, SIDE = 1.6, 12.3                                    # the drives' axis over the deck, and how far apart they stand
MEZZ, GAL, CAT = 87.6, 4.2, (7., 9.2)                   # the control gallery's aft edge, its height, the catwalks
TRENCH = (64., 84., -1.2, 1.2, -2.1)
TANKS = [(66.5, 13.6, 0), (77.5, 13.6, 1), (66.5, -13.6, 0), (77.5, -13.6, 0)]      # x, y, burst
TR = 3.7
FUEL = (.30, .72, 1.)
C.update(fk.hexes(foam='c9a368', heat='6a5a78', heatb='8c6a4a', bell='4b4a5c'))
h.stripped = lambda x: .55
h.HATCHES, h.WELLS = [], []
h.low_torn = lambda x, a: x < 44+3*nz(a*2, 8.)
h.torn = lambda x, a: x < 9+7*nz(a*1.7, 3.)+4*nz(a*6, 9.) or ((x-79)/6.5)**2+((a-.95)/.30)**2+.55*nz(x*.2, a*4, 2.) < 1


def roof(x, y, inside=.9):
    """How high the hull's inside stands over the deck here."""
    best = 0.
    for i in range(61):
        p = h.hull(x, pi*i/60, True, inside)
        if abs(p.y-y) < .9:
            best = max(best, p.z)
    return best


def prints():
    p = fk.Prints()
    h.shared_prints(p)
    p.new('map', 420, 300, 'sky').disc(.36, .52, .36, 'olive').disc(.62, .44, .22, 'sand').line(.05, .3, .95, .62, .012, 'blue').rect(.05, .06, .4, .05, 'dark')
    p.new('mark', 260, 260, 'teal').disc(.5, .56, .26, 'cream').rect(.08, .30, .84, .05, 'cream').rect(.22, .20, .56, .035, 'cream')
    p.new('chalk0', 240, 60, 'kick').text('CUT HERE', .04, .25, .55, 'white', .92)
    for n, t, u, c in (('room', 'DRIVE ROOM', 'TWO HUNDRED YEARS OF THIS NOISE', 'ink'), ('control', 'CONTROL', 'HANDS OFF UNLESS THEY ARE YOURS', 'ink'), ('fuel', 'FUEL', 'IF IT SHINES DO NOT TOUCH IT', 'orange'), ('gear', 'SWITCHGEAR', 'ONE HAND IN YOUR POCKET', 'amber')):
        ink = 'dark' if c == 'amber' else 'cream'
        p.new('q_'+n, 420, 90, c).text(t, .05, .42, .44, ink).text(u, .05, .13, .17, ink if c != 'ink' else 'amber', .9)
    q = p.new('q_breaker', 520, 150, 'amber').text('MAIN BREAKER', .05, .55, .30, 'dark', .9).text('ALL THREE. THEN RUN THE HORN', .05, .28, .12, 'dark', .9)
    q.rect(0, 0, 1, .12, 'dark')
    for i in range(3):
        p.new(f'q_n{i+1}', 120, 160, 'cream').text(str(i+1), .22, .16, .68, 'orange')
    return p


def ring(m, c, rows, tint, mat='worn', n=24, skip=lambda i, j: False, role='Machinery', wall=.16, dark=1.):
    """A shell of plates turned round the ship's length: rows of (x, radius), `wall` thick, solid plate by plate."""
    c = Vector(c)
    at = lambda x, r, i: Vector((x, c.y+r*cos(2*pi*i/n), c.z+r*sin(2*pi*i/n)))
    for j, ((x0, r0, *t0), (x1, r1, *t1)) in enumerate(zip(rows, rows[1:])):
        t = (t0 or [tint])[0]
        for i in range(n):
            if skip(i, j):
                continue
            q = [at(x0, r0, i), at(x1, r1, i), at(x1, r1, i+1), at(x0, r0, i+1)]
            s = [at(x0, r0-wall, i), at(x1, r1-wall, i), at(x1, r1-wall, i+1), at(x0, r0-wall, i+1)]
            mid = sum(q, Vector())/4
            o = mid-Vector((mid.x, c.y, c.z))
            k = dark*(.86+.22*nz(i*.8, j*1.3, c.y))
            m.n += 1
            m.face(q, o, mat, t, X, k=k)
            m.face(s, -o, 'metal' if mat == 'metal' else 'worn', 'heat' if j % 2 else 'bell', X, k=.62*k)
            for e, f, d in ((0, 1, -1), (3, 2, 1)):                               # the edge toward a plate that is gone
                if skip((i+d) % n, j):
                    m.face([q[e], q[f], s[f], s[e]], (q[e]+q[f])/2-mid, 'metal', 'soot', X)
            if j == 0:
                m.face([q[0], q[3], s[3], s[0]], X*(x0-x1), 'metal', 'plumb', Y)
            if j == len(rows)-2:
                m.face([q[1], q[2], s[2], s[1]], X*(x1-x0), 'metal', 'plumb', Y)
            if role and i % 2 == 0:                                              # two plates to a solid
                q2 = [q[0], q[1], at(x1, r1, i+2), at(x0, r0, i+2)]
                g = sum(q2, Vector())/4
                u = ((q2[1]+q2[2])/2-(q2[0]+q2[3])/2).normalized()
                v = (q2[3]-q2[0]).normalized()
                if u.cross(v).dot(o) < 0:
                    v = -v
                lu, lv = ((q2[1]+q2[2])/2-(q2[0]+q2[3])/2).length/2, max((q2[3]-q2[0]).length, (q2[2]-q2[1]).length)/2
                m.solid_in(role, (-lu, -lv, -wall-.02), (lu, lv, .05), g, u, v)


def hoop(m, x, c, r, wide, tall, tint, n=24, skip=lambda i: False):
    """A square band round a drive."""
    at = lambda i: Vector((x, c[1]+r*cos(2*pi*i/n), c[2]+r*sin(2*pi*i/n)))
    for i in range(n):
        if not skip(i):
            p, q = at(i), at(i+1)
            m.bar(p, q, wide, tall, tint, 'metal', up=(p+q)/2-Vector((x, c[1], c[2])), r=.02, ends=False)


BELL = [(24., 5.2, 'bell'), (25., 5.12, 'heatb'), (27.5, 4.78, 'heat'), (30.5, 4.25, 'bell'), (33.5, 3.55, 'heat'), (36.5, 2.72, 'heatb'), (39., 2.0, 'heatb'), (40.4, 1.80, 'copper')]


def drives(pens):
    for k, y in enumerate((SIDE, 0., -SIDE)):
        c = (0., y, CZ)
        m = pens(f'bell_{k+1}')
        gone = [lambda i, j: False, lambda i, j: False, lambda i, j: j < 5 and 1.9 < i-j*.35 < 7.-j*.8][k]
        ring(m, c, BELL, 'bell', 'worn', skip=gone, role='Hull')
        for x, r in ((24.2, 5.24), (27.5, 4.86), (30.5, 4.33), (33.5, 3.63), (36.5, 2.80)):
            j = max(i for i, q in enumerate(BELL) if q[0] <= x+.01)
            hoop(m, x, c, r, .22, .20, 'plumb', skip=lambda i, j=j: gone(i, min(j, 4)) or gone(i, max(j-1, 0)))
        for i in range(48):                                                       # the cooling pipes down its outside
            a = 2*pi*(i+.5)/48
            for (x0, r0, _), (x1, r1, _) in zip(BELL[1:-1], BELL[2:]):
                j = BELL.index((x0, r0, _)) if (x0, r0, _) in BELL else next(n for n, q in enumerate(BELL) if q[0] == x0)
                if gone(i//2, j) or rnd.random() < .05:
                    continue
                p, q = [Vector((x, y+(r+.05)*cos(a), CZ+(r+.05)*sin(a))) for x, r in ((x0, r0), (x1, r1))]
                m.bar(p, q, .10, .09, 'copper' if i % 6 == 0 else 'steel', 'metal', up=(p-Vector((p.x, y, CZ))), ends=False)
        if k == 2:                                                                # what the ground tore out of it hangs on
            for i in range(9):
                a = 2*pi*(2+i*.6)/24
                p = Vector((25+i*1.1, y+4.7*cos(a), CZ+4.7*sin(a)))
                m.bar(p, p+Vector((rnd.uniform(-1.6, .4), rnd.uniform(.4, 1.6), rnd.uniform(-1., .8))), .3, .05, 'bell', 'worn')
        ring(m, c, [(40.4, 1.80, 'copper'), (41.2, 1.95, 'orange'), (AFT+(.35 if k == 1 else 4.), 1.95, 'orange')], 'orange', 'worn', role='Hull')
        for x in (41.4, 43.4, 45.4, 47.4):
            hoop(m, x, c, 2.05, .30, .26, 'brass' if x < 42 else 'plumb')
        ring(m, c, [(40.2, 2.55, 'copper'), (40.7, 2.75, 'copper'), (41.3, 2.55, 'copper')], 'copper', 'metal', role=None, wall=.5)     # the ring that fed the throat
        for s in (-1, 1):                                                         # what swings it, and the frame it hangs in
            m.bar((47.6, y+s*3.9, CZ+3.6), (34.5, y+s*2.7, CZ+2.4), .34, .34, 'orange', 'worn', r=.05)
            m.tube((39.8, y+s*3.2, CZ+2.9), (35., y+s*2.75, CZ+2.45), .11, 'chrome', 'metal', 12)
            m.bar((47.8, y+s*4.2, CZ-3.4), (41., y+s*2.2, CZ-1.5), .3, .4, 'plumb', 'worn', r=.04)
            m.pipe([(47.8, y+s*2.8, CZ+1.8), (44.4, y+s*2.9, CZ+1.7), (42.2, y+s*3.0, CZ+.9), (40.8, y+s*2.6, CZ+.3)], .20, 'bone', 'worn', 12)
        m.print(f'q_n{k+1}', (47.75, y+3.6, CZ+4.4), -Y, Z, 1.5)
    m = pens('way_in')                                                            # the salvagers' boards, up the throat
    m.solid('Deck', (37.4, -.95, -.4), (AFT+.5, .95, .14))
    for i in range(4):
        x0 = 37.4+i*2.75
        for s in (-.62, .0, .62):
            m.box((x0+rnd.uniform(-.1, .1), s-.29, .06), (x0+2.72, s+.29, .14), 'wood', 'wood', .012)
    m.solid('Stair', (33.6, -.95, -1.2), (37.4, .95, .14), 'PosX', .3)
    for s in (-.62, .0, .62):
        m.bar((33.6, s, -1.10), (37.5, s, .10), .56, .08, 'wood', 'wood')
    for i in range(6):
        m.bar((34+i*.62, -.9, -.90+i*.19), (34+i*.62, .9, -.90+i*.19), .07, .06, 'brown', 'wood')
    h.crate(m, 45.6, 1.15, 90, .8, .5, .4, 'olive', .14)
    m.light((44., 0., 2.6), 'service', 8.)
    m.strip((42., -1.2, 2.95), (46., -1.2, 2.95), .06, Vector((0, .6, -.8)), 'glow', (1., .5, .22))


def cap(m, x, n, holes, tint, thick=.4, stop=99.):
    """A bulkhead across her: columns two metres wide up to the hull and down to the belly, doors cut at `holes` (y0, y1, z0, z1)."""
    s = 1 if n.x > 0 else -1
    for i in range(-12, 12):
        y0, y1 = i*2., i*2.+2
        top = max(roof(x, y0+1), 0)
        if top < 1.2:
            continue
        cuts = [q for q in holes if q[0] < y1-.05 and q[1] > y0+.05]
        z = -5. if abs(y0+1) < 17 else -2.
        spans = []
        for q in sorted(cuts, key=lambda q: q[2]):
            spans.append((z, q[2]))
            z = q[3]
        spans.append((z, top))
        for a, c in spans:
            if c-a < .1:
                continue
            m.solid('Bulkhead', (min(x, x-s*thick), y0, a), (max(x, x-s*thick), y1, c))
            m.box((min(x-s*.03, x-s*thick), y0, a), (max(x-s*.03, x-s*thick), y1, c), 'char', 'paint', 0.)
            for lo, hi, t in ((-5., 0., None), (0., 1.3, tint), (1.3, 3.4, 'bone'), (3.4, 4.2, 'plumb'), (4.2, 6.6, 'cream2'), (6.6, 12., 'bone')):
                p, q = max(a, lo), min(c, hi)
                if t is None or q-p < .25 or rnd.random() < .10:
                    continue
                m.pan((x-s*.03, y0+1, (p+q)/2), Z.cross(n), Z, 1.96, q-p-.04, t, 'worn', .06, .08, k=rnd.uniform(.82, 1.02))
        if i % 2 == 0 and not any(q[0]-.2 < y0 < q[1]+.2 for q in holes):
            m.bar((x+s*.10, y0, 0), (x+s*.10, y0, top), .26, .30, 'orange' if i % 4 == 0 else 'plumb', 'worn', up=X, r=.03)


def structure(pens):
    m = pens('deck')
    x = AFT-.4
    while x < END-.1:
        x1 = min(x+4., END)
        e = min(b.half(x+.1, .3), b.half(x1-.1, .3))+.5
        tr = [(TRENCH[0], TRENCH[1], TRENCH[2], TRENCH[3])] if x < TRENCH[1] and x1 > TRENCH[0] else []
        h.slab(m, (x, x1), (-e, e), 0., tr, under='')
        x = x1
    x0, x1, y0, y1, bot = TRENCH
    m = pens('trench')
    m.block('Deck', (x0-.3, y0-.3, bot-.3), (x1+.3, y1+.3, bot), 'kick', 'worn', .01)
    for lo, hi in (((x0-.3, y0-.3, bot), (x1+.3, y0, -.02)), ((x0-.3, y1, bot), (x1+.3, y1+.3, -.02)), ((x0-.3, y0, bot), (x0, y1, -.02)), ((x1, y0, bot), (x1+.3, y1, -.02))):
        m.block('Deck', lo, hi, 'plumb', 'worn', 0.)
    m.solid('Stair', (x0, y0, bot-.2), (x0+3.2, y1, 0), 'NegX', .3)
    m.solid('Stair', (x1-3.2, y0, bot-.2), (x1, y1, 0), 'PosX', .3)
    for i in range(10):
        for a in (x0+i*.32, x1-(i+1)*.32):
            m.box((a, y0+.02, bot), (a+.31, y1-.02, -(i+.5)*.21), 'steel', 'metal', .01)
    for i in range(3):
        for s in (-1, 1):
            m.tube((x0+3.3, s*1.02, bot+.3+i*.42), (x1-3.3, s*1.02, bot+.3+i*.42), .14, ('orange', 'bone', 'copper')[i], 'worn', 10)
    for x in (70.2, 73.2, 79.):                                                   # what is left of its cover
        m.solid('Deck', (x, y0-.1, -.06), (x+1.4, y1+.1, .02))
        for k in range(10):
            m.bar((x+.07+k*.14, y0-.1, -.02), (x+.07+k*.14, y1+.1, -.02), .03, .07, 'steel', 'metal')
        for y in (y0, 0, y1):
            m.bar((x, y, -.03), (x+1.4, y, -.03), .05, .06, 'steel', 'metal')
    m.holds('toolbox', (76.4, .7, bot+.02)), m.loose((72.4, .3, bot+.03)), m.loose((78., -.4, bot+.03))
    with m.at((76.4, .75, bot)):
        m.box((-.3, -.14, 0), (.3, .14, .26), 'red', 'worn', .02)
        m.bar((-.18, 0, .31), (.18, 0, .31), .03, .03, 'steel', 'metal')
    m = pens('bulkheads')
    cap(m, AFT, X, [(-2., 2., 0., 4.)], 'orange')
    for y0, y1, z0, z1 in ((-2., -1.95, 0., 4.), (1.95, 2., 0., 4.)):
        m.box((AFT-.4, y0, z0), (AFT, y1, z1), 'char', 'paint', 0.)
    for i in range(24):                                                           # the torn collar where the head came off
        a = 2*pi*i/24
        p = Vector((AFT+.35, 1.9*cos(a), CZ+1.9*sin(a)))
        if p.z > .3:
            m.bar(p, p+Vector((rnd.uniform(.2, .9), cos(a)*rnd.uniform(-.1, .5), sin(a)*rnd.uniform(-.1, .5))), .34, .05, 'orange', 'worn', up=(p-Vector((p.x, 0, CZ))))
    m.box((AFT-.02, -2., CZ+1.95), (AFT+.04, 2., 4.), 'plumb', 'worn', 0.)
    cap(m, END, -X, [(-2., 2., 0., 3.), (12., 14., GAL, GAL+2.4), (-14., -12., GAL, GAL+2.4)], 'teal')
    m.print('q_room', (END-.12, 0, 3.5), -Y, Z, 3.4)
    m = pens('gallery')
    x = MEZZ
    while x < END-.1:
        x1 = min(x+4.2, END)
        e = min(b.half(x+.1, GAL), b.half(x1-.1, GAL))+.4
        h.slab(m, (x, x1), (-e, e), GAL)
        x = x1
    for s in (-1, 1):
        y = sorted((s*CAT[0], s*CAT[1]))
        m.solid('Deck', (AFT, y[0], GAL-.14), (MEZZ, y[1], GAL))
        k = AFT
        while k < MEZZ-.01:                                                       # gratings, one lost here and there
            m.box((k+.02, y[0], GAL-.05), (min(k+1.2, MEZZ)-.02, y[1], GAL), 'steel' if rnd.random() < .85 else 'rust', 'deck', 0.)
            m.bar((k, y[0], GAL-.16), (k, y[1], GAL-.16), .12, .24, 'plumb', 'worn')
            if int((k-AFT)/1.2) % 5 == 2:
                m.bar((k, s*CAT[1]-s*.1, GAL-.2), (k, s*CAT[1]-s*.1, roof(k, s*CAT[1])), .07, .07, 'plumb', 'metal')
            k += 1.2
        for q in y:
            m.bar((AFT, q, GAL-.14), (MEZZ, q, GAL-.14), .14, .30, 'orange', 'worn', r=.02)
        h.rail(m, (AFT+.1, s*(CAT[0]+.06)), (MEZZ, s*(CAT[0]+.06)), GAL, [(62.8-AFT, 65.2-AFT)], .06)
        h.rail(m, (AFT+.1, s*(CAT[1]-.06)), (MEZZ, s*(CAT[1]-.06)), GAL, (), .06)
        h.rail(m, (MEZZ+.06, s*(CAT[1])), (MEZZ+.06, s*(b.half(MEZZ, GAL)-.6)), GAL, (), .06)
        h.stair(m, (MEZZ-6.6, MEZZ), (min(s*4.3, s*6.3), max(s*4.3, s*6.3)), 0., GAL, 'PosX', 'orange')
        for i in range(3):
            h.column(m, MEZZ+1.+i*5.6, s*4.6, 0, GAL-.4, .7)
    h.rail(m, (MEZZ+.06, -4.2), (MEZZ+.06, 4.2), GAL, (), .06)
    m.solid('Deck', (63., -CAT[0], GAL-.14), (65., CAT[0], GAL))                  # the bridge
    for i in range(12):
        y = -CAT[0]+i*CAT[0]/6
        m.box((63., y+.02, GAL-.05), (65., y+CAT[0]/6-.02, GAL), 'steel', 'deck', 0.)
    for x in (63.06, 64.94):
        m.bar((x, -CAT[0], GAL-.16), (x, CAT[0], GAL-.16), .14, .32, 'orange', 'worn', r=.02)
        h.rail(m, (x, -CAT[0]), (x, CAT[0]), GAL, (), .06)


def engine(m, y, k):
    """What stands on the room's side of a drive: its chamber's end, two pumps, a tangle of plumbing up to the tanks."""
    s = 1 if y > 0 else -1
    c = Vector((52., y, CZ))
    m.lathe(c, [(0, 2.35, 'brass', 'metal'), (.35, 2.35, 'brass', 'metal'), (.36, 2.0), (.9, 1.75), (1.4, 1.2), (1.6, .5), (1.62, 0)], 'orange', 'worn', 26, X)
    m.solid('Machinery', (52., y-1.9, -.1), (53.4, y+1.9, CZ+1.8))
    for i in range(16):
        a = 2*pi*i/16
        p = c+Vector((.34, 2.16*cos(a), 2.16*sin(a)))
        m.tube(p, p+X*.14, .10, 'steel', 'metal', 6)
    for x in (49.4, 51.2):                                                        # its cradle
        m.block('Machinery', (x-.3, y-2.4, 0), (x+.3, y+2.4, .75), 'plumb', 'worn', .04)
        for q in (-1, 1):
            m.bar((x, y+q*2.25, .6), (x, y+q*2.1, CZ+.9), .5, .3, 'plumb', 'worn', r=.03)
    for q in (-1, 1):                                                             # the pumps
        px, py = 55.6, y+q*2.0
        if abs(py) > 14.9:
            py = s*14.5
        m.solid('Machinery', (px-.85, py-.85, 0), (px+.85, py+.85, 3.2))
        m.lathe((px, py, 0), [(0, 1.05, 'plumb'), (.25, 1.0, 'plumb'), (.28, .7), (.9, .8), (1.3, 1.02, 'copper', 'metal'), (1.7, 1.02, 'copper', 'metal'), (2.0, .72), (2.7, .62), (2.75, .8, 'brass', 'metal'), (2.95, .8, 'brass', 'metal'), (3.2, .3), (3.25, 0)], 'cream2', 'worn', 20)
        for i in range(8):
            a = 2*pi*i/8
            m.tube((px+.72*cos(a), py+.72*sin(a), 2.95), (px+.72*cos(a), py+.72*sin(a), 3.05), .06, 'steel', 'metal', 6)
        m.pipe([(px-.7, py, 1.5), (px-1.5, py, 1.5), (54., y+q*1.4, CZ+.5), (53.2, y+q*1.2, CZ+.4)], .26, 'copper', 'metal', 12)
        m.pipe([(px, py, 3.2), (px, py, 5.0), (px+2., py, 5.6), (60.5, py, 5.6), (62.6, s*13.6, 5.2)], .24, 'bone' if q > 0 else 'orange', 'worn', 12)
        m.lathe((58.2, py, 5.6), [(-.14, .42), (.14, .42)], 'plumb', 'metal', 14, X)
    m.pipe([(53.2, y, CZ+.9), (54.2, y, CZ+1.8), (54.2, y, 5.3), (49., y, 5.7), (AFT, y, 5.7)], .17, 'steel', 'metal', 10)
    m.lathe((54.2, y, 4.2), [(0, .42, 'red'), (.06, .44, 'red'), (.10, .36, 'red')], 'red', 'worn', 16, X)
    m.print(f'q_n{k}', (AFT+.10, y+s*4.6 if abs(y+s*4.6) < 16.5 else y-s*4.6, 2.35), Y, Z, 1.1)


def tank(m, x, y, burst):
    c = Vector((x, y, 4.3))
    n, k = 24, 12
    at = lambda i, j, r=TR: c+Vector((cos(2*pi*i/n)*sin(pi*j/k)*r, sin(2*pi*i/n)*sin(pi*j/k)*r, cos(pi*j/k)*r))
    gone = lambda i, j: burst and ((i-13)/6.2)**2+((j-4.2)/3.6)**2+.5*nz(i*.6, j*.7, 5.) < 1
    for j in range(k):
        for i in range(n):
            q = [at(i, j), at(i+1, j), at(i+1, j+1), at(i, j+1)]
            q = q[1:] if j == 0 else q[:3] if j == k-1 else q
            mid = sum(q, Vector())/len(q)
            o = (mid-c).normalized()
            if gone(i, j):
                if not all(gone(i+a, j+e) for a, e in ((1, 0), (-1, 0), (0, 1), (0, -1))) and len(q) == 4:
                    lift = rnd.uniform(.5, 1.7)                                  # peeled outward
                    t = [q[0], q[1], (q[1]+q[2])/2+o*lift, (q[0]+q[3])/2+o*lift*.7]
                    for f in ((0, 1, 2), (0, 2, 3)):
                        m.face([t[a] for a in f], o, 'worn', 'cream2', k=.5), m.face([t[a] for a in f], -o, 'metal', 'heat')
                continue
            t = 'orange' if j == 6 or (j == 5 and i % 3 == 0) else 'cream2' if (i//3+j//3) % 4 else 'bone'
            scorch = .45 if burst and any(gone(i+a, j+e) for a in (-2, -1, 1, 2) for e in (-1, 0, 1)) else 1.
            m.n += 1
            m.face(q, o, 'worn', t, Z.cross(o), k=scorch*(.9+.14*nz(i*.7, j*.7, x)))
            if burst:
                m.face([p-o*.10 for p in q], -o, 'metal', 'heat', k=.6)
    r = TR*.72
    if burst:                                                                     # a bowl one can climb into, open toward the aisle
        for a in range(12):
            t = 2*pi*(a+.5)/12
            if gone(int(24*(a+.5)/12), 5):
                continue
            u = Vector((-sin(t), cos(t), 0))
            m.solid_in('Machinery', (-1.05, -.2, -3.0), (1.05, .15, 3.2), c+Vector((cos(t), sin(t), 0))*(TR-.2), u, Z.cross(u))
        m.solid('Machinery', (x-r, y-r, .2), (x+r, y+r, 1.6))
        m.box((x-r, y-r, 1.52), (x+r, y+r, 1.6), 'heat', 'worn', .02)
        m.splat((x, y, 1.62), X, Y, 2.3, FUEL, 'glow', 17, 3., k=.55, jag=.4)
        m.light((x, y, 2.6), 'fuel', 9.)
        m.loose((x-1., y+.6, 1.66)), m.lies('open_part', (x+1.2, y-.4, 1.66))
    else:
        m.solid('Machinery', (x-r, y-r, 4.3-r), (x+r, y+r, 4.3+r))
        m.solid('Machinery', (x-TR*.92, y-TR*.38, 3.0), (x+TR*.92, y+TR*.38, 5.6))
        m.solid('Machinery', (x-TR*.38, y-TR*.92, 3.0), (x+TR*.38, y+TR*.92, 5.6))
    for a in range(8):                                                            # its legs
        t = 2*pi*(a+.5)/8
        p = Vector((x+3.1*cos(t), y+3.1*sin(t), 0))
        q = c+Vector((cos(t)*TR*.80, sin(t)*TR*.80, -TR*.58))
        m.bar(p, q, .24, .24, 'plumb', 'worn', r=.03)
        m.solid('Rib', (p.x-.15, p.y-.15, 0), (p.x+.15, p.y+.15, 2.1))
        m.box((p.x-.26, p.y-.26, 0), (p.x+.26, p.y+.26, .10), 'kick', 'worn', .02)
        t1 = 2*pi*(a+1.5)/8
        m.bar(p+Z*.4, Vector((x+3.0*cos(t1), y+3.0*sin(t1), 1.7)), .05, .05, 'steel', 'metal')
    s = 1 if y > 0 else -1
    g = c+Vector((-1.6, -s*TR*.89, 0))                                            # its sight glass: how much is left
    lo, hi = g-Z*1.5, g+Z*1.5
    m.box((g.x-.16, min(g.y-s*.22, g.y+s*.3), lo.z-.1), (g.x+.16, max(g.y-s*.22, g.y+s*.3), hi.z+.1), 'plumb', 'worn', .03)
    f = 0. if burst else rnd.uniform(.12, .5)
    if f:
        m.box((g.x-.07, g.y-s*.25-.02, lo.z), (g.x+.07, g.y-s*.25+.02, lo.z+3*f), FUEL, 'glow', .01)
        m.light((g.x, g.y-s*1.0, lo.z+1.), 'fuel', 7.)
    m.box((g.x-.07, g.y-s*.24-.02, lo.z+3*f), (g.x+.07, g.y-s*.24+.02, hi.z), 'black', 'water', .01)
    m.print('q_fuel', (x, y-s*(TR+.02), 5.65), X*s, Z, 2.0)


def machinery(pens):
    for k, y in ((1, SIDE), (3, -SIDE)):
        engine(pens(f'engine_{k}'), y, k)
    for i, t in enumerate(TANKS):
        tank(pens(f'tank_{i}'), *t)
    m = pens('head')                                                              # the middle drive's head, where it rolled to
    c = Vector((55.6, -2.9, 1.35))
    ax = Vector((.45, .25, .86)).normalized()
    m.lathe(c-ax*.9, [(0, 2.1, 'copper', 'metal'), (.30, 2.35, 'brass', 'metal'), (.55, 2.35, 'brass', 'metal'), (.56, 2.0), (1.1, 1.75), (1.6, 1.2), (1.8, .5), (1.82, 0)], 'orange', 'worn', 26, ax)
    m.solid('Machinery', (c.x-1.7, c.y-1.7, 0), (c.x+1.7, c.y+1.7, 1.7))
    for i in range(16):
        a = 2*pi*i/16
        q = ax.to_track_quat('Z', 'Y')
        p = c-ax*.36+q @ Vector((2.18*cos(a), 2.18*sin(a), 0))
        m.tube(p, p+ax*(.14 if i % 3 else .7), .10, 'steel', 'metal', 6)
    m = pens('machines')
    for x, y, t in ((68.4, 4.2, 'mint'), (72.8, 4.2, 'orange'), (77.2, 4.2, 'mint'), (68.4, -4.2, 'orange'), (72.8, -4.2, 'mint'), (77.2, -4.2, 'teal')):
        s = 1 if y > 0 else -1                                                    # circulators either side of the trench
        m.block('Machinery', (x-1.5, y-.8, 0), (x+1.5, y+.8, .35), 'plumb', 'worn', .04)
        m.solid('Machinery', (x-1.35, y-.7, .35), (x+1.35, y+.7, 1.75))
        m.lathe((x-1.35, y, 1.05), [(0, .5, 'plumb'), (.1, .62, 'plumb'), (.3, .68), (1.5, .68), (1.6, .55, 'plumb'), (1.7, .30, 'steel', 'metal'), (1.95, .30, 'steel', 'metal'), (2.0, .72, 'copper', 'metal'), (2.5, .72, 'copper', 'metal'), (2.6, .4, 'copper', 'metal'), (2.7, 0)], t, 'worn', 20, X)
        for i in range(9):
            m.box((x-1.0+i*.12, y-.70, .55), (x-.96+i*.12, y+.70, 1.76), 'kick', 'worn', 0.)
        m.pipe([(x+.95, y, 1.7), (x+.95, y, 3.1), (x+.95, y+s*2.2, 3.4), (x+.95, y+s*5.4, 3.0)], .15, 'bone', 'worn', 10)
        m.pipe([(x+.95, y-s*.6, .9), (x+.95, y-s*1.9, .9), (x+.95, y-s*2.6, .2), (x+.95, y-s*2.9, -.5)], .12, 'copper', 'metal', 10)
        m.box((x-1.2, y-s*.74-.04, .8), (x-.5, y-s*.74+.04, 1.3), 'ink', 'worn', .02)
        m.holds('cabinet', (x-.85, y-s*.80, .9))
    for s in (-1, 1):                                                             # along the hull: stores, tools, gas
        with m.at((0, 0, 0)):
            for x in (60.6, 72., 83.):
                y = s*18.2
                with m.at((x, y, 0), 0 if s > 0 else 180):
                    h.shelves(m, -1.2, 0, 2.2, 2.2, .75, 'plumb', 'shelf')
                    b.cabinet(m, 1.0, 0, 0)
            for i in range(6):
                x, y = 84.6+(i % 3)*.42, s*(9.9+(i//3)*.42)
                m.lathe((x, y, 0), [(0, .18), (1.15, .18), (1.32, .07), (1.48, .07)], ('orange', 'mint', 'bone')[i % 3], 'worn', 12)
            m.solid('Machinery', (84.4, min(s*9.7, s*10.5), 0), (85.7, max(s*9.7, s*10.5), 1.4))
    h.drum(m, 59.4, 3.6, .8, .9, 'orange', 24)
    h.drum(m, 61.4, 5.0, .7, .8, 'copper', -40)
    for x, y, a, t, o in ((50.4, 3.6, 12, 'olive', True), (51.6, 5.0, -24, 'orange', False), (50.2, -4.6, 80, 'steel', False), (60.4, -5.2, 30, 'olive', False), (85.8, 1.8, 6, 'orange', True), (86.2, -2.6, 64, 'steel', False), (59.6, 18., 0, 'olive', False)):
        h.crate(m, x, y, a, tint=t, open_=o)
    for x, y, a in ((58.4, 6.0, 150), (62.6, -2.2, 30), (86.4, 8.4, 200), (81., -8., 100)):
        b.lamp(m, x, y, a, 2.)


def control(pens):
    m = pens('switchgear')                                                        # under the gallery
    for j, y in enumerate((-13., -8.6, 8.6, 13.)):
        for i in range(9):
            x = 90.+i*1.25
            s = 1 if j < 2 else -1
            op = (i*3+j*5) % 7 == 1
            m.solid('Machinery', (x-.6, y-.45, 0), (x+.6, y+.45, 2.3))
            m.box((x-.61, y-.45, 0), (x+.61, y+.45, .14), 'kick', 'worn', .01)
            m.box((x-.60, y-.44, .14), (x+.60, y+.44, 2.3), 'mint' if (i+j) % 4 else 'cream2', 'worn', .02)
            f = y+s*.45
            m.pan((x, y-s*.44, 1.0), X*s, Z, 1.0, 1.3, 'kick', 'worn', .02, .03)
            for q in range(6):                                                    # its back breathes
                m.bar((x-.4, y-s*.47, 1.75+q*.07), (x+.4, y-s*.47, 1.75+q*.07), .03, .03, 'plumb', 'metal')
            m.splat((x+rnd.uniform(-.3, .3), y-s*.465, .5), X*s, Z, .3, 'soot', 'paint', 13, i, stretch=.6)
            if op:                                                                # gutted: the door off, copper gone
                m.box((x-.52, min(f, f-s*.02), .25), (x+.52, max(f, f-s*.02)+.004, 2.15), 'black', 'paint', 0.)
                for q in range(4):
                    b.cable(m, [(x-.4+q*.25, f, 1.9-q*.2), (x-.35+q*.25, f+s*.25, 1.5-q*.2), (x-.3+q*.22, f+s*.3, .7)], .02, ('orange', 'copper', 'rubber', 'red')[q])
                m.holds('cabinet', (x, f+s*.05, .9))
            else:
                m.pan((x, f, 1.2), X*(-1 if s > 0 else 1), Z, 1.08, 1.96, 'mint' if (i+j) % 4 else 'cream2', 'worn', .03, .03)
                m.bar((x+.38, f+s*.06, 1.0), (x+.38, f+s*.06, 1.35), .04, .05, 'steel', 'metal')
                for q in range(3):
                    m.tube((x-.3+q*.22, f+s*.02, 1.85), (x-.3+q*.22, f+s*.06, 1.85), .05, ('red', 'amber', 'plumb')[q], 'paint', 8)
        m.box((90.-.6, y-.2, 2.5), (90.+8*1.25+.6, y+.2, 2.8), 'copper', 'metal', .02)
    for s in (-1, 1):
        m.print('q_gear', (MEZZ-.02, s*10.6, GAL-.22), -Y, Z, 1.8)
        h.lockers(m, 91.4, s*16.6-.2, 5, 'orange')
        m.light((95., s*10.8, 3.2), 'service', 9.)
        m.strip((92., s*10.8, 3.74), (98., s*10.8, 3.74), .08, -Z, 'glow', (1., .5, .22))
    m = pens('control')
    with m.at((0, 0, GAL)):                                                       # the cabin over the room
        x0, x1, y0, y1, t = 91., 103., -8., 8., 3.0
        h.wall(m, 'y', (y0, y1), (x0-.12, x0+.12), (0, t), [(-7.4, -2.8, .95, 2.6), (-1.0, 1.0, 0, 2.4), (2.8, 7.4, .95, 2.6)], 'orange', 'ab', 'cream2')
        for q in (-7.4, 2.8):
            h.shards(m, 'y', q, q+4.6, x0, .95, 2.6)
        for y in (y0, y1):
            h.wall(m, 'x', (x0, x1+1.), (y-.12, y+.12), (0, t), [(97., 98.6, 0, 2.3)], 'orange', 'ab', 'cream2')
        m.solid('Deck', (x0-.2, y0-.2, t), (x1+1., y1+.2, t+.2))
        m.box((x0-.3, y0-.3, t), (x1+1.1, y1+.3, t+.2), 'plumb', 'worn', .03)
        for i in range(6):
            m.pan((x0+1.+i*2.1, 0, t-.01), X, -Y, 2.0, 15.6, 'shell', 'worn', .04, .1, k=.85) if i not in (2,) else None
        m.print('q_control', (x0-.18, 0, 2.72), -Y, Z, 1.9)
        for q in (-5.1, 5.1):                                                     # desks under the windows
            for e in (-1.15, 1.15):
                with m.at((x0+1.1, q+e, 0), 90):
                    h.desk(m, 0, 0, 0)
            h.chair(m, x0+2.3, q-1., rnd.uniform(0, 360), 'seat', q > 0)
            h.chair(m, x0+2.5, q+1.2, 180, 'seat')
        for k in range(3):                                                        # the breaker: three knife switches as tall as a man
            y = (k-1)*1.7
            m.block('Machinery', (x1-.3, y-.8, 0), (x1+.4, y+.8, 2.35), 'ink', 'worn', .04)
            m.box((x1-.36, y-.62, .35), (x1-.28, y+.62, 2.15), 'bone', 'worn', .02)
            for q in (-.36, 0, .36):
                for z in (.62, 1.72):
                    m.box((x1-.50, y+q-.07, z-.10), (x1-.34, y+q+.07, z+.10), 'copper', 'metal', .01)
                m.bar((x1-.46, y+q, .62), (x1-1.05, y+q, 1.45), .035, .11, 'copper', 'metal')
            m.bar((x1-1.05, y-.42, 1.45), (x1-1.05, y+.42, 1.45), .07, .07, 'red', 'worn')
            m.bar((x1-1.05, y, 1.45), (x1-1.32, y, 1.80), .06, .06, 'red', 'worn')
            m.ball((x1-1.35, y, 1.84), .09, 'red', 'worn', 10)
        m.print('q_breaker', (x1-.02, 0, 2.66), -Y, Z, 2.0)
        for y in (-6.2, 6.2):
            with m.at((x1-.1, y, 0), -90):
                h.shelves(m, 0, 0, 2.0, 2.2, .6, 'mint', 'cabinet')
        with m.at((97.6, -4.6, 0)):
            m.block('Machinery', (-1.5, -.6, 0), (1.5, .6, .9), 'plumb', 'worn', .04)
            m.print('map', (0, 0, .905), X, Y, 1.6)
            m.holds('drawers', (0, -.62, .6))
        h.sofa(m, 97., 5.8, 2.2, 180, 'seatb')
        for _ in range(16):
            m.sheet('paper', (rnd.uniform(92, 102), rnd.uniform(-7, 7), .016+rnd.random()*.004), X, Y, .2, rnd.random()*6)
        w.rubble(m, 96., 2., 2.4, 24)
        w.panel(m, 95.4, .5, 1.4)
        m.loose((94.6, 1.6, .03)), m.loose((99.6, -2.6, .03)), m.lies('open_part', (97.6, -4.4, .92))
        b.lamp(m, 101., 4.4, 200, 1.8)
        m.light((97., 0., 2.6), 'service', 10.)
        for s in (-1, 1):
            h.lockers(m, 93., s*14.6, 4, 'teal')
            h.crate(m, 100., s*11., s*20, tint='olive')
            m.loose((96., s*12.4, .03))


def clutter(pens, level):
    m = pens('clutter')
    for s in (-1, 1):
        w.grime(m, 100, (AFT+1, END-1), (min(s*2.4, s*16), max(s*2.4, s*16)))
    w.grime(m, 40, (AFT+1, TRENCH[0]-1), (-2, 2)), w.grime(m, 40, (TRENCH[1]+1, END-1), (-2, 2))
    b.boots(m, ((AFT+.6, 0., 58., 1.6), (58., 1.6, 63., 2.6), (63., 2.6, 80., 2.2), (80., 2.2, 86., 0.)))
    for _ in range(46):                                                           # oil, soot and what the tank spat out
        x, y = rnd.uniform(AFT+1, END-1), rnd.uniform(-16, 16)
        if TRENCH[0]-1.6 < x < TRENCH[1]+1.6 and abs(y) < 3.1:
            continue
        m.splat((x, y, .004+rnd.random()*.006), X, Y, rnd.uniform(.4, 1.5), rnd.choice(['soot', 'floorb', 'char', 'mud']), 'deck', 23, rnd.random()*9, k=.7, stretch=rnd.uniform(.3, .9), jag=.6)
    for i in range(9):                                                            # fuel, run downhill to starboard
        x, y = 75.+rnd.gauss(0, 1.4), 9.2-i*.7
        if y > 2.2:
            m.splat((x, y, .014+i*.0008), X, Y, rnd.uniform(.3, .8), FUEL, 'glow', 17, i, k=rnd.uniform(.25, .5), stretch=1.5, jag=.5)
    m.light((75., 6.4, .9), 'fuel', 7.)
    for x, y, r, n in ((79., 9.6, 3., 50), (56., 0., 3., 30), (70., 8., 2.4, 20), (70., -8., 2.4, 20), (92., 0., 3., 26), (60., -14., 2.4, 20)):
        w.rubble(m, x, y, r, n)
    for _ in range(18):
        x, y = rnd.uniform(AFT+2, END-2), rnd.choice([-1, 1])*rnd.uniform(2.6, 9.4)
        w.panel(m, x, y, rnd.uniform(.5, 1.3))
    for i in range(7):                                                            # the hull's own plates under the hole
        w.panel(m, 79+rnd.gauss(0, 2.), 9.+rnd.gauss(0, 1.), rnd.uniform(.8, 1.7))
    for _ in range(40):
        with m.at((rnd.uniform(AFT+1, END-1), rnd.choice([-1, 1])*rnd.uniform(2.4, 15), .05), rnd.uniform(0, 360)):
            m.tube((-.08, 0, 0), (.08, 0, 0), .045, rnd.choice(['steel', 'cream2', 'orange', 'teal', 'copper']), 'worn', 8)
    for _ in range(12):
        m.loose((rnd.uniform(AFT+2, END-4), rnd.choice([-1, 1])*rnd.uniform(2.6, 8.4), .03))
    for s in (-1, 1):
        for _ in range(4):
            m.loose((rnd.uniform(AFT+2, MEZZ-2), s*8.1, GAL+.03))
        x = AFT+.4                                                                # trunks under the roof, a length of them down
        while x < END-3:
            z0, z1 = roof(x, s*4.4)-1.0, roof(x+3.1, s*4.4)-1.0
            if rnd.random() < .86:
                m.tube((x, s*4.4, z0), (x+3.0, s*4.4, z1), .42, 'bone', 'worn', 14)
                m.tube((x, s*5.4, z0-.2), (x+3.1, s*5.4, z1-.2), .16, 'copper', 'metal', 10)
                m.lathe((x, s*4.4, z0), [(-.08, .50), (.08, .50)], 'plumb', 'metal', 14, X)
            else:
                m.tube((x, s*4.4, z0-.1), (x+2.6, s*4.7, 4.9), .42, 'bone', 'worn', 14)
            x += 3.1
    for _ in range(46):
        x, y = rnd.uniform(AFT+1, END-14), rnd.uniform(-6.5, 6.5)
        z = roof(x, y)-.2
        b.hang(level, m, (x, y, z), rnd.uniform(1., max(1.2, z-2.6)), rnd.choice(['rubber', 'orange', 'steel', 'copper']), rnd.uniform(.02, .035), rnd.uniform(-.4, .4))
    # a chain hoist down the middle
    for i in range(12):
        x = 50+i*3.1
        z0, z1 = roof(x, 0)-.5, roof(x+3.1, 0)-.5
        m.bar((x, 0, z0), (x+3.1, 0, z1), .30, .44, 'amber', 'worn', r=.02, ends=False)
    m.block('Machinery', (57.4, -.5, 6.2), (58.8, .5, 7.0), 'amber', 'worn', .05)
    b.hang(level, m, (58.1, 0, 6.2), 3.2, 'steel', .035, 0.)
    level.light(tuple(TILT @ Vector((79., 11., 11.))), 'sky', 26.)


def draw(pens, level):
    h.vault(b.SHEET, pens)
    drives(pens)
    structure(pens)
    machinery(pens)
    control(pens)
    clutter(pens, level)


b.prints, b.protos = prints, lambda: None
h.SUN = dict(way=(-.1, -.35, -1.), energy=5., world=.12)
tilt = lambda v: tuple(TILT @ Vector(v))
h.SHOTS = {n: (tilt(e), tilt(t), f) for n, (e, t, f) in {
    'bells': ((-4., -20., 3.), (32., 0., 2.), 20), 'bell': ((25.5, .8, .6), (41., 0., 1.7), 18), 'throat': ((41., .3, 1.75), (56., -.4, 1.9), 18), 'room': ((49.4, 2.4, 1.9), (76., -.6, 3.4), 16),
    'back': ((86., 1.6, 1.9), (56., 0., 3.0), 17), 'tank': ((71.4, 5.6, 2.2), (78., 13.4, 3.6), 17), 'cat': ((62., 8.1, GAL+1.7), (84., 4., 2.4), 17), 'control': ((92.6, -3.4, GAL+1.7), (102.6, .8, GAL+1.4), 17),
    'over': ((90., .2, GAL+1.7), (60., 0., 2.2), 18), 'gear': ((88.8, -10.9, 1.7), (100., -10.7, 1.5), 18), 'trench': ((65.6, 0., .6), (80., 0., -1.2), 18)}.items()}

if __name__ == '__main__':
    b.run('tail', 'The tail of the LONG PATIENCE', draw)
