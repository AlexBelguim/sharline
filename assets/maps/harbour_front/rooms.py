"""Blender 5.2 -b --factory-startup -P assets/maps/harbour_front/rooms.py -- <layout folder>

What makes the port's buildings rooms: their walls lined and painted for the job each one does, ceilings, floors, lamps
where the lights are, conduit, signs, clocks and extinguishers. It reads the walls and openings from the art crate's
`export_the_layout` (run it again after moving a wall), so every lining ends where the wall does and no opening is
covered. A lining stands at most 9 cm off the wall it is on. Design frame: x east, y north, z up, metres."""
import json
import sys
from math import cos, pi, sin
from pathlib import Path
import bmesh
import bpy
import numpy as np
from mathutils import Vector
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE)]
import vertex_tint
import fitkit as fk
import fittings as ft
from fitkit import C, Pen, TILE
X, Y, Z = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))
D = Path(sys.argv[sys.argv.index('--')+1])
L = json.loads((D/'harbour_layout.json').read_text())

# name, inside of its walls (x0, y0, x1, y1), floor and ceiling, how it is painted
ROOMS = [
    ('gate_office', (37.08, -26.92, 44.85, -18.15), (0., 3.0), 'office'),
    ('harbour_master', (37.08, -26.92, 44.85, -18.15), (3.3, 6.2), 'master'),
    ('inspection', (60.15, -22.62, 68.52, -18.15), (0., 3.2), 'customs'),
    ('records', (89.38, -26.32, 97.85, -18.15), (0., 3.2), 'office'),
    ('freight', (7.15, -47.85, 44.85, -18.15), (0., 9.), 'shed'),
    ('bonded', (60.15, -47.85, 97.85, -18.15), (0., 9.), 'bond'),
    ('canteen', (108.15, -32.12, 127.85, -24.15), (0., 4.2), 'canteen'),
    ('kitchen', (108.15, -35.85, 127.85, -32.28), (0., 4.2), 'tiled'),
    ('lockers', (108.15, -50.32, 123.85, -43.15), (0., 3.8), 'crew'),
    ('showers', (108.15, -54.85, 117.12, -50.48), (0., 3.8), 'tiled'),
    ('drying', (117.28, -54.85, 123.85, -50.48), (0., 3.8), 'crew'),
    ('switch_house', (157.65, -58.85, 163.85, -50.15), (0., 3.4), 'power'),
    ('workshop', (172.15, 11.15, 195.85, 26.85), (0., 8.), 'works'),
    ('lashers', (215.15, 11.15, 225.85, 17.85), (0., 3.4), 'crew'),
    ('cold_row', (146.75, 25.95, 153.45, 36.52), (0., 3.6), 'cold'),
    ('cold_back', (146.75, 36.68, 153.45, 41.85), (0., 3.6), 'cold'),
    ('berth_zero', (263.15, 42.15, 285.85, 57.85), (0., 6.4), 'zero'),
    ('warehouse', (28.15, 4.15, 76.85, 16.85), (0., 7.), 'works'),
    ('east_gate', (96.12, 52.12, 102.88, 57.88), (0., 3.), 'customs'),
]

# the houses on the Town Steps are kit buildings (dressing/town.ron): their walls' inside, and their openings as
# there: side, middle from the wall's west or south end, kind, width, height, sill
HOUSES = [
    ('cafe', (38., -91., 48., -83.), 'cafe', [('n', 2.2, 'Door', 1.3, 2.3, 0), ('n', 5.8, 'Window', 3.6, 2.2, .5), ('w', 4., 'Window', 1.6, 1.2, 1.), ('e', 5.4, 'Window', 1.2, 1.2, 1.)]),
    ('home', (49.4, -91., 59., -83.), 'home', [('n', 5., 'Door', 1.2, 2.2, 0), ('n', 2.2, 'Window', 1.8, 1.3, .9), ('n', 7.6, 'Window', 1.8, 1.3, .9), ('w', 5.2, 'Window', 1.2, 1.2, 1.), ('e', 5.2, 'Window', 1.2, 1.2, 1.)]),
    ('chandler', (60.4, -91., 70.4, -83.), 'store', [('n', 7.6, 'Door', 1.4, 2.3, 0), ('n', 3.4, 'Window', 4.2, 2.2, .5), ('w', 5.2, 'Window', 1.2, 1.2, 1.)]),
]
HOUSE_WALL, HOUSE_Z = .30, (3.634, 6.66)


