"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/storage.py -- [--shots <folder> [name ...]]

The store under the hub: everything a new town would need, in three hundred cargo boxes. Rows of them stand two and three
high with narrow ways between, so there are two floors: the deck, and the tops of the second boxes, with plates laid across
the gaps. A crane runs over the middle way with a box still in its grab; to starboard aft a whole block has gone over; at
the fore end are the loadmaster's office, the cage for what was worth locking up, and the cold store.
A stair goes up the third way to a hatch in the hub's floor. Aft the wall is torn out and the boxes have spilled into the mud.

Frame: the hub's own (x toward the nose, y to port), its deck at z `F`."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import hub_wreck as w
import cryo_block as b
import hub as h
from cryo_block import LEAN, TILT, X, Y, Z, nz, put
from hub import C, fk
from mathutils import Matrix, Vector
from math import cos, pi, sin

rnd = w.rnd
F, H, TOP = -10.6, 10.6, 9.45                        # its deck; the hub's over it; the underside of the beams between
X0, X1, WY = 8., 113., 27.4
L, W, HI = 6.06, 2.44, 2.60                          # a box
ROWS = (3.05, 12.05, 21.05)                          # where each row of boxes begins, from the middle; a row is two deep
BLOCKS = [11.+15*i for i in range(6)]
FORE = 103.6
HATCH = (82., 92., -11.6, -8.4)
WATER = -12.05
TINTS = ('orange', 'teal', 'amber', 'lilac', 'bone', 'navyb')
h.stripped = lambda x: min(max((34-x)/26, .10), 1)
C.update(fk.hexes(navyb='3c5480'))
STENCIL = [('SEED', 'KEEP DRY'), ('TOOLS', '40 SETS'), ('HOUSE 12', 'PART 3 OF 9'), ('SCHOOL', 'DESKS'), ('WATER', 'PUMPS'), ('CLINIC', 'FRAGILE'), ('CLOTH', '900 M'), ('BOOKS', 'THIS WAY UP')]


# ------------------------------------------------------------------------------------------------ the boxes
def box(m, tint, open_=False):
    """A cargo box, one end at x 0, its doors at that end."""
    a, c = .06, W/2
    for s in (-1, 1):                                                        # corrugated sides
        n = 16
        for i in range(n):
            x0, x1 = .16+i*(L-.32)/n, .16+(i+1)*(L-.32)/n
            d = -.045 if i % 2 else 0.
            m.face([(x0+.03, s*(c+d), .16), (x1-.03, s*(c+d), .16), (x1-.03, s*(c+d), HI-.14), (x0+.03, s*(c+d), HI-.14)], Y*s, 'worn', tint, k=.86 if d else 1.)
            e = 0. if i % 2 else -.045
            if i < n-1:
                m.face([(x1-.03, s*(c+d), .16), (x1+.03, s*(c+e), .16), (x1+.03, s*(c+e), HI-.14), (x1-.03, s*(c+d), HI-.14)], Vector((.7 if d == 0 else -.7, s, 0)), 'worn', tint, k=.75 if d == 0 else 1.1)
        for z in (.09, HI-.08):
            m.bar((0, s*(c-.05), z), (L, s*(c-.05), z), .13, .17, tint, 'worn', r=.015)
        if open_:
            m.face([(0, s*(c-.08), .1), (L, s*(c-.08), .1), (L, s*(c-.08), HI-.1), (0, s*(c-.08), HI-.1)], Y*-s, 'worn', 'shellb', k=.6)
    m.face([(0, -c, HI-.02), (L, -c, HI-.02), (L, c, HI-.02), (0, c, HI-.02)], Z, 'worn', tint, k=.9)
    for i in range(7):
        x = .5+i*.84
        m.bar((x, -c+.12, HI-.012), (x, c-.12, HI-.012), .30, .02, tint, 'worn', ends=False, r=0.)
    m.face([(0, -c, .02), (L, -c, .02), (L, c, .02), (0, c, .02)], -Z, 'paint', 'char')
    for x in (0, L):
        for s in (-1, 1):
            m.bar((x+(.07 if x == 0 else -.07), s*(c-.07), 0), (x+(.07 if x == 0 else -.07), s*(c-.07), HI), .15, .15, tint, 'worn', r=.015)
            for z in (0, HI-.13):                                            # corner castings
                m.box((x-.02 if x == 0 else x-.17, s*c-(.17 if s > 0 else -.0), z), (x+.17 if x == 0 else x+.02, s*c+(.0 if s > 0 else .17), z+.13), 'kick', 'metal', .02)
    m.face([(L-.05, -c+.1, .1), (L-.05, c-.1, .1), (L-.05, c-.1, HI-.1), (L-.05, -c+.1, HI-.1)], X, 'worn', tint, k=.95)
    for i in range(5):
        y = -.92+i*.46
        m.bar((L-.045, y, .2), (L-.045, y, HI-.2), .05, .14, tint, 'worn', up=Y, ends=False, r=0.)
    def leaf(s):                                                               # a door, its hinge at y 0, reaching +y
        g = c-.16
        m.box((-.03, 0, .16), (.03, g, HI-.16), tint, 'worn', .015)
        for z in (.55, 1.25, 1.95):
            m.box((-.05, .10, z-.06), (-.03, g-.08, z+.06), tint, 'worn', .01)
        for y in (.38, .78):
            m.tube((-.075, y, .2), (-.075, y, HI-.2), .022, 'steel', 'metal', 6)
            m.box((-.10, y-.03, 1.02), (-.05, y+.24, 1.08), 'steel', 'metal', .008)
            for z in (.35, HI-.4):
                m.box((-.09, y-.05, z), (-.03, y+.05, z+.07), 'kick', 'metal', .005)
    if open_:
        m.face([(.06, -c+.1, .13), (L-.08, -c+.1, .13), (L-.08, c-.1, .13), (.06, c-.1, .13)], Z, 'wood', 'brown', X, k=.8)
        m.face([(.06, -c+.1, HI-.12), (L-.08, -c+.1, HI-.12), (L-.08, c-.1, HI-.12), (.06, c-.1, HI-.12)], -Z, 'worn', 'char')
        m.face([(L-.10, -c+.1, .1), (L-.10, c-.1, .1), (L-.10, c-.1, HI-.1), (L-.10, -c+.1, HI-.1)], -X, 'worn', 'shellb', k=.5)
        for s in (-1, 1):
            with m.at((.0, s*(c-.10), 0), 172 if s > 0 else 8):
                if s < 0:
                    leaf(s)
    else:
        for s in (-1, 1):
            with m.at((.0, s*(c-.14), 0), 0 if s < 0 else 0):
                if s < 0:
                    leaf(s)
                else:
                    with m.at((0, -(c-.16), 0)):
                        leaf(s)


