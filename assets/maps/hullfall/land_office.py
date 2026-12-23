"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/land_office.py -- --shots <folder> [names...] [--power]
With nothing after it, it writes land_office.blend and the game's land_office.glb, in the hub's own frame.

The land office, where every passenger chose a plot. Where each thing stands is in land_office_places.py; the shell and the small things are
room_set.py's.
"""
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parent))
import land_office_places as pl
import room_set as rs
from room_set import *                                                           # noqa: F403
from room_kit import part

R = Room(pl, 'Office')
cream2, blue, inox = R.coat('Cream', 'Blue', 'Steel')
wood = k.finish(R.sheets['Wood'], 1.2)
W, D, H = pl.W, pl.D, pl.H
gold, green, red, straw, earth = k.flat('Gold', pl.GOLD, .42, .3), k.flat('Shade', (.13, .33, .27), .3), k.flat('Pin', (.82, .27, .18), .35), k.flat('Straw', (.62, .52, .30), .9), k.flat('Earth', (.27, .20, .15), .95)
WL = R.shell(cream2, blue, rim=gold)
R.above()
g = R.g


def roll(a, b, r=.028, mat=paper, band=red):
    """A rolled plan with its band."""
    a, b = Vector(a), Vector(b)
    rod(a, b, r, mat, 14), rod(a.lerp(b, .46), a.lerp(b, .54), r*1.06, band, 14)
    for p, q in ((a, b), (b, a)):
        d = (p-q).normalized()
        rod(p, p+d*.0008, r*.62, tar, 12)


def the_map():
    """The valley in relief behind a rail, pins in every plot somebody took, a brass lamp trough over it."""
    x0, x1, z0, z1 = pl.MAP
    p, w, h = WL['N'], x1-x0, z1-z0
    n, m = 120, 36
    u, v = np.meshgrid(np.linspace(0, 1, n), np.linspace(0, 1, m), indexing='ij')
    z, dist = pl.rise(np, u, v)
    at = lambda a, b, out=0.: p.p(x0+a*w, .045+.085*float(pl.rise(np, np.float64(a), np.float64(b))[0])+out, z0+b*h)
    vs = [p.p(x0+u[i, j]*w, .045+.085*z[i, j], z0+v[i, j]*h) for i in range(n) for j in range(m)]
    k.mesh(vs, [(i*m+j, (i+1)*m+j, (i+1)*m+j+1, i*m+j+1) for i in range(n-1) for j in range(m-1)], R.sheets['Valley'], [(u[i, j], v[i, j]) for i in range(n) for j in range(m)], smooth=True)
    k.ring(rrect(x0, z0, x1, z1, .05), rrect(x0-.075, z0-.075, x1+.075, z1+.075, .09), p.p(0, 0, 0), p.d, UP, .165, 0, wood, .010)
    k.ring(rrect(x0+.004, z0+.004, x1-.004, z1-.004, .046), rrect(x0-.014, z0-.014, x1+.014, z1+.014, .06), p.p(0, 0, 0), p.d, UP, .172, .15, gold, .002)
    R.board('YOUR VALLEY', p.p((x0+x1)/2, .02, z1+.215), p.n, 1.35, .21, blue)
    p.beam((x0+x1)/2-1.45, .26, z1+.16, 1.15, .07, .05, brass, .012), p.beam((x0+x1)/2+1.45, .26, z1+.16, 1.15, .07, .05, brass, .012)
    for s in (-1, 1):
        p.beam((x0+x1)/2+s*1.45, .255, z1+.133, 1.05, .045, .008, lit, .002)
        for q in (-.4, .4):
            run([p.p((x0+x1)/2+s*1.45+q, .0, z1+.12), p.p((x0+x1)/2+s*1.45+q, .10, z1+.20), p.p((x0+x1)/2+s*1.45+q, .25, z1+.175)], .010, brass)
    c = 0
    while c < 74:                                                    # pins, thickest round the towns
        a, b = float(g.uniform(.03, .97)), float(g.uniform(.05, .95))
        hh, dd = pl.rise(np, np.float64(a), np.float64(b))
        if hh > .32 or dd < .05 or g.random() > .35+.65*np.exp(-min(abs(a-q) for q in (.2, .62, .85))*9):
            continue
        q = at(a, b)
        t = q+p.n*.045+UP*.004
        rod(q-p.n*.004, t, .0016, edge, 5), ball(t, .0095, (red, gold, cream, red)[c % 4], n=8)
        c += 1
    for i in range(3):                                               # three threads somebody ran from pin to pin
        a, b = at(.18+.03*i, .30+.06*i, .045), at(.60+.10*i, .62-.12*i, .045)
        hang(a, b, .02, .0016, red)
    # the salvagers' own map over the right end: brown paper, crosses, one corner loose
    with set_down(p.p(x1-.50, .150, 1.62), 180, (0, 5)):
        vs = [((a-.5)*.74, .012*sin(a*9)*b-.09*max(0, a+b-1.55), (b-.5)*.56) for a in np.linspace(0, 1, 9) for b in np.linspace(0, 1, 7)]
        cloth([(-q[0], -q[1], q[2]) for q in vs], 9, 7, k.flat('Kraft', (.62, .47, .30), .9), .002)
        f = lambda a, b: Vector(((a-.5)*.74, .020, (b-.5)*.56))
        run([f(.08, .2), f(.25, .42), f(.45, .38), f(.62, .55), f(.90, .62)], .0035, tar), run([f(.30, .85), f(.45, .6), f(.52, .3), f(.60, .1)], .0035, blue)
        slab([(-.16, -.02), (-.10, -.035), (.10, -.03), (.17, 0.), (.10, .03), (-.12, .03)], f(.42, .52), X*-1, Z, .002, tar, 0)
        for a, b in ((.2, .7), (.33, .2), (.72, .3), (.8, .8), (.62, .78)):
            for s in (-1, 1):
                run([f(a, b)+Vector((-.018, 0, -.018*s)), f(a, b)+Vector((.018, 0, .018*s))], .003, red)
        for a, b in ((.03, .95), (.97, .96), (.03, .05)):
            ball(f(a, b), .010, steel, n=8)
    R.sign('OURS', p.p(x1-.52, .150, 1.98), p.n, .24, .09, tilt=-4)


def chest():
    """The plan chest: two banks of five shallow drawers, one out, plans on its top."""
    x0, y0, x1, y1 = pl.CHEST
    w, d = x1-x0, y1-y0
    with set_down((x0, y0, 0)):
        slab(rrect(.05, 0, w-.05, .10, .01), (0, .06, 0), X, Z, d-.08, iron, .003), slab(rrect(0, .10, w, .90, .02), (0, .03, 0), X, Z, d-.04, wood, .008)
        slab(rrect(-.03, -.02, w+.03, d, .03), (0, 0, .94), X, Y, .04, wood, .010)
        for i in range(10):
            c, z = w*(.25+.5*(i//5)), .185+.152*(i % 5)
            out = .34 if i == 3 else .05 if i == 6 else 0.
            with part(f'Office_Chest_Drawer{i+1}', (c, 0, z)):
                box((c, .016-out, z), (w/2-.035, .026, .142), blue, .007)
                for s in (-.42, .42):
                    slab(rrect(-.055, -.018, .055, .018, .015), (c+s, .002-out, z+.012), X, Z, .004, brass, 0), run([(c+s-.04, .0-out, z), (c+s-.035, -.022-out, z-.012), (c+s+.035, -.022-out, z-.012), (c+s+.04, 0-out, z)], .006, brass)
                R.sign('PLOTS 1-90' if i < 5 else 'PLOTS 91-', (c, .0022-out, z), -Y, .20, .06)
                if out > .1:
                    box((c, .36-out, z-.055), (w/2-.07, .66, .008), wood, 0)
                    for s in (-1, 1):
                        box((c+s*(w/4-.035), .36-out, z-.01), (.012, .66, .09), wood, .002)
                    for q in range(4):
                        with set_down((c+.01*q, .30-out, z-.048+.004*q), 3*q-5):
                            box((0, 0, 0), (1.0, .46, .003), paper, 0)
        # on it: a spread plan held by a stapler and a cup, rolled ones, a scale rule
        with set_down((.85, .36, .942), 4):
            vs = [((a-.5)*1.05, (b-.5)*.56, .001+.05*max(0, abs(a-.5)*2-.82)**1.2*4) for a in np.linspace(0, 1, 13) for b in (0, 1)]
            cloth(vs, 13, 2, paper, .0015)
            for i in range(5):
                run([(-.36, -.2+.1*i, .004), (.36, -.2+.1*i, .004)], .0014, blue), run([(-.36+.18*i, -.2, .004), (-.36+.18*i, .2, .004)], .0014, blue)
            slab(rrect(-.10, -.02, .10, .02, .01), (.2, .16, .030), X, Y, .025, iron, .006)
            rod((-.32, .14, .002), (-.32, .14, .085), .038, cream, 18, r2=.042), rod((-.32, .14, .083), (-.32, .14, .0845), .036, earth, 18)
        for i, (x, y, t) in enumerate(((1.75, .56, 4), (1.80, .47, -3), (1.78, .515, 1), (2.35, .42, 32))):
            with set_down((x, y, .972+(.045 if i == 2 else 0)), t):
                roll((-.36, 0, 0), (.36, 0, 0), .030, paper, (red, blue, gold, red)[i])
        slab([(0, 0), (.6, 0), (.6, .03), (0, .03)], (1.45, .22, .950), X, Y, .007, wood, .002)


def rack():
    """Deeds: rolled, tied, in holes with a number under each; the end bank lies on the floor."""
    x0, y0, x1, y1 = pl.HOLESRACK
    L, dd = y1-y0, x1-x0
    P = lambda u, v, z: Vector((x0+v, y0+u, z))
    box(P(L/2, dd-.02, 1.08), (.03, L, 2.1), wood, 0), box(P(L/2, dd/2, .05), (dd-.05, L-.04, .10), iron, .004)
    for z in (.10, .74, 2.13):
        box(P(L/2, dd/2, z), (dd, L, .035), wood, .006)
    for u in (.0175, L-.0175):
        box(P(u, dd/2, 1.10), (dd, .035, 2.03), wood, .006)
    n, m = 9, 6
    for i in range(1, n):
        box(P(.035+(L-.07)*i/n, dd/2+.01, 1.435), (dd-.04, .012, 1.36), wood, 0)
    for j in range(1, m):
        box(P(L/2, dd/2+.01, .757+1.355*j/m), (dd-.04, L-.07, .012), wood, 0)
    for i in range(n):
        for j in range(m):
            u, z = .035+(L-.07)*(i+.5)/n, .757+1.355*(j+.5)/m
            slab(rrect(-.05, -.012, .05, .012, .004), P(u, .008, z-.098), -Y, UP, .003, brass, 0)
            if (i*5+j*3) % 11 in (3, 7) or (i > 5 and j > 3):
                continue
            for q in range(1+(i*3+j*7) % 3):
                a = P(u+(-.045, .045, 0)[q], .01-.05*float(g.random()), z+(-.062, -.062, .005)[q])
                rod(a, a+X*.30, .038, paper, 12), rod(a+X*.06, a+X*.085, .040, (red, blue, gold)[(i+j+q) % 3], 12), rod(a-X*.0008, a, .022, tar, 10)
    for i in range(3):                                               # cupboards under them
        a, b = .035+(L-.07)*i/3, .035+(L-.07)*(i+1)/3
        with part(f'Office_Rack_Door{i+1}', P(a, 0, .42)):
            box(P((a+b)/2, .012, .42), (.024, b-a-.008, .60), blue, .008), run([P(b-.06, 0, .52), P(b-.06, -.034, .53), P(b-.06, -.034, .64), P(b-.06, 0, .65)], .008, brass, sides=2)
    R.board('DEEDS', P(L/2, .0, 2.27), -X, .80, .19, blue, .02)
    for i in range(9):                                               # and those that fell
        a, x, y = float(g.uniform(0, 3.14)), float(g.uniform(5.2, 6.0)), float(g.uniform(3.3, 4.2))
        roll((x-.15*cos(a), y-.15*sin(a), .036), (x+.15*cos(a), y+.15*sin(a), .036), .034, paper, (red, blue, gold)[i % 3])


def desk():
    """The clerk's desk: his lamp, the stamp press, deeds waiting, a number that was never called."""
    x0, y0, x1, y1 = pl.DESK
    w, d = x1-x0, y1-y0
    with set_down((x0, y0, 0)):
        slab(rrect(0, 0, w, d, .10), (0, 0, .80), X, Y, .045, wood, .012), slab(rrect(.10, .10, w-.10, d-.10, .06), (0, 0, .802), X, Y, .003, blue, 0)
        slab(rrect(.10, .06, w-.10, .745, .05), (0, .06, 0), X, Z, .03, blue, .008), slab(rrect(.35, .20, w-.35, .62, .06), (0, .056, 0), X, Z, .008, wood, .003)
        for a, b in ((.06, .60), (w-.60, w-.06)):
            box(((a+b)/2, d/2+.05, .41), (b-a, d-.16, .66), wood, .010), box(((a+b)/2, d/2+.05, .04), (b-a-.06, d-.22, .08), iron, .003)
        for i in range(6):
            c, z = (.33 if i < 3 else w-.33), .19+.215*(i % 3)
            out = .16 if i == 5 else 0.
            with part(f'Office_Desk_Drawer{i+1}', (c, d, z)):
                box((c, d-.018+out, z), (.52, .024, .20), blue, .008), run([(c-.10, d+out, z+.03), (c-.09, d+.034+out, z+.03), (c+.09, d+.034+out, z+.03), (c+.10, d+out, z+.03)], .008, brass, sides=2)
                if out:
                    box((c, d-.20+out, z-.07), (.46, .36, .008), wood, 0), box((c, d-.12+out, z-.05), (.30, .12, .03), paper, .002)
        # a green-shaded lamp, knocked round
        with set_down((.42, .30, .802), 25):
            rod((0, 0, 0), (0, 0, .025), .085, brass, 24, .006), run([(0, 0, .02), (0, 0, .28), (0, -.05, .34)], .010, brass, sides=2)
            slab([(cos(t)*.085, sin(t)*.085) for t in np.linspace(0, pi, 11)], (-.16, -.05, .335), Y, Z, -.32, green, .006), box((0, -.05, .336), (.28, .06, .012), lit, .004)
        # the press: a frame, a lever, its plate
        with set_down((1.62, .42, .802), 160):
            slab(rrect(-.11, -.15, .11, .15, .03), (0, 0, .035), X, Y, .035, iron, .008), slab(rrect(-.08, -.10, .08, .06, .01), (0, 0, .040), X, Y, .005, steel, 0)
            slab([(.15, .03), (.15, .30), (.10, .34), (-.10, .34), (-.10, .26), (.05, .25), (.08, .20), (.08, .03)], (.035, 0, 0), Y, Z, .07, iron, .008)
            rod((0, -.05, .10), (0, -.05, .30), .022, edge, 14), rod((0, -.05, .075), (0, -.05, .10), .055, brass, 20), run([(0, .02, .36), (0, -.12, .47), (0, -.26, .55)], .012, edge, sides=2), ball((0, -.27, .555), .028, red)
            rod((0, .02, .30), (0, .02, .37), .03, iron, 14), R.sign('STAMP', (.0357, .115, .17), X, .06, .16)
        for i in range(12):                                          # deeds: a pile, two stamped, one half off the edge
            with set_down((1.05+.004*(i % 3), .36, .806+.0032*i), 2*(i % 4)-3):
                box((0, 0, 0), (.24, .32, .002), paper, 0)
        R.sign('DEED', (1.05, .36, .844), Z, .22, .16, tilt=2)
        for i, (x, y, t) in enumerate(((1.34, .20, 14), (1.92, .13, -22))):
            with set_down((x, y, .806), t):
                box((0, 0, 0), (.24, .32, .002), paper, 0), R.sign('DEED', (0, .04, .0016), Z, .21, .16), R.sign('TAKEN', (.03, -.08, .0018), Z, .13, .05, tilt=12)
        rod((.75, .50, .802), (.75, .50, .84), .045, iron, 18), rod((.75, .50, .84), (.75, .50, .842), .038, red, 18), rod((.80, .22, .806), (.93, .26, .806), .005, gold, 8)
        with set_down((1.05, .085, .802)):                           # the plate that says who is next
            slab([(-.02, 0), (.05, 0), (.03, .13), (.015, .13)], (.19, 0, 0), Y, Z, .38, brass, .005), R.sign('NOW SEEING', (0, -.0085, .066), Vector((0, -1, .27)), .34, .11, up=(0, .27, 1))
    # the clerk's chair pushed back, two for the couple in front, one down
    for x, y, t, down in ((3.35, 3.55, 164, False), (3.0, 1.78, 182, False), (4.35, 1.62, 60, True)):
        with set_down((x, y, 0 if not down else .24), t, (0, 0) if not down else (0, 88)):
            slab(rrect(-.21, -.20, .21, .21, .08), (0, 0, .47), X, Y, .055, blue, .02)
            slab([(-.21, .62), (.21, .62), (.19, .90), (-.19, .90)], (0, -.215, 0), X, Z, -.035, blue, .014)
            for s in (-1, 1):
                run([(s*.19, -.22, .84), (s*.19, -.20, .45), (s*.20, -.22, .0)], .012, brass, sides=2), run([(s*.19, .18, .43), (s*.20, .20, 0)], .012, brass, sides=2), run([(s*.19, -.20, .42), (s*.19, .18, .42)], .010, brass)


