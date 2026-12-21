"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/extraction/sites/sluice/sluice.py

The dike sluice where Landfall Valley's river leaves the map: wing walls, six piers, five lifting gates, the gate
bridge with its parapets and the gatehouse on the crest (build_map_data.py `sluice()`). Art only, and measured from
the collision itself: this script reads `collision.json` and stands every solid on the hull of the same name. It is
built square in the bridge's own frame (x along the deck, y upstream, z the map's) and turned to the map on export.
"""
from pathlib import Path
import json
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import site_kit as K

K.start(724007, 'SL')
from site_kit import *      # noqa: E402,F403  (after start(): the shared paints exist now)
from math import atan2

BLUE = np.array([.30, .42, .52], 'f')             # the river board's paint, as on the sluice house
WATERLINE = -3.1                                  # green to here: the downstream level is -3.7

# ------------------------------------------------------------------ the collision this stands on
HULLS = {}


def _walk(o):
    if isinstance(o, dict):
        n = o.get('name', '')
        if isinstance(n, str) and n.startswith('COL_sluice_') and 'vertices' in o and 'bldg' not in n and 'low' not in n:
            HULLS[n[4:]] = np.array(o['vertices'], 'd')
        else:
            for v in o.values():
                _walk(v)
    elif isinstance(o, list):
        for v in o:
            _walk(v)


_walk(json.loads((ROOT / 'game/assets/maps/extraction/collision.json').read_text()))
_b = HULLS['sluice_bridge']
P0 = _b[:, :2].mean(0)
YAW = atan2(_b[1, 1] - _b[0, 1], _b[1, 0] - _b[0, 0])
ORIGIN = (float(P0[0]), float(P0[1]), 0.0)


def local(v):
    """A design-frame point in the bridge's frame."""
    d = np.asarray(v, 'd')[:2] - P0
    return (d[0] * cos(YAW) + d[1] * sin(YAW), -d[0] * sin(YAW) + d[1] * cos(YAW), float(v[2]))


def bounds(name):
    pts = np.array([local(v) for v in HULLS[name]])
    return pts.min(0), pts.max(0)


