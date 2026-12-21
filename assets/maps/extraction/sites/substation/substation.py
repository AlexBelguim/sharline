"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/extraction/sites/substation/substation.py

The substation in Landfall Valley's south-east (design/maps/extraction/LAYOUT.md). Art only: every solid here stands
on a collision volume build_map_data.py already emits (twelve 10 x 10 x 2.8 m cells and the control building). The
palisade stays the map's own. Measurements are metres relative to the fence's south-west corner on the flat yard.
"""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import site_kit as K

K.start(1113151, 'SS')
from site_kit import *      # noqa: E402,F403  (after start(): the shared paints exist now)

ORIGIN = (1113.0, 151.0, 3.35)
TEAL = np.array([.36, .50, .52], 'f')         # utility door paint: the site's one colour


def precast_sheet():
    """Precast wall panels, u = 5 m (a panel every 2.5 m), v = plinth to roof slab. Formwork ties, a damp foot."""
    w, h = 1024, 512
    u, v = grid(w, h)
    tone = steps(cloud((h, w), 4, 2), 6, .45)
    grit = noise((h, w), 200, 100)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.66, .63, .57], 'f') * (.9 + .13 * tone[:, :, None]) + .015 * (grit[:, :, None] - .5)
    seam = np.minimum(u % .5, .5 - u % .5)
    joint = seam < .0028
    paint(rgb, joint * .7, (.2, .19, .18))
    paint(rgb, np.exp(-(seam / .012) ** 2) * .25 * clamp(1.2 - v), GRIME)                 # the joint weeps
    ties = np.zeros_like(u)
    for tu in (.0625, .1875, .3125, .4375):
        for tv in (.25, .75):
            ties = np.maximum(ties, np.hypot(((u % .5) - tu) * 2, (v - tv)) < .011)
    paint(rgb, ties * .6, (.3, .29, .27))
    foot = clamp((.11 + .07 * cloud((h, w), 10, 2) - v) / .08)
    paint(rgb, foot * .5, (.32, .33, .27))                                                # green-grey damp
    run = streaks(u, v, 8, 1.0, .6, .011)
    paint(rgb, run * .34, GRIME)
    relief = .05 * grit - 1.0 * joint - .7 * ties
    return pbr('Precast', rgb, relief, .82 - .12 * foot, 0.)


def louvre_sheet():
    """A steel louvre door leaf, v = its height: 28 blades in a frame. The bottom blades hold dirt and rust."""
    w, h = 256, 512
    u, v = grid(w, h)
    frame = (u < .08) | (u > .92) | (v < .05) | (v > .95)
    blade = (v * 28) % 1
    tone = steps(cloud((h, w), 2, 3), 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = TEAL * (.88 + .14 * tone[:, :, None])
    shade = np.where(frame, 1., .62 + .38 * blade)
    rgb *= shade[:, :, None]
    paint(rgb, (~frame) * (blade < .14) * .8, (.07, .08, .09))                              # the gap under each blade
    low = clamp((.2 + .08 * cloud((h, w), 4, 2) - v) / .14)
    paint(rgb, low * .55, RUST)
    paint(rgb, clamp(cloud((h, w), 20, 30, 2) - .7) * 3 * frame, RUST * .9)
    relief = np.where(frame, 1.2, blade)
    return pbr('Louvre', rgb, relief, .5 + .3 * low, .3 - .25 * low, bump=1.4)


def plate_sheet():
    """A plain steel door leaf, v = its height: one pressed panel, scuffed at hand and boot height."""
    w, h = 256, 512
    u, v = grid(w, h)
    tone = steps(cloud((h, w), 2, 3), 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = TEAL * (.9 + .12 * tone[:, :, None])
    panel = (abs(u - .5) < .38) & (abs(v - .5) < .43)
    edge = panel & ~((abs(u - .5) < .365) & (abs(v - .5) < .422))
    paint(rgb, edge * .5, (.16, .2, .21))
    kick = clamp((.14 + .05 * cloud((h, w), 5, 2) - v) / .08)
    paint(rgb, kick * .6, RUST)
    hand = np.exp(-(((u - .84) / .1) ** 2 + ((v - .47) / .09) ** 2))
    paint(rgb, hand * .5, (.5, .52, .5))                                                    # worn to the primer
    return pbr('Door plate', rgb, panel * .5, .5 + .25 * kick - .1 * hand, .3)


def cover_sheet():
    """Cable-trench covers: one 0.5 m precast slab per repeat along v, two lifting holes each, moss in the gaps."""
    w, h = 256, 256
    u, v = grid(w, h)
    tone = steps(cloud((h, w), 2, 2), 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = CONC * (.84 + .16 * tone[:, :, None])
    gap = (np.minimum(v, 1 - v) < .035) | (np.minimum(u, 1 - u) < .03)
    paint(rgb, gap * .85, (.2, .23, .15))
    holes = (np.hypot(u - .25, (v - .5) * .5) < .03) | (np.hypot(u - .75, (v - .5) * .5) < .03)
    paint(rgb, holes * .9, (.1, .1, .1))
    return pbr('Trench cover', rgb, -1.0 * gap - 1.0 * holes, .85, 0.)


def sign_sheet():
    ink, yellow, red, white = (40, 40, 38, 255), (226, 178, 52, 255), (176, 54, 38, 255), (238, 232, 214, 255)
    lettering('site', 'LANDFALL VALLEY SUBSTATION', 84, ink, .16, 3, tracking=8)
    lettering('control', 'CONTROL ROOM', 84, ink, .14, 4, tracking=8)
    for k, name in enumerate(('T1', 'T2', 'T3', 'T4', 'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'AUX')):
        board(name, 300, 170, yellow, [(name, 120, ink, 14)], seed=10 + k, border=ink, grime=.35)
        lettering('big' + name, name, 150, (52, 56, 58, 255), .3, 50 + k, tracking=10)     # painted a metre high on the walls
    board('feeder', 520, 150, white, [('F3  ·  LINE JUNCTION', 50, ink, 44)], seed=30, border=ink, grime=.3)
    # the danger board: a triangle and two words
    im, at = cell('danger', 300, 380)
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((0, 0, 299, 379), 12, fill=yellow)
    d.polygon(((150, 30), (262, 220), (38, 220)), fill=ink)
    d.polygon(((150, 62), (236, 206), (64, 206)), fill=yellow)
    d.polygon(((160, 86), (132, 150), (152, 150), (136, 198), (174, 134), (152, 134)), fill=ink)
    f = font(46)
    for i, t in enumerate(('DANGER', 'HIGH VOLTAGE')):
        ff = font(50 if i == 0 else 36)
        d.text(((300 - ff.getlength(t)) / 2, 236 + i * 62), t, font=ff, fill=ink)
    put(im, at, 0, 31, .4)
    # the lock-out board by the control room door: what happened here, in the operator's own words
    board('lockout', 640, 460, white, [
        ('SWITCHING LOG', 44, ink, 22), ('F3 LINE JUNCTION', 56, red, 86), ('TRIPPED  ·  CELL FIRE', 40, ink, 168),
        ('ISOLATED AND EARTHED', 40, ink, 226), ('DO NOT CLOSE', 62, red, 292), ('LINE CREW ON THE CIRCUIT', 34, ink, 384)],
        seed=33, border=red, grime=.35)
    board('tag', 200, 300, red, [('DO', 60, white, 30), ('NOT', 60, white, 100), ('OPERATE', 38, white, 190)], seed=35, grime=.2)
    for name, w, h in (('tape', 512, 48),):
        im, at = cell(name, w, h)
        d = ImageDraw.Draw(im)
        d.rectangle((0, 0, w, h), fill=white)
        for x in range(-h, w + h, 96):
            d.polygon(((x, h), (x + 48, h), (x + 48 + h, 0), (x + h, 0)), fill=red)
        put(im, at, 0, 36, .2)
    weeds(79)
    return finish_signs()


PRECAST, LOUVRE, PLATE, COVER = precast_sheet(), louvre_sheet(), plate_sheet(), cover_sheet()
CONCRETE, FELT = concrete_sheet('Concrete', False), roof_sheet()
SIGN = sign_sheet()
STAIN = stain_sheet()
COPPER = flat('Earth strap', (.50, .22, .08), .45, .85)
CABLE = flat('Cable', (.02, .02, .022), .7)
CABLE_R = flat('Cable red', (.35, .05, .04), .6)
SCORCH = flat('Scorched steel', (.03, .028, .026), .9, .2)
CONE = flat('Cone', (.80, .22, .03), .6)
FOAM = flat('Extinguisher', (.50, .07, .05), .4, .3)


def door(x, y0, wd, ht, mat, burnt=False, hinge=-1):
    """A door leaf on a cell's south face at wall plane y0: the frame stands 40 mm proud, the leaf 25 mm."""
    box((x - wd / 2 - .06, y0 - .04, 0.), (x - wd / 2, y0, ht + .06), IRON, .008)
    box((x + wd / 2, y0 - .04, 0.), (x + wd / 2 + .06, y0, ht + .06), IRON, .008)
    box((x - wd / 2 - .06, y0 - .04, ht), (x + wd / 2 + .06, y0, ht + .06), IRON, .008)
    quad((x, y0, ht / 2 + .02), (0, -1, 0), (0, 0, 1), wd, ht - .04, SCORCH if burnt else mat, (0, 0, 1, 1), .025)
    hx = x + hinge * (wd / 2 - .02)
    for hz in (.3, ht / 2, ht - .3):
        rod((hx, y0 - .04, hz - .07), (hx, y0 - .04, hz + .07), .016, GALV, 6)
    lx = x - hinge * (wd / 2 - .14)
    box_at((lx, y0 - .05, 1.05), (.04, .04, .2), GALV, .008)
    rod((lx, y0 - .03, 1.05), (lx, y0 - .075, 1.05), .012, GALV, 6)
    box((x - wd / 2 - .1, y0 - .5, -.03), (x + wd / 2 + .1, y0, .035), CONCRETE, .012, ('m', 3.))      # the threshold slab
    return lx