def model():
    """A house of four rooms on its own bit of meadow, on a stand, under a cover: what you were promised."""
    x0, y0, x1, y1 = pl.MODEL
    w, d = x1-x0, y1-y0
    with set_down((x0, y0, 0)):
        slab(rrect(.05, .05, w-.05, d-.02, .06), (0, 0, .82), X, Y, .80, blue, .015), slab(rrect(0, 0, w, d, .08), (0, 0, .88), X, Y, .06, wood, .012)
        R.sign('A HOUSE', (w/2, .048, .55), -Y, .50, .20)
        vs = [(.06+(w-.12)*a, .06+(d-.12)*b, .885+.035*sin(a*4+1)*sin(b*3+.6)) for a in np.linspace(0, 1, 13) for b in np.linspace(0, 1, 10)]
        cloth(vs, 13, 10, k.flat('Meadow', (.42, .50, .25), .95), .004)
        with set_down((.40, .32, .91), 22):
            for (x, y, a, b, h) in ((0, 0, .26, .17, .11), (.13, -.07, .12, .16, .10)):
                box((x, y, h/2), (a, b, h), cream2, .003)
            slab([(-.105, .105), (0, .19), (.105, .105)], (-.145, 0, 0), Y, Z, -.29, red, .003)
            slab([(.06, .098), (.13, .155), (.20, .098)], (0, -.165, 0), X, Z, -.17, red, .003)
            box((-.07, .03, .19), (.03, .03, .07), iron, .003), box((.13, -.151, .035), (.035, .004, .07), blue, 0)
            for x in (-.08, .0):
                box((x, -.087, .06), (.035, .004, .035), lit, 0)
            for i in range(8):
                rod((-.24+.05*i, -.22, -.02), (-.24+.05*i, -.22, .03), .004, wood, 6)
            run([(-.25, -.22, .02), (.12, -.22, .02)], .003, wood)
        for x, y, r in ((.14, .46, .045), (.22, .50, .035), (.66, .42, .05), (.62, .16, .035)):
            rod((x, y, .89), (x, y, .94), .006, earth, 6), ball((x, y, .965), r, green, (1, 1, 1.2), 10)
        for a, b in (((.03, .03), (w-.03, .03)), ((w-.03, .03), (w-.03, d-.03)), ((.03, .03), (.03, d-.03))):
            if a[0] != w-.03:                                       # the cover: one side of it is gone
                quad([(*a, .88), (*b, .88), (*b, 1.32), (*a, 1.32)], pane)
        quad([(.03, .03, 1.32), (w-.03, .03, 1.32), (w-.03, d-.03, 1.32), (.03, d-.03, 1.32)], pane)
        run([(.03, .03, .88), (.03, .03, 1.32), (w-.03, .03, 1.32), (w-.03, .03, .88)], .006, brass), run([(.03, .03, 1.32), (.03, d-.03, 1.32), (w-.03, d-.03, 1.32), (w-.03, .03, 1.32)], .006, brass)


