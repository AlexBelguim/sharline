"""What people have built and left in the country round the wreck: timber huts, sheds, trucks, camps, masts, fences.
A kit for `spots.py`. Everything stands on flat ground at z 0 and faces -y; what can be touched is solid as it is drawn."""
import sys
from math import ceil, atan2, cos, hypot, pi, sin
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import cryo_block as b
import hub as h
import hub_wreck as w
from cryo_block import X, Y, Z, nz
from hub import C, ShipPen, fk
from shipkit import wall_pieces
from mathutils import Vector

rnd = w.rnd
C.update(fk.hexes(timber='8a6646', timberb='6f5540', timberc='9c7a55', silver='8f8a80', tarred='3c3936', moss='56743c', slate='5a6270', tin='8b949c', tinr='8a5f48', earth='5f4e3c', earthb='4d4038',
                  ash='3a3634', stonea='9a968c', stoneb='7f7c76', stonec='b0aa9c', ply='c8a16a', forest='3f6b4a', ranger='d9a13a', reflect='f4e6c0', net='7a7a5e', heat='6a5a78', heatb='8c6a4a', bell='4b4a5c', concrete='a9a69e', concreteb='8d8a84', snow='dfe2dc'))
WOODS = ('timber', 'timber', 'timberb', 'timberc', 'silver')
V = Vector


def pick(*t):
    return rnd.choice(t)


# ------------------------------------------------------------------------------------------------ walls and roofs
def wall(m, a, c, z, holes=(), kind='board', tint=None, thick=.14, inside='ply', solid=True, gable=None):
    """A wall from a to c on the ground, seen from its outer side (to the right of a -> c). kind: board, log, tin, stone, block.
    `gable`: its top follows a function of the metres along it."""
    a, c = V((*a, 0)), V((*c, 0))
    l = (c-a).length
    yaw = atan2(c.y-a.y, c.x-a.x)*180/pi
    with m.at(a, yaw):
        for x0, x1, z0, z1 in wall_pieces((0, l), z, holes):
            if solid:
                m.solid('Bulkhead', (x0, 0, z0), (x1, thick, z1))
            m.box((x0, .02, z0), (x1, thick-.02, z1), 'tarred', 'paint', 0.)
            if kind == 'log':
                n = max(1, round((z1-z0)/.27))
                r = (z1-z0)/n/2
                for i in range(n):
                    e = .22 if x0 < .01 else 0, .22 if x1 > l-.01 else 0
                    zz = z0+r+i*2*r
                    m.tube((x0-e[0]*(i % 2), thick/2, zz), (x1+e[1]*(i % 2), thick/2, zz), r*1.08, pick(*WOODS[:4]), 'wood', 8)
                continue
            if kind == 'tin':
                n = max(1, round((x1-x0)/.19))
                for i in range(n):
                    x = x0+(i+.5)*(x1-x0)/n
                    k = .9+.12*nz(x*.7, z0, l)
                    m.bar((x, 0, z0), (x, 0, z1), .10, .05, tint or 'tin', 'worn', up=-Y, r=.02, ends=False)
                m.face([(x0, -.004, z0), (x1, -.004, z0), (x1, -.004, z1), (x0, -.004, z1)], -Y, 'worn', tint or 'tin', X, k=.8)
            elif kind in ('stone', 'block'):
                zz, row = z0, 0
                while zz < z1-.03:
                    hh = min(z1-zz, .20 if kind == 'block' else rnd.uniform(.18, .32))
                    x = x0-(.2 if row % 2 else 0)
                    while x < x1-.02:
                        ll = .40 if kind == 'block' else rnd.uniform(.25, .6)
                        p, q = max(x, x0), min(x+ll, x1)
                        if q-p > .03:
                            d = 0 if kind == 'block' else rnd.uniform(-.03, .03)
                            m.box((p+.006, -.03+d, zz+.006), (q-.006, .03, zz+hh-.006), tint or pick('stonea', 'stoneb', 'stonec', 'stonea') if kind == 'stone' else tint or pick('concrete', 'concrete', 'concreteb'), 'worn', .02 if kind == 'stone' else .008)
                        x += ll
                    zz += hh
                    row += 1
            else:
                n = max(1, round((x1-x0)/.17))
                for i in range(n):
                    p, q = x0+i*(x1-x0)/n, x0+(i+1)*(x1-x0)/n
                    if rnd.random() < .015:
                        continue
                    m.box((p+.004, -.02-.012*(i % 2), z0-rnd.uniform(0, .02)), (q-.004, .03, z1), tint or pick(*WOODS), 'wood', .004)
            if inside:
                n = max(1, round((z1-z0)/.24))
                for i in range(n):
                    m.box((x0, thick-.03, z0+i*(z1-z0)/n+.003), (x1, thick+.01, z0+(i+1)*(z1-z0)/n-.003), inside, 'wood', 0.)
        if gable:                                                                 # boards up to the roof's line
            n = round(l/.17)
            for i in range(n):
                p, q = i*l/n, (i+1)*l/n
                t = [gable(p), gable(q)]
                if max(t) < z[1]+.02:
                    continue
                for y, o in ((-.015, -Y), (thick+.005, Y)):
                    m.face([(p, y, z[1]), (q, y, z[1]), (q, y, max(t[1], z[1])), (p, y, max(t[0], z[1]))], o, 'wood', (tint if kind == 'board' else None) or pick(*WOODS), Z, k=rnd.uniform(.85, 1.05))
            if solid:
                m.solid('Bulkhead', (l*.25, 0, z[1]), (l*.75, thick, z[1]+(gable(l/2)-z[1])*.5))


def window(m, a, c, x, z0, z1, wide, tint='bone', broken=True, thick=.14):
    """A window's frame and what is left of its glass, in the hole `x` metres along the wall a -> c."""
    a, c = V((*a, 0)), V((*c, 0))
    with m.at(a, atan2(c.y-a.y, c.x-a.x)*180/pi):
        x0, x1 = x-wide/2, x+wide/2
        for lo, hi in (((x0-.09, -.06, z0-.09), (x1+.09, thick+.03, z0)), ((x0-.09, -.06, z1), (x1+.09, thick+.03, z1+.09)), ((x0-.09, -.06, z0), (x0, thick+.03, z1)), ((x1, -.06, z0), (x1+.09, thick+.03, z1))):
            m.box(lo, hi, tint, 'wood', .008)
        m.bar(((x0+x1)/2, thick/2, z0), ((x0+x1)/2, thick/2, z1), .04, .04, tint, 'wood')
        m.bar((x0, thick/2, (z0+z1)/2), (x1, thick/2, (z0+z1)/2), .04, .04, tint, 'wood')
        for i in (0, 1):
            for j in (0, 1):
                p, q, r, s = x0+i*wide/2+.02, x0+(i+1)*wide/2-.02, z0+j*(z1-z0)/2+.02, z0+(j+1)*(z1-z0)/2-.02
                if broken and rnd.random() < .7:
                    for o in (-Y, Y):
                        m.face([(p, thick/2, r), (q, thick/2, r), (p, thick/2, r+(s-r)*rnd.uniform(.2, .9))], o, 'glass', (1., 1., 1.))
                else:
                    for o in (-Y, Y):
                        m.face([(p, thick/2, r), (q, thick/2, r), (q, thick/2, s), (p, thick/2, s)], o, 'glass', (1., 1., 1.))


def door(m, a, c, x, wide=1.15, high=2.05, tint='forest', ajar=100, thick=.14, z=0.):
    """A plank door, its frame, and how far it stands open: never less than leaves the whole opening to walk through."""
    ajar = max(ajar, 100)
    a, c = V((*a, 0)), V((*c, 0))
    with m.at(a, atan2(c.y-a.y, c.x-a.x)*180/pi):
        x0, x1 = x-wide/2, x+wide/2
        for lo, hi in (((x0-.10, -.06, z), (x0, thick+.03, z+high+.1)), ((x1, -.06, z), (x1+.10, thick+.03, z+high+.1)), ((x0-.10, -.06, z+high), (x1+.10, thick+.03, z+high+.1))):
            m.box(lo, hi, 'bone', 'wood', .008)
        with m.at((x0+.02, 0, z), -ajar):
            m.solid('Bulkhead', (0, -.05, 0), (wide-.04, .01, high-.03))
            for i in range(5):
                m.box((i*(wide-.04)/5+.003, -.05, .03), ((i+1)*(wide-.04)/5-.003, 0, high-.03), tint, 'worn', .004)
            for zz in (.35, high-.4):
                m.box((.03, -.075, zz-.06), (wide-.07, .025, zz+.06), tint, 'worn', .006)
            m.bar((wide-.14, -.10, 1.0), (wide-.14, -.10, 1.18), .03, .03, 'steel', 'metal')


def slope(m, p, q, r, s, tint, kind, under='timberb', bare=.03):
    """One plane of a roof: p -> q along the eave, r above q, s above p (at the ridge)."""
    p, q, r, s = map(V, (p, q, r, s))
    n = (q-p).cross(s-p).normalized()
    n = n if n.z > 0 else -n
    u, v = (q-p).normalized(), (s-p).normalized()
    l, d = (q-p).length, (s-p).length
    c = (p+q+r+s)/4
    m.solid_in('Hull', (-l/2, -d/2, -.12), (l/2, d/2, .03), c, u, n.cross(u))
    m.face([x-n*.10 for x in (p, q, r, s)], -n, 'wood', under, u, k=.7)
    for i in range(max(2, round(l/.8))+1):                                     # rafters
        a = p.lerp(q, i/max(2, round(l/.8)))
        m.bar(a-n*.15, a+v*d-n*.15, .07, .12, under, 'wood', up=n)
    if kind == 'tin':
        k = round(l/.9)
        for i in range(k):
            a, e = p+u*(i*l/k), p+u*((i+1)*l/k)
            t = tint if rnd.random() < .8 else 'tinr'
            if rnd.random() < bare:
                continue
            m.face([a, e, e+v*d, a+v*d], n, 'worn', t, v, k=rnd.uniform(.85, 1.05))
            for j in range(4):
                f = a+u*((j+.5)*l/k/4)+n*.015
                m.bar(f, f+v*d, .06, .04, t, 'worn', up=n, r=.012, ends=False)
    else:                                                                        # rows of boards or shingles, moss on them
        rows = max(2, round(d/(.26 if kind == 'shingle' else .34)))
        for j in range(rows):
            x = 0.
            while x < l-.02:
                g = min(rnd.uniform(.14, .30) if kind == 'shingle' else rnd.uniform(1., 2.4), l-x)
                if rnd.random() > bare:
                    a = p+u*x+v*(j*d/rows)
                    a, e = a+n*.05, a+u*(g-.01)+n*.05
                    t = tint if rnd.random() < .84 else pick('moss', 'timberb')
                    top = v*(d/rows*1.12)-n*.03
                    kk = rnd.uniform(.82, 1.08)
                    m.n += 1
                    m.face([a, e, e+top, a+top], n, 'wood', t, v, k=kk)
                    m.face([a-n*.03, e-n*.03, e, a], -v, 'wood', t, u, k=.7*kk)
                x += g


