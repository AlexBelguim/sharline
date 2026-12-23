"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/clinic.py -- --shots <folder> [names...] [--power]
With nothing after it, it writes clinic.blend and the game's clinic.glb, in the hub's own frame.

The treatment room of the waking clinic, off the hub: the sample of how the ship's side rooms are to be built. Where each
thing stands is in clinic_places.py, its sheets come from room_skins.py, its walls and frames from room_kit.py.
"""
from math import cos, pi, sin, tau
from pathlib import Path
import sys
import bpy
import numpy as np
sys.path.insert(0, str(Path(__file__).resolve().parent))
import clinic_places as pl
import room_kit as k
import room_skins as sk
from room_kit import (UP, Vector, amber, ball, box, brass, coral, dead, deep, edge, foam, hang, ice, iron, lamp, leaf, led, linen, paper, part, quad,
                      ring, rod, rrect, rubber, run, set_down, slab, steel, tar)

ARGS = sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
POWER = '--power' in ARGS
W, D, H, DADO = pl.W, pl.D, pl.H, pl.DADO
X, Y, Z = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))
rng = np.random.default_rng(77)
sheets = {s['name'][6:]: k.skin(s) for s in pl.every(sk)}
cream, teal, inox = (k.finish(sheets[n]) for n in ('Cream', 'Teal', 'Steel'))
signs = k.Signs(sheets['Signs'], 4, 4)
(WARD, ONE, SIT, HANDS, OXYGEN, AIR, DRAIN, SHARPS, MEDICINES, LIST, DRESSINGS, SALTS, OUT, DRINK, DROPS, CHECK) = range(16)
lit = lamp if POWER else k.bc.material('Ship_sleep', k.lin((.62, .66, .64)), .35)              # the game lights this one with the section
pane = k.glass()
shard = k.glass('Shard', (.62, .68, .67), .16)


# ------------------------------------------------------------------------------------------------ the shell
def shell():
    f = lambda n, *b: pl.flip(n, *b)
    w = dict(N=k.Wall((0, D, 0), (1, 0), W, H, sheets['N'], gone=[pl.TORN]),
             E=k.Wall((W, D, 0), (0, -1), D, H, sheets['E'], f(D, pl.WARD_DOOR)),
             S=k.Wall((W, 0, 0), (-1, 0), W, H, sheets['S'], f(W, pl.HUB_DOOR, pl.WINDOW)),
             W=k.Wall((0, 0, 0), (0, 1), D, H, sheets['W']))
    quad([(0, 0, 0), (W, 0, 0), (W, D, 0), (0, D, 0)], sheets['Floor'])
    # the ceiling, cut round the panel that came down
    a, b, c, d = pl.OPEN
    for x0, x1, y0, y1 in ((0, a, 0, D), (b, W, 0, D), (a, b, 0, c), (a, b, d, D)):
        quad([(x0, y1, H), (x1, y1, H), (x1, y0, H), (x0, y0, H)], sheets['Top'], [(x0/W, y1/D), (x1/W, y1/D), (x1/W, y0/D), (x0/W, y0/D)])
    # floor and ceiling turn up into the walls; the turn stops at the doors
    s0, s1 = pl.HUB_DOOR[0]-.11, pl.HUB_DOOR[1]+.11
    e0, e1 = pl.WARD_DOOR[0]-.11, pl.WARD_DOOR[1]+.11
    for path in ([(s0, 0), (0, 0), (0, D), (W, D), (W, e1)], [(W, e0), (W, 0), (s1, 0)]):
        k.coving(path, .0, .10, deep, steel, closed=False)
    round_ = [(0, 0), (0, D), (W, D), (W, 0)]
    k.coving(round_, H, .13, cream, steel, down=True)
    for q, n in (('N', 0), ('E', 0), ('S', 0), ('W', 0)):
        w[q].corner(H, teal if n else cream, .10)
    # a slot of light along the north and south coves, dead without the ship's power
    for y, s in ((D-.155, -1), (.155, 1)):
        box((W/2, y, H-.045), (W-.6, .055, .05), iron, .006), box((W/2, y+s*.004, H-.074), (W-.68, .034, .014), lit, .004)
        for i in range(7):
            box((.5+i*(W-1.)/6, y, H-.045), (.03, .068, .062), steel, .004)
    # a trim strip where the two colours of the panels meet, stopped at whatever is fixed there
    strip = {'N': [(.1, .22), (1.52, 2.30), (4.0, 6.3)], 'E': [(.1, .94), (2.42, D-.1)], 'S': [(.1, .68), (2.32, 2.92), (5.58, W-.1)], 'W': [(.1, .75), (3.85, D-.1)]}
    for q, spans in strip.items():
        for a, b in spans:
            w[q].beam((a+b)/2, .008, DADO, b-a, .018, .034, steel, .004)
    w['E'].frame(w['E'].holes[0], cream), w['S'].frame(w['S'].holes[0], cream, thick=.37), w['S'].frame(w['S'].holes[1], cream, r=.24, wide=.09, thick=.37)
    w['N'].torn(pl.TORN, 5)
    w['E'].rail(3.36, 4.72, .88, amber), w['N'].rail(1.72, 2.26, .88, amber), w['W'].rail(4.02, 4.98, .88, amber)
    return w


def above():
    """What shows where the ceiling panel came down."""
    a, b, c, d = pl.OPEN
    t = .34
    quad([(a-.3, d+.3, H+t), (b+.3, d+.3, H+t), (b+.3, c-.3, H+t), (a-.3, c-.3, H+t)], deep)
    for p, q in (((a, c), (b, c)), ((b, c), (b, d)), ((b, d), (a, d)), ((a, d), (a, c))):
        quad([(*p, H), (*p, H+t), (*q, H+t), (*q, H)], tar)
    for x in np.linspace(a+.12, b-.12, 4):                       # the grid that held it, one hanger bent
        run([(x, c, H+.03), (x+(.03 if x > 1.2 else 0), (c+d)/2, H+.03), (x, d, H+.03)], .012, steel)
    box(((a+b)/2, c+.30, H+.19), (b-a+.2, .24, .16), inox, .02)
    for i in range(4):
        box((a+.1+i*.4, c+.30, H+.19), (.03, .26, .18), steel, .005)
    for y, r, m in ((c+.62, .045, coral), (c+.76, .03, steel), (c+.88, .022, brass)):
        rod((a-.1, y, H+.2), (b+.1, y, H+.2), r, m)
        for x in (a+.3, b-.3):
            rod((x, y, H+.2), (x+.04, y, H+.2), r+.012, iron)
            rod((x+.02, y, H+.2), (x+.02, y, H+t), .008, steel, 6)
    # the coral line is the one that let go: its burst joint over the sink
    rod((1.02, c+.62, H+.2), (1.10, c+.62, H+.2), .062, iron, 14, .005)
    run([(1.06, c+.62, H+.15), (1.07, c+.63, H+.05), (1.10, c+.66, H-.12), (1.12, c+.66, H-.2)], .024, coral)
    # cables hanging, one in a long loop to the wall
    for x, y, l, r, m in ((.62, 1.7, .55, .010, rubber), (.70, 1.74, .85, .012, coral), (1.45, 1.05, .38, .009, brass), (1.52, .98, .62, .012, rubber)):
        run([(x, y, H+.25), (x+.01, y, H+.02), (x+.03, y+.03, H-l*.5), (x+.02, y+.05, H-l)], r, m)
        rod((x+.02, y+.05, H-l+.002), (x+.02, y+.05, H-l-.03), r*.45, brass, 6)
    hang((1.62, 1.9, H+.05), (2.95, 3.05, H-.05), .22, .011, rubber)
    # the panel itself hangs by one edge
    with set_down((a+.02, d-.02, H-.01), 0, (62, 0)):
        slab(rrect(0, -1.24, b-a-.06, 0, .05), (0, 0, 0), X, Y, .022, cream, .005)
        for y in (-1.0, -.62, -.24):
            box(((b-a)/2, y, .012), (b-a-.2, .03, .022), steel, .003)


# ------------------------------------------------------------------------------------------------ the bed and what looks at it
def bed():
    x0, y0, x1, y1 = pl.BED
    cx, L, w = (x0+x1)/2, y1-y0, x1-x0
    slab(rrect(-w*.30, .28, w*.30, L-.10, .12), (cx, y0, .055), X, Y, .055, iron, .008)
    slab(rrect(-w*.22, .42, w*.22, L-.22, .10), (cx, y0, .44), X, Y, .40, teal, .02)
    for s in (-1, 1):                                            # its lift: two bright rams and their boots
        for y in (.62, L-.5):
            rod((cx+s*.13, y0+y, .40), (cx+s*.13, y0+y, .56), .028, edge, 14)
            rod((cx+s*.13, y0+y, .43), (cx+s*.13, y0+y, .475), .045, tar, 14, .006)
    # the shell, a boat with its foot turned up
    prof = [(0, .60), (.10, .55), (.5, .535), (L-.5, .535), (L-.06, .56), (L, .64), (L, .70), (L-.10, .685), (L-.5, .655), (.3, .655), (.02, .70)]
    slab([(y, z) for y, z in prof], (cx+w/2, y0, 0), Y, Z, w, cream, .025)
    slab([(y, z-.052) for y, z in prof[:4]]+[(y, z-.052) for y, z in [(L-.5, .60), (.5, .60), (.05, .66)]], (cx+w/2-.10, y0, 0), Y, Z, w-.2, teal, .01)
    # mattress in three cushions, the head end raised
    for a, b in ((.06, .72), (.735, 1.34)):
        slab(rrect(-w*.44, a, w*.44, b, .07), (cx, y0, .755), X, Y, .10, ice, .03)
    with set_down((cx, y0+1.36, .70), 0, (24, 0)):
        slab(rrect(-w*.44, 0, w*.44, .72, .10), (0, 0, .06), X, Y, .10, ice, .03)
        slab(rrect(-w*.40, 0, w*.40, .70, .08), (0, 0, -.045), X, Y, .03, steel, .008)
        slab(rrect(-.19, .44, .19, .66, .08), (0, .0, .115), X, Y, .07, linen, .03)
    for y in (.728, 1.35):
        rod((cx-w*.42, y0+y, .70), (cx+w*.42, y0+y, .70), .012, tar, 8)
    # a sheet pulled half off, over the near edge to the floor: folds, not a board
    n, m = 22, 16
    vs = []
    for i in range(n):
        for j in range(m):
            t, u = i/(n-1), j/(m-1)
            y = y0+.34+.72*u+.10*sin(t*3+.5)*(u-.3)
            s = t*1.32
            fold = .024*sin(u*21+3*t)+.014*sin(u*37+7*t)
            if s < .62:
                vs.append((cx-.22+s, y, .772+.012*sin(s*17+u*9)+abs(fold)*.55))
            else:
                q = s-.62
                bend = min(1., q/.09)
                vs.append((cx+.40+.045*bend+fold*(.5+1.3*q)+.03, y+.05*q*sin(u*5), .772-max(0., q-.02)))
    o = k.mesh(vs, [(i*m+j, (i+1)*m+j, (i+1)*m+j+1, i*m+j+1) for i in range(n-1) for j in range(m-1)], linen, smooth=True)
    o.modifiers.new('Cloth', 'SOLIDIFY').thickness = .006
    # side rail folded down on the window side, up on the other
    for s, z in ((-1, .95), (1, .52)):
        xx = cx+s*(w/2+.035)
        if s < 0:
            run([(xx, y0+.95, .60), (xx, y0+.95, z-.05), (xx, y0+1.0, z), (xx, y0+1.62, z), (xx, y0+1.67, z-.05), (xx, y0+1.67, .60)], .015, edge, sides=2)
            run([(xx, y0+.95, .78), (xx, y0+1.67, .78)], .010, edge)
        box((xx, y0+1.0, .60), (.04, .06, .09), iron, .008), box((xx, y0+1.62, .60), (.04, .06, .09), iron, .008)
    # straps let go, buckle hanging
    for y, t in ((1.18, .3), (.50, .2)):
        run([(cx-w*.45, y0+y, .75), (cx-w*.51, y0+y+.01, .70), (cx-w*.53, y0+y+.02, .70-t)], .014, coral)
        box((cx-w*.53, y0+y+.02, .69-t), (.012, .05, .055), edge, .004)
    # the bed's hand control on its curl of cable
    run([(cx+w*.36+.02*cos(a*1.6), y1-.62+.02*sin(a*1.6)-.004*a, .80-.0*a) for a in range(22)], .005, tar)
    box((cx+w*.34, y1-.78, .79), (.055, .12, .024), cream, .008, (0, 0, 12))
    for i in range(3):
        rod((cx+w*.34, y1-.81+.03*i, .80), (cx+w*.34, y1-.81+.03*i, .806), .009, (led if i == 0 and POWER else coral if i else tar), 10)


def scanner():
    """The ring she lay under, run down to the foot on its rails and left there."""
    cx, cy = pl.RING
    ax = Vector((cx, cy, 1.02))
    n = 40
    arc = [-.30*pi+1.6*pi*i/(n-1) for i in range(n)]
    pts = lambda r: [(r*cos(a), r*sin(a)) for a in arc]

    def band(r0, r1, front, back, mat, bev=.012, i0=0, i1=n):
        out, inn = pts(r1)[i0:i1], pts(r0)[i0:i1]
        w = X.cross(Z)                                           # -y: toward the foot
        slab(out+inn[::-1], ax+w*front, X, Z, front-back, mat, bev)
    band(.70, .90, .15, -.15, cream, .03)
    band(.685, .705, .11, -.11, tar, .004)
    band(.688, .700, .035, -.035, (led if POWER else dead), 0, 3, n-3)
    band(.79, .85, .157, .14, teal, .004)
    band(.79, .85, -.14, -.157, teal, .004)
    band(.893, .908, .05, -.05, iron, .004, 5, n-5)
    for i in range(3, n-3, 4):                                   # its joints
        a = (arc[i]+arc[i+1])/2
        d = Vector((cos(a), 0, sin(a)))
        for s in (-1, 1):
            rod(ax+d*.74+Y*(s*.149), ax+d*.74+Y*(s*.156), .010, edge, 8)
    for s in (-1, 1):                                            # feet, on a rail let into the floor either side
        x = cx+s*.52
        slab(rrect(-.24, .0, .24, .34, .07), (x+s*.02, cy-.20, .06), X, Z, -.40, cream, .025)
        slab(rrect(-.26, .0, .26, .07, .02), (x+s*.02, cy-.23, .045), X, Z, -.46, iron, .008)
        box((x+s*.02, cy-.02, .012), (.13, 2.35, .022), steel, .004), box((x+s*.02, cy-.02, .024), (.045, 2.3, .006), tar, 0)
        for y in (-1.12, 1.08):
            box((x+s*.02, cy+y, .045), (.16, .05, .07), coral, .01)
        for i in range(6):
            rod((x+s*.02+(.05 if i % 2 else -.05), cy-1.0+i*.38, .02), (x+s*.02+(.05 if i % 2 else -.05), cy-1.0+i*.38, .027), .009, edge, 6)
    # its picture, on an arm off the right shoulder, cracked
    a = .16*pi
    q = ax+Vector((cos(a)*.90, 0, sin(a)*.90))
    run([q, q+Vector((.12, -.03, .05)), q+Vector((.22, -.12, .05))], .022, iron, sides=2)
    ball(q+Vector((.22, -.12, .05)), .036, edge)
    with set_down(q+Vector((.24, -.16, .05)), 14, (-8, 0)):
        slab(rrect(-.25, -.17, .25, .17, .035), (0, -.02, 0), X, Z, .04, cream, .01)
        slab(rrect(-.225, -.145, .225, .145, .02), (0, -.0215, 0), X, Z, .006, tar, 0)
        if POWER:
            for i, (y, l) in enumerate(((.09, .34), (.05, .26), (.01, .30), (-.03, .2))):
                box((-.2+l/2, -.0225, y), (l, .002, .014), led, 0)
        for p, r in (((-.05, .03), 7),):
            for j in range(r):
                t = j*tau/r+.4
                l = .06+.10*((j*37) % 5)/5
                run([(p[0], -.0235, p[1]), (p[0]+cos(t)*l*.5+.008, -.0235, p[1]+sin(t)*l*.5), (min(.21, p[0]+cos(t)*l), -.0235, max(-.13, min(.13, p[1]+sin(t)*l)))], .0012, edge)
    signs.plate(ONE, ax+Vector((0, -.1525, .80))+Vector((0, -.006, 0)), -Y, .11, .10)
    # its cable in a chain along the floor to the wall
    for i in range(17):
        box((cx-.80+.0*i, cy+.05+i*.088, .03), (.07, .07, .045), iron if i % 2 else tar, .008)


def headwall(w):
    """The panel over the head of the bed: gases, sockets, a call light, the lamp's switch."""
    p, n = w['N'], w['N'].n
    slab(rrect(2.34, .97, 3.96, 1.60, .09), p.p(0, .065, 0), p.d, UP, .065, cream, .012)
    slab(rrect(2.40, 1.36, 3.90, 1.54, .05), p.p(0, .071, 0), p.d, UP, .012, teal, .004)
    for i, (u, s) in enumerate(((2.58, OXYGEN), (2.86, AIR), (3.14, DRAIN))):
        signs.plate(s, p.p(u, .0725, 1.45), n, .21, .085)
        slab(rrect(u-.075, 1.09, u+.075, 1.30, .03), p.p(0, .080, 0), p.d, UP, .02, inox, .006)
        q = p.p(u, .08, 1.21)
        rod(q, q+n*.035, .032, (brass, steel, amber)[i], 16, .004), rod(q+n*.035, q+n*.05, .020, tar, 12)
        for v in (-.055, .055):
            rod(p.p(u+v, .08, 1.11), p.p(u+v, .085, 1.11), .006, edge, 6)
    # the drain's jar and its tube
    q = p.p(3.14, .15, 1.08)
    rod(q, q-UP*.02, .045, iron, 16), rod(q-UP*.02, q-UP*.19, .05, pane, 16), rod(q-UP*.13, q-UP*.186, .046, amber, 16)
    run([q+n*.03-UP*.01, q+n*.09-UP*.1, q+n*.06-UP*.32+p.d*.05, q+n*.10-UP*.2+p.d*.14, p.p(3.34, .1, 1.05)], .006, pane)
    for i in range(3):
        u = 3.42+i*.14
        slab(rrect(u-.055, 1.12, u+.055, 1.27, .02), p.p(0, .074, 0), p.d, UP, .012, steel, .004)
        for v in (-.018, .018):
            box(p.p(u+v, .075, 1.20), (.008, .004, .03), tar, 0)
    rod(p.p(3.55, .07, 1.45), p.p(3.55, .09, 1.45), .034, coral, 18, .006), rod(p.p(3.72, .07, 1.45), p.p(3.72, .082, 1.45), .024, (led if POWER else tar), 14, .004)
    for u in (2.42, 3.88):
        for z in (1.03, 1.3):
            rod(p.p(u, .063, z), p.p(u, .069, z), .008, edge, 6)
    signs.panel(LIST, p.p(3.14, 0, 1.98), n, .62, .30, steel)
    # the mask, off its hook
    run([p.p(2.86, .13, 1.21), p.p(2.88, .2, 1.05), p.p(2.93, .24, .96), p.p(2.98, .32, .92)], .010, pane)


