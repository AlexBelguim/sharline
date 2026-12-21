"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/extraction/sites/chapel/chapel.py

The roadside chapel at the farm-lane junction on Landfall Valley's Old Road (design/maps/extraction/LAYOUT.md,
"Chapel"). Art only: it fills the 6 x 6 x 5 m block the map already collides with there (`field_bldg_105`, with
`chapel` inside it) and its ridge is `chapel_roof`'s. Measurements are metres relative to the block's south-west
corner; the ground falls about 0.2 m across it, so everything is carried below zero.
"""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import site_kit as K

K.start(276522, 'CH')
from site_kit import *      # noqa: E402,F403  (after start(): the shared paints exist now)

ORIGIN = (276.0, 522.0, 1.0)
H = 5.0                                           # the block's collision top; the ridge stands 0.6 above it
BLUE = np.array([.36, .45, .55], 'f')             # door and window paint: the chapel's one colour


def sign_sheet():
    ink, white, stone = (40, 40, 38, 255), (238, 232, 214, 255), (176, 166, 146, 255)
    board('tablet', 700, 170, stone, [('FOR ALL WHO TRAVEL', 46, (70, 66, 60, 255), 22), ('THE OLD ROAD', 52, (70, 66, 60, 255), 90)],
          seed=4, grime=.45)
    board('meeting', 360, 300, white, [('VALLEY MEETING', 36, ink, 30), ('HERE AT SIX', 44, ink, 92), ('ABOUT THE ROAD', 34, ink, 176),
                                       ('ALL WELCOME', 28, ink, 236)], seed=5, grime=.3)
    weeds(85)
    return finish_signs()


RENDER, STONE, LEAD = wall_sheet(), concrete_sheet('Stone', False), roof_sheet()
PLANK, WINDOW = plank_sheet(BLUE), window_sheet(BLUE)
SIGN = sign_sheet()
STAIN = stain_sheet()
JOIN = flat('Joinery blue', (.10, .16, .26), .6)
OAK = flat('Old oak', (.115, .085, .06), .85)
WAX = flat('Candle wax', (.80, .76, .62), .5)
DARK = flat('Dark inside', (.012, .011, .01), .95)
fittings(STONE, JOIN, WINDOW, PLANK, DARK)


def lancet(F, c, sill=1.5, w=.6, h=2.0, kind=0):
    """A tall narrow light in a stone surround with a pointed head."""
    window(F, c, sill, w, h, kind)
    for s in (-1, 1):
        F.box(c + s * (w / 2 + .02), c + s * (w / 2 + .16), sill, sill + h, 0, .035, STONE, .01, ('m', 3.))
    p = F.at(c, sill + h + .34, .018)
    size = (.5, .036, .5) if F.ax == 0 else (.036, .5, .5)
    box_at(p, size, STONE, .01, ('m', 3.), rot=F.turn(45))


def chapel():
    box((-.08, -.08, -.5), (6.08, 6.08, .6), STONE, .025, ('m', 3.))
    box((0, 0, .6), (6, 6, 4.72), RENDER, 0, ('strip', 4., .6, 4.72))
    ring(-.1, -.1, 6.1, 6.1, 4.72, H, .45, STONE, .02)                                     # the cornice
    box((.3, .3, 4.8), (5.7, 5.7, H - .03), LEAD, 0, ('m', 5.))
    box_at((3., 3., H), (.85, 5.6, .85), LEAD, .012, ('m', 5.), rot=(0, 45, 0))            # the ridge
    for x, y in ((0, 0), (6, 0), (6, 6), (0, 6)):                                          # corner pilasters
        sx, sy = (1 if x == 0 else -1), (1 if y == 0 else -1)
        box((min(x - sx * .035, x + sx * .4), min(y - sy * .035, y + sy * .4), .6),
            (max(x - sx * .035, x + sx * .4), max(y - sy * .035, y + sy * .4), 4.72), STONE, .012, ('m', 3.))
    F = faces(0, 0, 6, 6)
    S, N, E, W = F['S'], F['N'], F['E'], F['W']
    # the front, on the road: the doors, the tablet, the round light, the bell
    w, h = 1.4, 2.3
    frame(S, 3., w, h, STONE, .16, .08)
    leaf(S, 3. - w / 2, 3. - .01, .03, h)
    leaf(S, 3. + w / 2, 3. + .01, .03, h)
    S.box(2.9, 3.1, 1.05, 1.2, .035, .075, IRON, .008)
    S.box(2.1, 3.9, -.5, .1, 0, .7, STONE, .02, ('m', 3.))                                 # two steps
    S.box(1.9, 4.1, -.5, -.02, .7, 1.1, STONE, .02, ('m', 3.))
    S.box(2.2, 3.8, 2.88, 3.24, 0, .03, STONE, .008, ('m', 3.))
    S.sign('tablet', 3., 3.06, .3, .034)
    rod(S.at(3., 3.95, 0), S.at(3., 3.95, .05), .5, STONE, 20, .01)
    rod(S.at(3., 3.95, .05), S.at(3., 3.95, .056), .38, LENS, 20)
    for a in (0, 90):
        size = (.76, .02, .035) if a == 0 else (.035, .02, .76)
        box_at(S.at(3., 3.95, .066), size, JOIN, .003)
    for x in (2.48, 3.52):                                                                  # the bell-cote on the front parapet
        box((x - .12, 0, H), (x + .12, .36, H + .8), STONE, .015, ('m', 3.))
    box((2.26, -.05, H + .8), (3.74, .41, H + .94), STONE, .015, ('m', 3.))
    box_at((3., .18, H + .94), (.62, .4, .62), STONE, .012, ('m', 3.), rot=(0, 45, 0))
    rod((2.6, .18, H + .7), (3.4, .18, H + .7), .025, IRON, 6)
    rod((3., .18, H + .42), (3., .18, H + .68), .17, BRASS, 12, .03)
    rod((3., .18, H + .3), (3., .18, H + .44), .21, BRASS, 12, .02)
    S.box(.95, 1.75, 1.2, 1.9, 0, .03, OAK, .008)
    S.sign('meeting', 1.35, 1.55, .6, .034)
    for k, (x, hh) in enumerate(((3.55, .1), (3.66, .05), (3.74, .13), (3.62, .03), (2.3, .07))):      # candles burnt down on the step
        y = -.25 - .09 * (k % 3)
        rod((x, y, .1), (x, y, .1 + hh), .018, WAX, 6)
        rod((x, y, .1), (x, y, .106), .045, WAX, 8)
    # the sides: two lancets each, the downpipes, a bench on the sunny side
    for y in (1.8, 4.2):
        lancet(W, y, kind=0 if y < 3 else 2)
        lancet(E, y, kind=2 if y < 3 else 0)
    downpipe(0., 5.7, -.4, 4.7, (-1, 0, 0))
    downpipe(6., 5.7, -.4, 4.7, (1, 0, 0))
    W.box(2.1, 3.9, .4, .46, .03, .42, OAK, .015)
    for y in (2.2, 3.75):
        W.box(y, y + .06, -.4, .4, .06, .38, IRON, .004)
    # the back: blind, but for one small light under the cornice
    window(N, 3., 3.0, w=.7, h=.9, kind=3)
    N.stain(3, 3., .9, 2.4, 1.4)
    for F_, c in ((S, .7), (S, 5.4), (E, 3.), (W, .8), (N, 1.2), (N, 4.9)):
        F_.stain(4 + int(c * 3) % 2, c, 4.1, .3, 1.1)
    for k, (x, y) in enumerate(((.6, -.25), (5.5, -.25), (6.25, 3.), (5., 6.25), (1.5, 6.25), (-.25, 5.), (-.25, .9))):
        weed(x, y, .45 + .1 * (k % 3), k % 2)


chapel()

finish('Chapel', ORIGIN, ROOT / 'game/assets/maps/extraction/kit/chapel.glb', HERE / 'chapel.blend',
       flat_cards=('Plank door', 'Window', 'Dark inside'))