def gable_roof(m, x0, x1, y0, y1, eave, rise, tint='slate', kind='shingle', over=.45, bare=.03):
    """A roof with its ridge along x."""
    ym = (y0+y1)/2
    t = over*rise/((y1-y0)/2)
    z0, z1 = eave-t, eave+rise
    slope(m, (x0-over, y0-over, z0+.12), (x1+over, y0-over, z0+.12), (x1+over, ym, z1+.12), (x0-over, ym, z1+.12), tint, kind, bare=bare)
    slope(m, (x1+over, y1+over, z0+.12), (x0-over, y1+over, z0+.12), (x0-over, ym, z1+.12), (x1+over, ym, z1+.12), tint, kind, bare=bare)
    m.bar((x0-over, ym, z1+.17), (x1+over, ym, z1+.17), .24, .07, tint, 'worn', r=.02)
    for x in (x0-over, x1+over):                                                 # bargeboards
        for y in (y0-over, y1+over):
            m.bar((x, y, z0+.08), (x, ym, z1+.08), .04, .20, 'bone', 'wood', up=Z)


def shed_roof(m, x0, x1, y0, y1, zf, zb, tint='tin', kind='tin', over=.3, bare=.03):
    """A roof in one plane, zf high at the front (y0), zb at the back."""
    k = (zb-zf)/(y1-y0)
    slope(m, (x0-over, y0-over, zf-over*k+.12), (x1+over, y0-over, zf-over*k+.12), (x1+over, y1+over, zb+over*k+.12), (x0-over, y1+over, zb+over*k+.12), tint, kind, bare=bare)


def floor(m, x0, x1, y0, y1, z, tint=None, way='x', posts=True):
    """Boards on bearers."""
    m.solid('Deck', (x0, y0, z-.16), (x1, y1, z))
    a, c = (y0, y1) if way == 'x' else (x0, x1)
    n = round((c-a)/.18)
    for i in range(n):
        p, q = a+i*(c-a)/n+.004, a+(i+1)*(c-a)/n-.004
        if rnd.random() < .012:
            continue
        m.box((x0, p, z-.04), (x1, q, z), tint or pick(*WOODS), 'wood', .004) if way == 'x' else m.box((p, y0, z-.04), (q, y1, z), tint or pick(*WOODS), 'wood', .004)
    m.box((x0+.02, y0+.02, z-.17), (x1-.02, y1-.02, z-.045), 'timberb', 'wood', 0.)
    if posts and z > .3:
        for i in range(max(2, round((x1-x0)/2))+1):
            for y in (y0+.1, y1-.1):
                x = x0+.1+(x1-x0-.2)*i/max(2, round((x1-x0)/2))
                m.block('Rib', (x-.09, y-.09, -.3), (x+.09, y+.09, z-.16), 'timberb', 'wood', .01)


def steps(m, x, y, wide, z, way=-1):
    """A few steps up to z at y, coming from -y (way -1) or +y."""
    n, g = max(1, ceil(z/.2-.01)), .32                       # the game lets a player walk up 46 degrees
    m.solid('Stair', (x-wide/2, min(y, y+way*n*g), 0), (x+wide/2, max(y, y+way*n*g), z), 'PosY' if way < 0 else 'NegY', .2)
    for i in range(n):
        yy = y+way*(i+.5)*g
        m.box((x-wide/2, yy-.17, z-(i+1)*z/n-.0), (x+wide/2, yy+.17, z-(i+1)*z/n+.05), pick(*WOODS), 'wood', .01)
        for s in (-1, 1):
            m.box((x+s*wide/2-.03, yy-.15, -.02), (x+s*wide/2+.03, yy+.15, z-(i+1)*z/n), 'timberb', 'wood', 0.)


def hut(m, wide, deep, high=2.4, rise=1.2, z=.25, kind='log', roof=('slate', 'shingle'), tint=None, doorx=None, windows=((.75,),), porch=0., door_tint='forest', ajar=100, bare=.03, inside='ply', back=False):
    """A one-room hut, ridge along x, its door in the front, `doorx` from the front's middle.
    `windows`: metres along each wall from its left end as seen from outside (front, right, back, left)."""
    x0, x1, y0, y1 = -wide/2, wide/2, -deep/2, deep/2
    floor(m, x0, x1, y0, y1, z)
    m.box((x0-.02, y0-.02, -.3), (x1+.02, y1+.02, z-.05), 'stoneb', 'worn', .03)
    doorx = wide/2+(wide*.3 if doorx is None else doorx)                       # along the wall, as the windows are
    ws = list(windows)+[()]*(4-len(windows))
    corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    ends = [corners[i:]+corners[:i] for i in range(4)]
    for i in range(4):
        a, c = ends[i][0], ends[i][1]
        l = hypot(c[0]-a[0], c[1]-a[1])
        hs = [(x-.45, x+.45, z+.95, z+1.85) for x in ws[i]]
        if i == 0:
            hs.append((doorx-.6, doorx+.6, z-.01, z+2.1))
        if back and i == 2:
            hs.append((l/2-.6, l/2+.6, z-.01, z+2.1))
        g = (lambda s, l=l: z+high+rise*(1-abs(s/l*2-1))) if i in (1, 3) else None
        wall(m, a, c, (z, z+high), hs, kind, tint, inside=inside, gable=g)
        for x in ws[i]:
            window(m, a, c, x, z+.95, z+1.85, .9)
        if i == 0:
            door(m, a, c, doorx, tint=door_tint, ajar=ajar, z=z, wide=1.0)
    if kind != 'log':
        for x, y in corners:
            m.box((x-.09, y-.09, z-.1), (x+.09, y+.09, z+high), 'bone', 'wood', .01)
    gable_roof(m, x0, x1, y0, y1, z+high, rise, *roof, bare=bare)
    if porch:
        floor(m, x0, x1, y0-porch, y0, z)
        for i in range(3):
            m.bar((x0+.1+(wide-.2)*i/2, y0-porch+.1, z), (x0+.1+(wide-.2)*i/2, y0-porch+.1, z+2.15), .12, .12, 'timberb', 'wood')
            m.solid('Rib', (x0+.03+(wide-.2)*i/2, y0-porch+.03, z), (x0+.17+(wide-.2)*i/2, y0-porch+.17, z+2.15))
        shed_roof(m, x0+.1, x1-.1, y0-porch, y0, z+2.1, z+high-.05, *roof, over=.12, bare=bare)
        steps(m, x0+doorx, y0-porch, 1.4, z)
    else:
        steps(m, x0+doorx, y0, 1.3, z)


# ------------------------------------------------------------------------------------------------ things in and round them
def stove(m, x, y, z=0., top=3.6, yaw=0):
    with m.at((x, y, z), yaw):
        m.block('Machinery', (-.3, -.25, .14), (.3, .25, .78), 'char', 'metal', .03)
        for s in (-1, 1):
            for t in (-1, 1):
                m.bar((s*.24, t*.2, 0), (s*.24, t*.2, .15), .05, .05, 'char', 'metal')
        m.box((-.18, -.275, .28), (.18, -.25, .58), 'iron', 'metal', .02)
        m.bar((.10, -.30, .40), (.16, -.30, .40), .03, .03, 'steel', 'metal')
        m.tube((0, .1, .78), (0, .1, top-z), .07, 'char', 'metal', 10)
        m.lathe((-.12, -.05, .78), [(0, .11), (.12, .13), (.15, .07), (.17, .02)], 'coral', 'worn', 12)


def bunk(m, x, y, z=0., yaw=0., two=True, sheet='cloth2'):
    """Rough bunks, one over the other."""
    with m.at((x, y, z), yaw):
        for i in range(2 if two else 1):
            zz = .42+i*1.05
            m.solid('Machinery', (-1., -.42, zz-.12), (1., .42, zz+.18))
            m.box((-1., -.42, zz-.10), (1., .42, zz), 'timber', 'wood', .01)
            m.box((-.95, -.38, zz), (.95, .38, zz+.14), 'canvas', 'soft', .05)
            m.box((-.4, -.41, zz+.05), (.96, .41, zz+.19), sheet if i == 0 else pick('cloth1', 'cloth4', 'olive'), 'soft', .05)
            m.box((-.9, -.25, zz+.13), (-.55, .25, zz+.24), 'cream2', 'soft', .04)
        for s in (-1, 1):
            for t in (-1, 1):
                m.bar((s*.98, t*.4, 0), (s*.98, t*.4, 1.95 if two else .7), .08, .08, 'timberb', 'wood')


