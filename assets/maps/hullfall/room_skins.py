"""Surface sheets for the ship's rooms, each painted for the one wall or floor it lies on (the harbour's method,
game/docs PREMIUM_ROOMS). A sheet is laid out in metres and knows what stands there: the water ran out of that hole in the
ceiling, hands darkened the panel beside that door, the trolley wore that lane. Colour, relief, gloss and metal come out of
the same masks. Plain numpy, no Blender: `python <room>.py out_dir` writes them as pictures.

The pen, letters and enamel are the harbour's skins.py; the ship's walls, floor and ceiling are hers.
"""
import numpy as np

# colours as the eye sees them (sRGB), shared with the Cold Chain cabin
INK = (.054, .155, .211)
MILK = (.934, .946, .859)
SEA = (.216, .781, .794)
SUN = (.978, .71, .227)
HEAT = (1., .42, .168)
CHALK = (.88, .859, .76)
YELLOW = (.95, .63, .115)
CHARCOAL = (.073, .082, .084)
RUST = (.52, .245, .095)
STEEL = (.47, .475, .47)

# hand-cut stencil letters, seven rows of five
FONT = {
    '0': [14, 17, 17, 17, 17, 17, 14], '1': [4, 12, 4, 4, 4, 4, 14], '2': [30, 1, 1, 14, 16, 16, 31],
    '3': [30, 1, 1, 14, 1, 1, 30], '4': [2, 6, 10, 18, 31, 2, 2], '5': [31, 16, 16, 30, 1, 1, 30],
    '6': [14, 16, 16, 30, 17, 17, 14], '7': [31, 1, 2, 4, 8, 8, 8], '8': [14, 17, 17, 14, 17, 17, 14],
    '9': [14, 17, 17, 15, 1, 1, 14], 'A': [14, 17, 17, 31, 17, 17, 17], 'B': [30, 17, 17, 30, 17, 17, 30],
    'C': [15, 16, 16, 16, 16, 16, 15], 'D': [30, 17, 17, 17, 17, 17, 30], 'E': [31, 16, 16, 30, 16, 16, 31],
    'F': [31, 16, 16, 30, 16, 16, 16], 'G': [15, 16, 16, 19, 17, 17, 15], 'H': [17, 17, 17, 31, 17, 17, 17],
    'I': [14, 4, 4, 4, 4, 4, 14], 'J': [7, 2, 2, 2, 2, 18, 12], 'K': [17, 18, 20, 24, 20, 18, 17],
    'L': [16, 16, 16, 16, 16, 16, 31], 'M': [17, 27, 21, 17, 17, 17, 17], 'N': [17, 25, 25, 21, 19, 19, 17],
    'O': [14, 17, 17, 17, 17, 17, 14], 'P': [30, 17, 17, 30, 16, 16, 16], 'Q': [14, 17, 17, 17, 21, 18, 13],
    'R': [30, 17, 17, 30, 20, 18, 17], 'S': [15, 16, 16, 14, 1, 1, 30], 'T': [31, 4, 4, 4, 4, 4, 4],
    'U': [17, 17, 17, 17, 17, 17, 14], 'V': [17, 17, 17, 17, 17, 10, 4], 'W': [17, 17, 17, 17, 21, 27, 17],
    'X': [17, 17, 10, 4, 10, 17, 17], 'Y': [17, 17, 10, 4, 4, 4, 4], 'Z': [31, 1, 2, 4, 8, 16, 31],
    '-': [0, 0, 0, 31, 0, 0, 0], '+': [0, 4, 4, 31, 4, 4, 0], '.': [0, 0, 0, 0, 0, 12, 12], ' ': [0]*7,
}


def clamp(a):
    return np.clip(a, 0, 1)


def tint(rgb, mask, target):
    for k in range(3):
        rgb[:, :, k] += (target[k]-rgb[:, :, k])*mask


def stamp(x, y, x0, y0, w, h, text):
    cols = len(text)*6
    bits = np.array([[(FONT[ch][i] >> (5-j)) & 1 for ch in text for j in range(6)] for i in range(7)], dtype=bool)
    u, v = (x-x0)*(cols/w), (1-(y-y0)/h)*7
    ok = (u >= 0) & (v >= 0) & (u < cols) & (v < 7)
    return ok & bits[v.astype('i').clip(0, 6), u.astype('i').clip(0, cols-1)] & (abs(v-3.52) > .065)


