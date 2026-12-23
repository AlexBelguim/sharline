"""Where things stand in the galley, in metres from its south-west corner (south is the hub). galley.py builds from these and
room_skins.py paints from them.

Its one job: soup for people who had slept a long time. It went out through the hatch in the south wall, one bowl each, slowly.
The salvagers still cook here, on one ring, from a gas bottle; it is the only warm room on this side of the ship."""
W, D, H, DADO = 7.0, 4.8, 2.75, 1.0
HATCH = (.8, 3.9, 1.06, 2.10)
HOLES = {'S': [(5.1, 6.5, 0., 2.22), HATCH], 'E': [(2.7, 3.92, 0., 2.22)]}       # the hub's door and the hatch, by x; the dining room's, by y
GONE = {'E': [(.62, 1.72, 1.006, 2.324)]}
OPEN = (4.6, 5.7, 1.0, 1.85)
RANGE = (1.62, 3.98, 3.62, 4.8)                      # x0, y0, x1, y1
OVENS = (3.68, 4.12, 4.52, 4.8)
FRIDGE = (4.92, 4.06, 6.72, 4.8)
SINK = (0., 1.25, .66, 3.55)                         # along the west wall; the two bowls at y 1.75 and 2.35
BOWLS = (1.78, 2.42)
RACK = (0., 3.72, .5, 4.72)
SERVE = (.7, 0., 4.0, .46)                           # the hatch's counter, inside
TABLE = (1.75, 2.05, 3.75, 2.85)
LAMP = (4.45, 2.42)
GAS = (3.92, 3.78)
BLOCK = {'N': [(1.55, 4.6), (4.85, 6.8)], 'W': [(1.2, 4.75)], 'S': [(.6, 4.1)]}
IN_HUB, TURN = (44.35, 18.35, .02), 0.
LEFT = True                                          # it takes the left front corner of its cell
AT = .2

ORANGE, GREEN = (.735, .335, .165), (.16, .36, .33)

SOLIDS = [('Machinery', (RANGE[0], RANGE[1], 0), (RANGE[2], RANGE[3], .93)), ('Machinery', (RANGE[0]-.05, 3.92, 1.86), (RANGE[2]+.05, D, H)),
          ('Machinery', (OVENS[0], OVENS[1], 0), (OVENS[2], OVENS[3], 2.12)), ('Machinery', (FRIDGE[0], FRIDGE[1], 0), (FRIDGE[2], FRIDGE[3], 2.18)),
          ('Machinery', (0, SINK[1], 0), (SINK[2], SINK[3], .93)), ('Machinery', (0, 1.4, 1.58), (.34, 3.4, 1.98)), ('Machinery', (0, RACK[1], 0), (RACK[2], RACK[3], 2.0)),
          ('Machinery', (SERVE[0], 0, 0), (SERVE[2], SERVE[3], 1.0)), ('Machinery', (TABLE[0], TABLE[1], 0), (TABLE[2], TABLE[3], .92)),
          ('Rib', (LAMP[0]-.09, LAMP[1]-.09, 0), (LAMP[0]+.09, LAMP[1]+.09, 1.8)), ('Machinery', (GAS[0]-.17, GAS[1]-.17, 0), (GAS[0]+.17, GAS[1]+.17, .72)),
          ('Machinery', (4.78, 2.2, 0), (5.12, 2.44, .27)), ('Machinery', (6.35, 2.02, 0), (6.85, 2.5, .52))]
HOLDS = [('cabinet', (2.05, RANGE[1], .45), 0), ('cabinet', (5.38, FRIDGE[1], 1.3), 0), ('cabinet', (6.26, FRIDGE[1], 1.3), 0), ('drawers', (SINK[2], 3.2, .5), 90),
         ('shelf_box', (RACK[2], 4.22, 1.30), 90), ('drawers', (3.3, TABLE[1], .7), 0)]
LOOSE = [(2.2, 2.4, .94), (1.5, .24, 1.02), (.3, 3.05, .95), (6.6, 2.25, .54)]
LAMPS = [((LAMP[0]-.2, LAMP[1]+.1, 1.74), 'work', 8.), ((3.4, 2.6, H-.5), 'pw_room', 9.)]


def flip(n, *b):
    return [(n-q[1], n-q[0], *q[2:]) for q in b]


