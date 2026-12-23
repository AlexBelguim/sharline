"""Where things stand in the listening bar, in metres from its south-west corner (south is the hub). bar.py builds from these and
room_skins.py paints from them.

Its one job: sit still and listen. The big horn plays whatever the set in its cabinet hears; one night a week the whole bar went
quiet for the new world's own weather. The salvagers have drunk the bottom shelf and are still listening."""
W, D, H, DADO = 7.2, 5.4, 2.75, 1.0
WINDOW = (2.8, 6.2, .98, 2.12)
HOLES = {'S': [(.6, 2.0, 0., 2.22), WINDOW], 'W': [(3.85, 5.07, 0., 2.22)]}      # the hub's door and window, by x; the back bar's, by y
GONE = {'W': [(.62, 1.62, 1.006, 2.324)]}
OPEN = (2.95, 4.15, .75, 1.7)
BACK = (3.2, 4.98, 6.9, 5.4)                         # the bottles
BAR = (2.2, 3.25, 7.2, 3.85)                         # the counter; its west end turns back to BEND
BEND = 4.0                                           # (and past it a metre is left to walk in behind)
HORN = (6.42, .85, 7.2, 2.35)                        # the set's cabinet, against the east wall
MOUTH = (5.62, 1.6, 1.62)                            # the horn's mouth, .58 across
BENCH = (2.75, .06, 5.35, .56)
TABLES = ((3.4, 1.12), (4.8, 1.12))
STOOLS = (2.75, 3.5, 4.25, 5.0, 5.75, 6.5)
LAMP = (.62, 2.7)
BLOCK = {'N': [(3.1, 7.0)], 'E': [(.8, 4.0)], 'S': [(2.6, 5.5)]}
AT = 13.5-W
LEN_ = 116.                                           # hub.LEN
IN_HUB, TURN = (LEN_-(30.15+AT), -18.35, .02), 180.
LEFT = False

NAVY, PLUM, BRASS = (.115, .165, .275), (.36, .17, .26), (.82, .58, .27)

SOLIDS = [('Machinery', (BACK[0], BACK[1], 0), (BACK[2], D, 2.25)), ('Machinery', (BAR[0], BAR[1], 0), (BAR[2], BAR[3], 1.12)), ('Machinery', (BAR[0], BAR[3], 0), (BAR[0]+.6, BEND, 1.12)),
          ('Machinery', (HORN[0], HORN[1], 0), (HORN[2], HORN[3], 1.95)), ('Machinery', (MOUTH[0]+.02, 1.12, 1.12), (HORN[0], 2.08, 2.1)), ('Machinery', (BENCH[0], 0, 0), (BENCH[2], BENCH[3], .5)),
          *[('Machinery', (x-.34, y-.34, 0), (x+.34, y+.34, .74)) for x, y in TABLES], *[('Machinery', (x-.18, 2.62, 0), (x+.18, 2.98, .80)) for x in STOOLS if x != 5.0],
          ('Rib', (LAMP[0]-.09, LAMP[1]-.09, 0), (LAMP[0]+.09, LAMP[1]+.09, 1.8)), ('Machinery', (.14, 2.0, 0), (.44, 2.36, .27))]
HOLDS = [('cabinet', (3.8, BACK[1], .5), 0), ('cabinet', (6.1, BACK[1], .5), 0), ('drawers', (4.6, BAR[3], .7), 180), ('cabinet', (HORN[0], 1.6, .5), -90)]
LOOSE = [(3.1, 3.5, 1.14), (5.9, 3.5, 1.14), (4.8, 1.12, .76), (4.4, .3, .52)]
LAMPS = [((LAMP[0]+.12, LAMP[1]-.05, 1.74), 'work', 8.), ((4.6, 4.4, 1.5), 'pw_room', 8.)]


def flip(n, *b):
    return [(n-q[1], n-q[0], *q[2:]) for q in b]