def outside(x, y, box):
    """How far each point lies outside a box (x0, y0, x1, y1), in metres; 0 inside."""
    x0, y0, x1, y1 = box
    return np.hypot(np.maximum(np.maximum(x0-x, x-x1), 0), np.maximum(np.maximum(y0-y, y-y1), 0))


def inside(x, y, box):
    """How deep each point lies in a box, negative outside."""
    x0, y0, x1, y1 = box
    return np.minimum.reduce([x-x0, x1-x, y-y0, y1-y])


class Sheet:
    """w by h metres at `px` pixels a metre; x runs right, y up (a wall) or north (a floor)."""

    def __init__(s, name, w, h, px, seed, x0=0., y0=0.):
        s.name, s.w, s.h, s.rng = name, w, h, np.random.default_rng(seed)
        s.shape = (max(8, round(h*px)), max(8, round(w*px)))
        i, j = np.indices(s.shape, dtype='f')
        s.x, s.y = x0+(j+.5)*(w/s.shape[1]), y0+(i+.5)*(h/s.shape[0])
        s.grain = s.rng.random(s.shape, dtype='f')-.5
        s.height, s.rough, s.metal = (np.zeros(s.shape, 'f') for _ in range(3))
        s.rgb = np.zeros((*s.shape, 3), 'f')
        s.wear = np.ones(s.shape, 'f')

    def n(s, a, b=None):
        """Soft noise in cells of a by b metres, -.5 to .5."""
        nx, ny = max(1, round(s.w/a)), max(1, round(s.h/(b or a)))
        g = s.rng.random((ny+1, nx+1), dtype='f')

        def axis(cells, size):
            t = np.arange(size, dtype='f')*(cells/size)
            i = t.astype('i')
            f = t-i.astype('f')
            return i, f*f*(3-2*f)
        i, f = axis(ny, s.shape[0])
        p = g[i]+(g[i+1]-g[i])*f[:, None]
        i, f = axis(nx, s.shape[1])
        return p[:, i]+(p[:, i+1]-p[:, i])*f-.5

    def base(s, shade, colour):
        s.rgb[:] = np.asarray(shade, 'f')[..., None]*np.asarray(colour, 'f')

    def paint(s, mask, colour, thick=.08, gloss=None, over=1.):
        """A coat of paint that has worn as this sheet wears."""
        a = clamp(mask*s.wear*over)
        tint(s.rgb, a, colour)
        s.height += a*thick
        if gloss is not None:
            s.rough += (gloss-s.rough)*a*.8

    def stain(s, mask, colour):
        tint(s.rgb, clamp(mask), colour)

    def bare(s, mask, colour=STEEL, depth=.3, metal=.55, rough=.42):
        """Paint gone: a dent, another colour, another gloss."""
        a = clamp(mask)
        tint(s.rgb, a*.86, colour)
        s.height -= a*depth
        s.metal += (metal-s.metal)*a
        s.rough += (rough-s.rough)*a

    def drip(s, x, top, length, width, colour, strength=.6, lean=0.):
        """A run of dirt or rust down a wall from (x, top)."""
        d = top-s.y
        w = width*(1.15-.6*clamp(d/length))
        m = clamp((w-abs(s.x-x-lean*d-.016*s.slow))/(w*.6))*clamp(d*60+.2)*clamp(1-d/length)
        tint(s.rgb, m*strength*clamp(.75+1.3*s.run), colour)
        s.rough += .1*m

    def out(s):
        gy, gx = np.gradient(s.height)
        nrm = np.dstack((-gx, -gy, np.ones_like(gx)))
        nrm /= np.linalg.norm(nrm, axis=-1, keepdims=True)
        orm = np.dstack((np.ones_like(gx), clamp(s.rough), clamp(s.metal)))
        return dict(name=s.name, albedo=clamp(s.rgb), relief=.5+.5*nrm, surface=orm, size=(s.w, s.h))


def puddle(s, u, v, r, wash, fleck):
    """Where water stood: no round edge, dried back in tongues."""
    a = s.rng.uniform(0, 3.14)
    p, q = (s.x-u)*np.cos(a)+(s.y-v)*np.sin(a), -(s.x-u)*np.sin(a)+(s.y-v)*np.cos(a)
    d = np.hypot(p*.72, q*1.25)
    return clamp((r*.8-d+1.5*r*s.n(r*.8)+.9*r*s.n(r*.3)+.5*wash+.2*fleck)*2.6)*clamp((r*1.9-d)*3)


