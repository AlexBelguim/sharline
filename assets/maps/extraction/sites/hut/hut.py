"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/extraction/sites/hut/hut.py

The Forester's Hut in Landfall Valley's North Woods clearing, and the hunter's high seat at the clearing's edge
(design/maps/extraction/LAYOUT.md). Art only: the cabin stands on `hut_bldg_37`, the seat's legs and floor on
`hut_seat_*`. Measurements are metres relative to the cabin's south-west corner on the flat clearing.
"""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import site_kit as K

K.start(255970, 'HT')
from site_kit import *      # noqa: E402,F403  (after start(): the shared paints exist now)

ORIGIN = (255.0, 970.0, 1.4)
H = 4.0                                           # the cabin's collision top above the clearing
OXIDE_RED = np.array([.56, .27, .19], 'f')        # door and shutter paint: the hut's one colour


def sign_sheet():
    ink, white, red = (40, 40, 38, 255), (238, 232, 214, 255), (150, 50, 36, 255)
    board('word', 560, 300, (150, 120, 82, 255), [('FORESTER OUT ON THE', 40, ink, 34), ('NORTH TRACK', 54, ink, 88),
                                                 ('LEAVE WORD AT THE', 36, ink, 176), ('SLUICE HOUSE', 46, ink, 224)], seed=4, border=ink, grime=.35)
    board('fires', 420, 150, white, [('NO FIRES', 60, red, 12), ('IN THE WOOD', 44, red, 86)], seed=5, border=red, grime=.4)
    lettering('name', 'FORESTER', 90, white, .25, 6, tracking=10)
    weeds(83)
    return finish_signs()


BOARD, PLANK, WINDOW = board_sheet((.34, .25, .18)), plank_sheet(OXIDE_RED), window_sheet(OXIDE_RED)
DECK, TIN, FELT, STONE = board_sheet(), tin_sheet(), roof_sheet(), concrete_sheet('Stone', False)
SIGN = sign_sheet()
STAIN = stain_sheet()
JOIN = flat('Joinery red', (.27, .06, .035), .6)
OAK = flat('Tarred timber', (.07, .05, .035), .85)
SPLIT = flat('Split wood', (.50, .36, .20), .85)
BARK = flat('Bark', (.13, .09, .06), .95)
DARK = flat('Dark inside', (.012, .011, .01), .95)
fittings(STONE, JOIN, WINDOW, PLANK, DARK)


def shutters(F, c, sill, w, h, shut=False):
    """A pair of plank shutters: folded back beside the window, or closed over it."""
    if shut:
        F.box(c - w / 2 - .1, c + w / 2 + .1, sill - .08, sill, 0, .08, OAK, .01)
        leaf(F, c - w / 2, c - .01, sill, sill + h, d=.05)
        leaf(F, c + w / 2, c + .01, sill, sill + h, d=.05)
        F.box(c - .3, c + .3, sill + h * .5 - .03, sill + h * .5 + .03, .05, .075, IRON, .004)      # the bar across
    else:
        window(F, c, sill, w, h)
        leaf(F, c - w / 2 - .06, c - w - .04, sill, sill + h)
        leaf(F, c + w / 2 + .06, c + w + .04, sill, sill + h)


def hood(F, c, z, w=1.7, d=.75):
    """A felted door hood on two timber brackets."""
    F.box(c - w / 2, c + w / 2, z, z + .07, 0, d, FELT, .01, ('m', 5.))
    F.box(c - w / 2, c + w / 2, z - .06, z, 0, d - .03, OAK, .006)
    for s in (-1, 1):
        x = c + s * (w / 2 - .1)
        F.box(x - .035, x + .035, z - .6, z - .06, 0, .07, OAK, .006)
        a, b = F.at(x, z - .56, .06), F.at(x, z - .08, d - .12)
        rod(a, b, .03, OAK, 4)


def cabin():
    box((-.06, -.06, -.3), (10.06, 8.06, .35), STONE, .02, ('m', 3.))
    box((0, 0, .35), (10, 8, 3.76), BOARD, 0, ('strip', 2., .35, 3.76))
    for x, y in ((0, 0), (10, 0), (10, 8), (0, 8)):                                       # corner posts
        box((x - .1, y - .1, .35), (x + .1, y + .1, 3.76), OAK, .012)
    box((-.02, -.02, .35), (10.02, 8.02, .5), OAK, .01)                                    # the sole plate
    ring(-.3, -.3, 10.3, 8.3, 3.62, 3.78, .04, OAK, .006)                                  # fascia
    box((-.3, -.3, 3.78), (10.3, 8.3, H - .02), FELT, .012, ('m', 5.))
    F = faces(0, 0, 10, 8)
    S, N, E, W = F['S'], F['N'], F['E'], F['W']
    # the front: the door under its hood, the notice, one window open and one shuttered
    door(S, 5.)
    hood(S, 5., 2.5)
    S.box(4.35, 5.65, 2.2, 2.44, 0, .03, OAK, .006)
    S.sign('name', 5., 2.32, .16, .034)
    S.box(6.05, 7.15, 1.1, 1.75, 0, .03, OAK, .008)
    S.sign('word', 6.6, 1.425, .56, .034)
    shutters(S, 2.3, 1.05, 1.0, 1.2)
    shutters(S, 8.5, 1.05, .9, 1.2, shut=True)
    bulkhead(S.at(3.9, 2.25), S.n)
    S.box(3.3, 4.3, .38, .44, .03, .4, OAK, .015)                                            # a bench by the door
    for x in (3.35, 4.2):
        S.box(x, x + .05, 0, .4, .05, .38, IRON, .004)
    S.box(4.5, 5.5, -.1, .08, 0, .5, STONE, .015, ('m', 3.))                               # the step
    # the east wall: the wood store under a tin lean-to, and the fire notice
    for row in range(5):
        for k in range(15 - row % 2):
            y = 1.0 + .235 * k + .117 * (row % 2) + .01 * rng.random()
            rod((10.04, y, .16 + .2 * row), (10.5 - .04 * rng.random(), y, .16 + .2 * row), .1 + .012 * rng.random(), SPLIT if (k + row) % 3 else BARK, 7)
    for y in (.82, 4.52):
        box((10.02, y - .04, 0), (10.1, y + .04, 1.5), OAK, .006)
        box((10.44, y - .04, 0), (10.52, y + .04, 1.35), OAK, .006)
    box((10.0, .7, 1.36), (10.62, 4.64, 1.4), TIN, 0, ('m', 2.), rot=(0, 8, 0))
    E.sign('fires', 6.2, 1.7, .32)
    window(E, 2.6, 2.0, w=.8, h=.7, kind=3)
    # the west wall: the stove's flue, the water butt under the downpipe
    rod((0, 2.6, 2.3), (-.2, 2.6, 2.3), .07, GALV, 10)
    rod((-.2, 2.6, 2.24), (-.2, 2.6, 4.75), .07, GALV, 10)
    rod((-.2, 2.6, 4.75), (-.2, 2.6, 4.9), .12, GALV, 10, .01)
    for z in (2.9, 3.7):
        box_at((-.1, 2.6, z), (.2, .2, .03), IRON, .004)
    W.stain(7, 2.6, 2.9, .9, 1.5)
    downpipe(0., 7.3, .95, 3.7, (-1, 0, 0), GALV)
    rod((-.42, 7.3, 0), (-.42, 7.3, .92), .3, OAK, 14, .02)
    for z in (.2, .7):
        rod((-.42, 7.3, z), (-.42, 7.3, z + .04), .308, IRON, 14)
    window(W, 5.2, 1.05, w=.9, h=1.2, kind=2)
    # the back: a shuttered window and the back door
    door(N, 2.4)
    shutters(N, 6.6, 1.05, 1.0, 1.2, shut=True)
    N.stain(3, 6.6, .9, 1.6, 1.2)
    # the chopping block, the axe left in it
    rod((7.7, -2.1, 0), (7.7, -2.1, .46), .26, BARK, 10)
    rod((7.7, -2.1, .46), (7.7, -2.1, .47), .24, SPLIT, 10)
    rod((7.62, -2.1, .5), (7.2, -2.3, .95), .018, SPLIT, 6)
    box_at((7.66, -2.08, .5), (.16, .04, .1), IRON, .008, rot=(0, 40, 25))
    for k in range(6):
        a = k * 1.1
        rod((7.7 + .55 * cos(a), -2.1 + .5 * sin(a), .05), (7.7 + .8 * cos(a + .5), -2.1 + .75 * sin(a + .5), .06), .07, SPLIT, 5)
    for k, (x, y) in enumerate(((.8, -.2), (9.4, -.22), (10.6, 5.5), (-.25, 4.6), (4.6, 8.25), (8.8, 8.2))):
        weed(x, y, .4 + .1 * (k % 3), k % 2)


def high_seat():
    """The hunter's seat: four poles, a plank floor at 3.4 m, a rail, a tin roof, the ladder on the cabin's side."""
    cx, cy = 23., -3.
    legs = [(cx + dx, cy + dy) for dx, dy in ((-.9, -.9), (.9, -.9), (.9, .9), (-.9, .9))]
    for x, y in legs:
        box((x - .09, y - .09, -.3), (x + .09, y + .09, 5.0), OAK, .02)
    box((cx - 1.2, cy - 1.2, 3.4), (cx + 1.2, cy + 1.2, 3.55), DECK, .008, ('m', 2.))
    for k in range(4):
        (x0, y0), (x1, y1) = legs[k], legs[(k + 1) % 4]
        rod((x0, y0, .4), (x1, y1, 3.2), .035, OAK, 5)                                    # a brace up each side
        rod((x0, y0, 3.3), (x1, y1, 3.3), .04, OAK, 5)
        if k != 3:                                                                        # the west side is the way in
            for z in (4.0, 4.4):
                rod((x0, y0, z), (x1, y1, z), .03, OAK, 5)
    box((cx - 1.3, cy - 1.3, 5.0), (cx + 1.3, cy + 1.3, 5.04), OAK, .004)
    box((cx - 1.34, cy - 1.34, 5.04), (cx + 1.34, cy + 1.34, 5.1), TIN, 0, ('m', 2.))
    for s in (-.28, .28):
        rod((cx - 1.75, cy + s, 0), (cx - 1.0, cy + s, 3.75), .035, OAK, 5)
    for k in range(11):
        t = (k + 1) / 12
        rod((cx - 1.75 + .75 * t, cy - .28, 3.75 * t), (cx - 1.75 + .75 * t, cy + .28, 3.75 * t), .022, SPLIT, 5)
    box((cx - .3, cy + .55, 3.55), (cx + .5, cy + .85, 3.95), OAK, .01)                    # the seat board on its box
    for k, (x, y) in enumerate(((cx - 1., cy - 1.), (cx + 1.05, cy + .95))):
        weed(x, y, .5, k)


cabin()
high_seat()

finish('Hut', ORIGIN, ROOT / 'game/assets/maps/extraction/kit/hut.glb', HERE / 'hut.blend',
       flat_cards=('Plank door', 'Window', 'Dark inside'))
