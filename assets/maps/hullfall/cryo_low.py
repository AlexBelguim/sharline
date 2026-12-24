"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/cryo_low.py -- [--shots <folder> [name ...]]

The deck under the cryo hall, where sleeping began and ended: down the stair from block B, past the lockers and the wall of
goodbyes to Boarding, where the pods stood open on their cradles under the lift's lid; and Waking, with the stair up to
block D. With the doors of the hall down it is also the only way through her on foot, and all of it is dark.

Frame: block B's (x from its aft bulkhead; block C begins at `STEP`, D at twice that), the floor at z `F`."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import cryo_block as b
import hub as h
from cryo_block import LEAN, STEP, TILT, X, Y, Z, nz, put, rnd
from mathutils import Vector
from math import cos, pi, sin

F, TOP = -4.6, 4.15                                 # the floor, and the ceiling over it
Y0, Y1, END = -6.3, 14.4, 2*STEP+13.6
WALLS = (13.8, 33.4, 57.2, 71.9)                     # between the stair, the lockers, Boarding, Waking and the other stair
DOOR = (2.4, 5.4)
LID_IN, LID_OUT = (STEP+5.6, 0.), (STEP+30.6, 3.6+b.DD+b.AISLE/2)          # block C's, one in the nave and one in the port alley
h.stripped, h.LINING = lambda x: .12, 'worn'


def prints():
    p = _prints()
    def sign(n, words, sub, w=460, base='ink', ink='cream'):
        q = p.new(n, w, 110, base).rect(0, 0, 1, .06, ink).rect(0, .94, 1, .06, ink)
        q.text(words, .05, .42, min(.44, .9*w*7/(6*len(words)-1)/110), ink).text(sub, .05, .16, .15, 'amber', .9)
    sign('w_board', 'BOARDING', 'SHOES OFF PLEASE')
    sign('w_wake', 'WAKING', 'TAKE YOUR TIME')
    sign('w_bags', 'BAGS', 'THEY TRAVEL WITH YOUR BAY')
    sign('w_up', 'SLEEP HALL', 'ONE DECK UP')
    p.new('w_bye', 420, 60, 'cream').text('WE WILL BE THERE WHEN YOU WAKE', .03, .32, .30, 'coral')
    q = p.new('w_steps', 220, 300, 'cream').rect(0, .84, 1, .16, 'teal').text('YOUR SLEEP', .08, .88, .07, 'cream', .9)
    for i, t in enumerate(('1 LIE DOWN', '2 BREATHE OUT', '3 COUNT FROM 10', '4 GOOD MORNING')):
        q.disc(.12, .70-i*.18, .05, 'orange').text(t, .24, .67-i*.18, .05, 'dark', .9)
    return p


_prints, b.prints = b.prints, prints


def cradle(m, x, y, yaw, pod, console=True):
    """Where a pod stands to be got into: a cradle on two feet, a step, and the attendant's console."""
    with m.at((x, y, 0), yaw):
        for v in (.5, 1.6):
            m.box((-.42, v-.10, 0), (.42, v+.10, .34), 'orange', 'worn', .03)
        for s in (-.35, .35):
            m.bar((s, .2, .06), (s, 1.95, .06), .08, .10, 'plumb', 'worn')
        m.solid('Machinery', (-.42, .2, 0), (.42, 1.95, .34))
        if pod:
            with m.at((0, 0, .78)):
                put(m, pod)
                m.solid('Pod', (-.5, 0, -.44), (.5, 2.15, .44))
            m.holds('pod', (-.5, 1.1, .4), -90)
        else:                                                                    # gone, its hoses left on the floor
            for s, t in ((-.2, 'mint'), (0, 'orange'), (.22, 'copper')):
                m.pipe([(s, 2.3, .5), (s, 1.9, .42), (s+.1, 1.4, .37), (s*2.4, .7, .36), (s*2.6, .3, .05)], .026, t, 'soft', 6)
        m.box((.62, .7, 0), (1.0, 1.4, .18), 'cream2', 'worn', .03)
        m.tube((0, 2.45, 0), (0, 2.45, TOP), .09, 'bone', 'worn', 10)              # the riser its hoses hang from
        for z, t in ((1.1, 'mint'), (1.4, 'orange')):
            m.tube((0, 2.35, z), (0, 2.22, z), .06, t, 'metal', 8)
        if console:
            m.box((-.95, .45, 0), (-.83, .75, .95), 'plumb', 'worn', .02)
            with m.at((-.89, .60, 1.0), 0, 0, 24):
                m.box((-.20, -.22, -.03), (.20, .22, .03), 'bone', 'worn', .02)
                m.box((-.16, -.16, .03), (.16, .17, .036), 'black', 'paint', 0.)


