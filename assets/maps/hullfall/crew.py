"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/crew.py -- [--shots <folder> [name ...]]

The crew decks of the LONG PATIENCE, between her hub and her cockpit: a village for the people who would have stayed awake.
A street three storeys high runs down the middle of it, eating, washing, swimming and mending on the ground, a hundred and
seventy cabins on two floors over that. It is as they left it for the crew that never came aboard: beds made, name plates
blank. Then it fell out of the sky, and the salvagers have been through the half nearest the tear.

Frame: metres, x toward the nose from the tear (the cockpit's own bulkhead stands at 92.8), y to port, z up from the
street, which is level with the captain's deck."""
import sys
from math import atan2, cos, hypot, pi, sin
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import hub_wreck as w
import cryo_block as b
import hub as h
from cryo_block import TILT, X, Y, Z, nz
from hub import C, ShipPen, fk
from mathutils import Vector

rnd = w.rnd
h.BASE, h.LEN = 366.4, 92.8
END = 92.8
h.stripped = lambda x: min(max((34-x)/50, .12), .6)
h.HATCHES, h.WELLS = [], []
h.low_torn = lambda x, a: False
h.torn = lambda x, a: ((x-51)/10)**2+((a-1.45)/.27)**2+.55*nz(x*.17, a*4, 2.) < 1
C.update(fk.hexes(foam='c9a368'))
LV = (0., 5.2, 8.7, 12.2)                              # the street, two floors of cabins, and the loft over them
SIDE, GAL, ROW_A, LANE, ROW_B, OUT = 7., 4.4, 6.6, 13., 15.2, 21.6
CAB, FIRST, N_CAB = 3.8, 2.4, 22
LOBBY = FIRST+CAB*N_CAB                                 # 86: from here to the cockpit's wall it is open across her
HOLE = (45., 57., -4.4, 4.4)                            # in the street's ceiling, under the one in her back
FELL = (44., 54.)                                       # the starboard gallery that came down
PROTO = {}


def proto(name, draw):
    """Something drawn once and put in many places, its solids and what can be searched with it."""
    m = ShipPen(b.SHEET)
    lists = (ShipPen.solids, ShipPen.loot, ShipPen.lamps)
    keep = [len(v) for v in lists]
    draw(m)
    PROTO[name] = [v[n:] for v, n in zip(lists, keep)]
    for v, n in zip(lists, keep):
        del v[n:]
    b.STAMPS[name] = (name, m, [])


def put(m, name):
    b.put(m, name)
    q = m.T.to_3x3()
    solids, loot, lamps = PROTO[name]
    for s in solids:
        ShipPen.solids.append({**s, 'o': tuple(m.T @ Vector(s['o'])), 'u': tuple(q @ Vector(s['u'])), 'v': tuple(q @ Vector(s['v']))})
    for k, p, yaw in loot:
        f = q @ Vector((cos(yaw*pi/180), sin(yaw*pi/180), 0))
        ShipPen.loot.append((k, tuple(m.T @ Vector(p)), atan2(f.y, f.x)*180/pi if k != 'loose' else 0.))
    for k, p, r in lamps:
        ShipPen.lamps.append((k, tuple(m.T @ Vector(p)), r))


# ------------------------------------------------------------------------------------------------ a cabin
CH = 3.1                                                # its height inside


def cabin_shell(m, tint, door='open'):
    """3.8 x 6.4 m: its front at y 0, moulded walls, a round window beside the door, its back to the lane behind it."""
    d = 6.4
    hole = [(.5, 1.6, 0, 2.2)]
    if door == 'shut':
        m.solid('Bulkhead', (0, 0, 0), (CAB, d, CH))
    else:
        for lo, hi in (((0, 0, 0), (.5, .16, CH)), ((1.6, 0, 0), (CAB, .16, CH)), ((.5, 0, 2.2), (1.6, .16, CH)), ((0, .16, 0), (.07, d, CH)), ((CAB-.07, .16, 0), (CAB, d, CH)), ((0, d-.16, 0), (CAB, d, CH))):
            m.solid('Bulkhead', lo, hi)
        m.box((.01, .10, 0), (.06, d-.06, CH), 'char', 'paint', 0.)
        m.box((CAB-.06, .10, 0), (CAB-.01, d-.06, CH), 'char', 'paint', 0.)
    for y, n in ((.03, -Y), (d-.03, Y)):                    # what the gallery and the lane see: the front, and its back
        right = Z.cross(n)
        front = n.y < 0
        spans = [(0., .44), (1.66, CAB)] if front else [(0., 1.9), (1.9, CAB)]
        for x0, x1 in spans:
            c = (x0+x1)/2
            m.box((x0, min(y, y+.05*-n.y), 0), (x1, max(y, y+.05*-n.y), CH), 'char', 'paint', 0.)
            m.pan((c, y, .14), right, Z, x1-x0-.02, .24, 'kick', 'paint', .05, .02)
            m.pan((c, y, .70), right, Z, x1-x0-.02, .84, tint, 'worn', .045, .035)
            m.pan((c, y, 2.12), right, Z, x1-x0-.02, 1.92, 'cream2', 'worn', .04, .05, k=.95)
        if front:
            m.box((.44, y, 2.2), (1.66, y+.05, CH), 'char', 'paint', 0.)
            m.pan((1.05, y, 2.64), right, Z, 1.2, .84, tint, 'worn', .045, .05)
            for x in (.47, 1.63):
                m.bar((x, .08, 0), (x, .08, 2.24), .08, .22, 'brass', 'worn', up=Y, r=.02)
            m.bar((.43, .08, 2.22), (1.67, .08, 2.22), .22, .08, 'brass', 'worn', r=.02)
            m.lathe((2.72, y-.03, 1.72), [(0, .44), (.05, .44), (.07, .36), (.02, .35)], 'brass', 'metal', 20, -Y)   # the window
            m.lathe((2.72, y-.045, 1.72), [(0, .35), (.004, 0)], (.05, .07, .10), 'water', 20, -Y)
            m.box((1.74, y-.075, 1.42), (2.12, y-.04, 1.58), 'bone', 'worn', .008)                               # the name plate, blank
            m.box((1.80, y-.08, 1.10), (1.96, y-.04, 1.30), 'black', 'paint', .008)
    if door == 'shut':
        m.box((.50, .06, .02), (1.60, .12, 2.18), tint, 'worn', .03)
        m.pan((1.05, .06, .62), X, Z, .9, .95, 'cream2', 'worn', .03, .06)
        m.pan((1.05, .06, 1.66), X, Z, .9, .85, 'cream2', 'worn', .03, .06)
        m.bar((1.44, .0, .95), (1.44, .0, 1.25), .04, .05, 'brass', 'metal')
        return
    f = {'open': (.10, 0.), 'half': (.30, 0.), 'off': (.0, 0.)}[door]          # a sliding leaf, in its pocket or half out
    if door != 'off':
        m.box((.50, .11, .02), (.50+f[0], .15, 2.18), 'cream2', 'worn', .01)
        if door == 'half':
            m.solid('Bulkhead', (.5, .08, 0), (.5+f[0], .16, 2.2))
    for y in (d-.11,):
        m.pan((CAB/2, y, 1.55), X, Z, CAB-.16, CH-.08, 'shellb', 'worn', .04, .08, k=.9)
    for x, n in ((.06, X), (CAB-.06, -X)):
        for k in range(3):
            y = .2+(k+.5)*2.
            m.pan((x, y, .62), Z.cross(n), Z, 1.96, 1.16, tint, 'worn', .035, .05, k=.95)
            m.pan((x, y, 2.14), Z.cross(n), Z, 1.96, 1.80, 'shell', 'worn', .035, .06, k=.92)
    m.pan((1.05, .17, 2.64), -X, Z, 1.2, .8, 'shell', 'worn', .02, .05, k=.8)
    m.pan((2.72, .17, 1.55), -X, Z, 2.0, 3.0, 'shell', 'worn', .02, .05, k=.8)
    m.lathe((2.72, .20, 1.72), [(0, .42), (.03, .42), (.05, .34), (.0, .33)], 'brass', 'metal', 20, Y)
    m.lathe((2.72, .195, 1.72), [(0, .34), (.004, 0)], (.05, .07, .10), 'water', 20, Y)
    m.face([(0, .1, .004), (CAB, .1, .004), (CAB, d-.1, .004), (0, d-.1, .004)], Z, 'soft', rnd.choice(['deep', 'plumb', 'brown']), X, k=.8)
    m.pan((CAB/2, d/2, CH-.01), X, -Y, CAB-.1, d-.2, 'shell', 'worn', .04, .14, k=.8)
    m.tube((CAB/2, d/2, CH-.05), (CAB/2, d/2, CH-.09), .26, 'plumb', 'paint', 14)


def cabin(name, tint, door, inside):
    def draw(m):
        cabin_shell(m, tint, door)
        if inside:
            with m.at((0, .2, 0)):
                inside(m)
    proto(name, draw)


def shelf_things(m, x0, x1, y, z):
    x = x0
    while x < x1-.12:
        k = rnd.random()
        s = rnd.uniform(.04, .10)
        if k < .5:
            m.box((x, y-.12, z), (x+s*.6, y+.05, z+rnd.uniform(.16, .26)), rnd.choice(['orange', 'teal', 'navy', 'amber', 'cream2', 'coral']), 'soft', .004)
        elif k < .7:
            m.lathe((x+.05, y-.04, z), [(0, .04), (.10, .05), (.12, .02)], rnd.choice(['mint', 'bone', 'coral']), 'paint', 10)
        x += s+rnd.uniform(.01, .08)


def wall_shelf(m, x0, x1, y, z, things=True):
    m.box((x0, y-.22, z-.03), (x1, y, z), 'wood', 'wood', .008)
    if things:
        shelf_things(m, x0+.04, x1-.04, y-.05, z)


def made(m):
    """Nobody has ever slept here."""
    h.bed(m, 1.05, 5.3, 0, 'cream')
    wall_shelf(m, .2, 1.9, 6.0, 1.75)
    h.lockers(m, 2.3, 5.9, 3, 'mint')
    with m.at((3.55, 2.6, 0), -90):
        h.desk(m, 0, 0, 0)
    h.chair(m, 2.7, 2.5, -90, 'seat')
    m.lathe((2.2, 3.6, .006), [(0, .75), (.012, .74), (.014, 0)], 'coral', 'soft', 24)
    m.loose((.6, 4.2, .5))


def double(m):
    h.bed(m, 1.7, 5.1, 0, 'cloth3', True)
    wall_shelf(m, .4, 3.4, 6.0, 1.9)
    with m.at((.35, 2.4, 0), 90):
        h.shelves(m, 0, 0, 1.6, 2.0, .6, 'brown', 'cabinet')
    h.sofa(m, 3.3, 2.2, 1.6, -90, 'seatb')
    b.cloth(m, 1.9, 3.2, 'cloth2')
    b.shoes(m, 2.3, 3.9, 30)
    m.loose((2.9, 3.6, .03))


def tossed(m):
    """The fall emptied it onto its own floor."""
    with m.at((2.5, 4.4, .16), 12, 3, 4):
        m.box((-.95, -.45, 0), (.95, .45, .16), 'cream2', 'soft', .05)
    h.bed(m, .75, 4.9, 90, 'ice')
    for _ in range(6):
        b.cloth(m, rnd.uniform(.8, 3.), rnd.uniform(1., 4.4), rnd.choice(['cloth1', 'cloth2', 'cloth4', 'white']), rnd.uniform(.2, .4))
    with m.at((2.9, 2.0, .42), 60, 0, 90):
        h.shelves(m, 0, 0, 1.2, 1.7, .0, 'shell', 'shelf', .4)
    b.bag(m, 1.5, 1.7, 24, 'luggage', True)
    m.solid('Pod', (1.2, 1.47, 0), (1.8, 1.93, .2))
    m.holds('luggage', (1.5, 1.45, .15))
    for _ in range(6):
        m.sheet('paper', (rnd.uniform(.5, 3.3), rnd.uniform(.6, 5.), .02), X, Y, .2, rnd.random()*6)
    m.loose((1.2, 3., .03))


def broken_in(m):
    """Its ceiling is down across it, and the lagging with it."""
    with m.at((1.9, 3.6, 1.5), 4, 24, 0):
        m.box((-1.7, -2.4, -.05), (1.8, 2.3, .03), 'shell', 'worn', .02)
        m.box((-1.6, -2.3, -.11), (1.7, 2.2, -.05), 'foam', 'soft', .02)
    m.solid('Hull', (.1, 2.0, 0), (1.5, 6., 2.0))
    for k in range(4):
        x = .5+k*.9
        m.pipe([(x, 2.+k*.7, 3.05), (x+.1, 2.1+k*.7, 2.2), (x+.3, 1.9+k*.7, 1.5-.1*k)], .02, rnd.choice(['orange', 'copper', 'rubber']), 'soft', 5)
    w.rubble(m, 2.4, 1.6, 1.2, 14)
    h.lockers(m, 2.4, 5.9, 2, 'orange')
    m.loose((3., 1.4, .03))


def lived(m):
    """A salvager's: the bed slept in, a lamp, a week of tins."""
    h.bed(m, 1.05, 5.3, 0, 'cloth4')
    b.cloth(m, 1.4, 4., 'cloth1', .5)
    h.crate(m, 2.9, 5.4, 6, tint='olive', open_=True)
    h.crate(m, 2.8, 3.2, 80, .9, .6, .5, 'orange')
    m.tube((2.8, 3.2, .5), (2.8, 3.2, .68), .07, 'amber', 'metal', 10)
    m.lathe((2.8, 3.2, .68), [(0, .05), (.02, .06), (.10, .06), (.12, .03)], (1., .82, .5), 'lamp', 10)
    m.light((2.8, 3.1, 1.), 'fire', 5.)
    for _ in range(11):
        x, y = rnd.uniform(1.8, 3.4), rnd.uniform(1.4, 4.6)
        m.tube((x, y, 0), (x, y, .11), .04, rnd.choice(['steel', 'coral', 'teal', 'amber']), 'metal', 8)
    m.print('chalk0', (.10, 2.6, 1.7), Y, Z, 1.2)
    m.loose((1.9, 2.2, .03))
    m.loose((3.2, 1.2, .03))


def green(m):
    """Somebody on the ground crew grew things in it while she was built. Two of them are still going."""
    for i, (x, y) in enumerate(((.5, 5.6), (1.3, 5.7), (3.3, 5.5), (3.4, 4.4), (.45, 4.2))):
        m.lathe((x, y, 0), [(0, .16), (.30, .22), (.34, .22), (.33, .18), (.30, .0)], 'rust' if i % 2 else 'bone', 'worn', 12)
        h.plant(m, x, y, .3, rnd.uniform(.7, 1.5), i in (0, 3), .5)
    with m.at((3.55, 2.2, 0), -90):
        h.desk(m, 0, 0, 0)
    h.sofa(m, .6, 2.2, 1.6, 90, 'seat')
    wall_shelf(m, 1.7, 2.9, 6.0, 1.5)
    m.loose((1.8, 3.6, .03))


KINDS = [('made', 'mint', 'half', made), ('double', 'lilac', 'open', double), ('tossed', 'orange', 'half', tossed), ('broken_in', 'teal', 'off', broken_in), ('lived', 'orange', 'open', lived), ('green', 'mint', 'open', green)]


def suit(m):
    """A crew suit on its stand: hard shell, a bubble of glass, soft joints, the pack behind. Never worn."""
    m.solid('Machinery', (-.42, -.34, 0), (.42, .40, 2.1))
    m.box((-.44, -.36, 0), (.44, .42, .08), 'kick', 'worn', .02)
    m.bar((0, .34, .08), (0, .34, 2.05), .10, .06, 'plumb', 'metal')
    t = 'cream2'
    for s in (-1, 1):
        m.lathe((s*.15, 0, .08), [(0, .10), (.06, .13), (.12, .12), (.45, .115, 'bone'), (.50, .125, 'orange'), (.56, .115, 'orange'), (.60, .12), (.88, .14)], t, 'soft', 12)
        m.box((s*.15-.09, -.20, .08), (s*.15+.09, .10, .19), 'kick', 'soft', .04)
        m.pipe([(s*.30, 0, 1.52), (s*.44, -.03, 1.30), (s*.47, -.06, 1.08), (s*.44, -.14, .86)], .085, t, 'soft', 10)
        m.ball((s*.44, -.03, 1.30), .10, 'orange', 'soft', 10)
        m.ball((s*.43, -.17, .80), .075, 'kick', 'soft', 8)
        m.ball((s*.29, 0, 1.52), .125, t, 'worn', 10)
    m.lathe((0, 0, .92), [(0, .22), (.08, .25, 'orange'), (.14, .24, 'orange'), (.20, .27), (.55, .30), (.68, .24), (.72, .20)], t, 'worn', 14)
    m.box((-.15, -.33, 1.18), (.15, -.24, 1.42), 'plumb', 'worn', .02)
    for i in range(3):
        m.box((-.11+i*.08, -.345, 1.30), (-.06+i*.08, -.33, 1.36), ('red', 'amber', 'mint')[i], 'paint', .004)
    m.lathe((0, -.01, 1.62), [(0, .21, 'brass', 'metal'), (.05, .21, 'brass', 'metal'), (.06, .19), (.16, .225), (.30, .19), (.38, .10), (.41, 0)], (.06, .09, .13), 'water', 18)
    m.box((-.24, .20, 1.02), (.24, .42, 1.72), 'bone', 'worn', .06)


def protos():
    for n, tint, door, f in KINDS:
        cabin(n, tint, door, f)
    cabin('shut', 'mint', 'shut', None)
    cabin('shut2', 'lilac', 'shut', None)
    proto('suit', suit)


# ------------------------------------------------------------------------------------------------ decks and walls
def street(pens):
    for x0 in range(0, 93, 12):
        m = pens(f'street_{x0//12}')
        x1 = min(x0+12, END)
        pool = [(44., 60., 11., 20.)] if x0 < 60 and x1 > 44 else []
        h.slab(m, (x0, x1), (-OUT-2.4, OUT+2.4), 0., pool, under='')
        for i in range(int((x1-x0)/1.2)):                                     # the runner down its middle
            x = x0+i*1.2
            m.face([(x, -1.5, .006), (x+1.16, -1.5, .006), (x+1.16, 1.5, .006), (x, 1.5, .006)], Z, 'soft', 'orange' if i % 5 else 'cream2', X, k=.55+.2*nz(x*.4, 1, 1))
    m = pens('street_dirt')
    w.grime(m, 260, (0, 60), (-7, 7))
    w.grime(m, 60, (60, 92), (-7, 7))
    b.boots(m, ((0., .6, 24., -1.2), (24., -1.2, 43., -4.2), (30., 1., 34., 7.)))


def floors(pens):
    """The galleries and the lanes with the cabins on them, twice; and the loft's floor over it all."""
    for lev in (1, 2):
        z = LV[lev]
        for s in (-1, 1):
            m = pens(f'gallery_{lev}_{"p" if s > 0 else "s"}')
            yy = lambda a, c: (min(s*a, s*c), max(s*a, s*c))
            fell = lev == 1 and s < 0
            h.slab(m, (.3, END), yy(ROW_A, OUT+.3), z, [(LOBBY+.6, LOBBY+3.0, *yy(8., 16.3))] if lev == 1 else [(LOBBY+3.4, LOBBY+5.8, *yy(10.3, 16.)), ])
            runs = [(.3, FELL[0]), (FELL[1], END)] if fell else [(.3, 47.), (52., END)] if lev == 2 and s > 0 else [(.3, END)]
            for a, c in runs:
                h.slab(m, (a, c), yy(GAL, ROW_A), z)
                m.bar((a, s*(GAL-.05), z-.22), (c, s*(GAL-.05), z-.22), .16, .46, 'shell', 'worn', r=.06)
                gaps = [(q-a-.1, q-a+2.5) for q in ((30., 66.) if lev == 1 else (74.,))]
                h.rail(m, (a+.1, s*(GAL+.12)), (c, s*(GAL+.12)), z, gaps, .07)
            for a, c in zip([r[1] for r in runs], [r[0] for r in runs[1:]]):      # torn edges
                for x, way in ((a, 1), (c, -1)):
                    for k in range(5):
                        y = s*(GAL+.2+k*.5)
                        m.bar((x, y, z-.2), (x+way*rnd.uniform(.3, 1.6), y+rnd.uniform(-.3, .3), z-.2-rnd.random()*.7), .10, .20, rnd.choice(['plumb', 'rust', 'kick']), 'metal')
            # what closes the floor off outside, and the lobby's rails round the stair
            h.wall(m, 'x', (.3, END), (min(s*OUT, s*(OUT+.3)), max(s*OUT, s*(OUT+.3))), (z, z+CH), (), 'teal', 'a' if s > 0 else 'b', 'cream2')
            hx, hy = ((LOBBY+.6, LOBBY+3.0), (8., 16.3)) if lev == 1 else ((LOBBY+3.4, LOBBY+5.8), (10.3, 16.))
            for x in hx:
                h.rail(m, (x, s*hy[0]), (x, s*hy[1]), z)
            h.rail(m, (hx[0], s*(hy[0] if lev == 1 else hy[1])), (hx[1], s*(hy[0] if lev == 1 else hy[1])), z)
    m = pens('bridges')
    for lev, x in ((1, 30.), (1, 66.), (2, 74.)):
        h.slab(m, (x, x+2.4), (-GAL, GAL), LV[lev])
        for d in (.08, 2.32):
            h.rail(m, (x+d, -GAL), (x+d, GAL), LV[lev], (), .05)
    m = pens('loft')
    z = LV[3]
    for x0 in range(0, 93, 12):
        x1 = min(x0+12, END)
        e = max(b.half(x0+.1, z+1), b.half(x1-.1, z+1))+.6
        cuts = [HOLE] if x0 < HOLE[1] and x1 > HOLE[0] else []
        for y0, y1 in ((-GAL-2.3, GAL+2.3),):
            h.slab(m, (x0, x1), (y0, y1), z, cuts)
        for s in (-1, 1):
            lo, hi = min(s*(GAL+2.3), s*e), max(s*(GAL+2.3), s*e)
            m.solid('Deck', (x0, lo, z-.4), (x1, hi, z))
            m.box((x0, lo, z-.4), (x1, hi, z-.02), 'plumb', 'worn', 0.)
            m.face([(x0, lo, z), (x1, lo, z), (x1, hi, z), (x0, hi, z)], Z, 'plate', 'floorb', X, k=.6)
    for k in range(34):
        a = rnd.random()*2*pi
        x, y = (HOLE[0]+HOLE[1])/2+cos(a)*6., sin(a)*4.4
        x, y = min(max(x, HOLE[0]), HOLE[1]), min(max(y, HOLE[2]), HOLE[3])
        m.bar((x, y, z-.2), (x-cos(a)*rnd.uniform(.5, 2.), y-sin(a)*rnd.uniform(.3, 1.4), z-.3-rnd.random()*1.2), .09, .18, rnd.choice(['plumb', 'rust', 'kick']), 'metal')
    for i in range(12):                                                         # spare stores in the loft
        x, y = 4+i*7.4, rnd.choice([-1, 1])*rnd.uniform(9, 17)
        if i % 3 == 0:
            with m.at((0, 0, z)):
                h.shelves(m, x, y, 2.4, 2.1, .7, 'plumb', 'cabinet')
        else:
            h.crate(m, x, y, rnd.uniform(-30, 30), tint=rnd.choice(['olive', 'orange', 'steel']), z=z)
    for i in range(int(END/5.8)):
        for s in (-1, 1):
            m.tube((i*5.8, s*5.4, z+3.4), (i*5.8+5.7, s*5.4, z+3.4), .30, 'bone', 'worn', 12, ends=False)
            m.bar((i*5.8+.2, s*5.4, z), (i*5.8+.2, s*5.4, z+3.1), .12, .12, 'plumb', 'worn')
            m.solid('Machinery', (i*5.8+.1, s*5.4-.1, z), (i*5.8+.3, s*5.4+.1, z+3.7))


def way_up(pens):
    m = pens('stairs')
    for s in (-1, 1):
        with m.at((0, 0, 0), 90 if s > 0 else -90):                               # its x runs outboard, its y is the ship's -x or x
            f = (lambda a, c: (-c, -a)) if s > 0 else (lambda a, c: (a, c))
            h.stair(m, (8., 16.2), f(LOBBY+.7, LOBBY+2.9), 0., LV[1], 'PosX', 'orange')
            h.stair(m, (10.4, 16.), f(LOBBY+3.5, LOBBY+5.7), LV[1], LV[2], 'NegX', 'orange')
    # the gallery that came down: a ramp now, its rail still on it
    x0, x1 = FELL
    y0, y1 = -ROW_A+.1, -GAL
    m.solid('Stair', (x0-.1, y0, -.3), (x1, y1, LV[1]), 'NegX', .4)
    n = 5
    for i in range(n):
        a, c = i/n, (i+1)/n
        p, q = Vector((x0+(x1-x0)*a, (y0+y1)/2, LV[1]*(1-a)-.2)), Vector((x0+(x1-x0)*c-.06, (y0+y1)/2, LV[1]*(1-c)-.2))
        m.bar(p, q, y1-y0, .36, 'shell', 'worn', r=.02)
        m.bar(p+Z*.19, q+Z*.19, y1-y0-.1, .03, 'floor', 'deck')
        if i in (0, 1, 3):
            for g in (.25, 1.7):
                o = p.lerp(q, g/2.2)+Y*((y1-y0)/2-.1)+Z*.2
                m.bar(o, o+Vector((.45, .25, .95)), .07, .10, 'bone', 'worn')
    w.rubble(m, x1+.6, -5.4, 1.6, 40)
    for i in range(5):
        w.panel(m, x1+rnd.uniform(-1, 3), -5.4+rnd.uniform(-1, 2.6), rnd.uniform(.5, 1.2))


def cabins(pens):
    m = pens('cabins')
    order = [k[0] for k in KINDS]
    for lev in (1, 2):
        for s in (-1, 1):
            for r, front in enumerate((ROW_A, ROW_B)):
                k = lev*7+r*3+(s > 0)*5
                for i in range(N_CAB):
                    x = FIRST+i*CAB
                    q = (i*5+k*3+i//4) % 11
                    near = x < 40
                    if q < (6 if near else 4):
                        n = order[(i*7+k+i//6) % 6]
                        if n == 'lived' and not near:
                            n = 'made'
                    else:
                        n = 'shut' if (i+k) % 3 else 'shut2'
                    o = (x, s*front, LV[lev]) if s > 0 else (x+CAB, -front, LV[lev])
                    with m.at(o, 0 if s > 0 else 180):
                        put(m, n)


def rooms(pens):
    """The ground floor's fronts along the street and the walls between its rooms."""
    port = [('mess', FIRST, 28., 'orange', 2), ('galley', 28., 40., 'mint', 1), ('pool', 40., 66., 'teal', 2), ('sick', 66., LOBBY, 'mint', 1)]
    star = [('club', FIRST, 22., 'plumb', 1), ('wash', 22., 34., 'lilac', 1), ('suits', 34., 58., 'orange', 2), ('works', 58., 72., 'olive', 1), ('stores', 72., LOBBY, 'teal', 1)]
    top = LV[1]-.4
    for s, row in ((1, port), (-1, star)):
        for j, (n, x0, x1, tint, doors) in enumerate(row):
            m = pens(f'room_{n}')
            fr = (min(s*SIDE, s*(SIDE+.25)), max(s*SIDE, s*(SIDE+.25)))
            ds = [(x0+x1)/2] if doors == 1 else [x0+(x1-x0)*.24, x0+(x1-x0)*.76]
            holes = [(d-1.2, d+1.2, 0, 2.7) for d in ds]
            for a, c in zip([x0]+[d+1.2 for d in ds], [d-1.2 for d in ds]+[x1]):
                if c-a > 3.4:
                    holes.append((a+.8, c-.8, 1.0, 2.8))
            h.wall(m, 'x', (x0, x1), fr, (0, top), holes, tint)
            for q in holes[doors:]:
                h.shards(m, 'x', q[0], q[1], s*(SIDE+.12), q[2], q[3])
            for d in ds:
                m.box((d-1.9, min(s*(SIDE-.16), s*(SIDE+.02)), 2.95), (d+1.9, max(s*(SIDE-.16), s*(SIDE+.02)), 3.75), 'ink', 'worn', .04)
                m.print('q_'+n, (d, s*(SIDE-.165), 3.35), X*(1 if s > 0 else -1), Z, 3.5)
            bk = OUT+2.
            h.wall(m, 'x', (x0, x1), (min(s*bk, s*(bk+.3)), max(s*bk, s*(bk+.3))), (0, top), (), tint, 'a' if s > 0 else 'b', 'cream2')
            way = [(min(s*15., s*17.), max(s*15., s*17.), 0, 2.5)] if j+1 < len(row) and n not in ('pool', 'club') else []
            h.wall(m, 'y', (min(s*SIDE, s*bk), max(s*SIDE, s*bk)), (x1-.12, x1+.12), (0, top), way, tint)
            if j == 0:
                h.wall(m, 'y', (min(s*SIDE, s*bk), max(s*SIDE, s*bk)), (x0-.12, x0+.12), (0, top), (), tint)
            with m.at((x0, SIDE+.25, 0) if s > 0 else (x1, -SIDE-.25, 0), 0 if s > 0 else 180):
                DRAW[n](m, x1-x0, bk-SIDE-.25)
                worn_out(m, n, x1-x0, bk-SIDE-.25)
    m = pens('columns')
    for i in range(8):
        for s in (-1, 1):
            x = 6.+i*11.6
            if s < 0 and FELL[0]-1 < x < FELL[1]+1:
                continue
            h.column(m, x, s*5.4, 0, LV[1]-.4, 1.0)


def worn_out(m, n, L, D):
    """What the fall and a year did to every room: trunks and pipes under the ceiling, some of it down, dirt, things strewn."""
    top = LV[1]-.4
    for v, r, t in ((2.2, .26, 'bone'), (D-1.6, .20, 'plumb'), (D*.55, .11, 'orange'), (D*.55+.34, .08, 'copper')):
        x = .3
        while x < L-.5:
            e = min(x+3.2, L-.2)
            if rnd.random() < .82:
                m.tube((x, v, top-.45), (e-.06, v, top-.45), r, t, 'worn', 12, ends=True)
                m.bar((x+.4, v, top-.45+r), (x+.4, v, top), .06, .06, 'plumb', 'metal')
                m.tube((x, v, top-.45), (x+.12, v, top-.45), r+.04, 'plumb', 'metal', 12)
            elif r > .15:                                                      # this length hangs by one end
                m.tube((x, v, top-.5), (e-.3, v+.3, 2.5), r, t, 'worn', 12)
            x = e
    for _ in range(int(L*.9)):
        x, y = rnd.uniform(.5, L-.5), rnd.uniform(.6, D-.6)
        z = top-rnd.uniform(.5, 2.)
        b.cable(m, [(x, y, top), (x+.1, y+.1, (top+z)/2), (x+rnd.uniform(-.3, .5), y-.25, z)], rnd.uniform(.014, .03), rnd.choice(['orange', 'rubber', 'copper', 'steel']))
    dry = (4.3, 20.3, 3.4, 13.1) if n == 'pool' else None                      # not over the pool
    spot = lambda e=.8: next(p for p in iter(lambda: (rnd.uniform(e, L-e), rnd.uniform(e, D-e)), None) if not dry or not (dry[0] < p[0] < dry[1] and dry[2] < p[1] < dry[3]))
    for _ in range(int(L*D*.22)):
        x, y = spot(1.)
        m.splat((x, y, .003+rnd.random()*.006), X, Y, rnd.uniform(.25, 1.1), rnd.choice(['floorb', 'mud', 'iron_', 'floorb']), 'deck', 23, rnd.random()*9, k=rnd.uniform(.5, .85), stretch=rnd.uniform(.3, .8), jag=.62)
    for _ in range(int(L/2.4)):
        w.panel(m, *spot(1.2), rnd.uniform(.4, 1.1))
    for _ in range(int(L/3)):
        w.rubble(m, *spot(1.2), 1.3, 11)
    for _ in range(int(L*.8)):
        m.sheet('paper', (*spot(), .016+rnd.random()*.004), X, Y, .2, rnd.random()*6)
    for _ in range(int(L*.4)):
        b.cloth(m, *spot(), rnd.choice(['cloth1', 'cloth2', 'cloth3', 'cloth4', 'white']), rnd.uniform(.2, .4))
    for _ in range(int(L*1.2)):                                                # cups, tins, bottles rolled about
        x, y = spot()
        with m.at((x, y, .045), rnd.uniform(0, 360)):
            m.tube((-.07, 0, 0), (.07, 0, 0), .042, rnd.choice(['steel', 'cream2', 'orange', 'teal', 'coral']), 'worn', 8)
    for _ in range(3):
        x, y = spot()
        m.loose((x, y, .04))


# ------------------------------------------------------------------------------------------------ the rooms: v runs away from the street
def long_table(m, u, v, n, yaw=0., bench=True):
    with m.at((u, v, 0), yaw):
        l = n*.62
        m.solid('Machinery', (-l/2, -.42, 0), (l/2, .42, .76))
        m.box((-l/2, -.42, .70), (l/2, .42, .76), 'wood', 'wood', .03)
        for s in (-1, 1):
            m.bar((s*(l/2-.35), -.3, .02), (s*(l/2-.35), 0, .70), .10, .06, 'plumb', 'worn')
            m.bar((s*(l/2-.35), .3, .02), (s*(l/2-.35), 0, .70), .10, .06, 'plumb', 'worn')
            if bench and rnd.random() < .85:
                m.solid('Machinery', (-l/2, s*.86-.16, 0), (l/2, s*.86+.16, .46))
                m.box((-l/2, s*.86-.16, .40), (l/2, s*.86+.16, .46), 'seat', 'soft', .025)
                for e in (-1, 1):
                    m.bar((e*(l/2-.4), s*.86, 0), (e*(l/2-.4), s*.86, .40), .08, .22, 'plumb', 'worn')
        for i in range(n):
            if rnd.random() < .45:
                x, y = -l/2+.31+i*.62, rnd.choice([-.22, .22])
                m.lathe((x, y, .76), [(0, .10), (.012, .12), (.02, .10), (.014, 0)], rnd.choice(['cream2', 'mint', 'coral']), 'paint', 14)
                if rnd.random() < .5:
                    m.lathe((x+.18, y, .76), [(0, .035), (.09, .04), (.085, .033), (.01, .03)], rnd.choice(['orange', 'cream2', 'teal']), 'paint', 10)


def mess(m, L, D):
    for i in range(4):
        for j in range(2):
            u, v = 4.2+i*5.6, 4.0+j*4.2
            long_table(m, u, v, 6, 90 if (i+j) % 5 else 74, (i+j) % 3 != 2)
    m.loose((4.2, 4.2, .78)), m.lies('open_gear', (15.4, 8.2, .78))
    h.counter(m, 6., 17., D-4.2, 1.0, 'orange')
    for i in range(6):                                                          # what was on the counter: trays, urns
        m.lathe((7.+i*1.7, D-4.2+.5, 1.05), [(0, .16), (.05, .18), (.36, .18), (.42, .10), (.50, .03)], 'chrome' if i % 2 else 'copper', 'metal', 14)
    h.kitchen(m, 6., D-.95, 11.)
    for x in (1.0, 2.2):
        h.vending(m, x, D-1.0, 'orange' if x < 2 else 'teal')
    with m.at((L-.3, D-3., 0), -90):
        h.shelves(m, 0, 0, 2.4, 2.2, .5, 'shell', 'cabinet')
    h.planter(m, L-3.6, 3., 2.4, 1.6, .3, 1, False)
    m.print('q_menu', (.13, 6., 1.95), Y, Z, 3.0)
    for i in range(7):
        h.chair(m, 2.4+i*3.3, 1.5+rnd.uniform(-.3, .8), rnd.uniform(0, 360), 'seat' if i % 2 else 'seatb', i % 3 == 0)
    for x, y, a in ((18.6, 11.6, 20), (20.4, 9.8, -50)):                        # tray trolleys
        with m.at((x, y, 0), a):
            m.solid('Machinery', (-.5, -.35, 0), (.5, .35, 1.5))
            for g in (-.46, .46):
                for q in (-.31, .31):
                    m.bar((g, q, .08), (g, q, 1.5), .04, .04, 'steel', 'metal')
            for k in range(7):
                m.box((-.48, -.33, .2+k*.19), (.48, .33, .215+k*.19), 'chrome', 'metal', .004)
                if rnd.random() < .6:
                    m.box((-.4, -.28, .216+k*.19), (.4, .28, .25+k*.19), rnd.choice(['orange', 'mint', 'cream2']), 'worn', .01)
            m.holds('cabinet', (0, -.36, .8))
    w.rubble(m, 14., 6., 4., 30)
    for _ in range(3):
        w.panel(m, rnd.uniform(2, 22), rnd.uniform(2, 11), 1.2)
    m.light((12., 7., 4.2), 'service', 14.)


def galley(m, L, D):
    h.kitchen(m, .5, D-.9, L-1.)
    h.kitchen(m, 2.4, 6.6, 7.2)
    for i in range(3):
        with m.at((L-.4, 2.2+i*2.2, 0), -90):
            h.shelves(m, 0, 0, 1.9, 2.3, .7, 'steel', 'cabinet')
    # the cold store, its door hanging
    h.wall(m, 'x', (.2, L-.2), (10.6, 10.8), (0, 4.4), [(4.6, 6.2, 0, 2.3)], 'plumb', 'ab', 'chrome')
    for i in range(4):
        h.shelves(m, .6+i*2.6, D-2.6, 2.2, 2.0, .7, 'steel') if i not in (2,) else None
    for i in range(7):                                                          # hams on a rail; plastic ones, for training
        x = 1.2+i*1.3
        m.bar((x, 12.2, 3.0), (x, 12.2, 2.6), .02, .02, 'steel', 'metal')
        m.lathe((x, 12.2, 2.0), [(0, .03), (.12, .14), (.35, .15), (.55, .05), (.6, .03)], 'coral', 'soft', 10)
    m.bar((.4, 12.2, 3.0), (L-.4, 12.2, 3.0), .05, .08, 'steel', 'metal')
    h.crate(m, 8.9, 13.4, 14, tint='steel')
    w.rubble(m, 6., 4., 2.4, 18)
    m.loose((6., 12.6, .03))


def pool(m, L, D):
    """Sixteen metres by nine, drained but for what the lean keeps in one corner."""
    x0, x1, y0, y1, bot = 44.-40., 60.-40., 11.-SIDE-.25, 20.-SIDE-.25, -1.7
    m.solid('Deck', (x0, y0, bot-.4), (x1, y1, bot))
    n, k = 16, 9
    for i in range(n):
        for j in range(k):
            a, c = x0+(x1-x0)*i/n, y0+(y1-y0)*j/k
            m.face([(a, c, bot), (a+1, c, bot), (a+1, c+1, bot), (a, c+1, bot)], Z, 'deck', 'mint' if j % 3 else 'ice', X, k=.6+.3*nz(a*.4, c*.4, 3))
    for lo, hi in (((x0-.3, y0-.3, bot), (x1+.3, y0, 0)), ((x0-.3, y1, bot), (x1+.3, y1+.3, 0)), ((x0-.3, y0, bot), (x0, y1, 0)), ((x1, y0, bot), (x1+.3, y1, 0))):
        m.solid('Deck', lo, hi)
        m.box(lo, (hi[0], hi[1], -.01), 'mint', 'deck', 0.)
    for lo, hi in (((x0-.35, y0-.35), (x1+.35, y0)), ((x0-.35, y1), (x1+.35, y1+.35)), ((x0-.35, y0), (x0, y1)), ((x1, y0), (x1+.35, y1))):
        m.box((*lo, -.02), (*hi, .05), 'cream2', 'worn', .03)
    m.solid('Stair', (x0, y0+3., bot-.2), (x0+3.2, y0+6., 0), 'NegX', .3)                # its steps
    for i in range(10):
        m.box((x0+i*.32, y0+3., bot), (x0+(i+1)*.32, y0+6., -(i+.5)*.17), 'cream2', 'deck', .01)
    for y in (y0+2.9, y0+6.1):
        m.pipe([(x0-.5, y, 0), (x0-.5, y, .95), (x0+1.5, y, .35), (x0+3.2, y, -.75), (x0+3.2, y, bot)], .035, 'brass', 'metal', 8)
    for x in (x0+7., x0+14.):                                                            # ladders
        for g in (-.25, .25):
            m.pipe([(x+g, y1+.5, 0), (x+g, y1+.45, .8), (x+g, y1-.08, .8), (x+g, y1-.08, bot+.3)], .025, 'chrome', 'metal', 7)
        for i in range(5):
            m.bar((x-.25, y1-.08, -.25-i*.28), (x+.25, y1-.08, -.25-i*.28), .06, .03, 'chrome', 'metal')
    for i in range(3):                                                                    # lanes, their floats in a tangle
        p = Vector((x0+4., y0+2.2+i*2.2, bot+.06))
        for j in range(22):
            q = p+Vector((.5, .32*sin(j*.9+i*2), 0))
            m.tube(p, q-Vector((.1, 0, 0)), .06, 'orange' if j % 2 else 'cream2', 'soft', 7)
            p = q
    for i in range(5):                                                                    # loungers, slid against the wall
        with m.at((3.+i*4.4, 1.6+rnd.uniform(0, .8), 0), rnd.uniform(-30, 30)):
            m.solid('Machinery', (-.95, -.32, 0), (.95, .32, .42))
            m.box((-.95, -.32, .28), (.4, .32, .36), 'seatb', 'soft', .04)
            with m.at((.4, 0, .32), 0, -32):
                m.box((0, -.32, -.04), (.8, .32, .04), 'seatb', 'soft', .04)
            for g in (-.7, .3):
                m.bar((g, -.28, 0), (g, .28, .26), .05, .05, 'brass', 'metal'), m.bar((g, .28, 0), (g, -.28, .26), .05, .05, 'brass', 'metal')
    h.lockers(m, .5, D-.45, 6, 'teal')
    h.lockers(m, L-5.4, D-.45, 6, 'orange')
    for i in range(3):
        h.planter(m, 7.+i*6., D-1.2, 3., 1.2, .2, 1, False)
    # weights and two running belts at the far end
    for i in range(2):
        with m.at((L-2.2, 2.2+i*2.2, 0), 90):
            m.solid('Machinery', (-.45, -.95, 0), (.45, .95, .25))
            m.solid('Machinery', (-.45, .75, 0), (.45, .95, 1.4))
            m.box((-.45, -.95, .02), (.45, .95, .22), 'plumb', 'worn', .04)
            m.box((-.32, -.93, .22), (.32, .8, .235), 'char', 'soft', 0.)
            for g in (-.4, .4):
                m.bar((g, .85, .2), (g, .95, 1.3), .06, .08, 'orange', 'worn')
            m.box((-.42, .82, 1.2), (.42, .98, 1.42), 'ink', 'paint', .02)
    for i in range(9):
        x, y = L-4.6+rnd.uniform(-.8, .8), rnd.uniform(1., 5.)
        with m.at((x, y, .12), rnd.uniform(0, 180)):
            m.tube((-.16, 0, 0), (.16, 0, 0), .02, 'steel', 'metal', 7)
            for g in (-.16, .10):
                m.tube((g, 0, 0), (g+.07, 0, 0), .11, 'kick', 'soft', 10)
    m.loose((x0+9., y0+4., bot+.03)), m.loose((x0+13., y0+2., bot+.03)), m.loose((L-4., 3.4, .03))
    m.print('q_pool', (x0+8., D-.06, 3.6), X, Z, 6.)


def sick(m, L, D):
    with m.at((3.2, .8, 0)):
        h.room_clinic(m, 0.)
    for i in range(4):                                                          # beds along the back, curtains on a rail
        h.bed(m, 2.4+i*4.6, D-1.0, 0, 'ice')
        x = 4.7+i*4.6
        m.bar((x, D-3.4, 2.5), (x, D-.1, 2.5), .03, .03, 'steel', 'metal')
        for k in range(9):
            y = D-3.3+k*.20
            m.face([(x+.05*(-1)**k, y, .3), (x-.05*(-1)**k, y+.2, .3), (x-.05*(-1)**k, y+.2, 2.48), (x+.05*(-1)**k, y, 2.48)], X, 'soft', 'mint', k=.8)
            m.face([(x+.05*(-1)**k, y, .3), (x-.05*(-1)**k, y+.2, .3), (x-.05*(-1)**k, y+.2, 2.48), (x+.05*(-1)**k, y, 2.48)], -X, 'soft', 'mint', k=.7)
    with m.at((.3, 11.5, 0), 90):
        h.shelves(m, 0, 0, 2.2, 2.2, .7, 'mint', 'cabinet')


def club(m, L, D):
    """The cinema, which was also the choir's, and the chess club's on Thursdays."""
    m.box((3., D-.16, .9), (L-3., D-.02, 4.4), 'plumb', 'worn', .04)
    m.face([(3.3, D-.17, 1.1), (L-3.3, D-.17, 1.1), (L-3.3, D-.17, 4.2), (3.3, D-.17, 4.2)], -Y, 'soft', 'cream2', X, k=.7)
    for i in range(5):                                                         # slashed, and hanging
        x = 5.+i*2.6
        m.face([(x, D-.20, 3.6), (x+.9, D-.20, 3.3), (x+.7, D-.75, 1.2-.1*i)], -Y, 'soft', 'cream2', X, k=.55)
    with m.at((L/2, 1.4, 0)):                                                  # the projector, on its stand, and reels
        m.block('Machinery', (-.5, -.5, 0), (.5, .5, 1.2), 'plumb', 'worn', .04)
        m.box((-.28, -.45, 1.2), (.28, .35, 1.62), 'bone', 'worn', .04)
        m.tube((0, .35, 1.42), (0, .62, 1.42), .10, 'char', 'metal', 14)
        for q in (-.3, .22):
            m.tube((-.33, q, 1.9), (-.28, q, 1.9), .27, 'steel', 'metal', 18)
        m.holds('cabinet', (0, -.5, .6))
    for i in range(9):
        x, y = L/2+rnd.uniform(-3, 3), 1.6+rnd.uniform(-.8, 1.)
        m.tube((x, y, .0), (x, y, .05), .20, rnd.choice(['steel', 'orange', 'teal']), 'metal', 16)
    m.block('Deck', (1.6, D-3.2, 0), (L-1.6, D-.2, .34), 'wood', 'wood', .03)
    for r in range(4):
        for k in range(3):
            u, v = 3.6+k*5., 3.2+r*2.1
            if (r*3+k) % 7 == 4:
                with m.at((u, v+.4, .62), 30, 0, 90):
                    h.sofa(m, 0, 0, 3.2, 0, 'seat')
            else:
                h.sofa(m, u, v, 3.4, 180, 'seat' if r % 2 else 'plumb')
    for i in range(3):                                                         # a piano's bones and two stands
        m.bar((6.+i*3., D-1.6, .34), (6.+i*3., D-1.6, 1.4), .04, .04, 'steel', 'metal')
        m.box((5.75+i*3., D-1.7, 1.4), (6.25+i*3., D-1.55, 1.75), 'char', 'worn', .01)
    m.block('Machinery', (L-5., D-2.2, .34), (L-3.4, D-1.4, 1.55), 'brown', 'wood', .03)
    for i in range(26):
        m.box((L-4.9+i*.054, D-2.42, 1.0), (L-4.86+i*.054, D-2.2, 1.03), 'cream2' if i % 7 not in (1, 3, 5) else 'black', 'paint', .003)
    h.lockers(m, .6, 6., 1, 'plumb')
    with m.at((L-.4, 6., 0), -90):
        h.shelves(m, 0, 0, 2.2, 2.2, .8, 'brown', 'cabinet')
    m.loose((8., 5.2, .03)), m.loose((13., 12.2, .37))
    m.light((L/2, 6., 4.2), 'service', 12.)


def wash(m, L, D):
    for s, y in ((0, D-.45), (1, 6.4)):
        for i in range(7):
            x = 1.4+i*1.35
            m.block('Machinery', (x-.55, y-.42, 0), (x+.55, y+.42, 1.5), 'cream2' if i % 3 else 'bone', 'worn', .05)
            m.lathe((x, y-.43, .72), [(0, .40), (.05, .40), (.07, .32), (.03, .30)], 'chrome', 'metal', 20, -Y)
            m.lathe((x, y-.44, .72), [(0, .31), (.004, 0)], (.06, .09, .12), 'water', 20, -Y)
            m.box((x-.45, y-.445, 1.22), (x+.45, y-.41, 1.40), 'lilac', 'worn', .01)
            for k in range(3):
                m.tube((x-.3+k*.16, y-.44, 1.31), (x-.3+k*.16, y-.47, 1.31), .035, 'plumb', 'metal', 8)
            if i % 3 == 1:
                m.holds('cabinet', (x, y-.42, .72))
    for r in range(3):                                                         # lines of washing
        y = 8.6+r*1.7
        m.bar((.6, y, 2.5), (L-.6, y, 2.5), .02, .02, 'cream2', 'soft')
        x = 1.
        while x < L-1.6:
            g, l = rnd.uniform(.4, 1.1), rnd.uniform(.6, 1.35)
            if rnd.random() < .7:
                t, o = rnd.choice(['white', 'cloth1', 'cloth2', 'cloth3', 'cloth4', 'orange']), rnd.uniform(-.12, .12)
                q = [(x, y, 2.5), (x+g, y, 2.5), (x+g, y+o, 2.5-l), (x, y+o*.5, 2.5-l*rnd.uniform(.9, 1.))]
                m.face(q, -Y, 'soft', t, X, k=.9), m.face(q, Y, 'soft', t, X, k=.75)
            x += g+.1
    for i in range(5):
        x, y = 1.6+i*2.1, 2.2+rnd.uniform(-.6, .8)
        m.lathe((x, y, 0), [(0, .28), (.6, .38), (.62, .36), (.3, .3), (.28, 0)], rnd.choice(['orange', 'teal', 'bone']), 'soft', 14)
        for _ in range(3):
            with m.at((x, y, .45)):
                b.cloth(m, rnd.uniform(-.1, .1), rnd.uniform(-.1, .1), rnd.choice(['white', 'cloth2', 'cloth4']), .3)
    for _ in range(12):
        b.cloth(m, rnd.uniform(1, L-1), rnd.uniform(1, 13), rnd.choice(['white', 'cloth1', 'cloth3']), rnd.uniform(.2, .45))
    m.loose((4., 3., .03))


def suits(m, L, D):
    """Twenty-four suits for outside, in two ranks, and the lock they would have gone out by."""
    for j, v in enumerate((3.4, 8.2)):
        for i in range(12):
            x = 1.8+i*1.75+(.0 if i < 6 else .9)
            if (i*5+j*3) % 9 == 2:                                             # taken
                m.box((x-.44, v-.36, 0), (x+.44, v+.42, .08), 'kick', 'worn', .02)
                m.bar((x, v+.34, .08), (x, v+.34, 2.05), .10, .06, 'plumb', 'metal')
                m.solid('Machinery', (x-.06, v+.3, 0), (x+.06, v+.4, 2.05))
                continue
            with m.at((x, v, 0), rnd.uniform(-4, 4)):
                put(m, 'suit')
        m.box((.9, v+.36, 2.05), (L-.9, v+.46, 2.35), 'orange', 'worn', .03)
        for i in range(12):
            m.box((1.8+i*1.75+(.0 if i < 6 else .9)-.2, v+.34, 2.12), (1.8+i*1.75+(.0 if i < 6 else .9)+.2, v+.365, 2.28), 'cream2', 'paint', .004)
    for x0, f in ((.4, 0), (L-7.4, 1)):
        h.lockers(m, x0+1., D-.45, 6, 'orange')
    for i in range(4):                                                         # benches to dress on, bottles in racks
        x = 3.6+i*5.4
        m.block('Machinery', (x-1.2, 5.7, 0), (x+1.2, 6.1, .45), 'wood', 'wood', .03)
        with m.at((x, 10.3, 0)):
            m.solid('Machinery', (-.8, -.2, 0), (.8, .2, 1.0))
            for k in range(5):
                m.lathe((-.64+k*.32, 0, .06), [(0, .12), (.70, .12), (.80, .05), (.90, .05)], 'orange' if k % 2 else 'mint', 'worn', 12)
            for z in (.35, .7):
                m.bar((-.82, -.15, z), (.82, -.15, z), .03, .05, 'plumb', 'metal')
    # the lock: a round door as high as two men, and it was never opened
    c = Vector((L/2, D-.05, 2.2))
    m.lathe(c, [(0, 2.35, 'plumb'), (.35, 2.30, 'plumb'), (.42, 2.05, 'orange'), (.36, 1.95, 'kick'), (.10, 1.9, 'kick'), (.16, 1.85, 'cream2'), (.30, 1.4, 'cream2'), (.34, .5, 'bone'), (.36, 0, 'bone')], 'cream2', 'worn', 28, -Y)
    m.solid('Bulkhead', (L/2-2.3, D-.5, 0), (L/2+2.3, D, 4.5))
    for i in range(6):
        a = i*pi/3
        m.bar(c+Vector((cos(a)*.5, -.38, sin(a)*.5)), c+Vector((cos(a)*1.8, -.26, sin(a)*1.8)), .14, .12, 'amber', 'worn', up=-Y)
    m.lathe(c-Y*.36, [(0, .42), (.10, .40), (.12, .28), (.04, .26)], 'red', 'worn', 18, -Y)
    m.print('q_lock', (L/2+3.2, D-.16, 2.4), X, Z, 1.6)
    h.crate(m, 11.8, 11., 12, tint='orange', open_=True)
    h.crate(m, 13.4, 11.6, -30, tint='steel')
    for i in range(3):                                                         # helmets on the deck
        x, y = rnd.uniform(4, 18), rnd.uniform(5.4, 7.)
        m.lathe((x, y, .02), [(0, .19, 'brass', 'metal'), (.05, .20, 'brass', 'metal'), (.14, .225), (.28, .19), (.36, .10), (.39, 0)], (.06, .09, .13), 'water', 16, (.3, .2*i-.2, .8))
    m.loose((6., 6., .03)), m.loose((17., 11.4, .03))
    b.lamp(m, 9.6, 12.2, 200, 1.9)


def works(m, L, D):
    with m.at((.1, .8, 0)):
        h.room_works(m, 0.)
    b.cabinet(m, 3., D-.4, 0)
    b.cabinet(m, 4.2, D-.4, 0)
    h.drum(m, 9.6, D-2.4, .7, .8, 'copper', 20)
    w.rubble(m, 7., 13.6, 2., 14)


def stores(m, L, D):
    for i in range(3):
        for j in range(4):
            h.shelves(m, 1.4+j*3., 4.+i*4.2, 2.6, 2.6, .75, 'plumb', 'cabinet' if (i+j) % 3 == 0 else 'shelf')
    for i in range(5):
        h.crate(m, 2.4+i*2.3, D-1.2, rnd.uniform(-12, 12), 1.2, .8, .7, rnd.choice(['olive', 'orange', 'steel']))
    m.loose((6., 6.4, .03))


DRAW = dict(mess=mess, galley=galley, pool=pool, sick=sick, club=club, wash=wash, suits=suits, works=works, stores=stores)


# ------------------------------------------------------------------------------------------------ her two ends, and the street's things
def bulkheads(pens):
    m = pens('ends')
    holes = [(-1.6, 1.6, 0, 3.0)]
    lanes = lambda z: [(-ROW_B+.3, -LANE-.3, z, z+2.4), (LANE+.3, ROW_B-.3, z, z+2.4)]
    h.wall(m, 'y', (-OUT-2.4, OUT+2.4), (0., .3), (0, LV[1]-.4), holes, 'orange', 'ab', 'cream2')
    for lev in (1, 2):
        h.wall(m, 'y', (-OUT-2.4, OUT+2.4), (0., .3), (LV[lev]-.4, LV[lev+1]-.4), lanes(LV[lev]), 'orange', 'ab', 'cream2')
    for z in range(-1, 24):                                                    # and out to her skin
        half = b.half(.2, z*2.+1) if z > 0 else 34.
        lo = OUT+2.4 if z*2 < LV[3]-.4 else 0.
        if half > lo+.2:
            for s in (-1, 1):
                m.solid('Bulkhead', (0, min(s*lo, s*half), z*2.), (.3, max(s*lo, s*half), z*2.+2))
                m.box((.02, min(s*lo, s*half), z*2.), (.28, max(s*lo, s*half), z*2.+2), 'plumb', 'worn', 0.)
    # the cockpit's wall, from this side
    h.wall(m, 'y', (-OUT-2.4, OUT+2.4), (END-.2, END), (0, LV[1]-.4), holes, 'teal', 'a', 'cream2', solid=False)
    h.wall(m, 'y', (-OUT-2.4, OUT+2.4), (END-.2, END), (LV[1]-.4, LV[2]-.4), [(-20., -17.6, LV[1], LV[1]+2.5), (17.6, 20., LV[1], LV[1]+2.5)], 'teal', 'a', 'cream2', solid=False)
    h.wall(m, 'y', (-OUT-2.4, OUT+2.4), (END-.2, END), (LV[2]-.4, LV[3]-.4), (), 'teal', 'a', 'cream2', solid=False)
    m.print('q_fore', (END-.30, 0, 3.7), -Y, Z, 5.)
    for s in (-1, 1):                                                          # the lobby's sides
        h.wall(m, 'x', (LOBBY, END), (min(s*(OUT+2.), s*(OUT+2.3)), max(s*(OUT+2.), s*(OUT+2.3))), (0, LV[1]-.4), (), 'teal', 'a' if s > 0 else 'b', 'cream2')
        h.wall(m, 'x', (.3, FIRST), (min(s*(OUT+2.), s*(OUT+2.3)), max(s*(OUT+2.), s*(OUT+2.3))), (0, LV[1]-.4), (), 'teal', 'a' if s > 0 else 'b', 'cream2')


def life(pens, level):
    m = pens('life')
    for i, (x, s) in enumerate(((9., 1), (20., -1), (36., 1), (62., 1), (72., -1), (81., 1))):
        h.planter(m, x, s*2.9, 3.6, 1.5, .35, 2 if i % 2 else 1)
    long_table(m, 13.6, -2.6, 7, 4)
    long_table(m, 76.6, 2.6, 7, 0)
    for x, y, yaw in ((26., 3.4, 180), (40., -2.8, 0), (69.4, 3.4, 170), (87.6, 4.8, 180), (88., -4.6, 0)):
        h.sofa(m, x, y, 2.4, yaw, rnd.choice(['seat', 'seatb', 'lilac']))
    with m.at((58.6, -2.6, 0), 8):                                              # table tennis
        m.solid('Machinery', (-1.37, -.76, 0), (1.37, .76, .78))
        m.box((-1.37, -.76, .73), (1.37, .76, .77), 'deep', 'worn', .01)
        m.box((-.01, -.80, .77), (.01, .80, .92), 'cream2', 'soft', 0.)
        for x in (-1., 1.):
            for y in (-.55, .55):
                m.bar((x, y, 0), (x*.8, y, .73), .05, .05, 'steel', 'metal')
        m.box((-1.36, -.01, .771), (1.36, .01, .774), 'cream2', 'paint', 0.)
    # the board where they were going to say hello to each other
    with m.at((32.6, 4.4, 0), 180):
        m.block('Machinery', (-1.8, -.08, .5), (1.8, .08, 2.3), 'wood', 'wood', .03)
        for i in range(30):
            m.sheet(rnd.choice(['paper', 'paper', 'photo', 'kidsun']), (rnd.uniform(-1.55, 1.55), -.09-i*.0006, rnd.uniform(.75, 2.1)), X, Z, .22, rnd.uniform(-.15, .15))
        for s in (-1, 1):
            m.bar((s*1.6, 0, 0), (s*1.6, 0, .6), .08, .10, 'plumb', 'worn')
    # what the salvagers have piled up by the way out
    for x, y, a, t, o in ((3.4, -3.2, 20, 'olive', False), (4.7, -3.6, -12, 'orange', True), (3.6, 3.6, 70, 'steel', False), (42.4, 2.4, 40, 'olive', True), (84.4, -2.8, 14, 'orange', False)):
        h.crate(m, x, y, a, tint=t, open_=o)
    h.drum(m, 6.6, -4., .7, .8, 'orange', 12)
    for x, y, a in ((5.6, 2.6, 200), (41., -.8, 60), (64., 1.4, 140), (89.6, 2.2, 230)):
        b.lamp(m, x, y, a, 2.)
    for lev, x, y, a in ((1, 22., 5.6, 150), (1, 60., -14.2, 90), (2, 38., 14.2, 0), (2, 68., -5.6, 40), (1, 88., 20., 220)):
        with m.at((0, 0, LV[lev])):
            b.lamp(m, x, y, a, 1.8)
    for lev in (1, 2):
        with m.at((0, 0, LV[lev])):
            for s in (-1, 1):
                w.rubble(m, rnd.uniform(8, 40), s*14.1, 2.6, 22)
                w.panel(m, rnd.uniform(10, 40), s*14.1, .9)
                for _ in range(8):
                    b.cloth(m, rnd.uniform(3, 84), s*rnd.choice([14.1+rnd.uniform(-.6, .6), 5.8]), rnd.choice(['cloth1', 'cloth2', 'cloth4', 'white']), .35)
                for _ in range(9):
                    m.loose((rnd.uniform(3, 84), s*(14.1+rnd.uniform(-.6, .6)), .03))
                h.sofa(m, LOBBY-.2+3., s*19.8, 2.2, 90, 'seatb') if lev == 2 else None
            w.grime(m, 50, (1, 85), (13.2, 15.)), w.grime(m, 50, (1, 85), (-15., -13.2))
    for _ in range(26):
        m.sheet('paper', (rnd.uniform(1, 90), rnd.uniform(-6, 6), .016+rnd.random()*.004), X, Y, .2, rnd.random()*6)
    # under the hole: a year of weather, and part of the ceiling
    w.rubble(m, 51., -1., 5., 90)
    for i in range(8):
        w.panel(m, 51+rnd.gauss(0, 3.5), rnd.uniform(-3.6, 3.4), rnd.uniform(.7, 1.6))
    for i in range(90):
        x, y = 51+rnd.gauss(0, 3.), rnd.gauss(-1.4, 1.8)
        m.splat((x, max(min(y, 4), -4.2), .012+rnd.random()*.01), X, Y, rnd.uniform(.2, .9), rnd.choice(['moss', 'mud', 'leaf', 'moss']), 'soft', 13, rnd.random()*9, stretch=.7, jag=.6)
    for i in range(8):
        h.plant(m, 51+rnd.gauss(0, 2.6), rnd.uniform(-3.4, 2.4), 0, rnd.uniform(.7, 1.7), True, .5)
    with m.at((50.4, 1.2, 2.0), 24, 34, 0):                                     # a beam through it
        m.solid('Rib', (-3.6, -.18, -.25), (3.6, .18, .25))
        m.bar((-3.6, 0, 0), (3.6, 0, 0), .36, .5, 'plumb', 'worn', r=.03)
    for _ in range(30):
        x = rnd.uniform(6, 88)
        b.hang(level, m, (x, rnd.uniform(-4, 4), LV[3]-.4), rnd.uniform(1.4, 6.), rnd.choice(['rubber', 'orange', 'steel', 'copper']), .025, rnd.uniform(-.4, .4))
    rope = Vector((47.2, 3.2, LV[3]-.1))
    b.hang(level, m, rope, rope.z-.5, 'amber', .03, .2)
    for i in range(7):                                                          # flags across the street, somebody's idea of a welcome
        x = 10+i*11.5
        p, q = Vector((x, -GAL, LV[2]+.9)), Vector((x+2., GAL, LV[2]+.9))
        for k in range(12):
            a, c = [p.lerp(q, t)-Z*1.1*sin(pi*t) for t in (k/12, (k+1)/12)]
            m.bar(a, c, .015, .015, 'cream2', 'soft', ends=False)
            if rnd.random() < .8:
                n = (c-a).cross(Z)
                for g in (1, -1):
                    m.face([a, c, (a+c)/2-Z*.42], n*g, 'soft', ('orange', 'teal', 'amber', 'cream2')[k % 4], k=.9 if g > 0 else .7)
    with w.alive():
        for s in (-1, 1):
            for k in range(6):
                x = 4+k*15.
                on = (k+(s > 0)) % 3 == 0
                m.strip((x, s*(GAL-.14), LV[1]-.30), (x+9., s*(GAL-.14), LV[1]-.30), .05, Y*-s, 'glow' if on else 'paint', (1., .5, .22) if on else 'plumb')
                if on:
                    m.light((x+4.5, s*3.4, LV[1]-.6), 'service', 10.)
        for x, s in ((14., 1), (52., 1), (28., -1), (76., -1)):
            for lev in (1, 2):
                m.box((x-.3, s*14.1-.06, LV[lev]+CH-.06), (x+.3, s*14.1+.06, LV[lev]+CH), (1., .5, .22), 'glow', .01)
                m.light((x, s*14.1, LV[lev]+CH-.4), 'service', 8.)
    level.light(tuple(TILT @ Vector((51., 0., 14.))), 'sky', 40.)


def flood(level):
    """What the lean keeps in the pool."""
    q = [TILT @ Vector((x, y, z)) for x, y, z in ((44., 11., -1.35), (60., 11., -1.35))]
    z = q[0].z
    far = 11.+.42/sin(5*pi/180)
    level.face([(44., q[0].y, z), (60., q[0].y, z), (60., min(far, 20.), z), (44., min(far, 20.), z)], Z, 'water', 'tidal', X, k=1.3)


def prints():
    p = fk.Prints()
    h.shared_prints(p)
    p.new('map', 420, 300, 'sky').disc(.36, .52, .36, 'olive').disc(.62, .44, .22, 'sand').line(.05, .3, .95, .62, .012, 'blue').rect(.05, .06, .4, .05, 'dark')
    p.new('chalk0', 240, 60, 'kick').text('CUT HERE', .04, .25, .55, 'white', .92)
    p.new('mark', 260, 260, 'teal').disc(.5, .56, .26, 'cream').rect(.08, .30, .84, .05, 'cream').rect(.22, .20, .56, .035, 'cream')
    p.new('photo', 120, 100, 'white').rect(.07, .16, .86, .76, 'sky').rect(.07, .16, .86, .26, 'olive').disc(.36, .52, .10, 'brown').disc(.60, .47, .08, 'coral')
    p.new('kidsun', 160, 120, 'paper').disc(.7, .7, .16, 'yellow').line(.1, .2, .5, .25, .03, 'green').line(.3, .24, .3, .5, .03, 'brown').disc(.3, .58, .12, 'green')
    for n, t, u, c in (('mess', 'MESS', 'SECOND HELPINGS UNTIL YEAR 300', 'orange'), ('galley', 'GALLEY', 'WASH YOUR HANDS', 'ink'), ('pool', 'BATHS', 'SHOES OFF', 'deep'), ('sick', 'SICKBAY', 'KNOCK FIRST', 'ink'), ('club', 'PICTURES', 'TONIGHT: THE SEA', 'plumb'),
                       ('wash', 'LAUNDRY', 'CHECK YOUR POCKETS', 'ink'), ('suits', 'SUITS', 'IN PAIRS OR NOT AT ALL', 'orange'), ('works', 'WORKSHOP', 'PUT IT BACK', 'ink'), ('stores', 'STORES', 'SIGN FOR IT', 'ink')):
        p.new('q_'+n, 420, 90, c).text(t, .05, .42, .44, 'cream').text(u, .05, .13, .17, 'amber' if c != 'orange' else 'cream', .9)
    p.new('q_fore', 520, 90, 'deep').text('TO THE BRIDGE', .05, .40, .44, 'cream').text('CREW ONLY. THAT IS YOU', .05, .13, .17, 'amber', .9)
    q = p.new('q_menu', 300, 200, 'ink').text('TODAY', .07, .78, .12, 'amber')
    for i, t in enumerate(('BARLEY SOUP', 'FISH, SORT OF', 'APPLE CAKE', 'TEA')):
        q.text(t, .07, .58-.15*i, .09, 'cream')
    p.new('q_lock', 220, 160, 'amber').text('OUTSIDE', .08, .62, .20, 'dark').text('IS COLD', .08, .34, .20, 'dark').rect(.08, .16, .84, .05, 'dark')
    return p


b.prints, b.protos = prints, protos


def draw(pens, level):
    h.vault(b.SHEET, pens)
    street(pens)
    floors(pens)
    way_up(pens)
    cabins(pens)
    rooms(pens)
    bulkheads(pens)
    life(pens, level)
    flood(level)


h.SUN = dict(way=(-.12, .22, -1.), energy=5., world=.12)
tilt = lambda v: tuple(TILT @ Vector(v))
h.SHOTS = {n: (tilt(e), tilt(t), f) for n, (e, t, f) in {
    'street': ((2.4, .6, 1.8), (50., -.4, 4.4), 18), 'up': ((70., -5.4, LV[2]+1.7), (40., 2., 3.), 18), 'fell': ((60., 1.6, 1.8), (46., -4.6, 3.4), 20), 'mess': ((5., 9.2, 1.8), (22., 16., 1.4), 17), 'pool': ((41.4, 9.4, 1.9), (56., 17., -.4), 17),
    'suits': ((36., -13.2, 1.7), (50., -14., 1.4), 18), 'lane': ((3., 14.1, LV[1]+1.7), (40., 14.1, LV[1]+1.4), 18), 'cabin': ((3.6+CAB*2, 7.4, LV[1]+1.7), (5.6+CAB*2, 12.4, LV[1]+.7), 15), 'fore': ((80., -3.4, 1.8), (92., 3., 3.6), 17),
    'club': ((4., -9., 1.8), (16., -21., 1.6), 17), 'wash': ((23.4, -9., 1.7), (32., -17., 1.4), 17)}.items()}

if __name__ == '__main__':
    b.run('crew', 'The crew decks of the LONG PATIENCE', draw)
