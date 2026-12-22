"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/harbour_front/ship.py

The Sanderling, the container ship at the east quay, in the map's own frame (x east, y north, z up, metres).
ship.json lists every solid the game has aboard (art/src/ship.rs writes it and checks it); each deck, wall, stair and
rail here is built on its entry there, so what you see is what you walk on. The rounded stern and the flared bow lie
outside the rails; their collision is the steps `ends` in sim/src/layout/sanderling.rs, drawn from the same curves.
The Cold Chain room is not touched: it has its own file, cold_chain.py.
"""
from pathlib import Path
from math import sin, cos, pi, ceil
import json
import sys
import bpy
import numpy as np
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cranes as cr
from cranes import Rig, picture, STEEL, IRON, DARK, GOLD, WHITE, RED, GLASS, LAMP, DECK, SWATCH, SPAN
from berth_one import chalk, charcoal

ROOT = HERE.parents[2]
scene = bpy.context.scene
PIECES = json.loads((HERE/'ship.json').read_text())
X0, Y0, X1, Y1 = 125., 65., 255., 95.
MID, HALF = 80., 15.
LOWER, TWEEN, MAIN, FORE = 3.6, 7.8, 12., 14.4
HOLD = (172., 67.5, 209., 92.5)
HOUSE = (127., 70., 137., 90.)
COLD = (169.7, 69.6, 179.7, 76.7)          # the Cold Chain room, which keeps its own model
cr.PAINTS.update({'navy': ((52, 78, 140), chalk), 'boot': ((178, 58, 44), chalk), 'white': ((226, 228, 220), charcoal),
                  'oxide': ((150, 78, 62), chalk), 'grey': ((124, 136, 142), chalk), 'gold': ((250, 192, 44), charcoal),
                  'lino': ((74, 112, 112), chalk), 'cream': ((232, 226, 208), charcoal), 'teal': ((62, 128, 130), chalk)})
RUST = {'lino': .06, 'cream': .05, 'teal': .1, 'white': .55, 'glass': 0.}      # how far the weather got at a paint
Z = Vector((0, 0, 1))


class Ship(dict):
    """One rig for each paint of a part of the ship."""
    def __missing__(self, paint):
        self[paint] = Rig()
        return self[paint]


hull, decks, house, hold, gear = (Ship() for _ in range(5))
PARTS = {'Hull': hull, 'Decks': decks, 'House': house, 'Hold': hold, 'Gear': gear}


def plate(r, o, a, b, w, h, out, skin='plate'):
    """A rectangle of plating from corner o, w along a and h along b, in strakes the paint's height."""
    o, a, b = Vector(o), Vector(a), Vector(b)
    if w < .004 or h < .004:
        return
    if h > w:
        a, b, w, h = b, a, h, w
    n = ceil(h/(3.8 if skin == 'plate' else .94)-.001)
    for i in range(n):
        p, q = o+b*(h*i/n), o+b*(h*(i+1)/n)
        r.face([p, p+a*w, q+a*w, q], out, a, b, skin)


def flat(r, x0, y0, x1, y1, z, up=1, skin='plate'):
    plate(r, (x0, y0, z), (1, 0, 0), (0, 1, 0), x1-x0, y1-y0, (0, 0, up), skin)


def solid(r, lo, hi, skip='', skin='plate'):
    """A plated box; `skip` names faces nobody sees or that lie on another plate: w e s n b t."""
    (a, b, c), (d, e, f) = lo, hi
    if 's' not in skip: plate(r, (a, b, c), (1, 0, 0), Z, d-a, f-c, (0, -1, 0), skin)
    if 'n' not in skip: plate(r, (a, e, c), (1, 0, 0), Z, d-a, f-c, (0, 1, 0), skin)
    if 'w' not in skip: plate(r, (a, b, c), (0, 1, 0), Z, e-b, f-c, (-1, 0, 0), skin)
    if 'e' not in skip: plate(r, (d, b, c), (0, 1, 0), Z, e-b, f-c, (1, 0, 0), skin)
    if 't' not in skip: flat(r, a, b, d, e, f, 1, skin)
    if 'b' not in skip: flat(r, a, b, d, e, c, -1, skin)


def clip(p, box):
    lo, hi = p['min'], p['max']
    a, b, c, d = max(lo[0], box[0]), max(lo[1], box[1]), min(hi[0], box[2]), min(hi[1], box[3])
    return (a, b, c, d) if c-a > .01 and d-b > .01 else None


def letters(r, text, at, right, up, out, height, skin=WHITE, middle=True):
    """Painted lettering lying a hair off a plate, `height` metres tall."""
    cu = bpy.data.curves.new('Lettering', 'FONT')
    cu.body, cu.resolution_u = text, 2
    cu.align_x = 'CENTER' if middle else 'LEFT'
    ob = bpy.data.objects.new('Lettering', cu)
    scene.collection.objects.link(ob)
    bpy.context.view_layer.update()
    me = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    at, right, up, out = Vector(at), Vector(right), Vector(up), Vector(out)
    k = height/.7
    uv = (skin+.5, SWATCH+.5)
    me.calc_loop_triangles()
    for t in me.loop_triangles:
        r.put([at+right*me.vertices[i].co.x*k+up*me.vertices[i].co.y*k+out*.012 for i in t.vertices], out, [uv]*3)
    bpy.data.objects.remove(ob)


# ------------------------------------------------------------------------------------------------ the hull
def tip(z):
    """Where the raked stem is at height z."""
    return 268.+13.*(max(0., z+3.)/18.5)**1.25


def fine(z):
    """How full the bow is: a knife at the water, wide at the deck."""
    t = min(1., max(0., (z+1.4)/15.8))
    return 1.45+1.25*t


def bow(u, z):
    return 255.+u*(tip(z)-255.), HALF*(1.-u**fine(z))


def counter(z):
    """How far the stern overhangs at height z."""
    t = min(1., max(0., (z-2.4)/5.4))
    return 5.4*t*t*(3-2*t)


def stern(a, z):
    """a: 0 at the ship's side to 1 on her centreline."""
    a *= pi/2
    return 125.-counter(z)*sin(a)**.8, HALF*cos(a)**(1/3.) if a < pi/2-1e-6 else 0.


LEVELS = [-3., -1.4, .6, 2.5, 4.4, 6.3, 8.2, 10., 11.38, 11.69, 12., 13.2, 14., 14.4, 15.5]
BANDS = [-3., .6, 4.4, 8.2, 12.]
BOWS = [(i/22)**.85 for i in range(23)]
STERNS = [i/20 for i in range(21)]