def table(m, x, y, yaw=0., l=1.4, z=0., bench=True):
    with m.at((x, y, z), yaw):
        m.solid('Machinery', (-l/2, -.38, 0), (l/2, .38, .76))
        for i in range(4):
            m.box((-l/2, -.38+i*.19+.004, .72), (l/2, -.38+(i+1)*.19-.004, .76), pick(*WOODS), 'wood', .005)
        for s in (-1, 1):
            m.bar((s*(l/2-.2), -.34, 0), (s*(l/2-.2), .1, .72), .08, .05, 'timberb', 'wood')
            m.bar((s*(l/2-.2), .34, 0), (s*(l/2-.2), -.1, .72), .08, .05, 'timberb', 'wood')
            if bench:
                m.block('Machinery', (-l/2+.05, s*.72-.14, .38), (l/2-.05, s*.72+.14, .44), pick(*WOODS), 'wood', .01)
                for e in (-1, 1):
                    m.bar((e*(l/2-.25), s*.72, 0), (e*(l/2-.25), s*.72, .4), .06, .22, 'timberb', 'wood')


def footlocker(m, x, y, z=0., yaw=0., tint='olive', kind='case'):
    """Where a room keeps its things: a mechanic's trolley for tools, a chest of drawers for anything else."""
    with m.at((x, y, z), yaw):
        if kind == 'toolbox':
            return trolley(m)
        m.solid('Machinery', (-.45, -.24, 0), (.45, .24, .84))
        for s in (-1, 1):
            for q in (-.19, .19):
                m.bar((s*.40, q, 0), (s*.40, q, .14), .06, .06, 'timberb', 'wood')
        m.box((-.45, -.22, .12), (.45, .24, .80), tint, 'worn', .012), m.box((-.48, -.26, .80), (.48, .25, .84), pick('timber', 'timberc'), 'wood', .01)
        out = rnd.randrange(3)
        for i in range(3):
            lo, d = .15+i*.215, .14 if i == out else 0
            m.box((-.41, -.245-d, lo), (.41, -.22, lo+.20), tint, 'worn', .012), m.box((-.37, -.249-d, lo+.03), (.37, -.243-d, lo+.17), 'timberb', 'worn', 0.)
            for s in (-.2, .2):
                m.ball((s, -.262-d, lo+.10), .018, 'brass', 'metal', 8)
            if d:
                m.box((-.37, -.24-d, lo+.12), (.37, -.22, lo+.18), pick('cloth1', 'cloth2', 'white'), 'soft', .02)
        m.lathe((-.28, .06, .84), [(0, .05), (.02, .05), (.03, .015), (.16, .015), (.17, .09, 'cream2'), (.30, .06, 'cream2')], 'brass', 'metal', 12) if rnd.random() < .5 else m.box((.12, -.02, .84), (.36, .14, .90), pick('red', 'teal', 'amber'), 'soft', .008)
        m.holds('drawers', (0, -.25, .45))


def tyre(m, x, y, z, r=.48, wide=.28, axis=Y, hub_tint='bone', n=18):
    ax = V(axis)
    o = V((x, y, z))-ax*wide/2
    m.lathe(o, [(0, r*.62), (.0, r*.9), (.05, r), (wide-.05, r), (wide, r*.9), (wide, r*.62)], 'rubber', 'soft', n, ax)
    for s in (0, 1):
        q = o+ax*(wide if s else 0)
        out = ax if s else -ax
        m.lathe(q, [(-.06, r*.62, 'kick'), (-.05, r*.5), (.02, r*.28), (.05, r*.24), (.05, 0)], hub_tint, 'worn', n, out)
        for i in range(6):
            a = i*pi/3
            e = out.orthogonal().normalized()
            f = out.cross(e)
            p = q+(e*cos(a)+f*sin(a))*r*.38
            m.tube(p, p+out*.04, .025, 'steel', 'metal', 6)


def extrude(m, pts, y0, y1, tint, mat='worn', ch=.03, k=1.):
    """A body from its side's outline (x, z), counter-clockwise, y0 to y1, its long edges rolled off."""
    n = len(pts)
    c = V((sum(p[0] for p in pts)/n, 0, sum(p[1] for p in pts)/n))
    ins = []
    for p in pts:
        d = V((p[0], 0, p[1]))-c
        ins.append(c+d*(1-ch/max(d.length, .1)))
    for y, o, ys in ((y0, -Y, 1), (y1, Y, -1)):
        m.face([(q.x, y, q.z) for q in ins], o, mat, tint, X, k=k)
        for i in range(n):
            j = (i+1) % n
            a, e = pts[i], pts[j]
            mid = V(((a[0]+e[0])/2, 0, (a[1]+e[1])/2))-c
            m.face([(a[0], y+ys*ch, a[1]), (e[0], y+ys*ch, e[1]), (ins[j].x, y, ins[j].z), (ins[i].x, y, ins[i].z)], mid.normalized()+o, mat, tint, X, k=k)
    for i in range(n):
        j = (i+1) % n
        a, e = pts[i], pts[j]
        out = V((e[1]-a[1], 0, -(e[0]-a[0])))
        if out.dot(V(((a[0]+e[0])/2, 0, (a[1]+e[1])/2))-c) < 0:
            out = -out
        m.face([(a[0], y0+ch, a[1]), (e[0], y0+ch, e[1]), (e[0], y1-ch, e[1]), (a[0], y1-ch, a[1])], out, mat, tint, Y, k=k)


def cab(m, x, wide=2.3, tint='orange', base=.75, lights=False, open_=False, glass=True):
    """A lorry's cab: its nose at x + 2.1 looking +x, its floor at `base`."""
    y = wide/2
    out = [(x, base), (x+1.95, base), (x+2.1, base+.12), (x+2.1, base+.85), (x+1.72, base+1.85), (x+1.5, base+1.98), (x+.05, base+1.98), (x, base+1.9)]
    extrude(m, out, -y, y, tint, 'worn', .06)
    m.solid('Machinery', (x, -y, base-.35), (x+2.1, y, base+1.0))
    m.solid('Machinery', (x, -y, base+1.0), (x+1.75, y, base+1.98))
    n = V((1., 0, .38)).normalized()
    q = [V((x+2.085, s*(y-.12), base+.93)) for s in (-1, 1)]+[V((x+1.755, s*(y-.18), base+1.80)) for s in (1, -1)]
    if glass:
        m.face([p+n*.012 for p in q], n, 'water', (.06, .09, .12), Y)
    else:
        m.face([p+n*.012 for p in q], n, 'paint', 'black', Y)
    m.bar(q[0]+n*.02, q[1]+n*.02, .06, .04, 'kick', 'worn', up=n)
    for s in (-1, 1):
        o = Y*s
        e = [(x+.35, s*(y+.012), base+.95), (x+1.55, s*(y+.012), base+.95), (x+1.40, s*(y+.012), base+1.72), (x+.35, s*(y+.012), base+1.72)]
        m.face(e, o, 'water' if glass else 'paint', (.06, .09, .12) if glass else 'black', X)
        for a, c in zip(e, e[1:]+e[:1]):
            m.bar(a, c, .05, .03, 'kick', 'worn', up=o)
        if open_ and s < 0:
            with m.at((x+1.6, s*y, base), 0-60*s*-1):
                m.box((-1.25, -.05, .05), (0, .03, .9), tint, 'worn', .02)
                m.solid('Machinery', (-1.25, -.05, .05), (0, .03, 1.7))
                for a, c in (((-1.25, -.01, .9), (-1.2, -.01, 1.7)), ((-1.2, -.01, 1.7), (-.2, -.01, 1.7)), ((-.2, -.01, 1.7), (0, -.01, .9))):
                    m.bar(a, c, .05, .05, tint, 'worn')
        else:
            for a, c in (((x+.28, base+.05), (x+.28, base+1.78)), ((x+1.62, base+.05), (x+1.62, base+.95)), ((x+.28, base+.05), (x+1.62, base+.05))):
                m.bar((a[0], s*(y+.004), a[1]), (c[0], s*(y+.004), c[1]), .02, .012, 'kick', 'paint', up=o)
        m.bar((x+.42, s*(y+.03), base+.72), (x+.60, s*(y+.03), base+.72), .04, .04, 'chrome', 'metal', up=o)
        m.bar((x+1.72, s*(y+.02), base+1.35), (x+1.85, s*(y+.28), base+1.40), .03, .03, 'kick', 'metal')
        m.box((x+1.80, s*(y+.28)-.10, base+1.10), (x+1.90, s*(y+.28)+.10, base+1.62), 'kick', 'worn', .02)
        m.box((x+.35, s*(y-.05)-.12, base-.38), (x+1.0, s*(y-.05)+.12, base-.30), 'kick', 'metal', .01)
        m.box((x+2.06, s*(y-.36)-.20, base+.28), (x+2.13, s*(y-.36)+.20, base+.52), 'kick', 'worn', .02)
        m.lathe((x+2.12, s*(y-.36), base+.40), [(0, .10), (.02, .09), (.03, 0)], (1., .95, .82) if lights else 'reflect', 'glow' if lights else 'glass', 12, X)
    for i in range(5):
        m.box((x+2.09, -y+.72, base+.20+i*.10), (x+2.13, y-.72, base+.25+i*.10), 'kick', 'worn', .006)
    m.block('Machinery', (x+1.95, -y-.03, base-.35), (x+2.28, y+.03, base+.08), 'kick', 'worn', .04)
    m.box((x+.3, -y+.2, base+1.98), (x+1.3, y-.2, base+2.05), 'kick', 'worn', .02)


def frame(m, x0, x1, axles, z=.62, r=.48, wide=2.3, gone=(), hub_tint='bone'):
    """A chassis on its wheels."""
    for s in (-1, 1):
        m.bar((x0, s*.42, z), (x1, s*.42, z), .10, .22, 'kick', 'metal')
    for i, x in enumerate(axles):
        m.bar((x, -wide/2+.2, r), (x, wide/2-.2, r), .14, .14, 'kick', 'metal')
        for j, s in enumerate((-1, 1)):
            if (i, j) in gone:
                m.tube((x, s*(wide/2-.24), r), (x, s*(wide/2-.12), r), .20, 'rust', 'metal', 12)
                m.block('Machinery', (x-.2, s*(wide/2-.3)-.2, 0), (x+.2, s*(wide/2-.3)+.2, r-.08), 'timber', 'wood', .01)
                continue
            tyre(m, x, s*(wide/2-.17), r, r, .30, hub_tint=hub_tint)
        m.solid('Machinery', (x-r*.8, -wide/2, 0), (x+r*.8, wide/2, z+.1))