def hoist(m, x, y, z, pod):
    """The hoist that lifts a pod to the lid: four guides and a table on a scissor, stopped at z."""
    m.box((x-.95, y-1.25, .001), (x+.95, y+1.25, .012), 'scorch', 'paint', 0., 'e')
    for s in (-1, 1):
        for t in (-1, 1):
            m.block('Rib', (x+s*.86-.06, y+t*1.18-.06, 0), (x+s*.86+.06, y+t*1.18+.06, TOP), 'orange', 'worn', .02)
        for i in range(2):
            a, c = z*i/2, z*(i+1)/2
            m.bar((x+s*.6, y-.9, a+.06), (x+s*.6, y+.9, c), .06, .10, 'steel', 'metal')
            m.bar((x+s*.6, y+.9, a+.06), (x+s*.6, y-.9, c), .06, .10, 'steel', 'metal')
    m.block('Machinery', (x-.72, y-1.05, z), (x+.72, y+1.05, z+.12), 'amber', 'worn', .02)
    m.solid('Machinery', (x-.6, y-.9, 0), (x+.6, y+.9, z))
    if pod:
        with m.at((x, y-1.075, z+.58), 0, 3, 0):
            put(m, pod)
            m.solid('Pod', (-.5, 0, -.44), (.5, 2.15, .44))
    m.pan((x, y, TOP-.03), X, -Y, 1.6, 2.3, 'orange', 'worn', .03, .05)


