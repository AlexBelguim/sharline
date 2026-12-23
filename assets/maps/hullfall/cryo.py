"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/cryo.py -- [--shots <folder> [name ...]]

The LONG PATIENCE's cryo hall, the other half of her break: 108 m of sleeper racks three tiers high on both sides of a
nave. The watch looked down it from a balcony at the quiet end (low x). At high x the ship is torn open: racks are
ripped, pods lie about, and the salvagers winch out whatever still sells. She came empty, so every pod is.

Drawn with hub.py's walls, decks and furniture; writes cryo.blend, .glb and .ron as hub.py does. Frame: metres,
x toward the nose, y to port, z up from the hall's deck."""
import random
import sys
from math import copysign, cos, degrees, hypot, pi, sin
from pathlib import Path
import bpy
from mathutils import Vector
sys.path.insert(0, str(Path(__file__).resolve().parent))
import hub as h
from hub import C, X, Y, Z, T, fk, nz, slab, rail, stair, wall, lamp, crate, drum, luggage, lockers, desk, chair, shelves, scanner, counter, sofa

LEN, A1, A2 = 108., 4.2, 8.4
RACKS = [16+9.*i for i in range(9)]              # where the racks stand along the nave; each DEEP thick
DEEP, IN, OUT = 2.4, 7., 17.                     # and from IN to OUT across, on either side
WALK = 20.                                       # the outer walk's far edge; the stairs are beyond it
rnd = random.Random(480)
h.rnd = rnd
h.BASE, h.LEN = 180., LEN
h.stripped = lambda x: min(max((x-68)/36, 0), 1)
h.lit = lambda x, start: LEN-x > start*.8
end = lambda t: 101.5+3.5*nz(t*1.7, 6.)+2.5*nz(t*6, 2.)      # the ragged break
h.low_torn = lambda x, a: x > end(a*2)
h.torn = lambda x, a: x > end(a) or ((x-71)/13)**2+((a-1.95)/.36)**2+.55*nz(x*.13, a*3, 8.) < 1
C.update(fk.hexes(frost='cfe3e6', night='34406e', mint='8fc9bd'))


def prints():
    p = fk.Prints()
    h.shared_prints(p)
    def sign(n, words, base, ink, w=640, hh=112, sub=None):
        q = p.new(n, w, hh, base).rect(0, 0, 1, .05, ink)
        q.text(words, .05, .40 if sub else .28, min(.46, .9*w*7/(6*len(words)-1)/hh), ink)
        if sub:
            q.text(sub, .05, .13, .16, ink, .9)
    sign('c_watch', 'NIGHT WATCH', 'night', 'cream', sub='SPEAK SOFTLY  THEY CAN DREAM')
    sign('c_thaw', 'FIRST BREATH', 'mint', 'dark', sub='SIT UP WHEN THE BELL RINGS')
    sign('c_things', 'YOUR THINGS', 'lilac', 'dark', sub='KEPT DRY  KEPT SAFE')
    sign('c_hall', 'SLEEP WELL', 'deep', 'cream', 900, 150)
    for i in range(9):
        p.new(f'row{i}', 150, 190, 'night').text('ABCDEFGHJ'[i], .28, .34, .5, 'cream').rect(.1, .14, .8, .05, 'amber')
    for i in range(6):
        p.new(f'pod{i}', 120, 44, 'cream').text(f'{(i*137+214) % 960:03d}', .08, .2, .6, 'dark')
    return p


