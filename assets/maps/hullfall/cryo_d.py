"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/cryo_d.py -- [--shots <folder> [name ...]]

Block D, the cryo hall at the break: open to the pines at its nose end, and what the salvagers work from. To port they have
cut the combs down to ribs, from the top, with a scaffold to do it from; the pods they took lie on cradles like logs in a
timber yard, waiting for the winch. To starboard the stacks went over in the crash and lean on each other. The brightest
part of the hall and the easiest way in, so the one where people meet."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import cryo_block as b
import hub as h
from cryo_block import DD, DEEP, ROW, TILT, W, X, Y, Z, Z0, nz, put, rnd
from mathutils import Vector
from math import hypot, pi

h.BASE = 210.+b.STEP*.75
b.LETTER = 'D'
h.stripped = lambda x: min(1., .45+x/45)
h.torn = lambda x, a: x > 31.5+4*nz(a*1.7, 3.)+2*nz(a*6, 9.) or ((x-21)/8.)**2+((a-1.2)/.40)**2+.5*nz(x*.13, a*3, 5.) < 1
h.low_torn = lambda x, a: x > 31.8+3*nz(a*2, 8.)
STAIR = (2.9, 11.6, 9., 12.)


def prints():
    p = _prints()
    q = p.new('b_c', 460, 110, 'ink').rect(0, 0, 1, .06, 'cream').rect(0, .94, 1, .06, 'cream')
    q.text('BLOCK C', .05, .42, .44, 'cream').text('KEEP CLEAR OF THE DOOR', .05, .16, .15, 'amber', .9)
    q = p.new('b_down', 460, 110, 'ink').rect(0, 0, 1, .06, 'cream').rect(0, .94, 1, .06, 'cream')
    q.text('WAKING', .05, .42, .44, 'cream').text('ONE DECK DOWN', .05, .16, .15, 'amber', .9)
    p.new('b_tally', 300, 200, 'shellb').text('PODS OUT', .06, .74, .16, 'red', .9).text('MON 14', .06, .52, .14, 'dark', .9).text('TUE 22', .06, .34, .14, 'dark', .9).text('WED 9 WINCH BUST', .06, .14, .11, 'dark', .9)
    return p


_prints, b.prints = b.prints, prints


def cut_comb(m, level, cols, rows, height):
    """A stack cut down from the top: whole cells below `height(x)`, bare ribs above it."""
    l, top = cols*W, Z0+(rows-1)*ROW+.62
    hole = lambda x, z: z > height(x)+.8*nz(x*.7, z*.7)
    b.comb(m, cols, rows, hole, .75)
    for r in range(rows):
        for c in range(cols+1):
            x, z = c*W+.5*W*(r % 2), Z0+r*ROW-.5
            if hole(min(x, l), z) and rnd.random() < .62:
                y = rnd.uniform(1.4, 2.4) if rnd.random() < .5 else 2.4
                m.bar((x, rnd.uniform(0, .3), z), (x, y, z), .07, .12, rnd.choice(['plumb', 'rust', 'steel']), 'worn')
                if rnd.random() < .6:
                    m.bar((x, .05, z), (x+W/2, .05, z+.34), .07, .10, 'bone', 'worn')
                if rnd.random() < .22:
                    b.hang(level, m, (x, rnd.uniform(.2, 2.), z), rnd.uniform(.6, 2.6), rnd.choice(['orange', 'mint', 'copper']), .02, rnd.uniform(-.2, .2))
    for x in (0., l*.33, l*.66, l):
        m.block('Rib', (x-.12, 2.25, 0), (x+.12, 2.55, top), 'plumb', 'worn', .03)
    m.box((0, .02, 0), (l, .16, .16), 'plumb', 'worn', .02)
    n = 14
    for i in range(n):                                                          # solid as far up as it stands
        x0, x1 = l*i/n, l*(i+1)/n
        m.solid('Machinery', (x0, 0, 0), (x1, DEEP, max(.3, height((x0+x1)/2)-.4)))
        m.box((x0, 2.1, .02), (x1, DEEP, max(.3, height((x0+x1)/2)-.2)), 'ink', 'paint', 0.)


