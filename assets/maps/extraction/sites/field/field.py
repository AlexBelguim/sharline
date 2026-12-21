"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/extraction/sites/field/field.py

Landfall Valley's field structures (layout_build.json `field_structures`): the south hide, the pump shed by the
weir, the machine shed in the east field, the pumping station beside the substation, the sheepfold and the hay barn
south of the farm. Art only: each stands on the collision build_map_data.py already emits for it. They are far
apart, so the scene's origin is the map's and each is built at its own corner (design frame, metres).
"""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import site_kit as K

K.start(268228, 'FD')
from site_kit import *      # noqa: E402,F403  (after start(): the shared paints exist now)

ORIGIN = (0.0, 0.0, 0.0)
GREY_BLUE = np.array([.42, .50, .56], 'f')        # door and frame paint on the valley's utility buildings


def sign_sheet():
    ink, white, navy = (40, 40, 38, 255), (238, 232, 214, 255), (52, 70, 86, 255)
    board('shed', 440, 110, white, [('PUMP SHED', 62, navy, 18)], seed=3, border=navy, grime=.4)
    board('station', 640, 110, white, [('PUMPING STATION', 62, navy, 18)], seed=4, border=navy, grime=.4)
    board('drain', 420, 210, white, [('LAND DRAIN', 44, navy, 22), ('PUMP TO THE DIKE', 30, navy, 86), ('OFF BY ORDER', 40, (176, 54, 38, 255), 138)],
          seed=5, border=navy, grime=.35)
    weeds(89)
    return finish_signs()


BRICK, RENDER, SHEET, TIN = brick_sheet(), wall_sheet(), sheet_cladding(), tin_sheet()
TAR, DECK, FELT = board_sheet((.34, .25, .18)), board_sheet(), roof_sheet()
STONE, PLANK, WINDOW = concrete_sheet('Stone', False), plank_sheet(GREY_BLUE), window_sheet(GREY_BLUE)
SIGN = sign_sheet()
STAIN = stain_sheet()
JOIN = flat('Joinery grey-blue', (.14, .20, .26), .6)
OAK = flat('Tarred timber', (.07, .05, .035), .85)
DARK = flat('Dark inside', (.012, .011, .01), .95)
fittings(STONE, JOIN, WINDOW, PLANK, DARK)


def at(x, y, z, build, *args):
    """Build something in its own metres, then carry it to its corner of the map."""
    before = set(K.scene.objects)
    build(*args)
    for o in set(K.scene.objects) - before:
        o.location += Vector((x, y, z))


def shell(lx, ly, h, wall, uv, roof=None):
    """A closed utility building: stone footing, walls, a coping round a flat roof under the collision top."""
    box((-.05, -.05, -.6), (lx + .05, ly + .05, .5), STONE, .02, ('m', 3.))
    box((0, 0, .5), (lx, ly, h - .24), wall, 0, uv)
    ring(-.07, -.07, lx + .07, ly + .07, h - .24, h, .4, STONE, .015)
    box((.3, .3, h - .3), (lx - .3, ly - .3, h - .03), roof or FELT, 0, ('m', 5.) if roof is None else ('m', 2.))
    return faces(0, 0, lx, ly)


def riser(F, c, r=.12):
    """A pipe out of the wall and down into the ground, with its valve and what leaked."""
    rod(F.at(c, 1.0, 0), F.at(c, 1.0, .5), r, GALV, 10)
    rod(F.at(c, 1.06, .5), F.at(c, -.5, .5), r, GALV, 10)
    for z in (.95, .2):
        rod(F.at(c, z, .5 - r - .02) if z < .5 else F.at(c, 1.0, .1), F.at(c, z, .5 + r + .02) if z < .5 else F.at(c, 1.0, .16), r + .05, IRON, 10)
    rod(F.at(c, .55, .5), F.at(c, .55, .5 + r + .2), .02, IRON, 6)
    p, n = F.at(c, .55, .5 + r + .2), F.n
    a = n.cross(Vector((0, 0, 1)))
    for k in range(10):
        t0, t1 = tau * k / 10, tau * (k + 1) / 10
        rod(p + (a * cos(t0) + Vector((0, 0, sin(t0)))) * .16, p + (a * cos(t1) + Vector((0, 0, sin(t1)))) * .16, .014, SRED, 5)
    F.stain(4, c, .5, .4, 1.0)


def pump_shed():
    F = shell(8, 6, 5.0, BRICK, ('strip', 4., .5, 6.72))
    S, N, E, W = F['S'], F['N'], F['E'], F['W']
    door(S, 2.4, 1.1)
    S.sign('shed', 2.4, 2.72, .2)
    S.sign('drain', 4.2, 1.6, .42)
    lamp(S, 3.6, 2.7, .5)
    for x in (5.6, 6.8):
        slit(S, x, 3.3, .9)
    window(W, 3., 1.5, w=.9, h=.9, kind=3)
    riser(E, 2.)
    riser(E, 4.)
    for x in (2., 6.):
        tie(N, x, 3.6)
    downpipe(0., 5.4, -.4, 4.7, (-1, 0, 0))
    downpipe(8., .6, -.4, 4.7, (1, 0, 0))
    for k, (x, y) in enumerate(((.8, -.2), (7.2, -.22), (8.2, 3.), (3.5, 6.2), (-.2, 1.2))):
        weed(x, y, .42 + .1 * (k % 3), k % 2)


def pump_station():
    F = shell(10, 8, 5.0, RENDER, ('strip', 4., .5, 4.76))
    S, N, E, W = F['S'], F['N'], F['E'], F['W']
    frame(S, 3., 1.8, 2.2)
    leaf(S, 2.1, 2.99, .03, 2.2)
    leaf(S, 3.9, 3.01, .03, 2.2)
    S.box(2.9, 3.1, 1.0, 1.14, .035, .075, IRON, .008)
    S.sign('station', 3., 2.9, .2)
    lamp(S, 4.5, 2.8, .6)
    S.box(5.9, 6.5, 1.1, 1.9, 0, .22, GALV, .015)                                          # the starter cabinet
    conduit([S.at(6.2, 1.9, .05), S.at(6.2, 3.4, .05), S.at(8.4, 3.4, .05)])
    for x in (7.2, 8.2, 9.2):
        slit(S, x, 3.6, .9)
    riser(E, 2.5, .18)
    riser(E, 5.5, .18)
    window(W, 4., 1.6, w=1.2, h=.9, kind=0)
    window(N, 5., 1.6, w=1.2, h=.9, kind=3)
    for x in (2., 8.):
        slit(N, x, 3.6, .9)
    downpipe(0., 7.4, -.4, 4.7, (-1, 0, 0))
    downpipe(10., 7.4, -.4, 4.7, (1, 0, 0))
    for k, (x, y) in enumerate(((1., -.2), (9.3, -.22), (10.2, 4.), (6.5, 8.2), (-.2, 2.2))):
        weed(x, y, .42 + .1 * (k % 3), k % 2)


def machine_shed():
    lx, ly, h = 16, 10, 5.0
    box((-.05, -.05, -.7), (lx + .05, ly + .05, .4), STONE, .02, ('m', 3.))
    box((0, 0, .4), (lx, ly, h - .16), SHEET, 0, ('strip', 2., .4, h - .16))
    ring(-.06, -.06, lx + .06, ly + .06, h - .16, h, .3, GALV, .01)
    box((.3, .3, h - .2), (lx - .3, ly - .3, h - .03), TIN, 0, ('m', 2.))
    F = faces(0, 0, lx, ly)
    S, N, E, W = F['S'], F['N'], F['E'], F['W']
    # one wide door on a top rail, left a hand's width open; a wicket beside it
    c, w, dh = 5.5, 5., 3.8
    S.card(c, dh / 2, w, dh, DARK, off=.008)
    c2 = c - .3
    S.box(c2 - w / 2 - .05, c2 + w / 2 + .05, .06, dh + .02, .07, .12, TIN, 0, ('strip', 2., 0., dh))
    for a, b in ((c2 - w / 2 - .05, c2 - w / 2 + .02), (c2 + w / 2 - .02, c2 + w / 2 + .05), (c2 - .04, c2 + .04)):
        S.box(a, b, .06, dh + .02, .12, .15, IRON, .004)
    for z in (.06, dh * .5, dh - .05):
        S.box(c2 - w / 2, c2 + w / 2, z, z + .07, .12, .15, IRON, .004)
    S.box(c - w * 1.5 - .4, c + w / 2 + .4, dh + .12, dh + .2, .05, .16, IRON, .006)
    for k in np.arange(c - w * 1.5, c + w / 2 + .1, 1.25):
        S.box(k - .04, k + .04, dh + .2, dh + .34, 0, .12, GALV, .004)
    door(S, 12.5)
    window(S, 14.6, 1.3, w=.9, h=1.0, kind=1)
    lamp(S, 9.4, 4.2, .8)
    for y in (2.5, 7.5):
        window(E, y, 2.6, w=1.4, h=.9, kind=3 if y < 5 else 0)
        window(W, y, 2.6, w=1.4, h=.9, kind=0)
    for x in (.6, 15.4):
        downpipe(x, 10., -.6, h - .3, (0, 1, 0), GALV)
    for k, (x, y) in enumerate(((1.2, -.2), (10.3, -.22), (15.5, -.2), (16.2, 5.), (8., 10.2), (-.2, 6.6))):
        weed(x, y, .42 + .1 * (k % 3), k % 2)


def hide():
    """The south hide: a boarded tower, 3 m square and 5 m to its lid, with a watching slit on three sides."""
    box((0, 0, -.5), (3, 3, 4.86), TAR, 0, ('strip', 2., 0., 4.86))
    for x, y in ((0, 0), (3, 0), (3, 3), (0, 3)):
        box((x - .09, y - .09, -.5), (x + .09, y + .09, 4.86), OAK, .012)
    for z in (1.3, 2.9):
        ring(-.03, -.03, 3.03, 3.03, z, z + .12, .05, OAK, .006)
    box((-.2, -.2, 4.86), (3.2, 3.2, 4.98), TIN, 0, ('m', 2.))
    F = faces(0, 0, 3, 3)
    for side in 'NEW':
        f = F[side]
        f.card(1.5, 3.95, 1.9, .32, DARK, off=.006)
        f.box(.45, 2.55, 3.7, 3.78, 0, .08, OAK, .008)
        f.box(.45, 2.55, 4.12, 4.18, 0, .04, OAK, .006)
    S = F['S']
    leaf(S, 1.1, 1.9, 3.02, 4.3, d=.04)                                                    # the hatch, and the ladder up to it
    for x in (1.2, 1.8):
        rod(S.at(x, -.3, .55), S.at(x, 3.0, .08), .03, OAK, 5)
    for k in range(10):
        t = (k + .7) / 10.4
        rod(S.at(1.2, -.3 + 3.3 * t, .55 - .47 * t), S.at(1.8, -.3 + 3.3 * t, .55 - .47 * t), .02, OAK, 5)
    for k, (x, y) in enumerate(((.5, -.2), (3.2, 1.4), (1.8, 3.2))):
        weed(x, y, .5, k % 2)


def canopy(lx, ly, drop, steel):
    """A roof on four corner posts (0.35 m square, 0.3 m in from the corners): z = 0 is 3.5 m under the roof's top."""
    post = OXIDE if steel else OAK
    for x, y in ((.3, .3), (lx - .3, .3), (lx - .3, ly - .3), (.3, ly - .3)):
        box((x - .175, y - .175, -drop), (x + .175, y + .175, 3.15), post, .02)
        if steel:
            box((x - .3, y - .3, -drop), (x + .3, y + .3, -drop + .5 if drop > .5 else .12), STONE, .03, ('m', 3.))
        sx, sy = (1 if x < lx / 2 else -1), (1 if y < ly / 2 else -1)
        rod((x + sx * .1, y, 2.2), (x + sx * 1.1, y, 3.15), .05, post, 5)                    # knee braces under the plate
        rod((x, y + sy * .1, 2.2), (x, y + sy * 1.1, 3.15), .05, post, 5)
    ring(0, 0, lx, ly, 3.15, 3.4, .16, post, .01)
    for x in np.arange(2., lx - 1., 2.):
        box((x - .05, .16, 3.15), (x + .05, ly - .16, 3.36), post, .006)
    box((-.05, -.05, 3.38), (lx + .05, ly + .05, 3.5), TIN, 0, ('m', 2.))


at(268, 228, -2.0, hide)
at(512, 300, .26, pump_shed)
at(1000, 790, 5.04, machine_shed)
at(1222, 214, 3.69, pump_station)
at(80, 240, .65, canopy, 16, 12, .3, False)
at(200, 292, -1.46, canopy, 36, 16, .93, True)

finish('Field', ORIGIN, ROOT / 'game/assets/maps/extraction/kit/field.glb', HERE / 'field.blend',
       flat_cards=('Plank door', 'Window', 'Dark inside'))
