"""Berth 01's lorries: a cab-over tractor and a three-axle container trailer.

    blender -b --factory-startup --python-exit-code 1 -P assets/maps/harbour_front/trucks.py

Metres, x forward, z up. The tractor's origin is its fifth wheel's kingpin on the ground, the trailer's its middle
(vetf_sim `truck_route::truck`): axles, deck, length and width are the ones the game steers and collides with. The
cab's paint is its own mesh in a near white, which the game tints with the truck's colour.
Tyres 11R22.5: 1.05 m high, 0.28 wide, twins 0.32 apart, ten nuts on a 335 mm circle, axles 1.3 m apart.
"""
import sys
from math import cos, pi, sin
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cranes as cr
from cranes import Rig, picture, STEEL, IRON, DARK, GOLD, WHITE, RED, GLASS, LAMP
from berth_one import chalk, charcoal
from ship import letters

ROOT = HERE.parents[2]
scene = bpy.context.scene
cr.SWATCHES[STEEL] = ((.52, .53, .54), .36, .35)      # painted silver rims, not bare metal
cr.PAINTS.update({'paint': ((250, 250, 248), charcoal), 'chassis': ((66, 90, 122), chalk)})
R, W, TWIN, OUT = .525, .28, .32, 1.24
AXLES = (-5.15, -3.85, -2.55)
DRIVE, STEER = (-.7, .65), 5.
HALF, TOP = 6.25, 1.44