def houses():
    """Their walls and openings, added to the layout's."""
    for name, (x0, y0, x1, y1), kind, holes in HOUSES:
        w = HOUSE_WALL
        ROOMS.append((name, (x0+w, y0+w, x1-w, y1-w), HOUSE_Z, kind))
        for side in 'nswe':
            o = 0 if side in 'ns' else 1
            base, end = (x0, x1) if o == 0 else (y0, y1)
            c = {'n': y1-w, 's': y0, 'w': x0, 'e': x1-w}[side]
            cuts = sorted((base+h[1]-h[3]/2, base+h[1]+h[3]/2, 3.6+h[5], 3.6+h[5]+h[4], h[2]) for h in holes if h[0] == side)
            at = base
            def put(a, b, z0, z1, kind=None):
                lo, hi = [0, 0, z0], [0, 0, z1]
                lo[o], hi[o], lo[1-o], hi[1-o] = a, b, c, c+w
                if kind:
                    L['openings'].append(dict(kind=kind, min=lo, max=hi))
                elif b-a > .02 and z1-z0 > .02:
                    L['pieces'].append(dict(role='Wall(House)', min=lo, max=hi, ramp=None))
            for a, b, z0, z1, k in cuts:
                put(at, a, 3.6, 6.8)
                put(a, b, 3.6, z0)
                put(a, b, z1, 6.8)
                put(a, b, z0, z1, k)
                at = b
            put(at, end, 3.6, 6.8)


houses()

# bands up a wall from its floor: to this height, tint, surface, how far it stands off the wall
TOP = 99.
PAINT = {
    'office': [(.12, 'iron', 'paint', .024), (1.05, 'teal', 'wall', .012), (1.10, 'orange', 'paint', .016), (TOP, 'cream', 'wall', .012)],
    'master': [(.12, 'brown', 'wood', .026), (1.00, 'wood', 'wood', .018), (1.06, 'brown', 'wood', .034), (TOP, 'cream', 'wall', .012)],
    'customs': [(.12, 'iron', 'paint', .024), (1.05, 'coral', 'wall', .012), (1.10, 'cream', 'paint', .016), (TOP, 'cream', 'wall', .012)],
    'shed': [(.18, 'stone', 'cast', .05), (1.30, 'deep', 'wall', .012), (1.38, 'orange', 'paint', .016), (2.60, 'cream', 'wall', .012), (2.72, 'steel', 'metal', .05), (TOP, 'liner', 'sheet', .012)],
    'bond': [(.18, 'stone', 'cast', .05), (1.30, 'coral', 'wall', .012), (1.38, 'cream', 'paint', .016), (2.60, 'cream', 'wall', .012), (2.72, 'steel', 'metal', .05), (TOP, 'liner', 'sheet', .012)],
    'works': [(.18, 'stone', 'cast', .05), (1.30, 'olive', 'wall', .012), (1.38, 'yellow', 'paint', .016), (2.60, 'cream', 'wall', .012), (2.72, 'steel', 'metal', .05), (TOP, 'liner', 'sheet', .012)],
    'canteen': [(.12, 'iron', 'paint', .024), (1.05, 'coral', 'wall', .012), (1.11, 'yellow', 'paint', .016), (TOP, 'cream', 'wall', .012)],
    'crew': [(.12, 'iron', 'paint', .024), (1.05, 'teal', 'wall', .012), (1.10, 'yellow', 'paint', .016), (TOP, 'cream', 'wall', .012)],
    'tiled': [(.14, 'deep', 'tile', .022), (1.90, 'white', 'tile', .014), (2.05, 'teal', 'tile', .016), (TOP, 'white', 'wall', .010)],
    'power': [(.12, 'iron', 'paint', .024), (1.20, 'grey', 'wall', .012), (1.30, 'yellow', 'paint', .016), (TOP, 'cream', 'wall', .012)],
    'cold': [(.22, 'chrome', 'metal', .035), (1.20, 'white', 'paint', .012), (1.42, 'blue', 'paint', .016), (TOP, 'white', 'paint', .012)],
    'cafe': [(.12, 'brown', 'wood', .026), (1.05, 'coral', 'wall', .012), (1.12, 'brown', 'wood', .034), (TOP, 'cream', 'wall', .012)],
    'home': [(.12, 'cream', 'wood', .026), (1.70, 'ice', 'wall', .012), (1.76, 'cream', 'wood', .03), (TOP, 'white', 'wall', .012)],
    'store': [(.12, 'brown', 'wood', .026), (1.30, 'wood', 'wood', .018), (1.36, 'brown', 'wood', .034), (TOP, 'cream', 'wall', .012)],
    'zero': [(.20, 'iron', 'paint', .024), (1.60, 'navy', 'wall', .012), (1.68, 'red', 'paint', .016), (TOP, 'stone', 'cast', .012)],
}
FLOOR = {'office': ('lino', 'sand', 'canvas'), 'customs': ('lino', 'sand', 'canvas'), 'canteen': ('lino', 'cream', 'orange'), 'tiled': ('tile', 'white', 'ice'),
         'crew': ('lino', 'stone', 'grey'), 'master': ('wood', 'wood', 'wood'), 'cafe': ('tile', 'cream', 'coral'), 'home': ('wood', 'wood', 'wood'), 'store': ('wood', 'brown', 'brown')}
CEILING = {'office', 'master', 'customs', 'canteen', 'crew', 'tiled', 'cold', 'power', 'cafe', 'home', 'store'}
C['liner'] = tuple(v/255 for v in (226, 212, 178))
WALLS = ('Wall(', 'DepotWall', 'ShedWall', 'GatehouseWall', 'Bulkhead')


