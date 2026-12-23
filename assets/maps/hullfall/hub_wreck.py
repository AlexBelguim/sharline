"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/hub_wreck.py -- [--shots <folder> [name ...]]

The hub as she lies: hub.py's concourse with the power out, leaning five degrees to starboard, a year of weather in through
the roof. Everything that was loose has slid down to the low side, a length of the vault has come in, the deck has buckled,
and the shops' back rooms on that side stand in water. Writes hub.blend, hub.glb and hub.ron.

What lights her: the hole in the roof, the salvagers' lamps and fires, and a few emergency strips."""
import random
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import cryo_block as b
import hub as h
from cryo_block import LEAN, TILT, X, Y, Z, nz
from hub import C, L1, L2, LEN, ShipPen, T, fk          # noqa: F401  (LEN is set again below)
from mathutils import Vector
from math import atan2, cos, degrees, hypot, pi, sin

rnd = random.Random(431)
h.rnd = b.rnd = rnd
h.BASE, h.LEN = 262., 116.
LEN = 116.
h.stripped = lambda x: min(max((46-x)/36, .10), 1)
h.lit = lambda x, start: False
h.low_torn = lambda x, a: x < 3.5+4*nz(a*2, 8.)
h.torn = lambda x, a: x < 3.5+5*nz(a*1.7, 3.)+3*nz(a*6, 9.) or ((x-53)/17)**2+((a-1.25)/.44)**2+.55*nz(x*.13, a*3, 4.) < 1
h.LINING = 'worn'
WATER = -1.95
WELL = (82., 92., -11.6, -8.4)                        # the hatch to the store under her, open, with the stair in it
h.HATCHES, h.WELLS = [(87., 9.5)], [WELL]
C.update(fk.hexes(shell='cbbfa8', shellb='a99e8b', floor='a39a8c', floorb='8d8579', bone='c4baa5', moss='56743c', fern='6d9148', iron_='6b6a70'))
POWER = [False]                                       # whether what is drawn now still has any


def _face(self, pts, out, mat, tint, along=None, uv=None, k=1., _was=ShipPen.face):
    if not POWER[0] and mat in ('glow', 'lamp', 'alert'):
        mat, tint = ('sleep', 'white') if ShipPen.wired else ('paint', 'plumb')
    if mat == 'shell':
        mat = 'worn'
    elif mat == 'deck':
        f = lambda p: .72+.34*nz(p[0]*.21, p[1]*.21, 3.)+.16*nz(p[0]*.9, p[1]*.9, 5.)
        k = [a*f(p) for a, p in zip(k, pts)] if isinstance(k, (list, tuple)) else k*.8
    _was(self, pts, out, mat, tint, along, uv, k)


def _light(self, p, kind='warm', reach=12., _was=ShipPen.light):
    if POWER[0] or kind not in ('warm', 'room'):
        _was(self, p, kind, reach)
    elif ShipPen.wired:
        _was(self, p, 'pw_'+kind, reach)


ShipPen.face, ShipPen.light = _face, _light


class alive:
    def __enter__(self): self.was, POWER[0] = POWER[0], True
    def __exit__(self, *_): POWER[0] = self.was


def safe(m, x, y, yaw):
    """A purser's safe with an electric lock: it opens for whoever gives the section its power."""
    with m.at((x, y, 0), yaw):
        m.block('Machinery', (-.55, -.45, 0), (.55, .45, 1.25), 'teal', 'worn', .06)
        m.box((-.42, -.50, .18), (.42, -.44, 1.10), 'kick', 'worn', .03)
        m.lathe((.18, -.50, .66), [(0, .15), (.05, .15), (.08, .11)], 'brass', 'metal', 14, -Y)
        m.box((-.30, -.515, .74), (-.06, -.495, .90), 'white', 'sleep', .004)
        m.holds('pw_safe', (0, -.46, .6))


