"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/harbour_front/cranes.py

Harbour Front's cranes: the block's two yard gantries and the two quay cranes over the ship.
The game stands them where its own crane parts are (art/src/cranes.rs) and moves them on the port's clock, so every
outline here follows port.rs (`gantry`) and scenery.rs (`STS_*`): the cranes block, clear and hold what they did.

  YardFrame    legs, bogies and girders; origin on the ground in the middle of the frame
  YardTrolley  trolley and cab; origin at the girders' undersides under the trolley's middle
  WestFrame, WestTrolley, WestRopes  the same for the smaller crane over the west yard, whose rails run east and west
  QuayFrame    a whole quay crane; origin at (its x, 0, 0) of the map
  QuayTrolley  trolley, machinery and cab; origin at the boom's top
  Spreader     along x, origin in the middle of its underside
  YardRopes, QuayRopes  one metre long, down from the origin; the game stretches them
"""
from pathlib import Path
from math import sin, cos, pi, ceil
import sys
import bpy
import numpy as np
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import vertex_tint
import boxes as bx
from boxes import b1, picture, stamp
from berth_one import clamp, tint, chalk, charcoal

ROOT = HERE.parents[2]
scene = bpy.context.scene
rng = np.random.default_rng(62)
b1.rng = rng

# The sheet: 8 m by 8 m, repeating along u. Plate, lettering, hazard stripes, deck, then the swatches.
SPAN, N = 8., 1024
PLATE, MARKS, HAZARD, DECK, SWATCH = 0., 4., 5.2, 6., 7.
SWATCHES = [((.40, .41, .41), .38, .7), ((.085, .096, .108), .52, .45), ((.03, .033, .04), .85, 0.),
            ((.86, .43, .04), .45, .1), ((.78, .78, .74), .5, .05), ((.80, .13, .04), .4, .1),
            ((.035, .10, .125), .1, .1), ((1., .93, .74), .3, 0.)]
STEEL, IRON, DARK, GOLD, WHITE, RED, GLASS, LAMP = range(8)
PAINTS = {'yellow': ((250, 192, 44), charcoal), 'blue': ((84, 150, 206), chalk)}
MARK = {'port': (.15, 4.6), 'swl': (5.05, 2.75)}      # u and width on the lettering band


def noise(shape, nx, ny):
    """Value noise that joins up with itself along both ways, so the paint repeats without a seam."""
    g = rng.random((ny, nx), dtype='f')
    def axis(size, cells):
        t = np.arange(size, dtype='f')*(cells/size)
        i = t.astype('i')
        f = t-i
        return i, (i+1) % cells, f*f*(3-2*f)
    i, j, f = axis(shape[0], ny)
    p = g[i]+(g[j]-g[i])*f[:, None]
    i, j, f = axis(shape[1], nx)
    return p[:, i]+(p[:, j]-p[:, i])*f


def sheet():
    shape = (N, N)
    v, u = np.indices(shape, dtype='f')
    x, y = (u+.5)*SPAN/N, (v+.5)*SPAN/N
    grit = rng.random(shape, dtype='f')-.5
    n = lambda a, b: noise(shape, round(SPAN/a), round(SPAN/b))-.5
    chip = n(.045, .045)*.6+n(.11, .1)*.42+.25*grit
    wash = n(1.3, .8)*.7+n(.32, .3)*.45
    run = n(.6, .05)*.6+n(1.4, .2)*.4
    plate = y < MARKS
    deck = (y >= DECK) & (y < SWATCH)
    # welded plates: a seam every two metres along the part, a bead of rust in some of them
    seam = abs((x+1.) % 2.-1.)
    bead = clamp((.022-seam)*90)*plate
    shade = 1.+.10*wash+.08*run+.03*grit-.16*bead
    rust = clamp((chip+.34*wash-.47)*13)+clamp((.05-seam+.10*chip)*16)*clamp((wash+.02)*5)*plate
    tread = ((np.sin((x+y)*2*pi/.125) > .72) ^ (np.sin((x-y)*2*pi/.125) > .72)) & deck
    relief = .05*grit+.07*chip+.22*bead-.2*clamp(rust)+.28*tread
    rough = clamp(.5+.08*grit+.1*wash+.25*clamp(rust))
    metal = .1+.3*clamp(rust)
    sw = np.where(y >= SWATCH, np.clip(x, 0, 7).astype(int), -1)
    relief = np.where(sw >= 0, 0., relief)
    for i, (_, a, b) in enumerate(SWATCHES):
        rough[sw == i], metal[sw == i] = a, b
    return dict(x=x, y=y, chip=chip, wash=wash, shade=shade, rust=clamp(rust), relief=relief, rough=rough,
                metal=metal, sw=sw, deck=deck, tread=tread)


def skin(name, s, relief, surface):
    body, ink = PAINTS[name]
    x, y = s['x'], s['y']
    col = np.array(body, 'f')/255.*.93
    rgb = s['shade'][:, :, None]*col
    wear = clamp(1.3+2.0*s['chip']+.6*s['wash'])
    band = (y >= MARKS) & (y < HAZARD)
    for text, (u, w) in (('LISLE PORT', MARK['port']), ('SWL 40 T', MARK['swl'])):
        tint(rgb, (stamp(x, y, u, MARKS+.2, w, .8, text) & band)*wear, ink)
    hz = (y >= HAZARD) & (y < DECK)
    rgb = np.where(hz[:, :, None], s['shade'][:, :, None]*np.where(((x+y) % .8 < .4)[:, :, None], (.95, .70, .12), (.13, .14, .15)), rgb)
    rgb = np.where(s['deck'][:, :, None], s['shade'][:, :, None]*np.where(s['tread'][:, :, None], (.47, .49, .50), (.33, .35, .37)), rgb)
    tint(rgb, s['rust']*.9, (.44, .215, .125))
    for k, (c, _, _) in enumerate(SWATCHES):
        rgb[s['sw'] == k] = [(v*12.92 if v < .0031308 else 1.055*v**(1/2.4)-.055) for v in c]
    mat = b1.bc.material('Crane_'+name, (1, 1, 1), .6)
    nt = mat.node_tree
    bs = b1.bc._principled(mat)
    def tex(im, at):
        nd = nt.nodes.new('ShaderNodeTexImage')
        nd.image, nd.location = im, at
        return nd.outputs[0]
    nt.links.new(tex(picture(f'Crane_{name}_albedo', rgb, True), (-780, 440)), bs.inputs['Base Color'])
    nm = nt.nodes.new('ShaderNodeNormalMap')
    nt.links.new(tex(relief, (-780, 50)), nm.inputs['Color'])
    nt.links.new(nm.outputs[0], bs.inputs['Normal'])
    ch = nt.nodes.new('ShaderNodeSeparateColor')
    nt.links.new(tex(surface, (-780, -320)), ch.inputs[0])
    nt.links.new(ch.outputs[1], bs.inputs['Roughness'])
    nt.links.new(ch.outputs[2], bs.inputs['Metallic'])
    return mat


class Rig(bx.Build):
    """Parts in metres. A `skin` is a band of the sheet ('plate', 'hazard', 'deck') or a swatch's number."""
    def face(self, pts, out, along, across, skin):
        pts = [Vector(p) for p in pts]
        if not isinstance(skin, str):
            c = pts[0]
            uv = [(skin+.5+.12*(-1 if i in (0, 3) else 1), SWATCH+.5+.12*(-1 if i < 2 else 1)) for i in range(len(pts))]
        else:
            base, high = {'plate': (PLATE, 3.9), 'hazard': (HAZARD, .78), 'deck': (DECK, .96)}[skin]
            vs = [p.dot(across) for p in pts]
            lo, hi = min(vs), max(vs)
            size = max(hi-lo, 1e-4)
            fit = min(1., high/size)
            slack = high-size*fit
            shift = slack*((abs(lo*7.31+pts[0].dot(along)*3.17+out[0]*1.3) % 1))
            uv = [(p.dot(along), base+.01+shift+(w-lo)*fit) for p, w in zip(pts, vs)]
        self.put(pts, out, uv)

    def put(self, pts, out, uv):
        pts = [Vector(p) for p in pts]
        n = (pts[1]-pts[0]).cross(pts[2]-pts[0])
        if n.length < 1e-9 and len(pts) > 3:
            n = (pts[2]-pts[0]).cross(pts[3]-pts[0])
        if n.dot(Vector(out)) < 0:
            pts, uv = pts[::-1], uv[::-1]
        k = len(self.v)
        self.v += pts
        self.f.append(tuple(range(k, k+len(pts))))
        self.uv += [(a/SPAN, b/SPAN) for a, b in uv]

    def bar(self, a, b, w, h, skin='plate', r=0., up=(0, 0, 1), ends=True):
        """A box section from a to b, `w` across and `h` in the `up` direction, its long edges cut back by r."""
        a, b = Vector(a), Vector(b)
        d = (b-a).normalized()
        up = Vector(up)
        if abs(d.dot(up)) > .98:
            up = Vector((0, 1, 0)) if abs(d.y) < .9 else Vector((1, 0, 0))
        s = d.cross(up).normalized()
        t = s.cross(d).normalized()
        w, h = w/2, h/2
        if r:
            ring = [(w, -h+r), (w, h-r), (w-r, h), (-w+r, h), (-w, h-r), (-w, -h+r), (-w+r, -h), (w-r, -h)]
        else:
            ring = [(w, -h), (w, h), (-w, h), (-w, -h)]
        pts = [s*p+t*q for p, q in ring]
        for i, p in enumerate(pts):
            q = pts[(i+1) % len(pts)]
            e = (q-p).normalized()
            self.face([a+p, a+q, b+q, b+p], p+q, d, e, skin)
        if ends:
            for c, sgn in ((a, -1), (b, 1)):
                self.face([c+p for p in pts], d*sgn, s, t, skin)

    def block(self, lo, hi, skin='plate', r=0.):
        lo, hi = Vector(lo), Vector(hi)
        size = hi-lo
        ax = max(range(3), key=lambda i: size[i])
        a, b = (lo+hi)/2, (lo+hi)/2
        a[ax], b[ax] = lo[ax], hi[ax]
        up = Vector((0, 0, 1)) if ax != 2 else Vector((0, 1, 0))
        w, h = (size[1], size[2]) if ax == 0 else (size[0], size[2]) if ax == 1 else (size[0], size[1])
        self.bar(a, b, w, h, skin, r, up)

    def tube(self, a, b, r, skin=STEEL, sides=8, ends=False):
        a, b = Vector(a), Vector(b)
        d = (b-a).normalized()
        q = d.to_track_quat('Z', 'Y')
        ring = [q @ Vector((cos((i+.5)*2*pi/sides)*r, sin((i+.5)*2*pi/sides)*r, 0)) for i in range(sides)]
        for i, p in enumerate(ring):
            n = ring[(i+1) % sides]
            self.face([a+p, a+n, b+n, b+p], p+n, d, (n-p).normalized(), skin)
        if ends:
            for c, s in ((a, -1), (b, 1)):
                self.face([c+p for p in ring], d*s, q @ Vector((1, 0, 0)), q @ Vector((0, 1, 0)), skin)

    def mark(self, p, right, up, out, w, h, which):
        """Lettering lying on a face: the band's words, `w` by `h` metres from the lower left corner p."""
        p, right, up = Vector(p), Vector(right), Vector(up)
        u, size = MARK[which]
        u0, u1, v0, v1 = u-.08, u+size+.08, MARKS+.12, MARKS+1.08
        self.put([p, p+right*w, p+right*w+up*h, p+up*h], out, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)])

    def rail(self, a, b, up=1.05, step=1.9, toe=True, skin='plate'):
        """A hand rail from a to b on a deck: posts, two rails and a toe board."""
        a, b = Vector(a), Vector(b)
        n = max(1, round((b-a).length/step))
        z = Vector((0, 0, 1))
        for i in range(n+1):
            p = a.lerp(b, i/n)
            self.tube(p, p+z*up, .028, skin, 5)
        for h in (.55, up):
            self.tube(a+z*h, b+z*h, .028 if h > .6 else .02, skin, 5)
        if toe:
            self.bar(a+z*.07, b+z*.07, .015, .14, skin, ends=False)

    def ladder(self, x, y, z0, z1, out, cage=True):
        """Rungs up a face that looks along `out` (a unit x or y), its hoops from 2.4 m up."""
        out = Vector(out)
        side = Vector((-out.y, out.x, 0))
        o = Vector((x, y, 0))
        z = Vector((0, 0, 1))
        for s in (-.23, .23):
            self.bar(o+side*s+z*z0, o+side*s+z*z1, .05, .02, STEEL, up=out, ends=False)
        k = z0+.25
        while k < z1-.05:
            self.tube(o-side*.23+z*k, o+side*.23+z*k, .014, STEEL, 4)
            k += .3
        k = z0+.3
        while k < z1:
            for s in (-.2, .2):
                self.bar(o+side*s+z*k-out*.16, o+side*s+z*k, .04, .03, STEEL, ends=False)
            k += 2.4
        if cage:
            hoop = [side*(cos(t)*.36)+out*(.05+sin(t)*.62) for t in [pi*i/6 for i in range(7)]]
            hoops = []
            k = z0+1.6
            while k < z1-.2:
                hoops.append(k)
                k += 1.2
            for k in hoops:
                for p, q in zip(hoop, hoop[1:]):
                    self.bar(o+p+z*k, o+q+z*k, .012, .05, STEEL, ends=False)
            for p in hoop[1:-1:2]:
                self.bar(o+p+z*hoops[0], o+p+z*hoops[-1], .03, .012, STEEL, up=out, ends=False)

    def pane(self, lo, hi):
        """Clear glass lying between two corners."""
        self.clear(lambda: self.block([min(i, j) for i, j in zip(lo, hi)], [max(i, j) for i, j in zip(lo, hi)], GLASS))

    def pane_bar(self, a, b, w, out):
        """Clear glass standing from a up to b, `w` wide, facing `out`."""
        self.clear(lambda: self.bar(a, b, w, .008, GLASS, up=out, ends=False))

    def clear(self, draw):
        self.glass = getattr(self, 'glass', set())
        k = len(self.f)
        draw()
        self.glass.update(range(k, len(self.f)))

    def bolts(self, c, a, b, out, r=.03):
        """Four bolt heads round c, at +-a and +-b."""
        c, a, b, out = Vector(c), Vector(a), Vector(b), Vector(out)
        for i in (-1, 1):
            for j in (-1, 1):
                p = c+a*i+b*j
                self.tube(p, p+out*.025, r, IRON, 6, True)

    def flood(self, p, d):
        """A work light: housing, visor and lens, looking along d."""
        p, d = Vector(p), Vector(d).normalized()
        self.bar(p-d*.1, p+d*.12, .56, .34, IRON, .03)
        self.bar(p+d*.115, p+d*.13, .48, .26, LAMP)
        self.bar(p-d*.1, p-d*.1+Vector((0, 0, .3)), .08, .05, STEEL, ends=False)

    def wheel(self, c, axis, r, w):
        """A rail wheel: a narrow bright tread between two flanges, its web and hub set in."""
        c, axis = Vector(c), Vector(axis)
        self.tube(c-axis*(w/2-.03), c+axis*(w/2-.03), r, STEEL, 24)
        for s in (-1, 1):
            a, b = sorted((s*(w/2-.03), s*w/2))
            self.tube(c+axis*a, c+axis*b, r+min(.035, r*.12), IRON, 24, True)
        self.tube(c-axis*(w/2+.02), c+axis*(w/2+.02), r*.4, STEEL, 14, True)

    def plate(self, o, along, across, pts, lo, hi, skin='plate'):
        """A cut steel plate standing along `along`: its outline (distance, height) counter-clockwise, first corner convex,
        from `lo` to `hi` across."""
        o, a, t, z = Vector(o), Vector(along), Vector(across), Vector((0, 0, 1))
        at = lambda p, k: o+a*p[0]+z*p[1]+t*k
        self.face([at(p, lo) for p in pts], -t, a, z, skin)
        self.face([at(p, hi) for p in pts], t, a, z, skin)
        for p, q in zip(pts, pts[1:]+pts[:1]):
            e = (a*(q[0]-p[0])+z*(q[1]-p[1])).normalized()
            out = a*(q[1]-p[1])-z*(q[0]-p[0])
            self.face([at(p, lo), at(q, lo), at(q, hi), at(p, hi)], out, e, t, skin)

    def pair(self, o, along, across, pts, inner, thick, skin='plate'):
        for s in (-1, 1):
            lo, hi = sorted((s*inner, s*(inner+thick)))
            self.plate(o, along, across, pts, lo, hi, skin)

    def bogie(self, o, along, across, reach, r, inner, pin, motor=0, skin='plate'):
        """Two flanged wheels at +-reach on the rail (its head .07 up) between deep side plates, a cap on each bearing,
        the pin it rocks on, and on the `motor` side its drive."""
        o, a, t = Vector(o), Vector(along), Vector(across)
        z = Vector((0, 0, 1))
        axle = .07+r
        end = reach+r*.62
        top = pin+.12
        self.pair(o, a, t, [(-end, axle-.09), (end, axle-.09), (end, axle+.13), (r*.75, top), (-r*.75, top), (-end, axle+.13)], inner, .05, skin)
        for s in (-1, 1):
            c = o+a*s*reach+z*axle
            self.wheel(c, t, r, .19)
            self.tube(c-t*inner, c+t*inner, r*.24, STEEL, 10)
            for q in (-1, 1):
                f = inner+.05
                self.tube(c+t*q*f, c+t*q*(f+.035), r*.5, GOLD, 16, True)
                self.tube(c+t*q*(f+.035), c+t*q*(f+.06), r*.27, IRON, 12, True)
                self.bolts(c+t*q*(f+.03), a*r*.27, z*r*.27, t*q, .014)
            e = o+a*s*(end-.03)+z*(axle+.02)
            self.bar(e-t*inner, e+t*inner, .05, .2, skin)
        self.tube(o+z*pin-t*(inner+.1), o+z*pin+t*(inner+.1), .075, STEEL, 12, True)
        if motor:
            f = inner+.05
            c = o+a*reach*.1+z*(axle+.06)
            self.bar(c+t*motor*f, c+t*motor*(f+.16), .34, .3, IRON, .03)
            self.tube(c+t*motor*(f+.09)+z*.12, c+t*motor*(f+.09)+z*.5, .1, WHITE, 12, True)
            self.tube(c+t*motor*(f+.09)+z*.5, c+t*motor*(f+.09)+z*.57, .11, IRON, 12, True)

    def stair(self, a, b, width, skin=GOLD):
        """A flight from a up to b (the middle of its foot and head), with rails on both sides."""
        a, b, z = Vector(a), Vector(b), Vector((0, 0, 1))
        d = b-a
        flat = Vector((d.x, d.y, 0)).normalized()
        side = Vector((-flat.y, flat.x, 0))
        for s in (-1, 1):
            o = side*s*width/2
            self.bar(a+o, b+o, .05, .22, skin, ends=False)
            for h in (.55, 1.05):
                self.tube(a+o+z*h, b+o+z*h, .022, skin, 5)
            for k in range(4):
                p = a.lerp(b, k/3)+o
                self.tube(p, p+z*1.05, .022, skin, 5)
        n = max(2, round(d.z/.26))
        for k in range(1, n):
            p = a.lerp(b, k/n)
            self.bar(p-side*width/2, p+side*width/2, .24, .035, 'deck', ends=False)