def pod(m, lit=False, state='shut'):
    """A sleeper's pod standing against its rack (the back at y 0, the front toward -y): 1.1 wide, 2.4 high."""
    m.box((-.50, -.42, .06), (.50, 0, 2.38), 'shell', 'shell', .09)
    m.box((-.44, -.50, 0), (.44, -.02, .16), 'kick', 'metal', .02, 'b')
    m.face([(-.36, -.425, .30), (.36, -.425, .30), (.36, -.425, 2.22), (-.36, -.425, 2.22)], -Y, 'paint', 'night')
    m.box((-.29, -.47, .36), (.29, -.41, 2.0), 'frost', 'soft', .025, 'f')
    m.box((-.20, -.52, 1.72), (.20, -.44, 1.98), 'white', 'soft', .03)
    n = 4
    ring = [Vector((-.43*cos(pi*i/n), -.42-.30*sin(pi*i/n), 0)) for i in range(n+1)]
    def lid():
        for a, b in zip(ring, ring[1:]):
            o = (a+b)/2+Vector((0, .42, 0))
            m.face([a+Z*.2, b+Z*.2, b+Z*.86, a+Z*.86], o, 'shell', 'mint' if lit else 'lilac')
            m.face([a+Z*.90, b+Z*.90, b+Z*2.2, a+Z*2.2], o, 'glass', (1., 1., 1.))
            for z in (.20, .88, 2.22):
                m.bar(a+Z*z, b+Z*z, .05, .05, 'bone', 'shell', up=o, ends=False)
    if state == 'shut':
        lid()
    elif state == 'open':
        with m.at((-.46, -.42, 0), -rnd.uniform(80, 118)):
            with m.at((.46, .42, 0)):
                lid()
    m.print(f'pod{rnd.randrange(6)}', (0, -.43, 2.29), X, Z, .30, .11)
    m.box((.37, -.46, 1.1), (.46, -.42, 1.5), (1., 1., 1.) if lit else 'plumb', 'glow' if lit else 'paint', .008)


def racks(sheet, side, pens):
    """Rack by rack: a frame with pods on both faces of every tier and the sleepers' own drawers at its ends."""
    o, yaw = ((0, 0, 0), 0) if side == 'port' else ((LEN, 0, 0), 180)
    for i, rx in enumerate(RACKS):
        x = rx if side == 'port' else LEN-rx-DEEP          # in this side's own frame
        m = pens(f'{side}_rack{i}')
        wreck = h.stripped(rx)
        with m.at(o, yaw):
            for t, z in enumerate((0., A1, A2)):
                if t == 2 and (i == 8 or (i == 6 and side == 'port')):          # the top tier is ripped off here
                    for k in range(6):
                        y = IN+1+k*1.6
                        m.bar((x+DEEP/2, y, z-.1), (x+DEEP/2+rnd.uniform(-.8, .8), y+rnd.uniform(-.5, .5), z+rnd.uniform(.4, 2.4)), .12, .16, rnd.choice(['plumb', 'rust']), 'metal')
                    continue
                m.solid('Machinery', (x+.42, IN, z), (x+DEEP-.42, OUT, z+3.1))
                m.box((x+.90, IN+.05, z), (x+DEEP-.90, OUT-.05, z+3.0), 'plumb', 'metal', .02)
                m.box((x+.30, IN, z+2.62), (x+DEEP-.30, OUT, z+3.1), 'shell', 'shell', .08)
                live = h.lit(rx, 40) and rnd.random() < .8
                for f, yw in ((x+.90, -90), (x+DEEP-.90, 90)):
                    d = -1 if yw < 0 else 1
                    m.strip((f+d*.56, IN+.2, z+2.60), (f+d*.56, OUT-.2, z+2.60), .06, -Z, 'glow' if live else 'paint', (1., 1., 1.) if live else 'plumb')
                    for k in range(8):
                        y = IN+.72+k*1.222
                        with m.at((f, y, z), yw):
                            if rnd.random() < .10+.55*wreck:                     # taken: a bay with its plugs hanging
                                m.pan((0, -.0, 1.25), X, Z, 1.0, 2.2, 'char', 'paint', .02, .02)
                                for s in (-.25, .1, .3):
                                    a = Vector((s, -.03, rnd.uniform(1.5, 2.2)))
                                    m.pipe([a, a+Vector((0, -.14, -.25)), a+Vector((rnd.uniform(-.1, .1), -.10, -rnd.uniform(.7, 1.2)))], .022, rnd.choice(['rubber', 'orange', 'copper', 'mint']), 'soft', 5)
                            else:
                                m.solid('Pod', (-.5, -.5, 0), (.5, 0, 2.38))
                                pod(m, live and rnd.random() < .8, rnd.choices(['shut', 'open', 'bare'], [6, 2, 1])[0])
                for yy, yw in ((IN, 0), (OUT, 180)):                             # drawers with what each brought along
                    with m.at((x+DEEP/2, yy, z), yw):
                        m.solid('Machinery', (-.78, -.36, 0), (.78, 0, 2.5))
                        m.box((-.78, -.34, 0), (.78, 0, 2.55), 'lilac' if t % 2 else 'teal', 'shell', .06)
                        for a in range(3):
                            for b in range(5):
                                if rnd.random() < .88-.3*wreck:
                                    m.pan((-.48+a*.48, -.34, .32+b*.40), X, Z, .44, .36, 'bone', 'shell', .03, .025, k=rnd.uniform(.92, 1.05))
                                    m.bar((-.56+a*.48, -.385, .40+b*.40), (-.40+a*.48, -.385, .40+b*.40), .02, .02, 'brass', 'metal', up=Y)
                                else:
                                    m.face([(-.70+a*.48, -.345, .14+b*.40), (-.26+a*.48, -.345, .14+b*.40), (-.26+a*.48, -.345, .50+b*.40), (-.70+a*.48, -.345, .50+b*.40)], -Y, 'paint', 'black')
                        if yy == IN:
                            m.print(f'row{i}', (0, -.36, 2.92), X, Z, .50, .62)
                        if (i+t+(yy == IN)) % 2 == 0:
                            m.holds('drawers', (0, -.36, 1.1))
                if t < 2:
                    m.light((x-1.6, 12., z+3.3), 'room', 10.) if i % 2 == 0 else None