def droplamp():
    """The lamp over the bed: a ring on three arms; one arm let go, so it hangs and looks at the wrong wall."""
    x, y, r = pl.DROP
    rod((x, y, H), (x, y, H-.05), .20, cream, 28, .012), rod((x, y, H-.05), (x, y, H-.09), .10, iron, 20, .008)
    run([(x, y, H-.08), (x, y, H-.24), (x+.03, y-.02, H-.30)], .028, steel, sides=2)
    ball((x+.03, y-.02, H-.31), .048, edge)
    with set_down((x+.03, y-.02, H-.33), 20, (-7, 13)):
        for i in range(3):
            a = i*tau/3
            run([(0, 0, 0), (cos(a)*r*.5, sin(a)*r*.5, .035), (cos(a)*r, sin(a)*r, -.02)], .016, steel, sides=2)
        path = [(r*cos(i*tau/44), r*sin(i*tau/44), -.03) for i in range(44)]
        k.sweep([(-.065, .0), (-.055, .045), (.055, .045), (.065, .0), (.05, -.025), (-.05, -.025)], path, cream, True)
        k.sweep([(-.035, -.034), (-.035, -.022), (.035, -.022), (.035, -.034)], path, lit, True)
        for i in range(8):
            a = i*tau/8+.2
            box((r*cos(a), r*sin(a), -.032), (.012, .10, .018), steel, .003, (0, 0, a*180/pi+90))
        run([(r+.06, 0, -.02), (r+.15, 0, -.03), (r+.15, .16, -.03), (r+.05, .18, -.02)], .012, edge)