def yard_frame():
    m = Rig()
    lx, ly, top = 15., 4.4, 13.
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx*lx, sy*ly
            # the travel gear: a rocker over two bogies of two flanged wheels, driven from the outside, and buffers
            a, t = (0, 1, 0), (1, 0, 0)
            for s in (-1, 1):
                m.bogie((x, y+s*.665, 0), a, t, .32, .25, .15, .6, sx)
                m.block((x-.2, min(y+s*1.2, y+s*1.36), .5), (x+.2, max(y+s*1.2, y+s*1.36), .84), 'plate', .02)
                m.tube((x, y+s*1.36, .68), (x, y+s*1.45, .68), .15, IRON, 12, True)
                m.tube((x, y+s*1.45, .68), (x, y+s*1.5, .68), .11, RED, 12, True)
            m.pair((x, y, 0), a, t, [(-1.24, .52), (-.4, .52), (-.25, .64), (.25, .64), (.4, .52), (1.24, .52), (1.24, .78), (.6, .9), (-.6, .9), (-1.24, .78)], .27, .06)
            m.block((x-.27, y-1.2, .74), (x+.27, y+1.2, .78), 'plate')
            m.block((x-.4, y-.55, .78), (x+.4, y+.55, .9), 'plate', .02)
            m.tube((x-.38, y, .77), (x+.38, y, .77), .1, STEEL, 14, True)
            # the leg: saddle, stripes, column with its corner beads, flanged joints, capital
            m.block((x-.6, y-.6, .9), (x+.6, y+.6, 1.02), IRON, .015)
            m.bar((x, y, 1.02), (x, y, 2.1), 1.18, 1.18, 'hazard', .05, ends=False)
            m.bar((x, y, 2.1), (x, y, top-.5), 1.06, 1.06, 'plate', .06, ends=False)
            for z in (2.1, 5.2, 8.8, 12.4):
                m.block((x-.6, y-.6, z), (x+.6, y+.6, z+.07), 'plate', .01)
                m.block((x-.6, y-.6, z+.08), (x+.6, y+.6, z+.15), 'plate', .01)
                for k in (-.42, -.14, .14, .42):
                    for s in (-1, 1):
                        m.tube((x+k, y+s*.565, z-.035), (x+k, y+s*.565, z+.185), .024, IRON, 6, True)
                        m.tube((x+s*.565, y+k, z-.035), (x+s*.565, y+k, z+.185), .024, IRON, 6, True)
            m.block((x-.6, y-.6, top-.46), (x+.6, y+.6, top), 'plate', .03)
            for k in (-.3, .3):          # stiffening ribs under the capital
                for s in (-1, 1):
                    m.block((x+k-.02, y+s*.57-.03, 11.7), (x+k+.02, y+s*.57+.03, top-.44))
            # knee braces into the girders, on gusset plates
            for q, h, d in ((Vector((-sx*3.6, 0, 0)), 3.6, Vector((-sx, 0, 0))), (Vector((0, -sy*2.6, 0)), 2.6, Vector((0, -sy, 0)))):
                foot = Vector((x, y, top-h))+d*.4
                head = Vector((x, y, top+.06))+q
                m.bar(foot, head, .30, .34, 'plate', .03, ends=False)
                m.block(*[tuple(f(p, r) for p, r in zip(foot+d*.16, foot+d*.24)) for f in (lambda p, r: min(p, r)-.10, lambda p, r: max(p, r)+.10)], IRON, .02)
                m.bar(head-Vector((0, 0, .14))-d*.45, head-Vector((0, 0, .14))+d*.45, .4, .06, IRON)
            # a lamp over the lane, a cabinet and conduit on the inner face
            ix = x-sx*.6
            m.flood((ix-sx*.14, y, 6.5), (-sx*.75, 0, -.9))
            m.block((min(ix, ix+sx*.09)-(.16 if sx > 0 else 0), y-.3, 3.0), (max(ix, ix+sx*.09)+(0 if sx > 0 else .16), y+.3, 3.9), WHITE, .02)
            m.block((ix-sx*.17-.004, y-.02, 3.05), (ix-sx*.17+.004, y+.02, 3.85), DARK)
            m.tube((ix+sx*.02, y+.2, 3.9), (ix+sx*.02, y+.2, 12.5), .03, IRON, 6)
    for sx, sy in ((-1, -1), (1, 1)):        # one way up at each rail
        m.ladder(sx*(lx+.72), sy*ly, 3.4, 14.2, (sx, 0, 0))
    # the main girders: a box section on wide flanges, stiffened, with the walkway outside and the trolley's rail inside
    for sy in (-1, 1):
        y = sy*ly
        m.block((-15.6, y-.6, top), (15.6, y+.6, top+.07), 'plate')
        m.block((-15.58, y-.5, top+.07), (15.58, y+.5, top+.93), 'plate')
        m.block((-15.6, y-.6, top+.93), (15.6, y+.6, top+1.), 'plate')
        for k in range(1, 17):
            x = -15.6+k*31.2/17
            for s in (-1, 1):
                if not (s == sy and abs(x) < 5.):
                    m.block((x-.025, y+s*.55-.05, top+.07), (x+.025, y+s*.55+.05, top+.93))
        for x in (-7.8, 7.8):                 # splice plates
            for s in (-1, 1):
                m.block((x-.3, y+s*.51-.012, top+.14), (x+.3, y+s*.51+.012, top+.86))
                for q in (-.2, .2):
                    m.bolts((x+q, y+s*.52, top+.5), (.05, 0, 0), (0, 0, .24), (0, s, 0), .02)
        lo, hi = sorted((y+sy*.52, y-sy*.2))
        m.block((-15.4, lo, top+1.), (15.4, hi, top+1.02), 'deck')
        m.rail((-15.55, y+sy*.55, top+1.), (15.55, y+sy*.55, top+1.))
        ry = y-sy*.44
        m.block((-14.3, ry-.07, top+1.), (14.3, ry+.07, top+1.025), IRON)
        m.block((-14.3, ry-.035, top+1.025), (14.3, ry+.035, top+1.05), STEEL)
        for x in (-14.35, 14.35):
            m.block((x-.08, ry-.12, top+1.), (x+.08, ry+.12, top+1.38), 'hazard', .01)
        face = y+sy*.505
        r = (1, 0, 0) if sy < 0 else (-1, 0, 0)
        m.mark((-3.6 if sy < 0 else 3.6, face, top+.14), r, (0, 0, 1), (0, sy, 0), 4.4, .72, 'port')
        m.mark((1.4 if sy < 0 else -1.4, face, top+.14), r, (0, 0, 1), (0, sy, 0), 2.6, .72, 'swl')
        # the festoon's track with its loops of cable
        ty = y+sy*.72
        m.block((-14.6, ty-.04, top+.02), (14.6, ty+.04, top+.1), STEEL)
        for k in range(14):
            x = -14.2+k*1.05
            m.block((x-.03, min(ty, y), top+.0), (x+.03, max(ty, y), top+.03), IRON)
            pts = [(x+1.05*i/6, ty, top-.02-.75*sin(pi*i/6)) for i in range(7)]
            for p, q in zip(pts, pts[1:]):
                m.bar(p, q, .10, .025, DARK, ends=False)
    for sx in (-1, 1):          # end carriages, tied across the legs' tops
        x = sx*lx
        m.block((x-.5, -3.8, top), (x+.5, 3.8, top+.95), 'plate', .03)
        m.block((x-.55, -3.8, top+.95), (x+.55, 3.8, top+1.), 'deck')
        m.rail((x+sx*.55, -4.9, top+1.), (x+sx*.55, 4.9, top+1.))
        for y in (-2.4, 0, 2.4):
            m.block((x-.56, y-.025, top+.03), (x+.56, y+.025, top+.95))
        m.tube((x, 0, top+1.), (x, 0, top+1.3), .05, STEEL, 6)
        m.tube((x, 0, top+1.3), (x, 0, top+1.52), .11, RED, 8, True)
    return m