def signs(p):
    """Wayfinding and safety: the port's own words, one size of letter a sign."""
    ink = 'dark'
    def plate(n, w, h, base, words, tint, band=None):
        q = p.new(n, w, h, base).rect(0, 0, 1, .02, tint).rect(0, .98, 1, .02, tint).rect(0, 0, .02*h/w, 1, tint).rect(1-.02*h/w, 0, .02*h/w, 1, tint)
        if band:
            q.rect(0, .74, 1, .26, band)
        k = len(words)
        for i, s in enumerate(words):
            u = len(s)*6-1
            high = min(.62/k, .84*w*7/u/h)
            q.text(s, .5-(u*high*h/7)/w/2, .88-(i+1)*.80/k+(.80/k-high)/2, high, tint)
        return q
    plate('g_exit', 300, 110, 'green', ['EXIT'], 'white')
    plate('g_aisle', 420, 150, 'yellow', ['KEEP THE', 'AISLE CLEAR'], ink)
    plate('g_hats', 420, 150, 'blue', ['HELMETS', 'IN THE SHED'], 'white')
    plate('g_seal', 420, 150, 'coral', ['BROKEN SEAL', 'STOP  CALL IN'], 'white')
    plate('g_wash', 300, 150, 'teal', ['WASH', 'YOUR HANDS'], 'white')
    plate('g_live', 300, 150, 'yellow', ['LIVE  6 KV'], ink)
    plate('g_cold', 420, 150, 'blue', ['KEEP  2 TO 8 C', 'SHUT THE DOOR'], 'white')
    plate('g_eye', 420, 150, 'olive', ['EYES  EARS', 'HANDS'], 'white')
    plate('g_zero', 420, 150, 'white', ['NOTHING SIGNED', 'NOTHING SAID'], 'red')
    plate('g_quiet', 420, 150, 'cream', ['WEEK 31', 'LOADS TO BERTH 00'], 'deep')
    plate('g_tea', 300, 150, 'orange', ['THE BAIT BOX', 'OPEN 04 TO 22'], 'white')
    plate('g_shift', 420, 150, 'navy', ['NIGHT SHIFT', 'SIGN IN HERE'], 'white')
    for i in range(1, 7):
        plate(f'g_bay{i}', 200, 200, 'deep', [f'{i:02d}'], 'cream')
    return p


SIGNS = {'gate_office': ['g_shift', 'g_quiet'], 'harbour_master': ['port'], 'inspection': ['g_seal'], 'records': ['g_quiet'], 'freight': ['g_aisle', 'g_hats', 'g_quiet', 'g_aisle'],
         'bonded': ['g_seal', 'g_aisle', 'g_hats', 'g_seal'], 'canteen': ['g_tea', 'g_wash'], 'kitchen': ['g_wash'], 'lockers': ['g_shift', 'g_hats'], 'showers': ['g_wash'], 'drying': ['g_shift'],
         'switch_house': ['g_live'], 'workshop': ['g_eye', 'g_hats', 'g_aisle'], 'lashers': ['g_hats'], 'cold_row': ['g_cold'], 'cold_back': ['g_cold'], 'berth_zero': ['g_zero', 'g_zero'],
         'warehouse': ['g_eye', 'g_aisle', 'g_hats'], 'east_gate': ['g_seal'], 'cafe': ['g_wash'], 'home': [], 'chandler': ['g_quiet']}
HUNG = {'gate_office', 'harbour_master', 'inspection', 'records', 'freight', 'bonded', 'canteen', 'lockers', 'switch_house', 'workshop', 'lashers', 'warehouse', 'berth_zero', 'cold_back', 'east_gate', 'cafe', 'home', 'chandler'}


class Face:
    """A piece of wall seen from a room: from a to b along it, z0 to z1, `n` into the room."""
    def __init__(self, axis, sign, c, a, b, z0, z1, room):
        self.axis, self.sign, self.c, self.a, self.b, self.z0, self.z1, self.room = axis, sign, c, a, b, z0, z1, room
        self.n = (X if axis == 0 else Y)*sign
        self.t = Z.cross(self.n)*-1                 # to the right for somebody looking at it
        self.right = self.t

    def at(self, s, z, off=0.):
        """s in world metres along the wall."""
        return Vector((self.c+self.sign*off, s, z)) if self.axis == 0 else Vector((s, self.c+self.sign*off, z))


def panel(m, f, a, b, z0, z1, off, tint, mat, room, low=1., high=1.):
    """A flat piece of lining on world coordinates, darker toward the room's corners."""
    lo, hi = (room[1][1], room[1][3]) if f.axis == 0 else (room[1][0], room[1][2])
    cuts = [a]+[c for c in (lo+.35, hi-.35) if a+.05 < c < b-.05]+[b]
    dark = lambda s: .80 if min(s-lo, hi-s) < .02 else 1.
    for p, q in zip(cuts, cuts[1:]):
        pts = [f.at(p, z0, off), f.at(q, z0, off), f.at(q, z1, off), f.at(p, z1, off)]
        g = 1 if (f.axis == 0) == (f.sign > 0) else -1
        uv = [(g*s/TILE, z/TILE) for s, z in ((p, z0), (q, z0), (q, z1), (p, z1))]
        m.face(pts, f.n, mat, tint, uv=uv, k=[dark(p)*low, dark(q)*low, dark(q)*high, dark(p)*high])