def trolley(m, u, v, n=5, spread=.9):
    """A porter's trolley, still loaded: what used to be heaps of bags."""
    with m.at((u, v, 0), rnd.uniform(0, 360)):
        m.solid('Machinery', (-.62, -.36, 0), (.62, .36, 1.0))
        m.box((-.62, -.36, .20), (.62, .36, .27), 'teal', 'worn', .02)
        for x in (-.46, .46):
            for y in (-.28, .28):
                m.tube((x, y-.03, .10), (x, y+.03, .10), .10, 'rubber', 'soft', 10)
        m.pipe([(-.60, -.31, .25), (-.66, -.31, 1.12), (-.66, .31, 1.12), (-.60, .31, .25)], .022, 'brass', 'metal')
        z = .27
        for i in range(3):
            d = rnd.uniform(.20, .30)
            with m.at((rnd.uniform(-.06, .06), 0, z), rnd.uniform(-9, 9)):
                m.box((-.44, -.27, 0), (.44, .27, d), rnd.choice(['luggage', 'teal', 'coral', 'navy', 'amber', 'olive', 'lilac']), 'soft', .04)
                for x in (-.26, .26):
                    m.box((x-.025, -.278, 0), (x+.025, .278, d+.006), 'brown', 'soft', .005)
                m.box((-.08, -.30, d*.4), (.08, -.27, d*.4+.05), 'ink', 'metal', .006)
            z += d
        m.holds('luggage', (0, -.36, .5))
    for _ in range(2):
        b.cloth(m, u+rnd.uniform(-1.2, 1.2), v+rnd.uniform(-1, 1), rnd.choice(['cloth1', 'cloth2', 'cloth3', 'cloth4']), rnd.uniform(.2, .36))


def _chair(m, u, v, yaw, tint='seat', fallen=False, _was=h.chair):
    _was(m, u+rnd.uniform(-.1, .1), v-rnd.uniform(0, .25), yaw+rnd.uniform(-25, 25), tint, fallen or rnd.random() < .4)


h.luggage, h.chair = trolley, _chair


def panel(m, x, y, s=1.3, z=.0):
    """A panel of the lining, down."""
    with m.at((x, y, z+.07), rnd.uniform(0, 360), rnd.uniform(-5, 5), rnd.uniform(-5, 5)):
        m.box((-s, -s*.62, -.03), (s, s*.62, .04), rnd.choice(['shell', 'shellb', 'bone', 'lilac']), 'worn', .02)
        m.box((-s*.9, -s*.52, -.05), (s*.9, s*.52, -.03), 'char', 'paint', 0.)


def rubble(m, x, y, r, n, tints=('shell', 'shellb', 'plumb', 'floor', 'bone')):
    for _ in range(n):
        a, d, s = rnd.random()*6.3, abs(rnd.gauss(0, r*.5)), rnd.uniform(.05, .30)
        with m.at((x+cos(a)*d, y+sin(a)*d, s*.35), rnd.random()*360, rnd.uniform(-30, 30), rnd.uniform(-30, 30)):
            m.box((-s, -s*.65, -s*.28), (s, s*.65, s*.28), rnd.choice(tints), 'worn', .015)


def grime(m, n, xs, ys):
    """Dried mud and runs of wet: many small ragged patches, close in tone to the tiles they lie on."""
    for _ in range(n):
        x, y = rnd.uniform(*xs), rnd.uniform(*ys)
        for i in range(rnd.randint(2, 5)):
            m.splat((x+rnd.gauss(0, .7), y+rnd.gauss(0, .5), .002+rnd.random()*.006), X, Y, rnd.uniform(.15, .9), rnd.choice(['floorb', 'floorb', 'mud', 'iron_']), 'deck', 23, rnd.random()*9,
                    k=rnd.uniform(.62, .85), stretch=rnd.uniform(.3, .8), jag=.62)


b.dirt = grime


# ------------------------------------------------------------------------------------------------ what the crash did
def arch(m, x, y, yaw, r, a0, a1, tip, sink=0.):
    """A length of the vault that came in: a rib and a half with the lining still on, standing on its broken end."""
    with m.at((x, y, sink), yaw, 0, tip):
        n = 11
        pt = lambda a, k=0.: Vector((-cos(a)*(r-k), 0, sin(a)*(r-k)))
        for w in (0., 3.4):
            for i in range(n):
                p, q = pt(a0+(a1-a0)*i/n), pt(a0+(a1-a0)*(i+1)/n)
                out = (p+q).normalized()
                if w and i > n-4:
                    continue
                m.bar(p+Y*w, q+Y*w, .42, .62, 'lilac', 'worn', up=out, r=.05, ends=i in (0, n-1))
                m.bar(p+Y*w-out*.34, q+Y*w-out*.34, .58, .09, 'bone', 'worn', up=out, r=.02, ends=False)
                m.solid_in('Rib', (-(q-p).length/2, -.21, -.38), ((q-p).length/2, .21, .31), (p+q)/2+Y*w, (q-p).normalized(), Y)
        for i in range(n-3):
            p, q = pt(a0+(a1-a0)*i/n), pt(a0+(a1-a0)*(i+1)/n)
            out, u, c = (p+q).normalized(), (q-p).normalized(), (p+q)/2+Y*1.7
            l = (q-p).length
            for y_ in (.7, 2.5):
                m.bar(p+Y*y_+out*.1, q+Y*y_+out*.1, .10, .2, 'plumb', 'metal', up=out, ends=False)
            if rnd.random() < .72:
                m.pan(c-out*.18, u, -Y, l-.08, 2.8, rnd.choice(['shell', 'shellb', 'bone']), 'worn', .08, .16)
                m.pan(c+out*.22, u, Y, l-.04, 2.9, 'shellb', 'worn', .03, .05, k=.7)
                m.solid_in('Hull', (-l/2, -1.4, -.24), (l/2, 1.4, .26), c, u, Y)
        for i in range(9):                                                   # torn ends
            p = pt(a1)+Y*rnd.uniform(-.2, 3.4 if i > 5 else .3)
            m.bar(p, p+Vector((rnd.uniform(.3, 1.4), rnd.uniform(-.4, .4), rnd.uniform(-.9, .3))), .05, .14, rnd.choice(['plumb', 'rust']), 'metal')