def cab(m, lo, hi, fwd, door):
    """A driver's cab somebody works in: a hollow box of posts and clear panes, a door left ajar, a window in the floor,
    the seat with its two consoles. `fwd` is the way the driver looks; `door` is the wall it is in ('back', or the side
    -1 or 1 to the driver's left), hinged at its rear."""
    lo, hi, f = Vector(lo), Vector(hi), Vector((*fwd, 0))
    t, z = Vector((-f.y, f.x, 0)), Vector((0, 0, 1))
    mid = (lo+hi)/2
    size = hi-lo
    long, wide, high = abs(size.dot(f)), abs(size.dot(t)), size.z
    o = Vector((mid.x, mid.y, lo.z))-f*long/2
    at = lambda u, v, h: o+f*u+t*v+z*h
    def box(u0, u1, v0, v1, h0, h1, skin=WHITE, r=0.):
        p, q = at(u0, v0, h0), at(u1, v1, h1)
        m.block([min(i, j) for i, j in zip(p, q)], [max(i, j) for i, j in zip(p, q)], skin, r)
    w = wide/2
    roof, dado = high-.13, .62
    # the floor round its window, the window's guard under it
    box(0, .95, -w, w, 0, .07, IRON)
    box(.95, long, -w, -w+.3, 0, .07, IRON)
    box(.95, long, w-.3, w, 0, .07, IRON)
    box(long-.1, long, -w+.3, w-.3, 0, .07, IRON)
    box(.04, .95, -w+.04, w-.04, .07, .08, 'deck')
    m.pane(at(.95, -w+.3, .05), at(long-.1, w-.3, .06))
    for k in range(4):
        v = -w+.42+k*(wide-.84)/3
        box(.95, long-.1, v-.012, v+.012, -.03, 0, STEEL)
    for q in (-1, 1):
        box(.05, long-.05, q*(w+.012)-.012, q*(w+.012)+.012, .1, .24, 'hazard')
    # the roof, its gutter, a visor over the front glass, the cooler and its grille
    box(-.05, long+.05, -w-.05, w+.05, roof, high, WHITE, .04)
    box(-.06, long+.06, -w-.06, w+.06, roof-.035, roof, IRON)
    box(long+.05, long+.26, -w-.02, w+.02, roof+.02, roof+.05, IRON)
    box(.12, .72, -.36, .36, high, high+.16, WHITE, .03)
    for k in range(5):
        box(.18+k*.11, .23+k*.11, -.37, .37, high+.04, high+.12, DARK)
    box(.25, long-.35, -.09, .09, roof-.08, roof-.035, IRON)
    box(.3, long-.4, -.06, .06, roof-.095, roof-.08, LAMP)
    def wall(p, d, n, span, gap, sill):
        """A wall from p along d, facing n: a dado, panes over it between bars, and a door's opening `gap`."""
        def slab(a, b, h0, h1, skin, d0=0., d1=.045):
            q = p+d*(a+b)/2+n*((d0+d1)/2-.045)
            m.bar(q+z*h0, q+z*h1, b-a, d1-d0, skin, up=n)
        for a in (0, span-.08):
            slab(a, a+.08, .07, roof, WHITE, -.035)
        for a, b in ((.08, gap[0]), (gap[1], span-.08)) if gap else ((.08, span-.08),):
            if b-a < .06:
                continue
            if sill > .2:
                slab(a, b, .07, sill, WHITE)
                slab(a, b, .1, sill-.05, STEEL, -.012, 0)
            slab(a, b, sill, sill+.045, IRON, -.03, .06)
            slab(a, b, roof-.08, roof-.035, IRON, -.01, .055)
            n_ = max(1, round((b-a)/.85))
            for i in range(1, n_):
                x = a+(b-a)*i/n_
                slab(x-.02, x+.02, sill+.045, roof-.08, WHITE)
            q = p+d*(a+b)/2-n*.02
            m.pane_bar(q+z*(sill+.045), q+z*(roof-.08), b-a, n)
        if gap:
            a, b = gap
            for e in (a-.03, b-.03):
                slab(e, e+.06, .07, roof-.035, IRON, -.03, .075)
            slab(a, b, roof-.12, roof-.035, IRON, -.03, .075)
            slab(a, b, .04, .085, STEEL, -.03, .1)
            # the leaf, a third open on its three hinges
            wd, h0, h1 = b-a-.07, .1, roof-.13
            swing = d*.80+n*.60
            face = n*.80-d*.60
            hinge = p+d*(a+.035)+n*.05
            def leaf(u0, u1, z0, z1, skin, thick=.04, off=0.):
                q = hinge+swing*(u0+u1)/2+face*off
                m.bar(q+z*z0, q+z*z1, u1-u0, thick, skin, up=face)
            leaf(0, wd, h0, .78, WHITE)
            leaf(.08, wd-.08, h0+.03, .3, STEEL, .008, .023)
            leaf(0, .07, .78, h1, WHITE)
            leaf(wd-.07, wd, .78, h1, WHITE)
            leaf(.07, wd-.07, h1-.08, h1, WHITE)
            m.pane_bar(hinge+swing*wd/2+z*.78, hinge+swing*wd/2+z*(h1-.08), wd-.14, face)
            for e in (-1, 1):
                q = hinge+swing*(wd-.11)+face*e*.05
                m.bar(q+z*.84, q+z*.99, .05, .03, IRON, up=face)
                m.tube(q+face*e*.02+z*.92, q+face*e*.02-swing*.13+z*.92, .012, STEEL, 6, True)
            for h in (.3, .95, h1-.2):
                m.tube(hinge+z*(h-.06), hinge+z*(h+.06), .024, STEEL, 8, True)
            for e in (a-.11, b+.11):        # something to hold on to
                if .02 < e < span-.02:
                    q = p+d*e+n*.09
                    m.tube(q+z*.75, q+z*1.45, .016, GOLD, 6)
                    for h in (.75, 1.45):
                        m.tube(q+z*h, q-n*.09+z*h, .016, GOLD, 6)
    back_gap = (wide/2-.36, wide/2+.36) if door == 'back' else None
    wall(at(0, w, 0), -t, -f, wide, back_gap, .95)
    for q in (-1, 1):
        wall(at(0, q*w, 0), f, t*q, long, (.1, .82) if door == q else None, dado)
    wall(at(long, -w, 0), t, f, wide, None, .11)
    # wipers on the front glass
    for q in (-1, 1):
        p = at(long+.02, q*w*.45, .2)
        m.tube(p, p+z*.62+t*q*.14, .01, DARK, 5)
        m.block(p-Vector((.04, .04, .03)), p+Vector((.04, .04, .05)), IRON)
    # the seat on its column, leaning over the floor window, and a console under each hand
    u = .78
    m.tube(at(u, 0, .08), at(u, 0, .40), .055, STEEL, 10)
    box(u-.2, u+.2, -.2, .2, .08, .1, IRON)
    box(u-.24, u+.26, -.235, .235, .40, .50, DARK, .03)
    m.bar(at(u-.22, 0, .50), at(u-.31, 0, 1.06), .44, .09, DARK, .03, up=f)
    m.bar(at(u-.315, 0, 1.08), at(u-.335, 0, 1.27), .26, .07, DARK, .02, up=f)
    m.bar(at(u-.26, -.12, .52), at(u-.265, -.12, 1.0), .03, .102, GOLD, up=f)
    for q in (-1, 1):
        v = q*.36
        box(u-.1, u+.4, v-.09, v+.09, .52, .70, IRON, .02)
        box(u-.06, u+.0, v-.05, v+.05, .08, .52, IRON)
        m.bar(at(u-.06, v, .715), at(u+.36, v, .725), .15, .02, STEEL)
        m.tube(at(u+.27, v, .72), at(u+.29, v-q*.01, .87), .012, STEEL, 6)
        m.tube(at(u+.288, v, .85), at(u+.295, v, .92), .026, DARK, 8, True)
        for i in range(3):
            for j in (-.035, .035):
                m.tube(at(u+.0+i*.07, v+j, .72), at(u+.0+i*.07, v+j, .738), .013, (RED, GOLD, WHITE)[(i+(j > 0)) % 3], 6, True)
    # the load's readout on an arm, a radio handset, the shift's clipboard, a flask, the extinguisher
    p = at(long-.34, w-.2, 0)
    m.tube(p+z*.62, p+z*1.0, .016, STEEL, 6)
    m.bar(p+z*1.0, p+z*1.24, .32, .05, IRON, .01, up=f*.8-t*.6)
    q = p-(f*.8-t*.6)*.027
    m.bar(q+z*1.02, q+z*1.22, .28, .004, GLASS, up=f*.8-t*.6)
    for i in range(3):
        r = q-(f*.8-t*.6)*.004
        m.bar(r+z*(1.055+i*.05), r+z*(1.07+i*.05), .2-.05*i, .003, LAMP, up=f*.8-t*.6)
    side = -1 if door != -1 else 1
    box(.95, 1.12, side*(w-.09), side*(w-.05), .78, 1.0, WHITE)
    box(.96, 1.11, side*(w-.10), side*(w-.09), .96, .99, IRON)
    box(.28, .38, side*(w-.13), side*(w-.05), .74, .98, IRON, .01)
    m.tube(at(.33, side*(w-.15), .75), at(.33, side*(w-.15), .95), .02, DARK, 8, True)
    e = at(.16, side*(w-.16), .08)
    m.tube(e, e+z*.4, .065, RED, 12, True)
    m.tube(e+z*.4, e+z*.48, .03, IRON, 8, True)
    m.tube(at(.5, side*(w-.12), .68), at(.5, side*(w-.12), .87), .04, STEEL, 10, True)


