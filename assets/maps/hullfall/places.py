"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/places.py -- [--check [name ...] | --shots <folder> [name ...]]

The eight middle places round the wreck, and the Listener in its crater: bigger than a spot, smaller than a piece of the ship. Each is drawn as the map
lies (x east, y north, z 0 on its flat ground) round the roads that run through it, with halls and houses you can walk
through. `--check` only draws them in memory and says where a road is blocked.

Writes places.glb (a node per place, `Spot_<id>`) and places.ron, in the form of `spots.py`'s."""
import sys
from math import atan2, cos, hypot, pi, radians, sin
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import country as c
import cryo_block as b
import hub as h
import spots as S
from country import V, X, Y, Z, nz, pick, rnd, w
from hub import C, fk

PLACES = []                                             # (id, the plan's name, how it is drawn, half its flat ground, its roads)


def place(name, r, *roads):
    def keep(f):
        PLACES.append((f.__name__, name, f, r, roads))
        return f
    return keep


SIGNS = (('yard', 'BREAKERS', 'WE BUY SHIP', 'orange', 'dark'), ('ring', 'FRAME 41', 'CUT ON THE LINES', 'cream', 'red'), ('shop', 'SHOP', 'BREAD  ROPE  BATTERIES', 'forest', 'cream'), ('clinic', 'CLINIC', 'RING THE BELL', 'cream', 'red'),
         ('inn', 'THE LOOKOUT INN', 'BEST VIEW OF THE SKY', 'deep', 'cream'), ('saw', 'SAWMILL', 'EST. BEFORE YOU', 'amber', 'dark'), ('dam', 'DAM HOUSE', 'GATES OPEN SINCE SHE FELL', 'deep', 'cream'), ('ranger', 'RANGERS', 'FIRES  BEARS  LOST PEOPLE', 'forest', 'cream'),
         ('camp', 'CAMP 3', 'BOOTS OFF INSIDE', 'orange', 'cream'), ('quarry', 'QUARRY', 'BLASTING AT NOON', 'amber', 'dark'), ('ridge', 'RIDGE STATION', 'WE LISTENED TOO', 'cream', 'dark'))


def prints():
    p = S.prints()
    for n, t, u, col, ink in SIGNS:
        p.new('p_'+n, 300, 90, col).rect(0, 0, 1, .05, ink).text(t, .05, .42, .40, ink, .9).text(u, .05, .14, .15, ink, .9)
    return p


# ------------------------------------------------------------------------------------------------ big things
def flight(m, x0, x1, y0, y1, z0, z1, up='PosX', tint=None, rail=0):
    """A flight of stairs along x, up toward +x or -x. rail: -1, 1 or 2 for both sides."""
    m.solid('Stair', (x0, y0, z0), (x1, y1, z1), up, .22)
    n = max(2, round((z1-z0)/.25))
    s, a = (1, x0) if up == 'PosX' else (-1, x1)
    g = (x1-x0)/n
    for i in range(n):
        x = a+s*(i+.5)*g
        m.box((x-g/2-.03, y0, z0+(i+1)*(z1-z0)/n-.05), (x+g/2, y1, z0+(i+1)*(z1-z0)/n), tint or pick(*c.WOODS), 'wood' if not tint else 'worn', .006)
    for y in (y0, y1):
        m.bar((a, y, z0+.05), (a+s*(x1-x0), y, z1-.05), .05, .22, tint or 'timberb', 'wood' if not tint else 'worn')
    for q in ((-1, 1) if rail == 2 else (rail,) if rail else ()):
        y = y0 if q < 0 else y1
        m.bar((a, y, z0+1.), (a+s*(x1-x0), y, z1+1.), .05, .06, tint or 'timber', 'worn')
        for k in (0, .5, 1):
            m.bar((a+s*k*(x1-x0), y, z0+k*(z1-z0)), (a+s*k*(x1-x0), y, z0+k*(z1-z0)+1.), .05, .05, tint or 'timber', 'worn')
        # square to the slope, so it leans back: kept from standing out past the foot
        m.solid_in('Rail', (-hypot(x1-x0, z1-z0)/2+.95*(z1-z0)/(x1-x0), -.04, 0), (hypot(x1-x0, z1-z0)/2, .04, .95), ((x0+x1)/2, y, (z0+z1)/2), V((x1-x0, 0, s*(z1-z0))).normalized(), Y)


def railing(m, a, e, z, tint='steel'):
    a, e = V((*a, z)), V((*e, z))
    l, u = (e-a).length, (e-a).normalized()
    for q in (.5, 1.):
        m.bar(a+Z*q, e+Z*q, .05, .05, tint, 'metal')
    n = max(1, round(l/1.8))
    for i in range(n+1):
        m.bar(a.lerp(e, i/n), a.lerp(e, i/n)+Z, .05, .05, tint, 'metal')
    m.solid_in('Rail', (-l/2, -.04, 0), (l/2, .04, 1.05), (a+e)/2, u, V((-u.y, u.x, 0)))


def hall(m, wide, deep, high, rise, kind='tin', tint='tin', roof=('tin', 'tin'), doors=((),), windows=((),), bare=.05, floor_='concrete', bay=4., high_door=3.4, z=.08):
    """A hall, its ridge along x. doors, windows: for the front, right, back and left wall, (metres along it, width)."""
    x0, x1, y0, y1 = -wide/2, wide/2, -deep/2, deep/2
    m.block('Deck', (x0, y0, -.3), (x1, y1, z), floor_, 'worn', .02)
    doors, windows = list(doors)+[()]*4, list(windows)+[()]*4
    cs = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    for i in range(4):
        a, e = cs[i], cs[(i+1) % 4]
        l = hypot(e[0]-a[0], e[1]-a[1])
        hs = [(s-g/2, s+g/2, -.01, z+(high_door if g > 1.5 else 2.15)) for s, g in doors[i]]+[(s-g/2, s+g/2, z+1.3, z+2.3) for s, g in windows[i]]
        c.wall(m, a, e, (z, z+high), hs, kind, tint, inside=None if kind == 'tin' else 'ply', gable=(lambda s, l=l: z+high+rise*(1-abs(s/l*2-1))) if i % 2 else None)
        for s, g in windows[i]:
            c.window(m, a, e, s, z+1.3, z+2.3, g)
        for s, g in doors[i]:
            if g < 1.5:
                c.door(m, a, e, s, g, 2.1, 'forest', 100, z=z)
            else:                                                                  # a sliding door, pushed aside
                with m.at((*a, 0), atan2(e[1]-a[1], e[0]-a[0])*180/pi):
                    m.bar((s-g/2-g*.8, -.12, z+high_door+.1), (s+g/2, -.12, z+high_door+.1), .08, .12, 'steel', 'metal')
                    d0 = max(.1, s-g/2-g*.8)
                    m.block('Bulkhead', (d0, -.16, z+.05), (d0+g*.8, -.08, z+high_door), 'rust' if tint != 'rust' else 'teal', 'worn', .02)
                    for k in range(4):
                        m.bar((d0+.1+k*(g*.8-.2)/3, -.18, z+.1), (d0+.1+k*(g*.8-.2)/3, -.18, z+high_door-.05), .08, .04, 'plumb', 'worn', up=Y)
    c.gable_roof(m, x0, x1, y0, y1, z+high, rise, *roof, bare=bare)
    n = max(1, round(wide/bay))
    for i in range(n+1):                                                           # posts and trusses
        x = x0+.25+(wide-.5)*i/n
        for y in (y0+.32, y1-.32):
            m.block('Rib', (x-.12, y-.12, z), (x+.12, y+.12, z+high), 'timberb' if kind != 'tin' else 'plumb', 'worn', .02)
        m.bar((x, y0+.2, z+high-.1), (x, y1-.2, z+high-.1), .16, .22, 'timberb' if kind != 'tin' else 'plumb', 'worn')
        for k in range(1, 6):
            y = y0+deep*k/6
            t = z+high+rise*(1-abs(k/3-1))-.15
            m.bar((x, y, z+high-.1), (x, y, t), .08, .08, 'timberb' if kind != 'tin' else 'plumb', 'worn', ends=False)
            if k < 5:
                m.bar((x, y, z+high-.1 if k >= 3 else t), (x, y+deep/6, z+high+rise*(1-abs((k+1)/3-1))-.15 if k >= 3 else z+high-.1), .07, .07, 'timberb' if kind != 'tin' else 'plumb', 'worn', ends=False)


def house(m, wide=9., deep=7., kind='board', tint='bone', roof=('slate', 'shingle'), door_tint='red', sign=None, use='home', balcony=True):
    """Two floors: the door in the front, the stair along the back wall, rooms either side of a wall on both floors."""
    x0, x1, y0, y1 = -wide/2, wide/2, -deep/2, deep/2
    z, up, top = .35, 3.15, 5.75
    c.floor(m, x0, x1, y0, y1, z)
    m.box((x0-.06, y0-.06, -.3), (x1+.06, y1+.06, z-.05), 'stoneb', 'worn', .04)
    cs = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    dx = wide*.5+.6
    for lev, (a_, b_) in enumerate(((z, up), (up, top))):
        for i in range(4):
            a, e = cs[i], cs[(i+1) % 4]
            l = hypot(e[0]-a[0], e[1]-a[1])
            xs = [1.7, l-1.6] if i == 0 else [l*.33, l*.72] if i % 2 else ([1.6] if lev == 0 else [1.6, l-1.6])
            hs = [(x-.5, x+.5, a_+.9, a_+1.95) for x in xs]
            if i == 0 and (lev == 0 or balcony):
                hs.append((dx-.6, dx+.6, a_-.01, a_+2.1))
            c.wall(m, a, e, (a_, b_), hs, kind if lev == 0 or kind != 'stone' else 'board', tint if kind != 'stone' else (None if lev == 0 else 'bone'), inside=pick('ply', 'cream2') if i == 0 else 'ply', gable=(lambda s, l=l: top+2.2*(1-abs(s/l*2-1))) if i % 2 and lev else None)
            for x in xs:
                c.window(m, a, e, x, a_+.9, a_+1.95, 1.)
                with m.at((*a, 0), atan2(e[1]-a[1], e[0]-a[0])*180/pi):             # shutters
                    for s in (-1, 1):
                        if rnd.random() < .8:
                            m.box((x+s*.80-.24, -.09, a_+.85), (x+s*.80+.24, -.04, a_+2.), door_tint, 'worn', .012)
        c.door(m, cs[0], cs[1], dx, tint=door_tint, ajar=100, z=a_, wide=1.2) if lev == 0 or balcony else None
    for x, y in cs:
        m.box((x-.10, y-.10, z-.1), (x+.10, y+.10, top), 'bone' if tint != 'bone' else door_tint, 'wood', .012)
    # the stair along the back wall, and the upper floor round its well
    sx0, sx1, sy = x0+1.15, x0+4.45, y1-1.25
    flight(m, sx0, sx1, sy, y1-.2, z, up, 'PosX', None, -1)
    for lo, hi in (((x0+.1, y0+.1), (x1-.1, sy)), ((sx1, sy), (x1-.1, y1-.1)), ((x0+.1, sy), (sx0-.0, y1-.1))):
        c.floor(m, lo[0], hi[0], lo[1], hi[1], up, posts=False)
    railing(m, (sx0, sy), (sx1-.2, sy), up, 'timber')
    # a wall across each floor
    for a_, b_ in ((z, up-.18), (up, top)):
        c.wall(m, (x0+wide*.45, sy-.2), (x0+wide*.45, y0+.14), (a_, b_), [(1.3, 2.5, a_-.01, a_+2.1)], 'board', 'cream2', .1, 'cream2')
    c.gable_roof(m, x0, x1, y0, y1, top, 2.2, *roof)
    m.block('Hull', (x1-1.6, .6, top+.4), (x1-.9, 1.3, top+3.1), 'stoneb', 'worn', .05), m.block('Hull', (x1-1.7, .5, top+3.0), (x1-.8, 1.4, top+3.15), 'stonea', 'worn', .03)
    c.steps(m, x0+dx, y0-(.0 if not balcony else 0), 1.4, z)
    if balcony:
        c.floor(m, x0+dx-1.8, x0+dx+1.8, y0-1.3, y0, up, posts=False)
        for a, e in (((x0+dx-1.8, y0), (x0+dx-1.8, y0-1.3)), ((x0+dx-1.8, y0-1.3), (x0+dx+1.8, y0-1.3)), ((x0+dx+1.8, y0-1.3), (x0+dx+1.8, y0))):
            railing(m, a, e, up, 'timber')
        for s in (-1.7, 1.7):
            m.block('Rib', (x0+dx+s-.07, y0-1.25, 0), (x0+dx+s+.07, y0-1.11, up-.15), 'timberb', 'wood', .01)
    if sign:
        m.box((x0+dx-1.5, y0-.12 if not balcony else y0-1.38, up+.12), (x0+dx+1.5, y0-.05 if not balcony else y0-1.34, up+1.02), 'timberb', 'wood', .01)
        m.print(sign, (x0+dx, y0-.13 if not balcony else y0-1.39, up+.57), X, Z, 2.8)
    # what is in it: the left room, the right room, and over them
    lx, rx = x0+wide*.2, x0+wide*.73
    m.light((rx, 0, z+2.4), 'warm', 7.), m.light((lx, 0, up+2.2), 'warm', 6.)
    if use == 'shop':
        for x in (x0+1.3, x1-1.2):
            c.shelf(m, x, y0+.55 if x > x1-2 else y0+.55, z, 1.4, 1.9, 180)
        c.shelf(m, x1-.2, .3, z, 2.2, 1.9, -90), c.shelf(m, x1-1.4, y1-.2, z, 2.2, 1.9)
        m.block('Machinery', (rx-1.4, -.1, z), (rx+.4, .5, z+1.05), 'timberc', 'wood', .03), m.box((rx-1.5, -.2, z+1.05), (rx+.5, .6, z+1.1), 'pale', 'wood', .01), m.holds('drawers', (rx-.5, .5, z+.6), 180), m.loose((rx-.9, .2, z+1.12))
        c.thing(m, lx, -1.6, 10, tint='olive', z=z), c.thing(m, lx-.6, -.3, -20, tint='orange', z=z, open_=True)
    elif use == 'clinic':
        for y in (-2.2, -.3):
            c.bed(m, x1-1.3, y+.6, z, 0, 'white')
        with m.at((0, 0, z)):
            b.cabinet(m, rx-1.4, sy-.9, 0), m.block('Machinery', (rx-.2, 1.1, 0), (rx+1.4, 1.7, .9), 'mint', 'worn', .03), m.holds('cabinet', (rx+.6, 1.1, .5)), m.loose((rx+.4, 1.4, .93))
        with m.at((lx, -1.4, z), 180):
            h.desk(m, 0, 0, 0)
    elif use == 'inn':
        for x, y in ((rx-.6, -1.8), (rx+1.2, .2)):
            c.table(m, x, y, 90, 1.3, z)
        lx += .45                                                             # clear of the stair's foot
        m.block('Machinery', (lx-1.3, -.6, z), (lx+.9, 0, z+1.1), 'timberb', 'wood', .03), m.box((lx-1.4, -.7, z+1.1), (lx+1., .1, z+1.15), 'timberc', 'wood', .01), c.shelf(m, lx-.2, sy-.35, z, 1.8, 1.9), m.loose((lx, -.3, z+1.17)), m.holds('cabinet', (lx-.2, 0, z+.6), 180)
    else:
        c.table(m, rx, -.6, 0, 1.4, z), c.stove(m, x1-1.25, .95, z, top+2.), c.shelf(m, x1-.2, -2., z, 1.6, 1.8, -90), h.sofa(m, lx, -1.9, 2., 180, 'seat') if z < .1 else None
        with m.at((0, 0, z)):
            h.sofa(m, lx, -2.2, 2., 180, pick('seat', 'seatb', 'lilac'))
        c.footlocker(m, lx-.6, .6, z, 0, 'timberb', 'drawers'), m.loose((rx, -.6, z+.79))
    for x, yaw in ((lx, 0), (rx+.6, 0)):
        c.bed(m, x, y0+1.4, up, yaw, pick('cloth1', 'cloth3', 'ice', 'cream'))
    c.lockers(m, x1-.25, .9, up, 2, 'timberc', -90), c.footlocker(m, x0+.55, .5, up, 90, pick('orange', 'olive', 'teal'), 'case'), c.footlocker(m, rx-.6, 1.4, up, 0, 'timberb', 'drawers')
    m.loose((rx, .2, up+.04)), m.loose((lx+.4, .8, up+.04))
    for _ in range(3):
        with m.at((0, 0, up)):
            b.cloth(m, rnd.uniform(x0+1, x1-1), rnd.uniform(y0+1, .6), pick('cloth1', 'cloth2', 'white'), .3)


