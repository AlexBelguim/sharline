"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/extraction/sites/farm/farm.py

The square farm in Landfall Valley's south-west (design/maps/extraction/LAYOUT.md, "Farm"). Art only: every solid here
stands on a collision volume build_map_data.py already emits (four brick ranges round the yard and the silo). The
farmhouse and dairy are the south range, the stables the west, the barn with its hayloft the north, the machine shed
the east. Measurements are metres relative to the south range's south-west corner, on the flat yard.
"""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import site_kit as K

K.start(190320, 'FM')
from site_kit import *      # noqa: E402,F403  (after start(): the shared paints exist now)
from math import degrees, atan2, hypot

ORIGIN = (190.0, 320.0, -1.4)
H, HB = 6.96, 8.96                               # the ranges' and the barn's collision tops above the yard
GREEN = np.array([.37, .47, .36], 'f')           # joinery paint: the farm's one colour
BRICK_TOP = 6.72                                 # the brick sheet runs from the plinth (0.5) to under the coping


def brick_sheet():
    """Stretcher-bond brick drawn large (u = 4 m is 12 bricks, 55 courses to the coping) and with a quiet joint: the
    game samples it without mip levels, so fine regular lines would shimmer. Damp foot, lime bloom, runs."""
    w, h = 1024, 2048
    u, v = grid(w, h)
    courses, per = 55, 12
    row = np.floor(v * courses).astype('i').clip(0, courses - 1)
    fy = (v * courses) % 1
    uu = u * per + .5 * (row % 2)
    col = np.floor(uu).astype('i') % per
    fx = uu % 1
    mortar = (fy < .12) | (fx < .04)
    t = rng.random((courses, per), dtype='f')[row, col]
    tone = steps(cloud((h, w), 3, 5), 6, .4)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.66, .36, .25], 'f') * (.80 + .24 * t[:, :, None]) * (.88 + .16 * tone[:, :, None])
    paint(rgb, (t > .9) * .75, (.37, .22, .19))                                            # overburnt
    paint(rgb, (t < .07) * .6, (.74, .56, .40))                                            # a pale batch
    rgb += .02 * (noise((h, w), 200, 400)[:, :, None] - .5)
    paint(rgb, mortar * .28, (.60, .50, .42))
    foot = clamp((.07 + .05 * cloud((h, w), 9, 2) - v) / .05)
    paint(rgb, foot * .5, (.30, .31, .24))                                                 # green-grey damp
    bloom = clamp((.16 + .08 * cloud((h, w), 7, 3) - v) / .08) * (1 - foot) * clamp(cloud((h, w), 12, 20, 2) * 2 - .7)
    paint(rgb, bloom * .45, (.84, .80, .72))                                               # salts above the damp line
    run = streaks(u, v, 9, 1.0, .3, .012)
    paint(rgb, run * .36, GRIME)
    relief = .08 * noise((h, w), 120, 240) - 1.0 * mortar
    return pbr('Brick', rgb, relief, .86 - .1 * foot, 0., bump=.45)


def limewash_sheet():
    """Limewash over the same brick, u = 4 m, v = plinth to 3 m (33 courses): flaked off low down, green at the foot."""
    w, h = 1024, 512
    u, v = grid(w, h)
    courses, per = 22, 12
    row = np.floor(v * courses).astype('i').clip(0, courses - 1)
    fy = (v * courses) % 1
    fx = (u * per + .5 * (row % 2)) % 1
    mortar = (fy < .14) | (fx < .045)
    tone = steps(cloud((h, w), 3, 2), 5, .4)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.88, .86, .79], 'f') * (.9 + .1 * tone[:, :, None])
    rgb *= (1 - .1 * mortar)[:, :, None]
    flake = cloud((h, w), 30, 14, 2) > .68 + .5 * clamp(v / .45)
    paint(rgb, flake * (~mortar) * .9, (.62, .35, .25))
    paint(rgb, flake * mortar * .8, (.66, .62, .54))
    foot = clamp((.13 + .08 * cloud((h, w), 9, 2) - v) / .09)
    paint(rgb, foot * .55, (.36, .40, .28))
    run = streaks(u, v, 6, 1.0, .5, .01)
    paint(rgb, run * .2, GRIME)
    return pbr('Limewash', rgb, -.7 * mortar - .3 * flake, .8 - .1 * foot, 0.)


def board_sheet():
    """Weatherboard, u = 2 m (ten upright boards), v = the barn's upper storey. Silvered timber, nail rust, algae."""
    w, h = 512, 1024
    u, v = grid(w, h)
    k = np.floor(u * 10).astype('i') % 10
    fx = (u * 10) % 1
    t = rng.random(10, dtype='f')[k]
    grain = noise((h, w), 90, 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.50, .46, .41], 'f') * (.8 + .3 * t[:, :, None]) * (.92 + .12 * grain[:, :, None])
    gap = fx < .06
    paint(rgb, gap * .6, (.2, .18, .16))
    paint(rgb, (fx > .9) * .12, (.66, .63, .57))                                            # the weathered arris
    nail = (abs(fx - .5) < .035) & ((abs(v - .08) < .004) | (abs(v - .5) < .004) | (abs(v - .92) < .004))
    weep = np.exp(-((fx - .5) / .06) ** 2) * (np.exp(-((v - .47) / .03) ** 2) * (v < .5) + np.exp(-((v - .89) / .03) ** 2) * (v < .92))
    paint(rgb, weep * .5, RUST)
    paint(rgb, nail * .9, (.2, .14, .1))
    low = clamp((.16 + .1 * cloud((h, w), 6, 2) - v) / .12)
    paint(rgb, low * .4, (.30, .34, .24))
    return pbr('Weatherboard', rgb, -1.2 * gap + .25 * grain, .88, 0., bump=1.4)


