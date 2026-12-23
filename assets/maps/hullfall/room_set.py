"""What every side room of the ship has, built from its places file (galley_places.py and the like): the shell with its frames,
coves and trim, the hole where a ceiling panel came down, broken windows, a sliding door, the salvagers' lamp, and small things to set about.
clinic.py was the first of them and keeps its own. A places file gives W, D, H, DADO, HOLES and GONE by wall ('N', 'E', 'S', 'W'; along x or y),
BLOCK (where no trim strip runs), OPEN, IN_HUB and TURN; `every(sk)` its sheets.
"""
from math import cos, pi, sin, tau
from pathlib import Path
import sys
import bpy
import numpy as np
import room_kit as k
from room_kit import (UP, Vector, amber, ball, box, brass, coral, cream, dead, deep, edge, foam, glass, hang, ice, iron, lamp, leaf, led, linen, paper, quad,
                      ring, rod, rrect, rubber, run, set_down, slab, steel, tar)
import room_skins as sk

ARGS = sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
POWER = '--power' in ARGS
LEAN = 5.                                             # how far she lies over, cryo_block.LEAN
X, Y, Z = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))
lit = lamp if POWER else k.bc.material('Ship_sleep', k.lin((.62, .66, .64)), .35)              # the game lights this one with the section
pane, shard = glass(), glass('Shard', (.62, .68, .67), .16)
SIDES = 'WNES'                                        # the way round with the room on the right