# ------------------------------------------------------------------------------------------------ medicine, water, tools
def bottle(c, r, h, body, cap=coral, label=None, n=12):
    c = Vector(c)
    rod(c, c+UP*h*.72, r, body, n, .003), rod(c+UP*h*.72, c+UP*h*.80, r, body, n, r2=r*.5), rod(c+UP*h*.80, c+UP*h, r*.55, cap, n)
    if label:
        rod(c+UP*h*.16, c+UP*h*.54, r*1.02, label, n)


def carton(c, w, d, h, mat, sign=None, turn=0.):
    with set_down(c, turn):
        box((0, 0, h/2), (w, d, h), mat, .003)
        box((0, 0, h+.0006), (w*.16, d, .001), paper, 0)
        if sign is not None:
            signs.plate(sign, (0, -d/2-.0012, h*.52), -Y, w*.9, min(h*.62, w*.36))


def cabinet():
    """The medicine cabinet: glass doors above, one forced; four drawers below, one pulled out."""
    x0, y0, x1, y1 = pl.CABINET
    w, d, h = x1-x0, y1-y0, 2.10
    with set_down((x0, y0, 0)):
        slab(rrect(.03, .02, w-.03, .10, .01), (0, .05, 0), X, Z, d-.06, iron, .004)
        for a, b in ((0, .03), (w-.03, w)):
            box(((a+b)/2, d/2, .10+(h-.1)/2), (.03, d, h-.10), cream, .006)
        for z in (.115, .94, h-.03):
            box((w/2, d/2, z), (w-.05, d, .035), cream, .005)
        box((w/2, d-.012, h/2), (w-.05, .02, h-.14), teal, 0)
        slab(rrect(-.02, h-.02, w+.02, h+.06, .03), (0, -.02, 0), X, Z, d+.015, cream, .012)
        signs.panel(MEDICINES, (w/2, -.005, h-.105), -Y, .80, .14, coral, .02)
        for j in range(4):                                       # drawers, two by two; the lower right one open and emptied
            i, r = j % 2, j//2
            cx, z = .03+(w-.06)*(i+.5)/2, .33+r*.40
            out = -.27 if j == 1 else -.03 if j == 2 else 0.
            with part(f'Clinic_Medicine_Drawer{j+1}', (cx, 0, z)):
                box((cx, -.012+out, z), ((w-.07)/2-.006, .026, .385), cream, .010)
                slab(rrect(cx-.23, z+.02, cx+.23, z+.12, .03), (0, -.026+out, 0), X, Z, .004, teal, 0)
                run([(cx-.10, -.024+out, z-.07), (cx-.09, -.062+out, z-.07), (cx+.09, -.062+out, z-.07), (cx+.10, -.024+out, z-.07)], .010, edge, sides=2)
                signs.plate((DRESSINGS, SALTS, DROPS, DRESSINGS)[j], (cx-.10, -.0305+out, z+.07), -Y, .20, .075)
                ww = (w-.07)/2-.05
                for s in (-1, 1):
                    box((cx+s*ww/2, .21+out, z-.03), (.012, .42, .24), inox, .002)
                box((cx, .21+out, z-.145), (ww, .42, .012), inox, 0), box((cx, .42+out, z-.03), (ww, .012, .24), inox, .002)
                if j == 1:
                    carton((cx-.12, .12+out, z-.138), .16, .10, .09, paper, DRESSINGS, 8), carton((cx+.13, .22+out, z-.138), .12, .10, .07, leaf, SALTS, -14)
                    for i2 in range(3):
                        rod((cx+.02+.07*i2, .30+out, z-.10), (cx+.06+.07*i2, .34+out, z-.10), .03, linen, 12)
        # shelves and what the salvagers left on them
        for r, z in enumerate((1.28, 1.58)):
            box((w/2, d/2, z), (w-.07, d-.08, .012), pane, .002)
            for x in (.05, w-.05):
                box((x, d/2, z-.012), (.02, d-.1, .012), steel, .002)
        for z, line in ((.96, 'bbcb__cdb'), (1.287, 'cb__db_bbd'), (1.587, 'd__bcc__b')):
            for i, t in enumerate(line):
                x = .11+i*(w-.2)/(len(line)-1)
                y = .20+.06*((i*7) % 3)
                if t == 'b':
                    bottle((x, y, z), .030+.006*((i*5) % 3), .14+.03*((i*3) % 3), (amber, leaf, pane)[(i+int(z*7)) % 3], (coral, tar, linen)[i % 3], paper)
                    if i % 2:
                        bottle((x+.03, y+.12, z), .026, .13, amber, tar, paper)
                elif t == 'c':
                    carton((x, y+.03, z), .11, .09, .10+.04*(i % 2), (paper, linen)[i % 2], (DROPS, DRESSINGS, SALTS)[i % 3], (i*11) % 9-4)
                elif t == 'd':
                    rod((x-.04, y, z+.035), (x+.04, y+.02, z+.035), .035, linen, 14), rod((x-.041, y, z+.035), (x+.041, y+.02, z+.035), .012, tar, 8)
        bottle((.62, .33, .985), .028, .13, leaf, tar, paper)
        with set_down((.70, .16, .985), 30, (0, 90)):              # one on its side
            bottle((-.03, 0, -.02), .028, .14, amber, linen, paper)
        # doors: the left shut, the right forced and hanging open
        def leaf_(mirror):
            ww = (w-.06)/2-.004
            s = -1 if mirror else 1
            ring(rrect(.045, .045, ww-.045, .99, .05), rrect(0, 0, ww, 1.035, .03), (0, 0, 0) if s > 0 else (0, 0, 0), X*s, Z, (0 if s > 0 else .026), (-.026 if s > 0 else 0), cream, .006)
            quad([(s*.04, .012, .04), (s*(ww-.04), .012, .04), (s*(ww-.04), .012, 1.0), (s*.04, .012, 1.0)][::s], pane)
            run([(s*(ww-.022), -.004, .40), (s*(ww-.022), -.035, .41), (s*(ww-.022), -.035, .57), (s*(ww-.022), -.004, .58)], .008, edge, sides=2)
            for z in (.12, .90):
                rod((0, -.004, z), (0, -.004, z+.07), .012, edge, 10)
        with part('Clinic_Medicine_Door1', (x0*0+.034, 0, .985)):
            with set_down((.034, -.014, .985)):
                leaf_(False)
        with part('Clinic_Medicine_Door2', (w-.034, 0, .985)):
            with set_down((w-.034, -.014, .985), 74):
                leaf_(True)
        box((w/2+.02, -.018, 1.44), (.05, .02, .12), iron, .004, (0, 0, 0)), rod((w/2+.02, -.028, 1.46), (w/2+.02, -.034, 1.46), .012, brass, 12)