def protos():
    for t in TINTS:
        b.stamp('box_'+t, lambda m, t=t: box(m, t))
        b.stamp('open_'+t, lambda m, t=t: box(m, t, True))


def load(m, x, y, z, yaw=0., open_=False, roll=0., pitch=0., goods=True):
    """A box standing at (x, y, z), its doors' end there; open ones can be walked into."""
    t = rnd.choice(TINTS)
    with m.at((x, y, z), yaw, pitch, roll):
        put(m, ('open_' if open_ else 'box_')+t)
        c = W/2
        if open_:
            for lo, hi in (((0, -c, 0), (L, c, .13)), ((0, -c, HI-.13), (L, c, HI)), ((0, -c, .13), (L, -c+.1, HI-.13)), ((0, c-.1, .13), (L, c, HI-.13)), ((L-.1, -c, .13), (L, c, HI-.13))):
                m.solid('Pod', lo, hi)
            if goods:
                with m.at((0, 0, .13)):
                    fill(m)
        else:
            m.solid('Pod', (0, -c, 0), (L, c, HI))
        i = rnd.randrange(8)
        for s in (-1, 1):
            if rnd.random() < .6:
                m.print(f'st{i}', (L*rnd.uniform(.3, .7), s*(c+.006), rnd.uniform(1.3, 1.9)), X*-s, Z, 2.2)


def fill(m):
    """What a box holds: racks down one side, a way past them, something bulky at the back."""
    k = rnd.randrange(4)
    if k == 0:                                                              # racked stores
        with m.at((0, 0, 0)):
            for x in (1.0, 2.9):
                h.shelves(m, x, .70, 1.7, 2.1, .7, 'plumb', rnd.choice(['shelf', 'cabinet']), .40)
        h.crate(m, 5.1, 0, -95, tint='olive')
    elif k == 1:                                                            # beds, flat, and mattresses
        for i in range(4):
            m.box((3.2, -1.0, i*.30+.02), (5.2, .4, i*.30+.26), rnd.choice(['cream', 'ice', 'cloth3']), 'soft', .05)
        m.solid('Pod', (3.2, -1.0, 0), (5.2, .4, 1.2))
        h.lockers(m, .7, .78, 4, 'mint')
    elif k == 2:                                                            # drums of seed
        for i in range(5):
            for s in (0, 1):
                if s and i < 3:
                    continue
                keg(m, 2.0+i*.72, .72-s*.74, rnd.choice(['orange', 'mint', 'cream2']))
        m.loose((1.2, -.5, .03))
        h.crate(m, 1.0, .65, 0, tint='steel')
    else:                                                                    # somebody slept here
        h.bed(m, 4.6, .1, 0, 'olive')
        m.tube((2.6, -.6, 0), (2.6, -.6, .16), .10, 'amber', 'metal', 10)
        m.light((2.6, -.6, .5), 'fire', 5.)
        b.cabinet(m, 1.2, .80, 0)
        b.cloth(m, 2.2, .3, 'cloth1')


def keg(m, x, y, tint, z=0.):
    m.lathe((x, y, z), [(0, .27), (.03, .30), (.28, .30), (.31, .32), (.34, .30), (.60, .30), (.63, .32), (.66, .30), (.90, .30), (.93, .28), (.93, 0)], tint, 'worn', 14)
    m.solid('Pod', (x-.27, y-.27, z), (x+.27, y+.27, z+.93))