def buckle(m, x, y0, y1):
    """Where her back bent: the deck's plates stand up against each other in a ridge you can crouch behind."""
    y = y0
    while y < y1:
        w = rnd.uniform(1.5, 2.6)
        for s in (-1, 1):
            a, l = rnd.uniform(16, 34), rnd.uniform(1.8, 2.7)
            with m.at((x+s*l*.86+.5*nz(y*.3, 2.), y+w/2, -.02), 0 if s < 0 else 180, -a, rnd.uniform(-4, 4)):
                m.box((0, -w/2+.03, -.18), (l, w/2-.03, 0), 'floor', 'deck', .015)
                m.box((.1, -w/2+.1, -.30), (l-.1, w/2-.1, -.18), 'plumb', 'worn', 0.)
                m.solid('Deck', (0, -w/2, -.3), (l, w/2, 0))
        for _ in range(3):
            p = Vector((x+rnd.uniform(-.4, .4), y+rnd.random()*w, .3))
            m.bar(p, p+Vector((rnd.uniform(-.5, .5), rnd.uniform(-.5, .5), rnd.uniform(.5, 1.2))), .05, .12, rnd.choice(['rust', 'plumb']), 'metal')
        y += w
    rubble(m, x, (y0+y1)/2, (y1-y0)*.6, int((y1-y0)*3))


def drift(m, x, y, w):
    """What slid down the deck and fetched up here, in a heap."""
    for i in range(int(w*1.5)):
        u, v, z = x+rnd.uniform(-w/2, w/2), y+rnd.uniform(-.4, 1.5), rnd.uniform(0, .5)
        with m.at((u, v, z), rnd.uniform(0, 360), rnd.uniform(-35, 35), rnd.choice([0, 90, 80, -70, 180]) if i % 3 else 0):
            k = rnd.random()
            if k < .34:
                h.sofa(m, 0, 0, 1.8, 0, rnd.choice(['seat', 'seatb', 'lilac']))
            elif k < .60:
                h.table(m, 0, 0, .5, 'bone')
            else:
                h.chair(m, 0, 0, 0, rnd.choice(['seat', 'seatb', 'plum']))
    rubble(m, x, y+.3, w*.6, int(w*4))
    for _ in range(int(w)):
        b.cloth(m, x+rnd.uniform(-w/2, w/2), y+rnd.uniform(.4, 2.2), rnd.choice(['cloth1', 'cloth2', 'cloth3', 'cloth4', 'white']), rnd.uniform(.2, .4))
        b.bag(m, x+rnd.uniform(-w/2, w/2), y+rnd.uniform(.8, 2.4), rnd.uniform(0, 360), rnd.choice(['luggage', 'teal', 'coral', 'navy', 'amber']), rnd.random() < .4)


KIOSKS = [('k_tea', 'TEA', 'STILL HOT AFTER 138 YEARS', 'coral'), ('k_seed', 'SEEDS', 'ONE PACKET PER PERSON', 'leaf'), ('k_toys', 'TOYS', 'FOR THE FIRST MORNING', 'amber'),
          ('k_maps', 'MAPS', 'NOBODY HAS BEEN YET', 'teal'), ('k_ring', 'CALL HOME', 'REPLIES TAKE 40 YEARS', 'lilac')]


