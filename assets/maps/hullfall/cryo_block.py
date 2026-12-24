"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/cryo_block.py -- [--shots <folder> [name ...]]

Block C, the middle of the cryo hall, as Alex asked for it on 2026-12-23 (denser pods stacked in different ways, the
harbour's level of detail, crashed, the lights off) and approved that day. The hall is three blocks on a line, `STEP`
metres apart: B (cryo_b.py, aft), this one, and D (cryo_d.py, at the break); Boarding and Waking lie under them
(cryo_low.py). The other scripts use this one's pieces.

The pods are the architecture. She packed her sleepers like a comb: cells one over the other twelve rows high, in
stacks a shoulder's width apart; and in the Well, a round shaft where a carrier once turned. She lies 5 degrees over to
starboard (-y), so what was loose has slid that way and the water stands there. The power is off. There is daylight
where the roof tore, the salvagers' lamps, and a few cells on their own batteries.

Frame: the hall's own, leaning with her: x toward the nose, y to port, z up from the deck. What hangs or floods is
drawn in the world's (`LEVEL`).

How a pod moves (Alex asked, 2026-12-23): you lie down in it on the deck below, in Boarding. A lid opens between the
lift's rails and the lift takes the pod up its two masts, turns it, and slides it into its cell feet first, where power
and coolant plug in at the back. Waking is the same way down, to the Waking room. If the power fails, a hatch in the
pod's head end opens by hand, and a ladder rolls along every wall to reach it. So every wall of doors has a lift's width
(`AISLE`) in front of it, and a gap a mechanic fits in (`GAP`) behind it."""
import random
import sys
from math import atan2, cos, degrees, hypot, pi, sin
from pathlib import Path
import bpy
from mathutils import Matrix, Vector
sys.path.insert(0, str(Path(__file__).resolve().parent))
import hub as h
from hub import C, X, Y, Z, T, fk, nz, lamp, crate, drum, ShipPen

rnd = random.Random(1201)
h.rnd = rnd
h.BASE, h.LEN = 210., 34.8
h.stripped = lambda x: .55
h.lit = lambda x, start: False
h.low_torn = lambda x, a: False
h.torn = lambda x, a: ((x-17.5)/10.)**2+((a-1.80)/.42)**2+.5*nz(x*.13, a*3, 8.) < 1
LEAN = 5.
TILT = Matrix.Rotation(LEAN*pi/180, 4, 'X')
WATER = -.86                                       # the water's height in the world
W, ROW, Z0, DEEP = 1.16, 1.005, .80, 2.45            # a cell's width, the rows' distance, the first row's middle, a cell's depth
GAP, AISLE = .90, 2.90                               # the service gap behind the cells; the lift's way in front of them
DD = DEEP*2+GAP                                      # a stack's depth, with cells on both faces
TRACK, BELT, WALK = 1.25, 4, 4.44                    # the lift's rails; the row left out for the nave's walk, and its height
C.update(fk.hexes(ink='262d4e', plumb='56617f', bone='cfc6b2', kick='3f455c', orange='d9683a', mint='7fb8ad', cream2='d9cdb4', frost='b9d2dc', ice='94b7c8', mud='4d4038', scorch='221d22', wetdeck='7d8496', tidal='2c5560', cloth1='b8563f', cloth2='46618c', cloth3='c9a24a', cloth4='6f8a63'))
STAMPS = {}
STEP = 35.5                                          # from one block of the hall to the next
LETTER = 'C'                                         # this block's, on its signs
# Pods nobody can get at, so nothing is searched there: under the slide's heap.
BURIED = lambda m, p: min(((p.x-x)**2+(p.y-y)**2)**.5 for x, y in ((13.6, 3.3), (15.3, 2.1), (15.7, 1.7), (14., 1.8))) < .55
LIVE = .022                                          # how many cells still run on their own batteries


def stamp(name, draw):
    """Something drawn once and put in many places."""
    m = ShipPen(SHEET)
    keep = [len(v) for v in (ShipPen.solids, ShipPen.loot, ShipPen.lamps)]
    draw(m)
    for v, n in zip((ShipPen.solids, ShipPen.loot, ShipPen.lamps), keep):
        del v[n:]
    STAMPS[name] = (name, m, [])


def put(m, name):
    STAMPS[name][2].append(m.T.copy())


def prints():
    p = fk.Prints()
    h.shared_prints(p)
    def sign(n, words, base, ink, w=640, hh=112, sub=None):
        q = p.new(n, w, hh, base).rect(0, 0, 1, .06, ink).rect(0, .94, 1, .06, ink)
        q.text(words, .05, .42 if sub else .28, min(.44, .9*w*7/(6*len(words)-1)/hh), ink)
        if sub:
            q.text(sub, .05, .16, .15, ink, .9)
    sign('b_name', 'BLOCK '+LETTER, 'ink', 'cream', 460, 130, '2160 SLEEPERS  WAKE GENTLY')
    sign('b_well', 'THE WELL', 'ink', 'amber', 460, 110, 'CARRIER TURNS WITHOUT WARNING')
    sign('b_next', 'BLOCK D', 'ink', 'cream', 460, 110, 'KEEP CLEAR OF THE DOOR')
    sign('b_prev', 'BLOCK B', 'ink', 'cream', 460, 110, 'KEEP CLEAR OF THE DOOR')
    sign('b_power', 'BLOCK '+LETTER+' POWER', 'orange', 'white', 460, 100)
    sign('b_lid', 'BOARDING AND WAKING', 'ink', 'cream', 460, 90, 'KEEP OFF THE LID')
    sign('b_lift', 'POD LIFT', 'ink', 'amber', 300, 70)
    sign('b_call', 'CALL A POD', 'black', 'mint', 200, 50)
    sign('b_hatch', 'PULL TO OPEN', 'cream', 'red', 220, 44)
    sign('b_off', 'NEEDS POWER', 'black', 'red', 260, 80)
    sign('b_cold', 'COLD BURNS', 'amber', 'dark', 300, 80)
    for i in range(6):
        p.new(f'num{i}', 150, 60, 'cream').text(f'{LETTER}{(i*731+118) % 2160:04d}', .06, .22, .56, 'dark')
    for i in range(4):
        p.new(f'bay{i}', 120, 300, 'ink').text(LETTER, .22, .62, .24, 'cream').text(f'{i+1:02d}', .14, .30, .20, 'amber').rect(.14, .2, .72, .02, 'cream').rows(.14, .15, .72, 3, .04, 'grey')
    for i, t in enumerate(['EMPTY', 'TAKE THIS ONE', 'K WAS HERE', 'LIVE  DONT CUT']):
        p.new(f'mark{i}', 60+22*len(t), 60, 'shellb').text(t, .04, .22, .56, 'red', .92)
    q = p.new('photo', 120, 100, 'white').rect(.07, .16, .86, .76, 'sky').rect(.07, .16, .86, .26, 'olive').disc(.36, .52, .10, 'brown').disc(.60, .47, .08, 'coral')
    p.new('kidsun', 160, 120, 'paper').disc(.7, .7, .16, 'yellow').line(.1, .2, .5, .25, .03, 'green').line(.3, .24, .3, .5, .03, 'brown').disc(.3, .58, .12, 'green')
    return p


# ------------------------------------------------------------------------------------------------ a sleeper's cell
def hexa(r, y, turn=pi/2):
    return [Vector((r*cos(turn+i*pi/3), y, r*sin(turn+i*pi/3))) for i in range(6)]


def door(m, tint, num, state='dead', far=False):
    """The cell's round door, facing -y about the origin: a dished ring, a port to look in by, a bar to pull."""
    ring = [(-.02, .485, 'ink', 'metal'), (.035, .485, 'ink', 'metal'), (.05, .455, tint), (.10, .43, tint), (.115, .30, tint), (.125, .285, 'plumb', 'metal'), (.15, .27, 'plumb', 'metal'), (.15, .225, 'plumb', 'metal'), (.09, .215, 'ink', 'metal')]
    if far:                                                         # five metres up nobody sees the bolts
        m.lathe((0, 0, 0), [ring[1], ring[3], ring[4], (.15, .26, 'plumb', 'metal'), (.09, .215, 'ink', 'metal'), (.09, 0, 'scorch', 'paint')], tint, 'worn', 9, -Y)
        m.bar((-.19, -.17, -.355), (.19, -.17, -.355), .035, .05, 'amber', 'worn', up=Z, r=0.)
        m.print(num, (0, -.112, .355), X, Z, .23, .092)
        return
    m.lathe((0, 0, 0), ring, tint, 'worn', 14, -Y)
    inner = {'dead': ('scorch', 'paint'), 'live': ((.50, .95, .88), 'glow'), 'ice': ('frost', 'soft')}[state]
    m.lathe((0, 0, 0), [(.055, .216, inner[0], inner[1]), (.075, 0, inner[0], inner[1])], *inner, 14, -Y)
    m.lathe((0, 0, 0), [(.12, .222), (.145, .15), (.155, 0)], (1., 1., 1.), 'glass', 14, -Y)
    for i in range(6):                                              # bolts
        a = i*pi/3+pi/6
        m.tube((cos(a)*.40, -.095, sin(a)*.40), (cos(a)*.40, -.125, sin(a)*.40), .022, 'plumb', 'metal', 6)
    for s in (-.15, .15):
        m.bar((s, -.09, -.355), (s, -.17, -.355), .03, .03, 'plumb', 'metal')
    m.bar((-.19, -.18, -.355), (.19, -.18, -.355), .035, .045, 'amber', 'worn', up=Z, r=.01)
    m.print(num, (0, -.112, .355), X, Z, .23, .092)
    live = state != 'dead'
    m.box((.315, -.125, .13), (.375, -.085, .23), (1., 1., 1.) if live else 'scorch', 'glow' if live else 'paint', .006)
    m.splat((-.12, -.108, -.33), X, Z, .15, 'mud', 'paint', 8, .3, stretch=.7)


def frame(m, tint='bone'):
    """The comb round a cell: a six-sided lip, chipped, over a dark throat."""
    a, b, c = hexa(W/3**.5+.003, 0), hexa(.565, -.035), hexa(.525, .10)
    for i in range(6):
        j = (i+1) % 6
        o = (a[i]+a[j])/2
        shade = (.80, .92, 1.06, 1.1, .96, .84)[i]
        m.face([a[i], a[j], b[j], b[i]], -Y*2+o*.1, 'worn', tint, a[j]-a[i], k=shade)
        m.face([b[i], b[j], c[j], c[i]], -o, 'worn', 'plumb', a[j]-a[i], k=1.2-shade*.4)
    m.face(c, -Y, 'paint', 'ink')


def throat(m):
    """An empty cell: the sleeve, its two rails, and the plugs at the back."""
    a, c = hexa(.525, .10), hexa(.50, 2.2)
    for i in range(6):
        j = (i+1) % 6
        k = [.95, .95, .30, .30]
        m.face([a[i], a[j], c[j], c[i]], -(a[i]+a[j]), 'worn', 'plumb', Y, k=k)
    m.face(c, -Y, 'paint', 'scorch')
    for s in (-.27, .27):
        m.bar((s, .06, -.36), (s, 2.1, -.36), .05, .05, 'steel', 'metal')
    m.box((-.34, 2.12, -.34), (.34, 2.2, .20), 'plumb', 'metal', .02)       # what the pod plugs into: coolant, power, air
    for s, t, q in ((-.19, 'mint', .12), (.10, 'orange', .10), (.10, 'copper', .06)):
        z = -.05 if t != 'copper' else -.24
        m.lathe((s, 2.12, z), [(0, q), (.10, q), (.10, q*.7), (.03, q*.6), (.03, 0)], t, 'metal', 10, -Y)
    for s, t in ((-.2, 'mint'), (.06, 'orange'), (.24, 'copper')):
        p = Vector((s, .16, .30))
        m.pipe([p+Y*.5+Z*.05, p, p+Vector((.02, -.20, -.10)), p+Vector((.05, -.26, -.55-abs(s))), p+Vector((.02, -.30, -.75-abs(s)))], .024, t, 'soft', 6)
        m.tube(p+Vector((.02, -.30, -.75-abs(s))), p+Vector((.02, -.30, -.84-abs(s))), .036, 'plumb', 'metal', 7)


def capsule(m, tint, num, canopy='glass', state='dead', hatch=True):
    """A whole pod loose from its cell, lying along +y from its door at the origin, its flat side at z -.44."""
    a = [Vector((.51*cos(i*pi/3), 0, .51*sin(i*pi/3))) for i in range(6)]
    for i in range(6):
        j = (i+1) % 6
        n = (a[i]+a[j]).normalized()
        top = i in (0, 1, 2)
        for y0, y1, glass in ((.02, .42, False), (.42, 1.68, top), (1.68, 2.15, False)):
            if glass:
                if canopy == 'glass':
                    for g in (1, -1):
                        m.face([a[i]+Y*y0, a[j]+Y*y0, a[j]+Y*y1, a[i]+Y*y1], n*g, 'glass', (1., 1., 1.))
                elif canopy == 'broken':
                    for k in range(5):
                        p, q = a[i].lerp(a[j], k/5), a[i].lerp(a[j], (k+1)/5)
                        d = .12+.4*abs(sin(k*3.1+i))
                        for g in (1, -1):
                            m.face([p+Y*y0, q+Y*y0, p.lerp(q, .4)+Y*(y0+d)], n*g, 'glass', (1., 1., 1.))
                            m.face([p+Y*y1, q+Y*y1, p.lerp(q, .7)+Y*(y1-d*.8)], n*g, 'glass', (1., 1., 1.))
            else:
                m.face([a[i]+Y*y0, a[j]+Y*y0, a[j]+Y*y1, a[i]+Y*y1], n, 'worn', tint if y0 < .4 or y0 > 1.6 else 'cream2', Y)
        if not top:
            m.face([a[i]*.93+Y*.42, a[j]*.93+Y*.42, a[j]*.93+Y*1.68, a[i]*.93+Y*1.68], -n, 'worn', 'plumb', Y)
        for y, w in ((.05, .10), (.42, .08), (1.05, .05), (1.68, .08), (2.10, .10)):
            m.bar(a[i]*1.03+Y*y, a[j]*1.03+Y*y, w, .06, 'plumb' if w > .06 else 'bone', 'worn', up=n, r=.012, ends=False)
    m.box((-.34, .44, -.40), (.34, 1.66, -.18), 'frost', 'soft', .06)
    m.box((-.24, .46, -.19), (.24, .78, -.08), 'white', 'soft', .04)
    m.box((-.35, 1.0, -.20), (.35, 1.6, -.12), rnd.choice(['cloth1', 'cloth2', 'cloth3']), 'soft', .04)
    if hatch:
        door(m, tint, num, state)
    m.face([p*.98+Y*2.15 for p in a], Y, 'worn', 'plumb')
    m.lathe((0, 2.15, 0), [(0, .30, 'steel', 'metal'), (.06, .30, 'steel', 'metal'), (.06, .20, 'ink', 'metal'), (.02, 0, 'ink', 'metal')], 'steel', 'metal', 12, Y)
    for s, t, l in ((-.12, 'orange', .5), (.05, 'mint', .8), (.15, 'copper', .35)):
        m.pipe([(s, 2.16, .06), (s*1.4, 2.32, .02), (s*2.0, 2.36+l*.2, -.24), (s*2.6, 2.30+l*.6, -.41)], .026, t, 'soft', 6)
    m.splat((0, .04, .0), X, Z, .01, 'mud')
    m.splat((-.30, 1.9, .27), Vector((.5, 0, .87)), Y, .13, 'mud', 'paint', 9, .9)


def icicles(m, a, b, n, long):
    a, b = Vector(a), Vector(b)
    for i in range(n):
        p = a.lerp(b, (i+rnd.random())/n)
        l = long*rnd.uniform(.25, 1.)
        m.tube(p, p-Z*l, .012+l*.045, 'frost', 'soft', 5, r1=.002, ends=False)


def protos():
    pal = ['mint', 'cream2', 'mint', 'lilac', 'cream2', 'teal']
    for i in range(6):
        def shut(m, i=i, far=False):
            frame(m, ('bone', 'cream2', 'bone', 'shellb', 'bone', 'cream2')[i])
            with m.at((0, .075, 0), 0, (0, 0, 7, 0, -5, 0)[i]):
                door(m, pal[i], f'num{i}', far=far)
            if i in (1, 4):                                                    # something ran down out of it
                m.splat((.10, -.04, -.47), X, Z, .10, 'rust', 'paint', 9, i, stretch=1.5)
        stamp(f'cell_shut{i}', shut)
        stamp(f'cell_far{i}', lambda m, shut=shut: shut(m, far=True))
    def live(m):
        frame(m)
        with m.at((0, .075, 0)):
            door(m, 'mint', 'num2', 'live')
    stamp('cell_live', live)
    def ice(m):
        frame(m, 'frost')
        with m.at((0, .075, 0)):
            door(m, 'frost', 'num3', 'ice')
        for a in range(13):
            t = a*.485
            m.splat((cos(t)*(.50+.05*(a % 2)), -.045-.002*a, sin(t)*(.50+.05*(a % 2))), X, Z, .09+.05*(a % 3), 'frost' if a % 2 else 'ice', 'soft', 15, a, jag=.72)
        icicles(m, (-.42, -.05, -.34), (.42, -.05, -.34), 9, .5)
    stamp('cell_ice', ice)
    def empty(m):
        frame_open(m)
        throat(m)
    stamp('cell_empty', empty)
    def opened(m, bed='cloth1'):
        """A hatch somebody opened by hand: the pod is still in its cell, and nobody is in the pod."""
        frame_open(m)
        a = hexa(.525, .10)
        b = [Vector((.40*cos(pi/2+i*pi/3), .06, .40*sin(pi/2+i*pi/3))) for i in range(6)]
        c = [Vector((v.x*1.05, 2., v.z*1.05)) for v in b]
        for i in range(6):
            j = (i+1) % 6
            m.face([a[i], a[j], b[j], b[i]], -Y, 'worn', 'lilac', a[j]-a[i])
            m.face([b[i], b[j], c[j], c[i]], -(b[i]+b[j]), 'worn', 'cream2', Y, k=[.95, .95, .4, .4])
        m.face(c, -Y, 'paint', 'scorch')
        m.box((-.26, .09, -.33), (.26, 1.95, -.22), 'frost', 'soft', .03)
        m.box((-.20, .14, -.23), (.20, .48, -.13), 'white', 'soft', .04)
        m.box((-.27, .62, -.23), (.27, 1.5, -.14), bed, 'soft', .04)
        m.pipe([(.05, .55, -.14), (.16, .12, -.24), (.20, -.05, -.34), (.24, -.08, -.72)], .07, bed, 'soft', 5)
        with m.at((-.47, -.02, 0), -112, 0, 9):
            with m.at((.47, 0, 0)):
                door(m, 'lilac', 'num1')
                m.print('b_hatch', (0, -.158, 0), X, Z, .34)
    stamp('cell_pried', opened)
    for n, out, t, k in (('half', .75, 'mint', 'glass'), ('out', 1.65, 'cream2', 'broken'), ('some', .32, 'lilac', 'glass')):
        def part_way(m, out=out, t=t, k=k):
            frame_open(m)
            throat(m)
            with m.at((0, -out, 0)):
                capsule(m, t, 'num4', k)
        stamp('cell_'+n, part_way)
    stamp('pod_a', lambda m: capsule(m, 'mint', 'num0'))
    stamp('pod_b', lambda m: capsule(m, 'cream2', 'num5', 'broken'))
    stamp('pod_c', lambda m: capsule(m, 'lilac', 'num1', 'none'))
    stamp('pod_live', lambda m: capsule(m, 'mint', 'num2', 'glass', 'live'))


def frame_open(m):
    """The lip without the plate behind it."""
    a, b, c = hexa(W/3**.5+.003, 0), hexa(.565, -.035), hexa(.525, .10)
    for i in range(6):
        j = (i+1) % 6
        o = (a[i]+a[j])/2
        m.face([a[i], a[j], b[j], b[i]], -Y*2+o*.1, 'worn', 'bone', a[j]-a[i], k=(.80, .92, 1.06, 1.1, .96, .84)[i])
        m.face([b[i], b[j], c[j], c[i]], -o, 'worn', 'plumb', a[j]-a[i])


# ------------------------------------------------------------------------------------------------ the stacks
def comb(m, cols, rows, hole=None, ripped=0., alley=False, belt=None):
    """One face of a stack in the frame drawn in: cells from x 0, their doors toward -y, on a kerb. `hole(x, z)` is
    where cells were torn out altogether. On an `alley` no pod stands out into the way. Row
    `belt` is left out for a walk."""
    n = 0
    for r in range(rows):
        if r == belt:
            z = Z0+r*ROW
            for c in range(cols):
                x = (c+.5)*W
                if hole and hole(x, z):
                    continue
                m.box((x-W/2, .10, z-.78), (x+W/2, .16, z+.78), 'teal', 'worn', 0.)
                m.pan((x, .10, z), X, Z, W-.06, .98, ('teal', 'kick')[c % 2], 'worn', .03, .05)
                m.box((x-.16, .01, z-.05), (x+.16, .08, z+.13), 'scorch', 'paint', .01)
                m.tube((x-W/2, .02, z+.36), (x+W/2, .02, z+.36), .035, 'copper', 'worn', 7)
            continue
        for c in range(cols-(r % 2)):
            x, z = (c+.5+.5*(r % 2))*W, Z0+r*ROW
            if hole and hole(x, z):
                continue
            wx = m.T @ Vector((x, 0, z))
            t = rnd.random()
            low = r < 3
            if t < .13+ripped*.5:
                k = 'cell_empty' if alley and r < 4 else rnd.choice(['cell_empty', 'cell_empty', 'cell_pried'])
            elif t < .13+ripped*.5+.06:
                k = 'cell_some' if alley and not low else 'cell_empty' if alley else rnd.choice(['cell_half', 'cell_some', 'cell_out'] if not low else ['cell_some', 'cell_half'])
            elif nz(wx.x*.35, wx.y*.2, wx.z*.35) > .43:
                k = 'cell_ice'
            elif rnd.random() < LIVE:
                k = 'cell_live'
            else:
                k = f'cell_{"shut" if r < 5 else "far"}{rnd.randrange(6)}'
            with m.at((x, 0, z)):
                put(m, k)
                if k in ('cell_half', 'cell_out'):
                    o = .75 if k == 'cell_half' else 1.65
                    m.solid('Pod', (-.47, -o, -.43), (.47, 0, .08))
                    if r < 6 and rnd.random() < .7:
                        m.holds('pod', (0, -o, 0))
                elif r < 2 and k == 'cell_pried':                                # somebody's things, still at their feet
                    m.holds('pod', (0, 0, 0))
                elif r < 2 and k.startswith('cell_shut') and int(abs(wx.x*7+wx.y*3)) % 5 == 0 and not BURIED(m, wx):   # still sealed: its lock wants power
                    m.solid('Machinery', (-.55, 0, -.48), (.55, 1.2, .48)), m.holds('pw_pod_sealed', (0, 0, 0)), m.box((-.10, -.012, .30), (.10, -.002, .36), 'white', 'sleep', 0.)
                elif low and k in ('cell_empty', 'cell_pried') and rnd.random() < .3:
                    m.loose((0, .3, -.35))
                if k == 'cell_live' and rnd.random() < .7:
                    m.light((0, -.45, 0), 'pod', 3.5)
            n += 1
    return n


def stack(m, cols, rows, two=True, hole=None, ripped=0., nave=False, belt=None, faces=(True, True)):
    """A free-standing stack in the frame drawn in: x 0 to cols cells, its front at y 0 (on the `nave`, or on an
    alley) and, if `two`, its back too."""
    l, z = cols*W, Z0+(rows-1)*ROW+.62
    d = DD if two else DEEP+.12
    if hole is None:
        m.solid('Machinery', (0, .0, 0), (l, DEEP, z))
    if two:
        m.solid('Machinery', (0, d-DEEP, 0), (l, d, z))
        m.box((-.02, d-DEEP, .02), (l+.02, d-.13, z-.02), 'ink', 'paint', 0.)
        service(m, l, z)
    m.box((-.02, .13 if hole is None else 2.2, .02), (l+.02, DEEP, z-.02), 'ink', 'paint', 0.)
    if faces[0]:
        comb(m, cols, rows, hole, ripped, not nave, belt)
    if two and faces[1]:
        with m.at((l, d, 0), 180):
            comb(m, cols, rows, None, ripped, True)
    for y, o in ((0, -1), (d, 1)) if two else ((0, -1),):
        m.box((-.02, min(y+o*.10, y-o*.14), 0), (l+.02, max(y+o*.10, y-o*.14), .16), 'plumb', 'worn', .02, 'b')
        m.bar((0, y+o*.0, z+.02), (l, y+o*.0, z+.02), .26, .30, 'bone', 'worn', r=.05)
        for r in range(1, rows, 2):                                          # the half cells at a row's ends
            for x in (.0, l):
                m.face([(x-.29 if x else 0, y-o*.02, Z0+r*ROW-.5), (x if x else .29, y-o*.02, Z0+r*ROW-.5), (x if x else .29, y-o*.02, Z0+r*ROW+.5), (x-.29 if x else 0, y-o*.02, Z0+r*ROW+.5)], (0, o, 0), 'worn', 'plumb', X, k=.8)
    for x, o in ((0, -1), (l, 1)):                                           # its ends: ribbed plates, stencilled, with a riser
        for y1 in ((0, d-DEEP) if two else (0,)):
            for y0 in (y1+DEEP*.25, y1+DEEP*.75):
                zz = .2
                while zz < z-.3:
                    hh = min(2.1, z-zz-.05)
                    m.pan((x, y0, zz+hh/2), Y if o > 0 else -Y, Z, DEEP/2-.04, hh-.04, 'bone' if zz > 2 else 'teal', 'worn', .05, .05, k=rnd.uniform(.86, 1.04))
                    zz += hh
            c = y1+DEEP*.5
            m.tube((x+o*.14, c, .1), (x+o*.14, c, z), .07, 'orange', 'worn', 9)
            m.tube((x+o*.13, c+.22, .1), (x+o*.13, c+.22, z), .04, 'steel', 'metal', 8)
            for k in range(int(z/1.4)):
                m.bar((x+o*.08, c-.16, .7+k*1.4), (x+o*.08, c+.36, .7+k*1.4), .05, .16, 'plumb', 'metal')
            m.splat((x+o*.06, y1+DEEP*.4, .5), Y if o > 0 else -Y, Z, .55, 'mud', 'paint', 11, x+y1, stretch=.6)
    m.box((-.05, -.05, z), (l+.05, d+.05, z+.14), 'plumb', 'worn', .03)


def service(m, l, z):
    """The gap behind the cells, drawn in the stack's frame: every pod's pipes, and rungs for whoever mends them."""
    y0, y1 = DEEP, DEEP+GAP
    for y, o in ((y0, 1), (y1, -1)):
        m.face([(0, y, .02), (l, y, .02), (l, y, z), (0, y, z)], (0, o, 0), 'worn', 'plumb', X, k=.8)
        for i in range(int(l/W)):
            x = (i+.5)*W
            m.tube((x, y+o*.05, .1), (x, y+o*.05, z), .045, ('mint', 'orange', 'copper')[i % 3], 'worn', 7)
            for r in range(3):
                m.box((x-.12, y, Z0+r*ROW-.12), (x+.12, y+o*.11, Z0+r*ROW+.12), 'plumb', 'metal', .01)
    x = .2
    while x < l:
        m.bar((x, y0, 3.0), (x, y1, 3.0), .06, .08, 'amber', 'worn')
        x += 2.4


def ladder(m, x, z):
    """A ladder that rolls along a stack's face, for getting to a hatch with the power off."""
    top = z-.2
    for s in (-.24, .24):
        m.bar((x+s, -.30, .10), (x+s, -.30, top+.1), .04, .06, 'steel', 'metal')
        m.lathe((x+s-.02, -.30, .075), [(0, .07), (.04, .07)], 'ink', 'metal', 9, X)
        m.bar((x+s, -.30, top), (x+s, -.06, top), .05, .08, 'amber', 'worn')
    for k in range(int((top-.3)/.31)):
        m.bar((x-.24, -.30, .36+k*.31), (x+.24, -.30, .36+k*.31), .03, .04, 'steel', 'metal', ends=False, r=0.)


def ladder_rail(m, l, z):
    m.bar((0, -.10, z-.16), (l, -.10, z-.16), .06, .07, 'steel', 'metal')


def tracks(m, x0, x1, top, y=0., up=None):
    """The lift's rails: two in the deck, two overhead. `up` is how far the upper ones still hang."""
    a, b = up or (x0, x1)
    for s in (-TRACK, TRACK):
        m.box((x0, y+s-.13, .001), (x1, y+s+.13, .008), 'ink', 'paint', 0., 'e')
        m.bar((x0, y+s, .02), (x1, y+s, .02), .07, .045, 'steel', 'metal', ends=False)
        m.bar((a, y+s*.72, top+.12), (b, y+s*.72, top+.12), .12, .22, 'orange', 'worn', r=.02)
    x = a+.4
    while x < b:
        m.bar((x, y-TRACK-.15, top+.27), (x, y+TRACK+.15, top+.27), .12, .10, 'plumb', 'worn')
        x += 2.4


def lid(m, x, y=0., ajar=0.):
    """Where pods come up through the deck, between the rails."""
    m.box((x-.80, y-1.12, .002), (x+.80, y+1.12, .012), 'scorch', 'paint', 0., 'e')
    for s in (-1, 1):
        m.pan((x+s*.38, y, .012), X, Y, .72, 2.14, 'orange', 'worn', .02, .05)
    for s in (-1, 1):
        for i in range(8):
            v = y-1.1+i*.28
            m.face([(x+s*.80, v, .014), (x+s*.80, v+.14, .014), (x+s*.92, v+.22, .014), (x+s*.92, v+.08, .014)], Z, 'worn', 'amber', X)
    m.print('b_lid', (x, y, .040), Y, -X, 1.7)


def lift(m, x, z, top, y=0., turn=0., reach=0., pod='pod_a', broken=False):
    """The pod lift: two masts on a car that spans the rails, and between them a carriage with a turntable and forks.
    It stands at x with its forks z above the deck."""
    with m.at((x, y, 0)):
        for s in (-1, 1):
            m.block('Machinery', (s*.95-.17, -TRACK-.05, .06), (s*.95+.17, TRACK+.05, .34), 'amber', 'worn', .04)       # the car's two beams
            for t in (-TRACK, TRACK):
                m.lathe((s*.95-.05, t-.045, .13), [(0, .12), (.09, .12)], 'steel', 'metal', 12, Y)
            m.solid('Rib', (s*.95-.13, -.20, .34), (s*.95+.13, .20, top))
            for t in (-.17, .17):                                               # a mast is two rails with rungs between
                m.bar((s*.95, t, .3), (s*.95, t, top), .16, .09, 'orange', 'worn', up=Y, r=.02)
            for k in range(int((top-.6)/.36)):
                m.bar((s*.95, -.17, .6+k*.36), (s*.95, .17, .6+k*.36), .05, .05, 'steel', 'metal', ends=False, r=0.)
            m.tube((s*.80, 0, z-.5), (s*.80, 0, top-.1), .014, 'steel', 'metal', 5, ends=False)
            m.box((s*.95-.2, -.95, top-.02), (s*.95+.2, .95, top+.10), 'plumb', 'metal', .03)
        m.bar((-.95, 0, top-.14), (.95, 0, top-.14), .22, .24, 'amber', 'worn', r=.03)
        m.block('Machinery', (1.13, -.55, .34), (1.62, .55, 1.05), 'orange', 'worn', .05)       # the winch, outside, clear of the lid
        m.lathe((1.38, -.22, 1.12), [(0, .20), (.05, .20), (.07, .13), (.37, .13), (.39, .20), (.44, .20)], 'steel', 'metal', 12, Y)
        m.print('b_lift', (1.375, -.555, .72), X, Z, .46)
        m.print('b_lift', (1.625, 0, .72), Y, Z, .9)
        with m.at((0, 0, z), 0, 7 if broken else 0):
            for s in (-1, 1):
                m.box((s*.78-.07, -.34, -.62), (s*.78+.07, .34, .50), 'amber', 'worn', .03)
            m.block('Machinery', (-.78, -.80, -.66), (.78, .80, -.56), 'plumb', 'worn', .02)
            m.lathe((0, 0, -.56), [(0, .55), (.05, .55), (.06, .30)], 'steel', 'metal', 16)
            with m.at((0, 0, 0), turn):
                for s in (-.28, .28):
                    m.bar((s, -1.05, -.48), (s, 1.05, -.48), .10, .08, 'steel', 'metal', r=.01)
                    m.bar((s, reach-1.0, -.455), (s, reach+1.0, -.455), .07, .05, 'amber', 'worn', r=.01)
                if pod:
                    with m.at((0, reach-1.075, .02)):
                        put(m, pod)
                        m.solid('Pod', (-.5, 0, -.44), (.5, 2.15, .44))


def spine(m, x, w, z, y=0., bay=0, power=False):
    """Between two stacks' faces: the upright the walks hang on, with a ladder, pipes and the bay's plate."""
    m.block('Rib', (x, y-.18, 0), (x+w, y+.5, z+.3), 'plumb', 'worn', .05)
    for s in (.14, w-.14):
        m.bar((x+s, y-.24, .25), (x+s, y-.24, z), .06, .05, 'amber', 'worn', up=Y)
    for k in range(int(z/.31)):
        m.bar((x+.14, y-.25, .42+k*.31), (x+w-.14, y-.25, .42+k*.31), .035, .035, 'amber', 'worn', up=Y, ends=False)
    m.print(f'bay{bay % 4}', (x+w/2, y-.285, 2.55), X, Z, .42)
    m.box((x+w/2-.23, y-.283, 1.98), (x+w/2+.23, y-.24, 3.12), 'ink', 'metal', .01)
    for s, t, r in ((-.07, 'copper', .035), (w+.06, 'mint', .05)):
        m.tube((x+s, y-.10, .1), (x+s, y-.10, z), r, t, 'worn', 8)


def grate(m, x, y, z, solid=True):
    """A walk of steel bars you can see down through, on two channels."""
    if solid:
        m.solid('Catwalk', (x[0], y[0], z-.12), (x[1], y[1], z))
    for yy in y:
        m.bar((x[0], yy, z-.08), (x[1], yy, z-.08), .07, .18, 'amber', 'worn', r=.012)
    n = int((x[1]-x[0])/.115)
    for i in range(n):
        xx = x[0]+(i+.5)*(x[1]-x[0])/n
        m.bar((xx, y[0], z-.025), (xx, y[1], z-.025), .022, .05, 'steel', 'metal', ends=False, r=0.)
    for i in range(1, 4):
        yy = y[0]+(y[1]-y[0])*i/4
        m.bar((x[0], yy, z-.03), (x[1], yy, z-.03), .02, .035, 'plumb', 'metal', ends=False, r=0.)


def pod_at(m, x, y, z, yaw, pitch=0., roll=0., kind=None, solid=True):
    """A loose pod, its door at (x, y); its flat side rests at z."""
    with m.at((x, y, z), yaw, roll, 0):
        with m.at((0, 0, .44), 0, 0, pitch):
            put(m, kind or rnd.choice(['pod_a', 'pod_b', 'pod_b', 'pod_c']))
            if solid:
                m.solid('Pod', (-.5, 0, -.44), (.5, 2.15, .44))
            if kind != 'pod_live' and rnd.random() < .6 and z < 1.5 and not BURIED(m, m.T.translation):
                m.holds('pod', (-.5, 1., 0), -90)
            if kind == 'pod_live':
                m.light((0, -.5, .1), 'pod', 4.)


# ------------------------------------------------------------------------------------------------ small things that were somebody's
def bag(m, x, y, yaw, tint, open_=False):
    with m.at((x, y, 0), yaw):
        w, d, t = .66, .44, .2
        m.box((-w/2, -d/2, 0), (w/2, d/2, t*.55), tint, 'soft', .03)
        for s in (-w*.32, w*.32):
            m.box((s-.025, -d/2-.006, 0), (s+.025, d/2+.006, t*.56), 'brown', 'soft', .004)
        if open_:
            m.box((-w/2+.03, -d/2+.03, t*.5), (w/2-.03, d/2-.03, t*.57), 'cream2', 'soft', 0.)
            with m.at((0, d/2, t*.55), 0, 0, -105):
                m.box((-w/2, -d, 0), (w/2, 0, t*.45), tint, 'soft', .03)
            for i in range(5):
                with m.at((rnd.uniform(-.2, .2), rnd.uniform(-.14, .1), t*.55+i*.02), rnd.random()*180):
                    m.box((-.16, -.11, 0), (.16, .11, .045), rnd.choice(['cloth1', 'cloth2', 'cloth3', 'cloth4', 'white']), 'soft', .02)
        else:
            m.box((-w/2, -d/2, t*.56), (w/2, d/2, t), tint, 'soft', .03)
            m.box((-.08, -d/2-.03, t*.4), (.08, -d/2, t*.62), 'ink', 'metal', .008)


def cage(m, x, y, yaw):
    """A luggage rack, bolted down, with a net front: what the sleepers of a bay brought along. One tag, one shelf."""
    with m.at((x, y, 0), yaw):
        w, d, z = 1.0, .42, 1.95
        m.solid('Machinery', (-w/2, -d/2, 0), (w/2, d/2, z))
        for a in (-w/2+.03, w/2-.03):
            for b in (-d/2+.03, d/2-.03):
                m.bar((a, b, 0), (a, b, z), .05, .05, 'amber', 'worn')
        for k in range(4):
            q = .10+k*.60
            m.box((-w/2, -d/2, q-.03), (w/2, d/2, q), 'plumb', 'worn', .005)
            if k < 3:
                for i, t in enumerate(rnd.sample(['luggage', 'teal', 'coral', 'navy', 'amber', 'olive'], 2)):
                    if k == 2 and i:
                        continue
                    a = -w/2+.27+i*.46
                    m.box((a-.21, -d/2+.05, q), (a+.21, d/2-.04, q+rnd.uniform(.32, .46)), t, 'soft', .03)
                    m.box((a-.05, -d/2+.02, q+.14), (a+.05, -d/2+.05, q+.20), 'ink', 'metal', .005)
        m.face([(-w/2, d/2, 0), (w/2, d/2, 0), (w/2, d/2, z), (-w/2, d/2, z)], Y, 'worn', 'plumb')
        for i in range(5):
            m.bar((-w/2+.1+i*.2, -d/2, .1), (-w/2+.1+i*.2, -d/2, 1.28), .014, .014, 'steel', 'metal', ends=False, r=0.)
        m.holds('luggage', (0, -d/2, .15))


def cloth(m, x, y, tint, r=.35):
    """A dropped garment: a low crumpled heap."""
    n = 9
    s = rnd.random()*9
    p = [Vector((x+cos(i*2*pi/n)*r*(.6+.4*sin(i*2.3+s)), y+sin(i*2*pi/n)*r*.7*(.7+.3*cos(i*1.7+s)), .012)) for i in range(n)]
    q = [Vector((x, y, 0)).lerp(v, .55)+Z*(.05+.05*sin(i*2.9+s)) for i, v in enumerate(p)]
    for i in range(n):
        j = (i+1) % n
        m.face([p[i], p[j], q[j], q[i]], (p[i]-Vector((x, y, 0)))+Z*.2, 'soft', tint, k=rnd.uniform(.75, 1.1))
    m.face(q, Z, 'soft', tint)


def shoes(m, x, y, yaw):
    for s in (-.07, .08):
        with m.at((x, y, 0), yaw+s*160):
            m.box((s-.045, -.14, 0), (s+.045, .13, .035), 'soot', 'soft', .012)
            m.box((s-.042, -.02, .03), (s+.042, .125, .10), 'brown', 'soft', .025)


def bear(m, x, y, yaw):
    """A knitted bear, face up."""
    with m.at((x, y, .07), yaw):
        m.ball((0, 0, 0), .085, 'cloth3', 'soft', 10, .8)
        m.ball((0, .13, .01), .062, 'cloth3', 'soft', 10, .9)
        for s in (-1, 1):
            m.ball((s*.045, .185, .02), .024, 'brown', 'soft', 6)
            m.ball((s*.10, .05, -.01), .032, 'cloth3', 'soft', 6)
            m.ball((s*.055, -.10, -.01), .036, 'cloth3', 'soft', 6)
            m.ball((s*.022, .14, .066), .008, 'ink', 'paint', 5)


def cable(m, pts, r=.022, tint='orange'):
    m.pipe(pts, r, tint, 'soft', 6)


def hang(level, m, p, length, tint, r=.022, swing=0.):
    """A cable hanging plumb from p (a point of the hall): her lean shows against it."""
    q = m.T @ Vector(p)
    pts = [q, q-Z*length*.35+X*swing*.2, q-Z*length*.7+X*swing*.6, q-Z*length+X*swing]
    level.pipe(pts, r, tint, 'soft', 5)
    level.tube(pts[-1], pts[-1]-Z*.10, r*1.7, 'plumb', 'metal', 6)


# ------------------------------------------------------------------------------------------------ the block
def deck(m, holes=(), gone=lambda x, y: False):
    """A block's deck. `holes` (x0, x1, y0, y1) lie on its tiles' seams: 2.9 m in x, 3 m in y from -33."""
    for i in range(12):
        for j in range(22):
            x, y = i*2.9, -33+j*3.
            if gone(x+1.45, y+1.5) or any(a-.1 < x < b-.1 and c-.1 < y < d-.1 for a, b, c, d in holes):
                continue
            q = [(x, y), (x+2.9, y), (x+2.9, y+3), (x, y+3)]
            dirt = [.92+.25*nz(a*.25, b*.25, 2.)-.012*max(0, -b) for a, b in q]
            m.face([(a, b, 0) for a, b in q], Z, 'plate', 'wetdeck', X, k=dirt)
            if holes or gone(x+4.35, y+1.5) or gone(x+1.45, y+4.5) or gone(x+1.45, y-1.5):
                m.box((x, y, -.4), (x+2.9, y+3, -.01), 'plumb', 'worn', 0.)
                m.solid('Deck', (x, y, -.4), (x+2.9, y+3, 0))
    if not holes:
        m.solid('Deck', (0, -33, -.4), (34.8, 33, 0))


def boots(m, ways):
    for x0, y0, x1, y1 in ways:
        n = int(hypot(x1-x0, y1-y0)/.36)
        a = atan2(y1-y0, x1-x0)
        for i in range(n):
            s = .11*(-1)**i
            p = Vector((x0+(x1-x0)*i/n-sin(a)*s, y0+(y1-y0)*i/n+cos(a)*s, .011))
            d, w = Vector((cos(a), sin(a), 0)), Vector((-sin(a), cos(a), 0))
            for b0, b1, k in ((-.13, -.05, .036), (-.02, .13, .045)):
                m.face([p+d*b0-w*k, p+d*b1-w*k, p+d*b1+w*k, p+d*b0+w*k], Z, 'paint', 'mud')


def dirt(m, n, xs, ys):
    for _ in range(n):
        m.splat((rnd.uniform(*xs), rnd.uniform(*ys), .002+rnd.random()*.006), X, Y, rnd.uniform(.2, 1.1), rnd.choice(['mud', 'mud', 'soot', 'plumb']), 'plate', 12, rnd.random()*9, stretch=rnd.uniform(.4, 1.))


def floor(pens):
    m = pens('floor')
    deck(m)
    top = Z0+11*ROW+.62
    tracks(m, 0, 34.8, top+.05, 0., (26.2, 34.8))
    lid(m, 5.6)
    for s in (-1, 1):
        for i in range(29):                                                     # and the lane's paint, mostly walked off
            if rnd.random() < .72:
                x = i*1.2
                m.face([(x+rnd.random()*.2, s*2.75-.09, .004), (x+1.2-rnd.random()*.2, s*2.75-.09, .004), (x+1.2-rnd.random()*.3, s*2.75+.09, .004), (x+rnd.random()*.3, s*2.75+.09, .004)], Z, 'worn', 'amber', X, k=.85)
    for i in range(9):                                                          # a drain down the middle
        x = i*3.9
        if i == 1:                                                              # the lid is there
            continue
        m.box((x+.1, -.22, .001), (x+3.8, .22, .010), 'scorch', 'paint', 0., 'e')
        for k in range(30):
            m.bar((x+.2+k*.12, -.22, .012), (x+.2+k*.12, .22, .012), .03, .015, 'steel', 'metal', ends=False, r=0.)
    dirt(m, 70, (0, 34.8), (-7, 4))
    boots(m, ((1., -1.8, 14., 2.2), (13., 2.1, 30., -1.4), (15., 1., 17.5, -7.)))


def port_side(pens, level):
    """Four stacks like library shelves, alleys 1.9 m wide between them, and the slide where bay two let go."""
    m = pens('port')
    hole = lambda x, z: hypot((x-4.4)/4.0, (z-5.2)/3.9)+.35*nz(x*.5, z*.5) < 1
    top = Z0+11*ROW+.62
    with m.at((.4, 3.6, 0)):
        stack(m, 7, 12, nave=True, belt=BELT)
        ladder_rail(m, 7*W, top)
        ladder(m, 6.4, top)
    spine(m, 8.52, .95, top, 3.6, 0)
    with m.at((9.5, 3.6, 0)):                                                    # the torn bay
        stack(m, 7, 12, True, hole, nave=True, belt=BELT)
        m.solid('Machinery', (0, 2.2, 0), (7*W, DEEP, top))
        m.solid('Machinery', (0, 0, 8.9), (7*W, 2.3, top))
        for r in range(12):                                                      # the comb's own ribs, bent where cells were
            for c in range(8):
                x, z = c*W+.5*W*(r % 2), Z0+r*ROW-.5
                if hole(min(x, 7*W-.2), z) and rnd.random() < .8:
                    b = rnd.uniform(-.35, .35)
                    m.bar((x, rnd.uniform(0, .5), z), (x+b, 2.2, z+rnd.uniform(-.2, .2)), .07, .12, rnd.choice(['plumb', 'rust', 'steel']), 'worn')
                    if rnd.random() < .5:
                        m.bar((x, 1.6, z-.4), (x+rnd.uniform(-.5, .5), rnd.uniform(-.7, .6), z+rnd.uniform(-.5, .5)), .05, .10, 'bone', 'worn')
        for _ in range(26):
            x, z = rnd.uniform(.8, 7.6), rnd.uniform(3.2, 9.)
            if hole(x, z):
                hang(level, m, (x, rnd.uniform(.4, 2.), z), rnd.uniform(.8, 3.6), rnd.choice(['orange', 'mint', 'copper', 'rubber']), .02+.01*rnd.random(), rnd.uniform(-.3, .3))
        for x, z, y, p in ((2.1, 7.6, -.4, -24), (6.6, 3.0, -.7, -14), (5.2, 8.4, -.2, 9)):          # three that stuck on the way out
            with m.at((x, y, z), rnd.uniform(-12, 12), 0, p):
                put(m, rnd.choice(['pod_b', 'pod_c']))
                m.solid('Pod', (-.5, 0, -.44), (.5, 2.15, .44))
    for x, y in ((17.62, 3.6), (19.85, 3.6)):                                    # the way through to the alleys: a low portal
        m.block('Rib', (x, y-.12, 0), (x+.24, y+DD, 3.3), 'orange', 'worn', .05)
    m.block('Rib', (17.6, 3.45, 3.0), (20.1, 3.6+DD, 3.5), 'orange', 'worn', .08)
    m.print('b_name', (18.85, 3.445, 3.25), X, Z, 1.5)
    with m.at((17.62, 3.6, 3.5)):
        for i in range(2):
            for r in range(2, 8):
                with m.at(((i+.5+.5*(r % 2))*W, 0, .62+r*ROW)):
                    if i == 0 or r % 2 == 0:
                        put(m, f'cell_shut{rnd.randrange(6)}')
        m.box((0, .14, 0), (2.45, DD-.14, 9.0), 'ink', 'paint', 0.)
        m.solid('Machinery', (0, 0, 0), (2.45, DD, 9.))
    with m.at((20.1, 3.6, 0)):
        stack(m, 7, 12, nave=True, belt=BELT)
        ladder_rail(m, 7*W, top)
        for k, (u, r) in enumerate(((1, 'mark1'), (4, 'mark0'), (5, 'mark3'))):   # the salvagers' chalk, on the kerb and doors
            m.print(r, ((u+.5)*W, -.105, .09), X, Z, .6, .12)
    spine(m, 28.25, .95, top, 3.6, 2)
    with m.at((29.25, 3.6, 0)):
        stack(m, 4, 12, nave=True, belt=BELT)
    y = 3.6+DD
    for i, (rows, x0, cols) in enumerate(((11, .4, 13), (7, 2.6, 12))):       # the stacks behind
        y += AISLE
        n = pens(f'port_stack{i}')
        with n.at((x0, y, 0)):
            stack(n, cols, rows, True, None, .12)
        with n.at((x0+cols*W+1.9, y, 0)):
            stack(n, 26-cols-(1 if x0 > 1 else 0), rows, True, None, .05)
        hi = Z0+(rows-1)*ROW+.62
        with n.at((0, y-AISLE/2, 0)):
            tracks(n, 0, 34.8, hi+.05)
            lid(n, 32.4 if i else 30.6)
            lift(n, (15.6, 24.)[i], (5.4, 3.4)[i], hi, 0, 0, (.0, .0)[i], ('pod_a', 'pod_c')[i], i == 1)
        with n.at((x0, y, 0)):
            ladder_rail(n, cols*W, hi)
            ladder(n, 3.3, hi)
        if i == 0:                                                              # and one on the first stacks' backs
            with n.at((28.3, y-AISLE, 0), 180):
                ladder_rail(n, 7*W, hi)
                ladder(n, 5.4, hi)
        n.light((9., y-1., 2.8), 'pod', 5.) if i else None
        y += DD


def walk(pens, level):
    """The walk on the nave's port side, and where the slide took it down."""
    m = pens('walk')
    y0, z = 2.25, WALK
    for x0, x1 in ((0., 9.6), (17.4, 34.8)):
        grate(m, (x0, x1), (y0, 3.5), z)
        h.rail(m, (x0+.05, y0+.03), (x1-.05, y0+.03), z, (), .10, .90)
        for x in (x0+.6, (x0+x1)/2, x1-.6):
            m.bar((x, 3.55, z-1.2), (x, y0+.1, z-.16), .07, .10, 'amber', 'worn')
    with m.at((9.6, y0, z), 0, 33, 0):                                          # the length that hangs by one end
        grate(m, (0, 5.2), (0, 1.25), 0)
        for i in range(3):
            m.bar((.5+i*1.5, .03, 0), (.5+i*1.5+.2*i, .03-.14*i, .95), .05, .05, 'bone', 'worn')
        m.bar((.4, .03, .95), (3.9, -.25, .9), .05, .07, 'brass', 'metal')


def slide(pens):
    """The pods bay two threw into the nave: a heap to climb from the floor to the torn bay."""
    m = pens('slide')
    for x, y, z, yaw, p, ro in ((10.4, 1.5, 0, 12, 0, 0), (11.7, 1.2, 0, -8, 0, 0), (13.0, 1.4, 0, 6, 0, 0), (14.3, 1.1, 0, -16, 0, 0), (15.7, 1.7, 0, -4, 0, 0),
                                 (11.0, 1.9, .90, 32, 6, 0), (12.5, 1.6, .92, -14, 4, 8), (14.0, 1.8, .90, 4, 8, -6), (15.3, 2.1, .88, -28, 5, 0),
                                 (12.0, 2.3, 1.80, 12, 9, -8), (13.6, 2.2, 1.82, -20, 8, 5), (12.9, 2.9, 2.66, 5, 12, 0), (14.6, 2.9, 2.5, -9, 10, 0),
                                 (9.7, -1.6, 0, 66, 0, 0), (13.6, -2.4, 0, 24, 0, 0), (16.4, -1.4, 0, -58, 0, 0), (12.2, -4.6, 0, 100, 0, 0), (18.6, -5.4, 0, 148, 0, 0),
                                 (24.6, .6, 0, 80, 0, 0), (6.2, .4, 0, -100, 0, 0), (22.6, .9, 0, 20, 0, 0)):
        pod_at(m, x, y, z, yaw, p, ro)
    pod_at(m, 20.6, -2.9, 0, -34, 0, 0, 'pod_live')
    for _ in range(150):                                                        # what broke
        x, y, s = rnd.gauss(13., 3.6), rnd.gauss(0., 2.0), rnd.uniform(.03, .22)
        if not (0 < x < 34 and -6 < y < 3.4):
            continue
        with m.at((x, y, .02), rnd.random()*360, rnd.uniform(-14, 14)):
            t = rnd.random()
            if t < .45:
                m.box((-s, -s*.5, -.01), (s, s*.5, .015), rnd.choice(['bone', 'cream2', 'mint', 'plumb', 'rust']), 'worn', 0.)
            elif t < .8:
                m.face([(-s*.6, 0, .02), (s*.5, -s*.3, .02), (.1*s, s*.7, .03)], Z, 'glass', (1., 1., 1.))
            else:
                m.tube((-s, 0, .02), (s, 0, .02), .018, rnd.choice(['copper', 'steel', 'orange']), 'metal', 6)


def girder(pens, level):
    """The carrier's top rail, down across the nave from the port stacks to the Well's lip, its trolley still on it."""
    m = pens('girder')
    a, b = Vector((22.6, 4.4, 12.9)), Vector((25.4, -5.0, .55))
    d = (b-a)
    l = d.length
    s = d.normalized()
    side = s.cross(Z).normalized()
    up = side.cross(s)
    r = lambda t, u, v: a+s*t+side*u*.42+up*v*.5
    for u, v in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
        m.bar(r(0, u, v), r(l, u, v), .16, .16, 'orange', 'worn', up=up, r=.02)
    n = 13
    for i in range(n):
        t0, t1 = l*i/n, l*(i+1)/n
        for u in (-1, 1):
            m.bar(r(t0, u, -1), r(t1, u, 1) if i % 2 else r(t0, u, 1), .07, .09, 'plumb', 'worn', up=side)
            m.bar(r(t0, u, 1 if i % 2 else -1), r(t1, u, -1 if i % 2 else 1), .07, .09, 'orange', 'worn', up=side)
        for v in (-1, 1):
            m.bar(r(t0, -1, v), r(t0, 1, v), .07, .07, 'plumb', 'worn', up=up)
    m.solid_in('Machinery', (0, -.55, -.62), (l, .55, .62), a, s, up.cross(s))
    c = r(l*.60, 0, 1.5)                                                        # the trolley
    with m.at(c, degrees(atan2(s.y, s.x)), degrees(-atan2(s.z, hypot(s.x, s.y)))):
        m.block('Machinery', (-.9, -.7, -.3), (.9, .7, .45), 'amber', 'worn', .08)
        m.lathe((0, -.45, .55), [(0, .30), (.05, .30), (.08, .2), (.82, .2), (.85, .30), (.9, .30)], 'steel', 'metal', 14, Y)
        m.print('b_well', (0, -.705, .08), X, Z, 1.3, .31)
    for k in range(5):
        t = l*(.2+k*.13)
        q = r(t, rnd.choice([-1, 1]), -1)
        hang(level, m, q, rnd.uniform(.8, 2.6), rnd.choice(['rubber', 'steel', 'orange']), .025)


WELL = (18., -12.4)


def well(pens, level):
    """The Well: five rings of pods round a shaft, and the carrier's arm in the middle, stopped as it turned."""
    m = pens('well')
    cx, cy = WELL
    R, N = 5.3, 22
    open_ = lambda k: 4 <= k <= 6                                               # toward the nave
    with m.at((cx, cy, 0)):
        for t in range(6):
            z = t*2.62
            for k in range(N):
                a0, a1 = 2*pi*k/N+pi/2-5.5*2*pi/N, 2*pi*(k+1)/N+pi/2-5.5*2*pi/N
                am = (a0+a1)/2
                e = Vector((cos(am), sin(am), 0))
                w = Vector((-sin(am), cos(am), 0))
                gate = open_(k)
                if t < 6 and (not gate or t > 1):                                # the ring's floor: a lip to stand on
                    for ri, ro, zz, n, tint in ((R-1.0, R+.85, z, Z, 'wetdeck'), (R-1.0, R+.85, z-.26, -Z, 'plumb')):
                        if t or n.z < 0:
                            m.face([Vector((cos(a)*q, sin(a)*q, zz)) for a, q in ((a0, ri), (a1, ri), (a1, ro), (a0, ro))], n, 'plate' if n.z > 0 else 'worn', tint, e)
                    p, q = [Vector((cos(a)*(R-1.0), sin(a)*(R-1.0), z-.13)) for a in (a0, a1)]
                    if t:
                        m.bar(p, q, .10, .30, 'amber' if t % 2 else 'bone', 'worn', up=Z, r=.02, ends=False)
                        with m.at(e*(R-.1)+Z*z, degrees(am)):
                            m.solid('Catwalk', (-.95, -.80, -.26), (.95, .80, 0))
                if t == 5 or gate and t < 2:
                    continue
                ruined = abs(((k-14) % N)) < 3 and t in (2, 3)
                if ruined and rnd.random() < .7:
                    with m.at(e*(R+.3)+Z*(z+1.2)):
                        for _ in range(2):
                            hang(level, m, (rnd.uniform(-.4, .4), rnd.uniform(-.4, .4), 1.1), rnd.uniform(1., 2.8), rnd.choice(['orange', 'mint', 'copper']))
                else:
                    with m.at(e*(R+.32)+Z*(z+.10), degrees(am)-90):
                        # upright: its canopy to the shaft
                        with m.at((0, 0, 0), 0, 0, 90):
                            put(m, 'pod_live' if (k, t) in ((0, 0), (12, 1), (17, 0), (20, 2), (9, 3)) else rnd.choice(['pod_a', 'pod_a', 'pod_b', 'pod_c']))
                        m.solid('Pod', (-.5, -.45, 0), (.5, .45, 2.2))
                m.bar(Vector((cos(a0)*(R+.35), sin(a0)*(R+.35), z)), Vector((cos(a0)*(R+.35), sin(a0)*(R+.35), z+2.36)), .20, .7, 'bone' if (k+t) % 3 else 'teal', 'worn', up=Vector((cos(a0), sin(a0), 0)), r=.03, ends=False)
                g = [e*(R+.86)-w*.85+Z*z, e*(R+.86)+w*.85+Z*z, e*(R+.86)+w*.85+Z*(z+2.36), e*(R+.86)-w*.85+Z*(z+2.36)]
                m.face(g, -e, 'worn', 'ink')
                m.face(g, e, 'worn', 'plumb')
        # spindle and arm
        m.solid('Rib', (-.55, -.55, 0), (.55, .55, 14.))
        m.lathe((0, 0, 0), [(0, 1.5, 'plumb', 'metal'), (.3, 1.5, 'plumb', 'metal'), (.4, 1.1, 'amber', 'worn'), (.9, 1.0, 'amber', 'worn'), (1.0, .5, 'steel', 'metal'), (14., .5, 'steel', 'metal'), (14.1, .8, 'plumb', 'metal'), (14.6, .8, 'plumb', 'metal'), (14.7, 0, 'plumb', 'metal')], 'steel', 'metal', 18)
        for k in range(26):
            m.lathe((0, 0, 1.2+k*.5), [(0, .5), (.03, .56), (.10, .56), (.13, .5)], 'plumb', 'metal', 14)
        with m.at((0, 0, 6.4), 38, 6):
            m.box((-.9, -.9, -.6), (.9, .9, .6), 'orange', 'worn', .14)
            m.solid('Machinery', (-.9, -.9, -.6), (.9, .9, .6))
            for s in (-.45, .45):
                m.bar((.8, s, 0), (3.3, s*.8, .1), .20, .32, 'orange', 'worn', r=.04)
                m.bar((3.3, s*.8, .1), (3.5, s*1.25, -.5), .14, .22, 'steel', 'metal', r=.03)
            m.solid('Machinery', (.8, -.7, -.2), (3.5, .7, .3))
            m.print('b_cold', (.0, -.905, .1), X, Z, 1.1)
            m.box((-.12, -.93, -.45), (.12, -.88, -.25), 'scorch', 'paint', .02)
            with m.at((3.3, -1.1, -.62), 12):
                put(m, 'pod_b')
                m.solid('Pod', (-.5, 0, -.44), (.5, 2.15, .44))
        m.pipe([(.4, .5, 6.9), (1.2, 1.2, 8.0), (.7, .8, 10.5), (.45, .4, 13.8)], .06, 'rubber', 'soft', 8)
        for i in range(15):                                                      # in the water at the bottom
            a, q = rnd.uniform(0, 6.3), rnd.uniform(1.8, 4.)
            if i < 3:
                pod_at(m, cos(a)*q*.8, sin(a)*q*.8-.6, .25, rnd.random()*360, rnd.uniform(-14, 14), 0)
    with m.at((cx-2.6, cy+3.0, 0)):
        lamp(m, 0, 0, 160, 2.2)
    m.box((14.2, -6.35, 5.05), (21.8, -6.05, 5.85), 'ink', 'metal', .05)
    m.print('b_well', (18, -6.05, 5.45), -X, Z, 3.0)


def starboard_side(pens, level):
    m = pens('starboard')
    top = Z0+11*ROW+.62
    for x0, cols, i in ((.4, 9, 0), (25.2, 8, 1)):
        with m.at((x0+cols*W, -3.6, 0), 180):
            stack(m, cols, 12, True, None, .05, True)
        with m.at((x0+cols*W+.95 if i == 0 else x0, -3.6, 0), 180):
            spine(m, 0, .95, top, 0, 1+2*i)
            ladder_rail(m, cols*W, top)
            ladder(m, 2.2 if i else 8.6, top)
        y = -3.6-DD
        for j, rows in enumerate((11, 7)):
            y -= AISLE
            n = pens(f'starboard_stack{i}{j}')
            c = cols-1 if j else cols
            with n.at((x0+c*W if i == 0 else 34.6, y, 0), 180):
                stack(n, c, rows, True, None, .10)
            hi = Z0+(rows-1)*ROW+.62
            span = (0., 10.6) if i == 0 else (25.4, 34.8)
            with n.at((0, y+AISLE/2, 0)):
                tracks(n, *span, hi+.05)
                lift(n, (4.4, 29.6)[i], (3.3, 6.3)[i] if j == 0 else 2.9, hi, 0, 0, 0, ('pod_b', 'pod_a')[i])
            y -= DD
    board(m, 12.6, -3.75, 180)                                                  # by the Well


def board(m, x, y, yaw, up=6.):
    """A block's power board: the lever somebody has to throw."""
    with m.at((x, y, 0), yaw):
        m.block('Machinery', (-.62, 0, 0), (.62, .5, 2.15), 'orange', 'worn', .05)
        m.box((-.52, -.03, .95), (.52, .01, 1.98), 'ink', 'metal', .02)
        m.print('b_power', (0, -.004, 2.06), X, Z, 1.05, .15)
        m.print('b_off', (-.20, -.034, 1.78), X, Z, .52)
        for i in range(8):
            m.box((-.44+(i % 4)*.17, -.06, 1.18+(i//4)*.20), (-.34+(i % 4)*.17, -.02, 1.32+(i//4)*.20), 'bone' if i % 3 else 'red', 'paint', .008)
        m.box((.27, -.07, 1.02), (.45, -.02, 1.90), 'plumb', 'metal', .015)
        m.bar((.36, -.05, 1.18), (.36, -.34, 1.06), .05, .06, 'red', 'worn', r=.01)
        m.tube((.24, -.35, 1.055), (.48, -.35, 1.055), .032, 'red', 'soft', 9)
        m.box((.30, -.045, 1.80), (.42, -.02, 1.88), (1., 1., 1.), 'alert', .006)
        for i in range(3):
            m.box((-.5+i*.36, -.02, .15), (-.18+i*.36, .01, .80), 'orange', 'worn', .015)
        m.tube((-.35, .2, 2.1), (-.35, .2, up), .06, 'plumb', 'metal', 9)
        m.tube((.0, .2, 2.1), (.0, .2, up), .04, 'orange', 'worn', 8)
        m.light((.36, -.6, 1.9), 'alarm', 4.), m.holds('lever', (.36, -.36, 1.08))


def cabinet(m, x, y, yaw):
    """A rigger's tool cabinet: two doors, a shelf of drawers under them."""
    with m.at((x, y, 0), yaw):
        m.block('Machinery', (-.42, -.18, .08), (.42, .22, 1.75), 'red', 'worn', .02)
        for s in (-1, 1):
            m.box((s*.21-.195, -.205, .75), (s*.21+.195, -.18, 1.70), 'orange', 'worn', .01)
            m.box((s*.05-.012, -.23, 1.1), (s*.05+.012, -.205, 1.32), 'steel', 'metal', .004)
        for k in range(3):
            m.box((-.39, -.205, .13+k*.20), (.39, -.18, .31+k*.20), 'orange', 'worn', .01)
            m.bar((-.12, -.225, .24+k*.20), (.12, -.225, .24+k*.20), .02, .02, 'steel', 'metal')
        m.holds('toolbox', (0, -.2, .9))


def panel(m, x, y):
    """Where you call a pod down, once there is power."""
    m.box((x-.20, y-.10, 1.02), (x+.20, y+.06, 1.72), 'orange', 'worn', .03)
    m.box((x-.15, y-.115, 1.36), (x+.15, y-.09, 1.64), 'black', 'paint', .008)
    m.print('b_call', (x, y-.118, 1.56), X, Z, .28)
    for i in range(6):
        m.box((x-.13+(i % 3)*.10, y-.125, 1.12+(i//3)*.10), (x-.07+(i % 3)*.10, y-.09, 1.18+(i//3)*.10), 'bone', 'paint', .006)


def salvage(pens):
    """Where the salvagers stopped for the night: their lamps, what they stacked, and what they had no use for."""
    m = pens('salvage')
    for x, y, a in ((9.0, 8.9, 180), (18.1, 8.9, 180), (11.3, -3.2, 180), (28.7, 8.95, 180)):   # the riggers' cabinets, on the uprights
        cabinet(m, x, y, a)
    lamp(m, 7.2, -1.9, 120, 1.9)
    m.mains([(x, 0, 6.2) for x in (4., 13., 22., 31.)], 20., 2.)
    lamp(m, 31.6, -2.6, 330, 2.0)
    m.light((29.0, -1.2, 4.6), 'alarm', 6.)
    lift(m, 29.0, 4.1, Z0+11*ROW+.62, 0, 0, .45, 'pod_a', True)
    panel(m, 28.7, 3.32)
    lamp(m, 25.9, 1.7, 215, 2.1)
    lamp(m, 12.4, 11.9, -80, 1.7)


    for x, y, a, t, o in ((5.2, -2.6, 12, 'olive', True), (4.0, -2.4, -8, 'orange', False), (32.6, 2.6, 80, 'olive', False), (33.3, 1.5, 25, 'orange', True)):
        crate(m, x, y, a, tint=t, open_=o)
    drum(m, 3.0, 1.6, .7, .7, 'orange', 25)
    drum(m, 33.2, -2.6, .55, .6, 'copper', 100)
    for i, (x, y, z) in enumerate(((1.4, -1.0, 0), (1.4, -2.1, 0), (1.4, -1.5, .9))):
        pod_at(m, x-1., y, z, -90+rnd.uniform(-4, 4), 0, 0, 'pod_a')
    cable(m, [(7.2, -1.9, .04), (6., -.8, .03), (4.6, .6, .03), (3.2, 1.4, .05)], .02, 'orange')
    cable(m, [(25.9, 1.7, .04), (27.4, .2, .03), (29.6, -.9, .03), (33.0, -2.3, .05)], .02, 'orange')
    with m.at((23.6, 2.3, 0), 0, 0, -14):                                        # a ladder against the stack
        for s in (-.24, .24):
            m.bar((s, 0, 0), (s, 0, 5.2), .05, .07, 'steel', 'metal')
        for k in range(16):
            m.bar((-.24, 0, .3+k*.31), (.24, 0, .3+k*.31), .03, .04, 'steel', 'metal', ends=False)
    # what people brought to sleep beside, all slid to starboard
    cage(m, 12.9, 3.2, 176)                                                     # the cases came out of their racks, not from nowhere
    cage(m, 24.45, -3.25, 4)
    for x, y, a, t, o in ((10.9, -2.7, 10, 'luggage', True), (9.9, -3.0, -30, 'teal', False), (23.6, -2.7, 50, 'coral', True), (23.2, -3.4, -15, 'navy', False)):
        bag(m, x, y, a, t, o)
    for i in range(26):
        cloth(m, rnd.uniform(5, 26), min(2.9, rnd.gauss(-2.6, 1.6)), rnd.choice(['cloth1', 'cloth2', 'cloth3', 'cloth4', 'white', 'lilac']), rnd.uniform(.18, .42))
    for x, y, a in ((9.1, -2.2, 20), (15.4, -4.2, 100), (22.2, -3.4, -40), (17.9, -.6, 60)):
        shoes(m, x, y, a)
    bear(m, 8.0, -2.35, 35)
    for i in range(30):
        n = rnd.choice(['photo', 'photo', 'kidsun', 'paper'])
        m.sheet(n, (rnd.uniform(5, 26), rnd.uniform(-5.6, 1.4), .014+rnd.random()*.004), X, Y, .16 if n != 'paper' else .2, rnd.random()*6)
    for i in range(16):
        m.loose((rnd.uniform(2, 32), rnd.uniform(-3, 2), .03))


def cold(pens, level):
    """A coolant main that burst: frost down the stack, and a tongue of ice across the deck."""
    m = pens('cold')
    for s, x0, x1 in ((1, 0, 21.5), (1, 24.5, 34.8), (-1, 0, 11.), (-1, 25., 34.8)):
        y = s*3.0
        m.tube((x0, y, 13.3), (x1, y, 13.3), .22, 'bone', 'worn', 12, ends=False)
        m.tube((x0, y-s*.45, 13.15), (x1, y-s*.45, 13.15), .12, 'orange', 'worn', 10, ends=False)
        x = x0+.6
        while x < x1:
            m.tube((x, y, 13.3), (x+.14, y, 13.3), .27, 'plumb', 'metal', 12)
            m.bar((x+.07, y-s*.6, 13.55), (x+.07, y+s*.8, 13.55), .08, .10, 'plumb', 'metal')
            x += 2.9
    m.pipe([(10.8, -3.0, 13.3), (11.5, -3.0, 13.1), (12.0, -2.8, 12.2), (12.0, -2.7, 11.4)], .22, 'frost', 'soft', 10)
    icicles(m, (10., -3., 13.1), (12., -2.8, 11.5), 14, 1.5)
    for i in range(16):
        t = i/15
        m.splat((11.6-2.6*t+rnd.uniform(-.4, .4), -3.0+2.1*t, .012+i*.0006), X, Y, rnd.uniform(.6, 1.5), 'frost' if i % 3 else 'ice', 'soft', 19, i, stretch=.7, jag=.6)
    for i in range(26):                                                         # frost ferns up the kerb
        m.splat((rnd.uniform(7.6, 11.), -3.49, abs(rnd.gauss(0, .28))+.05), -X, Z, rnd.uniform(.08, .20), 'frost' if i % 2 else 'ice', 'soft', 17, i, jag=.75)
    for _ in range(34):                                                         # cable from the roof's hole, plumb
        x, a = rnd.uniform(9, 26), 1.80+rnd.choice([-1, 1])*rnd.uniform(.30, .44)
        if not h.torn(x, a):
            hang(level, m, h.hull(x, a, True, 1.2), rnd.uniform(2, 9), rnd.choice(['rubber', 'orange', 'steel', 'copper']), .028, rnd.uniform(-.5, .5))


def flood(level):
    """The water, level while the ship is not."""
    y1 = WATER/sin(LEAN*pi/180)*cos(LEAN*pi/180)
    for i in range(12):
        for j in range(8):
            x0, x1 = i*2.9, (i+1)*2.9
            a, b = y1+(-31-y1)*j/8, y1+(-31-y1)*(j+1)/8
            level.face([(x0, a, WATER), (x1, a, WATER), (x1, b, WATER), (x0, b, WATER)], Z, 'water', 'tidal', X, k=[1.5-.09*j]*4)
    for i in range(60):                                                          # scum and small flotsam along its edge
        x, y = rnd.uniform(0, 34.8), y1-abs(rnd.gauss(0, 1.2))-.1
        level.splat((x, y, WATER+.003), X, Y, rnd.uniform(.08, .5), rnd.choice(['mint', 'cream2', 'mud']), 'soft' if i % 3 else 'worn', 9, i, k=.7, stretch=.4)


def half(x, z):
    """Half her inside width at height z over the deck."""
    for i in range(1, 80):
        p = h.hull(x, pi/2*i/80, z >= 1.1, .3)
        if (p.z > z) == (z >= 1.1):
            return p.y
    return 0.


def ends(pens, doors=((34.8, 0, 1.6, 'b_next'), (0., 180, 1.6, 'b_prev'))):
    """The section's bulkheads. Each block of the hall shuts off with a door twelve metres wide that takes power to lift:
    both hang jammed at a crouch's height off the deck, so there are always two ways out of a block without power."""
    m = pens('ends')
    for x, yaw, gap, sign in doors:
        with m.at((x, 0, 0), yaw):                                              # its face looks toward -x
            wide = [(z, half(x, z)) for z in range(0, 25, 2)]                   # it fills the hull and no more
            wide = [(z, w) for z, w in wide if w > 2]
            top = wide[-1][0]+1.
            m.solid('Bulkhead', (0, -3.3, gap), (.6, 3.3, top))
            m.box((.02, -3.3, 6.4), (.6, 3.3, top), 'ink', 'paint', 0.)
            for z, w in wide:
                for s in (-1, 1):
                    m.solid('Bulkhead', (0, min(s*3.3, s*w), z), (.6, max(s*3.3, s*w), min(z+2, top)))
                    if w > 3.4:
                        m.box((.02, s*3.3, z), (.6, s*w, min(z+2, top)), 'ink', 'paint', 0.)
            if yaw == 0:                                                         # the sill, over the joint to the next block
                m.block('Deck', (-.02, -3.3, -.4), (STEP-x+.02, 3.3, .02), 'kick', 'worn', .01)
            for s in (-1, 1):
                m.block('Rib', (-.55, s*3.3-(.1 if s > 0 else .7), 0), (.1, s*3.3+(.7 if s > 0 else .1), 7.0), 'orange', 'worn', .08)
                for k in range(11):
                    m.box((-.57, s*3.6-.16, .5+k*.58), (-.53, s*3.6+.16, .75+k*.58), 'ink', 'worn', 0.)
            for a in range(8):                                                  # wainscot either side of the door
                for s in (-1, 1):
                    y0 = s*(4.05+a*3.62+1.8)
                    if abs(y0)+1.8 > min(half(x, 0), half(x, 6.2)):
                        continue
                    m.pan((.02, y0, 1.3), -Y, Z, 3.52, 2.3, 'teal' if (a+(s > 0)) % 4 else 'plumb', 'worn', .06, .10, k=rnd.uniform(.85, 1.02))
                    m.pan((.02, y0, 4.35), -Y, Z, 3.52, 3.6, rnd.choice(['bone', 'cream2', 'bone', 'kick']), 'worn', .06, .10, k=rnd.uniform(.80, 1.0))
                    m.bar((-.06, y0-1.76, 2.5), (-.06, y0+1.76, 2.5), .06, .07, 'amber', 'worn')
                    m.splat((-.045, y0+rnd.uniform(-1, 1), .45), -Y, Z, rnd.uniform(.3, .6), 'mud', 'paint', 13, a, stretch=.5)
            for a in range(-8, 8):
                for b in range(6):
                    y0, z0 = a*4.+2, 7.2+b*2.8
                    if half(x, z0+2.6) < abs(y0)+2.:
                        continue
                    m.pan((.02, y0, z0+1.35), -Y, Z, 3.9, 2.7, rnd.choice(['bone', 'cream2', 'bone', 'plumb']), 'worn', .07, .12, k=rnd.uniform(.85, 1.02))
            m.box((-.62, -4.4, 6.2), (.1, 4.4, 7.3), 'plumb', 'worn', .10)
            m.print(sign, (-.62, 0, 6.75), -Y, Z, 4.4)
            for i in range(5):                                                  # the leaves, ribbed, one over the other
                z = gap+i*1.25
                if z > 6.2:
                    break
                m.box((-.12-.03*(i % 2), -3.3, z), (.3, 3.3, z+1.27), 'teal' if i % 2 else 'mint', 'worn', .04)
                m.bar((-.16, -3.25, z+.62), (-.16, 3.25, z+.62), .10, .16, 'plumb', 'worn', up=Z, r=.02)
                m.splat((-.16, rnd.uniform(-2, 2), z+.3), -Y, Z, .5, 'mud', 'paint', 13, i, stretch=.5)
            for i in range(11):                                                 # the lip's stripes
                y0 = -3.3+i*.6
                m.face([(-.17, y0+.3, gap+.02), (-.17, y0, gap+.02), (-.17, y0+.12, gap+.24), (-.17, y0+.42, gap+.24)], -X, 'worn', 'amber', Y)
            m.box((-.20, 2.2, gap+1.0) if gap else (-.20, 2.2, 1.0), (-.14, 3.0, (gap or 0)+1.3), 'black', 'paint', .01)
            m.print('b_off', (-.205, 2.6, gap+1.15), -Y, Z, .74)


h.SUN = dict(way=TILT @ Vector((16., -1.0, 0)) - TILT @ h.hull(17.5, 1.80), energy=9., world=.06)
_at = lambda p: tuple(TILT @ Vector(p))
h.SHOTS = {n: (_at(e), _at(t), f) for n, (e, t, f) in {
    'nave': ((2.6, -1.2, 1.7), (17.5, -.9, 4.2), 19), 'well': ((17.6, -2.4, 1.7), (18.4, -13., 5.2), 17), 'slide': ((18.6, -2.7, 1.65), (11.4, 3.2, 3.6), 20), 'alley': ((5.4, 11.3, 1.65), (15.8, 10.7, 3.4), 19),
    'back': ((32.5, -.4, 1.7), (17, -.8, 4.4), 19), 'power': ((14.6, -1.9, 1.65), (11.6, -3.9, 1.35), 24), 'close': ((9.6, -1.5, 1.35), (7.6, -3.6, .75), 24), 'lift': ((25.0, -2.7, 1.6), (29.0, .5, 3.7), 18), 'hatch': ((18.7, .2, 1.65), (21.6, 3.6, 1.6), 24), 'high': ((1.5, 2.9, 6.0), (20, -5.5, 4.4), 20)}.items()}


def run(name, title, draw):
    """Draws a part, leaning, and writes it."""
    global SHEET
    fk.b1.bc.reset_scene()
    ShipPen.wired = name in ('hub', 'storage', 'cockpit', 'crew')
    bpy.context.preferences.filepaths.save_version = 0
    SHEET = prints()
    protos()
    made, new = h.start(SHEET)
    def pens(n):
        m = new(n)
        m.T = TILT.copy()
        return m
    draw(pens, new('level'))
    print(sum(len(p) for n, _, p in STAMPS.values() if n.startswith('cell')), 'cells')
    h.finish(SHEET, made, name, title+', leaning as she lies: metres, x toward the nose, y to port.', list(STAMPS.values()))


def block_c(pens, level):
    h.vault(SHEET, pens)
    floor(pens)
    port_side(pens, level)
    walk(pens, level)
    slide(pens)
    girder(pens, level)
    well(pens, level)
    starboard_side(pens, level)
    salvage(pens)
    cold(pens, level)
    flood(level)
    ends(pens)
    level.light(tuple(TILT @ Vector((17.5, -5., 21.))), 'sky', 40.)


if __name__ == '__main__':
    run('cryo_block', 'Block C of the cryo hall', block_c)