def worktop():
    """Along the west wall under the leak: a sink, drawers, a cupboard with its door off, cupboards on the wall."""
    x0, y0, x1, y1 = pl.TOP
    L, dd = y1-y0, x1-x0
    P = lambda u, v, z: Vector((x1-v, y1-u, z))                  # u from its north end, v from its front edge back
    U, B = -Y, -X
    slab(rrect(.04, .0, L-.04, .11, .01), P(0, dd, 0), U, Z, dd-.08, iron, .004)
    slab([(0, .11), (L, .11), (L, .88), (0, .88)], P(0, dd, 0), U, Z, dd-.035, cream, .006)
    # the top: one moulded piece, a lip against the wall, round front
    s_ = y1-pl.SINK                                              # where the sink is, by u
    for a, b in ((-.02, s_-.27), (s_+.27, L+.02)):
        box(P((a+b)/2, dd/2-.01, .905), (dd+.02, b-a, .045), inox, .012)
    box(P(s_, .055, .905), (.13, .54, .045), inox, .012), box(P(s_, dd-.085, .905), (.17, .54, .045), inox, .012)
    box(P(L/2, dd-.012, .98), (.025, L+.04, .12), inox, .006)
    for q in (-1, 1):                                            # the bowl
        quad([P(s_+q*.27, .12, .92), P(s_+q*.27, dd-.17, .92), P(s_+q*.21, dd-.22, .74), P(s_+q*.21, .17, .74)][::q], inox)
    quad([P(s_-.27, .12, .92), P(s_+.27, .12, .92), P(s_+.21, .17, .74), P(s_-.21, .17, .74)][::-1], inox)
    quad([P(s_-.27, dd-.17, .92), P(s_+.27, dd-.17, .92), P(s_+.21, dd-.22, .74), P(s_-.21, dd-.22, .74)], inox)
    quad([P(s_-.21, .17, .74), P(s_+.21, .17, .74), P(s_+.21, dd-.22, .74), P(s_-.21, dd-.22, .74)][::-1], rubber)
    quad([P(s_-.24, .145, .815), P(s_+.24, .145, .815), P(s_+.24, dd-.195, .815), P(s_-.24, dd-.195, .815)][::-1], k.glass('Water', (.24, .22, .14), .72))
    run([P(s_, dd-.09, .92), P(s_, dd-.09, 1.20), P(s_, dd-.13, 1.26), P(s_, dd-.23, 1.27), P(s_, dd-.27, 1.23), P(s_, dd-.27, 1.18)], .015, edge, sides=2)
    for q, m in ((-.10, coral), (.10, ice)):
        rod(P(s_+q, dd-.09, .92), P(s_+q, dd-.09, .965), .016, edge, 12), box(P(s_+q, dd-.12, .972), (.09, .022, .014), m, .005)
    # fronts
    fronts = [(.03, .62, 'd'), (.65, 1.24, 'd'), (1.27, 1.93, 'c'), (2.03, 2.97, 's')]
    for i, (a, b, t) in enumerate(fronts):
        c, w = (a+b)/2, b-a
        if t == 'd':
            for j in range(3):
                z = .235+j*.225
                out = .20 if (i, j) == (1, 2) else 0.
                with part(f'Clinic_Worktop_Drawer{i*3+j+1}', P(c, 0, z)):
                    box(P(c, .015-out, z), (.028, w-.01, .212), teal, .010)
                    run([P(c-.12, .003-out, z+.045), P(c-.11, -.034-out, z+.045), P(c+.11, -.034-out, z+.045), P(c+.12, .003-out, z+.045)], .009, edge, sides=2)
                    if out:
                        box(P(c, .24-out, z-.06), (.44, w-.07, .01), inox, 0)
                        for q in (-1, 1):
                            box(P(c+q*(w/2-.04), .24-out, z-.01), (.44, .01, .11), inox, .002)
                        for m in range(4):
                            rod(P(c-.17+.1*m, .12-out, z-.045), P(c-.14+.1*m, .20-out, z-.045), .009, (edge, coral, edge, ice)[m], 8)
        elif t == 'c':
            quad([P(a+.02, .025, .13), P(b-.02, .025, .13), P(b-.02, .025, .86), P(a+.02, .025, .86)], tar)
            box(P(c, .03, .50), (.012, w-.05, .02), cream, .003)
            for q, col, z in ((-.18, paper, .13), (.05, ice, .13), (.2, paper, .13), (-.1, linen, .51), (.14, paper, .51)):
                box(P(c+q, .09, z+.09), (.10, .17, .17), col, .006)
            with part('Clinic_Worktop_Door1', P(b, 0, .5)):
                o = box(P(b+.015, -.29, .50), (.60, .024, .72), teal, .010)
            for z in (.24, .76):
                rod(P(b-.004, .006, z), P(b-.004, .006, z+.06), .011, edge, 8)
        else:
            for q, (e, f) in enumerate(((a, c-.004), (c+.004, b))):
                with part(f'Clinic_Sink_Door{q+1}', P(e if q == 0 else f, 0, .5)):
                    box(P((e+f)/2, .015, .50), (.028, f-e, .72), teal, .010)
                    g = f-.05 if q == 0 else e+.05
                    run([P(g, .003, .66), P(g, -.034, .67), P(g, -.034, .80), P(g, .003, .81)], .009, edge, sides=2)
            signs.plate(DRAIN, P(c+.22, -.0005, .33), X, .22, .08)
    # on it: a tray of instruments, a kidney bowl, a rack of cups, the salts, a chart; one clear yard between
    q = P(.33, .30, .93)
    slab(rrect(-.20, -.14, .20, .14, .03), q+UP*.010, X, Y, .010, inox, .004)
    ring(rrect(-.188, -.128, .188, .128, .025), rrect(-.20, -.14, .20, .14, .03), q, X, Y, .026, .008, inox, .003)
    for i in range(5):
        run([q+Vector((-.13, -.09+.042*i, .016)), q+Vector((-.02, -.088+.042*i, .019)), q+Vector((.09, -.094+.044*i, .016))], .0045, edge)
        if i % 2 == 0:
            for s in (-1, 1):
                c = q+Vector((-.145, -.09+.042*i+s*.012, .016))
                run([c+Vector((.012*cos(a), .010*sin(a), 0)) for a in np.linspace(0, tau, 9)[:-1]], .003, edge, True)
    for i in range(4):
        bottle(P(.72+.085*i, .46, .928), .033, .17, (leaf, amber, pane, amber)[i], (tar, coral, coral, linen)[i], paper)
    carton(P(1.92, .46, .928), .10, .15, .13, paper, None, 0), signs.plate(SALTS, P(1.92, .408, 1.0), X, .13, .055)
    for i in range(3):
        rod(P(1.74, .47, .928+.028*i), P(1.74, .47, .985+.028*i), .036, linen, 14, r2=.042)
    rod(P(1.12, .30, .93), P(1.16, .36, .93), .001, tar, 4)
    # the wall above
    w = SHELL['W']
    a, b = 2.05, 3.85
    zc, hh = 1.85, .66
    slab(rrect(a, zc-hh/2, b, zc+hh/2, .05), w.p(0, .33, 0), w.d, UP, .33, cream, .012)
    for i in range(3):
        u0, u1 = a+.03+(b-a-.06)*i/3+.004, a+.03+(b-a-.06)*(i+1)/3-.004
        if i == 1:                                                # this one stands open: what is in it
            slab(rrect(u0, zc-hh/2+.03, u1, zc+hh/2-.03, .02), w.p(0, .331, 0), w.d, UP, .004, tar, 0)
            for z in (1.555, 1.83):
                w.beam((u0+u1)/2, .334, z, u1-u0-.02, .03, .014, inox, .002)
                for j in range(3):
                    if (j, z) != (1, 1.83):
                        hh2 = .16-.03*(j % 2)
                        w.beam(u0+.12+.17*j, .33, z+.007+hh2/2, .13, .06, hh2, (paper, linen, ice)[j], .004)
                        signs.plate((DRESSINGS, SALTS, DROPS)[(j+(z > 1.7)) % 3], w.p(u0+.12+.17*j, .361, z+.007+hh2*.5), w.n, .115, .05)
            with part('Clinic_Wall_Door2', w.p(u1, .33, 1.85)):
                w.beam(u1+.004, .33+.27, zc, .022, .54, hh-.05, teal, .008)
        else:
            with part(f'Clinic_Wall_Door{i+1}', w.p(u0, .33, 1.85)):
                w.beam((u0+u1)/2, .343, zc, u1-u0, .024, hh-.05, teal, .010)
                g = u1-.05 if i == 0 else u0+.05
                run([w.p(g, .354, 1.60), w.p(g, .39, 1.61), w.p(g, .39, 1.74), w.p(g, .354, 1.75)], .009, edge, sides=2)
    signs.plate(DRESSINGS, w.p(2.36, .3565, 2.03), w.n, .34, .13), signs.plate(SHARPS, w.p(3.53, .3565, 2.03), w.n, .34, .13)
    w.beam((a+b)/2, .20, zc-hh/2-.018, b-a-.2, .10, .03, iron, .006), w.beam((a+b)/2, .20, zc-hh/2-.036, b-a-.28, .06, .010, lit, .003)
    slab(rrect(1.02, 1.27, 1.68, 1.86, .10), w.p(0, .03, 0), w.d, UP, .03, inox, .008)                       # the mirror over the sink
    slab(rrect(1.05, 1.30, 1.65, 1.83, .08), w.p(0, .032, 0), w.d, UP, .004, k.flat('Mirror', (.60, .66, .67), .06, .95), 0)
    signs.panel(HANDS, w.p(1.35, 0, 2.08), w.n, .52, .17, steel, .02)
    w.beam(1.86, .06, 1.42, .13, .12, .24, cream, .02), w.beam(1.86, .125, 1.36, .07, .012, .06, teal, .004)
    run([w.p(1.86, .07, 1.30), w.p(1.86, .09, 1.27)], .008, tar)


