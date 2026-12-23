"""The pen the LONG PATIENCE is drawn with: Harbour Front's (`fitkit.Pen`) with a frame to draw in, the ship's own
surfaces, and solids. What a player can touch is drawn and made solid by the same call, so the hitboxes are the
model's: `write_solids` saves them for the simulation (`vetf_map_hullfall::hub`), the model goes into the GLB.

Harbour Front's workshop is read from assets/maps/harbour_front, or from $VETF_HARBOUR while that is not on this branch."""
import os
import sys
from contextlib import contextmanager
from math import cos, pi, sin
from pathlib import Path
import numpy as np
from mathutils import Matrix, Vector
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
for p in (ROOT/'tools', Path(os.environ.get('VETF_HARBOUR', ROOT/'assets/maps/harbour_front'))):
    sys.path.insert(0, str(p))
import fitkit as fk
import vertex_tint  # noqa: F401  (the builders wire the tints with it)
from fitkit import C, clamp, noise

X, Y, Z = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))
C.update(fk.hexes(shell='efe7d8', shellb='e2d7c4', lilac='a49dc0', plumb='6d6590', kick='4b4a5c', bone='d8cdb9', teal='2b8a86', deep='1d5560',
                  orange='ee6f33', amber='f2b23c', brass='c79d52', seat='d9603a', seatb='2f7f86', floor='d9cfbd', floorb='c3b8a6',
                  inlay='3b8f8b', char='2b2a31', soot='4a4541', rust='9a5a36', leaf='5c8a4a', dead='8a7355', tarp='3f78a8', luggage='a8623c'))