def container(m, x, y, yaw=0., tint='orange', open_=True, z=0., home=False):
    """A steel box six metres long: a store, or somebody's room."""
    with m.at((x, y, z), yaw):
        a, e, hi = 3.03, 1.22, 2.59
        m.block('Deck', (-a, -e, 0), (a, e, .15), 'timberb', 'wood', .01), m.solid('Hull', (-a, -e, hi-.1), (a, e, hi)), m.box((-a, -e, hi-.08), (a, e, hi-.02), tint, 'worn', .01)
        hs = [(1.2, 2.2, .15, 2.2), (3.6, 4.6, 1.1, 1.9)] if home else []
        for p, q, holes in (((-a, -e), (a, -e), hs), ((a, e), (-a, e), ())):
            l = 2*a
            with m.at((*p, 0), 0 if p[1] < 0 else 180):
                for u0, u1, z0, z1 in c.wall_pieces((0, l), (.15, hi-.1), holes):
                    m.solid('Bulkhead', (u0, 0, z0), (u1, .07, z1)), m.box((u0, .015, z0), (u1, .06, z1), tint, 'worn', 0.)
                    for k in range(round((u1-u0)/.28)):
                        u = u0+.14+k*.28
                        m.bar((u, .0, z0), (u, .0, z1), .15, .05, tint, 'worn', up=-Y, r=.02, ends=False)
        m.solid('Bulkhead', (a-.07, -e, .15), (a, e, hi)), m.box((a-.06, -e, .15), (a, e, hi), tint, 'worn', .01)
        if home:
            m.solid('Bulkhead', (-a, -e, .15), (-a+.07, e, hi)), m.box((-a, -e, .15), (-a+.06, e, hi), tint, 'worn', .01), c.door(m, (-a, -e), (a, -e), 1.7, 1., 2.05, 'teal', 95, .07, .15), c.window(m, (-a, -e), (a, -e), 4.1, 1.1, 1.9, 1., thick=.07)
            c.bunk(m, 1.7, .7, .15, 0, True, pick('cloth1', 'cloth2', 'cloth4')), c.footlocker(m, -.4, .85, .15, 0, pick('olive', 'orange')), c.table(m, -2.2, .7, 0, 1., .15, False), m.loose((-2.2, .7, .94)), m.light((0, 0, 2.2), 'service', 4.)
        else:
            for s in (-1, 1):
                with m.at((-a, s*e, .1), (180-s*rnd.uniform(5, 25)) if open_ else (90 if s < 0 else -90)):
                    m.block('Bulkhead', (0, -.03, 0), (1.2, .03, hi-.2), tint, 'worn', .015)
                    for q in (.4, .8):
                        m.bar((q, -.05, .05), (q, -.05, hi-.25), .035, .035, 'steel', 'metal')
            if open_:
                c.thing(m, 1.9, .3, 6, tint=pick('olive', 'steel', 'orange'), z=.15), c.shelf(m, .3, 1.12, .15, 1.6, 1.8, 0, 'shelf', 'plumb'), m.loose((-1.2, -.3, .19))
        for sx in (-1, 1):
            for sy in (-1, 1):
                m.bar((sx*(a-.04), sy*(e-.02), 0), (sx*(a-.04), sy*(e-.02), hi), .14, .14, tint, 'worn', r=.01)


def conveyor(m, p, q, wide=.9):
    """A belt on a lattice, from p up to q."""
    p, q = V(p), V(q)
    u = (q-p).normalized()
    s = Z.cross(u).normalized()
    n = u.cross(s)
    l = (q-p).length
    m.solid_in('Deck', (-l/2, -wide/2, -.12), (l/2, wide/2, .04), (p+q)/2, u, s)
    m.bar(p, q, wide*.86, .05, 'char', 'soft', up=n)
    for e in (-1, 1):
        for d in (.08, -.55):
            m.bar(p+s*e*wide/2+n*d, q+s*e*wide/2+n*d, .08, .10, 'amber', 'worn', up=n)
        k = max(2, round(l/1.1))
        for i in range(k):
            m.bar(p.lerp(q, i/k)+s*e*wide/2+n*(.08 if i % 2 else -.55), p.lerp(q, (i+1)/k)+s*e*wide/2+n*(-.55 if i % 2 else .08), .05, .05, 'amber', 'worn', ends=False)
    for i in range(1, max(2, round(l/6))):
        a = p.lerp(q, i/max(2, round(l/6)))
        for e in (-1, 1):
            m.bar(a+s*e*wide/2-n*.5, V((a.x, a.y, 0))+s*e*(wide/2+.35), .12, .12, 'plumb', 'worn')
            f = V((a.x, a.y, 0))+s*e*(wide/2+.35)
            m.solid('Rib', (f.x-.12, f.y-.12, 0), (f.x+.12, f.y+.12, max(.4, a.z-.6)))
    for a in (p, q):
        m.tube(a-s*wide/2, a+s*wide/2, .14, 'steel', 'metal', 12)


def heap(m, x, y, r, high, tints=('stonea', 'stoneb', 'stonec'), mat='worn'):
    n = max(12, round(r*5))
    a0 = rnd.random()*6
    f = lambda a, k: V((x+cos(a)*r*k*(1+.10*sin(3*a+a0)), y+sin(a)*r*k*(1+.10*sin(2*a+a0)), -.1+high*(1-k)**.9*(1+.10*sin(5*a+a0))))
    for k0, k1 in ((1., .72), (.72, .42), (.42, .14), (.14, 0)):
        for i in range(n):
            a, e = i*2*pi/n, (i+1)*2*pi/n
            m.face([f(a, k0), f(e, k0), f(e, k1), f(a, k1)], Z, mat, pick(*tints), k=rnd.uniform(.82, 1.05))
        s = (k0+k1)/2*r*.74
        m.solid('Machinery', (x-s, y-s, 0), (x+s, y+s, max(.1, high*(1-k0)+high*(k0-k1)*.5)))


def scrap(m, x, y, r, n, high=1.6):
    """A heap of cut-up ship."""
    m.solid('Machinery', (x-r*.7, y-r*.7, 0), (x+r*.7, y+r*.7, high*.55)), m.solid('Machinery', (x-r*.35, y-r*.35, 0), (x+r*.35, y+r*.35, high*.9))
    for _ in range(n):
        a, k = rnd.random()*6.3, rnd.random()**.6
        px, py, z = x+cos(a)*r*k, y+sin(a)*r*k, high*(1-k)*rnd.uniform(.5, 1.)
        with m.at((px, py, z), rnd.uniform(0, 360), rnd.uniform(-35, 35), rnd.uniform(-35, 35)):
            t = rnd.random()
            if t < .55:
                m.box((-rnd.uniform(.4, .9), -rnd.uniform(.3, .7), -.04), (rnd.uniform(.4, .9), rnd.uniform(.3, .7), .04), pick('bone', 'cream2', 'orange', 'plumb', 'teal'), 'worn', .02)
            elif t < .85:
                m.bar((-rnd.uniform(.5, 1.2), 0, 0), (rnd.uniform(.5, 1.2), 0, 0), .14, .18, pick('lilac', 'plumb', 'rust', 'steel'), 'worn')
            else:
                m.tube((-.5, 0, 0), (.5, 0, 0), .14, pick('copper', 'orange', 'steel'), 'metal', 10)


def tank(m, x, y, r=1.2, high=3., tint='bone', stand=0.):
    m.lathe((x, y, stand), [(0, r*.9), (.06, r), (high*.33, r), (high*.335, r+.04, 'plumb'), (high*.36, r+.04, 'plumb'), (high*.365, r), (high-.3, r), (high, r*.6), (high+.05, 0)], tint, 'worn', 22), m.solid('Machinery', (x-r*.86, y-r*.86, 0), (x+r*.86, y+r*.86, stand+high))
    if stand:
        for i in range(6):
            a = i*pi/3
            m.bar((x+cos(a)*r*.85, y+sin(a)*r*.85, 0), (x+cos(a)*r*.85, y+sin(a)*r*.85, stand+.1), .14, .14, 'plumb', 'worn')
    for s in (-.2, .2):
        m.bar((x+s, y-r-.12, .2), (x+s, y-r-.12, stand+high), .04, .04, 'steel', 'metal')
    for i in range(int((stand+high)/.3)):
        m.bar((x-.2, y-r-.12, .3+i*.3), (x+.2, y-r-.12, .3+i*.3), .03, .03, 'steel', 'metal')


def cliff(m, x0, x1, y0, y1, z0, z1, face=1):
    """A bench of quarried rock from y0 (its face) back to y1."""
    lo, hi = min(y0, y1), max(y0, y1)
    m.solid('Machinery', (x0, lo, z0-.2), (x1, hi, z1))
    n = round((x1-x0)/1.3)
    rows = max(1, round((z1-z0)/1.2))
    for i in range(n):
        for j in range(rows):
            d, x = rnd.uniform(-.25, .12)*face, x0+i*(x1-x0)/n
            a = (x-.05, min(y0-d, y0+1.2*face), z0+j*(z1-z0)/rows-.05)
            e = (x+(x1-x0)/n+.05, max(y0-d, y0+1.2*face), z0+(j+1)*(z1-z0)/rows)
            m.box(a, e, pick('stonea', 'stoneb', 'stonec', 'stonea'), 'worn', rnd.uniform(.08, .2))
    k = max(1, round((hi-lo)/2.5))
    for i in range(round((x1-x0)/2.5)):
        for j in range(k):
            a, e = x0+i*2.5, lo+j*(hi-lo)/k
            m.face([(a, e, z1+.01), (min(x1, a+2.5), e, z1+.01), (min(x1, a+2.5), e+(hi-lo)/k, z1+.01), (a, e+(hi-lo)/k, z1+.01)], Z, 'worn', pick('stoneb', 'stonea', 'earth'), k=rnd.uniform(.85, 1.))