def trolley():
    x0, y0, x1, y1 = pl.TROLLEY
    w, d = x1-x0, y1-y0
    with set_down((x0+w/2, y0+d/2, 0), -11):
        for sx in (-1, 1):
            for sy in (-1, 1):
                x, y = sx*(w/2-.03), sy*(d/2-.03)
                rod((x, y, .11), (x, y, .86), .013, edge, 12)
                rod((x, y-.012, .045), (x, y+.012, .045), .045, rubber, 16, .006), rod((x, y-.016, .045), (x, y+.016, .045), .015, steel, 10)
                box((x, y, .10), (.03, .036, .05), iron, .006)
        for z in (.26, .82):
            slab(rrect(-w/2, -d/2, w/2, d/2, .05), (0, 0, z), X, Y, .014, inox, .003)
            ring(rrect(-w/2+.008, -d/2+.008, w/2-.008, d/2-.008, .045), rrect(-w/2, -d/2, w/2, d/2, .05), (0, 0, z), X, Y, .035, -.012, inox, .003)
        run([(-w/2, -d/2+.05, .80), (-w/2-.07, -d/2+.05, .84), (-w/2-.07, d/2-.05, .84), (-w/2, d/2-.05, .80)], .012, edge, sides=2)
        # a mending in progress: bandage off its roll, scissors, a brown bottle, a bowl, swabs
        rod((-.08, -.05, .858), (.02, -.02, .858), .038, linen, 16)
        k.mesh([p for i in range(9) for p in ((.02+.028*i, -.075+.008*sin(i*1.3), .824+.004*sin(i*2.1)), (.03+.028*i, .02+.008*sin(i*1.3), .824+.004*sin(i*2.1+1)))], [(2*i, 2*i+2, 2*i+3, 2*i+1) for i in range(8)], linen).modifiers.new('t', 'SOLIDIFY').thickness = .002
        bottle((.18, .13, .82), .035, .17, amber, tar, paper)
        rod((-.17, .12, .82), (-.17, .12, .865), .055, inox, 20, r2=.085), rod((-.17, .12, .858), (-.17, .12, .862), .076, k.flat('Swab', (.52, .24, .16), .8), 18)
        for s in (-1, 1):
            run([(.07+s*.022, .10, .826), (.09, .05, .828), (.10-s*.006, -.02, .826)], .004, edge)
        carton((-.10, .0, .26), .24, .18, .15, paper, DRESSINGS, 6), rod((.16, .02, .26), (.16, .02, .42), .07, ice, 16, .01), rod((.16, .02, .42), (.16, .02, .435), .072, steel, 16)