def port(pens, level):
    m = pens('port')
    high = lambda x: 11.-x*.42+1.2*nz(x*.4, 2.)
    with m.at((.4, 3.6, 0)):
        with m.at((11.7, 0, 0)):
            cut_comb(m, level, 15, 12, lambda x: max(1.0, high(x+6.)))
    with m.at((12.1+15*W, 3.6+DD, 0), 180):
        cut_comb(m, level, 15, 11, lambda x: max(1.6, 4.+x*.35))
    n = pens('port_far')                                                         # the ones they have not got to
    y = 3.6+DD+b.AISLE
    with n.at((.4, y+0, 0)):
        with n.at((12., 0, 0)):
            b.stack(n, 14, 7, True, None, .35)
    with n.at((0, y-b.AISLE/2, 0)):
        b.tracks(n, 12., 31., Z0+6*ROW+.67)
        b.lift(n, 27., 2.4, Z0+6*ROW+.62, 0, 0, 0, None)
    # the scaffold: a stair up from the nave's side, and a long stage at the cutters' height
    s = pens('scaffold')
    z = 4.4
    x0, x1 = 15., 27.
    h.stair(s, (9.4, x0), (2.0, 3.2), 0, z, 'PosX', 'amber')
    b.grate(s, (x0, x1), (1.9, 3.45), z)
    h.rail(s, (x0, 1.93), (x1, 1.93), z, (), .06)
    h.rail(s, (x1-.03, 1.93), (x1-.03, 3.4), z)
    for i in range(5):
        x = x0+.15+i*2.92
        for v in (1.98, 3.38):
            s.block('Scaffold', (x-.05, v-.05, 0), (x+.05, v+.05, z-.1), 'steel', 'metal', .01)
        if i < 4:
            s.bar((x, 1.98, .3), (x+2.92, 1.98, z-.3), .05, .05, 'steel', 'metal')
            s.bar((x, 3.38, z-.3), (x+2.92, 3.38, .3), .05, .05, 'steel', 'metal')
        s.bar((x, 1.98, 2.2), (x, 3.38, 2.2), .05, .05, 'steel', 'metal')
    b.crate(s, 25.6, 2.9, 0, w=.9, d=.6, tint='orange', z=z, open_=True)
    b.crate(s, 21.4, 3.1, 4, w=.9, d=.5, tint='olive', z=z)
    s.box((18.2, 1.86, z+.2), (19.8, 1.90, z+1.0), 'shellb', 'worn', .01)
    s.print('b_tally', (19., 1.855, z+.6), X, Z, 1.2)


def starboard(pens, level):
    """Three stacks like dominoes: the first still stands on the deck's kerb, the next two went over on to the hull."""
    m = pens('starboard')
    with m.at((.4+9*W, -3.6, 0), 180):
        b.stack(m, 9, 12, True, None, .15, True)
    n = pens('fallen')
    with n.at((13.2+7*W, -7.4, .15), 180, 0, 0):                                   # the frame's own y points to starboard here
        with n.at((0, 0, 0), 0, 0, -27):
            stack1(n, 7, 9)
    with n.at((23.2+6*W, -6.0, .2), 184, 0, 0):
        with n.at((0, 0, 0), 0, 0, -38):
            stack1(n, 6, 8)
    for x, y, z, yaw, p, r in ((14.2, -5.2, 0, 24, 0, 0), (16.8, -5.9, 0, 96, 0, 0), (19.6, -4.7, 0, -40, 0, 0), (22.4, -5.6, 0, 170, 0, 0), (17.6, -5.2, .88, 60, 5, 0), (24.8, -4.4, 0, 60, 0, 0)):
        b.pod_at(m, x, y, z, yaw, p, r)
    for i in range(90):
        x, y, s = rnd.uniform(12, 31), rnd.uniform(-8, -2.6), rnd.uniform(.04, .28)
        with m.at((x, y, .03), rnd.random()*360, rnd.uniform(-14, 14)):
            m.box((-s, -s*.5, -.01), (s, s*.5, .015), rnd.choice(['bone', 'cream2', 'mint', 'plumb', 'rust']), 'worn', 0.)
    b.cage(m, 11.6, -3.9, 3)


def stack1(n, cols, rows):
    """A one-faced stack torn off its feet."""
    b.stack(n, cols, rows, False, None, .4)
    l, z = cols*W, Z0+(rows-1)*ROW+.62
    n.face([(0, DEEP+.12, 0), (l, DEEP+.12, 0), (l, DEEP+.12, z), (0, DEEP+.12, z)], Y, 'worn', 'plumb', X, k=.8)
    n.face([(0, .1, .01), (l, .1, .01), (l, DEEP+.1, .01), (0, DEEP+.1, .01)], -Z, 'worn', 'plumb', X, k=.6)
    for i in range(8):
        x = rnd.uniform(0, l)
        n.pipe([(x, rnd.uniform(.4, 2.), .1), (x+.1, 1., -.4), (x+rnd.uniform(-.6, .6), rnd.uniform(.2, 1.6), -.9)], .035, rnd.choice(['mint', 'orange', 'copper']), 'soft', 6)