def paint_at(z):
    return 'boot' if z < .6 else 'white' if 11.38 <= z < 11.69 or z >= 14.4 else 'navy'


def skirt(points, levels, side, thick=0.):
    """Shell plating through `points(i, z)` for each station i, on one side of the ship (-1 south, 1 north)."""
    n = points(None, 0)
    for z0, z1 in zip(levels, levels[1:]):
        base = max(b for b in BANDS if b <= z0+1e-6)
        run = 0.
        for i in range(n-1):
            c = []
            for j, z in ((i, z0), (i+1, z0), (i+1, z1), (i, z1)):
                x, h = points(j, z)
                c.append(Vector((x, MID+side*max(0., h-thick), z)))
            step = max((c[1]-c[0]).length, (c[2]-c[3]).length)
            if step < 1e-4:
                continue
            uv = [(run, .05+z0-base), (run+step, .05+z0-base), (run+step, .05+z1-base), (run, .05+z1-base)]
            run += step
            mid = sum(c, Vector())/4
            out = Vector((0, side, 0)) if abs(mid.y-MID) > 6 else Vector((1 if mid.x > 190 else -1, side*.4, 0))
            if thick:
                out = -out
            keep = [k for k in range(4) if (c[k]-c[k-1]).length > 1e-5]
            if len(keep) > 2:
                hull['white' if thick else paint_at(z0)].put([c[k] for k in keep], out, [uv[k] for k in keep])


def shell():
    along = [125.+10*i for i in range(14)]
    def body(i, z):
        return len(along) if i is None else (along[i], HALF)
    def fore(i, z):
        return 4 if i is None else (226.+29*i/3, HALF)
    def ahead(i, z):
        return len(BOWS) if i is None else bow(BOWS[i], z)
    def aft(i, z):
        return len(STERNS) if i is None else stern(STERNS[i], z)
    low = [z for z in LEVELS if z <= 12]
    for s in (-1, 1):
        skirt(body, low, s)
        skirt(fore, [z for z in LEVELS if 12 <= z <= 14.4], s)
        skirt(ahead, LEVELS, s)
        skirt(ahead, [14.4, 15.5], s, .14)
        skirt(aft, [z for z in LEVELS if 2.5 <= z <= 12]+[13.], s)
        skirt(aft, [12., 13.], s, .14)
    # below the counter the hull ends in its own box
    solid(hull['boot'], (125, 65, -3), (125.01, 95, .6), 'esnbt')
    solid(hull['navy'], (125, 65, .6), (125.01, 95, 2.5), 'esnbt')
    # the plates over the two ends, and the bulwarks' caps
    for pts, z, top in (([bow(u, FORE) for u in BOWS], FORE, 15.5), ([stern(a, MAIN) for a in STERNS], MAIN, 13.)):
        high = [bow(u, top) for u in BOWS] if z == FORE else [stern(a, top) for a in STERNS]
        for (xa, ha), (xb, hb) in zip(pts, pts[1:]):
            if abs(xa-xb) > .002:
                m = ceil(max(ha, hb)*2/3.8)
                for k in range(m):
                    ya, yb = MID-ha+2*ha*k/m, MID-hb+2*hb*k/m
                    yc, yd = MID-hb+2*hb*(k+1)/m, MID-ha+2*ha*(k+1)/m
                    q = [Vector(p) for p in ((xa, ya, z), (xb, yb, z), (xb, yc, z), (xa, yd, z))]
                    if hb < .01:
                        q = [q[0], q[1], q[3]]
                    decks['oxide'].put(q, Z, [(p.x, .06+(p.y-min(w.y for w in q))*.95) for p in q])
        for (xa, ha), (xb, hb) in zip(high, high[1:]):
            for s in (-1, 1):
                a, b = Vector((xa, MID+s*ha, top)), Vector((xb, MID+s*hb, top))
                if (b-a).length > .01:
                    hull['white'].bar(a, b, .24, .07, up=Z, ends=False)
    # the breakwater across the forecastle, on the rail that ends the walk
    solid(hull['white'], (255, 65, 14.4), (255.12, 95, 15.3), 'b')
    for y in np.arange(66, 95, 2.):
        hull['white'].bar((255.12, y, 14.4), (256.1, y, 14.4), .06, .02, ends=False)
        for s in (-.03, .03):
            hull['white'].put([(255.12, y+s, 14.4), (256., y+s, 14.4), (255.12, y+s, 15.25)], (0, s, 0), [(.1, .1), (.9, .1), (.1, .9)])
    # rubbing strakes, held back from the gangways' landings
    for s in (-1, 1):
        y = MID+s*(HALF+.05)
        for x0, x1 in ((125, 155), (158.5, 179.5), (183, 255)):
            hull['navy'].bar((x0, y, 10.7), (x1, y, 10.7), .1, .2, 'plate', .03)
    # freeing ports, scuppers and the cooling water outlets low on the plating
    for s in (-1, 1):
        y = MID+s*HALF
        for x in (146, 163, 177, 197, 216, 236, 249):
            hull['navy'].block((x-.34, min(y, y+s*.05), 11.0), (x+.34, max(y, y+s*.05), 11.24), DARK)
        for x, z, r in ((129.5, 2.2, .3), (131, 2.4, .2), (178, 2.0, .34), (187, 2.6, .22)):
            hull['navy'].tube((x, y-s*.1, z), (x, y+s*.1, z), r, STEEL, 14)
            hull['navy'].tube((x, y, z), (x, y+s*.03, z), r*.8, DARK, 14, True)
    # names, the line's own on her sides, draught marks, the load line, the bulb's warning
    for s in (-1, 1):
        r, o = (Vector((-s, 0, 0)), Vector((0, s, 0)))
        y = MID+s*HALF
        letters(hull['navy'], 'LISLE LINE', (196., y, 4.3), r, Z, o, 4.4)
        for x in (133.5, 251.5):
            for k in range(6):
                letters(hull['navy'], str(2*k+4), (x, y, -.7+k*1.5), r, Z, o, .42)
                hull['navy'].put([(x-.5, y+s*.012, -.7+k*1.5), (x+.5, y+s*.012, -.7+k*1.5), (x+.5, y+s*.012, -.62+k*1.5), (x-.5, y+s*.012, -.62+k*1.5)], o, [(WHITE+.5, SWATCH+.5)]*4)
        c = Vector((191., y+s*.012, 2.1))
        for k in range(24):
            a, b = k*pi/12, (k+1)*pi/12
            q = [c+r*cos(t)*w+Z*sin(t)*w for t, w in ((a, .5), (b, .5), (b, .4), (a, .4))]
            hull['navy'].put(q, o, [(WHITE+.5, SWATCH+.5)]*4)
        hull['navy'].put([c-r*.8-Z*.05, c+r*.8-Z*.05, c+r*.8+Z*.05, c-r*.8+Z*.05], o, [(WHITE+.5, SWATCH+.5)]*4)
        name(s)
        anchor(s)
    letters(hull['navy'], 'SANDERLING', (125-counter(9), MID, 9.5), (0, -1, 0), Z, (-1, 0, 0), .95)
    letters(hull['navy'], 'PORT LISLE', (125-counter(9), MID, 8.45), (0, -1, 0), Z, (-1, 0, 0), .55)
    # rudder and screw under the counter
    b = hull['boot']
    b.bar((121.6, 80, -3), (121.6, 80, 2.7), .5, 2.9, 'plate', .12, up=(1, 0, 0))
    b.tube((121.9, 80, 2.4), (121.9, 80, 4.6), .34, STEEL, 12)
    b.tube((123.4, 80, -1.3), (125.1, 80, -1.3), .5, GOLD, 16, True)
    for k in range(5):
        a = k*2*pi/5+.4
        d, t = Vector((0, cos(a), sin(a))), Vector((0, -sin(a), cos(a)))
        c = Vector((124.1, 80, -1.3))
        q = [c+d*.4-t*.2+Vector((.2, 0, 0)), c+d*1.7-t*.75+Vector((.42, 0, 0)), c+d*2.7, c+d*1.9+t*.7-Vector((.36, 0, 0)), c+d*.4+t*.2-Vector((.2, 0, 0))]
        for o in (1, -1):
            b.put(q, (o, 0, 0), [(GOLD+.5, SWATCH+.5)]*5)