class Lorry(Rig):
    def lathe(self, c, out, rings, skin, sides=30):
        """Rings (radius, distance along `out` from c) joined into a turned surface."""
        c, out = Vector(c), Vector(out)
        q = out.to_track_quat('Z', 'Y')
        ring = [q @ Vector((cos(2*pi*i/sides), sin(2*pi*i/sides), 0)) for i in range(sides)]
        for (r0, t0), (r1, t1) in zip(rings, rings[1:]):
            for i, p in enumerate(ring):
                n = ring[(i+1) % sides]
                m = (p+n)/2
                face = m*(t1-t0)-out*(r1-r0)
                self.face([c+p*r0+out*t0, c+n*r0+out*t0, c+n*r1+out*t1, c+p*r1+out*t1], face if face.length > 1e-6 else m, (n-p).normalized(), out, skin)

    def tyre(self, x, y, s):
        """One tyre, its outer side at y, facing s: grooved tread, round shoulders, a sidewall down to the rim."""
        tread = []
        for a, b in ((-.245, -.195), (-.183, -.146), (-.134, -.097), (-.085, -.035)):
            tread += [(R-.014, a), (R, a), (R, b), (R-.014, b)]
        self.lathe((x, y, R), (0, s, 0), [(.33, -W+.012), (.44, -W-.004), (.5, -W+.012)]+tread+[(.5, -.012), (.44, .004), (.33, -.012), (.312, -.02)], DARK)

    def nuts(self, x, y, s, r, t, n=10):
        for i in range(n):
            a = 2*pi*(i+.5)/n
            p = Vector((x+cos(a)*r, y+s*t, R+sin(a)*r))
            self.tube(p, p+Vector((0, s*.035, 0)), .017, IRON, 6, True)

    def holes(self, x, y, s, r, t, n=10):
        """The hand holes in a rim's disc."""
        for i in range(n):
            a = 2*pi*i/n
            c, u, v = Vector((x+cos(a)*r, y+s*t, R+sin(a)*r)), Vector((cos(a), 0, sin(a))), Vector((-sin(a), 0, cos(a)))
            self.put([c+u*cos(k*pi/4)*.02+v*sin(k*pi/4)*.034 for k in range(8)], (0, s, 0), [(DARK+.5, cr.SWATCH+.5)]*8)

    def twin(self, x):
        """An axle's two pairs: the outer rim dished in, the hub standing out of it."""
        for s in (-1, 1):
            y = s*OUT
            self.tyre(x, y, s)
            self.tyre(x, y-s*TWIN, s)
            self.lathe((x, y, R), (0, s, 0), [(.318, -.03), (.318, -.006), (.3, .0), (.288, -.02), (.272, -.14), (.262, -.15), (.18, -.145), (.13, -.145)], STEEL)
            self.holes(x, y, s, .225, -.143)
            self.nuts(x, y, s, .1675, -.146)
            self.lathe((x, y, R), (0, s, 0), [(.132, -.145), (.125, -.03), (.1, -.012), (.001, -.012)], IRON, 20)
            self.nuts(x, y, s, .085, -.02, 8)
            self.lathe((x, y, R), (0, s, 0), [(.055, -.012), (.05, .012), (.001, .014)], STEEL, 14)
        self.tube((x, -.9, R), (x, .9, R), .075, IRON, 12)
        self.tube((x, -.12, R), (x, .12, R), .17, IRON, 14, True)

    def single(self, x):
        """The steering axle: one tyre a side, its disc bulging out."""
        for s in (-1, 1):
            y = s*(OUT-.01)
            self.tyre(x, y, s)
            self.lathe((x, y, R), (0, s, 0), [(.318, -.03), (.318, -.006), (.3, .0), (.288, -.02), (.272, -.06), (.258, -.05), (.198, -.045), (.186, -.012), (.13, -.004)], STEEL)
            self.holes(x, y, s, .228, -.044)
            self.nuts(x, y, s, .1675, -.006)
            self.lathe((x, y, R), (0, s, 0), [(.13, -.004), (.115, .035), (.08, .05), (.001, .05)], IRON, 20)
        self.bar((x, -.95, R-.08), (x, .95, R-.08), .12, .14, IRON, .02)

    def guard(self, x, y0, y1, a0, a1, skin, r=.6, lip=True):
        """A mudguard: a strip bent round the wheel at x from angle a0 to a1 (degrees up from the front)."""
        n = max(3, round(abs(a1-a0)/12))
        pts = [(x+cos(t)*r, R+sin(t)*r) for t in [(a0+(a1-a0)*i/n)*pi/180 for i in range(n+1)]]
        mid = Vector((x, (y0+y1)/2, R))
        for (ax, az), (bx, bz) in zip(pts, pts[1:]):
            a, b = Vector((ax, (y0+y1)/2, az)), Vector((bx, (y0+y1)/2, bz))
            out = (a+b)/2-mid
            self.bar(a, b, y1-y0, .02, skin, up=out.normalized(), ends=True)
            if lip:
                e = y1 if y1 > 0 else y0
                a, b = a.copy(), b.copy()
                a.y = b.y = e
                self.bar(a-out.normalized()*.015, b-out.normalized()*.015, .02, .06, skin, up=out.normalized())

    def light(self, lo, hi, skin):
        self.block(Vector(lo)-Vector((.012,)*3), Vector(hi)+Vector((-.012, .012, .012)) if hi[0] > 0 else Vector(hi)+Vector((.012, .012, .012)), IRON)
        self.block(lo, hi, skin)