def shell(pens):
    """Floor, ceiling and walls."""
    m = pens('shell')
    n = int(END/2.95)
    d = END/n
    for i in range(n):
        for j in range(7):
            q = [(i*d, Y0+j*2.957), ((i+1)*d, Y0+j*2.957), ((i+1)*d, Y0+(j+1)*2.957), (i*d, Y0+(j+1)*2.957)]
            m.face([(u, v, 0) for u, v in q], Z, 'plate', 'cream2' if WALLS[1] < i*d < WALLS[3]-2 else 'wetdeck', X, k=[.86+.25*nz(u*.3, v*.3, 4.)-.03*max(0, 2-v) for u, v in q])
            x, y = (i+.5)*d, Y0+(j+.5)*2.957
            hole = 8.9 < y < 12.1 and (2.5 < x < 12. or 2*STEP+2.5 < x < 2*STEP+12.) or any(abs(x-u) < 1.6 and abs(y-v) < 1.8 for u, v in (LID_IN, LID_OUT))
            if hole:
                continue
            if rnd.random() > .16:
                m.pan((x, y, TOP), X, -Y, d-.05, 2.9, rnd.choice(['bone', 'cream2', 'bone', 'plumb']), 'worn', .05, .10, k=rnd.uniform(.8, 1.))
            else:                                                               # a panel is down: what runs above it
                for s, t in ((-.7, 'mint'), (0., 'orange'), (.5, 'steel')):
                    m.tube((x-d/2, y+s, TOP+.1), (x+d/2, y+s, TOP+.1), .07, t, 'worn', 8, ends=False)
                with m.at((x+rnd.uniform(-.5, .5), max(Y0+1.6, y-1.), .06), rnd.uniform(-20, 20), rnd.uniform(3, 9)):
                    m.box((-1.3, -1.3, 0), (1.3, 1.3, .05), 'bone', 'worn', .01)
                if rnd.random() < .7:
                    m.pipe([(x, y, TOP+.1), (x+.1, y, TOP-.8), (x+.2, y-.1, TOP-1.6)], .02, 'orange', 'soft', 5)
    m.face([(0, Y0, TOP+.42), (END, Y0, TOP+.42), (END, 8.9, TOP+.42), (0, 8.9, TOP+.42)], -Z, 'paint', 'ink', X, k=.5)      # the hall's deck from below
    m.face([(0, 12.1, TOP+.42), (END, 12.1, TOP+.42), (END, Y1, TOP+.42), (0, Y1, TOP+.42)], -Z, 'paint', 'ink', X, k=.5)
    for x0, x1 in ((0, 2.9), (11.6, 2*STEP+2.9), (2*STEP+11.6, END)):
        m.face([(x0, 8.9, TOP+.42), (x1, 8.9, TOP+.42), (x1, 12.1, TOP+.42), (x0, 12.1, TOP+.42)], -Z, 'paint', 'ink', X, k=.5)
    k = 0
    for x in [3.6*v+1.9 for v in range(24)]:                                    # her frames: a beam over, and feet that stand in the room
        if x > END-1 or min(abs(x-w) for w in WALLS) < .9 or any(abs(x-u) < 1.2 for u, _ in (LID_IN, LID_OUT)):
            continue
        k += 1
        stair = x < 12. or x > 2*STEP+2.6
        m.bar((x, Y0, TOP-.16), (x, 8.7 if stair else Y1, TOP-.16), .34, .42, 'kick', 'worn', r=.05)
        for y in (Y0+.16, Y1-.16):
            if y < 0 and WALLS[0] < x < WALLS[1]:                                # the wall of goodbyes is there
                continue
            if not stair or y < 0:
                m.block('Rib', (x-.19, y-.22, 0), (x+.19, y+.22, TOP-.3), 'kick', 'worn', .04)
        if k % 2 == 0:
            for y in (1.0, 7.0):
                m.block('Rib', (x-.17, y-.17, 0), (x+.17, y+.17, TOP-.3), 'bone', 'worn', .05)
                m.box((x-.20, y-.20, .0), (x+.20, y+.20, .95), 'teal', 'worn', .04)
                m.box((x-.205, y-.205, .95), (x+.205, y+.205, 1.05), 'amber', 'worn', .01)
        m.strip((x-.02, 2.6, TOP-.385), (x-.02, 5.2, TOP-.385), .10, -Z, 'paint', 'plumb')
    m.solid('Deck', (0, Y0, -.4), (END, Y1, 0))
    m.box((-.1, Y0, -.42), (END+.1, Y1, -.02), 'plumb', 'worn', 0.)
    for y, c in ((Y0, (Y0-.3, Y0)), (Y1, (Y1, Y1+.3))):
        h.wall(m, 'x', (0, END), c, (0, TOP), [], 'teal', 'b' if y < 0 else 'a', 'cream2')
    h.wall(m, 'y', (Y0, Y1), (-.3, 0), (0, TOP), [], 'teal', 'b', 'cream2')
    h.wall(m, 'y', (Y0, Y1), (END, END+.3), (0, TOP), [], 'teal', 'a', 'cream2')
    for i, x in enumerate(WALLS):
        t = ('teal', 'mint', 'lilac', 'teal')[i]
        h.wall(m, 'y', (Y0, Y1), (x-.15, x+.15), (0, TOP), [(*DOOR, 0, 2.8)], t, 'ab', 'cream2')
        for s in (-1, 1):
            m.box((x+s*.16-.03, DOOR[0]-.1, 2.9), (x+s*.16+.03, DOOR[1]+.1, 3.55), 'ink', 'metal', .02)
            sign = {(0, 1): 'w_bags', (0, -1): 'w_bags', (1, -1): 'w_board', (1, 1): 'w_bags', (2, -1): 'w_wake', (2, 1): 'w_board', (3, 1): 'w_wake', (3, -1): 'w_up'}[(i, s)]
            m.print(sign, (x+s*.195, 3.9, 3.225), Y if s > 0 else -Y, Z, 2.5)
        y = DOOR[0]+(.75, 1.9, .45, .9)[i]                                         # its sliding leaf, stuck part of the way
        m.solid('Bulkhead', (x-.05, DOOR[0]-.02, 0), (x+.05, DOOR[0]+(y-DOOR[0])*.6, 2.8))
        m.box((x-.05, DOOR[0], 0), (x+.05, DOOR[0]+(y-DOOR[0])*.6, 2.8), 'orange', 'worn', .02)
    for x in range(3, int(END), 6):                                              # emergency strips along the floor, half of them dead
        on = rnd.random() < .6
        m.strip((x, Y1-.03, .32), (x+1.6, Y1-.03, .32), .06, -Y, 'glow' if on else 'paint', (1., .55, .25) if on else 'plumb')
        if on:
            m.light((x+.8, Y1-.8, .7), 'service', 11.)