def on_bow(u, z, s):
    """A point on the bow's plating with its normal and the two ways along it."""
    p = lambda a, b: (lambda q: Vector((q[0], MID+s*q[1], b)))(bow(a, b))
    c = p(u, z)
    x = (p(u+.01, z)-c).normalized()
    y = (p(u, z+.05)-c).normalized()
    n = x.cross(y).normalized()
    if n.y*s < 0:
        n = -n
    y = n.cross(x).normalized()
    if y.z < 0:
        y = -y
    return c, x, y, n


def name(s):
    """Her name over the curve of the bow, letter by letter."""
    word = 'SANDERLING'
    word = word if s < 0 else word[::-1]
    for i, ch in enumerate(word):
        c, x, y, n = on_bow(.16+i*.047, 11.9 if False else 12.5, s)
        letters(hull['navy'], ch, c+n*.01, x if s < 0 else -x, y, n, .95)


def anchor(s):
    r = hull['navy']
    c, x, y, n = on_bow(.42, 9.3, s)
    r.tube(c-n*.3, c+n*.22, .62, STEEL, 18)
    r.tube(c-n*.1, c+n*.2, .5, DARK, 18, True)
    top, foot = c+n*.3+y*.5, c+n*.42-y*1.9
    r.bar(top, foot, .26, .3, IRON, .05, up=n)
    r.bar(foot-x*.75, foot+x*.75, .42, .46, IRON, .08, up=n)
    for k in (-1, 1):
        r.bar(foot+x*k*.62, foot+x*k*.86+y*1.45+n*.1, .3, .16, IRON, .04, up=n)
        r.bar(foot+x*k*.86+y*1.4+n*.1, foot+x*k*.9+y*1.85+n*.14, .2, .1, IRON, up=n)


# ------------------------------------------------------------------------------------------------ stairs, rails, slabs
def stairs(ship, p, paint='gold', rails=True):
    lo, hi, d = Vector(p['min']), Vector(p['max']), Vector(p['ramp'])
    rise = hi.z-lo.z
    ax = 0 if abs(d.x) > .5 else 1
    sg = 1 if d[ax] > 0 else -1
    run = hi[ax]-lo[ax]
    wide = hi[1-ax]-lo[1-ax]
    n = max(3, round(rise/.21))
    side = Vector((0, 1, 0)) if ax == 0 else Vector((1, 0, 0))
    go = Vector((sg, 0, 0)) if ax == 0 else Vector((0, sg, 0))
    foot = Vector((lo[0] if sg > 0 else hi[0], lo[1], lo.z)) if ax == 0 else Vector((lo[0], lo[1] if sg > 0 else hi[1], lo.z))
    r = ship[paint]
    for i in range(n):
        a = foot+go*(run*i/n)+Z*(rise*(i+1)/n)
        b = a+go*(run/n+.03)
        c = (a+b)/2-Z*(.5*rise/n+.02)
        t = r.bar
        t(c+side*.05, c+side*(wide-.05), run/n+.03, .04, 'deck', up=Z, ends=False)
        e = c-go*(run/n/2+.015)
        t(e+side*.05-Z*.0, e+side*(wide-.05), .035, .07, GOLD, up=Z, ends=False)
    for s in (.03, wide-.03):
        a, b = foot+side*s, foot+side*s+go*run+Z*rise
        r.bar(a-Z*.1, b-Z*.1, .05, .26, up=Z)
        if rails and rise > 1.:
            m = max(2, round((b-a).length/1.5))
            for i in range(m+1):
                q = a.lerp(b, i/m)
                r.tube(q, q+Z*1.02, .026, 'plate', 5)
            for h in (.52, 1.02):
                r.tube(a+Z*h, b+Z*h, .026 if h > 1 else .02, 'plate', 5)


def rail(ship, p, base=None, paint='gold', skip=None):
    lo, hi = p['min'], p['max']
    z = lo[2] if base is None else base
    x, y = (lo[0]+hi[0])/2, (lo[1]+hi[1])/2
    if hi[0]-lo[0] >= hi[1]-lo[1]:
        a, b = (lo[0]+.04, y, z), (hi[0]-.04, y, z)
    else:
        a, b = (x, lo[1]+.04, z), (x, hi[1]-.04, z)
    ship[paint].rail(a, b, hi[2]-z if hi[2]-z < 1.2 else 1.05, 1.8)


def grating(ship, p, paint='grey'):
    lo, hi = p['min'], p['max']
    solid(ship[paint], (lo[0], lo[1], hi[2]-.16), hi, 'tb')
    flat(ship[paint], lo[0], lo[1], hi[0], hi[1], hi[2]+(.012 if abs(hi[2]) < .01 else 0), 1, 'deck')
    flat(ship[paint], lo[0], lo[1], hi[0], hi[1], hi[2]-.16, -1, 'deck')