def cell_block(i, j, label):
    x0, y0 = 12. + 16 * i, 24. + 22 * j
    x1, y1, top = x0 + 10, y0 + 10, 2.8
    cx = (x0 + x1) / 2
    kind = 'T' if label.startswith('T') else ('A' if label == 'AUX' else 'F')
    burnt = label == 'F3'
    b0 = .03
    box((x0 - .07, y0 - .07, -.05), (x1 + .07, y1 + .07, .3), CONCRETE, .025, ('m', 3.))
    box((x0 - b0, y0 - b0, .3), (x1 + b0, y1 + b0, 2.58), PRECAST, 0, ('strip', 5., .3, 2.58))
    box((x0 - .16, y0 - .16, 2.58), (x1 + .16, y1 + .16, top + .012), CONCRETE, .02, ('m', 3.))           # the roof slab's edge
    box((x0 - .02, y0 - .02, top + .012), (x1 + .02, y1 + .02, top + .024), FELT, 0, ('m', 5.))
    ring(x0 - .17, y0 - .17, x1 + .17, y1 + .17, top + .01, top + .04, .2, IRON, .006)
    # roof furniture stays low: players stand up here. Two vent cowls and the lifting eyes.
    for vx in (x0 + 2.5, x1 - 2.5):
        box((vx - .4, y0 + 4.6, top + .02), (vx + .4, y0 + 5.4, top + .2), GALV, .02)
        box((vx - .46, y0 + 4.54, top + .2), (vx + .46, y0 + 5.46, top + .24), GALV, .01)
    for ex, ey in ((x0 + .5, y0 + .5), (x1 - .5, y0 + .5), (x1 - .5, y1 - .5), (x0 + .5, y1 - .5)):
        rod((ex, ey, top + .02), (ex, ey, top + .07), .05, GALV, 8)
    f = y0 - b0
    # the south face is the working face
    if kind == 'T':
        # transformer cell: a pair of louvred leaves wide enough to roll the unit out, cooling louvres high on the sides
        door(cx - 1.12, f, 2.2, 2.3, LOUVRE, hinge=-1)
        door(cx + 1.12, f, 2.2, 2.3, LOUVRE, hinge=1)
        for sx, ex in ((-1, x0 - b0), (1, x1 + b0)):
            for sy in (y0 + 3., y0 + 7.):
                box((min(ex, ex + sx * .04), sy - .9, 1.7), (max(ex, ex + sx * .04), sy + .9, 2.35), IRON, .008)
                quad((ex, sy, 2.02), (sx, 0, 0), (0, 0, 1), 1.7, .56, LOUVRE, (.08, .3, .92, .56), .045)
                stain(7, (ex, sy, 2.2), (sx, 0, 0), 2.0, .9, up=(0, 0, -1))                              # warm air left its dust
        # the oil-bund drain: a pipe stub with a valve over a stained gully
        rod((x1 - 1.2, f, .16), (x1 - 1.2, f - .22, .16), .04, IRON, 8)
        rod((x1 - 1.2, f - .12, .16), (x1 - 1.2, f - .12, .3), .014, BRASS, 6)
        box_at((x1 - 1.2, f - .12, .31), (.12, .03, .03), SRED, .006)
        ground(i % 3, x1 - 1.1, y0 - .8, 1.7, 1.4, turn=40 * i)
    else:
        # switchgear cell: a personnel door and an equipment door
        door(cx - 2.2, f, 1.0, 2.1, PLATE, burnt=burnt, hinge=-1)
        door(cx + 1.2, f, 2.0, 2.3, PLATE, burnt=burnt, hinge=1)
        box((cx - .5, f - .04, 1.75), (cx + .1, f, 2.2), IRON, .008)                                    # pressure-relief flap
        quad((cx - .2, f, 1.975), (0, -1, 0), (0, 0, 1), .52, .38, LOUVRE, (.08, .3, .92, .5), .045)
    sign(label, (x0 + 1.0, f, 1.9), (0, -1, 0), .34)
    # the bay's name a metre high on the other three walls: how anyone finds their way among twelve alike
    sign('big' + label, (cx, y1 + b0, 1.55), (0, 1, 0), 1.25)
    sign('big' + label, (x0 - b0, y0 + 5., 1.55) if kind != 'T' else (x0 - b0, y0 + 5., 1.0), (-1, 0, 0), 1.25 if kind != 'T' else .9)
    sign('big' + label, (x1 + b0, y0 + 5., 1.55) if kind != 'T' else (x1 + b0, y0 + 5., 1.0), (1, 0, 0), 1.25 if kind != 'T' else .9)
    sign('danger', (x1 - .7, f, 1.6), (0, -1, 0), .5)
    # wall lamp over the doors, its conduit along the slab's underside to the corner and down to the trench
    bulkhead((cx, f, 2.42), (0, -1, 0))
    conduit([(cx + .2, f - .02, 2.5), (x1 - .25, f - .02, 2.5), (x1 - .25, f - .02, .32)])
    # earth straps at two corners, bolted to the plinth and gone to ground
    for ex, ey, sx, sy in ((x0 - .075, y0 + .4, -1, 0), (x1 - .4, y1 + .075, 0, 1)):
        a = Vector((ex, ey, .0))
        box_at(a + Vector((0, 0, .32)), (.012 if sx else .05, .05 if sx else .012, .66), COPPER, 0)
        bolts([a + Vector((0, 0, .58)), a + Vector((0, 0, .1))], .012, .012, (sx, sy, 0))
        stain(4, (ex, ey, .0), (sx, sy, 0), .14, .3, off=.012)
    # the cable way from the trench to the doors
    quad((cx, y0 - 2.25, .03), (0, 0, 1), (0, 1, 0), .8, 3.5, COVER, (0, 0, 1, 7), 0)
    for k, wx in enumerate((x0 + .6 + 1.9 * ((i + j) % 3), x1 - 1.3 - 1.4 * (i % 2), x0 - .22, x1 + .25)):
        weed(wx, (y1 + .22) if k < 2 else (y0 + 2. + 3. * k % 6), .36 + .1 * ((i + k) % 3), (i + j + k) % 2)
    if burnt:
        # F3: the fire came out through the relief flap and both doors. Soot above, a spent extinguisher, tape across.
        for sx_, wd in ((cx - 2.2, 2.2), (cx + 1.2, 3.4), (cx - .2, 1.6)):
            stain(7, (sx_, f, 2.05), (0, -1, 0), wd, 1.5, up=(0, 0, 1), off=.05)
        stain(7, (cx, y0 - .16, 2.6), (0, -1, 0), 6.5, .5, off=.004)
        ground(7, cx - .5, y0 - 1.4, 5.5, 3.2, turn=8)
        sign('feeder', (cx - .2, f, 1.45), (0, -1, 0), .2, off=.03)
        sign('tag', (cx + .42, f, 1.05), (0, -1, 0), .16, off=.07, turn=7)
        for (qx, qy) in ((cx - 3.6, y0 - 2.6), (cx + 3.4, y0 - 2.6)):
            cone(qx, qy)
        o = sign('tape', (cx - .1, y0 - 2.6, .5), (0, -1, 0), .07, 7.0, off=0)
        o.modifiers.new('Both sides', 'SOLIDIFY').thickness = .0005
        rod((cx + 2.9, y0 - 1.2, .09), (cx + 3.5, y0 - 1.0, .09), .085, FOAM, 12, .01)               # the extinguisher, on its side
        rod((cx + 3.5, y0 - 1.0, .09), (cx + 3.58, y0 - .97, .09), .03, IRON, 8)
        run([(cx + 3.56, y0 - .98, .12), (cx + 3.7, y0 - 1.2, .05), (cx + 3.5, y0 - 1.45, .02), (cx + 3.2, y0 - 1.5, .02)], .012, RUBBER)


