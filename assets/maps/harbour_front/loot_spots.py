"""python assets/maps/harbour_front/loot_spots.py <layout folder>

The furniture you can open and the things lying about in Harbour Front's rooms, written into loot.ron between its two
`furniture` marks: the drawers and doors of the modelled fittings (`fittings.glb` names them), as fixtures
(DIRECTION_LOG 89), and loose loot on tables, counters and racks. It reads where the furniture stands from the art
crate's `export_the_layout`. Run it again after moving furniture; the numbers to tune are the tables below."""
import json
import struct
import sys
from collections import defaultdict
from pathlib import Path
import numpy as np
ROOT = Path(__file__).resolve().parents[3]
L = json.loads((Path(sys.argv[1])/'harbour_layout.json').read_text())
LOOT = ROOT/'game/assets/maps/harbour_front/loot.ron'

# kind of fitting: what the screen calls it, its loot table, how often it has any, how often a part of it is empty,
# and how much is taken off the ship's (its rooms are many and small)
OPEN = {
    'Desk': ('DESK', 'filing_cabinet', .6, .6),
    'Cabinets': ('FILING CABINETS', 'filing_cabinet', .7, .8),
    'ChartTable': ('CHART TABLE', 'filing_cabinet', .8, .65),
    'Lockers': ('LOCKERS', 'locker', .6, .75),
    'Workbench': ('WORKBENCH', 'gang_box', .65, .55),
    'ToolTrolley': ('TOOL TROLLEY', 'gang_box', .7, .7),
    'Fridge': ('FRIDGE', 'cooler', .6, .4),
    'Sink': ('CUPBOARD', 'cooler', .4, .6),
    'Range': ('OVEN', 'cooler', .3, .5),
    'Washer': ('WASHING MACHINE', 'locker', .4, .5),
    'Safe': ('SAFE', 'secure_safe', .45, .0),
    'Bed': ('BUNK DRAWERS', 'locker', .6, .5),
    'ControlDesk': ('CONTROL DESK', 'ewaste_cage', .5, .65),
    'Switchgear': ('SWITCHGEAR', 'ewaste_cage', .5, .75),
}
# loose loot on top of these: chance, how many, how far it is spread
TOP = {'PackTable': (.6, 2, .35), 'MessTable': (.35, 1, .25), 'Counter': (.5, 2, .4), 'Workbench': (.4, 1, .3), 'Conveyor': (.35, 1, .2), 'Rack': (.6, 2, .3), 'Crates': (.6, 2, .4)}
FIRST, LAST = '        // ==== furniture (loot_spots.py writes from here)\n', '        // ==== furniture (to here)\n'


def moving():
    """Every drawer and door in fittings.glb: the kind it belongs to, and its shut box round the kind's middle."""
    d = (ROOT/'game/assets/maps/harbour_front/fittings.glb').read_bytes()
    n = struct.unpack('<I', d[12:16])[0]
    g = json.loads(d[20:20+n])
    out = defaultdict(list)
    for root in g['nodes']:
        if '_' in root['name'] or 'children' not in root:
            continue
        for c in root['children']:
            q = g['nodes'][c]
            lo, hi = np.full(3, 9.), np.full(3, -9.)
            for p in g['meshes'][q['mesh']]['primitives']:
                a = g['accessors'][p['attributes']['POSITION']]
                lo, hi = np.minimum(lo, a['min']), np.maximum(hi, a['max'])
            t = np.array(q.get('translation', (0, 0, 0)))
            lo, hi = lo+t, hi+t
            # glTF is y up and -z north
            out[root['name'].split('-')[0]].append((q['name'].split('_')[1], np.array((lo[0], -hi[2], lo[1])), np.array((hi[0], -lo[2], hi[1])), root['name']))
    return out


SOLID = [(np.array(b['min']), np.array(b['max'])) for b in L['brushes'] if b['kind'] in ('Solid', 'SolidNonWalkable', 'PlayerClip')]
LO, HI = np.array([s[0] for s in SOLID]), np.array([s[1] for s in SOLID])