# ------------------------------------------------------------------------------------------------ the open decks
def upper(p):
    """The main deck's plating: its top, its edges round the openings, and the beams that carry it over the hold."""
    lo, hi = p['min'], p['max']
    out = clip(p, (X0, Y0, 226., Y1))
    if out:
        for b in outside(out, HOUSE):
            flat(decks['oxide'], *b[:2], *b[2:], hi[2])
    edge = ''.join(k for k, on in zip('wesn', (lo[0] <= X0, hi[0] >= X1, lo[1] <= Y0, hi[1] >= Y1)) if on)
    if lo[0] >= 182 or hi[0] <= 206:
        solid(decks['grey'], lo, hi, 'tb'+edge)


def outside(r, h):
    """The parts of rectangle r outside h."""
    a, b, c, d = r
    e, f, g, i = max(a, h[0]), max(b, h[1]), min(c, h[2]), min(d, h[3])
    if e >= g or f >= i:
        return [r]
    v = [(a, b, e, d), (g, b, c, d), (e, b, g, f), (e, i, g, d)]
    return [q for q in v if q[2]-q[0] > .001 and q[3]-q[1] > .001]


def ceiling(p):
    """A deck seen from below: its plate and the beams under it."""
    q = clip(p, HOLD)
    if not q:
        return
    z = p['min'][2]
    r = hold['white']
    flat(r, *q[:2], *q[2:], z, -1)
    for x in np.arange(173.2, 209, 2.4):
        if q[0] < x-.1 and x+.1 < q[2]:
            r.block((x-.02, q[1], z-.2), (x+.02, q[3], z), 'plate')
            r.block((x-.1, q[1], z-.225), (x+.1, q[3], z-.2), 'plate')


def hatch(p):
    (a, b, c), (d, e, f) = p['min'], p['max']
    r = decks['grey']
    # the coaming stands back under the cover's edge, stiffened out to it
    solid(r, (a+.14, b+.14, c), (d-.14, e-.14, f-.2), 'tb')
    solid(r, (a, b, f-.2), (d, e, f), 't')
    for x in np.arange(a+.6, d, 1.1):
        for y0, y1 in ((b, b+.14), (e-.14, e)):
            r.block((x-.03, y0, c), (x+.03, y1, f-.2), 'plate')
    for y in np.arange(b+.7, e, 1.2):
        for x0, x1 in ((a, a+.14), (d-.14, d)):
            r.block((x0, y-.03, c), (x1, y+.03, f-.2), 'plate')
    # four panels with a seam and cleats between them, and lifting pads
    n = 4
    for k in range(n):
        y0, y1 = b+(e-b)*k/n, b+(e-b)*(k+1)/n
        flat(r, a, y0, d, y1, f)
        if k:
            flat(r, a, y0-.035, d, y0+.035, f+.004, 1, DARK)
            for x in np.arange(a+.8, d, 1.7):
                flat(r, x-.12, y0-.1, x+.12, y0+.1, f+.007, 1, STEEL)
    # the container sockets: every row, both ends of the bay
    for row in range(10):
        for dy in (.1, 2.34):
            y = 67.+2.5*row+dy
            for x in (a+.12, d-.12, (a+d)/2-.1, (a+d)/2+.1):
                if COLD[0] < x < COLD[2] and COLD[1] < y < COLD[3]:
                    continue
                flat(r, x-.09, y-.09, x+.09, y+.09, f+.006, 1, IRON)
    for x in (a+.06, d-.06):
        flat(r, x-.06, b, x+.06, e, f+.005, 1, 'hazard')


def forecastle(p):
    (a, b, c), (d, e, f) = p['min'], p['max']
    flat(decks['oxide'], a, b, d, e, f)
    r = decks['white']
    # its after wall: the plate stands back behind its frames, two closed doors and a rack of hoses
    plate(r, (a+.12, b, c), (0, 1, 0), Z, e-b, f-c, (-1, 0, 0))
    for y in np.arange(b+.05, e, 1.5):
        r.block((a, y-.05, c), (a+.12, y+.05, f), 'plate')
    r.block((a, b, f-.12), (a+.12, e, f), 'plate')
    for y in (74.6, 84.4):
        door(r, (a+.05, y, c+.18), (0, 1, 0), (-1, 0, 0), .95, 1.8)
    r.mark((a-.004, 78.0, c+.7), (0, 1, 0), Z, (-1, 0, 0), 4., .9, 'port') if False else None


def door(r, at, right, out, w, h):
    """A watertight door: coaming, leaf, dogs and a wheel."""
    at, right, out = Vector(at), Vector(right), Vector(out)
    c = at+right*0
    r.bar(c-right*(w/2+.06)-Z*.06, c-right*(w/2+.06)+Z*(h+.06), .1, .14, 'plate', .02, up=out)
    r.bar(c+right*(w/2+.06)-Z*.06, c+right*(w/2+.06)+Z*(h+.06), .1, .14, 'plate', .02, up=out)
    for z in (-.05, h+.05):
        r.bar(c-right*w/2+Z*z, c+right*w/2+Z*z, .1, .14, 'plate', .02, up=out)
    r.bar(c+Z*.01, c+Z*(h-.01), w-.02, .06, 'plate', .02, up=out)
    for z in (.3, h/2, h-.3):
        for s in (-1, 1):
            r.bar(c+right*s*(w/2-.2)+Z*z+out*.05, c+right*s*(w/2+.03)+Z*z+out*.05, .05, .04, STEEL, up=out)
    r.tube(c+Z*h*.55+out*.03, c+Z*h*.55+out*.09, .16, RED, 12)
    r.tube(c+Z*h*.55+out*.02, c+Z*h*.55+out*.1, .035, STEEL, 6, True)


