"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/harbour_front/boxes.py

Harbour Front's shipping containers: a 40 ft and a 20 ft box in eight liveries.
Each has a close model (Near) and a plain one for the distance (Far). The game
places them (art/src/boxes.rs) wherever the kit stood one of its own boxes.
A box stands on the origin along x, its doors at +x. Everything stays inside
the box's collision: 2.44 wide, 2.6 high, 12.19 or 6.06 long.
"""
from pathlib import Path
from math import sin, cos, pi
import sys
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import berth_one as b1
from berth_one import noise, clamp, tint, FONT, chalk, charcoal

ROOT = HERE.parents[2]
scene = b1.bc.reset_scene()
bpy.context.preferences.filepaths.save_version = 0
b1.rng = np.random.default_rng(1837)
rng = b1.rng

W, H, LONG, SHORT = 2.44, 2.6, 12.19, 6.06
# One sheet per livery, in metres: the side, over it the roof, over that the
# door end, the blind end and a strip of frame paint.
ROOF, ENDS, TOP = H, H+W, H+W+H
BLIND, FRAME = 2.7, 5.4
ROWS, COLS = 960, 1536
PITCH, LEAD = .312, .17
FONT.update({'6': [14,16,16,30,17,17,14], 'J': [7,2,2,2,2,18,12], 'Q': [14,17,17,17,21,18,13],
             'X': [17,17,10,4,10,17,17], 'Z': [31,1,2,4,8,16,31]})

# Body colour (the kit's own), mark colour, name, line under it, number.
LIVERIES = [
    ((206, 82, 62), chalk, 'LISLE LINE', 'ISLAND FREIGHT', 'LILU 4410'),
    ((56, 108, 176), chalk, 'CROWN', 'BEAM FREIGHT', 'CRWU 0912'),
    ((44, 156, 144), chalk, 'SANDER', 'COASTAL', 'SCTU 2204'),
    ((238, 152, 52), charcoal, 'HOLLOW SUN', 'POWER SUPPLY', 'HSPU 7731'),
    ((232, 226, 210), (.11, .37, .40), 'LANTERN', 'REEF FARMS', 'LRFU 3058'),
    ((104, 156, 74), chalk, 'HESPER', 'GROWERS', 'HSGU 1295'),
    ((242, 198, 70), charcoal, 'CHARTER', 'COLONY STORES', 'CHSU 8043'),
    ((118, 132, 156), None, None, None, None),  # the unmarked freight for Berth 0
]

# The fittings' own paints: a strip of swatches on every sheet, between the blind end and the frame.
# (colour, roughness, metal)
SWATCHES = [((.40, .41, .41), .40, .65), ((.085, .096, .108), .52, .45), ((.03, .033, .04), .85, 0.),
            ((.86, .43, .04), .45, .1), ((.72, .68, .56), .50, .2), ((.80, .13, .04), .45, .1)]
STEEL, IRON, DARK, GOLD, PLATE, SEAL = range(6)
STRIP, STEP = 5.22, H/6


def stamp(x, y, x0, y0, w, h, text):
    return b1.stamp(x, y, x0, y0, w, h, text)


def emblem(i, x, y, cx, cy):
    dx, dy = x-cx, y-cy
    r = np.hypot(dx, dy)
    a = np.arctan2(dy, dx)
    box = (abs(dx) < .52) & (abs(dy) < .52)
    if i == 0:    # an island over two swells
        hill = (dy > -.1) & (dy < .34-abs(dx)*.8)
        return hill | (box & (abs(dy+.24-.05*np.sin(dx*12)) < .038)) | (box & (abs(dy+.4-.05*np.sin(dx*12)) < .038))
    if i == 1:    # a crown
        teeth = -.02+.38*abs(((dx+.52)/.3467 % 1)-.5)*2
        return box & (dy > -.36) & (dy < teeth) & ~(abs(dy+.2) < .03)
    if i == 2:
        return box & ((abs(dy-.2-.1*np.sin(6*dx)) < .05) | (abs(dy-.1*np.sin(6*dx)) < .05)
                      | (abs(dy+.2-.1*np.sin(6*dx)) < .05))
    if i == 3:    # a hollow sun
        return ((r > .19) & (r < .30)) | ((r > .36) & (r < .52) & (np.cos(a*8) > .55))
    if i == 4:    # a lantern
        lamp = (abs(dx)+abs(dy)*.62 < .3) & ~(abs(dx)+abs(dy)*.62 < .17)
        return lamp | ((abs(dx) < .17) & (abs(dy-.45) < .035)) | ((abs(dx) < .17) & (abs(dy+.45) < .035)) | (r < .07)
    if i == 5:    # two leaves on a stem
        leaf = lambda sx: ((dx-sx*.2)*.8+sx*(dy-.08)*.6)**2/.055+((dy-.08)*.8-sx*(dx-sx*.2)*.6)**2/.013 < 1
        return leaf(1) | leaf(-1) | ((abs(dx) < .025) & (dy < .1) & (dy > -.46))
    return (np.maximum(abs(dx), abs(dy)) < .46) & ~(np.maximum(abs(dx), abs(dy)) < .36) | (r < .2)


def sheets():
    """What every livery shares: where the paint is worn, streaked and rusted."""
    shape = (ROWS, COLS)
    v, u = np.indices(shape, dtype='f')
    x, y = u*(LONG/COLS), v*(TOP/ROWS)
    grit = rng.random(shape, dtype='f')-.5
    n = lambda a, b: noise(shape, max(2, round(LONG/a)), max(2, round(TOP/b)))-.5
    chip = n(.04, .04)*.6+n(.1, .09)*.42+.25*grit
    run = n(.075, .9)*.58+n(.2, .6)*.42
    wash = n(1.1, .8)*.7+n(.3, .3)*.45
    side, roof, ends = y < ROOF, (y >= ROOF) & (y < ENDS), y >= ENDS
    frame = ends & (x > FRAME-.1)
    # height above the ground on whatever this part of the sheet covers
    z = np.where(side, y, np.where(ends, y-ENDS, 1.4))
    shade = 1.+.10*wash+.12*run+.03*grit
    shade -= .24*clamp((.42-z+.3*run)*2.2)*~roof
    # the pressed flutes: their recesses keep the dirt and the shade
    f = ((x-LEAD) % PITCH)/PITCH
    groove = clamp((abs(f-.675)*-1+.27)*14)*(side | roof)
    fold = (clamp((.03-abs(f-.415))*60)+clamp((.03-abs(f-.935))*60))*(side | roof)
    e = np.where(x < BLIND-.1, x, x-BLIND)
    g = ((e-.2) % .3)/.3
    blind = ends & ~frame & (x > BLIND-.1)
    groove = np.where(blind, clamp((abs(g-.675)*-1+.27)*14), groove)
    shade -= .17*groove+.10*fold
    edge = np.where(side, np.minimum(y, H-y), 9.)
    rust = clamp((.085-edge+.2*chip+.08*run)*17)+clamp((chip+.34*wash-.50)*13)
    # runs down from the chips under the top rail, dents scraped by other boxes
    rust += clamp((run-.27)*7)*clamp((z-1.25)*.8)*side*.8
    scrape = side & (abs(y-.60-.02*np.sin(x*3)) < .05*clamp((wash+.1)*5))
    scrape = scrape*clamp((chip+.12)*7)
    rust += .35*scrape
    rust = np.where(frame, clamp((chip+.3*wash-.36)*9), rust)
    rust += roof*clamp((wash+.5*chip-.33)*6)*.7
    relief = .06*grit+.08*chip-.24*clamp(rust)-.05*scrape
    strip = ends & (abs(x-STRIP) < .09)
    relief = np.where(strip, 0., relief)
    metal = .08+.3*clamp(rust)
    rough = clamp(.58+.09*grit+.1*wash+.22*clamp(rust)+.05*groove)
    swatch = np.where(strip, np.clip((y-ENDS)/STEP, 0, 5).astype(int), -1)
    for i, (_, a, b) in enumerate(SWATCHES):
        rough[swatch == i], metal[swatch == i] = a, b
    return dict(swatch=swatch, metal=metal, x=x, y=y, chip=chip, wash=wash, side=side, roof=roof, ends=ends, frame=frame, shade=shade,
                rust=clamp(rust), scrape=scrape, relief=relief, rough=rough, grit=grit)


def picture(name, rgb, srgb):
    h, w = rgb.shape[:2]
    im = bpy.data.images.new(name, w, h, alpha=False)
    if not srgb:
        im.colorspace_settings.name = 'Non-Color'
    im.pixels.foreach_set(np.dstack((clamp(rgb), np.ones((h, w), 'f'))).astype('f').ravel())
    im.pack()
    return im


def livery(i, s, relief, surface):
    body, ink, name, line, number = LIVERIES[i]
    x, y = s['x'], s['y']
    col = np.array(body, 'f')/255.*.93
    rgb = s['shade'][:, :, None]*col
    rgb = np.where(s['frame'][:, :, None], rgb*.80, rgb)
    tint(rgb, s['roof']*.16, (.74, .71, .64))        # sun and salt on the top
    wear = clamp(1.38+2.0*s['chip']+.6*s['wash'])
    def coat(mask, c, a=1.):
        tint(rgb, mask*wear*a, c)
    if name:
        coat(emblem(i, x, y, 1.02, 1.42), ink)
        width = min(3.55, .56*len(name))
        coat(stamp(x, y, 1.78, 1.24, width, .56, name), ink)
        coat(stamp(x, y, 1.80, .95, .125*len(line), .16, line), ink, .9)
        coat(stamp(x, y, 4.42, 2.20, 1.22, .15, number), ink)
        coat(stamp(x, y, 10.55, 2.20, 1.22, .15, number), ink)
        # the liner's band runs on along a long box
        coat(s['side'] & (x > 6.5) & (x < 11.8) & (abs(y-1.5) < .055), ink)
        coat(s['side'] & (x > 6.5) & (x < 11.8) & (abs(y-1.32) < .022), ink)
        for x0 in (.36, BLIND+.36):
            z0 = ENDS+(2.08 if x0 < 1 else 1.95)
            coat(stamp(x, y, x0+.92, z0, .80, .105, number), ink)
        coat(stamp(x, y, 7.0, ROOF+.95, 2.6, .5, number), ink, .8)
    else:
        # painted over by hand: two fresher patches where the marks were
        for x0, x1, y0, y1 in ((.55, 5.2, .88, 1.95), (4.3, 5.8, 2.12, 2.42), (10.4, 11.9, 2.12, 2.42)):
            d = np.minimum.reduce((x-x0, x1-x, y-y0, y1-y))+.05*s['wash']+.04*s['chip']
            tint(rgb, clamp(d*30)*s['side']*.85, tuple(col*.80))
    if ink is not None:
        tint(rgb, (s['side'] & (x > 5.55) & (x < 5.86) & (y > .40) & (y < .76))*wear, (.95, .63, .115))
    tint(rgb, s['scrape']*.55, (.62, .60, .56))
    tint(rgb, s['rust']*.9, (.44, .215, .125))
    for k, (c, _, _) in enumerate(SWATCHES):
        rgb[s['swatch'] == k] = [(v*12.92 if v < .0031308 else 1.055*v**(1/2.4)-.055) for v in c]
    mat = b1.bc.material(f'Box_{i}', (1, 1, 1), .6)
    nt = mat.node_tree
    bs = b1.bc._principled(mat)
    def tex(im, at):
        n = nt.nodes.new('ShaderNodeTexImage')
        n.image = im
        n.location = at
        return n.outputs[0]
    nt.links.new(tex(picture(f'Box_{i}_albedo', rgb, True), (-780, 440)), bs.inputs['Base Color'])
    nm = nt.nodes.new('ShaderNodeNormalMap')
    nt.links.new(tex(relief, (-780, 50)), nm.inputs['Color'])
    nt.links.new(nm.outputs[0], bs.inputs['Normal'])
    ch = nt.nodes.new('ShaderNodeSeparateColor')
    nt.links.new(tex(surface, (-780, -320)), ch.inputs[0])
    nt.links.new(ch.outputs[1], bs.inputs['Roughness'])
    nt.links.new(ch.outputs[2], bs.inputs['Metallic'])
    return mat


class Build:
    """Quads with their place on the sheet, or one of the swatches for the fittings."""
    def __init__(self):
        self.v, self.f, self.uv = [], [], []

    def quad(self, pts, out, uv=None, colour=None):
        pts = [Vector(p) for p in pts]
        n = (pts[1]-pts[0]).cross(pts[2]-pts[0])
        if n.length < 1e-9:
            n = (pts[2]-pts[0]).cross(pts[3]-pts[0])
        if colour is not None:
            u, v = STRIP, ENDS+(colour+.5)*STEP
            uv = [(u-.02, v-.05), (u+.02, v-.05), (u+.02, v+.05), (u-.02, v+.05)][:len(pts)]
        if n.dot(Vector(out)) < 0:
            pts, uv = pts[::-1], uv[::-1]
        k = len(self.v)
        self.v += pts
        self.f.append(tuple(range(k, k+len(pts))))
        self.uv += [(a/LONG, b/TOP) for a, b in uv]

    def box(self, lo, hi, colour=None, r=0., skip=()):
        """A box with its edges cut back by `r`. Frame paint unless given a colour."""
        lo, hi = Vector(lo), Vector(hi)
        mid = (lo+hi)/2
        def face(pts, out):
            if colour is None:
                ax = max(range(3), key=lambda i: abs(out[i]))
                a, b = [i for i in range(3) if i != ax]
                if hi[a]-lo[a] < hi[b]-lo[b]:
                    a, b = b, a
                uv = []
                for p in pts:
                    s = (p[a]-lo[a]) % 100
                    uv.append((FRAME+.06+min(s, 12.2)*(LONG-FRAME-.12)/12.2,
                               ENDS+.2+(hash((round(lo[0], 2), round(lo[1], 2), round(lo[2], 2))) % 9)*.24+p[b]-lo[b]))
                self.quad(pts, out, uv)
            else:
                self.quad(pts, out, None, colour)
        def corner(sx, sy, sz, ax):
            s = (sx, sy, sz)
            p = [hi[i] if s[i] > 0 else lo[i] for i in range(3)]
            for i in range(3):
                if i != ax:
                    p[i] -= s[i]*r
            return Vector(p)
        for ax in range(3):
            for s in (-1, 1):
                if (ax, s) in skip:
                    continue
                a, b = [i for i in range(3) if i != ax]
                pts = []
                for da, db in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    k = [0, 0, 0]
                    k[ax], k[a], k[b] = s, da, db
                    pts.append(corner(*k, ax))
                out = [0, 0, 0]
                out[ax] = s
                face(pts, out)
        if r:
            for ax in range(3):       # the cut edges, run along `ax`
                a, b = [i for i in range(3) if i != ax]
                for sa in (-1, 1):
                    for sb in (-1, 1):
                        if (a, sa) in skip or (b, sb) in skip:
                            continue
                        pts = []
                        for e, face_ax in ((-1, a), (1, a), (1, b), (-1, b)):
                            k = [0, 0, 0]
                            k[ax], k[a], k[b] = e, sa, sb
                            pts.append(corner(*k, face_ax))
                        out = [0, 0, 0]
                        out[a], out[b] = sa, sb
                        face(pts, out)

    def rod(self, a, b, r, colour, sides=8):
        a, b = Vector(a), Vector(b)
        q = (b-a).to_track_quat('Z', 'Y')
        ring = [q @ Vector((cos(i*2*pi/sides)*r, sin(i*2*pi/sides)*r, 0)) for i in range(sides)]
        for i in range(sides):
            p, n = ring[i], ring[(i+1) % sides]
            self.quad([a+p, a+n, b+n, b+p], p+n, None, colour)

    def mesh(self, name, mats):
        me = bpy.data.meshes.new(name)
        me.from_pydata(self.v, [], self.f)
        for m in mats:
            me.materials.append(m)
        layer = me.uv_layers.new(name='UVMap')
        for loop in me.loops:
            layer.data[loop.index].uv = self.uv[loop.vertex_index]
        tree = BVHTree.FromPolygons([v.co for v in me.vertices], [p.vertices[:] for p in me.polygons])
        rays = [Vector((((k+.5)/12)**.5*cos(k*2.4), ((k+.5)/12)**.5*sin(k*2.4), (1-(k+.5)/12)**.5)) for k in range(12)]
        ao = me.color_attributes.new(name='Contact', type='BYTE_COLOR', domain='POINT')
        me.color_attributes.active_color = ao
        for i, vert in enumerate(me.vertices):
            poly_n = vert.normal
            basis = poly_n.to_track_quat('Z', 'Y')
            dark = 0.
            for ray in rays:
                hit = tree.ray_cast(vert.co+poly_n*.004, basis @ ray, .19)[3]
                if hit is not None:
                    dark += 1-hit/.19
            t = 1.-dark*.05
            ao.data[i].color = (t, t, t, 1)
        me.update()
        return me




def flutes(length, lead, pitch):
    """(position, how deep) along a pressed wall, from end to end."""
    v = [(lead-.06, 0.), (lead, 0.)]
    s = lead
    while s+pitch <= length-lead+1e-4:
        v += [(s+pitch*f, d) for f, d in ((.35, 0.), (.48, 1.), (.87, 1.), (1., 0.))]
        s += pitch
    v.append((length-lead+.06, 0.))
    return v


def near(length):
    m = Build()
    x0, x1, hw = -length/2, length/2, W/2
    # the sides, folded into flutes; the marks run on across the folds
    lo, hi = .13, H-.115
    for side in (-1, 1):
        wall = flutes(length, LEAD, PITCH)
        for (s, d), (s1, d1) in zip(wall, wall[1:]):
            at = lambda s: (x0+s) if side < 0 else (x1-s)
            y, y1 = side*(hw-.034-.042*d), side*(hw-.034-.042*d1)
            m.quad([(at(s), y, lo), (at(s1), y1, lo), (at(s1), y1, hi), (at(s), y, hi)], (0, side, 0),
                   [(s, lo), (s1, lo), (s1, hi), (s, hi)])
    # the blind end
    wall = flutes(W, .2, .3)
    for (s, d), (s1, d1) in zip(wall, wall[1:]):
        xx, xx1 = x0+.034+.04*d, x0+.034+.04*d1
        m.quad([(xx, hw-s, lo), (xx1, hw-s1, lo), (xx1, hw-s1, hi), (xx, hw-s, hi)], (-1, 0, 0),
               [(BLIND+s, ENDS+lo), (BLIND+s1, ENDS+lo), (BLIND+s1, ENDS+hi), (BLIND+s, ENDS+hi)])
    # the roof's shallow pressings and the floor's underside
    wall = flutes(length, LEAD, PITCH)
    for (s, d), (s1, d1) in zip(wall, wall[1:]):
        z, z1 = H-.014-.022*d, H-.014-.022*d1
        t = hw-.11
        m.quad([(x0+s, -t, z), (x0+s1, -t, z1), (x0+s1, t, z1), (x0+s, t, z)], (0, 0, 1),
               [(s, ROOF+hw-t), (s1, ROOF+hw-t), (s1, ROOF+hw+t), (s, ROOF+hw+t)])
    m.quad([(x0+.1, -hw+.1, .11), (x1-.1, -hw+.1, .11), (x1-.1, hw-.1, .11), (x0+.1, hw-.1, .11)], (0, 0, -1),
           None, DARK)
    for i in range(int(length/.8)):
        x = x0+.6+i*.8
        if x < x1-.4:
            m.box((x-.03, -hw+.1, .035), (x+.03, hw-.1, .11), IRON, skip=((2, 1), (1, -1), (1, 1)))
    # the frame: posts, rails, then the corner castings with their slots
    for side in (-1, 1):
        a, b = sorted((side*(hw-.004), side*(hw-.115)))
        m.box((x0+.15, a, .012), (x1-.15, b, .15), None, .012, skip=((0, -1), (0, 1)))
        m.box((x0+.15, a, H-.13), (x1-.15, b, H-.006), None, .012, skip=((0, -1), (0, 1)))
        for end in (-1, 1):
            e0, e1 = sorted((end*(length/2-.004), end*(length/2-.15)))
            m.box((e0, a if side < 0 else b-.15+.0, .13), (e1, a+.15 if side < 0 else b, H-.13), None, .014,
                  skip=((2, -1), (2, 1)))
            for z in (0., H-.13):
                y0, y1 = sorted((side*hw, side*(hw-.162)))
                c0, c1 = sorted((end*length/2, end*(length/2-.178)))
                m.box((c0, y0, z), (c1, y1, z+.13), IRON, .011)
                ym, xm = side*(hw-.081), end*(length/2-.089)
                m.box((xm-.045, side*hw-.0015, z+.036), (xm+.045, side*hw+.0015, z+.094), DARK)
                m.box((end*length/2-.0015, ym-.036, z+.036), (end*length/2+.0015, ym+.036, z+.094), DARK)
                if z:
                    m.box((xm-.055, ym-.03, H-.002), (xm+.055, ym+.03, H+.0015), DARK)
    for end in (-1, 1):
        e0, e1 = sorted((end*(length/2-.004), end*(length/2-.12)))
        m.box((e0, -hw+.15, .012), (e1, hw-.15, .15), None, .012, skip=((1, -1), (1, 1)))
        m.box((e0, -hw+.15, H-(.17 if end > 0 else .13)), (e1, hw-.15, H-.006), None, .012, skip=((1, -1), (1, 1)))
    if length > 10:       # forklift pockets only on the short box; the long one has a gooseneck tunnel
        m.box((x0+.1, -.5, .02), (x0+3.2, .5, .115), DARK, skip=((2, 1),))
    else:
        for side in (-1, 1):
            for x in (-1.03, 1.03):
                m.box((x-.18, side*hw-.004-(.0 if side > 0 else -.004), .03),
                      (x+.18, side*hw+(.0 if side > 0 else .004), .125), DARK)
    # the doors at +x: two leaves in a rubber seal, pressed panels, keeper rods, hinges
    f = length/2-.078
    lo, hi = .155, H-.175
    m.quad([(f-.034, -hw+.14, lo), (f-.034, hw-.14, lo), (f-.034, hw-.14, hi), (f-.034, -hw+.14, hi)], (1, 0, 0),
           None, DARK)
    for sign in (-1, 1):
        a, b = sorted((sign*.012, sign*(hw-.165)))
        rows = 5
        step = (hi-lo-.03)/rows
        uv = lambda y, z: (hw+y, ENDS+z)
        def panel(y0, y1, z0, z1, x):
            m.quad([(x, y0, z0), (x, y1, z0), (x, y1, z1), (x, y0, z1)], (1, 0, 0),
                   [uv(y0, z0), uv(y1, z0), uv(y1, z1), uv(y0, z1)])
        for j in range(rows):      # each pressing is a flat ring round a sunk field
            z0 = lo+.015+j*step
            z1 = z0+step
            i0, i1, k0, k1 = a+.085, b-.085, z0+.075, z1-.075
            panel(a, b, z0, k0, f)
            panel(a, b, k1, z1, f)
            panel(a, i0, k0, k1, f)
            panel(i1, b, k0, k1, f)
            c = .035
            panel(i0+c, i1-c, k0+c, k1-c, f-.026)
            for p, q, out in (((i0, k0), (i1, k0), (1, 0, 1)), ((i0, k1), (i1, k1), (1, 0, -1)),
                              ((i0, k0), (i0, k1), (1, 1, 0)), ((i1, k0), (i1, k1), (1, -1, 0))):
                s = lambda p: (p[0]+(c if p[0] == i0 else -c), p[1]+(c if p[1] == k0 else -c))
                p2, q2 = s(p), s(q)
                m.quad([(f, *p), (f, *q), (f-.026, *q2), (f-.026, *p2)], out, [uv(*p), uv(*q), uv(*q2), uv(*p2)])
        for off in (.25, .80):     # rods with cams top and bottom and a handle each
            y = sign*off
            x = f+.046
            m.rod((x, y, .10), (x, y, H-.10), .018, STEEL, 8)
            for z in (.12, H-.155):
                m.box((f+.004, y-.045, z), (x+.028, y+.045, z+.07), STEEL)
            for z in (.62, 1.72, 2.12):
                m.box((f, y-.05, z), (x+.024, y+.05, z+.05), IRON)
            m.rod((x+.012, y, 1.12), (x+.012, y-sign*.33 if off > .5 else y+sign*.33, 1.09), .013, STEEL, 6)
            e = y-sign*.27 if off > .5 else y+sign*.27
            m.box((f, e-.04, 1.05), (x+.004, e+.04, 1.15), IRON)
        for z in (.36, .97, 1.58, 2.19):
            a, b = sorted((sign*(hw-.23), sign*(hw-.08)))
            m.box((f+.002, a, z), (f+.05, b, z+.075), IRON)
    m.box((f+.02, .29, 1.02), (f+.07, .33, 1.09), SEAL)
    m.box((f+.001, .42, 1.26), (f+.007, .70, 1.47), PLATE)
    for j in range(4):
        m.box((f+.006, .45, 1.29+j*.042), (f+.0085, .67-.04*(j % 2), 1.306+j*.042), DARK)
    # amber tell-tales on the posts, for the crane driver at night
    for side in (-1, 1):
        for end in (-1, 1):
            for z in (.24, H-.38):
                y0, y1 = sorted((side*(hw-.006), side*(hw-.001)))
                m.box((end*(length/2-.077)-.035, y0, z), (end*(length/2-.077)+.035, y1, z+.14), GOLD)
    return m


def far(length):
    """Six sheets in the same places on the livery, for where the folds no longer show."""
    m = Build()
    l, hw, i = length/2, W/2, .012
    for side in (-1, 1):
        y = side*(hw-i)
        at = lambda s: (-l+s) if side < 0 else (l-s)
        m.quad([(at(i), y, 0), (at(length-i), y, 0), (at(length-i), y, H-i), (at(i), y, H-i)], (0, side, 0),
               [(i, 0), (length-i, 0), (length-i, H-i), (i, H-i)])
    for end, u in ((-1, BLIND), (1, 0.)):
        x = end*(l-i)
        at = lambda s: hw-s if end < 0 else s-hw
        m.quad([(x, at(i), 0), (x, at(W-i), 0), (x, at(W-i), H-i), (x, at(i), H-i)], (end, 0, 0),
               [(u+i, ENDS), (u+W-i, ENDS), (u+W-i, ENDS+H-i), (u+i, ENDS+H-i)])
    m.quad([(-l+i, -hw+i, H-i), (l-i, -hw+i, H-i), (l-i, hw-i, H-i), (-l+i, hw-i, H-i)], (0, 0, 1),
           [(i, ROOF+i), (length-i, ROOF+i), (length-i, ROOF+W-i), (i, ROOF+W-i)])
    m.quad([(-l+i, -hw+i, 0), (l-i, -hw+i, 0), (l-i, hw-i, 0), (-l+i, hw-i, 0)], (0, 0, -1),
           [(i, ROOF+i), (length-i, ROOF+i), (length-i, ROOF+W-i), (i, ROOF+W-i)])
    return m


if __name__ == '__main__':
    s = sheets()
    dy, dx = np.gradient(s['relief']*1.3)
    norm = np.dstack((-dx, -dy, np.ones_like(dx)))
    norm /= np.linalg.norm(norm, axis=-1, keepdims=True)
    relief = picture('Box_relief', .5+.5*norm, False)
    surface = picture('Box_surface', np.dstack((np.ones_like(dx), s['rough'], s['metal'])), False)
    skins = [livery(i, s, relief, surface) for i in range(len(LIVERIES))]
    for tag, length in (('40', LONG), ('20', SHORT)):
        for kind, build in (('Near', near(length)), ('Far', far(length))):
            one = build.mesh(kind+tag, [skins[0]])
            tris = sum(len(p.vertices)-2 for p in one.polygons)
            print(kind+tag, tris, 'triangles')
            assert tris < 6000
            lo = [min(v.co[k] for v in one.vertices) for k in range(3)]
            hi = [max(v.co[k] for v in one.vertices) for k in range(3)]
            assert hi[0] < length/2+.005 and hi[1] < W/2+.005 and hi[2] < H+.005 and lo[2] > -.001, (lo, hi)
            for i, skin in enumerate(skins):
                me = one.copy()
                me.name = f'{kind}{tag}_{i}'
                me.materials[0] = skin
                obj = bpy.data.objects.new(me.name, me)
                obj.location = ({'Near40': 0, 'Far40': 16, 'Near20': 30, 'Far20': 40}[kind+tag], i*4., 0)
                scene.collection.objects.link(obj)
    out = ROOT/'game/assets/maps/harbour_front/boxes.glb'
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/'boxes.blend'), compress=True)
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_apply=True, export_yup=True,
                              export_tangents=True, export_vertex_color='ACTIVE')