def cone(x, y):
    box((x - .19, y - .19, 0.), (x + .19, y + .19, .03), RUBBER, .01)
    a, b, c = Vector((x, y, .03)), Vector((x, y, .33)), Vector((x, y, .6))
    for (p, q, r0, r1, mat) in ((a, b, .14, .085, CONE), (b, b + (c - b) * .45, .085, .058, WHITE), (b + (c - b) * .45, c, .058, .03, CONE)):
        o = bc.cylinder(mat.name, r0, (q - p).length, (p + q) / 2, verts=12, mat=mat, radius2=r1, smooth=40)
        K.UVS.append((o, None))


def control():
    """The control building, 14 x 12 x 3.2: no windows to break, one door, the site's name, the switching log."""
    x0, y0, x1, y1, top = 60., 4., 74., 16., 3.2
    b0 = .03
    box((x0 - .07, y0 - .07, -.05), (x1 + .07, y1 + .07, .35), CONCRETE, .025, ('m', 3.))
    box((x0 - b0, y0 - b0, .35), (x1 + b0, y1 + b0, 2.95), PRECAST, 0, ('strip', 5., .35, 2.95))
    box((x0 - .18, y0 - .18, 2.95), (x1 + .18, y1 + .18, top + .012), CONCRETE, .02, ('m', 3.))
    box((x0 - .02, y0 - .02, top + .012), (x1 + .02, y1 + .02, top + .024), FELT, 0, ('m', 5.))
    ring(x0 - .19, y0 - .19, x1 + .19, y1 + .19, top + .01, top + .04, .22, IRON, .006)
    f = y1 + b0                                     # the north face looks at the cells
    n = (0, 1, 0)
    dx = 64.
    box((dx - .56, f, 0.), (dx - .5, f + .04, 2.16), IRON, .008)
    box((dx + .5, f, 0.), (dx + .56, f + .04, 2.16), IRON, .008)
    box((dx - .56, f, 2.1), (dx + .56, f + .04, 2.16), IRON, .008)
    quad((dx, f, 1.07), n, (0, 0, 1), 1.0, 2.06, PLATE, (0, 0, 1, 1), .025)
    for hz in (.3, 1.05, 1.8):
        rod((dx + .48, f + .04, hz - .07), (dx + .48, f + .04, hz + .07), .016, GALV, 6)
    box_at((dx - .36, f + .05, 1.05), (.04, .04, .2), GALV, .008)
    box((dx - .7, f, -.03), (dx + .7, f + .9, .05), CONCRETE, .015, ('m', 3.))
    ground(8, dx, y1 + 1.6, 1.8, .9, turn=90)
    box((dx - .75, f, 2.3), (dx + .75, f + .5, 2.36), IRON, .01)                                         # a rain hood on two brackets
    for sx in (-.7, .7):
        box_at((dx + sx, f + .22, 2.22), (.03, .4, .16), IRON, .006)
    sign('control', (dx + .0, f, 2.62), n, .17)
    sign('site', (69.5, f, 2.62), n, .2)
    sign('lockout', (66.4, f, 1.55), n, .78, off=.02)
    box((65.83, f, 1.1), (66.97, f + .016, 2.0), IRON, .006)                                             # its backing board
    sign('danger', (62.3, f, 1.6), n, .5)
    bulkhead((dx, f, 2.5), n)
    # the alarm: a sounder and a beacon on the corner that faces the gate, cabled back to the door
    box_at((73.4, f + .09, 2.55), (.3, .18, .3), SRED, .03)
    rod((73.4, f + .18, 2.55), (73.4, f + .2, 2.55), .11, IRON, 12)
    rod((72.9, f + .06, 2.72), (72.9, f + .06, 2.84), .06, flat('Beacon', (.55, .3, .03), .3), 10, .01)
    box_at((72.9, f + .06, 2.66), (.16, .12, .1), IRON, .01)
    conduit([(73.25, f + .02, 2.5), (64.6, f + .02, 2.5), (64.6, f + .02, 2.2)])
    # cables leave through the wall into the trench that runs to every cell
    box((70.6, f, .35), (72.2, f + .12, .95), GALV, .015)
    for k in range(5):
        cxk = 70.85 + k * .28
        rod((cxk, f + .06, .35), (cxk, f + .06, .04), .035, CABLE_R if k == 2 else CABLE, 8)
    stain(4, (71.4, f, .3), n, .5, .4, off=.008)
    # west side: the battery room's vent and a downpipe; east side: two condensers hung on the wall
    wx = x0 - b0
    box((wx - .04, 9., 2.0), (wx, 11., 2.6), IRON, .008)
    quad((wx, 10., 2.3), (-1, 0, 0), (0, 0, 1), 1.9, .52, LOUVRE, (.08, .3, .92, .56), .045)
    downpipe(wx, 5., 0., 2.9, (-1, 0, 0))
    ex = x1 + b0
    for sy in (7., 12.):
        box((ex, sy - .45, 1.5), (ex + .32, sy + .45, 2.2), GALV, .03)
        rod((ex + .322, sy, 1.85), (ex + .33, sy, 1.85), .27, IRON, 14)
        for bz in (1.46,):
            box((ex, sy - .4, bz - .04), (ex + .34, sy - .36, bz), IRON, .004)
            box((ex, sy + .36, bz - .04), (ex + .34, sy + .4, bz), IRON, .004)
        rod((ex + .05, sy + .5, 1.6), (ex + .05, sy + .5, .32), .012, CABLE, 6)
        stain(3, (ex, sy, .9), (1, 0, 0), 1.0, 1.1)
        ground(3, ex + .5, sy, 1.6, 1.4, turn=60)
    downpipe(ex, 15., 0., 2.9, (1, 0, 0))
    for k, (qx, qy) in enumerate(((61.5, y0 - .22), (66.8, y0 - .25), (72.5, y0 - .2), (x0 - .25, 13.5), (68.4, y1 + .2))):
        weed(qx, qy, .4 + .1 * (k % 3), k % 2)