def lorry(m, bed='flat', tint='orange', long=4.6, gone=(), open_=False, lights=False, load=None):
    """A lorry seven metres long, its nose toward +x. bed: flat, box, tank, tip."""
    x0 = -long/2-1.05
    x1 = x0+long
    frame(m, x0+.1, x1+2.0, [x0+.95, x0+2.1, x1+1.35] if long > 4 else [x0+1.1, x1+1.35], gone=gone)
    cab(m, x1+.12, tint=tint, open_=open_, lights=lights)
    z = .82
    m.solid('Machinery', (x0, -1.15, z-.2), (x1, 1.15, z+.08))
    if bed == 'tank':
        m.lathe((x0, 0, 1.75), [(0, 0), (.02, .5), (.10, .90), (.22, 1.02), (long*.33, 1.02), (long*.335, 1.05, 'plumb'), (long*.345, 1.05, 'plumb'), (long*.35, 1.02), (long*.66, 1.02), (long*.665, 1.05, 'plumb'), (long*.675, 1.05, 'plumb'), (long*.68, 1.02), (long-.22, 1.02), (long-.10, .90), (long-.02, .5), (long, 0)], 'bone', 'worn', 24, X)
        m.solid('Machinery', (x0, -.95, .9), (x1, .95, 2.55))
        m.box((x0+.3, -.25, 2.74), (x1-.3, .25, 2.80), 'steel', 'metal', .01)
        for x in (x0+1., x1-1.):
            m.lathe((x, 0, 2.76), [(0, .26), (.12, .26), (.16, .20), (.17, 0)], 'orange', 'worn', 14)
        m.box((x0+.02, -1.05, .75), (x0+.55, 1.05, .92), 'kick', 'worn', .02)
        for i in range(5):
            m.bar((x0-.02, .55, .9+i*.38), (x0-.02, .95, .9+i*.38), .03, .03, 'steel', 'metal')
        for y in (.55, .95):
            m.bar((x0-.02, y, .8), (x0-.02, y, 2.8), .03, .03, 'steel', 'metal')
    else:
        for i in range(round(long/.24)):
            m.box((x0+i*.24+.004, -1.15, z), (x0+(i+1)*.24-.004, 1.15, z+.07), pick(*WOODS), 'wood', .006)
        for s in (-1, 1):
            m.bar((x0, s*1.15, z), (x1, s*1.15, z), .07, .16, tint, 'worn')
        m.box((x1-.06, -1.15, z), (x1+.02, 1.15, z+1.35 if bed != 'box' else z+.2), tint, 'worn', .02)
        m.solid('Machinery', (x1-.06, -1.15, z), (x1+.02, 1.15, z+1.35))
        if bed == 'tip':
            for s in (-1, 1):
                m.block('Machinery', (x0, s*1.15-.05, z+.07), (x1, s*1.15+.05, z+.75), tint, 'worn', .02)
                for i in range(5):
                    m.box((x0+.3+i*(long-.6)/4-.04, s*1.21-.03, z), (x0+.3+i*(long-.6)/4+.04, s*1.21+.03, z+.76), 'kick', 'worn', .01)
        if bed == 'box':
            for s in (-1, 1):
                m.solid('Bulkhead', (x0, s*1.15-.05, z), (x1, s*1.15+.05, z+2.1))
                m.box((x0, s*1.15-.04, z), (x1, s*1.15+.04, z+2.1), 'bone', 'worn', .01)
                for i in range(7):
                    m.bar((x0+.05+i*(long-.1)/6, s*1.20, z), (x0+.05+i*(long-.1)/6, s*1.20, z+2.1), .06, .03, 'plumb', 'worn', up=Y)
            m.solid('Bulkhead', (x1-.08, -1.15, z), (x1, 1.15, z+2.1))
            m.box((x1-.08, -1.15, z), (x1, 1.15, z+2.1), 'bone', 'worn', .01)
            m.block('Hull', (x0, -1.2, z+2.1), (x1, 1.2, z+2.18), 'bone', 'worn', .02)
            for s, a in ((-1, 105), (1, -80)):                                    # its back doors, open
                with m.at((x0, s*1.15, z), a):
                    m.block('Bulkhead', (-.04, min(0, -s*1.12), .03), (.02, max(0, -s*1.12), 2.07), 'bone', 'worn', .01)
    for s in (-1, 1):
        for x in (x0+.95, x0+2.1) if long > 4 else (x0+1.1,):
            m.box((x-.52, s*1.0-.17, 1.0-.24), (x+.52, s*1.0+.17, 1.0-.19), 'kick', 'worn', .02)
        m.box((x0-.04, s*.85-.14, .62), (x0+.02, s*.85+.14, .74), 'red', 'glass', .01)


def van(m, tint='bone', stripe='orange', gone=(), side_open=True, lights=False):
    """A van five metres long, nose +x, its side door slid back on -y: you can climb in."""
    y = 1.0
    low = [(-2.5, .42), (2.35, .42), (2.5, .55), (2.5, .95), (1.75, 1.18), (-2.5, 1.18)]
    frame(m, -2.3, 2.2, [-1.55, 1.55], z=.45, r=.38, wide=2.0, gone=gone)
    m.solid('Deck', (-2.45, -y, .30), (.9, y, .52))
    m.box((-2.45, -y, .42), (.9, y, .52), 'kick', 'worn', .01)
    m.solid('Machinery', (.9, -y, .3), (2.5, y, 1.15)), m.solid('Machinery', (.9, -y, 1.15), (1.6, y, 2.1))
    extrude(m, [(.9, .42), (2.35, .42), (2.5, .55), (2.5, .92), (1.78, 1.18), (1.22, 2.05), (.9, 2.12)], -y, y, tint, 'worn', .05)
    n = V((.87, 0, .56)).normalized()
    m.face([V(p)+n*.014 for p in ((1.76, -y+.12, 1.22), (1.76, y-.12, 1.22), (1.27, y-.18, 1.98), (1.27, -y+.18, 1.98))], n, 'water', (.06, .09, .12), Y)
    for s in (-1, 1):
        gap = side_open and s < 0
        for x0, x1 in ([(-2.5, -.95), (.55, .92)] if gap else [(-2.5, .92)]):
            m.solid('Bulkhead', (x0, s*y-.04, .42), (x1, s*y+.04, 2.12))
            m.box((x0, s*y-.035, .42), (x1, s*y+.035, 2.12), tint, 'worn', .02)
            m.box((x0, s*(y+.036)-.006, .98), (x1, s*(y+.036)+.006, 1.20), stripe, 'worn', 0.)
        if gap:
            m.box((-2.42, s*(y+.09)-.03, .45), (-.92, s*(y+.09)+.03, 2.08), tint, 'worn', .03)
            m.box((-2.40, s*(y+.13)-.006, .98), (-.94, s*(y+.13)+.006, 1.20), stripe, 'worn', 0.)
        m.face([(1.0, s*(y+.01), 1.2), (1.62, s*(y+.01), 1.2), (1.22, s*(y+.01), 1.92), (1.0, s*(y+.01), 1.92)], Y*s, 'water', (.06, .09, .12), X)
        m.box((1.62, s*(y+.16)-.08, 1.20), (1.72, s*(y+.16)+.08, 1.44), 'kick', 'worn', .02)
        m.box((2.47, s*.72-.2, .68), (2.53, s*.72+.2, .84), (1., .95, .82) if lights else 'reflect', 'glow' if lights else 'glass', .01)
        m.box((-2.54, s*.88-.07, .8), (-2.48, s*.88+.07, 1.2), 'red', 'glass', .01)
    m.solid('Hull', (-2.5, -y, 2.08), (1.2, y, 2.18))
    m.box((-2.5, -y, 2.10), (1.24, y, 2.18), tint, 'worn', .03)
    m.box((-2.5, -y, .42), (-2.44, y, .75), tint, 'worn', .02)
    for s in (-1, 1):                                                            # rear doors
        with m.at((-2.48, s*y, .5), -s*100 if s < 0 else -100+5):
            m.block('Bulkhead', (-.03, min(0, s*-.96), 0), (.03, max(0, s*-.96), 1.6), tint, 'worn', .02)
    m.block('Machinery', (2.42, -y-.02, .32), (2.62, y+.02, .55), 'kick', 'worn', .03)


def canister(m, x, y, z=0., tint='red'):
    m.solid('Machinery', (x-.16, y-.09, z), (x+.16, y+.09, z+.44))
    m.box((x-.16, y-.09, z), (x+.16, y+.09, z+.42), tint, 'worn', .03)
    m.bar((x-.09, y, z+.46), (x+.09, y, z+.46), .03, .03, tint, 'worn')


def cans(m, x, y, n, r):
    for _ in range(n):
        a, d = rnd.random()*6.3, r*rnd.random()**.5
        with m.at((x+cos(a)*d, y+sin(a)*d, .045), rnd.uniform(0, 360)):
            m.tube((-.06, 0, 0), (.06, 0, 0), .042, pick('steel', 'cream2', 'orange', 'teal', 'coral', 'rust'), 'worn', 8)


def pallet(m, x, y, z=0., yaw=0.):
    with m.at((x, y, z), yaw):
        m.solid('Machinery', (-.6, -.4, 0), (.6, .4, .15))
        for i in range(3):
            m.box((-.6, -.4+i*.35, .02), (.6, -.3+i*.35, .11), 'timberb', 'wood', .004)
        for i in range(7):
            m.box((-.6+i*.18, -.4, .11), (-.49+i*.18, .4, .145), pick(*WOODS), 'wood', .004)


def planks(m, x, y, yaw=0., l=3.2, rows=4, high=5, z=0.):
    """Sawn boards, stacked on bearers."""
    with m.at((x, y, z), yaw):
        m.solid('Machinery', (-l/2, -rows*.12, 0), (l/2, rows*.12, .1+high*.1))
        for s in (-.35, .35):
            m.box((s*l-.05, -rows*.12, 0), (s*l+.05, rows*.12, .1), 'timberb', 'wood', .005)
        for j in range(high):
            for i in range(rows):
                d = rnd.uniform(-.06, .06)
                m.box((-l/2+d, -rows*.12+i*.24+.005, .1+j*.1), (l/2+d, -rows*.12+(i+1)*.24-.005, .19+j*.1), pick('pale', 'timberc', 'card', 'pale'), 'wood', .005)


