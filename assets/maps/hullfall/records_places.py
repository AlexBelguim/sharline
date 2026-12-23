"""Where things stand in the keepsake room, in metres from its south-west corner (south is the hub). records.py builds from these and
room_skins.py paints from them.

Its one job: one small box each. What a passenger could not bear to pack went into the wall under their number, to be handed back on
the first day. Nobody came. The salvagers have forced a third of them, then stopped, and put one row back."""
W, D, H, DADO = 6.6, 4.8, 2.75, 1.0
WINDOW = (2.7, 5.7, .98, 2.12)
HOLES = {'S': [(.6, 2.0, 0., 2.22), WINDOW], 'W': [(2.9, 4.12, 0., 2.22)]}       # the hub's door and window, by x; the long store's, by y
GONE = {'W': [(.72, 1.72, 1.006, 2.324)]}
OPEN = (1.0, 2.1, .8, 1.65)
WALL_N = (.62, 4.38, 6.14, 4.8)                      # boxes: x0, y0, x1, y1
WALL_E = (6.18, .75, 6.6, 4.34)
BOX = (.306, .222)                                   # one box's front
Z0, ROWS = .16, 10
DESK = (2.55, 1.75, 4.35, 2.6)
TROLLEY = (4.85, .5, 5.75, 1.0)
LADDER = 4.75                                        # where it stands along the north wall
LAMP = (1.42, 2.45)
BLOCK = {'N': [(.5, 6.3)], 'E': [(.6, 4.8)], 'S': [(4.5, 5.9)]}
AT = 13.5-W
IN_HUB, TURN = (86.15+AT, 18.35, .02), 0.
LEFT = False

PLUM, BRASS, BONE = (.33, .16, .25), (.80, .57, .28), (.79, .75, .65)

SOLIDS = [('Machinery', (WALL_N[0], WALL_N[1], 0), (WALL_N[2], D, 2.55)), ('Machinery', (WALL_E[0], WALL_E[1], 0), (W, D, 2.55)), ('Machinery', (DESK[0], DESK[1], 0), (DESK[2], DESK[3], .80)),
          ('Machinery', (TROLLEY[0], TROLLEY[1], 0), (TROLLEY[2], TROLLEY[3], .92)), ('Rib', (LADDER-.25, 3.72, 0), (LADDER+.25, 4.38, 2.3)),
          ('Rib', (LAMP[0]-.09, LAMP[1]-.09, 0), (LAMP[0]+.09, LAMP[1]+.09, 1.8)), ('Machinery', (.8, 1.95, 0), (1.16, 2.22, .27)), ('Machinery', (.03, 4.25, 0), (.5, 4.74, .55))]
HOLDS = [('drawers', (1.6, WALL_N[1], 1.2), 0), ('drawers', (3.6, WALL_N[1], 1.0), 0), ('drawers', (WALL_E[0], 2.6, 1.2), -90), ('drawers', (3.95, DESK[3], .5), 180)]
LOOSE = [(3.1, 2.1, .82), (5.3, .75, .94), (2.3, 3.6, .02), (5.4, 3.3, .02)]
LAMPS = [((LAMP[0]+.12, LAMP[1]+.12, 1.74), 'work', 8.), ((3.3, 2.6, H-.4), 'pw_room', 9.)]


def flip(n, *b):
    return [(n-q[1], n-q[0], *q[2:]) for q in b]