# ------------------------------------------------------------------------------------------------ the hall
def shell(pens):
    m = pens('shell')
    n = round((X1-X0)/3.5)
    d = (X1-X0)/n
    gone = lambda x, y: x < X0+3.4+4*nz(y*.2, 6.)
    for i in range(n):
        x0, x1 = X0+i*d, X0+(i+1)*d
        for j in range(16):
            y0, y1 = -WY+j*WY/8, -WY+(j+1)*WY/8
            if not gone(x0, y0):
                q = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                m.face([(u, v, 0) for u, v in q], Z, 'plate', 'wetdeck', X, k=[.84+.3*nz(u*.2, v*.2, 6.) for u, v in q])
                m.box((x0, y0, -.4), (x1, y1, -.02), 'plumb', 'worn', 0.)
                m.solid('Deck', (x0, y0, -.4), (x1, y1, 0))
            u, v = (x0+x1)/2, (y0+y1)/2
            if HATCH[0]-1 < u < HATCH[1]+1 and HATCH[2]-1.4 < v < HATCH[3]+1.4 or x0 < X0+5:
                continue
            if rnd.random() < .78:
                m.pan((u, v, TOP+.5), X, -Y, d-.1, y1-y0-.1, rnd.choice(['plumb', 'kick', 'plumb', 'shellb']), 'worn', .05, .08, k=.8)
        if i > 1:                                                            # deck beams, and the lines that run along between them
            for a, c in ((-WY, HATCH[2]-.3), (HATCH[3]+.3, WY)) if HATCH[0]-.5 < x0 < HATCH[1]+.5 else ((-WY, WY),):
                m.bar((x0, a, TOP+.22), (x0, c, TOP+.22), .30, .62, 'kick', 'worn', r=.03)
                m.bar((x0, a, TOP-.10), (x0, c, TOP-.10), .52, .07, 'plumb', 'worn', r=.01)
    for y, r, t in ((-19.2, .16, 'mint'), (-18.7, .10, 'orange'), (19., .22, 'bone'), (10.2, .14, 'mint'), (9.8, .08, 'copper'), (1.9, .08, 'orange')):
        m.tube((X0+6, y, TOP-.38), (X1, y, TOP-.38), r, t, 'worn', 10, ends=False)
        for i in range(12):
            m.tube((X0+8+i*8.4, y, TOP-.38), (X0+8.2+i*8.4, y, TOP-.38), r+.05, 'plumb', 'metal', 10)
    for x0, x1, a, c in ((X0+6, HATCH[0], -WY, WY), (HATCH[1], X1, -WY, WY), (HATCH[0], HATCH[1], -WY, HATCH[2]), (HATCH[0], HATCH[1], HATCH[3], WY)):
        m.box((x0, a, TOP+.56), (x1, c, TOP+.60), 'ink', 'paint', 0.)            # the underside of the hub's deck
    for s in (-1, 1):
        m.box((X0+4, s*(WY+.30)-.02, 0), (X1, s*(WY+.30)+.02, TOP+.6), 'char', 'paint', 0.)
    for s in (-1, 1):                                                        # sides: a panelled foot, then her frames and a ledge
        c = (WY, WY+.3) if s > 0 else (-WY-.3, -WY)
        for k in range(3):
            z = k*3.3
            if k == 0:
                h.wall(m, 'x', (X0+4, X1), c, (0, 3.2), [], 'orange', 'a' if s > 0 else 'b', 'shellb')
            else:
                m.solid('Bulkhead', (X0+4, c[0], z), (X1, c[1], z+3.4))
                for i in range(int((X1-X0-4)/3.5)):
                    if rnd.random() < .86:
                        m.pan((X0+5.8+i*3.5, s*WY, z+1.6), X*-s, Z, 3.4, 3.1, 'shellb' if (i+k) % 4 else 'plumb', 'worn', .06, .10, k=rnd.uniform(.72, .9))
                    else:
                        m.box((X0+4+i*3.5, c[0]+.02, z), (X0+7.5+i*3.5, c[1]-.02, z+3.3), 'char', 'paint', 0.)
        for i in range(int((X1-X0-4)/7)):
            x = X0+7+i*7
            m.block('Rib', (x-.22, s*WY-.45 if s > 0 else -WY, 0), (x+.22, WY if s > 0 else -WY+.45, TOP+.2), 'kick', 'worn', .04)
            m.box((x-.23, s*WY-.46 if s > 0 else -WY, 1.2), (x+.23, WY if s > 0 else -WY+.46, 1.5), 'amber', 'worn', .01)
    h.wall(m, 'y', (-WY, WY), (X1-.3, X1), (0, TOP+.5), [], 'orange', 'a', 'shellb')
    for y in range(-26, 27, 2):                                               # the aft wall, what is left of it
        z0 = rnd.uniform(4, 7) if abs(y) < 14 else 0
        m.box((X0+6.2, y, z0), (X0+6.4, y+2, TOP+.5), 'plumb', 'worn', .02)
        m.solid('Bulkhead', (X0+6.2, y, z0), (X0+6.4, y+2, TOP+.5))
        if z0:
            for i in range(3):
                p = Vector((X0+6.3, y+i*.7, z0))
                m.bar(p, p+Vector((rnd.uniform(-1.4, .4), rnd.uniform(-.3, .3), -rnd.uniform(.4, 1.8))), .05, .3, rnd.choice(['plumb', 'rust', 'kick']), 'worn')
    for s in (-1, 1):                                                         # painted ways
        for y in (2.75, 8.25, 11.8):
            for i in range(26):
                if rnd.random() < .8:
                    m.face([(12+i*3.5, s*y-.06, .005), (15.2+i*3.5, s*y-.06, .005), (15.2+i*3.5, s*y+.06, .005), (12+i*3.5, s*y+.06, .005)], Z, 'paint', 'amber', k=.8)


TOPS = []                                                  # boxes standing open on top of two others: the door's x, y, way out, block
FALLEN = lambda i, s, r: s < 0 and i in (1, 2) and r > 0          # the blocks that went over