def timber(m, x, y, yaw=0., l=4.6, rows=4, r=.20, tint='brown'):
    """Felled trunks in a pile, held by stakes."""
    with m.at((x, y, 0), yaw):
        for j in range(rows):
            for i in range(rows+2-j):
                yy, zz = (i-(rows+1-j)/2)*2*r, r+j*r*1.74
                rr, d = r*rnd.uniform(.86, 1.02), rnd.uniform(-.25, .25)
                m.tube((-l/2+d, yy, zz), (l/2+d, yy, zz), rr, pick('brown', 'timberb', tint), 'wood', 10, ends=False)
                for s in (-1, 1):
                    m.lathe((s*l/2+d, yy, zz), [(0, rr), (.004, rr*.55, 'card'), (.006, 0, 'pale')], 'pale', 'wood', 10, X*s)
            half = (rows+2-j)*r
            m.solid('Machinery', (-l/2, -half, j*r*1.74), (l/2, half, (j+1)*r*1.74+(.1 if j == rows-1 else 0)))
        for s in (-1, 1):
            for e in (-.32, .32):
                m.bar((e*l, s*(rows+2)*r+s*.06, 0), (e*l, s*(rows+2)*r*.94+s*.1, 1.5), .09, .09, 'timberb', 'wood')


def tarp(m, pts, tint='tarp', sag=.25, n=5):
    """A cloth between four corners, sagging."""
    p, q, r, s = map(V, pts)
    at = lambda i, j: p.lerp(q, i/n).lerp(s.lerp(r, i/n), j/n)-Z*sag*sin(pi*i/n)*sin(pi*j/n)
    for i in range(n):
        for j in range(n):
            c = [at(i, j), at(i+1, j), at(i+1, j+1), at(i, j+1)]
            o = (c[1]-c[0]).cross(c[3]-c[0]).normalized()
            for g in (1, -1):
                m.face([x+o*g*.006 for x in c], o*g, 'soft', tint, X, k=(1. if (o*g).z > 0 else .6)*(.9+.12*nz(i*.6, j*.6, p.x)))


def tent(m, x, y, yaw=0., tint='orange', l=2.6, wide=2.0, high=1.5, torn=False):
    """A ridge tent, its front open: mats and a bag inside."""
    with m.at((x, y, 0), yaw):
        for s in (-1, 1):
            tarp(m, ((-l/2, s*wide/2, .03), (l/2, s*wide/2, .03), (l/2, 0, high), (-l/2, 0, high-.04)), tint, -.08 if not torn else .2, 4)
            for i in range(3):
                m.solid('Hull', (-l/2, min(s*wide/2*(1-i/3), s*wide/2*(1-(i+1)/3)), high*i/3), (l/2, max(s*wide/2*(1-i/3), s*wide/2*(1-(i+1)/3)), high*(i+1)/3+.05))
            for e in (-1, 1):
                m.bar((e*l/2, 0, high), (e*(l/2+.9), 0, 0), .012, .012, 'cream2', 'soft')
                m.bar((e*l/2, s*wide/2, .05), (e*(l/2+.1), s*(wide/2+.5), 0), .012, .012, 'cream2', 'soft')
        m.face([(l/2-.02, -wide/2, .02), (l/2-.02, wide/2, .02), (l/2-.02, 0, high)], X, 'soft', tint, Y, k=.8)
        m.face([(l/2-.03, -wide/2, .02), (l/2-.03, wide/2, .02), (l/2-.03, 0, high)], -X, 'soft', tint, Y, k=.55)
        for s in (-1, 1):                                                        # the flaps, tied back
            m.face([(-l/2, s*wide/2, .02), (-l/2-.35, s*(wide/2+.05), .02), (-l/2, s*.05, high)], -X, 'soft', tint, Y, k=.9)
            m.face([(-l/2, s*wide/2, .02), (-l/2-.35, s*(wide/2+.05), .02), (-l/2, s*.05, high)], X, 'soft', tint, Y, k=.6)
        m.box((-l/2+.1, -.8, .01), (l/2-.1, .8, .05), 'canvas', 'soft', .01)
        m.box((-.9, .12, .05), (.95, .72, .22), pick('cloth2', 'cloth1', 'forest'), 'soft', .07)
        m.loose((.5, -.4, .08))


def fire(m, x, y, lit=False, r=.55):
    for i in range(11):
        a = i*2*pi/11
        with m.at((x+cos(a)*r, y+sin(a)*r, .07), rnd.uniform(0, 180)):
            m.box((-.13, -.1, -.1), (.13, .1, .1), pick('stonea', 'stoneb'), 'worn', .04)
    m.splat((x, y, .006), X, Y, r*.95, 'ash', 'paint', 15, x, jag=.25)
    for i in range(5):
        a = i*1.3
        m.tube((x+cos(a)*.4, y+sin(a)*.4, .05), (x-cos(a)*.1, y-sin(a)*.1, .22), .05, 'ash' if not lit else 'brown', 'wood', 7)
    if lit:
        for i in range(5):
            a = i*1.26
            m.tube((x+cos(a)*.13, y+sin(a)*.13, .06), (x, y, rnd.uniform(.3, .55)), .08, (1., .48, .14), 'glow', 6, r1=.01)
        m.light((x, y, .8), 'fire', 11.)


def fence(m, pts, kind='rail', high=1.15, gaps=()):
    """Posts every two metres or so: rails, wire, or deer mesh. Some of it is down."""
    k = 0
    for a, c in zip(pts, pts[1:]):
        a, c = V((*a, 0)), V((*c, 0))
        n = max(1, round((c-a).length/2.1))
        u = (c-a).normalized()
        s = V((-u.y, u.x, 0))
        for i in range(n):
            p, q = a.lerp(c, i/n), a.lerp(c, (i+1)/n)
            k += 1
            m.bar(p-Z*.2, p+Z*high+s*rnd.uniform(-.06, .06), .10, .10, 'timberb' if kind != 'mesh' else 'silver', 'wood')
            if k in gaps:
                m.bar(p+s*.3+Z*.06, q+s*.9+Z*.06, .11, .05, 'timberb', 'wood', up=s)
                continue
            l = (q-p).length
            m.solid_in('Rail', (-l/2, -.05, 0), (l/2, .05, high), (p+q)/2, u, s)
            if kind == 'rail':
                for z in (.45, .95):
                    m.bar(p+Z*(z+rnd.uniform(-.04, .04)), q+Z*(z+rnd.uniform(-.04, .04)), .12, .05, pick(*WOODS), 'wood', up=s)
            else:
                rows = [high*(j+.5)/(9 if kind == 'mesh' else 4) for j in range(9 if kind == 'mesh' else 4)]
                for z in rows:
                    m.bar(p+Z*z, q+Z*z, .012, .012, 'steel', 'metal', ends=False)
                if kind == 'mesh':
                    for j in range(1, 8):
                        m.bar(p.lerp(q, j/8), p.lerp(q, j/8)+Z*high, .008, .008, 'steel', 'metal', ends=False)
        m.bar(c-Z*.2, c+Z*high, .10, .10, 'timberb' if kind != 'mesh' else 'silver', 'wood')


def mast(m, x, y, high, wide=.9, tint='tin', lamp=False, legs=3, solid=True):
    """A lattice mast."""
    at = lambda i, z: V((x+cos(i*2*pi/legs+.5)*wide/2*(1-.5*z/high), y+sin(i*2*pi/legs+.5)*wide/2*(1-.5*z/high), z))
    n = round(high/1.1)
    for i in range(legs):
        m.bar(at(i, 0), at(i, high), .07, .07, tint, 'metal')
        for j in range(n):
            z0, z1 = j*high/n, (j+1)*high/n
            m.bar(at(i, z0), at(i+1, z1), .035, .035, tint, 'metal', ends=False)
            m.bar(at(i, z1), at(i+1, z1), .035, .035, tint, 'metal', ends=False)
    m.box((x-wide*.7, y-wide*.7, -.3), (x+wide*.7, y+wide*.7, .15), 'concrete', 'worn', .02)
    if solid:
        m.solid('Rib', (x-wide*.42, y-wide*.42, 0), (x+wide*.42, y+wide*.42, high))
    if lamp:
        m.ball((x, y, high+.12), .10, (1., .22, .10), 'glow', 10)
        m.light((x, y, high+.3), 'alarm', 9.)


def pole(m, x, y, high=7., arm=True, lean=0.):
    p, q = V((x, y, -.3)), V((x+lean*high, y, high))
    m.tube(p, q, .14, 'timberb', 'wood', 9, r1=.10)
    m.solid('Rib', (x-.14, y-.14, 0), (x+.14, y+.14, min(high, 3.)))
    if arm:
        c = p.lerp(q, .93)
        m.bar(c-Y*.8, c+Y*.8, .10, .12, 'timberb', 'wood')
        for s in (-.7, 0, .7):
            m.lathe(c+Y*s+Z*.06, [(0, .05), (.05, .07), (.09, .04), (.13, .06), (.17, .02)], 'bone', 'worn', 9)
    return p.lerp(q, .93)+Z*.2


def rocks(m, x, y, n, r, big=.5, solid=True):
    for _ in range(n):
        a, d, s = rnd.random()*6.3, r*rnd.random()**.6, rnd.uniform(.25, 1.)*big
        px, py = x+cos(a)*d, y+sin(a)*d
        with m.at((px, py, s*.32), rnd.uniform(0, 360), rnd.uniform(-15, 15), rnd.uniform(-15, 15)):
            m.box((-s, -s*.75, -s*.6), (s, s*.75, s*.55), pick('stonea', 'stoneb', 'stonec'), 'worn', s*.35)
            if solid and s > .3:
                m.solid('Machinery', (-s*.9, -s*.68, -s*.6), (s*.9, s*.68, s*.5))


