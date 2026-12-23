"""The workshop for Harbour Front's furniture and rooms: shared textures and a pen that draws bevelled parts in metres.

Five surfaces, each one tile of 2 m that repeats without a seam: paint, metal, wood, soft (cloth, card, rubber,
plastic) and stone. They are drawn near white, and every part tints them with its vertex colour, so a whole port of
furniture shares a handful of textures. Printed matter (signs, papers, screens, dials) comes off one sheet; panes and
lamps have materials of their own."""
from contextlib import contextmanager
from math import ceil, cos, pi, sin
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import boxes as bx
from boxes import b1, picture
from berth_one import clamp

rng = np.random.default_rng(1837)
TILE = 2.
F = dict(b1.FONT)
F.update({'6': [14, 16, 16, 30, 17, 17, 14], 'X': [17, 17, 10, 4, 10, 17, 17], 'Z': [31, 1, 2, 4, 8, 16, 31],
          'J': [7, 2, 2, 2, 2, 18, 12], 'Q': [14, 17, 17, 17, 21, 18, 13], '+': [0, 4, 4, 31, 4, 4, 0],
          '.': [0, 0, 0, 0, 0, 12, 12], ':': [0, 12, 12, 0, 12, 12, 0], '/': [1, 1, 2, 4, 8, 16, 16],
          "'": [4, 4, 8, 0, 0, 0, 0], '%': [25, 25, 2, 4, 8, 19, 19], '>': [16, 8, 4, 2, 4, 8, 16],
          '!': [4, 4, 4, 4, 4, 0, 4], '&': [12, 18, 20, 8, 21, 18, 13], '#': [10, 10, 31, 10, 31, 10, 10]})


def hexes(**k):
    return {n: tuple(int(v[i:i+2], 16)/255 for i in (0, 2, 4)) for n, v in k.items()}


# Colours as the screen shows them; `lin` takes them to vertex colours.
C = hexes(teal='2f7478', deep='1f4d57', navy='26365e', cream='d9d0b6', white='dfe2dc', orange='d9823e', steel='a9b2ba',
          iron='3a4250', dark='23272f', yellow='edb22f', coral='cc5542', blue='2d62ad', wood='a5723f', pale='c79a63',
          brown='6d4a30', olive='6b7552', paper='e4dcc4', rubber='24262b', card='b78a57', red='b8372b', green='4e8a5a',
          brass='c39a4a', copper='b9713f', leaf='4f8a4a', leaflight='7bab53', stone='a8a69c', ice='b9dbe4', canvas='8c8761',
          black='15171b', sand='cdb88b', plum='6b4058', sky='6fa8cf', grey='7f8891', chrome='cfd6da')


def lin(c, k=1.):
    c = C[c] if isinstance(c, str) else c
    return tuple((v/12.92 if v <= .04045 else ((v+.055)/1.055)**2.4)*k for v in c)


# ------------------------------------------------------------------------------------------------ the textures
def noise(shape, nx, ny):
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


def surface(name, rgb, relief, rough, metal):
    """A material of three pictures whose base colour the vertex colours tint."""
    dy, dx = (np.roll(relief, -1, 0)-np.roll(relief, 1, 0))/2, (np.roll(relief, -1, 1)-np.roll(relief, 1, 1))/2
    norm = np.dstack((-dx, -dy, np.ones_like(dx)))
    norm /= np.linalg.norm(norm, axis=-1, keepdims=True)
    mat = b1.bc.material('Room_'+name, (1, 1, 1), .6)
    nt, bs = mat.node_tree, b1.bc._principled(mat)
    def tex(im, at):
        nd = nt.nodes.new('ShaderNodeTexImage')
        nd.image, nd.location = im, at
        return nd.outputs[0]
    nt.links.new(tex(picture(f'Room_{name}_albedo', clamp(rgb), True), (-780, 440)), bs.inputs['Base Color'])
    nm = nt.nodes.new('ShaderNodeNormalMap')
    nt.links.new(tex(picture(f'Room_{name}_relief', .5+.5*norm, False), (-780, 50)), nm.inputs['Color'])
    nt.links.new(nm.outputs[0], bs.inputs['Normal'])
    ch = nt.nodes.new('ShaderNodeSeparateColor')
    pack = np.dstack((np.ones_like(dx), clamp(rough), np.broadcast_to(clamp(metal), dx.shape)))
    nt.links.new(tex(picture(f'Room_{name}_surface', pack, False), (-780, -320)), ch.inputs[0])
    nt.links.new(ch.outputs[1], bs.inputs['Roughness'])
    nt.links.new(ch.outputs[2], bs.inputs['Metallic'])
    return mat


