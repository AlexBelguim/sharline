"""Where things stand in the land office, in metres from its south-west corner (south is the hub). land_office.py builds from
these and room_skins.py paints from them.

Its one job: you picked the piece of the new world you would live on. The valley hangs on the north wall in relief, a pin for
every plot taken. She never got there. The salvagers have pinned their own map of the wreck's valley over one end of it."""
W, D, H, DADO = 6.6, 5.0, 2.75, 1.0
WINDOW = (2.75, 5.75, .98, 2.12)
HOLES = {'S': [(.6, 2.0, 0., 2.22), WINDOW], 'W': [(2.6, 3.82, 0., 2.22)]}       # the hub's door and window, by x; the back office's, by y
GONE = {'E': [(.6, 1.6, 1.006, 2.324)]}
OPEN = (.75, 1.85, .7, 1.6)
MAP = (1.15, 5.45, 1.08, 2.32)                       # x0, x1, z0, z1 on the north wall
CHEST = (1.35, 4.28, 4.15, 5.0)                      # the plan chest under it
DESK = (2.35, 2.3, 4.55, 3.0)
HOLESRACK = (6.22, 2.15, 6.6, 4.55)                  # deeds, rolled, in numbered holes
BENCH = (3.0, .06, 5.5, .50)
MODEL = (5.05, 4.38, 5.85, 5.0)
LAMP = (5.35, 2.75)
BLOCK = {'N': [(1.05, 5.95)], 'E': [(2.0, 4.7)], 'S': [(2.9, 5.6)]}
AT = 13.5-W
IN_HUB, TURN = (58.15+AT, 18.35, .02), 0.
LEFT = False

BLUE, GOLD = (.125, .215, .355), (.84, .60, .26)

SOLIDS = [('Machinery', (CHEST[0], CHEST[1], 0), (CHEST[2], CHEST[3], .94)), ('Machinery', (DESK[0], DESK[1], 0), (DESK[2], DESK[3], .80)),
          ('Machinery', (HOLESRACK[0], HOLESRACK[1], 0), (HOLESRACK[2], HOLESRACK[3], 2.16)), ('Machinery', (BENCH[0], 0, 0), (BENCH[2], BENCH[3], .47)),
          ('Machinery', (MODEL[0], MODEL[1], 0), (MODEL[2], MODEL[3], 1.32)), ('Rib', (LAMP[0]-.09, LAMP[1]-.09, 0), (LAMP[0]+.09, LAMP[1]+.09, 1.8)),
          ('Machinery', (5.52, 2.0, 0), (5.88, 2.26, .27)), ('Machinery', (.12, 4.3, 0), (.62, 4.8, .62)), ('Machinery', (2.18, .10, 0), (2.44, .36, 1.15))]
HOLDS = [('drawers', (2.05, CHEST[1], .5), 0), ('drawers', (3.45, CHEST[1], .5), 0), ('drawers', (4.2, DESK[3], .5), 180), ('cabinet', (HOLESRACK[0], 3.3, 1.3), -90), ('cabinet', (HOLESRACK[0], 2.6, .5), -90)]
LOOSE = [(2.9, 2.6, .82), (3.6, 4.5, .96), (5.1, .25, .49), (1.2, 1.3, .02)]
LAMPS = [((LAMP[0]-.12, LAMP[1]+.12, 1.74), 'work', 8.), ((3.3, 3.4, H-.4), 'pw_room', 9.)]


def flip(n, *b):
    return [(n-q[1], n-q[0], *q[2:]) for q in b]


def rise(np, u, v):
    """The new valley's height, 0 to 1, over its map (u, v from 0 to 1): two ranges and the river between."""
    river = .46+.16*np.sin(u*5.2+.4)+.05*np.sin(u*13.)
    d = abs(v-river)
    h = np.clip((d-.05)*1.9, 0, 1)**1.3
    h = h*(.72+.28*np.sin(u*17+v*9)*np.cos(v*21-u*6))+.10*np.sin(u*41+v*17)*np.sin(v*37)*np.clip(d*3-.2, 0, 1)
    return np.clip(h, 0, 1), d