def tiers(sheet, side, pens):
    """The walks at the upper tiers: along the nave, along the hull, and a floor in most bays between two racks."""
    o, yaw = ((0, 0, 0), 0) if side == 'port' else ((LEN, 0, 0), 180)
    port = side == 'port'
    loc = lambda a, b: (a, b) if port else (LEN-b, LEN-a)
    flights = {1: (21., 29.), 2: (39., 47.)}                                    # in this side's frame, so they lie crosswise
    for level, z in ((1, A1), (2, A2)):
        m = pens(f'{side}_tier{level}')
        stop = (97. if port else 93.) if level == 1 else (76. if port else 85.)
        with m.at(o, yaw):
            a, b = loc(12., stop)
            slab(m, (a, b), (IN-2., IN-.36), z, role='Catwalk')
            slab(m, (a, b), (OUT+.36, WALK), z, role='Catwalk')
            bays = [(12., RACKS[0])]+[(p+DEEP, q) for p, q in zip(RACKS, RACKS[1:])]+[(RACKS[-1]+DEEP, stop)]
            for k, (p, q) in enumerate(bays):
                q = min(q, stop)
                if q-p < 2:
                    continue
                gone = (level == 2 and k % 2 == 1) or (level == 1 and k in (4, 7))
                u, v = loc(p, q)
                if not gone:
                    slab(m, (u+.02, v-.02), (IN-.36, OUT+.36), z, role='Catwalk')
                else:                                                           # an open well: rails where it can be fallen into
                    rail(m, (u, IN-.42), (v, IN-.42), z, (), .15)
                    rail(m, (u, OUT+.42), (v, OUT+.42), z, (), .15)
            for p in RACKS:                                                     # the sill in front of the drawers
                if p+DEEP <= stop:
                    u, v = loc(p, p+DEEP)
                    slab(m, (u, v), (IN-.36, IN), z, role='Catwalk')
                    slab(m, (u, v), (OUT, OUT+.36), z, role='Catwalk')
            cross = [loc(*c) for c in (((34.5, 38.), (70.5, 74.)) if level == 1 else ((52.5, 56.),))]
            rail(m, (a, IN-1.9), (b, IN-1.9), z, [(p-a-.5, q-a+.5) for p, q in cross], .05)
            m.bar((a, IN-2.03, z-.22), (b, IN-2.03, z-.22), .12, .46, 'shell', 'shell', r=.05)
            m.strip((a+.1, IN-2.10, z-.30), (b-.1, IN-2.10, z-.30), .05, -Y, 'glow', (1., 1., 1.)) if port else None
            f = flights[level]
            up = flights.get(level+1)
            top = [(f[1]-a-.1, f[1]-a+2.2)]                                      # the landing where this flight arrives
            foot = [(up[0]-a-2.2, up[0]-a+.1)] if up else []
            rail(m, (a, WALK-.1), (b, WALK-.1), z, top+foot, .05)
            slab(m, (f[1], f[1]+2.1), (WALK, WALK+2.4), z, role='Catwalk')
            rail(m, (f[1], WALK+2.35), (f[1]+2.1, WALK+2.35), z)
            rail(m, (f[1]+2.05, WALK), (f[1]+2.05, WALK+2.4), z)
            stair(m, f, (WALK+.25, WALK+2.15), z-A1, z, 'PosX', 'lilac')
            if up:                                                              # and the landing the next one leaves from
                slab(m, (up[0]-2.1, up[0]), (WALK, WALK+2.4), z, role='Catwalk')
                rail(m, (up[0]-2.1, WALK+2.35), (up[0], WALK+2.35), z)
                rail(m, (up[0]-2.05, WALK), (up[0]-2.05, WALK+2.4), z)
            for k in range(11):                                                 # what carries them: ribbed legs along the hull
                x = 14.+k*8.
                if b > x > a:
                    m.bar((x, WALK-.3, z-A1), (x, WALK-.3, z-T), .22, .30, 'shell', 'shell', r=.05)
                    m.solid('Rib', (x-.11, WALK-.45, z-A1), (x+.11, WALK-.15, z-T))
            m.loose((loc(24., 25.)[0], OUT+1.4, z+.02))
            m.loose((loc(62., 63.)[0], IN-1.2, z+.02))