def enamel(name, colour, brushed=False, seed=8, size=1.84, px=278):
    """A coat to lay over furniture at one scale: scratches, smears, a chipped edge now and then."""
    s = Sheet(name, size, size, px, seed)
    stain, smear = s.n(.115), s.n(.044, .26)
    streak, grit = s.n(.26, .0042), s.n(.0093)
    wear = clamp((grit*.61+s.grain*.42+smear*.19-.385)*9)
    x, y = s.x/size, s.y/size
    for _ in range(32):
        a, c = s.rng.random(2)*.82+.09
        d, t = x-a, s.rng.random()*.071+.012
        wear = np.maximum(wear, clamp((.0018-abs(y-c+d*s.rng.uniform(-.45, .45)))*700)*clamp((t-abs(d))/t)*clamp(grit*1.3+.64))
    if brushed:
        s.base(1.+.138*streak+.09*s.grain+.093*stain+.097*smear, colour)
        s.rough[:] = .312+.17*streak+.146*stain+.192*smear+.211*wear
        s.height[:] = .088*streak+.036*s.grain-.194*wear
        s.metal[:] = .76
    else:
        s.base(.97+.056*s.grain+.081*stain+.057*smear, colour)
        s.rough[:] = .393+.16*s.grain+.136*stain+.159*smear+.129*wear
        s.height[:] = .047*s.grain+.033*grit-.286*wear
        s.metal[:] = .15
    s.stain(wear*(.33 if brushed else .62), (.249, .264, .258))
    return s.out()



def wood(name, colour, seed=9, size=1.2, px=220, across=6):
    """Boards along x with a grain, worn along their edges and ringed by glasses."""
    s = Sheet(name, size, size, px, seed)
    row = (s.y/size*across).astype('i')
    tone = s.rng.uniform(-.10, .08, across+1)[row]
    grain = s.n(.42, .008)*.6+s.n(.16, .004)*.4
    figure = np.sin((s.y+.05*s.n(.5, .09))*150+s.rng.uniform(0, 6, across+1)[row])*.5
    fleck, wash = s.n(.02)*.5+.2*s.grain, s.n(.3)
    gap = np.abs((s.y/size*across) % 1-.5)
    s.base(.96+tone+.26*grain+.07*figure+.07*wash, colour)
    s.rough[:] = .46+.18*grain+.12*wash
    s.height[:] = .3*grain-1.2*clamp((gap-.488)*90)
    s.stain(clamp((gap-.486)*90), (.08, .05, .04))
    s.stain(.5*clamp((grain+fleck-.33)*6), (.13, .08, .05))
    for _ in range(9):
        u, v, r = s.rng.uniform(.1, size-.1), s.rng.uniform(.1, size-.1), s.rng.uniform(.03, .045)
        s.stain(.30*clamp((.0026-abs(np.hypot(s.x-u, s.y-v)-r))*500)*clamp(.6+3*fleck), (.10, .06, .04))
    s.stain(clamp((s.n(.013)-.36)*9)*.5, (.60, .50, .38))
    return s.out()


def plates(name, rows, cols, tiles, cell=(480, 192)):
    """One atlas of enamel signs and labels. tiles: (big words, small words, ground, letters, line, extras)."""
    w, h = cell
    atlas = np.zeros((rows*h, cols*w, 3), 'f')
    y, x = np.indices((h, w), dtype='f')
    x, y = x/w, y/h
    for i, (major, minor, ground, letters, line, extra) in enumerate(tiles):
        r, c = divmod(i, cols)
        t = atlas[r*h:(r+1)*h, c*w:(c+1)*w]
        t[:] = ground

        def rect(u, v, a, b, col):
            t[round(h*v):round(h*(v+b)), round(w*u):round(w*(u+a))] = col

        def label(u, v, a, b, text, col):
            t[stamp(x, y, u, v, a, b, text)] = col
        if extra == 'form':
            rect(.032, .796, .936, .166, INK)
            label(.059, .819, min(.55, .062*len(major)), .108, major, MILK)
            label(.66, .826, min(.3, .036*len(minor)), .083, minor, SEA)
            for k in range(6):
                v = .674-.095*k
                rect(.069, v, .147+.05*((k+i) % 3), .032, INK)
                rect(.364, v, .121+.092*((k*2+i) % 4), .026, INK)
                rect(.809, v, .114, .032, INK)
                rect(.056, v-.034, .889, .009, (.61, .62, .569))
            continue
        if extra == 'big':
            label(.5-.09*len(major), .15, .18*len(major), .7, major, letters)
            continue
        rect(.034, .079, .014, .842, line)
        label(.083, .392, min(.851, len(major)*.179), .446, major, letters)
        label(.087, .132, min(.56 if extra == 'bars' else .838, len(minor)*.054), .134, minor, line)
        if extra == 'hazard':
            for k in range(-2, 14):
                u = (x*w+y*h*.8)/w
                t[(y > .90) & (abs((u*13) % 1-.5) < .25)] = letters
        if extra == 'bars':
            for k in range(14):
                rect(.68+.018*k, .098, .006+.003*(k % 3), .181, letters)
    return dict(name=name, albedo=atlas, relief=None, surface=(.44, .13), size=(cols, rows))