def line(m, f, room):
    """The bands of one piece of wall."""
    z = room[2][0]
    for top, tint, mat, off in PAINT[room[3]]:
        a, b = max(z, f.z0), min(room[2][0]+top, f.z1)
        z = room[2][0]+top
        if b-a < .004:
            continue
        foot, head = a-room[2][0], room[2][1]-b
        if b-a > .8 and foot < 1.5:
            panel(m, f, f.a, f.b, a, a+.35, off, tint, mat, room, .84, 1.)
            panel(m, f, f.a, f.b, a+.35, b, off, tint, mat, room, 1., .86 if head < .05 else 1.)
        else:
            panel(m, f, f.a, f.b, a, b, off, tint, mat, room, .9 if foot < .05 else 1., .88 if head < .05 else 1.)
        if off > .013:              # its ledge, above and below
            for q, up in ((b, Z), (a, -Z)):
                m.face([f.at(f.a, q, 0), f.at(f.b, q, 0), f.at(f.b, q, off), f.at(f.a, q, off)], up, mat, tint, f.t, k=1.05 if up is Z else .7)
    # the ends, seen in a doorway
    for s, d in ((f.a, -1), (f.b, 1)):
        out = (Y if f.axis == 0 else X)*d
        m.face([f.at(s, f.z0, 0), f.at(s, f.z0, .012), f.at(s, f.z1, .012), f.at(s, f.z1, 0)], out, 'paint', 'iron', Z)
    kind = room[3]
    if kind in ('shed', 'bond', 'works'):
        low = max(f.z0, 2.72)
        if f.z1-low > .5:
            k = int(np.ceil((f.a+.1)/1.2))
            while k*1.2 < f.b-.1:                    # the liner sheets' laps
                m.bar(f.at(k*1.2, low, .016), f.at(k*1.2, f.z1, .016), .035, .012, 'liner', 'sheet', up=f.n, r=.003, ends=False)
                k += 1
            for zz in (4.55, 6.75):                  # girts
                if low < zz < f.z1-.1:
                    m.bar(f.at(f.a, zz, .035), f.at(f.b, zz, .035), .14, .05, 'steel', 'metal', up=f.n)
        if f.z0 < 3:
            k = int(np.ceil((f.a+.25)/5.))
            while k*5. < f.b-.25:                    # the frames' columns
                s = k*5.
                for d in (-.085, .085):
                    m.bar(f.at(s+d, f.z0+.004, .05), f.at(s+d, f.z1, .05), .018, .085, 'blue', 'paint', up=f.n, ends=False)
                m.bar(f.at(s, f.z0+.004, .045), f.at(s, f.z1, .045), .17, .02, 'blue', 'paint', up=f.n, ends=False)
                if f.z0 < .1:
                    m.bar(f.at(s, 0, .045), f.at(s, .32, .045), .24, .09, 'yellow', 'paint', up=f.n)
                k += 1
    elif kind == 'cold':
        k = int(np.ceil((f.a+.1)/1.2))
        while k*1.2 < f.b-.1:
            m.bar(f.at(k*1.2, max(f.z0, .22), .018), f.at(k*1.2, f.z1, .018), .045, .012, 'chrome', 'metal', up=f.n, r=.003, ends=False)
            k += 1
    elif kind in ('master', 'store'):                           # the panelling's stiles
        k = int(np.ceil((f.a+.1)/.7))
        while k*.7 < f.b-.1 and f.z0 < room[2][0]+.5:
            m.bar(f.at(k*.7, room[2][0]+.12, .026), f.at(k*.7, min(f.z1, room[2][0]+1.0), .026), .07, .016, 'brown', 'wood', up=f.n, r=.003, ends=False)
            k += 1


def faces():
    """Every piece of wall that a room sees, cut at the rooms' edges."""
    out = []
    pieces = [p for p in L['pieces']+L.get('yard', []) if p['role'].startswith(WALLS) and not p['ramp']]
    for p in pieces:
        lo, hi = p['min'], p['max']
        thin = 0 if hi[0]-lo[0] < hi[1]-lo[1] else 1
        if hi[thin]-lo[thin] > .6 or hi[2]-lo[2] < .05:
            continue
        o = 1-thin
        for sign in (-1, 1):
            c = hi[thin] if sign > 0 else lo[thin]
            sa = sorted({lo[o], hi[o], *[v for r in ROOMS for v in (r[1][o], r[1][o+2]) if lo[o] < v < hi[o]]})
            sz = sorted({lo[2], hi[2], *[v for r in ROOMS for v in r[2] if lo[2] < v < hi[2]]})
            for a, b in zip(sa, sa[1:]):
                for z0, z1 in zip(sz, sz[1:]):
                    q = [0, 0, (z0+z1)/2]
                    q[thin], q[o] = c+sign*.06, (a+b)/2
                    room = next((r for r in ROOMS if r[1][0] < q[0] < r[1][2] and r[1][1] < q[1] < r[1][3] and r[2][0] < q[2] < r[2][1]), None)
                    if room and b-a > .03:
                        out.append(Face(thin, sign, c, a, b, z0, z1, room))
    return out