class Room:
    def __init__(s, pl, name):
        s.pl, s.name = pl, name
        s.sheets = {q['name'][len(name):]: k.skin(q) for q in pl.every(sk)}
        s.word = {t[0]: i for i, t in enumerate(pl.signs(sk))}
        s.signs = k.Signs(s.sheets['Signs'], len(s.word)//4, 4) if 'Signs' in s.sheets else None
        s.g = np.random.default_rng(77)

    def coat(s, *names):
        return [k.finish(s.sheets[n]) for n in names]

    def along(s, side, cuts):
        """Cuts given along x or y, as the wall counts them from its left."""
        n = {'E': s.pl.D, 'S': s.pl.W}.get(side)
        return [c if n is None else (n-c[1], n-c[0], *c[2:]) for c in cuts]

    def sign(s, text, c, n, w, h, **kw):
        s.signs.plate(s.word[text], c, n, w, h, **kw)

    def board(s, text, c, n, w, h, frame, r=.03):
        s.signs.panel(s.word[text], c, n, w, h, frame, r)

    # -------------------------------------------------------------------------------------------- the shell
    def shell(s, trim, post, foot=deep, rim=coral, slots=True):
        """Walls, floor, ceiling, coves, corner posts, light slots, trim strips and every frame."""
        pl = s.pl
        W, D, H = pl.W, pl.D, pl.H
        cut = {q: s.along(q, pl.HOLES.get(q, ())) for q in SIDES}
        gone = {q: s.along(q, pl.GONE.get(q, ())) for q in SIDES}
        at = dict(N=((0, D, 0), (1, 0), W), E=((W, D, 0), (0, -1), D), S=((W, 0, 0), (-1, 0), W), W=((0, 0, 0), (0, 1), D))
        s.w = w = {q: k.Wall(o, d, n, H, s.sheets[q], cut[q], gone[q]) for q, (o, d, n) in at.items()}
        quad([(0, 0, 0), (W, 0, 0), (W, D, 0), (0, D, 0)], s.sheets['Floor'])
        a, b, c, d = pl.OPEN or (0, 0, 0, 0)
        for x0, x1, y0, y1 in ((0, a, 0, D), (b, W, 0, D), (a, b, 0, c), (a, b, d, D)):
            if x1 > x0 and y1 > y0:
                quad([(x0, y1, H), (x1, y1, H), (x1, y0, H), (x0, y0, H)], s.sheets['Top'], [(x0/W, y1/D), (x1/W, y1/D), (x1/W, y0/D), (x0/W, y0/D)])
        # floor and ceiling turn up into the walls; the turn stops at the doors
        starts = dict(W=0., N=D, E=D+W, S=2*D+W)
        total = 2*(W+D)
        doors = sorted((starts[q]+h[0]-.11, starts[q]+h[1]+.11) for q in SIDES for h in cut[q] if h[2] < .02)
        corners = [(0., (0, 0)), (D, (0, D)), (D+W, (W, D)), (2*D+W, (W, 0))]

        def spot(t):
            t %= total
            q = max((q for q in SIDES if starts[q] <= t+1e-9), key=lambda q: starts[q])
            p = w[q].p(t-starts[q], 0, 0)
            return (p.x, p.y)
        for i, (_, e) in enumerate(doors):
            stop = doors[(i+1) % len(doors)][0]
            stop += total if stop <= e else 0
            mids = [(t+j*total, p) for j in (0, 1) for t, p in corners if e+.02 < t+j*total < stop-.02]
            k.coving([spot(e), *[p for _, p in sorted(mids)], spot(stop)], 0., .10, foot, steel, closed=False)
        k.coving([(0, 0), (0, D), (W, D), (W, 0)], H, .13, trim, steel, down=True)
        for i, q in enumerate('NESW'):
            w[q].corner(H, post if i else trim, .10)
        if slots:
            for y, t in ((D-.155, -1), (.155, 1)):
                box((W/2, y, H-.045), (W-.6, .055, .05), iron, .006), box((W/2, y+t*.004, H-.074), (W-.68, .034, .014), lit, .004)
                for i in range(7):
                    box((.5+i*(W-1.)/6, y, H-.045), (.03, .068, .062), steel, .004)
        for q in SIDES:
            z = pl.DADO
            off = sorted([(h[0]-.13, h[1]+.13) for h in cut[q]+gone[q] if h[2]-.1 < z < h[3]+.1]+[(c[0], c[1]) for c in s.along(q, pl.BLOCK.get(q, ()))])
            t = .1
            for lo, hi in [*off, (w[q].length-.1, 99)]:
                if lo-t > .12:
                    w[q].beam((t+lo)/2, .008, z, lo-t, .018, .034, steel, .004)
                t = max(t, hi)
            for i, h in enumerate(cut[q]):
                door = h[2] < .02
                w[q].frame(h, trim, r=.2 if door else .24, wide=.11 if door else .09, thick=.37 if q == 'S' else .3, trim=rim)
            for i, h in enumerate(gone[q]):
                w[q].torn(h, 5+i)
        return w

    def above(s, burst=None):
        """What shows where the ceiling panel came down: a duct, three lines, cables, and the panel by one edge."""
        a, b, c, d = s.pl.OPEN
        H, t = s.pl.H, .34
        inox = s.sheets.get('Steel') or steel
        quad([(a-.3, d+.3, H+t), (b+.3, d+.3, H+t), (b+.3, c-.3, H+t), (a-.3, c-.3, H+t)], deep)
        for p, q in (((a, c), (b, c)), ((b, c), (b, d)), ((b, d), (a, d)), ((a, d), (a, c))):
            quad([(*p, H), (*p, H+t), (*q, H+t), (*q, H)], tar)
        for i, x in enumerate(np.linspace(a+.12, b-.12, 4)):
            run([(x, c, H+.03), (x+(.03 if i > 1 else 0), (c+d)/2, H+.03), (x, d, H+.03)], .012, steel)
        box(((a+b)/2, c+.30, H+.19), (b-a+.2, .24, .16), inox, .02)
        for i in range(int((b-a)/.4)+1):
            box((a+.1+i*.4, c+.30, H+.19), (.03, .26, .18), steel, .005)
        for y, r, m in ((c+.62, .045, coral), (c+.76, .03, steel), (c+.88, .022, brass)):
            rod((a-.1, y, H+.2), (b+.1, y, H+.2), r, m)
            for x in (a+.3, b-.3):
                rod((x, y, H+.2), (x+.04, y, H+.2), r+.012, iron), rod((x+.02, y, H+.2), (x+.02, y, H+t), .008, steel, 6)
        for x, y, l, r, m in ((a+.27, d-.35, .55, .010, rubber), (a+.35, d-.31, .85, .012, coral), (b-.30, c+.30, .38, .009, brass), (b-.23, c+.23, .62, .012, rubber)):
            run([(x, y, H+.25), (x+.01, y, H+.02), (x+.03, y+.03, H-l*.5), (x+.02, y+.05, H-l)], r, m), rod((x+.02, y+.05, H-l+.002), (x+.02, y+.05, H-l-.03), r*.45, brass, 6)
        with set_down((a+.02, d-.02, H-.01), 0, (62, 0)):
            slab(rrect(0, c-d+.06, b-a-.06, 0, .05), (0, 0, 0), X, Y, .022, cream, .005)
            for y in np.linspace(c-d+.3, -.24, 3):
                box(((b-a)/2, y, .012), (b-a-.2, .03, .022), steel, .003)

    # -------------------------------------------------------------------------------------------- windows and doors
    def broken(s, side, i, seed=9, bits=26):
        """The glass of a window: teeth left in the frame, the rest on its sill and the floor."""
        p, g = s.w[side], np.random.default_rng(seed)
        a, b, lo, hi = p.holes[i]
        for up, base, way in ((False, lo, 1), (True, hi, -1)):
            u = a+.02
            while u < b-.05:
                wd = g.uniform(.10, .55)
                t = g.uniform(0, 1.)**2.2*.42+.02 if not up else g.uniform(0, 1.)**2*.24+.015
                u1 = min(b-.01, u+wd)
                tip = max(a+.02, min(u+wd*g.uniform(-.1, 1.1), b-.02))
                low = [g.uniform(0, .3)*t for _ in range(2)]
                vs = [p.p(u, -.12, base), p.p(u1, -.12, base), p.p(u1, -.12, base+way*low[0]), p.p(tip, -.12, base+way*t), p.p(u, -.12, base+way*low[1])]
                k.mesh(vs, [(0, 1, 2, 3, 4)], shard), run(vs[2:], .0016, edge)
                u = u1
        for _ in range(bits):
            c = p.p(g.uniform(a, b), abs(g.normal(.42, .3))+.14, .004)
            r, t = g.uniform(.02, .07), g.uniform(0, tau)
            k.mesh([c+Vector((r*cos(t+q)*(1+.5*(j == 0)), r*.8*sin(t+q), .002*j)) for j, q in enumerate((0, 2.0, 4.1))], [(0, 1, 2)], shard)
            run([c+Vector((r*cos(t), r*.8*sin(t), 0)), c+Vector((r*cos(t+2), r*.8*sin(t+2), 0))], .0012, edge)

    def slider(s, side, i, mat, over=.2, stripe=coral, text=None, plate=None):
        """A sliding leaf stuck `over` metres into its doorway, the door's plate, and its name."""
        p = s.w[side]
        a, b, lo, hi = p.holes[i]
        slab(rrect(a-.45, .03, a+over, hi-.02, .18, foot=False), p.p(0, -.10, 0), p.d, UP, .055, cream, .010)
        slab(rrect(a, .30, a+over-.07, .40, .02), p.p(0, -.097, 0), p.d, UP, .004, stripe, 0)
        p.beam(a+over-.015, -.085, 1.1, .03, .035, .26, edge, .01)
        slab(rrect(b+.18, 1.12, b+.30, 1.40, .03), p.p(0, .03, 0), p.d, UP, .03, iron, .008)
        p.beam(b+.24, .034, 1.32, .05, .008, .05, led if POWER else coral, .003), p.beam(b+.24, .034, 1.21, .06, .008, .08, steel, .003)
        if text:
            s.board(text, p.p((a+b)/2, 0, 2.49), p.n, 1.02, .22, plate)

    # -------------------------------------------------------------------------------------------- small things
    def carton(s, c, w, d, h, mat, text=None, turn=0.):
        with set_down(c, turn):
            box((0, 0, h/2), (w, d, h), mat, .003), box((0, 0, h+.0006), (w*.16, d, .001), paper, 0)
            if text:
                s.sign(text, (0, -d/2-.0012, h*.52), -Y, w*.9, min(h*.62, w*.36))

    def sheets_down(s, n, x, y, text=None):
        """Paper on the floor, between x and y ranges."""
        for i in range(n):
            a = s.g.uniform(0, tau)
            c, u, v = Vector((s.g.uniform(*x), s.g.uniform(*y), .006+.002*i)), Vector((cos(a), sin(a), 0))*.10, Vector((-sin(a), cos(a), 0))*.14
            quad([c-u-v, c+u-v, c+u+v+UP*.012, c-u+v], paper)
            if text and i % 3 == 0:
                s.sign(text, c+UP*.0105, UP, .17, .10, tilt=a*180/pi)

    def work_lamp(s, x, y, turn, battery=(.5, -.4)):
        """The salvagers' lamp on its three legs, looking along -y turned by `turn`; its battery and the lead between them."""
        with set_down((x, y, 0), turn):
            for a in (.4, 2.5, 4.6):
                run([(cos(a)*.42, sin(a)*.42, .01), (cos(a)*.03, sin(a)*.03, .82)], .013, amber, sides=2), ball((cos(a)*.42, sin(a)*.42, .016), .020, rubber, n=8)
            rod((0, 0, .62), (0, 0, 1.62), .015, edge, 12), rod((0, 0, .78), (0, 0, .86), .034, iron, 14), box((0, 0, 1.60), (.40, .035, .035), iron, .006)
            for q in (-1, 1):
                with set_down((q*.14, 0, 1.70), 0, (12, 0)):
                    slab(rrect(-.11, -.085, .11, .085, .02), (0, -.05, 0), X, Z, .07, amber, .010), slab(rrect(-.095, -.07, .095, .07, .015), (0, -.054, 0), X, Z, .004, lamp, 0)
                    for i in range(4):
                        box((0, .032, -.055+.036*i), (.19, .022, .010), iron, .002)
                    ring(rrect(-.10, -.075, .10, .075, .015), rrect(-.118, -.093, .118, .093, .024), (0, -.05, 0), X, Z, .018, -.01, iron, .003)
        bx, by = x+battery[0], y+battery[1]
        with set_down((bx, by, 0), 14):
            box((0, 0, .13), (.34, .22, .24), leaf, .018), box((0, 0, .255), (.30, .18, .02), tar, .008), run([(-.12, 0, .26), (-.11, 0, .32), (.11, 0, .32), (.12, 0, .26)], .011, edge, sides=2)
            for q, m in ((-1, coral), (1, tar)):
                rod((q*.09, -.09, .26), (q*.09, -.09, .285), .014, m, 10)
        mx, my = (x+bx)/2, (y+by)/2
        run([(bx-.08, by-.08, .28), (bx-.12, by-.14, .16), (bx-.16, by-.2, .012), (mx-.2, my-.25, .012), (mx-.05, my-.32, .012), (mx+.05, my-.1, .012), (x+.05, y-.02, .02), (x, y, .5)], .009, tar, sides=2)

    def extinguisher(s, side, u, text):
        p = s.w[side]
        q, d = p.p(u, .13, 0), p.d
        rod(q+UP*.42, q+UP*.86, .072, coral, 20, .02), ball(q+UP*.86, .070, coral, (1, 1, .6)), rod(q+UP*.89, q+UP*.96, .02, edge, 10), p.beam(u, .13, .975, .12, .028, .02, tar, .004)
        run([q+UP*.93+d*.03, q+UP*.86+d*.11, q+UP*.6+d*.10, q+UP*.5+d*.08], .010, tar)
        for z in (.50, .76):
            p.beam(u, .04, z, .17, .08, .03, steel, .004)
        s.sign(text, q+p.n*.0735+UP*.66, p.n, .07, .10)

    def merge(s):
        s.made = k.merge(s.name)
        return s.made


def bottle(c, r, h, body, cap=coral, label=None, n=12):
    c = Vector(c)
    rod(c, c+UP*h*.72, r, body, n, .003), rod(c+UP*h*.72, c+UP*h*.80, r, body, n, r2=r*.5), rod(c+UP*h*.80, c+UP*h, r*.55, cap, n)
    if label:
        rod(c+UP*h*.16, c+UP*h*.54, r*1.02, label, n)


def pull(P, u, v, z, half=.11, up=.0, mat=edge):
    """A bent bar handle on a front: P(u, v, z) with v negative toward the room."""
    run([P(u-half, v, z), P(u-half+.01, v-.036, z), P(u+half-.01, v-.036, z), P(u+half, v, z)], .009, mat, sides=2)


def crockery(c, n, r, mat, h=.018):
    for i in range(n):
        q = Vector(c)+UP*(i*h)
        rod(q, q+UP*h*.8, r*.62, mat, 20, r2=r)


def cloth(points, n, m, mat, thick=.006):
    """A sheet through an n by m grid of points."""
    o = k.mesh(points, [(i*m+j, (i+1)*m+j, (i+1)*m+j+1, i*m+j+1) for i in range(n-1) for j in range(m-1)], mat, smooth=True)
    o.modifiers.new('Cloth', 'SOLIDIFY').thickness = thick
    return o


def done(room, shots, lights, slug, budget=96000, exposure=.95, beyond=None):
    """Writes the game's model, or with --shots renders the pictures."""
    pl = room.pl
    made = room.merge()
    if not ARGS:
        k.export(made, slug, budget, pl.IN_HUB, k.Matrix.Rotation(LEAN*pi/180, 3, 'X'), pl.TURN)
        return
    W, D = pl.W, pl.D
    night = k.flat('Night', (.07, .085, .10), .9)                 # the dark outside its doors, so no hole shows
    far = room.sheets.get('Cream') or cream
    for x0, x1, y0, y1 in ((-3, W+5, -7, -.37), (W+.3, W+5, -.37, D+4), (-5, -.3, -.37, D+4), (-5, W+5, D+.3, D+4)):
        quad([(x0, y0, -.02), (x1, y0, -.02), (x1, y1, -.02), (x0, y1, -.02)], far)
    for p, q in (((-5, -7), (W+5, -7)), ((W+5, -7), (W+5, D+4)), ((W+5, D+4), (-5, D+4)), ((-5, D+4), (-5, -7))):
        quad([(*q, 0), (*p, 0), (*p, 5), (*q, 5)], night)
    for x in (-2, 1.6, 5.2, 8.8):
        box((x, -5.6, 2), (.5, .5, 4), far, .08)
    if beyond:
        beyond()
    sc = k.scene
    sc.render.engine = 'BLENDER_EEVEE'
    sc.eevee.taa_render_samples, sc.eevee.shadow_pool_size, sc.eevee.use_raytracing = 48, '1024', True
    sc.render.resolution_x, sc.render.resolution_y = 1600, 900
    sc.view_settings.view_transform, sc.view_settings.look, sc.view_settings.exposure = 'AgX', 'AgX - Medium High Contrast', exposure
    wd = bpy.data.worlds.new('w')
    wd.use_nodes = True
    bg = next(n for n in wd.node_tree.nodes if n.type == 'BACKGROUND')
    bg.inputs[0].default_value, bg.inputs[1].default_value = (.35, .45, .6, 1), .05
    sc.world = wd
    slots = [('AREA', (W/2, y, pl.H-.09), (W/2, y, 0), 26, (1., .92, .80), (W-.8, .06)) for y in (.2, D-.2)] if POWER else []
    for kind, p, t, watts, col, size, *cone in [*lights, *slots]:
        l = bpy.data.lights.new('l', kind)
        l.energy, l.color = watts, col
        if kind == 'SPOT':
            l.spot_size, l.spot_blend, l.shadow_soft_size = (cone[0] if cone else 70)*pi/180, .55, size
        elif kind == 'AREA':
            l.shape, l.size, l.size_y = 'RECTANGLE', *size
        else:
            l.shadow_soft_size = size
        o = bpy.data.objects.new('l', l)
        o.location = p
        o.rotation_euler = (Vector(t)-Vector(p)).to_track_quat('-Z', 'Y').to_euler()
        sc.collection.objects.link(o)
    cam = bpy.data.cameras.new('c')
    co = bpy.data.objects.new('c', cam)
    sc.collection.objects.link(co)
    sc.camera, cam.clip_start = co, .03
    i = ARGS.index('--shots')
    folder, want = Path(ARGS[i+1]), [a for a in ARGS[i+2:] if not a.startswith('--')]
    folder.mkdir(parents=True, exist_ok=True)
    for n, (e, t, f) in shots.items():
        if want and n not in want:
            continue
        co.location, cam.lens = e, f
        co.rotation_euler = (Vector(t)-Vector(e)).to_track_quat('-Z', 'Y').to_euler()
        co.rotation_euler.rotate_axis('Z', .055)                     # she lies over
        sc.render.filepath = str(folder/f"{slug}_{n}{'_power' if POWER else ''}.png")
        bpy.ops.render.render(write_still=True)


WARM, COOL, AMBER = (1., .80, .55), (.55, .75, 1.), (1., .5, .25)