def every(sk, only=()):
    N_ = [(WALL_N[0], W, 0., 2.55)]
    wall = dict(accent=PLUM, band=BRASS)
    make = {
        'KeepN': lambda: sk.liner('KeepN', W, H, (.5, 3.4), (), (), N_, [], [(2.4, 2.74, 1.6, .14)], (), (), (), 501, low=.05, **wall),
        'KeepE': lambda: sk.liner('KeepE', D, H, (2.4, 4.15), (), (), flip(D, (WALL_E[1], D, 0., 2.55)), [(4.4, 1.2)], (), (), (), (), 502, low=.04, **wall),
        'KeepS': lambda: sk.liner('KeepS', W, H, (.72, 2.35, 4.2, 6.2), flip(W, *HOLES['S']), (), flip(W, (4.8, 5.8, 0., .95)), [(W-.4, 1.2), (W-2.3, 1.15)], (), [(3.4, 2.2, .45)], (), (), 503, low=.05, **wall),
        'KeepW': lambda: sk.liner('KeepW', D, H, (.55, 1.9, 2.65, 4.35), HOLES['W'], GONE['W'], (), [(2.35, 1.2), (4.45, 1.15)], [(2.2, 2.74, 1.2, .16)],
                                  (), [(2.0, 1.62, .55, .12, 'PUT', sk.CORAL, .8), (2.0, 1.44, .55, .12, 'BACK', sk.CORAL, .8)], (), 504, low=.12, **wall),
        'KeepFloor': lambda: sk.welded(
            'KeepFloor', W, D, (.55, .53, .55), ((1.95, 1.2, 5.0, 3.2), (.26, .125, .195), BRASS),
            [(.5, -.2, 2.1, 2.2), (.9, 3.1, 5.8, 4.1), (-.2, 2.9, 1.6, 4.1), (5.0, 1.4, 6.0, 4.0)], [WALL_N, WALL_E, DESK, TROLLEY],
            [], [], [(1.5, 1.2, .7), (.8, 1.8, .4)],
            [(1.3, .4, 1.6), (1.4, 1.0, 1.4), (1.5, 1.6, .8), (1.3, 3.5, .5), (2.1, 3.7, 1.5), (3.0, 3.8, 1.6), (3.9, 3.7, 1.5), (4.7, 3.5, 1.1), (5.4, 2.9, -1.4)],
            [(.72, .72, 1.15, .12, 'ONE AT A TIME', BRASS, .8)], [(4.2, .8, .95), (1.3, 1.15, .5)], 505),
        'KeepTop': lambda: sk.overhead('KeepTop', W, D, (1.0, 2.1, 3.6, 5.1), (.8, 1.65, 3.2), [OPEN], [(1.5, 1.7, .55), (5.6, 1.0, .4)], [(5.9, .4, .5)], [], 506),
        'KeepBone': lambda: sk.enamel('KeepBone', BONE, seed=511, size=1.84, px=200),
        'KeepPlum': lambda: sk.enamel('KeepPlum', PLUM, seed=512, size=1.84, px=200),
        'KeepBrass': lambda: sk.enamel('KeepBrass', (.78, .57, .31), True, seed=513, size=1.84, px=200),
        'KeepWood': lambda: sk.wood('KeepWood', (.50, .31, .19), seed=514),
        'KeepSigns': lambda: sk.plates('KeepSigns', 6, 4, signs(sk)),
    }
    for n, f in make.items():
        if not only or n in only:
            yield f()


NUMBERS = ('0118', '0412', '0733', '1096', '1204', '1377', '1580', '1911', '2046', '2230', '2675', '2981')


def signs(sk):
    P, C, G, R, I = PLUM, (.90, .87, .78), BRASS, (.80, .33, .22), sk.INK
    return [*[(n, 'KEPT', G if i % 4 == 0 else C, I, P, None) for i, n in enumerate(NUMBERS)],
            ('KEPT FOR YOU', 'ONE SMALL BOX EACH', P, C, G, None), ('LONG STORE', 'STAFF', P, C, G, None), ('WAY OUT', 'TO THE HUB', P, C, G, None), ('FIRE', 'PULL PIN', R, C, C, None),
            ('FOR MIRA', 'WHEN YOU WAKE', C, P, R, None), ('LIST', 'SIGN HERE', C, I, P, 'form'), ('0001-0540', 'THIS WALL', G, I, I, 'big'), ('RETURNS', 'DAY ONE', P, C, G, None),
            ('PHOTO', 'US', (.55, .47, .36), C, C, None), ('NOT OURS', 'LEAVE IT', C, R, R, None), ('ASK', 'FIRST', C, I, P, None), ('MAIL', 'NOT SENT', C, P, I, 'form')]