class ShipPen(fk.Pen):
    solids, loot, lamps = [], [], []             # shared by every pen of a build
    wired = False                                # whether what is drawn hangs on a section's lever (the ship herself, not her pieces outside)

    def __init__(self, prints):
        super().__init__(prints)
        self.T = Matrix.Identity(4)

    @contextmanager
    def at(self, o, yaw=0., pitch=0., roll=0.):
        """Draws inside in a frame at o, turned (degrees) about z, then y, then x."""
        was = self.T
        r = Matrix.Rotation(yaw*pi/180, 4, 'Z') @ Matrix.Rotation(pitch*pi/180, 4, 'Y') @ Matrix.Rotation(roll*pi/180, 4, 'X')
        self.T = was @ Matrix.Translation(Vector(o)) @ r
        yield self
        self.T = was

    def face(self, pts, out, mat, tint, along=None, uv=None, k=1.):
        q = self.T.to_3x3()
        super().face([self.T @ Vector(p) for p in pts], q @ Vector(out), mat, tint, q @ Vector(along) if along is not None else q @ X, uv, k)

    # ---- solids, loot and light, in the frame drawn in
    def solid(self, role, lo, hi, rise=None, thick=None):
        lo, hi = [min(a, b) for a, b in zip(lo, hi)], [max(a, b) for a, b in zip(lo, hi)]
        q = self.T.to_3x3()
        self.solids.append(dict(role=role, lo=lo, hi=hi, rise=rise, thick=thick, o=tuple(self.T.translation), u=tuple(q @ X), v=tuple(q @ Y)))

    def solid_in(self, role, lo, hi, o, u, v):
        """A solid whose own frame (o, u, v) is given in the frame drawn in."""
        q = self.T.to_3x3()
        self.solids.append(dict(role=role, lo=lo, hi=hi, rise=None, thick=None, o=tuple(self.T @ Vector(o)), u=tuple(q @ Vector(u)), v=tuple(q @ Vector(v))))

    def splat(self, c, right, up, r, tint, mat='paint', n=9, seed=0., k=1., stretch=1., jag=.38):
        """A stain: an uneven patch lying on a surface."""
        c, a, b = Vector(c), Vector(right).normalized(), Vector(up).normalized()
        w = a.cross(b)
        q = [c+w*.004+(a*cos(i*2*pi/n)+b*stretch*sin(i*2*pi/n))*r*(1-jag+jag*abs(sin(i*2.7+seed*7.3))) for i in range(n)]
        self.n += 1
        self.face(q, w, mat, tint, a, k=k)

    def block(self, role, lo, hi, tint, mat='paint', r=.02, skip=''):
        """A bevelled box that is solid too."""
        self.solid(role, lo, hi)
        self.box(lo, hi, tint, mat, r, skip)

    def loose(self, p):
        self.loot.append(('loose', tuple(self.T @ Vector(p)), 0.))

    def lies(self, kind, p):
        """One bigger thing lying in the open, some matches: 'open_gun', 'open_gear' or 'open_part'."""
        self.loot.append((kind, tuple(self.T @ Vector(p)), 0.))

    def holds(self, kind, p, yaw=0.):
        """Somewhere to search: its front looks along -y of the frame, turned by yaw."""
        f = self.T.to_3x3() @ (Matrix.Rotation(yaw*pi/180, 3, 'Z') @ Vector((0, -1, 0)))
        self.loot.append((kind, tuple(self.T @ Vector(p)), float(np.degrees(np.arctan2(f.y, f.x)))))

    def light(self, p, kind='warm', reach=12.):
        self.lamps.append((kind, tuple(self.T @ Vector(p)), reach))

    def mains(self, at, reach=20., wire=0.):
        """The section's own lamps: dark until somebody throws its lever (kind `pw_...`, drawn in the 'sleep' surface)."""
        for p in at:
            p = Vector(p)
            self.light(p-Z*.3, 'pw_room', reach)
            if wire:
                self.tube(p+Z*.1, p+Z*wire, .014, 'rubber', 'soft', 4)
                self.lathe(p-Z*.12, [(0, 0, 'white', 'sleep'), (0, .24, 'white', 'sleep'), (.05, .26, 'plumb', 'metal'), (.16, .20, 'plumb', 'metal'), (.24, .05, 'plumb', 'metal'), (.24, 0, 'plumb', 'metal')], 'plumb', 'metal', 14)

    # ---- the ship's own parts
    def pan(self, c, right, up, w, h, tint, mat='shell', deep=.035, ch=.03, k=1.):
        """A moulded panel standing `deep` off a wall, its edges rolled back: the ship's lining is made of these."""
        c, a, b = Vector(c), Vector(right).normalized(), Vector(up).normalized()
        n = a.cross(b)
        w, h = w/2, h/2
        ch = min(ch, w*.4, h*.4)
        base = [c-a*w-b*h, c+a*w-b*h, c+a*w+b*h, c-a*w+b*h]
        top = [c-a*(w-ch)-b*(h-ch), c+a*(w-ch)-b*(h-ch), c+a*(w-ch)+b*(h-ch), c-a*(w-ch)+b*(h-ch)]
        top = [p+n*deep for p in top]
        self.n += 1
        self.face(top, n, mat, tint, a, k=k)
        for i, e in enumerate((-b, a, b, -a)):
            j = (i+1) % 4
            self.face([base[i], base[j], top[j], top[i]], e+n*.6, mat, tint, a, k=k*(.80 if i == 0 else 1.12 if i == 2 else .95))

    def lathe(self, o, rings, tint, mat='shell', n=16, axis=Z):
        """A turned body: (height, radius[, tint[, mat]]) from the bottom up."""
        q = Vector(axis).to_track_quat('Z', 'Y')
        o = Vector(o)
        d = [q @ Vector((cos(i*2*pi/n), sin(i*2*pi/n), 0)) for i in range(n)]
        ax = q @ Z
        for g, h in zip(rings, rings[1:]):
            t, m = (h[2] if len(h) > 2 and h[2] else tint), (h[3] if len(h) > 3 else mat)
            self.n += 1
            for i in range(n):
                u, v = d[i], d[(i+1) % n]
                p = [o+ax*g[0]+u*g[1], o+ax*g[0]+v*g[1], o+ax*h[0]+v*h[1], o+ax*h[0]+u*h[1]]
                p = [s for i_, s in enumerate(p) if (s-p[i_-1]).length > 1e-5]
                if len(p) > 2:
                    self.face(p, (u+v)*(h[0]-g[0])+ax*2*(g[1]-h[1]), m, t, ax if abs(h[0]-g[0]) > .01 else u)

    def strip(self, a, b, w, up, mat='glow', tint=(1., 1., 1.), deep=.02):
        self.bar(a, b, w, deep, tint, mat, up=up, r=.004)


