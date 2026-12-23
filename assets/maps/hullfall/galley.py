"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/galley.py -- --shots <folder> [names...] [--power]
With nothing after it, it writes galley.blend and the game's galley.glb, in the hub's own frame.

The galley behind the canteen's hatch. Where each thing stands is in galley_places.py; the shell and the small things are room_set.py's.
"""
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parent))
import galley_places as pl
import room_set as rs
from room_set import *                                                           # noqa: F403
from room_kit import part

R = Room(pl, 'Galley')
cream2, orange, inox = R.coat('Cream', 'Orange', 'Steel')
W, D, H = pl.W, pl.D, pl.H
black, copper, soot, dough = k.flat('Hob', (.10, .105, .11), .4, .4), k.flat('Copper', (.72, .42, .27), .32, .8), k.flat('Soot', (.06, .06, .06), .9), k.flat('Dough', (.80, .68, .47), .9)
flame, soup, timber, onion = k.flat('Flame', (.35, .60, 1.), .3, 0., 7.), k.flat('Soup', (.62, .36, .13), .25), k.flat('Board', (.66, .48, .30), .7), k.flat('Onion', (.70, .46, .26), .5)
WL = R.shell(cream2, orange, rim=k.flat('Green', pl.GREEN, .45))
R.above()


def pot(c, r, h, mat, lid=False, full=None, long=False):
    """A pan: a rolled lip, two lugs or a long handle."""
    c = Vector(c)
    rod(c, c+UP*h, r, mat, 26, .006), rod(c+UP*h, c+UP*(h+.008), r+.008, mat, 26)
    if full:
        rod(c+UP*(h+.008), c+UP*(h+.0095), r-.012, full, 26)
    elif not lid:
        rod(c+UP*(h+.008), c+UP*(h+.0095), r-.012, soot, 26)
    if lid:
        rod(c+UP*(h+.008), c+UP*(h+.022), r, mat, 26, r2=r*.8), rod(c+UP*(h+.022), c+UP*(h+.045), .018, tar, 10)
    if long:
        run([c+Vector((r-.005, 0, h-.03)), c+Vector((r+.06, 0, h-.015)), c+Vector((r+.24, 0, h))], .010, mat)
    else:
        for s in (-1, 1):
            run([c+Vector((s*r, -.04, h-.035)), c+Vector((s*(r+.035), -.035, h-.03)), c+Vector((s*(r+.035), .035, h-.03)), c+Vector((s*r, .04, h-.035))], .008, mat)


def cooker():
    """The range under its hood: six rings, two oven doors, a rail of cloths; the salvagers' pot on the one that burns."""
    x0, y0, x1, y1 = pl.RANGE
    w, d = x1-x0, y1-y0
    with set_down((x0, y0, 0)):
        slab(rrect(.05, .0, w-.05, .12, .01), (0, .08, 0), X, Z, d-.1, iron, .004)
        slab(rrect(0, .12, w, .90, .02), (0, .03, 0), X, Z, d-.04, inox, .008)
        slab(rrect(-.015, 0, w+.015, d, .03), (0, 0, .925), X, Y, .035, inox, .008)
        slab(rrect(.05, .10, w-.05, d-.10, .03), (0, 0, .931), X, Y, .008, black, .002)
        for i in range(6):
            cx, cy = .36+(i % 3)*.64, .26+(i//3)*.34
            rod((cx, cy, .931), (cx, cy, .941), .095, iron, 24), rod((cx, cy, .941), (cx, cy, .952), .045, brass if i == 1 else iron, 18)
            for a in range(4):
                t = a*pi/2+pi/4
                box((cx+.085*cos(t), cy+.085*sin(t), .958), (.12, .012, .014), black, .003, (0, 0, t*180/pi))
            q = .20+i*.32
            rod((q, .028, .82), (q, -.004, .82), .026, black, 16, .004), box((q, -.007, .832), (.006, .006, .024), coral if i != 1 else led, 0)
        for i in range(2):                                          # oven doors, one let down
            cx = w*(.25+.5*i)
            with part(f'Galley_Oven_Door{i+1}', (cx, 0, .20)):
                with set_down((cx, .012, .20), 0, (0, 0) if i == 0 else (68, 0)):
                    slab(rrect(-w*.22, 0, w*.22, .52, .04), (0, 0, 0), X, Z, .03, cream2, .010)
                    slab(rrect(-w*.15, .10, w*.15, .34, .04), (0, -.003, 0), X, Z, .004, black, 0)
                    run([(-w*.17, 0, .45), (-w*.165, -.045, .45), (w*.165, -.045, .45), (w*.17, 0, .45)], .011, edge, sides=2)
            slab(rrect(cx-w*.21, .21, cx+w*.21, .71, .03), (0, .028, 0), X, Z, .003, soot, 0)
        for z in (.36, .50):
            run([(w*.55, .024, z), (w*.95, .024, z)], .006, steel)
        run([(.10, .02, .76), (.10, -.06, .765), (w-.10, -.06, .765), (w-.10, .02, .76)], .012, edge, sides=2)
        vs = [(.30+.034*i+.004*sin(j*2.), -.075-.010*sin(i*1.9)*(j/5)-(.008 if j else -.02), .78-.058*j) for i in range(9) for j in range(6)]
        cloth(vs, 9, 6, linen)
        # splash plate and hood
        slab(rrect(-.02, .94, w+.02, 1.86, .02), (0, d-.012, 0), X, Z, .010, inox, .003)
        for i in range(4):
            rod((.06+(w-.12)*(i % 2), d-.022, 1.0+.8*(i//2)), (.06+(w-.12)*(i % 2), d-.028, 1.0+.8*(i//2)), .010, edge, 8)
        slab([(-.06, 1.88), (-.06, 2.02), (.36, H), (d, H), (d, 1.88)], (w+.05, 0, 0), Y, Z, w+.10, inox, .010)
        slab(rrect(0, .0, w, d-.10, .03), (0, .02, 1.879), X, -Y, .004, iron, 0)
        for i in range(7):                                          # grease filters, one missing
            if i != 4:
                box((.16+i*.28, .32, 1.872), (.25, .52, .014), steel, .004)
                for j in range(6):
                    box((.16+i*.28, .12+j*.08, 1.863), (.21, .012, .006), iron, 0)
        run([(0, -.075, 1.93), (w, -.075, 1.93)], .010, edge)
        for s in (.05, w/2, w-.05):
            rod((s, -.06, 1.93), (s, -.075, 1.93), .008, steel, 8)
        for i, (l, m) in enumerate(((.34, edge), (.30, copper), (.36, edge), (.28, edge), (.33, copper))):   # ladles, a skimmer
            u = .22+i*.17
            run([(u, -.075, 1.945), (u, -.09, 1.925), (u, -.085, 1.90), (u, -.085, 1.92-l)], .005, m), ball((u, -.10, 1.90-l), .036, m, (1, .8, .7), 12)
        R.sign('HOT', (w-.36, -.064, 1.95), -Y, .30, .10)
        box((w/2, .30, 1.90), (w-.5, .09, .03), iron, .006), box((w/2, .30, 1.882), (w-.6, .05, .010), lit, .003)
        # the pot that is on, its flame, and two that are not
        for a in range(12):
            t = a*tau/12
            rod((1.0+.055*cos(t), .26+.055*sin(t), .952), (1.0+.075*cos(t), .26+.075*sin(t), .974), .007, flame, 6, r2=.002)
        pot((1.0, .26, .970), .15, .20, copper, full=soup), run([(1.03, .24, 1.10), (1.10, .20, 1.24), (1.16, .16, 1.34)], .006, timber), rod((1.10, .20, 1.24), (1.17, .155, 1.36), .010, timber, 8)
        pot((1.64, .60, .966), .13, .16, inox, True), pot((.36, .60, .966), .17, .24, inox, True), pot((.36, .26, .966), .12, .07, black, long=True)
    # the gas they carried in, and its hose over the edge
    x, y = pl.GAS
    rod((x, y, .02), (x, y, .50), .15, coral, 24, .03), ball((x, y, .50), .146, coral, (1, 1, .55), 20), rod((x, y, 0), (x, y, .03), .13, iron, 20), rod((x, y, .57), (x, y, .64), .022, brass, 12)
    k.ring(rrect(-.10, -.10, .10, .10, .09), rrect(-.115, -.115, .115, .115, .10), (x, y, .63), X, Y, .09, 0, coral, .004), box((x, y, .655), (.07, .02, .02), tar, .004)
    run([(x-.02, y, .62), (x-.12, y-.04, .66), (x-.24, y-.02, .55), (x-.30, y+.05, .30), (x-.36, y+.14, .08), (x-.5, y+.20, .02), (x-.62, y+.26, .05)], .010, tar, sides=2)
    R.sign('GAS', (x, y-.1525, .34), -Y, .17, .08)


def ovens():
    """A tower of two bread ovens beside the range, their windows baked brown."""
    x0, y0, x1, y1 = pl.OVENS
    w, d = x1-x0, y1-y0
    with set_down((x0, y0, 0)):
        slab(rrect(0, 0, w, 2.12, .03), (0, .03, 0), X, Z, d-.03, inox, .01), slab(rrect(.04, .02, w-.04, .20, .01), (0, .028, 0), X, Z, .004, iron, 0)
        for i, z in enumerate((.24, 1.06)):
            slab(rrect(.03, z, w-.03, z+.78, .05), (0, .028, 0), X, Z, .03, cream2, .010)
            slab(rrect(.12, z+.12, w-.12, z+.52, .06), (0, -.004, 0), X, Z, .004, black, 0), k.ring(rrect(.12, z+.12, w-.12, z+.52, .06), rrect(.10, z+.10, w-.10, z+.54, .07), (0, 0, 0), X, Z, .010, -.004, iron, .003)
            run([(.10, 0, z+.63), (.11, -.05, z+.63), (w-.11, -.05, z+.63), (w-.10, 0, z+.63)], .012, edge, sides=2)
            for j in range(3):
                rod((.20+.12*j, 0, z+.72), (.20+.12*j, -.018, z+.72), .020, black, 14)
            box((w-.18, -.002, z+.72), (.12, .006, .04), led if POWER else tar, 0)
        for i in range(3):                                          # trays on top
            box((w/2, d/2+.02*i, 2.135+.02*i), (w-.12, d-.14, .012), steel, .004)


def fridge():
    """Two tall doors with round corners; one stands open on what nobody wanted."""
    x0, y0, x1, y1 = pl.FRIDGE
    w, d, h = x1-x0, y1-y0, 2.16
    with set_down((x0, y0, 0)):
        slab(rrect(.04, 0, w-.04, .10, .01), (0, .08, 0), X, Z, d-.1, iron, .003)
        k.ring(rrect(.05, .16, w-.05, h-.06, .05), rrect(0, .10, w, h, .06), (0, .04, 0), X, Z, .0, -d+.05, cream2, .010)
        quad([(.05, d-.04, .16), (w-.05, d-.04, .16), (w-.05, d-.04, h-.06), (.05, d-.04, h-.06)], cream), box((w/2, d/2+.04, 1.12), (.05, d-.12, 1.98), cream2, .006)
        for i in range(2):
            a, b = .06+i*w/2, w/2-.04+i*(w/2-.02)
            for j, z in enumerate((.52, .90, 1.28, 1.66)):
                for q in range(7):
                    run([(a, .10+q*.09, z), (b, .10+q*.09, z)], .004, steel)
                run([(a+.02, .10, z), (a+.02, .66, z)], .005, steel), run([(b-.02, .10, z), (b-.02, .66, z)], .005, steel)
                if i:
                    for q in range(3):
                        u = a+.15+q*.24
                        n = (j*3+q*2) % 5
                        if n == 0:
                            R.carton((u, .36, z+.006), .18, .22, .14, paper, ('BROTH', 'SALT')[j % 2], 5*q-4)
                        elif n == 1:
                            bottle((u, .30, z+.006), .045, .24, pane, orange, paper)
                        elif n == 2:
                            slab(rrect(-.10, -.12, .10, .12, .03), (u, .35, z+.09), X, Y, .08, ice, .012), slab(rrect(-.105, -.125, .105, .125, .03), (u, .35, z+.10), X, Y, .012, cream, .004)
        for i in range(2):
            hinge = .01 if i == 0 else w-.01
            with part(f'Galley_Fridge_Door{i+1}', (hinge, .03, 1.1)):
                with set_down((hinge, .03, 0), 0 if i == 0 else 64):
                    s = 1 if i == 0 else -1
                    a, b = sorted((s*.005, s*(w/2-.015)))
                    slab(rrect(a, .13, b, h-.02, .06), (0, -.0, 0), X, Z, -.075, cream2, .016)
                    slab(rrect(a+.05, 1.0, b-.05, 1.10, .03), (0, -.077, 0), X, Z, .003, orange, 0)
                    e = b-.07 if s > 0 else a+.07
                    run([(e, -.075, 1.18), (e, -.125, 1.20), (e, -.125, 1.58), (e, -.075, 1.60)], .013, edge, sides=2)
                    k.ring(rrect(a+.03, .16, b-.03, h-.05, .05), rrect(a+.015, .145, b-.015, h-.035, .055), (0, .004, 0), X, Z, .004, -.012, tar, 0)
                    if i == 0:
                        R.board('COLD', ((a+b)/2, -.075, 1.84), -Y, .46, .17, steel, .02)
                    else:
                        for z in (.5, 1.0):
                            box(((a+b)/2, .05, z), (b-a-.16, .09, .012), pane, .002), run([(a+.09, .095, z+.06), (b-.09, .095, z+.06)], .005, steel)
        slab(rrect(.02, h, w-.02, h+.20, .03), (0, .06, 0), X, Z, d-.08, iron, .008)
        for i in range(14):
            box((.14+i*.117, .055, h+.10), (.075, .008, .13), steel, .002)


def sinks():
    """Two bowls and a draining board along the west wall, plates in the rack above as they were left."""
    x0, y0, x1, y1 = pl.SINK
    L, dd = y1-y0, x1-x0
    P = lambda u, v, z: Vector((x1-v, y1-u, z))                      # u from its north end, v back from its front edge
    U = -Y
    slab(rrect(.04, 0, L-.04, .11, .01), P(0, dd, 0), U, Z, dd-.08, iron, .004)
    slab(rrect(0, .11, L, .88, .01), P(0, dd, 0), U, Z, dd-.035, cream2, .006)
    bowls = sorted(y1-b for b in pl.BOWLS)
    t = -.02
    for b in [*bowls, L+.02+.24]:
        if b-.24 > t:
            box(P((t+b-.24)/2, dd/2-.01, .905), (dd+.02, b-.24-t, .045), inox, .010)
        t = b+.24
    for i, b in enumerate(bowls):
        box(P(b, .05, .905), (.12, .485, .045), inox, .010), box(P(b, dd-.09, .905), (.18, .485, .045), inox, .010)
        lo, bk, z = .11, dd-.18, .66
        for q in (-1, 1):
            quad([P(b+q*.24, lo, .92), P(b+q*.24, bk, .92), P(b+q*.20, bk-.03, z), P(b+q*.20, lo+.03, z)][::q], inox)
        quad([P(b-.24, lo, .92), P(b+.24, lo, .92), P(b+.20, lo+.03, z), P(b-.20, lo+.03, z)][::-1], inox), quad([P(b-.24, bk, .92), P(b+.24, bk, .92), P(b+.20, bk-.03, z), P(b-.20, bk-.03, z)], inox)
        quad([P(b-.20, lo+.03, z), P(b+.20, lo+.03, z), P(b+.20, bk-.03, z), P(b-.20, bk-.03, z)][::-1], inox), rod(P(b, .28, z), P(b, .28, z+.004), .035, tar, 14)
    b = sum(bowls)/2
    run([P(b, dd-.08, .92), P(b, dd-.08, 1.30), P(b, dd-.13, 1.37), P(b+.06, dd-.30, 1.38), P(b+.08, dd-.36, 1.34), P(b+.08, dd-.36, 1.26)], .015, edge, sides=2)
    for q, m in ((-.10, coral), (.10, ice)):
        rod(P(b+q, dd-.08, .92), P(b+q, dd-.08, .97), .016, edge, 12), box(P(b+q, dd-.12, .975), (.10, .022, .014), m, .005)
    for i in range(5):                                               # a pile of bowls gone brown in the near one
        rod(P(bowls[1]+.05*cos(i*2), .24+.03*sin(i*3), .67+.035*i), P(bowls[1]+.05*cos(i*2)+.01, .24+.03*sin(i*3), .70+.035*i), .055, cream if i % 2 else dough, 18, r2=.09)
    box(P(L/2, dd-.012, .98), (.025, L+.04, .12), inox, .006)
    for i in range(9):                                               # the drainer's ribs, at the north end
        box(P(.10+i*.055, .30, .931), (.42, .012, .008), steel, .003)
    for i in range(4):
        crockery(P(.16+.13*(i % 2), .24+.15*(i//2), .936), 3+i % 3, .062, cream)
    n = 4                                                            # fronts
    for i in range(n):
        a, c = .02+i*(L-.04)/n, .02+(i+1)*(L-.04)/n
        if i == 0:
            for j in range(3):
                z = .235+j*.225
                out = .16 if j == 2 else 0.
                with part(f'Galley_Sink_Drawer{j+1}', P((a+c)/2, 0, z)):
                    box(P((a+c)/2, .015-out, z), (.028, c-a-.01, .212), orange, .010), pull(P, (a+c)/2, .002-out, z+.045)
                    if out:
                        box(P((a+c)/2, .24-out, z-.07), (.44, c-a-.07, .01), inox, 0)
                        for m in range(5):
                            run([P(a+.10+.08*m, .10-out, z-.055), P(a+.11+.08*m, .30-out, z-.05)], .006, edge)
        else:
            with part(f'Galley_Sink_Door{i}', P(a if i % 2 else c, 0, .5)):
                box(P((a+c)/2, .015, .50), (.028, c-a-.008, .73), orange, .010)
                g = c-.05 if i % 2 else a+.05
                run([P(g, .003, .66), P(g, -.034, .67), P(g, -.034, .80), P(g, .003, .81)], .009, edge, sides=2)
    w = WL['W']                                                      # the plate rack over it
    a, b, z = 1.4, 3.4, 1.60
    slab(rrect(a, z-.02, b, z+.02, .01), w.p(0, .33, 0), w.d, UP, .33, inox, .004), slab(rrect(a, z+.34, b, z+.38, .01), w.p(0, .33, 0), w.d, UP, .33, inox, .004)
    for u in (a+.015, (a+b)/2, b-.015):
        w.beam(u, .165, z+.18, .03, .33, .34, cream2, .006)
    for i in range(26):
        u = a+.06+i*.0365
        run([w.p(u, .05, z+.02), w.p(u, .05, z+.20)], .004, steel)
        if i % 3 != 1 and i < 21:
            o = rod(w.p(u+.016, .165, z+.145), w.p(u+.024, .165, z+.147), .118, cream if i % 4 else ice, 24)
    for i in range(5):                                               # cups on hooks, and more cups
        rod(w.p(2.50+.17*i, .16, z+.02), w.p(2.50+.17*i, .16, z+.11), .036, (cream, orange, cream, ice, cream)[i], 16, r2=.043)
    for i in range(7):
        if i not in (2, 5):
            q = w.p(1.55+.27*i, .20, z-.03)
            rod(q-UP*.02, q-UP*.10, .040, (orange, cream, ice)[i % 3], 16, r2=.034), run([q-UP*.03+w.d*.04, q-UP*.045+w.d*.066, q-UP*.075+w.d*.062, q-UP*.09+w.d*.038], .005, (orange, cream, ice)[i % 3]), run([q+UP*.012, q+UP*.0], .004, steel)
    w.beam((a+b)/2, .18, z-.035, b-a-.2, .06, .02, iron, .005), w.beam((a+b)/2, .18, z-.047, b-a-.28, .035, .008, lit, .002)
    R.board('HANDS', w.p(2.1, 0, 1.33), w.n, .46, .16, steel, .02)


def rack():
    """Dry goods: four wire shelves of tins, sacks and boxes to the ceiling lights."""
    x0, y0, x1, y1 = pl.RACK
    for x in (x0+.03, x1-.03):
        for y in (y0+.02, y1-.02):
            rod((x, y, 0), (x, y, 1.98), .014, edge, 10), rod((x, y, 0), (x, y, .02), .028, rubber, 10)
    for i, z in enumerate((.18, .66, 1.16, 1.66)):
        for q in range(9):
            run([(x0+.03+q*.055, y0+.02, z), (x0+.03+q*.055, y1-.02, z)], .004, steel)
        run([(x0+.03, y0+.02, z-.01), (x1-.03, y0+.02, z-.01), (x1-.03, y1-.02, z-.01), (x0+.03, y1-.02, z-.01)], .008, edge, True)
        if i == 0:                                                   # sacks, slumped
            for q in range(2):
                ball((.25, y0+.26+.46*q, z+.17), .22, k.flat('Sack', (.58, .50, .37), .95), (.92, 1.0, .78), 18), rod((.36, y0+.26+.46*q, z+.32), (.42, y0+.28+.46*q, z+.40), .05, k.flat('Sack', (.58, .50, .37), .95), 10, r2=.075)
        elif i == 2:                                                 # the box somebody kept shut
            with part('Galley_Rack_Box', (.24, y0+.5, z)):
                with set_down((.25, y0+.5, z+.008), 90):
                    slab(rrect(-.24, -.17, .24, .17, .03), (0, 0, .20), X, Y, .20, orange, .012), slab(rrect(-.25, -.18, .25, .18, .035), (0, 0, .235), X, Y, .034, cream2, .008)
                    for s in (-1, 1):
                        box((s*.15, -.182, .19), (.05, .02, .07), edge, .004)
                    R.sign('TEA', (0, -.1715, .10), -Y, .20, .08)
        else:
            for q in range(5):
                y = y0+.12+q*.19
                if (q+i) % 4 == 3:
                    continue
                if (q+i) % 2:
                    for r in range(1+(q*i) % 2):
                        rod((.33, y, z+.006+.125*r), (.33, y, z+.124+.125*r), .052, steel, 20, .004), rod((.33, y, z+.026+.125*r), (.33, y, z+.104+.125*r), .053, (coral, leaf, amber)[(q+r) % 3], 20)
                else:
                    with set_down((.28, y, z+.006), 90):
                        R.carton((0, 0, 0), .15, .26, .21, paper, ('BARLEY', 'LENTILS', 'SALT')[(q+i) % 3], 3*q-5)


def serve():
    """The hatch's counter: bowls in towers, a stack of trays, cups upside down, the day's sheet."""
    x0, y0, x1, y1 = pl.SERVE
    slab(rrect(x0, .10, x1, .96, .02), (0, .02, 0), X, Z, y1-.05, orange, .008)
    slab(rrect(x0+.05, 0, x1-.05, .11, .01), (0, .02, 0), X, Z, y1-.1, iron, .003)
    slab(rrect(x0-.03, -.30, x1+.03, y1+.02, .06), (0, 0, 1.0), X, Y, .045, inox, .012)
    n = 5
    for i in range(n):
        a = x0+.04+i*(x1-x0-.08)/n
        box((a+(x1-x0-.08)/n/2, y1-.022, .54), ((x1-x0-.08)/n-.03, .016, .76), orange, .006)
        rod((a+(x1-x0-.08)/n-.09, y1-.014, .82), (a+(x1-x0-.08)/n-.09, y1+.008, .82), .016, edge, 12)
    for i, (x, y, c) in enumerate(((.98, .20, 9), (1.18, .26, 6), (1.36, .16, 11))):
        crockery((x, y, 1.001), c, .078, cream if i != 1 else ice, .021)
    for i in range(7):
        slab(rrect(-.21, -.15, .21, .15, .04), (2.05+.006*(i % 3), .20-.004*(i % 2), 1.012+.014*i), X, Y, .010, (cream2, orange)[i % 2], .003)
    for i in range(11):
        x, y = 2.55+.095*(i % 6), .14+.12*(i//6)
        rod((x, y, 1.001), (x, y, 1.08), .042, (cream, orange, ice)[(i*7) % 3], 16, r2=.034)
    with set_down((3.45, .22, 1.044), 25, (90, 0)):
        rod((0, 0, 0), (0, .09, 0), .036, cream, 16, r2=.044)
    rod((3.72, .20, 1.0), (3.72, .20, 1.30), .13, inox, 26, .01), rod((3.72, .20, 1.30), (3.72, .20, 1.33), .135, orange, 26, .006), rod((3.72, .335, 1.08), (3.72, .40, 1.08), .014, edge, 10), rod((3.72, .39, 1.10), (3.72, .39, 1.05), .010, tar, 8)
    R.sign('BROTH', (3.72, .3325, 1.20), Y, .16, .08)
    w = WL['S']
    a, b, lo, hi = w.holes[1]
    R.board('SOUP', w.p((a+b)/2, 0, 2.40), w.n, 1.5, .30, orange)
    # the hatch's shutter, half its slats down and bent
    for i in range(4):
        z = hi-.03-.062*i
        w.beam((a+b)/2, -.18, z, b-a-.03, .016, .056, cream2, .004)
    with set_down(w.p((a+b)/2, -.18, hi-.30), 0, (0, 4)):
        for i in range(2):
            box((0, 0, -.062*i), (b-a-.10, .016, .056), cream2, .004)
        box((0, -.004, -.12), (b-a-.10, .03, .035), steel, .005)
    for s in (a+.012, b-.012):
        w.beam(s, -.18, (lo+hi)/2, .024, .05, hi-lo, steel, .003)


def table():
    """The middle table, where it was cut and weighed. The salvagers' supper is on it."""
    x0, y0, x1, y1 = pl.TABLE
    w, d = x1-x0, y1-y0
    with set_down((x0, y0, 0)):
        slab(rrect(0, 0, w, d, .04), (0, 0, .92), X, Y, .045, inox, .010)
        for x in (.06, w-.06):
            for y in (.06, d-.06):
                rod((x, y, .03), (x, y, .88), .022, edge, 14), rod((x, y, 0), (x, y, .035), .030, rubber, 14)
        slab(rrect(.05, .05, w-.05, d-.05, .02), (0, 0, .30), X, Y, .020, inox, .004)
        for i in range(2):
            c = w*(.28+.5*i)
            with part(f'Galley_Table_Drawer{i+1}', (c, 0, .79)):
                box((c, .012, .79), (.62, .022, .15), orange, .008), run([(c-.12, .0, .80), (c-.11, -.035, .80), (c+.11, -.035, .80), (c+.12, .0, .80)], .009, edge, sides=2)
            box((c, .36, .79), (.60, .66, .15), iron, .004)
        for x, r, h, m in ((.30, .17, .16, inox), (.72, .14, .22, copper), (1.62, .19, .12, inox)):
            pot((x, .38, .30), r, h, m, x > 1)
        pot((1.15, .42, .30), .15, .20, inox)
        slab(rrect(-.24, -.16, .24, .16, .03), (.55, .36, .955), X, Y, .032, timber, .006)      # board, bread, a knife, an onion halved
        with set_down((.50, .40, .955), 15):
            ball((0, 0, .045), .10, dough, (1.35, .8, .62), 18)
            for i in range(3):
                box((-.04+.05*i, 0, .100), (.012, .09, .008), k.flat('Crust', (.50, .31, .15), .9), .003, (0, 0, 25))
        with set_down((.66, .24, .960), -20):
            slab([(0, -.012), (.17, -.014), (.215, .004), (.20, .012), (0, .012)], (0, 0, 0), X, Y, .003, edge, 0), slab(rrect(-.12, -.013, .0, .013, .008), (0, 0, .006), X, Y, .018, tar, .003)
        ball((.38, .27, .985), .035, onion, (1, 1, .85), 14), ball((.44, .22, .957), .034, onion, (1, 1, .55), 14)
        for i in range(2):                                           # two bowls that were eaten from tonight, two spoons
            x, y = 1.18+.42*i, .20+.30*i
            rod((x, y, .921), (x, y, .975), .050, cream, 22, r2=.088), rod((x, y, .968), (x, y, .971), .074, soup, 20)
            run([(x+.03, y+.02, .98), (x+.10, y+.06, .985), (x+.16, y+.10, .99)], .005, edge)
        slab(rrect(-.15, -.12, .15, .12, .04), (1.72, .22, 1.0), X, Y, .075, cream2, .014), rod((1.72, .22, 1.0), (1.72, .22, 1.02), .10, inox, 24, r2=.14), slab(rrect(-.05, -.03, .05, .03, .01), (1.72, .099, .965), X, Z, .004, paper, 0)
        bottle((1.38, .58, .921), .036, .26, pane, tar, paper), bottle((1.50, .62, .921), .030, .15, amber, coral, paper)
        R.carton((.95, .60, .921), .16, .12, .20, paper, 'LENTILS', -12)
    # the pan rail over it, from the ceiling; it swung when she came down and stayed crooked
    with set_down(((x0+x1)/2, (y0+y1)/2, 2.16), 3, (2, -3)):
        run([(-.8, -.22, 0), (.8, -.22, 0), (.8, .22, 0), (-.8, .22, 0)], .013, edge, True, sides=2)
        for x in (-.4, 0, .4):
            run([(x, -.22, 0), (x, .22, 0)], .008, edge)
        for x in (-.7, .7):
            for y in (-.22, .22):
                run([(x, y, 0), (x*.94, y, H-2.16)], .006, steel)
        for i, (x, s, r, m) in enumerate(((-.62, -1, .13, copper), (-.30, -1, .10, copper), (.02, -1, .15, black), (.40, -1, .11, copper), (-.45, 1, .14, inox), (.10, 1, .10, copper), (.55, 1, .13, black))):
            y = s*.22
            run([(x, y, .015), (x, y+.012*s, .0), (x, y, -.05)], .005, steel)
            with set_down((x, y, -.05), 8*i-20, (90, 0)):
                run([(0, 0, 0), (0, -.16, .0)], .009, m), rod((0, -.16-r, -.022), (0, -.16-r, .022), r, m, 26, .006), rod((0, -.16-r, .022), (0, -.16-r, .0235), r-.014, m if m is not black else iron, 24)


def the_rest():
    e, s = WL['E'], WL['S']
    R.slider('E', 0, cream2, text='TABLES', plate=orange)
    a, b, lo, hi = s.holes[0]
    R.board('WAY OUT', s.p((a+b)/2, 0, 2.49), s.n, 1.02, .22, orange)
    R.extinguisher('S', W-4.42, 'HOT')
    n = WL['N']                                                      # knives on their strip, between range and fridge
    w = WL['W']
    slab(rrect(.30, 1.14, .92, 1.74, .03), w.p(0, .02, 0), w.d, UP, .02, timber, .005), R.sign('TODAY', w.p(.61, .0215, 1.56), w.n, .50, .26)
    for i, (u, z, t) in enumerate(((.46, 1.30, 'TEA'), (.74, 1.27, 'KNIVES'))):
        R.sign(t, w.p(u, .0215, z), w.n, .22, .12, tilt=(-4, 3)[i])
    slab(rrect(.34, 1.80, .90, 1.86, .01), w.p(0, .03, 0), w.d, UP, .03, steel, .004)
    for i in range(4):                                               # knives
        u = .40+.13*i
        slab([(u-.016, 1.82), (u+.016, 1.82), (u+.014, 1.62-.02*i), (u-.004, 1.58-.02*i)], w.p(0, .036, 0), w.d, UP, .003, edge, 0), slab(rrect(u-.014, 1.82, u+.014, 1.94, .008), w.p(0, .044, 0), w.d, UP, .016, tar, .003)
    # an apron on its hook, a crate somebody sits on, its cushion
    q = e.p(D-2.28, .02, 1.78)
    rod(q, q+e.n*.05, .010, edge, 8)
    vs = [e.p(D-2.28+(-.21+.42*i/8)*(.52+.48*min(1, j/3)), .05+.022*sin(i*1.9+j*.35)*min(1, j/2), 1.70-.10*j) for i in range(9) for j in range(9)]
    cloth(vs, 9, 9, orange)
    for t in (-.105, .105):
        run([e.p(D-2.28+t, .05, 1.70), e.p(D-2.28+t*.6, .05, 1.77), e.p(D-2.28, .05, 1.79)], .006, linen)
    with set_down((6.60, 2.26, 0), 12):
        for z in (.05, .20, .35, .47):
            for y in (-.21, .21):
                box((0, y, z), (.46, .02, .09), timber, .004)
            for x in (-.22, .22):
                box((x, 0, z), (.02, .42, .09), timber, .004)
        slab(rrect(-.22, -.20, .22, .20, .06), (0, 0, .58), X, Y, .07, coral, .025)
    R.work_lamp(*pl.LAMP, 223, (.50, -.10))
    R.sheets_down(5, (4.3, 5.2), (.4, 1.3), 'TODAY')
    for x, y in ((.92, 2.7), (4.35, 1.2)):                           # a bowl that rolled, a tin
        rod((x, y, .04), (x+.05, y+.02, .06), .045, cream, 18, r2=.08)
    rod((3.95, 1.42, .053), (4.06, 1.46, .053), .052, steel, 20, .004)
    for i in range(14):                                              # lentils of the split bag: a drift
        ball((1.05+.10*sin(i*2.4)*(i/9), 3.95+.12*cos(i*2.4)*(i/9), .006), .012+.006*(i % 3), dough, (1.4, 1.2, .6), 6)


cooker(), ovens(), fridge(), sinks(), rack(), serve(), table(), the_rest()
lx, ly = pl.LAMP
rs.done(R, {'door': ((5.85, .3, 1.62), (2.4, 4.0, 1.1), 18), 'range': ((4.0, 1.75, 1.6), (2.5, 4.5, 1.2), 22), 'sink': ((4.0, 1.3, 1.62), (.2, 2.9, 1.1), 20), 'fridge': ((2.0, 1.55, 1.65), (5.9, 4.4, 1.1), 20),
            'hatch': ((5.2, 3.6, 1.65), (2.2, .1, 1.2), 20), 'hub': ((2.9, -1.6, 1.65), (2.5, 4.4, 1.2), 21)},
        [('SPOT', (lx-.13, ly+.14, 1.72), (2.75, 4.2, 1.05), 280, WARM, .06, 104), ('POINT', (lx-.16, ly+.18, 1.80), (0, 0, 0), 24, WARM, .08), ('POINT', (2.62, 4.15, 1.02), (0, 0, 0), 1.2, (.5, .7, 1.), .05),
         ('AREA', (2.4, -1.3, 2.4), (2.5, 2.2, .7), 55, COOL, (2.8, 1.0)), ('AREA', (5.8, -1.2, 2.3), (5.6, 2., .3), 34, COOL, (1.2, 1.2)), ('POINT', (5.3, 1.3, 2.62), (0, 0, 0), 3, COOL, .1),
         ('POINT', (W+1.6, 3.3, 1.9), (0, 0, 0), 14, AMBER, .1),
         *([('AREA', (2.7, 2.5, H-.2), (2.7, 2.5, 0), 70, (1., .94, .84), (1.6, .5)), ('AREA', (2.62, 4.28, 1.86), (2.62, 4.3, 0), 20, (1., .92, .8), (1.5, .2)), ('AREA', (.22, 2.4, 1.54), (.3, 2.4, .9), 9, (1., .92, .8), (.06, 1.7))] if POWER else [])],
        'galley', beyond=lambda: (box((W+2.4, 3.3, .72), (1.6, .8, .06), orange, .02), box((W+2.4, 3.3, .35), (.2, .3, .7), iron, .02)))