def trailer():
    m = Lorry()
    # two deep beams, shallower over the tractor, on flanges; cross members through them
    for s in (-1, 1):
        y = s*.5
        web = [(-HALF+.1, 1.02), (1.9, 1.02), (3.1, 1.17), (HALF-.12, 1.17), (HALF-.12, 1.35), (-HALF+.1, 1.35)]
        m.plate((0, 0, 0), (1, 0, 0), (0, 1, 0), web, y-.012, y+.012)
        m.block((-HALF+.1, y-.09, 1.35), (HALF-.12, y+.09, 1.375), 'plate')
        for (ax, az), (bx, bz) in zip(web[:3], web[1:4]):
            m.bar((ax, y, az), (bx, y, bz), .18, .025, 'plate', ends=False)
        x = -5.6
        while x < 6:
            m.block((x-.01, y-.08, 1.03 if x < 2 else 1.18), (x+.01, y+.08, 1.35))
            x += .92
        right, x0 = ((1, 0, 0), .1) if s < 0 else ((-1, 0, 0), 1.75)
        m.mark((x0, y+s*.014, 1.05), right, (0, 0, 1), (0, s, 0), 1.65, .27, 'port')
    x = -4.6
    while x < 5.4:
        m.block((x-.05, -1.16, 1.2), (x+.05, 1.16, 1.215))
        m.block((x-.008, -1.16, 1.215), (x+.008, 1.16, 1.335))
        m.block((x-.05, -1.16, 1.335), (x+.05, 1.16, 1.35))
        for s in (-1, 1):                    # an amber marker on the end of every other one
            m.block((x-.06, s*1.19-.03, 1.22), (x+.06, s*1.19+.03, 1.33), IRON)
            m.block((x-.045, s*1.225-.01, 1.24), (x+.045, s*1.225+.01, 1.31), GOLD)
        x += 1.95
    # bolsters with the twistlocks the box stands on
    for x, w in ((-HALF+.24, .22), (HALF-.24, .22), (-.35, .1), (.35, .1)):
        end = abs(x) > 1
        m.block((x-w, -1.23, 1.12 if end else 1.2), (x+w, 1.23, 1.4), 'plate', .02)
        for s in (-1, 1):
            m.block((x-.1, s*1.12-.09, 1.4), (x+.1, s*1.12+.09, TOP), IRON, .01)
            if end:
                m.tube((x, s*1.12, TOP), (x, s*1.12, TOP+.05), .045, STEEL, 10)
                m.lathe((x, s*1.12, TOP+.05), (0, 0, 1), [(.05, 0), (.045, .03), (.015, .055), (.001, .055)], STEEL, 10)
                m.block((x-.02, s*1.235-.02, 1.2), (x+.02, s*1.235+.02, 1.34), GOLD)
    # running gear
    for i, x in enumerate(AXLES):
        m.twin(x)
        for s in (-1, 1):
            lo, hi = sorted((s*.60, s*1.26))
            m.guard(x, lo, hi, 18, 162, IRON, .605)
            y = s*.5
            # a spring pack bent over the axle, its U-bolts and hangers
            for k in range(4):
                l = .6-.11*k
                z = R+.13+.026*k
                pts = [(x+l*t, y, z+.10*(t*t)) for t in (-1, -.5, 0, .5, 1)]
                for a, b in zip(pts, pts[1:]):
                    m.bar(a, b, .09, .022, IRON, ends=True)
            for q in (-.07, .07):
                m.block((x+q-.012, y-.07, R-.1), (x+q+.012, y+.07, R+.27), STEEL)
            m.plate((x+.65, 0, 0), (1, 0, 0), (0, 1, 0), [(-.05, .7), (.05, .7), (.13, 1.02), (-.13, 1.02)], y-.07, y+.07)
            if i == 0:
                m.plate((x-.65, 0, 0), (1, 0, 0), (0, 1, 0), [(-.05, .7), (.05, .7), (.1, 1.02), (-.1, 1.02)], y-.07, y+.07)
            m.tube((x+.12, s*.32, R+.02), (x+.38, s*.32, R+.1), .08, IRON, 12, True)       # brake chamber
            for k in (-.42, .42):          # stays from the frame to the guards
                m.tube((x+k, y, 1.06), (x+k, s*1.2, .995), .016, IRON, 6)
    for s in (-1, 1):
        lo, hi = sorted((s*.66, s*1.25))
        m.block((AXLES[0]-.63, lo, .3), (AXLES[0]-.61, hi, .8), DARK)
        m.block((AXLES[0]-.636, lo+.06, .52), (AXLES[0]-.63, hi-.06, .74), WHITE)
        # side guard rails and their posts
        for z in (.52, .78, 1.0):
            m.bar((-1.75, s*1.18, z), (2.15, s*1.18, z), .03, .1, STEEL)
        for x in (-1.55, .2, 1.95):
            m.bar((x, s*1.15, .46), (x, s*1.15, 1.2), .06, .04, 'plate')
        # landing legs: a square sleeve, the inner leg, its foot; braces
        x, y = 2.75, s*.78
        m.block((x-.075, y-.075, .62), (x+.075, y+.075, 1.2), 'plate', .01)
        m.block((x-.055, y-.055, .3), (x+.055, y+.055, .62), STEEL)
        m.block((x-.17, y-.13, .24), (x+.17, y+.13, .29), IRON, .01)
        m.plate((x, y, 0), (1, 0, 0), (0, 1, 0), [(-.1, .29), (.1, .29), (.05, .4), (-.05, .4)], -.07, .07, IRON)
        m.bar((x-.05, y, .72), (x-.75, s*.5, 1.05), .05, .05, 'plate', ends=False)
        # tail lamps in a row, a reflector
        lo, hi = sorted((s*.62, s*1.18))
        m.block((-HALF-.03, lo, 1.14), (-HALF+.03, hi, 1.32), IRON, .01)
        for k, c in ((.08, RED), (.23, RED), (.38, GOLD), (.49, WHITE)):
            a = s*(.62+k)
            m.tube((-HALF-.03, a, 1.23), (-HALF-.055, a, 1.23), .06, c, 14, True)
        c = Vector((-HALF-.115, s*.95, .56))
        m.put([c+Vector((0, .1, -.07)), c+Vector((0, -.1, -.07)), c+Vector((0, 0, .1))], (-1, 0, 0), [(RED+.5, cr.SWATCH+.5)]*3)
    m.tube((2.75, -.7, .95), (2.75, .7, .95), .025, STEEL, 8)
    m.tube((2.75, .85, .95), (2.75, 1.16, .95), .018, STEEL, 6)
    m.tube((2.75, 1.16, .95), (2.75, 1.16, .74), .018, STEEL, 6)
    m.tube((2.75, 1.16, .74), (2.75, 1.26, .74), .025, DARK, 8, True)
    # underrun bar, number plate, air tanks, the spare in its cradle, the kingpin's plate and the hose couplings
    m.block((-HALF-.11, -1.18, .47), (-HALF-.03, 1.18, .65), 'hazard', .01)
    for y in (-.5, .5):
        m.bar((-HALF-.06, y, .6), (-HALF+.2, y, 1.1), .08, .1, 'plate')
    m.block((-HALF-.04, -.26, .78), (-HALF-.02, .26, .9), GOLD)
    m.bar((-HALF-.02, 0, .84), (-HALF+.15, 0, 1.15), .3, .03, IRON)
    for x in (-1.5, -.95):
        m.tube((x, -.42, .86), (x, .42, .86), .14, IRON, 16, True)
        for y in (-.25, .25):
            m.tube((x, y-.02, .86), (x, y+.02, .86), .147, STEEL, 16)
    m.lathe((.75, 0, .74), (0, 0, 1), [(.3, .14), (.5, .13), (R, .09), (R, -.09), (.5, -.13), (.32, -.14), (.3, -.1), (.17, -.02), (.001, -.02)], DARK, 26)
    m.lathe((.75, 0, .74), (0, 0, 1), [(.31, -.135), (.285, -.1), (.17, -.03), (.001, -.03)], STEEL, 26)
    for x in (.3, 1.2):
        m.block((x-.03, -.55, .93), (x+.03, .55, .97), 'plate')
    m.block((3.9, -.95, 1.14), (6.05, .95, 1.17), IRON)
    m.tube((5., 0, 1.14), (5., 0, 1.05), .045, STEEL, 12, True)
    for y, c in ((-.25, GOLD), (0, DARK), (.25, RED)):
        m.block((HALF-.03, y-.05, 1.2), (HALF+.03, y+.05, 1.3), c, .01)
    return m