def plank_sheet():
    """A ledged plank door, v = its height: six planks in the farm's green, rot at the foot, worn at the latch."""
    w, h = 256, 512
    u, v = grid(w, h)
    k = np.floor(u * 6).astype('i') % 6
    fx = (u * 6) % 1
    t = rng.random(6, dtype='f')[k]
    grain = noise((h, w), 50, 4)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = GREEN * (.84 + .22 * t[:, :, None]) * (.94 + .1 * grain[:, :, None])
    gap = fx < .07
    paint(rgb, gap * .85, (.1, .12, .1))
    kick = clamp((.12 + .08 * cloud((h, w), 6, 2) - v) / .08)
    paint(rgb, kick * .7, (.42, .37, .30))                                                 # bare, grey timber
    peel = (cloud((h, w), 16, 30, 2) > .7) & (v < .6)
    paint(rgb, peel * .7, (.50, .46, .40))
    return pbr('Plank door', rgb, -1.0 * gap + .2 * grain - .3 * peel, .62 + .25 * kick, 0.)


def tin_sheet():
    """Corrugated iron, 2 m (16 waves across u): galvanising gone in patches, rust from the laps and the nails."""
    w = h = 512
    u, v = grid(w, h)
    wave = .5 + .5 * np.sin(u * 32 * np.pi)
    tone = steps(cloud((h, w), 3, 3), 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.56, .58, .58], 'f') * (.84 + .16 * tone[:, :, None]) * (.86 + .14 * wave[:, :, None])
    lap = (v % .5) < .012
    patch = clamp(cloud((h, w), 6, 6, 3) * 2.4 - 1.25) + .6 * np.exp(-((v % .5) / .05) ** 2)
    paint(rgb, clamp(patch) * .8, RUST * (.8 + .4 * tone)[:, :, None].mean())
    paint(rgb, lap * .7, (.2, .16, .13))
    return pbr('Tin', rgb, wave * 1.4 - lap, .55 + .3 * clamp(patch), .5 - .45 * clamp(patch), bump=1.5)


def window_sheet():
    """Four sash windows side by side (clean, cracked, curtained, boarded from inside): the frame and its panes."""
    w, h = 1024, 384
    u, v = grid(w, h)
    k = np.floor(u * 4).astype('i').clip(0, 3)
    fx = (u * 4) % 1
    frame = (fx < .09) | (fx > .91) | (v < .06) | (v > .94) | (abs(v - .5) < .028)
    bars = (abs(fx - .5) < .018) | (abs(v - .27) < .012) | (abs(v - .73) < .012)
    rgb = np.empty((h, w, 3), 'f')
    sky = .5 + .5 * np.sin((fx * 1.3 + v * 2.1) * 3.1)
    rgb[:] = np.array([.10, .14, .17], 'f') + np.array([.16, .2, .22], 'f') * (sky * clamp(v * 1.4 - .2))[:, :, None]
    paint(rgb, (k == 2) * clamp(1 - abs(fx - .5) * 1.3) * .55, (.62, .56, .44))             # a net curtain, drawn
    paint(rgb, (k == 3) * .85 * (.8 + .2 * noise((h, w), 4, 60)), (.42, .36, .28))          # boards behind the glass
    crack = (k == 1) & (abs((fx - .3) * 1.4 - (v - .1) * .6 + .04 * np.sin(v * 40)) < .006) & (v < .5)
    paint(rgb, crack * .7, (.7, .74, .74))
    dust = clamp((.35 - ((v % .23) / .23)) / .35) * .3
    paint(rgb, dust, (.5, .48, .42))
    paint(rgb, (frame | bars) * 1., GREEN * .96)
    peel = (cloud((h, w), 40, 14, 2) > .7) & (frame | bars)
    paint(rgb, peel * .7, (.56, .52, .45))
    solid = (frame | bars).astype('f')
    return pbr('Window', rgb, solid * 1.2, .14 + .5 * solid + .2 * dust, 0.)


def stave_sheet():
    """The silo's concrete staves: u = 2 m (eight staves), v = 3 m (four 0.75 m courses, a steel band's weep under each)."""
    w = h = 1024
    u, v = grid(w, h)
    row = np.floor(v * 4).astype('i').clip(0, 3)
    uu = u * 8 + .5 * (row % 2)
    col = np.floor(uu).astype('i') % 8
    fx, fy = uu % 1, (v * 4) % 1
    t = rng.random((4, 8), dtype='f')[row, col]
    joint = (fx < .03) | (fy < .02)
    grit = noise((h, w), 180, 180)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.70, .67, .60], 'f') * (.86 + .16 * t[:, :, None]) + .025 * (grit[:, :, None] - .5)
    paint(rgb, joint * .7, (.3, .29, .26))
    weep = clamp(1 - (1 - fy) / .55) * (.3 + .7 * cloud((h, w), 24, 2, 2))                  # rust runs down from each band
    paint(rgb, weep * .5, RUST * 1.1)
    moss = clamp(cloud((h, w), 5, 5, 2) * 2 - 1.2)
    paint(rgb, moss * .35, (.36, .40, .27))
    return pbr('Staves', rgb, .05 * grit - joint, .85, 0.)


