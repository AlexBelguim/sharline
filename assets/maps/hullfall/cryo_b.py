"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/cryo_b.py -- [--shots <folder> [name ...]]

Block B, the quiet end of the cryo hall: the salvagers have hardly been here, and it is the darkest. Its stacks are packed
tighter than anywhere: whole stacks stand on rails and roll together until they touch, with one lift's width left open on
each side; to get at another stack you roll them apart, by the wheel on its end or, with power, from the board. Aft of
them is the watch: a desk that looks down the nave, the coolant vessels, and the stair to Boarding."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import cryo_block as b
import hub as h
from cryo_block import AISLE, DD, ROW, TILT, W, X, Y, Z, Z0, rnd
from mathutils import Vector
from math import cos, pi, sin

h.BASE = 210.-b.STEP*.75
h.torn = lambda x, a: False
b.LETTER, b.LIVE = 'B', .085
b.BURIED = lambda m, p: p.x > 33. and (m.T.to_3x3() @ Vector((0, -1, 0))).x > .5     # against block C's wall
STAIR = (2.9, 11.6, 9., 12.)                         # the hole in the deck
FIRST = 13.3                                       # where the first rolling stack stands
SEGS = ((5, 12), (7, 11), (6, 7))                     # cells along and rows up, from the nave out to the hull


def prints():
    p = _prints()
    for n, t, s in (('b_c', 'BLOCK C', 'KEEP CLEAR OF THE DOOR'), ('b_store', 'STORAGE', 'CREW ONLY'), ('b_watch', 'SLEEP WATCH', 'QUIET PLEASE'), ('b_down', 'BOARDING', 'ONE DECK DOWN')):
        q = p.new(n, 460, 110, 'ink').rect(0, 0, 1, .06, 'cream').rect(0, .94, 1, .06, 'cream')
        q.text(t, .05, .42, .44, 'cream').text(s, .05, .16, .15, 'amber', .9)
    p.new('b_roll', 260, 70, 'cream').text('TURN TO ROLL', .06, .3, .42, 'red')
    return p


_prints, b.prints = b.prints, prints


def unit(pens, name, x, side, faces, yaw=0., bay=0):
    """A stack that rolls: x is its low edge. `faces` says which of its long sides (toward the tail, toward the nose) can
    be seen; the others touch the next stack."""
    m = pens(name)
    # the stack's own x runs out from the nave; its front looks to the nose on the port side, to the tail on the other
    at, turn = ((x+DD, 4.1, .12), 90) if side > 0 else ((x, -4.1, .12), -90)
    front, back = (faces[1], faces[0]) if side > 0 else (faces[0], faces[1])
    with m.at(at, turn+yaw):
        u = 0.
        for cols, rows in SEGS:
            with m.at((u, 0, 0)):
                b.stack(m, cols, rows, True, None, -.16, faces=(front, back))
                for y, on in ((0, front), (DD, back)):
                    if on and cols == 7:
                        with m.at((0, 0, 0) if y == 0 else (cols*W, DD, 0), 0 if y == 0 else 180):
                            b.ladder_rail(m, cols*W, Z0+(rows-1)*ROW+.62)
                            b.ladder(m, 2.4, Z0+(rows-1)*ROW+.62)
            u += cols*W
        for v in (.7, DD-.7):                                                   # its trucks
            for k in range(6):
                m.box((1.+k*3.6, v-.45, -.12), (1.7+k*3.6, v+.45, .10), 'amber', 'worn', .03)
        with m.at((-.16, DD/2, 1.25)):                                          # the wheel you turn, and the bay's plate over it
            m.lathe((0, 0, 0), [(0, .13, 'plumb', 'metal'), (.12, .13, 'plumb', 'metal'), (.14, .05, 'steel', 'metal'), (.26, .05, 'steel', 'metal')], 'steel', 'metal', 12, -X)
            n = 16
            q = [Vector((-.24, .40*cos(i*2*pi/n), .40*sin(i*2*pi/n))) for i in range(n)]
            for i in range(n):
                m.tube(q[i], q[(i+1) % n], .028, 'amber', 'worn', 7)
            for i in range(0, n, 4):
                m.bar((-.24, 0, 0), q[i], .035, .035, 'steel', 'metal')
        m.box((-.12, DD/2-.30, 2.2), (-.05, DD/2+.30, 3.6), 'ink', 'metal', .01)
        m.print(f'bay{bay % 4}', (-.125, DD/2, 2.9), -Y, Z, .5)
        m.print('b_roll', (-.09, DD/2, 1.86), -Y, Z, .7)
    return m