def stacks(pens):
    """The rows. What stands open does so at a block's end, where there is room to get in."""
    for i, x in enumerate(BLOCKS):
        m = pens(f'stacks_{i}')
        for s in (-1, 1):
            for r, y0 in enumerate(ROWS):
                if FALLEN(i, s, r):
                    continue
                for a in (0, 1):
                    for d in (0, 1):
                        y = s*(y0+W/2+d*(W+.06))
                        n = rnd.choice([2, 2, 2, 3, 3, 1]) if (r, i) != (0, 5) else 2
                        if i == 0:
                            n = rnd.choice([1, 2, 1, 0])
                        if HATCH[0]-13 < x < HATCH[1]+1 and s < 0 and r < 2:
                            n = min(n, 2)
                        for k in range(n):
                            o = rnd.random() < (.42 if k == 0 else .22 if k == 2 else 0) and (i or a)   # the first ones stand against the aft wall
                            at = (x, y, k*HI) if a == 0 else (x+2*L+.1, y, k*HI)
                            j = .05 if k else 0
                            if o and k == 2:
                                TOPS.append((at[0], y, -1 if a == 0 else 1, i))
                            load(m, at[0]+rnd.uniform(-j, j), at[1]+rnd.uniform(-j, j), at[2], (0 if a == 0 else 180), o)
                        if n and rnd.random() < .7:                               # lashings
                            e = x if a == 0 else x+2*L+.1
                            f = -1 if a == 0 else 1
                            m.tube((e+f*.05, y-1.1, .1), (e+f*.05, y+1.1, HI*min(n, 2)-.1), .016, 'steel', 'metal', 5)
                            m.tube((e+f*.07, y+1.1, .1), (e+f*.07, y-1.1, HI*min(n, 2)-.1), .016, 'steel', 'metal', 5)
    m = pens('fallen')                                                       # a block and a half, over against the low wall
    for x, y, z, yaw, pitch, roll, o in (
            (27., -22., 0, 8, 0, 0, True), (28.4, -25.9, 0, -3, 0, 0, False), (33.2, -21.4, 0, 14, 0, 0, False), (27.6, -24., 2.62, 24, -4, -6, False), (33.4, -24.6, 2.7, 35, 10, 8, True),
            (41.5, -13.6, 0, -24, 0, 0, True), (44., -19., 0, 40, 0, 0, False), (48.9, -22.4, 0, 4, 0, 0, False), (45.6, -20.4, 2.62, 62, -15, 0, False), (48.7, -25.6, 0, 0, 0, 0, True),
            (51., -23.6, 2.62, 170, 5, 9, False), (36.4, -13.2, 1.30, 200, 0, 90, False), (29.4, -14., 1.30, 172, 0, 90, False), (47.8, -12.6, 0, 12, 0, 0, False), (38.6, -24.8, .5, 96, 28, 0, True)):
        load(m, x, y, z, yaw, o, roll, pitch, goods=not (pitch or roll))
    for x, y in ((31., -17.8), (40., -17.4), (37., -20.), (46., -15.8)):
        spill(m, x, y)
    m = pens('spill')                                                         # and out through the aft wall
    for x, y, z, yaw, pitch, roll, o in ((9., 2., -.5, 200, 9, 0, True), (7.5, -7.5, -.8, 150, 6, 14, False), (6.5, 10., -.9, 230, 12, -8, True), (11.4, -14., 0, 188, 0, 0, False)):
        load(m, x, y, z, yaw, o, roll, pitch, False)
    spill(m, 10.5, 5.6)
    spill(m, 11., -4.)


def spill(m, x, y):
    """What was in them: chairs for a school, kegs, cloth, books."""
    for _ in range(7):
        with m.at((x+rnd.gauss(0, 1.3), y+rnd.gauss(0, 1.1), .14), rnd.uniform(0, 360), rnd.uniform(-20, 20), rnd.choice([0, 90, 85, -90])):
            k = rnd.random()
            if k < .5:
                h.chair(m, 0, 0, 0, rnd.choice(['seat', 'seatb', 'plum']))
            elif k < .8:
                m.lathe((0, 0, 0), [(0, .27), (.03, .30), (.31, .32), (.60, .30), (.93, .28), (.93, 0)], rnd.choice(['orange', 'mint', 'cream2']), 'worn', 12)
            else:
                h.table(m, 0, 0, .5, 'bone', False)
    for _ in range(5):
        b.cloth(m, x+rnd.gauss(0, 1.6), y+rnd.gauss(0, 1.4), rnd.choice(['cloth1', 'cloth2', 'cloth3', 'cloth4']), rnd.uniform(.25, .5))
    for _ in range(14):
        m.sheet('paper', (x+rnd.gauss(0, 1.8), y+rnd.gauss(0, 1.6), .014+rnd.random()*.008), X, Y, .2, rnd.random()*6)
    w.rubble(m, x, y, 1.8, 12)
    m.loose((x+1.2, y+.4, .03))


def upstairs(pens, level):
    """Plates over the gaps at the second boxes' height, the ladders' work done by two stairs."""
    m = pens('upstairs')
    z = 2*HI
    for x0, x1, y0, y1 in ((46., 47.6, 7.99, 12.05), (76., 77.6, 7.99, 12.05), (63., 64.6, 16.95, 21.05), (30., 31.6, 7.99, 12.05), (61.4, 63., -12.05, -7.99), (76.6, 78.2, -21.05, -16.95), (63., 64.4, -3.05, 3.05), (88.2, 89.8, 16.95, 21.05)):
        b.grate(m, (x0, x1), (y0, y1), z+.13)
    for i in range(5):                                                        # and over the cross ways, along each row
        for s in (-1, 1):
            for r, y0 in enumerate(ROWS):
                if FALLEN(i, s, r) or FALLEN(i+1, s, r) or rnd.random() < .35 or i == 0:
                    continue
                y = s*(y0+rnd.choice([.9, 3.2]))
                x = BLOCKS[i]+2*L+.1
                b.grate(m, (x-.2, BLOCKS[i+1]+.2), (y-.6, y+.6), z+.13)
    for x, y, f, i in TOPS:                                                   # a plate at the door of each open box up there, over to the next block
        n = i+f
        e = (BLOCKS[n]-.2 if f > 0 else BLOCKS[n]+2*L+.3) if 0 <= n < len(BLOCKS) else x+f*1.6
        b.grate(m, (min(x, e), max(x, e)), (y-.62, y+.62), z+.135)
    b.grate(m, (92., 96.), (HATCH[2]+.1, HATCH[3]-.1), z+.13)
    for x in (92.3, 95.7):
        for y in (HATCH[2]+.3, HATCH[3]-.3):
            m.block('Rib', (x-.09, y-.09, 0), (x+.09, y+.09, z), 'orange', 'worn', .02)
    h.stair(m, (96., 103.), (HATCH[2]+.1, HATCH[3]-.1), 0, z+.13, 'NegX', 'orange')
    h.stair(m, (HATCH[0]+.2, 92.), (HATCH[2]+.1, HATCH[3]-.1), z+.13, H, 'NegX', 'orange')
    h.stair(m, (20.4, 26.), (8.5, 11.6), 0, z+.13, 'PosX', 'amber')            # the salvagers' own, by the aft wall
    b.grate(m, (26., 28.), (7.99, 12.05), z+.13)
    for _ in range(46):                                                       # cable and slings from the beams
        b.hang(level, m, (rnd.uniform(18, 110), rnd.uniform(-25, 25), TOP-.2), rnd.uniform(.5, 3.4), rnd.choice(['rubber', 'orange', 'steel', 'copper']), .024, rnd.uniform(-.2, .2))
    for _ in range(26):                                                       # on the tops: goods, bedding, somebody's lookout
        i, s, r = rnd.randrange(1, 6), rnd.choice([-1, 1]), rnd.randrange(3)
        if FALLEN(i, s, r):
            continue
        x, y = BLOCKS[i]+rnd.uniform(1, 11), s*(ROWS[r]+rnd.uniform(.6, 4.2))
        b.cloth(m, x, y, 'tarp', .4)