def bridges(sheet, pens):
    m = pens('bridges')
    for x0, x1, z in ((34.5, 38., A1), (70.5, 74., A1), (52.5, 56., A2)):
        slab(m, (x0, x1), (-IN+2., IN-2.), z, role='Catwalk')
        for x in (x0+.1, x1-.1):
            rail(m, (x, -IN+2.), (x, IN-2.), z, (), .06)
        for x, s in ((x0, -1), (x1, 1)):
            m.bar((x+s*.05, -IN+2., z-.22), (x+s*.05, IN-2., z-.22), .14, .46, 'shell', 'shell', r=.05)


def deck(sheet, pens):
    m = pens('deck')
    y = -32.
    while y < 32:
        x1 = 99.5+4*nz(y*.21, 5.5)+1.5*nz(y, 1.)
        slab(m, (0, x1), (y, y+4), 0, under=None)
        for k in range(5):
            yy = y+.4+k*.8
            m.bar((x1, yy, -.2), (x1+rnd.uniform(.4, 2.4), yy+rnd.uniform(-.4, .4), -.2-rnd.random()*1.1), .10, .2, rnd.choice(['plumb', 'rust', 'kick']), 'metal')
        y += 4
    for s in (-1, 1):                                                          # the strips to the hull
        for i in range(8):
            a, b = i*12.4, (i+1)*12.4
            e = 48*h.key(h.KB, (h.BASE+a*.75)/480)-1.
            if e > 32.2:
                m.solid('Deck', (a, s*32, -T), (b, s*e, 0))
                m.face([(a, s*32, 0), (b, s*32, 0), (b, s*e, 0), (a, s*e, 0)], Z, 'deck', 'floorb', uv=[(a/2, 16), (b/2, 16), (b/2, e/2), (a/2, e/2)], k=.8)
        for off, w, t in ((1.35, .22, 'steel'), (4.3, .5, 'mint'), (4.75, .08, 'brass')):       # the pod carrier's rails, and the way out
            for i in range(24):
                a = 9+i*4.
                if t == 'steel' or rnd.random() > h.stripped(a)*.7:
                    m.face([(a, s*off-w/2, .005), (a+4, s*off-w/2, .005), (a+4, s*off+w/2, .005), (a, s*off+w/2, .005)], Z, 'shell' if t == 'mint' else 'metal', t, X, k=.9)
    for i in range(12):                                                        # floor lamps along the nave
        for s in (-1, 1):
            x = 12+i*7.4
            on = h.lit(x, 30)
            m.tube((x, s*3.5, 0), (x, s*3.5, .02), .16, 'bone', 'metal', 12)
            m.tube((x, s*3.5, .018), (x, s*3.5, .026), .11, (1., 1., 1.) if on else 'plumb', 'glow' if on else 'paint', 12)