def gate_sheet():
    """A lifting gate's skin plate, u = 2 m, v = sill to top (9.4 m): riveted strakes, rust towards the water, weed below it."""
    w, h = 512, 2048
    u, v = grid(w, h)
    tone = steps(cloud((h, w), 3, 8), 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = BLUE * (.84 + .2 * tone[:, :, None])
    seam = (np.minimum(v % .125, .125 - v % .125) < .0012) | (np.minimum(u % .5, .5 - u % .5) < .004)
    rivet = ((u * 16) % 1 < .16) & (abs((v % .125) - .012) < .0016)
    wet = clamp((.22 + .05 * cloud((h, w), 6, 3) - v) / .1)                               # v .12 is the waterline
    rust = clamp(cloud((h, w), 8, 30, 3) * 2.2 - 1.1 + .9 * wet) * clamp(1.4 - v * 1.2)
    paint(rgb, rust * .85, RUST)
    run = streaks(u, v, 10, 1.0, .5, .012)
    paint(rgb, run * .35, RUST * .9)
    paint(rgb, clamp((.13 + .02 * cloud((h, w), 8, 2) - v) / .03) * .85, (.16, .2, .13))
    paint(rgb, seam * .5, (.12, .16, .2))
    paint(rgb, rivet * .5, (.5, .56, .6))
    return pbr('Gate plate', rgb, -1.0 * seam + .8 * rivet, .5 + .35 * clamp(rust), .5 - .4 * clamp(rust))


def sign_sheet():
    white, red, navy = (238, 232, 214, 255), (176, 54, 38, 255), (44, 66, 88, 255)
    for k in range(5):
        board(f'g{k + 1}', 220, 220, white, [(str(k + 1), 150, navy, 22)], seed=10 + k, border=navy, grime=.35)
    board('name', 520, 120, white, [('DIKE SLUICE', 74, navy, 18)], seed=3, border=navy, grime=.35)
    board('order', 420, 250, red, [('GATES SHUT', 60, white, 24), ('BY ORDER', 60, white, 96), ('DO NOT OPERATE', 34, white, 184)], seed=4, grime=.25)
    weeds(91)
    return finish_signs()


CONCRETE, DECK, STONE = concrete_sheet('Concrete', False), concrete_sheet('Deck', True), concrete_sheet('Stone', False)
GATE, RENDER, FELT = gate_sheet(), wall_sheet(), roof_sheet()
PLANK, WINDOW = plank_sheet(BLUE), window_sheet(BLUE)
SIGN = sign_sheet()
STAIN = stain_sheet()
JOIN = flat('Joinery blue', (.075, .15, .23), .6)
PLATE = flat('Parapet plate', (.085, .16, .24), .5, .3)
ALGAE = flat('Waterline', (.105, .125, .085), .9)
DARK = flat('Dark inside', (.012, .011, .01), .95)
fittings(STONE, JOIN, WINDOW, PLANK, DARK)

WALL_FACES = [(0, 1, 5, 4), (2, 6, 7, 3), (1, 3, 7, 5), (0, 4, 6, 2), (0, 2, 3, 1), (4, 5, 7, 6)]


def wing_walls():
    """The channel's side walls, segment by segment as the collision has them, green up to the waterline."""
    for name, pts in HULLS.items():
        if not name.startswith('sluice_wall_'):
            continue
        v = [local(p) for p in pts]
        solid(v, WALL_FACES, CONCRETE)
        wet = [(x + (-.012 if k % 4 < 2 else .012), y, min(z, WATERLINE)) for k, (x, y, z) in enumerate(v)]
        solid(wet, WALL_FACES, ALGAE, None)


def piers_and_gates():
    for k in range(6):
        lo, hi = bounds(f'sluice_pier_{k}')
        box(lo, hi, CONCRETE, .05, ('m', 3.))
        box((lo[0] - .012, lo[1] - .012, lo[2]), (hi[0] + .012, hi[1] + .012, WATERLINE), ALGAE, 0)
        F = faces(lo[0], lo[1], hi[0], hi[1])
        for side in 'EW':                                                                 # the gate's guide channel up each flank
            if (k == 0 and side == 'W') or (k == 5 and side == 'E'):
                continue
            F[side].box(-1.75, -1.25, WATERLINE, hi[2], 0, .07, IRON, .006)
            F[side].stain(5, -1.5, hi[2] - 1.6, .6, 2.6)
        for side in 'NS':
            F[side].stain(4, (lo[0] + hi[0]) / 2, hi[2] - 1.2, .5, 2.2)
            F[side].box(lo[0] + .2, hi[0] - .2, hi[2] - .5, hi[2], 0, .12, CONCRETE, .03, ('m', 3.))     # the corbel under the deck
    for k in range(5):
        lo, hi = bounds(f'sluice_gate_{k}')
        box(lo, hi, GATE, 0, ('strip', 2., lo[2], hi[2]))
        for z in np.arange(lo[2] + .9, hi[2] - .2, 1.15):                                 # stiffeners on the downstream face
            box((lo[0] + .05, lo[1] - .1, z), (hi[0] - .05, lo[1], z + .12), IRON, .006)
        for x in (lo[0] + 1.3, hi[0] - 1.3):                                              # the two lifting spindles
            rod((x, (lo[1] + hi[1]) / 2, hi[2] - .6), (x, (lo[1] + hi[1]) / 2, hi[2] + .2), .05, GALV, 8)


def bridge():
    lo, hi = bounds('sluice_bridge')
    box(lo, hi, CONCRETE, .03, ('m', 3.))
    quad(((lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, hi[2] + .004), (0, 0, 1), (0, 1, 0), hi[0] - lo[0] - .1, hi[1] - lo[1] - .3, DECK,
         (0, 0, (hi[0] - lo[0]) / 4, 1), 0)
    top = hi[2]
    for name, inward in (('sluice_rail_-1', 1), ('sluice_rail_1', -1)):
        rlo, rhi = bounds(name)
        y = (rlo[1] + rhi[1]) / 2
        box((rlo[0], y - .03, top + .09), (rhi[0], y + .03, rhi[2] - .07), PLATE, 0)
        rod((rlo[0], y, rhi[2] - .04), (rhi[0], y, rhi[2] - .04), .04, IRON, 8)
        box((rlo[0], y - .05, top), (rhi[0], y + .05, top + .09), IRON, .006)
        for x in np.arange(rlo[0] + .02, rhi[0] + .01, 2.):
            box((x - .04, y - .055, top), (x + .04, y + .055, rhi[2] - .03), IRON, .006)
            stain(4, (x, y + inward * .06, top + .5), (0, inward, 0), .16, .9)
        for x in np.arange(rlo[0] + 5., rhi[0], 8.):                                      # scuppers through the kerb, and their runs
            stain(5, (x, y - inward * .06, top - .25), (0, -inward, 0), .3, 1.0)
    # each gate's winding gear on the parapet over the gates, its number on the walkway side
    gy = sum(bounds('sluice_gate_0')[k][1] for k in (0, 1)) / 2
    rlo, rhi = min((bounds(n) for n in ('sluice_rail_-1', 'sluice_rail_1')), key=lambda b: abs((b[0][1] + b[1][1]) / 2 - gy))
    y = (rlo[1] + rhi[1]) / 2
    inward = -1 if y > 0 else 1
    for k in range(5):
        glo, ghi = bounds(f'sluice_gate_{k}')
        gx = (glo[0] + ghi[0]) / 2
        for x in (glo[0] + 1.3, ghi[0] - 1.3):
            box((x - .16, y - .2, top), (x + .16, y + .2, rhi[2] + .12), IRON, .02)
            rod((x, y, rhi[2] + .12), (x, y, rhi[2] + .34), .03, GALV, 6)
            pts = [(x + .24 * cos(tau * j / 12), y + .24 * sin(tau * j / 12), rhi[2] + .32) for j in range(13)]
            for a, b in zip(pts, pts[1:]):
                rod(a, b, .02, SRED, 5)
            for j in range(3):
                a = tau * j / 3
                rod((x, y, rhi[2] + .32), (x + .24 * cos(a), y + .24 * sin(a), rhi[2] + .32), .014, SRED, 4)
        rod((glo[0] + 1.3, y - inward * .12, top + .75), (ghi[0] - 1.3, y - inward * .12, top + .75), .025, GALV, 6)      # the cross shaft
        sign(f'g{k + 1}', (gx, y + inward * .035, top + .62), (0, inward, 0), .36)


def gatehouse():
    """The gate keeper's cabin on the crest, at the bridge's east end; built at its own corner, then set down."""
    lo, hi = bounds('sluice_gatehouse')
    lx, ly, h = hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]
    before = set(K.scene.objects)
    box((-.05, -.05, -.4), (lx + .05, ly + .05, .5), STONE, .02, ('m', 3.))
    box((0, 0, .5), (lx, ly, h - .22), RENDER, 0, ('strip', 4., .5, h - .22))
    ring(-.07, -.07, lx + .07, ly + .07, h - .22, h, .35, STONE, .015)
    box((.3, .3, h - .3), (lx - .3, ly - .3, h - .03), FELT, 0, ('m', 5.))
    F = faces(0, 0, lx, ly)
    W, S, N, E = F['W'], F['S'], F['N'], F['E']
    door(W, ly / 2 + .9, .95)
    W.sign('order', ly / 2 + .9, 1.45, .45, .045)
    W.sign('name', ly / 2 - .9, 2.45, .22)
    window(W, ly / 2 - .9, 1.1, w=.9, h=1.1, kind=0)
    bulkhead(W.at(ly / 2 + .1, 2.5), W.n)
    for f, k in ((S, 0), (N, 2)):
        window(f, lx / 2, 1.1, w=1.6, h=1.1, kind=k)
    window(E, ly / 2, 1.3, w=.9, h=.9, kind=3)
    downpipe(lx, .5, -.3, h - .3, (1, 0, 0))
    S.box(.6, 1.2, .6, 1.5, 0, .2, GALV, .015)                                             # the gates' supply
    conduit([S.at(.9, 1.5, .04), S.at(.9, 2.6, .04), S.at(.2, 2.6, .04)])
    for k, (x, y) in enumerate(((lx + .2, 2.), (2., ly + .2), (4.5, -.2))):
        weed(x, y, .42, k % 2)
    for o in set(K.scene.objects) - before:
        o.location += Vector((lo[0], lo[1], lo[2] + .2))            # the generator sinks it 0.2 into the crest


wing_walls()
piers_and_gates()
bridge()
gatehouse()

finish('Sluice', ORIGIN, ROOT / 'game/assets/maps/extraction/kit/sluice.glb', HERE / 'sluice.blend',
       flat_cards=('Plank door', 'Window', 'Dark inside', 'Waterline', 'Deck', 'Parapet plate'), yaw=YAW)