def landing(m, lo, hi, z, sides='', skin='plate'):
    """A platform on a channel frame, its top at z, with a hand rail along `sides` (of n, e, s, w)."""
    (x0, y0), (x1, y1) = lo, hi
    m.block((x0, y0, z-.035), (x1, y1, z), 'deck')
    for a, b in (((x0, y0), (x1, y0+.05)), ((x0, y1-.05), (x1, y1)), ((x0, y0+.05), (x0+.05, y1-.05)), ((x1-.05, y0+.05), (x1, y1-.05))):
        m.block((*a, z-.19), (*b, z-.035), skin)
    i = .035
    for k, a, b in (('s', (x0+i, y0+i), (x1-i, y0+i)), ('n', (x0+i, y1-i), (x1-i, y1-i)), ('w', (x0+i, y0+i), (x0+i, y1-i)), ('e', (x1-i, y0+i), (x1-i, y1-i))):
        if k in sides:
            m.rail((*a, z), (*b, z), up=1.02, step=1.1, skin=GOLD)


def flight(m, a, b, width, skin='plate'):
    """A steel stair from a up to b (the middles of its foot and head): channel stringers, plate treads with a worn
    yellow nose, hand rails that turn down at their ends. Its treads' middles lie on the line from a to b."""
    a, b, z = Vector(a), Vector(b), Vector((0, 0, 1))
    d = b-a
    run = Vector((d.x, d.y, 0))
    f = run.normalized()
    side = Vector((-f.y, f.x, 0))
    k = d.z/run.length
    for s in (-1, 1):
        o = side*s*(width/2-.025)
        lift = -z*.10
        m.bar(a+o+lift, b+o+lift, .02, .24, skin, ends=False)
        for h in (-.215, .015):
            q = o-side*s*.02
            m.bar(a+q+z*h, b+q+z*h, .06, .018, skin, ends=False)
        r = side*s*(width/2-.03)
        n = max(2, round(run.length/1.15))
        for i in range(n+1):
            p = a+f*.12+(b-a-f*.2)*(i/n)
            p.z = a.z+k*(p-a).dot(f)
            m.tube(p+r, p+r+z*.98, .02, GOLD, 6)
        lo, hi = a+f*.12+z*k*.12+r, b-f*.08-z*k*.08+r
        m.tube(lo+z*.98-f*.05-z*k*.05, hi+z*.98+f*.03+z*k*.03, .025, GOLD, 8, True)
        m.tube(lo+z*.52, hi+z*.52, .017, GOLD, 6)
    n = ceil(d.z/.2)
    for i in range(n):
        p = a+d*((i+.5)/n)
        w = side*(width/2-.035)
        m.bar(p-w-z*.018, p+w-z*.018, run.length/n+.02, .036, 'deck', up=z, ends=False)
        q = p-f*(run.length/n/2-.012)+z*.002
        m.bar(q-w, q+w, .04, .008, GOLD, up=z, ends=False)


# The quay crane's stair tower (scenery `layout::tower`): its west side, the flights' foot and head, its east side, from
# the crane's middle; its two strips; how far a flight of the ground's rises.
TX, TY, TRISE = (-15.8, -14.6, -11., -9.8), (44.1, 45.15, 46.2), 2.72


def quay_tower(m):
    """One stair tower from the quay to the boom. Up to the walkway (13.6) it stands on the map's own flights and
    landings; from there a ladder behind a locked guard goes on to the rest, which nothing collides with."""
    x0, r0, r1, x1 = TX
    ya, ym, yb = TY
    top = LEG+.03
    lad = 2.83
    up = (top-13.6-lad)/8
    levels = []
    def lift(z, h, even):
        y = (ya+ym)/2 if even else (ym+yb)/2
        a, b = ((r0, y, z), (r1, y, z+h)) if even else ((r1, y, z), (r0, y, z+h))
        flight(m, a, b, ym-ya)
    for k in range(5):
        z = TRISE*k
        even = k % 2 == 0
        lift(z, TRISE, even)
        t = z+TRISE
        if k == 4:
            landing(m, (r1, ya), (x1, 45.4), t, 'es')
        elif even:
            landing(m, (r1, ya), (x1, yb), t, 'esn')
        else:
            landing(m, (x0, ya), (r0, yb), t, 'wsn')
        levels.append((t, even))
    # the ladder up the south side of the walkway's landing, behind its guard
    z = 13.6+lad
    for k in (-.22, .22):
        m.block((-10.4+k-.025, ya+.07, 13.62), (-10.4+k+.025, ya+.12, z+1.05), GOLD)
    for i in range(12):
        if 13.9+.28*i < z+.05:
            m.tube((-10.62, ya+.095, 13.9+.28*i), (-10.18, ya+.095, 13.9+.28*i), .016, GOLD, 6)
    m.block((-10.72, ya+.125, 13.7), (-10.08, ya+.15, 15.75), 'hazard')
    m.block((-10.2, ya+.15, 14.6), (-10.1, ya+.19, 14.75), STEEL)
    landing(m, (r1, ya+.72), (x1, yb), z, 'en')
    m.block((r1, ya, z-.035), (-10.72, ya+.72, z), 'deck')
    m.block((-10.08, ya, z-.035), (x1, ya+.72, z), 'deck')
    for x in ((r1+.035, -10.72), (-10.08, x1-.035)):
        m.rail((x[0], ya+.035, z), (x[1], ya+.035, z), step=1., skin=GOLD)
    m.rail((x1-.035, ya+.035, z), (x1-.035, ya+.72, z), step=.8, skin=GOLD)
    levels.append((z, True))
    for k in range(8):
        even = k % 2 == 1
        lift(z, up, even)
        z += up
        if k == 7:
            landing(m, (r1, ya), (x1, yb), z, 'sn')
        elif even:
            landing(m, (r1, ya), (x1, yb), z, 'esn')
        else:
            landing(m, (x0, ya), (r0, yb), z, 'wsn')
        levels.append((z, even))
    # its frame: three posts and the crane's own leg for the fourth, a tie at every landing, one brace in each bay
    s, n, w, e = ya-.07, yb+.07, x0+.07, x1-.07
    for p in ((w, s), (w, n), (e, s)):
        m.block((p[0]-.07, p[1]-.07, .05), (p[0]+.07, p[1]+.07, top+.02), 'plate', .012)
        m.block((p[0]-.17, p[1]-.17, .012), (p[0]+.17, p[1]+.17, .05), IRON)
        m.bolts((*p, .05), (.12, 0, 0), (0, .12, 0), (0, 0, 1), .018)
    was = None
    for t, east in levels:
        h = t-.26
        m.block((w, s-.04, h-.07), (e, s+.04, h+.07), 'plate')
        if not east:
            m.block((w-.04, s, h-.07), (w+.04, n, h+.07), 'plate')
        elif t > 14:
            m.block((e, yb-.3, h-.07), (x1+.02, yb+.12, h+.07), 'plate')       # a bracket off the leg
        else:
            m.block((x1-.16, yb-.06, h-.09), (x1+.0, yb+.02, h+.09), 'plate')
        if was is not None and t-was > 1.:
            a, b = ((w, was), (e, h)) if east else ((e, was), (w, h))
            m.bar((a[0], s-.045, a[1]+.1), (b[0], s-.045, b[1]-.08), .05, .09, 'plate', ends=False)
        was = h
    low = None
    for t, east in levels:
        if not east:
            if low:
                m.bar((w-.05, s, low+.1), (w-.05, n, t-.34), .09, .05, 'plate', up=(1, 0, 0), ends=False)
                m.bar((w-.06, n, low+.1), (w-.06, s, t-.34), .09, .05, 'plate', up=(1, 0, 0), ends=False)
            low = t-.26
    for t in (4., 9., 20., 27., 34.):        # lamps on the posts, over the landings
        m.block((w+.07, s-.02, t+.3), (w+.2, s+.1, t+.5), LAMP)
        m.block((w+.05, s-.04, t+.5), (w+.23, s+.12, t+.54), IRON)
    # over the leg's shoulder and up the last flight to the boom's walkway
    z1 = BOOM[1]-1.16
    landing(m, (x1, 45.35), (-8.75, 46.2), top, 's')
    flight(m, (-8.75, 45.77, top), (-6.25, 45.77, z1), .84)
    landing(m, (-6.25, 45.3), (-5.55, 46.24), z1, 'ns')
    for x in (-8.9, -7.2, -6.1):
        h = top if x < -8.8 else top+(z1-top)*(x+8.75)/2.5 if x < -6.3 else z1
        m.bar((x, 46.25, min(h-.5, LEG-.4)), (x, 45.5, h-.2), .08, .1, 'plate', ends=False)


def way_down(m, x0, x1, y0, y1, z, top, deck):
    """How the driver gets in: a walk out from the trolley's deck (its edge at x `deck`, its top at `top`), a caged ladder
    through its floor, and the platform outside the cab's back door."""
    c = (y0+y1)/2
    hole = y0+.78
    landing(m, (x0, y0), (x1, y1), z, 'ens')
    # the walk above, open round the ladder's head
    landing(m, (deck, hole), (x1, y1), top, 'en')
    m.block((x0-.05, y0, top-.035), (x0+.05, hole, top), 'deck')
    m.block((x1-.1, y0, top-.035), (x1, hole, top), 'deck')
    m.rail((x0, y0+.03, top), (x1-.03, y0+.03, top), step=.9, skin=GOLD)
    m.rail((x1-.035, y0+.03, top), (x1-.035, hole, top), step=.8, skin=GOLD)
    m.rail((x0, y0+.03, top), (x0, hole, top), step=.8, skin=GOLD)
    m.rail((deck, hole+.035, top), (x0, hole+.035, top), step=.9, skin=GOLD)
    mid = (x0+x1)/2
    for k in (-.21, .21):
        m.block((mid+k-.02, y0+.05, z), (mid+k+.02, y0+.1, top+1.0), GOLD)
    k = z+.28
    while k < top:
        m.tube((mid-.21, y0+.075, k), (mid+.21, y0+.075, k), .015, GOLD, 6)
        k += .28
    # what carries the platform: hangers from the walk to its outer corners
    for y in (y0+.04, y1-.04):
        m.block((x1-.08, y-.04, z-.15), (x1, y+.04, top-.03), 'plate')
        m.bar((x1-.04, y, z+1.1), (x0+.03, y, top-.2), .05, .07, 'plate', ends=False)
    m.block((mid-.24, y1-.02, z+.35), (mid+.24, y1+.01, z+.6), 'hazard')


