"""Shared helpers for Landfall Valley's site art scripts (sites/<site>/<site>.py): painted texture sheets packed
into the GLB, a cut-out sign sheet and a soft stain sheet, box/rod/card geometry with UVs, contact shading and the
GLB export. A site script calls start() first, then `from site_kit import *`.

Measurements are metres in the map's design frame, written relative to the site's own origin; glTF export does the
one axis conversion.
"""
from pathlib import Path
from math import sin, cos, pi, tau, radians, degrees, atan2, hypot
import sys
import bpy
import numpy as np
from mathutils import Vector, Matrix
from PIL import Image, ImageDraw, ImageFont, ImageFilter

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / 'tools'))
import blender_common as bc

scene = None
rng = None
PREFIX = ''
UVS = []                            # (object, spec) for the UV pass
SIGN = STAIN = None                 # the cut-out sign sheet and the soft stain sheet, once made
IRON = GALV = RUBBER = WHITE = OXIDE = LENS = BRASS = SRED = None


def start(seed, prefix):
    """A fresh scene, the site's random numbers and material prefix, and the flat paints every site shares."""
    global scene, rng, PREFIX, IRON, GALV, RUBBER, WHITE, OXIDE, LENS, BRASS, SRED
    scene = bc.reset_scene()
    bpy.context.preferences.filepaths.save_version = 0
    rng = np.random.default_rng(seed)
    PREFIX = prefix
    IRON = flat('Dark iron', (.045, .052, .06), .42, .6)
    GALV = flat('Galvanised', (.30, .31, .31), .38, .7)
    RUBBER = flat('Rubber', (.016, .016, .018), .85)
    SRED = flat('Faded red', (.42, .075, .05), .55, .1)
    WHITE = flat('Chalk white', (.74, .71, .62), .6)
    OXIDE = flat('Oxide', (.25, .10, .04), .75, .3)
    LENS = flat('Dead lens', (.03, .04, .045), .2, .0)
    BRASS = flat('Brass', (.45, .30, .09), .35, .9)


def clamp(a):
    return np.clip(a, 0, 1)


def noise(shape, nx, ny):
    """Tileable value noise, nx by ny cells over the sheet."""
    h, w = shape
    g = rng.random((ny, nx), dtype='f')
    def axis(cells, size):
        t = np.arange(size, dtype='f') * (cells / size)
        i = t.astype('i')
        f = t - i
        return i % cells, (i + 1) % cells, f * f * (3 - 2 * f)
    i0, i1, f = axis(ny, h)
    p = g[i0] + (g[i1] - g[i0]) * f[:, None]
    i0, i1, f = axis(nx, w)
    return (p[:, i0] + (p[:, i1] - p[:, i0]) * f).copy(order='C')


def cloud(shape, nx, ny, octaves=3):
    out = np.zeros(shape, 'f')
    amp, tot = 1.0, 0.0
    for k in range(octaves):
        out += amp * noise(shape, nx << k, ny << k)
        tot += amp
        amp *= .5
    return out / tot


def steps(t, n=5, mix=.55):
    """Painted tone steps: part of the variation snaps to a few values."""
    return t + (np.round(t * n) / n - t) * mix


def grid(w, h):
    """u right 0..1, v up 0..1 (row 0 of the array is v = 0, as Blender stores images)."""
    v, u = np.mgrid[0:h, 0:w].astype('f')
    return (u + .5) / w, (v + .5) / h


def paint(rgb, mask, target):
    for k in range(3):
        rgb[:, :, k] += (target[k] - rgb[:, :, k]) * mask


def image(name, arr, srgb):
    h, w = arr.shape[:2]
    alpha = arr.shape[2] == 4
    im = bpy.data.images.new(name, w, h, alpha=alpha)
    if not srgb:
        im.colorspace_settings.name = 'Non-Color'
    px = arr if alpha else np.dstack((arr, np.ones((h, w), 'f')))
    im.pixels.foreach_set(clamp(px).astype('f').ravel())
    im.pack()
    return im