# ------------------------------------------------------------------------------------------------ sit first, then stand
def seat(cx, cy, turn, down=False):
    """A moulded chair on one leg."""
    lean = (0, 0)
    with set_down((cx, cy, .0) if not down else (cx, cy, .22), turn, (0, 0) if not down else (-92, 0)):
        prof = [(-.22, .43), (-.20, .455), (.14, .435), (.19, .46), (.27, .84), (.25, .86), (.232, .85), (.155, .49), (.12, .465), (-.19, .485), (-.24, .455)]
        slab(prof, (.215, 0, 0), Y, Z, .43, teal, .012)
        slab([(-.19, .487), (.115, .467), (.115, .49), (-.18, .515)], (.18, 0, 0), Y, Z, .36, coral, .010)
        slab([(.168, .53), (.226, .80), (.206, .806), (.145, .54)], (.17, 0, 0), Y, Z, .34, coral, .010)
        rod((0, 0, .02), (0, 0, .44), .03, edge, 14), rod((0, 0, 0), (0, 0, .02), .19, iron, 22, .006), box((0, -.01, .43), (.24, .22, .02), iron, .006)


def east(w):
    p = w['E']
    y0, y1 = pl.SEATS[1], pl.SEATS[3]
    beam_y = (y0+y1)/2
    box((W-.33, beam_y, .30), (.09, y1-y0, .06), iron, .01)      # a bench rail to the wall, and two of the three seats left on it
    for y in (y0+.16, y1-.16):
        box((W-.17, y, .30), (.30, .05, .05), iron, .008), box((W-.02, y, .30), (.03, .14, .16), steel, .006)
        rod((W-.33, y, 0), (W-.33, y, .28), .022, steel, 12), rod((W-.33, y, 0), (W-.33, y, .012), .06, steel, 16)
    for i, y in enumerate((y0+.24, y0+.71, y0+1.18)):
        if i == 2:
            box((W-.33, y, .335), (.16, .16, .012), steel, .003)  # only its plate, four holes
            for a in (-.05, .05):
                for b in (-.05, .05):
                    rod((W-.33+a, y+b, .341), (W-.33+a, y+b, .343), .009, tar, 8)
            continue
        with set_down((W-.33, y, -.02), -90):
            prof = [(-.22, .43), (-.20, .455), (.14, .435), (.19, .46), (.27, .84), (.25, .86), (.232, .85), (.155, .49), (.12, .465), (-.19, .485), (-.24, .455)]
            slab(prof, (.215, 0, 0), Y, Z, .43, teal, .012)
            slab([(-.19, .487), (.115, .467), (.115, .49), (-.18, .515)], (.18, 0, 0), Y, Z, .36, coral, .010)
            slab([(.168, .53), (.226, .80), (.206, .806), (.145, .54)], (.17, 0, 0), Y, Z, .34, coral, .010)
            box((0, 0, .395), (.22, .22, .09), iron, .01)
    signs.panel(SIT, p.p(D-1.21, 0, 1.72), p.n, 1.10, .40, coral)
    signs.panel(DRINK, p.p(D-1.21, 0, 1.33), p.n, .62, .20, steel, .02)
    # a height rule beside the scale
    u = D-2.32
    slab(rrect(u-.09, .30, u+.09, 2.12, .04), p.p(0, .022, 0), p.d, UP, .022, cream, .006)
    for i in range(35):
        l = .10 if i % 5 == 0 else .05
        p.beam(u-.075+l/2, .024, .36+i*.05, l, .004, .006, (coral if i % 10 == 0 else tar), 0)
    p.beam(u, .05, 1.62, .24, .07, .035, inox, .006), p.beam(u, .13, 1.605, .22, .14, .012, inox, .004)
    x0, y0, x1, y1 = pl.SCALE                                    # and the scale one stood on in bare feet
    slab(rrect(x0, y0, x1, y1, .08), (0, 0, .05), X, Y, .05, inox, .008), slab(rrect(x0+.04, y0+.04, x1-.04, y1-.04, .06), (0, 0, .054), X, Y, .006, rubber, 0)
    for s in (-1, 1):
        slab([(cos(a)*.045+s*.10, sin(a)*.12) for a in np.linspace(0, tau, 15)[:-1]], ((x0+x1)/2, (y0+y1)/2, .0555), X, Y, .001, linen, 0)
    # the ward's door: a leaf slid half across, stuck; the ward's name over it
    a, b, lo, hi = p.holes[0]
    signs.panel(WARD, p.p((a+b)/2, 0, 2.49), p.n, 1.02, .22, teal)
    slab(rrect(a-.45, .03, a+.20, hi-.02, .18, foot=False), p.p(0, -.10, 0), p.d, UP, .055, cream, .010)
    slab(rrect(a-.0, .30, a+.13, .40, .02), p.p(0, -.097, 0), p.d, UP, .004, coral, 0)
    p.beam(a+.185, -.085, 1.1, .03, .035, .26, edge, .01)
    slab(rrect(b+.18, 1.12, b+.30, 1.40, .03), p.p(0, .03, 0), p.d, UP, .03, iron, .008), p.beam(b+.24, .034, 1.32, .05, .008, .05, (led if POWER else coral), .003), p.beam(b+.24, .034, 1.21, .06, .008, .08, steel, .003)