def stacks(pens, level):
    """Three rolling stacks a side: to port the way is open behind the first, to starboard behind the second."""
    m = pens('rails')
    for side in (1, -1):
        for y in (5.2, 10.4, 16., 23.2):
            m.box((12.6, side*y-.16, .001), (34.7, side*y+.16, .008), 'ink', 'paint', 0., 'e')
            m.bar((12.6, side*y, .03), (34.7, side*y, .03), .08, .06, 'steel', 'metal', ends=False)
    for side, gap in ((1, 1), (-1, 2)):
        x = FIRST
        for i in range(3):
            if i == gap:
                n = pens(f'aisle{side}')
                with n.at((x+AISLE/2, side*4.1, 0), side*90):
                    u = 0.
                    for k, (cols, rows) in enumerate(SEGS):
                        top = Z0+(rows-1)*ROW+.74
                        b.tracks(n, u, u+cols*W, top+.05)
                        if k == 1:
                            b.lid(n, u+5.6)
                            b.lift(n, u+(2.2 if side > 0 else 4.6), 4.6 if side > 0 else 2.9, top, 0, 0 if side > 0 else 180, .0, 'pod_live' if side > 0 else 'pod_a')
                        u += cols*W
                x += AISLE
            unit(pens, f'unit{side}{i}', x, side, (i == 0 or i == gap, i == 2 or i+1 == gap), 1.3 if (side, i) == (-1, 2) else 0., i+(4 if side < 0 else 0))
            x += DD+.12