def yard_trolley():
    m = Rig()
    t, d = 1.3, 3.8           # half width along x, half depth across the gap
    for x in (-t+.25, t-.25):
        m.block((x-.25, -d, .02), (x+.25, d, .12), 'plate')
        m.block((x-.2, -d, .12), (x+.2, d, .88), 'plate')
        m.block((x-.25, -d, .88), (x+.25, d, .98), 'plate')
        for y in (-2.9, -1.4, 0, 1.4, 2.9):
            m.block((x-.24, y-.02, .12), (x+.24, y+.02, .88))
    for y in (-d+.2, -1.3, 1.3, d-.2):
        m.block((-t+.45, y-.16, .12), (t-.45, y+.16, .85), 'plate', .02)
    m.block((-t+.05, -d+.05, .98), (t-.05, d-.05, 1.), 'deck')
    for s in (-1, 1):
        # trucks on the girders' rails
        y = s*(d+.16)
        m.block((-1.42, y-.2, 1.2), (1.42, y+.2, 1.5), 'plate', .03)
        for x in (-1.02, 1.02):
            m.wheel((x, y, 1.19), (0, 1, 0), .14, .12)
            m.block((x-.12, min(s*(d-.3), y), 1.), (x+.12, max(s*(d-.3), y), 1.22), 'plate')
        for x in (-1.42, 1.42):
            q = 1 if x > 0 else -1
            m.tube((x, y, 1.34), (x+q*.1, y, 1.34), .09, RED, 8, True)
        # a grooved drum with the rope wound on it, between bearings, and its motor
        yy = s*2.35
        m.tube((-.78, yy, 1.42), (.78, yy, 1.42), .33, STEEL, 16)
        for k in range(12):
            x = -.66+k*.12
            m.tube((x-.028, yy, 1.42), (x+.028, yy, 1.42), .36, IRON, 14, True)
        for x in (-.86, .86):
            m.tube((x-.05, yy, 1.42), (x+.05, yy, 1.42), .46, 'plate', 16, True)
            m.block((x-.08, yy-.3, 1.), (x+.08, yy+.3, 1.42), IRON, .02)
        for x in (-.6, .6):
            for q in (-.26, .26):     # sheaves under the frame, over the four ropes
                m.tube((x+q*.35-.04, s*2.4, .1), (x+q*.35+.04, s*2.4, .1), .24, IRON, 14, True)
    m.block((-.5, -1.05, 1.), (.5, .2, 1.72), WHITE, .05)
    for k in range(6):
        m.block((-.51, -.95+k*.17, 1.2), (.51, -.88+k*.17, 1.56), DARK)
    m.tube((0, .3, 1.35), (0, 1.35, 1.35), .27, IRON, 12, True)
    for k in range(8):
        m.tube((0, .42+k*.1, 1.35), (0, .45+k*.1, 1.35), .30, STEEL, 12, True)
    for s in (-1, 1):
        m.rail((-1.2, s*3.35, 1.), (1.2, s*3.35, 1.), toe=False)
    # the cab under the trolley's east side, on two hangers
    cab(m, (.9, -3.6, -2.1), (2.9, -1.6, -.24), (-1, 0), 'back')
    for y in (-3.3, -1.9):
        m.bar((1.15, y, -.24), (1.15, y, .1), .16, .16, 'plate', ends=False)
        m.bar((3.7, y, .9), (1.2, y, .3), .12, .12, 'plate', ends=False)
        m.bar((2.6, y, .5), (2.6, y, -.24), .12, .12, 'plate', ends=False)
        m.block((.9, y-.12, -.26), (2.75, y+.12, -.18), 'plate')
    way_down(m, 2.9, 3.78, -3.6, -1.6, -2.1, 1., 1.25)
    m.flood((1.9, -1.45, -1.9), (0, .3, -1))
    return m


# The west yard's crane (vetf_sim harbour_yard `CRANE_*`, `crane`): its x from its middle, y and z the map's.
WX, WY, WZ, WL, WSOUTH, WAXIS = 6.5, (20.2, 49.), (10., 11.), 1.2, 16.9, 52.5
SHORT = 6.06


def west_frame():
    m = Rig()
    c = WL/2
    hx = WX-c
    for sx in (-1, 1):
        for y, south in ((WY[0]+c, True), (WY[1]-c, False)):
            x = sx*hx
            m.block((x-c, y-c+.05, .66), (x+c, y+c-.05, 1.2), 'plate', .05)
            m.bogie((x, y, 0), (1, 0, 0), (0, 1, 0), .3, .25, .26, .56)
            for s in (-1, 1):
                m.bolts((x+s*WL*.23, y+s*(c-.05), .9), (.12, 0, 0), (0, 0, .13), (0, s, 0), .024)
                m.tube((x+s*(c-.02), y, .9), (x+s*(c+.05), y, .9), .15, IRON, 10, True)
                m.tube((x+s*(c+.05), y, .9), (x+s*(c+.09), y, .9), .11, RED, 10, True)
            m.bar((x, y, 1.2), (x, y, 2.4), WL-.04, WL-.04, 'hazard', .05, ends=False)
            m.bar((x, y, 2.4), (x, y, WZ[0]-.45), WL-.14, WL-.14, 'plate', .06, ends=False)
            for z in (2.4, 6.):
                for d in (0, .08):
                    m.block((x-c, y-c, z+d), (x+c, y+c, z+d+.07), 'plate', .01)
                for k in (-.36, 0, .36):
                    for s in (-1, 1):
                        m.tube((x+k, y+s*(c-.035), z-.035), (x+k, y+s*(c-.035), z+.185), .024, IRON, 6, True)
                        m.tube((x+s*(c-.035), y+k, z-.035), (x+s*(c-.035), y+k, z+.185), .024, IRON, 6, True)
            m.block((x-c, y-c, WZ[0]-.45), (x+c, y+c, WZ[0]), 'plate', .03)
            braces = [(Vector((0, 3.4 if south else -3.4, 0)), 3.)]
            braces.append((Vector((0, WSOUTH+.5-y, 0)), 2.6) if south else (Vector((-sx*3., 0, 0)), 2.6))
            for q, h in braces:
                d = q.normalized()
                foot, head = Vector((x, y, WZ[0]-h))+d*(c-.15), Vector((x, y, WZ[0]+.06))+q
                m.bar(foot, head, .28, .32, 'plate', .03, ends=False)
                m.bar(head-Vector((0, 0, .1))-d*.4, head-Vector((0, 0, .1))+d*.4, .38, .06, IRON)
            m.block((min(x-sx*c, x-sx*(c+.14)), y-.26, 3.0), (max(x-sx*c, x-sx*(c+.14)), y+.26, 3.8), WHITE, .02)
            m.tube((x-sx*(c+.02), y+.18, 3.8), (x-sx*(c+.02), y+.18, WZ[0]-.5), .03, IRON, 6)
            m.flood((x-sx*(c+.14), y, 7.6), (-sx*.6, 0, -1))
    m.ladder(hx+c+.1, WY[1]-c, 3.2, WZ[1]+.2, (1, 0, 0))
    z0, z1 = WZ
    def girder(a, b, out, rail):
        # a box section on its flanges from a to b (their middles at the bottom), `out` the side of the hand rail
        a, b, out = Vector(a), Vector(b), Vector(out)
        d = (b-a).normalized()
        up = lambda h: Vector((0, 0, h))
        h = z1-z0
        m.bar(a+up(.035), b+up(.035), WL, .07)
        m.bar(a+up(h/2), b+up(h/2), WL-.2, h-.14)
        m.bar(a+up(h-.035), b+up(h-.035), WL, .07)
        m.bar(a+up(h+.01)+out*.1, b+up(h+.01)+out*.1, WL-.45, .02, 'deck')
        n = max(1, round((b-a).length/1.8))
        for i in range(1, n):
            p = a.lerp(b, i/n)
            for s in (-1, 1):
                q = p+out*s*(c-.06)
                m.bar(q+up(.07), q+up(h-.07), .1, .05, up=tuple(d))
        m.rail(a+up(h)+out*(c-.05)+d*.05, b+up(h)+out*(c-.05)-d*.05)
        if rail:
            q = -out*(c-.16)+up(h+.03)
            m.bar(a+q+d*WL, b+q-d*WL, .08, .06, STEEL)
    for sx in (-1, 1):
        girder((sx*hx, WSOUTH, z0), (sx*hx, WY[1], z0), (sx, 0, 0), True)
        for y in (WSOUTH+WL+.1, WY[1]-WL-.1):
            m.block((sx*(hx-c+.16)-.12, y-.08, z1), (sx*(hx-c+.16)+.12, y+.08, z1+.34), 'hazard', .01)
        # its festoon hangs outside the girder
        x = sx*(hx+c+.1)
        m.block((x-.04, WSOUTH+.6, z0+.02), (x+.04, WY[1]-.6, z0+.1), STEEL)
        k = WSOUTH+.8
        while k+1.05 < WY[1]-3.:
            m.block((min(x, sx*hx), k-.03, z0-.01), (max(x, sx*hx), k+.03, z0+.03), IRON)
            pts = [(x, k+1.05*i/6, z0-.02-.7*sin(pi*i/6)) for i in range(7)]
            for p, q in zip(pts, pts[1:]):
                m.bar(p, q, .10, .025, DARK, ends=False)
            k += 1.05
    for y, s in ((WSOUTH+c, -1), (WY[1]-c, 1)):
        girder((-hx+c, y, z0), (hx-c, y, z0), (0, s, 0), False)
        r = (1, 0, 0) if s < 0 else (-1, 0, 0)
        h = min(.72, z1-z0-.16)
        m.mark((s*3.6, y+s*(c-.095), z0+.08), r, (0, 0, 1), (0, s, 0), 4.4, h, 'port')
        m.mark((-s*1.4, y+s*(c-.095), z0+.08), r, (0, 0, 1), (0, s, 0), 2.6, h, 'swl')
    for sx in (-1, 1):
        m.tube((sx*hx, WY[1]-c, z1), (sx*hx, WY[1]-c, z1+.3), .05, STEEL, 6)
        m.tube((sx*hx, WY[1]-c, z1+.3), (sx*hx, WY[1]-c, z1+.5), .11, RED, 8, True)
    return m


def west_trolley():
    m = Rig()
    l, h = WX-WL, WZ[1]-WZ[0]
    m.block((-l, -.6, 0), (l, .6, .07), 'plate')
    m.block((-l, -.5, .07), (l, .5, h-.07), 'plate')
    m.block((-l, -.6, h-.07), (l, .6, h), 'plate')
    m.block((-l+.1, -.5, h), (l-.1, .5, h+.02), 'deck')
    n = max(2, round(2*l/1.8))
    for i in range(1, n):
        x = -l+2*l*i/n
        for s in (-1, 1):
            m.block((x-.025, s*.55-.05, .07), (x+.025, s*.55+.05, h-.07), 'plate')
    m.rail((-l+.1, .55, h), (l-.1, .55, h))
    for s in (-1, 1):
        x = s*(l+.16)
        m.block((min(s*(l-.4), s*(l+.34)), -.86, h+.12), (max(s*(l-.4), s*(l+.34)), .86, h+.42), 'plate', .03)
        for y in (-.62, .62):
            m.wheel((x, y, h+.17), (1, 0, 0), .12, .1)
            q = 1 if y > 0 else -1
            m.tube((x, q*.86, h+.27), (x, q*.95, h+.27), .08, RED, 8, True)
        # a drum under the girder at each pair of ropes, between hung bearings
        for k in (-.66, .66):
            m.block((s*2.-.05+k, -.42, -.78), (s*2.+.05+k, .42, .02), 'plate', .02)
        m.tube((s*2.-.62, 0, -.4), (s*2.+.62, 0, -.4), .29, STEEL, 16)
        for k in range(10):
            a = s*2.-.54+k*.12
            m.tube((a-.028, 0, -.4), (a+.028, 0, -.4), .32, IRON, 14, True)
    m.block((-.7, -.36, -.62), (.5, .36, 0.), WHITE, .05)
    for k in range(5):
        m.block((-.55+k*.2, -.37, -.5), (-.47+k*.2, .37, -.14), DARK)
    for s in (-1, 1):
        m.tube((min(s*.5, s*1.34), 0, -.4), (max(s*.5, s*1.34), 0, -.4), .1, STEEL, 10)
    # the cab at the west end of it (`crane::CAB_*`)
    a, b = 47.3-WAXIS, 49.3-WAXIS
    zc = 8.15-WZ[0]
    cab(m, (a, -1.2, zc), (b, 1.2, -.12), (1, 0), 1)
    # out of its side door: a platform on hangers, a ladder up to the girder's own walkway
    landing(m, (a, 1.2), (b, 2.1), zc, 'new')
    landing(m, (a+.82, .5), (b, 2.1), h, 'ne')
    m.block((a, 1.95, h-.035), (a+.82, 2.1, h), 'deck')
    m.rail((a+.02, 2.06, h), (a+.82, 2.06, h), step=.8, skin=GOLD)
    m.rail((a+.02, .55, h), (a+.02, 2.06, h), step=.8, skin=GOLD)
    for k in (.2, .62):
        m.block((a+k-.02, 1.9, zc), (a+k+.02, 1.95, h+1.), GOLD)
    k = zc+.28
    while k < h:
        m.tube((a+.2, 1.925, k), (a+.62, 1.925, k), .015, GOLD, 6)
        k += .28
    for x in (a+.04, b-.04):
        m.block((x-.04, 2.02, zc-.15), (x+.04, 2.1, h-.03), 'plate')
        m.bar((x, .5, .3), (x, 2.05, h-.12), .07, .09, 'plate', ends=False)
    m.block((a+.2, -.3, -.14), (b-.2, .3, .03), 'plate')
    m.flood(((a+b)/2, 1.3, 8.35-WZ[0]), (0, .3, -1))
    return m