def kiosk(m, x, y, yaw, i, tip=0.):
    """A booth on the concourse: eight-sided, a counter round it, a round roof with its name on, and a till to go through."""
    name, _, _, tint = KIOSKS[i % 5]
    with m.at((x, y, 0), yaw, 0, tip):
        r = 1.75
        P = [Vector((cos(k*pi/4+pi/8)*r, sin(k*pi/4+pi/8)*r, 0)) for k in range(9)]
        for k in range(8):
            p, q = P[k], P[k+1]
            m.bar(p, p+Z*2.7, .12, .12, 'bone', 'worn', up=p.normalized(), r=.03, ends=False)
            if k == 5:                                               # the way in
                continue
            u, c = (q-p).normalized(), (p+q)/2
            n = c.normalized()
            m.pan(c+Z*.52, u, Z, (q-p).length-.12, .94, tint if k % 2 else 'shellb', 'worn', .06, .08)
            m.bar(p+Z*1.03, q+Z*1.03, .46, .07, 'wood', 'wood', up=Z, r=.02, ends=False)
            m.solid_in('Machinery', (-(q-p).length/2, -.23, -.53), ((q-p).length/2, .23, .53), c+Z*.53, u, Z.cross(u))
            if k in (1, 2, 3):                                                 # its shutters, down or half down
                d = (1.6, .5, 1.0)[k-1]
                for j in range(int(d/.12)):
                    m.bar(p+Z*(2.62-j*.12), q+Z*(2.62-j*.12), .03, .11, 'kick' if j % 6 else tint, 'worn', up=n, ends=False)
            if rnd.random() < .6:
                with m.at(c+Z*1.07, degrees(atan2(u.y, u.x))):
                    s = rnd.uniform(.12, .2)
                    m.box((-s-.2, -.12, 0), (s-.2, .12, s*1.4), rnd.choice(['orange', 'mint', 'cream2', 'navy']), 'worn', .02)
        m.lathe((0, 0, 2.7), [(0, 1.70), (0, 2.15), (.08, 2.22), (.50, 2.22), (.58, 2.1), (.80, .8), (.84, 0)], tint, 'worn', 16)
        m.lathe((0, 0, 2.72), [(0, 0, 'plumb', 'paint'), (-.01, 1.8, 'plumb', 'paint')], 'plumb', 'paint', 16)
        for a in (0, 90, 180, 270):
            with m.at((0, 0, 3.0), a):
                m.print(name, (0, -2.24, 0), X, Z, 2.1)
        m.lathe((.2, .2, 0), [(0, .34), (.9, .34), (.95, .30), (1.2, .28), (1.3, .1)], 'steel', 'metal', 12)
        m.solid('Machinery', (-.1, -.1, 0), (.5, .5, 1.3))
        m.holds('drawers', (cos(1.2)*1.4, sin(1.2)*1.4, .6), 250)
        m.loose((cos(3.5)*1.75, sin(3.5)*1.75, 1.10))


def pillar(m, x, y, yaw, dead=True):
    """An information pillar: a leaning slab with a dead screen on both faces."""
    with m.at((x, y, 0), yaw, 0, rnd.uniform(-5, 5)):
        m.block('Machinery', (-.52, -.14, .12), (.52, .14, 2.3), 'deep', 'worn', .05)
        m.box((-.62, -.24, 0), (.62, .24, .12), 'plumb', 'worn', .02)
        for s in (-1, 1):
            m.print('dead' if dead or s > 0 else 'screen', (0, s*.145, 1.45), X*-s, Z, .9)
        m.box((-.5, -.16, 2.05), (.5, .16, 2.22), 'orange', 'worn', .01)