def free(p):
    """Where the map's own test wants a loot spot: a clear 0.4 m by 0.5 m over a floor."""
    a, b = np.array((p[0]-.21, p[1]-.21, p[2]+.04)), np.array((p[0]+.21, p[1]+.21, p[2]+.56))
    if ((LO < b) & (HI > a)).all(1).any():
        return False
    return bool(((LO[:, :2] < p[:2]) & (HI[:, :2] > p[:2])).all(1)[abs(HI[:, 2]-p[2]) < .03].any())


def main():
    parts = moving()
    old = LOOT.read_text(encoding='utf8')
    if FIRST in old:
        old = old[:old.index(FIRST)]+old[old.index(LAST)+len(LAST):]
    lines, count = [], defaultdict(int)
    f = lambda v: '['+', '.join(f'{x:.3f}'.rstrip('0').rstrip('.') for x in v)+']'
    turned = lambda v, k: np.array(((v[0], v[1]), (-v[1], v[0]), (-v[0], -v[1]), (v[1], -v[0]))[k])
    skipped = []
    for p in sorted(L['pieces']+L['yard'], key=lambda p: (p['role'], p['min'])):
        kind = p['role'].split('(')[-1].split(',')[0]
        lo, hi = np.array(p['min']), np.array(p['max'])
        mid = (lo+hi)/2
        turn = int(p['role'].split(', ')[1][:-1]) % 4 if p['role'].startswith('Fit(') else 0
        if p['role'].startswith('Equipment'):
            continue
        if kind in OPEN:
            name, table, chance, empty = OPEN[kind]
            got = [q for q in parts[kind] if q[3] == kind]
            boxes = []
            for n, a, b, _ in got:
                c = np.array([turned(v, turn) for v in (a[:2], b[:2])])
                boxes.append((n, np.append(c.min(0)+mid[:2], a[2]+lo[2]), np.append(c.max(0)+mid[:2], b[2]+lo[2])))
            front, side = turned((0, -1), turn), turned((1, 0), turn)
            deep = abs(((hi-lo)[:2]*front).sum())/2
            at = next((q for s in (0, .4, -.4, .7, -.7) for d in (.35, .5, .3, .7, .9) if free(q := np.append(mid[:2]+front*(deep+d)+side*s, lo[2]))), None)
            if at is None or not boxes:
                skipped.append((p['role'], [round(float(v), 1) for v in lo]))
                continue
            count[kind] += 1
            word = 'drawer' if 'Drawer' in boxes[0][0] else 'door'
            lines.append(f'        (id: "hf_f_{kind.lower()}_{count[kind]}", position: {f(at)}, yaw_deg: {(270+90*turn) % 360}.0, loot_table: "{table}", spawn_chance: {chance}, part_empty_chance: {empty},\n')
            lines.append(f'            fixture: (name: "{name}", parts: [\n')
            for i, (n, a, b) in enumerate(boxes):
                b = np.maximum(b, a+.02)
                lines.append(f'                (name: "{word} {i+1}", lo: {f(a)}, hi: {f(b)}),\n')
            lines.append('            ])),\n')
        if kind in TOP:
            chance, many, spread = TOP[kind]
            along = 0 if hi[0]-lo[0] > hi[1]-lo[1] else 1
            n = max(1, round((hi-lo)[along]/5))
            for i in range(n):
                at = mid.copy()
                at[along] = lo[along]+(hi-lo)[along]*(i+.5)/n
                at[2] = hi[2]
                if not free(at):
                    continue
                count['on '+kind] += 1
                lines.append(f'        (id: "hf_t_{kind.lower()}_{count["on "+kind]}", position: {f(at)}, loot_table: "shelf", spawn_chance: {chance}, count: (1, {many}), spread_m: {spread}),\n')
    cut = old.index('    ],\n    loot_groups: [')
    LOOT.write_text(old[:cut]+FIRST+''.join(lines)+LAST+old[cut:], encoding='utf8', newline='\n')
    print(dict(count), 'no room in front of', skipped)


if __name__ == '__main__':
    main()