# ------------------------------------------------------------------------------------------------ what hangs on them
STAND = [(np.array(p['min']), np.array(p['max'])) for p in L['pieces']+L.get('yard', []) if p['role'].startswith(('Fit(', 'Equipment', 'Stair', 'Rack', 'Store', 'Landing', 'Window', 'Mezz', 'Crates', 'Cage', 'Console'))]
HOLES = [(np.array(o['min']), np.array(o['max'])) for o in L['openings']]
taken = []


def clear(f, s0, s1, z0, z1, deep=.5):
    if s0 < f.a+.05 or s1 > f.b-.05 or z0 < f.z0 or z1 > f.z1:
        return False
    p, q = f.at(s0, z0, .0), f.at(s1, z1, deep)
    lo, hi = np.minimum(p, q), np.maximum(p, q)
    pad = np.array((.05, .05, .02))
    if any((a < hi+pad).all() and (b > lo-pad).all() for a, b in STAND+taken):
        return False
    pad = np.array((.22, .22, .15))                  # an opening's frame
    return not any((a < hi+pad).all() and (b > lo-pad).all() for a, b in HOLES)


def take(f, s0, s1, z0, z1):
    p, q = f.at(s0, z0, .0), f.at(s1, z1, .3)
    taken.append((np.minimum(p, q), np.maximum(p, q)))


def places(fs, w, z0, z1, step=.5):
    """Free places on a room's walls, the middle of the longest pieces first."""
    for f in sorted(fs, key=lambda f: f.a-f.b):
        if f.b-f.a < w+.3:
            continue
        mid = (f.a+f.b)/2
        for i in range(int((f.b-f.a)/step)+1):
            s = mid+(i+1)//2*step*(1 if i % 2 else -1)
            if clear(f, s-w/2, s+w/2, z0, z1):
                yield f, s


def plate(m, f, s, z, w, name, off=.02, frame='iron'):
    x, y, pw, ph = m.prints.at[name]
    h = w*ph/pw
    c = f.at(s, z, off)
    m.bar(f.at(s, z-h/2-.012, off), f.at(s, z+h/2+.012, off), w+.024, .014, frame, 'paint', up=f.n, r=.003)
    m.print(name, f.at(s, z, off+.0075), Z.cross(f.n), Z, w)
    for u in (-1, 1):
        for v in (-1, 1):
            m.tube(f.at(s+u*(w/2-.02), z+v*(h/2-.02), off+.007), f.at(s+u*(w/2-.02), z+v*(h/2-.02), off+.012), .006, 'steel', 'metal', 6)


def extinguisher(m, f, s, z):
    m.bar(f.at(s, z-.30, .018), f.at(s, z+.34, .018), .24, .012, 'red', 'paint', up=f.n)
    m.tube(f.at(s, z-.27, .10), f.at(s, z+.17, .10), .072, 'red', 'paint', 14, lip=.02)
    m.tube(f.at(s, z+.17, .10), f.at(s, z+.23, .10), .022, 'iron', 'metal', 8)
    m.bar(f.at(s, z+.24, .06), f.at(s, z+.27, .17), .02, .012, 'iron', 'metal')
    m.pipe([f.at(s, z+.21, .10), f.at(s+.09, z+.14, .12), f.at(s+.085, z-.12, .12)], .010, 'rubber', 'soft', 6)
    m.bar(f.at(s, z-.10, .172), f.at(s, z+.06, .172), .09, .003, 'cream', 'paint', up=f.n, r=0)
    m.bar(f.at(s, z-.02, .03), f.at(s, z+.01, .03), .17, .03, 'iron', 'metal', up=f.n)


def clock(m, f, s, z):
    m.tube(f.at(s, z, .012), f.at(s, z, .055), .19, 'iron', 'paint', 24, lip=.012)
    m.print('clock', f.at(s, z, .055), Z.cross(f.n), Z, .345)


def vent(m, f, s, z, w=.7, h=.36):
    m.bar(f.at(s, z-h/2, .02), f.at(s, z+h/2, .02), w, .02, 'dark', 'paint', up=f.n, r=.004)
    for k in range(7):
        q = z-h/2+.045+k*(h-.09)/6
        a = f.at(s-w/2+.03, q, .034), f.at(s+w/2-.03, q, .034)
        m.bar(*a, .03, .006, 'grey', 'paint', up=(f.n+Z).normalized(), ends=False)
    for a, b in (((s-w/2, z-h/2), (s+w/2, z-h/2)), ((s-w/2, z+h/2), (s+w/2, z+h/2)), ((s-w/2, z-h/2), (s-w/2, z+h/2)), ((s+w/2, z-h/2), (s+w/2, z+h/2))):
        m.bar(f.at(*a, .032), f.at(*b, .032), .035, .02, 'grey', 'paint', up=f.n)


def switch(m, f, s, z):
    m.bar(f.at(s, z-.075, .03), f.at(s, z+.075, .03), .10, .04, 'grey', 'paint', up=f.n, r=.006)
    for k in (-.03, .03):
        m.bar(f.at(s, z+k-.016, .054), f.at(s, z+k+.016, .054), .035, .012, 'white', 'soft', up=f.n, r=.003)