def saw_bench(m, x, y, z=0., yaw=0.):
    """The great saw: a log on its carriage, the blade, the rollers out."""
    with m.at((x, y, z), yaw):
        for s in (-.45, .45):
            m.bar((-7., s, .12), (3., s, .12), .10, .14, 'steel', 'metal')
        m.block('Machinery', (-5.4, -.6, .2), (-.6, .6, .5), 'plumb', 'worn', .03), m.tube((-5.2, .1, .82), (-.2, .1, .82), .34, 'brown', 'wood', 14), m.solid('Machinery', (-5.2, -.24, .5), (-.2, .44, 1.14))
        for q in (-4.6, -2.8, -1.):
            m.bar((q, -.5, .5), (q, -.45, 1.2), .10, .16, 'orange', 'worn'), m.bar((q, -.45, 1.15), (q, .1, 1.2), .08, .08, 'orange', 'worn')
        m.block('Machinery', (-.2, .7, 0), (1.2, 1.6, 1.3), 'forest', 'worn', .06), m.lathe((.5, .62, 1.0), [(0, .85), (.02, .85), (.02, .2), (.08, .16), (.08, 0)], 'steel', 'metal', 30, -Y), m.solid('Machinery', (-.35, .5, .2), (1.35, .7, 1.85))
        for i in range(24):
            a = i*pi/12
            m.face([(.5+cos(a)*.84, .60, 1.+sin(a)*.84), (.5+cos(a+.2)*.84, .60, 1.+sin(a+.2)*.84), (.5+cos(a+.05)*.95, .60, 1.+sin(a+.05)*.95)], -Y, 'metal', 'steel')
        for i in range(9):
            m.tube((2.+i*.6, -.5, .75), (2.+i*.6, .5, .75), .08, 'steel', 'metal', 10)
        for s in (-.55, .55):
            m.bar((1.8, s, .72), (7., s, .72), .08, .16, 'orange', 'worn')
            for q in (2., 4.4, 6.8):
                m.bar((q, s, 0), (q, s, .7), .10, .10, 'orange', 'worn')
        m.solid('Machinery', (1.8, -.6, 0), (7., .6, .84)), m.box((3., -.35, .84), (6.6, .3, .92), 'pale', 'wood', .01)
        for i in range(5):
            m.splat((.4+rnd.uniform(-1.5, 1.5), rnd.uniform(-1.5, 1.5), .02+i*.002), X, Y, rnd.uniform(.6, 1.2), 'card', 'paint', 15, i, jag=.4)


# ------------------------------------------------------------------------------------------------ the places
@place("BREAKERS' YARD", 50., -169, -12, 139)
def breakers(m):
    for x, y, r in ((8, 24, 15), (0, -26, 13), (28, -26, 10), (-26, -24, 9), (34, 14, 8), (-34, 10, 7)):
        c.trodden(m, x, y, r, 'earthb', 10), c.trodden(m, x, y, r*.7, 'ash', 6)
    ring(m, 8., 24.)
    gantry(m, 8., 24.)
    with m.at((-2, -26, 0)):                                                       # the cutting hall
        hall(m, 26., 13., 5., 2.4, 'tin', 'tinr', ('tin', 'tin'), (((6., 1.1), (20., 1.1)), ((6.5, 1.1),), ((7., 4.4), (19., 4.4)), ((6.5, 4.),)), (((13., 1.4),), (), ((13., 1.4),), ()), .09, high_door=4.2)
        for x in (-7., 0., 7.):
            m.block('Machinery', (x-1.6, -1.1, .08), (x+1.6, 1.1, .9), 'plumb', 'worn', .04)
            with m.at((x, 0, .92), rnd.uniform(-10, 10)):
                m.box((-1.4, -.9, 0), (1.4, .9, .10), pick('bone', 'cream2', 'orange'), 'worn', .03), m.box((-.5, -.92, .1), (.5, .92, .24), 'lilac', 'worn', .02), m.loose((.9, .3, .13))
            m.light((x, 0, 4.6), 'work', 11.)
        for i in range(4):
            m.lathe((-11.6+i*.34, -5.4, .08), [(0, .13), (1.2, .13), (1.36, .05), (1.45, .05)], ('orange', 'mint')[i % 2], 'worn', 12)
        m.solid('Machinery', (-11.8, -5.6, 0), (-10.3, -5.2, 1.4))
        b.cabinet(m, -3.4, -5.4, 180), b.cabinet(m, 3.6, -5.4, 180), c.shelf(m, 10.4, -6.1, .08, 2.4, 2., 180, 'shelf', 'plumb'), c.footlocker(m, 11.6, 3.6, .08, -90, 'orange', 'toolbox'), c.thing(m, -9., 4.4, 20, tint='steel'), c.thing(m, 2., 4.6, -10, tint='orange', open_=True), h.drum(m, 10., 0., .9, .9, 'copper', 20), scrap(m, -10., -1., 1.5, 18, 1.2)
        for x in (-4., 4.):
            m.loose((x, 2.8, .12))
    for i, (x, y, a, t) in enumerate(((26, -22, 90, 'orange'), (29.2, -22, 90, 'teal'), (32.4, -22, 90, 'bone'), (26, -34, 90, 'red'), (32., -32.6, 74, 'olive'))):
        container(m, x, y, a if i < 3 else a, t, i == 4, 0, i < 4)
    container(m, 27.6, -19.9, 90, 'plumb', True, 2.6), flight(m, 33.9, 37.6, -21.6, -20.4, 0, 2.6, 'NegX', 'steel', 2)      # one more on top, and a stair to the roofs
    c.fire(m, 29.4, -28.2, True), c.table(m, 27.4, -28.6, 80, 1.8), c.cans(m, 29, -28, 16, 3.4), c.thing(m, 31.6, -27.4, 40, tint='olive')
    with m.at((-26, -23, 0), 0):                                                   # who comes in is weighed
        S.weigh(m, 'flat', 'orange')
    c.board(m, -20., -15.4, 'p_yard', 3., .9, 2.4, 0)
    scrap(m, 34, 13, 4.6, 80, 3.4), scrap(m, -10, 38, 3.4, 44, 2.4), scrap(m, 26, 36, 3.6, 50, 2.6), scrap(m, -38, -14.6, 1.6, 20, 1.4)
    with m.at((-35, 9, 0), 60):
        c.lorry(m, 'tank', 'amber', open_=True)
    c.canister(m, -30.6, 8.4), c.canister(m, -30.2, 8.8, 0, 'olive'), c.thing(m, -31., 11., 40)
    with m.at((21, 6.4, 0), 168):
        c.lorry(m, 'flat', 'forest', open_=True), m.box((-3., -.8, .9), (.8, .8, 1.6), 'bone', 'worn', .05)
    for x, y, a in ((-6, 9, 200), (23, 19, 120), (12, -14, 20), (-20, -34, 60)):
        b.lamp(m, x, y, a, 2.2)
    for x, y in ((-8, 14), (24, 27), (0, 40), (18, -12.6), (-14, -36)):
        m.loose((x, y, .04)), c.by_wall(m, x, y)
    c.fence(m, [(-14., -46.), (4., -47.), (22., -44.), (38., -31.)], 'mesh', 2.3, (4, 11)), c.fence(m, [(-6., 47.), (14., 47.), (30., 40.), (42., 26.)], 'mesh', 2.3, (6,))


def ring(m, cx, cy):
    """A slice of the ship on blocks, half taken: ribs, her plates where they still are, two decks to climb."""
    r, zc, n, bays, bx = 9.4, 9.8, 22, 5, 3.
    P = lambda i, x, q=0.: V((x, cos(2*pi*i/n)*(r+q), zc+sin(2*pi*i/n)*(r+q)))
    with m.at((cx, cy, 0)):
        x0 = -bays*bx/2
        for k in range(bays+1):
            for i in range(n):
                if i in (4, 5, 6, 7) and k in (2, 3, 4) or i == 6:
                    continue
                m.bar(P(i, x0+k*bx, -.28), P(i+1, x0+k*bx, -.28), .20, .46, 'lilac' if k % 2 else 'plumb', 'worn', up=X)
        for k in range(bays):
            for i in range(n):
                low = 13 <= i <= 19
                if (not low and rnd.random() < .16+.16*(3 <= i <= 8)) or i in (5, 6) or (k == 2 and i in (10, 11, 12, 21, 0)):
                    continue
                q = [P(i, x0+k*bx+.03), P(i, x0+(k+1)*bx-.03), P(i+1, x0+(k+1)*bx-.03), P(i+1, x0+k*bx+.03)]
                o = (q[0]+q[2])/2-V((x0+(k+.5)*bx, 0, zc))
                o = V((0, o.y, o.z)).normalized()
                t = 'orange' if i in (0, 10) else pick('bone', 'bone', 'cream2')
                m.n += 1
                m.face(q, o, 'worn', t, X, k=rnd.uniform(.85, 1.)), m.face([p-o*.08 for p in q], -o, 'worn', 'plumb', X, k=.7)
                m.solid_in('Hull', (-bx/2, -1.36, -.14), (bx/2, 1.36, .02), (q[0]+q[2])/2, X, o.cross(X))
        for z, half, gap in ((3.0, 6.3, ()), (7.4, 8.8, (1,)), (11.8, 8.9, (0, 1, 2))):       # decks
            for k in range(bays):
                if k in gap:
                    continue
                a, e = x0+k*bx, x0+(k+1)*bx
                for lo, hi in ((-half, -.9), (.9, half)) if z > 4 and k == 2 else ((-half, half),):
                    m.solid('Deck', (a, lo, z-.22), (e, hi, z)), m.box((a+.02, lo, z-.05), (e-.02, hi, z), 'floor' if 'floor' in C else 'steel', 'deck', .01), m.box((a+.05, lo, z-.22), (e-.05, hi, z-.06), 'plumb', 'metal', .02)
        # up from the ground outside her torn end, then deck by deck through the opened bay
        flight(m, x0-4.4, x0, -1., 1., 0., 3., 'PosX', 'steel', 2)
        flight(m, x0+3.6, x0+9.0, -.8, .8, 3., 7.4, 'PosX', 'steel', 2)
        for s in (-1, 1):
            for x in (x0+2., -x0-2.):                                              # the blocks she stands on
                m.block('Machinery', (x-.7, s*3.4-.6, 0), (x+.7, s*3.4+.6, .95), 'timberb', 'wood', .04), m.block('Machinery', (x-.5, s*5.4-.4, 0), (x+.5, s*5.4+.4, 2.0), 'timber', 'wood', .04)
        with m.at((0, 0, 3.)):
            c.lockers(m, 2.2, 5.0, 0, 3, 'teal'), b.cabinet(m, 5.4, -4.6, 160), c.thing(m, -5.6, 4., 14, tint='orange'), c.thing(m, 6.2, 3.6, 80, tint='steel', open_=True), m.loose((-3.6, -4.4, .04)), m.loose((4.8, .2, .04)), b.lamp(m, -6.2, -4.6, 40, 2.)
        with m.at((0, 0, 7.4)):
            c.lockers(m, 5.6, 7.6, 0, 3, 'orange'), c.thing(m, 6.4, -5.8, 10, tint='olive'), c.bed(m, 5.6, -7.4, 0, 180, 'ice'), c.thing(m, 3.6, 5., 30), m.loose((-6.4, 4.8, .04)), m.loose((6.6, .4, .04))
        for k in range(bays):
            for q in range(3):
                x, y = x0+(k+.5)*bx+rnd.uniform(-1, 1), rnd.uniform(-6, 6)
                m.pipe([(x, y, 7.2), (x+.1, y+.1, 6.4), (x+rnd.uniform(-.4, .4), y+rnd.uniform(-.3, .3), 5.6)], .03, pick('orange', 'copper', 'rubber', 'steel'), 'soft', 5)
        m.light((0, 0, 6.4), 'work', 14.), m.light((x0+3, 0, 10.6), 'work', 14.)
    w.rubble(m, cx, cy-9.6, 7., 60), w.rubble(m, cx, cy+10., 6., 40)


def gantry(m, cx, cy):
    """The crane over it: two frames on rails, a beam, a trolley with a plate on its hook."""
    with m.at((cx, cy, 0)):
        for s in (-1, 1):
            y = s*13.4
            m.bar((-13., y, .10), (13., y, .10), .14, .2, 'rust', 'metal')
            for x in (-3.4, 3.4):
                m.bar((x, y, .3), (x*.35, y, 21.4), .7, .5, 'amber', 'worn', r=.05), m.solid('Rib', (x-.4, y-.3, 0), (x+.4, y+.3, 4.)), m.lathe((x-.0, y-.16, .32), [(0, .3), (.32, .3)], 'char', 'metal', 14, Y)
            for z in (5., 11., 17.):
                k = 1-.65*z/21.4
                m.bar((-3.4*k, y, z), (3.4*k, y, z), .3, .3, 'amber', 'worn'), m.bar((-3.4*k, y, z), (3.4*(k-.18), y, z+5.6), .16, .16, 'amber', 'worn')
            m.bar((-4., y, .7), (4., y, .7), .5, .6, 'amber', 'worn', r=.04)
        for x in (-1., 1.):
            m.bar((x, -15.6, 21.8), (x, 15.6, 21.8), .6, 1.1, 'amber', 'worn', r=.04)
        m.block('Machinery', (-1.6, 3., 22.3), (1.6, 5.4, 23.4), 'plumb', 'worn', .06), m.block('Machinery', (1.4, -13.2, 17.2), (3.2, -11., 19.4), 'orange', 'worn', .06), m.box((1.5, -13.23, 18.2), (3.1, -13.19, 19.2), 'black', 'water', .01)
        for s in (-.3, .3):
            m.tube((s, 4.2, 22.3), (s, 4.2, 19.8), .03, 'steel', 'metal', 6)
        m.block('Machinery', (-.35, 3.9, 19.3), (.35, 4.5, 19.9), 'red', 'worn', .06)