def trodden(m, x, y, r, tint='earth', n=9):
    """Bare earth where people walk."""
    for i in range(n):
        a, d = rnd.random()*6.3, r*rnd.random()**.5
        m.splat((x+cos(a)*d, y+sin(a)*d, .010+i*.0016), X, Y, rnd.uniform(.4, .75)*r, pick(tint, 'earthb', tint), 'paint', 23, rnd.random()*9, k=rnd.uniform(.85, 1.05), stretch=rnd.uniform(.5, .95), jag=.35)


def ruts(m, x0, x1, y, wide=1.7, tint='earthb'):
    """Two wheel tracks along x."""
    for s in (-1, 1):
        x = x0
        while x < x1:
            m.splat((x, y+s*wide/2+rnd.uniform(-.06, .06), .02+rnd.random()*.004), X, Y, rnd.uniform(.5, .9), tint, 'paint', 15, x, k=rnd.uniform(.75, .95), stretch=.32, jag=.3)
            x += .8


def board(m, x, y, name, wide=1.6, high=.5, z=1.5, yaw=0., posts=2):
    """A sign on posts: `name` is its print."""
    with m.at((x, y, 0), yaw):
        for s in ((-1, 1) if posts == 2 else (0,)):
            m.bar((s*wide*.36, .05, -.2), (s*wide*.36, .05, z+high*.6), .10, .10, 'timberb', 'wood')
            m.solid('Rib', (s*wide*.36-.05, 0, 0), (s*wide*.36+.05, .1, z+high*.6))
        m.box((-wide/2-.04, -.04, z-high/2-.04), (wide/2+.04, .02, z+high/2+.04), 'timberb', 'wood', .01)
        m.print(name, (0, -.045, z), X, Z, wide)


def lifeboat(m, open_=False, tint='orange'):
    """One of her lifeboats: a stubby hull seven metres long, nose +x, ports, thrusters aft, a hatch each side."""
    rows = [(-3.4, .75), (-3.2, 1.05), (-2.4, 1.32), (-.8, 1.42), (1.0, 1.36), (2.3, 1.08), (3.1, .62), (3.5, .12)]
    n = 20
    at = lambda i, r, x: V((x, r*cos(2*pi*i/n)*1.05, 1.32+r*sin(2*pi*i/n)*.92))
    hatch = lambda i, j: open_ and j in (2, 3) and i in (n-4+1, n-4+2, n-4+3, n-4, 9, 10, 11) and i in (9, 10, 11)
    for j, ((x0, r0), (x1, r1)) in enumerate(zip(rows, rows[1:])):
        for i in range(n):
            if hatch(i, j):
                continue
            q = [at(i, r0, x0), at(i, r1, x1), at(i+1, r1, x1), at(i+1, r0, x0)]
            mid = sum(q, V((0, 0, 0)))/4
            o = mid-V((mid.x, 0, 1.32))
            t = tint if i in (0, 1, 9, 8, 10, 19) or j > 5 else 'bone' if (i+j) % 7 else 'cream2'
            m.n += 1
            m.face(q, o, 'worn', t, X, k=(.55 if i > 11 else 1.)*(.92+.12*nz(i*.5, j*.8, 1)))
            if open_:
                m.face([p-o.normalized()*.10 for p in q], -o, 'worn', 'cream2', X, k=.6)
    if open_:
        m.solid('Deck', (-3.0, -.85, .3), (2.2, .85, .55))
        m.box((-3.0, -.85, .45), (2.2, .85, .55), 'kick', 'worn', .01)
        m.solid('Hull', (-3.2, 1.0, .3), (2.2, 1.45, 2.2))
        m.solid('Hull', (-3.2, -1.45, .3), (-2.4, -1.0, 2.2)), m.solid('Hull', (1.0, -1.45, .3), (2.2, -1.0, 2.2))
        m.solid('Hull', (-3.2, -1.1, 2.3), (2.4, 1.1, 2.6)), m.solid('Hull', (2.2, -1.1, .4), (3.4, 1.1, 2.0)), m.solid('Hull', (-3.4, -1.0, .4), (-3.1, 1.0, 2.3))
        for i in range(4):
            with m.at((-2.3+i*1.2, .55, .55), 180):
                m.block('Machinery', (-.28, -.25, .12), (.28, .25, .42), 'seatb', 'soft', .05)
                m.box((-.28, .18, .42), (.28, .30, 1.15), 'seatb', 'soft', .05)
        m.holds('locker', (-2.80, -.3, 1.15), 90), m.solid('Machinery', (-3.06, -.7, .6), (-2.8, .1, 1.7))
        m.box((-3.06, -.7, .6), (-2.8, .1, 1.7), 'mint', 'worn', .02)
        with m.at((-.75, -1.45, 0), 0, 0, -8):                                   # the hatch, on the ground
            m.box((-1.3, -1.5, .02), (1.1, -.2, .14), tint, 'worn', .05)
        m.solid('Stair', (-1.6, -2.1, 0), (.6, -.85, .5), 'PosY', .2)
        m.box((-1.4, -1.35, .20), (.4, -1.05, .28), 'steel', 'metal', .01), m.box((-1.4, -1.1, .38), (.4, -.8, .50), 'steel', 'metal', .01)
        m.light((-.4, 0, 2.), 'alarm', 6.)
    else:
        m.solid('Hull', (-3.3, -1.2, .1), (2.3, 1.2, 2.45)), m.solid('Hull', (2.3, -.8, .5), (3.4, .8, 2.0))
    for s in (-1, 1):
        for x in (-1.9, .5, 1.6) if not open_ or s > 0 else (1.6,):
            r = 1.41 if x < 1 else 1.24
            p = V((x, s*r*1.03, 1.62))
            m.lathe(p, [(0, .26), (.04, .26), (.05, .19), (.02, .18), (.02, 0, (.05, .07, .1), 'water')], 'brass', 'metal', 16, Y*s)
        for z in (.9, 1.7):
            m.lathe((-3.35, s*.42, z), [(0, .16), (.25, .24), (.25, .19), (.06, .10), (.05, 0)], 'kick', 'metal', 14, -X)
    for y in (-.7, .7):
        m.bar((-2.6, y, .10), (2.0, y, .10), .18, .20, 'kick', 'worn')


def pod(m, x, y, z=0., yaw=0., pitch=0., roll=0., on=False):
    """A cryo pod thrown out of the hall."""
    with m.at((x, y, z), yaw, pitch, roll):
        m.solid('Machinery', (-1.15, -.45, 0), (1.15, .45, .85))
        extrude(m, [(-1.15, .05), (1.1, .05), (1.2, .2), (1.2, .55), (.95, .82), (-.9, .82), (-1.15, .6)], -.45, .45, 'cream2', 'worn', .07)
        m.box((-1.18, -.47, .30), (1.22, .47, .40), 'orange', 'worn', .02)
        m.box((-.75, -.30, .80), (.80, .30, .86), (.30, .75, .72) if on else (.06, .10, .13), 'glow' if on else 'water', .05)
        m.box((.95, -.2, .60), (1.12, .2, .78), 'ink', 'worn', .02)
        for s in (-1, 1):
            m.bar((-1., s*.47, .15), (1., s*.47, .15), .05, .08, 'kick', 'worn')
        m.holds('pod', (0, -.47, .5))


def hullplate(m, wide, high, tint='bone'):
    """A piece of her skin standing in the plane y 0: plates outside, frames behind, ragged round its edge."""
    nx, nz_ = max(2, round(wide/1.6)), max(2, round(high/1.4))
    for i in range(nx):
        for j in range(nz_):
            if (i in (0, nx-1) or j == nz_-1) and rnd.random() < .35:
                continue
            x0, x1, z0, z1 = -wide/2+i*wide/nx, -wide/2+(i+1)*wide/nx, j*high/nz_, (j+1)*high/nz_
            m.solid('Hull', (x0, -.08, z0), (x1, .25, z1))
            m.box((x0+.02, -.08, z0+.02), (x1-.02, 0, z1-.02), pick(tint, tint, 'cream2', 'orange' if j == 1 else tint), 'worn', .03)
            m.box((x0, 0, z0), (x1, .04, z1), 'plumb', 'metal', 0.)
            e = [(x1, z0), (x1, z1)] if i == nx-1 else [(x0, z0), (x0, z1)] if i == 0 else None
            if e:
                s = 1 if i else -1
                for k in range(3):
                    p, q = V((e[0][0], 0, z0+(z1-z0)*k/3)), V((e[0][0], 0, z0+(z1-z0)*(k+1)/3))
                    t = (p+q)/2+V((s*rnd.uniform(.2, .8), rnd.uniform(-.3, .3), rnd.uniform(-.2, .2)))
                    m.face([p, q, t], -Y, 'worn', tint, k=.6), m.face([p, q, t], Y, 'metal', 'soot')
    for i in range(nx+1):
        x = -wide/2+i*wide/nx
        m.bar((x, .14, 0), (x, .14, high*rnd.uniform(.8, 1.08)), .14, .22, 'lilac' if i % 2 else 'plumb', 'worn', up=Y)
    for z in (high*.3, high*.62):
        m.bar((-wide/2, .30, z), (wide/2, .30, z), .10, .12, 'plumb', 'metal')


# The hub's furniture, by the middle of its back instead of a corner.
def shelf(m, x, y, z=0., wide=1.6, high=1.6, yaw=0., kind='shelf', tint='timber'):
    with m.at((x, y, z), yaw):
        h.shelves(m, -wide/2, -.45, wide, high, .5, tint, kind)


def bed(m, x, y, z=0., yaw=0., sheet='cream'):
    with m.at((x, y, z), yaw):
        h.bed(m, -1.05, -.95, 0, sheet)


def lockers(m, x, y, z=0., n=1, tint='teal', yaw=0.):
    with m.at((x, y, z), yaw):
        h.lockers(m, -n*.26, -.52, n, tint)


# ------------------------------------------------------------------------------------------------ what is searched outdoors
def lies(kind):
    """Whether a place for loot is something lying in the open, not a box to search."""
    return kind == 'loose' or kind.startswith('open_')