# ------------------------------------------------------------------------------------------------ the ship's own
SHELL = (.80, .80, .765)
TEAL = (.10, .335, .345)
CORAL = (.88, .36, .27)
SOOT = (.055, .055, .06)
SILT = (.40, .335, .25)


def rounded(x, y, box, r):
    """How deep each point lies in a box with round corners, negative outside."""
    x0, y0, x1, y1 = box
    dx, dy = abs(x-(x0+x1)/2)-(x1-x0)/2+r, abs(y-(y0+y1)/2)-(y1-y0)/2+r
    return r-np.hypot(np.maximum(dx, 0), np.maximum(dy, 0))-np.minimum(np.maximum(dx, dy), 0)


def liner(name, w, h, seams=(), holes=(), gone=(), stands=(), hands=(), leaks=(), soot=(), words=(), rails=(), seed=1, px=140,
          dado=1.0, accent=TEAL, low=0., shell=SHELL, band=CORAL):
    """One wall of a cabin in a passenger ship: moulded panels with round corners set in dark joints, a deeper colour below
    the rail. x from its left as one looks at it, y from its floor.

    seams: where the panels meet (x); holes: doors and windows, gone: panels torn off (x0, x1, z0, z1); stands: what stands
    or hangs there; hands: (x, z); leaks: (x, z, length, width) water came down; soot: (x, z, r); low: how far silt stood."""
    s = Sheet(name, w, h, px, seed)
    x, y = s.x, s.y
    fleck = s.n(.032, .026)*.51+.23*s.grain+.39*s.n(.071, .064)
    wash = s.n(.3, .55)*.48+s.n(.86, 1.3)*.65
    s.slow, s.run = s.n(.4, .35), s.n(.062, .73)*.65+s.n(.21, .56)*.49
    # which panel, and how deep in it
    xs = sorted({0., w, *seams})
    deep = np.full(s.shape, -1., 'f')
    tone = np.zeros(s.shape, 'f')
    for a, b in zip(xs, xs[1:]):
        for lo, hi in ((.0, dado), (dado, h-.42), (h-.42, h)):
            d = rounded(x, y, (a+.006, lo+.006, b-.006, hi-.006), .055)
            tone[d > 0] = s.rng.uniform(-.028, .02)
            deep = np.maximum(deep, d)
    joint = clamp(-deep*170+.4)
    lip = clamp((.014-abs(deep-.012))*110)
    s.rough[:] = .42+.10*s.grain+.16*wash
    s.metal[:] = .05
    shade = 1.+tone+.06*wash+.045*fleck+.022*s.grain+.07*lip*(y > 0)+.05*s.run
    shade -= .17*np.exp(-y*5)+.16*np.exp(-(h-y)*5)+.14*np.exp(-np.minimum(x, w-x)*6)
    under = y < dado
    s.rgb[:] = np.where(under[:, :, None], np.array(accent, 'f'), np.array(shell, 'f'))*shade[:, :, None]
    s.height[:] = .05*s.grain+.05*fleck+3.2*clamp(deep*26)
    s.wear = clamp(1.15+1.7*fleck+.5*wash)
    stripe = (y > dado+.075) & (y < dado+.115) & (deep > .004)
    s.paint(stripe, band, .05)
    s.stain(joint, INK)
    s.rgb *= (1-.55*joint)[..., None]
    # the screws at the panels' corners, two of them weeping
    for a, b in zip(xs, xs[1:]):
        for z in (.09, dado-.09, dado+.21, h-.51):
            for u in (a+.075, b-.075):
                d = np.hypot(x-u, y-z)
                s.stain(clamp((.0095-d)*400), (.30, .33, .34))
                s.height -= .8*clamp((.0095-d)*300)
                if s.rng.random() < .16:
                    s.drip(u, z, s.rng.uniform(.08, .3), .008, RUST, .5)
    for u, z, r in soot:                                        # smoke licked up from here
        d = np.hypot((x-u)*1.5, np.where(y > z, (y-z)*.62, (z-y)*2.2))
        m = clamp((r-d+.32*r*wash*2+.2*s.run+.05*fleck)*(2.6/r))
        s.stain(.9*m, SOOT)
        s.rough += .3*m
        s.bare(clamp((r*.42-d+.5*wash*r+.25*fleck)*9)*.8, (.34, .27, .22), .35, .1, .8)      # blistered off
    for a, b, c, d in stands:
        o = outside(x, y, (a, c, b, d))
        s.stain(.46*np.exp(-o*8)*(o > 0)+.34*(o == 0), INK)
        s.stain(.34*clamp((.045-abs(y-d-.03))*40)*(x > a)*(x < b), (.62, .58, .48))
        if c > .3:
            for u in (a+.06, b-.06):
                s.drip(u, c+.02, s.rng.uniform(.14, .42), .010, RUST, .45)
    for a, b in rails:                                          # a hand rail: the wall behind it is polished by sleeves
        m = clamp((.13-abs(y-dado+.09))*9)*clamp((x-a)*8)*clamp((b-x)*8)
        s.rough -= .16*m
        s.stain(.22*m*clamp(.6+wash+fleck), (.38, .36, .30))
    for a, b, c, d in list(holes)+list(gone):
        o = outside(x, y, (a, c, b, d))
        s.stain(.30*np.exp(-o*9), INK)
        for u in s.rng.uniform(a, b, 5 if c > .1 else 0):
            s.drip(u, c-.03, s.rng.uniform(.2, .8), s.rng.uniform(.008, .022), (.30, .27, .2), .5)
    for a, b, c, d in gone:                                     # torn off: what is left has its edge cracked and bare
        o = outside(x, y, (a, c, b, d))
        s.bare(clamp((.035-o+.05*fleck+.03*wash)*40), (.52, .54, .53), .5, .3, .5)
    for u, v in hands:
        d = np.hypot((x-u)*1.25, y-v)
        s.stain(.30*clamp((.32-d+.45*wash+.2*s.run+.12*fleck)*3), (.36, .31, .24))
        s.rough -= .12*clamp((.26-d)*5)
        s.bare(clamp((.075-d+.10*fleck)*16)*.7, STEEL, .1)
    for u, z, l, wd in leaks:                                   # a broken line above: a broad tongue, its rim dried brown
        t = clamp((z-y)/l)
        half = wd*(.42+.35*t)+.05*wash+.05*s.run
        m = clamp((half-abs(x-u-.08*s.slow*t*4))*14)*(y < z)*clamp((l-(z-y)+.5*s.run+.2*wash)*5)
        rim = clamp((.022-abs(half-abs(x-u-.08*s.slow*t*4)))*60)*(y < z)*clamp((l-(z-y))*4)
        s.stain(.42*m*clamp(.7+1.6*s.run), (.36, .31, .19))
        s.stain(.5*rim, (.27, .19, .10))
        s.stain(.55*m*clamp((s.run+fleck*.8-.16)*5), (.15, .19, .12))                        # and mould took to it
        s.rough -= .18*m
    for u, v, a, b, text, col, op in words:
        s.paint(stamp(x, y, u, v, a, b, text), col, .05, None, op)
    # trolleys and boots, low; then a year's silt from the water that stood here
    for _ in range(int(w*2.4)):
        u, v, r = s.rng.uniform(0, w), s.rng.uniform(.14, .75), s.rng.uniform(.12, .55)
        s.stain(clamp((.004-abs(y-v-.03*(x-u)))*330)*clamp((r-abs(x-u))*9)*clamp(.45+2.4*fleck)*.6, (.75, .76, .70))
    rub = clamp((fleck+.14*s.run+.2*np.exp(-y*4)+.12*lip-.47)*11)
    s.bare(rub*.8, (.46, .47, .45), .16, .2, .55)
    if low:
        line = y-low-.02*wash-.012*fleck
        s.stain(.5*clamp(-line*9)*clamp(.75+wash), SILT)
        s.stain(.55*clamp((.010-abs(line))*130), (.24, .19, .13))
    s.stain(.5*clamp((.16-y+.2*s.run+.15*wash)*4), INK)
    return s.out()