def materials(n=1024):
    s = (n, n)
    grit = rng.random(s, dtype='f')-.5
    f = lambda a, b=None: noise(s, max(2, round(TILE/a)), max(2, round(TILE/(b or a))))-.5
    one = np.ones(3, 'f')
    out = {}
    # paint: a brushed coat, a few chips down to primer, dirt that ran
    chip = clamp((f(.02)*.6+f(.055)*.55+.2*grit+.25*f(.4)-.455)*14)
    wash, run = f(.5)*.6+f(.2)*.4, f(.05, .8)
    t = .925+.07*wash+.05*run+.022*grit-.50*chip
    out['paint'] = surface('paint', t[:, :, None]*one, .05*grit+.12*f(.012)-.9*chip, .46+.12*wash+.3*chip+.05*grit, .06+.35*chip)
    # metal: long brush marks, thumbed and scratched
    brush = f(.9, .004)*.7+f(.3, .008)*.5
    t = .90+.14*brush+.08*wash+.02*grit
    out['metal'] = surface('metal', t[:, :, None]*np.array((.99, 1., 1.01), 'f'), .12*brush, .36+.2*brush+.14*wash, .72+0*t)
    # wood: boards of 0.25 m, the grain along u
    y, x = np.indices(s, dtype='f')*TILE/n
    board = (y/.25).astype(int)
    tone = rng.uniform(-.07, .07, 8).astype('f')[board % 8]
    warp = f(.5, .06)*.05+f(.18, .03)*.02
    ring = np.sin((y+warp)*2*pi/.025+rng.uniform(0, 6, 8).astype('f')[board % 8])
    seam = clamp((.004-np.minimum(y % .25, .25-y % .25))*420)
    t = .90+tone+.055*ring*(.6+f(.3, .05))+.05*f(.6, .006)+.02*grit-.45*seam
    warm = np.dstack((t, t*.965, t*.91))
    out['wood'] = surface('wood', warm, .10*ring+.1*grit-1.2*seam, .62+.08*ring+.1*seam, 0*t)
    # soft: a fine weave, creased
    weave = np.sin(x*2*pi/.0078125)*np.sin(y*2*pi/.0078125)
    t = .92+.05*wash+.035*grit+.018*weave
    out['soft'] = surface('soft', t[:, :, None]*one, .10*weave+.08*f(.03), .86+.05*wash, 0*t)
    # stone: plaster and concrete, pitted and stained
    pit = clamp((f(.016)*.7+f(.04)*.5+.2*grit-.42)*16)
    t = .90+.09*wash+.07*f(.09)+.04*run+.04*grit-.30*pit
    out['stone'] = surface('stone', t[:, :, None]*np.array((1., .985, .955), 'f'), .16*grit+.2*f(.02)-1.1*pit, .84+.06*wash, 0*t)
    glass = b1.bc.material('Room_glass', (.40, .58, .62), .06)
    b1.bc._principled(glass).inputs['Alpha'].default_value = .22
    glass.surface_render_method = 'BLENDED'
    out['glass'] = glass
    out['lamp'] = b1.bc.material('Room_lamp', (1., .95, .84), .4, emission=(1., .93, .78), emission_strength=4.)
    out['glow'] = b1.bc.material('Room_glow', (.35, .95, .85), .3, emission=(.22, .95, .82), emission_strength=2.6)
    out['alert'] = b1.bc.material('Room_alert', (.98, .30, .08), .3, emission=(1., .24, .05), emission_strength=2.6)
    return out