def the_rest():
    w, s, e = WL['W'], WL['S'], WL['E']
    R.slider('W', 0, cream2, stripe=gold, text='BACK OFFICE', plate=blue)
    a, b, lo, hi = s.holes[1]
    R.board('WAY OUT', s.p((a+b)/2, 0, 2.49), s.n, 1.02, .22, blue)
    R.broken('S', 0, 12)
    a, b, lo, hi = s.holes[0]
    s.beam((a+b)/2, .10, lo-.075, b-a+.30, .22, .04, wood, .012)
    # the bench under the window
    x0, y0, x1, y1 = pl.BENCH
    slab(rrect(x0, y0, x1, y1, .05), (0, 0, .43), X, Y, .06, wood, .012)
    for i in range(3):
        a = x0+.05+i*(x1-x0-.1)/3
        slab(rrect(a+.01, y0+.03, a+(x1-x0-.1)/3-.01, y1-.01, .05), (0, 0, .485), X, Y, .055, blue if i != 1 else gold, .02)
    for x in (x0+.2, (x0+x1)/2, x1-.2):
        slab([(y0+.02, 0), (y1-.06, 0), (y1-.02, .37), (y0, .37)], (x+.02, 0, 0), Y, Z, .04, iron, .006)
    # numbers: a post with a drum, a paper tongue
    with set_down((2.31, .23, 0), 10):
        rod((0, 0, 0), (0, 0, .025), .15, iron, 24, .006), rod((0, 0, .02), (0, 0, .95), .024, brass, 16)
        slab(rrect(-.11, .92, .11, 1.16, .07), (0, .06, 0), X*-1, Z, .12, red, .015), R.sign('NUMBERS', (0, .0612, 1.08), Y, .17, .07)
        slab([(0, 0), (.05, 0), (.05, .09), (0, .09)], (.025, .062, .92), X*-1, Z, .001, paper, 0), R.sign('413', (0, .0635, .965), Y, .045, .04)
    for i in range(5):
        a = float(g.uniform(0, 6))
        c = Vector((1.9+float(g.uniform(-.5, .7)), .9+float(g.uniform(-.4, .5)), .006))
        R.sign('413', c, UP, .06, .05, tilt=a*57)
    # a plant that dried out in its pot, its leaves round it
    with set_down((.37, 4.55, 0)):
        rod((0, 0, 0), (0, 0, .42), .17, cream2, 24, .012, r2=.23), rod((0, 0, .40), (0, 0, .405), .21, earth, 24)
        for i in range(9):
            a, l = i*2.4, .45+.09*(i % 4)
            tip = Vector((cos(a)*l*.62, sin(a)*l*.62, .42+l*(.95 if i % 3 else .35)))
            mid = Vector((cos(a)*l*.22, sin(a)*l*.22, .42+l*.72))
            run([(0, 0, .40), mid, tip], .007, straw)
            for q in range(5):
                c, t = mid.lerp(tip, .1+.2*q), a+(1.2 if q % 2 else -1.2)
                e2 = c+Vector((cos(t)*.11, sin(t)*.11, -.05))
                s2 = Vector((-sin(t), cos(t), 0))*.022
                k.mesh([c, c.lerp(e2, .5)+s2, e2, c.lerp(e2, .5)-s2, c, c.lerp(e2, .5)-s2-UP*.001, e2-UP*.001, c.lerp(e2, .5)+s2-UP*.001], [(0, 1, 2, 3), (4, 5, 6, 7)], straw)
        for i in range(12):
            a, r = float(g.uniform(-.6, 2.0)), float(g.uniform(.28, .75))
            c, t = Vector((abs(cos(a))*r, -abs(sin(a))*r, .006)), float(g.uniform(0, 6))
            u, v = Vector((cos(t), sin(t), 0))*.06, Vector((-sin(t), cos(t), 0))*.02
            quad([c-u, c-v, c+u, c+v], straw)
    R.extinguisher('E', D-1.86, 'FIRE')
    R.work_lamp(*pl.LAMP, 218, (.34, -.62))
    R.sheets_down(12, (2.2, 5.0), (3.1, 4.1), 'DEED'), R.sheets_down(5, (.9, 2.0), (1.0, 2.1), 'DEED')