@place('PINEWATCH', 53., -131, 13, 63)
def pinewatch(m):
    for x, y, r in ((-6, 4, 10), (-16, 20, 7), (10, -18, 8), (30, 24, 7), (28, -14, 6), (-30, -2, 6)):
        c.trodden(m, x, y, r, 'earth', 9)
    with m.at((-14, 21, 0), 14):
        house(m, 9.6, 7.4, 'board', 'cream2', ('slate', 'shingle'), 'forest', 'p_shop', 'shop')
    with m.at((-33, 10, 0), 62):
        house(m, 11., 8., 'stone', None, ('tinr', 'shingle'), 'deep', 'p_inn', 'inn')
    with m.at((9, -20, 0), 168):
        house(m, 9., 7., 'board', 'bone', ('tinr', 'tin'), 'red', 'p_clinic', 'clinic')
    for x, y, a, t, d in ((27, -11, 190, 'amber', 'teal'), (-14, -36, 215+20, 'red', 'bone'), (24, -34, 160, 'mint', 'orange'), (-20, 41, 20, 'orange', 'cream2')):
        with m.at((x, y, 0), a):
            house(m, 8.4, 6.6, 'board', t, pick(('slate', 'shingle'), ('tinr', 'tin'), ('moss', 'shingle')), d, None, 'home', rnd.random() < .5)
    with m.at((34, 27, 0), -128+180):                                              # the garage, its pumps out front
        with m.at((0, 4.6, 0)):
            hall(m, 11., 7., 3.6, 1.2, 'block', 'cream2', ('tin', 'tin'), (((3.4, 3.4), (8.8, 1.1)), (), (), ()), (((6.6, 1.2),), ((3.5, 1.4),), (), ()), high_door=3.)
            with m.at((-2.2, .6, .08), -90):
                c.van(m, 'coral', 'cream2', gone=((1, 0),))
            c.footlocker(m, 1.6, 2.8, .08, 0, 'red', 'toolbox'), b.cabinet(m, 3.4, 2.9, 0), c.shelf(m, 5.2, -.6, .08, 2., 1.9, -90, 'shelf', 'plumb'), m.loose((2.6, -1.2, .12)), m.light((0, 0, 3.2), 'service', 8.)
        for x in (-1.4, 1.4):
            m.block('Machinery', (x-.4, -2.4, 0), (x+.4, -1.9, 1.7), 'red', 'worn', .06), m.box((x-.3, -2.44, 1.05), (x+.3, -2.38, 1.5), 'black', 'water', .01), m.pipe([(x+.4, -2.2, 1.3), (x+.7, -2.3, .5), (x+.42, -2.2, .9)], .025, 'rubber', 'soft', 6)
        m.block('Deck', (-2.6, -2.8, 0), (2.6, -1.5, .16), 'concrete', 'worn', .03), m.solid('Hull', (-3.6, -4., 3.6), (3.6, -.4, 3.9)), m.box((-3.6, -4., 3.62), (3.6, -.4, 3.9), 'cream2', 'worn', .05), m.box((-3.64, -4.04, 3.7), (3.64, -3.98, 3.84), 'red', 'worn', .01)
        for x in (-2.4, 2.4):
            m.block('Rib', (x-.1, -2.25, 0), (x+.1, -2.05, 3.62), 'steel', 'metal', .02)
    with m.at((-6.5, 5., 0)):                                                      # the square: a well with a bell over it, benches, a tree
        m.lathe((0, 0, 0), [(0, 2.1), (.5, 2.1), (.56, 2.2), (.62, 2.2), (.62, 1.7), (.3, 1.7, 'ink', 'water'), (.3, 0, 'ink', 'water')], 'stonea', 'worn', 28), m.solid('Machinery', (-1.7, -1.7, 0), (1.7, 1.7, .62)), m.lathe((0, 0, .3), [(0, .3), (1.6, .22), (1.65, .8), (1.75, .85), (1.9, .3), (2.5, .1), (2.55, 0)], 'stonec', 'worn', 20)
        for i in range(4):
            a = i*pi/2+.6
            with m.at((cos(a)*4.1, sin(a)*4.1, 0), a*180/pi-90):
                m.block('Machinery', (-.9, -.2, .38), (.9, .2, .46), 'timberc', 'wood', .01), m.bar((-.7, 0, 0), (-.7, 0, .4), .08, .3, 'iron', 'metal'), m.bar((.7, 0, 0), (.7, 0, .4), .08, .3, 'iron', 'metal')
        for i in range(9):                                                        # what people left for the ones on board
            a = rnd.random()*6.3
            m.lathe((cos(a)*2.6, sin(a)*2.6, 0), [(0, .05), (.12, .05), (.16, 0)], 'cream2', 'soft', 8), m.ball((cos(a)*2.6+.2, sin(a)*2.6, .09), .06, pick('coral', 'yellow', 'white'), 'soft', 6)
        m.loose((2.4, -1.2, .04))
    with m.at((-24, -14, 0), 49):
        c.lorry(m, 'box', 'teal', open_=True)
        with m.at((0, 0, .9)):
            c.thing(m, -2.2, .5, 5, tint='orange'), m.loose((-1.4, -.4, .03))
    with m.at((4.4, -7.4, 0), 193):
        c.van(m, 'yellow', 'cream2', gone=((0, 0),), side_open=False)
    c.board(m, -21., -17.5, 'q_pine', 2.4, .72, 2.2, 40), c.board(m, 24, 14, 'q_bus', 1.4, .42, 2.3, 10, 1)
    for a, e, k in (((-20., 26.), (-26., 33.), 3), ((18., -14.), (17., -26.), 2), ((33., -7.), (34., -20.), 9), ((-8., -30.), (-4., -42.), 2)):
        c.fence(m, [a, e], 'rail', 1., (k,))
    for x, y in ((0, 14), (18, 9), (-22, 0), (2, -10), (16, 38)):
        c.pole(m, x, y, 7.4)
    for i, (x, y) in enumerate(((2., -5.), (-13., -2.), (14., 18.), (-24., 26.), (18., -26.), (-6., 34.), (38., 14.))):
        c.by_wall(m, x, y), m.loose((x+1.6, y+.6, .04))
    for i in range(6):
        c.trunk(m, -5.2+i*1.15, 10.6+.6*(i % 2), i*40, i % 3 == 0)


@place('SAWMILL', 42.)                                  # its road goes by to the north, from (46, 14) to (-46, 38)
def sawmill(m):
    c.trodden(m, 2, -4, 17, 'card', 12), c.trodden(m, -18, -10, 9, 'earth', 8), c.trodden(m, 26, -22, 9, 'earth', 8), c.trodden(m, 24, 32, 6, 'earthb', 6)
    with m.at((3, -5, 0)):                                                         # the saw hall, open to the yard on two sides
        hall(m, 26., 12., 4.6, 3., 'board', None, ('tinr', 'tin'), (((5., 4.4), (20., 1.1)), ((6., 4.4),), ((8., 4.4), (21., 1.1)), ((6., 4.4),)), (((12., 1.3), (15.5, 1.3)), (), ((14., 1.3), (17., 1.3)), ()), .08, 'timberb', high_door=3.6)
        saw_bench(m, -1., .4, .08)
        c.planks(m, 7.4, -3.4, 0, 4.2, 5, 9, .08), c.planks(m, 7.6, 3.9, 0, 4.2, 5, 6, .08), c.footlocker(m, -4., 4.9, .08, 0, 'forest', 'toolbox'), b.cabinet(m, 1.4, -5., 180), c.shelf(m, 3.8, -5.75, .08, 2., 1.9, 180, 'shelf', 'plumb')
        for i in range(5):                                                       # spare blades on the wall
            m.lathe((-3.4+i*1., 5.62, 2.5), [(0, .42), (.02, .42), (.02, 0)], 'steel' if i % 2 else 'rust', 'metal', 26, -Y)
        for x in (-8., 0, 8.):
            m.light((x, 0, 4.6), 'service', 9.)
        m.loose((2., -2.4, .12)), m.loose((-7., 3., .12)), m.loose((10.6, .2, .12))
        # the loft over one end
    conveyor(m, (17., -2., .9), (24.8, 8.2, 3.4)), heap(m, 26.4, 8.6, 3.2, 2.6, ('card', 'pale', 'timberc'), 'soft')
    with m.at((-12, -29, 0)):                                                      # the burner: a great cone of rusted plate
        m.lathe((0, 0, 0), [(0, 3.6), (6.5, 2.3), (6.55, 2.5, 'char'), (6.8, 2.5, 'char'), (6.9, 2.2, 'char'), (8.6, 1.2, 'char'), (8.65, 0, 'soot')], 'tinr', 'worn', 24)
        for i in range(24):
            a = i*pi/12
            m.bar((cos(a)*3.62, sin(a)*3.62, 0), (cos(a)*2.32, sin(a)*2.32, 6.5), .09, .06, 'rust', 'worn', ends=False)
        m.solid('Machinery', (-2.5, -2.5, 0), (2.5, 2.5, 6.8)), m.solid('Machinery', (-3.3, -1.4, 0), (3.3, 1.4, 2.5)), m.solid('Machinery', (-1.4, -3.3, 0), (1.4, 3.3, 2.5))
        m.block('Machinery', (-1., -3.9, 0), (1., -3.2, 1.9), 'char', 'worn', .05), m.box((-.7, -3.94, .3), (.7, -3.88, 1.5), 'black', 'paint', .02)
    for y in (-17., -26.):                                                         # drying sheds: a roof on posts, boards under it
        with m.at((26, y, 0)):
            for x in (-6., -2., 2., 6.):
                for s in (-2.4, 2.4):
                    m.block('Rib', (x-.1, s-.1, 0), (x+.1, s+.1, 3.), 'timberb', 'wood', .01)
                m.bar((x, -2.4, 2.95), (x, 2.4, 2.95), .14, .2, 'timberb', 'wood')
            c.gable_roof(m, -6.4, 6.4, -2.5, 2.5, 3., 1., 'tin' if y < -20 else 'tinr', 'tin', .5, .10)
            for x in (-4., 0., 4.):
                c.planks(m, x, -.9, 0, 3.4, 5, rnd.randint(5, 14)), c.planks(m, x, .9, 0, 3.4, 5, rnd.randint(3, 11)) if x else None
            c.footlocker(m, 0, .9, 0, 0, 'orange', 'toolbox'), m.loose((2., .2, .04))
    with m.at((33, -5, 0), -90):
        house(m, 8.4, 6.6, 'board', 'amber', ('slate', 'shingle'), 'forest', 'p_saw', 'home')
    for x, y, a, l, r in ((-22, 4, 8, 7., 5), (-22, -4, 8, 7., 6), (-24, -13, 4, 7., 4), (24, 33, 24, 6., 4)):
        c.timber(m, x, y, a, l, r, .24)
    with m.at((-10, 8.4, 0), 168):
        c.lorry(m, 'flat', 'forest', open_=True)
        with m.at((-1.1, 0, .9)):
            c.timber(m, 0, 0, 0, 4.2, 3, .2)
    with m.at((-13, -14, 0), 110):
        S.digger(m, 'orange', 30)
    with m.at((8, 34, 0), 0):
        c.hut(m, 5.4, 4.2, 2.4, 1.4, .3, 'log', ('moss', 'shingle'), None, 1.2, ((1.2,), (2.,)), 1.4, 'teal'), c.bunk(m, -1.6, 1.4, .3, 0, True), c.stove(m, 2., 1.3, .3, 4.4), c.footlocker(m, .3, 1.6, .3, 0, 'timberb'), m.loose((0, -.8, .34)), m.light((0, 0, 2.4), 'warm', 6.)
    for i, (x, y) in enumerate(((-6., 3.4), (18., -9.), (19., 4.), (-26., -20.), (12., -20.), (2., -20.), (34., -34.), (20., 27.))):
        c.by_wall(m, x, y), m.loose((x+1.4, y-.9, .04))
    for x, y, a in ((-7, -14, 30), (15, 6, 250), (18, -30, 140)):
        b.lamp(m, x, y, a, 2.1)
    c.pallet(m, 16, -14, 0, 10), c.pallet(m, 16, -14, .15, 14), h.drum(m, -28., 9., .7, .8, 'steel', 40)