def pbr(name, albedo, relief=None, rough=.7, metallic=0., bump=1.0):
    """Colour, tangent normals and packed roughness/metallic, all inside the GLB."""
    mat = bc.material(PREFIX + '_' + name, (1, 1, 1), .7)
    nt = mat.node_tree
    bs = bc._principled(mat)
    h, w = albedo.shape[:2]
    def tex(slot, arr, srgb=False):
        n = nt.nodes.new('ShaderNodeTexImage')
        n.image = image(f'{PREFIX.lower()}_{name.lower()}_{slot}', arr, srgb)
        return n
    col = tex('colour', albedo, True)
    nt.links.new(col.outputs[0], bs.inputs['Base Color'])
    if albedo.shape[2] == 4:
        nt.links.new(col.outputs[1], bs.inputs['Alpha'])
    if relief is None:
        bs.inputs['Roughness'].default_value = float(np.mean(rough))
        bs.inputs['Metallic'].default_value = float(np.mean(metallic))
        return mat
    dy, dx = np.gradient(relief * bump * w / 1024)
    norm = np.dstack((-dx * 6, -dy * 6, np.ones_like(dx)))
    norm /= np.linalg.norm(norm, axis=-1, keepdims=True)
    nm = nt.nodes.new('ShaderNodeNormalMap')
    nt.links.new(tex('normal', .5 + .5 * norm).outputs[0], nm.inputs['Color'])
    nt.links.new(nm.outputs[0], bs.inputs['Normal'])
    sep = nt.nodes.new('ShaderNodeSeparateColor')
    packed = np.dstack((np.ones((h, w), 'f'), np.broadcast_to(rough, (h, w)), np.broadcast_to(metallic, (h, w))))
    nt.links.new(tex('surface', packed).outputs[0], sep.inputs[0])
    nt.links.new(sep.outputs[1], bs.inputs['Roughness'])
    nt.links.new(sep.outputs[2], bs.inputs['Metallic'])
    return mat


def flat(name, rgb, rough=.6, metal=0.):
    return bc.material(PREFIX + '_' + name, rgb, rough, metal)



# ------------------------------------------------------------------ painted sheets
CREAM = np.array([.83, .79, .68], 'f')        # sRGB values: faded cream enamel and render
ORANGE = np.array([.86, .47, .17], 'f')       # the station's one accent
CONC = np.array([.69, .64, .56], 'f')         # warm concrete
RUST = np.array([.46, .24, .12], 'f')
GRIME = np.array([.30, .28, .25], 'f')
PRIMER = np.array([.36, .33, .31], 'f')


def streaks(u, v, count, top, length, width):
    """Rain streaks that start at v = top and run down, each from a point where water gathers."""
    out = np.zeros_like(u)
    for k in range(count):
        x = rng.random()
        l = length * (.4 + .6 * rng.random())
        wd = width * (.5 + rng.random())
        du = np.minimum(abs(u - x), 1 - abs(u - x))
        run = clamp((top - v) / l)
        out = np.maximum(out, np.exp(-(du / wd) ** 2) * (1 - run) * (v < top) * (.5 + .5 * rng.random()))
    return out



def wall_sheet():
    """Rendered wall, u = 4 m, v = plinth top to band (3.45 m). Dirt climbs from the foot, water runs from the top."""
    w, h = 1024, 512
    u, v = grid(w, h)
    tone = steps(.5 + .5 * (cloud((h, w), 3, 2) - .5), 6)
    brush = noise((h, w), 6, 90)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = CREAM * (.93 + .09 * tone[:, :, None]) + .012 * (brush[:, :, None] - .5)
    relief = .04 * brush
    joint = (np.minimum(u % .5, .5 - u % .5) < .0022) | (abs(v - .52) < .004)     # 2 m panels, one horizontal joint
    paint(rgb, joint * .55, GRIME)
    relief -= joint * .6
    ragged = .10 + .07 * cloud((h, w), 9, 2)
    foot = clamp((ragged - v) / .09)
    paint(rgb, foot * .5, GRIME * 1.15)
    splash = clamp((.03 + .02 * noise((h, w), 30, 2) - v) / .02)
    paint(rgb, splash * .45, (.33, .29, .22))
    run = streaks(u, v, 7, 1.0, .55, .012)
    paint(rgb, run * .32, GRIME)
    # paint let go where the render stayed wet: low on the wall and under the panel joints
    chips = (cloud((h, w), 40, 20, 2) > .72 + .4 * clamp(v / .3)) & (v > .02)
    paint(rgb, chips * .85, PRIMER * 1.5)
    relief -= chips * .35
    rough = .78 - .16 * foot + .05 * chips
    return pbr('Render', rgb, relief, rough, 0.)



def concrete_sheet(name, joints):
    """Warm concrete, 4 m (slab, with its sawn joint at the edge) or 3 m (cast blocks and plinths)."""
    w = h = 1024
    u, v = grid(w, h)
    tone = steps(cloud((h, w), 3, 3), 6, .4)
    grit = noise((h, w), 180, 180)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = CONC * (.9 + .14 * tone[:, :, None]) + .02 * (grit[:, :, None] - .5)
    paint(rgb, clamp(cloud((h, w), 5, 5, 2) - .58) * 1.4, (.6, .52, .42))                # old damp, long dried
    relief = .04 * grit + .08 * cloud((h, w), 12, 12, 2)
    rough = .84 - .06 * tone
    if joints:
        d = np.minimum(np.minimum(u, 1 - u), np.minimum(v, 1 - v))
        cut = d < .0035
        paint(rgb, cut * .8, (.16, .15, .14))
        paint(rgb, clamp(1 - d / .03) * .22 * (.5 + noise((h, w), 20, 20)), GRIME)       # dirt gathers along the joint
        relief -= cut * 1.2
    return pbr(name, rgb, relief, rough, 0.)