def wall_pieces(along, z, holes):
    """The parts of a wall round its openings (a0, a1, z0, z1), as `vetf_map_hullfall::kit::wall_pieces` cuts them."""
    cuts = sorted({along[0], along[1], *[min(max(v, along[0]), along[1]) for h in holes for v in h[:2]]})
    out = []
    for a, b in zip(cuts, cuts[1:]):
        if b-a < 1e-4:
            continue
        m = (a+b)/2
        c = z[0]
        for g0, g1 in sorted((max(h[2], z[0]), min(h[3], z[1])) for h in holes if h[0] < m < h[1]):
            if g0 > c+1e-4:
                out.append((a, b, c, g0))
            c = max(c, g1)
        if c < z[1]-1e-4:
            out.append((a, b, c, z[1]))
    return out


def surfaces():
    """Harbour Front's paint, metal, wood and cloth, and the ship's two: moulded lining and deck tile."""
    n, s = 512, (512, 512)
    keep = ('paint', 'metal', 'wood', 'soft', 'glass', 'lamp', 'glow', 'alert')
    mats = {k: v for k, v in fk.materials(512).items() if k in keep}
    f = lambda a, b=None: noise(s, max(2, round(fk.TILE/a)), max(2, round(fk.TILE/(b or a))))-.5
    grit = fk.rng.random(s, dtype='f')-.5
    one = np.ones(3, 'f')
    # lining: a satin moulding, smudged at hand height, hairline scratches, a few knocks through to the grey under it
    chip = clamp((f(.03)*.6+f(.07)*.5+.15*grit+.3*f(.5)-.50)*16)
    smear, hair = f(.7)*.6+f(.25)*.4, clamp((f(.5, .006)-.36)*9)
    t = .945+.075*smear+.012*grit-.34*chip-.07*hair
    mats['shell'] = fk.surface('ship_lining', t[:, :, None]*np.array((1., .995, .985), 'f'), .03*grit+.10*f(.10)-.8*chip-.1*hair, .34+.20*smear+.35*chip+.1*hair, .02+0*t)
    # deck: cast tiles of one metre with a rubber joint, speckled, worn along the middle
    y, x = np.indices(s, dtype='f')*fk.TILE/n
    e = np.minimum(np.minimum(x % 1, 1-x % 1), np.minimum(y % 1, 1-y % 1))
    joint = clamp((.009-e)*300)
    speck = clamp((f(.012)-.27)*20)-.8*clamp((f(.018)-.30)*20)
    tone = np.array([[.02, -.02], [-.025, .015]], 'f')[y.astype(int) % 2, x.astype(int) % 2]
    t = .90+tone+.10*smear+.05*speck+.02*grit-.55*joint
    mats['deck'] = fk.surface('ship_deck', t[:, :, None]*one, .06*speck+.04*grit-1.5*joint, .42+.25*smear+.35*joint, 0*t)
    # worn lining: for what the crash and a year of weather got at. Chips through to primer and metal, runs, handling
    drip = clamp((f(.045, .9)+.35*f(.4)-.20)*3.2)
    bare = clamp((f(.035)*.55+f(.11)*.45+f(.5)*.45+.12*grit-.385)*16)
    rub = clamp((f(.6)*.8+f(.05, .02)*.5-.22)*3)
    t = .90+.13*smear-.24*drip+.02*grit-.09*rub
    rgb = t[:, :, None]*np.array((1., .985, .96), 'f')*(1-bare[:, :, None])+bare[:, :, None]*np.array((.50, .52, .60), 'f')*(1+.3*f(.05)[:, :, None])
    mats['worn'] = fk.surface('ship_worn', rgb, .04*grit+.10*f(.10)-.9*bare, .46+.22*smear+.18*drip-.12*bare, .55*bare)
    # tread plate under grime, still wet in places
    u, v = (x*7.5) % 1-.5, (y*7.5) % 1-.5
    odd = ((x*7.5).astype(int)+(y*7.5).astype(int)) % 2 == 0
    bump = clamp((.10-np.abs(np.where(odd, u-v, u+v)))*14)*clamp((.42-np.abs(np.where(odd, u+v, u-v)))*14)
    seam = clamp((.012-np.minimum(np.minimum(x, fk.TILE-x), np.minimum(y, fk.TILE-y)))*260)
    mud, wet = clamp((smear+.25*f(.09)-.04)*3.4), clamp((f(.8)*.7+f(.3)*.4-.12)*5)
    t = .80+.16*bump-.34*mud*(1-.55*bump)-.55*seam+.04*grit
    mats['plate'] = fk.surface('ship_plate', t[:, :, None]*(np.array((1., 1., 1.), 'f')-mud[:, :, None]*np.array((.0, .07, .18), 'f')), .9*bump-1.4*seam+.05*grit, clamp(.50+.30*mud-.38*wet), .35*(1-mud))
    # a lamp with no power: the game lights it, by this name, when somebody throws the section's lever
    mats['sleep'] = fk.b1.bc.material('Ship_sleep', (.42, .40, .46), .35)
    # standing water
    mats['water'] = fk.surface('ship_water', one*(.95+.10*f(.6)[:, :, None]), 1.1*f(.55, .30)+.5*f(.18), .045+0*x, 0*x)
    return mats