def watch(pens, level):
    """Aft of the stacks: the desk, the vessels, the things people handed in, and the stair down."""
    m = pens('watch')
    for i in range(7):                                                          # the desk, a bow of dead screens
        a = (i-3)*17.*pi/180
        with m.at((2.6+4.6*cos(a), 5.0*sin(a), 0), (i-3)*17.+90):
            h.desk(m, 0, 0, 0, i == 4, 1.4)
    for y, t, f in ((-1.6, 30, False), (1.2, -20, False), (-3.4, 80, True)):
        h.chair(m, 5.4, y, t+90, 'seatb', f)
    m.box((7.55, -4.2, 5.2), (7.75, 4.2, 6.2), 'ink', 'metal', .05)               # its board hangs over it
    m.print('b_watch', (7.76, 0, 5.7), Y, Z, 5.0)
    m.print('b_watch', (7.54, 0, 5.7), -Y, Z, 5.0)
    for s in (-3.6, 3.6):
        m.bar((7.65, s, 6.2), (7.65, s*1.1, 19.), .06, .06, 'steel', 'metal')
    for s in (-1, 1):                                                           # coolant vessels, in two sizes
        for x, y, r, z in ((3.2, 15.0, 1.6, 9.), (7.4, 15.0, 1.6, 9.), (5.3, 19.4, 1.9, 7.), (9.9, 19.6, 1.5, 7.), (2.4, 23.6, 1.3, 5.), (6.6, 24., 1.5, 5.)):
            y *= s
            m.solid('Machinery', (x-r*.8, y-r*.8, 0), (x+r*.8, y+r*.8, z))
            ring = [(0, r*1.12, 'plumb', 'metal'), (.25, r*1.12, 'plumb', 'metal'), (.35, r, 'bone', 'worn')]
            for k in range(1, 4):
                q = z*k/4
                ring += [(q-.12, r, 'bone', 'worn'), (q-.10, r*1.06, 'amber', 'worn'), (q+.10, r*1.06, 'amber', 'worn'), (q+.12, r, 'bone', 'worn')]
            m.lathe((x, y, 0), ring+[(z-.7, r, 'bone', 'worn'), (z-.1, r*.6, 'bone', 'worn'), (z, .3, 'plumb', 'metal'), (z+.1, 0, 'plumb', 'metal')], 'bone', 'worn', 24)
            m.pipe([(x, y, z), (x, y, z+1.), (x+1., y-s*1.4, z+1.5), (12.4, y-s*2., z+1.6)], .16, 'mint', 'worn', 9)
            for k in range(5):
                a = k*1.3
                m.splat((x+cos(a)*r*1.02, y+sin(a)*r*1.02, .6+k*.2), (-sin(a), cos(a), 0), Z, .3, 'frost' if k % 2 else 'mud', 'soft', 13, k, jag=.6)
    x0, x1, y0, y1 = STAIR
    h.rail(m, (x0, y0-.08), (x1, y0-.08), 0)
    h.rail(m, (x0, y1+.08), (x1, y1+.08), 0)
    h.rail(m, (x1+.08, y0), (x1+.08, y1), 0)
    m.box((x0-.1, y0-.3, 2.7), (x0+.1, y1+.3, 3.5), 'ink', 'metal', .04)
    m.print('b_down', (x0-.105, 10.5, 3.1), -Y, Z, 3.0)
    for y in (y0-.2, y1+.2):
        m.block('Rib', (x0-.12, y-.12, 0), (x0+.12, y+.12, 3.6), 'orange', 'worn', .03)
    with m.at((0, 0, 0), 180):                                                   # what the sleepers handed in, starboard
        h.lockers(m, -11.4, 9.2, 8, 'teal')
        h.lockers(m, -7.0, 9.2, 8, 'mint')
    for x, yaw in ((3.4, 2), (4.6, -3), (5.8, 1), (7.0, 0)):
        b.cage(m, x, -6.7, yaw)
    for x, y, a, t in ((7.6, -8.0, 20, 'luggage'), (5.0, -8.3, -50, 'teal')):
        b.bag(m, x, y, a, t, t == 'teal')
    b.board(m, 11.9, 6.6, 90)
    m.mains([(x, 0, 6.2) for x in (4., 13., 22., 31.)], 20., 2.)
    b.lamp(m, 10.4, -6.8, 200, 1.6)                                                # one salvager came as far as this
    b.crate(m, 11.4, -7.6, 15, tint='olive', open_=True)
    for i in range(16):
        b.cloth(m, rnd.uniform(9, 33), rnd.uniform(-3.4, 2.6), rnd.choice(['cloth1', 'cloth2', 'cloth3', 'white']), rnd.uniform(.18, .38))
    for i in range(18):
        m.sheet(rnd.choice(['photo', 'kidsun', 'paper']), (rnd.uniform(3, 32), rnd.uniform(-3.6, 3.), .014+rnd.random()*.004), X, Y, .18, rnd.random()*6)
    b.pod_at(m, 19.6, -1.6, 0, 70, 0, 0, 'pod_live')
    b.pod_at(m, 27.4, 1.4, 0, 160, 0, 0, 'pod_a')
    b.pod_at(m, 30.2, -2.3, 0, 12, 0, 0, 'pod_c')
    for i in range(14):
        m.loose((rnd.uniform(10, 33), rnd.uniform(-3, 3), .03))
    b.lift(m, 23.6, 6.4, Z0+11*ROW+.62, 0, 90, 0., 'pod_a')
    level.light(tuple(TILT @ Vector((23.6, 0., 5.2))), 'alarm', 7.)
    for x, y, z in ((5., 0., 4.), (8., 14., 4.), (7., -10., 4.), (13., 6., 4.), (17., 0., 5.), (30., -3., 5.), (22., 18., 4.)):                    # the emergency strips that still have charge
        m.light((x, y, z), 'service', 14.)


def draw(pens, level):
    h.vault(b.SHEET, pens)
    m = pens('floor')
    b.deck(m, (STAIR,))
    b.tracks(m, 12.4, 34.8, Z0+11*ROW+.67)
    b.lid(m, 16.4)
    b.dirt(m, 40, (0, 34.8), (-7, 4))
    b.boots(m, ((11., -5.8, 14., -1.), (14., -1., 24., 1.)))
    stacks(pens, level)
    watch(pens, level)
    b.flood(level)
    b.ends(pens, ((34.8, 0, 1.6, 'b_c'), (0., 180, 1.6, 'b_store')))


h.SUN = dict(way=(0, 0, -1), energy=0., world=.13)
h.SHOTS = {n: (tuple(TILT @ Vector(e)), tuple(TILT @ Vector(t)), f) for n, (e, t, f) in {
    'watch': ((1.2, -3.6, 1.7), (16., 3., 3.8), 18), 'nave': ((12.6, 1.6, 1.7), (30, -1.4, 4.), 18), 'rolling': ((17.4, -2.6, 1.7), (21.6, 9., 3.2), 18), 'aisle': ((20.6, 5.2, 1.65), (20.6, 17., 3.), 18), 'vessels': ((11.8, 7.2, 1.7), (3.6, 15.6, 3.2), 18), 'things': ((11.9, -8.0, 1.7), (3., -8.2, 1.2), 18)}.items()}

if __name__ == '__main__':
    b.run('cryo_b', 'Block B of the cryo hall', draw)