def spreader(long=12.19):
    m = Rig()
    l, w = long/2+.05, 1.25
    short = long < 8.
    for y in (-w+.15, w-.15):
        m.block((-l+.1, y-.13, .05), (l-.1, y+.13, .35), 'plate', .025)
    m.block((-(1.6 if short else 3.2), -.42, .08), (1.6 if short else 3.2, .42, .35), 'plate', .03)          # the main frame, its arms sliding out of it
    for s in (-1, 1):
        for y in (-.22, .22):
            m.block((min(s*(1.5 if short else 3.1), s*(l-.2)), y-.1, .11), (max(s*(1.5 if short else 3.1), s*(l-.2)), y+.1, .31), STEEL, .01)
        m.block((min(s*l, s*(l-.36)), -w, .05), (max(s*l, s*(l-.36)), w, .35), 'plate', .02)
        m.block((min(s*(l+.004), s*(l-.3)), -w+.3, .10), (max(s*(l+.004), s*(l-.3)), w-.3, .30), 'hazard')
        for x in ((1.0,) if short else (1.2, 4.2)):
            m.block((s*x-.09, -w+.25, .12), (s*x+.09, w-.25, .32), 'plate')
        for y in (-1, 1):
            x0, y0 = s*(l-.13), y*(w-.12)
            m.block((x0-.12, y0-.12, .35), (x0+.12, y0+.12, .47), IRON, .02)     # the twistlocks' housings
            m.block((x0-.05, y0-.035, -.03), (x0+.05, y0+.035, .06), STEEL)
            m.bar((s*(l+.03), y*(w+.03), .34), (s*(l+.03), y*(w+.03), -.18), .16, .03, 'plate', up=(y, s, 0))
            m.bar((s*(l+.03), y*(w+.03), -.18), (s*(l+.1), y*(w+.1), -.28), .16, .03, 'plate', up=(y, s, 0))
    # the headblock and its sheaves, up to the ropes
    if short:          # the west crane's ropes end lower and closer together
        m.block((-2.3, -.62, .36), (2.3, .62, .56), IRON, .04)
        for x in (-2., 2.):
            for y in (-.5, .5):
                m.tube((x, y-.05, .6), (x, y+.05, .6), .14, 'plate', 14, True)
            m.tube((x, -.6, .6), (x, .6, .6), .04, STEEL, 8, True)
        return m
    m.block((-2.72, -.72, .4), (2.72, .72, .72), IRON, .04)
    for x in (-1.8, 1.8):
        m.block((x-.14, -.5, .32), (x+.14, .5, .42), STEEL)
    m.block((-1.1, -.5, .72), (1.1, .5, .95), 'plate', .03)
    for x in (-2.4, 2.4):
        for y in (-.6, .6):
            m.tube((x, y-.05, .82), (x, y+.05, .82), .2, 'plate', 14, True)
        m.tube((x, -.72, .82), (x, .72, .82), .05, STEEL, 8, True)
        for y in (-.7, .7):
            m.block((x-.16, y-.02, .7), (x+.16, y+.02, 1.), 'plate')
    m.tube((0, 0, .95), (0, 0, 1.12), .28, DARK, 12, True)          # the cable's basket
    return m


def ropes(hx, hy):
    m = Rig()
    for x in (-hx, hx):
        for y in (-hy, hy):
            m.tube((x, y, -1.), (x, y, 0.), .03, IRON, 6)
    return m


YL, YW, LEG = 47., 59.5, 40.
BOOM = (LEG+.5, LEG+4.)
BY0, BY1 = 26., 116.


