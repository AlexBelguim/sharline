"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/records.py -- --shots <folder> [names...] [--power]
With nothing after it, it writes records.blend and the game's records.glb, in the hub's own frame.

The keepsake room: two walls of small numbered boxes. Where each thing stands is in records_places.py; the shell and the small things are
room_set.py's.
"""
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parent))
import records_places as pl
import room_set as rs
from room_set import *                                                           # noqa: F403
from room_kit import part

R = Room(pl, 'Keep')
bone, plum, gilt = R.coat('Bone', 'Plum', 'Brass')
wood = k.finish(R.sheets['Wood'], 1.2)
W, D, H = pl.W, pl.D, pl.H
felt, knit, tin, doll, sky, leather = k.flat('Felt', (.16, .30, .25), .95), k.flat('Knit', (.80, .62, .30), .95), k.flat('Tin', (.36, .50, .58), .35, .3), k.flat('Doll', (.74, .56, .42), .9), k.flat('Sky', (.42, .62, .70), .8), k.flat('Leather', (.36, .21, .13), .7)
gold, wax = k.flat('Gold', (.88, .66, .28), .25, .9), k.flat('Ribbon', (.70, .20, .20), .6)
WL = R.shell(bone, plum, rim=gilt)
R.above()
g = R.g


# what people kept: each stands at its own origin, some ten centimetres of it
def shoe():
    for s in (0, 1):
        with set_down((s*.075, .01*s, 0), -8*s):
            slab([(-.028, -.06), (.028, -.06), (.032, .03), (.018, .065), (-.018, .065), (-.032, .03)], (0, 0, .012), X, Y, .012, cream, .004)
            ball((0, .025, .024), .031, wax, (1, 1.25, .72), 12), rod((0, -.030, .012), (0, -.034, .062), .028, wax, 14, r2=.025), rod((0, -.034, .0622), (0, -.034, .063), .021, tar, 12)
            run([(-.027, -.004, .036), (0, .002, .052), (.027, -.004, .036)], .004, cream)


def watch():
    rod((0, 0, 0), (0, 0, .012), .030, gold, 24, .003), rod((0, 0, .012), (0, 0, .0135), .025, cream, 22), box((0, .008, .0142), (.0022, .017, .001), tar, 0), box((.006, 0, .0142), (.013, .0022, .001), tar, 0)
    k.ring(rrect(-.008, .03, .008, .046, .008), rrect(-.012, .026, .012, .050, .012), (0, 0, .004), X, Y, .004, 0, gold, .001), hang((0, .048, .006), (.09, .10, .004), .0, .003, gold), hang((.09, .10, .004), (.12, .02, .004), .0, .003, gold)


def bear():
    ball((0, 0, .055), .050, doll, (1, .85, 1.1), 16), ball((0, -.006, .128), .040, doll, n=16), ball((0, -.040, .120), .017, cream, (1, .8, .8), 10), ball((0, -.053, .124), .006, tar, n=8)
    for s in (-1, 1):
        ball((s*.028, 0, .160), .015, doll, (1, .6, 1), 10), ball((s*.014, -.040, .138), .0045, tar, n=6), ball((s*.035, -.045, .022), .022, doll, (.8, 1.5, .8), 10), ball((s*.052, -.018, .078), .018, doll, (.8, 1, 1.6), 10)
    run([(-.03, -.03, .095), (0, -.045, .092), (.03, -.03, .095)], .006, wax)


def letters():
    for i in range(6):
        with set_down((0, 0, .003*i), 3*(i % 3)-3):
            box((0, 0, .0015), (.16, .10, .0025), (paper, cream)[i % 2], 0)
    run([(-.081, 0, .0), (-.081, 0, .020), (.081, 0, .020), (.081, 0, 0)], .0035, wax), run([(0, -.051, 0), (0, -.051, .020), (0, .051, .020), (0, .051, 0)], .0035, wax)
    for s in (-1, 1):
        run([(0, 0, .021), (s*.022, .012, .030), (s*.030, -.002, .024), (0, 0, .021)], .003, wax)


def photo(stand=True):
    with set_down((0, 0, .0), 0, (-14, 0) if stand else (-90, 0)):
        k.ring(rrect(-.055, .012, .055, .092, .004), rrect(-.066, 0, .066, .104, .006), (0, 0, 0), X, Z, .010, 0, gilt, .002), R.sign('PHOTO', (0, .0, .052), -Y, .112, .082), box((0, .006, .052), (.12, .004, .09), tar, 0)


def music():
    box((0, 0, .025), (.12, .085, .05), wood, .005), box((0, .045, .085), (.12, .010, .085), wood, .003), rod((0, .0, .05), (0, 0, .056), .030, gold, 18), ball((0, 0, .078), .014, cream, (1, 1, 1.5), 10), rod((0, 0, .056), (0, 0, .066), .016, sky, 12, r2=.006)
    run([(.06, 0, .025), (.078, 0, .025), (.078, 0, .040)], .003, gold)


def trowel():
    slab([(-.026, 0), (.026, 0), (.020, .085), (0, .12), (-.020, .085)], (0, 0, .010), X, Y, .004, steel, .001), run([(0, .0, .008), (0, -.025, .018), (0, -.04, .018)], .005, steel), rod((0, -.04, .018), (0, -.12, .018), .012, wood, 12, .003)


def seeds():
    for i in range(3):
        with set_down((.045*i-.045, .0, 0), 12*i-10, (-12, 0)):
            box((0, 0, .055), (.065, .006, .10), (paper, knit, sky)[i], .001), box((0, -.004, .065), (.045, .001, .045), (leaf, coral, amber)[i], 0)


def cap():
    ball((0, 0, .012), .070, knit, (1, 1, .85), 18), k.ring(rrect(-.066, -.066, .066, .066, .066), rrect(-.074, -.074, .074, .074, .074), (0, 0, .004), X, Y, .020, 0, cream, .005), ball((0, 0, .080), .018, cream, n=10)


THINGS = [shoe, watch, bear, letters, photo, music, trowel, seeds, cap]


def boxes(P, U, n, slug, pulled, gone, first):
    """One wall of n columns of boxes. P(u, v, z): u along, v in from its front; pulled and gone by (column, row)."""
    bw, bh = pl.BOX
    L, z0, z1, dd = n*bw, pl.Z0, pl.Z0+pl.ROWS*bh, .42
    out = P(0, 0, 0)-P(0, 1, 0)
    turn = {(0, -1): 0, (-1, 0): -90}[(round(out.x), round(out.y))]
    big = lambda u, v, z, w, d, h, m, r=.004: box(P(u, v, z), (w, d, h) if abs(U.x) > .5 else (d, w, h), m, r)
    big(L/2, dd/2+.03, .07, L-.02, dd-.06, .14, iron), big(L/2, dd-.01, (z0+z1)/2, L, .02, z1-z0, tar, 0)
    big(L/2, dd/2-.01, z1+.045, L+.02, dd+.02, .09, wood, .012), big(L/2, dd/2-.01, z0-.012, L+.02, dd+.02, .024, wood, .006)
    for i in range(n+1):
        big(i*bw, dd/2, (z0+z1)/2, .012, dd, z1-z0, gilt if i % 6 == 0 else plum, .002)
    for j in range(1, pl.ROWS):
        big(L/2, dd/2+.002, z0+j*bh, L, dd-.004, .010, plum, 0)
    c = first
    for i in range(n):
        for j in range(pl.ROWS):
            u, z = (i+.5)*bw, z0+(j+.5)*bh
            if (i, j) in gone:
                if (i+j) % 3 == 0:                                   # forced, and what was in it left there
                    with set_down(P(u, .12, z-bh/2+.005), turn+float(g.uniform(-20, 20))):
                        THINGS[(i*2+j) % len(THINGS)]()
                continue
            q = pulled.get((i, j), 0.)
            with set_down(P(u, -q, z), turn, (0, 0) if q < .2 else (float(q)*10, 0)):
                f = (gilt, bone, bone, bone, plum)[(i*7+j*3) % 5] if (i*5+j) % 13 == 0 else bone
                box((0, .010, 0), (bw-.022, .020, bh-.020), f, .006)
                run([(-.036, 0, -.030), (-.032, -.018, -.040), (.032, -.018, -.040), (.036, 0, -.030)], .0045, gilt)
                c += 1
                R.sign(pl.NUMBERS[(c*5+j) % 12], (0, -.0008, .042), -Y, .105, .046), rod((.095, .001, -.035), (.095, -.004, -.035), .011, gilt, 10)
                if q:
                    for s in (-1, 1):
                        box((s*(bw/2-.02), .19, -.030), (.006, .34, .12), plum, 0)
                    box((0, .19, -.088), (bw-.04, .34, .006), felt, 0), box((0, .36, -.030), (bw-.04, .006, .12), plum, 0)
                    if q > .12:
                        with set_down((0, .115, -.084), float(g.uniform(-15, 15))):
                            THINGS[(i+j) % len(THINGS)]()
    return z1


def walls():
    x0, y0, x1, _ = pl.WALL_N
    n = int((x1-x0+.001)/pl.BOX[0])
    P = lambda u, v, z: Vector((x0+u, y0+v, z))
    z1 = boxes(P, X, n, 'N', {(2, 5): .20, (3, 3): .10, (6, 4): .24, (9, 5): .16, (8, 2): .06, (11, 6): .20, (13, 7): .22, (14, 4): .12, (5, 6): .04},
               {(1, 4), (1, 5), (2, 4), (3, 5), (3, 6), (4, 4), (4, 5), (5, 3), (5, 5), (6, 6), (7, 5), (7, 4), (8, 6), (9, 3), (10, 4), (10, 5), (12, 5), (13, 6), (14, 6)}, 0)
    a, b = pl.WALL_E[1], pl.WALL_E[3]
    m = int((b-a+.001)/pl.BOX[0])
    Q = lambda u, v, z: Vector((pl.WALL_E[0]+v, b-u, z))
    boxes(Q, -Y, m, 'E', {(3, 5): .18, (6, 4): .22, (8, 6): .08}, {(2, 4), (4, 5), (4, 6), (5, 4), (7, 5), (9, 3), (1, 6)}, 90)
    box((W-.21, (b+D)/2, 1.27), (.42, D-b-.004, 2.42), wood, .008), box((x1+.02, (y0+D)/2, 1.27), (.08, D-y0, 2.42), wood, .008)
    R.board('KEPT FOR YOU', ((x0+x1)/2, y0+.13, z1+.215), -Y, 1.5, .23, plum, .02)
    for s in (-1, 1):                                                # a trough of light over the boxes
        cx = (x0+x1)/2+s*1.75
        box((cx, y0-.20, z1+.16), (1.5, .07, .05), gilt, .012), box((cx, y0-.20, z1+.132), (1.4, .045, .008), lit, .002)
        for q in (-.5, .5):
            run([(cx+q, y0+.1, z1+.09), (cx+q, y0+.0, z1+.19), (cx+q, y0-.19, z1+.175)], .009, gilt)
    # the rail the ladder rolls on
    z = pl.Z0+8*pl.BOX[1]
    run([(x0+.05, y0-.07, z), (x1-.45, y0-.07, z)], .014, gilt, sides=2)
    for i in range(6):
        x = x0+.306+i*.918
        run([(x, y0+.004, z), (x, y0-.07, z)], .009, gilt)
    lx = pl.LADDER
    a, b = Vector((0, 3.74, .05)), Vector((0, y0-.085, 2.22))
    for s in (-.21, .21):
        with set_down((lx+s, 0, 0)):
            d = (b-a).normalized()
            slab([(-.032, 0), (.032, 0), (.032, (b-a).length), (-.032, (b-a).length)], a-X*.013, Vector((0, d.z, -d.y)), d, .026, wood, .004)
        rod((lx+s-.02, 3.74, .045), (lx+s+.02, 3.74, .045), .045, rubber, 18), run([(lx+s, y0-.10, z+.03), (lx+s, y0-.07, z+.045), (lx+s, y0-.045, z)], .010, gilt)
    for i in range(7):
        q = a.lerp(b, (i+1)/7.6)
        box((lx, q.y, q.z), (.41, .085, .022), wood, .005)


def desk():
    """Where they were handed over: a leather top, the list, a lamp; one box open on it, not theirs and they knew it."""
    x0, y0, x1, y1 = pl.DESK
    w, d = x1-x0, y1-y0
    with set_down((x0, y0, 0)):
        slab(rrect(0, 0, w, d, .06), (0, 0, .80), X, Y, .04, wood, .012), slab(rrect(.09, .09, w-.09, d-.09, .04), (0, 0, .802), X, Y, .003, plum, 0)
        slab(rrect(.08, .08, w-.08, .75, .03), (0, .08, 0), X, Z, .025, wood, .006)
        for i in range(3):
            a = .14+i*(w-.28)/3
            slab(rrect(a+.03, .16, a+(w-.28)/3-.03, .68, .03), (0, .074, 0), X, Z, .008, plum, .003)
        for a, b in ((.05, .55), (w-.55, w-.05)):
            box(((a+b)/2, d/2+.06, .41), (b-a, d-.18, .68), wood, .008), box(((a+b)/2, d/2+.06, .035), (b-a-.05, d-.24, .07), iron, .003)
        for i in range(6):
            c, z = (.30 if i < 3 else w-.30), .19+.215*(i % 3)
            with part(f'Keep_Desk_Drawer{i+1}', (c, d, z)):
                box((c, d-.022, z), (.48, .024, .20), plum, .008), run([(c-.09, d-.01, z+.03), (c-.08, d+.024, z+.03), (c+.08, d+.024, z+.03), (c+.09, d-.01, z+.03)], .008, gilt, sides=2)
        with set_down((.30, .56, .802), -35):                        # the lamp
            rod((0, 0, 0), (0, 0, .022), .085, gilt, 24, .006), run([(0, 0, .02), (0, 0, .30), (0, -.06, .37)], .010, gilt, sides=2)
            rod((0, -.09, .30), (0, -.075, .39), .10, plum, 24, .004, r2=.045), ball((0, -.092, .315), .032, lit, n=10)
        # the list, a pen on its chain
        with set_down((.86, .30, .803), 6):
            box((-.155, 0, .008), (.30, .40, .016), paper, .003, (0, 1.5, 0)), box((.155, 0, .008), (.30, .40, .016), paper, .003, (0, -1.5, 0)), box((0, 0, .001), (.64, .43, .004), leather, .002)
            R.sign('LIST', (-.155, 0, .0215), UP, .27, .36), R.sign('LIST', (.155, 0, .0215), UP, .27, .36), rod((.05, -.10, .028), (.17, -.04, .028), .005, gold, 8)
        # the box, its lid off, tissue, what was in it laid out in a row
        with set_down((1.34, .44, .803), -14):
            for a, b, sx, sy in ((0, -.14, .26, .006), (0, .14, .26, .006), (-.13, 0, .006, .28), (.13, 0, .006, .28)):
                box((a, b, .055), (sx, sy, .11), plum, .001)
            box((0, 0, .004), (.25, .27, .006), felt, 0)
            vs = [((a-.5)*.30+.02*sin(b*9), (b-.5)*.30, .06+.05*abs(a-.5)*2+.018*sin(a*11+b*7)) for a in np.linspace(0, 1, 9) for b in np.linspace(0, 1, 9)]
            cloth(vs, 9, 9, paper, .002)
            with set_down((0, 0, .075), 30):
                bear()
        for i, (f, x, y, t) in enumerate(((shoe, 1.10, .17, 25), (photo, 1.62, .60, -30), (watch, 1.33, .15, 80), (letters, 1.60, .22, -12))):
            with set_down((x, y, .803), t):
                f()
        R.sign('NOT OURS', (1.12, .575, .8045), UP, .20, .09, tilt=-9)
    # the clerk's chair, turned to the wall of boxes
    with set_down((3.45, 3.08, 0), 14):
        rod((0, 0, .30), (0, 0, .46), .030, gilt, 14)
        for q in range(5):
            t = q*tau/5
            run([(0, 0, .12), (.26*cos(t), .26*sin(t), .07)], .016, gilt), ball((.26*cos(t), .26*sin(t), .032), .032, tar, n=10)
        rod((0, 0, .08), (0, 0, .30), .042, iron, 16), slab(rrect(-.23, -.22, .23, .22, .10), (0, 0, .54), X, Y, .08, leather, .030)
        slab(rrect(-.21, .64, .21, 1.0, .10), (0, .245, 0), X, Z, .06, leather, .025), run([(0, .16, .47), (0, .28, .50), (0, .29, .74)], .014, gilt, sides=2)


def trolley():
    """Returns, day one: the first forty, set out on a trolley with their names tied on."""
    x0, y0, x1, y1 = pl.TROLLEY
    w, d = x1-x0, y1-y0
    with set_down((x0, y0, 0)):
        for x in (.03, w-.03):
            for y in (.03, d-.03):
                run([(x, y, .09), (x, y, .90)], .013, gilt, sides=2), ball((x, y, .045), .045, tar, (.5, 1, 1), 14)
        for z in (.20, .54, .88):
            slab(rrect(0, 0, w, d, .03), (0, 0, z), X, Y, .022, wood, .006), run([(.03, .03, z+.06), (w-.03, .03, z+.06), (w-.03, d-.03, z+.06), (.03, d-.03, z+.06)], .006, gilt, True)
        run([(w-.03, .03, .88), (w+.07, .03, .97), (w+.07, d-.03, .97), (w-.03, d-.03, .88)], .013, gilt, sides=2)
        for j, z in enumerate((.20, .54, .88)):
            for i in range(3):
                for q in range(2 if j < 2 else 1):
                    if (i+j*2+q) % 5 == 4:
                        continue
                    with set_down((.17+.28*i, d/2+.02*(i % 2), z+.062+.125*q), float(g.uniform(-9, 9))):
                        box((0, 0, 0), (.24, .32, .12), (bone, plum, bone, felt)[(i+j+q) % 4], .006), run([(-.121, 0, -.03), (-.121, 0, .0615), (.121, 0, .0615), (.121, 0, -.03)], .0035, wax)
                        R.sign('FOR MIRA' if (i, j) == (1, 2) else pl.NUMBERS[(i*3+j*4+q) % 12], (0, -.161, .01), -Y, .12, .05)
        R.board('RETURNS', (w/2, .0, .40), -Y, .42, .11, gilt, .02)


def the_rest():
    s, w = WL['S'], WL['W']
    R.slider('W', 0, bone, stripe=gilt, text='LONG STORE', plate=plum)
    a, b, lo, hi = s.holes[1]
    R.board('WAY OUT', s.p((a+b)/2, 0, 2.49), s.n, 1.02, .22, plum)
    R.broken('S', 0, 21)
    R.extinguisher('S', W-2.35, 'FIRE')
    R.sign('ASK', w.p(2.36, .004, 1.62), w.n, .30, .16)
    R.work_lamp(*pl.LAMP, -28, (-.44, -.36))
    # a pot whose fern went to straw
    with set_down((.27, 4.49, 0)):
        straw = k.flat('Straw', (.62, .52, .30), .9)
        rod((0, 0, 0), (0, 0, .40), .15, plum, 24, .012, r2=.21), rod((0, 0, .38), (0, 0, .385), .19, k.flat('Earth', (.27, .20, .15), .95), 22)
        for i in range(14):
            a, l = i*2.4, .30+.05*(i % 4)
            run([(0, 0, .38), (cos(a)*l*.35, sin(a)*l*.35, .38+l*.9), (cos(a)*l*.62, sin(a)*l*.62, .38+l*.75), (cos(a)*l*.72, sin(a)*l*.72, .38+l*.3)], .005, straw)
    # the pry bar where they stopped, boxes on the floor, what fell out of them
    run([(2.02, 3.55, .014), (2.55, 3.82, .014), (2.62, 3.87, .04)], .013, coral, sides=2)
    for i, (x, y, t, m, n) in enumerate(((1.75, 3.62, 30, bone, 1), (2.75, 4.02, -14, bone, 4), (3.95, 3.86, 65, plum, 7), (5.55, 3.30, 12, bone, 10), (5.66, 2.35, 100, bone, 3))):
        with set_down((x, y, 0), t):
            for a, b, sx, sy in ((-.13, 0, .006, .34), (.13, 0, .006, .34), (0, .17, .27, .006)):
                box((a, b, .062), (sx, sy, .12), plum, 0)
            box((0, 0, .004), (.26, .34, .006), felt, 0), box((0, -.18, .10), (.284, .020, .20), m, .006), R.sign(pl.NUMBERS[n], (0, -.1908, .14), -Y, .105, .046)
            run([(-.036, -.19, .07), (-.032, -.208, .06), (.032, -.208, .06), (.036, -.19, .07)], .0045, gilt)
            if i in (1, 3):
                with set_down((0, .02, .008), 20):
                    (cap, trowel)[i == 3]()
    for f, x, y, t in ((letters, 2.18, 3.98, 40), (seeds, 1.55, 3.95, 10), (watch, 3.30, 3.98, 0), (music, 5.25, 3.55, 60), (bear, 5.30, 1.85, 200), (shoe, 4.35, 3.45, 130)):
        with set_down((x, y, .002), t):
            f()
    for i in range(7):                                               # letters nobody will send
        with set_down((float(g.uniform(1.8, 5.2)), float(g.uniform(3.2, 4.1)), .004+.001*i), float(g.uniform(0, 360))):
            box((0, 0, 0), (.16, .10, .0025), (paper, cream)[i % 2], 0), R.sign('MAIL', (0, 0, .0016), UP, .14, .08)
    R.sheets_down(5, (.9, 2.2), (.7, 2.0), 'LIST')


walls(), desk(), trolley(), the_rest()
lx, ly = pl.LAMP
rs.done(R, {'door': ((1.05, .3, 1.62), (4.2, 4.2, 1.1), 18), 'boxes': ((3.0, 2.75, 1.55), (2.4, 4.6, 1.15), 22), 'desk': ((4.9, 3.3, 1.62), (3.5, 1.9, .8), 22), 'east': ((2.3, 2.9, 1.62), (6.4, 2.2, 1.1), 20),
            'way_in': ((5.7, 3.9, 1.65), (.3, 1.6, 1.0), 18), 'hub': ((4.2, -1.7, 1.65), (3.4, 4.6, 1.3), 21)},
        [('SPOT', (lx+.12, ly+.15, 1.72), (3.2, 4.4, 1.25), 200, WARM, .06, 112), ('POINT', (lx+.12, ly+.18, 1.80), (0, 0, 0), 22, WARM, .08), ('POINT', (2.88, 2.28, 1.10), (0, 0, 0), 9, (1., .72, .42), .05),
         ('AREA', (4.1, -1.3, 2.4), (3.9, 2.4, .6), 60, COOL, (2.6, 1.0)), ('AREA', (1.3, -1.2, 2.3), (1.5, 2., .3), 34, COOL, (1.2, 1.2)), ('POINT', (1.55, 1.2, 2.62), (0, 0, 0), 3, COOL, .1),
         ('POINT', (-1.6, 3.5, 1.9), (0, 0, 0), 14, AMBER, .1),
         *([('AREA', (3.3, 2.4, H-.2), (3.3, 2.4, 0), 60, (1., .94, .84), (1.8, .6)), *[('AREA', (3.38+q*1.75, 4.16, 2.49), (3.38+q*1.75, 4.4, 1.2), 12, (1., .88, .7), (1.4, .05)) for q in (-1, 1)]] if POWER else [])],
        'records')