def quiet_end(sheet, pens):
    """The aft bulkhead: the watch's balcony over the doors, the coolant vessels, and a room on each side."""
    m = pens('watch')
    prof = [h.hull(0., pi*j/40, True, .9) for j in range(41)]
    with m.at((0, 0, 0), 180):                                                  # its lined side looks down the hall
        y = -32.
        while y < 32:
            z1 = min(prof, key=lambda p: abs(p.y-(y+2))).z
            if z1 > 1.5:
                hole = [(-2., 2., 0, 3.)] if -4 <= y < 4 else []
                wall(m, 'y', (y, y+4), (-.3, 0), (0, A1), [(max(a, y), min(b, y+4), c, d) for a, b, c, d in hole], 'deep', 'a', bare=.0)
                z = A1
                while z < z1-.5:
                    hh = min(z1-z, 4.2)
                    m.solid('Bulkhead', (-.3, y, z), (0, y+4, z+hh))
                    m.box((-.27, y, z), (0, y+4, z+hh), 'char', 'paint', 0.)
                    m.pan((-.27, y+2, z+hh/2), -Y, Z, 3.94, hh-.06, 'shell' if (int(y/4)+int(z/4)) % 2 else 'frost', 'shell', .07, .20)
                    z += hh
            y += 4
        m.box((-.60, -6.6, 13.2), (-.28, 6.6, 15.4), 'deep', 'shell', .10)
        m.print('c_hall', (-.60, 0, 14.3), -Y, Z, 12.4)
    # the balcony the watch sat on, bowed out over the nave and joined to the first tier's walks
    slab(m, (.0, 12.), (-IN+.36, IN-.36), A1)
    rail(m, (11.9, -5.), (11.9, 5.), A1)
    m.bar((12.05, -6.6, A1-.22), (12.05, 6.6, A1-.22), .16, .46, 'shell', 'shell', r=.06)
    m.box((12.10, -2.9, A1-.95), (12.22, 2.9, A1-.02), 'plumb', 'shell', .04)
    m.print('c_watch', (12.22, 0, A1-.48), Y, Z, 5.4)
    for s in (-1, 1):
        h.column(m, 10.4, s*5.4, 0, A1-T, .95)
        rail(m, (.4, s*6.5), (11.6, s*6.5), A1)
    for i in range(7):                                                          # the watch's long desk, a bow of screens
        a = (i-3)*17.
        with m.at((3.4+6.2*cos(a*pi/180), 9.0*sin(a*pi/180)*.62, A1), a-90+180):
            desk(m, 0, 0, 0, i in (1, 2, 4), 1.5)
    for y, t in ((-1.6, 30), (1.2, -20), (3., 80)):
        chair(m, 6.6, y, t+90, 'seatb', y > 2)
    with m.at((0, 0, A1)):
        with m.at((.35, 0, 0), 90):
            lockers(m, -5.6, -.52, 5, 'mint')
            shelves(m, 2.6, -.46, 2.0, 2.2, .6, 'shell', 'cabinet')
    m.light((6., 0, A1+4.), 'room', 16.)
    m.light((6., 0, 3.2), 'service', 11.)
    for s in (-1, 1):                                                           # coolant vessels, ringed and sweating
        for x in (3.0, 7.4):
            y = s*10.2
            m.solid('Machinery', (x-1.35, y-1.35, 0), (x+1.35, y+1.35, 9.4))
            m.lathe((x, y, 0), [(0, 1.7, 'kick', 'metal'), (.25, 1.7, 'kick', 'metal'), (.35, 1.45, 'plumb', 'metal'), (1.0, 1.5, 'frost'), (3.0, 1.5, 'frost'), (3.1, 1.62, 'brass', 'metal'), (3.35, 1.62, 'brass', 'metal'),
                                (3.45, 1.5, 'frost'), (6.2, 1.5, 'frost'), (6.3, 1.62, 'brass', 'metal'), (6.55, 1.62, 'brass', 'metal'), (6.65, 1.5, 'frost'), (8.2, 1.45, 'frost'), (9.0, 1.0, 'frost'), (9.4, .4, 'plumb', 'metal'), (9.5, 0, 'plumb', 'metal')], 'frost', n=28)
            m.box((x-.16, y-s*1.54-.05, 1.3), (x+.16, y-s*1.54+.05, 2.7), 'plumb', 'metal', .02)
            m.box((x-.08, y-s*1.60-.04, 1.4), (x+.08, y-s*1.60+.04, 2.1), (1., 1., 1.), 'glow', .01)
            m.pipe([(x, y, 9.4), (x, y, 11.2), (x+2., s*5.8, 11.8), (16., s*5.4, 11.8)], .20, 'frost', 'metal', 10)
    for s, kind in ((1, 'thaw'), (-1, 'things')):                                # the two rooms
        with m.at((0, 0, 0), 0) if s > 0 else m.at((12.6, 0, 0), 180):
            wall(m, 'x', (.3, 12.3), (13.0, 13.3), (0, 3.6), [(4.6, 7.2, 0, 2.6)], 'mint' if s > 0 else 'lilac')
            wall(m, 'x', (.3, 12.3), (25.0, 25.3), (0, 3.6), [], 'mint' if s > 0 else 'lilac')
            for c in ((.0, .3), (12.3, 12.6)):
                inner = c[0] > 1 if s > 0 else c[0] < 1
                wall(m, 'y', (13.0, 25.3), c, (0, 3.6), [(17.4, 19.6, 0, 2.6)] if inner else [], 'mint' if s > 0 else 'lilac')
            slab(m, (.0, 12.6), (13.0, 25.3), 4.0)
            m.box((4.0, 12.84, 2.72), (8.0, 13.02, 3.42), 'plumb', 'shell', .04)
            m.print('c_'+kind, (6., 12.84, 3.07), X, Z, 3.8)
            with m.at((.3, 13.3, 0)):
                if kind == 'thaw':
                    for u in (2.0, 5.6):
                        scanner(m, u, 9.4, 90)
                    counter(m, 7.6, 11., 8.4, tint='mint')
                    shelves(m, 8.0, 11.2, 1.5, 2.1, .6, 'white', 'medical')
                    for k in range(3):
                        chair(m, 1.0+k*.9, 1.0, 180, 'seatb', k == 1)
                    lockers(m, 9.8, 11.1, 3, 'mint')
                else:
                    for v in (3.0, 6.2):                                         # tables where bags were handed back
                        counter(m, 2.4, 9.4, v+1.2, .8, 'lilac')
                    lockers(m, .6, 11.1, 9, 'lilac')
                    lockers(m, 6.0, 11.1, 9, 'teal')
                    luggage(m, 3.0, 2.4, 6)
                    luggage(m, 9.2, 9.6, 6)
                m.light((6., 6., 3.1), 'room', 13.)