def sheet_cladding():
    """Ribbed steel sheet, u = 2 m (a rib every 250 mm), v = plinth to band. Pale blue-grey enamel."""
    w, h = 1024, 512
    u, v = grid(w, h)
    rib = (u * 8) % 1
    profile = clamp(1 - abs(rib - .5) / .16)                      # raised trapezoid rib
    tone = steps(cloud((h, w), 3, 2), 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.62, .70, .71], 'f') * (.9 + .12 * tone[:, :, None])
    rgb *= (.93 + .07 * profile)[:, :, None]
    lap = np.minimum(u % .5, .5 - u % .5) < .003
    paint(rgb, lap * .5, GRIME)
    foot = clamp((.09 + .05 * cloud((h, w), 12, 1) - v) / .07)
    paint(rgb, foot * .75, RUST * .9)                              # the cut edge rusts first
    paint(rgb, clamp((.2 - v) / .2) * .25, GRIME)
    run = streaks(u, v, 9, 1.0, .5, .008)
    paint(rgb, run * .3, GRIME)
    bolt = ((abs(rib - .5) < .05) & ((abs(v - .25) < .006) | (abs(v - .75) < .006)))
    paint(rgb, bolt * .9, (.35, .34, .33))
    halo = np.exp(-((rib - .5) / .09) ** 2) * (np.exp(-((v - .235) / .02) ** 2) * (v < .25) + np.exp(-((v - .735) / .02) ** 2) * (v < .75))
    paint(rgb, halo * .45, RUST)                                   # under each fixing
    relief = profile * 1.6 + bolt * .6 - lap * .5
    rough = .52 + .3 * foot + .15 * halo
    return pbr('Sheet', rgb, relief, rough, .25 - .2 * foot, bump=1.6)



def roof_sheet():
    """Bitumen felt, 5 m: lapped rolls, patched once, silt where puddles dried."""
    w = h = 1024
    u, v = grid(w, h)
    tone = steps(cloud((h, w), 3, 3), 5)
    grit = noise((h, w), 220, 220)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.43, .42, .40], 'f') * (.84 + .26 * tone[:, :, None]) + .03 * (grit[:, :, None] - .5)
    lap = (u * 5) % 1 < .014
    paint(rgb, lap * .8, (.16, .16, .16))
    paint(rgb, (((u * 5) % 1 > .014) & ((u * 5) % 1 < .07)) * .25, (.56, .54, .5))          # the lap catches the light
    silt = clamp(cloud((h, w), 4, 4, 2) - .6) * 2.2
    paint(rgb, silt * .5, (.55, .5, .42))
    return pbr('Roof felt', rgb, .2 * grit + lap * .8, .9 - .1 * silt, 0.)



# ------------------------------------------------------------------ brick, timber and tin for the valley's old buildings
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