def stairs(pens):
    m = pens('stairs')
    h.stair(m, (2.9, 11.6), (9.1, 11.9), 0, -F, 'NegX', 'teal')
    h.stair(m, (2*STEP+2.9, 2*STEP+11.6), (9.1, 11.9), 0, -F, 'PosX', 'teal')
    # where you waited with your family
    for x, y, a in ((2.6, 5.9, 0), (5.2, 6.0, 3), (2.4, .2, 0), (2.4, -.9, 180), (5.2, .2, 0), (5.3, -1., 176), (9.2, -1.8, 150), (2.2, -3.6, 0), (4.9, -3.7, 4)):
        h.sofa(m, x, y, 2.4, a, 'seatb')
    h.table(m, 6.2, 2.6, .55, 'cream2')
    with m.at((0, 0, 0), 180):
        h.vending(m, -4., 5.2, 'orange')
        h.vending(m, -5.6, 5.2, 'mint')
    b.lamp(m, 11.4, 1.4, 250, 1.9)
    m.light((-0+5.0, -5.0, 1.4), 'pod', 7.)
    h.plant(m, 1.2, 7.8, 0, 1.8, False, .8)
    h.plant(m, 12.6, -5.2, 0, 1.6, False, .7)
    m.print('w_steps', (9.4, Y1-.045, 1.9), X, Z, 1.0)
    # the other: the salvagers bring their things in this way
    x = 2*STEP
    b.lamp(m, x+3.4, 3.2, 150, 1.9)
    b.crate(m, x+5.4, 1.2, 10, tint='olive', open_=True)
    b.crate(m, x+7.0, .8, -14, tint='orange')
    b.drum(m, x+9.6, 2.4, .65, .7, 'orange', 40)
    b.cable(m, [(x+3.4, 3.2, .04), (x+6., 4.4, .03), (x+9.4, 2.8, .05)], .02, 'orange')
    with m.at((x, 0, 0), 180):
        h.lockers(m, -12.4, 5.6, 8, 'teal')
    h.desk(m, x+10.4, 6.0, 0, False, 1.6)
    h.chair(m, x+10.2, 5.0, 30, 'seatb', True)