def carrier(sheet, pens):
    """The machine that fetched a sleeper from the racks: a portal on the nave's rails, stopped with a pod in its arms."""
    m = pens('carrier')
    x = 61.
    for s in (-1, 1):
        m.block('Machinery', (x-2.2, s*1.35-.45, 0), (x+2.2, s*1.35+.45, .8), 'orange', 'shell', .12)
        for a in (-1.5, 1.5):
            m.tube((x+a, s*1.35-.5, .32), (x+a, s*1.35+.5, .32), .32, 'steel', 'metal', 18, lip=.03)
        for i in range(8):
            m.box((x-2.1+i*.54, s*1.35-.47, .60), (x-1.86+i*.54, s*1.35+.47, .74), 'char', 'paint', .0)
        for a in (-1.1, 1.1):
            m.bar((x+a, s*1.35, .8), (x+a*.7, s*1.35, 10.6), .34, .46, 'shell', 'shell', r=.08)
            m.solid('Rib', (x+a-.25, s*1.35-.25, .8), (x+a+.25, s*1.35+.25, 10.6))
        for k in range(8):
            z = 1.4+k*1.15
            m.bar((x-1.05+.04*k, s*1.35, z), (x+1.05-.04*k, s*1.35, z+(1.0 if k % 2 else .1)), .09, .12, 'plumb', 'metal')
    m.block('Machinery', (x-1.4, -2.0, 10.4), (x+1.4, 2.0, 11.4), 'orange', 'shell', .14)
    m.lathe((x, 0, 11.4), [(0, 1.0, 'plumb', 'metal'), (.5, .9, 'plumb', 'metal'), (.6, .3, 'plumb', 'metal'), (1.0, .3, 'plumb', 'metal')], 'plumb', n=20)
    m.block('Machinery', (x-1.0, -1.0, 5.4), (x+1.0, 1.0, 6.6), 'orange', 'shell', .12)              # the lift, half way
    m.box((x+.98, -.5, 5.7), (x+1.06, .5, 6.3), (1., 1., 1.), 'alert', .02)
    for s in (-1, 1):
        m.bar((x-1.0, s*.55, 6.0), (x-3.2, s*.62, 5.8), .22, .28, 'steel', 'metal', r=.05)
        m.bar((x-3.2, s*.62, 5.8), (x-3.3, s*.5, 4.6), .18, .22, 'steel', 'metal', r=.05)
    with m.at((x-2.9, 0, 4.4), 90, 0, 14):
        pod(m, False, 'shut')
    m.pipe([(x+.8, .3, 5.4), (x+1.3, .5, 3.2), (x+.9, .9, 1.4), (x+2.6, 1.1, .06), (x+4.4, .4, .06)], .05, 'rubber', 'soft', 7)
    m.holds('cabinet', (x-2.2, 1.35, .5), -90)
    m.light((x+1.6, 0, 6.), 'service', 14.)