def welded(name, w, h, base, zone=None, lanes=(), stands=(), wheels=(), spills=(), pools=(), feet=(), words=(), grit=(), seed=2, px=140):
    """A cabin's floor of welded sheet, coved up the walls: two metres wide, a bright thread in its joints.

    zone: a coloured field with round corners let into it (box, colour, its rim's colour); lanes: where people walk;
    wheels: ((x, y) points of a trolley's track); pools: water stood (x, y, r); feet: ((x, y, heading) prints);
    grit: glass and plaster fell here (x, y, r)."""
    s = Sheet(name, w, h, px, seed)
    x, y = s.x, s.y
    fleck = s.n(.032, .026)*.51+.23*s.grain+.39*s.n(.071, .064)
    wash = s.n(.3, .4)*.48+s.n(.9, 1.1)*.65
    chip = clamp((s.n(.017)-.24)*9)                             # the flakes pressed into the sheet
    chip2 = clamp((s.n(.015)-.27)*9)
    way = np.max([inside(x, y, r) for r in lanes], axis=0) if len(lanes) else -np.ones_like(x)
    trod = clamp(way*3)*clamp(.7+1.1*wash)
    s.base(.93+.07*wash+.05*fleck+.03*s.grain+.05*trod, base)
    s.stain(.35*chip, (.20, .26, .28))
    s.stain(.35*chip2, (.86, .84, .76))
    s.rough[:] = .50+.09*s.grain+.14*wash-.14*trod
    s.height[:] = .05*s.grain+.04*fleck+.22*s.n(.8, .5)
    s.metal[:] = .03
    if zone:
        box, col, rim = zone
        d = rounded(x, y, box, .42)
        s.wear = clamp(1.25+1.6*fleck+.4*wash)
        s.stain(clamp(d*160)*.94, np.array(col)*1.)
        s.rgb *= (1+clamp(d*160)*(.10*wash+.06*fleck-.10*chip+.12*chip2))[..., None]
        s.stain(clamp((.022-abs(d))*160), rim)
    seam = np.minimum(abs(x % 1.93-.965), 9.)
    s.stain(.7*clamp((.0035-seam)*400), (.23, .29, .30))
    s.height -= .5*clamp((.004-seam)*300)
    for u, v, a, b, text, col, op in words:
        s.paint(stamp(x, y, u, v, a, b, text), col, .04, None, op)
    silt = clamp((.5*wash+.35*s.n(1.6)+.18*fleck+.28-.75*clamp(way*2.4+.25))*1.9)
    edge = np.minimum.reduce([x, y, w-x, h-y])
    silt = np.maximum(silt, clamp((.24-edge+.2*wash)*3.2))
    for b in stands:                                            # and what stood on it kept it clean, or kept the mop off
        silt = np.maximum(silt, .95*np.exp(-outside(x, y, b)*6)*clamp(1.+.8*wash))
    s.stain(.58*silt, (.35, .30, .225))
    s.rough += .22*silt
    for u, v, a in feet:                                        # soles in the dust
        t, c = (x-u)*np.cos(a)+(y-v)*np.sin(a), -(x-u)*np.sin(a)+(y-v)*np.cos(a)
        sole = clamp((1-(t/.145)**2-(c/(.047+.012*t))**2)*5)*(abs(t+.045) > .012)
        s.stain(.5*sole*(.55+.45*(np.sin(t*330) > -.2)), (.62, .63, .58))
    for track in wheels:
        best = np.full(s.shape, 9., 'f')
        for (a, b), (c, d) in zip(track, track[1:]):
            l2 = (c-a)**2+(d-b)**2
            t = clamp(((x-a)*(c-a)+(y-b)*(d-b))/l2)
            best = np.minimum(best, np.hypot(x-a-t*(c-a), y-b-t*(d-b)))
        m = clamp((.013-abs(best-.27)+.006*fleck)*190)*clamp(.45+1.5*wash+fleck)
        s.stain(.62*m, (.07, .085, .09))
    for u, v, r in pools:
        m = puddle(s, u, v, r, wash, fleck)
        s.stain(.55*m, (.20, .175, .13))
        s.stain(.6*clamp((.10-abs(m-.12))*12)*(m > .01), (.17, .12, .075))
        s.rough -= .34*m
    for u, v, r, col in spills:
        d = np.hypot(x-u, (y-v)*1.2)
        m = clamp((r-d+.35*r*s.n(.09)*2+.02*fleck)*70)
        for _ in range(12):
            a, q = s.rng.uniform(0, 6.283), r*s.rng.uniform(1.1, 3.2)
            m = np.maximum(m, clamp((s.rng.uniform(.005, .018)-np.hypot(x-u-q*np.cos(a), y-v-q*np.sin(a)))*220))
        s.paint(m*.85, col, .1, .5)
    for u, v, r in grit:
        d = np.hypot(x-u, y-v)
        m = clamp((s.n(.013)-.17-.23*clamp(d/r))*14)*clamp((r*1.5-d)*3)
        s.stain(.85*m, (.70, .74, .72))
        s.height += .9*m
        s.rough -= .2*m
    for _ in range(int(w*h*1.4)):
        u, v = s.rng.uniform(0, w), s.rng.uniform(0, h)
        a, r = s.rng.uniform(0, 3.14), s.rng.uniform(.08, .5)
        t, c = (x-u)*np.cos(a)+(y-v)*np.sin(a), -(x-u)*np.sin(a)+(y-v)*np.cos(a)+.3*((x-u)**2+(y-v)**2)
        s.stain(clamp((.005-abs(c))*230)*clamp((r-abs(t))*9)*clamp(.5+2*fleck)*.55, (.08, .09, .095))
    return s.out()