@place('DAM HOUSE', 37., -131, 16)
def dam(m):
    c.trodden(m, -26, 12, 12, 'earthb', 10), c.trodden(m, -28, -10, 6, 'earthb', 6), c.trodden(m, 2, -30, 6, 'earth', 6)
    # the dam: across the gorge, its floor 12 m down, a road's width on top: another way over
    x0, x1, y0, y1 = -12., 44., 20., 24.
    gates = ((8., 13.), (17.5, 22.5))
    for a, e in ((x0, gates[0][0]), (gates[0][1], gates[1][0]), (gates[1][1], x1)):
        m.solid('Bulkhead', (a, y0, -13.4), (e, y1, -.3))
        n = round((e-a)/2.2)
        for i in range(n):
            for j in range(6):
                p, q = a+i*(e-a)/n, a+(i+1)*(e-a)/n
                for y, s in ((y0, -1), (y1, 1)):
                    m.box((p+.02, min(y, y+s*.12), -13.2+j*2.15+.02), (q-.02, max(y, y+s*.12), -13.2+(j+1)*2.15-.02), pick('concrete', 'concreteb', 'concrete', 'stoneb' if j < 2 else 'concrete'), 'worn', .03)
        for x in (a, e):
            m.box((x-.05, y0, -13.4), (x+.05, y1, -.3), 'concreteb', 'worn', 0.)
    m.block('Deck', (x0, y0-.4, -.3), (x1, y1+.4, .12), 'concrete', 'worn', .04)
    for y in (y0-.3, y1+.3):
        railing(m, (x0+1., y), (x1-1., y), .12, 'orange')
    for a, e in gates:                                                             # the gates, wound right up: the lake is gone
        m.block('Bulkhead', (a, y0+1.2, -3.4), (e, y0+1.6, -.3), 'rust', 'worn', .03)
        for i in range(5):
            m.bar((a+.5+i*1., y0+1.1, -3.3), (a+.5+i*1., y0+1.1, -.4), .16, .1, 'plumb', 'worn', up=Y)
        mid = (a+e)/2
        for s in (-1, 1):
            m.block('Rib', (mid+s*2.2-.2, y0+.2, .12), (mid+s*2.2+.2, y0+.6, 3.4), 'orange', 'worn', .03)
        m.bar((mid-2.4, y0+.4, 3.4), (mid+2.4, y0+.4, 3.4), .5, .5, 'orange', 'worn', r=.04), m.lathe((mid-.6, y0+.4, 2.9), [(0, .4), (1.2, .4)], 'plumb', 'metal', 14, X)
        for s in (-1.6, 1.6):
            m.tube((mid+s, y0+.4, 3.2), (mid+s, y0+1.2, -.4), .04, 'steel', 'metal', 6)
    with m.at((30., 23.2, .12)):
        c.footlocker(m, 0, 0, 0, 180, 'orange', 'toolbox'), m.loose((-3., -1.4, .04))
    with m.at((-27, 13, 0)):                                                       # the turbine hall
        hall(m, 22., 12., 6., 2., 'block', 'cream2', ('tin', 'tin'), (((5., 4.2), (17., 1.1)), ((6., 1.1),), ((11., 1.1),), ((6., 4.2),)), (((9., 1.6), (13., 1.6)), (), ((5., 1.6), (17., 1.6)), ()), .05, high_door=4.)
        for x in (-5.4, 1.6):                                                      # two generators, one opened up
            m.lathe((x, .6, .08), [(0, 2.3), (.5, 2.3), (.55, 2.05), (1.7, 2.0), (1.8, 1.8), (1.85, 1.2, 'plumb'), (2.3, 1.1, 'plumb'), (2.35, .5, 'brass'), (2.8, .4, 'brass'), (2.85, 0, 'brass')], 'teal' if x < 0 else 'orange', 'worn', 30), m.solid('Machinery', (x-1.8, -1.2, 0), (x+1.8, 2.4, 1.85)), m.solid('Machinery', (x-.8, -.2, 1.8), (x+.8, 1.4, 2.8))
            for i in range(20):
                a = i*pi/10
                m.bar((x+cos(a)*2.1, .6+sin(a)*2.1, .6), (x+cos(a)*2.06, .6+sin(a)*2.06, 1.6), .10, .05, 'deep' if x < 0 else 'rust', 'worn', up=V((cos(a), sin(a), 0)))
        m.solid('Deck', (4.8, -5.7, 3.1), (10.7, 5.7, 3.3)), m.box((4.8, -5.7, 3.12), (10.7, 5.7, 3.3), 'steel', 'deck', .01), flight(m, .6, 4.8, -5.6, -4.5, .08, 3.3, 'PosX', 'steel', 1), railing(m, (4.8, -4.4), (4.8, 5.6), 3.3)       # the control floor
        for x, y in ((5., 5.4), (5., -4.2), (10.4, 5.4)):
            m.block('Rib', (x-.1, y-.1, .08), (x+.1, y+.1, 3.12), 'plumb', 'worn', .02)
        for i in range(5):
            m.block('Machinery', (10., -4.6+i*1.5, 3.3), (10.7, -3.2+i*1.5, 5.4), 'plumb', 'worn', .03)
            for k in range(3):
                m.lathe((9.98, -3.9+i*1.5, 4.2+k*.4), [(0, .14), (.03, .14, 'cream2'), (.03, 0, 'cream2')], 'brass', 'metal', 12, -X)
        with m.at((0, 0, 3.3)):
            for y in (-3., 1.4):
                with m.at((7.4, y, 0), 90):
                    h.desk(m, 0, 0, 0)
            m.holds('cabinet', (9.98, .6, 1.), -90), m.holds('cabinet', (9.98, -3.9, 1.), -90), c.footlocker(m, 6.4, 5., 0, 0, 'deep', 'drawers'), m.loose((8.4, 3.6, .04)), m.loose((6., -1., .04))
        c.lockers(m, 9., 5.75, .08, 3, 'teal'), b.cabinet(m, 6.4, -5.2, 180), c.thing(m, -9.4, -4.4, 20, tint='steel'), h.drum(m, -9., 3.8, .8, .9, 'copper', 60), m.loose((-1.8, -3.4, .12)), m.loose((8., 0, .12)), m.light((-5., 0, 5.4), 'service', 12.), m.light((4., 0, 5.6), 'alarm', 11.), m.light((8., 2., 2.6), 'service', 7.)
    for y in (15., 11.):                                                           # the pipes from the dam to it
        m.pipe([(-10., 19.6, .8), (-11.4, y+2., .8), (-13., y, .8), (-16.2, y, .8)], .6, 'rust', 'worn', 16)
        m.solid('Machinery', (-16., y-.6, 0), (-11., y+.6, 1.4))
    m.solid('Deck', (-14.4, 9., 1.45), (-13.2, 17., 1.6)), m.box((-14.4, 9., 1.48), (-13.2, 17., 1.6), 'steel', 'deck', .01)                                                    # a bridge over them
    m.solid('Stair', (-14.4, 6.4, 0), (-13.2, 9., 1.6), 'PosY', .2), m.solid('Stair', (-14.4, 17., 0), (-13.2, 19.4, 1.6), 'NegY', .2)
    for i in range(6):
        for y in (6.4+i*.43, 19.4-(i+1)*.4):
            m.box((-14.4, y, (i+1)*.266-.05), (-13.2, y+.42, (i+1)*.266), 'steel', 'deck', .005)
    with m.at((-33, -9, 0), 48):
        house(m, 8.6, 6.8, 'stone', None, ('slate', 'shingle'), 'deep', 'p_dam', 'home')
    with m.at((-3., -30, 0), 40):                                                  # the switchyard behind wire
        for x in (-4., 0., 4.):
            m.block('Machinery', (x-.7, -.6, 0), (x+.7, .6, .2), 'concrete', 'worn', .02), m.block('Machinery', (x-.6, -.5, .2), (x+.6, .5, 1.8), 'tin', 'worn', .05)
            for i in range(3):
                for k in range(6):
                    m.lathe((x-.36+i*.36, 0, 1.8+k*.09), [(0, .05), (.03, .10), (.06, .10), (.09, .05)], 'teal', 'worn', 10)
        for x in (-6., 6.):
            m.bar((x, 0, 0), (x, 0, 7.), .3, .3, 'tin', 'metal'), m.solid('Rib', (x-.15, -.15, 0), (x+.15, .15, 4.))
        for z in (5.4, 6.8):
            m.bar((-6.6, 0, z), (6.6, 0, z), .2, .24, 'tin', 'metal')
        c.fence(m, [(-7.4, -3.), (-7.4, 3.), (7.4, 3.), (7.4, -3.), (1.4, -3.)], 'mesh', 2.1, (3,)), c.footlocker(m, 2., 1.6, 0, 0, 'amber', 'toolbox'), m.loose((-2., -1.4, .04))
    with m.at((-24, 28.6, 0), 10):
        container(m, 0, 0, 0, 'deep')
    for i, (x, y) in enumerate(((-39., 5.), (-18., 2.), (-12., 28.), (-34., 24.), (-24., -20.), (-10., -24.))):
        c.by_wall(m, x, y), m.loose((x+1.3, y+.8, .04))
    b.lamp(m, -16., 4., 70, 2.2), b.lamp(m, -9., 25.6, 200, 2.2), c.pole(m, -20., -2., 7.)


@place('RANGER STATION', 35., -93, 31)
def rangers(m):
    c.trodden(m, -10, 4, 10, 'earth', 9), c.trodden(m, 14, -12, 8, 'earth', 8), c.trodden(m, -22, -16, 5, 'earth', 5)
    with m.at((-13, 13, 0), 40):
        house(m, 11., 8., 'log', None, ('forest', 'shingle'), 'ranger', 'p_ranger', 'clinic')
    with m.at((17, -13, 0), 90):                                                   # the garage: a truck in, a truck on blocks
        hall(m, 15., 9., 3.8, 1.6, 'board', 'forest', ('tin', 'tin'), (((3.6, 1.1),), ((4.5, 1.1),), ((4.6, 3.8), (10.4, 3.8)), ()), (((7., 1.3), (11., 1.3)), (), (), ((4.5, 1.3),)), .05, high_door=3.3)
        with m.at((-2.9, .4, .08), 90):
            c.lorry(m, 'flat', 'ranger', 3.2, open_=True)
        c.footlocker(m, .4, -3.7, .08, 180, 'ranger', 'toolbox'), b.cabinet(m, 2.6, -3.8, 180), c.shelf(m, 5.4, -4.3, .08, 2.2, 1.9, 180, 'shelf', 'plumb'), c.canister(m, 6.6, -1., .08), c.canister(m, 6.6, -.5, .08, 'olive'), c.thing(m, 6.3, 1.6, 86, tint='forest'), m.loose((3.4, .4, .12)), m.loose((1., 2.8, .12)), m.light((-3., 0, 3.4), 'service', 9.), m.light((4., 0, 3.4), 'service', 9.)
    with m.at((-24, -14, 0), 200):
        S.fire_tower(m)
    with m.at((18, 24, 0), -150+180):                                              # where the crews slept
        c.hut(m, 9., 5., 2.4, 1.3, .3, 'log', ('forest', 'shingle'), None, 3., ((1.6, 4.4), (2.5,), (2., 6.4), (2.5,)), 1.6, 'ranger')
        for x in (-3.4, -1., 1.4):
            c.bunk(m, x, 1.7, .3, 0, True, pick('cloth1', 'cloth3', 'forest'))
        c.stove(m, 3.6, 1.6, .3, 4.6), c.footlocker(m, -2.2, .7, .3, 0, 'forest'), c.footlocker(m, .2, .7, .3, 0, 'ranger'), c.lockers(m, -4.35, -.8, .3, 2, 'forest', 90), m.loose((2., .2, .34)), m.light((0, 0, 2.5), 'warm', 7.)
    for i in range(4):                                                             # the kennels
        with m.at((-33+i*2.1, 1.+.2*i, 0)):
            m.block('Machinery', (-.8, 0, 0), (.8, 1.2, 1.1), 'timberc', 'wood', .02), m.box((-.3, -.02, .1), (.3, .02, .8), 'black', 'paint', .02), c.slope(m, (-1., -.2, 1.15), (1., -.2, 1.15), (1., 1.4, 1.5), (-1., 1.4, 1.5), 'forest', 'shingle')
            c.fence(m, [(-1., 0.), (-1., -2.4), (1., -2.4)], 'mesh', 1.5, (2,) if i == 1 else ())
    with m.at((5, 13, 0), 211-180):
        c.lorry(m, 'flat', 'ranger', 3.2, ((1, 1),), True)
    with m.at((4.8, -26, 0)):
        c.board(m, 0, 0, 'p_ranger', 2.4, .72, 2.2, -10)
    c.table(m, -6.4, -1.8, 20, 1.8), c.table(m, -5.4, -8., -10, 1.8), c.fire(m, -8., -4.4), c.cans(m, -6, -5, 9, 3.), m.lies('open_gun', (-6.4, -1.8, .8))
    c.mast(m, -26., 16., 14., 1.2, 'tin', True), tank(m, 27.5, 2.5, 1.3, 2.6, 'forest', 1.2)
    c.timber(m, 5.4, 25., 30, 3.6, 4, .15), c.fence(m, [(-30., -24.), (-14., -28.), (-4.4, -31.)], 'rail', 1., (4,)), c.fence(m, [(4.8, -31.), (20., -27.), (29., -16.)], 'rail', 1., (5,))
    for i, (x, y) in enumerate(((-14., -4.), (8., -20.), (11., -1.), (-20., 26.), (29., 9.), (-14., -20.))):
        c.by_wall(m, x, y), m.loose((x+1.2, y-1., .04))
    b.lamp(m, 7., -5.4, 200, 2.1), c.pole(m, -5., 24., 7.2), c.pole(m, 8., -31., 7.2)