def lying(m, x, y, yaw, state='open', z=0.):
    """A pod on its back on the deck: cover, and something to search."""
    with m.at((x, y, z), yaw):
        m.solid('Pod', (-1.2, -.5, 0), (1.2, .5, .72))
        with m.at((-1.2, 0, 0), 90, 0, 0):
            with m.at((0, 0, 0), 0, 0, -90):                                    # its back on the floor
                pod(m, False, state)
        m.holds('pod', (0, -.5, .5))


def nave(sheet, pens):
    """What the crash threw into the nave, and the salvagers at the break with their winch."""
    m = pens('nave')
    for x, y, a, s in ((24., 2.0, 12, 'shut'), (31., -2.4, 74, 'open'), (45.5, 1.6, -28, 'open'), (47.4, 2.9, -20, 'shut'), (52.5, -2.8, 8, 'bare'), (76.5, 2.2, 50, 'open'),
                       (79., -1.6, 100, 'shut'), (84.5, 2.6, 5, 'open'), (86.2, -3.0, 160, 'bare'), (93., 6.6, 35, 'shut'), (90.5, -8.2, -60, 'open')):
        lying(m, x, y, a, s)
    for x, y, a in ((18.2, -3.4, 0), (40.5, -3.4, 0), (40.5, 3.4, 180), (66.8, -3.6, 0)):                 # benches for the people who came to look in
        sofa(m, x, y, 2.6, a, 'seatb')
    for x, y, n in ((26.5, -2.8, 5), (49., -.2, 4), (70.5, 2.8, 6)):
        luggage(m, x, y, n, .8)
    # the winch: an A-frame over the edge, its drum, and a sledge of pods ready to go
    with m.at((94.5, 0, 0)):
        for s in (-1, 1):
            m.bar((-2.0, s*1.8, 0), (2.6, s*.3, 5.4), .22, .22, 'amber', 'paint', r=.04)
            m.bar((3.2, s*1.8, 0), (2.6, s*.3, 5.4), .22, .22, 'amber', 'paint', r=.04)
            m.solid('Scaffold', (-2.2, s*1.8-.2, 0), (-1.2, s*1.8+.2, 1.6))
            m.solid('Scaffold', (2.9, s*1.8-.2, 0), (3.4, s*1.8+.2, 2.6))
        m.bar((2.6, -.7, 5.4), (2.6, .7, 5.4), .26, .26, 'steel', 'metal', r=.04)
        m.lathe((2.6, -.12, 5.0), [(0, .34), (.05, .34), (.08, .26), (.16, .26), (.19, .34), (.24, .34)], 'steel', 'metal', 18, Y)
        m.pipe([(-3.4, 0, .9), (2.4, 0, 5.3), (2.95, 0, 5.0), (2.98, 0, 1.6)], .03, 'steel', 'metal', 6)
        m.block('Machinery', (-5.0, -.9, 0), (-3.0, .9, 1.1), 'olive', 'paint', .06)
        m.lathe((-3.4, -.7, 1.0), [(0, .55), (.08, .55), (.12, .36), (1.28, .36), (1.32, .55), (1.4, .55)], 'steel', 'metal', 20, Y)
        m.tube((-4.6, .5, 1.1), (-4.6, .5, 1.9), .07, 'soot', 'metal', 10)
    for y, z in ((-4.6, 0.), (-5.75, 0.), (-5.2, .74)):
        lying(m, 95.4, y, 2+rnd.uniform(-5, 5), 'shut', z)
    for x, y, r_, w, c, a in ((88.4, 9.4, .8, .8, 'copper', 30), (91.8, 10.6, .65, .7, 'orange', 100), (96.6, 8.6, .7, .7, 'rubber', 10)):
        drum(m, x, y, r_, w, c, a)
    for x, y, a, t, o in ((89., 5.4, 20, 'olive', True), (92.6, 3.6, -15, 'orange', False), (97.2, -9.2, 80, 'olive', False), (87.4, -5.6, 5, 'steel', True), (82., 4.2, 90, 'orange', False)):
        crate(m, x, y, a, tint=t, open_=o)
    for x, y, a in ((91., 1.6, 60), (88.2, -10.4, 150), (81., -3.8, 90)):
        lamp(m, x, y, a)
    for _ in range(70):
        x, y, s = rnd.uniform(62, 98), rnd.uniform(-11, 11), rnd.uniform(.05, .3)
        with m.at((x, y, .03), rnd.random()*360, rnd.uniform(-12, 12)):
            m.box((-s, -s*.5, -.02), (s, s*.5, .02), rnd.choice(['shell', 'lilac', 'steel', 'frost', 'plumb', 'rust']), 'shell', .004)
    for i in range(18):
        m.loose((14+i*4.6, rnd.choice([-1, 1])*rnd.uniform(4.6, 6.0), .03))