def crane(pens, level):
    """The store's crane: two rails over the middle way, a carriage, and a box in its grab that never got there."""
    m = pens('crane')
    for s in (-1, 1):
        m.bar((X0+8, s*3.6, TOP-.75), (X1-10, s*3.6, TOP-.75), .16, .42, 'orange', 'worn', r=.02)
        m.bar((X0+8, s*3.6, TOP-.50), (X1-10, s*3.6, TOP-.50), .34, .06, 'orange', 'worn', r=.01)
        for i in range(12):
            m.bar((X0+11+i*7, s*3.6, TOP-.5), (X0+11+i*7, s*3.6, TOP), .12, .20, 'kick', 'worn')
    x = 57.
    for e in (-1.6, 1.6):
        m.block('Machinery', (x+e-.25, -4.0, TOP-1.25), (x+e+.25, 4.0, TOP-.78), 'amber', 'worn', .04)
    m.block('Machinery', (x-1.5, -1.3, TOP-1.15), (x+1.5, 1.3, TOP-.35), 'orange', 'worn', .08)
    for y in (-.6, .6):
        m.lathe((x-.9, y, TOP-1.2), [(-.3, .34), (-.26, .40), (-.22, .34), (.22, .34), (.26, .40), (.3, .34)], 'plumb', 'metal', 14, X)
    z = 4.7
    with m.at((x, 0, z), 9, 0, -4):
        for u in (-2.6, 2.6):
            for v in (-1., 1.):
                m.tube((u*.3, v*.5, TOP-1.2-z), (u, v, HI+.34), .022, 'steel', 'metal', 5)
        m.box((-3.0, -1.16, HI+.10), (3.0, -.92, HI+.34), 'amber', 'worn', .02)
        m.box((-3.0, .92, HI+.10), (3.0, 1.16, HI+.34), 'amber', 'worn', .02)
        for u in (-2.8, 0, 2.8):
            m.box((u-.12, -1.16, HI+.12), (u+.12, 1.16, HI+.32), 'amber', 'worn', .02)
        load(m, -L/2, 0, 0)
    b.lamp(m, 57., 4.0-7.0, 0, 1.8)


def tractor(m, x, y, yaw, tint='orange'):
    """A field tractor for the first spring, chained down where it was loaded."""
    with m.at((x, y, 0), yaw):
        def wheel(u, v, r, t):
            m.lathe((u, v-t/2, r), [(0, r*.62), (0, r*.93), (t*.12, r), (t*.88, r), (t, r*.93), (t, r*.62)], 'rubber', 'soft', 20, Y)
            for s in (0, 1):
                m.lathe((u, v-t/2+(t*.08 if s else t*.92), r), [(0, 0), (.0, r*.64)], 'amber', 'worn', 14, Y if s else -Y)
                m.tube((u, v+(-.5 if s else .5)*t*1.02, r), (u, v+(-.5 if s else .5)*t*.8, r), r*.2, 'kick', 'metal', 8)
            for i in range(20):                                                 # lugs
                a = i*2*pi/20
                p = Vector((u+cos(a)*r, v, r+sin(a)*r))
                m.bar(p-Y*t*.46+X*.03, p+Y*t*(.0 if i % 2 else .46), .07, .06, 'rubber', 'soft', up=(cos(a), 0, sin(a)), ends=True, r=0.)
        for s in (-1, 1):
            wheel(-.9, s*.98, .82, .50)
            wheel(1.35, s*.88, .52, .34)
            m.box((-1.75, s*.98-.30, 1.66), (-.05, s*.98+.30, 1.74), tint, 'worn', .03)
            m.bar((-.05, s*.98, 1.70), (.12, s*.98, 1.2), .60, .06, tint, 'worn')
        m.box((-.4, -.42, .62), (2.0, .42, .95), 'kick', 'worn', .05)
        m.box((.35, -.40, .95), (2.05, .40, 1.62), tint, 'worn', .10)
        m.box((2.03, -.32, 1.0), (2.09, .32, 1.52), 'ink', 'metal', .02)
        for i in range(5):
            m.bar((2.10, -.28, 1.06+i*.10), (2.10, .28, 1.06+i*.10), .02, .03, 'steel', 'metal')
        for s in (-1, 1):
            m.ball((2.06, s*.26, 1.60), .08, 'cream', 'paint', 8)
            for a in (-1.5, .25):
                m.bar((a, s*.62, 1.2), (a+(.1 if a < 0 else -.1), s*.56, 2.62), .07, .07, 'kick', 'worn')
        m.box((-1.55, -.72, 2.6), (.35, .72, 2.70), tint, 'worn', .04)
        m.box((-1.2, -.28, 1.2), (-.7, .28, 1.34), 'brown', 'soft', .04)
        m.box((-1.28, -.28, 1.3), (-1.16, .28, 1.8), 'brown', 'soft', .04)
        m.tube((.2, 0, 1.3), (-.15, 0, 1.75), .02, 'kick', 'metal', 6)
        m.lathe((-.18, 0, 1.75), [(-.02, .19), (.0, .21), (.02, .19)], 'rubber', 'soft', 16, (-.6, 0, .8))
        m.tube((1.1, .25, 1.6), (1.1, .25, 2.4), .04, 'steel', 'metal', 8)
        m.solid('Machinery', (-1.8, -1.25, 0), (2.1, 1.25, 1.6))
        m.solid('Machinery', (-1.6, -.72, 2.5), (.35, .72, 2.72))
        m.holds('toolbox', (-1.75, 0, .9), -90)
        for u, v in ((-1.9, -1.6), (-1.9, 1.6), (2.3, -1.5), (2.3, 1.5)):
            m.tube((u, v, .03), (u*.72, v*.5, .75), .02, 'steel', 'metal', 5)