def carousel(m, x, y):
    """The bags' belt in the luggage hall."""
    a, r, n = 3.0, 1.15, 12
    ring = [Vector((s*a, 0, 0)) + Vector((s*sin(t), s*-cos(t), 0)) for s in (1, -1) for t in [pi*i/n for i in range(n+1)]]
    ways = [v-Vector((a if i <= n else -a, 0, 0)) for i, v in enumerate(ring)]
    q = lambda i, k: Vector((x+(a if i % len(ring) <= n else -a), y, 0))+ways[i % len(ring)]*k
    for i in range(len(ring)):
        i0, i1, o0, o1 = q(i, r), q(i+1, r), q(i, r+.95), q(i+1, r+.95)
        k = max(1, round((o1-o0).length/.45))
        for g in range(k):
            f = [i0.lerp(i1, g/k)+Z*.55, o0.lerp(o1, g/k)+Z*.42, o0.lerp(o1, (g+1)/k)+Z*.42, i0.lerp(i1, (g+1)/k)+Z*.55]
            m.face(f, Z, 'soft', 'rubber' if (i+g) % 2 else 'char')
        m.face([o0, o1, o1+Z*.46, o0+Z*.46], (o0+o1)/2-Vector((x, y, 0)), 'worn', 'kick')
        m.bar(o0+Z*.46, o1+Z*.46, .10, .08, 'steel', 'metal', ends=False)
        m.face([i0+Z*.5, i1+Z*.5, i1+Z*.95, i0+Z*.95], (i0+i1)/2-Vector((x, y, 0)), 'worn', 'teal')
        m.face([Vector((x, y, .97)), i0+Z*.95, i1+Z*.95], Z, 'worn', 'teal', X)
    m.solid('Machinery', (x-a-.8, y-r-.95, 0), (x+a+.8, y+r+.95, .5))
    m.solid('Machinery', (x-a, y-r, .5), (x+a, y+r, .97))
    for i in range(9):
        t = rnd.randrange(len(ring))
        p = q(t, r+.5).lerp(q(t+1, r+.5), rnd.random())
        with m.at((p.x, p.y, .5), rnd.uniform(0, 360)):
            m.box((-.36, -.22, 0), (.36, .22, rnd.uniform(.22, .5)), rnd.choice(['luggage', 'coral', 'navy', 'amber', 'olive']), 'soft', .04)
    m.holds('luggage', (x-1.5, y-r-.95, .5))
    m.holds('luggage', (x+1.5, y+r+.95, .5), 180)


def machine_down(m, x, y, yaw):
    """A vending machine on its back."""
    with m.at((x, y, .48), yaw, 0, -88):
        h.vending(m, 0, 0, rnd.choice(['orange', 'mint', 'teal']))


def crash(pens, level):
    m = pens('crash')
    arch(m, 92., 10.5, 100, 11., .35, 2.05, -6., -3.6)
    arch(m, 71., -3., 200, 7.5, .55, 2.5, 12., -3.6)
    buckle(m, 76.6, -12.5, -6.2)
    buckle(m, 38.8, -11.5, -3.2)
    buckle(m, 60.8, 9.2, 12.6)
    for x, y, w in ((33., -16.6, 7.), (47., -13.8, 6.), (57., -16.4, 5.), (69.5, -16.6, 7.), (88., -16.4, 7.), (98.5, -14.6, 5.), (55., 14.0, 4.), (84., 13.8, 4.)):
        drift(m, x, y, w)
    for i, (x, y, a, t) in enumerate(((33.2, 6.2, 20, 0), (50.6, 8.6, 200, 0), (74.6, 6.9, 100, 0), (72.6, -10.6, 300, -9.), (97.6, 9.8, 60, 0))):
        kiosk(m, x, y, a, i, t)
    for x, y, a in ((30., -5.4, 10), (48.4, -4.4, 95), (63., -13., 80), (86., 5., 100), (99.4, -4.8, 5), (21., 7., 40)):
        pillar(m, x, y, a, rnd.random() < .7)
    machine_down(m, 77., -13.8, 30)
    machine_down(m, 40., 12.4, 200)
    for s in (-1, 1):
        carousel(m, 107.2, s*18.4)
    for _ in range(80):
        x, y = rnd.uniform(14, 113), rnd.uniform(-14, 14)
        if (abs(x-25) > 4.5 or abs(y) > 5) and not (WELL[0]-2 < x < WELL[1]+2 and WELL[2]-1.6 < y < WELL[3]+1.6):
            panel(m, x, y, rnd.uniform(.5, 1.5))
    for _ in range(26):
        rubble(m, rnd.uniform(14, 112), rnd.uniform(-15, 13), 1.6, 7)
    b.dirt(m, 330, (8, 114), (-17, 17))
    for _ in range(90):                                                     # cable, plumb: the lean shows against it
        x, a = rnd.uniform(12, 112), rnd.uniform(.45, 2.7)
        if not h.torn(x, a):
            b.hang(level, m, h.hull(x, a, True, 1.3), rnd.uniform(2, 12), rnd.choice(['rubber', 'orange', 'steel', 'copper']), rnd.uniform(.02, .045), rnd.uniform(-.6, .6))
    for s in (-1, 1):                                                       # and off the galleries' edges
        for _ in range(26):
            x = rnd.uniform(14, 112)
            b.hang(level, m, (x, s*(13.1 if rnd.random() < .5 else 15.1), L1-.5), rnd.uniform(.6, 2.6), rnd.choice(['rubber', 'orange', 'copper', 'mint']), .02, rnd.uniform(-.2, .2))