# ------------------------------------------------------------------------------------------------ printed matter
SHEET = 2048
PX = 420          # pixels a metre at full size; small things are printed finer


class Prints:
    """Printed things packed onto one sheet by name: draw with rect/text in fractions of the piece (v up)."""
    def __init__(self):
        self.a = np.ones((SHEET, SHEET, 3), 'f')*.8
        self.at, self.x, self.y, self.row = {}, 4, 4, 0

    def new(self, name, w, h, base):
        w, h = int(w), int(h)
        if self.x+w+4 > SHEET:
            self.x, self.y, self.row = 4, self.y+self.row+6, 0
        assert self.y+h+4 < SHEET, 'the print sheet is full at '+name
        self.at[name] = (self.x, self.y, w, h)
        self.a[self.y-3:self.y+h+3, self.x-3:self.x+w+3] = C[base] if isinstance(base, str) else base
        self.box = (self.x, self.y, w, h)
        self.x += w+8
        self.row = max(self.row, h)
        return self

    def rect(self, u, v, a, d, c):
        x, y, w, h = self.box
        self.a[y+round(v*h):y+max(round(v*h)+1, round((v+d)*h)), x+round(u*w):x+max(round(u*w)+1, round((u+a)*w))] = C[c] if isinstance(c, str) else c
        return self

    def text(self, s, u, v, high, c, wide=None):
        """Words whose capitals are `high` of the piece tall, from (u, v); squeezed into `wide` if they are longer."""
        x, y, w, h = self.box
        px = high*h/7
        step = px
        if wide is not None:
            step = min(px, wide*w/(6*len(s)-1))
        col = C[c] if isinstance(c, str) else c
        for i, ch in enumerate(s):
            for r, bits in enumerate(F.get(ch, F[' '])):
                for k in range(5):
                    if bits >> (4-k) & 1:
                        x0, x1 = x+u*w+(i*6+k)*step, x+u*w+(i*6+k+1)*step
                        y0, y1 = y+v*h+(6-r)*px, y+v*h+(7-r)*px
                        self.a[round(y0):max(round(y0)+1, round(y1)), round(x0):max(round(x0)+1, round(x1))] = col
        return self

    def disc(self, u, v, r, c, inner=0.):
        x, y, w, h = self.box
        yy, xx = np.ogrid[y:y+h, x:x+w]
        d = np.hypot(xx-(x+u*w), yy-(y+v*h))
        m = (d <= r*h) & (d >= inner*h)
        self.a[y:y+h, x:x+w][m] = C[c] if isinstance(c, str) else c
        return self

    def line(self, u0, v0, u1, v1, t, c):
        x, y, w, h = self.box
        yy, xx = np.mgrid[y:y+h, x:x+w].astype('f')
        ax, ay, bx_, by = x+u0*w, y+v0*h, x+u1*w, y+v1*h
        dx, dy = bx_-ax, by-ay
        k = np.clip(((xx-ax)*dx+(yy-ay)*dy)/max(dx*dx+dy*dy, 1e-6), 0, 1)
        self.a[y:y+h, x:x+w][np.hypot(xx-ax-k*dx, yy-ay-k*dy) <= t*h] = C[c] if isinstance(c, str) else c
        return self

    def rows(self, u, v, wide, n, gap, c='iron', salt=0):
        """Lines of small writing nobody has to read."""
        r = np.random.default_rng(salt+n*7)
        for i in range(n):
            self.rect(u, v-gap*i, wide*r.uniform(.55, 1.), gap*.34, c)
        return self

    def material(self):
        g = rng.random((SHEET, SHEET), dtype='f')-.5
        big = noise((SHEET, SHEET), 90, 90)-.5
        rgb = clamp(self.a*(1+.06*g+.12*big)[:, :, None])
        mat = b1.bc.material('Room_print', (1, 1, 1), .55)
        nt = mat.node_tree
        nd = nt.nodes.new('ShaderNodeTexImage')
        nd.image = picture('Room_print_albedo', rgb, True)
        nt.links.new(nd.outputs[0], b1.bc._principled(mat).inputs['Base Color'])
        return mat