def every(sk, only=()):
    N_ = [(RANGE[0], RANGE[2], 0., .93), (OVENS[0], OVENS[2], 0., 2.12), (FRIDGE[0], FRIDGE[2], 0., 2.18)]
    W_ = [(SINK[1], SINK[3], 0., .93), (1.4, 3.4, 1.58, 1.98), (RACK[1], RACK[3], 0., 2.)]
    wall = dict(accent=ORANGE, band=GREEN)
    floor = (.56, .575, .54)
    make = {
        'GalleyN': lambda: sk.liner('GalleyN', W, H, (1.45, 3.65, 4.72), (), (), N_, [(1.4, 1.2), (4.72, 1.3)], [(4.72, 2.74, 1.9, .14)], [(2.62, 1.15, 1.25), (3.2, 1.0, .7)], (), (), 201, low=.10, **wall),
        'GalleyE': lambda: sk.liner('GalleyE', D, H, (.72, 2.3, 3.08, 4.18), flip(D, *HOLES['E']), flip(D, *GONE['E']), flip(D, (2.0, 2.5, 0., .5)), [(D-3.92-.28, 1.15), (D-2.7+.28, 1.2)],
                                    [(4.5, 2.74, 1.3, .14)], (), (), (), 202, low=.05, **wall),
        'GalleyS': lambda: sk.liner('GalleyS', W, H, (.5, 1.9, 3.05, 6.25), flip(W, *HOLES['S']), (), flip(W, (SERVE[0], SERVE[2], 0., 1.)), [(W-6.5-.25, 1.15), (W-5.1+.3, 1.2)], (), [(6.1, 2.1, .5)],
                                    (), (), 203, low=.05, **wall),
        'GalleyW': lambda: sk.liner('GalleyW', D, H, (.95, 2.1, 3.6), (), (), W_, [(.6, 1.2), (2.1, 1.3)], [(1.55, 2.74, 1.1, .22), (.3, 2.74, .9, .1)], (), (), (), 204, low=.18, **wall),
        'GalleyFloor': lambda: sk.welded(
            'GalleyFloor', W, D, floor, ((1.35, 3.0, 4.72, 3.96), (.33, .35, .33), (.83, .80, .70)),
            [(5.0, -.2, 6.6, 3.4), (1.0, .5, 5.4, 2.0), (.68, 1.2, 1.7, 3.6), (1.4, 2.9, 6.6, 3.95)], [RANGE, OVENS, FRIDGE, SINK, RACK, SERVE, TABLE],
            [[(5.8, -.2), (5.6, 1.5), (4.6, 3.3), (2.4, 3.45)], [(7.2, 3.3), (5.6, 3.3), (4.4, 3.1)]],
            [(2.3, 3.72, .13, (.20, .12, .07)), (2.95, 3.6, .08, (.23, .13, .07)), (3.3, 3.25, .05, (.42, .20, .09)), (1.35, .72, .09, (.40, .24, .10))],
            [(.95, 2.0, .7), (.9, 3.6, .45), (1.1, 1.2, .5)],
            [(5.8, .5, 1.7), (5.62, 1.0, 1.75), (5.75, 1.5, 1.8), (5.35, 2.0, 2.3), (4.95, 2.75, 2.6), (4.4, 3.15, 2.9), (3.8, 3.3, 3.0), (3.0, 3.42, 1.7), (2.75, 3.5, 1.5)],
            [(5.42, .62, .85, .11, 'WET FLOOR', (.86, .80, .62), .75)], [(5.2, 1.4, .8), (2.3, .75, .6)], 205),
        'GalleyTop': lambda: sk.overhead('GalleyTop', W, D, (1.45, 2.95, 4.6, 5.7), (1.0, 1.85, 3.6), [OPEN], [(.6, 1.6, .55), (4.4, 1.5, .5), (6.2, 4.0, .4)], [(2.6, 3.55, 1.25), (2.6, .3, .5)],
                                         [], 206),
        'GalleyCream': lambda: sk.enamel('GalleyCream', (.83, .81, .74), seed=211, size=1.84, px=200),
        'GalleyOrange': lambda: sk.enamel('GalleyOrange', ORANGE, seed=212, size=1.84, px=200),
        'GalleySteel': lambda: sk.enamel('GalleySteel', (.66, .67, .65), True, seed=213, size=1.84, px=200),
        'GalleySigns': lambda: sk.plates('GalleySigns', 4, 4, signs(sk)),
    }
    for n, f in make.items():
        if not only or n in only:
            yield f()


def signs(sk):
    G, C, O, I, A = GREEN, (.90, .875, .79), (.82, .38, .18), sk.INK, (.90, .64, .24)
    return [('SOUP', 'ONE BOWL. SLOWLY', O, C, C, None), ('TABLES', 'THIS WAY', G, C, A, None), ('COLD', 'SHUT THE DOOR', (.62, .74, .76), I, I, None), ('HOT', 'ASK FIRST', A, I, I, 'hazard'),
            ('TODAY', 'DAY 1', C, I, G, 'form'), ('BARLEY', '4 KG', C, I, O, 'bars'), ('LENTILS', '4 KG', C, G, O, 'bars'), ('SALT', '1 KG', C, I, G, 'bars'),
            ('BROTH', '40 CUBES', C, O, G, 'bars'), ('KNIVES', 'COUNT THEM BACK', G, C, A, None), ('HANDS', 'THEN BOWLS', C, G, O, None), ('TEA', 'FOR LATER', G, C, A, 'bars'),
            ('1', '', C, G, G, 'big'), ('2', '', C, G, G, 'big'), ('WAY OUT', 'TO THE HUB', G, C, A, None), ('GAS', 'OURS. HANDS OFF', C, O, I, None)]