# ------------------------------------------------------------------------------------------------ the holds
def lining():
    """The holds' four sides and floor: plates set back between frames whose faces are the walls you touch."""
    a, b, c, d = HOLD
    flat(hold['grey'], a, b, c, d, LOWER)
    back = .14
    for z0, z1 in ((LOWER, TWEEN-.3), (TWEEN, MAIN-.3)):
        for lo, hi, paint in ((z0, z0+1., 'navy'), (z0+1., z1, 'white')):
            r = hold[paint]
            for y, out in ((b-back, 1), (d+back, -1)):
                plate(r, (a, y, lo), (1, 0, 0), Z, c-a, hi-lo, (0, out, 0))
            for x, out in ((a-back, 1), (c+back, -1)):
                plate(r, (x, b, lo), (0, 1, 0), Z, d-b, hi-lo, (out, 0, 0))
            for x in np.arange(a+.5, c, 1.5):
                for y0, y1, f0, f1 in ((b-back, b, b-.025, b), (d, d+back, d, d+.025)):
                    r.block((x-.015, y0, lo), (x+.015, y1, hi), 'plate')
                    r.block((x-.075, f0, lo), (x+.075, f1, hi), 'plate')
            for y in np.arange(b+.5, d, 1.5):
                for x0, x1, f0, f1 in ((a-back, a, a-.025, a), (c, c+back, c, c+.025)):
                    r.block((x0, y-.015, lo), (x1, y+.015, hi), 'plate')
                    r.block((f0, y-.075, lo), (f1, y+.075, hi), 'plate')
        r = hold['white']
        z = z0+2.6
        for y0, y1 in ((b-back, b-.03), (d+.03, d+back)):
            r.block((a, y0, z-.02), (c, y1, z+.02), 'plate')
        # where the floor meets the plates behind the frames
        for box in ((a, b-back, c, b), (a, d, c, d+back), (a-back, b, a, d), (c, b, c+back, d)):
            flat(hold['navy'], *box[:2], *box[2:], z0+.002)
        # pipes along the frames
        for k, (h, w, col) in enumerate(((z1-.5, .07, RED), (z1-.72, .05, STEEL), (z1-.9, .04, 6))):
            r.tube((a, b-.075, h), (c, b-.075, h), w, col, 8)
            r.tube((a, d+.075, h), (c, d+.075, h), w, col, 8)


def tween(p):
    lo, hi = p['min'], p['max']
    flat(hold['grey'], lo[0], lo[1], hi[0], hi[1], hi[2])
    skip = ''.join(k for k, on in zip('wesn', (lo[0] <= HOLD[0], hi[0] >= HOLD[2], lo[1] <= HOLD[1], hi[1] >= HOLD[3])) if on)
    solid(hold['gold'], lo, hi, 'tb'+skip)


def cross_wall(p):
    """A piece of the wall between engine room and cargo: a plate between frames on both sides."""
    (a, b, c), (d, e, f) = p['min'], p['max']
    for lo, hi, paint in ((c, min(c+1., f), 'navy'), (min(c+1., f), f, 'white')):
        if c > LOWER+2 and c not in (TWEEN,):
            if paint == 'navy':
                continue
            lo = c
        if hi-lo < .01:
            continue
        r = hold[paint]
        solid(r, (a+.1, b, lo), (d-.1, e, hi), 'tb')
        for x0, x1 in ((a, a+.1), (d-.1, d)):
            r.block((x0, b, lo), (x1, b+.1, hi), 'plate')
            r.block((x0, e-.1, lo), (x1, e, hi), 'plate')
            for y in np.arange(b+1.2, e-.6, 1.2):
                r.block((x0, y-.04, lo), (x1, y+.04, hi), 'plate')
        flat(r, a, b, d, e, lo, -1)
    for x in (a, d):
        solid(hold['gold'], (min(x, x), b, f-.001), (x, e, f), 'wesnbt')


# ------------------------------------------------------------------------------------------------ walls, windows
def wall(ship, p, paint='white', foot=None):
    """A wall with a skirting and, on long pieces, the seams of its panels."""
    lo, hi = p['min'], p['max']
    if ship is not house:
        return solid(ship[paint], lo, hi)
    # the crew's rooms: cream over a teal dado, the weather's white outside
    a, b, c, d = HOUSE
    outer = ''.join(k for k, on in zip('wesn', (lo[0] <= a, hi[0] >= c, lo[1] <= b, hi[1] >= d)) if on)
    solid(ship['white'], lo, hi, ''.join(k for k in 'wesnbt' if k not in outer))
    solid(ship['cream'], lo, hi, outer)
    if min(abs(lo[2]-z) for z in (12., 14.8, 17.6)) < .01 and hi[2]-lo[2] > .9:
        z = lo[2]+.12
        e = .006
        solid(ship['teal'], (lo[0]-e, lo[1]-e, z), (hi[0]+e, hi[1]+e, lo[2]+.95), outer+'tb')


def pane(ship, p):
    lo, hi = Vector(p['min']), Vector(p['max'])
    ax = 0 if hi.x-lo.x > hi.y-lo.y else 1
    n = max(1, ceil((hi[ax]-lo[ax])/1.45))
    r = ship['white']
    t = (lo[1-ax]+hi[1-ax])/2
    w = (hi[1-ax]-lo[1-ax])/2
    at = lambda s, q, z: Vector((s, q, z)) if ax == 0 else Vector((q, s, z))
    side = at(0, 1, 0)
    step = (hi[ax]-lo[ax])/n
    for i in range(n):
        s0, s1 = lo[ax]+step*i, lo[ax]+step*(i+1)
        ship['glass'].put([at(s0+.05, t, lo.z+.04), at(s1-.05, t, lo.z+.04), at(s1-.05, t, hi.z-.04), at(s0+.05, t, hi.z-.04)], side, [(GLASS+.5, SWATCH+.5)]*4)
        for z in (lo.z+.03, hi.z-.03):
            r.bar(at(s0, t, z), at(s1, t, z), 2*w, .06, IRON, up=Z, ends=False)
    for i in range(n+1):
        s = min(max(lo[ax]+step*i, lo[ax]+.05), hi[ax]-.05)
        r.bar(at(s, t, lo.z), at(s, t, hi.z), .1, 2*w-.004, IRON, up=side, ends=False)


def doorway(ship, x, y0, y1, z, top, half, ax=0, paint='white'):
    """A coaming round an opening, a hair proud of the wall on both sides (ax: the wall's thin way)."""
    at = (lambda t, s, h: Vector((t, s, h))) if ax == 0 else (lambda t, s, h: Vector((s, t, h)))
    r = ship[paint]
    through = at(1, 0, 0)
    for s in (y0-.03, y1+.03):
        r.bar(at(x, s, z), at(x, s, top+.06), .07, 2*half+.05, STEEL, up=through)
    r.bar(at(x, y0-.06, top+.03), at(x, y1+.06, top+.03), 2*half+.05, .07, STEEL, up=Z)