def board_sheet(colour=(.50, .46, .41)):
    """Weatherboard, u = 2 m (ten upright boards), v = the wall's height. Silvered timber by default, nail rust, algae."""
    w, h = 512, 1024
    u, v = grid(w, h)
    k = np.floor(u * 10).astype('i') % 10
    fx = (u * 10) % 1
    t = rng.random(10, dtype='f')[k]
    grain = noise((h, w), 90, 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array(colour, 'f') * (.8 + .3 * t[:, :, None]) * (.92 + .12 * grain[:, :, None])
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


def plank_sheet(colour):
    """A ledged plank door, v = its height: six planks in the site's paint, rot at the foot, worn at the latch."""
    w, h = 256, 512
    u, v = grid(w, h)
    k = np.floor(u * 6).astype('i') % 6
    fx = (u * 6) % 1
    t = rng.random(6, dtype='f')[k]
    grain = noise((h, w), 50, 4)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = colour * (.84 + .22 * t[:, :, None]) * (.94 + .1 * grain[:, :, None])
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


def window_sheet(colour):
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
    paint(rgb, (frame | bars) * 1., colour * .96)
    peel = (cloud((h, w), 40, 14, 2) > .7) & (frame | bars)
    paint(rgb, peel * .7, (.56, .52, .45))
    solid = (frame | bars).astype('f')
    return pbr('Window', rgb, solid * 1.2, .14 + .5 * solid + .2 * dust, 0.)



# ------------------------------------------------------------------ wall faces and what hangs on them
FIT = {}            # the site's own 'stone', 'join' (joinery paint), 'window', 'plank' and 'dark' (an unlit inside) materials, set by fittings()


def fittings(stone, join, window, plank, dark):
    FIT.update(stone=stone, join=join, window=window, plank=plank, dark=dark)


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


def window(F, c, sill=1.0, w=1.0, h=1.5, kind=0):
    F.box(c - w / 2 - .14, c + w / 2 + .14, sill - .1, sill, 0, .1, FIT['stone'], .012, ('m', 3.))
    F.box(c - w / 2 - .22, c + w / 2 + .22, sill + h, sill + h + .25, 0, .035, FIT['stone'], .01, ('m', 3.))
    for s in (-1, 1):
        F.box(c + s * w / 2, c + s * (w / 2 - .05), sill, sill + h, 0, .045, FIT['join'], .006)
    F.card(c, sill + h / 2, w - .08, h, FIT['window'], (kind * .25, 0, kind * .25 + .25, 1), .014)
    F.stain(4 + int(c) % 2, c - w / 2 - .02, sill - .5, .2, .8)


def leaf(F, c0, c1, z0, z1, v0=0., v1=1., d=.035):
    """One plank door leaf with its two strap hinges on the c0 side."""
    F.box(c0, c1, z0, z1, 0, d, FIT['join'], .004)
    F.card((c0 + c1) / 2, (z0 + z1) / 2, abs(c1 - c0) - .01, z1 - z0 - .01, FIT['plank'], (0, v0, abs(c1 - c0) / 1.1, v1), d + .003)
    s = 1 if c1 > c0 else -1
    for z in (z0 + .22, z1 - .22):
        F.box(c0 + s * .02, c0 + s * min(.75, abs(c1 - c0) * .7), z - .03, z + .03, d, d + .016, IRON, .004)
        bolts([F.at(c0 + s * k, z, d + .014) for k in (.08, .3, .52)][:2 if abs(c1 - c0) < .8 else 3], .011, .012, F.n, IRON)
        F.stain(4, c0 + s * .2, z - .28, .14, .5)


def frame(F, c, w, h, mat=None, wd=.1, d=.07):
    mat = mat or FIT['join']
    for s in (-1, 1):
        F.box(c + s * w / 2, c + s * (w / 2 + wd), 0, h + wd, 0, d, mat, .008)
    F.box(c - w / 2 - wd, c + w / 2 + wd, h, h + wd, 0, d, mat, .008)
    F.box(c - w / 2 - wd - .15, c + w / 2 + wd + .15, h + wd, h + wd + .26, 0, .035, FIT['stone'], .01, ('m', 3.))


def door(F, c, w=1.0, h=2.05):
    frame(F, c, w, h)
    leaf(F, c - w / 2, c + w / 2, .03, h)
    F.box(c + w / 2 - .17, c + w / 2 - .07, 1.0, 1.1, .035, .075, IRON, .008)                   # the latch
    F.box(c - w / 2 - .12, c + w / 2 + .12, 0, .07, 0, .32, FIT['stone'], .012, ('m', 3.))             # a worn step


def tie(F, c, z):
    """A wall tie's cross plate: the range is old enough to have needed them."""
    for a in (45, -45):
        size = (.55, .014, .07) if F.ax == 0 else (.014, .55, .07)
        box_at(F.at(c, z, .008), size, IRON, .003, rot=F.turn(a))
    bolts([F.at(c, z, .012)], .03, .03, F.n, IRON)
    F.stain(5, c, z - .5, .3, .9)


def slit(F, c, z=2.3, h=.7):
    F.card(c, z, .11, h, FIT['dark'], off=.006)
    F.box(c - .2, c + .2, z + h / 2, z + h / 2 + .1, 0, .025, FIT['stone'], .006, ('m', 3.))


def lamp(F, c, z, down=1.2):
    bulkhead(F.at(c, z), F.n)
    conduit([F.at(c + .2, z, .02), F.at(c + 1.1, z, .02), F.at(c + 1.1, z - down, .02)])


# ------------------------------------------------------------------ signs (cut-out) and stains (soft)
def font(px, bold=True):
    for p in ('/usr/share/fonts/opentype/inter/Inter-ExtraBold.otf', '/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',
              'C:/Windows/Fonts/arialbd.ttf', '/System/Library/Fonts/Supplemental/Arial Bold.ttf'):
        if Path(p).exists():
            return ImageFont.truetype(p, px)
    return ImageFont.load_default()


SIGN_W, SIGN_H = 2048, 2048
SIGNS = {}          # name -> (u0, v0, u1, v1)
_sheet = Image.new('RGBA', (SIGN_W, SIGN_H), (0, 0, 0, 0))
_cursor = [8, 8, 0]


def cell(name, w, h):
    """Reserve a w x h pixel cell on the sign sheet; returns an image to draw on."""
    if _cursor[0] + w + 8 > SIGN_W:
        _cursor[0], _cursor[1], _cursor[2] = 8, _cursor[1] + _cursor[2] + 8, 0
    x, y = _cursor[0], _cursor[1]
    assert y + h < SIGN_H, name
    _cursor[0] += w + 8
    _cursor[2] = max(_cursor[2], h)
    SIGNS[name] = (x / SIGN_W, 1 - (y + h) / SIGN_H, (x + w) / SIGN_W, 1 - y / SIGN_H)
    return Image.new('RGBA', (w, h), (0, 0, 0, 0)), (x, y)


def put(im, at, wear=0., seed=0, grime=0.):
    """Paste a cell. `wear` flakes the paint away in patches (alpha), `grime` dulls it."""
    a = np.asarray(im).astype('f') / 255
    h, w = a.shape[:2]
    r = np.random.default_rng(seed + 11)
    def n(nx, ny):
        g = r.random((ny + 1, nx + 1), dtype='f')
        yy = np.linspace(0, ny - 1e-3, h); xx = np.linspace(0, nx - 1e-3, w)
        yi, xi = yy.astype('i'), xx.astype('i'); fy, fx = (yy - yi)[:, None], (xx - xi)[None, :]
        return (g[yi][:, xi] * (1 - fy) * (1 - fx) + g[yi + 1][:, xi] * fy * (1 - fx) + g[yi][:, xi + 1] * (1 - fy) * fx + g[yi + 1][:, xi + 1] * fy * fx)
    if wear:
        flake = .6 * n(max(2, w // 40), max(2, h // 40)) + .4 * n(max(2, w // 9), max(2, h // 9))
        a[:, :, 3] *= flake > wear
    if grime:
        g = n(max(2, w // 60), max(2, h // 60))[:, :, None]
        a[:, :, :3] = a[:, :, :3] * (1 - grime * g) + np.array([.4, .37, .32], 'f') * grime * g
    _sheet.paste(Image.fromarray((a * 255).astype('u1'), 'RGBA'), at)


def lettering(name, text, px, colour, wear, seed, tracking=0):
    f = font(px)
    wd = int(sum(f.getlength(c) + tracking for c in text)) + 16
    im, at = cell(name, wd, int(px * 1.25))
    d = ImageDraw.Draw(im)
    x = 8
    for c in text:
        d.text((x, int(px * .02)), c, font=f, fill=colour)
        x += f.getlength(c) + tracking
    put(im, at, wear, seed)
    return wd / (px * 1.25)        # aspect, for sizing the quad


def board(name, w, h, bg, lines, wear=.18, seed=0, border=None, grime=.5):
    im, at = cell(name, w, h)
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((0, 0, w - 1, h - 1), radius=max(4, h // 24), fill=bg)
    if border:
        d.rounded_rectangle((6, 6, w - 7, h - 7), radius=max(4, h // 28), outline=border, width=max(3, h // 40))
    for (text, px, colour, y) in lines:
        f = font(px)
        d.text(((w - f.getlength(text)) / 2, y), text, font=f, fill=colour)
    put(im, at, wear * .0, seed, grime)
    return im, at



def weeds(seed=77):
    """Two cells of painted blades for weed(): joints and wall feet."""
    r = np.random.default_rng(seed)
    for k in range(2):
        im, at = cell(f'weed{k}', 256, 256)
        d = ImageDraw.Draw(im)
        for b in range(22):
            x0 = 128 + r.normal(0, 34)
            lean = r.normal(0, 46)
            ht = r.uniform(110, 236)
            g = r.uniform(.75, 1.15)
            col = (int(96 * g), int(128 * g), int(58 * g), 255) if b % 5 else (int(150 * g), int(140 * g), int(70 * g), 255)
            d.polygon(((x0 - 7, 256), (x0 + 7, 256), (x0 + lean + 2, 256 - ht)), fill=col)
        put(im, at, 0, 70 + k)



def finish_signs():
    """Pack the sign sheet into its cut-out material (SIGN). Call after the last cell()."""
    global SIGN
    arr = np.asarray(_sheet).astype('f')[::-1] / 255
    # bleed colour under the cut edge so mips do not pull in black
    rgb = Image.fromarray((arr[:, :, :3] * 255).astype('u1'))
    soft = np.asarray(rgb.filter(ImageFilter.GaussianBlur(3))).astype('f') / 255
    cover = np.asarray(Image.fromarray((arr[:, :, 3] * 255).astype('u1')).filter(ImageFilter.GaussianBlur(3))).astype('f')[:, :, None] / 255
    arr[:, :, :3] = np.where(arr[:, :, 3:] > .5, arr[:, :, :3], soft / np.maximum(cover, .02))
    mat = pbr('Signs', arr, None, .62, 0.)
    SIGN = mat
    return mat




def stain_sheet():
    """Soft marks, 4 x 4 cells: 0-2 oil, 3 damp, 4-5 rust runs, 6 wheel path, 7 soot, 8 tyre scuff, 9 puddle silt."""
    global STAIN
    n, c = 4, 256
    arr = np.zeros((n * c, n * c, 4), 'f')
    v, u = np.mgrid[0:c, 0:c].astype('f') / c
    def blob(seed, lobes, r0):
        r = np.random.default_rng(seed)
        a = np.arctan2(v - .5, u - .5)
        rad = r0 + sum(r.uniform(.01, .05) * np.sin(a * k + r.uniform(0, tau)) for k in range(2, 2 + lobes))
        return clamp((rad - np.hypot(u - .5, v - .5)) / .07)
    def nz(seed, k):
        r = np.random.default_rng(seed); g = r.random((k + 1, k + 1), dtype='f')
        yi = (v * k).astype('i').clip(0, k - 1); xi = (u * k).astype('i').clip(0, k - 1); fy = v * k - yi; fx = u * k - xi
        return g[yi, xi] * (1 - fy) * (1 - fx) + g[yi + 1, xi] * fy * (1 - fx) + g[yi, xi + 1] * (1 - fy) * fx + g[yi + 1, xi + 1] * fy * fx
    cells = []
    for k in range(3):                                                             # oil: a dark core in a wide faint ring
        m = blob(k, 5, .30) * .34 + blob(k + 9, 4, .16) * .5
        cells.append(((.07, .065, .06), m))
    cells.append(((.2, .19, .18), blob(5, 6, .36) * .42 * (.6 + .4 * nz(5, 6))))    # damp
    for k in range(2):                                                             # rust run: from a fixing at the top, down
        run = np.exp(-((u - .5 + .03 * np.sin(v * 9 + k)) / (.04 + .07 * v)) ** 2) * clamp(v * 1.15) ** 1.4 * (.55 + .45 * nz(20 + k, 9))
        cells.append(((.42, .2, .09), run * .75))
    path = np.exp(-((u - .5) / .26) ** 4) * (.35 + .65 * nz(30, 5)) * clamp(np.minimum(v, 1 - v) / .12)
    cells.append(((.16, .15, .14), path * .36))                                   # wheel path (v along the lane)
    cells.append(((.05, .05, .05), blob(7, 7, .33) * .5 * (.5 + .5 * nz(7, 8))))    # soot
    scuff = np.exp(-((v - .5 + .08 * np.sin(u * 5)) / .05) ** 2) * clamp(np.minimum(u, 1 - u) / .2) * (.4 + .6 * nz(8, 12))
    cells.append(((.06, .06, .06), scuff * .55))
    cells.append(((.5, .44, .34), blob(11, 5, .34) * .35 - blob(12, 5, .26) * .3))  # dried puddle: a silt ring
    for k, (col, m) in enumerate(cells):
        y, x = (k // n) * c, (k % n) * c
        arr[y:y + c, x:x + c, :3] = col
        edge = clamp(np.minimum(np.minimum(u, 1 - u), np.minimum(v, 1 - v)) / .04)
        arr[y:y + c, x:x + c, 3] = clamp(m) * edge
    mat = pbr('Stains', arr, None, .8, 0.)
    try:
        mat.surface_render_method = 'BLENDED'
    except Exception:
        mat.blend_method = 'BLEND'
    STAIN = mat
    return mat



def stain_rect(k):
    return ((k % 4) / 4, (k // 4) / 4, (k % 4 + 1) / 4, (k // 4 + 1) / 4)



# ------------------------------------------------------------------ geometry helpers
def box(lo, hi, mat, r=0., uv=None, rot=None):
    size = [b - a for a, b in zip(lo, hi)]
    c = [(a + b) / 2 for a, b in zip(lo, hi)]
    o = bc.box(mat.name, size, c, mat=mat, bevel=min(r, min(size) * .45), segments=1, smooth=None)
    if rot:
        o.rotation_euler = [radians(a) for a in rot]
    UVS.append((o, uv))
    return o


def solid(verts, polys, mat, uv=('m', 3.)):
    """A closed solid from its corners and faces (for shapes read out of collision.json); normals are set outward."""
    import bmesh
    me = bpy.data.meshes.new(mat.name)
    me.from_pydata([tuple(v) for v in verts], [], polys)
    me.materials.append(mat)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    o = bpy.data.objects.new(mat.name, me)
    scene.collection.objects.link(o)
    UVS.append((o, uv))
    return o


def ring(x0, y0, x1, y1, z0, z1, wd, mat, r=.008):
    """A flat rim round a rectangle (a coping, a capping): four strips, wd wide, laid inward from the edge."""
    box((x0, y0, z0), (x1, y0 + wd, z1), mat, r)
    box((x0, y1 - wd, z0), (x1, y1, z1), mat, r)
    box((x0, y0 + wd, z0), (x0 + wd, y1 - wd, z1), mat, r)
    box((x1 - wd, y0 + wd, z0), (x1, y1 - wd, z1), mat, r)


def rod(a, b, r, mat, sides=10, bev=0.):
    a, b = Vector(a), Vector(b)
    o = bc.cylinder(mat.name, r, (b - a).length, (a + b) * .5, verts=sides, mat=mat, bevel=bev, segments=1, smooth=40)
    o.rotation_euler = (b - a).to_track_quat('Z', 'Y').to_euler()
    UVS.append((o, None))
    return o


def run(points, radius, mat):
    data = bpy.data.curves.new('Run', 'CURVE')
    data.dimensions = '3D'
    data.bevel_depth = radius
    data.bevel_resolution = 1
    sp = data.splines.new('NURBS')
    sp.points.add(len(points) - 1)
    for p, co in zip(sp.points, points):
        p.co = (*co, 1)
    sp.use_endpoint_u = True
    sp.order_u = 3
    data.resolution_u = 4
    o = bpy.data.objects.new(mat.name, data)
    scene.collection.objects.link(o)
    data.materials.append(mat)
    UVS.append((o, None))
    return o


def quad(c, n, up, w, h, mat, rect=(0, 0, 1, 1), off=.004, turn=0.):
    """A flat card at c facing n; `up` is the top of the picture. off lifts it clear of the surface behind."""
    n, up = Vector(n).normalized(), Vector(up).normalized()
    if turn:
        up = Matrix.Rotation(radians(turn), 3, n) @ up
    right = up.cross(n)
    c = Vector(c) + n * off
    pts = [c - right * w / 2 - up * h / 2, c + right * w / 2 - up * h / 2, c + right * w / 2 + up * h / 2, c - right * w / 2 + up * h / 2]
    me = bpy.data.meshes.new(mat.name)
    me.from_pydata([p[:] for p in pts], [], [(0, 1, 2, 3)])
    me.materials.append(mat)
    layer = me.uv_layers.new(name='UVMap')
    u0, v0, u1, v1 = rect
    for loop, uv in zip(me.loops, ((u0, v0), (u1, v0), (u1, v1), (u0, v1))):
        layer.data[loop.index].uv = uv
    o = bpy.data.objects.new(mat.name, me)
    scene.collection.objects.link(o)
    return o


def sign(name, c, n, h, w=None, off=.006, up=(0, 0, 1), turn=0.):
    u0, v0, u1, v1 = SIGNS[name]
    asp = (u1 - u0) * SIGN_W / ((v1 - v0) * SIGN_H)
    return quad(c, n, up, w or h * asp, h, SIGN, SIGNS[name], off, turn)


def stain(k, c, n, w, h, up=(0, 0, 1), off=.005, turn=0.):
    return quad(c, n, up, w, h, STAIN, stain_rect(k), off, turn)


def ground(k, x, y, w, h, turn=0., z=.028):
    return stain(k, (x, y, z), (0, 0, 1), w, h, up=(0, 1, 0), off=0, turn=turn)


def bolts(points, r=.014, h=.018, axis=(0, 0, 1), mat=None):
    for p in points:
        p = Vector(p)
        rod(p, p + Vector(axis) * h, r, mat or GALV, sides=6)


def downpipe(x, y, z0, z1, n, mat=None):
    """A round downpipe standing 60 mm off a wall whose outward normal is n, with brackets, a shoe and its rust."""
    mat = mat or IRON
    n = Vector(n)
    p = Vector((x, y, 0)) + n * .075
    rod(p + Vector((0, 0, z0 + .12)), p + Vector((0, 0, z1)), .05, mat, 10)
    rod(p + Vector((0, 0, z0 + .13)), p + n * .16 + Vector((0, 0, z0 + .03)), .05, mat, 10)       # the shoe
    side = Vector((-n.y, n.x, 0))
    for z in np.arange(z0 + .9, z1 - .2, 1.3):
        c = p + Vector((0, 0, z))
        box_at(c - n * .03, (.15 if abs(n.x) < .5 else .1, .1 if abs(n.x) < .5 else .15, .035), GALV, .004)
        stain(4 + int(z * 7) % 2, Vector((x, y, z - .32)) , n, .16, .6)
    # the hopper at the top
    box_at(p + Vector((0, 0, z1 + .08)), (.2, .2, .18), mat, .012)
    ground(3, p.x + n.x * .3, p.y + n.y * .3, 1.3, 1.0, turn=float(x * 37 % 360))


def box_at(c, size, mat, r=0., uv=None, rot=None):
    c = Vector(c)
    return box([c[k] - size[k] / 2 for k in range(3)], [c[k] + size[k] / 2 for k in range(3)], mat, r, uv, rot)


def weed(x, y, s=.45, k=0):
    for a in (0, 90):
        d = Vector((cos(radians(a + x * 50)), sin(radians(a + x * 50)), 0))
        o = quad((x, y, s / 2 - .01), d, (0, 0, 1), s, s, SIGN, SIGNS[f'weed{k}'], 0)
        m = o.modifiers.new('Both sides', 'SOLIDIFY')
        m.thickness = .0005



def bulkhead(c, n):
    c, n = Vector(c), Vector(n)
    s = (.12, .26, .16) if abs(n.x) > .5 else (.26, .12, .16)
    box_at(c + n * .05, s, IRON, .02)
    box_at(c + n * .09 - Vector((0, 0, .01)), tuple(v * .8 for v in s), LENS, .015)
    return c + n * .25 - Vector((0, 0, .2))


def conduit(points, r=.013):
    for a, b in zip(points, points[1:]):
        rod(a, b, r, GALV, 6)
        m = (Vector(a) + Vector(b)) / 2
        box_at(m, (.05, .05, .05), GALV, .004)



def contacts(obj, flat_cards=()):
    """Short-range occlusion on the fittings, as a vertex colour. Big faces and cards keep their painted tones."""
    from mathutils.bvhtree import BVHTree
    me = obj.data
    me.update()
    tree = BVHTree.FromPolygons([v.co for v in me.vertices], [p.vertices[:] for p in me.polygons])
    ao = me.color_attributes.new(name='Contact', type='BYTE_COLOR', domain='POINT')
    me.color_attributes.active_color = ao
    skip = set()
    for f in me.polygons:
        if f.area > .5 or me.materials[f.material_index].name in tuple(PREFIX + '_' + n for n in ('Signs', 'Stains') + tuple(flat_cards)):
            skip.update(f.vertices)
    rays = []
    for k in range(10):
        r = ((k + .5) / 10) ** .5
        rays.append(Vector((r * cos(k * 2.4), r * sin(k * 2.4), (1 - r * r) ** .5)))
    for i, vert in enumerate(me.vertices):
        occluded = 0.
        if i not in skip:
            basis = vert.normal.to_track_quat('Z', 'Y')
            start = vert.co + vert.normal * .004
            for ray in rays:
                hit = tree.ray_cast(start, basis @ ray, .22)[3]
                if hit is not None:
                    occluded += 1 - hit / .22
        t = 1. - occluded * .075
        ao.data[i].color = (t, t, t, 1)


def cut_out(path, material):
    """The sign sheet is a cut-out (alpha test), not a blend: say so in the GLB's JSON chunk."""
    import json, struct
    raw = path.read_bytes()
    n = struct.unpack_from('<I', raw, 12)[0]
    doc = json.loads(raw[20:20 + n])
    for m in doc['materials']:
        if m['name'] == material:
            m['alphaMode'], m['alphaCutoff'] = 'MASK', .5
    body = json.dumps(doc, separators=(',', ':')).encode()
    body += b' ' * (-len(body) % 4)
    rest = raw[20 + n:]
    path.write_bytes(raw[:8] + struct.pack('<I', 20 + len(body) + len(rest)) + struct.pack('<I', len(body)) + b'JSON' + body + rest)


def finish(name, origin, out, blend, flat_cards=(), max_triangles=120000, yaw=0.):
    """One mesh: apply modifiers, lay the UVs, join, shade the contacts, save the .blend and export the GLB."""
    bpy.ops.object.select_all(action='SELECT')
    bpy.context.view_layer.objects.active = scene.objects[0]
    bpy.ops.object.convert(target='MESH')
    bpy.context.view_layer.update()
    for o, spec in UVS:
        me = o.data
        if spec is None or me is None:
            continue
        layer = me.uv_layers.get('UVMap') or me.uv_layers.new(name='UVMap')
        M = o.matrix_world
        N = M.to_3x3()
        for p in me.polygons:
            n = N @ p.normal
            ax = max(range(3), key=lambda k: abs(n[k]))
            for li in p.loop_indices:
                co = M @ me.vertices[me.loops[li].vertex_index].co
                u, v = (co.x, co.y) if ax == 2 else ((co.y, co.z) if ax == 0 else (co.x, co.z))
                if spec[0] == 'm':
                    uv = (u / spec[1], v / spec[1])
                else:
                    tu, z0, z1 = spec[1:]
                    t = min(max((co.z - z0) / (z1 - z0), .004), .996)
                    uv = (u / tu, t)
                layer.data[li].uv = uv
    bpy.ops.object.join()
    obj = bpy.context.object
    obj.name = obj.data.name = name
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    contacts(obj, flat_cards)
    obj.location = origin
    obj.rotation_euler = (0, 0, yaw)            # a site built square in its own frame, turned to the map's
    obj.modifiers.new('Game tangents', 'TRIANGULATE')
    bpy.context.view_layer.update()
    triangles = sum(len(p.vertices) - 2 for p in obj.data.polygons)
    print(name, triangles, 'triangles,', len(obj.data.materials), 'materials')
    assert triangles < max_triangles
    bpy.ops.wm.save_as_mainfile(filepath=str(blend), compress=True)
    bpy.ops.object.select_all(action='DESELECT')
    obj.select_set(True)
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', use_selection=True, export_apply=True,
                              export_yup=True, export_tangents=True, export_vertex_color='ACTIVE')
    cut_out(out, PREFIX + '_Signs')
    print('wrote', out, out.stat().st_size // 1024, 'KB')