def conduit(m, room, fs):
    """Two runs under the ceiling or the girts, clipped to the wall, with a drop to a switch beside each door."""
    z0, z1 = room[2]
    z = 2.92 if room[3] in ('shed', 'bond', 'works', 'zero') else z0+min(2.72, z1-z0-.22)
    for f in fs:
        if not f.z0+.03 < z < f.z1-.03 or f.b-f.a < .4:
            continue
        for k, (r, t) in enumerate(((.014, 'steel'), (.010, 'orange'))):
            q = z+.045*k
            m.tube(f.at(f.a, q, .032), f.at(f.b, q, .032), r, t, 'metal' if k == 0 else 'paint', 8, ends=False)
        s = f.a+.3
        while s < f.b-.1:
            m.bar(f.at(s, z-.03, .034), f.at(s, z+.075, .034), .022, .036, 'steel', 'metal', up=f.n, r=.002)
            s += 1.6
    for o in L['openings']:
        if o['kind'] != 'Door':
            continue
        a, b = np.array(o['min']), np.array(o['max'])
        for f in fs:
            i = 1-f.axis
            if not (abs((a[f.axis]+b[f.axis])/2-f.c) < .35 and abs(a[2]-z0) < .1):
                continue
            for s, d in ((b[i]+.42, 1), (a[i]-.42, -1)):
                if clear(f, s-.07, s+.07, z0+1.15, z0+1.42, .25):
                    switch(m, f, s, z0+1.28)
                    take(f, s-.1, s+.1, z0+1.1, z0+1.5)
                    if f.z1 > z:
                        m.tube(f.at(s, z0+1.35, .032), f.at(s, z, .032), .011, 'steel', 'metal', 8, ends=False)
                        m.ball(f.at(s, z, .034), .026, 'steel', 'metal', 8)
                    break
            # over the door, in the room: the way out
            mid = (a[i]+b[i])/2
            if f.a <= mid <= f.b and f.z0 >= b[2]-.05 and f.z1 > b[2]+.42 and room[0] not in ('kitchen', 'showers', 'cafe', 'home', 'chandler'):
                plate(m, f, mid, b[2]+.30, .52, 'g_exit', .05)


def dress(m, room, fs):
    name, (x0, y0, x1, y1), (z0, z1), kind = room
    big = kind in ('shed', 'bond', 'works', 'zero')
    if name in HUNG:
        for f, s in places(fs, .4, z0+(2.0 if z1-z0 < 3.3 else 2.15), z0+(2.4 if z1-z0 < 3.3 else 2.55)):
            clock(m, f, s, z0+(2.2 if z1-z0 < 3.3 else 2.35))
            take(f, s-.3, s+.3, z0+1.9, z0+2.6)
            break
    for i, n in enumerate(SIGNS[name]):
        w = 1.15 if n == 'port' else (.95 if big else .62) if m.prints.at[n][2] > 350 else (.7 if big else .46)
        h = w*m.prints.at[n][3]/m.prints.at[n][2]
        z = z0+(1.95 if big else 1.72)
        got = list(places(fs, w, z-h/2, z+h/2, 1.5))
        if got:
            f, s = got[(i*5) % len(got)] if big else got[0]
            plate(m, f, s, z, w, n)
            take(f, s-w/2, s+w/2, z-h/2, z+h/2)
    done = []
    for f, s in places(fs, .3, z0+.55, z0+1.35, 1.):
        p = f.at(s, 0)
        if all((p-q).length > 11 for q in done):
            extinguisher(m, f, s, z0+.95)
            take(f, s-.2, s+.2, z0+.5, z0+1.4)
            done.append(p)
        if len(done) >= (4 if big else 1):
            break
    if z1-z0 < 5:
        z = z1-.36
        for f, s in places(fs, .75, z-.2, z+.2):
            vent(m, f, s, z)
            break
    if big:                          # bay numbers, high enough to read over the racks
        n = 1
        for f in sorted(fs, key=lambda f: (f.axis, f.sign, f.a)):
            s = f.a+2.5
            while s < f.b-.6 and n < 7:
                if clear(f, s-.45, s+.45, 3.4, 4.3, .2):
                    plate(m, f, s, 3.85, .8, f'g_bay{n}')
                    n += 1
                s += 9
    if name in ('gate_office', 'records', 'inspection', 'lockers', 'lashers', 'canteen', 'switch_house', 'cold_back'):
        r = np.random.default_rng(len(name))
        put = 0
        for f, s in places(fs, .3, z0+1.35, z0+1.75, .8):
            m.sheet(['rota', 'reroute', 'passes', 'memo', 'letter'][r.integers(5)], f.at(s, z0+1.52, .016), Z.cross(f.n), Z, .21, r.uniform(-.06, .06))
            take(f, s-.12, s+.12, z0+1.4, z0+1.7)
            put += 1
            if put == 3:
                break