# ------------------------------------------------------------------------------------------------ the crew's house
def crew_house():
    a, b, c, d = HOUSE
    r = house['white']
    # floors and ceilings inside, seams between the ceiling's panels
    for z0, z1 in ((12., 14.5), (14.8, 17.3), (17.6, 20.7)):
        flat(house['lino'], a+.25, b+.25, c-.25, d-.25, z0+.003)
        flat(house['cream'], a+.25, b+.25, c-.25, d-.25, z1-.002, -1)
        for x in np.arange(a+1.6, c-.3, 1.6):
            r.block((x-.02, b+.25, z1-.03), (x+.02, d-.25, z1-.004), STEEL)
        # skirting, and the hand rail every ship's passage has
        for y, s in ((b+.25, 1), (d-.25, -1)):
            r.block((a+.25, min(y, y+s*.02), z0), (c-.25, max(y, y+s*.02), z0+.12), IRON)
    # bands along the deck edges outside
    n = house['navy']
    for z in (14.5, 17.3):
        solid(n, (a-.02, b-.02, z), (c-.001, b, z+.3), 'enb')
        solid(n, (a-.02, d, z), (c-.001, d+.02, z+.3), 'esb')
        solid(n, (a-.02, b, z), (a, d, z+.3), 'esnb')
    for x, half in ((127.125, .125), (136.875, .125)):
        for z in (12., 14.8, 17.6):
            if x < 130 and z > 12.:
                continue
            doorway(house, x, 79., 81., z, z+2.25, half)
    for z in (12.,):
        # the doors hooked back flat on the outside
        for x, s in ((126.96, -1), (137.05, 1)):
            r.block((min(x, x+s*.02), 77.9, z+.1), (max(x, x+s*.02), 78.9, z+2.2), 'plate')
    # deadlights with their storm covers down in the walls that have no windows
    for z in (12., 14.8, 17.6):
        for x, s, ys in ((127., -1, (72.6, 74.2, 76.6, 83.4, 85.4, 87.2)), (137., 1, (71.8, 74., 76.2, 83.4, 85.6, 87.8))):
            if s > 0 and z > 17:
                continue
            for y in ys:
                r.tube((x, y, z+1.6), (x+s*.05, y, z+1.6), .3, STEEL, 18, True)
                r.tube((x, y, z+1.6), (x+s*.07, y, z+1.6), .22, GLASS, 18, True)
                r.bar((x+s*.02, y-.3, z+1.98), (x+s*.02, y+.3, z+1.98), .1, .04, 'plate')
    # the accommodation's fans and a locker of life jackets aft, held to the wall
    for y in (73.4, 86.4):
        r.block((126.6, y-.7, 15.1), (127., y+.7, 16.1), 'plate', .04)
        for k in range(5):
            r.block((126.585, y-.6, 15.2+k*.17), (126.6, y+.6, 15.28+k*.17), DARK)
    # downpipes, floodlights, the working deck's lamps, a ladder up the back
    for y in (71.2, 88.6):
        r.tube((126.93, y, 12), (126.93, y, 20.9), .05, STEEL, 8)
    r.ladder(126.95, 75., 12.3, 21.9, (-1, 0, 0))
    for y in (72., 88.):
        r.flood((137.35, y, 20.45), (.7, 0, -.6))
        r.flood((126.7, y, 16.95), (-.6, 0, -.8))
    # the roof: an eyebrow over the bridge's windows, its rail
    solid(n, (a-.12, b-.45, 21.), (c+.6, d+.45, 21.24), 't')
    flat(house['oxide'], a-.12, b-.45, c+.6, d+.45, 21.24)
    y0, y1 = b-.35, d+.35
    for p, q in (((a, y0), (c+.45, y0)), ((c+.45, y0), (c+.45, y1)), ((c+.45, y1), (a, y1)), ((a, y1), (a, y0))):
        house['gold'].rail((*p, 21.24), (*q, 21.24), 1.02, 1.9)
    funnel()
    mast()


def funnel():
    r, w, o = house['navy'], house['white'], house['boot']
    lo, hi = (127.9, 77., 21.24), (131.5, 83., 27.3)
    def ring(z, k):
        # leaning aft as it rises, its corners cut back
        cx, cy = 129.8-.12*(z-21.24), 80.
        hx, hy, e = 1.75-k*.02, 2.7-k*.05, .55
        return [Vector((cx+x, cy+y, z)) for x, y in ((hx-e, -hy), (hx, -hy+e), (hx, hy-e), (hx-e, hy), (-hx+e, hy), (-hx, hy-e), (-hx, -hy+e), (-hx+e, -hy))]
    zs = [(21.24, w), (22.1, r), (24., w), (25.9, o), (26.5, r), (27.3, None)]
    for (z0, rig), (z1, _) in zip(zs, zs[1:]):
        a, b = ring(z0, z0-21), ring(z1, z1-21)
        for i in range(8):
            j = (i+1) % 8
            c = (a[i]+a[j]+b[i]+b[j])/4
            e = (a[j]-a[i]).normalized()
            rig.face([a[i], a[j], b[j], b[i]], (c.x-129.4, c.y-80, 0), e, Z, 'plate')
    r.put(ring(27.3, 6.3), Z, [(DARK+.5, SWATCH+.5)]*8)
    for x, y, h, rad in ((129.6, 79., 1.2, .42), (129.6, 81., 1.2, .42), (128.3, 80., .8, .24), (130.2, 80., .6, .2)):
        r.tube((x-.6, y, 27.2), (x-.75, y, 27.3+h), rad, STEEL, 16)
        r.tube((x-.75, y, 27.3+h-.1), (x-.76, y, 27.3+h-.02), rad*.9, DARK, 16, True)
    # louvres, and the line's island over two swells on each side
    for s in (-1, 1):
        for k in range(6):
            r.block((129.2, min(80+s*2.6, 80+s*2.72), 22.35+k*.2), (130.4, max(80+s*2.6, 80+s*2.72), 22.45+k*.2), DARK)
        c = Vector((129.35, 80+s*2.585, 24.95))
        x, n = Vector((-s, 0, 0)), Vector((0, s, 0))
        ink = [(RED+.5, SWATCH+.5)]
        r.put([c+x*-.62+Z*.02, c+x*.62+Z*.02, c+x*.18+Z*.62, c+x*-.18+Z*.62], n, ink*4)
        for z in (-.18, -.46):
            for k in range(8):
                p = lambda t: c+x*(-.75+1.5*t/8)+Z*(z+.07*sin(t*pi/2))
                r.put([p(k)-Z*.06, p(k+1)-Z*.06, p(k+1)+Z*.06, p(k)+Z*.06], n, ink*4)