def num(v):
    return f'{round(float(v), 3)+0.:g}'


def vec(v):
    return '('+', '.join(num(c) for c in v)+')'


def write_solids(path, pen, script, note):
    """The solids, places to search and lamps as RON, for the simulation and the art."""
    out = [f'// Written by {script}: do not edit. {note}', '(', '    solids: [']
    for s in pen.solids:
        slab = f', slab: (rise: {s["rise"]}, thick: {num(s["thick"])})' if s['rise'] else ''
        turned = '' if (Vector(s['u'])-X).length+(Vector(s['v'])-Y).length < 1e-6 else f', u: {vec(s["u"])}, v: {vec(s["v"])}'
        if turned:                                  # a turned solid keeps five digits of its axes
            f5 = lambda v: '('+', '.join(f'{round(c, 5)+0.:g}' for c in v)+')'
            turned = f', u: {f5(s["u"])}, v: {f5(s["v"])}'
        o = '' if Vector(s['o']).length < 1e-6 else f', o: {vec(s["o"])}'
        out.append(f'        (role: {s["role"]}, lo: {vec(s["lo"])}, hi: {vec(s["hi"])}{slab}{o}{turned}),')
    out += ['    ],', '    // what can be searched (its front looks along `yaw_deg`), and where something can lie loose', '    loot: [']
    out += [f'        (kind: "{k}", at: {vec(p)}, yaw_deg: {num(y)}),' for k, p, y in pen.loot]
    out += ['    ],', '    lamps: [']
    out += [f'        (kind: "{k}", at: {vec(p)}, reach_m: {num(r)}),' for k, p, r in pen.lamps]
    out += ['    ],', ')', '']
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    Path(path).write_text('\n'.join(out), encoding='utf-8', newline='\n')


def slim(path):
    """Rewrites a GLB with its vertex colours in bytes instead of floats: a tenth off the file, nothing off the look."""
    import json
    import struct
    b = Path(path).read_bytes()
    n = struct.unpack('<I', b[12:16])[0]
    j, body = json.loads(b[20:20+n]), b[28+n:]
    tints = {p['attributes']['COLOR_0'] for m in j['meshes'] for p in m['primitives'] if 'COLOR_0' in p['attributes']}
    views = {j['accessors'][a]['bufferView']: a for a in tints if j['accessors'][a]['componentType'] == 5126}
    out = bytearray()
    for i, v in enumerate(j['bufferViews']):
        o = v.get('byteOffset', 0)
        d = body[o:o+v['byteLength']]
        if i in views:
            a = j['accessors'][views[i]]
            c = np.frombuffer(d, '<f4').reshape(a['count'], -1)[:, :3]
            d = np.hstack([np.round(np.clip(c, 0, 1)*255), np.full((len(c), 1), 255)]).astype('u1').tobytes()
            a.update(componentType=5121, type='VEC4', normalized=True)
            a.pop('min', None), a.pop('max', None)
        out += b'\0'*(-len(out) % 4)
        v['byteOffset'], v['byteLength'] = len(out), len(d)
        out += d
    out += b'\0'*(-len(out) % 4)
    j['buffers'][0]['byteLength'] = len(out)
    t = json.dumps(j, separators=(',', ':')).encode()
    t += b' '*(-len(t) % 4)
    Path(path).write_bytes(struct.pack('<4sIII4s', b'glTF', 2, 28+len(t)+len(out), len(t), b'JSON')+t+struct.pack('<I4s', len(out), b'BIN\0')+out)