@place('LOGGING CAMP', 38., -16, 77, 168)
def camp(m):
    c.trodden(m, -4, -14, 13, 'earthb', 12), c.trodden(m, 18, 16, 10, 'earthb', 9), c.trodden(m, -16, 18, 8, 'earthb', 7)
    for i, (x, y, a, t) in enumerate(((-24, -14, 60, 'red'), (-17, -25, 30, 'teal'), (-4, -30, 6, 'amber'))):
        with m.at((x, y, 0), a+180):
            c.hut(m, 7.6, 4.8, 2.4, 1.3, .3, 'board', ('tinr' if i % 2 else 'moss', 'tin' if i % 2 else 'shingle'), t, 2.4, ((1.5, 3.8), (2.4,), (2., 5.6), (2.4,)), 0., 'bone')
            for k, xx in enumerate((-2.7, -.5, 1.7)):
                c.bunk(m, xx, 1.7, .3, 0, True, pick('cloth1', 'cloth2', 'cloth4'))
            c.stove(m, -3.1, -.4, .3, 4.4), c.footlocker(m, -1.6, .75, .3, 0, pick('olive', 'orange')), c.footlocker(m, 3.3, -.2, .3, -90, 'timberb', 'drawers'), m.loose((.4, -.6, .34)), m.light((0, 0, 2.5), 'warm', 7.)
    with m.at((14, -20, 0), 162):                                                  # the cookhouse
        hall(m, 13., 7., 3., 1.8, 'log', None, ('moss', 'shingle'), (((4., 1.1),), ((3.5, 1.1),), (), ()), (((6.6, 1.3), (9.6, 1.3)), (), ((3., 1.3), (9., 1.3)), ((3.5, 1.3),)), .06, 'timberb')
        for x in (-3.4, -.6):
            c.table(m, x, -.6, 90, 2.2, .08)
        m.block('Machinery', (1.6, 1.8, .08), (5.8, 2.7, .95), 'steel', 'metal', .03), c.stove(m, 5.6, .4, .08, 5.2), c.shelf(m, -4.6, 3.3, .08, 2., 1.9), m.holds('cabinet', (2.6, 1.8, .5)), m.holds('cabinet', (4.6, 1.8, .5)), m.loose((3.6, 2.2, .98)), m.loose((-3.4, -.6, .88)), m.light((-3., 0, 2.8), 'warm', 8.), m.light((3.6, 0, 2.8), 'fire', 7.)
        for i in range(4):
            m.lathe((2.1+i*.9, 2.3, .95), [(0, .22), (.02, .24), (.28, .24), (.29, .21), (.05, .2), (.05, 0)], pick('steel', 'copper', 'char'), 'metal', 14)
    with m.at((16, 17, 0), 200):
        S.harvester(m)
    for x, y, a, r in ((26, 6, 10, 5), (28, 14, 60, 4), (14, 29, 100, 5), (22, 29, 100, 4)):
        c.timber(m, x, y, a, 6., r, .23)
    with m.at((-14, 20, 0), 12):                                                   # the workshop: a roof on three walls
        x0, x1, y0, y1 = -5., 5., -3., 3.
        m.block('Deck', (x0, y0, -.2), (x1, y1, .06), 'concreteb', 'worn', .02)
        for a, e in (((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))):
            c.wall(m, a, e, (.06, 3.), (), 'tin', 'tin', .1, None)
        c.shed_roof(m, x0, x1, y0, y1, 3.9, 3., 'tinr', 'tin', .4, .06), m.block('Rib', (-.12, y0+.1, .06), (.12, y0+.34, 3.8), 'timberb', 'wood', .01)
        with m.at((-2.4, 0, .06), 90):
            c.lorry(m, 'flat', 'orange', 3.2, ((0, 1), (1, 1)), True)
        c.footlocker(m, 1.6, 2.4, .06, 0, 'orange', 'toolbox'), b.cabinet(m, 3.4, 2.5, 0), c.thing(m, 3.8, -.6, 80, tint='steel'), m.loose((1.8, 0, .1)), m.light((0, 0, 2.9), 'service', 9.)
    tank(m, -26, 13.6, 1.4, 2.4, 'orange', 1.4), c.canister(m, -24., 12.4), c.canister(m, -23.6, 12.6, 0, 'olive'), c.fire(m, -8., -16., True, .8), c.board(m, 7., -8., 'p_camp', 2.2, .66, 2., 160)
    for a in range(5):
        with m.at((-8+cos(a*1.26)*2.8, -16+sin(a*1.26)*2.8, .24), a*72+90):
            m.tube((-.9, 0, 0), (.9, 0, 0), .24, 'brown', 'wood', 11), m.solid('Machinery', (-.9, -.2, -.24), (.9, .2, .2))
    c.cans(m, -8, -16, 16, 3.6)
    for i, (x, y) in enumerate(((-13., -9.), (6., -14.), (24., -13.5), (30., -1.), (-4., 12.), (-22., 25.), (16., 6.), (-30., -4.))):
        c.by_wall(m, x, y), m.loose((x+1.3, y+.8, .04))
    b.lamp(m, 7., 7., 60, 2.2), b.lamp(m, -2., -22., 300, 2.2), h.drum(m, -6.6, 27., .8, .9, 'steel', 30), c.pole(m, -8., 6.4, 7.)


@place('QUARRY', 51., -4, 121)
def quarry(m):
    c.trodden(m, -4, -14, 18, 'stoneb', 14), c.trodden(m, 24, 18, 11, 'earthb', 8), c.trodden(m, -34, 6, 9, 'earthb', 7)
    # three benches of rock round the south, a ramp up them, the pit's water at their foot
    for x0, x1, y0, z in ((-30., 30., -34., 3.2), (-24., 26., -39.5, 6.2), (-16., 20., -44., 9.)):
        cliff(m, x0, x1, y0, -50., 0 if z < 4 else z-3., z, -1)
    m.solid('Stair', (30., -39., 0), (42., -34.6, 3.2), 'NegX', .5), m.face([(30., -39., 3.2), (30., -34.6, 3.2), (42., -34.6, 0), (42., -39., 0)], Z, 'worn', 'earth')
    m.face([(30., -34.6, 3.2), (30., -34.6, -.1), (42., -34.6, -.1)], Y, 'worn', 'stoneb'), m.solid('Machinery', (30., -39., 0), (33., -34.6, 2.2))
    m.solid('Stair', (-29.6, -43.4, 3.2), (-24., -40., 6.2), 'PosX', .4), m.face([(-29.6, -43.4, 3.21), (-24., -43.4, 6.21), (-24., -40., 6.21), (-29.6, -40., 3.21)], Z, 'worn', 'earth'), m.face([(-29.6, -40., 3.2), (-24., -40., 3.2), (-24., -40., 6.2)], Y, 'worn', 'stoneb')
    m.solid('Stair', (20., -48., 6.2), (25.6, -45., 9.), 'NegX', .4), m.face([(20., -48., 9.01), (25.6, -48., 6.21), (25.6, -45., 6.21), (20., -45., 9.01)], Z, 'worn', 'earth'), m.face([(20., -45., 9.), (20., -45., 6.2), (25.6, -45., 6.2)], Y, 'worn', 'stoneb')
    c.rocks(m, -10., -31., 22, 9., .8), c.rocks(m, 16., -31., 16, 7., .7), c.rocks(m, 4., -30., 9, 4., 1.1)
    for z, x, y in ((3.2, -10., -37.4), (6.2, 8., -42.), (9., 2., -47.)):
        with m.at((x, y, z)):
            c.thing(m, 0, 0, rnd.uniform(0, 60), tint=pick('amber', 'orange')), m.loose((2., .2, .04)), c.rocks(m, -4., 0, 3, 1.2, .3)
    with m.at((10., -46.6, 9.)):
        c.hut(m, 3., 2.4, 2.1, .4, .15, 'board', ('tin', 'tin'), 'orange', .7, ((.8,), (1.2,), (), (1.2,)), door_tint='bone'), c.footlocker(m, -.7, .7, .15, 0, 'amber', 'toolbox'), m.light((0, 0, 1.9), 'alarm', 6.)
    for i in range(3):
        m.splat((-22., -22., .03+i*.004), X, Y, 7.-i*.8, ('earthb', 'stoneb', 'ink')[i], 'paint' if i < 2 else 'water', 27, i, stretch=.8, jag=.18)
    with m.at((-4, -23, 0), 250):
        S.digger(m, 'amber', -16)
    with m.at((7, -21, 0), 100):
        c.lorry(m, 'tip', 'amber', open_=True), [m.box((-3.2+k*.62, -.8+.5*(k % 3), .9), (-2.4+k*.62, .1+.4*(k % 3), 1.5), pick('stonea', 'stonec', 'stoneb'), 'worn', .2) for k in range(7)]
    crusher(m, -24., -4.)
    with m.at((24, 15, 0), 0):                                                     # who comes in is weighed
        S.weigh(m, 'tip', 'orange')
    with m.at((12, 31, 0), 6):
        house(m, 9., 7., 'block', 'cream2', ('tinr', 'tin'), 'amber', 'p_quarry', 'home')
    with m.at((34, 32, 0), -140+180):
        hall(m, 13., 8., 4.2, 1.6, 'tin', 'amber', ('tin', 'tin'), (((4., 4.2), (10.6, 1.1)), (), (), ((4., 1.1),)), ((), ((4., 1.3),), ((6.5, 1.6),), ()), .07, high_door=3.6)
        with m.at((-2.6, .4, .08), 90):
            c.lorry(m, 'tip', 'forest', 3.2, ((1, 0),))
        c.footlocker(m, 1.6, 3.2, .08, 0, 'amber', 'toolbox'), b.cabinet(m, 3.6, 3.2, 0), c.thing(m, 5.2, -.6, 80, tint='steel'), c.shelf(m, 6.3, 2., .08, 2., 1.9, -90, 'shelf', 'plumb'), m.loose((2.6, .4, .12)), m.light((0, 0, 3.8), 'service', 10.)
    with m.at((-38, 14, 0), 20):
        container(m, 0, 0, 0, 'amber', True), container(m, .6, 4.3, 4, 'teal', False, 0, True)
    with m.at((44, -20, 0), 90):
        c.pallet(m, 0, 0), c.pallet(m, 0, 0, .15, 6), c.planks(m, 2.6, 0, 80)
    tank(m, 40., 8., 1.3, 2.6, 'orange', 1.2), c.pole(m, -8., 34., 7.4), c.pole(m, 34., -12., 7.4), b.lamp(m, 14., -14., 250, 2.2), b.lamp(m, -12., -28., 60, 2.2), b.lamp(m, -30., 12., 300, 2.2)
    for i, (x, y) in enumerate(((0., -6.), (20., -10.), (30., -24.), (-14., -26.), (-38., -14.), (2., 22.), (24., 40.), (-30., 24.))):
        c.by_wall(m, x, y), m.loose((x+1.3, y+.8, .04))


def crusher(m, x, y):
    """The crusher: a hopper on legs you can climb, belts out of it to three heaps."""
    with m.at((x, y, 0)):
        for sx in (-1, 1):
            for sy in (-1, 1):
                m.block('Rib', (sx*3.-.25, sy*2.4-.25, 0), (sx*3.+.25, sy*2.4+.25, 5.), 'plumb', 'worn', .03)
            m.bar((sx*3., -2.4, .6), (sx*3., 2.4, 4.6), .2, .2, 'plumb', 'worn'), m.bar((sx*3., 2.4, .6), (sx*3., -2.4, 4.6), .2, .2, 'plumb', 'worn')
        for lo, hi in (((-4., -3.4), (4., -1.9)), ((-4., 1.9), (4., 3.4)), ((-4., -1.9), (-2.2, 1.9)), ((2.2, -1.9), (4., 1.9))):
            m.solid('Deck', (*lo, 4.95), (*hi, 5.1)), m.box((*lo, 4.98), (*hi, 5.1), 'steel', 'deck', .01)
        for a, e in (((-4., -3.4), (4., -3.4)), ((-4., 3.4), (4., 3.4)), ((-4., -3.4), (-4., 3.4)), ((4., -1.9), (4., 3.4))):
            railing(m, a, e, 5.1, 'amber')
        for s, o in ((-1, -Y), (1, Y)):                                             # the hopper
            q = [V((-2.8, s*2.4, 7.2)), V((2.8, s*2.4, 7.2)), V((1.2, s*.8, 4.4)), V((-1.2, s*.8, 4.4))]
            m.face(q, o, 'worn', 'amber', X), m.face([p-o*.1 for p in q], -o, 'worn', 'rust', X), m.solid('Machinery', (-2.2, min(s*1.2, s*2.), 4.4), (2.2, max(s*1.2, s*2.), 7.2))
        for s, o in ((-1, -X), (1, X)):
            q = [V((s*2.8, -2.4, 7.2)), V((s*2.8, 2.4, 7.2)), V((s*1.2, .8, 4.4)), V((s*1.2, -.8, 4.4))]
            m.face(q, o, 'worn', 'amber', Y), m.face([p-o*.1 for p in q], -o, 'worn', 'rust', Y), m.solid('Machinery', (min(s*1.4, s*2.4), -2., 4.4), (max(s*1.4, s*2.4), 2., 7.2))
        for _ in range(12):
            p, q = rnd.uniform(-1.5, 1.5), rnd.uniform(-1.2, 1.2)
            m.box((p-.4, q-.35, 5.8), (p+.4, q+.35, 6.6), pick('stonea', 'stoneb', 'stonec'), 'worn', .16)
        m.block('Machinery', (-1.5, -1.2, 2.2), (1.5, 1.2, 4.4), 'forest', 'worn', .08), m.lathe((1.5, 0, 3.3), [(0, 1.0), (.3, 1.0), (.3, .8), (.1, .7), (.1, .15), (.45, .15), (.46, 0)], 'plumb', 'metal', 22, X), m.lathe((-1.5, 0, 3.3), [(0, 1.0), (.3, 1.0), (.3, .8), (.1, .7), (.1, .15), (.45, .15), (.46, 0)], 'plumb', 'metal', 22, -X)
        flight(m, 4., 10.4, -3.3, -2.2, 0, 5.1, 'NegX', 'steel', 2)
        with m.at((0, 0, 5.1)):
            c.footlocker(m, -3.1, 2.7, 0, 0, 'amber', 'toolbox'), m.loose((3.2, 2.6, .04))
        b.cabinet(m, 0, 3., 0), m.loose((-2., 0, .04)), m.light((0, 0, 1.9), 'service', 7.)
    conveyor(m, (x-1.4, y+.4, 1.6), (x-11., y+4., 4.6)), heap(m, x-12.4, y+4.6, 3.8, 3.4)
    conveyor(m, (x-.6, y-1.2, 1.6), (x-7., y-9.6, 4.2)), heap(m, x-7.8, y-10.8, 3.6, 3.0, ('stonec', 'sand', 'stonec'))
    conveyor(m, (x+.4, y+1.4, 1.6), (x+3., y+13., 4.8)), heap(m, x+3.2, y+14.6, 3.6, 3.4, ('stoneb', 'stonea'))