def mast():
    r = house['white']
    for y in (79.2, 80.8):
        r.bar((135.2, y, 21.24), (134.9, 80+(y-80)*.45, 28.2), .2, .2, 'plate', .03)
    for k in range(5):
        z = 22.3+k*1.25
        q = .8*(1-.55*(z-21.24)/7)
        r.tube((135.1-.04*k, 80-q, z), (135.1-.04*k, 80+q, z), .045, 'plate', 6)
    for z, span in ((25., 1.7), (27.4, 1.2)):
        r.block((134.7, 80-span*.5, z), (136.1, 80+span*.5, z+.08), 'deck')
        r.tube((135.7, 80, z+.08), (135.7, 80, z+.5), .14, IRON, 10)
        r.bar((135.7, 80-span, z+.6), (135.7, 80+span, z+.6), .22, .2, WHITE, .04)
        r.bar((135.82, 80-span, z+.6), (135.82, 80+span, z+.6), .02, .1, RED)
    for y in (76.2, 84.4):
        r.tube((133.4, y, 21.24), (133.4, y, 22.3), .1, STEEL, 8)
        for k in range(6):
            a, b = k*pi/12, (k+1)*pi/12
            r.tube((133.4, y, 22.95+.62*sin(a)), (133.4, y, 22.95+.62*sin(b)), .62*cos((a+b)/2), WHITE, 16, True)
        r.tube((133.4, y, 22.3), (133.4, y, 22.95), .6, WHITE, 16, True)
    for y in (72.4, 74., 86.6, 88.):
        r.tube((136.6, y, 21.24), (136.6, y, 25.6), .025, STEEL, 6)
    r.tube((134.9, 80, 28.2), (134.9, 80, 28.9), .05, STEEL, 8)
    r.block((134.8, 79.9, 28.9), (135., 80.1, 29.15), LAMP)


def furniture(p, role):
    (a, b, c), (d, e, f) = p['min'], p['max']
    r = house['white']
    if role == 'MessTable':
        r.block((a, b, f-.05), (d, e, f), GOLD, .02)
        for x in (a+.6, d-.6):
            r.tube((x, (b+e)/2, c), (x, (b+e)/2, f-.05), .07, STEEL, 10)
            r.block((x-.3, b+.3, c), (x+.3, e-.3, c+.04), IRON, .01)
        for y in (b+.17, e-.17):
            for x in np.arange(a+.45, d, .9):
                r.tube((x, y, c), (x, y, c+.42), .04, STEEL, 8)
                r.tube((x, y, c+.42), (x, y, c+.48), .16, RED, 12, True)
        for x in (a+.5, a+1.5, d-.6):
            r.tube((x, (b+e)/2+.2, f), (x, (b+e)/2+.2, f+.02), .13, WHITE, 14, True)
    elif role == 'Bunk':
        for z in (c+.25, c+1.4):
            r.block((a, b, z-.12), (d, e, z), 'plate', .02)
            r.block((a+.04, b+.04, z), (d-.04, e-.04, z+.14), WHITE, .04)
            r.block((a+.04, b+.7, z+.05), (d-.04, e-.04, z+.17), 6, .04)
            r.block((a+.14, b+.1, z+.12), (d-.14, b+.48, z+.22), WHITE, .05)
        for x in (a+.03, d-.03):
            for y in (b+.03, e-.03):
                r.block((x-.03, y-.03, c), (x+.03, y+.03, f), STEEL)
        r.block((a, b, f-.25), (d, b+.04, f), 'plate')
    else:   # a bridge console: a sloped desk facing aft, screens, a hood
        r.block((a+.35, b, c), (d, e, c+.95), 'plate', .03)
        r.block((a+.1, b+.04, c+.72), (a+.4, e-.04, c+.9), IRON, .02)
        for y0, y1 in zip(np.linspace(b, e, 4)[:-1], np.linspace(b, e, 4)[1:]):
            q = [(a+.5, y0+.06, c+.97), (a+.5, y1-.06, c+.97), (a+.72, y1-.06, f-.05), (a+.72, y0+.06, f-.05)]
            r.bar(((a+.86), y0+.04, c+1.1), ((a+.86), y1-.04, c+1.1), .24, .34, IRON, .02)
            r.block((a+.735, y0+.1, c+.98), (a+.745, y1-.1, c+1.24), 6)
            for k in range(5):
                r.block((a+.4, y0+.16+k*.16, c+.95), (a+.5, y0+.24+k*.16, c+.975), (RED, LAMP, GOLD, LAMP, STEEL)[k])
        r.tube((a+.12, (b+e)/2, c+.8), (a+.06, (b+e)/2, c+.8), .2, STEEL, 16)


# ------------------------------------------------------------------------------------------------ deck gear
def bitts(p):
    (a, b, c), (d, e, f) = p['min'], p['max']
    r = gear['navy']
    y = (b+e)/2
    r.block((a, b, c), (d, e, c+.09), 'plate', .02)
    for x in (a+.35, d-.35):
        r.tube((x, y, c+.09), (x, y, f-.05), .19, 'plate', 16, True)
        r.tube((x, y, f-.07), (x, y, f), .24, GOLD, 16, True)
        for z in (.24, .33, .42):
            r.tube((x, y, c+z-.04), (x, y, c+z+.04), .225, WHITE, 14, True)
    r.tube((a+.35, y+.2, c+.2), (d-.35, y-.2, c+.26), .035, WHITE, 6)


def vent(p):
    (a, b, c), (d, e, f) = p['min'], p['max']
    x, y = (a+d)/2, (b+e)/2
    r = gear['white']
    r.tube((x, y, c), (x, y, c+.1), .42, 'plate', 16, True)
    r.tube((x, y, c+.1), (x, y, f-.45), .26, 'plate', 16)
    r.tube((x, y, f-.5), (x, y, f-.08), .44, 'plate', 16, True)
    r.tube((x, y, f-.08), (x, y, f), .34, 'plate', 16, True)
    for k in range(3):
        r.tube((x, y, f-.44+k*.11), (x, y, f-.4+k*.11), .447, DARK, 16)
    r.tube((x+.26, y, c+.8), (x+.4, y, c+.8), .025, STEEL, 6)
    r.tube((x+.4, y-.0, c+.8), (x+.42, y, c+.8), .13, RED, 12, True)