def overhead(name, w, h, cuts_x, cuts_y, gone=(), leaks=(), soot=(), lamps=(), seed=3, px=110, shell=SHELL):
    """The ceiling from below: pressed panels with rows of small holes, stained where the lines above let go."""
    s = Sheet(name, w, h, px, seed)
    x, y = s.x, s.y
    fleck, wash = s.n(.032)*.6+.25*s.grain, s.n(.4)*.5+s.n(1.1)*.6
    deep = np.full(s.shape, -1., 'f')
    tone = np.zeros(s.shape, 'f')
    xs, ys = sorted({0., w, *cuts_x}), sorted({0., h, *cuts_y})
    for a, b in zip(xs, xs[1:]):
        for c, d in zip(ys, ys[1:]):
            q = rounded(x, y, (a+.006, c+.006, b-.006, d-.006), .05)
            tone[q > 0] = s.rng.uniform(-.03, .02)
            deep = np.maximum(deep, q)
    joint = clamp(-deep*170+.4)
    s.base(.95+tone+.07*wash+.04*fleck+.06*clamp((.014-abs(deep-.012))*110), shell)
    s.height[:] = .05*s.grain+3.*clamp(deep*26)
    s.rough[:] = .62+.08*s.grain
    hole = clamp((.0062-np.hypot((x+.02) % .04-.02, (y+.02) % .04-.02))*420)*(deep > .13)
    s.stain(.75*hole, INK)
    s.stain(joint, INK)
    for u, v, r in lamps:                                       # heat and dust round a lamp
        s.stain(.3*np.exp(-abs(np.hypot(x-u, y-v)-r)*9), (.42, .36, .25))
    for u, v, r in leaks:
        for k in (1., .72, .45):
            d = np.hypot(x-u, (y-v)*1.2)+.35*r*wash+.10*r*fleck
            s.stain(.30*clamp((r*k-d)*8), (.55, .43, .26))
            s.stain(.6*clamp((.02-abs(r*k-d))*50), (.33, .21, .10))
    for u, v, r in soot:
        m = clamp((r-np.hypot(x-u, y-v)+.5*r*wash+.1*fleck)*(2.4/r))
        s.stain(.92*m, SOOT)
    for a, b, c, d in gone:
        o = outside(x, y, (a, c, b, d))
        s.bare(clamp((.03-o+.04*fleck)*40), (.52, .54, .53), .5, .3, .5)
        s.stain(.3*np.exp(-o*8), INK)
    s.stain(.35*np.exp(-np.minimum.reduce([x, y, w-x, h-y])*6), INK)
    return s.out()