def yard(pens, level):
    """The salvagers' yard: log piles of pods, the winch, and where they sit."""
    m = pens('yard')
    pals = ['pod_a', 'pod_b', 'pod_a', 'pod_c']
    for x, y, yaw, base in ((13.2, -1.2, 90, 4), (18.6, -1.6, 90, 3), (27.0, -.4, 90, 4)):       # pods lie along the nave, piled across it
        with m.at((x, y, 0), yaw):
            for u in (.55, 1.65):
                m.block('Scaffold', (-base*.53-.15, u-.09, 0), (base*.53+.15, u+.09, .16), 'brown', 'worn', .02)
                for s in (-1, 1):
                    m.bar((s*(base*.53+.1), u, .1), (s*(base*.53+.18), u, .75), .09, .09, 'amber', 'worn')
            for r in range(3 if base == 4 else 2):
                for c in range(base-r):
                    with m.at((( c-(base-r-1)/2)*1.05, 0, .16+.44+r*.90)):
                        put(m, rnd.choice(pals))
                        m.solid('Pod', (-.5, 0, -.44), (.5, 2.15, .44))
                        if r == 0 and c in (0, base-1):
                            m.holds('pod', (0, 0, 0))
            for u in (.8, 1.4):
                q = [(-base*.53, u, .5), (-.55, u, .2+base*.62), (.55, u, .2+base*.62), (base*.53, u, .5)]
                m.pipe(q, .03, 'orange', 'soft', 5)
    with m.at((30.2, -3.2, 0), 8):                                                 # the winch, an A-frame over the edge
        for s in (-1, 1):
            m.bar((-2., s*1.6, 0), (1.6, s*.3, 5.), .22, .22, 'amber', 'worn', r=.04)
            m.bar((2.0, s*1.6, 0), (1.6, s*.3, 5.), .22, .22, 'amber', 'worn', r=.04)
            m.solid('Scaffold', (-2.2, s*1.6-.2, 0), (-1.3, s*1.6+.2, 1.4))
        m.lathe((1.6, -.12, 4.7), [(0, .34), (.05, .34), (.08, .26), (.16, .26), (.19, .34), (.24, .34)], 'steel', 'metal', 18, Y)
        m.pipe([(-2.6, 0, .9), (1.5, 0, 5.0), (1.95, 0, 4.7), (1.98, 0, 2.0)], .03, 'steel', 'metal', 6)
        m.block('Machinery', (-4., -.8, 0), (-2.4, .8, 1.1), 'olive', 'worn', .06)
        m.lathe((-2.7, -.6, 1.0), [(0, .5), (.08, .5), (.12, .34), (1.08, .34), (1.12, .5), (1.2, .5)], 'steel', 'metal', 20, Y)
        with m.at((1.98, -1.07, 1.5), 0, 9, 0):
            put(m, 'pod_b')
            m.solid('Pod', (-.5, 0, -.44), (.5, 2.15, .44))
        for v in (.4, 1.7):
            m.bar((1.98, -1.07+v, 1.95), (1.98, 0, 2.6), .03, .03, 'steel', 'metal')
    for x, y, a, t, o in ((22.8, 1.0, 14, 'olive', True), (24.2, .9, -8, 'orange', False), (10.6, 1.2, 88, 'olive', False), (29.0, 1.9, 30, 'steel', False)):
        b.crate(m, x, y, a, tint=t, open_=o)
    with m.at((22.2, -1.4, 0), 12):                                                # a tool chest on wheels, where the cutters work
        m.block('Machinery', (-.55, -.28, .12), (.55, .28, 1.0), 'red', 'worn', .03)
        for k in range(5):
            m.box((-.50, -.31, .17+k*.16), (.50, -.28, .30+k*.16), 'coral', 'worn', .008)
            m.bar((-.3, -.335, .26+k*.16), (.3, -.335, .26+k*.16), .02, .02, 'steel', 'metal')
        m.holds('toolbox', (0, -.28, .6))
    for k in range(3):                                                           # and what they sit on round a stove
        with m.at((24.6+[0, 1.5, .5][k], -2.6-[0, .2, 1.3][k], 0), k*50):
            m.box((-.22, -.22, .38), (.22, .22, .44), 'brown', 'soft', .02)
            for s in (-.18, .18):
                for t in (-.18, .18):
                    m.bar((s, t, 0), (s*.8, t*.8, .4), .035, .035, 'steel', 'metal')
    m.lathe((25.3, -3.0, 0), [(0, .26, 'soot', 'metal'), (.5, .28, 'rust', 'worn'), (.52, .22, 'soot', 'metal'), (.42, 0, 'soot', 'metal')], 'rust', 'worn', 12)
    m.light((25.3, -3.0, .9), 'fire', 6.)
    b.drum(m, 26.2, 1.9, .7, .7, 'copper', 30)
    b.drum(m, 8.6, -1.8, .6, .6, 'orange', 80)
    for x, y, a, z in ((16.6, .9, 60, 2.), (28.4, -4.6, 150, 2.), (5.4, -2.0, 90, 1.8)):
        b.lamp(m, x, y, a, z)
    b.lift(m, 5.8, 3.2, Z0+11*ROW+.62, 0, 0, 0, 'pod_c', True)
    b.board(m, 7.6, 3.3, 0)
    m.mains([(x, 0, 6.2) for x in (4., 13., 22., 31.)], 20., 2.)
    x0, x1, y0, y1 = STAIR
    h.rail(m, (x0, y0-.08), (x1, y0-.08), 0)
    h.rail(m, (x0, y1+.08), (x1, y1+.08), 0)
    h.rail(m, (x0-.08, y0), (x0-.08, y1), 0)
    m.box((x1-.1, y0-.3, 2.7), (x1+.1, y1+.3, 3.5), 'ink', 'metal', .04)
    m.print('b_down', (x1+.105, 10.5, 3.1), Y, Z, 3.0)
    for y in (y0-.2, y1+.2):
        m.block('Rib', (x1-.12, y-.12, 0), (x1+.12, y+.12, 3.6), 'orange', 'worn', .03)
    b.cage(m, 1.6, 6.0, 90)
    b.cage(m, 1.6, 7.2, 90)
    for i in range(16):
        m.loose((rnd.uniform(3, 30), rnd.uniform(-3, 1.6), .03))
    for _ in range(40):
        x, a = rnd.uniform(9, 31), 1.2+rnd.choice([-1, 1])*rnd.uniform(.34, .55)
        if not h.torn(x, a):
            b.hang(level, m, h.hull(x, a, True, 1.2), rnd.uniform(2, 9), rnd.choice(['rubber', 'orange', 'steel', 'copper']), .028, rnd.uniform(-.5, .5))