# No plain boxes: what can be searched is what people work with there. `KIT` is set for each place.
KIT = ['bench', 'trolley', 'gun', 'barrow']


def thing(m, x, y, yaw=0., *_, z=0., **__):
    """The next thing of the place's kit."""
    KIT.append(KIT.pop(0))
    with m.at((x, y, z), yaw):
        THINGS[KIT[-1]](m)


def one(m, kind, x, y, yaw=0., z=0.):
    """This thing, whatever the kit's turn."""
    with m.at((x, y, z), yaw):
        THINGS[kind](m)


def by_wall(m, x, y, far=16.):
    """The next thing of the place's kit, its back to the nearest wall outdoors: nobody leaves a bench in the middle of a
    yard. Reads the walls drawn so far; with none within `far` it stands where it was asked."""
    back = m.T.inverted()
    boxes = []
    for s in m.solids:
        o, u, v = back @ Vector(s['o']), back.to_3x3() @ Vector(s['u']), back.to_3x3() @ Vector(s['v'])
        if abs(u.z) < .05 and abs(v.z) < .05 and (o.xy-Vector((x, y))).length < far+40:
            boxes.append((o, u.normalized(), v.normalized(), s['lo'], s['hi']))

    def taken(p, a, w, d, wall):
        """Whether the ground w x d round p, along a, is built on (or roofed in low) by anything but the wall."""
        b = Vector((-a.y, a.x, 0))
        for i in range(7):
            for j in range(4):
                q = p+a*w*(i/3-1)+b*d*(j/1.5-1)
                for k, (o, u, v, lo, hi) in enumerate(boxes):
                    if k != wall and o.z+lo[2] < 1.9 and o.z+hi[2] > .02 and lo[0]-.12 < (q-o).dot(u) < hi[0]+.12 and lo[1]-.12 < (q-o).dot(v) < hi[1]+.12:
                        return True
        return False
    best = None
    for k, (o, u, v, lo, hi) in enumerate(boxes):
        if o.z+hi[2] < 1.7 or o.z+lo[2] > .5:
            continue
        for a, n, e0, e1, q in ((u, v, lo[0], hi[0], hi[1]), (u, -v, lo[0], hi[0], -lo[1]), (v, u, lo[1], hi[1], hi[0]), (v, -u, lo[1], hi[1], -lo[0])):
            if e1-e0 < 2.4:
                continue
            for i in range(int((e1-e0-2.4)/.8)+1):
                p = o+a*(e0+1.2+i*.8)+n*(q+.62)
                p.z = 0.
                r = (p.xy-Vector((x, y))).length
                if r < (best[0] if best else far) and not taken(p+n*.35, a, 1.25, .75, k):
                    best = r, p, n
    if best is None:
        return thing(m, x, y, rnd.uniform(0, 90))
    _, p, n = best
    thing(m, p.x, p.y, atan2(n.y, n.x)*180/pi+90)


def bench(m):
    """A workbench: a thick top, a block of drawers, a vice, and the tools somebody put down."""
    m.solid('Machinery', (-1., -.36, 0), (1., .36, .92))
    for i in range(4):
        m.box((-1., -.36+i*.18+.003, .84), (1., -.36+(i+1)*.18-.003, .92), pick('timberc', 'timber', 'pale'), 'wood', .008)
    for s in (-1, 1):
        for q in (-.3, .3):
            m.bar((s*.92, q, 0), (s*.92, q, .84), .09, .09, 'timberb', 'wood')
    m.box((-.92, -.3, .18), (.3, .3, .22), 'timberb', 'wood', .006)
    m.box((.34, -.33, .10), (.90, .32, .84), 'plumb', 'worn', .015)
    for i in range(3):
        m.pan((.62, -.335, .22+i*.24), X, Z, .52, .21, 'steel', 'worn', .015, .02), m.bar((.52, -.37, .26+i*.24), (.72, -.37, .26+i*.24), .02, .02, 'chrome', 'metal')
    m.holds('drawers', (.62, -.34, .46))
    m.block('Machinery', (-.86, -.42, .92), (-.62, -.10, 1.06), 'teal', 'worn', .02), m.box((-.86, -.52, .98), (-.62, -.46, 1.10), 'teal', 'worn', .01), m.tube((-.74, -.68, 1.0), (-.74, -.40, 1.0), .02, 'steel', 'metal', 8), m.bar((-.86, -.66, 1.0), (-.62, -.66, 1.0), .02, .02, 'steel', 'metal')
    for i in range(4):                                                            # spanners, a hammer
        m.bar((-.4+i*.09, .05, .93), (-.42+i*.10, .26, .93), .025, .014, 'steel', 'metal')
    m.bar((.1, -.1, .94), (.38, .02, .94), .03, .03, 'timber', 'wood'), m.box((.34, -.06, .92), (.42, .1, .97), 'iron', 'metal', .008)
    m.box((-.5, -.2, .22), (-.1, .2, .42), 'canvas', 'soft', .06), m.lies('open_part', (.62, .1, .94)), m.loose((-.1, -.16, .94))


def trolley(m):
    """A mechanic's cabinet on wheels: five drawers, one pulled out, a tray of tools on top."""
    m.solid('Machinery', (-.42, -.26, 0), (.42, .26, 1.02))
    m.box((-.40, -.24, .14), (.40, .24, .96), pick('red', 'teal', 'amber'), 'worn', .02)
    for s in (-1, 1):
        for q in (-.18, .18):
            m.lathe((s*.34-.02, q, .07), [(0, .07), (.04, .07)], 'rubber', 'soft', 12, X)
    z = .18
    for i, k in enumerate((.20, .16, .13, .11, .11)):
        d = .16 if i == 3 else 0
        m.box((-.36, -.262-d, z), (.36, -.24, z+k-.015), 'kick' if i % 2 else 'plumb', 'worn', .008), m.bar((-.30, -.275-d, z+k-.04), (.30, -.275-d, z+k-.04), .015, .02, 'chrome', 'metal')
        if d:
            m.box((-.34, -.24-d, z+k*.5), (.34, -.24, z+k*.55), 'steel', 'metal', 0.)
        z += k
    for lo, hi in (((-.42, -.26, .96), (.42, -.24, 1.02)), ((-.42, .24, .96), (.42, .26, 1.02)), ((-.42, -.26, .96), (-.40, .26, 1.02)), ((.40, -.26, .96), (.42, .26, 1.02))):
        m.box(lo, hi, 'steel', 'metal', .004)
    for i in range(6):
        m.bar((-.3+i*.08, -.1, .97), (-.32+i*.085, .14, .97), .022, .012, 'steel', 'metal')
    m.holds('toolbox', (0, -.27, .55)), m.loose((.28, 0, .98))


def gun(m):
    """A weapon case, open on two trestles: ribbed shell, cut foam with a rifle's shape in it."""
    for s in (-.42, .42):
        for q in (-1, 1):
            m.bar((s-.06, q*.26, 0), (s, 0, .56), .05, .05, 'timberb', 'wood'), m.bar((s+.06, q*.26, 0), (s, 0, .56), .05, .05, 'timberb', 'wood')
        m.bar((s, -.28, .58), (s, .28, .58), .08, .07, 'timber', 'wood')
    m.solid('Machinery', (-.66, -.24, 0), (.66, .24, .78))
    m.box((-.66, -.22, .62), (.66, .22, .76), 'char', 'worn', .03), m.box((-.61, -.18, .755), (.61, .18, .765), 'slate', 'soft', 0.)
    for i in range(7):
        m.box((-.58+i*.18, -.235, .64), (-.50+i*.18, .235, .74), 'kick', 'worn', .01)
    m.bar((-.5, .02, .768), (.5, .02, .768), .05, .006, 'black', 'paint'), m.bar((-.5, -.02, .768), (-.28, -.02, .768), .12, .006, 'black', 'paint'), m.bar((-.12, -.07, .768), (-.06, -.07, .768), .12, .006, 'black', 'paint'), m.bar((.04, .07, .768), (.24, .07, .768), .06, .006, 'black', 'paint')
    with m.at((0, .22, .76), 0, 0, -104):
        m.box((-.66, -.44, 0), (.66, 0, .09), 'char', 'worn', .03)
        for i in range(7):
            m.box((-.58+i*.18, -.42, .085), (-.50+i*.18, -.02, .105), 'kick', 'worn', .008)
    for s in (-.4, .4):
        m.box((s-.05, -.25, .70), (s+.05, -.21, .80), 'chrome', 'metal', .006)
    m.holds('case', (0, -.24, .72))


def repair(m):
    """A repair kit on a stump: a tin with its lid up, rolls of tape, a soldering iron on its lead."""
    m.lathe((0, 0, -.05), [(0, .34), (.12, .27), (.46, .25), (.465, .18, 'card'), (.47, 0, 'pale')], 'brown', 'wood', 13), m.solid('Machinery', (-.24, -.24, 0), (.24, .24, .42)), m.solid('Machinery', (-.22, -.14, .42), (.22, .14, .62))
    m.box((-.22, -.14, .42), (.22, .14, .60), 'orange', 'worn', .02), m.box((-.19, -.11, .595), (.19, .11, .605), 'black', 'paint', 0.), m.box((-.07, -.147, .48), (.07, -.138, .52), 'cream2', 'paint', 0.), m.box((-.02, -.147, .43), (.02, -.138, .57), 'cream2', 'paint', 0.)
    with m.at((0, .14, .60), 0, 0, -100):
        m.box((-.22, -.28, 0), (.22, 0, .04), 'orange', 'worn', .015)
    for i in range(3):
        m.lathe((-.1+i*.11, .02, .60), [(0, .05), (.04, .05), (.04, .03, 'cream2')], ('teal', 'char', 'red')[i], 'soft', 12)
    m.holds('toolbox', (0, -.15, .5))