# The cab from its floor up: (z, back, front, half width, corner radius).
CAB = [(1.02, 3.32, 5.74, 1.17, .16), (1.12, 3.28, 5.80, 1.21, .2), (1.6, 3.26, 5.86, 1.235, .24), (2.15, 3.26, 5.84, 1.235, .26),
       (3.05, 3.28, 5.56, 1.19, .28), (3.32, 3.32, 5.42, 1.15, .3), (3.46, 3.4, 5.2, 1.06, .3), (3.5, 3.55, 4.95, .9, .25)]


def at(z):
    for a, b in zip(CAB, CAB[1:]):
        if a[0] <= z <= b[0]:
            t = (z-a[0])/(b[0]-a[0])
            return [p+(q-p)*t for p, q in zip(a, b)]
    return CAB[-1] if z > CAB[-1][0] else CAB[0]


def outline(z, grow=0., n=5):
    _, x0, x1, w, r = at(z)
    pts = []
    for cx, cy, a in ((x1-r, w-r, 0), (x0+.08, w-.08, 90), (x0+.08, -w+.08, 180), (x1-r, -w+r, 270)):
        q = r if cx > (x0+x1)/2 else .08
        pts += [Vector((cx+cos((a+90*i/n)*pi/180)*(q+grow), cy+sin((a+90*i/n)*pi/180)*(q+grow), z)) for i in range(n+1)]
    return pts