def quay_frame():
    m = Rig()
    for sx in (-1, 1):
        x = sx*9.
        for y in (YL, YW):
            # travel gear along the quay: six flanged wheels in three bogies. A rocker carries two of them, and the main
            # beam under the leg hangs between the rocker and the third, twice as far out, so every wheel bears the same
            o, a, t = (x, y, 0), (sx, 0, 0), (0, 1, 0)
            out = -1 if y == YL else 1
            for k in (-1.56, 0, 1.56):
                m.bogie((x+sx*k, y, 0), a, t, .39, .32, .15, .78, out if k else 0)
            m.pair(o, a, t, [(-.22, .66), (.22, .66), (.5, .92), (1.06, .92), (1.34, .66), (1.78, .66), (1.78, .92), (1.04, 1.42), (.52, 1.42), (-.22, .92)], .255, .055)
            m.tube((x+sx*.78, y-.47, 1.26), (x+sx*.78, y+.47, 1.26), .12, STEEL, 14, True)
            m.pair(o, a, t, [(-1.84, .64), (-1.3, .64), (-.86, 1.28), (.46, 1.1), (1.08, 1.1), (1.08, 1.5), (.86, 2.18), (-.86, 2.18), (-1.84, 1.16)], .36, .07)
            for k in (-1.56, 0, 1.56):
                m.tube((x+sx*k, y-.33, .78), (x+sx*k, y+.33, .78), .1, STEEL, 12, True)
            m.tube((x-sx*1.56, y-.47, .78), (x-sx*1.56, y+.47, .78), .11, STEEL, 14, True)
            m.block((x-.84, y-.36, 1.55), (x+.84, y+.36, 2.18), 'plate')
            m.tube((x, y-.5, 1.72), (x, y+.5, 1.72), .24, STEEL, 18, True)
            m.tube((x, y-.53, 1.72), (x, y+.53, 1.72), .13, GOLD, 14, True)
            for q in (-1, 1):
                for k in (-.55, .55):
                    m.block((x+k-.03, y+q*.43-.04, 1.45), (x+k+.03, y+q*.43+.04, 2.16))
            for q in (-1, 1):
                m.bar((x+q*2.18, y, .92), (x+q*2.3, y, .92), .5, .42, 'hazard', .02)
                m.tube((x+q*2.3, y, .92), (x+q*2.42, y, .92), .18, IRON, 14, True)
                m.tube((x+q*2.42, y, .92), (x+q*2.52, y, .92), .14, RED, 14, True)
                # the rail sweep before the first wheel
                m.bar((x+q*2.33, y, .1), (x+q*2.26, y, .75), .22, .04, IRON)
            # the leg
            m.bar((x, y, 2.2), (x, y, 3.6), 1.68, 1.68, 'hazard', .06, ends=False)
            m.block((x-.84, y-.84, 2.18), (x+.84, y+.84, 2.3), IRON, .02)
            m.bar((x, y, 3.6), (x, y, LEG), 1.56, 1.56, 'plate', .08, ends=False)
            for z in (3.6, 10.6, 16.3, 24., 32.):
                m.block((x-.82, y-.82, z), (x+.82, y+.82, z+.09), 'plate', .01)
                m.block((x-.82, y-.82, z+.1), (x+.82, y+.82, z+.19), 'plate', .01)
                for k in (-.6, -.2, .2, .6):
                    for s in (-1, 1):
                        m.tube((x+k, y+s*.795, z-.04), (x+k, y+s*.795, z+.23), .028, IRON, 6, True)
                        m.tube((x+s*.795, y+k, z-.04), (x+s*.795, y+k, z+.23), .028, IRON, 6, True)
            # an inspection hatch and the leg's cabinet
            m.block((x-sx*.79-.02, y-.36, 4.4), (x-sx*.79+.02, y+.36, 5.7), 'plate', .01)
            m.bolts((x-sx*.81, y, 5.05), (0, .3, 0), (0, 0, .58), (-sx, 0, 0), .022)
            m.flood((x-sx*.98, y, 15.9), (-sx*.6, 0, -1))
        # sill beam, top beam, the long diagonal and its gussets
        m.block((x-.7, YL, 12.), (x+.7, YW, 12.09), 'plate')
        m.block((x-.6, YL, 12.09), (x+.6, YW, 13.36), 'plate')
        m.block((x-.7, YL, 13.36), (x+.7, YW, 13.45), 'plate')
        for k in range(1, 8):
            y = YL+(YW-YL)*k/8
            for s in (-1, 1):
                m.block((x+s*.65-.05, y-.03, 12.09), (x+s*.65+.05, y+.03, 13.36))
        m.block((x-.8, YL-.8, LEG-2.), (x+.8, YW+.8, LEG), 'plate', .05)
        a, b = Vector((x, YL, 16.35)), Vector((x, YW, LEG-2.))
        d = (b-a).normalized()
        m.bar(a, b, .56, .6, 'plate', .05, ends=False)
        for p in (a+d*1.6, b-d*1.6):
            m.bar(p-d*.7, p+d*.7, .66, .86, 'plate', up=(1, 0, 0))
        m.bar((x, YW, 24.5), (x, YL+6.2, 28.1), .34, .34, 'plate', .03, ends=False)
    for y in (YL, YW):
        m.block((-9., y-.7, 12.), (9., y+.7, 12.09), 'plate')
        m.block((-9., y-.6, 12.09), (9., y+.6, 13.36), 'plate')
        m.block((-9., y-.7, 13.36), (9., y+.7, 13.45), 'plate')
        for k in range(1, 12):
            x = -9.+18*k/12
            for s in (-1, 1):
                m.block((x-.03, y+s*.65-.05, 12.09), (x+.03, y+s*.65+.05, 13.36))
        for s in (-1, 1):
            m.block((min(s*3.4, s*9.8), y-.8, LEG-2.), (max(s*3.4, s*9.8), y+.8, LEG), 'plate', .05)
            m.bar((s*9., y, LEG-6.), (s*5.2, y, LEG-1.9), .5, .5, 'plate', .04, ends=False)
    # the cable reel, hung on the land-side sill's outer face: players walk on top of it, up to y YL-1.6
    y = YL-1.6
    m.block((4.85, y-.14, 12.05), (5.55, y+.02, 13.4), IRON, .04)
    m.tube((5.2, y-.14, 12.4), (5.2, y-.2, 12.4), 1.1, 'plate', 24, True)
    m.tube((5.2, y-.2, 12.4), (5.2, y-.5, 12.4), .9, DARK, 24)
    m.tube((5.2, y-.5, 12.4), (5.2, y-.56, 12.4), 1.1, 'plate', 24, True)
    # ribs down the legs' faces, a cable ladder up the water-side ones, cabinets at the walkway
    for sx in (-1, 1):
        x = sx*9.
        for y in (YL, YW):
            for z0, z1 in ((3.85, 10.55), (16.55, 23.95), (24.25, 31.95), (32.25, LEG-2.1)):
                for k in (-.36, .36):
                    for s in (-1, 1):
                        m.block((x+k-.03, y+s*.8-.05, z0), (x+k+.03, y+s*.8+.05, z1))
                        m.block((x+s*.8-.05, y+k-.03, z0), (x+s*.8+.05, y+k+.03, z1))
            m.block((min(x-sx*.8, x-sx*.94), y-.42, 13.75), (max(x-sx*.8, x-sx*.94), y+.42, 15.35), WHITE, .02)
            m.block((x-sx*.95-.012, y-.02, 13.85), (x-sx*.95+.012, y+.02, 15.25), DARK)
            m.block((x-sx*.95-.014, y+.12, 14.5), (x-sx*.95+.014, y+.3, 14.75), GOLD)
        cx = x+sx*.98
        for k in (-.2, .2):
            m.block((cx-.03, YW+k-.02, 13.7), (cx+.03, YW+k+.02, LEG+.4), STEEL)
        for k in (-.12, -.04, .05, .13):
            m.tube((cx+sx*.05, YW+k, 13.7), (cx+sx*.05, YW+k, LEG+.4), .034, DARK, 6)
        z = 14.2
        while z < LEG:
            m.block((min(x+sx*.78, cx+sx*.09), YW-.24, z), (max(x+sx*.78, cx+sx*.09), YW+.24, z+.05), IRON)
            z += 1.6
        # knee plates where the sill meets the legs
        for y, d in ((YL, 1), (YW, -1)):
            m.plate((x, y, 0), (0, d, 0), (1, 0, 0), [(.78, 13.45), (1.15, 13.45), (.78, 14.1)], -.04, .04)
            m.plate((x, y, 0), (0, d, 0), (1, 0, 0), [(.78, 10.6), (2.1, 12.), (.78, 12.)], -.04, .04)
        # ribs and a lip on the top beam's outer face, a walkway inside it
        k = YL+1.6
        while k < YW-1.2:
            for s in (-1, 1):
                m.block((x+s*.84-.05, k-.03, LEG-1.95), (x+s*.84+.05, k+.03, LEG-.05))
            k += 1.55
        m.block((x-.92, YL-.8, LEG-.04), (x+.92, YW+.8, LEG+.03), 'plate')
        m.block((x-.92, YL-.8, LEG-2.05), (x+.92, YW+.8, LEG-1.98), 'plate')
        m.rail((x+sx*.86, YL+1.2, LEG+.03), (x+sx*.86, YW-4.4, LEG+.03), skin=GOLD)
        for y, s in ((YL, -1), (YW, 1)):
            for k in (4.4, 5.6, 6.8, 8.):
                m.block((sx*k-.03, y+s*.84-.05, LEG-1.95), (sx*k+.03, y+s*.84+.05, LEG-.05))
    quay_tower(m)
    # the boom: two box girders on flanges, walkways outside, rails on top, hinged over the water-side legs
    z0, z1 = BOOM
    hinge = YW+3.4
    for s in (-1, 1):
        x = s*4.
        m.block((x-.7, BY0, z0-.3), (x+.7, BY1, z0-.16), 'plate')
        m.block((x-.55, BY0, z0-.16), (x+.55, BY1, z1-.1), 'plate')
        m.block((x-.66, BY0, z1-.1), (x+.66, BY1, z1), 'plate')
        k = BY0+2.
        while k < BY1-1.:
            for q in (-1, 1):
                m.block((x+q*.605-.055, k-.03, z0-.16), (x+q*.605+.055, k+.03, z1-.1))
            k += 3.
        m.block((x-.06, BY0+12, z1), (x+.06, BY1-1.2, z1+.09), STEEL)
        # the outer walkway on its brackets
        w0, w1 = sorted((s*4.6, s*5.55))
        m.block((w0, BY0, z1-1.22), (w1, BY1, z1-1.16), 'deck')
        for k0, k1 in ((BY0, BY1),) if s > 0 else ((BY0, 45.3), (46.24, BY1)):
            m.rail((s*5.5, k0, z1-1.16), (s*5.5, k1, z1-1.16), step=3., skin=GOLD)
        k = BY0+2.
        while k < BY1:
            m.bar((s*4.55, k, z1-2.), (s*5.45, k, z1-1.22), .07, .1, 'plate', ends=False)
            k += 3.
        # hinge cheeks and pin; a stop at the tip
        for q in (-1, 1):
            m.block((x+q*.74-.05, hinge-1.3, z1-1.5), (x+q*.74+.05, hinge+1.3, z1+.7), 'plate', .02)
        m.tube((x-.95, hinge, z1-.1), (x+.95, hinge, z1-.1), .3, STEEL, 16, True)
        m.block((x-.4, BY1-1.1, z1), (x+.4, BY1-.7, z1+.9), 'hazard', .03)
        # saddles on the portal beams
        for y in (YL, YW):
            m.block((x-.7, y-.6, LEG-.02), (x+.7, y+.6, z0-.28), STEEL, .04)
        # the port's name down the boom's outer face, over the walkway's edge
        right = (0, 1, 0) if s > 0 else (0, -1, 0)
        face = s*4.665
        m.mark((face, 74. if s > 0 else 88., z0+.18), right, (0, 0, 1), (s, 0, 0), 14., 1.75, 'port')
        for y in (52., 68., 84., 100.):
            m.flood((s*3.1, y, z0-.36), (0, .1, -1))
    # what runs along the boom: pipes under the girders, splices, striped tips and the trolley's loops of cable
    for s in (-1, 1):
        x = s*4.
        for k in (-.42, -.3):
            m.tube((x+s*k, BY0+1., z0-.38), (x+s*k, BY1-2., z0-.38), .045, STEEL, 6)
        k = BY0+2.
        while k < BY1-2.:
            m.block((x+s*.36-.14, k-.03, z0-.44), (x+s*.36+.14, k+.03, z0-.3), IRON)
            k += 4.
        for y in (38., 66., 94., 106.):
            for q in (-1, 1):
                m.block((x+q*.565-.02, y-.55, z0+.02), (x+q*.565+.02, y+.55, z1-1.35))
                for e in (-.3, .3):
                    m.bolts((x+q*.585, y+e, (z0+z1-1.3)/2), (0, .12, 0), (0, 0, .75), (q, 0, 0), .03)
        m.block((x-.6, BY1-2.6, z0-.17), (x+.6, BY1-.6, z1-1.3), 'hazard')
        for q in (-1, 1):
            m.bolts((x+q*.79, hinge, z1-.7), (0, .9, 0), (0, 0, .55), (q, 0, 0), .05)
            m.bolts((x+q*.79, hinge, z1-.1), (0, .45, 0), (0, 0, .5), (q, 0, 0), .05)
    ty = -5.72
    m.block((ty-.05, 40., z1-1.34), (ty+.05, 112., z1-1.24), STEEL)
    k = 40.4
    while k < 111.:
        m.block((ty-.04, k-.1, z1-1.46), (ty+.04, k+.1, z1-1.3), IRON)
        pts = [(ty, k+1.8*i/8, z1-1.44-1.15*sin(pi*i/8)) for i in range(9)]
        for a, b in zip(pts, pts[1:]):
            m.bar(a, b, .16, .035, DARK, ends=False)
        k += 1.8
    y = BY0+3.
    while y < BY1:
        if y+6. < 47. or y > 94.:
            m.bar((-3.45, y, z1-.4), (3.45, y, z1-.4), .36, .4, 'plate', .03, ends=False)
            if y+6. < BY1:
                m.bar((-3.45, y, z1-.4), (3.45, y+6., z1-.4), .22, .22, 'plate', ends=False)
        y += 6.
    m.bar((-4.6, BY1-.25, z1-1.7), (4.6, BY1-.25, z1-1.7), .5, 2.6, 'plate', .04)
    m.block((-4.6, BY1, z1-1.22), (4.6, BY1+.9, z1-1.16), 'deck')
    m.rail((-5.5, BY1+.88, z1-1.16), (5.5, BY1+.88, z1-1.16), skin=GOLD)
    # the A-frame, its ladder and the stays: pairs of flat links on pins
    apex, ay = 66., YW-3.
    for s in (-1, 1):
        top = Vector((s*3.2, ay, apex))
        m.bar((s*9., ay, LEG), top, 1.05, 1.15, 'plate', .08, ends=False)
        m.bar((s*9., YL, LEG), top, .8, .85, 'plate', .06, ends=False)
        m.block((s*9.-.75, ay-.75, LEG-.02), (s*9.+.75, ay+.75, LEG+.5), 'plate', .04)
        m.block((s*9.-.65, YL-.65, LEG-.02), (s*9.+.65, YL+.65, LEG+.5), 'plate', .04)
        f = (56.-LEG)/(apex-LEG)
        m.bar(Vector((s*9., YL, LEG)).lerp(top, .55), Vector((s*9., ay, LEG)).lerp(top, .55), .4, .4, 'plate', .03, ends=False)
        for end in (Vector((s*4., BY1-6., z1+.45)), Vector((s*4., 86., z1+.45)), Vector((s*4., BY0+4., z1+.45))):
            for q in (-.17, .17):
                off = Vector((q, 0, 0))
                m.bar(top+off, end+off, .06, .3, 'plate', ends=False)
            n = max(2, int((end-top).length/9))
            for i in range(1, n):
                p = top.lerp(end, i/n)
                m.tube(p-Vector((.27, 0, 0)), p+Vector((.27, 0, 0)), .16, STEEL, 10, True)
            m.block((end.x-.3, end.y-.55, z1), (end.x+.3, end.y+.55, z1+.4), 'plate', .04)
            m.tube(end-Vector((.32, 0, 0)), end+Vector((.32, 0, 0)), .16, STEEL, 10, True)
    # rungs up the A-frame's east leg to the platform
    foot, top = Vector((9., ay, LEG)), Vector((3.2, ay, apex))
    d = (top-foot).normalized()
    for s in (-.22, .22):
        m.tube(foot+d*1.+Vector((.12, .72, s*0))+Vector((0, .0, 0))+Vector((s, 0, .1)), top+Vector((.12+s, .72, .1)), .025, GOLD, 5)
    k = 1.2
    while k < (top-foot).length:
        p = foot+d*k+Vector((.12, .72, .1))
        m.tube(p-Vector((.22, 0, 0)), p+Vector((.22, 0, 0)), .016, GOLD, 4)
        k += .4
    for t in (.35, .7):
        a, b = [Vector((s*9., ay, LEG)).lerp(Vector((s*3.2, ay, apex)), t) for s in (-1, 1)]
        m.bar(a, b, .55, .6, 'plate', .05, ends=False)
    m.block((-4., ay-.8, apex-.6), (4., ay+.8, apex+.8), 'plate', .08)
    m.block((-4.2, ay-1.1, apex+.8), (4.2, ay+1.1, apex+.86), 'deck')
    for q in (-1.08, 1.08):
        m.rail((-4.18, ay+q, apex+.86), (4.18, ay+q, apex+.86), skin=GOLD)
    for x in (-2.2, -1.2, 1.2, 2.2):
        m.tube((x-.08, ay, apex+1.35), (x+.08, ay, apex+1.35), .5, 'plate', 18, True)
        m.block((x-.2, ay-.2, apex+.86), (x+.2, ay+.2, apex+1.4), IRON)
    m.tube((0, ay, apex+.86), (0, ay, apex+2.6), .05, STEEL, 6)
    m.tube((0, ay, apex+2.6), (0, ay, apex+2.95), .16, RED, 10, True)
    # the machinery house on the back-reach: clad walls, louvres, a door, a hoist beam and roof fans
    hy0, hy1, hz = BY0+.2, BY0+10.8, z1+4.5
    m.block((-6., BY0, z1), (6., BY0+11., z1+.16), 'plate')
    m.block((-5.8, hy0, z1+.16), (5.8, hy1, hz), WHITE, .06)
    for s in (-1, 1):
        k = hy0+.3
        while k < hy1-.1:
            m.block((s*5.82-.035, k-.05, z1+.2), (s*5.82+.035, k+.05, hz-.05), WHITE)
            k += .53
        m.block((s*5.86-.03, hy0+1.8, z1+2.7), (s*5.86+.03, hy1-1.8, z1+3.5), 'plate')
        for y in (hy0+3., hy0+7.6):
            m.block((s*5.88-.03, y-.8, z1+.9), (s*5.88+.03, y+.8, z1+2.2), IRON)
            for j in range(6):
                m.bar((s*5.93, y-.75, z1+1.05+j*.2), (s*5.93, y+.75, z1+1.05+j*.2), .02, .14, STEEL, up=(s, 0, 1), ends=False)
    k = -5.5
    while k < 5.6:
        for y in (hy0, hy1):
            m.block((k-.05, y-.035, z1+.2), (k+.05, y+.035, hz-.05), WHITE)
        k += .55
    m.block((-1.1, hy1-.02, z1+.16), (.1, hy1+.07, z1+2.35), 'plate', .02)
    m.block((-.12, hy1+.07, z1+1.1), (-.04, hy1+.12, z1+1.35), IRON)
    m.block((-6.1, BY0-.05, hz), (6.1, BY0+11.05, hz+.22), IRON, .04)
    for x in (-3.4, 0, 3.4):
        m.tube((x, hy0+3., hz+.22), (x, hy0+3., hz+.75), .62, WHITE, 16)
        m.tube((x, hy0+3., hz+.7), (x, hy0+3., hz+.8), .7, IRON, 16, True)
    m.block((-3.2, hy0+6.4, hz+.2), (.4, hy0+8.8, hz+1.25), WHITE, .05)
    m.block((-3.0, hy0+8.79, hz+.4), (.2, hy0+8.83, hz+1.1), IRON)
    # a gallery round it on brackets, beams under it, the port's name, windows, a service crane and flues
    for s in (-1, 1):
        lo, hi = sorted((s*6., s*6.95))
        m.block((lo, BY0-.95, z1+.08), (hi, BY0+11., z1+.14), 'deck')
        m.rail((s*6.92, BY0-.92, z1+.14), (s*6.92, BY0+11., z1+.14), skin=GOLD)
        m.rail((lo+.03, BY0+10.97, z1+.14), (hi-.03, BY0+10.97, z1+.14), step=1., skin=GOLD)
        for k in range(5):
            y = BY0+.3+k*2.6
            m.bar((s*4.5, y, z1-.95), (s*6.85, y, z1+.02), .1, .14, 'plate', ends=False)
        right = (0, 1, 0) if s > 0 else (0, -1, 0)
        m.mark((s*5.905, hy0+2.8 if s > 0 else hy1-2.8, z1+2.72), right, (0, 0, 1), (s, 0, 0), 5., .76, 'port')
        m.block((min(s*5.8, s*5.93), hy0-.05, hz-.5), (max(s*5.8, s*5.93), hy1+.05, hz-.02), 'plate')
        m.block((min(s*5.8, s*5.95), hy0+4.75, z1+.16), (max(s*5.8, s*5.95), hy0+5.85, z1+2.4), 'plate', .02)
        m.block((min(s*5.95, s*5.97), hy0+5.02, z1+1.5), (max(s*5.95, s*5.97), hy0+5.58, z1+2.1), GLASS)
        m.flood((s*6.05, hy0+5.3, z1+2.62), (s*.5, 0, -1))
        for y in (hy0+.7, hy1-.7):
            m.tube((s*6.02, y, z1+.16), (s*6.02, y, hz), .05, IRON, 6)
    m.block((-6., BY0-.95, z1+.08), (6., BY0, z1+.14), 'deck')
    m.rail((-6.9, BY0-.92, z1+.14), (6.9, BY0-.92, z1+.14), skin=GOLD)
    m.block((-5.95, hy0-.06, hz-.5), (5.95, hy0+.02, hz-.02), 'plate')
    m.block((-5.95, hy1-.02, hz-.5), (5.95, hy1+.06, hz-.02), 'plate')
    for x in (-3.9, -1.3, 1.3, 3.9):
        m.block((x-.75, hy0-.05, z1+1.3), (x+.75, hy0+.02, z1+2.5), IRON)
        m.block((x-.66, hy0-.07, z1+1.4), (x+.66, hy0-.05, z1+2.4), GLASS)
        m.block((x-.02, hy0-.085, z1+1.4), (x+.02, hy0-.06, z1+2.4), WHITE)
    for k in range(5):
        y = BY0+.6+k*2.45
        m.block((-3.45, y-.16, z1-.7), (3.45, y+.16, z1-.62), 'plate')
        m.block((-3.45, y-.04, z1-.62), (3.45, y+.04, z1-.06), 'plate')
        m.block((-3.45, y-.16, z1-.06), (3.45, y+.16, z1), 'plate')
    for x in (1.6, 5.2):
        for y in (hy0+5.2, hy1-.5):
            m.bar((x, y, hz+.2), (x, y, hz+2.3), .16, .16, GOLD, ends=False)
        m.bar((x, hy0+5., hz+2.38), (x, hy1+1.6, hz+2.38), .16, .26, GOLD)
    m.bar((1.3, hy1+.7, hz+2.62), (5.5, hy1+.7, hz+2.62), .2, .26, GOLD)
    m.block((3.1, hy1+.45, hz+1.95), (3.8, hy1+.95, hz+2.45), WHITE, .04)
    m.tube((3.45, hy1+.7, hz+1.95), (3.45, hy1+.7, hz+1.1), .025, DARK, 5)
    m.block((3.33, hy1+.6, hz+.9), (3.57, hy1+.8, hz+1.12), GOLD, .03)
    for x in (-4.8, -4.3):
        m.tube((x, hy1-.8, hz+.2), (x, hy1-.8, hz+2.1), .11, IRON, 10, True)
        m.tube((x, hy1-.8, hz+2.1), (x, hy1-.8, hz+2.2), .17, STEEL, 10, True)
    for a, b in (((-6., BY0), (-6., BY0+11.)), ((6., BY0), (6., BY0+11.)), ((-6., BY0), (6., BY0))):
        m.rail((*a, hz+.22), (*b, hz+.22), step=2.2, skin=GOLD)
    return m