def overhead(sheet, pens):
    """Coolant mains and the carrier's top rail under the vault, snapped where the roof went."""
    m = pens('overhead')
    for s in (-1, 1):
        x = 16.
        while x < 98:
            if not (62 < x < 80 and s < 0) and rnd.random() > h.stripped(x)*.7:
                m.tube((x, s*5.4, 11.8), (x+5.8, s*5.4, 11.8), .20, 'frost', 'metal', 12, ends=False)
                m.tube((x, s*5.4, 11.8), (x+.16, s*5.4, 11.8), .25, 'brass', 'metal', 12)
                t = h.hull(x+3, pi/2, True, 1.2)
                m.tube((x+3, s*5.4, 12.0), (x+3, s*5.4*.7, t.z-.6), .025, 'steel', 'metal', 5)
            elif rnd.random() < .7:
                m.pipe([(x, s*5.4, 11.8), (x+1.4, s*5.2, 11.4), (x+2., s*5.0, 9.6)], .18, 'frost', 'metal', 9)
            x += 5.8
    for i in range(4):                                                          # moon lamps: low light for people waking
        x = 14.+i*13.
        z = 15.4
        on = i < 3
        m.lathe((x, 0, z), [(-.5, 0), (-.45, .6), (-.2, 1.0), (.1, 1.1), (.4, .9), (.5, .3)], (1., 1., 1.) if on else 'bone', 'lamp' if on else 'shell', 24)
        m.lathe((x, 0, z+.1), [(0, 1.12), (.08, 1.3), (.16, 1.3), (.2, 1.1)], 'brass', 'metal', 24)
        m.tube((x, 0, z+.4), (x, 0, h.hull(x, pi/2, True, 1.).z), .03, 'steel', 'metal', 6)
        if on:
            m.light((x, 0, z-1.4), 'warm', 26.)


h.SHOTS = {
    'nave': ((13.5, 0, 6.6), (70, 0, 4.5), 20), 'floor': ((21, -4.2, 1.7), (64, 2.5, 4.), 20), 'break': ((99, -4., 2.0), (50, 2, 6), 20), 'bay': ((22.2, 15.6, 1.7), (21.5, 3, 1.9), 18),
    'tier': ((66, 18.6, 5.9), (30, 15.5, 5.6), 20), 'watch': ((1.6, -.6, 6.1), (14, 2, 5.0), 18), 'thaw': ((11.2, 14.4, 1.7), (2.5, 24, 1.0), 18), 'carrier': ((50, -4.4, 1.8), (61, .5, 5.4), 22),
    'outside': ((150, -52, 24), (60, 0, 8), 28), 'above': ((96, 60, 66), (54, 0, 4), 30)}


def main():
    fk.b1.bc.reset_scene()
    bpy.context.preferences.filepaths.save_version = 0
    sheet = prints()
    made, pens = h.start(sheet)
    deck(sheet, pens)
    h.vault(sheet, pens)
    for side in ('port', 'starboard'):
        racks(sheet, side, pens)
        tiers(sheet, side, pens)
    for f in (quiet_end, bridges, carrier, nave, overhead):
        f(sheet, pens)
    h.finish(sheet, made, 'cryo', 'The cryo hall of the LONG PATIENCE: metres, x toward the nose (and the break), y to port, z up from its deck.')


if __name__ == '__main__':
    main()