def well(pens, level):
    """The open hatch to the store: its two leaves thrown back, a rail round three sides."""
    m = pens('well')
    x0, x1, y0, y1 = WELL
    for a, b_ in (((x0, y0), (x1, y0)), ((x0, y1), (x1, y1)), ((x1, y0), (x1, y1))):
        h.rail(m, a, b_, 0)
    for i in range(20):
        for y in (y0-.35, y1+.15):
            m.box((x0+i*.5, y, .004), (x0+i*.5+.25, y+.20, .012), 'amber', 'paint', 0.)
    for s, y in ((-1, y0-.25), (1, y1+.25)):
        with m.at((x0+5., y, .05), 0, 0, s*82):
            m.box((-4.9, 0 if s > 0 else -1.5, -.05), (4.9, 1.5 if s > 0 else 0, .05), 'kick', 'worn', .02)
            for i in range(6):
                m.bar((-4.4+i*1.76, s*.1, .08), (-4.4+i*1.76, s*1.4, .08), .12, .08, 'plumb', 'worn')
            m.solid('Bulkhead', (-4.9, 0 if s > 0 else -1.5, -.05), (4.9, 1.5 if s > 0 else 0, .1))
    with m.at((x0-1.2, y1+1.1, 0), -90):
        m.print('s_store', (0, 0, 1.9), X, Z, 1.9)
        for x in (-.85, .85):
            m.bar((x, .03, 0), (x, .03, 2.15), .06, .06, 'orange', 'worn')
    m.light((x0+6, (y0+y1)/2, -2.4), 'alarm', 8.)


def green(pens):
    """What grows where the roof let the rain and the light in."""
    m = pens('green')
    for _ in range(170):
        x, y = rnd.gauss(52, 9), rnd.gauss(-1, 7)
        if abs(y) < 14:
            m.splat((x, y, .012+rnd.random()*.01), X, Y, rnd.uniform(.3, 1.3), rnd.choice(['moss', 'moss', 'fern', 'mud']), 'soft', 13, rnd.random()*9, stretch=rnd.uniform(.5, 1.))
    for _ in range(150):                                                    # ferns
        x, y = rnd.gauss(52, 8), rnd.gauss(-1, 6.5)
        if abs(y) > 13.5 or hypot(x-53, y) < 3.4:
            continue
        n, r = rnd.randint(6, 9), rnd.uniform(.35, .85)
        for i in range(n):
            a = i*2*pi/n+rnd.random()*.4
            d, w = Vector((cos(a), sin(a), 0)), Vector((-sin(a), cos(a), 0))*r*.17
            p = Vector((x, y, .02))
            c, e = p+d*r*.55+Z*r*.62, p+d*r+Z*r*.30
            t = rnd.choice(['moss', 'fern', 'leaf'])
            for g in (1, -1):
                m.face([p-w*.2, c-w, c+w, p+w*.2], (Z-d*.5)*g, 'soft', t, k=.95 if g > 0 else .6)
                m.face([c-w, e, c+w], (Z+d*.5)*g, 'soft', t, k=1.05 if g > 0 else .65)
    for s in (-1, 1):                                                       # creepers down the galleries' faces
        for _ in range(34):
            x, z = rnd.gauss(53, 9), rnd.choice([L1, L2])
            y = s*(12.86 if z == L1 else 14.86)
            l = rnd.uniform(.8, 3.6)
            p = [(x, y, z+.05), (x+rnd.uniform(-.2, .2), y-s*.10, z-l*.5), (x+rnd.uniform(-.3, .3), y-s*.06, z-l)]
            m.pipe(p, .014, 'moss', 'soft', 4)
            for i in range(int(l*7)):
                t = i/(l*7)
                c = Vector((x+rnd.uniform(-.16, .16), y-s*.12, z-l*t))
                q = rnd.uniform(.07, .14)
                for g in (1, -1):
                    m.face([c-X*q, c-Z*q*1.3, c+X*q, c+Z*q*.8], Y*-s*g+Z*.3*g, 'soft', rnd.choice(['moss', 'fern', 'leaf']), k=1. if g > 0 else .7)