def south(w):
    p = w['S']
    a, b, lo, hi = p.holes[1]
    sill = inox
    p.beam((a+b)/2, .10, lo-.075, b-a+.30, .22, .04, sill, .012)
    # the glass: teeth left in the frame
    g = np.random.default_rng(9)
    n = 15
    for edge_, base, dirn in (('lo', lo, 1), ('hi', hi, -1)):
        u = a+.02
        while u < b-.05:
            wd = g.uniform(.10, .55)
            t = (g.uniform(.0, 1.)**2.2*.42+.02) if edge_ == 'lo' else g.uniform(.0, 1.)**2*.24+.015
            u1 = min(b-.01, u+wd)
            tip = u+wd*g.uniform(-.1, 1.1)
            low = [g.uniform(.0, .3)*t for _ in range(2)]
            vs = [p.p(u, -.12, base), p.p(u1, -.12, base), p.p(u1, -.12, base+dirn*low[0]), p.p(max(a+.02, min(tip, b-.02)), -.12, base+dirn*t), p.p(u, -.12, base+dirn*low[1])]
            k.mesh(vs, [(0, 1, 2, 3, 4)], shard)
            run(vs[2:], .0016, edge)
            u = u1
    for i in range(26):                                          # and the rest of it, on the sill and the floor
        x, y = g.normal(2.2, .55), abs(g.normal(.42, .3))+.12
        if y < .25 and .95 < x < 3.35 and i % 2:
            y, z = .10, lo-.052
        else:
            z = .004
        r = g.uniform(.02, .07)
        t = g.uniform(0, tau)
        k.mesh([(x+r*cos(t+q)*(1+.5*(j == 0)), y+r*.8*sin(t+q), z+.002*j) for j, q in enumerate((0, 2.0, 4.1))], [(0, 1, 2)], shard), run([(x+r*cos(t), y+r*.8*sin(t), z+.004), (x+r*cos(t+2), y+r*.8*sin(t+2), z+.004)], .0012, edge)
    # a warmer under it, its grille
    slab(rrect(W-3.1, .22, W-1.2, .80, .06), p.p(0, .10, 0), p.d, UP, .10, cream, .014)
    for i in range(24):
        p.beam(W-3.0+i*.0765, .103, .50, .022, .010, .40, inox, .002)
    p.beam(W-1.27, .105, .72, .05, .02, .05, coral, .006)
    c = p.holes[0]
    signs.panel(OUT, p.p((c[0]+c[1])/2, 0, 2.49), p.n, 1.02, .22, teal)
    slab(rrect(c[0]-.44, 1.16, c[0]-.18, 1.52, .02), p.p(0, .014, 0), p.d, UP, .014, iron, .004), signs.plate(CHECK, p.p(c[0]-.31, .016, 1.34), p.n, .23, .32, 1.5)
    # an extinguisher in its cradle between door and window
    q = p.p(2.56, .13, 0)
    rod(q+UP*.42, q+UP*.86, .072, coral, 20, .02), ball(q+UP*.86, .070, coral, (1, 1, .6)), rod(q+UP*.89, q+UP*.96, .02, edge, 10), box(q+UP*.975, (.12, .028, .02), tar, .004)
    run([q+UP*.93+X*.03, q+UP*.86+X*.11, q+UP*.6+X*.10, q+UP*.5+X*.08], .010, tar)
    for z in (.50, .76):
        p.beam(2.56, .04, z, .17, .08, .03, steel, .004)
    signs.plate(DROPS, q+Y*.0735+UP*.66, Y, .07, .10)


# ------------------------------------------------------------------------------------------------ who is here now
def salvagers():
    x, y = pl.LAMP
    with set_down((x, y, 0), 0):
        for a in (.4, 2.5, 4.6):
            run([(cos(a)*.42, sin(a)*.42, .01), (cos(a)*.03, sin(a)*.03, .82)], .013, amber, sides=2), ball((cos(a)*.42, sin(a)*.42, .016), .020, rubber, n=8)
        rod((0, 0, .62), (0, 0, 1.62), .015, edge, 12), rod((0, 0, .78), (0, 0, .86), .034, iron, 14), box((0, 0, 1.60), (.40, .035, .035), iron, .006)
        for s in (-1, 1):
            with set_down((s*.14, 0, 1.70), 38, (12, 0)):
                slab(rrect(-.11, -.085, .11, .085, .02), (0, .05, 0), -X, Z, .07, amber, .010)
                slab(rrect(-.095, -.07, .095, .07, .015), (0, .054, 0), -X, Z, .004, lamp, 0)
                for i in range(4):
                    box((0, -.032, -.055+.036*i), (.19, .022, .010), iron, .002)
                ring(rrect(-.10, -.075, .10, .075, .015), rrect(-.118, -.093, .118, .093, .024), (0, .05, 0), -X, Z, .018, -.01, iron, .003)
    # its battery, and the lead looped across the floor
    with set_down((x-4.72, y-1.92, 0)):
        with set_down((.0, .30, 0)):
            box((5.18, 2.05, .13), (.34, .22, .24), leaf, .018), box((5.18, 2.05, .255), (.30, .18, .02), tar, .008), run([(5.06, 2.05, .26), (5.07, 2.05, .32), (5.29, 2.05, .32), (5.30, 2.05, .26)], .011, edge, sides=2)
            for s, m in ((-1, coral), (1, tar)):
                rod((5.18+s*.09, 1.96, .26), (5.18+s*.09, 1.96, .285), .014, m, 10)
        run([(5.09, 2.26, .28), (5.04, 2.16, .20), (4.98, 2.02, .012), (4.90, 1.62, .012), (4.98, 1.50, .012), (5.10, 1.58, .012), (5.04, 1.72, .014), (4.86, 1.84, .012), (4.74, 1.90, .02), (4.72, 1.92, .5)], .009, tar, sides=2)
    # the doctor's stool stands where the light falls; one chair slid to the low side and fell
    with set_down((3.98, 2.72, 0), 20):
        for i in range(5):
            a = i*tau/5
            run([(0, 0, .10), (cos(a)*.14, sin(a)*.14, .10), (cos(a)*.25, sin(a)*.25, .065)], .014, iron, sides=2), ball((cos(a)*.25, sin(a)*.25, .028), .028, rubber, n=10)
        rod((0, 0, .08), (0, 0, .28), .026, iron, 14), rod((0, 0, .26), (0, 0, .47), .016, edge, 14), rod((0, 0, .47), (0, 0, .485), .13, iron, 20), rod((0, 0, .485), (0, 0, .555), .185, coral, 28, .025)
    seat(.62, 4.28, 118, True)
    # paper that slid down with it, swabs by the bed, a cup
    for i in range(9):
        a, x, y = rng.uniform(0, tau), rng.uniform(.85, 1.9), rng.uniform(2.6, 4.5)
        c, u, v = Vector((x, y, .006+.002*i)), Vector((cos(a), sin(a), 0))*.10, Vector((-sin(a), cos(a), 0))*.14
        quad([c-u-v, c+u-v, c+u+v+UP*.012, c-u+v], paper)
        if i % 3 == 0:
            signs.plate(LIST if i else CHECK, c+UP*.0105, UP, .17, .10, a*180/pi)
    for x, y in ((3.92, 3.24), (4.02, 3.10), (3.80, 3.42)):
        ball((x, y, .018), .026, linen, (1, .8, .6), 8)
    rod((1.05, 2.45, .036), (1.13, 2.50, .036), .036, linen, 14, r2=.042)
    # a curtain round the bed: its rail bent to the ceiling, the cloth pushed back to the head
    path = [(2.16, 5.10, 2.36), (2.16, 3.05, 2.36), (2.22, 2.80, 2.36), (2.40, 2.62, 2.36), (2.65, 2.56, 2.36), (3.55, 2.56, 2.33)]
    run(path, .014, edge, sides=2)
    for x, y in ((2.16, 4.6), (2.16, 3.4), (2.75, 2.56)):
        rod((x, y, 2.36), (x, y, H), .008, steel, 8), rod((x, y, H-.012), (x, y, H), .03, steel, 12)
    n, m = 46, 8
    vs = []
    for i in range(n):
        for j in range(m):
            t, z = i/(n-1), j/(m-1)
            pinch = 1-.35*sin(pi*z)*.6
            yy = 5.02-.92*t*pinch
            vs.append((2.16+(.05+.035*z)*sin(i*1.26)+.02*sin(i*.5+z*3), yy, 2.33-2.05*z-.02*sin(i*.9)))
    o = k.mesh(vs, [(i*m+j, (i+1)*m+j, (i+1)*m+j+1, i*m+j+1) for i in range(n-1) for j in range(m-1)], ice, smooth=True)
    o.modifiers.new('Cloth', 'SOLIDIFY').thickness = .006
    for i in range(12):
        yy = 5.0-.08*i
        run([(2.16+.017*cos(a), yy, 2.35+.02*sin(a)) for a in np.linspace(0, tau, 9)[:-1]], .003, edge, True)
    # a drip stand at the bed's shoulder, its bag flat
    with set_down((3.86, 4.55, 0), 0, (0, 0)):
        for i in range(5):
            a = i*tau/5+.3
            run([(0, 0, .09), (cos(a)*.24, sin(a)*.24, .05)], .011, edge), ball((cos(a)*.24, sin(a)*.24, .024), .024, rubber, n=8)
        rod((0, 0, .08), (0, 0, 1.92), .012, edge, 12), run([(-.11, 0, 1.96), (-.10, 0, 1.92), (.10, 0, 1.92), (.11, 0, 1.96)], .007, edge)
        slab(rrect(-.055, -.20, .055, 0, .02), (-.10, .004, 1.90), X, Z, .010, pane, .003), slab(rrect(-.04, -.12, .04, -.03, .004), (-.10, -.0075, 1.90), X, Z, .002, paper, 0)
        run([(-.10, 0, 1.70), (-.10, 0, 1.58), (-.12, -.03, 1.2), (-.17, -.12, .88), (-.27, -.24, .80)], .004, pane)