def every(sk, only=()):
    N_ = [(BACK[0], BACK[2], 0., 2.25)]
    wall = dict(accent=PLUM, band=BRASS, shell=(.50, .53, .60))
    make = {
        'BarN': lambda: sk.liner('BarN', W, H, (1.95, 3.1, 6.95), (), (), N_, [(1.7, 1.2)], [(1.2, 2.74, 1.5, .16)], (), (), (), 401, low=.05, **wall),
        'BarE': lambda: sk.liner('BarE', D, H, (1.4, 2.95, 4.7), (), (), flip(D, (HORN[1], HORN[3], 0., 1.95), (BAR[1], BAR[3], 0., 1.12)), [(2.9, 1.2)], [(1.0, 2.74, 1.2, .14)], (), (), (), 402, low=.04, **wall),
        'BarS': lambda: sk.liner('BarS', W, H, (.45, 2.7, 4.8, 6.95), flip(W, *HOLES['S']), (), flip(W, (2.75, 5.35, 0., .95)), [(W-.4, 1.2), (W-2.3, 1.15)], (), [(4.7, 2.2, .45)], (), (), 403, low=.05, **wall),
        'BarW': lambda: sk.liner('BarW', D, H, (.4, 1.85, 3.6, 5.2), HOLES['W'], (GONE['W'][0],), (), [(2.4, 1.2), (3.6, 1.15)], [(2.6, 2.74, 1.6, .22)],
                                 (), [(2.12, 1.62, 1.25, .13, 'SHE IS STILL', sk.CORAL, .8), (2.12, 1.42, .95, .13, 'TALKING', sk.CORAL, .8)], (), 404, low=.12, **wall),
        'BarFloor': lambda: sk.welded(
            'BarFloor', W, D, (.40, .42, .47), ((2.55, .72, 6.35, 2.45), (.30, .12, .19), BRASS),
            [(.5, -.2, 2.1, 2.6), (1.4, 1.9, 6.9, 3.1), (-.2, 3.7, 2.0, 5.1), (2.9, 3.95, 6.9, 4.9)], [BACK, BAR, HORN, BENCH],
            [], [(3.9, 2.4, .16, (.17, .07, .07)), (4.2, 2.2, .07, (.17, .07, .07)), (5.2, 4.4, .20, (.20, .14, .08))], [(3.5, 1.3, .55), (3.0, 2.2, .35)],
            [(1.3, .4, 1.6), (1.4, 1.0, 1.5), (1.6, 1.7, 1.2), (2.2, 2.35, .6), (3.0, 2.45, .3), (1.2, 4.4, .4), (3.4, 4.4, .2), (4.6, 4.4, .1)],
            [(.72, .72, 1.15, .12, 'QUIET PLEASE', BRASS, .8)], [(4.6, .8, .95), (1.3, 1.15, .5)], 405),
        'BarTop': lambda: sk.overhead('BarTop', W, D, (1.5, 2.95, 4.15, 5.6), (.75, 1.7, 3.5), [OPEN], [(3.6, 1.3, .5), (.6, 4.2, .5), (6.4, 4.9, .4)], [(.6, .4, .5)], [], 406, shell=(.42, .45, .53)),
        'BarNavy': lambda: sk.enamel('BarNavy', NAVY, seed=411, size=1.84, px=200),
        'BarPlum': lambda: sk.enamel('BarPlum', PLUM, seed=412, size=1.84, px=200),
        'BarBrass': lambda: sk.enamel('BarBrass', (.80, .58, .30), True, seed=413, size=1.84, px=200),
        'BarWood': lambda: sk.wood('BarWood', (.42, .24, .15), seed=414),
        'BarSigns': lambda: sk.plates('BarSigns', 4, 4, signs(sk)),
    }
    for n, f in make.items():
        if not only or n in only:
            yield f()


def signs(sk):
    N, P, C, G, I = NAVY, PLUM, (.90, .87, .78), BRASS, sk.INK
    return [('LISTENING', 'WHEN THE LAMP IS LIT', N, C, G, None), ('BACK BAR', 'STAFF', P, C, G, None), ('WAY OUT', 'TO THE HUB', P, C, G, None), ('PEAR', 'SHIP MADE', C, P, G, None),
            ('PLUM', 'SHIP MADE', P, C, G, None), ('RYE', 'BROUGHT', C, I, G, None), ('MINT', 'NO SPIRIT', (.55, .70, .58), I, I, None), ('TONIGHT', '21.00 WEATHER', C, I, P, 'form'),
            ('OWED', 'BY US', C, P, I, 'form'), ('FIRE', 'PULL PIN', (.80, .33, .22), C, C, None), ('HOME', 'FAINT', N, C, G, None), ('AHEAD', 'CLEAR', N, C, G, None),
            ('LAST CUP', 'RING THE BELL', G, I, I, None), ('SALT', 'AND NUTS', C, P, G, None), ('SET 2', 'LONG WAVE', G, I, I, None), ('NO TALK', 'WHILE SHE SPEAKS', C, P, P, None)]