def sign_sheet():
    ink, chalk, white = (40, 40, 38, 255), (228, 224, 210, 255), (238, 232, 214, 255)
    green = (58, 84, 60, 255)
    # the dairy's slate: the days the milk lorry did not come, kept as a tally
    im, at = cell('tally', 440, 560)
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 439, 559), fill=(96, 74, 50, 255))
    d.rectangle((16, 16, 423, 543), fill=(52, 56, 58, 255))
    for text, px, y in (('MILK', 74, 34), ('NOT COLLECTED', 42, 124), ('LORRY DID NOT COME', 30, 400), ('ROAD SHUT', 54, 452)):
        f = font(px)
        d.text(((440 - f.getlength(text)) / 2, y), text, font=f, fill=chalk)
    for day in range(11):
        gx, gy = 70 + (day // 5) * 110, 210
        if day % 5 == 4:
            d.line((gx - 10, gy + 120, gx + 78, gy + 14), fill=chalk, width=7)
        else:
            x = gx + (day % 5) * 19 + (day * 7) % 5
            d.line((x, gy + 8 + (day * 5) % 9, x + (day * 3) % 7 - 3, gy + 128), fill=chalk, width=7)
    put(im, at, .12, 5, .25)
    lettering('stock', 'STOCK', 80, chalk, .3, 6, tracking=6)
    lettering('turned', 'TURNED OUT', 80, chalk, .3, 7, tracking=6)
    board('note', 320, 230, white, [('AT THE CHAPEL', 34, ink, 46), ('BACK FOR', 34, ink, 110), ('MILKING', 34, ink, 156)], seed=8, grime=.3)
    board('dairy', 420, 120, white, [('DAIRY', 78, green, 14)], seed=9, border=green, grime=.35)
    for k in range(5):
        lettering(f'n{k + 1}', str(k + 1), 150, white, .3, 20 + k)
    weeds(81)
    return finish_signs()


BRICK, LIME, BOARD, PLANK, TIN, WINDOW, STAVE = (brick_sheet(), limewash_sheet(), board_sheet(), plank_sheet(), tin_sheet(),
                                                 window_sheet(), stave_sheet())
STONE, APRON = concrete_sheet('Stone', False), concrete_sheet('Yard slab', True)
SIGN = K.SIGN = sign_sheet()
STAIN = K.STAIN = stain_sheet()
JOIN = flat('Joinery green', (.11, .19, .105), .6)
OAK = flat('Old oak', (.115, .085, .06), .85)
DARK = flat('Dark inside', (.012, .011, .01), .95)
ROPE = flat('Rope', (.33, .26, .15), .9)
STRAW = flat('Straw', (.55, .43, .17), .9)


class Face:
    """One outside face of a range. Things are placed by the world coordinate along it (x on N/S faces, y on E/W)."""

    def __init__(self, side, x0, y0, x1, y1):
        self.n = Vector({'N': (0, 1, 0), 'S': (0, -1, 0), 'E': (1, 0, 0), 'W': (-1, 0, 0)}[side])
        self.ax = 0 if side in 'NS' else 1
        self.fix = {'N': y1, 'S': y0, 'E': x1, 'W': x0}[side]

    def at(self, c, z, d=0.):
        p = Vector((c, self.fix, z)) if self.ax == 0 else Vector((self.fix, c, z))
        return p + self.n * d

    def box(self, c0, c1, z0, z1, d0, d1, mat, r=0., uv=None, rot=None):
        a, b = self.at(c0, z0, d0), self.at(c1, z1, d1)
        return box([min(p, q) for p, q in zip(a, b)], [max(p, q) for p, q in zip(a, b)], mat, r, uv, rot)

    def card(self, c, z, w, h, mat, rect=(0, 0, 1, 1), off=.004):
        return quad(self.at(c, z), self.n, (0, 0, 1), w, h, mat, rect, off)

    def sign(self, name, c, z, h, off=.006):
        return sign(name, self.at(c, z), self.n, h, off=off)

    def stain(self, k, c, z, w, h):
        return stain(k, self.at(c, z), self.n, w, h)

    def turn(self, deg):
        return (0, deg, 0) if self.ax == 0 else (deg, 0, 0)


def faces(x0, y0, x1, y1):
    return {s: Face(s, x0, y0, x1, y1) for s in 'NSEW'}


def walls(x0, y0, x1, y1, h, brick_to=None):
    """A range: stone plinth, brick, a coping round a tin roof laid just under the collision top."""
    top = brick_to or h - .24
    box((x0 - .05, y0 - .05, -.1), (x1 + .05, y1 + .05, .5), STONE, .02, ('m', 3.))
    box((x0, y0, .5), (x1, y1, top), BRICK, 0, ('strip', 4., .5, BRICK_TOP))
    if brick_to:
        ring(x0 - .04, y0 - .04, x1 + .04, y1 + .04, top, top + .16, .3, STONE, .01)
        box((x0, y0, top + .16), (x1, y1, h - .14), BOARD, 0, ('strip', 2., top + .16, h - .14))
        ring(x0 - .1, y0 - .1, x1 + .1, y1 + .1, h - .14, h, .5, GALV, .01)
    else:
        ring(x0 - .07, y0 - .07, x1 + .07, y1 + .07, top, h, .42, STONE, .015)
    box((x0 + .3, y0 + .3, h - .3), (x1 - .3, y1 - .3, h - .03), TIN, 0, ('m', 2.))
    return faces(x0, y0, x1, y1)


def window(F, c, sill=1.0, w=1.0, h=1.5, kind=0):
    F.box(c - w / 2 - .14, c + w / 2 + .14, sill - .1, sill, 0, .1, STONE, .012, ('m', 3.))
    F.box(c - w / 2 - .22, c + w / 2 + .22, sill + h, sill + h + .25, 0, .035, STONE, .01, ('m', 3.))
    for s in (-1, 1):
        F.box(c + s * w / 2, c + s * (w / 2 - .05), sill, sill + h, 0, .045, JOIN, .006)
    F.card(c, sill + h / 2, w - .08, h, WINDOW, (kind * .25, 0, kind * .25 + .25, 1), .014)
    F.stain(4 + int(c) % 2, c - w / 2 - .02, sill - .5, .2, .8)


def leaf(F, c0, c1, z0, z1, v0=0., v1=1., d=.035):
    """One plank door leaf with its two strap hinges on the c0 side."""
    F.box(c0, c1, z0, z1, 0, d, JOIN, .004)
    F.card((c0 + c1) / 2, (z0 + z1) / 2, abs(c1 - c0) - .01, z1 - z0 - .01, PLANK, (0, v0, abs(c1 - c0) / 1.1, v1), d + .003)
    s = 1 if c1 > c0 else -1
    for z in (z0 + .22, z1 - .22):
        F.box(c0 + s * .02, c0 + s * min(.75, abs(c1 - c0) * .7), z - .03, z + .03, d, d + .016, IRON, .004)
        bolts([F.at(c0 + s * k, z, d + .014) for k in (.08, .3, .52)][:2 if abs(c1 - c0) < .8 else 3], .011, .012, F.n, IRON)
        F.stain(4, c0 + s * .2, z - .28, .14, .5)


def frame(F, c, w, h, mat=None, wd=.1, d=.07):
    mat = mat or JOIN
    for s in (-1, 1):
        F.box(c + s * w / 2, c + s * (w / 2 + wd), 0, h + wd, 0, d, mat, .008)
    F.box(c - w / 2 - wd, c + w / 2 + wd, h, h + wd, 0, d, mat, .008)
    F.box(c - w / 2 - wd - .15, c + w / 2 + wd + .15, h + wd, h + wd + .26, 0, .035, STONE, .01, ('m', 3.))


def door(F, c, w=1.0, h=2.05):
    frame(F, c, w, h)
    leaf(F, c - w / 2, c + w / 2, .03, h)
    F.box(c + w / 2 - .17, c + w / 2 - .07, 1.0, 1.1, .035, .075, IRON, .008)                   # the latch
    F.box(c - w / 2 - .12, c + w / 2 + .12, 0, .07, 0, .32, STONE, .012, ('m', 3.))             # a worn step


def stable(F, c, w=1.25):
    """A stable door: two leaves, the bolt on each, a kick board's worth of wear at the foot."""
    frame(F, c, w, 2.15)
    leaf(F, c - w / 2, c + w / 2, .03, 1.25, 0., .58)
    leaf(F, c - w / 2, c + w / 2, 1.27, 2.15, .58, 1.)
    for z in (.95, 1.7):
        F.box(c + w / 2 - .3, c + w / 2 + .04, z - .02, z + .02, .035, .06, IRON, .004)
        bolts([F.at(c + w / 2 - .22, z, .058)], .014, .03, F.n, IRON)
    F.box(c - w / 2 - .1, c + w / 2 + .1, 0, .05, 0, .2, STONE, .01, ('m', 3.))
    F.stain(8, c, .3, w, .6)


def barn_doors(F, c, w=4.4, h=4.0):
    """The barn's cart doors: two braced leaves on long straps under an oak lintel, barred and padlocked."""
    for s in (-1, 1):
        F.box(c + s * w / 2, c + s * (w / 2 + .22), 0, h, 0, .1, OAK, .015)
        F.box(c + s * (w / 2 + .02), c + s * (w / 2 + .36), 0, .5, .1, .36, STONE, .08, ('m', 3.))   # guard stones
        F.box(c + s * .01, c + s * w / 2, .05, h, 0, .05, JOIN, .004)
        F.card(c + s * w / 4, h / 2 + .02, w / 2 - .02, h - .06, PLANK, (0, 0, 2, 1), .053)
        for z in (.5, h / 2, h - .45):
            F.box(c + s * .12, c + s * (w / 2 - .02), z - .09, z + .09, .05, .085, JOIN, .006)       # ledges
            F.box(c + s * w / 2, c + s * (w / 2 - 1.3), z - .035, z + .035, .085, .1, IRON, .004)    # strap hinges
            bolts([F.at(c + s * (w / 2 - k), z, .098) for k in (.15, .6, 1.1)], .013, .014, F.n, IRON)
        for z0, z1 in ((.5, h / 2), (h / 2, h - .45)):
            mid = F.at(c + s * w / 4, (z0 + z1) / 2, .067)
            lean = degrees(atan2(z1 - z0 - .18, w / 2 - .3)) * (s if F.ax == 0 else -s) * (-F.n.y if F.ax == 0 else F.n.x)
            size = (hypot(w / 2 - .3, z1 - z0 - .18), .034, .15) if F.ax == 0 else (.034, hypot(w / 2 - .3, z1 - z0 - .18), .15)
            box_at(mid, size, JOIN, .006, rot=F.turn(lean))
    F.box(c - w / 2 - .5, c + w / 2 + .5, h, h + .34, 0, .14, OAK, .02)
    F.box(c - 1.3, c + 1.3, 1.32, 1.42, .085, .12, IRON, .006)                                       # the bar
    for s in (-1, 1):
        F.box(c + s * 1.15, c + s * 1.25, 1.27, 1.47, .085, .135, IRON, .006)
    F.box(c - .06, c + .06, 1.2, 1.33, .12, .16, BRASS, .012)
    F.stain(8, c, .35, w, .7)


def loft(F, c, z=4.5, w=1.6, h=1.75, top=H):
    """A hayloft hatch with its hoist: an oak beam out over the yard, a pulley and the rope left hanging."""
    F.box(c - w / 2 - .1, c + w / 2 + .1, z - .1, z + h + .1, 0, .05, OAK, .01)
    for s in (-1, 1):
        leaf(F, c + s * w / 2, c + s * .01, z, z + h, .2, 1., .06)
    F.box(c - w / 2 - .18, c + w / 2 + .18, z - .2, z - .1, 0, .16, OAK, .012)
    bz = min(z + h + .55, top - .45)
    F.box(c - .09, c + .09, bz, bz + .2, -.02, .95, OAK, .015)
    F.box(c - .05, c + .05, bz - .34, bz, .0, .07, OAK, .01)
    p = F.at(c, bz - .1, .8)
    rod(F.at(c - .04, bz - .12, .8), F.at(c + .04, bz - .12, .8), .1, IRON, 12)
    rod(p, p - Vector((0, 0, 2.6)), .012, ROPE, 6)
    rod(p - Vector((0, 0, 2.6)), p - Vector((0, 0, 2.78)), .02, IRON, 6)
    for k in range(5):
        q = F.at(c - .6 + .3 * k, z - .1, .1)
        rod(q, q + Vector((.03 * (k - 2), 0, -.28 - .05 * (k % 2))) + F.n * .05, .012, STRAW, 4)     # hay caught on the sill


def slider(F, c, w=4.6, h=3.9, ajar=0.):
    """A machine-shed door hung from a top rail, in corrugated iron on an angle frame; `ajar` slides it along."""
    s = 1 if F.ax == 1 else -1
    F.box(c - w / 2 - .3, c + w / 2 + .3, h, h + .3, 0, .06, STONE, .01, ('m', 3.))
    F.card(c, h / 2, w, h, DARK, off=.008)
    c2 = c + ajar * s
    F.box(c2 - w / 2 - .05, c2 + w / 2 + .05, .06, h + .02, .07, .12, TIN, 0, ('strip', 2., 0., h))
    for a, b in ((c2 - w / 2 - .05, c2 - w / 2 + .02), (c2 + w / 2 - .02, c2 + w / 2 + .05), (c2 - .04, c2 + .04)):
        F.box(a, b, .06, h + .02, .12, .15, IRON, .004)
    for z in (.06, h * .5, h - .05):
        F.box(c2 - w / 2, c2 + w / 2, z, z + .07, .12, .15, IRON, .004)
    F.box(c - w / 2 - .4, c + w * 1.5 * s + (.4 * s), h + .12, h + .2, .05, .16, IRON, .006)        # the rail
    for k in np.arange(-w / 2, w * 1.5 + .1, 1.15):
        F.box(c + k * s - .04, c + k * s + .04, h + .2, h + .34, 0, .12, GALV, .004)
    for k in (-w / 2 + .5, w / 2 - .5):
        F.box(c2 + k - .03, c2 + k + .03, h, h + .16, .09, .13, GALV, .003)
        rod(F.at(c2 + k, h + .13, .07), F.at(c2 + k, h + .13, .15), .06, IRON, 10)
    F.box(c2 + w / 2 * s - .1 * s, c2 + w / 2 * s - .16 * s, 1.0, 1.3, .15, .19, IRON, .01)          # the pull
    F.stain(4, c2 - 1.2, .5, .5, 1.0)
    F.stain(5, c2 + 1.4, .45, .4, .9)


def tie(F, c, z):
    """A wall tie's cross plate: the range is old enough to have needed them."""
    for a in (45, -45):
        size = (.55, .014, .07) if F.ax == 0 else (.014, .55, .07)
        box_at(F.at(c, z, .008), size, IRON, .003, rot=F.turn(a))
    bolts([F.at(c, z, .012)], .03, .03, F.n, IRON)
    F.stain(5, c, z - .5, .3, .9)


def slit(F, c, z=2.3, h=.7):
    F.card(c, z, .11, h, DARK, off=.006)
    F.box(c - .2, c + .2, z + h / 2, z + h / 2 + .1, 0, .025, STONE, .006, ('m', 3.))


def lamp(F, c, z, down=1.2):
    bulkhead(F.at(c, z), F.n)
    conduit([F.at(c + .2, z, .02), F.at(c + 1.1, z, .02), F.at(c + 1.1, z - down, .02)])


def churn(x, y, lean=None):
    """A ten-gallon milk churn: 0.34 across, 0.62 tall. `lean` (degrees about z) lays it on its side."""
    parts = [((0, 0, 0), (0, 0, .44), .17, 14), ((0, 0, .44), (0, 0, .5), .135, 14), ((0, 0, .5), (0, 0, .58), .11, 12),
             ((0, 0, .58), (0, 0, .62), .135, 14)]
    for a, b, r, n in parts:
        if lean is None:
            rod((x + a[0], y + a[1], a[2]), (x + b[0], y + b[1], b[2]), r, GALV, n, .008)
        else:
            dx, dy = cos(radians(lean)), sin(radians(lean))
            rod((x + dx * a[2], y + dy * a[2], .17), (x + dx * b[2], y + dy * b[2], .17), r, GALV, n, .008)
    if lean is None:
        for s in (-1, 1):
            box_at((x + s * .15, y, .47), (.03, .09, .09), IRON, .01)


def apron(x0, y0, x1, y1):
    quad(((x0 + x1) / 2, (y0 + y1) / 2, .02), (0, 0, 1), (0, 1, 0), x1 - x0, y1 - y0, APRON, (x0 / 4, y0 / 4, x1 / 4, y1 / 4), 0)


# ------------------------------------------------------------------ the south range: farmhouse and dairy
def house():
    F = walls(0, 0, 52, 12, H)
    N, S, E = F['N'], F['S'], F['E']
    apron(12, 12, 52, 14.6)
    # the farmhouse, x 26..52: front door on the yard, two floors of sashes
    door(N, 40.)
    lamp(N, 40., 2.75, .5)
    N.sign('note', 40., 1.55, .22, .045)
    bolts([N.at(40., 1.67, .04)], .008, .012, N.n, BRASS)
    for k, x in enumerate((30., 34.5, 45.5, 49.5)):
        window(N, x, 1.0, kind=(2, 0, 2, 0)[k])
    for k, x in enumerate((30., 34.5, 40., 45.5, 49.5)):
        window(N, x, 4.1, h=1.4, kind=(0, 2, 0, 1, 2)[k])
    N.box(37.9, 38.9, 0, .45, .02, .38, OAK, .02)                                           # the bench by the door
    N.box(37.95, 38.0, 0, .42, .02, .36, IRON, .004)
    # the dairy, x 12..26: limewashed, a wide door, high lights, the churns nobody came for
    N.box(12.02, 26., .5, 3.0, 0, .012, LIME, 0, ('strip', 4., .5, 3.0))
    door(N, 19., 1.25)
    N.sign('dairy', 19., 2.62, .2, .04)
    lamp(N, 21.2, 2.7, .4)
    for x in (15., 23.4):
        window(N, x, 1.95, w=.9, h=.75, kind=3 if x < 16 else 0)
    N.box(16.72, 17.5, 1.0, 1.95, 0, .03, OAK, .008)
    N.sign('tally', 17.11, 1.475, .9, .032)
    for k in range(7):
        churn(20.35 + .4 * k + .03 * (k % 2), 12.36 + .05 * (k % 3))
    churn(22.2, 13.7, 200)
    churn(23.4, 14.1, 320)
    ground(9, 22.6, 13.6, 2.6, 1.6, turn=20)
    ground(3, 19., 13.2, 2.2, 1.8, turn=80)
    for x in (13., 26.3, 51.):
        downpipe(x, 12., 0., H - .3, (0, 1, 0))
    # the field side: the back door, the same sashes, tie plates along the dairy
    door(S, 38.)
    for k, x in enumerate((29.5, 33.5, 43., 47., 50.3)):
        window(S, x, 1.0, kind=(0, 3, 2, 0, 1)[k])
        window(S, x, 4.1, h=1.4, kind=(2, 0, 0, 2, 0)[k])
    for x in (4., 10., 16., 22.):
        window(S, x, 2.0, w=.9, h=.75, kind=(0, 1, 0, 3)[int(x) % 4])
        tie(S, x + 3., 4.4)
    for x in (.8, 26., 51.2):
        downpipe(x, 0., 0., H - .3, (0, -1, 0))
    for k, y in enumerate((3.2, 8.8)):
        window(E, y, 1.0, kind=k * 2)
        window(E, y, 4.1, h=1.4, kind=2 - k * 2)
    tie(E, 6., 3.4)
    for k, (x, y) in enumerate(((3.1, -.2), (14.6, -.25), (24.4, -.2), (41., -.22), (52.2, 5.5), (27.2, 12.2), (33., 12.2))):
        weed(x, y, .4 + .1 * (k % 3), k % 2)


# ------------------------------------------------------------------ the west range: stables under a hayloft
def stables():
    F = walls(0, 12, 12, 68, H)
    E, W = F['E'], F['W']
    apron(12, 14.6, 15.2, 56)
    quad((15.05, 35.3, .024), (0, 0, 1), (0, 1, 0), .16, 41.4, DARK, off=0)                 # the yard gutter
    for k in range(9):
        box((14.95, 16. + k * 4.8, .0), (15.15, 16.5 + k * 4.8, .034), IRON, .004)
    for k, y in enumerate((17., 25., 33., 41., 49.)):
        stable(E, y)
        E.sign(f'n{k + 1}', y, 2.62, .3)
        window(E, y + 4., 1.6, w=.8, h=.8, kind=(0, 3, 0, 1, 0)[k])
        slit(E, y + 1.6, 4.9)
        slit(E, y - 1.6, 4.9)
        rod(E.at(y - 1.0, 1.5, 0), E.at(y - 1.0, 1.5, .09), .012, IRON, 6)                  # a tie ring by each door
        rod(E.at(y - 1.0, 1.42, .09), E.at(y - 1.0, 1.42, .1), .06, IRON, 10)
    E.sign('stock', 17., 1.02, .15, .042)
    E.sign('turned', 17., .84, .15, .042)
    loft(E, 29., 4.3)
    lamp(E, 21., 2.9, .6)
    lamp(E, 45., 2.9, .6)
    # the yard tap and its bucket; a fork left against the wall
    rod(E.at(54.6, 0, .06), E.at(54.6, .75, .06), .016, GALV, 8)
    box_at(E.at(54.6, .75, .1), (.1, .05, .05), BRASS, .01)
    rod(E.at(54.6, 0, .32), E.at(54.6, .3, .32), .15, GALV, 12, .01)
    ground(3, 12.5, 54.6, 1.6, 1.4, turn=30)
    rod((12.42, 51.2, 0), (12.06, 51.3, 1.45), .016, OAK, 6)
    for s in (-.05, 0, .05):
        rod((12.42, 51.2 + s, 0), (12.35, 51.22 + s, .3), .006, IRON, 4)
    downpipe(12., 13.2, 0., H - .3, (1, 0, 0))
    downpipe(12., 55.2, 0., H - .3, (1, 0, 0))
    # the field side: a high light to each stall, ties, a muck door
    for k, y in enumerate(range(6, 68, 8)):
        window(W, float(y), 2.0, w=.9, h=.75, kind=(0, 0, 3, 0, 1, 0, 3, 0)[k])
        tie(W, y + 4., 4.5)
    door(W, 36., 1.25)
    for y in (.8, 34., 67.2):
        downpipe(0., y, 0., H - .3, (-1, 0, 0))
    for k, y in enumerate((3., 12.4, 20.6, 31., 44., 58., 65.)):
        weed(-.22, y, .4 + .12 * (k % 3), k % 2)
    N = F['N']
    window(N, 6., 4.1, h=1.4, kind=3)
    tie(N, 3., 3.3)
    tie(N, 9., 3.3)


# ------------------------------------------------------------------ the north range: the barn and its hayloft
def barn():
    F = walls(12, 56, 64, 68, HB, brick_to=4.2)
    S, N, E = F['S'], F['N'], F['E']
    apron(32, 51.5, 44, 56)
    barn_doors(S, 38.)
    barn_doors(N, 38.)
    lamp(S, 34.2, 4.0, 1.4)
    for x in (22., 54.):
        loft(S, x, 4.6, top=HB)
        loft(N, x + 4., 4.6, top=HB)
    door(S, 16.)
    for x in (26., 29., 47., 50., 58., 61.):
        slit(S, x)
        slit(N, x)
    for x in (19., 31.5, 44.5, 57.):
        tie(S, x, 3.5)
        tie(N, x + 1., 3.5)
    for x in (13., 63.):
        downpipe(x, 56., 0., HB - .3, (0, -1, 0), GALV)
        downpipe(x, 68., 0., HB - .3, (0, 1, 0), GALV)
    loft(E, 62., 4.6, top=HB)
    slit(E, 59.)
    slit(E, 65.)
    ground(6, 38., 53., 3.4, 6., turn=0)
    ground(6, 38., 71., 3.4, 6., turn=0)
    for k in range(9):                                                                      # straw trodden out of the doors
        rod((36.6 + .33 * k, 55.2 - .1 * (k % 3), .03), (36.9 + .33 * k, 55.5 - .15 * (k % 2), .035), .012, STRAW, 4)
    for k, (x, y) in enumerate(((20.5, 68.2), (30.2, 68.25), (47., 68.2), (60.3, 68.2), (64.2, 60.), (27.5, 55.8), (52.5, 55.8))):
        weed(x, y, .42 + .1 * (k % 3), k % 2)


# ------------------------------------------------------------------ the east range: the machine shed
def shed():
    F = walls(68, 0, 80, 50, H)
    W, E, S, N = F['W'], F['E'], F['S'], F['N']
    apron(64.6, 0, 68, 50)
    slider(W, 9.)
    slider(W, 21., ajar=.55)
    slider(W, 33.)
    door(W, 43.5)
    window(W, 47., 1.2, kind=1)
    lamp(W, 15., 4.5, .8)
    lamp(W, 27., 4.5, .8)
    for k, (x, y, t) in enumerate(((66.4, 9.5, 20), (66.7, 20.2, 110), (66., 33.4, 200), (65.6, 22.5, 60))):
        ground(k % 3, x, y, 1.5, 1.3, turn=t)
    for y in (9., 21., 33.):
        ground(6, 65.9, y, 3.2, 4.2, turn=90)
    for y in (6., 14., 22., 30., 38., 46.):
        window(E, y, 2.7, w=1.4, h=.9, kind=(0, 3, 0, 0, 1, 0)[int(y) // 8])
        tie(E, y + 4., 4.9) if y < 44 else None
    for y in (.8, 25., 49.2):
        downpipe(80., y, 0., H - .3, (1, 0, 0))
        downpipe(68., y, 0., H - .3, (-1, 0, 0)) if y != 25. else None
    window(S, 74., 4.1, h=1.4, kind=3)
    tie(S, 71., 3.3)
    tie(S, 77., 3.3)
    door(N, 71.5)
    window(N, 76., 1.2, kind=0)
    for k, (x, y) in enumerate(((80.2, 4.), (80.25, 17.5), (80.2, 31.), (80.2, 44.), (73., -.2), (78.4, 50.2))):
        weed(x, y, .42 + .1 * (k % 3), k % 2)


# ------------------------------------------------------------------ the silo
def tube(cx, cy, r, z0, z1, mat, sides=32, tu=14., tv=3., r2=None):
    """An upright drum whose side is unwrapped round the axis (u = turns x tu, v = height / tv)."""
    o = bc.cylinder(mat.name, r, z1 - z0, (cx, cy, (z0 + z1) / 2), verts=sides, mat=mat, smooth=40, radius2=r2)
    me = o.data
    layer = me.uv_layers.get('UVMap') or me.uv_layers.new(name='UVMap')
    for p in me.polygons:
        ca = atan2(p.center.y, p.center.x)
        for li in p.loop_indices:
            co = me.vertices[me.loops[li].vertex_index].co
            if abs(p.normal.z) > .9:
                layer.data[li].uv = (co.x / 2, co.y / 2)
                continue
            a = atan2(co.y, co.x)
            a += 2 * pi if ca - a > pi else (-2 * pi if a - ca > pi else 0)
            layer.data[li].uv = (a / (2 * pi) * tu, (co.z + (z1 - z0) / 2) / tv)
    return o


def silo():
    cx, cy, r, top = 92., 50., 4.5, 15.5
    tube(cx, cy, r + .12, -.1, .35, STONE, tu=9., tv=3.)                                    # the ring footing
    tube(cx, cy, r, .35, top, STAVE)
    for k in range(20):
        z = .35 + .75 * (k + 1) - .04
        if z < top - .1:
            tube(cx, cy, r + .018, z, z + .07, IRON, tu=1., tv=1.)
            a = radians(40 + 97 * k)
            box_at((cx + (r + .05) * cos(a), cy + (r + .05) * sin(a), z + .035), (.14, .14, .11), IRON, .01, rot=(0, 0, degrees(a)))
    tube(cx, cy, r + .14, top, top + .1, GALV, tu=1., tv=1.)
    tube(cx, cy, r + .1, top + .1, top + 2.5, TIN, tu=14., tv=2.6, r2=.35)                 # the tin cone
    rod((cx, cy, top + 2.45), (cx, cy, top + 2.75), .12, GALV, 10, .02)
    for k in range(16):
        a = radians(k * 22.5 + 11)
        rod((cx + (r + .1) * cos(a), cy + (r + .1) * sin(a), top + .12), (cx + .37 * cos(a), cy + .37 * sin(a), top + 2.5), .022, GALV, 4)
    # the ladder up the yard side, standing off the staves
    lx = cx - r - .2
    for s in (-.21, .21):
        rod((lx, cy + s, .5), (lx, cy + s, top + .9), .022, IRON, 6)
    for z in np.arange(.8, top + .8, .3):
        rod((lx, cy - .21, z), (lx, cy + .21, z), .013, IRON, 5)
    for z in np.arange(1.2, top, 2.4):
        for s in (-.21, .21):
            rod((lx, cy + s, z), (cx - r + .02, cy + s, z), .014, IRON, 5)
    for z in np.arange(3.4, top + .9, 1.6):                                                 # the safety hoops
        pts = [(lx - .7 * cos(radians(a)), cy + .36 * sin(radians(a)), z) for a in range(-90, 91, 30)]
        for a, b in zip(pts, pts[1:]):
            rod(a, b, .012, IRON, 4)
    for s in (-.36, 0., .36):
        rod((lx - (.7 if s == 0 else 0), cy + s, 3.4), (lx - (.7 if s == 0 else 0), cy + s, top + .6), .01, IRON, 4)
    # the unloading chute down the south side and the blower pipe up the north
    box((cx - .45, cy - r - .34, 1.9), (cx + .45, cy - r + .1, top - .4), TIN, .01, ('m', 2.))
    box((cx - .5, cy - r - .38, 1.75), (cx + .5, cy - r + .1, 1.9), IRON, .01)
    for z in np.arange(2.6, top - .6, 2.2):
        box((cx - .48, cy - r - .36, z), (cx + .48, cy - r - .3, z + .05), IRON, .004)
    stain(4, (cx, cy - r - .345, 1.2), (0, -1, 0), .6, 1.4)
    ground(9, cx, cy - r - 1.3, 2.6, 2.2)
    px, py = cx + .4, cy + r + .16
    rod((px, py, .9), (px, py, top + .2), .11, GALV, 10)
    run([(px, py, top + .2), (px, py, top + .9), (px - .1, py - .6, top + 1.25), (px - .2, cy + r - 1.4, top + 1.35)], .11, GALV)
    run([(px, py, .9), (px, py, .55), (px, py + .5, .45), (px, py + 1.1, .45)], .11, GALV)
    for z in np.arange(2., top, 3.):
        box_at((px, py - .05, z), (.3, .12, .05), IRON, .004)
    for k, a in enumerate((20, 95, 160, 250, 310)):
        weed(cx + (r + .3) * cos(radians(a)), cy + (r + .3) * sin(radians(a)), .45 + .1 * (k % 3), k % 2)


def yard():
    """What the yard's traffic left on the dirt: wheel paths from the lane to the barn and the shed."""
    for x, y, w, h, t in ((60., 8., 3.2, 14., 0), (58.5, 22., 3.2, 14., 14), (54., 34., 3.2, 14., 28), (46.5, 44., 3.2, 14., 40),
                          (41., 50., 3.2, 8., 20), (62., 30., 3.2, 12., -20), (60., 44., 3.2, 12., 8)):
        ground(6, x, y, w, h, turn=t)
    for k in range(14):                                                                     # straw blown into the stable gutter
        x, y = 15.3 + .5 * rng.random(), 18. + 36 * rng.random()
        rod((x, y, .03), (x + .3 * rng.random() - .15, y + .3, .034), .01, STRAW, 4)


house()
yard()
stables()
barn()
shed()
silo()

finish('Farm', ORIGIN, ROOT / 'game/assets/maps/extraction/kit/farm.glb', HERE / 'farm.blend',
       flat_cards=('Plank door', 'Window', 'Dark inside', 'Yard slab', 'Limewash'))