def draw(pens, level):
    h.vault(b.SHEET, pens)
    m = pens('floor')
    b.deck(m, (STAIR,), lambda x, y: x > 32.2+2.6*nz(y*.21, 6.))
    b.tracks(m, 0, 31.4, Z0+11*ROW+.67, 0., (0., 11.))
    b.dirt(m, 90, (0, 31), (-7, 4))
    b.boots(m, ((1., -1.8, 12., 1.4), (12., 1.2, 30., -1.), (20., .5, 25., -2.4), (4., 5., 12.4, 9.)))
    port(pens, level)
    starboard(pens, level)
    yard(pens, level)
    b.flood(level)
    b.ends(pens, ((0., 180, 1.6, 'b_c'),))
    for x in (14., 28.):
        level.light(tuple(TILT @ Vector((x, 4., 21.))), 'sky', 40.)


h.SUN = dict(way=TILT @ Vector((13., -2., 0)) - TILT @ h.hull(21., 1.2), energy=9., world=.10)
h.SHOTS = {n: (tuple(TILT @ Vector(e)), tuple(TILT @ Vector(t)), f) for n, (e, t, f) in {
    'yard': ((1.6, -1.9, 1.7), (20., .6, 3.4), 18), 'back': ((31., .9, 2.2), (12., -1., 3.4), 18), 'cutters': ((26.2, -4.4, 1.7), (17., 4., 4.4), 18), 'dominoes': ((9.2, -2.9, 1.7), (20., -9., 3.6), 18), 'stage': ((15.8, 2.6, 6.1), (30., 4.4, 5.), 18), 'stairs': ((2., 6.4, 1.7), (9., 11., .2), 18)}.items()}

if __name__ == '__main__':
    b.run('cryo_d', 'Block D of the cryo hall', draw)