def lockers(pens):
    """Lockers for what you took off, the counter for what you brought, and the wall people left photographs on."""
    m = pens('lockers')
    for x in (16.4, 20.6):
        for y, a in ((8.6, 90), (8.6, -90)):
            with m.at((x, 0, 0), a):
                h.lockers(m, 7.2 if a > 0 else -13.4, -.52, 11, 'mint' if x < 18 else 'lilac')
        m.box((x+1.9, 7.4, .36), (x+2.3, 12.8, .46), 'brown', 'worn', .03)
        for v in (7.8, 10.1, 12.4):
            m.box((x+1.98, v-.05, 0), (x+2.22, v+.05, .36), 'plumb', 'metal', .01)
        m.solid('Machinery', (x+1.9, 7.4, 0), (x+2.3, 12.8, .46))
    h.counter(m, 24.4, 31.2, 7.2, .8, 'lilac')
    for i in range(6):
        b.cage(m, 24.6+i*1.2, 13.9, rnd.uniform(-2, 2))
    for x, y, a, t, o in ((25.6, 9.4, 20, 'coral', False), (26.5, 9.1, -10, 'olive', True), (28.8, 10.0, 70, 'navy', False), (30.3, 9.2, 5, 'amber', False)):
        b.bag(m, x, y, a, t, o)
    m.box((14.6, Y0+.02, 1.15), (32.4, Y0+.07, 2.75), 'brown', 'worn', .02)          # the wall of goodbyes
    m.print('w_bye', (23.5, Y0+.10, 2.98), -X, Z, 5.2)
    for i in range(150):
        n = rnd.choice(['photo', 'photo', 'kidsun', 'paper'])
        a = rnd.uniform(-.16, .16)
        m.sheet(n, (rnd.uniform(14.9, 32.1), Y0+.075+rnd.random()*.012, rnd.uniform(1.28, 2.62)), Vector((-cos(a), 0, sin(a))), Vector((sin(a), 0, cos(a))), .19 if n != 'paper' else .22, 0.)
    for i in range(40):                                                          # and what fell off it, and the candles
        m.sheet(rnd.choice(['photo', 'kidsun', 'paper']), (rnd.uniform(15, 32), Y0+abs(rnd.gauss(.2, .7))+.15, .014+rnd.random()*.004), X, Y, .18, rnd.random()*6)
    for i in range(22):
        x, y, z = rnd.uniform(16, 31), Y0+rnd.uniform(.15, .6), rnd.uniform(.08, .22)
        m.tube((x, y, 0), (x, y, z), .035, rnd.choice(['cream2', 'coral', 'white']), 'soft', 8)
    for x in (18.4, 23.2, 28.4):                                                # one of them has been lit again
        m.light((x, Y0+.5, .55), 'fire', 7.)
        for i in range(5):
            m.ball((x+rnd.uniform(-.6, .6), Y0+rnd.uniform(.2, .6), .20+rnd.random()*.04), .018, (1., .75, .3), 'lamp', 6)
    b.lamp(m, 27.4, 11.2, 60, 1.7)
    b.bear(m, 21.6, Y0+.7, 160)
    b.bear(m, 27.3, Y0+.5, 200)
    for x in (16.4, 20.2, 24., 27.8, 31.4):                                      # the queue's posts and ropes
        for y in (.2, 1.7):
            m.tube((x, y, 0), (x, y, .95), .03, 'steel', 'metal', 8)
            m.tube((x, y, 0), (x, y, .04), .17, 'plumb', 'metal', 12)
            if x < 31:
                m.pipe([(x, y, .88), (x+1.2, y, .66), (x+2.6, y, .66), (x+3.8, y, .88)], .022, 'coral', 'soft', 6)
    for x, y, a in ((18.2, 9.2, 10), (18.0, 11.0, 200), (22.4, 8.2, 60), (19.0, 4.6, 95)):
        b.shoes(m, x, y, a)
    for _ in range(9):
        b.cloth(m, rnd.uniform(17, 24), rnd.uniform(6.6, 12.), rnd.choice(['cloth1', 'cloth2', 'cloth4', 'white']), rnd.uniform(.2, .36))
    for i in range(6):
        m.loose((rnd.uniform(15, 32), rnd.uniform(-4, 6), .03))