def valley(sk):
    """The map itself, painted: plots along the river, woods above them, contour lines, the towns' names."""
    np = sk.np
    w, h = MAP[1]-MAP[0], MAP[3]-MAP[2]
    s = sk.Sheet('OfficeValley', w, h, 230, 330)
    u, v = s.x/w, s.y/h
    z, d = rise(np, u, v)
    s.base(.95+.10*s.n(.05)+.05*s.grain, (.60, .66, .47))
    s.stain(sk.clamp((z-.30)*3), (.25, .42, .34)), s.stain(sk.clamp((z-.62)*4), (.60, .56, .48)), s.stain(sk.clamp((z-.86)*7), (.90, .90, .86))
    s.stain(sk.clamp((.05-abs((z*12) % 1-.5)*.9+.02)*9)*.35*(z > .05), (.18, .22, .20))
    s.stain(sk.clamp((.030-d)*150), (.22, .47, .60)), s.stain(sk.clamp((.004-abs(d-.033))*500), (.88, .86, .74))
    gu, gv = u*34, v*11                                               # the plots
    row = np.floor(gv)
    gu = gu+.5*(row % 2)
    flat = sk.clamp((.33-z)*9)*(d > .045)
    pick = np.sin(np.floor(gu)*12.9898+row*78.233)*43758.5453 % 1
    for lo, hi, c in ((.0, .22, (.86, .63, .28)), (.22, .36, (.80, .40, .26)), (.36, .50, (.88, .84, .68))):
        s.stain(.62*flat*(pick >= lo)*(pick < hi), c)
    line = np.minimum(abs(gu % 1-.5)-.5, 0)+.5
    s.stain(.8*flat*sk.clamp((.045-np.minimum(gu % 1, 1-gu % 1)*.9)*30), (.94, .92, .82)), s.stain(.8*flat*sk.clamp((.05-np.minimum(gv % 1, 1-gv % 1)*.9)*30), (.94, .92, .82))
    for x, y, a, t in ((.55, .93, .62, 'NEW HOLLIN'), (2.35, .20, .50, 'LOWER FORD'), (3.35, 1.02, .55, 'HIGH MEADOW')):
        b = sk.inside(s.x, s.y, (x-.03, y-.025, x+a+.02, y+.095))
        s.stain(sk.clamp(b*300)*.92, (.13, .215, .355)), s.stain(sk.stamp(s.x, s.y, x, y, a, .07, t)*1., (.92, .90, .82))
    s.rough[:] = .62+.1*s.grain
    s.metal[:] = 0.
    s.stain(.5*sk.puddle(s, 3.9, .25, .30, s.n(.3), s.n(.03)), (.34, .27, .16))
    s.stain(.5*sk.clamp((.03-np.minimum.reduce([s.x, s.y, w-s.x, h-s.y]))*30), (.2, .2, .18))
    return s.out()