def inside(pens, level):
    """The rooms, and the ways past them, after a year without power."""
    for side in ('port', 'starboard'):
        yaw, o = (0, (0, 0, 0)) if side == 'port' else (180, (LEN, 0, 0))
        m = pens(f'after_{side}')
        with m.at(o, yaw):
            for lv, front in ((0, 18.), (1, 19.)):
                z = L1*lv
                for i in range(6):
                    x0 = 16.+i*14.
                    # nothing falls through the clinic's treatment room: it is a model of its own (clinic.py)
                    c0, c1 = (7.6, 14.) if (side, lv, i) == ('port', 0, 4) else (0., 14.)
                    own = h.SUITES.get((side, i)) if lv == 0 else None         # nor through the four other rooms like it
                    if own:
                        q = own[1]
                        c0, c1 = (q.AT+q.W+.75, 14.) if q.LEFT else (0., q.AT-.45)
                    fit = lambda u, c0=c0, c1=c1: c0+u*(c1-c0)/14.
                    with m.at((x0, front, z)):
                        for _ in range(rnd.randint(2, 4)):
                            panel(m, fit(rnd.uniform(2, 12)), rnd.uniform(1.4, 10), rnd.uniform(.6, 1.3))
                        rubble(m, fit(rnd.uniform(3, 11)), rnd.uniform(2, 9), 2.4, 10)
                        b.dirt(m, 14, (fit(1), 13), (.8, 11))
                        for _ in range(4):
                            u, v = rnd.uniform(1, 13), rnd.uniform(1, 11)
                            b.hang(level, m, (fit(u), v, L1-T-.1), rnd.uniform(.5, 2.2), rnd.choice(['orange', 'rubber', 'copper']), .018, rnd.uniform(-.1, .1))
                        for _ in range(5):
                            b.cloth(m, fit(rnd.uniform(1, 13)), rnd.uniform(1, 10), rnd.choice(['cloth1', 'cloth2', 'cloth4', 'white']), rnd.uniform(.18, .34))
                        for _ in range(8):
                            m.sheet('paper', (fit(rnd.uniform(1, 13)), rnd.uniform(1, 11), .014+rnd.random()*.006), X, Y, .2, rnd.random()*6)
                        if side == 'port' and lv == 0 and i == 4:            # the clinic: her section's lever
                            b.board(m, 13.05, 2.7, -90, L1-T-.1)
                        if (side, lv, i) in (('port', 0, 3), ('starboard', 1, 4)):
                            safe(m, 13.1, 10.6, -90)
                        with alive():                                      # an emergency strip that still runs, in one room of two
                            if rnd.random() < .5:
                                m.strip((5.4, .34, 2.86), (8.6, .34, 2.86), .07, Y, 'glow', (1., .5, .22))
                                m.light((7., 1.2, 2.5), 'service', 10.)
                    for _ in range(3):                                      # and out on the walk
                        panel(m, x0+rnd.uniform(0, 14), front-rnd.uniform(1.4, 4.), rnd.uniform(.5, 1.1), z)
                    b.dirt(m, 8, (x0, x0+14), (front-4, front)) if lv == 0 else None
            for x, y, z in ((26., 21., 0.), (54.6, 23.4, 0.), (79., 24., L1), (66., 24., 0.), (37., 25., L1)):    # somebody is, or was, here
                b.lamp(m, x, y, rnd.uniform(0, 360), 1.7) if z == 0 else m.light((x, y, z+1.2), 'fire', 8.)
            for i in range(9):
                with m.at((0, 0, L2)):
                    panel(m, rnd.uniform(14, 100), rnd.uniform(17, 26), rnd.uniform(.8, 1.6))


def light(pens, level):
    m = pens('lights')
    for x, y, a in ((31., 3.2, 40), (45.4, -9.6, 120), (70.4, 11.2, 250), (94.6, -10.2, 150), (101., 14.6, 230)):
        b.lamp(m, x, y, a, 2.0)
    with alive():
        for i in range(13):                                                 # along the galleries' feet, one in three still on
            for s in (-1, 1):
                if (i*2+s) % 5 in (0, 1):
                    x = 16.+i*7.4
                    m.strip((x, s*17.93, .25), (x+1.8, s*17.93, .25), .06, Y*-s, 'glow', (1., .5, .22))
                    m.light((x+.9, s*17.2, .6), 'service', 9.)
        for x, y in ((66., 5.), (58.5, -10.4), (22., -12.), (103., 0.)):       # flares, dropped by whoever was here last
            m.tube((x, y-.12, .05), (x, y+.12, .05), .022, 'red', 'soft', 8)
            m.ball((x, y+.15, .06), .04, (1., .3, .15), 'lamp', 8)
            m.light((x, y+.2, .4), 'alarm', 9.)
    b.boots(m, ((12, 1.5, 31, 2.2), (31, 2.2, 48, 11.), (48, 11., 57, 11.4), (28, -7.4, 45, -10.4), (57, -1, 75, -10)))
    level.light(tuple(TILT @ Vector((53., 4., 24.))), 'sky', 60.)
    y1 = WATER/sin(LEAN*pi/180)*cos(LEAN*pi/180)
    for i in range(20):
        for j in range(6):
            x0, x1 = 6+i*5.5, 6+(i+1)*5.5
            p, q = y1+(-46-y1)*j/6, y1+(-46-y1)*(j+1)/6
            level.face([(x0, p, WATER), (x1, p, WATER), (x1, q, WATER), (x0, q, WATER)], Z, 'water', 'tidal', X, k=1.3-.1*j)


