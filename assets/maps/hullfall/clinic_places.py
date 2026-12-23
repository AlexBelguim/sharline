"""Where things stand in the treatment room of the waking clinic, in metres from its south-west corner (south is the hub).
clinic.py builds from these and room_skins.py paints from them, so a stain lies under what made it.

Its one job: the first bed a woken passenger sat up in. Somebody looked in their eyes, weighed them, gave them a cup of
water and the medicine from the cabinet, and sent them through to the ward. A year on, a salvager patches people up here."""
W, D, H, DADO = 6.4, 5.2, 2.75, 1.0
BED = (2.72, 2.85, 3.58, 4.98)                       # its head to the north wall
RING = (3.15, 3.62)
CABINET = (.22, 4.70, 1.52, 5.2)
TOP = (0., .75, .62, 3.85)                           # the worktop along the west wall; the sink is at y 1.35
SINK = 1.35
SEATS = (5.86, .50, 6.4, 1.92)
SCALE = (5.62, 2.02, 6.22, 2.62)
TROLLEY = (4.42, 4.34, 5.06, 4.84)
LAMP = (5.02, 2.62)
HUB_DOOR, WINDOW = (4.2, 5.6, 0., 2.22), (.95, 3.35, 1.08, 2.16)       # in the south wall, by x
WARD_DOOR = (2.92, 4.14, 0., 2.22)                                     # in the east wall, by y
TORN = (4.62, 5.62, 1.006, 2.324)                                      # panel gone, north wall, by x
OPEN = (.35, 1.75, .75, 2.05)                                          # ceiling panel gone: x0, x1, y0, y1
DROP = (3.15, 3.25, .56)                                               # the bed's lamp


IN_HUB = (72.35, 18.35, .02)                                           # its corner in the hub's own frame

LEAN = 5.                                                            # how far she lies over, cryo_block.LEAN


def in_the_hub(m):
    """What of it stops a player, holds something or gives light: drawn in the hub's pen, standing at its corner."""
    from math import cos, pi, sin
    s = m.solid
    s('Bulkhead', (-.4, -.0, 0), (0, D+.55, 4.8)), s('Bulkhead', (0, D, 0), (W, D+.27, 4.8)), s('Deck', (0, 0, H), (W, D, H+.38))
    x0, y0, x1, y1 = BED
    s('Machinery', (x0, y0, 0), (x1, y1, .80))
    for k in (-1, 1):                                                  # the ring: two sides, its top, its feet
        a, b = sorted((RING[0]+k*.66, RING[0]+k*.92))
        s('Machinery', (a, RING[1]-.17, 0), (b, RING[1]+.17, 1.62)), s('Machinery', (a-.02, RING[1]-.24, 0), (b+.02, RING[1]+.24, .36))
    s('Machinery', (RING[0]-.66, RING[1]-.17, 1.62), (RING[0]+.66, RING[1]+.17, 1.93))
    x0, y0, x1, y1 = CABINET
    s('Machinery', (x0, y0, 0), (x1, y1, 2.16)), s('Machinery', (0, TOP[1], 0), (TOP[2], TOP[3], .93)), s('Machinery', (0, 2.05, 1.5), (.34, 3.85, 2.2))
    s('Machinery', (TROLLEY[0], TROLLEY[1], 0), (TROLLEY[2], TROLLEY[3], .86)), s('Machinery', (5.84, SEATS[1], 0), (W, 1.45, .50)), s('Machinery', (6.22, SEATS[1], .5), (W, 1.45, .88))
    s('Machinery', (3.80, 2.54, 0), (4.16, 2.90, .55)), s('Rib', (LAMP[0]-.09, LAMP[1]-.09, 0), (LAMP[0]+.09, LAMP[1]+.09, 1.8)), s('Machinery', (5.30, 2.94, 0), (5.66, 3.18, .27)), s('Machinery', (.36, 4.02, 0), (.92, 4.54, .5))
    c = 62*pi/180                                                      # the ceiling panel that hangs by one edge
    m.solid_in('Rib', (0, -1.24, -.03), (1.34, 0, .02), (OPEN[0]+.02, OPEN[3]-.02, H-.01), (1, 0, 0), (0, cos(c), sin(c)))
    m.holds('cabinet', (.87, CABINET[1], 1.45)), m.holds('drawers', (.55, CABINET[1], .52)), m.holds('drawers', (TOP[2], 3.0, .5), 90), m.holds('cabinet', (.34, 3.52, 1.85), 90)
    m.loose((4.70, 4.62, .87)), m.loose((.30, 2.55, .95)), m.loose((5.55, 1.05, .02)), m.loose((3.1, 3.1, .82))
    m.light((LAMP[0]-.10, LAMP[1]+.18, 1.74), 'work', 8.), m.light((DROP[0], DROP[1], H-.55), 'pw_room', 9.)


def flip(n, *boxes):
    return [(n-b, n-a, c, d) for a, b, c, d in boxes]