def floor(m, room):
    kind = FLOOR.get(room[3])
    if not kind:
        return
    mat, a, b = kind
    (x0, y0, x1, y1), z = room[1], room[2][0]+.005
    step = .5 if mat != 'wood' else 8.
    nx, ny = max(1, round((x1-x0)/step)), max(1, round((y1-y0)/step))
    r = np.random.default_rng(3)
    edge = lambda x, y: .78 if min(x-x0, x1-x, y-y0, y1-y) < .02 else 1.
    for i in range(nx):
        for j in range(ny):
            p = [(x0+(x1-x0)*(i+u)/nx, y0+(y1-y0)*(j+v)/ny) for u, v in ((0, 0), (1, 0), (1, 1), (0, 1))]
            k = r.uniform(.93, 1.04)
            m.face([Vector((*q, z)) for q in p], Z, 'paint' if mat == 'lino' else mat, a if (i+j) % 2 else b, uv=[(q[0]/TILE, q[1]/TILE) for q in p], k=[k*edge(*q) for q in p])


def ceiling(m, room):
    name, (x0, y0, x1, y1), (z0, z1), kind = room
    if kind not in CEILING:
        return
    z = z1-.012
    pts = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    m.face([Vector((*p, z)) for p in pts], -Z, 'wall', 'white' if kind in ('cold', 'tiled') else 'cream', uv=[(p[0]/TILE, p[1]/TILE) for p in pts], k=1.12)
    if kind in ('canteen', 'crew', 'power', 'tiled', 'cafe', 'home', 'store'):       # downstand beams
        n = max(1, round((x1-x0)/4))
        for i in range(1, n):
            x = x0+(x1-x0)*i/n
            m.box((x-.11, y0, z1-.17), (x+.11, y1, z-.001), *(('brown', 'wood') if kind in ('cafe', 'home', 'store') else ('white' if kind == 'tiled' else 'stone', 'wall')), .012)
    else:                                                   # a hung ceiling's tees
        for i in range(1, round((x1-x0)/1.2)):
            x = x0+i*1.2
            m.bar((x, y0, z-.003), (x, y1, z-.003), .03, .012, 'chrome' if kind == 'cold' else 'steel', 'metal', ends=False)
        for j in range(1, round((y1-y0)/1.2)):
            y = y0+j*1.2
            m.bar((x0, y, z-.004), (x1, y, z-.004), .03, .012, 'chrome' if kind == 'cold' else 'steel', 'metal', ends=False)


def trusses(m, room):
    """Purlins and the frames' rafters under a shed's roof."""
    name, (x0, y0, x1, y1), (z0, z1), kind = room
    if kind not in ('shed', 'bond', 'works', 'zero') or name == 'warehouse':     # the yard's shed has its own
        return
    for i in range(1, int((y1-y0)/2.4)+1):
        y = y0+(y1-y0)*(i-.5)/int((y1-y0)/2.4)
        m.bar((x0, y, z1-.05), (x1, y, z1-.05), .07, .10, 'steel', 'metal', ends=False)
    k = int(np.ceil((x0+.5)/5.))
    while k*5. < x1-.5:
        x = k*5.
        for zz, w, t in ((z1-.12, .22, .024), (z1-.44, .22, .024), (z1-.28, .016, .32)):
            m.bar((x, y0, zz), (x, y1, zz), w, t, 'blue', 'paint', ends=False)
        k += 1


def lamp(m, at, glow, top):
    """A tube in its cage under a tray, hung on two rods; a red one is a bulkhead lamp; a depot's is a pair of trays."""
    x, y, z = at
    if glow == 'Red':
        m.tube((x, y, z+.10), (x, y, z+.20), .15, 'iron', 'paint', 16, lip=.012)
        m.tube((x, y, z-.05), (x, y, z+.10), .095, 'red', 'alert', 14, lip=.03)
        for k in range(4):
            a = k*pi/4
            d = Vector((cos(a), sin(a), 0))*.125
            m.pipe([Vector((x, y, z+.10))+d, Vector((x, y, z-.06))+d*.8, Vector((x, y, z-.085))], .006, 'steel', 'metal', 6)
            m.pipe([Vector((x, y, z+.10))-d, Vector((x, y, z-.06))-d*.8, Vector((x, y, z-.085))], .006, 'steel', 'metal', 6)
        if top-z > .25:
            m.tube((x, y, z+.20), (x, y, top), .016, 'steel', 'metal', 8)
        return
    for dy in ((-.16, .16) if glow == 'Depot' else (0,)):
        lx = 1.2 if glow == 'Depot' else .72
        m.cut([(-.10, .06), (.10, .06), (.06, .15), (-.06, .15)], (x, y+dy, z), Y, Z, 2*lx, 'cream', 'paint')
        m.tube((x-lx+.06, y+dy, z+.03), (x+lx-.06, y+dy, z+.03), .026, 'white', 'lamp', 10)
        for s in (-1, 1):
            m.box((x+s*(lx-.05)-.03, y+dy-.04, z-.01), (x+s*(lx-.05)+.03, y+dy+.04, z+.08), 'iron', 'paint', .006)
        n = 7 if glow == 'Depot' else 5
        for i in range(n):
            q = x-lx+.18+i*(2*lx-.36)/(n-1)
            pts = [(q, y+dy+.075*cos(a), z+.055-.09*sin(a)) for a in [pi*k/5 for k in range(6)]]
            for a, b in zip(pts, pts[1:]):
                m.bar(a, b, .006, .006, 'steel', 'metal', r=0, ends=False)
        for a in (.8, 1.57, 2.34):
            m.bar((x-lx+.16, y+dy+.075*cos(a), z+.055-.09*sin(a)), (x+lx-.16, y+dy+.075*cos(a), z+.055-.09*sin(a)), .005, .005, 'steel', 'metal', r=0, ends=False)
    for s in (-1, 1):
        q = x+s*(.85 if glow == 'Depot' else .5)
        if glow == 'Depot':
            m.box((q-.02, y-.20, z+.14), (q+.02, y+.20, z+.17), 'steel', 'metal', .004)
        m.tube((q, y, z+.14), (q, y, max(top, z+.2)), .008, 'steel', 'metal', 6)
    m.pipe([(x, y, z+.14), (x+.03, y, (z+top)/2+.1), (x, y, top)], .008, 'dark', 'soft', 6)