def trenches():
    """Covered cable trenches: one along the front of each row, a spine up the east side to the control building."""
    for ty in (20., 42., 64.):
        quad((43., ty, .03), (0, 0, 1), (1, 0, 0), .8, 62., COVER, (0, 0, 1, 124), 0)
    quad((73.2, 42., .03), (0, 0, 1), (0, 1, 0), .8, 44.8, COVER, (0, 0, 1, 89.6), 0)
    quad((71.4, 18.2, .03), (0, 0, 1), (0, 1, 0), .8, 4.3, COVER, (0, 0, 1, 8.6), 0)
    # in front of F3 the crew had the covers up: three slabs stacked, the cables bare in the open trench
    tx, ty = 46.2, 42.
    quad((tx, ty, .034), (0, 0, 1), (1, 0, 0), .7, 1.5, flat('Trench dark', (.012, .012, .012), .95), (0, 0, 1, 1), 0)
    for k, cy in enumerate((-.22, -.07, .08, .22)):
        rod((tx - .75, ty + cy, .055), (tx + .75, ty + cy, .055), .035, CABLE_R if k == 1 else CABLE, 8)
    box((tx - .8, ty - .46, .03), (tx + .8, ty - .4, .075), CONCRETE, .006, ('m', 3.))
    box((tx - .8, ty + .4, .03), (tx + .8, ty + .46, .075), CONCRETE, .006, ('m', 3.))
    for k in range(3):
        box_at((tx + .1 + .03 * k, ty + 1.1 - .02 * k, .06 + k * .062), (.5, .8, .06), CONCRETE, .008, ('m', 3.), rot=(0, 0, 6 * k - 4))
    rod((tx - 1.3, ty + .9, .02), (tx - .5, ty + 1.3, .02), .012, IRON, 6)                                # the lifting key
    rod((tx - 1.3, ty + .9, .02), (tx - 1.36, ty + 1.02, .02), .012, IRON, 6)


LABELS = {(0, 2): 'T1', (1, 2): 'T2', (2, 2): 'T3', (3, 2): 'T4', (0, 1): 'F1', (1, 1): 'F2', (2, 1): 'F3', (3, 1): 'F4',
          (0, 0): 'F5', (1, 0): 'F6', (2, 0): 'F7', (3, 0): 'AUX'}
for (i, j), label in LABELS.items():
    cell_block(i, j, label)
control()
trenches()

finish('Substation', ORIGIN, ROOT / 'game/assets/maps/extraction/kit/substation.glb', HERE / 'substation.blend',
       flat_cards=('Louvre', 'Door plate', 'Trench cover', 'Scorched steel', 'Trench dark'))
