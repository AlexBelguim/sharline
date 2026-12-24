"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/spots.py -- [--check [name ...] | --shots <folder> [name ...]]

The small spots round the wreck: what people had built in this valley, what they have put up since she fell, and what fell
off her. One drawing each, on the flat ground the map clears for it: 11 m round, z 0, its front to -y (the map turns
that to the nearest road). Drawn with `country.py`'s kit.

Writes spots.glb (a node per spot, `Spot_<id>`) and spots.ron (each spot's solids, places to search and lamps)."""
import sys
from math import cos, hypot, pi, sin
from pathlib import Path
from types import SimpleNamespace
import bpy
sys.path.insert(0, str(Path(__file__).resolve().parent))
import country as c
import hub as h
import cryo_block as b
import shipkit as sk
from country import V, X, Y, Z, nz, pick, rnd, w
from hub import C, ShipPen, fk
from mathutils import Matrix, Vector

SPOTS = []                                              # (id, the plan's name, how it is drawn)


def spot(name):
    def keep(f):
        SPOTS.append((f.__name__, name, f))
        return f
    return keep


def prints():
    p = fk.Prints()
    h.shared_prints(p)
    p.new('map', 420, 300, 'sky').disc(.36, .52, .36, 'olive').disc(.62, .44, .22, 'sand').line(.05, .3, .95, .62, .012, 'blue').rect(.05, .06, .4, .05, 'dark')
    p.new('chalk0', 240, 60, 'kick').text('CUT HERE', .04, .25, .55, 'white', .92)
    p.new('mark', 200, 200, 'teal').disc(.5, .56, .26, 'cream').rect(.08, .30, .84, .05, 'cream').rect(.22, .20, .56, .035, 'cream')
    p.new('photo', 120, 100, 'white').rect(.07, .16, .86, .76, 'sky').rect(.07, .16, .86, .26, 'olive').disc(.36, .52, .10, 'brown').disc(.60, .47, .08, 'coral')
    for n, t, u, col, ink in (('halt', 'ROAD CLOSED', 'NOTHING HAS FALLEN HERE', 'red', 'cream'), ('mill', 'MILL BRIDGE', 'ONE LORRY AT A TIME', 'forest', 'cream'), ('pine', 'PINEWATCH', '2 KM  TEA  BEDS  VIEW', 'forest', 'cream'), ('bus', 'BUS 14', 'EVERY HOUR UNTIL IT FELL', 'deep', 'cream'), ('blast', 'EXPLOSIVES', 'NO SMOKING. REALLY', 'amber', 'dark'),
                              ('weigh', 'WEIGH HERE', 'QUARRY LORRIES ONLY', 'cream', 'dark'), ('fish', 'TROUT', 'BRING A BUCKET', 'deep', 'cream'), ('honey', 'HONEY', 'LEAVE THE MONEY IN THE TIN', 'amber', 'dark'), ('hike', 'SHELTER', 'CARRY OUT WHAT YOU CARRIED IN', 'forest', 'cream'),
                              ('trees', 'TREE NURSERY', '40 000 BY SPRING', 'forest', 'cream'), ('pump', 'PUMP HOUSE', 'KEEP CLEAR OF THE BELT', 'deep', 'cream'), ('mine', 'OLD WORKINGS', 'KEEP OUT', 'cream', 'red'), ('post', 'CHECKPOINT', 'PAPERS READY', 'cream', 'dark'), ('eats', 'HOT FOOD', 'SCRAP TAKEN AS PAYMENT', 'orange', 'cream')):
        p.new('q_'+n, 300, 90, col).rect(0, 0, 1, .05, ink).text(t, .05, .42, .40, ink, .9).text(u, .05, .14, .15, ink, .9)
    return p


# ------------------------------------------------------------------------------------------------ off the ship
@spot('Torn-off tail blade')
def tail_blade(m):
    c.trodden(m, 0, 0, 5, 'ash', 14)
    with m.at((0, 0, -.6), 14, 0, -24):
        c.hullplate(m, 11., 7.5, 'bone')
    with m.at((0, 1.2, 0), 14):
        for s in (-2.6, 2.6):                                                    # the actuators that swung it
            m.bar((s, .4, 1.2), (s*1.4, 4.2, .2), .36, .36, 'orange', 'worn', r=.05), m.solid_in('Machinery', (-.2, -.2, -2.), (.2, .2, 2.), (s*1.2, 2.3, .7), X, Vector((0, .3, .95)).normalized())
            m.tube((s, .4, 1.2), (s*1.2, 2.3, .72), .13, 'chrome', 'metal', 12)
    c.rocks(m, 0, 1.6, 12, 4., .4)
    w.rubble(m, 1., -3., 3., 40)
    for i in range(5):
        w.panel(m, rnd.uniform(-6, 6), rnd.uniform(-6, -2), rnd.uniform(.5, 1.3))
    c.thing(m, -3.2, -2.6, 24, tint='orange'), c.thing(m, 4.4, 2.8, -40, tint='olive', open_=True)
    c.thing(m, 5.2, -.4, 30)
    m.loose((1.8, -2.4, .04)), m.loose((-1.4, 3.4, .04))
    b.lamp(m, -4.6, -3.8, 60, 2.)


@spot('Lifeboat that opened')
def lifeboat_open(m):
    c.trodden(m, 0, -2.2, 3.6)
    with m.at((0, 1.2, 0), 8, -2, 3):
        c.lifeboat(m, True)
    for i in range(3):
        c.trunk(m, -2.2+i*1.7, -2.8-rnd.random(), rnd.uniform(0, 180), i == 1)
    c.fire(m, 3.4, -4.4)
    c.tarp(m, ((-4.8, 1., 2.2), (-3.2, -1.4, 1.9), (-5.6, -3.8, .1), (-7., -.6, .1)), 'orange', .1)
    for _ in range(8):
        b.cloth(m, rnd.uniform(-4, 5), rnd.uniform(-5, -2), pick('cloth1', 'cloth2', 'cloth3', 'white'), .35)
    c.cans(m, 3.4, -4.2, 9, 2.)
    m.loose((3.8, -3.4, .04)), m.loose((-5.4, -1.6, .04))


@spot('Lifeboat that did not')
def lifeboat_shut(m):
    c.trodden(m, 0, 0, 5.4, 'ash', 16)
    with m.at((0, .4, -.55), -16, 9, 34):
        c.lifeboat(m, False, 'orange')
    c.rocks(m, 2.6, .2, 14, 2.6, .5)
    for i in range(4):                                                           # someone tried to cut in
        with m.at((-1.6+i*.5, -2.6-.2*i, 0), i*40):
            c.canister(m, 0, 0, 0, pick('red', 'olive'))
    m.lathe((-3.6, -2.2, 0), [(0, .13), (1.2, .13), (1.36, .05), (1.45, .05)], 'orange', 'worn', 12)
    m.lathe((-3.3, -2.0, 0), [(0, .13), (1.0, .13), (1.16, .05), (1.25, .05)], 'mint', 'worn', 12)
    m.solid('Machinery', (-3.8, -2.4, 0), (-3.1, -1.8, 1.4))
    b.cable(m, [(-3.6, -2.2, 1.4), (-3., -2.8, .1), (-1.8, -2.4, .05), (-.8, -1.5, .6)], .025, 'orange')
    c.thing(m, -5., -.6, 70), c.thing(m, 4.6, -2.8, 30, tint='steel')
    m.box((3.0, -3.8, 0), (3.5, -3.6, .7), 'cream2', 'worn', .02)                 # a marker, with flowers
    for i in range(6):
        m.ball((3.0+i*.1, -4.0, .12), .06, pick('coral', 'yellow', 'white'), 'soft', 6)
    m.loose((-2.2, -3.4, .04)), m.loose((4.2, 1.8, .04))


@spot('Hanging lifeboat')
def lifeboat_hung(m):
    c.trodden(m, 0, 0, 4.)
    for x, y, l in ((-4.2, 2.4, 1), (4.4, 2.0, -1), (0., 4.6, 0)):               # three trees that caught it
        m.tube((x, y, -.4), (x+l*.7, y, 13.), .42, 'brown', 'wood', 11, r1=.20), m.solid('Rib', (x-.36, y-.36, 0), (x+.5, y+.36, 6.))
        for i in range(9):
            a = rnd.random()*6.3
            m.tube((x+l*.4, y, 5+i*.8), (x+l*.4+cos(a)*1.6, y+sin(a)*1.6, 5.2+i*.8), .05, 'timberb', 'wood', 6, r1=.015)
    with m.at((0, 2., 3.6), 6, 16, -9):
        c.lifeboat(m, False)
    for s in (-1, 1):
        m.pipe([(s*1.6, 2., 6.), (s*3.4, 2.2, 8.2), (s*4.4, 2.2, 10.)], .05, 'cream2', 'soft', 6)
    c.tarp(m, ((-4., 3., 10.2), (4., 3., 10.8), (3., 5., 7.4), (-3.6, 4.6, 7.)), 'orange', .7, 7)
    m.pipe([(-1.6, .4, 4.6), (-1.7, 0, 2.6), (-1.6, -.1, .4)], .03, 'cream2', 'soft', 6)
    for x, y in ((-1.2, -1.6), (2.2, -2.4), (0., -3.4)):
        c.trunk(m, x, y, rnd.uniform(0, 180), True)
    for _ in range(9):
        b.cloth(m, rnd.uniform(-4, 4), rnd.uniform(-5, 0), pick('cloth1', 'cloth2', 'cloth3', 'white'), .35)
    w.rubble(m, 0, 1, 2.6, 24), c.thing(m, 3.6, -.6, 50, tint='olive')
    m.loose((-3., -2.8, .04)), m.loose((1.2, .8, .04))


@spot('Cabin block thrown clear')
def cabin_block(m):
    """Three of her cabins in one piece, on their side against a bank."""
    c.trodden(m, 0, -1, 5.4, 'ash', 14)
    with m.at((0, 1.6, .15), 0, 0, 9):
        for i in range(3):
            x0, x1 = -5.4+i*3.6, -1.8+i*3.6
            for lo, hi, t in (((x0, 0, 0), (x1, 4.2, .14), 'plumb'), ((x0, 0, 3.0), (x1, 4.2, 3.16), 'bone'), ((x0, 4.1, 0), (x1, 4.25, 3.1), 'teal'), ((x0-.07, 0, 0), (x0+.07, 4.2, 3.1), 'cream2'), ((x1-.07, 0, 0), (x1+.07, 4.2, 3.1), 'cream2')):
                m.solid('Bulkhead', lo, hi), m.box(lo, hi, t, 'worn', .03)
            for k in range(2):
                m.pan((x0+.1, 1.1+k*2., .8), -Y, Z, 1.9, 1.2, ('orange', 'mint', 'lilac')[i], 'worn', .03, .05), m.pan((x1-.1, 1.1+k*2., .8), Y, Z, 1.9, 1.2, ('orange', 'mint', 'lilac')[i], 'worn', .03, .05)
            with m.at((0, 0, .14)):
                c.bed(m, (x0+x1)/2+.4, 4.05, 0, 0, pick('cream', 'cloth3', 'ice'))
                if i != 1:
                    c.lockers(m, x0+.12, 1.7, 0, 1, 'orange', 90)
                else:
                    with m.at((x1-.4, 1.4, 0), -90):
                        h.desk(m, 0, 0, 0)
            m.loose(((x0+x1)/2, 1.2, .18))
            for k in range(5):
                x = x0+.3+k*.7
                m.pipe([(x, .1, 3.0), (x+.1, -.3, 2.6), (x+rnd.uniform(-.2, .3), -.5, 1.9-rnd.random()*.6)], .025, pick('orange', 'copper', 'rubber', 'steel'), 'soft', 5)
                m.face([(x-.1, 0, 3.16), (x+.5, 0, 3.16), (x+.2, -rnd.uniform(.3, .9), 3.1)], Z, 'worn', 'bone', k=.6)
    c.steps(m, -3.6, 1.5, 1.2, .3), c.steps(m, 0, 1.5, 1.2, .3), c.steps(m, 3.6, 1.5, 1.2, .3)
    w.rubble(m, 0, -1., 4., 60)
    for _ in range(7):
        w.panel(m, rnd.uniform(-6, 6), rnd.uniform(-5, .6), rnd.uniform(.5, 1.2))
    for _ in range(9):
        b.cloth(m, rnd.uniform(-5, 5), rnd.uniform(-5, 1), pick('cloth1', 'cloth2', 'cloth4', 'white'), .35)
    c.trunk(m, 2.4, -2.6, 30, True)
    m.loose((-2., -2.2, .04))


@spot('Cryo pods in the trees')
def pods(m):
    c.trodden(m, 0, 0, 5, 'ash', 12)
    for x, y, z, yaw, p, r in ((-3.4, -1.2, .05, 20, 0, 3), (-.6, .6, .05, 74, 0, -4), (2.6, -1.8, .1, -30, 8, 0), (4.4, 2.6, .25, 110, -14, 10), (-4.2, 3.2, .05, -12, 0, 0), (.8, 4.0, .4, 160, 24, 6)):
        c.pod(m, x, y, z, yaw, p, r, x == -4.2)
        for k in range(4):
            m.splat((x+rnd.uniform(-.8, .8), y+rnd.uniform(-.8, .8), .03+k*.002), X, Y, rnd.uniform(.4, .8), 'frost', 'paint', 15, k, k=.8, jag=.5)
    for i in range(4):                                                            # someone has been bringing them together
        c.pallet(m, -5.8+i*.1, -3.6, i*.15, 6*i)
    for i in range(3):
        b.lamp(m, (-5.6, 3.4, 5.8)[i], (1., -3.6, .4)[i], (30, 140, 200)[i], 1.9)
    c.tarp(m, ((-5.4, 5.2, 2.4), (-2.6, 5.4, 2.4), (-2.6, 2., 1.9), (-5.4, 1.8, 1.8)), 'tarp', .2)
    for x, y, z in ((-5.4, 5.2, 2.4), (-2.6, 5.4, 2.4), (-2.6, 2., 1.9), (-5.4, 1.8, 1.8)):
        m.bar((x, y, 0), (x, y, z), .06, .06, 'timberb', 'wood')
    m.light((-4.2, 3.2, 1.3), 'pod', 5.)
    c.thing(m, -1.4, 5., 0), c.thing(m, 1.6, 1.2, 14, tint='mint')
    m.loose((1.4, -.4, .04)), m.loose((-2.4, -2.8, .04))


@spot('Seat rows in the mud')
def seats(m):
    c.trodden(m, 0, 0, 6, 'earthb', 18)
    for i, (x, y, yaw, r) in enumerate(((-3.6, -1.6, 12, 0), (-3.2, .8, 8, -14), (.6, -2.6, -20, 0), (1.6, .2, 4, 0), (4.4, 2.2, 40, 80), (-1., 3.4, 176, 0), (3.2, -4., -8, 16))):
        with m.at((x, y, .12 if r > 50 else 0), yaw, 0, r):
            h.sofa(m, 0, 0, 2.6, 0, ('seat', 'seatb', 'lilac')[i % 3])
            m.box((-1.3, -.4, -.02), (1.3, .4, .08), 'plumb', 'metal', .01)
    for x, y in ((-1.2, -.8), (2.6, -1.6), (-4.8, 2.6), (.4, 2.)):
        c.trunk(m, x, y, rnd.uniform(0, 180), rnd.random() < .5)
    for _ in range(12):
        m.sheet('paper', (rnd.uniform(-5, 5), rnd.uniform(-5, 5), .05), X, Y, .2, rnd.random()*6), b.cloth(m, rnd.uniform(-5, 5), rnd.uniform(-5, 5), pick('cloth1', 'cloth2', 'cloth3'), .3)
    b.shoes(m, -2.4, -3., 20), b.shoes(m, 2., 2.4, 100)
    w.rubble(m, 0, 0, 5., 30)
    m.loose((-.2, -1.2, .05)), m.loose((3.4, .8, .05)), m.loose((-3.4, 3.2, .05))


@spot('Hull plate standing in the trees')
def plate(m):
    c.trodden(m, 0, 0, 4.6, 'ash')
    with m.at((0, .6, -.8), 4, 0, 11):
        c.hullplate(m, 8.4, 8.6, 'cream2')
    c.tarp(m, ((-3.4, .4, 2.6), (1.4, .2, 2.7), (1.6, -2.8, 1.9), (-3.6, -2.6, 1.8)), 'tarp', .22)     # a camp in its lee
    for x in (-3.6, 1.6):
        m.bar((x, -2.7, 0), (x, -2.7, 1.9), .07, .07, 'timberb', 'wood')
    c.bunk(m, -2.2, -.7, 0, 0, False, 'cloth1')
    c.fire(m, 2.6, -3.4)
    c.thing(m, .2, -.6, 0), c.thing(m, 3.4, -.8, -20, tint='orange', open_=True)
    c.rocks(m, 0, .8, 12, 4.4, .45)
    m.print('chalk0', (1.8, -.20, 1.9), X, Z, 1.2)
    c.cans(m, 2.6, -3., 9, 2.)
    m.loose((-.8, -1.9, .04)), m.loose((3.6, -2.4, .04))


@spot('Lift pod in the hill')
def lift_pod(m):
    """A lift from the hub: a drum of glass and brass, half in the earth."""
    c.trodden(m, 0, 0, 4.6, 'earthb')
    with m.at((0, .8, -.6), 0, 0, 17):
        m.solid('Deck', (-1.5, -1.5, .5), (1.5, 1.5, .78)), m.solid('Hull', (-1.7, -1.7, 3.3), (1.7, 1.7, 3.8))
        m.lathe((0, 0, 0), [(0, 1.9, 'plumb'), (.5, 1.95, 'plumb'), (.55, 1.8), (.78, 1.75), (.78, 0, 'floor', 'deck')], 'brass', 'worn', 24)
        m.lathe((0, 0, 3.3), [(0, 0, 'cream2'), (.0, 1.75, 'cream2'), (.1, 1.9), (.45, 1.8), (.7, 1.1, 'plumb'), (.8, .3, 'plumb'), (.9, 0)], 'brass', 'worn', 24)
        for i in range(12):
            a = (i+.5)*pi/6
            p = V((cos(a)*1.72, sin(a)*1.72, 0))
            m.bar(p+Z*.7, p+Z*3.35, .12, .12, 'brass', 'metal', up=p.normalized())
            if i not in (8, 9):
                m.solid_in('Mullion', (-.45, -.06, .7), (.45, .06, 3.3), V((cos(a+pi/12)*1.7, sin(a+pi/12)*1.7, 0)), V((-sin(a+pi/12), cos(a+pi/12), 0)), V((-cos(a+pi/12), -sin(a+pi/12), 0)))
                q = V((cos(a+pi/6)*1.72, sin(a+pi/6)*1.72, 0))
                for o in (1, -1):
                    m.face([p+Z*.78, q+Z*.78, q+Z*(3.3 if i % 3 else 1.7), p+Z*(3.3 if i % 4 else 2.2)], p*o, 'glass', (1., 1., 1.))
        with m.at((0, 0, .78)):
            c.thing(m, .6, .4, 40), m.loose((-.5, .2, .04))
            m.box((-1.4, .8, .9), (-1.2, 1.1, 1.5), 'ink', 'worn', .02)
        m.light((0, 0, 3.0), 'service', 7.)
        for i in range(4):
            m.pipe([(cos(i)*.3, sin(i)*.3, 4.1), (cos(i)*.8, sin(i)*.8+1., 5.2), (cos(i)*1.4, 3.2+i*.2, 4.6-i*.3)], .06, 'steel', 'metal', 7)
    c.rocks(m, .4, 2.4, 14, 2.4, .55)
    w.rubble(m, 0, -2., 2.6, 30)
    c.thing(m, 3.2, -1.4, 20, tint='steel'), c.thing(m, -3.2, -.8, -30)
    m.loose((2., -3., .04))


@spot('Cut-up engine on a trailer')
def engine_trailer(m):
    c.ruts(m, -7, 7, 0)
    with m.at((-1.4, 0, 0)):
        c.frame(m, -4.2, 4.6, [-2.6, -1.4], z=.75)
        m.solid('Deck', (-4.2, -1.2, .75), (3.8, 1.2, .98)), m.box((-4.2, -1.2, .80), (3.8, 1.2, .98), 'timberb', 'wood', .02)
        for x in (-2.6, .2, 2.6):
            m.block('Machinery', (x-.15, -1., .98), (x+.15, 1., 1.3), 'timber', 'wood', .02)
        m.solid('Machinery', (-3.8, -1., 1.2), (3.2, 1., 3.1))
        m.lathe((-3.8, 0, 2.2), [(0, .3, 'soot'), (.0, .95, 'soot'), (.05, 1.02), (1.4, 1.02), (1.45, 1.1, 'copper', 'metal'), (1.7, 1.1, 'copper', 'metal'), (1.75, .95), (3.2, .9), (3.25, 1.05, 'plumb'), (3.6, 1.05, 'plumb'), (3.65, .8, 'copper', 'metal'), (4.6, .5, 'copper', 'metal'), (5.6, .95, 'heatb'), (6.8, 1.2, 'bell'), (6.8, 1.12, 'soot'), (5.7, .85, 'soot')], 'orange', 'worn', 24, X)
        for i in range(10):
            a = i*pi/5
            m.pipe([(-2.3, cos(a)*1.1, 2.2+sin(a)*1.1), (-1., cos(a)*1.14, 2.2+sin(a)*1.14), (-.2, cos(a)*1.0, 2.2+sin(a)*1.0)], .05, pick('copper', 'bone', 'orange'), 'metal', 7)
        for x in (-2., 1.6):
            m.bar((x, -1.25, .95), (x, 0, 3.35), .08, .02, 'amber', 'soft'), m.bar((x, 1.25, .95), (x, 0, 3.35), .08, .02, 'amber', 'soft')
    for i in range(3):
        w.panel(m, rnd.uniform(-4, 4), -3.4, 1.)
    c.thing(m, 5.4, -2.6, 12, tint='orange'), c.thing(m, -5.6, 3., 160), h.drum(m, 4.8, 3., .7, .8, 'copper', 30)
    c.cans(m, 3., -3.4, 8, 2.), b.lamp(m, -5.2, -2.8, 40, 2.), m.loose((3.6, -2.2, .04)), m.loose((-2.4, 3., .04))


@spot('Crashed cargo drone')
def cargo_drone(m):
    c.trodden(m, 0, 0, 5., 'ash', 14)
    with m.at((0, .4, .3), 24, 6, -7):
        m.solid('Machinery', (-1.7, -1., 0), (1.7, 1., 1.3))
        c.extrude(m, [(-1.8, .2), (1.4, .1), (2., .5), (1.7, 1.1), (.6, 1.4), (-1.6, 1.3), (-1.9, .9)], -.95, .95, 'bone', 'worn', .10)
        m.box((-1.2, -.97, .5), (.8, -.94, .9), 'orange', 'worn', .01), m.box((-1.2, .94, .5), (.8, .97, .9), 'orange', 'worn', .01)
        for i, (sx, sy) in enumerate(((1, 1), (1, -1), (-1, 1), (-1, -1))):
            if i == 3:
                continue
            e = V((sx*2.3, sy*2.5, 1.2 if i else .5))
            m.bar((sx*1., sy*.8, 1.), e, .22, .14, 'plumb', 'worn', r=.04)
            m.lathe(e-Z*.3, [(0, .9), (.0, 1.0), (.4, 1.0), (.4, .9), (0, .9)], 'orange' if i else 'bone', 'worn', 22), m.solid('Machinery', (e.x-.8, e.y-.8, e.z-.3), (e.x+.8, e.y+.8, e.z+.15))
            m.lathe(e-Z*.15, [(0, .16), (.25, .16), (.3, 0)], 'kick', 'metal', 12)
            for k in range(3):
                a = k*2*pi/3+i
                m.bar(e, e+V((cos(a)*.86, sin(a)*.86, .03)), .14, .02, 'kick', 'worn')
    with m.at((-3.4, -3., .1), 70, 0, 160):
        m.lathe((0, 0, -.2), [(0, .9), (.0, 1.0), (.4, 1.0), (.4, .9), (0, .9)], 'orange', 'worn', 22)
    for i, (x, y, a) in enumerate(((2.6, -2.8, 20), (3.8, -1.2, -40), (-2.6, 2.8, 70), (.6, -4., 8))):
        c.thing(m, x, y, a, tint=('steel', 'mint', 'orange', 'steel')[i], open_=i == 1)
    c.thing(m, -4.2, 1., 30)
    w.rubble(m, 0, 0, 3.4, 34), m.loose((1.8, -3.8, .04)), m.loose((-1.6, -2.4, .04))


# ------------------------------------------------------------------------------------------------ who came after
@spot('Survey van')
def survey_van(m):
    c.ruts(m, -8, 3, .6)
    with m.at((-.6, .6, 0), 4):
        c.van(m, 'bone', 'teal')
        with m.at((-1.6, .45, .52)):
            c.shelf(m, 0, .48, 0, 1.3, 1.3, 0, 'cabinet', 'plumb')
        m.loose((-.2, 0, .56)), m.light((-1., 0, 1.9), 'service', 5.)
    c.tarp(m, ((-2.6, -.6, 2.15), (.6, -.4, 2.15), (.8, -3.2, 1.9), (-2.8, -3.4, 1.9)), 'orange', .18)
    for x, y in ((.8, -3.2), (-2.8, -3.4)):
        m.bar((x, y, 0), (x, y, 1.9), .05, .05, 'steel', 'metal')
    c.table(m, -1., -2.4, 4, 1.8, 0, False), m.print('map', (-1., -2.4, .77), X, Y, .9), h.chair(m, .3, -3.2, 160, 'seat', True)
    for i in range(3):                                                            # tripods looking at the crater
        x, y = 3.4+i*1.1, -1.6+i*1.4
        for k in range(3):
            a = k*2.1
            m.bar((x+cos(a)*.45, y+sin(a)*.45, 0), (x, y, 1.35), .04, .04, 'amber', 'worn')
        m.box((x-.12, y-.16, 1.35), (x+.12, y+.16, 1.62), 'bone', 'worn', .02), m.tube((x, y-.2, 1.5), (x, y-.32, 1.5), .06, 'kick', 'metal', 10)
        m.solid('Machinery', (x-.2, y-.2, 0), (x+.2, y+.2, 1.6))
    c.thing(m, -4.4, -1.4, 80, tint='steel'), m.loose((-1.4, -2.3, .8)), c.cans(m, -1, -3.6, 5, 1.4)


@spot('Radar trailer aimed at the crater')
def radar(m):
    c.trodden(m, 0, 0, 4.6)
    c.frame(m, -2.2, 3.4, [-.6, .4], z=.7)
    m.solid('Machinery', (-2.2, -1.15, .7), (2.2, 1.15, 1.9)), c.extrude(m, [(-2.2, .75), (2.2, .75), (2.2, 1.9), (-2.2, 1.9)], -1.15, 1.15, 'olive', 'worn', .05)
    for i in range(4):
        m.pan((-1.65+i*1.1, -1.16, 1.3), X, Z, 1.0, .95, 'olive', 'worn', .03, .04)
    m.holds('cabinet', (-.55, -1.2, 1.2)), m.holds('cabinet', (1.65, -1.2, 1.2))
    m.lathe((0, 0, 1.9), [(0, .5), (.3, .45), (.35, .28), (1.2, .22)], 'plumb', 'worn', 16)
    with m.at((0, 0, 3.6), 18, -12):
        for i in range(11):                                                       # the dish: ribs and mesh, curved
            for j in range(5):
                f = lambda i, j: V((.9*((i-5.5)/5.5)**2+.5*((j-2.5)/2.5)**2-.2, (i-5.5)*.42, (j-2.5)*.46))
                q = [f(i, j), f(i+1, j), f(i+1, j+1), f(i, j+1)]
                o = V((-1, 0, 0))
                m.face([p+X*.03 for p in q], X, 'worn', 'bone', Y, k=.95), m.face([p-X*.03 for p in q], o, 'worn', 'olive', Y, k=.7)
            m.bar(f(i, 0)-X*.03, f(i, 5)-X*.03, .04, .06, 'plumb', 'metal')
        m.solid('Machinery', (-.4, -2.3, -1.1), (.6, 2.3, 1.1))
        m.bar((-.1, 0, 0), (1.7, 0, 0), .06, .06, 'plumb', 'metal'), m.box((1.6, -.14, -.12), (1.85, .14, .12), 'orange', 'worn', .03)
    for s in (-1, 1):
        for x in (-1.9, 1.9):
            m.bar((x, s*1.1, .8), (x, s*1.9, .1), .12, .12, 'plumb', 'worn'), m.lathe((x, s*1.9, 0), [(0, .28), (.08, .26), (.1, 0)], 'kick', 'metal', 12)
    c.tent(m, -4.6, -2.8, -100, 'olive', 2.8, 2.2, 1.7), c.thing(m, 4., -2.4, -14, tint='olive'), c.thing(m, 4.2, -1.2, 6, tint='olive', open_=True)
    m.pipe([(1.6, -1.1, .9), (2.8, -1.8, .04), (4.6, 1.8, .04), (4.4, 3., .3)], .035, 'rubber', 'soft', 6)
    with m.at((4.4, 3.4, 0), 20):                                                  # its generator
        m.block('Machinery', (-.7, -.4, .1), (.7, .4, .95), 'amber', 'worn', .04), m.bar((-.72, 0, .08), (.72, 0, .08), .8, .08, 'kick', 'metal')
        for i in range(6):
            m.box((-.5+i*.1, -.42, .35), (-.45+i*.1, -.39, .8), 'kick', 'worn', 0.)
    m.loose((-3., -1.6, .04)), m.loose((2.6, 2.6, .04))


@spot('Blown-down trees and a tent')
def blown(m):
    c.trodden(m, .4, -.6, 4.)
    for i, (x, y, a, l) in enumerate(((-1.5, 3.2, 8, 9.), (1.2, 4.2, 20, 8.), (-3.8, -3.4, -14, 6.4))):
        with m.at((x, y, .42), a):
            m.tube((-l/2, 0, 0), (l/2, 0, .1), .38, 'brown', 'wood', 11, r1=.22), m.solid('Machinery', (-l/2, -.34, -.42), (l/2, .34, .32))
            for k in range(8):
                t, g = rnd.uniform(-.2, .48)*l, rnd.random()*3.1
                m.tube((t, 0, 0), (t+.5, cos(g)*1.3, .1+sin(g)*1.2), .06, 'timberb', 'wood', 6, r1=.015)
            for k in range(9):                                                    # its root plate
                g = k*.7
                m.tube((-l/2, 0, 0), (-l/2-.3, cos(g)*1.25, sin(g)*1.1), .11, 'earth', 'wood', 7, r1=.03)
            m.lathe((-l/2-.25, 0, 0), [(0, .9, 'earthb'), (.2, .7, 'earthb'), (.3, 0, 'earthb')], 'earth', 'soft', 11, X), m.solid('Machinery', (-l/2-.4, -.9, -.4), (-l/2, .9, .9))
    c.tent(m, 1.6, -.6, 200, 'orange', torn=True), c.tent(m, -2., .4, 60, 'tarp')
    c.fire(m, -.2, -3.), c.thing(m, 3.6, -2.2, 40), c.thing(m, -.8, -1.4, 40)
    c.cans(m, -.2, -2.8, 9, 1.8), m.loose((2.8, .8, .04)), m.loose((-3.2, -1.8, .04))


@spot('Camp behind the berm')
def berm(m):
    for i in range(9):                                                            # sandbags and earth, bowed round the camp
        a = pi*(.12+.095*i)
        x, y = cos(a)*6.4, sin(a)*5.2-1.
        with m.at((x, y, 0), a*180/pi+90):
            m.solid('Machinery', (-1.05, -.45, 0), (1.05, .45, 1.15))
            for r in range(5):
                for k in range(4-(r % 2)):
                    m.box((-.98+k*.5+(r % 2)*.25, -.38+r*.04, r*.23), (-.50+k*.5+(r % 2)*.25, .38-r*.04, (r+1)*.23+.01), pick('canvas', 'sand', 'canvas', 'olive'), 'soft', .09)
    c.trodden(m, 0, .4, 4.4)
    c.tent(m, -3., 1.4, 40, 'olive', 3., 2.4, 1.8), c.tent(m, 2.8, 1.6, 130, 'olive', 3., 2.4, 1.8), c.fire(m, 0, -.6, True), c.table(m, .2, 2.6, 0, 1.6)
    for x, y, a, t in ((-4.4, -1.4, 60, 'olive'), (4.4, -1.6, -50, 'olive'), (4.9, -.4, -30, 'orange')):
        c.thing(m, x, y, a, tint=t)
    c.thing(m, -1.4, 3.2, -10), c.canister(m, -3.6, -1.8), c.canister(m, -3.2, -2., 0, 'olive'), m.loose((.4, 2.6, .8)), m.loose((1.4, -1.6, .04)), c.cans(m, 0, -.6, 10, 2.)
    c.mast(m, -1., 4.6, 6., .6, 'olive')


@spot('Scaffold under the nose')
def scaffold(m):
    c.trodden(m, 0, 0, 5.)
    for lev in range(4):                                                          # tubes and boards, four lifts, ladders up
        z = 2.1*lev
        for x in (-4., -1.4, 1.4, 4.):
            for y in (-1., 1.):
                m.tube((x, y, z), (x, y, z+2.1), .045, 'steel', 'metal', 7), m.solid('Rib', (x-.06, y-.06, z), (x+.06, y+.06, z+2.1))
        if lev:
            hole = (.9, 3.2) if lev % 2 else (-3.2, -.9)
            for x0, x1 in ((-4.1, hole[0]), (hole[1], 4.1)):
                m.solid('Deck', (x0, -1.05, z-.08), (x1, 1.05, z))
                for i in range(8):
                    m.box((x0+rnd.uniform(-.1, 0), -1.05+i*.26+.006, z-.05), (x1, -1.05+(i+1)*.26-.006, z), pick(*c.WOODS), 'wood', .006)
            m.solid('Deck', (hole[0], -1.05, z-.08), (hole[1], -.1, z)), m.box((hole[0], -1.05, z-.05), (hole[1], -.1, z), 'timber', 'wood', .006)
            for y in (-1., 1.):
                for q in (.5, 1.):
                    m.tube((-4., y, z+q), (4., y, z+q), .035, 'steel', 'metal', 6)
                m.solid('Rail', (-4.1, y-.04, z), (4.1, y+.04, z+1.05))
        hx = 3.2 if lev % 2 == 0 else -3.2
        if lev < 3:                                                               # a steep stair to the next lift
            s = 1 if hx > 0 else -1
            m.solid('Stair', (min(hx-s*2.4, hx), .1, z), (max(hx-s*2.4, hx), .95, z+2.1), 'PosX' if s > 0 else 'NegX', .12)
            for i in range(8):
                x = hx-s*2.4+s*(i+.5)*.3
                m.box((x-.15, .12, z+(i+1)*.262-.05), (x+.15, .92, z+(i+1)*.262), 'timber', 'wood', .006)
            for y in (.1, .95):
                m.bar((hx-s*2.4, y, z), (hx, y, z+2.1), .05, .12, 'steel', 'metal')
        for y in (-1., 1.):
            m.tube((-4., y, z), (-1.4, y, z+2.1), .035, 'steel', 'metal', 6), m.tube((4., y, z), (1.4, y, z+2.1), .035, 'steel', 'metal', 6)
    c.thing(m, -5.4, -1.6, 20, tint='orange'), c.thing(m, 5.4, .4, -80), c.planks(m, 1., -3., 6, 3.4, 3, 3)
    with m.at((0, 0, 4.2)):
        b.cabinet(m, -.2, .7, 0), m.loose((1., -.6, .03))
    with m.at((0, 0, 6.3)):
        c.thing(m, 1.4, -.6, 0, .8, .5, .5, 'steel'), m.loose((-1., -.5, .03)), b.lamp(m, 3.4, -.5, 60, 1.6)
    c.tarp(m, ((-4., -1.06, 6.2), (0., -1.06, 6.2), (0., -1.2, 2.4), (-4., -1.2, 2.3)), 'tarp', .15), m.loose((3., -2.2, .04))


@spot('Cable winch')
def winch(m):
    c.trodden(m, 0, 0, 4.4)
    m.block('Machinery', (-2.4, -1.4, 0), (2.4, 1.4, .3), 'timberb', 'wood', .04)
    m.lathe((-.9, 0, 1.2), [(0, 1.0, 'plumb'), (.1, 1.0, 'plumb'), (.12, .55), (1.68, .55), (1.7, 1.0, 'plumb'), (1.8, 1.0, 'plumb')], 'steel', 'metal', 22, X), m.solid('Machinery', (-.9, -.9, .3), (.9, .9, 2.1))
    for i in range(16):
        m.lathe((-.74+i*.095, 0, 1.2), [(-.045, .60), (0, .66), (.045, .60)], 'steel' if i % 3 else 'rust', 'metal', 16, X)
    for s in (-1, 1):
        m.block('Machinery', (s*1.15-.14, -.8, .3), (s*1.15+.14, .8, 1.5), 'orange', 'worn', .04)
    m.block('Machinery', (1.3, -.7, .3), (2.3, .7, 1.5), 'orange', 'worn', .05)
    m.tube((1.8, .3, 1.5), (1.8, .3, 2.5), .07, 'soot', 'metal', 9)
    for i in range(5):
        m.box((2.29, -.5, .55+i*.16), (2.33, .5, .63+i*.16), 'kick', 'worn', .005)
    m.tube((0, -.6, 1.6), (0, -9.5, .5), .03, 'steel', 'metal', 6)
    m.bar((-1.6, -.5, .3), (-1.7, -.7, 1.3), .05, .05, 'red', 'worn'), m.ball((-1.7, -.7, 1.35), .07, 'red', 'worn', 8)
    for s in (-1, 1):
        m.bar((s*2., 1.2, .2), (s*3.4, 4., -.2), .12, .12, 'steel', 'metal')
    c.tarp(m, ((-2.6, 1.6, 2.7), (2.6, 1.6, 2.7), (2.6, -1.4, 3.1), (-2.6, -1.4, 3.1)), 'tarp', .25)
    for x, y, z in ((-2.6, 1.6, 2.7), (2.6, 1.6, 2.7), (2.6, -1.4, 3.1), (-2.6, -1.4, 3.1)):
        m.bar((x, y, 0), (x, y, z), .09, .09, 'timberb', 'wood'), m.solid('Rib', (x-.06, y-.06, 0), (x+.06, y+.06, z))
    c.thing(m, -3.8, .6, -90), c.thing(m, 3.8, -.8, 70, tint='olive'), c.canister(m, 2.9, 1.4), c.canister(m, 3.3, 1.5, 0, 'olive'), m.loose((-2.9, -2.2, .04)), b.lamp(m, 3.4, -2.6, 100, 2.), h.drum(m, -4., 2.8, .8, .8, 'steel', 20)


@spot("Cooks' trailer")
def cooks(m):
    c.trodden(m, 0, -2., 4.6)
    c.frame(m, -2.6, 3.6, [-.5, .5], z=.6, r=.36)
    z = .72
    for lo, hi, t in (((-2.6, -1.1, z-.1), (2.4, 1.1, z), 'kick'), ((-2.6, 1.04, z), (2.4, 1.1, z+2.1), 'orange'), ((-2.6, -1.1, z), (-2.54, 1.1, z+2.1), 'orange'), ((-2.6, -1.1, z), (2.4, -1.04, z+.95), 'orange'), ((-2.6, -1.1, z+1.9), (2.4, -1.04, z+2.1), 'orange'), ((-2.7, -1.2, z+2.1), (2.5, 1.2, z+2.2), 'cream2')):
        m.block('Bulkhead', lo, hi, t, 'worn', .02)
    m.block('Bulkhead', (2.34, -1.1, z), (2.4, -.1, z+2.1), 'orange', 'worn', .02), m.box((-2.5, -1.45, z+.93), (2.3, -1.0, z+.98), 'steel', 'metal', .01), m.solid('Machinery', (-2.5, -1.45, z+.88), (2.3, -1.0, z+.98))
    with m.at((-.1, -1.12, z+1.98), 0, 0, -60):
        m.block('Hull', (-2.4, -.03, -1.), (2.3, .03, 0), 'cream2', 'worn', .02)
    c.steps(m, 1.9, 1.5, .8, .4, 1)
    m.solid('Stair', (2.4, -.1, 0), (3.6, 1., z), 'NegX', .2)
    for i in range(3):
        m.box((2.4+i*.38, -.1, z-(i+1)*.22), (2.78+i*.38, 1., z-(i+1)*.22+.06), 'timber', 'wood', .01)
    m.block('Machinery', (-2.4, .5, z), (.6, 1.04, z+.9), 'steel', 'metal', .02)
    for i in range(4):
        m.lathe((-2.1+i*.65, .75, z+.9), [(0, .22), (.02, .24), (.28, .24), (.29, .21), (.05, .2), (.05, 0)], pick('steel', 'copper', 'char'), 'metal', 14)
    m.holds('cabinet', (-1.6, .5, z+.4)), m.holds('cabinet', (0., .5, z+.4)), m.light((0, 0, z+1.9), 'service', 7.)
    m.print('q_eats', (0, -1.22, z+2.45), X, Z, 2.6), m.box((-1.4, -1.2, z+2.15), (1.4, -1.12, z+2.9), 'timberb', 'wood', .01)
    for x, y, a in ((-3., -4., 14), (.4, -4.6, -6), (3.6, -3.8, 20)):
        c.table(m, x, y, a, 1.7)
    c.fire(m, 4.6, .8, True), c.canister(m, -3.2, .6, 0, 'mint'), c.cans(m, 0, -4, 14, 3.6), c.thing(m, -4.2, -.6, 80, tint='olive'), m.loose((.4, -4.6, .8)), m.loose((-3., -4., .8))


@spot('Graves of scrapped robots')
def graves(m):
    c.trodden(m, 0, 0, 5., 'earthb', 12)
    for i in range(9):
        x, y = -4.4+(i % 3)*3.2+(i//3)*.7, -2.8+(i//3)*2.8
        m.solid('Machinery', (x-.5, y-1., 0), (x+.5, y+.8, .22))
        m.lathe((x, y-.1, -.1), [(0, 1.0), (.18, .85), (.32, .45), (.36, 0)], 'earth', 'soft', 13), m.bar((x, y+.95, 0), (x, y+.95, 1.05), .10, .10, 'plumb', 'metal')
        t = pick('cream2', 'orange', 'steel', 'teal')
        with m.at((x, y+.92, 1.1), rnd.uniform(-20, 20), rnd.uniform(-12, 12)):   # its head for a stone
            m.box((-.19, -.17, 0), (.19, .15, .30), t, 'worn', .06), m.box((-.14, -.185, .12), (.14, -.16, .21), 'black', 'water', .01)
            for s in (-1, 1):
                m.tube((s*.19, 0, .15), (s*.24, 0, .15), .07, 'kick', 'metal', 10)
        if i % 2:
            m.pipe([(x+.3, y-.3, .1), (x+.5, y-.5, .3), (x+.4, y-.9, .15)], .045, 'steel', 'metal', 7)
        if i % 4 == 0:
            m.ball((x, y-.4, .3), .06, 'yellow', 'soft', 6), m.ball((x+.12, y-.35, .28), .05, 'white', 'soft', 6)
    for _ in range(26):                                                           # what was not worth burying
        with m.at((4.6+rnd.gauss(0, .7), 2.6+rnd.gauss(0, .7), rnd.uniform(.05, .5)), rnd.uniform(0, 360), rnd.uniform(-40, 40)):
            m.bar((-.3, 0, 0), (.3, 0, 0), .10, .10, pick('cream2', 'orange', 'steel', 'kick'), 'worn', r=.02)
    m.solid('Machinery', (3.8, 1.8, 0), (5.4, 3.4, .5)), c.thing(m, -5.6, 2., -70), c.thing(m, 5., -2.4, -60), m.loose((4.2, 1.2, .05)), m.loose((1.2, -4.2, .04)), m.loose((-3., 4.2, .04))
    m.bar((4.2, -3.6, 0), (4.4, -3.5, 1.2), .05, .05, 'timber', 'wood')


@spot("Breakers' bunkhouse")
def bunkhouse(m):
    c.trodden(m, 0, -4., 3.6)
    with m.at((0, 1.2, 0)):
        c.hut(m, 9., 5.4, 2.5, 1.2, .3, 'tin', ('tinr', 'tin'), 'orange', 0., ((1.8, 7.2), (2.7,), (2.2, 6.6), ()), door_tint='teal')
        for i, x in enumerate((-3.4, -1.2, 1.4, 3.4)):
            c.bunk(m, x, 2.0, .3, 0, True, pick('cloth1', 'cloth2', 'cloth4'))
        for x in (-3.2, 3.2):
            c.footlocker(m, x, .9, .3, 0, pick('olive', 'orange', 'plumb')), c.bunk(m, x, -2.1, .3, 180, False, 'cloth3') if x > 0 else c.table(m, x+.3, -1.4, 0, 1.4, .3)
        c.stove(m, 0, .6, .3, 4.4), c.cans(m, 0, 0, 0, 1.), m.loose((.8, -.8, .33)), m.loose((-3., -1.4, 1.1)), m.light((0, -.4, 2.6), 'service', 8.)
    h.drum(m, -5., -3., .8, .8, 'copper', 30), c.thing(m, 5.2, -3.2, 14, tint='orange'), c.fire(m, 2.4, -5.4), c.cans(m, 2., -5., 10, 2.), c.thing(m, -3.4, -2.4, 0)


@spot('Rope-lift foot')
def rope_foot(m):
    ropeway(m, True)


@spot('Ropeway head')
def rope_head(m):
    ropeway(m, False)


def ropeway(m, foot):
    """A timber frame with the great wheel in it, a bucket on the rope, a hut for whoever minded it."""
    c.trodden(m, 0, -1., 4.6)
    for x in (-1.7, 1.7):
        for y in (-1.6, 1.8):
            m.bar((x*1.25, y*1.15, -.2), (x, y, 4.4), .26, .26, 'timberb', 'wood', r=.02), m.solid('Rib', (x*1.18-.2, y*1.1-.2, 0), (x*1.18+.2, y*1.1+.2, 4.4))
        m.bar((x, -1.9, 4.4), (x, 2.2, 4.4), .24, .28, 'timber', 'wood', r=.02), m.bar((x*1.2, -1.7, .5), (x, 1.8, 4.2), .14, .14, 'timber', 'wood')
    for y in (-1.6, 1.8):
        m.bar((-2., y, 4.6), (2., y, 4.6), .24, .24, 'timber', 'wood', r=.02)
    m.lathe((0, .1, 3.5), [(0, 1.35), (.05, 1.42), (.10, 1.30), (.16, 1.42), (.21, 1.35)], 'rust', 'metal', 26), m.lathe((0, .1, 3.2), [(0, .2), (.9, .2), (.95, 0)], 'plumb', 'metal', 12)
    for i in range(6):
        a = i*pi/3
        m.bar((0, .1, 3.6), (cos(a)*1.32, .1+sin(a)*1.32, 3.6), .10, .08, 'rust', 'metal')
    for s in (-1, 1):
        m.tube((s*1.4, 0, 3.6), (s*1.4, -10.5, 5.6 if foot else 2.6), .03, 'steel', 'metal', 6)
    y, z = -4.2, 4.3 if foot else 3.2
    m.bar((1.4, y, z), (1.4, y, z-1.2), .06, .08, 'plumb', 'metal')
    with m.at((1.4, y, z-2.1), 0, 0, 0):
        c.extrude(m, [(-.7, .9), (-.45, 0), (.45, 0), (.7, .9)], -.5, .5, 'orange', 'worn', .03), m.solid('Machinery', (-.6, -.5, 0), (.6, .5, .9)), m.box((-.6, -.42, .88), (.6, .42, .905), 'earthb', 'soft', 0.)
    with m.at((-5., 2.4, 0), 70):
        c.hut(m, 3., 2.6, 2.2, .8, .2, 'board', ('tinr', 'tin'), None, -.6, ((2.2,), (1.3,)), door_tint='red'), c.table(m, .4, .7, 0, 1.2, .2, False), c.footlocker(m, -.8, .8, .2), m.loose((.4, .7, .98))
    c.planks(m, 4.8, 2.2, 82, 3.4), c.thing(m, 4.4, -1.8, 30, tint='olive', open_=not foot), c.thing(m, -2.8, 3.4, 10), m.loose((3., .6, .04))
    c.rocks(m, 0, 3.6, 8, 3., .4)


@spot('Burnt-out drone post')
def drone_post(m):
    c.trodden(m, 0, 0, 5.4, 'ash', 18)
    c.wall(m, (-3., -2.), (3., -2.), (0, 2.5), [(2.4, 3.6, 0, 2.1), (.6, 1.8, 1., 1.9)], 'block', 'ash', inside=None), c.wall(m, (3., -2.), (3., 2.2), (0, 1.6), (), 'block', 'ash', inside=None), c.wall(m, (3., 2.2), (-3., 2.2), (0, 2.5), [(3.8, 5.2, 1., 1.9)], 'block', 'concreteb', inside=None), c.wall(m, (-3., 2.2), (-3., -2.), (0, 2.5), (), 'block', 'ash', inside=None)
    for i in range(6):
        m.bar((-3.1+i*.9, -2.2, 2.5), (-2.9+i*.95, rnd.uniform(-.6, 2.4), 2.6-rnd.random()*1.6), .12, .16, 'ash', 'wood')
    for i in range(3):                                                            # charging cradles, a drone still in one
        x = -2.+i*1.8
        m.block('Machinery', (x-.6, 1.2, 0), (x+.6, 2.1, .7), 'plumb', 'worn', .03), m.box((x-.5, 1.3, .7), (x+.5, 2.0, .76), 'char', 'metal', .01)
        if i != 1:
            m.box((x-.25, 1.45, .80), (x+.25, 1.95, .98), 'char' if i else 'bone', 'worn', .05)
            for s in (-1, 1):
                for t in (-1, 1):
                    m.bar((x, 1.7, .9), (x+s*.45, 1.7+t*.35, .98), .05, .04, 'kick', 'metal'), m.lathe((x+s*.45, 1.7+t*.35, .98), [(0, .2), (.03, .2), (.03, 0)], 'soot', 'metal', 12)
    c.mast(m, 4.6, 3.2, 7., .8, 'soot'), c.thing(m, -2.6, -1.2, -90), c.thing(m, 1.8, -.8, 10, tint='steel', open_=True), c.thing(m, -4.6, -.6, 74, tint='steel')
    w.rubble(m, 0, 0, 3., 60, ('ash', 'concreteb', 'soot', 'plumb')), m.loose((.4, .2, .05)), m.loose((-1.2, -3.2, .04)), m.loose((3.6, -2.8, .04))


@spot("Fire crew's last line")
def fire_line(m):
    for i in range(14):
        m.splat((-9+i*1.4, 3.+rnd.uniform(-.8, .8), .01+i*.001), X, Y, rnd.uniform(1.4, 2.2), 'ash' if i % 2 else 'earthb', 'paint', 19, i, jag=.4)
    c.ruts(m, -8, 5, -1.6)
    with m.at((-.6, -1.4, 0), 3):
        c.lorry(m, 'tank', 'red', gone=((1, 0),), open_=True)
        for s in (-1, 1):
            m.block('Machinery', (-3.2, s*1.05-.12, .9), (.6, s*1.05+.12, 1.5), 'red', 'worn', .03)
            for i in range(4):
                m.pan((-2.7+i*.95, s*1.18, 1.2), X*(-s), Z, .85, .5, 'cream2' if i % 2 else 'red', 'worn', .02, .02)
        m.holds('cabinet', (-1.75, -1.25, 1.2)), m.holds('toolbox', (.15, -1.25, 1.2))
    pts = [V((-3.6, -.2, .06))]
    for i in range(22):
        pts.append(pts[-1]+V((.42, .24+.5*sin(i*.9), 0)))
    m.pipe(pts, .055, 'canvas', 'soft', 7), m.pipe([(1.6, -.2, .9), (2.6, 1.2, .07), (4.8, 2., .07), (5.6, 3.4, .07)], .055, 'red', 'soft', 7)
    for i in range(6):                                                            # tools stuck in the line, helmets on them
        x, y = -5+i*1.9, 3.2+rnd.uniform(-.6, .6)
        m.bar((x, y, -.1), (x+rnd.uniform(-.15, .15), y, 1.4), .05, .05, 'timber', 'wood'), m.box((x-.16, y-.03, -.05), (x+.16, y+.03, .2), 'iron', 'metal', .01)
        if i % 2 == 0:
            m.lathe((x, y, 1.36), [(0, .21), (.02, .16), (.12, .15), (.19, .08), (.21, 0)], 'yellow', 'worn', 14)
    c.thing(m, 4.6, -3., 18, tint='red'), c.thing(m, -5.4, -.4, 70), c.canister(m, 3.8, -.4), m.loose((2.8, 2.2, .05)), m.loose((-2.8, 1.6, .05)), b.lamp(m, 5.4, .6, 120, 2.)


@spot('Fuel tanker in the ditch')
def tanker(m):
    c.trodden(m, 0, 0, 5.4, 'ash', 14)
    with m.at((-.4, 1., .5), -14, 0, 42):
        c.lorry(m, 'tank', 'teal', gone=((2, 1),))
    for i in range(6):
        m.splat((-2.4+i*.8, -1.6-rnd.random()*1.6, .03+i*.002), X, Y, rnd.uniform(.6, 1.2), 'ink', 'water', 17, i, jag=.3)
    c.rocks(m, 1.6, 1.8, 12, 3.4, .45)
    for x in (-3.4, .2, 3.6):                                                     # somebody was filling cans
        c.canister(m, x, -3.6, 0, pick('red', 'olive', 'orange')), c.canister(m, x+.4, -3.5, 0, 'olive')
    m.pipe([(-1.4, -.6, .6), (-1.2, -1.8, .08), (-2.6, -3.2, .08), (-3.3, -3.4, .4)], .04, 'rubber', 'soft', 7)
    c.thing(m, 2.2, -3.4, 14), c.thing(m, 5., -1.2, 60, tint='steel'), m.loose((-4.4, -2.6, .04)), m.loose((1., -4.4, .04))
    for x in (-5.2, 5.6):
        m.lathe((x, -4.6, 0), [(0, .24, 'kick'), (.05, .22, 'kick'), (.06, .15), (.3, .10, 'cream'), (.42, .075, 'cream'), (.43, .07), (.65, .02), (.66, 0)], 'orange', 'worn', 12)


@spot('Beam mast hut')
def beam_mast(m):
    c.trodden(m, 0, -1., 4.)
    c.mast(m, 3.4, 2.4, 15., 1.7, 'tin', True)
    for i in range(3):                                                            # beam drums up the mast
        m.lathe((3.4, 1.7-.1*i, 7.+i*2.4), [(0, .75), (.4, .75), (.42, .68, 'cream2'), (.42, 0, 'cream2')], 'bone', 'worn', 20, -Y)
    with m.at((-2., .8, 0)):
        c.hut(m, 4.6, 3.4, 2.4, .9, .2, 'block', ('slate', 'tin'), 'bone', 1.2, ((1.3,), (1.7,)), door_tint='orange')
        for i in range(3):
            m.block('Machinery', (-2.1+i*.72, .95, .2), (-1.44+i*.72, 1.5, 2.1), 'plumb', 'worn', .03), m.pan((-1.77+i*.72, .94, 1.15), X, Z, .56, 1.6, ('teal', 'steel', 'steel')[i], 'worn', .02, .03)
            for k in range(3):
                m.box((-2.0+i*.72, .90, 1.5+k*.12), (-1.6+i*.72, .93, 1.56+k*.12), pick('amber', 'mint', 'char'), 'worn', .004)
        m.holds('cabinet', (-1.77, .93, 1.1)), c.table(m, 1.2, 1.1, 0, 1.2, .2, False), m.loose((1.2, 1., .98)), m.light((0, 0, 2.2), 'service', 6.)
    m.pipe([(-.4, 2.2, 2.), (1.4, 2.8, 2.6), (3.2, 2.6, 3.)], .05, 'rubber', 'soft', 6)
    c.fence(m, [(-6., -3.6), (-6., 4.8), (6., 4.8), (6., -3.6), (1.6, -3.6)], 'mesh', 2., (4, 11)), c.thing(m, .9, .4, 90), h.drum(m, 5., -1.6, .7, .7, 'copper', 40), m.loose((-3.8, -2.4, .04)), c.cans(m, -2, -2.4, 5, 1.4)


@spot("Hunters' cabin")
def cabin(m):
    c.trodden(m, .8, -3.6, 3.4)
    with m.at((0, 1.2, 0)):
        c.hut(m, 6.4, 4.8, 2.4, 1.6, .35, 'log', ('timberb', 'shingle'), None, 1.6, ((1.5,), (2.4,), (3.2,), (2.4,)), 1.7, 'forest', 80, .05)
        c.bunk(m, -2.0, 1.75, .35, 0, True, 'cloth3'), c.stove(m, 2.5, 1.6, .35, 5.), c.table(m, .3, .6, 0, 1.4, .35), c.footlocker(m, -2.1, .6, .35, 0, 'forest')
        c.shelf(m, -3.0, -1.2, .35, 1.6, 1.8, 90)
        m.loose((.3, .6, 1.14)), m.light((0, 0, 2.7), 'warm', 7.)
        for s in (-1, 1):                                                         # antlers over the door
            m.pipe([(1.6+s*.08, -2.5, 2.62), (1.6+s*.34, -2.62, 2.8), (1.6+s*.42, -2.6, 3.05)], .025, 'cream2', 'worn', 6), m.pipe([(1.6+s*.3, -2.6, 2.77), (1.6+s*.5, -2.7, 2.86)], .02, 'cream2', 'worn', 6)
    c.timber(m, -5.2, 1., 90, 2.6, 4, .13), m.tube((-3.6, -3.4, 0), (-3.6, -3.4, .55), .34, 'timberb', 'wood', 12), m.solid('Machinery', (-3.9, -3.7, 0), (-3.3, -3.1, .55)), m.bar((-3.6, -3.4, .5), (-3.2, -3.7, 1.2), .04, .05, 'timber', 'wood')
    c.fire(m, 2.6, -5.), m.loose((-4.2, -2.4, .04)), c.cans(m, 2.6, -4.6, 5, 1.6)


@spot('Deer fence gate')
def deer_gate(m):
    c.trodden(m, 0, 0, 4.4)
    c.fence(m, [(-11., .6), (-2.2, .2)], 'mesh', 2.3, (2,)), c.fence(m, [(2.2, .2), (11., .8)], 'mesh', 2.3)
    for s in (-1, 1):
        m.block('Rib', (s*2.2-.14, .06, 0), (s*2.2+.14, .34, 2.7), 'timberb', 'wood', .02)
        with m.at((s*2.05, .2, .1), 90-s*(90-(70 if s > 0 else 20))):
            m.solid('Rail', (0, -.05, 0), (1.95, .05, 2.2))
            for a, d in (((0, 0, .05), (1.95, 0, .05)), ((0, 0, 1.1), (1.95, 0, 1.1)), ((0, 0, 2.2), (1.95, 0, 2.2)), ((.04, 0, 0), (.04, 0, 2.2)), ((1.92, 0, 0), (1.92, 0, 2.2)), ((0, 0, .05), (1.95, 0, 1.1))):
                m.bar(a, d, .10, .07, 'timberc', 'wood')
            for i in range(1, 9):
                m.bar((i*.21, 0, 0), (i*.21, 0, 2.2), .01, .01, 'steel', 'metal', ends=False)
    c.board(m, -3.9, -.9, 'q_hike', 1.6, .48, 1.5, -8)
    m.block('Machinery', (3.2, -1.9, 0), (4.6, -1.1, .9), 'timber', 'wood', .02), m.box((3.1, -2.0, .9), (4.7, -1.0, .98), 'moss', 'wood', .02), m.holds('case', (3.9, -1.9, .5))       # the ranger's feed box
    with m.at((-4.4, 2.8, 0), 20):                                                # a trough
        m.block('Machinery', (-1.2, -.35, .3), (1.2, .35, .65), 'timberb', 'wood', .03), m.box((-1.1, -.26, .62), (1.1, .26, .67), 'yellow', 'soft', .02)
    c.thing(m, 1., -2.6, 20), m.loose((-1.2, 2.2, .04)), m.loose((4., 2.4, .04)), c.timber(m, 5.8, 3.2, 12, 3., 3, .14)


@spot('Bus stop with luggage')
def bus_stop(m):
    m.block('Deck', (-6., -3.4, -.1), (6., .6, .14), 'concrete', 'worn', .03)
    with m.at((-.8, -.6, .14)):
        for x in (-2.3, 2.3):
            m.block('Rib', (x-.07, -1., 0), (x+.07, -.86, 2.4), 'orange', 'metal', .02), m.block('Rib', (x-.07, .86, 0), (x+.07, 1., 2.2), 'orange', 'metal', .02)
        m.solid('Hull', (-2.7, -1.3, 2.35), (2.7, 1.2, 2.5)), m.box((-2.7, -1.3, 2.38), (2.7, 1.2, 2.5), 'bone', 'worn', .04), m.box((-2.7, -1.34, 2.3), (2.7, -1.26, 2.54), 'orange', 'worn', .02)
        for i in range(3):
            x0 = -2.25+i*1.5
            if i != 1:
                m.solid('Mullion', (x0, .9, .3), (x0+1.5, .96, 2.1))
                for o in (Y, -Y):
                    m.face([(x0+.05, .93, .3), (x0+1.45, .93, .3), (x0+1.45, .93, 2.1), (x0+.05, .93, 2.1)], o, 'glass', (1., 1., 1.))
            m.bar((x0, .93, .28), (x0+1.5, .93, .28), .05, .06, 'plumb', 'metal')
        h.sofa(m, -.4, .5, 2.6, 0, 'seat')
        m.print('map', (1.7, .88, 1.3), X, Z, .8)
    m.bar((3.4, -1.6, .1), (3.4, -1.6, 2.9), .08, .08, 'steel', 'metal'), m.solid('Rib', (3.34, -1.66, 0), (3.46, -1.54, 2.9)), m.print('q_bus', (3.4, -1.66, 2.5), X, Z, 1.3), m.box((2.72, -1.64, 2.28), (4.08, -1.6, 2.72), 'plumb', 'worn', .01)
    for i, (x, y) in enumerate(((-3.8, -1.8), (-3., -2.4), (-2.2, -1.9), (1.2, -2.5), (2., -2.), (4.6, -2.4), (-4.6, -.4))):
        with m.at((0, 0, .14)):
            c.trunk(m, x, y, rnd.uniform(0, 180), i in (2, 4))
    c.trodden(m, 0, 3.6, 2.6), c.pole(m, -6.4, 1.6, 6.5), c.canister(m, 2.4, -.2, .14, 'teal')


@spot('Pinewatch chapel')
def chapel(m):
    c.trodden(m, 0, -5., 2.8)
    with m.at((0, 1., 0), 90):                                                     # its door is in the gable: the hut turned
        x0, x1, y0, y1, z, hi = -3.6, 3.6, -2.4, 2.4, .3, 2.9
        c.floor(m, x0, x1, y0, y1, z), m.box((x0-.1, y0-.1, -.3), (x1+.1, y1+.1, z-.04), 'stoneb', 'worn', .04)
        g = lambda s: z+hi+2.3*(1-abs(s/4.8*2-1))
        c.wall(m, (x0, y0), (x1, y0), (z, z+hi), [(1.3, 2.1, 1.2, 2.7), (5.1, 5.9, 1.2, 2.7)], 'stone'), c.wall(m, (x1, y1), (x0, y1), (z, z+hi), [(1.3, 2.1, 1.2, 2.7), (5.1, 5.9, 1.2, 2.7)], 'stone')
        c.wall(m, (x1, y0), (x1, y1), (z, z+hi), [(2.0, 2.8, 1.4, 2.8)], 'stone', gable=g), c.wall(m, (x0, y1), (x0, y0), (z, z+hi), [(1.8, 3.0, z-.01, 2.5)], 'stone', gable=g)
        for a, e, xs in (((x0, y0), (x1, y0), (1.7, 5.5)), ((x1, y1), (x0, y1), (1.7, 5.5))):
            for x in xs:
                c.window(m, a, e, x, 1.2, 2.7, .8, 'timberb')
        c.window(m, (x1, y0), (x1, y1), 2.4, 1.4, 2.8, .8, 'timberb'), c.door(m, (x0, y1), (x0, y0), 2.4, 1.2, 2.15, 'red', 95, z=z), c.gable_roof(m, x0, x1, y0, y1, z+hi, 2.3, 'slate', 'shingle', .35, .05)
        with m.at((0, 0, z)):
            for i in range(4):
                for s in (-1, 1):
                    x, y = -2.+i*1.1, s*1.35
                    m.block('Machinery', (x-.2, y-.75, .38), (x+.2, y+.75, .44), 'timberc', 'wood', .01), m.block('Machinery', (x-.24, y-.75, 0), (x-.18, y+.75, .95), 'timberc', 'wood', .01)
            m.block('Machinery', (2.5, -.8, 0), (3.1, .8, 1.), 'stonec', 'worn', .04), m.box((2.45, -.85, 1.), (3.15, .85, 1.08), 'cream2', 'soft', .02), m.loose((2.8, 0, 1.1))
            for i in range(7):                                                    # candles for the ship
                m.lathe((2.6+.08*(i % 2), -.7+i*.2, 1.08), [(0, .03), (.10+.02*(i % 3), .03), (.13, 0)], 'cream2', 'soft', 8), m.ball((2.6+.08*(i % 2), -.7+i*.2, 1.25), .02, (1., .7, .3), 'glow', 6)
            m.light((2.6, 0, 1.6), 'fire', 6.), c.footlocker(m, 2.9, 1.7, 0, -90, 'timberb')
        m.block('Hull', (x0+.1, -.7, z+hi+1.4), (x0+1.5, .7, z+hi+3.6), 'bone', 'wood', .03)       # the bell cote
        for s in (-1, 1):
            c.slope(m, (x0-.1, s*1., z+hi+3.55), (x0+1.7, s*1., z+hi+3.55), (x0+1.7, 0, z+hi+5.), (x0-.1, 0, z+hi+5.), 'slate', 'shingle')
        m.lathe((x0+.02, 0, z+hi+2.2), [(0, .32), (.03, .30), (.03, .24, 'black')], 'brass', 'metal', 16, -X)
    c.fence(m, [(-4.6, -4.4), (-4.6, 5.6), (4.6, 5.6), (4.6, -4.4), (1.2, -4.4)], 'rail', .95, (3, 9, 10))
    for i, (x, y) in enumerate(((3.6, 3.8), (3.6, 1.8), (3.6, -.6), (-3.7, 3.4), (-3.7, .8), (-3.7, -1.4))):
        m.block('Machinery', (x-.3, y-.06, 0), (x+.3, y+.08, rnd.uniform(.6, .95)), 'stoneb', 'worn', .05), m.splat((x, y-.7, .02), X, Y, .6, 'earthb', 'paint', 13, i, stretch=1.4)
    m.loose((-2.4, -3.4, .04))


@spot('Allotments and sheds')
def allotments(m):
    c.trodden(m, 0, 0, 5., 'earth', 10)
    for i in range(6):
        x, y = -3.9+(i % 3)*3.0, -3.4+(i//3)*2.7
        m.solid('Machinery', (x-1.15, y-.95, 0), (x+1.15, y+.95, .32))
        for lo, hi in (((x-1.2, y-1., 0), (x+1.2, y-.92, .32)), ((x-1.2, y+.92, 0), (x+1.2, y+1., .32)), ((x-1.2, y-1., 0), (x-1.12, y+1., .32)), ((x+1.12, y-1., 0), (x+1.2, y+1., .32))):
            m.box(lo, hi, pick(*c.WOODS), 'wood', .01)
        m.box((x-1.12, y-.92, .1), (x+1.12, y+.92, .28), 'earthb', 'soft', .02)
        for j in range(3):
            for k in range(6):
                px, py = x-.95+k*.38, y-.6+j*.6
                if i % 3 == 0:                                                    # cabbages
                    m.lathe((px, py, .27), [(0, .05), (.03, .15), (.10, .17), (.16, .09), (.18, 0)], pick('mint', 'moss', 'olive'), 'soft', 8)
                elif i % 3 == 1:                                                  # beans on canes
                    m.bar((px, py, .25), (px+rnd.uniform(-.1, .1), y, 1.7), .025, .025, 'timberc', 'wood', ends=False), m.ball((px, py*.7+y*.3, .8), .13, 'moss', 'soft', 6)
                else:
                    m.lathe((px, py, .27), [(0, .02), (.2, .09), (.32, 0)], 'moss', 'soft', 6), m.ball((px+.05, py-.06, .33), .055, pick('coral', 'orange'), 'soft', 6)
    for x, a, t in ((-3.4, 4, 'teal'), (.4, -3, 'mint'), (3.9, 6, 'red')):
        with m.at((x, 3.6, 0), a):
            c.hut(m, 2.6, 2.2, 2.1, .55, .12, 'board', ('tinr', 'tin'), t, .6, ((.7,),), door_tint='bone', ajar=100, bare=.06), c.footlocker(m, -.6, .7, .12, 0, pick('orange', 'olive'), 'toolbox') if x != .4 else c.shelf(m, 0, .94, .12, 1.6, 1.5)
    m.lathe((4.6, -3.6, 0), [(0, .5), (.9, .52), (.92, .44), (.8, .42, 'ink', 'water'), (.8, 0, 'ink', 'water')], 'tinr', 'worn', 16), m.solid('Machinery', (4.2, -4., 0), (5., -3.2, .9))
    m.loose((-2.4, -2., .04)), m.loose((3.8, -.4, .04))
    m.bar((4.2, .6, 0), (4.2, .6, 1.9), .06, .06, 'timber', 'wood'), m.bar((3.6, .6, 1.5), (4.8, .6, 1.5), .05, .05, 'timber', 'wood'), m.box((3.9, .5, .8), (4.5, .72, 1.55), 'cloth1', 'soft', .06), m.ball((4.2, .6, 1.85), .17, 'card', 'soft', 9)


@spot('Water tower')
def water_tower(m):
    c.trodden(m, 0, 0, 3.8)
    hi = 8.4
    for i in range(6):
        a, e = i*pi/3+.5, (i+1)*pi/3+.5
        p = lambda a, r, z: V((cos(a)*r, sin(a)*r, z))
        m.bar(p(a, 2.5, -.2), p(a, 1.9, hi), .22, .22, 'timberb', 'wood', r=.02), m.solid('Rib', p(a, 2.4, 0)-V((.15, .15, 0)), p(a, 2.4, 0)+V((.15, .15, 3.)))
        for j in range(3):
            r0, r1 = 2.5-.2*j, 2.3-.2*j
            m.bar(p(a, r0, j*2.8), p(e, r1, (j+1)*2.8), .10, .06, 'timber', 'wood'), m.bar(p(a, r1, (j+1)*2.8), p(e, r1, (j+1)*2.8), .14, .12, 'timber', 'wood')
    m.solid('Deck', (-2.6, -2.6, hi-.05), (2.6, 2.6, hi+.12))
    m.lathe((0, 0, hi), [(0, 0), (0, 2.75), (.12, 2.75), (.12, 0)], 'timberc', 'wood', 18), m.solid('Machinery', (-1.7, -1.7, hi), (1.7, 1.7, hi+3.))
    for i in range(26):
        a, e = i*2*pi/26, (i+1)*2*pi/26-.012
        m.face([(cos(q)*2., sin(q)*2., z) for q, z in ((a, hi+.12), (e, hi+.12), (e, hi+3.), (a, hi+3.))], (cos((a+e)/2), sin((a+e)/2), 0), 'wood', pick(*c.WOODS), Z, k=rnd.uniform(.85, 1.05))
    for z in (.5, 1.4, 2.4):
        m.lathe((0, 0, hi+z), [(-.05, 1.99), (-.05, 2.05), (.05, 2.05), (.05, 1.99)], 'iron', 'metal', 26)
    m.lathe((0, 0, hi+3.), [(0, 2.25), (.06, 2.25), (1.1, .3), (1.25, .12), (1.4, 0)], 'tinr', 'worn', 18)
    m.tube((0, 0, 0), (0, 0, hi), .14, 'steel', 'metal', 10), m.solid('Rib', (-.15, -.15, 0), (.15, .15, hi))
    for s in (-1, 1):                                                             # the ladder, and its rail
        m.bar((s*.26, -2.9, 0), (s*.26, -2.72, hi+1.), .05, .05, 'steel', 'metal')
    for i in range(30):
        m.bar((-.26, -2.9+.18*i/30, .25+i*.29), (.26, -2.9+.18*i/30, .25+i*.29), .03, .03, 'steel', 'metal')
    c.thing(m, 1.2, -.6, -20), c.thing(m, -1.4, .6, 40), m.loose((2.2, 2.4, .04)), c.thing(m, -3.6, -1.6, 30, tint='olive')
    m.splat((.6, .4, .03), X, Y, 1.3, 'ink', 'water', 19, 2, jag=.3)


@spot('Quarry weighbridge')
def weighbridge(m):
    weigh(m, 'tip', 'amber')


@spot('Weigh station')
def weigh_station(m):
    weigh(m, 'flat', 'forest')


def weigh(m, bed, tint):
    c.trodden(m, 0, -2.6, 4., 'earthb')
    m.block('Deck', (-5.4, -4.2, -.2), (5.4, -1., .22), 'plumb', 'metal', .02)
    for i in range(18):
        m.box((-5.3+i*.59, -4.1, .22), (-4.76+i*.59, -1.1, .235), pick('steel', 'tin', 'tin'), 'worn', 0.)
    for s in (-1, 1):
        m.solid('Stair', (min(s*5.4, s*6.6), -4.2, -.1), (max(s*5.4, s*6.6), -1., .22), 'NegX' if s > 0 else 'PosX', .2)
        q = [V((s*5.4, -4.2, .22)), V((s*5.4, -1., .22)), V((s*6.7, -1., .0)), V((s*6.7, -4.2, .0))]
        m.face(q, Z, 'worn', 'concrete')
    with m.at((-.4, -2.6, .24)):
        c.lorry(m, bed, tint, gone=((0, 0),) if bed == 'flat' else (), open_=True)
        if bed == 'tip':
            c.rocks(m, -1.1, 0, 0, 1.), [m.box((-3.2+k*.62, -.8+.5*(k % 3), .9), (-2.4+k*.62, .1+.4*(k % 3), 1.5), pick('stonea', 'stonec', 'stoneb'), 'worn', .2) for k in range(7)]
        else:
            with m.at((-1.1, 0, .9)):
                c.timber(m, 0, 0, 0, 4.2, 3, .2, 'brown')
    with m.at((1.6, 2., 0)):
        c.hut(m, 3.6, 2.8, 2.3, .5, .3, 'board', ('tin', 'tin'), 'cream2', 1., ((.9,), (1.4,)), door_tint='teal')
        with m.at((-.9, -.9, .3), 180):
            h.desk(m, 0, 0, 0)
        c.footlocker(m, .4, 1., .3), m.light((0, 0, 2.3), 'service', 5.), m.loose((1.1, .8, .33))
    c.board(m, -2.4, .6, 'q_weigh', 2., .6, 1.8), c.thing(m, -3.8, 1.4, 20), m.loose((-4.6, .4, .04)), c.canister(m, 4.6, .4)
    m.lathe((-1.0, .6, 0), [(0, .2), (1.2, .16), (1.25, .34)], 'plumb', 'worn', 14), m.lathe((-1.0, .52, 1.6), [(0, .36), (.08, .36), (.10, .32, 'cream2'), (.10, 0, 'cream2')], 'plumb', 'worn', 20, -Y), m.bar((-1., .40, 1.6), (-.84, .40, 1.82), .02, .02, 'red', 'worn')


@spot('Explosives store')
def explosives(m):
    c.trodden(m, 0, -4., 3.2)
    with m.at((0, 1.4, 0)):                                                        # stone, earth over it, two doors
        for a, e, hs in (((-3., -2.2), (3., -2.2), [(2.3, 3.7, -.01, 2.2)]), ((3., -2.2), (3., 2.4), ()), ((3., 2.4), (-3., 2.4), ()), ((-3., 2.4), (-3., -2.2), ())):
            c.wall(m, a, e, (0, 2.7), hs, 'stone', None, .5, None)
        m.solid('Hull', (-3.4, -2.6, 2.7), (3.4, 2.8, 3.1)), m.solid('Deck', (-3., -2.2, -.2), (3., 2.4, .02)), m.box((-3., -2.2, 0), (3., 2.4, .02), 'concrete', 'worn', 0.), m.box((-3.3, -2.5, 2.7), (3.3, 2.7, 3.), 'concreteb', 'worn', .04)
        n = 9
        for i in range(n):                                                        # the bank round it
            x0, x1 = -4.6+i*9.2/n, -4.6+(i+1)*9.2/n
            f = lambda x, y: 3.3-max(0, abs(x)-2.8)*1.7-max(0, y-1.6)*1.1+.15*nz(x*.5, y*.5, 3)
            for j in range(6):
                y0, y1 = -2.45+j*1.15, -2.45+(j+1)*1.15
                q = [V((x, y, max(-.1, f(x, y)))) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]
                m.face(q, Z, 'soft', pick('moss', 'moss', 'olive', 'earth'), k=rnd.uniform(.85, 1.02))
        for s in (-1, 1):
            m.solid('Machinery', (min(s*3., s*4.2), -2.3, 0), (max(s*3., s*4.2), 2.6, 1.6))
            m.face([(s*3., -2.45, 3.0), (s*2.9, -2.45, 0), (s*4.6, -2.45, -.1)], -Y, 'soft', 'earth')
            with m.at((s*.7, -2.3, 0), 90-s*90+s*(-75 if s > 0 else 105)):
                m.block('Bulkhead', (0, -.06, .03), (.68, .02, 2.15), 'red', 'worn', .02), m.box((.1, -.08, .9), (.58, -.05, 1.3), 'amber', 'worn', .01)
        m.print('q_blast', (0, -2.26, 2.46), X, Z, 1.5)
        for i in range(5):
            c.thing(m, -2.2+(i % 3)*1.1, 1.6-(i//3)*1.2, rnd.uniform(-8, 8), .9, .6, .5, pick('timber', 'olive', 'timberc'))
        c.footlocker(m, 1.9, 1., 0, -90, 'red'), m.loose((.6, .4, .04)), m.loose((1.2, -.6, .04)), m.light((0, 0, 2.3), 'alarm', 6.)
    c.fence(m, [(-5.8, -3.4), (-5.8, 6.), (5.8, 6.), (5.8, -3.4)], 'wire', 1.6, (4, 10)), m.loose((-2.6, -4.2, .04))


@spot('Flooded pit')
def flooded(m):
    for i in range(3):
        m.splat((rnd.uniform(-.6, .6), rnd.uniform(-.6, .6), .02+i*.004), X, Y, 5.2-i*.9, ('earthb', 'stoneb', 'ink')[i], 'paint' if i < 2 else 'water', 27, i*3, stretch=.8, jag=.18)
    c.rocks(m, 0, 4.4, 16, 3.2, .6), c.rocks(m, -5., 0, 9, 1.8, .55)
    with m.at((1.4, .6, .0), 24, -14, 6):                                          # a digger gone in to its roof
        digger(m, 'amber', -20)
    c.floor(m, -1.1, .1, -6., -1.6, .34, way='y')
    with m.at((-2.2, -2.2, .02), 34):                                              # a raft of planks and drums
        c.floor(m, -1.1, 1.1, -.8, .8, .34, posts=False)
        for s in (-1, 1):
            m.tube((-1., s*.5, .12), (1., s*.5, .12), .2, pick('teal', 'rust', 'orange'), 'worn', 12)
        c.footlocker(m, .2, .1, .34, 10, 'teal')
    c.thing(m, 4.8, -3.2, -40), c.thing(m, 3.4, -4.2, 12, tint='orange'), m.loose((-.5, -2.2, .37)), m.loose((2.2, -3.8, .04)), c.canister(m, .5, -5.2)


def digger(m, tint='amber', turn=0., reach=1.):
    """A tracked digger, its arm toward +x."""
    for s in (-1, 1):
        y = s*1.05
        c.extrude(m, [(-1.7, .35), (-1.35, .0), (1.35, 0), (1.7, .35), (1.4, .78), (-1.4, .78)], y-.27, y+.27, 'kick', 'worn', .05), m.solid('Machinery', (-1.7, y-.27, 0), (1.7, y+.27, .78))
        for i in range(5):
            m.lathe((-1.1+i*.55, y+s*.27, .30), [(0, .2), (.04, .18), (.05, 0)], 'plumb', 'metal', 12, Y*s)
        for i in range(12):
            m.box((-1.4+i*.24, y-.30, .77), (-1.24+i*.24, y+.30, .82), 'char', 'worn', .01)
    m.box((-1., -.8, .4), (1., .8, .85), 'plumb', 'worn', .03)
    with m.at((0, 0, .9), turn):
        m.lathe((0, 0, -.1), [(0, .8), (.12, .8)], 'char', 'metal', 18)
        c.extrude(m, [(-2., .1), (1.1, .1), (1.1, .45), (-.4, .5), (-.5, 1.35), (-1.7, 1.35), (-2.05, 1.)], -1.15, 1.15, tint, 'worn', .08), m.solid('Machinery', (-2., -1.15, 0), (1.1, 1.15, 1.35))
        c.extrude(m, [(-.4, .45), (1.05, .45), (1.05, 1.1), (.75, 2.1), (-.4, 2.1)], .15, 1.1, tint, 'worn', .04), m.solid('Machinery', (-.4, .15, .45), (1., 1.1, 2.1))
        n = V((.96, 0, .28)).normalized()
        m.face([V(p)+n*.02 for p in ((1.03, .24, 1.12), (1.03, 1.01, 1.12), (.76, 1.01, 2.0), (.76, .24, 2.0))], n, 'water', (.06, .09, .12), Y)
        for y, o in ((1.112, Y), (.138, -Y)):
            m.face([(-.3, y, 1.05), (.98, y, 1.05), (.70, y, 2.0), (-.3, y, 2.0)], o, 'water', (.06, .09, .12), X)
        for i in range(6):
            m.box((-2.08, -.9+i*.3, .4), (-2.03, -.7+i*.3, .95), 'kick', 'worn', .01)
        e, k, t = V((3.1, -.35, 2.9)), V((4.6*reach, -.35, 1.2)), V((4.3*reach, -.35, .1))
        m.bar((.7, -.35, .6), (2.0, -.35, 2.5), .34, .40, tint, 'worn', r=.04), m.bar((2.0, -.35, 2.5), e, .32, .38, tint, 'worn', r=.04), m.bar(e, k, .26, .32, tint, 'worn', r=.04)
        m.tube((1.1, -.35, .5), (1.75, -.35, 1.7), .09, 'chrome', 'metal', 10), m.tube((2.2, -.35, 2.85), (3.3, -.35, 3.1), .08, 'chrome', 'metal', 10)
        m.solid_in('Machinery', (-.9, -.2, -.2), (.9, .2, .2), (1.6, -.35, 1.7), (e-V((.7, -.35, .6))).normalized(), Y)
        with m.at(k):                                                             # the bucket
            c.extrude(m, [(-.1, .1), (-.55, -.4), (-.4, -.95), (.15, -1.05), (.05, -.4), (.2, .1)], -.45, .45, 'char', 'worn', .03), m.solid('Machinery', (-.5, -.45, -1.05), (.2, .45, .1))
            for i in range(4):
                m.bar((.1, -.36+i*.24, -1.0), (.38, -.36+i*.24, -1.06), .09, .05, 'steel', 'metal')


@spot('Spoil heap digger')
def spoil(m):
    c.trodden(m, 0, -2, 4.6, 'earthb')
    n = 26
    for r0, r1, z0, z1, t in ((4.6, 3.4, -.1, 1.0, 'earth'), (3.4, 2.1, 1.0, 2.0, 'earthb'), (2.1, .8, 2.0, 2.7, 'earth'), (.8, 0, 2.7, 2.8, 'stoneb')):
        for i in range(n):
            a, e = i*2*pi/n, (i+1)*2*pi/n
            f = lambda a, r, z: V((-1.8+cos(a)*r*(1+.12*sin(3*a)), 2.6+sin(a)*r*.75, z*(1+.1*sin(5*a))))
            m.face([f(a, r0, z0), f(e, r0, z0), f(e, r1, z1), f(a, r1, z1)], Z, 'soft', t if rnd.random() < .7 else pick('stonea', 'stoneb', 'earthb'), k=rnd.uniform(.82, 1.04))
        m.solid('Machinery', (-1.8-r1*.8-.3, 2.6-r1*.6-.2, 0), (-1.8+r1*.8+.3, 2.6+r1*.6+.2, z1*.92))
    c.rocks(m, -1.8, 2.2, 16, 4.4, .5)
    with m.at((2.6, -2., 0), 152):
        digger(m, 'amber', 6, .9)
    c.thing(m, 5.4, 1.8, -70), c.thing(m, -3.8, -3., 20, tint='amber'), c.canister(m, 4.6, -4.), c.canister(m, 5., -3.8, 0, 'olive'), c.thing(m, 5.2, -.4, 70), m.loose((-1.2, -3.2, .04)), m.loose((-5., -.8, .04))


@spot('Pylon on its side')
def pylon(m):
    c.trodden(m, 0, 0, 4.6)
    with m.at((-9.5, 1.2, 1.5), 0, 0, 0):
        n, l = 13, 19.
        at = lambda i, k: V((l*i/n, *[(s*(1.5-1.1*i/n)) for s in ((-1, -1), (1, -1), (1, 1), (-1, 1))[k]]))
        for k in range(4):
            m.bar(at(0, k), at(n, k), .14, .14, 'tin', 'metal')
            for i in range(n):
                m.bar(at(i, k), at(i+1, (k+1) % 4), .06, .06, 'tin', 'metal', ends=False), m.bar(at(i, (k+1) % 4), at(i+1, k), .06, .06, 'tin', 'metal', ends=False), m.bar(at(i+1, k), at(i+1, (k+1) % 4), .06, .06, 'tin', 'metal', ends=False)
        for i in range(5):
            r = 1.5-1.1*(i+.5)/5
            for s in (-1, 1):                                                     # you can walk through the lattice's foot, not its sides
                m.solid('Rail', (l*i/5, s*r-.08, -1.5), (l*(i+1)/5, s*r+.08, r))
        for x, w_ in ((13.5, 3.4), (16.8, 2.6)):
            for s in (-1, 1):
                m.bar((x-.5, 0, .3), (x, s*w_, -.6), .10, .10, 'tin', 'metal'), m.bar((x+.5, 0, .3), (x, s*w_, -.6), .10, .10, 'tin', 'metal')
                for j in range(6):
                    m.lathe((x, s*w_, -.7-j*.12), [(0, .04), (.02, .12), (.05, .12), (.07, .04)], 'glassb' if 'glassb' in C else 'teal', 'worn', 10)
    for i in range(3):
        m.pipe([(4., 4.6-i*4., .4), (6., 4.8-i*4.2, .06), (9., 5.6-i*4.6, .05), (11., 5.2-i*4.6, .05)], .03, 'steel', 'metal', 6)
    c.tarp(m, ((-5.6, -.4, 2.6), (-2.6, -.4, 2.5), (-2.4, -3.2, 1.4), (-5.8, -3.2, 1.4)), 'orange', .2)
    for x in (-5.8, -2.4):
        m.bar((x, -3.2, 0), (x, -3.2, 1.4), .06, .06, 'timberb', 'wood')
    c.thing(m, -4.6, -1.6, 4), c.thing(m, .4, -1.6, 10), h.drum(m, 3., -2.6, .9, .9, 'steel', 20), c.thing(m, 1.8, 3.6, -20, tint='amber'), m.loose((-3.4, -2., .04)), m.loose((-7., 1.2, .05)), c.fire(m, -.8, -4.4)


@spot("Hikers' shelter")
def hikers(m):
    c.trodden(m, 0, -2.4, 3.6)
    with m.at((0, 1.6, 0)):
        c.floor(m, -2.6, 2.6, -1.6, 1.4, .3), c.steps(m, 0, -1.6, 1.8, .3)
        for a, e in (((2.6, -1.6), (2.6, 1.4)), ((2.6, 1.4), (-2.6, 1.4)), ((-2.6, 1.4), (-2.6, -1.6))):
            c.wall(m, a, e, (.3, 2.3), (), 'log', None, .16, None)
        c.shed_roof(m, -2.6, 2.6, -1.6, 1.4, 3., 2.3, 'moss', 'shingle', .4), m.box((-2.4, .3, .7), (2.4, 1.2, .78), 'timberc', 'wood', .01), m.solid('Machinery', (-2.4, .3, .3), (2.4, 1.2, .78))
        for i, x in enumerate((-1.6, .1)):
            m.box((x-.8, .4, .78), (x+.8, 1.1, .92), pick('cloth1', 'orange', 'cloth2'), 'soft', .06)
        c.footlocker(m, 1.9, .75, .78, 0, 'forest'), m.loose((1.0, .9, .82)), m.print('map', (-1.6, 1.38, 1.7), X, Z, 1.2), m.light((0, 0, 2.2), 'warm', 5.)
    c.fire(m, 0, -3.), c.board(m, -4., -2.6, 'q_hike', 1.8, .54, 1.6, 14), c.timber(m, 4.4, 1.4, 90, 2.4, 3, .13), c.table(m, 3.6, -3., -30, 1.6), c.thing(m, -2.6, -.8, 50), c.cans(m, 0, -2.8, 7, 2.), m.loose((3.6, -3., .8))


@spot("Charcoal burners' camp")
def charcoal(m):
    c.trodden(m, 0, 0, 5., 'ash', 14)
    for x, y, r, s in ((-2.8, 1.8, 1.9, True), (2.6, 2.6, 1.5, False)):             # two clamps: one still smoking, one opened
        m.lathe((x, y, -.1), [(0, r*1.1, 'earthb'), (.5, r*1.02, 'earth'), (1.1, r*.82, 'earthb'), (1.6, r*.5, 'earth'), (1.85, r*.2, 'ash'), (1.88, 0, 'ash')], 'earth', 'soft', 17), m.solid('Machinery', (x-r*.8, y-r*.8, 0), (x+r*.8, y+r*.8, 1.2))
        for i in range(12):
            a = i*pi/6
            m.tube((x+cos(a)*r*1.05, y+sin(a)*r*1.05, 0), (x+cos(a)*r*.5, y+sin(a)*r*.5, 1.5), .07, 'ash' if not s else 'timberb', 'wood', 6)
        if s:
            m.ball((x, y, 1.72), .10, (1., .4, .1), 'glow', 7), m.light((x, y, 2.2), 'fire', 7.)
    for i in range(14):
        with m.at((2.4+rnd.gauss(0, .7), .2+rnd.gauss(0, .5), .07), rnd.uniform(0, 180)):
            m.tube((-.25, 0, 0), (.25, 0, 0), .06, 'ash', 'wood', 6)
    with m.at((-4.4, -2.4, 0), 24):                                                # a turf lean-to
        c.slope(m, (1.5, 1.3, .1), (-1.5, 1.3, .1), (-1.5, -.6, 1.9), (1.5, -.6, 1.9), 'moss', 'shingle')
        for s in (-1, 1):
            m.bar((s*1.4, -.6, 0), (s*1.4, -.6, 1.9), .11, .11, 'timberb', 'wood')
        m.box((-1.2, -.3, .05), (1., .5, .22), 'canvas', 'soft', .06), c.footlocker(m, .7, -1., 0, 0, 'olive'), m.solid('Machinery', (-1.2, -.3, 0), (1., .5, .22)), m.loose((-.6, 0, .25))
    for i in range(6):
        m.solid('Machinery', (3.5+i % 3*.6, -3.2+i//3*.6, 0), (4.0+i % 3*.6, -2.8+i//3*.6, .7)), m.lathe((3.75+i % 3*.6, -3.+i//3*.6, 0), [(0, .24), (.5, .27), (.68, .16), (.76, .2)], 'canvas', 'soft', 10)
    c.timber(m, 0, 5., 4, 3.4, 4, .12), c.thing(m, 5., .4, 60, tint='olive'), m.loose((1., -2.6, .04)), m.bar((-1., -.8, .05), (.6, -1.1, .09), .05, .04, 'timber', 'wood')


@spot('Mine mouth')
def mine(m):
    c.trodden(m, 0, -3.4, 3.6, 'earthb')
    for i in range(4):                                                             # timber sets going in
        y = -.6+i*1.5
        for s in (-1, 1):
            m.block('Rib', (s*1.35-.14, y-.14, 0), (s*1.35+.14, y+.14, 2.3), 'timberb', 'wood', .02)
        m.block('Hull', (-1.7, y-.16, 2.3), (1.7, y+.16, 2.62), 'timber', 'wood', .02)
    for s in (-1, 1):
        m.solid('Hull', (min(s*1.4, s*3.6), -.5, 0), (max(s*1.4, s*3.6), 5., 3.2))
        for i in range(14):
            y0 = -.4+rnd.random()*5.
            m.box((s*1.5-.12, y0, rnd.uniform(0, 1.9)), (s*1.5+.12, y0+rnd.uniform(.5, 1.), rnd.uniform(1.9, 2.4)), pick('stoneb', 'stonea', 'earth'), 'worn', .08)
        for i in range(16):
            with m.at((s*(1.9+rnd.random()*2.2), -.5+rnd.uniform(-.5, .5), rnd.uniform(0, 2.6)), rnd.uniform(0, 360)):
                q = rnd.uniform(.3, .75)
                m.box((-q, -q*.7, -q*.6), (q, q*.7, q*.6), pick('stonea', 'stoneb', 'stonec'), 'worn', q*.3)
    m.solid('Hull', (-3.6, -.5, 2.6), (3.6, 5., 3.6)), m.box((-1.4, -.4, 2.6), (1.4, 5., 2.7), 'earthb', 'soft', 0.), m.block('Hull', (-1.6, 5., 0), (1.6, 5.4, 3.), 'earthb', 'soft', .1), c.rocks(m, .3, 4.6, 9, .9, .5)
    f = lambda x, y: max(-.1, 3.9+.3*nz(x*.4, y*.4, 1)+.12*nz(x*1.6, y*1.6, 4)-max(0, abs(x)-3.)*1.5-max(0, y-3.6)*.9)
    bare = lambda x, y: nz(x*.7, y*.7, 9) > .38                                      # one hill: the grass runs on, worn through in places
    d = .3
    for i in range(36):
        for j in range(26):
            x0, y0 = -5.4+i*d, -.9+j*d
            q = [(x0, y0), (x0+d, y0), (x0+d, y0+d), (x0, y0+d)]
            if max(f(*e) for e in q) <= -.1:
                continue
            m.face([(x, y, f(x, y)) for x, y in q], Z, 'soft', 'earth' if bare(x0, y0) else 'moss', X, [(x/3, y/3) for x, y in q], [.88+.16*nz(x*.9, y*.9, 6) for x, y in q])
        x0 = -5.4+i*d
        lip = [.45+.18*nz(x*1.3, 0, 3) if abs(x0+d/2) < 1.75 else f(x, -.9)+.1 for x in (x0, x0+d)]   # its torn edge over the way in; earth to the ground beside it
        m.face([(x0, -.9, f(x0, -.9)-lip[0]), (x0+d, -.9, f(x0+d, -.9)-lip[1]), (x0+d, -.9, f(x0+d, -.9)), (x0, -.9, f(x0, -.9))], -Y, 'soft', 'earthb', X)
        if i % 2 and abs(x0) < 1.8:                                                # roots and grass hanging from it
            m.bar((x0, -.92, f(x0, -.9)-.1), (x0+rnd.uniform(-.2, .2), -.96, f(x0, -.9)-rnd.uniform(.5, 1.)), .03, .03, pick('timberb', 'moss', 'moss'), 'soft')
    for s in (-1, 1):
        m.bar((s*.33, -7., .06), (s*.33, 4., .06), .06, .10, 'rust', 'metal')
    for i in range(15):
        m.box((-.6, -6.9+i*.72, 0), (.6, -6.72+i*.72, .05), 'timberb', 'wood', .01)
    with m.at((0, -4.6, .1), 90):                                                 # a tub on the rails
        c.extrude(m, [(-.8, .9), (-.6, .3), (.6, .3), (.8, .9)], -.5, .5, 'tinr', 'worn', .03), m.box((-.7, -.44, .8), (.7, .44, .92), 'stoneb', 'worn', .04), m.solid('Machinery', (-.8, -.5, 0), (.8, .5, .92))
        for x in (-.4, .4):
            for s in (-1, 1):
                m.lathe((x, s*.36, .17), [(0, .18), (.06, .16), (.07, 0)], 'char', 'metal', 14, Y*s)
    c.thing(m, -.9, 3.4, 90), c.thing(m, .9, 2.4, 4, .7, .5, .45, 'timber'), m.loose((0, 3.6, .1)), m.light((0, 2.4, 2.2), 'fire', 6.), c.board(m, 2.8, -2.2, 'q_mine', 1.7, .5, 1.5, -10), c.thing(m, -2.8, -1.6, 10), m.loose((-2., -4., .04))


@spot('Deer stand')
def deer_stand(m):
    c.trodden(m, 0, 0, 3.)
    z = 4.
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.tube((sx*1.5, sy*1.3+.6, -.2), (sx*1., sy*.9+.6, z+2.), .10, 'timberb', 'wood', 8), m.solid('Rib', (sx*1.4-.12, sy*1.2+.48, 0), (sx*1.4+.12, sy*1.2+.72, z))
        m.bar((sx*1.45, -.6, .5), (sx*1.1, 1.5, z-.3), .09, .06, 'timber', 'wood')
    m.bar((-1.45, 1.8, .5), (1.1, 1.5, z-.3), .09, .06, 'timber', 'wood')
    with m.at((0, .6, 0)):
        c.floor(m, -1.2, 1.2, -1.1, 1.1, z, posts=False)
        for a, e, hs in (((1.2, -1.1), (1.2, 1.1), ()), ((1.2, 1.1), (-1.2, 1.1), ()), ((-1.2, 1.1), (-1.2, -1.1), ()), ((-1.2, -1.1), (1.2, -1.1), [(.15, .95, z-.01, z+1.)])):
            c.wall(m, a, e, (z, z+1.), hs, 'board', None, .08, None)
        c.shed_roof(m, -1.2, 1.2, -1.1, 1.1, z+2.2, z+1.9, 'moss', 'shingle', .25), c.footlocker(m, .6, .7, z, 0, 'olive'), m.loose((-.4, .6, z+.04)), m.box((-.9, .3, z), (-.4, .8, z+.42), 'timber', 'wood', .01)
        m.solid('Stair', (-1.05, -5.2, 0), (-.25, -1.1, z), 'PosY', .3)            # a steep stair, not only a ladder
        for i in range(13):
            y = -5.2+(i+.5)*4.1/13
            m.box((-1.05, y-.16, (i+1)*z/13-.05), (-.25, y+.16, (i+1)*z/13), pick(*c.WOODS), 'wood', .008)
        for x in (-1.08, -.22):
            m.bar((x, -5.2, .0), (x, -1.1, z-.1), .06, .2, 'timberb', 'wood')
    c.rocks(m, 2.6, 2.6, 6, 1.6, .4), c.thing(m, 2.8, -1.4, 30, tint='olive'), m.loose((-2.6, 1.8, .04))


@spot('Bogged truck')
def bogged(m):
    c.trodden(m, 0, 0, 5.4, 'earthb', 16), c.ruts(m, -9, 1, .4)
    for i in range(5):
        m.splat((-1.4+i*1.1, .4+rnd.uniform(-.8, .8), .05+i*.002), X, Y, rnd.uniform(.7, 1.3), 'ink', 'water', 17, i, jag=.3)
    with m.at((.4, .4, -.42), 3, 5, 6):
        c.lorry(m, 'box', 'forest', open_=True)
        with m.at((0, 0, .9)):
            c.thing(m, -2.2, .5, 5, tint='orange'), c.thing(m, -.4, -.3, -8, tint='steel', open_=True), m.loose((-1.4, -.4, .03))
    for i in range(6):
        m.box((-4.6+i*.35, -1.2+.1*(i % 2), .02), (-4.35+i*.35, 1.9, .09), pick(*c.WOODS), 'wood', .01)
    c.planks(m, 2., -3.4, 14, 2.6, 3, 2), c.thing(m, -3., -3., 30), c.thing(m, 4.8, -2.4, 40), m.loose((3.4, -3.8, .04)), c.canister(m, 5.2, 1.6), m.bar((-.6, -2.6, 0), (-.4, -2.7, 1.3), .05, .05, 'timber', 'wood')


@spot('Weir and fish ladder')
def weir(m):
    for i in range(4):
        m.splat((0, -.6+i*.5, .02+i*.003), X, Y, 5.-i*.4, ('earthb', 'stoneb', 'ink', 'ink')[i], 'paint' if i < 2 else 'water', 25, i, stretch=.6, jag=.2)
    m.block('Bulkhead', (-5.6, 1.2, -.3), (3., 1.9, 1.1), 'concrete', 'worn', .05), m.block('Deck', (-5.6, 1.9, .9), (3., 3., 1.1), 'concreteb', 'worn', .03)
    for i in range(5):                                                            # the ladder: pools stepping down
        y0, z = 1.2-i*.95, 1.1-i*.22
        m.block('Machinery', (3., y0-.95, -.2), (3.18, y0, z+.3), 'concrete', 'worn', .02), m.block('Machinery', (4.7, y0-.95, -.2), (4.88, y0, z+.3), 'concrete', 'worn', .02), m.block('Machinery', (3.18, y0-.95, -.2), (4.7, y0-.83, z), 'concreteb', 'worn', .02), m.box((3.18, y0-.83, z-.14), (4.7, y0, z-.10), 'ink', 'water', 0.)
    for x in (-4.8, -2.4, 0, 2.4):
        m.bar((x, 2.9, 1.1), (x, 2.9, 2.1), .05, .05, 'steel', 'metal')
    m.bar((-5.4, 2.9, 2.1), (2.8, 2.9, 2.1), .05, .05, 'steel', 'metal'), m.solid('Rail', (-5.4, 2.85, 1.1), (2.8, 2.95, 2.1))
    m.solid('Stair', (-6.8, 1.9, 0), (-5.6, 3., 1.1), 'PosX', .25)
    for i in range(5):
        m.box((-6.8+i*.24, 1.9, i*.22), (-5.6, 3., (i+1)*.22), 'concreteb', 'worn', .02)
    with m.at((-1.2, 2.3, 1.1)):
        m.block('Machinery', (-.3, -.25, 0), (.3, .25, .8), 'plumb', 'worn', .03), m.lathe((0, 0, .8), [(0, .06), (.25, .06), (.26, .34), (.30, .34), (.31, .06)], 'red', 'metal', 16)
    c.board(m, -4.4, -3.6, 'q_fish', 1.7, .5, 1.5, 6), c.thing(m, -3., -3.8, 10), c.thing(m, 5.6, -1.2, -90), c.rocks(m, 0, -.6, 12, 4., .35), m.loose((1.6, 2.4, 1.13)), m.loose((1., -4., .04)), c.thing(m, 1.9, -4., 8, tint='teal')


@spot('Ferry wire')
def ferry(m):
    c.trodden(m, 0, -2.6, 3.8)
    for i in range(3):
        m.splat((0, 4.6, .02+i*.004), X, Y, 5.-i*.7, ('earthb', 'stoneb', 'ink')[i], 'paint' if i < 2 else 'water', 23, i, stretch=.55, jag=.2)
    for s in (-1, 1):
        m.tube((s*1.8, .4, -.3), (s*1.5, .4, 4.), .16, 'timberb', 'wood', 9), m.solid('Rib', (s*1.7-.16, .24, 0), (s*1.7+.16, .56, 3.)), m.bar((s*1.8, .4, .1), (s*3.4, -2.2, 0), .05, .05, 'steel', 'metal')
    m.bar((-1.9, .4, 3.9), (1.9, .4, 3.9), .2, .22, 'timber', 'wood'), m.tube((0, .4, 3.6), (0, 10.8, 3.2), .03, 'steel', 'metal', 6)
    with m.at((0, 4., .02), 6):                                                    # the ferry: a deck on two floats
        c.floor(m, -2., 2., -1.5, 1.5, .55, posts=False)
        for s in (-1, 1):
            m.tube((-1.9, s*1., .18), (1.9, s*1., .18), .27, 'tinr', 'worn', 12), m.bar((-2., s*1.45, 1.5), (2., s*1.45, 1.5), .06, .06, 'orange', 'worn'), m.solid('Rail', (-2., s*1.45-.04, .55), (2., s*1.45+.04, 1.55))
            for x in (-1.9, 0, 1.9):
                m.bar((x, s*1.45, .5), (x, s*1.45, 1.5), .06, .06, 'orange', 'worn')
        m.bar((0, 0, .55), (0, 0, 3.4), .10, .10, 'steel', 'metal'), c.footlocker(m, 1.2, .6, .55, 20, 'orange'), m.loose((-1., -.4, .58))
    c.floor(m, -1.2, 1.2, -.2, 2.6, .5, way='y'), c.steps(m, 0, -.2, 2., .5)
    with m.at((-4.2, -1.8, 0), 30):
        c.hut(m, 2.4, 2., 2.1, .6, .15, 'board', ('tinr', 'tin'), 'teal', .5, ((.6,),), door_tint='orange', ajar=95), c.footlocker(m, -.4, .6, .15, 0, 'olive', 'case')
    m.lathe((3.6, -1.2, 0), [(0, .5), (.08, .5)], 'plumb', 'metal', 16), c.table(m, 3.6, -3., 20, 1.5), m.loose((3.6, -3., .8)), c.thing(m, 1.8, -2.2, 60)


@spot("Mill workers' houses")
def mill_houses(m):
    c.trodden(m, 0, -4.2, 3.6)
    for x, t, d in ((-3.6, 'red', 'bone'), (3.6, 'amber', 'teal')):
        with m.at((x, 1.6, 0), 0):
            c.hut(m, 5.6, 4.8, 2.5, 1.7, .4, 'board', ('slate', 'shingle'), t, 1.3 if x < 0 else -1.3, ((1.5 if x < 0 else 4.1,), (2.4,), (1.6, 4.), (2.4,)), 0., d, 70, .04)
            s = 1 if x < 0 else -1
            c.stove(m, 2.1*s, 1.7, .4, 5.4), c.table(m, 0, .9, 0, 1.4, .4), c.bunk(m, -1.6*s, 1.8, .4, 0, False, pick('cloth1', 'cloth3')), c.footlocker(m, -1.8*s, .5, .4, 0, 'timberb', 'drawers')
            c.shelf(m, -2.6*s, -1.3, .4, 1.4, 1.7, 90*s)
            m.loose((.1, .9, 1.19)), m.light((0, 0, 2.6), 'warm', 6.)
    m.pipe([(-.7, .4, 2.6), (0, .2, 2.4), (.7, .4, 2.6)], .012, 'cream2', 'soft', 5)
    for x in (-.45, -.1, .3):
        m.box((x-.13, .28, 1.9), (x+.13, .31, 2.42), pick('cloth1', 'cloth2', 'white'), 'soft', .01)
    c.fence(m, [(-6.6, -3.2), (-1.2, -3.2)], 'rail', .9, (2,)), c.fence(m, [(1.2, -3.2), (6.6, -3.2)], 'rail', .9), c.thing(m, -.4, -2.4, 70), m.loose((2.8, -4.4, .04))


def road_bridge(m, gap=None):
    """A road over the gorge: x along it, its deck's top at z 0, the river's bed 13 m down. gap: a stretch where a lane fell."""
    x1, w = 30., 4.2
    lanes = [(-x1, x1, -w, w)] if not gap else [(-x1, gap[0], -w, w), (gap[0], gap[1], .2, w), (gap[1], x1, -w, w)]
    for a, e, y0, y1 in lanes:
        m.solid('Deck', (a, y0, -.5), (e, y1, 0))
        n = max(1, round((e-a)/5))
        for i in range(n):                                                        # cast in lengths, each its own grey, tar in the joints
            p, q = a+i*(e-a)/n, a+(i+1)*(e-a)/n
            m.box((p+.03, y0, -.5), (q-.03, y1, 0), ('concrete', 'concreteb', 'stoneb', 'concrete')[(i*3+int(a)) % 4], 'worn', .03), m.box((p-.03, y0, -.5), (p+.03, y1, .006), 'ink', 'soft', 0.)
        for y in range(int((e-a)//3)):                                            # the middle line, worn through
            if rnd.random() < .7 and y0 < 0:
                m.box((a+.6+y*3, -.07, 0), (a+2.1+y*3, .07, .008), 'bone', 'paint', 0.)
    for s in (-1, 1):                                                             # down to the road at each end
        m.solid('Stair', (min(s*x1, s*(x1+5)), -w, -.95), (max(s*x1, s*(x1+5)), w, 0), 'NegX' if s > 0 else 'PosX', .5)
        m.face([(s*x1, -w, 0), (s*(x1+5), -w, -.95), (s*(x1+5), w, -.95), (s*x1, w, 0)][::s], Z, 'worn', 'concreteb')
        m.block('Bulkhead', (min(s*20.5, s*25.), -w-.5, -9.), (max(s*20.5, s*25.), w+.5, -1.3), 'stonea', 'worn', .1)
    for y in (-2.6, 0., 2.6):                                                     # girders under it, rust where the water runs
        for i in range(12):
            a = -x1+i*5.
            if gap and y < 0 and a+5 > gap[0] and a < gap[1]:
                continue
            m.box((a+.02, y-.16, -1.3), (a+4.98, y+.16, -.5), 'rust' if (i+int(y)) % 4 == 0 else 'plumb', 'worn', .02), m.box((a, y-.3, -1.36), (a+5., y+.3, -1.28), 'plumb', 'worn', .01)
            m.bar((a+.1, y, -1.2), (a+4.9, y, -.6), .05, .34, 'plumb', 'worn')
    for x in (-9.6, 9.6):                                                         # two piers in the river
        m.block('Bulkhead', (x-1., -3.4, -13.5), (x+1., 3.4, -2.), 'concreteb', 'worn', .18), m.block('Bulkhead', (x-1.3, -w, -2.), (x+1.3, w, -1.36), 'concrete', 'worn', .08)
        m.block('Bulkhead', (x-1.7, -4.2, -13.5), (x+1.7, 4.2, -11.4), 'stonea', 'worn', .3)
        for k in range(5):
            m.splat((x+1.01, -2.6+k*1.3, -3.4-rnd.random()), Y, Z, .5+rnd.random()*.3, 'stoneb', 'paint', 11, k, stretch=2.2, jag=.25)
    for s in (-1, 1):                                                             # the parapet: posts, two rails, a lorry went through it once
        for i in range(24):
            x = -x1+1.25+i*2.5
            if (gap and s < 0 and gap[0]-1.4 < x < gap[1]+1.4) or (not gap and s > 0 and 6. < x < 12.):
                continue
            m.box((x-.09, s*w-.09, 0), (x+.09, s*w+.09, 1.05), 'plumb', 'worn', .02), m.box((x-.17, s*w-.17, 0), (x+.17, s*w+.17, .06), 'steel', 'metal', .01)
            m.solid('Rail', (x-1.25, s*w-.09, 0), (x+1.25, s*w+.09, 1.1))
            for z in (.55, 1.05):
                m.bar((x-1.25, s*w, z), (x+1.25, s*w, z), .10, .10, 'orange' if z > 1 else 'plumb', 'worn', r=.01)
    for y in (-w+.4, w-.4):
        for k in range(7):
            m.splat((rnd.uniform(-28, 28), y, .012), X, Y, rnd.uniform(.4, .9), pick('earthb', 'moss', 'stoneb'), 'paint', 11, k, stretch=2., jag=.3)


@spot('Mill bridge')
def mill_bridge(m):
    road_bridge(m)
    with m.at((4.6, 2.5, 0), 28):                                                 # the lorry that went through the rail, and never went over
        c.lorry(m, 'box', 'teal', gone=(1,), open_=True)
    with m.at((-11.5, -2.3, 0), 9):
        c.van(m, 'cream', 'orange', side_open=True)
    for x, y in ((-3.4, -3.), (-4.2, -1.8), (15.6, 1.6), (16.4, .3)):
        m.block('Machinery', (x-.32, y-.9, 0), (x+.32, y+.9, .85), 'concrete', 'worn', .08)
    c.one(m, 'gun', 1.6, -3.4, 190), c.one(m, 'repair', 20.4, -3.3, 180), m.loose((-7.8, 2.6, .04)), m.loose((13.2, -2.9, .04)), c.cans(m, 18.6, 3.3, 3, .4)
    c.board(m, -27, 3.4, 'q_mill', 1.5, .5, 1.5, 90)


@spot('Upper bridge')
def upper_bridge(m):
    road_bridge(m, (-4.5, 6.2))
    for i in range(5):                                                            # its lane lies in the river, the bars still reach for it
        m.block('Bulkhead', (-4.+i*2.1, -4.4+(i % 2)*.7, -13.2), (-2.1+i*2.1, -1.2, -12.3+(i*7 % 3)*.35), pick('concrete', 'concreteb'), 'worn', .12)
    for i in range(9):
        y = -3.8+i*.44
        for x, d in ((-4.5, 1), (6.2, -1)):
            m.tube((x, y, -.2), (x+d*rnd.uniform(.4, 1.1), y+rnd.uniform(-.1, .1), -.2-rnd.uniform(.1, .6)), .02, 'rust', 'worn', 5)
    for i in range(4):                                                            # what was put across to stop the next one
        with m.at((-6.6+rnd.uniform(-.2, .2), -3.4+i*.95, 0), rnd.uniform(-9, 9)):
            m.block('Machinery', (-.28, -.42, 0), (.28, .42, .9), 'orange' if i % 2 else 'bone', 'worn', .06)
    with m.at((14.5, -1.9, 0), 6):
        c.lorry(m, 'flat', 'orange', gone=(0,), open_=False)
    c.one(m, 'repair', -13.4, -3.3, 180), c.one(m, 'gun', 21.8, 3.2, 0), m.loose((-9.2, 2.4, .04)), m.loose((2.2, 3.2, .04)), c.thing(m, -19.4, 3.2, 0)


@spot('Broken footbridge')
def footbridge(m):
    for i in range(3):
        m.splat((0, 0, .02+i*.004), X, Y, 4.6-i*.6, ('earthb', 'stoneb', 'ink')[i], 'paint' if i < 2 else 'water', 23, i, stretch=1.4, jag=.2)
    for s in (-1, 1):                                                             # what stands at each end
        m.block('Machinery', (min(s*4.4, s*6.4), -1.1, -.2), (max(s*4.4, s*6.4), 1.1, 1.5), 'stoneb', 'worn', .08)
        m.solid('Stair', (min(s*6.4, s*8.), -1., 0), (max(s*6.4, s*8.), 1., 1.5), 'NegX' if s > 0 else 'PosX', .3)
        for i in range(6):
            m.box((min(s*(6.4+i*.27), s*(6.7+i*.27)), -1., 0), (max(s*(6.4+i*.27), s*(6.7+i*.27)), 1., 1.5-i*.25), 'stonea', 'worn', .02)
        l = 2.6 if s < 0 else 1.6
        x0, x1 = min(s*4.4, s*(4.4-l)), max(s*4.4, s*(4.4-l))
        c.floor(m, x0, x1, -.8, .8, 1.5, way='y', posts=False)
        for y in (-.8, .8):
            m.bar((x0-.2, y, 1.35), (x1+.2, y, 1.35), .14, .22, 'timberb', 'wood')
            for x in (s*4.4, s*(4.4-l*.6)):
                m.bar((x, y, 1.4), (x, y, 2.6), .09, .09, 'timberb', 'wood')
            m.bar((s*4.5, y, 2.5), (s*(4.4-l), y, 2.4), .09, .06, 'timber', 'wood'), m.solid('Rail', (x0, y-.05, 1.5), (x1, y+.05, 2.5))
    with m.at((.6, -.3, .2), 24, 16, 12):
        c.floor(m, -1.6, 1.4, -.8, .8, .2, way='y', posts=False)
    m.tube((-1.9, .5, 1.62), (2.9, .4, 1.62), .10, 'timberc', 'wood', 9), m.solid('Deck', (-1.9, .22, 1.40), (2.9, .68, 1.66)), m.box((-1.9, .24, 1.6), (2.9, .66, 1.66), 'timberc', 'wood', .01)       # a plank somebody laid
    c.rocks(m, 0, 0, 14, 3.4, .45), c.one(m, 'woodbox', -5.2, -2.2, 10), m.loose((-3., 0, 1.53)), m.loose((.4, -4.2, .04)), c.one(m, 'gun', 5.4, 2.2, 194)


@spot('Felled block with a harvester')
def harvester(m):
    c.trodden(m, 0, 0, 5.4, 'earthb', 14)
    for i in range(12):
        x, y = rnd.uniform(-7, 7), rnd.uniform(-6, 6)
        if hypot(x+.4, y-.6) < 3.4:
            continue
        m.lathe((x, y, -.1), [(0, .42), (.15, .34), (.5, .30), (.505, .2, 'card'), (.51, 0, 'pale')], 'brown', 'wood', 11), m.solid('Machinery', (x-.28, y-.28, 0), (x+.28, y+.28, .42))
    with m.at((-.6, .6, 0), 12):
        for x in (-1.9, 1.5):
            for s in (-1, 1):
                c.tyre(m, x, s*1.1, .72, .72, .6, hub_tint='amber'), m.solid('Machinery', (x-.6, s*1.1-.3, 0), (x+.6, s*1.1+.3, 1.4))
        c.extrude(m, [(-2.9, .8), (-.4, .8), (-.4, 1.9), (-.9, 2.2), (-2.6, 2.1), (-2.95, 1.7)], -1., 1., 'forest', 'worn', .08), m.solid('Machinery', (-2.9, -1., .7), (-.4, 1., 2.1))
        c.extrude(m, [(-.2, .8), (2.4, .8), (2.4, 1.3), (-.2, 1.3)], -.9, .9, 'kick', 'worn', .04)
        c.extrude(m, [(.0, 1.3), (1.5, 1.3), (1.6, 2.), (1.3, 3.1), (.1, 3.1)], -.75, .75, 'forest', 'worn', .05), m.solid('Machinery', (-.2, -.9, .7), (2.4, .9, 1.3)), m.solid('Machinery', (0, -.75, 1.3), (1.5, .75, 3.1))
        for y, o in ((.765, Y), (-.765, -Y)):
            m.face([(.15, y, 2.), (1.52, y, 2.), (1.25, y, 3.), (.15, y, 3.)], o, 'water', (.06, .09, .12), X)
        n = V((.96, 0, .26)).normalized()
        m.face([V(p)+n*.02 for p in ((1.6, -.62, 2.05), (1.6, .62, 2.05), (1.34, .62, 2.98), (1.34, -.62, 2.98))], n, 'water', (.06, .09, .12), Y)
        m.bar((2.1, 0, 1.3), (2.6, 0, 3.4), .3, .3, 'amber', 'worn', r=.04), m.bar((2.6, 0, 3.4), (5.2, -.4, 3.0), .24, .28, 'amber', 'worn', r=.04), m.bar((5.2, -.4, 3.), (5.8, -.5, 1.6), .16, .18, 'amber', 'worn'), m.tube((2.4, 0, 2.4), (3.6, -.1, 3.1), .07, 'chrome', 'metal', 9)
        with m.at((5.8, -.5, .5), -10):                                           # the head, a trunk still in it
            m.block('Machinery', (-.5, -.3, .3), (.5, .3, 1.1), 'amber', 'worn', .06), m.tube((-2.4, 0, .35), (2.2, 0, .3), .22, 'brown', 'wood', 11), m.solid('Machinery', (-2.4, -.2, 0), (2.2, .2, .55))
            for s in (-1, 1):
                m.pipe([(.3, s*.3, .9), (.35, s*.42, .5), (.3, s*.15, .12)], .05, 'steel', 'metal', 6)
    c.timber(m, 1., 5., 6, 5., 4, .2), c.timber(m, -4.6, -4., -20, 3.4, 3, .2), c.thing(m, 3.4, -3.4, -16), c.thing(m, -5.4, 2.6, 80), m.loose((1.2, -3.2, .04)), m.loose((4.8, 1.8, .04)), c.canister(m, 2.4, -3.8)


@spot('Tree nursery')
def nursery(m):
    c.trodden(m, 0, 0, 5., 'earth', 10)
    for i in range(5):
        y = -4.+i*1.15
        m.box((-5.4, y-.36, 0), (1.4, y+.36, .12), 'earthb', 'soft', .04)
        for j in range(17):
            if rnd.random() < .12:
                continue
            x, q = -5.2+j*.4, rnd.uniform(.35, .7)
            m.lathe((x, y+rnd.uniform(-.1, .1), .1), [(0, .02), (.06, .16*q*2), (q*.5, .10*q*2), (q*.52, .13*q*2), (q, 0)], pick('forest', 'moss', 'olive'), 'soft', 6)
    with m.at((3.8, 1., 0), 90):                                                   # a hoop house, its cloth half gone
        for i in range(7):
            x = -3.+i
            pts = [V((x, cos(a*pi/8)*1.7, sin(a*pi/8)*2.3)) for a in range(9)]
            m.pipe(pts, .035, 'steel', 'metal', 6)
            if i < 6:
                for k in range(8):
                    if rnd.random() < .3:
                        continue
                    q = [pts[k], pts[k+1], pts[k+1]+X, pts[k]+X]
                    o = V((0, cos((k+.5)*pi/8), sin((k+.5)*pi/8)))
                    m.face([p+o*.03 for p in q], o, 'soft', 'cream2', X, k=.95), m.face(q, -o, 'soft', 'cream2', X, k=.7)
        for s in (-1, 1):
            m.solid('Rail', (-3., s*1.65-.05, 0), (3., s*1.65+.05, 1.1)), m.block('Machinery', (-2.8, s*1.1-.35, .6), (2.8, s*1.1+.35, .7), 'timber', 'wood', .01)
            for j in range(11):
                m.lathe((-2.6+j*.52, s*1.1, .7), [(0, .10, 'rust'), (.16, .13, 'rust'), (.17, .03, 'moss'), (.2, .14, 'moss'), (.5, 0, 'moss')], 'forest', 'soft', 7)
        m.loose((1., 1.05, .73)), m.loose((-2., -1.05, .73))
    with m.at((-3.6, 4., 0)):
        c.hut(m, 3.4, 2.4, 2.1, .7, .15, 'board', ('tin', 'tin'), 'forest', .9, ((.9,),), door_tint='bone'), c.footlocker(m, -.6, .8, .15, 0, 'olive', 'toolbox'), c.shelf(m, .9, 1.04, .15, 1.2, 1.4)
    c.board(m, .4, -4.8, 'q_trees', 1.8, .54, 1.5), c.thing(m, .6, 4., 20, tint='forest'), c.canister(m, -.6, 3.6, 0, 'teal'), m.loose((-1.2, 2.6, .04))


@spot('Forest checkpoint')
def checkpoint(m):
    guard(m, 'q_post', 'orange', 'olive')


@spot('Hush-day roadblock')
def roadblock(m):
    guard(m, 'q_halt', 'red', 'bone')


def guard(m, sign, tint, hut):
    c.trodden(m, 0, 0, 5.)
    m.block('Rib', (-3.2, -.2, 0), (-2.8, .2, 1.1), 'plumb', 'worn', .03)
    with m.at((-3., 0, 1.05), 0, -24 if sign == 'q_post' else 0):                   # the pole across the road
        for i in range(12):
            m.tube((-.8+i*.55, 0, 0), (-.25+i*.55, 0, 0), .06, tint if i % 2 else 'cream2', 'worn', 10)
        m.box((-1.3, -.2, -.25), (-.8, .2, .2), 'plumb', 'worn', .03)
    for i, (x, y, a) in enumerate(((-1.6, -2.4, 6), (.6, -2.6, -4), (2.8, -2.2, 10), (1.6, 2.6, 0))):                 # concrete blocks
        with m.at((x, y, 0), a):
            m.solid('Machinery', (-.95, -.32, 0), (.95, .32, .95)), c.extrude(m, [(-.95, 0), (.95, 0), (.95, .95), (-.95, .95)], -.2, .2, 'concrete', 'worn', .03), m.box((-.95, -.32, 0), (.95, .32, .28), 'concrete', 'worn', .04)
            for k in range(4):
                m.box((-.9+k*.48, -.206, .5), (-.66+k*.48, -.198, .74), tint, 'worn', 0.)
    with m.at((4.6, 1.8, 0), -90):
        c.hut(m, 2.6, 2.2, 2.3, .4, .15, 'board', ('tin', 'tin'), hut, .6, ((.6,), (1.1,), (), (1.1,)), door_tint=tint)
        with m.at((-.6, .6, .15)):
            h.desk(m, 0, 0, 0)
        m.light((0, 0, 2.2), 'service', 5.)
    c.board(m, -4.6, -2.6, sign, 2.2, .66, 1.8, 8), c.fence(m, [(-10., .8), (-4., .4)], 'wire', 1.5, (2,)), c.fence(m, [(6., .4), (10., .8)], 'wire', 1.5)
    if sign == 'q_halt':                                                          # cars that were turned back
        with m.at((-4.8, 4.2, 0), 160):
            c.van(m, 'teal', 'cream2', gone=((0, 1),), side_open=False)
        for k in range(3):
            c.thing(m, -1.6+k*1., 4.4, k*50)
    else:
        c.tent(m, -4.4, 3.8, 30, 'olive', 3., 2.4, 1.8), c.fire(m, -1.2, 3.8, True), c.thing(m, 1.2, 4.4, 10, tint='olive')
    c.thing(m, 2.6, 3.6, -20), b.lamp(m, 2.6, -4., 200, 2.2), m.loose((-.4, .9, .04)), m.loose((-2.4, -4., .04)), c.cans(m, 2., 1., 5, 1.4)


@spot('Old border stone and bunker')
def bunker(m):
    c.trodden(m, 0, -4., 3.)
    with m.at((0, 1.6, 0)):                                                        # a low concrete room with a slit
        for a, e, hs in (((-3., -2.2), (3., -2.2), [(.5, 1.5, -.01, 1.95), (2.6, 5.2, 1.15, 1.6)]), ((3., -2.2), (3., 2.2), [(1.2, 3.2, 1.15, 1.6)]), ((3., 2.2), (-3., 2.2), ()), ((-3., 2.2), (-3., -2.2), ())):
            a_, e_ = V((*a, 0)), V((*e, 0))
            c.wall(m, a, e, (0, 2.1), hs, 'block', 'concreteb', .5, None)
        m.block('Hull', (-3.5, -2.7, 2.1), (3.5, 2.7, 2.7), 'concrete', 'worn', .14), m.block('Deck', (-3., -2.2, -.2), (3., 2.2, .02), 'concreteb', 'worn', 0.)
        for i in range(14):
            m.splat((rnd.uniform(-3.2, 3.2), rnd.uniform(-2.4, 2.4), 2.71+i*.001), X, Y, rnd.uniform(.3, .9), 'moss', 'paint', 15, i, jag=.4)
        c.bunk(m, -1.6, 1.2, .02, 0, True, 'cloth4'), c.footlocker(m, .4, 1.2, .02, 0, 'olive'), c.thing(m, 1.8, 1.1, 0, tint='olive'), m.loose((1.4, -1.2, .05)), m.light((0, 0, 1.8), 'alarm', 5.)
    m.block('Machinery', (3.6, -3.9, 0), (4.2, -3.4, 1.35), 'stonec', 'worn', .10), m.print('mark', (3.9, -3.91, .95), X, Z, .36), c.fence(m, [(-8., -2.4), (-4., -2.2)], 'wire', 1.2, (2,)), c.fence(m, [(5.2, -3.6), (9., -3.)], 'wire', 1.2), c.rocks(m, -2., 5.2, 8, 2.4, .5), m.loose((-3.4, -3.6, .04)), c.thing(m, 1.6, -4.4, 20)


@spot("Trapper's hut")
def trapper(m):
    c.trodden(m, 0, -3.4, 3.4)
    with m.at((-.6, 1.6, 0), 4):
        c.hut(m, 4.4, 3.6, 2.1, 1.5, .2, 'log', ('moss', 'shingle'), None, -.9, ((3.2,), (1.8,)), 0., 'timberb', 60, .07)
        c.bunk(m, 1.1, 1.2, .2, 0, False, 'brown'), c.stove(m, -1.7, 1.2, .2, 4.4), c.table(m, 1.1, -.9, 0, 1.1, .2, False), c.footlocker(m, 1.4, .3, .2, 0, 'timberb'), m.loose((1.1, -.9, .98)), m.light((0, 0, 2.2), 'fire', 6.)
    for x, t in ((-5., 'brown'), (-3.7, 'card')):                                  # skins on frames
        with m.at((x, -1.6, 0), 14, 0, -10):
            for a, e in (((-.55, 0, 0), (-.5, 0, 1.9)), ((.55, 0, 0), (.5, 0, 1.9)), ((-.6, 0, .3), (.6, 0, .3)), ((-.6, 0, 1.75), (.6, 0, 1.75))):
                m.bar(a, e, .06, .06, 'timberb', 'wood')
            for o in (-1, 1):
                m.splat((0, o*.01, 1.02), X, Z, .55, t, 'soft', 15, 4, stretch=1.15, jag=.35) if o < 0 else m.splat((0, .01, 1.02), -X, Z, .55, t, 'soft', 15, 4, stretch=1.15, jag=.35)
    with m.at((4., 2.2, 0)):                                                       # a store on legs
        for sx in (-1, 1):
            for sy in (-1, 1):
                m.tube((sx*.7, sy*.6, 0), (sx*.7, sy*.6, 1.7), .09, 'timberb', 'wood', 8), m.lathe((sx*.7, sy*.6, 1.5), [(0, .2), (.04, .2)], 'tin', 'metal', 12), m.solid('Rib', (sx*.7-.09, sy*.6-.09, 0), (sx*.7+.09, sy*.6+.09, 1.7))
        m.block('Machinery', (-1., -.8, 1.7), (1., .8, 2.9), 'timberb', 'wood', .03), c.gable_roof(m, -1., 1., -.8, .8, 2.9, .6, 'moss', 'shingle', .25)
    c.timber(m, 3.6, -1.6, 80, 2., 4, .11), c.fire(m, 1.4, -4.2), c.thing(m, -3.6, 1.8, 40, tint='timber'), m.loose((-2.4, -3.6, .04)), m.loose((2.8, -3.4, .04))


@spot('Bee yard')
def bees(m):
    c.trodden(m, 0, -1, 4.)
    for i in range(12):
        x, y = -4.6+(i % 6)*1.7+(i//6)*.5, .4+(i//6)*2.2
        if i == 8:                                                                 # one knocked over
            with m.at((x, y, .24), 40, 90):
                m.box((-.25, -.25, -.3), (.25, .25, .4), 'yellow', 'worn', .02)
            continue
        with m.at((x, y, 0), rnd.uniform(-6, 6)):
            m.solid('Machinery', (-.28, -.28, 0), (.28, .28, 1.2)), m.box((-.3, -.3, .22), (.3, .34, .3), 'timberb', 'wood', .01)
            for sx in (-1, 1):
                for sy in (-1, 1):
                    m.bar((sx*.24, sy*.24, 0), (sx*.24, sy*.24, .25), .06, .06, 'timberb', 'wood')
            for k in range(3):
                m.box((-.26, -.26, .3+k*.26), (.26, .26, .55+k*.26), ('cream2', 'mint', 'yellow', 'ice', 'coral')[(i+k) % 5], 'wood', .015)
            m.box((-.12, -.285, .33), (.12, -.25, .36), 'black', 'paint', 0.), m.box((-.31, -.31, 1.08), (.31, .31, 1.17), 'tin', 'worn', .02)
            if i % 4 == 1:
                m.holds('case', (0, -.28, .7))
    with m.at((3.6, -3., 0), -14):
        c.hut(m, 3., 2.4, 2.1, .8, .15, 'board', ('tin', 'tin'), 'yellow', .8, ((.8,), (1.2,)), door_tint='bone', ajar=100), c.shelf(m, -.4, 1.04, .15, 1.6, 1.5), c.footlocker(m, .9, .8, .15, -90, 'amber'), m.light((0, 0, 1.9), 'warm', 5.)
    c.board(m, -2.4, -4., 'q_honey', 1.6, .48, 1.4), c.table(m, -3.6, -2.4, 10, 1.4, 0, False), m.loose((-3.6, -2.4, .8)), m.loose((.6, -2.2, .04))
    for i in range(5):
        m.lathe((-4.+i*.2, -2.3, .76), [(0, .07), (.13, .07), (.14, .06, 'steel'), (.17, .06, 'steel'), (.17, 0, 'steel')], 'amber', 'glass', 10)
    c.fence(m, [(-6., -2.), (-6., 4.8), (6., 4.8), (6., -.6)], 'wire', 1.1, (7,))


@spot('Helicopter pad with no helicopter')
def helipad(m):
    m.block('Deck', (-6., -6., -.3), (6., 6., .06), 'concreteb', 'worn', .05)
    for i in range(4):
        for j in range(4):
            m.box((-5.96+i*3., -5.96+j*3., .06), (-3.04+i*3., -3.04+j*3., .068), pick('concrete', 'concreteb', 'concrete'), 'worn', 0.)
    n = 36
    for i in range(n):
        a, e = i*2*pi/n, (i+1)*2*pi/n
        if rnd.random() < .08:
            continue
        m.face([(cos(q)*r, sin(q)*r, .074) for q, r in ((a, 4.3), (e, 4.3), (e, 4.65), (a, 4.65))], Z, 'worn', 'orange')
    for lo, hi in (((-1.3, -1.7), (-.8, 1.7)), ((.8, -1.7), (1.3, 1.7)), ((-.8, -.25), (.8, .25))):
        m.box((*lo, .068), (*hi, .076), 'cream2', 'worn', 0.)
    for i in range(12):
        a = i*pi/6
        m.lathe((cos(a)*5.3, sin(a)*5.3, .06), [(0, .12), (.06, .10), (.10, .05), (.11, 0)], 'amber', 'glass', 10)
    for i in range(7):
        m.splat((-.6+rnd.gauss(0, .8), rnd.gauss(0, .8), .08+i*.001), X, Y, rnd.uniform(.3, .8), 'ink', 'paint', 15, i, jag=.4)
    m.tube((-5.2, 5.2, 0), (-5.2, 5.2, 4.2), .05, 'steel', 'metal', 8), m.solid('Rib', (-5.26, 5.14, 0), (-5.14, 5.26, 4.2)), m.lathe((-5.1, 5.2, 4.), [(0, .30), (.5, .24, 'cream2'), (1., .19), (1.4, .13, 'cream2')], 'orange', 'soft', 12, X)
    with m.at((0, 0, .06)):
        for x, y, a, o in ((3.4, 5.2, 0, False), (5.3, 2.2, -90, True), (-5.2, -4.4, 90, False)):
            c.thing(m, x, y, a, tint=pick('olive', 'orange', 'steel'), open_=o)
        c.footlocker(m, 1.4, 5.3, 0, 0, 'red'), h.drum(m, -4.2, 3.4, .6, .7, 'rubber', 40)
        for i in range(3):
            m.lathe((4.6, -4.+i*.75, 0), [(0, .3), (.02, .32), (.44, .32), (.46, .33), (.88, .32), (.9, .28), (.86, 0)], ('red', 'olive', 'red')[i], 'worn', 14), m.solid('Machinery', (4.3, -4.3+i*.75, 0), (4.9, -3.7+i*.75, .9))
        m.pipe([(4.3, -3.2, .5), (3.2, -2.8, .06), (2.4, -1.6, .06), (.8, -1.2, .06)], .04, 'rubber', 'soft', 6), m.loose((3., -3.6, .04)), m.loose((-2.2, 3.4, .04)), b.lamp(m, 5., 4.6, 220, 2.2)


@spot("Ranger's wrecked truck")
def ranger_truck(m):
    c.trodden(m, 0, 0, 4.6, 'earthb')
    m.tube((2.6, 5., .5), (4.4, -4.6, .3), .42, 'brown', 'wood', 12, r1=.3), m.solid_in('Machinery', (-4.8, -.36, -.4), (4.8, .36, .4), (3.5, .2, .4), V((-.185, .98, 0)), V((-.98, -.185, 0)))
    for i in range(9):
        y = -4+i*.9
        m.tube((3.6-y*.18, y, .5), (3.6-y*.18+rnd.uniform(-1.4, 1.2), y-.6, 1.+rnd.random()), .05, 'timberb', 'wood', 6, r1=.015)
    with m.at((-.6, .4, -.06), 6, 4, -5):
        c.lorry(m, 'flat', 'ranger', 3.2, ((1, 0),), True)
        m.box((.9, -.9, 2.95), (1.5, .9, 3.1), 'kick', 'worn', .03)
        for s in (-1, 1):
            m.box((1., s*.5-.3, 3.1), (1.4, s*.5+.3, 3.22), 'red' if s > 0 else 'blue' if 'blue' in C else 'teal', 'glass', .03)
        with m.at((0, 0, .89)):
            c.one(m, 'sacks', -1.6, .4, 4), c.footlocker(m, -.4, -.5, 0, 0, 'ranger', 'toolbox'), m.loose((-2., -.5, .03))
    c.one(m, 'gun', -2.4, -2.8, 20), c.canister(m, -4., -1.8), c.board(m, -4.6, 2.6, 'q_pine', 1.8, .54, 1.5, 30), m.loose((1.4, -2.8, .04)), m.loose((-4., .8, .04))


@spot("Climbers' camp on the cliff")
def climbers(m):
    c.trodden(m, 0, -1., 4.)
    c.rocks(m, 0, 4.6, 18, 3.2, .8), c.tent(m, -3., 1., 20, 'orange'), c.tent(m, 2.8, 1.4, 160, 'yellow'), c.tent(m, .2, 2.8, 96, 'teal'), c.fire(m, 0, -1.6), c.table(m, 3., -2.6, 30, 1.3, 0, False)
    for i, x in enumerate((-4.4, -3.9, -3.4)):                                       # ropes in coils, a line down over the edge
        m.lathe((x, -2.6+i*.3, .03), [(-.03, .16), (0, .22), (.05, .24), (.10, .22), (.10, .14), (0, .13)], ('coral', 'mint', 'yellow')[i], 'soft', 16)
    for s in (-.4, .4):
        m.tube((s, 5.2, -.2), (s, 5.3, .5), .035, 'steel', 'metal', 7), m.pipe([(s, 5.3, .35), (s*1.4, 7., .1), (s*1.6, 10., .02)], .02, pick('coral', 'mint'), 'soft', 5)
    c.thing(m, -1.4, .4, -20), c.thing(m, 4.4, -.6, 70, tint='orange'), c.thing(m, 1.4, -2.8, 40), c.cans(m, 0, -1.4, 8, 2.), m.loose((3., -2.6, .8)), m.loose((-1.6, -3., .04)), b.lamp(m, 4.8, 2.6, 200, 1.6)


@spot('Fish farm')
def fish_farm(m):
    c.trodden(m, 0, -2, 5.)
    for i, (x, y) in enumerate(((-3.6, 2.2), (.2, 2.4), (-3.6, -2.), (.2, -1.8))):
        r = 1.55
        m.solid('Machinery', (x-r*.85, y-r*.85, 0), (x+r*.85, y+r*.85, .95))
        m.lathe((x, y, 0), [(0, r), (.95, r+.02), (1., r), (.96, r-.08), (.55 if i == 3 else .82, r-.1, 'ink', 'water'), (.55 if i == 3 else .82, 0, 'ink', 'water')], ('teal', 'mint', 'teal', 'tinr')[i], 'worn', 26)
        for z in (.3, .65):
            m.lathe((x, y, z), [(-.03, r), (-.03, r+.04), (.03, r+.04), (.03, r)], 'steel', 'metal', 26)
        m.pipe([(x+r, y, .3), (x+r+.35, y, .3), (x+r+.35, y+.6, .3)], .07, 'bone', 'worn', 8)
        for k in range(5):
            a = rnd.random()*6.3
            if i != 3:
                m.lathe((x+cos(a)*r*.6, y+sin(a)*r*.6, .83), [(0, .01), (.06, .05), (.16, .055), (.27, .015), (.33, .05), (.34, 0)], pick('steel', 'coral', 'tin'), 'worn', 7, V((-sin(a), cos(a), 0)))
    m.pipe([(-5.4, .2, .14), (2.6, .3, .14), (3.4, 1., .14)], .10, 'bone', 'worn', 9)
    with m.at((4.4, 1.6, 0), -90):
        c.hut(m, 3.6, 2.6, 2.2, .7, .2, 'tin', ('tin', 'tin'), 'teal', .9, ((.9,),), door_tint='orange', ajar=100), c.footlocker(m, -.9, .8, .2, 0, 'teal'), c.table(m, .7, .8, 0, 1., .2, False), m.loose((.7, .8, .98)), m.light((0, 0, 2.1), 'service', 5.)
    c.board(m, -2., -4.4, 'q_fish', 1.7, .5, 1.5), c.thing(m, 3.2, -3.4, 20, tint='steel'), c.thing(m, -5.6, .4, 90), m.loose((2.4, -.2, .04)), c.canister(m, 2.6, 3.8, 0, 'mint')
    for s in range(3):
        m.bar((4.2+s*.12, -2.2, 0), (4.3+s*.12, -1.7, 1.9), .035, .035, 'timber', 'wood')


@spot('Gauging hut')
def gauging(m):
    c.trodden(m, 0, -2., 3.4)
    for i in range(3):
        m.splat((0, 5., .02+i*.004), X, Y, 4.6-i*.6, ('earthb', 'stoneb', 'ink')[i], 'paint' if i < 2 else 'water', 23, i, stretch=.55, jag=.2)
    with m.at((-1.6, .6, 0)):
        c.hut(m, 3.2, 2.8, 2.4, .8, .3, 'stone', ('slate', 'shingle'), None, .7, ((.8,), (1.4,)), door_tint='teal')
        m.block('Machinery', (-1.4, .5, .3), (-.4, 1.2, 1.2), 'timber', 'wood', .02), m.lathe((-.9, .85, 1.4), [(-.35, .16, 'cream2'), (.35, .16, 'cream2')], 'cream2', 'worn', 14, X), m.lathe((-.9, .85, 1.4), [(-.38, .18), (-.35, .18)], 'brass', 'metal', 14, X), m.lathe((-.9, .85, 1.4), [(.35, .18), (.38, .18)], 'brass', 'metal', 14, X)
        c.footlocker(m, .8, .9, .3, 0, 'teal', 'drawers'), m.loose((-.6, .6, 1.23)), m.light((0, 0, 2.4), 'service', 5.)
    c.floor(m, 1.2, 2.4, 1., 5.8, .6, way='y'), c.steps(m, 1.8, 1., 1.1, .6)
    for i in range(7):                                                              # the staff they read the river from
        m.box((2.6, 5.5, i*.4), (2.8, 5.56, i*.4+.38), 'cream2' if i % 2 else 'red', 'worn', .01)
    for s in (1.2, 2.4):
        m.bar((s, 1.1, 1.6), (s, 5.7, 1.6), .06, .06, 'timber', 'wood'), m.solid('Rail', (s-.04, 1., .6), (s+.04, 5.8, 1.6))
        for y in (1.1, 3.4, 5.7):
            m.bar((s, y, .5), (s, y, 1.6), .08, .08, 'timberb', 'wood')
    c.mast(m, -4.2, 2., 4.6, .5), c.thing(m, 3.4, -1.6, 20, tint='teal'), m.loose((1.8, 5., .63)), m.loose((-3.4, -2.2, .04)), c.rocks(m, -3., 3.6, 8, 1.8, .4)


@spot('Avalanche gallery')
def gallery(m):
    c.trodden(m, 0, 0, 5., 'earthb')
    m.block('Bulkhead', (-8., 2.4, -.2), (8., 3.1, 3.6), 'concreteb', 'worn', .04)
    m.solid('Hull', (-8., -2.4, 3.5), (8., 3.1, 4.)), m.box((-8., -2.4, 3.55), (8., 3.1, 4.), 'concrete', 'worn', .05)
    for i in range(6):
        x = -7.6+i*3.04
        m.block('Rib', (x-.22, -2.3, 0), (x+.22, -1.8, 3.55), 'concrete', 'worn', .05), m.bar((x, -2.05, 3.45), (x, 2.5, 3.45), .34, .3, 'concreteb', 'worn')
    for i in range(18):                                                             # rubble and earth that came down on it
        with m.at((rnd.uniform(-7, 7), rnd.uniform(-.4, 3.), 4.+rnd.uniform(-.1, .3)), rnd.uniform(0, 360)):
            q = rnd.uniform(.3, .9)
            m.box((-q, -q*.7, -q*.4), (q, q*.7, q*.45), pick('stonea', 'stoneb', 'stonec', 'earth'), 'worn', q*.3)
    for i in range(16):
        m.splat((rnd.uniform(-7.4, 7.4), rnd.uniform(-2., 2.8), 4.005+i*.001), X, Y, rnd.uniform(.5, 1.2), pick('moss', 'earth'), 'paint', 15, i, jag=.4)
    with m.at((-3.6, .6, 0), 172):
        c.van(m, 'coral', 'cream2', gone=((1, 1),))
    c.rocks(m, 6.4, .4, 12, 1.8, .7), c.thing(m, 1.4, 1.7, 4, tint='orange'), c.thing(m, 3., 2.1, 0), c.thing(m, 4.6, -1., 60), c.thing(m, .4, -.8, 30), c.fire(m, 2.4, -.2), m.loose((-.6, 1.4, .04)), m.loose((-5.6, -1.6, .04)), m.light((0, 1.6, 3.), 'alarm', 9.), b.lamp(m, 5.2, 1.6, 200, 1.9)


@spot('Pump house')
def pump_house(m):
    c.trodden(m, 0, -3.6, 3.2)
    with m.at((0, 1., 0)):
        c.hut(m, 6., 4.6, 2.9, 1.3, .2, 'block', ('tinr', 'tin'), 'bone', 1.7, ((1.6,), (2.3,), (), (2.3,)), door_tint='deep', ajar=95)
        for x in (-1.9, .2):                                                        # two pumps, their motors and the pipes out
            with m.at((x, .9, .2)):
                m.block('Machinery', (-.8, -.45, 0), (.8, .45, .25), 'concrete', 'worn', .02), m.lathe((-.75, 0, .75), [(0, .2), (.05, .42), (.7, .42), (.75, .3)], 'teal', 'worn', 20, X), m.lathe((.1, 0, .75), [(0, .15), (.15, .15), (.16, .5), (.5, .52), (.55, .2)], 'orange', 'worn', 20, X), m.solid('Machinery', (-.8, -.5, .25), (.8, .5, 1.25))
                for i in range(6):
                    m.lathe((-.62+i*.1, 0, .75), [(0, .45), (.03, .45)], 'deep', 'worn', 20, X)
                m.pipe([(.42, 0, 1.2), (.42, 0, 1.9), (.42, .9, 1.9), (.42, 1.6, 1.9)], .13, 'bone', 'worn', 10), m.lathe((.42, -.22, 1.62), [(0, .05), (.06, .2), (.09, .2)], 'red', 'metal', 14, -Y)
        m.block('Machinery', (2.3, .4, .2), (2.8, 1.8, 2.1), 'plumb', 'worn', .03), c.footlocker(m, 2., -.2, .2, -90, 'deep', 'toolbox'), m.loose((-.8, -1.2, .24)), m.loose((2.2, 1.9, .24)), m.light((0, 0, 2.9), 'alarm', 7.)
    for x in (-1.48, .62):
        m.pipe([(x, 3.2, 2.1), (x, 4.2, 2.1), (x, 4.2, .5), (x, 7., .3)], .15, 'bone', 'worn', 10), m.solid('Machinery', (x-.15, 4.05, 0), (x+.15, 7., .6))
    c.board(m, -3.6, -3.4, 'q_pump', 1.7, .5, 1.5, 10), c.thing(m, 3.8, -2.6, 24, tint='deep'), c.canister(m, 3.6, -1.6), m.loose((-3.8, -.6, .04)), h.drum(m, 4.4, 2.6, .7, .7, 'rubber', 10)


@spot('Old fire tower')
def fire_tower(m):
    c.trodden(m, 0, -1, 3.4)
    n = 4
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.bar((sx*2.45, sy*2.1, -.2), (sx*2.05, sy*1.7, 10.4), .24, .24, 'timberb', 'wood', r=.02)
            for k in range(n):
                m.solid('Rib', (sx*(2.4-k*.1)-.14, sy*(2.05-k*.1)-.14, k*2.6), (sx*(2.4-k*.1)+.14, sy*(2.05-k*.1)+.14, (k+1)*2.6))
    for k in range(n):                                                              # flights zigzag up inside, a landing at each end
        z, s = k*2.6, 1 if k % 2 == 0 else -1
        y = -.62 if k % 2 == 0 else .62
        m.solid('Stair', (-1.4, y-.5, z), (1.4, y+.5, z+2.6), 'PosX' if s > 0 else 'NegX', .22)
        for i in range(10):
            x = s*(-1.4+(i+.5)*.28)
            m.box((x-.16, y-.5, z+(i+1)*.26-.05), (x+.16, y+.5, z+(i+1)*.26), pick(*c.WOODS), 'wood', .006)
        for d in (-.52, .52):
            m.bar((-s*1.4, y+d, z+.1), (s*1.4, y+d, z+2.6), .05, .22, 'timberb', 'wood')
        c.floor(m, min(s*1.4, s*2.25), max(s*1.4, s*2.25), -1.2, 1.2, z+2.6, way='y', posts=False)
        m.solid('Rail', (min(s*2.23, s*2.31), -1.2, z+2.6), (max(s*2.23, s*2.31), 1.2, z+3.6))
        for q in (.55, 1.):
            m.bar((s*2.27, -1.2, z+2.6+q), (s*2.27, 1.2, z+2.6+q), .09, .05, 'timber', 'wood')
        for a, e in (((-2.4+k*.1, -2.05+k*.1), (2.4-k*.1, -2.05+k*.1)), ((-2.4+k*.1, 2.05-k*.1), (2.4-k*.1, 2.05-k*.1)), ((-2.4+k*.1, -2.05+k*.1), (-2.4+k*.1, 2.05-k*.1)), ((2.4-k*.1, -2.05+k*.1), (2.4-k*.1, 2.05-k*.1))):
            if k:
                m.bar((*a, z), (*e, z), .12, .16, 'timber', 'wood'), m.bar((*a, z), (*e, z+2.5), .09, .06, 'timber', 'wood')
    z = 10.4                                                                         # the cab at the top: open to the stair
    for lo, hi in (((-2.65, -2.3), (2.65, -1.15)), ((-2.65, 1.15), (2.65, 2.3)), ((-2.65, -1.15), (-1.4, 1.15)), ((1.4, -1.15), (2.65, 1.15)), ((-1.4, -1.15), (1.4, .1))):
        c.floor(m, lo[0], hi[0], lo[1], hi[1], z, posts=False)
    for a, e in (((-2.55, -2.2), (2.55, -2.2)), ((2.55, -2.2), (2.55, 2.2)), ((2.55, 2.2), (-2.55, 2.2)), ((-2.55, 2.2), (-2.55, -2.2))):
        c.wall(m, a, e, (z, z+1.), (), 'board', 'forest', .1, 'ply')
        for i in range(5):
            p = V((*a, 0)).lerp(V((*e, 0)), i/4)
            m.bar(p+Z*(z+1.), p+Z*(z+2.3), .10, .10, 'bone', 'wood')
    c.gable_roof(m, -2.55, 2.55, -2.2, 2.2, z+2.3, 1.1, 'tinr', 'tin', .5), m.lathe((-1.5, -1.5, z), [(0, .3), (.8, .3), (.82, .45), (.86, .45), (.86, 0)], 'timber', 'wood', 16), m.solid('Machinery', (-1.8, -1.8, z), (-1.2, -1.2, z+.86)), m.print('map', (-1.5, -1.5, z+.87), X, Y, .6)
    c.footlocker(m, 1.5, 1.7, z, 0, 'red'), m.loose((-1.3, -1.4, z+.89)), m.loose((1.6, -1.6, z+.04)), m.light((0, 0, z+2.2), 'warm', 7.)
    c.thing(m, 3.4, -1.6, 30, tint='olive'), c.rocks(m, -3.4, 2.6, 7, 1.4, .4), m.loose((-3., -2.4, .04))


@spot('Power hut')
def power_hut(m):
    c.trodden(m, 0, -2.6, 3.6)
    with m.at((-2.4, 1.4, 0)):
        c.hut(m, 4., 3.4, 2.6, .5, .25, 'block', ('tin', 'tin'), 'cream2', 1., ((1.,),), door_tint='amber')
        for i in range(3):
            m.block('Machinery', (-1.7+i*.8, .9, .25), (-.96+i*.8, 1.5, 2.2), 'plumb', 'worn', .02), m.pan((-1.33+i*.8, .89, 1.2), X, Z, .6, 1.6, 'steel', 'worn', .02, .03), m.lathe((-1.33+i*.8, .86, 1.7), [(0, .10), (.03, .10, 'cream2'), (.03, 0, 'cream2')], 'brass', 'metal', 12, -Y)
        m.holds('cabinet', (-1.33, .88, 1.1)), c.footlocker(m, 1.3, .9, .25, -90, 'amber', 'toolbox'), m.light((0, 0, 2.4), 'alarm', 6.), m.loose((.6, 0, .29))
    for x in (2.2, 4.6):                                                            # transformers behind wire
        m.block('Machinery', (x-.7, 1., 0), (x+.7, 2.2, .2), 'concrete', 'worn', .02), m.block('Machinery', (x-.6, 1.1, .2), (x+.6, 2.1, 1.7), 'tin', 'worn', .05)
        for i in range(7):
            m.box((x-.52+i*.16, .9, .35), (x-.46+i*.16, 1.1, 1.5), 'plumb', 'worn', .01)
        for i in range(3):
            for k in range(5):
                m.lathe((x-.36+i*.36, 1.6, 1.7+k*.09), [(0, .05), (.03, .10), (.06, .10), (.09, .05)], 'teal', 'worn', 10)
            m.pipe([(x-.36+i*.36, 1.6, 2.15), (x-.3+i*.36, 2.4, 3.4), (3.4+.7*(i-1), 4.2, 6.4)], .02, 'steel', 'metal', 5)
    c.pole(m, 3.4, 4.2, 7.), c.fence(m, [(.8, 3.4), (.8, .0), (2.6, .0)], 'mesh', 1.9), c.fence(m, [(4.2, .0), (6., .0), (6., 3.4)], 'mesh', 1.9), c.thing(m, 2.6, -2.8, 18, tint='amber'), h.drum(m, -5.4, -.8, .7, .8, 'copper', 80), m.loose((3.4, .6, .04)), m.loose((-3.4, -2.4, .04))


@spot('Sheep fold')
def fold(m):
    c.trodden(m, 0, 0, 4.4)
    pts = [(cos(a)*4.6, sin(a)*3.8) for a in [(-.38+i*.098)*pi for i in range(18)]]      # a ring of dry stone, its gap to the front
    for i, (a, e) in enumerate(zip(pts, pts[1:])):
        c.wall(m, a, e, (0, .55 if i in (5, 6, 12) else 1.15), (), 'stone', None, .4, None)
        a_, e_ = V((*a, 0)), V((*e, 0))
        o = V(((a[0]+e[0])/2, (a[1]+e[1])/2, 0)).normalized()
        q = (e_-a_).normalized()
        for k in range(5):                                                           # and its inner face
            for zz in range(4 if i not in (5, 6, 12) else 2):
                p = a_.lerp(e_, k/5)-o*.42+Z*(zz*.28)
                m.face([p, p+q*(e_-a_).length/5*.97, p+q*(e_-a_).length/5*.97+Z*.27, p+Z*.27], -o, 'worn', pick('stonea', 'stoneb', 'stonec'))
    with m.at((1.8, 1.6, 0), 20):
        c.floor(m, -1.6, 1.6, -.9, 1., .1, posts=False)
        for a, e in (((1.6, -.9), (1.6, 1.)), ((1.6, 1.), (-1.6, 1.)), ((-1.6, 1.), (-1.6, -.9))):
            c.wall(m, a, e, (.1, 1.7), (), 'board', None, .08, None)
        c.shed_roof(m, -1.6, 1.6, -.9, 1., 2.15, 1.7, 'tinr', 'tin', .25), c.footlocker(m, -.8, .5, .1, 0, 'olive'), m.loose((.8, .3, .14)), m.box((.2, .2, .1), (1.3, .8, .5), 'yellow', 'soft', .08)
    for x, y, a in ((-2.2, .8, 20), (-1., -1., 100), (-.6, 1.8, -40)):              # three who stayed
        with m.at((x, y, 0), a):
            m.solid('Machinery', (-.5, -.25, 0), (.5, .25, .85)), [m.lathe((-.50, 0, .60), [(0, 0), (.05, .13), (.16, .23), (.34, .27), (.62, .27), (.80, .23), (.92, .14), (.96, 0)], 'cream2', 'soft', 14, X)]
            for i in range(26):                                                     # its fleece, in curls
                a, e = rnd.uniform(-.75*pi, .75*pi), rnd.uniform(-.40, .32)
                m.ball((e, .25*sin(a), .60+.25*cos(a)), rnd.uniform(.07, .10), pick('cream2', 'cream2', 'bone'), 'soft', 7)
            m.lathe((.38, 0, .72), [(0, .10), (.12, .10), (.26, .075), (.33, .05), (.34, 0)], 'char', 'soft', 10, V((1, 0, -.25)))
            for s in (-1, 1):
                m.box((.42, s*.09-.05, .78), (.49, s*.09+.05, .81), 'char', 'soft', .01)
            for sx in (-.3, .28):
                for s in (-.13, .13):
                    m.bar((sx, s, 0), (sx, s, .4), .06, .06, 'char', 'soft')
    with m.at((-3., -4.2, 0), 10):
        m.block('Machinery', (-.9, -.3, .1), (.9, .3, .5), 'tin', 'worn', .03), m.box((-.84, -.24, .46), (.84, .24, .5), 'ink', 'water', 0.)
    c.fence(m, [(1.6, -3.6), (3.8, -5.)], 'rail', 1.), c.thing(m, 4.8, -2.8, 30, tint='timber'), m.loose((-.6, -4.4, .04)), m.loose((-3.4, 2., .04)), c.thing(m, 1., -.2, 60)


@spot("Birdwatchers' hide")
def hide(m):
    c.trodden(m, 0, -3.6, 2.8)
    with m.at((0, 1., 0)):
        c.floor(m, -2.8, 2.8, -1.3, 1.3, .9)
        z = .9
        c.wall(m, (-2.8, -1.3), (2.8, -1.3), (z, z+2.1), [(4.2, 5.2, z-.01, z+2.)], 'board', 'silver', .1), c.wall(m, (2.8, 1.3), (-2.8, 1.3), (z, z+2.1), [(.5, 5.1, z+1., z+1.4)], 'board', 'silver', .1), c.wall(m, (2.8, -1.3), (2.8, 1.3), (z, z+2.1), [(.6, 2., z+1., z+1.4)], 'board', 'silver', .1), c.wall(m, (-2.8, 1.3), (-2.8, -1.3), (z, z+2.1), (), 'board', 'silver', .1)
        c.door(m, (-2.8, -1.3), (2.8, -1.3), 4.7, .95, 1.98, 'moss', 100, .1, z), c.shed_roof(m, -2.8, 2.8, -1.3, 1.3, z+2.05, z+2.5, 'moss', 'shingle', .35)
        m.block('Machinery', (-2.4, .3, z+.4), (2.4, .7, z+.46), 'timber', 'wood', .01), m.box((-2.6, .9, z+.88), (2.6, 1.2, z+.93), 'timber', 'wood', .01)
        for i in range(5):
            m.print('photo', (-1.9+i*.42, -1.19, z+1.5), -X, Z, .32)
        c.footlocker(m, -2.1, -.7, z, 0, 'moss'), m.loose((.6, -.6, z+.04)), m.loose((1.4, .5, z+.48)), m.light((0, 0, z+1.9), 'warm', 5.)
        c.steps(m, 1.9, -1.3, 1.2, .9)
    c.fence(m, [(2.9, -2.4), (4., -6.)], 'rail', 1.4), c.fence(m, [(.8, -2.4), (-.4, -6.)], 'rail', 1.4)
    for i in range(16):
        x, y = rnd.uniform(-5, 5), rnd.uniform(3.4, 6.)
        for k in range(5):
            m.bar((x+rnd.uniform(-.2, .2), y+rnd.uniform(-.2, .2), 0), (x+rnd.uniform(-.4, .4), y+rnd.uniform(-.3, .3), rnd.uniform(1., 1.8)), .03, .02, pick('moss', 'sand', 'olive'), 'soft', ends=False)
    for i in range(2):
        m.splat((0, 5.4, .02+i*.004), X, Y, 5.-i*.6, ('earthb', 'ink')[i], 'paint' if i < 1 else 'water', 23, i, stretch=.4, jag=.2)
    c.thing(m, -2., -2.8, 20), m.loose((-3.6, -1.4, .04))


@spot("Quarry owner's house")
def owner_house(m):
    c.trodden(m, 0, -5., 2.8)
    with m.at((0, 1.4, 0)):
        c.hut(m, 9., 6.4, 2.8, 2.4, .5, 'stone', ('slate', 'shingle'), None, .6, ((1.5, 3.2, 7.4), (1.6, 4.8), (2.2, 6.8), (3.2,)), 0., 'red', 75, .05, 'cream2')
        z = .5
        c.wall(m, (-.9, 3.1), (-.9, -3.1), (z, z+2.8), [(3.6, 4.7, z-.01, z+2.1)], 'board', 'cream2', .12, 'cream2')
        with m.at((0, 0, z)):
            h.sofa(m, 2.6, 2.4, 2.2, 0, 'seat'), c.table(m, 2.4, .6, 0, 1.6), c.footlocker(m, 4., -2.3, 0, -90, 'timberb', 'drawers'), c.bed(m, -3.1, 2.95, 0, 0, 'cloth3'), c.lockers(m, -1.4, 2.95, 0, 1, 'timberc')
            with m.at((-3.6, -2.2, 0), 180):
                h.desk(m, 0, 0, 0)
            m.loose((2.4, .6, .8)), m.loose((-2., .2, .04)), m.light((2.4, 0, 2.5), 'warm', 7.), m.light((-3., 0, 2.5), 'warm', 5.)
        c.stove(m, 4., 1.6, z, 6.2)
    c.fence(m, [(-6., -3.8), (-1.2, -3.8)], 'rail', 1., (2,)), c.fence(m, [(1.6, -3.8), (6., -3.8)], 'rail', 1.)
    for x in (-3.6, 3.8):
        m.lathe((x, -2.6, 0), [(0, .26), (.4, .34), (.42, .28, 'earthb'), (.42, 0, 'earthb')], 'rust', 'worn', 14), m.ball((x, -2.6, .7), .34, 'moss', 'soft', 8)
    c.thing(m, 2., -4.8, 30), m.loose((-3., -5., .04))


@spot('Line repair truck')
def line_truck(m):
    c.ruts(m, -8, 5, 0)
    with m.at((-.8, 0, 0), 2):
        c.lorry(m, 'flat', 'amber', open_=True)
        with m.at((-1.6, 0, .9)):                                                  # a lift arm with its bucket up
            m.lathe((0, 0, 0), [(0, .6), (.3, .55), (.35, .4)], 'plumb', 'worn', 16), m.bar((0, 0, .3), (-1.6, .2, 3.4), .28, .34, 'amber', 'worn', r=.04), m.bar((-1.6, .2, 3.4), (.9, .5, 5.8), .22, .26, 'amber', 'worn', r=.03), m.tube((0, .1, .6), (-1., .15, 2.), .08, 'chrome', 'metal', 9)
            m.solid('Machinery', (-.5, -.5, 0), (.5, .5, .7)), m.box((.7, .1, 5.0), (1.6, 1., 6.1), 'bone', 'worn', .05)
        with m.at((0, 0, .89)):
            c.footlocker(m, .6, .6, 0, 0, 'amber', 'toolbox'), h.drum(m, .4, -.6, .4, .5, 'copper', 0), m.loose((-3., -.6, .03))
        for s in (-1, 1):
            m.block('Machinery', (-3.2, s*1.16-.10, .95), (-.6, s*1.16+.10, 1.5), 'amber', 'worn', .02)
        m.holds('cabinet', (-1.9, -1.28, 1.2))
    c.pole(m, -3., 3.2, 7.5, True, .06), m.pipe([(-2.6, 3.9, 7.2), (.4, 3., 3.2), (2.8, 3.2, .1), (5., 4., .05)], .025, 'steel', 'metal', 6)
    for x, y in ((-5.8, -2.6), (-2., -3.), (2., -3.), (5., -2.4)):
        m.lathe((x, y, 0), [(0, .24, 'kick'), (.05, .22, 'kick'), (.06, .15), (.3, .10, 'cream'), (.42, .075, 'cream'), (.43, .07), (.65, .02), (.66, 0)], 'orange', 'worn', 12)
    c.thing(m, 4.4, 1.8, 24, tint='amber'), c.canister(m, 3.6, 2.4), b.lamp(m, 5., -.6, 160, 2.), m.loose((3., -2., .04))


@spot('Snow plough shed')
def plough(m):
    c.trodden(m, 0, -3.6, 4.)
    with m.at((0, 1.4, 0)):
        x0, x1, y0, y1 = -4.6, 4.6, -3., 3.
        m.block('Deck', (x0, y0, -.2), (x1, y1, .06), 'concreteb', 'worn', 0.)
        for a, e, hs in (((x0, y0), (x1, y0), [(.5, 4.4, -.01, 3.), (4.9, 8.7, -.01, 3.)]), ((x1, y0), (x1, y1), [(2.4, 3.6, 1.4, 2.3)]), ((x1, y1), (x0, y1), ()), ((x0, y1), (x0, y0), [(2.4, 3.6, 1.4, 2.3)])):
            l = 9.2 if a[1] == e[1] else 6.
            c.wall(m, a, e, (.06, 3.4), hs, 'board', 'red', .14, 'ply', gable=(lambda s: 3.4+1.7*(1-abs(s/6.*2-1))) if l == 6. else None)
        c.gable_roof(m, x0, x1, y0, y1, 3.4, 1.7, 'tin', 'tin', .5)
        for x, a in ((-4.1, -100), (4.1, 100)):
            with m.at((x, y0, .06), a if x < 0 else 180-a):
                m.solid('Bulkhead', (0, -.05, 0), (1.9, .05, 2.9))
                for i in range(8):
                    m.box((i*.237+.004, -.04, .03), ((i+1)*.237-.004, .02, 2.9), 'bone', 'worn', .004)
                m.bar((.05, -.06, .3), (1.85, -.06, 2.6), .12, .04, 'red', 'worn', up=Y)
        with m.at((-2.3, -.2, .06), -90):
            c.lorry(m, 'tip', 'amber', 3.2)
            for i in range(6):                                                      # the blade
                a0, a1 = -.9+i*.3, -.6+i*.3
                f = lambda a: (3.45-.35*cos(a), .75+.7*sin(a))
                for o in (1, -1):
                    m.face([(f(a0)[0], -1.6, f(a0)[1]), (f(a0)[0], 1.6, f(a0)[1]), (f(a1)[0], 1.6, f(a1)[1]), (f(a1)[0], -1.6, f(a1)[1])], X*o, 'worn', 'orange' if o > 0 else 'plumb', Y)
            m.solid('Machinery', (3., -1.6, .1), (3.5, 1.6, 1.4))
        with m.at((0, 0, .06)):
            b.cabinet(m, 4., 2.3, -90), c.footlocker(m, 1.4, 2.4, 0, 0, 'amber', 'toolbox'), c.thing(m, 2.8, 2.3, 6, tint='steel'), m.loose((2.4, .6, .04)), m.loose((3.8, -1., .04))
            m.lathe((1.6, .2, 0), [(0, 1.1), (.3, .8), (.7, .4), (.85, 0)], 'snow', 'soft', 14), m.solid('Machinery', (.9, -.5, 0), (2.3, .9, .5))
        m.light((0, 0, 3.2), 'service', 9.)
    c.canister(m, 5.4, -1.6), c.pallet(m, 5.6, .6, 0, 12), c.pallet(m, 5.6, .6, .15, 4), m.loose((-3., -4., .04))


# ------------------------------------------------------------------------------------------------ pictures and files
def shots(sites):
    """Every spot where the camera can see it, on a patch of forest floor."""
    h.SHOTS = {n[0]: ((o.x-7.6, o.y-11.4, 5.2), (o.x+.2, o.y+.4, 1.2), 24) for n, o in sites}
    h.SHOTS.update({n[0]: ((o.x-31., o.y-1.4, 3.4), (o.x+4., o.y+.6, -1.), 20) for n, o in sites if n[1].endswith(' bridge')})
    h.SHOTS.update({n[0]+'_side': ((o.x-26., o.y-34., 5.), (o.x+1., o.y, -3.), 24) for n, o in sites if n[1].endswith(' bridge')})


def check(made):
    """Says what stands further out than the flat ground goes."""
    for (n, *_), (_, _, solids, loot, _) in made:
        far = max(hypot(s['o'][0], s['o'][1]) if any(s['o']) else max(hypot(x, y) for x in (s['lo'][0], s['hi'][0]) for y in (s['lo'][1], s['hi'][1])) for s in solids)
        print(f'  {n}: {len(solids)} solids, {sum(not c.lies(q[0]) for q in loot)} boxes, {sum(c.lies(q[0]) for q in loot)} loose, out to {far:.1f} m')


def floats(solids, loot):
    """What to pick up that lies on nothing (on a shelf it is inside the shelf's solid), and places to search with nothing solid behind their front."""
    out = []
    for kind, p, yaw in loot:
        p, ok = Vector(p), p[2] < .13 and c.lies(kind)
        for s in solids:
            if ok:
                break
            u, v = Vector(s['u']), Vector(s['v'])
            n = u.cross(v)
            q = p-Vector(s['o'])
            q = Vector((q.dot(u), q.dot(v), q.dot(n)))
            lo, hi = s['lo'], s['hi']
            if c.lies(kind):
                top = hi[2]
                if s['rise']:
                    continue
                ok = lo[0]-.05 < q.x < hi[0]+.05 and lo[1]-.05 < q.y < hi[1]+.05 and lo[2]+.03 < q.z < top+.17
            else:
                ok = all(lo[i]-.16 < q[i] < hi[i]+.16 for i in range(3))
        if not ok:
            out.append(f'{kind} ({p.x:.1f}, {p.y:.1f}, {p.z:.2f})')
    return out


def run(sites_, prnt, file, check, shots, apart):
    """Draws `sites_` (id, the plan's name, how, ...) and writes <file>.glb and <file>.ron, or takes pictures, or checks."""
    fk.b1.bc.reset_scene()
    bpy.context.preferences.filepaths.save_version = 0
    b.SHEET = prnt
    look = '--shots' in h.ARGS
    want = h.ARGS[h.ARGS.index('--shots')+2:] if look else h.ARGS[h.ARGS.index('--check')+1:] if '--check' in h.ARGS else []
    made, sites = [], []
    for site in sites_:
        if want and site[0] not in want:
            continue
        rnd.seed(1000+sum(map(ord, site[0])))
        c.kit_for(site[0])
        m = ShipPen(prnt)
        for l in (ShipPen.solids, ShipPen.loot, ShipPen.lamps):
            l.clear()
        o = Vector((len(sites) % 9*apart, len(sites)//9*apart, 0)) if look else Vector((0, 0, 0))
        m.T = Matrix.Translation(o)
        site[2](m)
        made.append((site, (site[0], m, list(ShipPen.solids), list(ShipPen.loot), list(ShipPen.lamps))))
        sites.append((site, o))
    if '--check' in h.ARGS:
        for site, (n, _, solids, loot, _) in made:
            if out := floats(solids, loot):
                print(f'  {n} FLOATS:', '; '.join(out))
        return check(made)
    mats = sk.surfaces()
    mats['print'] = prnt.material()
    total = 0
    for site, (n, m, solids, loot, _) in made:
        _, k = m.build(f'Spot_{n}', mats, ao=.45)
        total += k
        print(f'  {n}: {k} triangles, {len(solids)} solids, {sum(not c.lies(q[0]) for q in loot)} boxes, {sum(c.lies(q[0]) for q in loot)} loose')
    print(f'{file.upper()} {len(made)}, {total} triangles')
    sk.vertex_tint.wire()
    if look:
        ShipPen.lamps[:] = [l for _, d in made for l in d[4]]
        bpy.ops.mesh.primitive_plane_add(size=6000, location=(1000, 1000, -.004))
        g = bpy.data.materials.new('ground')
        g.use_nodes = True
        next(x for x in g.node_tree.nodes if x.type == 'BSDF_PRINCIPLED').inputs[0].default_value = (*fk.lin('moss', .55), 1)
        bpy.context.object.data.materials.append(g)
        shots(sites)
        h.SUN = dict(way=(.45, .55, -.75), energy=3.6, world=.55)
        h.shoot(h.ARGS[h.ARGS.index('--shots')+1], [])
        return
    import bmesh
    for me in {ob.data for ob in bpy.context.scene.objects}:
        bm = bmesh.new()
        bm.from_mesh(me)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4])
        bm.to_mesh(me)
        bm.free()
    out = sk.ROOT/'game/assets/maps/hullfall'
    text = [f'// Written by assets/maps/hullfall/{file}.py: do not edit. Each stands on its own flat ground: metres, from its middle.', '[']
    tmp = sk.HERE/f'{file}.part'
    for site, (n, _, solids, loot, lamps) in made:
        one = SimpleNamespace(solids=solids, loot=loot, lamps=lamps)
        sk.write_solids(tmp, one, '', '')
        body = tmp.read_text(encoding='utf-8').split('\n', 2)[2].rstrip().split('\n')[:-1]
        text.append(f'    (id: "{n}", name: "{site[1]}", part: (\n'+'\n'.join('    '+l for l in body)+'\n    )),')
    tmp.unlink()
    (out/f'{file}.ron').write_text('\n'.join(text+[']', '']), encoding='utf-8', newline='\n')
    bpy.ops.wm.save_as_mainfile(filepath=str(sk.HERE/f'{file}.blend'), compress=True)
    bpy.ops.export_scene.gltf(filepath=str(out/f'{file}.glb'), export_format='GLB', export_apply=True, export_yup=True, export_tangents=True, export_vertex_color='MATERIAL')
    sk.slim(out/f'{file}.glb')


if __name__ == '__main__':
    run(SPOTS, prints(), 'spots', check, shots, 60.)