def quay_trolley():
    m = Rig()
    for y in (-1.9, 1.9):
        m.block((-4.7, y-.28, .22), (4.7, y+.28, 1.15), 'plate', .04)
        for x in (-2.8, -1.4, 0, 1.4, 2.8):
            for s in (-1, 1):
                m.block((x-.025, y+s*.3-.03, .26), (x+.025, y+s*.3+.03, 1.1))
    for s in (-1, 1):
        x = s*4.
        m.block((x-.42, -2.3, .5), (x+.42, 2.3, 1.12), 'plate', .04)
        for y in (-1.55, 1.55):
            m.wheel((x, y, .33), (1, 0, 0), .24, .2)
        for y in (-2.3, 2.3):
            q = 1 if y > 0 else -1
            m.tube((x, y, .8), (x, y+q*.2, .8), .14, RED, 10, True)
    m.block((-4.6, -2.2, 1.15), (4.6, 2.2, 1.2), 'deck')
    for y in (-2.15, 2.15):
        m.rail((-4.55, y, 1.2), (4.55, y, 1.2), skin=GOLD)
    # the winch house: open below, two drums, a gearbox and motors under a louvred hood
    for y in (-1., 1.):
        m.tube((-1.7, y, 1.75), (1.7, y, 1.75), .42, STEEL, 18)
        for k in range(22):
            x = -1.6+k*.15
            m.tube((x-.03, y, 1.75), (x+.03, y, 1.75), .455, IRON, 14, True)
        for x in (-1.8, 1.8):
            m.tube((x-.06, y, 1.75), (x+.06, y, 1.75), .56, 'plate', 18, True)
    for x in (-2.25, 2.25):
        m.block((x-.32, -1.5, 1.2), (x+.32, 1.5, 2.3), WHITE, .06)
        for k in range(5):
            m.block((x-.335, -1.3+k*.24, 1.45), (x+.335, -1.2+k*.24, 2.05), DARK)
    m.block((-2.7, -1.7, 2.5), (2.7, 1.7, 2.62), WHITE, .03)
    for x in (-2.5, 2.5):
        for y in (-1.55, 1.55):
            m.bar((x, y, 1.2), (x, y, 2.5), .1, .1, 'plate', ends=False)
    # sheaves over the ropes
    for x in (-2.4, 2.4):
        m.block((x-.3, -.95, -.02), (x+.3, .95, .22), IRON, .03)
        for y in (-.6, .6):
            m.tube((x-.09, y, -.12), (x+.09, y, -.12), .27, 'plate', 16, True)
            m.tube((x-.2, y, -.12), (x+.2, y, -.12), .07, STEEL, 8, True)
    # the cab beside the east girder, clear of its walkway, on arms out from the frame
    for y in (-1.1, 1.1):
        m.bar((4.5, y, .62), (7.2, y, .62), .2, .32, 'plate', .02)
        for x in (5.9, 7.05):
            m.bar((x, y, .5), (x, y, -.95), .13, .13, 'plate', ends=False)
    cab(m, (5.65, -1.45, -3.2), (7.35, 1.45, -.92), (-1, 0), 'back')
    way_down(m, 7.35, 8.3, -1.45, 1.45, -3.2, 1.2, 4.6)
    for y in (-1.3, 1.3):
        m.flood((6.5, y, -3.45), (0, .15*y, -1))
    return m


if __name__ == '__main__':
    s = sheet()
    dy, dx = np.gradient(s['relief']*1.3)
    norm = np.dstack((-dx, -dy, np.ones_like(dx)))
    norm /= np.linalg.norm(norm, axis=-1, keepdims=True)
    relief = picture('Crane_relief', .5+.5*norm, False)
    surface = picture('Crane_surface', np.dstack((np.ones_like(dx), s['rough'], s['metal'])), False)
    skins = {k: skin(k, s, relief, surface) for k in PAINTS}
    pane = b1.bc.material('Crane_pane', (.30, .47, .50), .07)
    b1.bc._principled(pane).inputs['Alpha'].default_value = .24
    pane.surface_render_method = 'BLENDED'
    parts = [('YardFrame', yard_frame(), 'yellow', (0, 0, 0)), ('YardTrolley', yard_trolley(), 'yellow', (0, 0, 13)),
             ('Spreader', spreader(), 'yellow', (0, 0, 6)),
             ('WestFrame', west_frame(), 'yellow', (-60, 0, 0)), ('WestTrolley', west_trolley(), 'yellow', (-60, 30, WZ[0])),
             ('WestSpreader', spreader(SHORT), 'yellow', (-60, 30, 5)), ('WestRopes', ropes(2., .5), 'yellow', (-60, 30, WZ[0])), ('QuayFrame', quay_frame(), 'blue', (60, 0, 0)),
             ('QuayTrolley', quay_trolley(), 'blue', (60, 70, 44)),
             ('YardRopes', ropes(.6, 2.4), 'yellow', (0, 0, 13)), ('QuayRopes', ropes(2.4, .6), 'blue', (60, 70, 44))]
    total = 0
    for name, rig, colour, at in parts:
        glass = getattr(rig, 'glass', set())
        me = rig.mesh(name, [skins[colour]]+([pane] if glass else []))
        for i in glass:
            me.polygons[i].material_index = 1
        tris = sum(len(p.vertices)-2 for p in me.polygons)
        lo = [round(min(v.co[k] for v in me.vertices), 2) for k in range(3)]
        hi = [round(max(v.co[k] for v in me.vertices), 2) for k in range(3)]
        print(name, tris, 'triangles', lo, hi)
        total += tris
        obj = bpy.data.objects.new(name, me)
        obj.location = at
        scene.collection.objects.link(obj)
    assert total < 150000, total
    out = ROOT/'game/assets/maps/harbour_front/cranes.glb'
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/'cranes.blend'), compress=True)
    vertex_tint.wire()
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_apply=True, export_yup=True,
                              export_tangents=True, export_vertex_color='MATERIAL')