@place('RIDGE STATION', 38., -90)
def ridge(m):
    c.trodden(m, 0, 2, 12, 'earth', 9), c.trodden(m, 18, 12, 8, 'earth', 6), c.trodden(m, -20, 10, 8, 'earth', 6)
    with m.at((-1, 21, 0)):                                                        # the listening room, its floors joined inside
        house(m, 13., 9., 'block', 'cream2', ('tin', 'tin'), 'orange', 'p_ridge', 'clinic')
        with m.at((0, 0, .35)):
            for i in range(3):
                m.block('Machinery', (-5.9, -3.6+i*1.2, 0), (-5.3, -2.5+i*1.2, 2.), 'plumb', 'worn', .03), m.holds('cabinet', (-5.3, -3.05+i*1.2, 1.), 90) if i % 2 == 0 else None
    for x, y, r, t in ((-22, 14, 4.2, 'cream2'), (21, 20, 3.2, 'bone')):            # radomes, their panels showing
        m.lathe((x, y, 0), [(0, r*.72), (2.2, r*.72)], 'concrete', 'worn', 24), m.solid('Machinery', (x-r*.66, y-r*.66, 0), (x+r*.66, y+r*.66, 2.2+r*1.3))
        for j in range(8):
            for i in range(16):
                f = lambda i, j: V((x+r*sin(radians(140-j*17.5))*cos(i*pi/8+(j % 2)*pi/16), y+r*sin(radians(140-j*17.5))*sin(i*pi/8+(j % 2)*pi/16), 2.2+r*.766+r*cos(radians(140-j*17.5))))
                for q in ([f(i, j), f(i+1, j), f(i+(j % 2), j+1)], [f(i+1, j), f(i+(j % 2)+1, j+1), f(i+(j % 2), j+1)]):
                    o = sum(q, V((0, 0, 0)))/3-V((x, y, 2.2+r*.766))
                    if o.length < .1 or (q[1]-q[0]).cross(q[2]-q[0]).length < 1e-4:
                        continue
                    if rnd.random() < .05 and t == 'bone':
                        m.face(q, o, 'paint', 'black')
                        continue
                    m.n += 1
                    m.face(q, o, 'worn', t, k=rnd.uniform(.86, 1.02))
        m.block('Machinery', (x-.6, y-r*.72-.3, 0), (x+.6, y-r*.6, 2.05), 'orange', 'worn', .03), m.holds('locker', (x, y-r*.72-.3, 1.))
    c.mast(m, 13., 30., 30., 2.4, 'orange', True)
    for i in range(5):
        a = i*1.3
        m.lathe((13+cos(a)*.7, 30+sin(a)*.7, 10.+i*3.6), [(0, .8), (.4, .8), (.42, .74, 'cream2'), (.42, 0, 'cream2')], 'bone', 'worn', 20, V((cos(a), sin(a), 0)))
    for a in (0, 2.1, 4.2):
        m.tube((13, 30, 26.), (13+cos(a)*9., 30+sin(a)*6., .2), .03, 'steel', 'metal', 5)
    dish(m, 23., -3., 6.4)
    with m.at((-24, -8, 0), 90):                                                   # the generators
        hall(m, 11., 7., 3.4, 1.2, 'block', 'concrete', ('tin', 'tin'), (((3., 3.2), (8.6, 1.1)), (), (), ()), (((6., 1.2),), ((3.5, 1.3),), (), ((3.5, 1.3),)), .06, high_door=2.8)
        for x in (-2.8, .6):
            with m.at((x, .9, .08)):
                m.block('Machinery', (-1.2, -.6, 0), (1.2, .6, .3), 'plumb', 'worn', .02), m.block('Machinery', (-1.1, -.5, .3), (.3, .5, 1.5), 'amber', 'worn', .06), m.lathe((.3, 0, .9), [(0, .45), (.7, .45), (.75, .3)], 'plumb', 'worn', 18, X), m.tube((-.6, 0, 1.5), (-.6, 0, 3.), .09, 'soot', 'metal', 10)
        b.cabinet(m, 3.4, 2.8, 0), c.footlocker(m, 4.6, 1., .08, -90, 'amber', 'toolbox'), m.loose((2.6, -.8, .12)), m.light((0, 0, 3.), 'alarm', 9.)
    with m.at((12, -20, 0), 80):
        c.hut(m, 8., 5., 2.4, 1.2, .3, 'board', ('tinr', 'tin'), 'teal', 2.4, ((1.5, 4.), (2.5,), (2., 6.), (2.5,)), 1.4, 'orange'), c.bunk(m, -2.8, 1.8, .3), c.bunk(m, -.4, 1.8, .3, 0, True, 'cloth4'), c.table(m, 2.4, 1., 0, 1.4, .3), c.shelf(m, -3.8, -1., .3, 1.6, 1.8, 90), c.footlocker(m, -1.6, .8, .3, 0, 'olive'), m.loose((2.4, 1., 1.09)), m.light((0, 0, 2.5), 'warm', 7.)
    with m.at((-10, -22, 0), 100):
        c.van(m, 'bone', 'orange', gone=((1, 1),))
    tank(m, -31., 1., 1.2, 2.4, 'amber', 1.1), c.fence(m, [(-6., -35.), (-22., -29.), (-33., -14.)], 'mesh', 2.2, (3, 9)), c.fence(m, [(6., -35.), (22., -29.), (33., -14.)], 'mesh', 2.2, (7,)), c.board(m, 6., -30., 'p_ridge', 2.4, .72, 2.2)
    for i, (x, y) in enumerate(((-8., 9.), (9., 6.), (-13., -4.), (28., 11.), (6., -12.), (-14., 27.), (-30., 16.))):
        c.by_wall(m, x, y), m.loose((x+1.3, y+.8, .04))
    b.lamp(m, 7., -4., 100, 2.1), b.lamp(m, -10., 4., 40, 2.1), h.drum(m, 14., 8., .9, .9, 'copper', 30)


def dish(m, x, y, r):
    """A dish that once followed her: it still looks where she came from."""
    with m.at((x, y, 0)):
        m.block('Machinery', (-2.4, -2.4, -.2), (2.4, 2.4, .5), 'concrete', 'worn', .05), m.lathe((0, 0, .5), [(0, 1.7), (3.4, 1.2), (3.6, 1.5), (4.2, 1.5), (4.3, .8)], 'bone', 'worn', 24), m.solid('Machinery', (-1.2, -1.2, .5), (1.2, 1.2, 4.7)), m.block('Machinery', (-.5, -1.82, .5), (.5, -1.3, 2.3), 'orange', 'worn', .03)
        for s in (-1, 1):
            m.bar((s*1.4, 0, 4.2), (s*1.4, 0, 6.6), .5, .9, 'plumb', 'worn', r=.05)
        with m.at((0, 0, 6.4), 30, 0, 0):
            n, rings = 28, 6
            up = V((0, -.62, .785)).normalized()
            e = X
            f = up.cross(e)
            at = lambda i, k: (e*cos(i*2*pi/n)+f*sin(i*2*pi/n))*(r*k/rings)+up*(.9+.036*(r*k/rings)**2)
            for k in range(rings):
                for i in range(n):
                    q = [at(i, k), at(i, k+1), at(i+1, k+1), at(i+1, k)] if k else [at(i, 0), at(i, 1), at(i+1, 1)]
                    if k > 2 and rnd.random() < .04:
                        continue
                    m.n += 1
                    m.face([p+up*.03 for p in q], up, 'worn', 'cream2', k=rnd.uniform(.9, 1.)), m.face([p-up*.03 for p in q], -up, 'worn', 'plumb', k=.75)
            for i in range(0, n, 2):
                m.bar(up*.2, at(i, 4)-up*.08, .10, .12, 'plumb', 'metal', ends=False), m.bar(at(i, 4)-up*.08, at(i, rings)-up*.06, .08, .08, 'plumb', 'metal', ends=False)
            for i in (3, 12, 21):
                m.bar(at(i, 5), up*5.6, .10, .10, 'orange', 'worn', ends=False)
            m.tube(up*5.1, up*6.1, .4, 'orange', 'worn', 14), m.bar((-1.7, 0, 0), (1.7, 0, 0), .5, .5, 'plumb', 'worn', r=.05)
        m.holds('locker', (0, -1.82, 1.4))
    c.thing(m, x+3.4, y-1., 60), m.loose((x-3.2, y-1.6, .04))


