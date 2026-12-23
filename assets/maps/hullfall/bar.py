"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/bar.py -- --shots <folder> [names...] [--power]
With nothing after it, it writes bar.blend and the game's bar.glb, in the hub's own frame.

The listening bar. Where each thing stands is in bar_places.py; the shell and the small things are room_set.py's.
"""
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parent))
import bar_places as pl
import room_set as rs
from room_set import *                                                           # noqa: F403
from room_kit import part

R = Room(pl, 'Bar')
navy, plum, gilt = R.coat('Navy', 'Plum', 'Brass')
wood = k.finish(R.sheets['Wood'], 1.2)
W, D, H = pl.W, pl.D, pl.H
seat, bottle_g, bottle_b, rust, nut = k.flat('Seat', (.46, .19, .24), .75), k.flat('Bottle_G', (.13, .33, .22), .12), k.flat('Bottle_B', (.45, .24, .09), .12), k.flat('Pear', (.78, .66, .30), .12), k.flat('Nut', (.55, .38, .22), .8)
glow = k.flat('Lantern', (1., .70, .36), .4, 0., 6.)
WL = R.shell(navy, plum, rim=gilt)
R.above()
g = R.g


def turned(o, axis, side, prof, mat, n=36, closed=False):
    """A turned shape: (along, radius) pairs round an axis; a horn or a glass."""
    o, a, s = Vector(o), Vector(axis).normalized(), Vector(side).normalized()
    t = a.cross(s)
    vs = [o+a*z+(s*cos(tau*i/n)+t*sin(tau*i/n))*r for z, r in prof for i in range(n)]
    return k.mesh(vs, [(j*n+i, j*n+(i+1) % n, (j+1)*n+(i+1) % n, (j+1)*n+i) for j in range(len(prof)-1) for i in range(n)], mat, smooth=True)


def tumbler(c, r=.034, h=.085, mat=pane, fill=None):
    c = Vector(c)
    rod(c, c+UP*h, r*.85, mat, 14, r2=r)
    if fill:
        rod(c+UP*.008, c+UP*h*.45, r*.80, fill, 14)


def horn():
    """The set in its cabinet, and the horn it speaks through: a brass flower a metre and more across."""
    x0, y0, x1, y1 = pl.HORN
    L, dd = y1-y0, x1-x0
    P = lambda u, v, z: Vector((x0+v, y0+u, z))
    slab(rrect(.04, 0, L-.04, .10, .01), P(0, dd, 0), Y, Z, dd-.06, iron, .003)
    slab(rrect(0, .10, L, 1.02, .05), P(0, dd, 0), Y, Z, dd-.02, wood, .014), slab(rrect(.10, 1.02, L-.10, 1.93, .16), P(0, dd, 0), Y, Z, dd-.18, wood, .02)
    k.ring(rrect(.17, 1.09, L-.17, 1.86, .12), rrect(.145, 1.065, L-.145, 1.885, .14), P(0, 0, 0), Y, Z, -.17, -.185, gilt, .003)
    for i in range(2):                                               # its doors
        a, b = .03+i*(L-.06)/2, .03+(i+1)*(L-.06)/2
        with part(f'Bar_Set_Door{i+1}', P(a if i == 0 else b, 0, .4)):
            box(P((a+b)/2, .005, .37), (.030, b-a-.008, .50), plum, .010), slab(rrect(a+.07, .18, b-.07, .56, .05), P(0, -.012, 0), Y, Z, .004, wood, 0)
            e = b-.05 if i == 0 else a+.05
            rod(P(e, -.01, .40), P(e, -.036, .40), .016, gilt, 12)
    # the panel: a long lit scale, two big knobs, a row of keys, the lamp that says hush
    slab(rrect(.07, .66, L-.07, .99, .04), P(0, .02, 0), Y, Z, .014, gilt, .004), slab(rrect(.12, .82, L-.12, .96, .03), P(0, .005, 0), Y, Z, .003, tar, 0)
    slab(rrect(.14, .835, L-.14, .945, .02), P(0, .0015, 0), Y, Z, .002, lit, 0)
    for i in range(41):
        box(P(.18+i*(L-.36)/40, -.0015, .872+(.010 if i % 5 == 0 else 0)), (.001, .0025, .055 if i % 5 == 0 else .03), tar, 0)
    box(P(L*.63, -.003, .89), (.002, .006, .11), red_, 0)
    for u in (.24, L-.24):
        rod(P(u, .01, .735), P(u, -.035, .735), .052, tar, 28, .006), rod(P(u, -.035, .735), P(u, -.039, .735), .036, gilt, 24), box(P(u, -.040, .765), (.004, .006, .022), cream, 0)
    for i in range(7):
        box(P(L/2-.24+i*.08, -.008, .735+(-.006 if i == 2 else 0)), (.030, .055, .06), cream if i != 2 else coral, .008)
    R.board('LISTENING', P(L/2, .19, 2.09), -X, .95, .19, plum)
    # the horn
    mx, my, mz = pl.MOUTH
    a = Vector((-1, .06, .10)).normalized()
    root = Vector((mx, my, mz))-a*.72
    prof = [(0, .055), (.16, .075), (.30, .110), (.42, .165), (.52, .245), (.60, .345), (.66, .450), (.70, .545), (.715, .585), (.722, .592), (.715, .598), (.69, .560), (.65, .462), (.59, .357), (.51, .257), (.41, .177), (.29, .122), (.15, .087), (-.02, .067)]
    turned(root, a, Y, prof, gilt, 40)
    s = Vector(Y)
    s = (s-a*s.dot(a)).normalized()
    t = a.cross(s)
    for i in range(10):                                              # its ribs
        q = s*cos(tau*i/10)+t*sin(tau*i/10)
        run([root+a*z+q*(r+.012) for z, r in ((.12, .075), (.30, .115), (.42, .17), (.52, .25), (.60, .35), (.66, .455), (.705, .565))], .007, brass)
    rod(root-a*.05, root+a*.02, .085, iron, 24, .01), run([root-a*.03, root-a*.12-UP*.02, P(L/2, .45, 1.45), P(L/2, .50, 1.3)], .06, iron, sides=3)
    ball(root+a*.05, .05, tar, n=14)
    for q in (-1, 1):
        run([P(L/2+q*.30, .17, 1.18), root+a*.30+s*q*.12-UP*.06], .012, iron)
    for i, (t_, u) in enumerate((('HOME', .34), ('AHEAD', L-.34))):
        R.sign(t_, P(u, .178, 1.18), -X, .20, .08)


def back_bar():
    """The bottles: three lit shelves in arches, cupboards under; the bottom shelf is all but empty."""
    x0, y0, x1, y1 = pl.BACK
    w, d = x1-x0, y1-y0
    with set_down((x0, y0, 0)):
        slab(rrect(.03, 0, w-.03, .10, .01), (0, d, 0), X, Z, d-.06, iron, .003), slab(rrect(0, .10, w, .92, .02), (0, d, 0), X, Z, d-.02, wood, .008)
        slab(rrect(-.02, -.06, w+.02, d, .03), (0, 0, .955), X, Y, .035, gilt, .008)
        slab(rrect(0, .955, w, 2.22, .02), (0, d, 0), X, Z, .03, wood, 0)
        n = 4
        for i in range(n+1):
            x = i*(w-.05)/n+.025
            box((x, d/2+.02, 1.58), (.05, d-.04, 1.25), wood, .008)
        slab(rrect(-.02, 2.18, w+.02, 2.28, .03), (0, d, 0), X, Z, d+.03, wood, .012), box((w/2, -.035, 2.23), (w-.1, .012, .03), gilt, .003)
        for i in range(n):
            a, b = i*(w-.05)/n+.05, (i+1)*(w-.05)/n
            c = (a+b)/2
            slab([(a, 2.18), (a, 1.96), *[(c-(b-a)/2*cos(t), 1.96+.17*sin(t)) for t in np.linspace(0, pi, 15)][1:-1], (b, 1.96), (b, 2.18)], (0, .035, 0), X, Z, .03, plum, .004)
            for j, z in enumerate((1.32, 1.68)):
                box((c, d/2+.04, z), (b-a, d-.12, .018), pane, .002), box((c, .095, z), (b-a, .014, .026), gilt, .003)
            box((c, d-.05, 2.10), (b-a-.10, .03, .02), lit, .003), quad([(a, d-.031, .96), (b, d-.031, .96), (b, d-.031, 2.18), (a, d-.031, 2.18)], cream)
            for j, z in enumerate((.957, 1.33, 1.69)):
                q = 0
                while q < 9:
                    u = a+.07+q*(b-a-.14)/8
                    q += 1
                    r = float(g.random())
                    if r < (.80, .30, .16)[j]:
                        continue
                    m = [bottle_g, bottle_b, rust, pane, cream][int(g.integers(0, 5))]
                    h = .24+.07*float(g.random())
                    if r > .97 and j:
                        with set_down((u+.03, d/2+.03, z+.036), 0, (0, 90)):
                            bottle((0, 0, 0), .034, h, m, gilt, paper)
                        q += 2
                        continue
                    bottle((u, d/2+.05-.03*(q % 2), z), .034 if q % 3 else .040, h, m, (gilt, coral, tar)[q % 3], (paper, None, cream, plum)[(q*3+j+i) % 4])
        for i in range(4):                                           # cupboards
            a, b = .02+i*(w-.04)/4, .02+(i+1)*(w-.04)/4
            for s in (0, 1):
                c0, c1 = a+(b-a)*s/2, a+(b-a)*(s+1)/2
                with part(f'Bar_Back_Door{i*2+s+1}', (c1 if s else c0, 0, .5)):
                    box(((c0+c1)/2, .012, .52), (c1-c0-.008, .026, .74), plum, .009), slab(rrect(c0+.07, .24, c1-.07, .80, .05), (0, -.003, 0), X, Z, .004, wood, 0)
                    e = c0+.04 if s else c1-.04
                    run([(e, 0, .60), (e, -.03, .605), (e, -.03, .70), (e, 0, .705)], .007, gilt, sides=2)
        # the bell, and the slate of what is owed
        with set_down((w-.35, .0, 1.99)):
            turned((0, -.10, -.10), -UP, X, [(0, .012), (.01, .035), (.05, .045), (.09, .075), (.10, .078), (.09, .070), (.05, .040)], gilt, 20), run([(0, .02, 0), (0, -.10, 0), (0, -.10, -.09)], .007, gilt), run([(0, -.10, -.18), (.01, -.10, -.34)], .004, coral)
        R.sign('LAST CUP', (w-.35, .003, 2.06), -Y, .24, .07)


def counter():
    """The bar: padded plum panels in a wooden frame, a brass foot rail, a deep rolled top; it turns the corner at its west end."""
    x0, y0, x1, y1 = pl.BAR
    yb, r = pl.BEND, .42
    arc = [Vector((x0+r-r*sin(t), y0+r-r*cos(t), 0)) for t in np.linspace(0, pi/2, 9)]
    front = [Vector((x1, y0, 0)), *arc, Vector((x0, yb, 0))]
    def off(path, q):                                                # the same line, q further in
        out = []
        for i, p in enumerate(path):
            d = (path[min(i+1, len(path)-1)]-path[max(i-1, 0)]).normalized()
            out.append(p+Vector((d.y, -d.x, 0))*q)
        return out
    inn = off(front, .56)
    inn = [Vector((x1, y0+.56, 0)), Vector((x0+.62, y0+.56, 0)), Vector((x0+.56, y0+.62, 0)), Vector((x0+.56, yb, 0))]
    out = [(p.x, p.y) for p in front]
    body = [(p.x, p.y) for p in off(front, .07)]+[(p.x, p.y) for p in inn[::-1]]
    slab(body, (0, 0, 1.06), X, Y, .97, wood, .004)
    slab([(p.x, p.y) for p in off(front, .12)]+[(p.x-.0, p.y-.04) for p in inn[::-1]], (0, 0, .10), X, Y, .10, iron, 0)
    top = [(p.x, p.y) for p in off(front, -.10)]+[(p.x+(.03 if i > 1 else 0), p.y+(.03 if i < 2 else 0)) for i, p in enumerate(inn[::-1][::-1])][::-1]
    slab(top, (0, 0, 1.12), X, Y, .06, wood, .020)
    run([p+UP*1.075 for p in off(front, -.105)], .017, gilt, sides=2)
    # padding: panels along the straight, narrow ones round the bend
    n = 7
    for i in range(n):
        a = x1-.05-i*(x1-x0-r-.10)/n
        b = a-(x1-x0-r-.10)/n+.03
        slab(rrect(b, .20, a, .98, .05), (0, y0+.032, 0), X, Z, .045, seat, .020)
        for q in (.33, .67):
            for z in (.42, .74):
                ball((b+(a-b)*q, y0+.031, z), .012, gilt, (1, .5, 1), 8)
    pts = off(front, .07)[1:-1]
    for a, b in zip(pts, pts[1:]):
        d = (b-a).normalized()
        slab(rrect(.006, .20, (b-a).length-.006, .98, .02), a, d, Z, .03, seat, .012)
    slab(rrect(.02, .20, yb-y0-r-.03, .98, .04), pts[-1], Y, Z, .045, seat, .022) if yb-y0-r > .1 else None
    run([p+UP*.21 for p in off(front, -.13)], .024, gilt, sides=2)   # foot rail
    for x in (x1-.4, x1-1.6, x1-2.8, x1-4.0):
        run([(x, y0+.06, .21), (x, y0-.13, .21)], .014, gilt), rod((x, y0+.075, .21), (x, y0+.055, .21), .032, gilt, 14)
    # the working side: shelf, drawers, a sink, glasses hung up
    for i in range(3):
        c = x0+1.7+i*.72
        with part(f'Bar_Counter_Drawer{i+1}', (c, y0+.56, .8)):
            box((c, y0+.57, .82), (.68, .024, .20), plum, .008), run([(c-.10, y0+.58, .84), (c-.09, y0+.615, .84), (c+.09, y0+.615, .84), (c+.10, y0+.58, .84)], .008, gilt, sides=2)
    # what stands on it
    for i, (x, y, f) in enumerate(((2.95, 3.42, rust), (3.52, 3.36, None), (3.70, 3.48, None), (4.95, 3.40, bottle_b), (5.75, 3.37, bottle_b), (6.62, 3.50, None))):
        rod((x, y, 1.1205), (x, y, 1.1245), .046, (plum, gilt)[i % 2], 18), tumbler((x, y, 1.125), fill=f)
    bottle((5.35, 3.52, 1.121), .040, .29, bottle_b, tar, paper), R.sign('RYE', (5.35, 3.478, 1.225), -Y, .055, .05), bottle((3.20, 3.55, 1.121), .040, .27, rust, gilt, paper), bottle((5.52, 3.60, 1.121), .038, .30, bottle_g, coral, None)
    turned((4.30, 3.45, 1.121), UP, X, [(0, .04), (.01, .07), (.05, .095), (.053, .090), (.015, .06)], cream, 24)
    for i in range(16):
        a, q = i*2.4, .055*(i/16)**.5
        ball((4.30+q*cos(a), 3.45+q*sin(a), 1.150+.006*(i % 3)), .013, nut, (1.3, 1, .8), 6)
    for i in range(3):                                               # taps
        x = 6.05+i*.13
        rod((x, 3.62, 1.12), (x, 3.62, 1.42), .020, gilt, 14), run([(x, 3.62, 1.36), (x, 3.54, 1.37), (x, 3.52, 1.31)], .011, gilt, sides=2), run([(x, 3.62, 1.42), (x, 3.63, 1.54)], .014, (coral, cream, bottle_g)[i], sides=2)
    box((6.18, 3.52, 1.125), (.44, .14, .012), iron, .004), rod((5.98, 3.62, 1.30), (6.38, 3.62, 1.30), .022, gilt, 14)
    # the salvagers' lantern among it, their tally sheet under it
    with set_down((3.95, 3.60, 1.121), 20):
        rod((0, 0, 0), (0, 0, .05), .075, amber, 20, .008), rod((0, 0, .05), (0, 0, .17), .052, glow, 20), rod((0, 0, .17), (0, 0, .20), .075, amber, 20, .008), run([(-.07, 0, .19), (-.06, 0, .28), (.06, 0, .28), (.07, 0, .19)], .006, steel, sides=2)
        for i in range(4):
            run([(.066*cos(i*pi/2+.7), .066*sin(i*pi/2+.7), .04), (.066*cos(i*pi/2+.7), .066*sin(i*pi/2+.7), .18)], .004, steel)
    R.sign('OWED', (4.62, 3.44, 1.1225), UP, .20, .15, tilt=8), rod((4.75, 3.50, 1.126), (4.66, 3.56, 1.126), .004, coral, 8)


def stools():
    for i, x in enumerate(pl.STOOLS):
        y, down = 2.80, x == 5.0
        with set_down((x, y-(.55 if down else 0), .20 if down else 0), 18*i, (0, 0) if not down else (0, 88)):
            rod((0, 0, 0), (0, 0, .03), .20, gilt, 26, .01, r2=.17), rod((0, 0, .03), (0, 0, .74), .026, gilt, 16), rod((0, 0, .70), (0, 0, .74), .10, iron, 18)
            turned((0, 0, .74), UP, X, [(0, .17), (.015, .19), (.05, .195), (.075, .18), (.085, .13), (.086, .0)], seat, 26), rod((0, 0, .735), (0, 0, .748), .192, gilt, 26)
            k.ring(rrect(-.13, -.13, .13, .13, .13), rrect(-.148, -.148, .148, .148, .148), (0, 0, .30), X, Y, .012, 0, gilt, .004)
            for q in range(3):
                run([(0, 0, .306), (.14*cos(q*tau/3), .14*sin(q*tau/3), .306)], .008, gilt)


def booth():
    """The bench under the window, two small tables with a low lamp each, three round chairs turned to the horn."""
    x0, y0, x1, y1 = pl.BENCH
    slab(rrect(x0, y0, x1, y1-.04, .06), (0, 0, .36), X, Y, .28, wood, .010)
    n = 4
    for i in range(n):
        a, b = x0+.02+i*(x1-x0-.04)/n, x0+.02+(i+1)*(x1-x0-.04)/n
        slab(rrect(a+.006, y0+.02, b-.006, y1, .06), (0, 0, .50), X, Y, .14, seat, .035), slab(rrect(a+.006, .50, b-.006, .90, .05), (0, y0+.14, 0), X, Z, .12, seat, .03)
    with set_down((x0+.45, .34, .56), 25, (12, 0)):
        slab(rrect(-.20, -.18, .20, .18, .07), (0, 0, .05), X, Y, .10, gilt, .04)
    for i, (x, y) in enumerate(pl.TABLES):
        rod((x, y, 0), (x, y, .03), .24, gilt, 28, .01, r2=.20), rod((x, y, .03), (x, y, .69), .030, gilt, 16), rod((x, y, .69), (x, y, .73), .34, wood, 36, .010), rod((x, y, .700), (x, y, .718), .346, gilt, 36)
        rod((x-.12, y-.10, .73), (x-.12, y-.10, .75), .055, gilt, 18, .004), rod((x-.12, y-.10, .75), (x-.12, y-.10, .90), .010, gilt, 10)
        turned((x-.12, y-.10, .87), UP, X, [(0, .10), (.03, .098), (.10, .055), (.105, .05), (.03, .09)], plum if i else coral, 24), ball((x-.12, y-.10, .905), .028, lit, n=10)
        tumbler((x+.12, y-.05, .73), fill=rust if i else None)
        if i:
            R.sign('NO TALK', (x+.08, y+.16, .7315), UP, .16, .11, tilt=-20)
            for q in range(5):
                c = float(g.uniform(0, 6))
                with set_down((x+.02+.03*q, y+.02+.02*(q % 2), .7315+.001*q), c*57):
                    box((0, 0, 0), (.060, .09, .001), (cream, plum)[q % 2], 0)
        else:
            with set_down((x+.05, y+.17, .765), 50, (90, 0)):
                rod((0, 0, 0), (0, .09, 0), .030, pane, 14, r2=.035)
    for x, y, t in ((3.95, 1.95, 118), (5.30, 2.10, 72), (2.55, 1.75, 150)):   # round chairs
        with set_down((x, y, 0), t-90):
            rod((0, 0, 0), (0, 0, .03), .22, gilt, 26, .01, r2=.18), rod((0, 0, .03), (0, 0, .30), .035, gilt, 16)
            turned((0, 0, .28), UP, X, [(0, .10), (.03, .27), (.10, .31), (.15, .30), (.165, .24), (.17, .0)], seat, 30)
            vs = []
            m, h = 21, 7
            for i in range(m):
                a = -2.0+4.0*i/(m-1)
                rise = .36*(1-.55*abs(a/2.0)**2.2)
                for j in range(h):
                    q = j/(h-1)
                    vs.append((sin(a)*(.31+.05*q), -cos(a)*(.31+.05*q), .34+q*rise))
            o = k.mesh(vs, [(i*h+j, (i+1)*h+j, (i+1)*h+j+1, i*h+j+1) for i in range(m-1) for j in range(h-1)], seat, smooth=True)
            o.modifiers.new('Pad', 'SOLIDIFY').thickness = .055
            run([vs[i*h+h-1] for i in range(m)], .018, wood, sides=2)


def the_rest():
    s, w, n = WL['S'], WL['W'], WL['N']
    R.slider('W', 0, navy, stripe=gilt, text='BACK BAR', plate=plum)
    a, b, lo, hi = s.holes[1]
    R.board('WAY OUT', s.p((a+b)/2, 0, 2.49), s.n, 1.02, .22, plum)
    R.broken('S', 0, 16)
    R.sign('TONIGHT', w.p(3.3, .012, 1.62), w.n, .34, .30)
    slab(rrect(3.09, 1.43, 3.51, 1.81, .02), w.p(0, .010, 0), w.d, UP, .010, wood, .004)
    R.extinguisher('N', 1.05, 'FIRE')
    R.work_lamp(*pl.LAMP, -100, (-.34, -.52))
    # glasses hung by their feet over the counter, on a rail that has let go at one end
    with set_down((4.7, 3.55, 2.32), 0, (0, 3.5)):
        for y in (-.16, 0, .16):
            run([(-1.5, y, 0), (1.5, y, 0)], .010, gilt)
        for x in (-1.5, 0, 1.5):
            box((x, 0, .012), (.05, .44, .02), wood, .004)
        for x in (-1.3, 0., 1.3):
            run([(x, 0, .02), (x, 0, H-2.32)], .008, steel)
        for i in range(19):
            for j, y in enumerate((-.08, .08)):
                if (i*7+j*5) % 9 in (0, 4, 5) or i in (9,):
                    continue
                x = -1.4+i*.155
                turned((x, y, -.012), -UP, X, [(0, .034), (.004, .034), (.010, .005), (.075, .005), (.09, .022), (.12, .038), (.165, .034), (.12, .035), (.092, .018)], pane, 12)
    for i in range(22):                                              # and those that did not hold
        x, y, t = float(g.normal(3.6, .5)), float(g.normal(4.35, .16)), float(g.uniform(0, 6))
        q = float(g.uniform(.012, .035))
        shard([(x, y, .008), (x+q*cos(t), y+q*sin(t), .008), (x+q*cos(t+1.9), y+q*sin(t+1.9), .014)]) if callable(shard) else quad([(x, y, .006), (x+q*cos(t), y+q*sin(t), .006), (x+q*cos(t+.9)*1.2, y+q*sin(t+.9)*1.2, .010), (x+q*cos(t+1.8), y+q*sin(t+1.8), .006)], shard)
    for x, y, t, m in ((2.3, 2.35, 40, bottle_b), (2.62, 2.18, 130, bottle_g), (.35, 3.42, 80, bottle_b)):
        with set_down((x, y, .040), t, (90, 0)):
            bottle((0, 0, 0), .038, .29, m, m, paper)
    R.sheets_down(4, (1.0, 2.4), (.6, 2.0), 'TONIGHT')


red_ = k.flat('Needle', (.85, .22, .14), .4)
horn(), back_bar(), counter(), stools(), booth(), the_rest()
lx, ly = pl.LAMP
rs.done(R, {'door': ((1.15, .3, 1.62), (5.0, 3.4, 1.15), 18), 'horn': ((3.0, 2.3, 1.55), (6.6, 1.55, 1.3), 24), 'bottles': ((3.3, 2.2, 1.62), (5.0, 5.2, 1.4), 20), 'booth': ((5.9, 2.95, 1.62), (3.2, .5, .7), 18),
            'behind': ((6.7, 4.4, 1.65), (1.5, 2.4, 1.1), 18), 'hub': ((3.6, -1.7, 1.65), (5.0, 4.6, 1.3), 21)},
        [('SPOT', (lx+.15, ly-.03, 1.72), (6.4, 1.9, 1.40), 230, WARM, .06, 84), ('POINT', (lx+.18, ly, 1.80), (0, 0, 0), 18, WARM, .08),
         ('POINT', (3.95, 3.72, 1.36), (0, 0, 0), 26, (1., .60, .28), .05), ('POINT', (5.0, 4.45, 1.5), (0, 0, 0), 9, (1., .62, .30), .10),
         ('AREA', (4.5, -1.3, 2.4), (4.3, 2.4, .6), 60, COOL, (3.0, 1.0)), ('AREA', (1.3, -1.2, 2.3), (1.5, 2., .3), 34, COOL, (1.2, 1.2)), ('POINT', (3.5, 1.2, 2.62), (0, 0, 0), 3, COOL, .1),
         ('POINT', (-1.6, 4.4, 1.9), (0, 0, 0), 14, AMBER, .1),
         *([('AREA', (4., 2.6, H-.2), (4., 2.6, 0), 50, (1., .84, .66), (1.8, .6)), *[('AREA', (3.7+q*.92, 5.2, 2.07), (3.7+q*.92, 5.1, 1.), 7, (1., .8, .55), (.8, .05)) for q in range(4)]] if POWER else [])],
        'bar')