the_map(), chest(), rack(), desk(), model(), the_rest()
lx, ly = pl.LAMP
rs.done(R, {'door': ((1.25, .3, 1.62), (4.0, 4.3, 1.1), 18), 'map': ((3.1, 1.5, 1.6), (3.3, 5.0, 1.5), 20), 'deeds': ((2.6, 3.75, 1.62), (6.4, 3.2, 1.1), 20), 'desk': ((4.9, 4.1, 1.62), (2.4, 1.6, .7), 19),
            'way_in': ((5.7, 3.8, 1.65), (.3, 1.6, 1.1), 18), 'hub': ((4.4, -1.7, 1.65), (3.4, 4.6, 1.3), 21)},
        [('SPOT', (lx-.12, ly+.15, 1.72), (2.9, 4.9, 1.45), 250, WARM, .06, 108), ('POINT', (lx-.14, ly+.2, 1.80), (0, 0, 0), 24, WARM, .08),
         ('AREA', (4.2, -1.3, 2.4), (3.9, 2.4, .6), 60, COOL, (2.6, 1.0)), ('AREA', (1.3, -1.2, 2.3), (1.5, 2., .3), 34, COOL, (1.2, 1.2)), ('POINT', (1.3, 1.2, 2.62), (0, 0, 0), 3, COOL, .1),
         ('POINT', (-1.6, 3.2, 1.9), (0, 0, 0), 14, AMBER, .1),
         *([('AREA', (3.3, 3.2, H-.2), (3.3, 3.2, 0), 70, (1., .94, .84), (1.8, .6)), *[('AREA', (3.3+q*1.45, 4.72, 2.44), (3.3+q*1.45, 4.95, 1.5), 14, (1., .92, .8), (1.0, .05)) for q in (-1, 1)]] if POWER else [])],
        'land_office')