def boarding(pens, level):
    """Two rows of cradles either side of the hoist. The last ones aboard never went up."""
    m = pens('boarding')
    pods = ['pod_a', 'pod_c', None, 'pod_live', 'pod_c', None]
    for i, x in enumerate((36.0, 45.2, 48.4, 51.6, 54.8)):
        cradle(m, x, -5.2, 0, pods[i])
    for i, x in enumerate((36.0, 39.2, 42.4, 45.6, 48.8, 52.0, 55.2)):
        cradle(m, x, 13.0, 180, pods[(i*2+1) % 6])
    for i, x in enumerate((37.4, 40.6, 43.8, 47.0, 50.2, 53.4)):                 # and a row down the middle
        cradle(m, x, 7.5, 0, pods[(i*5+2) % 6])
    for i, x in enumerate((46.6, 49.8, 53.0)):
        cradle(m, x, .3, 180, pods[(i+3) % 6], False)
    b.lamp(m, 43.9, 2.0, 215, 1.9)
    hoist(m, *LID_IN, 1.5, 'pod_a')
    level.light(tuple(TILT @ Vector((LID_IN[0], -1.8, F+2.6))), 'alarm', 6.)
    level.light(tuple(TILT @ Vector((45.2, -4., F+1.8))), 'pod', 5.)
    for x in (37.6, 40.8, 44., 47.2, 50.4, 53.6):                                                  # curtains on rails between the cradles
        m.tube((x, 9.9, 2.4), (x, Y1, 2.4), .02, 'steel', 'metal', 6)
        n = 12
        w = rnd.uniform(1.4, 3.2)
        for i in range(n):
            y0, y1 = Y1-.2-w*i/n, Y1-.2-w*(i+1)/n
            a, c = .07*(-1)**i, -.07*(-1)**i
            for g in (1, -1):
                m.face([(x+a, y0, .25), (x+c, y1, .25), (x+c, y1, 2.38), (x+a, y0, 2.38)], X*g, 'soft', 'mint', Y, k=.8+.2*(i % 2))
    m.bar((34., 6.4, TOP-.3), (57., 6.4, TOP-.3), .20, .30, 'orange', 'worn', r=.03)         # a hoist rail for the cradles
    m.block('Machinery', (46.4, 6.0, TOP-1.0), (47.4, 6.8, TOP-.4), 'amber', 'worn', .05)
    m.pipe([(46.9, 6.4, TOP-1.), (46.9, 6.4, 1.9)], .02, 'steel', 'metal', 5)
    m.box((46.4, 6.25, 1.7), (47.4, 6.55, 1.9), 'steel', 'metal', .03)
    h.desk(m, 50.4, 5.7, 180, True, 1.7)
    h.desk(m, 52.4, 5.7, 180, False, 1.7)
    h.chair(m, 50.4, 6.6, 180, 'seatb')
    m.print('w_steps', (41.2, Y1-.045, 1.9), X, Z, 1.0)
    m.print('w_steps', (47.2, Y1-.045, 1.9), X, Z, 1.0)
    for x, t in ((34.4, 'white'), (56.4, 'white')):
        with m.at((x, 7.0, 0), 90 if x < 40 else -90):
            h.shelves(m, -.9, -.45, 1.8, 2.1, .6, t, 'medical')
    for _ in range(16):
        b.cloth(m, rnd.uniform(35, 56), rnd.uniform(-4.6, 9), rnd.choice(['white', 'white', 'cloth2', 'cloth3']), rnd.uniform(.2, .4))
    for i in range(8):
        m.loose((rnd.uniform(35, 56), rnd.uniform(-2.4, 9), .03))