def every(sk, only=()):
    N_ = [(CHEST[0], CHEST[2], 0., .94), (MAP[0], MAP[1], MAP[2], MAP[3]), (MODEL[0], MODEL[2], 0., 1.3)]
    wall = dict(accent=BLUE, band=GOLD)
    make = {
        'OfficeN': lambda: sk.liner('OfficeN', W, H, (1.05, 3.3, 5.55), (), (), N_, [(.8, 1.2), (5.9, 1.25)], [(.45, 2.74, 1.7, .16)], (), (), (), 301, low=.06, **wall),
        'OfficeE': lambda: sk.liner('OfficeE', D, H, (.42, 2.9, 3.42, 4.42), (), flip(D, *GONE['E']), flip(D, (2.15, 4.55, 0., 2.16)), [(3.1, 1.2)], [(3.0, 2.74, 1.0, .12)], (), (), (), 302, low=.04, **wall),
        'OfficeS': lambda: sk.liner('OfficeS', W, H, (.8, 3.9, 4.35, 6.1), flip(W, *HOLES['S']), (), flip(W, (3.0, 5.5, 0., .9)), [(W-.45, 1.2), (W-2.25, 1.15)], (), [(3.5, 2.2, .45)], (), (), 303, low=.05, **wall),
        'OfficeW': lambda: sk.liner('OfficeW', D, H, (.95, 2.42, 4.0), HOLES['W'], (), [(4.3, 4.8, 0., .6)], [(2.35, 1.2), (4.1, 1.15)], [(.9, 2.74, 2.0, .30)],
                                    (), [(.30, 1.42, .95, .15, 'PLOT 11', sk.CORAL, .8), (.30, 1.20, .95, .15, 'IS MINE', sk.CORAL, .8)], (), 304, low=.14, **wall),
        'OfficeFloor': lambda: sk.welded(
            'OfficeFloor', W, D, (.50, .52, .545), ((1.95, 1.35, 4.95, 3.95), (.125, .205, .33), (.84, .60, .26)),
            [(.5, -.2, 2.1, 2.2), (.2, 1.5, 4.2, 2.3), (1.2, 3.1, 5.6, 4.25), (-.2, 2.6, 1.6, 3.8)], [CHEST, DESK, HOLESRACK, BENCH, MODEL],
            [], [(3.0, 3.35, .06, (.07, .09, .16)), (3.12, 3.55, .03, (.07, .09, .16))], [(1.2, 1.15, .75), (.7, 1.9, .4)],
            [(1.3, .4, 1.6), (1.42, .9, 1.5), (1.35, 1.45, 1.3), (1.7, 1.8, .5), (1.6, 3.3, .7), (2.0, 3.75, .5), (2.6, 3.95, 1.4), (3.4, 3.9, 1.5), (4.1, 3.95, 1.6)],
            [(.72, .66, 1.15, .12, 'TAKE A NUMBER', (.84, .60, .26), .8)], [(4.2, .9, .95), (1.3, 1.15, .5)], 305),
        'OfficeTop': lambda: sk.overhead('OfficeTop', W, D, (.75, 1.85, 3.4, 5.0), (.7, 1.6, 3.3), [OPEN], [(1.2, 1.7, .55), (.5, 4.6, .5), (4.6, 1.1, .4)], [(3.1, .3, .5)], [], 306),
        'OfficeValley': lambda: valley(sk),
        'OfficeCream': lambda: sk.enamel('OfficeCream', (.82, .80, .73), seed=311, size=1.84, px=200),
        'OfficeBlue': lambda: sk.enamel('OfficeBlue', BLUE, seed=312, size=1.84, px=200),
        'OfficeSteel': lambda: sk.enamel('OfficeSteel', (.64, .65, .65), True, seed=313, size=1.84, px=200),
        'OfficeWood': lambda: sk.wood('OfficeWood', (.56, .37, .22), seed=314),
        'OfficeSigns': lambda: sk.plates('OfficeSigns', 4, 4, signs(sk)),
    }
    for n, f in make.items():
        if not only or n in only:
            yield f()


def signs(sk):
    B, C, G, R, I = BLUE, (.90, .875, .79), GOLD, (.80, .33, .22), sk.INK
    return [('YOUR VALLEY', 'ONE PIN EACH', B, C, G, None), ('PLOTS 1-90', 'EAST BANK', C, B, G, None), ('PLOTS 91-', 'WEST BANK', C, B, G, None), ('DEEDS', 'A TO F', B, C, G, None),
            ('DEED', 'PLOT', C, I, R, 'form'), ('TAKEN', 'GOOD LUCK', R, C, C, None), ('NOW SEEING', '0412', B, G, C, None), ('BACK OFFICE', 'STAFF', B, C, G, None),
            ('WAY OUT', 'TO THE HUB', B, C, G, None), ('A HOUSE', 'FOUR ROOMS. ONE STOVE', C, B, R, None), ('SEEDS', 'WITH EVERY PLOT', (.22, .42, .32), C, G, 'bars'), ('NUMBERS', 'PULL ONE', G, I, I, None),
            ('OURS', 'X IS DONE', C, R, I, None), ('413', '', C, I, I, 'big'), ('FIRE', 'PULL PIN', R, C, C, None), ('STAMP', 'PRESS HARD', B, C, G, None)]