def middle(pens):
    """The middle way: what was too big for a box, and the carts of whoever is emptying the place."""
    m = pens('middle')
    tractor(m, 71., .6, 184)
    tractor(m, 78.4, -.9, 176, 'teal')
    for x, y, a, t in ((21., .9, 14, 'teal'), (35.6, -1.4, -8, 'orange'), (45., 1.3, 95, 'amber')):       # flat carts with crates on
        with m.at((x, y, 0), a):
            m.block('Machinery', (-1.2, -.62, .28), (1.2, .62, .40), t, 'worn', .03)
            for u in (-.9, .9):
                for v in (-.5, .5):
                    m.tube((u, v-.06, .15), (u, v+.06, .15), .15, 'rubber', 'soft', 12)
            m.pipe([(-1.18, -.5, .4), (-1.3, -.5, 1.15), (-1.3, .5, 1.15), (-1.18, .5, .4)], .025, 'steel', 'metal')
            h.crate(m, -.45, 0, rnd.uniform(-8, 8), tint=rnd.choice(['olive', 'orange', 'steel']), z=.4)
            h.crate(m, .65, .05, 90+rnd.uniform(-8, 8), w=.9, tint='plumb', z=.4)
    for x, y in ((26., -1.8), (52., 2.), (84., 1.6), (94., -1.2), (99.4, 20.4), (100., 2.6), (39.4, 9.8), (69.4, 14.6), (54.6, -10.), (39.4, 23.)):
        n = rnd.randint(3, 6)
        t = rnd.choice(['orange', 'mint', 'cream2'])
        for i in range(n):
            keg(m, x+(i % 3)*.66, y+(i//3)*.66, t)
        if rnd.random() < .6:
            keg(m, x+.3, y+.3, t, .94)
    for x, y, a in ((24.6, 9., 90), (54.4, 23.2, 90), (69.2, -14., -90), (84.4, 14., 90), (99., -22., 0), (54.6, 5.2, 90), (39.6, 5., 90)):     # riggers' cabinets and the fire points
        with m.at((x, y, 0), a):
            b.cabinet(m, 0, 0, 0)
    for x, y, a in ((18.6, 5., 200), (32., .4, 70), (48., -9.8, 190), (66.4, 10., 20), (81., -.4, 160), (98.4, 9.6, 210), (40., -15.6, 60), (69.4, 23.8, 180)):
        b.lamp(m, x, y, a, 1.9)
    for x, y, a in ((14.4, 1.8, .6), (25.2, -9.8, .7), (17., -3.6, .5)):
        h.drum(m, x, y, .75, .8, 'orange', a*90)
    b.boots(m, ((13, .3, 60, -.2), (60, -.2, 80, 2.2), (54.6, 0, 54.8, 10), (24.6, 0, 24.8, 10), (80, 2.2, 101, -6)))
    w.grime(m, 260, (12, 112), (-26, 26))
    for _ in range(26):
        w.rubble(m, rnd.uniform(12, 110), rnd.choice([0, 10, -10, 19.4, -19.4])+rnd.uniform(-1.4, 1.4), 1.2, 5)
    for i in range(30):
        m.loose((rnd.uniform(14, 102), rnd.choice([-1, 1])*rnd.choice([1.6, 10., 19.2]), .03))


def fore(pens, level):
    """The fore end: the cold store to starboard, the loadmaster in the middle, the cage to port."""
    m = pens('cold')
    y0, y1, z = -WY, -13.6, 3.6
    h.wall(m, 'y', (y0, y1), (FORE-.2, FORE+.2), (0, z), [(-21.4, -19.2, 0, 2.6)], 'mint', 'ab', 'cream2', bare=.03)
    h.wall(m, 'x', (FORE, X1-.3), (y1-.2, y1+.2), (0, z), [], 'mint', 'ab', 'cream2', bare=.03)
    m.block('Bulkhead', (FORE-.2, y0, z), (X1-.3, y1+.2, z+.25), 'cream2', 'worn', .04)
    with m.at((FORE-.42, -21.4, 0)):                                           # its sliding door, a gap left
        m.block('Bulkhead', (-.16, -1.35, .05), (.02, .95, 2.7), 'bone', 'worn', .05)
        m.box((-.20, -1.2, 1.0), (-.16, -.9, 1.5), 'steel', 'metal', .02)
        m.bar((-.12, -1.6, 2.82), (-.12, 3.2, 2.82), .10, .12, 'plumb', 'metal')
    m.print('s_cold', (FORE-.29, -20.3, 3.1), -Y, Z, 2.6)
    for k in range(3):                                                         # racks of small steel drawers, frosted
        for j in range(3):
            with m.at((FORE+2.2+j*2.7, -25.6+k*3.7, 0), 0):
                m.block('Machinery', (-1.0, -.45, 0), (1.0, .45, 2.2), 'steel', 'worn', .03)
                for s in (-1, 1):
                    for u in range(5):
                        for v in range(6):
                            m.pan((-.8+u*.4, s*.45, .3+v*.34), X*-s, Z, .37, .31, 'frost' if (u*7+v*3+k) % 5 else 'ice', 'worn', .02, .015)
                            m.bar((-.88+u*.4, s*.485, .3+v*.34), (-.72+u*.4, s*.485, .3+v*.34), .015, .02, 'plumb', 'metal', ends=False, r=0.)
                m.holds('drawers', (0, .45*(-1)**k, 1.), 0 if k % 2 else 180)
                b.icicles(m, (-.9, -.47, 2.2), (.9, -.47, 2.2), 7, .22)
    b.icicles(m, (FORE+.4, -14., z-.02), (X1-.5, -14., z-.02), 22, .6)
    for i in range(30):
        m.splat((rnd.uniform(FORE+.5, X1-.6), rnd.uniform(-27, -14), .01+i*.0004), X, Y, rnd.uniform(.4, 1.3), 'frost' if i % 3 else 'ice', 'soft', 19, i, jag=.6)
    m.light((FORE+4, -21., 2.6), 'pod', 9.)

    m = pens('office')                                                         # the loadmaster: a glazed office on the deck, its roof a place to stand
    y0, y1, z = -5.4, 5.4, 3.1
    h.wall(m, 'y', (y0, y1), (FORE-.12, FORE+.12), (0, z), [(-3.6, 0., 1.05, 2.5), (.8, 2.0, 0, 2.3), (2.6, 4.8, 1.05, 2.5)], 'orange', 'ab', 'cream2', bare=.05)
    for s in (y0, y1):
        h.wall(m, 'x', (FORE, X1-.3), (s-.12, s+.12), (0, z), [(FORE+2.6, FORE+3.8, 0, 2.3)] if s > 0 else [], 'orange', 'ab', 'cream2', bare=.05)
    m.block('Deck', (FORE-.3, y0-.3, z), (X1-.3, y1+.3, z+.2), 'kick', 'worn', .04)
    h.rail(m, (FORE-.2, y0), (FORE-.2, y1), z+.2)
    h.shards(m, 'y', -3.6, 0., FORE, 1.05, 2.5)
    m.print('s_load', (FORE-.20, 0, 2.82), -Y, Z, 2.8)
    b.board(m, FORE+8.2, 2.6, -90)
    h.desk(m, FORE+1.3, -1.8, 90, False)
    h.desk(m, FORE+1.3, 3.8, 90, False)
    h.chair(m, FORE+2.4, -1.8, 90, 'seatb')
    with m.at((0, 0, 0), 180):
        h.shelves(m, -FORE-4.2, 4.95, 1.8, 2.2, .7, 'plumb', 'cabinet')
        h.lockers(m, -FORE-8.6, 4.95, 6, 'orange')
    h.shelves(m, FORE+5.0, 4.9, 1.9, 2.2, .6, 'plumb', 'cabinet')
    h.table(m, FORE+5.4, .2, .7, 'cream2')
    for a in (20, 140, 260):
        h.chair(m, FORE+5.4+cos(a)*1.1, .2+sin(a)*1.1, a, 'seat')
    b.lamp(m, FORE+4.4, -3., 130, 1.7)

    m = pens('cage')                                                           # what was locked away, in mesh you can see but not reach through
    y0, y1, z = 11.6, WY, 4.6
    def mesh(p, q):
        p, q = Vector(p), Vector(q)
        d = (q-p).normalized()
        l = (q-p).length
        n = d.cross(Z)
        for i in range(int(l/1.8)+1):
            a = p+d*min(i*1.8, l)
            m.bar(a, a+Z*z, .08, .08, 'amber', 'worn', ends=False)
        for k in (.04, 1.2, 2.4, 3.6, z-.04):
            m.bar(p+Z*k, q+Z*k, .05, .05, 'amber', 'worn', ends=False)
        for i in range(int((l+z)/.36)):                                         # diamonds
            for t in (0, 1):
                u0, v0 = (i*.36, 0.) if i*.36 < l else (l, i*.36-l)
                k = min(u0, z-v0)
                u1, v1 = u0-k, v0+k
                f = lambda u, v: p+d*(l-u if t else u)+Z*v+n*(.01 if t else -.01)
                m.bar(f(u0, v0), f(u1, v1), .012, .012, 'steel', 'metal', ends=False, r=0.)
        c = (p+q)/2
        m.solid_in('Mullion', (-l/2, -z/2, -.05), (l/2, z/2, .05), c+Z*z/2, d, Z)
    mesh((FORE, y0, 0), (FORE, 17., 0))
    mesh((FORE, 18.6, 0), (FORE, y1, 0))
    mesh((FORE, y0, 0), (X1-.3, y0, 0))
    m.bar((FORE, 17., 2.5), (FORE, 18.6, 2.5), .10, .12, 'amber', 'worn')
    m.solid('Mullion', (FORE-.05, 17., 2.45), (FORE+.05, 18.6, z))
    with m.at((FORE-.02, 17., 0), -28):                                          # its gate, cut open
        for a, c in (((0, 0, .1), (0, 0, 2.35)), ((0, 1.5, .1), (0, 1.5, 2.35)), ((0, 0, .1), (0, 1.5, .1)), ((0, 0, 2.35), (0, 1.5, 2.35)), ((0, 0, .1), (0, 1.5, 2.35)), ((0, 0, 2.35), (0, 1.5, .1))):
            m.bar(a, c, .06, .06, 'amber', 'worn')
        m.box((-.08, 1.2, 1.0), (.08, 1.5, 1.35), 'red', 'worn', .02)
    m.print('s_cage', (FORE-.1, 17.8, 3.1), -Y, Z, 2.4)
    for i in range(4):
        x = FORE+1.4+i*2.1
        h.shelves(m, x, 26.7, 1.9, 2.3, .8, 'plumb', rnd.choice(['cabinet', 'shelf']), .5)
        if i:
            for y in (15.2, 21.2):
                with m.at((x, y, 0), 90):
                    m.block('Machinery', (-1.1, -.4, 0), (1.1, .4, 1.9), 'deep', 'worn', .04)       # safes and strong cabinets
                    for u in (-.55, .55):
                        m.box((u-.48, -.45, .1), (u+.48, -.4, 1.8), 'kick', 'worn', .02)
                        m.lathe((u+.2, -.45, 1.0), [(0, .13), (.05, .13), (.07, .10)], 'brass', 'metal', 12, -Y)
                    m.holds('pw_safe', (0, -.4, 1.0))
    h.crate(m, FORE+2., 13.6, 8, tint='steel')
    h.crate(m, FORE+2.2, 24.2, -12, tint='orange', open_=True)
    m.lies('open_gun', (FORE+4., 18., .03))
    with w.alive():
        m.strip((X1-.42, 14., 3.2), (X1-.42, 22., 3.2), .08, -X, 'glow', (1., .5, .22))
        m.light((X1-1.2, 18., 3.), 'service', 12.)


def light(pens, level):
    m = pens('lights')
    with w.alive():
        for i in range(14):
            for s in (-1, 1):
                if (i*3+s) % 5 < 3:
                    x = 18.+i*6.6
                    m.strip((x, s*(WY-.10), 3.36), (x+1.8, s*(WY-.10), 3.36), .07, Y*-s, 'glow', (1., .5, .22))
                    m.light((x+.9, s*(WY-1.), 3.1), 'service', 11.)
        for x in (24.7, 54.7, 84.7):                                           # beacons over the cross ways
            m.ball((x, 0, TOP-1.0), .13, (1., .3, .15), 'lamp', 10)
            m.light((x, 0, TOP-1.6), 'alarm', 14.)
    m.light((9., 0, 6.), 'sky', 30.)
    m.mains([(x, y, TOP-1.1) for x in (24.7, 54.7, 84.7) for y in (-13., 13.)]+[(x, 0, TOP-1.1) for x in (39.7, 69.7, 99.)], 20., 1.)
    m.light((14., -8., 5.), 'sky', 30.)
    for x, y in ((36., 0.), (64., 0.), (92., 0.), (46., 19.), (72., -19.), (72., 19.), (40., -21.), (30., 10.), (88., 10.)):     # what the salvagers have strung up
        m.tube((x, y, TOP-.2), (x, y, TOP-2.0), .012, 'rubber', 'soft', 4)
        m.lathe((x, y, TOP-2.3), [(0, .22), (.10, .20), (.26, .07), (.34, .05)], 'orange', 'worn', 12)
        with w.alive():
            m.ball((x, y, TOP-2.32), .09, (1., .9, .7), 'lamp', 8)
            m.light((x, y, TOP-2.6), 'warm', 15.)
    y1 = (F*cos(LEAN*pi/180)-WATER)/sin(LEAN*pi/180)
    a = -y1*cos(LEAN*pi/180)-F*sin(LEAN*pi/180)
    low = -WY*cos(LEAN*pi/180)-F*sin(LEAN*pi/180)
    for i in range(24):
        x0, x1 = 12+i*4.2, 12+(i+1)*4.2
        if x1 < FORE+.3:
            level.face([(x0, a, WATER), (x1, a, WATER), (x1, low, WATER), (x0, low, WATER)], Z, 'water', 'tidal', X, k=1.3)


def prints():
    p = fk.Prints()
    h.shared_prints(p)
    for i, (t, u) in enumerate(STENCIL):
        p.new(f'st{i}', 260, 110, 'shellb').text(t, .06, .50, min(.36, .88*260*7/(6*len(t)-1)/110), 'dark').text(u, .06, .16, .20, 'red', .88)
    for n, t, u, c in (('s_cold', 'COLD STORE', 'SEED AND STOCK  SHUT THE DOOR', 'mint'), ('s_load', 'LOADMASTER', 'KNOCK LOUDLY', 'orange'), ('s_cage', 'LOCKED STORE', 'TWO SIGNATURES', 'red')):
        p.new(n, 420, 90, c).text(t, .05, .42, .44, 'white').text(u, .05, .13, .17, 'cream', .9)
    p.new('b_power', 460, 100, 'orange').text('STORE POWER', .05, .3, .5, 'white')
    p.new('b_off', 260, 80, 'black').text('PULL', .30, .3, .45, 'red')
    return p


b.prints, b.protos = prints, protos


def draw(pens, level):
    def low(n):
        m = pens(n)
        m.T = TILT @ Matrix.Translation((0, 0, F))
        return m
    shell(low)
    stacks(low)
    upstairs(low, level)
    crane(low, level)
    middle(low)
    fore(low, level)
    light(low, level)


h.SUN = dict(way=(.6, -.2, -.7), energy=1.2, world=.10)
tilt = lambda v: tuple(TILT @ Vector((v[0], v[1], v[2]+F)))
h.SHOTS = {n: (tilt(e), tilt(t), f) for n, (e, t, f) in {
    'middle': ((37., 1.2, 1.7), (62., -.6, 3.4), 20), 'aisle': ((25.4, 10.2, 1.7), (50., 10., 2.4), 20), 'fallen': ((54.6, -17.6, 3.4), (34., -21., 1.6), 20), 'tops': ((92., 6.6, 7.), (62., 3., 5.6), 20),
    'fore': ((92.6, 1.2, 1.7), (106., 3., 2.), 20), 'cold': ((104.4, -20.2, 1.7), (110., -23., 1.2), 17), 'cage': ((100.4, 13., 1.9), (108., 20., 1.4), 19), 'stair': ((104., -5.9, 1.8), (90., -10.4, 5.4), 18)}.items()}

if __name__ == '__main__':
    b.run('storage', 'The store under the hub', draw)