def barrow(m):
    """A wheelbarrow with something in it."""
    m.solid('Machinery', (-.7, -.34, 0), (.6, .34, .62))
    q = [V((-.62, -.24, .34)), V((.38, -.24, .34)), V((.38, .24, .34)), V((-.62, .24, .34))]
    r = [V((-.72, -.36, .66)), V((.62, -.36, .66)), V((.62, .36, .66)), V((-.72, .36, .66))]
    for i in range(4):
        j = (i+1) % 4
        o = ((q[i]+q[j])/2-V((-.1, 0, .34))).normalized()
        m.face([q[i], q[j], r[j], r[i]], o, 'worn', 'teal', X), m.face([p-o*.02 for p in (q[i], q[j], r[j], r[i])], -o, 'worn', 'rust', X)
        m.bar(r[i], r[j], .03, .03, 'teal', 'worn')
    m.face([p+Z*.01 for p in q], Z, 'worn', 'rust'), m.face(q, -Z, 'worn', 'teal')
    tyre(m, .72, 0, .2, .2, .09, hub_tint='steel', n=14)
    for s in (-1, 1):
        m.bar((.72, s*.09, .2), (-.3, s*.26, .32), .04, .04, 'timber', 'wood'), m.bar((-.3, s*.26, .32), (-1.35, s*.30, .62), .04, .04, 'timber', 'wood'), m.bar((-.42, s*.25, .34), (-.5, s*.27, 0), .04, .04, 'steel', 'metal')
    m.box((-.5, -.2, .35), (-.05, .2, .54), 'canvas', 'soft', .07), m.loose((.2, 0, .37)), m.loose((-.28, 0, .56))


def sacks(m):
    """Sacks on a pallet, a crate of bottles among them."""
    pallet(m, 0, 0)
    m.solid('Machinery', (-.56, -.38, .15), (.56, .38, .55))
    for x, y, z, a in ((-.3, -.18, .15, 4), (.28, -.18, .15, -6), (-.3, .2, .15, 8), (.3, .2, .15, 0), (-.1, 0, .36, 86)):
        with m.at((x, y, z), a):
            m.box((-.28, -.18, 0), (.28, .18, .21), pick('canvas', 'card', 'canvas', 'cream2'), 'soft', .08), m.box((.27, -.06, .06), (.33, .06, .15), 'card', 'soft', .02)
    m.loose((.34, .04, .57))


def barrels(m):
    """Oil drums, two up and one tapped on its side in a cradle."""
    for x, y, t in ((-.62, .16, 'teal'), (-.02, .24, 'red')):
        m.lathe((x, y, 0), [(0, .27), (.02, .29), (.29, .29), (.31, .305), (.33, .29), (.58, .29), (.60, .305), (.62, .29), (.86, .29), (.88, .28), (.86, .25), (.85, 0)], t, 'worn', 18), m.solid('Machinery', (x-.25, y-.25, 0), (x+.25, y+.25, .87))
    for s in (.45, .95):
        m.bar((s, -.3, .06), (s, .3, .06), .1, .12, 'timberb', 'wood'), m.box((s-.05, .22, .1), (s+.05, .32, .24), 'timberb', 'wood', .01), m.box((s-.05, -.32, .1), (s+.05, -.22, .24), 'timberb', 'wood', .01)
    m.lathe((.28, 0, .40), [(0, 0), (.02, .25), (.03, .29), (.29, .29), (.31, .305), (.33, .29), (.58, .29), (.60, .305), (.62, .29), (.86, .28), (.86, 0)], 'amber', 'worn', 18, X), m.solid('Machinery', (.28, -.27, 0), (1.14, .27, .68))
    m.tube((1.14, 0, .26), (1.24, 0, .26), .02, 'brass', 'metal', 8), m.lathe((1.3, 0, 0), [(0, .12), (.2, .15), (.2, .13), (.06, .11, 'ink', 'water'), (.06, 0, 'ink', 'water')], 'tin', 'metal', 14), m.loose((-.62, .16, .89))


def ship_locker(m):
    """A locker out of the ship, dragged here on its back and forced."""
    with m.at((0, 0, 0), 0, 0, 0):
        m.solid('Machinery', (-1., -.3, 0), (1., .3, .46))
        for lo, hi in (((-1., -.3, 0), (1., -.26, .42)), ((-1., .26, 0), (1., .3, .42)), ((-1., -.3, 0), (-.95, .3, .42)), ((.95, -.3, 0), (1., .3, .42)), ((-1., -.3, 0), (1., .3, .05))):
            m.box(lo, hi, 'teal', 'worn', .012)
        m.box((-.94, -.25, .06), (.94, .25, .10), 'plumb', 'paint', 0.), m.box((.2, -.25, .1), (.23, .25, .38), 'teal', 'worn', .004)
        with m.at((0, .3, .42), 0, 0, -118):
            m.box((-1., -.6, 0), (1., 0, .04), 'orange', 'worn', .02), m.box((.55, -.55, .04), (.62, -.40, .07), 'chrome', 'metal', .008)
            for i in range(4):
                m.box((-.8+i*.09, -.42, .035), (-.75+i*.09, -.18, .05), 'kick', 'worn', 0.)
        m.box((-.7, -.18, .1), (-.2, .16, .22), pick('cloth1', 'cloth2', 'cloth3'), 'soft', .05), m.holds('locker', (0, -.31, .3)), m.loose((.55, 0, .13))


def trunk(m, x, y, yaw=0., open_=False):
    """A passenger's trunk out of her hold: a ribbed shell, bumpers, two latches, a tag; some burst open."""
    tint = pick('luggage', 'teal', 'coral', 'cream2')
    with m.at((x, y, 0), yaw):
        m.solid('Machinery', (-.5, -.29, 0), (.5, .29, .42 if open_ else .56))
        m.box((-.5, -.29, .03), (.5, .29, .32), tint, 'worn', .05)
        for i in range(6):
            m.box((-.40+i*.15, -.302, .06), (-.35+i*.15, .302, .30), tint, 'worn', .012)
        for sx in (-1, 1):
            for sy in (-1, 1):
                m.box((sx*.44-.07, sy*.24-.07, 0), (sx*.44+.07, sy*.24+.07, .09), 'char', 'soft', .02)
        m.box((-.505, -.295, .30), (.505, .295, .335), 'steel', 'metal', .008)
        for s in (-.27, .27):
            m.box((s-.05, -.325, .24), (s+.05, -.29, .38), 'brass', 'metal', .008)
        if open_:
            m.box((-.45, -.24, .325), (.45, .24, .34), 'cream2', 'soft', 0.)
            with m.at((0, .29, .33), 0, 0, -108):
                m.box((-.5, -.58, 0), (.5, 0, .2), tint, 'worn', .05), m.box((-.45, -.53, -.012), (.45, -.05, 0), 'cream2', 'soft', 0.)
            for i in range(7):
                with m.at((rnd.uniform(-.3, .3), rnd.uniform(-.14, .12), .33+i*.012), rnd.uniform(-25, 25)):
                    m.box((-.17, -.12, 0), (.17, .12, .05), pick('cloth1', 'cloth2', 'cloth3', 'cloth4', 'white'), 'soft', .02)
        else:
            m.box((-.5, -.29, .335), (.5, .29, .56), tint, 'worn', .05)
            for i in range(6):
                m.box((-.40+i*.15, -.302, .36), (-.35+i*.15, .302, .52), tint, 'worn', .012)
        m.bar((-.12, -.32, .2), (.12, -.32, .2), .03, .05, 'brown', 'soft'), m.box((.36, -.31, .10), (.45, -.30, .22), 'white', 'paint', 0.)
        m.holds('luggage', (0, -.31, .3))


def woodbox(m):
    """A lean-to wood store with an axe in its block; what was hidden in it lies on the shelf."""
    m.solid('Machinery', (-.8, -.3, 0), (.8, .35, 1.25))
    for x in (-.76, .76):
        m.bar((x, -.26, 0), (x, -.26, 1.3), .08, .08, 'timberb', 'wood'), m.bar((x, .3, 0), (x, .3, 1.1), .08, .08, 'timberb', 'wood')
    slope(m, (.95, .5, 1.1), (-.95, .5, 1.1), (-.95, -.5, 1.42), (.95, -.5, 1.42), 'moss', 'shingle')
    m.box((-.76, -.26, .72), (.76, .3, .76), 'timber', 'wood', .008)
    for j in range(4):
        for i in range(9):
            r = rnd.uniform(.062, .08)
            m.tube((-.66+i*.165+(j % 2)*.05, -.24, .09+j*.155), (-.66+i*.165+(j % 2)*.05, .26, .09+j*.155), r, pick('brown', 'timberb'), 'wood', 7), m.lathe((-.66+i*.165+(j % 2)*.05, -.243, .09+j*.155), [(0, r*.9), (.002, 0)], pick('pale', 'card'), 'wood', 7, -Y)
    m.box((-.6, -.1, .76), (-.1, .24, .90), 'canvas', 'soft', .04), m.holds('cabinet', (0, -.27, .85)), m.loose((.35, 0, .78))


THINGS = dict(bench=bench, trolley=trolley, gun=gun, repair=repair, barrow=barrow, sacks=sacks, barrels=barrels, locker=ship_locker, woodbox=woodbox)
KITS = {                                                                          # what each place has about it; anything else gets the first
    'work': 'bench trolley barrels repair gun', 'woods': 'woodbox gun repair sacks', 'wreck': 'locker gun repair locker barrow', 'farm': 'barrow sacks woodbox repair', 'army': 'gun sacks repair gun barrels'}
WHERE = {
    'wreck': 'tail_blade lifeboat_open lifeboat_shut lifeboat_hung cabin_block pods seats plate lift_pod cargo_drone graves engine_trailer breakers',
    'woods': 'blown cabin deer_gate hikers charcoal deer_stand trapper bunker mill_houses climbers ranger_truck footbridge hide fire_tower camp',
    'farm': 'allotments nursery bees fold chapel bus_stop pinewatch owner_house fish_farm ferry weir gauging',
    'army': 'berm radar checkpoint roadblock drone_post helipad survey_van bunkhouse cooks rangers'}


def kit_for(n):
    KIT[:] = KITS[next((k for k, v in WHERE.items() if n in v.split()), 'work')].split()
