"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/extraction/sites/sluice_house/sluice_house.py

The lock-keeper's house at the dike sluice on Landfall Valley's east bank, and its quay into the river
(design/maps/extraction/LAYOUT.md, "Sluice House"). Art only: the house stands on `sluice_bldg_103`, the quay on
`sluice_low_104`. The jetty, the X3 call post and the sluice itself stay the map's own. Measurements are metres
relative to the house's south-west corner on the flat bank.
"""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import site_kit as K

K.start(744026, 'SH')
from site_kit import *      # noqa: E402,F403  (after start(): the shared paints exist now)

ORIGIN = (744.0, 26.0, -0.6)
H = 7.0                                           # the house's collision top above the bank
QUAY = (-12., 2., 0., 5., 1.3, -4.93)             # x0, y0, x1, y1, top, foot
BLUE = np.array([.30, .42, .52], 'f')             # joinery paint: the river board's one colour


def sign_sheet():
    ink, chalk, white, red = (40, 40, 38, 255), (228, 224, 210, 255), (238, 232, 214, 255), (176, 54, 38, 255)
    navy = (44, 66, 88, 255)
    # the level staff (first: it is the tallest cell on the sheet): white, a tick every 10 cm, a red block every half metre, 4 m tall
    im, at = cell('staff', 120, 1600)
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 119, 1599), fill=white)
    for k in range(40):
        y = 1599 - k * 40
        if k % 5 == 0:
            d.rectangle((0, y - 40, 60, y), fill=red if k % 10 == 0 else ink)
        else:
            d.rectangle((0, y - 6, 44, y), fill=ink)
    put(im, at, .1, 8, .45)
    board('name', 620, 130, white, [('SLUICE HOUSE', 82, navy, 16)], seed=3, border=navy, grime=.35)
    board('keeper', 360, 90, white, [('LOCK KEEPER', 46, navy, 18)], seed=4, border=navy, grime=.3)
    # the keeper's slate: the level at the sill, read each morning, and the order that ended it
    im, at = cell('levels', 460, 560)
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 459, 559), fill=(96, 74, 50, 255))
    d.rectangle((16, 16, 443, 543), fill=(52, 56, 58, 255))
    f = font(40)
    d.text(((460 - f.getlength('LEVEL AT THE SILL')) / 2, 30), 'LEVEL AT THE SILL', font=f, fill=chalk)
    for k, t in enumerate(('2.1', '2.3', '2.8', '3.4')):
        f = font(52)
        d.text((150 + 16 * (k % 2), 100 + 68 * k), t, font=f, fill=chalk)
        d.line((120, 160 + 68 * k, 330, 164 + 68 * k), fill=(150, 148, 140, 255), width=3)
    for t, px, y in (('ALL GATES SHUT', 44, 400), ('BY ORDER', 54, 456)):
        f = font(px)
        d.text(((460 - f.getlength(t)) / 2, y), t, font=f, fill=chalk)
    put(im, at, .1, 5, .25)
    board('word', 380, 90, white, [('WORD FOR THE FORESTER', 26, navy, 28)], seed=6, border=navy, grime=.3)
    board('paper', 300, 210, white, [('NO BARGE', 40, ink, 26), ('THIS WEEK', 40, ink, 78), ('RIVER SHUT', 40, red, 138)], seed=7, grime=.25)
    weeds(87)
    return finish_signs()


BRICK, STONE, CONCRETE, FELT = brick_sheet(), concrete_sheet('Stone', False), concrete_sheet('Concrete', False), roof_sheet()
PLANK, WINDOW = plank_sheet(BLUE), window_sheet(BLUE)
SIGN = sign_sheet()
STAIN = stain_sheet()
JOIN = flat('Joinery blue', (.075, .15, .23), .6)
OAK = flat('Old oak', (.115, .085, .06), .85)
ROPE = flat('Rope', (.33, .26, .15), .9)
DARK = flat('Dark inside', (.012, .011, .01), .95)
ALGAE = flat('Waterline', (.105, .125, .085), .9)
fittings(STONE, JOIN, WINDOW, PLANK, DARK)


def hoop(c, n, R, r, mats, sides=16):
    """A ring of short rods facing n: a lifebuoy, a tyre fender, a coil."""
    c, n = Vector(c), Vector(n).normalized()
    a = n.cross(Vector((0, 0, 1))) if abs(n.z) < .9 else Vector((1, 0, 0))
    b = n.cross(a)
    pts = [c + (a * cos(tau * k / sides) + b * sin(tau * k / sides)) * R for k in range(sides + 1)]
    for k in range(sides):
        rod(pts[k], pts[k + 1], r, mats[(k * len(mats)) // sides], 6)


def hood(F, c, z, w=1.9, d=.8):
    F.box(c - w / 2, c + w / 2, z, z + .08, 0, d, FELT, .01, ('m', 5.))
    F.box(c - w / 2, c + w / 2, z - .07, z, 0, d - .03, JOIN, .006)
    for s in (-1, 1):
        x = c + s * (w / 2 - .1)
        F.box(x - .03, x + .03, z - .65, z - .07, 0, .06, IRON, .006)
        rod(F.at(x, z - .6, .05), F.at(x, z - .09, d - .12), .018, IRON, 5)


def house():
    box((-.05, -.05, -.4), (20.05, 16.05, .5), STONE, .02, ('m', 3.))
    box((0, 0, .5), (20, 16, H - .24), BRICK, 0, ('strip', 4., .5, 6.72))
    ring(-.03, -.03, 20.03, 16.03, 3.5, 3.66, .06, STONE, .008)                            # the band course
    ring(-.07, -.07, 20.07, 16.07, H - .24, H, .42, STONE, .015)
    box((.3, .3, H - .3), (19.7, 15.7, H - .03), FELT, 0, ('m', 5.))
    F = faces(0, 0, 20, 16)
    S, N, E, W = F['S'], F['N'], F['E'], F['W']
    # the front, towards the jetty: the office door, the name, the keeper's slate, word for the forester
    door(S, 6., 1.1)
    hood(S, 6., 2.75)
    S.sign('name', 6., 3.22, .3)
    S.sign('keeper', 6., 2.36, .14, .034)
    lamp(S, 7.3, 2.6, .5)
    S.box(7.75, 8.75, .95, 2.15, 0, .03, OAK, .008)
    S.sign('levels', 8.25, 1.55, 1.16, .034)
    S.box(4.3, 5.1, 1.2, 1.75, 0, .09, JOIN, .01)                                          # the pigeonhole and what was left in it
    S.sign('word', 4.7, 1.83, .1, .034)
    S.sign('paper', 4.7, 1.46, .3, .094)
    S.box(5.3, 6.7, -.1, .08, 0, .5, STONE, .015, ('m', 3.))
    for k, x in enumerate((2.5, 11., 14.5, 18.)):
        window(S, x, 1.0, kind=(2, 0, 0, 2)[k])
    for k, x in enumerate((2.5, 6., 11., 14.5, 18.)):
        window(S, x, 4.2, h=1.4, kind=(0, 2, 0, 3, 0)[k])
    for x in (.8, 12.7, 19.2):
        downpipe(x, 0., 0., H - .3, (0, -1, 0))
    S.box(15.2, 17., .39, .45, .03, .42, OAK, .015)                                          # the bench under the window
    for x in (15.25, 16.9):
        S.box(x, x + .05, 0, .42, .05, .4, IRON, .004)
    # the river side, over the quay: the watch windows, the lifebuoy, the lamp that showed the gates
    for k, y in enumerate((8., 12.5)):
        window(W, y, 1.0, kind=k * 2)
    for k, y in enumerate((3.5, 8., 12.5)):
        window(W, y, 4.2, h=1.4, kind=(0, 2, 0)[k])
    W.box(5.85, 6.75, 1.85, 2.75, 0, .035, WHITE, .01)
    hoop(W.at(6.3, 2.3, .09), W.n, .3, .055, (SRED, WHITE, SRED, WHITE))
    rod(W.at(6.3, 2.62, .02), W.at(6.3, 2.62, .16), .012, IRON, 5)
    bulkhead(W.at(1., 3.0), W.n)
    conduit([W.at(1.2, 3.0, .02), W.at(1.2, 1.4, .02)])
    tie(W, 6., 5.6)
    tie(W, 10.3, 5.6)
    downpipe(0., 15.2, 0., H - .3, (-1, 0, 0))
    # the land side and the back
    door(E, 12., 1.0)
    for k, y in enumerate((3., 7.5)):
        window(E, y, 1.0, kind=(0, 3)[k])
    for k, y in enumerate((3., 7.5, 12.)):
        window(E, y, 4.2, h=1.4, kind=(2, 0, 2)[k])
    tie(E, 5.2, 5.6)
    tie(E, 9.8, 5.6)
    downpipe(20., .8, 0., H - .3, (1, 0, 0))
    downpipe(20., 15.2, 0., H - .3, (1, 0, 0))
    for k, x in enumerate((3., 8., 12., 17.)):
        window(N, x, 1.0, kind=(0, 2, 3, 0)[k])
        window(N, x, 4.2, h=1.4, kind=(2, 0, 0, 1)[k])
    for x in (5.5, 14.5):
        tie(N, x, 5.6)
    downpipe(10., 16., 0., H - .3, (0, 1, 0))
    N.stain(3, 14.5, 1.0, 2.2, 1.4)
    for k, (x, y) in enumerate(((1.4, -.2), (9.6, -.22), (19., -.2), (20.2, 5.), (20.2, 14.), (15.5, 16.2), (4., 16.2), (-.2, 10.5))):
        weed(x, y, .42 + .1 * (k % 3), k % 2)


def quay():
    """The landing: a concrete block out into the stream with a steel edge, bollards, a ladder and the level staff."""
    x0, y0, x1, y1, top, foot = QUAY
    box((x0, y0, foot), (x1, y1, top), CONCRETE, .03, ('m', 3.))
    ring(x0 - .02, y0 - .02, x1 + .02, y1 + .02, top - .05, top + .012, .1, IRON, .004)
    F = faces(x0, y0, x1, y1)
    S, N, W = F['S'], F['N'], F['W']
    for x in (-10.9, -6.2, -1.5):
        rod((x, 3.5, top), (x, 3.5, top + .34), .12, IRON, 10, .02)
        rod((x, 3.5, top + .3), (x, 3.5, top + .38), .17, IRON, 10, .02)
        rod((x - .2, 3.5, top + .2), (x + .2, 3.5, top + .2), .03, IRON, 6)
    hoop((-6.2, 3.5, top + .06), (0, 0, 1), .32, .03, (ROPE,), 12)                         # a line left coiled on its bollard
    hoop((-6.2, 3.5, top + .12), (0, 0, 1), .28, .03, (ROPE,), 12)
    # the staff on the upstream face and on the end, the ladder beside it
    N.sign('staff', -10.6, top - 2.02, 4.0, .02)
    W.sign('staff', 3.5, top - 2.02, 4.0, .02)
    for s in (-.2, .2):
        rod(N.at(-8.6 + s, foot + 1.6, .09), N.at(-8.6 + s, top + .9, .09), .02, GALV, 6)
        rod(N.at(-8.6 + s, top + .9, .09), N.at(-8.6 + s, top + .9, -.35), .02, GALV, 6)
        rod(N.at(-8.6 + s, top + .9, -.35), N.at(-8.6 + s, top, -.35), .02, GALV, 6)
    for z in np.arange(foot + 1.8, top + .1, .3):
        rod(N.at(-8.8, z, .09), N.at(-8.4, z, .09), .013, GALV, 5)
    for z in np.arange(foot + 2.4, top, 1.4):
        for s in (-.2, .2):
            rod(N.at(-8.6 + s, z, 0), N.at(-8.6 + s, z, .09), .014, GALV, 5)
    # tyre fenders on their ropes, the mooring rings, what the river and the steel left on the concrete
    for Fc, cs in ((N, (-4.4, -1.8)), (S, (-9.5, -5.5, -2.)), (W, (2.9,))):
        for c in cs:
            hoop(Fc.at(c, top - .75, .1), Fc.n, .26, .085, (RUBBER,), 12)
            rod(Fc.at(c, top - .5, .1), Fc.at(c, top + .02, .02), .012, ROPE, 5)
    for Fc, c in ((N, -6.5), (S, -7.5)):
        rod(Fc.at(c, top - .3, 0), Fc.at(c, top - .3, .06), .02, IRON, 6)
        hoop(Fc.at(c, top - .42, .06), Fc.n, .1, .016, (IRON,), 10)
        Fc.stain(5, c, top - 1.0, .3, 1.1)
    for Fc, a, b in ((N, x0, x1), (S, x0, x1), (W, y0, y1)):
        Fc.card((a + b) / 2, (foot + top - 1.9) / 2, b - a - .08, top - 1.9 - foot, ALGAE, off=.003)      # up to the high-water line
        for c in np.arange(a + 1., b, 2.):
            Fc.stain(4 + int(c) % 2, c + .4, top - .55, .25, 1.0)


house()
quay()

finish('Sluice house', ORIGIN, ROOT / 'game/assets/maps/extraction/kit/sluice_house.glb', HERE / 'sluice_house.blend',
       flat_cards=('Plank door', 'Window', 'Dark inside', 'Waterline'))