def waking(pens, level):
    m = pens('waking')
    hoist(m, *LID_OUT, .5, 'pod_c')
    for i, y in enumerate((-5.0, -2.3)):
        for x in (59.6, 62.6, 65.6):
            if (x, y) != (62.6, -2.3):
                h.bed(m, x, y, 90, rnd.choice(['cream', 'white']))
    with m.at((0, 0, 0)):
        h.scanner(m, 69.4, -3.4, 90)
        h.counter(m, 58.2, 62.6, 13.2, .8, 'mint')
        h.shelves(m, 58.4, 13.9, 2.0, 2.1, .5, 'white', 'medical')
        h.shelves(m, 60.8, 13.9, 1.6, 2.1, .7, 'white', 'cabinet')
    for x, y, a in ((59.6, 9.6, 90), (62.6, 10.4, 90)):
        h.bed(m, x, y, a, 'white')
    with m.at((0, 0, 0), 180):
        h.lockers(m, -71.4, 5.6, 9, 'mint')
    m.light((60., -4., 1.5), 'pod', 7.)
    for i in range(3):                                                           # showers
        x = 68.4+i*1.15
        m.pan((x, Y1-.05, 1.2), X, Z, 1.05, 2.3, 'mint', 'worn', .03, .06)
        m.solid('Bulkhead', (x-.56, 12.9, 0), (x-.50, Y1, 2.2))
        m.box((x-.56, 12.9, 0), (x-.50, Y1, 2.2), 'cream2', 'worn', .01)
        m.pipe([(x, Y1-.05, 1.2), (x, Y1-.10, 2.2), (x, Y1-.4, 2.3)], .02, 'steel', 'metal', 6)
        m.tube((x, Y1-.4, 2.3), (x, Y1-.4, 2.24), .09, 'steel', 'metal', 10)
    for x, a in ((59.4, 178), (61.0, 170), (64.0, 184)):
        h.chair(m, x, 7.6, a, 'seat')
    h.table(m, 60.2, 6.4, .5, 'cream2')
    b.lamp(m, 70.2, 6.6, 120, 1.8)
    b.boots(m, ((57.5, 3.9, 71., 3.9), (72.5, 3.9, 73.4, 9.)))
    for _ in range(7):
        b.cloth(m, rnd.uniform(58, 71), rnd.uniform(-3, 6), 'white', rnd.uniform(.25, .4))


def draw(pens, level):
    def low(n):
        m = pens(n)
        m.T = TILT @ b.Matrix.Translation((0, 0, F))
        return m
    shell(low)
    stairs(low)
    lockers(low)
    boarding(low, level)
    waking(low, level)
    m = low('stains')
    b.dirt(m, 110, (1, END-1), (Y0+1, 9))
    a = LEAN*pi/180                                                              # what leaked in lies along the low wall, level
    edge = Vector((0, -3.7, F))
    z = (TILT @ edge).z
    y = lambda v: (TILT @ Vector((0, v, F))).y
    for i in range(28):
        x0, x1 = END*i/28, END*(i+1)/28
        level.face([(x0, y(-3.7), z+.002), (x1, y(-3.7), z+.002), (x1, y(Y0), z+.002), (x0, y(Y0), z+.002)], Z, 'water', 'tidal', X, k=1.2)


h.SUN = dict(way=(0, 0, -1), energy=0., world=.06)
h.SHOTS = {n: (tuple(TILT @ Vector((e[0], e[1], e[2]+F))), tuple(TILT @ Vector((t[0], t[1], t[2]+F))), f) for n, (e, t, f) in {
    'stair': ((13., -3.4, 1.7), (3., 9., 1.8), 18), 'goodbyes': ((15., 1.4, 1.7), (25., -6.2, 1.6), 18), 'lockers': ((32.6, 5.9, 1.7), (18., 9.6, 1.2), 18), 'boarding': ((34.4, 4.2, 1.7), (47., 0.4, 1.3), 18), 'hoist': ((45.4, 3.4, 1.7), (40.8, -.4, 1.9), 20), 'waking': ((71., 1.2, 1.7), (60., 5., 1.2), 18)}.items()}

if __name__ == '__main__':
    b.run('cryo_low', 'Boarding and Waking, under the cryo hall', draw)