# ------------------------------------------------------------------------------------------------ the pen
class Pen:
    """Draws one fitting or a room's dressing. Each part is a list of faces with a surface, a tint and its place on it."""
    def __init__(self, prints):
        self.prints = prints
        self.nodes = {'': ([0, 0, 0], [])}        # name: (pivot, faces)
        self.to = self.nodes[''][1]
        self.n = 0

    @contextmanager
    def part(self, name, pivot):
        """What is drawn inside becomes a node of its own (a drawer, a door), turning about `pivot`."""
        assert name not in self.nodes, name
        self.nodes[name] = (list(pivot), [])
        was, self.to = self.to, self.nodes[name][1]
        yield self
        self.to = was

    def face(self, pts, out, mat, tint, along=None, uv=None, k=1.):
        pts = [Vector(p) for p in pts]
        out = Vector(out)
        nrm = Vector((0, 0, 0))
        for p, q in zip(pts, pts[1:]+pts[:1]):
            nrm += p.cross(q)
        if nrm.length < 1e-10:
            return
        nrm.normalize()
        flip = nrm.dot(out) < 0
        if flip:
            pts = pts[::-1]
            uv = uv[::-1] if uv else None
            nrm = -nrm
        if uv is None:
            a = Vector(along) if along is not None else Vector((1, 0, 0))
            a = a-nrm*a.dot(nrm)
            if a.length < 1e-4:
                a = Vector((0, 0, 1)) if abs(nrm.z) < .9 else Vector((1, 0, 0))
                a = a-nrm*a.dot(nrm)
            a.normalize()
            b = nrm.cross(a)
            s = (self.n*.6180339) % 1, (self.n*.7548777) % 1
            uv = [(p.dot(a)/TILE+s[0], p.dot(b)/TILE+s[1]) for p in pts]
        tint = [lin(tint, q) for q in (k[::-1] if flip else k)] if isinstance(k, (list, tuple)) else lin(tint, k)
        self.to.append((pts, mat, tint, uv))

    def box(self, lo, hi, tint, mat='paint', r=.006, skip=''):
        """A box with its edges cut back by r. `skip` leaves out hidden sides (of -x +x -y +y -z +z, as wespbt)."""
        self.n += 1
        lo, hi = Vector([min(a, b) for a, b in zip(lo, hi)]), Vector([max(a, b) for a, b in zip(lo, hi)])
        size = hi-lo
        r = min(r, min(size)*.45)
        ax = max(range(3), key=lambda i: size[i])
        along = [0, 0, 0]
        along[ax] = 1
        names = {(0, -1): 'w', (0, 1): 'e', (1, -1): 's', (1, 1): 'n', (2, -1): 'b', (2, 1): 't'}
        off = {k for k, v in names.items() if v in skip}
        def corner(s, keep):
            return Vector([(hi[i] if s[i] > 0 else lo[i])-(0 if i == keep else s[i]*r) for i in range(3)])
        for i in range(3):
            a, b = [j for j in range(3) if j != i]
            for s in (-1, 1):
                if (i, s) in off:
                    continue
                pts = []
                for da, db in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    k = [0, 0, 0]
                    k[i], k[a], k[b] = s, da, db
                    pts.append(corner(k, i))
                out = [0, 0, 0]
                out[i] = s
                self.face(pts, out, mat, tint, along)
        if r < 1e-4:
            return
        for i in range(3):
            a, b = [j for j in range(3) if j != i]
            for sa in (-1, 1):
                for sb in (-1, 1):
                    if (a, sa) in off or (b, sb) in off:
                        continue
                    pts = []
                    for e, keep in ((-1, a), (1, a), (1, b), (-1, b)):
                        k = [0, 0, 0]
                        k[i], k[a], k[b] = e, sa, sb
                        pts.append(corner(k, keep))
                    out = [0, 0, 0]
                    out[a], out[b] = sa, sb
                    self.face(pts, out, mat, tint, along, k=1.18)

    def bar(self, a, b, w, h, tint, mat='paint', up=(0, 0, 1), r=.004, ends=True):
        """A bar from a to b, `h` thick along `up` and `w` across."""
        self.n += 1
        a, b, up = Vector(a), Vector(b), Vector(up)
        d = (b-a).normalized()
        if abs(d.dot(up)) > .97:
            up = Vector((0, 1, 0)) if abs(d.y) < .9 else Vector((1, 0, 0))
        s = d.cross(up).normalized()
        t = s.cross(d).normalized()
        w, h = w/2, h/2
        r = min(r, w*.6, h*.6)
        ring = [(w, -h+r), (w, h-r), (w-r, h), (-w+r, h), (-w, h-r), (-w, -h+r), (-w+r, -h), (w-r, -h)]
        pts = [s*p+t*q for p, q in ring]
        for i, p in enumerate(pts):
            q = pts[(i+1) % 8]
            self.face([a+p, a+q, b+q, b+p], p+q, mat, tint, d)
        if ends:
            self.face([a+p for p in pts], -d, mat, tint, s)
            self.face([b+p for p in pts], d, mat, tint, s)

    def tube(self, a, b, r, tint, mat='metal', n=10, r1=None, ends=True, lip=0.):
        """A round bar or cone from a to b; `lip` rounds its two rims off."""
        self.n += 1
        a, b = Vector(a), Vector(b)
        r1 = r if r1 is None else r1
        d = (b-a).normalized()
        q = d.to_track_quat('Z', 'Y')
        dirs = [q @ Vector((cos((i+.5)*2*pi/n), sin((i+.5)*2*pi/n), 0)) for i in range(n)]
        steps = [(a, r), (b, r1)]
        if lip:
            steps = [(a, r-lip), (a+d*lip, r), (b-d*lip, r1), (b, r1-lip)]
        for (p, s), (o, t) in zip(steps, steps[1:]):
            for i, u in enumerate(dirs):
                v = dirs[(i+1) % n]
                self.face([p+u*s, p+v*s, o+v*t, o+u*t], u+v+d*(s-t)*.5, mat, tint, d)
        if ends:
            for (p, s), g in ((steps[0], -d), (steps[-1], d)):
                if s > 1e-4:
                    self.face([p+u*s for u in dirs], g, mat, tint, dirs[0])

    def pipe(self, pts, r, tint, mat='metal', n=8):
        """A tube through points, with a bead at every bend."""
        pts = [Vector(p) for p in pts]
        for i, (a, b) in enumerate(zip(pts, pts[1:])):
            self.tube(a, b, r, tint, mat, n, ends=i in (0, len(pts)-2))
        for p in pts[1:-1]:
            self.ball(p, r*1.02, tint, mat, n)

    def ball(self, c, r, tint, mat='paint', n=10, squash=1.):
        self.n += 1
        c = Vector(c)
        m = max(3, n//2)
        at = lambda i, j: c+Vector((cos(2*pi*i/n)*sin(pi*j/m)*r, sin(2*pi*i/n)*sin(pi*j/m)*r, cos(pi*j/m)*r*squash))
        for j in range(m):
            for i in range(n):
                p = [at(i, j), at(i+1, j), at(i+1, j+1), at(i, j+1)]
                p = [v for k, v in enumerate(p) if (v-p[k-1]).length > 1e-6]
                if len(p) > 2:
                    self.face(p, sum(p, Vector())/len(p)-c, mat, tint, (0, 0, 1))

    def cut(self, pts, o, a, b, thick, tint, mat='paint'):
        """A plate: its outline in the plane of a and b from o, `thick` along a x b both ways."""
        self.n += 1
        o, a, b = Vector(o), Vector(a).normalized(), Vector(b).normalized()
        n = a.cross(b)*thick/2
        p = [o+a*u+b*v for u, v in pts]
        mid = sum(p, Vector())/len(p)
        self.face([v+n for v in p], n, mat, tint, a)
        self.face([v-n for v in p], -n, mat, tint, a)
        for u, v in zip(p, p[1:]+p[:1]):
            e = (v-u).cross(n)
            e = e if e.dot((u+v)/2-mid) > 0 else -e
            self.face([u-n, v-n, v+n, u+n], e, mat, tint, v-u)

    def print(self, name, c, right, up, w, h=None, mat='print', off=.0015):
        """A printed thing lying on a surface, its middle at c, `w` wide; it keeps its shape unless given `h`."""
        x, y, pw, ph = self.prints.at[name]
        h = h or w*ph/pw
        right, up = Vector(right).normalized(), Vector(up).normalized()
        n = right.cross(up)
        c = Vector(c)+n*off
        pts = [c-right*w/2-up*h/2, c+right*w/2-up*h/2, c+right*w/2+up*h/2, c-right*w/2+up*h/2]
        e = .5
        uv = [((x+e)/SHEET, (y+e)/SHEET), ((x+pw-e)/SHEET, (y+e)/SHEET), ((x+pw-e)/SHEET, (y+ph-e)/SHEET), ((x+e)/SHEET, (y+ph-e)/SHEET)]
        self.face(pts, n, mat, (1., 1., 1.), uv=uv)

    def sheet(self, name, c, right, up, w, turn=0., curl=.0):
        """A loose sheet of paper with a back to it."""
        right, up = Vector(right).normalized(), Vector(up).normalized()
        n = right.cross(up)
        r = right*cos(turn)+up*sin(turn)
        u = up*cos(turn)-right*sin(turn)
        self.print(name, c, r, u, w)

    # ---- things furniture is made of
    def legs(self, l, w, z, t, tint, inset=.03, mat='paint'):
        for x in (inset, l-inset-t):
            for y in (inset, w-inset-t):
                self.box((x, y, .012), (x+t, y+t, z), tint, mat)
                self.tube((x+t/2, y+t/2, 0), (x+t/2, y+t/2, .014), t*.6, 'rubber', 'soft', 8)

    def pull(self, c, w, tint='chrome', out=(0, -1, 0), along=(1, 0, 0), deep=.028):
        """A bow handle on a face looking along `out`."""
        c, o, a = Vector(c), Vector(out), Vector(along)
        for s in (-1, 1):
            self.tube(c+a*s*w/2, c+a*s*w/2+o*deep, .005, tint, 'metal', 6)
        self.bar(c-a*(w/2+.006)+o*deep, c+a*(w/2+.006)+o*deep, .012, .01, tint, 'metal', up=o, r=.003)

    def drawer(self, name, x0, x1, z0, z1, deep, tint, y=.0, thick=.02, out=0., pull=.12, label=None, inside='grey', mat='paint'):
        """A drawer as its own node: a front from y to y+thick, its tray behind it, standing `out` open."""
        with self.part(name, ((x0+x1)/2, y, (z0+z1)/2)):
            self.box((x0, y-out, z0), (x1, y+thick-out, z1), tint, mat, .004)
            a, b = y+thick-out, y+deep-out
            i = .014
            for lo, hi in (((x0+i, a, z0+.012), (x0+i+.008, b, z1-.05)), ((x1-i-.008, a, z0+.012), (x1-i, b, z1-.05)),
                           ((x0+i, b-.008, z0+.012), (x1-i, b, z1-.05)), ((x0+i, a, z0+.012), (x1-i, b, z0+.02))):
                self.box(lo, hi, inside, 'metal', 0.)
            c = ((x0+x1)/2, y-out, z0+(z1-z0)*(.5 if label is None else .36))
            if pull:
                self.pull(c, min(pull, (x1-x0)*.6))
            if label:
                self.box((c[0]-.045, y-out-.004, z1-.075), (c[0]+.045, y-out, z1-.03), 'steel', 'metal', .002)
                self.print(label, (c[0], y-out-.004, z1-.0525), (1, 0, 0), (0, 0, 1), .078, .036)

    def screws(self, pts, out=(0, -1, 0), r=.006):
        for p in pts:
            self.tube(p, Vector(p)+Vector(out)*.003, r, 'steel', 'metal', 6)

    # ---- into Blender
    def build(self, name, mats, offset=(0, 0, 0), ao=.35):
        """The fitting as objects: `name`, and its named parts under it. Contact shade goes into the vertex colours."""
        order = list(mats)
        offset = Vector(offset)
        tris = [(p, q) for _, faces in self.nodes.values() for p, m, _, _ in faces if m not in ('glass', 'print') for q in [0]]
        flat, idx = [], []
        for p, _ in tris:
            idx.append(tuple(range(len(flat), len(flat)+len(p))))
            flat += p
        tree = BVHTree.FromPolygons(flat, idx)
        rays = [Vector((((k+.5)/10)**.5*cos(k*2.4), ((k+.5)/10)**.5*sin(k*2.4), (1-(k+.5)/10)**.5)) for k in range(10)]
        root = None
        total = 0
        for part, (pivot, faces) in self.nodes.items():
            pivot = Vector(pivot)
            used = [m for m in order if any(f[1] == m for f in faces)]
            verts, polys, uvs, cols, mi = [], [], [], [], []
            for pts, m, tint, uv in faces:
                n = Vector((0, 0, 0))
                for p, q in zip(pts, pts[1:]+pts[:1]):
                    n += p.cross(q)
                n.normalize()
                basis = n.to_track_quat('Z', 'Y')
                k0 = len(verts)
                polys += [(k0, k0+j, k0+j+1) for j in range(1, len(pts)-1)]
                mi += [used.index(m)]*(len(pts)-2)
                mid = sum(pts, Vector())/len(pts)
                for j, p in enumerate(pts):
                    c = tint[j] if isinstance(tint, list) else tint
                    k = 1.
                    if ao and m not in ('glass', 'lamp', 'glow', 'alert'):
                        at = p.lerp(mid, .04)+n*.004
                        dark = 0.
                        for ray in rays:
                            hit = tree.ray_cast(at, basis @ ray, .16)[3]
                            if hit is not None:
                                dark += 1-hit/.16
                        k = 1-ao*min(1., dark/6)
                    verts.append(p-pivot+(Vector() if part else offset))
                    cols.append((c[0]*k, c[1]*k, c[2]*k, 1.))
                uvs += uv
                total += len(pts)-2
            full = name if not part else f'{name}_{part}'
            me = bpy.data.meshes.new(full)
            me.from_pydata(verts, [], polys)
            for m in used:
                me.materials.append(mats[m])
            for poly, i in zip(me.polygons, mi):
                poly.material_index = i
            layer = me.uv_layers.new(name='UVMap')
            for loop in me.loops:
                layer.data[loop.index].uv = uvs[loop.vertex_index]
            ca = me.color_attributes.new(name='Tint', type='FLOAT_COLOR', domain='POINT')
            me.color_attributes.active_color = ca
            ca.data.foreach_set('color', np.array(cols, 'f').ravel())
            ob = bpy.data.objects.new(full, me)
            bpy.context.scene.collection.objects.link(ob)
            if root is None:
                root = ob
            else:
                ob.parent = root
                ob.location = pivot+offset
        return root, total