def tractor():
    """The painted shell, and everything else."""
    p, m = Lorry(), Lorry()
    rings = [outline(c[0]) for c in CAB]
    n = len(rings[0])
    for lo, hi in zip(rings, rings[1:]):
        for i in range(n):
            j = (i+1) % n
            q = [lo[i], lo[j], hi[j], hi[i]]
            c = sum(q, Vector())/4
            out = Vector((c.x-4.5, c.y*1.6, 0))+Vector((0, 0, .8 if lo[0].z > 3.3 else 0))
            e = (lo[j]-lo[i])
            p.face(q, out, e.normalized() if e.length > 1e-6 else Vector((1, 0, 0)), Vector((0, 0, 1)), 'plate')
    p.face(rings[-1], (0, 0, 1), Vector((1, 0, 0)), Vector((0, 1, 0)), 'plate')
    m.face(rings[0], (0, 0, -1), Vector((1, 0, 0)), Vector((0, 1, 0)), IRON)

    def wrap(z0, z1, i0, i1, skin, grow, rows=3, rig=m):
        """A band of the shell's outline from corner point i0 to i1, standing `grow` off it."""
        for k in range(rows):
            a, b = outline(z0+(z1-z0)*k/rows, grow), outline(z0+(z1-z0)*(k+1)/rows, grow)
            i = i0
            while i != i1:
                j = (i+1) % n
                c = (a[i]+a[j])/2
                rig.face([a[i], a[j], b[j], b[i]], Vector((c.x-4.5, c.y, .3)), Vector((0, 1, 0)), Vector((0, 0, 1)), skin)
                i = j
    # the outline runs from the front's left corner round the back; its last corner to its first is the front
    front = (n-6, 5)
    wrap(2.12, 3.13, n-4, 3, DARK, .008)
    wrap(2.18, 3.07, n-3, 2, GLASS, .02)
    wrap(1.3, 1.98, n-1, 0, DARK, .012, 1)
    for k in range(5):
        z = 1.36+k*.125
        x = at(z)[2]
        m.bar((x+.02, -.86, z), (x+.02, .86, z), .05, .055, IRON, .01)
    x = at(2.05)[2]
    letters(m, 'LISLE PORT', (x+.012, 0, 2.02), (0, 1, 0), (0, 0, 1), (1, 0, 0), .085, WHITE)
    # visor, clearance lamps, a beacon, wipers
    x = at(3.13)[2]
    m.bar((x+.16, -1.0, 3.17), (x+.16, 1.0, 3.17), .34, .035, IRON, .01, up=(.35, 0, 1))
    for y in (-.8, -.4, 0, .4, .8):
        m.block((at(3.36)[2]-.02, y-.07, 3.33), (at(3.36)[2]+.035, y+.07, 3.385), GOLD, .01)
    m.tube((4.95, 0, 3.5), (4.95, 0, 3.54), .1, IRON, 14, True)
    m.lathe((4.95, 0, 3.54), (0, 0, 1), [(.085, 0), (.085, .09), (.05, .13), (.001, .135)], GOLD, 14)
    for y in (-.62, .12):
        a, b = Vector((at(2.14)[2]+.035, y, 2.14)), Vector((at(2.62)[2]+.035, y+.42, 2.62))
        m.bar(a, b, .018, .02, IRON)
    # the deflector on the roof
    for s in (-1, 1):
        lo, hi = sorted((s*.98, s*1.0))
        p.plate((0, 0, 0), (1, 0, 0), (0, 1, 0), [(3.45, 3.48), (4.75, 3.48), (4.35, 3.72), (3.5, 4.0)], lo, hi)
    prof = [(4.78, 3.49), (4.35, 3.73), (3.95, 3.89), (3.5, 4.01)]
    for (ax, az), (bx, bz) in zip(prof, prof[1:]):
        p.bar((ax, 0, az), (bx, 0, bz), 2., .025, 'plate')
    for s in (-1, 1):
        S = Vector((0, s, 0))
        side = lambda x, z, o=.012: Vector((x, s*(at(z)[3]+o), z))
        # the door: its window between black pillars, seams, handle, a stripe with the port's name
        for skin, g, o in ((DARK, .06, .006), (GLASS, 0., .014)):
            q = [side(4.34-g, 2.2-g, o), side(5.42+g*1.3, 2.2-g, o), side(5.22+g, 2.98+g, o), side(4.34-g, 2.98+g, o)]
            m.put(q, S, [(skin+.5, cr.SWATCH+.5)]*4)
        q = [side(3.55, 2.45, .01), side(4.0, 2.45, .01), side(4.0, 2.9, .01), side(3.55, 2.9, .01)]
        m.put(q, S, [(GLASS+.5, cr.SWATCH+.5)]*4)
        for x, z0, z1 in ((4.2, 1.14, 3.14), (5.52, 1.14, 2.1)):
            m.bar(side(x, z0, 0), side(x, (z0+z1)/2, 0), .014, .012, DARK, up=S)
            m.bar(side(x, (z0+z1)/2, 0), side(x, z1, 0), .014, .012, DARK, up=S)
        m.bar(side(4.2, 3.14, 0), side(5.25, 3.14, 0), .014, .012, DARK, up=S)
        m.bar(side(4.3, 1.98, .025), side(4.55, 1.98, .025), .035, .03, IRON, up=S)
        m.put([side(3.34, 1.42, .008), side(5.5, 1.42, .008), side(5.5, 1.5, .008), side(3.34, 1.5, .008)], S, [(WHITE+.5, cr.SWATCH+.5)]*4)
        letters(m, 'LISLE PORT', side(4.86, 1.66, .008), (-s, 0, 0), (0, 0, 1), S, .16, WHITE)
        # mirrors on two arms, a small wide one over the kerb
        for z in (2.42, 3.0):
            m.tube(side(5.34, z, 0), (5.66, s*1.38, z), .016, IRON, 6)
        m.block((5.58, min(s*1.3, s*1.5), 2.3), (5.72, max(s*1.3, s*1.5), 3.06), IRON, .04)
        m.block((5.565, min(s*1.325, s*1.475), 2.52), (5.58, max(s*1.325, s*1.475), 3.02), GLASS)
        # steps ahead of the wheel's arch, skirt behind it
        lo, hi = sorted((s*.98, s*1.23))
        p.block((3.55, lo, .5), (4.32, hi, 1.04), 'plate', .04)
        for z in (.62, .84):
            m.block((3.68, min(s*1.1, s*1.238), z), (4.22, max(s*1.1, s*1.238), z+.12), DARK)
            m.block((3.68, min(s*1.1, s*1.245), z), (4.22, max(s*1.1, s*1.245), z+.025), STEEL)
        lo, hi = sorted((s*.8, s*1.25))
        m.guard(STEER, lo, hi, 12, 168, IRON, .6)
        m.tube(side(4.12, 2.1, .06), side(4.12, 2.95, .06), .016, STEEL, 6)
        for z in (2.1, 2.95):
            m.tube(side(4.12, z, 0), side(4.12, z, .06), .016, STEEL, 6)
        # lamps in the bumper's corners
        lo, hi = sorted((s*.66, s*1.12))
        m.block((5.86, lo, .74), (5.945, hi, .98), DARK, .02)
        m.tube((5.93, s*.79, .86), (5.955, s*.79, .86), .085, LAMP, 16, True)
        m.tube((5.93, s*.985, .86), (5.955, s*.985, .86), .075, LAMP, 16, True)
        m.block((5.88, min(s*1.125, s*1.2), .78), (5.94, max(s*1.125, s*1.2), .94), GOLD, .01)
        m.tube((5.93, s*.85, .58), (5.95, s*.85, .58), .055, LAMP, 12, True)
        # the frame's rail, the wheels' guards at the back, flaps, tail lamps
        y = s*.43
        m.block((-1.35, y-.04, .74), (5.7, y+.04, .765))
        m.block((-1.35, y-.012, .765), (5.7, y+.012, .985))
        m.block((-1.35, y-.04, .985), (5.7, y+.04, 1.01))
        lo, hi = sorted((s*.6, s*1.26))
        m.guard(DRIVE[0], lo, hi, 78, 172, IRON, .6)
        m.guard(DRIVE[1], lo, hi, 8, 102, IRON, .6)
        m.block((DRIVE[0]+.1, lo, R+.585), (DRIVE[1]-.1, hi, R+.605), IRON)
        m.block((DRIVE[0]-.62, lo+.03, .28), (DRIVE[0]-.6, hi-.03, .62), DARK)
        for k, c in ((.7, RED), (.85, GOLD)):
            m.tube((-1.36, s*(k-.25), .87), (-1.385, s*(k-.25), .87), .055, c, 12, True)
        for x in DRIVE:
            m.tube((x+.02, s*.5, R+.1), (x+.02, s*.5, .98), .1, DARK, 14, True)          # air springs
            m.bar((x+.02, s*.5, R+.06), (x+.6, s*.46, .72), .07, .07, IRON)
    # bumper, step and number plate
    p.block((5.6, -1.23, .66), (5.92, 1.23, 1.06), 'plate', .07)
    p.block((5.58, -1.2, .4), (5.88, 1.2, .65), 'plate', .07)
    m.block((5.86, -.6, .72), (5.932, .6, 1.0), DARK, .02)
    for k in range(3):
        m.block((5.93, -.56, .76+k*.08), (5.945, .56, .79+k*.08), IRON)
    m.block((5.88, -.27, .47), (5.895, .27, .59), GOLD)
    m.tube((5.88, -.45, .53), (5.95, -.45, .53), .04, IRON, 10, True)
    for x in DRIVE:
        m.twin(x)
    m.single(STEER)
    m.tube((.8, 0, .72), (3.6, 0, .82), .06, STEEL, 12)
    m.block((3.2, -.36, .6), (5.4, .36, 1.05), IRON, .06)            # engine and gearbox
    # fifth wheel: a slotted, greased plate on its trunnions
    pts = [(.5*cos(a*pi/180), .5*sin(a*pi/180)) for a in range(-155, 156, 10)]
    top = [Vector((x*1.05-.05, y*.95, 1.13)) for x, y in pts]+[Vector((-.52, .05, 1.13)), Vector((-.02, .05, 1.13)), Vector((-.02, -.05, 1.13)), Vector((-.52, -.05, 1.13))]
    m.put(top, (0, 0, 1), [(IRON+.5, cr.SWATCH+.5)]*len(top))
    for a, b in zip(top, top[1:]+top[:1]):
        z = Vector((0, 0, .05))
        m.put([a-z, b-z, b, a], (a+b)/2-Vector((0, 0, 1.13)), [(STEEL+.5, cr.SWATCH+.5)]*4)
    for s in (-1, 1):
        m.plate((0, 0, 0), (1, 0, 0), (0, 1, 0), [(-.28, 1.01), (.28, 1.01), (.09, 1.1), (-.09, 1.1)], s*.42-.05, s*.42+.05, IRON)
    # the deck plate behind the cab, tank on one side, batteries and air on the other, stack and intake
    m.block((1.45, -.62, 1.02), (3.2, .62, 1.05), 'deck')
    m.lathe((1.5, .9, .74), (1, 0, 0), [(.001, 0), (.27, 0), (.31, .03), (.31, 1.72), (.27, 1.75), (.001, 1.75)], STEEL, 22)
    for x in (1.8, 2.9):
        m.lathe((x, .9, .74), (1, 0, 0), [(.31, -.03), (.32, -.03), (.32, .03), (.31, .03)], IRON, 22)
        m.block((x-.03, .45, .8), (x+.03, .62, .98), IRON)
    m.tube((2.35, 1.0, 1.02), (2.35, 1.02, 1.09), .06, IRON, 12, True)
    m.block((1.5, -1.22, .46), (2.25, -.6, 1.0), IRON, .03)
    m.block((1.56, -1.235, .52), (2.19, -1.215, .94), 'plate', .01)
    for z in (.62, .86):
        m.tube((2.4, -.92, z), (3.4, -.92, z), .11, STEEL, 14, True)
    m.tube((3.12, -.98, 1.05), (3.12, -.98, 3.7), .075, STEEL, 14)
    m.tube((3.12, -.98, 1.5), (3.12, -.98, 2.9), .125, IRON, 14, True)
    m.tube((3.12, -.98, 3.7), (3.02, -.98, 3.86), .075, STEEL, 14)
    m.block((2.98, .72, 1.05), (3.24, 1.1, 3.1), IRON, .04)
    for k in range(9):
        m.block((2.975, .76, 2.3+k*.08), (3.0, 1.06, 2.33+k*.08), DARK)
    # the coiled lines to the trailer
    for y, c in ((-.25, GOLD), (0, DARK), (.25, RED)):
        a, b, last = Vector((3.24, y, 2.1)), Vector((1.0, y*.8, 1.32)), None
        for i in range(61):
            t = i/60
            q = a.lerp(b, t)-Vector((0, 0, .5*sin(pi*t)))
            if .1 < t < .75:
                q += Vector((0, cos(i*pi/2)*.045, sin(i*pi/2)*.045))
            if last:
                m.tube(last, q, .013, c, 5)
            last = q
    m.block((3.2, -.35, 2.0), (3.26, .35, 2.2), IRON, .01)
    return p, m