@place('THE LISTENER', 20.)
def listener(m):
    """What was sent ahead of them, in the crater it made (z 0 is the crater's glass floor; the rim is 8 m up at 35 m).
    It is nobody's ship: one smooth curve, no plates, no rivets, no letters. A seam in its low flank stands open."""
    tilt, yaw, long, thick, n, k = radians(28), 25., 26., 4., 14, 9
    glowing = (.42, 1., .80)
    r_ = lambda s: thick*max(0., 1-abs(2*s/long-1)**2.6)**.62
    P = lambda s, a, q=0.: V((s-long/2, (r_(s)+q)*sin(a), (r_(s)+q)*cos(a)))
    ax, up = V((cos(tilt), 0, sin(tilt))), V((-sin(tilt), 0, cos(tilt)))
    at = lambda s, a, q=0.: ax*P(s, a, q).x+Y*P(s, a, q).y+up*P(s, a, q).z+Z*4.1
    # the way in: through the south flank, onto a level floor inside
    dx, dw, z0, z1, x0, x1, half = -2.6, .85, .6, 3.4, -6., .6, 2.
    gate = lambda p: p.y < 0 and abs(p.x-dx) < dw+.05 and p.z < 3.05
    with m.at((0, 0, 0), yaw):
        fine, turn = 72, 84
        for i in range(fine):
            for j in range(turn):
                s0, s1, a0, a1 = i*long/fine, (i+1)*long/fine, j*2*pi/turn, (j+1)*2*pi/turn
                q = [at(s0, a0), at(s1, a0), at(s1, a1), at(s0, a1)]
                mid = sum(q, V((0, 0, 0)))/4
                if gate(mid) or mid.z < -.6:
                    continue
                o = (mid-ax*(ax.dot(mid-Z*4.1))-Z*4.1).normalized()
                # one skin: the texture runs on from face to face, and the soot fades up from the ground, no edge anywhere
                uv = [(s/S.h.fk.TILE*.5, a*thick/S.h.fk.TILE*.5) for s, a in ((s0, a0), (s1, a0), (s1, a1), (s0, a1))]
                soot = [.30+.68*min(1., max(0., (e.z+.5-.7*sin(j_*2*pi/turn*3)-.4*sin(e.x*1.3))/2.6))**.8 for e, j_ in zip(q, (j, j, j+1, j+1))]
                keep = [w_ for w_, p in enumerate(q) if all((p-e).length > 1e-3 for e in q[:w_])]
                if len(keep) < 3:
                    continue
                seam = j in (0, turn//3, 2*turn//3) and fine*.18 < i < fine*.88
                m.face([q[e] for e in keep], o, 'glow' if seam else 'shell', glowing if seam else 'white', ax, None if seam else [uv[e] for e in keep], 1. if seam else [soot[e] for e in keep])
        for i in range(k):                                                        # what of it is solid: tiles round a hollow
            for j in range(n):
                s0, s1, a0, a1 = i*long/k, (i+1)*long/k, j*2*pi/n, (j+1)*2*pi/n
                q = [at(max(.15, s0), a0), at(min(long-.15, s1), a0), at(min(long-.15, s1), a1), at(max(.15, s0), a1)]
                mid = sum(q, V((0, 0, 0)))/4
                if mid.z < -1.5 or (mid.y < -2. and abs(mid.x-dx) < 1.6+dw and mid.z < 3.6):
                    continue
                u = ((q[1]+q[2])-(q[0]+q[3])).normalized()
                v = (q[3]+q[2]-q[0]-q[1])
                wide = v.length/2
                v = (v-u*v.dot(u)).normalized()
                if u.cross(v).dot(mid-Z*4.1) < 0:
                    v = -v
                m.solid_in('Hull', (-long/k/2-.05, -wide/2-.1, -.35), (long/k/2+.05, wide/2+.1, 0), mid, u, v)
        # beside the way in the flank is thick: two jambs and a lintel, and the glow in the edge of the cut
        for s in (-1, 1):
            lo, hi = sorted((dx+s*dw, dx+s*(dw+1.5)))
            m.solid('Hull', (lo, -3.7, 0), (hi, -half, 3.4))
            m.box((min(dx+s*dw, dx+s*(dw+.12)), -3.78, z0-.1), (max(dx+s*dw, dx+s*(dw+.12)), -half+.1, 3.0), 'cream2', 'shell', .05), m.box((min(dx+s*(dw-.02), dx+s*(dw+.02)), -3.2, z0+.1), (max(dx+s*(dw-.02), dx+s*(dw+.02)), -3.1, 2.9), glowing, 'glow', 0.)
        m.solid('Hull', (dx-dw, -3.7, 2.95), (dx+dw, -half, 3.6)), m.box((dx-dw-.1, -3.76, 2.95), (dx+dw+.1, -half+.1, 3.1), 'cream2', 'shell', .05)
        m.solid('Deck', (dx-dw, -3.95, 0), (dx+dw, -half, z0)), m.box((dx-dw, -3.95, .3), (dx+dw, -half+.05, z0), 'cream2', 'shell', .06), m.solid('Stair', (dx-dw, -4.9, 0), (dx+dw, -3.95, z0), 'PosY', .3)
        for i in range(2):                                                        # the crew's own two steps, of crate wood
            m.box((dx-dw, -4.9+i*.48, 0), (dx+dw, -4.42+i*.48, .3+i*.28), 'timberc', 'wood', .015)
        with m.at((dx+dw+1.35, -4.1, 0), -14, 0, 9):                               # the leaf that closed it, stood aside
            m.solid('Bulkhead', (-.8, -.12, 0), (.8, .12, 2.5)), m.box((-.8, -.1, 0), (.8, .1, 2.5), 'white', 'shell', .1), m.box((-.03, -.115, .3), (.03, -.10, 2.2), glowing, 'glow', 0.)
        # the room: ribs like the inside of a shell, a level floor
        m.solid('Deck', (x0, -half, .2), (x1, half, z0)), m.box((x0, -half, .5), (x1, half, z0), 'ice', 'shell', .02), m.solid('Hull', (x0, -half, z1), (x1, half, z1+.2))
        for lo, hi in (((x0-.2, -half, 0), (x0, half, z1)), ((x1, -half, 0), (x1+.2, half, z1)), ((x0, half, 0), (x1, half+.2, z1)), ((x0, -half-.2, 0), (dx-dw, -half, z1)), ((dx+dw, -half-.2, 0), (x1, -half, z1))):
            m.solid('Hull', lo, hi)
        ribs = 11
        arch = lambda x, i, q=0.: V((x, (half-q)*(-1 if i < 4 else 1)*(1, 1, .93, .62, .62, .93, 1, 1)[i], (z0, 1.7, 2.6, z1-q, z1-q, 2.6, 1.7, z0)[i]))
        for i in range(ribs):
            x, e = x0+(x1-x0)*i/ribs, x0+(x1-x0)*(i+1)/ribs
            for j in range(7):
                if j < 2 and abs((x+e)/2-dx) < dw+.1:
                    continue
                q = [arch(x+.03, j, -.06), arch(e-.03, j, -.06), arch(e-.03, j+1, -.06), arch(x+.03, j+1, -.06)]
                o = V((0, 0, 2.))-V((0, (q[0].y+q[2].y)/2, (q[0].z+q[2].z)/2))
                m.face(q, o.normalized(), 'shell', 'white' if i % 2 else 'ice', X), m.bar(arch(e, j, -.02), arch(e, j+1, -.02), .10, .12, 'cream2', 'shell', ends=False) if abs(e-dx) > dw+.1 or j > 1 else None
            if i % 3 == 1:
                m.box((x+.1, -.05, z1-.02), (e-.1, .05, z1+.05), glowing, 'glow', 0.)
        for x, o in ((x0, X), (x1, -X)):
            m.face([(x, -half, z0), (x, half, z0), (x, half, z1), (x, -half, z1)], o, 'shell', 'cream2', Y)
        for x, y, a in ((-4.9, 1.2, 0), (-.7, 1.2, 0)):                             # two ark caches: eggs in cradles
            with m.at((x, y, z0), a):
                m.solid('Machinery', (-.62, -.42, 0), (.62, .5, 1.25)), m.lathe((0, 0, 0), [(0, .62), (.10, .60), (.22, .40), (.26, .40)], 'plumb', 'shell', 26)
                m.lathe((0, 0, .24), [(0, .30), (.12, .46), (.36, .54), (.62, .50), (.84, .36), (.96, .18), (1.0, 0)], 'white', 'shell', 30), m.lathe((0, 0, .58), [(0, .546), (.03, .552), (.06, .546)], glowing, 'glow', 30)
                for i in range(5):
                    f = i*2*pi/5+.3
                    m.pipe([(cos(f)*.6, sin(f)*.6, .02), (cos(f)*.72, sin(f)*.72, .4), (cos(f)*.58, sin(f)*.58, .8)], .035, 'brass', 'metal', 7)
                m.holds('seed_vault', (0, -.55, .7))
        with m.at((-5.6, -.5, z0), 90):                                            # an ear: rods that still hum, and what the crew left before it
            for i in range(9):
                m.tube((-.9+i*.22, 0, 0), (-.9+i*.22, 0, 1.+.7*sin(i*pi/8)), .03, 'brass', 'metal', 8), m.ball((-.9+i*.22, 0, 1.04+.7*sin(i*pi/8)), .055, glowing, 'glow', 9)
            m.solid('Machinery', (-1., -.1, 0), (1., .1, 1.6))
        m.loose((-3.4, 1.4, z0+.04)), m.loose((-.2, -1.2, z0+.04)), m.loose((-4.4, -1.2, z0+.04)), m.light((dx, 0, 3.), 'pod', 7.)
        # three swept fins at the high end
        for i in range(3):
            a = i*2*pi/3+.5
            d = up*cos(a)+Y*sin(a)
            side = ax.cross(d).normalized()
            pts = [(15.5, r_(15.5)-.2), (22.8, r_(22.8)-.2), (25.8, 5.6), (24.3, 6.9)]
            ps = [Z*4.1+ax*(s-long/2)+d*q for s, q in pts]
            for s in (-1, 1):
                m.face([p+side*s*(.16 if e < 2 else .04) for e, p in enumerate(ps)], side*s, 'shell', 'white', ax)
            for e in range(4):
                p, q = ps[e], ps[(e+1) % 4]
                w0, w1 = (.16 if e < 2 else .04), (.16 if (e+1) % 4 < 2 else .04)
                c0 = sum(ps, V((0, 0, 0)))/4
                m.face([p-side*w0, q-side*w1, q+side*w1, p+side*w0], ((p+q)/2-c0).normalized(), 'glow' if e == 3 else 'shell', glowing if e == 3 else 'white')
            m.solid_in('Hull', (-3.6, -.15, -1.9), (3.6, .15, 1.6), Z*4.1+ax*(21.2-long/2)+d*(r_(21.2)+1.4), ax, side)
    # the glass it threw up: three ridges of shards to fight from, and splinters all over
    for a0, r0, l in ((-150, 12.5, 7.), (-35, 13.5, 8.), (95, 12.8, 7.)):
        a = radians(a0)
        with m.at((cos(a)*r0, sin(a)*r0, 0), a0+90):
            for i in range(round(l*2.6)):
                x = -l/2+(i+.5)*l/round(l*2.6)
                big = 1.25*(1-.35*abs(2*x/l))*rnd.uniform(.8, 1.1)
                with m.at((x, rnd.uniform(-.25, .25), -.1), rnd.uniform(-30, 30), rnd.uniform(-18, 18), rnd.uniform(-34, -10)):
                    e = rnd.uniform(.22, .42)
                    ps = [V((-e, -.16, 0)), V((e, -.16, 0)), V((e*.8, .16, 0)), V((-e*.8, .16, 0))]
                    tip = [V((rnd.uniform(-.5, 0)*e, -.05, big)), V((rnd.uniform(0, .6)*e, .05, big*rnd.uniform(.75, .95)))]
                    for q, o in (([ps[0], ps[1], tip[1], tip[0]], -Y), ([ps[2], ps[3], tip[0], tip[1]], Y), ([ps[1], ps[2], tip[1]], X), ([ps[3], ps[0], tip[0]], -X)):
                        m.face(q, o, 'water', pick('ink', 'tidal', 'plumb'), k=rnd.uniform(.8, 1.1))
            m.solid('Machinery', (-l/2, -.4, 0), (l/2, .4, 1.05))
    for i in range(90):
        a, r = rnd.uniform(0, 2*pi), rnd.uniform(6., 19.)
        with m.at((cos(a)*r, sin(a)*r, 0), rnd.uniform(0, 360), rnd.uniform(-20, 20), rnd.uniform(-30, 30)):
            e = rnd.uniform(.08, .34)
            for q, o in (([(-e*.5, 0, 0), (e*.5, 0, 0), (0, .03, e*2)], -Y), ([(e*.5, 0, 0), (-e*.5, 0, 0), (0, .03, e*2)], Y)):
                m.face(q, o, 'water', pick('ink', 'tidal'))
    for i in range(22):                                                           # cracks running out from it
        a, r = i*2*pi/22+rnd.uniform(-.1, .1), 5.
        p = V((cos(a)*r, sin(a)*r, .012))
        while r < 18.5:
            r, a = r+rnd.uniform(1., 2.4), a+rnd.uniform(-.12, .12)
            q = V((cos(a)*r, sin(a)*r, .012))
            d = (q-p).cross(Z).normalized()*.03
            m.face([p-d, q-d*.6, q+d*.6, p+d], Z, 'glow' if i % 5 == 0 and r < 12 else 'paint', glowing if i % 5 == 0 and r < 12 else 'black')
            p = q
    # who found it: the recovery crew's work site, south of it
    c.KIT[:] = ['bench', 'gun', 'trolley', 'barrels']
    for x, y, a, l in ((-5., -11.4, 30, 2.6), (6.4, -9.6, 150, 2.6), (13., 6., 230, 2.4), (-13.5, 5., -50, 2.4)):
        b.lamp(m, x, y, a, l)
    with m.at((-9.4, -13.4, 0), 24):
        c.tent(m, 0, 0, 0, 'tarp'), c.table(m, 3., .4, 90, 1.6), m.lies('open_gun', (3., .4, .8))
    with m.at((4.6, -15., 0), 172):
        c.lorry(m, 'flat', 'orange', 3.2, open_=True)
    for x, y, a in ((-2.6, -14.6, 6), (1.4, -8.4, 200), (10.6, -9.4, 60), (-14.6, -5.6, 80)):
        c.thing(m, x, y, a), m.loose((x+1.5, y+.7, .04))
    with m.at((10.2, 1.2, 0), 25):                                                 # their scaffold to its high end: what they cut there is gone
        for z in (3., 6.):
            m.block('Deck', (-1.6, -2.6, z-.14), (1.6, 2.6, z), 'timberc', 'wood', .01)
        for x in (-1.55, 1.55):
            for y in (-2.55, 2.55):
                m.block('Scaffold', (x-.05, y-.05, 0), (x+.05, y+.05, 7.1), 'steel', 'metal', .01)
        for z0_, s, x0_ in ((0., 1, 1.75), (3., -1, 2.85)):                         # side by side: headroom all the way up
            m.solid('Stair', (x0_, -2.6, z0_), (x0_+1., 2.6, z0_+3.), 'PosY' if s > 0 else 'NegY', .2)
            for i in range(12):
                y = -2.6+(i if s > 0 else 11-i)*5.2/12
                m.box((x0_, y, z0_+(i+1)*.25-.05), (x0_+1., y+.45, z0_+(i+1)*.25), 'steel', 'deck', .005)
            for x in (x0_, x0_+1.):
                m.bar((x, -2.6*s, z0_+.1), (x, 2.6*s, z0_+2.95), .05, .18, 'orange', 'worn')
            z, a, e = z0_+3., min(s*2.6, s*3.7), max(s*2.6, s*3.7)                   # and a landing to turn on
            m.block('Deck', (-1.6, a, z-.14), (3.85, e, z), 'timberc', 'wood', .01), railing(m, (-1.6, s*3.65), (3.85, s*3.65), z, 'orange'), railing(m, (3.8, a), (3.8, e), z, 'orange')
            for x in (-1.55, 3.8):
                m.block('Scaffold', (x-.05, s*3.65-.05, 0), (x+.05, s*3.65+.05, z+1.05), 'steel', 'metal', .01)
        with m.at((-.6, .2, 6.)):
            c.THINGS['repair'](m), m.loose((.9, 1.2, .04))
        for y in (-2.55, 2.55):
            m.bar((-1.55, y, .2), (1.55, y, 2.8), .05, .05, 'steel', 'metal'), m.bar((1.55, y, 3.1), (-1.55, y, 5.8), .05, .05, 'steel', 'metal')
    h.drum(m, 13.6, -4.4, .9, .9, 'orange', 30), h.drum(m, -11.8, -9.4, .7, .8, 'copper', 80)
    m.pipe([(13.6, -4.4, .1), (10., -5.6, .05), (4., -6.2, .05), (-.6, -5.8, .05), (-1.4, -4.6, .3)], .035, 'orange', 'soft', 7), m.pipe([(-11.8, -9.4, .1), (-8., -7.4, .05), (-4.6, -6.6, .05), (-3., -5.2, .1)], .03, 'copper', 'soft', 7)
    for i in range(6):                                                            # markers round what they would not walk on
        a = radians(-120+i*14)
        m.bar((cos(a)*9., sin(a)*9., 0), (cos(a)*9., sin(a)*9., .9), .03, .03, 'orange', 'worn'), m.box((cos(a)*9.-.01, sin(a)*9., .66), (cos(a)*9.+.01, sin(a)*9.+.26, .88), 'red', 'soft', 0.)


# ------------------------------------------------------------------------------------------------ files, pictures, checks
def check(made):
    """Says what stands in a road, and what stands off the flat ground."""
    for (n, _, _, r, roads), (_, _, solids, loot, lamps) in made:
        bad, off = {}, 0
        for s in solids:
            u, v = V(s['u']), V(s['v'])
            mid = V([(p+q)/2 for p, q in zip(s['lo'], s['hi'])])
            o = V(s['o'])+u*mid.x+v*mid.y+u.cross(v)*mid.z
            e = V([(q-p)/2 for p, q in zip(s['lo'], s['hi'])])
            wv = u.cross(v)
            low = o.z-abs(u.z)*e.x-abs(v.z)*e.y-abs(wv.z)*e.z
            top = o.z+abs(u.z)*e.x+abs(v.z)*e.y+abs(wv.z)*e.z
            far = 0
            for i in range(5):
                for j in range(5):
                    p = o+u*e.x*(i/2-1)+v*e.y*(j/2-1)
                    far = max(far, hypot(p.x, p.y))
                    if top > .4 and low < 2.4:
                        for a in roads:
                            d = V((cos(radians(a)), sin(radians(a)), 0))
                            t = p.x*d.x+p.y*d.y
                            if t > 0 and abs(p.x*d.y-p.y*d.x) < 2.6 and hypot(p.x, p.y) < r:
                                k = (a, round(p.x/3)*3, round(p.y/3)*3)
                                bad[k] = s['role']
            off += far > r+4 and low < .5
        print(f'  {n}: {len(solids)} solids, {sum(not c.lies(q[0]) for q in loot)} boxes, {sum(c.lies(q[0]) for q in loot)} loose, {len(lamps)} lamps, {off} off the flat ground'+(', IN A ROAD: '+'; '.join(f'{k[1]},{k[2]} {v}' for k, v in sorted(bad.items())) if bad else ''))


def shots(sites):
    h.SHOTS = {}
    for (n, _, _, r, _), o in sites:
        h.SHOTS[n] = ((o.x-r*.62, o.y-r*.98, r*.52), (o.x, o.y+r*.05, 1.), 24)
        h.SHOTS[n+'_low'] = ((o.x+r*.55, o.y-r*.30, 1.7), (o.x-r*.3, o.y+r*.2, 3.), 20)


if __name__ == '__main__':
    S.run(PLACES, prints(), 'places', check, shots, 260.)
