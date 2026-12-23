"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/hullfall/process.py -- --shots <folder>

How a sleeper gets into a pod, up the wall, and out again: a cutaway of one bay of the hall and the deck below, drawn
with the hall's own pieces (cryo_block.py), powered and undamaged. Writes process.png and process.json (where in the
picture each step is); process_sheet.py puts the numbers and the words on it."""
import json
import sys
from pathlib import Path
import bpy
from mathutils import Vector
sys.path.insert(0, str(Path(__file__).resolve().parent))
import cryo_block as b
import hub as h
from hub import X, Y, Z, fk

LOW = -3.9                                        # the floor of the deck below
LIFT = -1.45


def person(m, at, yaw=0., tint='cloth2', pose='stand', turn=0.):
    """A plain figure, for scale."""
    with m.at(at, yaw, 0, 0):
        def limb(p, r, t):
            m.pipe(p, r, t, 'soft', 8)
            m.ball(p[-1], r*1.1, 'cream2' if t == tint else 'ink', 'soft', 7)
        if pose == 'lie':                         # on the back, the head toward -y
            m.ball((0, .27, .09), .12, 'cream2', 'soft', 12)
            m.box((-.20, .42, -.02), (.20, 1.0, .19), tint, 'soft', .07)
            for s in (-1, 1):
                limb([(s*.24, .48, .10), (s*.27, .75, .06), (s*.24, 1.02, .10)], .05, tint)
                limb([(s*.10, .98, .09), (s*.10, 1.35, .10), (s*.10, 1.72, .08)], .075, tint)
            return
        hip = {'stand': .92, 'sit': .50, 'climb': .92}[pose]
        m.box((-.20, -.11, hip), (.20, .11, hip+.58), tint, 'soft', .07)
        m.tube((0, 0, hip+.56), (0, 0, hip+.68), .055, 'cream2', 'soft', 8)
        m.ball((0, -.01, hip+.78), .125, 'cream2', 'soft', 12)
        m.ball((0, .025, hip+.82), .125, 'brown', 'soft', 10)
        for s in (-1, 1):
            if pose == 'sit':
                limb([(s*.10, 0, hip+.05), (s*.11, -.42, hip+.03), (s*.11, -.44, .06)], .075, tint)
                limb([(s*.24, 0, hip+.50), (s*.25, -.16, hip+.25), (s*.08, -.34, hip+.30)], .05, tint)
            elif pose == 'climb':
                limb([(s*.10, 0, hip+.03), (s*.11, -.24*(1 if s > 0 else .3), hip-.35+(.2 if s > 0 else 0)), (s*.11, -.12, .06+(.31 if s > 0 else 0))], .075, tint)
                limb([(s*.24, 0, hip+.50), (s*.25, -.20, hip+.62), (s*.20, -.30, hip+(.95 if s > 0 else .65))], .05, tint)
            else:
                limb([(s*.10, 0, hip+.03), (s*.11, 0, .45), (s*.11, 0, .06)], .075, tint)
                limb([(s*.24, 0, hip+.50), (s*.29, -.03, hip+.22), (s*.24, -.14, hip)], .05, tint)


def cradle(m, x, y, z, yaw=0.):
    with m.at((x, y, z), yaw):
        for v in (.5, 1.6):
            m.box((-.42, v-.10, 0), (.42, v+.10, .34), 'orange', 'worn', .03)
        for s in (-.35, .35):
            m.bar((s, .2, .06), (s, 1.95, .06), .08, .10, 'plumb', 'worn')
        with m.at((0, 0, .78)):
            b.put(m, 'pod_open')


def main():
    fk.b1.bc.reset_scene()
    b.SHEET = sheet = b.prints()
    b.ShipPen.lamps.clear()
    b.protos()
    def pod_open(m):
        b.capsule(m, 'mint', 'num2', 'none', 'live')
    b.stamp('pod_open', pod_open)
    made, pens = h.start(sheet)
    m = pens('wall')
    cols, rows, top = 9, 7, b.Z0+6*b.ROW+.62
    skip = {(1, 3), (4, 3), (7, 2), (7, 1)}
    l = cols*b.W
    m.box((0, 2.3, 0), (l, 2.5, top), 'ink', 'paint', 0.)
    for r in range(rows):
        for c in range(cols-(r % 2)):
            with m.at(((c+.5+.5*(r % 2))*b.W, 0, b.Z0+r*b.ROW)):
                k = {(4, 3): 'cell_empty', (1, 3): 'cell_empty', (7, 2): 'cell_pried'}.get((c, r)) or ('cell_live' if (c*5+r*3) % 7 == 0 else f'cell_shut{(c*2+r) % 6}')
                b.put(m, k)
    m.box((-.02, -.10, 0), (l+.02, .14, .16), 'plumb', 'worn', .02)
    m.bar((0, 0, top+.02), (l, 0, top+.02), .26, .30, 'bone', 'worn', r=.05)
    m.box((-.05, -.05, top), (l+.05, 2.5, top+.14), 'plumb', 'worn', .03)
    for x, o in ((0, -1), (l, 1)):                # the wall's cut ends
        m.box((min(x, x+o*.1), 0, 0), (max(x, x+o*.1), 2.5, top), 'orange', 'worn', .02)
    b.ladder_rail(m, l, top)
    b.ladder(m, 8*b.W-.62, top)
    n = pens('deck')
    a0, a1 = 1.85, 3.45                           # the open lid
    y0, y1 = LIFT-1.12, LIFT+1.12
    for lo, hi in (((-.6, -3.2, -.45), (a0, 2.5, 0)), ((a1, -3.2, -.45), (l+.6, 2.5, 0)), ((a0, -3.2, -.45), (a1, y0, 0)), ((a0, y1, -.45), (a1, 2.5, 0))):
        n.box(lo, hi, 'wetdeck', 'plate', 0.)
    n.box((-.6, -3.23, -.45), (l+.6, -3.2, 0), 'orange', 'worn', 0.)
    with n.at((0, LIFT, 0)):
        b.tracks(n, -.4, l+.4, top+.1)
    for s, x in ((-1, a0), (1, a1)):              # its two leaves, standing open
        n.box((x-.04, y0, 0), (x+.04, y1, .74), 'orange', 'worn', .02)
        n.box((x-.05, y0, .66), (x+.05, y1, .74), 'amber', 'worn', .01)
    b.lift(n, 2.65, 1.75, top, LIFT, 0, 0, 'pod_live')
    b.lift(n, 5.5*b.W-.58+.58, b.Z0+3*b.ROW, top, LIFT, 0, 1.25, 'pod_a')
    q = pens('below')
    q.box((-.6, -3.2, LOW-.4), (l+.6, 2.5, LOW), 'cream2', 'plate', 0.)
    q.box((-.6, -3.23, LOW-.4), (l+.6, -3.2, LOW), 'orange', 'worn', 0.)
    q.box((-.6, 2.3, LOW), (l+.6, 2.5, -.45), 'bone', 'worn', 0.)
    q.box((-.6, 2.27, LOW), (l+.6, 2.31, LOW+1.2), 'teal', 'worn', 0.)
    q.box((-.6, 2.25, LOW+1.2), (l+.6, 2.31, LOW+1.28), 'amber', 'worn', .01)
    mid = 5.55
    q.box((mid-.08, -1.2, LOW), (mid+.08, 2.5, -.45), 'plumb', 'worn', .02)
    q.print('p_board', (2.4, 2.26, LOW+2.3), X, Z, 2.4)
    q.print('p_wake', (8.1, 2.26, LOW+2.3), X, Z, 2.4)
    for s in (-1, 1):                             # guides from the cradle to the lid
        q.bar((2.65+s*.70, LIFT+1.0, LOW), (2.65+s*.70, LIFT+1.0, -.45), .10, .14, 'orange', 'worn')
    cradle(q, 2.65, LIFT-1.0, LOW)
    person(q, (2.65, LIFT-1.0, LOW+.62), 0, 'cloth1', 'lie')
    person(q, (1.35, -1.6, LOW), 90, 'white', 'stand')
    person(q, (4.35, -.6, LOW), 20, 'cloth3', 'stand')
    q.box((3.75, 1.75, LOW), (5.3, 2.2, LOW+.46), 'mint', 'soft', .05)
    for i in range(4):                            # lockers for what you do not sleep with
        q.box((.0+i*.42, 1.8, LOW), (.40+i*.42, 2.26, LOW+1.9), ('mint', 'cream2')[i % 2], 'worn', .02)
        q.box((.30+i*.42, 1.77, LOW+.9), (.34+i*.42, 1.80, LOW+1.1), 'ink', 'metal', .005)
    cradle(q, 7.0, LIFT-1.0, LOW)
    q.box((8.4, 1.6, LOW), (10.4, 2.2, LOW+.48), 'coral', 'soft', .06)
    person(q, (9.0, 1.7, LOW+.02), 0, 'cloth4', 'sit')
    person(q, (8.35, -1.5, LOW), -60, 'cloth2', 'stand')
    person(q, (9.4, -1.1, LOW), 60, 'white', 'stand')
    q.pipe([(8.7, 2.2, LOW+2.9), (9.2, 2.2, LOW+2.9), (10.4, 2.2, LOW+2.9)], .06, 'orange', 'worn', 8)
    person(n, (8*b.W-.62, -.62, b.Z0+2*b.ROW-1.05), 180, 'cloth4', 'climb')
    for x in (1.4, 4., 7.2, 9.6):
        q.light((x, -1.4, LOW+2.9), 'room', 8.)
    eye, look = Vector((8.6, -21., 1.4)), Vector((5.25, 0., 1.55))
    h.SUN = dict(way=(-.35, .75, -1.), energy=2.4, world=.55)
    h.SHOTS = {'process': (tuple(eye), tuple(look), 53*.62)}
    h.finish(sheet, made, 'process', '', list(b.STAMPS.values()))
    from bpy_extras.object_utils import world_to_camera_view
    sc = bpy.context.scene
    bpy.context.view_layer.update()
    marks = {1: (2.65, LIFT-1.0, LOW+.8), 2: (2.65, LIFT-.8, 1.75), 3: (5.5*b.W, -.9, b.Z0+3*b.ROW), 4: (2.0*b.W, 0, b.Z0+3*b.ROW), 5: (7.6*b.W-.1, 0, b.Z0+2*b.ROW), 6: (7.0, LIFT-1.0, LOW+.8)}
    out = {k: [round(v, 4) for v in world_to_camera_view(sc, sc.camera, Vector(p))[:2]] for k, p in marks.items()}
    Path(h.ARGS[h.ARGS.index('--shots')+1], 'process.json').write_text(json.dumps(out))


_prints = b.prints


def _more():
    p = _prints()
    for n, t in (('p_board', 'BOARDING'), ('p_wake', 'WAKING')):
        p.new(n, 360, 90, 'ink').text(t, .08, .26, .5, 'cream')
    return p


b.prints = _more
if __name__ == '__main__':
    main()