if __name__ == '__main__':
    s = cr.sheet()
    s = dict(s, shade=1.+(s['shade']-1.)*.35)
    dy, dx = np.gradient(s['relief']*.6)
    norm = np.dstack((-dx, -dy, np.ones_like(dx)))
    norm /= np.linalg.norm(norm, axis=-1, keepdims=True)
    relief = picture('Truck_relief', .5+.5*norm, False)
    surface = picture('Truck_surface', np.dstack((np.ones_like(dx), s['rough']*.85, s['metal'])), False)
    skins = {k: cr.skin(k, dict(s, rust=s['rust']*r), relief, surface) for k, r in (('paint', .12), ('chassis', .5))}
    shell, fittings = tractor()
    total = 0
    for name, rig, skin, x in (('CabPaint', shell, 'paint', 12.), ('Tractor', fittings, 'chassis', 12.), ('Trailer', trailer(), 'chassis', 0.)):
        me = rig.mesh(name, [skins[skin]])
        tris = sum(len(f.vertices)-2 for f in me.polygons)
        lo, hi = ([round(f(v.co[k] for v in me.vertices), 2) for k in range(3)] for f in (min, max))
        print(name, tris, 'triangles', lo, hi)
        total += tris
        ob = bpy.data.objects.new(name, me)
        ob.location = (x, 0, 0)
        scene.collection.objects.link(ob)
    assert total < 60000, total
    out = ROOT/'game/assets/maps/harbour_front/trucks.glb'
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/'trucks.blend'), compress=True)
    bpy.ops.export_scene.gltf(filepath=str(out), export_format='GLB', export_apply=True, export_yup=True,
                              export_tangents=True, export_vertex_color='ACTIVE')