def tile(n=512):
    """Glazed tiles of 0.1 m with a grey joint."""
    y, x = np.indices((n, n), dtype='f')*TILE/n
    e = np.minimum(np.minimum(x % .1, .1-x % .1), np.minimum(y % .1, .1-y % .1))
    joint = fk.clamp((.0032-e)*600)
    tone = np.random.default_rng(4).uniform(-.035, .035, (20, 20)).astype('f')[(y/.1).astype(int) % 20, (x/.1).astype(int) % 20]
    t = .95+tone-.34*joint
    return fk.surface('tile', t[:, :, None]*np.ones(3, 'f'), 1.6*fk.clamp(e*220)-1.2*joint, .16+.6*joint, 0*t)


def filed(name):
    """One of the map's shared tiles (surfaces.py) as a material here."""
    mat = fk.b1.bc.material('Room_'+name, (1, 1, 1), .6)
    nt, bs = mat.node_tree, fk.b1.bc._principled(mat)
    out = {}
    for m in ('albedo', 'relief', 'surface'):
        nd = nt.nodes.new('ShaderNodeTexImage')
        nd.image = bpy.data.images.load(str(ROOT/f'game/assets/textures/harbour/{name}_{m}.png'))
        if m != 'albedo':
            nd.image.colorspace_settings.name = 'Non-Color'
        nd.image.pack()
        out[m] = nd.outputs[0]
    nt.links.new(out['albedo'], bs.inputs['Base Color'])
    nm = nt.nodes.new('ShaderNodeNormalMap')
    nt.links.new(out['relief'], nm.inputs['Color'])
    nt.links.new(nm.outputs[0], bs.inputs['Normal'])
    ch = nt.nodes.new('ShaderNodeSeparateColor')
    nt.links.new(out['surface'], ch.inputs[0])
    nt.links.new(ch.outputs[1], bs.inputs['Roughness'])
    nt.links.new(ch.outputs[2], bs.inputs['Metallic'])
    return mat


def main():
    yard = [p for p in L.get('yard', []) if p['role'].startswith(WALLS)]
    print('yard walls', len(yard), sorted({p['role'] for p in L.get('yard', [])}))
    sheet = signs(ft.prints())
    mats = {k: v for k, v in fk.materials(512).items() if k in ('soft', 'lamp', 'glow', 'alert', 'glass')}
    mats.update({n: filed(n) for n in ('paint', 'metal', 'wood', 'wall', 'cast', 'sheet')})
    mats['tile'] = tile()
    mats['print'] = sheet.material()
    fs = faces()
    total = 0
    for room in ROOMS:
        mine = [f for f in fs if f.room is room]
        m = Pen(sheet)
        for f in mine:
            line(m, f, room)
        floor(m, room)
        ceiling(m, room)
        trusses(m, room)
        _, tris = m.build('Room_'+room[0], mats, ao=0)
        m = Pen(sheet)
        conduit(m, room, mine)
        dress(m, room, mine)
        root, more = m.build('Dress_'+room[0], mats)
        total += tris+more
        print(f'{room[0]:15} {len(mine):4} pieces of wall {tris:6} + {more:5} triangles')
    m = Pen(sheet)
    for (x, y, z), glow in L.get('lamps', []):
        room = next((r for r in ROOMS if r[1][0] < x < r[1][2] and r[1][1] < y < r[1][3] and r[2][0] < z < r[2][1]), None)
        lamp(m, (x, y, z), glow, room[2][1]-.01 if room else z+.42)
    _, more = m.build('Lamps', mats, ao=0)
    print('lamps', more, 'all together', total+more)
    for ob in bpy.context.scene.objects:             # caps are many-sided, and tangents want triangles
        bm = bmesh.new()
        bm.from_mesh(ob.data)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4])
        bm.to_mesh(ob.data)
        bm.free()
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/'rooms.blend'), compress=True)
    vertex_tint.wire()
    bpy.ops.export_scene.gltf(filepath=str(ROOT/'game/assets/maps/harbour_front/rooms.glb'), export_format='GLB', export_apply=True,
                              export_yup=True, export_tangents=True, export_vertex_color='MATERIAL')


if __name__ == '__main__':
    main()