def prints():
    p = h.prints()
    p.new('b_power', 460, 100, 'orange').text('HUB POWER', .05, .3, .5, 'white')
    p.new('b_off', 260, 80, 'black').text('PULL', .30, .3, .45, 'red')
    for n, words, sub, base in KIOSKS:
        q = p.new(n, 330, 80, base)
        q.text(words, .06, .40, .46, 'white').text(sub, .06, .12, .17, 'cream', .88)
    return p


b.prints, b.protos = prints, lambda: None
assert h.pl.LEAN == b.LEAN


def draw(pens, level):
    s = b.SHEET
    h.deck(s, pens)
    h.vault(s, pens)
    for side in ('port', 'starboard'):
        h.decks(s, side, pens)
        for lv in (0, 1):
            h.rooms(s, side, lv, pens)
        h.service(s, side, pens)
    for f in (h.bulkhead, h.bridges, h.lifts, h.clock, h.purser, h.garden, h.camp, h.hangings):
        f(s, pens)
    crash(pens, level)
    well(pens, level)
    green(pens)
    inside(pens, level)
    light(pens, level)


h.SUN = dict(way=(.30, -.42, -1.), energy=2.2, world=.10)
tilt = lambda v: tuple(TILT @ Vector(v))
h.SHOTS = {n: (tilt(e), tilt(t), f) for n, (e, t, f) in {
    'galley_front': ((50.6, 10.6, 1.8), (48.2, 18.5, 1.6), 20), 'land_office_front': ((66.2, 10.6, 1.8), (68.8, 18.5, 1.6), 20), 'bar_front': ((78.2, -10.6, 1.8), (75.4, -18.5, 1.6), 20), 'records_front': ((94.4, 10.6, 1.8), (97., 18.5, 1.6), 20),
    'galley_rest': ((57., 19., 1.7), (48., 27., 1.2), 18), 'land_office_rest': ((58.9, 19., 1.7), (69., 27., 1.2), 18), 'bar_rest': ((85.2, -19., 1.7), (75., -27., 1.2), 18), 'records_rest': ((86.9, 19., 1.7), (96., 27., 1.2), 18),
    'clinic_front': ((82.5, 10.5, 1.8), (75.6, 18.5, 1.6), 20), 'clinic_in': ((76.9, 18.75, 1.66), (75.2, 22.6, 1.1), 18), 'lever': ((79., 22.4, 1.75), (85.6, 24.2, 1.1), 20), 'safe': ((66.6, 23.6, 1.7), (71.4, 26.6, .7), 20),
    'hall': ((14, -3.5, 2.6), (70, 2, 6.5), 20), 'from_stair': ((103, 1.0, 7.1), (48, 0, 5.5), 19), 'clock': ((74.5, -9.5, 1.9), (61, 5, 4.2), 20),
    'camp': ((29.5, 5.5, 2.0), (8, -2, 3.2), 20), 'gallery': ((84, 16.6, 6.95), (40, 9, 7), 20), 'lounge': ((74, 18.4, 12.2), (34, 18, 11.8), 20),
    'canteen': ((57.2, 19.0, 1.75), (47.5, 28.5, 1.3), 18), 'clinic': ((85.2, 18.9, 1.75), (74.5, 28.5, 1.3), 18), 'bar': ((85.5, -19., 1.75), (74., -28.5, 1.4), 18), 'service': ((24, 33.4, 1.7), (70, 32.6, 1.7), 20),
    'landing': ((17.2, 17.4, 6.9), (27, 28.5, 6.2), 18), 'cabin': ((45.2, 23.2, 6.9), (51., 30., 6.0), 18), 'school': ((57.2, -19., 1.75), (46., -28.5, 1.0), 18), 'records': ((99., 19., 1.75), (88., 28.5, 1.3), 18),
    'outside': ((-52, -46, 26), (40, 0, 8), 28), 'above': ((40, -70, 78), (56, 0, 4), 30),
    'low': ((104., -13.4, 1.9), (70., -11., 2.6), 20), 'green': ((41., 8.5, 1.8), (57., -5., 2.2), 20), 'bags': ((100.4, 12.4, 2.), (109., 21., .6), 18)}.items()}

if __name__ == '__main__':
    b.run('hub', 'The hub of the LONG PATIENCE', draw)