def beyond():
    """The hub through the window and the ward through the door: only their dark, so no hole shows in the pictures."""
    night = k.flat('Night', (.07, .085, .10), .9)
    quad([(-3, -7, -.02), (11, -7, -.02), (11, -.3, -.02), (-3, -.3, -.02)], sheets['Cream'])
    quad([(-3, -7, 5), (-3, -7, 0), (11, -7, 0), (11, -7, 5)][::-1], night)
    for x in (-2, 1.6, 5.2, 8.8):
        box((x, -5.6, 2), (.5, .5, 4), sheets['Cream'], .08)
    box((W+2.2, 3.5, -.03), (3.8, 5, .02), sheets['Cream']), quad([(W+4, 1, 0), (W+4, 6, 0), (W+4, 6, 3), (W+4, 1, 3)][::-1], night)
    box((W+2.4, 3.9, .5), (.9, 2, .18), teal, .05), box((W+2.4, 3.9, .65), (.8, 1.9, .14), ice, .05)


SHELL = shell()
above(), bed(), scanner(), headwall(SHELL), droplamp(), cabinet(), worktop(), trolley(), east(SHELL), south(SHELL), salvagers()
MADE = k.merge('Clinic')
if not ARGS:
    k.export(MADE, 'clinic', 90000, pl.IN_HUB, k.Matrix.Rotation(pl.LEAN*pi/180, 3, 'X'))
    sys.exit()
beyond()

# ------------------------------------------------------------------------------------------------ pictures
SHOTS = {'door': ((4.55, .25, 1.62), (2.75, 4.4, 1.0), 18), 'bed': ((4.75, 1.45, 1.55), (2.75, 4.5, 1.1), 24), 'counter': ((3.9, 1.0, 1.6), (.2, 2.6, 1.1), 21),
         'seats': ((1.5, 3.1, 1.62), (6.1, 1.5, 1.0), 19), 'ward': ((.9, .75, 1.65), (6.2, 3.9, 1.1), 18), 'hub': ((2.4, -1.5, 1.65), (2.9, 4.0, 1.05), 22), 'medicine': ((1.75, 3.25, 1.5), (.8, 5.1, 1.12), 22)}


def shoot(folder, want):
    sc = k.scene
    sc.render.engine = 'BLENDER_EEVEE'
    sc.eevee.taa_render_samples = 48
    sc.eevee.shadow_pool_size = '1024'
    sc.eevee.use_raytracing = True
    sc.render.resolution_x, sc.render.resolution_y = 1600, 900
    sc.view_settings.view_transform = 'AgX'
    sc.view_settings.look = 'AgX - Medium High Contrast'
    sc.view_settings.exposure = .95
    wd = bpy.data.worlds.new('w')
    wd.use_nodes = True
    bg = next(n for n in wd.node_tree.nodes if n.type == 'BACKGROUND')
    bg.inputs[0].default_value, bg.inputs[1].default_value = (.35, .45, .6, 1), .05
    sc.world = wd

    def light(kind, p, t, watts, col, size=.1, cone=70):
        l = bpy.data.lights.new('l', kind)
        l.energy, l.color = watts, col
        if kind == 'SPOT':
            l.spot_size, l.spot_blend, l.shadow_soft_size = cone*pi/180, .55, size
        elif kind == 'AREA':
            l.shape, l.size, l.size_y = 'RECTANGLE', *size
        else:
            l.shadow_soft_size = size
        o = bpy.data.objects.new('l', l)
        o.location = p
        o.rotation_euler = (Vector(t)-Vector(p)).to_track_quat('-Z', 'Y').to_euler()
        sc.collection.objects.link(o)
    lx, ly = pl.LAMP
    warm, cool = (1., .80, .55), (.55, .75, 1.)
    light('SPOT', (lx-.10, ly+.10, 1.74), (2.75, 4.1, .95), 270, warm, .06, 104)       # the salvager's lamp, on the bed
    light('POINT', (lx-.05, ly+.12, 1.80), (0, 0, 0), 20, warm, .08)                    # what it spills
    light('AREA', (2.2, -1.3, 2.5), (2.4, 2.4, .6), 60, cool, (2.2, 1.0))              # the hub's daylight through the window
    light('AREA', (4.9, -1.2, 2.3), (4.7, 2.0, .3), 34, cool, (1.2, 1.2))
    light('POINT', (.72, 1.25, 2.62), (0, 0, 0), 3.2, cool, .1)                         # down through the hole over the sink
    light('POINT', (W+1.8, 3.4, 1.9), (0, 0, 0), 12, (1., .5, .25), .1)                 # a dying strip in the ward
    if POWER:
        x, y, _ = pl.DROP
        light('SPOT', (x, y, H-.42), (3.1, 3.9, .8), 190, (1., .94, .84), .4, 130)
        for yy in (.2, D-.2):
            light('AREA', (W/2, yy, H-.09), (W/2, yy, 0), 26, (1., .92, .80), (W-.8, .06))
        light('AREA', (.22, y+.0, 1.46), (.25, 3.0, .9), 9, (1., .92, .80), (.06, 1.5))
    cam = bpy.data.cameras.new('c')
    co = bpy.data.objects.new('c', cam)
    sc.collection.objects.link(co)
    sc.camera = co
    cam.clip_start = .03
    Path(folder).mkdir(parents=True, exist_ok=True)
    for n, (e, t, f) in SHOTS.items():
        if want and n not in want:
            continue
        co.location, cam.lens = e, f
        co.rotation_euler = (Vector(t)-Vector(e)).to_track_quat('-Z', 'Y').to_euler()
        co.rotation_euler.rotate_axis('Z', .055)                                       # she lies over by three degrees
        sc.render.filepath = str(Path(folder)/f"clinic_{n}{'_power' if POWER else ''}.png")
        bpy.ops.render.render(write_still=True)


if '--shots' in ARGS:
    i = ARGS.index('--shots')
    shoot(ARGS[i+1], [a for a in ARGS[i+2:] if not a.startswith('--')])