def winch(p, big=False):
    lo, hi = Vector(p['min']), Vector(p['max'])
    r = gear['navy']
    ax = 0 if hi.x-lo.x > hi.y-lo.y else 1
    q = (lambda s, t, z: Vector((s, t, z))) if ax == 0 else (lambda s, t, z: Vector((t, s, z)))
    L, W, H = hi[ax]-lo[ax], hi[1-ax]-lo[1-ax], hi.z-lo.z
    at = lambda s, t, z: q(lo[ax]+s, lo[1-ax]+t, lo.z+z)
    def blk(a, b, skin='plate', e=0.):
        a, b = at(*a), at(*b)
        r.block([min(i, j) for i, j in zip(a, b)], [max(i, j) for i, j in zip(a, b)], skin, e)
    m = W*.5
    rad = min(H*.5, W*.42)
    axis = rad+.12
    for t in (.12, W-.12-.16):
        blk((0, t, 0), (L, t+.16, .14), 'plate', .02)
    d0, d1 = L*.24, L*.76
    r.tube(at(.05, m, axis), at(L-.05, m, axis), .07, STEEL, 10, True)
    for s in (d0, d1):
        r.tube(at(s-.03, m, axis), at(s+.03, m, axis), rad, 'plate', 22, True)
        for sg in (-1, 1):
            r.bar(at(s-(.12 if s == d0 else -.12), m+sg*W*.36, .1), at(s-(.12 if s == d0 else -.12), m, axis+.1), .1, .14, 'plate')
    # rope laid on the drum in turns
    n = int((d1-d0-.08)/.075)
    r.tube(at(d0, m, axis), at(d1, m, axis), rad*.62, IRON, 18)
    for k in range(n):
        s = d0+.075+k*.075
        r.tube(at(s-.03, m, axis), at(s+.03, m, axis), rad*.68, GOLD if big else WHITE, 14)
    # gearbox and motor one end, the warping head the other
    blk((0.02, m-W*.24, .12), (d0-.2, m+W*.24, min(H, axis+rad*.7)), 'plate', .05)
    r.tube(at(d0-.34 if L < 2.3 else .3, m+W*.24, axis*.8), at(d0-.34 if L < 2.3 else .3, W-.04, axis*.8), .15, STEEL, 12, True)
    r.tube(at(d1+.18, m, axis), at(L-.04, m, axis), rad*.42, STEEL, 16, True)
    r.tube(at(L-.1, m, axis), at(L-.02, m, axis), rad*.55, STEEL, 16, True)
    r.tube(at(d0-.1, .1, .5), at(d0-.1, .1, min(H, 1.05)), .02, STEEL, 6)
    r.tube(at(d0-.1, .1, min(H, 1.05)-.06), at(d0-.1, .1, min(H, 1.05)), .04, RED, 8, True)


# ------------------------------------------------------------------------------------------------ all of it
def build():
    shell()
    lining()
    crew_house()
    for p in PIECES:
        role, lo, hi = p['role'], p['min'], p['max']
        cold = lo[2] >= 12.69 and lo[0] > COLD[0] and hi[0] < COLD[2] and lo[1] > COLD[1]-.1 and hi[1] < COLD[3]
        inside = lo[0] >= HOUSE[0]-.1 and hi[0] <= 140 and lo[1] >= 66
        if cold or role in ('Hull', 'ShipEnd', 'BlankBox', 'FrameBar') or role.startswith(('Stack', 'Equipment', 'Sign', 'Opening')):
            continue
        if role.startswith('Fit('):
            kind = role[4:].split(',')[0]
            if lo[2] < 11.9:
                continue
            {'Bitts': bitts, 'Vent': vent, 'Winch': winch, 'Windlass': lambda q: winch(q, True)}.get(kind, lambda q: None)(p)
        elif role == 'Plating':
            if inside and lo[1] >= 70 and hi[1] <= 90:
                solid(house['navy'], lo, hi, 'tbwsn')
            elif hi[2] == MAIN:
                upper(p)
                ceiling(p)
            elif hi[2] == TWEEN:
                tween(p)
                ceiling(p)
            elif hi[2] == 12.7:
                grating(decks, p)
            else:
                solid(hold['white'], lo, hi)
        elif role == 'Bulkhead':
            if lo[0] == 193.8:
                cross_wall(p)
            elif inside:
                wall(house, p)
        elif role.startswith('Wall('):
            wall(house if inside else hold if hi[2] < 12 else decks, p)
        elif role == 'Window':
            pane(house if inside else hold if hi[2] < 12 else decks, p)
        elif role == 'FlatRoof':
            solid(decks['white'], lo, hi, 't')
            flat(decks['grey'], lo[0], lo[1], hi[0], hi[1], hi[2])
        elif role in ('Stair', 'Gangway'):
            low = hi[2] <= 12
            stairs(hold if low and lo[2] < 11 and lo[2] > 1 else house if inside else decks, p)
        elif role == 'StoreRail':
            rail(hold if hi[2] < 11 and lo[2] > 1 else decks, p)
        elif role == 'Rail':
            if lo[2] < 0:
                if hi[0]-lo[0] > 5:
                    rail(decks, {'min': (155., 63.4, 12.), 'max': (158.5, 63.5, 13.05)})
                else:
                    rail(decks, p, 0.)
            elif lo[0] < 255:
                rail(decks, p, FORE if hi[2] > 14 else MAIN)
        elif role == 'ShipCover':
            hatch(p)
        elif role == 'Forecastle':
            forecastle(p)
        elif role in ('Landing', 'AccomDeck'):
            grating(house if inside else decks, p)
            if role == 'AccomDeck':
                z = hi[2]
                gaps = {14.8: [(70., 85.1), (88.5, 90.)], 17.6: [(70., 85.)]}[z]
                for y0, y1 in gaps:
                    house['gold'].rail((hi[0]-.05, y0+.05, z), (hi[0]-.05, y1-.05, z), 1.02)
        elif role in ('MessTable', 'Bunk', 'Console'):
            furniture(p, role)
        else:
            raise SystemExit(f'nothing draws {role}')


def glass():
    mat = cr.b1.bc.material('Ship_glass', (.10, .22, .26), .08)
    bs = cr.b1.bc._principled(mat)
    bs.inputs['Alpha'].default_value = .28
    mat.surface_render_method = 'BLENDED'
    mat.use_backface_culling = False
    return mat


if __name__ == '__main__':
    build()
    s = cr.sheet()
    dy, dx = np.gradient(s['relief']*1.3)
    norm = np.dstack((-dx, -dy, np.ones_like(dx)))
    norm /= np.linalg.norm(norm, axis=-1, keepdims=True)
    relief = picture('Crane_relief', .5+.5*norm, False)
    surface = picture('Crane_surface', np.dstack((np.ones_like(dx), s['rough'], s['metal'])), False)
    skins = {}
    total = 0
    for part, rigs in PARTS.items():
        for paint, rig in rigs.items():
            if paint not in skins:
                skins[paint] = glass() if paint == 'glass' else cr.skin(paint, dict(s, rust=s['rust']*RUST.get(paint, .8)), relief, surface)
            me = rig.mesh(f'{part}_{paint}', [skins[paint]])
            tris = sum(len(p.vertices)-2 for p in me.polygons)
            print(part, paint, tris, 'triangles')
            total += tris
            scene.collection.objects.link(bpy.data.objects.new(f'Sanderling_{part}_{paint}', me))
    print('all', total, 'triangles')
    assert total < 220000, total
    out = ROOT/'game/assets/maps/harbour_front/ship.glb'
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/'ship.blend'), compress=True)
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_apply=True, export_yup=True,
                              export_tangents=True, export_vertex_color='ACTIVE')