def every(sk, only=()):
    N_ = [(CABINET[0], CABINET[2], 0., 2.12), (2.32, 3.98, .95, 1.62), (2.72, 3.58, 0., .9)]
    W_ = [(TOP[1], TOP[3], 0., .93), (2.05, 3.85, 1.50, 2.2), (1.0, 1.7, 1.25, 1.85)]
    make = {
        'ClinicN': lambda: sk.liner('ClinicN', W, H, (1.62, 2.24, 4.06, 4.62, 5.62), (), [TORN], N_, [(1.66, 1.2), (4.2, 1.25)], [(4.35, 2.74, 1.5, .16)],
                                    (), [(5.72, 1.72, .56, .13, 'BAD', sk.CORAL, .85), (5.72, 1.52, .56, .13, 'LINE', sk.CORAL, .85)], (), 101, low=.12),
        'ClinicE': lambda: sk.liner('ClinicE', D, H, (.92, 2.42, 3.4, 4.3), flip(D, WARD_DOOR), (), [*flip(D, (SEATS[1], SEATS[3], 0., .84)), *flip(D, (2.1, 2.54, .9, 2.1))],
                                    [(D-WARD_DOOR[0]+.28, 1.12), (D-WARD_DOOR[1]-.25, 1.2)], [(4.95, 2.74, 1.1, .1)], (), (), [(2.55, 5.05)], 102, low=.05),
        'ClinicS': lambda: sk.liner('ClinicS', W, H, (.62, 2.38, 3.0, 5.52), flip(W, HUB_DOOR, WINDOW), (), flip(W, (1.2, 3.1, .22, .8)), [(W-HUB_DOOR[0]+.3, 1.15), (W-HUB_DOOR[1]-.3, 1.2)],
                                    (), [(2.62, 2.2, .8)], (), (), 103, low=.05),
        'ClinicW': lambda: sk.liner('ClinicW', D, H, (.7, 2.0, 3.9), (), (), W_, [(.62, 1.3), (2.0, 1.2), (4.05, 1.1)], [(1.22, 2.74, 2.3, .34), (.25, 2.74, 1.3, .12)],
                                    (), (), [(4.0, 4.65)], 104, low=.19),
        'ClinicFloor': lambda: sk.welded(
            'ClinicFloor', W, D, (.60, .665, .655), ((1.95, 2.22, 4.36, 5.6), (.155, .36, .375), (.86, .845, .78)),
            [(4.3, -.2, 5.5, 2.7), (.62, 1.0, 4.9, 2.15), (4.4, 2.1, 6.6, 4.0)], [BED, CABINET, TOP, SEATS, TROLLEY],
            [[(5.0, -.2), (4.9, 1.7), (4.2, 2.35), (4.05, 3.4), (4.6, 4.5)], [(6.6, 3.5), (5.2, 3.35), (4.1, 2.6), (3.2, 2.35)]],
            [(3.86, 3.0, .055, (.36, .16, .09)), (3.98, 3.35, .03, (.36, .16, .09)), (2.2, 4.3, .06, (.42, .33, .12))],
            [(1.05, 1.4, .95), (.75, 2.7, .5)],
            [(5.0, .5, 1.7), (4.86, .95, 1.62), (5.02, 1.42, 1.75), (4.6, 1.75, 2.5), (4.2, 1.82, 2.9), (3.95, 2.25, 2.0), (3.92, 2.75, 1.6), (4.1, 3.0, 1.45)],
            [(5.62, 2.70, .62, .10, 'BARE FEET', (.86, .845, .78), .9)], [(2.2, .5, .95), (2.9, .75, .6), (1.0, 1.35, .7), (5.05, 4.75, .45)], 105),
        'ClinicTop': lambda: sk.overhead('ClinicTop', W, D, (1.75, 3.15, 4.55, 5.6), (.75, 2.05, 3.5), [OPEN], [(2.25, 1.0, .62), (1.05, 2.5, .7), (4.4, 4.9, .4)],
                                         [(3.9, .25, .8)], [(DROP[0], DROP[1], .62)], 106),
        'ClinicCream': lambda: sk.enamel('ClinicCream', (.83, .82, .765), seed=111, size=1.84, px=200),
        'ClinicTeal': lambda: sk.enamel('ClinicTeal', (.13, .375, .385), seed=112, size=1.84, px=200),
        'ClinicSteel': lambda: sk.enamel('ClinicSteel', (.66, .69, .69), True, seed=113, size=1.84, px=200),
        'ClinicSigns': lambda: sk.plates('ClinicSigns', 4, 4, signs(sk)),
    }
    for n, f in make.items():
        if not only or n in only:
            yield f()


def signs(sk):
    T, C, R, I = (.10, .30, .32), (.90, .885, .82), (.84, .33, .24), sk.INK
    A = (.90, .62, .22)
    return [('WARD', 'BEDS 2 TO 9', T, C, A, None), ('1', '', T, C, C, 'big'), ('SIT FIRST', 'THEN STAND', C, T, R, None), ('HANDS', 'WASH TWICE', C, T, T, None),
            ('OXYGEN', '4 BAR', (.93, .94, .92), I, I, None), ('AIR', '4 BAR', I, C, C, None), ('DRAIN', 'NOT FOR DRINKING', A, I, I, None), ('SHARPS', 'DO NOT REACH IN', A, I, I, 'hazard'),
            ('MEDICINES', 'TWO NAMES TO OPEN', R, C, C, None), ('WOKEN TODAY', 'BLOCK C', C, I, T, 'form'), ('DRESSINGS', 'STERILE', C, T, T, 'bars'), ('SALTS', 'ONE IN A CUP', C, I, R, 'bars'),
            ('WAY OUT', 'TO THE HUB', T, C, A, None), ('DRINK SLOWLY', 'ONE CUP AN HOUR', C, T, R, None), ('EYE DROPS', '12 PIECES', C, I, T, 'bars'), ('BED CHECK', 'EVERY DAWN', C, I, T, 'form')]


if __name__ == '__main__':
    import sys
    from pathlib import Path
    import numpy as np
    from PIL import Image
    import room_skins as sk
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for s in every(sk, sys.argv[2:]):
        for part in ('albedo', 'relief', 'surface'):
            if isinstance(s[part], np.ndarray):
                Image.fromarray((np.clip(s[part][::-1], 0, 1)*255).astype('u1')).save(out/f"{s['name']}_{part}.png")
        print(s['name'], s['albedo'].shape)
